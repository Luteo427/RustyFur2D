# Записи 24001–25000

[По модулям](README.md) · [Предыдущий том](symbols-0024.md) · [Следующий том](symbols-0026.md)

<a id="sym-24001"></a>

## FOXRVisionOSActionSet::Create

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSActionSet.h, строка 16 · prototype

```
XrResult FOXRVisionOSActionSet::Create(TSharedPtr<FOXRVisionOSActionSet,ESPMode::ThreadSafe> & OutActionSet,const XrActionSetCreateInfo * createInfo,FOXRVisionOSInstance * Instance)
```

[Разбор связанной реализации](symbols-0024.md#sym-23990)

<a id="sym-24002"></a>

## FOXRVisionOSActionSet::FOXRVisionOSActionSet

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSActionSet.h, строка 17 · prototype

```
FOXRVisionOSActionSet::FOXRVisionOSActionSet(const XrActionSetCreateInfo * createInfo,FOXRVisionOSInstance * Instance)
```

[Разбор связанной реализации](symbols-0024.md#sym-23991)

<a id="sym-24003"></a>

## FOXRVisionOSActionSet::~FOXRVisionOSActionSet

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSActionSet.h, строка 18 · prototype

```
FOXRVisionOSActionSet::~FOXRVisionOSActionSet()
```

[Разбор связанной реализации](symbols-0024.md#sym-23992)

<a id="sym-24004"></a>

## FOXRVisionOSActionSet::XrDestroyActionSet

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSActionSet.h, строка 19 · prototype

```
XrResult FOXRVisionOSActionSet::XrDestroyActionSet()
```

[Разбор связанной реализации](symbols-0024.md#sym-23993)

<a id="sym-24005"></a>

## FOXRVisionOSActionSet::XrCreateAction

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSActionSet.h, строка 21 · prototype

```
XrResult FOXRVisionOSActionSet::XrCreateAction(const XrActionCreateInfo * createInfo,XrAction * action)
```

[Разбор связанной реализации](symbols-0024.md#sym-23994)

<a id="sym-24006"></a>

## FOXRVisionOSActionSet::DestroyAction

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSActionSet.h, строка 24 · prototype

```
XrResult FOXRVisionOSActionSet::DestroyAction(FOXRVisionOSAction * Action)
```

[Разбор связанной реализации](symbols-0024.md#sym-23995)

<a id="sym-24007"></a>

## FOXRVisionOSActionSet::Attach

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSActionSet.h, строка 26 · prototype

```
XrResult FOXRVisionOSActionSet::Attach(FOXRVisionOSSession * Session)
```

[Разбор связанной реализации](symbols-0024.md#sym-23997)

<a id="sym-24008"></a>

## FOXRVisionOSActionSet::IsAttached

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSActionSet.h, строка 27 · function

```
bool FOXRVisionOSActionSet::IsAttached() const
```

Результат определяет оператор != для левого операнда Session и правого операнда nullptr.

AST · строки 27–27

```
27 Возвращает Session != nullptr
```

<a id="sym-24009"></a>

## FOXRVisionOSActionSet::GetActions

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSActionSet.h, строка 29 · function

```
const TArray<TSharedPtr<FOXRVisionOSAction,ESPMode::ThreadSafe>> & FOXRVisionOSActionSet::GetActions() const
```

Границы Ctags · строки 29–29

```
29 Возвращает Actions
```

<a id="sym-24010"></a>

## FOXRVisionOSActionSet::ClearActive

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSActionSet.h, строка 30 · prototype

```
void FOXRVisionOSActionSet::ClearActive()
```

[Разбор связанной реализации](symbols-0024.md#sym-23998)

<a id="sym-24011"></a>

## FOXRVisionOSActionSet::SetActive

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSActionSet.h, строка 31 · prototype

```
void FOXRVisionOSActionSet::SetActive(XrPath SubActionPath)
```

[Разбор связанной реализации](symbols-0024.md#sym-23999)

<a id="sym-24012"></a>

## FOXRVisionOSActionSet::SyncActions

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSActionSet.h, строка 33 · prototype

```
void FOXRVisionOSActionSet::SyncActions(TSharedPtr<FOXRVisionOSController,ESPMode::ThreadSafe> & Controllers,TSharedPtr<FOXRVisionOSTracker,ESPMode::ThreadSafe> & Tracker)
```

[Разбор связанной реализации](symbols-0024.md#sym-24000)

Комментарий исходника

```
uint32 GetPriority() const { return CreateInfo.priority; } //Note: action set priority currently unsupported
```

<a id="sym-24013"></a>

## FOXRVisionOSActionSet::GetInstance

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSActionSet.h, строка 35 · function

```
const FOXRVisionOSInstance * FOXRVisionOSActionSet::GetInstance() const
```

AST · строки 35–35

```
35 Возвращает Instance
```

<a id="sym-24014"></a>

## OXRVisionOS::GetSwiftLayerRenderer

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSAppDelegate.cpp, строка 6 · function

```
CP_OBJECT_cp_layer_renderer * OXRVisionOS::GetSwiftLayerRenderer()
```

AST с фрагментами · строки 6–9

```
8 Возвращает [IOSAppDelegate GetDelegate].SwiftLayer
```

<a id="sym-24015"></a>

## OXRVisionOS::GetSwiftNumViewports

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSAppDelegate.cpp, строка 11 · function

```
int OXRVisionOS::GetSwiftNumViewports()
```

AST с фрагментами · строки 11–14

```
13 Возвращает [IOSAppDelegate GetDelegate].SwiftLayerViewports.count
```

<a id="sym-24016"></a>

## OXRVisionOS::GetSwiftViewportRect

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSAppDelegate.cpp, строка 15 · function

```
CGRect OXRVisionOS::GetSwiftViewportRect(int Index)
```

AST с фрагментами · строки 15–18

```
17 Возвращает [[[IOSAppDelegate GetDelegate].SwiftLayerViewports objectAtIndex:Index] CGRectValue]
```

<a id="sym-24017"></a>

## OXRVisionOS::GetSwiftLayerRenderer

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSAppDelegate.h, строка 9 · prototype

```
CP_OBJECT_cp_layer_renderer * OXRVisionOS::GetSwiftLayerRenderer()
```

[Разбор связанной реализации](symbols-0025.md#sym-24014)

<a id="sym-24018"></a>

## OXRVisionOS::GetSwiftNumViewports

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSAppDelegate.h, строка 11 · prototype

```
int OXRVisionOS::GetSwiftNumViewports()
```

[Разбор связанной реализации](symbols-0025.md#sym-24015)

<a id="sym-24019"></a>

## OXRVisionOS::GetSwiftViewportRect

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSAppDelegate.h, строка 13 · prototype

```
CGRect OXRVisionOS::GetSwiftViewportRect(int Index)
```

[Разбор связанной реализации](symbols-0025.md#sym-24016)

<a id="sym-24020"></a>

## OXRVisionOS::OXRVisionOSControllerButtonToTCHAR

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSController.cpp, строка 34 · function

```
const TCHAR * OXRVisionOS::OXRVisionOSControllerButtonToTCHAR(EOXRVisionOSControllerButton Button)
```

AST · строки 34–39

```
36 Вызывает check((int32)Button >= 0)
37 Вызывает check((int32)Button <= (int32)EOXRVisionOSControllerButton::NullInput)
38 Возвращает OXRVisionOSControllerButtonEnumNames[(int32)Button]
```

<a id="sym-24021"></a>

## VrControllerAPI::Init

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSController.cpp, строка 43 · function

```
bool VrControllerAPI::Init()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 43–46

```
45 Возвращает true
```

<a id="sym-24022"></a>

## VrControllerAPI::Term

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSController.cpp, строка 49 · function

```
void VrControllerAPI::Term()
```

AST · строки 49–51

```
50 Пустое тело функции.
```

<a id="sym-24023"></a>

## VrControllerAPI::ControllerOpen

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSController.cpp, строка 54 · function

```
int32 VrControllerAPI::ControllerOpen(EControllerHand ControllerHand)
```

AST · строки 54–59

```
56 Вызывает UE_LOGF(LogOXRVisionOS, Warning, "VrControllerAPI::ControllerOpen() : %d", static_cast<int32>(ControllerHand))
58 Возвращает static_cast<int32>(ControllerHand)
```

<a id="sym-24024"></a>

## VrControllerAPI::ControllerClose

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSController.cpp, строка 62 · function

```
void VrControllerAPI::ControllerClose(int32 Handle)
```

AST · строки 62–64

```
63 Пустое тело функции.
```

<a id="sym-24025"></a>

## VrControllerAPI::ControllerIsReady

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSController.cpp, строка 67 · function

```
bool VrControllerAPI::ControllerIsReady(int32 Handle)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 67–70

```
69 Возвращает true
```

<a id="sym-24026"></a>

## FOXRVisionOSController::Create

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSController.cpp, строка 75 · function

```
bool FOXRVisionOSController::Create(TSharedPtr<FOXRVisionOSController,ESPMode::ThreadSafe> & OutController,FOXRVisionOSSession * InSession)
```

AST · строки 75–85

```
77 Записывает в OutController значение MakeShared<FOXRVisionOSController, ESPMode::ThreadSafe>(InSession)
78 Если (OutController->bCreateFailed)
80   Записывает в OutController значение nullptr
81   Возвращает false
84 Возвращает true
```

<a id="sym-24027"></a>

## FOXRVisionOSController::FOXRVisionOSController

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSController.cpp, строка 88 · function

```
FOXRVisionOSController::FOXRVisionOSController(FOXRVisionOSSession * InSession)
```

AST · строки 88–95

```
90 Записывает в Session значение InSession
92 Вызывает FMemory::Memzero(&UserState, sizeof(UserState))
94 Вызывает VrControllerAPI::Init()
```

<a id="sym-24028"></a>

## FOXRVisionOSController::~FOXRVisionOSController

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSController.cpp, строка 98 · function

```
FOXRVisionOSController::~FOXRVisionOSController()
```

Передаёт управление VrControllerAPI::Term без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 98–101

```
100 Вызывает VrControllerAPI::Term()
```

<a id="sym-24029"></a>

## FOXRVisionOSController::OnBeginSession

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSController.cpp, строка 103 · function

```
void FOXRVisionOSController::OnBeginSession(FOXRVisionOSTracker * Tracker)
```

AST · строки 103–116

```
105 Цикл — for (int i = 0; i < 2; ++i)
107   Объявляет — FControllerState& State = UserState.ControllerStates[i];
109   Объявляет — const EControllerHand ControllerHand = ControllerIndexToHand(i);
110   Записывает в State.Handle значение VrControllerAPI::ControllerOpen(ControllerHand)
111   Записывает в State.Hand значение ControllerHand
```

<a id="sym-24030"></a>

## FOXRVisionOSController::OnEndSession

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSController.cpp, строка 118 · function

```
void FOXRVisionOSController::OnEndSession(FOXRVisionOSTracker * Tracker)
```

AST · строки 118–126

```
120 Цикл — for (int i = 0; i < 2; ++i)
122   Объявляет — const FControllerState& State = UserState.ControllerStates[i];
123   Вызывает Tracker->UnregisterDevice(State.Handle)
124   Вызывает VrControllerAPI::ControllerClose(State.Handle)
```

<a id="sym-24031"></a>

## FOXRVisionOSController::GetLeftControllerHandle

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSController.cpp, строка 128 · function

```
int32 FOXRVisionOSController::GetLeftControllerHandle() const
```

AST · строки 128–132

```
130 Объявляет — const FControllerState& State = UserState.ControllerStates[0];
131 Возвращает State.Handle
```

<a id="sym-24032"></a>

## FOXRVisionOSController::GetRightControllerHandle

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSController.cpp, строка 134 · function

```
int32 FOXRVisionOSController::GetRightControllerHandle() const
```

AST · строки 134–138

```
136 Объявляет — const FControllerState& State = UserState.ControllerStates[1];
137 Возвращает State.Handle
```

<a id="sym-24033"></a>

## FOXRVisionOSController::SyncActions

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSController.cpp, строка 140 · function

```
void FOXRVisionOSController::SyncActions()
```

AST · строки 140–149

```
142 Перебор — for (FControllerState& ControllerState : UserState.ControllerStates)
```

<a id="sym-24034"></a>

## FOXRVisionOSController::GetActionStateBoolean

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSController.cpp, строка 151 · function

```
bool FOXRVisionOSController::GetActionStateBoolean(EOXRVisionOSControllerButton Button,bool & OutValue,bool & OutActive,XrTime & OutTimeStamp)
```

AST · строки 151–179

```
153 Объявляет — FControllerState* ControllerState = nullptr;
154 Объявляет — bool bIsTouch = false;
155 Выбор ветви — switch (Button)
157   Ветка EOXRVisionOSControllerButton::PushL
158     Записывает в ControllerState значение &UserState.ControllerStates[0]
159     Выходит из ближайшего цикла или switch — break;
160   Ветка EOXRVisionOSControllerButton::PushR
161     Записывает в ControllerState значение &UserState.ControllerStates[1]
162     Выходит из ближайшего цикла или switch — break;
163   Ветка default
164     Вызывает UE_LOGF(LogOXRVisionOS, Error, "GetActionStateBoolean unknown button %ls", OXRVisionOS::OXRVisionOSControllerButtonToTCHAR(Button))
165     Записывает в OutActive значение false
166     Вызывает check(false)
167     Возвращает false
170 Записывает в OutActive значение false
171 Если (!OutActive)
173   Возвращает true
177 Записывает в OutValue значение false
178 Возвращает true
```

<a id="sym-24035"></a>

## FOXRVisionOSController::GetActionStateBooleanAsFloat

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSController.cpp, строка 182 · function

```
bool FOXRVisionOSController::GetActionStateBooleanAsFloat(EOXRVisionOSControllerButton Button,float & OutValue,bool & OutActive,XrTime & OutTimeStamp)
```

AST · строки 182–192

```
184 Объявляет — bool bOutValue = false;
185 Если (GetActionStateBoolean(Button, bOutValue, OutActive, OutTimeStamp))
187   Записывает в OutValue значение bOutValue ? 1.0f : 0.0f
188   Возвращает true
190 Записывает в OutActive значение false
191 Возвращает false
```

<a id="sym-24036"></a>

## FOXRVisionOSController::GetActionStateFloat

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSController.cpp, строка 197 · function

```
bool FOXRVisionOSController::GetActionStateFloat(EOXRVisionOSControllerButton Button,float & OutValue,bool & OutActive,XrTime & OutTimeStamp)
```

Возвращает результат GetActionStateBooleanAsFloat с аргументами Button, OutValue, OutActive, OutTimeStamp. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 197–200

```
199 Возвращает GetActionStateBooleanAsFloat(Button, OutValue, OutActive, OutTimeStamp)
```

<a id="sym-24037"></a>

## FOXRVisionOSController::GetActionStateVector2f

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSController.cpp, строка 202 · function

```
bool FOXRVisionOSController::GetActionStateVector2f(EOXRVisionOSControllerButton Button,XrVector2f & OutValue,bool & OutActive,XrTime & OutTimeStamp)
```

AST · строки 202–207

```
204 Записывает в OutActive значение false
205 Вызывает check(false)
206 Возвращает false
```

<a id="sym-24038"></a>

## FOXRVisionOSController::ControllerHandToIndex

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSController.cpp, строка 209 · function

```
int32 FOXRVisionOSController::ControllerHandToIndex(EControllerHand ControllerHand)
```

AST · строки 209–220

```
211 Выбор ветви — switch (ControllerHand)
213   Ветка default
214     Вызывает checkNoEntry()
215   Ветка EControllerHand::Left
216     Возвращает LeftHandIndex
217   Ветка EControllerHand::Right
218     Возвращает RightHandIndex
```

<a id="sym-24039"></a>

## FOXRVisionOSController::ControllerIndexToHand

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSController.cpp, строка 222 · function

```
EControllerHand FOXRVisionOSController::ControllerIndexToHand(int32 ControllerIndex)
```

AST · строки 222–233

```
224 Выбор ветви — switch (ControllerIndex)
226   Ветка default
227     Вызывает checkNoEntry()
228   Ветка LeftHandIndex
229     Возвращает EControllerHand::Left
230   Ветка RightHandIndex
231     Возвращает EControllerHand::Right
```

<a id="sym-24040"></a>

## FOXRVisionOSController::IsFloatButton

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSController.cpp, строка 235 · function

```
bool FOXRVisionOSController::IsFloatButton(EOXRVisionOSControllerButton Button)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 235–238

```
237 Возвращает false
```

<a id="sym-24041"></a>

## OXRVisionOS::OXRVisionOSControllerButtonToTCHAR

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSController.h, строка 46 · prototype

```
const TCHAR * OXRVisionOS::OXRVisionOSControllerButtonToTCHAR(EOXRVisionOSControllerButton Button)
```

[Разбор связанной реализации](symbols-0025.md#sym-24020)

<a id="sym-24042"></a>

## VrControllerAPI::Init

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSController.h, строка 59 · prototype

```
bool VrControllerAPI::Init()
```

[Разбор связанной реализации](symbols-0025.md#sym-24021)

Комментарий исходника

```
VrControllerAPI Initialization and termination
```

<a id="sym-24043"></a>

## VrControllerAPI::Term

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSController.h, строка 60 · prototype

```
void VrControllerAPI::Term()
```

[Разбор связанной реализации](symbols-0025.md#sym-24022)

<a id="sym-24044"></a>

## VrControllerAPI::ControllerOpen

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSController.h, строка 63 · prototype

```
int32 VrControllerAPI::ControllerOpen(EControllerHand ControllerHand)
```

[Разбор связанной реализации](symbols-0025.md#sym-24023)

Комментарий исходника

```
Controller methods
```

<a id="sym-24045"></a>

## VrControllerAPI::ControllerClose

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSController.h, строка 64 · prototype

```
void VrControllerAPI::ControllerClose(int32 Handle)
```

[Разбор связанной реализации](symbols-0025.md#sym-24024)

<a id="sym-24046"></a>

## VrControllerAPI::ControllerIsReady

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSController.h, строка 65 · prototype

```
bool VrControllerAPI::ControllerIsReady(int32 Handle)
```

[Разбор связанной реализации](symbols-0025.md#sym-24025)

<a id="sym-24047"></a>

## FOXRVisionOSController::Create

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSController.h, строка 75 · prototype

```
bool FOXRVisionOSController::Create(TSharedPtr<FOXRVisionOSController,ESPMode::ThreadSafe> & OutController,FOXRVisionOSSession * InSession)
```

[Разбор связанной реализации](symbols-0025.md#sym-24026)

<a id="sym-24048"></a>

## FOXRVisionOSController::FOXRVisionOSController

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSController.h, строка 76 · prototype

```
FOXRVisionOSController::FOXRVisionOSController(FOXRVisionOSSession * InSession)
```

[Разбор связанной реализации](symbols-0025.md#sym-24027)

<a id="sym-24049"></a>

## FOXRVisionOSController::~FOXRVisionOSController

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSController.h, строка 77 · prototype

```
FOXRVisionOSController::~FOXRVisionOSController()
```

[Разбор связанной реализации](symbols-0025.md#sym-24028)

<a id="sym-24050"></a>

## FOXRVisionOSController::OnBeginSession

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSController.h, строка 79 · prototype

```
void FOXRVisionOSController::OnBeginSession(FOXRVisionOSTracker * Tracker)
```

[Разбор связанной реализации](symbols-0025.md#sym-24029)

<a id="sym-24051"></a>

## FOXRVisionOSController::OnEndSession

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSController.h, строка 80 · prototype

```
void FOXRVisionOSController::OnEndSession(FOXRVisionOSTracker * Tracker)
```

[Разбор связанной реализации](symbols-0025.md#sym-24030)

<a id="sym-24052"></a>

## FOXRVisionOSController::SyncActions

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSController.h, строка 82 · prototype

```
void FOXRVisionOSController::SyncActions()
```

[Разбор связанной реализации](symbols-0025.md#sym-24033)

<a id="sym-24053"></a>

## FOXRVisionOSController::GetActionStateBoolean

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSController.h, строка 83 · prototype

```
bool FOXRVisionOSController::GetActionStateBoolean(EOXRVisionOSControllerButton Button,bool & OutValue,bool & OutActive,XrTime & OutTimeStamp)
```

[Разбор связанной реализации](symbols-0025.md#sym-24034)

<a id="sym-24054"></a>

## FOXRVisionOSController::GetActionStateFloat

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSController.h, строка 84 · prototype

```
bool FOXRVisionOSController::GetActionStateFloat(EOXRVisionOSControllerButton Button,float & OutValue,bool & OutActive,XrTime & OutTimeStamp)
```

[Разбор связанной реализации](symbols-0025.md#sym-24036)

<a id="sym-24055"></a>

## FOXRVisionOSController::GetActionStateVector2f

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSController.h, строка 85 · prototype

```
bool FOXRVisionOSController::GetActionStateVector2f(EOXRVisionOSControllerButton Button,XrVector2f & OutValue,bool & OutActive,XrTime & OutTimeStamp)
```

[Разбор связанной реализации](symbols-0025.md#sym-24037)

<a id="sym-24056"></a>

## FOXRVisionOSController::GetLeftControllerHandle

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSController.h, строка 87 · prototype

```
int32 FOXRVisionOSController::GetLeftControllerHandle() const
```

[Разбор связанной реализации](symbols-0025.md#sym-24031)

<a id="sym-24057"></a>

## FOXRVisionOSController::GetRightControllerHandle

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSController.h, строка 88 · prototype

```
int32 FOXRVisionOSController::GetRightControllerHandle() const
```

[Разбор связанной реализации](symbols-0025.md#sym-24032)

<a id="sym-24058"></a>

## FOXRVisionOSController::IsFloatButton

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSController.h, строка 89 · prototype

```
bool FOXRVisionOSController::IsFloatButton(EOXRVisionOSControllerButton Button)
```

[Разбор связанной реализации](symbols-0025.md#sym-24040)

<a id="sym-24059"></a>

## FOXRVisionOSController::ControllerHandToIndex

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSController.h, строка 92 · prototype

```
int32 FOXRVisionOSController::ControllerHandToIndex(EControllerHand ControllerHand)
```

[Разбор связанной реализации](symbols-0025.md#sym-24038)

<a id="sym-24060"></a>

## FOXRVisionOSController::ControllerIndexToHand

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSController.h, строка 93 · prototype

```
EControllerHand FOXRVisionOSController::ControllerIndexToHand(int32 ControllerIndex)
```

[Разбор связанной реализации](symbols-0025.md#sym-24039)

<a id="sym-24061"></a>

## FOXRVisionOSController::GetActionStateBooleanAsFloat

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSController.h, строка 119 · prototype

```
bool FOXRVisionOSController::GetActionStateBooleanAsFloat(EOXRVisionOSControllerButton Button,float & OutValue,bool & OutActive,XrTime & OutTimeStamp)
```

[Разбор связанной реализации](symbols-0025.md#sym-24035)

Комментарий исходника

```
Helper for using boolean inputs as float inputs
```

<a id="sym-24062"></a>

## FOXRVisionOSInstance::Create

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSInstance.cpp, строка 36 · function

```
XrResult FOXRVisionOSInstance::Create(TSharedPtr<FOXRVisionOSInstance,ESPMode::ThreadSafe> & OutInstance,const XrInstanceCreateInfo * CreateInfo,FOXRVisionOS * InModule)
```

AST · строки 36–79

```
38 Если (CreateInfo == nullptr || CreateInfo->type != XR_TYPE_INSTANCE_CREATE_INFO)
40   Возвращает XrResult::XR_ERROR_VALIDATION_FAILURE
43 Объявляет — const XrApplicationInfo& AppInfo = CreateInfo->applicationInfo;
45 Если (AppInfo.applicationName[0] == 0)
47   Возвращает XrResult::XR_ERROR_NAME_INVALID
60 Объявляет — const FOXRVisionOS* OXRVisionOS = FOXRVisionOS::Get();
61 Вызывает check(OXRVisionOS)
62 Цикл — for (int i = 0; i < CreateInfo->enabledExtensionCount; i++)
64   Объявляет — const char* ExtensionName = CreateInfo->enabledExtensionNames[i];
65   Если (!OXRVisionOS->IsExtensionSupported(ExtensionName))
67     Вызывает UE_LOGF(LogOXRVisionOS, Error, "FOXRVisionOSInstance::Create required extension: %s but it is not supported.  Instance creation failed.", ExtensionName)
68     Возвращает XrResult::XR_ERROR_EXTENSION_NOT_PRESENT
72 Записывает в OutInstance значение MakeShared<FOXRVisionOSInstance, ESPMode::ThreadSafe>(CreateInfo, InModule)
73 Если (OutInstance->bCreateFailed)
75   Записывает в OutInstance значение nullptr
76   Возвращает XrResult::XR_ERROR_RUNTIME_FAILURE
78 Возвращает XrResult::XR_SUCCESS
```

<a id="sym-24063"></a>

## FOXRVisionOSInstance::FOXRVisionOSInstance

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSInstance.cpp, строка 81 · function

```
FOXRVisionOSInstance::FOXRVisionOSInstance(const XrInstanceCreateInfo * CreateInfo,FOXRVisionOS * InModule)
```

AST · строки 81–147

```
83 Записывает в Module значение InModule
86 Цикл — for (int i = 0; i < CreateInfo->enabledExtensionCount; i++)
88   Объявляет — const char* ExtensionName = CreateInfo->enabledExtensionNames[i];
89   Вызывает EnabledExtensions.Add(ExtensionName)
93 Записывает в InstanceProperties.type значение XR_TYPE_INSTANCE_PROPERTIES
94 Записывает в InstanceProperties.next значение nullptr
95 Записывает в InstanceProperties.runtimeVersion значение OXRVISIONOS_RUNTIME_VERSION
96 Вызывает FCStringAnsi::Strncpy(InstanceProperties.runtimeName, OXRVISIONOS_INSTANCE_NAME, XR_MAX_RUNTIME_NAME_SIZE)
99 Записывает в SystemProperties.type значение XR_TYPE_SYSTEM_PROPERTIES
100 Записывает в SystemProperties.next значение nullptr
101 Записывает в SystemProperties.systemId значение OXRVISIONOS_XR_SYSTEM_ID
102 Записывает в SystemProperties.vendorId значение OXRVISIONOS_VENDOR_ID
103 Вызывает FCStringAnsi::Strncpy(SystemProperties.systemName, OXRVISIONOS_XR_SYSTEM_NAME, XR_MAX_SYSTEM_NAME_SIZE)
106 Объявляет — const int NumViewports = OXRVisionOS::GetSwiftNumViewports();
107 Вызывает check(NumViewports > 0)
108 Вызывает check(NumViewports < 3)
109 Объявляет — CGRect LeftRect = OXRVisionOS::GetSwiftViewportRect(0);
110 Объявляет — CGRect RightRect = NumViewports > 1 ? OXRVisionOS::GetSwiftViewportRect(1) : CGRectMake(0,0,LeftRect.size.width/4, LeftRect.size.height/4);
112 Объявляет — int32 MaxWidth = LeftRect.size.width;
113 Объявляет — int32 MaxHeight = LeftRect.size.height;
115 Записывает в SystemProperties.graphicsProperties.maxSwapchainImageWidth значение MaxWidth
116 Записывает в SystemProperties.graphicsProperties.maxSwapchainImageHeight значение MaxHeight
119 Записывает в SystemProperties.graphicsProperties.maxLayerCount значение 1
121 Записывает в SystemProperties.trackingProperties.orientationTracking значение XR_TRUE
122 Записывает в SystemProperties.trackingProperties.positionTracking значение XR_TRUE
126 Объявляет — const char PathString[] = "XR_NULL_PATH";
127 Объявляет — const SIZE_T PathSize = static_cast<SIZE_T>(sizeof(PathString));
128 Объявляет — TUniquePtr<ANSICHAR[]> PathArrayElementPtr = MakeUnique<ANSICHAR[]>(PathSize);
129 Объявляет — ANSICHAR* const CharPtr = PathArrayElementPtr.Get();
130 Вызывает TCString<ANSICHAR>::Strncpy(CharPtr, PathString, PathSize)
131 Объявляет — uint32 NewIndex = XrPaths.Add(MoveTemp(PathArrayElementPtr));
132 Объявляет — const XrPath NewPath = NewIndex;
133 Вызывает StringToXrPathMap.Add(CharPtr, NewPath)
146 Записывает в OnWorldTickStartDelegateHandle значение FWorldDelegates::OnWorldTickStart.AddRaw(this, &FOXRVisionOSInstance::OnWorldTickStart)
```

<a id="sym-24064"></a>

## FOXRVisionOSInstance::~FOXRVisionOSInstance

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSInstance.cpp, строка 149 · function

```
FOXRVisionOSInstance::~FOXRVisionOSInstance()
```

AST · строки 149–161

```
151 Вызывает FWorldDelegates::OnWorldTickStart.Remove(OnWorldTickStartDelegateHandle)
153 Если (bCreateFailed)
155   Вызывает UE_LOGF(LogOXRVisionOS, Warning, "Destructing FOXRVisionOSInstance because instance create failed.")
157 Иначе
```

<a id="sym-24065"></a>

## FOXRVisionOSInstance::OnWorldTickStart

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSInstance.cpp, строка 163 · function

```
void FOXRVisionOSInstance::OnWorldTickStart(UWorld * World,ELevelTick TickType,float DeltaTime)
```

AST · строки 163–183

```
164 Пустое тело функции.
```

<a id="sym-24066"></a>

## FOXRVisionOSInstance::XrGetSystem

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSInstance.cpp, строка 185 · function

```
XrResult FOXRVisionOSInstance::XrGetSystem(const XrSystemGetInfo * getInfo,XrSystemId * systemId)
```

AST · строки 185–208

```
189 Вызывает check(bCreateFailed == false)
191 Если (getInfo == nullptr || getInfo->type != XR_TYPE_SYSTEM_GET_INFO)
193   Возвращает XrResult::XR_ERROR_VALIDATION_FAILURE
196 Если (getInfo->formFactor != XR_FORM_FACTOR_HEAD_MOUNTED_DISPLAY)
198   Возвращает XrResult::XR_ERROR_FORM_FACTOR_UNSUPPORTED
201 Если (!IsHMDAvailable())
203   Возвращает XR_ERROR_FORM_FACTOR_UNAVAILABLE
206 Записывает в *systemId значение OXRVISIONOS_XR_SYSTEM_ID
207 Возвращает XrResult::XR_SUCCESS
```

<a id="sym-24067"></a>

## FOXRVisionOSInstance::IsHMDAvailable

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSInstance.cpp, строка 210 · function

```
bool FOXRVisionOSInstance::IsHMDAvailable()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 210–214

```
213 Возвращает true
```

<a id="sym-24068"></a>

## FOXRVisionOSInstance::XrGetInstanceProperties

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSInstance.cpp, строка 216 · function

```
XrResult FOXRVisionOSInstance::XrGetInstanceProperties(XrInstanceProperties * OutInstanceProperties)
```

AST · строки 216–226

```
219 Если (OutInstanceProperties == nullptr)
221   Возвращает XrResult::XR_ERROR_VALIDATION_FAILURE
224 Записывает в *OutInstanceProperties значение InstanceProperties
225 Возвращает XrResult::XR_SUCCESS
```

<a id="sym-24069"></a>

## FOXRVisionOSInstance::XrGetSystemProperties

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSInstance.cpp, строка 228 · function

```
XrResult FOXRVisionOSInstance::XrGetSystemProperties(XrSystemId SystemId,XrSystemProperties * Properties)
```

AST · строки 228–252

```
232 Если (SystemId != OXRVISIONOS_XR_SYSTEM_ID)
234   Возвращает XrResult::XR_ERROR_SYSTEM_INVALID
236 Если (Properties == nullptr)
238   Возвращает XrResult::XR_ERROR_VALIDATION_FAILURE
242 Объявляет — void* NextTmp = Properties->next;
243 Записывает в *Properties значение SystemProperties
244 Записывает в Properties->next значение NextTmp
246 Объявляет — XrSystemHandTrackingPropertiesEXT* HandTrackingProperties = OpenXR::FindChainedStructByType<XrSystemHandTrackingPropertiesEXT>(Properties, XR_TYPE_SYSTEM_HAND_TRACKING_PROPERTIES_EXT);
247 Если (HandTrackingProperties)
248   Записывает в HandTrackingProperties->supportsHandTracking значение XR_TRUE
251 Возвращает XrResult::XR_SUCCESS
```

<a id="sym-24070"></a>

## FOXRVisionOSInstance::XrEnumerateEnvironmentBlendModes

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSInstance.cpp, строка 254 · function

```
XrResult FOXRVisionOSInstance::XrEnumerateEnvironmentBlendModes(XrSystemId SystemId,XrViewConfigurationType ViewConfigurationType,uint32_t EnvironmentBlendModeCapacityInput,uint32_t * EnvironmentBlendModeCountOutput,XrEnvironmentBlendMode * EnvironmentBlendModes)
```

AST · строки 254–294

```
261 Если (SystemId != OXRVISIONOS_XR_SYSTEM_ID)
263   Возвращает XrResult::XR_ERROR_SYSTEM_INVALID
265 Если (EnvironmentBlendModeCountOutput == nullptr)
267   Возвращает XrResult::XR_ERROR_VALIDATION_FAILURE
269 Если (EnvironmentBlendModeCapacityInput != 0 && EnvironmentBlendModes == nullptr)
271   Возвращает XrResult::XR_ERROR_VALIDATION_FAILURE
274 Выбор ветви — switch (ViewConfigurationType)
277   Ветка XrViewConfigurationType::XR_VIEW_CONFIGURATION_TYPE_PRIMARY_STEREO
279     Записывает в *EnvironmentBlendModeCountOutput значение 1
280     Если (EnvironmentBlendModeCapacityInput != 0)
282       Вызывает check(EnvironmentBlendModeCapacityInput >= 1)
284       Записывает в EnvironmentBlendModes[0] значение XR_ENVIRONMENT_BLEND_MODE_ALPHA_BLEND
286     Возвращает XrResult::XR_SUCCESS
288   Ветка default
290     Записывает в *EnvironmentBlendModeCountOutput значение 0
291     Возвращает XrResult::XR_ERROR_VIEW_CONFIGURATION_TYPE_UNSUPPORTED
```

<a id="sym-24071"></a>

## FOXRVisionOSInstance::XrEnumerateViewConfigurations

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSInstance.cpp, строка 296 · function

```
XrResult FOXRVisionOSInstance::XrEnumerateViewConfigurations(XrSystemId SystemId,uint32_t ViewConfigurationTypeCapacityInput,uint32_t * ViewConfigurationTypeCountOutput,XrViewConfigurationType * ViewConfigurationTypes)
```

AST · строки 296–323

```
302 Если (SystemId != OXRVISIONOS_XR_SYSTEM_ID)
304   Возвращает XrResult::XR_ERROR_SYSTEM_INVALID
306 Если (ViewConfigurationTypeCountOutput == nullptr)
308   Возвращает XrResult::XR_ERROR_VALIDATION_FAILURE
310 Если (ViewConfigurationTypeCapacityInput != 0 && ViewConfigurationTypes == nullptr)
312   Возвращает XrResult::XR_ERROR_VALIDATION_FAILURE
315 Записывает в *ViewConfigurationTypeCountOutput значение 1
316 Если (ViewConfigurationTypeCapacityInput != 0)
318   Вызывает check(ViewConfigurationTypeCapacityInput >= 1)
320   Записывает в ViewConfigurationTypes[0] значение XrViewConfigurationType::XR_VIEW_CONFIGURATION_TYPE_PRIMARY_STEREO
322 Возвращает XrResult::XR_SUCCESS
```

<a id="sym-24072"></a>

## FOXRVisionOSInstance::XrGetViewConfigurationProperties

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSInstance.cpp, строка 325 · function

```
XrResult FOXRVisionOSInstance::XrGetViewConfigurationProperties(XrSystemId SystemId,XrViewConfigurationType ViewConfigurationType,XrViewConfigurationProperties * ConfigurationProperties)
```

AST · строки 325–351

```
330 Если (SystemId != OXRVISIONOS_XR_SYSTEM_ID)
332   Возвращает XrResult::XR_ERROR_SYSTEM_INVALID
334 Если (ConfigurationProperties == nullptr)
336   Возвращает XrResult::XR_ERROR_VALIDATION_FAILURE
339 Если (ViewConfigurationType == XrViewConfigurationType::XR_VIEW_CONFIGURATION_TYPE_PRIMARY_STEREO)
341   Записывает в ConfigurationProperties->type значение XR_TYPE_VIEW_CONFIGURATION_PROPERTIES
342   Записывает в ConfigurationProperties->next значение nullptr
343   Записывает в ConfigurationProperties->viewConfigurationType значение XrViewConfigurationType::XR_VIEW_CONFIGURATION_TYPE_PRIMARY_STEREO
344   Записывает в ConfigurationProperties->fovMutable значение XR_FALSE
345   Возвращает XrResult::XR_SUCCESS
347 Иначе
349   Возвращает XrResult::XR_ERROR_VIEW_CONFIGURATION_TYPE_UNSUPPORTED
```

<a id="sym-24073"></a>

## FOXRVisionOSInstance::XrEnumerateViewConfigurationViews

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSInstance.cpp, строка 353 · function

```
XrResult FOXRVisionOSInstance::XrEnumerateViewConfigurationViews(XrSystemId SystemId,XrViewConfigurationType ViewConfigurationType,uint32_t ViewCapacityInput,uint32_t * ViewCountOutput,XrViewConfigurationView * Views)
```

AST · строки 353–402

```
360 Если (SystemId != OXRVISIONOS_XR_SYSTEM_ID)
362   Возвращает XrResult::XR_ERROR_SYSTEM_INVALID
364 Если (ViewCountOutput == nullptr)
366   Возвращает XrResult::XR_ERROR_VALIDATION_FAILURE
368 Если (ViewCapacityInput != 0 && Views == nullptr)
370   Возвращает XrResult::XR_ERROR_VALIDATION_FAILURE
373 Если (ViewConfigurationType == XR_VIEW_CONFIGURATION_TYPE_PRIMARY_STEREO)
375   Записывает в *ViewCountOutput значение 2
376   Если (ViewCapacityInput != 0)
378     Если (ViewCapacityInput < *ViewCountOutput)
380       Возвращает XR_ERROR_SIZE_INSUFFICIENT
383     Объявляет — XrViewConfigurationView View;
384     Записывает в View.type значение XR_TYPE_VIEW_CONFIGURATION_VIEW
385     Записывает в View.next значение nullptr
386     Записывает в View.recommendedImageRectWidth значение SystemProperties.graphicsProperties.maxSwapchainImageWidth
387     Записывает в View.recommendedImageRectHeight значение SystemProperties.graphicsProperties.maxSwapchainImageHeight
388     Записывает в View.maxImageRectWidth значение SystemProperties.graphicsProperties.maxSwapchainImageWidth
389     Записывает в View.maxImageRectHeight значение SystemProperties.graphicsProperties.maxSwapchainImageHeight
390     Записывает в View.recommendedSwapchainSampleCount значение 1
391     Записывает в View.maxSwapchainSampleCount значение 1
393     Записывает в Views[0] значение View
394     Записывает в Views[1] значение View
396   Возвращает XrResult::XR_SUCCESS
398 Иначе
400   Возвращает XrResult::XR_ERROR_VIEW_CONFIGURATION_TYPE_UNSUPPORTED
```

<a id="sym-24074"></a>

## FOXRVisionOSInstance::XrCreateSession

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSInstance.cpp, строка 404 · function

```
XrResult FOXRVisionOSInstance::XrCreateSession(const XrSessionCreateInfo * CreateInfo,XrSession * OutSession)
```

AST · строки 404–417

```
409 Если (Session.IsValid())
411   Возвращает XrResult::XR_ERROR_LIMIT_REACHED
414 Объявляет — XrResult Ret = FOXRVisionOSSession::Create(Session, CreateInfo, this);
415 Записывает в *OutSession значение (XrSession)Session.Get()
416 Возвращает Ret
```

<a id="sym-24075"></a>

## FOXRVisionOSInstance::XrStringToPath

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSInstance.cpp, строка 419 · function

```
XrResult FOXRVisionOSInstance::XrStringToPath(const char * PathString,XrPath * Path)
```

AST · строки 419–451

```
423 Если (PathString == nullptr)
425   Возвращает XrResult::XR_ERROR_VALIDATION_FAILURE
429 Объявляет — XrPath* Found = StringToXrPathMap.Find(PathString);
430 Если (Found != nullptr)
432   Записывает в *Path значение *Found
433   Возвращает XrResult::XR_SUCCESS
437 Если (PathString[0] != '/')
439   Возвращает XR_ERROR_PATH_FORMAT_INVALID
441 Объявляет — uint32 PathSize = FCStringAnsi::Strlen(PathString) + 1;
442 Если (PathSize > XR_MAX_PATH_LENGTH)
444   Возвращает XR_ERROR_PATH_FORMAT_INVALID
449 Записывает в *Path значение StringToPath(PathString, PathSize)
450 Возвращает XrResult::XR_SUCCESS
```

<a id="sym-24076"></a>

## FOXRVisionOSInstance::StringToPath

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSInstance.cpp, строка 453 · function

```
XrPath FOXRVisionOSInstance::StringToPath(const char * PathString)
```

AST · строки 453–457

```
455 Объявляет — uint32 PathSize = FCStringAnsi::Strlen(PathString) + 1;
456 Возвращает StringToPath(PathString, PathSize)
```

<a id="sym-24077"></a>

## FOXRVisionOSInstance::StringToPath

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSInstance.cpp, строка 458 · function

```
XrPath FOXRVisionOSInstance::StringToPath(const char * PathString,uint32 PathSize)
```

AST · строки 458–476

```
460 Вызывает check(PathSize <= XR_MAX_PATH_LENGTH)
462 Объявляет — XrPath* FoundPath = StringToXrPathMap.Find(PathString);
463 Если (FoundPath)
465   Возвращает *FoundPath
469 Объявляет — TUniquePtr<ANSICHAR[]> PathArrayElementPtr = MakeUnique<ANSICHAR[]>(PathSize);
470 Объявляет — ANSICHAR* const CharPtr = PathArrayElementPtr.Get();
471 Вызывает TCString<ANSICHAR>::Strncpy(CharPtr, PathString, PathSize)
472 Объявляет — uint32 NewIndex = XrPaths.Add(MoveTemp(PathArrayElementPtr));
473 Объявляет — const XrPath NewPath = NewIndex;
474 Вызывает StringToXrPathMap.Add(CharPtr, NewPath)
475 Возвращает NewPath
```

<a id="sym-24078"></a>

## FOXRVisionOSInstance::XrPathToString

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSInstance.cpp, строка 478 · function

```
XrResult FOXRVisionOSInstance::XrPathToString(XrPath Path,uint32_t BufferCapacityInput,uint32_t * BufferCountOutput,char * Buffer)
```

AST · строки 478–517

```
484 Если (Path == XR_NULL_PATH)
486   Возвращает XrResult::XR_ERROR_HANDLE_INVALID
489 Объявляет — const uint32_t Index = Path;
491 Если (Index > XrPaths.Num())
493   Возвращает XrResult::XR_ERROR_HANDLE_INVALID
496 Объявляет — const uint32_t PathSize = FCStringAnsi::Strlen(XrPaths[Index].Get()) + 1;
497 Записывает в *BufferCountOutput значение PathSize
498 Если (BufferCapacityInput == 0)
500   Возвращает XrResult::XR_SUCCESS
503 Если (BufferCapacityInput < PathSize)
505   Возвращает XrResult::XR_ERROR_SIZE_INSUFFICIENT
508 Если (Buffer == nullptr)
510   Возвращает XrResult::XR_ERROR_VALIDATION_FAILURE
513 Объявляет — ANSICHAR* PathChars = XrPaths[Index].Get();
514 Вызывает FCStringAnsi::Strncpy(Buffer, PathChars, BufferCapacityInput)
516 Возвращает XrResult::XR_SUCCESS
```

<a id="sym-24079"></a>

## FOXRVisionOSInstance::XrCreateActionSet

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSInstance.cpp, строка 519 · function

```
XrResult FOXRVisionOSInstance::XrCreateActionSet(const XrActionSetCreateInfo * CreateInfo,XrActionSet * ActionSet)
```

AST · строки 519–531

```
523 Объявляет — TSharedPtr<FOXRVisionOSActionSet, ESPMode::ThreadSafe> NewActionSet;
524 Объявляет — XrResult Ret = FOXRVisionOSActionSet::Create(NewActionSet, CreateInfo, this);
525 Если (Ret == XrResult::XR_SUCCESS)
527   Вызывает ActionSets.Add(NewActionSet)
528   Записывает в *ActionSet значение (XrActionSet)NewActionSet.Get()
530 Возвращает Ret
```

<a id="sym-24080"></a>

## FOXRVisionOSInstance::DestroyActionSet

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSInstance.cpp, строка 533 · function

```
XrResult FOXRVisionOSInstance::DestroyActionSet(class FOXRVisionOSActionSet * ActionSet)
```

AST · строки 533–545

```
535 Объявляет — uint32 ArrayIndex = ActionSets.IndexOfByPredicate([ActionSet](const TSharedPtr<FOXRVisionOSActionSet, ESPMode::ThreadSafe>& Data) { return (Data.Get() == ActionSet); });
537 Если (ArrayIndex == INDEX_NONE)
539   Возвращает XrResult::XR_ERROR_HANDLE_INVALID
542 Вызывает ActionSets.RemoveAtSwap(ArrayIndex)
544 Возвращает XrResult::XR_SUCCESS
```

<a id="sym-24081"></a>

## FOXRVisionOSInstance::DestroyActionSet::__anon2def87030102

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSInstance.cpp, строка 535 · function

```
FOXRVisionOSInstance::DestroyActionSet::__anon2def87030102(const TSharedPtr<FOXRVisionOSActionSet, ESPMode::ThreadSafe>& Data)
```

Лямбда AST · строки 535–535

```
535 Захват лямбды — [ActionSet]
535 Возвращает (Data.Get() == ActionSet)
```

<a id="sym-24082"></a>

## FOXRVisionOSInstance::GetActionSetSharedPtr

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSInstance.cpp, строка 547 · function

```
TSharedPtr<FOXRVisionOSActionSet,ESPMode::ThreadSafe> FOXRVisionOSInstance::GetActionSetSharedPtr(XrActionSet ActionSet)
```

AST · строки 547–557

```
549 Перебор — for (TSharedPtr<FOXRVisionOSActionSet, ESPMode::ThreadSafe>& ActionSetPtr : ActionSets)
551   Если (reinterpret_cast<XrActionSet>(ActionSetPtr.Get()) == ActionSet)
553     Возвращает ActionSetPtr
556 Возвращает nullptr
```

<a id="sym-24083"></a>

## FOXRVisionOSInstance::CreateInteractionProfiles

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSInstance.cpp, строка 559 · function

```
void FOXRVisionOSInstance::CreateInteractionProfiles()
```

AST · строки 559–655

```
561 Если (InteractionProfiles.Num() != 0)
563   Завершает вызов без значения
569 Если (IsExtensionEnabled(XR_EPIC_OXRVISIONOS_CONTROLLER_NAME))
571   Объявляет — const XrPath InteractionProfilePath = StringToPath("/interaction_profiles/epic/visionos_controller");
572   Вызывает PreferredInteractionProfileBindingList.Add(InteractionProfilePath)
573   Объявляет — TMap<XrPath, EOXRVisionOSControllerButton>& Pairs = InteractionProfiles.Add(InteractionProfilePath);
576   Вызывает Pairs.Add(StringToPath("/user/hand/left/input/select/click"), EOXRVisionOSControllerButton::PushL)
577   Вызывает Pairs.Add(StringToPath("/user/hand/right/input/select/click"), EOXRVisionOSControllerButton::PushR)
578   Вызывает Pairs.Add(StringToPath("/user/hand/left/input/grip/pose"), EOXRVisionOSControllerButton::GripL)
579   Вызывает Pairs.Add(StringToPath("/user/hand/right/input/grip/pose"), EOXRVisionOSControllerButton::GripR)
580   Вызывает Pairs.Add(StringToPath("/user/hand/left/input/aim/pose"), EOXRVisionOSControllerButton::AimL)
581   Вызывает Pairs.Add(StringToPath("/user/hand/right/input/aim/pose"), EOXRVisionOSControllerButton::AimR)
582   Вызывает Pairs.Add(StringToPath("/user/hand/left/input/grip_surface/pose"), EOXRVisionOSControllerButton::GripSurfaceL)
583   Вызывает Pairs.Add(StringToPath("/user/hand/right/input/grip_surface/pose"), EOXRVisionOSControllerButton::GripSurfaceR)
586   Вызывает Pairs.Add(StringToPath("/user/hand/left/input/select"), EOXRVisionOSControllerButton::PushL)
587   Вызывает Pairs.Add(StringToPath("/user/hand/right/input/select"), EOXRVisionOSControllerButton::PushR)
627 Вызывает TopLevelPathInteractionProfileMap.Add(StringToPath("/user/hand/left"), XR_NULL_PATH)
628 Вызывает TopLevelPathInteractionProfileMap.Add(StringToPath("/user/hand/right"), XR_NULL_PATH)
629 Вызывает TopLevelPathInteractionProfileMap.Add(StringToPath("/user/head"), XR_NULL_PATH)
630 Вызывает TopLevelPathInteractionProfileMap.Add(StringToPath("/user/eyes_ext"), XR_NULL_PATH)
633 Перебор — for (const auto& Pair : TopLevelPathInteractionProfileMap)
635   Объявляет — const XrPath TopLevelPath = Pair.Key;
636   Объявляет — const ANSICHAR* TopLevelPathChars = XrPaths[TopLevelPath].Get();
637   Объявляет — const int32 TopLevelPathCharsLen = FCStringAnsi::Strlen(TopLevelPathChars);
639   Перебор — for (const auto& Profile : InteractionProfiles)
641     Перебор — for (const auto& Pair2 : Profile.Value)
643       Объявляет — XrPath InputPath = Pair2.Key;
644       Если (!InputPathToTopLevelPathMap.Contains(InputPath))
646         Объявляет — ANSICHAR* InputPathChars = XrPaths[InputPath].Get();
647         Если (FCStringAnsi::Strncmp(TopLevelPathChars, InputPathChars, TopLevelPathCharsLen) == 0)
649           Вызывает InputPathToTopLevelPathMap.Add(InputPath, TopLevelPath)
```

<a id="sym-24084"></a>

## FOXRVisionOSInstance::IsFirstInputProfilePreferred

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSInstance.cpp, строка 657 · function

```
bool FOXRVisionOSInstance::IsFirstInputProfilePreferred(XrPath First,XrPath Second) const
```

AST · строки 657–668

```
659 Если (Second == XR_NULL_PATH)
661   Возвращает true
663 Объявляет — int32 FirstIndex = PreferredInteractionProfileBindingList.Find(First);
664 Объявляет — int32 SecondIndex = PreferredInteractionProfileBindingList.Find(Second);
665 Вызывает check(FirstIndex != INDEX_NONE)
666 Вызывает check(SecondIndex != INDEX_NONE)
667 Возвращает FirstIndex <= SecondIndex
```

<a id="sym-24085"></a>

## FOXRVisionOSInstance::XrSuggestInteractionProfileBindings

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSInstance.cpp, строка 670 · function

```
XrResult FOXRVisionOSInstance::XrSuggestInteractionProfileBindings(const XrInteractionProfileSuggestedBinding * SuggestedBindings)
```

AST · строки 670–741

```
673 Если (SuggestedBindings == nullptr || SuggestedBindings->type != XR_TYPE_INTERACTION_PROFILE_SUGGESTED_BINDING || SuggestedBindings->countSuggestedBindings <= 0 || SuggestedBindings->suggestedBindings == nullptr)
678   Возвращает XrResult::XR_ERROR_VALIDATION_FAILURE
681 Вызывает UE_LOGF(LogHMD, Verbose, "XrSuggestInteractionProfileBindings profile: %ls", ANSI_TO_TCHAR(PathToString(SuggestedBindings->interactionProfile)))
683 Вызывает CreateInteractionProfiles()
686 Объявляет — const TMap<XrPath, EOXRVisionOSControllerButton>* InteractionProfilePairs = InteractionProfiles.Find(SuggestedBindings->interactionProfile);
687 Если (InteractionProfilePairs == nullptr)
690   Вызывает UE_LOGF(LogOXRVisionOS, Verbose, "  Ignoring %ls because OXRVisionOS does not support it", ANSI_TO_TCHAR(PathToString(SuggestedBindings->interactionProfile)))
691   Возвращает XrResult::XR_SUCCESS
694 Объявляет — FInteractionProfileBinding* InteractionProfileBinding = InteractionProfileBindings.Find(SuggestedBindings->interactionProfile);
695 Если (InteractionProfileBinding)
698   Вызывает InteractionProfileBinding->Bindings.Empty(SuggestedBindings->countSuggestedBindings)
700 Иначе
702   Записывает в InteractionProfileBinding значение &InteractionProfileBindings.Add(SuggestedBindings->interactionProfile)
703   Записывает в InteractionProfileBinding->InteractionProfilePath значение SuggestedBindings->interactionProfile
704   Вызывает InteractionProfileBinding->Bindings.Reserve(SuggestedBindings->countSuggestedBindings)
707 Объявляет — const uint32_t SuggestedBindingCount = SuggestedBindings->countSuggestedBindings;
708 Цикл — for (uint32_t i = 0; i < SuggestedBindingCount; i++)
710   Объявляет — const XrActionSuggestedBinding& Binding = SuggestedBindings->suggestedBindings[i];
712   Объявляет — const EOXRVisionOSControllerButton* Source = InteractionProfilePairs->Find(Binding.binding);
713   Если (Source == nullptr)
715     Вызывает UE_LOGF(LogOXRVisionOS, Warning, "Unsupported path %ls in profile %ls", ANSI_TO_TCHAR(PathToString(Binding.binding)), ANSI_TO_TCHAR(PathToString(SuggestedBindings->interactionProfile)))
716     Возвращает XrResult::XR_ERROR_PATH_UNSUPPORTED
718   Иначе
720     Объявляет — EOXRVisionOSControllerButton ButtonSource = *Source;
721     Объявляет — FOXRVisionOSAction* Action = (FOXRVisionOSAction*)Binding.action;
722     Если (Action->GetActionSet().IsAttached())
724       Возвращает XrResult::XR_ERROR_ACTIONSETS_ALREADY_ATTACHED
726     Вызывает InteractionProfileBinding->Bindings.Emplace(Binding.action, Binding.binding, ButtonSource)
729     Объявляет — const XrPath& TopLevelPath = InputPathToTopLevelPathMap.FindChecked(Binding.binding);
730     Объявляет — const XrPath& CurrentTopLevelPathInteractionProfile = TopLevelPathInteractionProfileMap.FindChecked(TopLevelPath);
732     Если (IsFirstInputProfilePreferred(SuggestedBindings->interactionProfile, CurrentTopLevelPathInteractionProfile))
734       Вызывает UE_LOGF(LogOXRVisionOS, Log, "TopLevelPath %ls set to InteractionProfile %ls", ANSI_TO_TCHAR(PathToString(TopLevelPath)), ANSI_TO_TCHAR(PathToString(SuggestedBindings->interactionProfile)))
735       Записывает в TopLevelPathInteractionProfileMap[TopLevelPath] значение SuggestedBindings->interactionProfile
740 Возвращает XrResult::XR_SUCCESS
```

<a id="sym-24086"></a>

## FOXRVisionOSInstance::XrPollEvent

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSInstance.cpp, строка 743 · function

```
XrResult FOXRVisionOSInstance::XrPollEvent(XrEventDataBuffer * EventData)
```

AST · строки 743–755

```
747 Объявляет — TSharedPtr<IEventDataHolder, ESPMode::ThreadSafe> EventHolder;
748 Если (EventQueue.Dequeue(EventHolder) == false)
750   Возвращает XR_EVENT_UNAVAILABLE
753 Вызывает EventHolder->CopyInto(EventData)
754 Возвращает XR_SUCCESS
```

<a id="sym-24087"></a>

## FOXRVisionOSInstance::Create

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSInstance.h, строка 21 · prototype

```
XrResult FOXRVisionOSInstance::Create(TSharedPtr<FOXRVisionOSInstance,ESPMode::ThreadSafe> & OutInstance,const XrInstanceCreateInfo * createInfo,FOXRVisionOS * InModule)
```

[Разбор связанной реализации](symbols-0025.md#sym-24062)

<a id="sym-24088"></a>

## FOXRVisionOSInstance::FOXRVisionOSInstance

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSInstance.h, строка 22 · prototype

```
FOXRVisionOSInstance::FOXRVisionOSInstance(const XrInstanceCreateInfo * createInfo,FOXRVisionOS * Module)
```

[Разбор связанной реализации](symbols-0025.md#sym-24063)

<a id="sym-24089"></a>

## FOXRVisionOSInstance::~FOXRVisionOSInstance

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSInstance.h, строка 24 · prototype

```
FOXRVisionOSInstance::~FOXRVisionOSInstance()
```

[Разбор связанной реализации](symbols-0025.md#sym-24064)

<a id="sym-24090"></a>

## FOXRVisionOSInstance::XrGetInstanceProperties

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSInstance.h, строка 26 · prototype

```
XrResult FOXRVisionOSInstance::XrGetInstanceProperties(XrInstanceProperties * instanceProperties)
```

[Разбор связанной реализации](symbols-0025.md#sym-24068)

<a id="sym-24091"></a>

## FOXRVisionOSInstance::XrGetSystemProperties

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSInstance.h, строка 29 · prototype

```
XrResult FOXRVisionOSInstance::XrGetSystemProperties(XrSystemId systemId,XrSystemProperties * properties)
```

[Разбор связанной реализации](symbols-0025.md#sym-24069)

<a id="sym-24092"></a>

## FOXRVisionOSInstance::XrEnumerateEnvironmentBlendModes

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSInstance.h, строка 33 · prototype

```
XrResult FOXRVisionOSInstance::XrEnumerateEnvironmentBlendModes(XrSystemId systemId,XrViewConfigurationType viewConfigurationType,uint32_t environmentBlendModeCapacityInput,uint32_t * environmentBlendModeCountOutput,XrEnvironmentBlendMode * environmentBlendModes)
```

[Разбор связанной реализации](symbols-0025.md#sym-24070)

<a id="sym-24093"></a>

## FOXRVisionOSInstance::XrEnumerateViewConfigurations

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSInstance.h, строка 40 · prototype

```
XrResult FOXRVisionOSInstance::XrEnumerateViewConfigurations(XrSystemId systemId,uint32_t viewConfigurationTypeCapacityInput,uint32_t * viewConfigurationTypeCountOutput,XrViewConfigurationType * viewConfigurationTypes)
```

[Разбор связанной реализации](symbols-0025.md#sym-24071)

<a id="sym-24094"></a>

## FOXRVisionOSInstance::XrGetViewConfigurationProperties

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSInstance.h, строка 46 · prototype

```
XrResult FOXRVisionOSInstance::XrGetViewConfigurationProperties(XrSystemId systemId,XrViewConfigurationType viewConfigurationType,XrViewConfigurationProperties * configurationProperties)
```

[Разбор связанной реализации](symbols-0025.md#sym-24072)

<a id="sym-24095"></a>

## FOXRVisionOSInstance::XrEnumerateViewConfigurationViews

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSInstance.h, строка 51 · prototype

```
XrResult FOXRVisionOSInstance::XrEnumerateViewConfigurationViews(XrSystemId systemId,XrViewConfigurationType viewConfigurationType,uint32_t viewCapacityInput,uint32_t * viewCountOutput,XrViewConfigurationView * views)
```

[Разбор связанной реализации](symbols-0025.md#sym-24073)

<a id="sym-24096"></a>

## FOXRVisionOSInstance::XrGetSystem

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSInstance.h, строка 58 · prototype

```
XrResult FOXRVisionOSInstance::XrGetSystem(const XrSystemGetInfo * getInfo,XrSystemId * systemId)
```

[Разбор связанной реализации](symbols-0025.md#sym-24066)

<a id="sym-24097"></a>

## FOXRVisionOSInstance::IsHMDAvailable

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSInstance.h, строка 62 · prototype

```
bool FOXRVisionOSInstance::IsHMDAvailable()
```

[Разбор связанной реализации](symbols-0025.md#sym-24067)

<a id="sym-24098"></a>

## FOXRVisionOSInstance::XrCreateSession

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSInstance.h, строка 64 · prototype

```
XrResult FOXRVisionOSInstance::XrCreateSession(const XrSessionCreateInfo * createInfo,XrSession * session)
```

[Разбор связанной реализации](symbols-0025.md#sym-24074)

<a id="sym-24099"></a>

## FOXRVisionOSInstance::DestroySession

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSInstance.h, строка 68 · function

```
XrResult FOXRVisionOSInstance::DestroySession()
```

AST · строки 68–68

```
68 Записывает в Session значение nullptr
68 Возвращает XR_SUCCESS
```

<a id="sym-24100"></a>

## FOXRVisionOSInstance::CheckSession

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSInstance.h, строка 70 · function

```
bool FOXRVisionOSInstance::CheckSession(XrSession session)
```

AST · строки 70–70

```
70 Возвращает (session != XR_NULL_HANDLE) && (session == (XrSession)Session.Get())
```

<a id="sym-24101"></a>

## FOXRVisionOSInstance::XrStringToPath

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSInstance.h, строка 72 · prototype

```
XrResult FOXRVisionOSInstance::XrStringToPath(const char * pathString,XrPath * path)
```

[Разбор связанной реализации](symbols-0025.md#sym-24075)

<a id="sym-24102"></a>

## FOXRVisionOSInstance::XrPathToString

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSInstance.h, строка 76 · prototype

```
XrResult FOXRVisionOSInstance::XrPathToString(XrPath path,uint32_t bufferCapacityInput,uint32_t * bufferCountOutput,char * buffer)
```

[Разбор связанной реализации](symbols-0025.md#sym-24078)

<a id="sym-24103"></a>

## FOXRVisionOSInstance::PathToString

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSInstance.h, строка 82 · function

```
char * FOXRVisionOSInstance::PathToString(XrPath Path) const
```

AST · строки 82–85

```
84 Возвращает XrPaths[Path].Get()
```

<a id="sym-24104"></a>

## FOXRVisionOSInstance::XrCreateActionSet

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSInstance.h, строка 87 · prototype

```
XrResult FOXRVisionOSInstance::XrCreateActionSet(const XrActionSetCreateInfo * createInfo,XrActionSet * actionSet)
```

[Разбор связанной реализации](symbols-0025.md#sym-24079)

<a id="sym-24105"></a>

## FOXRVisionOSInstance::DestroyActionSet

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSInstance.h, строка 91 · prototype

```
XrResult FOXRVisionOSInstance::DestroyActionSet(FOXRVisionOSActionSet * ActionSet)
```

[Разбор связанной реализации](symbols-0025.md#sym-24080)

<a id="sym-24106"></a>

## FOXRVisionOSInstance::XrSuggestInteractionProfileBindings

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSInstance.h, строка 93 · prototype

```
XrResult FOXRVisionOSInstance::XrSuggestInteractionProfileBindings(const XrInteractionProfileSuggestedBinding * suggestedBindings)
```

[Разбор связанной реализации](symbols-0025.md#sym-24085)

<a id="sym-24107"></a>

## FOXRVisionOSInstance::XrPollEvent

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSInstance.h, строка 96 · prototype

```
XrResult FOXRVisionOSInstance::XrPollEvent(XrEventDataBuffer * eventData)
```

[Разбор связанной реализации](symbols-0025.md#sym-24086)

<a id="sym-24108"></a>

## FOXRVisionOSInstance::EnqueueEvent

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSInstance.h, строка 100 · function

```
void FOXRVisionOSInstance::EnqueueEvent(T1 & InEvent)
```

AST · строки 100–104

```
102 Объявляет — TSharedPtr<IEventDataHolder, ESPMode::ThreadSafe> DataHolderPtr(new FEventDataHolder<T1>(InEvent));
103 Вызывает EventQueue.Enqueue(DataHolderPtr)
```

<a id="sym-24109"></a>

## FOXRVisionOSInstance::IsExtensionEnabled

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSInstance.h, строка 106 · function

```
bool FOXRVisionOSInstance::IsExtensionEnabled(const ANSICHAR * ExtensionName) const
```

Возвращает результат EnabledExtensions.Contains с аргументами ExtensionName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–106

```
106 Возвращает EnabledExtensions.Contains(ExtensionName)
```

<a id="sym-24110"></a>

## FOXRVisionOSInstance::OnWorldTickStart

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSInstance.h, строка 113 · prototype

```
void FOXRVisionOSInstance::OnWorldTickStart(UWorld * World,ELevelTick TickType,float DeltaTime)
```

[Разбор связанной реализации](symbols-0025.md#sym-24065)

<a id="sym-24111"></a>

## FOXRVisionOSInstance::FAnsiKeyFunc::GetSetKey

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSInstance.h, строка 125 · function

```
KeyInitType FOXRVisionOSInstance::FAnsiKeyFunc::GetSetKey(ElementInitType Element)
```

AST · строки 125–128

```
127 Возвращает Element
```

<a id="sym-24112"></a>

## FOXRVisionOSInstance::FAnsiKeyFunc::Matches

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSInstance.h, строка 133 · function

```
bool FOXRVisionOSInstance::FAnsiKeyFunc::Matches(KeyInitType A,KeyInitType B)
```

AST · строки 133–136

```
135 Возвращает TCString<ANSICHAR>::Stricmp(A, B) == 0
```

<a id="sym-24113"></a>

## FOXRVisionOSInstance::FAnsiKeyFunc::GetKeyHash

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSInstance.h, строка 139 · function

```
uint32 FOXRVisionOSInstance::FAnsiKeyFunc::GetKeyHash(KeyInitType Key)
```

Возвращает результат FCrc::Strihash_DEPRECATED с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 139–142

```
141 Возвращает FCrc::Strihash_DEPRECATED(Key)
```

<a id="sym-24114"></a>

## FOXRVisionOSInstance::IEventDataHolder::~IEventDataHolder

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSInstance.h, строка 152 · function

```
FOXRVisionOSInstance::IEventDataHolder::~IEventDataHolder()
```

AST · строки 152–152

```
152 Пустое тело функции.
```

<a id="sym-24115"></a>

## FOXRVisionOSInstance::IEventDataHolder::CopyInto

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSInstance.h, строка 153 · prototype

```
void FOXRVisionOSInstance::IEventDataHolder::CopyInto(XrEventDataBuffer * eventData)
```

Явное объявление · строки 153–153

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-24116"></a>

## FOXRVisionOSInstance::FEventDataHolder::FEventDataHolder

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSInstance.h, строка 159 · function

```
FOXRVisionOSInstance::FEventDataHolder::FEventDataHolder(T1 InEvent)
```

AST · строки 159–159

```
159 Записывает в Event значение InEvent
159 Вызывает check(Event.next == nullptr)
```

<a id="sym-24117"></a>

## FOXRVisionOSInstance::FEventDataHolder::~FEventDataHolder

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSInstance.h, строка 160 · function

```
FOXRVisionOSInstance::FEventDataHolder::~FEventDataHolder()
```

AST · строки 160–160

```
160 Пустое тело функции.
```

<a id="sym-24118"></a>

## FOXRVisionOSInstance::FEventDataHolder::CopyInto

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSInstance.h, строка 161 · function

```
void FOXRVisionOSInstance::FEventDataHolder::CopyInto(XrEventDataBuffer * EventData)
```

AST · строки 161–165

```
163 Операция — check(sizeof(T1) <= sizeof(XrEventDataBuffer)) *reinterpret_cast<T1*>(EventData) = Event
```

<a id="sym-24119"></a>

## FOXRVisionOSInstance::StringToPath

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSInstance.h, строка 172 · prototype

```
XrPath FOXRVisionOSInstance::StringToPath(const char * pathString)
```

[Разбор связанной реализации](symbols-0025.md#sym-24076)

<a id="sym-24120"></a>

## FOXRVisionOSInstance::StringToPath

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSInstance.h, строка 173 · prototype

```
XrPath FOXRVisionOSInstance::StringToPath(const char * pathString,uint32 PathSize)
```

[Разбор связанной реализации](symbols-0025.md#sym-24077)

<a id="sym-24121"></a>

## FOXRVisionOSInstance::FStringToXrPathKeyFunc::Matches

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSInstance.h, строка 183 · function

```
bool FOXRVisionOSInstance::FStringToXrPathKeyFunc::Matches(const ANSICHAR * A,const ANSICHAR * B)
```

AST · строки 183–186

```
185 Возвращает TCString<ANSICHAR>::Stricmp(A, B) == 0
```

<a id="sym-24122"></a>

## FOXRVisionOSInstance::FStringToXrPathKeyFunc::GetKeyHash

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSInstance.h, строка 188 · function

```
uint32 FOXRVisionOSInstance::FStringToXrPathKeyFunc::GetKeyHash(const ANSICHAR * Key)
```

Возвращает результат FCrc::Strihash_DEPRECATED с аргументами Key. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 188–191

```
190 Возвращает FCrc::Strihash_DEPRECATED(Key)
```

<a id="sym-24123"></a>

## FOXRVisionOSInstance::FStringToXrPathKeyFunc::GetSetKey

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSInstance.h, строка 193 · function

```
KeyInitType FOXRVisionOSInstance::FStringToXrPathKeyFunc::GetSetKey(ElementInitType Element)
```

AST · строки 193–196

```
195 Возвращает Element.Key
```

<a id="sym-24124"></a>

## FOXRVisionOSInstance::GetActionSetSharedPtr

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSInstance.h, строка 201 · prototype

```
TSharedPtr<FOXRVisionOSActionSet,ESPMode::ThreadSafe> FOXRVisionOSInstance::GetActionSetSharedPtr(XrActionSet ActionSet)
```

[Разбор связанной реализации](symbols-0025.md#sym-24082)

<a id="sym-24125"></a>

## FOXRVisionOSInstance::CreateInteractionProfiles

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSInstance.h, строка 211 · prototype

```
void FOXRVisionOSInstance::CreateInteractionProfiles()
```

[Разбор связанной реализации](symbols-0025.md#sym-24083)

<a id="sym-24126"></a>

## FOXRVisionOSInstance::IsFirstInputProfilePreferred

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSInstance.h, строка 214 · prototype

```
bool FOXRVisionOSInstance::IsFirstInputProfilePreferred(XrPath First,XrPath Second) const
```

[Разбор связанной реализации](symbols-0025.md#sym-24084)

Комментарий исходника

```
The runtime must select one interaction profile for each top level path from among those the application attempts to bind.
```

<a id="sym-24127"></a>

## FOXRVisionOSInstance::FInteractionProfileBinding::FBinding::FBinding

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSInstance.h, строка 227 · function

```
FOXRVisionOSInstance::FInteractionProfileBinding::FBinding::FBinding()
```

AST · строки 227–228

```
228 Пустое тело функции.
```

<a id="sym-24128"></a>

## FOXRVisionOSInstance::FInteractionProfileBinding::FBinding::FBinding

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSInstance.h, строка 229 · function

```
FOXRVisionOSInstance::FInteractionProfileBinding::FBinding::FBinding(XrAction InAction,XrPath InPath,EOXRVisionOSControllerButton InButton)
```

AST · строки 229–233

```
230 Инициализирует — : Action(InAction) , Path(InPath) , Button(InButton)
233 Пустое тело функции.
```

<a id="sym-24129"></a>

## FOXRVisionOSInstance::GetInteractionProfileBindings

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSInstance.h, строка 242 · function

```
const TMap<XrPath,FInteractionProfileBinding> & FOXRVisionOSInstance::GetInteractionProfileBindings() const
```

Границы Ctags · строки 242–242

```
242 Возвращает InteractionProfileBindings
```

<a id="sym-24130"></a>

## FOXRVisionOSInstance::GetPreferredInteractionProfileBindingList

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSInstance.h, строка 243 · function

```
const TArray<XrPath> & FOXRVisionOSInstance::GetPreferredInteractionProfileBindingList() const
```

Границы Ctags · строки 243–243

```
243 Возвращает PreferredInteractionProfileBindingList
```

<a id="sym-24131"></a>

## FOXRVisionOSInstance::GetCurrentInteractionProfile

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSInstance.h, строка 244 · function

```
XrPath FOXRVisionOSInstance::GetCurrentInteractionProfile(XrPath TopLevelUserPath) const
```

Возвращает результат TopLevelPathInteractionProfileMap.FindChecked с аргументами TopLevelUserPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 244–244

```
244 Возвращает TopLevelPathInteractionProfileMap.FindChecked(TopLevelUserPath)
```

<a id="sym-24132"></a>

## FOXRVisionOSInstance::InputPathToTopLevelPath

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSInstance.h, строка 245 · function

```
XrPath FOXRVisionOSInstance::InputPathToTopLevelPath(XrPath InPath) const
```

AST · строки 245–245

```
245 Возвращает InputPathToTopLevelPathMap.Contains(InPath) ? InputPathToTopLevelPathMap.FindChecked(InPath) : XR_NULL_PATH
```

<a id="sym-24133"></a>

## FOXRVisionOSInstance::TopLevelPathToInteractionProfile

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSInstance.h, строка 246 · function

```
XrPath FOXRVisionOSInstance::TopLevelPathToInteractionProfile(XrPath InPath) const
```

AST · строки 246–246

```
246 Возвращает TopLevelPathInteractionProfileMap.Contains(InPath) ? TopLevelPathInteractionProfileMap.FindChecked(InPath) : XR_NULL_PATH
```

<a id="sym-24134"></a>

## OXRVisionOS::ToFVector

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSPlatformUtils.h, строка 28 · function

```
FVector OXRVisionOS::ToFVector(const simd_float3 & InVector)
```

Возвращает результат FVector с аргументами  -InVector.z, InVector.x, InVector.y . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–35

```
30 Возвращает FVector( -InVector.z, InVector.x, InVector.y )
```

<a id="sym-24135"></a>

## OXRVisionOS::ToSimdFVector3

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSPlatformUtils.h, строка 36 · function

```
simd_float3 OXRVisionOS::ToSimdFVector3(const FVector & InVector)
```

AST · строки 36–43

```
38 Возвращает simd_float3{ static_cast<float>(InVector.Y), static_cast<float>(InVector.Z), static_cast<float>(-InVector.X) }
```

<a id="sym-24136"></a>

## OXRVisionOS::ToSimdFVector3

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSPlatformUtils.h, строка 44 · function

```
simd_float3 OXRVisionOS::ToSimdFVector3(const XrVector3f & InVector)
```

AST · строки 44–51

```
46 Возвращает simd_float3{ InVector.x, InVector.y, InVector.z }
```

<a id="sym-24137"></a>

## OXRVisionOS::ToXrVector3f

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSPlatformUtils.h, строка 52 · function

```
XrVector3f OXRVisionOS::ToXrVector3f(const FVector & InVector)
```

AST · строки 52–59

```
54 Возвращает XrVector3f{ static_cast<float>(InVector.Y), static_cast<float>(InVector.Z), static_cast<float>(-InVector.X) }
```

<a id="sym-24138"></a>

## OXRVisionOS::ToXrVector3f

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSPlatformUtils.h, строка 61 · function

```
XrVector3f OXRVisionOS::ToXrVector3f(const simd_float3 & InVector)
```

AST · строки 61–68

```
63 Возвращает XrVector3f{ InVector.x, InVector.y, InVector.z }
```

<a id="sym-24139"></a>

## OXRVisionOS::ToFQuat

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSPlatformUtils.h, строка 70 · function

```
FQuat OXRVisionOS::ToFQuat(const simd_float4 & InQuaternion)
```

Возвращает результат FQuat с аргументами  -InQuaternion.z, InQuaternion.x, InQuaternion.y, -InQuaternion.w . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–78

```
72 Возвращает FQuat( -InQuaternion.z, InQuaternion.x, InQuaternion.y, -InQuaternion.w )
```

<a id="sym-24140"></a>

## OXRVisionOS::ToSimdFQuaternion

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSPlatformUtils.h, строка 79 · function

```
simd_float4 OXRVisionOS::ToSimdFQuaternion(const FQuat & InQuaternion)
```

AST · строки 79–87

```
81 Возвращает simd_float4{ static_cast<float>(InQuaternion.Y), static_cast<float>(InQuaternion.Z), static_cast<float>(-InQuaternion.X), static_cast<float>(-InQuaternion.W) }
```

<a id="sym-24141"></a>

## OXRVisionOS::ToSimdFQuaternion

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSPlatformUtils.h, строка 88 · function

```
simd_float4 OXRVisionOS::ToSimdFQuaternion(const XrQuaternionf & InQuaternion)
```

AST · строки 88–96

```
90 Возвращает simd_float4{ InQuaternion.x, InQuaternion.y, InQuaternion.z, InQuaternion.w }
```

<a id="sym-24142"></a>

## OXRVisionOS::ToXrQuaternionf

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSPlatformUtils.h, строка 97 · function

```
XrQuaternionf OXRVisionOS::ToXrQuaternionf(const FQuat & InQuaternion)
```

AST · строки 97–105

```
99 Возвращает XrQuaternionf{ static_cast<float>(InQuaternion.Y), static_cast<float>(InQuaternion.Z), static_cast<float>(-InQuaternion.X), static_cast<float>(-InQuaternion.W) }
```

<a id="sym-24143"></a>

## OXRVisionOS::ToFTransform

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSPlatformUtils.h, строка 113 · function

```
FTransform OXRVisionOS::ToFTransform(const matrix_float4x4 & RawYUpMatrix)
```

AST · строки 113–134

```
116 Объявляет — FMatrix RawYUpFMatrix( FPlane(RawYUpMatrix.columns[0][0], RawYUpMatrix.columns[0][1], RawYUpMatrix.columns[0][2], RawYUpMatrix.columns[0][3]), FPlane(RawYUpMatrix.columns[1][0], RawYUpMatrix.columns[1][1], RawYUpMatrix.columns[1][2], RawYUpMatrix.columns[1][3]), FPlane(RawYUpMatrix.columns[2][0], RawYUpMatrix.columns[2][1], RawYUpMatrix.columns[2][2], RawYUpMatrix.columns[2][3]), FPlane(RawYUpMatrix.columns[3][0], RawYUpMatrix.columns[3][1], RawYUpMatrix.columns[3][2], RawYUpMatrix.columns[3][3]));
124 Вызывает RawYUpFMatrix.RemoveScaling(UE_KINDA_SMALL_NUMBER / 100.0f)
127 Объявляет — FVector Translation = FVector( -RawYUpFMatrix.M[3][2], RawYUpFMatrix.M[3][0], RawYUpFMatrix.M[3][1] );
130 Объявляет — FQuat RawRotation( RawYUpFMatrix );
131 Объявляет — FQuat Rotation( -RawRotation.Z, RawRotation.X, RawRotation.Y, -RawRotation.W );
133 Возвращает FTransform( Rotation, Translation )
```

<a id="sym-24144"></a>

## OXRVisionOS::ToFTransform

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSPlatformUtils.h, строка 136 · function

```
FTransform OXRVisionOS::ToFTransform(const TrackerPoseData & InPoseData)
```

AST · строки 136–142

```
138 Возвращает FTransform( ToFQuat(InPoseData.orientation), ToFVector(InPoseData.position) )
```

<a id="sym-24145"></a>

## OXRVisionOS::ToPoseData

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSPlatformUtils.h, строка 143 · function

```
TrackerPoseData OXRVisionOS::ToPoseData(const FTransform & InTransform)
```

AST · строки 143–149

```
145 Объявляет — TrackerPoseData PoseData;
146 Записывает в PoseData.orientation значение ToSimdFQuaternion(InTransform.GetRotation())
147 Записывает в PoseData.position значение ToSimdFVector3(InTransform.GetLocation())
148 Возвращает PoseData
```

<a id="sym-24146"></a>

## OXRVisionOS::ToXrPose

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSPlatformUtils.h, строка 151 · function

```
XrPosef OXRVisionOS::ToXrPose(const TrackerPoseData & InPoseData)
```

AST · строки 151–164

```
153 Объявляет — XrPosef Ret;
154 Записывает в Ret.orientation значение XrQuaternionf{ InPoseData.orientation.x, InPoseData.orientation.y, InPoseData.orientation.z, InPoseData.orientation.w }
159 Записывает в Ret.position значение XrVector3f{ InPoseData.position.x, InPoseData.position.y, InPoseData.position.z }
163 Возвращает Ret
```

<a id="sym-24147"></a>

## OXRVisionOS::ToXrPose

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSPlatformUtils.h, строка 165 · function

```
XrPosef OXRVisionOS::ToXrPose(const simd_float4x4 & RawYUpMatrix)
```

AST · строки 165–192

```
168 Объявляет — FMatrix RawYUpFMatrix( FPlane(RawYUpMatrix.columns[0][0], RawYUpMatrix.columns[0][1], RawYUpMatrix.columns[0][2], RawYUpMatrix.columns[0][3]), FPlane(RawYUpMatrix.columns[1][0], RawYUpMatrix.columns[1][1], RawYUpMatrix.columns[1][2], RawYUpMatrix.columns[1][3]), FPlane(RawYUpMatrix.columns[2][0], RawYUpMatrix.columns[2][1], RawYUpMatrix.columns[2][2], RawYUpMatrix.columns[2][3]), FPlane(RawYUpMatrix.columns[3][0], RawYUpMatrix.columns[3][1], RawYUpMatrix.columns[3][2], RawYUpMatrix.columns[3][3]));
176 Вызывает RawYUpFMatrix.RemoveScaling(UE_KINDA_SMALL_NUMBER / 100.0f)
179 Объявляет — const FQuat RawRotation( RawYUpFMatrix );
181 Объявляет — XrPosef Ret;
182 Записывает в Ret.orientation.x значение RawRotation.X
183 Записывает в Ret.orientation.y значение RawRotation.Y
184 Записывает в Ret.orientation.z значение RawRotation.Z
185 Записывает в Ret.orientation.w значение RawRotation.W
187 Записывает в Ret.position.x значение RawYUpMatrix.columns[3][0]
188 Записывает в Ret.position.y значение RawYUpMatrix.columns[3][1]
189 Записывает в Ret.position.z значение RawYUpMatrix.columns[3][2]
191 Возвращает Ret
```

<a id="sym-24148"></a>

## OXRVisionOS::ToXrPose

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSPlatformUtils.h, строка 193 · function

```
XrPosef OXRVisionOS::ToXrPose(const FTransform & InTransform)
```

AST · строки 193–199

```
195 Объявляет — XrPosef Ret;
196 Записывает в Ret.orientation значение ToXrQuaternionf(InTransform.GetRotation())
197 Записывает в Ret.position значение ToXrVector3f(InTransform.GetLocation())
198 Возвращает Ret
```

<a id="sym-24149"></a>

## OXRVisionOS::ToXrSpaceLocationFlags

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSPlatformUtils.h, строка 201 · function

```
XrSpaceLocationFlags OXRVisionOS::ToXrSpaceLocationFlags(TrackerResultData & InResultData)
```

AST · строки 201–214

```
204 Объявляет — XrSpaceLocationFlags OutLocationFlags = 0;
205 Обновляет OutLocationFlags операцией |= с XR_SPACE_LOCATION_POSITION_VALID_BIT
209 Обновляет OutLocationFlags операцией |= с XR_SPACE_LOCATION_ORIENTATION_VALID_BIT
213 Возвращает OutLocationFlags
```

<a id="sym-24150"></a>

## OXRVisionOS::ToXrSpaceVelocityFlags

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSPlatformUtils.h, строка 216 · function

```
XrSpaceVelocityFlags OXRVisionOS::ToXrSpaceVelocityFlags(TrackerResultData & InResultData)
```

AST · строки 216–225

```
219 Объявляет — XrSpaceVelocityFlags OutFlags = 0;
224 Возвращает OutFlags
```

<a id="sym-24151"></a>

## OXRVisionOS::APITimeToXrTime

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSPlatformUtils.h, строка 229 · function

```
XrTime OXRVisionOS::APITimeToXrTime(CFTimeInterval TimeInterval)
```

AST · строки 229–232

```
231 Возвращает (XrTime)(TimeInterval * 1000000000.0)
```

<a id="sym-24152"></a>

## OXRVisionOS::XrTimeToAPITime

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSPlatformUtils.h, строка 234 · function

```
CFTimeInterval OXRVisionOS::XrTimeToAPITime(XrTime xrTime)
```

AST · строки 234–237

```
236 Возвращает xrTime / 1000000000.0
```

<a id="sym-24153"></a>

## FOXRVisionOSSession::Create

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.cpp, строка 58 · function

```
XrResult FOXRVisionOSSession::Create(TSharedPtr<FOXRVisionOSSession,ESPMode::ThreadSafe> & OutSession,const XrSessionCreateInfo * createInfo,FOXRVisionOSInstance * Instance)
```

AST · строки 58–83

```
60 Если (createInfo == nullptr || Instance == nullptr)
62   Возвращает XrResult::XR_ERROR_VALIDATION_FAILURE
65 Если (createInfo->type != XR_TYPE_SESSION_CREATE_INFO)
67   Возвращает XrResult::XR_ERROR_VALIDATION_FAILURE
70 Объявляет — const XrGraphicsBindingOXRVisionOSEPIC* GraphicsBinding = OpenXR::FindChainedStructByType<XrGraphicsBindingOXRVisionOSEPIC>(createInfo->next, (XrStructureType)XR_TYPE_GRAPHICS_BINDING_OXRVISIONOS_EPIC);
71 Если (GraphicsBinding)
76 Записывает в OutSession значение MakeShared<FOXRVisionOSSession, ESPMode::ThreadSafe>(createInfo, Instance)
77 Если (OutSession->bCreateFailed)
79   Записывает в OutSession значение nullptr
80   Возвращает XrResult::XR_ERROR_RUNTIME_FAILURE
82 Возвращает XrResult::XR_SUCCESS
```

<a id="sym-24154"></a>

## FOXRVisionOSSession::FOXRVisionOSSession

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.cpp, строка 86 · function

```
FOXRVisionOSSession::FOXRVisionOSSession(const XrSessionCreateInfo * createInfo,FOXRVisionOSInstance * InInstance)
```

AST · строки 86–123

```
88 Записывает в Instance значение InInstance
90 Если (FOXRVisionOSTracker::Create(Tracker, Instance->IsExtensionEnabled(XR_EXT_EYE_GAZE_INTERACTION_EXTENSION_NAME)) == false)
92   Вызывает UE_LOGF(LogOXRVisionOS, Warning, "FOXRVisionOSTracker::Create failed.  See logging above.")
93   Записывает в bCreateFailed значение true
94   Завершает вызов без значения
104 Объявляет — const UOXRVisionOSRuntimeSettings* Settings = GetDefault<UOXRVisionOSRuntimeSettings>();
105 Записывает в AimPoseAdjustment значение FQuat(Settings->OXRVisionOSAimPoseAdjustment)
106 Записывает в GripPoseAdjustment значение FQuat(Settings->OXRVisionOSGripPoseAdjustment)
107 Записывает в GripSurfacePoseAdjustment значение FQuat(Settings->OXRVisionOSGripSurfacePoseAdjustment)
109 Операция — static_assert(OXRVisionOSSessionHelpers::ELayerIndex::Num <= OXRVisionOSSessionHelpers::MaxOXRVisionOSLayers);
111 Записывает в RenderBridge значение FOXRVisionOS::Get()->GetRenderBridge()
112 Вызывает check(RenderBridge != nullptr)
114 Записывает в ARKitSession значение ar_session_create()
116 Записывает в XrWaitFrameEvent значение FPlatformProcess::GetSynchEventFromPool(false)
117 Вызывает XrWaitFrameEvent->Trigger()
119 Вызывает SetSessionState(XR_SESSION_STATE_IDLE)
122 Записывает в OnWorldTickStartDelegateHandle значение FWorldDelegates::OnWorldTickStart.AddRaw(this, &FOXRVisionOSSession::OnWorldTickStart)
```

<a id="sym-24155"></a>

## FOXRVisionOSSession::OnWorldTickStart

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.cpp, строка 125 · function

```
void FOXRVisionOSSession::OnWorldTickStart(UWorld * World,ELevelTick TickType,float DeltaTime)
```

AST · строки 125–161

```
127 Если (SessionState == XR_SESSION_STATE_IDLE)
129   Объявляет — FScopeLock Lock(&CpLayerMutex);
130   Выбор ветви — switch (cp_layer_renderer_get_state(OXRVisionOS::GetSwiftLayerRenderer()))
132     Ветка cp_layer_renderer_state_paused
136       Вызывает UE_LOGF(LogOXRVisionOS, Warning, "FOXRVisionOSSession cp_layer_renderer_get_state is paused.  Waiting in XR_SESSION_STATE_IDLE.")
137       Выходит из ближайшего цикла или switch — break;
139     Ветка cp_layer_renderer_state_running
140       Вызывает UE_LOGF(LogOXRVisionOS, Warning, "FOXRVisionOSSession cp_layer_renderer_get_state is running. Going to XR_SESSION_STATE_READY")
142       Вызывает SetSessionState(XR_SESSION_STATE_READY)
143       Выходит из ближайшего цикла или switch — break;
145     Ветка cp_layer_renderer_state_invalidated
147       Вызывает UE_LOGF(LogOXRVisionOS, Warning, "FOXRVisionOSSession cp_layer_renderer_get_state is cp_layer_renderer_state_invalidated.  Ending session.")
148       Вызывает EndSessionInternal()
149       Выходит из ближайшего цикла или switch — break;
151     Ветка default
152       Вызывает check(false)
157 Если (SessionState != XR_SESSION_STATE_IDLE)
159   Вызывает FWorldDelegates::OnWorldTickStart.Remove(OnWorldTickStartDelegateHandle)
```

<a id="sym-24156"></a>

## FOXRVisionOSSession::~FOXRVisionOSSession

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.cpp, строка 163 · function

```
FOXRVisionOSSession::~FOXRVisionOSSession()
```

AST · строки 163–209

```
165 Вызывает FWorldDelegates::OnWorldTickStart.Remove(OnWorldTickStartDelegateHandle)
168 Если (IsSessionRunning())
170   Вызывает EndSessionInternal()
173 Записывает в Controllers значение nullptr
174 Записывает в Tracker значение nullptr
176 Вызывает FPlatformProcess::ReturnSynchEventToPool(XrWaitFrameEvent)
177 Записывает в XrWaitFrameEvent значение nullptr
179 Если (bCreateFailed)
181   Вызывает UE_LOGF(LogOXRVisionOS, Warning, "Destructing FOXRVisionOSSession because session create failed.  You may see more warnings as api shutdown calls fail, depending on how the create failed.")
190 Вызывает ENQUEUE_RENDER_COMMAND(FlipToBlank)([this](FRHICommandListImmediate& RHICmdList) { // Flip to blank and drain the GPU RHICmdList.EnqueueLambda([this](FRHICommandListImmediate& RHICmdList) { //TODO //MetalRHIOXRVisionOS::SetFlipToBlankAndFinalize(RHICmdList); //// Wait for all outstanding flips to clear, including our flip to blank. }); // Perform a full flush RHICmdList.ImmediateFlush(EImmediateFlushType::FlushRHIThreadFlushResources); RHICmdList.SubmitAndBlockUntilGPUIdle(); })
207 Вызывает FlushRenderingCommands()
```

<a id="sym-24157"></a>

## FOXRVisionOSSession::~FOXRVisionOSSession::__anonfdce7c320102

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.cpp, строка 191 · function

```
FOXRVisionOSSession::~FOXRVisionOSSession::__anonfdce7c320102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 191–205

```
190 Захват лямбды — [this]
193 Вызывает RHICmdList.EnqueueLambda([this](FRHICommandListImmediate& RHICmdList) { //TODO //MetalRHIOXRVisionOS::SetFlipToBlankAndFinalize(RHICmdList); //// Wait for all outstanding flips to clear, including our flip to blank. })
202 Вызывает RHICmdList.ImmediateFlush(EImmediateFlushType::FlushRHIThreadFlushResources)
204 Вызывает RHICmdList.SubmitAndBlockUntilGPUIdle()
```

<a id="sym-24158"></a>

## FOXRVisionOSSession::~FOXRVisionOSSession::__anonfdce7c320102::__anonfdce7c320202

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.cpp, строка 194 · function

```
FOXRVisionOSSession::~FOXRVisionOSSession::__anonfdce7c320102::__anonfdce7c320202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 194–199

```
193 Захват лямбды — [this]
194 Пустое тело функции.
```

<a id="sym-24159"></a>

## FOXRVisionOSSession::XrDestroySession

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.cpp, строка 211 · function

```
XrResult FOXRVisionOSSession::XrDestroySession()
```

Возвращает результат Instance->DestroySession без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 211–215

```
214 Возвращает Instance->DestroySession()
```

<a id="sym-24160"></a>

## FOXRVisionOSSession::XrEnumerateReferenceSpaces

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.cpp, строка 217 · function

```
XrResult FOXRVisionOSSession::XrEnumerateReferenceSpaces(uint32_t SpaceCapacityInput,uint32_t * SpaceCountOutput,XrReferenceSpaceType * OutSpaces)
```

AST · строки 217–247

```
222 Если (SpaceCountOutput == nullptr)
224   Возвращает XrResult::XR_ERROR_VALIDATION_FAILURE
226 Если (SpaceCapacityInput != 0 && OutSpaces == nullptr)
228   Возвращает XrResult::XR_ERROR_VALIDATION_FAILURE
231 Объявляет — const int NumSupportedSpaceTypes = 3;
233 Записывает в *SpaceCountOutput значение NumSupportedSpaceTypes
234 Если (SpaceCapacityInput != 0)
236   Если (SpaceCapacityInput < *SpaceCountOutput)
238     Возвращает XrResult::XR_ERROR_SIZE_INSUFFICIENT
241   Записывает в OutSpaces[0] значение XR_REFERENCE_SPACE_TYPE_VIEW
242   Записывает в OutSpaces[1] значение XR_REFERENCE_SPACE_TYPE_LOCAL
243   Записывает в OutSpaces[2] значение XR_REFERENCE_SPACE_TYPE_LOCAL_FLOOR
246 Возвращает XrResult::XR_SUCCESS
```

<a id="sym-24161"></a>

## FOXRVisionOSSession::XrCreateReferenceSpace

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.cpp, строка 249 · function

```
XrResult FOXRVisionOSSession::XrCreateReferenceSpace(const XrReferenceSpaceCreateInfo * CreateInfo,XrSpace * Space)
```

AST · строки 249–267

```
253 Если (!CreateInfo || CreateInfo->type != XR_TYPE_REFERENCE_SPACE_CREATE_INFO)
255   Возвращает XrResult::XR_ERROR_VALIDATION_FAILURE
258 Объявляет — TSharedPtr<FOXRVisionOSSpace, ESPMode::ThreadSafe> NewSpace = nullptr;
259 Объявляет — XrResult Ret = FOXRVisionOSSpace::CreateReferenceSpace(NewSpace, CreateInfo, this);
260 Если (Ret == XrResult::XR_SUCCESS)
262   Вызывает Spaces.Add(NewSpace)
263   Записывает в *Space значение (XrSpace)NewSpace.Get()
266 Возвращает Ret
```

<a id="sym-24162"></a>

## FOXRVisionOSSession::XrGetReferenceSpaceBoundsRect

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.cpp, строка 269 · function

```
XrResult FOXRVisionOSSession::XrGetReferenceSpaceBoundsRect(XrReferenceSpaceType ReferenceSpaceType,XrExtent2Df * Bounds)
```

AST · строки 269–293

```
273 Если (!Bounds)
275   Возвращает XrResult::XR_ERROR_VALIDATION_FAILURE
278 Если (ReferenceSpaceType != XR_REFERENCE_SPACE_TYPE_STAGE)
280   Вызывает UE_LOGF(LogOXRVisionOS, Log, "XrGetReferenceSpaceBoundsRect called with an reference space type that does not support it")
281   Записывает в Bounds->width значение 0.0f
282   Записывает в Bounds->height значение 0.0f
283   Возвращает XR_SPACE_BOUNDS_UNAVAILABLE
288 Возвращает XR_SPACE_BOUNDS_UNAVAILABLE
```

<a id="sym-24163"></a>

## FOXRVisionOSSession::XrCreateActionSpace

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.cpp, строка 295 · function

```
XrResult FOXRVisionOSSession::XrCreateActionSpace(const XrActionSpaceCreateInfo * CreateInfo,XrSpace * Space)
```

AST · строки 295–312

```
299 Если (!CreateInfo || CreateInfo->type != XR_TYPE_ACTION_SPACE_CREATE_INFO || !Space)
301   Возвращает XrResult::XR_ERROR_VALIDATION_FAILURE
304 Объявляет — TSharedPtr<FOXRVisionOSSpace, ESPMode::ThreadSafe> NewSpace = nullptr;
305 Объявляет — XrResult Ret = FOXRVisionOSSpace::CreateActionSpace(NewSpace, CreateInfo, this);
306 Если (Ret == XrResult::XR_SUCCESS)
308   Вызывает Spaces.Add(NewSpace)
309   Записывает в *Space значение (XrSpace)NewSpace.Get()
311 Возвращает Ret
```

<a id="sym-24164"></a>

## FOXRVisionOSSession::ToFOXRVisionOSSpace

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.cpp, строка 314 · function

```
const FOXRVisionOSSpace * FOXRVisionOSSession::ToFOXRVisionOSSpace(const XrSpace & Space)
```

AST · строки 314–324

```
317 Объявляет — uint32 ArrayIndex = Spaces.IndexOfByPredicate([Space](const TSharedPtr<FOXRVisionOSSpace, ESPMode::ThreadSafe>& Data) { return (Data.Get() == (FOXRVisionOSSpace*)Space); });
318 Если (ArrayIndex == INDEX_NONE)
320   Возвращает nullptr
323 Возвращает (FOXRVisionOSSpace*)Space
```

<a id="sym-24165"></a>

## FOXRVisionOSSession::ToFOXRVisionOSSpace::__anonfdce7c320302

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.cpp, строка 317 · function

```
FOXRVisionOSSession::ToFOXRVisionOSSpace::__anonfdce7c320302(const TSharedPtr<FOXRVisionOSSpace, ESPMode::ThreadSafe>& Data)
```

Лямбда AST · строки 317–317

```
317 Захват лямбды — [Space]
317 Возвращает (Data.Get() == (FOXRVisionOSSpace*)Space)
```

<a id="sym-24166"></a>

## FOXRVisionOSSession::DestroySpace

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.cpp, строка 326 · function

```
XrResult FOXRVisionOSSession::DestroySpace(FOXRVisionOSSpace * Space)
```

AST · строки 326–338

```
328 Объявляет — uint32 ArrayIndex = Spaces.IndexOfByPredicate([Space](const TSharedPtr<FOXRVisionOSSpace, ESPMode::ThreadSafe>& Data) { return (Data.Get() == Space); });
330 Если (ArrayIndex == INDEX_NONE)
332   Возвращает XrResult::XR_ERROR_HANDLE_INVALID
335 Вызывает Spaces.RemoveAtSwap(ArrayIndex)
337 Возвращает XrResult::XR_SUCCESS
```

<a id="sym-24167"></a>

## FOXRVisionOSSession::DestroySpace::__anonfdce7c320402

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.cpp, строка 328 · function

```
FOXRVisionOSSession::DestroySpace::__anonfdce7c320402(const TSharedPtr<FOXRVisionOSSpace, ESPMode::ThreadSafe>& Data)
```

Лямбда AST · строки 328–328

```
328 Захват лямбды — [Space]
328 Возвращает (Data.Get() == Space)
```

<a id="sym-24168"></a>

## FOXRVisionOSSession::XrEnumerateSwapchainFormats

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.cpp, строка 340 · function

```
XrResult FOXRVisionOSSession::XrEnumerateSwapchainFormats(uint32_t FormatCapacityInput,uint32_t * FormatCountOutput,int64_t * Formats)
```

AST · строки 340–373

```
345 Если (FormatCountOutput == nullptr)
347   Возвращает XrResult::XR_ERROR_VALIDATION_FAILURE
349 Если (FormatCapacityInput != 0 && Formats == nullptr)
351   Возвращает XrResult::XR_ERROR_VALIDATION_FAILURE
354 Объявляет — const int NumSupportedFormats = 4;
356 Записывает в *FormatCountOutput значение NumSupportedFormats
357 Если (FormatCapacityInput != 0)
359   Если (FormatCapacityInput < *FormatCountOutput)
361     Возвращает XrResult::XR_ERROR_SIZE_INSUFFICIENT
365   Записывает в Formats[0] значение PF_B8G8R8A8
366   Записывает в Formats[1] значение PF_FloatRGBA
369   Записывает в Formats[2] значение PF_DepthStencil
370   Записывает в Formats[3] значение PF_R32_FLOAT
372 Возвращает XrResult::XR_SUCCESS
```

<a id="sym-24169"></a>

## FOXRVisionOSSession::XrCreateSwapchain

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.cpp, строка 375 · function

```
XrResult FOXRVisionOSSession::XrCreateSwapchain(const XrSwapchainCreateInfo * CreateInfo,XrSwapchain * Swapchain)
```

AST · строки 375–392

```
379 Если (CreateInfo == nullptr || CreateInfo->type != XR_TYPE_SWAPCHAIN_CREATE_INFO || Swapchain == nullptr)
381   Возвращает XrResult::XR_ERROR_VALIDATION_FAILURE
384 Объявляет — TSharedPtr<FOXRVisionOSSwapchain, ESPMode::ThreadSafe> NewSwapchain = nullptr;
385 Объявляет — XrResult Ret = FOXRVisionOSSwapchain::Create(NewSwapchain, CreateInfo, OXRVisionOSSessionHelpers::OXRVisionOSBackbufferLength, this);
386 Если (Ret == XrResult::XR_SUCCESS)
388   Записывает в *Swapchain значение (XrSwapchain)NewSwapchain.Get()
389   Вызывает Swapchains.Add(NewSwapchain)
391 Возвращает Ret
```

<a id="sym-24170"></a>

## FOXRVisionOSSession::DestroySwapchain

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.cpp, строка 394 · function

```
XrResult FOXRVisionOSSession::DestroySwapchain(FOXRVisionOSSwapchain * Swapchain)
```

AST · строки 394–407

```
397 Объявляет — uint32 ArrayIndex = Swapchains.IndexOfByPredicate([Swapchain](const TSharedPtr<FOXRVisionOSSwapchain, ESPMode::ThreadSafe>& Data) { return (Data.Get() == Swapchain); });
399 Если (ArrayIndex == INDEX_NONE)
401   Возвращает XrResult::XR_ERROR_HANDLE_INVALID
404 Вызывает Swapchains.RemoveAtSwap(ArrayIndex)
406 Возвращает XrResult::XR_SUCCESS
```

<a id="sym-24171"></a>

## FOXRVisionOSSession::DestroySwapchain::__anonfdce7c320502

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.cpp, строка 397 · function

```
FOXRVisionOSSession::DestroySwapchain::__anonfdce7c320502(const TSharedPtr<FOXRVisionOSSwapchain, ESPMode::ThreadSafe>& Data)
```

Лямбда AST · строки 397–397

```
397 Захват лямбды — [Swapchain]
397 Возвращает (Data.Get() == Swapchain)
```

<a id="sym-24172"></a>

## FOXRVisionOSSession::XrAttachSessionActionSets

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.cpp, строка 409 · function

```
XrResult FOXRVisionOSSession::XrAttachSessionActionSets(const XrSessionActionSetsAttachInfo * AttachInfo)
```

AST · строки 409–481

```
412 Если (AttachInfo == nullptr || AttachInfo->type != XR_TYPE_SESSION_ACTION_SETS_ATTACH_INFO)
414   Возвращает XrResult::XR_ERROR_VALIDATION_FAILURE
417 Если (ActionSetsAlreadyAttached)
419   Возвращает XrResult::XR_ERROR_ACTIONSETS_ALREADY_ATTACHED
422 Вызывает UE_LOGF(LogOXRVisionOS, Verbose, "XrAttachSessionActionSets Attaching")
424 Вызывает check(AttachInfo->next == nullptr)
425 Цикл — for (int i = 0; i < AttachInfo->countActionSets; i++)
427   Объявляет — XrActionSet ActionSet = AttachInfo->actionSets[i];
428   Вызывает check(ActionSet != XR_NULL_HANDLE)
429   Объявляет — TSharedPtr<FOXRVisionOSActionSet, ESPMode::ThreadSafe> ActionSetPtr = Instance->GetActionSetSharedPtr(ActionSet);
430   Вызывает ActionSetPtr->Attach(this)
431   Вызывает ActionSets.Add(ActionSetPtr)
435 Объявляет — bool bBoundAnInteractionProfile = false;
436 Перебор — for (auto& InteractionProfilePath : Instance->GetPreferredInteractionProfileBindingList())
438   Объявляет — const FOXRVisionOSInstance::FInteractionProfileBinding* IPB = Instance->GetInteractionProfileBindings().Find(InteractionProfilePath);
440   Если (IPB != nullptr)
442     Вызывает UE_LOGF(LogOXRVisionOS, Verbose, "XrAttachSessionActionSets found interaction profile %ls and will bind inputs using it.", ANSI_TO_TCHAR(Instance->PathToString(IPB->InteractionProfilePath)))
443     Записывает в bBoundAnInteractionProfile значение true
445     Перебор — for (TSharedPtr<FOXRVisionOSActionSet, ESPMode::ThreadSafe>& ActionSet : ActionSets)
448       Перебор — for (TSharedPtr<FOXRVisionOSAction, ESPMode::ThreadSafe> ActionSP : ActionSet->GetActions())
450         Объявляет — FOXRVisionOSAction* Action = ActionSP.Get();
451         Перебор — for (const FOXRVisionOSInstance::FInteractionProfileBinding::FBinding& Binding : IPB->Bindings)
453           Если (Binding.Action == (XrAction)Action)
456             Объявляет — XrPath TopLevelBindingPath = Instance->InputPathToTopLevelPath(Binding.Path);
457             Объявляет — XrPath TopLevelPathInteractionProfile = Instance->TopLevelPathToInteractionProfile(TopLevelBindingPath);
458             Если (InteractionProfilePath == TopLevelPathInteractionProfile)
460               Вызывает UE_LOGF(LogOXRVisionOS, Verbose, "  Binding %ls to %ls", ANSI_TO_TCHAR(Instance->PathToString(Binding.Path)), OXRVisionOS::OXRVisionOSControllerButtonToTCHAR(Binding.Button))
461               Вызывает Action->BindSource(Binding.Path, Binding.Button)
463             Иначе
465               Вызывает UE_LOGF(LogOXRVisionOS, Verbose, "  NOT binding %ls to %ls because this is not the best interaction profile", ANSI_TO_TCHAR(Instance->PathToString(Binding.Path)), OXRVisionOS::OXRVisionOSControllerButtonToTCHAR(Binding.Button))
474 Если (!bBoundAnInteractionProfile)
476   Вызывает UE_LOGF(LogOXRVisionOS, Warning, "XrAttachSessionActionSets has been called, but no supported interaction profiles were suggested through xrSuggestInteractionProfileBindings!  None of the input actions will function.")
479 Записывает в ActionSetsAlreadyAttached значение true
480 Возвращает XrResult::XR_SUCCESS
```

<a id="sym-24173"></a>

## FOXRVisionOSSession::XrGetCurrentInteractionProfile

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.cpp, строка 483 · function

```
XrResult FOXRVisionOSSession::XrGetCurrentInteractionProfile(XrPath TopLevelUserPath,XrInteractionProfileState * InteractionProfile)
```

AST · строки 483–495

```
487 Если (ActionSetsAlreadyAttached == false)
489   Возвращает XrResult::XR_ERROR_ACTIONSET_NOT_ATTACHED
492 Записывает в InteractionProfile->interactionProfile значение Instance->GetCurrentInteractionProfile(TopLevelUserPath)
494 Возвращает XrResult::XR_SUCCESS
```

<a id="sym-24174"></a>

## FOXRVisionOSSession::XrGetActionStateBoolean

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.cpp, строка 497 · function

```
XrResult FOXRVisionOSSession::XrGetActionStateBoolean(const XrActionStateGetInfo * GetInfo,XrActionStateBoolean * State)
```

AST · строки 497–510

```
501 Объявляет — const FOXRVisionOSAction* Action = (const FOXRVisionOSAction*)GetInfo->action;
502 Если (Action)
504   Возвращает Action->GetActionStateBoolean(GetInfo->subactionPath, *State)
506 Иначе
508   Возвращает XR_ERROR_HANDLE_INVALID
```

<a id="sym-24175"></a>

## FOXRVisionOSSession::XrGetActionStateFloat

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.cpp, строка 512 · function

```
XrResult FOXRVisionOSSession::XrGetActionStateFloat(const XrActionStateGetInfo * GetInfo,XrActionStateFloat * State)
```

AST · строки 512–525

```
516 Объявляет — const FOXRVisionOSAction* Action = (const FOXRVisionOSAction*)GetInfo->action;
517 Если (Action)
519   Возвращает Action->GetActionStateFloat(GetInfo->subactionPath, *State)
521 Иначе
523   Возвращает XR_ERROR_HANDLE_INVALID
```

<a id="sym-24176"></a>

## FOXRVisionOSSession::XrGetActionStateVector2f

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.cpp, строка 527 · function

```
XrResult FOXRVisionOSSession::XrGetActionStateVector2f(const XrActionStateGetInfo * GetInfo,XrActionStateVector2f * State)
```

AST · строки 527–540

```
531 Объявляет — const FOXRVisionOSAction* Action = (const FOXRVisionOSAction*)GetInfo->action;
532 Если (Action)
534   Возвращает Action->GetActionStateVector2f(GetInfo->subactionPath, *State)
536 Иначе
538   Возвращает XR_ERROR_HANDLE_INVALID
```

<a id="sym-24177"></a>

## FOXRVisionOSSession::XrGetActionStatePose

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.cpp, строка 542 · function

```
XrResult FOXRVisionOSSession::XrGetActionStatePose(const XrActionStateGetInfo * GetInfo,XrActionStatePose * State)
```

AST · строки 542–555

```
546 Объявляет — const FOXRVisionOSAction* Action = (const FOXRVisionOSAction*)GetInfo->action;
547 Если (Action)
549   Возвращает Action->GetActionStatePose(GetInfo->subactionPath, *State)
551 Иначе
553   Возвращает XR_ERROR_HANDLE_INVALID
```

<a id="sym-24178"></a>

## FOXRVisionOSSession::XrSyncActions

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.cpp, строка 557 · function

```
XrResult FOXRVisionOSSession::XrSyncActions(const XrActionsSyncInfo * SyncInfo)
```

AST · строки 557–602

```
560 Вызывает check(SyncInfo)
564 Если (SessionState != XR_SESSION_STATE_FOCUSED)
566   Возвращает XrResult::XR_SESSION_NOT_FOCUSED
571 Объявляет — const FPipelinedFrameState& PipelinedFrameState = GetPipelinedFrameStateForThread();
572 Вызывает Tracker->SyncActions(PipelinedFrameState.FrameCounter, PipelinedFrameState.PredictedDisplayTime)
575 Перебор — for (TSharedPtr<FOXRVisionOSActionSet, ESPMode::ThreadSafe>& ActionSet : ActionSets)
577   Вызывает ActionSet->ClearActive()
581 Цикл — for (int32 i = 0; i < SyncInfo->countActiveActionSets; i++)
583   Объявляет — XrActiveActionSet ActiveXRActionSet = SyncInfo->activeActionSets[i];
584   Объявляет — FOXRVisionOSActionSet& ActiveActionSet = *((FOXRVisionOSActionSet*)ActiveXRActionSet.actionSet);
585   Вызывает ActiveActionSet.SetActive(ActiveXRActionSet.subactionPath)
599 Вызывает SyncHandTracking()
601 Возвращает XR_SUCCESS
```

<a id="sym-24179"></a>

## FOXRVisionOSSession::XrEnumerateBoundSourcesForAction

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.cpp, строка 604 · function

```
XrResult FOXRVisionOSSession::XrEnumerateBoundSourcesForAction(const XrBoundSourcesForActionEnumerateInfo * EnumerateInfo,uint32_t SourceCapacityInput,uint32_t * SourceCountOutput,XrPath * OutSources)
```

AST · строки 604–642

```
610 Если (SourceCountOutput == nullptr)
612   Возвращает XrResult::XR_ERROR_VALIDATION_FAILURE
614 Если (SourceCapacityInput != 0 && OutSources == nullptr)
616   Возвращает XrResult::XR_ERROR_VALIDATION_FAILURE
619 Если (EnumerateInfo == nullptr || EnumerateInfo->action == XR_NULL_HANDLE)
621   Возвращает XrResult::XR_ERROR_VALIDATION_FAILURE
624 Объявляет — FOXRVisionOSAction* Action = (FOXRVisionOSAction*)EnumerateInfo->action;
625 Объявляет — const TArray<XrPath>& Sources = Action->GetBoundSources();
627 Объявляет — const int Num = Sources.Num();
628 Записывает в *SourceCountOutput значение Num
629 Если (SourceCapacityInput != 0)
631   Если (SourceCapacityInput < *SourceCountOutput)
633     Возвращает XrResult::XR_ERROR_SIZE_INSUFFICIENT
636   Цикл — for (int32 i = 0; i < Num; ++i)
638     Записывает в OutSources[i] значение Sources[i]
641 Возвращает XrResult::XR_SUCCESS
```

<a id="sym-24180"></a>

## FOXRVisionOSSession::XrApplyHapticFeedback

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.cpp, строка 644 · function

```
XrResult FOXRVisionOSSession::XrApplyHapticFeedback(const XrHapticActionInfo * HapticActionInfo,const XrHapticBaseHeader * HapticFeedback)
```

AST · строки 644–655

```
648 Если (SessionState != XR_SESSION_STATE_FOCUSED)
650   Возвращает XrResult::XR_SESSION_NOT_FOCUSED
653 Вызывает UE_LOGF(LogOXRVisionOS, Warning, "FOXRVisionOSSession XrApplyHapticFeedback returning XR_ERROR_PATH_UNSUPPORTED for path because there are no supported haptic paths on this platform.")
654 Возвращает XrResult::XR_ERROR_PATH_UNSUPPORTED
```

<a id="sym-24181"></a>

## FOXRVisionOSSession::XrStopHapticFeedback

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.cpp, строка 657 · function

```
XrResult FOXRVisionOSSession::XrStopHapticFeedback(const XrHapticActionInfo * HapticActionInfo)
```

AST · строки 657–667

```
660 Если (SessionState != XR_SESSION_STATE_FOCUSED)
662   Возвращает XrResult::XR_SESSION_NOT_FOCUSED
665 Вызывает UE_LOGF(LogOXRVisionOS, Warning, "FOXRVisionOSSession XrApplyHapticFeedback returning XR_ERROR_PATH_UNSUPPORTED for path because there are no supported haptic paths on this platform.")
666 Возвращает XrResult::XR_ERROR_PATH_UNSUPPORTED
```

<a id="sym-24182"></a>

## FOXRVisionOSSession::XrBeginSession

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.cpp, строка 669 · function

```
XrResult FOXRVisionOSSession::XrBeginSession(const XrSessionBeginInfo * BeginInfo)
```

AST · строки 669–753

```
672 Если (BeginInfo == nullptr || BeginInfo->type != XR_TYPE_SESSION_BEGIN_INFO)
674   Возвращает XrResult::XR_ERROR_VALIDATION_FAILURE
677 Если (SessionState == XrSessionState::XR_SESSION_STATE_UNKNOWN || SessionState == XrSessionState::XR_SESSION_STATE_IDLE)
679   Возвращает XrResult::XR_ERROR_SESSION_NOT_READY
682 Если (IsSessionRunning())
684   Возвращает XrResult::XR_ERROR_SESSION_RUNNING
687 Если (BeginInfo->primaryViewConfigurationType != XrViewConfigurationType::XR_VIEW_CONFIGURATION_TYPE_PRIMARY_STEREO)
689   Возвращает XrResult::XR_ERROR_VIEW_CONFIGURATION_TYPE_UNSUPPORTED
692 Записывает в VOSLayerRenderer значение OXRVisionOS::GetSwiftLayerRenderer()
695 Объявляет — ar_world_tracking_configuration_t ArKitWorldTrackingConfiguration = ar_world_tracking_configuration_create();
696 Записывает в ARKitWorldTrackingProvider значение ar_world_tracking_provider_create(ArKitWorldTrackingConfiguration)
699 Вызывает BeginHandTracking()
700 Объявляет — ar_hand_tracking_configuration_t ArKitHandTrackingConfiguration = ar_hand_tracking_configuration_create();
701 Записывает в ARKitHandTrackingProvider значение ar_hand_tracking_provider_create(ArKitHandTrackingConfiguration)
704 Объявляет — ar_data_providers_t ARKitDataProviders = ar_data_providers_create();
706 Вызывает ar_data_providers_add_data_provider(ARKitDataProviders, ARKitWorldTrackingProvider)
707 Вызывает ar_data_providers_add_data_provider(ARKitDataProviders, ARKitHandTrackingProvider)
710 Вызывает ar_session_run(ARKitSession, ARKitDataProviders)
720 Если (Tracker->RegisterDevice(TrackerDeviceType::DEVICE_VR_HMD, HMDHandle) == false)
722   Вызывает UE_LOGF(LogOXRVisionOS, Error, "Tracker->RegisterDevice failed.  Bug.")
723   Возвращает XrResult::XR_ERROR_RUNTIME_FAILURE
728 Записывает в LocateViewInfoBuffer[0].NumViews значение OXRVisionOS::GetSwiftNumViewports()
729 Записывает в LocateViewInfoBuffer[0].ViewTransforms[0] значение matrix_identity_float4x4
730 Записывает в LocateViewInfoBuffer[0].ViewTransforms[1] значение matrix_identity_float4x4
731 Объявляет — simd_float4x4 ViewTransforms[2];
732 Объявляет — const float HalfFov = 2.19686294f / 2.f;
733 Записывает в LocateViewInfoBuffer[0].HmdFovs[0].angleLeft значение -HalfFov - 0.1f
734 Записывает в LocateViewInfoBuffer[0].HmdFovs[0].angleRight значение HalfFov - 0.1f
735 Записывает в LocateViewInfoBuffer[0].HmdFovs[0].angleUp значение HalfFov
736 Записывает в LocateViewInfoBuffer[0].HmdFovs[0].angleDown значение -HalfFov
737 Записывает в LocateViewInfoBuffer[0].HmdFovs[1].angleLeft значение -HalfFov + 0.1f
738 Записывает в LocateViewInfoBuffer[0].HmdFovs[1].angleRight значение HalfFov + 0.1f
739 Записывает в LocateViewInfoBuffer[0].HmdFovs[1].angleUp значение HalfFov
740 Записывает в LocateViewInfoBuffer[0].HmdFovs[1].angleDown значение HalfFov
741 Записывает в LocateViewInfoBuffer[0].HmdFovs[1] значение LocateViewInfoBuffer[0].HmdFovs[0]
742 Записывает в LocateViewInfoBuffer[1] значение LocateViewInfoBuffer[0]
743 Записывает в LocateViewInfoBuffer[2] значение LocateViewInfoBuffer[0]
745 Записывает в bIsRunning значение true
746 Записывает в PipelinedFrameStateGame.bSynchronizing значение true
747 Записывает в PipelinedFrameStateRendering.bSynchronizing значение true
748 Записывает в PipelinedFrameStateRHI.bSynchronizing значение true
752 Возвращает XrResult::XR_SUCCESS
```

<a id="sym-24183"></a>

## FOXRVisionOSSession::XrEndSession

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.cpp, строка 755 · function

```
XrResult FOXRVisionOSSession::XrEndSession()
```

AST · строки 755–774

```
757 Если (!IsSessionRunning())
759   Возвращает XrResult::XR_ERROR_SESSION_NOT_RUNNING
762 Если (SessionState != XrSessionState::XR_SESSION_STATE_STOPPING)
764   Возвращает XrResult::XR_ERROR_SESSION_NOT_STOPPING
767 Вызывает EndSessionInternal()
769 Вызывает SetSessionState(XrSessionState::XR_SESSION_STATE_IDLE)
771 Записывает в OnWorldTickStartDelegateHandle значение FWorldDelegates::OnWorldTickStart.AddRaw(this, &FOXRVisionOSSession::OnWorldTickStart)
773 Возвращает XrResult::XR_SUCCESS
```

<a id="sym-24184"></a>

## FOXRVisionOSSession::EndSessionInternal

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.cpp, строка 776 · function

```
void FOXRVisionOSSession::EndSessionInternal()
```

AST · строки 776–793

```
778 Вызывает UE_LOGF(LogOXRVisionOS, Warning, "FOXRVisionOSSession::EndSessionInternal()")
782 Вызывает Tracker->UnregisterDevice(HMDHandle)
784 Записывает в HMDHandle значение INVALID_DEVICE_HANDLE
786 Если (bExitRequested)
788   Вызывает SetSessionState(XrSessionState::XR_SESSION_STATE_EXITING)
791 Записывает в bExitRequested значение false
792 Записывает в bIsRunning значение false
```

<a id="sym-24185"></a>

## FOXRVisionOSSession::XrRequestExitSession

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.cpp, строка 795 · function

```
XrResult FOXRVisionOSSession::XrRequestExitSession()
```

AST · строки 795–805

```
797 Если (!IsSessionRunning())
799   Возвращает XrResult::XR_ERROR_SESSION_NOT_RUNNING
802 Вызывает SetSessionState(XrSessionState::XR_SESSION_STATE_STOPPING)
803 Записывает в bExitRequested значение true
804 Возвращает XrResult::XR_SUCCESS
```

<a id="sym-24186"></a>

## FOXRVisionOSSession::XrWaitFrame

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.cpp, строка 808 · function

```
XrResult FOXRVisionOSSession::XrWaitFrame(const XrFrameWaitInfo * frameWaitInfo,XrFrameState * frameState)
```

AST · строки 808–979

```
814 Вызывает SCOPED_NAMED_EVENT_TEXT("FOXRVisionOSSession::XrWaitFrame", FColor::Turquoise)
817 Если (frameWaitInfo != nullptr && frameWaitInfo->type != XR_TYPE_FRAME_WAIT_INFO)
819   Возвращает XrResult::XR_ERROR_VALIDATION_FAILURE
822 Если (frameState == nullptr || frameState->type != XR_TYPE_FRAME_STATE)
824   Возвращает XrResult::XR_ERROR_VALIDATION_FAILURE
827 Если (!IsSessionRunning())
829   Вызывает UE_LOGF(LogOXRVisionOS, Log, "FOXRVisionOSSession XrWaitFrame XR_ERROR_SESSION_NOT_RUNNING")
830   Возвращает XrResult::XR_ERROR_SESSION_NOT_RUNNING
835 Вызывает SCOPED_NAMED_EVENT_TEXT("FOXRVisionOSSession::XrWaitFrame XrWaitFrameEvent->Wait()", FColor::Turquoise)
836 Вызывает UE_LOGF(LogOXRVisionOS, Verbose, "XrWaitFrameEvent->Wait() Started   FC will be %i", SessionFrameCounter)
837 Вызывает XrWaitFrameEvent->Wait()
840 Объявляет — XrResult SuccessfulReturnValue = XrResult::XR_SUCCESS;
841 Объявляет — bool bSetSyncronizedThisFrame = false;
843 Объявляет — FScopeLock Lock(&CpLayerMutex);
844 Выбор ветви — switch (cp_layer_renderer_get_state(OXRVisionOS::GetSwiftLayerRenderer()))
846   Ветка cp_layer_renderer_state_paused
855     Вызывает UE_LOGF(LogOXRVisionOS, Log, "FOXRVisionOSSession XrWaitFrame cp_layer_renderer_get_state returned cp_layer_renderer_state_paused.  Transitioning to XR_SESSION_STATE_SYNCHRONIZED, shouldRender will be false.")
856     Если (GetSessionState() != XrSessionState::XR_SESSION_STATE_SYNCHRONIZED)
858       Вызывает SetSessionState(XrSessionState::XR_SESSION_STATE_SYNCHRONIZED)
860     Записывает в PipelinedFrameStateGame.bSynchronizing значение true
861     Записывает в bSetSyncronizedThisFrame значение true
862     Выходит из ближайшего цикла или switch — break;
864   Ветка cp_layer_renderer_state_running
865     Выходит из ближайшего цикла или switch — break;
867   Ветка cp_layer_renderer_state_invalidated
869     Вызывает UE_LOGF(LogOXRVisionOS, Log, "FOXRVisionOSSession XrWaitFrame LayerRendererState == cp_layer_renderer_state_invalidated.  SetSessionState to XR_SESSION_STATE_LOSS_PENDING.")
870     Вызывает SetSessionState(XrSessionState::XR_SESSION_STATE_LOSS_PENDING)
871     Записывает в SuccessfulReturnValue значение XrResult::XR_SESSION_LOSS_PENDING
872     Записывает в PipelinedFrameStateGame.bSessionLost значение true
873     Выходит из ближайшего цикла или switch — break;
874   Ветка default
875     Вызывает check(false)
879 Если (GetSessionState() == XrSessionState::XR_SESSION_STATE_READY)
881   Вызывает SetSessionState(XrSessionState::XR_SESSION_STATE_SYNCHRONIZED)
884 Если (GetSessionState() == XrSessionState::XR_SESSION_STATE_SYNCHRONIZED && !bSetSyncronizedThisFrame)
886   Вызывает SetSessionState(XrSessionState::XR_SESSION_STATE_VISIBLE)
887   Вызывает SetSessionState(XrSessionState::XR_SESSION_STATE_FOCUSED)
889   Обновляет SessionFrameCounter операцией += с OXRVisionOSSessionHelpers::OXRVisionOSBackbufferLength
890   Записывает в PipelinedFrameStateGame.bSynchronizing значение false
893 Записывает в PipelinedFrameStateGame.FrameCounter значение SessionFrameCounter++
895 Операция — PipelinedFrameStateGame.RenderToGameFrameStateIndex++
896 Вызывает UE_LOGF(LogOXRVisionOS, VeryVerbose, "%ls FC_%i XrWaitFrameEvent->Wait() Finished", VOSThreadString(), PipelinedFrameStateGame.FrameCounter)
899 Объявляет — XrTime DisplayPeriod = 6 * 1000000;
900 Записывает в frameState->predictedDisplayPeriod значение DisplayPeriod
902 Вызывает RenderToGameFrameStateRead(PipelinedFrameStateGame)
903 Объявляет — XrTime EarlyPredictionTime = OXRVisionOS::APITimeToXrTime(PipelinedFrameStateGame.PreviousPredictionTime);
904 Обновляет EarlyPredictionTime операцией += с DisplayPeriod
906 Записывает в frameState->predictedDisplayTime значение EarlyPredictionTime
908 Вызывает UE_LOGF(LogOXRVisionOS, VeryVerbose, "%ls FC_%i SLF_0x%x FOXRVisionOSSession::XrWaitFrame estimated XrTime predictedDisplayTime=%lld", VOSThreadString(), PipelinedFrameStateGame.FrameCounter, PipelinedFrameStateGame.SwiftFrame, frameState->predictedDisplayTime)
910 Вызывает LocateViewInfoIndexAdvance()
912 Записывает в frameState->shouldRender значение SessionState == XR_SESSION_STATE_FOCUSED || SessionState == XR_SESSION_STATE_VISIBLE
913 Записывает в PipelinedFrameStateGame.bShouldRender значение frameState->shouldRender
916 Вызывает ENQUEUE_RENDER_COMMAND(UpdatePipelinedFrameState)([this, GameFrameState = PipelinedFrameStateGame](FRHICommandListImmediate& RHICmdList) { UE_LOGF(LogOXRVisionOS, VeryVerbose, "%ls FC_%i  UpdatePipelinedFrameState G->R ", VOSThreadString(), GameFrameState.FrameCounter); check(IsInRenderingThread()); FPipelinedFrameState& FrameState = PipelinedFrameStateRendering; FrameState = GameFrameState; if (FrameState.bSynchronizing) { UE_LOGF(LogOXRVisionOS, Verbose, "%ls FC_%i  FOXRVisionOSSession::XrWaitFrame FrameState.bSynchronizing, not getting a frame.", VOSThreadString(), FrameState.FrameCounter); return; } if (PipelinedFrameStateGame.bSessionLost) { UE_LOGF(LogOXRVisionOS, Verbose, "%ls FC_%i  FOXRVisionOSSession::XrWaitFrame FrameState.bSessionLost, not getting a frame.", VOSThreadString(), FrameState.FrameCounter); return; } { FScopeLock Lock(&CpLayerMutex); FrameState.SwiftFrame = cp_layer_renderer_query_next_frame(VOSLayerRenderer); } UE_LOGF(LogOXRVisionOS, VeryVerbose, "%ls FC_%i SLF_0x%x  FOXRVisionOSSession::XrWaitFrame cp_layer_renderer_query_next_frame SwiftLayerFrame fetched", VOSThreadString(), FrameState.FrameCounter, FrameState.SwiftFrame); if (FrameState.SwiftFrame) { // Fetch the predicted timing information. FrameState.SwiftFrameTiming = cp_frame_predict_timing(FrameState.SwiftFrame); if ( FrameState.SwiftFrameTiming == nullptr) { //TODO ??? failed frame? // This means the layer is not in the correct state Perhaps we are either running too early or we need to end the session. // we might want to return XR_ERROR_SESSION_NOT_RUNNING here, but only if we actually end the session first. assert(false); //return; } CFTimeInterval TargetRenderTimeInterval = cp_time_to_cf_time_interval(cp_frame_timing_get_presentation_time(FrameState.SwiftFrameTiming)); UE_LOGF(LogOXRVisionOS, VeryVerbose, "%ls FC_%i SLF_0x%x FOXRVisionOSSession::XrWaitFrame cp_frame_predict_timing gave xr TargetRenderTimeInterval=%f", VOSThreadString(), FrameState.FrameCounter, FrameState.SwiftFrame, (double)TargetRenderTimeInterval); // Mark the beginnng of our game thread update work. All the stuff before rendering. UE_LOGF(LogOXRVisionOS, VeryVerbose, "%ls FC_%i SLF_0x%x FOXRVisionOSSession::XrWaitFrame cp_frame_start_update", VOSThreadString(), FrameState.FrameCounter, FrameState.SwiftFrame); cp_frame_start_update(FrameState.SwiftFrame); FrameState.PredictedDisplayTime = OXRVisionOS::APITimeToXrTime(TargetRenderTimeInterval); cp_frame_end_update(FrameState.SwiftFrame); } else { UE_LOGF(LogOXRVisionOS, Log, "%ls FC_%i SLF_0x%x  FOXRVisionOSSession::XrWaitFrame cp_layer_renderer_query_next_frame got null frame, if the session is stopping this is ok.", VOSThreadString(), FrameState.FrameCounter, FrameState.SwiftFrame); } })
978 Возвращает SuccessfulReturnValue
```

<a id="sym-24187"></a>

## FOXRVisionOSSession::XrWaitFrame::__anonfdce7c320602

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.cpp, строка 917 · function

```
FOXRVisionOSSession::XrWaitFrame::__anonfdce7c320602(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 917–973

```
916 Захват лямбды — [this, GameFrameState = PipelinedFrameStateGame]
918 Вызывает UE_LOGF(LogOXRVisionOS, VeryVerbose, "%ls FC_%i  UpdatePipelinedFrameState G->R ", VOSThreadString(), GameFrameState.FrameCounter)
919 Вызывает check(IsInRenderingThread())
921 Объявляет — FPipelinedFrameState& FrameState = PipelinedFrameStateRendering;
922 Записывает в FrameState значение GameFrameState
924 Если (FrameState.bSynchronizing)
926   Вызывает UE_LOGF(LogOXRVisionOS, Verbose, "%ls FC_%i  FOXRVisionOSSession::XrWaitFrame FrameState.bSynchronizing, not getting a frame.", VOSThreadString(), FrameState.FrameCounter)
927   Завершает вызов без значения
930 Если (PipelinedFrameStateGame.bSessionLost)
932   Вызывает UE_LOGF(LogOXRVisionOS, Verbose, "%ls FC_%i  FOXRVisionOSSession::XrWaitFrame FrameState.bSessionLost, not getting a frame.", VOSThreadString(), FrameState.FrameCounter)
933   Завершает вызов без значения
937 Объявляет — FScopeLock Lock(&CpLayerMutex);
938 Записывает в FrameState.SwiftFrame значение cp_layer_renderer_query_next_frame(VOSLayerRenderer)
940 Вызывает UE_LOGF(LogOXRVisionOS, VeryVerbose, "%ls FC_%i SLF_0x%x  FOXRVisionOSSession::XrWaitFrame cp_layer_renderer_query_next_frame SwiftLayerFrame fetched", VOSThreadString(), FrameState.FrameCounter, FrameState.SwiftFrame)
942 Если (FrameState.SwiftFrame)
945   Записывает в FrameState.SwiftFrameTiming значение cp_frame_predict_timing(FrameState.SwiftFrame)
946   Если ( FrameState.SwiftFrameTiming == nullptr)
951     Вызывает assert(false)
955   Объявляет — CFTimeInterval TargetRenderTimeInterval = cp_time_to_cf_time_interval(cp_frame_timing_get_presentation_time(FrameState.SwiftFrameTiming));
957   Вызывает UE_LOGF(LogOXRVisionOS, VeryVerbose, "%ls FC_%i SLF_0x%x FOXRVisionOSSession::XrWaitFrame cp_frame_predict_timing gave xr TargetRenderTimeInterval=%f", VOSThreadString(), FrameState.FrameCounter, FrameState.SwiftFrame, (double)TargetRenderTimeInterval)
962   Вызывает UE_LOGF(LogOXRVisionOS, VeryVerbose, "%ls FC_%i SLF_0x%x FOXRVisionOSSession::XrWaitFrame cp_frame_start_update", VOSThreadString(), FrameState.FrameCounter, FrameState.SwiftFrame)
963   Вызывает cp_frame_start_update(FrameState.SwiftFrame)
965   Записывает в FrameState.PredictedDisplayTime значение OXRVisionOS::APITimeToXrTime(TargetRenderTimeInterval)
967   Вызывает cp_frame_end_update(FrameState.SwiftFrame)
969 Иначе
971   Вызывает UE_LOGF(LogOXRVisionOS, Log, "%ls FC_%i SLF_0x%x  FOXRVisionOSSession::XrWaitFrame cp_layer_renderer_query_next_frame got null frame, if the session is stopping this is ok.", VOSThreadString(), FrameState.FrameCounter, FrameState.SwiftFrame)
```

<a id="sym-24188"></a>

## FOXRVisionOSSession::OnBeginRendering_GameThread

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.cpp, строка 981 · function

```
void FOXRVisionOSSession::OnBeginRendering_GameThread()
```

AST · строки 981–991

```
982 Пустое тело функции.
```

<a id="sym-24189"></a>

## FOXRVisionOSSession::OnBeginRendering_RenderThread_PreDeviceLocationUpdate

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.cpp, строка 994 · function

```
void FOXRVisionOSSession::OnBeginRendering_RenderThread_PreDeviceLocationUpdate()
```

AST · строки 994–1010

```
996 Вызывает UE_LOGF(LogOXRVisionOS, VeryVerbose, "%ls FC_%i SLF_0x%x FOXRVisionOSSession::OnBeginRendering_RenderThread_PreDeviceLocationUpdate", VOSThreadString(), PipelinedFrameStateRendering.FrameCounter, PipelinedFrameStateRendering.SwiftFrame)
998 Вызывает WaitUntil()
999 Вызывает StartSubmission()
1001 Вызывает UE_LOGF(LogOXRVisionOS, VeryVerbose, "Enqueueing framestate from render to rhi: NewFrameState.FrameCounter %i", PipelinedFrameStateRendering.FrameCounter)
1002 Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListImmediate::Get();
1003 Вызывает RHICmdList.EnqueueLambda([this, NewRHIFrameState = PipelinedFrameStateRendering](FRHICommandListImmediate&) { UE_LOGF(LogOXRVisionOS, VeryVerbose, "%ls FC_%i SLF_0x%x UpdatePipelinedFrameStat R->I, but HeadTransform Cleared", VOSThreadString(), NewRHIFrameState.FrameCounter, NewRHIFrameState.SwiftFrame); PipelinedFrameStateRHI = NewRHIFrameState; PipelinedFrameStateRHI.HeadTransform = matrix_identity_float4x4; // overwrite to ensure rhi gets a new one before it uses one. })
```

<a id="sym-24190"></a>

## FOXRVisionOSSession::OnBeginRendering_RenderThread_PreDeviceLocationUpdate::__anonfdce7c320702

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.cpp, строка 1004 · function

```
FOXRVisionOSSession::OnBeginRendering_RenderThread_PreDeviceLocationUpdate::__anonfdce7c320702(FRHICommandListImmediate&)
```

Лямбда AST · строки 1004–1009

```
1003 Захват лямбды — [this, NewRHIFrameState = PipelinedFrameStateRendering]
1005 Вызывает UE_LOGF(LogOXRVisionOS, VeryVerbose, "%ls FC_%i SLF_0x%x UpdatePipelinedFrameStat R->I, but HeadTransform Cleared", VOSThreadString(), NewRHIFrameState.FrameCounter, NewRHIFrameState.SwiftFrame)
1007 Записывает в PipelinedFrameStateRHI значение NewRHIFrameState
1008 Записывает в PipelinedFrameStateRHI.HeadTransform значение matrix_identity_float4x4
```

<a id="sym-24191"></a>

## FOXRVisionOSSession::XrBeginFrame

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.cpp, строка 1013 · function

```
XrResult FOXRVisionOSSession::XrBeginFrame(const XrFrameBeginInfo * FrameBeginInfo)
```

AST · строки 1013–1069

```
1016 Вызывает check(!IsRHIThreadRunning() || IsInRHIThread())
1018 Вызывает SCOPED_NAMED_EVENT_TEXT("FOXRVisionOSSession::XrBeginFrame", FColor::Turquoise)
1020 Вызывает UE_LOGF(LogOXRVisionOS, VeryVerbose, "%ls FC_%i SLF_0x%x SD_0x%8x XrBeginFrame", VOSThreadString(), PipelinedFrameStateRHI.FrameCounter, PipelinedFrameStateRHI.SwiftFrame, PipelinedFrameStateRHI.SwiftDrawable)
1023 Если (FrameBeginInfo != nullptr && FrameBeginInfo->type != XR_TYPE_FRAME_BEGIN_INFO)
1025   Вызывает XrWaitFrameEvent->Trigger()
1026   Возвращает XrResult::XR_ERROR_VALIDATION_FAILURE
1029 Если (!IsSessionRunning())
1031   Вызывает XrWaitFrameEvent->Trigger()
1032   Возвращает XrResult::XR_ERROR_SESSION_NOT_RUNNING
1035 Если (PipelinedFrameStateRHI.FrameCounter == CachedBeginFlipFrameCounter)
1039   Вызывает UE_LOGF(LogOXRVisionOS, Log, "XrWaitFrameEvent not triggered because call order invalid  RHIFrameCounter %i != RenderFrameCounter %i", PipelinedFrameStateRHI.FrameCounter, CachedBeginFlipFrameCounter)
1040   Возвращает XrResult::XR_ERROR_CALL_ORDER_INVALID
1042 Записывает в CachedBeginFlipFrameCounter значение PipelinedFrameStateRHI.FrameCounter
1044 Если (PipelinedFrameStateRHI.bSynchronizing || PipelinedFrameStateRHI.bSessionLost)
1046   Вызывает XrWaitFrameEvent->Trigger()
1047   Возвращает XrResult::XR_SUCCESS
1050 Вызывает XrWaitFrameEvent->Trigger()
1052 Объявляет — const XrResult BeginFrameResult = (NextBackBufferIndex != PreviousBackBufferIndexInBegin) ? XrResult::XR_SUCCESS : XrResult::XR_FRAME_DISCARDED;
1066 Записывает в PreviousBackBufferIndexInBegin значение NextBackBufferIndex
1068 Возвращает BeginFrameResult
```

<a id="sym-24192"></a>

## FOXRVisionOSSession::WaitUntil

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.cpp, строка 1071 · function

```
void FOXRVisionOSSession::WaitUntil()
```

AST · строки 1071–1090

```
1073 Объявляет — FPipelinedFrameState& FrameState = GetPipelinedFrameStateForThread();
1075 Если (FrameState.SwiftFrame)
1077   Объявляет — cp_time_t OptimalInputTime = cp_frame_timing_get_optimal_input_time(FrameState.SwiftFrameTiming);
1078   Объявляет — CFTimeInterval TimeInterval = cp_time_to_cf_time_interval(OptimalInputTime);
1080   Вызывает UE_LOGF(LogOXRVisionOS, VeryVerbose, "%ls FC_%i SLF_0x%x SD_0x%8x FOXRVisionOSSession::WaitUntil cp_time_wait_until started waiting until OptimalInputTime %f", VOSThreadString(), FrameState.FrameCounter, FrameState.SwiftFrame, FrameState.SwiftDrawable, TimeInterval)
1082   Вызывает cp_time_wait_until(OptimalInputTime)
1084   Вызывает UE_LOGF(LogOXRVisionOS, VeryVerbose, "%ls FC_%i SLF_0x%x SD_0x%8x FOXRVisionOSSession::WaitUntil cp_time_wait_until completed", VOSThreadString(), FrameState.FrameCounter, FrameState.SwiftFrame, FrameState.SwiftDrawable)
1086 Иначе
1088   Вызывает UE_LOGF(LogOXRVisionOS, Verbose, "%ls FC_%i SLF_0x%x SD_0x%8x FOXRVisionOSSession::WaitUntil doing nothing because SwiftFrame is null", VOSThreadString(), FrameState.FrameCounter, FrameState.SwiftFrame, FrameState.SwiftDrawable)
```

<a id="sym-24193"></a>

## FOXRVisionOSSession::StartSubmission

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.cpp, строка 1092 · function

```
void FOXRVisionOSSession::StartSubmission()
```

AST · строки 1092–1149

```
1094 Объявляет — FPipelinedFrameState& FrameState = GetPipelinedFrameStateForThread();
1096 Если (FrameState.SwiftFrame)
1098   Вызывает UE_LOGF(LogOXRVisionOS, VeryVerbose, "%ls FC_%i SLF_0x%x SD_0x%8x FOXRVisionOSSession::StartSubmission cp_frame_start_submission", VOSThreadString(), FrameState.FrameCounter, FrameState.SwiftFrame, FrameState.SwiftDrawable)
1100   Записывает в FrameState.SwiftDrawable значение cp_frame_query_drawable(FrameState.SwiftFrame)
1102   Если (FrameState.SwiftDrawable)
1104     Вызывает cp_frame_start_submission(FrameState.SwiftFrame)
1106     Вызывает UE_LOGF(LogOXRVisionOS, VeryVerbose, "%ls FC_%i SLF_0x%x SD_0x%8x FOXRVisionOSSession::StartSubmission cp_frame_query_drawable in got the SD again.", VOSThreadString(), FrameState.FrameCounter, FrameState.SwiftFrame, FrameState.SwiftDrawable)
1108     Записывает в FrameState.SwiftFinalFrameTiming значение cp_drawable_get_frame_timing(FrameState.SwiftDrawable)
1109     Записывает в FrameState.SwiftFinalFrameTimeInterval значение cp_time_to_cf_time_interval(cp_frame_timing_get_presentation_time(FrameState.SwiftFinalFrameTiming))
1110     Записывает в FrameState.DeviceAnchor значение ar_device_anchor_create()
1112     Вызывает UE_LOGF(LogOXRVisionOS, VeryVerbose, "%ls FC_%i SLF_0x%x SD_0x%8x FOXRVisionOSSession::StartSubmission cp_drawable_get_frame_timing got SwiftFinalFrameTimeInterval %f", VOSThreadString(), FrameState.FrameCounter, FrameState.SwiftFrame, FrameState.SwiftDrawable, (double)FrameState.SwiftFinalFrameTimeInterval)
1114     Объявляет — uint64_t CurrentMachTime = mach_absolute_time();
1115     Объявляет — uint64_t PredictedPresentationMachTime = cp_frame_timing_get_presentation_time(FrameState.SwiftFinalFrameTiming).cp_mach_abs_time;
1116     Вызывает UE_LOGF(LogOXRVisionOS, VeryVerbose, "   FC_%i                   FOXRVisionOSSession::StartSubmission CurrentMachTime %lld PredictedPresentationMachTime %lld", FrameState.FrameCounter, CurrentMachTime, PredictedPresentationMachTime)
1119     Вызывает check(ARKitWorldTrackingProvider)
1122     Объявляет — auto anchor_status = ar_world_tracking_provider_query_device_anchor_at_timestamp(ARKitWorldTrackingProvider, FrameState.SwiftFinalFrameTimeInterval, FrameState.DeviceAnchor);
1123     Если (anchor_status == ar_device_anchor_query_status_success)
1125       Вызывает cp_drawable_set_device_anchor(FrameState.SwiftDrawable, FrameState.DeviceAnchor)
1128       Записывает в FrameState.HeadTransform значение ar_anchor_get_origin_from_anchor_transform(FrameState.DeviceAnchor)
1130     Иначе
1132       Вызывает UE_LOGF(LogOXRVisionOS, VeryVerbose, "%ls FC_%i SLF_0x%x SD_0x%8x  FOXRVisionOSSession::StartSubmission cp_drawable_set_device_anchor DeviceAnchor query failed, setting nullptr, no reprojection", VOSThreadString(), FrameState.FrameCounter, FrameState.SwiftFrame, FrameState.SwiftDrawable)
1134       Вызывает cp_drawable_set_device_anchor(FrameState.SwiftDrawable, nullptr)
1139   Иначе
1141     Вызывает UE_LOGF(LogOXRVisionOS, Log, "%ls FC_%i SLF_0x%x SD_0x%8x FOXRVisionOSSession::StartSubmission doing nothing because SwiftDrawable is null.  This is OK if the app is being paused or exiting.", VOSThreadString(), FrameState.FrameCounter, FrameState.SwiftFrame, FrameState.SwiftDrawable)
1144 Иначе
1146   Вызывает UE_LOGF(LogOXRVisionOS, Verbose, "%ls FC_%i SLF_0x%x SD_0x%8x FOXRVisionOSSession::StartSubmission doing nothing because SwiftFrame is null", VOSThreadString(), FrameState.FrameCounter, FrameState.SwiftFrame, FrameState.SwiftDrawable)
1148 Вызывает RenderToGameFrameStateWrite(FrameState)
```

<a id="sym-24194"></a>

## FOXRVisionOSSession::XrEndFrame

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.cpp, строка 1152 · function

```
XrResult FOXRVisionOSSession::XrEndFrame(const XrFrameEndInfo * InFrameEndInfo)
```

AST · строки 1152–1244

```
1155 Вызывает UE_LOGF(LogOXRVisionOS, VeryVerbose, "%ls FC_%i SLF_0x%x SD_0x%8x FOXRVisionOSSession::XrEndFrame", VOSThreadString(), PipelinedFrameStateRHI.FrameCounter, PipelinedFrameStateRHI.SwiftFrame, PipelinedFrameStateRHI.SwiftDrawable)
1157 Вызывает SCOPED_NAMED_EVENT_TEXT("FOXRVisionOSSession::XrEndFrame", FColor::Turquoise)
1159 Если (InFrameEndInfo == nullptr || InFrameEndInfo->type != XR_TYPE_FRAME_END_INFO)
1161   Возвращает XrResult::XR_ERROR_VALIDATION_FAILURE
1164 Если (!IsSessionRunning())
1166   Возвращает XrResult::XR_ERROR_SESSION_NOT_RUNNING
1169 Объявляет — const XrRHIContextEPIC* RHIContextEPIC = OpenXR::FindChainedStructByType<XrRHIContextEPIC>(InFrameEndInfo, (XrStructureType)XR_TYPE_RHI_CONTEXT_EPIC);
1170 Вызывает check(RHIContextEPIC && RHIContextEPIC->RHIContext)
1172 Если (PipelinedFrameStateRHI.bSynchronizing)
1174   Вызывает UE_LOGF(LogOXRVisionOS, Log, "FOXRVisionOSSession XrEndFrame bSynchronizing=true.  Calling cp_layer_renderer_wait_until_running")
1177   Объявляет — FScopeLock Lock(&CpLayerMutex);
1178   Вызывает cp_layer_renderer_wait_until_running(VOSLayerRenderer)
1180   Вызывает UE_LOGF(LogOXRVisionOS, Log, "FOXRVisionOSSession XrEndFrame cp_layer_renderer_wait_until_running returned")
1183   Объявляет — const MetalRHIVisionOS::PresentImmersiveParams Params{MetalRHIVisionOS::EPresentChoice::DoNotPresent, FTextureRHIRef(), FTextureRHIRef(), PipelinedFrameStateRHI.SwiftFrame, PipelinedFrameStateRHI.SwiftDrawable, PipelinedFrameStateRHI.FrameCounter, RHIContextEPIC->RHIContext};
1184   Вызывает MetalRHIVisionOS::PresentImmersive(Params)
1185   Возвращает XrResult::XR_SUCCESS
1188 Если (PipelinedFrameStateRHI.bSessionLost)
1191   Объявляет — const MetalRHIVisionOS::PresentImmersiveParams Params{MetalRHIVisionOS::EPresentChoice::DoNotPresent, FTextureRHIRef(), FTextureRHIRef(), PipelinedFrameStateRHI.SwiftFrame, PipelinedFrameStateRHI.SwiftDrawable, PipelinedFrameStateRHI.FrameCounter, RHIContextEPIC->RHIContext};
1192   Вызывает MetalRHIVisionOS::PresentImmersive(Params)
1193   Возвращает XrResult::XR_SUCCESS
1196 Если (PipelinedFrameStateRHI.SwiftFrame == nullptr)
1198   Вызывает UE_LOGF(LogOXRVisionOS, Verbose, "%ls FC_%i SLF_0x%x SD_0x%8x FOXRVisionOSSession::XrEndFrame with null SwiftFrame, not submitting", VOSThreadString(), PipelinedFrameStateRHI.FrameCounter, PipelinedFrameStateRHI.SwiftFrame, PipelinedFrameStateRHI.SwiftDrawable)
1199   Возвращает XrResult::XR_SUCCESS
1202 Объявляет — const XrFrameEndInfo& FrameEndInfo = *InFrameEndInfo;
1204 Вызывает check(FrameEndInfo.layerCount <= OXRVisionOSSessionHelpers::MaxOXRVisionOSLayers)
1208 Вызывает check(FrameEndInfo.layerCount == 1)
1209 Вызывает check(FrameEndInfo.layers != nullptr)
1210 Если (FrameEndInfo.layers[0] == nullptr)
1211   Возвращает XrResult::XR_ERROR_LAYER_INVALID
1214 Объявляет — const XrCompositionLayerBaseHeader& LayerBaseHeader = *FrameEndInfo.layers[0];
1215 Вызывает check(LayerBaseHeader.type == XR_TYPE_COMPOSITION_LAYER_PROJECTION)
1216 Объявляет — const XrCompositionLayerProjection& LayerProjection = *(reinterpret_cast<const XrCompositionLayerProjection*>(FrameEndInfo.layers[0]));
1217 Вызывает check(LayerProjection.viewCount == 2)
1218 Объявляет — const XrCompositionLayerProjectionView& View0 = LayerProjection.views[0];
1219 Объявляет — const XrCompositionLayerProjectionView& View1 = LayerProjection.views[1];
1221 Вызывает check(View0.subImage.swapchain == View1.subImage.swapchain)
1223 Объявляет — const FOXRVisionOSSwapchain& SwapchainData0 = *(reinterpret_cast<FOXRVisionOSSwapchain*>(View0.subImage.swapchain));
1224 Объявляет — const FOXRVisionOSSwapchain::FSwapchainImage& WaitedImage = SwapchainData0.GetLastWaitedImage();
1226 Вызывает UE_LOGF(LogOXRVisionOS, VeryVerbose, "%ls FC_%i SLF_0x%x SD_0x%8x FOXRVisionOSSession::XrEndFrame SwapchainData0.GetLastWaitedImage() metal textgure = 0x%x", VOSThreadString(), PipelinedFrameStateRHI.FrameCounter, PipelinedFrameStateRHI.SwiftFrame, PipelinedFrameStateRHI.SwiftDrawable, WaitedImage.Image.GetReference()->GetNativeResource())
1228 Объявляет — const XrCompositionLayerDepthInfoKHR* Depth0 = OpenXR::FindChainedStructByType<XrCompositionLayerDepthInfoKHR>(View0.next, (XrStructureType)XR_TYPE_COMPOSITION_LAYER_DEPTH_INFO_KHR);
1229 Объявляет — const XrCompositionLayerDepthInfoKHR* Depth1 = OpenXR::FindChainedStructByType<XrCompositionLayerDepthInfoKHR>(View1.next, (XrStructureType)XR_TYPE_COMPOSITION_LAYER_DEPTH_INFO_KHR);
1231 Вызывает check(Depth0 && Depth1)
1232 Вызывает check(Depth0->subImage.swapchain == Depth1->subImage.swapchain)
1234 Объявляет — const FOXRVisionOSSwapchain& SwapchainDepthData0 = *(reinterpret_cast<FOXRVisionOSSwapchain*>(Depth0->subImage.swapchain));
1235 Объявляет — const FOXRVisionOSSwapchain::FSwapchainImage& WaitedDepth = SwapchainDepthData0.GetLastWaitedImage();
1237 Объявляет — const MetalRHIVisionOS::PresentImmersiveParams Params{MetalRHIVisionOS::EPresentChoice::Present, WaitedImage.Image, WaitedDepth.Image, PipelinedFrameStateRHI.SwiftFrame, PipelinedFrameStateRHI.SwiftDrawable, PipelinedFrameStateRHI.FrameCounter, RHIContextEPIC->RHIContext};
1238 Вызывает MetalRHIVisionOS::PresentImmersive(Params)
1241 Записывает в NextBackBufferIndex значение (NextBackBufferIndex + 1) % OXRVisionOSSessionHelpers::OXRVisionOSBackbufferLength
1243 Возвращает XrResult::XR_SUCCESS
```

<a id="sym-24195"></a>

## FOXRVisionOSSession::XrLocateViews

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.cpp, строка 1246 · function

```
XrResult FOXRVisionOSSession::XrLocateViews(const XrViewLocateInfo * ViewLocateInfo,XrViewState * ViewState,uint32_t ViewCapacityInput,uint32_t * ViewCountOutput,XrView * Views)
```

AST · строки 1246–1390

```
1253 Если (ViewLocateInfo == nullptr || ViewLocateInfo->type != XR_TYPE_VIEW_LOCATE_INFO)
1255   Возвращает XrResult::XR_ERROR_VALIDATION_FAILURE
1258 Если (ViewState == nullptr)
1260   Возвращает XrResult::XR_ERROR_VALIDATION_FAILURE
1263 Если (ViewCapacityInput != 0 && Views == nullptr)
1265   Возвращает XrResult::XR_ERROR_VALIDATION_FAILURE
1268 Если (ViewLocateInfo->viewConfigurationType != XR_VIEW_CONFIGURATION_TYPE_PRIMARY_STEREO)
1270   Возвращает XrResult::XR_ERROR_VIEW_CONFIGURATION_TYPE_UNSUPPORTED
1273 Объявляет — const FOXRVisionOSSpace* BaseSpacePtr = ToFOXRVisionOSSpace(ViewLocateInfo->space);
1274 Если (BaseSpacePtr == nullptr)
1275   Возвращает XrResult::XR_ERROR_HANDLE_INVALID
1278 Объявляет — FPipelinedFrameState& FrameState = GetPipelinedFrameStateForThread();
1282 Объявляет — bool bUsePreviousFrameViews = false;
1283 Объявляет — FLocateViewInfo PreviousViewInfo;
1284 Если (IsInGameThread())
1287   Записывает в PreviousViewInfo значение GetLocateViewInfo_GameThread()
1288   Записывает в bUsePreviousFrameViews значение true
1290 Иначе
1290   Если (FrameState.SwiftDrawable == nullptr)
1293     Записывает в PreviousViewInfo значение GetLocateViewInfo_RenderThread()
1294     Записывает в bUsePreviousFrameViews значение true
1297 Объявляет — uint32_t NumViews = 0;
1298 Если (bUsePreviousFrameViews)
1300   Записывает в NumViews значение PreviousViewInfo.NumViews
1302 Иначе
1304   Вызывает check(IsInRenderingThread())
1305   Вызывает check(FrameState.SwiftDrawable)
1306   Записывает в NumViews значение cp_drawable_get_view_count(FrameState.SwiftDrawable)
1307   Объявляет — FLocateViewInfo& ViewInfoCache = GetLocateViewInfo_RenderThread();
1308   Записывает в ViewInfoCache.NumViews значение NumViews
1313 Записывает в *ViewCountOutput значение NumViews
1314 Если (ViewCapacityInput != 0)
1316   Если (ViewCapacityInput < *ViewCountOutput)
1318     Возвращает XrResult::XR_ERROR_SIZE_INSUFFICIENT
1322   Записывает в ViewState->viewStateFlags значение (XR_VIEW_STATE_POSITION_VALID_BIT | XR_VIEW_STATE_POSITION_TRACKED_BIT | XR_VIEW_STATE_ORIENTATION_VALID_BIT | XR_VIEW_STATE_ORIENTATION_TRACKED_BIT)
1327   Цикл — for (int Index = 0; Index < NumViews; ++Index)
1329     Если (bUsePreviousFrameViews)
1331       Записывает в Views[Index].pose значение OXRVisionOS::ToXrPose(PreviousViewInfo.ViewTransforms[Index])
1332       Записывает в Views[Index].fov значение PreviousViewInfo.HmdFovs[Index]
1334     Иначе
1336       Вызывает check(IsInRenderingThread())
1337       Вызывает check(FrameState.SwiftDrawable)
1339       Объявляет — cp_view_t View = cp_drawable_get_view(FrameState.SwiftDrawable, Index);
1341       Ветка препроцессора — #if VISIONOS_MAJOR_VERSION == 1
1342         Объявляет — simd_float4 Tangents = cp_view_get_tangents(View);
1348         Записывает в FrameState.HmdFovs[Index].angleLeft значение -FMath::Atan(Tangents[0])
1349         Записывает в FrameState.HmdFovs[Index].angleRight значение FMath::Atan(Tangents[1])
1350         Записывает в FrameState.HmdFovs[Index].angleUp значение FMath::Atan(Tangents[2])
1351         Записывает в FrameState.HmdFovs[Index].angleDown значение -FMath::Atan(Tangents[3])
1352         Ветка препроцессора — #elif VISIONOS_MAJOR_VERSION >= 2
1353           Объявляет — simd_float4x4 ProjectionMatrix = cp_drawable_compute_projection(FrameState.SwiftDrawable, cp_axis_direction_convention_right_up_back, Index);
1356           Объявляет — const float InvLmR = -ProjectionMatrix.columns[0][0] / 2.0f;
1357           Объявляет — const float InvBmT = -ProjectionMatrix.columns[1][1] / 2.0f;
1358           Объявляет — const float SumRL = ProjectionMatrix.columns[2][0] / -InvLmR;
1359           Объявляет — const float SumTB = ProjectionMatrix.columns[2][1] / -InvBmT;
1360           Объявляет — const float LMinusR = 1.0 / InvLmR;
1361           Объявляет — const float BMinusT = 1.0 / InvBmT;
1362           Объявляет — const float L = (SumRL + LMinusR) / 2.0f;
1363           Объявляет — const float R = SumRL - L;
1364           Объявляет — const float B = (SumTB + BMinusT) / 2.0f;
1365           Объявляет — const float T = SumTB - B;
1367           Записывает в FrameState.HmdFovs[Index].angleLeft значение FMath::Atan(L)
1368           Записывает в FrameState.HmdFovs[Index].angleRight значение FMath::Atan(R)
1369           Записывает в FrameState.HmdFovs[Index].angleUp значение FMath::Atan(T)
1370           Записывает в FrameState.HmdFovs[Index].angleDown значение FMath::Atan(B)
1371           Ветка препроцессора — #else
1372             Операция — static_assert(false);
1377       Объявляет — simd_float4x4 ViewTransform = cp_view_get_transform(View);
1378       Записывает в Views[Index].pose значение OXRVisionOS::ToXrPose(ViewTransform)
1379       Записывает в Views[Index].fov значение FrameState.HmdFovs[Index]
1382       Объявляет — FLocateViewInfo& ViewInfoCache = GetLocateViewInfo_RenderThread();
1383       Записывает в ViewInfoCache.ViewTransforms[Index] значение ViewTransform
1384       Записывает в ViewInfoCache.HmdFovs[Index] значение FrameState.HmdFovs[Index]
1389 Возвращает XrResult::XR_SUCCESS
```

<a id="sym-24196"></a>

## FOXRVisionOSSession::GetHMDTransform

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.cpp, строка 1392 · function

```
void FOXRVisionOSSession::GetHMDTransform(XrTime DisplayTime,FTransform & OutTransform,XrSpaceLocationFlags & OutLocationFlags)
```

AST · строки 1392–1409

```
1396 Объявляет — FPipelinedFrameState& FrameState = GetPipelinedFrameStateForThread();
1398 Записывает в OutLocationFlags значение XR_SPACE_LOCATION_ORIENTATION_VALID_BIT | XR_SPACE_LOCATION_POSITION_VALID_BIT | XR_SPACE_LOCATION_ORIENTATION_TRACKED_BIT | XR_SPACE_LOCATION_POSITION_TRACKED_BIT
1403 Записывает в OutTransform значение OXRVisionOS::ToFTransform(FrameState.HeadTransform)
```

<a id="sym-24197"></a>

## FOXRVisionOSSession::GetTransformForButton

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.cpp, строка 1411 · function

```
void FOXRVisionOSSession::GetTransformForButton(EOXRVisionOSControllerButton Button,XrTime DisplayTime,FTransform & OutTransform,XrSpaceLocationFlags & OutLocationFlags,FVector & OutLinearVelocity,FVector & OutAngularVelocity,XrSpaceVelocityFlags & OutVelocityFlags)
```

AST · строки 1411–1504

```
1413 Записывает в OutLocationFlags значение 0
1414 Записывает в OutVelocityFlags значение 0
1417 Объявляет — int32 DeviceHandle = INVALID_DEVICE_HANDLE;
1418 Выбор ветви — switch (Button)
1420   Ветка EOXRVisionOSControllerButton::GripL
1421   Ветка EOXRVisionOSControllerButton::AimL
1422   Ветка EOXRVisionOSControllerButton::GripSurfaceL
1423     Записывает в DeviceHandle значение Controllers->GetLeftControllerHandle()
1424     Выходит из ближайшего цикла или switch — break;
1425   Ветка EOXRVisionOSControllerButton::GripR
1426   Ветка EOXRVisionOSControllerButton::AimR
1427   Ветка EOXRVisionOSControllerButton::GripSurfaceR
1428     Записывает в DeviceHandle значение Controllers->GetRightControllerHandle()
1429     Выходит из ближайшего цикла или switch — break;
1430   Ветка EOXRVisionOSControllerButton::HMDPose
1431     Вызывает check(false)
1432     Записывает в DeviceHandle значение HMDHandle
1433     Выходит из ближайшего цикла или switch — break;
1438   Ветка default
1439     Выходит из ближайшего цикла или switch — break;
1441 Если (DeviceHandle == INVALID_DEVICE_HANDLE)
1443   Записывает в OutTransform значение FTransform::Identity
1444   Завершает вызов без значения
1468 Объявляет — OXRVisionOS::TrackerResultData ResultData = {};
1469 Объявляет — bool bSuccess = Tracker->GetResult(DeviceHandle, DisplayTime, ResultData);
1470 Если (!bSuccess)
1472   Записывает в OutTransform значение FTransform::Identity
1473   Завершает вызов без значения
1478 Если ((OutLocationFlags & (XR_SPACE_LOCATION_POSITION_VALID_BIT | XR_SPACE_LOCATION_ORIENTATION_VALID_BIT)))
1481   Объявляет — OXRVisionOS::TrackerPoseData Pose;
1484   Объявляет — FQuat Quat = (OutLocationFlags & XR_SPACE_LOCATION_ORIENTATION_VALID_BIT) ? OXRVisionOS::ToFQuat(Pose.orientation) : FQuat::Identity;
1485   Объявляет — FVector Vector = (OutLocationFlags & XR_SPACE_LOCATION_POSITION_VALID_BIT) ? OXRVisionOS::ToFVector(Pose.position) : FVector(0.0f, 0.0f, 0.0f);
1487   Записывает в OutTransform значение FTransform(Quat, Vector)
1490   Если (Button == EOXRVisionOSControllerButton::GripL || Button == EOXRVisionOSControllerButton::GripR)
1492     Вызывает OutTransform.SetRotation(OutTransform.TransformRotation(GripPoseAdjustment))
1494   Иначе
1494     Если (Button == EOXRVisionOSControllerButton::AimL || Button == EOXRVisionOSControllerButton::AimR)
1496       Вызывает OutTransform.SetRotation(OutTransform.TransformRotation(AimPoseAdjustment))
1498     Иначе
1498       Если (Button == EOXRVisionOSControllerButton::GripSurfaceL || Button == EOXRVisionOSControllerButton::GripSurfaceR)
1500         Вызывает OutTransform.SetRotation(OutTransform.TransformRotation(GripSurfacePoseAdjustment))
```

<a id="sym-24198"></a>

## FOXRVisionOSSession::OnPostSyncActions

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.cpp, строка 1507 · function

```
void FOXRVisionOSSession::OnPostSyncActions()
```

AST · строки 1507–1509

```
1508 Пустое тело функции.
```

<a id="sym-24199"></a>

## FOXRVisionOSSession::GetCurrentTime

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.cpp, строка 1511 · function

```
XrTime FOXRVisionOSSession::GetCurrentTime() const
```

AST · строки 1511–1515

```
1513 Объявляет — const CFAbsoluteTime CurrentTime = CFAbsoluteTimeGetCurrent();
1514 Возвращает OXRVisionOS::APITimeToXrTime(CurrentTime)
```

<a id="sym-24200"></a>

## FOXRVisionOSSession::SetSessionState

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.cpp, строка 1517 · function

```
void FOXRVisionOSSession::SetSessionState(XrSessionState NewState)
```

AST · строки 1517–1531

```
1519 Вызывает UE_LOGF(LogOXRVisionOS, Log, "FOXRVisionOSSession %ls -> %ls", OpenXRSessionStateToString(SessionState), OpenXRSessionStateToString(NewState))
1521 Записывает в SessionState значение NewState
1523 Объявляет — XrEventDataSessionStateChanged Event;
1524 Записывает в Event.type значение XR_TYPE_EVENT_DATA_SESSION_STATE_CHANGED
1525 Записывает в Event.next значение nullptr
1526 Записывает в Event.session значение (XrSession)this
1527 Записывает в Event.state значение SessionState
1528 Записывает в Event.time значение GetCurrentTime()
1530 Вызывает Instance->EnqueueEvent(Event)
```

<a id="sym-24201"></a>

## FOXRVisionOSSession::IsSessionRunning

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.cpp, строка 1533 · function

```
bool FOXRVisionOSSession::IsSessionRunning() const
```

AST · строки 1533–1536

```
1535 Возвращает bIsRunning
```

<a id="sym-24202"></a>

## FOXRVisionOSSession::GetPipelinedFrameStateForThread

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.cpp, строка 1538 · function

```
const FOXRVisionOSSession::FPipelinedFrameState & FOXRVisionOSSession::GetPipelinedFrameStateForThread() const
```

Границы Ctags · строки 1538–1553

```
1540 Если (IsInRHIThread())
1542   Возвращает PipelinedFrameStateRHI
1544 Иначе
1544   Если (IsInRenderingThread())
1546     Возвращает PipelinedFrameStateRendering
1548   Иначе
1550     Вызывает check(IsInGameThread())
1551     Возвращает PipelinedFrameStateGame
```

<a id="sym-24203"></a>

## FOXRVisionOSSession::GetPipelinedFrameStateForThread

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.cpp, строка 1555 · function

```
FOXRVisionOSSession::FPipelinedFrameState & FOXRVisionOSSession::GetPipelinedFrameStateForThread()
```

Границы Ctags · строки 1555–1558

```
1557 Возвращает const_cast<FOXRVisionOSSession::FPipelinedFrameState&>(static_cast<const FOXRVisionOSSession&>(*this).GetPipelinedFrameStateForThread())
```

<a id="sym-24204"></a>

## FOXRVisionOSSession::RenderToGameFrameStateRead

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.cpp, строка 1561 · function

```
void FOXRVisionOSSession::RenderToGameFrameStateRead(FPipelinedFrameState & InOutFrameState)
```

AST · строки 1561–1570

```
1563 Объявляет — FOXRVisionOSSession::FRenderToGameFrameState& RTGFS = RenderToGameFrameState[InOutFrameState.RenderToGameFrameStateIndex % RenderToGameFrameStateBufferLength];
1564 Записывает в InOutFrameState.HeadTransform значение RTGFS.HeadTransform
1565 Записывает в InOutFrameState.PreviousPredictionTime значение RTGFS.PredictionTime
```

<a id="sym-24205"></a>

## FOXRVisionOSSession::RenderToGameFrameStateWrite

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.cpp, строка 1573 · function

```
void FOXRVisionOSSession::RenderToGameFrameStateWrite(const FPipelinedFrameState & FrameState)
```

AST · строки 1573–1580

```
1575 Объявляет — FOXRVisionOSSession::FRenderToGameFrameState& RTGFS = RenderToGameFrameState[(FrameState.RenderToGameFrameStateIndex + 1) % RenderToGameFrameStateBufferLength];
1576 Записывает в RTGFS.HeadTransform значение FrameState.HeadTransform
1577 Записывает в RTGFS.PredictionTime значение FrameState.SwiftFinalFrameTimeInterval
```

<a id="sym-24206"></a>

## FOXRVisionOSSession::XrCreateHandTrackerEXT

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.cpp, строка 1583 · function

```
XrResult FOXRVisionOSSession::XrCreateHandTrackerEXT(const XrHandTrackerCreateInfoEXT * createInfo,XrHandTrackerEXT * handTracker)
```

AST · строки 1583–1592

```
1587 Вызывает check(createInfo->handJointSet == XR_HAND_JOINT_SET_DEFAULT_EXT)
1588 Объявляет — FOXRVisionOSHandTracker& NewHandTracker = GetHandTracker(createInfo->hand);
1589 Записывает в NewHandTracker.bCreated значение true
1590 Записывает в *handTracker значение (XrHandTrackerEXT)&NewHandTracker
1591 Возвращает XR_SUCCESS
```

<a id="sym-24207"></a>

## FOXRVisionOSSession::FOXRVisionOSHandTracker::XrDestroyHandTrackerEXT

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.cpp, строка 1594 · function

```
XrResult FOXRVisionOSSession::FOXRVisionOSHandTracker::XrDestroyHandTrackerEXT()
```

Границы Ctags · строки 1594–1598

```
1596 Записывает в bCreated значение false
1597 Возвращает XR_SUCCESS
```

<a id="sym-24208"></a>

## FOXRVisionOSSession::FOXRVisionOSHandTracker::XrLocateHandJointsEXT

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.cpp, строка 1600 · function

```
XrResult FOXRVisionOSSession::FOXRVisionOSHandTracker::XrLocateHandJointsEXT(const XrHandJointsLocateInfoEXT * locateInfo,XrHandJointLocationsEXT * locations)
```

Границы Ctags · строки 1600–1617

```
1607 Записывает в locations->isActive значение bIsActive
1608 Записывает в locations->jointCount значение XR_HAND_JOINT_COUNT_EXT
1609 Цикл — for (int i = 0; i < locations->jointCount; ++i)
1611   Записывает в locations->jointLocations[i] значение JointLocations[i]
1614 Объявляет — XrPosef pose = locations->jointLocations[XR_HAND_JOINT_THUMB_TIP_EXT].pose;
1616 Возвращает XR_SUCCESS
```

<a id="sym-24209"></a>

## FOXRVisionOSSession::BeginHandTracking

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.cpp, строка 1619 · function

```
void FOXRVisionOSSession::BeginHandTracking()
```

AST · строки 1619–1658

```
1621 Если (JointMap.IsEmpty())
1623   Вызывает JointMap.Reserve(XR_HAND_JOINT_COUNT_EXT)
1625   Вызывает JointMap.Add(TPair<ar_hand_skeleton_joint_name_t,XrHandJointEXT>(ar_hand_skeleton_joint_name_wrist, XR_HAND_JOINT_WRIST_EXT))
1626   Вызывает JointMap.Add(TPair<ar_hand_skeleton_joint_name_t,XrHandJointEXT>(ar_hand_skeleton_joint_name_thumb_knuckle, XR_HAND_JOINT_THUMB_METACARPAL_EXT))
1627   Вызывает JointMap.Add(TPair<ar_hand_skeleton_joint_name_t,XrHandJointEXT>(ar_hand_skeleton_joint_name_thumb_intermediate_base, XR_HAND_JOINT_THUMB_PROXIMAL_EXT))
1628   Вызывает JointMap.Add(TPair<ar_hand_skeleton_joint_name_t,XrHandJointEXT>(ar_hand_skeleton_joint_name_thumb_intermediate_tip, XR_HAND_JOINT_THUMB_DISTAL_EXT))
1629   Вызывает JointMap.Add(TPair<ar_hand_skeleton_joint_name_t,XrHandJointEXT>(ar_hand_skeleton_joint_name_thumb_tip, XR_HAND_JOINT_THUMB_TIP_EXT))
1630   Вызывает JointMap.Add(TPair<ar_hand_skeleton_joint_name_t,XrHandJointEXT>(ar_hand_skeleton_joint_name_index_finger_metacarpal, XR_HAND_JOINT_INDEX_METACARPAL_EXT))
1631   Вызывает JointMap.Add(TPair<ar_hand_skeleton_joint_name_t,XrHandJointEXT>(ar_hand_skeleton_joint_name_index_finger_knuckle, XR_HAND_JOINT_INDEX_PROXIMAL_EXT))
1632   Вызывает JointMap.Add(TPair<ar_hand_skeleton_joint_name_t,XrHandJointEXT>(ar_hand_skeleton_joint_name_index_finger_intermediate_base, XR_HAND_JOINT_INDEX_INTERMEDIATE_EXT))
1633   Вызывает JointMap.Add(TPair<ar_hand_skeleton_joint_name_t,XrHandJointEXT>(ar_hand_skeleton_joint_name_index_finger_intermediate_tip, XR_HAND_JOINT_INDEX_DISTAL_EXT))
1634   Вызывает JointMap.Add(TPair<ar_hand_skeleton_joint_name_t,XrHandJointEXT>(ar_hand_skeleton_joint_name_index_finger_tip, XR_HAND_JOINT_INDEX_TIP_EXT))
1635   Вызывает JointMap.Add(TPair<ar_hand_skeleton_joint_name_t,XrHandJointEXT>(ar_hand_skeleton_joint_name_middle_finger_metacarpal, XR_HAND_JOINT_MIDDLE_METACARPAL_EXT))
1636   Вызывает JointMap.Add(TPair<ar_hand_skeleton_joint_name_t,XrHandJointEXT>(ar_hand_skeleton_joint_name_middle_finger_knuckle, XR_HAND_JOINT_MIDDLE_PROXIMAL_EXT))
1637   Вызывает JointMap.Add(TPair<ar_hand_skeleton_joint_name_t,XrHandJointEXT>(ar_hand_skeleton_joint_name_middle_finger_intermediate_base, XR_HAND_JOINT_MIDDLE_INTERMEDIATE_EXT))
1638   Вызывает JointMap.Add(TPair<ar_hand_skeleton_joint_name_t,XrHandJointEXT>(ar_hand_skeleton_joint_name_middle_finger_intermediate_tip, XR_HAND_JOINT_MIDDLE_DISTAL_EXT))
1639   Вызывает JointMap.Add(TPair<ar_hand_skeleton_joint_name_t,XrHandJointEXT>(ar_hand_skeleton_joint_name_middle_finger_tip, XR_HAND_JOINT_MIDDLE_TIP_EXT))
1640   Вызывает JointMap.Add(TPair<ar_hand_skeleton_joint_name_t,XrHandJointEXT>(ar_hand_skeleton_joint_name_ring_finger_metacarpal, XR_HAND_JOINT_RING_METACARPAL_EXT))
1641   Вызывает JointMap.Add(TPair<ar_hand_skeleton_joint_name_t,XrHandJointEXT>(ar_hand_skeleton_joint_name_ring_finger_knuckle, XR_HAND_JOINT_RING_PROXIMAL_EXT))
1642   Вызывает JointMap.Add(TPair<ar_hand_skeleton_joint_name_t,XrHandJointEXT>(ar_hand_skeleton_joint_name_ring_finger_intermediate_base, XR_HAND_JOINT_RING_INTERMEDIATE_EXT))
1643   Вызывает JointMap.Add(TPair<ar_hand_skeleton_joint_name_t,XrHandJointEXT>(ar_hand_skeleton_joint_name_ring_finger_intermediate_tip, XR_HAND_JOINT_RING_DISTAL_EXT))
1644   Вызывает JointMap.Add(TPair<ar_hand_skeleton_joint_name_t,XrHandJointEXT>(ar_hand_skeleton_joint_name_ring_finger_tip, XR_HAND_JOINT_RING_TIP_EXT))
1645   Вызывает JointMap.Add(TPair<ar_hand_skeleton_joint_name_t,XrHandJointEXT>(ar_hand_skeleton_joint_name_little_finger_metacarpal, XR_HAND_JOINT_LITTLE_METACARPAL_EXT))
1646   Вызывает JointMap.Add(TPair<ar_hand_skeleton_joint_name_t,XrHandJointEXT>(ar_hand_skeleton_joint_name_little_finger_knuckle, XR_HAND_JOINT_LITTLE_PROXIMAL_EXT))
1647   Вызывает JointMap.Add(TPair<ar_hand_skeleton_joint_name_t,XrHandJointEXT>(ar_hand_skeleton_joint_name_little_finger_intermediate_base, XR_HAND_JOINT_LITTLE_INTERMEDIATE_EXT))
1648   Вызывает JointMap.Add(TPair<ar_hand_skeleton_joint_name_t,XrHandJointEXT>(ar_hand_skeleton_joint_name_little_finger_intermediate_tip, XR_HAND_JOINT_LITTLE_DISTAL_EXT))
1649   Вызывает JointMap.Add(TPair<ar_hand_skeleton_joint_name_t,XrHandJointEXT>(ar_hand_skeleton_joint_name_little_finger_tip, XR_HAND_JOINT_LITTLE_TIP_EXT))
1654 Объявляет — FOXRVisionOSHandTracker& LeftHandTracker = GetHandTracker(XR_HAND_LEFT_EXT);
1655 Объявляет — FOXRVisionOSHandTracker& RightHandTracker = GetHandTracker(XR_HAND_RIGHT_EXT);
1656 Записывает в LeftHandTracker.Anchor значение ar_hand_anchor_create()
1657 Записывает в RightHandTracker.Anchor значение ar_hand_anchor_create()
```

<a id="sym-24210"></a>

## FOXRVisionOSSession::SyncHandTracking

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.cpp, строка 1660 · function

```
void FOXRVisionOSSession::SyncHandTracking()
```

AST · строки 1660–1745

```
1664 Объявляет — FOXRVisionOSHandTracker& LeftHandTracker = GetHandTracker(XR_HAND_LEFT_EXT);
1665 Объявляет — FOXRVisionOSHandTracker& RightHandTracker = GetHandTracker(XR_HAND_RIGHT_EXT);
1667 Объявляет — bool Success = ar_hand_tracking_provider_get_latest_anchors(ARKitHandTrackingProvider, LeftHandTracker.Anchor, RightHandTracker.Anchor);
1668 Если (Success == false)
1670   Завершает вызов без значения
1673 Объявляет — auto SyncHand = []( FOXRVisionOSHandTracker& HandTracker, const TArray<TPair<ar_hand_skeleton_joint_name_t,XrHandJointEXT>>& TheJointMap, bool bIsLeft) { HandTracker.bIsActive = true; bool bHandTracked = ar_trackable_anchor_is_tracked(HandTracker.Anchor); if (bHandTracked) { HandTracker.HandTransform = ar_anchor_get_origin_from_anchor_transform(HandTracker.Anchor); } // The left hand's joints are all flipped vs the openxr spec, we need to rotate them 180 degrees around z.
		const simd_float4x4 Transform180Z = simd_diagonal_matrix(simd_make_float4(-1,-1,1,1));

		ar_hand_skeleton_t Skeleton = ar_hand_anchor_get_hand_skeleton(HandTracker.Anchor);
		for(auto& Pair : TheJointMap)
		{
			ar_skeleton_joint_t Joint = ar_hand_skeleton_get_joint_named(Skeleton, Pair.Key);
			simd_float4x4& JointLocalTransform = HandTracker.JointLocalTransforms[Pair.Value];
			XrHandJointLocationEXT& JointLocation = HandTracker.JointLocations[Pair.Value];
			
			bool bIsTracked = ar_skeleton_joint_is_tracked(Joint);
			if (bIsTracked) 
			{
				JointLocation.locationFlags = XR_SPACE_LOCATION_POSITION_VALID_BIT | XR_SPACE_LOCATION_ORIENTATION_VALID_BIT | XR_SPACE_LOCATION_POSITION_TRACKED_BIT | XR_SPACE_LOCATION_ORIENTATION_TRACKED_BIT;
			}
			else 
			{
				// Clear the tracked bits, but leave the valid bits and transforms as they are.  This means the joint is valid when it has been tracked once.
				JointLocation.locationFlags = JointLocation.locationFlags & (XR_SPACE_LOCATION_POSITION_VALID_BIT | XR_SPACE_LOCATION_ORIENTATION_VALID_BIT);
			}
			JointLocalTransform = ar_skeleton_joint_get_anchor_from_joint_transform(Joint); // Even untracked joints do get updates from their parent's positions. // We udpate the tracking space transform regardless of tracking status. If either the local transform or the hand transform have updated it is useful. If neither it doesn't really hurt.
			simd_float4x4 JointTrackingTransform = matrix_multiply(HandTracker.HandTransform, JointLocalTransform);
			if (bIsLeft) {
				JointTrackingTransform = matrix_multiply(JointTrackingTransform, Transform180Z);
			}
			JointLocation.pose = OXRVisionOS::ToXrPose(JointTrackingTransform);
			JointLocation.radius = 0.005f;  // In Meters. We could estimate this from the distance between joints and some allometric data about humans...
		}
		
		// Special case for the palm, which ARKit does not provide.
		{
			//We will take the Middle Finger Metacarpal as the rotation of the Palm.
			//We will average the Middle Finger Proximal and Middle Finger Metacarpal as the position of the Palm.
			//The palm's flags will be the & of the two other joints flags. //If one of the other bones is tracked and the other is not we might get an odd transform for the palm, but it will not be flagged as tracked. simd_float4x4& PalmJointLocalTransform = HandTracker.JointLocalTransforms[XR_HAND_JOINT_PALM_EXT]; const simd_float4x4& MiddleProximalJointLocalTransform = HandTracker.JointLocalTransforms[XR_HAND_JOINT_MIDDLE_PROXIMAL_EXT]; const simd_float4x4& MiddleMetacarpalJointLocalTransform = HandTracker.JointLocalTransforms[XR_HAND_JOINT_MIDDLE_METACARPAL_EXT]; PalmJointLocalTransform = MiddleMetacarpalJointLocalTransform; PalmJointLocalTransform.columns[3][0] = (MiddleProximalJointLocalTransform.columns[3][0] + MiddleMetacarpalJointLocalTransform.columns[3][0]) * 0.5f; PalmJointLocalTransform.columns[3][1] = (MiddleProximalJointLocalTransform.columns[3][1] + MiddleMetacarpalJointLocalTransform.columns[3][1]) * 0.5f; PalmJointLocalTransform.columns[3][2] = (MiddleProximalJointLocalTransform.columns[3][2] + MiddleMetacarpalJointLocalTransform.columns[3][2]) * 0.5f; simd_float4x4 JointTrackingTransform = matrix_multiply(HandTracker.HandTransform, PalmJointLocalTransform); if (bIsLeft) { JointTrackingTransform = matrix_multiply(JointTrackingTransform, Transform180Z); } XrHandJointLocationEXT& PalmJoint = HandTracker.JointLocations[XR_HAND_JOINT_PALM_EXT]; XrHandJointLocationEXT& MiddleProximalJoint = HandTracker.JointLocations[XR_HAND_JOINT_MIDDLE_PROXIMAL_EXT]; XrHandJointLocationEXT& MiddleMetacarpalJoint = HandTracker.JointLocations[XR_HAND_JOINT_MIDDLE_METACARPAL_EXT]; PalmJoint.locationFlags = MiddleProximalJoint.locationFlags & MiddleMetacarpalJoint.locationFlags; PalmJoint.pose = OXRVisionOS::ToXrPose(JointTrackingTransform); PalmJoint.radius = 0.005f; // In Meters. We could estimate this from the distance between joints and some allometric data about humans... } };
1743 Вызывает SyncHand(LeftHandTracker, JointMap, true)
1744 Вызывает SyncHand(RightHandTracker, JointMap, false)
```

<a id="sym-24211"></a>

## FOXRVisionOSSession::SyncHandTracking::__anonfdce7c320802

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.cpp, строка 1674 · function

```
FOXRVisionOSSession::SyncHandTracking::__anonfdce7c320802( FOXRVisionOSHandTracker& HandTracker, const TArray<TPair<ar_hand_skeleton_joint_name_t,XrHandJointEXT>>& TheJointMap, bool bIsLeft)
```

Лямбда AST · строки 1674–1741

```
1673 Захват лямбды — []
1675 Записывает в HandTracker.bIsActive значение true
1677 Объявляет — bool bHandTracked = ar_trackable_anchor_is_tracked(HandTracker.Anchor);
1678 Если (bHandTracked)
1680   Записывает в HandTracker.HandTransform значение ar_anchor_get_origin_from_anchor_transform(HandTracker.Anchor)
1684 Объявляет — const simd_float4x4 Transform180Z = simd_diagonal_matrix(simd_make_float4(-1,-1,1,1));
1686 Объявляет — ar_hand_skeleton_t Skeleton = ar_hand_anchor_get_hand_skeleton(HandTracker.Anchor);
1687 Перебор — for(auto& Pair : TheJointMap)
1689   Объявляет — ar_skeleton_joint_t Joint = ar_hand_skeleton_get_joint_named(Skeleton, Pair.Key);
1690   Объявляет — simd_float4x4& JointLocalTransform = HandTracker.JointLocalTransforms[Pair.Value];
1691   Объявляет — XrHandJointLocationEXT& JointLocation = HandTracker.JointLocations[Pair.Value];
1693   Объявляет — bool bIsTracked = ar_skeleton_joint_is_tracked(Joint);
1694   Если (bIsTracked)
1696     Записывает в JointLocation.locationFlags значение XR_SPACE_LOCATION_POSITION_VALID_BIT | XR_SPACE_LOCATION_ORIENTATION_VALID_BIT | XR_SPACE_LOCATION_POSITION_TRACKED_BIT | XR_SPACE_LOCATION_ORIENTATION_TRACKED_BIT
1698   Иначе
1701     Записывает в JointLocation.locationFlags значение JointLocation.locationFlags & (XR_SPACE_LOCATION_POSITION_VALID_BIT | XR_SPACE_LOCATION_ORIENTATION_VALID_BIT)
1703   Записывает в JointLocalTransform значение ar_skeleton_joint_get_anchor_from_joint_transform(Joint)
1706   Объявляет — simd_float4x4 JointTrackingTransform = matrix_multiply(HandTracker.HandTransform, JointLocalTransform);
1707   Если (bIsLeft)
1708     Записывает в JointTrackingTransform значение matrix_multiply(JointTrackingTransform, Transform180Z)
1710   Записывает в JointLocation.pose значение OXRVisionOS::ToXrPose(JointTrackingTransform)
1711   Записывает в JointLocation.radius значение 0.005f
1720 Объявляет — simd_float4x4& PalmJointLocalTransform = HandTracker.JointLocalTransforms[XR_HAND_JOINT_PALM_EXT];
1721 Объявляет — const simd_float4x4& MiddleProximalJointLocalTransform = HandTracker.JointLocalTransforms[XR_HAND_JOINT_MIDDLE_PROXIMAL_EXT];
1722 Объявляет — const simd_float4x4& MiddleMetacarpalJointLocalTransform = HandTracker.JointLocalTransforms[XR_HAND_JOINT_MIDDLE_METACARPAL_EXT];
1723 Записывает в PalmJointLocalTransform значение MiddleMetacarpalJointLocalTransform
1724 Записывает в PalmJointLocalTransform.columns[3][0] значение (MiddleProximalJointLocalTransform.columns[3][0] + MiddleMetacarpalJointLocalTransform.columns[3][0]) * 0.5f
1725 Записывает в PalmJointLocalTransform.columns[3][1] значение (MiddleProximalJointLocalTransform.columns[3][1] + MiddleMetacarpalJointLocalTransform.columns[3][1]) * 0.5f
1726 Записывает в PalmJointLocalTransform.columns[3][2] значение (MiddleProximalJointLocalTransform.columns[3][2] + MiddleMetacarpalJointLocalTransform.columns[3][2]) * 0.5f
1728 Объявляет — simd_float4x4 JointTrackingTransform = matrix_multiply(HandTracker.HandTransform, PalmJointLocalTransform);
1729 Если (bIsLeft)
1730   Записывает в JointTrackingTransform значение matrix_multiply(JointTrackingTransform, Transform180Z)
1733 Объявляет — XrHandJointLocationEXT& PalmJoint = HandTracker.JointLocations[XR_HAND_JOINT_PALM_EXT];
1734 Объявляет — XrHandJointLocationEXT& MiddleProximalJoint = HandTracker.JointLocations[XR_HAND_JOINT_MIDDLE_PROXIMAL_EXT];
1735 Объявляет — XrHandJointLocationEXT& MiddleMetacarpalJoint = HandTracker.JointLocations[XR_HAND_JOINT_MIDDLE_METACARPAL_EXT];
1736 Записывает в PalmJoint.locationFlags значение MiddleProximalJoint.locationFlags & MiddleMetacarpalJoint.locationFlags
1737 Записывает в PalmJoint.pose значение OXRVisionOS::ToXrPose(JointTrackingTransform)
1738 Записывает в PalmJoint.radius значение 0.005f
```

<a id="sym-24212"></a>

## FOXRVisionOSSession::Create

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.h, строка 32 · prototype

```
XrResult FOXRVisionOSSession::Create(TSharedPtr<FOXRVisionOSSession,ESPMode::ThreadSafe> & OutSession,const XrSessionCreateInfo * createInfo,FOXRVisionOSInstance * Instance)
```

[Разбор связанной реализации](symbols-0025.md#sym-24153)

<a id="sym-24213"></a>

## FOXRVisionOSSession::FOXRVisionOSSession

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.h, строка 33 · prototype

```
FOXRVisionOSSession::FOXRVisionOSSession(const XrSessionCreateInfo * createInfo,FOXRVisionOSInstance * Instance)
```

[Разбор связанной реализации](symbols-0025.md#sym-24154)

<a id="sym-24214"></a>

## FOXRVisionOSSession::~FOXRVisionOSSession

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.h, строка 34 · prototype

```
FOXRVisionOSSession::~FOXRVisionOSSession()
```

[Разбор связанной реализации](symbols-0025.md#sym-24156)

<a id="sym-24215"></a>

## FOXRVisionOSSession::XrDestroySession

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.h, строка 35 · prototype

```
XrResult FOXRVisionOSSession::XrDestroySession()
```

[Разбор связанной реализации](symbols-0025.md#sym-24159)

<a id="sym-24216"></a>

## FOXRVisionOSSession::XrEnumerateReferenceSpaces

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.h, строка 37 · prototype

```
XrResult FOXRVisionOSSession::XrEnumerateReferenceSpaces(uint32_t spaceCapacityInput,uint32_t * spaceCountOutput,XrReferenceSpaceType * spaces)
```

[Разбор связанной реализации](symbols-0025.md#sym-24160)

<a id="sym-24217"></a>

## FOXRVisionOSSession::XrCreateReferenceSpace

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.h, строка 42 · prototype

```
XrResult FOXRVisionOSSession::XrCreateReferenceSpace(const XrReferenceSpaceCreateInfo * createInfo,XrSpace * space)
```

[Разбор связанной реализации](symbols-0025.md#sym-24161)

<a id="sym-24218"></a>

## FOXRVisionOSSession::XrGetReferenceSpaceBoundsRect

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.h, строка 46 · prototype

```
XrResult FOXRVisionOSSession::XrGetReferenceSpaceBoundsRect(XrReferenceSpaceType referenceSpaceType,XrExtent2Df * bounds)
```

[Разбор связанной реализации](symbols-0025.md#sym-24162)

<a id="sym-24219"></a>

## FOXRVisionOSSession::XrCreateActionSpace

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.h, строка 50 · prototype

```
XrResult FOXRVisionOSSession::XrCreateActionSpace(const XrActionSpaceCreateInfo * createInfo,XrSpace * space)
```

[Разбор связанной реализации](symbols-0025.md#sym-24163)

<a id="sym-24220"></a>

## FOXRVisionOSSession::ToFOXRVisionOSSpace

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.h, строка 54 · prototype

```
const FOXRVisionOSSpace * FOXRVisionOSSession::ToFOXRVisionOSSpace(const XrSpace & Space)
```

[Разбор связанной реализации](symbols-0025.md#sym-24164)

<a id="sym-24221"></a>

## FOXRVisionOSSession::DestroySpace

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.h, строка 56 · prototype

```
XrResult FOXRVisionOSSession::DestroySpace(FOXRVisionOSSpace * Space)
```

[Разбор связанной реализации](symbols-0025.md#sym-24166)

<a id="sym-24222"></a>

## FOXRVisionOSSession::XrEnumerateSwapchainFormats

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.h, строка 59 · prototype

```
XrResult FOXRVisionOSSession::XrEnumerateSwapchainFormats(uint32_t formatCapacityInput,uint32_t * formatCountOutput,int64_t * formats)
```

[Разбор связанной реализации](symbols-0025.md#sym-24168)

<a id="sym-24223"></a>

## FOXRVisionOSSession::XrCreateSwapchain

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.h, строка 64 · prototype

```
XrResult FOXRVisionOSSession::XrCreateSwapchain(const XrSwapchainCreateInfo * createInfo,XrSwapchain * swapchain)
```

[Разбор связанной реализации](symbols-0025.md#sym-24169)

<a id="sym-24224"></a>

## FOXRVisionOSSession::DestroySwapchain

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.h, строка 68 · prototype

```
XrResult FOXRVisionOSSession::DestroySwapchain(FOXRVisionOSSwapchain * Swapchain)
```

[Разбор связанной реализации](symbols-0025.md#sym-24170)

<a id="sym-24225"></a>

## FOXRVisionOSSession::XrAttachSessionActionSets

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.h, строка 71 · prototype

```
XrResult FOXRVisionOSSession::XrAttachSessionActionSets(const XrSessionActionSetsAttachInfo * attachInfo)
```

[Разбор связанной реализации](symbols-0025.md#sym-24172)

<a id="sym-24226"></a>

## FOXRVisionOSSession::XrGetCurrentInteractionProfile

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.h, строка 74 · prototype

```
XrResult FOXRVisionOSSession::XrGetCurrentInteractionProfile(XrPath topLevelUserPath,XrInteractionProfileState * interactionProfile)
```

[Разбор связанной реализации](symbols-0025.md#sym-24173)

<a id="sym-24227"></a>

## FOXRVisionOSSession::XrGetActionStateBoolean

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.h, строка 78 · prototype

```
XrResult FOXRVisionOSSession::XrGetActionStateBoolean(const XrActionStateGetInfo * getInfo,XrActionStateBoolean * state)
```

[Разбор связанной реализации](symbols-0025.md#sym-24174)

<a id="sym-24228"></a>

## FOXRVisionOSSession::XrGetActionStateFloat

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.h, строка 82 · prototype

```
XrResult FOXRVisionOSSession::XrGetActionStateFloat(const XrActionStateGetInfo * getInfo,XrActionStateFloat * state)
```

[Разбор связанной реализации](symbols-0025.md#sym-24175)

<a id="sym-24229"></a>

## FOXRVisionOSSession::XrGetActionStateVector2f

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.h, строка 86 · prototype

```
XrResult FOXRVisionOSSession::XrGetActionStateVector2f(const XrActionStateGetInfo * getInfo,XrActionStateVector2f * state)
```

[Разбор связанной реализации](symbols-0025.md#sym-24176)

<a id="sym-24230"></a>

## FOXRVisionOSSession::XrGetActionStatePose

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.h, строка 90 · prototype

```
XrResult FOXRVisionOSSession::XrGetActionStatePose(const XrActionStateGetInfo * getInfo,XrActionStatePose * state)
```

[Разбор связанной реализации](symbols-0025.md#sym-24177)

<a id="sym-24231"></a>

## FOXRVisionOSSession::XrSyncActions

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.h, строка 94 · prototype

```
XrResult FOXRVisionOSSession::XrSyncActions(const XrActionsSyncInfo * syncInfo)
```

[Разбор связанной реализации](symbols-0025.md#sym-24178)

<a id="sym-24232"></a>

## FOXRVisionOSSession::XrEnumerateBoundSourcesForAction

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.h, строка 97 · prototype

```
XrResult FOXRVisionOSSession::XrEnumerateBoundSourcesForAction(const XrBoundSourcesForActionEnumerateInfo * enumerateInfo,uint32_t sourceCapacityInput,uint32_t * sourceCountOutput,XrPath * sources)
```

[Разбор связанной реализации](symbols-0025.md#sym-24179)

<a id="sym-24233"></a>

## FOXRVisionOSSession::XrApplyHapticFeedback

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.h, строка 103 · prototype

```
XrResult FOXRVisionOSSession::XrApplyHapticFeedback(const XrHapticActionInfo * hapticActionInfo,const XrHapticBaseHeader * hapticFeedback)
```

[Разбор связанной реализации](symbols-0025.md#sym-24180)

<a id="sym-24234"></a>

## FOXRVisionOSSession::XrStopHapticFeedback

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.h, строка 107 · prototype

```
XrResult FOXRVisionOSSession::XrStopHapticFeedback(const XrHapticActionInfo * hapticActionInfo)
```

[Разбор связанной реализации](symbols-0025.md#sym-24181)

<a id="sym-24235"></a>

## FOXRVisionOSSession::XrBeginSession

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.h, строка 110 · prototype

```
XrResult FOXRVisionOSSession::XrBeginSession(const XrSessionBeginInfo * beginInfo)
```

[Разбор связанной реализации](symbols-0025.md#sym-24182)

<a id="sym-24236"></a>

## FOXRVisionOSSession::XrEndSession

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.h, строка 113 · prototype

```
XrResult FOXRVisionOSSession::XrEndSession()
```

[Разбор связанной реализации](symbols-0025.md#sym-24183)

<a id="sym-24237"></a>

## FOXRVisionOSSession::EndSessionInternal

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.h, строка 115 · prototype

```
void FOXRVisionOSSession::EndSessionInternal()
```

[Разбор связанной реализации](symbols-0025.md#sym-24184)

<a id="sym-24238"></a>

## FOXRVisionOSSession::XrRequestExitSession

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.h, строка 117 · prototype

```
XrResult FOXRVisionOSSession::XrRequestExitSession()
```

[Разбор связанной реализации](symbols-0025.md#sym-24185)

<a id="sym-24239"></a>

## FOXRVisionOSSession::XrWaitFrame

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.h, строка 119 · prototype

```
XrResult FOXRVisionOSSession::XrWaitFrame(const XrFrameWaitInfo * frameWaitInfo,XrFrameState * frameState)
```

[Разбор связанной реализации](symbols-0025.md#sym-24186)

<a id="sym-24240"></a>

## FOXRVisionOSSession::OnBeginRendering_GameThread

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.h, строка 123 · prototype

```
void FOXRVisionOSSession::OnBeginRendering_GameThread()
```

[Разбор связанной реализации](symbols-0025.md#sym-24188)

<a id="sym-24241"></a>

## FOXRVisionOSSession::OnBeginRendering_RenderThread_PreDeviceLocationUpdate

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.h, строка 125 · prototype

```
void FOXRVisionOSSession::OnBeginRendering_RenderThread_PreDeviceLocationUpdate()
```

[Разбор связанной реализации](symbols-0025.md#sym-24189)

<a id="sym-24242"></a>

## FOXRVisionOSSession::OnBeginFrame_RHIThread

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.h, строка 127 · prototype

```
void FOXRVisionOSSession::OnBeginFrame_RHIThread(FRHICommandListImmediate * InRHICommandList)
```

Реализация для этой записи пока не установлена.

<a id="sym-24243"></a>

## FOXRVisionOSSession::XrBeginFrame

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.h, строка 129 · prototype

```
XrResult FOXRVisionOSSession::XrBeginFrame(const XrFrameBeginInfo * frameBeginInfo)
```

[Разбор связанной реализации](symbols-0025.md#sym-24191)

<a id="sym-24244"></a>

## FOXRVisionOSSession::XrEndFrame

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.h, строка 132 · prototype

```
XrResult FOXRVisionOSSession::XrEndFrame(const XrFrameEndInfo * frameEndInfo)
```

[Разбор связанной реализации](symbols-0025.md#sym-24194)

<a id="sym-24245"></a>

## FOXRVisionOSSession::XrLocateViews

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.h, строка 135 · prototype

```
XrResult FOXRVisionOSSession::XrLocateViews(const XrViewLocateInfo * viewLocateInfo,XrViewState * viewState,uint32_t viewCapacityInput,uint32_t * viewCountOutput,XrView * views)
```

[Разбор связанной реализации](symbols-0025.md#sym-24195)

<a id="sym-24246"></a>

## FOXRVisionOSSession::XrCreateHandTrackerEXT

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.h, строка 142 · prototype

```
XrResult FOXRVisionOSSession::XrCreateHandTrackerEXT(const XrHandTrackerCreateInfoEXT * createInfo,XrHandTrackerEXT * handTracker)
```

[Разбор связанной реализации](symbols-0025.md#sym-24206)

<a id="sym-24247"></a>

## FOXRVisionOSSession::GetCurrentTime

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.h, строка 146 · prototype

```
XrTime FOXRVisionOSSession::GetCurrentTime() const
```

[Разбор связанной реализации](symbols-0025.md#sym-24199)

<a id="sym-24248"></a>

## FOXRVisionOSSession::SetSessionState

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.h, строка 148 · prototype

```
void FOXRVisionOSSession::SetSessionState(XrSessionState NewState)
```

[Разбор связанной реализации](symbols-0025.md#sym-24200)

<a id="sym-24249"></a>

## FOXRVisionOSSession::GetSessionState

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.h, строка 149 · function

```
XrSessionState FOXRVisionOSSession::GetSessionState() const
```

AST · строки 149–149

```
149 Возвращает SessionState
```

<a id="sym-24250"></a>

## FOXRVisionOSSession::IsSessionRunning

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.h, строка 151 · prototype

```
bool FOXRVisionOSSession::IsSessionRunning() const
```

[Разбор связанной реализации](symbols-0025.md#sym-24201)

<a id="sym-24251"></a>

## FOXRVisionOSSession::GetTrackerChecked

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.h, строка 153 · function

```
FOXRVisionOSTracker & FOXRVisionOSSession::GetTrackerChecked() const
```

Границы Ctags · строки 153–153

```
153 Вызывает check(Tracker.IsValid())
153 Возвращает *Tracker
```

<a id="sym-24252"></a>

## FOXRVisionOSSession::RenderToGameFrameStateRead

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.h, строка 182 · prototype

```
void FOXRVisionOSSession::RenderToGameFrameStateRead(FPipelinedFrameState & InOutFrameState)
```

[Разбор связанной реализации](symbols-0025.md#sym-24204)

<a id="sym-24253"></a>

## FOXRVisionOSSession::RenderToGameFrameStateWrite

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.h, строка 183 · prototype

```
void FOXRVisionOSSession::RenderToGameFrameStateWrite(const FPipelinedFrameState & FrameState)
```

[Разбор связанной реализации](symbols-0025.md#sym-24205)

<a id="sym-24254"></a>

## FOXRVisionOSSession::GetPipelinedFrameStateForThread

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.h, строка 185 · prototype

```
const FPipelinedFrameState & FOXRVisionOSSession::GetPipelinedFrameStateForThread() const
```

Реализация для этой записи пока не установлена.

<a id="sym-24255"></a>

## FOXRVisionOSSession::GetPipelinedFrameStateForThread

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.h, строка 186 · prototype

```
FPipelinedFrameState & FOXRVisionOSSession::GetPipelinedFrameStateForThread()
```

[Разбор связанной реализации](symbols-0025.md#sym-24203)

<a id="sym-24256"></a>

## FOXRVisionOSSession::GetHMDTransform

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.h, строка 187 · prototype

```
void FOXRVisionOSSession::GetHMDTransform(XrTime DisplayTime,FTransform & OutTransform,XrSpaceLocationFlags & OutLocationFlags)
```

[Разбор связанной реализации](symbols-0025.md#sym-24196)

<a id="sym-24257"></a>

## FOXRVisionOSSession::GetTransformForButton

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.h, строка 188 · prototype

```
void FOXRVisionOSSession::GetTransformForButton(EOXRVisionOSControllerButton Button,XrTime DisplayTime,FTransform & OutTransform,XrSpaceLocationFlags & OutLocationFlags,FVector & OutLinearVelocity,FVector & OutAngularVelocity,XrSpaceVelocityFlags & OutVelocityFlags)
```

[Разбор связанной реализации](symbols-0025.md#sym-24197)

<a id="sym-24258"></a>

## FOXRVisionOSSession::SetTriggerEffectVRControllers

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.h, строка 189 · prototype

```
void FOXRVisionOSSession::SetTriggerEffectVRControllers(int32 ControllerId,const FInputDeviceProperty * Property)
```

Реализация для этой записи пока не установлена.

<a id="sym-24259"></a>

## FOXRVisionOSSession::OnPostSyncActions

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.h, строка 191 · prototype

```
void FOXRVisionOSSession::OnPostSyncActions()
```

[Разбор связанной реализации](symbols-0025.md#sym-24198)

Комментарий исходника

```
FOpenXRInput::Tick, game thread, after xrSyncActions
```

<a id="sym-24260"></a>

## FOXRVisionOSSession::LocateViewInfoIndexAdvance

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.h, строка 201 · function

```
void FOXRVisionOSSession::LocateViewInfoIndexAdvance()
```

AST · строки 201–201

```
201 Операция — ++PipelinedFrameStateGame.LocateViewInfoBufferIndex
```

<a id="sym-24261"></a>

## FOXRVisionOSSession::GetLocateViewInfo_GameThread

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.h, строка 202 · function

```
const FLocateViewInfo & FOXRVisionOSSession::GetLocateViewInfo_GameThread()
```

Границы Ctags · строки 202–202

```
202 Возвращает LocateViewInfoBuffer[(PipelinedFrameStateGame.LocateViewInfoBufferIndex - 1) % LocateViewInfoBufferLength]
```

<a id="sym-24262"></a>

## FOXRVisionOSSession::GetLocateViewInfo_RenderThread

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.h, строка 203 · function

```
FLocateViewInfo & FOXRVisionOSSession::GetLocateViewInfo_RenderThread()
```

Границы Ctags · строки 203–203

```
203 Возвращает LocateViewInfoBuffer[PipelinedFrameStateRendering.LocateViewInfoBufferIndex % LocateViewInfoBufferLength]
```

<a id="sym-24263"></a>

## FOXRVisionOSSession::OnWorldTickStart

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.h, строка 238 · prototype

```
void FOXRVisionOSSession::OnWorldTickStart(UWorld * World,ELevelTick TickType,float DeltaTime)
```

[Разбор связанной реализации](symbols-0025.md#sym-24155)

<a id="sym-24264"></a>

## FOXRVisionOSSession::WaitUntil

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.h, строка 241 · prototype

```
void FOXRVisionOSSession::WaitUntil()
```

[Разбор связанной реализации](symbols-0025.md#sym-24192)

<a id="sym-24265"></a>

## FOXRVisionOSSession::StartSubmission

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.h, строка 242 · prototype

```
void FOXRVisionOSSession::StartSubmission()
```

[Разбор связанной реализации](symbols-0025.md#sym-24193)

<a id="sym-24266"></a>

## FOXRVisionOSSession::FOXRVisionOSHandTracker::FOXRVisionOSHandTracker

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.h, строка 268 · function

```
FOXRVisionOSSession::FOXRVisionOSHandTracker::FOXRVisionOSHandTracker()
```

AST · строки 268–276

```
270 Записывает в HandTransform значение matrix_identity_float4x4
271 Цикл — for (int i = 0; i < XR_HAND_JOINT_COUNT_EXT; ++i)
273   Записывает в JointLocations[i].pose.orientation.w значение 1
274   Записывает в JointLocalTransforms[i] значение matrix_identity_float4x4
```

<a id="sym-24267"></a>

## FOXRVisionOSSession::FOXRVisionOSHandTracker::XrDestroyHandTrackerEXT

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.h, строка 277 · prototype

```
XrResult FOXRVisionOSSession::FOXRVisionOSHandTracker::XrDestroyHandTrackerEXT()
```

[Разбор связанной реализации](symbols-0025.md#sym-24207)

<a id="sym-24268"></a>

## FOXRVisionOSSession::FOXRVisionOSHandTracker::XrLocateHandJointsEXT

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.h, строка 279 · prototype

```
XrResult FOXRVisionOSSession::FOXRVisionOSHandTracker::XrLocateHandJointsEXT(const XrHandJointsLocateInfoEXT * locateInfo,XrHandJointLocationsEXT * locations)
```

[Разбор связанной реализации](symbols-0025.md#sym-24208)

<a id="sym-24269"></a>

## FOXRVisionOSSession::BeginHandTracking

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.h, строка 291 · prototype

```
void FOXRVisionOSSession::BeginHandTracking()
```

[Разбор связанной реализации](symbols-0025.md#sym-24209)

<a id="sym-24270"></a>

## FOXRVisionOSSession::GetHandTracker

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.h, строка 296 · function

```
FOXRVisionOSHandTracker & FOXRVisionOSSession::GetHandTracker(XrHandEXT Hand)
```

Границы Ctags · строки 296–296

```
296 Возвращает HandTrackers[Hand - 1]
```

<a id="sym-24271"></a>

## FOXRVisionOSSession::GetHandTracker

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.h, строка 297 · function

```
const FOXRVisionOSHandTracker & FOXRVisionOSSession::GetHandTracker(XrHandEXT Hand) const
```

Границы Ctags · строки 297–297

```
297 Возвращает HandTrackers[Hand - 1]
```

<a id="sym-24272"></a>

## FOXRVisionOSSession::ValidateXrHandTrackerEXT

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.h, строка 298 · function

```
bool FOXRVisionOSSession::ValidateXrHandTrackerEXT(XrHandTrackerEXT HandTracker)
```

AST · строки 298–298

```
298 Возвращает (((FOXRVisionOSHandTracker*)HandTracker) - ((FOXRVisionOSHandTracker*)&HandTrackers)) <= 1
```

<a id="sym-24273"></a>

## FOXRVisionOSSession::SyncHandTracking

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSession.h, строка 299 · prototype

```
void FOXRVisionOSSession::SyncHandTracking()
```

[Разбор связанной реализации](symbols-0025.md#sym-24210)

<a id="sym-24274"></a>

## FOXRVisionOSSpace::CreateActionSpace

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSpace.cpp, строка 13 · function

```
XrResult FOXRVisionOSSpace::CreateActionSpace(TSharedPtr<FOXRVisionOSSpace,ESPMode::ThreadSafe> & OutSpace,const XrActionSpaceCreateInfo * CreateInfo,FOXRVisionOSSession * Session)
```

AST · строки 13–44

```
15 Если (CreateInfo == nullptr || Session == nullptr)
17   Возвращает XrResult::XR_ERROR_VALIDATION_FAILURE
20 Если (CreateInfo->type != XR_TYPE_ACTION_SPACE_CREATE_INFO)
22   Возвращает XrResult::XR_ERROR_VALIDATION_FAILURE
25 Если (CreateInfo->action == XR_NULL_HANDLE)
27   Возвращает XrResult::XR_ERROR_HANDLE_INVALID
30 Объявляет — const FOXRVisionOSAction& Action = *((FOXRVisionOSAction*)CreateInfo->action);
31 Если (Action.GetActionType() != XR_ACTION_TYPE_POSE_INPUT)
33   Возвращает XR_ERROR_ACTION_TYPE_MISMATCH
36 Записывает в OutSpace значение MakeShared<FOXRVisionOSSpace, ESPMode::ThreadSafe>(CreateInfo, Session)
37 Если (OutSpace->bCreateFailed)
39   Записывает в OutSpace значение nullptr
40   Возвращает XrResult::XR_ERROR_RUNTIME_FAILURE
43 Возвращает XrResult::XR_SUCCESS
```

<a id="sym-24275"></a>

## FOXRVisionOSSpace::FOXRVisionOSSpace

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSpace.cpp, строка 46 · function

```
FOXRVisionOSSpace::FOXRVisionOSSpace(const XrActionSpaceCreateInfo * CreateInfo,FOXRVisionOSSession * InSession)
```

AST · строки 46–54

```
48 Записывает в Session значение InSession
50 Записывает в bIsReferenceSpace значение false
51 Записывает в Action значение CreateInfo->action
52 Записывает в SubactionPath значение CreateInfo->subactionPath
53 Записывает в Pose значение CreateInfo->poseInActionSpace
```

<a id="sym-24276"></a>

## FOXRVisionOSSpace::CreateReferenceSpace

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSpace.cpp, строка 56 · function

```
XrResult FOXRVisionOSSpace::CreateReferenceSpace(TSharedPtr<FOXRVisionOSSpace,ESPMode::ThreadSafe> & OutSpace,const XrReferenceSpaceCreateInfo * CreateInfo,FOXRVisionOSSession * Session)
```

AST · строки 56–76

```
58 Если (CreateInfo == nullptr || Session == nullptr)
60   Возвращает XrResult::XR_ERROR_VALIDATION_FAILURE
63 Если (CreateInfo->type != XR_TYPE_REFERENCE_SPACE_CREATE_INFO)
65   Возвращает XrResult::XR_ERROR_VALIDATION_FAILURE
68 Записывает в OutSpace значение MakeShared<FOXRVisionOSSpace, ESPMode::ThreadSafe>(CreateInfo, Session)
69 Если (OutSpace->bCreateFailed)
71   Записывает в OutSpace значение nullptr
72   Возвращает XrResult::XR_ERROR_RUNTIME_FAILURE
75 Возвращает XrResult::XR_SUCCESS
```

<a id="sym-24277"></a>

## FOXRVisionOSSpace::FOXRVisionOSSpace

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSpace.cpp, строка 78 · function

```
FOXRVisionOSSpace::FOXRVisionOSSpace(const XrReferenceSpaceCreateInfo * CreateInfo,FOXRVisionOSSession * InSession)
```

AST · строки 78–87

```
80 Записывает в Session значение InSession
82 Записывает в bIsReferenceSpace значение true
83 Записывает в ReferenceSpaceType значение CreateInfo->referenceSpaceType
84 Записывает в Pose значение CreateInfo->poseInReferenceSpace
85 Записывает в UEPose значение ToFTransform(Pose)
86 Записывает в UEPoseInverse значение UEPose.Inverse()
```

<a id="sym-24278"></a>

## FOXRVisionOSSpace::~FOXRVisionOSSpace

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSpace.cpp, строка 89 · function

```
FOXRVisionOSSpace::~FOXRVisionOSSpace()
```

AST · строки 89–95

```
91 Если (bCreateFailed)
93   Вызывает UE_LOGF(LogOXRVisionOS, Warning, "Destructing FOXRVisionOSSpace because create failed.")
```

<a id="sym-24279"></a>

## FOXRVisionOSSpace::XrDestroySpace

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSpace.cpp, строка 97 · function

```
XrResult FOXRVisionOSSpace::XrDestroySpace()
```

Возвращает результат Session->DestroySpace с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–101

```
100 Возвращает Session->DestroySpace(this)
```

<a id="sym-24280"></a>

## FOXRVisionOSSpace::XrLocateSpace

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSpace.cpp, строка 103 · function

```
XrResult FOXRVisionOSSpace::XrLocateSpace(XrSpace InBaseSpace,XrTime Time,XrSpaceLocation * Location)
```

AST · строки 103–207

```
108 Если (InBaseSpace == XR_NULL_HANDLE)
110   Возвращает XR_ERROR_HANDLE_INVALID
113 Объявляет — XrSpaceVelocity* Velocity = OpenXR::FindChainedStructByType<XrSpaceVelocity>(Location->next, (XrStructureType)XR_TYPE_SPACE_VELOCITY);
116 Если (Session->GetSessionState() != XrSessionState::XR_SESSION_STATE_FOCUSED)
118   Записывает в Location->locationFlags значение 0
119   Если (Velocity)
121     Записывает в Velocity->velocityFlags значение 0
124   Возвращает XrResult::XR_SUCCESS
127 Если (InBaseSpace == (XrSpace)this)
130   Записывает в Location->locationFlags значение XR_SPACE_LOCATION_ORIENTATION_VALID_BIT | XR_SPACE_LOCATION_POSITION_VALID_BIT | XR_SPACE_LOCATION_ORIENTATION_TRACKED_BIT | XR_SPACE_LOCATION_POSITION_TRACKED_BIT
134   Записывает в Location->pose значение XrPosefIdentity
136   Если (Velocity)
139     Записывает в Velocity->velocityFlags значение XR_SPACE_VELOCITY_LINEAR_VALID_BIT | XR_SPACE_VELOCITY_ANGULAR_VALID_BIT
140     Записывает в Velocity->linearVelocity значение OXRVisionOS::XrZeroVector
141     Записывает в Velocity->angularVelocity значение OXRVisionOS::XrZeroVector
146 Объявляет — FOXRVisionOSSpace& BaseSpace = *(FOXRVisionOSSpace*)InBaseSpace;
148 Если (IsSpaceRelativeToSameEntity(BaseSpace))
151   Записывает в Location->locationFlags значение XR_SPACE_LOCATION_ORIENTATION_VALID_BIT | XR_SPACE_LOCATION_POSITION_VALID_BIT | XR_SPACE_LOCATION_ORIENTATION_TRACKED_BIT | XR_SPACE_LOCATION_POSITION_TRACKED_BIT
156   Объявляет — FTransform Result = UEPose * BaseSpace.UEPoseInverse;
157   Записывает в Location->pose значение ToXrPose(Result)
159   Если (Velocity)
162     Записывает в Velocity->velocityFlags значение XR_SPACE_VELOCITY_LINEAR_VALID_BIT | XR_SPACE_VELOCITY_ANGULAR_VALID_BIT
163     Записывает в Velocity->linearVelocity значение OXRVisionOS::XrZeroVector
164     Записывает в Velocity->angularVelocity значение OXRVisionOS::XrZeroVector
167   Возвращает XrResult::XR_SUCCESS
170 Объявляет — FTransform MyTransform;
171 Объявляет — XrSpaceLocationFlags MyFlags = 0;
172 Объявляет — FVector MyLinearVelocity;
173 Объявляет — FVector MyAngularVelocity;
174 Объявляет — XrSpaceVelocityFlags MyVelocityFlags = 0;
176 Объявляет — FTransform TheirInverseTransform;
177 Объявляет — XrSpaceLocationFlags TheirFlags = 0;
178 Объявляет — FVector TheirInverseLinearVelocity;
179 Объявляет — FVector TheirInverseAngularVelocity;
180 Объявляет — XrSpaceVelocityFlags TheirVelocityFlags = 0;
182 Вызывает GetTransform(Time, MyTransform, MyFlags, MyLinearVelocity, MyAngularVelocity, MyVelocityFlags)
183 Вызывает BaseSpace.GetInverseTransform(Time, TheirInverseTransform, TheirFlags, TheirInverseLinearVelocity, TheirInverseAngularVelocity, TheirVelocityFlags)
184 Объявляет — FTransform Result = MyTransform * TheirInverseTransform;
185 Записывает в Location->pose значение ToXrPose(Result)
187 Записывает в Location->locationFlags значение MyFlags & TheirFlags
189 Если (Velocity)
191   Записывает в Velocity->velocityFlags значение 0
192   Если ((Location->locationFlags & XR_SPACE_LOCATION_ORIENTATION_VALID_BIT) && (MyVelocityFlags & XR_SPACE_VELOCITY_LINEAR_VALID_BIT) && (TheirVelocityFlags & XR_SPACE_VELOCITY_LINEAR_VALID_BIT))
194     Объявляет — FVector RelativeVelocity = MyLinearVelocity + TheirInverseLinearVelocity;
195     Записывает в Velocity->linearVelocity значение OXRVisionOS::ToXrVector3f(TheirInverseTransform.TransformVectorNoScale(RelativeVelocity))
196     Обновляет Velocity->velocityFlags операцией |= с XR_SPACE_VELOCITY_LINEAR_VALID_BIT
198   Если ((Location->locationFlags & XR_SPACE_LOCATION_ORIENTATION_VALID_BIT) && (MyVelocityFlags & XR_SPACE_VELOCITY_ANGULAR_VALID_BIT) && (TheirVelocityFlags & XR_SPACE_VELOCITY_ANGULAR_VALID_BIT))
200     Объявляет — FVector RelativeAngularVelocity = MyAngularVelocity + TheirInverseAngularVelocity;
201     Записывает в Velocity->angularVelocity значение OXRVisionOS::ToXrVector3f(TheirInverseTransform.TransformVectorNoScale(RelativeAngularVelocity))
202     Обновляет Velocity->velocityFlags операцией |= с XR_SPACE_VELOCITY_ANGULAR_VALID_BIT
206 Возвращает XrResult::XR_SUCCESS
```

<a id="sym-24281"></a>

## FOXRVisionOSSpace::IsSpaceRelativeToSameEntity

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSpace.cpp, строка 209 · function

```
bool FOXRVisionOSSpace::IsSpaceRelativeToSameEntity(FOXRVisionOSSpace & OtherSpace) const
```

AST · строки 209–225

```
211 Если (bIsReferenceSpace != OtherSpace.bIsReferenceSpace)
213   Возвращает false
216 Если (bIsReferenceSpace)
218   Возвращает ReferenceSpaceType == OtherSpace.ReferenceSpaceType
220 Иначе
223   Возвращает Action == OtherSpace.Action
```

<a id="sym-24282"></a>

## FOXRVisionOSSpace::GetTransform

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSpace.cpp, строка 226 · function

```
void FOXRVisionOSSpace::GetTransform(XrTime DisplayTime,FTransform & OutTransform,XrSpaceLocationFlags & OutLocationFlags,FVector & OutLinearVelocity,FVector & OutAngularVelocity,XrSpaceVelocityFlags & OutVelocityFlags)
```

AST · строки 226–313

```
228 Записывает в OutLocationFlags значение 0
230 Если (bIsReferenceSpace)
232   Выбор ветви — switch (ReferenceSpaceType)
234     Ветка XR_REFERENCE_SPACE_TYPE_VIEW
238       Записывает в OutLocationFlags значение XR_SPACE_LOCATION_ORIENTATION_VALID_BIT | XR_SPACE_LOCATION_POSITION_VALID_BIT | XR_SPACE_LOCATION_ORIENTATION_TRACKED_BIT | XR_SPACE_LOCATION_POSITION_TRACKED_BIT
242       Вызывает Session->GetHMDTransform(DisplayTime, OutTransform, OutLocationFlags)
243       Записывает в OutVelocityFlags значение 0
244       Записывает в OutLinearVelocity значение FVector::ZeroVector
245       Записывает в OutAngularVelocity значение FVector::ZeroVector
246       Завершает вызов без значения
248     Ветка XR_REFERENCE_SPACE_TYPE_LOCAL
251       Записывает в OutLocationFlags значение XR_SPACE_LOCATION_ORIENTATION_VALID_BIT | XR_SPACE_LOCATION_POSITION_VALID_BIT | XR_SPACE_LOCATION_ORIENTATION_TRACKED_BIT | XR_SPACE_LOCATION_POSITION_TRACKED_BIT
255       Записывает в OutTransform значение UEPose
256       Записывает в OutVelocityFlags значение XR_SPACE_VELOCITY_LINEAR_VALID_BIT | XR_SPACE_VELOCITY_ANGULAR_VALID_BIT
257       Записывает в OutLinearVelocity значение FVector::ZeroVector
258       Записывает в OutAngularVelocity значение FVector::ZeroVector
259       Завершает вызов без значения
261     Ветка XR_REFERENCE_SPACE_TYPE_LOCAL_FLOOR
264       Записывает в OutLocationFlags значение XR_SPACE_LOCATION_ORIENTATION_VALID_BIT | XR_SPACE_LOCATION_POSITION_VALID_BIT | XR_SPACE_LOCATION_ORIENTATION_TRACKED_BIT | XR_SPACE_LOCATION_POSITION_TRACKED_BIT
268       Записывает в OutTransform значение UEPose
269       Записывает в OutVelocityFlags значение XR_SPACE_VELOCITY_LINEAR_VALID_BIT | XR_SPACE_VELOCITY_ANGULAR_VALID_BIT
270       Записывает в OutLinearVelocity значение FVector::ZeroVector
271       Записывает в OutAngularVelocity значение FVector::ZeroVector
272       Завершает вызов без значения
296     Ветка default
298       Вызывает check(false)
299       Завершает вызов без значения
302 Иначе
305   Вызывает check(Action != XR_NULL_HANDLE)
307   Объявляет — FOXRVisionOSAction* TheAction = (FOXRVisionOSAction*)Action;
310   Объявляет — EOXRVisionOSControllerButton Button = TheAction->GetPoseButton(SubactionPath);
311   Вызывает Session->GetTransformForButton(Button, DisplayTime, OutTransform, OutLocationFlags, OutLinearVelocity, OutAngularVelocity, OutVelocityFlags)
```

<a id="sym-24283"></a>

## FOXRVisionOSSpace::GetInverseTransform

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSpace.cpp, строка 315 · function

```
void FOXRVisionOSSpace::GetInverseTransform(XrTime Time,FTransform & OutTransform,XrSpaceLocationFlags & OutLocationFlags,FVector & OutLinearVelocity,FVector & OutAngularVelocity,XrSpaceVelocityFlags & OutVelocityFlags)
```

AST · строки 315–342

```
317 Если (bIsReferenceSpace && (ReferenceSpaceType == XR_REFERENCE_SPACE_TYPE_LOCAL))
320   Записывает в OutLocationFlags значение XR_SPACE_LOCATION_ORIENTATION_VALID_BIT | XR_SPACE_LOCATION_POSITION_VALID_BIT | XR_SPACE_LOCATION_ORIENTATION_TRACKED_BIT | XR_SPACE_LOCATION_POSITION_TRACKED_BIT
324   Записывает в OutTransform значение UEPoseInverse
325   Записывает в OutVelocityFlags значение XR_SPACE_VELOCITY_LINEAR_VALID_BIT | XR_SPACE_VELOCITY_ANGULAR_VALID_BIT
326   Записывает в OutLinearVelocity значение FVector::ZeroVector
327   Записывает в OutAngularVelocity значение FVector::ZeroVector
329 Иначе
331   Вызывает GetTransform(Time, OutTransform, OutLocationFlags, OutLinearVelocity, OutAngularVelocity, OutVelocityFlags)
332   Записывает в OutTransform значение OutTransform.Inverse()
333   Если (OutVelocityFlags & XR_SPACE_VELOCITY_LINEAR_VALID_BIT)
335     Записывает в OutLinearVelocity значение -OutLinearVelocity
337   Если (OutVelocityFlags & XR_SPACE_VELOCITY_LINEAR_VALID_BIT)
339     Записывает в OutAngularVelocity значение -OutAngularVelocity
```

<a id="sym-24284"></a>

## FOXRVisionOSSpace::CreateActionSpace

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSpace.h, строка 14 · prototype

```
XrResult FOXRVisionOSSpace::CreateActionSpace(TSharedPtr<FOXRVisionOSSpace,ESPMode::ThreadSafe> & OutSpace,const XrActionSpaceCreateInfo * createInfo,FOXRVisionOSSession * Session)
```

[Разбор связанной реализации](symbols-0025.md#sym-24274)

<a id="sym-24285"></a>

## FOXRVisionOSSpace::FOXRVisionOSSpace

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSpace.h, строка 15 · prototype

```
FOXRVisionOSSpace::FOXRVisionOSSpace(const XrActionSpaceCreateInfo * createInfo,FOXRVisionOSSession * Session)
```

[Разбор связанной реализации](symbols-0025.md#sym-24275)

<a id="sym-24286"></a>

## FOXRVisionOSSpace::CreateReferenceSpace

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSpace.h, строка 16 · prototype

```
XrResult FOXRVisionOSSpace::CreateReferenceSpace(TSharedPtr<FOXRVisionOSSpace,ESPMode::ThreadSafe> & OutSpace,const XrReferenceSpaceCreateInfo * createInfo,FOXRVisionOSSession * Session)
```

[Разбор связанной реализации](symbols-0025.md#sym-24276)

<a id="sym-24287"></a>

## FOXRVisionOSSpace::FOXRVisionOSSpace

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSpace.h, строка 17 · prototype

```
FOXRVisionOSSpace::FOXRVisionOSSpace(const XrReferenceSpaceCreateInfo * createInfo,FOXRVisionOSSession * Session)
```

[Разбор связанной реализации](symbols-0025.md#sym-24277)

<a id="sym-24288"></a>

## FOXRVisionOSSpace::~FOXRVisionOSSpace

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSpace.h, строка 18 · prototype

```
FOXRVisionOSSpace::~FOXRVisionOSSpace()
```

[Разбор связанной реализации](symbols-0025.md#sym-24278)

<a id="sym-24289"></a>

## FOXRVisionOSSpace::XrDestroySpace

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSpace.h, строка 19 · prototype

```
XrResult FOXRVisionOSSpace::XrDestroySpace()
```

[Разбор связанной реализации](symbols-0025.md#sym-24279)

<a id="sym-24290"></a>

## FOXRVisionOSSpace::XrLocateSpace

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSpace.h, строка 21 · prototype

```
XrResult FOXRVisionOSSpace::XrLocateSpace(XrSpace baseSpace,XrTime time,XrSpaceLocation * location)
```

[Разбор связанной реализации](symbols-0025.md#sym-24280)

<a id="sym-24291"></a>

## FOXRVisionOSSpace::GetTransform

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSpace.h, строка 25 · prototype

```
void FOXRVisionOSSpace::GetTransform(XrTime Time,FTransform & OutTransform,XrSpaceLocationFlags & OutLocationFlags,FVector & OutLinearVelocity,FVector & OutAngularVelocity,XrSpaceVelocityFlags & OutVelocityFlags)
```

[Разбор связанной реализации](symbols-0025.md#sym-24282)

<a id="sym-24292"></a>

## FOXRVisionOSSpace::GetInverseTransform

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSpace.h, строка 26 · prototype

```
void FOXRVisionOSSpace::GetInverseTransform(XrTime DisplayTime,FTransform & OutTransform,XrSpaceLocationFlags & OutLocationFlags,FVector & OutLinearVelocity,FVector & OutAngularVelocity,XrSpaceVelocityFlags & OutVelocityFlags)
```

[Разбор связанной реализации](symbols-0025.md#sym-24283)

<a id="sym-24293"></a>

## FOXRVisionOSSpace::IsReferenceSpace

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSpace.h, строка 28 · function

```
bool FOXRVisionOSSpace::IsReferenceSpace() const
```

AST · строки 28–28

```
28 Возвращает bIsReferenceSpace
```

<a id="sym-24294"></a>

## FOXRVisionOSSpace::GetReferenceSpaceType

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSpace.h, строка 29 · function

```
XrReferenceSpaceType FOXRVisionOSSpace::GetReferenceSpaceType() const
```

AST · строки 29–36

```
31 Если (bIsReferenceSpace)
33   Возвращает ReferenceSpaceType
35 Возвращает XR_REFERENCE_SPACE_TYPE_MAX_ENUM
```

<a id="sym-24295"></a>

## FOXRVisionOSSpace::IsSpaceRelativeToSameEntity

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSpace.h, строка 41 · prototype

```
bool FOXRVisionOSSpace::IsSpaceRelativeToSameEntity(FOXRVisionOSSpace & OtherSpace) const
```

[Разбор связанной реализации](symbols-0025.md#sym-24281)

<a id="sym-24296"></a>

## FOXRVisionOSSwapchain::FSwapchainImage::FSwapchainImage

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSwapchain.cpp, строка 36 · function

```
FOXRVisionOSSwapchain::FSwapchainImage::FSwapchainImage(FTextureRHIRef InImage,EImageState InImageState)
```

Границы Ctags · строки 36–41

```
39 Пустое тело функции.
```

<a id="sym-24297"></a>

## FOXRVisionOSSwapchain::FSwapchainImage::~FSwapchainImage

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSwapchain.cpp, строка 43 · prototype

```
FOXRVisionOSSwapchain::FSwapchainImage::~FSwapchainImage()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-24298"></a>

## FOXRVisionOSSwapchain::Create

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSwapchain.cpp, строка 45 · function

```
XrResult FOXRVisionOSSwapchain::Create(TSharedPtr<FOXRVisionOSSwapchain,ESPMode::ThreadSafe> & OutSwapchain,const XrSwapchainCreateInfo * createInfo,uint32 SwapchainLength,FOXRVisionOSSession * Session)
```

AST · строки 45–66

```
47 Если (createInfo == nullptr || Session == nullptr)
49   Возвращает XrResult::XR_ERROR_VALIDATION_FAILURE
52 Если (createInfo->type != XR_TYPE_SWAPCHAIN_CREATE_INFO)
54   Возвращает XrResult::XR_ERROR_VALIDATION_FAILURE
57 Записывает в OutSwapchain значение MakeShared<FOXRVisionOSSwapchain, ESPMode::ThreadSafe>(createInfo, SwapchainLength, Session)
58 Если (OutSwapchain->CreateFailureResult != XrResult::XR_SUCCESS)
60   Объявляет — XrResult Ret = OutSwapchain->CreateFailureResult;
61   Записывает в OutSwapchain значение nullptr
62   Возвращает Ret
65 Возвращает XrResult::XR_SUCCESS
```

<a id="sym-24299"></a>

## FOXRVisionOSSwapchain::FOXRVisionOSSwapchain

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSwapchain.cpp, строка 68 · function

```
FOXRVisionOSSwapchain::FOXRVisionOSSwapchain(const XrSwapchainCreateInfo * createInfo,uint32 SwapchainLength,FOXRVisionOSSession * InSession)
```

AST с фрагментами · строки 68–137

```
70 Записывает в Session значение InSession
72 Вызывает check(createInfo->next == nullptr)
74 Вызывает check(createInfo)
75 Записывает в CreateInfo значение *createInfo
78 Вызывает check(CreateInfo.faceCount == 1)
79 Вызывает check(CreateInfo.arraySize == 1)
81 Объявляет — const bool isColor = (CreateInfo.usageFlags & XR_SWAPCHAIN_USAGE_COLOR_ATTACHMENT_BIT) != 0;
82 Объявляет — const bool isDepth = (CreateInfo.usageFlags & XR_SWAPCHAIN_USAGE_DEPTH_STENCIL_ATTACHMENT_BIT) != 0;
83 Вызывает check((isColor || isDepth) && (isColor != isDepth))
85 Объявляет — ETextureCreateFlags TextureCreateFlags = ETextureCreateFlags::None;
86 Обновляет TextureCreateFlags операцией |= с TexCreate_RenderTargetable
87 Обновляет TextureCreateFlags операцией |= с TexCreate_ShaderResource
88 Объявляет — uint8 NumSamples = 1;
89 Если (isColor)
91   Обновляет TextureCreateFlags операцией |= с TexCreate_UAV
92   Обновляет TextureCreateFlags операцией |= с TexCreate_SRGB
94 Иначе
96   Записывает в NumSamples значение GetMSAASampleCount()
97   Если ((EPixelFormat)CreateInfo.format == PF_DepthStencil)
99     Обновляет TextureCreateFlags операцией |= с TexCreate_DepthStencilTargetable
100     Обновляет TextureCreateFlags операцией |= с TexCreate_DepthStencilResolveTarget
101     Обновляет TextureCreateFlags операцией |= с TexCreate_InputAttachmentRead
103   Иначе
103     Если ((EPixelFormat)CreateInfo.format == PF_R32_FLOAT)
105       Обновляет TextureCreateFlags операцией |= с TexCreate_DepthStencilTargetable
106       Обновляет TextureCreateFlags операцией |= с TexCreate_ResolveTargetable
107       Обновляет TextureCreateFlags операцией |= с TexCreate_InputAttachmentRead
109     Иначе
111       Вызывает check(false)
115 Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListImmediate::Get();
117 Объявляет — const FRHITextureCreateDesc BackBufferDesc = FRHITextureCreateDesc::Create2D(isColor ? TEXT("OXRVisionOSSwapchain") : TEXT("OXRVisionOSSwapchainDepth"), CreateInfo.width, CreateInfo.height, (EPixelFormat)CreateInfo.format) .SetFlags(TextureCreateFlags) .SetNumSamples(NumSamples) .DetermineInititialState();
125 Вызывает Images.Reserve(SwapchainLength)
126 Цикл — for (int32 BufferIndex = 0; BufferIndex < SwapchainLength; ++BufferIndex)
128   Объявляет — const FString Name = FString::Printf(TEXT("%s_SwapChain%d"), (CreateInfo.usageFlags & XR_SWAPCHAIN_USAGE_COLOR_ATTACHMENT_BIT) ? TEXT("Color") : TEXT("Depth"), BufferIndex);
130   Объявляет — FRHITextureCreateDesc CurrentBackBufferDesc = BackBufferDesc;
131   Записывает в CurrentBackBufferDesc.DebugName значение *Name
133   Объявляет — FTextureRHIRef Tex = RHICmdList.CreateTexture(CurrentBackBufferDesc);
134   Вызывает Images.Emplace(Tex, EImageState::Released)
```

<a id="sym-24300"></a>

## FOXRVisionOSSwapchain::~FOXRVisionOSSwapchain

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSwapchain.cpp, строка 139 · function

```
FOXRVisionOSSwapchain::~FOXRVisionOSSwapchain()
```

AST · строки 139–147

```
141 Если (CreateFailureResult != XrResult::XR_SUCCESS)
143   Вызывает UE_LOGF(LogOXRVisionOS, Warning, "Destructing FOXRVisionOSSwapchain because create failed.")
```

<a id="sym-24301"></a>

## FOXRVisionOSSwapchain::XrDestroySwapchain

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSwapchain.cpp, строка 149 · function

```
XrResult FOXRVisionOSSwapchain::XrDestroySwapchain()
```

Возвращает результат Session->DestroySwapchain с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 149–153

```
152 Возвращает Session->DestroySwapchain(this)
```

<a id="sym-24302"></a>

## FOXRVisionOSSwapchain::XrEnumerateSwapchainImages

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSwapchain.cpp, строка 155 · function

```
XrResult FOXRVisionOSSwapchain::XrEnumerateSwapchainImages(uint32_t imageCapacityInput,uint32_t * imageCountOutput,XrSwapchainImageBaseHeader * images)
```

AST с фрагментами · строки 155–187

```
160 Если (imageCountOutput == nullptr)
162   Возвращает XrResult::XR_ERROR_VALIDATION_FAILURE
164 Если (imageCapacityInput != 0 && images == nullptr)
166   Возвращает XrResult::XR_ERROR_VALIDATION_FAILURE
169 Записывает в *imageCountOutput значение Images.Num()
170 Если (imageCapacityInput != 0)
172   Если (imageCapacityInput < *imageCountOutput)
174     Возвращает XrResult::XR_ERROR_SIZE_INSUFFICIENT
177   Объявляет — XrSwapchainImageOXRVisionOS* CastImages = (XrSwapchainImageOXRVisionOS*)images;
178   Цикл — for (uint32_t i = 0; i < *imageCountOutput; ++i)
180     Объявляет — XrSwapchainImageOXRVisionOS& Output = CastImages[i];
181     Записывает в check(Output.type == (XrStructureType)XR_TYPE_SWAPCHAIN_IMAGE_OXRVISIONOS_EPIC) Output.next значение nullptr
183     Записывает в Output.image значение Images[i].Image
186 Возвращает XrResult::XR_SUCCESS
```

<a id="sym-24303"></a>

## FOXRVisionOSSwapchain::GetLastWaitedImage

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSwapchain.cpp, строка 189 · function

```
const FOXRVisionOSSwapchain::FSwapchainImage & FOXRVisionOSSwapchain::GetLastWaitedImage() const
```

Границы Ctags · строки 189–199

```
191 Вызывает check(NextImageToWait < Images.Num())
193 Объявляет — const FSwapchainImage& WaitedImage = Images[NextImageToWait];
196 Вызывает UE_LOGF(LogOXRVisionOS, VeryVerbose, "FOXRVisionOSSwapchain::GetLastWaitedImage() NextImageToWait=%i Metal texture = 0x%x", NextImageToWait, WaitedImage.Image.GetReference()->GetNativeResource())
198 Возвращает WaitedImage
```

<a id="sym-24304"></a>

## FOXRVisionOSSwapchain::GetLastReleasedImage

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSwapchain.cpp, строка 201 · function

```
const FOXRVisionOSSwapchain::FSwapchainImage & FOXRVisionOSSwapchain::GetLastReleasedImage() const
```

Границы Ctags · строки 201–214

```
203 Вызывает check(NextImageToRelease < Images.Num())
208 Объявляет — const FSwapchainImage& ReleasedImage = Images[NextImageToRelease];
209 Вызывает check(ReleasedImage.ImageState == EImageState::Released)
211 Вызывает UE_LOGF(LogOXRVisionOS, VeryVerbose, "FOXRVisionOSSwapchain::GetLastReleasedImage() NextImageToRelease=%i Metal texture = 0x%x", NextImageToRelease, ReleasedImage.Image.GetReference()->GetNativeResource())
213 Возвращает ReleasedImage
```

<a id="sym-24305"></a>

## FOXRVisionOSSwapchain::XrAcquireSwapchainImage

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSwapchain.cpp, строка 217 · function

```
XrResult FOXRVisionOSSwapchain::XrAcquireSwapchainImage(const XrSwapchainImageAcquireInfo * acquireInfo,uint32_t * index)
```

AST · строки 217–254

```
221 Вызывает SCOPED_NAMED_EVENT_TEXT("FOXRVisionOSSwapchain::XrAcquireSwapchainImage", FColor::Turquoise)
223 Если (index == nullptr)
225   Возвращает XrResult::XR_ERROR_VALIDATION_FAILURE
229 Если (acquireInfo != nullptr && acquireInfo->type != XR_TYPE_SWAPCHAIN_IMAGE_ACQUIRE_INFO)
231   Возвращает XrResult::XR_ERROR_VALIDATION_FAILURE
234 Объявляет — FSwapchainImage& NextImage = Images[NextImageToAcquire];
235 Если (NextImage.ImageState == EImageState::Released)
237   Записывает в NextImage.ImageState значение EImageState::Aquired
238   Записывает в *index значение NextImageToAcquire
240   Вызывает UE_LOGF(LogOXRVisionOS, VeryVerbose, "FOXRVisionOSSwapchain::XrAcquireSwapchainImage() Acquired %i metal texture 0x%x", NextImageToAcquire, NextImage.Image.GetReference()->GetNativeResource())
242   Вызывает AcquiredImageQueue.Enqueue(NextImageToAcquire)
246   Записывает в NextImageToAcquire значение (NextImageToAcquire + 1) % Images.Num()
248   Возвращает XrResult::XR_SUCCESS
250 Иначе
252   Возвращает XrResult::XR_ERROR_CALL_ORDER_INVALID
```

<a id="sym-24306"></a>

## FOXRVisionOSSwapchain::XrWaitSwapchainImage

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSwapchain.cpp, строка 256 · function

```
XrResult FOXRVisionOSSwapchain::XrWaitSwapchainImage(const XrSwapchainImageWaitInfo * waitInfo)
```

AST · строки 256–301

```
259 Вызывает SCOPED_NAMED_EVENT_TEXT("FOXRVisionOSSwapchain::XrWaitSwapchainImage", FColor::Turquoise)
261 Если (waitInfo == nullptr || waitInfo->type != XR_TYPE_SWAPCHAIN_IMAGE_WAIT_INFO)
263   Возвращает XrResult::XR_ERROR_VALIDATION_FAILURE
272 Если (++OutstandingWaits > 1)
277   Возвращает XrResult::XR_TIMEOUT_EXPIRED
280 Если (!AcquiredImageQueue.Dequeue(NextImageToWait))
282   Возвращает XrResult::XR_ERROR_CALL_ORDER_INVALID
285 Объявляет — FSwapchainImage& NextImage = Images[NextImageToWait];
286 Если (NextImage.ImageState == EImageState::Aquired)
288   Вызывает UE_LOGF(LogOXRVisionOS, VeryVerbose, "FOXRVisionOSSwapchain::XrWaitSwapchainImage() Waiting on NextImageToWait %i ", NextImageToWait)
289   Записывает в NextImage.ImageState значение EImageState::Waiting
293   Записывает в NextImage.ImageState значение EImageState::WaitComplete
294   Вызывает UE_LOGF(LogOXRVisionOS, VeryVerbose, "FOXRVisionOSSwapchain::XrWaitSwapchainImage() WaitComplete on NextImageToWait %i  metal texture 0x%x", NextImageToWait, NextImage.Image.GetReference()->GetNativeResource())
295   Возвращает XrResult::XR_SUCCESS
297 Иначе
299   Возвращает XrResult::XR_ERROR_CALL_ORDER_INVALID
```

<a id="sym-24307"></a>

## FOXRVisionOSSwapchain::XrReleaseSwapchainImage

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSwapchain.cpp, строка 303 · function

```
XrResult FOXRVisionOSSwapchain::XrReleaseSwapchainImage(const XrSwapchainImageReleaseInfo * releaseInfo)
```

AST · строки 303–331

```
306 Вызывает SCOPED_NAMED_EVENT_TEXT("FOXRVisionOSSwapchain::XrReleaseSwapchainImage", FColor::Turquoise)
309 Если (releaseInfo != nullptr && releaseInfo->type != XR_TYPE_SWAPCHAIN_IMAGE_RELEASE_INFO)
311   Возвращает XrResult::XR_ERROR_VALIDATION_FAILURE
316 Записывает в NextImageToRelease значение NextImageToWait
318 Объявляет — FSwapchainImage& NextImage = Images[NextImageToRelease];
319 Если (NextImage.ImageState == EImageState::WaitComplete)
321   Вызывает UE_LOGF(LogOXRVisionOS, VeryVerbose, "FOXRVisionOSSwapchain::XrReleaseSwapchainImage() Releasing %i metal texture 0x%x", NextImageToRelease, NextImage.Image.GetReference()->GetNativeResource())
323   Записывает в NextImage.ImageState значение EImageState::Released
324   Операция — OutstandingWaits--
325   Возвращает XrResult::XR_SUCCESS
327 Иначе
329   Возвращает XrResult::XR_ERROR_CALL_ORDER_INVALID
```

<a id="sym-24308"></a>

## FOXRVisionOSSwapchain::FSwapchainImage::FSwapchainImage

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSwapchain.h, строка 30 · prototype

```
FOXRVisionOSSwapchain::FSwapchainImage::FSwapchainImage(FTextureRHIRef InImage,EImageState InImageState)
```

[Разбор связанной реализации](symbols-0025.md#sym-24296)

<a id="sym-24309"></a>

## FOXRVisionOSSwapchain::FSwapchainImage::~FSwapchainImage

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSwapchain.h, строка 31 · prototype

```
FOXRVisionOSSwapchain::FSwapchainImage::~FSwapchainImage()
```

[Разбор связанной реализации](symbols-0025.md#sym-24297)

<a id="sym-24310"></a>

## FOXRVisionOSSwapchain::Create

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSwapchain.h, строка 37 · prototype

```
XrResult FOXRVisionOSSwapchain::Create(TSharedPtr<FOXRVisionOSSwapchain,ESPMode::ThreadSafe> & OutSwapchain,const XrSwapchainCreateInfo * createInfo,uint32 SwapchainLength,FOXRVisionOSSession * Session)
```

[Разбор связанной реализации](symbols-0025.md#sym-24298)

<a id="sym-24311"></a>

## FOXRVisionOSSwapchain::FOXRVisionOSSwapchain

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSwapchain.h, строка 39 · prototype

```
FOXRVisionOSSwapchain::FOXRVisionOSSwapchain(const XrSwapchainCreateInfo * createInfo,uint32 SwapchainLength,FOXRVisionOSSession * Session)
```

[Разбор связанной реализации](symbols-0025.md#sym-24299)

<a id="sym-24312"></a>

## FOXRVisionOSSwapchain::~FOXRVisionOSSwapchain

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSwapchain.h, строка 40 · prototype

```
FOXRVisionOSSwapchain::~FOXRVisionOSSwapchain()
```

[Разбор связанной реализации](symbols-0025.md#sym-24300)

<a id="sym-24313"></a>

## FOXRVisionOSSwapchain::XrDestroySwapchain

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSwapchain.h, строка 41 · prototype

```
XrResult FOXRVisionOSSwapchain::XrDestroySwapchain()
```

[Разбор связанной реализации](symbols-0025.md#sym-24301)

<a id="sym-24314"></a>

## FOXRVisionOSSwapchain::XrEnumerateSwapchainImages

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSwapchain.h, строка 43 · prototype

```
XrResult FOXRVisionOSSwapchain::XrEnumerateSwapchainImages(uint32_t imageCapacityInput,uint32_t * imageCountOutput,XrSwapchainImageBaseHeader * images)
```

[Разбор связанной реализации](symbols-0025.md#sym-24302)

<a id="sym-24315"></a>

## FOXRVisionOSSwapchain::XrAcquireSwapchainImage

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSwapchain.h, строка 48 · prototype

```
XrResult FOXRVisionOSSwapchain::XrAcquireSwapchainImage(const XrSwapchainImageAcquireInfo * acquireInfo,uint32_t * index)
```

[Разбор связанной реализации](symbols-0025.md#sym-24305)

<a id="sym-24316"></a>

## FOXRVisionOSSwapchain::XrWaitSwapchainImage

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSwapchain.h, строка 52 · prototype

```
XrResult FOXRVisionOSSwapchain::XrWaitSwapchainImage(const XrSwapchainImageWaitInfo * waitInfo)
```

[Разбор связанной реализации](symbols-0025.md#sym-24306)

<a id="sym-24317"></a>

## FOXRVisionOSSwapchain::XrReleaseSwapchainImage

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSwapchain.h, строка 55 · prototype

```
XrResult FOXRVisionOSSwapchain::XrReleaseSwapchainImage(const XrSwapchainImageReleaseInfo * releaseInfo)
```

[Разбор связанной реализации](symbols-0025.md#sym-24307)

<a id="sym-24318"></a>

## FOXRVisionOSSwapchain::GetLastWaitedImage

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSwapchain.h, строка 58 · prototype

```
const FSwapchainImage & FOXRVisionOSSwapchain::GetLastWaitedImage() const
```

Реализация для этой записи пока не установлена.

<a id="sym-24319"></a>

## FOXRVisionOSSwapchain::GetLastReleasedImage

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSwapchain.h, строка 60 · prototype

```
const FSwapchainImage & FOXRVisionOSSwapchain::GetLastReleasedImage() const
```

Реализация для этой записи пока не установлена.

<a id="sym-24320"></a>

## FOXRVisionOSSwapchain::ReleaseLabel_RHIThread

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSSwapchain.h, строка 64 · prototype

```
void FOXRVisionOSSwapchain::ReleaseLabel_RHIThread(uint32 ReleaseImageIndex,uint64 LabelValue)
```

Комментарий исходника

```
bool WaitLabel_RHIThread(uint32 AcquireImageIndex);
```

<a id="sym-24321"></a>

## DECLARE_LOG_CATEGORY_CLASS

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSTracker.cpp, строка 5 · prototype

```
DECLARE_LOG_CATEGORY_CLASS(LogOXRVisionOSTracker,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-327)

<a id="sym-24322"></a>

## FOXRVisionOSTracker::Create

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSTracker.cpp, строка 13 · function

```
bool FOXRVisionOSTracker::Create(TSharedPtr<FOXRVisionOSTracker,ESPMode::ThreadSafe> & OutTracker,bool bEnableGaze)
```

AST · строки 13–22

```
15 Записывает в OutTracker значение MakeShared<FOXRVisionOSTracker, ESPMode::ThreadSafe>(bEnableGaze)
16 Если (OutTracker->bCreateFailed)
18   Записывает в OutTracker значение nullptr
19   Возвращает false
21 Возвращает true
```

<a id="sym-24323"></a>

## FOXRVisionOSTracker::FOXRVisionOSTracker

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSTracker.cpp, строка 25 · function

```
FOXRVisionOSTracker::FOXRVisionOSTracker(bool bEnableGaze)
```

AST · строки 25–35

```
27 Пустое тело функции.
```

<a id="sym-24324"></a>

## FOXRVisionOSTracker::~FOXRVisionOSTracker

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSTracker.cpp, строка 38 · function

```
FOXRVisionOSTracker::~FOXRVisionOSTracker()
```

AST · строки 38–44

```
39 Пустое тело функции.
```

<a id="sym-24325"></a>

## FOXRVisionOSTracker::RegisterDevice

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSTracker.cpp, строка 47 · function

```
bool FOXRVisionOSTracker::RegisterDevice(TrackerDeviceType DeviceType,int32 DeviceHandle)
```

AST · строки 47–56

```
49 Объявляет — FScopeLock ScopeLock(&DeviceInfoMapCriticalSection);
51 Объявляет — FDeviceInfo& Added = DeviceInfoMap.Add(DeviceType, FDeviceInfo(DeviceHandle));
53 Вызывает TryRegisterDevice(DeviceType, Added)
55 Возвращает true
```

<a id="sym-24326"></a>

## FOXRVisionOSTracker::UnregisterDevice

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSTracker.cpp, строка 58 · function

```
bool FOXRVisionOSTracker::UnregisterDevice(int32 DeviceHandle)
```

AST · строки 58–71

```
60 Объявляет — FScopeLock ScopeLock(&DeviceInfoMapCriticalSection);
62 Перебор — for (auto& Elem : DeviceInfoMap)
64   Если (DeviceHandle == Elem.Value.Handle)
66     Вызывает DeviceInfoMap.Remove(Elem.Key)
67     Выходит из ближайшего цикла или switch — break;
70 Возвращает true
```

<a id="sym-24327"></a>

## FOXRVisionOSTracker::SyncActions

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSTracker.cpp, строка 75 · function

```
void FOXRVisionOSTracker::SyncActions(int32 FrameCounter,XrTime PredictedDisplayTime)
```

AST · строки 75–96

```
77 Объявляет — FScopeLock ScopeLock(&DeviceInfoMapCriticalSection);
```

<a id="sym-24328"></a>

## FOXRVisionOSTracker::TryRegisterDevice

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSTracker.cpp, строка 98 · function

```
void FOXRVisionOSTracker::TryRegisterDevice(TrackerDeviceType DeviceType,FDeviceInfo & Info)
```

AST · строки 98–117

```
110 Если (DeviceType == TrackerDeviceType::DEVICE_VR_HMD)
113   Записывает в Info.Handle значение 0
114   Записывает в Info.bIsActive значение true
```

<a id="sym-24329"></a>

## FOXRVisionOSTracker::GetResult

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSTracker.cpp, строка 119 · function

```
bool FOXRVisionOSTracker::GetResult(int32 DeviceHandle,XrTime DisplayTime,OXRVisionOS::TrackerResultData & ResultData)
```

AST · строки 119–170

```
121 Вызывает SCOPED_NAMED_EVENT_TEXT("FOXRVisionOSTracker::GetResult", FColor::Turquoise)
123 Объявляет — FScopeLock ScopeLock(&DeviceInfoMapCriticalSection);
125 Объявляет — bool bFound = false;
126 Объявляет — TrackerDeviceType DeviceType;
127 Объявляет — FDeviceInfo* DeviceInfo = nullptr;
128 Перебор — for (auto& Elem : DeviceInfoMap)
130   Если (DeviceHandle == Elem.Value.Handle)
132     Если (Elem.Value.bIsActive == false)
135       Возвращает false
137     Иначе
139       Записывает в DeviceInfo значение &Elem.Value
140       Записывает в DeviceType значение Elem.Key
141       Записывает в bFound значение true
142       Выходит из ближайшего цикла или switch — break;
147 Если (bFound == false)
149   Вызывает UE_LOGF(LogOXRVisionOSTracker, Warning, "FOXRVisionOSTracker::GetResult called with unrecognized DeviceHandle %i", DeviceHandle)
150   Возвращает false
169 Возвращает true
```

<a id="sym-24330"></a>

## FOXRVisionOSTracker::UpdateReferenceSpaces

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSTracker.cpp, строка 263 · function

```
bool FOXRVisionOSTracker::UpdateReferenceSpaces(class FOXRVisionOSInstance * Instance,FOXRVisionOSSession * Session,int32 DeviceHandle,XrTime DisplayTime,int32 FrameNumber)
```

AST · строки 263–305

```
265 Объявляет — OXRVisionOS::TrackerResultData ResultData = {};
266 Объявляет — bool bSuccess = GetResult(DeviceHandle, DisplayTime, ResultData);
267 Если (!bSuccess)
269   Возвращает false
304 Возвращает true
```

<a id="sym-24331"></a>

## FOXRVisionOSTracker::GetStagePose

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSTracker.cpp, строка 307 · function

```
bool FOXRVisionOSTracker::GetStagePose(OXRVisionOS::TrackerPoseData & OutPoseData) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 307–315

```
314 Возвращает true
```

<a id="sym-24332"></a>

## FOXRVisionOSTracker::GetActionStatePose

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSTracker.cpp, строка 317 · function

```
void FOXRVisionOSTracker::GetActionStatePose(EOXRVisionOSControllerButton Button,bool & OutActive)
```

AST · строки 317–352

```
322 Объявляет — FScopeLock ScopeLock(&DeviceInfoMapCriticalSection);
324 Выбор ветви — switch (Button)
326   Ветка EOXRVisionOSControllerButton::GripL
327   Ветка EOXRVisionOSControllerButton::AimL
328   Ветка EOXRVisionOSControllerButton::GripSurfaceL
330     Объявляет — FDeviceInfo* DeviceInfo = DeviceInfoMap.Find(TrackerDeviceType::DEVICE_VR_CONTROLLER_LEFT);
331     Записывает в OutActive значение DeviceInfo->bIsActive
332     Завершает вызов без значения
334   Ветка EOXRVisionOSControllerButton::GripR
335   Ветка EOXRVisionOSControllerButton::AimR
336   Ветка EOXRVisionOSControllerButton::GripSurfaceR
338     Объявляет — FDeviceInfo* DeviceInfo = DeviceInfoMap.Find(TrackerDeviceType::DEVICE_VR_CONTROLLER_RIGHT);
339     Записывает в OutActive значение DeviceInfo->bIsActive
340     Завершает вызов без значения
347   Ветка default
348     Вызывает check(false)
349     Записывает в OutActive значение false
350     Завершает вызов без значения
```

<a id="sym-24333"></a>

## FOXRVisionOSTracker::Create

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSTracker.h, строка 29 · prototype

```
bool FOXRVisionOSTracker::Create(TSharedPtr<FOXRVisionOSTracker,ESPMode::ThreadSafe> & OutTracker,bool bEnableGaze)
```

[Разбор связанной реализации](symbols-0025.md#sym-24322)

<a id="sym-24334"></a>

## FOXRVisionOSTracker::FOXRVisionOSTracker

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSTracker.h, строка 30 · prototype

```
FOXRVisionOSTracker::FOXRVisionOSTracker(bool bEnableGaze)
```

[Разбор связанной реализации](symbols-0025.md#sym-24323)

<a id="sym-24335"></a>

## FOXRVisionOSTracker::~FOXRVisionOSTracker

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSTracker.h, строка 31 · prototype

```
FOXRVisionOSTracker::~FOXRVisionOSTracker()
```

[Разбор связанной реализации](symbols-0025.md#sym-24324)

<a id="sym-24336"></a>

## FOXRVisionOSTracker::RegisterDevice

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSTracker.h, строка 33 · prototype

```
bool FOXRVisionOSTracker::RegisterDevice(TrackerDeviceType DeviceType,int32 DeviceHandle)
```

[Разбор связанной реализации](symbols-0025.md#sym-24325)

<a id="sym-24337"></a>

## FOXRVisionOSTracker::UnregisterDevice

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSTracker.h, строка 34 · prototype

```
bool FOXRVisionOSTracker::UnregisterDevice(int32 DeviceHandle)
```

[Разбор связанной реализации](symbols-0025.md#sym-24326)

<a id="sym-24338"></a>

## FOXRVisionOSTracker::GetResult

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSTracker.h, строка 36 · prototype

```
bool FOXRVisionOSTracker::GetResult(int32 DeviceHandle,XrTime DisplayTime,OXRVisionOS::TrackerResultData & OutResultData)
```

[Разбор связанной реализации](symbols-0025.md#sym-24329)

<a id="sym-24339"></a>

## FOXRVisionOSTracker::UpdateReferenceSpaces

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSTracker.h, строка 38 · prototype

```
bool FOXRVisionOSTracker::UpdateReferenceSpaces(FOXRVisionOSInstance * Instance,FOXRVisionOSSession * Session,int32 DeviceHandle,XrTime DisplayTime,int32 FrameNumber)
```

[Разбор связанной реализации](symbols-0025.md#sym-24330)

Комментарий исходника

```
bool GetGazeResult(int32 DeviceHandle, XrTime DisplayTime, GazeResult& OutResult, ResultData& OutHmdResult);
```

<a id="sym-24340"></a>

## FOXRVisionOSTracker::GetStagePose

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSTracker.h, строка 39 · prototype

```
bool FOXRVisionOSTracker::GetStagePose(OXRVisionOS::TrackerPoseData & OutPoseData) const
```

[Разбор связанной реализации](symbols-0025.md#sym-24331)

<a id="sym-24341"></a>

## FOXRVisionOSTracker::GetActionStatePose

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSTracker.h, строка 41 · prototype

```
void FOXRVisionOSTracker::GetActionStatePose(EOXRVisionOSControllerButton Button,bool & OutActive)
```

[Разбор связанной реализации](symbols-0025.md#sym-24332)

<a id="sym-24342"></a>

## FOXRVisionOSTracker::SyncActions

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSTracker.h, строка 43 · prototype

```
void FOXRVisionOSTracker::SyncActions(int32 FrameCounter,XrTime PredictedDisplayTime)
```

[Разбор связанной реализации](symbols-0025.md#sym-24327)

<a id="sym-24343"></a>

## FOXRVisionOSTracker::FDeviceInfo::FDeviceInfo

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSTracker.h, строка 53 · function

```
FOXRVisionOSTracker::FDeviceInfo::FDeviceInfo(int32 InHandle)
```

AST · строки 53–55

```
54 Инициализирует — : Handle(InHandle)
55 Пустое тело функции.
```

<a id="sym-24344"></a>

## FOXRVisionOSTracker::TryRegisterDevice

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOSTracker.h, строка 74 · prototype

```
void FOXRVisionOSTracker::TryRegisterDevice(TrackerDeviceType DeviceType,FDeviceInfo & Info)
```

[Разбор связанной реализации](symbols-0025.md#sym-24328)

<a id="sym-24345"></a>

## FOXRVisionOSRenderBridge::FOXRVisionOSRenderBridge

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOS_RenderBridge.cpp, строка 17 · function

```
FOXRVisionOSRenderBridge::FOXRVisionOSRenderBridge(XrInstance InInstance)
```

AST · строки 17–21

```
18 Инициализирует — : FOpenXRRenderBridge(InInstance) , Binding()
20 Пустое тело функции.
```

<a id="sym-24346"></a>

## FOXRVisionOSRenderBridge::GetGraphicsBinding

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOS_RenderBridge.cpp, строка 23 · function

```
void * FOXRVisionOSRenderBridge::GetGraphicsBinding(XrSystemId InSystem)
```

AST · строки 23–28

```
25 Записывает в Binding.type значение (XrStructureType)XR_TYPE_GRAPHICS_BINDING_OXRVISIONOS_EPIC
26 Записывает в Binding.next значение nullptr
27 Возвращает &Binding
```

<a id="sym-24347"></a>

## FOXRVisionOSRenderBridge::CreateSwapchain

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOS_RenderBridge.cpp, строка 30 · function

```
FXRSwapChainPtr FOXRVisionOSRenderBridge::CreateSwapchain(XrSession InSession,uint8 Format,uint8 & OutFormat,uint32 SizeX,uint32 SizeY,uint32 ArraySize,uint32 NumMips,uint32 NumSamples,ETextureDimension Dimension,ETextureCreateFlags CreateFlags,const FClearValueBinding & ClearValueBinding,ETextureCreateFlags AuxiliaryCreateFlags)
```

Возвращает результат CreateSwapchain_OXRVisionOS с аргументами InSession, Format, OutFormat, SizeX, SizeY, ArraySize, NumMips, NumSamples, Dimension, CreateFlags, ClearValueBinding. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает CreateSwapchain_OXRVisionOS(InSession, Format, OutFormat, SizeX, SizeY, ArraySize, NumMips, NumSamples, Dimension, CreateFlags, ClearValueBinding)
```

<a id="sym-24348"></a>

## FOXRVisionOSRenderBridge::HDRGetMetaDataForStereo

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOS_RenderBridge.cpp, строка 37 · function

```
bool FOXRVisionOSRenderBridge::HDRGetMetaDataForStereo(EDisplayOutputFormat & OutDisplayOutputFormat,EDisplayColorGamut & OutDisplayColorGamut,bool & OutbHDRSupported)
```

AST · строки 37–43

```
39 Записывает в OutDisplayOutputFormat значение EDisplayOutputFormat::SDR_ExplicitGammaMapping
40 Записывает в OutDisplayColorGamut значение EDisplayColorGamut::DCIP3_D65
41 Записывает в OutbHDRSupported значение true
42 Возвращает true
```

<a id="sym-24349"></a>

## CreateRenderBridge_OXRVisionOS

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOS_RenderBridge.cpp, строка 50 · function

```
FOpenXRRenderBridge * CreateRenderBridge_OXRVisionOS(XrInstance InInstance)
```

AST · строки 50–50

```
50 Возвращает new FOXRVisionOSRenderBridge(InInstance)
```

<a id="sym-24350"></a>

## CreateRenderBridge_OXRVisionOS

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOS_RenderBridge.h, строка 7 · prototype

```
FOpenXRRenderBridge * CreateRenderBridge_OXRVisionOS(XrInstance InInstance)
```

[Разбор связанной реализации](symbols-0025.md#sym-24349)

<a id="sym-24351"></a>

## EnumerateImagesOXRVisionOS

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOS_Swapchain.cpp, строка 12 · function

```
TArray<XrSwapchainImageOXRVisionOS> EnumerateImagesOXRVisionOS(XrSwapchain InSwapchain,XrStructureType InType)
```

AST · строки 12–24

```
14 Объявляет — TArray<XrSwapchainImageOXRVisionOS> Images;
15 Объявляет — uint32_t ChainCount;
16 Вызывает xrEnumerateSwapchainImages(InSwapchain, 0, &ChainCount, nullptr)
17 Вызывает Images.AddZeroed(ChainCount)
18 Перебор — for (auto& Image : Images)
20   Записывает в Image.type значение InType
22 Вызывает XR_ENSURE(xrEnumerateSwapchainImages(InSwapchain, ChainCount, &ChainCount, reinterpret_cast<XrSwapchainImageBaseHeader*>(Images.GetData())))
23 Возвращает Images
```

<a id="sym-24352"></a>

## CreateSwapchain_OXRVisionOS

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOS_Swapchain.cpp, строка 26 · function

```
FXRSwapChainPtr CreateSwapchain_OXRVisionOS(XrSession InSession,uint8 Format,uint8 & OutActualFormat,uint32 SizeX,uint32 SizeY,uint32 ArraySize,uint32 NumMips,uint32 NumSamples,ETextureDimension Dimension,ETextureCreateFlags CreateFlags,const FClearValueBinding & ClearValueBinding)
```

AST · строки 26–61

```
28 Если (Dimension != ETextureDimension::Texture2D)
30   Вызывает UE_LOGF(LogHMD, Error, "Unsupported texture dimension for VisionOS")
31   Вызывает ensure(false)
32   Возвращает nullptr
36 Объявляет — TFunction<uint32(uint8)> ToPlatformFormat = [](uint8 InFormat) { return InFormat; };
38 Записывает в Format значение FOpenXRSwapchain::GetNearestSupportedSwapchainFormat(InSession, Format, ToPlatformFormat)
39 Если (!Format)
41   Возвращает nullptr
44 Записывает в OutActualFormat значение Format
45 Объявляет — XrSwapchain Swapchain = FOpenXRSwapchain::CreateSwapchain(InSession, Format, SizeX, SizeY, ArraySize, NumMips, NumSamples, Dimension, CreateFlags);
46 Если (!Swapchain)
48   Возвращает nullptr
51 Объявляет — TArray<FTextureRHIRef> TextureChain;
52 Объявляет — TArray<XrSwapchainImageOXRVisionOS> Images = EnumerateImagesOXRVisionOS(Swapchain, (XrStructureType)XR_TYPE_SWAPCHAIN_IMAGE_OXRVISIONOS_EPIC);
53 Перебор — for (const auto& Image : Images)
55   Вызывает TextureChain.Add(Image.image)
58 Объявляет — FTextureRHIRef ChainTarget = (FTextureRHIRef&)TextureChain[0];
60 Возвращает CreateXRSwapChain<FOpenXRSwapchain>(MoveTemp(TextureChain), ChainTarget, Swapchain)
```

<a id="sym-24353"></a>

## CreateSwapchain_OXRVisionOS::__anon2d41352b0102

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOS_Swapchain.cpp, строка 36 · function

```
CreateSwapchain_OXRVisionOS::__anon2d41352b0102(uint8 InFormat)
```

Лямбда AST · строки 36–36

```
36 Захват лямбды — []
36 Возвращает InFormat
```

<a id="sym-24354"></a>

## CreateSwapchain_OXRVisionOS

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOS/Private/OXRVisionOS_Swapchain.h, строка 12 · prototype

```
FXRSwapChainPtr CreateSwapchain_OXRVisionOS(XrSession InSession,uint8 Format,uint8 & OutActualFormat,uint32 SizeX,uint32 SizeY,uint32 ArraySize,uint32 NumMips,uint32 NumSamples,ETextureDimension Dimension,ETextureCreateFlags CreateFlags,const FClearValueBinding & ClearValueBinding)
```

[Разбор связанной реализации](symbols-0025.md#sym-24352)

<a id="sym-24355"></a>

## IMPLEMENT_MODULE

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOSSettings/Private/OXRVisionOSSettingsModule.cpp, строка 23 · prototype

```
IMPLEMENT_MODULE(FOXRVisionOSSettings,OXRVisionOSSettings)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-24356"></a>

## UOXRVisionOSRuntimeSettings::GetCategoryName

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOSSettings/Private/OXRVisionOSSettingsModule.cpp, строка 26 · function

```
FName UOXRVisionOSRuntimeSettings::GetCategoryName() const
```

Возвращает результат TEXT с аргументами "Plugins". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает TEXT("Plugins")
```

<a id="sym-24357"></a>

## UOXRVisionOSRuntimeSettings::GetSectionText

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOSSettings/Private/OXRVisionOSSettingsModule.cpp, строка 32 · function

```
FText UOXRVisionOSRuntimeSettings::GetSectionText() const
```

Возвращает результат NSLOCTEXT с аргументами "OXRVisionOSSettings", "OpenXRVisionOSRuntimeSettingsSection", "OpenXR visionOS". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает NSLOCTEXT("OXRVisionOSSettings", "OpenXRVisionOSRuntimeSettingsSection", "OpenXR visionOS")
```

<a id="sym-24358"></a>

## UOXRVisionOSRuntimeSettings::GetSectionDescription

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOSSettings/Private/OXRVisionOSSettingsModule.cpp, строка 37 · function

```
FText UOXRVisionOSRuntimeSettings::GetSectionDescription() const
```

Возвращает результат NSLOCTEXT с аргументами "OXRVisionOSSettings", "OpenXRVisionOSRuntimeSettingsSectionDescription", "OpenXR visionOS Settings". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 37–40

```
39 Возвращает NSLOCTEXT("OXRVisionOSSettings", "OpenXRVisionOSRuntimeSettingsSectionDescription", "OpenXR visionOS Settings")
```

<a id="sym-24359"></a>

## UOXRVisionOSRuntimeSettings::GetCategoryName

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOSSettings/Public/OXRVisionOSRuntimeSettings.h, строка 18 · prototype

```
FName UOXRVisionOSRuntimeSettings::GetCategoryName() const
```

[Разбор связанной реализации](symbols-0025.md#sym-24356)

Комментарий исходника

```
~ Begin UDeveloperSettings interface
```

<a id="sym-24360"></a>

## UOXRVisionOSRuntimeSettings::GetSectionText

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOSSettings/Public/OXRVisionOSRuntimeSettings.h, строка 20 · prototype

```
FText UOXRVisionOSRuntimeSettings::GetSectionText() const
```

[Разбор связанной реализации](symbols-0025.md#sym-24357)

<a id="sym-24361"></a>

## UOXRVisionOSRuntimeSettings::GetSectionDescription

Platforms/VisionOS/Plugins/Runtime/OpenXRVisionOS/Source/OXRVisionOSSettings/Public/OXRVisionOSRuntimeSettings.h, строка 21 · prototype

```
FText UOXRVisionOSRuntimeSettings::GetSectionDescription() const
```

[Разбор связанной реализации](symbols-0025.md#sym-24358)

<a id="sym-24362"></a>

## FVisionOSPlatformEditorModule::StartupModule

Platforms/VisionOS/Source/Developer/VisionOSPlatformEditor/Private/VisionOSPlatformEditorModule.cpp, строка 19 · function

```
void FVisionOSPlatformEditorModule::StartupModule()
```

AST · строки 19–31

```
22 Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
23 Если (SettingsModule != nullptr)
25   Вызывает SettingsModule->RegisterSettings("Project", "Platforms", "VisionOS", LOCTEXT("VisionOSSettingsName", "visionOS"), LOCTEXT("VisionOSSettingsDescription", "Settings for visionOS projects"), GetMutableDefault<UVisionOSRuntimeSettings>())
```

<a id="sym-24363"></a>

## FVisionOSPlatformEditorModule::ShutdownModule

Platforms/VisionOS/Source/Developer/VisionOSPlatformEditor/Private/VisionOSPlatformEditorModule.cpp, строка 33 · function

```
void FVisionOSPlatformEditorModule::ShutdownModule()
```

AST · строки 33–41

```
35 Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
37 Если (SettingsModule != nullptr)
39   Вызывает SettingsModule->UnregisterSettings("Project", "Platforms", "VisionOS")
```

<a id="sym-24364"></a>

## IMPLEMENT_MODULE

Platforms/VisionOS/Source/Developer/VisionOSPlatformEditor/Private/VisionOSPlatformEditorModule.cpp, строка 45 · prototype

```
IMPLEMENT_MODULE(FVisionOSPlatformEditorModule,VisionOSPlatformEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-24365"></a>

## FVisionOSTargetPlatformModule::GetTargetPlatforms

Platforms/VisionOS/Source/Developer/VisionOSTargetPlatform/Private/VisionOSTargetPlatformModule.cpp, строка 14 · function

```
void FVisionOSTargetPlatformModule::GetTargetPlatforms(TArray<ITargetPlatform * > & TargetPlatforms)
```

AST · строки 14–16

```
15 Пустое тело функции.
```

<a id="sym-24366"></a>

## FVisionOSTargetPlatformModule::GetTargetPlatforms

Platforms/VisionOS/Source/Developer/VisionOSTargetPlatform/Private/VisionOSTargetPlatformModule.cpp, строка 18 · function

```
void FVisionOSTargetPlatformModule::GetTargetPlatforms(TArray<ITargetPlatform * > & TargetPlatforms,TArray<ITargetPlatformSettings * > TargetPlatformSettings,TArray<ITargetPlatformControls * > TargetPlatformControls)
```

AST · строки 18–24

```
20 Перебор — for (ITargetPlatformControls* TargetPlatformControlsIt : TargetPlatformControls)
22   Вызывает TargetPlatforms.Add(new FTargetPlatformMerged(TargetPlatformControlsIt->GetTargetPlatformSettings(), TargetPlatformControlsIt))
```

<a id="sym-24367"></a>

## IMPLEMENT_MODULE

Platforms/VisionOS/Source/Developer/VisionOSTargetPlatform/Private/VisionOSTargetPlatformModule.cpp, строка 28 · prototype

```
IMPLEMENT_MODULE(FVisionOSTargetPlatformModule,VisionOSTargetPlatform)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-24368"></a>

## FVisionOSTargetPlatformControlsModule::GetTargetPlatformControls

Platforms/VisionOS/Source/Developer/VisionOSTargetPlatformControls/Private/VisionOSTargetPlatformControlsModule.cpp, строка 14 · function

```
void FVisionOSTargetPlatformControlsModule::GetTargetPlatformControls(TArray<ITargetPlatformControls * > & TargetPlatforms,FName & PlatformSettingsModuleName)
```

AST · строки 14–28

```
16 Если (FIOSTargetPlatformControls::IsUsable())
18   Объявляет — ITargetPlatformSettingsModule* ModuleSettings = FModuleManager::GetModulePtr<ITargetPlatformSettingsModule>(PlatformSettingsModuleName);
19   Если (ModuleSettings != nullptr)
21     Объявляет — TArray<ITargetPlatformSettings*> TargetPlatformSettings = ModuleSettings->GetTargetPlatformSettings();
22     Вызывает check(TargetPlatformSettings.Num() == 1)
24     Вызывает TargetPlatforms.Add(new FIOSTargetPlatformControls(false, true, false, TargetPlatformSettings[0]))
25     Вызывает TargetPlatforms.Add(new FIOSTargetPlatformControls(false, true, true, TargetPlatformSettings[0]))
```

<a id="sym-24369"></a>

## IMPLEMENT_MODULE

Platforms/VisionOS/Source/Developer/VisionOSTargetPlatformControls/Private/VisionOSTargetPlatformControlsModule.cpp, строка 32 · prototype

```
IMPLEMENT_MODULE(FVisionOSTargetPlatformControlsModule,VisionOSTargetPlatformControls)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-24370"></a>

## FVisionOSTargetPlatformSettingsModule::GetTargetPlatformSettings

Platforms/VisionOS/Source/Developer/VisionOSTargetPlatformSettings/Private/VisionOSTargetPlatformSettingsModule.cpp, строка 13 · function

```
void FVisionOSTargetPlatformSettingsModule::GetTargetPlatformSettings(TArray<ITargetPlatformSettings * > & TargetPlatforms)
```

AST · строки 13–16

```
15 Вызывает TargetPlatforms.Add(new FIOSTargetPlatformSettings(false, true))
```

<a id="sym-24371"></a>

## IMPLEMENT_MODULE

Platforms/VisionOS/Source/Developer/VisionOSTargetPlatformSettings/Private/VisionOSTargetPlatformSettingsModule.cpp, строка 20 · prototype

```
IMPLEMENT_MODULE(FVisionOSTargetPlatformSettingsModule,VisionOSTargetPlatformSettings)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-24372"></a>

## FIntMargin::GENERATED_USTRUCT_BODY

Plugins/2D/Paper2D/Source/Paper2D/Classes/IntMargin.h, строка 13 · prototype

```
FIntMargin::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-24373"></a>

## FIntMargin::FIntMargin

Plugins/2D/Paper2D/Source/Paper2D/Classes/IntMargin.h, строка 38 · function

```
FIntMargin::FIntMargin()
```

AST · строки 38–43

```
39 Инициализирует — : Left(0) , Top(0) , Right(0) , Bottom(0)
43 Пустое тело функции.
```

<a id="sym-24374"></a>

## FIntMargin::FIntMargin

Plugins/2D/Paper2D/Source/Paper2D/Classes/IntMargin.h, строка 46 · function

```
FIntMargin::FIntMargin(int32 UniformMargin)
```

AST · строки 46–51

```
47 Инициализирует — : Left(UniformMargin) , Top(UniformMargin) , Right(UniformMargin) , Bottom(UniformMargin)
51 Пустое тело функции.
```

<a id="sym-24375"></a>

## FIntMargin::FIntMargin

Plugins/2D/Paper2D/Source/Paper2D/Classes/IntMargin.h, строка 54 · function

```
FIntMargin::FIntMargin(int32 Horizontal,int32 Vertical)
```

AST · строки 54–59

```
55 Инициализирует — : Left(Horizontal) , Top(Vertical) , Right(Horizontal) , Bottom(Vertical)
59 Пустое тело функции.
```

<a id="sym-24376"></a>

## FIntMargin::FIntMargin

Plugins/2D/Paper2D/Source/Paper2D/Classes/IntMargin.h, строка 62 · function

```
FIntMargin::FIntMargin(int32 InLeft,int32 InTop,int32 InRight,int32 InBottom)
```

AST · строки 62–67

```
63 Инициализирует — : Left(InLeft) , Top(InTop) , Right(InRight) , Bottom(InBottom)
67 Пустое тело функции.
```

<a id="sym-24377"></a>

## FIntMargin::operator +

Plugins/2D/Paper2D/Source/Paper2D/Classes/IntMargin.h, строка 77 · function

```
FIntMargin FIntMargin::operator +(const FIntMargin & InDelta) const
```

Возвращает результат FIntMargin с аргументами Left + InDelta.Left, Top + InDelta.Top, Right + InDelta.Right, Bottom + InDelta.Bottom. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 77–80

```
79 Возвращает FIntMargin(Left + InDelta.Left, Top + InDelta.Top, Right + InDelta.Right, Bottom + InDelta.Bottom)
```

<a id="sym-24378"></a>

## FIntMargin::operator -

Plugins/2D/Paper2D/Source/Paper2D/Classes/IntMargin.h, строка 88 · function

```
FIntMargin FIntMargin::operator -(const FIntMargin & Other) const
```

Возвращает результат FIntMargin с аргументами Left - Other.Left, Top - Other.Top, Right - Other.Right, Bottom - Other.Bottom. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–91

```
90 Возвращает FIntMargin(Left - Other.Left, Top - Other.Top, Right - Other.Right, Bottom - Other.Bottom)
```

<a id="sym-24379"></a>

## FIntMargin::operator ==

Plugins/2D/Paper2D/Source/Paper2D/Classes/IntMargin.h, строка 99 · function

```
bool FIntMargin::operator ==(const FIntMargin & Other) const
```

AST · строки 99–102

```
101 Возвращает (Left == Other.Left) && (Right == Other.Right) && (Top == Other.Top) && (Bottom == Other.Bottom)
```

<a id="sym-24380"></a>

## FIntMargin::operator !=

Plugins/2D/Paper2D/Source/Paper2D/Classes/IntMargin.h, строка 110 · function

```
bool FIntMargin::operator !=(const FIntMargin & Other) const
```

AST · строки 110–113

```
112 Возвращает (Left != Other.Left) || (Right != Other.Right) || (Top != Other.Top) || (Bottom != Other.Bottom)
```

<a id="sym-24381"></a>

## FIntMargin::GetDesiredSize

Plugins/2D/Paper2D/Source/Paper2D/Classes/IntMargin.h, строка 122 · function

```
FIntPoint FIntMargin::GetDesiredSize() const
```

Возвращает результат FIntPoint с аргументами Left + Right, Top + Bottom. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–125

```
124 Возвращает FIntPoint(Left + Right, Top + Bottom)
```

<a id="sym-24382"></a>

## APaperCharacter::PostInitializeComponents

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperCharacter.h, строка 28 · prototype

```
UE_API void APaperCharacter::PostInitializeComponents()
```

[Разбор связанной реализации](symbols-0025.md#sym-24822)

<a id="sym-24383"></a>

## APaperCharacter::GetSprite

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperCharacter.h, строка 31 · function

```
class:UPaperFlipbookComponent * APaperCharacter::GetSprite() const
```

AST · строки 31–31

```
31 Возвращает Sprite
```

<a id="sym-24384"></a>

## FPaperFlipbookKeyFrame::GENERATED_USTRUCT_BODY

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperFlipbook.h, строка 19 · prototype

```
FPaperFlipbookKeyFrame::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-24385"></a>

## FPaperFlipbookKeyFrame::FPaperFlipbookKeyFrame

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperFlipbook.h, строка 27 · function

```
FPaperFlipbookKeyFrame::FPaperFlipbookKeyFrame()
```

AST · строки 27–31

```
28 Инициализирует — : Sprite(nullptr) , FrameRun(1)
30 Пустое тело функции.
```

<a id="sym-24386"></a>

## UPaperFlipbook::GetCollisionSource

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperFlipbook.h, строка 77 · function

```
TEnumAsByte<EFlipbookCollisionMode::Type> UPaperFlipbook::GetCollisionSource() const
```

AST · строки 77–77

```
77 Возвращает CollisionSource
```

<a id="sym-24387"></a>

## UPaperFlipbook::GetFramesPerSecond

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperFlipbook.h, строка 80 · prototype

```
UE_API float UPaperFlipbook::GetFramesPerSecond() const
```

[Разбор связанной реализации](symbols-0025.md#sym-24825)

Комментарий исходника

```
Returns the nominal frame rate to play this flipbook animation back at
```

<a id="sym-24388"></a>

## UPaperFlipbook::GetNumFrames

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperFlipbook.h, строка 84 · prototype

```
UE_API int32 UPaperFlipbook::GetNumFrames() const
```

[Разбор связанной реализации](symbols-0025.md#sym-24826)

Комментарий исходника

```
Returns the total number of frames
```

<a id="sym-24389"></a>

## UPaperFlipbook::GetTotalDuration

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperFlipbook.h, строка 88 · prototype

```
UE_API float UPaperFlipbook::GetTotalDuration() const
```

[Разбор связанной реализации](symbols-0025.md#sym-24827)

Комментарий исходника

```
Returns the total duration in seconds
```

<a id="sym-24390"></a>

## UPaperFlipbook::GetKeyFrameIndexAtTime

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperFlipbook.h, строка 93 · prototype

```
UE_API int32 UPaperFlipbook::GetKeyFrameIndexAtTime(float Time,bool bClampToEnds=false) const
```

[Разбор связанной реализации](symbols-0025.md#sym-24828)

Комментарий исходника

```
Returns the keyframe index that covers the specified time (in seconds), or INDEX_NONE if none exists.
When bClampToEnds is true, it will choose the first or last keyframe if the time is out of range.
```

<a id="sym-24391"></a>

## UPaperFlipbook::GetSpriteAtTime

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperFlipbook.h, строка 98 · prototype

```
UE_API UPaperSprite * UPaperFlipbook::GetSpriteAtTime(float Time,bool bClampToEnds=false) const
```

[Разбор связанной реализации](symbols-0025.md#sym-24829)

Комментарий исходника

```
Returns the sprite at the specified time (in seconds), or nullptr if none exists.
When bClampToEnds is true, it will choose the first or last sprite if the time is out of range.
```

<a id="sym-24392"></a>

## UPaperFlipbook::GetSpriteAtFrame

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperFlipbook.h, строка 102 · prototype

```
UE_API UPaperSprite * UPaperFlipbook::GetSpriteAtFrame(int32 FrameIndex) const
```

[Разбор связанной реализации](symbols-0025.md#sym-24830)

Комментарий исходника

```
Returns the sprite at the specified keyframe index, or nullptr if none exists
```

<a id="sym-24393"></a>

## UPaperFlipbook::GetRenderBounds

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperFlipbook.h, строка 105 · prototype

```
UE_API FBoxSphereBounds UPaperFlipbook::GetRenderBounds() const
```

[Разбор связанной реализации](symbols-0025.md#sym-24834)

Комментарий исходника

```
Returns the render bounds of this sprite
```

<a id="sym-24394"></a>

## UPaperFlipbook::GetNumKeyFrames

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperFlipbook.h, строка 109 · function

```
int32 UPaperFlipbook::GetNumKeyFrames() const
```

Возвращает результат KeyFrames.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 109–112

```
111 Возвращает KeyFrames.Num()
```

<a id="sym-24395"></a>

## UPaperFlipbook::IsValidKeyFrameIndex

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperFlipbook.h, строка 116 · function

```
bool UPaperFlipbook::IsValidKeyFrameIndex(int32 Index) const
```

Возвращает результат KeyFrames.IsValidIndex с аргументами Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–119

```
118 Возвращает KeyFrames.IsValidIndex(Index)
```

<a id="sym-24396"></a>

## UPaperFlipbook::GetKeyFrameChecked

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperFlipbook.h, строка 122 · function

```
const FPaperFlipbookKeyFrame & UPaperFlipbook::GetKeyFrameChecked(int32 Index) const
```

Возвращает результат индексирования KeyFrames значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа KeyFrames.

Границы Ctags · строки 122–125

```
124 Возвращает KeyFrames[Index]
```

<a id="sym-24397"></a>

## UPaperFlipbook::FindSocket

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperFlipbook.h, строка 128 · prototype

```
UE_API bool UPaperFlipbook::FindSocket(FName SocketName,int32 KeyFrameIndex,FTransform & OutLocalTransform)
```

[Разбор связанной реализации](symbols-0025.md#sym-24835)

Комментарий исходника

```
Search for a socket at the specified frame
```

<a id="sym-24398"></a>

## UPaperFlipbook::HasAnySockets

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperFlipbook.h, строка 131 · prototype

```
UE_API bool UPaperFlipbook::HasAnySockets() const
```

[Разбор связанной реализации](symbols-0025.md#sym-24836)

Комментарий исходника

```
Returns true if the flipbook has any sockets
```

<a id="sym-24399"></a>

## UPaperFlipbook::DoesSocketExist

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperFlipbook.h, строка 134 · prototype

```
UE_API bool UPaperFlipbook::DoesSocketExist(FName SocketName) const
```

[Разбор связанной реализации](symbols-0025.md#sym-24837)

Комментарий исходника

```
Returns true if the flipbook has a specific named socket
```

<a id="sym-24400"></a>

## UPaperFlipbook::QuerySupportedSockets

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperFlipbook.h, строка 137 · prototype

```
UE_API void UPaperFlipbook::QuerySupportedSockets(TArray<FComponentSocketDescription> & OutSockets) const
```

[Разбор связанной реализации](symbols-0025.md#sym-24838)

Комментарий исходника

```
Returns a list of all of the sockets
```

<a id="sym-24401"></a>

## UPaperFlipbook::GetDefaultMaterial

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperFlipbook.h, строка 140 · function

```
UMaterialInterface * UPaperFlipbook::GetDefaultMaterial() const
```

AST · строки 140–140

```
140 Возвращает DefaultMaterial
```

<a id="sym-24402"></a>

## UPaperFlipbook::InvalidateCachedData

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperFlipbook.h, строка 143 · prototype

```
UE_API void UPaperFlipbook::InvalidateCachedData()
```

[Разбор связанной реализации](symbols-0025.md#sym-24839)

Комментарий исходника

```
Rebuilds cached data about the animation (such as total number of frames that the keyframes span, etc...)
```

<a id="sym-24403"></a>

## UPaperFlipbook::Serialize

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperFlipbook.h, строка 146 · prototype

```
UE_API void UPaperFlipbook::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0025.md#sym-24831)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-24404"></a>

## UPaperFlipbook::PostLoad

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperFlipbook.h, строка 147 · prototype

```
UE_API void UPaperFlipbook::PostLoad()
```

[Разбор связанной реализации](symbols-0025.md#sym-24832)

<a id="sym-24405"></a>

## UPaperFlipbook::PostEditChangeProperty

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperFlipbook.h, строка 149 · prototype

```
UE_API void UPaperFlipbook::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0025.md#sym-24833)

<a id="sym-24406"></a>

## UPaperFlipbook::ContainsSprite

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperFlipbook.h, строка 154 · prototype

```
UE_API bool UPaperFlipbook::ContainsSprite(UPaperSprite * SpriteAsset) const
```

[Разбор связанной реализации](symbols-0025.md#sym-24840)

Комментарий исходника

```
Returns true if the flipbook asset contains the specified sprite asset in any frames
```

<a id="sym-24407"></a>

## FScopedFlipbookMutator::FScopedFlipbookMutator

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperFlipbook.h, строка 172 · function

```
FScopedFlipbookMutator::FScopedFlipbookMutator(UPaperFlipbook * InFlipbook)
```

AST · строки 172–177

```
173 Инициализирует — : FramesPerSecond(InFlipbook->FramesPerSecond) , KeyFrames(InFlipbook->KeyFrames) , SourceFlipbook(InFlipbook)
176 Пустое тело функции.
```

<a id="sym-24408"></a>

## FScopedFlipbookMutator::~FScopedFlipbookMutator

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperFlipbook.h, строка 179 · function

```
FScopedFlipbookMutator::~FScopedFlipbookMutator()
```

Передаёт управление InvalidateCachedData без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 179–182

```
181 Вызывает InvalidateCachedData()
```

<a id="sym-24409"></a>

## FScopedFlipbookMutator::InvalidateCachedData

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperFlipbook.h, строка 184 · function

```
void FScopedFlipbookMutator::InvalidateCachedData()
```

Передаёт управление SourceFlipbook->InvalidateCachedData без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 184–187

```
186 Вызывает SourceFlipbook->InvalidateCachedData()
```

<a id="sym-24410"></a>

## FScopedFlipbookMutator::GetSourceFlipbook

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperFlipbook.h, строка 189 · function

```
UPaperFlipbook * FScopedFlipbookMutator::GetSourceFlipbook() const
```

AST · строки 189–192

```
191 Возвращает SourceFlipbook
```

<a id="sym-24411"></a>

## APaperFlipbookActor::GetReferencedContentObjects

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperFlipbookActor.h, строка 31 · prototype

```
UE_API bool APaperFlipbookActor::GetReferencedContentObjects(TArray<UObject * > & Objects) const
```

[Разбор связанной реализации](symbols-0025.md#sym-24842)

<a id="sym-24412"></a>

## APaperFlipbookActor::GetRenderComponent

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperFlipbookActor.h, строка 36 · function

```
class:UPaperFlipbookComponent * APaperFlipbookActor::GetRenderComponent() const
```

AST · строки 36–36

```
36 Возвращает RenderComponent
```

<a id="sym-24413"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperFlipbookComponent.h, строка 21 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FFlipbookFinishedPlaySignature)
```

Явное объявление · строки 21–21

```
Объявляет многоадресный делегат. Аргументы объявления — (FFlipbookFinishedPlaySignature). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-24414"></a>

## UPaperFlipbookComponent::SetFlipbook

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperFlipbookComponent.h, строка 77 · prototype

```
UE_API bool UPaperFlipbookComponent::SetFlipbook(class UPaperFlipbook * NewFlipbook)
```

[Разбор связанной реализации](symbols-0025.md#sym-24864)

Комментарий исходника

```
Change the flipbook used by this instance (will reset the play time to 0 if it is a new flipbook).
```

<a id="sym-24415"></a>

## UPaperFlipbookComponent::GetFlipbook

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperFlipbookComponent.h, строка 81 · prototype

```
UE_API UPaperFlipbook * UPaperFlipbookComponent::GetFlipbook()
```

[Разбор связанной реализации](symbols-0025.md#sym-24865)

Комментарий исходника

```
Gets the flipbook used by this instance.
```

<a id="sym-24416"></a>

## UPaperFlipbookComponent::GetSpriteColor

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperFlipbookComponent.h, строка 85 · function

```
FLinearColor UPaperFlipbookComponent::GetSpriteColor() const
```

AST · строки 85–85

```
85 Возвращает SpriteColor
```

<a id="sym-24417"></a>

## UPaperFlipbookComponent::SetSpriteColor

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperFlipbookComponent.h, строка 89 · prototype

```
UE_API void UPaperFlipbookComponent::SetSpriteColor(FLinearColor NewColor)
```

[Разбор связанной реализации](symbols-0025.md#sym-24866)

Комментарий исходника

```
Set color of the sprite
```

<a id="sym-24418"></a>

## UPaperFlipbookComponent::Play

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperFlipbookComponent.h, строка 93 · prototype

```
UE_API void UPaperFlipbookComponent::Play()
```

[Разбор связанной реализации](symbols-0025.md#sym-24868)

Комментарий исходника

```
Start playback of flipbook
```

<a id="sym-24419"></a>

## UPaperFlipbookComponent::PlayFromStart

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperFlipbookComponent.h, строка 97 · prototype

```
UE_API void UPaperFlipbookComponent::PlayFromStart()
```

[Разбор связанной реализации](symbols-0025.md#sym-24869)

Комментарий исходника

```
Start playback of flipbook from the start
```

<a id="sym-24420"></a>

## UPaperFlipbookComponent::Reverse

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperFlipbookComponent.h, строка 101 · prototype

```
UE_API void UPaperFlipbookComponent::Reverse()
```

[Разбор связанной реализации](symbols-0025.md#sym-24870)

Комментарий исходника

```
Start playback of flipbook in reverse
```

<a id="sym-24421"></a>

## UPaperFlipbookComponent::ReverseFromEnd

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperFlipbookComponent.h, строка 105 · prototype

```
UE_API void UPaperFlipbookComponent::ReverseFromEnd()
```

[Разбор связанной реализации](symbols-0025.md#sym-24871)

Комментарий исходника

```
Start playback of flipbook in reverse from the end
```

<a id="sym-24422"></a>

## UPaperFlipbookComponent::Stop

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperFlipbookComponent.h, строка 109 · prototype

```
UE_API void UPaperFlipbookComponent::Stop()
```

[Разбор связанной реализации](symbols-0025.md#sym-24872)

Комментарий исходника

```
Stop playback of flipbook
```

<a id="sym-24423"></a>

## UPaperFlipbookComponent::IsPlaying

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperFlipbookComponent.h, строка 113 · prototype

```
UE_API bool UPaperFlipbookComponent::IsPlaying() const
```

[Разбор связанной реализации](symbols-0025.md#sym-24873)

Комментарий исходника

```
Get whether this flipbook is playing or not.
```

<a id="sym-24424"></a>

## UPaperFlipbookComponent::IsReversing

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperFlipbookComponent.h, строка 117 · prototype

```
UE_API bool UPaperFlipbookComponent::IsReversing() const
```

[Разбор связанной реализации](symbols-0025.md#sym-24874)

Комментарий исходника

```
Get whether we are reversing or not
```

<a id="sym-24425"></a>

## UPaperFlipbookComponent::SetPlaybackPositionInFrames

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperFlipbookComponent.h, строка 121 · prototype

```
UE_API void UPaperFlipbookComponent::SetPlaybackPositionInFrames(int32 NewFramePosition,bool bFireEvents)
```

[Разбор связанной реализации](symbols-0025.md#sym-24875)

Комментарий исходника

```
Jump to a position in the flipbook (expressed in frames). If bFireEvents is true, event functions will fire, otherwise they will not.
```

<a id="sym-24426"></a>

## UPaperFlipbookComponent::GetPlaybackPositionInFrames

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperFlipbookComponent.h, строка 125 · prototype

```
UE_API int32 UPaperFlipbookComponent::GetPlaybackPositionInFrames() const
```

[Разбор связанной реализации](symbols-0025.md#sym-24876)

Комментарий исходника

```
Get the current playback position (in frames) of the flipbook
```

<a id="sym-24427"></a>

## UPaperFlipbookComponent::SetPlaybackPosition

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperFlipbookComponent.h, строка 129 · prototype

```
UE_API void UPaperFlipbookComponent::SetPlaybackPosition(float NewPosition,bool bFireEvents)
```

[Разбор связанной реализации](symbols-0025.md#sym-24877)

Комментарий исходника

```
Jump to a position in the flipbook (expressed in seconds). If bFireEvents is true, event functions will fire, otherwise they will not.
```

<a id="sym-24428"></a>

## UPaperFlipbookComponent::GetPlaybackPosition

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperFlipbookComponent.h, строка 133 · prototype

```
UE_API float UPaperFlipbookComponent::GetPlaybackPosition() const
```

[Разбор связанной реализации](symbols-0025.md#sym-24878)

Комментарий исходника

```
Get the current playback position (in seconds) of the flipbook
```

<a id="sym-24429"></a>

## UPaperFlipbookComponent::SetLooping

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperFlipbookComponent.h, строка 137 · prototype

```
UE_API void UPaperFlipbookComponent::SetLooping(bool bNewLooping)
```

[Разбор связанной реализации](symbols-0025.md#sym-24879)

Комментарий исходника

```
true means we should loop, false means we should not.
```

<a id="sym-24430"></a>

## UPaperFlipbookComponent::IsLooping

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperFlipbookComponent.h, строка 141 · prototype

```
UE_API bool UPaperFlipbookComponent::IsLooping() const
```

[Разбор связанной реализации](symbols-0025.md#sym-24880)

Комментарий исходника

```
Get whether we are looping or not
```

<a id="sym-24431"></a>

## UPaperFlipbookComponent::SetPlayRate

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperFlipbookComponent.h, строка 145 · prototype

```
UE_API void UPaperFlipbookComponent::SetPlayRate(float NewRate)
```

[Разбор связанной реализации](symbols-0025.md#sym-24881)

Комментарий исходника

```
Sets the new play rate for this flipbook
```

<a id="sym-24432"></a>

## UPaperFlipbookComponent::GetPlayRate

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperFlipbookComponent.h, строка 149 · prototype

```
UE_API float UPaperFlipbookComponent::GetPlayRate() const
```

[Разбор связанной реализации](symbols-0025.md#sym-24882)

Комментарий исходника

```
Get the current play rate for this flipbook
```

<a id="sym-24433"></a>

## UPaperFlipbookComponent::SetNewTime

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperFlipbookComponent.h, строка 153 · prototype

```
UE_API void UPaperFlipbookComponent::SetNewTime(float NewTime)
```

[Разбор связанной реализации](symbols-0025.md#sym-24883)

Комментарий исходника

```
Set the new playback position time to use
```

<a id="sym-24434"></a>

## UPaperFlipbookComponent::GetFlipbookLength

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperFlipbookComponent.h, строка 157 · prototype

```
UE_API float UPaperFlipbookComponent::GetFlipbookLength() const
```

[Разбор связанной реализации](symbols-0025.md#sym-24884)

Комментарий исходника

```
Get length of the flipbook (in seconds)
```

<a id="sym-24435"></a>

## UPaperFlipbookComponent::GetFlipbookLengthInFrames

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperFlipbookComponent.h, строка 161 · prototype

```
UE_API int32 UPaperFlipbookComponent::GetFlipbookLengthInFrames() const
```

[Разбор связанной реализации](symbols-0025.md#sym-24885)

Комментарий исходника

```
Get length of the flipbook (in frames)
```

<a id="sym-24436"></a>

## UPaperFlipbookComponent::GetFlipbookFramerate

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperFlipbookComponent.h, строка 165 · prototype

```
UE_API float UPaperFlipbookComponent::GetFlipbookFramerate() const
```

[Разбор связанной реализации](symbols-0025.md#sym-24886)

Комментарий исходника

```
Get the nominal framerate that the flipbook will be played back at (ignoring PlayRate), in frames per second
```

<a id="sym-24437"></a>

## UPaperFlipbookComponent::OnRep_SourceFlipbook

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperFlipbookComponent.h, строка 169 · prototype

```
UE_API void UPaperFlipbookComponent::OnRep_SourceFlipbook(class UPaperFlipbook * OldFlipbook)
```

[Разбор связанной реализации](symbols-0025.md#sym-24860)

<a id="sym-24438"></a>

## UPaperFlipbookComponent::CalculateCurrentFrame

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperFlipbookComponent.h, строка 171 · prototype

```
UE_API void UPaperFlipbookComponent::CalculateCurrentFrame()
```

[Разбор связанной реализации](symbols-0025.md#sym-24856)

<a id="sym-24439"></a>

## UPaperFlipbookComponent::GetSpriteAtCachedIndex

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperFlipbookComponent.h, строка 172 · prototype

```
UE_API UPaperSprite * UPaperFlipbookComponent::GetSpriteAtCachedIndex() const
```

[Разбор связанной реализации](symbols-0025.md#sym-24844)

<a id="sym-24440"></a>

## UPaperFlipbookComponent::TickFlipbook

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperFlipbookComponent.h, строка 174 · prototype

```
UE_API void UPaperFlipbookComponent::TickFlipbook(float DeltaTime)
```

[Разбор связанной реализации](symbols-0025.md#sym-24858)

<a id="sym-24441"></a>

## UPaperFlipbookComponent::FlipbookChangedPhysicsState

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperFlipbookComponent.h, строка 175 · prototype

```
UE_API void UPaperFlipbookComponent::FlipbookChangedPhysicsState()
```

[Разбор связанной реализации](symbols-0025.md#sym-24857)

<a id="sym-24442"></a>

## UPaperFlipbookComponent::CreateRenderState_Concurrent

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperFlipbookComponent.h, строка 179 · function

```
void UPaperFlipbookComponent::CreateRenderState_Concurrent(FRegisterComponentContext * Context)
```

Передаёт управление Super::CreateRenderState_Concurrent с аргументами nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 179–182

```
181 Вызывает Super::CreateRenderState_Concurrent(nullptr)
```

<a id="sym-24443"></a>

## UPaperFlipbookComponent::Serialize

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperFlipbookComponent.h, строка 186 · prototype

```
UE_API void UPaperFlipbookComponent::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0025.md#sym-24845)

Комментарий исходника

```
UObject interface
```

<a id="sym-24444"></a>

## UPaperFlipbookComponent::PostLoad

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperFlipbookComponent.h, строка 187 · prototype

```
UE_API void UPaperFlipbookComponent::PostLoad()
```

[Разбор связанной реализации](symbols-0025.md#sym-24846)

<a id="sym-24445"></a>

## UPaperFlipbookComponent::TickComponent

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperFlipbookComponent.h, строка 191 · prototype

```
UE_API void UPaperFlipbookComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

[Разбор связанной реализации](symbols-0025.md#sym-24861)

Комментарий исходника

```
UActorComponent interface
```

<a id="sym-24446"></a>

## UPaperFlipbookComponent::SendRenderDynamicData_Concurrent

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperFlipbookComponent.h, строка 192 · prototype

```
UE_API void UPaperFlipbookComponent::SendRenderDynamicData_Concurrent()
```

[Разбор связанной реализации](symbols-0025.md#sym-24862)

<a id="sym-24447"></a>

## UPaperFlipbookComponent::AdditionalStatObject

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperFlipbookComponent.h, строка 193 · prototype

```
UE_API const UObject * UPaperFlipbookComponent::AdditionalStatObject() const
```

[Разбор связанной реализации](symbols-0025.md#sym-24867)

<a id="sym-24448"></a>

## UPaperFlipbookComponent::CheckForErrors

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperFlipbookComponent.h, строка 195 · prototype

```
UE_API void UPaperFlipbookComponent::CheckForErrors()
```

[Разбор связанной реализации](symbols-0025.md#sym-24891)

<a id="sym-24449"></a>

## UPaperFlipbookComponent::HasAnySockets

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperFlipbookComponent.h, строка 200 · prototype

```
UE_API bool UPaperFlipbookComponent::HasAnySockets() const
```

[Разбор связанной реализации](symbols-0025.md#sym-24887)

Комментарий исходника

```
USceneComponent interface
```

<a id="sym-24450"></a>

## UPaperFlipbookComponent::DoesSocketExist

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperFlipbookComponent.h, строка 201 · prototype

```
UE_API bool UPaperFlipbookComponent::DoesSocketExist(FName InSocketName) const
```

[Разбор связанной реализации](symbols-0025.md#sym-24888)

<a id="sym-24451"></a>

## UPaperFlipbookComponent::GetSocketTransform

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperFlipbookComponent.h, строка 202 · prototype

```
UE_API FTransform UPaperFlipbookComponent::GetSocketTransform(FName InSocketName,ERelativeTransformSpace TransformSpace=RTS_World) const
```

[Разбор связанной реализации](symbols-0025.md#sym-24889)

<a id="sym-24452"></a>

## UPaperFlipbookComponent::QuerySupportedSockets

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperFlipbookComponent.h, строка 203 · prototype

```
UE_API void UPaperFlipbookComponent::QuerySupportedSockets(TArray<FComponentSocketDescription> & OutSockets) const
```

[Разбор связанной реализации](symbols-0025.md#sym-24890)

<a id="sym-24453"></a>

## UPaperFlipbookComponent::CreateSceneProxy

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperFlipbookComponent.h, строка 207 · prototype

```
UE_API FPrimitiveSceneProxy * UPaperFlipbookComponent::CreateSceneProxy()
```

[Разбор связанной реализации](symbols-0025.md#sym-24847)

Комментарий исходника

```
UPrimitiveComponent interface
```

<a id="sym-24454"></a>

## UPaperFlipbookComponent::CalcBounds

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperFlipbookComponent.h, строка 208 · prototype

```
UE_API FBoxSphereBounds UPaperFlipbookComponent::CalcBounds(const FTransform & LocalToWorld) const
```

[Разбор связанной реализации](symbols-0025.md#sym-24849)

<a id="sym-24455"></a>

## UPaperFlipbookComponent::GetUsedTextures

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperFlipbookComponent.h, строка 209 · prototype

```
UE_API void UPaperFlipbookComponent::GetUsedTextures(TArray<UTexture * > & OutTextures,EMaterialQualityLevel::Type QualityLevel)
```

[Разбор связанной реализации](symbols-0025.md#sym-24850)

<a id="sym-24456"></a>

## UPaperFlipbookComponent::GetMaterial

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperFlipbookComponent.h, строка 210 · prototype

```
UE_API UMaterialInterface * UPaperFlipbookComponent::GetMaterial(int32 MaterialIndex) const
```

[Разбор связанной реализации](symbols-0025.md#sym-24851)

<a id="sym-24457"></a>

## UPaperFlipbookComponent::GetUsedMaterials

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperFlipbookComponent.h, строка 211 · prototype

```
UE_API void UPaperFlipbookComponent::GetUsedMaterials(TArray<UMaterialInterface * > & OutMaterials,bool bGetDebugMaterials=false) const
```

[Разбор связанной реализации](symbols-0025.md#sym-24852)

<a id="sym-24458"></a>

## UPaperFlipbookComponent::GetStreamingRenderAssetInfo

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperFlipbookComponent.h, строка 212 · prototype

```
UE_API void UPaperFlipbookComponent::GetStreamingRenderAssetInfo(FStreamingTextureLevelContext & LevelContext,TArray<FStreamingRenderAssetPrimitiveInfo> & OutStreamingTextures) const
```

[Разбор связанной реализации](symbols-0025.md#sym-24853)

<a id="sym-24459"></a>

## UPaperFlipbookComponent::GetNumMaterials

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperFlipbookComponent.h, строка 213 · prototype

```
UE_API int32 UPaperFlipbookComponent::GetNumMaterials() const
```

[Разбор связанной реализации](symbols-0025.md#sym-24854)

<a id="sym-24460"></a>

## UPaperFlipbookComponent::GetBodySetup

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperFlipbookComponent.h, строка 214 · prototype

```
UE_API UBodySetup * UPaperFlipbookComponent::GetBodySetup()
```

[Разбор связанной реализации](symbols-0025.md#sym-24855)

<a id="sym-24461"></a>

## APaperGroupedSpriteActor::GetReferencedContentObjects

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperGroupedSpriteActor.h, строка 30 · prototype

```
UE_API bool APaperGroupedSpriteActor::GetReferencedContentObjects(TArray<UObject * > & Objects) const
```

[Разбор связанной реализации](symbols-0025.md#sym-24897)

<a id="sym-24462"></a>

## APaperGroupedSpriteActor::GetRenderComponent

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperGroupedSpriteActor.h, строка 35 · function

```
UPaperGroupedSpriteComponent * APaperGroupedSpriteActor::GetRenderComponent() const
```

AST · строки 35–35

```
35 Возвращает RenderComponent
```

<a id="sym-24463"></a>

## FSpriteInstanceData::GENERATED_USTRUCT_BODY

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperGroupedSpriteComponent.h, строка 22 · prototype

```
FSpriteInstanceData::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-24464"></a>

## FSpriteInstanceData::IsValidInstance

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperGroupedSpriteComponent.h, строка 36 · function

```
bool FSpriteInstanceData::IsValidInstance() const
```

Результат определяет оператор != для левого операнда SourceSprite и правого операнда nullptr.

AST · строки 36–39

```
38 Возвращает SourceSprite != nullptr
```

<a id="sym-24465"></a>

## FSpriteInstanceData::FSpriteInstanceData

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperGroupedSpriteComponent.h, строка 42 · function

```
FSpriteInstanceData::FSpriteInstanceData()
```

AST · строки 42–48

```
43 Инициализирует — : Transform(FMatrix::Identity) , SourceSprite(nullptr) , VertexColor(FColor::White) , MaterialIndex(INDEX_NONE)
47 Пустое тело функции.
```

<a id="sym-24466"></a>

## UPaperGroupedSpriteComponent::AddInstance

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperGroupedSpriteComponent.h, строка 78 · prototype

```
UE_API int32 UPaperGroupedSpriteComponent::AddInstance(const FTransform & Transform,UPaperSprite * Sprite,bool bWorldSpace=false,FLinearColor Color=FLinearColor::White)
```

[Разбор связанной реализации](symbols-0025.md#sym-24899)

Комментарий исходника

```
Add an instance to this component. Transform can be given either in the local space of this component or world space.
```

<a id="sym-24467"></a>

## UPaperGroupedSpriteComponent::AddInstanceWithMaterial

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperGroupedSpriteComponent.h, строка 80 · prototype

```
UE_API int32 UPaperGroupedSpriteComponent::AddInstanceWithMaterial(const FTransform & Transform,UPaperSprite * Sprite,UMaterialInterface * MaterialOverride=nullptr,bool bWorldSpace=false,FLinearColor Color=FLinearColor::White)
```

[Разбор связанной реализации](symbols-0025.md#sym-24900)

<a id="sym-24468"></a>

## UPaperGroupedSpriteComponent::GetInstanceTransform

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperGroupedSpriteComponent.h, строка 84 · prototype

```
UE_API bool UPaperGroupedSpriteComponent::GetInstanceTransform(int32 InstanceIndex,FTransform & OutInstanceTransform,bool bWorldSpace=false) const
```

[Разбор связанной реализации](symbols-0025.md#sym-24901)

Комментарий исходника

```
Get the transform for the instance specified. Instance is returned in local space of this component unless bWorldSpace is set.  Returns True on success.
```

<a id="sym-24469"></a>

## UPaperGroupedSpriteComponent::OnUpdateTransform

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperGroupedSpriteComponent.h, строка 86 · prototype

```
UE_API void UPaperGroupedSpriteComponent::OnUpdateTransform(EUpdateTransformFlags UpdateTransformFlags,ETeleportType Teleport)
```

[Разбор связанной реализации](symbols-0025.md#sym-24902)

<a id="sym-24470"></a>

## UPaperGroupedSpriteComponent::UpdateInstanceTransform

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperGroupedSpriteComponent.h, строка 90 · prototype

```
UE_API bool UPaperGroupedSpriteComponent::UpdateInstanceTransform(int32 InstanceIndex,const FTransform & NewInstanceTransform,bool bWorldSpace=false,bool bMarkRenderStateDirty=true,bool bTeleport=false)
```

[Разбор связанной реализации](symbols-0025.md#sym-24903)

Комментарий исходника

```
Update the transform for the instance specified. Instance is given in local space of this component unless bWorldSpace is set.  Returns True on success.
```

<a id="sym-24471"></a>

## UPaperGroupedSpriteComponent::UpdateInstanceColor

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperGroupedSpriteComponent.h, строка 94 · prototype

```
UE_API bool UPaperGroupedSpriteComponent::UpdateInstanceColor(int32 InstanceIndex,FLinearColor NewInstanceColor,bool bMarkRenderStateDirty=true)
```

[Разбор связанной реализации](symbols-0025.md#sym-24904)

Комментарий исходника

```
Update the color for the instance specified. Returns True on success.
```

<a id="sym-24472"></a>

## UPaperGroupedSpriteComponent::RemoveInstance

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperGroupedSpriteComponent.h, строка 98 · prototype

```
UE_API bool UPaperGroupedSpriteComponent::RemoveInstance(int32 InstanceIndex)
```

[Разбор связанной реализации](symbols-0025.md#sym-24905)

Комментарий исходника

```
Remove the instance specified. Returns True on success.
```

<a id="sym-24473"></a>

## UPaperGroupedSpriteComponent::ClearInstances

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperGroupedSpriteComponent.h, строка 102 · prototype

```
UE_API void UPaperGroupedSpriteComponent::ClearInstances()
```

[Разбор связанной реализации](symbols-0025.md#sym-24906)

Комментарий исходника

```
Clear all instances being rendered by this component
```

<a id="sym-24474"></a>

## UPaperGroupedSpriteComponent::GetInstanceCount

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperGroupedSpriteComponent.h, строка 106 · prototype

```
UE_API int32 UPaperGroupedSpriteComponent::GetInstanceCount() const
```

[Разбор связанной реализации](symbols-0025.md#sym-24907)

Комментарий исходника

```
Get the number of instances in this component
```

<a id="sym-24475"></a>

## UPaperGroupedSpriteComponent::SortInstancesAlongAxis

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperGroupedSpriteComponent.h, строка 110 · prototype

```
UE_API void UPaperGroupedSpriteComponent::SortInstancesAlongAxis(FVector WorldSpaceSortAxis)
```

[Разбор связанной реализации](symbols-0025.md#sym-24934)

Комментарий исходника

```
Sort all instances by their world space position along the specified axis
```

<a id="sym-24476"></a>

## UPaperGroupedSpriteComponent::ShouldCreatePhysicsState

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperGroupedSpriteComponent.h, строка 113 · prototype

```
UE_API bool UPaperGroupedSpriteComponent::ShouldCreatePhysicsState() const
```

[Разбор связанной реализации](symbols-0025.md#sym-24908)

Комментарий исходника

```
UActorComponent interface
```

<a id="sym-24477"></a>

## UPaperGroupedSpriteComponent::OnCreatePhysicsState

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperGroupedSpriteComponent.h, строка 115 · prototype

```
UE_API void UPaperGroupedSpriteComponent::OnCreatePhysicsState()
```

[Разбор связанной реализации](symbols-0025.md#sym-24909)

<a id="sym-24478"></a>

## UPaperGroupedSpriteComponent::OnDestroyPhysicsState

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperGroupedSpriteComponent.h, строка 116 · prototype

```
UE_API void UPaperGroupedSpriteComponent::OnDestroyPhysicsState()
```

[Разбор связанной реализации](symbols-0025.md#sym-24910)

<a id="sym-24479"></a>

## UPaperGroupedSpriteComponent::AdditionalStatObject

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperGroupedSpriteComponent.h, строка 118 · prototype

```
UE_API const UObject * UPaperGroupedSpriteComponent::AdditionalStatObject() const
```

[Разбор связанной реализации](symbols-0025.md#sym-24911)

<a id="sym-24480"></a>

## UPaperGroupedSpriteComponent::CheckForErrors

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperGroupedSpriteComponent.h, строка 120 · prototype

```
UE_API void UPaperGroupedSpriteComponent::CheckForErrors()
```

[Разбор связанной реализации](symbols-0025.md#sym-24912)

<a id="sym-24481"></a>

## UPaperGroupedSpriteComponent::CreateSceneProxy

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperGroupedSpriteComponent.h, строка 125 · prototype

```
UE_API FPrimitiveSceneProxy * UPaperGroupedSpriteComponent::CreateSceneProxy()
```

[Разбор связанной реализации](symbols-0025.md#sym-24913)

Комментарий исходника

```
UPrimitiveComponent interface
```

<a id="sym-24482"></a>

## UPaperGroupedSpriteComponent::CanEditSimulatePhysics

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperGroupedSpriteComponent.h, строка 126 · prototype

```
UE_API bool UPaperGroupedSpriteComponent::CanEditSimulatePhysics()
```

[Разбор связанной реализации](symbols-0025.md#sym-24914)

<a id="sym-24483"></a>

## UPaperGroupedSpriteComponent::CalcBounds

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperGroupedSpriteComponent.h, строка 127 · prototype

```
UE_API FBoxSphereBounds UPaperGroupedSpriteComponent::CalcBounds(const FTransform & BoundTransform) const
```

[Разбор связанной реализации](symbols-0025.md#sym-24915)

<a id="sym-24484"></a>

## UPaperGroupedSpriteComponent::GetUsedTextures

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperGroupedSpriteComponent.h, строка 128 · prototype

```
UE_API void UPaperGroupedSpriteComponent::GetUsedTextures(TArray<UTexture * > & OutTextures,EMaterialQualityLevel::Type QualityLevel)
```

[Разбор связанной реализации](symbols-0025.md#sym-24926)

<a id="sym-24485"></a>

## UPaperGroupedSpriteComponent::GetMaterial

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperGroupedSpriteComponent.h, строка 129 · prototype

```
UE_API UMaterialInterface * UPaperGroupedSpriteComponent::GetMaterial(int32 MaterialIndex) const
```

[Разбор связанной реализации](symbols-0025.md#sym-24927)

<a id="sym-24486"></a>

## UPaperGroupedSpriteComponent::GetNumMaterials

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperGroupedSpriteComponent.h, строка 130 · prototype

```
UE_API int32 UPaperGroupedSpriteComponent::GetNumMaterials() const
```

[Разбор связанной реализации](symbols-0025.md#sym-24928)

<a id="sym-24487"></a>

## UPaperGroupedSpriteComponent::DoCustomNavigableGeometryExport

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperGroupedSpriteComponent.h, строка 131 · prototype

```
UE_API bool UPaperGroupedSpriteComponent::DoCustomNavigableGeometryExport(FNavigableGeometryExport & GeomExport) const
```

[Разбор связанной реализации](symbols-0025.md#sym-24929)

<a id="sym-24488"></a>

## UPaperGroupedSpriteComponent::GetNavigationData

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperGroupedSpriteComponent.h, строка 132 · prototype

```
UE_API void UPaperGroupedSpriteComponent::GetNavigationData(FNavigationRelevantData & Data) const
```

[Разбор связанной реализации](symbols-0025.md#sym-24930)

<a id="sym-24489"></a>

## UPaperGroupedSpriteComponent::PostEditChangeProperty

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperGroupedSpriteComponent.h, строка 137 · prototype

```
UE_API void UPaperGroupedSpriteComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0025.md#sym-24916)

<a id="sym-24490"></a>

## UPaperGroupedSpriteComponent::PostEditChangeChainProperty

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperGroupedSpriteComponent.h, строка 138 · prototype

```
UE_API void UPaperGroupedSpriteComponent::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0025.md#sym-24917)

<a id="sym-24491"></a>

## UPaperGroupedSpriteComponent::PostEditUndo

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperGroupedSpriteComponent.h, строка 139 · prototype

```
UE_API void UPaperGroupedSpriteComponent::PostEditUndo()
```

[Разбор связанной реализации](symbols-0025.md#sym-24918)

<a id="sym-24492"></a>

## UPaperGroupedSpriteComponent::ContainsSprite

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperGroupedSpriteComponent.h, строка 144 · prototype

```
UE_API bool UPaperGroupedSpriteComponent::ContainsSprite(UPaperSprite * SpriteAsset) const
```

[Разбор связанной реализации](symbols-0025.md#sym-24932)

Комментарий исходника

```
Returns true if this component references the specified sprite asset
```

<a id="sym-24493"></a>

## UPaperGroupedSpriteComponent::GetReferencedSpriteAssets

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperGroupedSpriteComponent.h, строка 147 · prototype

```
UE_API void UPaperGroupedSpriteComponent::GetReferencedSpriteAssets(TArray<UObject * > & InOutObjects) const
```

[Разбор связанной реализации](symbols-0025.md#sym-24933)

Комментарий исходника

```
Adds all referenced sprite assets to the specified list
```

<a id="sym-24494"></a>

## UPaperGroupedSpriteComponent::GetNavigationPerInstanceTransforms

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperGroupedSpriteComponent.h, строка 150 · prototype

```
UE_API void UPaperGroupedSpriteComponent::GetNavigationPerInstanceTransforms(const FBox & AreaBox,TArray<FTransform> & OutInstanceTransforms) const
```

[Разбор связанной реализации](symbols-0025.md#sym-24931)

Комментарий исходника

```
Handles request from navigation system to gather instance transforms in a specific area box
```

<a id="sym-24495"></a>

## UPaperGroupedSpriteComponent::GetPerInstanceSpriteData

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperGroupedSpriteComponent.h, строка 152 · function

```
const TArray<FSpriteInstanceData> & UPaperGroupedSpriteComponent::GetPerInstanceSpriteData() const
```

Границы Ctags · строки 152–155

```
154 Возвращает PerInstanceSpriteData
```

<a id="sym-24496"></a>

## UPaperGroupedSpriteComponent::ReleasePerInstanceRenderData

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperGroupedSpriteComponent.h, строка 162 · prototype

```
UE_API void UPaperGroupedSpriteComponent::ReleasePerInstanceRenderData()
```

Комментарий исходника

```
Transfers ownership of instance render data to a render thread
instance render data will be released in scene proxy dtor or on render thread task
```

<a id="sym-24497"></a>

## UPaperGroupedSpriteComponent::CreateAllInstanceBodies

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperGroupedSpriteComponent.h, строка 165 · prototype

```
UE_API void UPaperGroupedSpriteComponent::CreateAllInstanceBodies()
```

[Разбор связанной реализации](symbols-0025.md#sym-24919)

Комментарий исходника

```
Creates body instances for all instances owned by this component
```

<a id="sym-24498"></a>

## UPaperGroupedSpriteComponent::ClearAllInstanceBodies

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperGroupedSpriteComponent.h, строка 168 · prototype

```
UE_API void UPaperGroupedSpriteComponent::ClearAllInstanceBodies()
```

[Разбор связанной реализации](symbols-0025.md#sym-24920)

Комментарий исходника

```
Terminate all body instances owned by this component
```

<a id="sym-24499"></a>

## UPaperGroupedSpriteComponent::SetupNewInstanceData

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperGroupedSpriteComponent.h, строка 171 · prototype

```
UE_API void UPaperGroupedSpriteComponent::SetupNewInstanceData(FSpriteInstanceData & InOutNewInstanceData,int32 InInstanceIndex,const FTransform & InInstanceTransform,UPaperSprite * InSprite,UMaterialInterface * MaterialOverride,const FColor & InColor)
```

[Разбор связанной реализации](symbols-0025.md#sym-24921)

Комментарий исходника

```
Sets up new instance data to sensible defaults, creates physics counterparts if possible
```

<a id="sym-24500"></a>

## UPaperGroupedSpriteComponent::InitInstanceBody

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperGroupedSpriteComponent.h, строка 174 · prototype

```
UE_API FBodyInstance * UPaperGroupedSpriteComponent::InitInstanceBody(int32 InstanceIndex,const FSpriteInstanceData & InstanceData,FPhysScene * PhysScene)
```

[Разбор связанной реализации](symbols-0025.md#sym-24922)

Комментарий исходника

```
Creates a body instance for the specified instance data if that sprite has defined collision
```

<a id="sym-24501"></a>

## UPaperGroupedSpriteComponent::RebuildInstances

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperGroupedSpriteComponent.h, строка 177 · prototype

```
UE_API void UPaperGroupedSpriteComponent::RebuildInstances()
```

[Разбор связанной реализации](symbols-0025.md#sym-24923)

Комментарий исходника

```
Invalidates the render and collision state
```

<a id="sym-24502"></a>

## UPaperGroupedSpriteComponent::RebuildMaterialList

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperGroupedSpriteComponent.h, строка 180 · prototype

```
UE_API void UPaperGroupedSpriteComponent::RebuildMaterialList()
```

[Разбор связанной реализации](symbols-0025.md#sym-24924)

Комментарий исходника

```
Creates the material list from the instances
```

<a id="sym-24503"></a>

## UPaperGroupedSpriteComponent::UpdateMaterialList

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperGroupedSpriteComponent.h, строка 183 · prototype

```
UE_API int32 UPaperGroupedSpriteComponent::UpdateMaterialList(UPaperSprite * Sprite,UMaterialInterface * MaterialOverride)
```

[Разбор связанной реализации](symbols-0025.md#sym-24925)

Комментарий исходника

```
Adds to the material list from a single sprite
```

<a id="sym-24504"></a>

## FPaperSpriteSocket::GENERATED_USTRUCT_BODY

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperSprite.h, строка 22 · prototype

```
FPaperSpriteSocket::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-24505"></a>

## UPaperSprite::Serialize

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperSprite.h, строка 183 · prototype

```
UE_API void UPaperSprite::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0026.md#sym-25067)

Комментарий исходника

```
UObject interface
```

<a id="sym-24506"></a>

## UPaperSprite::PostLoad

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperSprite.h, строка 184 · prototype

```
UE_API void UPaperSprite::PostLoad()
```

[Разбор связанной реализации](symbols-0026.md#sym-25068)

<a id="sym-24507"></a>

## UPaperSprite::GetAssetRegistryTags

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperSprite.h, строка 186 · prototype

```
UE_API void UPaperSprite::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-0026.md#sym-25055)

<a id="sym-24508"></a>

## UPaperSprite::PostEditChangeProperty

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperSprite.h, строка 187 · prototype

```
UE_API void UPaperSprite::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0026.md#sym-25021)

<a id="sym-24509"></a>

## UPaperSprite::GetSlateAtlasData

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperSprite.h, строка 192 · prototype

```
UE_API FSlateAtlasData UPaperSprite::GetSlateAtlasData() const
```

[Разбор связанной реализации](symbols-0026.md#sym-25056)

Комментарий исходника

```
ISlateTextureAtlasInterface interface
```

<a id="sym-24510"></a>

## UPaperSprite::ConvertTextureSpaceToPivotSpace

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperSprite.h, строка 196 · prototype

```
UE_API FVector2D UPaperSprite::ConvertTextureSpaceToPivotSpace(FVector2D Input) const
```

[Разбор связанной реализации](symbols-0026.md#sym-25045)

<a id="sym-24511"></a>

## UPaperSprite::ConvertPivotSpaceToTextureSpace

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperSprite.h, строка 197 · prototype

```
UE_API FVector2D UPaperSprite::ConvertPivotSpaceToTextureSpace(FVector2D Input) const
```

[Разбор связанной реализации](symbols-0026.md#sym-25046)

<a id="sym-24512"></a>

## UPaperSprite::ConvertTextureSpaceToPivotSpace

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperSprite.h, строка 198 · prototype

```
UE_API FVector UPaperSprite::ConvertTextureSpaceToPivotSpace(FVector Input) const
```

[Разбор связанной реализации](symbols-0026.md#sym-25047)

<a id="sym-24513"></a>

## UPaperSprite::ConvertPivotSpaceToTextureSpace

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperSprite.h, строка 199 · prototype

```
UE_API FVector UPaperSprite::ConvertPivotSpaceToTextureSpace(FVector Input) const
```

[Разбор связанной реализации](symbols-0026.md#sym-25048)

<a id="sym-24514"></a>

## UPaperSprite::ConvertWorldSpaceToTextureSpace

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperSprite.h, строка 200 · prototype

```
UE_API FVector2D UPaperSprite::ConvertWorldSpaceToTextureSpace(const FVector & WorldPoint) const
```

[Разбор связанной реализации](symbols-0026.md#sym-25050)

<a id="sym-24515"></a>

## UPaperSprite::ConvertWorldSpaceDeltaToTextureSpace

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperSprite.h, строка 201 · prototype

```
UE_API FVector2D UPaperSprite::ConvertWorldSpaceDeltaToTextureSpace(const FVector & WorldDelta,bool bIgnoreRotation=false) const
```

[Разбор связанной реализации](symbols-0026.md#sym-25051)

<a id="sym-24516"></a>

## UPaperSprite::ConvertTextureSpaceToWorldSpace

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperSprite.h, строка 204 · prototype

```
UE_API FVector UPaperSprite::ConvertTextureSpaceToWorldSpace(const FVector2D & SourcePoint) const
```

[Разбор связанной реализации](symbols-0026.md#sym-25049)

Комментарий исходника

```
World space WRT the sprite editor *only*
```

<a id="sym-24517"></a>

## UPaperSprite::GetPivotToWorld

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperSprite.h, строка 205 · prototype

```
UE_API FTransform UPaperSprite::GetPivotToWorld() const
```

[Разбор связанной реализации](symbols-0026.md#sym-25052)

<a id="sym-24518"></a>

## UPaperSprite::GetRawPivotPosition

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperSprite.h, строка 208 · prototype

```
UE_API FVector2D UPaperSprite::GetRawPivotPosition() const
```

[Разбор связанной реализации](symbols-0026.md#sym-25053)

Комментарий исходника

```
Returns the raw pivot position (ignoring pixel snapping)
```

<a id="sym-24519"></a>

## UPaperSprite::GetPivotPosition

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperSprite.h, строка 211 · prototype

```
UE_API FVector2D UPaperSprite::GetPivotPosition() const
```

[Разбор связанной реализации](symbols-0026.md#sym-25054)

Комментарий исходника

```
Returns the current pivot position in texture space
```

<a id="sym-24520"></a>

## UPaperSprite::GetCollisionThickness

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperSprite.h, строка 214 · function

```
float UPaperSprite::GetCollisionThickness() const
```

AST · строки 214–217

```
216 Возвращает CollisionThickness
```

<a id="sym-24521"></a>

## UPaperSprite::GetSpriteCollisionDomain

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperSprite.h, строка 220 · function

```
ESpriteCollisionMode::Type UPaperSprite::GetSpriteCollisionDomain() const
```

AST · строки 220–223

```
222 Возвращает SpriteCollisionDomain
```

<a id="sym-24522"></a>

## UPaperSprite::RescaleSpriteData

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperSprite.h, строка 226 · prototype

```
UE_API void UPaperSprite::RescaleSpriteData(UTexture2D * Texture)
```

[Разбор связанной реализации](symbols-0026.md#sym-25022)

Комментарий исходника

```
Rescale properties to handle source texture size change
```

<a id="sym-24523"></a>

## UPaperSprite::NeedRescaleSpriteData

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperSprite.h, строка 227 · prototype

```
UE_API bool UPaperSprite::NeedRescaleSpriteData()
```

[Разбор связанной реализации](symbols-0026.md#sym-25026)

<a id="sym-24524"></a>

## UPaperSprite::RebuildData

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperSprite.h, строка 230 · prototype

```
UE_API void UPaperSprite::RebuildData()
```

[Разбор связанной реализации](symbols-0026.md#sym-25039)

Комментарий исходника

```
This is a generic "rebuild all" function that calls RebuildCollisionData() and then RebuildRenderData().
```

<a id="sym-24525"></a>

## UPaperSprite::RebuildCollisionData

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperSprite.h, строка 231 · prototype

```
UE_API void UPaperSprite::RebuildCollisionData()
```

[Разбор связанной реализации](symbols-0026.md#sym-25030)

<a id="sym-24526"></a>

## UPaperSprite::RebuildRenderData

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperSprite.h, строка 232 · prototype

```
UE_API void UPaperSprite::RebuildRenderData()
```

[Разбор связанной реализации](symbols-0026.md#sym-25031)

<a id="sym-24527"></a>

## UPaperSprite::ExtractSourceRegionFromTexturePoint

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperSprite.h, строка 234 · prototype

```
UE_API void UPaperSprite::ExtractSourceRegionFromTexturePoint(const FVector2D & Point)
```

[Разбор связанной реализации](symbols-0026.md#sym-25015)

<a id="sym-24528"></a>

## UPaperSprite::FindTextureBoundingBox

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperSprite.h, строка 238 · prototype

```
UE_API void UPaperSprite::FindTextureBoundingBox(float AlphaThreshold,FVector2D & OutBoxPosition,FVector2D & OutBoxSize)
```

[Разбор связанной реализации](symbols-0026.md#sym-25032)

Комментарий исходника

```
Evaluates the SourceUV/SourceDimensons rectangle, finding the tightest bounds that still include all pixels with alpha above AlphaThreshold.
The output box position is the top left corner of the box, not the center.
```

<a id="sym-24529"></a>

## UPaperSprite::FindContours

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperSprite.h, строка 240 · prototype

```
UE_API void UPaperSprite::FindContours(const FIntPoint & ScanPos,const FIntPoint & ScanSize,float AlphaThreshold,float Detail,UTexture2D * Texture,TArray<TArray<FIntPoint>> & OutPoints)
```

[Разбор связанной реализации](symbols-0026.md#sym-25036)

<a id="sym-24530"></a>

## UPaperSprite::ExtractRectsFromTexture

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperSprite.h, строка 241 · prototype

```
UE_API void UPaperSprite::ExtractRectsFromTexture(UTexture2D * Texture,TArray<FIntRect> & OutRects)
```

[Разбор связанной реализации](symbols-0026.md#sym-25038)

<a id="sym-24531"></a>

## UPaperSprite::BuildGeometryFromContours

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperSprite.h, строка 242 · prototype

```
UE_API void UPaperSprite::BuildGeometryFromContours(FSpriteGeometryCollection & GeomOwner)
```

[Разбор связанной реализации](symbols-0026.md#sym-25034)

<a id="sym-24532"></a>

## UPaperSprite::CreatePolygonFromBoundingBox

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperSprite.h, строка 244 · prototype

```
UE_API void UPaperSprite::CreatePolygonFromBoundingBox(FSpriteGeometryCollection & GeomOwner,bool bUseTightBounds)
```

[Разбор связанной реализации](symbols-0026.md#sym-25037)

<a id="sym-24533"></a>

## UPaperSprite::InitializeSprite

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperSprite.h, строка 247 · prototype

```
UE_API void UPaperSprite::InitializeSprite(const FSpriteAssetInitParameters & InitParams,bool bRebuildData=true)
```

[Разбор связанной реализации](symbols-0026.md#sym-25040)

Комментарий исходника

```
Reinitializes this sprite (NOTE: Does not register existing components in the world)
```

<a id="sym-24534"></a>

## UPaperSprite::SetTrim

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperSprite.h, строка 249 · prototype

```
UE_API void UPaperSprite::SetTrim(bool bTrimmed,const FVector2D & OriginInSourceImage,const FVector2D & SourceImageDimension,bool bRebuildData=true)
```

[Разбор связанной реализации](symbols-0026.md#sym-25041)

<a id="sym-24535"></a>

## UPaperSprite::SetRotated

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperSprite.h, строка 250 · prototype

```
UE_API void UPaperSprite::SetRotated(bool bRotated,bool bRebuildData=true)
```

[Разбор связанной реализации](symbols-0026.md#sym-25042)

<a id="sym-24536"></a>

## UPaperSprite::SetPivotMode

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperSprite.h, строка 251 · prototype

```
UE_API void UPaperSprite::SetPivotMode(ESpritePivotMode::Type PivotMode,FVector2D CustomTextureSpacePivot,bool bRebuildData=true)
```

[Разбор связанной реализации](symbols-0026.md#sym-25043)

<a id="sym-24537"></a>

## UPaperSprite::GetOriginInSourceImageBeforeTrimming

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperSprite.h, строка 254 · function

```
FVector2D UPaperSprite::GetOriginInSourceImageBeforeTrimming() const
```

AST · строки 254–254

```
254 Возвращает OriginInSourceImageBeforeTrimming
```

<a id="sym-24538"></a>

## UPaperSprite::GetSourceImageDimensionBeforeTrimming

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperSprite.h, строка 257 · function

```
FVector2D UPaperSprite::GetSourceImageDimensionBeforeTrimming() const
```

AST · строки 257–257

```
257 Возвращает SourceImageDimensionBeforeTrimming
```

<a id="sym-24539"></a>

## UPaperSprite::IsTrimmedInSourceImage

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperSprite.h, строка 262 · function

```
bool UPaperSprite::IsTrimmedInSourceImage() const
```

AST · строки 262–262

```
262 Возвращает bTrimmedInSourceImage
```

<a id="sym-24540"></a>

## UPaperSprite::IsRotatedInSourceImage

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperSprite.h, строка 265 · function

```
bool UPaperSprite::IsRotatedInSourceImage() const
```

AST · строки 265–265

```
265 Возвращает bRotatedInSourceImage
```

<a id="sym-24541"></a>

## UPaperSprite::GetPivotMode

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperSprite.h, строка 267 · function

```
ESpritePivotMode::Type UPaperSprite::GetPivotMode(FVector2D & OutCustomTextureSpacePivot) const
```

AST · строки 267–267

```
267 Записывает в OutCustomTextureSpacePivot значение CustomPivotPoint
267 Возвращает PivotMode
```

<a id="sym-24542"></a>

## UPaperSprite::GetSourceUV

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperSprite.h, строка 269 · function

```
FVector2D UPaperSprite::GetSourceUV() const
```

AST · строки 269–269

```
269 Возвращает SourceUV
```

<a id="sym-24543"></a>

## UPaperSprite::GetSourceSize

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperSprite.h, строка 270 · function

```
FVector2D UPaperSprite::GetSourceSize() const
```

AST · строки 270–270

```
270 Возвращает SourceDimension
```

<a id="sym-24544"></a>

## UPaperSprite::GetSourceTexture

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperSprite.h, строка 271 · prototype

```
UE_API UTexture2D * UPaperSprite::GetSourceTexture() const
```

[Разбор связанной реализации](symbols-0026.md#sym-25044)

<a id="sym-24545"></a>

## UPaperSprite::GetAtlasGroup

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperSprite.h, строка 273 · function

```
const UPaperSpriteAtlas * UPaperSprite::GetAtlasGroup() const
```

AST · строки 273–273

```
273 Возвращает AtlasGroup
```

<a id="sym-24546"></a>

## UPaperSprite::OnObjectReimported

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperSprite.h, строка 278 · prototype

```
UE_API void UPaperSprite::OnObjectReimported(UTexture2D * InObject)
```

[Разбор связанной реализации](symbols-0026.md#sym-25018)

Комментарий исходника

```
Called when an object is re-imported in the editor
```

<a id="sym-24547"></a>

## UPaperSprite::ValidateSocketNames

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperSprite.h, строка 284 · prototype

```
UE_API void UPaperSprite::ValidateSocketNames()
```

[Разбор связанной реализации](symbols-0026.md#sym-25063)

Комментарий исходника

```
Make sure all socket names are valid
All duplicate / empty names will be made unique
```

<a id="sym-24548"></a>

## UPaperSprite::RemoveSocket

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperSprite.h, строка 287 · prototype

```
UE_API void UPaperSprite::RemoveSocket(FName SocketName)
```

[Разбор связанной реализации](symbols-0026.md#sym-25065)

Комментарий исходника

```
Removes the specified socket
```

<a id="sym-24549"></a>

## UPaperSprite::GetPixelsPerUnrealUnit

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperSprite.h, строка 291 · function

```
float UPaperSprite::GetPixelsPerUnrealUnit() const
```

AST · строки 291–291

```
291 Возвращает PixelsPerUnrealUnit
```

<a id="sym-24550"></a>

## UPaperSprite::GetUnrealUnitsPerPixel

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperSprite.h, строка 294 · function

```
float UPaperSprite::GetUnrealUnitsPerPixel() const
```

AST · строки 294–294

```
294 Возвращает 1.0f / PixelsPerUnrealUnit
```

<a id="sym-24551"></a>

## UPaperSprite::GetBakedTexture

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperSprite.h, строка 297 · prototype

```
UE_API UTexture2D * UPaperSprite::GetBakedTexture() const
```

[Разбор связанной реализации](symbols-0026.md#sym-25070)

Комментарий исходника

```
Returns the texture this should be rendered with
```

<a id="sym-24552"></a>

## UPaperSprite::GetBakedAdditionalSourceTextures

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperSprite.h, строка 300 · prototype

```
UE_API void UPaperSprite::GetBakedAdditionalSourceTextures(FAdditionalSpriteTextureArray & OutTextureList) const
```

[Разбор связанной реализации](symbols-0026.md#sym-25071)

Комментарий исходника

```
Returns the list of additional source textures this should be rendered with
```

<a id="sym-24553"></a>

## UPaperSprite::GetDefaultMaterial

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperSprite.h, строка 303 · function

```
UMaterialInterface * UPaperSprite::GetDefaultMaterial() const
```

AST · строки 303–303

```
303 Возвращает DefaultMaterial
```

<a id="sym-24554"></a>

## UPaperSprite::GetAlternateMaterial

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperSprite.h, строка 306 · function

```
UMaterialInterface * UPaperSprite::GetAlternateMaterial() const
```

AST · строки 306–306

```
306 Возвращает AlternateMaterial
```

<a id="sym-24555"></a>

## UPaperSprite::GetMaterial

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperSprite.h, строка 309 · prototype

```
UE_API UMaterialInterface * UPaperSprite::GetMaterial(int32 MaterialIndex) const
```

[Разбор связанной реализации](symbols-0026.md#sym-25072)

Комментарий исходника

```
Returns either the default material (index 0) or alternate material (index 1)
```

<a id="sym-24556"></a>

## UPaperSprite::GetNumMaterials

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperSprite.h, строка 312 · prototype

```
UE_API int32 UPaperSprite::GetNumMaterials() const
```

[Разбор связанной реализации](symbols-0026.md#sym-25073)

Комментарий исходника

```
Returns the number of materials (1 or 2, depending on if there is alternate geometry)
```

<a id="sym-24557"></a>

## UPaperSprite::GetRenderBounds

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperSprite.h, строка 315 · prototype

```
UE_API FBoxSphereBounds UPaperSprite::GetRenderBounds() const
```

[Разбор связанной реализации](symbols-0026.md#sym-25060)

Комментарий исходника

```
Returns the render bounds of this sprite
```

<a id="sym-24558"></a>

## UPaperSprite::FindSocket

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperSprite.h, строка 318 · prototype

```
UE_API FPaperSpriteSocket * UPaperSprite::FindSocket(FName SocketName)
```

[Разбор связанной реализации](symbols-0026.md#sym-25061)

Комментарий исходника

```
Search for a socket (note: do not cache this pointer; it's unsafe if the Socket array is edited)
```

<a id="sym-24559"></a>

## UPaperSprite::HasAnySockets

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperSprite.h, строка 321 · function

```
bool UPaperSprite::HasAnySockets() const
```

AST · строки 321–321

```
321 Возвращает Sockets.Num() > 0
```

<a id="sym-24560"></a>

## UPaperSprite::QuerySupportedSockets

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperSprite.h, строка 324 · prototype

```
UE_API void UPaperSprite::QuerySupportedSockets(TArray<FComponentSocketDescription> & OutSockets) const
```

[Разбор связанной реализации](symbols-0026.md#sym-25062)

Комментарий исходника

```
Returns a list of all of the sockets
```

<a id="sym-24561"></a>

## UPaperSprite::GetPhysicsTriMeshData

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperSprite.h, строка 327 · prototype

```
UE_API bool UPaperSprite::GetPhysicsTriMeshData(struct FTriMeshCollisionData * CollisionData,bool InUseAllTriData)
```

[Разбор связанной реализации](symbols-0026.md#sym-25057)

Комментарий исходника

```
IInterface_CollisionDataProvider interface
```

<a id="sym-24562"></a>

## UPaperSprite::ContainsPhysicsTriMeshData

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperSprite.h, строка 328 · prototype

```
UE_API bool UPaperSprite::ContainsPhysicsTriMeshData(bool InUseAllTriData) const
```

[Разбор связанной реализации](symbols-0026.md#sym-25058)

<a id="sym-24563"></a>

## UPaperSprite::GetSourceTextureMemberName

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperSprite.h, строка 332 · prototype

```
UE_API FName UPaperSprite::GetSourceTextureMemberName()
```

[Разбор связанной реализации](symbols-0026.md#sym-25059)

<a id="sym-24564"></a>

## UPaperSprite::RefreshBakedData

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperSprite.h, строка 336 · prototype

```
UE_API void UPaperSprite::RefreshBakedData()
```

[Разбор связанной реализации](symbols-0026.md#sym-25069)

<a id="sym-24565"></a>

## APaperSpriteActor::GetReferencedContentObjects

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperSpriteActor.h, строка 30 · prototype

```
UE_API bool APaperSpriteActor::GetReferencedContentObjects(TArray<UObject * > & Objects) const
```

[Разбор связанной реализации](symbols-0026.md#sym-25090)

<a id="sym-24566"></a>

## APaperSpriteActor::GetRenderComponent

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperSpriteActor.h, строка 35 · function

```
class:UPaperSpriteComponent * APaperSpriteActor::GetRenderComponent() const
```

AST · строки 35–35

```
35 Возвращает RenderComponent
```

<a id="sym-24567"></a>

## FPaperSpriteAtlasSlot::GENERATED_USTRUCT_BODY

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperSpriteAtlas.h, строка 14 · prototype

```
FPaperSpriteAtlasSlot::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-24568"></a>

## FPaperSpriteAtlasSlot::IsValid

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperSpriteAtlas.h, строка 34 · function

```
bool FPaperSpriteAtlasSlot::IsValid()
```

Результат определяет оператор >= для левого операнда AtlasIndex и правого операнда 0.

AST · строки 34–34

```
34 Возвращает AtlasIndex >= 0
```

<a id="sym-24569"></a>

## UPaperSpriteAtlas::PostInitProperties

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperSpriteAtlas.h, строка 124 · prototype

```
void UPaperSpriteAtlas::PostInitProperties()
```

[Разбор связанной реализации](symbols-0026.md#sym-25094)

<a id="sym-24570"></a>

## UPaperSpriteAtlas::PostDuplicate

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperSpriteAtlas.h, строка 125 · prototype

```
void UPaperSpriteAtlas::PostDuplicate(bool bDuplicateForPIE)
```

[Разбор связанной реализации](symbols-0026.md#sym-25093)

<a id="sym-24571"></a>

## UPaperSpriteAtlas::GetAssetRegistryTags

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperSpriteAtlas.h, строка 127 · prototype

```
void UPaperSpriteAtlas::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-0026.md#sym-25092)

<a id="sym-24572"></a>

## UPaperSpriteBlueprintLibrary::MakeBrushFromSprite

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperSpriteBlueprintLibrary.h, строка 22 · prototype

```
FSlateBrush UPaperSpriteBlueprintLibrary::MakeBrushFromSprite(UPaperSprite * Sprite,int32 Width,int32 Height)
```

[Разбор связанной реализации](symbols-0026.md#sym-25095)

<a id="sym-24573"></a>

## UPaperSpriteComponent::SetSprite

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperSpriteComponent.h, строка 49 · prototype

```
UE_API bool UPaperSpriteComponent::SetSprite(class UPaperSprite * NewSprite)
```

[Разбор связанной реализации](symbols-0026.md#sym-25110)

Комментарий исходника

```
Change the PaperSprite used by this instance.
```

<a id="sym-24574"></a>

## UPaperSpriteComponent::GetSprite

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperSpriteComponent.h, строка 53 · prototype

```
UE_API UPaperSprite * UPaperSpriteComponent::GetSprite()
```

[Разбор связанной реализации](symbols-0026.md#sym-25116)

Комментарий исходника

```
Gets the PaperSprite used by this instance.
```

<a id="sym-24575"></a>

## UPaperSpriteComponent::GetSpriteColor

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperSpriteComponent.h, строка 56 · function

```
FLinearColor UPaperSpriteComponent::GetSpriteColor() const
```

AST · строки 56–56

```
56 Возвращает SpriteColor
```

<a id="sym-24576"></a>

## UPaperSpriteComponent::SetSpriteColor

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperSpriteComponent.h, строка 60 · prototype

```
UE_API void UPaperSpriteComponent::SetSpriteColor(FLinearColor NewColor)
```

[Разбор связанной реализации](symbols-0026.md#sym-25117)

Комментарий исходника

```
Set color of the sprite
```

<a id="sym-24577"></a>

## UPaperSpriteComponent::GetWireframeColor

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperSpriteComponent.h, строка 63 · prototype

```
UE_API FLinearColor UPaperSpriteComponent::GetWireframeColor() const
```

[Разбор связанной реализации](symbols-0026.md#sym-25118)

Комментарий исходника

```
Returns the wireframe color to use for this component.
```

<a id="sym-24578"></a>

## UPaperSpriteComponent::PostEditChangeProperty

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperSpriteComponent.h, строка 68 · prototype

```
UE_API void UPaperSpriteComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0026.md#sym-25097)

<a id="sym-24579"></a>

## UPaperSpriteComponent::Serialize

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperSpriteComponent.h, строка 70 · prototype

```
UE_API void UPaperSpriteComponent::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0026.md#sym-25098)

<a id="sym-24580"></a>

## UPaperSpriteComponent::PostLoad

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperSpriteComponent.h, строка 71 · prototype

```
UE_API void UPaperSpriteComponent::PostLoad()
```

[Разбор связанной реализации](symbols-0026.md#sym-25099)

<a id="sym-24581"></a>

## UPaperSpriteComponent::SendRenderDynamicData_Concurrent

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperSpriteComponent.h, строка 75 · prototype

```
UE_API void UPaperSpriteComponent::SendRenderDynamicData_Concurrent()
```

[Разбор связанной реализации](symbols-0026.md#sym-25103)

Комментарий исходника

```
UActorComponent interface
```

<a id="sym-24582"></a>

## UPaperSpriteComponent::AdditionalStatObject

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperSpriteComponent.h, строка 76 · prototype

```
UE_API const UObject * UPaperSpriteComponent::AdditionalStatObject() const
```

[Разбор связанной реализации](symbols-0026.md#sym-25119)

<a id="sym-24583"></a>

## UPaperSpriteComponent::CheckForErrors

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperSpriteComponent.h, строка 78 · prototype

```
UE_API void UPaperSpriteComponent::CheckForErrors()
```

[Разбор связанной реализации](symbols-0026.md#sym-25120)

<a id="sym-24584"></a>

## UPaperSpriteComponent::HasAnySockets

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperSpriteComponent.h, строка 83 · prototype

```
UE_API bool UPaperSpriteComponent::HasAnySockets() const
```

[Разбор связанной реализации](symbols-0026.md#sym-25105)

Комментарий исходника

```
USceneComponent interface
```

<a id="sym-24585"></a>

## UPaperSpriteComponent::DoesSocketExist

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperSpriteComponent.h, строка 84 · prototype

```
UE_API bool UPaperSpriteComponent::DoesSocketExist(FName InSocketName) const
```

[Разбор связанной реализации](symbols-0026.md#sym-25106)

<a id="sym-24586"></a>

## UPaperSpriteComponent::GetSocketTransform

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperSpriteComponent.h, строка 85 · prototype

```
UE_API FTransform UPaperSpriteComponent::GetSocketTransform(FName InSocketName,ERelativeTransformSpace TransformSpace=RTS_World) const
```

[Разбор связанной реализации](symbols-0026.md#sym-25107)

<a id="sym-24587"></a>

## UPaperSpriteComponent::QuerySupportedSockets

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperSpriteComponent.h, строка 86 · prototype

```
UE_API void UPaperSpriteComponent::QuerySupportedSockets(TArray<FComponentSocketDescription> & OutSockets) const
```

[Разбор связанной реализации](symbols-0026.md#sym-25108)

<a id="sym-24588"></a>

## UPaperSpriteComponent::CreateSceneProxy

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperSpriteComponent.h, строка 90 · prototype

```
UE_API FPrimitiveSceneProxy * UPaperSpriteComponent::CreateSceneProxy()
```

[Разбор связанной реализации](symbols-0026.md#sym-25100)

Комментарий исходника

```
UPrimitiveComponent interface
```

<a id="sym-24589"></a>

## UPaperSpriteComponent::CalcBounds

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperSpriteComponent.h, строка 91 · prototype

```
UE_API FBoxSphereBounds UPaperSpriteComponent::CalcBounds(const FTransform & LocalToWorld) const
```

[Разбор связанной реализации](symbols-0026.md#sym-25102)

<a id="sym-24590"></a>

## UPaperSpriteComponent::GetBodySetup

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperSpriteComponent.h, строка 92 · prototype

```
UE_API class UBodySetup * UPaperSpriteComponent::GetBodySetup()
```

[Разбор связанной реализации](symbols-0026.md#sym-25109)

<a id="sym-24591"></a>

## UPaperSpriteComponent::GetUsedTextures

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperSpriteComponent.h, строка 93 · prototype

```
UE_API void UPaperSpriteComponent::GetUsedTextures(TArray<UTexture * > & OutTextures,EMaterialQualityLevel::Type QualityLevel)
```

[Разбор связанной реализации](symbols-0026.md#sym-25111)

<a id="sym-24592"></a>

## UPaperSpriteComponent::GetMaterial

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperSpriteComponent.h, строка 94 · prototype

```
UE_API UMaterialInterface * UPaperSpriteComponent::GetMaterial(int32 MaterialIndex) const
```

[Разбор связанной реализации](symbols-0026.md#sym-25112)

<a id="sym-24593"></a>

## UPaperSpriteComponent::GetUsedMaterials

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperSpriteComponent.h, строка 95 · prototype

```
UE_API void UPaperSpriteComponent::GetUsedMaterials(TArray<UMaterialInterface * > & OutMaterials,bool bGetDebugMaterials=false) const
```

[Разбор связанной реализации](symbols-0026.md#sym-25113)

<a id="sym-24594"></a>

## UPaperSpriteComponent::GetStreamingRenderAssetInfo

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperSpriteComponent.h, строка 96 · prototype

```
UE_API void UPaperSpriteComponent::GetStreamingRenderAssetInfo(FStreamingTextureLevelContext & LevelContext,TArray<FStreamingRenderAssetPrimitiveInfo> & OutStreamingRenderAssets) const
```

[Разбор связанной реализации](symbols-0026.md#sym-25114)

<a id="sym-24595"></a>

## UPaperSpriteComponent::GetNumMaterials

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperSpriteComponent.h, строка 97 · prototype

```
UE_API int32 UPaperSpriteComponent::GetNumMaterials() const
```

[Разбор связанной реализации](symbols-0026.md#sym-25115)

<a id="sym-24596"></a>

## UPaperSpriteComponent::SetTransientTextureOverride

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperSpriteComponent.h, строка 101 · prototype

```
UE_API void UPaperSpriteComponent::SetTransientTextureOverride(const UTexture * TextureToModifyOverrideFor,UTexture * OverrideTexture)
```

[Разбор связанной реализации](symbols-0026.md#sym-25121)

<a id="sym-24597"></a>

## APaperTerrainActor::GetReferencedContentObjects

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTerrainActor.h, строка 36 · prototype

```
UE_API bool APaperTerrainActor::GetReferencedContentObjects(TArray<UObject * > & Objects) const
```

[Разбор связанной реализации](symbols-0026.md#sym-25283)

<a id="sym-24598"></a>

## APaperTerrainActor::GetDummyRoot

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTerrainActor.h, строка 41 · function

```
class:USceneComponent * APaperTerrainActor::GetDummyRoot() const
```

AST · строки 41–41

```
41 Возвращает DummyRoot
```

<a id="sym-24599"></a>

## APaperTerrainActor::GetSplineComponent

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTerrainActor.h, строка 43 · function

```
class:UPaperTerrainSplineComponent * APaperTerrainActor::GetSplineComponent() const
```

AST · строки 43–43

```
43 Возвращает SplineComponent
```

<a id="sym-24600"></a>

## APaperTerrainActor::GetRenderComponent

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTerrainActor.h, строка 45 · function

```
class:UPaperTerrainComponent * APaperTerrainActor::GetRenderComponent() const
```

AST · строки 45–45

```
45 Возвращает RenderComponent
```

<a id="sym-24601"></a>

## FTerrainSpriteStamp::FTerrainSpriteStamp

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTerrainComponent.h, строка 34 · prototype

```
FTerrainSpriteStamp::FTerrainSpriteStamp(const UPaperSprite * InSprite,float InTime,bool bIsEndCap)
```

[Разбор связанной реализации](symbols-0026.md#sym-25285)

<a id="sym-24602"></a>

## FTerrainSegment::FTerrainSegment

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTerrainComponent.h, строка 44 · prototype

```
FTerrainSegment::FTerrainSegment()
```

[Разбор связанной реализации](symbols-0026.md#sym-25286)

<a id="sym-24603"></a>

## FTerrainSegment::RepositionStampsToFillSpace

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTerrainComponent.h, строка 45 · prototype

```
void FTerrainSegment::RepositionStampsToFillSpace()
```

[Разбор связанной реализации](symbols-0026.md#sym-25287)

<a id="sym-24604"></a>

## UPaperTerrainComponent::AdditionalStatObject

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTerrainComponent.h, строка 99 · prototype

```
UE_API const UObject * UPaperTerrainComponent::AdditionalStatObject() const
```

[Разбор связанной реализации](symbols-0026.md#sym-25292)

Комментарий исходника

```
UObject interface
```

<a id="sym-24605"></a>

## UPaperTerrainComponent::Serialize

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTerrainComponent.h, строка 100 · prototype

```
UE_API void UPaperTerrainComponent::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0026.md#sym-25293)

<a id="sym-24606"></a>

## UPaperTerrainComponent::PostLoad

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTerrainComponent.h, строка 101 · prototype

```
UE_API void UPaperTerrainComponent::PostLoad()
```

[Разбор связанной реализации](symbols-0026.md#sym-25294)

<a id="sym-24607"></a>

## UPaperTerrainComponent::PostEditChangeProperty

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTerrainComponent.h, строка 103 · prototype

```
UE_API void UPaperTerrainComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0026.md#sym-25295)

<a id="sym-24608"></a>

## UPaperTerrainComponent::OnRegister

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTerrainComponent.h, строка 108 · prototype

```
UE_API void UPaperTerrainComponent::OnRegister()
```

[Разбор связанной реализации](symbols-0026.md#sym-25296)

Комментарий исходника

```
UActorComponent interface
```

<a id="sym-24609"></a>

## UPaperTerrainComponent::OnUnregister

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTerrainComponent.h, строка 109 · prototype

```
UE_API void UPaperTerrainComponent::OnUnregister()
```

[Разбор связанной реализации](symbols-0026.md#sym-25297)

<a id="sym-24610"></a>

## UPaperTerrainComponent::CreateSceneProxy

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTerrainComponent.h, строка 113 · prototype

```
UE_API FPrimitiveSceneProxy * UPaperTerrainComponent::CreateSceneProxy()
```

[Разбор связанной реализации](symbols-0026.md#sym-25298)

Комментарий исходника

```
UPrimitiveComponent interface
```

<a id="sym-24611"></a>

## UPaperTerrainComponent::CalcBounds

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTerrainComponent.h, строка 114 · prototype

```
UE_API FBoxSphereBounds UPaperTerrainComponent::CalcBounds(const FTransform & LocalToWorld) const
```

[Разбор связанной реализации](symbols-0026.md#sym-25299)

<a id="sym-24612"></a>

## UPaperTerrainComponent::GetBodySetup

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTerrainComponent.h, строка 115 · prototype

```
UE_API UBodySetup * UPaperTerrainComponent::GetBodySetup()
```

[Разбор связанной реализации](symbols-0026.md#sym-25300)

<a id="sym-24613"></a>

## UPaperTerrainComponent::SetTerrainColor

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTerrainComponent.h, строка 120 · prototype

```
UE_API void UPaperTerrainComponent::SetTerrainColor(FLinearColor NewColor)
```

[Разбор связанной реализации](symbols-0026.md#sym-25313)

Комментарий исходника

```
Set color of the terrain
```

<a id="sym-24614"></a>

## UPaperTerrainComponent::SpawnSegments

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTerrainComponent.h, строка 123 · prototype

```
UE_API void UPaperTerrainComponent::SpawnSegments(const TArray<FTerrainSegment> & TerrainSegments,bool bGenerateSegmentColliders)
```

[Разбор связанной реализации](symbols-0026.md#sym-25307)

<a id="sym-24615"></a>

## UPaperTerrainComponent::GenerateFillRenderDataFromPolygon

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTerrainComponent.h, строка 125 · prototype

```
UE_API void UPaperTerrainComponent::GenerateFillRenderDataFromPolygon(const class UPaperSprite * NewSprite,FSpriteDrawCallRecord & FillDrawCall,const FVector2D & TextureSize,const TArray<FVector2D> & TriangulatedPolygonVertices)
```

[Разбор связанной реализации](symbols-0026.md#sym-25310)

<a id="sym-24616"></a>

## UPaperTerrainComponent::GenerateCollisionDataFromPolygon

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTerrainComponent.h, строка 126 · prototype

```
UE_API void UPaperTerrainComponent::GenerateCollisionDataFromPolygon(const TArray<FVector2D> & SplinePolyVertices2D,const TArray<float> & TerrainOffsets,const TArray<FVector2D> & TriangulatedPolygonVertices)
```

[Разбор связанной реализации](symbols-0026.md#sym-25311)

<a id="sym-24617"></a>

## UPaperTerrainComponent::InsertConvexCollisionDataFromPolygon

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTerrainComponent.h, строка 127 · prototype

```
UE_API void UPaperTerrainComponent::InsertConvexCollisionDataFromPolygon(const TArray<FVector2D> & ClosedPolyVertices2D)
```

[Разбор связанной реализации](symbols-0026.md#sym-25312)

<a id="sym-24618"></a>

## UPaperTerrainComponent::ConstrainSplinePointsToXZ

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTerrainComponent.h, строка 128 · prototype

```
UE_API void UPaperTerrainComponent::ConstrainSplinePointsToXZ()
```

[Разбор связанной реализации](symbols-0026.md#sym-25303)

<a id="sym-24619"></a>

## UPaperTerrainComponent::OnSplineEdited

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTerrainComponent.h, строка 130 · prototype

```
UE_API void UPaperTerrainComponent::OnSplineEdited()
```

[Разбор связанной реализации](symbols-0026.md#sym-25304)

<a id="sym-24620"></a>

## UPaperTerrainComponent::GetTransformAtDistance

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTerrainComponent.h, строка 138 · prototype

```
UE_API FTransform UPaperTerrainComponent::GetTransformAtDistance(float InDistance) const
```

[Разбор связанной реализации](symbols-0026.md#sym-25301)

<a id="sym-24621"></a>

## FPaperTerrainMaterialRule::GENERATED_USTRUCT_BODY

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTerrainMaterial.h, строка 16 · prototype

```
FPaperTerrainMaterialRule::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-24622"></a>

## FPaperTerrainMaterialRule::FPaperTerrainMaterialRule

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTerrainMaterial.h, строка 56 · function

```
FPaperTerrainMaterialRule::FPaperTerrainMaterialRule()
```

AST · строки 56–65

```
57 Инициализирует — : StartCap(nullptr) , EndCap(nullptr) , MinimumAngle(0.0f) , MaximumAngle(360.0f) , bEnableCollision(true) , CollisionOffset(0.0f) , DrawOrder(0)
64 Пустое тело функции.
```

<a id="sym-24623"></a>

## UPaperTerrainMaterial::PostEditChangeProperty

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTerrainMaterial.h, строка 88 · prototype

```
UE_API void UPaperTerrainMaterial::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0026.md#sym-25315)

Комментарий исходника

```
UObject interface
```

<a id="sym-24624"></a>

## UPaperTerrainSplineComponent::PostEditChangeProperty

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTerrainSplineComponent.h, строка 19 · prototype

```
UE_API void UPaperTerrainSplineComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0026.md#sym-25317)

<a id="sym-24625"></a>

## FPaperTileInfo::GENERATED_USTRUCT_BODY

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileLayer.h, строка 28 · prototype

```
FPaperTileInfo::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-24626"></a>

## FPaperTileInfo::FPaperTileInfo

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileLayer.h, строка 38 · function

```
FPaperTileInfo::FPaperTileInfo()
```

AST · строки 38–42

```
39 Инициализирует — : TileSet(nullptr) , PackedTileIndex(INDEX_NONE)
41 Пустое тело функции.
```

<a id="sym-24627"></a>

## FPaperTileInfo::operator ==

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileLayer.h, строка 44 · function

```
bool FPaperTileInfo::operator ==(const FPaperTileInfo & Other) const
```

AST · строки 44–47

```
46 Возвращает (Other.TileSet == TileSet) && (Other.PackedTileIndex == PackedTileIndex)
```

<a id="sym-24628"></a>

## FPaperTileInfo::operator !=

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileLayer.h, строка 49 · function

```
bool FPaperTileInfo::operator !=(const FPaperTileInfo & Other) const
```

AST · строки 49–52

```
51 Возвращает !(*this == Other)
```

<a id="sym-24629"></a>

## FPaperTileInfo::IsValid

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileLayer.h, строка 54 · function

```
bool FPaperTileInfo::IsValid() const
```

AST · строки 54–57

```
56 Возвращает (TileSet != nullptr) && (PackedTileIndex != INDEX_NONE)
```

<a id="sym-24630"></a>

## FPaperTileInfo::GetFlagsAsIndex

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileLayer.h, строка 59 · function

```
int32 FPaperTileInfo::GetFlagsAsIndex() const
```

AST · строки 59–62

```
61 Возвращает (int32)(((uint32)PackedTileIndex) >> 29)
```

<a id="sym-24631"></a>

## FPaperTileInfo::SetFlagsAsIndex

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileLayer.h, строка 64 · function

```
void FPaperTileInfo::SetFlagsAsIndex(uint8 NewFlags)
```

AST · строки 64–69

```
66 Объявляет — const uint32 Base = PackedTileIndex & (int32)EPaperTileFlags::TileIndexMask;
67 Объявляет — const uint32 WithNewFlags = Base | ((NewFlags & 0x7) << 29);
68 Записывает в PackedTileIndex значение (int32)WithNewFlags
```

<a id="sym-24632"></a>

## FPaperTileInfo::GetTileIndex

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileLayer.h, строка 71 · function

```
int32 FPaperTileInfo::GetTileIndex() const
```

AST · строки 71–74

```
73 Возвращает PackedTileIndex & (int32)EPaperTileFlags::TileIndexMask
```

<a id="sym-24633"></a>

## FPaperTileInfo::HasFlag

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileLayer.h, строка 76 · function

```
bool FPaperTileInfo::HasFlag(EPaperTileFlags Flag) const
```

AST · строки 76–79

```
78 Возвращает (PackedTileIndex & (int32)Flag) != 0
```

<a id="sym-24634"></a>

## FPaperTileInfo::ToggleFlag

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileLayer.h, строка 81 · function

```
void FPaperTileInfo::ToggleFlag(EPaperTileFlags Flag)
```

AST · строки 81–87

```
83 Если (IsValid())
85   Обновляет PackedTileIndex операцией ^= с (int32)Flag
```

<a id="sym-24635"></a>

## FPaperTileInfo::SetFlagValue

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileLayer.h, строка 89 · function

```
void FPaperTileInfo::SetFlagValue(EPaperTileFlags Flag,bool bValue)
```

AST · строки 89–102

```
91 Если (IsValid())
93   Если (bValue)
95     Обновляет PackedTileIndex операцией |= с (int32)Flag
97   Иначе
99     Обновляет PackedTileIndex операцией &= с ~(int32)Flag
```

<a id="sym-24636"></a>

## GetTypeHash

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileLayer.h, строка 104 · function

```
uint32 GetTypeHash(const FPaperTileInfo & PaperTileInfo)
```

AST · строки 104–107

```
106 Возвращает HashCombine(GetTypeHash(PaperTileInfo.TileSet), PaperTileInfo.PackedTileIndex)
```

<a id="sym-24637"></a>

## UPaperTileLayer::ConvertToTileSetPerCell

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileLayer.h, строка 184 · prototype

```
UE_API void UPaperTileLayer::ConvertToTileSetPerCell()
```

[Разбор связанной реализации](symbols-0026.md#sym-25170)

<a id="sym-24638"></a>

## UPaperTileLayer::PostEditChangeProperty

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileLayer.h, строка 188 · prototype

```
UE_API void UPaperTileLayer::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0026.md#sym-25161)

<a id="sym-24639"></a>

## UPaperTileLayer::GetTileMap

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileLayer.h, строка 193 · prototype

```
UE_API UPaperTileMap * UPaperTileLayer::GetTileMap() const
```

[Разбор связанной реализации](symbols-0026.md#sym-25162)

Комментарий исходника

```
Returns the parent tile map
```

<a id="sym-24640"></a>

## UPaperTileLayer::GetLayerIndex

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileLayer.h, строка 196 · prototype

```
UE_API int32 UPaperTileLayer::GetLayerIndex() const
```

[Разбор связанной реализации](symbols-0026.md#sym-25163)

Комментарий исходника

```
Returns the index of this layer in the parent tile map
```

<a id="sym-24641"></a>

## UPaperTileLayer::InBounds

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileLayer.h, строка 199 · prototype

```
UE_API bool UPaperTileLayer::InBounds(int32 X,int32 Y) const
```

[Разбор связанной реализации](symbols-0026.md#sym-25164)

Комментарий исходника

```
Returns whether the specified coordinates are in bounds for the layer
```

<a id="sym-24642"></a>

## UPaperTileLayer::GetCell

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileLayer.h, строка 202 · prototype

```
UE_API FPaperTileInfo UPaperTileLayer::GetCell(int32 X,int32 Y) const
```

[Разбор связанной реализации](symbols-0026.md#sym-25165)

Комментарий исходника

```
Returns the tile information about the specified cell
```

<a id="sym-24643"></a>

## UPaperTileLayer::SetCell

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileLayer.h, строка 205 · prototype

```
UE_API void UPaperTileLayer::SetCell(int32 X,int32 Y,const FPaperTileInfo & NewValue)
```

[Разбор связанной реализации](symbols-0026.md#sym-25166)

Комментарий исходника

```
Sets the tile information about the specified cell
```

<a id="sym-24644"></a>

## UPaperTileLayer::DestructiveAllocateMap

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileLayer.h, строка 208 · prototype

```
UE_API void UPaperTileLayer::DestructiveAllocateMap(int32 NewWidth,int32 NewHeight)
```

[Разбор связанной реализации](symbols-0026.md#sym-25158)

Комментарий исходника

```
Reallocates the map.  This is a destructive operation that does not copy data across!
```

<a id="sym-24645"></a>

## UPaperTileLayer::ResizeMap

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileLayer.h, строка 211 · prototype

```
UE_API void UPaperTileLayer::ResizeMap(int32 NewWidth,int32 NewHeight)
```

[Разбор связанной реализации](symbols-0026.md#sym-25159)

Комментарий исходника

```
Reallocates the map.  This tries to preserve contents.
```

<a id="sym-24646"></a>

## UPaperTileLayer::AugmentBodySetup

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileLayer.h, строка 214 · prototype

```
UE_API void UPaperTileLayer::AugmentBodySetup(UBodySetup * ShapeBodySetup,float RenderSeparation)
```

[Разбор связанной реализации](symbols-0026.md#sym-25167)

Комментарий исходника

```
Adds collision to the specified body setup
```

<a id="sym-24647"></a>

## UPaperTileLayer::GetLayerColor

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileLayer.h, строка 217 · prototype

```
UE_API FLinearColor UPaperTileLayer::GetLayerColor() const
```

[Разбор связанной реализации](symbols-0026.md#sym-25168)

Комментарий исходника

```
Gets the layer-specific color multiplier
```

<a id="sym-24648"></a>

## UPaperTileLayer::SetLayerColor

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileLayer.h, строка 220 · prototype

```
UE_API void UPaperTileLayer::SetLayerColor(FLinearColor NewColor)
```

[Разбор связанной реализации](symbols-0026.md#sym-25169)

Комментарий исходника

```
Sets the layer-specific color multiplier (Note: does not invalidate any components using this layer!)
```

<a id="sym-24649"></a>

## UPaperTileLayer::UsesTileSet

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileLayer.h, строка 224 · prototype

```
UE_API bool UPaperTileLayer::UsesTileSet(UPaperTileSet * TileSet) const
```

[Разбор связанной реализации](symbols-0026.md#sym-25171)

Комментарий исходника

```
Checks to see if this layer uses the specified tile set
Note: This is a slow operation, it scans each tile!
```

<a id="sym-24650"></a>

## UPaperTileLayer::ShouldRenderInEditor

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileLayer.h, строка 228 · function

```
bool UPaperTileLayer::ShouldRenderInEditor() const
```

Возвращает результат применения оператора ! к bHiddenInEditor.

AST · строки 228–228

```
228 Возвращает !bHiddenInEditor
```

<a id="sym-24651"></a>

## UPaperTileLayer::SetShouldRenderInEditor

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileLayer.h, строка 231 · function

```
void UPaperTileLayer::SetShouldRenderInEditor(bool bShouldRender)
```

AST · строки 231–231

```
231 Записывает в bHiddenInEditor значение !bShouldRender
```

<a id="sym-24652"></a>

## UPaperTileLayer::ShouldRenderInGame

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileLayer.h, строка 235 · function

```
bool UPaperTileLayer::ShouldRenderInGame() const
```

Возвращает результат применения оператора ! к bHiddenInGame.

AST · строки 235–235

```
235 Возвращает !bHiddenInGame
```

<a id="sym-24653"></a>

## UPaperTileLayer::GetLayerWidth

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileLayer.h, строка 238 · function

```
int32 UPaperTileLayer::GetLayerWidth() const
```

AST · строки 238–238

```
238 Возвращает LayerWidth
```

<a id="sym-24654"></a>

## UPaperTileLayer::GetLayerHeight

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileLayer.h, строка 241 · function

```
int32 UPaperTileLayer::GetLayerHeight() const
```

AST · строки 241–241

```
241 Возвращает LayerHeight
```

<a id="sym-24655"></a>

## UPaperTileLayer::GetTileTransform

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileLayer.h, строка 244 · prototype

```
UE_API FTransform UPaperTileLayer::GetTileTransform(int32 FlagIndex)
```

[Разбор связанной реализации](symbols-0026.md#sym-25172)

Комментарий исходника

```
Returns the transform for the given packed flag index (0..7)
```

<a id="sym-24656"></a>

## UPaperTileLayer::GetNumOccupiedCells

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileLayer.h, строка 247 · prototype

```
UE_API int32 UPaperTileLayer::GetNumOccupiedCells() const
```

[Разбор связанной реализации](symbols-0026.md#sym-25173)

Комментарий исходника

```
Returns the number of occupied cells in the layer
```

<a id="sym-24657"></a>

## UPaperTileLayer::PRIVATE_GetAllocatedCells

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileLayer.h, строка 250 · function

```
const FPaperTileInfo * UPaperTileLayer::PRIVATE_GetAllocatedCells() const
```

Возвращает результат AllocatedCells.GetData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 250–253

```
252 Возвращает AllocatedCells.GetData()
```

<a id="sym-24658"></a>

## UPaperTileLayer::SetLayerCollides

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileLayer.h, строка 255 · function

```
void UPaperTileLayer::SetLayerCollides(bool bShouldCollide)
```

Выполняет присваивание bLayerCollides из bShouldCollide. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 255–255

```
255 Записывает в bLayerCollides значение bShouldCollide
```

<a id="sym-24659"></a>

## UPaperTileLayer::GetLayerCollides

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileLayer.h, строка 259 · function

```
bool UPaperTileLayer::GetLayerCollides() const
```

AST · строки 259–259

```
259 Возвращает bLayerCollides
```

<a id="sym-24660"></a>

## UPaperTileLayer::SetLayerCollisionThickness

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileLayer.h, строка 261 · function

```
void UPaperTileLayer::SetLayerCollisionThickness(bool bShouldOverride,float OverrideValue)
```

AST · строки 261–265

```
263 Записывает в bOverrideCollisionThickness значение bShouldOverride
264 Записывает в CollisionThicknessOverride значение OverrideValue
```

<a id="sym-24661"></a>

## UPaperTileLayer::SetLayerCollisionOffset

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileLayer.h, строка 267 · function

```
void UPaperTileLayer::SetLayerCollisionOffset(bool bShouldOverride,float OverrideValue)
```

AST · строки 267–271

```
269 Записывает в bOverrideCollisionOffset значение bShouldOverride
270 Записывает в CollisionOffsetOverride значение OverrideValue
```

<a id="sym-24662"></a>

## UPaperTileLayer::ReallocateAndCopyMap

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileLayer.h, строка 274 · prototype

```
UE_API void UPaperTileLayer::ReallocateAndCopyMap()
```

[Разбор связанной реализации](symbols-0026.md#sym-25160)

<a id="sym-24663"></a>

## UPaperTileMap::Serialize

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileMap.h, строка 159 · prototype

```
UE_API void UPaperTileMap::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0026.md#sym-25177)

Комментарий исходника

```
UObject interface
```

<a id="sym-24664"></a>

## UPaperTileMap::PostInitProperties

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileMap.h, строка 160 · prototype

```
UE_API void UPaperTileMap::PostInitProperties()
```

[Разбор связанной реализации](symbols-0026.md#sym-25175)

<a id="sym-24665"></a>

## UPaperTileMap::PostLoad

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileMap.h, строка 161 · prototype

```
UE_API void UPaperTileMap::PostLoad()
```

[Разбор связанной реализации](symbols-0026.md#sym-25178)

<a id="sym-24666"></a>

## UPaperTileMap::PreEditChange

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileMap.h, строка 163 · prototype

```
UE_API void UPaperTileMap::PreEditChange(FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-0026.md#sym-25176)

<a id="sym-24667"></a>

## UPaperTileMap::PostEditChangeProperty

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileMap.h, строка 164 · prototype

```
UE_API void UPaperTileMap::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0026.md#sym-25181)

<a id="sym-24668"></a>

## UPaperTileMap::CanEditChange

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileMap.h, строка 165 · prototype

```
UE_API bool UPaperTileMap::CanEditChange(const FProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0026.md#sym-25182)

<a id="sym-24669"></a>

## UPaperTileMap::ValidateSelectedLayerIndex

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileMap.h, строка 166 · prototype

```
UE_API void UPaperTileMap::ValidateSelectedLayerIndex()
```

[Разбор связанной реализации](symbols-0026.md#sym-25183)

<a id="sym-24670"></a>

## UPaperTileMap::GetAssetRegistryTags

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileMap.h, строка 169 · prototype

```
UE_API void UPaperTileMap::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-0026.md#sym-25184)

<a id="sym-24671"></a>

## UPaperTileMap::GetTileCoordinatesFromLocalSpacePosition

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileMap.h, строка 174 · prototype

```
UE_API void UPaperTileMap::GetTileCoordinatesFromLocalSpacePosition(const FVector & Position,int32 & OutTileX,int32 & OutTileY) const
```

[Разбор связанной реализации](symbols-0026.md#sym-25188)

Комментарий исходника

```
Returns the tile coordinates of the specified local space position
```

<a id="sym-24672"></a>

## UPaperTileMap::GetTilePositionInLocalSpace

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileMap.h, строка 177 · prototype

```
UE_API FVector UPaperTileMap::GetTilePositionInLocalSpace(float TileX,float TileY,int32 LayerIndex=0) const
```

[Разбор связанной реализации](symbols-0026.md#sym-25189)

Комментарий исходника

```
Returns the top left corner of the specified tile in local space
```

<a id="sym-24673"></a>

## UPaperTileMap::GetTileCenterInLocalSpace

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileMap.h, строка 180 · prototype

```
UE_API FVector UPaperTileMap::GetTileCenterInLocalSpace(float TileX,float TileY,int32 LayerIndex=0) const
```

[Разбор связанной реализации](symbols-0026.md#sym-25191)

Комментарий исходника

```
Returns the center of the specified tile in local space
```

<a id="sym-24674"></a>

## UPaperTileMap::GetTilePolygon

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileMap.h, строка 183 · prototype

```
UE_API void UPaperTileMap::GetTilePolygon(int32 TileX,int32 TileY,int32 LayerIndex,TArray<FVector> & LocalSpacePoints) const
```

[Разбор связанной реализации](symbols-0026.md#sym-25190)

Комментарий исходника

```
Returns the polygon for the specified tile (will be 4 or 6 vertices as a rectangle, diamond, or hexagon)
```

<a id="sym-24675"></a>

## UPaperTileMap::GetTileToLocalParameters

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileMap.h, строка 185 · prototype

```
UE_API void UPaperTileMap::GetTileToLocalParameters(FVector & OutCornerPosition,FVector & OutStepX,FVector & OutStepY,FVector & OutOffsetYFactor) const
```

[Разбор связанной реализации](symbols-0026.md#sym-25186)

<a id="sym-24676"></a>

## UPaperTileMap::GetLocalToTileParameters

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileMap.h, строка 186 · prototype

```
UE_API void UPaperTileMap::GetLocalToTileParameters(FVector & OutCornerPosition,FVector & OutStepX,FVector & OutStepY,FVector & OutOffsetYFactor) const
```

[Разбор связанной реализации](symbols-0026.md#sym-25187)

<a id="sym-24677"></a>

## UPaperTileMap::GetCollisionThickness

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileMap.h, строка 189 · function

```
float UPaperTileMap::GetCollisionThickness() const
```

AST · строки 189–192

```
191 Возвращает CollisionThickness
```

<a id="sym-24678"></a>

## UPaperTileMap::GetSpriteCollisionDomain

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileMap.h, строка 195 · function

```
ESpriteCollisionMode::Type UPaperTileMap::GetSpriteCollisionDomain() const
```

AST · строки 195–198

```
197 Возвращает SpriteCollisionDomain
```

<a id="sym-24679"></a>

## UPaperTileMap::SetCollisionThickness

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileMap.h, строка 201 · prototype

```
UE_API void UPaperTileMap::SetCollisionThickness(float Thickness=50.0f)
```

[Разбор связанной реализации](symbols-0026.md#sym-25192)

Комментарий исходника

```
Sets the collision thickness
```

<a id="sym-24680"></a>

## UPaperTileMap::SetCollisionDomain

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileMap.h, строка 204 · prototype

```
UE_API void UPaperTileMap::SetCollisionDomain(ESpriteCollisionMode::Type Domain)
```

[Разбор связанной реализации](symbols-0026.md#sym-25193)

Комментарий исходника

```
Sets the collision domain
```

<a id="sym-24681"></a>

## UPaperTileMap::GetRenderBounds

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileMap.h, строка 206 · prototype

```
UE_API FBoxSphereBounds UPaperTileMap::GetRenderBounds() const
```

[Разбор связанной реализации](symbols-0026.md#sym-25195)

<a id="sym-24682"></a>

## UPaperTileMap::AddNewLayer

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileMap.h, строка 209 · prototype

```
UE_API UPaperTileLayer * UPaperTileMap::AddNewLayer(int32 InsertionIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-0026.md#sym-25196)

Комментарий исходника

```
Creates and adds a new layer and returns it
```

<a id="sym-24683"></a>

## UPaperTileMap::AddExistingLayer

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileMap.h, строка 212 · prototype

```
UE_API void UPaperTileMap::AddExistingLayer(UPaperTileLayer * NewLayer,int32 InsertionIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-0026.md#sym-25197)

Комментарий исходника

```
Handles adding an existing layer that does *not* belong to any existing tile map
```

<a id="sym-24684"></a>

## UPaperTileMap::GenerateNewLayerName

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileMap.h, строка 215 · prototype

```
UE_API FText UPaperTileMap::GenerateNewLayerName(UPaperTileMap * TileMap)
```

[Разбор связанной реализации](symbols-0026.md#sym-25198)

Комментарий исходника

```
Creates a reasonable new layer name
```

<a id="sym-24685"></a>

## UPaperTileMap::IsLayerNameInUse

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileMap.h, строка 218 · prototype

```
UE_API bool UPaperTileMap::IsLayerNameInUse(const FText & LayerName) const
```

[Разбор связанной реализации](symbols-0026.md#sym-25199)

Комментарий исходника

```
Returns true if the specified name is already in use as a layer name
```

<a id="sym-24686"></a>

## UPaperTileMap::ResizeMap

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileMap.h, строка 221 · prototype

```
UE_API void UPaperTileMap::ResizeMap(int32 NewWidth,int32 NewHeight,bool bForceResize=true)
```

[Разбор связанной реализации](symbols-0026.md#sym-25200)

Комментарий исходника

```
Resize the tile map and all layers
```

<a id="sym-24687"></a>

## UPaperTileMap::GetPixelsPerUnrealUnit

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileMap.h, строка 224 · function

```
float UPaperTileMap::GetPixelsPerUnrealUnit() const
```

AST · строки 224–224

```
224 Возвращает PixelsPerUnrealUnit
```

<a id="sym-24688"></a>

## UPaperTileMap::GetUnrealUnitsPerPixel

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileMap.h, строка 227 · function

```
float UPaperTileMap::GetUnrealUnitsPerPixel() const
```

AST · строки 227–227

```
227 Возвращает 1.0f / PixelsPerUnrealUnit
```

<a id="sym-24689"></a>

## UPaperTileMap::InitializeNewEmptyTileMap

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileMap.h, строка 231 · prototype

```
UE_API void UPaperTileMap::InitializeNewEmptyTileMap(UPaperTileSet * DefaultTileSetAsset=nullptr)
```

[Разбор связанной реализации](symbols-0026.md#sym-25201)

Комментарий исходника

```
Called when a fresh tile map has been created (by factory or otherwise)
Adds a default layer and pulls the PixelsPerUnrealUnit from the project settings
```

<a id="sym-24690"></a>

## UPaperTileMap::CloneTileMap

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileMap.h, строка 234 · prototype

```
UE_API UPaperTileMap * UPaperTileMap::CloneTileMap(UObject * OuterForClone)
```

[Разбор связанной реализации](symbols-0026.md#sym-25202)

Комментарий исходника

```
Creates a clone of this tile map in the specified outer
```

<a id="sym-24691"></a>

## UPaperTileMap::UsesTileSet

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileMap.h, строка 238 · prototype

```
UE_API bool UPaperTileMap::UsesTileSet(UPaperTileSet * TileSet) const
```

[Разбор связанной реализации](symbols-0026.md#sym-25203)

Комментарий исходника

```
Checks to see if this tile map uses the specified tile set
Note: This is a slow operation, it scans each tile of each layer!
```

<a id="sym-24692"></a>

## UPaperTileMap::RebuildCollision

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileMap.h, строка 241 · prototype

```
UE_API void UPaperTileMap::RebuildCollision()
```

[Разбор связанной реализации](symbols-0026.md#sym-25194)

Комментарий исходника

```
Rebuild collision and recreate the body setup
```

<a id="sym-24693"></a>

## UPaperTileMap::UpdateBodySetup

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileMap.h, строка 244 · prototype

```
UE_API void UPaperTileMap::UpdateBodySetup()
```

[Разбор связанной реализации](symbols-0026.md#sym-25185)

<a id="sym-24694"></a>

## APaperTileMapActor::GetReferencedContentObjects

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileMapActor.h, строка 31 · prototype

```
UE_API bool APaperTileMapActor::GetReferencedContentObjects(TArray<UObject * > & Objects) const
```

[Разбор связанной реализации](symbols-0026.md#sym-25205)

<a id="sym-24695"></a>

## APaperTileMapActor::GetRenderComponent

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileMapActor.h, строка 36 · function

```
class:UPaperTileMapComponent * APaperTileMapActor::GetRenderComponent() const
```

AST · строки 36–36

```
36 Возвращает RenderComponent
```

<a id="sym-24696"></a>

## UPaperTileMapComponent::RebuildRenderData

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileMapComponent.h, строка 114 · prototype

```
UE_API void UPaperTileMapComponent::RebuildRenderData(TArray<FSpriteRenderSection> & Sections,TArray<FDynamicMeshVertex> & Vertices)
```

[Разбор связанной реализации](symbols-0026.md#sym-25218)

<a id="sym-24697"></a>

## UPaperTileMapComponent::PostInitProperties

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileMapComponent.h, строка 118 · prototype

```
UE_API void UPaperTileMapComponent::PostInitProperties()
```

[Разбор связанной реализации](symbols-0026.md#sym-25208)

Комментарий исходника

```
UObject interface
```

<a id="sym-24698"></a>

## UPaperTileMapComponent::Serialize

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileMapComponent.h, строка 119 · prototype

```
UE_API void UPaperTileMapComponent::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0026.md#sym-25210)

<a id="sym-24699"></a>

## UPaperTileMapComponent::PostLoad

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileMapComponent.h, строка 120 · prototype

```
UE_API void UPaperTileMapComponent::PostLoad()
```

[Разбор связанной реализации](symbols-0026.md#sym-25211)

<a id="sym-24700"></a>

## UPaperTileMapComponent::PostEditChangeProperty

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileMapComponent.h, строка 122 · prototype

```
UE_API void UPaperTileMapComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0026.md#sym-25212)

<a id="sym-24701"></a>

## UPaperTileMapComponent::AdditionalStatObject

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileMapComponent.h, строка 127 · prototype

```
UE_API const UObject * UPaperTileMapComponent::AdditionalStatObject() const
```

[Разбор связанной реализации](symbols-0026.md#sym-25217)

Комментарий исходника

```
UActorComponent interface
```

<a id="sym-24702"></a>

## UPaperTileMapComponent::CreateSceneProxy

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileMapComponent.h, строка 131 · prototype

```
UE_API FPrimitiveSceneProxy * UPaperTileMapComponent::CreateSceneProxy()
```

[Разбор связанной реализации](symbols-0026.md#sym-25207)

Комментарий исходника

```
UPrimitiveComponent interface
```

<a id="sym-24703"></a>

## UPaperTileMapComponent::CalcBounds

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileMapComponent.h, строка 132 · prototype

```
UE_API FBoxSphereBounds UPaperTileMapComponent::CalcBounds(const FTransform & LocalToWorld) const
```

[Разбор связанной реализации](symbols-0026.md#sym-25209)

<a id="sym-24704"></a>

## UPaperTileMapComponent::GetBodySetup

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileMapComponent.h, строка 133 · prototype

```
UE_API class UBodySetup * UPaperTileMapComponent::GetBodySetup()
```

[Разбор связанной реализации](symbols-0026.md#sym-25213)

<a id="sym-24705"></a>

## UPaperTileMapComponent::GetUsedTextures

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileMapComponent.h, строка 134 · prototype

```
UE_API void UPaperTileMapComponent::GetUsedTextures(TArray<UTexture * > & OutTextures,EMaterialQualityLevel::Type QualityLevel)
```

[Разбор связанной реализации](symbols-0026.md#sym-25214)

<a id="sym-24706"></a>

## UPaperTileMapComponent::GetMaterial

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileMapComponent.h, строка 135 · prototype

```
UE_API UMaterialInterface * UPaperTileMapComponent::GetMaterial(int32 MaterialIndex) const
```

[Разбор связанной реализации](symbols-0026.md#sym-25215)

<a id="sym-24707"></a>

## UPaperTileMapComponent::GetNumMaterials

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileMapComponent.h, строка 136 · prototype

```
UE_API int32 UPaperTileMapComponent::GetNumMaterials() const
```

[Разбор связанной реализации](symbols-0026.md#sym-25216)

<a id="sym-24708"></a>

## UPaperTileMapComponent::CreateNewOwnedTileMap

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileMapComponent.h, строка 140 · prototype

```
UE_API void UPaperTileMapComponent::CreateNewOwnedTileMap()
```

[Разбор связанной реализации](symbols-0026.md#sym-25219)

Комментарий исходника

```
Creates a new tile map internally, replacing the TileMap reference (or dropping the previous owned one)
```

<a id="sym-24709"></a>

## UPaperTileMapComponent::CreateNewTileMap

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileMapComponent.h, строка 152 · prototype

```
UE_API void UPaperTileMapComponent::CreateNewTileMap(int32 MapWidth=4,int32 MapHeight=4,int32 TileWidth=32,int32 TileHeight=32,float PixelsPerUnrealUnit=1.0f,bool bCreateLayer=true)
```

[Разбор связанной реализации](symbols-0026.md#sym-25220)

Комментарий исходника

```
Creates a new tile map of the specified size, replacing the TileMap reference (or dropping the previous owned one)

@param MapWidth Width of the map (in tiles)
@param MapHeight Height of the map (in tiles)
@param TileWidth Width of one tile (in pixels)
@param TileHeight Height of one tile (in pixels)
@param bCreateLayer Should an empty layer be created?
```

<a id="sym-24710"></a>

## UPaperTileMapComponent::OwnsTileMap

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileMapComponent.h, строка 156 · prototype

```
UE_API bool UPaperTileMapComponent::OwnsTileMap() const
```

[Разбор связанной реализации](symbols-0026.md#sym-25221)

Комментарий исходника

```
Does this component own the tile map (is it instanced instead of being an asset reference)?
```

<a id="sym-24711"></a>

## UPaperTileMapComponent::SetTileMap

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileMapComponent.h, строка 160 · prototype

```
UE_API bool UPaperTileMapComponent::SetTileMap(UPaperTileMap * NewTileMap)
```

[Разбор связанной реализации](symbols-0026.md#sym-25222)

Комментарий исходника

```
Change the PaperTileMap used by this instance.
```

<a id="sym-24712"></a>

## UPaperTileMapComponent::GetMapSize

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileMapComponent.h, строка 164 · prototype

```
UE_API void UPaperTileMapComponent::GetMapSize(int32 & MapWidth,int32 & MapHeight,int32 & NumLayers)
```

[Разбор связанной реализации](symbols-0026.md#sym-25223)

Комментарий исходника

```
Returns the size of the tile map
```

<a id="sym-24713"></a>

## UPaperTileMapComponent::GetTile

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileMapComponent.h, строка 168 · prototype

```
UE_API FPaperTileInfo UPaperTileMapComponent::GetTile(int32 X,int32 Y,int32 Layer) const
```

[Разбор связанной реализации](symbols-0026.md#sym-25224)

Комментарий исходника

```
Returns the contents of a specified tile cell
```

<a id="sym-24714"></a>

## UPaperTileMapComponent::SetTile

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileMapComponent.h, строка 173 · prototype

```
UE_API void UPaperTileMapComponent::SetTile(int32 X,int32 Y,int32 Layer,FPaperTileInfo NewValue)
```

[Разбор связанной реализации](symbols-0026.md#sym-25225)

Комментарий исходника

```
Modifies the contents of a specified tile cell (Note: This will only work on components that own their own tile map (OwnsTileMap returns true), you cannot modify standalone tile map assets)
Note: Does not update collision by default, call RebuildCollision after all edits have been done in a frame if necessary
```

<a id="sym-24715"></a>

## UPaperTileMapComponent::ResizeMap

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileMapComponent.h, строка 177 · prototype

```
UE_API void UPaperTileMapComponent::ResizeMap(int32 NewWidthInTiles,int32 NewHeightInTiles)
```

[Разбор связанной реализации](symbols-0026.md#sym-25226)

Комментарий исходника

```
Resizes the tile map (Note: This will only work on components that own their own tile map (OwnsTileMap returns true), you cannot modify standalone tile map assets)
```

<a id="sym-24716"></a>

## UPaperTileMapComponent::AddNewLayer

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileMapComponent.h, строка 182 · prototype

```
UE_API UPaperTileLayer * UPaperTileMapComponent::AddNewLayer()
```

[Разбор связанной реализации](symbols-0026.md#sym-25227)

Комментарий исходника

```
Creates and adds a new layer to the tile map
Note: This will only work on components that own their own tile map (OwnsTileMap returns true), you cannot modify standalone tile map assets
```

<a id="sym-24717"></a>

## UPaperTileMapComponent::GetTileMapColor

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileMapComponent.h, строка 186 · prototype

```
UE_API FLinearColor UPaperTileMapComponent::GetTileMapColor() const
```

[Разбор связанной реализации](symbols-0026.md#sym-25228)

Комментарий исходника

```
Gets the tile map global color multiplier (multiplied with the per-layer color and passed to the material as a vertex color)
```

<a id="sym-24718"></a>

## UPaperTileMapComponent::SetTileMapColor

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileMapComponent.h, строка 190 · prototype

```
UE_API void UPaperTileMapComponent::SetTileMapColor(FLinearColor NewColor)
```

[Разбор связанной реализации](symbols-0026.md#sym-25229)

Комментарий исходника

```
Sets the tile map global color multiplier (multiplied with the per-layer color and passed to the material as a vertex color)
```

<a id="sym-24719"></a>

## UPaperTileMapComponent::GetLayerColor

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileMapComponent.h, строка 194 · prototype

```
UE_API FLinearColor UPaperTileMapComponent::GetLayerColor(int32 Layer=0) const
```

[Разбор связанной реализации](symbols-0026.md#sym-25230)

Комментарий исходника

```
Gets the per-layer color multiplier for a specific layer (multiplied with the tile map color and passed to the material as a vertex color)
```

<a id="sym-24720"></a>

## UPaperTileMapComponent::SetLayerColor

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileMapComponent.h, строка 199 · prototype

```
UE_API void UPaperTileMapComponent::SetLayerColor(FLinearColor NewColor,int32 Layer=0)
```

[Разбор связанной реализации](symbols-0026.md#sym-25231)

Комментарий исходника

```
Sets the per-layer color multiplier for a specific layer (multiplied with the tile map color and passed to the material as a vertex color)
Note: This will only work on components that own their own tile map (OwnsTileMap returns true), you cannot modify standalone tile map assets
```

<a id="sym-24721"></a>

## UPaperTileMapComponent::GetWireframeColor

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileMapComponent.h, строка 202 · prototype

```
UE_API FLinearColor UPaperTileMapComponent::GetWireframeColor() const
```

[Разбор связанной реализации](symbols-0026.md#sym-25232)

Комментарий исходника

```
Returns the wireframe color to use for this component.
```

<a id="sym-24722"></a>

## UPaperTileMapComponent::MakeTileMapEditable

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileMapComponent.h, строка 207 · prototype

```
UE_API void UPaperTileMapComponent::MakeTileMapEditable()
```

[Разбор связанной реализации](symbols-0026.md#sym-25233)

Комментарий исходника

```
Makes the tile map asset pointed to by this component editable.  Nothing happens if it was already instanced, but
if the tile map is an asset reference, it is cloned to make a unique instance.
```

<a id="sym-24723"></a>

## UPaperTileMapComponent::GetTileCornerPosition

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileMapComponent.h, строка 211 · prototype

```
UE_API FVector UPaperTileMapComponent::GetTileCornerPosition(int32 TileX,int32 TileY,int32 LayerIndex=0,bool bWorldSpace=false) const
```

[Разбор связанной реализации](symbols-0026.md#sym-25235)

Комментарий исходника

```
Returns the position of the top left corner of the specified tile
```

<a id="sym-24724"></a>

## UPaperTileMapComponent::GetTileCenterPosition

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileMapComponent.h, строка 215 · prototype

```
UE_API FVector UPaperTileMapComponent::GetTileCenterPosition(int32 TileX,int32 TileY,int32 LayerIndex=0,bool bWorldSpace=false) const
```

[Разбор связанной реализации](symbols-0026.md#sym-25236)

Комментарий исходника

```
Returns the position of the center of the specified tile
```

<a id="sym-24725"></a>

## UPaperTileMapComponent::GetTilePolygon

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileMapComponent.h, строка 219 · prototype

```
UE_API void UPaperTileMapComponent::GetTilePolygon(int32 TileX,int32 TileY,TArray<FVector> & Points,int32 LayerIndex=0,bool bWorldSpace=false) const
```

[Разбор связанной реализации](symbols-0026.md#sym-25237)

Комментарий исходника

```
Returns the polygon for the specified tile (will be 4 or 6 vertices as a rectangle, diamond, or hexagon)
```

<a id="sym-24726"></a>

## UPaperTileMapComponent::SetDefaultCollisionThickness

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileMapComponent.h, строка 224 · prototype

```
UE_API void UPaperTileMapComponent::SetDefaultCollisionThickness(float Thickness,bool bRebuildCollision=true)
```

[Разбор связанной реализации](symbols-0026.md#sym-25238)

Комментарий исходника

```
Sets the default thickness for any layers that don't override the collision thickness
Note: This will only work on components that own their own tile map (OwnsTileMap returns true), you cannot modify standalone tile map assets
```

<a id="sym-24727"></a>

## UPaperTileMapComponent::SetLayerCollision

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileMapComponent.h, строка 229 · prototype

```
UE_API void UPaperTileMapComponent::SetLayerCollision(int32 Layer=0,bool bHasCollision=true,bool bOverrideThickness=true,float CustomThickness=50.0f,bool bOverrideOffset=false,float CustomOffset=0.0f,bool bRebuildCollision=true)
```

[Разбор связанной реализации](symbols-0026.md#sym-25239)

Комментарий исходника

```
Sets the collision thickness for a specific layer
Note: This will only work on components that own their own tile map (OwnsTileMap returns true), you cannot modify standalone tile map assets
```

<a id="sym-24728"></a>

## UPaperTileMapComponent::RebuildCollision

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileMapComponent.h, строка 233 · prototype

```
UE_API void UPaperTileMapComponent::RebuildCollision()
```

[Разбор связанной реализации](symbols-0026.md#sym-25240)

Комментарий исходника

```
Rebuilds collision for the tile map
```

<a id="sym-24729"></a>

## UPaperTileMapComponent::GetRenderingStats

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileMapComponent.h, строка 237 · prototype

```
UE_API void UPaperTileMapComponent::GetRenderingStats(int32 & OutNumTriangles,int32 & OutNumBatches) const
```

[Разбор связанной реализации](symbols-0026.md#sym-25234)

Комментарий исходника

```
Returns the rendering stats for this component
```

<a id="sym-24730"></a>

## FPaperTileMetadata::GENERATED_USTRUCT_BODY

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileSet.h, строка 19 · prototype

```
FPaperTileMetadata::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-24731"></a>

## FPaperTileMetadata::FPaperTileMetadata

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileSet.h, строка 35 · function

```
FPaperTileMetadata::FPaperTileMetadata()
```

AST · строки 35–42

```
37 Записывает в CollisionData.GeometryType значение ESpritePolygonMode::FullyCustom
38 Записывает в TerrainMembership[0] значение 0xFF
39 Записывает в TerrainMembership[1] значение 0xFF
40 Записывает в TerrainMembership[2] значение 0xFF
41 Записывает в TerrainMembership[3] значение 0xFF
```

<a id="sym-24732"></a>

## FPaperTileMetadata::HasCollision

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileSet.h, строка 45 · function

```
bool FPaperTileMetadata::HasCollision() const
```

AST · строки 45–48

```
47 Возвращает CollisionData.Shapes.Num() > 0
```

<a id="sym-24733"></a>

## FPaperTileMetadata::HasMetaData

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileSet.h, строка 51 · function

```
bool FPaperTileMetadata::HasMetaData() const
```

AST · строки 51–54

```
53 Возвращает !UserDataName.IsNone()
```

<a id="sym-24734"></a>

## FPaperTileSetTerrain::GENERATED_USTRUCT_BODY

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileSet.h, строка 62 · prototype

```
FPaperTileSetTerrain::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-24735"></a>

## UPaperTileSet::DestructiveAllocateTileData

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileSet.h, строка 140 · prototype

```
UE_API void UPaperTileSet::DestructiveAllocateTileData(int32 NewWidth,int32 NewHeight)
```

[Разбор связанной реализации](symbols-0026.md#sym-25273)

Комментарий исходника

```
Reallocates the PerTileData array to the specified size.
Note: This is a destructive operation!
```

<a id="sym-24736"></a>

## UPaperTileSet::ReallocateAndCopyTileData

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileSet.h, строка 143 · prototype

```
UE_API void UPaperTileSet::ReallocateAndCopyTileData()
```

[Разбор связанной реализации](symbols-0026.md#sym-25274)

Комментарий исходника

```
Reallocates the per-tile data to match the current (WidthInTiles, HeightInTiles) size, copying over what it can
```

<a id="sym-24737"></a>

## UPaperTileSet::Serialize

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileSet.h, строка 148 · prototype

```
UE_API void UPaperTileSet::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0026.md#sym-25270)

Комментарий исходника

```
UObject interface
```

<a id="sym-24738"></a>

## UPaperTileSet::PostLoad

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileSet.h, строка 149 · prototype

```
UE_API void UPaperTileSet::PostLoad()
```

[Разбор связанной реализации](symbols-0026.md#sym-25271)

<a id="sym-24739"></a>

## UPaperTileSet::PostEditChangeProperty

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileSet.h, строка 151 · prototype

```
UE_API void UPaperTileSet::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0026.md#sym-25272)

<a id="sym-24740"></a>

## UPaperTileSet::GetTileCount

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileSet.h, строка 157 · prototype

```
UE_API int32 UPaperTileSet::GetTileCount() const
```

[Разбор связанной реализации](symbols-0026.md#sym-25260)

Комментарий исходника

```
Returns the number of tiles in this tile set
```

<a id="sym-24741"></a>

## UPaperTileSet::GetTileCountX

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileSet.h, строка 160 · prototype

```
UE_API int32 UPaperTileSet::GetTileCountX() const
```

[Разбор связанной реализации](symbols-0026.md#sym-25261)

Комментарий исходника

```
Returns the number of tiles per row in this tile set
```

<a id="sym-24742"></a>

## UPaperTileSet::GetTileCountY

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileSet.h, строка 163 · prototype

```
UE_API int32 UPaperTileSet::GetTileCountY() const
```

[Разбор связанной реализации](symbols-0026.md#sym-25262)

Комментарий исходника

```
Returns the number of tiles per column in this tile set
```

<a id="sym-24743"></a>

## UPaperTileSet::GetMutableTileMetadata

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileSet.h, строка 166 · prototype

```
UE_API FPaperTileMetadata * UPaperTileSet::GetMutableTileMetadata(int32 TileIndex)
```

[Разбор связанной реализации](symbols-0026.md#sym-25263)

Комментарий исходника

```
Returns editable tile metadata for the specified tile index
```

<a id="sym-24744"></a>

## UPaperTileSet::GetTileMetadata

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileSet.h, строка 169 · prototype

```
UE_API const FPaperTileMetadata * UPaperTileSet::GetTileMetadata(int32 TileIndex) const
```

[Разбор связанной реализации](symbols-0026.md#sym-25264)

Комментарий исходника

```
Returns the tile metadata for the specified tile index
```

<a id="sym-24745"></a>

## UPaperTileSet::GetTileUserData

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileSet.h, строка 172 · prototype

```
UE_API FName UPaperTileSet::GetTileUserData(int32 TileIndex) const
```

[Разбор связанной реализации](symbols-0026.md#sym-25275)

Комментарий исходника

```
Returns the user data name for the specified tile, or NAME_None if there is no user-specified data
```

<a id="sym-24746"></a>

## UPaperTileSet::GetTileUV

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileSet.h, строка 175 · prototype

```
UE_API bool UPaperTileSet::GetTileUV(int32 TileIndex,FVector2D & Out_TileUV) const
```

[Разбор связанной реализации](symbols-0026.md#sym-25265)

Комментарий исходника

```
Returns the texture-space coordinates of the top left corner of the specified tile index
```

<a id="sym-24747"></a>

## UPaperTileSet::GetTileUVFromTileXY

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileSet.h, строка 178 · prototype

```
UE_API FIntPoint UPaperTileSet::GetTileUVFromTileXY(const FIntPoint & TileXY) const
```

[Разбор связанной реализации](symbols-0026.md#sym-25266)

Комментарий исходника

```
Returns the texture-space coordinates of the top left corner of the tile at (TileXY.X, TileXY.Y)
```

<a id="sym-24748"></a>

## UPaperTileSet::GetTileXYFromTextureUV

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileSet.h, строка 181 · prototype

```
UE_API FIntPoint UPaperTileSet::GetTileXYFromTextureUV(const FVector2D & TextureUV,bool bRoundUp) const
```

[Разбор связанной реализации](symbols-0026.md#sym-25267)

Комментарий исходника

```
Converts the texture-space coordinates into tile coordinates
```

<a id="sym-24749"></a>

## UPaperTileSet::AddTerrainDescription

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileSet.h, строка 184 · prototype

```
UE_API bool UPaperTileSet::AddTerrainDescription(FPaperTileSetTerrain NewTerrain)
```

[Разбор связанной реализации](symbols-0026.md#sym-25268)

Комментарий исходника

```
Adds a new terrain to this tile set (returns false if the maximum number of terrains has already been reached)
```

<a id="sym-24750"></a>

## UPaperTileSet::GetNumTerrains

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileSet.h, строка 187 · function

```
int32 UPaperTileSet::GetNumTerrains() const
```

Возвращает результат Terrains.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 187–190

```
189 Возвращает Terrains.Num()
```

<a id="sym-24751"></a>

## UPaperTileSet::GetTerrain

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileSet.h, строка 192 · function

```
FPaperTileSetTerrain UPaperTileSet::GetTerrain(int32 Index) const
```

AST · строки 192–192

```
192 Возвращает Terrains.IsValidIndex(Index) ? Terrains[Index] : FPaperTileSetTerrain()
```

<a id="sym-24752"></a>

## UPaperTileSet::GetTerrainMembership

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileSet.h, строка 195 · prototype

```
UE_API int32 UPaperTileSet::GetTerrainMembership(const FPaperTileInfo & TileInfo) const
```

[Разбор связанной реализации](symbols-0026.md#sym-25269)

Комментарий исходника

```
Returns the terrain type this tile is a member of, or INDEX_NONE if it is not part of a terrain
```

<a id="sym-24753"></a>

## UPaperTileSet::GetPerTilePropertyName

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileSet.h, строка 198 · function

```
FName UPaperTileSet::GetPerTilePropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UPaperTileSet, PerTileData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 198–198

```
198 Возвращает GET_MEMBER_NAME_CHECKED(UPaperTileSet, PerTileData)
```

<a id="sym-24754"></a>

## UPaperTileSet::SetTileSize

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileSet.h, строка 203 · function

```
void UPaperTileSet::SetTileSize(FIntPoint NewSize)
```

AST · строки 203–206

```
205 Записывает в TileSize значение FIntPoint(FMath::Max(NewSize.X, 1), FMath::Max(NewSize.Y, 1))
```

<a id="sym-24755"></a>

## UPaperTileSet::GetTileSize

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileSet.h, строка 209 · function

```
FIntPoint UPaperTileSet::GetTileSize() const
```

AST · строки 209–212

```
211 Возвращает TileSize
```

<a id="sym-24756"></a>

## UPaperTileSet::SetTileSheetTexture

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileSet.h, строка 216 · function

```
void UPaperTileSet::SetTileSheetTexture(UTexture2D * NewTileSheet)
```

Выполняет присваивание TileSheet из NewTileSheet. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 216–219

```
218 Записывает в TileSheet значение NewTileSheet
```

<a id="sym-24757"></a>

## UPaperTileSet::GetTileSheetTexture

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileSet.h, строка 222 · function

```
UTexture2D * UPaperTileSet::GetTileSheetTexture() const
```

AST · строки 222–225

```
224 Возвращает TileSheet
```

<a id="sym-24758"></a>

## UPaperTileSet::GetAdditionalTextures

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileSet.h, строка 227 · function

```
TArray<UTexture * > UPaperTileSet::GetAdditionalTextures() const
```

AST · строки 227–230

```
229 Возвращает AdditionalSourceTextures
```

<a id="sym-24759"></a>

## UPaperTileSet::GetTileSheetAuthoredSize

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileSet.h, строка 233 · function

```
FIntPoint UPaperTileSet::GetTileSheetAuthoredSize() const
```

Возвращает результат TileSheet->GetImportedSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 233–236

```
235 Возвращает TileSheet->GetImportedSize()
```

<a id="sym-24760"></a>

## UPaperTileSet::GetMargin

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileSet.h, строка 239 · function

```
FIntMargin UPaperTileSet::GetMargin() const
```

AST · строки 239–242

```
241 Возвращает BorderMargin
```

<a id="sym-24761"></a>

## UPaperTileSet::SetMargin

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileSet.h, строка 246 · function

```
void UPaperTileSet::SetMargin(FIntMargin NewMargin)
```

Выполняет присваивание BorderMargin из NewMargin. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 246–249

```
248 Записывает в BorderMargin значение NewMargin
```

<a id="sym-24762"></a>

## UPaperTileSet::GetPerTileSpacing

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileSet.h, строка 252 · function

```
FIntPoint UPaperTileSet::GetPerTileSpacing() const
```

AST · строки 252–255

```
254 Возвращает PerTileSpacing
```

<a id="sym-24763"></a>

## UPaperTileSet::SetPerTileSpacing

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileSet.h, строка 259 · function

```
void UPaperTileSet::SetPerTileSpacing(FIntPoint NewSpacing)
```

Выполняет присваивание PerTileSpacing из NewSpacing. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 259–262

```
261 Записывает в PerTileSpacing значение NewSpacing
```

<a id="sym-24764"></a>

## UPaperTileSet::GetDrawingOffset

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileSet.h, строка 265 · function

```
FIntPoint UPaperTileSet::GetDrawingOffset() const
```

AST · строки 265–268

```
267 Возвращает DrawingOffset
```

<a id="sym-24765"></a>

## UPaperTileSet::SetDrawingOffset

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileSet.h, строка 272 · function

```
void UPaperTileSet::SetDrawingOffset(FIntPoint NewDrawingOffset)
```

Выполняет присваивание DrawingOffset из NewDrawingOffset. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 272–275

```
274 Записывает в DrawingOffset значение NewDrawingOffset
```

<a id="sym-24766"></a>

## UPaperTileSet::GetBackgroundColor

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileSet.h, строка 279 · function

```
FLinearColor UPaperTileSet::GetBackgroundColor() const
```

AST · строки 279–282

```
281 Возвращает BackgroundColor
```

<a id="sym-24767"></a>

## UPaperTileSet::SetBackgroundColor

Plugins/2D/Paper2D/Source/Paper2D/Classes/PaperTileSet.h, строка 285 · function

```
void UPaperTileSet::SetBackgroundColor(FLinearColor NewColor)
```

Выполняет присваивание BackgroundColor из NewColor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 285–288

```
287 Записывает в BackgroundColor значение NewColor
```

<a id="sym-24768"></a>

## FSpriteDrawCallRecord::GENERATED_USTRUCT_BODY

Plugins/2D/Paper2D/Source/Paper2D/Classes/SpriteDrawCall.h, строка 15 · prototype

```
FSpriteDrawCallRecord::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-24769"></a>

## FSpriteDrawCallRecord::BuildFromSprite

Plugins/2D/Paper2D/Source/Paper2D/Classes/SpriteDrawCall.h, строка 32 · prototype

```
UE_API void FSpriteDrawCallRecord::BuildFromSprite(const class UPaperSprite * Sprite)
```

[Разбор связанной реализации](symbols-0026.md#sym-25016)

<a id="sym-24770"></a>

## FSpriteDrawCallRecord::FSpriteDrawCallRecord

Plugins/2D/Paper2D/Source/Paper2D/Classes/SpriteDrawCall.h, строка 34 · function

```
FSpriteDrawCallRecord::FSpriteDrawCallRecord()
```

AST · строки 34–39

```
35 Инициализирует — : Destination(ForceInitToZero) , BaseTexture(nullptr) , Color(FColor::White)
38 Пустое тело функции.
```

<a id="sym-24771"></a>

## FSpriteDrawCallRecord::IsValid

Plugins/2D/Paper2D/Source/Paper2D/Classes/SpriteDrawCall.h, строка 41 · function

```
bool FSpriteDrawCallRecord::IsValid() const
```

AST · строки 41–44

```
43 Возвращает (RenderVerts.Num() > 0) && (BaseTexture != nullptr) && (BaseTexture->GetResource() != nullptr)
```

<a id="sym-24772"></a>

## FSpriteGeometryShape::FSpriteGeometryShape

Plugins/2D/Paper2D/Source/Paper2D/Classes/SpriteEditorOnlyTypes.h, строка 48 · function

```
GENERATED_USTRUCT_BODY () FSpriteGeometryShape::FSpriteGeometryShape()
```

AST · строки 48–56

```
49 Инициализирует — : ShapeType(ESpriteShapeType::Box) , BoxSize(ForceInitToZero) , BoxPosition(ForceInitToZero) , Rotation(0.0f) , bNegativeWinding(false)
55 Пустое тело функции.
```

<a id="sym-24773"></a>

## FSpriteGeometryShape::IsShapeValid

Plugins/2D/Paper2D/Source/Paper2D/Classes/SpriteEditorOnlyTypes.h, строка 85 · function

```
bool FSpriteGeometryShape::IsShapeValid() const
```

AST · строки 85–88

```
87 Возвращает (ShapeType != ESpriteShapeType::Polygon) || (Vertices.Num() > 2)
```

<a id="sym-24774"></a>

## FSpriteGeometryShape::ConvertTextureSpaceToShapeSpace

Plugins/2D/Paper2D/Source/Paper2D/Classes/SpriteEditorOnlyTypes.h, строка 90 · function

```
FVector2D FSpriteGeometryShape::ConvertTextureSpaceToShapeSpace(const FVector2D & TextureSpacePoint) const
```

AST · строки 90–93

```
92 Возвращает (TextureSpacePoint - BoxPosition).GetRotated(Rotation)
```

<a id="sym-24775"></a>

## FSpriteGeometryShape::ConvertShapeSpaceToTextureSpace

Plugins/2D/Paper2D/Source/Paper2D/Classes/SpriteEditorOnlyTypes.h, строка 95 · function

```
FVector2D FSpriteGeometryShape::ConvertShapeSpaceToTextureSpace(const FVector2D & ShapeSpacePoint) const
```

AST · строки 95–98

```
97 Возвращает ShapeSpacePoint.GetRotated(-Rotation) + BoxPosition
```

<a id="sym-24776"></a>

## FSpriteGeometryShape::GetPolygonCentroid

Plugins/2D/Paper2D/Source/Paper2D/Classes/SpriteEditorOnlyTypes.h, строка 101 · function

```
FVector2D FSpriteGeometryShape::GetPolygonCentroid() const
```

AST · строки 101–118

```
103 Объявляет — FBox2D Bounds(ForceInit);
105 Объявляет — FVector2D LocalSpaceResult = FVector2D::ZeroVector;
107 Перебор — for (const FVector2D& Vertex : Vertices)
109   Обновляет Bounds операцией += с Vertex
112 Если (Vertices.Num() > 0)
114   Записывает в LocalSpaceResult значение Bounds.GetCenter()
117 Возвращает ConvertShapeSpaceToTextureSpace(LocalSpaceResult)
```

<a id="sym-24777"></a>

## FSpriteGeometryShape::GetTextureSpaceVertices

Plugins/2D/Paper2D/Source/Paper2D/Classes/SpriteEditorOnlyTypes.h, строка 120 · function

```
void FSpriteGeometryShape::GetTextureSpaceVertices(TArray<FVector2D> & InOutVertices) const
```

AST · строки 120–127

```
122 Вызывает InOutVertices.Reserve(InOutVertices.Num() + Vertices.Num())
123 Перебор — for (const FVector2D& Vertex : Vertices)
125   Вызывает InOutVertices.Add(ConvertShapeSpaceToTextureSpace(Vertex))
```

<a id="sym-24778"></a>

## FSpriteGeometryShape::SetNewPivot

Plugins/2D/Paper2D/Source/Paper2D/Classes/SpriteEditorOnlyTypes.h, строка 130 · function

```
void FSpriteGeometryShape::SetNewPivot(const FVector2D & NewPosInTextureSpace)
```

AST · строки 130–140

```
132 Объявляет — const FVector2D DeltaTexturePos = BoxPosition - NewPosInTextureSpace;
133 Перебор — for (FVector2D& Vertex : Vertices)
135   Объявляет — const FVector2D NewVertexPosTS = ConvertShapeSpaceToTextureSpace(Vertex) + DeltaTexturePos;
136   Записывает в Vertex значение ConvertTextureSpaceToShapeSpace(NewVertexPosTS)
139 Записывает в BoxPosition значение NewPosInTextureSpace
```

<a id="sym-24779"></a>

## FSpriteGeometryCollection::GENERATED_USTRUCT_BODY

Plugins/2D/Paper2D/Source/Paper2D/Classes/SpriteEditorOnlyTypes.h, строка 170 · prototype

```
FSpriteGeometryCollection::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-24780"></a>

## FSpriteGeometryCollection::FSpriteGeometryCollection

Plugins/2D/Paper2D/Source/Paper2D/Classes/SpriteEditorOnlyTypes.h, строка 205 · function

```
FSpriteGeometryCollection::FSpriteGeometryCollection()
```

AST · строки 205–214

```
206 Инициализирует — : GeometryType(ESpritePolygonMode::TightBoundingBox) , PixelsPerSubdivisionX(32) , PixelsPerSubdivisionY(32) , bAvoidVertexMerging(false) , AlphaThreshold(0.0f) , DetailAmount(0.5f) , SimplifyEpsilon(2.0f)
213 Пустое тело функции.
```

<a id="sym-24781"></a>

## FSpriteGeometryCollection::AddRectangleShape

Plugins/2D/Paper2D/Source/Paper2D/Classes/SpriteEditorOnlyTypes.h, строка 216 · prototype

```
UE_API void FSpriteGeometryCollection::AddRectangleShape(FVector2D Position,FVector2D Size)
```

[Разбор связанной реализации](symbols-0026.md#sym-25074)

<a id="sym-24782"></a>

## FSpriteGeometryCollection::AddCircleShape

Plugins/2D/Paper2D/Source/Paper2D/Classes/SpriteEditorOnlyTypes.h, строка 217 · prototype

```
UE_API void FSpriteGeometryCollection::AddCircleShape(FVector2D Position,FVector2D Size)
```

[Разбор связанной реализации](symbols-0026.md#sym-25075)

<a id="sym-24783"></a>

## FSpriteGeometryCollection::Reset

Plugins/2D/Paper2D/Source/Paper2D/Classes/SpriteEditorOnlyTypes.h, строка 220 · prototype

```
UE_API void FSpriteGeometryCollection::Reset()
```

[Разбор связанной реализации](symbols-0026.md#sym-25076)

Комментарий исходника

```
Empties this geometry collection, resetting the GeometryType to TightBoundingBox
```

<a id="sym-24784"></a>

## FSpriteGeometryCollection::ConditionGeometry

Plugins/2D/Paper2D/Source/Paper2D/Classes/SpriteEditorOnlyTypes.h, строка 224 · prototype

```
UE_API bool FSpriteGeometryCollection::ConditionGeometry()
```

[Разбор связанной реализации](symbols-0026.md#sym-25080)

Комментарий исходника

```
Conditions this geometry collection (turning Polygons back to Boxes if they meet the definition of a box, etc...)
Returns true if something was modified
```

<a id="sym-24785"></a>

## FSpriteGeometryCollection::Triangulate

Plugins/2D/Paper2D/Source/Paper2D/Classes/SpriteEditorOnlyTypes.h, строка 229 · prototype

```
UE_API void FSpriteGeometryCollection::Triangulate(TArray<FVector2D> & Target,bool bIncludeBoxes) const
```

[Разбор связанной реализации](symbols-0026.md#sym-25077)

Комментарий исходника

```
Takes all polygon shapes and generates a list of triangles from them.
Output will contain a multiple of 3 points, each set is one triangle.
Always ignores circles, but can include or ignore boxes based on bIncludeBoxes.
```

<a id="sym-24786"></a>

## FSpriteGeometryCollisionBuilderBase::FSpriteGeometryCollisionBuilderBase

Plugins/2D/Paper2D/Source/Paper2D/Classes/SpriteEditorOnlyTypes.h, строка 243 · prototype

```
FSpriteGeometryCollisionBuilderBase::FSpriteGeometryCollisionBuilderBase(class UBodySetup * InBodySetup)
```

[Разбор связанной реализации](symbols-0026.md#sym-25081)

<a id="sym-24787"></a>

## FSpriteGeometryCollisionBuilderBase::ProcessGeometry

Plugins/2D/Paper2D/Source/Paper2D/Classes/SpriteEditorOnlyTypes.h, строка 245 · prototype

```
void FSpriteGeometryCollisionBuilderBase::ProcessGeometry(const FSpriteGeometryCollection & InGeometry)
```

[Разбор связанной реализации](symbols-0026.md#sym-25082)

<a id="sym-24788"></a>

## FSpriteGeometryCollisionBuilderBase::Finalize

Plugins/2D/Paper2D/Source/Paper2D/Classes/SpriteEditorOnlyTypes.h, строка 246 · prototype

```
void FSpriteGeometryCollisionBuilderBase::Finalize()
```

[Разбор связанной реализации](symbols-0026.md#sym-25083)

<a id="sym-24789"></a>

## FSpriteGeometryCollisionBuilderBase::AddBoxCollisionShapesToBodySetup

Plugins/2D/Paper2D/Source/Paper2D/Classes/SpriteEditorOnlyTypes.h, строка 248 · prototype

```
void FSpriteGeometryCollisionBuilderBase::AddBoxCollisionShapesToBodySetup(const FSpriteGeometryCollection & InGeometry)
```

[Разбор связанной реализации](symbols-0026.md#sym-25084)

<a id="sym-24790"></a>

## FSpriteGeometryCollisionBuilderBase::AddPolygonCollisionShapesToBodySetup

Plugins/2D/Paper2D/Source/Paper2D/Classes/SpriteEditorOnlyTypes.h, строка 249 · prototype

```
void FSpriteGeometryCollisionBuilderBase::AddPolygonCollisionShapesToBodySetup(const FSpriteGeometryCollection & InGeometry)
```

[Разбор связанной реализации](symbols-0026.md#sym-25085)

<a id="sym-24791"></a>

## FSpriteGeometryCollisionBuilderBase::AddCircleCollisionShapesToBodySetup

Plugins/2D/Paper2D/Source/Paper2D/Classes/SpriteEditorOnlyTypes.h, строка 250 · prototype

```
void FSpriteGeometryCollisionBuilderBase::AddCircleCollisionShapesToBodySetup(const FSpriteGeometryCollection & InGeometry)
```

[Разбор связанной реализации](symbols-0026.md#sym-25086)

<a id="sym-24792"></a>

## FSpriteGeometryCollisionBuilderBase::ConvertTextureSpaceToPivotSpace

Plugins/2D/Paper2D/Source/Paper2D/Classes/SpriteEditorOnlyTypes.h, строка 252 · prototype

```
FVector2D FSpriteGeometryCollisionBuilderBase::ConvertTextureSpaceToPivotSpace(const FVector2D & Input) const
```

[Разбор связанной реализации](symbols-0026.md#sym-25087)

<a id="sym-24793"></a>

## FSpriteGeometryCollisionBuilderBase::ConvertTextureSpaceToPivotSpaceNoTranslation

Plugins/2D/Paper2D/Source/Paper2D/Classes/SpriteEditorOnlyTypes.h, строка 253 · prototype

```
FVector2D FSpriteGeometryCollisionBuilderBase::ConvertTextureSpaceToPivotSpaceNoTranslation(const FVector2D & Input) const
```

[Разбор связанной реализации](symbols-0026.md#sym-25088)

<a id="sym-24794"></a>

## FSpriteAssetInitParameters::FSpriteAssetInitParameters

Plugins/2D/Paper2D/Source/Paper2D/Classes/SpriteEditorOnlyTypes.h, строка 261 · function

```
GENERATED_USTRUCT_BODY () FSpriteAssetInitParameters::FSpriteAssetInitParameters()
```

AST · строки 261–270

```
262 Инициализирует — : Texture(nullptr) , Offset(ForceInitToZero) , Dimension(ForceInitToZero) , bOverridePixelsPerUnrealUnit(false) , PixelsPerUnrealUnit(1.0f) , DefaultMaterialOverride(nullptr) , AlternateMaterialOverride(nullptr)
269 Пустое тело функции.
```

<a id="sym-24795"></a>

## FSpriteAssetInitParameters::SetTextureAndFill

Plugins/2D/Paper2D/Source/Paper2D/Classes/SpriteEditorOnlyTypes.h, строка 273 · function

```
void FSpriteAssetInitParameters::SetTextureAndFill(UTexture2D * InTexture)
```

AST · строки 273–286

```
275 Записывает в Texture значение InTexture
276 Если (Texture != nullptr)
278   Записывает в Dimension значение Texture->GetImportedSize()
279   Записывает в Offset значение FIntPoint::ZeroValue
281 Иначе
283   Записывает в Dimension значение FIntPoint::ZeroValue
284   Записывает в Offset значение FIntPoint::ZeroValue
```

<a id="sym-24796"></a>

## FSpriteAssetInitParameters::SetPixelsPerUnrealUnit

Plugins/2D/Paper2D/Source/Paper2D/Classes/SpriteEditorOnlyTypes.h, строка 288 · function

```
void FSpriteAssetInitParameters::SetPixelsPerUnrealUnit(float NewPixelsPerUU)
```

AST · строки 288–292

```
290 Записывает в bOverridePixelsPerUnrealUnit значение true
291 Записывает в PixelsPerUnrealUnit значение NewPixelsPerUU
```

<a id="sym-24797"></a>

## UTileMapBlueprintLibrary::GetTileUserData

Plugins/2D/Paper2D/Source/Paper2D/Classes/TileMapBlueprintLibrary.h, строка 25 · prototype

```
FName UTileMapBlueprintLibrary::GetTileUserData(FPaperTileInfo Tile)
```

[Разбор связанной реализации](symbols-0026.md#sym-25318)

Комментарий исходника

```
Returns the user data name for the specified tile, or NAME_None if there is no user-specified data
```

<a id="sym-24798"></a>

## UTileMapBlueprintLibrary::GetTileTransform

Plugins/2D/Paper2D/Source/Paper2D/Classes/TileMapBlueprintLibrary.h, строка 29 · prototype

```
FTransform UTileMapBlueprintLibrary::GetTileTransform(FPaperTileInfo Tile)
```

[Разбор связанной реализации](symbols-0026.md#sym-25319)

Комментарий исходника

```
Returns the transform for a tile
```

<a id="sym-24799"></a>

## UTileMapBlueprintLibrary::BreakTile

Plugins/2D/Paper2D/Source/Paper2D/Classes/TileMapBlueprintLibrary.h, строка 33 · prototype

```
void UTileMapBlueprintLibrary::BreakTile(FPaperTileInfo Tile,int32 & TileIndex,UPaperTileSet * & TileSet,bool & bFlipH,bool & bFlipV,bool & bFlipD)
```

[Разбор связанной реализации](symbols-0026.md#sym-25320)

Комментарий исходника

```
Breaks out the information for a tile
```

<a id="sym-24800"></a>

## UTileMapBlueprintLibrary::MakeTile

Plugins/2D/Paper2D/Source/Paper2D/Classes/TileMapBlueprintLibrary.h, строка 37 · prototype

```
FPaperTileInfo UTileMapBlueprintLibrary::MakeTile(int32 TileIndex,UPaperTileSet * TileSet,bool bFlipH,bool bFlipV,bool bFlipD)
```

[Разбор связанной реализации](symbols-0026.md#sym-25321)

Комментарий исходника

```
Creates a tile from the specified information
```

<a id="sym-24801"></a>

## FBitmap::FBitmap

Plugins/2D/Paper2D/Source/Paper2D/Private/BitmapUtils.h, строка 15 · function

```
FBitmap::FBitmap(UTexture2D * SourceTexture,int32 AlphaThreshold,uint8 DefaultValue=0)
```

AST · строки 15–19

```
16 Инициализирует — : FAlphaBitmap(SourceTexture, DefaultValue)
18 Вызывает ThresholdImage(AlphaThreshold)
```

<a id="sym-24802"></a>

## FBitmap::FBitmap

Plugins/2D/Paper2D/Source/Paper2D/Private/BitmapUtils.h, строка 22 · function

```
FBitmap::FBitmap(int Width,int Height,int DefaultValue=0)
```

AST · строки 22–25

```
23 Инициализирует — : FAlphaBitmap(Width, Height, DefaultValue)
24 Пустое тело функции.
```

<a id="sym-24803"></a>

## FBitmap::FloodFill

Plugins/2D/Paper2D/Source/Paper2D/Private/BitmapUtils.h, строка 29 · function

```
void FBitmap::FloodFill(FBitmap & MaskBitmap,int StartX,int StartY)
```

AST · строки 29–59

```
31 Объявляет — TArray<FIntPoint> QueuedPoints;
32 Вызывает QueuedPoints.Reserve(Width)
34 Вызывает QueuedPoints.Add(FIntPoint(StartX, StartY))
35 Цикл с условием — while (QueuedPoints.Num() > 0)
37   Объявляет — FIntPoint Point = QueuedPoints.Pop(EAllowShrinking::No);
38   Если (MaskBitmap.GetPixel(Point.X, Point.Y) == 0 && GetPixel(Point.X, Point.Y) == 1)
40     Вызывает MaskBitmap.SetPixel(Point.X, Point.Y, 1)
41     Если (Point.X > 0)
43       Вызывает QueuedPoints.Add(FIntPoint(Point.X - 1, Point.Y))
45     Если (Point.X < Width - 1)
47       Вызывает QueuedPoints.Add(FIntPoint(Point.X + 1, Point.Y))
49     Если (Point.Y > 0)
51       Вызывает QueuedPoints.Add(FIntPoint(Point.X, Point.Y - 1))
53     Если (Point.Y < Height - 1)
55       Вызывает QueuedPoints.Add(FIntPoint(Point.X, Point.Y + 1))
```

<a id="sym-24804"></a>

## FBitmap::HasOverlappingIsland

Plugins/2D/Paper2D/Source/Paper2D/Private/BitmapUtils.h, строка 62 · function

```
bool FBitmap::HasOverlappingIsland(FBitmap & MaskBitmap,const FIntPoint & Origin,const FIntPoint & Dimension,FIntPoint & OutFill)
```

AST · строки 62–104

```
64 Записывает в OutFill.X значение 0
65 Записывает в OutFill.Y значение 0
66 Объявляет — const int X0 = Origin.X;
67 Объявляет — const int Y0 = Origin.Y;
68 Объявляет — const int X1 = Origin.X + Dimension.X - 1;
69 Объявляет — const int Y1 = Origin.Y + Dimension.Y - 1;
71 Цикл — for (int X = X0; X <= X1; ++X)
73   Если (MaskBitmap.GetPixel(X, Y0) == 0 && GetPixel(X, Y0) != 0)
75     Записывает в OutFill.X значение X
76     Записывает в OutFill.Y значение Y0
77     Возвращает true
79   Если (MaskBitmap.GetPixel(X, Y1) == 0 && GetPixel(X, Y1) != 0)
81     Записывает в OutFill.X значение X
82     Записывает в OutFill.Y значение Y1
83     Возвращает true
87 Цикл — for (int Y = Y0; Y <= Y1; ++Y)
89   Если (MaskBitmap.GetPixel(X0, Y) == 0 && GetPixel(X0, Y) != 0)
91     Записывает в OutFill.X значение X0
92     Записывает в OutFill.Y значение Y
93     Возвращает true
95   Если (MaskBitmap.GetPixel(X1, Y) == 0 && GetPixel(X1, Y) != 0)
97     Записывает в OutFill.X значение X1
98     Записывает в OutFill.Y значение Y
99     Возвращает true
103 Возвращает false
```

<a id="sym-24805"></a>

## FBitmap::HasConnectedRect

Plugins/2D/Paper2D/Source/Paper2D/Private/BitmapUtils.h, строка 108 · function

```
bool FBitmap::HasConnectedRect(const int X,const int Y,bool Extend,FIntPoint & OutOrigin,FIntPoint & OutDimension)
```

AST · строки 108–150

```
110 Если (GetPixel(X, Y) == 0)
113   Записывает в OutOrigin.X значение 0
114   Записывает в OutOrigin.Y значение 0
115   Записывает в OutDimension.X значение 0
116   Записывает в OutDimension.Y значение 0
117   Возвращает false
122 Объявляет — FBitmap MaskBitmap(Width, Height, 0);
123 Если (Extend)
125   Вызывает MaskBitmap.DrawRectOutline(OutOrigin.X, OutOrigin.Y, OutDimension.X, OutDimension.Y)
131 Объявляет — int NumPasses = 0;
132 Объявляет — int MaxPasses = 40;
133 Объявляет — FIntPoint Origin(0, 0);
134 Объявляет — FIntPoint Dimension(0, 0);
135 Объявляет — FIntPoint FillPoint(X, Y);
136 Тело цикла — do
140   Вызывает FloodFill(MaskBitmap, FillPoint.X, FillPoint.Y)
141   Вызывает MaskBitmap.GetTightBounds(/*out*/Origin, /*out*/Dimension)
136 Условие продолжения — (NumPasses++ < MaxPasses && HasOverlappingIsland(MaskBitmap, Origin, Dimension, /*out*/FillPoint))
144 Вызывает checkSlow(Dimension.X > 0 && Dimension.Y > 0)
146 Записывает в OutOrigin значение Origin
147 Записывает в OutDimension значение Dimension
149 Возвращает true
```

<a id="sym-24806"></a>

## FBitmap::ExtractRects

Plugins/2D/Paper2D/Source/Paper2D/Private/BitmapUtils.h, строка 153 · function

```
void FBitmap::ExtractRects(TArray<FIntRect> & OutRects)
```

AST · строки 153–213

```
155 Объявляет — FScopedSlowTask SlowTask(Height + Height/4, NSLOCTEXT("Paper2D", "Paper2D_AnalyzingTextureForSprites", "Scanning Texture For Sprites"));
156 Вызывает SlowTask.MakeDialog(false)
158 Вызывает SlowTask.EnterProgressFrame(Height/4)
159 Объявляет — FBitmap MaskBitmap(Width, Height);
161 Объявляет — const int32 ProgressReportInterval = 16;
162 Объявляет — int32 NextProgressReportLine = ProgressReportInterval;
164 Цикл — for (int Y = 0; Y < Height; ++Y)
166   Если (Y == NextProgressReportLine)
168     Обновляет NextProgressReportLine операцией += с ProgressReportInterval
169     Вызывает SlowTask.EnterProgressFrame(ProgressReportInterval)
172   Цикл — for (int X = 0; X < Width; ++X)
174     Если (MaskBitmap.GetPixel(X, Y) == 0 && GetPixel(X, Y) != 0)
176       Объявляет — FIntPoint Origin;
177       Объявляет — FIntPoint Dimension;
180       Если (HasConnectedRect(X, Y, false, /*out*/Origin, /*out*/Dimension))
182         Объявляет — FIntRect NewRect(Origin, Origin + Dimension);
183         Объявляет — bool bHasOverlap = false;
184         Тело цикла — do
186           Записывает в bHasOverlap значение false
187           Цикл — for (int OutRectIndex = 0; OutRectIndex < OutRects.Num(); ++OutRectIndex)
189             Объявляет — FIntRect& ExistingRect = OutRects[OutRectIndex];
190             Объявляет — bool bRectsOverlapping = NewRect.Max.X > ExistingRect.Min.X && NewRect.Min.X < ExistingRect.Max.X && NewRect.Max.Y > ExistingRect.Min.Y && NewRect.Min.Y < ExistingRect.Max.Y;
194             Если (bRectsOverlapping)
196               Записывает в NewRect значение FIntRect(FMath::Min(NewRect.Min.X, ExistingRect.Min.X), FMath::Min(NewRect.Min.Y, ExistingRect.Min.Y), FMath::Max(NewRect.Max.X, ExistingRect.Max.X), FMath::Max(NewRect.Max.Y, ExistingRect.Max.Y))
198               Вызывает OutRects.RemoveAtSwap(OutRectIndex, EAllowShrinking::No)
199               Выходит из ближайшего цикла или switch — break;
184         Условие продолжения — (bHasOverlap)
205         Вызывает MaskBitmap.FillRect(NewRect.Min.X, NewRect.Min.Y, NewRect.Width(), NewRect.Height())
206         Вызывает checkSlow(NewRect.Width() > 0 && NewRect.Height() > 0)
208         Вызывает OutRects.Add(NewRect)
```

<a id="sym-24807"></a>

## FGroupedSpriteSceneProxy::FindOrAddSection

Plugins/2D/Paper2D/Source/Paper2D/Private/GroupedSpriteSceneProxy.cpp, строка 11 · function

```
FSpriteRenderSection & FGroupedSpriteSceneProxy::FindOrAddSection(FSpriteDrawCallRecord & InBatch,UMaterialInterface * InMaterial)
```

Границы Ctags · строки 11–38

```
14 Цикл — for (int32 SectionIndex = BatchedSections.Num() - 1; SectionIndex >= 0; --SectionIndex)
16   Объявляет — FSpriteRenderSection& TestSection = BatchedSections[SectionIndex];
18   Если (TestSection.Material == InMaterial)
20     Если (TestSection.BaseTexture == InBatch.BaseTexture)
22       Если (TestSection.AdditionalTextures == InBatch.AdditionalTextures)
24         Возвращает TestSection
31 Объявляет — FSpriteRenderSection& NewSection = *(new (BatchedSections) FSpriteRenderSection());
32 Записывает в NewSection.Material значение InMaterial
33 Записывает в NewSection.BaseTexture значение InBatch.BaseTexture
34 Записывает в NewSection.AdditionalTextures значение InBatch.AdditionalTextures
35 Записывает в NewSection.VertexOffset значение Vertices.Num()
37 Возвращает NewSection
```

<a id="sym-24808"></a>

## FGroupedSpriteSceneProxy::GetTypeHash

Plugins/2D/Paper2D/Source/Paper2D/Private/GroupedSpriteSceneProxy.cpp, строка 40 · function

```
SIZE_T FGroupedSpriteSceneProxy::GetTypeHash() const
```

AST · строки 40–44

```
42 Объявляет — static size_t UniquePointer;
43 Возвращает reinterpret_cast<size_t>(&UniquePointer)
```

<a id="sym-24809"></a>

## FGroupedSpriteSceneProxy::FGroupedSpriteSceneProxy

Plugins/2D/Paper2D/Source/Paper2D/Private/GroupedSpriteSceneProxy.cpp, строка 46 · function

```
FGroupedSpriteSceneProxy::FGroupedSpriteSceneProxy(UPaperGroupedSpriteComponent * InComponent)
```

AST · строки 46–158

```
47 Инициализирует — : FPaperRenderSceneProxy(InComponent) , MyComponent(InComponent)
50 Записывает в MaterialRelevance значение InComponent->GetMaterialRelevance(GetScene().GetShaderPlatform())
52 Записывает в NumInstances значение InComponent->PerInstanceSpriteData.Num()
54 Объявляет — const bool bAllowCollisionRendering = AllowDebugViewmodes() && InComponent->IsCollisionEnabled();
56 Если (bAllowCollisionRendering)
58   Вызывает BodySetupTransforms.Reserve(NumInstances)
59   Вызывает BodySetups.Reserve(NumInstances)
63 Объявляет — TArray<int32> SectionIndicies;
64 Вызывает SectionIndicies.AddZeroed(NumInstances)
66 Цикл — for (int32 InstanceIndex = 0; InstanceIndex < NumInstances; ++InstanceIndex)
68   Объявляет — const FSpriteInstanceData& InstanceData = InComponent->PerInstanceSpriteData[InstanceIndex];
70   Если (UPaperSprite* SourceSprite = InstanceData.SourceSprite)
72     Объявляет — UTexture2D* BaseTexture = SourceSprite->GetBakedTexture();
73     Объявляет — FAdditionalSpriteTextureArray AdditionalTextures;
74     Вызывает SourceSprite->GetBakedAdditionalSourceTextures(/*out*/ AdditionalTextures)
75     Объявляет — UMaterialInterface* SpriteMaterial = InComponent->GetMaterial(InstanceData.MaterialIndex);
77     Объявляет — FSpriteRenderSection* FoundSection = nullptr;
78     Объявляет — int32 FoundSectionIndex = INDEX_NONE;
80     Цикл — for (int32 SectionIndex = BatchedSections.Num() - 1; SectionIndex >= 0; --SectionIndex)
82       Объявляет — FSpriteRenderSection& TestSection = BatchedSections[SectionIndex];
83       Если (TestSection.Material == SpriteMaterial)
85         Если (TestSection.BaseTexture == BaseTexture)
87           Если (TestSection.AdditionalTextures == AdditionalTextures)
89             Записывает в FoundSection значение &TestSection
90             Записывает в FoundSectionIndex значение SectionIndex
91             Выходит из ближайшего цикла или switch — break;
97     Если (FoundSectionIndex == INDEX_NONE)
99       Записывает в FoundSectionIndex значение BatchedSections.Num()
102       Записывает в FoundSection значение new (BatchedSections) FSpriteRenderSection()
103       Записывает в FoundSection->Material значение SpriteMaterial
104       Записывает в FoundSection->BaseTexture значение BaseTexture
105       Записывает в FoundSection->AdditionalTextures значение AdditionalTextures
108     Записывает в SectionIndicies[InstanceIndex] значение FoundSectionIndex
109     Обновляет FoundSection->NumVertices операцией += с SourceSprite->BakedRenderData.Num()
113 Объявляет — int32 RunningVertCount = 0;
114 Перебор — for (FSpriteRenderSection& Section : BatchedSections)
116   Записывает в Section.VertexOffset значение RunningVertCount
117   Обновляет RunningVertCount операцией += с Section.NumVertices
118   Записывает в Section.NumVertices значение 0
120 Вызывает check(Vertices.Num() == 0)
121 Вызывает Vertices.AddUninitialized(RunningVertCount)
123 Объявляет — int32 InstanceIndex = 0;
124 Перебор — for (const FSpriteInstanceData& InstanceData : InComponent->PerInstanceSpriteData)
126   Объявляет — UBodySetup* BodySetup = nullptr;
127   Если (UPaperSprite* SourceSprite = InstanceData.SourceSprite)
129     Объявляет — const int32 SectionIndex = SectionIndicies[InstanceIndex];
130     Объявляет — FSpriteRenderSection& Section = BatchedSections[SectionIndex];
131     Объявляет — FDynamicMeshVertex* VertexWritePtr = Vertices.GetData() + Section.VertexOffset + Section.NumVertices;
132     Обновляет Section.NumVertices операцией += с SourceSprite->BakedRenderData.Num()
134     Объявляет — const FPackedNormal TangentX = InstanceData.Transform.GetUnitAxis(EAxis::X);
135     Объявляет — FPackedNormal TangentZ = InstanceData.Transform.GetUnitAxis(EAxis::Y);
136     Записывает в TangentZ.Vector.W значение (InstanceData.Transform.Determinant() < 0.0f) ? -127 : 127
138     Объявляет — const FColor VertColor(InstanceData.VertexColor);
139     Перебор — for (const FVector4& SourceVert : SourceSprite->BakedRenderData)
141       Объявляет — const FVector LocalPos((PaperAxisX * SourceVert.X) + (PaperAxisY * SourceVert.Y));
142       Объявляет — const FVector3f ComponentSpacePos = (FVector4f)InstanceData.Transform.TransformPosition(LocalPos);
143       Объявляет — const FVector2f UV(SourceVert.Z, SourceVert.W);
145       Записывает в *VertexWritePtr++ значение FDynamicMeshVertex(ComponentSpacePos, TangentX.ToFVector3f(), TangentZ.ToFVector3f(), UV, VertColor)
148     Записывает в BodySetup значение SourceSprite->BodySetup
151   Если (bAllowCollisionRendering)
153     Вызывает BodySetupTransforms.Add(InstanceData.Transform)
154     Вызывает BodySetups.Add(BodySetup)
156   Операция — ++InstanceIndex
```

<a id="sym-24810"></a>

## FGroupedSpriteSceneProxy::DebugDrawCollision

Plugins/2D/Paper2D/Source/Paper2D/Private/GroupedSpriteSceneProxy.cpp, строка 160 · function

```
void FGroupedSpriteSceneProxy::DebugDrawCollision(const FSceneView * View,int32 ViewIndex,FMeshElementCollector & Collector,bool bDrawSolid) const
```

AST · строки 160–171

```
162 Цикл — for (int32 InstanceIndex = 0; InstanceIndex < BodySetups.Num(); ++InstanceIndex)
164   Если (UBodySetup* BodySetup = BodySetups[InstanceIndex].Get())
166     Объявляет — const FColor CollisionColor = FColor(157, 149, 223, 255);
167     Объявляет — const FMatrix GeomTransform = BodySetupTransforms[InstanceIndex] * GetLocalToWorld();
168     Вызывает DebugDrawBodySetup(View, ViewIndex, Collector, BodySetup, GeomTransform, CollisionColor, bDrawSolid)
```

<a id="sym-24811"></a>

## FGroupedSpriteSceneProxy::GetTypeHash

Plugins/2D/Paper2D/Source/Paper2D/Private/GroupedSpriteSceneProxy.h, строка 20 · prototype

```
SIZE_T FGroupedSpriteSceneProxy::GetTypeHash() const
```

[Разбор связанной реализации](symbols-0025.md#sym-24808)

<a id="sym-24812"></a>

## FGroupedSpriteSceneProxy::FGroupedSpriteSceneProxy

Plugins/2D/Paper2D/Source/Paper2D/Private/GroupedSpriteSceneProxy.h, строка 22 · prototype

```
FGroupedSpriteSceneProxy::FGroupedSpriteSceneProxy(UPaperGroupedSpriteComponent * InComponent)
```

[Разбор связанной реализации](symbols-0025.md#sym-24809)

<a id="sym-24813"></a>

## FGroupedSpriteSceneProxy::DebugDrawCollision

Plugins/2D/Paper2D/Source/Paper2D/Private/GroupedSpriteSceneProxy.h, строка 26 · prototype

```
void FGroupedSpriteSceneProxy::DebugDrawCollision(const FSceneView * View,int32 ViewIndex,FMeshElementCollector & Collector,bool bDrawSolid) const
```

[Разбор связанной реализации](symbols-0025.md#sym-24810)

Комментарий исходника

```
FPaperRenderSceneProxy interface
```

<a id="sym-24814"></a>

## FGroupedSpriteSceneProxy::FindOrAddSection

Plugins/2D/Paper2D/Source/Paper2D/Private/GroupedSpriteSceneProxy.h, строка 42 · prototype

```
FSpriteRenderSection & FGroupedSpriteSceneProxy::FindOrAddSection(FSpriteDrawCallRecord & InBatch,UMaterialInterface * InMaterial)
```

[Разбор связанной реализации](symbols-0025.md#sym-24807)

<a id="sym-24815"></a>

## DEFINE_STAT

Plugins/2D/Paper2D/Source/Paper2D/Private/Paper2DModule.cpp, строка 9 · prototype

```
DEFINE_STAT(STAT_PaperRender_SetSpriteRT)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-24816"></a>

## FPaper2DModule::StartupModule

Plugins/2D/Paper2D/Source/Paper2D/Private/Paper2DModule.cpp, строка 17 · function

```
void FPaper2DModule::StartupModule()
```

AST · строки 17–33

```
19 Вызывает check(GConfig)
21 Если (!GConfig->GetVector(TEXT("Paper2D"), TEXT("PaperAxisX"), PaperAxisX, GEngineIni))
23   Записывает в PaperAxisX значение FVector(1.0f, 0.0f, 0.0f)
25 Если (!GConfig->GetVector(TEXT("Paper2D"), TEXT("PaperAxisY"), PaperAxisY, GEngineIni))
27   Записывает в PaperAxisY значение FVector(0.0f, 0.0f, 1.0f)
30 Записывает в PaperAxisZ значение FVector::CrossProduct(PaperAxisX, PaperAxisY)
32 Вызывает FPaperSpriteTangents::SetTangentsFromPaperAxes()
```

<a id="sym-24817"></a>

## FPaper2DModule::ShutdownModule

Plugins/2D/Paper2D/Source/Paper2D/Private/Paper2DModule.cpp, строка 35 · function

```
void FPaper2DModule::ShutdownModule()
```

AST · строки 35–37

```
36 Пустое тело функции.
```

<a id="sym-24818"></a>

## IMPLEMENT_MODULE

Plugins/2D/Paper2D/Source/Paper2D/Private/Paper2DModule.cpp, строка 42 · prototype

```
IMPLEMENT_MODULE(FPaper2DModule,Paper2D)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-24819"></a>

## DEFINE_LOG_CATEGORY

Plugins/2D/Paper2D/Source/Paper2D/Private/Paper2DModule.cpp, строка 43 · prototype

```
DEFINE_LOG_CATEGORY(LogPaper2D)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-24820"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/2D/Paper2D/Source/Paper2D/Private/Paper2DPrivate.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogPaper2D,Verbose,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-24821"></a>

## APaperCharacter::APaperCharacter

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperCharacter.cpp, строка 15 · function

```
APaperCharacter::APaperCharacter(const FObjectInitializer & ObjectInitializer)
```

AST · строки 15–32

```
16 Инициализирует — : Super(ObjectInitializer.DoNotCreateDefaultSubobject(ACharacter::MeshComponentName))
19 Записывает в Sprite значение CreateOptionalDefaultSubobject<UPaperFlipbookComponent>(APaperCharacter::SpriteComponentName)
20 Если (Sprite)
22   Записывает в Sprite->AlwaysLoadOnClient значение true
23   Записывает в Sprite->AlwaysLoadOnServer значение true
24   Записывает в Sprite->bOwnerNoSee значение false
25   Записывает в Sprite->bAffectDynamicIndirectLighting значение true
26   Записывает в Sprite->PrimaryComponentTick.TickGroup значение TG_PrePhysics
27   Вызывает Sprite->SetupAttachment(GetCapsuleComponent())
28   Объявляет — static FName CollisionProfileName(TEXT("CharacterMesh"));
29   Вызывает Sprite->SetCollisionProfileName(CollisionProfileName)
30   Вызывает Sprite->SetGenerateOverlapEvents(false)
```

<a id="sym-24822"></a>

## APaperCharacter::PostInitializeComponents

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperCharacter.cpp, строка 34 · function

```
void APaperCharacter::PostInitializeComponents()
```

AST · строки 34–49

```
36 Вызывает Super::PostInitializeComponents()
38 Если (IsValidChecked(this))
40   Если (Sprite)
43     Если (Sprite->PrimaryComponentTick.bCanEverTick && GetCharacterMovement())
45       Вызывает Sprite->PrimaryComponentTick.AddPrerequisite(GetCharacterMovement(), GetCharacterMovement()->PrimaryComponentTick)
```

<a id="sym-24823"></a>

## FPaperCustomVersion::FPaperCustomVersion

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperCustomVersion.h, строка 77 · function

```
FPaperCustomVersion::FPaperCustomVersion()
```

AST · строки 77–77

```
77 Пустое тело функции.
```

<a id="sym-24824"></a>

## UPaperFlipbook::UPaperFlipbook

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperFlipbook.cpp, строка 19 · function

```
UPaperFlipbook::UPaperFlipbook(const FObjectInitializer & ObjectInitializer)
```

AST · строки 19–26

```
20 Инициализирует — : Super(ObjectInitializer)
22 Записывает в FramesPerSecond значение 15
24 Объявляет — static ConstructorHelpers::FObjectFinder<UMaterialInterface> MaskedMaterialRef(TEXT("/Paper2D/MaskedUnlitSpriteMaterial"));
25 Записывает в DefaultMaterial значение MaskedMaterialRef.Object
```

<a id="sym-24825"></a>

## UPaperFlipbook::GetFramesPerSecond

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperFlipbook.cpp, строка 28 · function

```
float UPaperFlipbook::GetFramesPerSecond() const
```

AST · строки 28–31

```
30 Возвращает FramesPerSecond
```

<a id="sym-24826"></a>

## UPaperFlipbook::GetNumFrames

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperFlipbook.cpp, строка 33 · function

```
int32 UPaperFlipbook::GetNumFrames() const
```

AST · строки 33–42

```
35 Объявляет — int32 SumFrames = 0;
36 Цикл — for (int32 KeyFrameIndex = 0; KeyFrameIndex < KeyFrames.Num(); ++KeyFrameIndex)
38   Обновляет SumFrames операцией += с KeyFrames[KeyFrameIndex].FrameRun
41 Возвращает SumFrames
```

<a id="sym-24827"></a>

## UPaperFlipbook::GetTotalDuration

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperFlipbook.cpp, строка 44 · function

```
float UPaperFlipbook::GetTotalDuration() const
```

AST · строки 44–52

```
46 Если (FramesPerSecond != 0)
48   Возвращает GetNumFrames() / FramesPerSecond
51 Возвращает 0.0f
```

<a id="sym-24828"></a>

## UPaperFlipbook::GetKeyFrameIndexAtTime

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperFlipbook.cpp, строка 54 · function

```
int32 UPaperFlipbook::GetKeyFrameIndexAtTime(float Time,bool bClampToEnds) const
```

AST · строки 54–82

```
56 Если ((Time < 0.0f) && !bClampToEnds)
58   Возвращает INDEX_NONE
61 Если (FramesPerSecond > 0.0f)
63   Объявляет — float SumTime = 0.0f;
65   Цикл — for (int32 KeyFrameIndex = 0; KeyFrameIndex < KeyFrames.Num(); ++KeyFrameIndex)
67     Обновляет SumTime операцией += с KeyFrames[KeyFrameIndex].FrameRun / FramesPerSecond
69     Если (Time <= SumTime)
71       Возвращает KeyFrameIndex
76   Возвращает KeyFrames.Num() - 1
78 Иначе
80   Возвращает (KeyFrames.Num() > 0) ? 0 : INDEX_NONE
```

<a id="sym-24829"></a>

## UPaperFlipbook::GetSpriteAtTime

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperFlipbook.cpp, строка 84 · function

```
UPaperSprite * UPaperFlipbook::GetSpriteAtTime(float Time,bool bClampToEnds) const
```

AST · строки 84–88

```
86 Объявляет — const int32 KeyFrameIndex = GetKeyFrameIndexAtTime(Time, bClampToEnds);
87 Возвращает KeyFrames.IsValidIndex(KeyFrameIndex) ? KeyFrames[KeyFrameIndex].Sprite : nullptr
```

<a id="sym-24830"></a>

## UPaperFlipbook::GetSpriteAtFrame

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperFlipbook.cpp, строка 90 · function

```
UPaperSprite * UPaperFlipbook::GetSpriteAtFrame(int32 FrameIndex) const
```

AST · строки 90–93

```
92 Возвращает KeyFrames.IsValidIndex(FrameIndex) ? KeyFrames[FrameIndex].Sprite : nullptr
```

<a id="sym-24831"></a>

## UPaperFlipbook::Serialize

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperFlipbook.cpp, строка 95 · function

```
void UPaperFlipbook::Serialize(FArchive & Ar)
```

AST · строки 95–100

```
97 Вызывает Super::Serialize(Ar)
99 Вызывает Ar.UsingCustomVersion(FPaperCustomVersion::GUID)
```

<a id="sym-24832"></a>

## UPaperFlipbook::PostLoad

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperFlipbook.cpp, строка 102 · function

```
void UPaperFlipbook::PostLoad()
```

AST · строки 102–111

```
104 Вызывает Super::PostLoad()
106 Объявляет — const int32 PaperVer = GetLinkerCustomVersion(FPaperCustomVersion::GUID);
107 Если (PaperVer < FPaperCustomVersion::AddTransactionalToClasses)
109   Вызывает SetFlags(RF_Transactional)
```

<a id="sym-24833"></a>

## UPaperFlipbook::PostEditChangeProperty

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperFlipbook.cpp, строка 114 · function

```
void UPaperFlipbook::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 114–125

```
116 Если (FramesPerSecond < 0.0f)
118   Записывает в FramesPerSecond значение 0.0f
122 Объявляет — TComponentReregisterContext<UPaperFlipbookComponent> ReregisterAnimatedComponents;
124 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-24834"></a>

## UPaperFlipbook::GetRenderBounds

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperFlipbook.cpp, строка 128 · function

```
FBoxSphereBounds UPaperFlipbook::GetRenderBounds() const
```

AST · строки 128–152

```
130 Объявляет — FBoxSphereBounds MergedBoundingBox(ForceInit);
131 Объявляет — bool bHasValidBounds = false;
133 Перебор — for (const FPaperFlipbookKeyFrame& KeyFrame : KeyFrames)
135   Если (KeyFrame.Sprite != nullptr)
137     Объявляет — const FBoxSphereBounds FrameBounds = KeyFrame.Sprite->GetRenderBounds();
139     Если (bHasValidBounds)
141       Записывает в MergedBoundingBox значение Union(MergedBoundingBox, FrameBounds)
143     Иначе
145       Записывает в MergedBoundingBox значение FrameBounds
146       Записывает в bHasValidBounds значение true
151 Возвращает MergedBoundingBox
```

<a id="sym-24835"></a>

## UPaperFlipbook::FindSocket

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperFlipbook.cpp, строка 154 · function

```
bool UPaperFlipbook::FindSocket(FName SocketName,int32 KeyFrameIndex,FTransform & OutLocalTransform)
```

AST · строки 154–171

```
156 Если (KeyFrames.IsValidIndex(KeyFrameIndex) && (SocketName != NAME_None))
158   Если (UPaperSprite* SpriteFrame = KeyFrames[KeyFrameIndex].Sprite)
160     Если (FPaperSpriteSocket* SocketInfo = SpriteFrame->FindSocket(SocketName))
162       Записывает в OutLocalTransform значение SocketInfo->LocalTransform
163       Вызывает OutLocalTransform.ScaleTranslation(SpriteFrame->GetUnrealUnitsPerPixel())
165       Возвращает true
170 Возвращает false
```

<a id="sym-24836"></a>

## UPaperFlipbook::HasAnySockets

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperFlipbook.cpp, строка 173 · function

```
bool UPaperFlipbook::HasAnySockets() const
```

AST · строки 173–187

```
175 Перебор — for (const FPaperFlipbookKeyFrame& KeyFrame : KeyFrames)
177   Если (KeyFrame.Sprite != nullptr)
179     Если (KeyFrame.Sprite->HasAnySockets())
181       Возвращает true
186 Возвращает false
```

<a id="sym-24837"></a>

## UPaperFlipbook::DoesSocketExist

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperFlipbook.cpp, строка 189 · function

```
bool UPaperFlipbook::DoesSocketExist(FName SocketName) const
```

AST · строки 189–203

```
191 Перебор — for (const FPaperFlipbookKeyFrame& KeyFrame : KeyFrames)
193   Если (KeyFrame.Sprite != nullptr)
195     Если (KeyFrame.Sprite->FindSocket(SocketName))
197       Возвращает true
202 Возвращает false
```

<a id="sym-24838"></a>

## UPaperFlipbook::QuerySupportedSockets

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperFlipbook.cpp, строка 205 · function

```
void UPaperFlipbook::QuerySupportedSockets(TArray<FComponentSocketDescription> & OutSockets) const
```

AST · строки 205–227

```
207 Объявляет — TSet<FName> SocketNames;
208 Объявляет — TArray<FComponentSocketDescription> FrameDescriptions;
210 Перебор — for (const FPaperFlipbookKeyFrame& KeyFrame : KeyFrames)
212   Если (KeyFrame.Sprite != nullptr)
214     Вызывает FrameDescriptions.Reset()
215     Вызывает KeyFrame.Sprite->QuerySupportedSockets(/*out*/ FrameDescriptions)
217     Перебор — for (const FComponentSocketDescription& FrameSocket : FrameDescriptions)
219       Если (!SocketNames.Contains(FrameSocket.Name))
221         Вызывает SocketNames.Add(FrameSocket.Name)
222         Вызывает OutSockets.Add(FrameSocket)
```

<a id="sym-24839"></a>

## UPaperFlipbook::InvalidateCachedData

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperFlipbook.cpp, строка 229 · function

```
void UPaperFlipbook::InvalidateCachedData()
```

AST · строки 229–232

```
230 Пустое тело функции.
```

<a id="sym-24840"></a>

## UPaperFlipbook::ContainsSprite

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperFlipbook.cpp, строка 234 · function

```
bool UPaperFlipbook::ContainsSprite(UPaperSprite * SpriteAsset) const
```

AST · строки 234–245

```
236 Перебор — for (const FPaperFlipbookKeyFrame& KeyFrame : KeyFrames)
238   Если (KeyFrame.Sprite == SpriteAsset)
240     Возвращает true
244 Возвращает false
```

<a id="sym-24841"></a>

## APaperFlipbookActor::APaperFlipbookActor

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperFlipbookActor.cpp, строка 12 · function

```
APaperFlipbookActor::APaperFlipbookActor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–18

```
13 Инициализирует — : Super(ObjectInitializer)
15 Записывает в RenderComponent значение CreateDefaultSubobject<UPaperFlipbookComponent>(TEXT("RenderComponent"))
17 Записывает в RootComponent значение RenderComponent
```

<a id="sym-24842"></a>

## APaperFlipbookActor::GetReferencedContentObjects

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperFlipbookActor.cpp, строка 21 · function

```
bool APaperFlipbookActor::GetReferencedContentObjects(TArray<UObject * > & Objects) const
```

AST · строки 21–30

```
23 Вызывает Super::GetReferencedContentObjects(Objects)
25 Если (UPaperFlipbook* FlipbookAsset = RenderComponent->GetFlipbook())
27   Вызывает Objects.Add(FlipbookAsset)
29 Возвращает true
```

<a id="sym-24843"></a>

## UPaperFlipbookComponent::UPaperFlipbookComponent

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperFlipbookComponent.cpp, строка 25 · function

```
UPaperFlipbookComponent::UPaperFlipbookComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 25–49

```
26 Инициализирует — : Super(ObjectInitializer)
28 Вызывает SetCollisionProfileName(UCollisionProfile::BlockAllDynamic_ProfileName)
29 Записывает в Material_DEPRECATED значение nullptr
31 Записывает в CastShadow значение false
32 Записывает в bUseAsOccluder значение false
33 Записывает в bCanEverAffectNavigation значение false
35 Записывает в SpriteColor значение FLinearColor::White
37 Записывает в Mobility значение EComponentMobility::Movable
38 Записывает в PrimaryComponentTick.bCanEverTick значение true
39 Записывает в PrimaryComponentTick.TickGroup значение TG_DuringPhysics
40 Записывает в bTickInEditor значение true
42 Записывает в CachedFrameIndex значение INDEX_NONE
43 Записывает в AccumulatedTime значение 0.0f
44 Записывает в PlayRate значение 1.0f
46 Записывает в bLooping значение true
47 Записывает в bReversePlayback значение false
48 Записывает в bPlaying значение true
```

<a id="sym-24844"></a>

## UPaperFlipbookComponent::GetSpriteAtCachedIndex

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperFlipbookComponent.cpp, строка 51 · function

```
UPaperSprite * UPaperFlipbookComponent::GetSpriteAtCachedIndex() const
```

AST · строки 51–59

```
53 Объявляет — UPaperSprite* SpriteToSend = nullptr;
54 Если ((SourceFlipbook != nullptr) && SourceFlipbook->IsValidKeyFrameIndex(CachedFrameIndex))
56   Записывает в SpriteToSend значение SourceFlipbook->GetKeyFrameChecked(CachedFrameIndex).Sprite
58 Возвращает SpriteToSend
```

<a id="sym-24845"></a>

## UPaperFlipbookComponent::Serialize

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperFlipbookComponent.cpp, строка 62 · function

```
void UPaperFlipbookComponent::Serialize(FArchive & Ar)
```

AST · строки 62–67

```
64 Вызывает Super::Serialize(Ar)
66 Вызывает Ar.UsingCustomVersion(FPaperCustomVersion::GUID)
```

<a id="sym-24846"></a>

## UPaperFlipbookComponent::PostLoad

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperFlipbookComponent.cpp, строка 69 · function

```
void UPaperFlipbookComponent::PostLoad()
```

AST · строки 69–88

```
71 Вызывает Super::PostLoad()
73 Объявляет — const int32 PaperVer = GetLinkerCustomVersion(FPaperCustomVersion::GUID);
75 Если (PaperVer < FPaperCustomVersion::ConvertPaperFlipbookComponentToBeMeshComponent)
77   Если (Material_DEPRECATED != nullptr)
79     Вызывает SetMaterial(0, Material_DEPRECATED)
83 Если (PaperVer < FPaperCustomVersion::FixVertexColorSpace)
85   Объявляет — const FColor SRGBColor = SpriteColor.ToFColor(/*bSRGB=*/ true);
86   Записывает в SpriteColor значение SRGBColor.ReinterpretAsLinear()
```

<a id="sym-24847"></a>

## UPaperFlipbookComponent::CreateSceneProxy

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperFlipbookComponent.cpp, строка 90 · function

```
FPrimitiveSceneProxy * UPaperFlipbookComponent::CreateSceneProxy()
```

AST · строки 90–109

```
92 Объявляет — FPaperFlipbookSceneProxy* NewProxy = new FPaperFlipbookSceneProxy(this);
94 Вызывает CalculateCurrentFrame()
95 Объявляет — UPaperSprite* SpriteToSend = GetSpriteAtCachedIndex();
96 Объявляет — const int32 SplitIndex = SpriteToSend ? SpriteToSend->AlternateMaterialSplitIndex : INDEX_NONE;
98 Объявляет — FSpriteDrawCallRecord DrawCall;
99 Вызывает DrawCall.BuildFromSprite(SpriteToSend)
100 Записывает в DrawCall.Color значение SpriteColor.ToFColor(/*bSRGB=*/ false)
102 Объявляет — FPaperFlipbookSceneProxy* InSceneProxy = (FPaperFlipbookSceneProxy*)NewProxy;
103 Вызывает ENQUEUE_RENDER_COMMAND(FCreatePaperFlipbookProxy_SetSprite)( [InSceneProxy, DrawCall, SplitIndex](FRHICommandListImmediate& RHICmdList) { InSceneProxy->SetSprite_RenderThread(DrawCall, SplitIndex); })
108 Возвращает NewProxy
```

<a id="sym-24848"></a>

## UPaperFlipbookComponent::CreateSceneProxy::__anoncd2350510102

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperFlipbookComponent.cpp, строка 105 · function

```
UPaperFlipbookComponent::CreateSceneProxy::__anoncd2350510102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 105–107

```
104 Захват лямбды — [InSceneProxy, DrawCall, SplitIndex]
106 Вызывает InSceneProxy->SetSprite_RenderThread(DrawCall, SplitIndex)
```

<a id="sym-24849"></a>

## UPaperFlipbookComponent::CalcBounds

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperFlipbookComponent.cpp, строка 111 · function

```
FBoxSphereBounds UPaperFlipbookComponent::CalcBounds(const FTransform & LocalToWorld) const
```

AST · строки 111–138

```
113 Если (SourceFlipbook != nullptr)
116   Объявляет — FBoxSphereBounds NewBounds = SourceFlipbook->GetRenderBounds().TransformBy(LocalToWorld);
119   Если (CachedBodySetup != nullptr)
121     Объявляет — const FBox AggGeomBox = CachedBodySetup->AggGeom.CalcAABB(LocalToWorld);
122     Если (AggGeomBox.IsValid)
124       Записывает в NewBounds значение Union(NewBounds, FBoxSphereBounds(AggGeomBox))
129   Обновляет NewBounds.BoxExtent операцией *= с BoundsScale
130   Обновляет NewBounds.SphereRadius операцией *= с BoundsScale
132   Возвращает NewBounds
134 Иначе
136   Возвращает FBoxSphereBounds(LocalToWorld.GetLocation(), FVector::ZeroVector, 0.f)
```

<a id="sym-24850"></a>

## UPaperFlipbookComponent::GetUsedTextures

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperFlipbookComponent.cpp, строка 140 · function

```
void UPaperFlipbookComponent::GetUsedTextures(TArray<UTexture * > & OutTextures,EMaterialQualityLevel::Type QualityLevel)
```

AST · строки 140–160

```
143 Если (SourceFlipbook != nullptr)
145   Цикл — for (int32 Index = 0; Index < SourceFlipbook->GetNumKeyFrames(); ++Index)
147     Объявляет — const FPaperFlipbookKeyFrame& KeyFrame = SourceFlipbook->GetKeyFrameChecked(Index);
148     Если (KeyFrame.Sprite != nullptr)
150       Если (UTexture* BakedTexture = KeyFrame.Sprite->GetBakedTexture())
152         Вызывает OutTextures.AddUnique(BakedTexture)
159 Вызывает Super::GetUsedTextures(OutTextures, QualityLevel)
```

<a id="sym-24851"></a>

## UPaperFlipbookComponent::GetMaterial

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperFlipbookComponent.cpp, строка 162 · function

```
UMaterialInterface * UPaperFlipbookComponent::GetMaterial(int32 MaterialIndex) const
```

AST · строки 162–174

```
164 Если (OverrideMaterials.IsValidIndex(MaterialIndex) && (OverrideMaterials[MaterialIndex] != nullptr))
166   Возвращает OverrideMaterials[MaterialIndex]
168 Иначе
168   Если (SourceFlipbook != nullptr)
170     Возвращает SourceFlipbook->GetDefaultMaterial()
173 Возвращает nullptr
```

<a id="sym-24852"></a>

## UPaperFlipbookComponent::GetUsedMaterials

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperFlipbookComponent.cpp, строка 176 · function

```
void UPaperFlipbookComponent::GetUsedMaterials(TArray<UMaterialInterface * > & OutMaterials,bool bGetDebugMaterials) const
```

Возвращает результат Super::GetUsedMaterials с аргументами OutMaterials, bGetDebugMaterials. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 176–179

```
178 Возвращает Super::GetUsedMaterials(OutMaterials, bGetDebugMaterials)
```

<a id="sym-24853"></a>

## UPaperFlipbookComponent::GetStreamingRenderAssetInfo

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperFlipbookComponent.cpp, строка 181 · function

```
void UPaperFlipbookComponent::GetStreamingRenderAssetInfo(FStreamingTextureLevelContext & LevelContext,TArray<FStreamingRenderAssetPrimitiveInfo> & OutStreamingRenderAssets) const
```

Возвращает результат Super::GetStreamingRenderAssetInfo с аргументами LevelContext, OutStreamingRenderAssets. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 181–185

```
184 Возвращает Super::GetStreamingRenderAssetInfo(LevelContext, OutStreamingRenderAssets)
```

<a id="sym-24854"></a>

## UPaperFlipbookComponent::GetNumMaterials

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperFlipbookComponent.cpp, строка 187 · function

```
int32 UPaperFlipbookComponent::GetNumMaterials() const
```

AST · строки 187–190

```
189 Возвращает FMath::Max<int32>(OverrideMaterials.Num(), 1)
```

<a id="sym-24855"></a>

## UPaperFlipbookComponent::GetBodySetup

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperFlipbookComponent.cpp, строка 192 · function

```
UBodySetup * UPaperFlipbookComponent::GetBodySetup()
```

AST · строки 192–208

```
194 Записывает в CachedBodySetup значение nullptr
196 Если ((SourceFlipbook != nullptr) && (SourceFlipbook->GetCollisionSource() != EFlipbookCollisionMode::NoCollision))
198   Объявляет — const int32 PotentialSpriteIndex = (SourceFlipbook->GetCollisionSource() == EFlipbookCollisionMode::FirstFrameCollision) ? 0 : CachedFrameIndex;
199   Объявляет — UPaperSprite* PotentialSpriteSource = SourceFlipbook->GetSpriteAtFrame(PotentialSpriteIndex);
201   Если (PotentialSpriteSource != nullptr)
203     Записывает в CachedBodySetup значение PotentialSpriteSource->BodySetup
207 Возвращает CachedBodySetup
```

<a id="sym-24856"></a>

## UPaperFlipbookComponent::CalculateCurrentFrame

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperFlipbookComponent.cpp, строка 210 · function

```
void UPaperFlipbookComponent::CalculateCurrentFrame()
```

AST · строки 210–228

```
212 Объявляет — const int32 LastCachedFrame = CachedFrameIndex;
213 Записывает в CachedFrameIndex значение (SourceFlipbook != nullptr) ? SourceFlipbook->GetKeyFrameIndexAtTime(AccumulatedTime) : INDEX_NONE
215 Если (CachedFrameIndex != LastCachedFrame)
218   Вызывает UpdateChildTransforms()
220   Если ((SourceFlipbook != nullptr) && (SourceFlipbook->GetCollisionSource() == EFlipbookCollisionMode::EachFrameCollision))
222     Вызывает FlipbookChangedPhysicsState()
226   Вызывает MarkRenderDynamicDataDirty()
```

<a id="sym-24857"></a>

## UPaperFlipbookComponent::FlipbookChangedPhysicsState

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperFlipbookComponent.cpp, строка 230 · function

```
void UPaperFlipbookComponent::FlipbookChangedPhysicsState()
```

AST · строки 230–237

```
233 Вызывает RecreatePhysicsState()
236 Вызывает UpdateOverlaps()
```

<a id="sym-24858"></a>

## UPaperFlipbookComponent::TickFlipbook

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperFlipbookComponent.cpp, строка 239 · function

```
void UPaperFlipbookComponent::TickFlipbook(float DeltaTime)
```

AST · строки 239–321

```
241 Объявляет — bool bIsFinished = false;
243 Если (bPlaying)
245   Объявляет — const float TimelineLength = GetFlipbookLength();
246   Объявляет — const float EffectiveDeltaTime = DeltaTime * (bReversePlayback ? (-PlayRate) : (PlayRate));
248   Объявляет — float NewPosition = AccumulatedTime + EffectiveDeltaTime;
250   Если (EffectiveDeltaTime > 0.0f)
252     Если (NewPosition > TimelineLength)
254       Если (bLooping)
257         Вызывает SetPlaybackPosition(TimelineLength, true)
258         Вызывает SetPlaybackPosition(0.0f, false)
260         Если (TimelineLength > 0.0f)
262           Цикл с условием — while (NewPosition > TimelineLength)
264             Обновляет NewPosition операцией -= с TimelineLength
267         Иначе
269           Записывает в NewPosition значение 0.0f
272       Иначе
275         Записывает в NewPosition значение TimelineLength
276         Вызывает Stop()
277         Записывает в bIsFinished значение true
281   Иначе
283     Если (NewPosition < 0.0f)
285       Если (bLooping)
288         Вызывает SetPlaybackPosition(0.0f, true)
289         Вызывает SetPlaybackPosition(TimelineLength, false)
291         Если (TimelineLength > 0.0f)
293           Цикл с условием — while (NewPosition < 0.0f)
295             Обновляет NewPosition операцией += с TimelineLength
298         Иначе
300           Записывает в NewPosition значение 0.0f
303       Иначе
306         Записывает в NewPosition значение 0.0f
307         Вызывает Stop()
308         Записывает в bIsFinished значение true
313   Вызывает SetPlaybackPosition(NewPosition, true)
317 Если (bIsFinished)
319   Вызывает OnFinishedPlaying.Broadcast()
```

<a id="sym-24859"></a>

## UPaperFlipbookComponent::GetLifetimeReplicatedProps

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperFlipbookComponent.cpp, строка 325 · function

```
void UPaperFlipbookComponent::GetLifetimeReplicatedProps(TArray<FLifetimeProperty> & OutLifetimeProps) const
```

AST · строки 325–330

```
327 Вызывает Super::GetLifetimeReplicatedProps(OutLifetimeProps)
329 Вызывает DOREPLIFETIME(UPaperFlipbookComponent, SourceFlipbook)
```

<a id="sym-24860"></a>

## UPaperFlipbookComponent::OnRep_SourceFlipbook

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperFlipbookComponent.cpp, строка 334 · function

```
void UPaperFlipbookComponent::OnRep_SourceFlipbook(class UPaperFlipbook * OldFlipbook)
```

AST · строки 334–344

```
336 Если (OldFlipbook != SourceFlipbook)
339   Объявляет — UPaperFlipbook* NewFlipbook = SourceFlipbook;
340   Записывает в SourceFlipbook значение nullptr
342   Вызывает SetFlipbook(NewFlipbook)
```

<a id="sym-24861"></a>

## UPaperFlipbookComponent::TickComponent

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperFlipbookComponent.cpp, строка 346 · function

```
void UPaperFlipbookComponent::TickComponent(float DeltaTime,enum ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

AST · строки 346–355

```
348 Вызывает SCOPE_CYCLE_COUNTER(STAT_TickFlipbook)
351 Вызывает TickFlipbook(DeltaTime)
354 Вызывает CalculateCurrentFrame()
```

<a id="sym-24862"></a>

## UPaperFlipbookComponent::SendRenderDynamicData_Concurrent

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperFlipbookComponent.cpp, строка 357 · function

```
void UPaperFlipbookComponent::SendRenderDynamicData_Concurrent()
```

AST · строки 357–377

```
359 Если (SceneProxy != nullptr)
361   Объявляет — UPaperSprite* SpriteToSend = GetSpriteAtCachedIndex();
363   Объявляет — FSpriteDrawCallRecord DrawCall;
364   Вызывает DrawCall.BuildFromSprite(SpriteToSend)
365   Записывает в DrawCall.Color значение SpriteColor.ToFColor(/*bSRGB=*/ false)
366   Объявляет — const int32 SplitIndex = SpriteToSend ? SpriteToSend->AlternateMaterialSplitIndex : INDEX_NONE;
368   Объявляет — FPaperFlipbookSceneProxy* InSceneProxy = (FPaperFlipbookSceneProxy*)SceneProxy;
369   Объявляет — UBodySetup* InBodySetup = CachedBodySetup;
370   Вызывает ENQUEUE_RENDER_COMMAND(FSendPaperRenderComponentDynamicData)( [InSceneProxy, DrawCall, InBodySetup, SplitIndex](FRHICommandListImmediate& RHICmdList) { InSceneProxy->SetSprite_RenderThread(DrawCall, SplitIndex); InSceneProxy->SetBodySetup_RenderThread(InBodySetup); })
```

<a id="sym-24863"></a>

## UPaperFlipbookComponent::SendRenderDynamicData_Concurrent::__anoncd2350510202

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperFlipbookComponent.cpp, строка 372 · function

```
UPaperFlipbookComponent::SendRenderDynamicData_Concurrent::__anoncd2350510202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 372–375

```
371 Захват лямбды — [InSceneProxy, DrawCall, InBodySetup, SplitIndex]
373 Вызывает InSceneProxy->SetSprite_RenderThread(DrawCall, SplitIndex)
374 Вызывает InSceneProxy->SetBodySetup_RenderThread(InBodySetup)
```

<a id="sym-24864"></a>

## UPaperFlipbookComponent::SetFlipbook

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperFlipbookComponent.cpp, строка 379 · function

```
bool UPaperFlipbookComponent::SetFlipbook(class UPaperFlipbook * NewFlipbook)
```

AST · строки 379–410

```
381 Если (NewFlipbook != SourceFlipbook)
384   Объявляет — AActor* ComponentOwner = GetOwner();
385   Если ((ComponentOwner == nullptr) || AreDynamicDataChangesAllowed())
387     Записывает в SourceFlipbook значение NewFlipbook
390     Записывает в AccumulatedTime значение 0.0f
391     Вызывает CalculateCurrentFrame()
394     Вызывает MarkRenderStateDirty()
397     Вызывает FlipbookChangedPhysicsState()
400     Вызывает IStreamingManager::Get().NotifyPrimitiveUpdated(this)
403     Вызывает UpdateBounds()
405     Возвращает true
409 Возвращает false
```

<a id="sym-24865"></a>

## UPaperFlipbookComponent::GetFlipbook

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperFlipbookComponent.cpp, строка 412 · function

```
UPaperFlipbook * UPaperFlipbookComponent::GetFlipbook()
```

AST · строки 412–415

```
414 Возвращает SourceFlipbook
```

<a id="sym-24866"></a>

## UPaperFlipbookComponent::SetSpriteColor

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperFlipbookComponent.cpp, строка 417 · function

```
void UPaperFlipbookComponent::SetSpriteColor(FLinearColor NewColor)
```

AST · строки 417–427

```
420 Если (AreDynamicDataChangesAllowed() && (SpriteColor != NewColor))
422   Записывает в SpriteColor значение NewColor
425   Вызывает MarkRenderDynamicDataDirty()
```

<a id="sym-24867"></a>

## UPaperFlipbookComponent::AdditionalStatObject

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperFlipbookComponent.cpp, строка 429 · function

```
const UObject * UPaperFlipbookComponent::AdditionalStatObject() const
```

AST · строки 429–432

```
431 Возвращает SourceFlipbook
```

<a id="sym-24868"></a>

## UPaperFlipbookComponent::Play

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperFlipbookComponent.cpp, строка 434 · function

```
void UPaperFlipbookComponent::Play()
```

AST · строки 434–439

```
436 Вызывает Activate()
437 Записывает в bReversePlayback значение false
438 Записывает в bPlaying значение true
```

<a id="sym-24869"></a>

## UPaperFlipbookComponent::PlayFromStart

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperFlipbookComponent.cpp, строка 441 · function

```
void UPaperFlipbookComponent::PlayFromStart()
```

AST · строки 441–445

```
443 Вызывает SetPlaybackPosition(0.0f, /*bFireEvents=*/ false)
444 Вызывает Play()
```

<a id="sym-24870"></a>

## UPaperFlipbookComponent::Reverse

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperFlipbookComponent.cpp, строка 447 · function

```
void UPaperFlipbookComponent::Reverse()
```

AST · строки 447–452

```
449 Вызывает Activate()
450 Записывает в bReversePlayback значение true
451 Записывает в bPlaying значение true
```

<a id="sym-24871"></a>

## UPaperFlipbookComponent::ReverseFromEnd

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperFlipbookComponent.cpp, строка 454 · function

```
void UPaperFlipbookComponent::ReverseFromEnd()
```

AST · строки 454–458

```
456 Вызывает SetPlaybackPosition(GetFlipbookLength(), /*bFireEvents=*/ false)
457 Вызывает Reverse()
```

<a id="sym-24872"></a>

## UPaperFlipbookComponent::Stop

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperFlipbookComponent.cpp, строка 460 · function

```
void UPaperFlipbookComponent::Stop()
```

Выполняет присваивание bPlaying из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 460–463

```
462 Записывает в bPlaying значение false
```

<a id="sym-24873"></a>

## UPaperFlipbookComponent::IsPlaying

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperFlipbookComponent.cpp, строка 465 · function

```
bool UPaperFlipbookComponent::IsPlaying() const
```

AST · строки 465–468

```
467 Возвращает bPlaying
```

<a id="sym-24874"></a>

## UPaperFlipbookComponent::IsReversing

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperFlipbookComponent.cpp, строка 470 · function

```
bool UPaperFlipbookComponent::IsReversing() const
```

AST · строки 470–473

```
472 Возвращает bPlaying && bReversePlayback
```

<a id="sym-24875"></a>

## UPaperFlipbookComponent::SetPlaybackPositionInFrames

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperFlipbookComponent.cpp, строка 475 · function

```
void UPaperFlipbookComponent::SetPlaybackPositionInFrames(int32 NewFramePosition,bool bFireEvents)
```

AST · строки 475–480

```
477 Объявляет — const float Framerate = GetFlipbookFramerate();
478 Объявляет — const float NewTime = (Framerate > 0.0f) ? (NewFramePosition / Framerate) : 0.0f;
479 Вызывает SetPlaybackPosition(NewTime, bFireEvents)
```

<a id="sym-24876"></a>

## UPaperFlipbookComponent::GetPlaybackPositionInFrames

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperFlipbookComponent.cpp, строка 482 · function

```
int32 UPaperFlipbookComponent::GetPlaybackPositionInFrames() const
```

AST · строки 482–494

```
484 Объявляет — const float Framerate = GetFlipbookFramerate();
485 Объявляет — const int32 NumFrames = GetFlipbookLengthInFrames();
486 Если (NumFrames > 0)
488   Возвращает FMath::Clamp<int32>(FMath::TruncToInt(AccumulatedTime * Framerate), 0, NumFrames - 1)
490 Иначе
492   Возвращает 0
```

<a id="sym-24877"></a>

## UPaperFlipbookComponent::SetPlaybackPosition

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperFlipbookComponent.cpp, строка 496 · function

```
void UPaperFlipbookComponent::SetPlaybackPosition(float NewPosition,bool bFireEvents)
```

AST · строки 496–571

```
498 Объявляет — float OldPosition = AccumulatedTime;
499 Записывает в AccumulatedTime значение NewPosition
502 Если (bFireEvents)
504   Объявляет — float MinTime;
505   Объявляет — float MaxTime;
506   Если (!bReversePlayback)
509     Записывает в MinTime значение OldPosition
510     Записывает в MaxTime значение AccumulatedTime
513     Если (MaxTime == GetFlipbookLength())
515       Обновляет MaxTime операцией += с (float)KINDA_SMALL_NUMBER
518   Иначе
521     Записывает в MinTime значение AccumulatedTime
522     Записывает в MaxTime значение OldPosition
525     Если (MinTime == 0.0f)
527       Обновляет MinTime операцией -= с (float)KINDA_SMALL_NUMBER
531   Ветка препроцессора — #if 0
533     Цикл — for (int32 i = 0; i < Events.Num(); i++)
535       Объявляет — float EventTime = Events[i].Time;
538       Объявляет — bool bFireThisEvent = false;
539       Если (!bReversePlayback)
541         Если ((EventTime >= MinTime) && (EventTime < MaxTime))
543           Записывает в bFireThisEvent значение true
546       Иначе
548         Если ((EventTime > MinTime) && (EventTime <= MaxTime))
550           Записывает в bFireThisEvent значение true
554       Если (bFireThisEvent)
556         Вызывает Events[i].EventFunc.ExecuteIfBound()
562 Ветка препроцессора — #if 0
564   Вызывает TimelinePostUpdateFunc.ExecuteIfBound()
567 Если (OldPosition != AccumulatedTime)
569   Вызывает CalculateCurrentFrame()
```

<a id="sym-24878"></a>

## UPaperFlipbookComponent::GetPlaybackPosition

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperFlipbookComponent.cpp, строка 573 · function

```
float UPaperFlipbookComponent::GetPlaybackPosition() const
```

AST · строки 573–576

```
575 Возвращает AccumulatedTime
```

<a id="sym-24879"></a>

## UPaperFlipbookComponent::SetLooping

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperFlipbookComponent.cpp, строка 578 · function

```
void UPaperFlipbookComponent::SetLooping(bool bNewLooping)
```

Выполняет присваивание bLooping из bNewLooping. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 578–581

```
580 Записывает в bLooping значение bNewLooping
```

<a id="sym-24880"></a>

## UPaperFlipbookComponent::IsLooping

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperFlipbookComponent.cpp, строка 583 · function

```
bool UPaperFlipbookComponent::IsLooping() const
```

AST · строки 583–586

```
585 Возвращает bLooping
```

<a id="sym-24881"></a>

## UPaperFlipbookComponent::SetPlayRate

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperFlipbookComponent.cpp, строка 588 · function

```
void UPaperFlipbookComponent::SetPlayRate(float NewRate)
```

Выполняет присваивание PlayRate из NewRate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 588–591

```
590 Записывает в PlayRate значение NewRate
```

<a id="sym-24882"></a>

## UPaperFlipbookComponent::GetPlayRate

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperFlipbookComponent.cpp, строка 593 · function

```
float UPaperFlipbookComponent::GetPlayRate() const
```

AST · строки 593–596

```
595 Возвращает PlayRate
```

<a id="sym-24883"></a>

## UPaperFlipbookComponent::SetNewTime

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperFlipbookComponent.cpp, строка 598 · function

```
void UPaperFlipbookComponent::SetNewTime(float NewTime)
```

Передаёт управление SetPlaybackPosition с аргументами NewTime, /*bFireEvents=*/ false. Сам вызов записан как отдельная инструкция.

AST · строки 598–604

```
603 Вызывает SetPlaybackPosition(NewTime, /*bFireEvents=*/ false)
```

<a id="sym-24884"></a>

## UPaperFlipbookComponent::GetFlipbookLength

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperFlipbookComponent.cpp, строка 606 · function

```
float UPaperFlipbookComponent::GetFlipbookLength() const
```

AST · строки 606–609

```
608 Возвращает (SourceFlipbook != nullptr) ? SourceFlipbook->GetTotalDuration() : 0.0f
```

<a id="sym-24885"></a>

## UPaperFlipbookComponent::GetFlipbookLengthInFrames

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperFlipbookComponent.cpp, строка 611 · function

```
int32 UPaperFlipbookComponent::GetFlipbookLengthInFrames() const
```

AST · строки 611–614

```
613 Возвращает (SourceFlipbook != nullptr) ? SourceFlipbook->GetNumFrames() : 0
```

<a id="sym-24886"></a>

## UPaperFlipbookComponent::GetFlipbookFramerate

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperFlipbookComponent.cpp, строка 616 · function

```
float UPaperFlipbookComponent::GetFlipbookFramerate() const
```

AST · строки 616–619

```
618 Возвращает (SourceFlipbook != nullptr) ? SourceFlipbook->GetFramesPerSecond() : 15.0f
```

<a id="sym-24887"></a>

## UPaperFlipbookComponent::HasAnySockets

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperFlipbookComponent.cpp, строка 621 · function

```
bool UPaperFlipbookComponent::HasAnySockets() const
```

AST · строки 621–629

```
623 Если (SourceFlipbook != nullptr)
625   Возвращает SourceFlipbook->HasAnySockets()
628 Возвращает false
```

<a id="sym-24888"></a>

## UPaperFlipbookComponent::DoesSocketExist

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperFlipbookComponent.cpp, строка 631 · function

```
bool UPaperFlipbookComponent::DoesSocketExist(FName InSocketName) const
```

AST · строки 631–643

```
633 Если (SourceFlipbook != nullptr)
635   Объявляет — FTransform SocketLocalTransform;
636   Если (SourceFlipbook->DoesSocketExist(InSocketName))
638     Возвращает true
642 Возвращает false
```

<a id="sym-24889"></a>

## UPaperFlipbookComponent::GetSocketTransform

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperFlipbookComponent.cpp, строка 645 · function

```
FTransform UPaperFlipbookComponent::GetSocketTransform(FName InSocketName,ERelativeTransformSpace TransformSpace) const
```

AST · строки 645–676

```
647 Если (SourceFlipbook != nullptr)
649   Объявляет — FTransform SocketLocalTransform;
650   Если (SourceFlipbook->FindSocket(InSocketName, (CachedFrameIndex != INDEX_NONE) ? CachedFrameIndex : 0, /*out*/ SocketLocalTransform))
652     Выбор ветви — switch (TransformSpace)
654       Ветка RTS_World
655         Возвращает SocketLocalTransform * GetComponentTransform()
657       Ветка RTS_Actor
658         Если (const AActor* Actor = GetOwner())
660           Объявляет — const FTransform SocketTransform = SocketLocalTransform * GetComponentTransform();
661           Возвращает SocketTransform.GetRelativeTransform(Actor->GetTransform())
663         Выходит из ближайшего цикла или switch — break;
665       Ветка RTS_Component
666       Ветка RTS_ParentBoneSpace
667         Возвращает SocketLocalTransform
669       Ветка default
670         Вызывает check(false)
675 Возвращает Super::GetSocketTransform(InSocketName, TransformSpace)
```

<a id="sym-24890"></a>

## UPaperFlipbookComponent::QuerySupportedSockets

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperFlipbookComponent.cpp, строка 678 · function

```
void UPaperFlipbookComponent::QuerySupportedSockets(TArray<FComponentSocketDescription> & OutSockets) const
```

AST · строки 678–684

```
680 Если (SourceFlipbook != nullptr)
682   Возвращает SourceFlipbook->QuerySupportedSockets(OutSockets)
```

<a id="sym-24891"></a>

## UPaperFlipbookComponent::CheckForErrors

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperFlipbookComponent.cpp, строка 687 · function

```
void UPaperFlipbookComponent::CheckForErrors()
```

AST · строки 687–707

```
689 Вызывает Super::CheckForErrors()
691 Объявляет — AActor* Owner = GetOwner();
693 Цикл — for (int32 MaterialIndex = 0; MaterialIndex < GetNumMaterials(); ++MaterialIndex)
695   Если (UMaterialInterface* Material = GetMaterial(MaterialIndex))
697     Если (!Material->IsTwoSided())
699       Вызывает FMessageLog("MapCheck").Warning() ->AddToken(FUObjectToken::Create(Owner)) ->AddToken(FTextToken::Create(LOCTEXT("MapCheck_Message_PaperFlipbookMaterialNotTwoSided", "The material applied to the flipbook component is not marked as two-sided, which may cause lighting artifacts."))) ->AddToken(FUObjectToken::Create(Material)) ->AddToken(FMapErrorToken::Create(FName(TEXT("PaperFlipbookMaterialNotTwoSided"))))
```

<a id="sym-24892"></a>

## FPaperFlipbookSceneProxy::FPaperFlipbookSceneProxy

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperFlipbookSceneProxy.cpp, строка 9 · function

```
FPaperFlipbookSceneProxy::FPaperFlipbookSceneProxy(const UPaperFlipbookComponent * InComponent)
```

AST · строки 9–12

```
10 Инициализирует — : FPaperRenderSceneProxy_SpriteBase(InComponent)
11 Пустое тело функции.
```

<a id="sym-24893"></a>

## FPaperFlipbookSceneProxy::GetTypeHash

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperFlipbookSceneProxy.cpp, строка 14 · function

```
SIZE_T FPaperFlipbookSceneProxy::GetTypeHash() const
```

AST · строки 14–18

```
16 Объявляет — static size_t UniquePointer;
17 Возвращает reinterpret_cast<size_t>(&UniquePointer)
```

<a id="sym-24894"></a>

## FPaperFlipbookSceneProxy::GetTypeHash

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperFlipbookSceneProxy.h, строка 13 · prototype

```
SIZE_T FPaperFlipbookSceneProxy::GetTypeHash() const
```

[Разбор связанной реализации](symbols-0025.md#sym-24893)

<a id="sym-24895"></a>

## FPaperFlipbookSceneProxy::FPaperFlipbookSceneProxy

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperFlipbookSceneProxy.h, строка 15 · prototype

```
FPaperFlipbookSceneProxy::FPaperFlipbookSceneProxy(const class UPaperFlipbookComponent * InComponent)
```

[Разбор связанной реализации](symbols-0025.md#sym-24892)

<a id="sym-24896"></a>

## APaperGroupedSpriteActor::APaperGroupedSpriteActor

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperGroupedSpriteActor.cpp, строка 13 · function

```
APaperGroupedSpriteActor::APaperGroupedSpriteActor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–19

```
14 Инициализирует — : Super(ObjectInitializer)
16 Записывает в RenderComponent значение CreateDefaultSubobject<UPaperGroupedSpriteComponent>(TEXT("RenderComponent"))
18 Записывает в RootComponent значение RenderComponent
```

<a id="sym-24897"></a>

## APaperGroupedSpriteActor::GetReferencedContentObjects

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperGroupedSpriteActor.cpp, строка 22 · function

```
bool APaperGroupedSpriteActor::GetReferencedContentObjects(TArray<UObject * > & Objects) const
```

AST · строки 22–29

```
24 Вызывает Super::GetReferencedContentObjects(Objects)
26 Вызывает RenderComponent->GetReferencedSpriteAssets(Objects)
28 Возвращает true
```

<a id="sym-24898"></a>

## UPaperGroupedSpriteComponent::UPaperGroupedSpriteComponent

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperGroupedSpriteComponent.cpp, строка 21 · function

```
UPaperGroupedSpriteComponent::UPaperGroupedSpriteComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 21–29

```
22 Инициализирует — : Super(ObjectInitializer)
24 Вызывает SetCollisionProfileName(UCollisionProfile::BlockAllDynamic_ProfileName)
26 Записывает в Mobility значение EComponentMobility::Movable
27 Записывает в BodyInstance.bSimulatePhysics значение false
28 Записывает в bHasCustomNavigableGeometry значение EHasCustomNavigableGeometry::Yes
```

<a id="sym-24899"></a>

## UPaperGroupedSpriteComponent::AddInstance

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperGroupedSpriteComponent.cpp, строка 31 · function

```
int32 UPaperGroupedSpriteComponent::AddInstance(const FTransform & Transform,UPaperSprite * Sprite,bool bWorldSpace,FLinearColor Color)
```

Возвращает результат AddInstanceWithMaterial с аргументами Transform, Sprite, nullptr, bWorldSpace, Color. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает AddInstanceWithMaterial(Transform, Sprite, nullptr, bWorldSpace, Color)
```

<a id="sym-24900"></a>

## UPaperGroupedSpriteComponent::AddInstanceWithMaterial

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperGroupedSpriteComponent.cpp, строка 36 · function

```
int32 UPaperGroupedSpriteComponent::AddInstanceWithMaterial(const FTransform & Transform,UPaperSprite * Sprite,UMaterialInterface * MaterialOverride,bool bWorldSpace,FLinearColor Color)
```

AST · строки 36–50

```
38 Объявляет — const int32 NewInstanceIndex = PerInstanceSpriteData.Num();
40 Объявляет — const FTransform LocalTransform(bWorldSpace ? Transform.GetRelativeTransform(GetComponentTransform()) : Transform);
42 Объявляет — FSpriteInstanceData& NewInstanceData = *new (PerInstanceSpriteData)FSpriteInstanceData();
43 Вызывает SetupNewInstanceData(NewInstanceData, NewInstanceIndex, LocalTransform, Sprite, MaterialOverride, Color.ToFColor(/*bSRGB=*/ false))
45 Вызывает MarkRenderStateDirty()
47 Вызывает FNavigationSystem::UpdateComponentData(*this)
49 Возвращает NewInstanceIndex
```

<a id="sym-24901"></a>

## UPaperGroupedSpriteComponent::GetInstanceTransform

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperGroupedSpriteComponent.cpp, строка 52 · function

```
bool UPaperGroupedSpriteComponent::GetInstanceTransform(int32 InstanceIndex,FTransform & OutInstanceTransform,bool bWorldSpace) const
```

AST · строки 52–68

```
54 Если (!PerInstanceSpriteData.IsValidIndex(InstanceIndex))
56   Возвращает false
59 Объявляет — const FSpriteInstanceData& InstanceData = PerInstanceSpriteData[InstanceIndex];
61 Записывает в OutInstanceTransform значение FTransform(InstanceData.Transform)
62 Если (bWorldSpace)
64   Записывает в OutInstanceTransform значение OutInstanceTransform * GetComponentTransform()
67 Возвращает true
```

<a id="sym-24902"></a>

## UPaperGroupedSpriteComponent::OnUpdateTransform

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperGroupedSpriteComponent.cpp, строка 70 · function

```
void UPaperGroupedSpriteComponent::OnUpdateTransform(EUpdateTransformFlags UpdateTransformFlags,ETeleportType Teleport)
```

AST · строки 70–87

```
73 Вызывает Super::OnUpdateTransform(UpdateTransformFlags | EUpdateTransformFlags::SkipPhysicsUpdate, Teleport)
76 Если (bPhysicsStateCreated && !(EUpdateTransformFlags::SkipPhysicsUpdate & UpdateTransformFlags))
78   Объявляет — const bool bTeleport = TeleportEnumToFlag(Teleport);
80   Объявляет — const FTransform& ComponentTransform = GetComponentTransform();
81   Цикл — for (int32 i = 0; i < PerInstanceSpriteData.Num(); i++)
83     Объявляет — const FTransform InstanceTransform(PerInstanceSpriteData[i].Transform);
84     Вызывает UpdateInstanceTransform(i, InstanceTransform * ComponentTransform, /* bWorldSpace= */true, /* bMarkRenderStateDirty= */false, bTeleport)
```

<a id="sym-24903"></a>

## UPaperGroupedSpriteComponent::UpdateInstanceTransform

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperGroupedSpriteComponent.cpp, строка 89 · function

```
bool UPaperGroupedSpriteComponent::UpdateInstanceTransform(int32 InstanceIndex,const FTransform & NewInstanceTransform,bool bWorldSpace,bool bMarkRenderStateDirty,bool bTeleport)
```

AST · строки 89–126

```
91 Если (!PerInstanceSpriteData.IsValidIndex(InstanceIndex))
93   Возвращает false
97 Вызывает FNavigationSystem::UpdateComponentData(*this)
99 Объявляет — FSpriteInstanceData& InstanceData = PerInstanceSpriteData[InstanceIndex];
102 Объявляет — FTransform LocalTransform = bWorldSpace ? NewInstanceTransform.GetRelativeTransform(GetComponentTransform()) : NewInstanceTransform;
103 Записывает в InstanceData.Transform значение LocalTransform.ToMatrixWithScale()
105 Если (bPhysicsStateCreated)
108   Объявляет — const FTransform WorldTransform = bWorldSpace ? NewInstanceTransform : (LocalTransform * GetComponentTransform());
109   Если (FBodyInstance* InstanceBodyInstance = InstanceBodies[InstanceIndex])
112     Вызывает InstanceBodyInstance->SetBodyTransform(WorldTransform, TeleportFlagToEnum(bTeleport))
113     Вызывает InstanceBodyInstance->UpdateBodyScale(WorldTransform.GetScale3D())
118 Вызывает FNavigationSystem::UpdateComponentData(*this)
120 Если (bMarkRenderStateDirty)
122   Вызывает MarkRenderStateDirty()
125 Возвращает true
```

<a id="sym-24904"></a>

## UPaperGroupedSpriteComponent::UpdateInstanceColor

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperGroupedSpriteComponent.cpp, строка 128 · function

```
bool UPaperGroupedSpriteComponent::UpdateInstanceColor(int32 InstanceIndex,FLinearColor NewInstanceColor,bool bMarkRenderStateDirty)
```

AST · строки 128–145

```
130 Если (PerInstanceSpriteData.IsValidIndex(InstanceIndex))
132   Объявляет — FSpriteInstanceData& InstanceData = PerInstanceSpriteData[InstanceIndex];
133   Записывает в InstanceData.VertexColor значение NewInstanceColor.ToFColor(/*bSRGB=*/ false)
135   Если (bMarkRenderStateDirty)
137     Вызывает MarkRenderStateDirty()
139   Возвращает true
141 Иначе
143   Возвращает false
```

<a id="sym-24905"></a>

## UPaperGroupedSpriteComponent::RemoveInstance

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperGroupedSpriteComponent.cpp, строка 147 · function

```
bool UPaperGroupedSpriteComponent::RemoveInstance(int32 InstanceIndex)
```

AST · строки 147–172

```
149 Если (!PerInstanceSpriteData.IsValidIndex(InstanceIndex))
151   Возвращает false
155 Вызывает FNavigationSystem::UpdateComponentData(*this)
158 Вызывает PerInstanceSpriteData.RemoveAt(InstanceIndex)
161 Если (bPhysicsStateCreated)
164   Вызывает ClearAllInstanceBodies()
165   Вызывает CreateAllInstanceBodies()
169 Вызывает MarkRenderStateDirty()
171 Возвращает true
```

<a id="sym-24906"></a>

## UPaperGroupedSpriteComponent::ClearInstances

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperGroupedSpriteComponent.cpp, строка 174 · function

```
void UPaperGroupedSpriteComponent::ClearInstances()
```

AST · строки 174–186

```
177 Вызывает PerInstanceSpriteData.Empty()
180 Вызывает ClearAllInstanceBodies()
183 Вызывает MarkRenderStateDirty()
185 Вызывает FNavigationSystem::UpdateComponentData(*this)
```

<a id="sym-24907"></a>

## UPaperGroupedSpriteComponent::GetInstanceCount

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperGroupedSpriteComponent.cpp, строка 188 · function

```
int32 UPaperGroupedSpriteComponent::GetInstanceCount() const
```

Возвращает результат PerInstanceSpriteData.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 188–191

```
190 Возвращает PerInstanceSpriteData.Num()
```

<a id="sym-24908"></a>

## UPaperGroupedSpriteComponent::ShouldCreatePhysicsState

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperGroupedSpriteComponent.cpp, строка 193 · function

```
bool UPaperGroupedSpriteComponent::ShouldCreatePhysicsState() const
```

AST · строки 193–196

```
195 Возвращает IsRegistered() && (bAlwaysCreatePhysicsState || IsCollisionEnabled())
```

<a id="sym-24909"></a>

## UPaperGroupedSpriteComponent::OnCreatePhysicsState

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperGroupedSpriteComponent.cpp, строка 198 · function

```
void UPaperGroupedSpriteComponent::OnCreatePhysicsState()
```

AST · строки 198–206

```
200 Вызывает check(InstanceBodies.Num() == 0)
203 Вызывает CreateAllInstanceBodies()
205 Вызывает USceneComponent::OnCreatePhysicsState()
```

<a id="sym-24910"></a>

## UPaperGroupedSpriteComponent::OnDestroyPhysicsState

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperGroupedSpriteComponent.cpp, строка 208 · function

```
void UPaperGroupedSpriteComponent::OnDestroyPhysicsState()
```

AST · строки 208–214

```
210 Вызывает USceneComponent::OnDestroyPhysicsState()
213 Вызывает ClearAllInstanceBodies()
```

<a id="sym-24911"></a>

## UPaperGroupedSpriteComponent::AdditionalStatObject

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperGroupedSpriteComponent.cpp, строка 216 · function

```
const UObject * UPaperGroupedSpriteComponent::AdditionalStatObject() const
```

AST · строки 216–227

```
218 Перебор — for (const FSpriteInstanceData& InstanceData : PerInstanceSpriteData)
220   Если (InstanceData.SourceSprite != nullptr)
222     Возвращает InstanceData.SourceSprite
226 Возвращает nullptr
```

<a id="sym-24912"></a>

## UPaperGroupedSpriteComponent::CheckForErrors

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperGroupedSpriteComponent.cpp, строка 230 · function

```
void UPaperGroupedSpriteComponent::CheckForErrors()
```

AST · строки 230–252

```
232 Объявляет — AActor* Owner = GetOwner();
234 Объявляет — bool bAnyInstancesWithNoSprites = false;
235 Перебор — for (const FSpriteInstanceData& InstanceData : PerInstanceSpriteData)
237   Если (InstanceData.SourceSprite == nullptr)
239     Записывает в bAnyInstancesWithNoSprites значение true
240     Выходит из ближайшего цикла или switch — break;
244 Если (bAnyInstancesWithNoSprites)
246   Вызывает FMessageLog("MapCheck").Warning() ->AddToken(FUObjectToken::Create(Owner)) ->AddToken(FTextToken::Create(LOCTEXT("MapCheck_Message_InstanceSpriteComponent_MissingSprite", "One or more instances have no sprite asset set!")))
251 Вызывает Super::CheckForErrors()
```

<a id="sym-24913"></a>

## UPaperGroupedSpriteComponent::CreateSceneProxy

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperGroupedSpriteComponent.cpp, строка 255 · function

```
FPrimitiveSceneProxy * UPaperGroupedSpriteComponent::CreateSceneProxy()
```

AST · строки 255–265

```
257 Если (PerInstanceSpriteData.Num() > 0)
259   Возвращает ::new FGroupedSpriteSceneProxy(this)
261 Иначе
263   Возвращает nullptr
```

<a id="sym-24914"></a>

## UPaperGroupedSpriteComponent::CanEditSimulatePhysics

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperGroupedSpriteComponent.cpp, строка 267 · function

```
bool UPaperGroupedSpriteComponent::CanEditSimulatePhysics()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 267–271

```
270 Возвращает false
```

<a id="sym-24915"></a>

## UPaperGroupedSpriteComponent::CalcBounds

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperGroupedSpriteComponent.cpp, строка 273 · function

```
FBoxSphereBounds UPaperGroupedSpriteComponent::CalcBounds(const FTransform & BoundTransform) const
```

AST · строки 273–293

```
275 Объявляет — FBoxSphereBounds::Builder BoundsBuilder;
277 Если (PerInstanceSpriteData.Num() > 0)
279   Объявляет — const FMatrix BoundTransformMatrix = BoundTransform.ToMatrixWithScale();
281   Перебор — for (const FSpriteInstanceData& InstanceData : PerInstanceSpriteData)
283     Если (InstanceData.SourceSprite != nullptr)
285       Объявляет — const FBoxSphereBounds RenderBounds = InstanceData.SourceSprite->GetRenderBounds();
286       Объявляет — const FBoxSphereBounds InstanceBounds = RenderBounds.TransformBy(InstanceData.Transform * BoundTransformMatrix);
287       Обновляет BoundsBuilder операцией += с InstanceBounds
292 Возвращает BoundsBuilder.IsValid() ? BoundsBuilder : FBoxSphereBounds(BoundTransform.GetLocation(), FVector::ZeroVector, 0.f)
```

<a id="sym-24916"></a>

## UPaperGroupedSpriteComponent::PostEditChangeProperty

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperGroupedSpriteComponent.cpp, строка 296 · function

```
void UPaperGroupedSpriteComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 296–306

```
299 Вызывает RebuildMaterialList()
303 Вызывает RebuildInstances()
305 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-24917"></a>

## UPaperGroupedSpriteComponent::PostEditChangeChainProperty

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperGroupedSpriteComponent.cpp, строка 308 · function

```
void UPaperGroupedSpriteComponent::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST · строки 308–323

```
310 Если ((PropertyChangedEvent.Property != nullptr) && (PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(UPaperGroupedSpriteComponent, PerInstanceSpriteData)))
312   Если (PropertyChangedEvent.ChangeType == EPropertyChangeType::ArrayAdd)
314     Объявляет — const int32 AddedAtIndex = PropertyChangedEvent.GetArrayIndex(PropertyChangedEvent.Property->GetFName().ToString());
315     Вызывает check(AddedAtIndex != INDEX_NONE)
316     Вызывает SetupNewInstanceData(PerInstanceSpriteData[AddedAtIndex], AddedAtIndex, FTransform::Identity, nullptr, nullptr, FColor::White)
319   Вызывает MarkRenderStateDirty()
322 Вызывает Super::PostEditChangeChainProperty(PropertyChangedEvent)
```

<a id="sym-24918"></a>

## UPaperGroupedSpriteComponent::PostEditUndo

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperGroupedSpriteComponent.cpp, строка 325 · function

```
void UPaperGroupedSpriteComponent::PostEditUndo()
```

AST · строки 325–330

```
327 Вызывает Super::PostEditUndo()
329 Вызывает FNavigationSystem::UpdateComponentData(*this)
```

<a id="sym-24919"></a>

## UPaperGroupedSpriteComponent::CreateAllInstanceBodies

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperGroupedSpriteComponent.cpp, строка 333 · function

```
void UPaperGroupedSpriteComponent::CreateAllInstanceBodies()
```

AST · строки 333–350

```
335 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_UPaperGroupedSpriteComponent_CreateAllInstanceBodies)
337 Объявляет — FPhysScene* PhysScene = GetWorld()->GetPhysicsScene();
339 Объявляет — const int32 NumBodies = PerInstanceSpriteData.Num();
340 Вызывает check(InstanceBodies.Num() == 0)
341 Вызывает InstanceBodies.SetNumUninitialized(NumBodies)
344 Цикл — for (int32 InstanceIndex = 0; InstanceIndex < NumBodies; ++InstanceIndex)
346   Объявляет — const FSpriteInstanceData& InstanceData = PerInstanceSpriteData[InstanceIndex];
347   Объявляет — FBodyInstance* InstanceBody = InitInstanceBody(InstanceIndex, InstanceData, PhysScene);
348   Записывает в InstanceBodies[InstanceIndex] значение InstanceBody
```

<a id="sym-24920"></a>

## UPaperGroupedSpriteComponent::ClearAllInstanceBodies

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperGroupedSpriteComponent.cpp, строка 352 · function

```
void UPaperGroupedSpriteComponent::ClearAllInstanceBodies()
```

AST · строки 352–366

```
354 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_UPaperGroupedSpriteComponent_ClearAllInstanceBodies)
356 Перебор — for (FBodyInstance* OldBodyInstance : InstanceBodies)
358   Если (OldBodyInstance != nullptr)
360     Вызывает OldBodyInstance->TermBody()
361     Операция — delete OldBodyInstance
365 Вызывает InstanceBodies.Empty()
```

<a id="sym-24921"></a>

## UPaperGroupedSpriteComponent::SetupNewInstanceData

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperGroupedSpriteComponent.cpp, строка 368 · function

```
void UPaperGroupedSpriteComponent::SetupNewInstanceData(FSpriteInstanceData & InOutNewInstanceData,int32 InInstanceIndex,const FTransform & InInstanceTransform,UPaperSprite * InSprite,UMaterialInterface * MaterialOverride,const FColor & InColor)
```

AST · строки 368–382

```
370 Записывает в InOutNewInstanceData.Transform значение InInstanceTransform.ToMatrixWithScale()
371 Записывает в InOutNewInstanceData.SourceSprite значение InSprite
372 Записывает в InOutNewInstanceData.VertexColor значение InColor
373 Записывает в InOutNewInstanceData.MaterialIndex значение UpdateMaterialList(InSprite, MaterialOverride)
375 Если (bPhysicsStateCreated && (InSprite != nullptr) && (InSprite->BodySetup != nullptr))
377   Объявляет — FPhysScene* PhysScene = GetWorld()->GetPhysicsScene();
378   Объявляет — FBodyInstance* NewBodyInstance = InitInstanceBody(InInstanceIndex, InOutNewInstanceData, PhysScene);
380   Вызывает InstanceBodies.Insert(NewBodyInstance, InInstanceIndex)
```

<a id="sym-24922"></a>

## UPaperGroupedSpriteComponent::InitInstanceBody

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperGroupedSpriteComponent.cpp, строка 384 · function

```
FBodyInstance * UPaperGroupedSpriteComponent::InitInstanceBody(int32 InstanceIndex,const FSpriteInstanceData & InstanceData,FPhysScene * PhysScene)
```

AST · строки 384–407

```
386 Объявляет — FBodyInstance* NewBodyInstance = nullptr;
388 Если (InstanceData.SourceSprite != nullptr)
390   Если (UBodySetup* BodySetup = InstanceData.SourceSprite->BodySetup)
392     Записывает в NewBodyInstance значение new FBodyInstance()
394     Вызывает NewBodyInstance->CopyBodyInstancePropertiesFrom(&BodyInstance)
395     Записывает в NewBodyInstance->InstanceBodyIndex значение InstanceIndex
396     Записывает в NewBodyInstance->bAutoWeld значение false
399     Записывает в NewBodyInstance->bSimulatePhysics значение false
401     Объявляет — const FTransform InstanceTransform(FTransform(InstanceData.Transform) * GetComponentTransform());
402     Вызывает NewBodyInstance->InitBody(BodySetup, InstanceTransform, this, PhysScene)
406 Возвращает NewBodyInstance
```

<a id="sym-24923"></a>

## UPaperGroupedSpriteComponent::RebuildInstances

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperGroupedSpriteComponent.cpp, строка 409 · function

```
void UPaperGroupedSpriteComponent::RebuildInstances()
```

AST · строки 409–420

```
412 Если (bPhysicsStateCreated)
414   Вызывает ClearAllInstanceBodies()
415   Вызывает CreateAllInstanceBodies()
419 Вызывает MarkRenderStateDirty()
```

<a id="sym-24924"></a>

## UPaperGroupedSpriteComponent::RebuildMaterialList

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperGroupedSpriteComponent.cpp, строка 422 · function

```
void UPaperGroupedSpriteComponent::RebuildMaterialList()
```

AST · строки 422–435

```
424 Объявляет — TArray<UMaterialInterface*> OldOverrides(OverrideMaterials);
425 Вызывает OverrideMaterials.Empty()
427 Перебор — for (FSpriteInstanceData& InstanceData : PerInstanceSpriteData)
429   Объявляет — const int32 OldMaterialIndex = InstanceData.MaterialIndex;
430   Объявляет — UMaterialInterface* OldOverride = OldOverrides.IsValidIndex(OldMaterialIndex) ? OldOverrides[OldMaterialIndex] : nullptr;
432   Объявляет — const int32 NewMaterialIndex = UpdateMaterialList(InstanceData.SourceSprite, OldOverride);
433   Записывает в InstanceData.MaterialIndex значение NewMaterialIndex
```

<a id="sym-24925"></a>

## UPaperGroupedSpriteComponent::UpdateMaterialList

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperGroupedSpriteComponent.cpp, строка 437 · function

```
int32 UPaperGroupedSpriteComponent::UpdateMaterialList(UPaperSprite * Sprite,UMaterialInterface * MaterialOverride)
```

AST · строки 437–455

```
439 Объявляет — int32 Result = INDEX_NONE;
441 Если (Sprite != nullptr)
443   Если (UMaterialInterface* SpriteMaterial = Sprite->GetMaterial(0))
445     Записывает в Result значение InstanceMaterials.AddUnique(SpriteMaterial)
448   Если (MaterialOverride != nullptr)
450     Вызывает SetMaterial(Result, MaterialOverride)
454 Возвращает Result
```

<a id="sym-24926"></a>

## UPaperGroupedSpriteComponent::GetUsedTextures

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperGroupedSpriteComponent.cpp, строка 457 · function

```
void UPaperGroupedSpriteComponent::GetUsedTextures(TArray<UTexture * > & OutTextures,EMaterialQualityLevel::Type QualityLevel)
```

AST · строки 457–483

```
460 Перебор — for (const FSpriteInstanceData& InstanceData : PerInstanceSpriteData)
462   Если (InstanceData.SourceSprite != nullptr)
464     Если (UTexture* BakedTexture = InstanceData.SourceSprite->GetBakedTexture())
466       Вызывает OutTextures.AddUnique(BakedTexture)
469     Объявляет — FAdditionalSpriteTextureArray AdditionalTextureList;
470     Вызывает InstanceData.SourceSprite->GetBakedAdditionalSourceTextures(/*out*/ AdditionalTextureList)
471     Перебор — for (UTexture* AdditionalTexture : AdditionalTextureList)
473       Если (AdditionalTexture != nullptr)
475         Вызывает OutTextures.AddUnique(AdditionalTexture)
482 Вызывает Super::GetUsedTextures(OutTextures, QualityLevel)
```

<a id="sym-24927"></a>

## UPaperGroupedSpriteComponent::GetMaterial

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperGroupedSpriteComponent.cpp, строка 485 · function

```
UMaterialInterface * UPaperGroupedSpriteComponent::GetMaterial(int32 MaterialIndex) const
```

AST · строки 485–501

```
487 Если (OverrideMaterials.IsValidIndex(MaterialIndex))
489   Если (UMaterialInterface* OverrideMaterial = OverrideMaterials[MaterialIndex])
491     Возвращает OverrideMaterial
495 Если (InstanceMaterials.IsValidIndex(MaterialIndex))
497   Возвращает InstanceMaterials[MaterialIndex]
500 Возвращает nullptr
```

<a id="sym-24928"></a>

## UPaperGroupedSpriteComponent::GetNumMaterials

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperGroupedSpriteComponent.cpp, строка 503 · function

```
int32 UPaperGroupedSpriteComponent::GetNumMaterials() const
```

AST · строки 503–506

```
505 Возвращает FMath::Max<int32>(OverrideMaterials.Num(), FMath::Max<int32>(InstanceMaterials.Num(), 1))
```

<a id="sym-24929"></a>

## UPaperGroupedSpriteComponent::DoCustomNavigableGeometryExport

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperGroupedSpriteComponent.cpp, строка 508 · function

```
bool UPaperGroupedSpriteComponent::DoCustomNavigableGeometryExport(FNavigableGeometryExport & GeomExport) const
```

AST · строки 508–526

```
510 Перебор — for (FBodyInstance* InstanceBody : InstanceBodies)
512   Если (InstanceBody != nullptr)
514     Если (UBodySetup* BodySetup = InstanceBody->GetBodySetup())
516       Вызывает GeomExport.ExportRigidBodySetup(*BodySetup, FTransform::Identity)
521   Вызывает GeomExport.SetNavDataPerInstanceTransformDelegate(FNavDataPerInstanceTransformDelegate::CreateUObject(this, &UPaperGroupedSpriteComponent::GetNavigationPerInstanceTransforms))
525 Возвращает false
```

<a id="sym-24930"></a>

## UPaperGroupedSpriteComponent::GetNavigationData

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperGroupedSpriteComponent.cpp, строка 528 · function

```
void UPaperGroupedSpriteComponent::GetNavigationData(FNavigationRelevantData & Data) const
```

AST · строки 528–532

```
531 Записывает в Data.NavDataPerInstanceTransformDelegate значение FNavDataPerInstanceTransformDelegate::CreateUObject(this, &UPaperGroupedSpriteComponent::GetNavigationPerInstanceTransforms)
```

<a id="sym-24931"></a>

## UPaperGroupedSpriteComponent::GetNavigationPerInstanceTransforms

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperGroupedSpriteComponent.cpp, строка 534 · function

```
void UPaperGroupedSpriteComponent::GetNavigationPerInstanceTransforms(const FBox & AreaBox,TArray<FTransform> & OutInstanceTransforms) const
```

AST · строки 534–546

```
536 Объявляет — const FTransform& ComponentTransform = GetComponentTransform();
537 Перебор — for (const FSpriteInstanceData& InstanceData : PerInstanceSpriteData)
540   Объявляет — const FTransform InstanceToComponent(InstanceData.Transform);
541   Если (!InstanceToComponent.GetScale3D().IsZero())
543     Вызывает OutInstanceTransforms.Add(InstanceToComponent * ComponentTransform)
```

<a id="sym-24932"></a>

## UPaperGroupedSpriteComponent::ContainsSprite

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperGroupedSpriteComponent.cpp, строка 548 · function

```
bool UPaperGroupedSpriteComponent::ContainsSprite(UPaperSprite * SpriteAsset) const
```

AST · строки 548–559

```
550 Перебор — for (const FSpriteInstanceData& InstanceData : PerInstanceSpriteData)
552   Если (InstanceData.SourceSprite == SpriteAsset)
554     Возвращает true
558 Возвращает false
```

<a id="sym-24933"></a>

## UPaperGroupedSpriteComponent::GetReferencedSpriteAssets

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperGroupedSpriteComponent.cpp, строка 561 · function

```
void UPaperGroupedSpriteComponent::GetReferencedSpriteAssets(TArray<UObject * > & InOutObjects) const
```

AST · строки 561–570

```
563 Перебор — for (const FSpriteInstanceData& InstanceData : PerInstanceSpriteData)
565   Если (InstanceData.SourceSprite != nullptr)
567     Вызывает InOutObjects.AddUnique(InstanceData.SourceSprite)
```

<a id="sym-24934"></a>

## UPaperGroupedSpriteComponent::SortInstancesAlongAxis

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperGroupedSpriteComponent.cpp, строка 572 · function

```
void UPaperGroupedSpriteComponent::SortInstancesAlongAxis(FVector WorldSpaceSortAxis)
```

AST · строки 572–610

```
574 Операция — struct FSortStruct { int32 OldIndex; float SortKey; FSortStruct(int32 InIndex, float InDepth) : OldIndex(InIndex) , SortKey(InDepth) { } }
587 Объявляет — const FTransform& ComponentTransform = GetComponentTransform();
588 Объявляет — TArray<FSortStruct> SortArray;
589 Вызывает SortArray.Empty(PerInstanceSpriteData.Num())
590 Цикл — for (int32 Index = 0; Index < PerInstanceSpriteData.Num(); ++Index)
592   Объявляет — const FVector InstanceWorldPos = ComponentTransform.TransformPosition(PerInstanceSpriteData[Index].Transform.GetOrigin());
593   Объявляет — const float SortKey = FVector::DotProduct(InstanceWorldPos, WorldSpaceSortAxis);
594   Вызывает SortArray.Emplace(Index, SortKey)
597 Вызывает SortArray.Sort([](const FSortStruct& LHS, const FSortStruct& RHS) { return LHS.SortKey > RHS.SortKey; })
600 Объявляет — TArray<FSpriteInstanceData> OldData(PerInstanceSpriteData);
601 Вызывает PerInstanceSpriteData.Reset()
603 Перебор — for (const FSortStruct& SortedItem : SortArray)
605   Вызывает PerInstanceSpriteData.Add(OldData[SortedItem.OldIndex])
609 Вызывает RebuildInstances()
```

<a id="sym-24935"></a>

## UPaperGroupedSpriteComponent::SortInstancesAlongAxis::FSortStruct::FSortStruct

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperGroupedSpriteComponent.cpp, строка 579 · function

```
UPaperGroupedSpriteComponent::SortInstancesAlongAxis::FSortStruct::FSortStruct(int32 InIndex,float InDepth)
```

AST · строки 579–583

```
580 Инициализирует — : OldIndex(InIndex) , SortKey(InDepth)
582 Пустое тело функции.
```

<a id="sym-24936"></a>

## UPaperGroupedSpriteComponent::SortInstancesAlongAxis::__anon9c2ef4480102

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperGroupedSpriteComponent.cpp, строка 597 · function

```
UPaperGroupedSpriteComponent::SortInstancesAlongAxis::__anon9c2ef4480102(const FSortStruct& LHS, const FSortStruct& RHS)
```

Лямбда AST · строки 597–597

```
597 Захват лямбды — []
597 Возвращает LHS.SortKey > RHS.SortKey
```

<a id="sym-24937"></a>

## FPaperSpriteTangents::SetTangentsFromPaperAxes

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperRenderSceneProxy.cpp, строка 25 · function

```
void FPaperSpriteTangents::SetTangentsFromPaperAxes()
```

AST · строки 25–31

```
27 Записывает в PackedNormalX значение PaperAxisX
28 Записывает в PackedNormalZ значение -PaperAxisZ
30 Записывает в PackedNormalZ.Vector.W значение GetBasisDeterminantSignByte(PaperAxisX, PaperAxisY, PaperAxisZ)
```

<a id="sym-24938"></a>

## FSpriteTextureOverrideRenderProxy::UE_EXPAND_IF_WITH_EDITOR

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperRenderSceneProxy.cpp, строка 45 · prototype

```
FSpriteTextureOverrideRenderProxy::UE_EXPAND_IF_WITH_EDITOR(const FPaperRenderSceneProxyTextureOverrideMap & TextureOverrideList)
```

[Одноимённые определения макроса](macros.md#macro-1940)

<a id="sym-24939"></a>

## FSpriteTextureOverrideRenderProxy::FSpriteTextureOverrideRenderProxy

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperRenderSceneProxy.cpp, строка 52 · function

```
FSpriteTextureOverrideRenderProxy::FSpriteTextureOverrideRenderProxy(const FMaterialRenderProxy * InParent,const UTexture * InBaseTexture,FAdditionalSpriteTextureArray InAdditionalTextures UE_EXPAND_IF_WITH_EDITOR (,const FPaperRenderSceneProxyTextureOverrideMap & InTextureOverrideList))
```

AST · строки 52–60

```
53 Инициализирует — : FMaterialRenderProxy(InParent ? InParent->GetMaterialName() : TEXT("FSpriteTextureOverrideRenderProxy")) , Parent(InParent) , BaseTexture(InBaseTexture) , AdditionalTextures(InAdditionalTextures) UE_EXPAND_IF_WITH_EDITOR(, TextureOverrideList(InTextureOverrideList)) , ParentMaterialSerialNumber(INDEX_NONE)
59 Пустое тело функции.
```

<a id="sym-24940"></a>

## FSpriteTextureOverrideRenderProxy::CheckValidity

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperRenderSceneProxy.cpp, строка 62 · function

```
bool FSpriteTextureOverrideRenderProxy::CheckValidity(FMaterialRenderProxy * InCurrentParent)
```

AST · строки 62–79

```
64 Если (InCurrentParent != Parent)
66   Записывает в Parent значение InCurrentParent
67   Записывает в ParentMaterialSerialNumber значение INDEX_NONE
70 Объявляет — bool bValid = true;
72 Если (ParentMaterialSerialNumber != Parent->GetExpressionCacheSerialNumber())
74   Записывает в bValid значение false
75   Записывает в ParentMaterialSerialNumber значение Parent->GetExpressionCacheSerialNumber()
78 Возвращает bValid
```

<a id="sym-24941"></a>

## FSpriteTextureOverrideRenderProxy::Reinitialize

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperRenderSceneProxy.cpp, строка 81 · function

```
void FSpriteTextureOverrideRenderProxy::Reinitialize(const FMaterialRenderProxy * InParent,const UTexture * InBaseTexture,FAdditionalSpriteTextureArray InAdditionalTextures)
```

AST · строки 81–90

```
83 Если ((InParent != Parent) || (InBaseTexture != BaseTexture) || (InAdditionalTextures != AdditionalTextures))
85   Записывает в Parent значение InParent
86   Записывает в BaseTexture значение InBaseTexture
87   Записывает в AdditionalTextures значение InAdditionalTextures
88   Записывает в ParentMaterialSerialNumber значение INDEX_NONE
```

<a id="sym-24942"></a>

## FSpriteTextureOverrideRenderProxy::InitPrimitiveResource

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperRenderSceneProxy.cpp, строка 93 · function

```
void FSpriteTextureOverrideRenderProxy::InitPrimitiveResource(FRHICommandListBase & RHICmdList)
```

AST · строки 93–95

```
94 Пустое тело функции.
```

<a id="sym-24943"></a>

## FSpriteTextureOverrideRenderProxy::ReleasePrimitiveResource

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperRenderSceneProxy.cpp, строка 96 · function

```
void FSpriteTextureOverrideRenderProxy::ReleasePrimitiveResource()
```

AST · строки 96–99

```
98 Операция — delete this
```

<a id="sym-24944"></a>

## FSpriteTextureOverrideRenderProxy::GetMaterialNoFallback

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperRenderSceneProxy.cpp, строка 102 · function

```
const FMaterial * FSpriteTextureOverrideRenderProxy::GetMaterialNoFallback(ERHIFeatureLevel::Type InFeatureLevel) const
```

Возвращает результат Parent->GetMaterialNoFallback с аргументами InFeatureLevel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–105

```
104 Возвращает Parent->GetMaterialNoFallback(InFeatureLevel)
```

<a id="sym-24945"></a>

## FSpriteTextureOverrideRenderProxy::GetFallback

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperRenderSceneProxy.cpp, строка 107 · function

```
const FMaterialRenderProxy * FSpriteTextureOverrideRenderProxy::GetFallback(ERHIFeatureLevel::Type InFeatureLevel) const
```

Возвращает результат Parent->GetFallback с аргументами InFeatureLevel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–110

```
109 Возвращает Parent->GetFallback(InFeatureLevel)
```

<a id="sym-24946"></a>

## FSpriteTextureOverrideRenderProxy::GetParameterValue

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperRenderSceneProxy.cpp, строка 112 · function

```
bool FSpriteTextureOverrideRenderProxy::GetParameterValue(EMaterialParameterType Type,const FHashedMaterialParameterInfo & ParameterInfo,FMaterialParameterValue & OutValue,const FMaterialRenderContext & Context) const
```

AST · строки 112–135

```
114 Если (Type == EMaterialParameterType::Texture)
116   Если (ParameterInfo.Name == TextureParameterName)
118     Записывает в OutValue значение ApplyEditorOverrides(BaseTexture)
119     Возвращает true
122   Цикл — for (int32 AdditionalSlotIndex = 0; AdditionalSlotIndex < AdditionalTextures.Num(); ++AdditionalSlotIndex)
124     Объявляет — FName AdditionalSlotName = AdditionalTextureParameterRootName;
125     Вызывает AdditionalSlotName.SetNumber(AdditionalSlotIndex + 1)
126     Если (ParameterInfo.Name == AdditionalSlotName)
128       Записывает в OutValue значение ApplyEditorOverrides(AdditionalTextures[AdditionalSlotIndex])
129       Возвращает true
134 Возвращает Parent->GetParameterValue(Type, ParameterInfo, OutValue, Context)
```

<a id="sym-24947"></a>

## FSpriteTextureOverrideRenderProxy::ApplyEditorOverrides

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperRenderSceneProxy.cpp, строка 138 · function

```
const UTexture * FSpriteTextureOverrideRenderProxy::ApplyEditorOverrides(const UTexture * InTexture) const
```

AST · строки 138–149

```
140 Если (TextureOverrideList.Num() > 0)
142   Если (const UTexture* const* OverridePtr = TextureOverrideList.Find(InTexture))
144     Возвращает *OverridePtr
148 Возвращает InTexture
```

<a id="sym-24948"></a>

## FSpriteTextureOverrideRenderProxy::ApplyEditorOverrides

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperRenderSceneProxy.cpp, строка 151 · function

```
const UTexture * FSpriteTextureOverrideRenderProxy::ApplyEditorOverrides(const UTexture * InTexture) const
```

AST · строки 151–154

```
153 Возвращает InTexture
```

<a id="sym-24949"></a>

## FPaperRenderSceneProxy::FPaperRenderSceneProxy

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperRenderSceneProxy.cpp, строка 167 · function

```
FPaperRenderSceneProxy::FPaperRenderSceneProxy(const UPrimitiveComponent * InComponent)
```

AST · строки 167–179

```
168 Инициализирует — : FPrimitiveSceneProxy(InComponent) , VertexFactory(InComponent->GetWorld()->GetFeatureLevel()) , Owner(InComponent->GetOwner()) , MyBodySetup(const_cast<UPrimitiveComponent*>(InComponent)->GetBodySetup()) , bCastShadow(InComponent->CastShadow) , CollisionResponse(InComponent->GetCollisionResponseToChannels())
175 Вызывает SetWireframeColor(FLinearColor::White)
177 Записывает в bDrawTwoSided значение CVarDrawSpritesAsTwoSided.GetValueOnAnyThread() != 0
178 Записывает в bSpritesUseVertexBufferPath значение CVarDrawSpritesUsingPrebuiltVertexBuffers.GetValueOnAnyThread() != 0
```

<a id="sym-24950"></a>

## FPaperRenderSceneProxy::~FPaperRenderSceneProxy

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperRenderSceneProxy.cpp, строка 181 · function

```
FPaperRenderSceneProxy::~FPaperRenderSceneProxy()
```

AST · строки 181–194

```
183 Перебор — for (FSpriteTextureOverrideRenderProxy* Proxy : MaterialTextureOverrideProxies)
185   Если (Proxy != nullptr)
187     Вызывает Proxy->ReleasePrimitiveResource()
190 Вызывает MaterialTextureOverrideProxies.Empty()
192 Вызывает VertexBuffer.ReleaseResource()
193 Вызывает VertexFactory.ReleaseResource()
```

<a id="sym-24951"></a>

## FPaperRenderSceneProxy::GetTypeHash

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperRenderSceneProxy.cpp, строка 196 · function

```
SIZE_T FPaperRenderSceneProxy::GetTypeHash() const
```

AST · строки 196–200

```
198 Объявляет — static size_t UniquePointer;
199 Возвращает reinterpret_cast<size_t>(&UniquePointer)
```

<a id="sym-24952"></a>

## FPaperRenderSceneProxy::DebugDrawBodySetup

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperRenderSceneProxy.cpp, строка 202 · function

```
void FPaperRenderSceneProxy::DebugDrawBodySetup(const FSceneView * View,int32 ViewIndex,FMeshElementCollector & Collector,UBodySetup * BodySetup,const FMatrix & GeomTransformMatrix,const FLinearColor & CollisionColor,bool bDrawSolid) const
```

AST · строки 202–232

```
204 Если (FMath::Abs(GeomTransformMatrix.Determinant()) < SMALL_NUMBER)
210 Иначе
212   Объявляет — FTransform GeomTransform(GeomTransformMatrix);
214   Если (bDrawSolid)
217     Объявляет — auto SolidMaterialInstance = new FColoredMaterialRenderProxy( GEngine->ShadedLevelColorationUnlitMaterial->GetRenderProxy(), GetWireframeColor() );
222     Вызывает Collector.RegisterOneFrameMaterialProxy(SolidMaterialInstance)
224     Вызывает BodySetup->AggGeom.GetAggGeom(GeomTransform, GetWireframeColor().ToFColor(true), SolidMaterialInstance, false, true, AlwaysHasVelocity(), ViewIndex, Collector)
226   Иначе
229     Вызывает BodySetup->AggGeom.GetAggGeom(GeomTransform, GetSelectionColor(CollisionColor, IsSelected(), IsHovered()).ToFColor(true), nullptr, ( Owner == nullptr ), false, AlwaysHasVelocity(), ViewIndex, Collector)
```

<a id="sym-24953"></a>

## FPaperRenderSceneProxy::RecreateCachedRenderData

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperRenderSceneProxy.cpp, строка 234 · function

```
void FPaperRenderSceneProxy::RecreateCachedRenderData(FRHICommandListBase & RHICmdList)
```

AST · строки 234–269

```
236 Объявляет — int32 BatchIndex = 0;
237 Перебор — for (FSpriteTextureOverrideRenderProxy* Proxy : MaterialTextureOverrideProxies)
239   Если ((Proxy != nullptr) && BatchedSections.IsValidIndex(BatchIndex))
241     Объявляет — const FSpriteRenderSection& Section = BatchedSections[BatchIndex];
242     Вызывает Proxy->Reinitialize(Section.Material->GetRenderProxy(), Section.BaseTexture, Section.AdditionalTextures)
244   Операция — ++BatchIndex
247 Если (bSpritesUseVertexBufferPath && (Vertices.Num() > 0))
249   Записывает в VertexBuffer.Vertices значение Vertices
252   Если (VertexBuffer.IsInitialized())
254     Объявляет — const bool bFactoryRequiresReInitialization = VertexBuffer.CommitRequiresBufferRecreation();
255     Вызывает VertexBuffer.CommitVertexData(RHICmdList)
258     Если (bFactoryRequiresReInitialization)
260       Вызывает VertexFactory.Init(RHICmdList, &VertexBuffer)
263   Иначе
265     Вызывает VertexBuffer.InitResource(RHICmdList)
266     Вызывает VertexFactory.Init(RHICmdList, &VertexBuffer)
```

<a id="sym-24954"></a>

## FPaperRenderSceneProxy::CreateRenderThreadResources

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperRenderSceneProxy.cpp, строка 271 · function

```
void FPaperRenderSceneProxy::CreateRenderThreadResources(FRHICommandListBase & RHICmdList)
```

AST · строки 271–281

```
273 Если (bSpritesUseVertexBufferPath && (Vertices.Num() > 0))
275   Записывает в VertexBuffer.Vertices значение Vertices
278   Вызывает VertexBuffer.InitResource(RHICmdList)
279   Вызывает VertexFactory.Init(RHICmdList, &VertexBuffer)
```

<a id="sym-24955"></a>

## FPaperRenderSceneProxy::DebugDrawCollision

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperRenderSceneProxy.cpp, строка 283 · function

```
void FPaperRenderSceneProxy::DebugDrawCollision(const FSceneView * View,int32 ViewIndex,FMeshElementCollector & Collector,bool bDrawSolid) const
```

AST · строки 283–290

```
285 Если (MyBodySetup != nullptr)
287   Объявляет — const FColor CollisionColor = FColor(157, 149, 223, 255);
288   Вызывает DebugDrawBodySetup(View, ViewIndex, Collector, MyBodySetup, GetLocalToWorld(), CollisionColor, bDrawSolid)
```

<a id="sym-24956"></a>

## FPaperRenderSceneProxy::GetDynamicMeshElements

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperRenderSceneProxy.cpp, строка 292 · function

```
void FPaperRenderSceneProxy::GetDynamicMeshElements(const TArray<const FSceneView * > & Views,const FSceneViewFamily & ViewFamily,uint32 VisibilityMap,FMeshElementCollector & Collector) const
```

AST · строки 292–343

```
294 Вызывает SCOPE_CYCLE_COUNTER(STAT_PaperRenderSceneProxy_GetDynamicMeshElements)
296 Объявляет — const FEngineShowFlags& EngineShowFlags = ViewFamily.EngineShowFlags;
298 Объявляет — bool bDrawSimpleCollision = false;
299 Объявляет — bool bDrawComplexCollision = false;
300 Объявляет — const bool bInCollisionView = IsCollisionView(EngineShowFlags, bDrawSimpleCollision, bDrawComplexCollision);
303 Обновляет bDrawSimpleCollision операцией |= с bDrawComplexCollision
306 Объявляет — const bool bDrawWireframeCollision = EngineShowFlags.Collision && IsCollisionEnabled();
308 Объявляет — const bool bDrawSprite = !bInCollisionView;
310 Если (bDrawSprite)
312   Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
314     Если (VisibilityMap & (1 << ViewIndex))
316       Объявляет — const FSceneView* View = Views[ViewIndex];
318       Вызывает GetDynamicMeshElementsForView(View, ViewIndex, Collector)
323 Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
325   Если (VisibilityMap & (1 << ViewIndex))
327     Если ((bDrawSimpleCollision || bDrawWireframeCollision) && AllowDebugViewmodes())
329       Объявляет — const FSceneView* View = Views[ViewIndex];
330       Объявляет — const bool bDrawSolid = !bDrawWireframeCollision;
331       Вызывает DebugDrawCollision(View, ViewIndex, Collector, bDrawSolid)
335     Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
336       Если (EngineShowFlags.Paper2DSprites)
338         Вызывает RenderBounds(Collector.GetPDI(ViewIndex), EngineShowFlags, GetBounds(), (Owner == nullptr) || IsSelected())
```

<a id="sym-24957"></a>

## FPaperRenderSceneProxy::GetDynamicMeshElementsForView

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperRenderSceneProxy.cpp, строка 345 · function

```
void FPaperRenderSceneProxy::GetDynamicMeshElementsForView(const FSceneView * View,int32 ViewIndex,FMeshElementCollector & Collector) const
```

AST · строки 345–355

```
347 Если (bSpritesUseVertexBufferPath)
349   Вызывает GetNewBatchMeshesPrebuilt(View, ViewIndex, Collector)
351 Иначе
353   Вызывает GetNewBatchMeshes(View, ViewIndex, Collector)
```

<a id="sym-24958"></a>

## FPaperRenderSceneProxy::GetNewBatchMeshes

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperRenderSceneProxy.cpp, строка 357 · function

```
void FPaperRenderSceneProxy::GetNewBatchMeshes(const FSceneView * View,int32 ViewIndex,FMeshElementCollector & Collector) const
```

AST · строки 357–425

```
359 Если (BatchedSections.Num() == 0)
361   Завершает вызов без значения
364 Вызывает SCOPE_CYCLE_COUNTER(STAT_PaperRender_GetNewBatchMeshes)
366 Объявляет — const uint8 DPG = GetDepthPriorityGroup(View);
367 Объявляет — const bool bIsWireframeView = View->Family->EngineShowFlags.Wireframe;
369 Объявляет — int32 SectionIndex = 0;
370 Если (Vertices.Num())
372   Объявляет — FDynamicMeshBuilder DynamicMeshBuilder(View->GetFeatureLevel());
373   Вызывает DynamicMeshBuilder.AddVertices(Vertices)
374   Вызывает DynamicMeshBuilder.ReserveTriangles(Vertices.Num() / 3)
375   Цикл — for (int32 i = 0; i < Vertices.Num(); i += 3)
377     Вызывает DynamicMeshBuilder.AddTriangle(i, i + 1, i + 2)
380   Перебор — for (const FSpriteRenderSection& Batch : BatchedSections)
382     Если (Batch.IsValid())
384       Объявляет — FMaterialRenderProxy* ParentMaterialProxy = Batch.Material->GetRenderProxy();
386       Объявляет — FDynamicMeshBuilderSettings Settings;
387       Записывает в Settings.bCanApplyViewModeOverrides значение true
388       Записывает в Settings.bUseWireframeSelectionColoring значение IsSelected()
391       Если (bIsWireframeView)
393         Объявляет — const FLinearColor EffectiveWireframeColor = IsOpaqueBlendMode(*Batch.Material) ? GetWireframeColor() : FLinearColor::Green;
395         Объявляет — auto WireframeMaterialInstance = new FColoredMaterialRenderProxy( GEngine->WireframeMaterial->GetRenderProxy(), GetSelectionColor(EffectiveWireframeColor, IsSelected(), IsHovered(), false) );
400         Вызывает Collector.RegisterOneFrameMaterialProxy(WireframeMaterialInstance)
402         Записывает в ParentMaterialProxy значение WireframeMaterialInstance
404         Записывает в Settings.bWireframe значение true
406         Записывает в Settings.bCanApplyViewModeOverrides значение false
410       Объявляет — FSpriteTextureOverrideRenderProxy* SectionMaterialProxy = GetCachedMaterialProxyForSection(Collector, SectionIndex, ParentMaterialProxy);
412       Записывает в Settings.CastShadow значение bCastShadow
413       Записывает в Settings.bDisableBackfaceCulling значение bDrawTwoSided
414       Записывает в Settings.bIsFirstPerson значение IsFirstPerson()
416       Объявляет — FDynamicMeshDrawOffset DrawOffset;
417       Записывает в DrawOffset.FirstIndex значение Batch.VertexOffset
418       Записывает в DrawOffset.NumPrimitives значение Batch.NumVertices / 3
419       Вызывает DynamicMeshBuilder.GetMesh(GetLocalToWorld(), SectionMaterialProxy, DPG, Settings, &DrawOffset, ViewIndex, Collector)
422     Операция — ++SectionIndex
```

<a id="sym-24959"></a>

## FPaperRenderSceneProxy::GetNewBatchMeshesPrebuilt

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperRenderSceneProxy.cpp, строка 427 · function

```
void FPaperRenderSceneProxy::GetNewBatchMeshesPrebuilt(const FSceneView * View,int32 ViewIndex,FMeshElementCollector & Collector) const
```

AST · строки 427–463

```
429 Объявляет — const uint8 DPG = GetDepthPriorityGroup(View);
430 Объявляет — const bool bIsWireframeView = View->Family->EngineShowFlags.Wireframe;
433 Цикл — for (int32 SectionIndex = 0; SectionIndex < BatchedSections.Num(); SectionIndex++)
435   Объявляет — FMeshBatch& Batch = Collector.AllocateMesh();
437   Если (GetMeshElement(Collector, SectionIndex, DPG, IsSelected(), Batch))
440     Если (bIsWireframeView)
442       Объявляет — const FSpriteRenderSection& Section = BatchedSections[SectionIndex];
443       Объявляет — const FLinearColor EffectiveWireframeColor = IsOpaqueBlendMode(*Section.Material) ? GetWireframeColor() : FLinearColor::Green;
445       Объявляет — auto WireframeMaterialInstance = new FColoredMaterialRenderProxy( GEngine->WireframeMaterial->GetRenderProxy(), GetSelectionColor(EffectiveWireframeColor, IsSelected(), IsHovered(), false) );
450       Вызывает Collector.RegisterOneFrameMaterialProxy(WireframeMaterialInstance)
453       Записывает в Batch.bCanApplyViewModeOverrides значение false
454       Записывает в Batch.bWireframe значение true
457       Записывает в Batch.MaterialRenderProxy значение WireframeMaterialInstance
460     Вызывает Collector.AddMesh(ViewIndex, Batch)
```

<a id="sym-24960"></a>

## FPaperRenderSceneProxy::GetMeshElement

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperRenderSceneProxy.cpp, строка 465 · function

```
bool FPaperRenderSceneProxy::GetMeshElement(FMeshElementCollector & Collector,int32 SectionIndex,uint8 DepthPriorityGroup,bool bIsSelected,FMeshBatch & OutMeshBatch) const
```

AST · строки 465–503

```
467 Вызывает check(bSpritesUseVertexBufferPath)
468 Вызывает check(SectionIndex < BatchedSections.Num())
470 Объявляет — const FSpriteRenderSection& Section = BatchedSections[SectionIndex];
471 Если (Section.IsValid())
473   Вызывает checkSlow(VertexBuffer.IsInitialized() && VertexFactory.IsInitialized())
475   Записывает в OutMeshBatch.bCanApplyViewModeOverrides значение true
476   Записывает в OutMeshBatch.bUseWireframeSelectionColoring значение bIsSelected
478   Записывает в OutMeshBatch.LODIndex значение 0
479   Записывает в OutMeshBatch.VertexFactory значение &VertexFactory
480   Записывает в OutMeshBatch.LCI значение nullptr
481   Записывает в OutMeshBatch.ReverseCulling значение IsLocalToWorldDeterminantNegative() ? true : false
482   Записывает в OutMeshBatch.CastShadow значение bCastShadow
483   Записывает в OutMeshBatch.DepthPriorityGroup значение DepthPriorityGroup
484   Записывает в OutMeshBatch.Type значение PT_TriangleList
485   Записывает в OutMeshBatch.bDisableBackfaceCulling значение bDrawTwoSided
486   Записывает в OutMeshBatch.MaterialRenderProxy значение GetCachedMaterialProxyForSection(Collector, SectionIndex, Section.Material->GetRenderProxy())
489   Объявляет — FMeshBatchElement& BatchElement = OutMeshBatch.Elements[0];
490   Записывает в BatchElement.IndexBuffer значение VertexBuffer.GetIndexPtr()
491   Записывает в BatchElement.FirstIndex значение Section.VertexOffset
492   Записывает в BatchElement.MinVertexIndex значение Section.VertexOffset
493   Записывает в BatchElement.MaxVertexIndex значение Section.VertexOffset + Section.NumVertices
494   Записывает в BatchElement.NumPrimitives значение Section.NumVertices / 3
495   Записывает в BatchElement.VertexFactoryUserData значение VertexFactory.GetUniformBuffer()
497   Возвращает true
499 Иначе
501   Возвращает false
```

<a id="sym-24961"></a>

## FPaperRenderSceneProxy::GetViewRelevance

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperRenderSceneProxy.cpp, строка 505 · function

```
FPrimitiveViewRelevance FPaperRenderSceneProxy::GetViewRelevance(const FSceneView * View) const
```

AST с фрагментами · строки 505–546

```
507 Объявляет — const FEngineShowFlags& EngineShowFlags = View->Family->EngineShowFlags;
509 Вызывает checkSlow(IsInParallelRenderingThread())
511 Объявляет — FPrimitiveViewRelevance Result;
512 Записывает в Result.bDrawRelevance значение IsShown(View) && EngineShowFlags.Paper2DSprites
513 Записывает в Result.bRenderCustomDepth значение ShouldRenderCustomDepth()
514 Записывает в Result.bRenderInMainPass значение ShouldRenderInMainPass()
515 Записывает в Result.bUsesLightingChannels значение GetLightingChannelMask() != GetDefaultLightingChannelMask()
516 Записывает в Result.bShadowRelevance значение IsShadowCast(View)
517 Записывает в Result.bTranslucentSelfShadow значение bCastVolumetricTranslucentShadow
519 Вызывает MaterialRelevance.SetPrimitiveViewRelevance(Result)
521 Операция — #undef SUPPORT_EXTRA_RENDERING
522 Операция — #define SUPPORT_EXTRA_RENDERING !(UE_BUILD_SHIPPING || UE_BUILD_TEST) || WITH_EDITOR
525 Ветка препроцессора — #if SUPPORT_EXTRA_RENDERING
526   Объявляет — bool bDrawSimpleCollision = false;
527   Объявляет — bool bDrawComplexCollision = false;
528   Объявляет — const bool bInCollisionView = IsCollisionView(EngineShowFlags, bDrawSimpleCollision, bDrawComplexCollision);
531 Записывает в Result.bStaticRelevance значение false
532 Записывает в Result.bDynamicRelevance значение true
534 Если (!EngineShowFlags.Materials #if SUPPORT_EXTRA_RENDERING || bInCollisionView #endif )
540   Записывает в Result.bOpaque значение true
543 Записывает в Result.bVelocityRelevance значение DrawsVelocity() && Result.bOpaque && Result.bRenderInMainPass
545 Возвращает Result
```

<a id="sym-24962"></a>

## FPaperRenderSceneProxy::GetMemoryFootprint

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperRenderSceneProxy.cpp, строка 548 · function

```
uint32 FPaperRenderSceneProxy::GetMemoryFootprint() const
```

AST · строки 548–551

```
550 Возвращает sizeof(*this) + GetAllocatedSize()
```

<a id="sym-24963"></a>

## FPaperRenderSceneProxy::CanBeOccluded

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperRenderSceneProxy.cpp, строка 553 · function

```
bool FPaperRenderSceneProxy::CanBeOccluded() const
```

Возвращает результат применения оператора ! к MaterialRelevance.bDisableDepthTest.

AST · строки 553–556

```
555 Возвращает !MaterialRelevance.bDisableDepthTest
```

<a id="sym-24964"></a>

## FPaperRenderSceneProxy::IsUsingDistanceCullFade

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperRenderSceneProxy.cpp, строка 558 · function

```
bool FPaperRenderSceneProxy::IsUsingDistanceCullFade() const
```

AST · строки 558–561

```
560 Возвращает MaterialRelevance.bUsesDistanceCullFade
```

<a id="sym-24965"></a>

## FPaperRenderSceneProxy::SetBodySetup_RenderThread

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperRenderSceneProxy.cpp, строка 563 · function

```
void FPaperRenderSceneProxy::SetBodySetup_RenderThread(UBodySetup * NewSetup)
```

Выполняет присваивание MyBodySetup из NewSetup. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 563–566

```
565 Записывает в MyBodySetup значение NewSetup
```

<a id="sym-24966"></a>

## FPaperRenderSceneProxy::IsCollisionView

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperRenderSceneProxy.cpp, строка 568 · function

```
bool FPaperRenderSceneProxy::IsCollisionView(const FEngineShowFlags & EngineShowFlags,bool & bDrawSimpleCollision,bool & bDrawComplexCollision) const
```

AST · строки 568–589

```
570 Записывает в bDrawSimpleCollision значение false
571 Записывает в bDrawComplexCollision значение false
574 Объявляет — const bool bInCollisionView = EngineShowFlags.CollisionVisibility || EngineShowFlags.CollisionPawn;
575 Если (bInCollisionView && IsCollisionEnabled())
578   Объявляет — bool bHasResponse = EngineShowFlags.CollisionPawn && (CollisionResponse.GetResponse(ECC_Pawn) != ECR_Ignore);
579   Обновляет bHasResponse операцией |= с EngineShowFlags.CollisionVisibility && (CollisionResponse.GetResponse(ECC_Visibility) != ECR_Ignore)
581   Если (bHasResponse)
583     Записывает в bDrawComplexCollision значение EngineShowFlags.CollisionVisibility
584     Записывает в bDrawSimpleCollision значение EngineShowFlags.CollisionPawn
588 Возвращает bInCollisionView
```

<a id="sym-24967"></a>

## FPaperRenderSceneProxy::SetTransientTextureOverride_RenderThread

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperRenderSceneProxy.cpp, строка 592 · function

```
void FPaperRenderSceneProxy::SetTransientTextureOverride_RenderThread(const UTexture * InTextureToModifyOverrideFor,UTexture * InOverrideTexture)
```

AST · строки 592–602

```
594 Если (InOverrideTexture != nullptr)
596   Записывает в TextureOverrideList.FindOrAdd(InTextureToModifyOverrideFor) значение InOverrideTexture
598 Иначе
600   Вызывает TextureOverrideList.Remove(InTextureToModifyOverrideFor)
```

<a id="sym-24968"></a>

## FPaperRenderSceneProxy::GetCachedMaterialProxyForSection

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperRenderSceneProxy.cpp, строка 605 · function

```
FSpriteTextureOverrideRenderProxy * FPaperRenderSceneProxy::GetCachedMaterialProxyForSection(FMeshElementCollector & Collector,int32 SectionIndex,FMaterialRenderProxy * ParentMaterialProxy) const
```

AST с фрагментами · строки 605–627

```
607 Объявляет — UE::TScopeLock Lock(MaterialTextureOverrideProxiesMutex);
609 Если (MaterialTextureOverrideProxies.Num() < BatchedSections.Num())
611   Вызывает MaterialTextureOverrideProxies.AddDefaulted(BatchedSections.Num() - MaterialTextureOverrideProxies.Num())
614 Объявляет — FSpriteTextureOverrideRenderProxy*& Result = MaterialTextureOverrideProxies[SectionIndex];
615 Если (Result == nullptr)
617   Объявляет — const FSpriteRenderSection& Section = BatchedSections[SectionIndex];
618   Записывает в Result значение new FSpriteTextureOverrideRenderProxy(ParentMaterialProxy, Section.BaseTexture, Section.AdditionalTextures UE_EXPAND_IF_WITH_EDITOR(, TextureOverrideList))
621 Если (!Result->CheckValidity(ParentMaterialProxy))
623   Вызывает Collector.CacheUniformExpressions(Result, /** bRecreateUniformBuffer */ true)
626 Возвращает Result
```

<a id="sym-24969"></a>

## FPaperRenderSceneProxy_SpriteBase::FPaperRenderSceneProxy_SpriteBase

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperRenderSceneProxy.cpp, строка 632 · function

```
FPaperRenderSceneProxy_SpriteBase::FPaperRenderSceneProxy_SpriteBase(const UMeshComponent * InComponent)
```

AST · строки 632–648

```
633 Инициализирует — : FPaperRenderSceneProxy(InComponent)
635 Записывает в Material значение InComponent->GetMaterial(0)
636 Если (Material == nullptr)
638   Записывает в Material значение UMaterial::GetDefaultMaterial(MD_Surface)
641 Записывает в AlternateMaterial значение InComponent->GetMaterial(1)
642 Если (AlternateMaterial == nullptr)
644   Записывает в AlternateMaterial значение UMaterial::GetDefaultMaterial(MD_Surface)
647 Записывает в MaterialRelevance значение InComponent->GetMaterialRelevance(GetScene().GetShaderPlatform())
```

<a id="sym-24970"></a>

## FPaperRenderSceneProxy_SpriteBase::SetSprite_RenderThread

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperRenderSceneProxy.cpp, строка 650 · function

```
void FPaperRenderSceneProxy_SpriteBase::SetSprite_RenderThread(const FSpriteDrawCallRecord & NewDynamicData,int32 SplitIndex)
```

AST · строки 650–678

```
652 Вызывает SCOPE_CYCLE_COUNTER(STAT_PaperRender_SetSpriteRT)
654 Вызывает BatchedSections.Reset()
655 Вызывает Vertices.Reset()
657 Если (SplitIndex != INDEX_NONE)
659   Вызывает BatchedSections.AddDefaulted()
660   Вызывает BatchedSections.AddDefaulted()
662   Объявляет — FSpriteRenderSection& Section = BatchedSections[0];
663   Записывает в Section.Material значение Material
664   Вызывает Section.AddVerticesFromDrawCallRecord(NewDynamicData, 0, SplitIndex, Vertices)
666   Объявляет — FSpriteRenderSection& AlternateSection = BatchedSections[1];
667   Записывает в AlternateSection.Material значение AlternateMaterial
668   Вызывает AlternateSection.AddVerticesFromDrawCallRecord(NewDynamicData, SplitIndex, NewDynamicData.RenderVerts.Num() - SplitIndex, Vertices)
670 Иначе
672   Объявляет — FSpriteRenderSection& Section = BatchedSections[BatchedSections.AddDefaulted()];
673   Записывает в Section.Material значение Material
674   Вызывает Section.AddVerticesFromDrawCallRecord(NewDynamicData, 0, NewDynamicData.RenderVerts.Num(), Vertices)
677 Вызывает RecreateCachedRenderData(FRHICommandListImmediate::Get())
```

<a id="sym-24971"></a>

## FPaperSpriteTangents::SetTangentsFromPaperAxes

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperRenderSceneProxy.h, строка 35 · prototype

```
UE_API void FPaperSpriteTangents::SetTangentsFromPaperAxes()
```

[Разбор связанной реализации](symbols-0025.md#sym-24937)

<a id="sym-24972"></a>

## FSpriteRenderSection::FSpriteRenderSection

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperRenderSceneProxy.h, строка 53 · function

```
FSpriteRenderSection::FSpriteRenderSection()
```

AST · строки 53–59

```
54 Инициализирует — : Material(nullptr) , BaseTexture(nullptr) , VertexOffset(INDEX_NONE) , NumVertices(0)
58 Пустое тело функции.
```

<a id="sym-24973"></a>

## FSpriteRenderSection::GetBaseTextureResource

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperRenderSceneProxy.h, строка 61 · function

```
class:FTexture * FSpriteRenderSection::GetBaseTextureResource() const
```

AST · строки 61–64

```
63 Возвращает (BaseTexture != nullptr) ? BaseTexture->GetResource() : nullptr
```

<a id="sym-24974"></a>

## FSpriteRenderSection::IsValid

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperRenderSceneProxy.h, строка 66 · function

```
bool FSpriteRenderSection::IsValid() const
```

AST · строки 66–69

```
68 Возвращает (Material != nullptr) && (NumVertices > 0) && (GetBaseTextureResource() != nullptr)
```

<a id="sym-24975"></a>

## FSpriteRenderSection::AddVerticesFromDrawCallRecord

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperRenderSceneProxy.h, строка 72 · function

```
void FSpriteRenderSection::AddVerticesFromDrawCallRecord(const FSpriteDrawCallRecord & Record,int32 StartIndexWithinRecord,int32 NumVertsToCopy,TArray<FDynamicMeshVertex,VerticesArrayAllocator> & Vertices)
```

AST · строки 72–100

```
74 Если (NumVertices == 0)
76   Записывает в VertexOffset значение Vertices.Num()
77   Записывает в BaseTexture значение Record.BaseTexture
78   Записывает в AdditionalTextures значение Record.AdditionalTextures
80 Иначе
82   Вызывает checkSlow((VertexOffset + NumVertices) == Vertices.Num())
83   Вызывает checkSlow(BaseTexture == Record.BaseTexture)
87 Обновляет NumVertices операцией += с NumVertsToCopy
88 Вызывает Vertices.Reserve(Vertices.Num() + NumVertsToCopy)
90 Объявляет — const FColor VertColor(Record.Color);
91 Цикл — for (int32 VertexIndex = StartIndexWithinRecord; VertexIndex < StartIndexWithinRecord + NumVertsToCopy; ++VertexIndex)
93   Объявляет — const FVector4& SourceVert = Record.RenderVerts[VertexIndex];
95   Объявляет — const FVector Pos((PaperAxisX * SourceVert.X) + (PaperAxisY * SourceVert.Y) + Record.Destination);
96   Объявляет — const FVector2f UV(SourceVert.Z, SourceVert.W);
98   Вызывает Vertices.Emplace((FVector3f)Pos, FPaperSpriteTangents::PackedNormalX.ToFVector3f(), FPaperSpriteTangents::PackedNormalZ.ToFVector3f(), UV, VertColor)
```

<a id="sym-24976"></a>

## FSpriteRenderSection::AddVertex

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperRenderSceneProxy.h, строка 103 · function

```
void FSpriteRenderSection::AddVertex(float X,float Y,float U,float V,const FVector & Origin,const FColor & Color,TArray<FDynamicMeshVertex,VerticesArrayAllocator> & Vertices)
```

AST · строки 103–109

```
105 Объявляет — const FVector Pos((PaperAxisX * X) + (PaperAxisY * Y) + Origin);
107 Вызывает Vertices.Emplace(FVector3f(Pos), FPaperSpriteTangents::PackedNormalX.ToFVector3f(), FPaperSpriteTangents::PackedNormalZ.ToFVector3f(), FVector2f(U, V), Color)
108 Операция — ++NumVertices
```

<a id="sym-24977"></a>

## FSpriteRenderSection::AddVertex

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperRenderSceneProxy.h, строка 112 · function

```
void FSpriteRenderSection::AddVertex(float X,float Y,float U,float V,const FVector & Origin,const FColor & Color,const FPackedNormal & TangentX,const FPackedNormal & TangentZ,TArray<FDynamicMeshVertex,VerticesArrayAllocator> & Vertices)
```

AST · строки 112–118

```
114 Объявляет — const FVector Pos((PaperAxisX * X) + (PaperAxisY * Y) + Origin);
116 Вызывает Vertices.Emplace(FVector3f(Pos), TangentX.ToFVector3f(), TangentZ.ToFVector3f(), FVector2f(U, V), Color)
117 Операция — ++NumVertices
```

<a id="sym-24978"></a>

## FPaperRenderSceneProxy::GetTypeHash

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperRenderSceneProxy.h, строка 127 · prototype

```
UE_API SIZE_T FPaperRenderSceneProxy::GetTypeHash() const
```

[Разбор связанной реализации](symbols-0025.md#sym-24951)

<a id="sym-24979"></a>

## FPaperRenderSceneProxy::FPaperRenderSceneProxy

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperRenderSceneProxy.h, строка 129 · prototype

```
UE_API FPaperRenderSceneProxy::FPaperRenderSceneProxy(const UPrimitiveComponent * InComponent)
```

[Разбор связанной реализации](symbols-0025.md#sym-24949)

<a id="sym-24980"></a>

## FPaperRenderSceneProxy::~FPaperRenderSceneProxy

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperRenderSceneProxy.h, строка 130 · prototype

```
UE_API FPaperRenderSceneProxy::~FPaperRenderSceneProxy()
```

[Разбор связанной реализации](symbols-0025.md#sym-24950)

<a id="sym-24981"></a>

## FPaperRenderSceneProxy::GetDynamicMeshElements

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperRenderSceneProxy.h, строка 133 · prototype

```
UE_API void FPaperRenderSceneProxy::GetDynamicMeshElements(const TArray<const FSceneView * > & Views,const FSceneViewFamily & ViewFamily,uint32 VisibilityMap,FMeshElementCollector & Collector) const
```

[Разбор связанной реализации](symbols-0025.md#sym-24956)

Комментарий исходника

```
FPrimitiveSceneProxy interface.
```

<a id="sym-24982"></a>

## FPaperRenderSceneProxy::GetViewRelevance

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperRenderSceneProxy.h, строка 134 · prototype

```
UE_API FPrimitiveViewRelevance FPaperRenderSceneProxy::GetViewRelevance(const FSceneView * View) const
```

[Разбор связанной реализации](symbols-0025.md#sym-24961)

<a id="sym-24983"></a>

## FPaperRenderSceneProxy::GetMemoryFootprint

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperRenderSceneProxy.h, строка 135 · prototype

```
UE_API uint32 FPaperRenderSceneProxy::GetMemoryFootprint() const
```

[Разбор связанной реализации](symbols-0025.md#sym-24962)

<a id="sym-24984"></a>

## FPaperRenderSceneProxy::CanBeOccluded

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperRenderSceneProxy.h, строка 136 · prototype

```
UE_API bool FPaperRenderSceneProxy::CanBeOccluded() const
```

[Разбор связанной реализации](symbols-0025.md#sym-24963)

<a id="sym-24985"></a>

## FPaperRenderSceneProxy::IsUsingDistanceCullFade

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperRenderSceneProxy.h, строка 137 · prototype

```
UE_API bool FPaperRenderSceneProxy::IsUsingDistanceCullFade() const
```

[Разбор связанной реализации](symbols-0025.md#sym-24964)

<a id="sym-24986"></a>

## FPaperRenderSceneProxy::CreateRenderThreadResources

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperRenderSceneProxy.h, строка 138 · prototype

```
UE_API void FPaperRenderSceneProxy::CreateRenderThreadResources(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-0025.md#sym-24954)

<a id="sym-24987"></a>

## FPaperRenderSceneProxy::SetBodySetup_RenderThread

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperRenderSceneProxy.h, строка 141 · prototype

```
UE_API void FPaperRenderSceneProxy::SetBodySetup_RenderThread(UBodySetup * NewSetup)
```

[Разбор связанной реализации](symbols-0025.md#sym-24965)

<a id="sym-24988"></a>

## FPaperRenderSceneProxy::SetTransientTextureOverride_RenderThread

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperRenderSceneProxy.h, строка 144 · prototype

```
UE_API void FPaperRenderSceneProxy::SetTransientTextureOverride_RenderThread(const UTexture * InTextureToModifyOverrideFor,UTexture * InOverrideTexture)
```

[Разбор связанной реализации](symbols-0025.md#sym-24967)

<a id="sym-24989"></a>

## FPaperRenderSceneProxy::GetDynamicMeshElementsForView

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperRenderSceneProxy.h, строка 148 · prototype

```
UE_API void FPaperRenderSceneProxy::GetDynamicMeshElementsForView(const FSceneView * View,int32 ViewIndex,FMeshElementCollector & Collector) const
```

[Разбор связанной реализации](symbols-0025.md#sym-24957)

<a id="sym-24990"></a>

## FPaperRenderSceneProxy::GetMeshElement

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperRenderSceneProxy.h, строка 150 · prototype

```
UE_API bool FPaperRenderSceneProxy::GetMeshElement(FMeshElementCollector & Collector,int32 SectionIndex,uint8 DepthPriorityGroup,bool bIsSelected,FMeshBatch & OutMeshBatch) const
```

[Разбор связанной реализации](symbols-0025.md#sym-24960)

<a id="sym-24991"></a>

## FPaperRenderSceneProxy::GetNewBatchMeshes

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperRenderSceneProxy.h, строка 152 · prototype

```
UE_API void FPaperRenderSceneProxy::GetNewBatchMeshes(const FSceneView * View,int32 ViewIndex,FMeshElementCollector & Collector) const
```

[Разбор связанной реализации](symbols-0025.md#sym-24958)

<a id="sym-24992"></a>

## FPaperRenderSceneProxy::GetNewBatchMeshesPrebuilt

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperRenderSceneProxy.h, строка 153 · prototype

```
UE_API void FPaperRenderSceneProxy::GetNewBatchMeshesPrebuilt(const FSceneView * View,int32 ViewIndex,FMeshElementCollector & Collector) const
```

[Разбор связанной реализации](symbols-0025.md#sym-24959)

<a id="sym-24993"></a>

## FPaperRenderSceneProxy::IsCollisionView

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperRenderSceneProxy.h, строка 155 · prototype

```
UE_API bool FPaperRenderSceneProxy::IsCollisionView(const FEngineShowFlags & EngineShowFlags,bool & bDrawSimpleCollision,bool & bDrawComplexCollision) const
```

[Разбор связанной реализации](symbols-0025.md#sym-24966)

<a id="sym-24994"></a>

## FPaperRenderSceneProxy::DebugDrawCollision

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperRenderSceneProxy.h, строка 157 · prototype

```
UE_API void FPaperRenderSceneProxy::DebugDrawCollision(const FSceneView * View,int32 ViewIndex,FMeshElementCollector & Collector,bool bDrawSolid) const
```

[Разбор связанной реализации](symbols-0025.md#sym-24955)

<a id="sym-24995"></a>

## FPaperRenderSceneProxy::DebugDrawBodySetup

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperRenderSceneProxy.h, строка 158 · prototype

```
UE_API void FPaperRenderSceneProxy::DebugDrawBodySetup(const FSceneView * View,int32 ViewIndex,FMeshElementCollector & Collector,UBodySetup * BodySetup,const FMatrix & GeomTransform,const FLinearColor & CollisionColor,bool bDrawSolid) const
```

[Разбор связанной реализации](symbols-0025.md#sym-24952)

<a id="sym-24996"></a>

## FPaperRenderSceneProxy::RecreateCachedRenderData

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperRenderSceneProxy.h, строка 161 · prototype

```
UE_API void FPaperRenderSceneProxy::RecreateCachedRenderData(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-0025.md#sym-24953)

Комментарий исходника

```
Call this if you modify BatchedSections or Vertices after the proxy has already been created
```

<a id="sym-24997"></a>

## FPaperRenderSceneProxy::GetCachedMaterialProxyForSection

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperRenderSceneProxy.h, строка 163 · prototype

```
UE_API FSpriteTextureOverrideRenderProxy * FPaperRenderSceneProxy::GetCachedMaterialProxyForSection(FMeshElementCollector & Collector,int32 SectionIndex,FMaterialRenderProxy * ParentMaterialProxy) const
```

[Разбор связанной реализации](symbols-0025.md#sym-24968)

<a id="sym-24998"></a>

## FPaperRenderSceneProxy::UE_EXPAND_IF_WITH_EDITOR

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperRenderSceneProxy.h, строка 190 · prototype

```
FPaperRenderSceneProxy::UE_EXPAND_IF_WITH_EDITOR(FPaperRenderSceneProxyTextureOverrideMap TextureOverrideList)
```

[Одноимённые определения макроса](macros.md#macro-1940)

Комментарий исходника

```
The texture override list
```

<a id="sym-24999"></a>

## FPaperRenderSceneProxy_SpriteBase::FPaperRenderSceneProxy_SpriteBase

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperRenderSceneProxy.h, строка 199 · prototype

```
FPaperRenderSceneProxy_SpriteBase::FPaperRenderSceneProxy_SpriteBase(const UMeshComponent * InComponent)
```

[Разбор связанной реализации](symbols-0025.md#sym-24969)

<a id="sym-25000"></a>

## FPaperRenderSceneProxy_SpriteBase::SetSprite_RenderThread

Plugins/2D/Paper2D/Source/Paper2D/Private/PaperRenderSceneProxy.h, строка 201 · prototype

```
void FPaperRenderSceneProxy_SpriteBase::SetSprite_RenderThread(const FSpriteDrawCallRecord & NewDynamicData,int32 SplitIndex)
```

[Разбор связанной реализации](symbols-0025.md#sym-24970)

