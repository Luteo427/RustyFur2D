# Записи 1443001–1444000

[По модулям](README.md) · [Предыдущий том](symbols-1443.md) · [Следующий том](symbols-1445.md)

<a id="sym-1443001"></a>

## __Thunk__Instrument_FuncEntry

Source/Runtime/Instrumentation/Internal/Instrumentation/EntryPoints.h, строка 14 · prototype

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void __Thunk__Instrument_FuncEntry(void * ReturnAddress)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 33](symbols-1444.md#sym-1443011)

<a id="sym-1443002"></a>

## __Thunk__Instrument_FuncExit

Source/Runtime/Instrumentation/Internal/Instrumentation/EntryPoints.h, строка 15 · prototype

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void __Thunk__Instrument_FuncExit()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 38](symbols-1444.md#sym-1443012)

<a id="sym-1443003"></a>

## __Thunk__Instrument_Store

Source/Runtime/Instrumentation/Internal/Instrumentation/EntryPoints.h, строка 16 · prototype

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void __Thunk__Instrument_Store(uint64 Address,uint32 Size)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 53](symbols-1444.md#sym-1443015)

<a id="sym-1443004"></a>

## __Thunk__Instrument_Load

Source/Runtime/Instrumentation/Internal/Instrumentation/EntryPoints.h, строка 17 · prototype

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void __Thunk__Instrument_Load(uint64 Address,uint32 Size)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 58](symbols-1444.md#sym-1443016)

<a id="sym-1443005"></a>

## __Thunk__Instrument_VPtr_Store

Source/Runtime/Instrumentation/Internal/Instrumentation/EntryPoints.h, строка 18 · prototype

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void __Thunk__Instrument_VPtr_Store(void ** Address,void * Value)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 43](symbols-1444.md#sym-1443013)

<a id="sym-1443006"></a>

## __Thunk__Instrument_VPtr_Load

Source/Runtime/Instrumentation/Internal/Instrumentation/EntryPoints.h, строка 19 · prototype

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void __Thunk__Instrument_VPtr_Load(void ** Address)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 48](symbols-1444.md#sym-1443014)

<a id="sym-1443007"></a>

## __Thunk__Instrument_StoreRange

Source/Runtime/Instrumentation/Internal/Instrumentation/EntryPoints.h, строка 20 · prototype

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void __Thunk__Instrument_StoreRange(uint64 Address,uint32 Size)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 63](symbols-1444.md#sym-1443017)

<a id="sym-1443008"></a>

## __Thunk__Instrument_LoadRange

Source/Runtime/Instrumentation/Internal/Instrumentation/EntryPoints.h, строка 21 · prototype

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES void __Thunk__Instrument_LoadRange(uint64 Address,uint32 Size)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 68](symbols-1444.md#sym-1443018)

<a id="sym-1443009"></a>

## AnnotateHappensBefore

Source/Runtime/Instrumentation/Internal/Instrumentation/PerModuleInline.inl, строка 21 · function

```
INSTRUMENTATION_PERMODULE_FUNCTION_ATTRIBUTES void AnnotateHappensBefore(const char * f,int l,void * addr)
```

Передаёт управление __Thunk__AnnotateHappensBefore с аргументами f, l, addr. Сам вызов записан как отдельная инструкция.

AST · строки 21–24

```
23 Вызывает __Thunk__AnnotateHappensBefore(f, l, addr)
```

<a id="sym-1443010"></a>

## AnnotateHappensAfter

Source/Runtime/Instrumentation/Internal/Instrumentation/PerModuleInline.inl, строка 26 · function

```
INSTRUMENTATION_PERMODULE_FUNCTION_ATTRIBUTES void AnnotateHappensAfter(const char * f,int l,void * addr)
```

Передаёт управление __Thunk__AnnotateHappensAfter с аргументами f, l, addr. Сам вызов записан как отдельная инструкция.

AST · строки 26–29

```
28 Вызывает __Thunk__AnnotateHappensAfter(f, l, addr)
```

<a id="sym-1443011"></a>

## __Instrument_FuncEntry

Source/Runtime/Instrumentation/Internal/Instrumentation/PerModuleInline.inl, строка 31 · function

```
INSTRUMENTATION_PERMODULE_FUNCTION_ATTRIBUTES void __Instrument_FuncEntry(void * ReturnAddress)
```

Передаёт управление __Thunk__Instrument_FuncEntry с аргументами ReturnAddress. Сам вызов записан как отдельная инструкция.

AST · строки 31–34

```
33 Вызывает __Thunk__Instrument_FuncEntry(ReturnAddress)
```

<a id="sym-1443012"></a>

## __Instrument_FuncExit

Source/Runtime/Instrumentation/Internal/Instrumentation/PerModuleInline.inl, строка 36 · function

```
INSTRUMENTATION_PERMODULE_FUNCTION_ATTRIBUTES void __Instrument_FuncExit()
```

Передаёт управление __Thunk__Instrument_FuncExit без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 36–39

```
38 Вызывает __Thunk__Instrument_FuncExit()
```

<a id="sym-1443013"></a>

## __Instrument_VPtr_Store

Source/Runtime/Instrumentation/Internal/Instrumentation/PerModuleInline.inl, строка 41 · function

```
INSTRUMENTATION_PERMODULE_FUNCTION_ATTRIBUTES void __Instrument_VPtr_Store(void ** Address,void * Value)
```

Передаёт управление __Thunk__Instrument_VPtr_Store с аргументами Address, Value. Сам вызов записан как отдельная инструкция.

AST · строки 41–44

```
43 Вызывает __Thunk__Instrument_VPtr_Store(Address, Value)
```

<a id="sym-1443014"></a>

## __Instrument_VPtr_Load

Source/Runtime/Instrumentation/Internal/Instrumentation/PerModuleInline.inl, строка 46 · function

```
INSTRUMENTATION_PERMODULE_FUNCTION_ATTRIBUTES void __Instrument_VPtr_Load(void ** Address)
```

Передаёт управление __Thunk__Instrument_VPtr_Load с аргументами Address. Сам вызов записан как отдельная инструкция.

AST · строки 46–49

```
48 Вызывает __Thunk__Instrument_VPtr_Load(Address)
```

<a id="sym-1443015"></a>

## __Instrument_Store

Source/Runtime/Instrumentation/Internal/Instrumentation/PerModuleInline.inl, строка 51 · function

```
INSTRUMENTATION_PERMODULE_FUNCTION_ATTRIBUTES void __Instrument_Store(uint64 Address,uint32 Size)
```

Передаёт управление __Thunk__Instrument_Store с аргументами Address, Size. Сам вызов записан как отдельная инструкция.

AST · строки 51–54

```
53 Вызывает __Thunk__Instrument_Store(Address, Size)
```

<a id="sym-1443016"></a>

## __Instrument_Load

Source/Runtime/Instrumentation/Internal/Instrumentation/PerModuleInline.inl, строка 56 · function

```
INSTRUMENTATION_PERMODULE_FUNCTION_ATTRIBUTES void __Instrument_Load(uint64 Address,uint32 Size)
```

Передаёт управление __Thunk__Instrument_Load с аргументами Address, Size. Сам вызов записан как отдельная инструкция.

AST · строки 56–59

```
58 Вызывает __Thunk__Instrument_Load(Address, Size)
```

<a id="sym-1443017"></a>

## __Instrument_StoreRange

Source/Runtime/Instrumentation/Internal/Instrumentation/PerModuleInline.inl, строка 61 · function

```
INSTRUMENTATION_PERMODULE_FUNCTION_ATTRIBUTES void __Instrument_StoreRange(uint64 Address,uint32 Size)
```

Передаёт управление __Thunk__Instrument_StoreRange с аргументами Address, Size. Сам вызов записан как отдельная инструкция.

AST · строки 61–64

```
63 Вызывает __Thunk__Instrument_StoreRange(Address, Size)
```

<a id="sym-1443018"></a>

## __Instrument_LoadRange

Source/Runtime/Instrumentation/Internal/Instrumentation/PerModuleInline.inl, строка 66 · function

```
INSTRUMENTATION_PERMODULE_FUNCTION_ATTRIBUTES void __Instrument_LoadRange(uint64 Address,uint32 Size)
```

Передаёт управление __Thunk__Instrument_LoadRange с аргументами Address, Size. Сам вызов записан как отдельная инструкция.

AST · строки 66–69

```
68 Вызывает __Thunk__Instrument_LoadRange(Address, Size)
```

<a id="sym-1443019"></a>

## __Thunk__AnnotateHappensBefore

Source/Runtime/Instrumentation/Private/Instrumentation/EntryPoints.cpp, строка 16 · function

```
INSTRUMENTATION_THUNK_ATTRIBUTES void __Thunk__AnnotateHappensBefore(const char * f,int l,void * addr)
```

AST · строки 16–18

```
17 Пустое тело функции.
```

<a id="sym-1443020"></a>

## __Thunk__AnnotateHappensAfter

Source/Runtime/Instrumentation/Private/Instrumentation/EntryPoints.cpp, строка 20 · function

```
INSTRUMENTATION_THUNK_ATTRIBUTES void __Thunk__AnnotateHappensAfter(const char * f,int l,void * addr)
```

AST · строки 20–22

```
21 Пустое тело функции.
```

<a id="sym-1443021"></a>

## __Thunk__Instrument_FuncEntry

Source/Runtime/Instrumentation/Private/Instrumentation/EntryPoints.cpp, строка 24 · function

```
INSTRUMENTATION_THUNK_ATTRIBUTES void __Thunk__Instrument_FuncEntry(void * ReturnAddress)
```

AST · строки 24–26

```
25 Пустое тело функции.
```

<a id="sym-1443022"></a>

## __Thunk__Instrument_FuncExit

Source/Runtime/Instrumentation/Private/Instrumentation/EntryPoints.cpp, строка 28 · function

```
INSTRUMENTATION_THUNK_ATTRIBUTES void __Thunk__Instrument_FuncExit()
```

AST · строки 28–30

```
29 Пустое тело функции.
```

<a id="sym-1443023"></a>

## __Thunk__Instrument_Store

Source/Runtime/Instrumentation/Private/Instrumentation/EntryPoints.cpp, строка 32 · function

```
INSTRUMENTATION_THUNK_ATTRIBUTES void __Thunk__Instrument_Store(uint64 Address,uint32 Size)
```

AST · строки 32–34

```
33 Пустое тело функции.
```

<a id="sym-1443024"></a>

## __Thunk__Instrument_Load

Source/Runtime/Instrumentation/Private/Instrumentation/EntryPoints.cpp, строка 36 · function

```
INSTRUMENTATION_THUNK_ATTRIBUTES void __Thunk__Instrument_Load(uint64 Address,uint32 Size)
```

AST · строки 36–38

```
37 Пустое тело функции.
```

<a id="sym-1443025"></a>

## __Thunk__Instrument_VPtr_Store

Source/Runtime/Instrumentation/Private/Instrumentation/EntryPoints.cpp, строка 40 · function

```
INSTRUMENTATION_THUNK_ATTRIBUTES void __Thunk__Instrument_VPtr_Store(void ** Address,void * Value)
```

AST · строки 40–42

```
41 Пустое тело функции.
```

<a id="sym-1443026"></a>

## __Thunk__Instrument_VPtr_Load

Source/Runtime/Instrumentation/Private/Instrumentation/EntryPoints.cpp, строка 44 · function

```
INSTRUMENTATION_THUNK_ATTRIBUTES void __Thunk__Instrument_VPtr_Load(void ** Address)
```

AST · строки 44–46

```
45 Пустое тело функции.
```

<a id="sym-1443027"></a>

## __Thunk__Instrument_StoreRange

Source/Runtime/Instrumentation/Private/Instrumentation/EntryPoints.cpp, строка 48 · function

```
INSTRUMENTATION_THUNK_ATTRIBUTES void __Thunk__Instrument_StoreRange(uint64 Address,uint32 Size)
```

AST · строки 48–50

```
49 Пустое тело функции.
```

<a id="sym-1443028"></a>

## __Thunk__Instrument_LoadRange

Source/Runtime/Instrumentation/Private/Instrumentation/EntryPoints.cpp, строка 52 · function

```
INSTRUMENTATION_THUNK_ATTRIBUTES void __Thunk__Instrument_LoadRange(uint64 Address,uint32 Size)
```

AST · строки 52–54

```
53 Пустое тело функции.
```

<a id="sym-1443029"></a>

## UE::Instrumentation::LexToString

Source/Runtime/Instrumentation/Public/Instrumentation/Types.h, строка 30 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES const TCHAR * UE::Instrumentation::LexToString(FAtomicMemoryOrder Order)
```

AST · строки 30–49

```
32 Выбор ветви — switch (Order)
34   Ветка MEMORY_ORDER_RELAXED
35     Возвращает TEXT("relaxed")
36   Ветка MEMORY_ORDER_CONSUME
37     Возвращает TEXT("consume")
38   Ветка MEMORY_ORDER_ACQUIRE
39     Возвращает TEXT("acquire")
40   Ветка MEMORY_ORDER_RELEASE
41     Возвращает TEXT("release")
42   Ветка MEMORY_ORDER_ACQ_REL
43     Возвращает TEXT("acq_rel")
44   Ветка MEMORY_ORDER_SEQ_CST
45     Возвращает TEXT("seq_cst")
46   Ветка default
47     Возвращает TEXT("unknown")
```

<a id="sym-1443030"></a>

## UE::Instrumentation::ToStdMemoryOrder

Source/Runtime/Instrumentation/Public/Instrumentation/Types.h, строка 51 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES std::memory_order UE::Instrumentation::ToStdMemoryOrder(FAtomicMemoryOrder MemoryOrder)
```

Границы Ctags · строки 51–68

```
53 Выбор ветви — switch (MemoryOrder)
55   Ветка MEMORY_ORDER_RELAXED
56     Возвращает std::memory_order_relaxed
57   Ветка MEMORY_ORDER_CONSUME
58     Возвращает std::memory_order_consume
59   Ветка MEMORY_ORDER_ACQUIRE
60     Возвращает std::memory_order_acquire
61   Ветка MEMORY_ORDER_RELEASE
62     Возвращает std::memory_order_release
63   Ветка MEMORY_ORDER_ACQ_REL
64     Возвращает std::memory_order_acq_rel
65   Ветка default
66     Возвращает std::memory_order_seq_cst
```

<a id="sym-1443031"></a>

## UE::Instrumentation::IsAtomicOrderAcquire

Source/Runtime/Instrumentation/Public/Instrumentation/Types.h, строка 70 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES bool UE::Instrumentation::IsAtomicOrderAcquire(FAtomicMemoryOrder Order)
```

AST · строки 70–74

```
72 Возвращает Order == FAtomicMemoryOrder::MEMORY_ORDER_ACQ_REL || Order == FAtomicMemoryOrder::MEMORY_ORDER_ACQUIRE || Order == FAtomicMemoryOrder::MEMORY_ORDER_CONSUME || Order == FAtomicMemoryOrder::MEMORY_ORDER_SEQ_CST
```

<a id="sym-1443032"></a>

## UE::Instrumentation::IsAtomicOrderRelease

Source/Runtime/Instrumentation/Public/Instrumentation/Types.h, строка 76 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES bool UE::Instrumentation::IsAtomicOrderRelease(FAtomicMemoryOrder Order)
```

AST · строки 76–80

```
78 Возвращает Order == FAtomicMemoryOrder::MEMORY_ORDER_ACQ_REL || Order == FAtomicMemoryOrder::MEMORY_ORDER_RELEASE || Order == FAtomicMemoryOrder::MEMORY_ORDER_SEQ_CST
```

<a id="sym-1443033"></a>

## UE::Instrumentation::IsAtomicOrderAcquireRelease

Source/Runtime/Instrumentation/Public/Instrumentation/Types.h, строка 82 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES bool UE::Instrumentation::IsAtomicOrderAcquireRelease(FAtomicMemoryOrder Order)
```

AST · строки 82–85

```
84 Возвращает Order == FAtomicMemoryOrder::MEMORY_ORDER_ACQ_REL || Order == FAtomicMemoryOrder::MEMORY_ORDER_SEQ_CST
```

<a id="sym-1443034"></a>

## UE::Instrumentation::IsAtomicOrderRelaxed

Source/Runtime/Instrumentation/Public/Instrumentation/Types.h, строка 87 · function

```
INSTRUMENTATION_FUNCTION_ATTRIBUTES bool UE::Instrumentation::IsAtomicOrderRelaxed(FAtomicMemoryOrder Order)
```

Результат определяет оператор == для левого операнда Order и правого операнда FAtomicMemoryOrder::MEMORY_ORDER_RELAXED.

AST · строки 87–90

```
89 Возвращает Order == FAtomicMemoryOrder::MEMORY_ORDER_RELAXED
```

<a id="sym-1443035"></a>

## UAnyButtonInputBehavior::UAnyButtonInputBehavior

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/AnyButtonInputBehavior.cpp, строка 9 · function

```
UAnyButtonInputBehavior::UAnyButtonInputBehavior()
```

Передаёт управление SetUseLeftMouseButton без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 9–12

```
11 Вызывает SetUseLeftMouseButton()
```

<a id="sym-1443036"></a>

## UAnyButtonInputBehavior::GetSupportedDevices

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/AnyButtonInputBehavior.cpp, строка 15 · function

```
EInputDevices UAnyButtonInputBehavior::GetSupportedDevices()
```

AST · строки 15–18

```
17 Возвращает EInputDevices::Mouse
```

<a id="sym-1443037"></a>

## UAnyButtonInputBehavior::IsPressed

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/AnyButtonInputBehavior.cpp, строка 21 · function

```
bool UAnyButtonInputBehavior::IsPressed(const FInputDeviceState & input)
```

AST · строки 21–35

```
23 Если (input.IsFromDevice(EInputDevices::Mouse))
25   Записывает в ActiveDevice значение EInputDevices::Mouse
26   Возвращает GetButtonStateFunc(input).bPressed
28 Иначе
28   Если (input.IsFromDevice(EInputDevices::TabletFingers))
30     Записывает в ActiveDevice значение EInputDevices::TabletFingers
32     Возвращает false
34 Возвращает false
```

<a id="sym-1443038"></a>

## UAnyButtonInputBehavior::IsDown

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/AnyButtonInputBehavior.cpp, строка 37 · function

```
bool UAnyButtonInputBehavior::IsDown(const FInputDeviceState & input)
```

AST · строки 37–45

```
39 Если (input.IsFromDevice(EInputDevices::Mouse))
41   Записывает в ActiveDevice значение EInputDevices::Mouse
42   Возвращает GetButtonStateFunc(input).bDown
44 Возвращает false
```

<a id="sym-1443039"></a>

## UAnyButtonInputBehavior::IsReleased

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/AnyButtonInputBehavior.cpp, строка 47 · function

```
bool UAnyButtonInputBehavior::IsReleased(const FInputDeviceState & input)
```

AST · строки 47–55

```
49 Если (input.IsFromDevice(EInputDevices::Mouse))
51   Записывает в ActiveDevice значение EInputDevices::Mouse
52   Возвращает GetButtonStateFunc(input).bReleased
54 Возвращает false
```

<a id="sym-1443040"></a>

## UAnyButtonInputBehavior::IsDoubleClicked

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/AnyButtonInputBehavior.cpp, строка 57 · function

```
bool UAnyButtonInputBehavior::IsDoubleClicked(const FInputDeviceState & Input)
```

AST · строки 57–65

```
59 Если (Input.IsFromDevice(EInputDevices::Mouse))
61   Записывает в ActiveDevice значение EInputDevices::Mouse
62   Возвращает GetButtonStateFunc(Input).bDoubleClicked
64 Возвращает false
```

<a id="sym-1443041"></a>

## UAnyButtonInputBehavior::GetClickPoint

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/AnyButtonInputBehavior.cpp, строка 67 · function

```
FVector2D UAnyButtonInputBehavior::GetClickPoint(const FInputDeviceState & input)
```

AST · строки 67–75

```
69 Если (input.IsFromDevice(EInputDevices::Mouse))
71   Записывает в ActiveDevice значение EInputDevices::Mouse
72   Возвращает input.Mouse.Position2D
74 Возвращает FVector2D::ZeroVector
```

<a id="sym-1443042"></a>

## UAnyButtonInputBehavior::GetWorldRay

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/AnyButtonInputBehavior.cpp, строка 78 · function

```
FRay UAnyButtonInputBehavior::GetWorldRay(const FInputDeviceState & input)
```

AST · строки 78–87

```
80 Если (input.IsFromDevice(EInputDevices::Mouse))
82   Записывает в ActiveDevice значение EInputDevices::Mouse
83   Возвращает input.Mouse.WorldRay
85 Возвращает FRay(FVector::ZeroVector, FVector(0, 0, 1), true)
```

<a id="sym-1443043"></a>

## UAnyButtonInputBehavior::GetDeviceRay

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/AnyButtonInputBehavior.cpp, строка 90 · function

```
FInputDeviceRay UAnyButtonInputBehavior::GetDeviceRay(const FInputDeviceState & input)
```

AST · строки 90–99

```
92 Если (input.IsFromDevice(EInputDevices::Mouse))
94   Записывает в ActiveDevice значение EInputDevices::Mouse
95   Возвращает FInputDeviceRay(input.Mouse.WorldRay, input.Mouse.Position2D)
97 Возвращает FInputDeviceRay(FRay(FVector::ZeroVector, FVector(0, 0, 1), true))
```

<a id="sym-1443044"></a>

## UAnyButtonInputBehavior::GetActiveDevice

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/AnyButtonInputBehavior.cpp, строка 102 · function

```
EInputDevices UAnyButtonInputBehavior::GetActiveDevice() const
```

AST · строки 102–105

```
104 Возвращает ActiveDevice
```

<a id="sym-1443045"></a>

## UAnyButtonInputBehavior::SetUseLeftMouseButton

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/AnyButtonInputBehavior.cpp, строка 109 · function

```
void UAnyButtonInputBehavior::SetUseLeftMouseButton()
```

AST · строки 109–115

```
111 Записывает в GetMouseButtonStateFunc значение [](const FInputDeviceState& input) { return input.Mouse.Left; }
```

<a id="sym-1443046"></a>

## UAnyButtonInputBehavior::SetUseLeftMouseButton::__anon58ba99f00102

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/AnyButtonInputBehavior.cpp, строка 112 · function

```
UAnyButtonInputBehavior::SetUseLeftMouseButton::__anon58ba99f00102(const FInputDeviceState& input)
```

Лямбда AST · строки 112–114

```
111 Захват лямбды — []
113 Возвращает input.Mouse.Left
```

<a id="sym-1443047"></a>

## UAnyButtonInputBehavior::SetUseMiddleMouseButton

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/AnyButtonInputBehavior.cpp, строка 117 · function

```
void UAnyButtonInputBehavior::SetUseMiddleMouseButton()
```

AST · строки 117–123

```
119 Записывает в GetMouseButtonStateFunc значение [](const FInputDeviceState& input) { return input.Mouse.Middle; }
```

<a id="sym-1443048"></a>

## UAnyButtonInputBehavior::SetUseMiddleMouseButton::__anon58ba99f00202

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/AnyButtonInputBehavior.cpp, строка 120 · function

```
UAnyButtonInputBehavior::SetUseMiddleMouseButton::__anon58ba99f00202(const FInputDeviceState& input)
```

Лямбда AST · строки 120–122

```
119 Захват лямбды — []
121 Возвращает input.Mouse.Middle
```

<a id="sym-1443049"></a>

## UAnyButtonInputBehavior::SetUseRightMouseButton

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/AnyButtonInputBehavior.cpp, строка 125 · function

```
void UAnyButtonInputBehavior::SetUseRightMouseButton()
```

AST · строки 125–131

```
127 Записывает в GetMouseButtonStateFunc значение [](const FInputDeviceState& input) { return input.Mouse.Right; }
```

<a id="sym-1443050"></a>

## UAnyButtonInputBehavior::SetUseRightMouseButton::__anon58ba99f00302

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/AnyButtonInputBehavior.cpp, строка 128 · function

```
UAnyButtonInputBehavior::SetUseRightMouseButton::__anon58ba99f00302(const FInputDeviceState& input)
```

Лямбда AST · строки 128–130

```
127 Захват лямбды — []
129 Возвращает input.Mouse.Right
```

<a id="sym-1443051"></a>

## UAnyButtonInputBehavior::SetUseCustomMouseButton

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/AnyButtonInputBehavior.cpp, строка 133 · function

```
void UAnyButtonInputBehavior::SetUseCustomMouseButton(TUniqueFunction<FDeviceButtonState (const FInputDeviceState & Input)> ButtonFunc)
```

AST · строки 133–136

```
135 Записывает в GetMouseButtonStateFunc значение MoveTemp(ButtonFunc)
```

<a id="sym-1443052"></a>

## UAnyButtonInputBehavior::GetButtonStateFunc

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/AnyButtonInputBehavior.cpp, строка 140 · function

```
FDeviceButtonState UAnyButtonInputBehavior::GetButtonStateFunc(const FInputDeviceState & Input)
```

AST · строки 140–147

```
142 Если (ActiveDevice == EInputDevices::Mouse)
144   Возвращает GetMouseButtonStateFunc(Input)
146 Возвращает FDeviceButtonState()
```

<a id="sym-1443053"></a>

## UClickDragInputBehavior::UClickDragInputBehavior

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/ClickDragBehavior.cpp, строка 11 · function

```
UClickDragInputBehavior::UClickDragInputBehavior()
```

AST · строки 11–13

```
12 Пустое тело функции.
```

<a id="sym-1443054"></a>

## UClickDragInputBehavior::Initialize

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/ClickDragBehavior.cpp, строка 16 · function

```
void UClickDragInputBehavior::Initialize(IClickDragBehaviorTarget * TargetIn)
```

AST · строки 16–20

```
18 Вызывает check(TargetIn != nullptr)
19 Записывает в this->Target значение TargetIn
```

<a id="sym-1443055"></a>

## UClickDragInputBehavior::GetPriority

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/ClickDragBehavior.cpp, строка 22 · function

```
FInputCapturePriority UClickDragInputBehavior::GetPriority()
```

AST · строки 22–32

```
24 Объявляет — const FInputCapturePriority BasePriority = Super::GetPriority();
26 Если (UE::ITF::Private::UseInputBindingComplexity())
28   Возвращает BasePriority.ApplyBindingComplexity(Modifiers.GetActiveModifierCount())
31 Возвращает BasePriority
```

<a id="sym-1443056"></a>

## UClickDragInputBehavior::WantsCapture

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/ClickDragBehavior.cpp, строка 34 · function

```
FInputCaptureRequest UClickDragInputBehavior::WantsCapture(const FInputDeviceState & Input)
```

AST · строки 34–48

```
36 Записывает в bInClickDrag значение false
38 Если (IsPressed(Input) && (ModifierCheckFunc == nullptr || ModifierCheckFunc(Input)) )
40   Объявляет — FInputRayHit HitResult = Target->CanBeginClickDragSequence(GetDeviceRay(Input));
41   Если (HitResult.bHit)
43     Вызывает Modifiers.CacheModifierState(Input)
44     Возвращает FInputCaptureRequest::Begin(this, EInputCaptureSide::Any, HitResult.HitDepth)
47 Возвращает FInputCaptureRequest::Ignore()
```

<a id="sym-1443057"></a>

## UClickDragInputBehavior::BeginCapture

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/ClickDragBehavior.cpp, строка 51 · function

```
FInputCaptureUpdate UClickDragInputBehavior::BeginCapture(const FInputDeviceState & Input,EInputCaptureSide Side)
```

AST · строки 51–57

```
53 Вызывает Modifiers.UpdateModifiers(Input, Target)
54 Вызывает OnClickPressInternal(Input, Side)
55 Записывает в bInClickDrag значение true
56 Возвращает FInputCaptureUpdate::Begin(this, EInputCaptureSide::Any)
```

<a id="sym-1443058"></a>

## UClickDragInputBehavior::UpdateCapture

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/ClickDragBehavior.cpp, строка 60 · function

```
FInputCaptureUpdate UClickDragInputBehavior::UpdateCapture(const FInputDeviceState & Input,const FInputCaptureData & Data)
```

AST · строки 60–85

```
62 Если (bUpdateModifiersDuringDrag)
64   Вызывает Modifiers.UpdateModifiers(Input, Target)
69 Если ((GetSupportedDevices() & Input.InputDevice) == EInputDevices::None)
71   Возвращает FInputCaptureUpdate::Continue()
74 Если (IsReleased(Input))
76   Вызывает OnClickReleaseInternal(Input, Data)
77   Записывает в bInClickDrag значение false
78   Возвращает FInputCaptureUpdate::End()
80 Иначе
82   Вызывает OnClickDragInternal(Input, Data)
83   Возвращает FInputCaptureUpdate::Continue()
```

<a id="sym-1443059"></a>

## UClickDragInputBehavior::ForceEndCapture

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/ClickDragBehavior.cpp, строка 88 · function

```
void UClickDragInputBehavior::ForceEndCapture(const FInputCaptureData & Data)
```

AST · строки 88–92

```
90 Вызывает Target->OnTerminateDragSequence()
91 Записывает в bInClickDrag значение false
```

<a id="sym-1443060"></a>

## UClickDragInputBehavior::OnClickPressInternal

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/ClickDragBehavior.cpp, строка 96 · function

```
void UClickDragInputBehavior::OnClickPressInternal(const FInputDeviceState & Input,EInputCaptureSide Side)
```

AST · строки 96–99

```
98 Вызывает Target->OnClickPress(GetDeviceRay(Input))
```

<a id="sym-1443061"></a>

## UClickDragInputBehavior::OnClickDragInternal

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/ClickDragBehavior.cpp, строка 101 · function

```
void UClickDragInputBehavior::OnClickDragInternal(const FInputDeviceState & Input,const FInputCaptureData & Data)
```

AST · строки 101–104

```
103 Вызывает Target->OnClickDrag(GetDeviceRay(Input))
```

<a id="sym-1443062"></a>

## UClickDragInputBehavior::OnClickReleaseInternal

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/ClickDragBehavior.cpp, строка 106 · function

```
void UClickDragInputBehavior::OnClickReleaseInternal(const FInputDeviceState & Input,const FInputCaptureData & Data)
```

AST · строки 106–109

```
108 Вызывает Target->OnClickRelease(GetDeviceRay(Input))
```

<a id="sym-1443063"></a>

## UDoubleClickInputBehavior::UDoubleClickInputBehavior

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/DoubleClickBehavior.cpp, строка 8 · function

```
UDoubleClickInputBehavior::UDoubleClickInputBehavior()
```

Выполняет присваивание HitTestOnRelease из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 8–11

```
10 Записывает в HitTestOnRelease значение true
```

<a id="sym-1443064"></a>

## UDoubleClickInputBehavior::WantsCapture

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/DoubleClickBehavior.cpp, строка 14 · function

```
FInputCaptureRequest UDoubleClickInputBehavior::WantsCapture(const FInputDeviceState & Input)
```

AST · строки 14–26

```
16 Если (IsDoubleClicked(Input) && (ModifierCheckFunc == nullptr || ModifierCheckFunc(Input)) )
18   Объявляет — FInputRayHit HitResult = Target->IsHitByClick(GetDeviceRay(Input));
19   Если (HitResult.bHit)
21     Вызывает Modifiers.CacheModifierState(Input)
22     Возвращает FInputCaptureRequest::Begin(this, EInputCaptureSide::Any, HitResult.HitDepth)
25 Возвращает FInputCaptureRequest::Ignore()
```

<a id="sym-1443065"></a>

## UKeyAsModifierInputBehavior::UKeyAsModifierInputBehavior

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/KeyAsModifierInputBehavior.cpp, строка 7 · function

```
UKeyAsModifierInputBehavior::UKeyAsModifierInputBehavior()
```

AST · строки 7–9

```
8 Пустое тело функции.
```

<a id="sym-1443066"></a>

## UKeyAsModifierInputBehavior::Initialize

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/KeyAsModifierInputBehavior.cpp, строка 11 · function

```
void UKeyAsModifierInputBehavior::Initialize(IModifierToggleBehaviorTarget * TargetIn,int ModifierID,const FKey & ModifierKeyIn)
```

AST · строки 11–17

```
13 Вызывает Initialize(TargetIn, ModifierID, [ModifierKeyIn](const FInputDeviceState& Input) { return (ModifierKeyIn == EKeys::AnyKey || Input.Keyboard.ActiveKey.Button == ModifierKeyIn) && Input.Keyboard.ActiveKey.bPressed; })
```

<a id="sym-1443067"></a>

## UKeyAsModifierInputBehavior::Initialize::__anon7a8231380102

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/KeyAsModifierInputBehavior.cpp, строка 14 · function

```
UKeyAsModifierInputBehavior::Initialize::__anon7a8231380102(const FInputDeviceState& Input)
```

Лямбда AST · строки 14–16

```
13 Захват лямбды — [ModifierKeyIn]
15 Возвращает (ModifierKeyIn == EKeys::AnyKey || Input.Keyboard.ActiveKey.Button == ModifierKeyIn) && Input.Keyboard.ActiveKey.bPressed
```

<a id="sym-1443068"></a>

## UKeyAsModifierInputBehavior::Initialize

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/KeyAsModifierInputBehavior.cpp, строка 19 · function

```
void UKeyAsModifierInputBehavior::Initialize(IModifierToggleBehaviorTarget * TargetIn,int ModifierID,TFunction<bool (const FInputDeviceState &)> ModifierCheckFunc)
```

AST · строки 19–23

```
21 Записывает в this->Target значение TargetIn
22 Вызывает Modifiers.RegisterModifier(ModifierID, ModifierCheckFunc)
```

<a id="sym-1443069"></a>

## UKeyAsModifierInputBehavior::WantsCapture

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/KeyAsModifierInputBehavior.cpp, строка 25 · function

```
FInputCaptureRequest UKeyAsModifierInputBehavior::WantsCapture(const FInputDeviceState & Input)
```

AST · строки 25–29

```
27 Вызывает Modifiers.UpdateModifiers(Input, Target)
28 Возвращает FInputCaptureRequest::Ignore()
```

<a id="sym-1443070"></a>

## UKeyAsModifierInputBehavior::BeginCapture

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/KeyAsModifierInputBehavior.cpp, строка 32 · function

```
FInputCaptureUpdate UKeyAsModifierInputBehavior::BeginCapture(const FInputDeviceState & Input,EInputCaptureSide Side)
```

Возвращает результат FInputCaptureUpdate::End без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает FInputCaptureUpdate::End()
```

<a id="sym-1443071"></a>

## UKeyAsModifierInputBehavior::UpdateCapture

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/KeyAsModifierInputBehavior.cpp, строка 38 · function

```
FInputCaptureUpdate UKeyAsModifierInputBehavior::UpdateCapture(const FInputDeviceState & Input,const FInputCaptureData & Data)
```

Возвращает результат FInputCaptureUpdate::End без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает FInputCaptureUpdate::End()
```

<a id="sym-1443072"></a>

## UKeyAsModifierInputBehavior::WantsForceEndCapture

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/KeyAsModifierInputBehavior.cpp, строка 43 · function

```
bool UKeyAsModifierInputBehavior::WantsForceEndCapture()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 43–46

```
45 Возвращает true
```

<a id="sym-1443073"></a>

## UKeyAsModifierInputBehavior::ForceEndCapture

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/KeyAsModifierInputBehavior.cpp, строка 48 · function

```
void UKeyAsModifierInputBehavior::ForceEndCapture(const FInputCaptureData & Data)
```

AST · строки 48–54

```
50 Если (Target)
52   Вызывает Target->OnForceEndCapture()
```

<a id="sym-1443074"></a>

## UKeyInputBehavior::UKeyInputBehavior

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/KeyInputBehavior.cpp, строка 8 · function

```
UKeyInputBehavior::UKeyInputBehavior()
```

AST · строки 8–10

```
9 Пустое тело функции.
```

<a id="sym-1443075"></a>

## UKeyInputBehavior::Initialize

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/KeyInputBehavior.cpp, строка 12 · function

```
void UKeyInputBehavior::Initialize(IKeyInputBehaviorTarget * TargetIn,const FKey & KeyIn)
```

AST · строки 12–18

```
14 Записывает в this->Target значение TargetIn
15 Вызывает this->TargetKeys.Add(KeyIn)
16 Вызывает InitializeKeyActivations()
```

<a id="sym-1443076"></a>

## UKeyInputBehavior::Initialize

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/KeyInputBehavior.cpp, строка 20 · function

```
void UKeyInputBehavior::Initialize(IKeyInputBehaviorTarget * TargetIn,const TArray<FKey> & KeysIn)
```

AST · строки 20–29

```
22 Записывает в Target значение TargetIn
24 Записывает в TargetKeys значение KeysIn
25 Вызывает TargetKeys.Sort()
26 Вызывает TargetKeys.SetNum(Algo::Unique(TargetKeys))
28 Вызывает InitializeKeyActivations()
```

<a id="sym-1443077"></a>

## UKeyInputBehavior::WantsCapture

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/KeyInputBehavior.cpp, строка 31 · function

```
FInputCaptureRequest UKeyInputBehavior::WantsCapture(const FInputDeviceState & Input)
```

AST · строки 31–45

```
33 Если (bAlwaysUpdateModifiers)
35   Вызывает Modifiers.UpdateModifiers(Input, Target)
38 Вызывает InitializeKeyActivations()
40 Если (IsTargetedKey(Input) && (ModifierCheckFunc == nullptr || ModifierCheckFunc(Input)))
42   Возвращает FInputCaptureRequest::Begin(this, EInputCaptureSide::Any)
44 Возвращает FInputCaptureRequest::Ignore()
```

<a id="sym-1443078"></a>

## UKeyInputBehavior::BeginCapture

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/KeyInputBehavior.cpp, строка 48 · function

```
FInputCaptureUpdate UKeyInputBehavior::BeginCapture(const FInputDeviceState & Input,EInputCaptureSide Side)
```

AST · строки 48–60

```
50 Вызывает Modifiers.UpdateModifiers(Input, Target)
51 Вызывает UpdateActivations(Input, !bRequireAllKeys)
53 Если ((bRequireAllKeys && AreAllKeysPressed()))
55   Вызывает OnKeyPressedInternal(Input)
56   Записывает в bAllKeysSeenPressed значение true
59 Возвращает FInputCaptureUpdate::Begin(this, EInputCaptureSide::Any)
```

<a id="sym-1443079"></a>

## UKeyInputBehavior::UpdateCapture

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/KeyInputBehavior.cpp, строка 63 · function

```
FInputCaptureUpdate UKeyInputBehavior::UpdateCapture(const FInputDeviceState & Input,const FInputCaptureData & Data)
```

AST · строки 63–93

```
65 Вызывает Modifiers.UpdateModifiers(Input, Target)
66 Объявляет — bool bRelevantKey = UpdateActivations(Input, !bRequireAllKeys);
68 Если (!bRelevantKey)
70   Возвращает FInputCaptureUpdate::Continue()
73 Если (bRequireAllKeys && AreAllKeysPressed())
75   Вызывает OnKeyPressedInternal(Input)
76   Записывает в bAllKeysSeenPressed значение true
77   Возвращает FInputCaptureUpdate::Continue()
80 Если (bRequireAllKeys && (!AreAllKeysPressed() && bAllKeysSeenPressed) )
82   Вызывает OnKeyReleasedInternal(Input)
83   Записывает в bAllKeysSeenPressed значение false
84   Возвращает FInputCaptureUpdate::End()
87 Если (!bRequireAllKeys && !IsAnyKeyPressed())
89   Возвращает FInputCaptureUpdate::End()
92 Возвращает FInputCaptureUpdate::Continue()
```

<a id="sym-1443080"></a>

## UKeyInputBehavior::ForceEndCapture

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/KeyInputBehavior.cpp, строка 95 · function

```
void UKeyInputBehavior::ForceEndCapture(const FInputCaptureData & Data)
```

AST · строки 95–101

```
97 Если (Target && (bAllKeysSeenPressed || !bRequireAllKeys))
99   Вызывает Target->OnForceEndCapture()
```

<a id="sym-1443081"></a>

## UKeyInputBehavior::WantsForceEndCapture

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/KeyInputBehavior.cpp, строка 103 · function

```
bool UKeyInputBehavior::WantsForceEndCapture()
```

AST · строки 103–106

```
105 Возвращает bAlwaysUpdateModifiers
```

<a id="sym-1443082"></a>

## UKeyInputBehavior::IsKeyPressed

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/KeyInputBehavior.cpp, строка 108 · function

```
bool UKeyInputBehavior::IsKeyPressed(FKey InKey) const
```

AST · строки 108–116

```
110 Объявляет — const int32 KeyIndex = TargetKeys.Find(InKey);
111 Если (KeyIndex > -1)
113   Возвращает KeyActivations[KeyIndex]
115 Возвращает false
```

<a id="sym-1443083"></a>

## UKeyInputBehavior::OnKeyPressedInternal

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/KeyInputBehavior.cpp, строка 118 · function

```
void UKeyInputBehavior::OnKeyPressedInternal(const FInputDeviceState & Input)
```

AST · строки 118–124

```
120 Если (Target)
122   Вызывает Target->OnKeyPressed(Input.Keyboard.ActiveKey.Button)
```

<a id="sym-1443084"></a>

## UKeyInputBehavior::OnKeyReleasedInternal

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/KeyInputBehavior.cpp, строка 126 · function

```
void UKeyInputBehavior::OnKeyReleasedInternal(const FInputDeviceState & Input)
```

AST · строки 126–132

```
128 Если (Target)
130   Вызывает Target->OnKeyReleased(Input.Keyboard.ActiveKey.Button)
```

<a id="sym-1443085"></a>

## UKeyInputBehavior::InitializeKeyActivations

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/KeyInputBehavior.cpp, строка 134 · function

```
void UKeyInputBehavior::InitializeKeyActivations()
```

AST · строки 134–141

```
136 Вызывает KeyActivations.SetNum(TargetKeys.Num())
137 Перебор — for (bool& Activation : KeyActivations)
139   Записывает в Activation значение false
```

<a id="sym-1443086"></a>

## UKeyInputBehavior::IsTargetedKey

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/KeyInputBehavior.cpp, строка 143 · function

```
bool UKeyInputBehavior::IsTargetedKey(const FInputDeviceState & Input)
```

AST · строки 143–148

```
145 Возвращает (Input.InputDevice == EInputDevices::Keyboard) && (Input.Keyboard.ActiveKey.bPressed) && (TargetKeys.Contains(Input.Keyboard.ActiveKey.Button))
```

<a id="sym-1443087"></a>

## UKeyInputBehavior::UpdateActivations

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/KeyInputBehavior.cpp, строка 150 · function

```
bool UKeyInputBehavior::UpdateActivations(const FInputDeviceState & Input,bool bEmitOnChange)
```

AST · строки 150–180

```
152 Если ((Input.InputDevice == EInputDevices::Keyboard) && (Input.Keyboard.ActiveKey.bPressed))
154   Объявляет — int32 KeyIndex = TargetKeys.Find(Input.Keyboard.ActiveKey.Button);
155   Если (KeyIndex > -1)
157     Записывает в KeyActivations[KeyIndex] значение true
158     Если (bEmitOnChange)
160       Вызывает OnKeyPressedInternal(Input)
162     Возвращает true
165 Если ((Input.InputDevice == EInputDevices::Keyboard) && (Input.Keyboard.ActiveKey.bReleased))
167   Объявляет — int32 KeyIndex = TargetKeys.Find(Input.Keyboard.ActiveKey.Button);
168   Если (KeyIndex > -1)
170     Записывает в KeyActivations[KeyIndex] значение false
171     Если (bEmitOnChange)
173       Вызывает OnKeyReleasedInternal(Input)
175     Возвращает true
179 Возвращает false
```

<a id="sym-1443088"></a>

## UKeyInputBehavior::IsAnyKeyPressed

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/KeyInputBehavior.cpp, строка 182 · function

```
bool UKeyInputBehavior::IsAnyKeyPressed() const
```

Возвращает результат KeyActivations.Contains с аргументами true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 182–185

```
184 Возвращает KeyActivations.Contains(true)
```

<a id="sym-1443089"></a>

## UKeyInputBehavior::AreAllKeysPressed

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/KeyInputBehavior.cpp, строка 187 · function

```
bool UKeyInputBehavior::AreAllKeysPressed() const
```

AST · строки 187–190

```
189 Возвращает !KeyActivations.Contains(false)
```

<a id="sym-1443090"></a>

## UMouseHoverBehavior::UMouseHoverBehavior

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/MouseHoverBehavior.cpp, строка 8 · function

```
UMouseHoverBehavior::UMouseHoverBehavior()
```

Выполняет присваивание Target из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 8–11

```
10 Записывает в Target значение nullptr
```

<a id="sym-1443091"></a>

## UMouseHoverBehavior::GetSupportedDevices

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/MouseHoverBehavior.cpp, строка 13 · function

```
EInputDevices UMouseHoverBehavior::GetSupportedDevices()
```

AST · строки 13–16

```
15 Возвращает EInputDevices::Mouse
```

<a id="sym-1443092"></a>

## UMouseHoverBehavior::Initialize

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/MouseHoverBehavior.cpp, строка 18 · function

```
void UMouseHoverBehavior::Initialize(IHoverBehaviorTarget * TargetIn)
```

Выполняет присваивание this->Target из TargetIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 18–21

```
20 Записывает в this->Target значение TargetIn
```

<a id="sym-1443093"></a>

## UMouseHoverBehavior::WantsHoverEvents

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/MouseHoverBehavior.cpp, строка 23 · function

```
bool UMouseHoverBehavior::WantsHoverEvents()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 23–26

```
25 Возвращает true
```

<a id="sym-1443094"></a>

## UMouseHoverBehavior::WantsHoverCapture

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/MouseHoverBehavior.cpp, строка 29 · function

```
FInputCaptureRequest UMouseHoverBehavior::WantsHoverCapture(const FInputDeviceState & InputState)
```

AST · строки 29–42

```
31 Если (Target != nullptr && ((HoverModifierCheckFunc == nullptr || HoverModifierCheckFunc(InputState))) )
33   Вызывает Modifiers.UpdateModifiers(InputState, Target)
35   Объявляет — FInputRayHit Hit = Target->BeginHoverSequenceHitTest(FInputDeviceRay(InputState));
36   Если (Hit.bHit)
38     Возвращает FInputCaptureRequest::Begin(this, EInputCaptureSide::Any, Hit.HitDepth)
41 Возвращает FInputCaptureRequest::Ignore()
```

<a id="sym-1443095"></a>

## UMouseHoverBehavior::BeginHoverCapture

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/MouseHoverBehavior.cpp, строка 44 · function

```
FInputCaptureUpdate UMouseHoverBehavior::BeginHoverCapture(const FInputDeviceState & InputState,EInputCaptureSide eSide)
```

AST · строки 44–50

```
46 Вызывает check(Target != nullptr)
47 Вызывает Modifiers.UpdateModifiers(InputState, Target)
48 Вызывает Target->OnBeginHover(FInputDeviceRay(InputState))
49 Возвращает FInputCaptureUpdate::Begin(this, eSide)
```

<a id="sym-1443096"></a>

## UMouseHoverBehavior::UpdateHoverCapture

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/MouseHoverBehavior.cpp, строка 52 · function

```
FInputCaptureUpdate UMouseHoverBehavior::UpdateHoverCapture(const FInputDeviceState & InputState)
```

AST · строки 52–68

```
54 Вызывает check(Target != nullptr)
55 Вызывает Modifiers.UpdateModifiers(InputState, Target)
58 Если ((GetSupportedDevices() & InputState.InputDevice) == EInputDevices::None)
60   Возвращает FInputCaptureUpdate::Continue()
63 Если (Target->OnUpdateHover(FInputDeviceRay(InputState)))
65   Возвращает FInputCaptureUpdate::Continue()
67 Возвращает FInputCaptureUpdate::End()
```

<a id="sym-1443097"></a>

## UMouseHoverBehavior::EndHoverCapture

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/MouseHoverBehavior.cpp, строка 70 · function

```
void UMouseHoverBehavior::EndHoverCapture()
```

AST · строки 70–74

```
72 Вызывает check(Target != nullptr)
73 Вызывает Target->OnEndHover()
```

<a id="sym-1443098"></a>

## UMouseWheelInputBehavior::UMouseWheelInputBehavior

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/MouseWheelBehavior.cpp, строка 7 · function

```
UMouseWheelInputBehavior::UMouseWheelInputBehavior()
```

AST · строки 7–9

```
8 Пустое тело функции.
```

<a id="sym-1443099"></a>

## UMouseWheelInputBehavior::Initialize

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/MouseWheelBehavior.cpp, строка 11 · function

```
void UMouseWheelInputBehavior::Initialize(IMouseWheelBehaviorTarget * TargetIn)
```

Выполняет присваивание this->Target из TargetIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 11–14

```
13 Записывает в this->Target значение TargetIn
```

<a id="sym-1443100"></a>

## UMouseWheelInputBehavior::WantsCapture

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/MouseWheelBehavior.cpp, строка 16 · function

```
FInputCaptureRequest UMouseWheelInputBehavior::WantsCapture(const FInputDeviceState & Input)
```

AST · строки 16–27

```
18 Если (Input.Mouse.WheelDelta != 0 && (ModifierCheckFunc == nullptr || ModifierCheckFunc(Input)))
20   Объявляет — FInputRayHit HitResult = Target->ShouldRespondToMouseWheel(FInputDeviceRay(Input));
21   Если (HitResult.bHit)
23     Возвращает FInputCaptureRequest::Begin(this, EInputCaptureSide::Any, HitResult.HitDepth)
26 Возвращает FInputCaptureRequest::Ignore()
```

<a id="sym-1443101"></a>

## UMouseWheelInputBehavior::BeginCapture

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/MouseWheelBehavior.cpp, строка 30 · function

```
FInputCaptureUpdate UMouseWheelInputBehavior::BeginCapture(const FInputDeviceState & Input,EInputCaptureSide eSide)
```

AST · строки 30–46

```
32 Вызывает check(Input.Mouse.WheelDelta != 0)
34 Вызывает Modifiers.UpdateModifiers(Input, Target)
36 Если (Input.Mouse.WheelDelta > 0)
38   Вызывает Target->OnMouseWheelScrollUp(Input)
40 Иначе
42   Вызывает Target->OnMouseWheelScrollDown(Input)
45 Возвращает FInputCaptureUpdate::Begin(this, EInputCaptureSide::Any)
```

<a id="sym-1443102"></a>

## UMouseWheelInputBehavior::UpdateCapture

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/MouseWheelBehavior.cpp, строка 49 · function

```
FInputCaptureUpdate UMouseWheelInputBehavior::UpdateCapture(const FInputDeviceState & Input,const FInputCaptureData & Data)
```

Возвращает результат FInputCaptureUpdate::End без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 49–52

```
51 Возвращает FInputCaptureUpdate::End()
```

<a id="sym-1443103"></a>

## UMouseWheelInputBehavior::ForceEndCapture

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/MouseWheelBehavior.cpp, строка 55 · function

```
void UMouseWheelInputBehavior::ForceEndCapture(const FInputCaptureData & data)
```

AST · строки 55–58

```
56 Пустое тело функции.
```

<a id="sym-1443104"></a>

## UMouseWheelModifierInputBehavior::WantsCapture

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/MouseWheelModifierInputBehavior.cpp, строка 7 · function

```
FInputCaptureRequest UMouseWheelModifierInputBehavior::WantsCapture(const FInputDeviceState & InputState)
```

AST · строки 7–22

```
9 Если (InputState.Mouse.WheelDelta != 0 && (ModifierCheckFunc == nullptr || ModifierCheckFunc(InputState)))
11   Если (InputState.Mouse.WheelDelta > 0)
13     Вызывает Target->OnMouseWheelScrollUp(InputState)
15   Иначе
17     Вызывает Target->OnMouseWheelScrollDown(InputState)
21 Возвращает FInputCaptureRequest::Ignore()
```

<a id="sym-1443105"></a>

## UMultiClickSequenceInputBehavior::UMultiClickSequenceInputBehavior

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/MultiClickSequenceInputBehavior.cpp, строка 9 · function

```
UMultiClickSequenceInputBehavior::UMultiClickSequenceInputBehavior()
```

AST · строки 9–11

```
10 Пустое тело функции.
```

<a id="sym-1443106"></a>

## UMultiClickSequenceInputBehavior::Initialize

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/MultiClickSequenceInputBehavior.cpp, строка 14 · function

```
void UMultiClickSequenceInputBehavior::Initialize(IClickSequenceBehaviorTarget * TargetIn)
```

Выполняет присваивание this->Target из TargetIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 14–17

```
16 Записывает в this->Target значение TargetIn
```

<a id="sym-1443107"></a>

## UMultiClickSequenceInputBehavior::WantsCapture

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/MultiClickSequenceInputBehavior.cpp, строка 19 · function

```
FInputCaptureRequest UMultiClickSequenceInputBehavior::WantsCapture(const FInputDeviceState & input)
```

AST · строки 19–48

```
21 Если (!Target)
23   Возвращает FInputCaptureRequest::Ignore()
26 Если (IsPressed(input))
28   Выбор ветви — switch (State)
30     Ветка ESequenceState::NotStarted
32       Если ((ModifierCheckFunc == nullptr || ModifierCheckFunc(input)) && Target->CanBeginClickSequence(GetDeviceRay(input)))
35         Возвращает FInputCaptureRequest::Begin(this, EInputCaptureSide::Any)
37       Выходит из ближайшего цикла или switch — break;
39     Ветка ESequenceState::WaitingForNextClick
42       Возвращает FInputCaptureRequest::Begin(this, EInputCaptureSide::Any)
47 Возвращает FInputCaptureRequest::Ignore()
```

<a id="sym-1443108"></a>

## UMultiClickSequenceInputBehavior::BeginCapture

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/MultiClickSequenceInputBehavior.cpp, строка 51 · function

```
FInputCaptureUpdate UMultiClickSequenceInputBehavior::BeginCapture(const FInputDeviceState & input,EInputCaptureSide eSide)
```

AST · строки 51–56

```
53 Вызывает check(Target)
55 Возвращает FInputCaptureUpdate::Begin(this, EInputCaptureSide::Any)
```

<a id="sym-1443109"></a>

## UMultiClickSequenceInputBehavior::UpdateCapture

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/MultiClickSequenceInputBehavior.cpp, строка 59 · function

```
FInputCaptureUpdate UMultiClickSequenceInputBehavior::UpdateCapture(const FInputDeviceState & input,const FInputCaptureData & data)
```

AST · строки 59–111

```
61 Вызывает check(Target)
63 Вызывает Modifiers.UpdateModifiers(input, Target)
67 Если (!input.IsFromDevice(GetSupportedDevices()))
69   Возвращает FInputCaptureUpdate::Continue()
73 Если (State == ESequenceState::WaitingForNextClick && Target->RequestAbortClickSequence())
75   Вызывает Target->OnTerminateClickSequence()
76   Записывает в State значение ESequenceState::NotStarted
77   Возвращает FInputCaptureUpdate::End()
81 Если (IsReleased(input))
83   Выбор ветви — switch (State)
85     Ветка ESequenceState::NotStarted
88       Если (Target->CanBeginClickSequence(GetDeviceRay(input)))
90         Вызывает Target->OnBeginClickSequence(GetDeviceRay(input))
91         Записывает в State значение ESequenceState::WaitingForNextClick
93       Выходит из ближайшего цикла или switch — break;
95     Ветка ESequenceState::WaitingForNextClick
97       Объявляет — bool bContinue = Target->OnNextSequenceClick(GetDeviceRay(input));
98       Если (!bContinue)
101         Записывает в State значение ESequenceState::NotStarted
103       Выходит из ближайшего цикла или switch — break;
108   Возвращает FInputCaptureUpdate::End()
110 Возвращает FInputCaptureUpdate::Continue()
```

<a id="sym-1443110"></a>

## UMultiClickSequenceInputBehavior::ForceEndCapture

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/MultiClickSequenceInputBehavior.cpp, строка 113 · function

```
void UMultiClickSequenceInputBehavior::ForceEndCapture(const FInputCaptureData & data)
```

AST · строки 113–120

```
116 Если (Target && State == ESequenceState::WaitingForNextClick)
118   Вызывает Target->OnTerminateClickSequence()
```

<a id="sym-1443111"></a>

## UMultiClickSequenceInputBehavior::WantsHoverEvents

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/MultiClickSequenceInputBehavior.cpp, строка 122 · function

```
bool UMultiClickSequenceInputBehavior::WantsHoverEvents()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 122–125

```
124 Возвращает true
```

<a id="sym-1443112"></a>

## UMultiClickSequenceInputBehavior::WantsHoverCapture

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/MultiClickSequenceInputBehavior.cpp, строка 127 · function

```
FInputCaptureRequest UMultiClickSequenceInputBehavior::WantsHoverCapture(const FInputDeviceState & InputState)
```

AST · строки 127–130

```
129 Возвращает (Target != nullptr) && ((HoverModifierCheckFunc == nullptr || HoverModifierCheckFunc(InputState))) ? FInputCaptureRequest::Begin(this, EInputCaptureSide::Any) : FInputCaptureRequest::Ignore()
```

<a id="sym-1443113"></a>

## UMultiClickSequenceInputBehavior::BeginHoverCapture

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/MultiClickSequenceInputBehavior.cpp, строка 132 · function

```
FInputCaptureUpdate UMultiClickSequenceInputBehavior::BeginHoverCapture(const FInputDeviceState & InputState,EInputCaptureSide eSide)
```

AST · строки 132–137

```
134 Вызывает check(Target)
136 Возвращает FInputCaptureUpdate::Begin(this, EInputCaptureSide::Any)
```

<a id="sym-1443114"></a>

## UMultiClickSequenceInputBehavior::UpdateHoverCapture

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/MultiClickSequenceInputBehavior.cpp, строка 139 · function

```
FInputCaptureUpdate UMultiClickSequenceInputBehavior::UpdateHoverCapture(const FInputDeviceState & InputState)
```

AST · строки 139–176

```
141 Вызывает check(Target)
143 Вызывает Modifiers.UpdateModifiers(InputState, Target)
147 Если (!InputState.IsFromDevice(GetSupportedDevices()))
149   Возвращает FInputCaptureUpdate::Continue()
153 Если (State == ESequenceState::WaitingForNextClick && Target->RequestAbortClickSequence())
155   Вызывает Target->OnTerminateClickSequence()
156   Записывает в State значение ESequenceState::NotStarted
157   Возвращает FInputCaptureUpdate::End()
161 Выбор ветви — switch (State)
163   Ветка ESequenceState::NotStarted
165     Вызывает Target->OnBeginSequencePreview(FInputDeviceRay(InputState.Mouse.WorldRay, InputState.Mouse.Position2D))
166     Выходит из ближайшего цикла или switch — break;
168   Ветка ESequenceState::WaitingForNextClick
170     Вызывает Target->OnNextSequencePreview(FInputDeviceRay(InputState.Mouse.WorldRay, InputState.Mouse.Position2D))
171     Выходит из ближайшего цикла или switch — break;
175 Возвращает FInputCaptureUpdate::Continue()
```

<a id="sym-1443115"></a>

## UMultiClickSequenceInputBehavior::EndHoverCapture

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/MultiClickSequenceInputBehavior.cpp, строка 179 · function

```
void UMultiClickSequenceInputBehavior::EndHoverCapture()
```

AST · строки 179–182

```
180 Пустое тело функции.
```

<a id="sym-1443116"></a>

## USingleClickInputBehavior::USingleClickInputBehavior

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/SingleClickBehavior.cpp, строка 11 · function

```
USingleClickInputBehavior::USingleClickInputBehavior()
```

Выполняет присваивание HitTestOnRelease из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 11–14

```
13 Записывает в HitTestOnRelease значение true
```

<a id="sym-1443117"></a>

## USingleClickInputBehavior::Initialize

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/SingleClickBehavior.cpp, строка 17 · function

```
void USingleClickInputBehavior::Initialize(IClickBehaviorTarget * TargetIn)
```

Выполняет присваивание this->Target из TargetIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 17–20

```
19 Записывает в this->Target значение TargetIn
```

<a id="sym-1443118"></a>

## USingleClickInputBehavior::GetPriority

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/SingleClickBehavior.cpp, строка 23 · function

```
FInputCapturePriority USingleClickInputBehavior::GetPriority()
```

AST · строки 23–33

```
25 Объявляет — const FInputCapturePriority BasePriority = Super::GetPriority();
27 Если (UE::ITF::Private::UseInputBindingComplexity())
29   Возвращает BasePriority.ApplyBindingComplexity(Modifiers.GetActiveModifierCount())
32 Возвращает BasePriority
```

<a id="sym-1443119"></a>

## USingleClickInputBehavior::WantsCapture

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/SingleClickBehavior.cpp, строка 36 · function

```
FInputCaptureRequest USingleClickInputBehavior::WantsCapture(const FInputDeviceState & Input)
```

AST · строки 36–48

```
38 Если (IsPressed(Input) && (ModifierCheckFunc == nullptr || ModifierCheckFunc(Input)) )
40   Объявляет — FInputRayHit HitResult = Target->IsHitByClick(GetDeviceRay(Input));
41   Если (HitResult.bHit)
43     Вызывает Modifiers.CacheModifierState(Input)
44     Возвращает FInputCaptureRequest::Begin(this, EInputCaptureSide::Any, HitResult.HitDepth)
47 Возвращает FInputCaptureRequest::Ignore()
```

<a id="sym-1443120"></a>

## USingleClickInputBehavior::BeginCapture

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/SingleClickBehavior.cpp, строка 51 · function

```
FInputCaptureUpdate USingleClickInputBehavior::BeginCapture(const FInputDeviceState & Input,EInputCaptureSide eSide)
```

AST · строки 51–55

```
53 Вызывает Modifiers.UpdateModifiers(Input, Target)
54 Возвращает FInputCaptureUpdate::Begin(this, EInputCaptureSide::Any)
```

<a id="sym-1443121"></a>

## USingleClickInputBehavior::UpdateCapture

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/SingleClickBehavior.cpp, строка 58 · function

```
FInputCaptureUpdate USingleClickInputBehavior::UpdateCapture(const FInputDeviceState & Input,const FInputCaptureData & Data)
```

AST · строки 58–73

```
60 Вызывает Modifiers.UpdateModifiers(Input, Target)
61 Если (IsReleased(Input))
63   Если (HitTestOnRelease == false || Target->IsHitByClick(GetDeviceRay(Input)).bHit )
66     Вызывает Clicked(Input, Data)
69   Возвращает FInputCaptureUpdate::End()
72 Возвращает FInputCaptureUpdate::Continue()
```

<a id="sym-1443122"></a>

## USingleClickInputBehavior::ForceEndCapture

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/SingleClickBehavior.cpp, строка 76 · function

```
void USingleClickInputBehavior::ForceEndCapture(const FInputCaptureData & data)
```

AST · строки 76–79

```
77 Пустое тело функции.
```

<a id="sym-1443123"></a>

## USingleClickInputBehavior::Clicked

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/SingleClickBehavior.cpp, строка 82 · function

```
void USingleClickInputBehavior::Clicked(const FInputDeviceState & input,const FInputCaptureData & data)
```

AST · строки 82–85

```
84 Вызывает Target->OnClicked(GetDeviceRay(input))
```

<a id="sym-1443124"></a>

## USingleClickOrDragInputBehavior::Initialize

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/SingleClickOrDragBehavior.cpp, строка 11 · function

```
void USingleClickOrDragInputBehavior::Initialize(IClickBehaviorTarget * ClickTargetIn,IClickDragBehaviorTarget * DragTargetIn)
```

AST · строки 11–15

```
13 Записывает в this->ClickTarget значение ClickTargetIn
14 Записывает в this->DragTarget значение DragTargetIn
```

<a id="sym-1443125"></a>

## USingleClickOrDragInputBehavior::SetDragTarget

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/SingleClickOrDragBehavior.cpp, строка 17 · function

```
void USingleClickOrDragInputBehavior::SetDragTarget(IClickDragBehaviorTarget * DragTargetIn)
```

AST · строки 17–23

```
19 Если ( ensure(!bInDrag) )
21   Записывает в this->DragTarget значение DragTargetIn
```

<a id="sym-1443126"></a>

## USingleClickOrDragInputBehavior::GetPriority

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/SingleClickOrDragBehavior.cpp, строка 25 · function

```
FInputCapturePriority USingleClickOrDragInputBehavior::GetPriority()
```

AST · строки 25–35

```
27 Объявляет — const FInputCapturePriority BasePriority = Super::GetPriority();
29 Если (UE::ITF::Private::UseInputBindingComplexity())
31   Возвращает BasePriority.ApplyBindingComplexity(Modifiers.GetActiveModifierCount())
34 Возвращает BasePriority
```

<a id="sym-1443127"></a>

## USingleClickOrDragInputBehavior::WantsCapture

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/SingleClickOrDragBehavior.cpp, строка 37 · function

```
FInputCaptureRequest USingleClickOrDragInputBehavior::WantsCapture(const FInputDeviceState & Input)
```

AST · строки 37–60

```
39 Записывает в bImmediatelyBeginDragInBeginCapture значение false
40 Если (IsPressed(Input) && (ModifierCheckFunc == nullptr || ModifierCheckFunc(Input)) )
42   Объявляет — FInputRayHit ClickHitResult = (ClickTarget) ? ClickTarget->IsHitByClick(GetDeviceRay(Input)) : FInputRayHit();
43   Если (ClickHitResult.bHit)
45     Вызывает Modifiers.CacheModifierState(Input)
46     Возвращает FInputCaptureRequest::Begin(this, EInputCaptureSide::Any, ClickHitResult.HitDepth)
48   Иначе
48     Если (bBeginDragIfClickTargetNotHit)
50       Объявляет — FInputRayHit DragHitResult = DragTarget->CanBeginClickDragSequence(GetDeviceRay(Input));
51       Если (DragHitResult.bHit)
53         Вызывает Modifiers.CacheModifierState(Input)
54         Записывает в bImmediatelyBeginDragInBeginCapture значение true
55         Возвращает FInputCaptureRequest::Begin(this, EInputCaptureSide::Any, DragHitResult.HitDepth)
59 Возвращает FInputCaptureRequest::Ignore()
```

<a id="sym-1443128"></a>

## USingleClickOrDragInputBehavior::BeginCapture

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/SingleClickOrDragBehavior.cpp, строка 62 · function

```
FInputCaptureUpdate USingleClickOrDragInputBehavior::BeginCapture(const FInputDeviceState & Input,EInputCaptureSide eSide)
```

AST · строки 62–88

```
64 Если ( ClickTarget != nullptr )
66   Вызывает Modifiers.UpdateModifiers(Input, ClickTarget)
68 Если ( DragTarget != nullptr )
70   Вызывает Modifiers.UpdateModifiers(Input, DragTarget)
73 Вызывает ensure(Input.IsFromDevice(EInputDevices::Mouse))
74 Записывает в MouseDownPosition2D значение Input.Mouse.Position2D
75 Записывает в MouseDownRay значение Input.Mouse.WorldRay
76 Записывает в CaptureSide значение eSide
77 Записывает в bInDrag значение false
81 Если (bImmediatelyBeginDragInBeginCapture)
83   Записывает в bInDrag значение true
84   Вызывает OnClickDragPressInternal(Input, CaptureSide)
87 Возвращает FInputCaptureUpdate::Begin(this, EInputCaptureSide::Any)
```

<a id="sym-1443129"></a>

## USingleClickOrDragInputBehavior::UpdateCapture

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/SingleClickOrDragBehavior.cpp, строка 91 · function

```
FInputCaptureUpdate USingleClickOrDragInputBehavior::UpdateCapture(const FInputDeviceState & Input,const FInputCaptureData & Data)
```

AST · строки 91–155

```
93 Если ( ClickTarget != nullptr )
95   Вызывает Modifiers.UpdateModifiers(Input, ClickTarget)
97 Если ( DragTarget != nullptr )
99   Вызывает Modifiers.UpdateModifiers(Input, DragTarget)
104 Если (!Input.IsFromDevice(GetSupportedDevices()))
106   Возвращает FInputCaptureUpdate::Continue()
110 Если (bInDrag == false)
112   Объявляет — float MouseMovement = static_cast<float>(FVector2D::Distance(Input.Mouse.Position2D, MouseDownPosition2D));
113   Если (MouseMovement > ClickDistanceThreshold)
115     Объявляет — FInputDeviceState StartInput = Input;
116     Записывает в StartInput.Mouse.Position2D значение MouseDownPosition2D
117     Записывает в StartInput.Mouse.WorldRay значение MouseDownRay
118     Если ( DragTarget )
120       Объявляет — FInputRayHit DragHitResult = DragTarget->CanBeginClickDragSequence(GetDeviceRay(StartInput));
121       Если (DragHitResult.bHit)
123         Записывает в bInDrag значение true
124         Вызывает OnClickDragPressInternal(StartInput, CaptureSide)
130 Если (IsReleased(Input))
132   Если (bInDrag)
134     Вызывает OnClickDragReleaseInternal(Input, Data)
135     Записывает в bInDrag значение false
137   Иначе
139     Если (ClickTarget && ClickTarget->IsHitByClick(GetDeviceRay(Input)).bHit )
141       Вызывает OnClickedInternal(Input, Data)
145   Возвращает FInputCaptureUpdate::End()
147 Иначе
149   Если (bInDrag)
151     Вызывает OnClickDragInternal(Input, Data)
153   Возвращает FInputCaptureUpdate::Continue()
```

<a id="sym-1443130"></a>

## USingleClickOrDragInputBehavior::ForceEndCapture

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/SingleClickOrDragBehavior.cpp, строка 158 · function

```
void USingleClickOrDragInputBehavior::ForceEndCapture(const FInputCaptureData & data)
```

AST · строки 158–170

```
160 Если (bInDrag)
162   Если ( DragTarget )
164     Вызывает DragTarget->OnTerminateDragSequence()
166   Записывает в bInDrag значение false
```

<a id="sym-1443131"></a>

## USingleClickOrDragInputBehavior::OnClickedInternal

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/SingleClickOrDragBehavior.cpp, строка 173 · function

```
void USingleClickOrDragInputBehavior::OnClickedInternal(const FInputDeviceState & input,const FInputCaptureData & data)
```

AST · строки 173–179

```
175 Если ( ClickTarget )
177   Вызывает ClickTarget->OnClicked(GetDeviceRay(input))
```

<a id="sym-1443132"></a>

## USingleClickOrDragInputBehavior::OnClickDragPressInternal

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/SingleClickOrDragBehavior.cpp, строка 183 · function

```
void USingleClickOrDragInputBehavior::OnClickDragPressInternal(const FInputDeviceState & Input,EInputCaptureSide Side)
```

AST · строки 183–189

```
185 Если ( DragTarget )
187   Вызывает DragTarget->OnClickPress(GetDeviceRay(Input))
```

<a id="sym-1443133"></a>

## USingleClickOrDragInputBehavior::OnClickDragInternal

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/SingleClickOrDragBehavior.cpp, строка 191 · function

```
void USingleClickOrDragInputBehavior::OnClickDragInternal(const FInputDeviceState & Input,const FInputCaptureData & Data)
```

AST · строки 191–197

```
193 Если ( DragTarget )
195   Вызывает DragTarget->OnClickDrag(GetDeviceRay(Input))
```

<a id="sym-1443134"></a>

## USingleClickOrDragInputBehavior::OnClickDragReleaseInternal

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/SingleClickOrDragBehavior.cpp, строка 199 · function

```
void USingleClickOrDragInputBehavior::OnClickDragReleaseInternal(const FInputDeviceState & Input,const FInputCaptureData & Data)
```

AST · строки 199–205

```
201 Если ( DragTarget )
203   Вызывает DragTarget->OnClickRelease(GetDeviceRay(Input))
```

<a id="sym-1443135"></a>

## USingleKeyCaptureBehavior::USingleKeyCaptureBehavior

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/SingleKeyCaptureBehavior.cpp, строка 7 · function

```
USingleKeyCaptureBehavior::USingleKeyCaptureBehavior()
```

AST · строки 7–9

```
8 Пустое тело функции.
```

<a id="sym-1443136"></a>

## USingleKeyCaptureBehavior::Initialize

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/SingleKeyCaptureBehavior.cpp, строка 11 · function

```
void USingleKeyCaptureBehavior::Initialize(IModifierToggleBehaviorTarget * TargetIn,int ModifierID,const FKey & ModifierKeyIn)
```

AST · строки 11–20

```
13 Записывает в this->Target значение TargetIn
14 Записывает в ModifierKey значение ModifierKeyIn
15 Объявляет — FKey TempKey = ModifierKeyIn;
16 Вызывает Modifiers.RegisterModifier(ModifierID, [TempKey](const FInputDeviceState& Input) { return (TempKey == EKeys::AnyKey || Input.Keyboard.ActiveKey.Button == TempKey) && Input.Keyboard.ActiveKey.bPressed; })
```

<a id="sym-1443137"></a>

## USingleKeyCaptureBehavior::Initialize::__anon19eaf55b0102

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/SingleKeyCaptureBehavior.cpp, строка 17 · function

```
USingleKeyCaptureBehavior::Initialize::__anon19eaf55b0102(const FInputDeviceState& Input)
```

Лямбда AST · строки 17–19

```
16 Захват лямбды — [TempKey]
18 Возвращает (TempKey == EKeys::AnyKey || Input.Keyboard.ActiveKey.Button == TempKey) && Input.Keyboard.ActiveKey.bPressed
```

<a id="sym-1443138"></a>

## USingleKeyCaptureBehavior::WantsCapture

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/SingleKeyCaptureBehavior.cpp, строка 22 · function

```
FInputCaptureRequest USingleKeyCaptureBehavior::WantsCapture(const FInputDeviceState & Input)
```

AST · строки 22–32

```
24 Если ((ModifierCheckFunc == nullptr || ModifierCheckFunc(Input)))
26   Если ((ModifierKey == EKeys::AnyKey || Input.Keyboard.ActiveKey.Button == ModifierKey) && Input.Keyboard.ActiveKey.bPressed)
28     Возвращает FInputCaptureRequest::Begin(this, EInputCaptureSide::Any)
31 Возвращает FInputCaptureRequest::Ignore()
```

<a id="sym-1443139"></a>

## USingleKeyCaptureBehavior::BeginCapture

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/SingleKeyCaptureBehavior.cpp, строка 35 · function

```
FInputCaptureUpdate USingleKeyCaptureBehavior::BeginCapture(const FInputDeviceState & Input,EInputCaptureSide Side)
```

AST · строки 35–40

```
37 Записывает в PressedButton значение Input.Keyboard.ActiveKey.Button
38 Вызывает Modifiers.UpdateModifiers(Input, Target)
39 Возвращает FInputCaptureUpdate::Begin(this, EInputCaptureSide::Any)
```

<a id="sym-1443140"></a>

## USingleKeyCaptureBehavior::UpdateCapture

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/SingleKeyCaptureBehavior.cpp, строка 43 · function

```
FInputCaptureUpdate USingleKeyCaptureBehavior::UpdateCapture(const FInputDeviceState & Input,const FInputCaptureData & Data)
```

AST · строки 43–58

```
45 Если (Input.Keyboard.ActiveKey.Button != PressedButton)
47   Возвращает FInputCaptureUpdate::Continue()
50 Вызывает Modifiers.UpdateModifiers(Input, Target)
52 Если (Input.Keyboard.ActiveKey.bReleased)
54   Возвращает FInputCaptureUpdate::End()
57 Возвращает FInputCaptureUpdate::Continue()
```

<a id="sym-1443141"></a>

## USingleKeyCaptureBehavior::ForceEndCapture

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/SingleKeyCaptureBehavior.cpp, строка 61 · function

```
void USingleKeyCaptureBehavior::ForceEndCapture(const FInputCaptureData & Data)
```

AST · строки 61–63

```
62 Пустое тело функции.
```

<a id="sym-1443142"></a>

## UTwoAxisPropertyEditInputBehavior::Initialize

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/TwoAxisPropertyEditBehavior.cpp, строка 16 · function

```
void UTwoAxisPropertyEditInputBehavior::Initialize(ITwoAxisPropertyEditBehaviorTarget * InTarget)
```

AST · строки 16–22

```
18 Вызывает check(InTarget)
19 Записывает в Target значение InTarget
21 Вызывает ResetDragState()
```

<a id="sym-1443143"></a>

## UTwoAxisPropertyEditInputBehavior::ResetOrigin

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/TwoAxisPropertyEditBehavior.cpp, строка 24 · function

```
void UTwoAxisPropertyEditInputBehavior::ResetOrigin(FVector2D InScreenPosition,bool bHorizontalAdjust,bool bResetStartOrigin)
```

AST · строки 24–40

```
26 Операция — using IPropertyInterface = ITwoAxisPropertyEditBehaviorTarget::IPropertyInterface;
28 Если (bResetStartOrigin)
30   Записывает в State.StartOrigin значение InScreenPosition
33 Записывает в State.bAdjustingHorizontally значение bHorizontalAdjust
34 Записывает в State.CurrentOrigin значение InScreenPosition
36 Если (IPropertyInterface* Property = State.bAdjustingHorizontally ? Target->GetHorizontalProperty() : Target->GetVerticalProperty(); Property && Property->IsEnabled())
38   Записывает в State.StartValue значение Property->GetValue()
```

<a id="sym-1443144"></a>

## UTwoAxisPropertyEditInputBehavior::DrawHUD

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/TwoAxisPropertyEditBehavior.cpp, строка 42 · function

```
void UTwoAxisPropertyEditInputBehavior::DrawHUD(FCanvas * Canvas,IToolsContextRenderAPI * RenderAPI) const
```

AST · строки 42–64

```
44 Операция — using IPropertyInterface = ITwoAxisPropertyEditBehaviorTarget::IPropertyInterface;
46 Если (!IsEditing())
48   Завершает вызов без значения
51 Объявляет — FText BrushAdjustmentMessage;
52 Если (IPropertyInterface* Property = State.bAdjustingHorizontally ? Target->GetHorizontalProperty() : Target->GetVerticalProperty(); Property && Property->IsEnabled())
54   Записывает в BrushAdjustmentMessage значение FText::Format(LOCTEXT("BrushAdjustmentMessage", "{0}: {1}"), Property->GetName(), FText::AsNumber(Property->GetValue()))
56 Иначе
58   Завершает вызов без значения
61 Объявляет — FCanvasTextItem TextItem(State.StartOrigin, BrushAdjustmentMessage, GEngine->GetMediumFont(), FLinearColor::White);
62 Вызывает TextItem.EnableShadow(FLinearColor::Black)
63 Вызывает Canvas->DrawItem(TextItem)
```

<a id="sym-1443145"></a>

## UTwoAxisPropertyEditInputBehavior::OnDragStart

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/TwoAxisPropertyEditBehavior.cpp, строка 66 · function

```
void UTwoAxisPropertyEditInputBehavior::OnDragStart(FVector2D InScreenPosition)
```

AST · строки 66–72

```
68 Записывает в bInDrag значение true
69 Объявляет — constexpr bool bHorizontalAdjust = true;
70 Объявляет — constexpr bool bResetStartOrigin = true;
71 Вызывает ResetOrigin(InScreenPosition, bHorizontalAdjust, bResetStartOrigin)
```

<a id="sym-1443146"></a>

## UTwoAxisPropertyEditInputBehavior::OnDragUpdate

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/TwoAxisPropertyEditBehavior.cpp, строка 74 · function

```
void UTwoAxisPropertyEditInputBehavior::OnDragUpdate(FVector2D InScreenPosition)
```

AST · строки 74–107

```
76 Операция — using IPropertyInterface = ITwoAxisPropertyEditBehaviorTarget::IPropertyInterface;
79 Объявляет — const float HorizontalDelta = InScreenPosition.X - State.CurrentOrigin.X;
80 Объявляет — const float VerticalDelta = InScreenPosition.Y - State.CurrentOrigin.Y;
81 Объявляет — const float HorizDeltaMag = FMath::Abs(HorizontalDelta);
82 Объявляет — const float VertDeltaMag = FMath::Abs(VerticalDelta);
85 Если (IPropertyInterface* Property = State.bAdjustingHorizontally ? Target->GetHorizontalProperty() : Target->GetVerticalProperty(); Property && Property->IsEnabled())
87   Объявляет — const float DPIScale = FGenericPlatformApplicationMisc::GetDPIScaleFactorAtPoint(InScreenPosition.X, InScreenPosition.Y);
88   Объявляет — const float Delta = State.bAdjustingHorizontally ? HorizontalDelta : VerticalDelta;
90   Объявляет — const float NewValue = State.StartValue + (State.bAdjustingHorizontally ? 1.f : -1.f) * Property->MutateDelta(Delta * Property->GetEditRate() * DPIScale);
91   Вызывает Property->SetValue(NewValue)
95 Если (State.bAdjustingHorizontally && HorizDeltaMag < VertDeltaMag && Target->GetVerticalProperty()->IsEnabled())
98   Вызывает ResetOrigin(InScreenPosition, false)
100 Иначе
100   Если (!State.bAdjustingHorizontally && VertDeltaMag < HorizDeltaMag && Target->GetHorizontalProperty()->IsEnabled())
103     Вызывает ResetOrigin(InScreenPosition, true)
106 Вызывает Target->PostDragUpdated()
```

<a id="sym-1443147"></a>

## UTwoAxisPropertyEditInputBehavior::OnDragEnd

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/TwoAxisPropertyEditBehavior.cpp, строка 109 · function

```
void UTwoAxisPropertyEditInputBehavior::OnDragEnd()
```

AST · строки 109–113

```
111 Записывает в bInDrag значение false
112 Вызывает ResetDragState()
```

<a id="sym-1443148"></a>

## UTwoAxisPropertyEditInputBehavior::ResetDragState

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/TwoAxisPropertyEditBehavior.cpp, строка 115 · function

```
void UTwoAxisPropertyEditInputBehavior::ResetDragState()
```

AST · строки 115–118

```
117 Записывает в State значение FDragState()
```

<a id="sym-1443149"></a>

## UTwoAxisPropertyEditInputBehavior::WantsCapture

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/TwoAxisPropertyEditBehavior.cpp, строка 120 · function

```
FInputCaptureRequest UTwoAxisPropertyEditInputBehavior::WantsCapture(const FInputDeviceState & InputState)
```

AST · строки 120–128

```
122 Выбор ветви — switch (InputState.InputDevice)
124   Ветка EInputDevices::Mouse
124     Возвращает WantsMouseCapture(InputState)
125   Ветка EInputDevices::Keyboard
125     Возвращает WantsKeyboardCapture(InputState)
126   Ветка default
126     Возвращает FInputCaptureRequest::Ignore()
```

<a id="sym-1443150"></a>

## UTwoAxisPropertyEditInputBehavior::BeginCapture

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/TwoAxisPropertyEditBehavior.cpp, строка 130 · function

```
FInputCaptureUpdate UTwoAxisPropertyEditInputBehavior::BeginCapture(const FInputDeviceState & InputState,EInputCaptureSide eSide)
```

AST · строки 130–138

```
132 Выбор ветви — switch (InputState.InputDevice)
134   Ветка EInputDevices::Mouse
134     Возвращает BeginMouseCapture(InputState, eSide)
135   Ветка EInputDevices::Keyboard
135     Возвращает BeginKeyboardCapture(InputState, eSide)
136   Ветка default
136     Возвращает FInputCaptureUpdate::Ignore()
```

<a id="sym-1443151"></a>

## UTwoAxisPropertyEditInputBehavior::UpdateCapture

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/TwoAxisPropertyEditBehavior.cpp, строка 140 · function

```
FInputCaptureUpdate UTwoAxisPropertyEditInputBehavior::UpdateCapture(const FInputDeviceState & InputState,const FInputCaptureData & CaptureData)
```

AST · строки 140–148

```
142 Выбор ветви — switch (InputState.InputDevice)
144   Ветка EInputDevices::Mouse
144     Возвращает UpdateMouseCapture(InputState, CaptureData)
145   Ветка EInputDevices::Keyboard
145     Возвращает UpdateKeyboardCapture(InputState, CaptureData)
146   Ветка default
146     Возвращает FInputCaptureUpdate::Ignore()
```

<a id="sym-1443152"></a>

## UTwoAxisPropertyEditInputBehavior::ForceEndCapture

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/TwoAxisPropertyEditBehavior.cpp, строка 150 · function

```
void UTwoAxisPropertyEditInputBehavior::ForceEndCapture(const FInputCaptureData & CaptureData)
```

Передаёт управление OnDragEnd без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 150–153

```
152 Вызывает OnDragEnd()
```

<a id="sym-1443153"></a>

## UTwoAxisPropertyEditInputBehavior::WantsMouseCapture

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/TwoAxisPropertyEditBehavior.cpp, строка 155 · function

```
FInputCaptureRequest UTwoAxisPropertyEditInputBehavior::WantsMouseCapture(const FInputDeviceState & InputState)
```

AST · строки 155–165

```
157 Если (IsMousePressed(InputState))
159   Возвращает FInputCaptureRequest::Begin(this, EInputCaptureSide::Any, 0.0)
161 Иначе
163   Возвращает FInputCaptureRequest::Ignore()
```

<a id="sym-1443154"></a>

## UTwoAxisPropertyEditInputBehavior::BeginMouseCapture

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/TwoAxisPropertyEditBehavior.cpp, строка 167 · function

```
FInputCaptureUpdate UTwoAxisPropertyEditInputBehavior::BeginMouseCapture(const FInputDeviceState & InputState,EInputCaptureSide eSide)
```

AST · строки 167–171

```
169 Вызывает OnDragStart(InputState.Mouse.Position2D)
170 Возвращает FInputCaptureUpdate::Begin(this, EInputCaptureSide::Any)
```

<a id="sym-1443155"></a>

## UTwoAxisPropertyEditInputBehavior::UpdateMouseCapture

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/TwoAxisPropertyEditBehavior.cpp, строка 173 · function

```
FInputCaptureUpdate UTwoAxisPropertyEditInputBehavior::UpdateMouseCapture(const FInputDeviceState & InputState,const FInputCaptureData & CaptureData)
```

AST · строки 173–185

```
175 Если (IsMousePressed(InputState))
177   Вызывает OnDragUpdate(InputState.Mouse.Position2D)
178   Возвращает FInputCaptureUpdate::Continue()
180 Иначе
182   Вызывает OnDragEnd()
183   Возвращает FInputCaptureUpdate::End()
```

<a id="sym-1443156"></a>

## UTwoAxisPropertyEditInputBehavior::IsMousePressed

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/TwoAxisPropertyEditBehavior.cpp, строка 187 · function

```
bool UTwoAxisPropertyEditInputBehavior::IsMousePressed(const FInputDeviceState & InputState) const
```

AST · строки 187–190

```
189 Возвращает InputState.Mouse.Left.bDown && bKeyPressed
```

<a id="sym-1443157"></a>

## UTwoAxisPropertyEditInputBehavior::WantsKeyboardCapture

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/TwoAxisPropertyEditBehavior.cpp, строка 192 · function

```
FInputCaptureRequest UTwoAxisPropertyEditInputBehavior::WantsKeyboardCapture(const FInputDeviceState & InputState)
```

AST · строки 192–202

```
194 Если (IsKeyboardPressed(InputState))
196   Возвращает FInputCaptureRequest::Begin(this, EInputCaptureSide::Any, 0.0)
198 Иначе
200   Возвращает FInputCaptureRequest::Ignore()
```

<a id="sym-1443158"></a>

## UTwoAxisPropertyEditInputBehavior::BeginKeyboardCapture

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/TwoAxisPropertyEditBehavior.cpp, строка 204 · function

```
FInputCaptureUpdate UTwoAxisPropertyEditInputBehavior::BeginKeyboardCapture(const FInputDeviceState & InputState,EInputCaptureSide eSide)
```

AST · строки 204–208

```
206 Записывает в bKeyPressed значение true
207 Возвращает FInputCaptureUpdate::Begin(this, EInputCaptureSide::Any)
```

<a id="sym-1443159"></a>

## UTwoAxisPropertyEditInputBehavior::UpdateKeyboardCapture

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/TwoAxisPropertyEditBehavior.cpp, строка 210 · function

```
FInputCaptureUpdate UTwoAxisPropertyEditInputBehavior::UpdateKeyboardCapture(const FInputDeviceState & InputState,const FInputCaptureData & CaptureData)
```

AST · строки 210–221

```
212 Если (IsKeyboardPressed(InputState))
214   Возвращает FInputCaptureUpdate::Continue()
216 Иначе
218   Записывает в bKeyPressed значение false
219   Возвращает FInputCaptureUpdate::End()
```

<a id="sym-1443160"></a>

## UTwoAxisPropertyEditInputBehavior::IsKeyboardPressed

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/TwoAxisPropertyEditBehavior.cpp, строка 223 · function

```
bool UTwoAxisPropertyEditInputBehavior::IsKeyboardPressed(const FInputDeviceState & InputState) const
```

AST · строки 223–243

```
226 Если (!Target->GetCaptureKey().IsModifierKey())
231   Объявляет — const bool bModifierKeyDown = FInputDeviceState::IsShiftKeyDown(InputState) || FInputDeviceState::IsCtrlKeyDown(InputState) || FInputDeviceState::IsCmdKeyDown(InputState) || FInputDeviceState::IsAltKeyDown(InputState);
236   Если (bModifierKeyDown)
238     Возвращает false
242 Возвращает InputState.Keyboard.ActiveKey.Button == Target->GetCaptureKey() && InputState.Keyboard.ActiveKey.bDown
242 Операция — ;
```

<a id="sym-1443161"></a>

## IWidgetBaseBehavior::OnKeyChar

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/Widgets/WidgetBaseBehavior.cpp, строка 7 · function

```
bool IWidgetBaseBehavior::OnKeyChar(const FGeometry & MyGeometry,const FCharacterEvent & InCharacterEvent)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 7–10

```
9 Возвращает false
```

<a id="sym-1443162"></a>

## IWidgetBaseBehavior::OnKeyDown

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/Widgets/WidgetBaseBehavior.cpp, строка 12 · function

```
bool IWidgetBaseBehavior::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 12–15

```
14 Возвращает false
```

<a id="sym-1443163"></a>

## IWidgetBaseBehavior::OnKeyUp

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/Widgets/WidgetBaseBehavior.cpp, строка 17 · function

```
bool IWidgetBaseBehavior::OnKeyUp(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 17–20

```
19 Возвращает false
```

<a id="sym-1443164"></a>

## IWidgetBaseBehavior::OnMouseButtonDown

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/Widgets/WidgetBaseBehavior.cpp, строка 22 · function

```
bool IWidgetBaseBehavior::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 22–25

```
24 Возвращает false
```

<a id="sym-1443165"></a>

## IWidgetBaseBehavior::OnMouseButtonUp

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/Widgets/WidgetBaseBehavior.cpp, строка 27 · function

```
bool IWidgetBaseBehavior::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 27–30

```
29 Возвращает false
```

<a id="sym-1443166"></a>

## IWidgetBaseBehavior::OnMouseMove

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/Widgets/WidgetBaseBehavior.cpp, строка 32 · function

```
bool IWidgetBaseBehavior::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 32–35

```
34 Возвращает false
```

<a id="sym-1443167"></a>

## IWidgetBaseBehavior::OnMouseWheel

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/Widgets/WidgetBaseBehavior.cpp, строка 37 · function

```
bool IWidgetBaseBehavior::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 37–40

```
39 Возвращает false
```

<a id="sym-1443168"></a>

## IWidgetBaseBehavior::OnMouseButtonDoubleClick

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/Widgets/WidgetBaseBehavior.cpp, строка 42 · function

```
bool IWidgetBaseBehavior::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 42–45

```
44 Возвращает false
```

<a id="sym-1443169"></a>

## IWidgetBaseBehavior::OnDragDetected

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/Widgets/WidgetBaseBehavior.cpp, строка 47 · function

```
bool IWidgetBaseBehavior::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 47–50

```
49 Возвращает false
```

<a id="sym-1443170"></a>

## IWidgetBaseBehavior::OnMouseCaptureLost

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/Widgets/WidgetBaseBehavior.cpp, строка 52 · function

```
void IWidgetBaseBehavior::OnMouseCaptureLost(const FCaptureLostEvent & CaptureLostEvent)
```

AST · строки 52–54

```
53 Пустое тело функции.
```

<a id="sym-1443171"></a>

## IWidgetBaseBehavior::OnPaint

Source/Runtime/InteractiveToolsFramework/Private/BaseBehaviors/Widgets/WidgetBaseBehavior.cpp, строка 56 · function

```
int32 IWidgetBaseBehavior::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 56–59

```
58 Возвращает LayerId
```

<a id="sym-1443172"></a>

## UAxisAngleGizmoBuilder::BuildGizmo

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/AxisAngleGizmo.cpp, строка 15 · function

```
UInteractiveGizmo * UAxisAngleGizmoBuilder::BuildGizmo(const FToolBuilderState & SceneState) const
```

AST · строки 15–19

```
17 Объявляет — UAxisAngleGizmo* NewGizmo = NewObject<UAxisAngleGizmo>(SceneState.GizmoManager);
18 Возвращает NewGizmo
```

<a id="sym-1443173"></a>

## UAxisAngleGizmo::Setup

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/AxisAngleGizmo.cpp, строка 24 · function

```
void UAxisAngleGizmo::Setup()
```

AST · строки 24–44

```
26 Вызывает UInteractiveGizmo::Setup()
29 Записывает в MouseBehavior значение NewObject<UClickDragInputBehavior>()
30 Вызывает MouseBehavior->Initialize(this)
31 Вызывает MouseBehavior->SetDefaultPriority(FInputCapturePriority(FInputCapturePriority::DEFAULT_GIZMO_PRIORITY))
32 Вызывает AddInputBehavior(MouseBehavior)
33 Объявляет — UMouseHoverBehavior* HoverBehavior = NewObject<UMouseHoverBehavior>();
34 Вызывает HoverBehavior->Initialize(this)
35 Вызывает HoverBehavior->SetDefaultPriority(FInputCapturePriority(FInputCapturePriority::DEFAULT_GIZMO_PRIORITY))
36 Вызывает AddInputBehavior(HoverBehavior)
38 Записывает в AxisSource значение NewObject<UGizmoConstantAxisSource>(this)
39 Записывает в AngleSource значение NewObject<UGizmoLocalFloatParameterSource>(this)
40 Записывает в HitTarget значение NewObject<UGizmoComponentHitTarget>(this)
41 Записывает в StateTarget значение NewObject<UGizmoNilStateTarget>(this)
43 Записывает в bInInteraction значение false
```

<a id="sym-1443174"></a>

## UAxisAngleGizmo::InitializeAsRotateGizmo

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/AxisAngleGizmo.cpp, строка 46 · function

```
bool UAxisAngleGizmo::InitializeAsRotateGizmo(const UE::GizmoUtil::FTransformSubGizmoCommonParams & Params,UE::GizmoUtil::FTransformSubGizmoSharedState * SharedState)
```

AST · строки 46–71

```
50 Если (!Params.Component || !Params.TransformProxy || Params.Axis == EAxis::None)
54   Возвращает false
57 Объявляет — UGizmoScaledAndUnscaledTransformSources* TransformSource;
58 Если (!UE::GizmoUtil::SetCommonSubGizmoProperties(this, Params, SharedState, TransformSource))
60   Возвращает false
63 Объявляет — UObject* Owner = Params.OuterForSubobjects ? Params.OuterForSubobjects : GetTransientPackage();
66 Объявляет — UGizmoAxisRotationParameterSource* CastAngleSource = UGizmoAxisRotationParameterSource::Construct( AxisSource.GetInterface(), TransformSource, Owner);
68 Записывает в AngleSource значение CastAngleSource
70 Возвращает true
```

<a id="sym-1443175"></a>

## UAxisAngleGizmo::OnUpdateModifierState

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/AxisAngleGizmo.cpp, строка 73 · function

```
void UAxisAngleGizmo::OnUpdateModifierState(int ModifierID,bool bIsOn)
```

AST · строки 73–75

```
74 Пустое тело функции.
```

<a id="sym-1443176"></a>

## UAxisAngleGizmo::CanBeginClickDragSequence

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/AxisAngleGizmo.cpp, строка 78 · function

```
FInputRayHit UAxisAngleGizmo::CanBeginClickDragSequence(const FInputDeviceRay & PressPos)
```

AST · строки 78–90

```
80 Объявляет — FInputRayHit GizmoHit;
81 Если (HitTarget && AxisSource && AngleSource)
83   Записывает в GizmoHit значение HitTarget->IsHit(PressPos)
84   Если (GizmoHit.bHit)
86     Записывает в LastHitPosition значение PressPos.WorldRay.PointAt(GizmoHit.HitDepth)
89 Возвращает GizmoHit
```

<a id="sym-1443177"></a>

## UAxisAngleGizmo::OnClickPress

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/AxisAngleGizmo.cpp, строка 92 · function

```
void UAxisAngleGizmo::OnClickPress(const FInputDeviceRay & PressPos)
```

AST · строки 92–141

```
94 Вызывает check(bInInteraction == false)
96 Записывает в RotationAxis значение AxisSource->GetDirection()
97 Записывает в RotationOrigin значение GizmoMath::ProjectPointOntoLine(LastHitPosition, AxisSource->GetOrigin(), RotationAxis)
99 Если (AxisSource->HasTangentVectors())
101   Вызывает AxisSource->GetTangentVectors(RotationPlaneX, RotationPlaneY)
103 Иначе
105   Вызывает GizmoMath::MakeNormalPlaneBasis(RotationAxis, RotationPlaneX, RotationPlaneY)
108 Объявляет — bool bIntersects;
108 Объявляет — FVector IntersectionPoint;
109 Вызывает GizmoMath::RayPlaneIntersectionPoint( RotationOrigin, RotationAxis, PressPos.WorldRay.Origin, PressPos.WorldRay.Direction, bIntersects, IntersectionPoint)
113 Вызывает check(bIntersects)
115 Записывает в InteractionStartPoint значение IntersectionPoint
116 Записывает в InteractionCurPoint значение InteractionStartPoint
118 Записывает в InteractionStartAngle значение GizmoMath::ComputeAngleInPlane(InteractionCurPoint, RotationOrigin, RotationAxis, RotationPlaneX, RotationPlaneY)
120 Записывает в InteractionCurAngle значение InteractionStartAngle
123 Объявляет — float StartAngleAbs = FMath::Abs(InteractionStartAngle);
124 Записывает в ClosestAxisStartAngle значение StartAngleAbs <= PI / 4 ? 0 : StartAngleAbs >= PI * 3 / 4 ? PI : InteractionStartAngle > 0 ? PI / 2 : - PI / 2
128 Записывает в InitialTargetAngle значение AngleSource->GetParameter()
129 Вызывает AngleSource->BeginModify()
131 Записывает в bInInteraction значение true
133 Если (StateTarget)
135   Вызывает StateTarget->BeginUpdate()
137 Если (ensure(HitTarget))
139   Вызывает HitTarget->UpdateInteractingState(bInInteraction)
```

<a id="sym-1443178"></a>

## UAxisAngleGizmo::OnClickDrag

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/AxisAngleGizmo.cpp, строка 145 · function

```
void UAxisAngleGizmo::OnClickDrag(const FInputDeviceRay & DragPos)
```

AST · строки 145–187

```
147 Вызывает check(bInInteraction)
149 Объявляет — FVector HitPoint;
150 Объявляет — float DeltaAngle;
153 Объявляет — FCustomDestinationParams Params;
154 Записывает в Params.WorldRay значение &DragPos.WorldRay
155 Если (ShouldUseCustomDestinationFunc() && CustomDestinationFunc(Params, HitPoint))
157   Записывает в InteractionCurPoint значение HitPoint
158   Записывает в InteractionCurAngle значение GizmoMath::ComputeAngleInPlane(InteractionCurPoint, RotationOrigin, RotationAxis, RotationPlaneX, RotationPlaneY)
162   Записывает в DeltaAngle значение InteractionCurAngle - ClosestAxisStartAngle
164 Иначе
166   Объявляет — bool bIntersects;
166   Объявляет — FVector IntersectionPoint;
167   Вызывает GizmoMath::RayPlaneIntersectionPoint( RotationOrigin, RotationAxis, DragPos.WorldRay.Origin, DragPos.WorldRay.Direction, bIntersects, IntersectionPoint)
172   Если (bIntersects == false)
174     Завершает вызов без значения
177   Записывает в InteractionCurPoint значение IntersectionPoint
179   Записывает в InteractionCurAngle значение GizmoMath::ComputeAngleInPlane(InteractionCurPoint, RotationOrigin, RotationAxis, RotationPlaneX, RotationPlaneY)
182   Записывает в DeltaAngle значение InteractionCurAngle - InteractionStartAngle
185 Объявляет — float NewAngle = InitialTargetAngle + DeltaAngle;
186 Вызывает AngleSource->SetParameter(NewAngle)
```

<a id="sym-1443179"></a>

## UAxisAngleGizmo::OnClickRelease

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/AxisAngleGizmo.cpp, строка 190 · function

```
void UAxisAngleGizmo::OnClickRelease(const FInputDeviceRay & ReleasePos)
```

AST · строки 190–205

```
192 Вызывает check(bInInteraction)
194 Вызывает AngleSource->EndModify()
195 Если (StateTarget)
197   Вызывает StateTarget->EndUpdate()
199 Записывает в bInInteraction значение false
201 Если (ensure(HitTarget))
203   Вызывает HitTarget->UpdateInteractingState(bInInteraction)
```

<a id="sym-1443180"></a>

## UAxisAngleGizmo::OnTerminateDragSequence

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/AxisAngleGizmo.cpp, строка 208 · function

```
void UAxisAngleGizmo::OnTerminateDragSequence()
```

AST · строки 208–223

```
210 Вызывает check(bInInteraction)
212 Вызывает AngleSource->EndModify()
213 Если (StateTarget)
215   Вызывает StateTarget->EndUpdate()
217 Записывает в bInInteraction значение false
219 Если (ensure(HitTarget))
221   Вызывает HitTarget->UpdateInteractingState(bInInteraction)
```

<a id="sym-1443181"></a>

## UAxisAngleGizmo::BeginHoverSequenceHitTest

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/AxisAngleGizmo.cpp, строка 228 · function

```
FInputRayHit UAxisAngleGizmo::BeginHoverSequenceHitTest(const FInputDeviceRay & PressPos)
```

AST · строки 228–236

```
230 Объявляет — FInputRayHit GizmoHit;
231 Если (HitTarget)
233   Записывает в GizmoHit значение HitTarget->IsHit(PressPos)
235 Возвращает GizmoHit
```

<a id="sym-1443182"></a>

## UAxisAngleGizmo::OnBeginHover

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/AxisAngleGizmo.cpp, строка 238 · function

```
void UAxisAngleGizmo::OnBeginHover(const FInputDeviceRay & DevicePos)
```

Передаёт управление HitTarget->UpdateHoverState с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 238–241

```
240 Вызывает HitTarget->UpdateHoverState(true)
```

<a id="sym-1443183"></a>

## UAxisAngleGizmo::OnUpdateHover

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/AxisAngleGizmo.cpp, строка 243 · function

```
bool UAxisAngleGizmo::OnUpdateHover(const FInputDeviceRay & DevicePos)
```

AST · строки 243–248

```
246 Вызывает HitTarget->UpdateHoverState(true)
247 Возвращает true
```

<a id="sym-1443184"></a>

## UAxisAngleGizmo::OnEndHover

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/AxisAngleGizmo.cpp, строка 250 · function

```
void UAxisAngleGizmo::OnEndHover()
```

Передаёт управление HitTarget->UpdateHoverState с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 250–253

```
252 Вызывает HitTarget->UpdateHoverState(false)
```

<a id="sym-1443185"></a>

## UAxisPositionGizmoBuilder::BuildGizmo

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/AxisPositionGizmo.cpp, строка 17 · function

```
UInteractiveGizmo * UAxisPositionGizmoBuilder::BuildGizmo(const FToolBuilderState & SceneState) const
```

AST · строки 17–21

```
19 Объявляет — UAxisPositionGizmo* NewGizmo = NewObject<UAxisPositionGizmo>(SceneState.GizmoManager);
20 Возвращает NewGizmo
```

<a id="sym-1443186"></a>

## UAxisPositionGizmo::Setup

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/AxisPositionGizmo.cpp, строка 26 · function

```
void UAxisPositionGizmo::Setup()
```

AST · строки 26–46

```
28 Вызывает UInteractiveGizmo::Setup()
31 Записывает в MouseBehavior значение NewObject<UClickDragInputBehavior>()
32 Вызывает MouseBehavior->Initialize(this)
33 Вызывает MouseBehavior->SetDefaultPriority(FInputCapturePriority(FInputCapturePriority::DEFAULT_GIZMO_PRIORITY))
34 Вызывает AddInputBehavior(MouseBehavior)
35 Объявляет — UMouseHoverBehavior* HoverBehavior = NewObject<UMouseHoverBehavior>();
36 Вызывает HoverBehavior->Initialize(this)
37 Вызывает HoverBehavior->SetDefaultPriority(FInputCapturePriority(FInputCapturePriority::DEFAULT_GIZMO_PRIORITY))
38 Вызывает AddInputBehavior(HoverBehavior)
40 Записывает в AxisSource значение NewObject<UGizmoConstantAxisSource>(this)
41 Записывает в ParameterSource значение NewObject<UGizmoLocalFloatParameterSource>(this)
42 Записывает в HitTarget значение NewObject<UGizmoComponentHitTarget>(this)
43 Записывает в StateTarget значение NewObject<UGizmoNilStateTarget>(this)
45 Записывает в bInInteraction значение false
```

<a id="sym-1443187"></a>

## UAxisPositionGizmo::InitializeAsTranslateGizmo

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/AxisPositionGizmo.cpp, строка 48 · function

```
bool UAxisPositionGizmo::InitializeAsTranslateGizmo(const UE::GizmoUtil::FTransformSubGizmoCommonParams & Params,UE::GizmoUtil::FTransformSubGizmoSharedState * SharedState)
```

AST · строки 48–72

```
52 Если (!Params.Component || !Params.TransformProxy || Params.Axis == EAxis::None)
56   Возвращает false
59 Объявляет — UGizmoScaledAndUnscaledTransformSources* TransformSource;
60 Если (!UE::GizmoUtil::SetCommonSubGizmoProperties(this, Params, SharedState, TransformSource))
62   Возвращает false
65 Объявляет — UObject* Owner = Params.OuterForSubobjects ? Params.OuterForSubobjects : GetTransientPackage();
68 Записывает в ParameterSource значение UGizmoAxisTranslationParameterSource::Construct( AxisSource.GetInterface(), TransformSource, Owner)
71 Возвращает true
```

<a id="sym-1443188"></a>

## UAxisPositionGizmo::InitializeAsScaleGizmo

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/AxisPositionGizmo.cpp, строка 74 · function

```
bool UAxisPositionGizmo::InitializeAsScaleGizmo(const UE::GizmoUtil::FTransformSubGizmoCommonParams & Params,bool bDisallowNegativeScaling,UE::GizmoUtil::FTransformSubGizmoSharedState * SharedState)
```

AST · строки 74–128

```
78 Если (!Params.Component || !Params.TransformProxy || Params.Axis == EAxis::None)
82   Возвращает false
85 Объявляет — int AxisIndex = Params.GetClampedAxisIndex();
87 Объявляет — UGizmoScaledAndUnscaledTransformSources* TransformSource;
88 Если (!UE::GizmoUtil::SetCommonSubGizmoProperties(this, Params, SharedState, TransformSource))
90   Возвращает false
93 Объявляет — UObject* Owner = Params.OuterForSubobjects ? Params.OuterForSubobjects : GetTransientPackage();
94 Записывает в bEnableSignedAxis значение true
100 Объявляет — UGizmoComponentAxisSource* UnitCardinalAxisSource = nullptr;
102 Если (SharedState && SharedState->UnitCardinalAxisSources[AxisIndex])
104   Записывает в UnitCardinalAxisSource значение SharedState->UnitCardinalAxisSources[AxisIndex]
106 Иначе
109   Объявляет — USceneComponent* RootComponent = Params.Component->GetOwner()->GetRootComponent();
110   Объявляет — UGizmoComponentAxisSource* CastAxisSource = UGizmoComponentAxisSource::Construct(RootComponent, AxisIndex, // bUseLocalAxes, has to be false to always use cardinal axes false, Owner);
114   Записывает в UnitCardinalAxisSource значение CastAxisSource
115   Если (SharedState)
117     Записывает в SharedState->UnitCardinalAxisSources[AxisIndex] значение UnitCardinalAxisSource
122 Объявляет — UGizmoAxisScaleParameterSource* CastParameterSource = UGizmoAxisScaleParameterSource::Construct( UnitCardinalAxisSource, TransformSource, Owner);
124 Записывает в ParameterSource значение CastParameterSource
125 Записывает в CastParameterSource->bClampToZero значение bDisallowNegativeScaling
127 Возвращает true
```

<a id="sym-1443189"></a>

## UAxisPositionGizmo::CanBeginClickDragSequence

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/AxisPositionGizmo.cpp, строка 130 · function

```
FInputRayHit UAxisPositionGizmo::CanBeginClickDragSequence(const FInputDeviceRay & PressPos)
```

AST · строки 130–142

```
132 Объявляет — FInputRayHit GizmoHit;
133 Если (HitTarget && AxisSource && ParameterSource)
135   Записывает в GizmoHit значение HitTarget->IsHit(PressPos)
136   Если (GizmoHit.bHit)
138     Записывает в LastHitPosition значение PressPos.WorldRay.PointAt(GizmoHit.HitDepth)
141 Возвращает GizmoHit
```

<a id="sym-1443190"></a>

## UAxisPositionGizmo::OnClickPress

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/AxisPositionGizmo.cpp, строка 144 · function

```
void UAxisPositionGizmo::OnClickPress(const FInputDeviceRay & PressPos)
```

AST · строки 144–185

```
146 Записывает в InteractionOrigin значение LastHitPosition
147 Записывает в InteractionAxis значение AxisSource->GetDirection()
150 Объявляет — FVector NearestPt;
150 Объявляет — float RayNearestParam;
151 Вызывает GizmoMath::NearestPointOnLineToRay(InteractionOrigin, InteractionAxis, PressPos.WorldRay.Origin, PressPos.WorldRay.Direction, InteractionStartPoint, InteractionStartParameter, NearestPt, RayNearestParam)
156 Объявляет — FVector AxisOrigin = AxisSource->GetOrigin();
158 Объявляет — double DirectionSign = FVector::DotProduct(InteractionStartPoint - AxisOrigin, InteractionAxis);
159 Записывает в ParameterSign значение (bEnableSignedAxis && DirectionSign < 0) ? -1.0f : 1.0f
163 Объявляет — float AxisOriginParamValue;
164 Вызывает GizmoMath::NearestPointOnLine(InteractionOrigin, InteractionAxis, AxisOrigin, NearestPt, AxisOriginParamValue)
166 Записывает в InteractionStartAxisOriginParameterOffset значение InteractionStartParameter - AxisOriginParamValue
168 Записывает в InteractionCurPoint значение InteractionStartPoint
169 Обновляет InteractionStartParameter операцией *= с ParameterSign
170 Записывает в InteractionCurParameter значение InteractionStartParameter
172 Записывает в InitialTargetParameter значение ParameterSource->GetParameter()
173 Вызывает ParameterSource->BeginModify()
175 Записывает в bInInteraction значение true
177 Если (StateTarget)
179   Вызывает StateTarget->BeginUpdate()
181 Если (ensure(HitTarget))
183   Вызывает HitTarget->UpdateInteractingState(bInInteraction)
```

<a id="sym-1443191"></a>

## UAxisPositionGizmo::OnClickDrag

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/AxisPositionGizmo.cpp, строка 187 · function

```
void UAxisPositionGizmo::OnClickDrag(const FInputDeviceRay & DragPos)
```

AST · строки 187–216

```
189 Объявляет — FVector HitPoint;
192 Объявляет — FCustomDestinationParams Params;
193 Записывает в Params.WorldRay значение &DragPos.WorldRay
194 Если (ShouldUseCustomDestinationFunc() && CustomDestinationFunc(Params, HitPoint))
196   Вызывает GizmoMath::NearestPointOnLine(InteractionOrigin, InteractionAxis, HitPoint, InteractionCurPoint, InteractionCurParameter)
198   Обновляет InteractionCurParameter операцией += с bCustomDestinationAlignsAxisOrigin ? InteractionStartAxisOriginParameterOffset : 0
200 Иначе
202   Объявляет — float RayNearestParam;
202   Объявляет — float AxisNearestParam;
203   Объявляет — FVector RayNearestPt;
204   Вызывает GizmoMath::NearestPointOnLineToRay(InteractionOrigin, InteractionAxis, DragPos.WorldRay.Origin, DragPos.WorldRay.Direction, InteractionCurPoint, AxisNearestParam, RayNearestPt, RayNearestParam)
209   Записывает в InteractionCurParameter значение ParameterSign * AxisNearestParam
212 Объявляет — float DeltaParam = InteractionCurParameter - InteractionStartParameter;
213 Объявляет — float NewParamValue = InitialTargetParameter + DeltaParam;
215 Вызывает ParameterSource->SetParameter(NewParamValue)
```

<a id="sym-1443192"></a>

## UAxisPositionGizmo::OnClickRelease

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/AxisPositionGizmo.cpp, строка 218 · function

```
void UAxisPositionGizmo::OnClickRelease(const FInputDeviceRay & ReleasePos)
```

AST · строки 218–233

```
220 Вызывает check(bInInteraction)
222 Вызывает ParameterSource->EndModify()
223 Если (StateTarget)
225   Вызывает StateTarget->EndUpdate()
227 Записывает в bInInteraction значение false
229 Если (ensure(HitTarget))
231   Вызывает HitTarget->UpdateInteractingState(bInInteraction)
```

<a id="sym-1443193"></a>

## UAxisPositionGizmo::OnTerminateDragSequence

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/AxisPositionGizmo.cpp, строка 236 · function

```
void UAxisPositionGizmo::OnTerminateDragSequence()
```

AST · строки 236–250

```
238 Вызывает check(bInInteraction)
240 Вызывает ParameterSource->EndModify()
241 Если (StateTarget)
243   Вызывает StateTarget->EndUpdate()
245 Записывает в bInInteraction значение false
246 Если (ensure(HitTarget))
248   Вызывает HitTarget->UpdateInteractingState(bInInteraction)
```

<a id="sym-1443194"></a>

## UAxisPositionGizmo::BeginHoverSequenceHitTest

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/AxisPositionGizmo.cpp, строка 254 · function

```
FInputRayHit UAxisPositionGizmo::BeginHoverSequenceHitTest(const FInputDeviceRay & PressPos)
```

AST · строки 254–262

```
256 Объявляет — FInputRayHit GizmoHit;
257 Если (HitTarget)
259   Записывает в GizmoHit значение HitTarget->IsHit(PressPos)
261 Возвращает GizmoHit
```

<a id="sym-1443195"></a>

## UAxisPositionGizmo::OnBeginHover

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/AxisPositionGizmo.cpp, строка 264 · function

```
void UAxisPositionGizmo::OnBeginHover(const FInputDeviceRay & DevicePos)
```

Передаёт управление HitTarget->UpdateHoverState с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 264–267

```
266 Вызывает HitTarget->UpdateHoverState(true)
```

<a id="sym-1443196"></a>

## UAxisPositionGizmo::OnUpdateHover

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/AxisPositionGizmo.cpp, строка 269 · function

```
bool UAxisPositionGizmo::OnUpdateHover(const FInputDeviceRay & DevicePos)
```

AST · строки 269–274

```
272 Вызывает HitTarget->UpdateHoverState(true)
273 Возвращает true
```

<a id="sym-1443197"></a>

## UAxisPositionGizmo::OnEndHover

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/AxisPositionGizmo.cpp, строка 276 · function

```
void UAxisPositionGizmo::OnEndHover()
```

Передаёт управление HitTarget->UpdateHoverState с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 276–279

```
278 Вызывает HitTarget->UpdateHoverState(false)
```

<a id="sym-1443198"></a>

## UGizmoComponentAxisSource::GetOrigin

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/AxisSources.cpp, строка 8 · function

```
FVector UGizmoComponentAxisSource::GetOrigin() const
```

AST · строки 8–12

```
10 Объявляет — const FTransform& WorldTransform = Component->GetComponentToWorld();
11 Возвращает WorldTransform.GetLocation()
```

<a id="sym-1443199"></a>

## UGizmoComponentAxisSource::GetDirection

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/AxisSources.cpp, строка 14 · function

```
FVector UGizmoComponentAxisSource::GetDirection() const
```

AST · строки 14–27

```
16 Объявляет — const FTransform& WorldTransform = Component->GetComponentToWorld();
17 Объявляет — FVector Axis(0, 0, 0);
18 Записывает в Axis[FMath::Clamp(AxisIndex, 0, 2)] значение 1.0
19 Если (bLocalAxes)
21   Возвращает WorldTransform.GetRotation().RotateVector(Axis)
23 Иначе
25   Возвращает Axis
```

<a id="sym-1443200"></a>

## UGizmoComponentAxisSource::GetTangentVectors

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/AxisSources.cpp, строка 29 · function

```
void UGizmoComponentAxisSource::GetTangentVectors(FVector & TangentXOut,FVector & TangentYOut) const
```

AST · строки 29–56

```
37 Объявляет — const FTransform& WorldTransform = Component->GetComponentToWorld();
38 Записывает в TangentXOut значение FVector(0, 1, 0)
39 Записывает в TangentYOut значение FVector(0, 0, 1)
40 Объявляет — int Index = FMath::Clamp(AxisIndex, 0, 2);
41 Если (Index == 1)
43   Записывает в TangentXOut значение FVector(0, 0, 1)
44   Записывает в TangentYOut значение FVector(1, 0, 0)
46 Иначе
46   Если (Index == 2)
48     Записывает в TangentXOut значение FVector(1, 0, 0)
49     Записывает в TangentYOut значение FVector(0, 1, 0)
51 Если (bLocalAxes)
53   Записывает в TangentXOut значение WorldTransform.GetRotation().RotateVector(TangentXOut)
54   Записывает в TangentYOut значение WorldTransform.GetRotation().RotateVector(TangentYOut)
```

<a id="sym-1443201"></a>

## UBrushStampIndicatorBuilder::BuildGizmo

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/BrushStampIndicator.cpp, строка 11 · function

```
UInteractiveGizmo * UBrushStampIndicatorBuilder::BuildGizmo(const FToolBuilderState & SceneState) const
```

AST · строки 11–15

```
13 Объявляет — UBrushStampIndicator* NewGizmo = NewObject<UBrushStampIndicator>(SceneState.GizmoManager);
14 Возвращает NewGizmo
```

<a id="sym-1443202"></a>

## UBrushStampIndicator::Setup

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/BrushStampIndicator.cpp, строка 19 · function

```
void UBrushStampIndicator::Setup()
```

AST · строки 19–21

```
20 Пустое тело функции.
```

<a id="sym-1443203"></a>

## UBrushStampIndicator::Shutdown

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/BrushStampIndicator.cpp, строка 23 · function

```
void UBrushStampIndicator::Shutdown()
```

AST · строки 23–25

```
24 Пустое тело функции.
```

<a id="sym-1443204"></a>

## UBrushStampIndicator::Render

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/BrushStampIndicator.cpp, строка 27 · function

```
void UBrushStampIndicator::Render(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 27–58

```
29 Если (bVisible == false)
31   Завершает вызов без значения
34 Если (bDrawIndicatorLines)
36   Объявляет — FToolDataVisualizer Draw;
37   Вызывает Draw.BeginFrame(RenderAPI)
39   Если (bDrawSecondaryLines)
41     Объявляет — const bool bCirclesCoincident = bDrawRadiusCircle && FMath::IsNearlyEqual(BrushFalloff, 1.0f);
42     Если (!bCirclesCoincident)
44       Вызывает Draw.DrawCircle(BrushPosition, BrushNormal, BrushRadius*BrushFalloff, SampleStepCount, SecondaryLineColor, SecondaryLineThickness, bDepthTested)
47     Объявляет — const float NormalScale = bScaleNormalByStrength ? BrushStrength : 1.0f;
48     Вызывает Draw.DrawLine(BrushPosition, BrushPosition + BrushRadius * BrushNormal * NormalScale, SecondaryLineColor, SecondaryLineThickness, bDepthTested)
51   Если (bDrawRadiusCircle)
53     Вызывает Draw.DrawCircle(BrushPosition, BrushNormal, BrushRadius, SampleStepCount, LineColor, LineThickness, bDepthTested)
56   Вызывает Draw.EndFrame()
```

<a id="sym-1443205"></a>

## UBrushStampIndicator::Tick

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/BrushStampIndicator.cpp, строка 60 · function

```
void UBrushStampIndicator::Tick(float DeltaTime)
```

AST · строки 60–62

```
61 Пустое тело функции.
```

<a id="sym-1443206"></a>

## UBrushStampIndicator::Update

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/BrushStampIndicator.cpp, строка 65 · function

```
void UBrushStampIndicator::Update(float Radius,const FVector & Position,const FVector & Normal,float Falloff,float Strength)
```

AST · строки 65–94

```
67 Записывает в BrushRadius значение Radius
68 Записывает в BrushPosition значение Position
69 Записывает в BrushNormal значение Normal
70 Записывает в BrushFalloff значение Falloff
71 Записывает в BrushStrength значение Strength
73 Если (AttachedComponent != nullptr)
75   Объявляет — FTransform Transform = AttachedComponent->GetComponentTransform();
77   Если (ScaleInitializedComponent != AttachedComponent)
79     Записывает в InitialComponentScale значение Transform.GetScale3D()
80     Обновляет InitialComponentScale операцией *= с 1.0f / InitialComponentScale.Z
81     Записывает в ScaleInitializedComponent значение AttachedComponent
84   Вызывает Transform.SetTranslation(BrushPosition)
86   Объявляет — FQuat CurRotation = Transform.GetRotation();
87   Объявляет — FQuat ApplyRotation = FQuat::FindBetween(CurRotation.GetAxisZ(), BrushNormal);
88   Вызывает Transform.SetRotation(ApplyRotation * CurRotation)
90   Вызывает Transform.SetScale3D(Radius * InitialComponentScale)
92   Вызывает AttachedComponent->SetWorldTransform(Transform)
```

<a id="sym-1443207"></a>

## UBrushStampIndicator::Update

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/BrushStampIndicator.cpp, строка 98 · function

```
void UBrushStampIndicator::Update(float Radius,const FTransform & WorldTransform,float Falloff)
```

AST · строки 98–120

```
100 Записывает в BrushRadius значение Radius
101 Записывает в BrushPosition значение WorldTransform.GetLocation()
102 Записывает в BrushNormal значение WorldTransform.GetRotation().GetAxisZ()
103 Записывает в BrushFalloff значение Falloff
105 Если (AttachedComponent != nullptr)
107   Объявляет — FTransform Transform = WorldTransform;
109   Если (ScaleInitializedComponent != AttachedComponent)
111     Записывает в InitialComponentScale значение AttachedComponent->GetComponentTransform().GetScale3D()
112     Обновляет InitialComponentScale операцией *= с 1.0f / InitialComponentScale.Z
113     Записывает в ScaleInitializedComponent значение AttachedComponent
116   Вызывает Transform.SetScale3D(Radius * InitialComponentScale)
118   Вызывает AttachedComponent->SetWorldTransform(Transform)
```

<a id="sym-1443208"></a>

## CombinedTransformGizmoLocals::__anoncc13f4e50102

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/CombinedTransformGizmo.cpp, строка 63 · function

```
CombinedTransformGizmoLocals::__anoncc13f4e50102(const UE::GizmoRenderingUtil::ISceneViewInterface& View, const FTransform& ComponentToWorld)
```

Лямбда AST · строки 63–73

```
61 Захват лямбды — []
64 Объявляет — static const double ARROW_RENDERVISIBILITY_DOT_THRESHOLD = FMath::Cos(FMath::DegreesToRadians(3));
66 Объявляет — FVector ViewDirection = View.IsPerspectiveProjection() ? ComponentToWorld.GetLocation() - View.GetViewLocation() : View.GetViewDirection();
68 Вызывает ViewDirection.Normalize()
69 Объявляет — FVector ArrowDirection = ComponentToWorld.TransformVector(FVector::XAxisVector);
70 Вызывает ArrowDirection.Normalize()
72 Возвращает FMath::Abs(FVector::DotProduct(ArrowDirection, ViewDirection)) <= ARROW_RENDERVISIBILITY_DOT_THRESHOLD
```

<a id="sym-1443209"></a>

## CombinedTransformGizmoLocals::__anoncc13f4e50202

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/CombinedTransformGizmo.cpp, строка 76 · function

```
CombinedTransformGizmoLocals::__anoncc13f4e50202(const UE::GizmoRenderingUtil::ISceneViewInterface& View, const FTransform& ComponentToWorld)
```

Лямбда AST · строки 76–87

```
74 Захват лямбды — []
77 Объявляет — static const double RECTANGLE_RENDERVISIBILITY_DOT_THRESHOLD = FMath::Cos(FMath::DegreesToRadians(87));
77 Операция — ;
79 Объявляет — FVector ViewDirection = View.IsPerspectiveProjection() ? ComponentToWorld.GetLocation() - View.GetViewLocation() : View.GetViewDirection();
81 Вызывает ViewDirection.Normalize()
82 Объявляет — FVector PlaneNormal = ComponentToWorld.TransformVector(FVector::XAxisVector);
83 Вызывает PlaneNormal.Normalize()
85 Возвращает FMath::Abs(FVector::DotProduct(PlaneNormal, ViewDirection)) >= RECTANGLE_RENDERVISIBILITY_DOT_THRESHOLD
```

<a id="sym-1443210"></a>

## CombinedTransformGizmoLocals::AxisToLegacyColor

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/CombinedTransformGizmo.cpp, строка 99 · function

```
FLinearColor CombinedTransformGizmoLocals::AxisToLegacyColor(EAxis::Type Axis)
```

AST · строки 99–113

```
101 Выбор ветви — switch (Axis)
103   Ветка EAxis::X
104     Возвращает FLinearColor::Red
105   Ветка EAxis::Y
106     Возвращает FLinearColor::Green
107   Ветка EAxis::Z
108     Возвращает FLinearColor::Blue
109   Ветка default
110     Вызывает ensure(false)
112 Возвращает FLinearColor::Black
```

<a id="sym-1443211"></a>

## CombinedTransformGizmoLocals::AxisToVector

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/CombinedTransformGizmo.cpp, строка 114 · function

```
FVector CombinedTransformGizmoLocals::AxisToVector(EAxis::Type Axis)
```

AST · строки 114–128

```
116 Выбор ветви — switch (Axis)
118   Ветка EAxis::X
119     Возвращает FVector::XAxisVector
120   Ветка EAxis::Y
121     Возвращает FVector::YAxisVector
122   Ветка EAxis::Z
123     Возвращает FVector::ZAxisVector
124   Ветка default
125     Вызывает ensure(false)
127 Возвращает FVector::XAxisVector
```

<a id="sym-1443212"></a>

## CombinedTransformGizmoLocals::AxisToLegacyPairOfVectors

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/CombinedTransformGizmo.cpp, строка 129 · function

```
void CombinedTransformGizmoLocals::AxisToLegacyPairOfVectors(EAxis::Type Axis,FVector & Vector1,FVector & Vector2)
```

AST · строки 129–148

```
131 Выбор ветви — switch (Axis)
133   Ветка EAxis::X
134     Записывает в Vector1 значение FVector::YAxisVector
135     Записывает в Vector2 значение FVector::ZAxisVector
136     Завершает вызов без значения
137   Ветка EAxis::Y
138     Записывает в Vector1 значение FVector::XAxisVector
139     Записывает в Vector2 значение FVector::ZAxisVector
140     Завершает вызов без значения
141   Ветка EAxis::Z
142     Записывает в Vector1 значение FVector::XAxisVector
143     Записывает в Vector2 значение FVector::YAxisVector
144     Завершает вызов без значения
145   Ветка default
146     Вызывает ensure(false)
```

<a id="sym-1443213"></a>

## CombinedTransformGizmoLocals::GetSubElementFlagsFromActor

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/CombinedTransformGizmo.cpp, строка 151 · function

```
ETransformGizmoSubElements CombinedTransformGizmoLocals::GetSubElementFlagsFromActor(ACombinedTransformGizmoActor * GizmoActor)
```

AST · строки 151–182

```
153 Объявляет — ETransformGizmoSubElements Elements = ETransformGizmoSubElements::None;
154 Если (!GizmoActor)
156   Возвращает Elements
159 Если (GizmoActor->TranslateX)
159   Обновляет Elements операцией |= с ETransformGizmoSubElements::TranslateAxisX
160 Если (GizmoActor->TranslateY)
160   Обновляет Elements операцией |= с ETransformGizmoSubElements::TranslateAxisY
161 Если (GizmoActor->TranslateZ)
161   Обновляет Elements операцией |= с ETransformGizmoSubElements::TranslateAxisZ
162 Если (GizmoActor->TranslateXY)
162   Обновляет Elements операцией |= с ETransformGizmoSubElements::TranslatePlaneXY
163 Если (GizmoActor->TranslateYZ)
163   Обновляет Elements операцией |= с ETransformGizmoSubElements::TranslatePlaneYZ
164 Если (GizmoActor->TranslateXZ)
164   Обновляет Elements операцией |= с ETransformGizmoSubElements::TranslatePlaneXZ
165 Если (GizmoActor->FreeTranslateHandle)
165   Обновляет Elements операцией |= с ETransformGizmoSubElements::FreeTranslate
167 Если (GizmoActor->RotateX)
167   Обновляет Elements операцией |= с ETransformGizmoSubElements::RotateAxisX
168 Если (GizmoActor->RotateY)
168   Обновляет Elements операцией |= с ETransformGizmoSubElements::RotateAxisY
169 Если (GizmoActor->RotateZ)
169   Обновляет Elements операцией |= с ETransformGizmoSubElements::RotateAxisZ
170 Если (GizmoActor->FreeRotateHandle)
170   Обновляет Elements операцией |= с ETransformGizmoSubElements::FreeRotate
172 Если (GizmoActor->AxisScaleX)
172   Обновляет Elements операцией |= с ETransformGizmoSubElements::ScaleAxisX
173 Если (GizmoActor->AxisScaleY)
173   Обновляет Elements операцией |= с ETransformGizmoSubElements::ScaleAxisY
174 Если (GizmoActor->AxisScaleZ)
174   Обновляет Elements операцией |= с ETransformGizmoSubElements::ScaleAxisZ
175 Если (GizmoActor->PlaneScaleXY)
175   Обновляет Elements операцией |= с ETransformGizmoSubElements::ScalePlaneXY
176 Если (GizmoActor->PlaneScaleYZ)
176   Обновляет Elements операцией |= с ETransformGizmoSubElements::ScalePlaneYZ
177 Если (GizmoActor->PlaneScaleXZ)
177   Обновляет Elements операцией |= с ETransformGizmoSubElements::ScalePlaneXZ
179 Если (GizmoActor->UniformScale)
179   Обновляет Elements операцией |= с ETransformGizmoSubElements::ScaleUniform
181 Возвращает Elements
```

<a id="sym-1443214"></a>

## ACombinedTransformGizmoActor::ACombinedTransformGizmoActor

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/CombinedTransformGizmo.cpp, строка 185 · function

```
ACombinedTransformGizmoActor::ACombinedTransformGizmoActor()
```

AST · строки 185–193

```
188 Объявляет — USphereComponent* SphereComponent = CreateDefaultSubobject<USphereComponent>(TEXT("GizmoCenter"));
189 Записывает в RootComponent значение SphereComponent
190 Вызывает SphereComponent->InitSphereRadius(1.0f)
191 Вызывает SphereComponent->SetVisibility(false)
192 Вызывает SphereComponent->SetCollisionProfileName(UCollisionProfile::NoCollision_ProfileName)
```

<a id="sym-1443215"></a>

## ACombinedTransformGizmoActor::ReplaceSubGizmoComponent

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/CombinedTransformGizmo.cpp, строка 198 · function

```
bool ACombinedTransformGizmoActor::ReplaceSubGizmoComponent(ETransformGizmoSubElements Element,UPrimitiveComponent * NewComponent,const FTransform & SubGizmoToGizmo,UPrimitiveComponent ** ReplacedComponentOut)
```

AST · строки 198–315

```
204 Если (NewComponent && !ensure(NewComponent->GetOwner() == this))
206   Возвращает false
209 Объявляет — auto ReplaceComponent = [this, &SubGizmoToGizmo, NewComponent, ReplacedComponentOut](TObjectPtr<UPrimitiveComponent>& ComponentToReplace) { if (ComponentToReplace) { ComponentToReplace->DestroyComponent(); } if (ReplacedComponentOut) { *ReplacedComponentOut = ComponentToReplace; } ComponentToReplace = NewComponent; if (NewComponent) { AddInstanceComponent(NewComponent); NewComponent->AttachToComponent(GetRootComponent(), FAttachmentTransformRules::KeepRelativeTransform); NewComponent->SetRelativeTransform(SubGizmoToGizmo); if (!NewComponent->IsRegistered()) { NewComponent->RegisterComponent(); } } };
234 Выбор ветви — switch (Element)
236   Ветка ETransformGizmoSubElements::TranslateAxisX
237     Вызывает ReplaceComponent(TranslateX)
238     Выходит из ближайшего цикла или switch — break;
239   Ветка ETransformGizmoSubElements::TranslateAxisY
240     Вызывает ReplaceComponent(TranslateY)
241     Выходит из ближайшего цикла или switch — break;
242   Ветка ETransformGizmoSubElements::TranslateAxisZ
243     Вызывает ReplaceComponent(TranslateZ)
244     Выходит из ближайшего цикла или switch — break;
245   Ветка ETransformGizmoSubElements::TranslatePlaneXY
246     Вызывает ReplaceComponent(TranslateXY)
247     Выходит из ближайшего цикла или switch — break;
248   Ветка ETransformGizmoSubElements::TranslatePlaneXZ
249     Вызывает ReplaceComponent(TranslateXZ)
250     Выходит из ближайшего цикла или switch — break;
251   Ветка ETransformGizmoSubElements::TranslatePlaneYZ
252     Вызывает ReplaceComponent(TranslateYZ)
253     Выходит из ближайшего цикла или switch — break;
254   Ветка ETransformGizmoSubElements::RotateAxisX
255     Вызывает ReplaceComponent(RotateX)
256     Выходит из ближайшего цикла или switch — break;
257   Ветка ETransformGizmoSubElements::RotateAxisY
258     Вызывает ReplaceComponent(RotateY)
259     Выходит из ближайшего цикла или switch — break;
260   Ветка ETransformGizmoSubElements::RotateAxisZ
261     Вызывает ReplaceComponent(RotateZ)
262     Выходит из ближайшего цикла или switch — break;
263   Ветка ETransformGizmoSubElements::ScaleAxisX
264     Вызывает ReplaceComponent(AxisScaleX)
265     Если (FullAxisScaleX)
267       Вызывает FullAxisScaleX->DestroyComponent()
268       Записывает в FullAxisScaleX значение nullptr
270     Выходит из ближайшего цикла или switch — break;
271   Ветка ETransformGizmoSubElements::ScaleAxisY
272     Вызывает ReplaceComponent(AxisScaleY)
273     Если (FullAxisScaleY)
275       Вызывает FullAxisScaleY->DestroyComponent()
276       Записывает в FullAxisScaleY значение nullptr
278     Выходит из ближайшего цикла или switch — break;
279   Ветка ETransformGizmoSubElements::ScaleAxisZ
280     Вызывает ReplaceComponent(AxisScaleZ)
281     Если (FullAxisScaleZ)
283       Вызывает FullAxisScaleZ->DestroyComponent()
284       Записывает в FullAxisScaleZ значение nullptr
286     Выходит из ближайшего цикла или switch — break;
287   Ветка ETransformGizmoSubElements::ScalePlaneXY
288     Вызывает ReplaceComponent(PlaneScaleXY)
289     Выходит из ближайшего цикла или switch — break;
290   Ветка ETransformGizmoSubElements::ScalePlaneXZ
291     Вызывает ReplaceComponent(PlaneScaleXZ)
292     Выходит из ближайшего цикла или switch — break;
293   Ветка ETransformGizmoSubElements::ScalePlaneYZ
294     Вызывает ReplaceComponent(PlaneScaleYZ)
295     Выходит из ближайшего цикла или switch — break;
296   Ветка ETransformGizmoSubElements::ScaleUniform
297     Вызывает ReplaceComponent(UniformScale)
298     Выходит из ближайшего цикла или switch — break;
300   Ветка ETransformGizmoSubElements::RotateAllAxes
301     Вызывает ReplaceComponent(RotationSphere)
302     Выходит из ближайшего цикла или switch — break;
303   Ветка ETransformGizmoSubElements::FreeRotate
304     Вызывает ReplaceComponent(FreeRotateHandle)
305     Выходит из ближайшего цикла или switch — break;
306   Ветка ETransformGizmoSubElements::FreeTranslate
307     Вызывает ReplaceComponent(FreeTranslateHandle)
308     Выходит из ближайшего цикла или switch — break;
309   Ветка default
310     Вызывает UE_LOGF(LogGeometry, Warning, "UCombinedTransformGizmo::SetSubGizmoComponent currently only supports a " "single sub gizmo element at a time.")
312     Возвращает false
314 Возвращает true
```

<a id="sym-1443216"></a>

## ACombinedTransformGizmoActor::ReplaceSubGizmoComponent::__anoncc13f4e50302

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/CombinedTransformGizmo.cpp, строка 210 · function

```
ACombinedTransformGizmoActor::ReplaceSubGizmoComponent::__anoncc13f4e50302(TObjectPtr<UPrimitiveComponent>& ComponentToReplace)
```

Лямбда AST · строки 210–232

```
209 Захват лямбды — [this, &SubGizmoToGizmo, NewComponent, ReplacedComponentOut]
211 Если (ComponentToReplace)
213   Вызывает ComponentToReplace->DestroyComponent()
215 Если (ReplacedComponentOut)
217   Записывает в *ReplacedComponentOut значение ComponentToReplace
220 Записывает в ComponentToReplace значение NewComponent
222 Если (NewComponent)
224   Вызывает AddInstanceComponent(NewComponent)
225   Вызывает NewComponent->AttachToComponent(GetRootComponent(), FAttachmentTransformRules::KeepRelativeTransform)
226   Вызывает NewComponent->SetRelativeTransform(SubGizmoToGizmo)
227   Если (!NewComponent->IsRegistered())
229     Вызывает NewComponent->RegisterComponent()
```

<a id="sym-1443217"></a>

## ACombinedTransformGizmoActor::ConstructDefault3AxisGizmo

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/CombinedTransformGizmo.cpp, строка 317 · function

```
ACombinedTransformGizmoActor * ACombinedTransformGizmoActor::ConstructDefault3AxisGizmo(UWorld * World,UGizmoViewContext * GizmoViewContext)
```

Возвращает результат ConstructCustom3AxisGizmo с аргументами World, GizmoViewContext, ETransformGizmoSubElements::TranslateAllAxes | ETransformGizmoSubElements::TranslateAllPlanes | ETransformGizmoSubElements::RotateAllAxes | ETransformGizmoSubElements::ScaleAllAxes | ETransformGizmoSubElements::ScaleAllPlanes | ETransformGizmoSubElements::ScaleUniform . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 317–327

```
319 Возвращает ConstructCustom3AxisGizmo(World, GizmoViewContext, ETransformGizmoSubElements::TranslateAllAxes | ETransformGizmoSubElements::TranslateAllPlanes | ETransformGizmoSubElements::RotateAllAxes | ETransformGizmoSubElements::ScaleAllAxes | ETransformGizmoSubElements::ScaleAllPlanes | ETransformGizmoSubElements::ScaleUniform )
```

<a id="sym-1443218"></a>

## ACombinedTransformGizmoActor::ConstructCustom3AxisGizmo

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/CombinedTransformGizmo.cpp, строка 330 · function

```
ACombinedTransformGizmoActor * ACombinedTransformGizmoActor::ConstructCustom3AxisGizmo(UWorld * World,UGizmoViewContext * GizmoViewContext,ETransformGizmoSubElements Elements)
```

AST · строки 330–749

```
334 Объявляет — using namespace CombinedTransformGizmoLocals;
335 Операция — using FSubGizmoTransformAdjuster = UE::GizmoRenderingUtil::FSubGizmoTransformAdjuster;
337 Объявляет — FActorSpawnParameters SpawnInfo;
338 Объявляет — ACombinedTransformGizmoActor* NewActor = World->SpawnActor<ACombinedTransformGizmoActor>(FVector::ZeroVector, FRotator::ZeroRotator, SpawnInfo);
340 Объявляет — float GizmoLineThickness = 3.0f;
342 Операция — enum class EMirror { Always, WhenCombined, Never }
350 Объявляет — auto AddMeshGizmoComponent = [GizmoViewContext, NewActor](const TCHAR* MeshPath, const FLinearColor& Color, const FTransform& RelativeTransform, EMirror Mirror, bool bAddHoverMaterial = true) -> UViewAdjustedStaticMeshGizmoComponent* { UStaticMesh* Mesh = LoadObject<UStaticMesh>(nullptr, MeshPath); if (!ensure(Mesh)) { return nullptr; } UViewAdjustedStaticMeshGizmoComponent* Component = UE::GizmoRenderingUtil::CreateDefaultMaterialGizmoMeshComponent( Mesh, GizmoViewContext, NewActor, Color, bAddHoverMaterial); if (!ensure(Component)) { return nullptr; } NewActor->AddInstanceComponent(Component); Component->AttachToComponent(NewActor->GetRootComponent(), FAttachmentTransformRules::KeepRelativeTransform); Component->SetRelativeTransform(RelativeTransform); Component->RegisterComponent(); TSharedPtr<FSubGizmoTransformAdjuster> Adjuster = FSubGizmoTransformAdjuster::AddTransformAdjuster( Component, NewActor->GetRootComponent(), Mirror == EMirror::Always); if (Mirror == EMirror::WhenCombined) { NewActor->AdjustersThatMirrorOnlyInCombinedMode.Add(Adjuster); } return Component; };
379 Объявляет — auto MakeAxisArrowFunc = [World, NewActor, GizmoViewContext, GizmoLineThickness, &AddMeshGizmoComponent](EAxis::Type ElementAxis) -> UPrimitiveComponent* { if (GizmoDrawMode == DrawModeValue_Meshes) { if (UViewAdjustedStaticMeshGizmoComponent* Component = AddMeshGizmoComponent( TEXT("/Engine/InteractiveToolsFramework/Meshes/GizmoArrowHandle"), UE::GizmoRenderingUtil::GetDefaultAxisColor(ElementAxis), UE::GizmoUtil::GetRotatedBasisTransform( // Transform for the X axis, relative to gizmo root FTransform(FQuat::Identity, FVector::ZeroVector, FVector::OneVector), ElementAxis), EMirror::WhenCombined)) { Component->SetRenderVisibilityFunction(ShouldAxisBeVisible); return Component; } } UGizmoArrowComponent* Component = AddDefaultArrowComponent(World, NewActor, GizmoViewContext, AxisToLegacyColor(ElementAxis), AxisToVector(ElementAxis), 60.0f); Component->Gap = 20.0f; Component->Thickness = GizmoLineThickness; Component->NotifyExternalPropertyUpdates(); return Component; };
403 Если ((Elements & ETransformGizmoSubElements::TranslateAxisX) != ETransformGizmoSubElements::None)
405   Записывает в NewActor->TranslateX значение MakeAxisArrowFunc(EAxis::X)
407 Если ((Elements & ETransformGizmoSubElements::TranslateAxisY) != ETransformGizmoSubElements::None)
409   Записывает в NewActor->TranslateY значение MakeAxisArrowFunc(EAxis::Y)
411 Если ((Elements & ETransformGizmoSubElements::TranslateAxisZ) != ETransformGizmoSubElements::None)
413   Записывает в NewActor->TranslateZ значение MakeAxisArrowFunc(EAxis::Z)
417 Объявляет — auto MakePlaneRectFunc = [World, NewActor, GizmoViewContext, GizmoLineThickness, &AddMeshGizmoComponent](EAxis::Type ElementAxis) -> UPrimitiveComponent* { if (GizmoDrawMode == DrawModeValue_Meshes) { if (UViewAdjustedStaticMeshGizmoComponent* Component = AddMeshGizmoComponent( TEXT("/Engine/InteractiveToolsFramework/Meshes/GizmoPlaneHandle"), UE::GizmoRenderingUtil::GetDefaultAxisColor(ElementAxis), UE::GizmoUtil::GetRotatedBasisTransform( // Transform for the X axis, relative to gizmo root FTransform(FQuat::Identity, FVector(0, 40, 40), FVector::One()), ElementAxis), EMirror::WhenCombined)) { Component->SetRenderVisibilityFunction(ShouldPlaneBeVisible); return Component; } } // If we got to here, then we're creating the PDI drawn rectangle component FVector AxisX, AxisY; AxisToLegacyPairOfVectors(ElementAxis, AxisX, AxisY); UGizmoRectangleComponent* Component = AddDefaultRectangleComponent(World, NewActor, GizmoViewContext, AxisToLegacyColor(ElementAxis), AxisX, AxisY); Component->LengthX = Component->LengthY = 30.0f; Component->SegmentFlags = 0x2 | 0x4; Component->Thickness = GizmoLineThickness; Component->NotifyExternalPropertyUpdates(); return Component; };
445 Если ((Elements & ETransformGizmoSubElements::TranslatePlaneYZ) != ETransformGizmoSubElements::None)
447   Записывает в NewActor->TranslateYZ значение MakePlaneRectFunc(EAxis::X)
449 Если ((Elements & ETransformGizmoSubElements::TranslatePlaneXZ) != ETransformGizmoSubElements::None)
451   Записывает в NewActor->TranslateXZ значение MakePlaneRectFunc(EAxis::Y)
453 Если ((Elements & ETransformGizmoSubElements::TranslatePlaneXY) != ETransformGizmoSubElements::None)
455   Записывает в NewActor->TranslateXY значение MakePlaneRectFunc(EAxis::Z)
457 Если ((Elements & ETransformGizmoSubElements::FreeTranslate) != ETransformGizmoSubElements::None)
459   Записывает в NewActor->FreeTranslateHandle значение nullptr
460   Если (GizmoDrawMode == DrawModeValue_Meshes)
462     Записывает в NewActor->FreeTranslateHandle значение AddMeshGizmoComponent( TEXT("/Engine/InteractiveToolsFramework/Meshes/GizmoSphereHandle"), FreeTranslateColor, FTransform::Identity, EMirror::Never)
469   Если (!NewActor->FreeTranslateHandle)
471     Объявляет — float BoxSize = 20.0f;
473     Записывает в NewActor->FreeTranslateHandle значение AddDefaultBoxComponent(World, NewActor, GizmoViewContext, FLinearColor::Gray, FVector(BoxSize / 2, BoxSize / 2, BoxSize / 2), FVector(BoxSize, BoxSize, BoxSize))
478 Объявляет — auto MakeAxisRotateCircleFunc = [World, NewActor, GizmoViewContext, GizmoLineThickness, &AddMeshGizmoComponent](EAxis::Type ElementAxis) -> UPrimitiveComponent* { if (GizmoDrawMode == DrawModeValue_Meshes) { FLinearColor Color = UE::GizmoRenderingUtil::GetDefaultAxisColor(ElementAxis); Color.A = 0.75f; // Partially transparent, like editor gizmo if (UViewAdjustedStaticMeshGizmoComponent* Component = AddMeshGizmoComponent( TEXT("/Engine/InteractiveToolsFramework/Meshes/GizmoQuarterCircleHandle"), Color, UE::GizmoUtil::GetRotatedBasisTransform( FTransform(FQuat::Identity, FVector::ZeroVector, FVector::OneVector), ElementAxis), EMirror::Always)) { Component->SetRenderVisibilityFunction(ShouldPlaneBeVisible); UStaticMesh* SubstituteMesh = LoadObject<UStaticMesh>(nullptr, TEXT("/Engine/InteractiveToolsFramework/Meshes/GizmoFullCircleHandle")); if (SubstituteMesh) { UViewAdjustedStaticMeshGizmoComponent* SubstituteComponent = UE::GizmoRenderingUtil::CreateDefaultMaterialGizmoMeshComponent( SubstituteMesh, GizmoViewContext, Component, Color, // No need for hover material false); if (SubstituteComponent) { Component->SetSubstituteInteractionComponent(SubstituteComponent); UE::GizmoRenderingUtil::FSubGizmoTransformAdjuster::AddTransformAdjuster( SubstituteComponent, NewActor->GetRootComponent(), /*bMirror*/ false); } } return Component; } } UGizmoCircleComponent* Component = AddDefaultCircleComponent(World, NewActor, GizmoViewContext, AxisToLegacyColor(ElementAxis), AxisToVector(ElementAxis), 120.0f); Component->Thickness = GizmoLineThickness; Component->NotifyExternalPropertyUpdates(); return Component; };
524 Объявляет — bool bAnyRotate = false;
525 Если ((Elements & ETransformGizmoSubElements::RotateAxisX) != ETransformGizmoSubElements::None)
527   Записывает в NewActor->RotateX значение MakeAxisRotateCircleFunc(EAxis::X)
528   Записывает в bAnyRotate значение true
530 Если ((Elements & ETransformGizmoSubElements::RotateAxisY) != ETransformGizmoSubElements::None)
532   Записывает в NewActor->RotateY значение MakeAxisRotateCircleFunc(EAxis::Y)
533   Записывает в bAnyRotate значение true
535 Если ((Elements & ETransformGizmoSubElements::RotateAxisZ) != ETransformGizmoSubElements::None)
537   Записывает в NewActor->RotateZ значение MakeAxisRotateCircleFunc(EAxis::Z)
538   Записывает в bAnyRotate значение true
543 Если (bAnyRotate && GizmoDrawMode != DrawModeValue_Meshes)
545   Объявляет — UGizmoCircleComponent* SphereEdge = NewObject<UGizmoCircleComponent>(NewActor);
546   Вызывает NewActor->AddInstanceComponent(SphereEdge)
547   Вызывает SphereEdge->AttachToComponent(NewActor->GetRootComponent(), FAttachmentTransformRules::KeepRelativeTransform)
548   Вызывает SphereEdge->SetGizmoViewContext(GizmoViewContext)
549   Записывает в SphereEdge->Color значение FLinearColor::Gray
550   Записывает в SphereEdge->Thickness значение 1.0f
551   Записывает в SphereEdge->Radius значение 120.0f
552   Записывает в SphereEdge->bViewAligned значение true
553   Вызывает SphereEdge->RegisterComponent()
554   Записывает в NewActor->RotationSphere значение SphereEdge
557 Если ((Elements & ETransformGizmoSubElements::FreeRotate) != ETransformGizmoSubElements::None)
559   Записывает в NewActor->FreeRotateHandle значение nullptr
560   Если (GizmoDrawMode == DrawModeValue_Meshes)
562     Записывает в NewActor->FreeRotateHandle значение AddMeshGizmoComponent( TEXT("/Engine/InteractiveToolsFramework/Meshes/GizmoSphereHandle"), FreeRotateColor, FTransform(FQuat::Identity, FVector::ZeroVector, FVector(9)), EMirror::Never, /*bAddHoverMaterial*/ false)
569   Если (!NewActor->FreeRotateHandle)
571     Объявляет — float BoxSize = 20.0f;
573     Записывает в NewActor->FreeRotateHandle значение AddDefaultBoxComponent(World, NewActor, GizmoViewContext, FLinearColor::Gray, FVector(BoxSize/2, BoxSize/2, BoxSize/2), FVector(BoxSize, BoxSize, BoxSize))
579 Если ((Elements & ETransformGizmoSubElements::ScaleUniform) != ETransformGizmoSubElements::None)
581   Записывает в NewActor->UniformScale значение nullptr
582   Если (GizmoDrawMode == DrawModeValue_Meshes)
584     Записывает в NewActor->UniformScale значение AddMeshGizmoComponent( TEXT("/Engine/InteractiveToolsFramework/Meshes/GizmoBoxHandle"), UniformScaleColor, FTransform::Identity, EMirror::Never)
591   Если (!NewActor->UniformScale)
593     Объявляет — float BoxSize = 20.0f;
594     Объявляет — UGizmoBoxComponent* ScaleComponent = AddDefaultBoxComponent(World, NewActor, GizmoViewContext, FLinearColor::Black, FVector(BoxSize/2, BoxSize/2, BoxSize/2), FVector(BoxSize, BoxSize, BoxSize));
596     Записывает в NewActor->UniformScale значение ScaleComponent
602 Объявляет — auto MakeAxisScaleFunc = [World, NewActor, GizmoViewContext, GizmoLineThickness, &AddMeshGizmoComponent](EAxis::Type ElementAxis, const FVector& PerpendicularAxis, bool bLockSinglePlane, TObjectPtr<UPrimitiveComponent>& FullHandleOut) -> UPrimitiveComponent* { if (GizmoDrawMode == DrawModeValue_Meshes) { if (UViewAdjustedStaticMeshGizmoComponent* Component = AddMeshGizmoComponent( TEXT("/Engine/InteractiveToolsFramework/Meshes/GizmoBoxHandle"), UE::GizmoRenderingUtil::GetDefaultAxisColor(ElementAxis), UE::GizmoUtil::GetRotatedBasisTransform( FTransform(FQuat::Identity, FVector(130, 0, 0), FVector(0.8)), ElementAxis), EMirror::WhenCombined)) { Component->SetRenderVisibilityFunction(ShouldAxisBeVisible); // Also try to add a full handle to use when we're not using a combined gizmo. FullHandleOut = AddMeshGizmoComponent( TEXT("/Engine/InteractiveToolsFramework/Meshes/GizmoBoxArrowHandle"), UE::GizmoRenderingUtil::GetDefaultAxisColor(ElementAxis), UE::GizmoUtil::GetRotatedBasisTransform( FTransform(FQuat::Identity, FVector::ZeroVector, FVector::One()), ElementAxis), EMirror::WhenCombined); if (FullHandleOut) { FullHandleOut->SetVisibility(false); } return Component; } } UGizmoRectangleComponent* ScaleComponent = AddDefaultRectangleComponent(World, NewActor, GizmoViewContext, AxisToLegacyColor(ElementAxis), AxisToVector(ElementAxis), PerpendicularAxis); ScaleComponent->OffsetX = 140.0f; ScaleComponent->OffsetY = -10.0f; ScaleComponent->LengthX = 7.0f; ScaleComponent->LengthY = 20.0f; ScaleComponent->Thickness = GizmoLineThickness; ScaleComponent->bOrientYAccordingToCamera = !bLockSinglePlane; ScaleComponent->NotifyExternalPropertyUpdates(); ScaleComponent->SegmentFlags = 0x1 | 0x2 | 0x4; // | 0x8; return ScaleComponent; };
651 Объявляет — auto ConfigureAdditionalAxis = [&Elements](ETransformGizmoSubElements AxisToTest, int32& TotalAxisCount, FVector& NewPerpendicularAxis) { if ((Elements & ETransformGizmoSubElements::ScaleAxisX & AxisToTest) != ETransformGizmoSubElements::None) { TotalAxisCount++; NewPerpendicularAxis = FVector(1, 0, 0); return; } if ((Elements & ETransformGizmoSubElements::ScaleAxisY & AxisToTest) != ETransformGizmoSubElements::None) { TotalAxisCount++; NewPerpendicularAxis = FVector(0, 1, 0); return; } if ((Elements & ETransformGizmoSubElements::ScaleAxisZ & AxisToTest) != ETransformGizmoSubElements::None) { TotalAxisCount++; NewPerpendicularAxis = FVector(0, 0, 1); return; } };
672 Если ((Elements & ETransformGizmoSubElements::ScaleAxisX) != ETransformGizmoSubElements::None)
674   Объявляет — int32 TotalAxisCount = 1;
675   Объявляет — FVector PerpendicularAxis(0,1,0);
676   Вызывает ConfigureAdditionalAxis(ETransformGizmoSubElements::ScaleAxisY, TotalAxisCount, PerpendicularAxis)
677   Вызывает ConfigureAdditionalAxis(ETransformGizmoSubElements::ScaleAxisZ, TotalAxisCount, PerpendicularAxis)
678   Записывает в NewActor->AxisScaleX значение MakeAxisScaleFunc(EAxis::X, PerpendicularAxis, TotalAxisCount == 2, NewActor->FullAxisScaleX)
682 Если ((Elements & ETransformGizmoSubElements::ScaleAxisY) != ETransformGizmoSubElements::None)
684   Объявляет — int32 TotalAxisCount = 1;
685   Объявляет — FVector PerpendicularAxis(1, 0, 0);
686   Вызывает ConfigureAdditionalAxis(ETransformGizmoSubElements::ScaleAxisX, TotalAxisCount, PerpendicularAxis)
687   Вызывает ConfigureAdditionalAxis(ETransformGizmoSubElements::ScaleAxisZ, TotalAxisCount, PerpendicularAxis)
688   Записывает в NewActor->AxisScaleY значение MakeAxisScaleFunc(EAxis::Y, PerpendicularAxis, TotalAxisCount == 2, NewActor->FullAxisScaleY)
692 Если ((Elements & ETransformGizmoSubElements::ScaleAxisZ) != ETransformGizmoSubElements::None)
694   Объявляет — int32 TotalAxisCount = 1;
695   Объявляет — FVector PerpendicularAxis(1, 0, 0);
696   Вызывает ConfigureAdditionalAxis(ETransformGizmoSubElements::ScaleAxisY, TotalAxisCount, PerpendicularAxis)
697   Вызывает ConfigureAdditionalAxis(ETransformGizmoSubElements::ScaleAxisX, TotalAxisCount, PerpendicularAxis)
698   Записывает в NewActor->AxisScaleZ значение MakeAxisScaleFunc(EAxis::Z, PerpendicularAxis, TotalAxisCount == 2, NewActor->FullAxisScaleZ)
703 Объявляет — auto MakePlaneScaleFunc = [World, NewActor, GizmoViewContext, GizmoLineThickness, &AddMeshGizmoComponent](EAxis::Type ElementAxis) -> UPrimitiveComponent* { if (GizmoDrawMode == DrawModeValue_Meshes) { if (UViewAdjustedStaticMeshGizmoComponent* Component = AddMeshGizmoComponent( TEXT("/Engine/InteractiveToolsFramework/Meshes/GizmoCornerHandle"), UE::GizmoRenderingUtil::GetDefaultAxisColor(ElementAxis), UE::GizmoUtil::GetRotatedBasisTransform( // Transform for the X axis, relative to gizmo root FTransform(FQuat::Identity, CornerScalePositionCombined, FVector(CornerScaleHandleScale)), ElementAxis), // We actually adjust the transform of the plane scale handles and swap the adjuster inside // ApplyGizmoActiveMode, so we don't need this one to be updated.
				EMirror::Always))
			{
				Component->SetRenderVisibilityFunction(ShouldPlaneBeVisible);
				return Component;
			}
		}

		// If we got to here, then we're creating the PDI drawn rectangle component FVector Axis0, Axis1; AxisToLegacyPairOfVectors(ElementAxis, Axis0, Axis1); UGizmoRectangleComponent* ScaleComponent = AddDefaultRectangleComponent(World, NewActor, GizmoViewContext, AxisToLegacyColor(ElementAxis), Axis0, Axis1); ScaleComponent->OffsetX = ScaleComponent->OffsetY = 120.0f; ScaleComponent->LengthX = ScaleComponent->LengthY = 20.0f; ScaleComponent->Thickness = GizmoLineThickness; ScaleComponent->NotifyExternalPropertyUpdates(); ScaleComponent->SegmentFlags = 0x2 | 0x4; return ScaleComponent; };
734 Если ((Elements & ETransformGizmoSubElements::ScalePlaneYZ) != ETransformGizmoSubElements::None)
736   Записывает в NewActor->PlaneScaleYZ значение MakePlaneScaleFunc(EAxis::X)
738 Если ((Elements & ETransformGizmoSubElements::ScalePlaneXZ) != ETransformGizmoSubElements::None)
740   Записывает в NewActor->PlaneScaleXZ значение MakePlaneScaleFunc(EAxis::Y)
742 Если ((Elements & ETransformGizmoSubElements::ScalePlaneXY) != ETransformGizmoSubElements::None)
744   Записывает в NewActor->PlaneScaleXY значение MakePlaneScaleFunc(EAxis::Z)
748 Возвращает NewActor
```

<a id="sym-1443219"></a>

## ACombinedTransformGizmoActor::ConstructCustom3AxisGizmo::__anoncc13f4e50402

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/CombinedTransformGizmo.cpp, строка 352 · function

```
UViewAdjustedStaticMeshGizmoComponent * ACombinedTransformGizmoActor::ConstructCustom3AxisGizmo::__anoncc13f4e50402(const TCHAR* MeshPath, const FLinearColor& Color, const FTransform& RelativeTransform, EMirror Mirror, bool bAddHoverMaterial = true)
```

Лямбда AST · строки 352–377

```
350 Захват лямбды — [GizmoViewContext, NewActor]
353 Объявляет — UStaticMesh* Mesh = LoadObject<UStaticMesh>(nullptr, MeshPath);
354 Если (!ensure(Mesh))
356   Возвращает nullptr
359 Объявляет — UViewAdjustedStaticMeshGizmoComponent* Component = UE::GizmoRenderingUtil::CreateDefaultMaterialGizmoMeshComponent( Mesh, GizmoViewContext, NewActor, Color, bAddHoverMaterial);
361 Если (!ensure(Component))
363   Возвращает nullptr
365 Вызывает NewActor->AddInstanceComponent(Component)
366 Вызывает Component->AttachToComponent(NewActor->GetRootComponent(), FAttachmentTransformRules::KeepRelativeTransform)
367 Вызывает Component->SetRelativeTransform(RelativeTransform)
368 Вызывает Component->RegisterComponent()
369 Объявляет — TSharedPtr<FSubGizmoTransformAdjuster> Adjuster = FSubGizmoTransformAdjuster::AddTransformAdjuster( Component, NewActor->GetRootComponent(), Mirror == EMirror::Always);
371 Если (Mirror == EMirror::WhenCombined)
373   Вызывает NewActor->AdjustersThatMirrorOnlyInCombinedMode.Add(Adjuster)
376 Возвращает Component
```

<a id="sym-1443220"></a>

## ACombinedTransformGizmoActor::ConstructCustom3AxisGizmo::__anoncc13f4e50502

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/CombinedTransformGizmo.cpp, строка 380 · function

```
UPrimitiveComponent * ACombinedTransformGizmoActor::ConstructCustom3AxisGizmo::__anoncc13f4e50502(EAxis::Type ElementAxis)
```

Лямбда AST · строки 380–402

```
379 Захват лямбды — [World, NewActor, GizmoViewContext, GizmoLineThickness, &AddMeshGizmoComponent]
381 Если (GizmoDrawMode == DrawModeValue_Meshes)
383   Если (UViewAdjustedStaticMeshGizmoComponent* Component = AddMeshGizmoComponent( TEXT("/Engine/InteractiveToolsFramework/Meshes/GizmoArrowHandle"), UE::GizmoRenderingUtil::GetDefaultAxisColor(ElementAxis), UE::GizmoUtil::GetRotatedBasisTransform( // Transform for the X axis, relative to gizmo root FTransform(FQuat::Identity, FVector::ZeroVector, FVector::OneVector), ElementAxis), EMirror::WhenCombined))
391     Вызывает Component->SetRenderVisibilityFunction(ShouldAxisBeVisible)
392     Возвращает Component
396 Объявляет — UGizmoArrowComponent* Component = AddDefaultArrowComponent(World, NewActor, GizmoViewContext, AxisToLegacyColor(ElementAxis), AxisToVector(ElementAxis), 60.0f);
398 Записывает в Component->Gap значение 20.0f
399 Записывает в Component->Thickness значение GizmoLineThickness
400 Вызывает Component->NotifyExternalPropertyUpdates()
401 Возвращает Component
```

<a id="sym-1443221"></a>

## ACombinedTransformGizmoActor::ConstructCustom3AxisGizmo::__anoncc13f4e50602

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/CombinedTransformGizmo.cpp, строка 418 · function

```
UPrimitiveComponent * ACombinedTransformGizmoActor::ConstructCustom3AxisGizmo::__anoncc13f4e50602(EAxis::Type ElementAxis)
```

Лямбда AST · строки 418–444

```
417 Захват лямбды — [World, NewActor, GizmoViewContext, GizmoLineThickness, &AddMeshGizmoComponent]
419 Если (GizmoDrawMode == DrawModeValue_Meshes)
421   Если (UViewAdjustedStaticMeshGizmoComponent* Component = AddMeshGizmoComponent( TEXT("/Engine/InteractiveToolsFramework/Meshes/GizmoPlaneHandle"), UE::GizmoRenderingUtil::GetDefaultAxisColor(ElementAxis), UE::GizmoUtil::GetRotatedBasisTransform( // Transform for the X axis, relative to gizmo root FTransform(FQuat::Identity, FVector(0, 40, 40), FVector::One()), ElementAxis), EMirror::WhenCombined))
429     Вызывает Component->SetRenderVisibilityFunction(ShouldPlaneBeVisible)
430     Возвращает Component
435 Объявляет — FVector AxisX, AxisY;
436 Вызывает AxisToLegacyPairOfVectors(ElementAxis, AxisX, AxisY)
437 Объявляет — UGizmoRectangleComponent* Component = AddDefaultRectangleComponent(World, NewActor, GizmoViewContext, AxisToLegacyColor(ElementAxis), AxisX, AxisY);
439 Записывает в Component->LengthX значение Component->LengthY = 30.0f
440 Записывает в Component->SegmentFlags значение 0x2 | 0x4
441 Записывает в Component->Thickness значение GizmoLineThickness
442 Вызывает Component->NotifyExternalPropertyUpdates()
443 Возвращает Component
```

<a id="sym-1443222"></a>

## ACombinedTransformGizmoActor::ConstructCustom3AxisGizmo::__anoncc13f4e50702

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/CombinedTransformGizmo.cpp, строка 479 · function

```
UPrimitiveComponent * ACombinedTransformGizmoActor::ConstructCustom3AxisGizmo::__anoncc13f4e50702(EAxis::Type ElementAxis)
```

Лямбда AST · строки 479–522

```
478 Захват лямбды — [World, NewActor, GizmoViewContext, GizmoLineThickness, &AddMeshGizmoComponent]
480 Если (GizmoDrawMode == DrawModeValue_Meshes)
482   Объявляет — FLinearColor Color = UE::GizmoRenderingUtil::GetDefaultAxisColor(ElementAxis);
483   Записывает в Color.A значение 0.75f
485   Если (UViewAdjustedStaticMeshGizmoComponent* Component = AddMeshGizmoComponent( TEXT("/Engine/InteractiveToolsFramework/Meshes/GizmoQuarterCircleHandle"), Color, UE::GizmoUtil::GetRotatedBasisTransform( FTransform(FQuat::Identity, FVector::ZeroVector, FVector::OneVector), ElementAxis), EMirror::Always))
492     Вызывает Component->SetRenderVisibilityFunction(ShouldPlaneBeVisible)
494     Объявляет — UStaticMesh* SubstituteMesh = LoadObject<UStaticMesh>(nullptr, TEXT("/Engine/InteractiveToolsFramework/Meshes/GizmoFullCircleHandle"));
495     Если (SubstituteMesh)
498       Объявляет — UViewAdjustedStaticMeshGizmoComponent* SubstituteComponent = UE::GizmoRenderingUtil::CreateDefaultMaterialGizmoMeshComponent( SubstituteMesh, GizmoViewContext, Component, Color, // No need for hover material false);
502       Если (SubstituteComponent)
504         Вызывает Component->SetSubstituteInteractionComponent(SubstituteComponent)
506         Вызывает UE::GizmoRenderingUtil::FSubGizmoTransformAdjuster::AddTransformAdjuster( SubstituteComponent, NewActor->GetRootComponent(), /*bMirror*/ false)
513     Возвращает Component
517 Объявляет — UGizmoCircleComponent* Component = AddDefaultCircleComponent(World, NewActor, GizmoViewContext, AxisToLegacyColor(ElementAxis), AxisToVector(ElementAxis), 120.0f);
519 Записывает в Component->Thickness значение GizmoLineThickness
520 Вызывает Component->NotifyExternalPropertyUpdates()
521 Возвращает Component
```

<a id="sym-1443223"></a>

## ACombinedTransformGizmoActor::ConstructCustom3AxisGizmo::__anoncc13f4e50802

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/CombinedTransformGizmo.cpp, строка 604 · function

```
UPrimitiveComponent * ACombinedTransformGizmoActor::ConstructCustom3AxisGizmo::__anoncc13f4e50802(EAxis::Type ElementAxis, const FVector& PerpendicularAxis, bool bLockSinglePlane, TObjectPtr<UPrimitiveComponent>& FullHandleOut)
```

Лямбда AST · строки 604–643

```
602 Захват лямбды — [World, NewActor, GizmoViewContext, GizmoLineThickness, &AddMeshGizmoComponent]
605 Если (GizmoDrawMode == DrawModeValue_Meshes)
607   Если (UViewAdjustedStaticMeshGizmoComponent* Component = AddMeshGizmoComponent( TEXT("/Engine/InteractiveToolsFramework/Meshes/GizmoBoxHandle"), UE::GizmoRenderingUtil::GetDefaultAxisColor(ElementAxis), UE::GizmoUtil::GetRotatedBasisTransform( FTransform(FQuat::Identity, FVector(130, 0, 0), FVector(0.8)), ElementAxis), EMirror::WhenCombined))
615     Вызывает Component->SetRenderVisibilityFunction(ShouldAxisBeVisible)
618     Записывает в FullHandleOut значение AddMeshGizmoComponent( TEXT("/Engine/InteractiveToolsFramework/Meshes/GizmoBoxArrowHandle"), UE::GizmoRenderingUtil::GetDefaultAxisColor(ElementAxis), UE::GizmoUtil::GetRotatedBasisTransform( FTransform(FQuat::Identity, FVector::ZeroVector, FVector::One()), ElementAxis), EMirror::WhenCombined)
625     Если (FullHandleOut)
627       Вызывает FullHandleOut->SetVisibility(false)
630     Возвращает Component
634 Объявляет — UGizmoRectangleComponent* ScaleComponent = AddDefaultRectangleComponent(World, NewActor, GizmoViewContext, AxisToLegacyColor(ElementAxis), AxisToVector(ElementAxis), PerpendicularAxis);
636 Записывает в ScaleComponent->OffsetX значение 140.0f
636 Записывает в ScaleComponent->OffsetY значение -10.0f
637 Записывает в ScaleComponent->LengthX значение 7.0f
637 Записывает в ScaleComponent->LengthY значение 20.0f
638 Записывает в ScaleComponent->Thickness значение GizmoLineThickness
639 Записывает в ScaleComponent->bOrientYAccordingToCamera значение !bLockSinglePlane
640 Вызывает ScaleComponent->NotifyExternalPropertyUpdates()
641 Записывает в ScaleComponent->SegmentFlags значение 0x1 | 0x2 | 0x4
642 Возвращает ScaleComponent
```

<a id="sym-1443224"></a>

## ACombinedTransformGizmoActor::ConstructCustom3AxisGizmo::__anoncc13f4e50902

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/CombinedTransformGizmo.cpp, строка 651 · function

```
ACombinedTransformGizmoActor::ConstructCustom3AxisGizmo::__anoncc13f4e50902(ETransformGizmoSubElements AxisToTest, int32& TotalAxisCount, FVector& NewPerpendicularAxis)
```

Лямбда AST · строки 651–670

```
651 Захват лямбды — [&Elements]
652 Если ((Elements & ETransformGizmoSubElements::ScaleAxisX & AxisToTest) != ETransformGizmoSubElements::None)
654   Операция — TotalAxisCount++
655   Записывает в NewPerpendicularAxis значение FVector(1, 0, 0)
656   Завершает вызов без значения
658 Если ((Elements & ETransformGizmoSubElements::ScaleAxisY & AxisToTest) != ETransformGizmoSubElements::None)
660   Операция — TotalAxisCount++
661   Записывает в NewPerpendicularAxis значение FVector(0, 1, 0)
662   Завершает вызов без значения
664 Если ((Elements & ETransformGizmoSubElements::ScaleAxisZ & AxisToTest) != ETransformGizmoSubElements::None)
666   Операция — TotalAxisCount++
667   Записывает в NewPerpendicularAxis значение FVector(0, 0, 1)
668   Завершает вызов без значения
```

<a id="sym-1443225"></a>

## ACombinedTransformGizmoActor::ConstructCustom3AxisGizmo::__anoncc13f4e50a02

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/CombinedTransformGizmo.cpp, строка 704 · function

```
UPrimitiveComponent * ACombinedTransformGizmoActor::ConstructCustom3AxisGizmo::__anoncc13f4e50a02(EAxis::Type ElementAxis)
```

Лямбда AST · строки 704–733

```
703 Захват лямбды — [World, NewActor, GizmoViewContext, GizmoLineThickness, &AddMeshGizmoComponent]
705 Если (GizmoDrawMode == DrawModeValue_Meshes)
707   Если (UViewAdjustedStaticMeshGizmoComponent* Component = AddMeshGizmoComponent( TEXT("/Engine/InteractiveToolsFramework/Meshes/GizmoCornerHandle"), UE::GizmoRenderingUtil::GetDefaultAxisColor(ElementAxis), UE::GizmoUtil::GetRotatedBasisTransform( // Transform for the X axis, relative to gizmo root FTransform(FQuat::Identity, CornerScalePositionCombined, FVector(CornerScaleHandleScale)), ElementAxis), // We actually adjust the transform of the plane scale handles and swap the adjuster inside // ApplyGizmoActiveMode, so we don't need this one to be updated. EMirror::Always))
717     Вызывает Component->SetRenderVisibilityFunction(ShouldPlaneBeVisible)
718     Возвращает Component
723 Объявляет — FVector Axis0, Axis1;
724 Вызывает AxisToLegacyPairOfVectors(ElementAxis, Axis0, Axis1)
725 Объявляет — UGizmoRectangleComponent* ScaleComponent = AddDefaultRectangleComponent(World, NewActor, GizmoViewContext, AxisToLegacyColor(ElementAxis), Axis0, Axis1);
727 Записывает в ScaleComponent->OffsetX значение ScaleComponent->OffsetY = 120.0f
728 Записывает в ScaleComponent->LengthX значение ScaleComponent->LengthY = 20.0f
729 Записывает в ScaleComponent->Thickness значение GizmoLineThickness
730 Вызывает ScaleComponent->NotifyExternalPropertyUpdates()
731 Записывает в ScaleComponent->SegmentFlags значение 0x2 | 0x4
732 Возвращает ScaleComponent
```

<a id="sym-1443226"></a>

## FCombinedTransformGizmoActorFactory::CreateNewGizmoActor

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/CombinedTransformGizmo.cpp, строка 754 · function

```
ACombinedTransformGizmoActor * FCombinedTransformGizmoActorFactory::CreateNewGizmoActor(UWorld * World) const
```

Возвращает результат ACombinedTransformGizmoActor::ConstructCustom3AxisGizmo с аргументами World, GizmoViewContext, EnableElements. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 754–757

```
756 Возвращает ACombinedTransformGizmoActor::ConstructCustom3AxisGizmo(World, GizmoViewContext, EnableElements)
```

<a id="sym-1443227"></a>

## UCombinedTransformGizmoBuilder::BuildGizmo

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/CombinedTransformGizmo.cpp, строка 761 · function

```
UInteractiveGizmo * UCombinedTransformGizmoBuilder::BuildGizmo(const FToolBuilderState & SceneState) const
```

AST · строки 761–786

```
763 Объявляет — UCombinedTransformGizmo* NewGizmo = NewObject<UCombinedTransformGizmo>(SceneState.GizmoManager);
764 Вызывает NewGizmo->SetWorld(SceneState.World)
766 Объявляет — UGizmoViewContext* GizmoViewContext = SceneState.ToolManager->GetContextObjectStore()->FindContext<UGizmoViewContext>();
767 Вызывает check(GizmoViewContext && GizmoViewContext->IsValidLowLevel())
770 Вызывает NewGizmo->SetGizmoActorBuilder(GizmoActorBuilder ? GizmoActorBuilder : MakeShared<FCombinedTransformGizmoActorFactory>(GizmoViewContext))
772 Вызывает NewGizmo->SetSubGizmoBuilderIdentifiers(AxisPositionBuilderIdentifier, PlanePositionBuilderIdentifier, AxisAngleBuilderIdentifier)
775 Если (UpdateHoverFunction)
777   Вызывает NewGizmo->SetUpdateHoverFunction(UpdateHoverFunction)
780 Если (UpdateCoordSystemFunction)
782   Вызывает NewGizmo->SetUpdateCoordSystemFunction(UpdateCoordSystemFunction)
785 Возвращает NewGizmo
```

<a id="sym-1443228"></a>

## UCombinedTransformGizmo::SetWorld

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/CombinedTransformGizmo.cpp, строка 790 · function

```
void UCombinedTransformGizmo::SetWorld(UWorld * WorldIn)
```

Выполняет присваивание this->World из WorldIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 790–793

```
792 Записывает в this->World значение WorldIn
```

<a id="sym-1443229"></a>

## UCombinedTransformGizmo::SetGizmoActorBuilder

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/CombinedTransformGizmo.cpp, строка 795 · function

```
void UCombinedTransformGizmo::SetGizmoActorBuilder(TSharedPtr<FCombinedTransformGizmoActorFactory> Builder)
```

Выполняет присваивание GizmoActorBuilder из Builder. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 795–798

```
797 Записывает в GizmoActorBuilder значение Builder
```

<a id="sym-1443230"></a>

## UCombinedTransformGizmo::SetSubGizmoBuilderIdentifiers

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/CombinedTransformGizmo.cpp, строка 800 · function

```
void UCombinedTransformGizmo::SetSubGizmoBuilderIdentifiers(FString AxisPositionBuilderIdentifierIn,FString PlanePositionBuilderIdentifierIn,FString AxisAngleBuilderIdentifierIn)
```

AST · строки 800–805

```
802 Записывает в AxisPositionBuilderIdentifier значение AxisPositionBuilderIdentifierIn
803 Записывает в PlanePositionBuilderIdentifier значение PlanePositionBuilderIdentifierIn
804 Записывает в AxisAngleBuilderIdentifier значение AxisAngleBuilderIdentifierIn
```

<a id="sym-1443231"></a>

## UCombinedTransformGizmo::SetUpdateHoverFunction

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/CombinedTransformGizmo.cpp, строка 807 · function

```
void UCombinedTransformGizmo::SetUpdateHoverFunction(TFunction<void (UPrimitiveComponent *,bool)> HoverFunction)
```

Выполняет присваивание UpdateHoverFunction из HoverFunction. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 807–810

```
809 Записывает в UpdateHoverFunction значение HoverFunction
```

<a id="sym-1443232"></a>

## UCombinedTransformGizmo::SetUpdateCoordSystemFunction

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/CombinedTransformGizmo.cpp, строка 812 · function

```
void UCombinedTransformGizmo::SetUpdateCoordSystemFunction(TFunction<void (UPrimitiveComponent *,EToolContextCoordinateSystem)> CoordSysFunction)
```

Выполняет присваивание UpdateCoordSystemFunction из CoordSysFunction. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 812–815

```
814 Записывает в UpdateCoordSystemFunction значение CoordSysFunction
```

<a id="sym-1443233"></a>

## UCombinedTransformGizmo::SetSubGizmoComponent

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/CombinedTransformGizmo.cpp, строка 817 · function

```
bool UCombinedTransformGizmo::SetSubGizmoComponent(ETransformGizmoSubElements Element,UPrimitiveComponent * NewComponent,const FTransform & SubGizmoToGizmo)
```

AST · строки 817–983

```
820 Объявляет — using namespace UE::Geometry;
821 Объявляет — using namespace CombinedTransformGizmoLocals;
823 Если (!IsValid(GizmoActor))
825   Возвращает false
828 Объявляет — EAxis::Type Axis = UE::GizmoUtil::ToAxis(Element);
830 Объявляет — UPrimitiveComponent* ReplacedComponent = nullptr;
831 Если (!GizmoActor->ReplaceSubGizmoComponent(Element, NewComponent, SubGizmoToGizmo, &ReplacedComponent))
833   Возвращает false
836 Если (!ActiveTarget)
840   Возвращает true
846 Если (ReplacedComponent)
848   Вызывает ActiveComponents.RemoveSwap(ReplacedComponent)
850   Объявляет — TArray<FSubGizmoInfo>* ArrayToSearch = nullptr;
851   Если ((Element & (ETransformGizmoSubElements::TranslateAllAxes | ETransformGizmoSubElements::TranslateAllPlanes)) != ETransformGizmoSubElements::None)
854     Записывает в ArrayToSearch значение &TranslationSubGizmos
856   Иначе
856     Если ((Element & ETransformGizmoSubElements::RotateAllAxes) != ETransformGizmoSubElements::None)
858       Записывает в ArrayToSearch значение &RotationSubGizmos
860     Иначе
860       Если ((Element & (ETransformGizmoSubElements::ScaleAllAxes | ETransformGizmoSubElements::ScaleAllPlanes)) != ETransformGizmoSubElements::None)
863         Записывает в ArrayToSearch значение &NonUniformScaleSubGizmos
865       Иначе
865         Если ((Element & ETransformGizmoSubElements::ScaleUniform) != ETransformGizmoSubElements::None)
867           Записывает в ArrayToSearch значение &UniformScaleSubGizmos
870   Объявляет — int32 GizmoInfoIndex = -1;
871   Объявляет — FSubGizmoInfo* ExistingGizmoInfo = nullptr;
872   Если (ensure(ArrayToSearch))
874     Записывает в GizmoInfoIndex значение ArrayToSearch->IndexOfByPredicate( [ReplacedComponent](const FSubGizmoInfo& GizmoInfo) { return GizmoInfo.Component == ReplacedComponent; })
876     Если (GizmoInfoIndex >= 0)
878       Записывает в ExistingGizmoInfo значение &(*ArrayToSearch)[GizmoInfoIndex]
882   Если (ensure(ExistingGizmoInfo))
887     Если (UInteractiveGizmo* ExistingGizmo = ExistingGizmoInfo->Gizmo.Get())
889       Вызывает GetGizmoManager()->DestroyGizmo(ExistingGizmo)
890       Вызывает ActiveGizmos.Remove(ExistingGizmo)
892     Вызывает ArrayToSearch->RemoveAtSwap(GizmoInfoIndex)
896 Если (!NewComponent)
900   Возвращает true
903 Объявляет — UE::GizmoUtil::FTransformSubGizmoCommonParams Params;
904 Записывает в Params.TransformProxy значение ActiveTarget
905 Записывает в Params.Axis значение Axis
906 Записывает в Params.Component значение NewComponent
907 Записывает в Params.TransactionProvider значение TransactionProviderAtLastSetActiveTarget
908 Записывает в Params.bManipulatesRootComponent значение true
911 Если (!ensure(SubGizmoSharedState.IsValid()))
913   Записывает в SubGizmoSharedState значение MakeUnique<FTransformSubGizmoSharedState>()
916 Выбор ветви — switch (Element)
918   Ветка ETransformGizmoSubElements::TranslateAxisX
919   Ветка ETransformGizmoSubElements::TranslateAxisY
920   Ветка ETransformGizmoSubElements::TranslateAxisZ
922     Вызывает AddAxisTranslationGizmo(Params, *SubGizmoSharedState)
923     Выходит из ближайшего цикла или switch — break;
925   Ветка ETransformGizmoSubElements::TranslatePlaneXY
926   Ветка ETransformGizmoSubElements::TranslatePlaneXZ
927   Ветка ETransformGizmoSubElements::TranslatePlaneYZ
929     Вызывает AddPlaneTranslationGizmo(Params, *SubGizmoSharedState)
930     Выходит из ближайшего цикла или switch — break;
932   Ветка ETransformGizmoSubElements::RotateAxisX
933   Ветка ETransformGizmoSubElements::RotateAxisY
934   Ветка ETransformGizmoSubElements::RotateAxisZ
936     Вызывает AddAxisRotationGizmo(Params, *SubGizmoSharedState)
937     Выходит из ближайшего цикла или switch — break;
939   Ветка ETransformGizmoSubElements::ScaleAxisX
940   Ветка ETransformGizmoSubElements::ScaleAxisY
941   Ветка ETransformGizmoSubElements::ScaleAxisZ
943     Вызывает AddAxisScaleGizmo(Params, *SubGizmoSharedState)
944     Выходит из ближайшего цикла или switch — break;
946   Ветка ETransformGizmoSubElements::ScalePlaneXY
947   Ветка ETransformGizmoSubElements::ScalePlaneXZ
948   Ветка ETransformGizmoSubElements::ScalePlaneYZ
950     Вызывает AddPlaneScaleGizmo(Params, *SubGizmoSharedState)
951     Выходит из ближайшего цикла или switch — break;
953   Ветка ETransformGizmoSubElements::ScaleUniform
955     Вызывает AddUniformScaleGizmo(Params, *SubGizmoSharedState)
956     Выходит из ближайшего цикла или switch — break;
958   Ветка ETransformGizmoSubElements::FreeTranslate
960     Вызывает AddFreeTranslationGizmo(Params, *SubGizmoSharedState)
961     Выходит из ближайшего цикла или switch — break;
963   Ветка ETransformGizmoSubElements::FreeRotate
965     Вызывает AddFreeRotationGizmo(Params, *SubGizmoSharedState)
966     Выходит из ближайшего цикла или switch — break;
968   Ветка ETransformGizmoSubElements::RotateAllAxes
971     Если (ensure(GizmoActor->RotationSphere == NewComponent))
973       Вызывает ActiveComponents.Add(GizmoActor->RotationSphere)
974       Вызывает RotationSubGizmos.Add(FSubGizmoInfo{ GizmoActor->RotationSphere, nullptr })
976     Выходит из ближайшего цикла или switch — break;
978   Ветка default
979     Возвращает ensure(false)
982 Возвращает true
```

<a id="sym-1443234"></a>

## UCombinedTransformGizmo::SetSubGizmoComponent::__anoncc13f4e50b02

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/CombinedTransformGizmo.cpp, строка 875 · function

```
UCombinedTransformGizmo::SetSubGizmoComponent::__anoncc13f4e50b02(const FSubGizmoInfo& GizmoInfo)
```

Лямбда AST · строки 875–875

```
875 Захват лямбды — [ReplacedComponent]
875 Возвращает GizmoInfo.Component == ReplacedComponent
```

<a id="sym-1443235"></a>

## UCombinedTransformGizmo::SetWorldAlignmentFunctions

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/CombinedTransformGizmo.cpp, строка 985 · function

```
void UCombinedTransformGizmo::SetWorldAlignmentFunctions(TUniqueFunction<bool ()> && ShouldAlignTranslationIn,TUniqueFunction<bool (const FRay &,FVector &)> && TranslationAlignmentRayCasterIn)
```

AST · строки 985–1046

```
990 Записывает в ShouldAlignDestination значение MoveTemp(ShouldAlignTranslationIn)
991 Записывает в DestinationAlignmentRayCaster значение MoveTemp(TranslationAlignmentRayCasterIn)
993 Если (!ensure(IsValid(GizmoActor)))
995   Завершает вызов без значения
1002 Перебор — for (UInteractiveGizmo* SubGizmo : this->ActiveGizmos)
1004   Если (UAxisPositionGizmo* CastGizmo = Cast<UAxisPositionGizmo>(SubGizmo))
1006     Если (UGizmoComponentHitTarget* CastHitTarget = Cast<UGizmoComponentHitTarget>(CastGizmo->HitTarget.GetObject()))
1008       Если (CastHitTarget->Component == GizmoActor->TranslateX || CastHitTarget->Component == GizmoActor->TranslateY || CastHitTarget->Component == GizmoActor->TranslateZ)
1012         Записывает в CastGizmo->ShouldUseCustomDestinationFunc значение [this]() { return ShouldAlignDestination(); }
1013         Записывает в CastGizmo->CustomDestinationFunc значение [this](const UAxisPositionGizmo::FCustomDestinationParams& Params, FVector& OutputPoint) { return DestinationAlignmentRayCaster(*Params.WorldRay, OutputPoint); }
1020   Если (UPlanePositionGizmo* CastGizmo = Cast<UPlanePositionGizmo>(SubGizmo))
1022     Если (UGizmoComponentHitTarget* CastHitTarget = Cast<UGizmoComponentHitTarget>(CastGizmo->HitTarget.GetObject()))
1024       Если (CastHitTarget->Component == GizmoActor->TranslateXY || CastHitTarget->Component == GizmoActor->TranslateXZ || CastHitTarget->Component == GizmoActor->TranslateYZ || CastHitTarget->Component == GizmoActor->FreeTranslateHandle)
1029         Записывает в CastGizmo->ShouldUseCustomDestinationFunc значение [this]() { return ShouldAlignDestination(); }
1030         Записывает в CastGizmo->CustomDestinationFunc значение [this](const UPlanePositionGizmo::FCustomDestinationParams& Params, FVector& OutputPoint) { return DestinationAlignmentRayCaster(*Params.WorldRay, OutputPoint); }
1037   Если (UAxisAngleGizmo* CastGizmo = Cast<UAxisAngleGizmo>(SubGizmo))
1039     Записывает в CastGizmo->ShouldUseCustomDestinationFunc значение [this]() { return ShouldAlignDestination(); }
1040     Записывает в CastGizmo->CustomDestinationFunc значение [this](const UAxisAngleGizmo::FCustomDestinationParams& Params, FVector& OutputPoint) { return DestinationAlignmentRayCaster(*Params.WorldRay, OutputPoint); }
```

<a id="sym-1443236"></a>

## UCombinedTransformGizmo::SetWorldAlignmentFunctions::__anoncc13f4e50c02

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/CombinedTransformGizmo.cpp, строка 1012 · function

```
UCombinedTransformGizmo::SetWorldAlignmentFunctions::__anoncc13f4e50c02()
```

Лямбда AST · строки 1012–1012

```
1012 Захват лямбды — [this]
1012 Возвращает ShouldAlignDestination()
```

<a id="sym-1443237"></a>

## UCombinedTransformGizmo::SetWorldAlignmentFunctions::__anoncc13f4e50d02

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/CombinedTransformGizmo.cpp, строка 1014 · function

```
UCombinedTransformGizmo::SetWorldAlignmentFunctions::__anoncc13f4e50d02(const UAxisPositionGizmo::FCustomDestinationParams& Params, FVector& OutputPoint)
```

Лямбда AST · строки 1014–1016

```
1014 Захват лямбды — [this]
1015 Возвращает DestinationAlignmentRayCaster(*Params.WorldRay, OutputPoint)
```

<a id="sym-1443238"></a>

## UCombinedTransformGizmo::SetWorldAlignmentFunctions::__anoncc13f4e50e02

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/CombinedTransformGizmo.cpp, строка 1029 · function

```
UCombinedTransformGizmo::SetWorldAlignmentFunctions::__anoncc13f4e50e02()
```

Лямбда AST · строки 1029–1029

```
1029 Захват лямбды — [this]
1029 Возвращает ShouldAlignDestination()
```

<a id="sym-1443239"></a>

## UCombinedTransformGizmo::SetWorldAlignmentFunctions::__anoncc13f4e50f02

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/CombinedTransformGizmo.cpp, строка 1031 · function

```
UCombinedTransformGizmo::SetWorldAlignmentFunctions::__anoncc13f4e50f02(const UPlanePositionGizmo::FCustomDestinationParams& Params, FVector& OutputPoint)
```

Лямбда AST · строки 1031–1033

```
1031 Захват лямбды — [this]
1032 Возвращает DestinationAlignmentRayCaster(*Params.WorldRay, OutputPoint)
```

<a id="sym-1443240"></a>

## UCombinedTransformGizmo::SetWorldAlignmentFunctions::__anoncc13f4e51002

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/CombinedTransformGizmo.cpp, строка 1039 · function

```
UCombinedTransformGizmo::SetWorldAlignmentFunctions::__anoncc13f4e51002()
```

Лямбда AST · строки 1039–1039

```
1039 Захват лямбды — [this]
1039 Возвращает ShouldAlignDestination()
```

<a id="sym-1443241"></a>

## UCombinedTransformGizmo::SetWorldAlignmentFunctions::__anoncc13f4e51102

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/CombinedTransformGizmo.cpp, строка 1041 · function

```
UCombinedTransformGizmo::SetWorldAlignmentFunctions::__anoncc13f4e51102(const UAxisAngleGizmo::FCustomDestinationParams& Params, FVector& OutputPoint)
```

Лямбда AST · строки 1041–1043

```
1041 Захват лямбды — [this]
1042 Возвращает DestinationAlignmentRayCaster(*Params.WorldRay, OutputPoint)
```

<a id="sym-1443242"></a>

## UCombinedTransformGizmo::SetCustomTranslationDeltaFunctions

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/CombinedTransformGizmo.cpp, строка 1048 · function

```
void UCombinedTransformGizmo::SetCustomTranslationDeltaFunctions(TFunction<bool (double AxisDelta,double & SnappedDelta)> XAxis,TFunction<bool (double AxisDelta,double & SnappedDelta)> YAxis,TFunction<bool (double AxisDelta,double & SnappedDelta)> ZAxis)
```

AST · строки 1048–1056

```
1053 Записывает в CustomTranslationDeltaConstraintFunctions[0] значение XAxis
1054 Записывает в CustomTranslationDeltaConstraintFunctions[1] значение YAxis
1055 Записывает в CustomTranslationDeltaConstraintFunctions[2] значение ZAxis
```

<a id="sym-1443243"></a>

## UCombinedTransformGizmo::SetCustomRotationDeltaFunctions

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/CombinedTransformGizmo.cpp, строка 1058 · function

```
void UCombinedTransformGizmo::SetCustomRotationDeltaFunctions(TFunction<bool (double AxisDelta,double & SnappedDelta)> XAxis,TFunction<bool (double AxisDelta,double & SnappedDelta)> YAxis,TFunction<bool (double AxisDelta,double & SnappedDelta)> ZAxis)
```

AST · строки 1058–1066

```
1063 Записывает в CustomRotationDeltaConstraintFunctions[0] значение XAxis
1064 Записывает в CustomRotationDeltaConstraintFunctions[1] значение YAxis
1065 Записывает в CustomRotationDeltaConstraintFunctions[2] значение ZAxis
```

<a id="sym-1443244"></a>

## UCombinedTransformGizmo::SetCustomScaleDeltaFunctions

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/CombinedTransformGizmo.cpp, строка 1068 · function

```
void UCombinedTransformGizmo::SetCustomScaleDeltaFunctions(TFunction<bool (double AxisDelta,double & SnappedDelta)> XAxis,TFunction<bool (double AxisDelta,double & SnappedDelta)> YAxis,TFunction<bool (double AxisDelta,double & SnappedDelta)> ZAxis)
```

AST · строки 1068–1076

```
1073 Записывает в CustomScaleDeltaConstraintFunctions[0] значение XAxis
1074 Записывает в CustomScaleDeltaConstraintFunctions[1] значение YAxis
1075 Записывает в CustomScaleDeltaConstraintFunctions[2] значение ZAxis
```

<a id="sym-1443245"></a>

## UCombinedTransformGizmo::SetDisallowNegativeScaling

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/CombinedTransformGizmo.cpp, строка 1078 · function

```
void UCombinedTransformGizmo::SetDisallowNegativeScaling(bool bDisallow)
```

AST · строки 1078–1101

```
1080 Если (bDisallowNegativeScaling != bDisallow)
1082   Записывает в bDisallowNegativeScaling значение bDisallow
1083   Перебор — for (UInteractiveGizmo* SubGizmo : this->ActiveGizmos)
1085     Если (UAxisPositionGizmo* CastGizmo = Cast<UAxisPositionGizmo>(SubGizmo))
1087       Если (UGizmoAxisScaleParameterSource* ParamSource = Cast<UGizmoAxisScaleParameterSource>(CastGizmo->ParameterSource.GetObject()))
1089         Записывает в ParamSource->bClampToZero значение bDisallow
1092     Если (UPlanePositionGizmo* CastGizmo = Cast<UPlanePositionGizmo>(SubGizmo))
1094       Если (UGizmoPlaneScaleParameterSource* ParamSource = Cast<UGizmoPlaneScaleParameterSource>(CastGizmo->ParameterSource.GetObject()))
1096         Записывает в ParamSource->bClampToZero значение bDisallow
```

<a id="sym-1443246"></a>

## UCombinedTransformGizmo::SetIsNonUniformScaleAllowedFunction

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/CombinedTransformGizmo.cpp, строка 1103 · function

```
void UCombinedTransformGizmo::SetIsNonUniformScaleAllowedFunction(TUniqueFunction<bool ()> && IsNonUniformScaleAllowedIn)
```

AST · строки 1103–1106

```
1105 Записывает в IsNonUniformScaleAllowedFunc значение MoveTemp(IsNonUniformScaleAllowedIn)
```

<a id="sym-1443247"></a>

## UCombinedTransformGizmo::Setup

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/CombinedTransformGizmo.cpp, строка 1109 · function

```
void UCombinedTransformGizmo::Setup()
```

AST · строки 1109–1138

```
1111 Вызывает UInteractiveGizmo::Setup()
1113 Если (!UpdateHoverFunction)
1115   Записывает в UpdateHoverFunction значение [](UPrimitiveComponent* Component, bool bHovering) { if (IGizmoBaseComponentInterface* CastComponent = Cast<IGizmoBaseComponentInterface>(Component)) { CastComponent->UpdateHoverState(bHovering); } }
1124 Если (!UpdateCoordSystemFunction)
1126   Записывает в UpdateCoordSystemFunction значение [](UPrimitiveComponent* Component, EToolContextCoordinateSystem CoordSystem) { if (IGizmoBaseComponentInterface* CastComponent = Cast<IGizmoBaseComponentInterface>(Component)) { CastComponent->UpdateWorldLocalState(CoordSystem == EToolContextCoordinateSystem::World); } }
1135 Записывает в GizmoActor значение GizmoActorBuilder->CreateNewGizmoActor(World)
1137 Записывает в PreviousActiveGizmoMode значение ActiveGizmoMode
```

<a id="sym-1443248"></a>

## UCombinedTransformGizmo::Setup::__anoncc13f4e51202

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/CombinedTransformGizmo.cpp, строка 1116 · function

```
UCombinedTransformGizmo::Setup::__anoncc13f4e51202(UPrimitiveComponent* Component, bool bHovering)
```

Лямбда AST · строки 1116–1121

```
1115 Захват лямбды — []
1117 Если (IGizmoBaseComponentInterface* CastComponent = Cast<IGizmoBaseComponentInterface>(Component))
1119   Вызывает CastComponent->UpdateHoverState(bHovering)
```

<a id="sym-1443249"></a>

## UCombinedTransformGizmo::Setup::__anoncc13f4e51302

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/CombinedTransformGizmo.cpp, строка 1127 · function

```
UCombinedTransformGizmo::Setup::__anoncc13f4e51302(UPrimitiveComponent* Component, EToolContextCoordinateSystem CoordSystem)
```

Лямбда AST · строки 1127–1132

```
1126 Захват лямбды — []
1128 Если (IGizmoBaseComponentInterface* CastComponent = Cast<IGizmoBaseComponentInterface>(Component))
1130   Вызывает CastComponent->UpdateWorldLocalState(CoordSystem == EToolContextCoordinateSystem::World)
```

<a id="sym-1443250"></a>

## UCombinedTransformGizmo::Shutdown

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/CombinedTransformGizmo.cpp, строка 1140 · function

```
void UCombinedTransformGizmo::Shutdown()
```

AST · строки 1140–1149

```
1142 Вызывает ClearActiveTarget()
1144 Если (IsValid(GizmoActor))
1146   Вызывает GizmoActor->Destroy()
1147   Записывает в GizmoActor значение nullptr
```

<a id="sym-1443251"></a>

## UCombinedTransformGizmo::UpdateCameraAxisSource

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/CombinedTransformGizmo.cpp, строка 1153 · function

```
void UCombinedTransformGizmo::UpdateCameraAxisSource()
```

AST · строки 1153–1160

```
1155 Если (CameraAxisSource != nullptr && IsValid(GizmoActor))
1157   Вызывает UE::GizmoUtil::UpdateCameraAxisSource(*CameraAxisSource, GetGizmoManager(), GizmoActor->GetTransform().GetLocation())
```

<a id="sym-1443252"></a>

## UCombinedTransformGizmo::Tick

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/CombinedTransformGizmo.cpp, строка 1163 · function

```
void UCombinedTransformGizmo::Tick(float DeltaTime)
```

AST · строки 1163–1205

```
1165 Если (bUseContextCoordinateSystem)
1167   Записывает в CurrentCoordinateSystem значение GetGizmoManager()->GetContextQueriesAPI()->GetCurrentCoordinateSystem()
1169 Если (!ensureMsgf(CurrentCoordinateSystem == EToolContextCoordinateSystem::World || CurrentCoordinateSystem == EToolContextCoordinateSystem::Local, TEXT("UCombinedTransformGizmo only supports World and Local coordinate systems, falling back to Local")))
1172   Записывает в CurrentCoordinateSystem значение EToolContextCoordinateSystem::Local
1175 Объявляет — FToolContextSnappingConfiguration SnappingConfig = GetGizmoManager()->GetContextQueriesAPI()->GetCurrentSnappingSettings();
1176 Вызывает RelativeTranslationSnapping.UpdateContextValue(SnappingConfig.bEnableAbsoluteWorldSnapping == false)
1178 Объявляет — bool bUseLocalAxes = (CurrentCoordinateSystem == EToolContextCoordinateSystem::Local);
1179 Если (AxisXSource != nullptr && AxisYSource != nullptr && AxisZSource != nullptr)
1181   Записывает в AxisXSource->bLocalAxes значение bUseLocalAxes
1182   Записывает в AxisYSource->bLocalAxes значение bUseLocalAxes
1183   Записывает в AxisZSource->bLocalAxes значение bUseLocalAxes
1185 Если (UpdateCoordSystemFunction)
1187   Перебор — for (UPrimitiveComponent* Component : ActiveComponents)
1189     Вызывает UpdateCoordSystemFunction(Component, CurrentCoordinateSystem)
1193 Если (bUseContextGizmoMode)
1195   Записывает в ActiveGizmoMode значение GetGizmoManager()->GetContextQueriesAPI()->GetCurrentTransformGizmoMode()
1199 Если (PreviousActiveGizmoMode != ActiveGizmoMode)
1201   Вызывает ApplyGizmoActiveMode()
1204 Вызывает UpdateCameraAxisSource()
```

<a id="sym-1443253"></a>

## UCombinedTransformGizmo::ApplyGizmoActiveMode

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/CombinedTransformGizmo.cpp, строка 1207 · function

```
void UCombinedTransformGizmo::ApplyGizmoActiveMode()
```

AST с фрагментами · строки 1207–1328

```
1209 Объявляет — using namespace CombinedTransformGizmoLocals;
1211 Операция — ON_SCOPE_EXIT{ PreviousActiveGizmoMode = ActiveGizmoMode; }
1213 Объявляет — auto SetSubGizmoTypeVisibility = [this](TArray<FSubGizmoInfo>& GizmoInfos, bool bVisible) { for (FSubGizmoInfo& GizmoInfo : GizmoInfos) { if (GizmoInfo.Component.IsValid()) { GizmoInfo.Component->SetVisibility(bVisible); } } };
1223 Объявляет — bool bShouldShowTranslation = (ActiveGizmoMode == EToolContextTransformGizmoMode::Combined || ActiveGizmoMode == EToolContextTransformGizmoMode::Translation);
1225 Объявляет — bool bShouldShowRotation = (ActiveGizmoMode == EToolContextTransformGizmoMode::Combined || ActiveGizmoMode == EToolContextTransformGizmoMode::Rotation);
1227 Объявляет — bool bShouldShowUniformScale = (ActiveGizmoMode == EToolContextTransformGizmoMode::Combined || ActiveGizmoMode == EToolContextTransformGizmoMode::Scale);
1229 Объявляет — bool bShouldShowNonUniformScale = (ActiveGizmoMode == EToolContextTransformGizmoMode::Combined || ActiveGizmoMode == EToolContextTransformGizmoMode::Scale) && IsNonUniformScaleAllowedFunc();
1233 Вызывает SetSubGizmoTypeVisibility(TranslationSubGizmos, bShouldShowTranslation)
1234 Вызывает SetSubGizmoTypeVisibility(RotationSubGizmos, bShouldShowRotation)
1235 Вызывает SetSubGizmoTypeVisibility(UniformScaleSubGizmos, bShouldShowUniformScale)
1238 Если (!ensure(IsValid(GizmoActor)))
1240   Завершает вызов без значения
1243 Если (ActiveGizmoMode == EToolContextTransformGizmoMode::Combined || ActiveGizmoMode == EToolContextTransformGizmoMode::Scale)
1246   Объявляет — auto SwapAxisScaleComponent = [this](UPrimitiveComponent* HandleInCombined, UPrimitiveComponent* HandleInSeparate) { UPrimitiveComponent* HandleToUse = ActiveGizmoMode == EToolContextTransformGizmoMode::Combined ? HandleInCombined : HandleInSeparate; UPrimitiveComponent* HandleToReplace = ActiveGizmoMode == EToolContextTransformGizmoMode::Combined ? HandleInSeparate : HandleInCombined; // Don't swap if we don't have an alternative to use if (!HandleToUse || !HandleToReplace) return; FSubGizmoInfo* GizmoInfo = NonUniformScaleSubGizmos.FindByPredicate([HandleToUse, HandleToReplace](const FSubGizmoInfo& Info) { return Info.Component == HandleToUse || Info.Component == HandleToReplace; }); // Don't swap if we don't have this gizmo or if it's already using the correct one if (!GizmoInfo || GizmoInfo->Component == HandleToUse) return; UAxisPositionGizmo* SubGizmo = Cast<UAxisPositionGizmo>(GizmoInfo->Gizmo); if (!ensure(SubGizmo)) return; UGizmoComponentHitTarget* HitTarget = Cast<UGizmoComponentHitTarget>(SubGizmo->HitTarget.GetObject()); if (!ensure(HitTarget)) return; HandleToReplace->SetVisibility(false); HitTarget->Component = HandleToUse; GizmoInfo->Component = HandleToUse; };
1271   Вызывает SwapAxisScaleComponent(GizmoActor->AxisScaleX, GizmoActor->FullAxisScaleX)
1272   Вызывает SwapAxisScaleComponent(GizmoActor->AxisScaleY, GizmoActor->FullAxisScaleY)
1273   Вызывает SwapAxisScaleComponent(GizmoActor->AxisScaleZ, GizmoActor->FullAxisScaleZ)
1276   Объявляет — auto AdjustPlaneScaleComponent = [this](UViewAdjustedStaticMeshGizmoComponent* Component, EAxis::Type ElementAxis) { if (!Component) return; Component->SetRelativeTransform(UE::GizmoUtil::GetRotatedBasisTransform( // Transform for the X axis, relative to gizmo root FTransform(FQuat::Identity, ActiveGizmoMode == EToolContextTransformGizmoMode::Combined ? CornerScalePositionCombined : CornerScalePositionSeparate, FVector(CornerScaleHandleScale)), ElementAxis)); // Just replace the adjuster // TODO: Maybe keep track of whether this needs doing instead of doing it each time we switch to scale mode TSharedPtr<UE::GizmoRenderingUtil::FSubGizmoTransformAdjuster> Adjuster = UE::GizmoRenderingUtil::FSubGizmoTransformAdjuster::AddTransformAdjuster( Component, GizmoActor->GetRootComponent(), ActiveGizmoMode == EToolContextTransformGizmoMode::Combined); };
1290   Вызывает AdjustPlaneScaleComponent(Cast<UViewAdjustedStaticMeshGizmoComponent>(GizmoActor->PlaneScaleXY), EAxis::Z)
1291   Вызывает AdjustPlaneScaleComponent(Cast<UViewAdjustedStaticMeshGizmoComponent>(GizmoActor->PlaneScaleXZ), EAxis::Y)
1292   Вызывает AdjustPlaneScaleComponent(Cast<UViewAdjustedStaticMeshGizmoComponent>(GizmoActor->PlaneScaleYZ), EAxis::X)
1295 Вызывает SetSubGizmoTypeVisibility(NonUniformScaleSubGizmos, bShouldShowUniformScale)
1297 Объявляет — auto SetVisibilityIfExists = [](UPrimitiveComponent* Component, bool bVisible) { if (Component) { Component->SetVisibility(bVisible); } };
1304 Если (GizmoActor->FreeRotateHandle)
1306   Вызывает GizmoActor->FreeRotateHandle->SetVisibility(ActiveGizmoMode == EToolContextTransformGizmoMode::Rotation)
1308 Если (GizmoActor->FreeTranslateHandle)
1310   Вызывает GizmoActor->FreeTranslateHandle->SetVisibility(ActiveGizmoMode == EToolContextTransformGizmoMode::Translation || (ActiveGizmoMode == EToolContextTransformGizmoMode::Combined && UniformScaleSubGizmos.Num() == 0))
1314 Если (GizmoDrawMode == DrawModeValue_Meshes)
1318   Цикл — for (int32 i = GizmoActor->AdjustersThatMirrorOnlyInCombinedMode.Num() - 1; i >= 0; --i)
1320     Объявляет — TSharedPtr<UE::GizmoRenderingUtil::FSubGizmoTransformAdjuster> Adjuster = GizmoActor->AdjustersThatMirrorOnlyInCombinedMode[i].Pin();
1322     Если (ensure(Adjuster))
1324       Вызывает Adjuster->SetMirrorBasedOnOctant(ActiveGizmoMode == EToolContextTransformGizmoMode::Combined)
```

<a id="sym-1443254"></a>

## UCombinedTransformGizmo::ApplyGizmoActiveMode::__anoncc13f4e51402

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/CombinedTransformGizmo.cpp, строка 1214 · function

```
UCombinedTransformGizmo::ApplyGizmoActiveMode::__anoncc13f4e51402(TArray<FSubGizmoInfo>& GizmoInfos, bool bVisible)
```

Лямбда AST · строки 1214–1222

```
1213 Захват лямбды — [this]
1215 Перебор — for (FSubGizmoInfo& GizmoInfo : GizmoInfos)
1217   Если (GizmoInfo.Component.IsValid())
1219     Вызывает GizmoInfo.Component->SetVisibility(bVisible)
```

<a id="sym-1443255"></a>

## UCombinedTransformGizmo::ApplyGizmoActiveMode::__anoncc13f4e51502

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/CombinedTransformGizmo.cpp, строка 1247 · function

```
UCombinedTransformGizmo::ApplyGizmoActiveMode::__anoncc13f4e51502(UPrimitiveComponent* HandleInCombined, UPrimitiveComponent* HandleInSeparate)
```

Лямбда AST · строки 1247–1269

```
1246 Захват лямбды — [this]
1248 Объявляет — UPrimitiveComponent* HandleToUse = ActiveGizmoMode == EToolContextTransformGizmoMode::Combined ? HandleInCombined : HandleInSeparate;
1249 Объявляет — UPrimitiveComponent* HandleToReplace = ActiveGizmoMode == EToolContextTransformGizmoMode::Combined ? HandleInSeparate : HandleInCombined;
1252 Если (!HandleToUse || !HandleToReplace)
1252   Завершает вызов без значения
1254 Объявляет — FSubGizmoInfo* GizmoInfo = NonUniformScaleSubGizmos.FindByPredicate([HandleToUse, HandleToReplace](const FSubGizmoInfo& Info) { return Info.Component == HandleToUse || Info.Component == HandleToReplace; });
1259 Если (!GizmoInfo || GizmoInfo->Component == HandleToUse)
1259   Завершает вызов без значения
1261 Объявляет — UAxisPositionGizmo* SubGizmo = Cast<UAxisPositionGizmo>(GizmoInfo->Gizmo);
1262 Если (!ensure(SubGizmo))
1262   Завершает вызов без значения
1263 Объявляет — UGizmoComponentHitTarget* HitTarget = Cast<UGizmoComponentHitTarget>(SubGizmo->HitTarget.GetObject());
1264 Если (!ensure(HitTarget))
1264   Завершает вызов без значения
1266 Вызывает HandleToReplace->SetVisibility(false)
1267 Записывает в HitTarget->Component значение HandleToUse
1268 Записывает в GizmoInfo->Component значение HandleToUse
```

<a id="sym-1443256"></a>

## UCombinedTransformGizmo::ApplyGizmoActiveMode::__anoncc13f4e51502::__anoncc13f4e51602

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/CombinedTransformGizmo.cpp, строка 1255 · function

```
UCombinedTransformGizmo::ApplyGizmoActiveMode::__anoncc13f4e51502::__anoncc13f4e51602(const FSubGizmoInfo& Info)
```

Лямбда AST · строки 1255–1257

```
1254 Захват лямбды — [HandleToUse, HandleToReplace]
1256 Возвращает Info.Component == HandleToUse || Info.Component == HandleToReplace
```

<a id="sym-1443257"></a>

## UCombinedTransformGizmo::ApplyGizmoActiveMode::__anoncc13f4e51702

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/CombinedTransformGizmo.cpp, строка 1277 · function

```
UCombinedTransformGizmo::ApplyGizmoActiveMode::__anoncc13f4e51702(UViewAdjustedStaticMeshGizmoComponent* Component, EAxis::Type ElementAxis)
```

Лямбда AST · строки 1277–1289

```
1276 Захват лямбды — [this]
1278 Если (!Component)
1278   Завершает вызов без значения
1279 Вызывает Component->SetRelativeTransform(UE::GizmoUtil::GetRotatedBasisTransform( // Transform for the X axis, relative to gizmo root FTransform(FQuat::Identity, ActiveGizmoMode == EToolContextTransformGizmoMode::Combined ? CornerScalePositionCombined : CornerScalePositionSeparate, FVector(CornerScaleHandleScale)), ElementAxis))
1286 Объявляет — TSharedPtr<UE::GizmoRenderingUtil::FSubGizmoTransformAdjuster> Adjuster = UE::GizmoRenderingUtil::FSubGizmoTransformAdjuster::AddTransformAdjuster( Component, GizmoActor->GetRootComponent(), ActiveGizmoMode == EToolContextTransformGizmoMode::Combined);
```

<a id="sym-1443258"></a>

## UCombinedTransformGizmo::ApplyGizmoActiveMode::__anoncc13f4e51802

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/CombinedTransformGizmo.cpp, строка 1298 · function

```
UCombinedTransformGizmo::ApplyGizmoActiveMode::__anoncc13f4e51802(UPrimitiveComponent* Component, bool bVisible)
```

Лямбда AST · строки 1298–1303

```
1297 Захват лямбды — []
1299 Если (Component)
1301   Вызывает Component->SetVisibility(bVisible)
```

<a id="sym-1443259"></a>

## UCombinedTransformGizmo::SetActiveTarget

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/CombinedTransformGizmo.cpp, строка 1332 · function

```
void UCombinedTransformGizmo::SetActiveTarget(UTransformProxy * Target,IToolContextTransactionProvider * TransactionProvider)
```

AST · строки 1332–1451

```
1334 Если (ActiveTarget != nullptr)
1336   Вызывает ClearActiveTarget()
1339 Если (!ensure(IsValid(GizmoActor)))
1341   Завершает вызов без значения
1344 Записывает в ActiveTarget значение Target
1345 Записывает в TransactionProviderAtLastSetActiveTarget значение TransactionProvider
1348 Объявляет — USceneComponent* GizmoComponent = GizmoActor->GetRootComponent();
1350 Объявляет — FTransform TargetTransform = Target->GetTransform();
1351 Объявляет — FTransform GizmoTransform = TargetTransform;
1352 Вызывает GizmoTransform.SetScale3D(FVector(1, 1, 1))
1353 Вызывает GizmoComponent->SetWorldTransform(GizmoTransform)
1355 Объявляет — UE::GizmoUtil::FTransformSubGizmoCommonParams Params;
1356 Записывает в Params.TransformProxy значение ActiveTarget
1357 Записывает в Params.TransactionProvider значение TransactionProvider
1358 Записывает в Params.bManipulatesRootComponent значение true
1360 Записывает в SubGizmoSharedState значение MakeUnique<UE::GizmoUtil::FTransformSubGizmoSharedState>()
1362 Объявляет — EAxis::Type Axes[3] = { EAxis::X, EAxis::Y, EAxis::Z };
1363 Объявляет — UPrimitiveComponent* TranslateAxisComponents[3]{ GizmoActor->TranslateX, GizmoActor->TranslateY, GizmoActor->TranslateZ };
1364 Цикл — for (int AxisIndex = 0; AxisIndex < 3; ++AxisIndex)
1366   Если (TranslateAxisComponents[AxisIndex])
1368     Записывает в Params.Component значение TranslateAxisComponents[AxisIndex]
1369     Записывает в Params.Axis значение Axes[AxisIndex]
1370     Вызывает AddAxisTranslationGizmo(Params, *SubGizmoSharedState)
1373 Объявляет — UPrimitiveComponent* TranslatePlaneComponents[3]{ GizmoActor->TranslateYZ, GizmoActor->TranslateXZ, GizmoActor->TranslateXY };
1374 Цикл — for (int AxisIndex = 0; AxisIndex < 3; ++AxisIndex)
1376   Если (TranslatePlaneComponents[AxisIndex])
1378     Записывает в Params.Component значение TranslatePlaneComponents[AxisIndex]
1379     Записывает в Params.Axis значение Axes[AxisIndex]
1380     Вызывает AddPlaneTranslationGizmo(Params, *SubGizmoSharedState)
1383 Если (GizmoActor->FreeTranslateHandle != nullptr)
1385   Записывает в Params.Component значение GizmoActor->FreeTranslateHandle
1386   Записывает в Params.Axis значение EAxis::None
1387   Вызывает AddFreeTranslationGizmo(Params, *SubGizmoSharedState)
1389 Объявляет — UPrimitiveComponent* RotationAxisComponents[3]{ GizmoActor->RotateX, GizmoActor->RotateY, GizmoActor->RotateZ };
1390 Цикл — for (int AxisIndex = 0; AxisIndex < 3; ++AxisIndex)
1392   Если (RotationAxisComponents[AxisIndex])
1394     Записывает в Params.Component значение RotationAxisComponents[AxisIndex]
1395     Записывает в Params.Axis значение Axes[AxisIndex]
1396     Вызывает AddAxisRotationGizmo(Params, *SubGizmoSharedState)
1399 Если (GizmoActor->RotationSphere != nullptr)
1401   Вызывает ActiveComponents.Add(GizmoActor->RotationSphere)
1402   Вызывает RotationSubGizmos.Add(FSubGizmoInfo{ GizmoActor->RotationSphere, nullptr })
1404 Если (GizmoActor->FreeRotateHandle != nullptr)
1406   Записывает в Params.Component значение GizmoActor->FreeRotateHandle
1407   Записывает в Params.Axis значение EAxis::None
1408   Вызывает AddFreeRotationGizmo(Params, *SubGizmoSharedState)
1410 Если (GizmoActor->UniformScale != nullptr)
1412   Записывает в Params.Component значение GizmoActor->UniformScale
1413   Записывает в Params.Axis значение EAxis::None
1414   Вызывает AddUniformScaleGizmo(Params, *SubGizmoSharedState)
1416 Объявляет — UPrimitiveComponent* ScaleAxisComponents[3]{ GizmoActor->AxisScaleX, GizmoActor->AxisScaleY, GizmoActor->AxisScaleZ };
1417 Цикл — for (int AxisIndex = 0; AxisIndex < 3; ++AxisIndex)
1419   Если (ScaleAxisComponents[AxisIndex])
1421     Записывает в Params.Component значение ScaleAxisComponents[AxisIndex]
1422     Записывает в Params.Axis значение Axes[AxisIndex]
1423     Вызывает AddAxisScaleGizmo(Params, *SubGizmoSharedState)
1426 Объявляет — UPrimitiveComponent* ScalePlaneComponents[3]{ GizmoActor->PlaneScaleYZ, GizmoActor->PlaneScaleXZ, GizmoActor->PlaneScaleXY };
1427 Цикл — for (int AxisIndex = 0; AxisIndex < 3; ++AxisIndex)
1429   Если (ScalePlaneComponents[AxisIndex])
1431     Записывает в Params.Component значение ScalePlaneComponents[AxisIndex]
1432     Записывает в Params.Axis значение Axes[AxisIndex]
1433     Вызывает AddPlaneScaleGizmo(Params, *SubGizmoSharedState)
1439 Записывает в StateTarget значение SubGizmoSharedState->StateTarget
1440 Записывает в AxisXSource значение SubGizmoSharedState->CardinalAxisSources[0]
1441 Записывает в AxisYSource значение SubGizmoSharedState->CardinalAxisSources[1]
1442 Записывает в AxisZSource значение SubGizmoSharedState->CardinalAxisSources[2]
1443 Записывает в CameraAxisSource значение SubGizmoSharedState->CameraAxisSource
1444 Записывает в UnitAxisXSource значение SubGizmoSharedState->UnitCardinalAxisSources[0]
1445 Записывает в UnitAxisYSource значение SubGizmoSharedState->UnitCardinalAxisSources[1]
1446 Записывает в UnitAxisZSource значение SubGizmoSharedState->UnitCardinalAxisSources[2]
1448 Вызывает ApplyGizmoActiveMode()
1450 Вызывает OnSetActiveTarget.Broadcast(this, ActiveTarget)
```

<a id="sym-1443260"></a>

## UCombinedTransformGizmo::GetGizmoTransform

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/CombinedTransformGizmo.cpp, строка 1453 · function

```
FTransform UCombinedTransformGizmo::GetGizmoTransform() const
```

AST · строки 1453–1461

```
1455 Если (!ensure(IsValid(GizmoActor)))
1457   Возвращает FTransform::Identity
1459 Объявляет — USceneComponent* GizmoComponent = GizmoActor->GetRootComponent();
1460 Возвращает GizmoComponent->GetComponentTransform()
```

<a id="sym-1443261"></a>

## UCombinedTransformGizmo::ReinitializeGizmoTransform

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/CombinedTransformGizmo.cpp, строка 1463 · function

```
void UCombinedTransformGizmo::ReinitializeGizmoTransform(const FTransform & NewTransform,bool bKeepGizmoUnscaled)
```

AST · строки 1463–1489

```
1465 Если (!ensure(IsValid(GizmoActor)))
1467   Завершает вызов без значения
1473 Объявляет — USceneComponent* GizmoComponent = GizmoActor->GetRootComponent();
1474 Объявляет — auto temp = GizmoComponent->TransformUpdated;
1475 Вызывает GizmoComponent->TransformUpdated.Clear()
1476 Объявляет — FTransform GizmoTransform = NewTransform;
1477 Если (bKeepGizmoUnscaled)
1479   Вызывает GizmoTransform.SetScale3D(FVector(1, 1, 1))
1481 Вызывает GizmoComponent->SetWorldTransform(GizmoTransform)
1482 Записывает в GizmoComponent->TransformUpdated значение temp
1485 Объявляет — bool bSavedSetPivotMode = ActiveTarget->bSetPivotMode;
1486 Записывает в ActiveTarget->bSetPivotMode значение true
1487 Вызывает ActiveTarget->SetTransform(NewTransform)
1488 Записывает в ActiveTarget->bSetPivotMode значение bSavedSetPivotMode
```

<a id="sym-1443262"></a>

## UCombinedTransformGizmo::SetNewGizmoTransform

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/CombinedTransformGizmo.cpp, строка 1491 · function

```
void UCombinedTransformGizmo::SetNewGizmoTransform(const FTransform & NewTransform,bool bKeepGizmoUnscaled)
```

AST · строки 1491–1501

```
1493 Если (!ensure(ActiveTarget))
1495   Завершает вызов без значения
1498 Вызывает BeginTransformEditSequence()
1499 Вызывает UpdateTransformDuringEditSequence(NewTransform, bKeepGizmoUnscaled)
1500 Вызывает EndTransformEditSequence()
```

<a id="sym-1443263"></a>

## UCombinedTransformGizmo::BeginTransformEditSequence

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/CombinedTransformGizmo.cpp, строка 1503 · function

```
void UCombinedTransformGizmo::BeginTransformEditSequence()
```

AST · строки 1503–1509

```
1505 Если (ensure(StateTarget))
1507   Вызывает StateTarget->BeginUpdate()
```

<a id="sym-1443264"></a>

## UCombinedTransformGizmo::EndTransformEditSequence

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/CombinedTransformGizmo.cpp, строка 1511 · function

```
void UCombinedTransformGizmo::EndTransformEditSequence()
```

AST · строки 1511–1517

```
1513 Если (ensure(StateTarget))
1515   Вызывает StateTarget->EndUpdate()
```

<a id="sym-1443265"></a>

## UCombinedTransformGizmo::UpdateTransformDuringEditSequence

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/CombinedTransformGizmo.cpp, строка 1519 · function

```
void UCombinedTransformGizmo::UpdateTransformDuringEditSequence(const FTransform & NewTransform,bool bKeepGizmoUnscaled)
```

AST · строки 1519–1534

```
1521 Если (!ensure(ActiveTarget && IsValid(GizmoActor)))
1523   Завершает вызов без значения
1526 Объявляет — USceneComponent* GizmoComponent = GizmoActor->GetRootComponent();
1527 Объявляет — FTransform GizmoTransform = NewTransform;
1528 Если (bKeepGizmoUnscaled)
1530   Вызывает GizmoTransform.SetScale3D(FVector(1, 1, 1))
1532 Вызывает GizmoComponent->SetWorldTransform(GizmoTransform)
1533 Вызывает ActiveTarget->SetTransform(NewTransform)
```

<a id="sym-1443266"></a>

## UCombinedTransformGizmo::SetNewChildScale

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/CombinedTransformGizmo.cpp, строка 1536 · function

```
void UCombinedTransformGizmo::SetNewChildScale(const FVector & NewChildScale)
```

AST · строки 1536–1545

```
1538 Объявляет — FTransform NewTransform = ActiveTarget->GetTransform();
1539 Вызывает NewTransform.SetScale3D(NewChildScale)
1541 Объявляет — bool bSavedSetPivotMode = ActiveTarget->bSetPivotMode;
1542 Записывает в ActiveTarget->bSetPivotMode значение true
1543 Вызывает ActiveTarget->SetTransform(NewTransform)
1544 Записывает в ActiveTarget->bSetPivotMode значение bSavedSetPivotMode
```

<a id="sym-1443267"></a>

## UCombinedTransformGizmo::SetVisibility

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/CombinedTransformGizmo.cpp, строка 1548 · function

```
void UCombinedTransformGizmo::SetVisibility(bool bVisible)
```

AST · строки 1548–1566

```
1550 Если (!ensure(IsValid(GizmoActor)))
1552   Завершает вызов без значения
1555 Объявляет — bool bPreviousVisibility = !GizmoActor->IsHidden();
1557 Вызывает GizmoActor->SetActorHiddenInGame(bVisible == false)
1558 Ветка препроцессора — #if WITH_EDITOR
1559   Вызывает GizmoActor->SetIsTemporarilyHiddenInEditor(bVisible == false)
1562 Если (bPreviousVisibility != bVisible)
1564   Вызывает OnVisibilityChanged.Broadcast(this, bVisible)
```

<a id="sym-1443268"></a>

## UCombinedTransformGizmo::SetDisplaySpaceTransform

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/CombinedTransformGizmo.cpp, строка 1568 · function

```
void UCombinedTransformGizmo::SetDisplaySpaceTransform(TOptional<FTransform> TransformIn)
```

AST · строки 1568–1576

```
1570 Если (DisplaySpaceTransform.IsSet() != TransformIn.IsSet() || (TransformIn.IsSet() && !TransformIn.GetValue().Equals(DisplaySpaceTransform.GetValue())))
1573   Записывает в DisplaySpaceTransform значение TransformIn
1574   Вызывает OnDisplaySpaceTransformChanged.Broadcast(this, TransformIn)
```

<a id="sym-1443269"></a>

## UCombinedTransformGizmo::GetGizmoElements

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/CombinedTransformGizmo.cpp, строка 1578 · function

```
ETransformGizmoSubElements UCombinedTransformGizmo::GetGizmoElements()
```

AST · строки 1578–1583

```
1580 Объявляет — using namespace CombinedTransformGizmoLocals;
1582 Возвращает GetSubElementFlagsFromActor(GizmoActor.Get())
```

<a id="sym-1443270"></a>

## UCombinedTransformGizmo::AddAxisTranslationGizmo

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/CombinedTransformGizmo.cpp, строка 1585 · function

```
UInteractiveGizmo * UCombinedTransformGizmo::AddAxisTranslationGizmo(FTransformSubGizmoCommonParams & Params,FTransformSubGizmoSharedState & SharedState)
```

AST · строки 1585–1612

```
1588 Объявляет — UAxisPositionGizmo* Gizmo = Cast<UAxisPositionGizmo>(GetGizmoManager()->CreateGizmo(AxisPositionBuilderIdentifier));
1589 Если (!ensure(Gizmo))
1591   Возвращает nullptr
1594 Вызывает ensure(Gizmo->InitializeAsTranslateGizmo(Params, &SharedState))
1596 Если (UGizmoAxisTranslationParameterSource* ParamSource = Cast<UGizmoAxisTranslationParameterSource>(Gizmo->ParameterSource.GetObject()))
1598   Объявляет — int AxisIndex = Params.GetClampedAxisIndex();
1599   Записывает в ParamSource->PositionConstraintFunction значение [this](const FVector& Pos, FVector& Snapped) { return PositionSnapFunction(Pos, Snapped); }
1600   Записывает в ParamSource->AxisDeltaConstraintFunction значение [this, AxisIndex](double AxisDelta, double& SnappedAxisDelta) { return PositionAxisDeltaSnapFunction(AxisDelta, SnappedAxisDelta, AxisIndex); }
1602 Иначе
1604   Вызывает ensure(false)
1607 Вызывает TranslationSubGizmos.Add(FSubGizmoInfo{ Params.Component, Gizmo })
1608 Вызывает ActiveComponents.Add(Params.Component)
1609 Вызывает ActiveGizmos.Add(Gizmo)
1611 Возвращает Gizmo
```

<a id="sym-1443271"></a>

## UCombinedTransformGizmo::AddAxisTranslationGizmo::__anoncc13f4e51902

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/CombinedTransformGizmo.cpp, строка 1599 · function

```
UCombinedTransformGizmo::AddAxisTranslationGizmo::__anoncc13f4e51902(const FVector& Pos, FVector& Snapped)
```

Лямбда AST · строки 1599–1599

```
1599 Захват лямбды — [this]
1599 Возвращает PositionSnapFunction(Pos, Snapped)
```

<a id="sym-1443272"></a>

## UCombinedTransformGizmo::AddAxisTranslationGizmo::__anoncc13f4e51a02

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/CombinedTransformGizmo.cpp, строка 1600 · function

```
UCombinedTransformGizmo::AddAxisTranslationGizmo::__anoncc13f4e51a02(double AxisDelta, double& SnappedAxisDelta)
```

Лямбда AST · строки 1600–1600

```
1600 Захват лямбды — [this, AxisIndex]
1600 Возвращает PositionAxisDeltaSnapFunction(AxisDelta, SnappedAxisDelta, AxisIndex)
```

<a id="sym-1443273"></a>

## UCombinedTransformGizmo::AddPlaneTranslationGizmo

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/CombinedTransformGizmo.cpp, строка 1614 · function

```
UInteractiveGizmo * UCombinedTransformGizmo::AddPlaneTranslationGizmo(FTransformSubGizmoCommonParams & Params,FTransformSubGizmoSharedState & SharedState)
```

AST · строки 1614–1643

```
1617 Объявляет — UPlanePositionGizmo* Gizmo = Cast<UPlanePositionGizmo>(GetGizmoManager()->CreateGizmo(PlanePositionBuilderIdentifier));
1618 Если (!ensure(Gizmo))
1620   Возвращает nullptr
1622 Вызывает ensure(Gizmo->InitializeAsTranslateGizmo(Params, &SharedState))
1624 Если (UGizmoPlaneTranslationParameterSource* ParamSource = Cast<UGizmoPlaneTranslationParameterSource>(Gizmo->ParameterSource.GetObject()))
1626   Объявляет — int AxisIndex = Params.GetClampedAxisIndex();
1627   Объявляет — int XAxes[3] = {1, 2, 0};
1628   Объявляет — int YAxes[3] = {2, 0, 1};
1629   Записывает в ParamSource->PositionConstraintFunction значение [this](const FVector& Pos, FVector& Snapped) { return PositionSnapFunction(Pos, Snapped); }
1630   Записывает в ParamSource->AxisXDeltaConstraintFunction значение [this, XAxisIndex = XAxes[AxisIndex]](double AxisDelta, double& SnappedAxisDelta) { return PositionAxisDeltaSnapFunction(AxisDelta, SnappedAxisDelta, XAxisIndex); }
1631   Записывает в ParamSource->AxisYDeltaConstraintFunction значение [this, YAxisIndex = YAxes[AxisIndex]](double AxisDelta, double& SnappedAxisDelta) { return PositionAxisDeltaSnapFunction(AxisDelta, SnappedAxisDelta, YAxisIndex); }
1633 Иначе
1635   Вызывает ensure(false)
1638 Вызывает TranslationSubGizmos.Add(FSubGizmoInfo{ Params.Component, Gizmo })
1639 Вызывает ActiveComponents.Add(Params.Component)
1640 Вызывает ActiveGizmos.Add(Gizmo)
1642 Возвращает Gizmo
```

<a id="sym-1443274"></a>

## UCombinedTransformGizmo::AddPlaneTranslationGizmo::__anoncc13f4e51b02

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/CombinedTransformGizmo.cpp, строка 1629 · function

```
UCombinedTransformGizmo::AddPlaneTranslationGizmo::__anoncc13f4e51b02(const FVector& Pos, FVector& Snapped)
```

Лямбда AST · строки 1629–1629

```
1629 Захват лямбды — [this]
1629 Возвращает PositionSnapFunction(Pos, Snapped)
```

<a id="sym-1443275"></a>

## UCombinedTransformGizmo::AddPlaneTranslationGizmo::__anoncc13f4e51c02

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/CombinedTransformGizmo.cpp, строка 1630 · function

```
UCombinedTransformGizmo::AddPlaneTranslationGizmo::__anoncc13f4e51c02(double AxisDelta, double& SnappedAxisDelta)
```

Лямбда AST · строки 1630–1630

```
1630 Захват лямбды — [this, XAxisIndex = XAxes[AxisIndex]]
1630 Возвращает PositionAxisDeltaSnapFunction(AxisDelta, SnappedAxisDelta, XAxisIndex)
```

<a id="sym-1443276"></a>

## UCombinedTransformGizmo::AddPlaneTranslationGizmo::__anoncc13f4e51d02

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/CombinedTransformGizmo.cpp, строка 1631 · function

```
UCombinedTransformGizmo::AddPlaneTranslationGizmo::__anoncc13f4e51d02(double AxisDelta, double& SnappedAxisDelta)
```

Лямбда AST · строки 1631–1631

```
1631 Захват лямбды — [this, YAxisIndex = YAxes[AxisIndex]]
1631 Возвращает PositionAxisDeltaSnapFunction(AxisDelta, SnappedAxisDelta, YAxisIndex)
```

<a id="sym-1443277"></a>

## UCombinedTransformGizmo::AddAxisRotationGizmo

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/CombinedTransformGizmo.cpp, строка 1645 · function

```
UInteractiveGizmo * UCombinedTransformGizmo::AddAxisRotationGizmo(FTransformSubGizmoCommonParams & Params,FTransformSubGizmoSharedState & SharedState)
```

AST · строки 1645–1670

```
1648 Объявляет — UAxisAngleGizmo* Gizmo = Cast<UAxisAngleGizmo>(GetGizmoManager()->CreateGizmo(AxisAngleBuilderIdentifier));
1649 Если (!ensure(Gizmo))
1651   Возвращает nullptr
1653 Вызывает ensure(Gizmo->InitializeAsRotateGizmo(Params, &SharedState))
1655 Если (UGizmoAxisRotationParameterSource* AngleSource = Cast<UGizmoAxisRotationParameterSource>(Gizmo->AngleSource.GetObject()))
1657   Объявляет — int AxisIndex = Params.GetClampedAxisIndex();
1658   Записывает в AngleSource->AngleDeltaConstraintFunction значение [this, AxisIndex](double AngleDelta, double& SnappedDelta) { return RotationAxisAngleSnapFunction(AngleDelta, SnappedDelta, AxisIndex); }
1660 Иначе
1662   Вызывает ensure(false)
1665 Вызывает RotationSubGizmos.Add(FSubGizmoInfo{ Params.Component, Gizmo })
1666 Вызывает ActiveComponents.Add(Params.Component)
1667 Вызывает ActiveGizmos.Add(Gizmo)
1669 Возвращает Gizmo
```

<a id="sym-1443278"></a>

## UCombinedTransformGizmo::AddAxisRotationGizmo::__anoncc13f4e51e02

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/CombinedTransformGizmo.cpp, строка 1658 · function

```
UCombinedTransformGizmo::AddAxisRotationGizmo::__anoncc13f4e51e02(double AngleDelta, double& SnappedDelta)
```

Лямбда AST · строки 1658–1658

```
1658 Захват лямбды — [this, AxisIndex]
1658 Возвращает RotationAxisAngleSnapFunction(AngleDelta, SnappedDelta, AxisIndex)
```

<a id="sym-1443279"></a>

## UCombinedTransformGizmo::AddAxisScaleGizmo

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/CombinedTransformGizmo.cpp, строка 1672 · function

```
UInteractiveGizmo * UCombinedTransformGizmo::AddAxisScaleGizmo(FTransformSubGizmoCommonParams & Params,FTransformSubGizmoSharedState & SharedState)
```

AST · строки 1672–1697

```
1675 Объявляет — UAxisPositionGizmo* Gizmo = Cast<UAxisPositionGizmo>(GetGizmoManager()->CreateGizmo(AxisPositionBuilderIdentifier));
1676 Если (!ensure(Gizmo))
1678   Возвращает nullptr
1680 Вызывает ensure(Gizmo->InitializeAsScaleGizmo(Params, bDisallowNegativeScaling, &SharedState))
1682 Если (UGizmoAxisScaleParameterSource* ParameterSource = Cast<UGizmoAxisScaleParameterSource>(Gizmo->ParameterSource.GetObject()))
1684   Объявляет — int AxisIndex = Params.GetClampedAxisIndex();
1685   Записывает в ParameterSource->ScaleAxisDeltaConstraintFunction значение [this, AxisIndex](const double ScaleAxisDelta, double& SnappedScaleAxisDelta) { return ScaleAxisDeltaSnapFunction(ScaleAxisDelta, SnappedScaleAxisDelta, AxisIndex); }
1687 Иначе
1689   Вызывает ensure(false)
1692 Вызывает NonUniformScaleSubGizmos.Add(FSubGizmoInfo{ Params.Component, Gizmo })
1693 Вызывает ActiveComponents.Add(Params.Component)
1694 Вызывает ActiveGizmos.Add(Gizmo)
1696 Возвращает Gizmo
```

<a id="sym-1443280"></a>

## UCombinedTransformGizmo::AddAxisScaleGizmo::__anoncc13f4e51f02

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/CombinedTransformGizmo.cpp, строка 1685 · function

```
UCombinedTransformGizmo::AddAxisScaleGizmo::__anoncc13f4e51f02(const double ScaleAxisDelta, double& SnappedScaleAxisDelta)
```

Лямбда AST · строки 1685–1685

```
1685 Захват лямбды — [this, AxisIndex]
1685 Возвращает ScaleAxisDeltaSnapFunction(ScaleAxisDelta, SnappedScaleAxisDelta, AxisIndex)
```

<a id="sym-1443281"></a>

## UCombinedTransformGizmo::AddPlaneScaleGizmo

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/CombinedTransformGizmo.cpp, строка 1699 · function

```
UInteractiveGizmo * UCombinedTransformGizmo::AddPlaneScaleGizmo(FTransformSubGizmoCommonParams & Params,FTransformSubGizmoSharedState & SharedState)
```

AST · строки 1699–1727

```
1702 Объявляет — UPlanePositionGizmo* Gizmo = Cast<UPlanePositionGizmo>(GetGizmoManager()->CreateGizmo(PlanePositionBuilderIdentifier));
1703 Если (!ensure(Gizmo))
1705   Возвращает nullptr
1707 Вызывает ensure(Gizmo->InitializeAsScaleGizmo(Params, bDisallowNegativeScaling, &SharedState))
1709 Если (UGizmoPlaneScaleParameterSource* ParameterSource = Cast<UGizmoPlaneScaleParameterSource>(Gizmo->ParameterSource.GetObject()))
1711   Объявляет — int AxisIndex = Params.GetClampedAxisIndex();
1712   Объявляет — int XAxes[3] = { 1, 2, 0 };
1713   Объявляет — int YAxes[3] = { 2, 0, 1 };
1714   Записывает в ParameterSource->ScaleAxisXDeltaConstraintFunction значение [this, XAxisIndex = XAxes[AxisIndex]](double ScaleAxisDelta, double& SnappedScaleAxisDelta) { return ScaleAxisDeltaSnapFunction(ScaleAxisDelta, SnappedScaleAxisDelta, XAxisIndex); }
1715   Записывает в ParameterSource->ScaleAxisYDeltaConstraintFunction значение [this, YAxisIndex = YAxes[AxisIndex]](double ScaleAxisDelta, double& SnappedScaleAxisDelta) { return ScaleAxisDeltaSnapFunction(ScaleAxisDelta, SnappedScaleAxisDelta, YAxisIndex); }
1717 Иначе
1719   Вызывает ensure(false)
1722 Вызывает NonUniformScaleSubGizmos.Add(FSubGizmoInfo{ Params.Component, Gizmo })
1723 Вызывает ActiveComponents.Add(Params.Component)
1724 Вызывает ActiveGizmos.Add(Gizmo)
1726 Возвращает Gizmo
```

<a id="sym-1443282"></a>

## UCombinedTransformGizmo::AddPlaneScaleGizmo::__anoncc13f4e52002

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/CombinedTransformGizmo.cpp, строка 1714 · function

```
UCombinedTransformGizmo::AddPlaneScaleGizmo::__anoncc13f4e52002(double ScaleAxisDelta, double& SnappedScaleAxisDelta)
```

Лямбда AST · строки 1714–1714

```
1714 Захват лямбды — [this, XAxisIndex = XAxes[AxisIndex]]
1714 Возвращает ScaleAxisDeltaSnapFunction(ScaleAxisDelta, SnappedScaleAxisDelta, XAxisIndex)
```

<a id="sym-1443283"></a>

## UCombinedTransformGizmo::AddPlaneScaleGizmo::__anoncc13f4e52102

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/CombinedTransformGizmo.cpp, строка 1715 · function

```
UCombinedTransformGizmo::AddPlaneScaleGizmo::__anoncc13f4e52102(double ScaleAxisDelta, double& SnappedScaleAxisDelta)
```

Лямбда AST · строки 1715–1715

```
1715 Захват лямбды — [this, YAxisIndex = YAxes[AxisIndex]]
1715 Возвращает ScaleAxisDeltaSnapFunction(ScaleAxisDelta, SnappedScaleAxisDelta, YAxisIndex)
```

<a id="sym-1443284"></a>

## UCombinedTransformGizmo::AddUniformScaleGizmo

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/CombinedTransformGizmo.cpp, строка 1729 · function

```
UInteractiveGizmo * UCombinedTransformGizmo::AddUniformScaleGizmo(FTransformSubGizmoCommonParams & Params,FTransformSubGizmoSharedState & SharedState)
```

AST · строки 1729–1753

```
1732 Объявляет — UPlanePositionGizmo* Gizmo = Cast<UPlanePositionGizmo>(GetGizmoManager()->CreateGizmo(PlanePositionBuilderIdentifier));
1733 Если (!ensure(Gizmo))
1735   Возвращает nullptr
1737 Вызывает ensure(Gizmo->InitializeAsUniformScaleGizmo(Params, bDisallowNegativeScaling, &SharedState))
1739 Если (UGizmoUniformScaleParameterSource* ParameterSource = Cast<UGizmoUniformScaleParameterSource>(Gizmo->ParameterSource.GetObject()))
1741   Записывает в ParameterSource->ScaleAxisDeltaConstraintFunction значение [this](const double ScaleAxisDelta, double& SnappedScaleAxisDelta) { return ScaleAxisDeltaSnapFunction(ScaleAxisDelta, SnappedScaleAxisDelta); }
1743 Иначе
1745   Вызывает ensure(false)
1748 Вызывает UniformScaleSubGizmos.Add(FSubGizmoInfo{ Params.Component, Gizmo })
1749 Вызывает ActiveComponents.Add(Params.Component)
1750 Вызывает ActiveGizmos.Add(Gizmo)
1752 Возвращает Gizmo
```

<a id="sym-1443285"></a>

## UCombinedTransformGizmo::AddUniformScaleGizmo::__anoncc13f4e52202

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/CombinedTransformGizmo.cpp, строка 1741 · function

```
UCombinedTransformGizmo::AddUniformScaleGizmo::__anoncc13f4e52202(const double ScaleAxisDelta, double& SnappedScaleAxisDelta)
```

Лямбда AST · строки 1741–1741

```
1741 Захват лямбды — [this]
1741 Возвращает ScaleAxisDeltaSnapFunction(ScaleAxisDelta, SnappedScaleAxisDelta)
```

<a id="sym-1443286"></a>

## UCombinedTransformGizmo::AddFreeTranslationGizmo

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/CombinedTransformGizmo.cpp, строка 1755 · function

```
UInteractiveGizmo * UCombinedTransformGizmo::AddFreeTranslationGizmo(FTransformSubGizmoCommonParams & Params,FTransformSubGizmoSharedState & SharedState)
```

AST · строки 1755–1782

```
1758 Объявляет — UFreePositionSubGizmo* Gizmo = UE::GizmoUtil::CreateGizmoViaSimpleBuilder<UFreePositionSubGizmo>( GetGizmoManager(), FString(), this);
1760 Если (!ensure(Gizmo))
1762   Возвращает nullptr
1764 Вызывает ensure(Gizmo->InitializeAsScreenPlaneTranslateGizmo(Params, &SharedState))
1765 Если (UGizmoPlaneTranslationParameterSource* ParameterSource = Cast<UGizmoPlaneTranslationParameterSource>(Gizmo->ParameterSource.GetObject()))
1767   Записывает в ParameterSource->PositionConstraintFunction значение [this](const FVector& Pos, FVector& Snapped) { return PositionSnapFunction(Pos, Snapped); }
1768   Записывает в ParameterSource->bProjectConstrainedPosition значение false
1769   Записывает в ParameterSource->AxisXDeltaConstraintFunction значение [this, XAxisIndex = 0](double ScaleAxisDelta, double& SnappedScaleAxisDelta) { return PositionAxisDeltaSnapFunction(ScaleAxisDelta, SnappedScaleAxisDelta, XAxisIndex); }
1770   Записывает в ParameterSource->AxisYDeltaConstraintFunction значение [this, YAxisIndex = 1](double ScaleAxisDelta, double& SnappedScaleAxisDelta) { return PositionAxisDeltaSnapFunction(ScaleAxisDelta, SnappedScaleAxisDelta, YAxisIndex); }
1772 Иначе
1774   Вызывает ensure(false)
1778 Вызывает ActiveComponents.Add(Params.Component)
1779 Вызывает ActiveGizmos.Add(Gizmo)
1781 Возвращает Gizmo
```

<a id="sym-1443287"></a>

## UCombinedTransformGizmo::AddFreeTranslationGizmo::__anoncc13f4e52302

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/CombinedTransformGizmo.cpp, строка 1767 · function

```
UCombinedTransformGizmo::AddFreeTranslationGizmo::__anoncc13f4e52302(const FVector& Pos, FVector& Snapped)
```

Лямбда AST · строки 1767–1767

```
1767 Захват лямбды — [this]
1767 Возвращает PositionSnapFunction(Pos, Snapped)
```

<a id="sym-1443288"></a>

## UCombinedTransformGizmo::AddFreeTranslationGizmo::__anoncc13f4e52402

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/CombinedTransformGizmo.cpp, строка 1769 · function

```
UCombinedTransformGizmo::AddFreeTranslationGizmo::__anoncc13f4e52402(double ScaleAxisDelta, double& SnappedScaleAxisDelta)
```

Лямбда AST · строки 1769–1769

```
1769 Захват лямбды — [this, XAxisIndex = 0]
1769 Возвращает PositionAxisDeltaSnapFunction(ScaleAxisDelta, SnappedScaleAxisDelta, XAxisIndex)
```

<a id="sym-1443289"></a>

## UCombinedTransformGizmo::AddFreeTranslationGizmo::__anoncc13f4e52502

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/CombinedTransformGizmo.cpp, строка 1770 · function

```
UCombinedTransformGizmo::AddFreeTranslationGizmo::__anoncc13f4e52502(double ScaleAxisDelta, double& SnappedScaleAxisDelta)
```

Лямбда AST · строки 1770–1770

```
1770 Захват лямбды — [this, YAxisIndex = 1]
1770 Возвращает PositionAxisDeltaSnapFunction(ScaleAxisDelta, SnappedScaleAxisDelta, YAxisIndex)
```

<a id="sym-1443290"></a>

## UCombinedTransformGizmo::AddFreeRotationGizmo

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/CombinedTransformGizmo.cpp, строка 1784 · function

```
UInteractiveGizmo * UCombinedTransformGizmo::AddFreeRotationGizmo(FTransformSubGizmoCommonParams & Params,FTransformSubGizmoSharedState & SharedState)
```

AST · строки 1784–1800

```
1787 Объявляет — UFreeRotationSubGizmo* Gizmo = UE::GizmoUtil::CreateGizmoViaSimpleBuilder<UFreeRotationSubGizmo>( GetGizmoManager(), FString(), this);
1789 Если (!ensure(Gizmo))
1791   Возвращает nullptr
1793 Объявляет — UGizmoViewContext* GizmoViewContext = UE::GizmoUtil::GetGizmoViewContext(GetGizmoManager());
1794 Вызывает ensure(Gizmo->InitializeAsRotationGizmo(Params, GizmoViewContext, &SharedState))
1796 Вызывает ActiveComponents.Add(Params.Component)
1797 Вызывает ActiveGizmos.Add(Gizmo)
1799 Возвращает Gizmo
```

<a id="sym-1443291"></a>

## UCombinedTransformGizmo::AddAxisTranslationGizmo

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/CombinedTransformGizmo.cpp, строка 1806 · function

```
UInteractiveGizmo * UCombinedTransformGizmo::AddAxisTranslationGizmo(UPrimitiveComponent * AxisComponent,USceneComponent * RootComponent,IGizmoAxisSource * AxisSource,IGizmoTransformSource * TransformSource,IGizmoStateTarget * StateTargetIn,int AxisIndex)
```

AST · строки 1806–1844

```
1814 Объявляет — UAxisPositionGizmo* TranslateGizmo = Cast<UAxisPositionGizmo>(GetGizmoManager()->CreateGizmo(AxisPositionBuilderIdentifier));
1815 Вызывает check(TranslateGizmo)
1818 Записывает в TranslateGizmo->AxisSource значение Cast<UObject>(AxisSource)
1821 Объявляет — UGizmoAxisTranslationParameterSource* ParamSource = UGizmoAxisTranslationParameterSource::Construct(AxisSource, TransformSource, this);
1822 Записывает в ParamSource->PositionConstraintFunction значение [this](const FVector& Pos, FVector& Snapped) { return PositionSnapFunction(Pos, Snapped); }
1823 Записывает в ParamSource->AxisDeltaConstraintFunction значение [this, AxisIndex](double AxisDelta, double& SnappedAxisDelta) { return PositionAxisDeltaSnapFunction(AxisDelta, SnappedAxisDelta, AxisIndex); }
1824 Записывает в TranslateGizmo->ParameterSource значение ParamSource
1827 Объявляет — UGizmoComponentHitTarget* HitTarget = UGizmoComponentHitTarget::Construct(AxisComponent, this);
1828 Если (this->UpdateHoverFunction)
1830   Записывает в HitTarget->UpdateHoverFunction значение [AxisComponent, this](bool bHovering) { this->UpdateHoverFunction(AxisComponent, bHovering); }
1832 Записывает в TranslateGizmo->HitTarget значение HitTarget
1834 Записывает в TranslateGizmo->StateTarget значение Cast<UObject>(StateTargetIn)
1836 Записывает в TranslateGizmo->ShouldUseCustomDestinationFunc значение [this]() { return ShouldAlignDestination(); }
1837 Записывает в TranslateGizmo->CustomDestinationFunc значение [this](const UAxisPositionGizmo::FCustomDestinationParams& Params, FVector& OutputPoint) { return DestinationAlignmentRayCaster(*Params.WorldRay, OutputPoint); }
1842 Вызывает ActiveGizmos.Add(TranslateGizmo)
1843 Возвращает TranslateGizmo
```

<a id="sym-1443292"></a>

## UCombinedTransformGizmo::AddAxisTranslationGizmo::__anoncc13f4e52602

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/CombinedTransformGizmo.cpp, строка 1822 · function

```
UCombinedTransformGizmo::AddAxisTranslationGizmo::__anoncc13f4e52602(const FVector& Pos, FVector& Snapped)
```

Лямбда AST · строки 1822–1822

```
1822 Захват лямбды — [this]
1822 Возвращает PositionSnapFunction(Pos, Snapped)
```

<a id="sym-1443293"></a>

## UCombinedTransformGizmo::AddAxisTranslationGizmo::__anoncc13f4e52702

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/CombinedTransformGizmo.cpp, строка 1823 · function

```
UCombinedTransformGizmo::AddAxisTranslationGizmo::__anoncc13f4e52702(double AxisDelta, double& SnappedAxisDelta)
```

Лямбда AST · строки 1823–1823

```
1823 Захват лямбды — [this, AxisIndex]
1823 Возвращает PositionAxisDeltaSnapFunction(AxisDelta, SnappedAxisDelta, AxisIndex)
```

<a id="sym-1443294"></a>

## UCombinedTransformGizmo::AddAxisTranslationGizmo::__anoncc13f4e52802

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/CombinedTransformGizmo.cpp, строка 1830 · function

```
UCombinedTransformGizmo::AddAxisTranslationGizmo::__anoncc13f4e52802(bool bHovering)
```

Лямбда AST · строки 1830–1830

```
1830 Захват лямбды — [AxisComponent, this]
1830 Вызывает this->UpdateHoverFunction(AxisComponent, bHovering)
```

<a id="sym-1443295"></a>

## UCombinedTransformGizmo::AddAxisTranslationGizmo::__anoncc13f4e52902

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/CombinedTransformGizmo.cpp, строка 1836 · function

```
UCombinedTransformGizmo::AddAxisTranslationGizmo::__anoncc13f4e52902()
```

Лямбда AST · строки 1836–1836

```
1836 Захват лямбды — [this]
1836 Возвращает ShouldAlignDestination()
```

<a id="sym-1443296"></a>

## UCombinedTransformGizmo::AddAxisTranslationGizmo::__anoncc13f4e52a02

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/CombinedTransformGizmo.cpp, строка 1838 · function

```
UCombinedTransformGizmo::AddAxisTranslationGizmo::__anoncc13f4e52a02(const UAxisPositionGizmo::FCustomDestinationParams& Params, FVector& OutputPoint)
```

Лямбда AST · строки 1838–1840

```
1838 Захват лямбды — [this]
1839 Возвращает DestinationAlignmentRayCaster(*Params.WorldRay, OutputPoint)
```

<a id="sym-1443297"></a>

## UCombinedTransformGizmo::AddPlaneTranslationGizmo

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/CombinedTransformGizmo.cpp, строка 1845 · function

```
UInteractiveGizmo * UCombinedTransformGizmo::AddPlaneTranslationGizmo(UPrimitiveComponent * AxisComponent,USceneComponent * RootComponent,IGizmoAxisSource * AxisSource,IGizmoTransformSource * TransformSource,IGizmoStateTarget * StateTargetIn,int XAxisIndex,int YAxisIndex)
```

AST · строки 1845–1884

```
1853 Объявляет — UPlanePositionGizmo* TranslateGizmo = Cast<UPlanePositionGizmo>(GetGizmoManager()->CreateGizmo(PlanePositionBuilderIdentifier));
1854 Вызывает check(TranslateGizmo)
1857 Записывает в TranslateGizmo->AxisSource значение Cast<UObject>(AxisSource)
1860 Объявляет — UGizmoPlaneTranslationParameterSource* ParamSource = UGizmoPlaneTranslationParameterSource::Construct(AxisSource, TransformSource, this);
1861 Записывает в ParamSource->PositionConstraintFunction значение [this](const FVector& Pos, FVector& Snapped) { return PositionSnapFunction(Pos, Snapped); }
1862 Записывает в ParamSource->AxisXDeltaConstraintFunction значение [this, XAxisIndex](double AxisDelta, double& SnappedAxisDelta) { return PositionAxisDeltaSnapFunction(AxisDelta, SnappedAxisDelta, XAxisIndex); }
1863 Записывает в ParamSource->AxisYDeltaConstraintFunction значение [this, YAxisIndex](double AxisDelta, double& SnappedAxisDelta) { return PositionAxisDeltaSnapFunction(AxisDelta, SnappedAxisDelta, YAxisIndex); }
1864 Записывает в TranslateGizmo->ParameterSource значение ParamSource
1867 Объявляет — UGizmoComponentHitTarget* HitTarget = UGizmoComponentHitTarget::Construct(AxisComponent, this);
1868 Если (this->UpdateHoverFunction)
1870   Записывает в HitTarget->UpdateHoverFunction значение [AxisComponent, this](bool bHovering) { this->UpdateHoverFunction(AxisComponent, bHovering); }
1872 Записывает в TranslateGizmo->HitTarget значение HitTarget
1874 Записывает в TranslateGizmo->StateTarget значение Cast<UObject>(StateTargetIn)
1876 Записывает в TranslateGizmo->ShouldUseCustomDestinationFunc значение [this]() { return ShouldAlignDestination(); }
1877 Записывает в TranslateGizmo->CustomDestinationFunc значение [this](const UPlanePositionGizmo::FCustomDestinationParams& Params, FVector& OutputPoint) { return DestinationAlignmentRayCaster(*Params.WorldRay, OutputPoint); }
1882 Вызывает ActiveGizmos.Add(TranslateGizmo)
1883 Возвращает TranslateGizmo
```

<a id="sym-1443298"></a>

## UCombinedTransformGizmo::AddPlaneTranslationGizmo::__anoncc13f4e52b02

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/CombinedTransformGizmo.cpp, строка 1861 · function

```
UCombinedTransformGizmo::AddPlaneTranslationGizmo::__anoncc13f4e52b02(const FVector& Pos, FVector& Snapped)
```

Лямбда AST · строки 1861–1861

```
1861 Захват лямбды — [this]
1861 Возвращает PositionSnapFunction(Pos, Snapped)
```

<a id="sym-1443299"></a>

## UCombinedTransformGizmo::AddPlaneTranslationGizmo::__anoncc13f4e52c02

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/CombinedTransformGizmo.cpp, строка 1862 · function

```
UCombinedTransformGizmo::AddPlaneTranslationGizmo::__anoncc13f4e52c02(double AxisDelta, double& SnappedAxisDelta)
```

Лямбда AST · строки 1862–1862

```
1862 Захват лямбды — [this, XAxisIndex]
1862 Возвращает PositionAxisDeltaSnapFunction(AxisDelta, SnappedAxisDelta, XAxisIndex)
```

<a id="sym-1443300"></a>

## UCombinedTransformGizmo::AddPlaneTranslationGizmo::__anoncc13f4e52d02

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/CombinedTransformGizmo.cpp, строка 1863 · function

```
UCombinedTransformGizmo::AddPlaneTranslationGizmo::__anoncc13f4e52d02(double AxisDelta, double& SnappedAxisDelta)
```

Лямбда AST · строки 1863–1863

```
1863 Захват лямбды — [this, YAxisIndex]
1863 Возвращает PositionAxisDeltaSnapFunction(AxisDelta, SnappedAxisDelta, YAxisIndex)
```

<a id="sym-1443301"></a>

## UCombinedTransformGizmo::AddPlaneTranslationGizmo::__anoncc13f4e52e02

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/CombinedTransformGizmo.cpp, строка 1870 · function

```
UCombinedTransformGizmo::AddPlaneTranslationGizmo::__anoncc13f4e52e02(bool bHovering)
```

Лямбда AST · строки 1870–1870

```
1870 Захват лямбды — [AxisComponent, this]
1870 Вызывает this->UpdateHoverFunction(AxisComponent, bHovering)
```

<a id="sym-1443302"></a>

## UCombinedTransformGizmo::AddPlaneTranslationGizmo::__anoncc13f4e52f02

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/CombinedTransformGizmo.cpp, строка 1876 · function

```
UCombinedTransformGizmo::AddPlaneTranslationGizmo::__anoncc13f4e52f02()
```

Лямбда AST · строки 1876–1876

```
1876 Захват лямбды — [this]
1876 Возвращает ShouldAlignDestination()
```

<a id="sym-1443303"></a>

## UCombinedTransformGizmo::AddPlaneTranslationGizmo::__anoncc13f4e53002

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/CombinedTransformGizmo.cpp, строка 1878 · function

```
UCombinedTransformGizmo::AddPlaneTranslationGizmo::__anoncc13f4e53002(const UPlanePositionGizmo::FCustomDestinationParams& Params, FVector& OutputPoint)
```

Лямбда AST · строки 1878–1880

```
1878 Захват лямбды — [this]
1879 Возвращает DestinationAlignmentRayCaster(*Params.WorldRay, OutputPoint)
```

<a id="sym-1443304"></a>

## UCombinedTransformGizmo::AddAxisRotationGizmo

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/CombinedTransformGizmo.cpp, строка 1885 · function

```
UInteractiveGizmo * UCombinedTransformGizmo::AddAxisRotationGizmo(UPrimitiveComponent * AxisComponent,USceneComponent * RootComponent,IGizmoAxisSource * AxisSource,IGizmoTransformSource * TransformSource,IGizmoStateTarget * StateTargetIn)
```

AST · строки 1885–1924

```
1892 Объявляет — UAxisAngleGizmo* RotateGizmo = Cast<UAxisAngleGizmo>(GetGizmoManager()->CreateGizmo(AxisAngleBuilderIdentifier));
1893 Вызывает check(RotateGizmo)
1896 Записывает в RotateGizmo->AxisSource значение Cast<UObject>(AxisSource)
1899 Объявляет — UGizmoAxisRotationParameterSource* AngleSource = UGizmoAxisRotationParameterSource::Construct(AxisSource, TransformSource, this);
1902 Записывает в AngleSource->AngleDeltaConstraintFunction значение [this](double AngleDelta, double& SnappedDelta){ return RotationAxisAngleSnapFunction(AngleDelta, SnappedDelta, 0); }
1903 Записывает в RotateGizmo->AngleSource значение AngleSource
1906 Объявляет — UGizmoComponentHitTarget* HitTarget = UGizmoComponentHitTarget::Construct(AxisComponent, this);
1907 Если (this->UpdateHoverFunction)
1909   Записывает в HitTarget->UpdateHoverFunction значение [AxisComponent, this](bool bHovering) { this->UpdateHoverFunction(AxisComponent, bHovering); }
1911 Записывает в RotateGizmo->HitTarget значение HitTarget
1913 Записывает в RotateGizmo->StateTarget значение Cast<UObject>(StateTargetIn)
1915 Записывает в RotateGizmo->ShouldUseCustomDestinationFunc значение [this]() { return ShouldAlignDestination(); }
1916 Записывает в RotateGizmo->CustomDestinationFunc значение [this](const UAxisAngleGizmo::FCustomDestinationParams& Params, FVector& OutputPoint) { return DestinationAlignmentRayCaster(*Params.WorldRay, OutputPoint); }
1921 Вызывает ActiveGizmos.Add(RotateGizmo)
1923 Возвращает RotateGizmo
```

<a id="sym-1443305"></a>

## UCombinedTransformGizmo::AddAxisRotationGizmo::__anoncc13f4e53102

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/CombinedTransformGizmo.cpp, строка 1902 · function

```
UCombinedTransformGizmo::AddAxisRotationGizmo::__anoncc13f4e53102(double AngleDelta, double& SnappedDelta)
```

Лямбда AST · строки 1902–1902

```
1902 Захват лямбды — [this]
1902 Возвращает RotationAxisAngleSnapFunction(AngleDelta, SnappedDelta, 0)
```

<a id="sym-1443306"></a>

## UCombinedTransformGizmo::AddAxisRotationGizmo::__anoncc13f4e53202

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/CombinedTransformGizmo.cpp, строка 1909 · function

```
UCombinedTransformGizmo::AddAxisRotationGizmo::__anoncc13f4e53202(bool bHovering)
```

Лямбда AST · строки 1909–1909

```
1909 Захват лямбды — [AxisComponent, this]
1909 Вызывает this->UpdateHoverFunction(AxisComponent, bHovering)
```

<a id="sym-1443307"></a>

## UCombinedTransformGizmo::AddAxisRotationGizmo::__anoncc13f4e53302

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/CombinedTransformGizmo.cpp, строка 1915 · function

```
UCombinedTransformGizmo::AddAxisRotationGizmo::__anoncc13f4e53302()
```

Лямбда AST · строки 1915–1915

```
1915 Захват лямбды — [this]
1915 Возвращает ShouldAlignDestination()
```

<a id="sym-1443308"></a>

## UCombinedTransformGizmo::AddAxisRotationGizmo::__anoncc13f4e53402

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/CombinedTransformGizmo.cpp, строка 1917 · function

```
UCombinedTransformGizmo::AddAxisRotationGizmo::__anoncc13f4e53402(const UAxisAngleGizmo::FCustomDestinationParams& Params, FVector& OutputPoint)
```

Лямбда AST · строки 1917–1919

```
1917 Захват лямбды — [this]
1918 Возвращает DestinationAlignmentRayCaster(*Params.WorldRay, OutputPoint)
```

<a id="sym-1443309"></a>

## UCombinedTransformGizmo::AddAxisScaleGizmo

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/CombinedTransformGizmo.cpp, строка 1925 · function

```
UInteractiveGizmo * UCombinedTransformGizmo::AddAxisScaleGizmo(UPrimitiveComponent * AxisComponent,USceneComponent * RootComponent,IGizmoAxisSource * GizmoAxisSource,IGizmoAxisSource * ParameterAxisSource,IGizmoTransformSource * TransformSource,IGizmoStateTarget * StateTargetIn)
```

AST · строки 1925–1957

```
1932 Объявляет — UAxisPositionGizmo* ScaleGizmo = Cast<UAxisPositionGizmo>(GetGizmoManager()->CreateGizmo(AxisPositionBuilderIdentifier));
1933 Записывает в ScaleGizmo->bEnableSignedAxis значение true
1934 Вызывает check(ScaleGizmo)
1937 Записывает в ScaleGizmo->AxisSource значение Cast<UObject>(GizmoAxisSource)
1940 Объявляет — UGizmoAxisScaleParameterSource* ParamSource = UGizmoAxisScaleParameterSource::Construct(ParameterAxisSource, TransformSource, this);
1941 Записывает в ParamSource->ScaleAxisDeltaConstraintFunction значение [this](const double ScaleAxisDelta, double& SnappedScaleAxisDelta) { return ScaleAxisDeltaSnapFunction(ScaleAxisDelta, SnappedScaleAxisDelta); }
1942 Записывает в ParamSource->bClampToZero значение bDisallowNegativeScaling
1943 Записывает в ScaleGizmo->ParameterSource значение ParamSource
1946 Объявляет — UGizmoComponentHitTarget* HitTarget = UGizmoComponentHitTarget::Construct(AxisComponent, this);
1947 Если (this->UpdateHoverFunction)
1949   Записывает в HitTarget->UpdateHoverFunction значение [AxisComponent, this](bool bHovering) { this->UpdateHoverFunction(AxisComponent, bHovering); }
1951 Записывает в ScaleGizmo->HitTarget значение HitTarget
1953 Записывает в ScaleGizmo->StateTarget значение Cast<UObject>(StateTargetIn)
1955 Вызывает ActiveGizmos.Add(ScaleGizmo)
1956 Возвращает ScaleGizmo
```

<a id="sym-1443310"></a>

## UCombinedTransformGizmo::AddAxisScaleGizmo::__anoncc13f4e53502

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/CombinedTransformGizmo.cpp, строка 1941 · function

```
UCombinedTransformGizmo::AddAxisScaleGizmo::__anoncc13f4e53502(const double ScaleAxisDelta, double& SnappedScaleAxisDelta)
```

Лямбда AST · строки 1941–1941

```
1941 Захват лямбды — [this]
1941 Возвращает ScaleAxisDeltaSnapFunction(ScaleAxisDelta, SnappedScaleAxisDelta)
```

<a id="sym-1443311"></a>

## UCombinedTransformGizmo::AddAxisScaleGizmo::__anoncc13f4e53602

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/CombinedTransformGizmo.cpp, строка 1949 · function

```
UCombinedTransformGizmo::AddAxisScaleGizmo::__anoncc13f4e53602(bool bHovering)
```

Лямбда AST · строки 1949–1949

```
1949 Захват лямбды — [AxisComponent, this]
1949 Вызывает this->UpdateHoverFunction(AxisComponent, bHovering)
```

<a id="sym-1443312"></a>

## UCombinedTransformGizmo::AddPlaneScaleGizmo

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/CombinedTransformGizmo.cpp, строка 1958 · function

```
UInteractiveGizmo * UCombinedTransformGizmo::AddPlaneScaleGizmo(UPrimitiveComponent * AxisComponent,USceneComponent * RootComponent,IGizmoAxisSource * GizmoAxisSource,IGizmoAxisSource * ParameterAxisSource,IGizmoTransformSource * TransformSource,IGizmoStateTarget * StateTargetIn)
```

AST · строки 1958–1992

```
1965 Объявляет — UPlanePositionGizmo* ScaleGizmo = Cast<UPlanePositionGizmo>(GetGizmoManager()->CreateGizmo(PlanePositionBuilderIdentifier));
1966 Записывает в ScaleGizmo->bEnableSignedAxis значение true
1967 Вызывает check(ScaleGizmo)
1970 Записывает в ScaleGizmo->AxisSource значение Cast<UObject>(GizmoAxisSource)
1973 Объявляет — UGizmoPlaneScaleParameterSource* ParamSource = UGizmoPlaneScaleParameterSource::Construct(ParameterAxisSource, TransformSource, this);
1974 Записывает в ParamSource->ScaleAxisXDeltaConstraintFunction значение [this](double ScaleAxisDelta, double& SnappedScaleAxisDelta) { return ScaleAxisDeltaSnapFunction(ScaleAxisDelta, SnappedScaleAxisDelta); }
1975 Записывает в ParamSource->ScaleAxisYDeltaConstraintFunction значение [this](double ScaleAxisDelta, double& SnappedScaleAxisDelta) { return ScaleAxisDeltaSnapFunction(ScaleAxisDelta, SnappedScaleAxisDelta); }
1976 Записывает в ParamSource->bClampToZero значение bDisallowNegativeScaling
1977 Записывает в ParamSource->bUseEqualScaling значение true
1978 Записывает в ScaleGizmo->ParameterSource значение ParamSource
1981 Объявляет — UGizmoComponentHitTarget* HitTarget = UGizmoComponentHitTarget::Construct(AxisComponent, this);
1982 Если (this->UpdateHoverFunction)
1984   Записывает в HitTarget->UpdateHoverFunction значение [AxisComponent, this](bool bHovering) { this->UpdateHoverFunction(AxisComponent, bHovering); }
1986 Записывает в ScaleGizmo->HitTarget значение HitTarget
1988 Записывает в ScaleGizmo->StateTarget значение Cast<UObject>(StateTargetIn)
1990 Вызывает ActiveGizmos.Add(ScaleGizmo)
1991 Возвращает ScaleGizmo
```

<a id="sym-1443313"></a>

## UCombinedTransformGizmo::AddPlaneScaleGizmo::__anoncc13f4e53702

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/CombinedTransformGizmo.cpp, строка 1974 · function

```
UCombinedTransformGizmo::AddPlaneScaleGizmo::__anoncc13f4e53702(double ScaleAxisDelta, double& SnappedScaleAxisDelta)
```

Лямбда AST · строки 1974–1974

```
1974 Захват лямбды — [this]
1974 Возвращает ScaleAxisDeltaSnapFunction(ScaleAxisDelta, SnappedScaleAxisDelta)
```

<a id="sym-1443314"></a>

## UCombinedTransformGizmo::AddPlaneScaleGizmo::__anoncc13f4e53802

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/CombinedTransformGizmo.cpp, строка 1975 · function

```
UCombinedTransformGizmo::AddPlaneScaleGizmo::__anoncc13f4e53802(double ScaleAxisDelta, double& SnappedScaleAxisDelta)
```

Лямбда AST · строки 1975–1975

```
1975 Захват лямбды — [this]
1975 Возвращает ScaleAxisDeltaSnapFunction(ScaleAxisDelta, SnappedScaleAxisDelta)
```

<a id="sym-1443315"></a>

## UCombinedTransformGizmo::AddPlaneScaleGizmo::__anoncc13f4e53902

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/CombinedTransformGizmo.cpp, строка 1984 · function

```
UCombinedTransformGizmo::AddPlaneScaleGizmo::__anoncc13f4e53902(bool bHovering)
```

Лямбда AST · строки 1984–1984

```
1984 Захват лямбды — [AxisComponent, this]
1984 Вызывает this->UpdateHoverFunction(AxisComponent, bHovering)
```

<a id="sym-1443316"></a>

## UCombinedTransformGizmo::AddUniformScaleGizmo

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/CombinedTransformGizmo.cpp, строка 1993 · function

```
UInteractiveGizmo * UCombinedTransformGizmo::AddUniformScaleGizmo(UPrimitiveComponent * ScaleComponent,USceneComponent * RootComponent,IGizmoAxisSource * GizmoAxisSource,IGizmoAxisSource * ParameterAxisSource,IGizmoTransformSource * TransformSource,IGizmoStateTarget * StateTargetIn)
```

AST · строки 1993–2023

```
2000 Объявляет — UPlanePositionGizmo* ScaleGizmo = Cast<UPlanePositionGizmo>(GetGizmoManager()->CreateGizmo(PlanePositionBuilderIdentifier));
2001 Вызывает check(ScaleGizmo)
2004 Записывает в ScaleGizmo->AxisSource значение Cast<UObject>(GizmoAxisSource)
2007 Объявляет — UGizmoUniformScaleParameterSource* ParamSource = UGizmoUniformScaleParameterSource::Construct(ParameterAxisSource, TransformSource, this);
2008 Записывает в ParamSource->ScaleAxisDeltaConstraintFunction значение [this](const double ScaleAxisDelta, double& SnappedScaleAxisDelta) { return ScaleAxisDeltaSnapFunction(ScaleAxisDelta, SnappedScaleAxisDelta); }
2009 Записывает в ScaleGizmo->ParameterSource значение ParamSource
2012 Объявляет — UGizmoComponentHitTarget* HitTarget = UGizmoComponentHitTarget::Construct(ScaleComponent, this);
2013 Если (this->UpdateHoverFunction)
2015   Записывает в HitTarget->UpdateHoverFunction значение [ScaleComponent, this](bool bHovering) { this->UpdateHoverFunction(ScaleComponent, bHovering); }
2017 Записывает в ScaleGizmo->HitTarget значение HitTarget
2019 Записывает в ScaleGizmo->StateTarget значение Cast<UObject>(StateTargetIn)
2021 Вызывает ActiveGizmos.Add(ScaleGizmo)
2022 Возвращает ScaleGizmo
```

<a id="sym-1443317"></a>

## UCombinedTransformGizmo::AddUniformScaleGizmo::__anoncc13f4e53a02

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/CombinedTransformGizmo.cpp, строка 2008 · function

```
UCombinedTransformGizmo::AddUniformScaleGizmo::__anoncc13f4e53a02(const double ScaleAxisDelta, double& SnappedScaleAxisDelta)
```

Лямбда AST · строки 2008–2008

```
2008 Захват лямбды — [this]
2008 Возвращает ScaleAxisDeltaSnapFunction(ScaleAxisDelta, SnappedScaleAxisDelta)
```

<a id="sym-1443318"></a>

## UCombinedTransformGizmo::AddUniformScaleGizmo::__anoncc13f4e53b02

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/CombinedTransformGizmo.cpp, строка 2015 · function

```
UCombinedTransformGizmo::AddUniformScaleGizmo::__anoncc13f4e53b02(bool bHovering)
```

Лямбда AST · строки 2015–2015

```
2015 Захват лямбды — [ScaleComponent, this]
2015 Вызывает this->UpdateHoverFunction(ScaleComponent, bHovering)
```

<a id="sym-1443319"></a>

## UCombinedTransformGizmo::ClearActiveTarget

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/CombinedTransformGizmo.cpp, строка 2027 · function

```
void UCombinedTransformGizmo::ClearActiveTarget()
```

AST · строки 2027–2053

```
2029 Вызывает OnAboutToClearActiveTarget.Broadcast(this, ActiveTarget)
2031 Перебор — for (UInteractiveGizmo* Gizmo : ActiveGizmos)
2033   Вызывает GetGizmoManager()->DestroyGizmo(Gizmo)
2035 Вызывает ActiveGizmos.SetNum(0)
2036 Вызывает ActiveComponents.SetNum(0)
2037 Вызывает TranslationSubGizmos.SetNum(0)
2038 Вызывает RotationSubGizmos.SetNum(0)
2039 Вызывает UniformScaleSubGizmos.SetNum(0)
2040 Вызывает NonUniformScaleSubGizmos.SetNum(0)
2042 Записывает в CameraAxisSource значение nullptr
2043 Записывает в AxisXSource значение nullptr
2044 Записывает в AxisYSource значение nullptr
2045 Записывает в AxisZSource значение nullptr
2046 Записывает в UnitAxisXSource значение nullptr
2047 Записывает в UnitAxisYSource значение nullptr
2048 Записывает в UnitAxisZSource значение nullptr
2049 Записывает в StateTarget значение nullptr
2051 Записывает в ActiveTarget значение nullptr
2052 Записывает в TransactionProviderAtLastSetActiveTarget значение nullptr
```

<a id="sym-1443320"></a>

## UCombinedTransformGizmo::PositionSnapFunction

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/CombinedTransformGizmo.cpp, строка 2058 · function

```
bool UCombinedTransformGizmo::PositionSnapFunction(const FVector & WorldPosition,FVector & SnappedPositionOut) const
```

AST · строки 2058–2097

```
2060 Записывает в SnappedPositionOut значение WorldPosition
2063 Если (bSnapToWorldGrid == false || RelativeTranslationSnapping.IsEnabled() == true)
2065   Возвращает false
2069 Объявляет — EToolContextCoordinateSystem CoordSystem = GetGizmoManager()->GetContextQueriesAPI()->GetCurrentCoordinateSystem();
2070 Если (CoordSystem != EToolContextCoordinateSystem::World)
2072   Возвращает false
2076 Если ( USceneSnappingManager* SnapManager = USceneSnappingManager::Find(GetGizmoManager()) )
2078   Объявляет — FSceneSnapQueryRequest Request;
2079   Записывает в Request.RequestType значение ESceneSnapQueryType::Position
2080   Записывает в Request.TargetTypes значение ESceneSnapQueryTargetType::Grid
2081   Если ( bGridSizeIsExplicit )
2083     Записывает в Request.GridSize значение ExplicitGridSize
2085   Объявляет — TArray<FSceneSnapQueryResult> Results;
2086   Вызывает Results.Reserve(1)
2088   Записывает в Request.Position значение WorldPosition
2089   Если (SnapManager->ExecuteSceneSnapQuery(Request, Results))
2091     Записывает в SnappedPositionOut значение Results[0].Position
2092     Возвращает true
2093   Операция — ;
2096 Возвращает false
```

<a id="sym-1443321"></a>

## UCombinedTransformGizmo::PositionAxisDeltaSnapFunction

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/CombinedTransformGizmo.cpp, строка 2100 · function

```
bool UCombinedTransformGizmo::PositionAxisDeltaSnapFunction(double AxisDelta,double & SnappedDeltaOut,int AxisIndex) const
```

AST · строки 2100–2140

```
2102 Если (CustomTranslationDeltaConstraintFunctions[AxisIndex])
2104   Возвращает CustomTranslationDeltaConstraintFunctions[AxisIndex](AxisDelta, SnappedDeltaOut)
2107 Если (!bSnapToWorldGrid)
2107   Возвращает false
2109 Объявляет — EToolContextCoordinateSystem CoordSystem = GetGizmoManager()->GetContextQueriesAPI()->GetCurrentCoordinateSystem();
2110 Объявляет — bool bUseRelativeSnapping = RelativeTranslationSnapping.IsEnabled() || (CoordSystem != EToolContextCoordinateSystem::World);
2111 Если (!bUseRelativeSnapping)
2113   Возвращает false
2116 Если ( USceneSnappingManager* SnapManager = USceneSnappingManager::Find(GetGizmoManager()) )
2118   Объявляет — FSceneSnapQueryRequest Request;
2119   Записывает в Request.RequestType значение ESceneSnapQueryType::Position
2120   Записывает в Request.TargetTypes значение ESceneSnapQueryTargetType::Grid
2121   Если ( bGridSizeIsExplicit )
2123     Записывает в Request.GridSize значение ExplicitGridSize
2125   Объявляет — TArray<FSceneSnapQueryResult> Results;
2126   Вызывает Results.Reserve(1)
2131   Записывает в Request.Position значение FVector::Zero()
2132   Записывает в Request.Position[AxisIndex] значение AxisDelta
2133   Если (SnapManager->ExecuteSceneSnapQuery(Request, Results))
2135     Записывает в SnappedDeltaOut значение Results[0].Position[AxisIndex]
2136     Возвращает true
2137   Операция — ;
2139 Возвращает false
```

<a id="sym-1443322"></a>

## UCombinedTransformGizmo::RotationSnapFunction

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/CombinedTransformGizmo.cpp, строка 2145 · function

```
FQuat UCombinedTransformGizmo::RotationSnapFunction(const FQuat & DeltaRotation) const
```

AST · строки 2145–2185

```
2151 Объявляет — FQuat SnappedDeltaRotation = DeltaRotation;
2154 Если (bSnapToWorldRotGrid == false )
2156   Возвращает SnappedDeltaRotation
2160 Объявляет — EToolContextCoordinateSystem CoordSystem = GetGizmoManager()->GetContextQueriesAPI()->GetCurrentCoordinateSystem();
2161 Если (CoordSystem != EToolContextCoordinateSystem::World)
2163   Возвращает SnappedDeltaRotation
2167 Если ( USceneSnappingManager* SnapManager = USceneSnappingManager::Find(GetGizmoManager()) )
2169   Объявляет — FSceneSnapQueryRequest Request;
2170   Записывает в Request.RequestType значение ESceneSnapQueryType::Rotation
2171   Записывает в Request.TargetTypes значение ESceneSnapQueryTargetType::Grid
2172   Записывает в Request.DeltaRotation значение DeltaRotation
2173   Если ( bRotationGridSizeIsExplicit )
2175     Записывает в Request.RotGridSize значение ExplicitRotationGridSize
2177   Объявляет — TArray<FSceneSnapQueryResult> Results;
2178   Если (SnapManager->ExecuteSceneSnapQuery(Request, Results))
2180     Записывает в SnappedDeltaRotation значение Results[0].DeltaRotation
2181   Операция — ;
2184 Возвращает SnappedDeltaRotation
```

<a id="sym-1443323"></a>

## UCombinedTransformGizmo::RotationAxisAngleSnapFunction

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/CombinedTransformGizmo.cpp, строка 2191 · function

```
bool UCombinedTransformGizmo::RotationAxisAngleSnapFunction(double AxisAngleDelta,double & SnappedAxisAngleDeltaOut,int AxisIndex) const
```

AST · строки 2191–2215

```
2193 Если (CustomRotationDeltaConstraintFunctions[AxisIndex])
2195   Возвращает CustomRotationDeltaConstraintFunctions[AxisIndex](AxisAngleDelta, SnappedAxisAngleDeltaOut)
2198 Если (!bSnapToWorldRotGrid)
2198   Возвращает false
2200 Объявляет — FToolContextSnappingConfiguration SnappingConfig = GetGizmoManager()->GetContextQueriesAPI()->GetCurrentSnappingSettings();
2201 Если ( SnappingConfig.IsRotationGridSnappingActive() )
2203   Объявляет — double SnapDelta = SnappingConfig.RotationGridAngles.Yaw;
2204   Если ( bRotationGridSizeIsExplicit )
2206     Записывает в SnapDelta значение ExplicitRotationGridSize.Yaw
2208   Обновляет AxisAngleDelta операцией *= с FMathd::RadToDeg
2209   Записывает в SnappedAxisAngleDeltaOut значение UE::Geometry::SnapToIncrement(AxisAngleDelta, SnapDelta)
2210   Обновляет SnappedAxisAngleDeltaOut операцией *= с FMathd::DegToRad
2211   Возвращает true
2214 Возвращает false
```

<a id="sym-1443324"></a>

## UCombinedTransformGizmo::ScaleAxisDeltaSnapFunction

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/CombinedTransformGizmo.cpp, строка 2217 · function

```
bool UCombinedTransformGizmo::ScaleAxisDeltaSnapFunction(const double ScaleAxisDelta,double & SnappedAxisScaleDeltaOut,int AxisIndex) const
```

AST · строки 2217–2225

```
2219 Если (CustomScaleDeltaConstraintFunctions[AxisIndex])
2221   Возвращает CustomScaleDeltaConstraintFunctions[AxisIndex](ScaleAxisDelta, SnappedAxisScaleDeltaOut)
2224 Возвращает ScaleAxisDeltaSnapFunction(ScaleAxisDelta, SnappedAxisScaleDeltaOut)
```

<a id="sym-1443325"></a>

## UCombinedTransformGizmo::ScaleAxisDeltaSnapFunction

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/CombinedTransformGizmo.cpp, строка 2227 · function

```
bool UCombinedTransformGizmo::ScaleAxisDeltaSnapFunction(const double ScaleAxisDelta,double & SnappedAxisScaleDeltaOut) const
```

AST · строки 2227–2239

```
2229 Если (!bSnapToScaleGrid)
2229   Возвращает false
2231 Объявляет — const FToolContextSnappingConfiguration SnappingConfig = GetGizmoManager()->GetContextQueriesAPI()->GetCurrentSnappingSettings();
2232 Если ( SnappingConfig.IsScaleGridSnappingActive() )
2234   Объявляет — const double SnapDelta = SnappingConfig.ScaleGridSize;
2235   Записывает в SnappedAxisScaleDeltaOut значение UE::Geometry::SnapToIncrement(ScaleAxisDelta, SnapDelta)
2236   Возвращает true
2238 Возвращает false
```

<a id="sym-1443326"></a>

## UComponentBoundTransformProxy::BindToComponent

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/ComponentBoundTransformProxy.cpp, строка 7 · function

```
void UComponentBoundTransformProxy::BindToComponent(USceneComponent * Component,bool bUseOwnScaleIn)
```

AST · строки 7–16

```
9 Если (Component)
11   Записывает в BoundComponent значение Component
12   Объявляет — TGuardValue<bool> SetPivot(bSetPivotMode, true);
13   Вызывает SetTransform(Component->GetComponentToWorld())
15 Записывает в bStoreScaleSeparately значение bUseOwnScaleIn
```

<a id="sym-1443327"></a>

## UComponentBoundTransformProxy::GetTransform

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/ComponentBoundTransformProxy.cpp, строка 18 · function

```
FTransform UComponentBoundTransformProxy::GetTransform() const
```

AST · строки 18–30

```
20 Если (BoundComponent.IsValid())
22   Объявляет — FTransform TransformToUse = BoundComponent->GetComponentToWorld();
23   Если (bStoreScaleSeparately)
25     Вызывает TransformToUse.SetScale3D(SharedTransform.GetScale3D())
27   Возвращает TransformToUse
29 Возвращает Super::GetTransform()
```

<a id="sym-1443328"></a>

## UComponentBoundTransformProxy::SetTransform

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/ComponentBoundTransformProxy.cpp, строка 32 · function

```
void UComponentBoundTransformProxy::SetTransform(const FTransform & Transform)
```

AST · строки 32–44

```
34 Если (BoundComponent.IsValid())
36   Объявляет — FTransform TransformToUse = Transform;
37   Если (bStoreScaleSeparately)
39     Вызывает TransformToUse.SetScale3D(BoundComponent->GetComponentScale())
41   Вызывает BoundComponent->SetWorldTransform(TransformToUse)
43 Вызывает Super::SetTransform(Transform)
```

<a id="sym-1443329"></a>

## UComponentBoundTransformProxy::UpdateSharedTransform

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/ComponentBoundTransformProxy.cpp, строка 46 · function

```
void UComponentBoundTransformProxy::UpdateSharedTransform()
```

AST · строки 46–66

```
48 Если (!BoundComponent.IsValid())
50   Вызывает Super::UpdateSharedTransform()
51   Завершает вызов без значения
55 Записывает в SharedTransform значение BoundComponent->GetComponentTransform()
56 Перебор — for (FRelativeObject& Obj : Objects)
62   Записывает в Obj.RelativeTransform значение Obj.StartTransform
63   Вызывает Obj.RelativeTransform.SetToRelativeTransform(SharedTransform)
65 Записывает в InitialSharedTransform значение SharedTransform
```

<a id="sym-1443330"></a>

## UFreePositionSubGizmo::InitializeAsScreenPlaneTranslateGizmo

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/FreePositionSubGizmo.cpp, строка 16 · function

```
bool UFreePositionSubGizmo::InitializeAsScreenPlaneTranslateGizmo(const UE::GizmoUtil::FTransformSubGizmoCommonParams & Params,UE::GizmoUtil::FTransformSubGizmoSharedState * SharedState)
```

AST · строки 16–88

```
20 Если (!Params.Component || !Params.TransformProxy)
23   Возвращает false
31 Объявляет — UGizmoScaledAndUnscaledTransformSources* CastTransformSource;
35 Если (!ensureMsgf(Params.Axis == EAxis::None, TEXT("UFreePositionSubGizmo uses a camera axis source, so axis parameter should be None.")))
37   Объявляет — UE::GizmoUtil::FTransformSubGizmoCommonParams ParamsCopy = Params;
38   Записывает в ParamsCopy.Axis значение EAxis::None
39   Если (!UE::GizmoUtil::SetCommonSubGizmoProperties(this, ParamsCopy, SharedState, CastTransformSource))
41     Возвращает false
44 Иначе
44   Если (!UE::GizmoUtil::SetCommonSubGizmoProperties(this, Params, SharedState, CastTransformSource))
46     Возвращает false
49 Объявляет — UObject* Owner = Params.OuterForSubobjects ? Params.OuterForSubobjects : GetTransientPackage();
51 Объявляет — UGizmoConstantFrameAxisSource* CameraAxisSource = nullptr;
54 Если (SharedState && SharedState->CameraAxisSource)
56   Записывает в CameraAxisSource значение SharedState->CameraAxisSource
58 Иначе
61   Записывает в CameraAxisSource значение NewObject<UGizmoConstantFrameAxisSource>(Owner)
62   Объявляет — TWeakObjectPtr<AActor> OwnerActor = Params.Component->GetOwner();
63   Записывает в CustomTickFunction значение [this, OwnerActor](float DeltaTime) { if (UGizmoConstantFrameAxisSource* FrameAxisSource = Cast<UGizmoConstantFrameAxisSource>(AxisSource.GetObject())) { UE::GizmoUtil::UpdateCameraAxisSource( *FrameAxisSource, GetGizmoManager(), OwnerActor.IsValid() ? OwnerActor->GetTransform().GetLocation() : FVector3d::ZeroVector); } }
74   Если (SharedState)
76     Записывает в SharedState->CameraAxisSource значение CameraAxisSource
79 Записывает в AxisSource значение CameraAxisSource
82 Записывает в ParameterSource значение UGizmoPlaneTranslationParameterSource::Construct( AxisSource.GetInterface(), CastTransformSource, Owner)
85 Записывает в TransformSource значение CastTransformSource
87 Возвращает true
```

<a id="sym-1443331"></a>

## UFreePositionSubGizmo::InitializeAsScreenPlaneTranslateGizmo::__anonb77de8490102

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/FreePositionSubGizmo.cpp, строка 64 · function

```
UFreePositionSubGizmo::InitializeAsScreenPlaneTranslateGizmo::__anonb77de8490102(float DeltaTime)
```

Лямбда AST · строки 64–72

```
63 Захват лямбды — [this, OwnerActor]
65 Если (UGizmoConstantFrameAxisSource* FrameAxisSource = Cast<UGizmoConstantFrameAxisSource>(AxisSource.GetObject()))
67   Вызывает UE::GizmoUtil::UpdateCameraAxisSource( *FrameAxisSource, GetGizmoManager(), OwnerActor.IsValid() ? OwnerActor->GetTransform().GetLocation() : FVector3d::ZeroVector)
```

<a id="sym-1443332"></a>

## UFreePositionSubGizmo::OnClickDrag

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/FreePositionSubGizmo.cpp, строка 90 · function

```
void UFreePositionSubGizmo::OnClickDrag(const FInputDeviceRay & DragPos)
```

AST · строки 90–111

```
92 Если (!bInInteraction)
94   Завершает вызов без значения
98 Объявляет — FCustomDestinationParams Params;
99 Записывает в Params.WorldRay значение &DragPos.WorldRay
100 Объявляет — FVector HitPoint;
101 Если (ShouldUseCustomDestinationFunc() && CustomDestinationFunc(Params, HitPoint))
103   Объявляет — FTransform CurrentTransform = TransformSource->GetTransform();
104   Вызывает CurrentTransform.SetLocation(HitPoint)
105   Вызывает TransformSource->SetTransform(CurrentTransform)
106   Завершает вызов без значения
110 Вызывает Super::OnClickDrag(DragPos)
```

<a id="sym-1443333"></a>

## UFreePositionSubGizmo::InitializeAsScreenPlaneTranslateGizmo

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/FreePositionSubGizmo.h, строка 22 · prototype

```
bool UFreePositionSubGizmo::InitializeAsScreenPlaneTranslateGizmo(const UE::GizmoUtil::FTransformSubGizmoCommonParams & Params,UE::GizmoUtil::FTransformSubGizmoSharedState * SharedState)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443330)

<a id="sym-1443334"></a>

## UFreePositionSubGizmo::OnClickDrag

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/FreePositionSubGizmo.h, строка 27 · prototype

```
void UFreePositionSubGizmo::OnClickDrag(const FInputDeviceRay & DragPos)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443332)

Комментарий исходника

```
IClickDragBehaviorTarget
```

<a id="sym-1443335"></a>

## UFreeRotationSubGizmo::Setup

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/FreeRotationSubGizmo.cpp, строка 29 · function

```
void UFreeRotationSubGizmo::Setup()
```

AST · строки 29–48

```
31 Вызывает UInteractiveGizmo::Setup()
34 Записывает в MouseBehavior значение NewObject<UClickDragInputBehavior>()
35 Вызывает MouseBehavior->Initialize(this)
36 Вызывает MouseBehavior->SetDefaultPriority(FInputCapturePriority(FInputCapturePriority::DEFAULT_GIZMO_PRIORITY))
37 Вызывает AddInputBehavior(MouseBehavior)
38 Объявляет — UMouseHoverBehavior* HoverBehavior = NewObject<UMouseHoverBehavior>();
39 Вызывает HoverBehavior->Initialize(this)
40 Вызывает HoverBehavior->SetDefaultPriority(FInputCapturePriority(FInputCapturePriority::DEFAULT_GIZMO_PRIORITY))
41 Вызывает AddInputBehavior(HoverBehavior)
43 Записывает в AxisSource значение NewObject<UGizmoConstantAxisSource>(this)
44 Записывает в HitTarget значение NewObject<UGizmoComponentHitTarget>(this)
45 Записывает в StateTarget значение NewObject<UGizmoNilStateTarget>(this)
47 Записывает в bInInteraction значение false
```

<a id="sym-1443336"></a>

## UFreeRotationSubGizmo::InitializeAsRotationGizmo

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/FreeRotationSubGizmo.cpp, строка 52 · function

```
bool UFreeRotationSubGizmo::InitializeAsRotationGizmo(const UE::GizmoUtil::FTransformSubGizmoCommonParams & Params,UGizmoViewContext * GizmoViewContextIn,UE::GizmoUtil::FTransformSubGizmoSharedState * SharedState)
```

AST · строки 52–117

```
57 Если (!Params.Component || !Params.TransformProxy)
60   Возвращает false
63 Объявляет — UGizmoScaledAndUnscaledTransformSources* TransformSourcePtr;
67 Если (!ensureMsgf(Params.Axis == EAxis::None, TEXT("UFreeRotationSubGizmo uses a camera axis source, so axis parameter should be None.")))
69   Объявляет — UE::GizmoUtil::FTransformSubGizmoCommonParams ParamsCopy = Params;
70   Записывает в ParamsCopy.Axis значение EAxis::None
71   Если (!UE::GizmoUtil::SetCommonSubGizmoProperties(this, ParamsCopy, SharedState, TransformSourcePtr))
73     Возвращает false
76 Иначе
76   Если (!UE::GizmoUtil::SetCommonSubGizmoProperties(this, Params, SharedState, TransformSourcePtr))
78     Возвращает false
80 Записывает в TransformSource значение TransformSourcePtr
83 Объявляет — UGizmoConstantFrameAxisSource* CameraAxisSource = nullptr;
86 Если (SharedState && SharedState->CameraAxisSource)
88   Записывает в CameraAxisSource значение SharedState->CameraAxisSource
90 Иначе
93   Объявляет — UObject* Owner = Params.OuterForSubobjects ? Params.OuterForSubobjects : GetTransientPackage();
94   Записывает в CameraAxisSource значение NewObject<UGizmoConstantFrameAxisSource>(Owner)
95   Объявляет — TWeakObjectPtr<AActor> OwnerActor = Params.Component->GetOwner();
96   Записывает в CustomTickFunction значение [this, OwnerActor](float DeltaTime) { if (UGizmoConstantFrameAxisSource* FrameAxisSource = Cast<UGizmoConstantFrameAxisSource>(AxisSource.GetObject())) { UE::GizmoUtil::UpdateCameraAxisSource( *FrameAxisSource, GetGizmoManager(), OwnerActor.IsValid() ? OwnerActor->GetTransform().GetLocation() : FVector3d::ZeroVector); } }
107   Если (SharedState)
109     Записывает в SharedState->CameraAxisSource значение CameraAxisSource
112 Записывает в AxisSource значение CameraAxisSource
114 Записывает в GizmoViewContext значение GizmoViewContextIn
116 Возвращает true
```

<a id="sym-1443337"></a>

## UFreeRotationSubGizmo::InitializeAsRotationGizmo::__anona71357240102

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/FreeRotationSubGizmo.cpp, строка 97 · function

```
UFreeRotationSubGizmo::InitializeAsRotationGizmo::__anona71357240102(float DeltaTime)
```

Лямбда AST · строки 97–105

```
96 Захват лямбды — [this, OwnerActor]
98 Если (UGizmoConstantFrameAxisSource* FrameAxisSource = Cast<UGizmoConstantFrameAxisSource>(AxisSource.GetObject()))
100   Вызывает UE::GizmoUtil::UpdateCameraAxisSource( *FrameAxisSource, GetGizmoManager(), OwnerActor.IsValid() ? OwnerActor->GetTransform().GetLocation() : FVector3d::ZeroVector)
```

<a id="sym-1443338"></a>

## UFreeRotationSubGizmo::ClickPress_IncrementalSphereBound

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/FreeRotationSubGizmo.cpp, строка 120 · function

```
bool UFreeRotationSubGizmo::ClickPress_IncrementalSphereBound(const FInputDeviceRay & PressPos)
```

AST · строки 120–137

```
122 Если (UnscaledSphereRadius == 0)
124   Возвращает false
127 Объявляет — FVector SphereCenter = AxisSource->GetOrigin();
128 Объявляет — double LengthScale = UE::GizmoRenderingUtil::CalculateLocalPixelToWorldScale(GizmoViewContext, SphereCenter);
129 Записывает в InteractionSphereRadius значение UnscaledSphereRadius * LengthScale
131 Объявляет — bool bIntersects;
132 Вызывает GizmoMath::RaySphereIntersection(AxisSource->GetOrigin(), InteractionSphereRadius, PressPos.WorldRay.Origin, PressPos.WorldRay.Direction, bIntersects, LastSphereIntersectionPoint)
136 Возвращает bIntersects
```

<a id="sym-1443339"></a>

## UFreeRotationSubGizmo::ClickDrag_IncrementalSphereBound

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/FreeRotationSubGizmo.cpp, строка 140 · function

```
bool UFreeRotationSubGizmo::ClickDrag_IncrementalSphereBound(const FInputDeviceRay & DragPos)
```

AST · строки 140–200

```
142 Если (InteractionSphereRadius == 0)
144   Возвращает false
146 Объявляет — FVector SphereCenter = AxisSource->GetOrigin();
148 Объявляет — bool bIntersects = false;
149 Объявляет — FVector CurrentSphereIntersectionPoint;
150 Вызывает GizmoMath::RaySphereIntersection(SphereCenter, InteractionSphereRadius, DragPos.WorldRay.Origin, DragPos.WorldRay.Direction, bIntersects, CurrentSphereIntersectionPoint)
154 Если (!bIntersects)
157   Объявляет — FVector PlaneHitPoint;
158   Вызывает GizmoMath::RayPlaneIntersectionPoint( AxisSource->GetOrigin(), AxisSource->GetDirection(), DragPos.WorldRay.Origin, DragPos.WorldRay.Direction, bIntersects, PlaneHitPoint)
163   Если (!bIntersects)
165     Возвращает false
169   Объявляет — FVector TowardSphereVector = SphereCenter - PlaneHitPoint;
170   Вызывает TowardSphereVector.Normalize()
171   Вызывает GizmoMath::RaySphereIntersection(SphereCenter, InteractionSphereRadius, PlaneHitPoint, TowardSphereVector, bIntersects, CurrentSphereIntersectionPoint)
176 Если (!ensure(bIntersects))
178   Возвращает false
182 Объявляет — FVector ToLastSpherePoint = (LastSphereIntersectionPoint - SphereCenter) / InteractionSphereRadius;
183 Объявляет — FVector ToCurrentSpherePoint = (CurrentSphereIntersectionPoint - SphereCenter) / InteractionSphereRadius;
184 Объявляет — FVector RotationAxis = ToLastSpherePoint.Cross(ToCurrentSpherePoint);
185 Если (!RotationAxis.Normalize())
187   Возвращает false
189 Объявляет — double RotationAngle = UE::Geometry::AngleR(ToLastSpherePoint, ToCurrentSpherePoint);
192 Объявляет — FTransform CurrentTransform = TransformSource->GetTransform();
193 Объявляет — FQuat RotationToApply(RotationAxis, RotationAngle);
194 Вызывает CurrentTransform.SetRotation(RotationToApply * CurrentTransform.GetRotation())
195 Вызывает TransformSource->SetTransform(CurrentTransform)
197 Записывает в LastSphereIntersectionPoint значение CurrentSphereIntersectionPoint
199 Возвращает true
```

<a id="sym-1443340"></a>

## UFreeRotationSubGizmo::Render

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/FreeRotationSubGizmo.cpp, строка 202 · function

```
void UFreeRotationSubGizmo::Render(IToolsContextRenderAPI * RenderAPI)
```

AST · строки 202–218

```
204 Объявляет — using namespace FreeRotationSubGizmoLocals;
206 Если (bShowSphereBoundsDuringInteraction && bInInteraction)
208   Объявляет — FVector3d SphereCenter = AxisSource->GetOrigin();
209   Объявляет — double LengthScale = UE::GizmoRenderingUtil::CalculateLocalPixelToWorldScale(RenderAPI->GetSceneView(), SphereCenter);
210   Объявляет — double SphereRadius = UnscaledSphereRadius * LengthScale;
212   Объявляет — FToolDataVisualizer Drawer;
213   Вызывает Drawer.BeginFrame(RenderAPI, RenderAPI->GetCameraState())
214   Вызывает Drawer.DrawViewFacingCircle(SphereCenter, SphereRadius, CircleNumSections, CircleColor, CircleThickness,/*bDepthTested*/ false)
216   Вызывает Drawer.EndFrame()
```

<a id="sym-1443341"></a>

## UFreeRotationSubGizmo::Tick

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/FreeRotationSubGizmo.cpp, строка 220 · function

```
void UFreeRotationSubGizmo::Tick(float DeltaTime)
```

AST · строки 220–226

```
222 Если (CustomTickFunction)
224   Вызывает CustomTickFunction(DeltaTime)
```

<a id="sym-1443342"></a>

## UFreeRotationSubGizmo::CanBeginClickDragSequence

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/FreeRotationSubGizmo.cpp, строка 229 · function

```
FInputRayHit UFreeRotationSubGizmo::CanBeginClickDragSequence(const FInputDeviceRay & PressPos)
```

AST · строки 229–237

```
231 Объявляет — FInputRayHit GizmoHit;
232 Если (HitTarget && AxisSource && TransformSource)
234   Записывает в GizmoHit значение HitTarget->IsHit(PressPos)
236 Возвращает GizmoHit
```

<a id="sym-1443343"></a>

## UFreeRotationSubGizmo::OnClickPress

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/FreeRotationSubGizmo.cpp, строка 239 · function

```
void UFreeRotationSubGizmo::OnClickPress(const FInputDeviceRay & PressPos)
```

AST · строки 239–255

```
241 Записывает в bInInteraction значение ClickPress_IncrementalSphereBound(PressPos)
242 Если (!bInInteraction)
244   Завершает вызов без значения
247 Если (StateTarget)
249   Вызывает StateTarget->BeginUpdate()
251 Если (ensure(HitTarget))
253   Вызывает HitTarget->UpdateInteractingState(bInInteraction)
```

<a id="sym-1443344"></a>

## UFreeRotationSubGizmo::OnClickDrag

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/FreeRotationSubGizmo.cpp, строка 257 · function

```
void UFreeRotationSubGizmo::OnClickDrag(const FInputDeviceRay & DragPos)
```

AST · строки 257–265

```
259 Если (!bInInteraction)
261   Завершает вызов без значения
264 Вызывает ClickDrag_IncrementalSphereBound(DragPos)
```

<a id="sym-1443345"></a>

## UFreeRotationSubGizmo::OnClickRelease

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/FreeRotationSubGizmo.cpp, строка 267 · function

```
void UFreeRotationSubGizmo::OnClickRelease(const FInputDeviceRay & ReleasePos)
```

Передаёт управление OnTerminateDragSequence без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 267–270

```
269 Вызывает OnTerminateDragSequence()
```

<a id="sym-1443346"></a>

## UFreeRotationSubGizmo::OnTerminateDragSequence

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/FreeRotationSubGizmo.cpp, строка 273 · function

```
void UFreeRotationSubGizmo::OnTerminateDragSequence()
```

AST · строки 273–289

```
275 Если (!bInInteraction)
277   Завершает вызов без значения
280 Если (StateTarget)
282   Вызывает StateTarget->EndUpdate()
284 Записывает в bInInteraction значение false
285 Если (ensure(HitTarget))
287   Вызывает HitTarget->UpdateInteractingState(bInInteraction)
```

<a id="sym-1443347"></a>

## UFreeRotationSubGizmo::BeginHoverSequenceHitTest

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/FreeRotationSubGizmo.cpp, строка 291 · function

```
FInputRayHit UFreeRotationSubGizmo::BeginHoverSequenceHitTest(const FInputDeviceRay & PressPos)
```

AST · строки 291–299

```
293 Объявляет — FInputRayHit GizmoHit;
294 Если (HitTarget)
296   Записывает в GizmoHit значение HitTarget->IsHit(PressPos)
298 Возвращает GizmoHit
```

<a id="sym-1443348"></a>

## UFreeRotationSubGizmo::OnBeginHover

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/FreeRotationSubGizmo.cpp, строка 301 · function

```
void UFreeRotationSubGizmo::OnBeginHover(const FInputDeviceRay & DevicePos)
```

Передаёт управление HitTarget->UpdateHoverState с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 301–304

```
303 Вызывает HitTarget->UpdateHoverState(true)
```

<a id="sym-1443349"></a>

## UFreeRotationSubGizmo::OnUpdateHover

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/FreeRotationSubGizmo.cpp, строка 306 · function

```
bool UFreeRotationSubGizmo::OnUpdateHover(const FInputDeviceRay & DevicePos)
```

AST · строки 306–311

```
309 Вызывает HitTarget->UpdateHoverState(true)
310 Возвращает true
```

<a id="sym-1443350"></a>

## UFreeRotationSubGizmo::OnEndHover

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/FreeRotationSubGizmo.cpp, строка 313 · function

```
void UFreeRotationSubGizmo::OnEndHover()
```

Передаёт управление HitTarget->UpdateHoverState с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 313–316

```
315 Вызывает HitTarget->UpdateHoverState(false)
```

<a id="sym-1443351"></a>

## UFreeRotationSubGizmo::InitializeAsRotationGizmo

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/FreeRotationSubGizmo.h, строка 35 · prototype

```
bool UFreeRotationSubGizmo::InitializeAsRotationGizmo(const UE::GizmoUtil::FTransformSubGizmoCommonParams & InitializationParams,UGizmoViewContext * ViewContext,UE::GizmoUtil::FTransformSubGizmoSharedState * SharedState)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443336)

Комментарий исходника

```
Initializes the properties for the gizmo
```

<a id="sym-1443352"></a>

## UFreeRotationSubGizmo::SetUnscaledSphereRadius

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/FreeRotationSubGizmo.h, строка 67 · function

```
void UFreeRotationSubGizmo::SetUnscaledSphereRadius(double Radius)
```

Выполняет присваивание UnscaledSphereRadius из Radius. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 67–67

```
67 Записывает в UnscaledSphereRadius значение Radius
```

<a id="sym-1443353"></a>

## UFreeRotationSubGizmo::SetShowSphereBoundsDuringInteraction

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/FreeRotationSubGizmo.h, строка 73 · function

```
void UFreeRotationSubGizmo::SetShowSphereBoundsDuringInteraction(bool bOn)
```

Выполняет присваивание bShowSphereBoundsDuringInteraction из bOn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 73–73

```
73 Записывает в bShowSphereBoundsDuringInteraction значение bOn
```

<a id="sym-1443354"></a>

## UFreeRotationSubGizmo::Setup

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/FreeRotationSubGizmo.h, строка 76 · prototype

```
void UFreeRotationSubGizmo::Setup()
```

[Разбор связанной реализации](symbols-1444.md#sym-1443335)

Комментарий исходника

```
UInteractiveGizmo overrides
```

<a id="sym-1443355"></a>

## UFreeRotationSubGizmo::Render

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/FreeRotationSubGizmo.h, строка 77 · prototype

```
void UFreeRotationSubGizmo::Render(IToolsContextRenderAPI * RenderAPI)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443340)

<a id="sym-1443356"></a>

## UFreeRotationSubGizmo::Tick

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/FreeRotationSubGizmo.h, строка 78 · prototype

```
void UFreeRotationSubGizmo::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443341)

<a id="sym-1443357"></a>

## UFreeRotationSubGizmo::CanBeginClickDragSequence

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/FreeRotationSubGizmo.h, строка 81 · prototype

```
FInputRayHit UFreeRotationSubGizmo::CanBeginClickDragSequence(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443342)

Комментарий исходника

```
IClickDragBehaviorTarget implementation
```

<a id="sym-1443358"></a>

## UFreeRotationSubGizmo::OnClickPress

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/FreeRotationSubGizmo.h, строка 82 · prototype

```
void UFreeRotationSubGizmo::OnClickPress(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443343)

<a id="sym-1443359"></a>

## UFreeRotationSubGizmo::OnClickDrag

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/FreeRotationSubGizmo.h, строка 83 · prototype

```
void UFreeRotationSubGizmo::OnClickDrag(const FInputDeviceRay & DragPos)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443344)

<a id="sym-1443360"></a>

## UFreeRotationSubGizmo::OnClickRelease

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/FreeRotationSubGizmo.h, строка 84 · prototype

```
void UFreeRotationSubGizmo::OnClickRelease(const FInputDeviceRay & ReleasePos)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443345)

<a id="sym-1443361"></a>

## UFreeRotationSubGizmo::OnTerminateDragSequence

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/FreeRotationSubGizmo.h, строка 85 · prototype

```
void UFreeRotationSubGizmo::OnTerminateDragSequence()
```

[Разбор связанной реализации](symbols-1444.md#sym-1443346)

<a id="sym-1443362"></a>

## UFreeRotationSubGizmo::BeginHoverSequenceHitTest

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/FreeRotationSubGizmo.h, строка 88 · prototype

```
FInputRayHit UFreeRotationSubGizmo::BeginHoverSequenceHitTest(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443347)

Комментарий исходника

```
IHoverBehaviorTarget implementation
```

<a id="sym-1443363"></a>

## UFreeRotationSubGizmo::OnBeginHover

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/FreeRotationSubGizmo.h, строка 89 · prototype

```
void UFreeRotationSubGizmo::OnBeginHover(const FInputDeviceRay & DevicePos)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443348)

<a id="sym-1443364"></a>

## UFreeRotationSubGizmo::OnUpdateHover

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/FreeRotationSubGizmo.h, строка 90 · prototype

```
bool UFreeRotationSubGizmo::OnUpdateHover(const FInputDeviceRay & DevicePos)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443349)

<a id="sym-1443365"></a>

## UFreeRotationSubGizmo::OnEndHover

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/FreeRotationSubGizmo.h, строка 91 · prototype

```
void UFreeRotationSubGizmo::OnEndHover()
```

[Разбор связанной реализации](symbols-1444.md#sym-1443350)

<a id="sym-1443366"></a>

## UFreeRotationSubGizmo::ClickPress_IncrementalSphereBound

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/FreeRotationSubGizmo.h, строка 127 · prototype

```
bool UFreeRotationSubGizmo::ClickPress_IncrementalSphereBound(const FInputDeviceRay & PressPos)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443338)

<a id="sym-1443367"></a>

## UFreeRotationSubGizmo::ClickDrag_IncrementalSphereBound

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/FreeRotationSubGizmo.h, строка 128 · prototype

```
bool UFreeRotationSubGizmo::ClickDrag_IncrementalSphereBound(const FInputDeviceRay & DragPos)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443339)

<a id="sym-1443368"></a>

## AGizmoActor::AGizmoActor

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoActor.cpp, строка 20 · function

```
AGizmoActor::AGizmoActor()
```

AST · строки 20–29

```
23 Вызывает ClearFlags(RF_Transactional)
25 Ветка препроцессора — #if WITH_EDITORONLY_DATA
27   Записывает в bListedInSceneOutliner значение false
```

<a id="sym-1443369"></a>

## AGizmoActor::AddDefaultArrowComponent

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoActor.cpp, строка 32 · function

```
UGizmoArrowComponent * AGizmoActor::AddDefaultArrowComponent(UWorld * World,AActor * Actor,UGizmoViewContext * GizmoViewContext,const FLinearColor & Color,const FVector & LocalDirection,const float Length)
```

AST · строки 32–47

```
36 Вызывает ensure(GizmoViewContext)
38 Объявляет — UGizmoArrowComponent* NewArrow = NewObject<UGizmoArrowComponent>(Actor);
39 Вызывает Actor->AddInstanceComponent(NewArrow)
40 Вызывает NewArrow->AttachToComponent(Actor->GetRootComponent(), FAttachmentTransformRules::KeepRelativeTransform)
41 Вызывает NewArrow->SetGizmoViewContext(GizmoViewContext)
42 Записывает в NewArrow->Direction значение LocalDirection
43 Записывает в NewArrow->Color значение Color
44 Записывает в NewArrow->Length значение Length
45 Вызывает NewArrow->RegisterComponent()
46 Возвращает NewArrow
```

<a id="sym-1443370"></a>

## AGizmoActor::AddDefaultRectangleComponent

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoActor.cpp, строка 51 · function

```
UGizmoRectangleComponent * AGizmoActor::AddDefaultRectangleComponent(UWorld * World,AActor * Actor,UGizmoViewContext * GizmoViewContext,const FLinearColor & Color,const FVector & PlaneAxis1,const FVector & PlaneAxisx2)
```

AST · строки 51–68

```
55 Вызывает ensure(GizmoViewContext)
57 Объявляет — UGizmoRectangleComponent* NewRectangle = NewObject<UGizmoRectangleComponent>(Actor);
58 Вызывает Actor->AddInstanceComponent(NewRectangle)
59 Вызывает NewRectangle->AttachToComponent(Actor->GetRootComponent(), FAttachmentTransformRules::KeepRelativeTransform)
60 Вызывает NewRectangle->SetGizmoViewContext(GizmoViewContext)
61 Записывает в NewRectangle->DirectionX значение PlaneAxis1
62 Записывает в NewRectangle->DirectionY значение PlaneAxisx2
63 Записывает в NewRectangle->Color значение Color
64 Записывает в NewRectangle->LengthX значение NewRectangle->LengthY = 30.0f
65 Записывает в NewRectangle->SegmentFlags значение 0x2 | 0x4
66 Вызывает NewRectangle->RegisterComponent()
67 Возвращает NewRectangle
```

<a id="sym-1443371"></a>

## AGizmoActor::AddDefaultCircleComponent

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoActor.cpp, строка 71 · function

```
UGizmoCircleComponent * AGizmoActor::AddDefaultCircleComponent(UWorld * World,AActor * Actor,UGizmoViewContext * GizmoViewContext,const FLinearColor & Color,const FVector & PlaneNormal,float Radius)
```

AST · строки 71–86

```
75 Вызывает ensure(GizmoViewContext)
77 Объявляет — UGizmoCircleComponent* NewCircle = NewObject<UGizmoCircleComponent>(Actor);
78 Вызывает Actor->AddInstanceComponent(NewCircle)
79 Вызывает NewCircle->AttachToComponent(Actor->GetRootComponent(), FAttachmentTransformRules::KeepRelativeTransform)
80 Вызывает NewCircle->SetGizmoViewContext(GizmoViewContext)
81 Записывает в NewCircle->Normal значение PlaneNormal
82 Записывает в NewCircle->Color значение Color
83 Записывает в NewCircle->Radius значение Radius
84 Вызывает NewCircle->RegisterComponent()
85 Возвращает NewCircle
```

<a id="sym-1443372"></a>

## AGizmoActor::AddDefaultBoxComponent

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoActor.cpp, строка 90 · function

```
UGizmoBoxComponent * AGizmoActor::AddDefaultBoxComponent(UWorld * World,AActor * Actor,UGizmoViewContext * GizmoViewContext,const FLinearColor & Color,const FVector & Origin,const FVector & Dimensions)
```

AST · строки 90–107

```
96 Вызывает ensure(GizmoViewContext)
98 Объявляет — UGizmoBoxComponent* NewBox = NewObject<UGizmoBoxComponent>(Actor);
99 Вызывает Actor->AddInstanceComponent(NewBox)
100 Вызывает NewBox->AttachToComponent(Actor->GetRootComponent(), FAttachmentTransformRules::KeepRelativeTransform)
101 Вызывает NewBox->SetGizmoViewContext(GizmoViewContext)
102 Записывает в NewBox->Origin значение Origin
103 Записывает в NewBox->Color значение Color
104 Записывает в NewBox->Dimensions значение Dimensions
105 Вызывает NewBox->RegisterComponent()
106 Возвращает NewBox
```

<a id="sym-1443373"></a>

## AGizmoActor::AddDefaultLineHandleComponent

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoActor.cpp, строка 110 · function

```
UGizmoLineHandleComponent * AGizmoActor::AddDefaultLineHandleComponent(UWorld * World,AActor * Actor,UGizmoViewContext * GizmoViewContext,const FLinearColor & Color,const FVector & HandleNormal,const FVector & LocalDirection,const float Length,const bool bImageScale)
```

AST · строки 110–128

```
115 Вызывает ensure(GizmoViewContext)
117 Объявляет — UGizmoLineHandleComponent* LineHandle = NewObject<UGizmoLineHandleComponent>(Actor);
118 Вызывает Actor->AddInstanceComponent(LineHandle)
119 Вызывает LineHandle->AttachToComponent(Actor->GetRootComponent(), FAttachmentTransformRules::KeepRelativeTransform)
120 Вызывает LineHandle->SetGizmoViewContext(GizmoViewContext)
121 Записывает в LineHandle->Normal значение HandleNormal
122 Записывает в LineHandle->Direction значение LocalDirection
123 Записывает в LineHandle->Length значение Length
124 Записывает в LineHandle->bImageScale значение bImageScale
125 Записывает в LineHandle->Color значение Color
126 Вызывает LineHandle->RegisterComponent()
127 Возвращает LineHandle
```

<a id="sym-1443374"></a>

## GizmoArrowComponentLocals::GetWorldEndpoints

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoArrowComponent.cpp, строка 19 · function

```
bool GizmoArrowComponentLocals::GetWorldEndpoints(bool bIsViewDependent,const SceneViewOrGizmoViewContext * View,const FVector & WorldOrigin,const FVector & Direction,float Gap,float Length,bool bUseWorldAxes,TFunctionRef<FVector (const FVector &)> VectorTransform,FVector & StartPointOut,FVector & EndPointOut,float & PixelToWorldScaleOut)
```

AST · строки 19–59

```
25 Объявляет — FVector ArrowDirection = bUseWorldAxes ? Direction : VectorTransform(Direction);
26 Объявляет — float LengthScale = 1;
28 Если (bIsViewDependent)
31   Объявляет — FVector ViewDirection = View->IsPerspectiveProjection() ? WorldOrigin - View->ViewLocation : View->GetViewDirection();
33   Вызывает ViewDirection.Normalize()
35   Объявляет — bool bFlipped = (FVector::DotProduct(ViewDirection, ArrowDirection) > 0);
36   Записывает в ArrowDirection значение (bFlipped) ? -ArrowDirection : ArrowDirection
39   Объявляет — bool bRenderVisibility = FMath::Abs(FVector::DotProduct(ArrowDirection, ViewDirection)) < ARROW_RENDERVISIBILITY_DOT_THRESHOLD;
42   Если (!bRenderVisibility)
44     Возвращает false
47   Записывает в LengthScale значение UE::GizmoRenderingUtil::CalculateLocalPixelToWorldScale(View, WorldOrigin)
50 Записывает в PixelToWorldScaleOut значение LengthScale
52 Объявляет — double StartDist = LengthScale * Gap;
53 Объявляет — double EndDist = LengthScale * (Gap + Length);
55 Записывает в StartPointOut значение WorldOrigin + StartDist * ArrowDirection
56 Записывает в EndPointOut значение WorldOrigin + EndDist * ArrowDirection
58 Возвращает true
```

<a id="sym-1443375"></a>

## FGizmoArrowComponentSceneProxy::GetTypeHash

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoArrowComponent.cpp, строка 65 · function

```
SIZE_T FGizmoArrowComponentSceneProxy::GetTypeHash() const
```

AST · строки 65–69

```
67 Объявляет — static size_t UniquePointer;
68 Возвращает reinterpret_cast<size_t>(&UniquePointer)
```

<a id="sym-1443376"></a>

## FGizmoArrowComponentSceneProxy::FGizmoArrowComponentSceneProxy

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoArrowComponent.cpp, строка 71 · function

```
FGizmoArrowComponentSceneProxy::FGizmoArrowComponentSceneProxy(const UGizmoArrowComponent * InComponent)
```

AST · строки 71–80

```
72 Инициализирует — : FPrimitiveSceneProxy(InComponent), Color(InComponent->Color), Direction(InComponent->Direction), Gap(InComponent->Gap), Length(InComponent->Length), Thickness(InComponent->Thickness), HoverThicknessMultiplier(InComponent->HoverSizeMultiplier)
79 Пустое тело функции.
```

<a id="sym-1443377"></a>

## FGizmoArrowComponentSceneProxy::GetDynamicMeshElements

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoArrowComponent.cpp, строка 82 · function

```
void FGizmoArrowComponentSceneProxy::GetDynamicMeshElements(const TArray<const FSceneView * > & Views,const FSceneViewFamily & ViewFamily,uint32 VisibilityMap,FMeshElementCollector & Collector) const
```

AST · строки 82–122

```
84 Объявляет — using namespace GizmoArrowComponentLocals;
86 Объявляет — const FMatrix& LocalToWorldMatrix = GetLocalToWorld();
87 Объявляет — FVector Origin = LocalToWorldMatrix.TransformPosition(FVector::ZeroVector);
89 Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
91   Если (VisibilityMap & (1 << ViewIndex))
93     Объявляет — const FSceneView* View = Views[ViewIndex];
94     Объявляет — FPrimitiveDrawInterface* PDI = Collector.GetPDI(ViewIndex);
96     Объявляет — bool bWorldAxis = (bExternalWorldLocalState) ? (*bExternalWorldLocalState) : false;
97     Объявляет — FVector StartPoint, EndPoint;
98     Объявляет — float PixelToWorldScale = 0;
100     Объявляет — bool bIsViewDependent = (bExternalIsViewDependent) ? (*bExternalIsViewDependent) : false;
101     Объявляет — bool bRenderVisibility = GetWorldEndpoints(bIsViewDependent, View, Origin, Direction, Gap, Length, bWorldAxis, [&LocalToWorldMatrix](const FVector& VectorIn) { return FVector{ LocalToWorldMatrix.TransformVector(VectorIn) }; }, StartPoint, EndPoint, PixelToWorldScale);
107     Если (!bRenderVisibility)
109       Переходит к следующей итерации — continue;
112     Объявляет — float UseThickness = (bExternalHoverState != nullptr && *bExternalHoverState == true) ? (HoverThicknessMultiplier * Thickness) : (Thickness);
114     Если (View->IsPerspectiveProjection())
116       Обновляет UseThickness операцией *= с (View->FOV / 90.0f)
119     Вызывает PDI->DrawLine(StartPoint, EndPoint, Color, SDPG_Foreground, UseThickness, 0.0f, true)
```

<a id="sym-1443378"></a>

## FGizmoArrowComponentSceneProxy::GetDynamicMeshElements::__anonc5b10d460102

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoArrowComponent.cpp, строка 103 · function

```
FGizmoArrowComponentSceneProxy::GetDynamicMeshElements::__anonc5b10d460102(const FVector& VectorIn)
```

Лямбда AST · строки 103–105

```
103 Захват лямбды — [&LocalToWorldMatrix]
104 Возвращает FVector{ LocalToWorldMatrix.TransformVector(VectorIn) }
```

<a id="sym-1443379"></a>

## FGizmoArrowComponentSceneProxy::GetViewRelevance

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoArrowComponent.cpp, строка 124 · function

```
FPrimitiveViewRelevance FGizmoArrowComponentSceneProxy::GetViewRelevance(const FSceneView * View) const
```

AST · строки 124–133

```
126 Объявляет — FPrimitiveViewRelevance Result;
127 Записывает в Result.bDrawRelevance значение IsShown(View)
128 Записывает в Result.bDynamicRelevance значение true
129 Записывает в Result.bShadowRelevance значение false
130 Записывает в Result.bEditorPrimitiveRelevance значение UseEditorCompositing(View)
131 Записывает в Result.bRenderCustomDepth значение ShouldRenderCustomDepth()
132 Возвращает Result
```

<a id="sym-1443380"></a>

## FGizmoArrowComponentSceneProxy::CanBeOccluded

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoArrowComponent.cpp, строка 135 · function

```
bool FGizmoArrowComponentSceneProxy::CanBeOccluded() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 135–138

```
137 Возвращает false
```

<a id="sym-1443381"></a>

## FGizmoArrowComponentSceneProxy::GetMemoryFootprint

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoArrowComponent.cpp, строка 140 · function

```
uint32 FGizmoArrowComponentSceneProxy::GetMemoryFootprint(void) const
```

AST · строки 140–140

```
140 Возвращает IntCastChecked<uint32>(sizeof *this + GetAllocatedSize())
```

<a id="sym-1443382"></a>

## FGizmoArrowComponentSceneProxy::GetAllocatedSize

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoArrowComponent.cpp, строка 141 · function

```
SIZE_T FGizmoArrowComponentSceneProxy::GetAllocatedSize(void) const
```

Возвращает результат FPrimitiveSceneProxy::GetAllocatedSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–141

```
141 Возвращает FPrimitiveSceneProxy::GetAllocatedSize()
```

<a id="sym-1443383"></a>

## FGizmoArrowComponentSceneProxy::SetExternalHoverState

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoArrowComponent.cpp, строка 143 · function

```
void FGizmoArrowComponentSceneProxy::SetExternalHoverState(bool * HoverState)
```

Выполняет присваивание bExternalHoverState из HoverState. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 143–146

```
145 Записывает в bExternalHoverState значение HoverState
```

<a id="sym-1443384"></a>

## FGizmoArrowComponentSceneProxy::SetExternalWorldLocalState

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoArrowComponent.cpp, строка 148 · function

```
void FGizmoArrowComponentSceneProxy::SetExternalWorldLocalState(bool * bWorldLocalState)
```

Выполняет присваивание bExternalWorldLocalState из bWorldLocalState. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 148–151

```
150 Записывает в bExternalWorldLocalState значение bWorldLocalState
```

<a id="sym-1443385"></a>

## FGizmoArrowComponentSceneProxy::SetExternalIsViewDependent

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoArrowComponent.cpp, строка 153 · function

```
void FGizmoArrowComponentSceneProxy::SetExternalIsViewDependent(bool * bExternalIsViewDependentIn)
```

Выполняет присваивание bExternalIsViewDependent из bExternalIsViewDependentIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 153–156

```
155 Записывает в bExternalIsViewDependent значение bExternalIsViewDependentIn
```

<a id="sym-1443386"></a>

## UGizmoArrowComponent::CreateSceneProxy

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoArrowComponent.cpp, строка 173 · function

```
FPrimitiveSceneProxy * UGizmoArrowComponent::CreateSceneProxy()
```

AST · строки 173–180

```
175 Объявляет — FGizmoArrowComponentSceneProxy* NewProxy = new FGizmoArrowComponentSceneProxy(this);
176 Вызывает NewProxy->SetExternalHoverState(&bHovering)
177 Вызывает NewProxy->SetExternalWorldLocalState(&bWorld)
178 Вызывает NewProxy->SetExternalIsViewDependent(&bIsViewDependent)
179 Возвращает NewProxy
```

<a id="sym-1443387"></a>

## UGizmoArrowComponent::CalcBounds

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoArrowComponent.cpp, строка 182 · function

```
FBoxSphereBounds UGizmoArrowComponent::CalcBounds(const FTransform & LocalToWorld) const
```

AST · строки 182–185

```
184 Возвращает FBoxSphereBounds(FSphere(FVector::ZeroVector, Gap+Length).TransformBy(LocalToWorld))
```

<a id="sym-1443388"></a>

## UGizmoArrowComponent::LineTraceComponent

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoArrowComponent.cpp, строка 187 · function

```
bool UGizmoArrowComponent::LineTraceComponent(FHitResult & OutHit,const FVector Start,const FVector End,const FCollisionQueryParams & Params)
```

AST · строки 187–218

```
189 Объявляет — using namespace GizmoArrowComponentLocals;
191 Объявляет — const FTransform& Transform = this->GetComponentToWorld();
192 Объявляет — FVector UseOrigin = Transform.TransformPosition(FVector::ZeroVector);
195 Объявляет — FVector StartPoint = FVector::ZeroVector, EndPoint = FVector::ZeroVector;
196 Объявляет — float PixelToWorldScale = 0;
197 Объявляет — bool bRenderVisibility = GetWorldEndpoints(bIsViewDependent, ToRawPtr(GizmoViewContext), UseOrigin, Direction, Gap, Length, bWorld, [&Transform](const FVector& VectorIn) { return Transform.TransformVector(VectorIn); }, StartPoint, EndPoint, PixelToWorldScale);
201 Если (!bRenderVisibility)
203   Возвращает false
206 Объявляет — FVector NearestArrow, NearestLine;
207 Вызывает FMath::SegmentDistToSegmentSafe(StartPoint, EndPoint, Start, End, NearestArrow, NearestLine)
208 Объявляет — double Distance = FVector::Distance(NearestArrow, NearestLine);
209 Если (Distance > PixelHitDistanceThreshold * PixelToWorldScale)
211   Возвращает false
214 Записывает в OutHit.Component значение this
215 Записывает в OutHit.Distance значение static_cast<float>(FVector::Distance(Start, NearestLine))
216 Записывает в OutHit.ImpactPoint значение NearestLine
217 Возвращает true
```

<a id="sym-1443389"></a>

## UGizmoArrowComponent::LineTraceComponent::__anonc5b10d460202

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoArrowComponent.cpp, строка 198 · function

```
UGizmoArrowComponent::LineTraceComponent::__anonc5b10d460202(const FVector& VectorIn)
```

Лямбда AST · строки 198–198

```
198 Захват лямбды — [&Transform]
198 Возвращает Transform.TransformVector(VectorIn)
```

<a id="sym-1443390"></a>

## GizmoBoxComponentLocals::GetBoxDirections

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoBoxComponent.cpp, строка 16 · function

```
void GizmoBoxComponentLocals::GetBoxDirections(bool bIsViewDependent,const SceneViewOrGizmoViewContext * View,const FVector & WorldOrigin,const FVector & DirectionX,const FVector & DirectionY,const FVector & DirectionZ,bool bEnableFlipping,bool bWorldAxis,TFunctionRef<FVector (const FVector &)> VectorTransform,FVector & UseDirectionXOut,FVector & UseDirectionYOut,FVector & UseDirectionZOut,bool & bFlippedXOut,bool & bFlippedYOut,bool & bFlippedZOut)
```

AST · строки 16–48

```
25 Записывает в UseDirectionXOut значение (bWorldAxis) ? DirectionX : VectorTransform(DirectionX)
26 Записывает в UseDirectionYOut значение (bWorldAxis) ? DirectionY : VectorTransform(DirectionY)
27 Записывает в UseDirectionZOut значение (bWorldAxis) ? DirectionZ : VectorTransform(DirectionZ)
28 Записывает в bFlippedXOut значение false
29 Записывает в bFlippedYOut значение false
30 Записывает в bFlippedZOut значение false
32 Если (bIsViewDependent)
35   Объявляет — FVector ViewDirection = View->IsPerspectiveProjection() ? WorldOrigin - View->ViewLocation : View->GetViewDirection();
37   Вызывает ViewDirection.Normalize()
39   Записывает в bFlippedXOut значение (FVector::DotProduct(ViewDirection, UseDirectionXOut) > 0)
40   Записывает в UseDirectionXOut значение (bEnableFlipping && bFlippedXOut) ? -UseDirectionXOut : UseDirectionXOut
42   Записывает в bFlippedYOut значение (FVector::DotProduct(ViewDirection, UseDirectionYOut) > 0)
43   Записывает в UseDirectionYOut значение (bEnableFlipping && bFlippedYOut) ? -UseDirectionYOut : UseDirectionYOut
45   Записывает в bFlippedZOut значение (FVector::DotProduct(ViewDirection, UseDirectionZOut) > 0)
46   Записывает в UseDirectionZOut значение (bEnableFlipping && bFlippedZOut) ? -UseDirectionZOut : UseDirectionZOut
```

<a id="sym-1443391"></a>

## FGizmoBoxComponentSceneProxy::GetTypeHash

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoBoxComponent.cpp, строка 56 · function

```
SIZE_T FGizmoBoxComponentSceneProxy::GetTypeHash() const
```

AST · строки 56–60

```
58 Объявляет — static size_t UniquePointer;
59 Возвращает reinterpret_cast<size_t>(&UniquePointer)
```

<a id="sym-1443392"></a>

## FGizmoBoxComponentSceneProxy::FGizmoBoxComponentSceneProxy

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoBoxComponent.cpp, строка 62 · function

```
FGizmoBoxComponentSceneProxy::FGizmoBoxComponentSceneProxy(const UGizmoBoxComponent * InComponent)
```

AST · строки 62–75

```
63 Инициализирует — : FPrimitiveSceneProxy(InComponent), Color(InComponent->Color), LocalCenter(InComponent->Origin), DirectionX(InComponent->Rotation*FVector(1,0,0)), DirectionY(InComponent->Rotation*FVector(0,1,0)), DirectionZ(InComponent->Rotation*FVector(0,0,1)), Dimensions(InComponent->Dimensions), Thickness(InComponent->LineThickness), HoverThicknessMultiplier(InComponent->HoverSizeMultiplier), bEnableFlipping(InComponent->bEnableAxisFlip), bRemoveHiddenLines(InComponent->bRemoveHiddenLines)
74 Пустое тело функции.
```

<a id="sym-1443393"></a>

## FGizmoBoxComponentSceneProxy::GetDynamicMeshElements

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoBoxComponent.cpp, строка 77 · function

```
void FGizmoBoxComponentSceneProxy::GetDynamicMeshElements(const TArray<const FSceneView * > & Views,const FSceneViewFamily & ViewFamily,uint32 VisibilityMap,FMeshElementCollector & Collector) const
```

AST · строки 77–190

```
79 Объявляет — using namespace GizmoBoxComponentLocals;
81 Объявляет — const FMatrix& LocalToWorldMatrix = GetLocalToWorld();
82 Объявляет — FVector WorldOrigin = LocalToWorldMatrix.TransformPosition(FVector::ZeroVector);
84 Объявляет — FVector Points[8];
85 Объявляет — static const int Lines[12][2] = { {0,1}, {1,2}, {2,3}, {3,0}, {4,5}, {5,6}, {6,7}, {7,4}, {0,4}, {1,5}, {2,6}, {3,7} };
91 Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
93   Если (VisibilityMap & (1 << ViewIndex))
95     Объявляет — const FSceneView* View = Views[ViewIndex];
96     Объявляет — FPrimitiveDrawInterface* PDI = Collector.GetPDI(ViewIndex);
97     Объявляет — bool bIsOrtho = !View->IsPerspectiveProjection();
99     Объявляет — bool bWorldAxis = (bExternalWorldLocalState) ? (*bExternalWorldLocalState) : false;
101     Объявляет — FVector UseDirectionX, UseDirectionY, UseDirectionZ;
102     Объявляет — bool bFlippedX = false;
103     Объявляет — bool bFlippedY = false;
104     Объявляет — bool bFlippedZ = false;
106     Объявляет — bool bIsViewDependent = (bExternalIsViewDependent) ? (*bExternalIsViewDependent) : false;
107     Вызывает GetBoxDirections(bIsViewDependent, View, WorldOrigin, DirectionX, DirectionY, DirectionZ, bEnableFlipping, bWorldAxis, [&LocalToWorldMatrix](const FVector& VectorIn) { return FVector{ LocalToWorldMatrix.TransformVector(VectorIn) }; }, UseDirectionX, UseDirectionY, UseDirectionZ, bFlippedX, bFlippedY, bFlippedZ)
112     Объявляет — FVector UseCenter( (bFlippedX) ? -LocalCenter.X : LocalCenter.X, (bFlippedY) ? -LocalCenter.Y : LocalCenter.Y, (bFlippedZ) ? -LocalCenter.Z : LocalCenter.Z );
118     Объявляет — float LengthScale = 1;
119     Если (bIsViewDependent)
121       Записывает в LengthScale значение UE::GizmoRenderingUtil::CalculateLocalPixelToWorldScale(View, WorldOrigin)
124     Объявляет — FVector WorldCenter = WorldOrigin + LengthScale * LocalCenter.X * UseDirectionX + LengthScale * LocalCenter.Y * UseDirectionY + LengthScale * LocalCenter.Z * UseDirectionZ;
130     Объявляет — float UseThickness = (bExternalHoverState != nullptr && *bExternalHoverState == true) ? (HoverThicknessMultiplier * Thickness) : (Thickness);
132     Если (!bIsOrtho)
134       Обновляет UseThickness операцией *= с (View->FOV / 90.0f)
137     Объявляет — double DimensionX = LengthScale * Dimensions.X * 0.5f;
138     Объявляет — double DimensionY = LengthScale * Dimensions.Y * 0.5f;
139     Объявляет — double DimensionZ = LengthScale * Dimensions.Z * 0.5f;
141     Записывает в Points[0] значение - DimensionX*UseDirectionX - DimensionY*UseDirectionY - DimensionZ*UseDirectionZ
142     Записывает в Points[1] значение + DimensionX*UseDirectionX - DimensionY*UseDirectionY - DimensionZ*UseDirectionZ
143     Записывает в Points[2] значение + DimensionX*UseDirectionX + DimensionY*UseDirectionY - DimensionZ*UseDirectionZ
144     Записывает в Points[3] значение - DimensionX*UseDirectionX + DimensionY*UseDirectionY - DimensionZ*UseDirectionZ
146     Записывает в Points[4] значение - DimensionX*UseDirectionX - DimensionY*UseDirectionY + DimensionZ*UseDirectionZ
147     Записывает в Points[5] значение + DimensionX*UseDirectionX - DimensionY*UseDirectionY + DimensionZ*UseDirectionZ
148     Записывает в Points[6] значение + DimensionX*UseDirectionX + DimensionY*UseDirectionY + DimensionZ*UseDirectionZ
149     Записывает в Points[7] значение - DimensionX*UseDirectionX + DimensionY*UseDirectionY + DimensionZ*UseDirectionZ
151     Если (bRemoveHiddenLines)
153       Объявляет — FVector ViewDirection = View->IsPerspectiveProjection() ? WorldOrigin - View->ViewLocation : View->GetViewDirection();
157       Объявляет — double MaxDot = -999999.;
158       Объявляет — int MaxDotIndex = -1;
159       Цикл — for (int j = 0; j < 8; ++j)
161         Объявляет — double Dot = FVector::DotProduct(Points[j], ViewDirection);
162         Если (Dot > MaxDot)
164           Записывает в MaxDot значение Dot
165           Записывает в MaxDotIndex значение j
167         Обновляет Points[j] операцией += с WorldCenter
169       Цикл — for (int j = 0; j < 12; ++j)
171         Если (Lines[j][0] != MaxDotIndex && Lines[j][1] != MaxDotIndex)
173           Вызывает PDI->DrawLine(Points[Lines[j][0]], Points[Lines[j][1]], Color, SDPG_Foreground, UseThickness, 0.0f, true)
177     Иначе
179       Цикл — for (int j = 0; j < 8; ++j)
181         Обновляет Points[j] операцией += с WorldCenter
183       Цикл — for (int j = 0; j < 12; ++j)
185         Вызывает PDI->DrawLine(Points[Lines[j][0]], Points[Lines[j][1]], Color, SDPG_Foreground, UseThickness, 0.0f, true)
```

<a id="sym-1443394"></a>

## FGizmoBoxComponentSceneProxy::GetDynamicMeshElements::__anon2f3d14240102

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoBoxComponent.cpp, строка 108 · function

```
FGizmoBoxComponentSceneProxy::GetDynamicMeshElements::__anon2f3d14240102(const FVector& VectorIn)
```

Лямбда AST · строки 108–110

```
108 Захват лямбды — [&LocalToWorldMatrix]
109 Возвращает FVector{ LocalToWorldMatrix.TransformVector(VectorIn) }
```

<a id="sym-1443395"></a>

## FGizmoBoxComponentSceneProxy::GetViewRelevance

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoBoxComponent.cpp, строка 192 · function

```
FPrimitiveViewRelevance FGizmoBoxComponentSceneProxy::GetViewRelevance(const FSceneView * View) const
```

AST · строки 192–202

```
194 Объявляет — FPrimitiveViewRelevance Result;
195 Записывает в Result.bDrawRelevance значение IsShown(View)
196 Записывает в Result.bDynamicRelevance значение true
197 Записывает в Result.bShadowRelevance значение false
198 Записывает в Result.bEditorPrimitiveRelevance значение UseEditorCompositing(View)
199 Записывает в Result.bRenderCustomDepth значение ShouldRenderCustomDepth()
201 Возвращает Result
```

<a id="sym-1443396"></a>

## FGizmoBoxComponentSceneProxy::CanBeOccluded

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoBoxComponent.cpp, строка 204 · function

```
bool FGizmoBoxComponentSceneProxy::CanBeOccluded() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 204–207

```
206 Возвращает false
```

<a id="sym-1443397"></a>

## FGizmoBoxComponentSceneProxy::GetMemoryFootprint

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoBoxComponent.cpp, строка 209 · function

```
uint32 FGizmoBoxComponentSceneProxy::GetMemoryFootprint(void) const
```

AST · строки 209–209

```
209 Возвращает IntCastChecked<uint32>(sizeof *this + GetAllocatedSize())
```

<a id="sym-1443398"></a>

## FGizmoBoxComponentSceneProxy::GetAllocatedSize

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoBoxComponent.cpp, строка 210 · function

```
SIZE_T FGizmoBoxComponentSceneProxy::GetAllocatedSize(void) const
```

Возвращает результат FPrimitiveSceneProxy::GetAllocatedSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 210–210

```
210 Возвращает FPrimitiveSceneProxy::GetAllocatedSize()
```

<a id="sym-1443399"></a>

## FGizmoBoxComponentSceneProxy::SetExternalHoverState

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoBoxComponent.cpp, строка 212 · function

```
void FGizmoBoxComponentSceneProxy::SetExternalHoverState(bool * HoverState)
```

Выполняет присваивание bExternalHoverState из HoverState. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 212–215

```
214 Записывает в bExternalHoverState значение HoverState
```

<a id="sym-1443400"></a>

## FGizmoBoxComponentSceneProxy::SetExternalWorldLocalState

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoBoxComponent.cpp, строка 217 · function

```
void FGizmoBoxComponentSceneProxy::SetExternalWorldLocalState(bool * bWorldLocalState)
```

Выполняет присваивание bExternalWorldLocalState из bWorldLocalState. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 217–220

```
219 Записывает в bExternalWorldLocalState значение bWorldLocalState
```

<a id="sym-1443401"></a>

## FGizmoBoxComponentSceneProxy::SetExternalIsViewDependent

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoBoxComponent.cpp, строка 222 · function

```
void FGizmoBoxComponentSceneProxy::SetExternalIsViewDependent(bool * bExternalIsViewDependentIn)
```

Выполняет присваивание bExternalIsViewDependent из bExternalIsViewDependentIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 222–225

```
224 Записывает в bExternalIsViewDependent значение bExternalIsViewDependentIn
```

<a id="sym-1443402"></a>

## UGizmoBoxComponent::CreateSceneProxy

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoBoxComponent.cpp, строка 245 · function

```
FPrimitiveSceneProxy * UGizmoBoxComponent::CreateSceneProxy()
```

AST · строки 245–252

```
247 Объявляет — FGizmoBoxComponentSceneProxy* NewProxy = new FGizmoBoxComponentSceneProxy(this);
248 Вызывает NewProxy->SetExternalHoverState(&bHovering)
249 Вызывает NewProxy->SetExternalWorldLocalState(&bWorld)
250 Вызывает NewProxy->SetExternalIsViewDependent(&bIsViewDependent)
251 Возвращает NewProxy
```

<a id="sym-1443403"></a>

## UGizmoBoxComponent::CalcBounds

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoBoxComponent.cpp, строка 254 · function

```
FBoxSphereBounds UGizmoBoxComponent::CalcBounds(const FTransform & LocalToWorld) const
```

AST · строки 254–257

```
256 Возвращает FBoxSphereBounds(FSphere(Origin, Dimensions.Size()).TransformBy(LocalToWorld))
```

<a id="sym-1443404"></a>

## UGizmoBoxComponent::LineTraceComponent

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoBoxComponent.cpp, строка 259 · function

```
bool UGizmoBoxComponent::LineTraceComponent(FHitResult & OutHit,const FVector Start,const FVector End,const FCollisionQueryParams & Params)
```

AST · строки 259–338

```
261 Объявляет — using namespace GizmoBoxComponentLocals;
263 Объявляет — const FTransform& Transform = this->GetComponentToWorld();
264 Объявляет — FTransform TransformToUse = Transform;
265 Если (bWorld)
267   Вызывает TransformToUse.SetRotation(FQuat::Identity)
271 Объявляет — FVector StartLocal = TransformToUse.InverseTransformPosition(Start);
272 Объявляет — FVector EndLocal = TransformToUse.InverseTransformPosition(End);
275 Объявляет — FQuat InvBoxRotation = Rotation.Inverse();
276 Записывает в StartLocal значение InvBoxRotation * StartLocal
277 Записывает в EndLocal значение InvBoxRotation * EndLocal
279 Объявляет — bool bFlippedX = false;
280 Объявляет — bool bFlippedY = false;
281 Объявляет — bool bFlippedZ = false;
283 Объявляет — FVector WorldOrigin;
284 Если (bIsViewDependent)
291   Записывает в WorldOrigin значение Transform.TransformPosition(FVector::ZeroVector)
293   Объявляет — FVector UseDirectionX, UseDirectionY, UseDirectionZ;
294   Вызывает GetBoxDirections(bIsViewDependent, ToRawPtr(GizmoViewContext), WorldOrigin, Rotation * FVector(1, 0, 0), // DirectionX Rotation * FVector(0, 1, 0), // DirectionY Rotation * FVector(0, 0, 1), // DirectionZ bEnableAxisFlip, bWorld, [&Transform](const FVector& VectorIn) { return Transform.TransformVector(VectorIn); }, UseDirectionX, UseDirectionY, UseDirectionZ, bFlippedX, bFlippedY, bFlippedZ)
304 Объявляет — FVector UseCenter( (bEnableAxisFlip && bFlippedX) ? -Origin.X : Origin.X, (bEnableAxisFlip && bFlippedY) ? -Origin.Y : Origin.Y, (bEnableAxisFlip && bFlippedZ) ? -Origin.Z : Origin.Z );
310 Объявляет — float DynamicPixelToWorldScale = 1;
312 Если (bIsViewDependent)
314   Записывает в DynamicPixelToWorldScale значение UE::GizmoRenderingUtil::CalculateLocalPixelToWorldScale( GizmoViewContext, WorldOrigin)
318 Обновляет UseCenter операцией *= с DynamicPixelToWorldScale
320 Объявляет — FVector ScaledDims = DynamicPixelToWorldScale * Dimensions;
321 Объявляет — FBox Box(UseCenter - 0.5f * ScaledDims, UseCenter + 0.5f * ScaledDims);
323 Объявляет — FVector Extent(SMALL_NUMBER, SMALL_NUMBER, SMALL_NUMBER);
324 Объявляет — FVector HitLocal, NormalLocal;
324 Объявляет — float HitTime;
325 Если (FMath::LineExtentBoxIntersection(Box, StartLocal, EndLocal, Extent, HitLocal, NormalLocal, HitTime) == false)
327   Возвращает false
330 Объявляет — FVector HitWorld = TransformToUse.TransformPosition(Rotation * HitLocal);
332 Записывает в OutHit.Component значение this
333 Записывает в OutHit.ImpactPoint значение HitWorld
334 Записывает в OutHit.Distance значение static_cast<float>(FVector::Distance(Start, HitWorld))
337 Возвращает true
```

<a id="sym-1443405"></a>

## UGizmoBoxComponent::LineTraceComponent::__anon2f3d14240202

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoBoxComponent.cpp, строка 300 · function

```
UGizmoBoxComponent::LineTraceComponent::__anon2f3d14240202(const FVector& VectorIn)
```

Лямбда AST · строки 300–300

```
300 Захват лямбды — [&Transform]
300 Возвращает Transform.TransformVector(VectorIn)
```

<a id="sym-1443406"></a>

## UGizmoBoxComponent::GetUsedMaterials

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoBoxComponent.cpp, строка 340 · function

```
void UGizmoBoxComponent::GetUsedMaterials(TArray<UMaterialInterface * > & OutMaterials,bool bGetDebugMaterials) const
```

AST · строки 340–343

```
341 Пустое тело функции.
```

<a id="sym-1443407"></a>

## GizmoCircleComponentLocals::GetVisibility

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoCircleComponent.cpp, строка 19 · function

```
void GizmoCircleComponentLocals::GetVisibility(const SceneViewOrGizmoViewContext * View,const FVector & ViewDirection,const FVector & GizmoPlaneWorldNormal,const FVector & WorldOrigin,bool & bRenderVisibilityOut,bool & bIsViewPlaneParallelOut)
```

AST · строки 19–27

```
23 Объявляет — FVector ViewPlaneDirection = View->GetViewDirection();
25 Записывает в bRenderVisibilityOut значение FMath::Abs(ViewDirection.Dot(GizmoPlaneWorldNormal)) >= RENDER_VISIBILITY_DOT_THRESHOLD
26 Записывает в bIsViewPlaneParallelOut значение FMath::Abs(ViewPlaneDirection.Dot(GizmoPlaneWorldNormal)) >= VIEW_PLANE_PARALLEL_DOT_THRESHOLD
```

<a id="sym-1443408"></a>

## FGizmoCircleComponentSceneProxy::GetTypeHash

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoCircleComponent.cpp, строка 34 · function

```
SIZE_T FGizmoCircleComponentSceneProxy::GetTypeHash() const
```

AST · строки 34–38

```
36 Объявляет — static size_t UniquePointer;
37 Возвращает reinterpret_cast<size_t>(&UniquePointer)
```

<a id="sym-1443409"></a>

## FGizmoCircleComponentSceneProxy::FGizmoCircleComponentSceneProxy

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoCircleComponent.cpp, строка 40 · function

```
FGizmoCircleComponentSceneProxy::FGizmoCircleComponentSceneProxy(const UGizmoCircleComponent * InComponent)
```

AST · строки 40–51

```
41 Инициализирует — : FPrimitiveSceneProxy(InComponent), Color(InComponent->Color), Normal(InComponent->Normal), Radius(InComponent->Radius), Thickness(InComponent->Thickness), NumSides(InComponent->NumSides), bViewAligned(InComponent->bViewAligned), bDrawFullCircle(InComponent->bDrawFullCircle), HoverThicknessMultiplier(InComponent->HoverSizeMultiplier)
50 Пустое тело функции.
```

<a id="sym-1443410"></a>

## FGizmoCircleComponentSceneProxy::GetDynamicMeshElements

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoCircleComponent.cpp, строка 53 · function

```
void FGizmoCircleComponentSceneProxy::GetDynamicMeshElements(const TArray<const FSceneView * > & Views,const FSceneViewFamily & ViewFamily,uint32 VisibilityMap,FMeshElementCollector & Collector) const
```

AST · строки 53–179

```
55 Объявляет — using namespace GizmoCircleComponentLocals;
57 Объявляет — const FMatrix& LocalToWorldMatrix = GetLocalToWorld();
58 Объявляет — FVector Origin = LocalToWorldMatrix.TransformPosition(FVector::ZeroVector);
59 Объявляет — FVector PlaneX, PlaneY;
60 Вызывает GizmoMath::MakeNormalPlaneBasis(Normal, PlaneX, PlaneY)
62 Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
64   Если (VisibilityMap & (1 << ViewIndex))
66     Объявляет — const FSceneView* View = Views[ViewIndex];
67     Объявляет — FPrimitiveDrawInterface* PDI = Collector.GetPDI(ViewIndex);
68     Объявляет — bool bIsOrtho = !View->IsPerspectiveProjection();
69     Объявляет — FVector ViewVector = View->GetViewDirection();
71     Объявляет — float LengthScale = 1;
72     Объявляет — bool bIsViewDependent = (bExternalIsViewDependent) ? (*bExternalIsViewDependent) : false;
73     Если (bIsViewDependent)
75       Записывает в LengthScale значение UE::GizmoRenderingUtil::CalculateLocalPixelToWorldScale(View, Origin)
78     Объявляет — double UseRadius = LengthScale * Radius;
80     Объявляет — FLinearColor BackColor = FLinearColor(0.5f, 0.5f, 0.5f);
81     Объявляет — float BackThickness = 0.5f;
82     Объявляет — float UseThickness = (bExternalHoverState != nullptr && *bExternalHoverState == true) ? (HoverThicknessMultiplier * Thickness) : (Thickness);
84     Если (!bIsOrtho)
86       Обновляет UseThickness операцией *= с (View->FOV / 90.0f)
87       Обновляет BackThickness операцией *= с (View->FOV / 90.0f)
90     Если (bDrawFullCircle)
92       Записывает в BackThickness значение UseThickness
93       Записывает в BackColor значение Color
96     Объявляет — const float AngleDelta = 2.0f * PI / NumSides;
98     Если (bViewAligned)
100       Объявляет — FVector WorldOrigin = LocalToWorldMatrix.TransformPosition(FVector::ZeroVector);
101       Обновляет WorldOrigin операцией += с 0.001 * ViewVector
102       Объявляет — FVector WorldPlaneX, WorldPlaneY;
103       Вызывает GizmoMath::MakeNormalPlaneBasis(ViewVector, WorldPlaneX, WorldPlaneY)
105       Объявляет — FVector LastVertex = WorldOrigin + WorldPlaneX * UseRadius;
106       Цикл — for (int32 SideIndex = 0; SideIndex < NumSides; SideIndex++)
108         Объявляет — float DeltaX = FMath::Cos(AngleDelta * (SideIndex + 1));
109         Объявляет — float DeltaY = FMath::Sin(AngleDelta * (SideIndex + 1));
110         Объявляет — const FVector DeltaVector = WorldPlaneX * DeltaX + WorldPlaneY * DeltaY;
111         Объявляет — const FVector Vertex = WorldOrigin + UseRadius * DeltaVector;
112         Вызывает PDI->DrawLine(LastVertex, Vertex, Color, SDPG_Foreground, UseThickness, 0.0f, true)
113         Записывает в LastVertex значение Vertex
116     Иначе
118       Объявляет — FVector WorldOrigin = LocalToWorldMatrix.TransformPosition(FVector::ZeroVector);
119       Объявляет — bool bWorldAxis = (bExternalWorldLocalState) ? (*bExternalWorldLocalState) : false;
120       Объявляет — FVector WorldPlaneX = (bWorldAxis) ? PlaneX : FVector{ LocalToWorldMatrix.TransformVector(PlaneX) };
121       Объявляет — FVector WorldPlaneY = (bWorldAxis) ? PlaneY : FVector{ LocalToWorldMatrix.TransformVector(PlaneY) };
123       Объявляет — FVector PlaneWorldNormal = (bWorldAxis) ? Normal : FVector{ LocalToWorldMatrix.TransformVector(Normal) };
126       Объявляет — FVector GizmoViewDirection = (bIsOrtho) ? (View->GetViewDirection()) : (Origin - View->ViewLocation);
128       Вызывает GizmoViewDirection.Normalize()
130       Объявляет — bool bRenderVisibility = true;
131       Объявляет — bool bIsViewPlaneParallel = false;
132       Если (bIsViewDependent)
134         Вызывает GetVisibility(View, GizmoViewDirection, PlaneWorldNormal, WorldOrigin, bRenderVisibility, bIsViewPlaneParallel)
137       Если (bRenderVisibility)
139         Если (bIsViewPlaneParallel)
141           Объявляет — FVector LastVertex = WorldOrigin + WorldPlaneX * UseRadius;
142           Цикл — for (int32 SideIndex = 0; SideIndex < NumSides; SideIndex++)
144             Объявляет — float DeltaX = FMath::Cos(AngleDelta * (SideIndex + 1));
145             Объявляет — float DeltaY = FMath::Sin(AngleDelta * (SideIndex + 1));
146             Объявляет — const FVector DeltaVector = WorldPlaneX * DeltaX + WorldPlaneY * DeltaY;
147             Объявляет — const FVector Vertex = WorldOrigin + UseRadius * DeltaVector;
148             Вызывает PDI->DrawLine(LastVertex, Vertex, Color, SDPG_Foreground, UseThickness, 0.0f, true)
149             Записывает в LastVertex значение Vertex
152         Иначе
154           Объявляет — FVector LastVertex = WorldOrigin + WorldPlaneX * UseRadius;
155           Объявляет — bool bLastVisible = FVector::DotProduct(WorldPlaneX, GizmoViewDirection) < 0;
156           Цикл — for (int32 SideIndex = 0; SideIndex < NumSides; SideIndex++)
158             Объявляет — float DeltaX = FMath::Cos(AngleDelta * (SideIndex + 1));
159             Объявляет — float DeltaY = FMath::Sin(AngleDelta * (SideIndex + 1));
160             Объявляет — const FVector DeltaVector = WorldPlaneX * DeltaX + WorldPlaneY * DeltaY;
161             Объявляет — const FVector Vertex = WorldOrigin + UseRadius * DeltaVector;
162             Объявляет — bool bVertexVisible = FVector::DotProduct(DeltaVector, GizmoViewDirection) < 0;
163             Если (bLastVisible && bVertexVisible)
165               Вызывает PDI->DrawLine(LastVertex, Vertex, Color, SDPG_Foreground, UseThickness, 0.0f, true)
167             Иначе
169               Вызывает PDI->DrawLine(LastVertex, Vertex, BackColor, SDPG_Foreground, BackThickness, 0.0f, true)
171             Записывает в bLastVisible значение bVertexVisible
172             Записывает в LastVertex значение Vertex
```

<a id="sym-1443411"></a>

## FGizmoCircleComponentSceneProxy::GetViewRelevance

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoCircleComponent.cpp, строка 181 · function

```
FPrimitiveViewRelevance FGizmoCircleComponentSceneProxy::GetViewRelevance(const FSceneView * View) const
```

AST · строки 181–190

```
183 Объявляет — FPrimitiveViewRelevance Result;
184 Записывает в Result.bDrawRelevance значение IsShown(View)
185 Записывает в Result.bDynamicRelevance значение true
186 Записывает в Result.bShadowRelevance значение false
187 Записывает в Result.bEditorPrimitiveRelevance значение UseEditorCompositing(View)
188 Записывает в Result.bRenderCustomDepth значение ShouldRenderCustomDepth()
189 Возвращает Result
```

<a id="sym-1443412"></a>

## FGizmoCircleComponentSceneProxy::CanBeOccluded

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoCircleComponent.cpp, строка 192 · function

```
bool FGizmoCircleComponentSceneProxy::CanBeOccluded() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 192–195

```
194 Возвращает false
```

<a id="sym-1443413"></a>

## FGizmoCircleComponentSceneProxy::GetMemoryFootprint

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoCircleComponent.cpp, строка 197 · function

```
uint32 FGizmoCircleComponentSceneProxy::GetMemoryFootprint(void) const
```

AST · строки 197–197

```
197 Возвращает IntCastChecked<uint32>(sizeof *this + GetAllocatedSize())
```

<a id="sym-1443414"></a>

## FGizmoCircleComponentSceneProxy::GetAllocatedSize

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoCircleComponent.cpp, строка 198 · function

```
SIZE_T FGizmoCircleComponentSceneProxy::GetAllocatedSize(void) const
```

Возвращает результат FPrimitiveSceneProxy::GetAllocatedSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 198–198

```
198 Возвращает FPrimitiveSceneProxy::GetAllocatedSize()
```

<a id="sym-1443415"></a>

## FGizmoCircleComponentSceneProxy::SetExternalHoverState

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoCircleComponent.cpp, строка 200 · function

```
void FGizmoCircleComponentSceneProxy::SetExternalHoverState(bool * HoverState)
```

Выполняет присваивание bExternalHoverState из HoverState. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 200–203

```
202 Записывает в bExternalHoverState значение HoverState
```

<a id="sym-1443416"></a>

## FGizmoCircleComponentSceneProxy::SetExternalWorldLocalState

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoCircleComponent.cpp, строка 205 · function

```
void FGizmoCircleComponentSceneProxy::SetExternalWorldLocalState(bool * bWorldLocalState)
```

Выполняет присваивание bExternalWorldLocalState из bWorldLocalState. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 205–208

```
207 Записывает в bExternalWorldLocalState значение bWorldLocalState
```

<a id="sym-1443417"></a>

## FGizmoCircleComponentSceneProxy::SetExternalIsViewDependent

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoCircleComponent.cpp, строка 210 · function

```
void FGizmoCircleComponentSceneProxy::SetExternalIsViewDependent(bool * bExternalIsViewDependentIn)
```

Выполняет присваивание bExternalIsViewDependent из bExternalIsViewDependentIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 210–213

```
212 Записывает в bExternalIsViewDependent значение bExternalIsViewDependentIn
```

<a id="sym-1443418"></a>

## UGizmoCircleComponent::CreateSceneProxy

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoCircleComponent.cpp, строка 234 · function

```
FPrimitiveSceneProxy * UGizmoCircleComponent::CreateSceneProxy()
```

AST · строки 234–241

```
236 Объявляет — FGizmoCircleComponentSceneProxy* NewProxy = new FGizmoCircleComponentSceneProxy(this);
237 Вызывает NewProxy->SetExternalHoverState(&bHovering)
238 Вызывает NewProxy->SetExternalWorldLocalState(&bWorld)
239 Вызывает NewProxy->SetExternalIsViewDependent(&bIsViewDependent)
240 Возвращает NewProxy
```

<a id="sym-1443419"></a>

## UGizmoCircleComponent::CalcBounds

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoCircleComponent.cpp, строка 243 · function

```
FBoxSphereBounds UGizmoCircleComponent::CalcBounds(const FTransform & LocalToWorld) const
```

AST · строки 243–246

```
245 Возвращает FBoxSphereBounds(FSphere(FVector::ZeroVector, Radius).TransformBy(LocalToWorld))
```

<a id="sym-1443420"></a>

## UGizmoCircleComponent::LineTraceComponent

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoCircleComponent.cpp, строка 248 · function

```
bool UGizmoCircleComponent::LineTraceComponent(FHitResult & OutHit,const FVector Start,const FVector End,const FCollisionQueryParams & Params)
```

AST · строки 248–324

```
250 Объявляет — using namespace GizmoCircleComponentLocals;
252 Объявляет — const FTransform& Transform = this->GetComponentToWorld();
253 Объявляет — FVector WorldOrigin = Transform.TransformPosition(FVector::ZeroVector);
254 Объявляет — FVector WorldNormal = (bWorld) ? Normal : Transform.TransformVector(Normal);
256 Объявляет — bool bRenderVisibility = true;
257 Объявляет — bool bCircleIsViewPlaneParallel = false;
258 Объявляет — float PixelToWorldScale = 1;
259 Если (bIsViewDependent)
261   Объявляет — FVector ViewDirection = GizmoViewContext->IsPerspectiveProjection() ? (WorldOrigin - GizmoViewContext->ViewLocation) : GizmoViewContext->GetViewDirection();
263   Вызывает ViewDirection.Normalize()
265   Вызывает GetVisibility(ToRawPtr(GizmoViewContext), ViewDirection, WorldNormal, WorldOrigin, bRenderVisibility, bCircleIsViewPlaneParallel)
267   Если (!bRenderVisibility)
269     Возвращает false
272   Записывает в PixelToWorldScale значение UE::GizmoRenderingUtil::CalculateLocalPixelToWorldScale(GizmoViewContext, WorldOrigin)
275 Объявляет — float LengthScale = PixelToWorldScale;
276 Объявляет — float UseRadius = LengthScale * Radius;
279 Объявляет — FRay Ray(Start, End - Start, false);
283 Объявляет — bool bIntersects;
284 Объявляет — FVector HitPos;
285 Вызывает GizmoMath::RayPlaneIntersectionPoint(WorldOrigin, WorldNormal, Ray.Origin, Ray.Direction, bIntersects, HitPos)
286 Если (!bIntersects || Ray.GetParameter(HitPos) > Ray.GetParameter(End))
288   Возвращает false
291 Объявляет — FVector NearestCircle;
292 Вызывает GizmoMath::ClosetPointOnCircle(HitPos, WorldOrigin, WorldNormal, UseRadius, NearestCircle)
294 Объявляет — FVector NearestRay = Ray.ClosestPoint(NearestCircle);
296 Объявляет — double Distance = FVector::Distance(NearestCircle, NearestRay);
297 Если (Distance > PixelHitDistanceThreshold * PixelToWorldScale)
299   Возвращает false
303 Если (bOnlyAllowFrontFacingHits && bCircleIsViewPlaneParallel == false)
305   Объявляет — bool bSphereIntersects = false;
306   Объявляет — FVector SphereHitPoint;
307   Объявляет — FVector RayToCirclePointDirection = (NearestCircle - Ray.Origin);
308   Вызывает RayToCirclePointDirection.Normalize()
309   Вызывает GizmoMath::RaySphereIntersection( WorldOrigin, UseRadius, Ray.Origin, RayToCirclePointDirection, bSphereIntersects, SphereHitPoint)
311   Если (bSphereIntersects)
313     Если (FVector::DistSquared(SphereHitPoint, NearestCircle) > UseRadius*0.1f)
315       Возвращает false
320 Записывает в OutHit.Component значение this
321 Записывает в OutHit.Distance значение static_cast<float>(FVector::Distance(Start, NearestRay))
322 Записывает в OutHit.ImpactPoint значение NearestRay
323 Возвращает true
```

<a id="sym-1443421"></a>

## DrawThickArc

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementArc.cpp, строка 15 · function

```
void DrawThickArc(FPrimitiveDrawInterface * PDI,const FVector & InCenter,const FVector & InAxis0,const FVector & InAxis1,double InOuterRadius,double InInnerRadius,const double InStartAngle,const double InEndAngle,const int32 InNumSegments,const FMaterialRenderProxy * MaterialRenderProxy,const FColor & InColor,const FColor & InLineColor,const double InLineThickness=0.0)
```

AST · строки 15–134

```
21 Если (InColor.A == 0)
23   Завершает вызов без значения
27 Объявляет — const float LineDepthBias = 1.0f + InLineThickness;
31 Объявляет — const double ArcAngleRange = InEndAngle - InStartAngle;
32 Если (!FMath::IsFinite(ArcAngleRange) || ArcAngleRange <= 0.0)
34   Завершает вызов без значения
39 Объявляет — const int32 MaxNumPoints = FMath::Max(InNumSegments, 1) * 4 + 1;
40 Объявляет — const int32 NumPoints = static_cast<int32>(FMath::Clamp( InNumSegments * ArcAngleRange / (UE_DOUBLE_PI / 2.0), 0.0, static_cast<double>(MaxNumPoints - 1))) + 1;
43 Объявляет — FColor TriangleColor = InColor;
45 Объявляет — const FVector3f Axis1f = static_cast<FVector3f>(InAxis1);
46 Объявляет — const FVector3f Axis0f = static_cast<FVector3f>(InAxis0);
49 Объявляет — const FVector ZAxis = InAxis0 ^ InAxis1;
50 Объявляет — const FVector3f ZAxisf = Axis0f ^ Axis1f;
51 Объявляет — FVector LastWorldVertex;
55 Объявляет — const bool bDrawEndLines = NumPoints <= (InNumSegments * 4);
57 Объявляет — TArray<FDynamicMeshVertex> Vertices;
58 Вызывает Vertices.Reserve((NumPoints * 2) + 2)
60 Объявляет — FDynamicMeshBuilder MeshBuilder(PDI->View->GetFeatureLevel());
62 Цикл — for (int32 RadiusIndex = 0; RadiusIndex < 2; ++RadiusIndex)
64   Объявляет — double Radius = (RadiusIndex == 0) ? InOuterRadius : InInnerRadius;
65   Объявляет — double TCRadius = Radius / InOuterRadius;
67   Цикл — for (int32 VertexIndex = 0; VertexIndex <= NumPoints; VertexIndex++)
69     Объявляет — double Percent = VertexIndex / static_cast<double>(NumPoints);
70     Объявляет — double Angle = FMath::Lerp(InEndAngle, InStartAngle, Percent);
71     Объявляет — double AngleDeg = FRotator::ClampAxis(Angle * 180.f / PI);
73     Объявляет — FVector VertexDir = InAxis0.RotateAngleAxis(AngleDeg, ZAxis);
74     Вызывает VertexDir.Normalize()
76     Объявляет — FVector2f TC(static_cast<float>(TCRadius * FMath::Cos(Angle)), static_cast<float>(TCRadius * FMath::Sin(Angle)));
80     Объявляет — const FVector VertexPosition = VertexDir * Radius;
81     Объявляет — FVector Normal = VertexPosition;
82     Вызывает Normal.Normalize()
84     Объявляет — FDynamicMeshVertex MeshVertex;
85     Записывает в MeshVertex.Position значение static_cast<FVector3f>(VertexPosition)
86     Записывает в MeshVertex.Color значение TriangleColor
87     Записывает в MeshVertex.TextureCoordinate[0] значение TC
89     Вызывает MeshVertex.SetTangents( Axis1f, -Axis0f, ZAxisf )
95     Вызывает Vertices.Emplace(MeshVertex)
99     Объявляет — FVector EndLinePos = VertexPosition + InCenter;
100     Если (VertexIndex != 0)
102       Вызывает PDI->DrawTranslucentLine(LastWorldVertex, EndLinePos, InLineColor, SDPG_Foreground, InLineThickness, LineDepthBias)
104     Записывает в LastWorldVertex значение EndLinePos
108 Вызывает MeshBuilder.AddVertices(Vertices)
110 Если (bDrawEndLines)
112   Вызывает check(Vertices.Num() == (NumPoints * 2) + 2)
115   Объявляет — FVector FirstEndLinePosOuter = static_cast<FVector>(Vertices[0].Position) + InCenter;
116   Объявляет — FVector FirstEndLinePosInner = static_cast<FVector>(Vertices[NumPoints + 1].Position) + InCenter;
117   Вызывает PDI->DrawTranslucentLine(FirstEndLinePosOuter, FirstEndLinePosInner, InLineColor, SDPG_Foreground, InLineThickness, LineDepthBias)
120   Объявляет — FVector LastEndLinePosOuter = static_cast<FVector>(Vertices[NumPoints].Position) + InCenter;
121   Объявляет — FVector LastEndLinePosInner = static_cast<FVector>(Vertices.Last().Position) + InCenter;
122   Вызывает PDI->DrawTranslucentLine(LastEndLinePosOuter, LastEndLinePosInner, InLineColor, SDPG_Foreground, InLineThickness, LineDepthBias)
126 Объявляет — int32 InnerVertexStartIndex = NumPoints + 1;
127 Цикл — for (int32 VertexIndex = 0; VertexIndex < NumPoints; VertexIndex++)
129   Вызывает MeshBuilder.AddTriangle(VertexIndex, VertexIndex + 1, InnerVertexStartIndex + VertexIndex)
130   Вызывает MeshBuilder.AddTriangle(VertexIndex + 1, InnerVertexStartIndex + VertexIndex + 1, InnerVertexStartIndex + VertexIndex)
133 Вызывает MeshBuilder.Draw(PDI, FTranslationMatrix(InCenter), MaterialRenderProxy, SDPG_Foreground, 0.f)
```

<a id="sym-1443422"></a>

## UGizmoElementArc::UGizmoElementArc

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementArc.cpp, строка 137 · function

```
UGizmoElementArc::UGizmoElementArc()
```

AST · строки 137–144

```
139 Записывает в LineThickness значение 0.0f
140 Записывает в HoverLineThicknessMultiplier значение 1.0f
141 Записывает в InteractLineThicknessMultiplier значение 1.0f
142 Записывает в SelectLineThicknessMultiplier значение 1.0f
143 Записывает в SubdueLineThicknessMultiplier значение 1.0f
```

<a id="sym-1443423"></a>

## UGizmoElementArc::Render

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementArc.cpp, строка 146 · function

```
void UGizmoElementArc::Render(IToolsContextRenderAPI * RenderAPI,const FRenderTraversalState & RenderState)
```

AST · строки 146–199

```
148 Объявляет — FRenderTraversalState CurrentRenderState(RenderState);
149 Объявляет — bool bVisibleViewDependent = UpdateRenderState(RenderAPI, Center, CurrentRenderState);
151 Если (!bVisibleViewDependent)
153   Завершает вызов без значения
156 Объявляет — const UMaterialInterface* UseMaterial = CurrentRenderState.GetCurrentMaterial();
157 Если (!UseMaterial)
159   Завершает вызов без значения
161 Объявляет — const FVector WorldCenter = CurrentRenderState.LocalToWorldTransform.TransformPosition(FVector::ZeroVector);
162 Объявляет — const FVector WorldAxis0 = CurrentRenderState.LocalToWorldTransform.TransformVectorNoScale(Axis0);
163 Объявляет — const FVector WorldAxis1 = CurrentRenderState.LocalToWorldTransform.TransformVectorNoScale(Axis1);
164 Объявляет — const FVector WorldNormal = WorldAxis0 ^ WorldAxis1;
166 Объявляет — const FSceneView* View = RenderAPI->GetSceneView();
168 Объявляет — bool bPartial = IsPartial(View, WorldCenter, WorldNormal);
169 Объявляет — double Start, End;
170 Если (bPartial)
173   Объявляет — const double PartialAngle = PartialEndAngle - PartialStartAngle;
174   Если (!FMath::IsFinite(PartialAngle) || PartialAngle <= 0.0)
176     Завершает вызов без значения
179   Записывает в Start значение PartialStartAngle
180   Записывает в End значение PartialEndAngle
182 Иначе
184   Записывает в Start значение 0.0
185   Записывает в End значение UE_DOUBLE_TWO_PI
188 Объявляет — const double WorldOuterRadius = Radius * CurrentRenderState.LocalToWorldTransform.GetScale3D().X;
189 Объявляет — const double WorldInnerRadius = InnerRadius * CurrentRenderState.LocalToWorldTransform.GetScale3D().X;
190 Объявляет — const FColor VertexColor = CurrentRenderState.GetCurrentVertexColor().ToFColor(true);
191 Объявляет — const FColor LineColor = CurrentRenderState.GetCurrentLineColor().ToFColor(true);
192 Объявляет — const double CurrentLineThickness = GetCurrentLineThickness(View->IsPerspectiveProjection(), View->FOV) * CurrentRenderState.LocalToWorldTransform.GetScale3D().X;
195 Объявляет — FPrimitiveDrawInterface* PDI = RenderAPI->GetPrimitiveDrawInterface();
197 Вызывает DrawThickArc(PDI, WorldCenter, WorldAxis0, WorldAxis1, WorldOuterRadius, WorldInnerRadius, Start, End, NumSegments, UseMaterial->GetRenderProxy(), VertexColor, LineColor, CurrentLineThickness)
```

<a id="sym-1443424"></a>

## UGizmoElementArc::LineTrace

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementArc.cpp, строка 201 · function

```
FInputRayHit UGizmoElementArc::LineTrace(const UGizmoViewContext * ViewContext,const FLineTraceTraversalState & LineTraceState,const FVector & RayOrigin,const FVector & RayDirection,FLineTraceOutput & OutLineTraceOutput)
```

AST · строки 201–280

```
203 Объявляет — FLineTraceTraversalState CurrentLineTraceState(LineTraceState);
204 Объявляет — bool bHittableViewDependent = UpdateLineTraceState(ViewContext, Center, CurrentLineTraceState);
206 Если (bHittableViewDependent)
208   Объявляет — double PixelHitThresholdAdjust = CurrentLineTraceState.PixelToWorldScale * PixelHitDistanceThreshold;
209   Объявляет — const FVector WorldCenter = CurrentLineTraceState.LocalToWorldTransform.TransformPosition(FVector::ZeroVector);
210   Объявляет — const FVector WorldAxis0 = CurrentLineTraceState.LocalToWorldTransform.TransformVectorNoScale(Axis0);
211   Объявляет — const FVector WorldAxis1 = CurrentLineTraceState.LocalToWorldTransform.TransformVectorNoScale(Axis1);
212   Объявляет — const FVector WorldNormal = WorldAxis0 ^ WorldAxis1;
213   Объявляет — double HitDepth = -1.0;
215   Объявляет — bool bPartial = IsPartial(ViewContext, WorldCenter, WorldNormal);
216   Объявляет — const double PartialAngle = PartialEndAngle - PartialStartAngle;
218   Если (bPartial && PartialAngle <= UE_DOUBLE_SMALL_NUMBER)
220     Возвращает FInputRayHit()
224   Объявляет — FPlane Plane(WorldCenter, WorldNormal);
225   Записывает в HitDepth значение FMath::RayPlaneIntersectionParam(RayOrigin, RayDirection, Plane)
226   Если (HitDepth < UE_DOUBLE_SMALL_NUMBER)
228     Возвращает FInputRayHit()
231   Объявляет — FVector HitPoint = RayOrigin + RayDirection * HitDepth;
232   Объявляет — FVector HitVec = HitPoint - WorldCenter;
235   Объявляет — const double WorldOuterRadius = Radius * CurrentLineTraceState.LocalToWorldTransform.GetScale3D().X;
236   Объявляет — const double WorldInnerRadius = InnerRadius * CurrentLineTraceState.LocalToWorldTransform.GetScale3D().X;
237   Объявляет — const double Distance = HitVec.Length();
238   Объявляет — double HitBufferMax = WorldOuterRadius + PixelHitThresholdAdjust;
239   Объявляет — double HitBufferMin = WorldInnerRadius - PixelHitThresholdAdjust;
241   Если (Distance > HitBufferMax || Distance < HitBufferMin)
243     Возвращает FInputRayHit()
247   Если (bPartial)
250     Объявляет — FVector WorldBeginAxis = WorldAxis0.RotateAngleAxis(PartialStartAngle, WorldNormal).GetSafeNormal();
251     Объявляет — double HitAngle = UE::Geometry::VectorUtil::PlaneAngleSignedR(WorldBeginAxis, HitVec, WorldNormal);
253     Если (HitAngle < UE_DOUBLE_SMALL_NUMBER)
255       Записывает в HitAngle значение UE_DOUBLE_TWO_PI + HitAngle
258     Если (HitAngle > PartialAngle)
260       Возвращает FInputRayHit()
264   Если (HitDepth >= UE_DOUBLE_SMALL_NUMBER)
266     Объявляет — FInputRayHit RayHit = MakeRayHit(HitDepth, OutLineTraceOutput);
269     Записывает в PixelHitThresholdAdjust значение CurrentLineTraceState.PixelToWorldScale * FMath::Max(0.0, MinimumPixelHitDistanceThreshold)
270     Записывает в HitBufferMax значение WorldOuterRadius + PixelHitThresholdAdjust
271     Записывает в HitBufferMin значение WorldInnerRadius - PixelHitThresholdAdjust
273     Записывает в OutLineTraceOutput.bIsSurfaceHit значение Distance <= HitBufferMax && Distance >= HitBufferMin
275     Возвращает RayHit
279 Возвращает FInputRayHit()
```

<a id="sym-1443425"></a>

## UGizmoElementArc::SetInnerRadius

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementArc.cpp, строка 282 · function

```
void UGizmoElementArc::SetInnerRadius(double InInnerRadius)
```

Выполняет присваивание InnerRadius из InInnerRadius. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 282–285

```
284 Записывает в InnerRadius значение InInnerRadius
```

<a id="sym-1443426"></a>

## UGizmoElementArc::GetInnerRadius

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementArc.cpp, строка 287 · function

```
double UGizmoElementArc::GetInnerRadius() const
```

AST · строки 287–290

```
289 Возвращает InnerRadius
```

<a id="sym-1443427"></a>

## UE::Private::UpdatePixelThreshold

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementArrow.cpp, строка 19 · function

```
void UE::Private::UpdatePixelThreshold(UGizmoElementBase * InGizmoElement,const float InPixelHitThreshold)
```

AST · строки 19–25

```
21 Если (InGizmoElement)
23   Вызывает InGizmoElement->SetPixelHitDistanceThreshold(InPixelHitThreshold)
```

<a id="sym-1443428"></a>

## UE::Private::UpdateMinPixelThreshold

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementArrow.cpp, строка 27 · function

```
void UE::Private::UpdateMinPixelThreshold(UGizmoElementBase * InGizmoElement,const float InPixelHitThreshold)
```

AST · строки 27–33

```
29 Если (InGizmoElement)
31   Вызывает InGizmoElement->SetMinimumPixelHitDistanceThreshold(InPixelHitThreshold)
```

<a id="sym-1443429"></a>

## UGizmoElementArrow::UGizmoElementArrow

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementArrow.cpp, строка 39 · function

```
UGizmoElementArrow::UGizmoElementArrow()
```

AST · строки 39–51

```
41 Записывает в bHitOwner значение true
43 Записывает в HeadType значение EGizmoElementArrowHeadType::Cone
45 Записывает в CylinderElement значение NewObject<UGizmoElementCylinder>()
46 Вызывает UGizmoElementArrow::Add(CylinderElement)
48 Записывает в HeadElement значение NewObject<UGizmoElementArrowHead>()
49 Вызывает HeadElement->SetType(HeadType)
50 Вызывает UGizmoElementArrow::Add(HeadElement)
```

<a id="sym-1443430"></a>

## UGizmoElementArrow::Render

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementArrow.cpp, строка 53 · function

```
void UGizmoElementArrow::Render(IToolsContextRenderAPI * RenderAPI,const FRenderTraversalState & RenderState)
```

AST · строки 53–78

```
55 Вызывает check(RenderAPI)
57 Если (bUpdateArrowBody)
59   Вызывает UpdateArrowBody()
62 Если (bUpdateArrowHead)
64   Вызывает UpdateArrowHead()
67 Объявляет — FRenderTraversalState CurrentRenderState(RenderState);
68 Объявляет — bool bVisibleViewDependent = UpdateRenderState(RenderAPI, Base, CurrentRenderState);
70 Если (bVisibleViewDependent)
72   Вызывает check(CylinderElement)
73   Вызывает CylinderElement->Render(RenderAPI, CurrentRenderState)
75   Вызывает check(HeadElement)
76   Вызывает HeadElement->Render(RenderAPI, CurrentRenderState)
```

<a id="sym-1443431"></a>

## UGizmoElementArrow::LineTrace

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementArrow.cpp, строка 80 · function

```
FInputRayHit UGizmoElementArrow::LineTrace(const UGizmoViewContext * ViewContext,const FLineTraceTraversalState & LineTraceState,const FVector & RayOrigin,const FVector & RayDirection,FLineTraceOutput & OutLineTraceOutput)
```

AST · строки 80–138

```
82 Объявляет — using namespace UE::Private;
84 Объявляет — FLineTraceTraversalState CurrentLineTraceState(LineTraceState);
85 Объявляет — bool bHittableViewDependent = UpdateLineTraceState(ViewContext, Base, CurrentLineTraceState);
87 Если (!bHittableViewDependent)
89   Возвращает FInputRayHit()
92 Объявляет — ThresholdGuard Guard([this]() { UpdatePixelThreshold(CylinderElement, PixelHitDistanceThreshold); UpdatePixelThreshold(HeadElement, PixelHitDistanceThreshold); UpdateMinPixelThreshold(CylinderElement, MinimumPixelHitDistanceThreshold); UpdateMinPixelThreshold(HeadElement, MinimumPixelHitDistanceThreshold); });
102 Если (UGizmoElementBase* HitMaskGizmo = HitMask.Get())
104   Объявляет — const FInputRayHit MaskHit = HitMaskGizmo->LineTrace(ViewContext, LineTraceState, RayOrigin, RayDirection, OutLineTraceOutput);
105   Если (MaskHit.bHit)
107     Объявляет — static constexpr float NoPixelHitThreshold = 0.f;
108     Вызывает UpdatePixelThreshold(CylinderElement, NoPixelHitThreshold)
109     Вызывает UpdatePixelThreshold(HeadElement, NoPixelHitThreshold)
113 Вызывает check(CylinderElement)
114 Объявляет — FInputRayHit Hit = CylinderElement->LineTrace(ViewContext, CurrentLineTraceState, RayOrigin, RayDirection, OutLineTraceOutput);
117 Если (!Hit.bHit || !OutLineTraceOutput.bIsSurfaceHit)
119   Вызывает check(HeadElement)
120   Объявляет — FLineTraceOutput HeadLineTraceOutput = OutLineTraceOutput;
121   Объявляет — FInputRayHit HeadHit = HeadElement->LineTrace(ViewContext, CurrentLineTraceState, RayOrigin, RayDirection, HeadLineTraceOutput);
122   Если (HeadHit.bHit && HeadLineTraceOutput.bIsSurfaceHit)
126     Записывает в OutLineTraceOutput значение HeadLineTraceOutput
127     Записывает в Hit значение HeadHit
131 Если (Hit.bHit)
133   Вызывает Hit.SetHitObject(this)
134   Записывает в Hit.HitIdentifier значение PartIdentifier
137 Возвращает Hit
```

<a id="sym-1443432"></a>

## UGizmoElementArrow::LineTrace::__anon63ca65fd0102

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementArrow.cpp, строка 93 · function

```
UGizmoElementArrow::LineTrace::__anon63ca65fd0102()
```

Лямбда AST · строки 93–99

```
92 Захват лямбды — [this]
94 Вызывает UpdatePixelThreshold(CylinderElement, PixelHitDistanceThreshold)
95 Вызывает UpdatePixelThreshold(HeadElement, PixelHitDistanceThreshold)
97 Вызывает UpdateMinPixelThreshold(CylinderElement, MinimumPixelHitDistanceThreshold)
98 Вызывает UpdateMinPixelThreshold(HeadElement, MinimumPixelHitDistanceThreshold)
```

<a id="sym-1443433"></a>

## UGizmoElementArrow::SetBase

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementArrow.cpp, строка 140 · function

```
void UGizmoElementArrow::SetBase(const FVector & InBase)
```

AST · строки 140–148

```
142 Если (Base != InBase)
144   Записывает в Base значение InBase
145   Записывает в bUpdateArrowBody значение true
146   Записывает в bUpdateArrowHead значение true
```

<a id="sym-1443434"></a>

## UGizmoElementArrow::GetBase

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementArrow.cpp, строка 150 · function

```
FVector UGizmoElementArrow::GetBase() const
```

AST · строки 150–153

```
152 Возвращает Base
```

<a id="sym-1443435"></a>

## UGizmoElementArrow::SetDirection

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementArrow.cpp, строка 155 · function

```
void UGizmoElementArrow::SetDirection(const FVector & InDirection)
```

AST · строки 155–161

```
157 Записывает в Direction значение InDirection
158 Вызывает Direction.Normalize()
159 Записывает в bUpdateArrowBody значение true
160 Записывает в bUpdateArrowHead значение true
```

<a id="sym-1443436"></a>

## UGizmoElementArrow::GetDirection

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementArrow.cpp, строка 163 · function

```
FVector UGizmoElementArrow::GetDirection() const
```

AST · строки 163–166

```
165 Возвращает Direction
```

<a id="sym-1443437"></a>

## UGizmoElementArrow::SetSideDirection

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementArrow.cpp, строка 168 · function

```
void UGizmoElementArrow::SetSideDirection(const FVector & InSideDirection)
```

AST · строки 168–173

```
170 Записывает в SideDirection значение InSideDirection
171 Вызывает SideDirection.Normalize()
172 Записывает в bUpdateArrowHead значение true
```

<a id="sym-1443438"></a>

## UGizmoElementArrow::GetSideDirection

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementArrow.cpp, строка 175 · function

```
FVector UGizmoElementArrow::GetSideDirection() const
```

AST · строки 175–178

```
177 Возвращает SideDirection
```

<a id="sym-1443439"></a>

## UGizmoElementArrow::SetBodyLength

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementArrow.cpp, строка 180 · function

```
void UGizmoElementArrow::SetBodyLength(float InBodyLength)
```

AST · строки 180–188

```
182 Если (BodyLength != InBodyLength)
184   Записывает в BodyLength значение InBodyLength
185   Записывает в bUpdateArrowBody значение true
186   Записывает в bUpdateArrowHead значение true
```

<a id="sym-1443440"></a>

## UGizmoElementArrow::GetBodyLength

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementArrow.cpp, строка 190 · function

```
float UGizmoElementArrow::GetBodyLength() const
```

AST · строки 190–193

```
192 Возвращает BodyLength
```

<a id="sym-1443441"></a>

## UGizmoElementArrow::SetBodyRadius

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementArrow.cpp, строка 195 · function

```
void UGizmoElementArrow::SetBodyRadius(float InBodyRadius)
```

AST · строки 195–203

```
197 Если (BodyRadius != InBodyRadius)
199   Записывает в BodyRadius значение InBodyRadius
200   Записывает в bUpdateArrowBody значение true
201   Записывает в bUpdateArrowHead значение true
```

<a id="sym-1443442"></a>

## UGizmoElementArrow::GetBodyRadius

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementArrow.cpp, строка 205 · function

```
float UGizmoElementArrow::GetBodyRadius() const
```

AST · строки 205–208

```
207 Возвращает BodyRadius
```

<a id="sym-1443443"></a>

## UGizmoElementArrow::SetHeadLength

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementArrow.cpp, строка 210 · function

```
void UGizmoElementArrow::SetHeadLength(float InHeadLength)
```

AST · строки 210–217

```
212 Если (HeadLength != InHeadLength)
214   Записывает в HeadLength значение InHeadLength
215   Записывает в bUpdateArrowHead значение true
```

<a id="sym-1443444"></a>

## UGizmoElementArrow::GetHeadLength

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementArrow.cpp, строка 219 · function

```
float UGizmoElementArrow::GetHeadLength() const
```

AST · строки 219–222

```
221 Возвращает HeadLength
```

<a id="sym-1443445"></a>

## UGizmoElementArrow::SetHeadRadius

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementArrow.cpp, строка 224 · function

```
void UGizmoElementArrow::SetHeadRadius(float InHeadRadius)
```

AST · строки 224–231

```
226 Если (HeadRadius != InHeadRadius)
228   Записывает в HeadRadius значение InHeadRadius
229   Записывает в bUpdateArrowHead значение true
```

<a id="sym-1443446"></a>

## UGizmoElementArrow::GetHeadRadius

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementArrow.cpp, строка 233 · function

```
float UGizmoElementArrow::GetHeadRadius() const
```

AST · строки 233–236

```
235 Возвращает HeadRadius
```

<a id="sym-1443447"></a>

## UGizmoElementArrow::SetNumSides

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementArrow.cpp, строка 238 · function

```
void UGizmoElementArrow::SetNumSides(int32 InNumSides)
```

AST · строки 238–246

```
240 Если (NumSides != InNumSides)
242   Записывает в NumSides значение InNumSides
243   Записывает в bUpdateArrowBody значение true
244   Записывает в bUpdateArrowHead значение true
```

<a id="sym-1443448"></a>

## UGizmoElementArrow::GetNumSides

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementArrow.cpp, строка 248 · function

```
int32 UGizmoElementArrow::GetNumSides() const
```

AST · строки 248–251

```
250 Возвращает NumSides
```

<a id="sym-1443449"></a>

## UGizmoElementArrow::SetEndCaps

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementArrow.cpp, строка 253 · function

```
void UGizmoElementArrow::SetEndCaps(bool InEndCaps)
```

AST · строки 253–260

```
255 Если (bEndCaps != InEndCaps)
257   Записывает в bEndCaps значение InEndCaps
258   Записывает в bUpdateArrowHead значение true
```

<a id="sym-1443450"></a>

## UGizmoElementArrow::GetEndCaps

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementArrow.cpp, строка 262 · function

```
bool UGizmoElementArrow::GetEndCaps() const
```

AST · строки 262–265

```
264 Возвращает bEndCaps
```

<a id="sym-1443451"></a>

## UGizmoElementArrow::SetPixelHitDistanceThreshold

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementArrow.cpp, строка 267 · function

```
void UGizmoElementArrow::SetPixelHitDistanceThreshold(float InPixelHitDistanceThreshold)
```

AST · строки 267–275

```
269 Если (PixelHitDistanceThreshold != InPixelHitDistanceThreshold)
271   Записывает в PixelHitDistanceThreshold значение InPixelHitDistanceThreshold
272   Записывает в bUpdateArrowBody значение true
273   Записывает в bUpdateArrowHead значение true
```

<a id="sym-1443452"></a>

## UGizmoElementArrow::SetMinimumPixelHitDistanceThreshold

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementArrow.cpp, строка 277 · function

```
void UGizmoElementArrow::SetMinimumPixelHitDistanceThreshold(float InMinimumPixelHitDistanceThreshold)
```

AST · строки 277–285

```
279 Если (MinimumPixelHitDistanceThreshold != InMinimumPixelHitDistanceThreshold)
281   Записывает в MinimumPixelHitDistanceThreshold значение InMinimumPixelHitDistanceThreshold
282   Записывает в bUpdateArrowBody значение true
283   Записывает в bUpdateArrowHead значение true
```

<a id="sym-1443453"></a>

## UGizmoElementArrow::SetHitMask

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementArrow.cpp, строка 287 · function

```
void UGizmoElementArrow::SetHitMask(const TWeakObjectPtr<UGizmoElementBase> & InHitMask)
```

Выполняет присваивание HitMask из InHitMask. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 287–290

```
289 Записывает в HitMask значение InHitMask
```

<a id="sym-1443454"></a>

## UGizmoElementArrow::SetHeadType

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementArrow.cpp, строка 292 · function

```
void UGizmoElementArrow::SetHeadType(EGizmoElementArrowHeadType InHeadType)
```

AST · строки 292–299

```
294 Если (InHeadType != HeadType)
296   Записывает в HeadType значение InHeadType
297   Вызывает UpdateArrowHead()
```

<a id="sym-1443455"></a>

## UGizmoElementArrow::GetHeadType

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementArrow.cpp, строка 301 · function

```
EGizmoElementArrowHeadType UGizmoElementArrow::GetHeadType() const
```

AST · строки 301–304

```
303 Возвращает HeadType
```

<a id="sym-1443456"></a>

## UGizmoElementArrow::SetIsDashed

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementArrow.cpp, строка 306 · function

```
void UGizmoElementArrow::SetIsDashed(bool bInDashing)
```

AST · строки 306–312

```
308 Если (ensure(CylinderElement))
310   Вызывает CylinderElement->SetIsDashed(bInDashing)
```

<a id="sym-1443457"></a>

## UGizmoElementArrow::IsDashed

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementArrow.cpp, строка 314 · function

```
bool UGizmoElementArrow::IsDashed() const
```

AST · строки 314–322

```
316 Если (ensure(CylinderElement))
318   Возвращает CylinderElement->GetIsDashed()
321 Возвращает false
```

<a id="sym-1443458"></a>

## UGizmoElementArrow::SetDashParameters

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementArrow.cpp, строка 324 · function

```
void UGizmoElementArrow::SetDashParameters(const float InDashLength,const TOptional<float> & InGapLength)
```

AST · строки 324–330

```
326 Если (ensure(CylinderElement))
328   Вызывает CylinderElement->SetDashParameters(InDashLength, InGapLength)
```

<a id="sym-1443459"></a>

## UGizmoElementArrow::GetDashParameters

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementArrow.cpp, строка 332 · function

```
void UGizmoElementArrow::GetDashParameters(float & OutDashLength,float & OutGapLength) const
```

AST · строки 332–338

```
334 Если (ensure(CylinderElement))
336   Вызывает CylinderElement->GetDashParameters(OutDashLength, OutGapLength)
```

<a id="sym-1443460"></a>

## UGizmoElementArrow::UpdateArrowBody

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementArrow.cpp, строка 340 · function

```
void UGizmoElementArrow::UpdateArrowBody()
```

AST · строки 340–350

```
342 Вызывает CylinderElement->SetBase(FVector::ZeroVector)
343 Вызывает CylinderElement->SetDirection(Direction)
344 Вызывает CylinderElement->SetHeight(BodyLength)
345 Вызывает CylinderElement->SetNumSides(NumSides)
346 Вызывает CylinderElement->SetRadius(BodyRadius)
347 Вызывает CylinderElement->SetPixelHitDistanceThreshold(PixelHitDistanceThreshold)
349 Записывает в bUpdateArrowBody значение false
```

<a id="sym-1443461"></a>

## UGizmoElementArrow::UpdateArrowHead

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementArrow.cpp, строка 352 · function

```
void UGizmoElementArrow::UpdateArrowHead()
```

AST · строки 352–366

```
354 Вызывает check(HeadElement)
355 Вызывает HeadElement->SetType(HeadType)
356 Вызывает HeadElement->SetCenter(Direction * BodyLength)
357 Вызывает HeadElement->SetDirection(Direction)
358 Вызывает HeadElement->SetSideDirection(SideDirection)
359 Вызывает HeadElement->SetLength(HeadLength)
360 Вызывает HeadElement->SetRadius(HeadRadius)
361 Вызывает HeadElement->SetNumSides(NumSides)
362 Вызывает HeadElement->SetElementInteractionState(ElementInteractionState)
363 Вызывает HeadElement->SetPixelHitDistanceThreshold(PixelHitDistanceThreshold)
365 Записывает в bUpdateArrowHead значение false
```

<a id="sym-1443462"></a>

## UE::InteractiveToolsFramework::Private::GizmoElementArrowHeadLocals::UpdatePixelThreshold

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementArrowHead.cpp, строка 15 · function

```
void UE::InteractiveToolsFramework::Private::GizmoElementArrowHeadLocals::UpdatePixelThreshold(UGizmoElementBase * InGizmoElement,const float InPixelHitThreshold)
```

AST · строки 15–21

```
17 Если (InGizmoElement)
19   Вызывает InGizmoElement->SetPixelHitDistanceThreshold(InPixelHitThreshold)
```

<a id="sym-1443463"></a>

## UGizmoElementArrowHead::UGizmoElementArrowHead

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementArrowHead.cpp, строка 27 · function

```
UGizmoElementArrowHead::UGizmoElementArrowHead()
```

AST · строки 27–37

```
29 Записывает в Type значение EGizmoElementArrowHeadType::Cone
30 Записывает в bHitOwner значение true
32 Записывает в ConeElement значение NewObject<UGizmoElementCone>()
33 Записывает в BoxElement значение nullptr
34 Записывает в SphereElement значение nullptr
36 Вызывает UGizmoElementArrowHead::Add(ConeElement)
```

<a id="sym-1443464"></a>

## UGizmoElementArrowHead::Render

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementArrowHead.cpp, строка 39 · function

```
void UGizmoElementArrowHead::Render(IToolsContextRenderAPI * RenderAPI,const FRenderTraversalState & RenderState)
```

AST · строки 39–72

```
41 Вызывает check(RenderAPI)
43 Если (bUpdate)
45   Вызывает Update()
48 Объявляет — FRenderTraversalState CurrentRenderState(RenderState);
49 Объявляет — const bool bVisibleViewDependent = UpdateRenderState(RenderAPI, Center, CurrentRenderState);
51 Если (bVisibleViewDependent)
53   Объявляет — auto RenderElement = [RenderAPI, &CurrentRenderState](UGizmoElementBase* InElement) { check(InElement); InElement->Render(RenderAPI, CurrentRenderState); };
59   Если (Type == EGizmoElementArrowHeadType::Cone)
61     Вызывает RenderElement(ConeElement)
63   Иначе
63     Если (Type == EGizmoElementArrowHeadType::Cube)
65       Вызывает RenderElement(BoxElement)
67     Иначе
67       Если (Type == EGizmoElementArrowHeadType::Sphere)
69         Вызывает RenderElement(SphereElement)
```

<a id="sym-1443465"></a>

## UGizmoElementArrowHead::Render::__anone33f9acf0102

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementArrowHead.cpp, строка 54 · function

```
UGizmoElementArrowHead::Render::__anone33f9acf0102(UGizmoElementBase* InElement)
```

Лямбда AST · строки 54–57

```
53 Захват лямбды — [RenderAPI, &CurrentRenderState]
55 Вызывает check(InElement)
56 Вызывает InElement->Render(RenderAPI, CurrentRenderState)
```

<a id="sym-1443466"></a>

## UGizmoElementArrowHead::LineTrace

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementArrowHead.cpp, строка 74 · function

```
FInputRayHit UGizmoElementArrowHead::LineTrace(const UGizmoViewContext * ViewContext,const FLineTraceTraversalState & LineTraceState,const FVector & RayOrigin,const FVector & RayDirection,FLineTraceOutput & OutLineTraceOutput)
```

AST · строки 74–133

```
76 Объявляет — using namespace UE::InteractiveToolsFramework::Private::GizmoElementArrowHeadLocals;
78 Объявляет — FLineTraceTraversalState CurrentLineTraceState(LineTraceState);
79 Объявляет — const bool bHittableViewDependent = UpdateLineTraceState(ViewContext, Center, CurrentLineTraceState);
81 Если (!bHittableViewDependent)
83   Возвращает FInputRayHit()
86 Объявляет — FThresholdGuard Guard([this]() { UpdatePixelThreshold(ConeElement, PixelHitDistanceThreshold); UpdatePixelThreshold(BoxElement, PixelHitDistanceThreshold); UpdatePixelThreshold(SphereElement, PixelHitDistanceThreshold); });
94 Если (UGizmoElementBase* HitMaskGizmo = HitMask.Get())
96   Объявляет — const FInputRayHit MaskHit = HitMaskGizmo->LineTrace(ViewContext, LineTraceState, RayOrigin, RayDirection, OutLineTraceOutput);
97   Если (MaskHit.bHit)
99     Объявляет — static constexpr float NoPixelHitThreshold = 0.0f;
100     Вызывает UpdatePixelThreshold(ConeElement, NoPixelHitThreshold)
101     Вызывает UpdatePixelThreshold(BoxElement, NoPixelHitThreshold)
102     Вызывает UpdatePixelThreshold(SphereElement, NoPixelHitThreshold)
106 Объявляет — auto LineTraceElement = [&](UGizmoElementBase* InElement) -> FInputRayHit { check(InElement); return InElement->LineTrace(ViewContext, CurrentLineTraceState, RayOrigin, RayDirection, OutLineTraceOutput); };
112 Объявляет — FInputRayHit Hit;
113 Если (Type == EGizmoElementArrowHeadType::Cone)
115   Записывает в Hit значение LineTraceElement(ConeElement)
117 Иначе
117   Если (Type == EGizmoElementArrowHeadType::Cube)
119     Записывает в Hit значение LineTraceElement(BoxElement)
121   Иначе
121     Если (Type == EGizmoElementArrowHeadType::Sphere)
123       Записывает в Hit значение LineTraceElement(SphereElement)
126 Если (Hit.bHit)
128   Вызывает Hit.SetHitObject(this)
129   Записывает в Hit.HitIdentifier значение PartIdentifier
132 Возвращает Hit
```

<a id="sym-1443467"></a>

## UGizmoElementArrowHead::LineTrace::__anone33f9acf0202

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementArrowHead.cpp, строка 87 · function

```
UGizmoElementArrowHead::LineTrace::__anone33f9acf0202()
```

Лямбда AST · строки 87–91

```
86 Захват лямбды — [this]
88 Вызывает UpdatePixelThreshold(ConeElement, PixelHitDistanceThreshold)
89 Вызывает UpdatePixelThreshold(BoxElement, PixelHitDistanceThreshold)
90 Вызывает UpdatePixelThreshold(SphereElement, PixelHitDistanceThreshold)
```

<a id="sym-1443468"></a>

## UGizmoElementArrowHead::LineTrace::__anone33f9acf0302

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementArrowHead.cpp, строка 107 · function

```
FInputRayHit UGizmoElementArrowHead::LineTrace::__anone33f9acf0302(UGizmoElementBase* InElement)
```

Лямбда AST · строки 107–110

```
106 Захват лямбды — [&]
108 Вызывает check(InElement)
109 Возвращает InElement->LineTrace(ViewContext, CurrentLineTraceState, RayOrigin, RayDirection, OutLineTraceOutput)
```

<a id="sym-1443469"></a>

## UGizmoElementArrowHead::SetCenter

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementArrowHead.cpp, строка 135 · function

```
void UGizmoElementArrowHead::SetCenter(const FVector & InCenter)
```

AST · строки 135–142

```
137 Если (Center != InCenter)
139   Записывает в Center значение InCenter
140   Записывает в bUpdate значение true
```

<a id="sym-1443470"></a>

## UGizmoElementArrowHead::GetCenter

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementArrowHead.cpp, строка 144 · function

```
FVector UGizmoElementArrowHead::GetCenter() const
```

AST · строки 144–147

```
146 Возвращает Center
```

<a id="sym-1443471"></a>

## UGizmoElementArrowHead::SetDirection

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementArrowHead.cpp, строка 149 · function

```
void UGizmoElementArrowHead::SetDirection(const FVector & InDirection)
```

AST · строки 149–154

```
151 Записывает в Direction значение InDirection
152 Вызывает Direction.Normalize()
153 Записывает в bUpdate значение true
```

<a id="sym-1443472"></a>

## UGizmoElementArrowHead::GetDirection

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementArrowHead.cpp, строка 156 · function

```
FVector UGizmoElementArrowHead::GetDirection() const
```

AST · строки 156–159

```
158 Возвращает Direction
```

<a id="sym-1443473"></a>

## UGizmoElementArrowHead::SetSideDirection

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementArrowHead.cpp, строка 161 · function

```
void UGizmoElementArrowHead::SetSideDirection(const FVector & InSideDirection)
```

AST · строки 161–166

```
163 Записывает в SideDirection значение InSideDirection
164 Вызывает SideDirection.Normalize()
165 Записывает в bUpdate значение true
```

<a id="sym-1443474"></a>

## UGizmoElementArrowHead::GetSideDirection

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementArrowHead.cpp, строка 168 · function

```
FVector UGizmoElementArrowHead::GetSideDirection() const
```

AST · строки 168–171

```
170 Возвращает SideDirection
```

<a id="sym-1443475"></a>

## UGizmoElementArrowHead::SetLength

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementArrowHead.cpp, строка 173 · function

```
void UGizmoElementArrowHead::SetLength(float InLength)
```

AST · строки 173–180

```
175 Если (Length != InLength)
177   Записывает в Length значение InLength
178   Записывает в bUpdate значение true
```

<a id="sym-1443476"></a>

## UGizmoElementArrowHead::GetLength

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementArrowHead.cpp, строка 182 · function

```
float UGizmoElementArrowHead::GetLength() const
```

AST · строки 182–185

```
184 Возвращает Length
```

<a id="sym-1443477"></a>

## UGizmoElementArrowHead::SetRadius

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementArrowHead.cpp, строка 187 · function

```
void UGizmoElementArrowHead::SetRadius(float InRadius)
```

AST · строки 187–194

```
189 Если (Radius != InRadius)
191   Записывает в Radius значение InRadius
192   Записывает в bUpdate значение true
```

<a id="sym-1443478"></a>

## UGizmoElementArrowHead::GetRadius

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementArrowHead.cpp, строка 196 · function

```
float UGizmoElementArrowHead::GetRadius() const
```

AST · строки 196–199

```
198 Возвращает Radius
```

<a id="sym-1443479"></a>

## UGizmoElementArrowHead::SetNumSides

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementArrowHead.cpp, строка 201 · function

```
void UGizmoElementArrowHead::SetNumSides(int32 InNumSides)
```

AST · строки 201–208

```
203 Если (NumSides != InNumSides)
205   Записывает в NumSides значение InNumSides
206   Записывает в bUpdate значение true
```

<a id="sym-1443480"></a>

## UGizmoElementArrowHead::GetNumSides

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementArrowHead.cpp, строка 210 · function

```
int32 UGizmoElementArrowHead::GetNumSides() const
```

AST · строки 210–213

```
212 Возвращает NumSides
```

<a id="sym-1443481"></a>

## UGizmoElementArrowHead::SetType

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementArrowHead.cpp, строка 215 · function

```
void UGizmoElementArrowHead::SetType(EGizmoElementArrowHeadType InHeadType)
```

AST · строки 215–260

```
217 Если (InHeadType != Type)
220   Объявляет — auto RemoveElementFromGroup = [&](UGizmoElementBase* InElement) { if (!InElement) { return; } UGizmoElementArrowHead::Remove(InElement); InElement = nullptr; };
231   Записывает в Type значение InHeadType
233   Если (Type == EGizmoElementArrowHeadType::Cone)
235     Записывает в ConeElement значение NewObject<UGizmoElementCone>()
236     Вызывает UGizmoElementArrowHead::Add(ConeElement)
238     Вызывает RemoveElementFromGroup(BoxElement)
239     Вызывает RemoveElementFromGroup(SphereElement)
241   Иначе
241     Если (Type == EGizmoElementArrowHeadType::Cube)
243       Записывает в BoxElement значение NewObject<UGizmoElementBox>()
244       Вызывает UGizmoElementArrowHead::Add(BoxElement)
246       Вызывает RemoveElementFromGroup(ConeElement)
247       Вызывает RemoveElementFromGroup(SphereElement)
249     Иначе
249       Если (Type == EGizmoElementArrowHeadType::Sphere)
251         Записывает в SphereElement значение NewObject<UGizmoElementSphere>()
252         Вызывает UGizmoElementArrowHead::Add(SphereElement)
254         Вызывает RemoveElementFromGroup(BoxElement)
255         Вызывает RemoveElementFromGroup(ConeElement)
258   Вызывает Update()
```

<a id="sym-1443482"></a>

## UGizmoElementArrowHead::SetType::__anone33f9acf0402

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementArrowHead.cpp, строка 221 · function

```
UGizmoElementArrowHead::SetType::__anone33f9acf0402(UGizmoElementBase* InElement)
```

Лямбда AST · строки 221–229

```
220 Захват лямбды — [&]
222 Если (!InElement)
224   Завершает вызов без значения
227 Вызывает UGizmoElementArrowHead::Remove(InElement)
228 Записывает в InElement значение nullptr
```

<a id="sym-1443483"></a>

## UGizmoElementArrowHead::GetType

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementArrowHead.cpp, строка 262 · function

```
EGizmoElementArrowHeadType UGizmoElementArrowHead::GetType() const
```

AST · строки 262–265

```
264 Возвращает Type
```

<a id="sym-1443484"></a>

## UGizmoElementArrowHead::SetPixelHitDistanceThreshold

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementArrowHead.cpp, строка 267 · function

```
void UGizmoElementArrowHead::SetPixelHitDistanceThreshold(float InPixelHitDistanceThreshold)
```

AST · строки 267–274

```
269 Если (PixelHitDistanceThreshold != InPixelHitDistanceThreshold)
271   Записывает в PixelHitDistanceThreshold значение InPixelHitDistanceThreshold
272   Записывает в bUpdate значение true
```

<a id="sym-1443485"></a>

## UGizmoElementArrowHead::SetHitMask

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementArrowHead.cpp, строка 276 · function

```
void UGizmoElementArrowHead::SetHitMask(const TWeakObjectPtr<UGizmoElementBase> & InHitMask)
```

Выполняет присваивание HitMask из InHitMask. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 276–279

```
278 Записывает в HitMask значение InHitMask
```

<a id="sym-1443486"></a>

## UGizmoElementArrowHead::Update

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementArrowHead.cpp, строка 281 · function

```
void UGizmoElementArrowHead::Update()
```

AST · строки 281–345

```
283 Объявляет — static constexpr bool bEndCaps = true;
285 Объявляет — auto UpdateCommon = [&](UGizmoElementBase* InElement) { InElement->SetVertexColor(GetVertexColor()); InElement->SetHoverVertexColor(GetHoverVertexColor()); InElement->SetInteractVertexColor(GetInteractVertexColor()); InElement->SetSelectVertexColor(GetSelectVertexColor()); InElement->SetSubdueVertexColor(GetSubdueVertexColor()); InElement->SetMaterial(MeshRenderAttributes.Material.Value); InElement->SetHoverMaterial(MeshRenderAttributes.HoverMaterial.Value); InElement->SetInteractMaterial(MeshRenderAttributes.InteractMaterial.Value); InElement->SetSelectMaterial(MeshRenderAttributes.SelectMaterial.Value); InElement->SetSubdueMaterial(MeshRenderAttributes.SubdueMaterial.Value); };
300 Если (Type == EGizmoElementArrowHeadType::Cone)
302   Если (ensure(ConeElement))
304     Вызывает ConeElement->SetOrigin(Direction * (Length * 0.9f))
305     Вызывает ConeElement->SetDirection(-Direction)
306     Вызывает ConeElement->SetHeight(Length)
307     Вызывает ConeElement->SetRadius(Radius)
308     Вызывает ConeElement->SetNumSides(NumSides)
309     Вызывает ConeElement->SetElementInteractionState(ElementInteractionState)
310     Вызывает ConeElement->SetPixelHitDistanceThreshold(PixelHitDistanceThreshold)
311     Вызывает ConeElement->SetEndCaps(bEndCaps)
313     Вызывает UpdateCommon(ConeElement)
316 Иначе
316   Если (Type == EGizmoElementArrowHeadType::Cube)
318     Если (ensure(BoxElement))
320       Вызывает BoxElement->SetCenter(FVector::ZeroVector)
321       Вызывает BoxElement->SetUpDirection(Direction)
322       Вызывает BoxElement->SetSideDirection(SideDirection)
323       Вызывает BoxElement->SetDimensions(FVector(Length, Length, Length))
324       Вызывает BoxElement->SetElementInteractionState(ElementInteractionState)
325       Вызывает BoxElement->SetPixelHitDistanceThreshold(PixelHitDistanceThreshold)
327       Вызывает UpdateCommon(BoxElement)
330   Иначе
330     Если (Type == EGizmoElementArrowHeadType::Sphere)
332       Если (ensure(SphereElement))
334         Вызывает SphereElement->SetCenter(FVector::ZeroVector)
335         Вызывает SphereElement->SetRadius(Radius)
336         Вызывает SphereElement->SetNumSides(NumSides)
337         Вызывает SphereElement->SetElementInteractionState(ElementInteractionState)
338         Вызывает SphereElement->SetPixelHitDistanceThreshold(PixelHitDistanceThreshold)
340         Вызывает UpdateCommon(SphereElement)
344 Записывает в bUpdate значение false
```

<a id="sym-1443487"></a>

## UGizmoElementArrowHead::Update::__anone33f9acf0502

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementArrowHead.cpp, строка 286 · function

```
UGizmoElementArrowHead::Update::__anone33f9acf0502(UGizmoElementBase* InElement)
```

Лямбда AST · строки 286–298

```
285 Захват лямбды — [&]
287 Вызывает InElement->SetVertexColor(GetVertexColor())
288 Вызывает InElement->SetHoverVertexColor(GetHoverVertexColor())
289 Вызывает InElement->SetInteractVertexColor(GetInteractVertexColor())
290 Вызывает InElement->SetSelectVertexColor(GetSelectVertexColor())
291 Вызывает InElement->SetSubdueVertexColor(GetSubdueVertexColor())
293 Вызывает InElement->SetMaterial(MeshRenderAttributes.Material.Value)
294 Вызывает InElement->SetHoverMaterial(MeshRenderAttributes.HoverMaterial.Value)
295 Вызывает InElement->SetInteractMaterial(MeshRenderAttributes.InteractMaterial.Value)
296 Вызывает InElement->SetSelectMaterial(MeshRenderAttributes.SelectMaterial.Value)
297 Вызывает InElement->SetSubdueMaterial(MeshRenderAttributes.SubdueMaterial.Value)
```

<a id="sym-1443488"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 11 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogGizmoElementBase,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1443489"></a>

## GizmoElementBaseLocals::GetViewInfo

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 16 · function

```
void GizmoElementBaseLocals::GetViewInfo(const ViewType * View,FVector & OutViewLocation,FVector & OutViewDirection,FVector & OutViewUp,bool & OutIsPerspectiveView)
```

AST · строки 16–23

```
19 Записывает в OutIsPerspectiveView значение View->IsPerspectiveProjection()
20 Записывает в OutViewLocation значение View->ViewLocation
21 Записывает в OutViewDirection значение View->GetViewDirection()
22 Записывает в OutViewUp значение View->GetViewUp()
```

<a id="sym-1443490"></a>

## UGizmoElementBase::GetViewDependentVisibility

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 32 · function

```
bool UGizmoElementBase::GetViewDependentVisibility(const FSceneView * View,const FTransform & InLocalToWorldTransform,const FVector & InLocalCenter) const
```

AST · строки 32–38

```
34 Объявляет — bool bIsPerspectiveView;
35 Объявляет — FVector ViewLocation, ViewDirection, ViewUp;
36 Вызывает GizmoElementBaseLocals::GetViewInfo<FSceneView>(View, ViewLocation, ViewDirection, ViewUp, bIsPerspectiveView)
37 Возвращает GetViewDependentVisibility(ViewLocation, ViewDirection, bIsPerspectiveView, InLocalToWorldTransform, InLocalCenter)
```

<a id="sym-1443491"></a>

## UGizmoElementBase::GetViewDependentVisibility

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 40 · function

```
bool UGizmoElementBase::GetViewDependentVisibility(const UGizmoViewContext * View,const FTransform & InLocalToWorldTransform,const FVector & InLocalCenter) const
```

AST · строки 40–46

```
42 Объявляет — bool bIsPerspectiveView;
43 Объявляет — FVector ViewLocation, ViewDirection, ViewUp;
44 Вызывает GizmoElementBaseLocals::GetViewInfo<UGizmoViewContext>(View, ViewLocation, ViewDirection, ViewUp, bIsPerspectiveView)
45 Возвращает GetViewDependentVisibility(ViewLocation, ViewDirection, bIsPerspectiveView, InLocalToWorldTransform, InLocalCenter)
```

<a id="sym-1443492"></a>

## UGizmoElementBase::GetViewAlignRot

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 48 · function

```
bool UGizmoElementBase::GetViewAlignRot(const FSceneView * View,const FTransform & InLocalToWorldTransform,const FVector & InLocalCenter,FQuat & OutAlignRot) const
```

AST · строки 48–54

```
50 Объявляет — bool bIsPerspectiveView;
51 Объявляет — FVector ViewLocation, ViewDirection, ViewUp;
52 Вызывает GizmoElementBaseLocals::GetViewInfo<FSceneView>(View, ViewLocation, ViewDirection, ViewUp, bIsPerspectiveView)
53 Возвращает GetViewAlignRot(ViewLocation, ViewDirection, ViewUp, bIsPerspectiveView, InLocalToWorldTransform, InLocalCenter, OutAlignRot)
```

<a id="sym-1443493"></a>

## UGizmoElementBase::GetViewAlignRot

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 56 · function

```
bool UGizmoElementBase::GetViewAlignRot(const UGizmoViewContext * View,const FTransform & InLocalToWorldTransform,const FVector & InLocalCenter,FQuat & OutAlignRot) const
```

AST · строки 56–62

```
58 Объявляет — bool bIsPerspectiveView;
59 Объявляет — FVector ViewLocation, ViewDirection, ViewUp;
60 Вызывает GizmoElementBaseLocals::GetViewInfo<UGizmoViewContext>(View, ViewLocation, ViewDirection, ViewUp, bIsPerspectiveView)
61 Возвращает GetViewAlignRot(ViewLocation, ViewDirection, ViewUp, bIsPerspectiveView, InLocalToWorldTransform, InLocalCenter, OutAlignRot)
```

<a id="sym-1443494"></a>

## UGizmoElementBase::GetViewDependentVisibility

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 64 · function

```
bool UGizmoElementBase::GetViewDependentVisibility(const FVector & InViewLocation,const FVector & InViewDirection,bool bInPerspectiveView,const FTransform & InLocalToWorldTransform,const FVector & InLocalCenter) const
```

AST · строки 64–99

```
66 Если (ViewDependentType == EGizmoElementViewDependentType::None || ViewAlignType == EGizmoElementViewAlignType::PointOnly || ViewAlignType == EGizmoElementViewAlignType::PointEye)
68   Возвращает true
71 Объявляет — FVector ViewDir;
72 Если (bInPerspectiveView)
74   Объявляет — const FVector WorldCenter = InLocalToWorldTransform.TransformPosition(InLocalCenter);
75   Записывает в ViewDir значение WorldCenter - InViewLocation
77 Иначе
79   Записывает в ViewDir значение InViewDirection
81 Вызывает ViewDir.Normalize()
83 Объявляет — const FVector WorldViewDependentAxis = InLocalToWorldTransform.TransformVectorNoScale(ViewDependentAxis);
84 Выбор ветви — switch (ViewDependentType)
86   Ветка EGizmoElementViewDependentType::None
87     Возвращает true
88   Ветка EGizmoElementViewDependentType::Axis
89     Возвращает FMath::Abs(FVector::DotProduct(WorldViewDependentAxis, ViewDir)) < DefaultViewDependentAxialMaxCosAngleTol
90   Ветка EGizmoElementViewDependentType::Plane
91     Возвращает FMath::Abs(FVector::DotProduct(WorldViewDependentAxis, ViewDir)) > DefaultViewDependentPlanarMinCosAngleTol
92   Ветка default
94     Вызывает ensure(false)
95     Выходит из ближайшего цикла или switch — break;
98 Возвращает true
```

<a id="sym-1443495"></a>

## UGizmoElementBase::GetViewAlignRot

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 101 · function

```
bool UGizmoElementBase::GetViewAlignRot(const FVector & InViewLocation,const FVector & InViewDirection,const FVector & InViewUp,bool bInPerspectiveView,const FTransform & InLocalToWorldTransform,const FVector & InLocalCenter,FQuat & OutAlignRot) const
```

AST · строки 101–161

```
103 Объявляет — FVector Scale = InLocalToWorldTransform.GetScale3D();
105 Если (ViewAlignType == EGizmoElementViewAlignType::None || !VerifyUniformScale(Scale))
107   Возвращает false
110 Объявляет — FVector LocalViewDir;
112 Объявляет — FTransform WorldToLocalTransform = InLocalToWorldTransform.Inverse();
114 Если (bInPerspectiveView && ViewAlignType != EGizmoElementViewAlignType::PointScreen)
116   Объявляет — FVector LocalViewLocation = WorldToLocalTransform.TransformPosition(InViewLocation);
117   Записывает в LocalViewDir значение InLocalCenter - LocalViewLocation
118   Вызывает LocalViewDir.Normalize()
120 Иначе
122   Объявляет — FVector WorldViewDir = InViewDirection;
123   Записывает в LocalViewDir значение WorldToLocalTransform.GetRotation().RotateVector(WorldViewDir)
124   Вызывает LocalViewDir.Normalize()
127 Если (ViewAlignType == EGizmoElementViewAlignType::PointOnly)
129   Записывает в OutAlignRot значение FQuat::FindBetweenNormals(ViewAlignNormal, -LocalViewDir)
131 Иначе
131   Если (ViewAlignType == EGizmoElementViewAlignType::PointEye || ViewAlignType == EGizmoElementViewAlignType::PointScreen)
133     Объявляет — FVector Right = ViewAlignAxis ^ ViewAlignNormal;
134     Вызывает Right.Normalize()
135     Объявляет — FVector Up = ViewAlignNormal ^ Right;
137     Объявляет — FVector LocalViewUp = WorldToLocalTransform.TransformVectorNoScale(InViewUp);
138     Объявляет — FVector TargetFwd = -LocalViewDir;
139     Объявляет — FVector TargetRight = LocalViewUp ^ TargetFwd;
140     Вызывает TargetRight.Normalize()
141     Объявляет — FVector TargetUp = TargetFwd ^ TargetRight;
143     Записывает в OutAlignRot значение GetAlignRotBetweenCoordSpaces(ViewAlignNormal, Right, Up, TargetFwd, TargetRight, TargetUp)
145   Иначе
145     Если (ViewAlignType == EGizmoElementViewAlignType::Axial)
148       Если ((FMath::Abs(FVector::DotProduct(ViewAlignAxis, -LocalViewDir))) >= ViewAlignAxialMaxCosAngleTol)
150         Возвращает false
153       Объявляет — FVector TargetRight = -LocalViewDir ^ ViewAlignAxis;
154       Вызывает TargetRight.Normalize()
155       Объявляет — FVector TargetNormal = ViewAlignAxis ^ TargetRight;
156       Вызывает TargetNormal.Normalize()
157       Записывает в OutAlignRot значение FQuat::FindBetweenNormals(ViewAlignNormal, TargetNormal)
160 Возвращает true
```

<a id="sym-1443496"></a>

## UGizmoElementBase::ApplyViewDepthOffset

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 163 · function

```
void UGizmoElementBase::ApplyViewDepthOffset(const FSceneView * InView,const double & InViewDepthOffset,FTransform & InOutTransform) const
```

AST · строки 163–169

```
165 Объявляет — bool bIsPerspectiveView;
166 Объявляет — FVector ViewLocation, ViewDirection, ViewUp;
167 Вызывает GizmoElementBaseLocals::GetViewInfo<FSceneView>(InView, ViewLocation, ViewDirection, ViewUp, bIsPerspectiveView)
168 Вызывает ApplyViewDepthOffset(ViewLocation, ViewDirection, bIsPerspectiveView, InViewDepthOffset, InOutTransform)
```

<a id="sym-1443497"></a>

## UGizmoElementBase::ApplyViewDepthOffset

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 171 · function

```
void UGizmoElementBase::ApplyViewDepthOffset(const FVector & InViewLocation,const FVector & InViewDirection,const bool bInIsPerspectiveView,FTransform & InOutTransform) const
```

Передаёт управление ApplyViewDepthOffset с аргументами InViewLocation, InViewDirection, bInIsPerspectiveView, ViewDepthOffset, InOutTransform. Сам вызов записан как отдельная инструкция.

AST · строки 171–174

```
173 Вызывает ApplyViewDepthOffset(InViewLocation, InViewDirection, bInIsPerspectiveView, ViewDepthOffset, InOutTransform)
```

<a id="sym-1443498"></a>

## UGizmoElementBase::ApplyViewDepthOffset

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 176 · function

```
void UGizmoElementBase::ApplyViewDepthOffset(const FVector & InViewLocation,const FVector & InViewDirection,const bool bInIsPerspectiveView,const double & InViewDepthOffset,FTransform & InOutTransform) const
```

AST · строки 176–215

```
178 Если (bInIsPerspectiveView)
181   Объявляет — FVector CameraToObject = InOutTransform.GetLocation() - InViewLocation;
182   Объявляет — const double DistanceToObject = CameraToObject.Length();
185   Объявляет — constexpr double MinDistance = UE_DOUBLE_KINDA_SMALL_NUMBER;
186   Если (DistanceToObject < MinDistance)
189     Вызывает InOutTransform.SetLocation(InViewLocation + InViewDirection * InViewDepthOffset * InOutTransform.GetScale3D().X)
190     Завершает вызов без значения
193   Объявляет — double TargetDistance = DistanceToObject + InViewDepthOffset;
194   Если (TargetDistance <= MinDistance)
197     Записывает в TargetDistance значение MinDistance
201   Объявляет — const double ScaleFactor = TargetDistance / DistanceToObject;
204   Вызывает CameraToObject.Normalize()
207   Вызывает InOutTransform.SetLocation(InViewLocation + CameraToObject * TargetDistance)
208   Вызывает InOutTransform.SetScale3D(InOutTransform.GetScale3D() * ScaleFactor)
210 Иначе
213   Вызывает InOutTransform.SetLocation(InOutTransform.GetLocation() + InViewDirection * InViewDepthOffset)
```

<a id="sym-1443499"></a>

## UGizmoElementBase::VerifyUniformScale

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 217 · function

```
bool UGizmoElementBase::VerifyUniformScale(const FVector & Scale) const
```

AST · строки 217–232

```
219 Если (!FMath::IsNearlyEqual(Scale.X, Scale.Y, KINDA_SMALL_NUMBER) || !FMath::IsNearlyEqual(Scale.X, Scale.Z, KINDA_SMALL_NUMBER))
222   Объявляет — static bool bNonUniformScaleWarning = true;
223   Если (bNonUniformScaleWarning)
225     Вызывает UE_LOGF(LogGizmoElementBase, Warning, "Gizmo element library view-dependent alignment does not currently support non-uniform scale (%f %f %f).", Scale.X, Scale.Y, Scale.Z)
227     Записывает в bNonUniformScaleWarning значение false
229   Возвращает false
231 Возвращает true
```

<a id="sym-1443500"></a>

## UGizmoElementBase::GetAlignRotBetweenCoordSpaces

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 234 · function

```
FQuat UGizmoElementBase::GetAlignRotBetweenCoordSpaces(FVector SourceForward,FVector SourceRight,FVector SourceUp,FVector TargetForward,FVector TargetRight,FVector TargetUp) const
```

AST · строки 234–252

```
236 Объявляет — FMatrix SourceToCanonical( FPlane(SourceForward.X, SourceRight.X, SourceUp.X, 0.0), FPlane(SourceForward.Y, SourceRight.Y, SourceUp.Y, 0.0), FPlane(SourceForward.Z, SourceRight.Z, SourceUp.Z, 0.0), FPlane::ZeroVector);
242 Объявляет — FMatrix CanonicalToTarget( FPlane(TargetForward.X, TargetForward.Y, TargetForward.Z, 0.0), FPlane(TargetRight.X, TargetRight.Y, TargetRight.Z, 0.0), FPlane(TargetUp.X, TargetUp.Y, TargetUp.Z, 0.0), FPlane::ZeroVector);
248 Объявляет — FMatrix SourceToTarget = SourceToCanonical * CanonicalToTarget;
249 Объявляет — FQuat Result = SourceToTarget.ToQuat();
250 Вызывает Result.Normalize()
251 Возвращает Result
```

<a id="sym-1443501"></a>

## UGizmoElementBase::GetEnabledForInteractionState

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 254 · function

```
bool UGizmoElementBase::GetEnabledForInteractionState(const EGizmoElementInteractionState InElementInteractionState) const
```

AST · строки 254–278

```
256 Если (bEnabled)
258   Выбор ветви — switch (InElementInteractionState)
260     Ветка EGizmoElementInteractionState::None
261       Возвращает bEnabledForDefaultState
263     Ветка EGizmoElementInteractionState::Hovering
264       Возвращает bEnabledForHoveringState
266     Ветка EGizmoElementInteractionState::Interacting
267       Возвращает bEnabledForInteractingState
269     Ветка EGizmoElementInteractionState::Selected
270       Возвращает bEnabledForSelectedState
272     Ветка EGizmoElementInteractionState::Subdued
273       Возвращает bEnabledForSubduedState
277 Возвращает false
```

<a id="sym-1443502"></a>

## UGizmoElementBase::GetEnabledForViewProjection

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 280 · function

```
bool UGizmoElementBase::GetEnabledForViewProjection(bool bIsPerspectiveProjection) const
```

AST · строки 280–295

```
282 Если (bEnabled)
284   Если (bIsPerspectiveProjection)
286     Возвращает bEnabledForPerspectiveProjection
288   Иначе
290     Возвращает bEnabledForOrthographicProjection
294 Возвращает false
```

<a id="sym-1443503"></a>

## UGizmoElementBase::ForEachSubElement

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 297 · function

```
void UGizmoElementBase::ForEachSubElement(const TFunctionRef<void (UGizmoElementBase *)> & InFunc)
```

AST · строки 297–306

```
299 Перебор — for (UGizmoElementBase* Element : GetSubElements())
301   Если (Element)
303     Вызывает InFunc(Element)
```

<a id="sym-1443504"></a>

## UGizmoElementBase::ForEachSubElementRecursive

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 308 · function

```
void UGizmoElementBase::ForEachSubElementRecursive(const TFunctionRef<void (UGizmoElementBase *)> & InFunc) const
```

AST · строки 308–321

```
310 Объявляет — TArray<TObjectPtr<UGizmoElementBase>> SubElements;
311 Если (GetSubElementsRecursive(SubElements))
313   Перебор — for (UGizmoElementBase* Element : SubElements)
315     Если (Element)
317       Вызывает InFunc(Element)
```

<a id="sym-1443505"></a>

## UGizmoElementBase::ForEachSubElementRecursive

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 323 · function

```
void UGizmoElementBase::ForEachSubElementRecursive(const TFunctionRef<void (UGizmoElementBase *)> & InFunc,const uint32 InPartId) const
```

AST · строки 323–336

```
325 Объявляет — TArray<TObjectPtr<UGizmoElementBase>> SubElements;
326 Если (GetSubElementsRecursive(SubElements, InPartId))
328   Перебор — for (UGizmoElementBase* Element : SubElements)
330     Если (Element)
332       Вызывает InFunc(Element)
```

<a id="sym-1443506"></a>

## UGizmoElementBase::GetSubElements

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 338 · function

```
TConstArrayView<TObjectPtr<UGizmoElementBase>> UGizmoElementBase::GetSubElements() const
```

AST · строки 338–342

```
341 Возвращает { }
```

<a id="sym-1443507"></a>

## UGizmoElementBase::GetSubElementsRecursive

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 344 · function

```
bool UGizmoElementBase::GetSubElementsRecursive(TArray<TObjectPtr<UGizmoElementBase>> & OutElements) const
```

AST · строки 344–357

```
346 Вызывает OutElements.Append(GetSubElements())
348 Перебор — for (const TObjectPtr<UGizmoElementBase>& Element : GetSubElements())
350   Если (Element)
352     Вызывает Element->GetSubElementsRecursive(OutElements)
356 Возвращает !OutElements.IsEmpty()
```

<a id="sym-1443508"></a>

## UGizmoElementBase::GetSubElementsRecursive

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 359 · function

```
bool UGizmoElementBase::GetSubElementsRecursive(TArray<TObjectPtr<UGizmoElementBase>> & OutElements,const uint32 InPartId) const
```

AST · строки 359–375

```
361 Перебор — for (const TObjectPtr<UGizmoElementBase>& Element : GetSubElements())
363   Если (Element)
365     Если (Element->GetPartIdentifier() == InPartId)
367       Вызывает OutElements.Add(Element)
370     Вызывает Element->GetSubElementsRecursive(OutElements, InPartId)
374 Возвращает !OutElements.IsEmpty()
```

<a id="sym-1443509"></a>

## UGizmoElementBase::IsVisible

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 377 · function

```
bool UGizmoElementBase::IsVisible(const FSceneView * View,EViewInteractionState InCurrentViewInteractionState,EGizmoElementInteractionState InCurrentInteractionState,const FTransform & InLocalToWorldTransform,const FVector & InLocalCenter) const
```

AST · строки 377–389

```
384 Возвращает (GetVisibleState() && (!IsVisibleFunction.IsSet() || IsVisibleFunction(View, InCurrentViewInteractionState, InCurrentInteractionState, InLocalToWorldTransform, InLocalCenter)) && GetEnabledForInteractionState(InCurrentInteractionState) && GetEnabledForViewProjection(View->IsPerspectiveProjection()) && GetViewDependentVisibility(View, InLocalToWorldTransform, InLocalCenter))
```

<a id="sym-1443510"></a>

## UGizmoElementBase::IsVisible

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 391 · function

```
bool UGizmoElementBase::IsVisible(const FSceneView * View,EGizmoElementInteractionState InCurrentInteractionState,const FTransform & InLocalToWorldTransform,const FVector & InLocalCenter) const
```

Возвращает результат IsVisible с аргументами View, EViewInteractionState::All, InCurrentInteractionState, InLocalToWorldTransform, InLocalCenter. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 391–396

```
395 Возвращает IsVisible(View, EViewInteractionState::All, InCurrentInteractionState, InLocalToWorldTransform, InLocalCenter)
```

<a id="sym-1443511"></a>

## UGizmoElementBase::IsHittable

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 398 · function

```
bool UGizmoElementBase::IsHittable(const UGizmoViewContext * ViewContext,const FTransform & InLocalToWorldTransform,const FVector & InLocalCenter) const
```

AST · строки 398–405

```
400 Возвращает (GetHittableState() && (!IsHittableFunction.IsSet() || IsHittableFunction(ViewContext, InLocalToWorldTransform, InLocalCenter)) && GetEnabledForInteractionState(EGizmoElementInteractionState::None) && GetEnabledForViewProjection(ViewContext->IsPerspectiveProjection()) && (!GetVisibleState() || GetViewDependentVisibility(ViewContext, InLocalToWorldTransform, InLocalCenter)))
```

<a id="sym-1443512"></a>

## UGizmoElementBase::UpdateRenderState

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 407 · function

```
bool UGizmoElementBase::UpdateRenderState(IToolsContextRenderAPI * RenderAPI,const FVector & InLocalCenter,FRenderTraversalState & InOutRenderState)
```

AST · строки 407–412

```
409 Объявляет — FQuat AlignRot;
410 Объявляет — bool bHasAlignRot;
411 Возвращает UpdateRenderState(RenderAPI, InLocalCenter, InOutRenderState, bHasAlignRot, AlignRot)
```

<a id="sym-1443513"></a>

## UGizmoElementBase::UpdateRenderState

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 414 · function

```
bool UGizmoElementBase::UpdateRenderState(IToolsContextRenderAPI * RenderAPI,const FVector & InLocalCenter,FRenderTraversalState & InOutRenderState,bool & bOutHasAlignRot,FQuat & OutAlignRot)
```

AST · строки 414–448

```
416 Вызывает check(RenderAPI)
417 Объявляет — const FSceneView* View = RenderAPI->GetSceneView();
418 Вызывает check(View)
420 Записывает в OutAlignRot значение FQuat::Identity
421 Записывает в bOutHasAlignRot значение false
423 Если (InOutRenderState.InteractionState == EGizmoElementInteractionState::None)
425   Записывает в InOutRenderState.InteractionState значение ElementInteractionState
428 Вызывает InOutRenderState.MeshRenderState.Update(MeshRenderAttributes)
430 Если (IsVisible(View, RenderAPI->GetViewInteractionState(), InOutRenderState.InteractionState, InOutRenderState.LocalToWorldTransform, InLocalCenter))
432   Объявляет — bool bIsPerspectiveView;
433   Объявляет — FVector ViewLocation, ViewDirection, ViewUp;
434   Вызывает GizmoElementBaseLocals::GetViewInfo<FSceneView>(View, ViewLocation, ViewDirection, ViewUp, bIsPerspectiveView)
435   Записывает в bOutHasAlignRot значение GetViewAlignRot(ViewLocation, ViewDirection, ViewUp, bIsPerspectiveView, InOutRenderState.LocalToWorldTransform, InLocalCenter, OutAlignRot)
437   Записывает в InOutRenderState.LocalToWorldTransform значение FTransform(OutAlignRot, InLocalCenter) * InOutRenderState.LocalToWorldTransform
439   Если (!FMath::IsNearlyZero(ViewDepthOffset))
441     Вызывает ApplyViewDepthOffset(ViewLocation, ViewDirection, bIsPerspectiveView, InOutRenderState.LocalToWorldTransform)
444   Возвращает true
447 Возвращает false
```

<a id="sym-1443514"></a>

## UGizmoElementBase::UpdateLineTraceState

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 450 · function

```
bool UGizmoElementBase::UpdateLineTraceState(const UGizmoViewContext * ViewContext,const FVector & InLocalCenter,FLineTraceTraversalState & InOutRenderState)
```

AST · строки 450–455

```
452 Объявляет — FQuat AlignQuat;
453 Объявляет — bool bHasAlignRot;
454 Возвращает UpdateLineTraceState(ViewContext, InLocalCenter, InOutRenderState, bHasAlignRot, AlignQuat)
```

<a id="sym-1443515"></a>

## UGizmoElementBase::UpdateLineTraceState

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 457 · function

```
bool UGizmoElementBase::UpdateLineTraceState(const UGizmoViewContext * ViewContext,const FVector & InLocalCenter,FLineTraceTraversalState & InOutLineTraceState,bool & bOutHasAlignRot,FQuat & OutAlignRot)
```

AST · строки 457–482

```
459 Вызывает check(ViewContext)
461 Записывает в OutAlignRot значение FQuat::Identity
462 Записывает в bOutHasAlignRot значение false
464 Если (IsHittable(ViewContext, InOutLineTraceState.LocalToWorldTransform, InLocalCenter))
466   Объявляет — bool bIsPerspectiveView;
467   Объявляет — FVector ViewLocation, ViewDirection, ViewUp;
468   Вызывает GizmoElementBaseLocals::GetViewInfo<UGizmoViewContext>(ViewContext, ViewLocation, ViewDirection, ViewUp, bIsPerspectiveView)
469   Записывает в bOutHasAlignRot значение GetViewAlignRot(ViewLocation, ViewDirection, ViewUp, bIsPerspectiveView, InOutLineTraceState.LocalToWorldTransform, InLocalCenter, OutAlignRot)
471   Записывает в InOutLineTraceState.LocalToWorldTransform значение FTransform(OutAlignRot, InLocalCenter) * InOutLineTraceState.LocalToWorldTransform
473   Если (!FMath::IsNearlyZero(ViewDepthOffset))
475     Вызывает ApplyViewDepthOffset(ViewLocation, ViewDirection, bIsPerspectiveView, InOutLineTraceState.LocalToWorldTransform)
478   Возвращает true
481 Возвращает false
```

<a id="sym-1443516"></a>

## UGizmoElementBase::MakeRayHit

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 484 · function

```
FInputRayHit UGizmoElementBase::MakeRayHit(const double InHitDepth,FLineTraceOutput & OutLineTraceOutput)
```

AST · строки 484–493

```
486 Объявляет — FInputRayHit Hit(static_cast<float>(InHitDepth));
487 Вызывает Hit.SetHitObject(this)
488 Записывает в Hit.HitIdentifier значение PartIdentifier
490 Записывает в OutLineTraceOutput.HitPriority значение HitPriority
492 Возвращает Hit
```

<a id="sym-1443517"></a>

## UGizmoElementBase::GetVisibleState

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 495 · function

```
bool UGizmoElementBase::GetVisibleState() const
```

AST · строки 495–498

```
497 Возвращает (static_cast<uint8>(ElementState) & static_cast<uint8>(EGizmoElementState::Visible))
```

<a id="sym-1443518"></a>

## UGizmoElementBase::FRenderTraversalState::Initialize

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 500 · function

```
void UGizmoElementBase::FRenderTraversalState::Initialize(const UE::GizmoRenderingUtil::ISceneViewInterface & InView,const FTransform & InTransform,const double InDPIScale)
```

Границы Ctags · строки 500–504

```
502 Записывает в LocalToWorldTransform значение InTransform
503 Записывает в PixelToWorldScale значение UE::GizmoRenderingUtil::CalculateViewDependentScaleAndFlatten(&InView, InTransform.GetLocation(), 0.5, FlattenScale) * InDPIScale
```

<a id="sym-1443519"></a>

## UGizmoElementBase::FRenderTraversalState::Initialize

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 507 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void UGizmoElementBase::FRenderTraversalState::Initialize(const FSceneView * InSceneView,FTransform InTransform,const double InDPIScale)
```

Границы Ctags · строки 507–511

```
509 Объявляет — UE::GizmoRenderingUtil::FSceneViewWrapper Wrapper(*InSceneView);
510 Вызывает Initialize(Wrapper, InTransform, InDPIScale)
```

<a id="sym-1443520"></a>

## UGizmoElementBase::FRenderTraversalState::SafeFlattenMatrix

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 514 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS FScaleMatrix UGizmoElementBase::FRenderTraversalState::SafeFlattenMatrix() const
```

Возвращает результат SafeFlattenMatrix с аргументами LocalToWorldTransform. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 514–517

```
516 Возвращает SafeFlattenMatrix(LocalToWorldTransform)
```

<a id="sym-1443521"></a>

## UGizmoElementBase::FRenderTraversalState::SafeFlattenMatrix

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 519 · function

```
FScaleMatrix UGizmoElementBase::FRenderTraversalState::SafeFlattenMatrix(const FTransform & InLocalToWorldTransform) const
```

Границы Ctags · строки 519–526

```
521 Если (GizmoElementBaseLocals::CVarAllowFlattenedRendering.GetValueOnAnyThread() && InLocalToWorldTransform.GetRotation().IsIdentity())
523   Возвращает FScaleMatrix(FlattenScale)
525 Возвращает FScaleMatrix(FVector::One())
```

<a id="sym-1443522"></a>

## UGizmoElementBase::FLineTraceTraversalState::Initialize

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 528 · function

```
void UGizmoElementBase::FLineTraceTraversalState::Initialize(const UGizmoViewContext * InGizmoViewContext,FTransform InTransform)
```

Границы Ctags · строки 528–537

```
530 Вызывает check(InGizmoViewContext)
532 Записывает в LocalToWorldTransform значение InTransform
533 Записывает в bIsPerspectiveProjection значение InGizmoViewContext->IsPerspectiveProjection()
535 Объявляет — constexpr bool bUseDPIScaleFromViewContext = true;
536 Записывает в PixelToWorldScale значение UE::GizmoRenderingUtil::CalculateLocalPixelToWorldScale<double>(InGizmoViewContext, InTransform.GetLocation(), bUseDPIScaleFromViewContext)
```

<a id="sym-1443523"></a>

## UGizmoElementBase::DrawHUD

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 539 · function

```
void UGizmoElementBase::DrawHUD(FCanvas * Canvas,IToolsContextRenderAPI * RenderAPI,const FRenderTraversalState & RenderState)
```

AST · строки 539–542

```
540 Пустое тело функции.
```

<a id="sym-1443524"></a>

## UGizmoElementBase::LineTrace

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 544 · function

```
FInputRayHit UGizmoElementBase::LineTrace(const UGizmoViewContext * ViewContext,const FLineTraceTraversalState & LineTraceState,const FVector & RayOrigin,const FVector & RayDirection)
```

AST · строки 544–548

```
546 Объявляет — FLineTraceOutput Unused;
547 Возвращает LineTrace(ViewContext, LineTraceState, RayOrigin, RayDirection, Unused)
```

<a id="sym-1443525"></a>

## UGizmoElementBase::SetVisibleState

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 550 · function

```
void UGizmoElementBase::SetVisibleState(bool bVisible)
```

AST · строки 550–553

```
552 Записывает в ElementState значение (bVisible ? ElementState | EGizmoElementState::Visible : ElementState & (~EGizmoElementState::Visible))
```

<a id="sym-1443526"></a>

## UGizmoElementBase::GetHittableState

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 555 · function

```
bool UGizmoElementBase::GetHittableState() const
```

AST · строки 555–558

```
557 Возвращает (static_cast<uint8>(ElementState) & static_cast<uint8>(EGizmoElementState::Hittable))
```

<a id="sym-1443527"></a>

## UGizmoElementBase::SetHitPriority

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 560 · function

```
void UGizmoElementBase::SetHitPriority(const int32 InHitPriority)
```

Выполняет присваивание HitPriority из InHitPriority. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 560–563

```
562 Записывает в HitPriority значение InHitPriority
```

<a id="sym-1443528"></a>

## UGizmoElementBase::GetHitPriority

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 565 · function

```
int32 UGizmoElementBase::GetHitPriority() const
```

AST · строки 565–568

```
567 Возвращает HitPriority
```

<a id="sym-1443529"></a>

## UGizmoElementBase::SetHittableState

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 570 · function

```
void UGizmoElementBase::SetHittableState(bool bHittable)
```

AST · строки 570–573

```
572 Записывает в ElementState значение (bHittable ? ElementState | EGizmoElementState::Hittable : ElementState & (~EGizmoElementState::Hittable))
```

<a id="sym-1443530"></a>

## UGizmoElementBase::SetEnabled

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 575 · function

```
void UGizmoElementBase::SetEnabled(bool InEnabled)
```

Выполняет присваивание bEnabled из InEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 575–578

```
577 Записывает в bEnabled значение InEnabled
```

<a id="sym-1443531"></a>

## UGizmoElementBase::GetEnabled

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 580 · function

```
bool UGizmoElementBase::GetEnabled() const
```

AST · строки 580–583

```
582 Возвращает bEnabled
```

<a id="sym-1443532"></a>

## UGizmoElementBase::SetEnabledForPerspectiveProjection

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 585 · function

```
void UGizmoElementBase::SetEnabledForPerspectiveProjection(bool bInEnabledForPerspectiveProjection)
```

Выполняет присваивание bEnabledForPerspectiveProjection из bInEnabledForPerspectiveProjection. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 585–588

```
587 Записывает в bEnabledForPerspectiveProjection значение bInEnabledForPerspectiveProjection
```

<a id="sym-1443533"></a>

## UGizmoElementBase::GetEnabledForPerspectiveProjection

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 590 · function

```
bool UGizmoElementBase::GetEnabledForPerspectiveProjection()
```

AST · строки 590–593

```
592 Возвращает bEnabledForPerspectiveProjection
```

<a id="sym-1443534"></a>

## UGizmoElementBase::SetEnabledInOrthographicProjection

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 595 · function

```
void UGizmoElementBase::SetEnabledInOrthographicProjection(bool bInEnabledForOrthographicProjection)
```

Выполняет присваивание bEnabledForOrthographicProjection из bInEnabledForOrthographicProjection. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 595–598

```
597 Записывает в bEnabledForOrthographicProjection значение bInEnabledForOrthographicProjection
```

<a id="sym-1443535"></a>

## UGizmoElementBase::GetEnabledInOrthographicProjection

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 600 · function

```
bool UGizmoElementBase::GetEnabledInOrthographicProjection()
```

AST · строки 600–603

```
602 Возвращает bEnabledForOrthographicProjection
```

<a id="sym-1443536"></a>

## UGizmoElementBase::SetEnabledForDefaultState

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 605 · function

```
void UGizmoElementBase::SetEnabledForDefaultState(bool bInEnabledForDefaultState)
```

Выполняет присваивание bEnabledForDefaultState из bInEnabledForDefaultState. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 605–608

```
607 Записывает в bEnabledForDefaultState значение bInEnabledForDefaultState
```

<a id="sym-1443537"></a>

## UGizmoElementBase::GetEnabledForDefaultState

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 610 · function

```
bool UGizmoElementBase::GetEnabledForDefaultState()
```

AST · строки 610–613

```
612 Возвращает bEnabledForDefaultState
```

<a id="sym-1443538"></a>

## UGizmoElementBase::SetEnabledForHoveringState

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 615 · function

```
void UGizmoElementBase::SetEnabledForHoveringState(bool bInEnabledForHoveringState)
```

Выполняет присваивание bEnabledForHoveringState из bInEnabledForHoveringState. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 615–618

```
617 Записывает в bEnabledForHoveringState значение bInEnabledForHoveringState
```

<a id="sym-1443539"></a>

## UGizmoElementBase::GetEnabledForHoveringState

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 620 · function

```
bool UGizmoElementBase::GetEnabledForHoveringState()
```

AST · строки 620–623

```
622 Возвращает bEnabledForHoveringState
```

<a id="sym-1443540"></a>

## UGizmoElementBase::SetEnabledForInteractingState

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 625 · function

```
void UGizmoElementBase::SetEnabledForInteractingState(bool bInEnabledForInteractingState)
```

Выполняет присваивание bEnabledForInteractingState из bInEnabledForInteractingState. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 625–628

```
627 Записывает в bEnabledForInteractingState значение bInEnabledForInteractingState
```

<a id="sym-1443541"></a>

## UGizmoElementBase::GetEnabledForInteractingState

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 630 · function

```
bool UGizmoElementBase::GetEnabledForInteractingState()
```

AST · строки 630–633

```
632 Возвращает bEnabledForInteractingState
```

<a id="sym-1443542"></a>

## UGizmoElementBase::SetEnabledForSelectedState

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 635 · function

```
void UGizmoElementBase::SetEnabledForSelectedState(bool bInEnabledForSelectedState)
```

Выполняет присваивание bEnabledForSelectedState из bInEnabledForSelectedState. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 635–638

```
637 Записывает в bEnabledForSelectedState значение bInEnabledForSelectedState
```

<a id="sym-1443543"></a>

## UGizmoElementBase::GetEnabledForSelectedState

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 640 · function

```
bool UGizmoElementBase::GetEnabledForSelectedState()
```

AST · строки 640–643

```
642 Возвращает bEnabledForSelectedState
```

<a id="sym-1443544"></a>

## UGizmoElementBase::SetEnabledForSubduedState

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 645 · function

```
void UGizmoElementBase::SetEnabledForSubduedState(bool bInEnabledForSubduedState)
```

Выполняет присваивание bEnabledForSubduedState из bInEnabledForSubduedState. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 645–648

```
647 Записывает в bEnabledForSubduedState значение bInEnabledForSubduedState
```

<a id="sym-1443545"></a>

## UGizmoElementBase::GetEnabledForSubduedState

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 650 · function

```
bool UGizmoElementBase::GetEnabledForSubduedState()
```

AST · строки 650–653

```
652 Возвращает bEnabledForSubduedState
```

<a id="sym-1443546"></a>

## UGizmoElementBase::SetIsVisibleFunction

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 655 · function

```
void UGizmoElementBase::SetIsVisibleFunction(TUniqueFunction<bool (const FSceneView * InView,EViewInteractionState InCurrentViewInteractionState,EGizmoElementInteractionState InCurrentInteractionState,const FTransform & InLocalToWorldTransform,const FVector & InLocalCenter)> && InIsVisibleFunction)
```

AST · строки 655–660

```
659 Записывает в IsVisibleFunction значение MoveTemp(InIsVisibleFunction)
```

<a id="sym-1443547"></a>

## UGizmoElementBase::SetIsHittableFunction

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 662 · function

```
void UGizmoElementBase::SetIsHittableFunction(TUniqueFunction<bool (const UGizmoViewContext * InViewContext,const FTransform & InLocalToWorldTransform,const FVector & InLocalCenter)> && InIsHittableFunction)
```

AST · строки 662–666

```
665 Записывает в IsHittableFunction значение MoveTemp(InIsHittableFunction)
```

<a id="sym-1443548"></a>

## UGizmoElementBase::SetPartIdentifier

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 668 · function

```
void UGizmoElementBase::SetPartIdentifier(uint32 InPartIdentifier)
```

Выполняет присваивание PartIdentifier из InPartIdentifier. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 668–671

```
670 Записывает в PartIdentifier значение InPartIdentifier
```

<a id="sym-1443549"></a>

## UGizmoElementBase::GetPartIdentifier

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 673 · function

```
uint32 UGizmoElementBase::GetPartIdentifier()
```

AST · строки 673–676

```
675 Возвращает PartIdentifier
```

<a id="sym-1443550"></a>

## UGizmoElementBase::GetPartIdentifier

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 678 · function

```
uint32 UGizmoElementBase::GetPartIdentifier() const
```

AST · строки 678–681

```
680 Возвращает PartIdentifier
```

<a id="sym-1443551"></a>

## UGizmoElementBase::SetPartIdentifier

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 683 · function

```
void UGizmoElementBase::SetPartIdentifier(uint32 InPartId,const bool bInOverrideUnsetChildren,const bool bInOverrideSet)
```

AST · строки 683–690

```
685 Если (bInOverrideSet || GetPartIdentifier() == 0)
688   Вызывает SetPartIdentifier(InPartId)
```

<a id="sym-1443552"></a>

## UGizmoElementBase::FindPartElement

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 692 · function

```
UGizmoElementBase * UGizmoElementBase::FindPartElement(const uint32 InPartId)
```

AST · строки 692–700

```
694 Если (GetPartIdentifier() == InPartId)
696   Возвращает this
699 Возвращает nullptr
```

<a id="sym-1443553"></a>

## UGizmoElementBase::FindPartElement

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 702 · function

```
const UGizmoElementBase * UGizmoElementBase::FindPartElement(const uint32 InPartId) const
```

AST · строки 702–710

```
704 Если (GetPartIdentifier() == InPartId)
706   Возвращает this
709 Возвращает nullptr
```

<a id="sym-1443554"></a>

## UGizmoElementBase::SetElementState

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 712 · function

```
void UGizmoElementBase::SetElementState(EGizmoElementState InElementState)
```

Выполняет присваивание ElementState из InElementState. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 712–715

```
714 Записывает в ElementState значение InElementState
```

<a id="sym-1443555"></a>

## UGizmoElementBase::GetElementState

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 717 · function

```
EGizmoElementState UGizmoElementBase::GetElementState() const
```

AST · строки 717–720

```
719 Возвращает ElementState
```

<a id="sym-1443556"></a>

## UGizmoElementBase::SetElementInteractionState

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 722 · function

```
void UGizmoElementBase::SetElementInteractionState(EGizmoElementInteractionState InElementInteractionState)
```

Выполняет присваивание ElementInteractionState из InElementInteractionState. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 722–725

```
724 Записывает в ElementInteractionState значение InElementInteractionState
```

<a id="sym-1443557"></a>

## UGizmoElementBase::GetElementInteractionState

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 727 · function

```
EGizmoElementInteractionState UGizmoElementBase::GetElementInteractionState() const
```

AST · строки 727–730

```
729 Возвращает ElementInteractionState
```

<a id="sym-1443558"></a>

## UGizmoElementBase::UpdatePartHittableState

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 733 · function

```
bool UGizmoElementBase::UpdatePartHittableState(bool bHittable,uint32 InPartIdentifier)
```

Возвращает результат UpdatePartHittableState с аргументами bHittable, InPartIdentifier, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 733–736

```
735 Возвращает UpdatePartHittableState(bHittable, InPartIdentifier, false)
```

<a id="sym-1443559"></a>

## UGizmoElementBase::UpdatePartHittableState

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 738 · function

```
bool UGizmoElementBase::UpdatePartHittableState(bool bHittable,uint32 InPartIdentifier,bool bInAllowMultipleElements)
```

AST · строки 738–747

```
740 Если (InPartIdentifier != PartIdentifier)
742   Возвращает false
745 Вызывает SetHittableState(bHittable)
746 Возвращает true
```

<a id="sym-1443560"></a>

## UGizmoElementBase::GetPartHittableState

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 749 · function

```
TOptional<bool> UGizmoElementBase::GetPartHittableState(uint32 InPartIdentifier) const
```

AST · строки 749–752

```
751 Возвращает InPartIdentifier == PartIdentifier ? TOptional<bool>(GetHittableState()) : TOptional<bool>()
```

<a id="sym-1443561"></a>

## UGizmoElementBase::UpdatePartVisibleState

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 754 · function

```
bool UGizmoElementBase::UpdatePartVisibleState(bool bVisible,uint32 InPartIdentifier)
```

Возвращает результат UpdatePartVisibleState с аргументами bVisible, InPartIdentifier, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 754–757

```
756 Возвращает UpdatePartVisibleState(bVisible, InPartIdentifier, false)
```

<a id="sym-1443562"></a>

## UGizmoElementBase::UpdatePartVisibleState

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 759 · function

```
bool UGizmoElementBase::UpdatePartVisibleState(bool bVisible,uint32 InPartIdentifier,bool bInAllowMultipleElements)
```

AST · строки 759–768

```
761 Если (InPartIdentifier != PartIdentifier)
763   Возвращает false
766 Вызывает SetVisibleState(bVisible)
767 Возвращает true
```

<a id="sym-1443563"></a>

## UGizmoElementBase::GetPartVisibleState

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 770 · function

```
TOptional<bool> UGizmoElementBase::GetPartVisibleState(uint32 InPartIdentifier) const
```

AST · строки 770–773

```
772 Возвращает InPartIdentifier == PartIdentifier ? TOptional<bool>(GetVisibleState()) : TOptional<bool>()
```

<a id="sym-1443564"></a>

## UGizmoElementBase::UpdatePartInteractionState

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 775 · function

```
bool UGizmoElementBase::UpdatePartInteractionState(EGizmoElementInteractionState InInteractionState,uint32 InPartIdentifier)
```

Возвращает результат UpdatePartInteractionState с аргументами InInteractionState, InPartIdentifier, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 775–778

```
777 Возвращает UpdatePartInteractionState(InInteractionState, InPartIdentifier, false)
```

<a id="sym-1443565"></a>

## UGizmoElementBase::UpdatePartInteractionState

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 780 · function

```
bool UGizmoElementBase::UpdatePartInteractionState(EGizmoElementInteractionState InInteractionState,uint32 InPartIdentifier,bool bInAllowMultipleElements)
```

AST · строки 780–789

```
782 Если (InPartIdentifier != PartIdentifier)
784   Возвращает false
787 Записывает в ElementInteractionState значение InInteractionState
788 Возвращает true
```

<a id="sym-1443566"></a>

## UGizmoElementBase::GetPartInteractionState

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 791 · function

```
TOptional<EGizmoElementInteractionState> UGizmoElementBase::GetPartInteractionState(uint32 InPartIdentifier) const
```

AST · строки 791–799

```
793 Если (InPartIdentifier == PartIdentifier)
795   Возвращает TOptional<EGizmoElementInteractionState>(GetElementInteractionState())
798 Возвращает TOptional<EGizmoElementInteractionState>()
```

<a id="sym-1443567"></a>

## UGizmoElementBase::SetViewDependentType

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 801 · function

```
void UGizmoElementBase::SetViewDependentType(EGizmoElementViewDependentType InViewDependentType)
```

Выполняет присваивание ViewDependentType из InViewDependentType. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 801–804

```
803 Записывает в ViewDependentType значение InViewDependentType
```

<a id="sym-1443568"></a>

## UGizmoElementBase::GetViewDependentType

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 806 · function

```
EGizmoElementViewDependentType UGizmoElementBase::GetViewDependentType() const
```

AST · строки 806–809

```
808 Возвращает ViewDependentType
```

<a id="sym-1443569"></a>

## UGizmoElementBase::SetViewDependentAngleTol

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 811 · function

```
void UGizmoElementBase::SetViewDependentAngleTol(float InAngleTol)
```

AST · строки 811–816

```
813 Записывает в ViewDependentAngleTol значение InAngleTol
814 Записывает в ViewDependentAxialMaxCosAngleTol значение FMath::Abs(FMath::Cos(ViewDependentAngleTol))
815 Записывает в ViewDependentPlanarMinCosAngleTol значение FMath::Abs(FMath::Cos(HALF_PI + ViewDependentAngleTol))
```

<a id="sym-1443570"></a>

## UGizmoElementBase::GetViewDependentAngleTol

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 818 · function

```
float UGizmoElementBase::GetViewDependentAngleTol() const
```

AST · строки 818–821

```
820 Возвращает ViewDependentAngleTol
```

<a id="sym-1443571"></a>

## UGizmoElementBase::SetViewDependentAxis

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 823 · function

```
void UGizmoElementBase::SetViewDependentAxis(FVector InViewDependentAxis)
```

AST · строки 823–827

```
825 Записывает в ViewDependentAxis значение InViewDependentAxis
826 Вызывает ViewDependentAxis.Normalize()
```

<a id="sym-1443572"></a>

## UGizmoElementBase::GetViewDependentAxis

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 829 · function

```
FVector UGizmoElementBase::GetViewDependentAxis() const
```

AST · строки 829–832

```
831 Возвращает ViewDependentAxis
```

<a id="sym-1443573"></a>

## UGizmoElementBase::SetViewAlignType

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 834 · function

```
void UGizmoElementBase::SetViewAlignType(EGizmoElementViewAlignType InViewAlignType)
```

Выполняет присваивание ViewAlignType из InViewAlignType. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 834–837

```
836 Записывает в ViewAlignType значение InViewAlignType
```

<a id="sym-1443574"></a>

## UGizmoElementBase::GetViewAlignType

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 839 · function

```
EGizmoElementViewAlignType UGizmoElementBase::GetViewAlignType() const
```

AST · строки 839–842

```
841 Возвращает ViewAlignType
```

<a id="sym-1443575"></a>

## UGizmoElementBase::SetViewAlignAxis

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 844 · function

```
void UGizmoElementBase::SetViewAlignAxis(FVector InViewAlignAxis)
```

AST · строки 844–848

```
846 Записывает в ViewAlignAxis значение InViewAlignAxis
847 Вызывает ViewAlignAxis.Normalize()
```

<a id="sym-1443576"></a>

## UGizmoElementBase::GetViewAlignAxis

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 850 · function

```
FVector UGizmoElementBase::GetViewAlignAxis() const
```

AST · строки 850–853

```
852 Возвращает ViewAlignAxis
```

<a id="sym-1443577"></a>

## UGizmoElementBase::SetViewAlignNormal

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 855 · function

```
void UGizmoElementBase::SetViewAlignNormal(FVector InViewAlignNormal)
```

AST · строки 855–859

```
857 Записывает в ViewAlignNormal значение InViewAlignNormal
858 Вызывает ViewAlignNormal.Normalize()
```

<a id="sym-1443578"></a>

## UGizmoElementBase::GetViewAlignNormal

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 861 · function

```
FVector UGizmoElementBase::GetViewAlignNormal() const
```

AST · строки 861–864

```
863 Возвращает ViewAlignNormal
```

<a id="sym-1443579"></a>

## UGizmoElementBase::SetViewAlignAxialAngleTol

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 866 · function

```
void UGizmoElementBase::SetViewAlignAxialAngleTol(float InAngleTol)
```

AST · строки 866–870

```
868 Записывает в ViewAlignAxialAngleTol значение InAngleTol
869 Записывает в ViewAlignAxialMaxCosAngleTol значение FMath::Abs(FMath::Cos(ViewAlignAxialAngleTol))
```

<a id="sym-1443580"></a>

## UGizmoElementBase::GetViewAlignAxialAngleTol

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 872 · function

```
float UGizmoElementBase::GetViewAlignAxialAngleTol() const
```

AST · строки 872–875

```
874 Возвращает ViewAlignAxialAngleTol
```

<a id="sym-1443581"></a>

## UGizmoElementBase::SetViewDepthOffset

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 877 · function

```
void UGizmoElementBase::SetViewDepthOffset(float InViewDepthOffset)
```

Выполняет присваивание ViewDepthOffset из InViewDepthOffset. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 877–880

```
879 Записывает в ViewDepthOffset значение InViewDepthOffset
```

<a id="sym-1443582"></a>

## UGizmoElementBase::GetViewDepthOffset

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 882 · function

```
float UGizmoElementBase::GetViewDepthOffset() const
```

AST · строки 882–885

```
884 Возвращает ViewDepthOffset
```

<a id="sym-1443583"></a>

## UGizmoElementBase::SetPixelHitDistanceThreshold

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 887 · function

```
void UGizmoElementBase::SetPixelHitDistanceThreshold(float InPixelHitDistanceThreshold)
```

Выполняет присваивание PixelHitDistanceThreshold из InPixelHitDistanceThreshold. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 887–890

```
889 Записывает в PixelHitDistanceThreshold значение InPixelHitDistanceThreshold
```

<a id="sym-1443584"></a>

## UGizmoElementBase::GetPixelHitDistanceThreshold

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 892 · function

```
float UGizmoElementBase::GetPixelHitDistanceThreshold() const
```

AST · строки 892–895

```
894 Возвращает PixelHitDistanceThreshold
```

<a id="sym-1443585"></a>

## UGizmoElementBase::SetMinimumPixelHitDistanceThreshold

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 897 · function

```
void UGizmoElementBase::SetMinimumPixelHitDistanceThreshold(const float InMinimumPixelHitDistanceThreshold)
```

Выполняет присваивание MinimumPixelHitDistanceThreshold из InMinimumPixelHitDistanceThreshold. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 897–900

```
899 Записывает в MinimumPixelHitDistanceThreshold значение InMinimumPixelHitDistanceThreshold
```

<a id="sym-1443586"></a>

## UGizmoElementBase::GetMinimumPixelHitDistanceThreshold

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 902 · function

```
float UGizmoElementBase::GetMinimumPixelHitDistanceThreshold() const
```

AST · строки 902–905

```
904 Возвращает MinimumPixelHitDistanceThreshold
```

<a id="sym-1443587"></a>

## UGizmoElementBase::SetMaterial

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 907 · function

```
void UGizmoElementBase::SetMaterial(TWeakObjectPtr<UMaterialInterface> InMaterial,bool InOverridesChildState)
```

Передаёт управление MeshRenderAttributes.Material.SetMaterial с аргументами InMaterial, InOverridesChildState. Сам вызов записан как отдельная инструкция.

AST · строки 907–910

```
909 Вызывает MeshRenderAttributes.Material.SetMaterial(InMaterial, InOverridesChildState)
```

<a id="sym-1443588"></a>

## UGizmoElementBase::GetMaterial

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 912 · function

```
const UMaterialInterface * UGizmoElementBase::GetMaterial() const
```

Возвращает результат MeshRenderAttributes.Material.GetMaterial без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 912–915

```
914 Возвращает MeshRenderAttributes.Material.GetMaterial()
```

<a id="sym-1443589"></a>

## UGizmoElementBase::GetMaterial

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 917 · function

```
UMaterialInterface * UGizmoElementBase::GetMaterial()
```

Возвращает результат MeshRenderAttributes.Material.GetMaterial без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 917–920

```
919 Возвращает MeshRenderAttributes.Material.GetMaterial()
```

<a id="sym-1443590"></a>

## UGizmoElementBase::DoesMaterialOverrideChildState

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 922 · function

```
bool UGizmoElementBase::DoesMaterialOverrideChildState() const
```

AST · строки 922–925

```
924 Возвращает MeshRenderAttributes.Material.bOverridesChildState
```

<a id="sym-1443591"></a>

## UGizmoElementBase::ClearMaterial

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 927 · function

```
void UGizmoElementBase::ClearMaterial()
```

Передаёт управление MeshRenderAttributes.Material.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 927–930

```
929 Вызывает MeshRenderAttributes.Material.Reset()
```

<a id="sym-1443592"></a>

## UGizmoElementBase::SetHoverMaterial

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 932 · function

```
void UGizmoElementBase::SetHoverMaterial(TWeakObjectPtr<UMaterialInterface> InMaterial,bool InOverridesChildState)
```

Передаёт управление MeshRenderAttributes.HoverMaterial.SetMaterial с аргументами InMaterial, InOverridesChildState. Сам вызов записан как отдельная инструкция.

AST · строки 932–935

```
934 Вызывает MeshRenderAttributes.HoverMaterial.SetMaterial(InMaterial, InOverridesChildState)
```

<a id="sym-1443593"></a>

## UGizmoElementBase::GetHoverMaterial

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 937 · function

```
const UMaterialInterface * UGizmoElementBase::GetHoverMaterial() const
```

Возвращает результат MeshRenderAttributes.HoverMaterial.GetMaterial без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 937–940

```
939 Возвращает MeshRenderAttributes.HoverMaterial.GetMaterial()
```

<a id="sym-1443594"></a>

## UGizmoElementBase::GetHoverMaterial

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 942 · function

```
UMaterialInterface * UGizmoElementBase::GetHoverMaterial()
```

Возвращает результат MeshRenderAttributes.HoverMaterial.GetMaterial без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 942–945

```
944 Возвращает MeshRenderAttributes.HoverMaterial.GetMaterial()
```

<a id="sym-1443595"></a>

## UGizmoElementBase::DoesHoverMaterialOverrideChildState

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 947 · function

```
bool UGizmoElementBase::DoesHoverMaterialOverrideChildState() const
```

AST · строки 947–950

```
949 Возвращает MeshRenderAttributes.HoverMaterial.bOverridesChildState
```

<a id="sym-1443596"></a>

## UGizmoElementBase::ClearHoverMaterial

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 952 · function

```
void UGizmoElementBase::ClearHoverMaterial()
```

Передаёт управление MeshRenderAttributes.HoverMaterial.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 952–955

```
954 Вызывает MeshRenderAttributes.HoverMaterial.Reset()
```

<a id="sym-1443597"></a>

## UGizmoElementBase::SetInteractMaterial

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 957 · function

```
void UGizmoElementBase::SetInteractMaterial(TWeakObjectPtr<UMaterialInterface> InMaterial,bool InOverridesChildState)
```

Передаёт управление MeshRenderAttributes.InteractMaterial.SetMaterial с аргументами InMaterial, InOverridesChildState. Сам вызов записан как отдельная инструкция.

AST · строки 957–960

```
959 Вызывает MeshRenderAttributes.InteractMaterial.SetMaterial(InMaterial, InOverridesChildState)
```

<a id="sym-1443598"></a>

## UGizmoElementBase::GetInteractMaterial

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 962 · function

```
const UMaterialInterface * UGizmoElementBase::GetInteractMaterial() const
```

Возвращает результат MeshRenderAttributes.InteractMaterial.GetMaterial без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 962–965

```
964 Возвращает MeshRenderAttributes.InteractMaterial.GetMaterial()
```

<a id="sym-1443599"></a>

## UGizmoElementBase::GetInteractMaterial

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 967 · function

```
UMaterialInterface * UGizmoElementBase::GetInteractMaterial()
```

Возвращает результат MeshRenderAttributes.InteractMaterial.GetMaterial без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 967–970

```
969 Возвращает MeshRenderAttributes.InteractMaterial.GetMaterial()
```

<a id="sym-1443600"></a>

## UGizmoElementBase::DoesInteractMaterialOverrideChildState

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 972 · function

```
bool UGizmoElementBase::DoesInteractMaterialOverrideChildState() const
```

AST · строки 972–975

```
974 Возвращает MeshRenderAttributes.InteractMaterial.bOverridesChildState
```

<a id="sym-1443601"></a>

## UGizmoElementBase::ClearInteractMaterial

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 977 · function

```
void UGizmoElementBase::ClearInteractMaterial()
```

Передаёт управление MeshRenderAttributes.InteractMaterial.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 977–980

```
979 Вызывает MeshRenderAttributes.InteractMaterial.Reset()
```

<a id="sym-1443602"></a>

## UGizmoElementBase::SetSelectMaterial

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 982 · function

```
void UGizmoElementBase::SetSelectMaterial(TWeakObjectPtr<UMaterialInterface> InSelectMaterial,bool InOverridesChildState)
```

Передаёт управление MeshRenderAttributes.SelectMaterial.SetMaterial с аргументами InSelectMaterial, InOverridesChildState. Сам вызов записан как отдельная инструкция.

AST · строки 982–985

```
984 Вызывает MeshRenderAttributes.SelectMaterial.SetMaterial(InSelectMaterial, InOverridesChildState)
```

<a id="sym-1443603"></a>

## UGizmoElementBase::GetSelectMaterial

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 987 · function

```
const UMaterialInterface * UGizmoElementBase::GetSelectMaterial() const
```

Возвращает результат MeshRenderAttributes.SelectMaterial.GetMaterial без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 987–990

```
989 Возвращает MeshRenderAttributes.SelectMaterial.GetMaterial()
```

<a id="sym-1443604"></a>

## UGizmoElementBase::GetSelectMaterial

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 992 · function

```
UMaterialInterface * UGizmoElementBase::GetSelectMaterial()
```

Возвращает результат MeshRenderAttributes.SelectMaterial.GetMaterial без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 992–995

```
994 Возвращает MeshRenderAttributes.SelectMaterial.GetMaterial()
```

<a id="sym-1443605"></a>

## UGizmoElementBase::DoesSelectMaterialOverrideChildState

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 997 · function

```
bool UGizmoElementBase::DoesSelectMaterialOverrideChildState() const
```

AST · строки 997–1000

```
999 Возвращает MeshRenderAttributes.SelectMaterial.bOverridesChildState
```

<a id="sym-1443606"></a>

## UGizmoElementBase::ClearSelectMaterial

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 1002 · function

```
void UGizmoElementBase::ClearSelectMaterial()
```

Передаёт управление MeshRenderAttributes.SelectMaterial.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1002–1005

```
1004 Вызывает MeshRenderAttributes.SelectMaterial.Reset()
```

<a id="sym-1443607"></a>

## UGizmoElementBase::SetSubdueMaterial

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 1007 · function

```
void UGizmoElementBase::SetSubdueMaterial(TWeakObjectPtr<UMaterialInterface> InSubdueMaterial,bool InOverridesChildState)
```

Передаёт управление MeshRenderAttributes.SubdueMaterial.SetMaterial с аргументами InSubdueMaterial, InOverridesChildState. Сам вызов записан как отдельная инструкция.

AST · строки 1007–1010

```
1009 Вызывает MeshRenderAttributes.SubdueMaterial.SetMaterial(InSubdueMaterial, InOverridesChildState)
```

<a id="sym-1443608"></a>

## UGizmoElementBase::GetSubdueMaterial

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 1012 · function

```
const UMaterialInterface * UGizmoElementBase::GetSubdueMaterial() const
```

Возвращает результат MeshRenderAttributes.SubdueMaterial.GetMaterial без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1012–1015

```
1014 Возвращает MeshRenderAttributes.SubdueMaterial.GetMaterial()
```

<a id="sym-1443609"></a>

## UGizmoElementBase::GetSubdueMaterial

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 1017 · function

```
UMaterialInterface * UGizmoElementBase::GetSubdueMaterial()
```

Возвращает результат MeshRenderAttributes.SubdueMaterial.GetMaterial без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1017–1020

```
1019 Возвращает MeshRenderAttributes.SubdueMaterial.GetMaterial()
```

<a id="sym-1443610"></a>

## UGizmoElementBase::DoesSubdueMaterialOverrideChildState

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 1022 · function

```
bool UGizmoElementBase::DoesSubdueMaterialOverrideChildState() const
```

AST · строки 1022–1025

```
1024 Возвращает MeshRenderAttributes.SubdueMaterial.bOverridesChildState
```

<a id="sym-1443611"></a>

## UGizmoElementBase::ClearSubdueMaterial

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 1027 · function

```
void UGizmoElementBase::ClearSubdueMaterial()
```

Передаёт управление MeshRenderAttributes.SubdueMaterial.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1027–1030

```
1029 Вызывает MeshRenderAttributes.SubdueMaterial.Reset()
```

<a id="sym-1443612"></a>

## UGizmoElementBase::SetVertexColor

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 1032 · function

```
void UGizmoElementBase::SetVertexColor(FLinearColor InVertexColor,bool InOverridesChildState)
```

Передаёт управление MeshRenderAttributes.VertexColor.SetColor с аргументами InVertexColor, InOverridesChildState. Сам вызов записан как отдельная инструкция.

AST · строки 1032–1035

```
1034 Вызывает MeshRenderAttributes.VertexColor.SetColor(InVertexColor, InOverridesChildState)
```

<a id="sym-1443613"></a>

## UGizmoElementBase::GetVertexColor

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 1037 · function

```
FLinearColor UGizmoElementBase::GetVertexColor() const
```

Возвращает результат MeshRenderAttributes.VertexColor.GetColor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1037–1040

```
1039 Возвращает MeshRenderAttributes.VertexColor.GetColor()
```

<a id="sym-1443614"></a>

## UGizmoElementBase::HasVertexColor

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 1042 · function

```
bool UGizmoElementBase::HasVertexColor() const
```

AST · строки 1042–1045

```
1044 Возвращает MeshRenderAttributes.VertexColor.bHasValue
```

<a id="sym-1443615"></a>

## UGizmoElementBase::DoesVertexColorOverrideChildState

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 1047 · function

```
bool UGizmoElementBase::DoesVertexColorOverrideChildState() const
```

AST · строки 1047–1050

```
1049 Возвращает MeshRenderAttributes.VertexColor.bOverridesChildState
```

<a id="sym-1443616"></a>

## UGizmoElementBase::ClearVertexColor

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 1052 · function

```
void UGizmoElementBase::ClearVertexColor()
```

Передаёт управление MeshRenderAttributes.VertexColor.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1052–1055

```
1054 Вызывает MeshRenderAttributes.VertexColor.Reset()
```

<a id="sym-1443617"></a>

## UGizmoElementBase::SetHoverVertexColor

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 1057 · function

```
void UGizmoElementBase::SetHoverVertexColor(FLinearColor InVertexColor,bool InOverridesChildState)
```

Передаёт управление MeshRenderAttributes.HoverVertexColor.SetColor с аргументами InVertexColor, InOverridesChildState. Сам вызов записан как отдельная инструкция.

AST · строки 1057–1060

```
1059 Вызывает MeshRenderAttributes.HoverVertexColor.SetColor(InVertexColor, InOverridesChildState)
```

<a id="sym-1443618"></a>

## UGizmoElementBase::GetHoverVertexColor

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 1062 · function

```
FLinearColor UGizmoElementBase::GetHoverVertexColor() const
```

Возвращает результат MeshRenderAttributes.HoverVertexColor.GetColor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1062–1065

```
1064 Возвращает MeshRenderAttributes.HoverVertexColor.GetColor()
```

<a id="sym-1443619"></a>

## UGizmoElementBase::HasHoverVertexColor

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 1067 · function

```
bool UGizmoElementBase::HasHoverVertexColor() const
```

AST · строки 1067–1070

```
1069 Возвращает MeshRenderAttributes.HoverVertexColor.bHasValue
```

<a id="sym-1443620"></a>

## UGizmoElementBase::DoesHoverVertexColorOverrideChildState

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 1072 · function

```
bool UGizmoElementBase::DoesHoverVertexColorOverrideChildState() const
```

AST · строки 1072–1075

```
1074 Возвращает MeshRenderAttributes.HoverVertexColor.bOverridesChildState
```

<a id="sym-1443621"></a>

## UGizmoElementBase::ClearHoverVertexColor

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 1077 · function

```
void UGizmoElementBase::ClearHoverVertexColor()
```

Передаёт управление MeshRenderAttributes.HoverVertexColor.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1077–1080

```
1079 Вызывает MeshRenderAttributes.HoverVertexColor.Reset()
```

<a id="sym-1443622"></a>

## UGizmoElementBase::SetInteractVertexColor

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 1082 · function

```
void UGizmoElementBase::SetInteractVertexColor(FLinearColor InInteractVertexColor,bool InOverridesChildState)
```

Передаёт управление MeshRenderAttributes.InteractVertexColor.SetColor с аргументами InInteractVertexColor, InOverridesChildState. Сам вызов записан как отдельная инструкция.

AST · строки 1082–1085

```
1084 Вызывает MeshRenderAttributes.InteractVertexColor.SetColor(InInteractVertexColor, InOverridesChildState)
```

<a id="sym-1443623"></a>

## UGizmoElementBase::GetInteractVertexColor

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 1087 · function

```
FLinearColor UGizmoElementBase::GetInteractVertexColor() const
```

Возвращает результат MeshRenderAttributes.InteractVertexColor.GetColor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1087–1090

```
1089 Возвращает MeshRenderAttributes.InteractVertexColor.GetColor()
```

<a id="sym-1443624"></a>

## UGizmoElementBase::HasInteractVertexColor

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 1092 · function

```
bool UGizmoElementBase::HasInteractVertexColor() const
```

AST · строки 1092–1095

```
1094 Возвращает MeshRenderAttributes.InteractVertexColor.bHasValue
```

<a id="sym-1443625"></a>

## UGizmoElementBase::DoesInteractVertexColorOverrideChildState

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 1097 · function

```
bool UGizmoElementBase::DoesInteractVertexColorOverrideChildState() const
```

AST · строки 1097–1100

```
1099 Возвращает MeshRenderAttributes.InteractVertexColor.bOverridesChildState
```

<a id="sym-1443626"></a>

## UGizmoElementBase::ClearInteractVertexColor

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 1102 · function

```
void UGizmoElementBase::ClearInteractVertexColor()
```

Передаёт управление MeshRenderAttributes.InteractVertexColor.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1102–1105

```
1104 Вызывает MeshRenderAttributes.InteractVertexColor.Reset()
```

<a id="sym-1443627"></a>

## UGizmoElementBase::SetSelectVertexColor

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 1107 · function

```
void UGizmoElementBase::SetSelectVertexColor(FLinearColor InVertexColor,bool InOverridesChildState)
```

Передаёт управление MeshRenderAttributes.SelectVertexColor.SetColor с аргументами InVertexColor, InOverridesChildState. Сам вызов записан как отдельная инструкция.

AST · строки 1107–1110

```
1109 Вызывает MeshRenderAttributes.SelectVertexColor.SetColor(InVertexColor, InOverridesChildState)
```

<a id="sym-1443628"></a>

## UGizmoElementBase::GetSelectVertexColor

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 1112 · function

```
FLinearColor UGizmoElementBase::GetSelectVertexColor() const
```

Возвращает результат MeshRenderAttributes.SelectVertexColor.GetColor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1112–1115

```
1114 Возвращает MeshRenderAttributes.SelectVertexColor.GetColor()
```

<a id="sym-1443629"></a>

## UGizmoElementBase::HasSelectVertexColor

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 1117 · function

```
bool UGizmoElementBase::HasSelectVertexColor() const
```

AST · строки 1117–1120

```
1119 Возвращает MeshRenderAttributes.SelectVertexColor.bHasValue
```

<a id="sym-1443630"></a>

## UGizmoElementBase::DoesSelectVertexColorOverrideChildState

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 1122 · function

```
bool UGizmoElementBase::DoesSelectVertexColorOverrideChildState() const
```

AST · строки 1122–1125

```
1124 Возвращает MeshRenderAttributes.SelectVertexColor.bOverridesChildState
```

<a id="sym-1443631"></a>

## UGizmoElementBase::ClearSelectVertexColor

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 1127 · function

```
void UGizmoElementBase::ClearSelectVertexColor()
```

Передаёт управление MeshRenderAttributes.SelectVertexColor.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1127–1130

```
1129 Вызывает MeshRenderAttributes.SelectVertexColor.Reset()
```

<a id="sym-1443632"></a>

## UGizmoElementBase::SetSubdueVertexColor

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 1132 · function

```
void UGizmoElementBase::SetSubdueVertexColor(FLinearColor InVertexColor,bool InOverridesChildState)
```

Передаёт управление MeshRenderAttributes.SubdueVertexColor.SetColor с аргументами InVertexColor, InOverridesChildState. Сам вызов записан как отдельная инструкция.

AST · строки 1132–1135

```
1134 Вызывает MeshRenderAttributes.SubdueVertexColor.SetColor(InVertexColor, InOverridesChildState)
```

<a id="sym-1443633"></a>

## UGizmoElementBase::GetSubdueVertexColor

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 1137 · function

```
FLinearColor UGizmoElementBase::GetSubdueVertexColor() const
```

Возвращает результат MeshRenderAttributes.SubdueVertexColor.GetColor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1137–1140

```
1139 Возвращает MeshRenderAttributes.SubdueVertexColor.GetColor()
```

<a id="sym-1443634"></a>

## UGizmoElementBase::HasSubdueVertexColor

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 1142 · function

```
bool UGizmoElementBase::HasSubdueVertexColor() const
```

AST · строки 1142–1145

```
1144 Возвращает MeshRenderAttributes.SubdueVertexColor.bHasValue
```

<a id="sym-1443635"></a>

## UGizmoElementBase::DoesSubdueVertexColorOverrideChildState

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 1147 · function

```
bool UGizmoElementBase::DoesSubdueVertexColorOverrideChildState() const
```

AST · строки 1147–1150

```
1149 Возвращает MeshRenderAttributes.SubdueVertexColor.bOverridesChildState
```

<a id="sym-1443636"></a>

## UGizmoElementBase::ClearSubdueVertexColor

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBase.cpp, строка 1152 · function

```
void UGizmoElementBase::ClearSubdueVertexColor()
```

Передаёт управление MeshRenderAttributes.SubdueVertexColor.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1152–1155

```
1154 Вызывает MeshRenderAttributes.SubdueVertexColor.Reset()
```

<a id="sym-1443637"></a>

## UGizmoElementBox::Render

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBox.cpp, строка 12 · function

```
void UGizmoElementBox::Render(IToolsContextRenderAPI * RenderAPI,const FRenderTraversalState & RenderState)
```

AST · строки 12–34

```
14 Объявляет — FRenderTraversalState CurrentRenderState(RenderState);
15 Объявляет — bool bVisibleViewDependent = UpdateRenderState(RenderAPI, Center, CurrentRenderState);
17 Если (bVisibleViewDependent)
19   Если (const UMaterialInterface* UseMaterial = CurrentRenderState.GetCurrentMaterial())
21     Объявляет — FQuat LocalRotation = FRotationMatrix::MakeFromYZ(SideDirection, UpDirection).ToQuat();
22     Объявляет — FTransform RenderLocalToWorldTransform = FTransform(LocalRotation) * CurrentRenderState.LocalToWorldTransform;
23     Объявляет — const FVector HalfDimensions = Dimensions * 0.5;
24     Объявляет — FPrimitiveDrawInterface* PDI = RenderAPI->GetPrimitiveDrawInterface();
27     Объявляет — FMatrix RenderLocalToWorldMatrix = RenderLocalToWorldTransform.ToMatrixWithScale();
28     Записывает в RenderLocalToWorldMatrix значение RenderLocalToWorldMatrix * CurrentRenderState.SafeFlattenMatrix()
29     Вызывает RenderLocalToWorldMatrix.SetOrigin(RenderLocalToWorldTransform.GetTranslation())
31     Вызывает DrawBox(PDI, RenderLocalToWorldMatrix, HalfDimensions, UseMaterial->GetRenderProxy(), SDPG_Foreground)
```

<a id="sym-1443638"></a>

## UGizmoElementBox::LineTrace

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBox.cpp, строка 36 · function

```
FInputRayHit UGizmoElementBox::LineTrace(const UGizmoViewContext * ViewContext,const FLineTraceTraversalState & LineTraceState,const FVector & RayOrigin,const FVector & RayDirection,FLineTraceOutput & OutLineTraceOutput)
```

AST · строки 36–73

```
38 Объявляет — FLineTraceTraversalState CurrentLineTraceState(LineTraceState);
39 Объявляет — bool bHittableViewDependent = UpdateLineTraceState(ViewContext, Center, CurrentLineTraceState);
41 Если (bHittableViewDependent)
43   Объявляет — const FVector YAxis = CurrentLineTraceState.LocalToWorldTransform.TransformVectorNoScale(SideDirection);
44   Объявляет — const FVector ZAxis = CurrentLineTraceState.LocalToWorldTransform.TransformVectorNoScale(UpDirection);
45   Объявляет — const FVector XAxis = FVector::CrossProduct(YAxis, ZAxis);
46   Объявляет — const FVector WorldCenter = CurrentLineTraceState.LocalToWorldTransform.TransformPosition(FVector::ZeroVector);
47   Объявляет — const double Scale = CurrentLineTraceState.LocalToWorldTransform.GetScale3D().X;
48   Объявляет — double PixelHitThresholdAdjust = CurrentLineTraceState.PixelToWorldScale * PixelHitDistanceThreshold;
49   Объявляет — const FVector WorldExtent = Dimensions * Scale * 0.5;
51   Объявляет — double HitDepth = 0.0;
52   Объявляет — UE::Geometry::TRay<double> Ray(RayOrigin, RayDirection);
53   Объявляет — UE::Geometry::TFrame3<double> Frame(WorldCenter, XAxis, YAxis, ZAxis);
54   Объявляет — UE::Geometry::TOrientedBox3<double> Box(Frame, WorldExtent + PixelHitThresholdAdjust);
55   Если (UE::Geometry::TIntrRay3OrientedBox3<double>::FindIntersection(Ray, Box, HitDepth))
57     Объявляет — FInputRayHit RayHit = MakeRayHit(HitDepth, OutLineTraceOutput);
60     Записывает в PixelHitThresholdAdjust значение CurrentLineTraceState.PixelToWorldScale * MinimumPixelHitDistanceThreshold
61     Записывает в Box значение UE::Geometry::TOrientedBox3<double>(Frame, WorldExtent + PixelHitThresholdAdjust)
62     Если (UE::Geometry::TIntrRay3OrientedBox3<double>::FindIntersection(Ray, Box, HitDepth))
64       Записывает в RayHit.HitDepth значение HitDepth
65       Записывает в OutLineTraceOutput.bIsSurfaceHit значение true
68     Возвращает RayHit
72 Возвращает FInputRayHit()
```

<a id="sym-1443639"></a>

## UGizmoElementBox::SetCenter

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBox.cpp, строка 75 · function

```
void UGizmoElementBox::SetCenter(const FVector & InCenter)
```

Выполняет присваивание Center из InCenter. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 75–78

```
77 Записывает в Center значение InCenter
```

<a id="sym-1443640"></a>

## UGizmoElementBox::GetCenter

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBox.cpp, строка 80 · function

```
FVector UGizmoElementBox::GetCenter() const
```

AST · строки 80–83

```
82 Возвращает Center
```

<a id="sym-1443641"></a>

## UGizmoElementBox::SetUpDirection

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBox.cpp, строка 85 · function

```
void UGizmoElementBox::SetUpDirection(const FVector & InUpDirection)
```

AST · строки 85–89

```
87 Записывает в UpDirection значение InUpDirection
88 Вызывает UpDirection.Normalize()
```

<a id="sym-1443642"></a>

## UGizmoElementBox::GetUpDirection

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBox.cpp, строка 91 · function

```
FVector UGizmoElementBox::GetUpDirection() const
```

AST · строки 91–94

```
93 Возвращает UpDirection
```

<a id="sym-1443643"></a>

## UGizmoElementBox::SetSideDirection

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBox.cpp, строка 96 · function

```
void UGizmoElementBox::SetSideDirection(const FVector & InSideDirection)
```

AST · строки 96–100

```
98 Записывает в SideDirection значение InSideDirection
99 Вызывает SideDirection.Normalize()
```

<a id="sym-1443644"></a>

## UGizmoElementBox::GetSideDirection

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBox.cpp, строка 102 · function

```
FVector UGizmoElementBox::GetSideDirection() const
```

AST · строки 102–105

```
104 Возвращает SideDirection
```

<a id="sym-1443645"></a>

## UGizmoElementBox::GetDimensions

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBox.cpp, строка 107 · function

```
FVector UGizmoElementBox::GetDimensions() const
```

AST · строки 107–110

```
109 Возвращает Dimensions
```

<a id="sym-1443646"></a>

## UGizmoElementBox::SetDimensions

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementBox.cpp, строка 112 · function

```
void UGizmoElementBox::SetDimensions(const FVector & InDimensions)
```

Выполняет присваивание Dimensions из InDimensions. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 112–115

```
114 Записывает в Dimensions значение InDimensions
```

<a id="sym-1443647"></a>

## UE::InteractiveToolsFramework::Private::GizmoElementCircleLocals::DrawDisc

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementCircle.cpp, строка 19 · function

```
void UE::InteractiveToolsFramework::Private::GizmoElementCircleLocals::DrawDisc(FPrimitiveDrawInterface * PDI,const FMatrix & InLocalToWorld,FColor Color,double Radius,int32 NumSides,const FMaterialRenderProxy * MaterialRenderProxy,uint8 DepthPriority)
```

AST · строки 19–83

```
21 Вызывает check(NumSides >= 3)
23 Объявляет — const float AngleDelta = 2.0f * UE_PI / NumSides;
25 Объявляет — const FVector2D TC = FVector2D(0.0f, 0.0f);
26 Объявляет — const float TCStep = 1.0f / NumSides;
28 Объявляет — const FVector AxisX = FVector::RightVector;
29 Объявляет — const FVector AxisY = FVector::UpVector;
30 Объявляет — const FVector AxisZ = (AxisX) ^ AxisY;
32 Объявляет — const FVector3f TangentX = static_cast<FVector3f>(AxisX);
33 Объявляет — const FVector3f TangentY = static_cast<FVector3f>(-AxisY);
34 Объявляет — const FVector3f TangentZ = static_cast<FVector3f>(AxisZ);
36 Объявляет — FDynamicMeshBuilder MeshBuilder(PDI->View->GetFeatureLevel());
39 Объявляет — FDynamicMeshVertex CenterVertex;
40 Записывает в CenterVertex.Position значение FVector3f::ZeroVector
41 Записывает в CenterVertex.Color значение Color
42 Записывает в CenterVertex.TextureCoordinate[0] значение FVector2f(TC)
43 Вызывает CenterVertex.SetTangents( TangentX, TangentY, TangentZ )
48 Объявляет — const int32 CenterIndex = MeshBuilder.AddVertex(CenterVertex);
49 Объявляет — const int32 PerimeterStartIndex = CenterIndex + 1;
52 Цикл — for (int32 SideIndex = 0; SideIndex < NumSides; SideIndex++)
54   Объявляет — const FVector Vertex = (AxisX * FMath::Cos(AngleDelta * (SideIndex)) + AxisY * FMath::Sin(AngleDelta * (SideIndex))) * Radius;
56   Объявляет — FDynamicMeshVertex MeshVertex;
57   Записывает в MeshVertex.Position значение static_cast<FVector3f>(Vertex)
58   Записывает в MeshVertex.Color значение Color
59   Записывает в MeshVertex.TextureCoordinate[0] значение FVector2f(TC)
60   Обновляет MeshVertex.TextureCoordinate[0].X операцией += с TCStep * SideIndex
62   Вызывает MeshVertex.SetTangents( TangentX, TangentY, TangentZ )
68   Вызывает MeshBuilder.AddVertex(MeshVertex)
72 Цикл — for (int32 SideIndex = 0; SideIndex < NumSides; SideIndex++)
74   Объявляет — const int32 V0 = CenterIndex;
75   Объявляет — const int32 V1 = PerimeterStartIndex + SideIndex;
76   Объявляет — const int32 V2 = PerimeterStartIndex + ((SideIndex + 1) % NumSides);
78   Вызывает MeshBuilder.AddTriangle(V0, V1, V2)
79   Вызывает MeshBuilder.AddTriangle(V0, V2, V1)
82 Вызывает MeshBuilder.Draw(PDI, InLocalToWorld, MaterialRenderProxy, DepthPriority,0.f)
```

<a id="sym-1443648"></a>

## UGizmoElementCircle::Render

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementCircle.cpp, строка 87 · function

```
void UGizmoElementCircle::Render(IToolsContextRenderAPI * RenderAPI,const FRenderTraversalState & RenderState)
```

AST · строки 87–147

```
89 Если (!ensure(RenderAPI))
91   Завершает вызов без значения
94 Объявляет — FRenderTraversalState CurrentRenderState(RenderState);
95 Объявляет — bool bVisibleViewDependent = UpdateRenderState(RenderAPI, Center, CurrentRenderState);
97 Если (bVisibleViewDependent)
99   Объявляет — const double WorldRadius = GetCurrentRadius() * CurrentRenderState.LocalToWorldTransform.GetScale3D().X;
100   Объявляет — const FVector WorldCenter = CurrentRenderState.LocalToWorldTransform.TransformPosition(FVector::ZeroVector);
101   Объявляет — const FVector WorldAxis0 = CurrentRenderState.LocalToWorldTransform.TransformVectorNoScale(Axis0);
102   Объявляет — const FVector WorldAxis1 = CurrentRenderState.LocalToWorldTransform.TransformVectorNoScale(Axis1);
103   Объявляет — FPrimitiveDrawInterface* PDI = RenderAPI->GetPrimitiveDrawInterface();
105   Объявляет — const FSceneView* View = RenderAPI->GetSceneView();
106   Если (!ensure(View))
108     Завершает вызов без значения
111   Объявляет — const float CurrentLineThickness = GetCurrentLineThickness(View->IsPerspectiveProjection(), View->FOV);
113   Если (bDrawMesh)
115     Если (const UMaterialInterface* UseMaterial = CurrentRenderState.GetCurrentMaterial())
117       Объявляет — using namespace UE::InteractiveToolsFramework::Private;
122       Если (bDrawLine)
124         Объявляет — const double MeshViewDepthOffset = -CurrentLineThickness;
125         Вызывает ApplyViewDepthOffset(View, MeshViewDepthOffset, CurrentRenderState.LocalToWorldTransform)
129       Объявляет — const FMatrix AxisRotation = FRotationMatrix::MakeFromYZ(Axis0, Axis1);
130       Объявляет — const FMatrix RenderLocalToWorldMatrix = AxisRotation * CurrentRenderState.LocalToWorldTransform.ToMatrixNoScale();
132       Объявляет — const FColor VertexColor = CurrentRenderState.GetCurrentVertexColor().ToFColor(true);
134       Вызывает GizmoElementCircleLocals::DrawDisc(PDI, RenderLocalToWorldMatrix, VertexColor, WorldRadius, NumSegments, UseMaterial->GetRenderProxy(), SDPG_Foreground)
138   Если (bDrawLine)
141     Объявляет — const float LineDepthBias = 1.0f + CurrentLineThickness;
143     Вызывает DrawCircle(PDI, WorldCenter, WorldAxis0, WorldAxis1, CurrentRenderState.GetCurrentLineColor(), WorldRadius, NumSegments, SDPG_Foreground, CurrentLineThickness, LineDepthBias, bScreenSpaceLine)
```

<a id="sym-1443649"></a>

## UGizmoElementCircle::LineTrace

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementCircle.cpp, строка 149 · function

```
FInputRayHit UGizmoElementCircle::LineTrace(const UGizmoViewContext * ViewContext,const FLineTraceTraversalState & LineTraceState,const FVector & RayOrigin,const FVector & RayDirection,FLineTraceOutput & OutLineTraceOutput)
```

AST · строки 149–223

```
151 Объявляет — FLineTraceTraversalState CurrentLineTraceState(LineTraceState);
152 Объявляет — bool bHittableViewDependent = UpdateLineTraceState(ViewContext, Center, CurrentLineTraceState);
154 Если (bHittableViewDependent)
156   Объявляет — const FVector WorldCenter = CurrentLineTraceState.LocalToWorldTransform.GetLocation();
157   Объявляет — const FVector WorldAxis0 = CurrentLineTraceState.LocalToWorldTransform.TransformVectorNoScale(Axis0);
158   Объявляет — const FVector WorldAxis1 = CurrentLineTraceState.LocalToWorldTransform.TransformVectorNoScale(Axis1);
159   Объявляет — const FVector WorldNormal = WorldAxis0 ^ WorldAxis1;
160   Объявляет — const double PixelHitThresholdAdjust = CurrentLineTraceState.PixelToWorldScale * PixelHitDistanceThreshold;
161   Объявляет — const double MinimumPixelHitThresholdAdjust = CurrentLineTraceState.PixelToWorldScale * MinimumPixelHitDistanceThreshold;
162   Объявляет — double WorldRadius = CurrentLineTraceState.LocalToWorldTransform.GetScale3D().X * Radius;
165   Если (FMath::IsNearlyZero(FVector::DotProduct(WorldNormal, RayDirection)))
167     Возвращает FInputRayHit()
170   Если (bHitMesh)
172     Обновляет WorldRadius операцией += с PixelHitThresholdAdjust
174     Объявляет — UE::Geometry::FLinearIntersection Result;
175     Вызывает IntersectionUtil::RayCircleIntersection(RayOrigin, RayDirection, WorldCenter, WorldRadius, WorldNormal, Result)
177     Если (Result.intersects)
179       Объявляет — FInputRayHit RayHit = MakeRayHit(Result.parameter.Min, OutLineTraceOutput);
182       Обновляет WorldRadius операцией -= с PixelHitThresholdAdjust
183       Обновляет WorldRadius операцией += с MinimumPixelHitThresholdAdjust
184       Вызывает IntersectionUtil::RayCircleIntersection(RayOrigin, RayDirection, WorldCenter, WorldRadius, WorldNormal, Result)
185       Записывает в OutLineTraceOutput.bIsSurfaceHit значение Result.intersects
187       Возвращает RayHit
190   Иначе
190     Если (bHitLine)
192       Объявляет — FPlane Plane(WorldCenter, WorldNormal);
193       Объявляет — double HitDepth = FMath::RayPlaneIntersectionParam(RayOrigin, RayDirection, Plane);
194       Если (HitDepth < UE_DOUBLE_SMALL_NUMBER)
196         Возвращает FInputRayHit()
199       Объявляет — FVector HitPoint = RayOrigin + RayDirection * HitDepth;
201       Объявляет — FVector NearestCirclePos;
202       Вызывает GizmoMath::ClosetPointOnCircle(HitPoint, WorldCenter, WorldNormal, static_cast<float>(WorldRadius), NearestCirclePos)
204       Объявляет — FRay Ray(RayOrigin, RayDirection, true);
205       Объявляет — FVector NearestRayPos = Ray.ClosestPoint(NearestCirclePos);
207       Объявляет — const double HitBuffer = PixelHitThresholdAdjust + LineThickness;
208       Объявляет — double Distance = FVector::Distance(NearestCirclePos, NearestRayPos);
210       Если (Distance <= HitBuffer)
212         Объявляет — FInputRayHit RayHit = MakeRayHit(HitDepth, OutLineTraceOutput);
215         Записывает в OutLineTraceOutput.bIsSurfaceHit значение Distance < FMath::Max(CurrentLineTraceState.PixelToWorldScale, MinimumPixelHitThresholdAdjust + LineThickness)
217         Возвращает RayHit
222 Возвращает FInputRayHit()
```

<a id="sym-1443650"></a>

## UGizmoElementCircle::SetDrawMesh

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementCircle.cpp, строка 225 · function

```
void UGizmoElementCircle::SetDrawMesh(bool InDrawMesh)
```

Выполняет присваивание bDrawMesh из InDrawMesh. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 225–228

```
227 Записывает в bDrawMesh значение InDrawMesh
```

<a id="sym-1443651"></a>

## UGizmoElementCircle::GetDrawMesh

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementCircle.cpp, строка 230 · function

```
bool UGizmoElementCircle::GetDrawMesh() const
```

AST · строки 230–233

```
232 Возвращает bDrawMesh
```

<a id="sym-1443652"></a>

## UGizmoElementCircle::SetDrawLine

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementCircle.cpp, строка 235 · function

```
void UGizmoElementCircle::SetDrawLine(bool InDrawLine)
```

Выполняет присваивание bDrawLine из InDrawLine. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 235–238

```
237 Записывает в bDrawLine значение InDrawLine
```

<a id="sym-1443653"></a>

## UGizmoElementCircle::GetDrawLine

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementCircle.cpp, строка 240 · function

```
bool UGizmoElementCircle::GetDrawLine() const
```

AST · строки 240–243

```
242 Возвращает bDrawLine
```

<a id="sym-1443654"></a>

## UGizmoElementCircle::SetHitMesh

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementCircle.cpp, строка 245 · function

```
void UGizmoElementCircle::SetHitMesh(bool InHitMesh)
```

Выполняет присваивание bHitMesh из InHitMesh. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 245–248

```
247 Записывает в bHitMesh значение InHitMesh
```

<a id="sym-1443655"></a>

## UGizmoElementCircle::GetHitMesh

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementCircle.cpp, строка 250 · function

```
bool UGizmoElementCircle::GetHitMesh() const
```

AST · строки 250–253

```
252 Возвращает bHitMesh
```

<a id="sym-1443656"></a>

## UGizmoElementCircle::SetHitLine

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementCircle.cpp, строка 255 · function

```
void UGizmoElementCircle::SetHitLine(bool InHitLine)
```

Выполняет присваивание bHitLine из InHitLine. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 255–258

```
257 Записывает в bHitLine значение InHitLine
```

<a id="sym-1443657"></a>

## UGizmoElementCircle::GetHitLine

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementCircle.cpp, строка 260 · function

```
bool UGizmoElementCircle::GetHitLine() const
```

AST · строки 260–263

```
262 Возвращает bHitLine
```

<a id="sym-1443658"></a>

## UGizmoElementCircleBase::GetCurrentRadius

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementCircleBase.cpp, строка 9 · function

```
double UGizmoElementCircleBase::GetCurrentRadius() const
```

AST · строки 9–17

```
11 Объявляет — auto GetMultipliedRadius = [this](const float InMultiplier) -> float { return (Radius > UE_SMALL_NUMBER ? Radius * InMultiplier : InMultiplier); };
16 Возвращает GetMultipliedRadius(RadiusMultiplier.GetValueForState(ElementInteractionState))
```

<a id="sym-1443659"></a>

## UGizmoElementCircleBase::GetCurrentRadius::__anon966b677f0102

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementCircleBase.cpp, строка 12 · function

```
float UGizmoElementCircleBase::GetCurrentRadius::__anon966b677f0102(const float InMultiplier)
```

Лямбда AST · строки 12–14

```
11 Захват лямбды — [this]
13 Возвращает (Radius > UE_SMALL_NUMBER ? Radius * InMultiplier : InMultiplier)
```

<a id="sym-1443660"></a>

## UGizmoElementCircleBase::IsPartial

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementCircleBase.cpp, строка 19 · function

```
bool UGizmoElementCircleBase::IsPartial(const FSceneView * View,const FVector & InWorldCenter,const FVector & InWorldNormal)
```

AST · строки 19–23

```
21 Возвращает IsPartial(InWorldCenter, InWorldNormal, View->ViewLocation, View->GetViewDirection(), View->IsPerspectiveProjection())
```

<a id="sym-1443661"></a>

## UGizmoElementCircleBase::IsPartial

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementCircleBase.cpp, строка 25 · function

```
bool UGizmoElementCircleBase::IsPartial(const UGizmoViewContext * View,const FVector & InWorldCenter,const FVector & InWorldNormal)
```

AST · строки 25–29

```
27 Возвращает IsPartial(InWorldCenter, InWorldNormal, View->ViewLocation, View->GetViewDirection(), View->IsPerspectiveProjection())
```

<a id="sym-1443662"></a>

## UGizmoElementCircleBase::IsPartial

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementCircleBase.cpp, строка 31 · function

```
bool UGizmoElementCircleBase::IsPartial(const FVector & InWorldCenter,const FVector & InWorldNormal,const FVector & InViewLocation,const FVector & InViewDirection,const bool bIsPerspectiveProjection)
```

AST · строки 31–55

```
34 Выбор ветви — switch (PartialType)
36   Ветка EGizmoElementPartialType::None
37     Возвращает false
38   Ветка EGizmoElementPartialType::Partial
39     Возвращает true
40   Ветка EGizmoElementPartialType::PartialViewDependent
42     Объявляет — FVector ViewToCircleBaseCenter(InViewDirection);
43     Если (bIsPerspectiveProjection)
45       Записывает в ViewToCircleBaseCenter значение (InWorldCenter - InViewLocation).GetSafeNormal()
47     Объявляет — const double DotP = FMath::Abs(FVector::DotProduct(InWorldNormal, ViewToCircleBaseCenter));
48     Возвращает (DotP <= PartialViewDependentMaxCosTol)
50   Ветка default
51     Выходит из ближайшего цикла или switch — break;
54 Возвращает false
```

<a id="sym-1443663"></a>

## UGizmoElementCircleBase::SetCenter

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementCircleBase.cpp, строка 57 · function

```
void UGizmoElementCircleBase::SetCenter(const FVector & InCenter)
```

Выполняет присваивание Center из InCenter. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 57–60

```
59 Записывает в Center значение InCenter
```

<a id="sym-1443664"></a>

## UGizmoElementCircleBase::GetCenter

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementCircleBase.cpp, строка 62 · function

```
FVector UGizmoElementCircleBase::GetCenter() const
```

AST · строки 62–65

```
64 Возвращает Center
```

<a id="sym-1443665"></a>

## UGizmoElementCircleBase::SetAxis0

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementCircleBase.cpp, строка 67 · function

```
void UGizmoElementCircleBase::SetAxis0(const FVector & InAxis0)
```

Передаёт управление SetAxisTangent с аргументами InAxis0. Сам вызов записан как отдельная инструкция.

AST · строки 67–70

```
69 Вызывает SetAxisTangent(InAxis0)
```

<a id="sym-1443666"></a>

## UGizmoElementCircleBase::SetAxisBitangent

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementCircleBase.cpp, строка 72 · function

```
void UGizmoElementCircleBase::SetAxisBitangent(const FVector & InAxisTangent)
```

AST · строки 72–75

```
74 Записывает в Axis0 значение InAxisTangent.GetSafeNormal()
```

<a id="sym-1443667"></a>

## UGizmoElementCircleBase::GetAxis0

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementCircleBase.cpp, строка 77 · function

```
FVector UGizmoElementCircleBase::GetAxis0() const
```

AST · строки 77–80

```
79 Возвращает Axis1
```

<a id="sym-1443668"></a>

## UGizmoElementCircleBase::GetAxisBitangent

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementCircleBase.cpp, строка 82 · function

```
FVector UGizmoElementCircleBase::GetAxisBitangent() const
```

AST · строки 82–85

```
84 Возвращает Axis0
```

<a id="sym-1443669"></a>

## UGizmoElementCircleBase::SetAxis1

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementCircleBase.cpp, строка 87 · function

```
void UGizmoElementCircleBase::SetAxis1(const FVector & InAxis1)
```

Передаёт управление SetAxisTangent с аргументами InAxis1. Сам вызов записан как отдельная инструкция.

AST · строки 87–90

```
89 Вызывает SetAxisTangent(InAxis1)
```

<a id="sym-1443670"></a>

## UGizmoElementCircleBase::SetAxisTangent

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementCircleBase.cpp, строка 92 · function

```
void UGizmoElementCircleBase::SetAxisTangent(const FVector & InAxisBitangent)
```

AST · строки 92–95

```
94 Записывает в Axis1 значение InAxisBitangent.GetSafeNormal()
```

<a id="sym-1443671"></a>

## UGizmoElementCircleBase::GetAxis1

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementCircleBase.cpp, строка 97 · function

```
FVector UGizmoElementCircleBase::GetAxis1() const
```

AST · строки 97–100

```
99 Возвращает Axis0
```

<a id="sym-1443672"></a>

## UGizmoElementCircleBase::GetAxisTangent

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementCircleBase.cpp, строка 102 · function

```
FVector UGizmoElementCircleBase::GetAxisTangent() const
```

AST · строки 102–105

```
104 Возвращает Axis1
```

<a id="sym-1443673"></a>

## UGizmoElementCircleBase::SetRadius

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementCircleBase.cpp, строка 107 · function

```
void UGizmoElementCircleBase::SetRadius(double InRadius)
```

Выполняет присваивание Radius из InRadius. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 107–110

```
109 Записывает в Radius значение InRadius
```

<a id="sym-1443674"></a>

## UGizmoElementCircleBase::GetRadius

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementCircleBase.cpp, строка 112 · function

```
double UGizmoElementCircleBase::GetRadius() const
```

AST · строки 112–115

```
114 Возвращает Radius
```

<a id="sym-1443675"></a>

## UGizmoElementCircleBase::SetHoverRadiusMultiplier

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementCircleBase.cpp, строка 117 · function

```
void UGizmoElementCircleBase::SetHoverRadiusMultiplier(double InHoverRadiusMultiplier)
```

Выполняет присваивание RadiusMultiplier.Hover из InHoverRadiusMultiplier. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 117–120

```
119 Записывает в RadiusMultiplier.Hover значение InHoverRadiusMultiplier
```

<a id="sym-1443676"></a>

## UGizmoElementCircleBase::GetHoverRadiusMultiplier

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementCircleBase.cpp, строка 122 · function

```
double UGizmoElementCircleBase::GetHoverRadiusMultiplier() const
```

Возвращает результат RadiusMultiplier.GetHoverValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–125

```
124 Возвращает RadiusMultiplier.GetHoverValue()
```

<a id="sym-1443677"></a>

## UGizmoElementCircleBase::SetInteractRadiusMultiplier

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementCircleBase.cpp, строка 127 · function

```
void UGizmoElementCircleBase::SetInteractRadiusMultiplier(double InInteractRadiusMultiplier)
```

Выполняет присваивание RadiusMultiplier.Interact из InInteractRadiusMultiplier. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 127–130

```
129 Записывает в RadiusMultiplier.Interact значение InInteractRadiusMultiplier
```

<a id="sym-1443678"></a>

## UGizmoElementCircleBase::GetInteractRadiusMultiplier

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementCircleBase.cpp, строка 132 · function

```
double UGizmoElementCircleBase::GetInteractRadiusMultiplier() const
```

Возвращает результат RadiusMultiplier.GetInteractValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–135

```
134 Возвращает RadiusMultiplier.GetInteractValue()
```

<a id="sym-1443679"></a>

## UGizmoElementCircleBase::SetSelectRadiusMultiplier

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementCircleBase.cpp, строка 137 · function

```
void UGizmoElementCircleBase::SetSelectRadiusMultiplier(double InSelectRadiusMultiplier)
```

Выполняет присваивание RadiusMultiplier.Select из InSelectRadiusMultiplier. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 137–140

```
139 Записывает в RadiusMultiplier.Select значение InSelectRadiusMultiplier
```

<a id="sym-1443680"></a>

## UGizmoElementCircleBase::GetSelectRadiusMultiplier

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementCircleBase.cpp, строка 142 · function

```
double UGizmoElementCircleBase::GetSelectRadiusMultiplier() const
```

Возвращает результат RadiusMultiplier.GetSelectValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 142–145

```
144 Возвращает RadiusMultiplier.GetSelectValue()
```

<a id="sym-1443681"></a>

## UGizmoElementCircleBase::SetSubdueRadiusMultiplier

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementCircleBase.cpp, строка 147 · function

```
void UGizmoElementCircleBase::SetSubdueRadiusMultiplier(double InSubdueRadiusMultiplier)
```

Выполняет присваивание RadiusMultiplier.Subdue из InSubdueRadiusMultiplier. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 147–150

```
149 Записывает в RadiusMultiplier.Subdue значение InSubdueRadiusMultiplier
```

<a id="sym-1443682"></a>

## UGizmoElementCircleBase::GetSubdueRadiusMultiplier

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementCircleBase.cpp, строка 152 · function

```
double UGizmoElementCircleBase::GetSubdueRadiusMultiplier() const
```

Возвращает результат RadiusMultiplier.GetSubdueValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–155

```
154 Возвращает RadiusMultiplier.GetSubdueValue()
```

<a id="sym-1443683"></a>

## UGizmoElementCircleBase::SetNumSegments

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementCircleBase.cpp, строка 157 · function

```
void UGizmoElementCircleBase::SetNumSegments(int32 InNumSegments)
```

Выполняет присваивание NumSegments из InNumSegments. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 157–160

```
159 Записывает в NumSegments значение InNumSegments
```

<a id="sym-1443684"></a>

## UGizmoElementCircleBase::GetNumSegments

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementCircleBase.cpp, строка 162 · function

```
int32 UGizmoElementCircleBase::GetNumSegments() const
```

AST · строки 162–165

```
164 Возвращает NumSegments
```

<a id="sym-1443685"></a>

## UGizmoElementCircleBase::SetPartialType

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementCircleBase.cpp, строка 167 · function

```
void UGizmoElementCircleBase::SetPartialType(EGizmoElementPartialType InPartialType)
```

Выполняет присваивание PartialType из InPartialType. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 167–170

```
169 Записывает в PartialType значение InPartialType
```

<a id="sym-1443686"></a>

## UGizmoElementCircleBase::GetPartialType

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementCircleBase.cpp, строка 172 · function

```
EGizmoElementPartialType UGizmoElementCircleBase::GetPartialType() const
```

AST · строки 172–175

```
174 Возвращает PartialType
```

<a id="sym-1443687"></a>

## UGizmoElementCircleBase::SetPartialStartAngle

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementCircleBase.cpp, строка 177 · function

```
void UGizmoElementCircleBase::SetPartialStartAngle(double InPartialStartAngle)
```

AST · строки 177–183

```
179 Если (ensure(FMath::IsFinite(InPartialStartAngle)))
181   Записывает в PartialStartAngle значение InPartialStartAngle
```

<a id="sym-1443688"></a>

## UGizmoElementCircleBase::GetPartialStartAngle

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementCircleBase.cpp, строка 185 · function

```
double UGizmoElementCircleBase::GetPartialStartAngle() const
```

AST · строки 185–188

```
187 Возвращает PartialStartAngle
```

<a id="sym-1443689"></a>

## UGizmoElementCircleBase::SetPartialEndAngle

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementCircleBase.cpp, строка 190 · function

```
void UGizmoElementCircleBase::SetPartialEndAngle(double InPartialEndAngle)
```

AST · строки 190–196

```
192 Если (ensure(FMath::IsFinite(InPartialEndAngle)))
194   Записывает в PartialEndAngle значение InPartialEndAngle
```

<a id="sym-1443690"></a>

## UGizmoElementCircleBase::GetPartialEndAngle

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementCircleBase.cpp, строка 198 · function

```
double UGizmoElementCircleBase::GetPartialEndAngle() const
```

AST · строки 198–201

```
200 Возвращает PartialEndAngle
```

<a id="sym-1443691"></a>

## UGizmoElementCircleBase::SetPartialViewDependentMaxCosTol

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementCircleBase.cpp, строка 203 · function

```
void UGizmoElementCircleBase::SetPartialViewDependentMaxCosTol(double InPartialViewDependentMaxCosTol)
```

Выполняет присваивание PartialViewDependentMaxCosTol из InPartialViewDependentMaxCosTol. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 203–206

```
205 Записывает в PartialViewDependentMaxCosTol значение InPartialViewDependentMaxCosTol
```

<a id="sym-1443692"></a>

## UGizmoElementCircleBase::GetPartialViewDependentMaxCosTol

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementCircleBase.cpp, строка 208 · function

```
double UGizmoElementCircleBase::GetPartialViewDependentMaxCosTol() const
```

AST · строки 208–211

```
210 Возвращает PartialViewDependentMaxCosTol
```

<a id="sym-1443693"></a>

## GizmoConeComponentLocals::DrawDisc

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementCone.cpp, строка 16 · function

```
void GizmoConeComponentLocals::DrawDisc(FPrimitiveDrawInterface * InPDI,const FMatrix & InLocalToWorld,double InRadius,int32 InNumSides,const UMaterialInterface * InMaterial)
```

AST · строки 16–63

```
18 Вызывает check(InNumSides >= 3)
20 Объявляет — const float AngleDelta = 2.0f * UE_PI / InNumSides;
22 Объявляет — const FVector2f TextureCoordinate = FVector2f(0.0f, 0.0f);
23 Объявляет — const FVector2f::FReal TextureCoordinateStep = 1.0f / InNumSides;
25 Объявляет — FDynamicMeshBuilder MeshBuilder(InPDI->View->GetFeatureLevel());
27 Объявляет — const FVector AxisX = FVector::RightVector;
28 Объявляет — const FVector AxisY = FVector::UpVector;
29 Объявляет — const FVector AxisZ = AxisX ^ AxisY;
32 Цикл — for (int32 SideIndex = 0; SideIndex < InNumSides; ++SideIndex)
34   Объявляет — const FVector Vertex = (AxisX * FMath::Cos(AngleDelta * (SideIndex)) + AxisY * FMath::Sin(AngleDelta * (SideIndex))) * InRadius;
36   Объявляет — FDynamicMeshVertex MeshVertex;
37   Записывает в MeshVertex.Position значение static_cast<FVector3f>(Vertex)
38   Записывает в MeshVertex.Color значение FColor::White
39   Записывает в MeshVertex.TextureCoordinate[0] значение FVector2f(TextureCoordinate)
40   Обновляет MeshVertex.TextureCoordinate[0].X операцией += с TextureCoordinateStep * SideIndex
42   Вызывает MeshVertex.SetTangents( FVector3f(AxisY), FVector3f(-AxisX), FVector3f(AxisZ) )
48   Вызывает MeshBuilder.AddVertex(MeshVertex)
52 Цикл — for (int32 SideIndex = 0; SideIndex < InNumSides - 1; ++SideIndex)
54   Объявляет — constexpr int32 V0 = 0;
55   Объявляет — const int32 V1 = SideIndex;
56   Объявляет — const int32 V2 = (SideIndex + 1);
58   Вызывает MeshBuilder.AddTriangle(V0, V1, V2)
59   Вызывает MeshBuilder.AddTriangle(V0, V2, V1)
62 Вызывает MeshBuilder.Draw(InPDI, InLocalToWorld, InMaterial->GetRenderProxy(), SDPG_Foreground,0.0f)
```

<a id="sym-1443694"></a>

## UGizmoElementCone::Render

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementCone.cpp, строка 68 · function

```
void UGizmoElementCone::Render(IToolsContextRenderAPI * RenderAPI,const FRenderTraversalState & RenderState)
```

AST · строки 68–104

```
70 Объявляет — FRenderTraversalState CurrentRenderState(RenderState);
71 Объявляет — bool bVisibleViewDependent = UpdateRenderState(RenderAPI, Origin, CurrentRenderState);
73 Если (bVisibleViewDependent)
75   Если (const UMaterialInterface* UseMaterial = CurrentRenderState.GetCurrentMaterial())
77     Объявляет — FQuat Rotation = FRotationMatrix::MakeFromX(Direction).ToQuat();
78     Объявляет — const FVector Scale(Height);
80     Объявляет — FTransform RenderLocalToWorldTransform = FTransform(Rotation, FVector::ZeroVector, Scale) * CurrentRenderState.LocalToWorldTransform;
81     Объявляет — const float ConeSide = FMath::Sqrt(Height * Height + Radius * Radius);
82     Объявляет — const float HeightOverConeSide = Height / ConeSide;
83     Объявляет — const float Angle = FMath::Acos(HeightOverConeSide);
84     Объявляет — FPrimitiveDrawInterface* PDI = RenderAPI->GetPrimitiveDrawInterface();
87     Объявляет — FMatrix RenderLocalToWorldMatrix = RenderLocalToWorldTransform.ToMatrixWithScale();
88     Записывает в RenderLocalToWorldMatrix значение RenderLocalToWorldMatrix * CurrentRenderState.SafeFlattenMatrix()
89     Вызывает RenderLocalToWorldMatrix.SetOrigin(RenderLocalToWorldTransform.GetTranslation())
91     Вызывает DrawCone(PDI, RenderLocalToWorldMatrix, Angle, Angle, NumSides, false, FColor::White, UseMaterial->GetRenderProxy(), SDPG_Foreground)
93     Если (bEndCaps)
96       Объявляет — const float Offset = Height * HeightOverConeSide;
97       Объявляет — const FVector Location = CurrentRenderState.LocalToWorldTransform.TransformPosition(Direction * Offset);
98       Вызывает RenderLocalToWorldMatrix.RemoveScaling()
99       Вызывает RenderLocalToWorldMatrix.SetOrigin(Location)
100       Вызывает GizmoConeComponentLocals::DrawDisc(PDI, RenderLocalToWorldMatrix, Radius * HeightOverConeSide * CurrentRenderState.LocalToWorldTransform.GetScale3D().X, NumSides, UseMaterial)
```

<a id="sym-1443695"></a>

## UGizmoElementCone::LineTrace

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementCone.cpp, строка 106 · function

```
FInputRayHit UGizmoElementCone::LineTrace(const UGizmoViewContext * ViewContext,const FLineTraceTraversalState & LineTraceState,const FVector & RayOrigin,const FVector & RayDirection,FLineTraceOutput & OutLineTraceOutput)
```

AST · строки 106–167

```
108 Объявляет — FLineTraceTraversalState CurrentLineTraceState(LineTraceState);
109 Объявляет — bool bHittableViewDependent = UpdateLineTraceState(ViewContext, Origin, CurrentLineTraceState);
111 Если (bHittableViewDependent)
113   Объявляет — bool bIntersects = false;
114   Объявляет — double RayParam = 0.0;
116   Объявляет — const double PixelHitThresholdAdjust = CurrentLineTraceState.PixelToWorldScale * PixelHitDistanceThreshold;
117   Объявляет — const double ConeSide = FMath::Sqrt(Height * Height + Radius * Radius);
118   Объявляет — const double CosAngle = Height / ConeSide;
119   Объявляет — double WorldHeight = Height * CurrentLineTraceState.LocalToWorldTransform.GetScale3D().X + PixelHitThresholdAdjust * 2.0;
120   Объявляет — const FVector WorldDirection = CurrentLineTraceState.LocalToWorldTransform.TransformVectorNoScale(Direction);
121   Объявляет — FVector WorldOrigin = CurrentLineTraceState.LocalToWorldTransform.TransformPosition(FVector::ZeroVector) - WorldDirection * PixelHitThresholdAdjust;
125   Объявляет — FVector ClampedRayOrigin(RayOrigin);
126   Объявляет — const double DepthBias = UE::GizmoUtil::ClampRayOrigin(ViewContext, ClampedRayOrigin, RayDirection);
128   Вызывает GizmoMath::RayConeIntersection( WorldOrigin, WorldDirection, CosAngle, WorldHeight, ClampedRayOrigin, RayDirection, bIntersects, RayParam)
136   Если (bIntersects)
139     Обновляет RayParam операцией += с DepthBias
141     Объявляет — FInputRayHit RayHit = MakeRayHit(RayParam, OutLineTraceOutput);
144     Объявляет — const double MinimumPixelHitThresholdAdjust = CurrentLineTraceState.PixelToWorldScale * MinimumPixelHitDistanceThreshold;
145     Записывает в WorldHeight значение Height * CurrentLineTraceState.LocalToWorldTransform.GetScale3D().X + MinimumPixelHitThresholdAdjust * 2.0
146     Записывает в WorldOrigin значение CurrentLineTraceState.LocalToWorldTransform.TransformPosition(FVector::ZeroVector) - WorldDirection * MinimumPixelHitThresholdAdjust
148     Вызывает GizmoMath::RayConeIntersection( WorldOrigin, WorldDirection, CosAngle, WorldHeight, ClampedRayOrigin, RayDirection, bIntersects, RayParam)
156     Если (bIntersects)
158       Записывает в RayHit.HitDepth значение RayParam + DepthBias
159       Записывает в OutLineTraceOutput.bIsSurfaceHit значение true
162     Возвращает RayHit
166 Возвращает FInputRayHit()
```

<a id="sym-1443696"></a>

## UGizmoElementCone::SetOrigin

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementCone.cpp, строка 169 · function

```
void UGizmoElementCone::SetOrigin(const FVector & InOrigin)
```

Выполняет присваивание Origin из InOrigin. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 169–172

```
171 Записывает в Origin значение InOrigin
```

<a id="sym-1443697"></a>

## UGizmoElementCone::GetOrigin

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementCone.cpp, строка 174 · function

```
FVector UGizmoElementCone::GetOrigin() const
```

AST · строки 174–177

```
176 Возвращает Origin
```

<a id="sym-1443698"></a>

## UGizmoElementCone::SetDirection

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementCone.cpp, строка 179 · function

```
void UGizmoElementCone::SetDirection(const FVector & InDirection)
```

AST · строки 179–183

```
181 Записывает в Direction значение InDirection
182 Вызывает Direction.Normalize()
```

<a id="sym-1443699"></a>

## UGizmoElementCone::GetDirection

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementCone.cpp, строка 185 · function

```
FVector UGizmoElementCone::GetDirection() const
```

AST · строки 185–188

```
187 Возвращает Direction
```

<a id="sym-1443700"></a>

## UGizmoElementCone::SetHeight

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementCone.cpp, строка 190 · function

```
void UGizmoElementCone::SetHeight(float InHeight)
```

Выполняет присваивание Height из InHeight. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 190–193

```
192 Записывает в Height значение InHeight
```

<a id="sym-1443701"></a>

## UGizmoElementCone::GetHeight

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementCone.cpp, строка 195 · function

```
float UGizmoElementCone::GetHeight() const
```

AST · строки 195–198

```
197 Возвращает Height
```

<a id="sym-1443702"></a>

## UGizmoElementCone::SetRadius

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementCone.cpp, строка 200 · function

```
void UGizmoElementCone::SetRadius(float InRadius)
```

Выполняет присваивание Radius из InRadius. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 200–203

```
202 Записывает в Radius значение InRadius
```

<a id="sym-1443703"></a>

## UGizmoElementCone::GetRadius

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementCone.cpp, строка 205 · function

```
float UGizmoElementCone::GetRadius() const
```

AST · строки 205–208

```
207 Возвращает Radius
```

<a id="sym-1443704"></a>

## UGizmoElementCone::SetNumSides

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementCone.cpp, строка 210 · function

```
void UGizmoElementCone::SetNumSides(int32 InNumSides)
```

Выполняет присваивание NumSides из InNumSides. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 210–213

```
212 Записывает в NumSides значение InNumSides
```

<a id="sym-1443705"></a>

## UGizmoElementCone::GetNumSides

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementCone.cpp, строка 215 · function

```
int32 UGizmoElementCone::GetNumSides() const
```

AST · строки 215–218

```
217 Возвращает NumSides
```

<a id="sym-1443706"></a>

## UGizmoElementCone::SetEndCaps

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementCone.cpp, строка 220 · function

```
void UGizmoElementCone::SetEndCaps(bool InEndCaps)
```

Выполняет присваивание bEndCaps из InEndCaps. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 220–223

```
222 Записывает в bEndCaps значение InEndCaps
```

<a id="sym-1443707"></a>

## UGizmoElementCone::GetEndCaps

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementCone.cpp, строка 225 · function

```
bool UGizmoElementCone::GetEndCaps() const
```

AST · строки 225–228

```
227 Возвращает bEndCaps
```

<a id="sym-1443708"></a>

## GizmoElementCylinderLocals::DrawCylinder

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementCylinder.cpp, строка 24 · function

```
void GizmoElementCylinderLocals::DrawCylinder(class FPrimitiveDrawInterface * PDI,const FMatrix & CylToWorld,const FVector & Base,const FVector & XAxis,const FVector & YAxis,const FVector & ZAxis,double Radius,double TopRadius,double HalfHeight,uint32 Sides,const FMaterialRenderProxy * MaterialInstance,uint8 DepthPriority,const FColor & InColor)
```

AST · строки 24–53

```
39 Объявляет — TArray<FDynamicMeshVertex> MeshVerts;
40 Объявляет — TArray<uint32> MeshIndices;
41 Вызывает BuildTaperedCylinderVerts(Base, XAxis, YAxis, ZAxis, Radius, TopRadius, HalfHeight, Sides, MeshVerts, MeshIndices)
43 Вызывает Algo::ForEach(MeshVerts, [InColor](FDynamicMeshVertex& InVertex) { InVertex.Color = InColor; })
48 Объявляет — FDynamicMeshBuilder MeshBuilder(PDI->View->GetFeatureLevel());
49 Вызывает MeshBuilder.AddVertices(MeshVerts)
50 Вызывает MeshBuilder.AddTriangles(MeshIndices)
52 Вызывает MeshBuilder.Draw(PDI, CylToWorld, MaterialInstance, DepthPriority)
```

<a id="sym-1443709"></a>

## GizmoElementCylinderLocals::DrawCylinder::__anona6e0fdac0102

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementCylinder.cpp, строка 44 · function

```
GizmoElementCylinderLocals::DrawCylinder::__anona6e0fdac0102(FDynamicMeshVertex& InVertex)
```

Лямбда AST · строки 44–46

```
43 Захват лямбды — [InColor]
45 Записывает в InVertex.Color значение InColor
```

<a id="sym-1443710"></a>

## UGizmoElementCylinder::Render

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementCylinder.cpp, строка 56 · function

```
void UGizmoElementCylinder::Render(IToolsContextRenderAPI * RenderAPI,const FRenderTraversalState & RenderState)
```

AST · строки 56–202

```
58 Объявляет — FRenderTraversalState CurrentRenderState(RenderState);
59 Объявляет — bool bVisibleViewDependent = UpdateRenderState(RenderAPI, Base, CurrentRenderState);
61 Если (bVisibleViewDependent)
63   Если (const UMaterialInterface* UseMaterial = CurrentRenderState.GetCurrentMaterial())
66     Если (FMath::IsNearlyZero(Height))
68       Завершает вызов без значения
71     Объявляет — const FQuat Rotation = FRotationMatrix::MakeFromZ(Direction).ToQuat();
72     Объявляет — const double HalfHeight = Height * 0.5;
73     Объявляет — const FVector OriginOffset = Direction * HalfHeight;
75     Объявляет — const FTransform RenderLocalToWorldTransform = FTransform(Rotation, OriginOffset) * CurrentRenderState.LocalToWorldTransform;
78     Объявляет — FMatrix RenderLocalToWorldMatrix = RenderLocalToWorldTransform.ToMatrixWithScale();
79     Записывает в RenderLocalToWorldMatrix значение RenderLocalToWorldMatrix * CurrentRenderState.SafeFlattenMatrix(RenderLocalToWorldTransform)
80     Вызывает RenderLocalToWorldMatrix.SetOrigin(RenderLocalToWorldTransform.GetTranslation())
82     Объявляет — FPrimitiveDrawInterface* PDI = RenderAPI->GetPrimitiveDrawInterface();
84     Объявляет — const FColor Color = CurrentRenderState.GetCurrentVertexColor().ToFColor(true);
86     Объявляет — const FVector WorldOrigin = CurrentRenderState.LocalToWorldTransform.GetLocation();
87     Объявляет — const FVector WorldDirection = CurrentRenderState.LocalToWorldTransform.TransformVectorNoScale(Direction);
88     Объявляет — const double WorldHeight = Height * CurrentRenderState.LocalToWorldTransform.GetScale3D().X;
91     Объявляет — FVector ScreenStartPoint, ScreenEndPoint;
92     Объявляет — double LineFractionInView = 1.0;
93     Объявляет — double WorldStartFraction = 0.0;
94     Вызывает GizmoMath::GetScreenSpaceLineStartEnd(RenderAPI->GetSceneView(), WorldOrigin, WorldDirection, WorldHeight, ScreenStartPoint, ScreenEndPoint, LineFractionInView, WorldStartFraction)
96     Объявляет — const float HeightInView = Height * LineFractionInView;
99     Объявляет — const float ScreenSpaceHeight = FVector2D::Distance(FVector2D(ScreenStartPoint), FVector2D(ScreenEndPoint));
101     Если (bIsDashed)
103       Объявляет — GizmoMath::FDashLineSettings DashLineSettings;
104       Записывает в DashLineSettings.MaterialInterface значение UseMaterial
105       Записывает в DashLineSettings.Radius значение Radius
106       Записывает в DashLineSettings.Color значение CurrentRenderState.GetCurrentVertexColor().ToFColor(true)
107       Записывает в DashLineSettings.RenderLocalToWorldMatrix значение RenderLocalToWorldMatrix
108       Записывает в DashLineSettings.DashGapLength значение DashGapLength
109       Записывает в DashLineSettings.DashLength значение DashLength
110       Записывает в DashLineSettings.ScreenStartPoint значение ScreenStartPoint
111       Записывает в DashLineSettings.ScreenEndPoint значение ScreenEndPoint
112       Записывает в DashLineSettings.ScaledLength значение Height
113       Записывает в DashLineSettings.LineFractionInView значение LineFractionInView
114       Записывает в DashLineSettings.WorldStartFraction значение WorldStartFraction
116       Если (bScreenSpace)
118         Записывает в DashLineSettings.TotalLength значение ScreenSpaceHeight
119         Записывает в DashLineSettings.ParamToWorldFunction значение [StartDepth = ScreenStartPoint.Z, EndDepth = ScreenEndPoint.Z](const double& InParam) { // Converts a screen-space fraction (0-1) to a world-space fraction (0-1), so that, for example, // the mid-point will appear to correctly to the viewer even if it's not the actual world-space mid-point. // Clamp screen fraction to normalized range const double ClampedParam = FMath::Clamp(InParam, 0.0, 1.0); return (ClampedParam * StartDepth) / (((1.0 - ClampedParam) * EndDepth) + (ClampedParam * StartDepth)); }
130         Объявляет — double DepthGapCorrection = 1.0;
131         Объявляет — const double ReferencePointDepth = RenderState.DepthAtPixelToWorldReferencePoint;
132         Если (ReferencePointDepth > 0)
135           Записывает в DepthGapCorrection значение ScreenStartPoint.Z / ReferencePointDepth
137         Записывает в DashLineSettings.ParamToRadiusScaleFunction значение [DepthGapCorrection, StartDepth = ScreenStartPoint.Z, EndDepth = ScreenEndPoint.Z](const double& InParam) { return DepthGapCorrection * GizmoMath::GetPixelToWorldScaleAtScreenFraction(StartDepth, EndDepth, InParam); }
142         Вызывает GizmoMath::BuildDashedLine(RenderAPI->GetPrimitiveDrawInterface(), DashLineSettings)
146       Иначе
149         Записывает в DashLineSettings.TotalLength значение HeightInView
150         Записывает в DashLineSettings.ParamToWorldFunction значение [](const double& InParam) { return InParam; }
151         Записывает в DashLineSettings.ParamToRadiusScaleFunction значение [](const double&) { return 1.0; }
153         Вызывает GizmoMath::BuildDashedLine(RenderAPI->GetPrimitiveDrawInterface(), DashLineSettings)
157     Иначе
159       Если (bScreenSpace)
161         Объявляет — constexpr double Start = 0.0;
162         Объявляет — constexpr double End = 1.0;
164         Объявляет — const double RadiusScaleStart = GizmoMath::GetPixelToWorldScaleAtScreenFraction(ScreenStartPoint.Z, ScreenEndPoint.Z, Start);
165         Объявляет — const double RadiusScaleEnd = GizmoMath::GetPixelToWorldScaleAtScreenFraction(ScreenStartPoint.Z, ScreenEndPoint.Z, End);
167         Вызывает GizmoElementCylinderLocals::DrawCylinder( PDI, RenderLocalToWorldMatrix, (-FVector::UpVector * HalfHeight) + FVector::UpVector * HalfHeight, FVector::XAxisVector, FVector::YAxisVector, FVector::ZAxisVector, Radius * RadiusScaleStart, Radius * RadiusScaleEnd, HalfHeight, NumSides, UseMaterial->GetRenderProxy(), SDPG_Foreground, Color)
182       Иначе
184         Вызывает GizmoElementCylinderLocals::DrawCylinder( PDI, RenderLocalToWorldMatrix, (-FVector::UpVector * HalfHeight) + FVector::UpVector * HalfHeight, FVector::XAxisVector, FVector::YAxisVector, FVector::ZAxisVector, Radius, Radius, HalfHeight, NumSides, UseMaterial->GetRenderProxy(), SDPG_Foreground, Color)
```

<a id="sym-1443711"></a>

## UGizmoElementCylinder::Render::__anona6e0fdac0202

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementCylinder.cpp, строка 120 · function

```
UGizmoElementCylinder::Render::__anona6e0fdac0202(const double& InParam)
```

Лямбда AST · строки 120–128

```
119 Захват лямбды — [StartDepth = ScreenStartPoint.Z, EndDepth = ScreenEndPoint.Z]
125 Объявляет — const double ClampedParam = FMath::Clamp(InParam, 0.0, 1.0);
127 Возвращает (ClampedParam * StartDepth) / (((1.0 - ClampedParam) * EndDepth) + (ClampedParam * StartDepth))
```

<a id="sym-1443712"></a>

## UGizmoElementCylinder::Render::__anona6e0fdac0302

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementCylinder.cpp, строка 138 · function

```
UGizmoElementCylinder::Render::__anona6e0fdac0302(const double& InParam)
```

Лямбда AST · строки 138–140

```
137 Захват лямбды — [DepthGapCorrection, StartDepth = ScreenStartPoint.Z, EndDepth = ScreenEndPoint.Z]
139 Возвращает DepthGapCorrection * GizmoMath::GetPixelToWorldScaleAtScreenFraction(StartDepth, EndDepth, InParam)
```

<a id="sym-1443713"></a>

## UGizmoElementCylinder::Render::__anona6e0fdac0402

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementCylinder.cpp, строка 150 · function

```
UGizmoElementCylinder::Render::__anona6e0fdac0402(const double& InParam)
```

Лямбда AST · строки 150–150

```
150 Захват лямбды — []
150 Возвращает InParam
```

<a id="sym-1443714"></a>

## UGizmoElementCylinder::Render::__anona6e0fdac0502

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementCylinder.cpp, строка 151 · function

```
UGizmoElementCylinder::Render::__anona6e0fdac0502(const double&)
```

Лямбда AST · строки 151–151

```
151 Захват лямбды — []
151 Возвращает 1.0
```

<a id="sym-1443715"></a>

## UGizmoElementCylinder::LineTrace

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementCylinder.cpp, строка 204 · function

```
FInputRayHit UGizmoElementCylinder::LineTrace(const UGizmoViewContext * ViewContext,const FLineTraceTraversalState & LineTraceState,const FVector & RayOrigin,const FVector & RayDirection,FLineTraceOutput & OutLineTraceOutput)
```

AST · строки 204–277

```
206 Объявляет — FLineTraceTraversalState CurrentLineTraceState(LineTraceState);
207 Объявляет — bool bHittableViewDependent = UpdateLineTraceState(ViewContext, Base, CurrentLineTraceState);
209 Если (bHittableViewDependent)
211   Объявляет — bool bIntersects = false;
212   Объявляет — double RayParam = 0.0;
214   Объявляет — double PixelHitThresholdAdjust = CurrentLineTraceState.PixelToWorldScale * PixelHitDistanceThreshold;
215   Объявляет — double WorldHeight = Height * CurrentLineTraceState.LocalToWorldTransform.GetScale3D().X + PixelHitThresholdAdjust * 2.0;
216   Объявляет — double WorldRadius = Radius * CurrentLineTraceState.LocalToWorldTransform.GetScale3D().X + PixelHitThresholdAdjust;
217   Объявляет — const FVector WorldDirection = CurrentLineTraceState.LocalToWorldTransform.TransformVectorNoScale(Direction);
218   Объявляет — const FVector LocalCenter = Direction * Height * 0.5;
219   Объявляет — const FVector WorldCenter = CurrentLineTraceState.LocalToWorldTransform.TransformPosition(LocalCenter);
223   Объявляет — FVector ClampedRayOrigin(RayOrigin);
224   Объявляет — const double DepthBias = UE::GizmoUtil::ClampRayOrigin(ViewContext, ClampedRayOrigin, RayDirection);
226   Вызывает GizmoMath::RayCylinderIntersection( WorldCenter, WorldDirection, WorldRadius, WorldHeight, ClampedRayOrigin, RayDirection, bIntersects, RayParam)
234   Если (bIntersects)
237     Обновляет RayParam операцией += с DepthBias
239     Объявляет — FInputRayHit RayHit = MakeRayHit(RayParam, OutLineTraceOutput);
241     Объявляет — UE::Geometry::TRay<double> Ray(ClampedRayOrigin, RayDirection);
242     Объявляет — FVector HitPoint = Ray.PointAt(RayParam);
246     Обновляет WorldHeight операцией -= с PixelHitThresholdAdjust * 2.0
247     Обновляет WorldRadius операцией -= с PixelHitThresholdAdjust
249     Объявляет — const double MinimumPixelHitThresholdAdjust = CurrentLineTraceState.PixelToWorldScale * MinimumPixelHitDistanceThreshold;
250     Обновляет WorldHeight операцией += с MinimumPixelHitThresholdAdjust * 2.0
251     Обновляет WorldRadius операцией += с MinimumPixelHitThresholdAdjust
254     Записывает в WorldHeight значение FMath::Max(CurrentLineTraceState.PixelToWorldScale, WorldHeight)
255     Записывает в WorldRadius значение FMath::Max(CurrentLineTraceState.PixelToWorldScale, WorldRadius)
257     Вызывает GizmoMath::RayCylinderIntersection( WorldCenter, WorldDirection, WorldRadius, WorldHeight, ClampedRayOrigin, RayDirection, bIntersects, RayParam)
266     Если (bIntersects)
268       Записывает в RayHit.HitDepth значение RayParam + DepthBias
269       Записывает в OutLineTraceOutput.bIsSurfaceHit значение true
272     Возвращает RayHit
276 Возвращает FInputRayHit()
```

<a id="sym-1443716"></a>

## UGizmoElementCylinder::SetBase

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementCylinder.cpp, строка 279 · function

```
void UGizmoElementCylinder::SetBase(const FVector & InBase)
```

Выполняет присваивание Base из InBase. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 279–282

```
281 Записывает в Base значение InBase
```

<a id="sym-1443717"></a>

## UGizmoElementCylinder::GetBase

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementCylinder.cpp, строка 284 · function

```
FVector UGizmoElementCylinder::GetBase() const
```

AST · строки 284–287

```
286 Возвращает Base
```

<a id="sym-1443718"></a>

## UGizmoElementCylinder::SetDirection

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementCylinder.cpp, строка 289 · function

```
void UGizmoElementCylinder::SetDirection(const FVector & InDirection)
```

AST · строки 289–293

```
291 Записывает в Direction значение InDirection
292 Вызывает Direction.Normalize()
```

<a id="sym-1443719"></a>

## UGizmoElementCylinder::GetDirection

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementCylinder.cpp, строка 295 · function

```
FVector UGizmoElementCylinder::GetDirection() const
```

AST · строки 295–298

```
297 Возвращает Direction
```

<a id="sym-1443720"></a>

## UGizmoElementCylinder::SetHeight

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementCylinder.cpp, строка 300 · function

```
void UGizmoElementCylinder::SetHeight(float InHeight)
```

Выполняет присваивание Height из InHeight. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 300–303

```
302 Записывает в Height значение InHeight
```

<a id="sym-1443721"></a>

## UGizmoElementCylinder::GetHeight

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementCylinder.cpp, строка 305 · function

```
float UGizmoElementCylinder::GetHeight() const
```

AST · строки 305–308

```
307 Возвращает Height
```

<a id="sym-1443722"></a>

## UGizmoElementCylinder::SetRadius

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementCylinder.cpp, строка 310 · function

```
void UGizmoElementCylinder::SetRadius(float InRadius)
```

Выполняет присваивание Radius из InRadius. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 310–313

```
312 Записывает в Radius значение InRadius
```

<a id="sym-1443723"></a>

## UGizmoElementCylinder::GetRadius

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementCylinder.cpp, строка 315 · function

```
float UGizmoElementCylinder::GetRadius() const
```

AST · строки 315–318

```
317 Возвращает Radius
```

<a id="sym-1443724"></a>

## UGizmoElementCylinder::SetNumSides

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementCylinder.cpp, строка 320 · function

```
void UGizmoElementCylinder::SetNumSides(int32 InNumSides)
```

Выполняет присваивание NumSides из InNumSides. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 320–323

```
322 Записывает в NumSides значение InNumSides
```

<a id="sym-1443725"></a>

## UGizmoElementCylinder::GetNumSides

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementCylinder.cpp, строка 325 · function

```
int32 UGizmoElementCylinder::GetNumSides() const
```

AST · строки 325–328

```
327 Возвращает NumSides
```

<a id="sym-1443726"></a>

## UGizmoElementCylinder::SetIsDashed

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementCylinder.cpp, строка 330 · function

```
void UGizmoElementCylinder::SetIsDashed(bool bInDashing)
```

Выполняет присваивание bIsDashed из bInDashing. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 330–333

```
332 Записывает в bIsDashed значение bInDashing
```

<a id="sym-1443727"></a>

## UGizmoElementCylinder::GetIsDashed

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementCylinder.cpp, строка 335 · function

```
bool UGizmoElementCylinder::GetIsDashed() const
```

AST · строки 335–338

```
337 Возвращает bIsDashed
```

<a id="sym-1443728"></a>

## UGizmoElementCylinder::SetDashParameters

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementCylinder.cpp, строка 340 · function

```
void UGizmoElementCylinder::SetDashParameters(const float InDashLength,const TOptional<float> & InGapLength)
```

AST · строки 340–344

```
342 Записывает в DashLength значение InDashLength
343 Записывает в DashGapLength значение InGapLength.Get(InDashLength * 0.5f)
```

<a id="sym-1443729"></a>

## UGizmoElementCylinder::GetDashParameters

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementCylinder.cpp, строка 346 · function

```
void UGizmoElementCylinder::GetDashParameters(float & OutDashLength,float & OutGapLength) const
```

AST · строки 346–350

```
348 Записывает в OutDashLength значение DashLength
349 Записывает в OutGapLength значение DashGapLength
```

<a id="sym-1443730"></a>

## UGizmoElementCylinder::SetScreenSpace

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementCylinder.cpp, строка 352 · function

```
void UGizmoElementCylinder::SetScreenSpace(bool bInScreenSpace)
```

Выполняет присваивание bScreenSpace из bInScreenSpace. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 352–355

```
354 Записывает в bScreenSpace значение bInScreenSpace
```

<a id="sym-1443731"></a>

## UGizmoElementCylinder::GetScreenSpace

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementCylinder.cpp, строка 357 · function

```
bool UGizmoElementCylinder::GetScreenSpace() const
```

AST · строки 357–360

```
359 Возвращает bScreenSpace
```

<a id="sym-1443732"></a>

## UGizmoElementGroupBase::ApplyUniformConstantScaleToTransform

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementGroup.cpp, строка 8 · function

```
void UGizmoElementGroupBase::ApplyUniformConstantScaleToTransform(double PixelToWorldScale,FTransform & InOutLocalToWorldTransform) const
```

Возвращает результат ApplyUniformConstantScaleToTransform с аргументами PixelToWorldScale, InOutLocalToWorldTransform, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8–11

```
10 Возвращает ApplyUniformConstantScaleToTransform(PixelToWorldScale, InOutLocalToWorldTransform, false)
```

<a id="sym-1443733"></a>

## UGizmoElementGroupBase::ApplyUniformConstantScaleToTransform

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementGroup.cpp, строка 13 · function

```
void UGizmoElementGroupBase::ApplyUniformConstantScaleToTransform(double PixelToWorldScale,FTransform & InOutLocalToWorldTransform,const bool bInForceApply) const
```

AST · строки 13–21

```
15 Объявляет — double Scale = InOutLocalToWorldTransform.GetScale3D().X;
16 Если (bInForceApply || bConstantScale)
18   Обновляет Scale операцией *= с PixelToWorldScale
20 Вызывает InOutLocalToWorldTransform.SetScale3D(FVector(Scale, Scale, Scale))
```

<a id="sym-1443734"></a>

## UGizmoElementGroupBase::Render

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementGroup.cpp, строка 23 · function

```
void UGizmoElementGroupBase::Render(IToolsContextRenderAPI * RenderAPI,const FRenderTraversalState & RenderState)
```

AST · строки 23–39

```
25 Объявляет — FRenderTraversalState CurrentRenderState(RenderState);
26 Объявляет — bool bVisibleViewDependent = UpdateRenderState(RenderAPI, FVector::ZeroVector, CurrentRenderState);
28 Если (bVisibleViewDependent)
30   Вызывает ApplyUniformConstantScaleToTransform(CurrentRenderState.PixelToWorldScale, CurrentRenderState.LocalToWorldTransform)
34   Вызывает ForEachSubElement([RenderAPI, &CurrentRenderState](UGizmoElementBase* Element) { Element->Render(RenderAPI, CurrentRenderState); })
```

<a id="sym-1443735"></a>

## UGizmoElementGroupBase::Render::__anon45469dff0102

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementGroup.cpp, строка 35 · function

```
UGizmoElementGroupBase::Render::__anon45469dff0102(UGizmoElementBase* Element)
```

Лямбда AST · строки 35–37

```
34 Захват лямбды — [RenderAPI, &CurrentRenderState]
36 Вызывает Element->Render(RenderAPI, CurrentRenderState)
```

<a id="sym-1443736"></a>

## UGizmoElementGroupBase::DrawHUD

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementGroup.cpp, строка 41 · function

```
void UGizmoElementGroupBase::DrawHUD(FCanvas * Canvas,IToolsContextRenderAPI * RenderAPI,const FRenderTraversalState & RenderState)
```

AST · строки 41–57

```
43 Объявляет — FRenderTraversalState CurrentRenderState(RenderState);
44 Объявляет — bool bVisibleViewDependent = UpdateRenderState(RenderAPI, FVector::ZeroVector, CurrentRenderState);
46 Если (bVisibleViewDependent)
48   Вызывает ApplyUniformConstantScaleToTransform(CurrentRenderState.PixelToWorldScale, CurrentRenderState.LocalToWorldTransform)
52   Вызывает ForEachSubElement([Canvas, RenderAPI, &CurrentRenderState](UGizmoElementBase* Element) { Element->DrawHUD(Canvas, RenderAPI, CurrentRenderState); })
```

<a id="sym-1443737"></a>

## UGizmoElementGroupBase::DrawHUD::__anon45469dff0202

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementGroup.cpp, строка 53 · function

```
UGizmoElementGroupBase::DrawHUD::__anon45469dff0202(UGizmoElementBase* Element)
```

Лямбда AST · строки 53–55

```
52 Захват лямбды — [Canvas, RenderAPI, &CurrentRenderState]
54 Вызывает Element->DrawHUD(Canvas, RenderAPI, CurrentRenderState)
```

<a id="sym-1443738"></a>

## UGizmoElementGroupBase::LineTrace

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementGroup.cpp, строка 59 · function

```
FInputRayHit UGizmoElementGroupBase::LineTrace(const UGizmoViewContext * ViewContext,const FLineTraceTraversalState & LineTraceState,const FVector & RayOrigin,const FVector & RayDirection,FLineTraceOutput & OutLineTraceOutput)
```

AST · строки 59–235

```
61 Объявляет — FInputRayHit Hit;
63 Объявляет — FLineTraceTraversalState CurrentLineTraceState(LineTraceState);
64 Объявляет — bool bHittableViewDependent = UpdateLineTraceState(ViewContext, FVector::ZeroVector, CurrentLineTraceState);
66 Если (bHittableViewDependent)
69   Операция — struct FHitEvaluatorByDistance { /** Replaces the given Existing hit with the New hit if it's a better candidate. */ static void UpdateHit( const EGizmoElementHitSortType InSortType, FInputRayHit& OutTargetOrExistingHit, FLineTraceOutput& OutTargetOrExistingLineTraceOutput, const FInputRayHit& InNewHit, const FLineTraceOutput& InNewLineTraceOutput) { // Early-out if the new hit is not valid if (!InNewHit.bHit) { return; } const bool bIsExistingHitValid = OutTargetOrExistingHit.bHit; bool bUseNewHit = !bIsExistingHitValid; // Use the new hit by default if the existing hit is not valid // If the existing hit was valid, check if the new is better if (bIsExistingHitValid) { const bool bIsNewCloserHit = InNewHit.HitDepth < OutTargetOrExistingHit.HitDepth; bUseNewHit = bIsNewCloserHit; } if (bUseNewHit) { OutTargetOrExistingHit = InNewHit; OutTargetOrExistingLineTraceOutput = InNewLineTraceOutput; } } }
104   Операция — struct FHitEvaluatorByPriority { /** Replaces the given Existing hit with the New hit if it's a better candidate. */
			static void UpdateHit(
				const EGizmoElementHitSortType InSortType,
				FInputRayHit& OutTargetOrExistingHit,
				FLineTraceOutput& OutTargetOrExistingLineTraceOutput,
				const FInputRayHit& InNewHit,
				const FLineTraceOutput& InNewLineTraceOutput)
			{
				// Early-out if the new hit is not valid
				if (!InNewHit.bHit)
				{
					return;
				}

				const bool bIsExistingHitValid = OutTargetOrExistingHit.bHit;
				bool bUseNewHit = !bIsExistingHitValid; // Use the new hit by default if the existing hit is not valid

				// If the existing hit was valid, check if the new is better
				if (bIsExistingHitValid)
				{
					const bool bTestPriority = EnumHasAnyFlags(InSortType, EGizmoElementHitSortType::Priority);
					const bool bTestSurface = EnumHasAnyFlags(InSortType, EGizmoElementHitSortType::Surface);
					const bool bTestClosest = EnumHasAnyFlags(InSortType, EGizmoElementHitSortType::Closest);

					const int32 ExistingPriority = OutTargetOrExistingLineTraceOutput.HitPriority;
					const int32 NewPriority = InNewLineTraceOutput.HitPriority;

					const bool bIsExistingSurfaceHit = OutTargetOrExistingLineTraceOutput.bIsSurfaceHit;
					const bool bIsNewSurfaceHit = InNewLineTraceOutput.bIsSurfaceHit || !bTestSurface;

					const double ExistingHitDepth = OutTargetOrExistingHit.HitDepth;
					const double NewHitDepth = InNewHit.HitDepth;

					const auto ShouldUseNewHit = [&]() -> bool
					{
						// Negative priorities are ALWAYS behind positive priorities, even if exact hits.
						if (bTestPriority && NewPriority < 0 && ExistingPriority >= 0)
						{
							return false;
						}

						// Prefer exact surface hits
						if (bTestSurface)
						{
							if (bIsNewSurfaceHit && !bIsExistingSurfaceHit)
							{
								// New is exact, existing wasn't, so use new return true; } if (!bIsNewSurfaceHit && bIsExistingSurfaceHit) { // Existing hit is exact, new isn't, so keep existing
								return false;	
							}
						}

						// Higher priority win's (unless we already have an exact surface hit) if (bTestPriority && NewPriority > ExistingPriority) { return !(bTestSurface && bIsExistingSurfaceHit); } // Priorities are the same, so if we're testing closest, use that if (bTestClosest && (!bTestPriority || NewPriority == ExistingPriority)) { return NewHitDepth < ExistingHitDepth; } return false; }; bUseNewHit = ShouldUseNewHit(); } if (bUseNewHit) { OutTargetOrExistingHit = InNewHit; OutTargetOrExistingLineTraceOutput = InNewLineTraceOutput; } } }
189   Вызывает ApplyUniformConstantScaleToTransform(CurrentLineTraceState.PixelToWorldScale, CurrentLineTraceState.LocalToWorldTransform)
191   Операция — using FUpdateHitFunc = void(*)( const EGizmoElementHitSortType InSortType, FInputRayHit& OutTargetOrExistingHit, FLineTraceOutput& OutTargetOrExistingLineTraceOutput, const FInputRayHit& InNewHit, const FLineTraceOutput& InNewLineTraceOutput);
198   Объявляет — FUpdateHitFunc UpdateHit = nullptr;
200   Если (CurrentLineTraceState.HitSortType == EGizmoElementHitSortType::Closest)
202     Записывает в UpdateHit значение FHitEvaluatorByDistance::UpdateHit
204   Иначе
206     Записывает в UpdateHit значение FHitEvaluatorByPriority::UpdateHit
209   Если (ensure(UpdateHit))
211     Вызывает ForEachSubElement([&UpdateHit, ViewContext, &CurrentLineTraceState, &RayOrigin, &RayDirection, &Hit, &OutLineTraceOutput](UGizmoElementBase* Element) { FLineTraceOutput NewLineTraceOutput; const FInputRayHit NewHit = Element->LineTrace(ViewContext, CurrentLineTraceState, RayOrigin, RayDirection, NewLineTraceOutput); if (!NewHit.bHit) { return; } UpdateHit( CurrentLineTraceState.HitSortType, Hit, OutLineTraceOutput, NewHit, NewLineTraceOutput); })
226     Если (bHitOwner && Hit.bHit)
228       Вызывает Hit.SetHitObject(this)
229       Записывает в Hit.HitIdentifier значение PartIdentifier
234 Возвращает Hit
```

<a id="sym-1443739"></a>

## UGizmoElementGroupBase::LineTrace::FHitEvaluatorByDistance::UpdateHit

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementGroup.cpp, строка 72 · function

```
void UGizmoElementGroupBase::LineTrace::FHitEvaluatorByDistance::UpdateHit(const EGizmoElementHitSortType InSortType,FInputRayHit & OutTargetOrExistingHit,FLineTraceOutput & OutTargetOrExistingLineTraceOutput,const FInputRayHit & InNewHit,const FLineTraceOutput & InNewLineTraceOutput)
```

AST · строки 72–100

```
80 Если (!InNewHit.bHit)
82   Завершает вызов без значения
85 Объявляет — const bool bIsExistingHitValid = OutTargetOrExistingHit.bHit;
86 Объявляет — bool bUseNewHit = !bIsExistingHitValid;
89 Если (bIsExistingHitValid)
91   Объявляет — const bool bIsNewCloserHit = InNewHit.HitDepth < OutTargetOrExistingHit.HitDepth;
92   Записывает в bUseNewHit значение bIsNewCloserHit
95 Если (bUseNewHit)
97   Записывает в OutTargetOrExistingHit значение InNewHit
98   Записывает в OutTargetOrExistingLineTraceOutput значение InNewLineTraceOutput
```

<a id="sym-1443740"></a>

## UGizmoElementGroupBase::LineTrace::FHitEvaluatorByPriority::UpdateHit

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementGroup.cpp, строка 107 · function

```
void UGizmoElementGroupBase::LineTrace::FHitEvaluatorByPriority::UpdateHit(const EGizmoElementHitSortType InSortType,FInputRayHit & OutTargetOrExistingHit,FLineTraceOutput & OutTargetOrExistingLineTraceOutput,const FInputRayHit & InNewHit,const FLineTraceOutput & InNewLineTraceOutput)
```

AST · строки 107–186

```
115 Если (!InNewHit.bHit)
117   Завершает вызов без значения
120 Объявляет — const bool bIsExistingHitValid = OutTargetOrExistingHit.bHit;
121 Объявляет — bool bUseNewHit = !bIsExistingHitValid;
124 Если (bIsExistingHitValid)
126   Объявляет — const bool bTestPriority = EnumHasAnyFlags(InSortType, EGizmoElementHitSortType::Priority);
127   Объявляет — const bool bTestSurface = EnumHasAnyFlags(InSortType, EGizmoElementHitSortType::Surface);
128   Объявляет — const bool bTestClosest = EnumHasAnyFlags(InSortType, EGizmoElementHitSortType::Closest);
130   Объявляет — const int32 ExistingPriority = OutTargetOrExistingLineTraceOutput.HitPriority;
131   Объявляет — const int32 NewPriority = InNewLineTraceOutput.HitPriority;
133   Объявляет — const bool bIsExistingSurfaceHit = OutTargetOrExistingLineTraceOutput.bIsSurfaceHit;
134   Объявляет — const bool bIsNewSurfaceHit = InNewLineTraceOutput.bIsSurfaceHit || !bTestSurface;
136   Объявляет — const double ExistingHitDepth = OutTargetOrExistingHit.HitDepth;
137   Объявляет — const double NewHitDepth = InNewHit.HitDepth;
139   Объявляет — const auto ShouldUseNewHit = [&]() -> bool { // Negative priorities are ALWAYS behind positive priorities, even if exact hits. if (bTestPriority && NewPriority < 0 && ExistingPriority >= 0) { return false; } // Prefer exact surface hits if (bTestSurface) { if (bIsNewSurfaceHit && !bIsExistingSurfaceHit) { // New is exact, existing wasn't, so use new
								return true;
							}

							if (!bIsNewSurfaceHit && bIsExistingSurfaceHit)
							{
								// Existing hit is exact, new isn't, so keep existing return false; } } // Higher priority win's (unless we already have an exact surface hit)
						if (bTestPriority && NewPriority > ExistingPriority)
						{
							return !(bTestSurface && bIsExistingSurfaceHit);
						}

						// Priorities are the same, so if we're testing closest, use that if (bTestClosest && (!bTestPriority || NewPriority == ExistingPriority)) { return NewHitDepth < ExistingHitDepth; } return false; };
178   Записывает в bUseNewHit значение ShouldUseNewHit()
181 Если (bUseNewHit)
183   Записывает в OutTargetOrExistingHit значение InNewHit
184   Записывает в OutTargetOrExistingLineTraceOutput значение InNewLineTraceOutput
```

<a id="sym-1443741"></a>

## UGizmoElementGroupBase::LineTrace::FHitEvaluatorByPriority::UpdateHit::__anon45469dff0302

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementGroup.cpp, строка 140 · function

```
bool UGizmoElementGroupBase::LineTrace::FHitEvaluatorByPriority::UpdateHit::__anon45469dff0302()
```

Лямбда AST · строки 140–176

```
139 Захват лямбды — [&]
142 Если (bTestPriority && NewPriority < 0 && ExistingPriority >= 0)
144   Возвращает false
148 Если (bTestSurface)
150   Если (bIsNewSurfaceHit && !bIsExistingSurfaceHit)
153     Возвращает true
156   Если (!bIsNewSurfaceHit && bIsExistingSurfaceHit)
159     Возвращает false
164 Если (bTestPriority && NewPriority > ExistingPriority)
166   Возвращает !(bTestSurface && bIsExistingSurfaceHit)
170 Если (bTestClosest && (!bTestPriority || NewPriority == ExistingPriority))
172   Возвращает NewHitDepth < ExistingHitDepth
175 Возвращает false
```

<a id="sym-1443742"></a>

## UGizmoElementGroupBase::LineTrace::__anon45469dff0402

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementGroup.cpp, строка 212 · function

```
UGizmoElementGroupBase::LineTrace::__anon45469dff0402(UGizmoElementBase* Element)
```

Лямбда AST · строки 212–224

```
211 Захват лямбды — [&UpdateHit, ViewContext, &CurrentLineTraceState, &RayOrigin, &RayDirection, &Hit, &OutLineTraceOutput]
213 Объявляет — FLineTraceOutput NewLineTraceOutput;
214 Объявляет — const FInputRayHit NewHit = Element->LineTrace(ViewContext, CurrentLineTraceState, RayOrigin, RayDirection, NewLineTraceOutput);
215 Если (!NewHit.bHit)
217   Завершает вызов без значения
220 Вызывает UpdateHit( CurrentLineTraceState.HitSortType, Hit, OutLineTraceOutput, NewHit, NewLineTraceOutput)
```

<a id="sym-1443743"></a>

## UGizmoElementGroupBase::SetPartIdentifier

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementGroup.cpp, строка 237 · function

```
void UGizmoElementGroupBase::SetPartIdentifier(uint32 InPartId,const bool bInOverrideUnsetChildren,const bool bInOverrideSet)
```

AST · строки 237–256

```
239 Если (!bInOverrideUnsetChildren)
241   Вызывает Super::SetPartIdentifier(InPartId, bInOverrideUnsetChildren)
245 Если (bInOverrideSet || GetPartIdentifier() == 0)
247   Вызывает UGizmoElementBase::SetPartIdentifier(InPartId)
250 Вызывает ForEachSubElement([InPartId, bInOverrideUnsetChildren](UGizmoElementBase* Element) { // By default, bOverrideChildIfSet is true, but we only want that for the root element constexpr bool bOverrideChildIfSet = false; Element->SetPartIdentifier(InPartId, bInOverrideUnsetChildren, bOverrideChildIfSet); })
```

<a id="sym-1443744"></a>

## UGizmoElementGroupBase::SetPartIdentifier::__anon45469dff0502

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementGroup.cpp, строка 251 · function

```
UGizmoElementGroupBase::SetPartIdentifier::__anon45469dff0502(UGizmoElementBase* Element)
```

Лямбда AST · строки 251–255

```
250 Захват лямбды — [InPartId, bInOverrideUnsetChildren]
253 Объявляет — constexpr bool bOverrideChildIfSet = false;
254 Вызывает Element->SetPartIdentifier(InPartId, bInOverrideUnsetChildren, bOverrideChildIfSet)
```

<a id="sym-1443745"></a>

## UGizmoElementGroupBase::FindPartElement

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementGroup.cpp, строка 258 · function

```
UGizmoElementBase * UGizmoElementGroupBase::FindPartElement(const uint32 InPartId)
```

AST · строки 258–269

```
260 Перебор — for (UGizmoElementBase* Element : Elements)
262   Если (Element && Element->GetPartIdentifier() == InPartId)
264     Возвращает Element
268 Возвращает nullptr
```

<a id="sym-1443746"></a>

## UGizmoElementGroupBase::FindPartElement

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementGroup.cpp, строка 271 · function

```
const UGizmoElementBase * UGizmoElementGroupBase::FindPartElement(const uint32 InPartId) const
```

AST · строки 271–282

```
273 Перебор — for (UGizmoElementBase* Element : Elements)
275   Если (Element && Element->GetPartIdentifier() == InPartId)
277     Возвращает Element
281 Возвращает nullptr
```

<a id="sym-1443747"></a>

## UGizmoElementGroupBase::Add

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementGroup.cpp, строка 284 · function

```
void UGizmoElementGroupBase::Add(UGizmoElementBase * InElement)
```

AST · строки 284–290

```
286 Если (!Elements.Contains(InElement))
288   Вызывает Elements.Add(InElement)
```

<a id="sym-1443748"></a>

## UGizmoElementGroupBase::Remove

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementGroup.cpp, строка 292 · function

```
void UGizmoElementGroupBase::Remove(UGizmoElementBase * InElement)
```

AST · строки 292–302

```
294 Если (InElement)
296   Объявляет — int32 Index;
297   Если (Elements.Find(InElement, Index))
299     Вызывает Elements.RemoveAtSwap(Index)
```

<a id="sym-1443749"></a>

## UGizmoElementGroupBase::GetSubElements

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementGroup.cpp, строка 304 · function

```
TConstArrayView<TObjectPtr<UGizmoElementBase>> UGizmoElementGroupBase::GetSubElements() const
```

AST · строки 304–307

```
306 Возвращает Elements
```

<a id="sym-1443750"></a>

## UGizmoElementGroupBase::UpdatePartVisibleState

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementGroup.cpp, строка 309 · function

```
bool UGizmoElementGroupBase::UpdatePartVisibleState(bool bVisible,uint32 InPartIdentifier,bool bInAllowMultipleElements)
```

AST · строки 309–335

```
311 Объявляет — bool bWasUpdated = false;
313 Если (Super::UpdatePartVisibleState(bVisible, InPartIdentifier, bInAllowMultipleElements))
315   Записывает в bWasUpdated значение true
316   Если (bWasUpdated && !bInAllowMultipleElements)
318     Возвращает true
322 Перебор — for (UGizmoElementBase* Element : Elements)
324   Если (Element)
326     Обновляет bWasUpdated операцией |= с Element->UpdatePartVisibleState(bVisible, InPartIdentifier, bInAllowMultipleElements)
327     Если (bWasUpdated && !bInAllowMultipleElements)
329       Возвращает true
334 Возвращает bWasUpdated
```

<a id="sym-1443751"></a>

## UGizmoElementGroupBase::GetPartVisibleState

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementGroup.cpp, строка 337 · function

```
TOptional<bool> UGizmoElementGroupBase::GetPartVisibleState(uint32 InPartIdentifier) const
```

AST · строки 337–358

```
339 Объявляет — TOptional<bool> Result = Super::GetPartVisibleState(InPartIdentifier);
340 Если (Result.IsSet())
342   Возвращает Result
345 Перебор — for (UGizmoElementBase* Element : Elements)
347   Если (Element)
349     Записывает в Result значение Element->GetPartVisibleState(InPartIdentifier)
350     Если (Result.IsSet())
352       Возвращает Result
357 Возвращает TOptional<bool>()
```

<a id="sym-1443752"></a>

## UGizmoElementGroupBase::UpdatePartHittableState

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementGroup.cpp, строка 361 · function

```
bool UGizmoElementGroupBase::UpdatePartHittableState(bool bHittable,uint32 InPartIdentifier,bool bInAllowMultipleElements)
```

AST · строки 361–387

```
363 Объявляет — bool bWasUpdated = false;
365 Если (Super::UpdatePartHittableState(bHittable, InPartIdentifier, bInAllowMultipleElements))
367   Записывает в bWasUpdated значение true
368   Если (bWasUpdated && !bInAllowMultipleElements)
370     Возвращает true
374 Перебор — for (UGizmoElementBase* Element : Elements)
376   Если (Element)
378     Обновляет bWasUpdated операцией |= с Element->UpdatePartHittableState(bHittable, InPartIdentifier, bInAllowMultipleElements)
379     Если (bWasUpdated && !bInAllowMultipleElements)
381       Возвращает true
386 Возвращает bWasUpdated
```

<a id="sym-1443753"></a>

## UGizmoElementGroupBase::GetPartHittableState

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementGroup.cpp, строка 389 · function

```
TOptional<bool> UGizmoElementGroupBase::GetPartHittableState(uint32 InPartIdentifier) const
```

AST · строки 389–410

```
391 Объявляет — TOptional<bool> Result = Super::GetPartHittableState(InPartIdentifier);
392 Если (Result.IsSet())
394   Возвращает Result
397 Перебор — for (UGizmoElementBase* Element : Elements)
399   Если (Element)
401     Записывает в Result значение Element->GetPartHittableState(InPartIdentifier)
402     Если (Result.IsSet())
404       Возвращает Result
409 Возвращает TOptional<bool>()
```

<a id="sym-1443754"></a>

## UGizmoElementGroupBase::UpdatePartInteractionState

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementGroup.cpp, строка 412 · function

```
bool UGizmoElementGroupBase::UpdatePartInteractionState(EGizmoElementInteractionState InInteractionState,uint32 InPartIdentifier,bool bInAllowMultipleElements)
```

AST · строки 412–438

```
414 Объявляет — bool bWasUpdated = false;
416 Если (Super::UpdatePartInteractionState(InInteractionState, InPartIdentifier, bInAllowMultipleElements))
418   Записывает в bWasUpdated значение true
419   Если (bWasUpdated && !bInAllowMultipleElements)
421     Возвращает true
425 Перебор — for (UGizmoElementBase* Element : Elements)
427   Если (Element)
429     Обновляет bWasUpdated операцией |= с Element->UpdatePartInteractionState(InInteractionState, InPartIdentifier, bInAllowMultipleElements)
430     Если (bWasUpdated && !bInAllowMultipleElements)
432       Возвращает true
437 Возвращает bWasUpdated
```

<a id="sym-1443755"></a>

## UGizmoElementGroupBase::GetPartInteractionState

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementGroup.cpp, строка 441 · function

```
TOptional<EGizmoElementInteractionState> UGizmoElementGroupBase::GetPartInteractionState(uint32 InPartIdentifier) const
```

AST · строки 441–462

```
443 Объявляет — TOptional<EGizmoElementInteractionState> Result = Super::GetPartInteractionState(InPartIdentifier);
444 Если (Result.IsSet())
446   Возвращает Result
449 Перебор — for (UGizmoElementBase* Element : Elements)
451   Если (Element)
453     Записывает в Result значение Element->GetPartInteractionState(InPartIdentifier)
454     Если (Result.IsSet())
456       Возвращает Result
461 Возвращает TOptional<EGizmoElementInteractionState>()
```

<a id="sym-1443756"></a>

## UGizmoElementGroupBase::SetConstantScale

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementGroup.cpp, строка 464 · function

```
void UGizmoElementGroupBase::SetConstantScale(bool bInConstantScale)
```

Выполняет присваивание bConstantScale из bInConstantScale. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 464–467

```
466 Записывает в bConstantScale значение bInConstantScale
```

<a id="sym-1443757"></a>

## UGizmoElementGroupBase::GetConstantScale

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementGroup.cpp, строка 469 · function

```
bool UGizmoElementGroupBase::GetConstantScale() const
```

AST · строки 469–472

```
471 Возвращает bConstantScale
```

<a id="sym-1443758"></a>

## UGizmoElementGroupBase::SetHitOwner

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementGroup.cpp, строка 474 · function

```
void UGizmoElementGroupBase::SetHitOwner(bool bInHitOwner)
```

Выполняет присваивание bHitOwner из bInHitOwner. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 474–477

```
476 Записывает в bHitOwner значение bInHitOwner
```

<a id="sym-1443759"></a>

## UGizmoElementGroupBase::GetHitOwner

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementGroup.cpp, строка 479 · function

```
bool UGizmoElementGroupBase::GetHitOwner() const
```

AST · строки 479–482

```
481 Возвращает bHitOwner
```

<a id="sym-1443760"></a>

## UE::InteractiveToolsFramework::Private::GizmoElementHitTargetLocals::ToggleElementInteractionState

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementHitTargets.cpp, строка 19 · function

```
void UE::InteractiveToolsFramework::Private::GizmoElementHitTargetLocals::ToggleElementInteractionState(UGizmoElementBase * InGizmoElement,const EGizmoElementInteractionState InState,const bool bInStateEnable)
```

AST · строки 19–27

```
21 Если (!InGizmoElement)
23   Завершает вызов без значения
26 Вызывает InGizmoElement->SetElementInteractionState(bInStateEnable ? InState : EGizmoElementInteractionState::None)
```

<a id="sym-1443761"></a>

## UE::InteractiveToolsFramework::Private::GizmoElementHitTargetLocals::ToggleElementPartInteractionState

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementHitTargets.cpp, строка 30 · function

```
void UE::InteractiveToolsFramework::Private::GizmoElementHitTargetLocals::ToggleElementPartInteractionState(UGizmoElementBase * InGizmoElement,const uint32 InPartId,const EGizmoElementInteractionState InState,const bool bInStateEnable,const bool bInAllowMultipleElements=false)
```

AST · строки 30–38

```
32 Если (!InGizmoElement)
34   Завершает вызов без значения
37 Вызывает InGizmoElement->UpdatePartInteractionState(bInStateEnable ? InState : EGizmoElementInteractionState::None, InPartId, bInAllowMultipleElements)
```

<a id="sym-1443762"></a>

## UGizmoElementHitTarget::IsHit

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementHitTargets.cpp, строка 42 · function

```
FInputRayHit UGizmoElementHitTarget::IsHit(const FInputDeviceRay & ClickPos) const
```

AST · строки 42–59

```
44 Если (GizmoElement && GizmoViewContext && GizmoTransformProxy && (!Condition || Condition(ClickPos)))
46   Объявляет — FTransform Transform = GizmoTransformProxy->GetTransform();
47   Если (TransformAdjuster.IsValid())
49     Записывает в Transform значение TransformAdjuster->GetAdjustedComponentToWorld(*GizmoViewContext, Transform)
52   Объявляет — UGizmoElementBase::FLineTraceTraversalState LineTraceState;
53   Вызывает LineTraceState.Initialize(GizmoViewContext, Transform)
55   Объявляет — UGizmoElementBase::FLineTraceOutput LineTraceOutput;
56   Возвращает GizmoElement->LineTrace(GizmoViewContext, LineTraceState, ClickPos.WorldRay.Origin, ClickPos.WorldRay.Direction, LineTraceOutput)
58 Возвращает FInputRayHit()
```

<a id="sym-1443763"></a>

## UGizmoElementHitTarget::UpdateHoverState

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementHitTargets.cpp, строка 61 · function

```
void UGizmoElementHitTarget::UpdateHoverState(bool bHovering)
```

AST · строки 61–78

```
63 Если (!GizmoElement)
65   Завершает вызов без значения
68 Если (bHovering)
70   Вызывает GizmoElement->SetElementInteractionState(EGizmoElementInteractionState::Hovering)
74 Иначе
74   Если (GizmoElement->GetElementInteractionState() != EGizmoElementInteractionState::Interacting)
76     Вызывает GizmoElement->SetElementInteractionState(EGizmoElementInteractionState::None)
```

<a id="sym-1443764"></a>

## UGizmoElementHitTarget::UpdateInteractingState

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementHitTargets.cpp, строка 80 · function

```
void UGizmoElementHitTarget::UpdateInteractingState(bool bInteracting)
```

AST · строки 80–85

```
82 Объявляет — using namespace UE::InteractiveToolsFramework::Private::GizmoElementHitTargetLocals;
84 Вызывает ToggleElementInteractionState(GizmoElement, EGizmoElementInteractionState::Interacting, bInteracting)
```

<a id="sym-1443765"></a>

## UGizmoElementHitTarget::UpdateSelectedState

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementHitTargets.cpp, строка 87 · function

```
void UGizmoElementHitTarget::UpdateSelectedState(bool bInSelected)
```

AST · строки 87–92

```
89 Объявляет — using namespace UE::InteractiveToolsFramework::Private::GizmoElementHitTargetLocals;
91 Вызывает ToggleElementInteractionState(GizmoElement, EGizmoElementInteractionState::Selected, bInSelected)
```

<a id="sym-1443766"></a>

## UGizmoElementHitTarget::UpdateSubdueState

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementHitTargets.cpp, строка 94 · function

```
void UGizmoElementHitTarget::UpdateSubdueState(bool bSubdued)
```

AST · строки 94–99

```
96 Объявляет — using namespace UE::InteractiveToolsFramework::Private::GizmoElementHitTargetLocals;
98 Вызывает ToggleElementInteractionState(GizmoElement, EGizmoElementInteractionState::Subdued, bSubdued)
```

<a id="sym-1443767"></a>

## UGizmoElementHitTarget::SetTransformAdjuster

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementHitTargets.cpp, строка 101 · function

```
void UGizmoElementHitTarget::SetTransformAdjuster(const TSharedPtr<UE::GizmoRenderingUtil::IViewBasedTransformAdjuster> & InAdjuster)
```

Выполняет присваивание TransformAdjuster из InAdjuster. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 101–104

```
103 Записывает в TransformAdjuster значение InAdjuster
```

<a id="sym-1443768"></a>

## UGizmoElementHitTarget::GetTransformAdjuster

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementHitTargets.cpp, строка 106 · function

```
TSharedPtr<UE::GizmoRenderingUtil::IViewBasedTransformAdjuster> UGizmoElementHitTarget::GetTransformAdjuster() const
```

AST · строки 106–109

```
108 Возвращает TransformAdjuster
```

<a id="sym-1443769"></a>

## UGizmoElementHitTarget::Construct

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementHitTargets.cpp, строка 111 · function

```
UGizmoElementHitTarget * UGizmoElementHitTarget::Construct(UGizmoElementBase * InGizmoElement,UGizmoViewContext * InGizmoViewContext,UObject * Outer)
```

AST · строки 111–117

```
113 Объявляет — UGizmoElementHitTarget* NewHitTarget = NewObject<UGizmoElementHitTarget>(Outer);
114 Записывает в NewHitTarget->GizmoElement значение InGizmoElement
115 Записывает в NewHitTarget->GizmoViewContext значение InGizmoViewContext
116 Возвращает NewHitTarget
```

<a id="sym-1443770"></a>

## UGizmoElementHitMultiTarget::IsHit

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementHitTargets.cpp, строка 119 · function

```
FInputRayHit UGizmoElementHitMultiTarget::IsHit(const FInputDeviceRay & ClickPos) const
```

AST · строки 119–136

```
121 Если (GizmoElement && GizmoViewContext && GizmoTransformProxy && (!Condition || Condition(ClickPos)))
123   Объявляет — FTransform Transform = GizmoTransformProxy->GetTransform();
124   Если (TransformAdjuster.IsValid())
126     Записывает в Transform значение TransformAdjuster->GetAdjustedComponentToWorld(*GizmoViewContext, Transform)
129   Объявляет — UGizmoElementBase::FLineTraceTraversalState LineTraceState;
130   Вызывает LineTraceState.Initialize(GizmoViewContext, Transform)
132   Объявляет — UGizmoElementBase::FLineTraceOutput LineTraceOutput;
133   Возвращает GizmoElement->LineTrace(GizmoViewContext, LineTraceState, ClickPos.WorldRay.Origin, ClickPos.WorldRay.Direction, LineTraceOutput)
135 Возвращает FInputRayHit()
```

<a id="sym-1443771"></a>

## UGizmoElementHitMultiTarget::UpdateHoverState

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementHitTargets.cpp, строка 138 · function

```
void UGizmoElementHitMultiTarget::UpdateHoverState(bool bInHovering,uint32 PartIdentifier)
```

AST · строки 138–143

```
140 Объявляет — using namespace UE::InteractiveToolsFramework::Private::GizmoElementHitTargetLocals;
142 Возвращает UpdateHoverState(bInHovering, PartIdentifier, bAllowMultiElementParts)
```

<a id="sym-1443772"></a>

## UGizmoElementHitMultiTarget::UpdateHoverState

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementHitTargets.cpp, строка 145 · function

```
void UGizmoElementHitMultiTarget::UpdateHoverState(bool bInHovering,uint32 PartIdentifier,bool bInAllowMultipleElements)
```

AST · строки 145–168

```
147 Если (!GizmoElement)
149   Завершает вызов без значения
152 Если (bInHovering)
154   Вызывает GizmoElement->UpdatePartInteractionState(EGizmoElementInteractionState::Hovering, PartIdentifier, bInAllowMultipleElements)
156 Иначе
160   Объявляет — TOptional<EGizmoElementInteractionState> InteractionStateResult = GizmoElement->GetPartInteractionState(PartIdentifier);
161   Если (InteractionStateResult.IsSet() && InteractionStateResult.GetValue() == EGizmoElementInteractionState::Interacting)
163     Завершает вызов без значения
166   Вызывает GizmoElement->UpdatePartInteractionState(EGizmoElementInteractionState::None, PartIdentifier, bInAllowMultipleElements)
```

<a id="sym-1443773"></a>

## UGizmoElementHitMultiTarget::UpdateInteractingState

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementHitTargets.cpp, строка 170 · function

```
void UGizmoElementHitMultiTarget::UpdateInteractingState(bool bInInteracting,uint32 PartIdentifier)
```

AST · строки 170–175

```
172 Объявляет — using namespace UE::InteractiveToolsFramework::Private::GizmoElementHitTargetLocals;
174 Вызывает UpdateInteractingState(bInInteracting, PartIdentifier, bAllowMultiElementParts)
```

<a id="sym-1443774"></a>

## UGizmoElementHitMultiTarget::UpdateInteractingState

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementHitTargets.cpp, строка 177 · function

```
void UGizmoElementHitMultiTarget::UpdateInteractingState(bool bInInteracting,uint32 PartIdentifier,bool bInAllowMultipleElements)
```

AST · строки 177–182

```
179 Объявляет — using namespace UE::InteractiveToolsFramework::Private::GizmoElementHitTargetLocals;
181 Вызывает ToggleElementPartInteractionState(GizmoElement, PartIdentifier, EGizmoElementInteractionState::Interacting, bInInteracting, bInAllowMultipleElements)
```

<a id="sym-1443775"></a>

## UGizmoElementHitMultiTarget::UpdateSelectedState

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementHitTargets.cpp, строка 184 · function

```
void UGizmoElementHitMultiTarget::UpdateSelectedState(bool bInSelected,uint32 PartIdentifier)
```

AST · строки 184–189

```
186 Объявляет — using namespace UE::InteractiveToolsFramework::Private::GizmoElementHitTargetLocals;
188 Вызывает UpdateSelectedState(bInSelected, PartIdentifier, bAllowMultiElementParts)
```

<a id="sym-1443776"></a>

## UGizmoElementHitMultiTarget::UpdateSelectedState

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementHitTargets.cpp, строка 191 · function

```
void UGizmoElementHitMultiTarget::UpdateSelectedState(bool bInSelected,uint32 PartIdentifier,bool bInAllowMultipleElements)
```

AST · строки 191–196

```
193 Объявляет — using namespace UE::InteractiveToolsFramework::Private::GizmoElementHitTargetLocals;
195 Вызывает ToggleElementPartInteractionState(GizmoElement, PartIdentifier, EGizmoElementInteractionState::Selected, bInSelected, bInAllowMultipleElements)
```

<a id="sym-1443777"></a>

## UGizmoElementHitMultiTarget::UpdateSubdueState

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementHitTargets.cpp, строка 198 · function

```
void UGizmoElementHitMultiTarget::UpdateSubdueState(bool bInSubdued,uint32 PartIdentifier)
```

AST · строки 198–203

```
200 Объявляет — using namespace UE::InteractiveToolsFramework::Private::GizmoElementHitTargetLocals;
202 Вызывает UpdateSubdueState(bInSubdued, PartIdentifier, bAllowMultiElementParts)
```

<a id="sym-1443778"></a>

## UGizmoElementHitMultiTarget::UpdateSubdueState

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementHitTargets.cpp, строка 205 · function

```
void UGizmoElementHitMultiTarget::UpdateSubdueState(bool bInSubdued,uint32 PartIdentifier,bool bInAllowMultipleElements)
```

AST · строки 205–210

```
207 Объявляет — using namespace UE::InteractiveToolsFramework::Private::GizmoElementHitTargetLocals;
209 Вызывает ToggleElementPartInteractionState(GizmoElement, PartIdentifier, EGizmoElementInteractionState::Subdued, bInSubdued, bInAllowMultipleElements)
```

<a id="sym-1443779"></a>

## UGizmoElementHitMultiTarget::UpdateHittableState

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementHitTargets.cpp, строка 212 · function

```
void UGizmoElementHitMultiTarget::UpdateHittableState(bool bHittable,uint32 PartIdentifier)
```

AST · строки 212–217

```
214 Объявляет — using namespace UE::InteractiveToolsFramework::Private::GizmoElementHitTargetLocals;
216 Вызывает UpdateHittableState(bHittable, PartIdentifier, bAllowMultiElementParts)
```

<a id="sym-1443780"></a>

## UGizmoElementHitMultiTarget::UpdateHittableState

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementHitTargets.cpp, строка 219 · function

```
void UGizmoElementHitMultiTarget::UpdateHittableState(bool bHittable,uint32 PartIdentifier,bool bInAllowMultipleElements)
```

AST · строки 219–227

```
221 Если (!GizmoElement)
223   Завершает вызов без значения
226 Вызывает GizmoElement->UpdatePartHittableState(bHittable, PartIdentifier, bInAllowMultipleElements)
```

<a id="sym-1443781"></a>

## UGizmoElementHitMultiTarget::SetTransformAdjuster

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementHitTargets.cpp, строка 229 · function

```
void UGizmoElementHitMultiTarget::SetTransformAdjuster(const TSharedPtr<UE::GizmoRenderingUtil::IViewBasedTransformAdjuster> & InAdjuster)
```

Выполняет присваивание TransformAdjuster из InAdjuster. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 229–232

```
231 Записывает в TransformAdjuster значение InAdjuster
```

<a id="sym-1443782"></a>

## UGizmoElementHitMultiTarget::GetTransformAdjuster

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementHitTargets.cpp, строка 234 · function

```
TSharedPtr<UE::GizmoRenderingUtil::IViewBasedTransformAdjuster> UGizmoElementHitMultiTarget::GetTransformAdjuster() const
```

AST · строки 234–237

```
236 Возвращает TransformAdjuster
```

<a id="sym-1443783"></a>

## UGizmoElementHitMultiTarget::Construct

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementHitTargets.cpp, строка 239 · function

```
UGizmoElementHitMultiTarget * UGizmoElementHitMultiTarget::Construct(UGizmoElementBase * InGizmoElement,UGizmoViewContext * InGizmoViewContext,UObject * Outer)
```

AST · строки 239–245

```
241 Объявляет — UGizmoElementHitMultiTarget* NewHitTarget = NewObject<UGizmoElementHitMultiTarget>(Outer);
242 Записывает в NewHitTarget->GizmoElement значение InGizmoElement
243 Записывает в NewHitTarget->GizmoViewContext значение InGizmoViewContext
244 Возвращает NewHitTarget
```

<a id="sym-1443784"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementLineBase.cpp, строка 7 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogGizmoElementLineBase,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1443785"></a>

## UGizmoElementLineBase::UpdateRenderState

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementLineBase.cpp, строка 9 · function

```
bool UGizmoElementLineBase::UpdateRenderState(IToolsContextRenderAPI * RenderAPI,const FVector & InLocalOrigin,FRenderTraversalState & InOutRenderState)
```

AST · строки 9–14

```
11 Вызывает InOutRenderState.LineRenderState.Update(LineRenderAttributes)
13 Возвращает Super::UpdateRenderState(RenderAPI, InLocalOrigin, InOutRenderState)
```

<a id="sym-1443786"></a>

## UGizmoElementLineBase::GetCurrentLineThickness

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementLineBase.cpp, строка 16 · function

```
float UGizmoElementLineBase::GetCurrentLineThickness(bool bPerspectiveView,float InViewFOV) const
```

AST · строки 16–54

```
18 Объявляет — float CurrentLineThickness;
20 Объявляет — auto GetMultipliedLineThickness = [this](float InMultiplier) -> float { return (LineThickness > UE_SMALL_NUMBER ? LineThickness * InMultiplier : InMultiplier); };
25 Выбор ветви — switch (ElementInteractionState)
27   Ветка EGizmoElementInteractionState::Hovering
28     Записывает в CurrentLineThickness значение GetMultipliedLineThickness(HoverLineThicknessMultiplier)
29     Выходит из ближайшего цикла или switch — break;
31   Ветка EGizmoElementInteractionState::Interacting
32     Записывает в CurrentLineThickness значение GetMultipliedLineThickness(InteractLineThicknessMultiplier)
33     Выходит из ближайшего цикла или switch — break;
35   Ветка EGizmoElementInteractionState::Selected
36     Записывает в CurrentLineThickness значение GetMultipliedLineThickness(SelectLineThicknessMultiplier)
37     Выходит из ближайшего цикла или switch — break;
39   Ветка EGizmoElementInteractionState::Subdued
40     Записывает в CurrentLineThickness значение GetMultipliedLineThickness(SubdueLineThicknessMultiplier)
41     Выходит из ближайшего цикла или switch — break;
43   Ветка default
44     Записывает в CurrentLineThickness значение LineThickness
45     Выходит из ближайшего цикла или switch — break;
48 Если (bPerspectiveView)
50   Обновляет CurrentLineThickness операцией *= с (InViewFOV / 90.0f)
53 Возвращает CurrentLineThickness
```

<a id="sym-1443787"></a>

## UGizmoElementLineBase::GetCurrentLineThickness::__anondd44fd950102

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementLineBase.cpp, строка 21 · function

```
float UGizmoElementLineBase::GetCurrentLineThickness::__anondd44fd950102(float InMultiplier)
```

Лямбда AST · строки 21–23

```
20 Захват лямбды — [this]
22 Возвращает (LineThickness > UE_SMALL_NUMBER ? LineThickness * InMultiplier : InMultiplier)
```

<a id="sym-1443788"></a>

## UGizmoElementLineBase::SetLineThickness

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementLineBase.cpp, строка 56 · function

```
void UGizmoElementLineBase::SetLineThickness(float InLineThickness)
```

AST · строки 56–67

```
58 Если (InLineThickness < 0.0f)
60   Вызывает UE_LOGF(LogGizmoElementLineBase, Warning, "Invalid gizmo element line thickness %f, will be set to 0.0.", InLineThickness)
61   Записывает в LineThickness значение 0.0f
63 Иначе
65   Записывает в LineThickness значение InLineThickness
```

<a id="sym-1443789"></a>

## UGizmoElementLineBase::GetLineThickness

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementLineBase.cpp, строка 69 · function

```
float UGizmoElementLineBase::GetLineThickness() const
```

AST · строки 69–72

```
71 Возвращает LineThickness
```

<a id="sym-1443790"></a>

## UGizmoElementLineBase::SetHoverLineThicknessMultiplier

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementLineBase.cpp, строка 74 · function

```
void UGizmoElementLineBase::SetHoverLineThicknessMultiplier(float InHoverLineThicknessMultiplier)
```

Выполняет присваивание HoverLineThicknessMultiplier из InHoverLineThicknessMultiplier. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 74–77

```
76 Записывает в HoverLineThicknessMultiplier значение InHoverLineThicknessMultiplier
```

<a id="sym-1443791"></a>

## UGizmoElementLineBase::GetHoverLineThicknessMultiplier

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementLineBase.cpp, строка 79 · function

```
float UGizmoElementLineBase::GetHoverLineThicknessMultiplier() const
```

AST · строки 79–82

```
81 Возвращает HoverLineThicknessMultiplier
```

<a id="sym-1443792"></a>

## UGizmoElementLineBase::SetInteractLineThicknessMultiplier

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementLineBase.cpp, строка 84 · function

```
void UGizmoElementLineBase::SetInteractLineThicknessMultiplier(float InInteractLineThicknessMultiplier)
```

Выполняет присваивание InteractLineThicknessMultiplier из InInteractLineThicknessMultiplier. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 84–87

```
86 Записывает в InteractLineThicknessMultiplier значение InInteractLineThicknessMultiplier
```

<a id="sym-1443793"></a>

## UGizmoElementLineBase::GetInteractLineThicknessMultiplier

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementLineBase.cpp, строка 89 · function

```
float UGizmoElementLineBase::GetInteractLineThicknessMultiplier() const
```

AST · строки 89–92

```
91 Возвращает InteractLineThicknessMultiplier
```

<a id="sym-1443794"></a>

## UGizmoElementLineBase::SetSelectLineThicknessMultiplier

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementLineBase.cpp, строка 94 · function

```
void UGizmoElementLineBase::SetSelectLineThicknessMultiplier(float InSelectLineThicknessMultiplier)
```

Выполняет присваивание SelectLineThicknessMultiplier из InSelectLineThicknessMultiplier. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 94–97

```
96 Записывает в SelectLineThicknessMultiplier значение InSelectLineThicknessMultiplier
```

<a id="sym-1443795"></a>

## UGizmoElementLineBase::GetSelectLineThicknessMultiplier

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementLineBase.cpp, строка 99 · function

```
float UGizmoElementLineBase::GetSelectLineThicknessMultiplier() const
```

AST · строки 99–102

```
101 Возвращает SelectLineThicknessMultiplier
```

<a id="sym-1443796"></a>

## UGizmoElementLineBase::SetSubdueLineThicknessMultiplier

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementLineBase.cpp, строка 104 · function

```
void UGizmoElementLineBase::SetSubdueLineThicknessMultiplier(float InSubdueLineThicknessMultiplier)
```

Выполняет присваивание SubdueLineThicknessMultiplier из InSubdueLineThicknessMultiplier. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 104–107

```
106 Записывает в SubdueLineThicknessMultiplier значение InSubdueLineThicknessMultiplier
```

<a id="sym-1443797"></a>

## UGizmoElementLineBase::GetSubdueLineThicknessMultiplier

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementLineBase.cpp, строка 109 · function

```
float UGizmoElementLineBase::GetSubdueLineThicknessMultiplier() const
```

AST · строки 109–112

```
111 Возвращает SubdueLineThicknessMultiplier
```

<a id="sym-1443798"></a>

## UGizmoElementLineBase::SetScreenSpaceLine

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementLineBase.cpp, строка 114 · function

```
void UGizmoElementLineBase::SetScreenSpaceLine(bool bInScreenSpaceLine)
```

Выполняет присваивание bScreenSpaceLine из bInScreenSpaceLine. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 114–117

```
116 Записывает в bScreenSpaceLine значение bInScreenSpaceLine
```

<a id="sym-1443799"></a>

## UGizmoElementLineBase::GetScreenSpaceLine

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementLineBase.cpp, строка 119 · function

```
bool UGizmoElementLineBase::GetScreenSpaceLine() const
```

AST · строки 119–122

```
121 Возвращает bScreenSpaceLine
```

<a id="sym-1443800"></a>

## UGizmoElementLineBase::SetLineColor

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementLineBase.cpp, строка 124 · function

```
void UGizmoElementLineBase::SetLineColor(FLinearColor InLineColor,bool InOverridesChildState)
```

Передаёт управление LineRenderAttributes.LineColor.SetColor с аргументами InLineColor, InOverridesChildState. Сам вызов записан как отдельная инструкция.

AST · строки 124–127

```
126 Вызывает LineRenderAttributes.LineColor.SetColor(InLineColor, InOverridesChildState)
```

<a id="sym-1443801"></a>

## UGizmoElementLineBase::GetLineColor

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementLineBase.cpp, строка 129 · function

```
FLinearColor UGizmoElementLineBase::GetLineColor() const
```

Возвращает результат LineRenderAttributes.LineColor.GetColor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–132

```
131 Возвращает LineRenderAttributes.LineColor.GetColor()
```

<a id="sym-1443802"></a>

## UGizmoElementLineBase::HasLineColor

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementLineBase.cpp, строка 134 · function

```
bool UGizmoElementLineBase::HasLineColor() const
```

AST · строки 134–137

```
136 Возвращает LineRenderAttributes.LineColor.bHasValue
```

<a id="sym-1443803"></a>

## UGizmoElementLineBase::DoesLineColorOverrideChildState

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementLineBase.cpp, строка 139 · function

```
bool UGizmoElementLineBase::DoesLineColorOverrideChildState() const
```

AST · строки 139–142

```
141 Возвращает LineRenderAttributes.LineColor.bOverridesChildState
```

<a id="sym-1443804"></a>

## UGizmoElementLineBase::ClearLineColor

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementLineBase.cpp, строка 144 · function

```
void UGizmoElementLineBase::ClearLineColor()
```

Передаёт управление LineRenderAttributes.LineColor.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 144–147

```
146 Вызывает LineRenderAttributes.LineColor.Reset()
```

<a id="sym-1443805"></a>

## UGizmoElementLineBase::SetHoverLineColor

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementLineBase.cpp, строка 149 · function

```
void UGizmoElementLineBase::SetHoverLineColor(FLinearColor InHoverLineColor,bool InOverridesChildState)
```

Передаёт управление LineRenderAttributes.HoverLineColor.SetColor с аргументами InHoverLineColor, InOverridesChildState. Сам вызов записан как отдельная инструкция.

AST · строки 149–152

```
151 Вызывает LineRenderAttributes.HoverLineColor.SetColor(InHoverLineColor, InOverridesChildState)
```

<a id="sym-1443806"></a>

## UGizmoElementLineBase::GetHoverLineColor

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementLineBase.cpp, строка 154 · function

```
FLinearColor UGizmoElementLineBase::GetHoverLineColor() const
```

Возвращает результат LineRenderAttributes.HoverLineColor.GetColor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 154–157

```
156 Возвращает LineRenderAttributes.HoverLineColor.GetColor()
```

<a id="sym-1443807"></a>

## UGizmoElementLineBase::HasHoverLineColor

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementLineBase.cpp, строка 158 · function

```
bool UGizmoElementLineBase::HasHoverLineColor() const
```

AST · строки 158–161

```
160 Возвращает LineRenderAttributes.HoverLineColor.bHasValue
```

<a id="sym-1443808"></a>

## UGizmoElementLineBase::DoesHoverLineColorOverrideChildState

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementLineBase.cpp, строка 163 · function

```
bool UGizmoElementLineBase::DoesHoverLineColorOverrideChildState() const
```

AST · строки 163–166

```
165 Возвращает LineRenderAttributes.HoverLineColor.bOverridesChildState
```

<a id="sym-1443809"></a>

## UGizmoElementLineBase::ClearHoverLineColor

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementLineBase.cpp, строка 168 · function

```
void UGizmoElementLineBase::ClearHoverLineColor()
```

Передаёт управление LineRenderAttributes.HoverLineColor.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 168–171

```
170 Вызывает LineRenderAttributes.HoverLineColor.Reset()
```

<a id="sym-1443810"></a>

## UGizmoElementLineBase::SetInteractLineColor

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementLineBase.cpp, строка 173 · function

```
void UGizmoElementLineBase::SetInteractLineColor(FLinearColor InInteractLineColor,bool InOverridesChildState)
```

Передаёт управление LineRenderAttributes.InteractLineColor.SetColor с аргументами InInteractLineColor, InOverridesChildState. Сам вызов записан как отдельная инструкция.

AST · строки 173–176

```
175 Вызывает LineRenderAttributes.InteractLineColor.SetColor(InInteractLineColor, InOverridesChildState)
```

<a id="sym-1443811"></a>

## UGizmoElementLineBase::GetInteractLineColor

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementLineBase.cpp, строка 178 · function

```
FLinearColor UGizmoElementLineBase::GetInteractLineColor() const
```

Возвращает результат LineRenderAttributes.InteractLineColor.GetColor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 178–181

```
180 Возвращает LineRenderAttributes.InteractLineColor.GetColor()
```

<a id="sym-1443812"></a>

## UGizmoElementLineBase::HasInteractLineColor

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementLineBase.cpp, строка 182 · function

```
bool UGizmoElementLineBase::HasInteractLineColor() const
```

AST · строки 182–185

```
184 Возвращает LineRenderAttributes.InteractLineColor.bHasValue
```

<a id="sym-1443813"></a>

## UGizmoElementLineBase::DoesInteractLineColorOverrideChildState

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementLineBase.cpp, строка 187 · function

```
bool UGizmoElementLineBase::DoesInteractLineColorOverrideChildState() const
```

AST · строки 187–190

```
189 Возвращает LineRenderAttributes.InteractLineColor.bOverridesChildState
```

<a id="sym-1443814"></a>

## UGizmoElementLineBase::ClearInteractLineColor

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementLineBase.cpp, строка 192 · function

```
void UGizmoElementLineBase::ClearInteractLineColor()
```

Передаёт управление LineRenderAttributes.InteractLineColor.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 192–195

```
194 Вызывает LineRenderAttributes.InteractLineColor.Reset()
```

<a id="sym-1443815"></a>

## UGizmoElementLineBase::SetSelectLineColor

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementLineBase.cpp, строка 197 · function

```
void UGizmoElementLineBase::SetSelectLineColor(FLinearColor InColor,bool InOverridesChildState)
```

Передаёт управление LineRenderAttributes.SelectLineColor.SetColor с аргументами InColor, InOverridesChildState. Сам вызов записан как отдельная инструкция.

AST · строки 197–200

```
199 Вызывает LineRenderAttributes.SelectLineColor.SetColor(InColor, InOverridesChildState)
```

<a id="sym-1443816"></a>

## UGizmoElementLineBase::GetSelectLineColor

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementLineBase.cpp, строка 202 · function

```
FLinearColor UGizmoElementLineBase::GetSelectLineColor() const
```

Возвращает результат LineRenderAttributes.SelectLineColor.GetColor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 202–205

```
204 Возвращает LineRenderAttributes.SelectLineColor.GetColor()
```

<a id="sym-1443817"></a>

## UGizmoElementLineBase::HasSelectLineColor

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementLineBase.cpp, строка 207 · function

```
bool UGizmoElementLineBase::HasSelectLineColor() const
```

AST · строки 207–210

```
209 Возвращает LineRenderAttributes.SelectLineColor.bHasValue
```

<a id="sym-1443818"></a>

## UGizmoElementLineBase::DoesSelectLineColorOverrideChildState

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementLineBase.cpp, строка 212 · function

```
bool UGizmoElementLineBase::DoesSelectLineColorOverrideChildState() const
```

AST · строки 212–215

```
214 Возвращает LineRenderAttributes.SelectLineColor.bOverridesChildState
```

<a id="sym-1443819"></a>

## UGizmoElementLineBase::ClearSelectLineColor

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementLineBase.cpp, строка 217 · function

```
void UGizmoElementLineBase::ClearSelectLineColor()
```

Передаёт управление LineRenderAttributes.SelectLineColor.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 217–220

```
219 Вызывает LineRenderAttributes.SelectLineColor.Reset()
```

<a id="sym-1443820"></a>

## UGizmoElementLineBase::SetSubdueLineColor

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementLineBase.cpp, строка 222 · function

```
void UGizmoElementLineBase::SetSubdueLineColor(FLinearColor InColor,bool InOverridesChildState)
```

Передаёт управление LineRenderAttributes.SubdueLineColor.SetColor с аргументами InColor, InOverridesChildState. Сам вызов записан как отдельная инструкция.

AST · строки 222–225

```
224 Вызывает LineRenderAttributes.SubdueLineColor.SetColor(InColor, InOverridesChildState)
```

<a id="sym-1443821"></a>

## UGizmoElementLineBase::GetSubdueLineColor

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementLineBase.cpp, строка 227 · function

```
FLinearColor UGizmoElementLineBase::GetSubdueLineColor() const
```

Возвращает результат LineRenderAttributes.SubdueLineColor.GetColor без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 227–230

```
229 Возвращает LineRenderAttributes.SubdueLineColor.GetColor()
```

<a id="sym-1443822"></a>

## UGizmoElementLineBase::HasSubdueLineColor

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementLineBase.cpp, строка 232 · function

```
bool UGizmoElementLineBase::HasSubdueLineColor() const
```

AST · строки 232–235

```
234 Возвращает LineRenderAttributes.SubdueLineColor.bHasValue
```

<a id="sym-1443823"></a>

## UGizmoElementLineBase::DoesSubdueLineColorOverrideChildState

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementLineBase.cpp, строка 237 · function

```
bool UGizmoElementLineBase::DoesSubdueLineColorOverrideChildState() const
```

AST · строки 237–240

```
239 Возвращает LineRenderAttributes.SubdueLineColor.bOverridesChildState
```

<a id="sym-1443824"></a>

## UGizmoElementLineBase::ClearSubdueLineColor

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementLineBase.cpp, строка 242 · function

```
void UGizmoElementLineBase::ClearSubdueLineColor()
```

Передаёт управление LineRenderAttributes.SubdueLineColor.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 242–245

```
244 Вызывает LineRenderAttributes.SubdueLineColor.Reset()
```

<a id="sym-1443825"></a>

## UGizmoElementLineStrip::Render

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementLineStrip.cpp, строка 14 · function

```
void UGizmoElementLineStrip::Render(IToolsContextRenderAPI * RenderAPI,const FRenderTraversalState & RenderState)
```

AST · строки 14–60

```
16 Если (!ensure(RenderAPI))
18   Завершает вызов без значения
21 Объявляет — FRenderTraversalState CurrentRenderState(RenderState);
22 Объявляет — const bool bVisibleViewDependent = UpdateRenderState(RenderAPI, Base, CurrentRenderState);
24 Если (bVisibleViewDependent && Vertices.Num() > 1)
26   Объявляет — FPrimitiveDrawInterface* PDI = RenderAPI->GetPrimitiveDrawInterface();
27   Вызывает ComputeProjectedVertices(RenderState.LocalToWorldTransform, true)
29   Объявляет — const FSceneView* View = RenderAPI->GetSceneView();
30   Если (!ensure(View))
32     Завершает вызов без значения
35   Объявляет — const float CurrentLineThickness = GetCurrentLineThickness(View->IsPerspectiveProjection(), View->FOV);
36   Объявляет — const FColor LineColor = CurrentRenderState.GetCurrentLineColor().ToFColor(true);
39   Объявляет — const float LineDepthBias = 1.0f + CurrentLineThickness;
41   Если (bDrawLineStrip)
43     Цикл — for(int32 Index = 0; Index < ProjectedVertices.Num() - 1; Index++)
45       Объявляет — const FVector& A = ProjectedVertices[Index];
46       Объявляет — const FVector& B = ProjectedVertices[Index+1];
47       Вызывает PDI->DrawLine(A, B, LineColor, SDPG_Foreground, CurrentLineThickness, LineDepthBias, bScreenSpaceLine)
50   Иначе
52     Цикл — for(int32 Index = 0; Index < ProjectedVertices.Num(); Index+=2)
54       Объявляет — const FVector& A = ProjectedVertices[Index];
55       Объявляет — const FVector& B = ProjectedVertices[Index+1];
56       Вызывает PDI->DrawLine(A, B, LineColor, SDPG_Foreground, CurrentLineThickness, LineDepthBias, bScreenSpaceLine)
```

<a id="sym-1443826"></a>

## UGizmoElementLineStrip::LineTrace

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementLineStrip.cpp, строка 62 · function

```
FInputRayHit UGizmoElementLineStrip::LineTrace(const UGizmoViewContext * ViewContext,const FLineTraceTraversalState & LineTraceState,const FVector & RayOrigin,const FVector & RayDirection,FLineTraceOutput & OutLineTraceOutput)
```

AST · строки 62–116

```
64 Объявляет — FLineTraceTraversalState CurrentLineTraceState(LineTraceState);
65 Объявляет — const bool bHittableViewDependent = UpdateLineTraceState(ViewContext, Base, CurrentLineTraceState);
67 Если (bHittableViewDependent && Vertices.Num() > 1)
69   Объявляет — const double PixelHitThresholdAdjust = CurrentLineTraceState.PixelToWorldScale * PixelHitDistanceThreshold;
70   Вызывает ComputeProjectedVertices(CurrentLineTraceState.LocalToWorldTransform, false)
72   Объявляет — const FRay Ray(RayOrigin, RayDirection);
73   Объявляет — const FVector RayB = Ray.Origin + Ray.Direction * 10000.0;
74   Объявляет — auto Intersect = [Ray, RayB](const FVector& A, const FVector&B, double InTolerance, double& Distance) -> bool { FVector HitPointA = Ray.Origin; FVector HitPointB = A; FMath::SegmentDistToSegmentSafe(Ray.Origin, RayB, A, B, HitPointA, HitPointB); if(HitPointA.Equals(Ray.Origin)) { return false; } Distance = FVector::Distance(HitPointA, HitPointB); return Distance < InTolerance; };
88   Объявляет — double HitDepth = 0;
89   Если (bDrawLineStrip)
91     Цикл — for(int32 Index = 0; Index < ProjectedVertices.Num() - 1; Index++)
93       Объявляет — const FVector& A = ProjectedVertices[Index];
94       Объявляет — const FVector& B = ProjectedVertices[Index+1];
95       Если (Intersect(A, B, PixelHitThresholdAdjust, HitDepth))
97         Возвращает MakeRayHit(HitDepth, OutLineTraceOutput)
101   Иначе
103     Цикл — for(int32 Index = 0; Index < ProjectedVertices.Num(); Index+=2)
105       Объявляет — const FVector& A = ProjectedVertices[Index];
106       Объявляет — const FVector& B = ProjectedVertices[Index+1];
107       Если (Intersect(A, B, PixelHitThresholdAdjust, HitDepth))
109         Возвращает MakeRayHit(HitDepth, OutLineTraceOutput)
115 Возвращает FInputRayHit()
```

<a id="sym-1443827"></a>

## UGizmoElementLineStrip::LineTrace::__anon8bf26e0c0102

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementLineStrip.cpp, строка 75 · function

```
bool UGizmoElementLineStrip::LineTrace::__anon8bf26e0c0102(const FVector& A, const FVector&B, double InTolerance, double& Distance)
```

Лямбда AST · строки 75–86

```
74 Захват лямбды — [Ray, RayB]
76 Объявляет — FVector HitPointA = Ray.Origin;
77 Объявляет — FVector HitPointB = A;
78 Вызывает FMath::SegmentDistToSegmentSafe(Ray.Origin, RayB, A, B, HitPointA, HitPointB)
79 Если (HitPointA.Equals(Ray.Origin))
81   Возвращает false
84 Записывает в Distance значение FVector::Distance(HitPointA, HitPointB)
85 Возвращает Distance < InTolerance
```

<a id="sym-1443828"></a>

## UGizmoElementLineStrip::SetVertices

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementLineStrip.cpp, строка 118 · function

```
void UGizmoElementLineStrip::SetVertices(const TArrayView<const FVector> & InVertices)
```

Выполняет присваивание Vertices из InVertices. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 118–121

```
120 Записывает в Vertices значение InVertices
```

<a id="sym-1443829"></a>

## UGizmoElementLineStrip::GetVertices

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementLineStrip.cpp, строка 123 · function

```
const TArray<FVector> & UGizmoElementLineStrip::GetVertices() const
```

Границы Ctags · строки 123–126

```
125 Возвращает Vertices
```

<a id="sym-1443830"></a>

## UGizmoElementLineStrip::SetBase

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementLineStrip.cpp, строка 128 · function

```
void UGizmoElementLineStrip::SetBase(FVector InBase)
```

Выполняет присваивание Base из InBase. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 128–131

```
130 Записывает в Base значение InBase
```

<a id="sym-1443831"></a>

## UGizmoElementLineStrip::GetBase

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementLineStrip.cpp, строка 133 · function

```
FVector UGizmoElementLineStrip::GetBase() const
```

AST · строки 133–136

```
135 Возвращает Base
```

<a id="sym-1443832"></a>

## UGizmoElementLineStrip::SetUpDirection

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementLineStrip.cpp, строка 138 · function

```
void UGizmoElementLineStrip::SetUpDirection(const FVector & InUpDirection)
```

AST · строки 138–141

```
140 Записывает в UpDirection значение InUpDirection.GetSafeNormal()
```

<a id="sym-1443833"></a>

## UGizmoElementLineStrip::GetUpDirection

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementLineStrip.cpp, строка 143 · function

```
FVector UGizmoElementLineStrip::GetUpDirection() const
```

AST · строки 143–146

```
145 Возвращает UpDirection
```

<a id="sym-1443834"></a>

## UGizmoElementLineStrip::SetSideDirection

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementLineStrip.cpp, строка 148 · function

```
void UGizmoElementLineStrip::SetSideDirection(const FVector & InSideDirection)
```

AST · строки 148–151

```
150 Записывает в SideDirection значение InSideDirection.GetSafeNormal()
```

<a id="sym-1443835"></a>

## UGizmoElementLineStrip::GetSideDirection

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementLineStrip.cpp, строка 153 · function

```
FVector UGizmoElementLineStrip::GetSideDirection() const
```

AST · строки 153–156

```
155 Возвращает SideDirection
```

<a id="sym-1443836"></a>

## UGizmoElementLineStrip::SetDrawLineStrip

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementLineStrip.cpp, строка 158 · function

```
void UGizmoElementLineStrip::SetDrawLineStrip(bool InDrawLineStrip)
```

Выполняет присваивание bDrawLineStrip из InDrawLineStrip. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 158–161

```
160 Записывает в bDrawLineStrip значение InDrawLineStrip
```

<a id="sym-1443837"></a>

## UGizmoElementLineStrip::GetDrawLineStrip

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementLineStrip.cpp, строка 163 · function

```
bool UGizmoElementLineStrip::GetDrawLineStrip() const
```

AST · строки 163–166

```
165 Возвращает bDrawLineStrip
```

<a id="sym-1443838"></a>

## UGizmoElementLineStrip::ComputeProjectedVertices

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementLineStrip.cpp, строка 168 · function

```
void UGizmoElementLineStrip::ComputeProjectedVertices(const FTransform & InLocalToWorldTransform,bool bIncludeBase)
```

AST · строки 168–184

```
170 Объявляет — const FVector WorldUpAxis = InLocalToWorldTransform.TransformVectorNoScale(UpDirection);
171 Объявляет — const FVector WorldSideAxis = InLocalToWorldTransform.TransformVectorNoScale(SideDirection);
172 Объявляет — const FVector WorldNormal = FVector::CrossProduct(WorldSideAxis, WorldUpAxis);
173 Объявляет — const FVector WorldCenter = InLocalToWorldTransform.TransformPosition(bIncludeBase ? Base : FVector::ZeroVector);
174 Объявляет — const FVector WorldScale = InLocalToWorldTransform.GetScale3D();
176 Вызывает ProjectedVertices.Reset()
177 Вызывает ProjectedVertices.Reserve(Vertices.Num())
179 Цикл — for(int32 Index = 0; Index < Vertices.Num(); Index++)
181   Объявляет — FVector Vertex = Vertices[Index] * WorldScale;
182   Вызывает ProjectedVertices.Add(WorldCenter + WorldNormal * Vertex.X + WorldSideAxis * Vertex.Y + WorldUpAxis * Vertex.Z)
```

<a id="sym-1443839"></a>

## UGizmoElementRectangle::Render

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementRectangle.cpp, строка 13 · function

```
void UGizmoElementRectangle::Render(IToolsContextRenderAPI * RenderAPI,const FRenderTraversalState & RenderState)
```

AST · строки 13–59

```
15 Если (!ensure(RenderAPI))
17   Завершает вызов без значения
20 Объявляет — FRenderTraversalState CurrentRenderState(RenderState);
21 Объявляет — bool bVisibleViewDependent = UpdateRenderState(RenderAPI, Center, CurrentRenderState);
23 Если (bVisibleViewDependent)
25   Объявляет — const FVector WorldUpAxis = CurrentRenderState.LocalToWorldTransform.TransformVectorNoScale(UpDirection);
26   Объявляет — const FVector WorldSideAxis = CurrentRenderState.LocalToWorldTransform.TransformVectorNoScale(SideDirection);
27   Объявляет — const FVector WorldCenter = CurrentRenderState.LocalToWorldTransform.TransformPosition(FVector::ZeroVector);
28   Объявляет — const float WorldWidth = static_cast<float>(Width * CurrentRenderState.LocalToWorldTransform.GetScale3D().X);
29   Объявляет — const float WorldHeight = static_cast<float>(Height * CurrentRenderState.LocalToWorldTransform.GetScale3D().X);
31   Объявляет — FPrimitiveDrawInterface* PDI = RenderAPI->GetPrimitiveDrawInterface();
33   Если (bDrawMesh)
35     Если (const UMaterialInterface* UseMaterial = CurrentRenderState.GetCurrentMaterial())
37       Объявляет — FColor VertexColor = CurrentRenderState.GetCurrentVertexColor().ToFColor(true);
38       Вызывает DrawRectangleMesh(PDI, WorldCenter, WorldUpAxis, WorldSideAxis, VertexColor, WorldWidth, WorldHeight, UseMaterial->GetRenderProxy(), SDPG_Foreground)
42   Если (bDrawLine)
44     Объявляет — const FSceneView* View = RenderAPI->GetSceneView();
45     Если (!ensure(View))
47       Завершает вызов без значения
50     Объявляет — float CurrentLineThickness = GetCurrentLineThickness(View->IsPerspectiveProjection(), View->FOV);
53     Объявляет — const float LineDepthBias = 1.0f + CurrentLineThickness;
55     Объявляет — FColor LineColor = CurrentRenderState.GetCurrentLineColor().ToFColor(true);
56     Вызывает DrawRectangle(PDI, WorldCenter, WorldUpAxis, WorldSideAxis, LineColor, WorldWidth, WorldHeight, SDPG_Foreground, CurrentLineThickness, LineDepthBias, bScreenSpaceLine)
```

<a id="sym-1443840"></a>

## UGizmoElementRectangle::LineTrace

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementRectangle.cpp, строка 61 · function

```
FInputRayHit UGizmoElementRectangle::LineTrace(const UGizmoViewContext * ViewContext,const FLineTraceTraversalState & LineTraceState,const FVector & RayOrigin,const FVector & RayDirection,FLineTraceOutput & OutLineTraceOutput)
```

AST · строки 61–148

```
63 Объявляет — FLineTraceTraversalState CurrentLineTraceState(LineTraceState);
64 Объявляет — bool bHittableViewDependent = UpdateLineTraceState(ViewContext, Center, CurrentLineTraceState);
66 Если (bHittableViewDependent)
68   Объявляет — FTransform LocalToWorldTransform = CurrentLineTraceState.LocalToWorldTransform;
69   Объявляет — const FVector WorldUpAxis = LocalToWorldTransform.TransformVectorNoScale(UpDirection);
70   Объявляет — const FVector WorldSideAxis = LocalToWorldTransform.TransformVectorNoScale(SideDirection);
71   Объявляет — const FVector WorldNormal = FVector::CrossProduct(WorldUpAxis, WorldSideAxis);
72   Объявляет — const FVector WorldCenter = LocalToWorldTransform.TransformPosition(FVector::ZeroVector);
73   Объявляет — const double Scale = LocalToWorldTransform.GetScale3D().X;
74   Объявляет — const double PixelHitThresholdAdjust = CurrentLineTraceState.PixelToWorldScale * PixelHitDistanceThreshold;
75   Объявляет — double WorldHeight = Scale * Height + PixelHitThresholdAdjust * 2.0;
76   Объявляет — double WorldWidth = Scale * Width + PixelHitThresholdAdjust * 2.0;
77   Объявляет — const FVector Base = WorldCenter - WorldUpAxis * WorldHeight * 0.5 - WorldSideAxis * WorldWidth * 0.5;
80   Если (FMath::IsNearlyZero(FVector::DotProduct(WorldNormal, RayDirection)))
82     Возвращает FInputRayHit()
85   Если (bHitMesh)
87     Объявляет — FPlane Plane(Base, WorldNormal);
88     Объявляет — double HitDepth = FMath::RayPlaneIntersectionParam(RayOrigin, RayDirection, Plane);
89     Если (HitDepth < UE_DOUBLE_SMALL_NUMBER)
91       Возвращает FInputRayHit()
94     Объявляет — FVector HitPoint = RayOrigin + RayDirection * HitDepth;
95     Объявляет — FVector HitOffset = HitPoint - Base;
96     Объявляет — double HdU = FVector::DotProduct(HitOffset, WorldUpAxis);
97     Объявляет — double HdS = FVector::DotProduct(HitOffset, WorldSideAxis);
100     Если (HdU >= UE_DOUBLE_SMALL_NUMBER && HdU <= WorldHeight && HdS >= UE_DOUBLE_SMALL_NUMBER && HdS <= WorldWidth)
102       Объявляет — FInputRayHit RayHit = MakeRayHit(HitDepth, OutLineTraceOutput);
105       Объявляет — const double MinimumPixelHitThresholdAdjust = CurrentLineTraceState.PixelToWorldScale * MinimumPixelHitDistanceThreshold;
106       Записывает в WorldHeight значение Scale * Height + MinimumPixelHitThresholdAdjust * 2.0
107       Записывает в WorldWidth значение Scale * Width + MinimumPixelHitThresholdAdjust * 2.0
108       Записывает в OutLineTraceOutput.bIsSurfaceHit значение HdU <= WorldHeight && HdS <= WorldWidth
110       Возвращает RayHit
113   Иначе
113     Если (bHitLine)
115       Объявляет — FPlane Plane(Base, WorldNormal);
116       Объявляет — double HitDepth = FMath::RayPlaneIntersectionParam(RayOrigin, RayDirection, Plane);
117       Если (HitDepth < UE_DOUBLE_SMALL_NUMBER)
119         Возвращает FInputRayHit()
122       Объявляет — FVector HitPoint = RayOrigin + RayDirection * HitDepth;
123       Объявляет — FVector HitOffset = HitPoint - Base;
124       Объявляет — double HdU = FVector::DotProduct(HitOffset, WorldUpAxis);
125       Объявляет — double HdS = FVector::DotProduct(HitOffset, WorldSideAxis);
127       Объявляет — double HitBuffer = PixelHitThresholdAdjust + LineThickness;
130       Если (HdU >= UE_DOUBLE_SMALL_NUMBER && HdU <= WorldHeight && HdS >= UE_DOUBLE_SMALL_NUMBER && HdS <= WorldWidth && (HdS <= HitBuffer || HdS >= WorldWidth - HitBuffer || HdU <= HitBuffer || HdU >= WorldHeight - HitBuffer))
134         Объявляет — FInputRayHit RayHit = MakeRayHit(HitDepth, OutLineTraceOutput);
137         Объявляет — const double MinimumPixelHitThresholdAdjust = CurrentLineTraceState.PixelToWorldScale * MinimumPixelHitDistanceThreshold;
138         Записывает в HitBuffer значение MinimumPixelHitThresholdAdjust + LineThickness
139         Записывает в OutLineTraceOutput.bIsSurfaceHit значение (HdS <= HitBuffer || HdS >= WorldWidth - HitBuffer || HdU <= HitBuffer || HdU >= WorldHeight - HitBuffer)
142         Возвращает RayHit
147 Возвращает FInputRayHit()
```

<a id="sym-1443841"></a>

## UGizmoElementRectangle::SetCenter

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementRectangle.cpp, строка 150 · function

```
void UGizmoElementRectangle::SetCenter(FVector InCenter)
```

Выполняет присваивание Center из InCenter. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 150–153

```
152 Записывает в Center значение InCenter
```

<a id="sym-1443842"></a>

## UGizmoElementRectangle::GetCenter

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementRectangle.cpp, строка 155 · function

```
FVector UGizmoElementRectangle::GetCenter() const
```

AST · строки 155–158

```
157 Возвращает Center
```

<a id="sym-1443843"></a>

## UGizmoElementRectangle::SetWidth

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementRectangle.cpp, строка 160 · function

```
void UGizmoElementRectangle::SetWidth(float InWidth)
```

Выполняет присваивание Width из InWidth. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 160–163

```
162 Записывает в Width значение InWidth
```

<a id="sym-1443844"></a>

## UGizmoElementRectangle::GetWidth

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementRectangle.cpp, строка 165 · function

```
float UGizmoElementRectangle::GetWidth() const
```

AST · строки 165–168

```
167 Возвращает Width
```

<a id="sym-1443845"></a>

## UGizmoElementRectangle::SetHeight

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementRectangle.cpp, строка 170 · function

```
void UGizmoElementRectangle::SetHeight(float InHeight)
```

Выполняет присваивание Height из InHeight. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 170–173

```
172 Записывает в Height значение InHeight
```

<a id="sym-1443846"></a>

## UGizmoElementRectangle::GetHeight

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementRectangle.cpp, строка 175 · function

```
float UGizmoElementRectangle::GetHeight() const
```

AST · строки 175–178

```
177 Возвращает Height
```

<a id="sym-1443847"></a>

## UGizmoElementRectangle::SetUpDirection

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementRectangle.cpp, строка 180 · function

```
void UGizmoElementRectangle::SetUpDirection(const FVector & InUpDirection)
```

AST · строки 180–183

```
182 Записывает в UpDirection значение InUpDirection.GetSafeNormal()
```

<a id="sym-1443848"></a>

## UGizmoElementRectangle::GetUpDirection

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementRectangle.cpp, строка 185 · function

```
FVector UGizmoElementRectangle::GetUpDirection() const
```

AST · строки 185–188

```
187 Возвращает UpDirection
```

<a id="sym-1443849"></a>

## UGizmoElementRectangle::SetSideDirection

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementRectangle.cpp, строка 190 · function

```
void UGizmoElementRectangle::SetSideDirection(const FVector & InSideDirection)
```

AST · строки 190–193

```
192 Записывает в SideDirection значение InSideDirection.GetSafeNormal()
```

<a id="sym-1443850"></a>

## UGizmoElementRectangle::GetSideDirection

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementRectangle.cpp, строка 195 · function

```
FVector UGizmoElementRectangle::GetSideDirection() const
```

AST · строки 195–198

```
197 Возвращает SideDirection
```

<a id="sym-1443851"></a>

## UGizmoElementRectangle::SetDrawMesh

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementRectangle.cpp, строка 200 · function

```
void UGizmoElementRectangle::SetDrawMesh(bool InDrawMesh)
```

Выполняет присваивание bDrawMesh из InDrawMesh. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 200–203

```
202 Записывает в bDrawMesh значение InDrawMesh
```

<a id="sym-1443852"></a>

## UGizmoElementRectangle::GetDrawMesh

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementRectangle.cpp, строка 204 · function

```
bool UGizmoElementRectangle::GetDrawMesh() const
```

AST · строки 204–207

```
206 Возвращает bDrawMesh
```

<a id="sym-1443853"></a>

## UGizmoElementRectangle::SetDrawLine

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementRectangle.cpp, строка 209 · function

```
void UGizmoElementRectangle::SetDrawLine(bool InDrawLine)
```

Выполняет присваивание bDrawLine из InDrawLine. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 209–212

```
211 Записывает в bDrawLine значение InDrawLine
```

<a id="sym-1443854"></a>

## UGizmoElementRectangle::GetDrawLine

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementRectangle.cpp, строка 214 · function

```
bool UGizmoElementRectangle::GetDrawLine() const
```

AST · строки 214–217

```
216 Возвращает bDrawLine
```

<a id="sym-1443855"></a>

## UGizmoElementRectangle::SetHitMesh

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementRectangle.cpp, строка 219 · function

```
void UGizmoElementRectangle::SetHitMesh(bool InHitMesh)
```

Выполняет присваивание bHitMesh из InHitMesh. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 219–222

```
221 Записывает в bHitMesh значение InHitMesh
```

<a id="sym-1443856"></a>

## UGizmoElementRectangle::GetHitMesh

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementRectangle.cpp, строка 224 · function

```
bool UGizmoElementRectangle::GetHitMesh() const
```

AST · строки 224–227

```
226 Возвращает bHitMesh
```

<a id="sym-1443857"></a>

## UGizmoElementRectangle::SetHitLine

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementRectangle.cpp, строка 229 · function

```
void UGizmoElementRectangle::SetHitLine(bool InHitLine)
```

Выполняет присваивание bHitLine из InHitLine. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 229–232

```
231 Записывает в bHitLine значение InHitLine
```

<a id="sym-1443858"></a>

## UGizmoElementRectangle::GetHitLine

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementRectangle.cpp, строка 234 · function

```
bool UGizmoElementRectangle::GetHitLine() const
```

AST · строки 234–237

```
236 Возвращает bHitLine
```

<a id="sym-1443859"></a>

## FGizmoElementColorAttribute::GetColor

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementRenderState.cpp, строка 8 · function

```
FLinearColor FGizmoElementColorAttribute::GetColor() const
```

AST · строки 8–15

```
10 Если (bHasValue)
12   Возвращает Value
14 Возвращает DefaultColor
```

<a id="sym-1443860"></a>

## FGizmoElementColorAttribute::SetColor

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementRenderState.cpp, строка 17 · function

```
void FGizmoElementColorAttribute::SetColor(FLinearColor InColor,bool InOverridesChildState)
```

AST · строки 17–22

```
19 Записывает в Value значение InColor
20 Записывает в bHasValue значение true
21 Записывает в bOverridesChildState значение InOverridesChildState
```

<a id="sym-1443861"></a>

## FGizmoElementColorAttribute::Reset

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementRenderState.cpp, строка 24 · function

```
void FGizmoElementColorAttribute::Reset()
```

AST · строки 24–29

```
26 Записывает в Value значение DefaultColor
27 Записывает в bHasValue значение false
28 Записывает в bOverridesChildState значение false
```

<a id="sym-1443862"></a>

## FGizmoElementColorAttribute::UpdateState

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementRenderState.cpp, строка 31 · function

```
void FGizmoElementColorAttribute::UpdateState(const FGizmoElementColorAttribute & InChildColorAttribute)
```

AST · строки 31–39

```
33 Если (InChildColorAttribute.bHasValue && !(bOverridesChildState && bHasValue))
35   Записывает в Value значение InChildColorAttribute.Value
36   Записывает в bHasValue значение true
37   Записывает в bOverridesChildState значение InChildColorAttribute.bOverridesChildState
```

<a id="sym-1443863"></a>

## FGizmoElementMaterialAttribute::GetMaterial

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementRenderState.cpp, строка 41 · function

```
const UMaterialInterface * FGizmoElementMaterialAttribute::GetMaterial() const
```

AST · строки 41–48

```
43 Если (Value.IsValid())
45   Возвращает Value.Get()
47 Возвращает nullptr
```

<a id="sym-1443864"></a>

## FGizmoElementMaterialAttribute::GetMaterial

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementRenderState.cpp, строка 50 · function

```
UMaterialInterface * FGizmoElementMaterialAttribute::GetMaterial()
```

AST · строки 50–57

```
52 Если (Value.IsValid())
54   Возвращает Value.Get()
56 Возвращает nullptr
```

<a id="sym-1443865"></a>

## FGizmoElementMaterialAttribute::SetMaterial

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementRenderState.cpp, строка 59 · function

```
void FGizmoElementMaterialAttribute::SetMaterial(TWeakObjectPtr<UMaterialInterface> InMaterial,bool InOverridesChildState)
```

AST · строки 59–63

```
61 Записывает в Value значение InMaterial
62 Записывает в bOverridesChildState значение InOverridesChildState
```

<a id="sym-1443866"></a>

## FGizmoElementMaterialAttribute::Reset

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementRenderState.cpp, строка 65 · function

```
void FGizmoElementMaterialAttribute::Reset()
```

AST · строки 65–69

```
67 Записывает в Value значение nullptr
68 Записывает в bOverridesChildState значение false
```

<a id="sym-1443867"></a>

## FGizmoElementMaterialAttribute::UpdateState

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementRenderState.cpp, строка 71 · function

```
void FGizmoElementMaterialAttribute::UpdateState(const FGizmoElementMaterialAttribute & InChildMaterialAttribute)
```

AST · строки 71–78

```
73 Если (InChildMaterialAttribute.Value != nullptr && !(bOverridesChildState && Value != nullptr))
75   Записывает в Value значение InChildMaterialAttribute.Value
76   Записывает в bOverridesChildState значение InChildMaterialAttribute.bOverridesChildState
```

<a id="sym-1443868"></a>

## FGizmoElementMeshRenderStateAttributes::GetMaterial

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementRenderState.cpp, строка 80 · function

```
const UMaterialInterface * FGizmoElementMeshRenderStateAttributes::GetMaterial(EGizmoElementInteractionState InteractionState)
```

Возвращает результат GetMaterialInternal с аргументами InteractionState. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–83

```
82 Возвращает GetMaterialInternal(InteractionState)
```

<a id="sym-1443869"></a>

## FGizmoElementMeshRenderStateAttributes::GetMaterial

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementRenderState.cpp, строка 85 · function

```
const UMaterialInterface * FGizmoElementMeshRenderStateAttributes::GetMaterial(EGizmoElementInteractionState InteractionState) const
```

Возвращает результат GetMaterialInternal с аргументами InteractionState. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–88

```
87 Возвращает GetMaterialInternal(InteractionState)
```

<a id="sym-1443870"></a>

## FGizmoElementMeshRenderStateAttributes::GetMaterialInternal

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementRenderState.cpp, строка 90 · function

```
const UMaterialInterface * FGizmoElementMeshRenderStateAttributes::GetMaterialInternal(EGizmoElementInteractionState InteractionState) const
```

AST · строки 90–111

```
92 Выбор ветви — switch (InteractionState)
94   Ветка EGizmoElementInteractionState::Hovering
95     Возвращает HoverMaterial.GetMaterial()
97   Ветка EGizmoElementInteractionState::Interacting
98     Возвращает InteractMaterial.GetMaterial()
100   Ветка EGizmoElementInteractionState::Selected
101     Возвращает SelectMaterial.GetMaterial() ? SelectMaterial.GetMaterial() : InteractMaterial.GetMaterial()
103   Ветка EGizmoElementInteractionState::Subdued
104     Возвращает SubdueMaterial.GetMaterial() ? SubdueMaterial.GetMaterial() : Material.GetMaterial()
106   Ветка default
107     Выходит из ближайшего цикла или switch — break;
110 Возвращает Material.GetMaterial()
```

<a id="sym-1443871"></a>

## FGizmoElementMeshRenderStateAttributes::GetVertexColor

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementRenderState.cpp, строка 113 · function

```
FLinearColor FGizmoElementMeshRenderStateAttributes::GetVertexColor(EGizmoElementInteractionState InteractionState)
```

Возвращает результат GetVertexColorInternal с аргументами InteractionState. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–116

```
115 Возвращает GetVertexColorInternal(InteractionState)
```

<a id="sym-1443872"></a>

## FGizmoElementMeshRenderStateAttributes::GetVertexColor

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementRenderState.cpp, строка 118 · function

```
FLinearColor FGizmoElementMeshRenderStateAttributes::GetVertexColor(EGizmoElementInteractionState InteractionState) const
```

Возвращает результат GetVertexColorInternal с аргументами InteractionState. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–121

```
120 Возвращает GetVertexColorInternal(InteractionState)
```

<a id="sym-1443873"></a>

## FGizmoElementMeshRenderStateAttributes::GetVertexColorInternal

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementRenderState.cpp, строка 123 · function

```
FLinearColor FGizmoElementMeshRenderStateAttributes::GetVertexColorInternal(EGizmoElementInteractionState InteractionState) const
```

AST · строки 123–144

```
125 Выбор ветви — switch (InteractionState)
127   Ветка EGizmoElementInteractionState::Hovering
128     Возвращает HoverVertexColor.GetColor()
130   Ветка EGizmoElementInteractionState::Interacting
131     Возвращает InteractVertexColor.GetColor()
133   Ветка EGizmoElementInteractionState::Selected
134     Возвращает SelectVertexColor.bHasValue ? SelectVertexColor.GetColor() : InteractVertexColor.GetColor()
136   Ветка EGizmoElementInteractionState::Subdued
137     Возвращает SubdueVertexColor.bHasValue ? SubdueVertexColor.GetColor() : VertexColor.GetColor()
139   Ветка default
140     Выходит из ближайшего цикла или switch — break;
143 Возвращает VertexColor.GetColor()
```

<a id="sym-1443874"></a>

## FGizmoElementMeshRenderStateAttributes::Update

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementRenderState.cpp, строка 146 · function

```
void FGizmoElementMeshRenderStateAttributes::Update(FGizmoElementMeshRenderStateAttributes & InChildAttributes)
```

AST · строки 146–159

```
148 Вызывает Material.UpdateState(InChildAttributes.Material)
149 Вызывает HoverMaterial.UpdateState(InChildAttributes.HoverMaterial)
150 Вызывает InteractMaterial.UpdateState(InChildAttributes.InteractMaterial)
151 Вызывает SelectMaterial.UpdateState(InChildAttributes.SelectMaterial)
152 Вызывает SubdueMaterial.UpdateState(InChildAttributes.SubdueMaterial)
154 Вызывает VertexColor.UpdateState(InChildAttributes.VertexColor)
155 Вызывает HoverVertexColor.UpdateState(InChildAttributes.HoverVertexColor)
156 Вызывает InteractVertexColor.UpdateState(InChildAttributes.InteractVertexColor)
157 Вызывает SelectVertexColor.UpdateState(InChildAttributes.SelectVertexColor)
158 Вызывает SubdueVertexColor.UpdateState(InChildAttributes.SubdueVertexColor)
```

<a id="sym-1443875"></a>

## FGizmoElementLineRenderStateAttributes::GetLineColor

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementRenderState.cpp, строка 161 · function

```
FLinearColor FGizmoElementLineRenderStateAttributes::GetLineColor(EGizmoElementInteractionState InteractionState)
```

Возвращает результат GetLineColorInternal с аргументами InteractionState. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 161–164

```
163 Возвращает GetLineColorInternal(InteractionState)
```

<a id="sym-1443876"></a>

## FGizmoElementLineRenderStateAttributes::GetLineColor

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementRenderState.cpp, строка 166 · function

```
FLinearColor FGizmoElementLineRenderStateAttributes::GetLineColor(EGizmoElementInteractionState InteractionState) const
```

Возвращает результат GetLineColorInternal с аргументами InteractionState. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 166–169

```
168 Возвращает GetLineColorInternal(InteractionState)
```

<a id="sym-1443877"></a>

## FGizmoElementLineRenderStateAttributes::Update

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementRenderState.cpp, строка 171 · function

```
void FGizmoElementLineRenderStateAttributes::Update(FGizmoElementLineRenderStateAttributes & InChildAttributes)
```

AST · строки 171–178

```
173 Вызывает LineColor.UpdateState(InChildAttributes.LineColor)
174 Вызывает HoverLineColor.UpdateState(InChildAttributes.HoverLineColor)
175 Вызывает InteractLineColor.UpdateState(InChildAttributes.InteractLineColor)
176 Вызывает SelectLineColor.UpdateState(InChildAttributes.SelectLineColor)
177 Вызывает SubdueLineColor.UpdateState(InChildAttributes.SubdueLineColor)
```

<a id="sym-1443878"></a>

## FGizmoElementLineRenderStateAttributes::GetLineColorInternal

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementRenderState.cpp, строка 180 · function

```
FLinearColor FGizmoElementLineRenderStateAttributes::GetLineColorInternal(EGizmoElementInteractionState InteractionState) const
```

AST · строки 180–201

```
182 Выбор ветви — switch (InteractionState)
184   Ветка EGizmoElementInteractionState::Hovering
185     Возвращает HoverLineColor.GetColor()
187   Ветка EGizmoElementInteractionState::Interacting
188     Возвращает InteractLineColor.GetColor()
190   Ветка EGizmoElementInteractionState::Selected
191     Возвращает SelectLineColor.bHasValue ? SelectLineColor.GetColor() : InteractLineColor.GetColor()
193   Ветка EGizmoElementInteractionState::Subdued
194     Возвращает SubdueLineColor.bHasValue ? SubdueLineColor.GetColor() : LineColor.GetColor()
196   Ветка default
197     Выходит из ближайшего цикла или switch — break;
200 Возвращает LineColor.GetColor()
```

<a id="sym-1443879"></a>

## UE::InteractiveToolsFramework::Private::GizmoElementSharedLocals::GetValueForState

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementShared.cpp, строка 13 · function

```
ValueType UE::InteractiveToolsFramework::Private::GizmoElementSharedLocals::GetValueForState(const StructType & InPerStateValue,const EGizmoElementInteractionState InState)
```

AST · строки 13–33

```
15 Выбор ветви — switch (InState)
17   Ветка EGizmoElementInteractionState::Hovering
18     Возвращает InPerStateValue.GetHoverValue()
20   Ветка EGizmoElementInteractionState::Interacting
21     Возвращает InPerStateValue.GetInteractValue()
23   Ветка EGizmoElementInteractionState::Selected
24     Возвращает InPerStateValue.GetSelectValue()
26   Ветка EGizmoElementInteractionState::Subdued
27     Возвращает InPerStateValue.GetSubdueValue()
29   Ветка EGizmoElementInteractionState::None
30   Ветка default
31     Возвращает InPerStateValue.GetDefaultValue()
```

<a id="sym-1443880"></a>

## FGizmoPerStateValueDouble::GetValueForState

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementShared.cpp, строка 37 · function

```
double FGizmoPerStateValueDouble::GetValueForState(const EGizmoElementInteractionState InState) const
```

AST · строки 37–40

```
39 Возвращает UE::InteractiveToolsFramework::Private::GizmoElementSharedLocals::GetValueForState<FGizmoPerStateValueDouble, double>(*this, InState)
```

<a id="sym-1443881"></a>

## FGizmoPerStateValueLinearColor::GetValueForState

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementShared.cpp, строка 42 · function

```
const FLinearColor & FGizmoPerStateValueLinearColor::GetValueForState(const EGizmoElementInteractionState InState) const
```

Границы Ctags · строки 42–45

```
44 Возвращает UE::InteractiveToolsFramework::Private::GizmoElementSharedLocals::GetValueForState<FGizmoPerStateValueLinearColor, const FLinearColor&>(*this, InState)
```

<a id="sym-1443882"></a>

## UGizmoElementSphere::Render

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementSphere.cpp, строка 12 · function

```
void UGizmoElementSphere::Render(IToolsContextRenderAPI * RenderAPI,const FRenderTraversalState & RenderState)
```

AST · строки 12–32

```
14 Объявляет — FRenderTraversalState CurrentRenderState(RenderState);
15 Объявляет — bool bVisibleViewDependent = UpdateRenderState(RenderAPI, Center, CurrentRenderState);
17 Если (bVisibleViewDependent)
19   Если (const UMaterialInterface* UseMaterial = CurrentRenderState.GetCurrentMaterial())
21     Объявляет — FPrimitiveDrawInterface* PDI = RenderAPI->GetPrimitiveDrawInterface();
22     Вызывает DrawSphere( PDI, CurrentRenderState.LocalToWorldTransform.GetTranslation(), CurrentRenderState.LocalToWorldTransform.Rotator(), Radius * CurrentRenderState.LocalToWorldTransform.GetScale3D(), NumSides, NumSides, UseMaterial->GetRenderProxy(), SDPG_Foreground)
```

<a id="sym-1443883"></a>

## UGizmoElementSphere::LineTrace

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementSphere.cpp, строка 34 · function

```
FInputRayHit UGizmoElementSphere::LineTrace(const UGizmoViewContext * ViewContext,const FLineTraceTraversalState & LineTraceState,const FVector & RayOrigin,const FVector & RayDirection,FLineTraceOutput & OutLineTraceOutput)
```

AST · строки 34–56

```
36 Объявляет — FLineTraceTraversalState CurrentLineTraceState(LineTraceState);
37 Объявляет — bool bHittableViewDependent = UpdateLineTraceState(ViewContext, Center, CurrentLineTraceState);
39 Если (bHittableViewDependent)
41   Объявляет — const FVector WorldCenter = CurrentLineTraceState.LocalToWorldTransform.GetTranslation();
42   Объявляет — const double PixelHitThresholdAdjust = CurrentLineTraceState.PixelToWorldScale * PixelHitDistanceThreshold;
43   Объявляет — const double Scale = CurrentLineTraceState.LocalToWorldTransform.GetScale3D().X;
44   Объявляет — const double WorldExtent = Scale * Radius + PixelHitThresholdAdjust;
46   Объявляет — const FRay Ray(RayOrigin, RayDirection);
47   Объявляет — const double HitDepth = Ray.Dist(WorldCenter);
49   Если (HitDepth < WorldExtent)
51     Возвращает MakeRayHit(HitDepth, OutLineTraceOutput)
55 Возвращает FInputRayHit()
```

<a id="sym-1443884"></a>

## UGizmoElementSphere::SetCenter

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementSphere.cpp, строка 58 · function

```
void UGizmoElementSphere::SetCenter(const FVector & InCenter)
```

Выполняет присваивание Center из InCenter. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 58–61

```
60 Записывает в Center значение InCenter
```

<a id="sym-1443885"></a>

## UGizmoElementSphere::GetCenter

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementSphere.cpp, строка 63 · function

```
FVector UGizmoElementSphere::GetCenter() const
```

AST · строки 63–66

```
65 Возвращает Center
```

<a id="sym-1443886"></a>

## UGizmoElementSphere::SetRadius

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementSphere.cpp, строка 68 · function

```
void UGizmoElementSphere::SetRadius(float InRadius)
```

Выполняет присваивание Radius из InRadius. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 68–71

```
70 Записывает в Radius значение InRadius
```

<a id="sym-1443887"></a>

## UGizmoElementSphere::GetRadius

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementSphere.cpp, строка 73 · function

```
float UGizmoElementSphere::GetRadius() const
```

AST · строки 73–76

```
75 Возвращает Radius
```

<a id="sym-1443888"></a>

## UGizmoElementSphere::SetNumSides

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementSphere.cpp, строка 78 · function

```
void UGizmoElementSphere::SetNumSides(int32 InNumSides)
```

Выполняет присваивание NumSides из InNumSides. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 78–81

```
80 Записывает в NumSides значение InNumSides
```

<a id="sym-1443889"></a>

## UGizmoElementSphere::GetNumSides

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementSphere.cpp, строка 83 · function

```
int32 UGizmoElementSphere::GetNumSides() const
```

AST · строки 83–86

```
85 Возвращает NumSides
```

<a id="sym-1443890"></a>

## UGizmoElementTorus::Render

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementTorus.cpp, строка 14 · function

```
void UGizmoElementTorus::Render(IToolsContextRenderAPI * RenderAPI,const FRenderTraversalState & RenderState)
```

AST · строки 14–53

```
16 Объявляет — FRenderTraversalState CurrentRenderState(RenderState);
17 Объявляет — bool bVisibleViewDependent = UpdateRenderState(RenderAPI, Center, CurrentRenderState);
19 Если (bVisibleViewDependent)
21   Если (const UMaterialInterface* UseMaterial = CurrentRenderState.GetCurrentMaterial())
23     Объявляет — const FVector WorldCenter = CurrentRenderState.LocalToWorldTransform.GetLocation();
24     Объявляет — const FVector Normal = Axis0 ^ Axis1;
25     Объявляет — const FVector WorldNormal = CurrentRenderState.LocalToWorldTransform.TransformVectorNoScale(Normal);
27     Объявляет — const bool bPartial = IsPartial(RenderAPI->GetSceneView(), WorldCenter, WorldNormal);
28     Объявляет — FVector BeginAxis = bPartial ? Axis0.RotateAngleAxis(PartialStartAngle, Normal).GetSafeNormal() : Axis0;
30     Объявляет — const float PartialAngle = static_cast<float>(PartialEndAngle - PartialStartAngle);
31     Если (PartialAngle <= 0.0f)
33       Завершает вызов без значения
36     Объявляет — FPrimitiveDrawInterface* PDI = RenderAPI->GetPrimitiveDrawInterface();
38     Объявляет — FVector TorusSideAxis = Normal ^ BeginAxis;
39     Вызывает TorusSideAxis.Normalize()
41     Объявляет — const FColor Color = CurrentRenderState.GetCurrentVertexColor().ToFColor(true);
44     Объявляет — FMatrix RenderLocalToWorldMatrix = CurrentRenderState.LocalToWorldTransform.ToMatrixWithScale();
45     Записывает в RenderLocalToWorldMatrix значение RenderLocalToWorldMatrix * CurrentRenderState.SafeFlattenMatrix()
46     Вызывает RenderLocalToWorldMatrix.SetOrigin(CurrentRenderState.LocalToWorldTransform.GetTranslation())
48     Вызывает DrawTorus(PDI, RenderLocalToWorldMatrix, BeginAxis, TorusSideAxis, Color, GetCurrentRadius(), GetCurrentInnerRadius(), NumSegments, NumInnerSlices, UseMaterial->GetRenderProxy(), SDPG_Foreground, bPartial, PartialAngle, bEndCaps)
```

<a id="sym-1443891"></a>

## UGizmoElementTorus::LineTrace

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementTorus.cpp, строка 62 · function

```
FInputRayHit UGizmoElementTorus::LineTrace(const UGizmoViewContext * ViewContext,const FLineTraceTraversalState & LineTraceState,const FVector & RayOrigin,const FVector & RayDirection,FLineTraceOutput & OutLineTraceOutput)
```

AST · строки 62–242

```
64 Объявляет — FLineTraceTraversalState CurrentLineTraceState(LineTraceState);
65 Объявляет — bool bHittableViewDependent = UpdateLineTraceState(ViewContext, Center, CurrentLineTraceState);
67 Если (bHittableViewDependent)
69   Объявляет — const double PixelHitThresholdAdjust = CurrentLineTraceState.PixelToWorldScale * PixelHitDistanceThreshold;
70   Объявляет — const double WorldOuterRadius = GetCurrentRadius() * CurrentLineTraceState.LocalToWorldTransform.GetScale3D().X;
71   Объявляет — const double WorldInnerRadius = GetCurrentInnerRadius() * CurrentLineTraceState.LocalToWorldTransform.GetScale3D().X;
72   Объявляет — const FVector WorldCenter = CurrentLineTraceState.LocalToWorldTransform.GetLocation();
73   Объявляет — const FVector WorldAxis0 = CurrentLineTraceState.LocalToWorldTransform.TransformVectorNoScale(Axis0);
74   Объявляет — const FVector WorldAxis1 = CurrentLineTraceState.LocalToWorldTransform.TransformVectorNoScale(Axis1);
75   Объявляет — const FVector WorldNormal = WorldAxis0 ^ WorldAxis1;
76   Объявляет — double HitDepth = -1.0;
77   Объявляет — bool bIsExactHit = false;
79   Объявляет — bool bPartial = IsPartial(ViewContext, WorldCenter, WorldNormal);
81   Объявляет — FVector WorldBeginAxis;
82   Объявляет — const double PartialAngle = PartialEndAngle - PartialStartAngle;
83   Если (bPartial)
85     Если (PartialAngle <= 0)
87       Возвращает FInputRayHit()
90     Записывает в WorldBeginAxis значение WorldAxis0.RotateAngleAxis(PartialStartAngle, WorldNormal).GetSafeNormal()
92   Иначе
94     Записывает в WorldBeginAxis значение WorldAxis0
97   Если (IsGlancingAngle(ViewContext, WorldCenter, WorldNormal))
101     Объявляет — static constexpr int32 NumFullTorusCylinders = 16;
102     Объявляет — static constexpr double AngleDelta = UE_DOUBLE_TWO_PI / static_cast<double>(NumFullTorusCylinders);
103     Объявляет — const int32 NumCylinders = bPartial ? FMath::CeilToInt32(NumFullTorusCylinders * PartialAngle / UE_DOUBLE_TWO_PI) : NumFullTorusCylinders;
105     Объявляет — const FVector ViewDirection = ViewContext->GetViewDirection();
106     Объявляет — FVector VectorA = WorldBeginAxis;
107     Объявляет — FVector VectorB = VectorA.RotateAngleAxisRad(AngleDelta, WorldNormal);
109     Объявляет — const double CylinderRadius = WorldInnerRadius + PixelHitThresholdAdjust;
110     Объявляет — double CylinderHeight = (VectorB - VectorA).Length() * WorldOuterRadius;
112     Если (FMath::IsNearlyZero(CylinderHeight))
114       Возвращает FInputRayHit()
117     Объявляет — const double MinimumPixelHitThresholdAdjust = CurrentLineTraceState.PixelToWorldScale * MinimumPixelHitDistanceThreshold;
118     Объявляет — const double ExactCylinderRadius = FMath::Max(CurrentLineTraceState.PixelToWorldScale, WorldInnerRadius + MinimumPixelHitThresholdAdjust);
122     Объявляет — FVector ClampedRayOrigin(RayOrigin);
123     Объявляет — const double DepthBias = UE::GizmoUtil::ClampRayOrigin(ViewContext, ClampedRayOrigin, RayDirection);
125     Объявляет — bool bDidIntersect = false;
128     Цикл — for (int32 i = 0; i < NumCylinders; i++)
130       Если (i > 0)
132         Записывает в VectorA значение VectorB
133         Записывает в VectorB значение VectorA.RotateAngleAxisRad(AngleDelta, WorldNormal)
136       Если (i == NumCylinders - 1)
138         Записывает в CylinderHeight значение bPartial ? FMath::Fmod(PartialAngle, AngleDelta) * CylinderHeight : CylinderHeight
141       Объявляет — const FVector CylinderDirection = (VectorB - VectorA).GetSafeNormal();
142       Объявляет — const FVector CylinderCenter = WorldCenter + (VectorA * WorldOuterRadius) + CylinderDirection * CylinderHeight * 0.5;
143       Объявляет — bool bIntersects = false;
144       Объявляет — double RayParam = -1.0;
146       Вызывает GizmoMath::RayCylinderIntersection( CylinderCenter, CylinderDirection, CylinderRadius, CylinderHeight, ClampedRayOrigin, RayDirection, bIntersects, RayParam)
154       Обновляет bDidIntersect операцией |= с bIntersects
157       Если (bIntersects && (HitDepth < UE_DOUBLE_SMALL_NUMBER || HitDepth > RayParam))
159         Записывает в HitDepth значение RayParam
162         Вызывает GizmoMath::RayCylinderIntersection( CylinderCenter, CylinderDirection, ExactCylinderRadius, CylinderHeight, ClampedRayOrigin, RayDirection, bIntersects, RayParam)
170         Записывает в bIsExactHit значение bIntersects
174     Если (bDidIntersect)
177       Обновляет HitDepth операцией += с DepthBias
180   Иначе
183     Объявляет — FPlane Plane(WorldCenter, WorldNormal);
184     Записывает в HitDepth значение FMath::RayPlaneIntersectionParam(RayOrigin, RayDirection, Plane)
185     Если (HitDepth < UE_DOUBLE_SMALL_NUMBER)
187       Возвращает FInputRayHit()
190     Объявляет — FVector HitPoint = RayOrigin + RayDirection * HitDepth;
193     Объявляет — FVector NearestCirclePos;
194     Вызывает GizmoMath::ClosetPointOnCircle(HitPoint, WorldCenter, WorldNormal, static_cast<float>(WorldOuterRadius), NearestCirclePos)
197     Объявляет — FRay Ray(RayOrigin, RayDirection, true);
198     Объявляет — FVector NearestRayPos = Ray.ClosestPoint(NearestCirclePos);
200     Объявляет — const double HitBuffer = PixelHitThresholdAdjust + WorldInnerRadius;
201     Объявляет — double Distance = FVector::Distance(NearestCirclePos, NearestRayPos);
203     Если (Distance > HitBuffer)
205       Возвращает FInputRayHit()
208     Записывает в bIsExactHit значение (Distance <= FMath::Max(CurrentLineTraceState.PixelToWorldScale * 2.0f, WorldInnerRadius))
211     Если (bPartial)
214       Объявляет — FVector HitVec = (NearestCirclePos - WorldCenter).GetSafeNormal();
215       Объявляет — double HitAngle = UE::Geometry::VectorUtil::PlaneAngleSignedR(WorldBeginAxis, HitVec, WorldNormal);
217       Если (HitAngle < UE_DOUBLE_SMALL_NUMBER)
219         Записывает в HitAngle значение UE_DOUBLE_TWO_PI + HitAngle
222       Если (HitAngle > PartialAngle)
224         Возвращает FInputRayHit()
229     Записывает в HitDepth значение (NearestRayPos - RayOrigin).Length()
232   Если (HitDepth >= UE_DOUBLE_SMALL_NUMBER)
234     Объявляет — FInputRayHit RayHit = MakeRayHit(HitDepth, OutLineTraceOutput);
235     Записывает в OutLineTraceOutput.bIsSurfaceHit значение bIsExactHit
237     Возвращает RayHit
241 Возвращает FInputRayHit()
```

<a id="sym-1443892"></a>

## UGizmoElementTorus::GetCurrentInnerRadius

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementTorus.cpp, строка 244 · function

```
double UGizmoElementTorus::GetCurrentInnerRadius() const
```

AST · строки 244–252

```
246 Объявляет — auto GetMultipliedInnerRadius = [this](const float InMultiplier) -> float { return (InnerRadius > UE_SMALL_NUMBER ? InnerRadius * InMultiplier : InMultiplier); };
251 Возвращает GetMultipliedInnerRadius(InnerRadiusMultiplier.GetValueForState(ElementInteractionState))
```

<a id="sym-1443893"></a>

## UGizmoElementTorus::GetCurrentInnerRadius::__anon51f7dc2f0102

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementTorus.cpp, строка 247 · function

```
float UGizmoElementTorus::GetCurrentInnerRadius::__anon51f7dc2f0102(const float InMultiplier)
```

Лямбда AST · строки 247–249

```
246 Захват лямбды — [this]
248 Возвращает (InnerRadius > UE_SMALL_NUMBER ? InnerRadius * InMultiplier : InMultiplier)
```

<a id="sym-1443894"></a>

## UGizmoElementTorus::IsGlancingAngle

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementTorus.cpp, строка 254 · function

```
bool UGizmoElementTorus::IsGlancingAngle(const UGizmoViewContext * View,const FVector & InWorldCenter,const FVector & InWorldNormal)
```

AST · строки 254–275

```
256 Вызывает check(View)
257 Объявляет — FVector ViewToCircleBaseCenter;
258 Если (View->IsPerspectiveProjection())
260   Записывает в ViewToCircleBaseCenter значение (InWorldCenter - View->ViewLocation).GetSafeNormal()
262 Иначе
264   Записывает в ViewToCircleBaseCenter значение View->GetViewDirection()
269 Объявляет — double MinCosAngle = FMath::Max(InnerRadius * 1.5 / FMath::Sqrt(Radius * Radius + InnerRadius * InnerRadius), DefaultViewDependentPlanarMinCosAngleTol);
273 Объявляет — double DotP = FMath::Abs(FVector::DotProduct(InWorldNormal, ViewToCircleBaseCenter));
274 Возвращает (DotP <= MinCosAngle)
```

<a id="sym-1443895"></a>

## UGizmoElementTorus::SetInnerRadius

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementTorus.cpp, строка 277 · function

```
void UGizmoElementTorus::SetInnerRadius(double InInnerRadius)
```

Выполняет присваивание InnerRadius из InInnerRadius. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 277–280

```
279 Записывает в InnerRadius значение InInnerRadius
```

<a id="sym-1443896"></a>

## UGizmoElementTorus::GetInnerRadius

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementTorus.cpp, строка 282 · function

```
double UGizmoElementTorus::GetInnerRadius() const
```

AST · строки 282–285

```
284 Возвращает InnerRadius
```

<a id="sym-1443897"></a>

## UGizmoElementTorus::SetHoverInnerRadiusMultiplier

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementTorus.cpp, строка 287 · function

```
void UGizmoElementTorus::SetHoverInnerRadiusMultiplier(double InHoverInnerRadiusMultiplier)
```

Выполняет присваивание InnerRadiusMultiplier.Hover из InHoverInnerRadiusMultiplier. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 287–290

```
289 Записывает в InnerRadiusMultiplier.Hover значение InHoverInnerRadiusMultiplier
```

<a id="sym-1443898"></a>

## UGizmoElementTorus::GetHoverInnerRadiusMultiplier

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementTorus.cpp, строка 292 · function

```
double UGizmoElementTorus::GetHoverInnerRadiusMultiplier() const
```

Возвращает результат InnerRadiusMultiplier.GetHoverValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 292–295

```
294 Возвращает InnerRadiusMultiplier.GetHoverValue()
```

<a id="sym-1443899"></a>

## UGizmoElementTorus::SetInteractInnerRadiusMultiplier

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementTorus.cpp, строка 297 · function

```
void UGizmoElementTorus::SetInteractInnerRadiusMultiplier(double InInteractInnerRadiusMultiplier)
```

Выполняет присваивание InnerRadiusMultiplier.Interact из InInteractInnerRadiusMultiplier. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 297–300

```
299 Записывает в InnerRadiusMultiplier.Interact значение InInteractInnerRadiusMultiplier
```

<a id="sym-1443900"></a>

## UGizmoElementTorus::GetInteractInnerRadiusMultiplier

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementTorus.cpp, строка 302 · function

```
double UGizmoElementTorus::GetInteractInnerRadiusMultiplier() const
```

Возвращает результат InnerRadiusMultiplier.GetInteractValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 302–305

```
304 Возвращает InnerRadiusMultiplier.GetInteractValue()
```

<a id="sym-1443901"></a>

## UGizmoElementTorus::SetSelectInnerRadiusMultiplier

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementTorus.cpp, строка 307 · function

```
void UGizmoElementTorus::SetSelectInnerRadiusMultiplier(double InSelectInnerRadiusMultiplier)
```

Выполняет присваивание InnerRadiusMultiplier.Select из InSelectInnerRadiusMultiplier. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 307–310

```
309 Записывает в InnerRadiusMultiplier.Select значение InSelectInnerRadiusMultiplier
```

<a id="sym-1443902"></a>

## UGizmoElementTorus::GetSelectInnerRadiusMultiplier

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementTorus.cpp, строка 312 · function

```
double UGizmoElementTorus::GetSelectInnerRadiusMultiplier() const
```

Возвращает результат InnerRadiusMultiplier.GetSelectValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 312–315

```
314 Возвращает InnerRadiusMultiplier.GetSelectValue()
```

<a id="sym-1443903"></a>

## UGizmoElementTorus::SetSubdueInnerRadiusMultiplier

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementTorus.cpp, строка 317 · function

```
void UGizmoElementTorus::SetSubdueInnerRadiusMultiplier(double InSubdueInnerRadiusMultiplier)
```

Выполняет присваивание InnerRadiusMultiplier.Subdue из InSubdueInnerRadiusMultiplier. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 317–320

```
319 Записывает в InnerRadiusMultiplier.Subdue значение InSubdueInnerRadiusMultiplier
```

<a id="sym-1443904"></a>

## UGizmoElementTorus::GetSubdueInnerRadiusMultiplier

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementTorus.cpp, строка 322 · function

```
double UGizmoElementTorus::GetSubdueInnerRadiusMultiplier() const
```

Возвращает результат InnerRadiusMultiplier.GetSubdueValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 322–325

```
324 Возвращает InnerRadiusMultiplier.GetSubdueValue()
```

<a id="sym-1443905"></a>

## UGizmoElementTorus::SetNumInnerSlices

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementTorus.cpp, строка 327 · function

```
void UGizmoElementTorus::SetNumInnerSlices(int32 InNumInnerSlices)
```

Выполняет присваивание NumInnerSlices из InNumInnerSlices. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 327–330

```
329 Записывает в NumInnerSlices значение InNumInnerSlices
```

<a id="sym-1443906"></a>

## UGizmoElementTorus::GetNumInnerSlices

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementTorus.cpp, строка 332 · function

```
int32 UGizmoElementTorus::GetNumInnerSlices() const
```

AST · строки 332–335

```
334 Возвращает NumInnerSlices
```

<a id="sym-1443907"></a>

## UGizmoElementTorus::SetEndCaps

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementTorus.cpp, строка 337 · function

```
void UGizmoElementTorus::SetEndCaps(bool InEndCaps)
```

Выполняет присваивание bEndCaps из InEndCaps. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 337–340

```
339 Записывает в bEndCaps значение InEndCaps
```

<a id="sym-1443908"></a>

## UGizmoElementTorus::GetEndCaps

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementTorus.cpp, строка 342 · function

```
bool UGizmoElementTorus::GetEndCaps() const
```

AST · строки 342–345

```
344 Возвращает bEndCaps
```

<a id="sym-1443909"></a>

## UGizmoElementTriangleList::Render

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementTriangleList.cpp, строка 13 · function

```
void UGizmoElementTriangleList::Render(IToolsContextRenderAPI * RenderAPI,const FRenderTraversalState & RenderState)
```

AST · строки 13–36

```
15 Объявляет — FRenderTraversalState CurrentRenderState(RenderState);
16 Объявляет — const bool bVisibleViewDependent = UpdateRenderState(RenderAPI, Base, CurrentRenderState);
18 Если (bVisibleViewDependent && Vertices.Num() > 2)
20   Если (const UMaterialInterface* UseMaterial = CurrentRenderState.GetCurrentMaterial())
22     Объявляет — FPrimitiveDrawInterface* PDI = RenderAPI->GetPrimitiveDrawInterface();
23     Вызывает ComputeProjectedVertices(RenderState.LocalToWorldTransform, true)
25     Объявляет — FDynamicMeshBuilder MeshBuilder(PDI->View->GetFeatureLevel());
26     Цикл — for(int32 Index = 0; Index < ProjectedVertices.Num() - 2;)
28       Объявляет — const FDynamicMeshVertex A((FVector3f)ProjectedVertices[Index++]);
29       Объявляет — const FDynamicMeshVertex B((FVector3f)ProjectedVertices[Index++]);
30       Объявляет — const FDynamicMeshVertex C((FVector3f)ProjectedVertices[Index++]);
31       Вызывает MeshBuilder.AddTriangle(MeshBuilder.AddVertex(A), MeshBuilder.AddVertex(B), MeshBuilder.AddVertex(C))
33     Вызывает MeshBuilder.Draw(PDI,FMatrix::Identity,UseMaterial->GetRenderProxy(),SDPG_Foreground,0.f)
```

<a id="sym-1443910"></a>

## UGizmoElementTriangleList::LineTrace

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementTriangleList.cpp, строка 38 · function

```
FInputRayHit UGizmoElementTriangleList::LineTrace(const UGizmoViewContext * ViewContext,const FLineTraceTraversalState & LineTraceState,const FVector & RayOrigin,const FVector & RayDirection,FLineTraceOutput & OutLineTraceOutput)
```

AST · строки 38–64

```
40 Объявляет — FLineTraceTraversalState CurrentLineTraceState(LineTraceState);
41 Объявляет — const bool bHittableViewDependent = UpdateLineTraceState(ViewContext, Base, CurrentLineTraceState);
43 Если (bHittableViewDependent && Vertices.Num() > 2)
45   Вызывает ComputeProjectedVertices(LineTraceState.LocalToWorldTransform, false)
46   Объявляет — const double PixelHitThresholdAdjust = CurrentLineTraceState.PixelToWorldScale * PixelHitDistanceThreshold;
48   Объявляет — const FRay Ray(RayOrigin, RayDirection);
50   Объявляет — double HitDepth = 0.0;
51   Цикл — for(int32 Index = 0; Index < ProjectedVertices.Num() - 2;)
53     Объявляет — const FVector& A = ProjectedVertices[Index++];
54     Объявляет — const FVector& B = ProjectedVertices[Index++];
55     Объявляет — const FVector& C = ProjectedVertices[Index++];
56     Если (Intersect(Ray, A, B, C, PixelHitThresholdAdjust, HitDepth))
58       Возвращает MakeRayHit(HitDepth, OutLineTraceOutput)
63 Возвращает FInputRayHit()
```

<a id="sym-1443911"></a>

## UGizmoElementTriangleList::SetVertices

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementTriangleList.cpp, строка 66 · function

```
void UGizmoElementTriangleList::SetVertices(const TArrayView<const FVector> & InVertices)
```

Выполняет присваивание Vertices из InVertices. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 66–69

```
68 Записывает в Vertices значение InVertices
```

<a id="sym-1443912"></a>

## UGizmoElementTriangleList::GetVertices

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementTriangleList.cpp, строка 71 · function

```
const TArray<FVector> & UGizmoElementTriangleList::GetVertices() const
```

Границы Ctags · строки 71–74

```
73 Возвращает Vertices
```

<a id="sym-1443913"></a>

## UGizmoElementTriangleList::SetBase

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementTriangleList.cpp, строка 76 · function

```
void UGizmoElementTriangleList::SetBase(FVector InBase)
```

Выполняет присваивание Base из InBase. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 76–79

```
78 Записывает в Base значение InBase
```

<a id="sym-1443914"></a>

## UGizmoElementTriangleList::GetBase

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementTriangleList.cpp, строка 81 · function

```
FVector UGizmoElementTriangleList::GetBase() const
```

AST · строки 81–84

```
83 Возвращает Base
```

<a id="sym-1443915"></a>

## UGizmoElementTriangleList::SetUpDirection

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementTriangleList.cpp, строка 86 · function

```
void UGizmoElementTriangleList::SetUpDirection(const FVector & InUpDirection)
```

AST · строки 86–89

```
88 Записывает в UpDirection значение InUpDirection.GetSafeNormal()
```

<a id="sym-1443916"></a>

## UGizmoElementTriangleList::GetUpDirection

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementTriangleList.cpp, строка 91 · function

```
FVector UGizmoElementTriangleList::GetUpDirection() const
```

AST · строки 91–94

```
93 Возвращает UpDirection
```

<a id="sym-1443917"></a>

## UGizmoElementTriangleList::SetSideDirection

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementTriangleList.cpp, строка 96 · function

```
void UGizmoElementTriangleList::SetSideDirection(const FVector & InSideDirection)
```

AST · строки 96–99

```
98 Записывает в SideDirection значение InSideDirection.GetSafeNormal()
```

<a id="sym-1443918"></a>

## UGizmoElementTriangleList::GetSideDirection

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementTriangleList.cpp, строка 101 · function

```
FVector UGizmoElementTriangleList::GetSideDirection() const
```

AST · строки 101–104

```
103 Возвращает SideDirection
```

<a id="sym-1443919"></a>

## UGizmoElementTriangleList::ComputeProjectedVertices

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementTriangleList.cpp, строка 106 · function

```
void UGizmoElementTriangleList::ComputeProjectedVertices(const FTransform & InLocalToWorldTransform,bool bIncludeBase)
```

AST · строки 106–122

```
108 Объявляет — const FVector WorldUpAxis = InLocalToWorldTransform.TransformVectorNoScale(UpDirection);
109 Объявляет — const FVector WorldSideAxis = InLocalToWorldTransform.TransformVectorNoScale(SideDirection);
110 Объявляет — const FVector WorldNormal = FVector::CrossProduct(WorldSideAxis, WorldUpAxis);
111 Объявляет — const FVector WorldCenter = InLocalToWorldTransform.TransformPosition(Base);
112 Объявляет — const FVector WorldScale = InLocalToWorldTransform.GetScale3D();
114 Вызывает ProjectedVertices.Reset()
115 Вызывает ProjectedVertices.Reserve(Vertices.Num())
117 Цикл — for(int32 Index = 0; Index < Vertices.Num(); Index++)
119   Объявляет — FVector Vertex = Vertices[Index] * WorldScale;
120   Вызывает ProjectedVertices.Add(WorldCenter + WorldNormal * Vertex.X + WorldSideAxis * Vertex.Y + WorldUpAxis * Vertex.Z)
```

<a id="sym-1443920"></a>

## UGizmoElementTriangleList::Intersect

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoElementTriangleList.cpp, строка 124 · function

```
bool UGizmoElementTriangleList::Intersect(const FRay & Ray,const FVector & InA,const FVector & InB,const FVector & InC,double Tolerance,double & Distance)
```

AST · строки 124–151

```
126 Объявляет — const FVector Center = (InA + InB + InC) / 3.0;
127 Объявляет — const FVector A = InA + (InA - Center).GetSafeNormal() * Tolerance;
128 Объявляет — const FVector B = InB + (InB - Center).GetSafeNormal() * Tolerance;
129 Объявляет — const FVector C = InC + (InC - Center).GetSafeNormal() * Tolerance;
130 Объявляет — const FVector BA = A - B;
131 Объявляет — const FVector CB = B - C;
132 Объявляет — const FVector TriNormal = BA ^ CB;
134 Объявляет — FVector Intersection;
135 Объявляет — bool bCollide = FMath::SegmentPlaneIntersection( Ray.Origin, Ray.Origin + Ray.Direction * 10000.0, FPlane(A, TriNormal), Intersection);
139 Если (!bCollide)
141   Возвращает false
144 Объявляет — const FVector BaryCentric = FMath::ComputeBaryCentric2D(Intersection, A, B, C);
145 Если (BaryCentric.X > 0.0f && BaryCentric.Y > 0.0f && BaryCentric.Z > 0.0f)
147   Записывает в Distance значение 0.0
148   Возвращает true
150 Возвращает false
```

<a id="sym-1443921"></a>

## IGizmoAxisSource::GetAxisFrame

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoInterfaces.cpp, строка 10 · function

```
void IGizmoAxisSource::GetAxisFrame(FVector & PlaneNormalOut,FVector & PlaneAxis1Out,FVector & PlaneAxis2Out) const
```

AST · строки 10–22

```
13 Записывает в PlaneNormalOut значение GetDirection()
14 Если (HasTangentVectors())
16   Вызывает GetTangentVectors(PlaneAxis1Out, PlaneAxis2Out)
18 Иначе
20   Вызывает GizmoMath::MakeNormalPlaneBasis(PlaneNormalOut, PlaneAxis1Out, PlaneAxis2Out)
```

<a id="sym-1443922"></a>

## FGizmoLineHandleComponentSceneProxy::GetTypeHash

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoLineHandleComponent.cpp, строка 18 · function

```
SIZE_T FGizmoLineHandleComponentSceneProxy::GetTypeHash() const
```

AST · строки 18–22

```
20 Объявляет — static size_t UniquePointer;
21 Возвращает reinterpret_cast<size_t>(&UniquePointer)
```

<a id="sym-1443923"></a>

## FGizmoLineHandleComponentSceneProxy::FGizmoLineHandleComponentSceneProxy

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoLineHandleComponent.cpp, строка 24 · function

```
FGizmoLineHandleComponentSceneProxy::FGizmoLineHandleComponentSceneProxy(const UGizmoLineHandleComponent * InComponent)
```

AST · строки 24–35

```
25 Инициализирует — : FPrimitiveSceneProxy(InComponent), Color(InComponent->Color), Normal(InComponent->Normal), Direction(InComponent->Direction), HandleSize(InComponent->HandleSize), Thickness(InComponent->Thickness), bBoundaryOnly(false), bImageScale(InComponent->bImageScale), HoverThicknessMultiplier(InComponent->HoverSizeMultiplier)
34 Пустое тело функции.
```

<a id="sym-1443924"></a>

## FGizmoLineHandleComponentSceneProxy::GetDynamicMeshElements

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoLineHandleComponent.cpp, строка 37 · function

```
void FGizmoLineHandleComponentSceneProxy::GetDynamicMeshElements(const TArray<const FSceneView * > & Views,const FSceneViewFamily & ViewFamily,uint32 VisibilityMap,FMeshElementCollector & Collector) const
```

AST · строки 37–87

```
39 Объявляет — FVector LocalOffset = Direction;
40 Если (ExternalDistance != nullptr)
42   Обновляет LocalOffset операцией *= с (*ExternalDistance)
45 Объявляет — const FMatrix& LocalToWorldMatrix = GetLocalToWorld();
46 Объявляет — FVector WorldOrigin = LocalToWorldMatrix.TransformPosition(FVector::ZeroVector);
48 Объявляет — float IntervalMarkerSize = HandleSize;
49 Объявляет — FVector WorldIntervalEnd = LocalToWorldMatrix.TransformPosition(LocalOffset + IntervalMarkerSize * Normal);
50 Объявляет — FVector WorldDiskOrigin = LocalToWorldMatrix.TransformPosition(LocalOffset);
51 Объявляет — FVector WorldBaseOrigin = LocalToWorldMatrix.TransformPosition(FVector::ZeroVector);
53 Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
55   Если (VisibilityMap & (1 << ViewIndex))
57     Объявляет — const FSceneView* View = Views[ViewIndex];
58     Объявляет — FPrimitiveDrawInterface* PDI = Collector.GetPDI(ViewIndex);
59     Объявляет — bool bIsOrtho = !View->IsPerspectiveProjection();
60     Объявляет — FVector UpVector = View->GetViewUp();
61     Объявляет — FVector ViewVector = View->GetViewDirection();
63     Объявляет — float LengthScale = 1;
64     Объявляет — bool bIsViewDependent = (bExternalIsViewDependent) ? (*bExternalIsViewDependent) : false;
65     Если (bIsViewDependent)
67       Записывает в LengthScale значение UE::GizmoRenderingUtil::CalculateLocalPixelToWorldScale(View, WorldDiskOrigin)
70     Объявляет — FVector ScaledIntevalStart = -LengthScale * (WorldIntervalEnd - WorldDiskOrigin) + WorldDiskOrigin;
71     Объявляет — FVector ScaledIntevalEnd = LengthScale * (WorldIntervalEnd - WorldDiskOrigin) + WorldDiskOrigin;
72     Объявляет — FVector ScaledDiskOrigin = 0.5 * (ScaledIntevalStart + ScaledIntevalEnd);
74     Объявляет — float UseThickness = (bExternalHoverState != nullptr && *bExternalHoverState == true) ? (HoverThicknessMultiplier * Thickness) : (Thickness);
76     Если (!bIsOrtho)
78       Обновляет UseThickness операцией *= с (View->FOV / 90.0f)
82     Вызывает PDI->DrawLine(WorldBaseOrigin, ScaledDiskOrigin, Color, SDPG_Foreground, UseThickness, 0.0f, true)
84     Вызывает PDI->DrawLine(ScaledIntevalStart, ScaledIntevalEnd, Color, SDPG_Foreground, 2 * UseThickness, 0.0f, true)
```

<a id="sym-1443925"></a>

## FGizmoLineHandleComponentSceneProxy::GetViewRelevance

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoLineHandleComponent.cpp, строка 89 · function

```
FPrimitiveViewRelevance FGizmoLineHandleComponentSceneProxy::GetViewRelevance(const FSceneView * View) const
```

AST · строки 89–98

```
91 Объявляет — FPrimitiveViewRelevance Result;
92 Записывает в Result.bDrawRelevance значение IsShown(View)
93 Записывает в Result.bDynamicRelevance значение true
94 Записывает в Result.bShadowRelevance значение false
95 Записывает в Result.bEditorPrimitiveRelevance значение UseEditorCompositing(View)
96 Записывает в Result.bRenderCustomDepth значение ShouldRenderCustomDepth()
97 Возвращает Result
```

<a id="sym-1443926"></a>

## FGizmoLineHandleComponentSceneProxy::CanBeOccluded

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoLineHandleComponent.cpp, строка 100 · function

```
bool FGizmoLineHandleComponentSceneProxy::CanBeOccluded() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 100–103

```
102 Возвращает false
```

<a id="sym-1443927"></a>

## FGizmoLineHandleComponentSceneProxy::GetMemoryFootprint

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoLineHandleComponent.cpp, строка 105 · function

```
uint32 FGizmoLineHandleComponentSceneProxy::GetMemoryFootprint(void) const
```

AST · строки 105–105

```
105 Возвращает IntCastChecked<uint32>( sizeof *this + GetAllocatedSize() )
```

<a id="sym-1443928"></a>

## FGizmoLineHandleComponentSceneProxy::GetAllocatedSize

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoLineHandleComponent.cpp, строка 106 · function

```
SIZE_T FGizmoLineHandleComponentSceneProxy::GetAllocatedSize(void) const
```

Возвращает результат FPrimitiveSceneProxy::GetAllocatedSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–106

```
106 Возвращает FPrimitiveSceneProxy::GetAllocatedSize()
```

<a id="sym-1443929"></a>

## FGizmoLineHandleComponentSceneProxy::SetExternalHoverState

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoLineHandleComponent.cpp, строка 109 · function

```
void FGizmoLineHandleComponentSceneProxy::SetExternalHoverState(bool * HoverState)
```

Выполняет присваивание bExternalHoverState из HoverState. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 109–112

```
111 Записывает в bExternalHoverState значение HoverState
```

<a id="sym-1443930"></a>

## FGizmoLineHandleComponentSceneProxy::SetExternalWorldLocalState

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoLineHandleComponent.cpp, строка 114 · function

```
void FGizmoLineHandleComponentSceneProxy::SetExternalWorldLocalState(bool * bWorldLocalState)
```

Выполняет присваивание bExternalWorldLocalState из bWorldLocalState. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 114–117

```
116 Записывает в bExternalWorldLocalState значение bWorldLocalState
```

<a id="sym-1443931"></a>

## FGizmoLineHandleComponentSceneProxy::SetExternalIsViewDependent

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoLineHandleComponent.cpp, строка 119 · function

```
void FGizmoLineHandleComponentSceneProxy::SetExternalIsViewDependent(bool * bExternalIsViewDependentIn)
```

Выполняет присваивание bExternalIsViewDependent из bExternalIsViewDependentIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 119–122

```
121 Записывает в bExternalIsViewDependent значение bExternalIsViewDependentIn
```

<a id="sym-1443932"></a>

## FGizmoLineHandleComponentSceneProxy::SetLengthScale

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoLineHandleComponent.cpp, строка 124 · function

```
void FGizmoLineHandleComponentSceneProxy::SetLengthScale(float * Distance)
```

Выполняет присваивание ExternalDistance из Distance. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 124–127

```
126 Записывает в ExternalDistance значение Distance
```

<a id="sym-1443933"></a>

## UGizmoLineHandleComponent::CreateSceneProxy

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoLineHandleComponent.cpp, строка 147 · function

```
FPrimitiveSceneProxy * UGizmoLineHandleComponent::CreateSceneProxy()
```

AST · строки 147–155

```
149 Объявляет — FGizmoLineHandleComponentSceneProxy* NewProxy = new FGizmoLineHandleComponentSceneProxy(this);
150 Вызывает NewProxy->SetExternalHoverState(&bHovering)
151 Вызывает NewProxy->SetExternalWorldLocalState(&bWorld)
152 Вызывает NewProxy->SetLengthScale(&Length)
153 Вызывает NewProxy->SetExternalIsViewDependent(&bIsViewDependent)
154 Возвращает NewProxy
```

<a id="sym-1443934"></a>

## UGizmoLineHandleComponent::CalcBounds

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoLineHandleComponent.cpp, строка 157 · function

```
FBoxSphereBounds UGizmoLineHandleComponent::CalcBounds(const FTransform & LocalToWorld) const
```

AST · строки 157–165

```
163 Объявляет — float Radius = FMath::Sqrt(Length * Length + HandleSize * HandleSize);
164 Возвращает FBoxSphereBounds(FSphere(FVector::ZeroVector, Radius).TransformBy(LocalToWorld))
```

<a id="sym-1443935"></a>

## UGizmoLineHandleComponent::LineTraceComponent

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoLineHandleComponent.cpp, строка 167 · function

```
bool UGizmoLineHandleComponent::LineTraceComponent(FHitResult & OutHit,const FVector Start,const FVector End,const FCollisionQueryParams & Params)
```

AST · строки 167–206

```
169 Объявляет — const FTransform& Transform = this->GetComponentToWorld();
170 Объявляет — FVector WorldBaseOrigin = Transform.TransformPosition(FVector::ZeroVector);
171 Объявляет — float PixelToWorldScale = 1;
172 Если (bIsViewDependent)
174   Записывает в PixelToWorldScale значение UE::GizmoRenderingUtil::CalculateLocalPixelToWorldScale(GizmoViewContext, WorldBaseOrigin)
177 Объявляет — float LengthScale = (bImageScale) ? PixelToWorldScale : 1.f;
178 Объявляет — double UseHandleSize = LengthScale * HandleSize;
179 Объявляет — FVector LocalOffset = Length * Direction;
181 Объявляет — FVector HandleDir = (bWorld) ? Normal : Transform.TransformVector(Normal);
182 Объявляет — FVector WorldHandleOrigin = Transform.TransformPosition(LocalOffset);
184 Объявляет — FVector BaseToHandle = WorldHandleOrigin - WorldBaseOrigin;
187 Объявляет — FVector ScaledHandleOrigin = LengthScale * BaseToHandle + WorldBaseOrigin;
190 Объявляет — FVector HandleStart = ScaledHandleOrigin + LengthScale * HandleDir;
191 Объявляет — FVector HandleEnd = ScaledHandleOrigin - LengthScale * HandleDir;
193 Объявляет — FVector NearestOnHandle, NearestOnLine;
194 Вызывает FMath::SegmentDistToSegmentSafe(HandleStart, HandleEnd, Start, End, NearestOnHandle, NearestOnLine)
195 Объявляет — double Distance = FVector::Distance(NearestOnHandle, NearestOnLine);
196 Если (Distance > PixelHitDistanceThreshold * PixelToWorldScale)
198   Возвращает false
201 Записывает в OutHit.Component значение this
202 Записывает в OutHit.Distance значение static_cast<float>(FVector::Distance(Start, NearestOnLine))
203 Записывает в OutHit.ImpactPoint значение NearestOnLine
204 Возвращает true
```

<a id="sym-1443936"></a>

## GizmoMath::ProjectPointOntoLine

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoMath.cpp, строка 12 · function

```
FVector GizmoMath::ProjectPointOntoLine(const FVector & Point,const FVector & LineOrigin,const FVector & LineDirection)
```

AST · строки 12–18

```
16 Объявляет — double ProjectionParam = FVector::DotProduct((Point - LineOrigin), LineDirection);
17 Возвращает LineOrigin + ProjectionParam * LineDirection
```

<a id="sym-1443937"></a>

## GizmoMath::NearestPointOnLine

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoMath.cpp, строка 21 · function

```
void GizmoMath::NearestPointOnLine(const FVector & LineOrigin,const FVector & LineDirection,const FVector & QueryPoint,FVector & NearestPointOut,float & LineParameterOut)
```

AST · строки 21–30

```
26 Вызывает check(LineDirection.IsNormalized())
27 Объявляет — double LineParameter = FVector::DotProduct( (QueryPoint - LineOrigin), LineDirection);
28 Записывает в NearestPointOut значение LineOrigin + LineParameter * LineDirection
29 Записывает в LineParameterOut значение (float)LineParameter
```

<a id="sym-1443938"></a>

## GizmoMath::NearestPointOnLineToRay

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoMath.cpp, строка 33 · function

```
void GizmoMath::NearestPointOnLineToRay(const FVector & LineOrigin,const FVector & LineDirection,const FVector & RayOrigin,const FVector & RayDirection,FVector & NearestLinePointOut,float & LineParameterOut,FVector & NearestRayPointOut,float & RayParameterOut)
```

AST · строки 33–76

```
39 Объявляет — FVector kDiff = LineOrigin - RayOrigin;
40 Объявляет — double a01 = -FVector::DotProduct(LineDirection, RayDirection);
41 Объявляет — double b0 = FVector::DotProduct(kDiff, LineDirection);
42 Объявляет — double c = kDiff.SizeSquared();
43 Объявляет — double det = FMath::Abs((double)1 - a01 * a01);
44 Объявляет — double b1, s0, s1;
46 Если (det >= SMALL_NUMBER)
48   Записывает в b1 значение -FVector::DotProduct(kDiff, RayDirection)
49   Записывает в s1 значение a01 * b0 - b1
51   Если (s1 >= (double)0)
54     Объявляет — double invDet = ((double)1) / det;
55     Записывает в s0 значение (a01 * b1 - b0) * invDet
56     Обновляет s1 операцией *= с invDet
58   Иначе
61     Записывает в s0 значение -b0
62     Записывает в s1 значение (double)0
65 Иначе
68   Записывает в s0 значение -b0
69   Записывает в s1 значение (double)0
72 Записывает в NearestLinePointOut значение LineOrigin + s0 * LineDirection
73 Записывает в NearestRayPointOut значение RayOrigin + s1 * RayDirection
74 Записывает в LineParameterOut значение (float)s0
75 Записывает в RayParameterOut значение (float)s1
```

<a id="sym-1443939"></a>

## GizmoMath::RayPlaneIntersectionPoint

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoMath.cpp, строка 81 · function

```
void GizmoMath::RayPlaneIntersectionPoint(const FVector & PlaneOrigin,const FVector & PlaneNormal,const FVector & RayOrigin,const FVector & RayDirection,bool & bIntersectsOut,FVector & PlaneIntersectionPointOut)
```

AST · строки 81–105

```
86 Записывает в bIntersectsOut значение false
87 Записывает в PlaneIntersectionPointOut значение PlaneOrigin
89 Объявляет — double PlaneEquationD = -FVector::DotProduct(PlaneOrigin, PlaneNormal);
90 Объявляет — double NormalDot = FVector::DotProduct(RayDirection, PlaneNormal);
92 Если (FMath::Abs(NormalDot) < SMALL_NUMBER)
94   Завершает вызов без значения
97 Объявляет — double RayParam = -( FVector::DotProduct(RayOrigin, PlaneNormal) + PlaneEquationD) / NormalDot;
98 Если (RayParam < 0)
100   Завершает вызов без значения
103 Записывает в PlaneIntersectionPointOut значение RayOrigin + RayParam * RayDirection
104 Записывает в bIntersectsOut значение true
```

<a id="sym-1443940"></a>

## GizmoMath::RaySphereIntersection

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoMath.cpp, строка 108 · function

```
void GizmoMath::RaySphereIntersection(const FVector & SphereOrigin,const float SphereRadius,const FVector & RayOrigin,const FVector & RayDirection,bool & bIntersectsOut,FVector & SphereIntersectionPointOut)
```

AST · строки 108–129

```
113 Записывает в bIntersectsOut значение false
114 Записывает в SphereIntersectionPointOut значение RayOrigin
116 Объявляет — FVector DeltaPos = RayOrigin - SphereOrigin;
117 Объявляет — double a0 = DeltaPos.SizeSquared() - (double)SphereRadius*(double)SphereRadius;
118 Объявляет — double a1 = FVector::DotProduct(RayDirection, DeltaPos);
119 Объявляет — double discr = a1 * a1 - a0;
120 Если (discr > 0)
122   Записывает в bIntersectsOut значение true
123   Объявляет — double root = FMath::Sqrt(discr);
124   Объявляет — double NearRayParam = -a1 + root;
125   Объявляет — double NearRayParam2 = -a1 - root;
126   Объявляет — double UseRayParam = FMath::Min(NearRayParam, NearRayParam2);
127   Записывает в SphereIntersectionPointOut значение RayOrigin + UseRayParam * RayDirection
```

<a id="sym-1443941"></a>

## GizmoMath::RayCylinderIntersection

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoMath.cpp, строка 133 · function

```
void GizmoMath::RayCylinderIntersection(const FVector & CylinderCenter,const FVector & CylinderAxis,RealType CylinderRadius,RealType CylinderHeight,const FVector & RayOrigin,const FVector & RayDirection,bool & bIntersectsOut,RealType & OutRayParam)
```

AST · строки 133–366

```
153 Записывает в bIntersectsOut значение false
154 Объявляет — int NumIntersections = 0;
155 Объявляет — RealType RayParam[2];
163 Объявляет — FVector Basis[3];
164 Записывает в Basis[0] значение CylinderAxis.GetSafeNormal()
166 Записывает в Basis[1] значение GetOrthogonalVector(Basis[0]).GetSafeNormal()
167 Записывает в Basis[2] значение (Basis[0] ^ Basis[1]).GetSafeNormal()
169 Объявляет — RealType HalfHeight = RealType(0.5) * CylinderHeight;
170 Объявляет — RealType RadiusSquared = CylinderRadius * CylinderRadius;
173 Объявляет — FVector Diff = RayOrigin - CylinderCenter;
174 Объявляет — FVector P(Basis[1] | Diff, Basis[2] | Diff, Basis[0] | Diff);
178 Объявляет — RealType Dz = static_cast<RealType>( Basis[0] | RayDirection );
179 Если (FMath::IsNearlyEqual(Dz, 1.0, SMALL_NUMBER))
183   Объявляет — RealType RadialSquaredDist = static_cast<RealType>( RadiusSquared - P[0] * P[0] - P[1] * P[1]);
184   Если (RadialSquaredDist >= 0.0)
187     Записывает в NumIntersections значение 2
188     Если (Dz > 0.0)
190       Записывает в RayParam[0] значение static_cast<RealType>( -P[2] - HalfHeight )
191       Записывает в RayParam[1] значение static_cast<RealType>( -P[2] + HalfHeight )
193     Иначе
195       Записывает в RayParam[0] значение static_cast<RealType>( P[2] - HalfHeight )
196       Записывает в RayParam[1] значение static_cast<RealType>( P[2] + HalfHeight )
201 Иначе
205   Объявляет — FVector D((Basis[1] | RayDirection), (Basis[2] | RayDirection), Dz);
207   Объявляет — RealType A0, A1, A2, Discr, Root, Inv, TValue;
209   Если (FMath::IsNearlyZero(D[2]))
212     Если (FMath::Abs(P[2]) <= HalfHeight)
219       Записывает в A0 значение static_cast<RealType>( P[0] * P[0] + P[1] * P[1] - RadiusSquared )
220       Записывает в A1 значение static_cast<RealType>( P[0] * D[0] + P[1] * D[1] )
221       Записывает в A2 значение static_cast<RealType>( D[0] * D[0] + D[1] * D[1] )
222       Записывает в Discr значение A1 * A1 - A0 * A2
223       Если (FMath::IsNearlyZero(Discr))
226         Записывает в NumIntersections значение 1
227         Записывает в RayParam[0] значение -A1 / A2
228         Записывает в RayParam[1] значение RayParam[0]
230       Иначе
230         Если (Discr > 0.0)
233           Записывает в NumIntersections значение 2
234           Записывает в Root значение FMath::Sqrt(Discr)
235           Записывает в Inv значение 1.0f / A2
236           Записывает в RayParam[0] значение (-A1 - Root) * Inv
237           Записывает в RayParam[1] значение (-A1 + Root) * Inv
243   Иначе
246     Записывает в Inv значение static_cast<RealType>( 1.0 / D[2] )
248     Объявляет — RealType T0 = static_cast<RealType>( (-HalfHeight - P[2]) * Inv );
249     Объявляет — RealType TmpX = static_cast<RealType>( P[0] + T0 * D[0] );
250     Объявляет — RealType TmpY = static_cast<RealType>( P[1] + T0 * D[1] );
251     Если (TmpX * TmpX + TmpY * TmpY <= RadiusSquared)
254       Записывает в RayParam[NumIntersections++] значение T0
257     Объявляет — RealType T1 = static_cast<RealType>( (+HalfHeight - P[2]) * Inv );
258     Записывает в TmpX значение static_cast<RealType>( P[0] + T1 * D[0] )
259     Записывает в TmpY значение static_cast<RealType>( P[1] + T1 * D[1] )
260     Если (TmpX * TmpX + TmpY * TmpY <= RadiusSquared)
263       Записывает в RayParam[NumIntersections++] значение T1
266     Если (NumIntersections < 2)
269       Записывает в A0 значение static_cast<RealType>( P[0] * P[0] + P[1] * P[1] - RadiusSquared )
270       Записывает в A1 значение static_cast<RealType>( P[0] * D[0] + P[1] * D[1] )
271       Записывает в A2 значение static_cast<RealType>( D[0] * D[0] + D[1] * D[1] )
272       Записывает в Discr значение A1 * A1 - A0 * A2
273       Если (FMath::IsNearlyZero(Discr))
275         Записывает в TValue значение -A1 / A2
276         Если (T0 <= T1)
278           Если (T0 <= TValue && TValue <= T1)
280             Записывает в RayParam[NumIntersections++] значение TValue
283         Иначе
285           Если (T1 <= TValue && TValue <= T0)
287             Записывает в RayParam[NumIntersections++] значение TValue
291       Иначе
291         Если (Discr > 0.0)
293           Записывает в Root значение FMath::Sqrt(Discr)
294           Записывает в Inv значение (1.0f) / A2
295           Записывает в TValue значение (-A1 - Root) * Inv
296           Если (T0 <= T1)
298             Если (T0 <= TValue && TValue <= T1)
300               Записывает в RayParam[NumIntersections++] значение TValue
303           Иначе
305             Если (T1 <= TValue && TValue <= T0)
307               Записывает в RayParam[NumIntersections++] значение TValue
311           Если (NumIntersections < 2)
313             Записывает в TValue значение (-A1 + Root) * Inv
314             Если (T0 <= T1)
316               Если (T0 <= TValue && TValue <= T1)
318                 Записывает в RayParam[NumIntersections++] значение TValue
321             Иначе
323               Если (T1 <= TValue && TValue <= T0)
325                 Записывает в RayParam[NumIntersections++] значение TValue
335     Если (NumIntersections == 2)
337       Если (RayParam[0] > RayParam[1])
339         Объявляет — RealType TmpT = RayParam[0];
340         Записывает в RayParam[0] значение RayParam[1]
341         Записывает в RayParam[1] значение TmpT
344     Иначе
344       Если (NumIntersections == 1)
346         Записывает в RayParam[1] значение RayParam[0]
352 Если (NumIntersections > 0 && RayParam[0] >= RealType(0))
354   Записывает в bIntersectsOut значение true
355   Записывает в OutRayParam значение RayParam[0]
357 Иначе
357   Если (NumIntersections == 2 && RayParam[1] >= RealType(0))
359     Записывает в bIntersectsOut значение true
360     Записывает в OutRayParam значение RayParam[1]
362   Иначе
364     Записывает в bIntersectsOut значение false
```

<a id="sym-1443942"></a>

## GizmoMath::RayConeIntersection

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoMath.cpp, строка 369 · function

```
void GizmoMath::RayConeIntersection(const FVector & ConeCenter,const FVector & ConeDirection,RealType ConeCosAngle,RealType ConeHeight,const FVector & RayOrigin,const FVector & RayDirection,bool & bIntersectsOut,RealType & OutRayParam)
```

AST · строки 369–553

```
401 Объявляет — FVector PmV = RayOrigin - ConeCenter;
402 Объявляет — RealType DdU = static_cast<RealType>( FVector::DotProduct(ConeDirection, RayDirection) );
403 Объявляет — RealType DdPmV = static_cast<RealType>( FVector::DotProduct(ConeDirection, PmV) );
404 Объявляет — RealType UdPmV = static_cast<RealType>( FVector::DotProduct(RayDirection, PmV) );
405 Объявляет — RealType PmVdPmV = static_cast<RealType>( FVector::DotProduct(PmV, PmV) );
406 Объявляет — RealType CosAngleSqr = ConeCosAngle * ConeCosAngle;
407 Объявляет — RealType C2 = DdU * DdU - CosAngleSqr;
408 Объявляет — RealType C1 = DdU * DdPmV - CosAngleSqr * UdPmV;
409 Объявляет — RealType C0 = DdPmV * DdPmV - CosAngleSqr * PmVdPmV;
410 Объявляет — RealType T;
411 Объявляет — RealType RayParam[2];
413 Если (!FMath::IsNearlyZero(C2))
415   Объявляет — RealType Discr = C1 * C1 - C0 * C2;
416   Если (FMath::IsNearlyZero(Discr))
421     Записывает в T значение -C1 / C2
422     Если (DdU * T + DdPmV >= 0.0)
424       Записывает в RayParam[0] значение T
425       Записывает в RayParam[1] значение T
427     Иначе
429       Записывает в bIntersectsOut значение false
430       Завершает вызов без значения
433   Иначе
433     Если (Discr < 0.0)
437       Записывает в bIntersectsOut значение false
438       Завершает вызов без значения
440     Иначе
445       Объявляет — RealType Root = FMath::Sqrt(Discr);
446       Объявляет — RealType InvC2 = RealType(1) / C2;
447       Объявляет — int NumIntersections = 0;
449       Записывает в T значение (-C1 - Root) * InvC2
450       Если (DdU * T + DdPmV >= 0.0)
452         Записывает в RayParam[NumIntersections++] значение T
455       Записывает в T значение (-C1 + Root) * InvC2
456       Если (DdU * T + DdPmV >= 0.0)
458         Записывает в RayParam[NumIntersections++] значение T
461       Если (NumIntersections == 2)
465         Если (RayParam[0] > RayParam[1])
467           Объявляет — RealType TmpT = RayParam[0];
468           Записывает в RayParam[0] значение RayParam[1]
469           Записывает в RayParam[1] значение TmpT
472       Иначе
472         Если (NumIntersections == 1)
477           Если (DdU > 0.0)
479             Записывает в RayParam[1] значение TNumericLimits<RealType>::Max()
481           Иначе
483             Записывает в bIntersectsOut значение false
484             Завершает вызов без значения
487         Иначе
489           Записывает в bIntersectsOut значение false
490           Завершает вызов без значения
494 Иначе
496   Записывает в bIntersectsOut значение false
497   Завершает вызов без значения
500 Если (!FMath::IsNearlyZero(DdU))
503   Объявляет — RealType InvDdU = (1.0f) / DdU;
504   Объявляет — RealType hInterval[2];
505   Если (DdU > 0.0)
507     Записывает в hInterval[0] значение -DdPmV * InvDdU
508     Записывает в hInterval[1] значение (ConeHeight - DdPmV) * InvDdU
510   Иначе
512     Записывает в hInterval[0] значение (ConeHeight - DdPmV) * InvDdU
513     Записывает в hInterval[1] значение -DdPmV * InvDdU
516   Объявляет — RealType Result0, Result1;
517   Объявляет — int NumIntersections;
518   Вызывает GizmoMath::IntervalIntervalIntersection<RealType>(RayParam, hInterval, NumIntersections, Result0, Result1)
520   Если (NumIntersections > 0)
522     Записывает в RayParam[0] значение Result0
523     Записывает в RayParam[1] значение NumIntersections == 2 ? Result1 : Result0
525   Иначе
527     Записывает в bIntersectsOut значение false
528     Завершает вызов без значения
531 Иначе
531   Если (DdPmV > ConeHeight)
533     Записывает в bIntersectsOut значение false
534     Завершает вызов без значения
538 Если (RayParam[0] >= RealType(0))
540   Записывает в bIntersectsOut значение true
541   Записывает в OutRayParam значение RayParam[0]
543 Иначе
543   Если (RayParam[1] >= RealType(0))
545     Записывает в bIntersectsOut значение true
546     Записывает в OutRayParam значение RayParam[1]
548   Иначе
550     Записывает в bIntersectsOut значение false
```

<a id="sym-1443943"></a>

## GizmoMath::IntervalIntervalIntersection

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoMath.cpp, строка 556 · function

```
void GizmoMath::IntervalIntervalIntersection(const RealType Interval0[2],const RealType Interval1[2],int & OutNumIntersections,RealType & OutResult0,RealType & OutResult1)
```

AST · строки 556–600

```
567 Если (Interval0[1] < Interval1[0] || Interval0[0] > Interval1[1])
569   Записывает в OutNumIntersections значение 0
570   Записывает в OutResult0 значение TNumericLimits<RealType>::Max()
571   Записывает в OutResult1 значение -TNumericLimits<RealType>::Max()
573 Иначе
573   Если (Interval0[1] > Interval1[0])
575     Если (Interval0[0] < Interval1[1])
577       Записывает в OutNumIntersections значение 2
578       Записывает в OutResult0 значение (Interval0[0] < Interval1[0] ? Interval1[0] : Interval0[0])
580       Записывает в OutResult1 значение (Interval0[1] > Interval1[1] ? Interval1[1] : Interval0[1])
582       Если (OutResult0 == OutResult1)
584         Записывает в OutNumIntersections значение 1
587     Иначе
589       Записывает в OutNumIntersections значение 1
590       Записывает в OutResult0 значение Interval0[0]
591       Записывает в OutResult1 значение OutResult0
594   Иначе
596     Записывает в OutNumIntersections значение 1
597     Записывает в OutResult0 значение Interval0[1]
598     Записывает в OutResult1 значение OutResult0
```

<a id="sym-1443944"></a>

## GizmoMath::ClosetPointOnCircle

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoMath.cpp, строка 605 · function

```
void GizmoMath::ClosetPointOnCircle(const FVector & QueryPoint,const FVector & CircleOrigin,const FVector & CircleNormal,float CircleRadius,FVector & ClosestPointOut)
```

AST · строки 605–623

```
610 Объявляет — FVector PointDelta = QueryPoint - CircleOrigin;
611 Объявляет — FVector DeltaInPlane = PointDelta - FVector::DotProduct(CircleNormal,PointDelta)*CircleNormal;
612 Объявляет — double OriginDist = DeltaInPlane.Size();
613 Если (OriginDist > 0.0f)
615   Записывает в ClosestPointOut значение CircleOrigin + ((double)CircleRadius / OriginDist) * DeltaInPlane
617 Иначе
619   Объявляет — FVector PlaneX, PlaneY;
620   Вызывает MakeNormalPlaneBasis(CircleNormal, PlaneX, PlaneY)
621   Записывает в ClosestPointOut значение CircleOrigin + (double)CircleRadius * PlaneX
```

<a id="sym-1443945"></a>

## GizmoMath::MakeNormalPlaneBasis

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoMath.cpp, строка 627 · function

```
void GizmoMath::MakeNormalPlaneBasis(const FVector & PlaneNormal,FVector & BasisAxis1Out,FVector & BasisAxis2Out)
```

AST · строки 627–654

```
632 Если (PlaneNormal.Z < 0)
634   Объявляет — double A = 1.0f / (1.0f - PlaneNormal.Z);
635   Объявляет — double B = PlaneNormal.X * PlaneNormal.Y * A;
636   Записывает в BasisAxis1Out.X значение 1.0f - PlaneNormal.X * PlaneNormal.X * A
637   Записывает в BasisAxis1Out.Y значение -B
638   Записывает в BasisAxis1Out.Z значение PlaneNormal.X
639   Записывает в BasisAxis2Out.X значение B
640   Записывает в BasisAxis2Out.Y значение PlaneNormal.Y * PlaneNormal.Y * A - 1.0f
641   Записывает в BasisAxis2Out.Z значение -PlaneNormal.Y
643 Иначе
645   Объявляет — double A = 1.0f / (1.0f + PlaneNormal.Z);
646   Объявляет — double B = -PlaneNormal.X * PlaneNormal.Y * A;
647   Записывает в BasisAxis1Out.X значение 1.0f - PlaneNormal.X * PlaneNormal.X * A
648   Записывает в BasisAxis1Out.Y значение B
649   Записывает в BasisAxis1Out.Z значение -PlaneNormal.X
650   Записывает в BasisAxis2Out.X значение B
651   Записывает в BasisAxis2Out.Y значение 1.0f - PlaneNormal.Y * PlaneNormal.Y * A
652   Записывает в BasisAxis2Out.Z значение -PlaneNormal.Y
```

<a id="sym-1443946"></a>

## GizmoMath::ComputeAngleInPlane

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoMath.cpp, строка 658 · function

```
float GizmoMath::ComputeAngleInPlane(const FVector & Point,const FVector & PlaneOrigin,const FVector & PlaneNormal,const FVector & PlaneAxis1,const FVector & PlaneAxis2)
```

AST · строки 658–671

```
664 Объявляет — FVector LocalPoint = Point - PlaneOrigin;
666 Объявляет — double X = FVector::DotProduct(LocalPoint, PlaneAxis1);
667 Объявляет — double Y = FVector::DotProduct(LocalPoint, PlaneAxis2);
669 Объявляет — float SignedAngle = (float)atan2(Y, X);
670 Возвращает SignedAngle
```

<a id="sym-1443947"></a>

## GizmoMath::ComputeCoordinatesInPlane

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoMath.cpp, строка 676 · function

```
FVector2D GizmoMath::ComputeCoordinatesInPlane(const FVector & Point,const FVector & PlaneOrigin,const FVector & PlaneNormal,const FVector & PlaneAxis1,const FVector & PlaneAxis2)
```

AST · строки 676–685

```
681 Объявляет — FVector LocalPoint = Point - PlaneOrigin;
682 Объявляет — double X = FVector::DotProduct(LocalPoint, PlaneAxis1);
683 Объявляет — double Y = FVector::DotProduct(LocalPoint, PlaneAxis2);
684 Возвращает FVector2D(X, Y)
```

<a id="sym-1443948"></a>

## GizmoMath::ProjectPointOntoPlane

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoMath.cpp, строка 688 · function

```
FVector GizmoMath::ProjectPointOntoPlane(const FVector & Point,const FVector & PlaneOrigin,const FVector & PlaneNormal)
```

AST · строки 688–695

```
692 Объявляет — FVector LocalPoint = Point - PlaneOrigin;
693 Объявляет — double NormalDot = FVector::DotProduct(LocalPoint, PlaneNormal);
694 Возвращает Point - NormalDot * PlaneNormal
```

<a id="sym-1443949"></a>

## GizmoMath::SnapToIncrement

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoMath.cpp, строка 699 · function

```
RealType GizmoMath::SnapToIncrement(RealType Value,RealType Increment)
```

AST · строки 699–714

```
701 Если (!FMath::IsFinite(Value))
703   Возвращает 0
705 Объявляет — RealType Sign = FMath::Sign(Value);
706 Записывает в Value значение FMath::Abs(Value)
707 Объявляет — int IntIncrement = (int)(Value / Increment);
708 Объявляет — RealType Remainder = (RealType)fmod(Value, Increment);
709 Если (Remainder > Increment / 2)
711   Операция — ++IntIncrement
713 Возвращает Sign * (RealType)IntIncrement * Increment
```

<a id="sym-1443950"></a>

## GizmoMath::GetOrthogonalVector

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoMath.cpp, строка 718 · function

```
FVector GizmoMath::GetOrthogonalVector(const FVector & V)
```

AST · строки 718–733

```
720 Объявляет — FVector AbsVector(FMath::Abs(V.X), FMath::Abs(V.Y), FMath::Abs(V.Z));
721 Если ((AbsVector.X <= AbsVector.Y) && (AbsVector.X <= AbsVector.Z))
724   Возвращает FVector(0, V.Z, -V.Y)
726 Если ((AbsVector.Z <= AbsVector.X) && (AbsVector.Z <= AbsVector.Y))
729   Возвращает FVector(V.Y, -V.X, 0)
732 Возвращает FVector(-V.Z, 0, V.X)
```

<a id="sym-1443951"></a>

## GizmoMath::GizmoMath::RayCylinderIntersection

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoMath.cpp, строка 738 · prototype

```
void GizmoMath::GizmoMath::RayCylinderIntersection(const FVector & CylinderCenter,const FVector & CylinderAxis,float CylinderRadius,float CylinderHeight,const FVector & RayOrigin,const FVector & RayDirection,bool & bIntersectsOut,float & OutRayParam)
```

Реализация для этой записи пока не установлена.

<a id="sym-1443952"></a>

## GizmoMath::GizmoMath::RayCylinderIntersection

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoMath.cpp, строка 744 · prototype

```
void GizmoMath::GizmoMath::RayCylinderIntersection(const FVector & CylinderCenter,const FVector & CylinderAxis,double CylinderRadius,double CylinderHeight,const FVector & RayOrigin,const FVector & RayDirection,bool & bIntersectsOut,double & OutRayParam)
```

Реализация для этой записи пока не установлена.

<a id="sym-1443953"></a>

## GizmoMath::GizmoMath::RayConeIntersection

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoMath.cpp, строка 750 · prototype

```
void GizmoMath::GizmoMath::RayConeIntersection(const FVector & ConeCenter,const FVector & ConeDirection,float ConeAngle,float ConeHeight,const FVector & RayOrigin,const FVector & RayDirection,bool & bIntersectsOut,float & OutHitDepth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1443954"></a>

## GizmoMath::GizmoMath::RayConeIntersection

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoMath.cpp, строка 756 · prototype

```
void GizmoMath::GizmoMath::RayConeIntersection(const FVector & ConeCenter,const FVector & ConeDirection,double ConeAngle,double ConeHeight,const FVector & RayOrigin,const FVector & RayDirection,bool & bIntersectsOut,double & OutHitDepth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1443955"></a>

## GizmoMath::GetScreenSpaceLineStartEnd

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoMath.cpp, строка 767 · function

```
void GizmoMath::GetScreenSpaceLineStartEnd(const FSceneView * InSceneView,const FVector & InLineOrigin,const FVector & InLineDirection,const double & InLineLength,FVector & OutScreenStartPoint,FVector & OutScreenEndPoint,double & OutClampedWorldFraction,double & OutClampedWorldStartFraction)
```

AST · строки 767–854

```
779 Объявляет — auto ScreenToPixel = [&](const FVector4& InScreenPoint) { FVector2D OutPoint = FVector2D::ZeroVector; InSceneView->ScreenToPixel(InScreenPoint, OutPoint); return OutPoint; };
786 Объявляет — const FIntRect& ViewRect = InSceneView->UnscaledViewRect;
788 Объявляет — const FVector& LineStart = InLineOrigin;
789 Объявляет — const FVector LineEnd = InLineOrigin + InLineDirection * InLineLength;
791 Объявляет — const FVector4 ScreenStartPoint = InSceneView->WorldToScreen(LineStart);
792 Объявляет — const FVector4 ScreenEndPoint = InSceneView->WorldToScreen(LineEnd);
795 Объявляет — const FVector2D PixelStartPoint = ScreenToPixel(ScreenStartPoint);
796 Объявляет — const FVector2D PixelEndPoint = ScreenToPixel(ScreenEndPoint);
799 Объявляет — auto IsOutsideViewRect = [&](const FVector2D& InPoint) { return InPoint.X < ViewRect.Min.X || InPoint.X > ViewRect.Max.X || InPoint.Y < ViewRect.Min.Y || InPoint.Y > ViewRect.Max.Y; };
805 Объявляет — const bool bNeedsClamping = IsOutsideViewRect(PixelStartPoint) || IsOutsideViewRect(PixelEndPoint);
808 Если (bNeedsClamping)
810   Объявляет — FVector ClampedLineStart = LineStart;
811   Объявляет — FVector ClampedLineEnd = LineEnd;
815   Объявляет — FVector IntersectionPoint;
816   Перебор — for (const FPlane& FrustumPlane : InSceneView->ViewFrustum.Planes)
818     Если (FMath::SegmentPlaneIntersection(LineStart, LineEnd, FrustumPlane, IntersectionPoint))
820       Если ((FrustumPlane.Dot(IntersectionPoint - LineEnd) > UE_DOUBLE_SMALL_NUMBER))
822         Записывает в ClampedLineStart значение IntersectionPoint
824       Иначе
826         Записывает в ClampedLineEnd значение IntersectionPoint
831   Записывает в OutClampedWorldFraction значение FVector::Distance(ClampedLineStart, ClampedLineEnd) / InLineLength
832   Записывает в OutClampedWorldStartFraction значение FVector::Distance(LineStart, ClampedLineStart) / InLineLength
835   Объявляет — const FVector4 ClampedScreenStartPoint = InSceneView->WorldToScreen(ClampedLineStart);
836   Объявляет — const FVector4 ClampedScreenEndPoint = InSceneView->WorldToScreen(ClampedLineEnd);
838   Объявляет — const FVector2D ClampedPixelStartPoint = ScreenToPixel(ClampedScreenStartPoint);
839   Объявляет — const FVector2D ClampedPixelEndPoint = ScreenToPixel(ClampedScreenEndPoint);
841   Записывает в OutScreenStartPoint значение FVector(ClampedPixelStartPoint.X, ClampedPixelStartPoint.Y, ClampedScreenStartPoint.W)
842   Записывает в OutScreenEndPoint значение FVector(ClampedPixelEndPoint.X, ClampedPixelEndPoint.Y, ClampedScreenEndPoint.W)
844 Иначе
846   Записывает в OutScreenStartPoint значение FVector(PixelStartPoint.X, PixelStartPoint.Y, ScreenStartPoint.W)
847   Записывает в OutScreenEndPoint значение FVector(PixelEndPoint.X, PixelEndPoint.Y, ScreenEndPoint.W)
848   Записывает в OutClampedWorldStartFraction значение 0.0
852 Записывает в OutScreenStartPoint.Z значение FMath::Max(OutScreenStartPoint.Z, UE_DOUBLE_SMALL_NUMBER)
853 Записывает в OutScreenEndPoint.Z значение FMath::Max(OutScreenEndPoint.Z, UE_DOUBLE_SMALL_NUMBER)
```

<a id="sym-1443956"></a>

## GizmoMath::GetScreenSpaceLineStartEnd::__anon5732b4520102

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoMath.cpp, строка 780 · function

```
GizmoMath::GetScreenSpaceLineStartEnd::__anon5732b4520102(const FVector4& InScreenPoint)
```

Лямбда AST · строки 780–784

```
779 Захват лямбды — [&]
781 Объявляет — FVector2D OutPoint = FVector2D::ZeroVector;
782 Вызывает InSceneView->ScreenToPixel(InScreenPoint, OutPoint)
783 Возвращает OutPoint
```

<a id="sym-1443957"></a>

## GizmoMath::GetScreenSpaceLineStartEnd::__anon5732b4520202

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoMath.cpp, строка 800 · function

```
GizmoMath::GetScreenSpaceLineStartEnd::__anon5732b4520202(const FVector2D& InPoint)
```

Лямбда AST · строки 800–803

```
799 Захват лямбды — [&]
801 Возвращает InPoint.X < ViewRect.Min.X || InPoint.X > ViewRect.Max.X || InPoint.Y < ViewRect.Min.Y || InPoint.Y > ViewRect.Max.Y
```

<a id="sym-1443958"></a>

## GizmoMath::GetPixelToWorldScaleAtScreenFraction

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoMath.cpp, строка 856 · function

```
double GizmoMath::GetPixelToWorldScaleAtScreenFraction(const double & InStartDepthInView,const double & InEndDepthInView,double InScreenFraction)
```

AST · строки 856–868

```
859 Записывает в InScreenFraction значение FMath::Clamp(InScreenFraction, 0.0, 1.0)
862 Объявляет — const double ScreenFractionFromEnd = FMath::Max( (1.0 - InScreenFraction) * InEndDepthInView + (InScreenFraction * InStartDepthInView), UE_DOUBLE_SMALL_NUMBER );
867 Возвращает InEndDepthInView / ScreenFractionFromEnd
```

<a id="sym-1443959"></a>

## GizmoMath::BuildDashedLine

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoMath.cpp, строка 870 · function

```
void GizmoMath::BuildDashedLine(FPrimitiveDrawInterface * InPDI,const FDashLineSettings & InDashSettings)
```

AST · строки 870–1015

```
873 Объявляет — const int32 NumSides = FMath::Max(3, InDashSettings.NumSides);
876 Объявляет — const float DashAndGapLength = (InDashSettings.DashLength + InDashSettings.DashGapLength);
878 Если (DashAndGapLength == 0)
880   Завершает вызов без значения
883 Объявляет — const int32 NumDashes = FMath::Max(1, FMath::CeilToInt32(InDashSettings.TotalLength / DashAndGapLength));
884 Объявляет — const int32 AdjustedNumDashes = FMath::Min(InDashSettings.MaxNumDashes, NumDashes);
886 Объявляет — const bool bAddFillerDash = NumDashes - AdjustedNumDashes > 0;
889 Объявляет — const bool bAddFillerBeforeDashes = bAddFillerDash && InDashSettings.ScreenStartPoint.Z > InDashSettings.ScreenEndPoint.Z;
893 Объявляет — const int32 NumVerticesPerDash = NumSides * 2;
896 Объявляет — const int32 NumTrianglesPerDash = ((NumSides - 1) * 2) + (NumSides * 2);
898 Объявляет — const int32 NumCylinders = (AdjustedNumDashes + (bAddFillerDash ? 1 : 0));
900 Объявляет — FDynamicMeshBuilder MeshBuilder(InPDI->View->GetFeatureLevel());
901 Вызывает MeshBuilder.ReserveVertices(NumVerticesPerDash * NumCylinders)
902 Вызывает MeshBuilder.ReserveTriangles(NumTrianglesPerDash * NumCylinders)
904 Объявляет — TArray<FDynamicMeshVertex> Vertices;
905 Вызывает Vertices.Reserve(NumVerticesPerDash * NumCylinders)
907 Объявляет — TArray<uint32> TriangleIndices;
908 Вызывает TriangleIndices.Reserve(NumTrianglesPerDash * NumCylinders)
910 Объявляет — auto AppendCylinder = [&](const double& InWorldStart, const double& InWorldEnd, const double& InRadiusScaleStart, const double& InRadiusScaleEnd, TArray<FDynamicMeshVertex>& OutVertices, TArray<uint32>& OutTriangleIndices) { const float HalfLength = InDashSettings.ScaledLength * 0.5f; const float HeightInView = InDashSettings.ScaledLength * InDashSettings.LineFractionInView; const double WorldDashMid = 0.5 * (InWorldStart + InWorldEnd); const double HalfDashLength = 0.5 * (InWorldEnd - InWorldStart) * HeightInView; // WorldVisibleStart "offsets" the base location according to the cut portion of the dash // This happens when the line origin sits outside the viewport (e.g. Gizmo Shift + Drag translate which moves the camera during translation) const float WorldVisibleStart = InDashSettings.ScaledLength * InDashSettings.WorldStartFraction; const FVector Base = (HeightInView * WorldDashMid + WorldVisibleStart - HalfLength) * FVector::UpVector; BuildTaperedCylinderVerts( Base, FVector::XAxisVector, FVector::YAxisVector, FVector::ZAxisVector, InDashSettings.Radius * InRadiusScaleStart, InDashSettings.Radius * InRadiusScaleEnd, HalfDashLength, NumSides, OutVertices, OutTriangleIndices ); };
944 Объявляет — auto AppendDash = [&](const double& InStart, const double& InEnd) { const double WorldStart = InDashSettings.ParamToWorldFunction(InStart); const double WorldEnd = InDashSettings.ParamToWorldFunction(InEnd); const double RadiusScaleStart = InDashSettings.ParamToRadiusScaleFunction(InStart); const double RadiusScaleEnd = InDashSettings.ParamToRadiusScaleFunction(InEnd); AppendCylinder(WorldStart, WorldEnd, RadiusScaleStart, RadiusScaleEnd, Vertices, TriangleIndices); };
955 Объявляет — const int32 NumDashesForSpaceAllocation = FMath::Max(0, AdjustedNumDashes - 1 + (bAddFillerDash ? 1 : 0));
956 Объявляет — const double SpaceForDashes = DashAndGapLength * NumDashesForSpaceAllocation;
958 Объявляет — double UsedLength = 0.0;
961 Если (bAddFillerDash && bAddFillerBeforeDashes)
963   Объявляет — constexpr double FillerStart = 0.0;
964   Объявляет — const double FillerEnd = (InDashSettings.TotalLength - SpaceForDashes) / InDashSettings.TotalLength;
966   Вызывает AppendDash(FillerStart, FillerEnd)
968   Записывает в UsedLength значение InDashSettings.TotalLength - SpaceForDashes
971 Объявляет — int32 DashIndex = 0;
972 Цикл с условием — while (UsedLength < InDashSettings.TotalLength - 0.5 && DashIndex < AdjustedNumDashes)
975   Объявляет — const double AdjustedDashLength = FMath::Min(InDashSettings.DashLength, InDashSettings.TotalLength - UsedLength);
978   Объявляет — const double DashStart = UsedLength / InDashSettings.TotalLength;
979   Объявляет — const double DashEnd = (UsedLength + AdjustedDashLength) / InDashSettings.TotalLength;
981   Вызывает AppendDash(DashStart, DashEnd)
983   Обновляет UsedLength операцией += с AdjustedDashLength + InDashSettings.DashGapLength
984   Операция — ++DashIndex
988 Если (bAddFillerDash && !bAddFillerBeforeDashes)
990   Объявляет — const double RemainingLength = InDashSettings.TotalLength - UsedLength;
991   Если (RemainingLength > UE_DOUBLE_SMALL_NUMBER)
993     Объявляет — const double FillerStart = UsedLength / InDashSettings.TotalLength;
994     Объявляет — constexpr double FillerEnd = 1.0;
996     Вызывает AppendDash(FillerStart, FillerEnd)
1001 Вызывает Algo::ForEach( Vertices, [Color = InDashSettings.Color](FDynamicMeshVertex& InVertex) { InVertex.Color = Color; } )
1009 Вызывает MeshBuilder.AddVertices(Vertices)
1010 Вызывает MeshBuilder.AddTriangles(TriangleIndices)
1012 Вызывает MeshBuilder.Draw( InPDI, InDashSettings.RenderLocalToWorldMatrix, InDashSettings.MaterialInterface->GetRenderProxy(), SDPG_Foreground )
```

<a id="sym-1443960"></a>

## GizmoMath::BuildDashedLine::__anon5732b4520302

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoMath.cpp, строка 916 · function

```
GizmoMath::BuildDashedLine::__anon5732b4520302(const double& InWorldStart, const double& InWorldEnd, const double& InRadiusScaleStart, const double& InRadiusScaleEnd, TArray<FDynamicMeshVertex>& OutVertices, TArray<uint32>& OutTriangleIndices)
```

Лямбда AST · строки 916–942

```
910 Захват лямбды — [&]
917 Объявляет — const float HalfLength = InDashSettings.ScaledLength * 0.5f;
919 Объявляет — const float HeightInView = InDashSettings.ScaledLength * InDashSettings.LineFractionInView;
921 Объявляет — const double WorldDashMid = 0.5 * (InWorldStart + InWorldEnd);
922 Объявляет — const double HalfDashLength = 0.5 * (InWorldEnd - InWorldStart) * HeightInView;
926 Объявляет — const float WorldVisibleStart = InDashSettings.ScaledLength * InDashSettings.WorldStartFraction;
928 Объявляет — const FVector Base = (HeightInView * WorldDashMid + WorldVisibleStart - HalfLength) * FVector::UpVector;
930 Вызывает BuildTaperedCylinderVerts( Base, FVector::XAxisVector, FVector::YAxisVector, FVector::ZAxisVector, InDashSettings.Radius * InRadiusScaleStart, InDashSettings.Radius * InRadiusScaleEnd, HalfDashLength, NumSides, OutVertices, OutTriangleIndices )
```

<a id="sym-1443961"></a>

## GizmoMath::BuildDashedLine::__anon5732b4520402

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoMath.cpp, строка 945 · function

```
GizmoMath::BuildDashedLine::__anon5732b4520402(const double& InStart, const double& InEnd)
```

Лямбда AST · строки 945–953

```
944 Захват лямбды — [&]
946 Объявляет — const double WorldStart = InDashSettings.ParamToWorldFunction(InStart);
947 Объявляет — const double WorldEnd = InDashSettings.ParamToWorldFunction(InEnd);
949 Объявляет — const double RadiusScaleStart = InDashSettings.ParamToRadiusScaleFunction(InStart);
950 Объявляет — const double RadiusScaleEnd = InDashSettings.ParamToRadiusScaleFunction(InEnd);
952 Вызывает AppendCylinder(WorldStart, WorldEnd, RadiusScaleStart, RadiusScaleEnd, Vertices, TriangleIndices)
```

<a id="sym-1443962"></a>

## GizmoMath::BuildDashedLine::__anon5732b4520502

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoMath.cpp, строка 1004 · function

```
GizmoMath::BuildDashedLine::__anon5732b4520502(FDynamicMeshVertex& InVertex)
```

Лямбда AST · строки 1004–1006

```
1003 Захват лямбды — [Color = InDashSettings.Color]
1005 Записывает в InVertex.Color значение Color
```

<a id="sym-1443963"></a>

## UE::GizmoUtil::ToAxis

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoPrivateUtil.cpp, строка 24 · function

```
EAxis::Type UE::GizmoUtil::ToAxis(ETransformGizmoSubElements Element)
```

Границы Ctags · строки 24–51

```
26 Выбор ветви — switch (Element)
28   Ветка ETransformGizmoSubElements::TranslateAxisX
29   Ветка ETransformGizmoSubElements::RotateAxisX
30   Ветка ETransformGizmoSubElements::ScaleAxisX
31   Ветка ETransformGizmoSubElements::TranslatePlaneYZ
32   Ветка ETransformGizmoSubElements::ScalePlaneYZ
33     Возвращает EAxis::X
34   Ветка ETransformGizmoSubElements::TranslateAxisY
35   Ветка ETransformGizmoSubElements::RotateAxisY
36   Ветка ETransformGizmoSubElements::ScaleAxisY
37   Ветка ETransformGizmoSubElements::TranslatePlaneXZ
38   Ветка ETransformGizmoSubElements::ScalePlaneXZ
39     Возвращает EAxis::Y
40   Ветка ETransformGizmoSubElements::TranslateAxisZ
41   Ветка ETransformGizmoSubElements::RotateAxisZ
42   Ветка ETransformGizmoSubElements::ScaleAxisZ
43   Ветка ETransformGizmoSubElements::TranslatePlaneXY
44   Ветка ETransformGizmoSubElements::ScalePlaneXY
45     Возвращает EAxis::Z
46   Ветка default
49     Возвращает EAxis::None
```

<a id="sym-1443964"></a>

## UE::GizmoUtil::GetGizmoViewContext

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoPrivateUtil.cpp, строка 53 · function

```
UGizmoViewContext * UE::GizmoUtil::GetGizmoViewContext(UInteractiveGizmoManager * GizmoManager)
```

Границы Ctags · строки 53–70

```
55 Если (!ensure(GizmoManager))
57   Возвращает nullptr
60 Объявляет — UContextObjectStore* ContextObjectStore = GizmoManager->GetContextObjectStore();
61 Если (!ensure(ContextObjectStore))
63   Возвращает nullptr
66 Объявляет — UGizmoViewContext* GizmoViewContext = ContextObjectStore->FindContext<UGizmoViewContext>();
67 Вызывает ensure(GizmoViewContext)
69 Возвращает GizmoViewContext
```

<a id="sym-1443965"></a>

## UE::GizmoUtil::UpdateCameraAxisSource

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoPrivateUtil.cpp, строка 72 · function

```
bool UE::GizmoUtil::UpdateCameraAxisSource(UGizmoConstantFrameAxisSource & CameraAxisSource,UInteractiveGizmoManager * GizmoManager,const FVector3d & AxisOrigin)
```

Границы Ctags · строки 72–88

```
75 Если (!GizmoManager || !GizmoManager->GetContextQueriesAPI())
77   Возвращает false
80 Объявляет — FViewCameraState CameraState;
81 Вызывает GizmoManager->GetContextQueriesAPI()->GetCurrentViewState(CameraState)
83 Записывает в CameraAxisSource.Origin значение AxisOrigin
84 Записывает в CameraAxisSource.Direction значение -CameraState.Forward()
85 Записывает в CameraAxisSource.TangentX значение CameraState.Right()
86 Записывает в CameraAxisSource.TangentY значение CameraState.Up()
87 Возвращает true
```

<a id="sym-1443966"></a>

## UE::GizmoUtil::SetCommonSubGizmoProperties

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoPrivateUtil.cpp, строка 91 · function

```
bool UE::GizmoUtil::SetCommonSubGizmoProperties(SubGizmoType * Gizmo,const UE::GizmoUtil::FTransformSubGizmoCommonParams & Params,UE::GizmoUtil::FTransformSubGizmoSharedState * SharedState,UGizmoScaledAndUnscaledTransformSources * & TransformSourceOut)
```

Границы Ctags · строки 91–220

```
97 Если (!Gizmo || !Params.Component || !Params.TransformProxy)
101   Возвращает false
104 Объявляет — AActor* ComponentOwnerActor = Params.Component->GetOwner();
105 Объявляет — UObject* OuterForSubobjects = Params.OuterForSubobjects ? Params.OuterForSubobjects : GetTransientPackage();
108 Если (Params.Axis != EAxis::None)
110   Объявляет — int AxisIndex = Params.GetClampedAxisIndex();
111   Если (!Params.bAxisIsBasedOnRootComponent)
114     Записывает в Gizmo->AxisSource значение UGizmoComponentAxisSource::Construct(Params.Component, AxisIndex, // bUseLocalAxes, not important because we're going to be updating this value if needed true, OuterForSubobjects)
119   Иначе
119     Если (SharedState && SharedState->CardinalAxisSources[AxisIndex])
122       Записывает в Gizmo->AxisSource значение SharedState->CardinalAxisSources[AxisIndex]
124     Иначе
124       Если (ensure(ComponentOwnerActor && ComponentOwnerActor->GetRootComponent()))
127         Объявляет — UGizmoComponentAxisSource* CastAxisSource = UGizmoComponentAxisSource::Construct(ComponentOwnerActor->GetRootComponent(), AxisIndex, // bUseLocalAxes, not important because we're going to be updating this value if needed true, OuterForSubobjects);
131         Записывает в Gizmo->AxisSource значение CastAxisSource
132         Если (SharedState)
134           Записывает в SharedState->CardinalAxisSources[AxisIndex] значение CastAxisSource
139 Объявляет — USceneComponent* ComponentToMove = Params.Component;
140 Если (Params.bManipulatesRootComponent && ensure(ComponentOwnerActor && ComponentOwnerActor->GetRootComponent()))
142   Записывает в ComponentToMove значение ComponentOwnerActor->GetRootComponent()
147 Если (SharedState && SharedState->TransformSource && Params.bManipulatesRootComponent)
151   Записывает в TransformSourceOut значение SharedState->TransformSource
153 Иначе
156   Записывает в TransformSourceOut значение UGizmoScaledAndUnscaledTransformSources::Construct( UGizmoTransformProxyTransformSource::Construct(Params.TransformProxy, OuterForSubobjects), ComponentToMove, OuterForSubobjects)
159   Если (SharedState && Params.bManipulatesRootComponent)
161     Записывает в SharedState->TransformSource значение TransformSourceOut
167 Объявляет — UGizmoComponentHitTarget* CastHitTarget = UGizmoComponentHitTarget::Construct(Params.Component, OuterForSubobjects);
168 Записывает в Gizmo->HitTarget значение CastHitTarget
170 Обновляет CastHitTarget->UpdateHoverFunction операцией = // TODO: See comment in FTransformSubGizmoCommonParams- seems not worth giving the user the ability to // customize this function. //Params.CustomUpdateHoverFunction ? Params.CustomUpdateHoverFunction : с [CastHitTarget](bool bHovering) { if (!ensure(IsValid(CastHitTarget))) return; if (IGizmoBaseComponentInterface* Hoverable = Cast<IGizmoBaseComponentInterface>(CastHitTarget->Component)) { Hoverable->UpdateHoverState(bHovering); } }
182 Записывает в CastHitTarget->UpdateInteractingFunction значение [CastHitTarget](bool bInteracting) { if (!ensure(IsValid(CastHitTarget))) return; if (IGizmoBaseComponentInterface* Hoverable = Cast<IGizmoBaseComponentInterface>(CastHitTarget->Component)) { Hoverable->UpdateInteractingState(bInteracting); } }
194 Если (SharedState && SharedState->StateTarget && Params.bManipulatesRootComponent)
196   Записывает в Gizmo->StateTarget значение SharedState->StateTarget
198 Иначе
200   Объявляет — const FText DefaultTransactionName(NSLOCTEXT("UCombinedTransformGizmo", "UCombinedTransformGizmoTransaction", "Transform"));
202   Объявляет — FText TransactionName = Params.TransactionName.IsSet() ? Params.TransactionName.GetValue() : DefaultTransactionName;
205   Объявляет — IToolContextTransactionProvider* TransactionProvider = Params.TransactionProvider ? Params.TransactionProvider : Gizmo->GetGizmoManager();
208   Объявляет — UGizmoTransformChangeStateTarget* CastStateTarget = UGizmoTransformChangeStateTarget::Construct(ComponentToMove, TransactionName, TransactionProvider, OuterForSubobjects);
210   Вызывает CastStateTarget->DependentChangeSources.Add(MakeUnique<FTransformProxyChangeSource>(Params.TransformProxy))
211   Записывает в Gizmo->StateTarget значение CastStateTarget
213   Если (SharedState && Params.bManipulatesRootComponent)
215     Записывает в SharedState->StateTarget значение CastStateTarget
219 Возвращает true
```

<a id="sym-1443967"></a>

## UE::GizmoUtil::SetCommonSubGizmoProperties::__anone6fa19810102

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoPrivateUtil.cpp, строка 175 · function

```
UE::GizmoUtil::SetCommonSubGizmoProperties::__anone6fa19810102(bool bHovering)
```

Лямбда AST · строки 175–181

```
174 Захват лямбды — [CastHitTarget]
176 Если (!ensure(IsValid(CastHitTarget)))
176   Завершает вызов без значения
177 Если (IGizmoBaseComponentInterface* Hoverable = Cast<IGizmoBaseComponentInterface>(CastHitTarget->Component))
179   Вызывает Hoverable->UpdateHoverState(bHovering)
```

<a id="sym-1443968"></a>

## UE::GizmoUtil::SetCommonSubGizmoProperties::__anone6fa19810202

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoPrivateUtil.cpp, строка 183 · function

```
UE::GizmoUtil::SetCommonSubGizmoProperties::__anone6fa19810202(bool bInteracting)
```

Лямбда AST · строки 183–189

```
182 Захват лямбды — [CastHitTarget]
184 Если (!ensure(IsValid(CastHitTarget)))
184   Завершает вызов без значения
185 Если (IGizmoBaseComponentInterface* Hoverable = Cast<IGizmoBaseComponentInterface>(CastHitTarget->Component))
187   Вызывает Hoverable->UpdateInteractingState(bInteracting)
```

<a id="sym-1443969"></a>

## UE::GizmoUtil::ClampRayOrigin

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoPrivateUtil.cpp, строка 222 · function

```
double UE::GizmoUtil::ClampRayOrigin(const UGizmoViewContext * InViewContext,FVector & InOutRayOrigin,const FVector & InRayDirection,const double InMaxDepth)
```

Границы Ctags · строки 222–241

```
227 Если (!InViewContext->IsPerspectiveProjection())
229   Объявляет — const double dot = FVector::DotProduct(InOutRayOrigin, InRayDirection);
230   Если (FMath::Abs(dot) > InMaxDepth)
232     Обновляет InOutRayOrigin операцией += с -dot * InRayDirection
233     Обновляет InOutRayOrigin операцией -= с InMaxDepth * InRayDirection
235     Объявляет — const double DepthBias = (-dot) - InMaxDepth;
236     Возвращает DepthBias
240 Возвращает 0.0
```

<a id="sym-1443970"></a>

## UE::GizmoUtil::SetCommonSubGizmoProperties

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoPrivateUtil.cpp, строка 245 · prototype

```
bool UE::GizmoUtil::SetCommonSubGizmoProperties(UAxisPositionGizmo * Gizmo,const FTransformSubGizmoCommonParams & Params,FTransformSubGizmoSharedState * SharedState,UGizmoScaledAndUnscaledTransformSources * & TransformSourceOut)
```

Комментарий исходника

```
Explicit instantiations to avoid having the definition in the header
```

<a id="sym-1443971"></a>

## UE::GizmoUtil::SetCommonSubGizmoProperties

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoPrivateUtil.cpp, строка 250 · prototype

```
bool UE::GizmoUtil::SetCommonSubGizmoProperties(UAxisAngleGizmo * Gizmo,const FTransformSubGizmoCommonParams & Params,FTransformSubGizmoSharedState * SharedState,UGizmoScaledAndUnscaledTransformSources * & TransformSourceOut)
```

Реализация для этой записи пока не установлена.

<a id="sym-1443972"></a>

## UE::GizmoUtil::SetCommonSubGizmoProperties

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoPrivateUtil.cpp, строка 255 · prototype

```
bool UE::GizmoUtil::SetCommonSubGizmoProperties(UPlanePositionGizmo * Gizmo,const FTransformSubGizmoCommonParams & Params,FTransformSubGizmoSharedState * SharedState,UGizmoScaledAndUnscaledTransformSources * & TransformSourceOut)
```

Реализация для этой записи пока не установлена.

<a id="sym-1443973"></a>

## UE::GizmoUtil::SetCommonSubGizmoProperties

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoPrivateUtil.cpp, строка 260 · prototype

```
bool UE::GizmoUtil::SetCommonSubGizmoProperties(UFreePositionSubGizmo * Gizmo,const FTransformSubGizmoCommonParams & Params,FTransformSubGizmoSharedState * SharedState,UGizmoScaledAndUnscaledTransformSources * & TransformSourceOut)
```

Реализация для этой записи пока не установлена.

<a id="sym-1443974"></a>

## UE::GizmoUtil::SetCommonSubGizmoProperties

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoPrivateUtil.cpp, строка 265 · prototype

```
bool UE::GizmoUtil::SetCommonSubGizmoProperties(UFreeRotationSubGizmo * Gizmo,const FTransformSubGizmoCommonParams & Params,FTransformSubGizmoSharedState * SharedState,UGizmoScaledAndUnscaledTransformSources * & TransformSourceOut)
```

Реализация для этой записи пока не установлена.

<a id="sym-1443975"></a>

## UE::GizmoUtil::ToAxis

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoPrivateUtil.h, строка 30 · prototype

```
EAxis::Type UE::GizmoUtil::ToAxis(ETransformGizmoSubElements Element)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443963)

Комментарий исходника

```
Given a single element, gives the axis that defines that element (e.g., x for TranslateAxisX or TranslatePlaneYZ, etc).
 Gives EAxis::None if the element is not a single element.
```

<a id="sym-1443976"></a>

## UE::GizmoUtil::GetGizmoViewContext

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoPrivateUtil.h, строка 36 · prototype

```
UGizmoViewContext * UE::GizmoUtil::GetGizmoViewContext(UInteractiveGizmoManager * GizmoManager)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443964)

Комментарий исходника

```
Simple helper that gets the gizmo view context out of the context object store associated with a gizmo manager.
Fires ensures if it does not find the expected objects along the way.
```

<a id="sym-1443977"></a>

## UE::GizmoUtil::UpdateCameraAxisSource

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoPrivateUtil.h, строка 41 · prototype

```
bool UE::GizmoUtil::UpdateCameraAxisSource(UGizmoConstantFrameAxisSource & CameraAxisSource,UInteractiveGizmoManager * GizmoManager,const FVector3d & AxisOrigin)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443965)

Комментарий исходника

```
Helper to update an axis source that is based on the camera location, called from tick.
```

<a id="sym-1443978"></a>

## UE::GizmoUtil::SetCommonSubGizmoProperties

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoPrivateUtil.h, строка 53 · prototype

```
bool UE::GizmoUtil::SetCommonSubGizmoProperties(SubGizmoType * Gizmo,const UE::GizmoUtil::FTransformSubGizmoCommonParams & Params,UE::GizmoUtil::FTransformSubGizmoSharedState * SharedState,UGizmoScaledAndUnscaledTransformSources * & TransformSourceOut)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443966)

Комментарий исходника

```
Helper that sets some common properties on sub gizmos, namely AxisSource, HitTarget, 
 and StateTarget. Also returns a TransformSource, which typically gets wrapped up in
 a parameter source.

Template because the properties it manipulates aren't part of a base class. Perhaps they
 should be, but we have not needed that yet, other than this.
```

<a id="sym-1443979"></a>

## UE::GizmoUtil::ClampRayOrigin

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoPrivateUtil.h, строка 63 · prototype

```
double UE::GizmoUtil::ClampRayOrigin(const UGizmoViewContext * InViewContext,FVector & InOutRayOrigin,const FVector & InRayDirection,const double InMaxDepth=UE_LARGE_HALF_WORLD_MAX1)
```

[Разбор связанной реализации](symbols-1444.md#sym-1443969)

Комментарий исходника

```
Helper to ensure that the ray origin is not too far in orthographic views to avoid numerical imprecision later
@return the depth bias between the current ray origin and the updated one if the ray origin is greater than InMaxDepth
```

<a id="sym-1443980"></a>

## GizmoRectangleComponentLocals::GetWorldCorners

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoRectangleComponent.cpp, строка 17 · function

```
bool GizmoRectangleComponentLocals::GetWorldCorners(bool bIsViewDependent,const SceneViewOrGizmoViewContext * View,const FVector & WorldOrigin,const FVector & DirectionX,const FVector & DirectionY,float OffsetX,float OffsetY,float LengthX,float LengthY,bool bUseWorldAxes,bool bOrientYAccordingToCamera,TFunctionRef<FVector (const FVector &)> VectorTransform,TArray<FVector> & CornersOut,float & PixelToWorldScaleOut)
```

AST · строки 17–80

```
25 Объявляет — FVector UseDirectionX = (bUseWorldAxes) ? DirectionX : VectorTransform(DirectionX);
26 Объявляет — FVector UseDirectionY = (bUseWorldAxes) ? DirectionY : VectorTransform(DirectionY);
27 Объявляет — float LengthScale = 1;
29 Если (bIsViewDependent)
31   Объявляет — bool bIsOrtho = !View->IsPerspectiveProjection();
34   Объявляет — FVector ViewDirection = View->IsPerspectiveProjection() ? WorldOrigin - View->ViewLocation : View->GetViewDirection();
36   Вызывает ViewDirection.Normalize()
38   Объявляет — bool bFlippedX = (FVector::DotProduct(ViewDirection, UseDirectionX) > 0);
39   Записывает в UseDirectionX значение (bFlippedX) ? -UseDirectionX : UseDirectionX
41   Если (bOrientYAccordingToCamera)
45     Объявляет — FVector RotatedY = UseDirectionY.RotateAngleAxis(90, UseDirectionX);
46     Если (FMath::Abs(RotatedY.Dot(ViewDirection)) < FMath::Abs(UseDirectionY.Dot(ViewDirection)))
48       Записывает в UseDirectionY значение RotatedY
51   Объявляет — bool bFlippedY = (FVector::DotProduct(ViewDirection, UseDirectionY) > 0);
52   Записывает в UseDirectionY значение (bFlippedY) ? -UseDirectionY : UseDirectionY
54   Объявляет — FVector PlaneNormal = FVector::CrossProduct(UseDirectionX, UseDirectionY);
55   Объявляет — bool bRenderVisibility = FMath::Abs(FVector::DotProduct(PlaneNormal, ViewDirection)) > RECTANGLE_RENDERVISIBILITY_DOT_THRESHOLD;
58   Если (!bRenderVisibility)
60     Возвращает false
63   Записывает в LengthScale значение UE::GizmoRenderingUtil::CalculateLocalPixelToWorldScale(View, WorldOrigin)
66 Объявляет — double UseOffsetX = LengthScale * OffsetX;
67 Объявляет — double UseOffsetLengthX = LengthScale * (OffsetX + LengthX);
68 Объявляет — double UseOffsetY = LengthScale * OffsetY;
69 Объявляет — double UseOffsetLengthY = LengthScale * (OffsetY + LengthY);
71 Вызывает CornersOut.SetNum(4)
72 Записывает в CornersOut[0] значение WorldOrigin + UseOffsetX * UseDirectionX + UseOffsetY * UseDirectionY
73 Записывает в CornersOut[1] значение WorldOrigin + UseOffsetLengthX * UseDirectionX + UseOffsetY * UseDirectionY
74 Записывает в CornersOut[2] значение WorldOrigin + UseOffsetLengthX * UseDirectionX + UseOffsetLengthY * UseDirectionY
75 Записывает в CornersOut[3] значение WorldOrigin + UseOffsetX * UseDirectionX + UseOffsetLengthY * UseDirectionY
77 Записывает в PixelToWorldScaleOut значение LengthScale
79 Возвращает true
```

<a id="sym-1443981"></a>

## FGizmoRectangleComponentSceneProxy::GetTypeHash

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoRectangleComponent.cpp, строка 86 · function

```
SIZE_T FGizmoRectangleComponentSceneProxy::GetTypeHash() const
```

AST · строки 86–90

```
88 Объявляет — static size_t UniquePointer;
89 Возвращает reinterpret_cast<size_t>(&UniquePointer)
```

<a id="sym-1443982"></a>

## FGizmoRectangleComponentSceneProxy::FGizmoRectangleComponentSceneProxy

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoRectangleComponent.cpp, строка 92 · function

```
FGizmoRectangleComponentSceneProxy::FGizmoRectangleComponentSceneProxy(const UGizmoRectangleComponent * InComponent)
```

AST · строки 92–106

```
93 Инициализирует — : FPrimitiveSceneProxy(InComponent), Color(InComponent->Color), DirectionX(InComponent->DirectionX), DirectionY(InComponent->DirectionY), bOrientYAccordingToCamera(InComponent->bOrientYAccordingToCamera), OffsetX(InComponent->OffsetX), OffsetY(InComponent->OffsetY), LengthX(InComponent->LengthX), LengthY(InComponent->LengthY), Thickness(InComponent->Thickness), HoverThicknessMultiplier(InComponent->HoverSizeMultiplier), SegmentFlags(InComponent->SegmentFlags)
105 Пустое тело функции.
```

<a id="sym-1443983"></a>

## FGizmoRectangleComponentSceneProxy::GetDynamicMeshElements

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoRectangleComponent.cpp, строка 108 · function

```
void FGizmoRectangleComponentSceneProxy::GetDynamicMeshElements(const TArray<const FSceneView * > & Views,const FSceneViewFamily & ViewFamily,uint32 VisibilityMap,FMeshElementCollector & Collector) const
```

AST · строки 108–163

```
110 Объявляет — using namespace GizmoRectangleComponentLocals;
112 Объявляет — const FMatrix& LocalToWorldMatrix = GetLocalToWorld();
113 Объявляет — FVector Origin = LocalToWorldMatrix.TransformPosition(FVector::ZeroVector);
115 Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
117   Если (VisibilityMap & (1 << ViewIndex))
119     Объявляет — const FSceneView* View = Views[ViewIndex];
120     Объявляет — FPrimitiveDrawInterface* PDI = Collector.GetPDI(ViewIndex);
122     Объявляет — bool bWorldAxis = (bExternalWorldLocalState) ? (*bExternalWorldLocalState) : false;
124     Объявляет — TArray<FVector> Corners;
125     Объявляет — bool bIsViewDependent = (bExternalIsViewDependent) ? (*bExternalIsViewDependent) : false;
126     Объявляет — float PixelToWorldScale = 1.0;
127     Объявляет — bool bRenderVisibility = GetWorldCorners(bIsViewDependent, View, Origin, DirectionX, DirectionY, OffsetX, OffsetY, LengthX, LengthY, bWorldAxis, bOrientYAccordingToCamera, [&LocalToWorldMatrix](const FVector& VectorIn) { return FVector{ LocalToWorldMatrix.TransformVector(VectorIn) }; }, Corners, PixelToWorldScale);
132     Если (!bRenderVisibility)
134       Переходит к следующей итерации — continue;
137     Объявляет — float UseThickness = (bExternalHoverState != nullptr && *bExternalHoverState == true) ? (HoverThicknessMultiplier * Thickness) : (Thickness);
139     Если (View->IsPerspectiveProjection())
141       Обновляет UseThickness операцией *= с (View->FOV / 90.0f)
144     Если (SegmentFlags & 0x1)
146       Вызывает PDI->DrawLine(Corners[0], Corners[1], Color, SDPG_Foreground, UseThickness, 0.0f, true)
148     Если (SegmentFlags & 0x2)
150       Вызывает PDI->DrawLine(Corners[1], Corners[2], Color, SDPG_Foreground, UseThickness, 0.0f, true)
152     Если (SegmentFlags & 0x4)
154       Вызывает PDI->DrawLine(Corners[2], Corners[3], Color, SDPG_Foreground, UseThickness, 0.0f, true)
156     Если (SegmentFlags & 0x8)
158       Вызывает PDI->DrawLine(Corners[3], Corners[0], Color, SDPG_Foreground, UseThickness, 0.0f, true)
```

<a id="sym-1443984"></a>

## FGizmoRectangleComponentSceneProxy::GetDynamicMeshElements::__anone76eb7100102

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoRectangleComponent.cpp, строка 129 · function

```
FGizmoRectangleComponentSceneProxy::GetDynamicMeshElements::__anone76eb7100102(const FVector& VectorIn)
```

Лямбда AST · строки 129–129

```
129 Захват лямбды — [&LocalToWorldMatrix]
129 Возвращает FVector{ LocalToWorldMatrix.TransformVector(VectorIn) }
```

<a id="sym-1443985"></a>

## FGizmoRectangleComponentSceneProxy::GetViewRelevance

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoRectangleComponent.cpp, строка 165 · function

```
FPrimitiveViewRelevance FGizmoRectangleComponentSceneProxy::GetViewRelevance(const FSceneView * View) const
```

AST · строки 165–175

```
167 Объявляет — FPrimitiveViewRelevance Result;
168 Записывает в Result.bDrawRelevance значение IsShown(View)
169 Записывает в Result.bDynamicRelevance значение true
170 Записывает в Result.bShadowRelevance значение false
171 Записывает в Result.bEditorPrimitiveRelevance значение UseEditorCompositing(View)
172 Записывает в Result.bRenderCustomDepth значение ShouldRenderCustomDepth()
174 Возвращает Result
```

<a id="sym-1443986"></a>

## FGizmoRectangleComponentSceneProxy::CanBeOccluded

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoRectangleComponent.cpp, строка 177 · function

```
bool FGizmoRectangleComponentSceneProxy::CanBeOccluded() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 177–180

```
179 Возвращает false
```

<a id="sym-1443987"></a>

## FGizmoRectangleComponentSceneProxy::GetMemoryFootprint

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoRectangleComponent.cpp, строка 182 · function

```
uint32 FGizmoRectangleComponentSceneProxy::GetMemoryFootprint(void) const
```

AST · строки 182–182

```
182 Возвращает IntCastChecked<uint32>( sizeof *this + GetAllocatedSize() )
```

<a id="sym-1443988"></a>

## FGizmoRectangleComponentSceneProxy::GetAllocatedSize

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoRectangleComponent.cpp, строка 183 · function

```
SIZE_T FGizmoRectangleComponentSceneProxy::GetAllocatedSize(void) const
```

Возвращает результат FPrimitiveSceneProxy::GetAllocatedSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 183–183

```
183 Возвращает FPrimitiveSceneProxy::GetAllocatedSize()
```

<a id="sym-1443989"></a>

## FGizmoRectangleComponentSceneProxy::SetExternalHoverState

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoRectangleComponent.cpp, строка 185 · function

```
void FGizmoRectangleComponentSceneProxy::SetExternalHoverState(bool * HoverState)
```

Выполняет присваивание bExternalHoverState из HoverState. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 185–188

```
187 Записывает в bExternalHoverState значение HoverState
```

<a id="sym-1443990"></a>

## FGizmoRectangleComponentSceneProxy::SetExternalWorldLocalState

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoRectangleComponent.cpp, строка 190 · function

```
void FGizmoRectangleComponentSceneProxy::SetExternalWorldLocalState(bool * bWorldLocalState)
```

Выполняет присваивание bExternalWorldLocalState из bWorldLocalState. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 190–193

```
192 Записывает в bExternalWorldLocalState значение bWorldLocalState
```

<a id="sym-1443991"></a>

## FGizmoRectangleComponentSceneProxy::SetExternalIsViewDependent

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoRectangleComponent.cpp, строка 195 · function

```
void FGizmoRectangleComponentSceneProxy::SetExternalIsViewDependent(bool * bExternalIsViewDependentIn)
```

Выполняет присваивание bExternalIsViewDependent из bExternalIsViewDependentIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 195–198

```
197 Записывает в bExternalIsViewDependent значение bExternalIsViewDependentIn
```

<a id="sym-1443992"></a>

## UGizmoRectangleComponent::CreateSceneProxy

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoRectangleComponent.cpp, строка 218 · function

```
FPrimitiveSceneProxy * UGizmoRectangleComponent::CreateSceneProxy()
```

AST · строки 218–225

```
220 Объявляет — FGizmoRectangleComponentSceneProxy* NewProxy = new FGizmoRectangleComponentSceneProxy(this);
221 Вызывает NewProxy->SetExternalHoverState(&bHovering)
222 Вызывает NewProxy->SetExternalWorldLocalState(&bWorld)
223 Вызывает NewProxy->SetExternalIsViewDependent(&bIsViewDependent)
224 Возвращает NewProxy
```

<a id="sym-1443993"></a>

## UGizmoRectangleComponent::CalcBounds

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoRectangleComponent.cpp, строка 227 · function

```
FBoxSphereBounds UGizmoRectangleComponent::CalcBounds(const FTransform & LocalToWorld) const
```

AST · строки 227–232

```
229 Объявляет — float MaxOffset = FMath::Max(OffsetX, OffsetY);
230 Объявляет — float MaxLength = FMath::Max(LengthX, LengthY);
231 Возвращает FBoxSphereBounds(FSphere(FVector::ZeroVector, 100*MaxOffset+MaxLength).TransformBy(LocalToWorld))
```

<a id="sym-1443994"></a>

## UGizmoRectangleComponent::LineTraceComponent

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoRectangleComponent.cpp, строка 234 · function

```
bool UGizmoRectangleComponent::LineTraceComponent(FHitResult & OutHit,const FVector Start,const FVector End,const FCollisionQueryParams & Params)
```

AST · строки 234–305

```
236 Объявляет — using namespace GizmoRectangleComponentLocals;
238 Объявляет — const FTransform& Transform = GetComponentToWorld();
240 Объявляет — FVector UseOrigin = Transform.TransformPosition(FVector::ZeroVector);
242 Объявляет — TArray<FVector> Corners;
243 Объявляет — float PixelToWorldScale = 1.0;
244 Объявляет — bool bRenderVisibility = GetWorldCorners(bIsViewDependent, ToRawPtr(GizmoViewContext), UseOrigin, DirectionX, DirectionY, OffsetX, OffsetY, LengthX, LengthY, bWorld, bOrientYAccordingToCamera, [&Transform](const FVector& VectorIn) { return Transform.TransformVector(VectorIn); }, Corners, PixelToWorldScale);
249 Если (bRenderVisibility == false)
251   Возвращает false
254 Объявляет — static const int Triangles[2][3] = { {0,1,2}, {0,2,3} };
260 Объявляет — double MinHitDistance = PixelHitDistanceThreshold * PixelToWorldScale;
261 Объявляет — bool bFoundLineHit = false;
262 Цикл — for (int32 k = 0; k < 4; ++k)
264   Объявляет — FVector NearestArrow, NearestLine;
265   Вызывает FMath::SegmentDistToSegmentSafe(Corners[k], Corners[(k+1)%4], Start, End, NearestArrow, NearestLine)
266   Объявляет — double Distance = FVector::Distance(NearestArrow, NearestLine);
267   Если (Distance < MinHitDistance)
269     Записывает в bFoundLineHit значение true
270     Записывает в OutHit.Component значение this
271     Записывает в OutHit.Distance значение static_cast<float>(FVector::Distance(Start, NearestLine))
272     Записывает в OutHit.ImpactPoint значение NearestLine
273     Записывает в MinHitDistance значение Distance
276 Если (bFoundLineHit)
278   Объявляет — FVector Edge1(Corners[Triangles[0][1]] - Corners[Triangles[0][0]]);
279   Вызывает Edge1.Normalize()
280   Объявляет — FVector Edge2(Corners[Triangles[0][2]] - Corners[Triangles[0][0]]);
281   Вызывает Edge2.Normalize()
282   Записывает в OutHit.ImpactNormal значение Edge2.Cross(Edge1)
283   Вызывает OutHit.ImpactNormal.Normalize()
284   Возвращает true
288 Цикл — for (int j = 0; j < 2; ++j)
290   Объявляет — const int* Triangle = Triangles[j];
291   Объявляет — FVector HitPoint, HitNormal;
292   Если (FMath::SegmentTriangleIntersection(Start, End, Corners[Triangle[0]], Corners[Triangle[1]], Corners[Triangle[2]], HitPoint, HitNormal) )
296     Записывает в OutHit.Component значение this
297     Записывает в OutHit.Distance значение static_cast<float>( FVector::Distance(Start, HitPoint) )
298     Записывает в OutHit.ImpactPoint значение HitPoint
299     Записывает в OutHit.ImpactNormal значение HitNormal
300     Возвращает true
304 Возвращает false
```

<a id="sym-1443995"></a>

## UGizmoRectangleComponent::LineTraceComponent::__anone76eb7100202

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoRectangleComponent.cpp, строка 246 · function

```
UGizmoRectangleComponent::LineTraceComponent::__anone76eb7100202(const FVector& VectorIn)
```

Лямбда AST · строки 246–246

```
246 Захват лямбды — [&Transform]
246 Возвращает Transform.TransformVector(VectorIn)
```

<a id="sym-1443996"></a>

## UGizmoRectangleComponent::GetUsedMaterials

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoRectangleComponent.cpp, строка 307 · function

```
void UGizmoRectangleComponent::GetUsedMaterials(TArray<UMaterialInterface * > & OutMaterials,bool bGetDebugMaterials) const
```

AST · строки 307–310

```
308 Пустое тело функции.
```

<a id="sym-1443997"></a>

## GizmoRenderingUtilLocals::VectorDifferenceSqr

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoRenderingUtil.cpp, строка 28 · function

```
double GizmoRenderingUtilLocals::VectorDifferenceSqr(const FVector2D & A,const FVector2D & B)
```

AST · строки 28–35

```
30 Объявляет — double ax = A.X, ay = A.Y;
31 Объявляет — double bx = B.X, by = B.Y;
32 Обновляет ax операцией -= с bx
33 Обновляет ay операцией -= с by
34 Возвращает ax * ax + ay * ay
```

<a id="sym-1443998"></a>

## GizmoRenderingUtilLocals::VectorDifferenceSqr

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoRenderingUtil.cpp, строка 37 · function

```
double GizmoRenderingUtilLocals::VectorDifferenceSqr(const FVector & A,const FVector & B)
```

AST · строки 37–45

```
39 Объявляет — double ax = A.X, ay = A.Y, az = A.Z;
40 Объявляет — double bx = B.X, by = B.Y, bz = B.Z;
41 Обновляет ax операцией -= с bx
42 Обновляет ay операцией -= с by
43 Обновляет az операцией -= с bz
44 Возвращает ax * ax + ay * ay + az * az
```

<a id="sym-1443999"></a>

## GizmoRenderingUtilLocals::WorldToPixelDouble

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoRenderingUtil.cpp, строка 48 · function

```
FVector2D GizmoRenderingUtilLocals::WorldToPixelDouble(const UE::GizmoRenderingUtil::ISceneViewInterface * View,const FVector & Location)
```

AST · строки 48–60

```
50 Объявляет — FVector4 ScreenPoint = View->WorldToScreen(Location);
52 Объявляет — double InvW = (ScreenPoint.W > 0.0 ? 1.0 : -1.0) / (double)ScreenPoint.W;
53 Объявляет — double Y = (GProjectionSignY > 0.0) ? (double)ScreenPoint.Y : 1.0 - (double)ScreenPoint.Y;
55 Объявляет — const FIntRect& UnscaledViewRect = View->GetUnscaledViewRect();
56 Объявляет — double PosX = (double)UnscaledViewRect.Min.X + (0.5 + (double)ScreenPoint.X * 0.5 * InvW) * (double)UnscaledViewRect.Width();
57 Объявляет — double PosY = (double)UnscaledViewRect.Min.Y + (0.5 - Y * 0.5 * InvW) * (double)UnscaledViewRect.Height();
59 Возвращает FVector2D(PosX, PosY)
```

<a id="sym-1444000"></a>

## UE::GizmoRenderingUtil::CreateDefaultMaterialGizmoMeshComponent

Source/Runtime/InteractiveToolsFramework/Private/BaseGizmos/GizmoRenderingUtil.cpp, строка 66 · function

```
UViewAdjustedStaticMeshGizmoComponent * UE::GizmoRenderingUtil::CreateDefaultMaterialGizmoMeshComponent(UStaticMesh * Mesh,UGizmoViewContext * GizmoViewContext,UObject * OwnerComponentOrActor,const FLinearColor & Color,bool bAddHoverMaterial)
```

Границы Ctags · строки 66–102

```
70 Объявляет — using namespace GizmoRenderingUtilLocals;
72 Если (!ensureMsgf(OwnerComponentOrActor, TEXT("CreateDefaultMaterialGizmoMeshComponent: Need owner component or actor to create component.")))
74   Возвращает nullptr
76 Объявляет — UViewAdjustedStaticMeshGizmoComponent* Component = NewObject<UViewAdjustedStaticMeshGizmoComponent>(OwnerComponentOrActor);
77 Вызывает Component->SetStaticMesh(Mesh)
79 Вызывает Component->SetGizmoViewContext(GizmoViewContext)
80 Записывает в Component->TranslucencySortPriority значение UE::GizmoRenderingUtil::GIZMO_TRANSLUCENCY_SORT_PRIORITY
82 Записывает в Component->bRenderCustomDepth значение true
84 Записывает в Component->DepthPriorityGroup значение SDPG_Foreground
86 Вызывает Component->SetCollisionEnabled(ECollisionEnabled::QueryOnly)
88 Вызывает Component->SetCollisionResponseToAllChannels(ECR_Ignore)
92 Вызывает Component->SetCollisionResponseToChannel(COLLISION_GIZMO, ECollisionResponse::ECR_Block)
93 Вызывает Component->SetCollisionObjectType(COLLISION_GIZMO)
95 Вызывает Component->SetAllMaterials(UE::GizmoRenderingUtil::GetDefaultGizmoComponentMaterial(Color, Component))
96 Если (bAddHoverMaterial)
98   Вызывает Component->SetHoverOverrideMaterial(UE::GizmoRenderingUtil::GetDefaultGizmoComponentMaterial(HoverColor, Component))
101 Возвращает Component
```

