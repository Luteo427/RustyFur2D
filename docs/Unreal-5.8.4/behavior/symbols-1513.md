# Записи 1512001–1513000

[По модулям](README.md) · [Предыдущий том](symbols-1512.md) · [Следующий том](symbols-1514.md)

<a id="sym-1512001"></a>

## FPreLoadScreenBase::OnStop

Source/Runtime/PreLoadScreen/Public/PreLoadScreenBase.h, строка 18 · function

```
void FPreLoadScreenBase::OnStop()
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-1512002"></a>

## FPreLoadScreenBase::OnPlay

Source/Runtime/PreLoadScreen/Public/PreLoadScreenBase.h, строка 21 · function

```
void FPreLoadScreenBase::OnPlay(TWeakPtr<SWindow> TargetWindow)
```

Выполняет присваивание OwningWindow из TargetWindow. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 21–21

```
21 Записывает в OwningWindow значение TargetWindow
```

<a id="sym-1512003"></a>

## FPreLoadScreenBase::GetAddedTickDelay

Source/Runtime/PreLoadScreen/Public/PreLoadScreenBase.h, строка 24 · function

```
float FPreLoadScreenBase::GetAddedTickDelay()
```

AST · строки 24–24

```
24 Возвращает 0.00f
```

<a id="sym-1512004"></a>

## FPreLoadScreenBase::Init

Source/Runtime/PreLoadScreen/Public/PreLoadScreenBase.h, строка 26 · function

```
void FPreLoadScreenBase::Init()
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-1512005"></a>

## FPreLoadScreenBase::GetWidget

Source/Runtime/PreLoadScreen/Public/PreLoadScreenBase.h, строка 28 · function

```
TSharedPtr<SWidget> FPreLoadScreenBase::GetWidget()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 28–28

```
28 Возвращает nullptr
```

<a id="sym-1512006"></a>

## FPreLoadScreenBase::GetWidget

Source/Runtime/PreLoadScreen/Public/PreLoadScreenBase.h, строка 29 · function

```
const TSharedPtr<const SWidget> FPreLoadScreenBase::GetWidget() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 29–29

```
29 Возвращает nullptr
```

<a id="sym-1512007"></a>

## FPreLoadScreenBase::GetPreLoadScreenType

Source/Runtime/PreLoadScreen/Public/PreLoadScreenBase.h, строка 33 · function

```
EPreLoadScreenTypes FPreLoadScreenBase::GetPreLoadScreenType() const
```

AST · строки 33–33

```
33 Возвращает EPreLoadScreenTypes::EngineLoadingScreen
```

<a id="sym-1512008"></a>

## FPreLoadScreenBase::SetEngineLoadingFinished

Source/Runtime/PreLoadScreen/Public/PreLoadScreenBase.h, строка 35 · function

```
void FPreLoadScreenBase::SetEngineLoadingFinished(bool IsEngineLoadingFinished)
```

Выполняет присваивание bIsEngineLoadingFinished из IsEngineLoadingFinished. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 35–35

```
35 Записывает в bIsEngineLoadingFinished значение IsEngineLoadingFinished
```

<a id="sym-1512009"></a>

## FPreLoadScreenBase::GetPreLoadScreenTag

Source/Runtime/PreLoadScreen/Public/PreLoadScreenBase.h, строка 38 · function

```
FName FPreLoadScreenBase::GetPreLoadScreenTag() const
```

AST · строки 38–38

```
38 Возвращает NAME_None
```

<a id="sym-1512010"></a>

## FPreLoadScreenBase::CleanUp

Source/Runtime/PreLoadScreen/Public/PreLoadScreenBase.h, строка 40 · prototype

```
void FPreLoadScreenBase::CleanUp()
```

[Разбор связанной реализации](symbols-1512.md#sym-1511870)

<a id="sym-1512011"></a>

## FPreLoadScreenBase::IsDone

Source/Runtime/PreLoadScreen/Public/PreLoadScreenBase.h, строка 43 · prototype

```
bool FPreLoadScreenBase::IsDone() const
```

[Разбор связанной реализации](symbols-1512.md#sym-1511871)

Комментарий исходника

```
Default behavior is just to see if we have an active widget. Should really overload with our own behavior to see if we are done displaying
```

<a id="sym-1512012"></a>

## FPreLoadScreenBase::FPreLoadScreenBase

Source/Runtime/PreLoadScreen/Public/PreLoadScreenBase.h, строка 46 · function

```
FPreLoadScreenBase::FPreLoadScreenBase()
```

AST · строки 46–48

```
47 Инициализирует — : bIsEngineLoadingFinished(false)
48 Пустое тело функции.
```

<a id="sym-1512013"></a>

## FPreLoadScreenBase::~FPreLoadScreenBase

Source/Runtime/PreLoadScreen/Public/PreLoadScreenBase.h, строка 50 · prototype

```
FPreLoadScreenBase::~FPreLoadScreenBase()
```

Явное объявление · строки 50–50

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1512014"></a>

## FPreLoadScreenBase::InitSettingsFromConfig

Source/Runtime/PreLoadScreen/Public/PreLoadScreenBase.h, строка 53 · prototype

```
void FPreLoadScreenBase::InitSettingsFromConfig(const FString & ConfigFileName)
```

[Разбор связанной реализации](symbols-1512.md#sym-1511869)

Комментарий исходника

```
Handles constructing a FPreLoadSettingsContainerBase with the
```

<a id="sym-1512015"></a>

## FPreLoadScreenBase::SetPluginName

Source/Runtime/PreLoadScreen/Public/PreLoadScreenBase.h, строка 57 · function

```
void FPreLoadScreenBase::SetPluginName(const FString & PluginNameIn)
```

Выполняет присваивание PluginName из PluginNameIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 57–57

```
57 Записывает в PluginName значение PluginNameIn
```

<a id="sym-1512016"></a>

## FPreLoadScreenManager::Get

Source/Runtime/PreLoadScreen/Public/PreLoadScreenManager.h, строка 24 · prototype

```
FPreLoadScreenManager * FPreLoadScreenManager::Get()
```

[Разбор связанной реализации](symbols-1512.md#sym-1511875)

Комментарий исходника

```
Gets the single instance of this settings object. Also creates it if needed
```

<a id="sym-1512017"></a>

## FPreLoadScreenManager::Create

Source/Runtime/PreLoadScreen/Public/PreLoadScreenManager.h, строка 25 · prototype

```
void FPreLoadScreenManager::Create()
```

[Разбор связанной реализации](symbols-1512.md#sym-1511876)

<a id="sym-1512018"></a>

## FPreLoadScreenManager::Destroy

Source/Runtime/PreLoadScreen/Public/PreLoadScreenManager.h, строка 26 · prototype

```
void FPreLoadScreenManager::Destroy()
```

[Разбор связанной реализации](symbols-1512.md#sym-1511877)

<a id="sym-1512019"></a>

## FPreLoadScreenManager::Initialize

Source/Runtime/PreLoadScreen/Public/PreLoadScreenManager.h, строка 28 · prototype

```
void FPreLoadScreenManager::Initialize(FSlateRenderer & InSlateRenderer)
```

[Разбор связанной реализации](symbols-1512.md#sym-1511880)

<a id="sym-1512020"></a>

## FPreLoadScreenManager::RegisterPreLoadScreen

Source/Runtime/PreLoadScreen/Public/PreLoadScreenManager.h, строка 30 · prototype

```
void FPreLoadScreenManager::RegisterPreLoadScreen(const TSharedPtr<IPreLoadScreen> & PreLoadScreen)
```

[Разбор связанной реализации](symbols-1512.md#sym-1511881)

<a id="sym-1512021"></a>

## FPreLoadScreenManager::UnRegisterPreLoadScreen

Source/Runtime/PreLoadScreen/Public/PreLoadScreenManager.h, строка 31 · prototype

```
void FPreLoadScreenManager::UnRegisterPreLoadScreen(const TSharedPtr<IPreLoadScreen> & PreLoadScreen)
```

[Разбор связанной реализации](symbols-1512.md#sym-1511882)

<a id="sym-1512022"></a>

## FPreLoadScreenManager::PlayFirstPreLoadScreen

Source/Runtime/PreLoadScreen/Public/PreLoadScreenManager.h, строка 37 · prototype

```
bool FPreLoadScreenManager::PlayFirstPreLoadScreen(EPreLoadScreenTypes PreLoadScreenTypeToPlay)
```

[Разбор связанной реализации](symbols-1512.md#sym-1511883)

Комментарий исходника

```
Plays the first found PreLoadScreen that matches the bEarlyPreLoadScreen setting passed in.
@returns false if no PreLoadScreen with that type has been registered.
```

<a id="sym-1512023"></a>

## FPreLoadScreenManager::PlayPreLoadScreenWithTag

Source/Runtime/PreLoadScreen/Public/PreLoadScreenManager.h, строка 43 · prototype

```
bool FPreLoadScreenManager::PlayPreLoadScreenWithTag(FName InTag)
```

[Разбор связанной реализации](symbols-1512.md#sym-1511885)

Комментарий исходника

```
Plays the PreLoadScreen with a tag that matches InTag
@returns false if no PreLoadScreen with that tag has been registered.
```

<a id="sym-1512024"></a>

## FPreLoadScreenManager::StopPreLoadScreen

Source/Runtime/PreLoadScreen/Public/PreLoadScreenManager.h, строка 45 · prototype

```
void FPreLoadScreenManager::StopPreLoadScreen()
```

[Разбор связанной реализации](symbols-1512.md#sym-1511904)

<a id="sym-1512025"></a>

## FPreLoadScreenManager::WaitForEngineLoadingScreenToFinish

Source/Runtime/PreLoadScreen/Public/PreLoadScreenManager.h, строка 46 · prototype

```
void FPreLoadScreenManager::WaitForEngineLoadingScreenToFinish()
```

[Разбор связанной реализации](symbols-1512.md#sym-1511909)

<a id="sym-1512026"></a>

## FPreLoadScreenManager::PassPreLoadScreenWindowBackToGame

Source/Runtime/PreLoadScreen/Public/PreLoadScreenManager.h, строка 48 · prototype

```
void FPreLoadScreenManager::PassPreLoadScreenWindowBackToGame() const
```

[Разбор связанной реализации](symbols-1512.md#sym-1511906)

<a id="sym-1512027"></a>

## FPreLoadScreenManager::IsUsingMainWindow

Source/Runtime/PreLoadScreen/Public/PreLoadScreenManager.h, строка 50 · prototype

```
bool FPreLoadScreenManager::IsUsingMainWindow() const
```

[Разбор связанной реализации](symbols-1512.md#sym-1511907)

<a id="sym-1512028"></a>

## FPreLoadScreenManager::GetRenderWindow

Source/Runtime/PreLoadScreen/Public/PreLoadScreenManager.h, строка 52 · prototype

```
TSharedPtr<SWindow> FPreLoadScreenManager::GetRenderWindow()
```

[Разбор связанной реализации](symbols-1512.md#sym-1511908)

<a id="sym-1512029"></a>

## FPreLoadScreenManager::HasRegisteredPreLoadScreenType

Source/Runtime/PreLoadScreen/Public/PreLoadScreenManager.h, строка 54 · prototype

```
bool FPreLoadScreenManager::HasRegisteredPreLoadScreenType(EPreLoadScreenTypes PreLoadScreenTypeToCheck) const
```

[Разбор связанной реализации](symbols-1512.md#sym-1511891)

<a id="sym-1512030"></a>

## FPreLoadScreenManager::HasActivePreLoadScreenType

Source/Runtime/PreLoadScreen/Public/PreLoadScreenManager.h, строка 55 · prototype

```
bool FPreLoadScreenManager::HasActivePreLoadScreenType(EPreLoadScreenTypes PreLoadScreenTypeToCheck) const
```

[Разбор связанной реализации](symbols-1512.md#sym-1511892)

<a id="sym-1512031"></a>

## FPreLoadScreenManager::HasValidActivePreLoadScreen

Source/Runtime/PreLoadScreen/Public/PreLoadScreenManager.h, строка 56 · prototype

```
bool FPreLoadScreenManager::HasValidActivePreLoadScreen() const
```

[Разбор связанной реализации](symbols-1512.md#sym-1511893)

<a id="sym-1512032"></a>

## FPreLoadScreenManager::SetEngineLoadingComplete

Source/Runtime/PreLoadScreen/Public/PreLoadScreenManager.h, строка 59 · prototype

```
void FPreLoadScreenManager::SetEngineLoadingComplete(bool IsEngineLoadingFinished=true)
```

[Разбор связанной реализации](symbols-1512.md#sym-1511910)

<a id="sym-1512033"></a>

## FPreLoadScreenManager::IsEngineLoadingComplete

Source/Runtime/PreLoadScreen/Public/PreLoadScreenManager.h, строка 60 · function

```
bool FPreLoadScreenManager::IsEngineLoadingComplete() const
```

AST · строки 60–60

```
60 Возвращает bIsEngineLoadingComplete
```

<a id="sym-1512034"></a>

## FPreLoadScreenManager::EnableRendering

Source/Runtime/PreLoadScreen/Public/PreLoadScreenManager.h, строка 62 · prototype

```
void FPreLoadScreenManager::EnableRendering(bool bEnabled)
```

[Разбор связанной реализации](symbols-1512.md#sym-1511900)

<a id="sym-1512035"></a>

## FPreLoadScreenManager::ArePreLoadScreensEnabled

Source/Runtime/PreLoadScreen/Public/PreLoadScreenManager.h, строка 63 · prototype

```
bool FPreLoadScreenManager::ArePreLoadScreensEnabled()
```

[Разбор связанной реализации](symbols-1512.md#sym-1511911)

<a id="sym-1512036"></a>

## FPreLoadScreenManager::DECLARE_MULTICAST_DELEGATE

Source/Runtime/PreLoadScreen/Public/PreLoadScreenManager.h, строка 67 · prototype

```
FPreLoadScreenManager::DECLARE_MULTICAST_DELEGATE(FOnPreLoadScreenManagerCleanUp)
```

Явное объявление · строки 67–67

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPreLoadScreenManagerCleanUp). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1512037"></a>

## FPreLoadScreenManager::DECLARE_MULTICAST_DELEGATE_OneParam

Source/Runtime/PreLoadScreen/Public/PreLoadScreenManager.h, строка 70 · prototype

```
FPreLoadScreenManager::DECLARE_MULTICAST_DELEGATE_OneParam(FIsPreloadScreenResponsibleForRenderingMultiDelegate,bool)
```

Явное объявление · строки 70–70

```
Объявляет многоадресный делегат. Аргументы объявления — (FIsPreloadScreenResponsibleForRenderingMultiDelegate,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1512038"></a>

## FPreLoadScreenManager::FPreLoadScreenManager

Source/Runtime/PreLoadScreen/Public/PreLoadScreenManager.h, строка 75 · prototype

```
FPreLoadScreenManager::FPreLoadScreenManager()
```

[Разбор связанной реализации](symbols-1512.md#sym-1511878)

Комментарий исходника

```
Default constructor. We don't want other classes to make these. Should just rely on Get()
```

<a id="sym-1512039"></a>

## FPreLoadScreenManager::~FPreLoadScreenManager

Source/Runtime/PreLoadScreen/Public/PreLoadScreenManager.h, строка 77 · prototype

```
FPreLoadScreenManager::~FPreLoadScreenManager()
```

Явное объявление · строки 77–77

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1512040"></a>

## FPreLoadScreenManager::PlayPreLoadScreenAtIndex

Source/Runtime/PreLoadScreen/Public/PreLoadScreenManager.h, строка 79 · prototype

```
void FPreLoadScreenManager::PlayPreLoadScreenAtIndex(int32 Index)
```

[Разбор связанной реализации](symbols-1512.md#sym-1511884)

<a id="sym-1512041"></a>

## FPreLoadScreenManager::BeginPlay

Source/Runtime/PreLoadScreen/Public/PreLoadScreenManager.h, строка 81 · prototype

```
void FPreLoadScreenManager::BeginPlay()
```

Реализация для этой записи пока не установлена.

<a id="sym-1512042"></a>

## FPreLoadScreenManager::HandleEarlyStartupPlay

Source/Runtime/PreLoadScreen/Public/PreLoadScreenManager.h, строка 84 · prototype

```
void FPreLoadScreenManager::HandleEarlyStartupPlay()
```

[Разбор связанной реализации](symbols-1512.md#sym-1511886)

Комментарий исходника

```
* These functions describe the flow for an EarlyPreLoadScreen where everything is blocking waiting on a call to StopPreLoadScreen **
```

<a id="sym-1512043"></a>

## FPreLoadScreenManager::EarlyPlayFrameTick

Source/Runtime/PreLoadScreen/Public/PreLoadScreenManager.h, строка 86 · prototype

```
void FPreLoadScreenManager::EarlyPlayFrameTick()
```

[Разбор связанной реализации](symbols-1512.md#sym-1511897)

Комментарий исходника

```
Separate tick that handles
```

<a id="sym-1512044"></a>

## FPreLoadScreenManager::GameLogicFrameTick

Source/Runtime/PreLoadScreen/Public/PreLoadScreenManager.h, строка 87 · prototype

```
void FPreLoadScreenManager::GameLogicFrameTick()
```

[Разбор связанной реализации](symbols-1512.md#sym-1511898)

<a id="sym-1512045"></a>

## FPreLoadScreenManager::EarlyPlayRenderFrameTick

Source/Runtime/PreLoadScreen/Public/PreLoadScreenManager.h, строка 88 · prototype

```
void FPreLoadScreenManager::EarlyPlayRenderFrameTick()
```

[Разбор связанной реализации](symbols-1512.md#sym-1511901)

<a id="sym-1512046"></a>

## FPreLoadScreenManager::HasActivePreLoadScreenTypeForEarlyStartup

Source/Runtime/PreLoadScreen/Public/PreLoadScreenManager.h, строка 89 · prototype

```
bool FPreLoadScreenManager::HasActivePreLoadScreenTypeForEarlyStartup() const
```

[Разбор связанной реализации](symbols-1512.md#sym-1511896)

<a id="sym-1512047"></a>

## FPreLoadScreenManager::PlatformSpecificGameLogicFrameTick

Source/Runtime/PreLoadScreen/Public/PreLoadScreenManager.h, строка 91 · prototype

```
void FPreLoadScreenManager::PlatformSpecificGameLogicFrameTick()
```

[Разбор связанной реализации](symbols-1512.md#sym-1511899)

<a id="sym-1512048"></a>

## FPreLoadScreenManager::StaticRenderTick_RenderThread

Source/Runtime/PreLoadScreen/Public/PreLoadScreenManager.h, строка 94 · prototype

```
void FPreLoadScreenManager::StaticRenderTick_RenderThread(FRHICommandListImmediate & RHICmdList)
```

[Разбор связанной реализации](symbols-1512.md#sym-1511889)

Комментарий исходника

```
Creates a tick on the Render Thread that we run every
```

<a id="sym-1512049"></a>

## FPreLoadScreenManager::RenderTick_RenderThread

Source/Runtime/PreLoadScreen/Public/PreLoadScreenManager.h, строка 95 · prototype

```
void FPreLoadScreenManager::RenderTick_RenderThread(FRHICommandListImmediate & RHICmdList)
```

[Разбор связанной реализации](symbols-1512.md#sym-1511890)

<a id="sym-1512050"></a>

## FPreLoadScreenManager::HandleEngineLoadingPlay

Source/Runtime/PreLoadScreen/Public/PreLoadScreenManager.h, строка 98 · prototype

```
void FPreLoadScreenManager::HandleEngineLoadingPlay()
```

[Разбор связанной реализации](symbols-1512.md#sym-1511887)

Комментарий исходника

```
* These functions describe how everything is handled during an non-Early PreLoadPlay. Everything is handled asynchronously in this case with a standalone renderer **
```

<a id="sym-1512051"></a>

## FPreLoadScreenManager::HandleCustomSplashScreenPlay

Source/Runtime/PreLoadScreen/Public/PreLoadScreenManager.h, строка 101 · prototype

```
void FPreLoadScreenManager::HandleCustomSplashScreenPlay()
```

[Разбор связанной реализации](symbols-1512.md#sym-1511888)

Комментарий исходника

```
* These functions describe the flow for showing an CustomSplashScreen **
```

<a id="sym-1512052"></a>

## FPreLoadScreenManager::GetActivePreLoadScreen

Source/Runtime/PreLoadScreen/Public/PreLoadScreenManager.h, строка 103 · prototype

```
IPreLoadScreen * FPreLoadScreenManager::GetActivePreLoadScreen()
```

[Разбор связанной реализации](symbols-1512.md#sym-1511894)

<a id="sym-1512053"></a>

## FPreLoadScreenManager::GetActivePreLoadScreen

Source/Runtime/PreLoadScreen/Public/PreLoadScreenManager.h, строка 104 · prototype

```
const IPreLoadScreen * FPreLoadScreenManager::GetActivePreLoadScreen() const
```

[Разбор связанной реализации](symbols-1512.md#sym-1511895)

<a id="sym-1512054"></a>

## FPreLoadScreenManager::HandleStopPreLoadScreen

Source/Runtime/PreLoadScreen/Public/PreLoadScreenManager.h, строка 106 · prototype

```
void FPreLoadScreenManager::HandleStopPreLoadScreen()
```

[Разбор связанной реализации](symbols-1512.md#sym-1511905)

<a id="sym-1512055"></a>

## FPreLoadScreenManager::CleanUpResources

Source/Runtime/PreLoadScreen/Public/PreLoadScreenManager.h, строка 107 · prototype

```
void FPreLoadScreenManager::CleanUpResources()
```

[Разбор связанной реализации](symbols-1512.md#sym-1511912)

<a id="sym-1512056"></a>

## FPreLoadScreenManager::OnRequestExit

Source/Runtime/PreLoadScreen/Public/PreLoadScreenManager.h, строка 109 · prototype

```
void FPreLoadScreenManager::OnRequestExit()
```

[Разбор связанной реализации](symbols-1512.md#sym-1511879)

<a id="sym-1512057"></a>

## FPreLoadScreenManager::FPreLoadScreenManagerDelete::operator ()

Source/Runtime/PreLoadScreen/Public/PreLoadScreenManager.h, строка 114 · function

```
void FPreLoadScreenManager::FPreLoadScreenManagerDelete::operator ()(FPreLoadScreenManager * Ptr) const
```

AST · строки 114–117

```
116 Операция — delete Ptr
```

<a id="sym-1512058"></a>

## FPreLoadScreenManager::Android_PlatformSpecificGameLogicFrameTick

Source/Runtime/PreLoadScreen/Public/PreLoadScreenManager.h, строка 156 · prototype

```
void FPreLoadScreenManager::Android_PlatformSpecificGameLogicFrameTick()
```

[Разбор связанной реализации](symbols-1512.md#sym-1511913)

<a id="sym-1512059"></a>

## FPreLoadScreenManager::IOS_PlatformSpecificGameLogicFrameTick

Source/Runtime/PreLoadScreen/Public/PreLoadScreenManager.h, строка 160 · prototype

```
void FPreLoadScreenManager::IOS_PlatformSpecificGameLogicFrameTick()
```

[Разбор связанной реализации](symbols-1512.md#sym-1511914)

<a id="sym-1512060"></a>

## FPreLoadSettingsContainerBase::FScreenGroupingBase::FScreenGroupingBase

Source/Runtime/PreLoadScreen/Public/PreLoadSettingsContainer.h, строка 30 · function

```
FPreLoadSettingsContainerBase::FScreenGroupingBase::FScreenGroupingBase(const FString & ScreenBackgroundIdentifierIn,const FString & TextIdentifierIn,float FontSizeIn)
```

AST · строки 30–34

```
31 Инициализирует — : ScreenBackgroundIdentifer(ScreenBackgroundIdentifierIn) , TextIdentifier(TextIdentifierIn) , FontSize(FontSizeIn)
34 Пустое тело функции.
```

<a id="sym-1512061"></a>

## FPreLoadSettingsContainerBase::FScreenOrderByLoadingGroup::FScreenOrderByLoadingGroup

Source/Runtime/PreLoadScreen/Public/PreLoadSettingsContainer.h, строка 45 · function

```
FPreLoadSettingsContainerBase::FScreenOrderByLoadingGroup::FScreenOrderByLoadingGroup()
```

AST · строки 45–47

```
46 Инициализирует — : ScreenGroupings ()
47 Пустое тело функции.
```

<a id="sym-1512062"></a>

## FPreLoadSettingsContainerBase::FCustomBrushDefine::FCustomBrushDefine

Source/Runtime/PreLoadScreen/Public/PreLoadSettingsContainer.h, строка 58 · function

```
FPreLoadSettingsContainerBase::FCustomBrushDefine::FCustomBrushDefine(const FString & BrushIdentifierIn,const FString & FilePathIn,FVector2D SizeIn)
```

AST · строки 58–62

```
59 Инициализирует — : BrushIdentifier(BrushIdentifierIn) , FilePath(FilePathIn) , Size(SizeIn)
62 Пустое тело функции.
```

<a id="sym-1512063"></a>

## FPreLoadSettingsContainerBase::Get

Source/Runtime/PreLoadScreen/Public/PreLoadSettingsContainer.h, строка 74 · function

```
FPreLoadSettingsContainerBase & FPreLoadSettingsContainerBase::Get()
```

Границы Ctags · строки 74–82

```
76 Если (Instance == nullptr)
78   Записывает в Instance значение new FPreLoadSettingsContainerBase()
81 Возвращает *Instance
```

<a id="sym-1512064"></a>

## FPreLoadSettingsContainerBase::Destroy

Source/Runtime/PreLoadScreen/Public/PreLoadSettingsContainer.h, строка 84 · function

```
void FPreLoadSettingsContainerBase::Destroy()
```

AST · строки 84–91

```
86 Если (Instance)
88   Операция — delete Instance
89   Записывает в Instance значение nullptr
```

<a id="sym-1512065"></a>

## FPreLoadSettingsContainerBase::FPreLoadSettingsContainerBase

Source/Runtime/PreLoadScreen/Public/PreLoadSettingsContainer.h, строка 95 · function

```
FPreLoadSettingsContainerBase::FPreLoadSettingsContainerBase()
```

AST · строки 95–100

```
96 Инициализирует — : CurrentLoadGroup(NAME_None)
98 Записывает в bShouldLoadBrushes значение true
99 Записывает в HasCreatedSystemFontFile значение false
```

<a id="sym-1512066"></a>

## FPreLoadSettingsContainerBase::~FPreLoadSettingsContainerBase

Source/Runtime/PreLoadScreen/Public/PreLoadSettingsContainer.h, строка 102 · prototype

```
FPreLoadSettingsContainerBase::~FPreLoadSettingsContainerBase()
```

[Разбор связанной реализации](symbols-1512.md#sym-1511915)

<a id="sym-1512067"></a>

## FPreLoadSettingsContainerBase::AddReferencedObjects

Source/Runtime/PreLoadScreen/Public/PreLoadSettingsContainer.h, строка 107 · prototype

```
void FPreLoadSettingsContainerBase::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-1512.md#sym-1511916)

Комментарий исходника

```
~ Begin FGCObject interface
```

<a id="sym-1512068"></a>

## FPreLoadSettingsContainerBase::GetReferencerName

Source/Runtime/PreLoadScreen/Public/PreLoadSettingsContainer.h, строка 108 · function

```
FString FPreLoadSettingsContainerBase::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FPreLoadSettingsContainerBase". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–108

```
108 Возвращает TEXT("FPreLoadSettingsContainerBase")
```

<a id="sym-1512069"></a>

## FPreLoadSettingsContainerBase::GetBrush

Source/Runtime/PreLoadScreen/Public/PreLoadSettingsContainer.h, строка 111 · prototype

```
const FSlateDynamicImageBrush * FPreLoadSettingsContainerBase::GetBrush(const FString & Identifier)
```

[Разбор связанной реализации](symbols-1512.md#sym-1511938)

<a id="sym-1512070"></a>

## FPreLoadSettingsContainerBase::GetLocalizedText

Source/Runtime/PreLoadScreen/Public/PreLoadSettingsContainer.h, строка 112 · prototype

```
FText FPreLoadSettingsContainerBase::GetLocalizedText(const FString & Identifier)
```

[Разбор связанной реализации](symbols-1512.md#sym-1511939)

<a id="sym-1512071"></a>

## FPreLoadSettingsContainerBase::GetFont

Source/Runtime/PreLoadScreen/Public/PreLoadSettingsContainer.h, строка 113 · prototype

```
TSharedPtr<FCompositeFont> FPreLoadSettingsContainerBase::GetFont(const FString & Identifier)
```

[Разбор связанной реализации](symbols-1512.md#sym-1511940)

<a id="sym-1512072"></a>

## FPreLoadSettingsContainerBase::GetScreenGrouping

Source/Runtime/PreLoadScreen/Public/PreLoadSettingsContainer.h, строка 114 · prototype

```
FScreenGroupingBase * FPreLoadSettingsContainerBase::GetScreenGrouping(const FString & Identifier)
```

[Разбор связанной реализации](symbols-1512.md#sym-1511941)

<a id="sym-1512073"></a>

## FPreLoadSettingsContainerBase::GetNumScreenGroupings

Source/Runtime/PreLoadScreen/Public/PreLoadSettingsContainer.h, строка 116 · function

```
int FPreLoadSettingsContainerBase::GetNumScreenGroupings() const
```

Возвращает результат ScreenGroupings.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–116

```
116 Возвращает ScreenGroupings.Num()
```

<a id="sym-1512074"></a>

## FPreLoadSettingsContainerBase::GetScreenAtIndex

Source/Runtime/PreLoadScreen/Public/PreLoadSettingsContainer.h, строка 118 · prototype

```
const FScreenGroupingBase * FPreLoadSettingsContainerBase::GetScreenAtIndex(int index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1512075"></a>

## FPreLoadSettingsContainerBase::IsValidScreenIndex

Source/Runtime/PreLoadScreen/Public/PreLoadSettingsContainer.h, строка 119 · prototype

```
bool FPreLoadSettingsContainerBase::IsValidScreenIndex(int index) const
```

[Разбор связанной реализации](symbols-1512.md#sym-1511943)

<a id="sym-1512076"></a>

## FPreLoadSettingsContainerBase::CreateCustomSlateImageBrush

Source/Runtime/PreLoadScreen/Public/PreLoadSettingsContainer.h, строка 121 · prototype

```
void FPreLoadSettingsContainerBase::CreateCustomSlateImageBrush(const FString & Identifier,const FString & TexturePath,const FVector2D & ImageDimensions)
```

[Разбор связанной реализации](symbols-1512.md#sym-1511935)

<a id="sym-1512077"></a>

## FPreLoadSettingsContainerBase::AddLocalizedText

Source/Runtime/PreLoadScreen/Public/PreLoadSettingsContainer.h, строка 122 · prototype

```
void FPreLoadSettingsContainerBase::AddLocalizedText(const FString & Identifier,FText LocalizedText)
```

[Разбор связанной реализации](symbols-1512.md#sym-1511936)

<a id="sym-1512078"></a>

## FPreLoadSettingsContainerBase::AddScreenGrouping

Source/Runtime/PreLoadScreen/Public/PreLoadSettingsContainer.h, строка 123 · prototype

```
void FPreLoadSettingsContainerBase::AddScreenGrouping(const FString & Identifier,FScreenGroupingBase & ScreenGrouping)
```

[Разбор связанной реализации](symbols-1512.md#sym-1511937)

<a id="sym-1512079"></a>

## FPreLoadSettingsContainerBase::BuildCustomFont

Source/Runtime/PreLoadScreen/Public/PreLoadSettingsContainer.h, строка 127 · prototype

```
void FPreLoadSettingsContainerBase::BuildCustomFont(const FString & FontIdentifier,const FString & Language,const FString & FilePath)
```

[Разбор связанной реализации](symbols-1512.md#sym-1511926)

Комментарий исходника

```
Maps the given font file to the given language and stores it under the FontIdentifier.
Identifier maps the entire CompositeFont, so if you want to add multiple fonts  for multiple languages, just store them all under the same identifer
```

<a id="sym-1512080"></a>

## FPreLoadSettingsContainerBase::BuildSystemFontFile

Source/Runtime/PreLoadScreen/Public/PreLoadSettingsContainer.h, строка 128 · prototype

```
bool FPreLoadSettingsContainerBase::BuildSystemFontFile()
```

[Разбор связанной реализации](symbols-1512.md#sym-1511928)

<a id="sym-1512081"></a>

## FPreLoadSettingsContainerBase::GetSystemFontFilePath

Source/Runtime/PreLoadScreen/Public/PreLoadSettingsContainer.h, строка 129 · prototype

```
const FString FPreLoadSettingsContainerBase::GetSystemFontFilePath() const
```

[Разбор связанной реализации](symbols-1512.md#sym-1511927)

<a id="sym-1512082"></a>

## FPreLoadSettingsContainerBase::ParseBrushConfigEntry

Source/Runtime/PreLoadScreen/Public/PreLoadSettingsContainer.h, строка 132 · prototype

```
void FPreLoadSettingsContainerBase::ParseBrushConfigEntry(const FString & BrushConfigEntry)
```

[Разбор связанной реализации](symbols-1512.md#sym-1511918)

Комментарий исходника

```
Helper functions that parse a .ini config entry and call the appropriate create function to
```

<a id="sym-1512083"></a>

## FPreLoadSettingsContainerBase::ParseFontConfigEntry

Source/Runtime/PreLoadScreen/Public/PreLoadSettingsContainer.h, строка 133 · prototype

```
void FPreLoadSettingsContainerBase::ParseFontConfigEntry(const FString & SplitConfigEntry)
```

[Разбор связанной реализации](symbols-1512.md#sym-1511920)

<a id="sym-1512084"></a>

## FPreLoadSettingsContainerBase::ParseLocalizedTextConfigString

Source/Runtime/PreLoadScreen/Public/PreLoadSettingsContainer.h, строка 134 · prototype

```
void FPreLoadSettingsContainerBase::ParseLocalizedTextConfigString(const FString & SplitConfigEntry)
```

[Разбор связанной реализации](symbols-1512.md#sym-1511930)

<a id="sym-1512085"></a>

## FPreLoadSettingsContainerBase::ParseScreenGroupingConfigString

Source/Runtime/PreLoadScreen/Public/PreLoadSettingsContainer.h, строка 135 · prototype

```
void FPreLoadSettingsContainerBase::ParseScreenGroupingConfigString(const FString & SplitConfigEntry)
```

[Разбор связанной реализации](symbols-1512.md#sym-1511932)

<a id="sym-1512086"></a>

## FPreLoadSettingsContainerBase::ParseLoadingGroups

Source/Runtime/PreLoadScreen/Public/PreLoadSettingsContainer.h, строка 139 · prototype

```
void FPreLoadSettingsContainerBase::ParseLoadingGroups(TArray<FString> & LoadingGroupIdentifiers)
```

[Разбор связанной реализации](symbols-1512.md#sym-1511921)

Комментарий исходника

```
Helper function to parse all .ini entries for LoadingGroups and ScreenOrder. Do these together so we can assert if
we don't find a matching LoadingGroup identifier in the config. Should be run after we parse all screen groupings
```

<a id="sym-1512087"></a>

## FPreLoadSettingsContainerBase::ParseAllScreenOrderEntries

Source/Runtime/PreLoadScreen/Public/PreLoadSettingsContainer.h, строка 140 · prototype

```
void FPreLoadSettingsContainerBase::ParseAllScreenOrderEntries(TArray<FString> & LoadingGroups,TArray<FString> & ScreenOrderEntries)
```

[Разбор связанной реализации](symbols-1512.md#sym-1511922)

<a id="sym-1512088"></a>

## FPreLoadSettingsContainerBase::ParseScreenOrderConfigString

Source/Runtime/PreLoadScreen/Public/PreLoadSettingsContainer.h, строка 141 · prototype

```
void FPreLoadSettingsContainerBase::ParseScreenOrderConfigString(const FString & ScreenOrderEntry)
```

[Разбор связанной реализации](symbols-1512.md#sym-1511923)

<a id="sym-1512089"></a>

## FPreLoadSettingsContainerBase::SetPluginContentDir

Source/Runtime/PreLoadScreen/Public/PreLoadSettingsContainer.h, строка 144 · function

```
void FPreLoadSettingsContainerBase::SetPluginContentDir(const FString & PluginContentDirIn)
```

Выполняет присваивание PluginContentDir из PluginContentDirIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 144–144

```
144 Записывает в PluginContentDir значение PluginContentDirIn
```

<a id="sym-1512090"></a>

## FPreLoadSettingsContainerBase::SetShouldLoadBrushes

Source/Runtime/PreLoadScreen/Public/PreLoadSettingsContainer.h, строка 147 · prototype

```
void FPreLoadSettingsContainerBase::SetShouldLoadBrushes(bool bInShouldLoadBrushes)
```

[Разбор связанной реализации](symbols-1512.md#sym-1511934)

Комментарий исходника

```
Tells the container rather it should actually load image brushes
```

<a id="sym-1512091"></a>

## FPreLoadSettingsContainerBase::GetCurrentLoadGrouping

Source/Runtime/PreLoadScreen/Public/PreLoadSettingsContainer.h, строка 154 · function

```
FName FPreLoadSettingsContainerBase::GetCurrentLoadGrouping() const
```

AST · строки 154–154

```
154 Возвращает CurrentLoadGroup
```

<a id="sym-1512092"></a>

## FPreLoadSettingsContainerBase::LoadGrouping

Source/Runtime/PreLoadScreen/Public/PreLoadSettingsContainer.h, строка 155 · prototype

```
void FPreLoadSettingsContainerBase::LoadGrouping(FName Identifier)
```

[Разбор связанной реализации](symbols-1512.md#sym-1511925)

<a id="sym-1512093"></a>

## FPreLoadSettingsContainerBase::PerformInitialAssetLoad

Source/Runtime/PreLoadScreen/Public/PreLoadSettingsContainer.h, строка 156 · prototype

```
void FPreLoadSettingsContainerBase::PerformInitialAssetLoad()
```

[Разбор связанной реализации](symbols-1512.md#sym-1511924)

<a id="sym-1512094"></a>

## FPreLoadSettingsContainerBase::ConvertIfPluginRelativeContentPath

Source/Runtime/PreLoadScreen/Public/PreLoadSettingsContainer.h, строка 160 · prototype

```
FString FPreLoadSettingsContainerBase::ConvertIfPluginRelativeContentPath(const FString & FilePath)
```

[Разбор связанной реализации](symbols-1512.md#sym-1511933)

Комментарий исходника

```
Helper function that takes in a file path and tries to reconsile it to be Plugin Specific if applicable.
Ensures if file is not found in either Plugin's content dir or the original path
```

<a id="sym-1512095"></a>

## FPreLoadSettingsContainerBase::IsValidBrushConfig

Source/Runtime/PreLoadScreen/Public/PreLoadSettingsContainer.h, строка 165 · prototype

```
bool FPreLoadSettingsContainerBase::IsValidBrushConfig(TArray<FString> & SplitConfigEntry)
```

[Разбор связанной реализации](symbols-1512.md#sym-1511917)

Комментарий исходника

```
Helper functions that verify if the supplied .ini config entry is valid to create a resource out of it
```

<a id="sym-1512096"></a>

## FPreLoadSettingsContainerBase::IsValidFontConfigString

Source/Runtime/PreLoadScreen/Public/PreLoadSettingsContainer.h, строка 166 · prototype

```
bool FPreLoadSettingsContainerBase::IsValidFontConfigString(TArray<FString> & SplitConfigEntry)
```

[Разбор связанной реализации](symbols-1512.md#sym-1511919)

<a id="sym-1512097"></a>

## FPreLoadSettingsContainerBase::IsValidLocalizedTextConfigString

Source/Runtime/PreLoadScreen/Public/PreLoadSettingsContainer.h, строка 167 · prototype

```
bool FPreLoadSettingsContainerBase::IsValidLocalizedTextConfigString(TArray<FString> & SplitConfigEntry)
```

[Разбор связанной реализации](symbols-1512.md#sym-1511929)

<a id="sym-1512098"></a>

## FPreLoadSettingsContainerBase::IsValidScreenGrooupingConfigString

Source/Runtime/PreLoadScreen/Public/PreLoadSettingsContainer.h, строка 168 · prototype

```
bool FPreLoadSettingsContainerBase::IsValidScreenGrooupingConfigString(TArray<FString> & SplitConfigEntry)
```

[Разбор связанной реализации](symbols-1512.md#sym-1511931)

<a id="sym-1512099"></a>

## FPreLoadScreenSlateThreadTask::FPreLoadScreenSlateThreadTask

Source/Runtime/PreLoadScreen/Public/PreLoadSlateThreading.h, строка 32 · function

```
FPreLoadScreenSlateThreadTask::FPreLoadScreenSlateThreadTask(class FPreLoadScreenSlateSynchMechanism & InSyncMechanism)
```

AST · строки 32–35

```
33 Инициализирует — : SyncMechanism(&InSyncMechanism)
34 Пустое тело функции.
```

<a id="sym-1512100"></a>

## FPreLoadScreenSlateThreadTask::Init

Source/Runtime/PreLoadScreen/Public/PreLoadSlateThreading.h, строка 38 · prototype

```
bool FPreLoadScreenSlateThreadTask::Init()
```

[Разбор связанной реализации](symbols-1512.md#sym-1511944)

Комментарий исходника

```
~ Begin FRunnable interface
```

<a id="sym-1512101"></a>

## FPreLoadScreenSlateThreadTask::Run

Source/Runtime/PreLoadScreen/Public/PreLoadSlateThreading.h, строка 39 · prototype

```
uint32 FPreLoadScreenSlateThreadTask::Run()
```

[Разбор связанной реализации](symbols-1512.md#sym-1511945)

<a id="sym-1512102"></a>

## FPreLoadScreenSlateThreadTask::Exit

Source/Runtime/PreLoadScreen/Public/PreLoadSlateThreading.h, строка 40 · prototype

```
void FPreLoadScreenSlateThreadTask::Exit()
```

[Разбор связанной реализации](symbols-1512.md#sym-1511946)

<a id="sym-1512103"></a>

## FPreLoadSlateWidgetRenderer::FPreLoadSlateWidgetRenderer

Source/Runtime/PreLoadScreen/Public/PreLoadSlateThreading.h, строка 51 · prototype

```
FPreLoadSlateWidgetRenderer::FPreLoadSlateWidgetRenderer(TSharedPtr<SWindow> InMainWindow,TSharedPtr<SVirtualWindow> InVirtualRenderWindowWindow,FSlateRenderer * InRenderer)
```

[Разбор связанной реализации](symbols-1512.md#sym-1511947)

<a id="sym-1512104"></a>

## FPreLoadSlateWidgetRenderer::DrawWindow

Source/Runtime/PreLoadScreen/Public/PreLoadSlateThreading.h, строка 53 · prototype

```
void FPreLoadSlateWidgetRenderer::DrawWindow(float DeltaTime)
```

[Разбор связанной реализации](symbols-1512.md#sym-1511948)

<a id="sym-1512105"></a>

## FPreLoadSlateWidgetRenderer::GetMainWindow_GameThread

Source/Runtime/PreLoadScreen/Public/PreLoadSlateThreading.h, строка 55 · function

```
SWindow * FPreLoadSlateWidgetRenderer::GetMainWindow_GameThread() const
```

AST · строки 55–55

```
55 Возвращает MainWindow
```

<a id="sym-1512106"></a>

## FPreLoadScreenSlateSynchMechanism::FPreLoadScreenSlateSynchMechanism

Source/Runtime/PreLoadScreen/Public/PreLoadSlateThreading.h, строка 80 · prototype

```
FPreLoadScreenSlateSynchMechanism::FPreLoadScreenSlateSynchMechanism(TSharedPtr<FPreLoadSlateWidgetRenderer,ESPMode::ThreadSafe> InWidgetRenderer)
```

[Разбор связанной реализации](symbols-1512.md#sym-1511949)

<a id="sym-1512107"></a>

## FPreLoadScreenSlateSynchMechanism::~FPreLoadScreenSlateSynchMechanism

Source/Runtime/PreLoadScreen/Public/PreLoadSlateThreading.h, строка 81 · prototype

```
FPreLoadScreenSlateSynchMechanism::~FPreLoadScreenSlateSynchMechanism()
```

[Разбор связанной реализации](symbols-1512.md#sym-1511950)

<a id="sym-1512108"></a>

## FPreLoadScreenSlateSynchMechanism::FPreLoadScreenSlateSynchMechanism

Source/Runtime/PreLoadScreen/Public/PreLoadSlateThreading.h, строка 83 · prototype

```
FPreLoadScreenSlateSynchMechanism::FPreLoadScreenSlateSynchMechanism()
```

Явное объявление · строки 83–83

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1512109"></a>

## FPreLoadScreenSlateSynchMechanism::FPreLoadScreenSlateSynchMechanism

Source/Runtime/PreLoadScreen/Public/PreLoadSlateThreading.h, строка 84 · prototype

```
FPreLoadScreenSlateSynchMechanism::FPreLoadScreenSlateSynchMechanism(const FPreLoadScreenSlateSynchMechanism &)
```

Явное объявление · строки 84–84

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1512110"></a>

## FPreLoadScreenSlateSynchMechanism::operator =

Source/Runtime/PreLoadScreen/Public/PreLoadSlateThreading.h, строка 85 · prototype

```
FPreLoadScreenSlateSynchMechanism & FPreLoadScreenSlateSynchMechanism::operator =(const FPreLoadScreenSlateSynchMechanism &)
```

Явное объявление · строки 85–85

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1512111"></a>

## FPreLoadScreenSlateSynchMechanism::Initialize

Source/Runtime/PreLoadScreen/Public/PreLoadSlateThreading.h, строка 88 · prototype

```
void FPreLoadScreenSlateSynchMechanism::Initialize()
```

[Разбор связанной реализации](symbols-1512.md#sym-1511951)

Комментарий исходника

```
Sets up the locks in their proper initial state for running
```

<a id="sym-1512112"></a>

## FPreLoadScreenSlateSynchMechanism::DestroySlateThread

Source/Runtime/PreLoadScreen/Public/PreLoadSlateThreading.h, строка 91 · prototype

```
void FPreLoadScreenSlateSynchMechanism::DestroySlateThread()
```

[Разбор связанной реализации](symbols-1512.md#sym-1511952)

Комментарий исходника

```
Cleans up the slate thread
```

<a id="sym-1512113"></a>

## FPreLoadScreenSlateSynchMechanism::IsSlateMainLoopRunning_AnyThread

Source/Runtime/PreLoadScreen/Public/PreLoadSlateThreading.h, строка 94 · prototype

```
bool FPreLoadScreenSlateSynchMechanism::IsSlateMainLoopRunning_AnyThread() const
```

[Разбор связанной реализации](symbols-1512.md#sym-1511954)

Комментарий исходника

```
Handles the counter to determine if the slate thread should keep running
```

<a id="sym-1512114"></a>

## FPreLoadScreenSlateSynchMechanism::HandleWindowBeingDestroyed

Source/Runtime/PreLoadScreen/Public/PreLoadSlateThreading.h, строка 98 · prototype

```
void FPreLoadScreenSlateSynchMechanism::HandleWindowBeingDestroyed(const SWindow & WindowBeingDestroyed)
```

[Разбор связанной реализации](symbols-1512.md#sym-1511953)

Комментарий исходника

```
Notified when a SWindow is being destroyed
```

<a id="sym-1512115"></a>

## FPreLoadScreenSlateSynchMechanism::RunMainLoop_SlateThread

Source/Runtime/PreLoadScreen/Public/PreLoadSlateThreading.h, строка 101 · prototype

```
void FPreLoadScreenSlateSynchMechanism::RunMainLoop_SlateThread()
```

[Разбор связанной реализации](symbols-1512.md#sym-1511955)

Комментарий исходника

```
The main loop to be run from the Slate thread
```

<a id="sym-1512116"></a>

## SSimplePreLoadScreenWidget::SLATE_BEGIN_ARGS

Source/Runtime/PreLoadScreen/Public/SimplePreLoadScreenWidget.h, строка 23 · function

```
SSimplePreLoadScreenWidget::SLATE_BEGIN_ARGS(SSimplePreLoadScreenWidget)
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-1512117"></a>

## SSimplePreLoadScreenWidget::SLATE_END_ARGS

Source/Runtime/PreLoadScreen/Public/SimplePreLoadScreenWidget.h, строка 24 · prototype

```
SSimplePreLoadScreenWidget::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1512118"></a>

## SSimplePreLoadScreenWidget::Tick

Source/Runtime/PreLoadScreen/Public/SimplePreLoadScreenWidget.h, строка 29 · prototype

```
void SSimplePreLoadScreenWidget::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

Комментарий исходника

```
Handles updating the background every X seconds
```

<a id="sym-1512119"></a>

## SSimplePreLoadScreenWidget::UpdateBackgroundImage

Source/Runtime/PreLoadScreen/Public/SimplePreLoadScreenWidget.h, строка 33 · prototype

```
void SSimplePreLoadScreenWidget::UpdateBackgroundImage()
```

Комментарий исходника

```
Loops to the next background image
```

<a id="sym-1512120"></a>

## SSimplePreLoadScreenWidget::GetDPIScale

Source/Runtime/PreLoadScreen/Public/SimplePreLoadScreenWidget.h, строка 36 · function

```
float SSimplePreLoadScreenWidget::GetDPIScale() const
```

AST · строки 36–36

```
36 Возвращает 1.0f
```

<a id="sym-1512121"></a>

## SSimplePreLoadScreenWidget::GetCurrentBackgroundImage

Source/Runtime/PreLoadScreen/Public/SimplePreLoadScreenWidget.h, строка 38 · prototype

```
const FSlateBrush * SSimplePreLoadScreenWidget::GetCurrentBackgroundImage() const
```

[Разбор связанной реализации](symbols-1512.md#sym-1511958)

<a id="sym-1512122"></a>

## SSimplePreLoadScreenWidget::GetCurrentScreenText

Source/Runtime/PreLoadScreen/Public/SimplePreLoadScreenWidget.h, строка 39 · prototype

```
FText SSimplePreLoadScreenWidget::GetCurrentScreenText() const
```

[Разбор связанной реализации](symbols-1512.md#sym-1511959)

<a id="sym-1512123"></a>

## SSimplePreLoadScreenWidget::GetTextFont

Source/Runtime/PreLoadScreen/Public/SimplePreLoadScreenWidget.h, строка 40 · prototype

```
FSlateFontInfo SSimplePreLoadScreenWidget::GetTextFont() const
```

[Разбор связанной реализации](symbols-1512.md#sym-1511960)

<a id="sym-1512124"></a>

## SSimplePreLoadScreenWidget::GetFontInfo

Source/Runtime/PreLoadScreen/Public/SimplePreLoadScreenWidget.h, строка 41 · prototype

```
FSlateFontInfo SSimplePreLoadScreenWidget::GetFontInfo(const FString & FontName,float FontSize) const
```

[Разбор связанной реализации](symbols-1512.md#sym-1511961)

<a id="sym-1512125"></a>

## UE::PluginManager::Private::ICoreUObjectPluginManager::OnPluginLoad

Source/Runtime/Projects/Internal/ICoreUObjectPluginManager.h, строка 15 · prototype

```
void UE::PluginManager::Private::ICoreUObjectPluginManager::OnPluginLoad(IPlugin & Plugin)
```

Явное объявление · строки 15–15

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1512126"></a>

## UE::PluginManager::Private::ICoreUObjectPluginManager::OnPluginUnload

Source/Runtime/Projects/Internal/ICoreUObjectPluginManager.h, строка 16 · prototype

```
void UE::PluginManager::Private::ICoreUObjectPluginManager::OnPluginUnload(IPlugin & Plugin)
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1512127"></a>

## UE::PluginManager::Private::ICoreUObjectPluginManager::SuppressPluginUnloadGC

Source/Runtime/Projects/Internal/ICoreUObjectPluginManager.h, строка 21 · prototype

```
void UE::PluginManager::Private::ICoreUObjectPluginManager::SuppressPluginUnloadGC()
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1512128"></a>

## UE::PluginManager::Private::ICoreUObjectPluginManager::ResumePluginUnloadGC

Source/Runtime/Projects/Internal/ICoreUObjectPluginManager.h, строка 22 · prototype

```
void UE::PluginManager::Private::ICoreUObjectPluginManager::ResumePluginUnloadGC()
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1512129"></a>

## UE::PluginManager::Private::SetCoreUObjectPluginManager

Source/Runtime/Projects/Internal/ICoreUObjectPluginManager.h, строка 25 · prototype

```
void UE::PluginManager::Private::SetCoreUObjectPluginManager(ICoreUObjectPluginManager & Handler)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512215)

<a id="sym-1512130"></a>

## FCustomBuildSteps::IsEmpty

Source/Runtime/Projects/Private/CustomBuildSteps.cpp, строка 11 · function

```
bool FCustomBuildSteps::IsEmpty() const
```

AST · строки 11–14

```
13 Возвращает HostPlatformToCommands.Num() == 0
```

<a id="sym-1512131"></a>

## UE::Projects::Private::ReadCustomBuildSteps

Source/Runtime/Projects/Private/CustomBuildSteps.cpp, строка 16 · function

```
FCustomBuildSteps UE::Projects::Private::ReadCustomBuildSteps(UE::Json::FConstObject Object,const TCHAR * FieldName)
```

Границы Ctags · строки 16–42

```
18 Объявляет — FCustomBuildSteps Result{};
20 Объявляет — TOptional<Json::FConstObject> StepsObject = UE::Json::GetObjectField(Object, FieldName);
21 Если (StepsObject.IsSet())
23   Перебор — for (const Json::FMember& Member : *StepsObject)
25     Объявляет — TArray<FString>& Commands = Result.HostPlatformToCommands.FindOrAdd(Member.name.GetString());
26     Если (Member.value.IsArray())
28       Объявляет — Json::FConstArray CommandsArray = Member.value.GetArray();
29       Вызывает Commands.Reserve(CommandsArray.Size())
30       Перебор — for (const Json::FValue& CommandValue : CommandsArray)
32         Если (CommandValue.IsString())
34           Вызывает Commands.Emplace(CommandValue.GetString())
41 Возвращает Result
```

<a id="sym-1512132"></a>

## FCustomBuildSteps::Read

Source/Runtime/Projects/Private/CustomBuildSteps.cpp, строка 44 · function

```
void FCustomBuildSteps::Read(const FJsonObject & Object,const FString & FieldName)
```

AST · строки 44–54

```
46 Вызывает UE::Projects::Private::ReadFromDefaultJsonHelper( Object, [&FieldName, this](UE::Json::FConstObject RootObject) { *this = UE::Projects::Private::ReadCustomBuildSteps(RootObject, *FieldName); return true; } )
```

<a id="sym-1512133"></a>

## FCustomBuildSteps::Read::__anon6e3530260102

Source/Runtime/Projects/Private/CustomBuildSteps.cpp, строка 49 · function

```
FCustomBuildSteps::Read::__anon6e3530260102(UE::Json::FConstObject RootObject)
```

Лямбда AST · строки 49–52

```
48 Захват лямбды — [&FieldName, this]
50 Записывает в *this значение UE::Projects::Private::ReadCustomBuildSteps(RootObject, *FieldName)
51 Возвращает true
```

<a id="sym-1512134"></a>

## FCustomBuildSteps::Write

Source/Runtime/Projects/Private/CustomBuildSteps.cpp, строка 57 · function

```
void FCustomBuildSteps::Write(TJsonWriter<> & Writer,const FString & FieldName) const
```

AST · строки 57–69

```
59 Если (!IsEmpty())
61   Объявляет — TSharedRef<FJsonObject> JsonObject = MakeShared<FJsonObject>();
62   Вызывает UpdateJson(*JsonObject, FieldName)
64   Если (TSharedPtr<FJsonValue> StepsValue = JsonObject->TryGetField(FieldName))
66     Вызывает FJsonSerializer::Serialize(StepsValue, FieldName, Writer)
```

<a id="sym-1512135"></a>

## FCustomBuildSteps::UpdateJson

Source/Runtime/Projects/Private/CustomBuildSteps.cpp, строка 71 · function

```
void FCustomBuildSteps::UpdateJson(FJsonObject & JsonObject,const FString & FieldName) const
```

AST · строки 71–108

```
73 Если (!IsEmpty())
75   Объявляет — TSharedPtr<FJsonObject> StepsObject;
77   Объявляет — const TSharedPtr<FJsonObject>* StepsObjectPtr = nullptr;
78   Если (JsonObject.TryGetObjectField(FieldName, StepsObjectPtr) && StepsObjectPtr)
80     Записывает в StepsObject значение *StepsObjectPtr
82   Иначе
84     Записывает в StepsObject значение MakeShared<FJsonObject>()
85     Вызывает JsonObject.SetObjectField(FieldName, StepsObject)
89   Если (ensure(StepsObject.IsValid()))
91     Перебор — for (const TPair<FString, TArray<FString>>& HostPlatformAndCommands : HostPlatformToCommands)
93       Объявляет — TArray<TSharedPtr<FJsonValue>> CommandValues;
95       Перебор — for (const FString& Command : HostPlatformAndCommands.Value)
97         Вызывает CommandValues.Add(MakeShareable(new FJsonValueString(Command)))
100       Вызывает StepsObject->SetArrayField(HostPlatformAndCommands.Key, CommandValues)
104 Иначе
106   Вызывает JsonObject.RemoveField(FieldName)
```

<a id="sym-1512136"></a>

## JsonExtensions::TryGetStringArrayFieldWithDeprecatedFallback

Source/Runtime/Projects/Private/JsonExtensions.h, строка 10 · function

```
bool JsonExtensions::TryGetStringArrayFieldWithDeprecatedFallback(const FJsonObject & JsonObject,const FString & FieldName,const FString & DeprecatedFieldName,TArray<FString> & OutArray)
```

AST · строки 10–25

```
12 Если (JsonObject.TryGetStringArrayField(FieldName, /*out*/ OutArray))
14   Возвращает true
16 Иначе
16   Если (JsonObject.TryGetStringArrayField(DeprecatedFieldName, /*out*/ OutArray))
19     Возвращает true
21   Иначе
23     Возвращает false
```

<a id="sym-1512137"></a>

## JsonExtensions::TryGetEnumArrayFieldWithDeprecatedFallback

Source/Runtime/Projects/Private/JsonExtensions.h, строка 29 · function

```
bool JsonExtensions::TryGetEnumArrayFieldWithDeprecatedFallback(const FJsonObject & JsonObject,const FString & FieldName,const FString & DeprecatedFieldName,TArray<TEnum> & OutArray)
```

AST · строки 29–44

```
31 Если (JsonObject.TryGetEnumArrayField<TEnum>(FieldName, /*out*/ OutArray))
33   Возвращает true
35 Иначе
35   Если (JsonObject.TryGetEnumArrayField<TEnum>(DeprecatedFieldName, /*out*/ OutArray))
38     Возвращает true
40   Иначе
42     Возвращает false
```

<a id="sym-1512138"></a>

## LocalizationDescriptor::GetDescriptorKey

Source/Runtime/Projects/Private/LocalizationDescriptor.cpp, строка 16 · function

```
FString LocalizationDescriptor::GetDescriptorKey(const FLocalizationTargetDescriptor & Descriptor)
```

AST · строки 16–19

```
18 Возвращает Descriptor.Name
```

<a id="sym-1512139"></a>

## LocalizationDescriptor::TryGetDescriptorJsonObjectKey

Source/Runtime/Projects/Private/LocalizationDescriptor.cpp, строка 21 · function

```
bool LocalizationDescriptor::TryGetDescriptorJsonObjectKey(const FJsonObject & JsonObject,FString & OutKey)
```

AST · строки 21–24

```
23 Возвращает JsonObject.TryGetStringField(TEXT("Name"), OutKey)
```

<a id="sym-1512140"></a>

## LocalizationDescriptor::UpdateDescriptorJsonObject

Source/Runtime/Projects/Private/LocalizationDescriptor.cpp, строка 26 · function

```
void LocalizationDescriptor::UpdateDescriptorJsonObject(const FLocalizationTargetDescriptor & Descriptor,FJsonObject & JsonObject)
```

Передаёт управление Descriptor.UpdateJson с аргументами JsonObject. Сам вызов записан как отдельная инструкция.

AST · строки 26–29

```
28 Вызывает Descriptor.UpdateJson(JsonObject)
```

<a id="sym-1512141"></a>

## ELocalizationTargetDescriptorLoadingPolicy::FromString

Source/Runtime/Projects/Private/LocalizationDescriptor.cpp, строка 32 · function

```
ELocalizationTargetDescriptorLoadingPolicy::Type ELocalizationTargetDescriptorLoadingPolicy::FromString(const TCHAR * String)
```

AST · строки 32–44

```
34 Объявляет — ELocalizationTargetDescriptorLoadingPolicy::Type TestType = (ELocalizationTargetDescriptorLoadingPolicy::Type)0;
35 Цикл — for(; TestType < ELocalizationTargetDescriptorLoadingPolicy::Max; TestType = (ELocalizationTargetDescriptorLoadingPolicy::Type)(TestType + 1))
37   Объявляет — const TCHAR *TestString = ToString(TestType);
38   Если (FCString::Stricmp(String, TestString) == 0)
40     Выходит из ближайшего цикла или switch — break;
43 Возвращает TestType
```

<a id="sym-1512142"></a>

## ELocalizationTargetDescriptorLoadingPolicy::ToString

Source/Runtime/Projects/Private/LocalizationDescriptor.cpp, строка 46 · function

```
const TCHAR * ELocalizationTargetDescriptorLoadingPolicy::ToString(const ELocalizationTargetDescriptorLoadingPolicy::Type Value)
```

AST · строки 46–72

```
48 Выбор ветви — switch (Value)
50   Ветка Never
51     Возвращает TEXT("Never")
53   Ветка Always
54     Возвращает TEXT("Always")
56   Ветка Editor
57     Возвращает TEXT("Editor")
59   Ветка Game
60     Возвращает TEXT("Game")
62   Ветка PropertyNames
63     Возвращает TEXT("PropertyNames")
65   Ветка ToolTips
66     Возвращает TEXT("ToolTips")
68   Ветка default
69     Вызывает ensureMsgf(false, TEXT("ELocalizationTargetDescriptorLoadingPolicy::ToString - Unrecognized ELocalizationTargetDescriptorLoadingPolicy value: %i"), Value)
70     Возвращает nullptr
```

<a id="sym-1512143"></a>

## ELocalizationConfigGenerationPolicy::FromString

Source/Runtime/Projects/Private/LocalizationDescriptor.cpp, строка 74 · function

```
ELocalizationConfigGenerationPolicy::Type ELocalizationConfigGenerationPolicy::FromString(const TCHAR * String)
```

AST · строки 74–86

```
76 Объявляет — ELocalizationConfigGenerationPolicy ::Type TestType = (ELocalizationConfigGenerationPolicy::Type)0;
77 Цикл — for (; TestType < ELocalizationConfigGenerationPolicy::Max; TestType = (ELocalizationConfigGenerationPolicy::Type)(TestType + 1))
79   Объявляет — const TCHAR* TestString = ToString(TestType);
80   Если (FCString::Stricmp(String, TestString) == 0)
82     Выходит из ближайшего цикла или switch — break;
85 Возвращает TestType
```

<a id="sym-1512144"></a>

## ELocalizationConfigGenerationPolicy::ToString

Source/Runtime/Projects/Private/LocalizationDescriptor.cpp, строка 88 · function

```
const TCHAR * ELocalizationConfigGenerationPolicy::ToString(const ELocalizationConfigGenerationPolicy::Type Value)
```

AST · строки 88–105

```
90 Выбор ветви — switch (Value)
92   Ветка Never
93     Возвращает TEXT("Never")
95   Ветка Auto
96     Возвращает TEXT("Auto")
98   Ветка User
99     Возвращает TEXT("User")
101   Ветка default
102     Вызывает ensureMsgf(false, TEXT("ELocalizationTargetDescriptorGenerationPolicy ::ToString - Unrecognized ELocalizationTargetDescriptorGenerationPolicy value: %i"), Value)
103     Возвращает nullptr
```

<a id="sym-1512145"></a>

## FLocalizationTargetDescriptor::FLocalizationTargetDescriptor

Source/Runtime/Projects/Private/LocalizationDescriptor.cpp, строка 107 · function

```
FLocalizationTargetDescriptor::FLocalizationTargetDescriptor(FString InName,ELocalizationTargetDescriptorLoadingPolicy::Type InLoadingPolicy,ELocalizationConfigGenerationPolicy::Type InGenerationPolicy)
```

AST · строки 107–112

```
108 Инициализирует — : Name(MoveTemp(InName)) , LoadingPolicy(InLoadingPolicy) , ConfigGenerationPolicy(InGenerationPolicy)
111 Пустое тело функции.
```

<a id="sym-1512146"></a>

## UE::Projects::Private::Read

Source/Runtime/Projects/Private/LocalizationDescriptor.cpp, строка 114 · function

```
TOptional<FText> UE::Projects::Private::Read(UE::Json::FConstObject InObject,FLocalizationTargetDescriptor & Result)
```

Границы Ctags · строки 114–146

```
117 Если (!TryGetStringField(InObject, TEXT("Name"), Result.Name))
119   Возвращает LOCTEXT("TargetWithoutAName", "Found a 'Localization Target' entry with a missing 'Name' field")
123 Объявляет — FString LoadingPolicyValue;
124 Если (TryGetStringField(InObject, TEXT("LoadingPolicy"), LoadingPolicyValue))
126   Записывает в Result.LoadingPolicy значение ELocalizationTargetDescriptorLoadingPolicy::FromString(*LoadingPolicyValue)
127   Если (Result.LoadingPolicy == ELocalizationTargetDescriptorLoadingPolicy::Max)
129     Возвращает FText::Format(LOCTEXT("TargetWithInvalidLoadingPolicy", "Localization Target entry '{0}' specified an unrecognized target LoadingPolicy '{1}'"), FText::FromString(Result.Name), FText::FromString(LoadingPolicyValue))
134 Объявляет — FString ConfigGenerationPolicyValue;
135 Если (TryGetStringField(InObject, TEXT("ConfigGenerationPolicy"), ConfigGenerationPolicyValue))
137   Записывает в Result.ConfigGenerationPolicy значение ELocalizationConfigGenerationPolicy::FromString(*ConfigGenerationPolicyValue)
138   Если (Result.ConfigGenerationPolicy == ELocalizationConfigGenerationPolicy::Max)
140     Возвращает FText::Format(LOCTEXT("TargetWithInvalidGenerationPolicy", "Localization Target entry '{0}' specified an unrecognized target GenerationPolicy'{1}'"), FText::FromString(Result.Name), FText::FromString(ConfigGenerationPolicyValue))
145 Возвращает {}
```

<a id="sym-1512147"></a>

## FLocalizationTargetDescriptor::Read

Source/Runtime/Projects/Private/LocalizationDescriptor.cpp, строка 148 · function

```
bool FLocalizationTargetDescriptor::Read(const FJsonObject & InObject,FText * OutFailReason)
```

Возвращает результат UE::Projects::Private::ReadFromDefaultJson с аргументами InObject, *this, OutFailReason. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 148–151

```
150 Возвращает UE::Projects::Private::ReadFromDefaultJson(InObject, *this, OutFailReason)
```

<a id="sym-1512148"></a>

## FLocalizationTargetDescriptor::Read

Source/Runtime/Projects/Private/LocalizationDescriptor.cpp, строка 153 · function

```
bool FLocalizationTargetDescriptor::Read(const FJsonObject & InObject,FText & OutFailReason)
```

Возвращает результат UE::Projects::Private::ReadFromDefaultJson с аргументами InObject, *this, &OutFailReason. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–156

```
155 Возвращает UE::Projects::Private::ReadFromDefaultJson(InObject, *this, &OutFailReason)
```

<a id="sym-1512149"></a>

## FLocalizationTargetDescriptor::ReadArray

Source/Runtime/Projects/Private/LocalizationDescriptor.cpp, строка 158 · function

```
bool FLocalizationTargetDescriptor::ReadArray(const FJsonObject & InObject,const TCHAR * InName,TArray<FLocalizationTargetDescriptor> & OutTargets,FText * OutFailReason)
```

Возвращает результат UE::Projects::Private::ReadArrayFromDefaultJson с аргументами InObject, InName, OutTargets, OutFailReason. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158–161

```
160 Возвращает UE::Projects::Private::ReadArrayFromDefaultJson(InObject, InName, OutTargets, OutFailReason)
```

<a id="sym-1512150"></a>

## FLocalizationTargetDescriptor::ReadArray

Source/Runtime/Projects/Private/LocalizationDescriptor.cpp, строка 163 · function

```
bool FLocalizationTargetDescriptor::ReadArray(const FJsonObject & InObject,const TCHAR * InName,TArray<FLocalizationTargetDescriptor> & OutTargets,FText & OutFailReason)
```

Возвращает результат UE::Projects::Private::ReadArrayFromDefaultJson с аргументами InObject, InName, OutTargets, &OutFailReason. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 163–166

```
165 Возвращает UE::Projects::Private::ReadArrayFromDefaultJson(InObject, InName, OutTargets, &OutFailReason)
```

<a id="sym-1512151"></a>

## FLocalizationTargetDescriptor::Write

Source/Runtime/Projects/Private/LocalizationDescriptor.cpp, строка 168 · function

```
void FLocalizationTargetDescriptor::Write(TJsonWriter<> & Writer) const
```

AST · строки 168–174

```
170 Объявляет — TSharedRef<FJsonObject> DescriptorJsonObject = MakeShared<FJsonObject>();
171 Вызывает UpdateJson(*DescriptorJsonObject)
173 Вызывает FJsonSerializer::Serialize(DescriptorJsonObject, Writer)
```

<a id="sym-1512152"></a>

## FLocalizationTargetDescriptor::UpdateJson

Source/Runtime/Projects/Private/LocalizationDescriptor.cpp, строка 176 · function

```
void FLocalizationTargetDescriptor::UpdateJson(FJsonObject & JsonObject) const
```

AST · строки 176–181

```
178 Вызывает JsonObject.SetStringField(TEXT("Name"), Name)
179 Вызывает JsonObject.SetStringField(TEXT("LoadingPolicy"), FString(ELocalizationTargetDescriptorLoadingPolicy::ToString(LoadingPolicy)))
180 Вызывает JsonObject.SetStringField(TEXT("ConfigGenerationPolicy"), FString(ELocalizationConfigGenerationPolicy::ToString(ConfigGenerationPolicy)))
```

<a id="sym-1512153"></a>

## FLocalizationTargetDescriptor::WriteArray

Source/Runtime/Projects/Private/LocalizationDescriptor.cpp, строка 183 · function

```
void FLocalizationTargetDescriptor::WriteArray(TJsonWriter<> & Writer,const TCHAR * ArrayName,const TArray<FLocalizationTargetDescriptor> & Descriptors)
```

AST · строки 183–194

```
185 Если (Descriptors.Num() > 0)
187   Вызывает Writer.WriteArrayStart(ArrayName)
188   Перебор — for (const FLocalizationTargetDescriptor& Descriptor : Descriptors)
190     Вызывает Descriptor.Write(Writer)
192   Вызывает Writer.WriteArrayEnd()
```

<a id="sym-1512154"></a>

## FLocalizationTargetDescriptor::UpdateArray

Source/Runtime/Projects/Private/LocalizationDescriptor.cpp, строка 196 · function

```
void FLocalizationTargetDescriptor::UpdateArray(FJsonObject & JsonObject,const TCHAR * ArrayName,const TArray<FLocalizationTargetDescriptor> & Descriptors)
```

AST · строки 196–205

```
198 Операция — typedef FJsonObjectArrayUpdater<FLocalizationTargetDescriptor, FString> FLocTargetDescJsonArrayUpdater;
200 Вызывает FLocTargetDescJsonArrayUpdater::Execute( JsonObject, ArrayName, Descriptors, FLocTargetDescJsonArrayUpdater::FGetElementKey::CreateStatic(LocalizationDescriptor::GetDescriptorKey), FLocTargetDescJsonArrayUpdater::FTryGetJsonObjectKey::CreateStatic(LocalizationDescriptor::TryGetDescriptorJsonObjectKey), FLocTargetDescJsonArrayUpdater::FUpdateJsonObject::CreateStatic(LocalizationDescriptor::UpdateDescriptorJsonObject))
```

<a id="sym-1512155"></a>

## FLocalizationTargetDescriptor::ShouldLoadLocalizationTarget

Source/Runtime/Projects/Private/LocalizationDescriptor.cpp, строка 207 · function

```
bool FLocalizationTargetDescriptor::ShouldLoadLocalizationTarget() const
```

AST · строки 207–244

```
209 Выбор ветви — switch (LoadingPolicy)
211   Ветка ELocalizationTargetDescriptorLoadingPolicy::Never
212     Возвращает false
214   Ветка ELocalizationTargetDescriptorLoadingPolicy::Always
215     Возвращает true
217   Ветка ELocalizationTargetDescriptorLoadingPolicy::Editor
218     Возвращает WITH_EDITOR
220   Ветка ELocalizationTargetDescriptorLoadingPolicy::Game
221     Возвращает FApp::IsGame() || FTextLocalizationManager::Get().ShouldForceLoadGameLocalization()
223   Ветка ELocalizationTargetDescriptorLoadingPolicy::PropertyNames
224   Ветка препроцессора — #if WITH_EDITOR
226     Объявляет — bool bShouldUseLocalizedPropertyNames = false;
227     Если (!GConfig->GetBool(TEXT("Internationalization"), TEXT("ShouldUseLocalizedPropertyNames"), bShouldUseLocalizedPropertyNames, GEditorSettingsIni))
229       Вызывает GConfig->GetBool(TEXT("Internationalization"), TEXT("ShouldUseLocalizedPropertyNames"), bShouldUseLocalizedPropertyNames, GEngineIni)
231     Возвращает bShouldUseLocalizedPropertyNames
233     Ветка препроцессора — #else // WITH_EDITOR
234       Возвращает false
237   Ветка ELocalizationTargetDescriptorLoadingPolicy::ToolTips
238     Возвращает WITH_EDITOR
240   Ветка default
241     Вызывает ensureMsgf(false, TEXT("FLocalizationTargetDescriptor::ShouldLoadLocalizationTarget - Unrecognized ELocalizationTargetDescriptorLoadingPolicy value: %i"), LoadingPolicy)
242     Возвращает false
```

<a id="sym-1512156"></a>

## ModuleDescriptor::GetModuleKey

Source/Runtime/Projects/Private/ModuleDescriptor.cpp, строка 17 · function

```
FString ModuleDescriptor::GetModuleKey(const FModuleDescriptor & Module)
```

Возвращает результат Module.Name.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–20

```
19 Возвращает Module.Name.ToString()
```

<a id="sym-1512157"></a>

## ModuleDescriptor::TryGetModuleJsonObjectKey

Source/Runtime/Projects/Private/ModuleDescriptor.cpp, строка 22 · function

```
bool ModuleDescriptor::TryGetModuleJsonObjectKey(const FJsonObject & JsonObject,FString & OutKey)
```

AST · строки 22–25

```
24 Возвращает JsonObject.TryGetStringField(TEXT("Name"), OutKey)
```

<a id="sym-1512158"></a>

## ModuleDescriptor::UpdateModuleJsonObject

Source/Runtime/Projects/Private/ModuleDescriptor.cpp, строка 27 · function

```
void ModuleDescriptor::UpdateModuleJsonObject(const FModuleDescriptor & Module,FJsonObject & JsonObject)
```

Передаёт управление Module.UpdateJson с аргументами JsonObject. Сам вызов записан как отдельная инструкция.

AST · строки 27–30

```
29 Вызывает Module.UpdateJson(JsonObject)
```

<a id="sym-1512159"></a>

## ELoadingPhase::FromString

Source/Runtime/Projects/Private/ModuleDescriptor.cpp, строка 33 · function

```
ELoadingPhase::Type ELoadingPhase::FromString(const TCHAR * String)
```

AST · строки 33–45

```
35 Объявляет — ELoadingPhase::Type TestType = (ELoadingPhase::Type)0;
36 Цикл — for(; TestType < ELoadingPhase::Max; TestType = (ELoadingPhase::Type)(TestType + 1))
38   Объявляет — const TCHAR *TestString = ToString(TestType);
39   Если (FCString::Stricmp(String, TestString) == 0)
41     Выходит из ближайшего цикла или switch — break;
44 Возвращает TestType
```

<a id="sym-1512160"></a>

## ELoadingPhase::ToString

Source/Runtime/Projects/Private/ModuleDescriptor.cpp, строка 47 · function

```
const TCHAR * ELoadingPhase::ToString(const ELoadingPhase::Type Value)
```

AST · строки 47–85

```
49 Выбор ветви — switch( Value )
51   Ветка Default
52     Возвращает TEXT( "Default" )
54   Ветка PostDefault
55     Возвращает TEXT( "PostDefault" )
57   Ветка PreDefault
58     Возвращает TEXT( "PreDefault" )
60   Ветка PostConfigInit
61     Возвращает TEXT( "PostConfigInit" )
63   Ветка PostSplashScreen
64     Возвращает TEXT("PostSplashScreen")
66   Ветка PreEarlyLoadingScreen
67     Возвращает TEXT("PreEarlyLoadingScreen")
69   Ветка PreLoadingScreen
70     Возвращает TEXT( "PreLoadingScreen" )
72   Ветка PostEngineInit
73     Возвращает TEXT( "PostEngineInit" )
75   Ветка EarliestPossible
76     Возвращает TEXT("EarliestPossible")
78   Ветка None
79     Возвращает TEXT( "None" )
81   Ветка default
82     Вызывает ensureMsgf( false, TEXT( "Unrecognized ELoadingPhase value: %i" ), Value )
83     Возвращает NULL
```

<a id="sym-1512161"></a>

## EHostType::FromString

Source/Runtime/Projects/Private/ModuleDescriptor.cpp, строка 87 · function

```
EHostType::Type EHostType::FromString(const TCHAR * String)
```

AST · строки 87–99

```
89 Объявляет — EHostType::Type TestType = (EHostType::Type)0;
90 Цикл — for(; TestType < EHostType::Max; TestType = (EHostType::Type)(TestType + 1))
92   Объявляет — const TCHAR *TestString = ToString(TestType);
93   Если (FCString::Stricmp(String, TestString) == 0)
95     Выходит из ближайшего цикла или switch — break;
98 Возвращает TestType
```

<a id="sym-1512162"></a>

## EHostType::ToString

Source/Runtime/Projects/Private/ModuleDescriptor.cpp, строка 101 · function

```
const TCHAR * EHostType::ToString(const EHostType::Type Value)
```

AST · строки 101–151

```
103 Выбор ветви — switch( Value )
105   Ветка Runtime
106     Возвращает TEXT( "Runtime" )
108   Ветка RuntimeNoCommandlet
109     Возвращает TEXT( "RuntimeNoCommandlet" )
111   Ветка RuntimeAndProgram
112     Возвращает TEXT( "RuntimeAndProgram" )
114   Ветка CookedOnly
115     Возвращает TEXT( "CookedOnly" )
117   Ветка UncookedOnly
118     Возвращает TEXT( "UncookedOnly" )
120   Ветка Developer
121     Возвращает TEXT( "Developer" )
123   Ветка DeveloperTool
124     Возвращает TEXT( "DeveloperTool" )
126   Ветка Editor
127     Возвращает TEXT( "Editor" )
129   Ветка EditorNoCommandlet
130     Возвращает TEXT( "EditorNoCommandlet" )
132   Ветка EditorAndProgram
133     Возвращает TEXT( "EditorAndProgram" )
135   Ветка Program
136     Возвращает TEXT("Program")
138   Ветка ServerOnly
139     Возвращает TEXT("ServerOnly")
141   Ветка ClientOnly
142     Возвращает TEXT("ClientOnly")
144   Ветка ClientOnlyNoCommandlet
145     Возвращает TEXT("ClientOnlyNoCommandlet")
147   Ветка default
148     Вызывает ensureMsgf( false, TEXT( "Unrecognized EModuleType value: %i" ), Value )
149     Возвращает NULL
```

<a id="sym-1512163"></a>

## FModuleDescriptor::FModuleDescriptor

Source/Runtime/Projects/Private/ModuleDescriptor.cpp, строка 153 · function

```
FModuleDescriptor::FModuleDescriptor(const FName InName,EHostType::Type InType,ELoadingPhase::Type InLoadingPhase)
```

AST · строки 153–159

```
154 Инициализирует — : Name(InName) , Type(InType) , LoadingPhase(InLoadingPhase) , bHasExplicitPlatforms(false)
158 Пустое тело функции.
```

<a id="sym-1512164"></a>

## UE::Projects::Private::Read

Source/Runtime/Projects/Private/ModuleDescriptor.cpp, строка 162 · function

```
TOptional<FText> UE::Projects::Private::Read(UE::Json::FConstObject Object,FModuleDescriptor & Out)
```

Границы Ctags · строки 162–253

```
165 Объявляет — FString NameValue;
166 Если (!TryGetStringField(Object, TEXT("Name"), NameValue))
168   Возвращает LOCTEXT("ModuleWithoutAName", "Found a 'Module' entry with a missing 'Name' field")
170 Записывает в Out.Name значение FName(*NameValue)
173 Объявляет — FString TypeValue;
174 Если (!TryGetStringField(Object, TEXT("Type"), TypeValue))
176   Возвращает FText::Format( LOCTEXT( "ModuleWithoutAType", "Found Module entry '{0}' with a missing 'Type' field" ), FText::FromName(Out.Name))
179 Записывает в Out.Type значение EHostType::FromString(*TypeValue)
180 Если (Out.Type == EHostType::Max)
182   Возвращает FText::Format( LOCTEXT( "ModuleWithInvalidType", "Module entry '{0}' specified an unrecognized module Type '{1}'" ), FText::FromName(Out.Name), FText::FromString(TypeValue) )
186 Объявляет — FString LoadingPhaseValue;
187 Если (TryGetStringField(Object, TEXT("LoadingPhase"), LoadingPhaseValue))
189   Записывает в Out.LoadingPhase значение ELoadingPhase::FromString(*LoadingPhaseValue)
190   Если (Out.LoadingPhase == ELoadingPhase::Max)
192     Возвращает FText::Format( LOCTEXT( "ModuleWithInvalidLoadingPhase", "Module entry '{0}' specified an unrecognized module LoadingPhase '{1}'" ), FText::FromName(Out.Name), FText::FromString(LoadingPhaseValue) )
197 Вызывает TryGetStringArrayFieldWithDeprecatedFallback(Object, TEXT("PlatformAllowList"), TEXT("WhitelistPlatforms"), /*out*/ Out.PlatformAllowList)
198 Вызывает TryGetStringArrayFieldWithDeprecatedFallback(Object, TEXT("PlatformDenyList"), TEXT("BlacklistPlatforms"), /*out*/ Out.PlatformDenyList)
199 Вызывает TryGetBoolField(Object, TEXT("HasExplicitPlatforms"), Out.bHasExplicitPlatforms)
202 Вызывает TryGetEnumArrayFieldWithDeprecatedFallback(Object, TEXT("TargetAllowList"), TEXT("WhitelistTargets"), /*out*/ Out.TargetAllowList)
203 Вызывает TryGetEnumArrayFieldWithDeprecatedFallback(Object, TEXT("TargetDenyList"), TEXT("BlacklistTargets"), /*out*/ Out.TargetDenyList)
206 Вызывает TryGetEnumArrayFieldWithDeprecatedFallback(Object, TEXT("TargetConfigurationAllowList"), TEXT("WhitelistTargetConfigurations"), /*out*/ Out.TargetConfigurationAllowList)
207 Вызывает TryGetEnumArrayFieldWithDeprecatedFallback(Object, TEXT("TargetConfigurationDenyList"), TEXT("BlacklistTargetConfigurations"), /*out*/ Out.TargetConfigurationDenyList)
210 Вызывает TryGetStringArrayFieldWithDeprecatedFallback(Object, TEXT("ProgramAllowList"), TEXT("WhitelistPrograms"), /*out*/ Out.ProgramAllowList)
211 Вызывает TryGetStringArrayFieldWithDeprecatedFallback(Object, TEXT("ProgramDenyList"), TEXT("BlacklistPrograms"), /*out*/ Out.ProgramDenyList)
214 Вызывает TryGetStringArrayField(Object, TEXT("AdditionalDependencies"), Out.AdditionalDependencies)
217 Вызывает TryGetStringArrayField(Object, TEXT("GameTargetAllowList"), Out.GameTargetAllowList)
218 Вызывает TryGetStringArrayField(Object, TEXT("GameTargetDenyList"), Out.GameTargetDenyList)
221 Объявляет — auto ReadPlatformArchitectureList = [&Out, Object]( const TCHAR* FieldName, TMap<FString,TArray<FString>>& OutPlatformArchitectureList ) -> TOptional<FText> { TArray<FString> PlatformArchitecturePairs; TryGetStringArrayField(Object, FieldName, PlatformArchitecturePairs); for (const FString& PlatformArchitecturePair : PlatformArchitecturePairs) { FString Platform, Architecture; if (!PlatformArchitecturePair.Split(TEXT(":"), &Platform, &Architecture)) { return FText::Format( LOCTEXT( "ModuleWithInvalidPlatformArchitecture", "Module entry '{0}' specified an unrecognized Platform:Architecture pair '{1}'" ), FText::FromName(Out.Name), FText::FromString(PlatformArchitecturePair) ); } OutPlatformArchitectureList.FindOrAdd(Platform).AddUnique(Architecture); } return {}; };
239 Объявляет — TOptional<FText> ErrorResult = ReadPlatformArchitectureList(TEXT("PlatformArchitectureAllowList"), Out.PlatformArchitectureAllowList);
240 Если (ErrorResult)
242   Возвращает ErrorResult
245 Записывает в ErrorResult значение ReadPlatformArchitectureList(TEXT("PlatformArchitectureDenyList"), Out.PlatformArchitectureDenyList)
247 Если (ErrorResult)
249   Возвращает ErrorResult
252 Возвращает {}
```

<a id="sym-1512165"></a>

## UE::Projects::Private::Read::__anon67a15f110102

Source/Runtime/Projects/Private/ModuleDescriptor.cpp, строка 222 · function

```
TOptional<FText> UE::Projects::Private::Read::__anon67a15f110102( const TCHAR* FieldName, TMap<FString,TArray<FString>>& OutPlatformArchitectureList )
```

Лямбда AST · строки 222–237

```
221 Захват лямбды — [&Out, Object]
223 Объявляет — TArray<FString> PlatformArchitecturePairs;
224 Вызывает TryGetStringArrayField(Object, FieldName, PlatformArchitecturePairs)
225 Перебор — for (const FString& PlatformArchitecturePair : PlatformArchitecturePairs)
227   Объявляет — FString Platform, Architecture;
228   Если (!PlatformArchitecturePair.Split(TEXT(":"), &Platform, &Architecture))
230     Возвращает FText::Format( LOCTEXT( "ModuleWithInvalidPlatformArchitecture", "Module entry '{0}' specified an unrecognized Platform:Architecture pair '{1}'" ), FText::FromName(Out.Name), FText::FromString(PlatformArchitecturePair) )
233   Вызывает OutPlatformArchitectureList.FindOrAdd(Platform).AddUnique(Architecture)
236 Возвращает {}
```

<a id="sym-1512166"></a>

## FModuleDescriptor::Read

Source/Runtime/Projects/Private/ModuleDescriptor.cpp, строка 255 · function

```
bool FModuleDescriptor::Read(const FJsonObject & Object,FText * OutFailReason)
```

Возвращает результат UE::Projects::Private::ReadFromDefaultJson с аргументами Object, *this, OutFailReason. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 255–258

```
257 Возвращает UE::Projects::Private::ReadFromDefaultJson(Object, *this, OutFailReason)
```

<a id="sym-1512167"></a>

## FModuleDescriptor::Read

Source/Runtime/Projects/Private/ModuleDescriptor.cpp, строка 260 · function

```
bool FModuleDescriptor::Read(const FJsonObject & Object,FText & OutFailReason)
```

Возвращает результат UE::Projects::Private::ReadFromDefaultJson с аргументами Object, *this, &OutFailReason. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 260–263

```
262 Возвращает UE::Projects::Private::ReadFromDefaultJson(Object, *this, &OutFailReason)
```

<a id="sym-1512168"></a>

## FModuleDescriptor::ReadArray

Source/Runtime/Projects/Private/ModuleDescriptor.cpp, строка 265 · function

```
bool FModuleDescriptor::ReadArray(const FJsonObject & Object,const TCHAR * Name,TArray<FModuleDescriptor> & OutModules,FText * OutFailReason)
```

Возвращает результат UE::Projects::Private::ReadArrayFromDefaultJson с аргументами Object, Name, OutModules, OutFailReason. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 265–268

```
267 Возвращает UE::Projects::Private::ReadArrayFromDefaultJson(Object, Name, OutModules, OutFailReason)
```

<a id="sym-1512169"></a>

## FModuleDescriptor::ReadArray

Source/Runtime/Projects/Private/ModuleDescriptor.cpp, строка 270 · function

```
bool FModuleDescriptor::ReadArray(const FJsonObject & Object,const TCHAR * Name,TArray<FModuleDescriptor> & OutModules,FText & OutFailReason)
```

Возвращает результат UE::Projects::Private::ReadArrayFromDefaultJson с аргументами Object, Name, OutModules, &OutFailReason. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 270–273

```
272 Возвращает UE::Projects::Private::ReadArrayFromDefaultJson(Object, Name, OutModules, &OutFailReason)
```

<a id="sym-1512170"></a>

## FModuleDescriptor::Write

Source/Runtime/Projects/Private/ModuleDescriptor.cpp, строка 275 · function

```
void FModuleDescriptor::Write(TJsonWriter<> & Writer) const
```

AST · строки 275–281

```
277 Объявляет — TSharedRef<FJsonObject> ModuleJsonObject = MakeShared<FJsonObject>();
278 Вызывает UpdateJson(*ModuleJsonObject)
280 Вызывает FJsonSerializer::Serialize(ModuleJsonObject, Writer)
```

<a id="sym-1512171"></a>

## FModuleDescriptor::UpdateJson

Source/Runtime/Projects/Private/ModuleDescriptor.cpp, строка 283 · function

```
void FModuleDescriptor::UpdateJson(FJsonObject & JsonObject) const
```

AST · строки 283–495

```
285 Вызывает JsonObject.SetStringField(TEXT("Name"), Name.ToString())
286 Вызывает JsonObject.SetStringField(TEXT("Type"), FString(EHostType::ToString(Type)))
287 Вызывает JsonObject.SetStringField(TEXT("LoadingPhase"), FString(ELoadingPhase::ToString(LoadingPhase)))
289 Если (PlatformAllowList.Num() > 0)
291   Объявляет — TArray<TSharedPtr<FJsonValue>> PlatformAllowListValues;
292   Перебор — for (const FString& Entry : PlatformAllowList)
294     Вызывает PlatformAllowListValues.Add(MakeShareable(new FJsonValueString(Entry)))
296   Вызывает JsonObject.SetArrayField(TEXT("PlatformAllowList"), PlatformAllowListValues)
298 Иначе
300   Вызывает JsonObject.RemoveField(TEXT("PlatformAllowList"))
303 Если (PlatformDenyList.Num() > 0)
305   Объявляет — TArray<TSharedPtr<FJsonValue>> PlatformDenyListValues;
306   Перебор — for (const FString& Entry : PlatformDenyList)
308     Вызывает PlatformDenyListValues.Add(MakeShareable(new FJsonValueString(Entry)))
310   Вызывает JsonObject.SetArrayField(TEXT("PlatformDenyList"), PlatformDenyListValues)
312 Иначе
314   Вызывает JsonObject.RemoveField(TEXT("PlatformDenyList"))
318 Объявляет — auto GetPlatformArchitectureListValues = []( const TMap<FString,TArray<FString>>& PlatformArchitectureList ) { TArray<TSharedPtr<FJsonValue>> ListValues; for (const TPair<FString,TArray<FString>>& Pairs : PlatformArchitectureList) { for (const FString& Value : Pairs.Value) { FString PlatformArchitectureValue = Pairs.Key + TEXT(":") + Value; ListValues.Add(MakeShareable(new FJsonValueString(PlatformArchitectureValue))); } } return ListValues; };
333 Если (PlatformArchitectureAllowList.Num() > 0)
335   Вызывает JsonObject.SetArrayField(TEXT("PlatformArchitectureAllowList"), GetPlatformArchitectureListValues(PlatformArchitectureAllowList))
337 Иначе
339   Вызывает JsonObject.RemoveField(TEXT("PlatformArchitectureAllowList"))
342 Если (PlatformArchitectureDenyList.Num() > 0)
344   Вызывает JsonObject.SetArrayField(TEXT("PlatformArchitectureDenyList"), GetPlatformArchitectureListValues(PlatformArchitectureDenyList))
346 Иначе
348   Вызывает JsonObject.RemoveField(TEXT("PlatformArchitectureDenyList"))
352 Если (TargetAllowList.Num() > 0)
354   Объявляет — TArray<TSharedPtr<FJsonValue>> TargetAllowListValues;
355   Перебор — for (EBuildTargetType Target : TargetAllowList)
357     Вызывает TargetAllowListValues.Add(MakeShareable(new FJsonValueString(LexToString(Target))))
359   Вызывает JsonObject.SetArrayField(TEXT("TargetAllowList"), TargetAllowListValues)
361 Иначе
363   Вызывает JsonObject.RemoveField(TEXT("TargetAllowList"))
366 Если (TargetDenyList.Num() > 0)
368   Объявляет — TArray<TSharedPtr<FJsonValue>> TargetDenyListValues;
369   Перебор — for (EBuildTargetType Target : TargetDenyList)
371     Вызывает TargetDenyListValues.Add(MakeShareable(new FJsonValueString(LexToString(Target))))
373   Вызывает JsonObject.SetArrayField(TEXT("TargetDenyList"), TargetDenyListValues)
375 Иначе
377   Вызывает JsonObject.RemoveField(TEXT("TargetDenyList"))
380 Если (TargetConfigurationAllowList.Num() > 0)
382   Объявляет — TArray<TSharedPtr<FJsonValue>> TargetConfigurationAllowListValues;
383   Перебор — for (EBuildConfiguration Config : TargetConfigurationAllowList)
385     Вызывает TargetConfigurationAllowListValues.Add(MakeShareable(new FJsonValueString(LexToString(Config))))
387   Вызывает JsonObject.SetArrayField(TEXT("TargetConfigurationAllowList"), TargetConfigurationAllowListValues)
389 Иначе
391   Вызывает JsonObject.RemoveField(TEXT("TargetConfigurationAllowList"))
394 Если (TargetConfigurationDenyList.Num() > 0)
396   Объявляет — TArray<TSharedPtr<FJsonValue>> TargetConfigurationDenyListValues;
397   Перебор — for (EBuildConfiguration Config : TargetConfigurationDenyList)
399     Вызывает TargetConfigurationDenyListValues.Add(MakeShareable(new FJsonValueString(LexToString(Config))))
401   Вызывает JsonObject.SetArrayField(TEXT("TargetConfigurationDenyList"), TargetConfigurationDenyListValues)
403 Иначе
405   Вызывает JsonObject.RemoveField(TEXT("TargetConfigurationDenyList"))
408 Если (ProgramAllowList.Num() > 0)
410   Объявляет — TArray<TSharedPtr<FJsonValue>> ProgramAllowListValues;
411   Перебор — for (const FString& Program : ProgramAllowList)
413     Вызывает ProgramAllowListValues.Add(MakeShareable(new FJsonValueString(Program)))
415   Вызывает JsonObject.SetArrayField(TEXT("ProgramAllowList"), ProgramAllowListValues)
417 Иначе
419   Вызывает JsonObject.RemoveField(TEXT("ProgramAllowList"))
422 Если (ProgramDenyList.Num() > 0)
424   Объявляет — TArray<TSharedPtr<FJsonValue>> ProgramDenyListValues;
425   Перебор — for (const FString& Program : ProgramDenyList)
427     Вызывает ProgramDenyListValues.Add(MakeShareable(new FJsonValueString(Program)))
429   Вызывает JsonObject.SetArrayField(TEXT("ProgramDenyList"), ProgramDenyListValues)
431 Иначе
433   Вызывает JsonObject.RemoveField(TEXT("ProgramDenyList"))
435 Если (GameTargetAllowList.Num() > 0)
437   Объявляет — TArray<TSharedPtr<FJsonValue>> GameTargetAllowListValues;
438   Перебор — for (const FString& Program : ProgramAllowList)
440     Вызывает GameTargetAllowListValues.Add(MakeShareable(new FJsonValueString(Program)))
442   Вызывает JsonObject.SetArrayField(TEXT("GameTargetAllowList"), GameTargetAllowListValues)
444 Иначе
446   Вызывает JsonObject.RemoveField(TEXT("GameTargetAllowList"))
449 Если (GameTargetDenyList.Num() > 0)
451   Объявляет — TArray<TSharedPtr<FJsonValue>> GameTargetDenyListValues;
452   Перебор — for (const FString& Program : ProgramDenyList)
454     Вызывает GameTargetDenyListValues.Add(MakeShareable(new FJsonValueString(Program)))
456   Вызывает JsonObject.SetArrayField(TEXT("GameTargetDenyList"), GameTargetDenyListValues)
458 Иначе
460   Вызывает JsonObject.RemoveField(TEXT("GameTargetDenyList"))
463 Если (AdditionalDependencies.Num() > 0)
465   Объявляет — TArray<TSharedPtr<FJsonValue>> AdditionalDependencyValues;
466   Перебор — for (const FString& AdditionalDependency : AdditionalDependencies)
468     Вызывает AdditionalDependencyValues.Add(MakeShareable(new FJsonValueString(AdditionalDependency)))
470   Вызывает JsonObject.SetArrayField(TEXT("AdditionalDependencies"), AdditionalDependencyValues)
472 Иначе
474   Вызывает JsonObject.RemoveField(TEXT("AdditionalDependencies"))
477 Если (bHasExplicitPlatforms)
479   Вызывает JsonObject.SetBoolField(TEXT("HasExplicitPlatforms"), bHasExplicitPlatforms)
481 Иначе
483   Вызывает JsonObject.RemoveField(TEXT("HasExplicitPlatforms"))
487 Вызывает JsonObject.RemoveField(TEXT("WhitelistPlatforms"))
488 Вызывает JsonObject.RemoveField(TEXT("BlacklistPlatforms"))
489 Вызывает JsonObject.RemoveField(TEXT("WhitelistTargets"))
490 Вызывает JsonObject.RemoveField(TEXT("BlacklistTargets"))
491 Вызывает JsonObject.RemoveField(TEXT("WhitelistTargetConfigurations"))
492 Вызывает JsonObject.RemoveField(TEXT("BlacklistTargetConfigurations"))
493 Вызывает JsonObject.RemoveField(TEXT("WhitelistPrograms"))
494 Вызывает JsonObject.RemoveField(TEXT("BlacklistPrograms"))
```

<a id="sym-1512172"></a>

## FModuleDescriptor::UpdateJson::__anon67a15f110202

Source/Runtime/Projects/Private/ModuleDescriptor.cpp, строка 319 · function

```
FModuleDescriptor::UpdateJson::__anon67a15f110202( const TMap<FString,TArray<FString>>& PlatformArchitectureList )
```

Лямбда AST · строки 319–331

```
318 Захват лямбды — []
320 Объявляет — TArray<TSharedPtr<FJsonValue>> ListValues;
321 Перебор — for (const TPair<FString,TArray<FString>>& Pairs : PlatformArchitectureList)
323   Перебор — for (const FString& Value : Pairs.Value)
325     Объявляет — FString PlatformArchitectureValue = Pairs.Key + TEXT(":") + Value;
326     Вызывает ListValues.Add(MakeShareable(new FJsonValueString(PlatformArchitectureValue)))
330 Возвращает ListValues
```

<a id="sym-1512173"></a>

## FModuleDescriptor::WriteArray

Source/Runtime/Projects/Private/ModuleDescriptor.cpp, строка 497 · function

```
void FModuleDescriptor::WriteArray(TJsonWriter<> & Writer,const TCHAR * ArrayName,const TArray<FModuleDescriptor> & Modules)
```

AST · строки 497–508

```
499 Если (Modules.Num() > 0)
501   Вызывает Writer.WriteArrayStart(ArrayName)
502   Перебор — for(const FModuleDescriptor& Module : Modules)
504     Вызывает Module.Write(Writer)
506   Вызывает Writer.WriteArrayEnd()
```

<a id="sym-1512174"></a>

## FModuleDescriptor::UpdateArray

Source/Runtime/Projects/Private/ModuleDescriptor.cpp, строка 510 · function

```
void FModuleDescriptor::UpdateArray(FJsonObject & JsonObject,const TCHAR * ArrayName,const TArray<FModuleDescriptor> & Modules)
```

AST · строки 510–519

```
512 Операция — typedef FJsonObjectArrayUpdater<FModuleDescriptor, FString> FModuleJsonArrayUpdater;
514 Вызывает FModuleJsonArrayUpdater::Execute( JsonObject, ArrayName, Modules, FModuleJsonArrayUpdater::FGetElementKey::CreateStatic(ModuleDescriptor::GetModuleKey), FModuleJsonArrayUpdater::FTryGetJsonObjectKey::CreateStatic(ModuleDescriptor::TryGetModuleJsonObjectKey), FModuleJsonArrayUpdater::FUpdateJsonObject::CreateStatic(ModuleDescriptor::UpdateModuleJsonObject))
```

<a id="sym-1512175"></a>

## FModuleDescriptor::IsCompiledInConfiguration

Source/Runtime/Projects/Private/ModuleDescriptor.cpp, строка 521 · function

```
bool FModuleDescriptor::IsCompiledInConfiguration(const FString & Platform,EBuildConfiguration Configuration,const FString & TargetName,EBuildTargetType TargetType,bool bBuildDeveloperTools,bool bBuildRequiresCookedData,const FString & Architecture) const
```

AST · строки 521–631

```
524 Если ((bHasExplicitPlatforms || PlatformAllowList.Num() > 0) && !PlatformAllowList.Contains(Platform))
526   Возвращает false
530 Если (PlatformDenyList.Contains(Platform))
532   Возвращает false
536 Если (!Architecture.IsEmpty() && PlatformArchitectureAllowList.Contains(Platform) && !PlatformArchitectureAllowList[Platform].Contains(Architecture))
538   Возвращает false
542 Вызывает checkf(!(PlatformArchitectureDenyList.Contains(Platform) && Architecture == TEXT("MULTI")), TEXT("PlatformArchitectureDenyList does not support %s Multi-architecture builds (%s)"), *Platform, *Name.ToString())
543 Если (!Architecture.IsEmpty() && PlatformArchitectureDenyList.Contains(Platform) && PlatformArchitectureDenyList[Platform].Contains(Architecture))
545   Возвращает false
549 Если (TargetAllowList.Num() > 0 && !TargetAllowList.Contains(TargetType))
551   Возвращает false
555 Если (TargetDenyList.Contains(TargetType))
557   Возвращает false
561 Если (TargetConfigurationAllowList.Num() > 0 && !TargetConfigurationAllowList.Contains(Configuration))
563   Возвращает false
567 Если (TargetConfigurationDenyList.Contains(Configuration))
569   Возвращает false
573 Если (TargetType == EBuildTargetType::Program)
576   Если (ProgramAllowList.Num() > 0)
578     Возвращает ProgramAllowList.Contains(TargetName)
582   Если (ProgramDenyList.Contains(TargetName))
584     Возвращает false
587 Иначе
589   Если (GameTargetAllowList.Num() > 0 && !GameTargetAllowList.Contains(TargetName))
591     Возвращает false
594   Если (GameTargetDenyList.Contains(TargetName))
596     Возвращает false
601 Выбор ветви — switch (Type)
603   Ветка EHostType::Runtime
604   Ветка EHostType::RuntimeNoCommandlet
605     Возвращает TargetType != EBuildTargetType::Program
606   Ветка EHostType::RuntimeAndProgram
607     Возвращает true
608   Ветка EHostType::CookedOnly
609     Возвращает bBuildRequiresCookedData
610   Ветка EHostType::UncookedOnly
611     Возвращает !bBuildRequiresCookedData
612   Ветка EHostType::Developer
613     Возвращает TargetType == EBuildTargetType::Editor || TargetType == EBuildTargetType::Program
614   Ветка EHostType::DeveloperTool
615     Возвращает bBuildDeveloperTools
616   Ветка EHostType::Editor
617   Ветка EHostType::EditorNoCommandlet
618     Возвращает TargetType == EBuildTargetType::Editor
619   Ветка EHostType::EditorAndProgram
620     Возвращает TargetType == EBuildTargetType::Editor || TargetType == EBuildTargetType::Program
621   Ветка EHostType::Program
622     Возвращает TargetType == EBuildTargetType::Program
623   Ветка EHostType::ServerOnly
624     Возвращает TargetType != EBuildTargetType::Program && TargetType != EBuildTargetType::Client
625   Ветка EHostType::ClientOnly
626   Ветка EHostType::ClientOnlyNoCommandlet
627     Возвращает TargetType != EBuildTargetType::Program && TargetType != EBuildTargetType::Server
630 Возвращает false
```

<a id="sym-1512176"></a>

## FModuleDescriptor::IsCompiledInCurrentConfiguration

Source/Runtime/Projects/Private/ModuleDescriptor.cpp, строка 633 · function

```
bool FModuleDescriptor::IsCompiledInCurrentConfiguration() const
```

AST · строки 633–636

```
635 Возвращает IsCompiledInConfiguration(FPlatformMisc::GetUBTPlatform(), FApp::GetBuildConfiguration(), UE_APP_NAME, FApp::GetBuildTargetType(), !!WITH_UNREAL_DEVELOPER_TOOLS, FPlatformProperties::RequiresCookedData(), FPlatformMisc::GetUBTArchitecture())
```

<a id="sym-1512177"></a>

## FModuleDescriptor::IsLoadedInCurrentConfiguration

Source/Runtime/Projects/Private/ModuleDescriptor.cpp, строка 638 · function

```
bool FModuleDescriptor::IsLoadedInCurrentConfiguration() const
```

AST · строки 638–777

```
641 Если (!IsCompiledInCurrentConfiguration())
643   Возвращает false
648 Объявляет — EBuildTargetType TargetType = FApp::GetBuildTargetType();
649 Если (TargetType == EBuildTargetType::Program)
651   Объявляет — const FString TargetName = UE_APP_NAME;
654   Если (ProgramAllowList.Num() > 0)
656     Возвращает ProgramAllowList.Contains(TargetName)
660   Если (ProgramDenyList.Contains(TargetName))
662     Возвращает false
665 Иначе
667   Объявляет — const FString TargetName = UE_APP_NAME;
669   Если (GameTargetAllowList.Num() > 0 && !GameTargetAllowList.Contains(TargetName))
671     Возвращает false
674   Если (GameTargetDenyList.Contains(TargetName))
676     Возвращает false
681 Выбор ветви — switch (Type)
683   Ветка EHostType::RuntimeAndProgram
684   Ветка препроцессора — #if (WITH_ENGINE || WITH_PLUGIN_SUPPORT)
685     Возвращает true
686     Ветка препроцессора — #else
687       Выходит из ближайшего цикла или switch — break;
690   Ветка EHostType::Runtime
691   Ветка препроцессора — #if (WITH_ENGINE || WITH_PLUGIN_SUPPORT) && !IS_PROGRAM
692     Возвращает true
693     Ветка препроцессора — #else
694       Выходит из ближайшего цикла или switch — break;
697   Ветка EHostType::RuntimeNoCommandlet
698   Ветка препроцессора — #if (WITH_ENGINE || WITH_PLUGIN_SUPPORT) && !IS_PROGRAM
699     Если (!IsRunningCommandlet())
699       Возвращает true
700     Ветка препроцессора — #else
701       Выходит из ближайшего цикла или switch — break;
704   Ветка EHostType::CookedOnly
705     Возвращает FPlatformProperties::RequiresCookedData()
707   Ветка EHostType::UncookedOnly
708     Возвращает !FPlatformProperties::RequiresCookedData()
710   Ветка EHostType::Developer
711   Ветка препроцессора — #if WITH_EDITOR || IS_PROGRAM
712     Возвращает true
713     Ветка препроцессора — #else
714       Возвращает false
717   Ветка EHostType::DeveloperTool
718   Ветка препроцессора — #if WITH_UNREAL_DEVELOPER_TOOLS
719     Возвращает true
720     Ветка препроцессора — #else
721       Возвращает false
724   Ветка EHostType::Editor
725   Ветка препроцессора — #if WITH_EDITOR
726     Ветка препроцессора — #if !UE_EDITOR
728       Вызывает ensure(LoadingPhase != ELoadingPhase::PostConfigInit && LoadingPhase != ELoadingPhase::EarliestPossible)
730     Если (GIsEditor)
730       Возвращает true
732   Выходит из ближайшего цикла или switch — break;
734   Ветка EHostType::EditorNoCommandlet
735   Ветка препроцессора — #if WITH_EDITOR
736     Ветка препроцессора — #if !UE_EDITOR
738       Вызывает ensure(LoadingPhase != ELoadingPhase::PostConfigInit && LoadingPhase != ELoadingPhase::EarliestPossible)
740     Если (GIsEditor && !IsRunningCommandlet())
740       Возвращает true
742   Выходит из ближайшего цикла или switch — break;
744   Ветка EHostType::EditorAndProgram
745   Ветка препроцессора — #if WITH_EDITOR
746     Ветка препроцессора — #if !UE_EDITOR
748       Вызывает ensure(LoadingPhase != ELoadingPhase::PostConfigInit && LoadingPhase != ELoadingPhase::EarliestPossible)
750     Возвращает GIsEditor
751     Ветка препроцессора — #elif IS_PROGRAM
752       Возвращает true
753       Ветка препроцессора — #else
754         Возвращает false
757   Ветка EHostType::Program
758   Ветка препроцессора — #if WITH_PLUGIN_SUPPORT && IS_PROGRAM
759     Возвращает true
760     Ветка препроцессора — #else
761       Выходит из ближайшего цикла или switch — break;
764   Ветка EHostType::ServerOnly
765     Возвращает !FPlatformProperties::IsClientOnly()
767   Ветка EHostType::ClientOnlyNoCommandlet
768   Ветка препроцессора — #if (WITH_ENGINE || WITH_PLUGIN_SUPPORT) && !IS_PROGRAM
769     Возвращает (!IsRunningDedicatedServer()) && (!IsRunningCommandlet())
772   Ветка EHostType::ClientOnly
773     Возвращает !IsRunningDedicatedServer()
776 Возвращает false
```

<a id="sym-1512178"></a>

## FModuleDescriptor::LoadModulesForPhase

Source/Runtime/Projects/Private/ModuleDescriptor.cpp, строка 779 · function

```
void FModuleDescriptor::LoadModulesForPhase(ELoadingPhase::Type LoadingPhase,const TArray<FModuleDescriptor> & Modules,TMap<FName,EModuleLoadResult> & ModuleLoadErrors)
```

AST · строки 779–806

```
781 Объявляет — FScopedSlowTask SlowTask((float)Modules.Num());
782 Цикл — for (int Idx = 0; Idx < Modules.Num(); Idx++)
784   Вызывает SlowTask.EnterProgressFrame(1)
785   Объявляет — const FModuleDescriptor& Descriptor = Modules[Idx];
788   Если (!FModuleManager::Get().IsModuleLoaded(Descriptor.Name))
790     Если (LoadingPhase == Descriptor.LoadingPhase && Descriptor.IsLoadedInCurrentConfiguration())
796       Объявляет — EModuleLoadResult FailureReason;
797       Объявляет — IModuleInterface* ModuleInterface = FModuleManager::Get().LoadModuleWithFailureReason(Descriptor.Name, FailureReason);
798       Если (ModuleInterface == nullptr)
801         Вызывает ModuleLoadErrors.Add(Descriptor.Name, FailureReason)
```

<a id="sym-1512179"></a>

## FModuleDescriptor::UnloadModulesForPhase

Source/Runtime/Projects/Private/ModuleDescriptor.cpp, строка 808 · function

```
void FModuleDescriptor::UnloadModulesForPhase(ELoadingPhase::Type LoadingPhase,const TArray<FModuleDescriptor> & Modules,TMap<FName,EModuleUnloadResult> & OutErrors,bool bSkipUnload,bool bAllowUnloadCode)
```

AST · строки 808–841

```
810 Объявляет — FScopedSlowTask SlowTask((float)Modules.Num());
811 Перебор — for (const FModuleDescriptor& Descriptor : Modules)
813   Вызывает SlowTask.EnterProgressFrame()
815   Если (LoadingPhase != Descriptor.LoadingPhase)
817     Переходит к следующей итерации — continue;
820   Объявляет — IModuleInterface* Module = FModuleManager::Get().GetModule(Descriptor.Name);
821   Если (!Module)
823     Переходит к следующей итерации — continue;
826   Если (!Module->SupportsDynamicReloading())
828     Вызывает OutErrors.Add(Descriptor.Name, EModuleUnloadResult::UnloadNotSupported)
829     Переходит к следующей итерации — continue;
832   Если (bSkipUnload)
835     Переходит к следующей итерации — continue;
838   Вызывает Module->PreUnloadCallback()
839   Вызывает verify(FModuleManager::Get().UnloadModule(Descriptor.Name, false, bAllowUnloadCode))
```

<a id="sym-1512180"></a>

## FModuleDescriptor::CheckModuleCompatibility

Source/Runtime/Projects/Private/ModuleDescriptor.cpp, строка 844 · function

```
bool FModuleDescriptor::CheckModuleCompatibility(const TArray<FModuleDescriptor> & Modules,TArray<FString> & OutIncompatibleFiles)
```

AST · строки 844–860

```
846 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FModuleDescriptor::CheckModuleCompatibility)
848 Объявляет — FModuleManager& ModuleManager = FModuleManager::Get();
850 Объявляет — bool bResult = true;
851 Перебор — for (const FModuleDescriptor& Module : Modules)
853   Если (Module.IsCompiledInCurrentConfiguration() && !ModuleManager.IsModuleUpToDate(Module.Name))
855     Вызывает OutIncompatibleFiles.Add(Module.Name.ToString())
856     Записывает в bResult значение false
859 Возвращает bResult
```

<a id="sym-1512181"></a>

## UE::PluginDescriptor::Internal::ReadFile

Source/Runtime/Projects/Private/PluginDescriptor.cpp, строка 16 · function

```
bool UE::PluginDescriptor::Internal::ReadFile(const TCHAR * FileName,FString & Text,FText * OutFailReason)
```

AST · строки 16–27

```
18 Если (!FFileHelper::LoadFileToString(Text, FileName))
20   Если (OutFailReason)
22     Записывает в *OutFailReason значение FText::Format(LOCTEXT("FailedToLoadDescriptorFile", "Failed to open descriptor file '{0}'"), FText::FromStringView(FileName))
24   Возвращает false
26 Возвращает true
```

<a id="sym-1512182"></a>

## UE::PluginDescriptor::Internal::WriteFile

Source/Runtime/Projects/Private/PluginDescriptor.cpp, строка 29 · function

```
bool UE::PluginDescriptor::Internal::WriteFile(const TCHAR * FileName,const FString & Text,FText * OutFailReason)
```

AST · строки 29–40

```
31 Если (!FFileHelper::SaveStringToFile(Text, FileName))
33   Если (OutFailReason)
35     Записывает в *OutFailReason значение FText::Format(LOCTEXT("FailedToWriteDescriptorFile", "Failed to write plugin descriptor file '{0}'. Perhaps the file is Read-Only?"), FText::FromStringView(FileName))
37   Возвращает false
39 Возвращает true
```

<a id="sym-1512183"></a>

## UE::PluginDescriptor::Internal::DeserializeJson

Source/Runtime/Projects/Private/PluginDescriptor.cpp, строка 42 · function

```
TSharedPtr<FJsonObject> UE::PluginDescriptor::Internal::DeserializeJson(const FString & Text,FText * OutFailReason)
```

AST · строки 42–55

```
44 Объявляет — TSharedPtr<FJsonObject> JsonObject;
45 Объявляет — TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(Text);
46 Если (!FJsonSerializer::Deserialize(Reader, JsonObject) || !JsonObject.IsValid())
48   Если (OutFailReason)
50     Записывает в *OutFailReason значение FText::Format(LOCTEXT("FailedToReadDescriptorFile", "Failed to read file. {0}"), FText::FromString(Reader->GetErrorMessage()))
52   Возвращает TSharedPtr<FJsonObject>()
54 Возвращает JsonObject
```

<a id="sym-1512184"></a>

## FPluginDescriptor::GetFileExtension

Source/Runtime/Projects/Private/PluginDescriptor.cpp, строка 74 · function

```
const FString & FPluginDescriptor::GetFileExtension()
```

Границы Ctags · строки 74–78

```
76 Объявляет — static const FString Extension(".uplugin");
77 Возвращает Extension
```

<a id="sym-1512185"></a>

## FPluginDescriptor::FPluginDescriptor

Source/Runtime/Projects/Private/PluginDescriptor.cpp, строка 80 · function

```
FPluginDescriptor::FPluginDescriptor()
```

AST · строки 80–97

```
81 Инициализирует — : Version(0) , VerseScope(EVerseScope::PublicUser) , EnabledByDefault(EPluginEnabledByDefault::Unspecified) , bCanContainContent(false) , bCanContainVerse(false) , bIsBetaVersion(false) , bIsExperimentalVersion(false) , bInstalled(false) , bRequiresBuildPlatform(false) , bIsHidden(false) , bIsSealed(false) , bNoCode(false) , bExplicitlyLoaded(false) , bHasExplicitPlatforms(false) , bIsPluginExtension(false)
96 Пустое тело функции.
```

<a id="sym-1512186"></a>

## FPluginDescriptor::Load

Source/Runtime/Projects/Private/PluginDescriptor.cpp, строка 99 · function

```
bool FPluginDescriptor::Load(const TCHAR * FileName,FText * OutFailReason)
```

AST · строки 99–122

```
101 Ветка препроцессора — #if WITH_EDITOR
102   Вызывает CachedJson.Reset()
103   Вызывает AdditionalFieldsToWrite.Reset()
104   Вызывает AdditionalFieldsToRemove.Reset()
107 Объявляет — bool GotText = false;
108 Если (CustomPluginDescriptorReaderDelegate.IsBound())
110   Возвращает ReadWithCustomPluginDescriptorReader(FileName, OutFailReason)
112 Иначе
114   Объявляет — FString Text;
115   Если (UE::PluginDescriptor::Internal::ReadFile(FileName, Text, OutFailReason))
117     Возвращает Read(Text, OutFailReason)
121 Возвращает false
```

<a id="sym-1512187"></a>

## FPluginDescriptor::Load

Source/Runtime/Projects/Private/PluginDescriptor.cpp, строка 124 · function

```
bool FPluginDescriptor::Load(const FString & FileName,FText * OutFailReason)
```

Возвращает результат Load с аргументами *FileName, OutFailReason. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–127

```
126 Возвращает Load(*FileName, OutFailReason)
```

<a id="sym-1512188"></a>

## FPluginDescriptor::Load

Source/Runtime/Projects/Private/PluginDescriptor.cpp, строка 129 · function

```
bool FPluginDescriptor::Load(const FString & FileName,FText & OutFailReason)
```

Возвращает результат Load с аргументами *FileName, &OutFailReason. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–132

```
131 Возвращает Load(*FileName, &OutFailReason)
```

<a id="sym-1512189"></a>

## FPluginDescriptor::ReadWithCustomPluginDescriptorReader

Source/Runtime/Projects/Private/PluginDescriptor.cpp, строка 134 · function

```
bool FPluginDescriptor::ReadWithCustomPluginDescriptorReader(const TCHAR * FileName,FText * OutFailReason)
```

AST · строки 134–204

```
136 Объявляет — using namespace UE::Json;
138 Объявляет — TSharedPtr<FJsonObject> JsonObject = MakeShared<FJsonObject>();
139 Объявляет — bool RetryWithNative = true;
140 Если (CustomPluginDescriptorReaderDelegate.IsBound())
142   Записывает в RetryWithNative значение false
143   Объявляет — bool Success = CustomPluginDescriptorReaderDelegate.Execute(FileName, OutFailReason, JsonObject, RetryWithNative);
144   Если (!Success && !RetryWithNative)
146     Возвращает false
150 Если (!JsonObject.IsValid() || RetryWithNative)
152   Если (RetryWithNative)
155     Записывает в JsonObject значение MakeShared<FJsonObject>()
156     Объявляет — FString Text;
157     Если (UE::PluginDescriptor::Internal::ReadFile(FileName, Text, OutFailReason))
159       Возвращает Read(Text, OutFailReason)
162   Возвращает false
166 Ветка препроцессора — #if WITH_EDITOR
167   Вызывает CachedJson.Reset()
168   Вызывает AdditionalFieldsToWrite.Reset()
169   Вызывает AdditionalFieldsToRemove.Reset()
172 Объявляет — TOptional<FDocument> RapidJsonDocument = ConvertSharedJsonToRapidJsonDocument(*JsonObject);
173 Если (!RapidJsonDocument.IsSet())
175   Если (OutFailReason != nullptr)
177     Записывает в *OutFailReason значение FText::Format(LOCTEXT("InvalidDescriptorFile", "Internal error or malformed plugin descriptor file. {0}"), FText::FromString(FileName))
179   Возвращает false
182 Объявляет — TOptional<FConstObject> RootObject = GetRootObject(RapidJsonDocument.GetValue());
183 Если (RootObject.IsSet())
186   Если (TOptional<FText> ReadError = UE::Projects::Private::Read(*RootObject, *this))
188     Если (OutFailReason)
190       Записывает в *OutFailReason значение MoveTemp(*ReadError)
192     Возвращает false
196   Ветка препроцессора — #if WITH_EDITOR
197     Записывает в CachedJson значение JsonObject
198     Вызывает AdditionalFieldsToWrite.Reset()
199     Вызывает AdditionalFieldsToRemove.Reset()
201   Возвращает true
203 Возвращает false
```

<a id="sym-1512190"></a>

## FPluginDescriptor::Read

Source/Runtime/Projects/Private/PluginDescriptor.cpp, строка 206 · function

```
bool FPluginDescriptor::Read(const FString & Text,FText * OutFailReason)
```

AST · строки 206–252

```
208 Объявляет — using namespace UE::Json;
210 Ветка препроцессора — #if WITH_EDITOR
211   Вызывает CachedJson.Reset()
212   Вызывает AdditionalFieldsToWrite.Reset()
213   Вызывает AdditionalFieldsToRemove.Reset()
216 Объявляет — TValueOrError<FDocument, FParseError> ParseResult = Parse(Text);
219 Если (ParseResult.HasError())
221   Если (OutFailReason)
223     Записывает в *OutFailReason значение FText::Format(LOCTEXT("FailedToReadDescriptorFile", "Failed to read file. {0}"), FText::FromString(ParseResult.GetError().CreateMessage(Text)))
225   Возвращает false
228 Объявляет — FDocument Document = ParseResult.StealValue();
230 Объявляет — TOptional<FConstObject> RootObject = GetRootObject(Document);
231 Если (RootObject.IsSet())
234   Если (TOptional<FText> ReadError = UE::Projects::Private::Read(*RootObject, *this))
236     Если (OutFailReason)
238       Записывает в *OutFailReason значение MoveTemp(*ReadError)
240     Возвращает false
243   Ветка препроцессора — #if WITH_EDITOR
244     Записывает в CachedJson значение ConvertRapidJsonToSharedJsonObject(*RootObject)
245     Вызывает AdditionalFieldsToWrite.Reset()
246     Вызывает AdditionalFieldsToRemove.Reset()
248   Возвращает true
251 Возвращает false
```

<a id="sym-1512191"></a>

## FPluginDescriptor::Read

Source/Runtime/Projects/Private/PluginDescriptor.cpp, строка 254 · function

```
bool FPluginDescriptor::Read(const FString & Text,FText & OutFailReason)
```

Возвращает результат Read с аргументами Text, &OutFailReason. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 254–257

```
256 Возвращает Read(Text, &OutFailReason)
```

<a id="sym-1512192"></a>

## UE::Projects::Private::Read

Source/Runtime/Projects/Private/PluginDescriptor.cpp, строка 259 · function

```
TOptional<FText> UE::Projects::Private::Read(UE::Json::FConstObject Object,FPluginDescriptor & Result)
```

Границы Ctags · строки 259–415

```
262 Объявляет — int32 FileVersionInt32 = (int32)EPluginDescriptorVersion::Invalid;
263 Если (!TryGetNumberField(Object, TEXT("FileVersion"), FileVersionInt32))
265   Если (!TryGetNumberField(Object, TEXT("PluginFileVersion"), FileVersionInt32))
267     Возвращает LOCTEXT("InvalidProjectFileVersion", "File does not have a valid 'FileVersion' number.")
272 Объявляет — EPluginDescriptorVersion PluginFileVersion = (EPluginDescriptorVersion)FileVersionInt32;
273 Если ((PluginFileVersion <= EPluginDescriptorVersion::Invalid) || (PluginFileVersion > EPluginDescriptorVersion::Latest))
275   Объявляет — const FText ReadVersionText = FText::FromString(FString::Printf(TEXT("%d"), (int32)PluginFileVersion));
276   Объявляет — const FText LatestVersionText = FText::FromString(FString::Printf(TEXT("%d"), (int32)EPluginDescriptorVersion::Latest));
277   Возвращает FText::Format(LOCTEXT("ProjectFileVersionTooLarge", "File appears to be in a newer version ({0}) of the file format that we can load (max version: {1})."), ReadVersionText, LatestVersionText)
281 Вызывает TryGetNumberField(Object, TEXT("Version"), Result.Version)
282 Вызывает TryGetStringField(Object, TEXT("VersionName"), Result.VersionName)
283 Вызывает TryGetStringField(Object, TEXT("FriendlyName"), Result.FriendlyName)
284 Вызывает TryGetStringField(Object, TEXT("Description"), Result.Description)
286 Если (!TryGetStringField(Object, TEXT("Category"), Result.Category))
289   Вызывает TryGetStringField(Object, TEXT("CategoryPath"), Result.Category)
294 Если (Result.Category.Len() >= 2 && Result.Category.StartsWith(TEXT("\""), ESearchCase::CaseSensitive) && Result.Category.EndsWith(TEXT("\""), ESearchCase::CaseSensitive))
296   Вызывает Result.Category.MidInline(1, Result.Category.Len() - 2, EAllowShrinking::No)
299 Вызывает TryGetStringField(Object, TEXT("CreatedBy"), Result.CreatedBy)
300 Вызывает TryGetStringField(Object, TEXT("CreatedByURL"), Result.CreatedByURL)
301 Вызывает TryGetStringField(Object, TEXT("DocsURL"), Result.DocsURL)
302 Вызывает TryGetStringField(Object, TEXT("MarketplaceURL"), Result.MarketplaceURL)
303 Вызывает TryGetStringField(Object, TEXT("SupportURL"), Result.SupportURL)
304 Вызывает TryGetStringField(Object, TEXT("EngineVersion"), Result.EngineVersion)
305 Вызывает TryGetStringField(Object, TEXT("EditorCustomVirtualPath"), Result.EditorCustomVirtualPath)
306 Вызывает TryGetStringArrayField(Object, TEXT("SupportedTargetPlatforms"), Result.SupportedTargetPlatforms)
307 Вызывает TryGetStringArrayField(Object, TEXT("SupportedPrograms"), Result.SupportedPrograms)
308 Вызывает TryGetBoolField(Object, TEXT("bIsPluginExtension"), Result.bIsPluginExtension)
310 Если (TOptional<FText> ReadError = ReadArray(Object, TEXT("Modules"), Result.Modules))
312   Возвращает ReadError
315 Если (TOptional<FText> ReadError = ReadArray(Object, TEXT("LocalizationTargets"), Result.LocalizationTargets))
317   Возвращает ReadError
320 Вызывает TryGetStringField(Object, TEXT("VersePath"), Result.VersePath)
321 Вызывает TryGetStringField(Object, TEXT("DeprecatedEngineVersion"), Result.DeprecatedEngineVersion)
324 Объявляет — Json::FValue::ConstMemberIterator VerseScopeValue = Object.FindMember(TEXT("VerseScope"));
325 Если (VerseScopeValue != Object.MemberEnd() && VerseScopeValue->value.IsString())
327   Если (TOptional<EVerseScope::Type> MaybeVerseScope = EVerseScope::FromString(VerseScopeValue->value.GetString()))
329     Записывает в Result.VerseScope значение *MaybeVerseScope
331   Иначе
333     Возвращает FText::Format(LOCTEXT("PluginWithInvalidVerseScope", "Plugin entry 'VerseScope' specified an unrecognized value '{0}'"), FText::FromString(VerseScopeValue->value.GetString()))
338 Объявляет — Json::FValue::ConstMemberIterator VerseVersionValue = Object.FindMember(TEXT("VerseVersion"));
339 Если (VerseVersionValue != Object.MemberEnd())
341   Объявляет — int32 PluginVerseVersion = 0;
342   Если (TryGetNumberField(Object, TEXT("VerseVersion"), PluginVerseVersion))
344     Записывает в Result.VerseVersion значение PluginVerseVersion
346   Иначе
348     Возвращает FText::Format(LOCTEXT("PluginWithInvalidVerseVersion", "Plugin entry 'VerseVersion' specified an unrecognized type '{0}'"), FText::FromString(Json::GetValueTypeName(VerseVersionValue->value)))
352 Вызывает TryGetBoolField(Object, TEXT("EnableSceneGraph"), Result.bEnableSceneGraph)
354 Вызывает TryGetBoolField(Object, TEXT("EnableSceneGraphAnimation"), Result.bEnableSceneGraphAnimation)
356 Вызывает TryGetBoolField(Object, TEXT("EnableVerseAssetReflection"), Result.bEnableVerseAssetReflection)
358 Вызывает TryGetBoolField(Object, TEXT("EnableIAD"), Result.bEnableIAD)
359 Вызывает TryGetBoolField(Object, TEXT("EnableIAS"), Result.bEnableIAS)
361 Объявляет — bool bEnabledByDefault{};
362 Если (TryGetBoolField(Object, TEXT("EnabledByDefault"), bEnabledByDefault))
364   Записывает в Result.EnabledByDefault значение bEnabledByDefault ? EPluginEnabledByDefault::Enabled : EPluginEnabledByDefault::Disabled
367 Вызывает TryGetBoolField(Object, TEXT("CanContainContent"), Result.bCanContainContent)
368 Вызывает TryGetBoolField(Object, TEXT("CanContainVerse"), Result.bCanContainVerse)
369 Вызывает TryGetBoolField(Object, TEXT("NoCode"), Result.bNoCode)
370 Вызывает TryGetBoolField(Object, TEXT("NoGameFeatureContent"), Result.bNoGameFeatureContent)
371 Вызывает TryGetBoolField(Object, TEXT("IsBetaVersion"), Result.bIsBetaVersion)
372 Вызывает TryGetBoolField(Object, TEXT("IsExperimentalVersion"), Result.bIsExperimentalVersion)
373 Вызывает TryGetBoolField(Object, TEXT("Installed"), Result.bInstalled)
374 Вызывает TryGetBoolField(Object, TEXT("RequiresBuildPlatform"), Result.bRequiresBuildPlatform)
375 Вызывает TryGetBoolField(Object, TEXT("Hidden"), Result.bIsHidden)
376 Вызывает TryGetBoolField(Object, TEXT("Sealed"), Result.bIsSealed)
377 Вызывает TryGetBoolField(Object, TEXT("ExplicitlyLoaded"), Result.bExplicitlyLoaded)
378 Вызывает TryGetBoolField(Object, TEXT("HasExplicitPlatforms"), Result.bHasExplicitPlatforms)
380 Объявляет — bool bCanBeUsedWithUnrealHeaderTool{};
381 Если (TryGetBoolField(Object, TEXT("CanBeUsedWithUnrealHeaderTool"), bCanBeUsedWithUnrealHeaderTool) && bCanBeUsedWithUnrealHeaderTool)
383   Вызывает Result.SupportedPrograms.Add(TEXT("UnrealHeaderTool"))
386 Ветка препроцессора — #if WITH_EDITOR || IS_PROGRAM
387   Записывает в Result.PreBuildSteps значение ReadCustomBuildSteps(Object, TEXT("PreBuildSteps"))
388   Записывает в Result.PostBuildSteps значение ReadCustomBuildSteps(Object, TEXT("PostBuildSteps"))
391 Если (TOptional<FText> ReadError = ReadArray(Object, TEXT("Plugins"), Result.Plugins))
393   Возвращает ReadError
397 Если (TArray<FString> DisallowedPluginNameStrings; TryGetStringArrayField(Object, TEXT("DisallowedPlugins"), DisallowedPluginNameStrings))
399   Вызывает Result.DisallowedPlugins.Reserve(DisallowedPluginNameStrings.Num())
400   Цикл — for (int32 Index = 0; Index < DisallowedPluginNameStrings.Num(); ++Index)
402     Объявляет — FPluginDisallowedDescriptor& PluginDisallowedDescriptor = Result.DisallowedPlugins.AddDefaulted_GetRef();
403     Записывает в PluginDisallowedDescriptor.Name значение DisallowedPluginNameStrings[Index]
406 Иначе
408   Если (TOptional<FText> ReadError = ReadArray(Object, TEXT("DisallowedPlugins"), Result.DisallowedPlugins))
410     Возвращает ReadError
414 Возвращает {}
```

<a id="sym-1512193"></a>

## FPluginDescriptor::Read

Source/Runtime/Projects/Private/PluginDescriptor.cpp, строка 417 · function

```
bool FPluginDescriptor::Read(const FJsonObject & Object,FText * OutFailReason)
```

Возвращает результат UE::Projects::Private::ReadFromDefaultJson с аргументами Object, *this, OutFailReason. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 417–420

```
419 Возвращает UE::Projects::Private::ReadFromDefaultJson(Object, *this, OutFailReason)
```

<a id="sym-1512194"></a>

## FPluginDescriptor::Read

Source/Runtime/Projects/Private/PluginDescriptor.cpp, строка 422 · function

```
bool FPluginDescriptor::Read(const FJsonObject & Object,FText & OutFailReason)
```

Возвращает результат UE::Projects::Private::ReadFromDefaultJson с аргументами Object, *this, &OutFailReason. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 422–425

```
424 Возвращает UE::Projects::Private::ReadFromDefaultJson(Object, *this, &OutFailReason)
```

<a id="sym-1512195"></a>

## FPluginDescriptor::Save

Source/Runtime/Projects/Private/PluginDescriptor.cpp, строка 427 · function

```
bool FPluginDescriptor::Save(const TCHAR * FileName,FText * OutFailReason) const
```

AST · строки 427–435

```
430 Объявляет — FString Text;
431 Вызывает Write(Text)
434 Возвращает UE::PluginDescriptor::Internal::WriteFile(FileName, Text, OutFailReason)
```

<a id="sym-1512196"></a>

## FPluginDescriptor::Save

Source/Runtime/Projects/Private/PluginDescriptor.cpp, строка 437 · function

```
bool FPluginDescriptor::Save(const FString & FileName,FText * OutFailReason) const
```

Возвращает результат Save с аргументами *FileName, OutFailReason. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 437–440

```
439 Возвращает Save(*FileName, OutFailReason)
```

<a id="sym-1512197"></a>

## FPluginDescriptor::Save

Source/Runtime/Projects/Private/PluginDescriptor.cpp, строка 442 · function

```
bool FPluginDescriptor::Save(const FString & FileName,FText & OutFailReason) const
```

Возвращает результат Save с аргументами *FileName, &OutFailReason. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 442–445

```
444 Возвращает Save(*FileName, &OutFailReason)
```

<a id="sym-1512198"></a>

## FPluginDescriptor::Write

Source/Runtime/Projects/Private/PluginDescriptor.cpp, строка 447 · function

```
void FPluginDescriptor::Write(FString & Text) const
```

AST · строки 447–454

```
450 Объявляет — TSharedRef< TJsonWriter<> > WriterRef = TJsonWriterFactory<>::Create(&Text);
451 Объявляет — TJsonWriter<>& Writer = WriterRef.Get();
452 Вызывает Write(Writer)
453 Вызывает Writer.Close()
```

<a id="sym-1512199"></a>

## FPluginDescriptor::Write

Source/Runtime/Projects/Private/PluginDescriptor.cpp, строка 456 · function

```
void FPluginDescriptor::Write(TJsonWriter<> & Writer) const
```

AST · строки 456–470

```
458 Объявляет — TSharedPtr<FJsonObject> PluginJsonObject = MakeShared<FJsonObject>();
460 Ветка препроцессора — #if WITH_EDITOR
461   Если (CachedJson.IsValid())
463     Вызывает FJsonObject::Duplicate(/*Source=*/ CachedJson, /*Dest=*/ PluginJsonObject)
467 Вызывает UpdateJson(*PluginJsonObject)
469 Вызывает FJsonSerializer::Serialize(PluginJsonObject.ToSharedRef(), Writer)
```

<a id="sym-1512200"></a>

## FPluginDescriptor::UpdateJson

Source/Runtime/Projects/Private/PluginDescriptor.cpp, строка 472 · function

```
void FPluginDescriptor::UpdateJson(FJsonObject & JsonObject) const
```

AST · строки 472–713

```
474 Вызывает JsonObject.SetNumberField(TEXT("FileVersion"), EProjectDescriptorVersion::Latest)
475 Вызывает JsonObject.SetNumberField(TEXT("Version"), Version)
476 Вызывает JsonObject.SetStringField(TEXT("VersionName"), VersionName)
477 Вызывает JsonObject.SetStringField(TEXT("FriendlyName"), FriendlyName)
478 Вызывает JsonObject.SetStringField(TEXT("Description"), Description)
479 Вызывает JsonObject.SetStringField(TEXT("Category"), Category)
480 Вызывает JsonObject.SetStringField(TEXT("CreatedBy"), CreatedBy)
481 Вызывает JsonObject.SetStringField(TEXT("CreatedByURL"), CreatedByURL)
482 Вызывает JsonObject.SetStringField(TEXT("DocsURL"), DocsURL)
483 Вызывает JsonObject.SetStringField(TEXT("MarketplaceURL"), MarketplaceURL)
484 Вызывает JsonObject.SetStringField(TEXT("SupportURL"), SupportURL)
486 Если (EngineVersion.Len() > 0)
488   Вызывает JsonObject.SetStringField(TEXT("EngineVersion"), EngineVersion)
490 Иначе
492   Вызывает JsonObject.RemoveField(TEXT("EngineVersion"))
495 Если (EditorCustomVirtualPath.Len() > 0)
497   Вызывает JsonObject.SetStringField(TEXT("EditorCustomVirtualPath"), EditorCustomVirtualPath)
499 Иначе
501   Вызывает JsonObject.RemoveField(TEXT("EditorCustomVirtualPath"))
504 Если (!VersePath.IsEmpty())
506   Вызывает JsonObject.SetStringField(TEXT("VersePath"), VersePath)
508 Иначе
510   Вызывает JsonObject.RemoveField(TEXT("VersePath"))
513 Если (VerseScope != EVerseScope::PublicUser)
515   Вызывает JsonObject.SetStringField(TEXT("VerseScope"), EVerseScope::ToString(VerseScope))
517 Иначе
519   Вызывает JsonObject.RemoveField(TEXT("VerseScope"))
522 Если (VerseVersion.IsSet())
524   Вызывает JsonObject.SetNumberField(TEXT("VerseVersion"), VerseVersion.GetValue())
526 Иначе
528   Вызывает JsonObject.RemoveField(TEXT("VerseVersion"))
531 Если (bEnableSceneGraph)
533   Вызывает JsonObject.SetBoolField(TEXT("EnableSceneGraph"), bEnableSceneGraph)
535 Иначе
537   Вызывает JsonObject.RemoveField(TEXT("EnableSceneGraph"))
540 Если (bEnableSceneGraphAnimation)
542   Вызывает JsonObject.SetBoolField(TEXT("EnableSceneGraphAnimation"), bEnableSceneGraphAnimation)
544 Иначе
546   Вызывает JsonObject.RemoveField(TEXT("EnableSceneGraphAnimation"))
549 Если (bEnableVerseAssetReflection)
551   Вызывает JsonObject.SetBoolField(TEXT("EnableVerseAssetReflection"), bEnableVerseAssetReflection)
553 Иначе
555   Вызывает JsonObject.RemoveField(TEXT("EnableVerseAssetReflection"))
558 Если (bEnableIAD)
560   Вызывает JsonObject.SetBoolField(TEXT("EnableIAD"), bEnableIAD)
562 Иначе
564   Вызывает JsonObject.RemoveField(TEXT("EnableIAD"))
567 Если (!bEnableIAS)
569   Вызывает JsonObject.SetBoolField(TEXT("EnableIAS"), bEnableIAS)
571 Иначе
573   Вызывает JsonObject.RemoveField(TEXT("EnableIAS"))
576 Если (EnabledByDefault != EPluginEnabledByDefault::Unspecified)
578   Вызывает JsonObject.SetBoolField(TEXT("EnabledByDefault"), (EnabledByDefault == EPluginEnabledByDefault::Enabled))
580 Иначе
582   Вызывает JsonObject.RemoveField(TEXT("EnabledByDefault"))
585 Вызывает JsonObject.SetBoolField(TEXT("CanContainContent"), bCanContainContent)
586 Если (bCanContainVerse)
588   Вызывает JsonObject.SetBoolField(TEXT("CanContainVerse"), bCanContainVerse)
590 Иначе
592   Вызывает JsonObject.RemoveField(TEXT("CanContainVerse"))
595 Если (bNoCode)
597   Вызывает JsonObject.SetBoolField(TEXT("NoCode"), bNoCode)
599 Если (bNoGameFeatureContent)
601   Вызывает JsonObject.SetBoolField(TEXT("NoGameFeatureContent"), bNoGameFeatureContent)
603 Вызывает JsonObject.SetBoolField(TEXT("IsBetaVersion"), bIsBetaVersion)
604 Вызывает JsonObject.SetBoolField(TEXT("IsExperimentalVersion"), bIsExperimentalVersion)
605 Вызывает JsonObject.SetBoolField(TEXT("Installed"), bInstalled)
607 Если (SupportedTargetPlatforms.Num() > 0)
609   Объявляет — TArray<TSharedPtr<FJsonValue>> SupportedTargetPlatformValues;
610   Перебор — for (const FString& SupportedTargetPlatform : SupportedTargetPlatforms)
612     Вызывает SupportedTargetPlatformValues.Add(MakeShareable(new FJsonValueString(SupportedTargetPlatform)))
614   Вызывает JsonObject.SetArrayField(TEXT("SupportedTargetPlatforms"), SupportedTargetPlatformValues)
616 Иначе
618   Вызывает JsonObject.RemoveField(TEXT("SupportedTargetPlatforms"))
621 Если (SupportedPrograms.Num() > 0)
623   Объявляет — TArray<TSharedPtr<FJsonValue>> SupportedProgramValues;
624   Перебор — for (const FString& SupportedProgram : SupportedPrograms)
626     Вызывает SupportedProgramValues.Add(MakeShareable(new FJsonValueString(SupportedProgram)))
628   Вызывает JsonObject.SetArrayField(TEXT("SupportedPrograms"), SupportedProgramValues)
630 Иначе
632   Вызывает JsonObject.RemoveField(TEXT("SupportedPrograms"))
635 Если (bIsPluginExtension)
637   Вызывает JsonObject.SetBoolField(TEXT("bIsPluginExtension"), bIsPluginExtension)
639 Иначе
641   Вызывает JsonObject.RemoveField(TEXT("bIsPluginExtension"))
644 Вызывает FModuleDescriptor::UpdateArray(JsonObject, TEXT("Modules"), Modules)
646 Вызывает FLocalizationTargetDescriptor::UpdateArray(JsonObject, TEXT("LocalizationTargets"), LocalizationTargets)
648 Если (bRequiresBuildPlatform)
650   Вызывает JsonObject.SetBoolField(TEXT("RequiresBuildPlatform"), bRequiresBuildPlatform)
652 Иначе
654   Вызывает JsonObject.RemoveField(TEXT("RequiresBuildPlatform"))
657 Если (bIsHidden)
659   Вызывает JsonObject.SetBoolField(TEXT("Hidden"), bIsHidden)
661 Иначе
663   Вызывает JsonObject.RemoveField(TEXT("Hidden"))
666 Если (bIsSealed)
668   Вызывает JsonObject.SetBoolField(TEXT("Sealed"), bIsSealed)
670 Иначе
672   Вызывает JsonObject.RemoveField(TEXT("Sealed"))
675 Если (bExplicitlyLoaded)
677   Вызывает JsonObject.SetBoolField(TEXT("ExplicitlyLoaded"), bExplicitlyLoaded)
679 Иначе
681   Вызывает JsonObject.RemoveField(TEXT("ExplicitlyLoaded"))
684 Если (bHasExplicitPlatforms)
686   Вызывает JsonObject.SetBoolField(TEXT("HasExplicitPlatforms"), bHasExplicitPlatforms)
688 Иначе
690   Вызывает JsonObject.RemoveField(TEXT("HasExplicitPlatforms"))
693 Ветка препроцессора — #if WITH_EDITOR || IS_PROGRAM
694   Вызывает PreBuildSteps.UpdateJson(JsonObject, TEXT("PreBuildSteps"))
695   Вызывает PostBuildSteps.UpdateJson(JsonObject, TEXT("PostBuildSteps"))
698 Вызывает FPluginReferenceDescriptor::UpdateArray(JsonObject, TEXT("Plugins"), Plugins)
700 Вызывает FPluginDisallowedDescriptor::UpdateArray(JsonObject, TEXT("DisallowedPlugins"), DisallowedPlugins)
702 Ветка препроцессора — #if WITH_EDITOR
703   Перебор — for (const auto& KVP : AdditionalFieldsToWrite)
705     Вызывает JsonObject.SetField(KVP.Key, FJsonValue::Duplicate(KVP.Value))
708   Перебор — for (const FString& Field : AdditionalFieldsToRemove)
710     Вызывает JsonObject.RemoveField(Field)
```

<a id="sym-1512201"></a>

## FPluginDescriptor::UpdatePluginFile

Source/Runtime/Projects/Private/PluginDescriptor.cpp, строка 715 · function

```
bool FPluginDescriptor::UpdatePluginFile(const FString & FileName,FText * OutFailReason) const
```

AST · строки 715–757

```
717 Если (IFileManager::Get().FileExists(*FileName))
721   Объявляет — FString JsonText;
722   Если (!UE::PluginDescriptor::Internal::ReadFile(*FileName, JsonText, OutFailReason))
724     Возвращает false
727   Объявляет — TSharedPtr<FJsonObject> JsonObject = UE::PluginDescriptor::Internal::DeserializeJson(JsonText, OutFailReason);
728   Если (!JsonObject.IsValid())
730     Возвращает false
733   Вызывает UpdateJson(*JsonObject.Get())
736   Объявляет — TSharedRef<TJsonWriter<>> JsonWriter = TJsonWriterFactory<>::Create(&JsonText);
737   Если (!ensure(FJsonSerializer::Serialize(JsonObject.ToSharedRef(), JsonWriter)))
739     Если (OutFailReason)
741       Записывает в *OutFailReason значение LOCTEXT("FailedToWriteDescriptor", "Failed to write plugin descriptor content")
743     Возвращает false
747   Ветка препроцессора — #if WITH_EDITOR
748     Записывает в CachedJson значение JsonObject
750   Возвращает UE::PluginDescriptor::Internal::WriteFile(*FileName, JsonText, OutFailReason)
752 Иначе
755   Возвращает Save(FileName, OutFailReason)
```

<a id="sym-1512202"></a>

## FPluginDescriptor::UpdatePluginFile

Source/Runtime/Projects/Private/PluginDescriptor.cpp, строка 759 · function

```
bool FPluginDescriptor::UpdatePluginFile(const FString & FileName,FText & OutFailReason) const
```

Возвращает результат UpdatePluginFile с аргументами FileName, &OutFailReason. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 759–762

```
761 Возвращает UpdatePluginFile(FileName, &OutFailReason)
```

<a id="sym-1512203"></a>

## FPluginDescriptor::SupportsTargetPlatform

Source/Runtime/Projects/Private/PluginDescriptor.cpp, строка 764 · function

```
bool FPluginDescriptor::SupportsTargetPlatform(const FString & Platform) const
```

AST · строки 764–774

```
766 Если (bHasExplicitPlatforms)
768   Возвращает SupportedTargetPlatforms.Contains(Platform)
770 Иначе
772   Возвращает SupportedTargetPlatforms.Num() == 0 || SupportedTargetPlatforms.Contains(Platform)
```

<a id="sym-1512204"></a>

## PluginDisallowedDescriptor::GetPluginRefKey

Source/Runtime/Projects/Private/PluginDisallowedDescriptor.cpp, строка 17 · function

```
FString PluginDisallowedDescriptor::GetPluginRefKey(const FPluginDisallowedDescriptor & PluginRef)
```

AST · строки 17–20

```
19 Возвращает PluginRef.Name
```

<a id="sym-1512205"></a>

## PluginDisallowedDescriptor::TryGetPluginRefJsonObjectKey

Source/Runtime/Projects/Private/PluginDisallowedDescriptor.cpp, строка 22 · function

```
bool PluginDisallowedDescriptor::TryGetPluginRefJsonObjectKey(const FJsonObject & JsonObject,FString & OutKey)
```

AST · строки 22–25

```
24 Возвращает JsonObject.TryGetStringField(TEXT("Name"), OutKey)
```

<a id="sym-1512206"></a>

## PluginDisallowedDescriptor::UpdatePluginRefJsonObject

Source/Runtime/Projects/Private/PluginDisallowedDescriptor.cpp, строка 27 · function

```
void PluginDisallowedDescriptor::UpdatePluginRefJsonObject(const FPluginDisallowedDescriptor & PluginRef,FJsonObject & JsonObject)
```

Передаёт управление PluginRef.UpdateJson с аргументами JsonObject. Сам вызов записан как отдельная инструкция.

AST · строки 27–30

```
29 Вызывает PluginRef.UpdateJson(JsonObject)
```

<a id="sym-1512207"></a>

## UE::Projects::Private::Read

Source/Runtime/Projects/Private/PluginDisallowedDescriptor.cpp, строка 33 · function

```
TOptional<FText> UE::Projects::Private::Read(UE::Json::FConstObject Object,FPluginDisallowedDescriptor & Result)
```

Границы Ctags · строки 33–46

```
36 Если (!TryGetStringField(Object, TEXT("Name"), Result.Name))
38   Возвращает LOCTEXT("FPluginDisallowedWithoutName", "Disallowed plugin must have a 'Name' field")
41 Ветка препроцессора — #if WITH_EDITOR
42   Вызывает TryGetStringField(Object, TEXT("Comment"), Result.Comment)
45 Возвращает {}
```

<a id="sym-1512208"></a>

## FPluginDisallowedDescriptor::Read

Source/Runtime/Projects/Private/PluginDisallowedDescriptor.cpp, строка 48 · function

```
bool FPluginDisallowedDescriptor::Read(const FJsonObject & Object,FText * OutFailReason)
```

Возвращает результат UE::Projects::Private::ReadFromDefaultJson с аргументами Object, *this, OutFailReason. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает UE::Projects::Private::ReadFromDefaultJson(Object, *this, OutFailReason)
```

<a id="sym-1512209"></a>

## FPluginDisallowedDescriptor::Write

Source/Runtime/Projects/Private/PluginDisallowedDescriptor.cpp, строка 53 · function

```
void FPluginDisallowedDescriptor::Write(TJsonWriter<> & Writer) const
```

AST · строки 53–60

```
55 Объявляет — TSharedPtr<FJsonObject> PluginRefJsonObject = MakeShared<FJsonObject>();
57 Вызывает UpdateJson(*PluginRefJsonObject)
59 Вызывает FJsonSerializer::Serialize(PluginRefJsonObject.ToSharedRef(), Writer)
```

<a id="sym-1512210"></a>

## FPluginDisallowedDescriptor::UpdateJson

Source/Runtime/Projects/Private/PluginDisallowedDescriptor.cpp, строка 62 · function

```
void FPluginDisallowedDescriptor::UpdateJson(FJsonObject & JsonObject) const
```

AST · строки 62–69

```
64 Вызывает JsonObject.SetStringField(TEXT("Name"), Name)
66 Ветка препроцессора — #if WITH_EDITOR
67   Вызывает JsonObject.SetStringField(TEXT("Comment"), Comment)
```

<a id="sym-1512211"></a>

## FPluginDisallowedDescriptor::ReadArray

Source/Runtime/Projects/Private/PluginDisallowedDescriptor.cpp, строка 71 · function

```
bool FPluginDisallowedDescriptor::ReadArray(const FJsonObject & Object,const TCHAR * Name,TArray<FPluginDisallowedDescriptor> & OutPlugins,FText * OutFailReason)
```

Возвращает результат UE::Projects::Private::ReadArrayFromDefaultJson с аргументами Object, Name, OutPlugins, OutFailReason. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–74

```
73 Возвращает UE::Projects::Private::ReadArrayFromDefaultJson(Object, Name, OutPlugins, OutFailReason)
```

<a id="sym-1512212"></a>

## FPluginDisallowedDescriptor::WriteArray

Source/Runtime/Projects/Private/PluginDisallowedDescriptor.cpp, строка 76 · function

```
void FPluginDisallowedDescriptor::WriteArray(TJsonWriter<> & Writer,const TCHAR * ArrayName,const TArray<FPluginDisallowedDescriptor> & Plugins)
```

AST · строки 76–89

```
78 Если (Plugins.Num() > 0)
80   Вызывает Writer.WriteArrayStart(ArrayName)
82   Перебор — for (const FPluginDisallowedDescriptor& PluginRef : Plugins)
84     Вызывает PluginRef.Write(Writer)
87   Вызывает Writer.WriteArrayEnd()
```

<a id="sym-1512213"></a>

## FPluginDisallowedDescriptor::UpdateArray

Source/Runtime/Projects/Private/PluginDisallowedDescriptor.cpp, строка 91 · function

```
void FPluginDisallowedDescriptor::UpdateArray(FJsonObject & JsonObject,const TCHAR * ArrayName,const TArray<FPluginDisallowedDescriptor> & Plugins)
```

AST · строки 91–100

```
93 Операция — typedef FJsonObjectArrayUpdater<FPluginDisallowedDescriptor, FString> FPluginRefJsonArrayUpdater;
95 Вызывает FPluginRefJsonArrayUpdater::Execute( JsonObject, ArrayName, Plugins, FPluginRefJsonArrayUpdater::FGetElementKey::CreateStatic(PluginDisallowedDescriptor::GetPluginRefKey), FPluginRefJsonArrayUpdater::FTryGetJsonObjectKey::CreateStatic(PluginDisallowedDescriptor::TryGetPluginRefJsonObjectKey), FPluginRefJsonArrayUpdater::FUpdateJsonObject::CreateStatic(PluginDisallowedDescriptor::UpdatePluginRefJsonObject))
```

<a id="sym-1512214"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Projects/Private/PluginManager.cpp, строка 40 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogPluginManager,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1512215"></a>

## UE::PluginManager::Private::SetCoreUObjectPluginManager

Source/Runtime/Projects/Private/PluginManager.cpp, строка 53 · function

```
void UE::PluginManager::Private::SetCoreUObjectPluginManager(ICoreUObjectPluginManager & Handler)
```

AST · строки 53–56

```
55 Записывает в CoreUObjectPluginHandler значение &Handler
```

<a id="sym-1512216"></a>

## UE::PluginManager::Private::CheckForDeprecatedPlugin

Source/Runtime/Projects/Private/PluginManager.cpp, строка 58 · function

```
void UE::PluginManager::Private::CheckForDeprecatedPlugin(FPlugin & Plugin)
```

AST · строки 58–64

```
60 Если (const FString& DeprecatedEngineVersion = Plugin.GetDeprecatedEngineVersion(); !DeprecatedEngineVersion.IsEmpty())
62   Вызывает UE_LOGF(LogPluginManager, Display, "The Plugin %ls has been marked deprecated for %ls and will be removed soon. Please update your dependencies.", *Plugin.GetName(), *DeprecatedEngineVersion)
```

<a id="sym-1512217"></a>

## UE::PluginManager::Private::GetPluginPathsByEnv

Source/Runtime/Projects/Private/PluginManager.cpp, строка 66 · function

```
TArray<FString> UE::PluginManager::Private::GetPluginPathsByEnv(const TCHAR * EnvVariable)
```

AST · строки 66–80

```
68 Объявляет — TArray<FString> AdditionalPaths;
69 Объявляет — FString PathStr = FPlatformMisc::GetEnvironmentVariable( EnvVariable );
70 Если (!PathStr.IsEmpty())
72   Ветка препроцессора — #if PLATFORM_WINDOWS
73     Объявляет — const TCHAR* DirectorySeparator = TEXT(";");
74     Ветка препроцессора — #else
75       Объявляет — const TCHAR* DirectorySeparator = TEXT(":");
77   Вызывает PathStr.ParseIntoArray(AdditionalPaths, DirectorySeparator, true)
79 Возвращает AdditionalPaths
```

<a id="sym-1512218"></a>

## UE::PluginManager::Private::GetAdditionalExternalPluginsByEnvVar

Source/Runtime/Projects/Private/PluginManager.cpp, строка 89 · function

```
TArray<FString> UE::PluginManager::Private::GetAdditionalExternalPluginsByEnvVar()
```

AST · строки 89–96

```
91 Ветка препроцессора — #if WITH_EDITOR
92   Возвращает GetPluginPathsByEnv(TEXT("UE_ADDITIONAL_PLUGIN_PATHS"))
93   Ветка препроцессора — #else
94     Возвращает {}
```

<a id="sym-1512219"></a>

## PluginSystemDefs::GetCmdLinePluginPaths

Source/Runtime/Projects/Private/PluginManager.cpp, строка 112 · function

```
void PluginSystemDefs::GetCmdLinePluginPaths(TSet<FExternalPluginPath> & PluginPathsOut)
```

AST · строки 112–134

```
114 Объявляет — const TCHAR* SwitchStr = TEXT("PLUGIN=");
115 Объявляет — const int32 SwitchLen = FCString::Strlen(SwitchStr);
117 Объявляет — const TCHAR* SearchStr = FCommandLine::Get();
118 Тело цикла — do
120   Объявляет — FString PluginPath;
122   Записывает в SearchStr значение FCString::Strifind(SearchStr, SwitchStr)
123   Если (FParse::Value(SearchStr, SwitchStr, PluginPath))
125     Объявляет — FString PluginDir = FPaths::GetPath(PluginPath);
126     Вызывает PluginPathsOut.Add(FExternalPluginPath{ PluginDir, EPluginExternalSource::CommandLine })
127     Обновляет SearchStr операцией += с SwitchLen + PluginPath.Len()
129   Иначе
131     Выходит из ближайшего цикла или switch — break;
118 Условие продолжения — (SearchStr != nullptr)
```

<a id="sym-1512220"></a>

## PluginSystemDefs::GetEnvPluginPaths

Source/Runtime/Projects/Private/PluginManager.cpp, строка 141 · function

```
void PluginSystemDefs::GetEnvPluginPaths(TSet<FExternalPluginPath> & PluginPathsOut)
```

AST · строки 141–148

```
143 Объявляет — TArray<FString> AdditionalEnvPaths = UE::PluginManager::Private::GetAdditionalExternalPluginsByEnvVar();
144 Перебор — for (const FString& Path : AdditionalEnvPaths)
146   Вызывает PluginPathsOut.Add(FExternalPluginPath{ Path, EPluginExternalSource::Environment })
```

<a id="sym-1512221"></a>

## DiscoveredPluginMapUtils::ResolvePluginFromMapVal

Source/Runtime/Projects/Private/PluginManager.cpp, строка 173 · function

```
const TSharedRef<FPlugin> & DiscoveredPluginMapUtils::ResolvePluginFromMapVal(const FDiscoveredPluginMap::ValueType & PluginMapValue)
```

Возвращает результат PluginMapValue.Top без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 173–177

```
176 Возвращает PluginMapValue.Top()
```

<a id="sym-1512222"></a>

## DiscoveredPluginMapUtils::ResolvePluginFromMapVal

Source/Runtime/Projects/Private/PluginManager.cpp, строка 178 · function

```
TSharedRef<FPlugin> & DiscoveredPluginMapUtils::ResolvePluginFromMapVal(FDiscoveredPluginMap::ValueType & PluginMapValue)
```

Возвращает результат PluginMapValue.Top без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 178–182

```
181 Возвращает PluginMapValue.Top()
```

<a id="sym-1512223"></a>

## DiscoveredPluginMapUtils::DiscardAllSuppressedVersions

Source/Runtime/Projects/Private/PluginManager.cpp, строка 185 · function

```
void DiscoveredPluginMapUtils::DiscardAllSuppressedVersions(FDiscoveredPluginMap::ValueType & PluginMapValue)
```

AST · строки 185–189

```
188 Вызывает PluginMapValue.RemoveAtSwap(0, PluginMapValue.Num()-1)
```

<a id="sym-1512224"></a>

## DiscoveredPluginMapUtils::FindAllPluginVersionsWithName

Source/Runtime/Projects/Private/PluginManager.cpp, строка 192 · function

```
TArray<TSharedRef<FPlugin>> * DiscoveredPluginMapUtils::FindAllPluginVersionsWithName(FDiscoveredPluginMap & InMap,const FDiscoveredPluginMap::KeyType & Name)
```

Возвращает результат InMap.Find с аргументами Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 192–195

```
194 Возвращает InMap.Find(Name)
```

<a id="sym-1512225"></a>

## DiscoveredPluginMapUtils::FindPluginInMap

Source/Runtime/Projects/Private/PluginManager.cpp, строка 198 · function

```
TSharedRef<FPlugin> * DiscoveredPluginMapUtils::FindPluginInMap(FDiscoveredPluginMap & InMap,const FDiscoveredPluginMap::KeyType & Name)
```

AST · строки 198–207

```
200 Объявляет — FDiscoveredPluginMap::ValueType* PluginList = InMap.Find(Name);
201 Если (PluginList && !PluginList->IsEmpty())
204   Возвращает &PluginList->Top()
206 Возвращает nullptr
```

<a id="sym-1512226"></a>

## DiscoveredPluginMapUtils::FindPluginInMap_ByHash

Source/Runtime/Projects/Private/PluginManager.cpp, строка 210 · function

```
TSharedRef<FPlugin> * DiscoveredPluginMapUtils::FindPluginInMap_ByHash(FDiscoveredPluginMap & InMap,const uint32 KeyHash,const KeyComparable & Key)
```

AST · строки 210–219

```
212 Объявляет — FDiscoveredPluginMap::ValueType* PluginList = InMap.FindByHash(KeyHash, Key);
213 Если (PluginList && !PluginList->IsEmpty())
216   Возвращает &PluginList->Top()
218 Возвращает nullptr
```

<a id="sym-1512227"></a>

## DiscoveredPluginMapUtils::FindPluginInMap_Checked

Source/Runtime/Projects/Private/PluginManager.cpp, строка 221 · function

```
TSharedRef<FPlugin> & DiscoveredPluginMapUtils::FindPluginInMap_Checked(FDiscoveredPluginMap & InMap,const FDiscoveredPluginMap::KeyType & Name)
```

Границы Ctags · строки 221–226

```
223 Объявляет — TSharedRef<FPlugin>* PluginPtr = FindPluginInMap(InMap, Name);
224 Вызывает checkf(PluginPtr, TEXT("Cannot find plugin %s"), *Name)
225 Возвращает *PluginPtr
```

<a id="sym-1512228"></a>

## DiscoveredPluginMapUtils::FindPluginInMap_FromFileName

Source/Runtime/Projects/Private/PluginManager.cpp, строка 228 · function

```
TSharedRef<FPlugin> * DiscoveredPluginMapUtils::FindPluginInMap_FromFileName(FDiscoveredPluginMap & InMap,const FString & FileName)
```

AST · строки 228–248

```
230 Объявляет — const FString PluginName = FPaths::GetBaseFilename(FileName);
231 Объявляет — TArray<TSharedRef<FPlugin>>* KnownVersions = DiscoveredPluginMapUtils::FindAllPluginVersionsWithName(InMap, PluginName);
232 Если (KnownVersions)
234   Объявляет — FString NormalizedFilenameToFind = FileName;
235   Вызывает FPaths::NormalizeFilename(NormalizedFilenameToFind)
237   Перебор — for (TSharedRef<FPlugin>& Plugin : *KnownVersions)
239     Объявляет — FString NormalizedPluginPath = Plugin->FileName;
240     Вызывает FPaths::NormalizeFilename(NormalizedPluginPath)
241     Если (NormalizedPluginPath.Equals(NormalizedFilenameToFind))
243       Возвращает &Plugin
247 Возвращает nullptr
```

<a id="sym-1512229"></a>

## DiscoveredPluginMapUtils::FindPluginInMap_FromDescriptor

Source/Runtime/Projects/Private/PluginManager.cpp, строка 250 · function

```
TSharedRef<FPlugin> * DiscoveredPluginMapUtils::FindPluginInMap_FromDescriptor(FDiscoveredPluginMap & InMap,const FPluginReferenceDescriptor & PluginDesc)
```

AST · строки 250–271

```
252 Объявляет — TArray<TSharedRef<FPlugin>>* KnownVersions = DiscoveredPluginMapUtils::FindAllPluginVersionsWithName(InMap, PluginDesc.Name);
253 Если (KnownVersions && KnownVersions->Num() > 0)
255   Если (PluginDesc.RequestedVersion.IsSet())
257     Перебор — for (TSharedRef<FPlugin>& Plugin : *KnownVersions)
259       Если (Plugin->GetDescriptor().Version == PluginDesc.RequestedVersion)
261         Возвращает &Plugin
265   Иначе
267     Возвращает &KnownVersions->Top()
270 Возвращает nullptr
```

<a id="sym-1512230"></a>

## DiscoveredPluginMapUtils::IsOfferedPlugin

Source/Runtime/Projects/Private/PluginManager.cpp, строка 273 · function

```
bool DiscoveredPluginMapUtils::IsOfferedPlugin(const FDiscoveredPluginMap & InMap,const TSharedRef<FPlugin> & Plugin)
```

AST · строки 273–282

```
275 Объявляет — const FDiscoveredPluginMap::ValueType* PluginList = InMap.Find(Plugin->Name);
276 Если (PluginList && !PluginList->IsEmpty())
279   Возвращает Plugin == PluginList->Top()
281 Возвращает false
```

<a id="sym-1512231"></a>

## DiscoveredPluginMapUtils::InsertPlugin_AsOffered

Source/Runtime/Projects/Private/PluginManager.cpp, строка 285 · function

```
void DiscoveredPluginMapUtils::InsertPlugin_AsOffered(FDiscoveredPluginMap::ValueType & MapEntry,const TSharedRef<FPlugin> & NewPlugin)
```

Передаёт управление MapEntry.Push с аргументами NewPlugin. Сам вызов записан как отдельная инструкция.

AST · строки 285–288

```
287 Вызывает MapEntry.Push(NewPlugin)
```

<a id="sym-1512232"></a>

## DiscoveredPluginMapUtils::InsertPlugin_AsSuppressed

Source/Runtime/Projects/Private/PluginManager.cpp, строка 289 · function

```
void DiscoveredPluginMapUtils::InsertPlugin_AsSuppressed(FDiscoveredPluginMap::ValueType & MapEntry,const TSharedRef<FPlugin> & NewPlugin)
```

AST · строки 289–292

```
291 Вызывает MapEntry.Insert(NewPlugin, FMath::Max(MapEntry.Num() - 1, 0))
```

<a id="sym-1512233"></a>

## DiscoveredPluginMapUtils::InsertPluginIntoMap

Source/Runtime/Projects/Private/PluginManager.cpp, строка 298 · function

```
void DiscoveredPluginMapUtils::InsertPluginIntoMap(FDiscoveredPluginMap & Map,const FDiscoveredPluginMap::KeyType & Key,const TSharedRef<FPlugin> & NewPlugin,const EInsertionType InsertionType=EInsertionType::AsOfferedPlugin)
```

AST · строки 298–311

```
300 Объявляет — FDiscoveredPluginMap::ValueType& PluginList = Map.FindOrAdd(Key);
301 Выбор ветви — switch (InsertionType)
303   Ветка EInsertionType::AsOfferedPlugin
304     Вызывает InsertPlugin_AsOffered(PluginList, NewPlugin)
305     Выходит из ближайшего цикла или switch — break;
307   Ветка EInsertionType::AsSuppressedPlugin
308     Вызывает InsertPlugin_AsSuppressed(PluginList, NewPlugin)
309     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1512234"></a>

## DiscoveredPluginMapUtils::RemovePluginFromMap

Source/Runtime/Projects/Private/PluginManager.cpp, строка 313 · function

```
void DiscoveredPluginMapUtils::RemovePluginFromMap(FDiscoveredPluginMap & InMap,const TSharedRef<FPlugin> & Plugin)
```

AST · строки 313–325

```
315 Объявляет — const uint32 PluginNameHash = GetTypeHash(Plugin->Name);
316 Объявляет — FDiscoveredPluginMap::ValueType* PluginList = InMap.FindByHash(PluginNameHash, Plugin->Name);
317 Если (PluginList)
319   Вызывает PluginList->Remove(Plugin)
320   Если (PluginList->IsEmpty())
322     Вызывает InMap.RemoveByHash(PluginNameHash, Plugin->Name)
```

<a id="sym-1512235"></a>

## DiscoveredPluginMapUtils::PromotePluginToOfferedVersion

Source/Runtime/Projects/Private/PluginManager.cpp, строка 336 · function

```
TSharedRef<FPlugin> * DiscoveredPluginMapUtils::PromotePluginToOfferedVersion(FDiscoveredPluginMap & Map,TSharedRef<FPlugin> * PluginPtr)
```

AST · строки 336–357

```
338 Объявляет — const FString& Name = (*PluginPtr)->GetName();
339 Объявляет — FDiscoveredPluginMap::ValueType* PluginList = Map.Find(Name);
342 Если (ensureAlwaysMsgf(PluginList && PluginList->GetData() <= PluginPtr && PluginPtr < PluginList->GetData() + PluginList->Num(), TEXT("Specified plugin is not registered under the name '%s'. Failed to promote it."), *Name))
345   Объявляет — TSharedRef<FPlugin>* TopPluginPtr = &PluginList->Top();
346   Если (TopPluginPtr != PluginPtr)
349     Объявляет — TSharedRef<FPlugin> OldTopPluginRef = *TopPluginPtr;
350     Записывает в *TopPluginPtr значение *PluginPtr
351     Записывает в *PluginPtr значение OldTopPluginRef
354   Возвращает TopPluginPtr
356 Возвращает nullptr
```

<a id="sym-1512236"></a>

## PluginLocalizationUtils::GetLocalizationPathsForPlugin

Source/Runtime/Projects/Private/PluginManager.cpp, строка 362 · function

```
void PluginLocalizationUtils::GetLocalizationPathsForPlugin(const IPlugin & Plugin,TArray<FString> & OutLocResPaths)
```

AST · строки 362–372

```
364 Объявляет — const FString PluginLocDir = Plugin.GetContentDir() / TEXT("Localization");
365 Перебор — for (const FLocalizationTargetDescriptor& LocTargetDesc : Plugin.GetDescriptor().LocalizationTargets)
367   Если (LocTargetDesc.ShouldLoadLocalizationTarget())
369     Вызывает OutLocResPaths.Add(PluginLocDir / LocTargetDesc.Name)
```

<a id="sym-1512237"></a>

## FPlugin::FPlugin

Source/Runtime/Projects/Private/PluginManager.cpp, строка 375 · function

```
FPlugin::FPlugin(const FString & InFileName,const FPluginDescriptor & InDescriptor,EPluginType InType)
```

AST · строки 375–384

```
376 Инициализирует — : Name(FPaths::GetBaseFilename(InFileName)) , FileName(InFileName) , Descriptor(InDescriptor) , Type(InType) , bEnabled(false) , bIsMounted(false)
382 Пустое тело функции.
```

<a id="sym-1512238"></a>

## FPlugin::~FPlugin

Source/Runtime/Projects/Private/PluginManager.cpp, строка 386 · function

```
FPlugin::~FPlugin()
```

AST · строки 386–388

```
387 Пустое тело функции.
```

<a id="sym-1512239"></a>

## FPlugin::GetBaseDir

Source/Runtime/Projects/Private/PluginManager.cpp, строка 390 · function

```
FString FPlugin::GetBaseDir() const
```

Возвращает результат FPaths::GetPath с аргументами FileName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 390–393

```
392 Возвращает FPaths::GetPath(FileName)
```

<a id="sym-1512240"></a>

## FPlugin::GetExtensionBaseDirs

Source/Runtime/Projects/Private/PluginManager.cpp, строка 395 · function

```
TArray<FString> FPlugin::GetExtensionBaseDirs() const
```

AST · строки 395–404

```
397 Объявляет — TArray<FString> OutDirs;
398 Вызывает OutDirs.Reserve(PluginExtensionFileNameList.Num())
399 Перебор — for (const FString& ExtensionFileName : PluginExtensionFileNameList)
401   Вызывает OutDirs.Emplace(FPaths::GetPath(ExtensionFileName))
403 Возвращает OutDirs
```

<a id="sym-1512241"></a>

## FPlugin::GetContentDir

Source/Runtime/Projects/Private/PluginManager.cpp, строка 406 · function

```
FString FPlugin::GetContentDir() const
```

AST · строки 406–409

```
408 Возвращает FPaths::GetPath(FileName) / TEXT("Content")
```

<a id="sym-1512242"></a>

## FPlugin::GetMountedAssetPath

Source/Runtime/Projects/Private/PluginManager.cpp, строка 411 · function

```
FString FPlugin::GetMountedAssetPath() const
```

AST · строки 411–419

```
413 Объявляет — FString Path;
414 Вызывает Path.Reserve(Name.Len() + 2)
415 Вызывает Path.AppendChar(TEXT('/'))
416 Вызывает Path.Append(Name)
417 Вызывает Path.AppendChar(TEXT('/'))
418 Возвращает Path
```

<a id="sym-1512243"></a>

## FPlugin::IsEnabledByDefault

Source/Runtime/Projects/Private/PluginManager.cpp, строка 421 · function

```
bool FPlugin::IsEnabledByDefault(const bool bAllowEnginePluginsEnabledByDefault) const
```

AST · строки 421–435

```
423 Если (Descriptor.EnabledByDefault == EPluginEnabledByDefault::Enabled)
425   Возвращает (GetLoadedFrom() == EPluginLoadedFrom::Project ? true : bAllowEnginePluginsEnabledByDefault)
427 Иначе
427   Если (Descriptor.EnabledByDefault == EPluginEnabledByDefault::Disabled)
429     Возвращает false
431   Иначе
433     Возвращает GetLoadedFrom() == EPluginLoadedFrom::Project
```

<a id="sym-1512244"></a>

## FPlugin::GetLoadedFrom

Source/Runtime/Projects/Private/PluginManager.cpp, строка 437 · function

```
EPluginLoadedFrom FPlugin::GetLoadedFrom() const
```

AST · строки 437–447

```
439 Если (Type == EPluginType::Engine || Type == EPluginType::Enterprise)
441   Возвращает EPluginLoadedFrom::Engine
443 Иначе
445   Возвращает EPluginLoadedFrom::Project
```

<a id="sym-1512245"></a>

## FPlugin::GetDescriptor

Source/Runtime/Projects/Private/PluginManager.cpp, строка 449 · function

```
const FPluginDescriptor & FPlugin::GetDescriptor() const
```

Границы Ctags · строки 449–452

```
451 Возвращает Descriptor
```

<a id="sym-1512246"></a>

## FPlugin::UpdateDescriptor

Source/Runtime/Projects/Private/PluginManager.cpp, строка 454 · function

```
bool FPlugin::UpdateDescriptor(const FPluginDescriptor & NewDescriptor,FText & OutFailReason)
```

AST · строки 454–470

```
456 Если (!NewDescriptor.UpdatePluginFile(FileName, OutFailReason))
458   Возвращает false
461 Записывает в Descriptor значение NewDescriptor
463 Объявляет — IPluginManager& PluginManager = IPluginManager::Get();
464 Если (PluginManager.OnPluginEdited().IsBound())
466   Вызывает PluginManager.OnPluginEdited().Broadcast(*this)
469 Возвращает true
```

<a id="sym-1512247"></a>

## FPlugin::GetDescriptorJson

Source/Runtime/Projects/Private/PluginManager.cpp, строка 473 · function

```
const TSharedPtr<FJsonObject> & FPlugin::GetDescriptorJson()
```

Границы Ctags · строки 473–476

```
475 Возвращает Descriptor.CachedJson
```

<a id="sym-1512248"></a>

## EnumToString

Source/Runtime/Projects/Private/PluginManager.cpp, строка 479 · function

```
const FString & EnumToString(const EPluginType & InPluginType)
```

Границы Ctags · строки 479–500

```
482 Объявляет — static const FString Engine("Engine");
483 Объявляет — static const FString Enterprise("Enterprise");
484 Объявляет — static const FString Project("Project");
485 Объявляет — static const FString External("External");
486 Объявляет — static const FString Mod("Mod");
487 Объявляет — static const FString ErrorString("Unknown plugin type, has EPluginType been changed?");
489 Выбор ветви — switch (InPluginType)
491   Ветка EPluginType::Engine
491     Возвращает Engine
492   Ветка EPluginType::Enterprise
492     Возвращает Enterprise
493   Ветка EPluginType::Project
493     Возвращает Project
494   Ветка EPluginType::External
494     Возвращает External
495   Ветка EPluginType::Mod
495     Возвращает Mod
496   Ветка default
497     Вызывает check(!"Unknown plugin type, has EPluginType been changed?")
498     Возвращает ErrorString
```

<a id="sym-1512249"></a>

## FPluginManager::FConfigurePluginResultInfo::FConfigurePluginResultInfo

Source/Runtime/Projects/Private/PluginManager.cpp, строка 520 · function

```
FPluginManager::FConfigurePluginResultInfo::FConfigurePluginResultInfo()
```

AST · строки 520–524

```
521 Инициализирует — : Code(EConfigurePluginResultCode::Unset) , PluginReference(nullptr)
523 Пустое тело функции.
```

<a id="sym-1512250"></a>

## FPluginManager::FConfigurePluginResultInfo::FConfigurePluginResultInfo

Source/Runtime/Projects/Private/PluginManager.cpp, строка 526 · function

```
FPluginManager::FConfigurePluginResultInfo::FConfigurePluginResultInfo(EConfigurePluginResultCode InCode,const FPluginReferenceDescriptor * InPluginReference)
```

AST · строки 526–530

```
527 Инициализирует — : Code(InCode) , PluginReference(InPluginReference)
529 Пустое тело функции.
```

<a id="sym-1512251"></a>

## FPluginManager::FPluginManager

Source/Runtime/Projects/Private/PluginManager.cpp, строка 533 · function

```
FPluginManager::FPluginManager()
```

AST · строки 533–540

```
535 Вызывает SCOPED_BOOT_TIMING("DiscoverAllPlugins")
536 Вызывает DiscoverAllPlugins()
539 Вызывает FCoreDelegates::GatherAdditionalLocResPathsCallback.AddRaw(this, &FPluginManager::GetLocalizationPathsForEnabledPlugins)
```

<a id="sym-1512252"></a>

## FPluginManager::~FPluginManager

Source/Runtime/Projects/Private/PluginManager.cpp, строка 542 · function

```
FPluginManager::~FPluginManager()
```

Передаёт управление FCoreDelegates::GatherAdditionalLocResPathsCallback.RemoveAll с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 542–553

```
552 Вызывает FCoreDelegates::GatherAdditionalLocResPathsCallback.RemoveAll(this)
```

<a id="sym-1512253"></a>

## FPluginManager::RefreshPluginsList

Source/Runtime/Projects/Private/PluginManager.cpp, строка 555 · function

```
void FPluginManager::RefreshPluginsList()
```

AST · строки 555–594

```
558 Цикл — for (FDiscoveredPluginMap::TIterator Iter(AllPlugins); Iter; ++Iter)
560   Объявляет — const TSharedRef<FPlugin>& Plugin = DiscoveredPluginMapUtils::ResolvePluginFromMapVal(Iter.Value());
562   Если (!Plugin->bEnabled || (Plugin->GetDescriptor().bExplicitlyLoaded && !Plugin->bIsMounted))
564     Вызывает Iter.RemoveCurrent()
566   Иначе
569     Вызывает DiscoveredPluginMapUtils::DiscardAllSuppressedVersions(Iter.Value())
575 Вызывает ReadAllPlugins(AllPlugins, PluginDiscoveryPaths)
577 Ветка препроцессора — #if WITH_EDITOR
578   Вызывает ModuleNameToPluginMap.Reset()
581 Перебор — for (const FDiscoveredPluginMap::ElementType& PluginPair : AllPlugins)
583   Объявляет — const TSharedRef<FPlugin>& Plugin = DiscoveredPluginMapUtils::ResolvePluginFromMapVal(PluginPair.Value);
584   Если (!Plugin->bEnabled)
586     Объявляет — const uint32 PluginNameHash = GetTypeHash(Plugin->GetName());
587     Вызывает PluginsToConfigure.AddByHash(PluginNameHash, Plugin->GetName())
590   Ветка препроцессора — #if WITH_EDITOR
591     Вызывает AddToModuleNameToPluginMap(Plugin)
```

<a id="sym-1512254"></a>

## VerifySinglePluginForAddOrRemove

Source/Runtime/Projects/Private/PluginManager.cpp, строка 596 · function

```
bool VerifySinglePluginForAddOrRemove(const FPluginDescriptor & Descriptor,FText & OutFailReason)
```

AST · строки 596–605

```
598 Если (!ensureMsgf(!Descriptor.bIsPluginExtension, TEXT("VerifySinglePluginForAddOrRemove does not allow platform extensions. Plugin %s"), *Descriptor.FriendlyName))
600   Записывает в OutFailReason значение FText::Format(LOCTEXT("PluginIsExtension", "Plugin '{0}' is a platform extension"), FText::FromString(Descriptor.FriendlyName))
601   Возвращает false
604 Возвращает true
```

<a id="sym-1512255"></a>

## FPluginManager::AddToPluginsList

Source/Runtime/Projects/Private/PluginManager.cpp, строка 607 · function

```
bool FPluginManager::AddToPluginsList(const FString & PluginFilename,FText * OutFailReason)
```

AST · строки 607–697

```
609 Ветка препроцессора — #if (WITH_ENGINE && !IS_PROGRAM) || WITH_PLUGIN_SUPPORT
611   Объявляет — FString PluginName = FPaths::GetBaseFilename(PluginFilename);
612   Объявляет — const TArray<TSharedRef<FPlugin>>* KnownVersions = DiscoveredPluginMapUtils::FindAllPluginVersionsWithName(AllPlugins, PluginName);
613   Если (KnownVersions)
615     Объявляет — FString NormalizedFilename = PluginFilename;
616     Вызывает FPaths::NormalizeFilename(NormalizedFilename)
617     Перебор — for (const TSharedRef<FPlugin>& Plugin : *KnownVersions)
619       Объявляет — FString NormalizedPluginPath = Plugin->FileName;
620       Вызывает FPaths::NormalizeFilename(NormalizedPluginPath)
621       Если (NormalizedPluginPath.Equals(NormalizedFilename))
623         Возвращает true
629   Объявляет — FPluginDescriptor Descriptor;
630   Объявляет — FText FailReason;
631   Объявляет — bool bSuccess = Descriptor.Load(PluginFilename, FailReason);
632   Если (bSuccess)
634     Записывает в bSuccess значение VerifySinglePluginForAddOrRemove(Descriptor, FailReason)
637   Если (bSuccess)
640     Объявляет — EPluginType PluginType = EPluginType::External;
641     Если (PluginFilename.StartsWith(FPaths::EngineDir()))
643       Записывает в PluginType значение EPluginType::Engine
645     Иначе
645       Если (PluginFilename.StartsWith(FPaths::EnterpriseDir()))
647         Записывает в PluginType значение EPluginType::Enterprise
649       Иначе
649         Если (PluginFilename.StartsWith(FPaths::ProjectModsDir()))
651           Записывает в PluginType значение EPluginType::Mod
653         Иначе
653           Если (PluginFilename.StartsWith(FPaths::GetPath(FPaths::GetProjectFilePath())))
655             Записывает в PluginType значение EPluginType::Project
659     Объявляет — FDiscoveredPluginMap NewPlugins;
660     Объявляет — TArray<TSharedRef<FPlugin>> ChildPlugins;
661     Вызывает CreatePluginObject(PluginFilename, Descriptor, PluginType, NewPlugins, ChildPlugins)
662     Вызывает ensureMsgf(ChildPlugins.Num() == 0, TEXT("AddToPluginsList does not allow plugins with bIsPluginExtension set to true. Plugin: %s"), *PluginFilename)
663     Вызывает ensure(NewPlugins.Num() == 1)
666     Объявляет — TSharedRef<FPlugin>* NewPlugin = DiscoveredPluginMapUtils::FindPluginInMap(NewPlugins, PluginName);
667     Если (ensure(NewPlugin))
670       Объявляет — const bool bPluginAlreadyExists = KnownVersions && KnownVersions->Num() > 0;
671       Объявляет — const DiscoveredPluginMapUtils::EInsertionType Priority = (bPluginAlreadyExists) ? DiscoveredPluginMapUtils::EInsertionType::AsSuppressedPlugin : DiscoveredPluginMapUtils::EInsertionType::AsOfferedPlugin;
673       Вызывает DiscoveredPluginMapUtils::InsertPluginIntoMap(AllPlugins, PluginName, *NewPlugin, Priority)
675       Ветка препроцессора — #if WITH_EDITOR
676         Если (Priority == DiscoveredPluginMapUtils::EInsertionType::AsOfferedPlugin)
678           Вызывает AddToModuleNameToPluginMap(*NewPlugin)
683     Возвращает true
685   Иначе
687     Записывает в FailReason значение FText::Format(LOCTEXT("AddToPluginsListFailed", "Failed to load plugin '{0}'\n{1}"), FText::FromString(PluginFilename), FailReason)
688     Вызывает UE_LOGF(LogPluginManager, Error, "%ls", *FailReason.ToString())
689     Если (OutFailReason)
691       Записывает в *OutFailReason значение MoveTemp(FailReason)
696 Возвращает false
```

<a id="sym-1512256"></a>

## FPluginManager::RemoveFromPluginsList

Source/Runtime/Projects/Private/PluginManager.cpp, строка 699 · function

```
bool FPluginManager::RemoveFromPluginsList(const FString & PluginFilename,FText * OutFailReason)
```

AST · строки 699–747

```
701 Ветка препроцессора — #if (WITH_ENGINE && !IS_PROGRAM) || WITH_PLUGIN_SUPPORT
702   Объявляет — TSharedRef<FPlugin>* MaybePlugin = DiscoveredPluginMapUtils::FindPluginInMap_FromFileName(AllPlugins, PluginFilename);
703   Если (MaybePlugin == nullptr)
705     Возвращает true
708   Объявляет — const TSharedRef<FPlugin> FoundPlugin = *MaybePlugin;
710   Объявляет — FText FailReason;
711   Объявляет — bool bSuccess = true;
712   Если (FoundPlugin->IsEnabled())
714     Записывает в FailReason значение FText::Format(LOCTEXT("PluginIsEnabled", "Plugin '{0}' is enabled"), FText::FromString(PluginFilename))
715     Записывает в bSuccess значение false
718   Если (bSuccess)
720     Записывает в bSuccess значение VerifySinglePluginForAddOrRemove(FoundPlugin->Descriptor, FailReason)
723   Если (!bSuccess)
725     Если (OutFailReason)
727       Записывает в *OutFailReason значение FText::Format(LOCTEXT("RemoveFromPluginsListFailed", "Failed to remove plugin '{0}'\n{1}"), FText::FromString(PluginFilename), FailReason)
729     Возвращает false
732   Ветка препроцессора — #if WITH_EDITOR
734     Если (DiscoveredPluginMapUtils::IsOfferedPlugin(AllPlugins, *MaybePlugin))
736       Вызывает RemoveFromModuleNameToPluginMap(FoundPlugin)
740   Объявляет — const uint32 PluginNameHash = GetTypeHash(FoundPlugin->GetName());
741   Вызывает PluginsToConfigure.RemoveByHash(PluginNameHash, FoundPlugin->GetName())
743   Вызывает DiscoveredPluginMapUtils::RemovePluginFromMap(AllPlugins, FoundPlugin)
746 Возвращает true
```

<a id="sym-1512257"></a>

## FPluginManager::DiscoverAllPlugins

Source/Runtime/Projects/Private/PluginManager.cpp, строка 749 · function

```
void FPluginManager::DiscoverAllPlugins()
```

AST · строки 749–771

```
751 Вызывает ensure( AllPlugins.Num() == 0 )
753 Вызывает PluginSystemDefs::GetCmdLinePluginPaths(ExternalPluginSources)
754 Вызывает PluginSystemDefs::GetEnvPluginPaths(ExternalPluginSources)
755 Перебор — for (const FExternalPluginPath& ExternalSource : ExternalPluginSources)
757   Вызывает PluginDiscoveryPaths.Add(ExternalSource.Path)
760 Вызывает ReadAllPlugins(AllPlugins, PluginDiscoveryPaths)
762 Вызывает PluginsToConfigure.Reserve(AllPlugins.Num())
763 Перебор — for (const FDiscoveredPluginMap::ElementType& PluginPair : AllPlugins)
765   Вызывает PluginsToConfigure.Add(PluginPair.Key)
766   Ветка препроцессора — #if WITH_EDITOR
767     Вызывает BuiltInPluginNames.Add(PluginPair.Key)
768     Вызывает AddToModuleNameToPluginMap(DiscoveredPluginMapUtils::ResolvePluginFromMapVal(PluginPair.Value))
```

<a id="sym-1512258"></a>

## FPluginManager::ReadAllPlugins

Source/Runtime/Projects/Private/PluginManager.cpp, строка 773 · function

```
void FPluginManager::ReadAllPlugins(FDiscoveredPluginMap & Plugins,const TSet<FString> & ExtraSearchPaths,TArray<FString> * OutPluginSources)
```

AST с фрагментами · строки 773–1056

```
776 Ветка препроцессора — #if (WITH_ENGINE && !IS_PROGRAM) || (WITH_PLUGIN_SUPPORT && !UE_DISABLE_PLUGIN_DISCOVERY)
777   Объявляет — TArray<FString> OptionalOutPluginRoots;
778   Объявляет — const FProjectDescriptor* Project = IProjectManager::Get().GetCurrentProject();
780   Ветка препроцессора — #if !WITH_EDITOR
782     Объявляет — TArray<FString> ManifestFileNames;
783     Если (Project != nullptr)
785       Вызывает FindPluginManifestsInDirectory(*FPaths::ProjectPluginsDir(), ManifestFileNames)
789   Объявляет — FScopedSlowTask SlowTask_ReadAll(3.f + (float)ExtraSearchPaths.Num());
792   Объявляет — TArray<TSharedRef<FPlugin>> ChildPlugins;
794   Ветка препроцессора — #if !WITH_EDITOR
796     Если (ManifestFileNames.Num() == 0)
799       Вызывает UE_LOGF(LogPluginManager, Verbose, "No *.upluginmanifest files found, looking for *.uplugin files instead.")
801       Вызывает SlowTask_ReadAll.EnterProgressFrame(0.5f)
803       Объявляет — TArray<FString> EnginePluginDirs = FPaths::GetExtensionDirs(FPaths::EngineDir(), TEXT("Plugins"));
804       Если (OutPluginSources)
806         Вызывает OptionalOutPluginRoots.Append(EnginePluginDirs)
809       Объявляет — FScopedSlowTask SlowTask_ReadEngine((float)EnginePluginDirs.Num());
811       Перебор — for (const FString& EnginePluginDir : EnginePluginDirs)
813         Вызывает SlowTask_ReadEngine.EnterProgressFrame()
814         Вызывает ReadPluginsInDirectory(EnginePluginDir, EPluginType::Engine, Plugins, ChildPlugins)
818       Вызывает SlowTask_ReadAll.EnterProgressFrame(0.5f)
821       Если (Project != nullptr)
823         Объявляет — TArray<FString> ProjectPluginDirs = FPaths::GetExtensionDirs(FPaths::GetPath(FPaths::GetProjectFilePath()), TEXT("Plugins"));
824         Если (OutPluginSources)
826           Вызывает OptionalOutPluginRoots.Append(ProjectPluginDirs)
828         Объявляет — FScopedSlowTask SlowTask_ReadProject((float)ProjectPluginDirs.Num());
830         Перебор — for (const FString& ProjectPluginDir : ProjectPluginDirs)
832           Вызывает SlowTask_ReadProject.EnterProgressFrame()
833           Вызывает ReadPluginsInDirectory(ProjectPluginDir, EPluginType::Project, Plugins, ChildPlugins)
837     Ветка препроцессора — #if !WITH_EDITOR
838       Операция — else { SlowTask_ReadAll.EnterProgressFrame()
841       Объявляет — FScopedSlowTask SlowTask_ReadManifest((float)ManifestFileNames.Num());
844       Перебор — for (const FString& ManifestFileName : ManifestFileNames)
846         Вызывает SlowTask_ReadManifest.EnterProgressFrame()
848         Вызывает UE_LOGF(LogPluginManager, Verbose, "Reading plugin manifest: %ls", *ManifestFileName)
849         Если (OutPluginSources)
851           Вызывает OutPluginSources->Add(FString::Printf(TEXT("Manifest: %s"), *FPaths::ConvertRelativePathToFull(ManifestFileName)))
854         Объявляет — FPluginManifest Manifest;
857         Объявляет — FText FailReason;
858         Если (!Manifest.Load(ManifestFileName, FailReason))
860           Вызывает UE_LOGF(LogPluginManager, Fatal, "%ls", *FailReason.ToString())
864         Объявляет — const FString EngineDir = FPaths::EngineDir();
865         Объявляет — const FString EnterpriseDir = FPaths::EnterpriseDir();
866         Объявляет — const FString ProjectModsDir = FPaths::ProjectModsDir();
868         Объявляет — FScopedSlowTask SlowTask_ReadManifestContents((float)Manifest.Contents.Num());
870         Перебор — for (const FPluginManifestEntry& Entry : Manifest.Contents)
872           Вызывает SlowTask_ReadManifestContents.EnterProgressFrame()
874           Объявляет — EPluginType Type;
875           Если (Entry.File.StartsWith(EngineDir))
877             Записывает в Type значение EPluginType::Engine
879           Иначе
879             Если (Entry.File.StartsWith(EnterpriseDir))
881               Записывает в Type значение EPluginType::Enterprise
883             Иначе
883               Если (Entry.File.StartsWith(ProjectModsDir))
885                 Записывает в Type значение EPluginType::Mod
887               Иначе
889                 Записывает в Type значение EPluginType::Project
891           Вызывает CreatePluginObject(Entry.File, Entry.Descriptor, Type, Plugins, ChildPlugins)
894       Фрагмент с неоднозначным синтаксисом — }
897     Вызывает SlowTask_ReadAll.EnterProgressFrame()
898     Если (Project != nullptr)
900       Объявляет — FScopedSlowTask SlowTask_ReadProject(2.f + (float)Project->GetAdditionalPluginDirectories().Num());
902       Вызывает SlowTask_ReadProject.EnterProgressFrame()
904       Вызывает ReadPluginsInDirectory(FPaths::ProjectModsDir(), EPluginType::Mod, Plugins, ChildPlugins)
905       Если (OutPluginSources)
907         Вызывает OptionalOutPluginRoots.Add(FPaths::ProjectModsDir())
911       Перебор — for (const FString& Dir : Project->GetAdditionalPluginDirectories())
913         Вызывает SlowTask_ReadProject.EnterProgressFrame()
914         Если (OutPluginSources)
916           Вызывает OptionalOutPluginRoots.Add(Dir)
918         Вызывает ReadPluginsInDirectory(Dir, EPluginType::External, Plugins, ChildPlugins)
921       Вызывает SlowTask_ReadProject.EnterProgressFrame()
923       Если (FPaths::DirectoryExists(FPaths::EnterprisePluginsDir()))
925         Если (OutPluginSources)
927           Вызывает OptionalOutPluginRoots.Add(FPaths::EnterprisePluginsDir())
929         Вызывает ReadPluginsInDirectory(FPaths::EnterprisePluginsDir(), EPluginType::Enterprise, Plugins, ChildPlugins)
933     Перебор — for (const FString& ExtraSearchPath : ExtraSearchPaths)
935       Вызывает SlowTask_ReadAll.EnterProgressFrame()
936       Если (OutPluginSources)
938         Вызывает OptionalOutPluginRoots.Add(ExtraSearchPath)
940       Вызывает ReadPluginsInDirectory(ExtraSearchPath, EPluginType::External, Plugins, ChildPlugins)
943     Вызывает SlowTask_ReadAll.EnterProgressFrame()
944     Объявляет — FScopedSlowTask SlowTask_ReadChildren((float)ChildPlugins.Num());
947     Перебор — for (TSharedRef<FPlugin> Child : ChildPlugins)
949       Вызывает SlowTask_ReadChildren.EnterProgressFrame()
952       Объявляет — TArray<FString> Tokens;
953       Вызывает FPaths::GetCleanFilename(Child->GetDescriptorFileName()).ParseIntoArray(Tokens, TEXT("_"), true)
954       Объявляет — TSharedRef<FPlugin>* ParentPtr = nullptr;
955       Если (Tokens.Num() == 2)
957         Объявляет — FString ParentPluginName = Tokens[0];
958         Записывает в ParentPtr значение DiscoveredPluginMapUtils::FindPluginInMap(Plugins, ParentPluginName)
960       Если (ParentPtr != nullptr)
962         Объявляет — TSharedRef<FPlugin>& Parent = *ParentPtr;
963         Перебор — for (const FModuleDescriptor& ChildModule : Child->GetDescriptor().Modules)
965           Объявляет — bool bFound = false;
968           Перебор — for (FModuleDescriptor& ParentModule : Parent->Descriptor.Modules)
970             Если (ParentModule.Name == ChildModule.Name && ParentModule.Type == ChildModule.Type)
972               Записывает в bFound значение true
974               Если (ParentModule.bHasExplicitPlatforms || ParentModule.PlatformAllowList.Num() > 0)
976                 Вызывает ParentModule.PlatformAllowList.Append(ChildModule.PlatformAllowList)
980               Вызывает ParentModule.PlatformDenyList.Append(ChildModule.PlatformDenyList)
983               Объявляет — auto MergePlatformArchitectureLists = []( TMap<FString,TArray<FString>>& Parent, const TMap<FString,TArray<FString>>& Child ) { for (TPair<FString,TArray<FString>> Pair : Child) { TArray<FString>* ArchList = Parent.Find(Pair.Key); if (ArchList == nullptr) { Parent.Add(Pair.Key, Pair.Value); } else { for (const FString& Arch : Pair.Value) { if (!ArchList->Contains(Arch)) { ArchList->Add(Arch); } } } } };
1004               Вызывает MergePlatformArchitectureLists( ParentModule.PlatformArchitectureAllowList, ChildModule.PlatformArchitectureAllowList)
1005               Вызывает MergePlatformArchitectureLists( ParentModule.PlatformArchitectureDenyList, ChildModule.PlatformArchitectureDenyList)
1009           Если (!bFound)
1011             Вызывает Parent->Descriptor.Modules.Add(ChildModule)
1012             Вызывает UE_LOGF(LogPluginManager, Log, "Adding extension module %ls from %ls to %ls", *ChildModule.Name.ToString(), *Child->Name, *Parent->Name)
1017         Если (Parent->GetDescriptor().bHasExplicitPlatforms || Parent->GetDescriptor().SupportedTargetPlatforms.Num() != 0)
1019           Перебор — for (const FString& SupportedTargetPlatform : Child->GetDescriptor().SupportedTargetPlatforms)
1021             Вызывает Parent->Descriptor.SupportedTargetPlatforms.AddUnique(SupportedTargetPlatform)
1026         Вызывает Parent->PluginExtensionFileNameList.Add(Child->FileName)
1028       Иначе
1030         Вызывает UE_LOGF(LogPluginManager, Error, "Child plugin %ls was not named properly. It should be in the form <ParentPlugin>_<Platform>.uplugin.", *Child->GetDescriptorFileName())
1034     Если (OutPluginSources)
1036       Перебор — for (const FString& Root : OptionalOutPluginRoots)
1038         Вызывает OutPluginSources->Add(FString::Printf(TEXT("PluginsDir: %s"), *FPaths::ConvertRelativePathToFull(Root)))
1043       Если (Project)
1045         Объявляет — bool bRunningWithPakFile = (FPlatformFileManager::Get().FindPlatformFile(TEXT("PakFile")) != nullptr);
1047         Если (bRunningWithPakFile)
1050           Вызывает OutPluginSources->Add(FString::Printf(TEXT("PakFiles: %s"), *FPaths::ConvertRelativePathToFull(FPaths::Combine(FPaths::ProjectContentDir(), TEXT("Paks")))))
```

<a id="sym-1512259"></a>

## FPluginManager::ReadAllPlugins::__anon5f4bf1b60202

Source/Runtime/Projects/Private/PluginManager.cpp, строка 984 · function

```
FPluginManager::ReadAllPlugins::__anon5f4bf1b60202( TMap<FString,TArray<FString>>& Parent, const TMap<FString,TArray<FString>>& Child )
```

Лямбда AST · строки 984–1003

```
983 Захват лямбды — []
985 Перебор — for (TPair<FString,TArray<FString>> Pair : Child)
987   Объявляет — TArray<FString>* ArchList = Parent.Find(Pair.Key);
988   Если (ArchList == nullptr)
990     Вызывает Parent.Add(Pair.Key, Pair.Value)
992   Иначе
994     Перебор — for (const FString& Arch : Pair.Value)
996       Если (!ArchList->Contains(Arch))
998         Вызывает ArchList->Add(Arch)
```

<a id="sym-1512260"></a>

## FPluginManager::ReadPluginsInDirectory

Source/Runtime/Projects/Private/PluginManager.cpp, строка 1058 · function

```
void FPluginManager::ReadPluginsInDirectory(const FString & PluginsDirectory,const EPluginType Type,FDiscoveredPluginMap & Plugins,TArray<TSharedRef<FPlugin>> & ChildPlugins)
```

AST · строки 1058–1118

```
1061 Если (FPlatformFileManager::Get().GetPlatformFile().DirectoryExists(*PluginsDirectory))
1063   Объявляет — FScopedSlowTask SlowTask_ReadPlugins(3.f);
1065   Объявляет — TArray<FString> FileNames;
1067   Вызывает SlowTask_ReadPlugins.EnterProgressFrame()
1068   Вызывает FindPluginsInDirectory(PluginsDirectory, FileNames, FPlatformFileManager::Get().GetPlatformFile())
1071   Операция — struct FLoadContext { FPluginDescriptor Descriptor; FText FailureReason; bool bResult = false; }
1078   Объявляет — TArray<FLoadContext> Contexts;
1079   Вызывает Contexts.SetNum(FileNames.Num())
1081   Вызывает SlowTask_ReadPlugins.EnterProgressFrame()
1083   Вызывает ParallelFor(TEXT("ReadPluginsInDirectory.PF"), FileNames.Num(),1, [&Contexts, &FileNames](int32 Index) { FLoadContext& Context = Contexts[Index]; Context.bResult = Context.Descriptor.Load(FileNames[Index], Context.FailureReason); }, EParallelForFlags::Unbalanced )
1094   Вызывает SlowTask_ReadPlugins.EnterProgressFrame()
1096   Объявляет — FScopedSlowTask SlowTask_CreatePlugins((float)FileNames.Num());
1098   Цикл — for (int32 Index = 0, Num = FileNames.Num(); Index < Num; ++Index)
1100     Вызывает SlowTask_CreatePlugins.EnterProgressFrame()
1102     Объявляет — const FString& FileName = FileNames[Index];
1103     Объявляет — FLoadContext& Context = Contexts[Index];
1105     Если (Context.bResult)
1107       Вызывает CreatePluginObject(FileName, Context.Descriptor, Type, Plugins, ChildPlugins)
1109     Иначе
1112       Объявляет — FString FullPath = FPaths::ConvertRelativePathToFull(FileName);
1113       Вызывает UE_LOGF(LogPluginManager, Error, "Failed to load Plugin (%ls); %ls", *FullPath, *Context.FailureReason.ToString())
```

<a id="sym-1512261"></a>

## FPluginManager::ReadPluginsInDirectory::__anon5f4bf1b60302

Source/Runtime/Projects/Private/PluginManager.cpp, строка 1086 · function

```
FPluginManager::ReadPluginsInDirectory::__anon5f4bf1b60302(int32 Index)
```

Лямбда AST · строки 1086–1089

```
1085 Захват лямбды — [&Contexts, &FileNames]
1087 Объявляет — FLoadContext& Context = Contexts[Index];
1088 Записывает в Context.bResult значение Context.Descriptor.Load(FileNames[Index], Context.FailureReason)
```

<a id="sym-1512262"></a>

## FPluginManager::FindPluginsInDirectory

Source/Runtime/Projects/Private/PluginManager.cpp, строка 1120 · function

```
void FPluginManager::FindPluginsInDirectory(const FString & PluginsDirectory,TArray<FString> & FileNames,IPlatformFile & PlatformFile)
```

AST · строки 1120–1230

```
1129 Операция — class FFindPluginsInDirectory_Visitor : public IPlatformFile::FDirectoryVisitor { public: FFindPluginsInDirectory_Visitor(TArray<FString>& OutSubDirectories) : IPlatformFile::FDirectoryVisitor(EDirectoryVisitorFlags::ThreadSafe) , SubDirectories(OutSubDirectories) { } virtual bool Visit(const TCHAR* FilenameOrDirectory, bool bIsDirectory) override { int32 FileNameLen = FCString::Strlen(FilenameOrDirectory); if (bIsDirectory) { constexpr const TCHAR ContentStr[] = TEXT("/Content"); constexpr const int32 ContentStrLen = UE_ARRAY_COUNT(ContentStr)-1; // -1 for the string's terminating zero (which would be counted by `UE_ARRAY_COUNT()`)

				if (FileNameLen >= ContentStrLen && FCString::Stricmp(&FilenameOrDirectory[FileNameLen - ContentStrLen], ContentStr) == 0)
				{
					// excluded
				}
				else
				{
					SubDirectories.Emplace(FilenameOrDirectory);
				}
			}
			else
			{
				// ideally we'd like to find this .uplugin file first before visiting anything else constexpr const TCHAR PluginExt[] = TEXT(".uplugin"); constexpr const int32 PluginExtLen = UE_ARRAY_COUNT(PluginExt)-1; // -1 for the string's terminating zero (which would be counted by `UE_ARRAY_COUNT()`)

				if (FileNameLen >= PluginExtLen && FCString::Strcmp(&FilenameOrDirectory[FileNameLen - PluginExtLen], PluginExt) == 0)
				{
					FoundPluginFile = FilenameOrDirectory;

					// Stop the iteration, we've found the .uplugin we're looking for return false; } } return true; } FString FoundPluginFile; TArray<FString>& SubDirectories; }
1177 Объявляет — TArray<FString> DirectoriesToVisit;
1178 Вызывает DirectoriesToVisit.Add(PluginsDirectory)
1180 Объявляет — FScopedSlowTask SlowTask(1000.f);
1182 Объявляет — constexpr int32 MinBatchSize = 1;
1183 Объявляет — TArray<TArray<FString>> DirectoriesToVisitNext;
1184 Объявляет — FRWLock FoundFilesLock;
1185 Цикл с условием — while (DirectoriesToVisit.Num() > 0)
1187   Объявляет — const float TotalWorkRemaining = SlowTask.TotalAmountOfWork - SlowTask.CompletedWork - SlowTask.CurrentFrameScope;
1188   Вызывает SlowTask.EnterProgressFrame(TotalWorkRemaining)
1189   Объявляет — const int32 UnitsOfWorkTodoThisLoop = DirectoriesToVisit.Num();
1191   Вызывает ParallelForWithTaskContext(TEXT("FindPluginsInDirectory.PF"), DirectoriesToVisitNext, DirectoriesToVisit.Num(), MinBatchSize, [&FoundFilesLock, &FileNames, &DirectoriesToVisit, &PlatformFile](TArray<FString>& OutDirectoriesToVisitNext, int32 Index) { // Track where we start pushing sub-directories to because we might want to discard them (if we end up finding a .uplugin). // Because of how `ParallelForWithTaskContext()` works, this array may already be populated from another execution, // so we have to be targeted about what we clear from the array. const int32 StartingDirIndex = OutDirectoriesToVisitNext.Num(); FFindPluginsInDirectory_Visitor Visitor(OutDirectoriesToVisitNext); // This visitor writes directly to `OutDirectoriesToVisitNext`, which is why we have to manage its contents PlatformFile.IterateDirectory(*DirectoriesToVisit[Index], Visitor); if (!Visitor.FoundPluginFile.IsEmpty()) { // Since we found a .uplugin, ignore sub-directories (stop from iterating deeper) -- // there shouldn't be any other .uplugin files deeper.
					// Also, disallow shrinking -- because we're trying to be fast and would rather skip mem reallocs. OutDirectoriesToVisitNext.RemoveAt(StartingDirIndex, OutDirectoriesToVisitNext.Num() - StartingDirIndex, EAllowShrinking::No); // Multiple tasks may be trying to write to this at the same time, lock it FRWScopeLock ScopeLock(FoundFilesLock, SLT_Write); FileNames.Emplace(MoveTemp(Visitor.FoundPluginFile)); } }, EParallelForFlags::Unbalanced)
1219   Объявляет — const int32 NewKnownUnitsOfWork = UnitsOfWorkTodoThisLoop + DirectoriesToVisitNext.Num();
1220   Записывает в SlowTask.CurrentFrameScope значение (float)UnitsOfWorkTodoThisLoop * (TotalWorkRemaining / (float)NewKnownUnitsOfWork)
1223   Вызывает DirectoriesToVisit.Reset(Algo::TransformAccumulate(DirectoriesToVisitNext, &TArray<FString>::Num, 0))
1225   Перебор — for (TArray<FString>& Directories : DirectoriesToVisitNext)
1227     Вызывает DirectoriesToVisit.Append(MoveTemp(Directories))
```

<a id="sym-1512263"></a>

## FPluginManager::FindPluginsInDirectory::FFindPluginsInDirectory_Visitor::FFindPluginsInDirectory_Visitor

Source/Runtime/Projects/Private/PluginManager.cpp, строка 1132 · function

```
FPluginManager::FindPluginsInDirectory::FFindPluginsInDirectory_Visitor::FFindPluginsInDirectory_Visitor(TArray<FString> & OutSubDirectories)
```

AST · строки 1132–1136

```
1133 Инициализирует — : IPlatformFile::FDirectoryVisitor(EDirectoryVisitorFlags::ThreadSafe) , SubDirectories(OutSubDirectories)
1135 Пустое тело функции.
```

<a id="sym-1512264"></a>

## FPluginManager::FindPluginsInDirectory::FFindPluginsInDirectory_Visitor::Visit

Source/Runtime/Projects/Private/PluginManager.cpp, строка 1138 · function

```
bool FPluginManager::FindPluginsInDirectory::FFindPluginsInDirectory_Visitor::Visit(const TCHAR * FilenameOrDirectory,bool bIsDirectory)
```

AST · строки 1138–1171

```
1140 Объявляет — int32 FileNameLen = FCString::Strlen(FilenameOrDirectory);
1142 Если (bIsDirectory)
1144   Объявляет — constexpr const TCHAR ContentStr[] = TEXT("/Content");
1145   Объявляет — constexpr const int32 ContentStrLen = UE_ARRAY_COUNT(ContentStr)-1;
1147   Если (FileNameLen >= ContentStrLen && FCString::Stricmp(&FilenameOrDirectory[FileNameLen - ContentStrLen], ContentStr) == 0)
1151   Иначе
1153     Вызывает SubDirectories.Emplace(FilenameOrDirectory)
1156 Иначе
1159   Объявляет — constexpr const TCHAR PluginExt[] = TEXT(".uplugin");
1160   Объявляет — constexpr const int32 PluginExtLen = UE_ARRAY_COUNT(PluginExt)-1;
1162   Если (FileNameLen >= PluginExtLen && FCString::Strcmp(&FilenameOrDirectory[FileNameLen - PluginExtLen], PluginExt) == 0)
1164     Записывает в FoundPluginFile значение FilenameOrDirectory
1167     Возвращает false
1170 Возвращает true
```

<a id="sym-1512265"></a>

## FPluginManager::FindPluginsInDirectory::__anon5f4bf1b60402

Source/Runtime/Projects/Private/PluginManager.cpp, строка 1196 · function

```
FPluginManager::FindPluginsInDirectory::__anon5f4bf1b60402(TArray<FString>& OutDirectoriesToVisitNext, int32 Index)
```

Лямбда AST · строки 1196–1215

```
1195 Захват лямбды — [&FoundFilesLock, &FileNames, &DirectoriesToVisit, &PlatformFile]
1200 Объявляет — const int32 StartingDirIndex = OutDirectoriesToVisitNext.Num();
1202 Объявляет — FFindPluginsInDirectory_Visitor Visitor(OutDirectoriesToVisitNext);
1203 Вызывает PlatformFile.IterateDirectory(*DirectoriesToVisit[Index], Visitor)
1204 Если (!Visitor.FoundPluginFile.IsEmpty())
1209   Вызывает OutDirectoriesToVisitNext.RemoveAt(StartingDirIndex, OutDirectoriesToVisitNext.Num() - StartingDirIndex, EAllowShrinking::No)
1212   Объявляет — FRWScopeLock ScopeLock(FoundFilesLock, SLT_Write);
1213   Вызывает FileNames.Emplace(MoveTemp(Visitor.FoundPluginFile))
```

<a id="sym-1512266"></a>

## FPluginManager::FindPluginManifestsInDirectory

Source/Runtime/Projects/Private/PluginManager.cpp, строка 1232 · function

```
void FPluginManager::FindPluginManifestsInDirectory(const FString & PluginManifestDirectory,TArray<FString> & FileNames)
```

AST · строки 1232–1259

```
1234 Операция — class FManifestVisitor : public IPlatformFile::FDirectoryVisitor { public: TArray<FString>& ManifestFileNames; FManifestVisitor(TArray<FString>& InManifestFileNames) : ManifestFileNames(InManifestFileNames) { } virtual bool Visit(const TCHAR* FileNameOrDirectory, bool bIsDirectory) { if (!bIsDirectory) { FStringView FileName(FileNameOrDirectory); if (FileName.EndsWith(TEXT(".upluginmanifest"))) { ManifestFileNames.Emplace(FileName); } } return true; } }
1257 Объявляет — FManifestVisitor Visitor(FileNames);
1258 Вызывает IFileManager::Get().IterateDirectory(*PluginManifestDirectory, Visitor)
```

<a id="sym-1512267"></a>

## FPluginManager::FindPluginManifestsInDirectory::FManifestVisitor::FManifestVisitor

Source/Runtime/Projects/Private/PluginManager.cpp, строка 1239 · function

```
FPluginManager::FindPluginManifestsInDirectory::FManifestVisitor::FManifestVisitor(TArray<FString> & InManifestFileNames)
```

AST · строки 1239–1241

```
1239 Инициализирует — : ManifestFileNames(InManifestFileNames)
1240 Пустое тело функции.
```

<a id="sym-1512268"></a>

## FPluginManager::FindPluginManifestsInDirectory::FManifestVisitor::Visit

Source/Runtime/Projects/Private/PluginManager.cpp, строка 1243 · function

```
bool FPluginManager::FindPluginManifestsInDirectory::FManifestVisitor::Visit(const TCHAR * FileNameOrDirectory,bool bIsDirectory)
```

AST · строки 1243–1254

```
1245 Если (!bIsDirectory)
1247   Объявляет — FStringView FileName(FileNameOrDirectory);
1248   Если (FileName.EndsWith(TEXT(".upluginmanifest")))
1250     Вызывает ManifestFileNames.Emplace(FileName)
1253 Возвращает true
```

<a id="sym-1512269"></a>

## FPluginManager::CreatePluginObject

Source/Runtime/Projects/Private/PluginManager.cpp, строка 1261 · function

```
void FPluginManager::CreatePluginObject(const FString & FileName,const FPluginDescriptor & Descriptor,const EPluginType Type,FDiscoveredPluginMap & Plugins,TArray<TSharedRef<FPlugin>> & ChildPlugins)
```

AST · строки 1261–1329

```
1263 Объявляет — TSharedRef<FPlugin> Plugin = MakeShareable(new FPlugin(FileName, Descriptor, Type));
1266 Если (Plugin->GetDescriptor().bIsPluginExtension)
1268   Вызывает ChildPlugins.Add(Plugin)
1269   Завершает вызов без значения
1272 Объявляет — FString FullPath = FPaths::ConvertRelativePathToFull(FileName);
1273 Вызывает UE_LOGF(LogPluginManager, Verbose, "Read plugin descriptor for %ls, from %ls", *Plugin->GetName(), *FullPath)
1275 Объявляет — TSharedRef<FPlugin>* ExistingPlugin = DiscoveredPluginMapUtils::FindPluginInMap(Plugins, Plugin->GetName());
1276 Если (ExistingPlugin == nullptr)
1278   Вызывает DiscoveredPluginMapUtils::InsertPluginIntoMap(Plugins, Plugin->GetName(), Plugin)
1281 Иначе
1281   Если ((*ExistingPlugin)->Type == EPluginType::Engine && Type == EPluginType::Project && !(*ExistingPlugin)->bEnabled)
1283     Вызывает UE_LOGF(LogPluginManager, Display, "By default, prioritizing project plugin (%ls) over the corresponding engine version (%ls).", *Plugin->FileName, *(*ExistingPlugin)->FileName)
1284     Вызывает DiscoveredPluginMapUtils::InsertPluginIntoMap(Plugins, Plugin->GetName(), Plugin, DiscoveredPluginMapUtils::EInsertionType::AsOfferedPlugin)
1286   Иначе
1286     Если ((*ExistingPlugin)->FileName != Plugin->FileName)
1288       Если ((*ExistingPlugin)->bEnabled)
1290         Вызывает UE_LOGF(LogPluginManager, Display, "A version of the '%ls' plugin has already been enabled (%ls); prioritizing that over the newly discovered version (%ls).", *Plugin->Name, *(*ExistingPlugin)->FileName, *Plugin->FileName)
1291         Вызывает DiscoveredPluginMapUtils::InsertPluginIntoMap(Plugins, Plugin->GetName(), Plugin, DiscoveredPluginMapUtils::EInsertionType::AsSuppressedPlugin)
1293       Иначе
1293         Если ((*ExistingPlugin)->Type == EPluginType::Project && Type == EPluginType::Engine)
1297           Вызывает UE_LOGF(LogPluginManager, Display, "By default, prioritizing project plugin (%ls) over the corresponding engine version (%ls).", *(*ExistingPlugin)->FileName, *Plugin->FileName)
1298           Вызывает DiscoveredPluginMapUtils::InsertPluginIntoMap(Plugins, Plugin->GetName(), Plugin, DiscoveredPluginMapUtils::EInsertionType::AsSuppressedPlugin)
1300         Иначе
1302           Объявляет — const int32 ExistingVersion = (*ExistingPlugin)->GetDescriptor().Version;
1303           Если (ExistingVersion != Descriptor.Version)
1305             Вызывает UE_LOGF( LogPluginManager, Display, "By default, prioritizing newer version (v%d) of '%ls' plugin, over older version (v%d).", FMath::Max(ExistingVersion, Descriptor.Version), *Plugin->GetName(), FMath::Min(ExistingVersion, Descriptor.Version))
1313             Если (ExistingVersion < Descriptor.Version)
1315               Вызывает DiscoveredPluginMapUtils::InsertPluginIntoMap(Plugins, Plugin->GetName(), Plugin, DiscoveredPluginMapUtils::EInsertionType::AsOfferedPlugin)
1317             Иначе
1319               Вызывает DiscoveredPluginMapUtils::InsertPluginIntoMap(Plugins, Plugin->GetName(), Plugin, DiscoveredPluginMapUtils::EInsertionType::AsSuppressedPlugin)
1322           Иначе
1324             Вызывает UE_LOGF(LogPluginManager, Warning, "The same version (v%d) of plugin '%ls' exists at '%ls' and '%ls' - second location will be ignored.", ExistingVersion, *Plugin->GetName(), *(*ExistingPlugin)->FileName, *Plugin->FileName)
```

<a id="sym-1512270"></a>

## FPakFileSearchVisitor::FPakFileSearchVisitor

Source/Runtime/Projects/Private/PluginManager.cpp, строка 1336 · function

```
FPakFileSearchVisitor::FPakFileSearchVisitor(TArray<FString> & InFoundFiles)
```

AST · строки 1336–1338

```
1337 Инициализирует — : FoundFiles(InFoundFiles)
1338 Пустое тело функции.
```

<a id="sym-1512271"></a>

## FPakFileSearchVisitor::Visit

Source/Runtime/Projects/Private/PluginManager.cpp, строка 1339 · function

```
bool FPakFileSearchVisitor::Visit(const TCHAR * FilenameOrDirectory,bool bIsDirectory)
```

AST · строки 1339–1350

```
1341 Если (bIsDirectory == false)
1343   Объявляет — FString Filename(FilenameOrDirectory);
1344   Если (Filename.MatchesWildcard(TEXT("*.pak")) && !FoundFiles.Contains(Filename))
1346     Вызывает FoundFiles.Add(Filename)
1349 Возвращает true
```

<a id="sym-1512272"></a>

## FPluginManager::SetBinariesRootDirectories

Source/Runtime/Projects/Private/PluginManager.cpp, строка 1353 · function

```
void FPluginManager::SetBinariesRootDirectories(const FString & InEngineBinariesRootDir,const FString & InProjectBinariesRootDir)
```

AST · строки 1353–1357

```
1355 Записывает в EngineBinariesRootDir значение InEngineBinariesRootDir
1356 Записывает в ProjectBinariesRootDir значение InProjectBinariesRootDir
```

<a id="sym-1512273"></a>

## FPluginManager::SetPreloadBinaries

Source/Runtime/Projects/Private/PluginManager.cpp, строка 1359 · function

```
void FPluginManager::SetPreloadBinaries()
```

Выполняет присваивание bPreloadedBinaries из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1359–1362

```
1361 Записывает в bPreloadedBinaries значение true
```

<a id="sym-1512274"></a>

## FPluginManager::GetPreloadBinaries

Source/Runtime/Projects/Private/PluginManager.cpp, строка 1364 · function

```
bool FPluginManager::GetPreloadBinaries()
```

AST · строки 1364–1367

```
1366 Возвращает bPreloadedBinaries
```

<a id="sym-1512275"></a>

## FPluginManager::OnLeakedPackagesFound

Source/Runtime/Projects/Private/PluginManager.cpp, строка 1369 · function

```
FPluginManager::FLeakedPackagesFoundEvent & FPluginManager::OnLeakedPackagesFound()
```

Границы Ctags · строки 1369–1372

```
1371 Возвращает LeakedPackagesFoundEvent
```

<a id="sym-1512276"></a>

## FindMatchingTargetFile

Source/Runtime/Projects/Private/PluginManager.cpp, строка 1376 · function

```
TUniquePtr<FTargetReceipt> FindMatchingTargetFile(const FString & ReceiptWildcard)
```

AST · строки 1376–1428

```
1378 Объявляет — FString DefaultEditorTarget;
1379 Вызывает GConfig->GetString(TEXT("/Script/BuildSettings.BuildSettings"), TEXT("DefaultEditorTarget"), DefaultEditorTarget, GEngineIni)
1381 Объявляет — TArray<FString> AllTargetFilesWithoutPath;
1382 Объявляет — const FString ReceiptPath = FPaths::GetPath(ReceiptWildcard);
1383 Вызывает IFileManager::Get().FindFiles(AllTargetFilesWithoutPath, *ReceiptWildcard, true, false)
1386 Объявляет — TPair<FString, TUniquePtr<FTargetReceipt>> BestMatch;
1388 Перебор — for (const FString& TargetFileWithoutPath : AllTargetFilesWithoutPath)
1390   Объявляет — FString TargetFile = FPaths::Combine(ReceiptPath, TargetFileWithoutPath);
1391   Объявляет — TUniquePtr<FTargetReceipt> Receipt = MakeUnique<FTargetReceipt>();
1392   Если (Receipt->Read(TargetFile))
1394     Если (Receipt->TargetType == FApp::GetBuildTargetType() && Receipt->Configuration == FApp::GetBuildConfiguration())
1401       Если (Receipt->TargetType != EBuildTargetType::Editor || Receipt->LaunchesCurrentExecutable())
1403         Вызывает UE_LOGF(LogPluginManager, Log, "Found matching target receipt: %ls", *TargetFile)
1404         Возвращает Receipt
1407       Объявляет — const bool bIsDefaultTarget = (DefaultEditorTarget.Len() != 0) && (DefaultEditorTarget == Receipt->TargetName);
1408       Если (bIsDefaultTarget || !BestMatch.Value)
1410         Записывает в BestMatch значение { MoveTemp(TargetFile), MoveTemp(Receipt) }
1417 Если (BestMatch.Value)
1419   Вызывает UE_LOGF(LogPluginManager, Log, "Found target receipt: %ls", *BestMatch.Key)
1421 Иначе
1423   Вызывает UE_LOGF(LogPluginManager, Log, "Unable to find target receipt in path: %ls", *ReceiptWildcard)
1427 Возвращает MoveTemp(BestMatch.Value)
```

<a id="sym-1512277"></a>

## FPluginManager::FindCompileTimePlugins

Source/Runtime/Projects/Private/PluginManager.cpp, строка 1431 · function

```
void FPluginManager::FindCompileTimePlugins(FPluginDiscoveryContext & Context)
```

AST · строки 1431–1466

```
1433 Ветка препроцессора — #if !UE_BUILD_SHIPPING
1434   Ветка препроцессора — #if READ_TARGET_ENABLED_PLUGINS_FROM_RECEIPT
1436     Вызывает SCOPED_BOOT_TIMING("ReadTargetBuildPluginsFromReceipt")
1439     Объявляет — auto ReadBuildPluginsFromFirstMatchingTargetFile = [&Context](const TCHAR* BaseDir) -> bool { const FString ReceiptWildcard = FTargetReceipt::GetDefaultPath(BaseDir, TEXT("*"), FPlatformProcess::GetBinariesSubdirectory(), FApp::GetBuildConfiguration(), nullptr); TUniquePtr<FTargetReceipt> Receipt = FindMatchingTargetFile(ReceiptWildcard); if (Receipt.IsValid()) { Context.AllowedOptionalDependencies.Append(Receipt->BuildPlugins); return true; } return false; };
1452     Вызывает UE_LOGF(LogPluginManager, Log, "Looking for build plugins target receipt")
1453     Если (!ReadBuildPluginsFromFirstMatchingTargetFile(FPlatformMisc::ProjectDir()))
1455       Вызывает ReadBuildPluginsFromFirstMatchingTargetFile(FPlatformMisc::EngineDir())
1458     Ветка препроцессора — #else
1461       Вызывает SCOPED_BOOT_TIMING("ReadTargetBuildPlugins")
1462       Вызывает Context.AllowedOptionalDependencies.Append({ UBT_TARGET_BUILD_PLUGINS })
```

<a id="sym-1512278"></a>

## FPluginManager::FindCompileTimePlugins::__anon5f4bf1b60502

Source/Runtime/Projects/Private/PluginManager.cpp, строка 1440 · function

```
bool FPluginManager::FindCompileTimePlugins::__anon5f4bf1b60502(const TCHAR* BaseDir)
```

Лямбда AST · строки 1440–1450

```
1439 Захват лямбды — [&Context]
1441 Объявляет — const FString ReceiptWildcard = FTargetReceipt::GetDefaultPath(BaseDir, TEXT("*"), FPlatformProcess::GetBinariesSubdirectory(), FApp::GetBuildConfiguration(), nullptr);
1443 Объявляет — TUniquePtr<FTargetReceipt> Receipt = FindMatchingTargetFile(ReceiptWildcard);
1444 Если (Receipt.IsValid())
1446   Вызывает Context.AllowedOptionalDependencies.Append(Receipt->BuildPlugins)
1447   Возвращает true
1449 Возвращает false
```

<a id="sym-1512279"></a>

## FPluginManager::FindCommandLinePlugins

Source/Runtime/Projects/Private/PluginManager.cpp, строка 1469 · function

```
bool FPluginManager::FindCommandLinePlugins(FPluginDiscoveryContext & Context)
```

AST · строки 1469–1602

```
1471 Вызывает SCOPED_BOOT_TIMING("ParseCmdLineForPlugins")
1473 Объявляет — auto ParsePluginsList = [this](const TCHAR* InListKey) -> TArray<FString> { TArray<FString> PluginsList; { FString PluginsListStr; FParse::Value(FCommandLine::Get(), InListKey, PluginsListStr, false); PluginsListStr.ParseIntoArray(PluginsList, TEXT(",")); } TArray<FString> PluginListFilenames; PluginsList.RemoveAll([&PluginListFilenames](const FString& ExceptPluginName) { if (ExceptPluginName.EndsWith(TEXT(".txt"))) { PluginListFilenames.Add(ExceptPluginName); return true; } return false; }); for (const FString& PluginListFilename : PluginListFilenames) //-V1078 { FFileHelper::LoadFileToStringWithLineVisitor(*PluginListFilename, [&PluginsList](FStringView Line) { PluginsList.Add(FString(Line)); }); } TArray<FString> WildcardPluginsList; PluginsList.RemoveAll([&WildcardPluginsList](const FString& ExceptPluginName) { constexpr FAsciiSet Wildcards("*?"); if (FAsciiSet::HasAny(ExceptPluginName, Wildcards)) { WildcardPluginsList.Add(ExceptPluginName); return true; } return false; }); if (WildcardPluginsList.Num() > 0) { for (const FString& PotentialPluginName : PluginsToConfigure) { bool bMatchesAnyWildcard = false; for (const FString& WildcardPluginName : WildcardPluginsList) { if (PotentialPluginName.MatchesWildcard(WildcardPluginName)) { bMatchesAnyWildcard = true; break; } } if (bMatchesAnyWildcard) { PluginsList.Add(PotentialPluginName); } } } return PluginsList; };
1538 Записывает в bAllPluginsEnabledViaCommandLine значение FParse::Param(FCommandLine::Get(), TEXT("EnableAllPlugins"))
1539 Объявляет — TArray<FString> ExtraPluginsToEnable;
1540 Если (bAllPluginsEnabledViaCommandLine)
1542   Записывает в ExtraPluginsToEnable значение PluginsToConfigure.Array()
1544 Иначе
1546   Записывает в ExtraPluginsToEnable значение ParsePluginsList(TEXT("EnablePlugins="))
1548 Если (ExtraPluginsToEnable.Num() > 0)
1550   Ветка препроцессора — #if !UE_BUILD_SHIPPING
1551     Вызывает Context.AllowedOptionalDependencies.Append(ExtraPluginsToEnable)
1554   Объявляет — auto IsRestrictedPlugin = [this](const FString& PluginName) { if (TSharedPtr<IPlugin> PluginPtr = FindPlugin(PluginName)) { const FString& PluginBaseDir = PluginPtr->GetBaseDir(); return PluginBaseDir.Contains(TEXT("/Restricted/")); } return true; };
1564   Объявляет — const TArray<FString> ExceptPlugins = ParsePluginsList(TEXT("ExceptPlugins="));
1565   Объявляет — const bool bExceptRestrictedPlugins = FParse::Param(FCommandLine::Get(), TEXT("ExceptRestrictedPlugins"));
1566   Перебор — for (const FString& EnablePluginName : ExtraPluginsToEnable)
1568     Если (!Context.ConfiguredPluginNames.Contains(EnablePluginName) && !ExceptPlugins.Contains(EnablePluginName) && (!bExceptRestrictedPlugins || !IsRestrictedPlugin(EnablePluginName)))
1570       Если (!ConfigureEnabledPluginForCurrentTarget(FPluginReferenceDescriptor(EnablePluginName, true), Context.EnabledPlugins, bAllPluginsEnabledViaCommandLine ? TEXTVIEW("Commandline EnableAllPlugins") : TEXTVIEW("CommandLine EnablePlugins="), Context.AllowedOptionalDependencies))
1573         Если (bAllPluginsEnabledViaCommandLine)
1576           Переходит к следующей итерации — continue;
1578         Возвращает false
1580       Вызывает Context.ConfiguredPluginNames.Add(EnablePluginName)
1586 Объявляет — TArray<FString> ExtraPluginsToDisable;
1587 Записывает в ExtraPluginsToDisable значение ParsePluginsList(TEXT("DisablePlugins="))
1588 Перебор — for (const FString& DisablePluginName : ExtraPluginsToDisable)
1590   Если (!Context.ConfiguredPluginNames.Contains(DisablePluginName))
1592     Если (!ConfigureEnabledPluginForCurrentTarget(FPluginReferenceDescriptor(DisablePluginName, false), Context.EnabledPlugins, TEXTVIEW("CommandLine DisablePlugins="), Context.AllowedOptionalDependencies))
1595       Возвращает false
1597     Вызывает Context.ConfiguredPluginNames.Add(DisablePluginName)
1601 Возвращает true
```

<a id="sym-1512280"></a>

## FPluginManager::FindCommandLinePlugins::__anon5f4bf1b60602

Source/Runtime/Projects/Private/PluginManager.cpp, строка 1474 · function

```
TArray<FString> FPluginManager::FindCommandLinePlugins::__anon5f4bf1b60602(const TCHAR* InListKey)
```

Лямбда AST · строки 1474–1535

```
1473 Захват лямбды — [this]
1475 Объявляет — TArray<FString> PluginsList;
1477 Объявляет — FString PluginsListStr;
1478 Вызывает FParse::Value(FCommandLine::Get(), InListKey, PluginsListStr, false)
1479 Вызывает PluginsListStr.ParseIntoArray(PluginsList, TEXT(","))
1482 Объявляет — TArray<FString> PluginListFilenames;
1483 Вызывает PluginsList.RemoveAll([&PluginListFilenames](const FString& ExceptPluginName) { if (ExceptPluginName.EndsWith(TEXT(".txt"))) { PluginListFilenames.Add(ExceptPluginName); return true; } return false; })
1493 Перебор — for (const FString& PluginListFilename : PluginListFilenames) //-V1078
1495   Вызывает FFileHelper::LoadFileToStringWithLineVisitor(*PluginListFilename, [&PluginsList](FStringView Line) { PluginsList.Add(FString(Line)); })
1501 Объявляет — TArray<FString> WildcardPluginsList;
1502 Вызывает PluginsList.RemoveAll([&WildcardPluginsList](const FString& ExceptPluginName) { constexpr FAsciiSet Wildcards("*?"); if (FAsciiSet::HasAny(ExceptPluginName, Wildcards)) { WildcardPluginsList.Add(ExceptPluginName); return true; } return false; })
1513 Если (WildcardPluginsList.Num() > 0)
1515   Перебор — for (const FString& PotentialPluginName : PluginsToConfigure)
1517     Объявляет — bool bMatchesAnyWildcard = false;
1518     Перебор — for (const FString& WildcardPluginName : WildcardPluginsList)
1520       Если (PotentialPluginName.MatchesWildcard(WildcardPluginName))
1522         Записывает в bMatchesAnyWildcard значение true
1523         Выходит из ближайшего цикла или switch — break;
1527     Если (bMatchesAnyWildcard)
1529       Вызывает PluginsList.Add(PotentialPluginName)
1534 Возвращает PluginsList
```

<a id="sym-1512281"></a>

## FPluginManager::FindCommandLinePlugins::__anon5f4bf1b60602::__anon5f4bf1b60702

Source/Runtime/Projects/Private/PluginManager.cpp, строка 1484 · function

```
FPluginManager::FindCommandLinePlugins::__anon5f4bf1b60602::__anon5f4bf1b60702(const FString& ExceptPluginName)
```

Лямбда AST · строки 1484–1491

```
1483 Захват лямбды — [&PluginListFilenames]
1485 Если (ExceptPluginName.EndsWith(TEXT(".txt")))
1487   Вызывает PluginListFilenames.Add(ExceptPluginName)
1488   Возвращает true
1490 Возвращает false
```

<a id="sym-1512282"></a>

## FPluginManager::FindCommandLinePlugins::__anon5f4bf1b60602::__anon5f4bf1b60802

Source/Runtime/Projects/Private/PluginManager.cpp, строка 1496 · function

```
FPluginManager::FindCommandLinePlugins::__anon5f4bf1b60602::__anon5f4bf1b60802(FStringView Line)
```

Лямбда AST · строки 1496–1498

```
1495 Захват лямбды — [&PluginsList]
1497 Вызывает PluginsList.Add(FString(Line))
```

<a id="sym-1512283"></a>

## FPluginManager::FindCommandLinePlugins::__anon5f4bf1b60602::__anon5f4bf1b60902

Source/Runtime/Projects/Private/PluginManager.cpp, строка 1503 · function

```
FPluginManager::FindCommandLinePlugins::__anon5f4bf1b60602::__anon5f4bf1b60902(const FString& ExceptPluginName)
```

Лямбда AST · строки 1503–1511

```
1502 Захват лямбды — [&WildcardPluginsList]
1504 Объявляет — constexpr FAsciiSet Wildcards("*?");
1505 Если (FAsciiSet::HasAny(ExceptPluginName, Wildcards))
1507   Вызывает WildcardPluginsList.Add(ExceptPluginName)
1508   Возвращает true
1510 Возвращает false
```

<a id="sym-1512284"></a>

## FPluginManager::FindCommandLinePlugins::__anon5f4bf1b60a02

Source/Runtime/Projects/Private/PluginManager.cpp, строка 1555 · function

```
FPluginManager::FindCommandLinePlugins::__anon5f4bf1b60a02(const FString& PluginName)
```

Лямбда AST · строки 1555–1562

```
1554 Захват лямбды — [this]
1556 Если (TSharedPtr<IPlugin> PluginPtr = FindPlugin(PluginName))
1558   Объявляет — const FString& PluginBaseDir = PluginPtr->GetBaseDir();
1559   Возвращает PluginBaseDir.Contains(TEXT("/Restricted/"))
1561 Возвращает true
```

<a id="sym-1512285"></a>

## FPluginManager::FindTargetPlugins

Source/Runtime/Projects/Private/PluginManager.cpp, строка 1604 · function

```
bool FPluginManager::FindTargetPlugins(FPluginDiscoveryContext & Context)
```

AST · строки 1604–1762

```
1607 Если (!FParse::Param(FCommandLine::Get(), TEXT("NoEnginePlugins")))
1609   Вызывает SCOPED_BOOT_TIMING("EnginePlugins")
1612   Объявляет — bool bAllowEnginePluginsEnabledByDefault = true;
1614   Ветка препроцессора — #if READ_TARGET_ENABLED_PLUGINS_FROM_RECEIPT
1616     Объявляет — auto ConfigurePluginsFromFirstMatchingTargetFile = [this, &Context, &bAllowEnginePluginsEnabledByDefault] (const TCHAR* BaseDir, bool& bOutError) -> bool { const FString ReceiptWildcard = FTargetReceipt::GetDefaultPath(BaseDir, TEXT("*"), FPlatformProcess::GetBinariesSubdirectory(), FApp::GetBuildConfiguration(), nullptr); FString SourceDescription = FString::Printf(TEXT("Receipt files %s"), *ReceiptWildcard); TUniquePtr<FTargetReceipt> Receipt = FindMatchingTargetFile(ReceiptWildcard); if (Receipt.IsValid()) { FReceiptProperty* AllowDefaultProperty = Algo::FindByPredicate(Receipt->AdditionalProperties, [](const FReceiptProperty& InProp) -> bool { return InProp.Name == TEXT("bAllowEnginePluginsEnabledByDefault"); }); if (AllowDefaultProperty && !FCString::Stricmp(*AllowDefaultProperty->Value, TEXT("false"))) { bAllowEnginePluginsEnabledByDefault = false; } for (const TPair<FString, bool>& Pair : Receipt->PluginNameToEnabledState) { const FString& PluginName = Pair.Key; const bool bEnabled = Pair.Value; if (!Context.ConfiguredPluginNames.Contains(PluginName)) { if (!ConfigureEnabledPluginForCurrentTarget(FPluginReferenceDescriptor(PluginName, bEnabled), Context.EnabledPlugins, SourceDescription, Context.AllowedOptionalDependencies)) { bOutError = true; break; } Context.ConfiguredPluginNames.Add(PluginName); } } return true; } return false; };
1655     Вызывает SCOPED_BOOT_TIMING("ConfigureTargetEnabledPluginsFromReceipt")
1656     Вызывает UE_LOGF(LogPluginManager, Log, "Looking for enabled plugins target receipt")
1657     Объявляет — bool bErrorConfiguring = false;
1658     Если (!ConfigurePluginsFromFirstMatchingTargetFile(FPlatformMisc::ProjectDir(), bErrorConfiguring))
1660       Вызывает ConfigurePluginsFromFirstMatchingTargetFile(FPlatformMisc::EngineDir(), bErrorConfiguring)
1662     Если (bErrorConfiguring)
1664       Возвращает false
1667     Ветка препроцессора — #else
1670       Вызывает SCOPED_BOOT_TIMING("ConfigureTargetEnabledPlugins")
1672       Перебор — for (const FStringView& TargetEnabledPlugin : std::initializer_list<FStringView>{UBT_TARGET_ENABLED_PLUGINS})
1674         Если (!Context.ConfiguredPluginNames.ContainsByHash(GetTypeHash(TargetEnabledPlugin), TargetEnabledPlugin))
1676           Если (!ConfigureEnabledPluginForCurrentTarget(FPluginReferenceDescriptor(FString{TargetEnabledPlugin}, true), Context.EnabledPlugins, TEXTVIEW("UBT_TARGET_ENABLED_PLUGINS"), Context.AllowedOptionalDependencies))
1679             Возвращает false
1681           Вызывает Context.ConfiguredPluginNames.Add(FString{TargetEnabledPlugin})
1687       Вызывает SCOPED_BOOT_TIMING("ConfigureTargetDisabledPlugins")
1689       Перебор — for (const FStringView& TargetDisabledPlugin : std::initializer_list<FStringView>{UBT_TARGET_DISABLED_PLUGINS})
1691         Если (!Context.ConfiguredPluginNames.ContainsByHash(GetTypeHash(TargetDisabledPlugin), TargetDisabledPlugin))
1693           Если (!ConfigureEnabledPluginForCurrentTarget(FPluginReferenceDescriptor(FString{TargetDisabledPlugin}, false), Context.EnabledPlugins, TEXTVIEW("UBT_TARGET_ENABLED_PLUGINS"), Context.AllowedOptionalDependencies))
1696             Возвращает false
1698           Вызывает Context.ConfiguredPluginNames.Add(FString{TargetDisabledPlugin})
1704   Объявляет — auto ProcessPluginConfigurations = [&Context, this] (const TArray<FPluginReferenceDescriptor>& PluginReferences, FStringView SourceDescription)->bool { for (const FPluginReferenceDescriptor& PluginReference : PluginReferences) { if (!Context.ConfiguredPluginNames.Contains(PluginReference.Name)) { if (!ConfigureEnabledPluginForCurrentTarget(PluginReference, Context.EnabledPlugins, SourceDescription, Context.AllowedOptionalDependencies)) { return false; } Context.ConfiguredPluginNames.Add(PluginReference.Name); } } return true; };
1722   Объявляет — const FProjectDescriptor* ProjectDescriptor = IProjectManager::Get().GetCurrentProject();
1724   Вызывает SCOPED_BOOT_TIMING("AddPluginReferences")
1726   Если (ProjectDescriptor != nullptr)
1728     Записывает в bAllowEnginePluginsEnabledByDefault значение !ProjectDescriptor->bDisableEnginePluginsByDefault
1731     Объявляет — TArray<FPluginReferenceDescriptor> PluginReferences(ProjectDescriptor->Plugins);
1732     Если (!ProcessPluginConfigurations(PluginReferences, FString::Printf(TEXT("Enabled plugins in .uproject for %s"), *ProjectDescriptor->Description)))
1735       Возвращает false
1742   Вызывает SCOPED_BOOT_TIMING("AddPluginsEnabledByDefault")
1744   Объявляет — FString SourceDescription = FString::Printf(TEXT(".uplugin files that are enabled by default"));
1745   Перебор — for (const FString& PluginName : PluginsToConfigure)
1747     Объявляет — const TSharedRef<FPlugin>& Plugin = DiscoveredPluginMapUtils::FindPluginInMap_Checked(AllPlugins, PluginName);
1748     Если (Plugin->IsEnabledByDefault(bAllowEnginePluginsEnabledByDefault) && !Context.ConfiguredPluginNames.Contains(PluginName))
1750       Если (!ConfigureEnabledPluginForCurrentTarget(FPluginReferenceDescriptor(PluginName, true), Context.EnabledPlugins, SourceDescription, Context.AllowedOptionalDependencies))
1753         Возвращает false
1755       Вызывает Context.ConfiguredPluginNames.Add(PluginName)
1761 Возвращает true
```

<a id="sym-1512286"></a>

## FPluginManager::FindTargetPlugins::__anon5f4bf1b60b02

Source/Runtime/Projects/Private/PluginManager.cpp, строка 1618 · function

```
bool FPluginManager::FindTargetPlugins::__anon5f4bf1b60b02(const TCHAR* BaseDir, bool& bOutError)
```

Лямбда AST · строки 1618–1652

```
1616 Захват лямбды — [this, &Context, &bAllowEnginePluginsEnabledByDefault]
1619 Объявляет — const FString ReceiptWildcard = FTargetReceipt::GetDefaultPath(BaseDir, TEXT("*"), FPlatformProcess::GetBinariesSubdirectory(), FApp::GetBuildConfiguration(), nullptr);
1620 Объявляет — FString SourceDescription = FString::Printf(TEXT("Receipt files %s"), *ReceiptWildcard);
1622 Объявляет — TUniquePtr<FTargetReceipt> Receipt = FindMatchingTargetFile(ReceiptWildcard);
1623 Если (Receipt.IsValid())
1625   Объявляет — FReceiptProperty* AllowDefaultProperty = Algo::FindByPredicate(Receipt->AdditionalProperties, [](const FReceiptProperty& InProp) -> bool { return InProp.Name == TEXT("bAllowEnginePluginsEnabledByDefault"); });
1627   Если (AllowDefaultProperty && !FCString::Stricmp(*AllowDefaultProperty->Value, TEXT("false")))
1629     Записывает в bAllowEnginePluginsEnabledByDefault значение false
1632   Перебор — for (const TPair<FString, bool>& Pair : Receipt->PluginNameToEnabledState)
1634     Объявляет — const FString& PluginName = Pair.Key;
1635     Объявляет — const bool bEnabled = Pair.Value;
1636     Если (!Context.ConfiguredPluginNames.Contains(PluginName))
1638       Если (!ConfigureEnabledPluginForCurrentTarget(FPluginReferenceDescriptor(PluginName, bEnabled), Context.EnabledPlugins, SourceDescription, Context.AllowedOptionalDependencies))
1641         Записывает в bOutError значение true
1642         Выходит из ближайшего цикла или switch — break;
1644       Вызывает Context.ConfiguredPluginNames.Add(PluginName)
1648   Возвращает true
1651 Возвращает false
```

<a id="sym-1512287"></a>

## FPluginManager::FindTargetPlugins::__anon5f4bf1b60b02::__anon5f4bf1b60c02

Source/Runtime/Projects/Private/PluginManager.cpp, строка 1626 · function

```
bool FPluginManager::FindTargetPlugins::__anon5f4bf1b60b02::__anon5f4bf1b60c02(const FReceiptProperty& InProp)
```

Лямбда AST · строки 1626–1626

```
1626 Захват лямбды — []
1626 Возвращает InProp.Name == TEXT("bAllowEnginePluginsEnabledByDefault")
```

<a id="sym-1512288"></a>

## FPluginManager::FindTargetPlugins::__anon5f4bf1b60d02

Source/Runtime/Projects/Private/PluginManager.cpp, строка 1706 · function

```
bool FPluginManager::FindTargetPlugins::__anon5f4bf1b60d02(const TArray<FPluginReferenceDescriptor>& PluginReferences, FStringView SourceDescription)
```

Лямбда AST · строки 1706–1719

```
1704 Захват лямбды — [&Context, this]
1707 Перебор — for (const FPluginReferenceDescriptor& PluginReference : PluginReferences)
1709   Если (!Context.ConfiguredPluginNames.Contains(PluginReference.Name))
1711     Если (!ConfigureEnabledPluginForCurrentTarget(PluginReference, Context.EnabledPlugins, SourceDescription, Context.AllowedOptionalDependencies))
1713       Возвращает false
1715     Вызывает Context.ConfiguredPluginNames.Add(PluginReference.Name)
1718 Возвращает true
```

<a id="sym-1512289"></a>

## FPluginManager::FindProgramPlugins

Source/Runtime/Projects/Private/PluginManager.cpp, строка 1765 · function

```
bool FPluginManager::FindProgramPlugins(FPluginDiscoveryContext & Context)
```

AST · строки 1765–1801

```
1767 Ветка препроцессора — #if IS_PROGRAM
1769   Вызывает SCOPED_BOOT_TIMING("AddProgramEnabledPlugins")
1771   Объявляет — auto EnableProgramPlugin = [this, &Context](const TCHAR* ConfigEntry, bool bOptionalPlugin) mutable { TArray<FString> ProgramPluginNames; GConfig->GetArray(TEXT("Plugins"), ConfigEntry, ProgramPluginNames, GEngineIni); FString SourceDescription = FString::Printf(TEXT("Engine.ini:[%s]:ProgramEnabledPlugins"), ConfigEntry); for (const FString& PluginName : ProgramPluginNames) { if (!Context.ConfiguredPluginNames.Contains(PluginName)) { FPluginReferenceDescriptor PluginReference(PluginName, true); PluginReference.bOptional = bOptionalPlugin; if (!ConfigureEnabledPluginForCurrentTarget(PluginReference, Context.EnabledPlugins, SourceDescription, Context.AllowedOptionalDependencies)) { return false; } Context.ConfiguredPluginNames.Add(PluginName); } } return true; };
1795   Если (!EnableProgramPlugin(TEXT("ProgramEnabledPlugins"), false) || !EnableProgramPlugin(TEXT("ProgramOptionalPlugins"), true))
1797     Возвращает false
1800 Возвращает true
```

<a id="sym-1512290"></a>

## FPluginManager::FindProgramPlugins::__anon5f4bf1b60e02

Source/Runtime/Projects/Private/PluginManager.cpp, строка 1772 · function

```
FPluginManager::FindProgramPlugins::__anon5f4bf1b60e02(const TCHAR* ConfigEntry, bool bOptionalPlugin)
```

Лямбда AST · строки 1772–1793

```
1771 Захват лямбды — [this, &Context]
1773 Объявляет — TArray<FString> ProgramPluginNames;
1774 Вызывает GConfig->GetArray(TEXT("Plugins"), ConfigEntry, ProgramPluginNames, GEngineIni)
1775 Объявляет — FString SourceDescription = FString::Printf(TEXT("Engine.ini:[%s]:ProgramEnabledPlugins"), ConfigEntry);
1777 Перебор — for (const FString& PluginName : ProgramPluginNames)
1779   Если (!Context.ConfiguredPluginNames.Contains(PluginName))
1781     Объявляет — FPluginReferenceDescriptor PluginReference(PluginName, true);
1782     Записывает в PluginReference.bOptional значение bOptionalPlugin
1783     Если (!ConfigureEnabledPluginForCurrentTarget(PluginReference, Context.EnabledPlugins, SourceDescription, Context.AllowedOptionalDependencies))
1786       Возвращает false
1788     Вызывает Context.ConfiguredPluginNames.Add(PluginName)
1792 Возвращает true
```

<a id="sym-1512291"></a>

## FPluginManager::MarkEnabledPlugins

Source/Runtime/Projects/Private/PluginManager.cpp, строка 1803 · function

```
void FPluginManager::MarkEnabledPlugins(FPluginDiscoveryContext & Context)
```

AST · строки 1803–1873

```
1806 Вызывает SCOPED_BOOT_TIMING("MarkEnabledPlugins")
1809 Ветка препроцессора — #if !IS_MONOLITHIC && !UE_MERGED_MODULES
1810   Объявляет — TMap<FString, FString> PluginToPhysicalFile;
1815   Если (!EngineBinariesRootDir.IsEmpty())
1817     Объявляет — TArray<FString> PhysicalFileNames;
1819     Перебор — for (const FString& EnginePluginDir : FPaths::GetExtensionDirs(EngineBinariesRootDir, TEXT("Plugins"), !GIsEditor))
1821       Вызывает FindPluginsInDirectory(EnginePluginDir, PhysicalFileNames, IPlatformFile::GetPlatformPhysical())
1824     Перебор — for (const FString& ProjectPluginDir : FPaths::GetExtensionDirs(ProjectBinariesRootDir, TEXT("Plugins"), !GIsEditor))
1826       Вызывает FindPluginsInDirectory(ProjectPluginDir, PhysicalFileNames, IPlatformFile::GetPlatformPhysical())
1829     Перебор — for (const FString& FileName : PhysicalFileNames)
1831       Объявляет — FString PluginName = FPaths::GetBaseFilename(FileName);
1832       Вызывает PluginToPhysicalFile.Add(PluginName, FileName)
1837 Перебор — for (TPair<FString, FPlugin*>& Pair : Context.EnabledPlugins)
1839   Объявляет — FPlugin& Plugin = *Pair.Value;
1841   Ветка препроцессора — #if !IS_MONOLITHIC && !UE_MERGED_MODULES
1844     Если (Plugin.Descriptor.Modules.Num() > 0)
1846       Объявляет — const TCHAR* PluginFile = *Plugin.FileName;
1849       Если (FString* PhysicalFile = PluginToPhysicalFile.Find(Plugin.Name))
1851         Записывает в PluginFile значение **PhysicalFile
1855       Объявляет — const FString PluginBinariesPath = FPaths::Combine(FPaths::GetPath(PluginFile), TEXT("Binaries"), FPlatformProcess::GetBinariesSubdirectory());
1856       Вызывает FModuleManager::Get().AddBinariesDirectory(*PluginBinariesPath, Plugin.GetLoadedFrom() == EPluginLoadedFrom::Project)
1860     Если (!IsPluginCompatible(Plugin) && !PromptToLoadIncompatiblePlugin(Plugin))
1862       Вызывает UE_LOGF(LogPluginManager, Display, "Skipping load of '%ls'.", *Plugin.Name)
1863       Переходит к следующей итерации — continue;
1866   Если (!Plugin.GetDescriptor().bExplicitlyLoaded && Plugin.GetDescriptor().LocalizationTargets.Num() > 0)
1868     Вызывает PluginLocalizationUtils::GetLocalizationPathsForPlugin(Plugin, Context.AdditionalLocResPaths)
1871   Записывает в Plugin.bEnabled значение true
```

<a id="sym-1512292"></a>

## FPluginManager::ProcessEnabledPlugins

Source/Runtime/Projects/Private/PluginManager.cpp, строка 1875 · function

```
void FPluginManager::ProcessEnabledPlugins(FPluginDiscoveryContext & Context)
```

AST · строки 1875–1989

```
1877 Вызывает SCOPED_BOOT_TIMING("ProcessEnabledPlugins")
1879 Вызывает PluginsEnabledForTarget.Reserve(Context.EnabledPlugins.Num())
1880 Перебор — for (const TPair<FString, FPlugin*>& Pair : Context.EnabledPlugins)
1882   Если (Pair.Value->bEnabled)
1884     Вызывает PluginsEnabledForTarget.Add(Pair.Key)
1888 Вызывает PluginsEnabledAtStartup.Append(PluginsEnabledForTarget)
1892 Объявляет — TArray<TSharedRef<FPlugin>> PluginsArray;
1893 Перебор — for (const FString& PluginName : PluginsToConfigure)
1895   Объявляет — TSharedRef<FPlugin> Plugin = DiscoveredPluginMapUtils::FindPluginInMap_Checked(AllPlugins, PluginName);
1898   Если (Plugin->bEnabled && !Plugin->Descriptor.bExplicitlyLoaded)
1900     Вызывает PluginsArray.Add(Plugin)
1904 Объявляет — TArray<FString> ConfigFilesPluginsCannotOverride;
1905 Вызывает GConfig->GetArray(TEXT("Plugins"), TEXT("ConfigFilesPluginsCannotOverride"), ConfigFilesPluginsCannotOverride, GEngineIni)
1907 Объявляет — FCriticalSection ConfigCS;
1908 Объявляет — FCriticalSection PluginPakCS;
1911 Объявляет — FConfigModificationTracker ChangeTracker;
1912 Записывает в ChangeTracker.bTrackLoadedFiles значение true
1913 Записывает в ChangeTracker.bSkipLoadingAlreadyLoadedFiles значение true
1915 Объявляет — TArray<FName> PluginNames;
1916 Вызывает PluginNames.Reserve(PluginsArray.Num())
1920 Перебор — for (TSharedRef<FPlugin> PluginPtr : PluginsArray)
1922   Объявляет — FPlugin& Plugin = *PluginPtr;
1923   Объявляет — FName PluginName(*Plugin.Name);
1924   Вызывает PluginNames.Add(PluginName)
1926   Вызывает UE_LOGF(LogPluginManager, Log, "Mounting %ls plugin %ls", *EnumToString(Plugin.Type), *Plugin.GetName())
1927   Вызывает UE_LOGF(LogPluginManager, Verbose, "Plugin path: %ls", *Plugin.FileName)
1929   Вызывает UE::PluginManager::Private::CheckForDeprecatedPlugin(Plugin)
1932   Объявляет — const bool bIncludePluginNameInBranchName = false;
1933   Объявляет — DynamicLayerPriority LayerPrio = Plugin.GetType() == EPluginType::Engine ? DynamicLayerPriority::EnginePlugin : DynamicLayerPriority::ProjectPlugin;
1934   Вызывает FConfigCacheIni::RegisterPlugin(PluginName, Plugin.GetBaseDir(), Plugin.GetExtensionBaseDirs(), LayerPrio, bIncludePluginNameInBranchName)
1936   Объявляет — FConfigContext ConfigContext = FConfigContext::ReadIntoGConfig();
1937   Записывает в ConfigContext.ChangeTracker значение &ChangeTracker
1938   Записывает в ConfigContext.ConfigFileTag значение *Plugin.Name
1939   Вызывает ConfigContext.Load(*Plugin.Name)
1943 Вызывает FConfigCacheIni::AddMultiplePluginsToAllBranches(PluginNames)
1946 Вызывает ParallelFor(PluginsArray.Num(), [&PluginsArray, &ConfigCS, &PluginPakCS, &ConfigFilesPluginsCannotOverride, &ChangeTracker, this](int32 Index) { FPlugin& Plugin = *PluginsArray[Index]; FName PluginName(*Plugin.Name); // Build the list of content folders if (Plugin.Descriptor.bCanContainContent) { { FScopeLock Locker(&ConfigCS); // we need to look up the section each time because other loops could add entries if (FConfigFile* EngineConfigFile = GConfig->FindConfigFile(GEngineIni)) { EngineConfigFile->AddUniqueToSection(TEXT("Core.System"), "Paths", Plugin.GetContentDir()); } } TArray<FString> FoundPaks; FPakFileSearchVisitor PakVisitor(FoundPaks); IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile(); // Pak files are loaded from <PluginName>/Content/Paks/<PlatformName> if (FPlatformProperties::RequiresCookedData()) { PlatformFile.IterateDirectoryRecursively(*(Plugin.GetContentDir() / TEXT("Paks") / FPlatformProperties::PlatformName()), PakVisitor); for (const FString& PakPath : FoundPaks) { FScopeLock Locker(&PluginPakCS); if (FCoreDelegates::MountPak.IsBound()) { FCoreDelegates::MountPak.Execute(PakPath, 0); PluginsWithPakFile.AddUnique(PluginsArray[Index]); } else { UE_LOGF(LogPluginManager, Warning, "PAK file (%ls) could not be mounted because MountPak is not bound", *PakPath); } } } } }, true)
```

<a id="sym-1512293"></a>

## FPluginManager::ProcessEnabledPlugins::__anon5f4bf1b60f02

Source/Runtime/Projects/Private/PluginManager.cpp, строка 1947 · function

```
FPluginManager::ProcessEnabledPlugins::__anon5f4bf1b60f02(int32 Index)
```

Лямбда AST · строки 1947–1988

```
1946 Захват лямбды — [&PluginsArray, &ConfigCS, &PluginPakCS, &ConfigFilesPluginsCannotOverride, &ChangeTracker, this]
1948 Объявляет — FPlugin& Plugin = *PluginsArray[Index];
1949 Объявляет — FName PluginName(*Plugin.Name);
1952 Если (Plugin.Descriptor.bCanContainContent)
1955   Объявляет — FScopeLock Locker(&ConfigCS);
1958   Если (FConfigFile* EngineConfigFile = GConfig->FindConfigFile(GEngineIni))
1960     Вызывает EngineConfigFile->AddUniqueToSection(TEXT("Core.System"), "Paths", Plugin.GetContentDir())
1964   Объявляет — TArray<FString> FoundPaks;
1965   Объявляет — FPakFileSearchVisitor PakVisitor(FoundPaks);
1966   Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
1969   Если (FPlatformProperties::RequiresCookedData())
1971     Вызывает PlatformFile.IterateDirectoryRecursively(*(Plugin.GetContentDir() / TEXT("Paks") / FPlatformProperties::PlatformName()), PakVisitor)
1973     Перебор — for (const FString& PakPath : FoundPaks)
1975       Объявляет — FScopeLock Locker(&PluginPakCS);
1976       Если (FCoreDelegates::MountPak.IsBound())
1978         Вызывает FCoreDelegates::MountPak.Execute(PakPath, 0)
1979         Вызывает PluginsWithPakFile.AddUnique(PluginsArray[Index])
1981       Иначе
1983         Вызывает UE_LOGF(LogPluginManager, Warning, "PAK file (%ls) could not be mounted because MountPak is not bound", *PakPath)
```

<a id="sym-1512294"></a>

## FPluginManager::MountContentPlugins

Source/Runtime/Projects/Private/PluginManager.cpp, строка 1991 · function

```
void FPluginManager::MountContentPlugins(FPluginDiscoveryContext & Context)
```

AST · строки 1991–2028

```
1994 Перебор — for (const FDiscoveredPluginMap::ElementType& PluginPair : AllPlugins)
1996   Объявляет — const TSharedRef<FPlugin>& PluginRef = DiscoveredPluginMapUtils::ResolvePluginFromMapVal(PluginPair.Value);
1997   Объявляет — FPlugin& Plugin = *PluginRef;
1999   Если (Plugin.IsEnabled())
2001     Если (Plugin.GetDescriptor().bExplicitlyLoaded)
2003       Переходит к следующей итерации — continue;
2006     Вызывает Plugin.SetIsMounted(true)
2008     Если ((Plugin.CanContainContent() || Plugin.CanContainVerse()))
2010       Если (NewPluginMountedEvent.IsBound())
2012         Вызывает NewPluginMountedEvent.Broadcast(Plugin)
2015       Если (ensure(RegisterMountPointDelegate.IsBound()))
2017         Объявляет — FString ContentDir = Plugin.GetContentDir();
2018         Вызывает RegisterMountPointDelegate.Execute(Plugin.GetMountedAssetPath(), ContentDir)
2021       Если (NewPluginContentMountedEvent.IsBound())
2023         Вызывает NewPluginContentMountedEvent.Broadcast(Plugin)
```

<a id="sym-1512295"></a>

## FPluginManager::ConfigureEnabledPlugins

Source/Runtime/Projects/Private/PluginManager.cpp, строка 2030 · function

```
bool FPluginManager::ConfigureEnabledPlugins()
```

AST · строки 2030–2085

```
2032 Ветка препроцессора — #if (WITH_ENGINE && !IS_PROGRAM) || WITH_PLUGIN_SUPPORT
2033   Если (PluginsToConfigure.Num() > 0)
2035     Вызывает SCOPED_BOOT_TIMING("FPluginManager::ConfigureEnabledPlugins")
2037     Записывает в bHaveAllRequiredPlugins значение false
2040     Объявляет — FPluginDiscoveryContext Context;
2043     Вызывает FindCompileTimePlugins(Context)
2044     Если (!FindCommandLinePlugins(Context))
2046       Возвращает false
2050     Если (!FindTargetPlugins(Context))
2052       Возвращает false
2056     Если (!FindProgramPlugins(Context))
2058       Возвращает false
2061     Вызывает MarkEnabledPlugins(Context)
2064     Записывает в bHaveAllRequiredPlugins значение true
2066     Вызывает ProcessEnabledPlugins(Context)
2068     Вызывает MountContentPlugins(Context)
2070     Если (Context.AdditionalLocResPaths.Num() > 0)
2072       Вызывает FTextLocalizationManager::Get().HandleLocalizationTargetsMounted(Context.AdditionalLocResPaths)
2075     Вызывает PluginsToConfigure.Empty()
2077   Иначе
2079     Записывает в bHaveAllRequiredPlugins значение true
2081   Возвращает bHaveAllRequiredPlugins
2082   Ветка препроцессора — #else
2083     Возвращает true
```

<a id="sym-1512296"></a>

## FPluginManager::RequiresTempTargetForCodePlugin

Source/Runtime/Projects/Private/PluginManager.cpp, строка 2087 · function

```
bool FPluginManager::RequiresTempTargetForCodePlugin(const FProjectDescriptor * ProjectDescriptor,const FString & Platform,EBuildConfiguration Configuration,EBuildTargetType TargetType,FText & OutReason)
```

AST · строки 2087–2124

```
2089 Объявляет — FConfigurePluginResultInfo ResultInfo;
2091 Объявляет — TSet<FString> ProjectCodePlugins;
2092 Если (!GetCodePluginsForProject(ProjectDescriptor, Platform, Configuration, TargetType, AllPlugins, ProjectCodePlugins, TSet<FString>(), ResultInfo))
2094   Записывает в OutReason значение FText::Format(LOCTEXT("TempTarget_MissingPluginForTarget", "{0} plugin is referenced by target but not found"), FText::FromString(ResultInfo.PluginReference->Name))
2095   Возвращает true
2098 Объявляет — TSet<FString> DefaultCodePlugins;
2099 Если (!GetCodePluginsForProject(nullptr, Platform, Configuration, TargetType, AllPlugins, DefaultCodePlugins, TSet<FString>(), ResultInfo))
2101   Записывает в OutReason значение FText::Format(LOCTEXT("TempTarget_MissingPluginForDefaultTarget", "{0} plugin is referenced by the default target but not found"), FText::FromString(ResultInfo.PluginReference->Name))
2102   Возвращает true
2105 Перебор — for (const FString& ProjectCodePlugin : ProjectCodePlugins)
2107   Если (!DefaultCodePlugins.Contains(ProjectCodePlugin))
2109     Записывает в OutReason значение FText::Format(LOCTEXT("TempTarget_PluginEnabled", "{0} plugin is enabled"), FText::FromString(ProjectCodePlugin))
2110     Возвращает true
2114 Перебор — for (const FString& DefaultCodePlugin : DefaultCodePlugins)
2116   Если (!ProjectCodePlugins.Contains(DefaultCodePlugin))
2118     Записывает в OutReason значение FText::Format(LOCTEXT("TempTarget_PluginDisabled", "{0} plugin is disabled"), FText::FromString(DefaultCodePlugin))
2119     Возвращает true
2123 Возвращает false
```

<a id="sym-1512297"></a>

## FPluginManager::GetCodePluginsForProject

Source/Runtime/Projects/Private/PluginManager.cpp, строка 2126 · function

```
bool FPluginManager::GetCodePluginsForProject(const FProjectDescriptor * ProjectDescriptor,const FString & Platform,EBuildConfiguration Configuration,EBuildTargetType TargetType,FDiscoveredPluginMap & AllPlugins,TSet<FString> & CodePluginNames,const TSet<FString> & AllowedOptionalDependencies,FConfigurePluginResultInfo & OutResultInfo)
```

AST · строки 2126–2196

```
2131 Вызывает check(ProjectDescriptor == nullptr || ProjectDescriptor == IProjectManager::Get().GetCurrentProject())
2134 Объявляет — const bool bLoadPluginsForTargetPlatforms = (TargetType == EBuildTargetType::Editor);
2137 Объявляет — TMap<FString, FPlugin*> EnabledPlugins;
2140 Объявляет — TSet<FString> ConfiguredPluginNames;
2143 Объявляет — bool bAllowEnginePluginsEnabledByDefault = true;
2144 Если (ProjectDescriptor != nullptr)
2146   Записывает в bAllowEnginePluginsEnabledByDefault значение !ProjectDescriptor->bDisableEnginePluginsByDefault
2149   Объявляет — TArray<FPluginReferenceDescriptor> PluginReferences(ProjectDescriptor->Plugins);
2150   Перебор — for (const FPluginReferenceDescriptor& PluginReference : PluginReferences)
2152     Если (!ConfiguredPluginNames.Contains(PluginReference.Name))
2154       Если (!ConfigureEnabledPluginForTarget(PluginReference, ProjectDescriptor, FString(), Platform, Configuration, TargetType, bLoadPluginsForTargetPlatforms, AllPlugins, EnabledPlugins, AllowedOptionalDependencies, OutResultInfo))
2158         Возвращает false
2160       Вызывает ConfiguredPluginNames.Add(PluginReference.Name)
2166 Перебор — for (const FDiscoveredPluginMap::ElementType& PluginPair : AllPlugins)
2168   Если (DiscoveredPluginMapUtils::ResolvePluginFromMapVal(PluginPair.Value)->IsEnabledByDefault(bAllowEnginePluginsEnabledByDefault) && !ConfiguredPluginNames.Contains(PluginPair.Key))
2170     Если (!ConfigureEnabledPluginForTarget(FPluginReferenceDescriptor(PluginPair.Key, true), ProjectDescriptor, FString(), Platform, Configuration, TargetType, bLoadPluginsForTargetPlatforms, AllPlugins, EnabledPlugins, AllowedOptionalDependencies, OutResultInfo))
2174       Возвращает false
2176     Вызывает ConfiguredPluginNames.Add(PluginPair.Key)
2181 Объявляет — bool bBuildDeveloperTools = (TargetType == EBuildTargetType::Editor || TargetType == EBuildTargetType::Program || (Configuration != EBuildConfiguration::Test && Configuration != EBuildConfiguration::Shipping));
2182 Объявляет — bool bRequiresCookedData = (TargetType != EBuildTargetType::Editor);
2183 Перебор — for (const TPair<FString, FPlugin*>& Pair : EnabledPlugins)
2185   Перебор — for (const FModuleDescriptor& Module : Pair.Value->GetDescriptor().Modules)
2187     Если (Module.IsCompiledInConfiguration(Platform, Configuration, FString(), TargetType, bBuildDeveloperTools, bRequiresCookedData))
2189       Вызывает CodePluginNames.Add(Pair.Key)
2190       Выходит из ближайшего цикла или switch — break;
2195 Возвращает true
```

<a id="sym-1512298"></a>

## FPluginManager::ConfigureEnabledPluginForCurrentTarget

Source/Runtime/Projects/Private/PluginManager.cpp, строка 2198 · function

```
bool FPluginManager::ConfigureEnabledPluginForCurrentTarget(const FPluginReferenceDescriptor & FirstReference,TMap<FString,FPlugin * > & EnabledPlugins,FStringView SourceOfPluginRequest,const TSet<FString> & AllowedOptionalDependencies)
```

AST с фрагментами · строки 2198–2360

```
2201 Объявляет — FConfigurePluginResultInfo ResultInfo;
2203 Если (ConfigureEnabledPluginForTarget(FirstReference, IProjectManager::Get().GetCurrentProject(), UE_APP_NAME, FPlatformMisc::GetUBTPlatform(), FApp::GetBuildConfiguration(), FApp::GetBuildTargetType(), (bool)LOAD_PLUGINS_FOR_TARGET_PLATFORMS, AllPlugins, EnabledPlugins, AllowedOptionalDependencies, ResultInfo))
2207   Возвращает true
2210 Ветка препроцессора — #if !IS_MONOLITHIC
2212   Если (!FApp::IsUnattended())
2214     Выбор ветви — switch (ResultInfo.Code)
2216       Ветка EConfigurePluginResultCode::PluginMissing
2219         Если (ResultInfo.PluginReference->MarketplaceURL.Len() > 0 && PromptToDownloadPlugin(ResultInfo.PluginReference->Name, ResultInfo.PluginReference->MarketplaceURL))
2221           Вызывает UE_LOGF(LogPluginManager, Display, "Downloading '%ls' plugin from marketplace (%ls).", *ResultInfo.PluginReference->Name, *ResultInfo.PluginReference->MarketplaceURL)
2222           Возвращает false
2226         Если (PromptToDisableMissingPlugin(FirstReference.Name, ResultInfo.PluginReference->Name))
2228           Вызывает UE_LOGF(LogPluginManager, Display, "Disabled plugin '%ls' due to missing plugin '%ls', continuing.", *FirstReference.Name, *ResultInfo.PluginReference->Name)
2229           Возвращает true
2232         Выходит из ближайшего цикла или switch — break;
2234       Ветка EConfigurePluginResultCode::PluginSealed
2237         Если (PromptToDisableSealedPlugin(FirstReference.Name, ResultInfo.PluginReference->Name))
2239           Вызывает UE_LOGF(LogPluginManager, Display, "Disabled plugin '%ls' due to sealed dependency on plugin '%ls', continuing.", *FirstReference.Name, *ResultInfo.PluginReference->Name)
2240           Возвращает true
2243         Выходит из ближайшего цикла или switch — break;
2245       Ветка EConfigurePluginResultCode::DisallowedDependency
2248         Если (PromptToDisableDisalowedPlugin(FirstReference.Name, ResultInfo.PluginReference->Name))
2250           Вызывает UE_LOGF(LogPluginManager, Display, "Disabled plugin '%ls' due to disallowed dependency on plugin '%ls', continuing.", *FirstReference.Name, *ResultInfo.PluginReference->Name)
2251           Возвращает true
2254         Выходит из ближайшего цикла или switch — break;
2256       Ветка default
2257         Вызывает checkf(0, TEXT("Unimplemented EConfigurePluginResultCode switch case"))
2265 Объявляет — bool bFatalError = FApp::IsUnattended();
2266 Объявляет — FString ErrorMessage;
2268 Ветка препроцессора — #if UE_BUILD_SHIPPING
2269   Записывает в ErrorMessage значение FString::Printf(TEXT("Unable to load plugin '%s'. Aborting."), *ResultInfo.PluginReference->Name)
2270   Ветка препроцессора — #else
2271     Объявляет — auto ReferenceChainToString = [](TArray<const FPluginReferenceDescriptor*>& Chain, const FPluginReferenceDescriptor* End) { TStringBuilder<256> ChainStr; for (const FPluginReferenceDescriptor* Iter : Chain) { ChainStr << Iter->Name << TEXTVIEW(" -> "); } ChainStr << End->Name; return FString(ChainStr); };
2281     Объявляет — TArray<FString> PluginLocations;
2282     Объявляет — FDiscoveredPluginMap UnusedListOfDiscoveredPlugins;
2283     Вызывает ReadAllPlugins(UnusedListOfDiscoveredPlugins, PluginDiscoveryPaths, &PluginLocations)
2284     Объявляет — TStringBuilder<1024> PluginLocationsStr;
2285     Перебор — for (const FString& Location : PluginLocations)
2287       Операция — PluginLocationsStr << TEXT("\n\t") << Location
2289     Если (ResultInfo.PluginReference == &FirstReference)
2291       Выбор ветви — switch (ResultInfo.Code)
2293         Ветка EConfigurePluginResultCode::PluginMissing
2294           Записывает в ErrorMessage значение FString::Printf( TEXT("Unable to load plugin '%s'. It was requested by %.*s, but is missing on disk. Aborting. Looked in these locations for .uplugin files:") TEXT("%s"), *FirstReference.Name, SourceOfPluginRequest.Len(), SourceOfPluginRequest.GetData(), *PluginLocationsStr)
2299           Выходит из ближайшего цикла или switch — break;
2300         Ветка EConfigurePluginResultCode::PluginSealed
2301           Записывает в ErrorMessage значение FString::Printf( TEXT("Unable to load plugin '%s'. It was requested by %.*s, but is is a sealed plugin and is therefore not usable. Aborting."), *FirstReference.Name, SourceOfPluginRequest.Len(), SourceOfPluginRequest.GetData())
2304           Выходит из ближайшего цикла или switch — break;
2305         Ветка EConfigurePluginResultCode::DisallowedDependency
2306           Записывает в ErrorMessage значение FString::Printf( TEXT("Unable to load plugin '%s'. It was requested by %.*s, but is a disallowed plugin is therefore not usable. Aborting."), *FirstReference.Name, SourceOfPluginRequest.Len(), SourceOfPluginRequest.GetData())
2309           Выходит из ближайшего цикла или switch — break;
2310         Ветка default
2311           Вызывает checkf(0, TEXT("Unimplemented EConfigurePluginResultCode switch case"))
2314     Иначе
2316       Выбор ветви — switch (ResultInfo.Code)
2318         Ветка EConfigurePluginResultCode::PluginMissing
2319           Записывает в ErrorMessage значение FString::Printf( TEXT("Unable to load plugin '%s'. It was requested by %.*s, but it has a dependency that is missing on disk.") TEXT("\n\tThe missing dependency is %s (ReferenceChain: %s).") TEXT("\n\tAborting.") TEXT("\n\tLooked in these locations for .uplugin files:") TEXT("%s"), *FirstReference.Name, SourceOfPluginRequest.Len(), SourceOfPluginRequest.GetData(), *ResultInfo.PluginReference->Name, *ReferenceChainToString(ResultInfo.ReferenceChain, ResultInfo.PluginReference), *PluginLocationsStr)
2328           Выходит из ближайшего цикла или switch — break;
2329         Ветка EConfigurePluginResultCode::PluginSealed
2330           Записывает в ErrorMessage значение FString::Printf( TEXT("Unable to load plugin '%s'. It was requested by %.*s, but it has a dependency on a sealed plugin.") TEXT("\n\tThe sealed dependency is %s (ReferenceChain: %s).") TEXT("\n\tAborting."), *FirstReference.Name, SourceOfPluginRequest.Len(), SourceOfPluginRequest.GetData(), *ResultInfo.PluginReference->Name, *ReferenceChainToString(ResultInfo.ReferenceChain, ResultInfo.PluginReference))
2336           Выходит из ближайшего цикла или switch — break;
2337         Ветка EConfigurePluginResultCode::DisallowedDependency
2338           Записывает в ErrorMessage значение FString::Printf( TEXT("Unable to load plugin '%s'. It was requested by %.*s, but it has a dependency on a disallowed plugin.") TEXT("\n\tThe disallowed plugin is %s (ReferenceChain: %s).") TEXT("\n\tAborting."), *FirstReference.Name, SourceOfPluginRequest.Len(), SourceOfPluginRequest.GetData(), *ResultInfo.PluginReference->Name, *ReferenceChainToString(ResultInfo.ReferenceChain, ResultInfo.PluginReference))
2344           Выходит из ближайшего цикла или switch — break;
2345         Ветка default
2346           Вызывает checkf(0, TEXT("Unimplemented EConfigurePluginResultCode switch case"))
2351 Если (bFatalError)
2353   Вызывает UE_LOGF(LogPluginManager, Fatal, "%ls", *ErrorMessage)
2355 Иначе
2357   Вызывает UE_LOGF(LogPluginManager, Error, "%ls", *ErrorMessage)
2359 Возвращает false
```

<a id="sym-1512299"></a>

## FPluginManager::ConfigureEnabledPluginForCurrentTarget::__anon5f4bf1b61002

Source/Runtime/Projects/Private/PluginManager.cpp, строка 2272 · function

```
FPluginManager::ConfigureEnabledPluginForCurrentTarget::__anon5f4bf1b61002(TArray<const FPluginReferenceDescriptor*>& Chain, const FPluginReferenceDescriptor* End)
```

Лямбда AST · строки 2272–2280

```
2271 Захват лямбды — []
2273 Объявляет — TStringBuilder<256> ChainStr;
2274 Перебор — for (const FPluginReferenceDescriptor* Iter : Chain)
2276   Операция — ChainStr << Iter->Name << TEXTVIEW(" -> ")
2278 Операция — ChainStr << End->Name
2279 Возвращает FString(ChainStr)
```

<a id="sym-1512300"></a>

## FPluginManager::ConfigureEnabledPluginForTarget

Source/Runtime/Projects/Private/PluginManager.cpp, строка 2362 · function

```
bool FPluginManager::ConfigureEnabledPluginForTarget(const FPluginReferenceDescriptor & FirstReference,const FProjectDescriptor * ProjectDescriptor,const FString & TargetName,const FString & Platform,EBuildConfiguration Configuration,EBuildTargetType TargetType,bool bLoadPluginsForTargetPlatforms,FDiscoveredPluginMap & AllPlugins,TMap<FString,FPlugin * > & EnabledPlugins,const TSet<FString> & AllowedOptionalDependencies,FConfigurePluginResultInfo & OutResultInfo)
```

AST · строки 2362–2600

```
2369 Если (EnabledPlugins.Contains(FirstReference.Name))
2372   Если (FirstReference.RequestedVersion.IsSet())
2374     Вызывает UE_CLOGF( (*EnabledPlugins.Find(FirstReference.Name))->GetDescriptor().Version != FirstReference.RequestedVersion.GetValue(), LogPluginManager, Error, "Requested explicit version (v%d) of plugin '%ls', but a different version (v%d) was already enabled by another source.", FirstReference.RequestedVersion.GetValue(), *FirstReference.Name, (*EnabledPlugins.Find(FirstReference.Name))->GetDescriptor().Version )
2382   Возвращает true
2385 Если (FirstReference.TargetsToExplicitlyLoad.Contains(TargetType))
2387   Вызывает UE_LOGF(LogPluginManager, Verbose, "Ignoring plugin '%ls' for being set to load-on-demand in project.", *FirstReference.Name)
2388   Возвращает true
2393 Объявляет — TMap<FString, const FPluginReferenceDescriptor*> SeenPlugins;
2396 Объявляет — TArray<const FPluginReferenceDescriptor*> NewPluginQueue;
2398 Вызывает OutResultInfo.ReferenceChain.Reset()
2399 Объявляет — auto SetReferenceChain = [&SeenPlugins, &OutResultInfo](const FPluginReferenceDescriptor* Reference) { while (Reference) { const FPluginReferenceDescriptor** Next = SeenPlugins.Find(Reference->Name); // SeenPlugins[FIrstReference] == FirstReference, so stop when we reach that cycle. No other cycles are possible. if (!Next || Reference == *Next) { break; } Reference = *Next; // The reference chain should not include the input Reference, so add at the end of loop rather than the beginning OutResultInfo.ReferenceChain.Add(Reference); } Algo::Reverse(OutResultInfo.ReferenceChain); };
2418 Вызывает NewPluginQueue.Add(&FirstReference)
2419 Вызывает SeenPlugins.Add(FirstReference.Name, &FirstReference)
2420 Цикл — for (int32 Idx = 0; Idx < NewPluginQueue.Num(); Idx++)
2422   Объявляет — const FPluginReferenceDescriptor& Reference = *NewPluginQueue[Idx];
2425   Если (!Reference.IsEnabledForPlatform(Platform) || !Reference.IsEnabledForTargetConfiguration(Configuration) || !Reference.IsEnabledForTarget(TargetType))
2427     Вызывает UE_LOGF(LogPluginManager, Verbose, "Ignoring plugin '%ls' for platform/configuration", *Reference.Name)
2428     Переходит к следующей итерации — continue;
2432   Если (!bLoadPluginsForTargetPlatforms && !Reference.IsSupportedTargetPlatform(Platform))
2434     Вызывает UE_LOGF(LogPluginManager, Verbose, "Ignoring plugin '%ls' due to unsupported platform", *Reference.Name)
2435     Переходит к следующей итерации — continue;
2439   Объявляет — const TSharedRef<FPlugin>* PluginPtr = DiscoveredPluginMapUtils::FindPluginInMap(AllPlugins, Reference.Name);
2440   Если (PluginPtr && Reference.RequestedVersion.IsSet())
2442     Объявляет — TArray<TSharedRef<FPlugin>>* PluginVersions = DiscoveredPluginMapUtils::FindAllPluginVersionsWithName(AllPlugins, Reference.Name);
2443     Вызывает check(PluginVersions)
2445     Объявляет — TSharedRef<FPlugin>* FoundVersion = nullptr;
2446     Перебор — for (TSharedRef<FPlugin>& PluginVersion : *PluginVersions)
2448       Если (PluginVersion->GetDescriptor().Version == Reference.RequestedVersion.GetValue())
2450         Записывает в FoundVersion значение &PluginVersion
2451         Выходит из ближайшего цикла или switch — break;
2455     Если (!FoundVersion)
2457       Вызывает UE_LOGF(LogPluginManager, Warning, "Failed to find specific version (v%d) of plugin '%ls'. Other versions exist, but the explicit version requested was missing.", Reference.RequestedVersion.GetValue(), *Reference.Name)
2460       Записывает в PluginPtr значение nullptr
2462     Иначе
2462       Если (FoundVersion != PluginPtr && (*PluginPtr)->bEnabled)
2464         Вызывает UE_LOGF(LogPluginManager, Warning, "A different version of the %ls plugin (v%d : '%ls') is already enabled. Cannot switch to v%d (%ls) while another version is active.", *Reference.Name, (*PluginPtr)->Descriptor.Version, *(*PluginPtr)->FileName, Reference.RequestedVersion.GetValue(), *(*FoundVersion)->FileName)
2467         Записывает в PluginPtr значение nullptr
2469       Иначе
2471         Записывает в PluginPtr значение DiscoveredPluginMapUtils::PromotePluginToOfferedVersion(AllPlugins, FoundVersion)
2475   Если (PluginPtr == nullptr)
2478     Если (Reference.bOptional)
2480       Вызывает UE_LOGF(LogPluginManager, Verbose, "Ignored optional reference to '%ls' plugin; plugin was not found.", *Reference.Name)
2481       Переходит к следующей итерации — continue;
2485     Записывает в OutResultInfo значение FConfigurePluginResultInfo(EConfigurePluginResultCode::PluginMissing, &Reference)
2486     Вызывает SetReferenceChain(&Reference)
2487     Возвращает false
2491   Объявляет — FPlugin& Plugin = PluginPtr->Get();
2494   Если (FPlatformMisc::ShouldDisablePluginAtRuntime(Plugin.Name))
2496     Вызывает UE_LOGF(LogPluginManager, Verbose, "Plugin '%ls' was disabled by platform.", *Reference.Name)
2497     Переходит к следующей итерации — continue;
2501   Если (!bLoadPluginsForTargetPlatforms && !Plugin.Descriptor.SupportsTargetPlatform(Platform))
2503     Вызывает UE_LOGF(LogPluginManager, Verbose, "Ignoring plugin '%ls' due to unsupported platform in plugin descriptor", *Reference.Name)
2504     Переходит к следующей итерации — continue;
2508   Если (TargetType == EBuildTargetType::Program && !Plugin.Descriptor.SupportedPrograms.Contains(TargetName))
2510     Вызывает UE_LOGF(LogPluginManager, Verbose, "Ignoring plugin '%ls' due to absence from the supported programs list", *Reference.Name)
2511     Переходит к следующей итерации — continue;
2515   Если (Plugin.Type == EPluginType::Enterprise && ProjectDescriptor != nullptr && !ProjectDescriptor->bIsEnterpriseProject)
2517     Вызывает UE_LOGF(LogPluginManager, Verbose, "Ignoring plugin '%ls' due to not being an Enterpise project", *Reference.Name)
2518     Переходит к следующей итерации — continue;
2521   Ветка препроцессора — #if IS_MONOLITHIC || UE_MERGED_MODULES
2523     Если (Reference.bOptional)
2525       Объявляет — bool bAllModulesAvailable = true;
2526       Перебор — for (const FModuleDescriptor& ModuleDescriptor : Plugin.Descriptor.Modules)
2528         Если (ModuleDescriptor.IsLoadedInCurrentConfiguration() && !FModuleManager::Get().ModuleExists(*ModuleDescriptor.Name.ToString()))
2530           Записывает в bAllModulesAvailable значение false
2531           Выходит из ближайшего цикла или switch — break;
2535       Если (!bAllModulesAvailable)
2537         Вызывает UE_LOGF(LogPluginManager, Verbose, "Ignored optional reference to '%ls' plugin; plugin's modules were not found.", *Reference.Name)
2538         Переходит к следующей итерации — continue;
2543   Ветка препроцессора — #if !UE_BUILD_SHIPPING
2544     Если (Reference.bOptional && !AllowedOptionalDependencies.IsEmpty() && !AllowedOptionalDependencies.Contains(Reference.Name))
2546       Вызывает UE_LOGF(LogPluginManager, Verbose, "Ignored optional reference to '%ls' plugin; plugin was not built by target.", *Reference.Name)
2547       Переходит к следующей итерации — continue;
2552   Перебор — for (const FPluginReferenceDescriptor& NextReference : Plugin.Descriptor.Plugins)
2554     Объявляет — const TSharedRef<FPlugin>* NextPluginPtr = DiscoveredPluginMapUtils::FindPluginInMap(AllPlugins, NextReference.Name);
2555     Объявляет — bool bIsNewlySeen = false;
2556     Объявляет — const FPluginReferenceDescriptor*& SeenReferencer = SeenPlugins.FindOrAdd(NextReference.Name, nullptr);
2557     Если (!SeenReferencer)
2559       Записывает в bIsNewlySeen значение true
2560       Записывает в SeenReferencer значение &Reference
2563     Если (NextPluginPtr != nullptr && NextPluginPtr->Get().Descriptor.bIsSealed)
2565       Записывает в OutResultInfo значение FConfigurePluginResultInfo(EConfigurePluginResultCode::PluginSealed, &NextReference)
2566       Вызывает SetReferenceChain(&NextReference)
2567       Возвращает false
2570     Если (NextPluginPtr != nullptr && Plugin.Descriptor.DisallowedPlugins.ContainsByPredicate( [&NextPluginPtr](const FPluginDisallowedDescriptor& Other) { return Other.Name == (*NextPluginPtr)->Name; }))
2573       Записывает в OutResultInfo значение FConfigurePluginResultInfo(EConfigurePluginResultCode::DisallowedDependency, &NextReference)
2576       Записывает в SeenReferencer значение &Reference
2577       Вызывает SetReferenceChain(&NextReference)
2578       Возвращает false
2581     Ветка препроцессора — #if !UE_BUILD_SHIPPING
2583       Если (NextReference.bOptional && !AllowedOptionalDependencies.IsEmpty() && !AllowedOptionalDependencies.Contains(NextReference.Name))
2585         Вызывает UE_LOGF(LogPluginManager, Verbose, "Ignored optional reference to '%ls' plugin from '%ls' plugin; plugin was not built by target.", *NextReference.Name, *Plugin.GetName())
2586         Переходит к следующей итерации — continue;
2590     Если (!EnabledPlugins.Contains(NextReference.Name) && bIsNewlySeen)
2592       Вызывает NewPluginQueue.Add(&NextReference)
2597   Вызывает EnabledPlugins.Add(Plugin.GetName(), &Plugin)
2599 Возвращает true
```

<a id="sym-1512301"></a>

## FPluginManager::ConfigureEnabledPluginForTarget::__anon5f4bf1b61102

Source/Runtime/Projects/Private/PluginManager.cpp, строка 2400 · function

```
FPluginManager::ConfigureEnabledPluginForTarget::__anon5f4bf1b61102(const FPluginReferenceDescriptor* Reference)
```

Лямбда AST · строки 2400–2414

```
2399 Захват лямбды — [&SeenPlugins, &OutResultInfo]
2401 Цикл с условием — while (Reference)
2403   Объявляет — const FPluginReferenceDescriptor** Next = SeenPlugins.Find(Reference->Name);
2405   Если (!Next || Reference == *Next)
2407     Выходит из ближайшего цикла или switch — break;
2409   Записывает в Reference значение *Next
2411   Вызывает OutResultInfo.ReferenceChain.Add(Reference)
2413 Вызывает Algo::Reverse(OutResultInfo.ReferenceChain)
```

<a id="sym-1512302"></a>

## FPluginManager::ConfigureEnabledPluginForTarget::__anon5f4bf1b61202

Source/Runtime/Projects/Private/PluginManager.cpp, строка 2571 · function

```
FPluginManager::ConfigureEnabledPluginForTarget::__anon5f4bf1b61202(const FPluginDisallowedDescriptor& Other)
```

Лямбда AST · строки 2571–2571

```
2571 Захват лямбды — [&NextPluginPtr]
2571 Возвращает Other.Name == (*NextPluginPtr)->Name
```

<a id="sym-1512303"></a>

## FPluginManager::PromptToDownloadPlugin

Source/Runtime/Projects/Private/PluginManager.cpp, строка 2602 · function

```
bool FPluginManager::PromptToDownloadPlugin(const FString & PluginName,const FString & MarketplaceURL)
```

AST · строки 2602–2620

```
2604 Если (MarketplaceURL.StartsWith("https://"))
2606   Объявляет — FText Caption = FText::Format(LOCTEXT("DownloadPluginCaption", "Missing {0} Plugin"), FText::FromString(PluginName));
2607   Объявляет — FText Message = FText::Format(LOCTEXT("DownloadPluginMessage", "This project requires the {0} plugin.\n\nWould you like to download it from the Unreal Engine Marketplace?"), FText::FromString(PluginName));
2608   Если (FMessageDialog::Open(EAppMsgType::YesNo, Message, Caption) == EAppReturnType::Yes)
2610     Объявляет — FString Error;
2611     Вызывает FPlatformProcess::LaunchURL(*MarketplaceURL, nullptr, &Error)
2612     Если (Error.Len() == 0)
2614       Возвращает true
2616     Вызывает FMessageDialog::Open(EAppMsgType::Ok, FText::FromString(Error))
2619 Возвращает false
```

<a id="sym-1512304"></a>

## FPluginManager::PromptToDisableSealedPlugin

Source/Runtime/Projects/Private/PluginManager.cpp, строка 2622 · function

```
bool FPluginManager::PromptToDisableSealedPlugin(const FString & PluginName,const FString & SealedPluginName)
```

AST · строки 2622–2628

```
2624 Объявляет — FText Message = FText::Format(LOCTEXT("DisablePluginMessage_IllegalDependency", "This project requires the '{0}' plugin, which has an illegal dependency on the sealed '{1}' plugin.\n\nWould you like to disable it?\n\nIf you do, you will no longer be able to open any assets created with it. If not, the application will close."), FText::FromString(PluginName), FText::FromString(SealedPluginName));
2625 Объявляет — FText Caption(LOCTEXT("DisablePluginCaption_IllegalDependency", "Illegal Dependency"));
2627 Возвращает PromptToDisablePlugin(Caption, Message, PluginName)
```

<a id="sym-1512305"></a>

## FPluginManager::PromptToDisableDisalowedPlugin

Source/Runtime/Projects/Private/PluginManager.cpp, строка 2630 · function

```
bool FPluginManager::PromptToDisableDisalowedPlugin(const FString & PluginName,const FString & DisallowedPluginName)
```

AST · строки 2630–2636

```
2632 Объявляет — FText Message = FText::Format(LOCTEXT("DisablePluginMessage_DisallowedDependency", "This project requires the '{0}' plugin, which has a disallowed dependency on the '{1}' plugin.\n\nWould you like to disable it?\n\nIf you do, you will no longer be able to open any assets created with it. If not, the application will close."), FText::FromString(PluginName), FText::FromString(DisallowedPluginName));
2633 Объявляет — FText Caption(LOCTEXT("DisablePluginCaption_IllegalDependency", "Illegal Dependency"));
2635 Возвращает PromptToDisablePlugin(Caption, Message, PluginName)
```

<a id="sym-1512306"></a>

## FPluginManager::PromptToDisableMissingPlugin

Source/Runtime/Projects/Private/PluginManager.cpp, строка 2638 · function

```
bool FPluginManager::PromptToDisableMissingPlugin(const FString & PluginName,const FString & MissingPluginName)
```

AST · строки 2638–2652

```
2640 Объявляет — FText Message;
2641 Если (PluginName == MissingPluginName)
2643   Записывает в Message значение FText::Format(LOCTEXT("DisablePluginMessage_NotFound", "This project requires the '{0}' plugin, which could not be found. Would you like to disable it and continue?\n\nIf you do, you will no longer be able to open any assets created with it. If not, the application will close."), FText::FromString(PluginName))
2645 Иначе
2647   Записывает в Message значение FText::Format(LOCTEXT("DisablePluginMessage_MissingDependency", "This project requires the '{0}' plugin, which has a missing dependency on the '{1}' plugin.\n\nWould you like to disable it?\n\nIf you do, you will no longer be able to open any assets created with it. If not, the application will close."), FText::FromString(PluginName), FText::FromString(MissingPluginName))
2650 Объявляет — FText Caption(LOCTEXT("DisablePluginCaption", "Missing Plugin"));
2651 Возвращает PromptToDisablePlugin(Caption, Message, PluginName)
```

<a id="sym-1512307"></a>

## FPluginManager::PromptToDisableIncompatiblePlugin

Source/Runtime/Projects/Private/PluginManager.cpp, строка 2654 · function

```
bool FPluginManager::PromptToDisableIncompatiblePlugin(const FString & PluginName,const FString & IncompatiblePluginName)
```

AST · строки 2654–2668

```
2656 Объявляет — FText Message;
2657 Если (PluginName == IncompatiblePluginName)
2659   Записывает в Message значение FText::Format(LOCTEXT("DisablePluginMessage_MissingOrIncompatibleEngineVersion", "Binaries for the '{0}' plugin are missing or incompatible with the current engine version.\n\nWould you like to disable it? You will no longer be able to open assets that were created with it."), FText::FromString(PluginName))
2661 Иначе
2663   Записывает в Message значение FText::Format(LOCTEXT("DisablePluginMessage_MissingOrIncompatibleDependency", "Binaries for the '{0}' plugin (a dependency of '{1}') are missing or incompatible with the current engine version.\n\nWould you like to disable it? You will no longer be able to open assets that were created with it."), FText::FromString(IncompatiblePluginName), FText::FromString(PluginName))
2666 Объявляет — FText Caption(LOCTEXT("DisablePluginCaption", "Missing Plugin"));
2667 Возвращает PromptToDisablePlugin(Caption, Message, PluginName)
```

<a id="sym-1512308"></a>

## FPluginManager::PromptToDisablePlugin

Source/Runtime/Projects/Private/PluginManager.cpp, строка 2670 · function

```
bool FPluginManager::PromptToDisablePlugin(const FText & Caption,const FText & Message,const FString & PluginName)
```

AST · строки 2670–2686

```
2673 Если (IProjectManager::Get().GetCurrentProject() != nullptr)
2675   Если (FMessageDialog::Open(EAppMsgType::YesNo, Message, Caption) == EAppReturnType::Yes)
2677     Объявляет — FText FailReason;
2678     Если (IProjectManager::Get().SetPluginEnabled(*PluginName, false, FailReason))
2680       Возвращает true
2682     Вызывает FMessageDialog::Open(EAppMsgType::Ok, FailReason)
2685 Возвращает false
```

<a id="sym-1512309"></a>

## FPluginManager::IsPluginCompatible

Source/Runtime/Projects/Private/PluginManager.cpp, строка 2688 · function

```
bool FPluginManager::IsPluginCompatible(const FPlugin & Plugin)
```

AST · строки 2688–2707

```
2690 Если (Plugin.Descriptor.EngineVersion.Len() > 0)
2692   Объявляет — FEngineVersion Version;
2693   Если (!FEngineVersion::Parse(Plugin.Descriptor.EngineVersion, Version))
2695     Вызывает UE_LOGF(LogPluginManager, Warning, "Engine version string in %ls could not be parsed (\"%ls\")", *Plugin.FileName, *Plugin.Descriptor.EngineVersion)
2696     Возвращает true
2699   Объявляет — EVersionComparison Comparison = FEngineVersion::GetNewest(FEngineVersion::CompatibleWith(), Version, nullptr);
2700   Если (Comparison != EVersionComparison::Neither)
2702     Вызывает UE_LOGF(LogPluginManager, Warning, "Plugin '%ls' requires engine version '%ls' and may not be compatible with the current current engine version '%ls'", *Plugin.Name, *Plugin.Descriptor.EngineVersion, *FEngineVersion::CompatibleWith().ToString())
2703     Возвращает false
2706 Возвращает true
```

<a id="sym-1512310"></a>

## FPluginManager::PromptToLoadIncompatiblePlugin

Source/Runtime/Projects/Private/PluginManager.cpp, строка 2709 · function

```
bool FPluginManager::PromptToLoadIncompatiblePlugin(const FPlugin & Plugin)
```

AST · строки 2709–2715

```
2712 Объявляет — FText Message = FText::Format(LOCTEXT("LoadIncompatiblePlugin", "The '{0}' plugin was designed for build {1}. Attempt to load it anyway?"), FText::FromString(Plugin.Name), FText::FromString(Plugin.Descriptor.EngineVersion));
2713 Объявляет — FText Caption = FText::Format(LOCTEXT("IncompatiblePluginCaption", "'{0}' is Incompatible"), FText::FromString(Plugin.Name));
2714 Возвращает FMessageDialog::Open(EAppMsgType::YesNo, Message, Caption) == EAppReturnType::Yes
```

<a id="sym-1512311"></a>

## FPluginManager::FindPluginInstance

Source/Runtime/Projects/Private/PluginManager.cpp, строка 2717 · function

```
TSharedPtr<FPlugin> FPluginManager::FindPluginInstance(const FString & Name)
```

AST · строки 2717–2728

```
2719 Объявляет — const TSharedRef<FPlugin>* Instance = DiscoveredPluginMapUtils::FindPluginInMap(AllPlugins, Name);
2720 Если (Instance == nullptr)
2722   Возвращает TSharedPtr<FPlugin>()
2724 Иначе
2726   Возвращает TSharedPtr<FPlugin>(*Instance)
```

<a id="sym-1512312"></a>

## FPluginManager::TryLoadModulesForPlugin

Source/Runtime/Projects/Private/PluginManager.cpp, строка 2731 · function

```
bool FPluginManager::TryLoadModulesForPlugin(const FPlugin & Plugin,const ELoadingPhase::Type LoadingPhase) const
```

AST · строки 2731–2792

```
2733 Объявляет — TMap<FName, EModuleLoadResult> ModuleLoadFailures;
2734 Вызывает FModuleDescriptor::LoadModulesForPhase(LoadingPhase, Plugin.Descriptor.Modules, ModuleLoadFailures)
2736 Объявляет — FText FailureMessage;
2737 Цикл — for( auto FailureIt( ModuleLoadFailures.CreateConstIterator() ); FailureIt; ++FailureIt )
2739   Объявляет — const FName ModuleNameThatFailedToLoad = FailureIt.Key();
2740   Объявляет — const EModuleLoadResult FailureReason = FailureIt.Value();
2742   Если ( FailureReason != EModuleLoadResult::Success )
2744     Объявляет — const FText PluginNameText = FText::FromString(Plugin.Name);
2745     Объявляет — const FText TextModuleName = FText::FromName(FailureIt.Key());
2747     Если ( FailureReason == EModuleLoadResult::FileNotFound )
2749       Записывает в FailureMessage значение FText::Format( LOCTEXT("PluginModuleNotFound", "Plugin '{0}' failed to load because module '{1}' could not be found.  Please ensure the plugin is properly installed, otherwise consider disabling the plugin for this project."), PluginNameText, TextModuleName )
2751     Иначе
2751       Если ( FailureReason == EModuleLoadResult::FileIncompatible )
2753         Записывает в FailureMessage значение FText::Format( LOCTEXT("PluginModuleIncompatible", "Plugin '{0}' failed to load because module '{1}' does not appear to be compatible with the current version of the engine.  The plugin may need to be recompiled."), PluginNameText, TextModuleName )
2755       Иначе
2755         Если ( FailureReason == EModuleLoadResult::CouldNotBeLoadedByOS )
2757           Записывает в FailureMessage значение FText::Format( LOCTEXT("PluginModuleCouldntBeLoaded", "Plugin '{0}' failed to load because module '{1}' could not be loaded.  There may be an operating system error or the module may not be properly set up."), PluginNameText, TextModuleName )
2759         Иначе
2759           Если ( FailureReason == EModuleLoadResult::FailedToInitialize )
2761             Записывает в FailureMessage значение FText::Format( LOCTEXT("PluginModuleFailedToInitialize", "Plugin '{0}' failed to load because module '{1}' could not be initialized successfully after it was loaded."), PluginNameText, TextModuleName )
2763           Иначе
2765             Вызывает ensure(0)
2766             Записывает в FailureMessage значение FText::Format( LOCTEXT("PluginGenericLoadFailure", "Plugin '{0}' failed to load because module '{1}' could not be loaded for an unspecified reason.  This plugin's functionality will not be available.  Please report this error."), PluginNameText, TextModuleName )
2770     Выходит из ближайшего цикла или switch — break;
2774 Если ( !FailureMessage.IsEmpty() )
2776   Если (bAllPluginsEnabledViaCommandLine)
2778     Вызывает UE_LOGF(LogPluginManager, Display, "%ls", *FailureMessage.ToString())
2780   Иначе
2782     Вызывает UE_LOGF(LogPluginManager, Error, "%ls", *FailureMessage.ToString())
2784   Если (!bAllPluginsEnabledViaCommandLine)
2786     Вызывает FMessageDialog::Open(EAppMsgType::Ok, FailureMessage)
2787     Возвращает false
2791 Возвращает true
```

<a id="sym-1512313"></a>

## FPluginManager::TryUnloadModulesForPlugin

Source/Runtime/Projects/Private/PluginManager.cpp, строка 2794 · function

```
bool FPluginManager::TryUnloadModulesForPlugin(const FPlugin & Plugin,const ELoadingPhase::Type LoadingPhase,FText * OutFailureMessage,bool bSkipUnload,bool bAllowUnloadCode) const
```

AST · строки 2794–2840

```
2796 Объявляет — TMap<FName, EModuleUnloadResult> Errors;
2797 Вызывает FModuleDescriptor::UnloadModulesForPhase(LoadingPhase, Plugin.Descriptor.Modules, Errors, bSkipUnload, bAllowUnloadCode)
2799 Объявляет — FText FailureMessage;
2800 Перебор — for( const TPair<FName, EModuleUnloadResult>& FailureIt : Errors)
2802   Объявляет — const FName ModuleNameThatFailedToLoad = FailureIt.Key;
2803   Объявляет — const EModuleUnloadResult FailureReason = FailureIt.Value;
2805   Если (FailureReason != EModuleUnloadResult::Success)
2807     Объявляет — const FText PluginNameText = FText::FromString(Plugin.Name);
2808     Объявляет — const FText TextModuleName = FText::FromName(ModuleNameThatFailedToLoad);
2810     Если (FailureReason == EModuleUnloadResult::UnloadNotSupported)
2812       Записывает в FailureMessage значение FText::Format(LOCTEXT("UnloadNotSupported", "Plugin '{0}' failed to unload because module '{1}' does not support unloading."), PluginNameText, TextModuleName)
2814     Иначе
2816       Вызывает ensure(0)
2817       Записывает в FailureMessage значение FText::Format(LOCTEXT("PluginGenericUnloadFailure", "Plugin '{0}' failed to unload because module '{1}' could not be unloaded for an unspecified reason. Please report this error."), PluginNameText, TextModuleName)
2821     Выходит из ближайшего цикла или switch — break;
2825 Если (!FailureMessage.IsEmpty())
2827   Вызывает UE_LOGF(LogPluginManager, Error, "%ls", *FailureMessage.ToString())
2829   Вызывает FMessageDialog::Open(EAppMsgType::Ok, FailureMessage)
2831   Если (OutFailureMessage)
2833     Записывает в *OutFailureMessage значение MoveTemp(FailureMessage)
2836   Возвращает false
2839 Возвращает true
```

<a id="sym-1512314"></a>

## FPluginManager::LoadModulesForEnabledPlugins

Source/Runtime/Projects/Private/PluginManager.cpp, строка 2842 · function

```
bool FPluginManager::LoadModulesForEnabledPlugins(const ELoadingPhase::Type LoadingPhase)
```

AST · строки 2842–2937

```
2844 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FPluginManager::LoadModulesForEnabledPlugins)
2847 Объявляет — bool bSuccess = true;
2848 Если (!ConfigureEnabledPlugins())
2850   Записывает в bSuccess значение false
2852 Иначе
2854   Объявляет — const FStringView LoadingPhaseAsString = FStringView(ELoadingPhase::ToString(LoadingPhase));
2855   Объявляет — FScopedSlowTask SlowTask((float)AllPlugins.Num(), FText::Format(LOCTEXT("LoadingModulesForEnabledPlugins", "Loading Plugin Modules for Phase {0}"), FText::FromStringView(LoadingPhaseAsString)));
2857   Записывает в SlowTask.Visibility значение ESlowTaskVisibility::Important
2858   Вызывает LLM_SCOPE_BYNAME(TEXT("Modules"))
2861   Объявляет — int32 NumProcessedSinceProgress = 0;
2862   Перебор — for (const FDiscoveredPluginMap::ElementType& PluginPair : AllPlugins)
2864     Операция — ++NumProcessedSinceProgress
2865     Объявляет — const TSharedRef<FPlugin>& Plugin = DiscoveredPluginMapUtils::ResolvePluginFromMapVal(PluginPair.Value);
2867     Если (Plugin->bEnabled && !Plugin->Descriptor.bExplicitlyLoaded)
2869       Объявляет — const FText Message = FText::Format(LOCTEXT("LoadingModulesForPlugin", "Loading {0} Modules for Plugin: {1}"), FText::FromStringView(LoadingPhaseAsString), FText::FromString(Plugin->Name));
2872       Вызывает SlowTask.EnterProgressFrame((float)NumProcessedSinceProgress, Message)
2873       Записывает в NumProcessedSinceProgress значение 0
2875       Если (!TryLoadModulesForPlugin(Plugin.Get(), LoadingPhase))
2877         Записывает в bSuccess значение false
2878         Выходит из ближайшего цикла или switch — break;
2883   Ветка препроцессора — #if !UE_MERGED_MODULES
2887     Если (bPreloadedBinaries && LoadingPhase == ELoadingPhase::PostConfigInit)
2889       Вызывает UE_SCOPED_ENGINE_ACTIVITY("Preloading all plugin binaries")
2890       Перебор — for (const FDiscoveredPluginMap::ElementType& PluginPair : AllPlugins)
2892         Если (!CanEnablePluginInCurrentTarget(PluginPair.Key))
2894           Вызывает UE_LOGF(LogPluginManager, Display, "Skipping loading modules for %ls. Plugin is not enabled for current target.", *PluginPair.Key)
2895           Переходит к следующей итерации — continue;
2897         Перебор — for (auto& ModuleName : DiscoveredPluginMapUtils::ResolvePluginFromMapVal(PluginPair.Value)->Descriptor.Modules)
2899           Если (ModuleName.IsCompiledInCurrentConfiguration())
2901             Вызывает FModuleManager::Get().LoadModuleBinaryOnly(ModuleName.Name)
2911 Вызывает UE_CLOGF(LastCompletedLoadingPhase != ELoadingPhase::None && LastCompletedLoadingPhase > LoadingPhase, LogPluginManager, Error, "LoadModulesForEnabledPlugins called on phase %d after already being called on later phase %d.", static_cast<int32>(LoadingPhase), static_cast<int32>(LastCompletedLoadingPhase))
2915 Ветка препроцессора — #if WITH_ENGINE
2924   Вызывает UE_CLOGF((LastCompletedLoadingPhase == ELoadingPhase::None && LoadingPhase != ELoadingPhase::EarliestPossible) || (LastCompletedLoadingPhase != ELoadingPhase::None && static_cast<int32>(LoadingPhase) > static_cast<int32>(LastCompletedLoadingPhase) + 1), LogPluginManager, Error, "LoadModulesForEnabledPlugins called on phase %d after last being called on phase %d, which skipped phase %d.", static_cast<int32>(LoadingPhase), static_cast<int32>(LastCompletedLoadingPhase), static_cast<int32>(LastCompletedLoadingPhase) + 1)
2934 Записывает в LastCompletedLoadingPhase значение LoadingPhase
2935 Вызывает LoadingPhaseCompleteEvent.Broadcast(LoadingPhase, bSuccess)
2936 Возвращает bSuccess
```

<a id="sym-1512315"></a>

## FPluginManager::OnLoadingPhaseComplete

Source/Runtime/Projects/Private/PluginManager.cpp, строка 2939 · function

```
IPluginManager::FLoadingModulesForPhaseEvent & FPluginManager::OnLoadingPhaseComplete()
```

Границы Ctags · строки 2939–2942

```
2941 Возвращает LoadingPhaseCompleteEvent
```

<a id="sym-1512316"></a>

## FPluginManager::GetLastCompletedLoadingPhase

Source/Runtime/Projects/Private/PluginManager.cpp, строка 2944 · function

```
ELoadingPhase::Type FPluginManager::GetLastCompletedLoadingPhase() const
```

AST · строки 2944–2947

```
2946 Возвращает LastCompletedLoadingPhase
```

<a id="sym-1512317"></a>

## FPluginManager::GetLocalizationPathsForEnabledPlugins

Source/Runtime/Projects/Private/PluginManager.cpp, строка 2949 · function

```
void FPluginManager::GetLocalizationPathsForEnabledPlugins(TArray<FString> & OutLocResPaths)
```

AST · строки 2949–2965

```
2955 Перебор — for (const FDiscoveredPluginMap::ElementType& PluginPair : AllPlugins)
2957   Объявляет — const TSharedRef<FPlugin>& Plugin = DiscoveredPluginMapUtils::ResolvePluginFromMapVal(PluginPair.Value);
2958   Если (!Plugin->bEnabled || (Plugin->GetDescriptor().bExplicitlyLoaded && Plugin->ExplicitlyLoadedLocalizationDataMountedRefCount == 0) || Plugin->GetDescriptor().LocalizationTargets.Num() == 0)
2960     Переходит к следующей итерации — continue;
2963   Вызывает PluginLocalizationUtils::GetLocalizationPathsForPlugin(*Plugin, OutLocResPaths)
```

<a id="sym-1512318"></a>

## FPluginManager::SetRegisterMountPointDelegate

Source/Runtime/Projects/Private/PluginManager.cpp, строка 2967 · function

```
void FPluginManager::SetRegisterMountPointDelegate(const FRegisterMountPointDelegate & Delegate)
```

Выполняет присваивание RegisterMountPointDelegate из Delegate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2967–2970

```
2969 Записывает в RegisterMountPointDelegate значение Delegate
```

<a id="sym-1512319"></a>

## FPluginManager::SetUnRegisterMountPointDelegate

Source/Runtime/Projects/Private/PluginManager.cpp, строка 2972 · function

```
void FPluginManager::SetUnRegisterMountPointDelegate(const FRegisterMountPointDelegate & Delegate)
```

Выполняет присваивание UnRegisterMountPointDelegate из Delegate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2972–2975

```
2974 Записывает в UnRegisterMountPointDelegate значение Delegate
```

<a id="sym-1512320"></a>

## FPluginManager::AreRequiredPluginsAvailable

Source/Runtime/Projects/Private/PluginManager.cpp, строка 2977 · function

```
bool FPluginManager::AreRequiredPluginsAvailable()
```

Возвращает результат ConfigureEnabledPlugins без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2977–2980

```
2979 Возвращает ConfigureEnabledPlugins()
```

<a id="sym-1512321"></a>

## FPluginManager::CheckModuleCompatibility

Source/Runtime/Projects/Private/PluginManager.cpp, строка 2983 · function

```
bool FPluginManager::CheckModuleCompatibility(TArray<FString> & OutIncompatibleModules,TArray<FString> & OutIncompatibleEngineModules)
```

AST · строки 2983–3007

```
2985 Если (!ConfigureEnabledPlugins())
2987   Возвращает false
2990 Объявляет — bool bResult = true;
2991 Перебор — for(const FDiscoveredPluginMap::ElementType& PluginPair : AllPlugins)
2993   Объявляет — const TSharedRef< FPlugin > &Plugin = DiscoveredPluginMapUtils::ResolvePluginFromMapVal(PluginPair.Value);
2995   Объявляет — TArray<FString> IncompatibleModules;
2996   Если (Plugin->bEnabled && !FModuleDescriptor::CheckModuleCompatibility(Plugin->Descriptor.Modules, IncompatibleModules))
2998     Вызывает OutIncompatibleModules.Append(IncompatibleModules)
2999     Если (Plugin->GetLoadedFrom() == EPluginLoadedFrom::Engine)
3001       Вызывает OutIncompatibleEngineModules.Append(IncompatibleModules)
3003     Записывает в bResult значение false
3006 Возвращает bResult
```

<a id="sym-1512322"></a>

## IPluginManager::Get

Source/Runtime/Projects/Private/PluginManager.cpp, строка 3010 · function

```
IPluginManager & IPluginManager::Get()
```

Границы Ctags · строки 3010–3015

```
3013 Объявляет — static FPluginManager PluginManager;
3014 Возвращает PluginManager
```

<a id="sym-1512323"></a>

## FPluginManager::FindPlugin

Source/Runtime/Projects/Private/PluginManager.cpp, строка 3017 · function

```
TSharedPtr<IPlugin> FPluginManager::FindPlugin(const FStringView Name)
```

AST · строки 3017–3029

```
3019 Объявляет — const uint32 NameHash = GetTypeHash(Name);
3020 Объявляет — const TSharedRef<FPlugin>* Instance = DiscoveredPluginMapUtils::FindPluginInMap_ByHash(AllPlugins, NameHash, Name);
3021 Если (Instance == nullptr)
3023   Возвращает TSharedPtr<IPlugin>()
3025 Иначе
3027   Возвращает TSharedPtr<IPlugin>(*Instance)
```

<a id="sym-1512324"></a>

## FPluginManager::FindPluginFromPath

Source/Runtime/Projects/Private/PluginManager.cpp, строка 3031 · function

```
TSharedPtr<IPlugin> FPluginManager::FindPluginFromPath(const FString & PluginPath)
```

AST · строки 3031–3048

```
3033 Объявляет — FString PluginName = PluginPath;
3034 Вызывает FPaths::NormalizeFilename(PluginName)
3036 Если (PluginName.StartsWith(TEXT("/"), ESearchCase::CaseSensitive))
3038   Вызывает PluginName.RightChopInline(1)
3041 Объявляет — int32 FoundIndex = INDEX_NONE;
3042 Если (PluginName.FindChar(TEXT('/'), FoundIndex))
3044   Вызывает PluginName.LeftInline(FoundIndex)
3047 Возвращает FindPlugin(PluginName)
```

<a id="sym-1512325"></a>

## FPluginManager::FindPluginsUnderDirectory

Source/Runtime/Projects/Private/PluginManager.cpp, строка 3050 · function

```
void FPluginManager::FindPluginsUnderDirectory(const FString & Directory,TArray<FString> & OutPluginFilePaths)
```

AST · строки 3050–3053

```
3052 Возвращает FindPluginsInDirectory(Directory, OutPluginFilePaths, FPlatformFileManager::Get().GetPlatformFile())
```

<a id="sym-1512326"></a>

## FPluginManager::FindPluginFromDescriptor

Source/Runtime/Projects/Private/PluginManager.cpp, строка 3055 · function

```
TSharedPtr<IPlugin> FPluginManager::FindPluginFromDescriptor(const FPluginReferenceDescriptor & PluginDesc)
```

AST · строки 3055–3066

```
3057 Объявляет — const TSharedRef<FPlugin>* Instance = DiscoveredPluginMapUtils::FindPluginInMap_FromDescriptor(AllPlugins, PluginDesc);
3058 Если (Instance == nullptr)
3060   Возвращает TSharedPtr<IPlugin>()
3062 Иначе
3064   Возвращает TSharedPtr<IPlugin>(*Instance)
```

<a id="sym-1512327"></a>

## FPluginManager::FindEnabledPlugin

Source/Runtime/Projects/Private/PluginManager.cpp, строка 3068 · function

```
TSharedPtr<IPlugin> FPluginManager::FindEnabledPlugin(const FStringView Name)
```

AST · строки 3068–3079

```
3070 Объявляет — const TSharedPtr<IPlugin> Plugin = FindPlugin(Name);
3071 Если (Plugin.IsValid() && Plugin->IsEnabled())
3073   Возвращает Plugin
3075 Иначе
3077   Возвращает TSharedPtr<IPlugin>()
```

<a id="sym-1512328"></a>

## FPluginManager::FindEnabledPluginFromPath

Source/Runtime/Projects/Private/PluginManager.cpp, строка 3081 · function

```
TSharedPtr<IPlugin> FPluginManager::FindEnabledPluginFromPath(const FString & PluginPath)
```

AST · строки 3081–3092

```
3083 Объявляет — const TSharedPtr<IPlugin> Plugin = FindPluginFromPath(PluginPath);
3084 Если (Plugin.IsValid() && Plugin->IsEnabled())
3086   Возвращает Plugin
3088 Иначе
3090   Возвращает TSharedPtr<IPlugin>()
```

<a id="sym-1512329"></a>

## FPluginManager::FindEnabledPluginFromDescriptor

Source/Runtime/Projects/Private/PluginManager.cpp, строка 3094 · function

```
TSharedPtr<IPlugin> FPluginManager::FindEnabledPluginFromDescriptor(const FPluginReferenceDescriptor & PluginDesc)
```

AST · строки 3094–3105

```
3096 Объявляет — const TSharedPtr<IPlugin> Plugin = FindPluginFromDescriptor(PluginDesc);
3097 Если (Plugin.IsValid() && Plugin->IsEnabled())
3099   Возвращает Plugin
3101 Иначе
3103   Возвращает TSharedPtr<IPlugin>()
```

<a id="sym-1512330"></a>

## FPluginManager::CanEnablePluginInCurrentTarget

Source/Runtime/Projects/Private/PluginManager.cpp, строка 3107 · function

```
bool FPluginManager::CanEnablePluginInCurrentTarget(const FStringView Name)
```

AST · строки 3107–3115

```
3109 Если (ConfigureEnabledPlugins())
3111   Объявляет — const uint32 NameHash = GetTypeHash(Name);
3112   Возвращает PluginsEnabledForTarget.ContainsByHash(NameHash, Name)
3114 Возвращает false
```

<a id="sym-1512331"></a>

## FPluginManager::GetEnabledPlugins

Source/Runtime/Projects/Private/PluginManager.cpp, строка 3117 · function

```
TArray<TSharedRef<IPlugin>> FPluginManager::GetEnabledPlugins()
```

AST · строки 3117–3130

```
3119 Объявляет — TArray<TSharedRef<IPlugin>> Plugins;
3120 Вызывает Plugins.Reserve(AllPlugins.Num())
3121 Перебор — for(FDiscoveredPluginMap::ElementType& PluginPair : AllPlugins)
3123   Объявляет — TSharedRef<FPlugin>& PossiblePlugin = DiscoveredPluginMapUtils::ResolvePluginFromMapVal(PluginPair.Value);
3124   Если (PossiblePlugin->bEnabled)
3126     Вызывает Plugins.Add(PossiblePlugin)
3129 Возвращает Plugins
```

<a id="sym-1512332"></a>

## FPluginManager::GetEnabledPluginsWithContent

Source/Runtime/Projects/Private/PluginManager.cpp, строка 3132 · function

```
TArray<TSharedRef<IPlugin>> FPluginManager::GetEnabledPluginsWithContent() const
```

AST · строки 3132–3146

```
3134 Объявляет — TArray<TSharedRef<IPlugin>> Plugins;
3135 Вызывает Plugins.Reserve(AllPlugins.Num())
3136 Перебор — for (const FDiscoveredPluginMap::ElementType& PluginPair : AllPlugins)
3138   Объявляет — const TSharedRef<FPlugin>& PluginRef = DiscoveredPluginMapUtils::ResolvePluginFromMapVal(PluginPair.Value);
3139   Объявляет — const FPlugin& Plugin = *PluginRef;
3140   Если (Plugin.IsEnabled() && Plugin.CanContainContent())
3142     Вызывает Plugins.Add(PluginRef)
3145 Возвращает Plugins
```

<a id="sym-1512333"></a>

## FPluginManager::GetEnabledPluginsWithVerse

Source/Runtime/Projects/Private/PluginManager.cpp, строка 3148 · function

```
TArray<TSharedRef<IPlugin>> FPluginManager::GetEnabledPluginsWithVerse() const
```

AST · строки 3148–3162

```
3150 Объявляет — TArray<TSharedRef<IPlugin>> Plugins;
3151 Вызывает Plugins.Reserve(AllPlugins.Num())
3152 Перебор — for (const FDiscoveredPluginMap::ElementType& PluginPair : AllPlugins)
3154   Объявляет — const TSharedRef<FPlugin>& PluginRef = DiscoveredPluginMapUtils::ResolvePluginFromMapVal(PluginPair.Value);
3155   Объявляет — const FPlugin& Plugin = *PluginRef;
3156   Если (Plugin.IsEnabled() && (Plugin.CanContainVerse() || (Plugin.CanContainContent() && Plugin.GetDescriptor().bEnableVerseAssetReflection)) && Plugin.IsMounted())
3158     Вызывает Plugins.Add(PluginRef)
3161 Возвращает Plugins
```

<a id="sym-1512334"></a>

## FPluginManager::GetEnabledPluginsWithContentOrVerse

Source/Runtime/Projects/Private/PluginManager.cpp, строка 3164 · function

```
TArray<TSharedRef<IPlugin>> FPluginManager::GetEnabledPluginsWithContentOrVerse() const
```

AST · строки 3164–3178

```
3166 Объявляет — TArray<TSharedRef<IPlugin>> Plugins;
3167 Вызывает Plugins.Reserve(AllPlugins.Num())
3168 Перебор — for (const FDiscoveredPluginMap::ElementType& PluginPair : AllPlugins)
3170   Объявляет — const TSharedRef<FPlugin>& PluginRef = DiscoveredPluginMapUtils::ResolvePluginFromMapVal(PluginPair.Value);
3171   Объявляет — const FPlugin& Plugin = *PluginRef;
3172   Если (Plugin.IsEnabled() && (Plugin.CanContainContent() || Plugin.CanContainVerse()))
3174     Вызывает Plugins.Add(PluginRef)
3177 Возвращает Plugins
```

<a id="sym-1512335"></a>

## FPluginManager::GetDiscoveredPlugins

Source/Runtime/Projects/Private/PluginManager.cpp, строка 3180 · function

```
TArray<TSharedRef<IPlugin>> FPluginManager::GetDiscoveredPlugins()
```

AST · строки 3180–3191

```
3182 Объявляет — TArray<TSharedRef<IPlugin>> Plugins;
3183 Вызывает Plugins.Reserve(AllPlugins.Num())
3185 Перебор — for (FDiscoveredPluginMap::ElementType& PluginPair : AllPlugins)
3187   Вызывает Plugins.Add(DiscoveredPluginMapUtils::ResolvePluginFromMapVal(PluginPair.Value))
3190 Возвращает Plugins
```

<a id="sym-1512336"></a>

## FPluginManager::GetPluginsEnabledAtStartup

Source/Runtime/Projects/Private/PluginManager.cpp, строка 3193 · function

```
const TSet<FString> & FPluginManager::GetPluginsEnabledAtStartup() const
```

Границы Ctags · строки 3193–3197

```
3195 Вызывает ensureMsgf(!PluginsEnabledAtStartup.IsEmpty(), TEXT("ConfigureEnabledPlugins hasn't been called yet."))
3196 Возвращает PluginsEnabledAtStartup
```

<a id="sym-1512337"></a>

## FPluginManager::GetBuiltInPluginNames

Source/Runtime/Projects/Private/PluginManager.cpp, строка 3200 · function

```
const TSet<FString> & FPluginManager::GetBuiltInPluginNames() const
```

Границы Ctags · строки 3200–3204

```
3202 Вызывает ensure(!BuiltInPluginNames.IsEmpty())
3203 Возвращает BuiltInPluginNames
```

<a id="sym-1512338"></a>

## FPluginManager::GetModuleOwnerPlugin

Source/Runtime/Projects/Private/PluginManager.cpp, строка 3206 · function

```
TSharedPtr<IPlugin> FPluginManager::GetModuleOwnerPlugin(FName ModuleName) const
```

AST · строки 3206–3213

```
3208 Если (const TSharedRef<IPlugin>* Plugin = ModuleNameToPluginMap.Find(ModuleName))
3210   Возвращает *Plugin
3212 Возвращает TSharedPtr<IPlugin>()
```

<a id="sym-1512339"></a>

## FPluginManager::AddPluginSearchPath

Source/Runtime/Projects/Private/PluginManager.cpp, строка 3216 · function

```
bool FPluginManager::AddPluginSearchPath(const FString & ExtraDiscoveryPath,bool bRefresh)
```

AST · строки 3216–3230

```
3218 Объявляет — const FString FullPath = FPaths::ConvertRelativePathToFull(ExtraDiscoveryPath);
3220 Объявляет — bool bAlreadyExists = false;
3221 Вызывает ExternalPluginSources.Add(FExternalPluginPath{ FullPath, EPluginExternalSource::Other })
3222 Вызывает PluginDiscoveryPaths.Add(FullPath, &bAlreadyExists)
3224 Если (bRefresh)
3226   Вызывает RefreshPluginsList()
3229 Возвращает !bAlreadyExists
```

<a id="sym-1512340"></a>

## FPluginManager::RemovePluginSearchPath

Source/Runtime/Projects/Private/PluginManager.cpp, строка 3232 · function

```
bool FPluginManager::RemovePluginSearchPath(const FString & PathToRemove,bool bRefresh)
```

AST · строки 3232–3247

```
3234 Объявляет — const FString FullPath = FPaths::ConvertRelativePathToFull(PathToRemove);
3236 Объявляет — const bool bPathWasPresent = PluginDiscoveryPaths.Contains(FullPath);
3238 Вызывает ExternalPluginSources.Remove(FExternalPluginPath{ FullPath, EPluginExternalSource::Other })
3239 Вызывает PluginDiscoveryPaths.Remove(FullPath)
3241 Если (bRefresh)
3243   Вызывает RefreshPluginsList()
3246 Возвращает bPathWasPresent
```

<a id="sym-1512341"></a>

## FPluginManager::GetAdditionalPluginSearchPaths

Source/Runtime/Projects/Private/PluginManager.cpp, строка 3249 · function

```
const TSet<FString> & FPluginManager::GetAdditionalPluginSearchPaths() const
```

Границы Ctags · строки 3249–3252

```
3251 Возвращает PluginDiscoveryPaths
```

<a id="sym-1512342"></a>

## FPluginManager::GetExternalPluginSources

Source/Runtime/Projects/Private/PluginManager.cpp, строка 3254 · function

```
void FPluginManager::GetExternalPluginSources(TSet<FExternalPluginPath> & OutPluginSources) const
```

AST · строки 3254–3262

```
3256 Вызывает OutPluginSources.Append(ExternalPluginSources)
3258 Перебор — for (const FString& ProjectPath : IProjectManager::Get().GetAdditionalPluginDirectories())
3260   Вызывает OutPluginSources.Add(FExternalPluginPath{ ProjectPath, EPluginExternalSource::ProjectDescriptor })
```

<a id="sym-1512343"></a>

## FPluginManager::GetPluginsWithPakFile

Source/Runtime/Projects/Private/PluginManager.cpp, строка 3264 · function

```
TArray<TSharedRef<IPlugin>> FPluginManager::GetPluginsWithPakFile() const
```

AST · строки 3264–3267

```
3266 Возвращает PluginsWithPakFile
```

<a id="sym-1512344"></a>

## FPluginManager::OnNewPluginCreated

Source/Runtime/Projects/Private/PluginManager.cpp, строка 3269 · function

```
IPluginManager::FNewPluginMountedEvent & FPluginManager::OnNewPluginCreated()
```

Границы Ctags · строки 3269–3272

```
3271 Возвращает NewPluginCreatedEvent
```

<a id="sym-1512345"></a>

## FPluginManager::OnNewPluginMounted

Source/Runtime/Projects/Private/PluginManager.cpp, строка 3274 · function

```
IPluginManager::FNewPluginMountedEvent & FPluginManager::OnNewPluginMounted()
```

Границы Ctags · строки 3274–3277

```
3276 Возвращает NewPluginMountedEvent
```

<a id="sym-1512346"></a>

## FPluginManager::OnNewPluginContentMounted

Source/Runtime/Projects/Private/PluginManager.cpp, строка 3279 · function

```
IPluginManager::FNewPluginMountedEvent & FPluginManager::OnNewPluginContentMounted()
```

Границы Ctags · строки 3279–3282

```
3281 Возвращает NewPluginContentMountedEvent
```

<a id="sym-1512347"></a>

## FPluginManager::OnPluginEdited

Source/Runtime/Projects/Private/PluginManager.cpp, строка 3284 · function

```
IPluginManager::FNewPluginMountedEvent & FPluginManager::OnPluginEdited()
```

Границы Ctags · строки 3284–3287

```
3286 Возвращает PluginEditedEvent
```

<a id="sym-1512348"></a>

## FPluginManager::OnPluginUnmounted

Source/Runtime/Projects/Private/PluginManager.cpp, строка 3289 · function

```
IPluginManager::FNewPluginMountedEvent & FPluginManager::OnPluginUnmounted()
```

Границы Ctags · строки 3289–3292

```
3291 Возвращает PluginUnmountedEvent
```

<a id="sym-1512349"></a>

## FPluginManager::MountNewlyCreatedPlugin

Source/Runtime/Projects/Private/PluginManager.cpp, строка 3294 · function

```
void FPluginManager::MountNewlyCreatedPlugin(const FString & PluginName)
```

AST · строки 3294–3307

```
3296 Объявляет — TSharedPtr<FPlugin> Plugin = FindPluginInstance(PluginName);
3297 Если (Plugin.IsValid())
3299   Вызывает MountPluginFromExternalSource(Plugin.ToSharedRef())
3302   Если (NewPluginCreatedEvent.IsBound())
3304     Вызывает NewPluginCreatedEvent.Broadcast(*Plugin)
```

<a id="sym-1512350"></a>

## FPluginManager::MountExplicitlyLoadedPlugin

Source/Runtime/Projects/Private/PluginManager.cpp, строка 3309 · function

```
bool FPluginManager::MountExplicitlyLoadedPlugin(const FString & PluginName,ELoadingPhase::Type MaxLoadingPhase)
```

AST · строки 3309–3321

```
3311 Объявляет — bool bSuccess = false;
3313 Объявляет — TSharedPtr<FPlugin> Plugin = FindPluginInstance(PluginName);
3314 Если (Plugin.IsValid() && Plugin->Descriptor.bExplicitlyLoaded)
3316   Вызывает MountPluginFromExternalSource(Plugin.ToSharedRef(), MaxLoadingPhase)
3317   Записывает в bSuccess значение true
3320 Возвращает bSuccess
```

<a id="sym-1512351"></a>

## FPluginManager::MountExplicitlyLoadedPlugin_FromFileName

Source/Runtime/Projects/Private/PluginManager.cpp, строка 3323 · function

```
bool FPluginManager::MountExplicitlyLoadedPlugin_FromFileName(const FString & PluginFileName)
```

AST · строки 3323–3327

```
3325 Объявляет — TSharedRef<FPlugin>* DescribedPlugin = DiscoveredPluginMapUtils::FindPluginInMap_FromFileName(AllPlugins, PluginFileName);
3326 Возвращает TryMountExplicitlyLoadedPluginVersion(DescribedPlugin)
```

<a id="sym-1512352"></a>

## FPluginManager::MountExplicitlyLoadedPlugin_FromDescriptor

Source/Runtime/Projects/Private/PluginManager.cpp, строка 3329 · function

```
bool FPluginManager::MountExplicitlyLoadedPlugin_FromDescriptor(const FPluginReferenceDescriptor & PluginDescriptor)
```

AST · строки 3329–3333

```
3331 Объявляет — TSharedRef<FPlugin>* DescribedPlugin = DiscoveredPluginMapUtils::FindPluginInMap_FromDescriptor(AllPlugins, PluginDescriptor);
3332 Возвращает TryMountExplicitlyLoadedPluginVersion(DescribedPlugin)
```

<a id="sym-1512353"></a>

## FPluginManager::MountExplicitlyLoadedPluginLocalizationData

Source/Runtime/Projects/Private/PluginManager.cpp, строка 3335 · function

```
bool FPluginManager::MountExplicitlyLoadedPluginLocalizationData(const FString & PluginName,TUniqueFunction<void (bool bLoadedLocalization,const FString & PluginName)> && Notification)
```

AST · строки 3335–3403

```
3337 Объявляет — TSharedPtr<FPlugin> Plugin = FindPluginInstance(PluginName);
3339 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MountExplicitlyLoadedPluginLocalizationData)
3340 Если (!Plugin.IsValid() || !Plugin->bIsMounted)
3343   Вызывает UE_LOGF(LogPluginManager, Error, "Cannot mount plugin localization for '%ls' as the plugin is unknown or not mounted. Did you forget to call MountExplicitlyLoadedPlugin?", *PluginName)
3344   Если (Notification)
3346     Вызывает Notification(false, PluginName)
3348   Возвращает false
3351 Если (!Plugin->Descriptor.bExplicitlyLoaded)
3354   Вызывает UE_LOGF(LogPluginManager, Warning, "Cannot mount plugin localization for '%ls' as the plugin isn't explicitly loaded.", *PluginName)
3355   Если (Notification)
3357     Вызывает Notification(false, PluginName)
3359   Возвращает false
3362 Если (Plugin->ExplicitlyLoadedLocalizationDataMountedRefCount > 0)
3365   Вызывает UE_LOGF(LogPluginManager, Verbose, "Ignoring request to mount plugin localization for '%ls' as it was already referenced (ref-count: %d -> %d).", *PluginName, Plugin->ExplicitlyLoadedLocalizationDataMountedRefCount, Plugin->ExplicitlyLoadedLocalizationDataMountedRefCount + 1)
3366   Операция — ++Plugin->ExplicitlyLoadedLocalizationDataMountedRefCount
3367   Если (Notification)
3369     Вызывает Notification(false, PluginName)
3371   Возвращает false
3374 Если (Plugin->Descriptor.LocalizationTargets.Num() == 0)
3377   Вызывает UE_LOGF(LogPluginManager, Verbose, "Ignoring request to mount plugin localization for '%ls' as the plugin has no localization targets defined.", *PluginName)
3378   Если (Notification)
3380     Вызывает Notification(false, PluginName)
3382   Возвращает false
3385 Вызывает UE_LOGF(LogPluginManager, Log, "Mounting plugin localization for '%ls'...", *PluginName)
3386 Записывает в Plugin->ExplicitlyLoadedLocalizationDataMountedRefCount значение 1
3389 Объявляет — TArray<FString> AdditionalLocResPaths;
3390 Вызывает PluginLocalizationUtils::GetLocalizationPathsForPlugin(*Plugin, AdditionalLocResPaths)
3391 Если (Notification)
3393   Вызывает FTextLocalizationManager::Get().HandleLocalizationTargetsMounted(AdditionalLocResPaths, [PluginName, Notification = MoveTemp(Notification)]() { Notification(true, PluginName); })
3398 Иначе
3400   Вызывает FTextLocalizationManager::Get().HandleLocalizationTargetsMounted(AdditionalLocResPaths)
3402 Возвращает true
```

<a id="sym-1512354"></a>

## FPluginManager::MountExplicitlyLoadedPluginLocalizationData::__anon5f4bf1b61302

Source/Runtime/Projects/Private/PluginManager.cpp, строка 3394 · function

```
FPluginManager::MountExplicitlyLoadedPluginLocalizationData::__anon5f4bf1b61302()
```

Лямбда AST · строки 3394–3396

```
3393 Захват лямбды — [PluginName, Notification = MoveTemp(Notification)]
3395 Вызывает Notification(true, PluginName)
```

<a id="sym-1512355"></a>

## FPluginManager::UnmountExplicitlyLoadedPluginLocalizationData

Source/Runtime/Projects/Private/PluginManager.cpp, строка 3405 · function

```
bool FPluginManager::UnmountExplicitlyLoadedPluginLocalizationData(const FString & PluginName,TUniqueFunction<void (bool bUnloadedLocalization,const FString & PluginName)> && Notification)
```

AST · строки 3405–3495

```
3407 Объявляет — TSharedPtr<FPlugin> Plugin = FindPluginInstance(PluginName);
3409 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UnmountExplicitlyLoadedPluginLocalizationData)
3410 Если (!Plugin.IsValid() || !Plugin->bIsMounted)
3413   Вызывает UE_LOGF(LogPluginManager, Error, "Cannot unmount plugin localization for '%ls' as the plugin is unknown or not mounted. Did you forget to call MountExplicitlyLoadedPlugin?", *PluginName)
3414   Если (Notification)
3416     Вызывает Notification(false, PluginName)
3418   Возвращает false
3421 Если (!Plugin->Descriptor.bExplicitlyLoaded)
3424   Вызывает UE_LOGF(LogPluginManager, Warning, "Cannot unmount plugin localization for '%ls' as the plugin isn't explicitly loaded.", *PluginName)
3425   Если (Notification)
3427     Вызывает Notification(false, PluginName)
3429   Возвращает false
3432 Если (Plugin->ExplicitlyLoadedLocalizationDataMountedRefCount > 1)
3435   Вызывает UE_LOGF(LogPluginManager, Verbose, "Ignoring request to unmount plugin localization for '%ls' as it is still referenced (ref-count: %d -> %d).", *PluginName, Plugin->ExplicitlyLoadedLocalizationDataMountedRefCount, Plugin->ExplicitlyLoadedLocalizationDataMountedRefCount - 1)
3436   Операция — --Plugin->ExplicitlyLoadedLocalizationDataMountedRefCount
3437   Если (Notification)
3439     Вызывает Notification(false, PluginName)
3441   Возвращает false
3444 Если (Plugin->ExplicitlyLoadedLocalizationDataMountedRefCount == 0)
3447   Вызывает UE_LOGF(LogPluginManager, Verbose, "Ignoring request to unmount plugin localization for '%ls' as the localization data was not mounted.", *PluginName)
3448   Если (Notification)
3450     Вызывает Notification(false, PluginName)
3452   Возвращает false
3455 Если (Plugin->Descriptor.LocalizationTargets.Num() == 0)
3458   Вызывает UE_LOGF(LogPluginManager, Verbose, "Ignoring request to unmount plugin localization for '%ls' as the plugin has no localization targets defined.", *PluginName)
3459   Если (Notification)
3461     Вызывает Notification(false, PluginName)
3463   Возвращает false
3466 Если (IsEngineExitRequested())
3469   Вызывает UE_LOGF(LogPluginManager, Verbose, "Ignoring request to unmount plugin localization for '%ls' as the engine is exiting.", *PluginName)
3470   Если (Notification)
3472     Вызывает Notification(false, PluginName)
3474   Возвращает false
3477 Вызывает UE_LOGF(LogPluginManager, Log, "Unmounting plugin localization for '%ls'...", *PluginName)
3478 Записывает в Plugin->ExplicitlyLoadedLocalizationDataMountedRefCount значение 0
3481 Объявляет — TArray<FString> AdditionalLocResPaths;
3482 Вызывает PluginLocalizationUtils::GetLocalizationPathsForPlugin(*Plugin, AdditionalLocResPaths)
3483 Если (Notification)
3485   Вызывает FTextLocalizationManager::Get().HandleLocalizationTargetsUnmounted(AdditionalLocResPaths, [PluginName, Notification = MoveTemp(Notification)]() { Notification(true, PluginName); })
3490 Иначе
3492   Вызывает FTextLocalizationManager::Get().HandleLocalizationTargetsUnmounted(AdditionalLocResPaths)
3494 Возвращает true
```

<a id="sym-1512356"></a>

## FPluginManager::UnmountExplicitlyLoadedPluginLocalizationData::__anon5f4bf1b61402

Source/Runtime/Projects/Private/PluginManager.cpp, строка 3486 · function

```
FPluginManager::UnmountExplicitlyLoadedPluginLocalizationData::__anon5f4bf1b61402()
```

Лямбда AST · строки 3486–3488

```
3485 Захват лямбды — [PluginName, Notification = MoveTemp(Notification)]
3487 Вызывает Notification(true, PluginName)
```

<a id="sym-1512357"></a>

## FPluginManager::TryMountExplicitlyLoadedPluginVersion

Source/Runtime/Projects/Private/PluginManager.cpp, строка 3497 · function

```
bool FPluginManager::TryMountExplicitlyLoadedPluginVersion(TSharedRef<FPlugin> * AllPlugins_PluginPtr)
```

AST · строки 3497–3528

```
3499 Объявляет — bool bSuccess = false;
3501 Если (AllPlugins_PluginPtr && (*AllPlugins_PluginPtr)->Descriptor.bExplicitlyLoaded)
3503   Объявляет — TSharedPtr<FPlugin> CurrentPriorityPlugin = FindPluginInstance((*AllPlugins_PluginPtr)->GetName());
3504   Если (ensure(CurrentPriorityPlugin.IsValid()) && CurrentPriorityPlugin != *AllPlugins_PluginPtr && CurrentPriorityPlugin->IsMounted())
3506     Вызывает UE_LOGF(LogPluginManager, Error, "Cannot mount plugin '%ls' with another version (%ls) already mounted.", *(*AllPlugins_PluginPtr)->FileName, *CurrentPriorityPlugin->FileName)
3508   Иначе
3510     Ветка препроцессора — #if WITH_EDITOR
3511       Вызывает RemoveFromModuleNameToPluginMap(CurrentPriorityPlugin.ToSharedRef())
3512       Вызывает AddToModuleNameToPluginMap(*AllPlugins_PluginPtr)
3517     Записывает в AllPlugins_PluginPtr значение DiscoveredPluginMapUtils::PromotePluginToOfferedVersion(AllPlugins, AllPlugins_PluginPtr)
3518     Если (ensure(AllPlugins_PluginPtr))
3520       Вызывает MountPluginFromExternalSource(*AllPlugins_PluginPtr)
3522       Записывает в bSuccess значение true
3527 Возвращает bSuccess
```

<a id="sym-1512358"></a>

## FPluginManager::MountPluginFromExternalSource

Source/Runtime/Projects/Private/PluginManager.cpp, строка 3530 · function

```
void FPluginManager::MountPluginFromExternalSource(const TSharedRef<FPlugin> & Plugin,ELoadingPhase::Type MaxLoadingPhase)
```

AST · строки 3530–3615

```
3532 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(MountPluginFromExternalSource)
3533 Если (GWarn)
3535   Вызывает GWarn->BeginSlowTask(FText::Format(LOCTEXT("MountingPluginFiles", "Mounting plugin {0}..."), FText::FromString(Plugin->GetFriendlyName())), /*ShowProgressDialog*/ true, /*bShowCancelButton*/ false)
3539 Записывает в Plugin->bEnabled значение true
3540 Вызывает PluginsEnabledForTarget.Add(Plugin->GetName())
3542 Вызывает UE::PluginManager::Private::CheckForDeprecatedPlugin(*Plugin)
3545 Объявляет — const bool bHasContentOrVerse = (Plugin->CanContainContent() || Plugin->CanContainVerse()) && ensure(RegisterMountPointDelegate.IsBound());
3546 Если (bHasContentOrVerse)
3548   Если (UE::PluginManager::Private::CoreUObjectPluginHandler)
3550     Вызывает UE::PluginManager::Private::CoreUObjectPluginHandler->OnPluginLoad(*Plugin)
3553   Если (NewPluginMountedEvent.IsBound())
3555     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("OnNewPluginMounted")
3556     Вызывает NewPluginMountedEvent.Broadcast(*Plugin)
3559   Объявляет — FString ContentDir = Plugin->GetContentDir();
3561   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("RegisterMountPoint")
3562   Вызывает RegisterMountPointDelegate.Execute(Plugin->GetMountedAssetPath(), ContentDir)
3566   Если (Plugin->CanContainContent())
3568     Если (FConfigFile* EngineConfigFile = GConfig->Find(GEngineIni))
3570       Вызывает EngineConfigFile->AddUniqueToSection(TEXT("Core.System"), "Paths", MoveTemp(ContentDir))
3576 Если (!Plugin->Descriptor.bExplicitlyLoaded && Plugin->Descriptor.LocalizationTargets.Num() > 0)
3578   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("Mount Localization Paths")
3579   Объявляет — TArray<FString> AdditionalLocResPaths;
3580   Вызывает PluginLocalizationUtils::GetLocalizationPathsForPlugin(*Plugin, AdditionalLocResPaths)
3581   Вызывает FTextLocalizationManager::Get().HandleLocalizationTargetsMounted(AdditionalLocResPaths)
3585 Если (Plugin->Descriptor.Modules.Num() > 0)
3587   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("Load Plugin Modules")
3589   Объявляет — const FString PluginBinariesPath = FPaths::Combine(*FPaths::GetPath(Plugin->FileName), TEXT("Binaries"), FPlatformProcess::GetBinariesSubdirectory());
3590   Вызывает FModuleManager::Get().AddBinariesDirectory(*PluginBinariesPath, Plugin->GetLoadedFrom() == EPluginLoadedFrom::Project)
3593   Цикл — for (ELoadingPhase::Type LoadingPhase = (ELoadingPhase::Type)0; LoadingPhase < MaxLoadingPhase; LoadingPhase = (ELoadingPhase::Type)(LoadingPhase + 1))
3595     Если (LoadingPhase != ELoadingPhase::None)
3597       Вызывает TryLoadModulesForPlugin(Plugin.Get(), LoadingPhase)
3602 Вызывает Plugin->SetIsMounted(true)
3605 Если (bHasContentOrVerse && NewPluginContentMountedEvent.IsBound())
3607   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("OnNewPluginContentMounted")
3608   Вызывает NewPluginContentMountedEvent.Broadcast(*Plugin)
3611 Если (GWarn)
3613   Вызывает GWarn->EndSlowTask()
```

<a id="sym-1512359"></a>

## FPluginManager::GetPluginDependencies

Source/Runtime/Projects/Private/PluginManager.cpp, строка 3617 · function

```
bool FPluginManager::GetPluginDependencies(const FString & PluginName,TArray<FPluginReferenceDescriptor> & PluginDependencies)
```

AST · строки 3617–3626

```
3619 Объявляет — const TSharedPtr<FPlugin> Plugin = FindPluginInstance(PluginName);
3620 Если (Plugin.IsValid())
3622   Записывает в PluginDependencies значение Plugin->Descriptor.Plugins
3623   Возвращает true
3625 Возвращает false
```

<a id="sym-1512360"></a>

## FPluginManager::GetPluginDependencies_FromFileName

Source/Runtime/Projects/Private/PluginManager.cpp, строка 3628 · function

```
bool FPluginManager::GetPluginDependencies_FromFileName(const FString & PluginFileName,TArray<FPluginReferenceDescriptor> & PluginDependencies)
```

AST · строки 3628–3637

```
3630 Объявляет — const TSharedRef<FPlugin>* DescribedPlugin = DiscoveredPluginMapUtils::FindPluginInMap_FromFileName(AllPlugins, PluginFileName);
3631 Если (DescribedPlugin)
3633   Записывает в PluginDependencies значение (*DescribedPlugin)->Descriptor.Plugins
3634   Возвращает true
3636 Возвращает false
```

<a id="sym-1512361"></a>

## FPluginManager::GetPluginDependencies_FromDescriptor

Source/Runtime/Projects/Private/PluginManager.cpp, строка 3639 · function

```
bool FPluginManager::GetPluginDependencies_FromDescriptor(const FPluginReferenceDescriptor & PluginDescriptor,TArray<FPluginReferenceDescriptor> & PluginDependencies)
```

AST · строки 3639–3648

```
3641 Объявляет — const TSharedRef<FPlugin>* DescribedPlugin = DiscoveredPluginMapUtils::FindPluginInMap_FromDescriptor(AllPlugins, PluginDescriptor);
3642 Если (DescribedPlugin)
3644   Записывает в PluginDependencies значение (*DescribedPlugin)->Descriptor.Plugins
3645   Возвращает true
3647 Возвращает false
```

<a id="sym-1512362"></a>

## FPluginManager::UnmountExplicitlyLoadedPlugin

Source/Runtime/Projects/Private/PluginManager.cpp, строка 3650 · function

```
bool FPluginManager::UnmountExplicitlyLoadedPlugin(const FString & PluginName,FText * OutReason,bool bAllowUnloadCode)
```

AST · строки 3650–3739

```
3652 Объявляет — TSharedPtr<FPlugin> Plugin = FindPluginInstance(PluginName);
3653 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UnmountPluginFromExternalSource)
3654 Если (!Plugin.IsValid() || Plugin->bEnabled == false)
3657   Возвращает true
3660 Если (!Plugin->Descriptor.bExplicitlyLoaded)
3662   Если (OutReason)
3664     Записывает в *OutReason значение LOCTEXT("UnloadPluginNotExplicitlyLoaded", "Plugin was not explicitly loaded")
3666   Возвращает false
3671 Цикл — for (ELoadingPhase::Type LoadingPhase = (ELoadingPhase::Type)(ELoadingPhase::Max - 1); LoadingPhase >= (ELoadingPhase::Type)0; LoadingPhase = (ELoadingPhase::Type)(LoadingPhase - 1))
3675   Если (LoadingPhase != ELoadingPhase::None)
3677     Объявляет — constexpr bool bSkipUnload = true;
3678     Объявляет — FText FailureMessage;
3679     Если (!TryUnloadModulesForPlugin(*Plugin, LoadingPhase, &FailureMessage, bSkipUnload))
3681       Если (OutReason)
3683         Записывает в *OutReason значение MoveTemp(FailureMessage)
3685       Возвращает false
3691 Если (Plugin->ExplicitlyLoadedLocalizationDataMountedRefCount > 0 && Plugin->Descriptor.LocalizationTargets.Num() > 0 && !IsEngineExitRequested())
3693   Записывает в Plugin->ExplicitlyLoadedLocalizationDataMountedRefCount значение 0
3695   Объявляет — TArray<FString> AdditionalLocResPaths;
3696   Вызывает PluginLocalizationUtils::GetLocalizationPathsForPlugin(*Plugin, AdditionalLocResPaths)
3697   Вызывает FTextLocalizationManager::Get().HandleLocalizationTargetsUnmounted(AdditionalLocResPaths)
3700 Если ((Plugin->CanContainContent() || Plugin->CanContainVerse()) && ensure(UnRegisterMountPointDelegate.IsBound()))
3703   Если (Plugin->CanContainContent())
3705     Если (FConfigFile* EngineConfigFile = GConfig->Find(GEngineIni))
3707       Вызывает EngineConfigFile->RemoveFromSection(TEXT("Core.System"), "Paths", Plugin->GetContentDir())
3711   Если (PluginUnmountedEvent.IsBound())
3713     Вызывает PluginUnmountedEvent.Broadcast(*Plugin)
3716   Вызывает UnRegisterMountPointDelegate.Execute(Plugin->GetMountedAssetPath(), Plugin->GetContentDir())
3718   Если (UE::PluginManager::Private::CoreUObjectPluginHandler)
3720     Вызывает UE::PluginManager::Private::CoreUObjectPluginHandler->OnPluginUnload(*Plugin)
3725 Цикл — for (ELoadingPhase::Type LoadingPhase = (ELoadingPhase::Type)(ELoadingPhase::Max - 1); LoadingPhase >= (ELoadingPhase::Type)0; LoadingPhase = (ELoadingPhase::Type)(LoadingPhase - 1))
3729   Если (LoadingPhase != ELoadingPhase::None)
3731     Вызывает verify(TryUnloadModulesForPlugin(*Plugin, LoadingPhase, nullptr, false, bAllowUnloadCode))
3735 Вызывает Plugin->SetIsMounted(false)
3736 Записывает в Plugin->bEnabled значение false
3738 Возвращает true
```

<a id="sym-1512363"></a>

## FPluginManager::SuppressPluginUnloadGC

Source/Runtime/Projects/Private/PluginManager.cpp, строка 3741 · function

```
void FPluginManager::SuppressPluginUnloadGC()
```

AST · строки 3741–3747

```
3743 Если (UE::PluginManager::Private::CoreUObjectPluginHandler)
3745   Вызывает UE::PluginManager::Private::CoreUObjectPluginHandler->SuppressPluginUnloadGC()
```

<a id="sym-1512364"></a>

## FPluginManager::ResumePluginUnloadGC

Source/Runtime/Projects/Private/PluginManager.cpp, строка 3749 · function

```
void FPluginManager::ResumePluginUnloadGC()
```

AST · строки 3749–3755

```
3751 Если (UE::PluginManager::Private::CoreUObjectPluginHandler)
3753   Вызывает UE::PluginManager::Private::CoreUObjectPluginHandler->ResumePluginUnloadGC()
```

<a id="sym-1512365"></a>

## FPluginManager::PackageNameFromModuleName

Source/Runtime/Projects/Private/PluginManager.cpp, строка 3757 · function

```
FName FPluginManager::PackageNameFromModuleName(FName ModuleName)
```

AST · строки 3757–3775

```
3759 Объявляет — FName Result = ModuleName;
3760 Цикл — for (FDiscoveredPluginMap::TIterator Iter(AllPlugins); Iter; ++Iter)
3762   Объявляет — const TSharedRef<FPlugin>& Plugin = DiscoveredPluginMapUtils::ResolvePluginFromMapVal(Iter.Value());
3763   Объявляет — const TArray<FModuleDescriptor>& Modules = Plugin->Descriptor.Modules;
3764   Цикл — for (int Idx = 0; Idx < Modules.Num(); Idx++)
3766     Объявляет — const FModuleDescriptor& Descriptor = Modules[Idx];
3767     Если (Descriptor.Name == ModuleName)
3769       Вызывает UE_LOGF(LogPluginManager, Verbose, "Module %ls belongs to Plugin %ls and we assume that is the name of the package with the UObjects is /Script/%ls", *ModuleName.ToString(), *Plugin->Name, *Plugin->Name)
3770       Возвращает FName(*Plugin->Name)
3774 Возвращает Result
```

<a id="sym-1512366"></a>

## FPluginManager::EnumerateVersePathMountPoints

Source/Runtime/Projects/Private/PluginManager.cpp, строка 3777 · function

```
void FPluginManager::EnumerateVersePathMountPoints(const UE::Core::FVersePath & VersePath,TFunctionRef<bool (FStringView,FStringView)> Callback)
```

AST · строки 3777–3807

```
3780 Если (!VersePath.IsValid())
3782   Завершает вызов без значения
3785 Объявляет — const FStringView VersePathView = VersePath.AsStringView();
3787 Перебор — for (const TPair<FString, TArray<TSharedRef<FPlugin>>>& NamePluginPair : AllPlugins)
3789   Объявляет — const TSharedRef<FPlugin>& Plugin = DiscoveredPluginMapUtils::ResolvePluginFromMapVal(NamePluginPair.Value);
3791   Если (Plugin->IsMounted() && !Plugin->GetVersePath().IsEmpty())
3793     Объявляет — UE::Core::FVersePath PluginVersePath;
3794     Если (UE::Core::FVersePath::TryMake(PluginVersePath, Plugin->GetVersePath()))
3796       Объявляет — FStringView LeafPath;
3797       Если (PluginVersePath.IsBaseOf(VersePath, &LeafPath))
3799         Если (!Callback(Plugin->GetMountedAssetPath(), LeafPath))
3801           Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1512367"></a>

## FPluginManager::AddToModuleNameToPluginMap

Source/Runtime/Projects/Private/PluginManager.cpp, строка 3810 · function

```
void FPluginManager::AddToModuleNameToPluginMap(const TSharedRef<FPlugin> & Plugin)
```

AST · строки 3810–3829

```
3812 Если (!Plugin->Descriptor.bIsPluginExtension)
3814   Перебор — for (const FModuleDescriptor& Module : Plugin->Descriptor.Modules)
3816     Если (const TSharedRef<IPlugin>* FoundPlugin = ModuleNameToPluginMap.Find(Module.Name))
3818       Если (*FoundPlugin != Plugin)
3820         Вызывает UE_LOGF(LogPluginManager, Display, "Module %ls from plugin %ls is already associated with plugin %ls (maybe because the plugin should be using bIsPluginExtension)", *Module.Name.ToString(), *Plugin->GetName(), *(*FoundPlugin)->GetName())
3823     Иначе
3825       Вызывает ModuleNameToPluginMap.Add(Module.Name, Plugin)
```

<a id="sym-1512368"></a>

## FPluginManager::RemoveFromModuleNameToPluginMap

Source/Runtime/Projects/Private/PluginManager.cpp, строка 3831 · function

```
void FPluginManager::RemoveFromModuleNameToPluginMap(const TSharedRef<FPlugin> & Plugin)
```

AST · строки 3831–3844

```
3833 Если (!Plugin->Descriptor.bIsPluginExtension)
3835   Перебор — for (const FModuleDescriptor& Module : Plugin->Descriptor.Modules)
3837     Объявляет — TSharedRef<IPlugin> RemovedPlugin(Plugin);
3838     Если (ModuleNameToPluginMap.RemoveAndCopyValue(Module.Name, RemovedPlugin))
3840       Вызывает ensure(RemovedPlugin == Plugin)
```

<a id="sym-1512369"></a>

## FPluginManager::GetExplanationForUnavailablePackage

Source/Runtime/Projects/Private/PluginManager.cpp, строка 3847 · function

```
void FPluginManager::GetExplanationForUnavailablePackage(const FName & UnavailablePackageName,FStringBuilderBase & InOutExplanation)
```

AST · строки 3847–3870

```
3849 Объявляет — FString UnavailablePackageNameString = UnavailablePackageName.ToString();
3850 Объявляет — FPlugin* Plugin = static_cast<FPlugin*>(FindPluginFromPath(UnavailablePackageNameString).Get());
3852 Если (Plugin != nullptr)
3854   Если (!Plugin->IsMounted())
3856     Вызывает InOutExplanation.Appendf(TEXT("Skipped package %s was expected to be found in plugin %s, however that plugin is not mounted. [ExplicitlyLoaded = %s, Enabled = %s]."), *UnavailablePackageNameString, *Plugin->GetFriendlyName(), Plugin->GetDescriptor().bExplicitlyLoaded ? TEXT("TRUE") : TEXT("FALSE"), Plugin->IsEnabled() ? TEXT("TRUE") : TEXT("FALSE"))
3863 Иначе
3869 Вызывает GetExplanationForUnavailablePackageWithPluginInfoDelegate().Broadcast(UnavailablePackageNameString, Plugin, InOutExplanation)
```

<a id="sym-1512370"></a>

## FPluginManager::GetExplanationForUnavailablePackageWithPluginInfoDelegate

Source/Runtime/Projects/Private/PluginManager.cpp, строка 3872 · function

```
IPluginManager::FGetExplanationForUnavailablePackageWithPluginInfoDelegate & FPluginManager::GetExplanationForUnavailablePackageWithPluginInfoDelegate()
```

Границы Ctags · строки 3872–3876

```
3874 Объявляет — static FGetExplanationForUnavailablePackageWithPluginInfoDelegate Delegate;
3875 Возвращает Delegate
```

<a id="sym-1512371"></a>

## FPlugin::FPlugin

Source/Runtime/Projects/Private/PluginManager.h, строка 54 · prototype

```
FPlugin::FPlugin(const FString & FileName,const FPluginDescriptor & InDescriptor,EPluginType InType)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512237)

Комментарий исходника

```
FPlugin constructor
```

<a id="sym-1512372"></a>

## FPlugin::~FPlugin

Source/Runtime/Projects/Private/PluginManager.h, строка 59 · prototype

```
FPlugin::~FPlugin()
```

[Разбор связанной реализации](symbols-1513.md#sym-1512238)

Комментарий исходника

```
Destructor.
```

<a id="sym-1512373"></a>

## FPlugin::GetName

Source/Runtime/Projects/Private/PluginManager.h, строка 62 · function

```
const FString & FPlugin::GetName() const
```

Границы Ctags · строки 62–65

```
64 Возвращает Name
```

<a id="sym-1512374"></a>

## FPlugin::GetFriendlyName

Source/Runtime/Projects/Private/PluginManager.h, строка 67 · function

```
const FString & FPlugin::GetFriendlyName() const
```

Границы Ctags · строки 67–70

```
69 Возвращает GetDescriptor().FriendlyName.IsEmpty() ? GetName() : GetDescriptor().FriendlyName
```

<a id="sym-1512375"></a>

## FPlugin::GetDescriptorFileName

Source/Runtime/Projects/Private/PluginManager.h, строка 72 · function

```
const FString & FPlugin::GetDescriptorFileName() const
```

Границы Ctags · строки 72–75

```
74 Возвращает FileName
```

<a id="sym-1512376"></a>

## FPlugin::GetBaseDir

Source/Runtime/Projects/Private/PluginManager.h, строка 77 · prototype

```
FString FPlugin::GetBaseDir() const
```

[Разбор связанной реализации](symbols-1513.md#sym-1512239)

<a id="sym-1512377"></a>

## FPlugin::GetExtensionBaseDirs

Source/Runtime/Projects/Private/PluginManager.h, строка 78 · prototype

```
TArray<FString> FPlugin::GetExtensionBaseDirs() const
```

[Разбор связанной реализации](symbols-1513.md#sym-1512240)

<a id="sym-1512378"></a>

## FPlugin::GetContentDir

Source/Runtime/Projects/Private/PluginManager.h, строка 79 · prototype

```
FString FPlugin::GetContentDir() const
```

[Разбор связанной реализации](symbols-1513.md#sym-1512241)

<a id="sym-1512379"></a>

## FPlugin::GetMountedAssetPath

Source/Runtime/Projects/Private/PluginManager.h, строка 80 · prototype

```
FString FPlugin::GetMountedAssetPath() const
```

[Разбор связанной реализации](symbols-1513.md#sym-1512242)

<a id="sym-1512380"></a>

## FPlugin::IsEnabled

Source/Runtime/Projects/Private/PluginManager.h, строка 82 · function

```
bool FPlugin::IsEnabled() const
```

AST · строки 82–85

```
84 Возвращает bEnabled
```

<a id="sym-1512381"></a>

## FPlugin::IsEnabledByDefault

Source/Runtime/Projects/Private/PluginManager.h, строка 87 · prototype

```
bool FPlugin::IsEnabledByDefault(bool bAllowEnginePluginsEnabledByDefault) const
```

[Разбор связанной реализации](symbols-1513.md#sym-1512243)

<a id="sym-1512382"></a>

## FPlugin::IsMounted

Source/Runtime/Projects/Private/PluginManager.h, строка 89 · function

```
bool FPlugin::IsMounted() const
```

AST · строки 89–92

```
91 Возвращает bIsMounted
```

<a id="sym-1512383"></a>

## FPlugin::IsHidden

Source/Runtime/Projects/Private/PluginManager.h, строка 94 · function

```
bool FPlugin::IsHidden() const
```

AST · строки 94–97

```
96 Возвращает Descriptor.bIsHidden
```

<a id="sym-1512384"></a>

## FPlugin::CanContainContent

Source/Runtime/Projects/Private/PluginManager.h, строка 99 · function

```
bool FPlugin::CanContainContent() const
```

AST · строки 99–102

```
101 Возвращает Descriptor.bCanContainContent
```

<a id="sym-1512385"></a>

## FPlugin::CanContainVerse

Source/Runtime/Projects/Private/PluginManager.h, строка 104 · function

```
bool FPlugin::CanContainVerse() const
```

AST · строки 104–107

```
106 Возвращает Descriptor.bCanContainVerse
```

<a id="sym-1512386"></a>

## FPlugin::GetVersePath

Source/Runtime/Projects/Private/PluginManager.h, строка 109 · function

```
const FString & FPlugin::GetVersePath() const
```

Границы Ctags · строки 109–112

```
111 Возвращает Descriptor.VersePath
```

<a id="sym-1512387"></a>

## FPlugin::GetVerseVersion

Source/Runtime/Projects/Private/PluginManager.h, строка 114 · function

```
TOptional<uint32> FPlugin::GetVerseVersion() const
```

AST · строки 114–117

```
116 Возвращает Descriptor.VerseVersion
```

<a id="sym-1512388"></a>

## FPlugin::GetDeprecatedEngineVersion

Source/Runtime/Projects/Private/PluginManager.h, строка 119 · function

```
const FString & FPlugin::GetDeprecatedEngineVersion() const
```

Границы Ctags · строки 119–122

```
121 Возвращает Descriptor.DeprecatedEngineVersion
```

<a id="sym-1512389"></a>

## FPlugin::IsSceneGraphEnabled

Source/Runtime/Projects/Private/PluginManager.h, строка 124 · function

```
bool FPlugin::IsSceneGraphEnabled() const
```

AST · строки 124–127

```
126 Возвращает Descriptor.bEnableSceneGraph
```

<a id="sym-1512390"></a>

## FPlugin::IsSceneGraphAnimationEnabled

Source/Runtime/Projects/Private/PluginManager.h, строка 129 · function

```
bool FPlugin::IsSceneGraphAnimationEnabled() const
```

AST · строки 129–132

```
131 Возвращает Descriptor.bEnableSceneGraphAnimation
```

<a id="sym-1512391"></a>

## FPlugin::IsRootPlugin

Source/Runtime/Projects/Private/PluginManager.h, строка 134 · function

```
bool FPlugin::IsRootPlugin() const
```

AST · строки 134–137

```
136 Возвращает Descriptor.bNoCode && Descriptor.bNoGameFeatureContent
```

<a id="sym-1512392"></a>

## FPlugin::GetType

Source/Runtime/Projects/Private/PluginManager.h, строка 139 · function

```
EPluginType FPlugin::GetType() const
```

AST · строки 139–142

```
141 Возвращает Type
```

<a id="sym-1512393"></a>

## FPlugin::GetLoadedFrom

Source/Runtime/Projects/Private/PluginManager.h, строка 144 · prototype

```
EPluginLoadedFrom FPlugin::GetLoadedFrom() const
```

[Разбор связанной реализации](symbols-1513.md#sym-1512244)

<a id="sym-1512394"></a>

## FPlugin::GetDescriptor

Source/Runtime/Projects/Private/PluginManager.h, строка 145 · prototype

```
const FPluginDescriptor & FPlugin::GetDescriptor() const
```

[Разбор связанной реализации](symbols-1513.md#sym-1512245)

<a id="sym-1512395"></a>

## FPlugin::UpdateDescriptor

Source/Runtime/Projects/Private/PluginManager.h, строка 146 · prototype

```
bool FPlugin::UpdateDescriptor(const FPluginDescriptor & NewDescriptor,FText & OutFailReason)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512246)

<a id="sym-1512396"></a>

## FPlugin::GetDescriptorJson

Source/Runtime/Projects/Private/PluginManager.h, строка 148 · prototype

```
const TSharedPtr<FJsonObject> & FPlugin::GetDescriptorJson()
```

[Разбор связанной реализации](symbols-1513.md#sym-1512247)

<a id="sym-1512397"></a>

## FPlugin::SetIsMounted

Source/Runtime/Projects/Private/PluginManager.h, строка 151 · function

```
void FPlugin::SetIsMounted(bool bInIsMounted)
```

Выполняет присваивание bIsMounted из bInIsMounted. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 151–151

```
151 Записывает в bIsMounted значение bInIsMounted
```

<a id="sym-1512398"></a>

## FPluginManager::FPluginManager

Source/Runtime/Projects/Private/PluginManager.h, строка 161 · prototype

```
FPluginManager::FPluginManager()
```

[Разбор связанной реализации](symbols-1513.md#sym-1512251)

Комментарий исходника

```
Constructor
```

<a id="sym-1512399"></a>

## FPluginManager::~FPluginManager

Source/Runtime/Projects/Private/PluginManager.h, строка 164 · prototype

```
FPluginManager::~FPluginManager()
```

[Разбор связанной реализации](symbols-1513.md#sym-1512252)

Комментарий исходника

```
Destructor
```

<a id="sym-1512400"></a>

## FPluginManager::RefreshPluginsList

Source/Runtime/Projects/Private/PluginManager.h, строка 167 · prototype

```
void FPluginManager::RefreshPluginsList()
```

[Разбор связанной реализации](symbols-1513.md#sym-1512253)

Комментарий исходника

```
IPluginManager interface
```

<a id="sym-1512401"></a>

## FPluginManager::AddToPluginsList

Source/Runtime/Projects/Private/PluginManager.h, строка 168 · prototype

```
bool FPluginManager::AddToPluginsList(const FString & PluginFilename,FText * OutFailReason=nullptr)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512255)

<a id="sym-1512402"></a>

## FPluginManager::RemoveFromPluginsList

Source/Runtime/Projects/Private/PluginManager.h, строка 169 · prototype

```
bool FPluginManager::RemoveFromPluginsList(const FString & PluginFilename,FText * OutFailReason=nullptr)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512256)

<a id="sym-1512403"></a>

## FPluginManager::LoadModulesForEnabledPlugins

Source/Runtime/Projects/Private/PluginManager.h, строка 170 · prototype

```
bool FPluginManager::LoadModulesForEnabledPlugins(const ELoadingPhase::Type LoadingPhase)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512314)

<a id="sym-1512404"></a>

## FPluginManager::OnLoadingPhaseComplete

Source/Runtime/Projects/Private/PluginManager.h, строка 171 · prototype

```
FLoadingModulesForPhaseEvent & FPluginManager::OnLoadingPhaseComplete()
```

[Разбор связанной реализации](symbols-1513.md#sym-1512315)

<a id="sym-1512405"></a>

## FPluginManager::GetLastCompletedLoadingPhase

Source/Runtime/Projects/Private/PluginManager.h, строка 172 · prototype

```
ELoadingPhase::Type FPluginManager::GetLastCompletedLoadingPhase() const
```

[Разбор связанной реализации](symbols-1513.md#sym-1512316)

<a id="sym-1512406"></a>

## FPluginManager::GetLocalizationPathsForEnabledPlugins

Source/Runtime/Projects/Private/PluginManager.h, строка 173 · prototype

```
void FPluginManager::GetLocalizationPathsForEnabledPlugins(TArray<FString> & OutLocResPaths)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512317)

<a id="sym-1512407"></a>

## FPluginManager::SetRegisterMountPointDelegate

Source/Runtime/Projects/Private/PluginManager.h, строка 174 · prototype

```
void FPluginManager::SetRegisterMountPointDelegate(const FRegisterMountPointDelegate & Delegate)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512318)

<a id="sym-1512408"></a>

## FPluginManager::SetUnRegisterMountPointDelegate

Source/Runtime/Projects/Private/PluginManager.h, строка 175 · prototype

```
void FPluginManager::SetUnRegisterMountPointDelegate(const FRegisterMountPointDelegate & Delegate)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512319)

<a id="sym-1512409"></a>

## FPluginManager::AreRequiredPluginsAvailable

Source/Runtime/Projects/Private/PluginManager.h, строка 176 · prototype

```
bool FPluginManager::AreRequiredPluginsAvailable()
```

[Разбор связанной реализации](symbols-1513.md#sym-1512320)

<a id="sym-1512410"></a>

## FPluginManager::GetExplanationForUnavailablePackageWithPluginInfoDelegate

Source/Runtime/Projects/Private/PluginManager.h, строка 177 · prototype

```
FGetExplanationForUnavailablePackageWithPluginInfoDelegate & FPluginManager::GetExplanationForUnavailablePackageWithPluginInfoDelegate()
```

[Разбор связанной реализации](symbols-1513.md#sym-1512370)

<a id="sym-1512411"></a>

## FPluginManager::SuppressPluginUnloadGC

Source/Runtime/Projects/Private/PluginManager.h, строка 179 · prototype

```
void FPluginManager::SuppressPluginUnloadGC()
```

[Разбор связанной реализации](symbols-1513.md#sym-1512363)

<a id="sym-1512412"></a>

## FPluginManager::ResumePluginUnloadGC

Source/Runtime/Projects/Private/PluginManager.h, строка 180 · prototype

```
void FPluginManager::ResumePluginUnloadGC()
```

[Разбор связанной реализации](symbols-1513.md#sym-1512364)

<a id="sym-1512413"></a>

## FPluginManager::CheckModuleCompatibility

Source/Runtime/Projects/Private/PluginManager.h, строка 183 · prototype

```
bool FPluginManager::CheckModuleCompatibility(TArray<FString> & OutIncompatibleModules,TArray<FString> & OutIncompatibleEngineModules)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512321)

<a id="sym-1512414"></a>

## FPluginManager::FindPlugin

Source/Runtime/Projects/Private/PluginManager.h, строка 185 · prototype

```
TSharedPtr<IPlugin> FPluginManager::FindPlugin(const FStringView Name)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512323)

<a id="sym-1512415"></a>

## FPluginManager::FindPlugin

Source/Runtime/Projects/Private/PluginManager.h, строка 186 · function

```
TSharedPtr<IPlugin> FPluginManager::FindPlugin(const ANSICHAR * Name)
```

AST · строки 186–190

```
188 Объявляет — FString NameString(Name);
189 Возвращает FindPlugin(FStringView(NameString))
```

<a id="sym-1512416"></a>

## FPluginManager::FindPluginFromPath

Source/Runtime/Projects/Private/PluginManager.h, строка 191 · prototype

```
TSharedPtr<IPlugin> FPluginManager::FindPluginFromPath(const FString & PluginPath)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512324)

<a id="sym-1512417"></a>

## FPluginManager::FindPluginFromDescriptor

Source/Runtime/Projects/Private/PluginManager.h, строка 192 · prototype

```
TSharedPtr<IPlugin> FPluginManager::FindPluginFromDescriptor(const FPluginReferenceDescriptor & PluginDesc)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512326)

<a id="sym-1512418"></a>

## FPluginManager::FindEnabledPlugin

Source/Runtime/Projects/Private/PluginManager.h, строка 194 · prototype

```
TSharedPtr<IPlugin> FPluginManager::FindEnabledPlugin(const FStringView Name)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512327)

<a id="sym-1512419"></a>

## FPluginManager::FindEnabledPlugin

Source/Runtime/Projects/Private/PluginManager.h, строка 195 · function

```
TSharedPtr<IPlugin> FPluginManager::FindEnabledPlugin(const ANSICHAR * Name)
```

AST · строки 195–199

```
197 Объявляет — FString NameString(Name);
198 Возвращает FindEnabledPlugin(FStringView(NameString))
```

<a id="sym-1512420"></a>

## FPluginManager::FindEnabledPluginFromPath

Source/Runtime/Projects/Private/PluginManager.h, строка 200 · prototype

```
TSharedPtr<IPlugin> FPluginManager::FindEnabledPluginFromPath(const FString & PluginPath)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512328)

<a id="sym-1512421"></a>

## FPluginManager::FindEnabledPluginFromDescriptor

Source/Runtime/Projects/Private/PluginManager.h, строка 201 · prototype

```
TSharedPtr<IPlugin> FPluginManager::FindEnabledPluginFromDescriptor(const FPluginReferenceDescriptor & PluginDesc)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512329)

<a id="sym-1512422"></a>

## FPluginManager::CanEnablePluginInCurrentTarget

Source/Runtime/Projects/Private/PluginManager.h, строка 203 · prototype

```
bool FPluginManager::CanEnablePluginInCurrentTarget(const FStringView Name)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512330)

<a id="sym-1512423"></a>

## FPluginManager::CanEnablePluginInCurrentTarget

Source/Runtime/Projects/Private/PluginManager.h, строка 204 · function

```
bool FPluginManager::CanEnablePluginInCurrentTarget(const ANSICHAR * Name)
```

AST · строки 204–208

```
206 Объявляет — FString NameString(Name);
207 Возвращает CanEnablePluginInCurrentTarget(FStringView(NameString))
```

<a id="sym-1512424"></a>

## FPluginManager::FindPluginsUnderDirectory

Source/Runtime/Projects/Private/PluginManager.h, строка 210 · prototype

```
void FPluginManager::FindPluginsUnderDirectory(const FString & Directory,TArray<FString> & OutPluginFilePaths)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512325)

<a id="sym-1512425"></a>

## FPluginManager::GetEnabledPlugins

Source/Runtime/Projects/Private/PluginManager.h, строка 212 · prototype

```
TArray<TSharedRef<IPlugin>> FPluginManager::GetEnabledPlugins()
```

[Разбор связанной реализации](symbols-1513.md#sym-1512331)

<a id="sym-1512426"></a>

## FPluginManager::GetEnabledPluginsWithContent

Source/Runtime/Projects/Private/PluginManager.h, строка 213 · prototype

```
TArray<TSharedRef<IPlugin>> FPluginManager::GetEnabledPluginsWithContent() const
```

[Разбор связанной реализации](symbols-1513.md#sym-1512332)

<a id="sym-1512427"></a>

## FPluginManager::GetEnabledPluginsWithVerse

Source/Runtime/Projects/Private/PluginManager.h, строка 214 · prototype

```
TArray<TSharedRef<IPlugin>> FPluginManager::GetEnabledPluginsWithVerse() const
```

[Разбор связанной реализации](symbols-1513.md#sym-1512333)

<a id="sym-1512428"></a>

## FPluginManager::GetEnabledPluginsWithContentOrVerse

Source/Runtime/Projects/Private/PluginManager.h, строка 215 · prototype

```
TArray<TSharedRef<IPlugin>> FPluginManager::GetEnabledPluginsWithContentOrVerse() const
```

[Разбор связанной реализации](symbols-1513.md#sym-1512334)

<a id="sym-1512429"></a>

## FPluginManager::GetDiscoveredPlugins

Source/Runtime/Projects/Private/PluginManager.h, строка 216 · prototype

```
TArray<TSharedRef<IPlugin>> FPluginManager::GetDiscoveredPlugins()
```

[Разбор связанной реализации](symbols-1513.md#sym-1512335)

<a id="sym-1512430"></a>

## FPluginManager::GetPluginsEnabledAtStartup

Source/Runtime/Projects/Private/PluginManager.h, строка 218 · prototype

```
const TSet<FString> & FPluginManager::GetPluginsEnabledAtStartup() const
```

[Разбор связанной реализации](symbols-1513.md#sym-1512336)

<a id="sym-1512431"></a>

## FPluginManager::GetBuiltInPluginNames

Source/Runtime/Projects/Private/PluginManager.h, строка 220 · prototype

```
const TSet<FString> & FPluginManager::GetBuiltInPluginNames() const
```

[Разбор связанной реализации](symbols-1513.md#sym-1512337)

<a id="sym-1512432"></a>

## FPluginManager::GetModuleOwnerPlugin

Source/Runtime/Projects/Private/PluginManager.h, строка 221 · prototype

```
TSharedPtr<IPlugin> FPluginManager::GetModuleOwnerPlugin(FName ModuleName) const
```

[Разбор связанной реализации](symbols-1513.md#sym-1512338)

<a id="sym-1512433"></a>

## FPluginManager::AddPluginSearchPath

Source/Runtime/Projects/Private/PluginManager.h, строка 224 · prototype

```
bool FPluginManager::AddPluginSearchPath(const FString & ExtraDiscoveryPath,bool bRefresh=true)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512339)

<a id="sym-1512434"></a>

## FPluginManager::RemovePluginSearchPath

Source/Runtime/Projects/Private/PluginManager.h, строка 225 · prototype

```
bool FPluginManager::RemovePluginSearchPath(const FString & PathToRemove,bool bRefresh=true)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512340)

<a id="sym-1512435"></a>

## FPluginManager::GetAdditionalPluginSearchPaths

Source/Runtime/Projects/Private/PluginManager.h, строка 226 · prototype

```
const TSet<FString> & FPluginManager::GetAdditionalPluginSearchPaths() const
```

[Разбор связанной реализации](symbols-1513.md#sym-1512341)

<a id="sym-1512436"></a>

## FPluginManager::GetExternalPluginSources

Source/Runtime/Projects/Private/PluginManager.h, строка 227 · prototype

```
void FPluginManager::GetExternalPluginSources(TSet<FExternalPluginPath> & OutPluginSources) const
```

[Разбор связанной реализации](symbols-1513.md#sym-1512342)

<a id="sym-1512437"></a>

## FPluginManager::GetPluginsWithPakFile

Source/Runtime/Projects/Private/PluginManager.h, строка 228 · prototype

```
TArray<TSharedRef<IPlugin>> FPluginManager::GetPluginsWithPakFile() const
```

[Разбор связанной реализации](symbols-1513.md#sym-1512343)

<a id="sym-1512438"></a>

## FPluginManager::OnNewPluginCreated

Source/Runtime/Projects/Private/PluginManager.h, строка 229 · prototype

```
FNewPluginMountedEvent & FPluginManager::OnNewPluginCreated()
```

[Разбор связанной реализации](symbols-1513.md#sym-1512344)

<a id="sym-1512439"></a>

## FPluginManager::OnNewPluginMounted

Source/Runtime/Projects/Private/PluginManager.h, строка 230 · prototype

```
FNewPluginMountedEvent & FPluginManager::OnNewPluginMounted()
```

[Разбор связанной реализации](symbols-1513.md#sym-1512345)

<a id="sym-1512440"></a>

## FPluginManager::OnNewPluginContentMounted

Source/Runtime/Projects/Private/PluginManager.h, строка 231 · prototype

```
FNewPluginMountedEvent & FPluginManager::OnNewPluginContentMounted()
```

[Разбор связанной реализации](symbols-1513.md#sym-1512346)

<a id="sym-1512441"></a>

## FPluginManager::OnPluginEdited

Source/Runtime/Projects/Private/PluginManager.h, строка 232 · prototype

```
FNewPluginMountedEvent & FPluginManager::OnPluginEdited()
```

[Разбор связанной реализации](symbols-1513.md#sym-1512347)

<a id="sym-1512442"></a>

## FPluginManager::OnPluginUnmounted

Source/Runtime/Projects/Private/PluginManager.h, строка 233 · prototype

```
FNewPluginMountedEvent & FPluginManager::OnPluginUnmounted()
```

[Разбор связанной реализации](symbols-1513.md#sym-1512348)

<a id="sym-1512443"></a>

## FPluginManager::MountNewlyCreatedPlugin

Source/Runtime/Projects/Private/PluginManager.h, строка 234 · prototype

```
void FPluginManager::MountNewlyCreatedPlugin(const FString & PluginName)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512349)

<a id="sym-1512444"></a>

## FPluginManager::MountExplicitlyLoadedPlugin

Source/Runtime/Projects/Private/PluginManager.h, строка 235 · prototype

```
bool FPluginManager::MountExplicitlyLoadedPlugin(const FString & PluginName,ELoadingPhase::Type MaxLoadingPhase=ELoadingPhase::Max)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512350)

<a id="sym-1512445"></a>

## FPluginManager::MountExplicitlyLoadedPlugin_FromFileName

Source/Runtime/Projects/Private/PluginManager.h, строка 236 · prototype

```
bool FPluginManager::MountExplicitlyLoadedPlugin_FromFileName(const FString & PluginFileName)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512351)

<a id="sym-1512446"></a>

## FPluginManager::MountExplicitlyLoadedPlugin_FromDescriptor

Source/Runtime/Projects/Private/PluginManager.h, строка 237 · prototype

```
bool FPluginManager::MountExplicitlyLoadedPlugin_FromDescriptor(const FPluginReferenceDescriptor & PluginDescriptor)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512352)

<a id="sym-1512447"></a>

## FPluginManager::MountExplicitlyLoadedPluginLocalizationData

Source/Runtime/Projects/Private/PluginManager.h, строка 238 · prototype

```
bool FPluginManager::MountExplicitlyLoadedPluginLocalizationData(const FString & PluginName,TUniqueFunction<void (bool bLoadedLocalization,const FString & PluginName)> && Notification=nullptr)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512353)

<a id="sym-1512448"></a>

## FPluginManager::UnmountExplicitlyLoadedPluginLocalizationData

Source/Runtime/Projects/Private/PluginManager.h, строка 239 · prototype

```
bool FPluginManager::UnmountExplicitlyLoadedPluginLocalizationData(const FString & PluginName,TUniqueFunction<void (bool bUnloadedLocalization,const FString & PluginName)> && Notification=nullptr)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512355)

<a id="sym-1512449"></a>

## FPluginManager::UnmountExplicitlyLoadedPlugin

Source/Runtime/Projects/Private/PluginManager.h, строка 240 · function

```
bool FPluginManager::UnmountExplicitlyLoadedPlugin(const FString & PluginName,FText * OutReason)
```

Возвращает результат UnmountExplicitlyLoadedPlugin с аргументами PluginName, OutReason, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 240–240

```
240 Возвращает UnmountExplicitlyLoadedPlugin(PluginName, OutReason, true)
```

<a id="sym-1512450"></a>

## FPluginManager::UnmountExplicitlyLoadedPlugin

Source/Runtime/Projects/Private/PluginManager.h, строка 241 · prototype

```
bool FPluginManager::UnmountExplicitlyLoadedPlugin(const FString & PluginName,FText * OutReason,bool bAllowUnloadCode)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512362)

<a id="sym-1512451"></a>

## FPluginManager::GetPluginDependencies

Source/Runtime/Projects/Private/PluginManager.h, строка 242 · prototype

```
bool FPluginManager::GetPluginDependencies(const FString & PluginName,TArray<FPluginReferenceDescriptor> & PluginDependencies)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512359)

<a id="sym-1512452"></a>

## FPluginManager::GetPluginDependencies_FromFileName

Source/Runtime/Projects/Private/PluginManager.h, строка 243 · prototype

```
bool FPluginManager::GetPluginDependencies_FromFileName(const FString & PluginFileName,TArray<FPluginReferenceDescriptor> & PluginDependencies)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512360)

<a id="sym-1512453"></a>

## FPluginManager::GetPluginDependencies_FromDescriptor

Source/Runtime/Projects/Private/PluginManager.h, строка 244 · prototype

```
bool FPluginManager::GetPluginDependencies_FromDescriptor(const FPluginReferenceDescriptor & PluginDescriptor,TArray<FPluginReferenceDescriptor> & PluginDependencies)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512361)

<a id="sym-1512454"></a>

## FPluginManager::PackageNameFromModuleName

Source/Runtime/Projects/Private/PluginManager.h, строка 245 · prototype

```
FName FPluginManager::PackageNameFromModuleName(FName ModuleName)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512365)

<a id="sym-1512455"></a>

## FPluginManager::EnumerateVersePathMountPoints

Source/Runtime/Projects/Private/PluginManager.h, строка 246 · prototype

```
void FPluginManager::EnumerateVersePathMountPoints(const UE::Core::FVersePath & VersePath,TFunctionRef<bool (FStringView,FStringView)> Callback)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512366)

<a id="sym-1512456"></a>

## FPluginManager::RequiresTempTargetForCodePlugin

Source/Runtime/Projects/Private/PluginManager.h, строка 247 · prototype

```
bool FPluginManager::RequiresTempTargetForCodePlugin(const FProjectDescriptor * ProjectDescriptor,const FString & Platform,EBuildConfiguration Configuration,EBuildTargetType TargetType,FText & OutReason)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512296)

<a id="sym-1512457"></a>

## FPluginManager::SetBinariesRootDirectories

Source/Runtime/Projects/Private/PluginManager.h, строка 249 · prototype

```
void FPluginManager::SetBinariesRootDirectories(const FString & EngineBinariesRootDir,const FString & ProjectBinariesRootDir)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512272)

<a id="sym-1512458"></a>

## FPluginManager::SetPreloadBinaries

Source/Runtime/Projects/Private/PluginManager.h, строка 250 · prototype

```
void FPluginManager::SetPreloadBinaries()
```

[Разбор связанной реализации](symbols-1513.md#sym-1512273)

<a id="sym-1512459"></a>

## FPluginManager::GetPreloadBinaries

Source/Runtime/Projects/Private/PluginManager.h, строка 251 · prototype

```
bool FPluginManager::GetPreloadBinaries()
```

[Разбор связанной реализации](symbols-1513.md#sym-1512274)

<a id="sym-1512460"></a>

## FPluginManager::OnLeakedPackagesFound

Source/Runtime/Projects/Private/PluginManager.h, строка 252 · prototype

```
FLeakedPackagesFoundEvent & FPluginManager::OnLeakedPackagesFound()
```

[Разбор связанной реализации](symbols-1513.md#sym-1512275)

<a id="sym-1512461"></a>

## FPluginManager::GetExplanationForUnavailablePackage

Source/Runtime/Projects/Private/PluginManager.h, строка 254 · prototype

```
void FPluginManager::GetExplanationForUnavailablePackage(const FName & UnavailablePackageName,FStringBuilderBase & InOutExplanation)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512369)

<a id="sym-1512462"></a>

## FPluginManager::DiscoverAllPlugins

Source/Runtime/Projects/Private/PluginManager.h, строка 263 · prototype

```
void FPluginManager::DiscoverAllPlugins()
```

[Разбор связанной реализации](symbols-1513.md#sym-1512257)

Комментарий исходника

```
Searches for all plugins on disk and builds up the array of plugin objects.  Doesn't load any plugins. 
This is called when the plugin manager singleton is first accessed.
```

<a id="sym-1512463"></a>

## FPluginManager::FindCompileTimePlugins

Source/Runtime/Projects/Private/PluginManager.h, строка 288 · prototype

```
void FPluginManager::FindCompileTimePlugins(FPluginDiscoveryContext & Context)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512277)

<a id="sym-1512464"></a>

## FPluginManager::FindCommandLinePlugins

Source/Runtime/Projects/Private/PluginManager.h, строка 289 · prototype

```
bool FPluginManager::FindCommandLinePlugins(FPluginDiscoveryContext & Context)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512279)

<a id="sym-1512465"></a>

## FPluginManager::FindTargetPlugins

Source/Runtime/Projects/Private/PluginManager.h, строка 290 · prototype

```
bool FPluginManager::FindTargetPlugins(FPluginDiscoveryContext & Context)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512285)

<a id="sym-1512466"></a>

## FPluginManager::FindProgramPlugins

Source/Runtime/Projects/Private/PluginManager.h, строка 291 · prototype

```
bool FPluginManager::FindProgramPlugins(FPluginDiscoveryContext & Context)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512289)

<a id="sym-1512467"></a>

## FPluginManager::MarkEnabledPlugins

Source/Runtime/Projects/Private/PluginManager.h, строка 292 · prototype

```
void FPluginManager::MarkEnabledPlugins(FPluginDiscoveryContext & Context)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512291)

<a id="sym-1512468"></a>

## FPluginManager::ProcessEnabledPlugins

Source/Runtime/Projects/Private/PluginManager.h, строка 293 · prototype

```
void FPluginManager::ProcessEnabledPlugins(FPluginDiscoveryContext & Context)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512292)

<a id="sym-1512469"></a>

## FPluginManager::MountContentPlugins

Source/Runtime/Projects/Private/PluginManager.h, строка 294 · prototype

```
void FPluginManager::MountContentPlugins(FPluginDiscoveryContext & Context)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512294)

<a id="sym-1512470"></a>

## FPluginManager::ReadAllPlugins

Source/Runtime/Projects/Private/PluginManager.h, строка 297 · prototype

```
void FPluginManager::ReadAllPlugins(FDiscoveredPluginMap & Plugins,const TSet<FString> & ExtraSearchPaths,TArray<FString> * OutPluginSources=nullptr)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512258)

Комментарий исходника

```
Reads all the plugin descriptors
```

<a id="sym-1512471"></a>

## FPluginManager::ReadPluginsInDirectory

Source/Runtime/Projects/Private/PluginManager.h, строка 301 · prototype

```
void FPluginManager::ReadPluginsInDirectory(const FString & PluginsDirectory,const EPluginType Type,FDiscoveredPluginMap & Plugins,TArray<TSharedRef<FPlugin>> & ChildPlugins)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512260)

Комментарий исходника

```
Reads all the plugin descriptors from disk
```

<a id="sym-1512472"></a>

## FPluginManager::CreatePluginObject

Source/Runtime/Projects/Private/PluginManager.h, строка 304 · prototype

```
void FPluginManager::CreatePluginObject(const FString & FileName,const FPluginDescriptor & Descriptor,const EPluginType Type,FDiscoveredPluginMap & Plugins,TArray<TSharedRef<FPlugin>> & ChildPlugins)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512269)

Комментарий исходника

```
Creates a FPlugin object and adds it to the given map
```

<a id="sym-1512473"></a>

## FPluginManager::FindPluginsInDirectory

Source/Runtime/Projects/Private/PluginManager.h, строка 307 · prototype

```
void FPluginManager::FindPluginsInDirectory(const FString & PluginsDirectory,TArray<FString> & FileNames,IPlatformFile & PlatformFile)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512262)

Комментарий исходника

```
Finds all the plugin descriptors underneath a given directory
```

<a id="sym-1512474"></a>

## FPluginManager::FindPluginManifestsInDirectory

Source/Runtime/Projects/Private/PluginManager.h, строка 310 · prototype

```
void FPluginManager::FindPluginManifestsInDirectory(const FString & PluginManifestDirectory,TArray<FString> & FileNames)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512266)

Комментарий исходника

```
Finds all the plugin manifests in a given directory
```

<a id="sym-1512475"></a>

## FPluginManager::GetCodePluginsForProject

Source/Runtime/Projects/Private/PluginManager.h, строка 313 · prototype

```
bool FPluginManager::GetCodePluginsForProject(const FProjectDescriptor * ProjectDescriptor,const FString & Platform,EBuildConfiguration Configuration,EBuildTargetType TargetType,FDiscoveredPluginMap & AllPlugins,TSet<FString> & CodePluginNames,const TSet<FString> & AllowedOptionalPluginReferences,FConfigurePluginResultInfo & OutResultInfo)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512297)

Комментарий исходника

```
Gets all the code plugins that are enabled for a content only project
```

<a id="sym-1512476"></a>

## FPluginManager::ConfigureEnabledPlugins

Source/Runtime/Projects/Private/PluginManager.h, строка 316 · prototype

```
bool FPluginManager::ConfigureEnabledPlugins()
```

[Разбор связанной реализации](symbols-1513.md#sym-1512295)

Комментарий исходника

```
Sets the bPluginEnabled flag on all plugins found from DiscoverAllPlugins that are enabled in config
```

<a id="sym-1512477"></a>

## FPluginManager::ConfigureEnabledPluginForCurrentTarget

Source/Runtime/Projects/Private/PluginManager.h, строка 319 · prototype

```
bool FPluginManager::ConfigureEnabledPluginForCurrentTarget(const FPluginReferenceDescriptor & FirstReference,TMap<FString,FPlugin * > & EnabledPlugins,FStringView SourceOfPluginRequest,const TSet<FString> & AllowedOptionalDependencies)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512298)

Комментарий исходника

```
Adds a single enabled plugin, and all its dependencies. If AllowedOptionalDependencies is not empty, only enable optional dependencies that are listed
```

<a id="sym-1512478"></a>

## FPluginManager::ConfigureEnabledPluginForTarget

Source/Runtime/Projects/Private/PluginManager.h, строка 323 · prototype

```
bool FPluginManager::ConfigureEnabledPluginForTarget(const FPluginReferenceDescriptor & FirstReference,const FProjectDescriptor * ProjectDescriptor,const FString & TargetName,const FString & Platform,EBuildConfiguration Configuration,EBuildTargetType TargetType,bool bLoadPluginsForTargetPlatforms,FDiscoveredPluginMap & AllPlugins,TMap<FString,FPlugin * > & EnabledPlugins,const TSet<FString> & AllowedOptionalDependencies,FConfigurePluginResultInfo & OutResultInfo)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512300)

Комментарий исходника

```
Adds a single enabled plugin and all its dependencies. If AllowedOptionalDependencies is not empty, only enable optional dependencies that are listed
```

<a id="sym-1512479"></a>

## FPluginManager::PromptToDownloadPlugin

Source/Runtime/Projects/Private/PluginManager.h, строка 326 · prototype

```
bool FPluginManager::PromptToDownloadPlugin(const FString & PluginName,const FString & MarketplaceURL)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512303)

Комментарий исходника

```
Prompts the user to download a missing plugin from the given URL
```

<a id="sym-1512480"></a>

## FPluginManager::PromptToDisableSealedPlugin

Source/Runtime/Projects/Private/PluginManager.h, строка 329 · prototype

```
bool FPluginManager::PromptToDisableSealedPlugin(const FString & PluginName,const FString & SealedPluginName)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512304)

Комментарий исходника

```
Prompts the user to disable a plugin
```

<a id="sym-1512481"></a>

## FPluginManager::PromptToDisableDisalowedPlugin

Source/Runtime/Projects/Private/PluginManager.h, строка 332 · prototype

```
bool FPluginManager::PromptToDisableDisalowedPlugin(const FString & PluginName,const FString & DisallowedPluginName)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512305)

Комментарий исходника

```
Prompts the user to disable a plugin
```

<a id="sym-1512482"></a>

## FPluginManager::PromptToDisableMissingPlugin

Source/Runtime/Projects/Private/PluginManager.h, строка 335 · prototype

```
bool FPluginManager::PromptToDisableMissingPlugin(const FString & PluginName,const FString & MissingPluginName)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512306)

Комментарий исходника

```
Prompts the user to disable a plugin
```

<a id="sym-1512483"></a>

## FPluginManager::PromptToDisableIncompatiblePlugin

Source/Runtime/Projects/Private/PluginManager.h, строка 338 · prototype

```
bool FPluginManager::PromptToDisableIncompatiblePlugin(const FString & PluginName,const FString & IncompatiblePluginName)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512307)

Комментарий исходника

```
Prompts the user to disable a plugin
```

<a id="sym-1512484"></a>

## FPluginManager::PromptToDisablePlugin

Source/Runtime/Projects/Private/PluginManager.h, строка 341 · prototype

```
bool FPluginManager::PromptToDisablePlugin(const FText & Caption,const FText & Message,const FString & PluginName)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512308)

Комментарий исходника

```
Prompts the user to disable a plugin
```

<a id="sym-1512485"></a>

## FPluginManager::IsPluginCompatible

Source/Runtime/Projects/Private/PluginManager.h, строка 344 · prototype

```
bool FPluginManager::IsPluginCompatible(const FPlugin & Plugin)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512309)

Комментарий исходника

```
Checks whether a plugin is compatible with the current engine version
```

<a id="sym-1512486"></a>

## FPluginManager::PromptToLoadIncompatiblePlugin

Source/Runtime/Projects/Private/PluginManager.h, строка 347 · prototype

```
bool FPluginManager::PromptToLoadIncompatiblePlugin(const FPlugin & Plugin)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512310)

Комментарий исходника

```
Prompts the user to disable a plugin
```

<a id="sym-1512487"></a>

## FPluginManager::TryLoadModulesForPlugin

Source/Runtime/Projects/Private/PluginManager.h, строка 350 · prototype

```
bool FPluginManager::TryLoadModulesForPlugin(const FPlugin & Plugin,const ELoadingPhase::Type LoadingPhase) const
```

[Разбор связанной реализации](symbols-1513.md#sym-1512312)

Комментарий исходника

```
Attempt to load all the modules for the given plugin
```

<a id="sym-1512488"></a>

## FPluginManager::TryUnloadModulesForPlugin

Source/Runtime/Projects/Private/PluginManager.h, строка 353 · prototype

```
bool FPluginManager::TryUnloadModulesForPlugin(const FPlugin & Plugin,const ELoadingPhase::Type LoadingPhase,FText * OutFailureMessage=nullptr,bool bSkipUnload=false,bool bAllowUnloadCode=true) const
```

[Разбор связанной реализации](symbols-1513.md#sym-1512313)

Комментарий исходника

```
Attempt to unload all the modules for the given plugin
```

<a id="sym-1512489"></a>

## FPluginManager::FindPluginInstance

Source/Runtime/Projects/Private/PluginManager.h, строка 356 · prototype

```
TSharedPtr<FPlugin> FPluginManager::FindPluginInstance(const FString & Name)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512311)

Комментарий исходника

```
Gets the instance of a given plugin
```

<a id="sym-1512490"></a>

## FPluginManager::TryMountExplicitlyLoadedPluginVersion

Source/Runtime/Projects/Private/PluginManager.h, строка 365 · prototype

```
bool FPluginManager::TryMountExplicitlyLoadedPluginVersion(TSharedRef<FPlugin> * AllPlugins_PluginPtr)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512357)

Комментарий исходника

```
Attempts to mount a spectific plugin version. Can fail if the plugin isn't marked 'ExplicitlyLoaded',
or if there's a different version already mounted.

NOTE: It's expected that `AllPlugins_PluginPtr` directly addresses an entry in `AllPlugins` 
      (so that it can reorder the versions in `AllPlugins` since that's how we track the mounted/choice version).
```

<a id="sym-1512491"></a>

## FPluginManager::MountPluginFromExternalSource

Source/Runtime/Projects/Private/PluginManager.h, строка 368 · prototype

```
void FPluginManager::MountPluginFromExternalSource(const TSharedRef<FPlugin> & Plugin,ELoadingPhase::Type MaxLoadingPhase=ELoadingPhase::Max)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512358)

Комментарий исходника

```
Mounts a plugin that was requested to be mounted from external code (either by MountNewlyCreatedPlugin or MountExplicitlyLoadedPlugin)
```

<a id="sym-1512492"></a>

## FPluginManager::AddToModuleNameToPluginMap

Source/Runtime/Projects/Private/PluginManager.h, строка 371 · prototype

```
void FPluginManager::AddToModuleNameToPluginMap(const TSharedRef<FPlugin> & Plugin)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512367)

<a id="sym-1512493"></a>

## FPluginManager::RemoveFromModuleNameToPluginMap

Source/Runtime/Projects/Private/PluginManager.h, строка 372 · prototype

```
void FPluginManager::RemoveFromModuleNameToPluginMap(const TSharedRef<FPlugin> & Plugin)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512368)

<a id="sym-1512494"></a>

## PluginManifest::DumpContents

Source/Runtime/Projects/Private/PluginManifest.cpp, строка 16 · function

```
void PluginManifest::DumpContents(const TArray<FPluginManifestEntry> & Contents,const FString & Filename)
```

AST · строки 16–34

```
18 Объявляет — TArray<FString> Lines;
20 Перебор — for (const FPluginManifestEntry& Entry : Contents)
22   Объявляет — FString Line;
23   Вызывает Entry.Descriptor.Write(Line)
25   Записывает в Line значение Entry.File + TEXT("\n") + Line
27   Вызывает Lines.Add(MoveTemp(Line))
30 Вызывает Lines.Sort()
32 Объявляет — FString DumpFilename = FPaths::ProjectSavedDir() / Filename;
33 Вызывает FFileHelper::SaveStringArrayToFile(Lines, *DumpFilename, FFileHelper::EEncodingOptions::ForceUTF8WithoutBOM)
```

<a id="sym-1512495"></a>

## UE::Projects::Private::Read

Source/Runtime/Projects/Private/PluginManifest.cpp, строка 37 · function

```
TOptional<FText> UE::Projects::Private::Read(UE::Json::FConstObject Object,FPluginManifest & Result)
```

Границы Ctags · строки 37–79

```
39 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("UE::Projects::Private::Read FPluginManifest")
40 Объявляет — using namespace UE::Json;
42 Объявляет — TOptional<FConstArray> JsonContents = GetArrayField(Object, TEXT("Contents"));
43 Если (!JsonContents.IsSet())
45   Возвращает LOCTEXT("PluginDescriptorMissingContentsArray", "No 'Contents' array found")
48 Вызывает Result.Contents.Reserve(JsonContents->Size())
50 Перебор — for (const FValue& JsonEntry : *JsonContents)
52   Если (!JsonEntry.IsObject())
54     Переходит к следующей итерации — continue;
57   Объявляет — FPluginManifestEntry& ManifestEntry = Result.Contents.Emplace_GetRef();
59   Объявляет — FConstObject JsonEntryObject = JsonEntry.GetObject();
60   Объявляет — TOptional<FConstObject> JsonDescriptor = GetObjectField(JsonEntryObject, TEXT("Descriptor"));
62   Если (!JsonDescriptor.IsSet())
64     Возвращает FText::Format(LOCTEXT("PluginDescriptorIndexMissingDescriptorField", "Plugin descriptor index '{0}' missing 'Descriptor' field"), Result.Contents.Num()-1)
67   Если (!TryGetStringField(JsonEntryObject, TEXT("File"), ManifestEntry.File))
69     Возвращает FText::Format(LOCTEXT("PluginDescriptorIndexMissingFileField", "Plugin descriptor index '{0}' missing 'File' field"), Result.Contents.Num()-1)
72   Если (TOptional<FText> ReadError = UE::Projects::Private::Read(*JsonDescriptor, ManifestEntry.Descriptor))
74     Возвращает FText::Format(LOCTEXT("PluginDescriptorEntryParseError", "Failed to parse plugin descriptor entry for file '{0}': {1}"), FText::FromString(ManifestEntry.File), *ReadError)
78 Возвращает {}
```

<a id="sym-1512496"></a>

## FPluginManifest::Load

Source/Runtime/Projects/Private/PluginManifest.cpp, строка 81 · function

```
bool FPluginManifest::Load(const FString & FileName,FText & OutFailReason)
```

AST с фрагментами · строки 81–123

```
83 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("FPluginManifest::Load")
85 Объявляет — FString FileContents;
87 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_STR("LoadFileToString")
88 Если (!FFileHelper::LoadFileToString(FileContents, *FileName))
90   Записывает в OutFailReason значение FText::Format(LOCTEXT("FailedToLoadDescriptorFile", "Failed to open descriptor file '{0}'"), FText::FromString(FileName))
91   Возвращает false
96 Операция — SCOPED_BOOT_TIMING("FPluginManifest::Load RapidJson") // grab the characters so we can parse insitu safely (FString API says adding non-terminating zeros can be unsafe so just take the data) TArray<TCHAR> Characters = MoveTemp(FileContents.GetCharArray())
100 Объявляет — TValueOrError<UE::Json::FDocument, UE::Json::FParseError> Document = UE::Json::ParseInPlace(Characters);
102 Если (Document.HasError())
105   Вызывает ensure(FFileHelper::LoadFileToString(FileContents, *FileName))
106   Записывает в OutFailReason значение FText::Format(LOCTEXT("FailedToReadDescriptorFile", "Failed to read file. {0}"), FText::FromString(Document.GetError().CreateMessage(FileContents)))
108   Возвращает false
111 Объявляет — TOptional<UE::Json::FConstObject> RootObject = UE::Json::GetRootObject(Document.GetValue());
112 Если (RootObject.IsSet())
114   Если (TOptional<FText> Result = UE::Projects::Private::Read(*RootObject, *this))
116     Записывает в OutFailReason значение *Result
117     Возвращает false
121 Возвращает true
```

<a id="sym-1512497"></a>

## FPluginManifest::Read

Source/Runtime/Projects/Private/PluginManifest.cpp, строка 125 · function

```
bool FPluginManifest::Read(const FJsonObject & Object,FText & OutFailReason)
```

Возвращает результат UE::Projects::Private::ReadFromDefaultJson с аргументами Object, *this, &OutFailReason. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 125–128

```
127 Возвращает UE::Projects::Private::ReadFromDefaultJson(Object, *this, &OutFailReason)
```

<a id="sym-1512498"></a>

## PluginReferenceDescriptor::GetPluginRefKey

Source/Runtime/Projects/Private/PluginReferenceDescriptor.cpp, строка 16 · function

```
FString PluginReferenceDescriptor::GetPluginRefKey(const FPluginReferenceDescriptor & PluginRef)
```

AST · строки 16–19

```
18 Возвращает PluginRef.Name
```

<a id="sym-1512499"></a>

## PluginReferenceDescriptor::TryGetPluginRefJsonObjectKey

Source/Runtime/Projects/Private/PluginReferenceDescriptor.cpp, строка 21 · function

```
bool PluginReferenceDescriptor::TryGetPluginRefJsonObjectKey(const FJsonObject & JsonObject,FString & OutKey)
```

AST · строки 21–24

```
23 Возвращает JsonObject.TryGetStringField(TEXT("Name"), OutKey)
```

<a id="sym-1512500"></a>

## PluginReferenceDescriptor::UpdatePluginRefJsonObject

Source/Runtime/Projects/Private/PluginReferenceDescriptor.cpp, строка 26 · function

```
void PluginReferenceDescriptor::UpdatePluginRefJsonObject(const FPluginReferenceDescriptor & PluginRef,FJsonObject & JsonObject)
```

Передаёт управление PluginRef.UpdateJson с аргументами JsonObject. Сам вызов записан как отдельная инструкция.

AST · строки 26–29

```
28 Вызывает PluginRef.UpdateJson(JsonObject)
```

<a id="sym-1512501"></a>

## FPluginReferenceDescriptor::FPluginReferenceDescriptor

Source/Runtime/Projects/Private/PluginReferenceDescriptor.cpp, строка 32 · function

```
FPluginReferenceDescriptor::FPluginReferenceDescriptor(FString InName,bool bInEnabled)
```

AST · строки 32–38

```
33 Инициализирует — : Name(MoveTemp(InName)) , bEnabled(bInEnabled) , bOptional(false) , bActivate(false) , bHasExplicitPlatforms(false)
38 Пустое тело функции.
```

<a id="sym-1512502"></a>

## FPluginReferenceDescriptor::IsEnabledForPlatform

Source/Runtime/Projects/Private/PluginReferenceDescriptor.cpp, строка 41 · function

```
bool FPluginReferenceDescriptor::IsEnabledForPlatform(const FString & Platform) const
```

AST · строки 41–62

```
44 Если (!bEnabled)
46   Возвращает false
50 Если ( (bHasExplicitPlatforms || PlatformAllowList.Num() > 0) && !PlatformAllowList.Contains(Platform))
52   Возвращает false
56 Если (PlatformDenyList.Contains(Platform))
58   Возвращает false
61 Возвращает true
```

<a id="sym-1512503"></a>

## FPluginReferenceDescriptor::IsEnabledForTarget

Source/Runtime/Projects/Private/PluginReferenceDescriptor.cpp, строка 64 · function

```
bool FPluginReferenceDescriptor::IsEnabledForTarget(EBuildTargetType TargetType) const
```

AST · строки 64–85

```
67 Если (!bEnabled)
69   Возвращает false
73 Если (TargetAllowList.Num() > 0 && !TargetAllowList.Contains(TargetType))
75   Возвращает false
79 Если (TargetDenyList.Contains(TargetType))
81   Возвращает false
84 Возвращает true
```

<a id="sym-1512504"></a>

## FPluginReferenceDescriptor::IsEnabledForTargetConfiguration

Source/Runtime/Projects/Private/PluginReferenceDescriptor.cpp, строка 87 · function

```
bool FPluginReferenceDescriptor::IsEnabledForTargetConfiguration(EBuildConfiguration Configuration) const
```

AST · строки 87–108

```
90 Если (!bEnabled)
92   Возвращает false
96 Если (TargetConfigurationAllowList.Num() > 0 && !TargetConfigurationAllowList.Contains(Configuration))
98   Возвращает false
102 Если (TargetConfigurationDenyList.Contains(Configuration))
104   Возвращает false
107 Возвращает true
```

<a id="sym-1512505"></a>

## FPluginReferenceDescriptor::IsSupportedTargetPlatform

Source/Runtime/Projects/Private/PluginReferenceDescriptor.cpp, строка 110 · function

```
bool FPluginReferenceDescriptor::IsSupportedTargetPlatform(const FString & Platform) const
```

AST · строки 110–120

```
112 Если (bHasExplicitPlatforms)
114   Возвращает SupportedTargetPlatforms.Contains(Platform)
116 Иначе
118   Возвращает SupportedTargetPlatforms.Num() == 0 || SupportedTargetPlatforms.Contains(Platform)
```

<a id="sym-1512506"></a>

## UE::Projects::Private::Read

Source/Runtime/Projects/Private/PluginReferenceDescriptor.cpp, строка 122 · function

```
TOptional<FText> UE::Projects::Private::Read(UE::Json::FConstObject Object,FPluginReferenceDescriptor & Result)
```

Границы Ctags · строки 122–182

```
124 Объявляет — using namespace UE::Json;
126 Ветка препроцессора — #if WITH_EDITOR
127   Записывает в Result.CachedJson значение ConvertRapidJsonToSharedJsonObject(Object)
128   Вызывает Result.AdditionalFieldsToWrite.Reset()
132 Если (!TryGetStringField(Object, TEXT("Name"), Result.Name))
134   Возвращает LOCTEXT("PluginReferenceWithoutName", "Plugin references must have a 'Name' field")
138 Если (!TryGetBoolField(Object, TEXT("Enabled"), Result.bEnabled))
140   Возвращает LOCTEXT("PluginReferenceWithoutEnabled", "Plugin references must have an 'Enabled' field")
144 Вызывает TryGetBoolField(Object, TEXT("Optional"), Result.bOptional)
146 Вызывает TryGetBoolField(Object, TEXT("Activate"), Result.bActivate)
149 Вызывает TryGetStringField(Object, TEXT("Description"), Result.Description)
150 Вызывает TryGetStringField(Object, TEXT("MarketplaceURL"), Result.MarketplaceURL)
153 Вызывает TryGetStringArrayFieldWithDeprecatedFallback(Object, TEXT("PlatformAllowList"), TEXT("WhitelistPlatforms"), /*out*/ Result.PlatformAllowList)
154 Вызывает TryGetStringArrayFieldWithDeprecatedFallback(Object, TEXT("PlatformDenyList"), TEXT("BlacklistPlatforms"), /*out*/ Result.PlatformDenyList)
157 Вызывает TryGetEnumArrayFieldWithDeprecatedFallback(Object, TEXT("TargetConfigurationAllowList"), TEXT("WhitelistTargetConfigurations"), /*out*/ Result.TargetConfigurationAllowList)
158 Вызывает TryGetEnumArrayFieldWithDeprecatedFallback(Object, TEXT("TargetConfigurationDenyList"), TEXT("BlacklistTargetConfigurations"), /*out*/ Result.TargetConfigurationDenyList)
161 Вызывает TryGetEnumArrayFieldWithDeprecatedFallback(Object, TEXT("TargetAllowList"), TEXT("WhitelistTargets"), /*out*/ Result.TargetAllowList)
162 Вызывает TryGetEnumArrayFieldWithDeprecatedFallback(Object, TEXT("TargetDenyList"), TEXT("BlacklistTargets"), /*out*/ Result.TargetDenyList)
165 Вызывает TryGetEnumArrayField(Object, TEXT("TargetsToExplicitlyLoad"), /*out*/ Result.TargetsToExplicitlyLoad)
168 Вызывает TryGetStringArrayField(Object, TEXT("SupportedTargetPlatforms"), Result.SupportedTargetPlatforms)
169 Вызывает TryGetBoolField(Object, TEXT("HasExplicitPlatforms"), Result.bHasExplicitPlatforms)
171 Объявляет — int32 ReadVersion;
172 Если (TryGetNumberField(Object, TEXT("Version"), ReadVersion))
174   Записывает в Result.RequestedVersion значение ReadVersion
175   Если (!Result.bEnabled)
177     Возвращает LOCTEXT("PluginReferenceDisabledWithVersion", "Plugin references cannot be used to disable explicit versions. Remove the 'Version' field when 'Enabled' is false.")
181 Возвращает {}
```

<a id="sym-1512507"></a>

## FPluginReferenceDescriptor::Read

Source/Runtime/Projects/Private/PluginReferenceDescriptor.cpp, строка 184 · function

```
bool FPluginReferenceDescriptor::Read(const TSharedRef<FJsonObject> & Object,FText * OutFailReason)
```

Возвращает результат UE::Projects::Private::ReadFromDefaultJson с аргументами *Object, *this, OutFailReason. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 184–187

```
186 Возвращает UE::Projects::Private::ReadFromDefaultJson(*Object, *this, OutFailReason)
```

<a id="sym-1512508"></a>

## FPluginReferenceDescriptor::Read

Source/Runtime/Projects/Private/PluginReferenceDescriptor.cpp, строка 189 · function

```
bool FPluginReferenceDescriptor::Read(const FJsonObject & Object,FText * OutFailReason,TSharedPtr<FJsonObject> ObjectPtr)
```

Возвращает результат UE::Projects::Private::ReadFromDefaultJson с аргументами Object, *this, OutFailReason. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 189–192

```
191 Возвращает UE::Projects::Private::ReadFromDefaultJson(Object, *this, OutFailReason)
```

<a id="sym-1512509"></a>

## FPluginReferenceDescriptor::Read

Source/Runtime/Projects/Private/PluginReferenceDescriptor.cpp, строка 194 · function

```
bool FPluginReferenceDescriptor::Read(const FJsonObject & Object,FText & OutFailReason,TSharedPtr<FJsonObject> ObjectPtr)
```

Возвращает результат UE::Projects::Private::ReadFromDefaultJson с аргументами Object, *this, &OutFailReason. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 194–197

```
196 Возвращает UE::Projects::Private::ReadFromDefaultJson(Object, *this, &OutFailReason)
```

<a id="sym-1512510"></a>

## FPluginReferenceDescriptor::ReadArray

Source/Runtime/Projects/Private/PluginReferenceDescriptor.cpp, строка 199 · function

```
bool FPluginReferenceDescriptor::ReadArray(const FJsonObject & Object,const TCHAR * Name,TArray<FPluginReferenceDescriptor> & OutPlugins,FText * OutFailReason)
```

Возвращает результат UE::Projects::Private::ReadArrayFromDefaultJson с аргументами Object, Name, OutPlugins, OutFailReason. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 199–202

```
201 Возвращает UE::Projects::Private::ReadArrayFromDefaultJson(Object, Name, OutPlugins, OutFailReason)
```

<a id="sym-1512511"></a>

## FPluginReferenceDescriptor::ReadArray

Source/Runtime/Projects/Private/PluginReferenceDescriptor.cpp, строка 204 · function

```
bool FPluginReferenceDescriptor::ReadArray(const FJsonObject & Object,const TCHAR * Name,TArray<FPluginReferenceDescriptor> & OutPlugins,FText & OutFailReason)
```

Возвращает результат UE::Projects::Private::ReadArrayFromDefaultJson с аргументами Object, Name, OutPlugins, &OutFailReason. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 204–207

```
206 Возвращает UE::Projects::Private::ReadArrayFromDefaultJson(Object, Name, OutPlugins, &OutFailReason)
```

<a id="sym-1512512"></a>

## FPluginReferenceDescriptor::Write

Source/Runtime/Projects/Private/PluginReferenceDescriptor.cpp, строка 209 · function

```
void FPluginReferenceDescriptor::Write(TJsonWriter<> & Writer) const
```

AST · строки 209–223

```
211 Объявляет — TSharedPtr<FJsonObject> PluginRefJsonObject = MakeShared<FJsonObject>();
213 Ветка препроцессора — #if WITH_EDITOR
214   Если (CachedJson.IsValid())
216     Вызывает FJsonObject::Duplicate(/*Source=*/ CachedJson, /*Dest=*/ PluginRefJsonObject)
220 Вызывает UpdateJson(*PluginRefJsonObject)
222 Вызывает FJsonSerializer::Serialize(PluginRefJsonObject.ToSharedRef(), Writer)
```

<a id="sym-1512513"></a>

## FPluginReferenceDescriptor::UpdateJson

Source/Runtime/Projects/Private/PluginReferenceDescriptor.cpp, строка 225 · function

```
void FPluginReferenceDescriptor::UpdateJson(FJsonObject & JsonObject) const
```

AST · строки 225–410

```
227 Вызывает JsonObject.SetStringField(TEXT("Name"), Name)
228 Вызывает JsonObject.SetBoolField(TEXT("Enabled"), bEnabled)
230 Если (bActivate)
232   Вызывает JsonObject.SetBoolField(TEXT("Activate"), bActivate)
234 Иначе
236   Вызывает JsonObject.RemoveField(TEXT("Activate"))
239 Если (bEnabled && bOptional)
241   Вызывает JsonObject.SetBoolField(TEXT("Optional"), bOptional)
243 Иначе
245   Вызывает JsonObject.RemoveField(TEXT("Optional"))
248 Если (Description.Len() > 0)
250   Вызывает JsonObject.SetStringField(TEXT("Description"), Description)
252 Иначе
254   Вызывает JsonObject.RemoveField(TEXT("Description"))
257 Если (MarketplaceURL.Len() > 0)
259   Вызывает JsonObject.SetStringField(TEXT("MarketplaceURL"), MarketplaceURL)
261 Иначе
263   Вызывает JsonObject.RemoveField(TEXT("MarketplaceURL"))
266 Если (PlatformAllowList.Num() > 0)
268   Объявляет — TArray<TSharedPtr<FJsonValue>> PlatformAllowListValues;
269   Перебор — for (const FString& Platform : PlatformAllowList)
271     Вызывает PlatformAllowListValues.Add(MakeShareable(new FJsonValueString(Platform)))
273   Вызывает JsonObject.SetArrayField(TEXT("PlatformAllowList"), PlatformAllowListValues)
275 Иначе
277   Вызывает JsonObject.RemoveField(TEXT("PlatformAllowList"))
280 Если (PlatformDenyList.Num() > 0)
282   Объявляет — TArray<TSharedPtr<FJsonValue>> PlatformDenyListValues;
283   Перебор — for (const FString& Platform : PlatformDenyList)
285     Вызывает PlatformDenyListValues.Add(MakeShareable(new FJsonValueString(Platform)))
287   Вызывает JsonObject.SetArrayField(TEXT("PlatformDenyList"), PlatformDenyListValues)
289 Иначе
291   Вызывает JsonObject.RemoveField(TEXT("PlatformDenyList"))
294 Если (TargetConfigurationAllowList.Num() > 0)
296   Объявляет — TArray<TSharedPtr<FJsonValue>> TargetConfigurationAllowListValues;
297   Перебор — for (EBuildConfiguration Config : TargetConfigurationAllowList)
299     Вызывает TargetConfigurationAllowListValues.Add(MakeShareable(new FJsonValueString(LexToString(Config))))
301   Вызывает JsonObject.SetArrayField(TEXT("TargetConfigurationAllowList"), TargetConfigurationAllowListValues)
303 Иначе
305   Вызывает JsonObject.RemoveField(TEXT("TargetConfigurationAllowList"))
308 Если (TargetConfigurationDenyList.Num() > 0)
310   Объявляет — TArray<TSharedPtr<FJsonValue>> TargetConfigurationDenyListValues;
311   Перебор — for (EBuildConfiguration Config : TargetConfigurationDenyList)
313     Вызывает TargetConfigurationDenyListValues.Add(MakeShareable(new FJsonValueString(LexToString(Config))))
315   Вызывает JsonObject.SetArrayField(TEXT("TargetConfigurationDenyList"), TargetConfigurationDenyListValues)
317 Иначе
319   Вызывает JsonObject.RemoveField(TEXT("TargetConfigurationDenyList"))
322 Если (TargetAllowList.Num() > 0)
324   Объявляет — TArray<TSharedPtr<FJsonValue>> TargetAllowListValues;
325   Перебор — for (EBuildTargetType Target : TargetAllowList)
327     Вызывает TargetAllowListValues.Add(MakeShareable(new FJsonValueString(LexToString(Target))))
329   Вызывает JsonObject.SetArrayField(TEXT("TargetAllowList"), TargetAllowListValues)
331 Иначе
333   Вызывает JsonObject.RemoveField(TEXT("TargetAllowList"))
336 Если (TargetDenyList.Num() > 0)
338   Объявляет — TArray<TSharedPtr<FJsonValue>> TargetDenyListValues;
339   Перебор — for (EBuildTargetType Target : TargetDenyList)
341     Вызывает TargetDenyListValues.Add(MakeShareable(new FJsonValueString(LexToString(Target))))
343   Вызывает JsonObject.SetArrayField(TEXT("TargetDenyList"), TargetDenyListValues)
345 Иначе
347   Вызывает JsonObject.RemoveField(TEXT("TargetDenyList"))
350 Если (TargetsToExplicitlyLoad.Num() > 0)
352   Объявляет — TArray<TSharedPtr<FJsonValue>> TargetsToExplicitlyLoadValues;
353   Перебор — for (EBuildTargetType Target : TargetsToExplicitlyLoad)
355     Вызывает TargetsToExplicitlyLoadValues.Add(MakeShareable(new FJsonValueString(LexToString(Target))))
357   Вызывает JsonObject.SetArrayField(TEXT("TargetsToExplicitlyLoad"), TargetsToExplicitlyLoadValues)
359 Иначе
361   Вызывает JsonObject.RemoveField(TEXT("TargetsToExplicitlyLoad"))
364 Если (SupportedTargetPlatforms.Num() > 0)
366   Объявляет — TArray<TSharedPtr<FJsonValue>> SupportedTargetPlatformValues;
367   Перебор — for (const FString& SupportedTargetPlatform : SupportedTargetPlatforms)
369     Вызывает SupportedTargetPlatformValues.Add(MakeShareable(new FJsonValueString(SupportedTargetPlatform)))
371   Вызывает JsonObject.SetArrayField(TEXT("SupportedTargetPlatforms"), SupportedTargetPlatformValues)
373 Иначе
375   Вызывает JsonObject.RemoveField(TEXT("SupportedTargetPlatforms"))
378 Если (bHasExplicitPlatforms)
380   Вызывает JsonObject.SetBoolField(TEXT("HasExplicitPlatforms"), bHasExplicitPlatforms)
382 Иначе
384   Вызывает JsonObject.RemoveField(TEXT("HasExplicitPlatforms"))
387 Если (bEnabled && RequestedVersion.IsSet())
389   Вызывает JsonObject.SetNumberField(TEXT("Version"), RequestedVersion.GetValue())
391 Иначе
393   Вызывает JsonObject.RemoveField(TEXT("Version"))
397 Вызывает JsonObject.RemoveField(TEXT("WhitelistPlatforms"))
398 Вызывает JsonObject.RemoveField(TEXT("BlacklistPlatforms"))
399 Вызывает JsonObject.RemoveField(TEXT("WhitelistTargetConfigurations"))
400 Вызывает JsonObject.RemoveField(TEXT("BlacklistTargetConfigurations"))
401 Вызывает JsonObject.RemoveField(TEXT("WhitelistTargets"))
402 Вызывает JsonObject.RemoveField(TEXT("BlacklistTargets"))
404 Ветка препроцессора — #if WITH_EDITOR
405   Перебор — for (const auto& KVP : AdditionalFieldsToWrite)
407     Вызывает JsonObject.SetField(KVP.Key, FJsonValue::Duplicate(KVP.Value))
```

<a id="sym-1512514"></a>

## FPluginReferenceDescriptor::WriteArray

Source/Runtime/Projects/Private/PluginReferenceDescriptor.cpp, строка 412 · function

```
void FPluginReferenceDescriptor::WriteArray(TJsonWriter<> & Writer,const TCHAR * ArrayName,const TArray<FPluginReferenceDescriptor> & Plugins)
```

AST · строки 412–425

```
414 Если (Plugins.Num() > 0)
416   Вызывает Writer.WriteArrayStart(ArrayName)
418   Перебор — for (const FPluginReferenceDescriptor& PluginRef : Plugins)
420     Вызывает PluginRef.Write(Writer)
423   Вызывает Writer.WriteArrayEnd()
```

<a id="sym-1512515"></a>

## FPluginReferenceDescriptor::UpdateArray

Source/Runtime/Projects/Private/PluginReferenceDescriptor.cpp, строка 427 · function

```
void FPluginReferenceDescriptor::UpdateArray(FJsonObject & JsonObject,const TCHAR * ArrayName,const TArray<FPluginReferenceDescriptor> & Plugins)
```

AST · строки 427–460

```
429 Операция — typedef FJsonObjectArrayUpdater<FPluginReferenceDescriptor, FString> FPluginRefJsonArrayUpdater;
431 Вызывает FPluginRefJsonArrayUpdater::Execute( JsonObject, ArrayName, Plugins, FPluginRefJsonArrayUpdater::FGetElementKey::CreateStatic(PluginReferenceDescriptor::GetPluginRefKey), FPluginRefJsonArrayUpdater::FTryGetJsonObjectKey::CreateStatic(PluginReferenceDescriptor::TryGetPluginRefJsonObjectKey), FPluginRefJsonArrayUpdater::FUpdateJsonObject::CreateStatic(PluginReferenceDescriptor::UpdatePluginRefJsonObject), FPluginRefJsonArrayUpdater::FSortArray::CreateLambda([&Plugins](TArray<TSharedPtr<FJsonValue>>& NewJsonValues) { // Sort the json array to match the same order as the plugin array. Without the sort, new entries are appended at the end for (int32 StartIndex = 0; StartIndex < Plugins.Num(); ++StartIndex) { const FString PluginRefKey = PluginReferenceDescriptor::GetPluginRefKey(Plugins[StartIndex]); for (int32 Index = StartIndex; Index < NewJsonValues.Num(); ++Index) { const TSharedPtr<FJsonObject>* ExistingJsonValueAsObject; if (NewJsonValues[Index]->TryGetObject(ExistingJsonValueAsObject)) { FString ElementKey; if (PluginReferenceDescriptor::TryGetPluginRefJsonObjectKey(**ExistingJsonValueAsObject, ElementKey)) { if (ElementKey == PluginRefKey) { NewJsonValues.Swap(StartIndex, Index); break; } } } } } }) )
```

<a id="sym-1512516"></a>

## FPluginReferenceDescriptor::UpdateArray::__anond9debf890102

Source/Runtime/Projects/Private/PluginReferenceDescriptor.cpp, строка 436 · function

```
FPluginReferenceDescriptor::UpdateArray::__anond9debf890102(TArray<TSharedPtr<FJsonValue>>& NewJsonValues)
```

Лямбда AST · строки 436–458

```
436 Захват лямбды — [&Plugins]
438 Цикл — for (int32 StartIndex = 0; StartIndex < Plugins.Num(); ++StartIndex)
440   Объявляет — const FString PluginRefKey = PluginReferenceDescriptor::GetPluginRefKey(Plugins[StartIndex]);
441   Цикл — for (int32 Index = StartIndex; Index < NewJsonValues.Num(); ++Index)
443     Объявляет — const TSharedPtr<FJsonObject>* ExistingJsonValueAsObject;
444     Если (NewJsonValues[Index]->TryGetObject(ExistingJsonValueAsObject))
446       Объявляет — FString ElementKey;
447       Если (PluginReferenceDescriptor::TryGetPluginRefJsonObjectKey(**ExistingJsonValueAsObject, ElementKey))
449         Если (ElementKey == PluginRefKey)
451           Вызывает NewJsonValues.Swap(StartIndex, Index)
452           Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1512517"></a>

## FPluginReferenceDescriptor::GetAdditionalStringField

Source/Runtime/Projects/Private/PluginReferenceDescriptor.cpp, строка 463 · function

```
bool FPluginReferenceDescriptor::GetAdditionalStringField(const FString & Key,FString & OutValue) const
```

AST · строки 463–488

```
465 Если (const TSharedPtr<FJsonValue>* ValuePtr = AdditionalFieldsToWrite.Find(Key))
467   Объявляет — const TSharedPtr<FJsonValue>& Value = *ValuePtr;
468   Если (Value && Value->Type == EJson::String)
470     Записывает в OutValue значение Value->AsString()
471     Возвращает true
475 Если (CachedJson)
477   Если (TSharedPtr<FJsonValue> Value = CachedJson->TryGetField(Key))
479     Если (Value->Type == EJson::String)
481       Записывает в OutValue значение Value->AsString()
482       Возвращает true
487 Возвращает false
```

<a id="sym-1512518"></a>

## FProjectDescriptor::FProjectDescriptor

Source/Runtime/Projects/Private/ProjectDescriptor.cpp, строка 16 · function

```
FProjectDescriptor::FProjectDescriptor()
```

AST · строки 16–22

```
18 Записывает в FileVersion значение EProjectDescriptorVersion::Latest
19 Записывает в EpicSampleNameHash значение 0
20 Записывает в bIsEnterpriseProject значение false
21 Записывает в bDisableEnginePluginsByDefault значение false
```

<a id="sym-1512519"></a>

## FProjectDescriptor::Sign

Source/Runtime/Projects/Private/ProjectDescriptor.cpp, строка 24 · function

```
void FProjectDescriptor::Sign(const FString & FilePath)
```

AST · строки 24–27

```
26 Записывает в EpicSampleNameHash значение GetTypeHash(FPaths::GetCleanFilename(FilePath))
```

<a id="sym-1512520"></a>

## FProjectDescriptor::IsSigned

Source/Runtime/Projects/Private/ProjectDescriptor.cpp, строка 29 · function

```
bool FProjectDescriptor::IsSigned(const FString & FilePath) const
```

AST · строки 29–32

```
31 Возвращает EpicSampleNameHash == GetTypeHash(FPaths::GetCleanFilename(FilePath))
```

<a id="sym-1512521"></a>

## FProjectDescriptor::FindPluginReferenceIndex

Source/Runtime/Projects/Private/ProjectDescriptor.cpp, строка 34 · function

```
int32 FProjectDescriptor::FindPluginReferenceIndex(const FString & PluginName) const
```

AST · строки 34–44

```
36 Цикл — for(int32 Idx = 0; Idx < Plugins.Num(); Idx++)
38   Если (Plugins[Idx].Name == PluginName)
40     Возвращает Idx
43 Возвращает INDEX_NONE
```

<a id="sym-1512522"></a>

## FProjectDescriptor::UpdateSupportedTargetPlatforms

Source/Runtime/Projects/Private/ProjectDescriptor.cpp, строка 46 · function

```
void FProjectDescriptor::UpdateSupportedTargetPlatforms(const FName & InPlatformName,bool bIsSupported)
```

AST · строки 46–56

```
48 Если ( bIsSupported )
50   Вызывает TargetPlatforms.AddUnique(InPlatformName)
52 Иначе
54   Вызывает TargetPlatforms.Remove(InPlatformName)
```

<a id="sym-1512523"></a>

## FProjectDescriptor::Load

Source/Runtime/Projects/Private/ProjectDescriptor.cpp, строка 58 · function

```
bool FProjectDescriptor::Load(const FString & FileName,FText & OutFailReason)
```

AST с фрагментами · строки 58–94

```
60 Вызывает SCOPED_BOOT_TIMING("FProjectDescriptor::Load")
63 Объявляет — FString FileContents;
64 Если (!FFileHelper::LoadFileToString(FileContents, *FileName))
68   Записывает в OutFailReason значение FText::FromString(FString::Printf(TEXT("Failed to open descriptor file %s"), *FileName))
69   Возвращает false
73 Объявляет — TArray<TCHAR> Characters = MoveTemp(FileContents.GetCharArray());
74 Объявляет — TValueOrError<UE::Json::FDocument, UE::Json::FParseError> ParseResult = UE::Json::ParseInPlace(Characters);
76 Если (ParseResult.HasError())
79   Вызывает ensure(FFileHelper::LoadFileToString(FileContents, *FileName))
83   Записывает в OutFailReason значение FText::FromString(FString::Printf(TEXT("Failed to read file %s: %s"), *FileName, *ParseResult.GetError().CreateMessage(FileContents)))
84   Возвращает false
87 Объявляет — TOptional<UE::Json::FConstObject> RootObject = UE::Json::GetRootObject(ParseResult.GetValue());
88 Если (!RootObject.IsSet())
90   Возвращает false
93 Возвращает Read(*RootObject, FPaths::GetPath(FileName), OutFailReason)
```

<a id="sym-1512524"></a>

## FProjectDescriptor::Read

Source/Runtime/Projects/Private/ProjectDescriptor.cpp, строка 96 · function

```
bool FProjectDescriptor::Read(const UE::Json::FConstObject Object,const FString & PathToProject,FText & OutFailReason)
```

AST с фрагментами · строки 96–230

```
98 Вызывает SCOPED_BOOT_TIMING("FProjectDescriptor::Read")
100 Объявляет — using namespace UE::Json;
101 Объявляет — using namespace UE::Projects::Private;
104 Объявляет — int32 FileVersionInt32 = (int32)EProjectDescriptorVersion::Invalid;
105 Если (!TryGetNumberField(Object, TEXT("FileVersion"), FileVersionInt32))
107   Если (!TryGetNumberField(Object, TEXT("ProjectFileVersion"), FileVersionInt32))
109     Записывает в OutFailReason значение LOCTEXT("InvalidProjectFileVersion", "File does not have a valid 'FileVersion' number.")
110     Возвращает false
115 Записывает в FileVersion значение (EProjectDescriptorVersion::Type)FileVersionInt32
116 Если ( FileVersion <= EProjectDescriptorVersion::Invalid || FileVersion > EProjectDescriptorVersion::Latest )
118   Объявляет — FText ReadVersionText = FText::FromString( FString::Printf( TEXT( "%d" ), (int32)FileVersion ) );
119   Объявляет — FText LatestVersionText = FText::FromString( FString::Printf( TEXT( "%d" ), (int32)EProjectDescriptorVersion::Latest ) );
120   Записывает в OutFailReason значение FText::Format( LOCTEXT("ProjectFileVersionTooLarge", "File appears to be in a newer version ({0}) of the file format that we can load (max version: {1})."), ReadVersionText, LatestVersionText)
121   Возвращает false
125 Вызывает TryGetStringField(Object, TEXT("EngineAssociation"), EngineAssociation)
126 Вызывает TryGetStringField(Object, TEXT("Category"), Category)
127 Вызывает TryGetStringField(Object, TEXT("Description"), Description)
128 Вызывает TryGetBoolField(Object, TEXT("Enterprise"), bIsEnterpriseProject)
129 Вызывает TryGetBoolField(Object, TEXT("DisableEnginePluginsByDefault"), bDisableEnginePluginsByDefault)
131 Ветка препроцессора — #if WITH_EDITOR
132   Вызывает ModuleNamesCache.Reset()
135 Если (TOptional<FText> ReadModulesError = ReadArray(Object, TEXT("Modules"), Modules))
137   Записывает в OutFailReason значение *ReadModulesError
138   Возвращает false
141 Если (TOptional<FText> ReadPluginsError = ReadArray(Object, TEXT("Plugins"), Plugins))
143   Записывает в OutFailReason значение *ReadPluginsError
144   Возвращает false
148 Объявляет — TArray<FString> AdditionalPluginDirectoriesValue;
149 Если (TryGetStringArrayField(Object, TEXT("AdditionalPluginDirectories"), AdditionalPluginDirectoriesValue))
151   Ветка препроцессора — #if WITH_EDITOR || (IS_PROGRAM && WITH_PLUGIN_SUPPORT)
152     Перебор — for (FString& AdditionalPluginDir : AdditionalPluginDirectoriesValue)
154       Если (FPaths::IsRelative(AdditionalPluginDir))
156         Записывает в AdditionalPluginDir значение IFileManager::Get().ConvertToAbsolutePathForExternalAppForWrite(*(PathToProject / AdditionalPluginDir))
158       Вызывает AddPluginDirectory(AdditionalPluginDir)
163   Если (FPlatformProperties::RequiresCookedData() && AdditionalPluginDirectoriesValue.Num() > 0)
165     Вызывает AdditionalPluginDirectories.Empty()
166     Объявляет — FString RemappedDir = FPaths::ProjectDir() / TEXT("../RemappedPlugins/");
167     Если (FPaths::IsRelative(RemappedDir))
169       Записывает в RemappedDir значение IFileManager::Get().ConvertToAbsolutePathForExternalAppForWrite(*RemappedDir)
171     Вызывает AddPluginDirectory(RemappedDir)
175 Ветка препроцессора — #if WITH_EDITOR
177   Объявляет — TArray<FString> AdditionalRootDirectoriesValue;
178   Если (TryGetStringArrayField(Object, TEXT("AdditionalRootDirectories"), AdditionalRootDirectoriesValue))
180     Перебор — for (FString& AdditionalRoot : AdditionalRootDirectoriesValue)
182       Если (FPaths::IsRelative(AdditionalRoot))
184         Записывает в AdditionalRoot значение IFileManager::Get().ConvertToAbsolutePathForExternalAppForWrite(*(PathToProject / AdditionalRoot))
186       Вызывает AddRootDirectory(AdditionalRoot)
192 Вызывает TryGetStringArrayField(Object, TEXT("TargetPlatforms"), TargetPlatforms)
198 Если (TargetPlatforms.Num() > 0)
200   Объявляет — TArray<FString> ExtendedPlatforms;
201   Вызывает IFileManager::Get().IterateDirectory(*(FPaths::Combine(PathToProject, TEXT("Platforms"))), [&ExtendedPlatforms](const TCHAR* InFilenameOrDirectory, const bool bInIsDirectory) -> bool { if (bInIsDirectory) { FString LastDirectory = FPaths::GetBaseFilename(FString(InFilenameOrDirectory)); ExtendedPlatforms.Emplace(LastDirectory); } return true; })
211   Объявляет — const TMap<FName, FDataDrivenPlatformInfo>& AllPlatformInfos = FDataDrivenPlatformInfoRegistry::GetAllPlatformInfos();
212   Перебор — for (const FString& ExtendedPlatform : ExtendedPlatforms)
214     Объявляет — FName PlatformName(*ExtendedPlatform);
215     Если (AllPlatformInfos.Contains(PlatformName))
217       Вызывает TargetPlatforms.AddUnique(PlatformName)
223 Вызывает TryGetNumberField(Object, TEXT("EpicSampleNameHash"), EpicSampleNameHash)
226 Записывает в PreBuildSteps значение ReadCustomBuildSteps(Object, TEXT("PreBuildSteps"))
227 Записывает в PostBuildSteps значение ReadCustomBuildSteps(Object, TEXT("PostBuildSteps"))
229 Возвращает true
```

<a id="sym-1512525"></a>

## FProjectDescriptor::Read::__anon99b0a8e20102

Source/Runtime/Projects/Private/ProjectDescriptor.cpp, строка 202 · function

```
bool FProjectDescriptor::Read::__anon99b0a8e20102(const TCHAR* InFilenameOrDirectory, const bool bInIsDirectory)
```

Лямбда AST · строки 202–209

```
201 Захват лямбды — [&ExtendedPlatforms]
203 Если (bInIsDirectory)
205   Объявляет — FString LastDirectory = FPaths::GetBaseFilename(FString(InFilenameOrDirectory));
206   Вызывает ExtendedPlatforms.Emplace(LastDirectory)
208 Возвращает true
```

<a id="sym-1512526"></a>

## FProjectDescriptor::Read

Source/Runtime/Projects/Private/ProjectDescriptor.cpp, строка 232 · function

```
bool FProjectDescriptor::Read(const FJsonObject & Object,const FString & PathToProject,FText & OutFailReason)
```

AST · строки 232–241

```
234 Возвращает UE::Projects::Private::ReadFromDefaultJsonHelper( Object, [&PathToProject, &OutFailReason, this](UE::Json::FConstObject Object) { return this->Read(Object, PathToProject, OutFailReason); } )
```

<a id="sym-1512527"></a>

## FProjectDescriptor::Read::__anon99b0a8e20202

Source/Runtime/Projects/Private/ProjectDescriptor.cpp, строка 237 · function

```
FProjectDescriptor::Read::__anon99b0a8e20202(UE::Json::FConstObject Object)
```

Лямбда AST · строки 237–239

```
236 Захват лямбды — [&PathToProject, &OutFailReason, this]
238 Возвращает this->Read(Object, PathToProject, OutFailReason)
```

<a id="sym-1512528"></a>

## FProjectDescriptor::Save

Source/Runtime/Projects/Private/ProjectDescriptor.cpp, строка 243 · function

```
bool FProjectDescriptor::Save(const FString & FileName,FText & OutFailReason)
```

AST · строки 243–267

```
245 Если (IProjectManager::Get().IsSuppressingProjectFileWrite())
247   Записывает в OutFailReason значение FText::Format( LOCTEXT("FailedToWriteOutputFileSuppressed", "Failed to write output file '{0}'. Project file saving is suppressed."), FText::FromString(FileName) )
248   Возвращает false
252 Объявляет — FString Text;
253 Объявляет — TSharedRef< TJsonWriter<> > Writer = TJsonWriterFactory<>::Create(&Text);
254 Вызывает Write(Writer.Get(), FPaths::GetPath(FileName))
255 Вызывает Writer->Close()
258 Если ( FFileHelper::SaveStringToFile(Text, *FileName) )
260   Возвращает true
262 Иначе
264   Записывает в OutFailReason значение FText::Format( LOCTEXT("FailedToWriteOutputFile", "Failed to write output file '{0}'. Perhaps the file is Read-Only?"), FText::FromString(FileName) )
265   Возвращает false
```

<a id="sym-1512529"></a>

## FProjectDescriptor::Write

Source/Runtime/Projects/Private/ProjectDescriptor.cpp, строка 269 · function

```
void FProjectDescriptor::Write(TJsonWriter<> & Writer,const FString & PathToProject) const
```

AST · строки 269–348

```
271 Вызывает Writer.WriteObjectStart()
274 Вызывает Writer.WriteValue(TEXT("FileVersion"), EProjectDescriptorVersion::Latest)
275 Вызывает Writer.WriteValue(TEXT("EngineAssociation"), EngineAssociation)
276 Вызывает Writer.WriteValue(TEXT("Category"), Category)
277 Вызывает Writer.WriteValue(TEXT("Description"), Description)
279 Если (bDisableEnginePluginsByDefault)
281   Вызывает Writer.WriteValue(TEXT("DisableEnginePluginsByDefault"), bDisableEnginePluginsByDefault)
285 Если (bIsEnterpriseProject)
287   Вызывает Writer.WriteValue(TEXT("Enterprise"), bIsEnterpriseProject)
291 Вызывает FModuleDescriptor::WriteArray(Writer, TEXT("Modules"), Modules)
294 Вызывает FPluginReferenceDescriptor::WriteArray(Writer, TEXT("Plugins"), Plugins)
297 Если (AdditionalPluginDirectories.Num() > 0)
299   Вызывает Writer.WriteArrayStart(TEXT("AdditionalPluginDirectories"))
300   Перебор — for (const FString& Dir : AdditionalPluginDirectories)
303     Вызывает Writer.WriteValue(MakePathRelativeToProject(Dir, PathToProject))
305   Вызывает Writer.WriteArrayEnd()
309 Если (AdditionalRootDirectories.Num() > 0)
311   Вызывает Writer.WriteArrayStart(TEXT("AdditionalRootDirectories"))
312   Перебор — for (const FString& Dir : AdditionalRootDirectories)
315     Вызывает Writer.WriteValue(MakePathRelativeToProject(Dir, PathToProject))
317   Вызывает Writer.WriteArrayEnd()
321 Если (TargetPlatforms.Num() > 0)
323   Вызывает Writer.WriteArrayStart(TEXT("TargetPlatforms"))
324   Цикл — for(int Idx = 0; Idx < TargetPlatforms.Num(); Idx++)
326     Вызывает Writer.WriteValue(TargetPlatforms[Idx].ToString())
328   Вызывает Writer.WriteArrayEnd()
332 Если (EpicSampleNameHash != 0)
334   Вызывает Writer.WriteValue(TEXT("EpicSampleNameHash"), FString::Printf(TEXT("%u"), EpicSampleNameHash))
338 Если (!PreBuildSteps.IsEmpty())
340   Вызывает PreBuildSteps.Write(Writer, TEXT("PreBuildSteps"))
342 Если (!PostBuildSteps.IsEmpty())
344   Вызывает PostBuildSteps.Write(Writer, TEXT("PostBuildSteps"))
347 Вызывает Writer.WriteObjectEnd()
```

<a id="sym-1512530"></a>

## FProjectDescriptor::GetExtension

Source/Runtime/Projects/Private/ProjectDescriptor.cpp, строка 350 · function

```
FString FProjectDescriptor::GetExtension()
```

AST · строки 350–354

```
352 Объявляет — static const FString ProjectExtension("uproject");
353 Возвращает ProjectExtension
```

<a id="sym-1512531"></a>

## FProjectDescriptor::MakePathRelativeToProject

Source/Runtime/Projects/Private/ProjectDescriptor.cpp, строка 357 · function

```
const FString FProjectDescriptor::MakePathRelativeToProject(const FString & Dir,const FString & PathToProject) const
```

AST · строки 357–364

```
359 Объявляет — FString ProjectDir = IFileManager::Get().ConvertToAbsolutePathForExternalAppForWrite(*(PathToProject / TEXT("")));
360 Вызывает FPaths::MakePlatformFilename(ProjectDir)
361 Объявляет — FString ModifiedDir(Dir);
362 Вызывает FPaths::MakePathRelativeTo(ModifiedDir, *ProjectDir)
363 Возвращает ModifiedDir
```

<a id="sym-1512532"></a>

## FProjectDescriptor::AddPluginDirectory

Source/Runtime/Projects/Private/ProjectDescriptor.cpp, строка 366 · function

```
bool FProjectDescriptor::AddPluginDirectory(const FString & Dir)
```

AST · строки 366–386

```
368 Ветка препроцессора — #if WITH_EDITOR
369   Если (!ensureMsgf(!FPaths::IsRelative(Dir), TEXT("Cannot add plugin directory: %s is not an absolute path"), *Dir))
371     Возвращает false
374 Если (Dir.StartsWith(IFileManager::Get().ConvertToAbsolutePathForExternalAppForWrite(*FPaths::ProjectPluginsDir())) || Dir.StartsWith(IFileManager::Get().ConvertToAbsolutePathForExternalAppForWrite(*FPaths::EnginePluginsDir())))
377   Возвращает false
380 Если (!AdditionalPluginDirectories.Contains(Dir))
382   Вызывает AdditionalPluginDirectories.Add(Dir)
383   Возвращает true
385 Возвращает false
```

<a id="sym-1512533"></a>

## FProjectDescriptor::RemovePluginDirectory

Source/Runtime/Projects/Private/ProjectDescriptor.cpp, строка 388 · function

```
bool FProjectDescriptor::RemovePluginDirectory(const FString & Dir)
```

AST · строки 388–395

```
390 Если (!ensureMsgf(!FPaths::IsRelative(Dir), TEXT("Cannot remove plugin directory: %s is not an absolute path"), *Dir))
392   Возвращает false
394 Возвращает AdditionalPluginDirectories.RemoveSingle(Dir) > 0
```

<a id="sym-1512534"></a>

## FProjectDescriptor::AddRootDirectory

Source/Runtime/Projects/Private/ProjectDescriptor.cpp, строка 397 · function

```
bool FProjectDescriptor::AddRootDirectory(const FString & Dir)
```

AST · строки 397–415

```
399 Если (!ensureMsgf(!FPaths::IsRelative(Dir), TEXT("Cannot add root directory: %s is not an absolute path"), *Dir))
401   Возвращает false
403 Если (Dir.StartsWith(IFileManager::Get().ConvertToAbsolutePathForExternalAppForWrite(*FPaths::EngineDir())) || Dir.StartsWith(IFileManager::Get().ConvertToAbsolutePathForExternalAppForWrite(*FPaths::ProjectDir())))
406   Возвращает false
409 Если (!AdditionalRootDirectories.Contains(Dir))
411   Вызывает AdditionalRootDirectories.Add(Dir)
412   Возвращает true
414 Возвращает false
```

<a id="sym-1512535"></a>

## FProjectDescriptor::RemoveRootDirectory

Source/Runtime/Projects/Private/ProjectDescriptor.cpp, строка 417 · function

```
bool FProjectDescriptor::RemoveRootDirectory(const FString & Dir)
```

AST · строки 417–424

```
419 Если (!ensureMsgf(!FPaths::IsRelative(Dir), TEXT("Cannot remove root directory: %s is not an absolute path"), *Dir))
421   Возвращает false
423 Возвращает AdditionalRootDirectories.RemoveSingle(Dir) > 0
```

<a id="sym-1512536"></a>

## FProjectDescriptor::HasModule

Source/Runtime/Projects/Private/ProjectDescriptor.cpp, строка 427 · function

```
bool FProjectDescriptor::HasModule(FName ModuleName) const
```

AST · строки 427–440

```
429 Если (ModuleNamesCache.Num() != Modules.Num())
431   Вызывает ModuleNamesCache.Reset()
432   Вызывает ModuleNamesCache.Reserve(Modules.Num())
433   Перебор — for (const FModuleDescriptor& Module : Modules)
435     Вызывает ModuleNamesCache.Add(Module.Name)
437   Вызывает ensure(ModuleNamesCache.Num() == Modules.Num())
439 Возвращает ModuleNamesCache.Contains(ModuleName)
```

<a id="sym-1512537"></a>

## FProjectEditorRecord::Load

Source/Runtime/Projects/Private/ProjectEditorRecords.cpp, строка 32 · function

```
FProjectEditorRecord FProjectEditorRecord::Load()
```

AST · строки 32–49

```
34 Объявляет — FProjectEditorRecord Records;
35 Объявляет — FString FileContents;
36 Если (!FFileHelper::LoadFileToString(FileContents, *GetFileLocation()))
38   Записывает в Records.ProjectEditorJson значение MakeShared<FJsonObject>()
39   Возвращает Records
42 Объявляет — TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(FileContents);
43 Если (!FJsonSerializer::Deserialize(Reader, Records.ProjectEditorJson) || !Records.ProjectEditorJson.IsValid())
45   Записывает в Records.ProjectEditorJson значение MakeShared<FJsonObject>()
48 Возвращает Records
```

<a id="sym-1512538"></a>

## FProjectEditorRecord::Save

Source/Runtime/Projects/Private/ProjectEditorRecords.cpp, строка 51 · function

```
bool FProjectEditorRecord::Save()
```

AST · строки 51–68

```
53 Вызывает PruneOldEntries(ProjectEditorJson)
54 Объявляет — FString FileContents;
56 Объявляет — TSharedRef<TJsonWriter<>> Writer = TJsonWriterFactory<>::Create(&FileContents);
57 Если (!FJsonSerializer::Serialize(ProjectEditorJson.ToSharedRef(), Writer))
59   Возвращает false
62 Если (!FFileHelper::SaveStringToFile(FileContents, *GetFileLocation()))
64   Возвращает false
67 Возвращает true
```

<a id="sym-1512539"></a>

## FProjectEditorRecord::FindOrAddProperty

Source/Runtime/Projects/Private/ProjectEditorRecords.cpp, строка 70 · function

```
const TSharedPtr<FJsonObject> FProjectEditorRecord::FindOrAddProperty(const FString & InProperty)
```

AST · строки 70–85

```
72 Если (GIsEditor && !IsRunningCommandlet())
74   Если (!ProjectEditorJson->HasTypedField(InProperty, EJson::Object))
76     Вызывает ProjectEditorJson->SetObjectField(InProperty, MakeShared<FJsonObject>())
79   Объявляет — const TSharedPtr<FJsonObject>& Field = ProjectEditorJson->GetObjectField(InProperty);
80   Вызывает Field->SetStringField(FProjectEditorRecord::TimestampProperty, FDateTime::UtcNow().ToString())
81   Возвращает Field
84 Возвращает nullptr
```

<a id="sym-1512540"></a>

## FProjectEditorRecord::MakeDefaultProperties

Source/Runtime/Projects/Private/ProjectEditorRecords.cpp, строка 87 · function

```
TSharedPtr<FJsonObject> FProjectEditorRecord::MakeDefaultProperties()
```

AST · строки 87–94

```
89 Объявляет — TSharedPtr<FJsonObject> JsonProperties = MakeShared<FJsonObject>();
90 Вызывает JsonProperties->SetStringField(FProjectEditorRecord::EngineLocationProperty, FPlatformProcess::ExecutablePath())
91 Вызывает JsonProperties->SetStringField(FProjectEditorRecord::BaseDirProperty, FPlatformProcess::BaseDir())
92 Вызывает JsonProperties->SetStringField(FProjectEditorRecord::TimestampProperty, FDateTime::UtcNow().ToString())
93 Возвращает JsonProperties
```

<a id="sym-1512541"></a>

## FProjectEditorRecord::QueueUpdate

Source/Runtime/Projects/Private/ProjectEditorRecords.cpp, строка 96 · function

```
void FProjectEditorRecord::QueueUpdate(TUniqueFunction<void (FProjectEditorRecord &)> && InUpdateFunction)
```

AST · строки 96–124

```
98 Если (GIsEditor && !IsRunningCommandlet())
100   Объявляет — TUniqueFunction<void()> Task = [Update = MoveTemp(InUpdateFunction)]() { FSystemWideCriticalSection SystemMutex(TEXT("ProjectEditorRecords"), FTimespan::FromMinutes(1)); FProjectEditorRecord AssociationFile = FProjectEditorRecord::Load(); Update(AssociationFile); AssociationFile.Save(); };
108   Если (FTaskGraphInterface::IsRunning())
110     Если (AsyncUpdateTask)
112       Записывает в AsyncUpdateTask значение FFunctionGraphTask::CreateAndDispatchWhenReady(MoveTemp(Task), TStatId(), AsyncUpdateTask)
114     Иначе
116       Записывает в AsyncUpdateTask значение FFunctionGraphTask::CreateAndDispatchWhenReady(MoveTemp(Task), TStatId())
119   Иначе
121     Вызывает Task()
```

<a id="sym-1512542"></a>

## FProjectEditorRecord::QueueUpdate::__anon14a596fc0102

Source/Runtime/Projects/Private/ProjectEditorRecords.cpp, строка 101 · function

```
FProjectEditorRecord::QueueUpdate::__anon14a596fc0102()
```

Лямбда AST · строки 101–106

```
100 Захват лямбды — [Update = MoveTemp(InUpdateFunction)]
102 Объявляет — FSystemWideCriticalSection SystemMutex(TEXT("ProjectEditorRecords"), FTimespan::FromMinutes(1));
103 Объявляет — FProjectEditorRecord AssociationFile = FProjectEditorRecord::Load();
104 Вызывает Update(AssociationFile)
105 Вызывает AssociationFile.Save()
```

<a id="sym-1512543"></a>

## FProjectEditorRecord::TearDown

Source/Runtime/Projects/Private/ProjectEditorRecords.cpp, строка 126 · function

```
void FProjectEditorRecord::TearDown()
```

AST · строки 126–136

```
128 Если (AsyncUpdateTask)
130   Если (FTaskGraphInterface::IsRunning())
132     Вызывает FTaskGraphInterface::Get().WaitUntilTaskCompletes(AsyncUpdateTask)
134   Вызывает AsyncUpdateTask.SafeRelease()
```

<a id="sym-1512544"></a>

## FProjectEditorRecord::PruneOldEntries

Source/Runtime/Projects/Private/ProjectEditorRecords.cpp, строка 138 · function

```
void FProjectEditorRecord::PruneOldEntries(const TSharedPtr<FJsonObject> & JsonObject)
```

AST · строки 138–172

```
140 Объявляет — TArray<FString> KeysToRemove;
141 Перебор — for (const TPair<FJsonObject::FStringType, TSharedPtr<FJsonValue>>& Field : JsonObject->Values)
144   Если (Field.Value->Type != EJson::Object)
146     Переходит к следующей итерации — continue;
149   Объявляет — TSharedPtr<FJsonObject>* ProjectInfo;
150   Объявляет — FString TimestampStr;
151   Объявляет — FDateTime Timestamp;
153   Если (!Field.Value->TryGetObject(ProjectInfo) || !(*ProjectInfo)->TryGetStringField(FProjectEditorRecord::TimestampProperty, TimestampStr) || !FDateTime::Parse(TimestampStr, Timestamp) || (Timestamp - FDateTime::UtcNow()).GetTotalDays() > DaysToKeepRecords)
159     Вызывает KeysToRemove.Add(FString(Field.Key))
161   Иначе
164     Вызывает PruneOldEntries(Field.Value->AsObject())
168 Перебор — for (const FString& Key : KeysToRemove)
170   Вызывает ProjectEditorJson->RemoveField(Key)
```

<a id="sym-1512545"></a>

## FProjectEditorRecord::GetFileLocation

Source/Runtime/Projects/Private/ProjectEditorRecords.cpp, строка 174 · function

```
const FString FProjectEditorRecord::GetFileLocation()
```

AST · строки 174–183

```
176 Объявляет — FString FileLocation = ProjectEditorRecords::CVarProjectEngineLocationFile->GetString();
177 Если (FileLocation.IsEmpty())
179   Записывает в FileLocation значение FPaths::Combine(FPlatformProcess::UserSettingsDir(), *FApp::GetEpicProductIdentifier(), TEXT("Editor"), "ProjectEditorRecords.json")
182 Возвращает FileLocation
```

<a id="sym-1512546"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Projects/Private/ProjectManager.cpp, строка 14 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogProjectManager,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1512547"></a>

## FProjectManager::FProjectManager

Source/Runtime/Projects/Private/ProjectManager.cpp, строка 18 · function

```
FProjectManager::FProjectManager()
```

AST · строки 18–21

```
19 Инициализирует — : bIsCurrentProjectDirty(false)
20 Пустое тело функции.
```

<a id="sym-1512548"></a>

## FProjectManager::GetCurrentProject

Source/Runtime/Projects/Private/ProjectManager.cpp, строка 23 · function

```
const FProjectDescriptor * FProjectManager::GetCurrentProject() const
```

Возвращает результат CurrentProject.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает CurrentProject.Get()
```

<a id="sym-1512549"></a>

## FProjectManager::LoadProjectFile

Source/Runtime/Projects/Private/ProjectManager.cpp, строка 28 · function

```
bool FProjectManager::LoadProjectFile(const FString & InProjectFile)
```

AST · строки 28–49

```
31 Объявляет — FText FailureReason;
32 Объявляет — TSharedPtr<FProjectDescriptor> Descriptor = MakeShareable(new FProjectDescriptor());
33 Если (Descriptor->Load(InProjectFile, FailureReason))
36   Записывает в CurrentProject значение Descriptor
37   Вызывает CurrentProjectModuleContextInfos.Reset()
38   Возвращает true
41 Ветка препроцессора — #if PLATFORM_IOS
42   Объявляет — FString UpdatedMessage = FString::Printf(TEXT("%s\n%s"), *FailureReason.ToString(), TEXT("For troubleshooting, please go to https://docs.unrealengine.com/SharingAndReleasing/Mobile/iOS"));
43   Записывает в FailureReason значение FText::FromString(UpdatedMessage)
45 Вызывает UE_LOGF(LogProjectManager, Error, "%ls", *FailureReason.ToString())
46 Вызывает FMessageDialog::Open(EAppMsgType::Ok, FailureReason)
48 Возвращает false
```

<a id="sym-1512550"></a>

## FProjectManager::LoadModulesForProject

Source/Runtime/Projects/Private/ProjectManager.cpp, строка 51 · function

```
bool FProjectManager::LoadModulesForProject(const ELoadingPhase::Type LoadingPhase)
```

AST · строки 51–107

```
53 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("Loading Game Modules"), STAT_GameModule, STATGROUP_LoadTime)
55 Объявляет — bool bSuccess = true;
57 Если ( CurrentProject.IsValid() )
59   Объявляет — TMap<FName, EModuleLoadResult> ModuleLoadFailures;
60   Вызывает FModuleDescriptor::LoadModulesForPhase(LoadingPhase, CurrentProject->Modules, ModuleLoadFailures)
62   Если ( ModuleLoadFailures.Num() > 0 )
64     Объявляет — FText FailureMessage;
65     Цикл — for ( auto FailureIt = ModuleLoadFailures.CreateConstIterator(); FailureIt; ++FailureIt )
67       Объявляет — const EModuleLoadResult FailureReason = FailureIt.Value();
69       Если ( FailureReason != EModuleLoadResult::Success )
71         Объявляет — const FText TextModuleName = FText::FromName(FailureIt.Key());
73         Если ( FailureReason == EModuleLoadResult::FileNotFound )
75           Записывает в FailureMessage значение FText::Format( LOCTEXT("PrimaryGameModuleNotFound", "The game module '{0}' could not be found. Please ensure that this module exists and that it is compiled."), TextModuleName )
77         Иначе
77           Если ( FailureReason == EModuleLoadResult::FileIncompatible )
79             Записывает в FailureMessage значение FText::Format( LOCTEXT("PrimaryGameModuleIncompatible", "The game module '{0}' does not appear to be up to date. This may happen after updating the engine. Please recompile this module and try again."), TextModuleName )
81           Иначе
81             Если ( FailureReason == EModuleLoadResult::FailedToInitialize )
83               Записывает в FailureMessage значение FText::Format( LOCTEXT("PrimaryGameModuleFailedToInitialize", "The game module '{0}' could not be successfully initialized after it was loaded."), TextModuleName )
85             Иначе
85               Если ( FailureReason == EModuleLoadResult::CouldNotBeLoadedByOS )
87                 Записывает в FailureMessage значение FText::Format( LOCTEXT("PrimaryGameModuleCouldntBeLoaded", "The game module '{0}' could not be loaded. There may be an operating system error, the module may not be properly set up, or a plugin which has been included into the build has not been turned on."), TextModuleName )
89               Иначе
91                 Вызывает ensure(0)
92                 Записывает в FailureMessage значение FText::Format( LOCTEXT("PrimaryGameModuleGenericLoadFailure", "The game module '{0}' failed to load for an unspecified reason.  Please report this error."), TextModuleName )
96         Выходит из ближайшего цикла или switch — break;
100     Вызывает FMessageDialog::Open(EAppMsgType::Ok, FailureMessage)
101     Записывает в bSuccess значение false
105 Вызывает OnLoadingPhaseCompleteEvent.Broadcast(LoadingPhase, bSuccess)
106 Возвращает bSuccess
```

<a id="sym-1512551"></a>

## FProjectManager::SubstituteModule

Source/Runtime/Projects/Private/ProjectManager.cpp, строка 109 · function

```
bool FProjectManager::SubstituteModule(const FString & OriginalModuleName,const FString & NewModuleName)
```

AST · строки 109–125

```
111 Если (!CurrentProject.IsValid())
113   Возвращает false
115 Объявляет — const int ModuleCount = CurrentProject->Modules.Num();
116 Цикл — for (int32 Idx = 0; Idx < ModuleCount; Idx++)
118   Если (CurrentProject->Modules[Idx].Name.IsEqual(*OriginalModuleName))
120     Записывает в CurrentProject->Modules[Idx].Name значение FName(*NewModuleName)
121     Возвращает true
124 Возвращает false
```

<a id="sym-1512552"></a>

## FProjectManager::CheckModuleCompatibility

Source/Runtime/Projects/Private/ProjectManager.cpp, строка 129 · function

```
bool FProjectManager::CheckModuleCompatibility(TArray<FString> & OutIncompatibleModules)
```

AST · строки 129–132

```
131 Возвращает !CurrentProject.IsValid() || FModuleDescriptor::CheckModuleCompatibility(CurrentProject->Modules, OutIncompatibleModules)
```

<a id="sym-1512553"></a>

## FProjectManager::GetAutoLoadProjectFileName

Source/Runtime/Projects/Private/ProjectManager.cpp, строка 135 · function

```
const FString & FProjectManager::GetAutoLoadProjectFileName()
```

Границы Ctags · строки 135–139

```
137 Объявляет — static FString RecentProjectFileName = FPaths::Combine(*FPaths::GameAgnosticSavedDir(), TEXT("AutoLoadProject.txt"));
138 Возвращает RecentProjectFileName
```

<a id="sym-1512554"></a>

## FProjectManager::SignSampleProject

Source/Runtime/Projects/Private/ProjectManager.cpp, строка 141 · function

```
bool FProjectManager::SignSampleProject(const FString & FilePath,const FString & Category,FText & OutFailReason)
```

AST · строки 141–152

```
143 Объявляет — FProjectDescriptor Descriptor;
144 Если (!Descriptor.Load(FilePath, OutFailReason))
146   Возвращает false
149 Вызывает Descriptor.Sign(FilePath)
150 Записывает в Descriptor.Category значение Category
151 Возвращает Descriptor.Save(FilePath, OutFailReason)
```

<a id="sym-1512555"></a>

## FProjectManager::QueryStatusForProject

Source/Runtime/Projects/Private/ProjectManager.cpp, строка 154 · function

```
bool FProjectManager::QueryStatusForProject(const FString & FilePath,FProjectStatus & OutProjectStatus) const
```

AST · строки 154–165

```
156 Объявляет — FText FailReason;
157 Объявляет — FProjectDescriptor Descriptor;
158 Если (!Descriptor.Load(FilePath, FailReason))
160   Возвращает false
163 Вызывает QueryStatusForProjectImpl(Descriptor, FilePath, OutProjectStatus)
164 Возвращает true
```

<a id="sym-1512556"></a>

## FProjectManager::QueryStatusForCurrentProject

Source/Runtime/Projects/Private/ProjectManager.cpp, строка 167 · function

```
bool FProjectManager::QueryStatusForCurrentProject(FProjectStatus & OutProjectStatus) const
```

AST · строки 167–176

```
169 Если ( !CurrentProject.IsValid() )
171   Возвращает false
174 Вызывает QueryStatusForProjectImpl(*CurrentProject, FPaths::GetProjectFilePath(), OutProjectStatus)
175 Возвращает true
```

<a id="sym-1512557"></a>

## FProjectManager::QueryStatusForProjectImpl

Source/Runtime/Projects/Private/ProjectManager.cpp, строка 178 · function

```
void FProjectManager::QueryStatusForProjectImpl(const FProjectDescriptor & ProjectInfo,const FString & FilePath,FProjectStatus & OutProjectStatus)
```

AST · строки 178–187

```
180 Записывает в OutProjectStatus.Name значение FPaths::GetBaseFilename(FilePath)
181 Записывает в OutProjectStatus.Description значение ProjectInfo.Description
182 Записывает в OutProjectStatus.Category значение ProjectInfo.Category
183 Записывает в OutProjectStatus.bCodeBasedProject значение ProjectInfo.Modules.Num() > 0
184 Записывает в OutProjectStatus.bSignedSampleProject значение ProjectInfo.IsSigned(FilePath)
185 Записывает в OutProjectStatus.bRequiresUpdate значение ProjectInfo.FileVersion < EProjectDescriptorVersion::Latest
186 Записывает в OutProjectStatus.TargetPlatforms значение ProjectInfo.TargetPlatforms
```

<a id="sym-1512558"></a>

## FProjectManager::UpdateSupportedTargetPlatformsForProject

Source/Runtime/Projects/Private/ProjectManager.cpp, строка 189 · function

```
void FProjectManager::UpdateSupportedTargetPlatformsForProject(const FString & FilePath,const FName & InPlatformName,const bool bIsSupported)
```

AST · строки 189–217

```
191 Объявляет — FProjectDescriptor NewProject;
193 Объявляет — FText FailReason;
194 Если ( !NewProject.Load(FilePath, FailReason) )
196   Завершает вызов без значения
199 Если ( bIsSupported )
201   Вызывает NewProject.TargetPlatforms.AddUnique(InPlatformName)
203 Иначе
205   Вызывает NewProject.TargetPlatforms.Remove(InPlatformName)
208 Вызывает NewProject.Save(FilePath, FailReason)
211 Объявляет — const FString CurrentProjectPath = FPaths::ConvertRelativePathToFull(FPaths::GetProjectFilePath());
212 Объявляет — const FString InProjectPath = FPaths::ConvertRelativePathToFull(FilePath);
213 Если ( CurrentProjectPath == InProjectPath )
215   Вызывает OnTargetPlatformsForCurrentProjectChangedEvent.Broadcast()
```

<a id="sym-1512559"></a>

## FProjectManager::UpdateSupportedTargetPlatformsForCurrentProject

Source/Runtime/Projects/Private/ProjectManager.cpp, строка 219 · function

```
void FProjectManager::UpdateSupportedTargetPlatformsForCurrentProject(const FName & InPlatformName,const bool bIsSupported)
```

AST · строки 219–232

```
221 Если ( !CurrentProject.IsValid() )
223   Завершает вызов без значения
226 Вызывает CurrentProject->UpdateSupportedTargetPlatforms(InPlatformName, bIsSupported)
228 Объявляет — FText FailReason;
229 Вызывает CurrentProject->Save(FPaths::GetProjectFilePath(), FailReason)
231 Вызывает OnTargetPlatformsForCurrentProjectChangedEvent.Broadcast()
```

<a id="sym-1512560"></a>

## FProjectManager::ClearSupportedTargetPlatformsForProject

Source/Runtime/Projects/Private/ProjectManager.cpp, строка 234 · function

```
void FProjectManager::ClearSupportedTargetPlatformsForProject(const FString & FilePath)
```

AST · строки 234–254

```
236 Объявляет — FProjectDescriptor Descriptor;
238 Объявляет — FText FailReason;
239 Если ( !Descriptor.Load(FilePath, FailReason) )
241   Завершает вызов без значения
244 Вызывает Descriptor.TargetPlatforms.Empty()
245 Вызывает Descriptor.Save(FilePath, FailReason)
248 Объявляет — const FString CurrentProjectPath = FPaths::ConvertRelativePathToFull(FPaths::GetProjectFilePath());
249 Объявляет — const FString InProjectPath = FPaths::ConvertRelativePathToFull(FilePath);
250 Если ( CurrentProjectPath == InProjectPath )
252   Вызывает OnTargetPlatformsForCurrentProjectChangedEvent.Broadcast()
```

<a id="sym-1512561"></a>

## FProjectManager::ClearSupportedTargetPlatformsForCurrentProject

Source/Runtime/Projects/Private/ProjectManager.cpp, строка 256 · function

```
void FProjectManager::ClearSupportedTargetPlatformsForCurrentProject()
```

AST · строки 256–269

```
258 Если ( !CurrentProject.IsValid() )
260   Завершает вызов без значения
263 Вызывает CurrentProject->TargetPlatforms.Empty()
265 Объявляет — FText FailReason;
266 Вызывает CurrentProject->Save(FPaths::GetProjectFilePath(), FailReason)
268 Вызывает OnTargetPlatformsForCurrentProjectChangedEvent.Broadcast()
```

<a id="sym-1512562"></a>

## HasDefaultPluginSettings

Source/Runtime/Projects/Private/ProjectManager.cpp, строка 271 · function

```
bool HasDefaultPluginSettings(const FString & Platform)
```

AST · строки 271–310

```
273 Объявляет — const FProjectDescriptor* CurrentProject = IProjectManager::Get().GetCurrentProject();
274 Объявляет — bool bAllowEnginePluginsEnabledByDefault = true;
277 Объявляет — TMap<FString, bool> ConfiguredPlugins;
278 Если (CurrentProject != nullptr)
280   Записывает в bAllowEnginePluginsEnabledByDefault значение !CurrentProject->bDisableEnginePluginsByDefault
281   Перебор — for (const FPluginReferenceDescriptor& PluginReference : CurrentProject->Plugins)
283     Вызывает ConfiguredPlugins.Add(PluginReference.Name, PluginReference.IsEnabledForPlatform(Platform))
288 Перебор — for(const TSharedRef<IPlugin>& Plugin: IPluginManager::Get().GetDiscoveredPlugins())
290   Если (Plugin->GetDescriptor().SupportsTargetPlatform(Platform))
292     Объявляет — const bool bEnabledByDefault = Plugin->IsEnabledByDefault(bAllowEnginePluginsEnabledByDefault);
293     Объявляет — bool bEnabled = bEnabledByDefault;
295     Объявляет — bool* EnabledPtr = ConfiguredPlugins.Find(Plugin->GetName());
296     Если (EnabledPtr != nullptr)
298       Записывает в bEnabled значение *EnabledPtr
301     Объявляет — bool bEnabledInDefaultExe = (Plugin->GetLoadedFrom() == EPluginLoadedFrom::Engine && bEnabledByDefault && !Plugin->GetDescriptor().bInstalled);
302     Если (bEnabled != bEnabledInDefaultExe)
304       Возвращает false
309 Возвращает true
```

<a id="sym-1512563"></a>

## FProjectManager::HasDefaultPluginSettings

Source/Runtime/Projects/Private/ProjectManager.cpp, строка 312 · function

```
bool FProjectManager::HasDefaultPluginSettings() const
```

AST · строки 312–315

```
314 Возвращает ::HasDefaultPluginSettings(FPlatformMisc::GetUBTPlatform())
```

<a id="sym-1512564"></a>

## FProjectManager::SetPluginEnabled

Source/Runtime/Projects/Private/ProjectManager.cpp, строка 317 · function

```
bool FProjectManager::SetPluginEnabled(const FString & PluginName,bool bEnabled,FText & OutFailReason)
```

AST · строки 317–406

```
320 Если (!CurrentProject.IsValid())
322   Записывает в OutFailReason значение LOCTEXT("NoProjectLoaded", "No project is currently loaded")
323   Возвращает false
326 Объявляет — bool bProjectChanged = false;
329 Объявляет — int32 PluginRefIdx = 0;
330 Цикл — for (;; PluginRefIdx++)
332   Если (PluginRefIdx == CurrentProject->Plugins.Num())
334     Записывает в PluginRefIdx значение CurrentProject->Plugins.Add(FPluginReferenceDescriptor(PluginName, bEnabled))
335     Записывает в bProjectChanged значение true
336     Выходит из ближайшего цикла или switch — break;
338   Иначе
338     Если (CurrentProject->Plugins[PluginRefIdx].Name == PluginName)
340       Если (CurrentProject->Plugins[PluginRefIdx].bEnabled != bEnabled)
342         Записывает в CurrentProject->Plugins[PluginRefIdx].bEnabled значение bEnabled
343         Записывает в bProjectChanged значение true
345       Выходит из ближайшего цикла или switch — break;
350 Цикл — for (int Idx = CurrentProject->Plugins.Num() - 1; Idx > PluginRefIdx; Idx--)
352   Если (CurrentProject->Plugins[Idx].Name == PluginName)
354     Вызывает CurrentProject->Plugins.RemoveAt(Idx)
355     Записывает в bProjectChanged значение true
360 Объявляет — FPluginReferenceDescriptor& PluginRef = CurrentProject->Plugins[PluginRefIdx];
363 Объявляет — TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(PluginName);
364 Если (Plugin.IsValid())
366   Объявляет — const FPluginDescriptor& PluginDescriptor = Plugin->GetDescriptor();
367   Если (PluginRef.MarketplaceURL != PluginDescriptor.MarketplaceURL)
369     Записывает в PluginRef.MarketplaceURL значение PluginDescriptor.MarketplaceURL
370     Записывает в bProjectChanged значение true
373   Если (PluginRef.SupportedTargetPlatforms != PluginDescriptor.SupportedTargetPlatforms)
375     Записывает в PluginRef.SupportedTargetPlatforms значение PluginDescriptor.SupportedTargetPlatforms
376     Записывает в bProjectChanged значение true
381 Если (PluginRef.PlatformAllowList.Num() == 0 && PluginRef.PlatformDenyList.Num() == 0)
384   Если (!Plugin.IsValid() || !Plugin->GetDescriptor().bInstalled)
387     Объявляет — TArray<FString> DefaultEnabledPlugins;
388     Вызывает GetDefaultEnabledPlugins(DefaultEnabledPlugins, false, !CurrentProject->bDisableEnginePluginsByDefault)
391     Если (DefaultEnabledPlugins.Contains(PluginName) == bEnabled)
393       Вызывает CurrentProject->Plugins.RemoveAt(PluginRefIdx)
394       Записывает в bProjectChanged значение true
399 Если (bProjectChanged)
402   Записывает в bIsCurrentProjectDirty значение true
405 Возвращает true
```

<a id="sym-1512565"></a>

## FProjectManager::RemovePluginReference

Source/Runtime/Projects/Private/ProjectManager.cpp, строка 408 · function

```
bool FProjectManager::RemovePluginReference(const FString & PluginName,FText & OutFailReason)
```

AST · строки 408–428

```
411 Если (!CurrentProject.IsValid())
413   Записывает в OutFailReason значение LOCTEXT("NoProjectLoaded", "No project is currently loaded")
414   Возвращает false
417 Объявляет — bool bPluginFound = false;
418 Цикл — for (int32 PluginRefIdx = CurrentProject->Plugins.Num() - 1; PluginRefIdx >= 0 && !bPluginFound; --PluginRefIdx)
420   Если (CurrentProject->Plugins[PluginRefIdx].Name == PluginName)
422     Вызывает CurrentProject->Plugins.RemoveAt(PluginRefIdx)
423     Записывает в bPluginFound значение true
424     Выходит из ближайшего цикла или switch — break;
427 Возвращает bPluginFound
```

<a id="sym-1512566"></a>

## FProjectManager::GetDefaultEnabledPlugins

Source/Runtime/Projects/Private/ProjectManager.cpp, строка 430 · function

```
void FProjectManager::GetDefaultEnabledPlugins(TArray<FString> & OutPluginNames,bool bIncludeInstalledPlugins,bool bAllowEnginePluginsEnabledByDefault)
```

AST · строки 430–443

```
433 Перебор — for (TSharedRef<IPlugin>& Plugin : IPluginManager::Get().GetDiscoveredPlugins())
435   Если (Plugin->IsEnabledByDefault(bAllowEnginePluginsEnabledByDefault))
437     Если (bIncludeInstalledPlugins || !Plugin->GetDescriptor().bInstalled)
439       Вызывает OutPluginNames.AddUnique(Plugin->GetName())
```

<a id="sym-1512567"></a>

## FProjectManager::UpdateAdditionalPluginDirectory

Source/Runtime/Projects/Private/ProjectManager.cpp, строка 445 · function

```
bool FProjectManager::UpdateAdditionalPluginDirectory(const FString & InDir,const bool bAddOrRemove)
```

AST · строки 445–470

```
447 Если (!CurrentProject.IsValid())
449   Возвращает false
452 Объявляет — const FString FullPathNormalizedDir = FPaths::ConvertRelativePathToFull(InDir);
453 Объявляет — bool bChanged = false;
454 Если (bAddOrRemove)
456   Записывает в bChanged значение CurrentProject->AddPluginDirectory(FullPathNormalizedDir)
458 Иначе
460   Записывает в bChanged значение CurrentProject->RemovePluginDirectory(FullPathNormalizedDir)
463 Если (bChanged)
465   Объявляет — FText FailReason;
466   Вызывает SaveCurrentProjectToDisk(FailReason)
469 Возвращает bChanged
```

<a id="sym-1512568"></a>

## FProjectManager::GetAdditionalPluginDirectories

Source/Runtime/Projects/Private/ProjectManager.cpp, строка 472 · function

```
const TArray<FString> & FProjectManager::GetAdditionalPluginDirectories() const
```

Границы Ctags · строки 472–480

```
474 Если (!CurrentProject.IsValid())
476   Объявляет — static const TArray<FString> EmptyList;
477   Возвращает EmptyList
479 Возвращает CurrentProject->GetAdditionalPluginDirectories()
```

<a id="sym-1512569"></a>

## FProjectManager::IsCurrentProjectDirty

Source/Runtime/Projects/Private/ProjectManager.cpp, строка 482 · function

```
bool FProjectManager::IsCurrentProjectDirty() const
```

AST · строки 482–485

```
484 Возвращает bIsCurrentProjectDirty
```

<a id="sym-1512570"></a>

## FProjectManager::SaveCurrentProjectToDisk

Source/Runtime/Projects/Private/ProjectManager.cpp, строка 487 · function

```
bool FProjectManager::SaveCurrentProjectToDisk(FText & OutFailReason)
```

AST · строки 487–495

```
489 Если (CurrentProject->Save(FPaths::GetProjectFilePath(), OutFailReason))
491   Записывает в bIsCurrentProjectDirty значение false
492   Возвращает true
494 Возвращает false
```

<a id="sym-1512571"></a>

## FProjectManager::IsEnterpriseProject

Source/Runtime/Projects/Private/ProjectManager.cpp, строка 497 · function

```
bool FProjectManager::IsEnterpriseProject()
```

AST · строки 497–506

```
499 Объявляет — bool bIsEnterprise = false;
500 Если (CurrentProject.IsValid())
502   Записывает в bIsEnterprise значение CurrentProject->bIsEnterpriseProject
505 Возвращает bIsEnterprise
```

<a id="sym-1512572"></a>

## FProjectManager::SetIsEnterpriseProject

Source/Runtime/Projects/Private/ProjectManager.cpp, строка 508 · function

```
void FProjectManager::SetIsEnterpriseProject(bool bValue)
```

AST · строки 508–514

```
510 Если (CurrentProject.IsValid())
512   Записывает в CurrentProject->bIsEnterpriseProject значение bValue
```

<a id="sym-1512573"></a>

## FProjectManager::GetCurrentProjectModuleContextInfos

Source/Runtime/Projects/Private/ProjectManager.cpp, строка 516 · function

```
TArray<FModuleContextInfo> & FProjectManager::GetCurrentProjectModuleContextInfos()
```

Границы Ctags · строки 516–519

```
518 Возвращает CurrentProjectModuleContextInfos
```

<a id="sym-1512574"></a>

## FProjectManager::IsSuppressingProjectFileWrite

Source/Runtime/Projects/Private/ProjectManager.cpp, строка 521 · function

```
bool FProjectManager::IsSuppressingProjectFileWrite() const
```

AST · строки 521–524

```
523 Возвращает SuppressProjectFileWriteList.Num() > 0
```

<a id="sym-1512575"></a>

## FProjectManager::AddSuppressProjectFileWrite

Source/Runtime/Projects/Private/ProjectManager.cpp, строка 526 · function

```
void FProjectManager::AddSuppressProjectFileWrite(const FName InName)
```

Передаёт управление SuppressProjectFileWriteList.AddUnique с аргументами InName. Сам вызов записан как отдельная инструкция.

AST · строки 526–529

```
528 Вызывает SuppressProjectFileWriteList.AddUnique(InName)
```

<a id="sym-1512576"></a>

## FProjectManager::RemoveSuppressProjectFileWrite

Source/Runtime/Projects/Private/ProjectManager.cpp, строка 531 · function

```
void FProjectManager::RemoveSuppressProjectFileWrite(const FName InName)
```

Передаёт управление SuppressProjectFileWriteList.Remove с аргументами InName. Сам вызов записан как отдельная инструкция.

AST · строки 531–534

```
533 Вызывает SuppressProjectFileWriteList.Remove(InName)
```

<a id="sym-1512577"></a>

## IProjectManager::Get

Source/Runtime/Projects/Private/ProjectManager.cpp, строка 536 · function

```
IProjectManager & IProjectManager::Get()
```

Границы Ctags · строки 536–546

```
539 Объявляет — static FProjectManager* ProjectManager = NULL;
540 Если ( ProjectManager == NULL )
542   Вызывает SCOPED_BOOT_TIMING("new FProjectManager")
543   Записывает в ProjectManager значение new FProjectManager()
545 Возвращает *ProjectManager
```

<a id="sym-1512578"></a>

## FProjectManager::FProjectManager

Source/Runtime/Projects/Private/ProjectManager.h, строка 16 · prototype

```
FProjectManager::FProjectManager()
```

[Разбор связанной реализации](symbols-1513.md#sym-1512547)

<a id="sym-1512579"></a>

## FProjectManager::GetCurrentProject

Source/Runtime/Projects/Private/ProjectManager.h, строка 19 · prototype

```
const FProjectDescriptor * FProjectManager::GetCurrentProject() const
```

[Разбор связанной реализации](symbols-1513.md#sym-1512548)

Комментарий исходника

```
IProjectManager interface
```

<a id="sym-1512580"></a>

## FProjectManager::LoadProjectFile

Source/Runtime/Projects/Private/ProjectManager.h, строка 20 · prototype

```
bool FProjectManager::LoadProjectFile(const FString & ProjectFile)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512549)

<a id="sym-1512581"></a>

## FProjectManager::LoadModulesForProject

Source/Runtime/Projects/Private/ProjectManager.h, строка 21 · prototype

```
bool FProjectManager::LoadModulesForProject(const ELoadingPhase::Type LoadingPhase)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512550)

<a id="sym-1512582"></a>

## FProjectManager::OnLoadingPhaseComplete

Source/Runtime/Projects/Private/ProjectManager.h, строка 22 · function

```
FLoadingModulesForPhaseEvent & FProjectManager::OnLoadingPhaseComplete()
```

Границы Ctags · строки 22–22

```
22 Возвращает OnLoadingPhaseCompleteEvent
```

<a id="sym-1512583"></a>

## FProjectManager::SubstituteModule

Source/Runtime/Projects/Private/ProjectManager.h, строка 23 · prototype

```
bool FProjectManager::SubstituteModule(const FString & OriginalModuleName,const FString & NewModuleName)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512551)

<a id="sym-1512584"></a>

## FProjectManager::CheckModuleCompatibility

Source/Runtime/Projects/Private/ProjectManager.h, строка 25 · prototype

```
bool FProjectManager::CheckModuleCompatibility(TArray<FString> & OutIncompatibleModules)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512552)

<a id="sym-1512585"></a>

## FProjectManager::GetAutoLoadProjectFileName

Source/Runtime/Projects/Private/ProjectManager.h, строка 27 · prototype

```
const FString & FProjectManager::GetAutoLoadProjectFileName()
```

[Разбор связанной реализации](symbols-1513.md#sym-1512553)

<a id="sym-1512586"></a>

## FProjectManager::SignSampleProject

Source/Runtime/Projects/Private/ProjectManager.h, строка 28 · prototype

```
bool FProjectManager::SignSampleProject(const FString & FilePath,const FString & Category,FText & OutFailReason)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512554)

<a id="sym-1512587"></a>

## FProjectManager::QueryStatusForProject

Source/Runtime/Projects/Private/ProjectManager.h, строка 29 · prototype

```
bool FProjectManager::QueryStatusForProject(const FString & FilePath,FProjectStatus & OutProjectStatus) const
```

[Разбор связанной реализации](symbols-1513.md#sym-1512555)

<a id="sym-1512588"></a>

## FProjectManager::QueryStatusForCurrentProject

Source/Runtime/Projects/Private/ProjectManager.h, строка 30 · prototype

```
bool FProjectManager::QueryStatusForCurrentProject(FProjectStatus & OutProjectStatus) const
```

[Разбор связанной реализации](symbols-1513.md#sym-1512556)

<a id="sym-1512589"></a>

## FProjectManager::UpdateSupportedTargetPlatformsForProject

Source/Runtime/Projects/Private/ProjectManager.h, строка 31 · prototype

```
void FProjectManager::UpdateSupportedTargetPlatformsForProject(const FString & FilePath,const FName & InPlatformName,const bool bIsSupported)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512558)

<a id="sym-1512590"></a>

## FProjectManager::UpdateSupportedTargetPlatformsForCurrentProject

Source/Runtime/Projects/Private/ProjectManager.h, строка 32 · prototype

```
void FProjectManager::UpdateSupportedTargetPlatformsForCurrentProject(const FName & InPlatformName,const bool bIsSupported)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512559)

<a id="sym-1512591"></a>

## FProjectManager::ClearSupportedTargetPlatformsForProject

Source/Runtime/Projects/Private/ProjectManager.h, строка 33 · prototype

```
void FProjectManager::ClearSupportedTargetPlatformsForProject(const FString & FilePath)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512560)

<a id="sym-1512592"></a>

## FProjectManager::ClearSupportedTargetPlatformsForCurrentProject

Source/Runtime/Projects/Private/ProjectManager.h, строка 34 · prototype

```
void FProjectManager::ClearSupportedTargetPlatformsForCurrentProject()
```

[Разбор связанной реализации](symbols-1513.md#sym-1512561)

<a id="sym-1512593"></a>

## FProjectManager::OnTargetPlatformsForCurrentProjectChanged

Source/Runtime/Projects/Private/ProjectManager.h, строка 35 · function

```
FOnTargetPlatformsForCurrentProjectChangedEvent & FProjectManager::OnTargetPlatformsForCurrentProjectChanged()
```

Границы Ctags · строки 35–35

```
35 Возвращает OnTargetPlatformsForCurrentProjectChangedEvent
```

<a id="sym-1512594"></a>

## FProjectManager::HasDefaultPluginSettings

Source/Runtime/Projects/Private/ProjectManager.h, строка 36 · prototype

```
bool FProjectManager::HasDefaultPluginSettings() const
```

[Разбор связанной реализации](symbols-1513.md#sym-1512563)

<a id="sym-1512595"></a>

## FProjectManager::SetPluginEnabled

Source/Runtime/Projects/Private/ProjectManager.h, строка 37 · prototype

```
bool FProjectManager::SetPluginEnabled(const FString & PluginName,bool bEnabled,FText & OutFailReason)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512564)

<a id="sym-1512596"></a>

## FProjectManager::RemovePluginReference

Source/Runtime/Projects/Private/ProjectManager.h, строка 38 · prototype

```
bool FProjectManager::RemovePluginReference(const FString & PluginName,FText & OutFailReason)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512565)

<a id="sym-1512597"></a>

## FProjectManager::UpdateAdditionalPluginDirectory

Source/Runtime/Projects/Private/ProjectManager.h, строка 39 · prototype

```
bool FProjectManager::UpdateAdditionalPluginDirectory(const FString & Dir,const bool bAddOrRemove)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512567)

<a id="sym-1512598"></a>

## FProjectManager::GetAdditionalPluginDirectories

Source/Runtime/Projects/Private/ProjectManager.h, строка 40 · prototype

```
const TArray<FString> & FProjectManager::GetAdditionalPluginDirectories() const
```

[Разбор связанной реализации](symbols-1513.md#sym-1512568)

<a id="sym-1512599"></a>

## FProjectManager::IsCurrentProjectDirty

Source/Runtime/Projects/Private/ProjectManager.h, строка 41 · prototype

```
bool FProjectManager::IsCurrentProjectDirty() const
```

[Разбор связанной реализации](symbols-1513.md#sym-1512569)

<a id="sym-1512600"></a>

## FProjectManager::SaveCurrentProjectToDisk

Source/Runtime/Projects/Private/ProjectManager.h, строка 42 · prototype

```
bool FProjectManager::SaveCurrentProjectToDisk(FText & OutFailReason)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512570)

<a id="sym-1512601"></a>

## FProjectManager::IsEnterpriseProject

Source/Runtime/Projects/Private/ProjectManager.h, строка 43 · prototype

```
bool FProjectManager::IsEnterpriseProject()
```

[Разбор связанной реализации](symbols-1513.md#sym-1512571)

<a id="sym-1512602"></a>

## FProjectManager::SetIsEnterpriseProject

Source/Runtime/Projects/Private/ProjectManager.h, строка 44 · prototype

```
void FProjectManager::SetIsEnterpriseProject(bool bValue)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512572)

<a id="sym-1512603"></a>

## FProjectManager::GetCurrentProjectModuleContextInfos

Source/Runtime/Projects/Private/ProjectManager.h, строка 45 · prototype

```
TArray<FModuleContextInfo> & FProjectManager::GetCurrentProjectModuleContextInfos()
```

[Разбор связанной реализации](symbols-1513.md#sym-1512573)

<a id="sym-1512604"></a>

## FProjectManager::IsSuppressingProjectFileWrite

Source/Runtime/Projects/Private/ProjectManager.h, строка 46 · prototype

```
bool FProjectManager::IsSuppressingProjectFileWrite() const
```

[Разбор связанной реализации](symbols-1513.md#sym-1512574)

<a id="sym-1512605"></a>

## FProjectManager::AddSuppressProjectFileWrite

Source/Runtime/Projects/Private/ProjectManager.h, строка 47 · prototype

```
void FProjectManager::AddSuppressProjectFileWrite(const FName InName)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512575)

<a id="sym-1512606"></a>

## FProjectManager::RemoveSuppressProjectFileWrite

Source/Runtime/Projects/Private/ProjectManager.h, строка 48 · prototype

```
void FProjectManager::RemoveSuppressProjectFileWrite(const FName InName)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512576)

<a id="sym-1512607"></a>

## FProjectManager::QueryStatusForProjectImpl

Source/Runtime/Projects/Private/ProjectManager.h, строка 51 · prototype

```
void FProjectManager::QueryStatusForProjectImpl(const FProjectDescriptor & Project,const FString & FilePath,FProjectStatus & OutProjectStatus)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512557)

<a id="sym-1512608"></a>

## FProjectManager::GetDefaultEnabledPlugins

Source/Runtime/Projects/Private/ProjectManager.h, строка 54 · prototype

```
void FProjectManager::GetDefaultEnabledPlugins(TArray<FString> & PluginNames,bool bIncludeInstalledPlugins,bool bAllowEnginePluginsEnabledByDefault)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512566)

Комментарий исходника

```
Gets the list of plugins enabled by default, excluding the project overrides
```

<a id="sym-1512609"></a>

## UE::ProjectUtilities::ParseProjectDirFromCommandline

Source/Runtime/Projects/Private/ProjectUtilities.cpp, строка 13 · function

```
void UE::ProjectUtilities::ParseProjectDirFromCommandline(int32 ArgC,TCHAR * ArgV[])
```

AST · строки 13–39

```
18 Если (ArgC >= 2)
20   Объявляет — FString Cmd(ArgV[1]);
22   Если (!Cmd.IsEmpty() && !Cmd.StartsWith(TEXT("-")) && Cmd.EndsWith(FProjectDescriptor::GetExtension()))
24     Объявляет — FString ProjectDir = FPaths::GetPath(Cmd);
25     Записывает в ProjectDir значение FFileManagerGeneric::DefaultConvertToRelativePath(*ProjectDir)
30     Вызывает FPaths::NormalizeFilename(ProjectDir)
31     Если (!ProjectDir.EndsWith(TEXT("/")))
33       Обновляет ProjectDir операцией += с TEXT("/")
36     Вызывает FPlatformMisc::SetOverrideProjectDir(ProjectDir)
```

<a id="sym-1512610"></a>

## FProjectsModule::StartupModule

Source/Runtime/Projects/Private/ProjectsModule.cpp, строка 19 · function

```
void FProjectsModule::StartupModule()
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-1512611"></a>

## FProjectsModule::ShutdownModule

Source/Runtime/Projects/Private/ProjectsModule.cpp, строка 21 · function

```
void FProjectsModule::ShutdownModule()
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-1512612"></a>

## FProjectsModule::SupportsDynamicReloading

Source/Runtime/Projects/Private/ProjectsModule.cpp, строка 23 · function

```
bool FProjectsModule::SupportsDynamicReloading()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 23–26

```
25 Возвращает true
```

<a id="sym-1512613"></a>

## IMPLEMENT_MODULE

Source/Runtime/Projects/Private/ProjectsModule.cpp, строка 30 · prototype

```
IMPLEMENT_MODULE(FProjectsModule,Projects)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1512614"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/Projects/Private/RapidJsonPluginLoading.cpp, строка 8 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogRapidJsonPluginLoading,Display,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1512615"></a>

## UE::Projects::Private::FindMemberCaseInsensitive

Source/Runtime/Projects/Private/RapidJsonPluginLoading.cpp, строка 15 · function

```
Json::FValue::ConstMemberIterator UE::Projects::Private::FindMemberCaseInsensitive(Json::FConstObject Object,const TCHAR * FieldName)
```

AST · строки 15–33

```
17 Объявляет — const int32 FieldNameLength = FCString::Strlen(FieldName);
19 Цикл — for (Json::FValue::ConstMemberIterator MemberIt = Object.MemberBegin(); MemberIt != Object.MemberEnd(); ++MemberIt)
21   Если (FieldNameLength != MemberIt->name.GetStringLength())
23     Переходит к следующей итерации — continue;
26   Если (FCString::Strnicmp(FieldName, MemberIt->name.GetString(), FieldNameLength) == 0)
28     Возвращает MemberIt
32 Возвращает Object.MemberEnd()
```

<a id="sym-1512616"></a>

## UE::Projects::Private::TryGetBoolField

Source/Runtime/Projects/Private/RapidJsonPluginLoading.cpp, строка 35 · function

```
bool UE::Projects::Private::TryGetBoolField(Json::FConstObject Object,const TCHAR * FieldName,bool & Out)
```

AST · строки 35–70

```
37 Объявляет — Json::FValue::ConstMemberIterator It = FindMemberCaseInsensitive(Object, FieldName);
38 Если (It == Object.MemberEnd())
40   Возвращает false
43 Если (It->value.IsBool())
45   Записывает в Out значение It->value.GetBool()
46   Возвращает true
48 Иначе
48   Если (It->value.IsInt64())
50     Записывает в Out значение (It->value.GetInt64() != 0)
51     Возвращает true
53   Иначе
53     Если (It->value.IsUint64())
55       Записывает в Out значение (It->value.GetUint64() != 0)
56       Возвращает true
58     Иначе
58       Если (It->value.IsDouble())
60         Записывает в Out значение (It->value.GetDouble() != 0.0)
61         Возвращает true
63       Иначе
63         Если (It->value.IsString())
65           Записывает в Out значение TCString<TCHAR>::ToBool(It->value.GetString())
66           Возвращает true
69 Возвращает false
```

<a id="sym-1512617"></a>

## UE::Projects::Private::TryConvertFromDouble

Source/Runtime/Projects/Private/RapidJsonPluginLoading.cpp, строка 77 · function

```
bool UE::Projects::Private::TryConvertFromDouble(double Double,T & OutNumber)
```

AST · строки 77–87

```
79 Если ((Double >= TNumericLimits<T>::Min()) && (Double <= static_cast<double>(TNumericLimits<T>::Max())))
81   Записывает в OutNumber значение static_cast<T>(FMath::RoundHalfFromZero(Double))
83   Возвращает true
86 Возвращает false
```

<a id="sym-1512618"></a>

## UE::Projects::Private::TryConvertFromDouble

Source/Runtime/Projects/Private/RapidJsonPluginLoading.cpp, строка 93 · function

```
bool UE::Projects::Private::TryConvertFromDouble(double Double,uint64 & OutNumber)
```

AST · строки 93–102

```
95 Если (Double >= 0.0 && Double < 18446744073709551616.0)
97   Записывает в OutNumber значение static_cast<uint64>(FMath::RoundHalfFromZero(Double))
98   Возвращает true
101 Возвращает false
```

<a id="sym-1512619"></a>

## UE::Projects::Private::TryConvertFromDouble

Source/Runtime/Projects/Private/RapidJsonPluginLoading.cpp, строка 105 · function

```
bool UE::Projects::Private::TryConvertFromDouble(double Double,int64 & OutNumber)
```

AST · строки 105–114

```
107 Если (Double >= -9223372036854775808.0 && Double < 9223372036854775808.0)
109   Записывает в OutNumber значение static_cast<int64>(FMath::RoundHalfFromZero(Double))
110   Возвращает true
113 Возвращает false
```

<a id="sym-1512620"></a>

## UE::Projects::Private::TryGetIntHelper

Source/Runtime/Projects/Private/RapidJsonPluginLoading.cpp, строка 118 · function

```
bool UE::Projects::Private::TryGetIntHelper(Json::FConstObject Object,const TCHAR * FieldName,const TCHAR * OutTypeName,T & Out)
```

AST · строки 118–180

```
120 Объявляет — using namespace Json;
122 Объявляет — FValue::ConstMemberIterator It = FindMemberCaseInsensitive(Object, FieldName);
123 Если (It == Object.MemberEnd())
125   Возвращает false
128 Если (It->value.IsInt64())
130   Объявляет — const int64 Value = It->value.GetInt64();
131   Если (IntFitsIn<T>(Value))
133     Записывает в Out значение static_cast<T>(Value)
134     Возвращает true
136   Иначе
138     Возвращает false
141 Иначе
141   Если (It->value.IsUint64())
143     Объявляет — const uint64 Value = It->value.GetUint64();
144     Если (IntFitsIn<T>(Value))
146       Записывает в Out значение static_cast<T>(Value)
147       Возвращает true
149     Иначе
151       Возвращает false
154   Иначе
154     Если (It->value.IsDouble())
156       Объявляет — const double Value = It->value.GetDouble();
157       Если (TryConvertFromDouble<T>(Value, Out))
159         Возвращает true
161       Иначе
163         Возвращает false
166     Иначе
166       Если (It->value.IsBool())
168         Записывает в Out значение It->value.GetBool() ? 1 : 0
169         Возвращает true
171       Иначе
171         Если (It->value.IsString())
173           Вызывает LexFromString(Out, It->value.GetString())
174           Возвращает true
176         Иначе
178           Возвращает false
```

<a id="sym-1512621"></a>

## UE::Projects::Private::TryGetNumberField

Source/Runtime/Projects/Private/RapidJsonPluginLoading.cpp, строка 182 · function

```
bool UE::Projects::Private::TryGetNumberField(Json::FConstObject Object,const TCHAR * FieldName,int32 & Out)
```

AST · строки 182–185

```
184 Возвращает TryGetIntHelper(Object, FieldName, TEXT("int32"), Out)
```

<a id="sym-1512622"></a>

## UE::Projects::Private::TryGetNumberField

Source/Runtime/Projects/Private/RapidJsonPluginLoading.cpp, строка 187 · function

```
bool UE::Projects::Private::TryGetNumberField(Json::FConstObject Object,const TCHAR * FieldName,uint32 & Out)
```

AST · строки 187–190

```
189 Возвращает TryGetIntHelper(Object, FieldName, TEXT("uint32"), Out)
```

<a id="sym-1512623"></a>

## UE::Projects::Private::ConvertToStringHelper

Source/Runtime/Projects/Private/RapidJsonPluginLoading.cpp, строка 192 · function

```
bool UE::Projects::Private::ConvertToStringHelper(const Json::FValue & Value,FString & Out)
```

AST · строки 192–219

```
194 Если (Value.IsString())
196   Записывает в Out значение Value.GetString()
197   Возвращает true
199 Иначе
199   Если (Value.IsInt64())
201     Записывает в Out значение FString::SanitizeFloat(static_cast<double>(Value.GetInt64()), 0)
202     Возвращает true
204   Иначе
204     Если (Value.IsDouble())
206       Записывает в Out значение FString::SanitizeFloat(Value.GetDouble(), 0)
207       Возвращает true
209     Иначе
209       Если (Value.IsBool())
211         Записывает в Out значение Value.GetBool() ? TEXT("true") : TEXT("false")
212         Возвращает true
214       Иначе
216         Вызывает Out.Reset()
217         Возвращает false
```

<a id="sym-1512624"></a>

## UE::Projects::Private::TryGetStringField

Source/Runtime/Projects/Private/RapidJsonPluginLoading.cpp, строка 221 · function

```
bool UE::Projects::Private::TryGetStringField(Json::FConstObject Object,const TCHAR * FieldName,FString & Out)
```

AST · строки 221–237

```
223 Объявляет — using namespace Json;
225 Объявляет — FValue::ConstMemberIterator It = FindMemberCaseInsensitive(Object, FieldName);
226 Если (It == Object.MemberEnd())
228   Возвращает false
231 Если (ConvertToStringHelper(It->value, Out))
233   Возвращает true
236 Возвращает false
```

<a id="sym-1512625"></a>

## UE::Projects::Private::TryGetStringArrayField

Source/Runtime/Projects/Private/RapidJsonPluginLoading.cpp, строка 239 · function

```
bool UE::Projects::Private::TryGetStringArrayField(Json::FConstObject Object,const TCHAR * FieldName,TArray<FString> & Out)
```

AST · строки 239–263

```
241 Объявляет — using namespace Json;
243 Вызывает Out.Reset()
245 Объявляет — FValue::ConstMemberIterator It = FindMemberCaseInsensitive(Object, FieldName);
246 Если (It == Object.MemberEnd() || !It->value.IsArray())
248   Возвращает false
251 Объявляет — FConstArray Array = It->value.GetArray();
252 Вызывает Out.Reserve(Array.Size())
253 Перебор — for (const FValue& Item : Array)
255   Если (!ConvertToStringHelper(Item, Out.Emplace_GetRef()))
257     Вызывает Out.Pop()
258     Возвращает false
262 Возвращает true
```

<a id="sym-1512626"></a>

## UE::Projects::Private::TryGetStringArrayField

Source/Runtime/Projects/Private/RapidJsonPluginLoading.cpp, строка 265 · function

```
bool UE::Projects::Private::TryGetStringArrayField(Json::FConstObject Object,const TCHAR * FieldName,TArray<FName> & Out)
```

AST · строки 265–295

```
267 Объявляет — using namespace Json;
269 Вызывает Out.Reset()
271 Объявляет — FValue::ConstMemberIterator It = FindMemberCaseInsensitive(Object, FieldName);
272 Если (It == Object.MemberEnd() || !It->value.IsArray())
274   Возвращает false
277 Объявляет — FConstArray Array = It->value.GetArray();
278 Вызывает Out.Reserve(Array.Size())
280 Объявляет — FString TempString;
282 Перебор — for (const FValue& Item : Array)
284   Если (ConvertToStringHelper(Item, TempString))
286     Вызывает Out.Emplace(TempString)
288   Иначе
290     Возвращает false
294 Возвращает true
```

<a id="sym-1512627"></a>

## UE::Projects::Private::TryGetStringArrayFieldWithDeprecatedFallback

Source/Runtime/Projects/Private/RapidJsonPluginLoading.cpp, строка 297 · function

```
bool UE::Projects::Private::TryGetStringArrayFieldWithDeprecatedFallback(Json::FConstObject Object,const TCHAR * FieldName,const TCHAR * DeprecatedFieldName,TArray<FString> & OutArray)
```

AST · строки 297–305

```
299 Если (TryGetStringArrayField(Object, FieldName, OutArray))
301   Возвращает true
304 Возвращает TryGetStringArrayField(Object, DeprecatedFieldName, OutArray)
```

<a id="sym-1512628"></a>

## UE::Projects::Private::GetArrayObjectTypeError

Source/Runtime/Projects/Private/RapidJsonPluginLoading.cpp, строка 307 · function

```
FText UE::Projects::Private::GetArrayObjectTypeError(const TCHAR * FieldName,int32 Index)
```

AST · строки 307–310

```
309 Возвращает FText::Format(LOCTEXT("InvalidPluginArrayEntry", "Field '{0}[{1}]' is a non-object entry"), FText::FromString(FieldName), Index)
```

<a id="sym-1512629"></a>

## UE::Projects::Private::GetArrayObjectChildParseError

Source/Runtime/Projects/Private/RapidJsonPluginLoading.cpp, строка 313 · function

```
FText UE::Projects::Private::GetArrayObjectChildParseError(const TCHAR * FieldName,int32 Index,const FText & PropagateError)
```

AST · строки 313–316

```
315 Возвращает FText::Format(LOCTEXT("InvalidPluginParseArrayEntry", "'{0}[{1}]': {2}"), FText::FromString(FieldName), Index, PropagateError)
```

<a id="sym-1512630"></a>

## UE::Projects::Private::TryGetBoolField

Source/Runtime/Projects/Private/RapidJsonPluginLoading.h, строка 26 · prototype

```
bool UE::Projects::Private::TryGetBoolField(Json::FConstObject Object,const TCHAR * FieldName,bool & Out)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512616)

<a id="sym-1512631"></a>

## UE::Projects::Private::TryGetNumberField

Source/Runtime/Projects/Private/RapidJsonPluginLoading.h, строка 27 · prototype

```
bool UE::Projects::Private::TryGetNumberField(Json::FConstObject Object,const TCHAR * FieldName,int32 & Out)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512621)

<a id="sym-1512632"></a>

## UE::Projects::Private::TryGetNumberField

Source/Runtime/Projects/Private/RapidJsonPluginLoading.h, строка 28 · prototype

```
bool UE::Projects::Private::TryGetNumberField(Json::FConstObject Object,const TCHAR * FieldName,uint32 & Out)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512622)

<a id="sym-1512633"></a>

## UE::Projects::Private::TryGetStringField

Source/Runtime/Projects/Private/RapidJsonPluginLoading.h, строка 29 · prototype

```
bool UE::Projects::Private::TryGetStringField(Json::FConstObject Object,const TCHAR * FieldName,FString & Out)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512624)

<a id="sym-1512634"></a>

## UE::Projects::Private::TryGetStringField

Source/Runtime/Projects/Private/RapidJsonPluginLoading.h, строка 30 · prototype

```
bool UE::Projects::Private::TryGetStringField(Json::FConstObject Object,const TCHAR * FieldName,FStringView & Out)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 282](symbols-1513.md#sym-1512192) · [строка 42](symbols-1513.md#sym-1512207) · [строка 149](symbols-1513.md#sym-1512506)

<a id="sym-1512635"></a>

## UE::Projects::Private::TryGetStringArrayField

Source/Runtime/Projects/Private/RapidJsonPluginLoading.h, строка 31 · prototype

```
bool UE::Projects::Private::TryGetStringArrayField(Json::FConstObject Object,const TCHAR * FieldName,TArray<FString> & Out)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512625)

<a id="sym-1512636"></a>

## UE::Projects::Private::TryGetStringArrayField

Source/Runtime/Projects/Private/RapidJsonPluginLoading.h, строка 32 · prototype

```
bool UE::Projects::Private::TryGetStringArrayField(Json::FConstObject Object,const TCHAR * FieldName,TArray<FName> & Out)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512626)

<a id="sym-1512637"></a>

## UE::Projects::Private::TryGetStringArrayFieldWithDeprecatedFallback

Source/Runtime/Projects/Private/RapidJsonPluginLoading.h, строка 34 · prototype

```
bool UE::Projects::Private::TryGetStringArrayFieldWithDeprecatedFallback(Json::FConstObject Object,const TCHAR * FieldName,const TCHAR * DeprecatedFieldName,TArray<FString> & OutArray)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512627)

<a id="sym-1512638"></a>

## UE::Projects::Private::GetArrayObjectTypeError

Source/Runtime/Projects/Private/RapidJsonPluginLoading.h, строка 36 · prototype

```
FText UE::Projects::Private::GetArrayObjectTypeError(const TCHAR * FieldName,int32 Index)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512628)

<a id="sym-1512639"></a>

## UE::Projects::Private::GetArrayObjectChildParseError

Source/Runtime/Projects/Private/RapidJsonPluginLoading.h, строка 37 · prototype

```
FText UE::Projects::Private::GetArrayObjectChildParseError(const TCHAR * FieldName,int32 Index,const FText & PropagateError)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512629)

<a id="sym-1512640"></a>

## UE::Projects::Private::TryGetEnumArrayField

Source/Runtime/Projects/Private/RapidJsonPluginLoading.h, строка 42 · function

```
bool UE::Projects::Private::TryGetEnumArrayField(Json::FConstObject Object,const TCHAR * FieldName,TArray<TEnum> & OutArray)
```

AST · строки 42–65

```
44 Объявляет — TOptional<Json::FConstArray> Array = Json::GetArrayField(Object, FieldName);
45 Если (!Array.IsSet())
47   Возвращает false
50 Вызывает OutArray.Reset(Array->Size())
51 Перебор — for (const Json::FValue& JsonValue : *Array)
53   Если (!JsonValue.IsString())
55     Переходит к следующей итерации — continue;
58   Объявляет — TEnum Value;
59   Если (LexTryParseString(Value, JsonValue.GetString()))
61     Вызывает OutArray.Add(Value)
64 Возвращает true
```

<a id="sym-1512641"></a>

## UE::Projects::Private::TryGetEnumArrayFieldWithDeprecatedFallback

Source/Runtime/Projects/Private/RapidJsonPluginLoading.h, строка 68 · function

```
bool UE::Projects::Private::TryGetEnumArrayFieldWithDeprecatedFallback(Json::FConstObject Object,const TCHAR * FieldName,const TCHAR * DeprecatedFieldName,TArray<TEnum> & OutArray)
```

AST · строки 68–83

```
70 Если (TryGetEnumArrayField<TEnum>(Object, FieldName, /*out*/ OutArray))
72   Возвращает true
74 Иначе
74   Если (TryGetEnumArrayField<TEnum>(Object, DeprecatedFieldName, /*out*/ OutArray))
77     Возвращает true
79   Иначе
81     Возвращает false
```

<a id="sym-1512642"></a>

## UE::Projects::Private::Read

Source/Runtime/Projects/Private/RapidJsonPluginLoading.h, строка 87 · prototype

```
TOptional<FText> UE::Projects::Private::Read(Json::FConstObject Object,FPluginManifest & Out)
```

Реализация для этой записи пока не установлена.

<a id="sym-1512643"></a>

## UE::Projects::Private::Read

Source/Runtime/Projects/Private/RapidJsonPluginLoading.h, строка 88 · prototype

```
TOptional<FText> UE::Projects::Private::Read(Json::FConstObject Object,FPluginDescriptor & Out)
```

Реализация для этой записи пока не установлена.

<a id="sym-1512644"></a>

## UE::Projects::Private::Read

Source/Runtime/Projects/Private/RapidJsonPluginLoading.h, строка 89 · prototype

```
TOptional<FText> UE::Projects::Private::Read(Json::FConstObject Object,FModuleDescriptor & Out)
```

Реализация для этой записи пока не установлена.

<a id="sym-1512645"></a>

## UE::Projects::Private::Read

Source/Runtime/Projects/Private/RapidJsonPluginLoading.h, строка 90 · prototype

```
TOptional<FText> UE::Projects::Private::Read(Json::FConstObject Object,FLocalizationTargetDescriptor & Out)
```

Реализация для этой записи пока не установлена.

<a id="sym-1512646"></a>

## UE::Projects::Private::Read

Source/Runtime/Projects/Private/RapidJsonPluginLoading.h, строка 91 · prototype

```
TOptional<FText> UE::Projects::Private::Read(Json::FConstObject Object,FPluginReferenceDescriptor & Out)
```

Реализация для этой записи пока не установлена.

<a id="sym-1512647"></a>

## UE::Projects::Private::Read

Source/Runtime/Projects/Private/RapidJsonPluginLoading.h, строка 92 · prototype

```
TOptional<FText> UE::Projects::Private::Read(Json::FConstObject Object,FPluginDisallowedDescriptor & Out)
```

Реализация для этой записи пока не установлена.

<a id="sym-1512648"></a>

## UE::Projects::Private::ReadCustomBuildSteps

Source/Runtime/Projects/Private/RapidJsonPluginLoading.h, строка 94 · prototype

```
FCustomBuildSteps UE::Projects::Private::ReadCustomBuildSteps(Json::FConstObject Object,const TCHAR * FieldName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1512649"></a>

## UE::Projects::Private::ReadFromDefaultJsonHelper

Source/Runtime/Projects/Private/RapidJsonPluginLoading.h, строка 98 · function

```
bool UE::Projects::Private::ReadFromDefaultJsonHelper(const FJsonObject & Object,FUNCTOR && Functor)
```

AST · строки 98–113

```
100 Объявляет — TOptional<Json::FDocument> Document = Json::ConvertSharedJsonToRapidJsonDocument(Object);
101 Если (!Document.IsSet())
103   Возвращает false
106 Объявляет — TOptional<Json::FConstObject> RootObject = Json::GetRootObject(*Document);
107 Если (!RootObject.IsSet())
109   Возвращает false
112 Возвращает Functor(*RootObject)
```

<a id="sym-1512650"></a>

## UE::Projects::Private::ReadFromDefaultJson

Source/Runtime/Projects/Private/RapidJsonPluginLoading.h, строка 116 · function

```
bool UE::Projects::Private::ReadFromDefaultJson(const FJsonObject & Object,TYPE & Out,FText * OutFailReason)
```

AST · строки 116–136

```
118 Возвращает ReadFromDefaultJsonHelper( Object, [&Out, OutFailReason](Json::FConstObject RootObject) { TOptional<FText> ResultError = Read(RootObject, Out); if (ResultError) { if (OutFailReason) { *OutFailReason = *ResultError; } return false; } return true; } )
```

<a id="sym-1512651"></a>

## UE::Projects::Private::ReadFromDefaultJson::__anon9be89be80102

Source/Runtime/Projects/Private/RapidJsonPluginLoading.h, строка 121 · function

```
UE::Projects::Private::ReadFromDefaultJson::__anon9be89be80102(Json::FConstObject RootObject)
```

Лямбда AST · строки 121–134

```
120 Захват лямбды — [&Out, OutFailReason]
122 Объявляет — TOptional<FText> ResultError = Read(RootObject, Out);
123 Если (ResultError)
125   Если (OutFailReason)
127     Записывает в *OutFailReason значение *ResultError
130   Возвращает false
133 Возвращает true
```

<a id="sym-1512652"></a>

## UE::Projects::Private::ReadArray

Source/Runtime/Projects/Private/RapidJsonPluginLoading.h, строка 139 · function

```
TOptional<FText> UE::Projects::Private::ReadArray(Json::FConstObject Object,const TCHAR * FieldName,TArray<TYPE> & OutArray)
```

AST · строки 139–165

```
141 Объявляет — TOptional<Json::FConstArray> ArrayValue = Json::GetArrayField(Object, FieldName);
142 Если (ArrayValue.IsSet())
144   Вызывает OutArray.Reserve(ArrayValue->Size())
146   Перебор — for (const Json::FValue& ArrayItem : *ArrayValue)
148     Если (ArrayItem.IsObject())
150       Объявляет — TOptional<FText> EntryResult = Read(ArrayItem.GetObject(), OutArray.Emplace_GetRef());
151       Если (EntryResult.IsSet())
153         Вызывает OutArray.Pop()
154         Возвращает GetArrayObjectChildParseError(FieldName, OutArray.Num(), *EntryResult)
157     Иначе
159       Возвращает GetArrayObjectTypeError(FieldName, OutArray.Num())
164 Возвращает {}
```

<a id="sym-1512653"></a>

## UE::Projects::Private::ReadArrayFromDefaultJson

Source/Runtime/Projects/Private/RapidJsonPluginLoading.h, строка 168 · function

```
bool UE::Projects::Private::ReadArrayFromDefaultJson(const FJsonObject & Object,const TCHAR * Name,TArray<TYPE> & OutArray,FText * OutFailReason)
```

AST · строки 168–188

```
170 Возвращает ReadFromDefaultJsonHelper( Object, [Name, &OutArray, OutFailReason](Json::FConstObject RootObject) { TOptional<FText> ArrayError = ReadArray<TYPE>(RootObject, Name, OutArray); if (ArrayError) { if (OutFailReason) { *OutFailReason = MoveTemp(*ArrayError); } return false; } return true; } )
```

<a id="sym-1512654"></a>

## UE::Projects::Private::ReadArrayFromDefaultJson::__anon9be89be80202

Source/Runtime/Projects/Private/RapidJsonPluginLoading.h, строка 173 · function

```
UE::Projects::Private::ReadArrayFromDefaultJson::__anon9be89be80202(Json::FConstObject RootObject)
```

Лямбда AST · строки 173–186

```
172 Захват лямбды — [Name, &OutArray, OutFailReason]
174 Объявляет — TOptional<FText> ArrayError = ReadArray<TYPE>(RootObject, Name, OutArray);
175 Если (ArrayError)
177   Если (OutFailReason)
179     Записывает в *OutFailReason значение MoveTemp(*ArrayError)
182   Возвращает false
185 Возвращает true
```

<a id="sym-1512655"></a>

## REQUIRE

Source/Runtime/Projects/Private/Tests/RapidJsonPluginLoadingTests.cpp, строка 51 · prototype

```
REQUIRE(FJsonSerializer::Deserialize (Reader,DefaultRoot))
```

[Одноимённые определения макроса](macros.md#macro-1728)

<a id="sym-1512656"></a>

## __anonc1148d380102

Source/Runtime/Projects/Private/Tests/RapidJsonPluginLoadingTests.cpp, строка 65 · function

```
__anonc1148d380102(const TCHAR* FieldName)
```

Лямбда AST · строки 65–112

```
64 Захват лямбды — [&Default = DefaultRoot, Rapid = *RapidRoot]
66 Объявляет — int32 DefaultInt32{};
67 Объявляет — int32 RapidInt32{};
68 Объявляет — const bool bDefaultInt32Found = Default->TryGetNumberField(FieldName, DefaultInt32);
69 Объявляет — const bool bRapidInt32Found = TryGetNumberField(Rapid, FieldName, RapidInt32);
70 Вызывает REQUIRE_MESSAGE(*FString::Printf(TEXT("%s: int32 Parse Mismatch: %d vs %d"), FieldName, int32(bDefaultInt32Found), int32(bRapidInt32Found)), bDefaultInt32Found == bRapidInt32Found)
71 Вызывает REQUIRE_MESSAGE(*FString::Printf(TEXT("%s: int32 Mismatch: %d vs %d"), FieldName, DefaultInt32, RapidInt32), DefaultInt32 == RapidInt32)
73 Объявляет — uint32 DefaultUint32{};
74 Объявляет — uint32 RapidUint32{};
75 Объявляет — const bool bDefaultUint32Found = Default->TryGetNumberField(FieldName, DefaultUint32);
76 Объявляет — const bool bRapidUint32Found = TryGetNumberField(Rapid, FieldName, RapidUint32);
77 Вызывает REQUIRE_MESSAGE(*FString::Printf(TEXT("%s: uint32 Parse Mismatch: %d vs %d"), FieldName, int32(bDefaultUint32Found), int32(bRapidUint32Found)), bDefaultUint32Found == bRapidUint32Found)
78 Вызывает REQUIRE_MESSAGE(*FString::Printf(TEXT("%s: uint32 Mismatch: %u vs %u"), FieldName, DefaultUint32, RapidUint32), DefaultUint32 == RapidUint32)
80 Объявляет — bool DefaultBool{};
81 Объявляет — bool RapidBool{};
82 Объявляет — const bool bDefaultBoolFound = Default->TryGetBoolField(FieldName, DefaultBool);
83 Объявляет — const bool bRapidBoolFound = TryGetBoolField(Rapid, FieldName, RapidBool);
84 Вызывает REQUIRE_MESSAGE(*FString::Printf(TEXT("%s: Bool Parse Mismatch: %d vs %d"), FieldName, int32(bDefaultBoolFound), int32(bRapidBoolFound)), bDefaultBoolFound == bRapidBoolFound)
85 Вызывает REQUIRE_MESSAGE(TEXT("Bool Mismatch"), DefaultBool == RapidBool)
87 Объявляет — FString DefaultString{};
88 Объявляет — FString RapidString{};
89 Объявляет — const bool bDefaultStringFound = Default->TryGetStringField(FieldName, DefaultString);
90 Объявляет — const bool bRapidStringFound = TryGetStringField(Rapid, FieldName, RapidString);
91 Вызывает REQUIRE_MESSAGE(*FString::Printf(TEXT("%s: String Parse Mismatch: %d vs %d"), FieldName, int32(bDefaultStringFound), int32(bRapidStringFound)), bDefaultStringFound == bRapidStringFound)
92 Вызывает REQUIRE_MESSAGE(TEXT("String Mismatch"), DefaultString == RapidString)
94 Объявляет — const TArray<TSharedPtr<FJsonValue>>* DefaultArray{};
95 Объявляет — TOptional<FConstArray> RapidArray = GetArrayField(Rapid, FieldName);
96 Вызывает REQUIRE_MESSAGE(*FString::Printf(TEXT("%s: Array Parse Mismatch"), FieldName), Default->TryGetArrayField(FieldName, DefaultArray) == RapidArray.IsSet())
98 Если (DefaultArray && RapidArray.IsSet())
100   Вызывает REQUIRE_MESSAGE(TEXT("Array Size Mismatch"), DefaultArray->Num() == RapidArray->Size())
103 Объявляет — const TSharedPtr<FJsonObject>* DefaultChildObject{};
104 Объявляет — TOptional<FConstObject> RapidChildObject = GetObjectField(Rapid, FieldName);
105 Вызывает REQUIRE_MESSAGE(*FString::Printf(TEXT("%s: Object Parse Mismatch"), FieldName), Default->TryGetObjectField(FieldName, DefaultChildObject) == RapidChildObject.IsSet())
107 Объявляет — TSharedPtr<FJsonValue> DefaultNull = Default->TryGetField(FieldName);
108 Объявляет — const bool HasDefaultNull = DefaultNull ? DefaultNull->Type == EJson::Null : false;
109 Объявляет — const bool HasRapidNull = HasNullField(Rapid, FieldName);
111 Вызывает REQUIRE_MESSAGE(*FString::Printf(TEXT("%s: Null Type Parse Mismatch"), FieldName), HasDefaultNull == HasRapidNull)
```

<a id="sym-1512657"></a>

## FProjectsLoadingPluginDescriptorTestsHelper::Read

Source/Runtime/Projects/Private/Tests/RapidJsonPluginLoadingTests.cpp, строка 134 · function

```
bool FProjectsLoadingPluginDescriptorTestsHelper::Read(FProjectDescriptor & ProjectDescriptor,const UE::Json::FConstObject Object,const FString & PathToProject,FText & OutFailReason)
```

Возвращает результат ProjectDescriptor.Read с аргументами Object, PathToProject, OutFailReason. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–137

```
136 Возвращает ProjectDescriptor.Read(Object, PathToProject, OutFailReason)
```

<a id="sym-1512658"></a>

## REQUIRE

Source/Runtime/Projects/Private/Tests/RapidJsonPluginLoadingTests.cpp, строка 427 · prototype

```
REQUIRE(RootObject)
```

[Одноимённые определения макроса](macros.md#macro-1728)

<a id="sym-1512659"></a>

## REQUIRE

Source/Runtime/Projects/Private/Tests/RapidJsonPluginLoadingTests.cpp, строка 479 · prototype

```
REQUIRE(TryGetNumberField (* RapidRoot,TEXT ("Aaa"),AAA))
```

[Одноимённые определения макроса](macros.md#macro-1728)

<a id="sym-1512660"></a>

## REQUIRE

Source/Runtime/Projects/Private/Tests/RapidJsonPluginLoadingTests.cpp, строка 480 · prototype

```
REQUIRE(TryGetNumberField (* RapidRoot,TEXT ("Bbb"),BBB))
```

[Одноимённые определения макроса](macros.md#macro-1728)

<a id="sym-1512661"></a>

## REQUIRE

Source/Runtime/Projects/Private/Tests/RapidJsonPluginLoadingTests.cpp, строка 481 · prototype

```
REQUIRE(TryGetNumberField (* RapidRoot,TEXT ("Ccc"),CCC))
```

[Одноимённые определения макроса](macros.md#macro-1728)

<a id="sym-1512662"></a>

## EVerseScope::FromString

Source/Runtime/Projects/Private/VerseScope.cpp, строка 5 · function

```
TOptional<EVerseScope::Type> EVerseScope::FromString(const TCHAR * Text)
```

AST · строки 5–27

```
7 Если (!FCString::Stricmp(Text, TEXT("PublicAPI")))
9   Возвращает { EVerseScope::PublicAPI }
11 Иначе
11   Если (!FCString::Stricmp(Text, TEXT("InternalAPI")))
13     Возвращает { EVerseScope::InternalAPI }
15   Иначе
15     Если (!FCString::Stricmp(Text, TEXT("PublicUser")))
17       Возвращает { EVerseScope::PublicUser }
19     Иначе
19       Если (!FCString::Stricmp(Text, TEXT("InternalUser")))
21         Возвращает { EVerseScope::InternalUser }
23       Иначе
25         Возвращает {}
```

<a id="sym-1512663"></a>

## EVerseScope::ToString

Source/Runtime/Projects/Private/VerseScope.cpp, строка 29 · function

```
const TCHAR * EVerseScope::ToString(const Type Value)
```

AST · строки 29–41

```
31 Выбор ветви — switch (Value)
33   Ветка PublicAPI
33     Возвращает TEXT("PublicAPI")
34   Ветка InternalAPI
34     Возвращает TEXT("InternalAPI")
35   Ветка PublicUser
35     Возвращает TEXT("PublicUser")
36   Ветка InternalUser
36     Возвращает TEXT("InternalUser")
37   Ветка default
38     Вызывает ensure(false)
39     Возвращает TEXT("<unknown>")
```

<a id="sym-1512664"></a>

## FCustomBuildSteps::IsEmpty

Source/Runtime/Projects/Public/CustomBuildSteps.h, строка 22 · prototype

```
bool FCustomBuildSteps::IsEmpty() const
```

[Разбор связанной реализации](symbols-1513.md#sym-1512130)

Комментарий исходника

```
Whether this object is empty
```

<a id="sym-1512665"></a>

## FCustomBuildSteps::Read

Source/Runtime/Projects/Public/CustomBuildSteps.h, строка 25 · prototype

```
void FCustomBuildSteps::Read(const FJsonObject & Object,const FString & FieldName)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512132)

Комментарий исходника

```
Reads the descriptor from the given JSON object
```

<a id="sym-1512666"></a>

## FCustomBuildSteps::Write

Source/Runtime/Projects/Public/CustomBuildSteps.h, строка 28 · prototype

```
void FCustomBuildSteps::Write(TJsonWriter<> & Writer,const FString & FieldName) const
```

[Разбор связанной реализации](symbols-1513.md#sym-1512134)

Комментарий исходника

```
Writes the CustomBuildSteps to JSON
```

<a id="sym-1512667"></a>

## FCustomBuildSteps::UpdateJson

Source/Runtime/Projects/Public/CustomBuildSteps.h, строка 31 · prototype

```
void FCustomBuildSteps::UpdateJson(FJsonObject & JsonObject,const FString & FieldName) const
```

[Разбор связанной реализации](symbols-1513.md#sym-1512135)

Комментарий исходника

```
Updates the given json object with this CustomBuildSteps
```

<a id="sym-1512668"></a>

## FExternalPluginPath::operator ==

Source/Runtime/Projects/Public/Interfaces/IPluginManager.h, строка 74 · function

```
bool FExternalPluginPath::operator ==(const FExternalPluginPath & Other) const
```

AST · строки 74–77

```
76 Возвращает (Other.Path == Path) && (Other.Source == Source)
```

<a id="sym-1512669"></a>

## GetTypeHash

Source/Runtime/Projects/Public/Interfaces/IPluginManager.h, строка 79 · function

```
uint32 GetTypeHash(const FExternalPluginPath & ExternalPluginPath)
```

AST · строки 79–82

```
81 Возвращает HashCombine(GetTypeHash(ExternalPluginPath.Path), GetTypeHash(ExternalPluginPath.Source))
```

<a id="sym-1512670"></a>

## IPlugin::~IPlugin

Source/Runtime/Projects/Public/Interfaces/IPluginManager.h, строка 114 · prototype

```
IPlugin::~IPlugin()
```

Явное объявление · строки 114–114

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1512671"></a>

## IPlugin::GetName

Source/Runtime/Projects/Public/Interfaces/IPluginManager.h, строка 121 · prototype

```
const FString & IPlugin::GetName() const
```

Явное объявление · строки 121–121

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1512672"></a>

## IPlugin::GetFriendlyName

Source/Runtime/Projects/Public/Interfaces/IPluginManager.h, строка 126 · prototype

```
const FString & IPlugin::GetFriendlyName() const
```

Явное объявление · строки 126–126

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1512673"></a>

## IPlugin::GetDescriptorFileName

Source/Runtime/Projects/Public/Interfaces/IPluginManager.h, строка 133 · prototype

```
const FString & IPlugin::GetDescriptorFileName() const
```

Явное объявление · строки 133–133

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1512674"></a>

## IPlugin::GetBaseDir

Source/Runtime/Projects/Public/Interfaces/IPluginManager.h, строка 140 · prototype

```
FString IPlugin::GetBaseDir() const
```

Явное объявление · строки 140–140

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1512675"></a>

## IPlugin::GetExtensionBaseDirs

Source/Runtime/Projects/Public/Interfaces/IPluginManager.h, строка 147 · prototype

```
TArray<FString> IPlugin::GetExtensionBaseDirs() const
```

Явное объявление · строки 147–147

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1512676"></a>

## IPlugin::GetContentDir

Source/Runtime/Projects/Public/Interfaces/IPluginManager.h, строка 154 · prototype

```
FString IPlugin::GetContentDir() const
```

Явное объявление · строки 154–154

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1512677"></a>

## IPlugin::GetMountedAssetPath

Source/Runtime/Projects/Public/Interfaces/IPluginManager.h, строка 161 · prototype

```
FString IPlugin::GetMountedAssetPath() const
```

Явное объявление · строки 161–161

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1512678"></a>

## IPlugin::GetType

Source/Runtime/Projects/Public/Interfaces/IPluginManager.h, строка 168 · prototype

```
EPluginType IPlugin::GetType() const
```

Явное объявление · строки 168–168

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1512679"></a>

## IPlugin::IsEnabled

Source/Runtime/Projects/Public/Interfaces/IPluginManager.h, строка 175 · prototype

```
bool IPlugin::IsEnabled() const
```

Явное объявление · строки 175–175

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1512680"></a>

## IPlugin::IsEnabledByDefault

Source/Runtime/Projects/Public/Interfaces/IPluginManager.h, строка 182 · prototype

```
bool IPlugin::IsEnabledByDefault(bool bAllowEnginePluginsEnabledByDefault) const
```

Явное объявление · строки 182–182

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1512681"></a>

## IPlugin::IsMounted

Source/Runtime/Projects/Public/Interfaces/IPluginManager.h, строка 189 · prototype

```
bool IPlugin::IsMounted() const
```

Явное объявление · строки 189–189

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1512682"></a>

## IPlugin::IsHidden

Source/Runtime/Projects/Public/Interfaces/IPluginManager.h, строка 196 · prototype

```
bool IPlugin::IsHidden() const
```

Явное объявление · строки 196–196

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1512683"></a>

## IPlugin::CanContainContent

Source/Runtime/Projects/Public/Interfaces/IPluginManager.h, строка 203 · prototype

```
bool IPlugin::CanContainContent() const
```

Явное объявление · строки 203–203

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1512684"></a>

## IPlugin::CanContainVerse

Source/Runtime/Projects/Public/Interfaces/IPluginManager.h, строка 210 · prototype

```
bool IPlugin::CanContainVerse() const
```

Явное объявление · строки 210–210

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1512685"></a>

## IPlugin::GetVersePath

Source/Runtime/Projects/Public/Interfaces/IPluginManager.h, строка 217 · prototype

```
const FString & IPlugin::GetVersePath() const
```

Явное объявление · строки 217–217

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1512686"></a>

## IPlugin::GetDeprecatedEngineVersion

Source/Runtime/Projects/Public/Interfaces/IPluginManager.h, строка 225 · prototype

```
const FString & IPlugin::GetDeprecatedEngineVersion() const
```

Явное объявление · строки 225–225

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1512687"></a>

## IPlugin::GetVerseVersion

Source/Runtime/Projects/Public/Interfaces/IPluginManager.h, строка 230 · prototype

```
TOptional<uint32> IPlugin::GetVerseVersion() const
```

Явное объявление · строки 230–230

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1512688"></a>

## IPlugin::IsSceneGraphEnabled

Source/Runtime/Projects/Public/Interfaces/IPluginManager.h, строка 235 · prototype

```
bool IPlugin::IsSceneGraphEnabled() const
```

Явное объявление · строки 235–235

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1512689"></a>

## IPlugin::IsSceneGraphAnimationEnabled

Source/Runtime/Projects/Public/Interfaces/IPluginManager.h, строка 240 · prototype

```
bool IPlugin::IsSceneGraphAnimationEnabled() const
```

Явное объявление · строки 240–240

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1512690"></a>

## IPlugin::IsRootPlugin

Source/Runtime/Projects/Public/Interfaces/IPluginManager.h, строка 246 · prototype

```
bool IPlugin::IsRootPlugin() const
```

Явное объявление · строки 246–246

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1512691"></a>

## IPlugin::GetLoadedFrom

Source/Runtime/Projects/Public/Interfaces/IPluginManager.h, строка 253 · prototype

```
EPluginLoadedFrom IPlugin::GetLoadedFrom() const
```

Явное объявление · строки 253–253

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1512692"></a>

## IPlugin::GetDescriptor

Source/Runtime/Projects/Public/Interfaces/IPluginManager.h, строка 260 · prototype

```
const FPluginDescriptor & IPlugin::GetDescriptor() const
```

Явное объявление · строки 260–260

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1512693"></a>

## IPlugin::UpdateDescriptor

Source/Runtime/Projects/Public/Interfaces/IPluginManager.h, строка 269 · prototype

```
bool IPlugin::UpdateDescriptor(const FPluginDescriptor & NewDescriptor,FText & OutFailReason)
```

Явное объявление · строки 269–269

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1512694"></a>

## IPlugin::GetDescriptorJson

Source/Runtime/Projects/Public/Interfaces/IPluginManager.h, строка 277 · prototype

```
const TSharedPtr<FJsonObject> & IPlugin::GetDescriptorJson()
```

Явное объявление · строки 277–277

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1512695"></a>

## IPluginManager::~IPluginManager

Source/Runtime/Projects/Public/Interfaces/IPluginManager.h, строка 287 · prototype

```
IPluginManager::~IPluginManager()
```

Явное объявление · строки 287–287

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1512696"></a>

## IPluginManager::RefreshPluginsList

Source/Runtime/Projects/Public/Interfaces/IPluginManager.h, строка 292 · prototype

```
void IPluginManager::RefreshPluginsList()
```

Явное объявление · строки 292–292

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1512697"></a>

## IPluginManager::AddToPluginsList

Source/Runtime/Projects/Public/Interfaces/IPluginManager.h, строка 299 · prototype

```
bool IPluginManager::AddToPluginsList(const FString & PluginFilename,FText * OutFailReason=nullptr)
```

Явное объявление · строки 299–299

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1512698"></a>

## IPluginManager::RemoveFromPluginsList

Source/Runtime/Projects/Public/Interfaces/IPluginManager.h, строка 306 · prototype

```
bool IPluginManager::RemoveFromPluginsList(const FString & PluginFilename,FText * OutFailReason=nullptr)
```

Явное объявление · строки 306–306

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1512699"></a>

## IPluginManager::LoadModulesForEnabledPlugins

Source/Runtime/Projects/Public/Interfaces/IPluginManager.h, строка 314 · prototype

```
bool IPluginManager::LoadModulesForEnabledPlugins(const ELoadingPhase::Type LoadingPhase)
```

Явное объявление · строки 314–314

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1512700"></a>

## IPluginManager::GetLastCompletedLoadingPhase

Source/Runtime/Projects/Public/Interfaces/IPluginManager.h, строка 317 · prototype

```
ELoadingPhase::Type IPluginManager::GetLastCompletedLoadingPhase() const
```

Явное объявление · строки 317–317

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1512701"></a>

## IPluginManager::DECLARE_EVENT_TwoParams

Source/Runtime/Projects/Public/Interfaces/IPluginManager.h, строка 322 · prototype

```
IPluginManager::DECLARE_EVENT_TwoParams(IPluginManager,FLoadingModulesForPhaseEvent,ELoadingPhase::Type,bool)
```

Явное объявление · строки 322–322

```
Объявляет событие. Аргументы объявления — (IPluginManager,FLoadingModulesForPhaseEvent,ELoadingPhase::Type,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:60  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type))
```

<a id="sym-1512702"></a>

## IPluginManager::OnLoadingPhaseComplete

Source/Runtime/Projects/Public/Interfaces/IPluginManager.h, строка 323 · prototype

```
FLoadingModulesForPhaseEvent & IPluginManager::OnLoadingPhaseComplete()
```

Явное объявление · строки 323–323

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1512703"></a>

## IPluginManager::GetLocalizationPathsForEnabledPlugins

Source/Runtime/Projects/Public/Interfaces/IPluginManager.h, строка 330 · prototype

```
void IPluginManager::GetLocalizationPathsForEnabledPlugins(TArray<FString> & OutLocResPaths)
```

Явное объявление · строки 330–330

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1512704"></a>

## IPluginManager::DECLARE_DELEGATE_TwoParams

Source/Runtime/Projects/Public/Interfaces/IPluginManager.h, строка 333 · prototype

```
IPluginManager::DECLARE_DELEGATE_TwoParams(FRegisterMountPointDelegate,const FString &,const FString &)
```

Явное объявление · строки 333–333

```
Объявляет одноадресный делегат. Аргументы объявления — (FRegisterMountPointDelegate,const FString &,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1512705"></a>

## IPluginManager::SetRegisterMountPointDelegate

Source/Runtime/Projects/Public/Interfaces/IPluginManager.h, строка 341 · prototype

```
void IPluginManager::SetRegisterMountPointDelegate(const FRegisterMountPointDelegate & Delegate)
```

Явное объявление · строки 341–341

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1512706"></a>

## IPluginManager::SetUnRegisterMountPointDelegate

Source/Runtime/Projects/Public/Interfaces/IPluginManager.h, строка 349 · prototype

```
void IPluginManager::SetUnRegisterMountPointDelegate(const FRegisterMountPointDelegate & Delegate)
```

Явное объявление · строки 349–349

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1512707"></a>

## IPluginManager::AreRequiredPluginsAvailable

Source/Runtime/Projects/Public/Interfaces/IPluginManager.h, строка 356 · prototype

```
bool IPluginManager::AreRequiredPluginsAvailable()
```

Явное объявление · строки 356–356

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1512708"></a>

## IPluginManager::DECLARE_MULTICAST_DELEGATE_ThreeParams

Source/Runtime/Projects/Public/Interfaces/IPluginManager.h, строка 359 · prototype

```
IPluginManager::DECLARE_MULTICAST_DELEGATE_ThreeParams(FGetExplanationForUnavailablePackageWithPluginInfoDelegate,const FString &,class IPlugin *,FStringBuilderBase &)
```

Явное объявление · строки 359–359

```
Объявляет многоадресный делегат. Аргументы объявления — (FGetExplanationForUnavailablePackageWithPluginInfoDelegate,const FString &,class IPlugin *,FStringBuilderBase &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1512709"></a>

## IPluginManager::GetExplanationForUnavailablePackageWithPluginInfoDelegate

Source/Runtime/Projects/Public/Interfaces/IPluginManager.h, строка 366 · prototype

```
FGetExplanationForUnavailablePackageWithPluginInfoDelegate & IPluginManager::GetExplanationForUnavailablePackageWithPluginInfoDelegate()
```

Явное объявление · строки 366–366

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1512710"></a>

## IPluginManager::GetExplanationForUnavailablePackage

Source/Runtime/Projects/Public/Interfaces/IPluginManager.h, строка 375 · prototype

```
void IPluginManager::GetExplanationForUnavailablePackage(const FName & UnavailablePackageName,FStringBuilderBase & InOutExplanation)
```

Явное объявление · строки 375–375

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1512711"></a>

## IPluginManager::CheckModuleCompatibility

Source/Runtime/Projects/Public/Interfaces/IPluginManager.h, строка 385 · prototype

```
bool IPluginManager::CheckModuleCompatibility(TArray<FString> & OutIncompatibleModules,TArray<FString> & OutIncompatibleEngineModules)
```

Явное объявление · строки 385–385

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1512712"></a>

## IPluginManager::FindPlugin

Source/Runtime/Projects/Public/Interfaces/IPluginManager.h, строка 393 · prototype

```
TSharedPtr<IPlugin> IPluginManager::FindPlugin(const FStringView Name)
```

Явное объявление · строки 393–393

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1512713"></a>

## IPluginManager::FindPlugin

Source/Runtime/Projects/Public/Interfaces/IPluginManager.h, строка 394 · prototype

```
TSharedPtr<IPlugin> IPluginManager::FindPlugin(const ANSICHAR * Name)
```

Явное объявление · строки 394–394

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1512714"></a>

## IPluginManager::FindPluginFromPath

Source/Runtime/Projects/Public/Interfaces/IPluginManager.h, строка 396 · prototype

```
TSharedPtr<IPlugin> IPluginManager::FindPluginFromPath(const FString & PluginPath)
```

Явное объявление · строки 396–396

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1512715"></a>

## IPluginManager::FindPluginFromDescriptor

Source/Runtime/Projects/Public/Interfaces/IPluginManager.h, строка 397 · prototype

```
TSharedPtr<IPlugin> IPluginManager::FindPluginFromDescriptor(const FPluginReferenceDescriptor & PluginDesc)
```

Явное объявление · строки 397–397

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1512716"></a>

## IPluginManager::FindEnabledPlugin

Source/Runtime/Projects/Public/Interfaces/IPluginManager.h, строка 404 · prototype

```
TSharedPtr<IPlugin> IPluginManager::FindEnabledPlugin(const FStringView Name)
```

Явное объявление · строки 404–404

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1512717"></a>

## IPluginManager::FindEnabledPlugin

Source/Runtime/Projects/Public/Interfaces/IPluginManager.h, строка 405 · prototype

```
TSharedPtr<IPlugin> IPluginManager::FindEnabledPlugin(const ANSICHAR * Name)
```

Явное объявление · строки 405–405

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1512718"></a>

## IPluginManager::FindEnabledPluginFromPath

Source/Runtime/Projects/Public/Interfaces/IPluginManager.h, строка 407 · prototype

```
TSharedPtr<IPlugin> IPluginManager::FindEnabledPluginFromPath(const FString & PluginPath)
```

Явное объявление · строки 407–407

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1512719"></a>

## IPluginManager::FindEnabledPluginFromDescriptor

Source/Runtime/Projects/Public/Interfaces/IPluginManager.h, строка 408 · prototype

```
TSharedPtr<IPlugin> IPluginManager::FindEnabledPluginFromDescriptor(const FPluginReferenceDescriptor & PluginDesc)
```

Явное объявление · строки 408–408

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1512720"></a>

## IPluginManager::CanEnablePluginInCurrentTarget

Source/Runtime/Projects/Public/Interfaces/IPluginManager.h, строка 413 · prototype

```
bool IPluginManager::CanEnablePluginInCurrentTarget(const FStringView Name)
```

Явное объявление · строки 413–413

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1512721"></a>

## IPluginManager::CanEnablePluginInCurrentTarget

Source/Runtime/Projects/Public/Interfaces/IPluginManager.h, строка 414 · prototype

```
bool IPluginManager::CanEnablePluginInCurrentTarget(const ANSICHAR * Name)
```

Явное объявление · строки 414–414

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1512722"></a>

## IPluginManager::FindPluginsUnderDirectory

Source/Runtime/Projects/Public/Interfaces/IPluginManager.h, строка 421 · prototype

```
void IPluginManager::FindPluginsUnderDirectory(const FString & Directory,TArray<FString> & OutPluginFilePaths)
```

Явное объявление · строки 421–421

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1512723"></a>

## IPluginManager::GetEnabledPlugins

Source/Runtime/Projects/Public/Interfaces/IPluginManager.h, строка 428 · prototype

```
TArray<TSharedRef<IPlugin>> IPluginManager::GetEnabledPlugins()
```

Явное объявление · строки 428–428

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1512724"></a>

## IPluginManager::GetEnabledPluginsWithContent

Source/Runtime/Projects/Public/Interfaces/IPluginManager.h, строка 435 · prototype

```
TArray<TSharedRef<IPlugin>> IPluginManager::GetEnabledPluginsWithContent() const
```

Явное объявление · строки 435–435

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1512725"></a>

## IPluginManager::GetEnabledPluginsWithVerse

Source/Runtime/Projects/Public/Interfaces/IPluginManager.h, строка 442 · prototype

```
TArray<TSharedRef<IPlugin>> IPluginManager::GetEnabledPluginsWithVerse() const
```

Явное объявление · строки 442–442

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1512726"></a>

## IPluginManager::GetEnabledPluginsWithContentOrVerse

Source/Runtime/Projects/Public/Interfaces/IPluginManager.h, строка 447 · prototype

```
TArray<TSharedRef<IPlugin>> IPluginManager::GetEnabledPluginsWithContentOrVerse() const
```

Явное объявление · строки 447–447

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1512727"></a>

## IPluginManager::GetDiscoveredPlugins

Source/Runtime/Projects/Public/Interfaces/IPluginManager.h, строка 454 · prototype

```
TArray<TSharedRef<IPlugin>> IPluginManager::GetDiscoveredPlugins()
```

Явное объявление · строки 454–454

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1512728"></a>

## IPluginManager::GetPluginsEnabledAtStartup

Source/Runtime/Projects/Public/Interfaces/IPluginManager.h, строка 463 · prototype

```
UE_INTERNAL const TSet<FString> & IPluginManager::GetPluginsEnabledAtStartup() const
```

Явное объявление · строки 463–463

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1512729"></a>

## IPluginManager::GetBuiltInPluginNames

Source/Runtime/Projects/Public/Interfaces/IPluginManager.h, строка 469 · prototype

```
const TSet<FString> & IPluginManager::GetBuiltInPluginNames() const
```

Явное объявление · строки 469–469

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1512730"></a>

## IPluginManager::GetModuleOwnerPlugin

Source/Runtime/Projects/Public/Interfaces/IPluginManager.h, строка 474 · prototype

```
TSharedPtr<IPlugin> IPluginManager::GetModuleOwnerPlugin(FName ModuleName) const
```

Явное объявление · строки 474–474

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1512731"></a>

## IPluginManager::AddPluginSearchPath

Source/Runtime/Projects/Public/Interfaces/IPluginManager.h, строка 486 · prototype

```
bool IPluginManager::AddPluginSearchPath(const FString & ExtraDiscoveryPath,bool bRefresh=true)
```

Явное объявление · строки 486–486

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1512732"></a>

## IPluginManager::RemovePluginSearchPath

Source/Runtime/Projects/Public/Interfaces/IPluginManager.h, строка 496 · prototype

```
bool IPluginManager::RemovePluginSearchPath(const FString & PathToRemove,bool bRefresh=true)
```

Явное объявление · строки 496–496

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1512733"></a>

## IPluginManager::GetAdditionalPluginSearchPaths

Source/Runtime/Projects/Public/Interfaces/IPluginManager.h, строка 502 · prototype

```
const TSet<FString> & IPluginManager::GetAdditionalPluginSearchPaths() const
```

Явное объявление · строки 502–502

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1512734"></a>

## IPluginManager::GetExternalPluginSources

Source/Runtime/Projects/Public/Interfaces/IPluginManager.h, строка 508 · prototype

```
void IPluginManager::GetExternalPluginSources(TSet<FExternalPluginPath> & OutPluginSources) const
```

Явное объявление · строки 508–508

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1512735"></a>

## IPluginManager::GetPluginsWithPakFile

Source/Runtime/Projects/Public/Interfaces/IPluginManager.h, строка 513 · prototype

```
TArray<TSharedRef<IPlugin>> IPluginManager::GetPluginsWithPakFile() const
```

Явное объявление · строки 513–513

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1512736"></a>

## IPluginManager::DECLARE_EVENT_OneParam

Source/Runtime/Projects/Public/Interfaces/IPluginManager.h, строка 518 · prototype

```
IPluginManager::DECLARE_EVENT_OneParam(IPluginManager,FNewPluginMountedEvent,IPlugin &)
```

Явное объявление · строки 518–518

```
Объявляет событие. Аргументы объявления — (IPluginManager,FNewPluginMountedEvent,IPlugin &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1512737"></a>

## IPluginManager::OnNewPluginCreated

Source/Runtime/Projects/Public/Interfaces/IPluginManager.h, строка 523 · prototype

```
FNewPluginMountedEvent & IPluginManager::OnNewPluginCreated()
```

Явное объявление · строки 523–523

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1512738"></a>

## IPluginManager::OnNewPluginMounted

Source/Runtime/Projects/Public/Interfaces/IPluginManager.h, строка 528 · prototype

```
FNewPluginMountedEvent & IPluginManager::OnNewPluginMounted()
```

Явное объявление · строки 528–528

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1512739"></a>

## IPluginManager::OnNewPluginContentMounted

Source/Runtime/Projects/Public/Interfaces/IPluginManager.h, строка 533 · prototype

```
FNewPluginMountedEvent & IPluginManager::OnNewPluginContentMounted()
```

Явное объявление · строки 533–533

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1512740"></a>

## IPluginManager::OnPluginEdited

Source/Runtime/Projects/Public/Interfaces/IPluginManager.h, строка 538 · prototype

```
FNewPluginMountedEvent & IPluginManager::OnPluginEdited()
```

Явное объявление · строки 538–538

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1512741"></a>

## IPluginManager::OnPluginUnmounted

Source/Runtime/Projects/Public/Interfaces/IPluginManager.h, строка 543 · prototype

```
FNewPluginMountedEvent & IPluginManager::OnPluginUnmounted()
```

Явное объявление · строки 543–543

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1512742"></a>

## IPluginManager::MountNewlyCreatedPlugin

Source/Runtime/Projects/Public/Interfaces/IPluginManager.h, строка 548 · prototype

```
void IPluginManager::MountNewlyCreatedPlugin(const FString & PluginName)
```

Явное объявление · строки 548–548

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1512743"></a>

## IPluginManager::MountExplicitlyLoadedPlugin

Source/Runtime/Projects/Public/Interfaces/IPluginManager.h, строка 556 · prototype

```
bool IPluginManager::MountExplicitlyLoadedPlugin(const FString & PluginName,ELoadingPhase::Type MaxLoadingPhase=ELoadingPhase::Max)
```

Явное объявление · строки 556–556

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1512744"></a>

## IPluginManager::MountExplicitlyLoadedPlugin_FromFileName

Source/Runtime/Projects/Public/Interfaces/IPluginManager.h, строка 557 · prototype

```
bool IPluginManager::MountExplicitlyLoadedPlugin_FromFileName(const FString & PluginFileName)
```

Явное объявление · строки 557–557

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1512745"></a>

## IPluginManager::MountExplicitlyLoadedPlugin_FromDescriptor

Source/Runtime/Projects/Public/Interfaces/IPluginManager.h, строка 558 · prototype

```
bool IPluginManager::MountExplicitlyLoadedPlugin_FromDescriptor(const FPluginReferenceDescriptor & PluginDescriptor)
```

Явное объявление · строки 558–558

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1512746"></a>

## IPluginManager::MountExplicitlyLoadedPluginLocalizationData

Source/Runtime/Projects/Public/Interfaces/IPluginManager.h, строка 570 · prototype

```
bool IPluginManager::MountExplicitlyLoadedPluginLocalizationData(const FString & PluginName,TUniqueFunction<void (bool bLoadedLocalization,const FString & PluginName)> && Notification=nullptr)
```

Явное объявление · строки 570–570

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1512747"></a>

## IPluginManager::UnmountExplicitlyLoadedPluginLocalizationData

Source/Runtime/Projects/Public/Interfaces/IPluginManager.h, строка 583 · prototype

```
bool IPluginManager::UnmountExplicitlyLoadedPluginLocalizationData(const FString & PluginName,TUniqueFunction<void (bool bUnloadedLocalization,const FString & PluginName)> && Notification=nullptr)
```

Явное объявление · строки 583–583

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1512748"></a>

## IPluginManager::UnmountExplicitlyLoadedPlugin

Source/Runtime/Projects/Public/Interfaces/IPluginManager.h, строка 588 · prototype

```
bool IPluginManager::UnmountExplicitlyLoadedPlugin(const FString & PluginName,FText * OutReason)
```

Явное объявление · строки 588–588

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1512749"></a>

## IPluginManager::UnmountExplicitlyLoadedPlugin

Source/Runtime/Projects/Public/Interfaces/IPluginManager.h, строка 589 · prototype

```
bool IPluginManager::UnmountExplicitlyLoadedPlugin(const FString & PluginName,FText * OutReason,bool bAllowUnloadCode)
```

Явное объявление · строки 589–589

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1512750"></a>

## IPluginManager::GetPluginDependencies

Source/Runtime/Projects/Public/Interfaces/IPluginManager.h, строка 594 · prototype

```
bool IPluginManager::GetPluginDependencies(const FString & PluginName,TArray<FPluginReferenceDescriptor> & PluginDependencies)
```

Явное объявление · строки 594–594

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1512751"></a>

## IPluginManager::GetPluginDependencies_FromFileName

Source/Runtime/Projects/Public/Interfaces/IPluginManager.h, строка 595 · prototype

```
bool IPluginManager::GetPluginDependencies_FromFileName(const FString & PluginFileName,TArray<FPluginReferenceDescriptor> & PluginDependencies)
```

Явное объявление · строки 595–595

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1512752"></a>

## IPluginManager::GetPluginDependencies_FromDescriptor

Source/Runtime/Projects/Public/Interfaces/IPluginManager.h, строка 596 · prototype

```
bool IPluginManager::GetPluginDependencies_FromDescriptor(const FPluginReferenceDescriptor & PluginDescriptor,TArray<FPluginReferenceDescriptor> & PluginDependencies)
```

Явное объявление · строки 596–596

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1512753"></a>

## IPluginManager::PackageNameFromModuleName

Source/Runtime/Projects/Public/Interfaces/IPluginManager.h, строка 601 · prototype

```
FName IPluginManager::PackageNameFromModuleName(FName ModuleName)
```

Явное объявление · строки 601–601

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1512754"></a>

## IPluginManager::EnumerateVersePathMountPoints

Source/Runtime/Projects/Public/Interfaces/IPluginManager.h, строка 609 · prototype

```
UE_INTERNAL void IPluginManager::EnumerateVersePathMountPoints(const UE::Core::FVersePath & VersePath,TFunctionRef<bool (FStringView,FStringView)> Callback)
```

Явное объявление · строки 609–609

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1512755"></a>

## IPluginManager::RequiresTempTargetForCodePlugin

Source/Runtime/Projects/Public/Interfaces/IPluginManager.h, строка 621 · prototype

```
bool IPluginManager::RequiresTempTargetForCodePlugin(const FProjectDescriptor * ProjectDescriptor,const FString & Platform,EBuildConfiguration Configuration,EBuildTargetType TargetType,FText & OutReason)
```

Явное объявление · строки 621–621

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1512756"></a>

## IPluginManager::IntegratePluginsIntoConfig

Source/Runtime/Projects/Public/Interfaces/IPluginManager.h, строка 633 · function

```
bool IPluginManager::IntegratePluginsIntoConfig(FConfigCacheIni & ConfigSystem,const TCHAR * EngineIniName,const TCHAR * PlatformName,const TCHAR * StagedPluginsFile)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 633–633

```
633 Возвращает false
```

<a id="sym-1512757"></a>

## IPluginManager::SetBinariesRootDirectories

Source/Runtime/Projects/Public/Interfaces/IPluginManager.h, строка 638 · prototype

```
void IPluginManager::SetBinariesRootDirectories(const FString & EngineBinariesRootDir,const FString & ProjectBinariesRootDir)
```

Явное объявление · строки 638–638

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1512758"></a>

## IPluginManager::SetPreloadBinaries

Source/Runtime/Projects/Public/Interfaces/IPluginManager.h, строка 644 · prototype

```
void IPluginManager::SetPreloadBinaries()
```

Явное объявление · строки 644–644

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1512759"></a>

## IPluginManager::GetPreloadBinaries

Source/Runtime/Projects/Public/Interfaces/IPluginManager.h, строка 645 · prototype

```
bool IPluginManager::GetPreloadBinaries()
```

Явное объявление · строки 645–645

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1512760"></a>

## IPluginManager::SuppressPluginUnloadGC

Source/Runtime/Projects/Public/Interfaces/IPluginManager.h, строка 650 · prototype

```
UE_INTERNAL void IPluginManager::SuppressPluginUnloadGC()
```

Явное объявление · строки 650–650

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1512761"></a>

## IPluginManager::ResumePluginUnloadGC

Source/Runtime/Projects/Public/Interfaces/IPluginManager.h, строка 651 · prototype

```
UE_INTERNAL void IPluginManager::ResumePluginUnloadGC()
```

Явное объявление · строки 651–651

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1512762"></a>

## IPluginManager::DECLARE_EVENT_OneParam

Source/Runtime/Projects/Public/Interfaces/IPluginManager.h, строка 657 · prototype

```
IPluginManager::DECLARE_EVENT_OneParam(IPluginManager,FLeakedPackagesFoundEvent,const FLeakedPackageCountPerPluginMap &)
```

Явное объявление · строки 657–657

```
Объявляет событие. Аргументы объявления — (IPluginManager,FLeakedPackagesFoundEvent,const FLeakedPackageCountPerPluginMap &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1512763"></a>

## IPluginManager::OnLeakedPackagesFound

Source/Runtime/Projects/Public/Interfaces/IPluginManager.h, строка 658 · prototype

```
FLeakedPackagesFoundEvent & IPluginManager::OnLeakedPackagesFound()
```

Явное объявление · строки 658–658

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1512764"></a>

## IPluginManager::Get

Source/Runtime/Projects/Public/Interfaces/IPluginManager.h, строка 667 · prototype

```
IPluginManager & IPluginManager::Get()
```

[Разбор связанной реализации](symbols-1513.md#sym-1512322)

Комментарий исходника

```
Static: Access singleton instance.

@return	Reference to the singleton object.
```

<a id="sym-1512765"></a>

## FProjectStatus::FProjectStatus

Source/Runtime/Projects/Public/Interfaces/IProjectManager.h, строка 39 · function

```
FProjectStatus::FProjectStatus()
```

AST · строки 39–43

```
40 Инициализирует — : bSignedSampleProject(false) , bCodeBasedProject(false) , bRequiresUpdate(false)
43 Пустое тело функции.
```

<a id="sym-1512766"></a>

## FProjectStatus::IsTargetPlatformSupported

Source/Runtime/Projects/Public/Interfaces/IProjectManager.h, строка 52 · function

```
bool FProjectStatus::IsTargetPlatformSupported(const FName & InPlatformName,const bool bAllowSupportedIfEmptyList=true) const
```

AST · строки 52–56

```
55 Возвращает (bAllowSupportedIfEmptyList && TargetPlatforms.Num() == 0) || TargetPlatforms.Contains(InPlatformName)
```

<a id="sym-1512767"></a>

## FProjectStatus::SupportsAllPlatforms

Source/Runtime/Projects/Public/Interfaces/IProjectManager.h, строка 61 · function

```
bool FProjectStatus::SupportsAllPlatforms() const
```

AST · строки 61–64

```
63 Возвращает TargetPlatforms.Num() == 0
```

<a id="sym-1512768"></a>

## IProjectManager::~IProjectManager

Source/Runtime/Projects/Public/Interfaces/IProjectManager.h, строка 74 · prototype

```
IProjectManager::~IProjectManager()
```

Явное объявление · строки 74–74

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1512769"></a>

## IProjectManager::Get

Source/Runtime/Projects/Public/Interfaces/IProjectManager.h, строка 81 · prototype

```
IProjectManager & IProjectManager::Get()
```

[Разбор связанной реализации](symbols-1513.md#sym-1512577)

Комментарий исходника

```
Static: Access singleton instance

@return	Reference to the singleton object
```

<a id="sym-1512770"></a>

## IProjectManager::GetCurrentProject

Source/Runtime/Projects/Public/Interfaces/IProjectManager.h, строка 88 · prototype

```
const FProjectDescriptor * IProjectManager::GetCurrentProject() const
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1512771"></a>

## IProjectManager::LoadProjectFile

Source/Runtime/Projects/Public/Interfaces/IProjectManager.h, строка 99 · prototype

```
bool IProjectManager::LoadProjectFile(const FString & ProjectFile)
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1512772"></a>

## IProjectManager::LoadModulesForProject

Source/Runtime/Projects/Public/Interfaces/IProjectManager.h, строка 107 · prototype

```
bool IProjectManager::LoadModulesForProject(const ELoadingPhase::Type LoadingPhase)
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1512773"></a>

## IProjectManager::SubstituteModule

Source/Runtime/Projects/Public/Interfaces/IProjectManager.h, строка 116 · prototype

```
bool IProjectManager::SubstituteModule(const FString & OriginalModuleName,const FString & NewModuleName)
```

Явное объявление · строки 116–116

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1512774"></a>

## IProjectManager::DECLARE_EVENT_TwoParams

Source/Runtime/Projects/Public/Interfaces/IProjectManager.h, строка 121 · prototype

```
IProjectManager::DECLARE_EVENT_TwoParams(IProjectManager,FLoadingModulesForPhaseEvent,ELoadingPhase::Type,bool)
```

Явное объявление · строки 121–121

```
Объявляет событие. Аргументы объявления — (IProjectManager,FLoadingModulesForPhaseEvent,ELoadingPhase::Type,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:60  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type))
```

<a id="sym-1512775"></a>

## IProjectManager::OnLoadingPhaseComplete

Source/Runtime/Projects/Public/Interfaces/IProjectManager.h, строка 122 · prototype

```
FLoadingModulesForPhaseEvent & IProjectManager::OnLoadingPhaseComplete()
```

Явное объявление · строки 122–122

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1512776"></a>

## IProjectManager::CheckModuleCompatibility

Source/Runtime/Projects/Public/Interfaces/IProjectManager.h, строка 130 · prototype

```
bool IProjectManager::CheckModuleCompatibility(TArray<FString> & OutIncompatibleModules)
```

Явное объявление · строки 130–130

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1512777"></a>

## IProjectManager::GetAutoLoadProjectFileName

Source/Runtime/Projects/Public/Interfaces/IProjectManager.h, строка 140 · prototype

```
const FString & IProjectManager::GetAutoLoadProjectFileName()
```

Явное объявление · строки 140–140

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1512778"></a>

## IProjectManager::SignSampleProject

Source/Runtime/Projects/Public/Interfaces/IProjectManager.h, строка 153 · prototype

```
bool IProjectManager::SignSampleProject(const FString & FilePath,const FString & Category,FText & OutFailReason)
```

Явное объявление · строки 153–153

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1512779"></a>

## IProjectManager::QueryStatusForProject

Source/Runtime/Projects/Public/Interfaces/IProjectManager.h, строка 163 · prototype

```
bool IProjectManager::QueryStatusForProject(const FString & FilePath,FProjectStatus & OutProjectStatus) const
```

Явное объявление · строки 163–163

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1512780"></a>

## IProjectManager::QueryStatusForCurrentProject

Source/Runtime/Projects/Public/Interfaces/IProjectManager.h, строка 172 · prototype

```
bool IProjectManager::QueryStatusForCurrentProject(FProjectStatus & OutProjectStatus) const
```

Явное объявление · строки 172–172

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1512781"></a>

## IProjectManager::UpdateSupportedTargetPlatformsForProject

Source/Runtime/Projects/Public/Interfaces/IProjectManager.h, строка 181 · prototype

```
void IProjectManager::UpdateSupportedTargetPlatformsForProject(const FString & FilePath,const FName & InPlatformName,const bool bIsSupported)
```

Явное объявление · строки 181–181

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1512782"></a>

## IProjectManager::UpdateSupportedTargetPlatformsForCurrentProject

Source/Runtime/Projects/Public/Interfaces/IProjectManager.h, строка 189 · prototype

```
void IProjectManager::UpdateSupportedTargetPlatformsForCurrentProject(const FName & InPlatformName,const bool bIsSupported)
```

Явное объявление · строки 189–189

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1512783"></a>

## IProjectManager::ClearSupportedTargetPlatformsForProject

Source/Runtime/Projects/Public/Interfaces/IProjectManager.h, строка 192 · prototype

```
void IProjectManager::ClearSupportedTargetPlatformsForProject(const FString & FilePath)
```

Явное объявление · строки 192–192

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1512784"></a>

## IProjectManager::ClearSupportedTargetPlatformsForCurrentProject

Source/Runtime/Projects/Public/Interfaces/IProjectManager.h, строка 195 · prototype

```
void IProjectManager::ClearSupportedTargetPlatformsForCurrentProject()
```

Явное объявление · строки 195–195

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1512785"></a>

## IProjectManager::DECLARE_MULTICAST_DELEGATE

Source/Runtime/Projects/Public/Interfaces/IProjectManager.h, строка 198 · prototype

```
IProjectManager::DECLARE_MULTICAST_DELEGATE(FOnTargetPlatformsForCurrentProjectChangedEvent)
```

Явное объявление · строки 198–198

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnTargetPlatformsForCurrentProjectChangedEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1512786"></a>

## IProjectManager::OnTargetPlatformsForCurrentProjectChanged

Source/Runtime/Projects/Public/Interfaces/IProjectManager.h, строка 199 · prototype

```
FOnTargetPlatformsForCurrentProjectChangedEvent & IProjectManager::OnTargetPlatformsForCurrentProjectChanged()
```

Явное объявление · строки 199–199

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1512787"></a>

## IProjectManager::HasDefaultPluginSettings

Source/Runtime/Projects/Public/Interfaces/IProjectManager.h, строка 206 · prototype

```
bool IProjectManager::HasDefaultPluginSettings() const
```

Явное объявление · строки 206–206

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1512788"></a>

## IProjectManager::SetPluginEnabled

Source/Runtime/Projects/Public/Interfaces/IProjectManager.h, строка 218 · prototype

```
bool IProjectManager::SetPluginEnabled(const FString & PluginName,bool bEnabled,FText & OutFailReason)
```

Явное объявление · строки 218–218

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1512789"></a>

## IProjectManager::RemovePluginReference

Source/Runtime/Projects/Public/Interfaces/IProjectManager.h, строка 223 · prototype

```
bool IProjectManager::RemovePluginReference(const FString & PluginName,FText & OutFailReason)
```

Явное объявление · строки 223–223

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1512790"></a>

## IProjectManager::UpdateAdditionalPluginDirectory

Source/Runtime/Projects/Public/Interfaces/IProjectManager.h, строка 232 · prototype

```
bool IProjectManager::UpdateAdditionalPluginDirectory(const FString & Dir,const bool bAddOrRemove)
```

Явное объявление · строки 232–232

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1512791"></a>

## IProjectManager::GetAdditionalPluginDirectories

Source/Runtime/Projects/Public/Interfaces/IProjectManager.h, строка 235 · prototype

```
const TArray<FString> & IProjectManager::GetAdditionalPluginDirectories() const
```

Явное объявление · строки 235–235

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1512792"></a>

## IProjectManager::IsCurrentProjectDirty

Source/Runtime/Projects/Public/Interfaces/IProjectManager.h, строка 240 · prototype

```
bool IProjectManager::IsCurrentProjectDirty() const
```

Явное объявление · строки 240–240

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1512793"></a>

## IProjectManager::SaveCurrentProjectToDisk

Source/Runtime/Projects/Public/Interfaces/IProjectManager.h, строка 248 · prototype

```
bool IProjectManager::SaveCurrentProjectToDisk(FText & OutFailReason)
```

Явное объявление · строки 248–248

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1512794"></a>

## IProjectManager::IsEnterpriseProject

Source/Runtime/Projects/Public/Interfaces/IProjectManager.h, строка 255 · prototype

```
bool IProjectManager::IsEnterpriseProject()
```

Явное объявление · строки 255–255

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1512795"></a>

## IProjectManager::SetIsEnterpriseProject

Source/Runtime/Projects/Public/Interfaces/IProjectManager.h, строка 262 · prototype

```
void IProjectManager::SetIsEnterpriseProject(bool bValue)
```

Явное объявление · строки 262–262

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1512796"></a>

## IProjectManager::GetCurrentProjectModuleContextInfos

Source/Runtime/Projects/Public/Interfaces/IProjectManager.h, строка 267 · prototype

```
TArray<FModuleContextInfo> & IProjectManager::GetCurrentProjectModuleContextInfos()
```

Явное объявление · строки 267–267

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1512797"></a>

## IProjectManager::IsSuppressingProjectFileWrite

Source/Runtime/Projects/Public/Interfaces/IProjectManager.h, строка 270 · prototype

```
bool IProjectManager::IsSuppressingProjectFileWrite() const
```

Явное объявление · строки 270–270

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1512798"></a>

## IProjectManager::AddSuppressProjectFileWrite

Source/Runtime/Projects/Public/Interfaces/IProjectManager.h, строка 273 · prototype

```
void IProjectManager::AddSuppressProjectFileWrite(const FName InName)
```

Явное объявление · строки 273–273

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1512799"></a>

## IProjectManager::RemoveSuppressProjectFileWrite

Source/Runtime/Projects/Public/Interfaces/IProjectManager.h, строка 276 · prototype

```
void IProjectManager::RemoveSuppressProjectFileWrite(const FName InName)
```

Явное объявление · строки 276–276

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1512800"></a>

## ELocalizationTargetDescriptorLoadingPolicy::FromString

Source/Runtime/Projects/Public/LocalizationDescriptor.h, строка 43 · prototype

```
ELocalizationTargetDescriptorLoadingPolicy::Type ELocalizationTargetDescriptorLoadingPolicy::FromString(const TCHAR * Text)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512141)

Комментарий исходника

```
Converts a string to a ELocalizationTargetDescriptorLoadingPolicy::Type value

@param	The string to convert to a value
@return	The corresponding value, or 'Max' if the string is not valid.
```

<a id="sym-1512801"></a>

## ELocalizationTargetDescriptorLoadingPolicy::ToString

Source/Runtime/Projects/Public/LocalizationDescriptor.h, строка 51 · prototype

```
const TCHAR * ELocalizationTargetDescriptorLoadingPolicy::ToString(const ELocalizationTargetDescriptorLoadingPolicy::Type Value)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512142)

Комментарий исходника

```
Returns the name of a localization loading policy.

@param	The value to convert to a string
@return	The string representation of this enum value
```

<a id="sym-1512802"></a>

## ELocalizationConfigGenerationPolicy::FromString

Source/Runtime/Projects/Public/LocalizationDescriptor.h, строка 75 · prototype

```
ELocalizationConfigGenerationPolicy::Type ELocalizationConfigGenerationPolicy::FromString(const TCHAR * Text)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512143)

Комментарий исходника

```
Converts a string to a ELocalizationConfigGenerationPolicy::Type value

@param	The string to convert to a value
@return	The corresponding value, or 'Max' if the string is not valid.
```

<a id="sym-1512803"></a>

## ELocalizationConfigGenerationPolicy::ToString

Source/Runtime/Projects/Public/LocalizationDescriptor.h, строка 83 · prototype

```
const TCHAR * ELocalizationConfigGenerationPolicy::ToString(const ELocalizationConfigGenerationPolicy::Type Value)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512144)

Комментарий исходника

```
Returns the name of a ELocalizationConfigGenerationPolicy::Type

@param	The value to convert to a string
@return	The string representation of this enum value
```

<a id="sym-1512804"></a>

## FLocalizationTargetDescriptor::FLocalizationTargetDescriptor

Source/Runtime/Projects/Public/LocalizationDescriptor.h, строка 102 · prototype

```
FLocalizationTargetDescriptor::FLocalizationTargetDescriptor(FString InName=FString (),ELocalizationTargetDescriptorLoadingPolicy::Type InLoadingPolicy=ELocalizationTargetDescriptorLoadingPolicy::Never,ELocalizationConfigGenerationPolicy::Type InGenerationPolicy=ELocalizationConfigGenerationPolicy::Never)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512145)

Комментарий исходника

```
Normal constructor
```

<a id="sym-1512805"></a>

## FLocalizationTargetDescriptor::Read

Source/Runtime/Projects/Public/LocalizationDescriptor.h, строка 105 · prototype

```
bool FLocalizationTargetDescriptor::Read(const FJsonObject & InObject,FText * OutFailReason=nullptr)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512147)

Комментарий исходника

```
Reads a descriptor from the given JSON object
```

<a id="sym-1512806"></a>

## FLocalizationTargetDescriptor::Read

Source/Runtime/Projects/Public/LocalizationDescriptor.h, строка 108 · prototype

```
bool FLocalizationTargetDescriptor::Read(const FJsonObject & InObject,FText & OutFailReason)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512148)

Комментарий исходника

```
Reads a descriptor from the given JSON object
```

<a id="sym-1512807"></a>

## FLocalizationTargetDescriptor::ReadArray

Source/Runtime/Projects/Public/LocalizationDescriptor.h, строка 111 · prototype

```
bool FLocalizationTargetDescriptor::ReadArray(const FJsonObject & InObject,const TCHAR * InName,TArray<FLocalizationTargetDescriptor> & OutTargets,FText * OutFailReason=nullptr)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512149)

Комментарий исходника

```
Reads an array of targets from the given JSON object
```

<a id="sym-1512808"></a>

## FLocalizationTargetDescriptor::ReadArray

Source/Runtime/Projects/Public/LocalizationDescriptor.h, строка 114 · prototype

```
bool FLocalizationTargetDescriptor::ReadArray(const FJsonObject & InObject,const TCHAR * InName,TArray<FLocalizationTargetDescriptor> & OutTargets,FText & OutFailReason)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512150)

Комментарий исходника

```
Reads an array of targets from the given JSON object
```

<a id="sym-1512809"></a>

## FLocalizationTargetDescriptor::Write

Source/Runtime/Projects/Public/LocalizationDescriptor.h, строка 117 · prototype

```
void FLocalizationTargetDescriptor::Write(TJsonWriter<> & Writer) const
```

[Разбор связанной реализации](symbols-1513.md#sym-1512151)

Комментарий исходника

```
Writes a descriptor to JSON
```

<a id="sym-1512810"></a>

## FLocalizationTargetDescriptor::UpdateJson

Source/Runtime/Projects/Public/LocalizationDescriptor.h, строка 120 · prototype

```
void FLocalizationTargetDescriptor::UpdateJson(FJsonObject & JsonObject) const
```

[Разбор связанной реализации](symbols-1513.md#sym-1512152)

Комментарий исходника

```
Updates the given json object with values in this descriptor
```

<a id="sym-1512811"></a>

## FLocalizationTargetDescriptor::WriteArray

Source/Runtime/Projects/Public/LocalizationDescriptor.h, строка 123 · prototype

```
void FLocalizationTargetDescriptor::WriteArray(TJsonWriter<> & Writer,const TCHAR * ArrayName,const TArray<FLocalizationTargetDescriptor> & Descriptors)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512153)

Комментарий исходника

```
Writes an array of targets to JSON
```

<a id="sym-1512812"></a>

## FLocalizationTargetDescriptor::UpdateArray

Source/Runtime/Projects/Public/LocalizationDescriptor.h, строка 126 · prototype

```
void FLocalizationTargetDescriptor::UpdateArray(FJsonObject & JsonObject,const TCHAR * ArrayName,const TArray<FLocalizationTargetDescriptor> & Descriptors)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512154)

Комментарий исходника

```
Updates an array of descriptors in the specified JSON field (indexed by name)
```

<a id="sym-1512813"></a>

## FLocalizationTargetDescriptor::ShouldLoadLocalizationTarget

Source/Runtime/Projects/Public/LocalizationDescriptor.h, строка 129 · prototype

```
bool FLocalizationTargetDescriptor::ShouldLoadLocalizationTarget() const
```

[Разбор связанной реализации](symbols-1513.md#sym-1512155)

Комментарий исходника

```
Returns true if we should load this localization target based upon the current runtime environment
```

<a id="sym-1512814"></a>

## ELoadingPhase::FromString

Source/Runtime/Projects/Public/ModuleDescriptor.h, строка 68 · prototype

```
ELoadingPhase::Type ELoadingPhase::FromString(const TCHAR * Text)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512159)

Комментарий исходника

```
Converts a string to a ELoadingPhase::Type value

@param	The string to convert to a value
@return	The corresponding value, or 'Max' if the string is not valid.
```

<a id="sym-1512815"></a>

## ELoadingPhase::ToString

Source/Runtime/Projects/Public/ModuleDescriptor.h, строка 76 · prototype

```
const TCHAR * ELoadingPhase::ToString(const ELoadingPhase::Type Value)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512160)

Комментарий исходника

```
Returns the name of a module load phase.

@param	The value to convert to a string
@return	The string representation of this enum value
```

<a id="sym-1512816"></a>

## EHostType::FromString

Source/Runtime/Projects/Public/ModuleDescriptor.h, строка 140 · prototype

```
EHostType::Type EHostType::FromString(const TCHAR * Text)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512161)

Комментарий исходника

```
Converts a string to a EHostType::Type value

@param	The string to convert to a value
@return	The corresponding value, or 'Max' if the string is not valid.
```

<a id="sym-1512817"></a>

## EHostType::ToString

Source/Runtime/Projects/Public/ModuleDescriptor.h, строка 148 · prototype

```
const TCHAR * EHostType::ToString(const EHostType::Type Value)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512162)

Комментарий исходника

```
Converts an EHostType::Type value to a string literal

@param	The value to convert to a string
@return	The string representation of this enum value
```

<a id="sym-1512818"></a>

## FModuleDescriptor::FModuleDescriptor

Source/Runtime/Projects/Public/ModuleDescriptor.h, строка 209 · prototype

```
FModuleDescriptor::FModuleDescriptor(const FName InName=NAME_None,EHostType::Type InType=EHostType::Runtime,ELoadingPhase::Type InLoadingPhase=ELoadingPhase::Default)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512163)

Комментарий исходника

```
Normal constructor
```

<a id="sym-1512819"></a>

## FModuleDescriptor::Read

Source/Runtime/Projects/Public/ModuleDescriptor.h, строка 212 · prototype

```
bool FModuleDescriptor::Read(const FJsonObject & Object,FText * OutFailReason=nullptr)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512166)

Комментарий исходника

```
Reads a descriptor from the given JSON object
```

<a id="sym-1512820"></a>

## FModuleDescriptor::Read

Source/Runtime/Projects/Public/ModuleDescriptor.h, строка 215 · prototype

```
bool FModuleDescriptor::Read(const FJsonObject & Object,FText & OutFailReason)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512167)

Комментарий исходника

```
Reads a descriptor from the given JSON object
```

<a id="sym-1512821"></a>

## FModuleDescriptor::ReadArray

Source/Runtime/Projects/Public/ModuleDescriptor.h, строка 218 · prototype

```
bool FModuleDescriptor::ReadArray(const FJsonObject & Object,const TCHAR * Name,TArray<FModuleDescriptor> & OutModules,FText * OutFailReason=nullptr)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512168)

Комментарий исходника

```
Reads an array of modules from the given JSON object
```

<a id="sym-1512822"></a>

## FModuleDescriptor::ReadArray

Source/Runtime/Projects/Public/ModuleDescriptor.h, строка 221 · prototype

```
bool FModuleDescriptor::ReadArray(const FJsonObject & Object,const TCHAR * Name,TArray<FModuleDescriptor> & OutModules,FText & OutFailReason)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512169)

Комментарий исходника

```
Reads an array of modules from the given JSON object
```

<a id="sym-1512823"></a>

## FModuleDescriptor::Write

Source/Runtime/Projects/Public/ModuleDescriptor.h, строка 224 · prototype

```
void FModuleDescriptor::Write(TJsonWriter<> & Writer) const
```

[Разбор связанной реализации](symbols-1513.md#sym-1512170)

Комментарий исходника

```
Writes a descriptor to JSON
```

<a id="sym-1512824"></a>

## FModuleDescriptor::UpdateJson

Source/Runtime/Projects/Public/ModuleDescriptor.h, строка 227 · prototype

```
void FModuleDescriptor::UpdateJson(FJsonObject & JsonObject) const
```

[Разбор связанной реализации](symbols-1513.md#sym-1512171)

Комментарий исходника

```
Updates the given json object with values in this descriptor
```

<a id="sym-1512825"></a>

## FModuleDescriptor::WriteArray

Source/Runtime/Projects/Public/ModuleDescriptor.h, строка 230 · prototype

```
void FModuleDescriptor::WriteArray(TJsonWriter<> & Writer,const TCHAR * ArrayName,const TArray<FModuleDescriptor> & Modules)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512173)

Комментарий исходника

```
Writes an array of modules to JSON
```

<a id="sym-1512826"></a>

## FModuleDescriptor::UpdateArray

Source/Runtime/Projects/Public/ModuleDescriptor.h, строка 233 · prototype

```
void FModuleDescriptor::UpdateArray(FJsonObject & JsonObject,const TCHAR * ArrayName,const TArray<FModuleDescriptor> & Modules)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512174)

Комментарий исходника

```
Updates an array of module descriptors in the specified JSON field (indexed by module name)
```

<a id="sym-1512827"></a>

## FModuleDescriptor::IsCompiledInConfiguration

Source/Runtime/Projects/Public/ModuleDescriptor.h, строка 236 · prototype

```
bool FModuleDescriptor::IsCompiledInConfiguration(const FString & Platform,EBuildConfiguration Configuration,const FString & TargetName,EBuildTargetType TargetType,bool bBuildDeveloperTools,bool bBuildRequiresCookedData,const FString & Architecture=FString ()) const
```

[Разбор связанной реализации](symbols-1513.md#sym-1512175)

Комментарий исходника

```
Tests whether the module should be built for the given target
```

<a id="sym-1512828"></a>

## FModuleDescriptor::IsCompiledInCurrentConfiguration

Source/Runtime/Projects/Public/ModuleDescriptor.h, строка 239 · prototype

```
bool FModuleDescriptor::IsCompiledInCurrentConfiguration() const
```

[Разбор связанной реализации](symbols-1513.md#sym-1512176)

Комментарий исходника

```
Tests whether the module should be built for the current engine configuration
```

<a id="sym-1512829"></a>

## FModuleDescriptor::IsLoadedInCurrentConfiguration

Source/Runtime/Projects/Public/ModuleDescriptor.h, строка 242 · prototype

```
bool FModuleDescriptor::IsLoadedInCurrentConfiguration() const
```

[Разбор связанной реализации](symbols-1513.md#sym-1512177)

Комментарий исходника

```
Tests whether the module should be loaded for the current engine configuration
```

<a id="sym-1512830"></a>

## FModuleDescriptor::LoadModulesForPhase

Source/Runtime/Projects/Public/ModuleDescriptor.h, строка 245 · prototype

```
void FModuleDescriptor::LoadModulesForPhase(ELoadingPhase::Type LoadingPhase,const TArray<FModuleDescriptor> & Modules,TMap<FName,EModuleLoadResult> & ModuleLoadErrors)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512178)

Комментарий исходника

```
Loads all the modules for a given loading phase. Returns a map of module names to load errors
```

<a id="sym-1512831"></a>

## FModuleDescriptor::UnloadModulesForPhase

Source/Runtime/Projects/Public/ModuleDescriptor.h, строка 248 · prototype

```
void FModuleDescriptor::UnloadModulesForPhase(ELoadingPhase::Type LoadingPhase,const TArray<FModuleDescriptor> & Modules,TMap<FName,EModuleUnloadResult> & OutErrors,bool bSkipUnload=false,bool bAllowUnloadCode=true)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512179)

Комментарий исходника

```
Unloads all the modules for a given loading phase. Returns a map of module names to load errors. bSkipUnload can be used to simulate unloading
```

<a id="sym-1512832"></a>

## FModuleDescriptor::CheckModuleCompatibility

Source/Runtime/Projects/Public/ModuleDescriptor.h, строка 252 · prototype

```
bool FModuleDescriptor::CheckModuleCompatibility(const TArray<FModuleDescriptor> & Modules,TArray<FString> & OutIncompatibleFiles)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512180)

Комментарий исходника

```
Checks that all modules are compatible with the current engine version. Returns false and appends a list of names to OutIncompatibleFiles if not.
```

<a id="sym-1512833"></a>

## FPluginDescriptor::GetFileExtension

Source/Runtime/Projects/Public/PluginDescriptor.h, строка 192 · prototype

```
const FString & FPluginDescriptor::GetFileExtension()
```

[Разбор связанной реализации](symbols-1513.md#sym-1512184)

Комментарий исходника

```
Return the .uplugin extension (with dot)
```

<a id="sym-1512834"></a>

## FPluginDescriptor::FPluginDescriptor

Source/Runtime/Projects/Public/PluginDescriptor.h, строка 195 · prototype

```
FPluginDescriptor::FPluginDescriptor()
```

[Разбор связанной реализации](symbols-1513.md#sym-1512185)

Комментарий исходника

```
Constructor.
```

<a id="sym-1512835"></a>

## FPluginDescriptor::Load

Source/Runtime/Projects/Public/PluginDescriptor.h, строка 198 · prototype

```
bool FPluginDescriptor::Load(const TCHAR * FileName,FText * OutFailReason=nullptr)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512186)

Комментарий исходника

```
Loads the descriptor from the given file.
```

<a id="sym-1512836"></a>

## FPluginDescriptor::Load

Source/Runtime/Projects/Public/PluginDescriptor.h, строка 201 · prototype

```
bool FPluginDescriptor::Load(const FString & FileName,FText * OutFailReason=nullptr)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512187)

Комментарий исходника

```
Loads the descriptor from the given file.
```

<a id="sym-1512837"></a>

## FPluginDescriptor::Load

Source/Runtime/Projects/Public/PluginDescriptor.h, строка 204 · prototype

```
bool FPluginDescriptor::Load(const FString & FileName,FText & OutFailReason)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512188)

Комментарий исходника

```
Loads the descriptor from the given file.
```

<a id="sym-1512838"></a>

## FPluginDescriptor::ReadWithCustomPluginDescriptorReader

Source/Runtime/Projects/Public/PluginDescriptor.h, строка 207 · prototype

```
bool FPluginDescriptor::ReadWithCustomPluginDescriptorReader(const TCHAR * FileName,FText * OutFailReason=nullptr)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512189)

Комментарий исходника

```
Reads the descriptor using the global CustomPluginDescriptorReaderDelegate
```

<a id="sym-1512839"></a>

## FPluginDescriptor::Read

Source/Runtime/Projects/Public/PluginDescriptor.h, строка 210 · prototype

```
bool FPluginDescriptor::Read(const FString & Text,FText * OutFailReason=nullptr)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512190)

Комментарий исходника

```
Reads the descriptor from the given string
```

<a id="sym-1512840"></a>

## FPluginDescriptor::Read

Source/Runtime/Projects/Public/PluginDescriptor.h, строка 213 · prototype

```
bool FPluginDescriptor::Read(const FString & Text,FText & OutFailReason)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512191)

Комментарий исходника

```
Reads the descriptor from the given string
```

<a id="sym-1512841"></a>

## FPluginDescriptor::Read

Source/Runtime/Projects/Public/PluginDescriptor.h, строка 216 · prototype

```
bool FPluginDescriptor::Read(const FJsonObject & Object,FText * OutFailReason=nullptr)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512193)

Комментарий исходника

```
Reads the descriptor from the given JSON object
```

<a id="sym-1512842"></a>

## FPluginDescriptor::Read

Source/Runtime/Projects/Public/PluginDescriptor.h, строка 219 · prototype

```
bool FPluginDescriptor::Read(const FJsonObject & Object,FText & OutFailReason)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512194)

Комментарий исходника

```
Reads the descriptor from the given JSON object
```

<a id="sym-1512843"></a>

## FPluginDescriptor::Save

Source/Runtime/Projects/Public/PluginDescriptor.h, строка 222 · prototype

```
bool FPluginDescriptor::Save(const TCHAR * FileName,FText * OutFailReason=nullptr) const
```

[Разбор связанной реализации](symbols-1513.md#sym-1512195)

Комментарий исходника

```
Saves the descriptor to the given file.
```

<a id="sym-1512844"></a>

## FPluginDescriptor::Save

Source/Runtime/Projects/Public/PluginDescriptor.h, строка 225 · prototype

```
bool FPluginDescriptor::Save(const FString & FileName,FText * OutFailReason=nullptr) const
```

[Разбор связанной реализации](symbols-1513.md#sym-1512196)

Комментарий исходника

```
Saves the descriptor to the given file.
```

<a id="sym-1512845"></a>

## FPluginDescriptor::Save

Source/Runtime/Projects/Public/PluginDescriptor.h, строка 228 · prototype

```
bool FPluginDescriptor::Save(const FString & FileName,FText & OutFailReason) const
```

[Разбор связанной реализации](symbols-1513.md#sym-1512197)

Комментарий исходника

```
Saves the descriptor to the given file.
```

<a id="sym-1512846"></a>

## FPluginDescriptor::Write

Source/Runtime/Projects/Public/PluginDescriptor.h, строка 231 · prototype

```
void FPluginDescriptor::Write(FString & Text) const
```

[Разбор связанной реализации](symbols-1513.md#sym-1512198)

Комментарий исходника

```
Writes a descriptor to JSON
```

<a id="sym-1512847"></a>

## FPluginDescriptor::Write

Source/Runtime/Projects/Public/PluginDescriptor.h, строка 234 · prototype

```
void FPluginDescriptor::Write(TJsonWriter<> & Writer) const
```

[Разбор связанной реализации](symbols-1513.md#sym-1512199)

Комментарий исходника

```
Writes a descriptor to JSON
```

<a id="sym-1512848"></a>

## FPluginDescriptor::UpdateJson

Source/Runtime/Projects/Public/PluginDescriptor.h, строка 237 · prototype

```
void FPluginDescriptor::UpdateJson(FJsonObject & JsonObject) const
```

[Разбор связанной реализации](symbols-1513.md#sym-1512200)

Комментарий исходника

```
Updates the given json object with values in this descriptor
```

<a id="sym-1512849"></a>

## FPluginDescriptor::UpdatePluginFile

Source/Runtime/Projects/Public/PluginDescriptor.h, строка 243 · prototype

```
bool FPluginDescriptor::UpdatePluginFile(const FString & FileName,FText * OutFailReason=nullptr) const
```

[Разбор связанной реализации](symbols-1513.md#sym-1512201)

Комментарий исходника

```
Updates the content of the specified plugin file with values in this descriptor
(hence preserving json fields that the plugin descriptor doesn't know about)
```

<a id="sym-1512850"></a>

## FPluginDescriptor::UpdatePluginFile

Source/Runtime/Projects/Public/PluginDescriptor.h, строка 249 · prototype

```
bool FPluginDescriptor::UpdatePluginFile(const FString & FileName,FText & OutFailReason) const
```

[Разбор связанной реализации](symbols-1513.md#sym-1512202)

Комментарий исходника

```
Updates the content of the specified plugin file with values in this descriptor
(hence preserving json fields that the plugin descriptor doesn't know about)
```

<a id="sym-1512851"></a>

## FPluginDescriptor::SupportsTargetPlatform

Source/Runtime/Projects/Public/PluginDescriptor.h, строка 252 · prototype

```
bool FPluginDescriptor::SupportsTargetPlatform(const FString & Platform) const
```

[Разбор связанной реализации](symbols-1513.md#sym-1512203)

Комментарий исходника

```
Determines whether the plugin supports the given platform
```

<a id="sym-1512852"></a>

## FPluginDescriptor::DECLARE_DELEGATE_RetVal_FourParams

Source/Runtime/Projects/Public/PluginDescriptor.h, строка 255 · prototype

```
FPluginDescriptor::DECLARE_DELEGATE_RetVal_FourParams(bool,FPluginDescriptorReaderDelegate,const TCHAR *,FText *,TSharedPtr<FJsonObject> &,bool &)
```

Явное объявление · строки 255–255

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FPluginDescriptorReaderDelegate,const TCHAR *,FText *,TSharedPtr<FJsonObject> &,bool &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:81  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-1512853"></a>

## UE::PluginDescriptor::Internal::ReadFile

Source/Runtime/Projects/Public/PluginDescriptor.h, строка 261 · prototype

```
bool UE::PluginDescriptor::Internal::ReadFile(const TCHAR * FileName,FString & Text,FText * OutFailReason=nullptr)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512181)

<a id="sym-1512854"></a>

## UE::PluginDescriptor::Internal::DeserializeJson

Source/Runtime/Projects/Public/PluginDescriptor.h, строка 262 · prototype

```
TSharedPtr<FJsonObject> UE::PluginDescriptor::Internal::DeserializeJson(const FString & Text,FText * OutFailReason=nullptr)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512183)

<a id="sym-1512855"></a>

## FPluginDisallowedDescriptor::Read

Source/Runtime/Projects/Public/PluginDisallowedDescriptor.h, строка 23 · prototype

```
bool FPluginDisallowedDescriptor::Read(const FJsonObject & Object,FText * OutFailReason=nullptr)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512208)

Комментарий исходника

```
Reads the descriptor from the given JSON object
```

<a id="sym-1512856"></a>

## FPluginDisallowedDescriptor::Write

Source/Runtime/Projects/Public/PluginDisallowedDescriptor.h, строка 26 · prototype

```
void FPluginDisallowedDescriptor::Write(TJsonWriter<> & Writer) const
```

[Разбор связанной реализации](symbols-1513.md#sym-1512209)

Комментарий исходника

```
Writes a descriptor to JSON
```

<a id="sym-1512857"></a>

## FPluginDisallowedDescriptor::UpdateJson

Source/Runtime/Projects/Public/PluginDisallowedDescriptor.h, строка 29 · prototype

```
void FPluginDisallowedDescriptor::UpdateJson(FJsonObject & JsonObject) const
```

[Разбор связанной реализации](symbols-1513.md#sym-1512210)

Комментарий исходника

```
Updates the given json object with values in this descriptor
```

<a id="sym-1512858"></a>

## FPluginDisallowedDescriptor::ReadArray

Source/Runtime/Projects/Public/PluginDisallowedDescriptor.h, строка 31 · prototype

```
bool FPluginDisallowedDescriptor::ReadArray(const FJsonObject & Object,const TCHAR * Name,TArray<FPluginDisallowedDescriptor> & OutPlugins,FText * OutFailReason=nullptr)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512211)

<a id="sym-1512859"></a>

## FPluginDisallowedDescriptor::WriteArray

Source/Runtime/Projects/Public/PluginDisallowedDescriptor.h, строка 34 · prototype

```
void FPluginDisallowedDescriptor::WriteArray(TJsonWriter<> & Writer,const TCHAR * ArrayName,const TArray<FPluginDisallowedDescriptor> & Plugins)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512212)

Комментарий исходника

```
Writes an array of plugin references to JSON
```

<a id="sym-1512860"></a>

## FPluginDisallowedDescriptor::UpdateArray

Source/Runtime/Projects/Public/PluginDisallowedDescriptor.h, строка 37 · prototype

```
void FPluginDisallowedDescriptor::UpdateArray(FJsonObject & JsonObject,const TCHAR * ArrayName,const TArray<FPluginDisallowedDescriptor> & Plugins)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512213)

Комментарий исходника

```
Updates an array of plugin references in the specified JSON field (indexed by plugin name)
```

<a id="sym-1512861"></a>

## FPluginManifest::Load

Source/Runtime/Projects/Public/PluginManifest.h, строка 34 · prototype

```
bool FPluginManifest::Load(const FString & FileName,FText & OutFailReason)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512496)

Комментарий исходника

```
Loads the descriptor from the given file.
```

<a id="sym-1512862"></a>

## FPluginManifest::Read

Source/Runtime/Projects/Public/PluginManifest.h, строка 37 · prototype

```
bool FPluginManifest::Read(const FJsonObject & Object,FText & OutFailReason)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512497)

Комментарий исходника

```
Reads the descriptor from the given JSON object
```

<a id="sym-1512863"></a>

## FPluginReferenceDescriptor::FPluginReferenceDescriptor

Source/Runtime/Projects/Public/PluginReferenceDescriptor.h, строка 85 · prototype

```
FPluginReferenceDescriptor::FPluginReferenceDescriptor(FString InName=TEXT (""),bool bInEnabled=false)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512501)

Комментарий исходника

```
Constructor
```

<a id="sym-1512864"></a>

## FPluginReferenceDescriptor::IsEnabledForPlatform

Source/Runtime/Projects/Public/PluginReferenceDescriptor.h, строка 88 · prototype

```
bool FPluginReferenceDescriptor::IsEnabledForPlatform(const FString & Platform) const
```

[Разбор связанной реализации](symbols-1513.md#sym-1512502)

Комментарий исходника

```
Determines whether the plugin is enabled for the given platform
```

<a id="sym-1512865"></a>

## FPluginReferenceDescriptor::IsEnabledForTargetConfiguration

Source/Runtime/Projects/Public/PluginReferenceDescriptor.h, строка 91 · prototype

```
bool FPluginReferenceDescriptor::IsEnabledForTargetConfiguration(EBuildConfiguration Configuration) const
```

[Разбор связанной реализации](symbols-1513.md#sym-1512504)

Комментарий исходника

```
Determines whether the plugin is enabled for the given target configuration
```

<a id="sym-1512866"></a>

## FPluginReferenceDescriptor::IsEnabledForTarget

Source/Runtime/Projects/Public/PluginReferenceDescriptor.h, строка 94 · prototype

```
bool FPluginReferenceDescriptor::IsEnabledForTarget(EBuildTargetType TargetType) const
```

[Разбор связанной реализации](symbols-1513.md#sym-1512503)

Комментарий исходника

```
Determines whether the plugin is enabled for the given target
```

<a id="sym-1512867"></a>

## FPluginReferenceDescriptor::IsSupportedTargetPlatform

Source/Runtime/Projects/Public/PluginReferenceDescriptor.h, строка 97 · prototype

```
bool FPluginReferenceDescriptor::IsSupportedTargetPlatform(const FString & Platform) const
```

[Разбор связанной реализации](symbols-1513.md#sym-1512505)

Комментарий исходника

```
Determines if the referenced plugin is supported for the given platform
```

<a id="sym-1512868"></a>

## FPluginReferenceDescriptor::Read

Source/Runtime/Projects/Public/PluginReferenceDescriptor.h, строка 100 · prototype

```
bool FPluginReferenceDescriptor::Read(const TSharedRef<FJsonObject> & Object,FText * OutFailReason=nullptr)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512507)

Комментарий исходника

```
Reads the descriptor from the given JSON object
```

<a id="sym-1512869"></a>

## FPluginReferenceDescriptor::Read

Source/Runtime/Projects/Public/PluginReferenceDescriptor.h, строка 103 · prototype

```
bool FPluginReferenceDescriptor::Read(const FJsonObject & Object,FText * OutFailReason=nullptr,TSharedPtr<FJsonObject> ObjectPtr=nullptr)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512508)

<a id="sym-1512870"></a>

## FPluginReferenceDescriptor::Read

Source/Runtime/Projects/Public/PluginReferenceDescriptor.h, строка 106 · prototype

```
bool FPluginReferenceDescriptor::Read(const FJsonObject & Object,FText & OutFailReason,TSharedPtr<FJsonObject> ObjectPtr=nullptr)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512509)

<a id="sym-1512871"></a>

## FPluginReferenceDescriptor::ReadArray

Source/Runtime/Projects/Public/PluginReferenceDescriptor.h, строка 109 · prototype

```
bool FPluginReferenceDescriptor::ReadArray(const FJsonObject & Object,const TCHAR * Name,TArray<FPluginReferenceDescriptor> & OutModules,FText * OutFailReason=nullptr)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512510)

Комментарий исходника

```
Reads an array of modules from the given JSON object
```

<a id="sym-1512872"></a>

## FPluginReferenceDescriptor::ReadArray

Source/Runtime/Projects/Public/PluginReferenceDescriptor.h, строка 112 · prototype

```
bool FPluginReferenceDescriptor::ReadArray(const FJsonObject & Object,const TCHAR * Name,TArray<FPluginReferenceDescriptor> & OutModules,FText & OutFailReason)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512511)

Комментарий исходника

```
Reads an array of modules from the given JSON object
```

<a id="sym-1512873"></a>

## FPluginReferenceDescriptor::Write

Source/Runtime/Projects/Public/PluginReferenceDescriptor.h, строка 115 · prototype

```
void FPluginReferenceDescriptor::Write(TJsonWriter<> & Writer) const
```

[Разбор связанной реализации](symbols-1513.md#sym-1512512)

Комментарий исходника

```
Writes a descriptor to JSON
```

<a id="sym-1512874"></a>

## FPluginReferenceDescriptor::UpdateJson

Source/Runtime/Projects/Public/PluginReferenceDescriptor.h, строка 118 · prototype

```
void FPluginReferenceDescriptor::UpdateJson(FJsonObject & JsonObject) const
```

[Разбор связанной реализации](symbols-1513.md#sym-1512513)

Комментарий исходника

```
Updates the given json object with values in this descriptor
```

<a id="sym-1512875"></a>

## FPluginReferenceDescriptor::WriteArray

Source/Runtime/Projects/Public/PluginReferenceDescriptor.h, строка 121 · prototype

```
void FPluginReferenceDescriptor::WriteArray(TJsonWriter<> & Writer,const TCHAR * ArrayName,const TArray<FPluginReferenceDescriptor> & Plugins)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512514)

Комментарий исходника

```
Writes an array of plugin references to JSON
```

<a id="sym-1512876"></a>

## FPluginReferenceDescriptor::UpdateArray

Source/Runtime/Projects/Public/PluginReferenceDescriptor.h, строка 124 · prototype

```
void FPluginReferenceDescriptor::UpdateArray(FJsonObject & JsonObject,const TCHAR * ArrayName,const TArray<FPluginReferenceDescriptor> & Plugins)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512515)

Комментарий исходника

```
Updates an array of plugin references in the specified JSON field (indexed by plugin name)
```

<a id="sym-1512877"></a>

## FPluginReferenceDescriptor::GetAdditionalStringField

Source/Runtime/Projects/Public/PluginReferenceDescriptor.h, строка 128 · prototype

```
bool FPluginReferenceDescriptor::GetAdditionalStringField(const FString & Key,FString & OutValue) const
```

[Разбор связанной реализации](symbols-1513.md#sym-1512517)

Комментарий исходника

```
Gets the string value for a given key by first looking into AdditionalFieldsToWrite and then CachedJson
```

<a id="sym-1512878"></a>

## FProjectDescriptor::FProjectDescriptor

Source/Runtime/Projects/Public/ProjectDescriptor.h, строка 109 · prototype

```
FProjectDescriptor::FProjectDescriptor()
```

[Разбор связанной реализации](symbols-1513.md#sym-1512518)

Комментарий исходника

```
Constructor.
```

<a id="sym-1512879"></a>

## FProjectDescriptor::Sign

Source/Runtime/Projects/Public/ProjectDescriptor.h, строка 112 · prototype

```
void FProjectDescriptor::Sign(const FString & FilePath)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512519)

Комментарий исходника

```
Signs the project given for the given filename
```

<a id="sym-1512880"></a>

## FProjectDescriptor::IsSigned

Source/Runtime/Projects/Public/ProjectDescriptor.h, строка 115 · prototype

```
bool FProjectDescriptor::IsSigned(const FString & FilePath) const
```

[Разбор связанной реализации](symbols-1513.md#sym-1512520)

Комментарий исходника

```
Checks whether the descriptor is signed
```

<a id="sym-1512881"></a>

## FProjectDescriptor::FindPluginReferenceIndex

Source/Runtime/Projects/Public/ProjectDescriptor.h, строка 118 · prototype

```
int32 FProjectDescriptor::FindPluginReferenceIndex(const FString & PluginName) const
```

[Разбор связанной реализации](symbols-1513.md#sym-1512521)

Комментарий исходника

```
Finds the index of a plugin in the references array
```

<a id="sym-1512882"></a>

## FProjectDescriptor::UpdateSupportedTargetPlatforms

Source/Runtime/Projects/Public/ProjectDescriptor.h, строка 121 · prototype

```
void FProjectDescriptor::UpdateSupportedTargetPlatforms(const FName & InPlatformName,bool bIsSupported)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512522)

Комментарий исходника

```
Updates the supported target platforms list
```

<a id="sym-1512883"></a>

## FProjectDescriptor::Load

Source/Runtime/Projects/Public/ProjectDescriptor.h, строка 124 · prototype

```
bool FProjectDescriptor::Load(const FString & FileName,FText & OutFailReason)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512523)

Комментарий исходника

```
Loads the descriptor from the given file.
```

<a id="sym-1512884"></a>

## FProjectDescriptor::Read

Source/Runtime/Projects/Public/ProjectDescriptor.h, строка 127 · prototype

```
bool FProjectDescriptor::Read(const FJsonObject & Object,const FString & PathToProject,FText & OutFailReason)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512526)

Комментарий исходника

```
Reads the descriptor from the given JSON object
```

<a id="sym-1512885"></a>

## FProjectDescriptor::Save

Source/Runtime/Projects/Public/ProjectDescriptor.h, строка 130 · prototype

```
bool FProjectDescriptor::Save(const FString & FileName,FText & OutFailReason)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512528)

Комментарий исходника

```
Saves the descriptor to the given file.
```

<a id="sym-1512886"></a>

## FProjectDescriptor::Write

Source/Runtime/Projects/Public/ProjectDescriptor.h, строка 133 · prototype

```
void FProjectDescriptor::Write(TJsonWriter<> & Writer,const FString & PathToProject) const
```

[Разбор связанной реализации](symbols-1513.md#sym-1512529)

Комментарий исходника

```
Writes the descriptor to the given JSON object
```

<a id="sym-1512887"></a>

## FProjectDescriptor::GetExtension

Source/Runtime/Projects/Public/ProjectDescriptor.h, строка 136 · prototype

```
FString FProjectDescriptor::GetExtension()
```

[Разбор связанной реализации](symbols-1513.md#sym-1512530)

Комментарий исходника

```
Returns the extension used for project descriptors (uproject)
```

<a id="sym-1512888"></a>

## FProjectDescriptor::GetAdditionalPluginDirectories

Source/Runtime/Projects/Public/ProjectDescriptor.h, строка 139 · function

```
const TArray<FString> & FProjectDescriptor::GetAdditionalPluginDirectories() const
```

Границы Ctags · строки 139–142

```
141 Возвращает AdditionalPluginDirectories
```

<a id="sym-1512889"></a>

## FProjectDescriptor::AddPluginDirectory

Source/Runtime/Projects/Public/ProjectDescriptor.h, строка 150 · prototype

```
bool FProjectDescriptor::AddPluginDirectory(const FString & Dir)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512532)

Комментарий исходника

```
Adds a directory to the additional plugin directories list. 

@param Dir - the new directory to add (must be a full path)
@return whether the plugin directory list was changed
```

<a id="sym-1512890"></a>

## FProjectDescriptor::RemovePluginDirectory

Source/Runtime/Projects/Public/ProjectDescriptor.h, строка 157 · prototype

```
bool FProjectDescriptor::RemovePluginDirectory(const FString & Dir)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512533)

Комментарий исходника

```
Removes the directory from the list to scan

@param Dir the directory to remove (must be a full path)
@return whether the plugin directory list was changed
```

<a id="sym-1512891"></a>

## FProjectDescriptor::GetAdditionalRootDirectories

Source/Runtime/Projects/Public/ProjectDescriptor.h, строка 160 · function

```
const TArray<FString> & FProjectDescriptor::GetAdditionalRootDirectories() const
```

Границы Ctags · строки 160–163

```
162 Возвращает AdditionalRootDirectories
```

<a id="sym-1512892"></a>

## FProjectDescriptor::AddRootDirectory

Source/Runtime/Projects/Public/ProjectDescriptor.h, строка 171 · prototype

```
bool FProjectDescriptor::AddRootDirectory(const FString & Dir)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512534)

Комментарий исходника

```
Adds a directory to the additional root directories list. 

@param Dir - the new directory to add (must be a full path)
@return whether the root directory list was changed
```

<a id="sym-1512893"></a>

## FProjectDescriptor::RemoveRootDirectory

Source/Runtime/Projects/Public/ProjectDescriptor.h, строка 178 · prototype

```
bool FProjectDescriptor::RemoveRootDirectory(const FString & Dir)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512535)

Комментарий исходника

```
Removes the directory from the list to scan

@param Dir the directory to remove (must be a full path)
@return whether the root directory list was changed
```

<a id="sym-1512894"></a>

## FProjectDescriptor::HasModule

Source/Runtime/Projects/Public/ProjectDescriptor.h, строка 182 · prototype

```
bool FProjectDescriptor::HasModule(FName ModuleName) const
```

[Разбор связанной реализации](symbols-1513.md#sym-1512536)

Комментарий исходника

```
Returns whether the project has a module of the given name
```

<a id="sym-1512895"></a>

## FProjectDescriptor::MakePathRelativeToProject

Source/Runtime/Projects/Public/ProjectDescriptor.h, строка 187 · prototype

```
const FString FProjectDescriptor::MakePathRelativeToProject(const FString & Dir,const FString & PathToProject) const
```

[Разбор связанной реализации](symbols-1513.md#sym-1512531)

Комментарий исходника

```
@return the path relative to this project if possible
```

<a id="sym-1512896"></a>

## FProjectDescriptor::Read

Source/Runtime/Projects/Public/ProjectDescriptor.h, строка 207 · prototype

```
bool FProjectDescriptor::Read(const UE::Json::FConstObject Object,const FString & PathToProject,FText & OutFailReason)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512524)

<a id="sym-1512897"></a>

## FProjectEditorRecord::QueueUpdate

Source/Runtime/Projects/Public/ProjectEditorRecords.h, строка 52 · prototype

```
void FProjectEditorRecord::QueueUpdate(TUniqueFunction<void (FProjectEditorRecord &)> && InUpdateFunction)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512541)

Комментарий исходника

```
This is the main way to interact with the json contents to add entries in a safe way.

QueueUpdate schedules a task that will try to run in another thread and perform these operations:
- Acquires a system wide lock
- Loads the latest records from disk
- Runs the function passed as a parameter with the loaded contents
- Saves the records to disk
- Releases system wide lock

@param Function used to update the records in a worker thread
```

<a id="sym-1512898"></a>

## FProjectEditorRecord::Load

Source/Runtime/Projects/Public/ProjectEditorRecords.h, строка 60 · prototype

```
FProjectEditorRecord FProjectEditorRecord::Load()
```

[Разбор связанной реализации](symbols-1513.md#sym-1512537)

Комментарий исходника

```
Loads a project editor record from disk, using the default location %LOCALAPPDATA%/UnrealEngine/Editor/ProjectEditorRecords.json
location can be overriden by cvar r.Editor.ProjectEditorRecordsFile

@return	The struct loaded from disk, or an empty one.
```

<a id="sym-1512899"></a>

## FProjectEditorRecord::FindOrAddProperty

Source/Runtime/Projects/Public/ProjectEditorRecords.h, строка 68 · prototype

```
const TSharedPtr<FJsonObject> FProjectEditorRecord::FindOrAddProperty(const FString & InProperty)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512539)

Комментарий исходника

```
Finds or adds an object property to the root of the json

@param The name of the property to find or add
@return Shared pointer to the json object corresponding to the property input
```

<a id="sym-1512900"></a>

## FProjectEditorRecord::MakeDefaultProperties

Source/Runtime/Projects/Public/ProjectEditorRecords.h, строка 78 · prototype

```
TSharedPtr<FJsonObject> FProjectEditorRecord::MakeDefaultProperties()
```

[Разбор связанной реализации](symbols-1513.md#sym-1512540)

Комментарий исходника

```
Creates a JsonObject containing the default entries 
- Path to the UnrealEditor.exe used when calling this function (meant to be UnrealEditor.exe)
- Path to the base directory when calling this function
- Current timestamp

@return JsonObject containing the default entries for a project
```

<a id="sym-1512901"></a>

## FProjectEditorRecord::TearDown

Source/Runtime/Projects/Public/ProjectEditorRecords.h, строка 84 · prototype

```
void FProjectEditorRecord::TearDown()
```

[Разбор связанной реализации](symbols-1513.md#sym-1512543)

Комментарий исходника

```
Waits for any queued async tasks to finish if there are any
```

<a id="sym-1512902"></a>

## FProjectEditorRecord::FProjectEditorRecord

Source/Runtime/Projects/Public/ProjectEditorRecords.h, строка 87 · prototype

```
FProjectEditorRecord::FProjectEditorRecord()
```

Явное объявление · строки 87–87

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1512903"></a>

## FProjectEditorRecord::PruneOldEntries

Source/Runtime/Projects/Public/ProjectEditorRecords.h, строка 96 · prototype

```
void FProjectEditorRecord::PruneOldEntries(const TSharedPtr<FJsonObject> & JsonObject)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512544)

Комментарий исходника

```
Goes over the json object and prunes anything older than DaysToKeepRecords
```

<a id="sym-1512904"></a>

## FProjectEditorRecord::GetFileLocation

Source/Runtime/Projects/Public/ProjectEditorRecords.h, строка 99 · prototype

```
const FString FProjectEditorRecord::GetFileLocation()
```

[Разбор связанной реализации](symbols-1513.md#sym-1512545)

Комментарий исходника

```
Gets the location of the file on disk
```

<a id="sym-1512905"></a>

## FProjectEditorRecord::Save

Source/Runtime/Projects/Public/ProjectEditorRecords.h, строка 102 · prototype

```
bool FProjectEditorRecord::Save()
```

[Разбор связанной реализации](symbols-1513.md#sym-1512538)

Комментарий исходника

```
Saves the contents of this structure to disk
```

<a id="sym-1512906"></a>

## UE::ProjectUtilities::ParseProjectDirFromCommandline

Source/Runtime/Projects/Public/ProjectUtilities.h, строка 12 · prototype

```
void UE::ProjectUtilities::ParseProjectDirFromCommandline(int32 ArgC,TCHAR * ArgV[])
```

[Разбор связанной реализации](symbols-1513.md#sym-1512609)

Комментарий исходника

```
Allows a monolithic target to control the game directory by the presence of commandline arguments for the project.
```

<a id="sym-1512907"></a>

## EVerseScope::FromString

Source/Runtime/Projects/Public/VerseScope.h, строка 25 · prototype

```
TOptional<EVerseScope::Type> EVerseScope::FromString(const TCHAR * Text)
```

[Разбор связанной реализации](symbols-1513.md#sym-1512662)

Комментарий исходника

```
Converts a string to a EVerseScope::Type value
```

<a id="sym-1512908"></a>

## EVerseScope::ToString

Source/Runtime/Projects/Public/VerseScope.h, строка 30 · prototype

```
const TCHAR * EVerseScope::ToString(const EVerseScope::Type Value)
```

Комментарий исходника

```
Returns the name of a Verse scope.
```

<a id="sym-1512909"></a>

## PropertyPathHelpersInternal::IteratePropertyPathRecursive

Source/Runtime/PropertyPath/Private/PropertyPathHelpers.cpp, строка 12 · function

```
bool PropertyPathHelpersInternal::IteratePropertyPathRecursive(UStruct * InStruct,ContainerType * InContainer,int32 SegmentIndex,const FCachedPropertyPath & InPropertyPath,FPropertyPathResolver & InResolver)
```

AST · строки 12–154

```
14 Объявляет — const FPropertyPathSegment& Segment = InPropertyPath.GetSegment(SegmentIndex);
15 Объявляет — const int32 ArrayIndex = Segment.GetArrayIndex() == INDEX_NONE ? 0 : Segment.GetArrayIndex();
18 Если (SegmentIndex == 0)
20   Вызывает InPropertyPath.SetCachedContainer(InContainer)
21   Вызывает InPropertyPath.SetCanSafelyUsedCachedAddress(true)
25 Объявляет — FFieldVariant Field = Segment.Resolve(InStruct);
26 Если (Field.IsValid())
28   Объявляет — const bool bFinalSegment = SegmentIndex == (InPropertyPath.GetNumSegments() - 1);
30   Если ( FProperty* Property = Field.Get<FProperty>() )
32     Если (bFinalSegment)
34       Возвращает InResolver.Resolve(static_cast<ContainerType*>(InContainer), InPropertyPath)
36     Иначе
39       Если ( FObjectProperty* ObjectProperty = CastField<FObjectProperty>(Property) )
42         Вызывает InPropertyPath.SetCanSafelyUsedCachedAddress(false)
46         Если ( UObject* CurrentObject = ObjectProperty->GetPropertyValue_InContainer(InContainer, ArrayIndex) )
48           Вызывает InPropertyPath.SetCachedLastContainer(CurrentObject, SegmentIndex)
49           Возвращает IteratePropertyPathRecursive(CurrentObject->GetClass(), CurrentObject, SegmentIndex + 1, InPropertyPath, InResolver)
53       Если ( FWeakObjectProperty* WeakObjectProperty = CastField<FWeakObjectProperty>(Property) )
56         Вызывает InPropertyPath.SetCanSafelyUsedCachedAddress(false)
58         Объявляет — FWeakObjectPtr WeakObject = WeakObjectProperty->GetPropertyValue_InContainer(InContainer, ArrayIndex);
62         Если ( UObject* CurrentObject = WeakObject.Get() )
64           Вызывает InPropertyPath.SetCachedLastContainer(CurrentObject, SegmentIndex)
65           Возвращает IteratePropertyPathRecursive(CurrentObject->GetClass(), CurrentObject, SegmentIndex + 1, InPropertyPath, InResolver)
69       Иначе
69         Если ( FSoftObjectProperty* SoftObjectProperty = CastField<FSoftObjectProperty>(Property) )
72           Вызывает InPropertyPath.SetCanSafelyUsedCachedAddress(false)
74           Объявляет — FSoftObjectPtr SoftObject = SoftObjectProperty->GetPropertyValue_InContainer(InContainer, ArrayIndex);
78           Если ( UObject* CurrentObject = SoftObject.Get() )
80             Вызывает InPropertyPath.SetCachedLastContainer(CurrentObject, SegmentIndex)
81             Возвращает IteratePropertyPathRecursive(CurrentObject->GetClass(), CurrentObject, SegmentIndex + 1, InPropertyPath, InResolver)
85         Иначе
85           Если ( FStructProperty* StructProp = CastField<FStructProperty>(Property) )
88             Возвращает IteratePropertyPathRecursive<void>(StructProp->Struct, StructProp->ContainerPtrToValuePtr<void>(InContainer, ArrayIndex), SegmentIndex + 1, InPropertyPath, InResolver)
90           Иначе
90             Если ( FArrayProperty* ArrayProp = CastField<FArrayProperty>(Property) )
93               Вызывает InPropertyPath.SetCanSafelyUsedCachedAddress(false)
96               Если ( FStructProperty* ArrayOfStructsProp = CastField<FStructProperty>(ArrayProp->Inner) )
98                 Объявляет — FScriptArrayHelper_InContainer ArrayHelper(ArrayProp, InContainer);
99                 Если ( ArrayHelper.IsValidIndex(ArrayIndex) )
102                   Возвращает IteratePropertyPathRecursive<void>(ArrayOfStructsProp->Struct, static_cast<void*>(ArrayHelper.GetRawPtr(ArrayIndex)), SegmentIndex + 1, InPropertyPath, InResolver)
111             Иначе
111               Если ( FSetProperty* SetProperty = CastField<FSetProperty>(Property) )
115               Иначе
115                 Если ( FMapProperty* MapProperty = CastField<FMapProperty>(Property) )
121   Иначе
124     Если (bFinalSegment)
126       Возвращает InResolver.Resolve(static_cast<ContainerType*>(InContainer), InPropertyPath)
128     Иначе
134       Объявляет — UObject* CurrentObject = nullptr;
135       Объявляет — FProperty* GetterProperty = nullptr;
136       Объявляет — FInternalGetterResolver<UObject*> GetterResolver(CurrentObject, GetterProperty);
138       Объявляет — FCachedPropertyPath TempPath(Segment);
139       Если (GetterResolver.Resolve(InContainer, TempPath))
141         Если (CurrentObject)
143           Вызывает InPropertyPath.SetCanSafelyUsedCachedAddress(false)
144           Вызывает InPropertyPath.SetCachedLastContainer(CurrentObject, SegmentIndex)
146           Возвращает IteratePropertyPathRecursive(CurrentObject->GetClass(), CurrentObject, SegmentIndex + 1, InPropertyPath, InResolver)
153 Возвращает false
```

<a id="sym-1512910"></a>

## PropertyPathHelpersInternal::FCallGetterFunctionAsStringHelper::CallGetterFunction

Source/Runtime/PropertyPath/Private/PropertyPathHelpers.cpp, строка 160 · function

```
bool PropertyPathHelpersInternal::FCallGetterFunctionAsStringHelper::CallGetterFunction(ContainerType * InContainer,UFunction * InFunction,FString & OutValue,uint32 PPF_Flags)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 160–164

```
163 Возвращает false
```

<a id="sym-1512911"></a>

## PropertyPathHelpersInternal::FCallGetterFunctionAsStringHelper::CallGetterFunction

Source/Runtime/PropertyPath/Private/PropertyPathHelpers.cpp, строка 171 · function

```
bool PropertyPathHelpersInternal::FCallGetterFunctionAsStringHelper::CallGetterFunction(UObject * InContainer,UFunction * InFunction,FString & OutValue,uint32 PPF_Flags)
```

AST · строки 171–194

```
174 Если ( InFunction->NumParms == 1 )
177   Если ( FProperty* ReturnProperty = InFunction->GetReturnProperty() )
179     Если ( !InContainer->IsUnreachable() )
182       Объявляет — TArray<uint8> TempBuffer;
183       Вызывает TempBuffer.AddUninitialized(ReturnProperty->GetElementSize())
184       Вызывает ReturnProperty->InitializeValue(TempBuffer.GetData())
186       Вызывает InContainer->ProcessEvent(InFunction, TempBuffer.GetData())
187       Вызывает ReturnProperty->ExportTextItem_Direct(OutValue, TempBuffer.GetData(), nullptr, nullptr, PPF_Flags)
188       Возвращает true
193 Возвращает false
```

<a id="sym-1512912"></a>

## PropertyPathHelpersInternal::GetPropertyValueAsString

Source/Runtime/PropertyPath/Private/PropertyPathHelpers.cpp, строка 198 · function

```
bool PropertyPathHelpersInternal::GetPropertyValueAsString(ContainerType * InContainer,const FCachedPropertyPath & InPropertyPath,FProperty * & OutProperty,FString & OutValue,uint32 PPF_Flags)
```

AST · строки 198–250

```
200 Объявляет — const FPropertyPathSegment& LastSegment = InPropertyPath.GetLastSegment();
201 Объявляет — int32 ArrayIndex = LastSegment.GetArrayIndex();
202 Объявляет — FFieldVariant Field = LastSegment.GetField();
205 Если ( FArrayProperty* ArrayProp = Field.Get<FArrayProperty>() )
209   Если (ArrayIndex != INDEX_NONE)
212     Объявляет — FScriptArrayHelper_InContainer ArrayHelper(ArrayProp, InContainer);
213     Если ( ArrayHelper.IsValidIndex(ArrayIndex) )
215       Записывает в OutProperty значение ArrayProp->Inner
216       Вызывает OutProperty->ExportTextItem_Direct(OutValue, static_cast<void*>(ArrayHelper.GetRawPtr(ArrayIndex)), nullptr, nullptr, PPF_Flags)
217       Возвращает true
220   Иначе
223     Если ( !!ArrayProp->ContainerPtrToValuePtr<void>(InContainer) )
225       Записывает в OutProperty значение ArrayProp
226       Вызывает OutProperty->ExportTextItem_InContainer(OutValue, InContainer, nullptr, nullptr, PPF_Flags)
227       Возвращает true
231 Иначе
231   Если (UFunction* Function = Field.Get<UFunction>())
233     Возвращает FCallGetterFunctionAsStringHelper<ContainerType>::CallGetterFunction(InContainer, Function, OutValue, PPF_Flags)
235   Иначе
235     Если (FProperty* Property = Field.Get<FProperty>())
237       Записывает в ArrayIndex значение ArrayIndex == INDEX_NONE ? 0 : ArrayIndex
238       Если ( ArrayIndex < Property->ArrayDim )
240         Если ( void* ValuePtr = Property->ContainerPtrToValuePtr<void>(InContainer, ArrayIndex) )
242           Записывает в OutProperty значение Property
243           Вызывает OutProperty->ExportTextItem_Direct(OutValue, ValuePtr, nullptr, nullptr, PPF_Flags)
244           Возвращает true
249 Возвращает false
```

<a id="sym-1512913"></a>

## PropertyPathHelpersInternal::FCallSetterFunctionFromStringHelper::CallSetterFunction

Source/Runtime/PropertyPath/Private/PropertyPathHelpers.cpp, строка 256 · function

```
bool PropertyPathHelpersInternal::FCallSetterFunctionFromStringHelper::CallSetterFunction(ContainerType * InContainer,UFunction * InFunction,const FString & InValue,uint32 PPF_Flags)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 256–260

```
259 Возвращает false
```

<a id="sym-1512914"></a>

## PropertyPathHelpersInternal::FCallSetterFunctionFromStringHelper::CallSetterFunction

Source/Runtime/PropertyPath/Private/PropertyPathHelpers.cpp, строка 267 · function

```
bool PropertyPathHelpersInternal::FCallSetterFunctionFromStringHelper::CallSetterFunction(UObject * InContainer,UFunction * InFunction,const FString & InValue,uint32 PPF_Flags)
```

AST · строки 267–290

```
270 Если ( InFunction->NumParms == 1 && InFunction->GetReturnProperty() == nullptr )
273   Если ( FProperty* ParamProperty = PropertyPathHelpersInternal::GetFirstParamProperty(InFunction) )
275     Если ( !InContainer->IsUnreachable() )
278       Объявляет — TArray<uint8> TempBuffer;
279       Вызывает TempBuffer.AddUninitialized(ParamProperty->GetElementSize())
280       Вызывает ParamProperty->InitializeValue(TempBuffer.GetData())
282       Вызывает ParamProperty->ImportText_Direct(*InValue, TempBuffer.GetData(), nullptr, PPF_Flags)
283       Вызывает InContainer->ProcessEvent(InFunction, TempBuffer.GetData())
284       Возвращает true
289 Возвращает false
```

<a id="sym-1512915"></a>

## PropertyPathHelpersInternal::FContainerOwnerHelper::GetOwner

Source/Runtime/PropertyPath/Private/PropertyPathHelpers.cpp, строка 297 · function

```
UObject * PropertyPathHelpersInternal::FContainerOwnerHelper::GetOwner(ContainerType *)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 297–297

```
297 Возвращает nullptr
```

<a id="sym-1512916"></a>

## PropertyPathHelpersInternal::FContainerOwnerHelper::GetOwner

Source/Runtime/PropertyPath/Private/PropertyPathHelpers.cpp, строка 304 · function

```
UObject * PropertyPathHelpersInternal::FContainerOwnerHelper::GetOwner(UObject * InContainer)
```

AST · строки 304–304

```
304 Возвращает InContainer
```

<a id="sym-1512917"></a>

## PropertyPathHelpersInternal::SetPropertyValueFromString

Source/Runtime/PropertyPath/Private/PropertyPathHelpers.cpp, строка 308 · function

```
bool PropertyPathHelpersInternal::SetPropertyValueFromString(ContainerType * InContainer,const FCachedPropertyPath & InPropertyPath,const FString & InValue,uint32 PPF_Flags)
```

AST · строки 308–359

```
310 Объявляет — const FPropertyPathSegment& LastSegment = InPropertyPath.GetLastSegment();
311 Объявляет — int32 ArrayIndex = LastSegment.GetArrayIndex();
312 Объявляет — FFieldVariant Field = LastSegment.GetField();
314 Объявляет — UObject* OwnerObject = FContainerOwnerHelper<ContainerType>::GetOwner(InContainer);
317 Если ( FArrayProperty* ArrayProp = Field.Get<FArrayProperty>() )
321   Если (ArrayIndex != INDEX_NONE)
324     Объявляет — FScriptArrayHelper_InContainer ArrayHelper(ArrayProp, InContainer);
325     Если ( ArrayHelper.IsValidIndex(ArrayIndex) )
327       Вызывает ArrayProp->Inner->ImportText_Direct(*InValue, static_cast<void*>(ArrayHelper.GetRawPtr(ArrayIndex)), OwnerObject, PPF_Flags)
328       Возвращает true
331   Иначе
334     Если ( !!ArrayProp->ContainerPtrToValuePtr<void>(InContainer) )
336       Вызывает ArrayProp->ImportText_InContainer(*InValue, InContainer, OwnerObject, PPF_Flags)
337       Возвращает true
341 Иначе
341   Если (UFunction* Function = Field.Get<UFunction>())
343     Возвращает FCallSetterFunctionFromStringHelper<ContainerType>::CallSetterFunction(InContainer, Function, InValue, PPF_Flags)
345   Иначе
345     Если (FProperty* Property = Field.Get<FProperty>())
347       Записывает в ArrayIndex значение ArrayIndex == INDEX_NONE ? 0 : ArrayIndex
348       Если (ArrayIndex < Property->ArrayDim)
350         Если ( void* ValuePtr = Property->ContainerPtrToValuePtr<void>(InContainer, ArrayIndex) )
352           Вызывает Property->ImportText_Direct(*InValue, ValuePtr, OwnerObject, PPF_Flags)
353           Возвращает true
358 Возвращает false
```

<a id="sym-1512918"></a>

## PropertyPathHelpersInternal::PerformArrayOperation

Source/Runtime/PropertyPath/Private/PropertyPathHelpers.cpp, строка 362 · function

```
bool PropertyPathHelpersInternal::PerformArrayOperation(ContainerType * InContainer,const FCachedPropertyPath & InPropertyPath,TFunctionRef<bool (FScriptArrayHelper &,int32)> InOperation)
```

AST · строки 362–374

```
364 Объявляет — const FPropertyPathSegment& LastSegment = InPropertyPath.GetLastSegment();
365 Объявляет — int32 ArrayIndex = LastSegment.GetArrayIndex();
368 Если ( FArrayProperty* ArrayProp = LastSegment.GetField().Get<FArrayProperty>() )
370   Объявляет — FScriptArrayHelper_InContainer ArrayHelper(ArrayProp, InContainer);
371   Возвращает InOperation(ArrayHelper, ArrayIndex)
373 Возвращает false
```

<a id="sym-1512919"></a>

## PropertyPathHelpersInternal::CacheResolveAddress

Source/Runtime/PropertyPath/Private/PropertyPathHelpers.cpp, строка 378 · function

```
bool PropertyPathHelpersInternal::CacheResolveAddress(ContainerType * InContainer,const FCachedPropertyPath & InPropertyPath)
```

AST · строки 378–431

```
380 Объявляет — const FPropertyPathSegment& LastSegment = InPropertyPath.GetLastSegment();
381 Объявляет — int32 ArrayIndex = LastSegment.GetArrayIndex();
382 Объявляет — FFieldVariant Field = LastSegment.GetField();
385 Если ( FArrayProperty* ArrayProp = Field.Get<FArrayProperty>() )
389   Если (ArrayIndex != INDEX_NONE)
392     Объявляет — FScriptArrayHelper_InContainer ArrayHelper(ArrayProp, InContainer);
393     Если ( ArrayHelper.IsValidIndex(ArrayIndex) )
395       Если (void* Address = static_cast<void*>(ArrayHelper.GetRawPtr(ArrayIndex)))
397         Вызывает InPropertyPath.ResolveLeaf(Address)
398         Возвращает true
402   Иначе
405     Если (void* Address = ArrayProp->ContainerPtrToValuePtr<void>(InContainer))
407       Вызывает InPropertyPath.ResolveLeaf(Address)
408       Возвращает true
412 Иначе
412   Если (UFunction* Function = Field.Get<UFunction>())
414     Вызывает InPropertyPath.ResolveLeaf(Function)
415     Возвращает true
417   Иначе
417     Если (FProperty* Property = Field.Get<FProperty>())
419       Записывает в ArrayIndex значение ArrayIndex == INDEX_NONE ? 0 : ArrayIndex
420       Если ( ArrayIndex < Property->ArrayDim )
422         Если (void* Address = Property->ContainerPtrToValuePtr<void>(InContainer, ArrayIndex))
424           Вызывает InPropertyPath.ResolveLeaf(Address)
425           Возвращает true
430 Возвращает false
```

<a id="sym-1512920"></a>

## PropertyPathHelpersInternal::CopyResolvedPaths

Source/Runtime/PropertyPath/Private/PropertyPathHelpers.cpp, строка 434 · function

```
bool PropertyPathHelpersInternal::CopyResolvedPaths(const FCachedPropertyPath & InDestPropertyPath,const FCachedPropertyPath & InSrcPropertyPath)
```

AST · строки 434–469

```
437 Если (InDestPropertyPath.GetCachedFunction() != nullptr && InSrcPropertyPath.GetCachedFunction() != nullptr)
440   Возвращает false
442 Иначе
442   Если (InDestPropertyPath.GetCachedAddress() != nullptr && InSrcPropertyPath.GetCachedAddress() != nullptr)
444     Объявляет — const FPropertyPathSegment& DestLastSegment = InDestPropertyPath.GetLastSegment();
445     Объявляет — FProperty* DestProperty = CastFieldChecked<FProperty>(DestLastSegment.GetField().ToField());
446     Объявляет — FArrayProperty* DestArrayProp = CastField<FArrayProperty>(DestProperty);
447     Если ( DestArrayProp && DestLastSegment.GetArrayIndex() != INDEX_NONE )
449       Вызывает DestArrayProp->Inner->CopySingleValue(InDestPropertyPath.GetCachedAddress(), InSrcPropertyPath.GetCachedAddress())
451     Иначе
451       Если (DestProperty->ArrayDim > 1)
453         Вызывает DestProperty->CopyCompleteValue(InDestPropertyPath.GetCachedAddress(), InSrcPropertyPath.GetCachedAddress())
455       Иначе
455         Если (FBoolProperty* DestBoolProperty = CastField<FBoolProperty>(DestProperty))
457           Объявляет — FBoolProperty* SrcBoolProperty = InSrcPropertyPath.GetLastSegment().GetField().Get<FBoolProperty>();
458           Объявляет — const bool bValue = SrcBoolProperty->GetPropertyValue(InSrcPropertyPath.GetCachedAddress());
459           Вызывает DestBoolProperty->SetPropertyValue(InDestPropertyPath.GetCachedAddress(), bValue)
461         Иначе
463           Вызывает DestProperty->CopySingleValue(InDestPropertyPath.GetCachedAddress(), InSrcPropertyPath.GetCachedAddress())
465     Возвращает true
468 Возвращает false
```

<a id="sym-1512921"></a>

## PropertyPathHelpersInternal::CanCopyProperties

Source/Runtime/PropertyPath/Private/PropertyPathHelpers.cpp, строка 472 · function

```
bool PropertyPathHelpersInternal::CanCopyProperties(const FCachedPropertyPath & InDestPropertyPath,const FCachedPropertyPath & InSrcPropertyPath)
```

AST · строки 472–493

```
474 Объявляет — const FPropertyPathSegment& DestLastSegment = InDestPropertyPath.GetLastSegment();
475 Объявляет — const FPropertyPathSegment& SrcLastSegment = InSrcPropertyPath.GetLastSegment();
477 Объявляет — FProperty* DestProperty = DestLastSegment.GetField().Get<FProperty>();
478 Объявляет — FProperty* SrcProperty = SrcLastSegment.GetField().Get<FProperty>();
480 Если (SrcProperty && DestProperty)
482   Объявляет — FArrayProperty* DestArrayProperty = CastField<FArrayProperty>(DestProperty);
483   Объявляет — FArrayProperty* SrcArrayProperty = CastField<FArrayProperty>(SrcProperty);
486   Объявляет — FFieldClass* DestClass = (DestArrayProperty != nullptr && DestLastSegment.GetArrayIndex() != INDEX_NONE) ? DestArrayProperty->Inner->GetClass() : DestProperty->GetClass();
487   Объявляет — FFieldClass* SrcClass = (SrcArrayProperty != nullptr && SrcLastSegment.GetArrayIndex() != INDEX_NONE) ? SrcArrayProperty->Inner->GetClass() : SrcProperty->GetClass();
489   Возвращает DestClass == SrcClass && SrcProperty->ArrayDim == DestProperty->ArrayDim
492 Возвращает false
```

<a id="sym-1512922"></a>

## PropertyPathHelpersInternal::ResolvePropertyPath

Source/Runtime/PropertyPath/Private/PropertyPathHelpers.cpp, строка 495 · function

```
bool PropertyPathHelpersInternal::ResolvePropertyPath(UObject * InContainer,const FString & InPropertyPath,FPropertyPathResolver & InResolver)
```

AST · строки 495–504

```
497 Если (InContainer)
499   Объявляет — FCachedPropertyPath InternalPropertyPath(InPropertyPath);
500   Возвращает IteratePropertyPathRecursive<UObject>(InContainer->GetClass(), InContainer, 0, InternalPropertyPath, InResolver)
503 Возвращает false
```

<a id="sym-1512923"></a>

## PropertyPathHelpersInternal::ResolvePropertyPath

Source/Runtime/PropertyPath/Private/PropertyPathHelpers.cpp, строка 506 · function

```
bool PropertyPathHelpersInternal::ResolvePropertyPath(UObject * InContainer,const FCachedPropertyPath & InPropertyPath,FPropertyPathResolver & InResolver)
```

AST · строки 506–514

```
508 Если (InContainer)
510   Возвращает IteratePropertyPathRecursive<UObject>(InContainer->GetClass(), InContainer, 0, InPropertyPath, InResolver)
513 Возвращает false
```

<a id="sym-1512924"></a>

## PropertyPathHelpersInternal::ResolvePropertyPath

Source/Runtime/PropertyPath/Private/PropertyPathHelpers.cpp, строка 516 · function

```
bool PropertyPathHelpersInternal::ResolvePropertyPath(void * InContainer,UStruct * InStruct,const FString & InPropertyPath,FPropertyPathResolver & InResolver)
```

AST · строки 516–520

```
518 Объявляет — FCachedPropertyPath InternalPropertyPath(InPropertyPath);
519 Возвращает IteratePropertyPathRecursive<void>(InStruct, InContainer, 0, InternalPropertyPath, InResolver)
```

<a id="sym-1512925"></a>

## PropertyPathHelpersInternal::ResolvePropertyPath

Source/Runtime/PropertyPath/Private/PropertyPathHelpers.cpp, строка 522 · function

```
bool PropertyPathHelpersInternal::ResolvePropertyPath(void * InContainer,UStruct * InStruct,const FCachedPropertyPath & InPropertyPath,FPropertyPathResolver & InResolver)
```

AST · строки 522–525

```
524 Возвращает IteratePropertyPathRecursive<void>(InStruct, InContainer, 0, InPropertyPath, InResolver)
```

<a id="sym-1512926"></a>

## PropertyPathHelpersInternal::GetFirstParamProperty

Source/Runtime/PropertyPath/Private/PropertyPathHelpers.cpp, строка 527 · function

```
FProperty * PropertyPathHelpersInternal::GetFirstParamProperty(UFunction * InFunction)
```

AST · строки 527–537

```
529 Цикл — for( TFieldIterator<FProperty> It(InFunction); It && (It->PropertyFlags & CPF_Parm); ++It )
531   Если ( (It->PropertyFlags & CPF_ReturnParm) == 0 )
533     Возвращает *It
536 Возвращает nullptr
```

<a id="sym-1512927"></a>

## PropertyPathHelpersInternal::CallParentSetters

Source/Runtime/PropertyPath/Private/PropertyPathHelpers.cpp, строка 539 · function

```
void PropertyPathHelpersInternal::CallParentSetters(const FCachedPropertyPath & InPropertyPath)
```

AST · строки 539–600

```
541 Объявляет — int32 LastContainerInPathIndex = InPropertyPath.GetCachedLastContainerInPathIndex();
542 Объявляет — int32 IndexAfterCachedLastContainer = InPropertyPath.GetCachedLastContainerInPathIndex() + 1;
544 Объявляет — void* ObjectContainerPtr = LastContainerInPathIndex == INDEX_NONE ? InPropertyPath.GetCachedContainer() : InPropertyPath.GetCachedLastContainerInPath();
549 Объявляет — int32 ParentSegmentIndex = INDEX_NONE;
552 Объявляет — const int32 NumSegments = InPropertyPath.GetNumSegments();
553 Цикл — for (int32 Index = IndexAfterCachedLastContainer; Index < NumSegments; Index++)
555   Объявляет — const FPropertyPathSegment& ParentSegment = InPropertyPath.GetSegment(Index);
556   Объявляет — int32 ParentArrayIndex = ParentSegment.GetArrayIndex();
557   Объявляет — FProperty* ParentProperty = CastFieldChecked<FProperty>(ParentSegment.GetField().ToField());
558   Записывает в ParentArrayIndex значение ParentArrayIndex == INDEX_NONE ? 0 : ParentArrayIndex
560   Если (ParentProperty->HasSetter() && ParentArrayIndex < ParentProperty->ArrayDim)
562     Записывает в ParentSegmentIndex значение Index
563     Выходит из ближайшего цикла или switch — break;
568 Если (ParentSegmentIndex != INDEX_NONE)
570   Объявляет — const FPropertyPathSegment& ParentSegment = InPropertyPath.GetSegment(ParentSegmentIndex);
571   Объявляет — int32 ParentArrayIndex = ParentSegment.GetArrayIndex();
572   Объявляет — FProperty* ParentProperty = CastFieldChecked<FProperty>(ParentSegment.GetField().ToField());
573   Записывает в ParentArrayIndex значение ParentArrayIndex == INDEX_NONE ? 0 : ParentArrayIndex
576   Если (void* ParentAddress = ParentProperty->ContainerPtrToValuePtr<void>(ObjectContainerPtr, ParentArrayIndex))
578     Если (ParentProperty->HasGetter())
583       Объявляет — int32 Size = ParentSegment.GetStruct()->GetPropertiesSize();
584       Объявляет — int32 Alignment = ParentSegment.GetStruct()->GetMinAlignment();
585       Объявляет — uint8* Temp = (uint8*)FMemory_Alloca_Aligned(Size, Alignment);
586       Вызывает FMemory::Memzero(Temp, Size)
588       Вызывает ParentProperty->InitializeValue(Temp)
589       Вызывает ParentProperty->CallGetter(ObjectContainerPtr, Temp)
590       Вызывает ParentProperty->CallSetter(ObjectContainerPtr, Temp)
591       Вызывает ParentProperty->DestroyValue(Temp)
593     Иначе
595       Вызывает ParentProperty->CallSetter(ObjectContainerPtr, ParentAddress)
597     Завершает вызов без значения
```

<a id="sym-1512928"></a>

## PropertyPathHelpersInternal::CallParentGetters

Source/Runtime/PropertyPath/Private/PropertyPathHelpers.cpp, строка 602 · function

```
void PropertyPathHelpersInternal::CallParentGetters(void * OutValue,const FCachedPropertyPath & InPropertyPath,const void * InPropertyAddress)
```

AST · строки 602–674

```
604 Объявляет — int32 LastContainerInPathIndex = InPropertyPath.GetCachedLastContainerInPathIndex();
605 Объявляет — int32 IndexAfterCachedLastContainer = InPropertyPath.GetCachedLastContainerInPathIndex() + 1;
607 Объявляет — void* ObjectContainerPtr = LastContainerInPathIndex == INDEX_NONE ? InPropertyPath.GetCachedContainer() : InPropertyPath.GetCachedLastContainerInPath();
612 Объявляет — auto GetValueFromProperty = [](void* OutValue, const FCachedPropertyPath& InPropertyPath, const void* PropertyAddress) { FProperty* Property = CastFieldChecked<FProperty>(InPropertyPath.GetLastSegment().GetField().ToField()); if (FBoolProperty* BoolProperty = CastField<FBoolProperty>(Property)) { *static_cast<bool*>(OutValue) = BoolProperty->GetPropertyValue(PropertyAddress); } else if (ensure(Property)) { Property->CopySingleValue(OutValue, PropertyAddress); } };
626 Объявляет — int32 ParentSegmentIndex = INDEX_NONE;
629 Объявляет — const int32 NumSegments = InPropertyPath.GetNumSegments();
630 Цикл — for (int32 Index = IndexAfterCachedLastContainer; Index < NumSegments; Index++)
632   Объявляет — const FPropertyPathSegment& ParentSegment = InPropertyPath.GetSegment(Index);
633   Объявляет — int32 ParentArrayIndex = ParentSegment.GetArrayIndex();
634   Объявляет — FProperty* ParentProperty = CastFieldChecked<FProperty>(ParentSegment.GetField().ToField());
635   Записывает в ParentArrayIndex значение ParentArrayIndex == INDEX_NONE ? 0 : ParentArrayIndex
637   Если (ParentProperty->HasGetter() && ParentArrayIndex < ParentProperty->ArrayDim)
639     Записывает в ParentSegmentIndex значение Index
640     Выходит из ближайшего цикла или switch — break;
645 Если (ParentSegmentIndex != INDEX_NONE)
647   Объявляет — const FPropertyPathSegment& ParentSegment = InPropertyPath.GetSegment(ParentSegmentIndex);
648   Объявляет — int32 ParentArrayIndex = ParentSegment.GetArrayIndex();
649   Объявляет — FProperty* ParentProperty = CastFieldChecked<FProperty>(ParentSegment.GetField().ToField());
650   Записывает в ParentArrayIndex значение ParentArrayIndex == INDEX_NONE ? 0 : ParentArrayIndex
653   Объявляет — void* ParentAddress = ParentProperty->ContainerPtrToValuePtr<void>(ObjectContainerPtr, ParentArrayIndex);
654   Если (ensure(ParentAddress))
656     Объявляет — int32 Size = ParentSegment.GetStruct()->GetPropertiesSize();
657     Объявляет — int32 Alignment = ParentSegment.GetStruct()->GetMinAlignment();
658     Объявляет — uint8* Temp = (uint8*)FMemory_Alloca_Aligned(Size, Alignment);
659     Вызывает FMemory::Memzero(Temp, Size)
661     Вызывает ParentProperty->InitializeValue(Temp)
662     Вызывает ParentProperty->CallGetter(ObjectContainerPtr, Temp)
665     Объявляет — uint8* TempPropertyAddress = Temp + ((uint8*)InPropertyAddress - (uint8*)ParentAddress);
666     Вызывает GetValueFromProperty(OutValue, InPropertyPath, TempPropertyAddress)
667     Вызывает ParentProperty->DestroyValue(Temp)
670   Завершает вызов без значения
673 Вызывает GetValueFromProperty(OutValue, InPropertyPath, InPropertyAddress)
```

<a id="sym-1512929"></a>

## PropertyPathHelpersInternal::CallParentGetters::__anon5e0f0f190102

Source/Runtime/PropertyPath/Private/PropertyPathHelpers.cpp, строка 613 · function

```
PropertyPathHelpersInternal::CallParentGetters::__anon5e0f0f190102(void* OutValue, const FCachedPropertyPath& InPropertyPath, const void* PropertyAddress)
```

Лямбда AST · строки 613–623

```
612 Захват лямбды — []
614 Объявляет — FProperty* Property = CastFieldChecked<FProperty>(InPropertyPath.GetLastSegment().GetField().ToField());
615 Если (FBoolProperty* BoolProperty = CastField<FBoolProperty>(Property))
617   Записывает в *static_cast<bool*>(OutValue) значение BoolProperty->GetPropertyValue(PropertyAddress)
619 Иначе
619   Если (ensure(Property))
621     Вызывает Property->CopySingleValue(OutValue, PropertyAddress)
```

<a id="sym-1512930"></a>

## FPropertyPathSegment::FPropertyPathSegment

Source/Runtime/PropertyPath/Private/PropertyPathHelpers.cpp, строка 677 · function

```
FPropertyPathSegment::FPropertyPathSegment()
```

AST · строки 677–684

```
678 Инициализирует — : Name(NAME_None) , ArrayIndex(INDEX_NONE) , Struct(nullptr) , Field()
682 Пустое тело функции.
```

<a id="sym-1512931"></a>

## FPropertyPathSegment::FPropertyPathSegment

Source/Runtime/PropertyPath/Private/PropertyPathHelpers.cpp, строка 686 · function

```
FPropertyPathSegment::FPropertyPathSegment(int32 InCount,const TCHAR * InString)
```

AST · строки 686–697

```
687 Инициализирует — : ArrayIndex(INDEX_NONE) , Struct(nullptr) , Field()
691 Объявляет — const TCHAR* PropertyName = nullptr;
692 Объявляет — int32 PropertyNameLength = 0;
693 Вызывает PropertyPathHelpers::FindFieldNameAndArrayIndex(InCount, InString, PropertyNameLength, &PropertyName, ArrayIndex)
694 Вызывает ensure(PropertyName != nullptr)
695 Объявляет — FString PropertyNameString = FString::ConstructFromPtrSize(PropertyName, PropertyNameLength);
696 Записывает в Name значение FName(*PropertyNameString, FNAME_Find)
```

<a id="sym-1512932"></a>

## FPropertyPathSegment::PostSerialize

Source/Runtime/PropertyPath/Private/PropertyPathHelpers.cpp, строка 699 · function

```
void FPropertyPathSegment::PostSerialize(const FArchive & Ar)
```

AST · строки 699–708

```
701 Если (Struct)
704   Объявляет — UStruct* ResolveStruct = Struct;
705   Записывает в Struct значение nullptr
706   Вызывает Resolve(ResolveStruct)
```

<a id="sym-1512933"></a>

## FPropertyPathSegment::MakeUnresolvedCopy

Source/Runtime/PropertyPath/Private/PropertyPathHelpers.cpp, строка 710 · function

```
FPropertyPathSegment FPropertyPathSegment::MakeUnresolvedCopy(const FPropertyPathSegment & ToCopy)
```

AST · строки 710–716

```
712 Объявляет — FPropertyPathSegment Segment;
713 Записывает в Segment.Name значение ToCopy.Name
714 Записывает в Segment.ArrayIndex значение ToCopy.ArrayIndex
715 Возвращает Segment
```

<a id="sym-1512934"></a>

## FPropertyPathSegment::Resolve

Source/Runtime/PropertyPath/Private/PropertyPathHelpers.cpp, строка 718 · function

```
FFieldVariant FPropertyPathSegment::Resolve(UStruct * InStruct) const
```

AST · строки 718–734

```
720 Если ( InStruct )
724   Если ( InStruct != Struct )
726     Записывает в Struct значение InStruct
727     Записывает в Field значение FindUFieldOrFProperty(InStruct, Name)
730   Возвращает Field
733 Возвращает FFieldVariant()
```

<a id="sym-1512935"></a>

## FPropertyPathSegment::GetName

Source/Runtime/PropertyPath/Private/PropertyPathHelpers.cpp, строка 736 · function

```
FName FPropertyPathSegment::GetName() const
```

AST · строки 736–739

```
738 Возвращает Name
```

<a id="sym-1512936"></a>

## FPropertyPathSegment::GetArrayIndex

Source/Runtime/PropertyPath/Private/PropertyPathHelpers.cpp, строка 741 · function

```
int32 FPropertyPathSegment::GetArrayIndex() const
```

AST · строки 741–744

```
743 Возвращает ArrayIndex
```

<a id="sym-1512937"></a>

## FPropertyPathSegment::GetField

Source/Runtime/PropertyPath/Private/PropertyPathHelpers.cpp, строка 746 · function

```
FFieldVariant FPropertyPathSegment::GetField() const
```

AST · строки 746–749

```
748 Возвращает Field
```

<a id="sym-1512938"></a>

## FPropertyPathSegment::GetStruct

Source/Runtime/PropertyPath/Private/PropertyPathHelpers.cpp, строка 751 · function

```
UStruct * FPropertyPathSegment::GetStruct() const
```

AST · строки 751–754

```
753 Возвращает Struct
```

<a id="sym-1512939"></a>

## FCachedPropertyPath::FCachedPropertyPath

Source/Runtime/PropertyPath/Private/PropertyPathHelpers.cpp, строка 756 · function

```
FCachedPropertyPath::FCachedPropertyPath()
```

AST · строки 756–764

```
757 Инициализирует — : CachedAddress(nullptr) , CachedFunction(nullptr) , CachedContainer(nullptr) , CachedLastContainerInPath(nullptr) , CachedLastContainerInPathIndex(INDEX_NONE) , bCanSafelyUsedCachedAddress(false)
763 Пустое тело функции.
```

<a id="sym-1512940"></a>

## FCachedPropertyPath::FCachedPropertyPath

Source/Runtime/PropertyPath/Private/PropertyPathHelpers.cpp, строка 766 · function

```
FCachedPropertyPath::FCachedPropertyPath(const FString & Path)
```

AST · строки 766–775

```
767 Инициализирует — : CachedAddress(nullptr) , CachedFunction(nullptr) , CachedContainer(nullptr) , CachedLastContainerInPath(nullptr) , CachedLastContainerInPathIndex(INDEX_NONE) , bCanSafelyUsedCachedAddress(false)
774 Вызывает MakeFromString(Path)
```

<a id="sym-1512941"></a>

## FCachedPropertyPath::FCachedPropertyPath

Source/Runtime/PropertyPath/Private/PropertyPathHelpers.cpp, строка 777 · function

```
FCachedPropertyPath::FCachedPropertyPath(const TArray<FString> & PathSegments)
```

AST · строки 777–789

```
778 Инициализирует — : CachedAddress(nullptr) , CachedFunction(nullptr) , CachedContainer(nullptr) , CachedLastContainerInPath(nullptr) , CachedLastContainerInPathIndex(INDEX_NONE) , bCanSafelyUsedCachedAddress(false)
785 Перебор — for (const FString& Segment : PathSegments)
787   Вызывает Segments.Add(FPropertyPathSegment(Segment.Len(), *Segment))
```

<a id="sym-1512942"></a>

## FCachedPropertyPath::FCachedPropertyPath

Source/Runtime/PropertyPath/Private/PropertyPathHelpers.cpp, строка 791 · function

```
FCachedPropertyPath::FCachedPropertyPath(const FPropertyPathSegment & Segment)
```

AST · строки 791–800

```
792 Инициализирует — : CachedAddress(nullptr) , CachedFunction(nullptr) , CachedContainer(nullptr) , CachedLastContainerInPath(nullptr) , CachedLastContainerInPathIndex(INDEX_NONE) , bCanSafelyUsedCachedAddress(false)
799 Вызывает Segments.Add(Segment)
```

<a id="sym-1512943"></a>

## FCachedPropertyPath::FCachedPropertyPath

Source/Runtime/PropertyPath/Private/PropertyPathHelpers.cpp, строка 802 · function

```
FCachedPropertyPath::FCachedPropertyPath(const FPropertyChangedChainEvent & PropertyChangedChainEvent)
```

AST · строки 802–811

```
803 Инициализирует — : CachedAddress(nullptr) , CachedFunction(nullptr) , CachedContainer(nullptr) , CachedLastContainerInPath(nullptr) , CachedLastContainerInPathIndex(INDEX_NONE) , bCanSafelyUsedCachedAddress(false)
810 Вызывает MakeFromChangeEvent(PropertyChangedChainEvent)
```

<a id="sym-1512944"></a>

## FCachedPropertyPath::FCachedPropertyPath

Source/Runtime/PropertyPath/Private/PropertyPathHelpers.cpp, строка 813 · function

```
FCachedPropertyPath::FCachedPropertyPath(const FPropertyChangedEvent & PropertyChangedEvent,const FEditPropertyChain & PropertyChain)
```

AST · строки 813–822

```
814 Инициализирует — : CachedAddress(nullptr) , CachedFunction(nullptr) , CachedContainer(nullptr) , CachedLastContainerInPath(nullptr) , CachedLastContainerInPathIndex(INDEX_NONE) , bCanSafelyUsedCachedAddress(false)
821 Вызывает MakeFromChangeEvent(PropertyChangedEvent, PropertyChain)
```

<a id="sym-1512945"></a>

## FCachedPropertyPath::~FCachedPropertyPath

Source/Runtime/PropertyPath/Private/PropertyPathHelpers.cpp, строка 824 · prototype

```
FCachedPropertyPath::~FCachedPropertyPath()
```

Явное объявление · строки 824–824

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1512946"></a>

## FCachedPropertyPath::MakeFromString

Source/Runtime/PropertyPath/Private/PropertyPathHelpers.cpp, строка 826 · function

```
void FCachedPropertyPath::MakeFromString(const FString & InPropertyPath)
```

AST · строки 826–843

```
828 Объявляет — const TCHAR Delim = TEXT('.');
829 Объявляет — const TCHAR* Path = *InPropertyPath;
830 Объявляет — int32 Length = InPropertyPath.Len();
831 Объявляет — int32 Offset = 0;
832 Объявляет — int32 Start = 0;
833 Цикл с условием — while(Offset < Length)
835   Если (Path[Offset] == Delim)
837     Вызывает Segments.Add(FPropertyPathSegment(Offset - Start, &Path[Start]))
838     Записывает в Start значение ++Offset
840   Операция — Offset++
842 Вызывает Segments.Add(FPropertyPathSegment(Length - Start, &Path[Start]))
```

<a id="sym-1512947"></a>

## FCachedPropertyPath::MakeFromChangeEvent

Source/Runtime/PropertyPath/Private/PropertyPathHelpers.cpp, строка 845 · function

```
void FCachedPropertyPath::MakeFromChangeEvent(const FPropertyChangedChainEvent & PropertyChangedChainEvent)
```

Передаёт управление MakeFromChangeEvent с аргументами PropertyChangedChainEvent, PropertyChangedChainEvent.PropertyChain. Сам вызов записан как отдельная инструкция.

AST · строки 845–848

```
847 Вызывает MakeFromChangeEvent(PropertyChangedChainEvent, PropertyChangedChainEvent.PropertyChain)
```

<a id="sym-1512948"></a>

## FCachedPropertyPath::MakeFromChangeEvent

Source/Runtime/PropertyPath/Private/PropertyPathHelpers.cpp, строка 850 · function

```
void FCachedPropertyPath::MakeFromChangeEvent(const FPropertyChangedEvent & PropertyChangedEvent,const FEditPropertyChain & PropertyChain)
```

AST · строки 850–863

```
852 Цикл — for (TDoubleLinkedList<FProperty*>::TIterator It(PropertyChain.GetHead()); It; ++It)
854   Объявляет — FProperty* Property = *It;
855   Объявляет — FString PropertySegment = Property->GetName();
856   Объявляет — const int32 ArrayIndex = PropertyChangedEvent.GetArrayIndex(PropertySegment);
857   Если (ArrayIndex != INDEX_NONE)
859     Обновляет PropertySegment операцией += с FString::Printf(TEXT("[%d]"), ArrayIndex)
861   Вызывает Segments.Add(FPropertyPathSegment(PropertySegment.Len(), *PropertySegment))
```

<a id="sym-1512949"></a>

## FCachedPropertyPath::MakeUnresolvedCopy

Source/Runtime/PropertyPath/Private/PropertyPathHelpers.cpp, строка 865 · function

```
FCachedPropertyPath FCachedPropertyPath::MakeUnresolvedCopy(const FCachedPropertyPath & ToCopy)
```

AST · строки 865–873

```
867 Объявляет — FCachedPropertyPath Path;
868 Перебор — for (const FPropertyPathSegment& Segment : ToCopy.Segments)
870   Вызывает Path.Segments.Add(FPropertyPathSegment::MakeUnresolvedCopy(Segment))
872 Возвращает Path
```

<a id="sym-1512950"></a>

## FCachedPropertyPath::MakeParentPath

Source/Runtime/PropertyPath/Private/PropertyPathHelpers.cpp, строка 875 · function

```
FCachedPropertyPath FCachedPropertyPath::MakeParentPath() const
```

AST · строки 875–887

```
878 Если (Segments.Num() == 0)
880   Возвращает *this
883 Объявляет — FCachedPropertyPath ParentPath = *this;
884 Вызывает ParentPath.Segments.RemoveAt(ParentPath.Segments.Num() - 1)
886 Возвращает ParentPath
```

<a id="sym-1512951"></a>

## FCachedPropertyPath::GetNumSegments

Source/Runtime/PropertyPath/Private/PropertyPathHelpers.cpp, строка 889 · function

```
int32 FCachedPropertyPath::GetNumSegments() const
```

Возвращает результат Segments.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 889–892

```
891 Возвращает Segments.Num()
```

<a id="sym-1512952"></a>

## FCachedPropertyPath::GetSegment

Source/Runtime/PropertyPath/Private/PropertyPathHelpers.cpp, строка 894 · function

```
const FPropertyPathSegment & FCachedPropertyPath::GetSegment(int32 InSegmentIndex) const
```

Возвращает результат индексирования Segments значением InSegmentIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Segments.

Границы Ctags · строки 894–897

```
896 Возвращает Segments[InSegmentIndex]
```

<a id="sym-1512953"></a>

## FCachedPropertyPath::GetLastSegment

Source/Runtime/PropertyPath/Private/PropertyPathHelpers.cpp, строка 899 · function

```
const FPropertyPathSegment & FCachedPropertyPath::GetLastSegment() const
```

Возвращает результат Segments.Last без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 899–902

```
901 Возвращает Segments.Last()
```

<a id="sym-1512954"></a>

## FInternalCacheResolver::Resolve_Impl

Source/Runtime/PropertyPath/Private/PropertyPathHelpers.cpp, строка 908 · function

```
bool FInternalCacheResolver::Resolve_Impl(ContainerType * InContainer,const FCachedPropertyPath & InPropertyPath)
```

Возвращает результат PropertyPathHelpersInternal::CacheResolveAddress с аргументами InContainer, InPropertyPath. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 908–911

```
910 Возвращает PropertyPathHelpersInternal::CacheResolveAddress(InContainer, InPropertyPath)
```

<a id="sym-1512955"></a>

## FCachedPropertyPath::Resolve

Source/Runtime/PropertyPath/Private/PropertyPathHelpers.cpp, строка 914 · function

```
bool FCachedPropertyPath::Resolve(UObject * InContainer) const
```

AST · строки 914–918

```
916 Объявляет — FInternalCacheResolver Resolver;
917 Возвращает PropertyPathHelpersInternal::ResolvePropertyPath(InContainer, *this, Resolver)
```

<a id="sym-1512956"></a>

## FCachedPropertyPath::ResolveLeaf

Source/Runtime/PropertyPath/Private/PropertyPathHelpers.cpp, строка 920 · function

```
void FCachedPropertyPath::ResolveLeaf(void * InAddress) const
```

AST · строки 920–924

```
922 Вызывает check(CachedFunction == nullptr)
923 Записывает в CachedAddress значение InAddress
```

<a id="sym-1512957"></a>

## FCachedPropertyPath::ResolveLeaf

Source/Runtime/PropertyPath/Private/PropertyPathHelpers.cpp, строка 926 · function

```
void FCachedPropertyPath::ResolveLeaf(UFunction * InFunction) const
```

AST · строки 926–930

```
928 Вызывает check(CachedAddress == nullptr)
929 Записывает в CachedFunction значение InFunction
```

<a id="sym-1512958"></a>

## FCachedPropertyPath::SetCanSafelyUsedCachedAddress

Source/Runtime/PropertyPath/Private/PropertyPathHelpers.cpp, строка 932 · function

```
void FCachedPropertyPath::SetCanSafelyUsedCachedAddress(bool bInCanSafelyUsedCachedAddress) const
```

Выполняет присваивание bCanSafelyUsedCachedAddress из bInCanSafelyUsedCachedAddress. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 932–935

```
934 Записывает в bCanSafelyUsedCachedAddress значение bInCanSafelyUsedCachedAddress
```

<a id="sym-1512959"></a>

## FCachedPropertyPath::SetCachedLastContainer

Source/Runtime/PropertyPath/Private/PropertyPathHelpers.cpp, строка 937 · function

```
void FCachedPropertyPath::SetCachedLastContainer(void * InContainer,int32 InIndex) const
```

AST · строки 937–942

```
939 Вызывает SetCanSafelyUsedCachedAddress(false)
940 Записывает в CachedLastContainerInPath значение InContainer
941 Записывает в CachedLastContainerInPathIndex значение InIndex
```

<a id="sym-1512960"></a>

## FCachedPropertyPath::GetCachedLastContainerInPath

Source/Runtime/PropertyPath/Private/PropertyPathHelpers.cpp, строка 944 · function

```
void * FCachedPropertyPath::GetCachedLastContainerInPath() const
```

AST · строки 944–947

```
946 Возвращает CachedLastContainerInPath
```

<a id="sym-1512961"></a>

## FCachedPropertyPath::GetCachedLastContainerInPathIndex

Source/Runtime/PropertyPath/Private/PropertyPathHelpers.cpp, строка 949 · function

```
int32 FCachedPropertyPath::GetCachedLastContainerInPathIndex() const
```

AST · строки 949–952

```
951 Возвращает CachedLastContainerInPathIndex
```

<a id="sym-1512962"></a>

## FCachedPropertyPath::IsResolved

Source/Runtime/PropertyPath/Private/PropertyPathHelpers.cpp, строка 954 · function

```
bool FCachedPropertyPath::IsResolved() const
```

AST · строки 954–957

```
956 Возвращает (CachedFunction != nullptr || CachedAddress != nullptr)
```

<a id="sym-1512963"></a>

## FCachedPropertyPath::IsFullyResolved

Source/Runtime/PropertyPath/Private/PropertyPathHelpers.cpp, строка 959 · function

```
bool FCachedPropertyPath::IsFullyResolved() const
```

AST · строки 959–963

```
961 Объявляет — bool bCachedContainer = CachedContainer != nullptr;
962 Возвращает bCanSafelyUsedCachedAddress && bCachedContainer && IsResolved()
```

<a id="sym-1512964"></a>

## FCachedPropertyPath::GetCachedAddress

Source/Runtime/PropertyPath/Private/PropertyPathHelpers.cpp, строка 965 · function

```
void * FCachedPropertyPath::GetCachedAddress() const
```

AST · строки 965–970

```
969 Возвращает CachedAddress
```

<a id="sym-1512965"></a>

## FCachedPropertyPath::GetCachedFunction

Source/Runtime/PropertyPath/Private/PropertyPathHelpers.cpp, строка 972 · function

```
UFunction * FCachedPropertyPath::GetCachedFunction() const
```

AST · строки 972–975

```
974 Возвращает CachedFunction
```

<a id="sym-1512966"></a>

## FCachedPropertyPath::ToPropertyChangedEvent

Source/Runtime/PropertyPath/Private/PropertyPathHelpers.cpp, строка 977 · function

```
FPropertyChangedEvent FCachedPropertyPath::ToPropertyChangedEvent(EPropertyChangeType::Type InChangeType) const
```

AST · строки 977–992

```
980 Вызывает check(IsResolved())
983 Объявляет — FPropertyChangedEvent PropertyChangedEvent(CastFieldChecked<FProperty>(GetLastSegment().GetField().ToField()), InChangeType);
986 Если (Segments.Num() > 1)
988   Вызывает PropertyChangedEvent.SetActiveMemberProperty(CastFieldChecked<FProperty>(Segments[Segments.Num() - 2].GetField().ToField()))
991 Возвращает PropertyChangedEvent
```

<a id="sym-1512967"></a>

## FCachedPropertyPath::ToEditPropertyChain

Source/Runtime/PropertyPath/Private/PropertyPathHelpers.cpp, строка 994 · function

```
void FCachedPropertyPath::ToEditPropertyChain(FEditPropertyChain & OutPropertyChain) const
```

AST · строки 994–1010

```
997 Вызывает check(IsResolved())
999 Перебор — for (const FPropertyPathSegment& Segment : Segments)
1002   Вызывает OutPropertyChain.AddTail(CastFieldChecked<FProperty>(Segment.GetField().ToField()))
1005 Вызывает OutPropertyChain.SetActivePropertyNode(CastFieldChecked<FProperty>(GetLastSegment().GetField().ToField()))
1006 Если (Segments.Num() > 1)
1008   Вызывает OutPropertyChain.SetActiveMemberPropertyNode(CastFieldChecked<FProperty>(Segments[0].GetField().ToField()))
```

<a id="sym-1512968"></a>

## FCachedPropertyPath::ToString

Source/Runtime/PropertyPath/Private/PropertyPathHelpers.cpp, строка 1012 · function

```
FString FCachedPropertyPath::ToString() const
```

AST · строки 1012–1036

```
1014 Объявляет — FString OutString;
1015 Цикл — for (int32 SegmentIndex = 0; SegmentIndex < Segments.Num(); ++SegmentIndex)
1017   Объявляет — const FPropertyPathSegment& Segment = Segments[SegmentIndex];
1020   Обновляет OutString операцией += с Segment.GetName().ToString()
1023   Если (Segment.GetArrayIndex() != INDEX_NONE)
1025     Обновляет OutString операцией += с FString::Printf(TEXT("[%d]"), Segment.GetArrayIndex())
1029   Если (SegmentIndex < Segments.Num() - 1)
1031     Обновляет OutString операцией += с TEXT(".")
1035 Возвращает OutString
```

<a id="sym-1512969"></a>

## FCachedPropertyPath::operator ==

Source/Runtime/PropertyPath/Private/PropertyPathHelpers.cpp, строка 1038 · function

```
bool FCachedPropertyPath::operator ==(const FString & Other) const
```

Возвращает результат Equals с аргументами Other. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1038–1041

```
1040 Возвращает Equals(Other)
```

<a id="sym-1512970"></a>

## FCachedPropertyPath::Equals

Source/Runtime/PropertyPath/Private/PropertyPathHelpers.cpp, строка 1043 · function

```
bool FCachedPropertyPath::Equals(const FString & Other) const
```

AST · строки 1043–1046

```
1045 Возвращает ToString() == Other
```

<a id="sym-1512971"></a>

## FCachedPropertyPath::GetCachedContainer

Source/Runtime/PropertyPath/Private/PropertyPathHelpers.cpp, строка 1048 · function

```
void * FCachedPropertyPath::GetCachedContainer() const
```

AST · строки 1048–1051

```
1050 Возвращает CachedContainer
```

<a id="sym-1512972"></a>

## FCachedPropertyPath::SetCachedContainer

Source/Runtime/PropertyPath/Private/PropertyPathHelpers.cpp, строка 1053 · function

```
void FCachedPropertyPath::SetCachedContainer(void * InContainer) const
```

Выполняет присваивание CachedContainer из InContainer. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1053–1056

```
1055 Записывает в CachedContainer значение InContainer
```

<a id="sym-1512973"></a>

## FCachedPropertyPath::RemoveFromEnd

Source/Runtime/PropertyPath/Private/PropertyPathHelpers.cpp, строка 1058 · function

```
void FCachedPropertyPath::RemoveFromEnd(int32 InNumSegments)
```

AST · строки 1058–1077

```
1060 Если (InNumSegments <= Segments.Num())
1062   Вызывает Segments.RemoveAt(Segments.Num() - 1, InNumSegments)
1065   Перебор — for (const FPropertyPathSegment& Segment : Segments)
1067     Записывает в Segment.Struct значение nullptr
1068     Записывает в Segment.Field значение FFieldVariant()
1070   Записывает в CachedAddress значение nullptr
1071   Записывает в CachedFunction значение nullptr
1072   Записывает в CachedContainer значение nullptr
1073   Записывает в CachedLastContainerInPath значение nullptr
1074   Записывает в CachedLastContainerInPathIndex значение INDEX_NONE
1075   Записывает в bCanSafelyUsedCachedAddress значение false
```

<a id="sym-1512974"></a>

## FCachedPropertyPath::RemoveFromStart

Source/Runtime/PropertyPath/Private/PropertyPathHelpers.cpp, строка 1079 · function

```
void FCachedPropertyPath::RemoveFromStart(int32 InNumSegments)
```

AST · строки 1079–1098

```
1081 Если (InNumSegments <= Segments.Num())
1083   Вызывает Segments.RemoveAt(0, InNumSegments)
1086   Перебор — for (const FPropertyPathSegment& Segment : Segments)
1088     Записывает в Segment.Struct значение nullptr
1089     Записывает в Segment.Field значение FFieldVariant()
1091   Записывает в CachedAddress значение nullptr
1092   Записывает в CachedFunction значение nullptr
1093   Записывает в CachedContainer значение nullptr
1094   Записывает в CachedLastContainerInPath значение nullptr
1095   Записывает в CachedLastContainerInPathIndex значение INDEX_NONE
1096   Записывает в bCanSafelyUsedCachedAddress значение false
```

<a id="sym-1512975"></a>

## FCachedPropertyPath::GetFProperty

Source/Runtime/PropertyPath/Private/PropertyPathHelpers.cpp, строка 1100 · function

```
FProperty * FCachedPropertyPath::GetFProperty() const
```

AST · строки 1100–1103

```
1102 Возвращает CastField<FProperty>(GetLastSegment().GetField().ToField())
```

<a id="sym-1512976"></a>

## PropertyPathHelpers::FindFieldNameAndArrayIndex

Source/Runtime/PropertyPath/Private/PropertyPathHelpers.cpp, строка 1107 · function

```
void PropertyPathHelpers::FindFieldNameAndArrayIndex(int32 InCount,const TCHAR * InString,int32 & OutCount,const TCHAR ** OutPropertyName,int32 & OutArrayIndex)
```

AST · строки 1107–1128

```
1109 Записывает в *OutPropertyName значение InString
1112 Записывает в OutArrayIndex значение INDEX_NONE
1113 Записывает в OutCount значение InCount
1114 Объявляет — int32 Offset = 1;
1115 Объявляет — const TCHAR Bracket = '[';
1116 Цикл с условием — while ( Offset < InCount )
1118   Если (InString[Offset] == Bracket)
1120     Записывает в OutCount значение Offset
1122     Объявляет — FString ArrayIndexString = FString::ConstructFromPtrSize(&InString[Offset + 1], InCount - Offset - 2);
1123     Записывает в OutArrayIndex значение FCString::Atoi(*ArrayIndexString)
1124     Выходит из ближайшего цикла или switch — break;
1126   Операция — Offset++
```

<a id="sym-1512977"></a>

## PropertyPathHelpers::GetPropertyValueAsString

Source/Runtime/PropertyPath/Private/PropertyPathHelpers.cpp, строка 1130 · function

```
bool PropertyPathHelpers::GetPropertyValueAsString(UObject * InContainer,const FString & InPropertyPath,FString & OutValue,uint32 PPF_Flags)
```

AST · строки 1130–1134

```
1132 Объявляет — FProperty* Property;
1133 Возвращает GetPropertyValueAsString(InContainer, InPropertyPath, OutValue, Property, PPF_Flags)
```

<a id="sym-1512978"></a>

## PropertyPathHelpers::FInternalStringGetterResolver::FInternalStringGetterResolver

Source/Runtime/PropertyPath/Private/PropertyPathHelpers.cpp, строка 1139 · function

```
PropertyPathHelpers::FInternalStringGetterResolver::FInternalStringGetterResolver(FString & InOutValue,FProperty * & InOutProperty,uint32 PPF_Flags)
```

AST · строки 1139–1144

```
1140 Инициализирует — : Value(InOutValue) , Property(InOutProperty) , PPF_Flags(PPF_Flags)
1143 Пустое тело функции.
```

<a id="sym-1512979"></a>

## PropertyPathHelpers::FInternalStringGetterResolver::Resolve_Impl

Source/Runtime/PropertyPath/Private/PropertyPathHelpers.cpp, строка 1147 · function

```
bool PropertyPathHelpers::FInternalStringGetterResolver::Resolve_Impl(ContainerType * InContainer,const FCachedPropertyPath & InPropertyPath)
```

AST · строки 1147–1150

```
1149 Возвращает PropertyPathHelpersInternal::GetPropertyValueAsString<ContainerType>(InContainer, InPropertyPath, Property, Value, PPF_Flags)
```

<a id="sym-1512980"></a>

## PropertyPathHelpers::GetPropertyValueAsString

Source/Runtime/PropertyPath/Private/PropertyPathHelpers.cpp, строка 1157 · function

```
bool PropertyPathHelpers::GetPropertyValueAsString(UObject * InContainer,const FString & InPropertyPath,FString & OutValue,FProperty * & OutProperty,uint32 PPF_Flags)
```

AST · строки 1157–1163

```
1159 Вызывает check(InContainer)
1161 Объявляет — FInternalStringGetterResolver Resolver(OutValue, OutProperty, PPF_Flags);
1162 Возвращает ResolvePropertyPath(InContainer, InPropertyPath, Resolver)
```

<a id="sym-1512981"></a>

## PropertyPathHelpers::GetPropertyValueAsString

Source/Runtime/PropertyPath/Private/PropertyPathHelpers.cpp, строка 1165 · function

```
bool PropertyPathHelpers::GetPropertyValueAsString(void * InContainer,UStruct * InStruct,const FString & InPropertyPath,FString & OutValue,uint32 PPF_Flags)
```

AST · строки 1165–1169

```
1167 Объявляет — FProperty* Property;
1168 Возвращает GetPropertyValueAsString(InContainer, InStruct, InPropertyPath, OutValue, Property, PPF_Flags)
```

<a id="sym-1512982"></a>

## PropertyPathHelpers::GetPropertyValueAsString

Source/Runtime/PropertyPath/Private/PropertyPathHelpers.cpp, строка 1171 · function

```
bool PropertyPathHelpers::GetPropertyValueAsString(void * InContainer,UStruct * InStruct,const FString & InPropertyPath,FString & OutValue,FProperty * & OutProperty,uint32 PPF_Flags)
```

AST · строки 1171–1178

```
1173 Вызывает check(InContainer)
1174 Вызывает check(InStruct)
1176 Объявляет — FInternalStringGetterResolver Resolver(OutValue, OutProperty, PPF_Flags);
1177 Возвращает ResolvePropertyPath(InContainer, InStruct, InPropertyPath, Resolver)
```

<a id="sym-1512983"></a>

## PropertyPathHelpers::GetPropertyValueAsString

Source/Runtime/PropertyPath/Private/PropertyPathHelpers.cpp, строка 1180 · function

```
bool PropertyPathHelpers::GetPropertyValueAsString(UObject * InContainer,const FCachedPropertyPath & InPropertyPath,FString & OutValue,uint32 PPF_Flags)
```

AST · строки 1180–1187

```
1182 Вызывает check(InContainer)
1184 Объявляет — FProperty* Property;
1185 Объявляет — FInternalStringGetterResolver Resolver(OutValue, Property, PPF_Flags);
1186 Возвращает ResolvePropertyPath(InContainer, InPropertyPath, Resolver)
```

<a id="sym-1512984"></a>

## PropertyPathHelpers::GetPropertyValueAsString

Source/Runtime/PropertyPath/Private/PropertyPathHelpers.cpp, строка 1189 · function

```
bool PropertyPathHelpers::GetPropertyValueAsString(void * InContainer,UStruct * InStruct,const FCachedPropertyPath & InPropertyPath,FString & OutValue,uint32 PPF_Flags)
```

AST · строки 1189–1197

```
1191 Вызывает check(InContainer)
1192 Вызывает check(InStruct)
1194 Объявляет — FProperty* Property;
1195 Объявляет — FInternalStringGetterResolver Resolver(OutValue, Property, PPF_Flags);
1196 Возвращает ResolvePropertyPath(InContainer, InStruct, InPropertyPath, Resolver)
```

<a id="sym-1512985"></a>

## PropertyPathHelpers::FInternalStringSetterResolver::FInternalStringSetterResolver

Source/Runtime/PropertyPath/Private/PropertyPathHelpers.cpp, строка 1202 · function

```
PropertyPathHelpers::FInternalStringSetterResolver::FInternalStringSetterResolver(const FString & InValueAsString,uint32 PPF_Flags)
```

AST · строки 1202–1206

```
1203 Инициализирует — : Value(InValueAsString) , PPF_Flags(PPF_Flags)
1205 Пустое тело функции.
```

<a id="sym-1512986"></a>

## PropertyPathHelpers::FInternalStringSetterResolver::Resolve_Impl

Source/Runtime/PropertyPath/Private/PropertyPathHelpers.cpp, строка 1209 · function

```
bool PropertyPathHelpers::FInternalStringSetterResolver::Resolve_Impl(ContainerType * InContainer,const FCachedPropertyPath & InPropertyPath)
```

AST · строки 1209–1212

```
1211 Возвращает PropertyPathHelpersInternal::SetPropertyValueFromString<ContainerType>(InContainer, InPropertyPath, Value, PPF_Flags)
```

<a id="sym-1512987"></a>

## PropertyPathHelpers::SetPropertyValueFromString

Source/Runtime/PropertyPath/Private/PropertyPathHelpers.cpp, строка 1218 · function

```
bool PropertyPathHelpers::SetPropertyValueFromString(UObject * InContainer,const FString & InPropertyPath,const FString & InValue,uint32 PPF_Flags)
```

AST · строки 1218–1224

```
1220 Вызывает check(InContainer)
1222 Объявляет — FInternalStringSetterResolver Resolver(InValue, PPF_Flags);
1223 Возвращает ResolvePropertyPath(InContainer, InPropertyPath, Resolver)
```

<a id="sym-1512988"></a>

## PropertyPathHelpers::SetPropertyValueFromString

Source/Runtime/PropertyPath/Private/PropertyPathHelpers.cpp, строка 1226 · function

```
bool PropertyPathHelpers::SetPropertyValueFromString(UObject * InContainer,const FCachedPropertyPath & InPropertyPath,const FString & InValue,uint32 PPF_Flags)
```

AST · строки 1226–1232

```
1228 Вызывает check(InContainer)
1230 Объявляет — FInternalStringSetterResolver Resolver(InValue, PPF_Flags);
1231 Возвращает ResolvePropertyPath(InContainer, InPropertyPath, Resolver)
```

<a id="sym-1512989"></a>

## PropertyPathHelpers::SetPropertyValueFromString

Source/Runtime/PropertyPath/Private/PropertyPathHelpers.cpp, строка 1234 · function

```
bool PropertyPathHelpers::SetPropertyValueFromString(void * InContainer,UStruct * InStruct,const FString & InPropertyPath,const FString & InValue,uint32 PPF_Flags)
```

AST · строки 1234–1241

```
1236 Вызывает check(InContainer)
1237 Вызывает check(InStruct)
1239 Объявляет — FInternalStringSetterResolver Resolver(InValue, PPF_Flags);
1240 Возвращает ResolvePropertyPath(InContainer, InStruct, InPropertyPath, Resolver)
```

<a id="sym-1512990"></a>

## PropertyPathHelpers::SetPropertyValueFromString

Source/Runtime/PropertyPath/Private/PropertyPathHelpers.cpp, строка 1243 · function

```
bool PropertyPathHelpers::SetPropertyValueFromString(void * InContainer,UStruct * InStruct,const FCachedPropertyPath & InPropertyPath,const FString & InValue,uint32 PPF_Flags)
```

AST · строки 1243–1250

```
1245 Вызывает check(InContainer)
1246 Вызывает check(InStruct)
1248 Объявляет — FInternalStringSetterResolver Resolver(InValue, PPF_Flags);
1249 Возвращает ResolvePropertyPath(InContainer, InStruct, InPropertyPath, Resolver)
```

<a id="sym-1512991"></a>

## PropertyPathHelpers::SetPropertyValue

Source/Runtime/PropertyPath/Private/PropertyPathHelpers.cpp, строка 1252 · function

```
bool PropertyPathHelpers::SetPropertyValue(UObject * InContainer,const FCachedPropertyPath & InPropertyPath,const UScriptStruct * InScriptStruct,const uint8 * InValue)
```

AST · строки 1252–1256

```
1254 Объявляет — PropertyPathHelpersInternal::FPropertyStructView StructView(InScriptStruct, InValue);
1255 Возвращает SetPropertyValue(InContainer, InPropertyPath, StructView)
```

<a id="sym-1512992"></a>

## PropertyPathHelpers::SetPropertyValue

Source/Runtime/PropertyPath/Private/PropertyPathHelpers.cpp, строка 1258 · function

```
bool PropertyPathHelpers::SetPropertyValue(UObject * InContainer,const FString & InPropertyPath,const UScriptStruct * InScriptStruct,const uint8 * InValue)
```

AST · строки 1258–1262

```
1260 Объявляет — PropertyPathHelpersInternal::FPropertyStructView StructView(InScriptStruct, InValue);
1261 Возвращает SetPropertyValue(InContainer, InPropertyPath, StructView)
```

<a id="sym-1512993"></a>

## PropertyPathHelpers::CopyPropertyValue

Source/Runtime/PropertyPath/Private/PropertyPathHelpers.cpp, строка 1264 · function

```
bool PropertyPathHelpers::CopyPropertyValue(UObject * InContainer,const FCachedPropertyPath & InDestPropertyPath,const FCachedPropertyPath & InSrcPropertyPath)
```

AST · строки 1264–1287

```
1266 Если (InDestPropertyPath.IsFullyResolved() && InSrcPropertyPath.IsFullyResolved())
1268   Возвращает PropertyPathHelpersInternal::CopyResolvedPaths(InDestPropertyPath, InSrcPropertyPath)
1270 Иначе
1272   Объявляет — FInternalCacheResolver DestResolver;
1273   Объявляет — FInternalCacheResolver SrcResolver;
1274   Если (ResolvePropertyPath(InContainer, InDestPropertyPath, DestResolver) && ResolvePropertyPath(InContainer, InSrcPropertyPath, SrcResolver))
1276     Если (InDestPropertyPath.IsResolved() && InSrcPropertyPath.IsResolved())
1278       Если (PropertyPathHelpersInternal::CanCopyProperties(InDestPropertyPath, InSrcPropertyPath))
1280         Возвращает PropertyPathHelpersInternal::CopyResolvedPaths(InDestPropertyPath, InSrcPropertyPath)
1286 Возвращает false
```

<a id="sym-1512994"></a>

## PropertyPathHelpers::CopyPropertyValueFast

Source/Runtime/PropertyPath/Private/PropertyPathHelpers.cpp, строка 1289 · function

```
bool PropertyPathHelpers::CopyPropertyValueFast(UObject * InContainer,const FCachedPropertyPath & InDestPropertyPath,const FCachedPropertyPath & InSrcPropertyPath)
```

AST · строки 1289–1298

```
1291 Вызывает check(InContainer == InDestPropertyPath.GetCachedContainer())
1292 Вызывает check(InContainer == InSrcPropertyPath.GetCachedContainer())
1293 Вызывает checkSlow(InDestPropertyPath.IsResolved())
1294 Вызывает checkSlow(InSrcPropertyPath.IsResolved())
1295 Вызывает checkSlow(PropertyPathHelpersInternal::CanCopyProperties(InDestPropertyPath, InSrcPropertyPath))
1297 Возвращает PropertyPathHelpersInternal::CopyResolvedPaths(InDestPropertyPath, InSrcPropertyPath)
```

<a id="sym-1512995"></a>

## PropertyPathHelpers::FInternalArrayOperationResolver::FInternalArrayOperationResolver

Source/Runtime/PropertyPath/Private/PropertyPathHelpers.cpp, строка 1303 · function

```
PropertyPathHelpers::FInternalArrayOperationResolver::FInternalArrayOperationResolver(TFunctionRef<bool (FScriptArrayHelper &,int32)> InOperation)
```

AST · строки 1303–1306

```
1304 Инициализирует — : Operation(InOperation)
1305 Пустое тело функции.
```

<a id="sym-1512996"></a>

## PropertyPathHelpers::FInternalArrayOperationResolver::Resolve_Impl

Source/Runtime/PropertyPath/Private/PropertyPathHelpers.cpp, строка 1309 · function

```
bool PropertyPathHelpers::FInternalArrayOperationResolver::Resolve_Impl(ContainerType * InContainer,const FCachedPropertyPath & InPropertyPath)
```

AST · строки 1309–1312

```
1311 Возвращает PropertyPathHelpersInternal::PerformArrayOperation<ContainerType>(InContainer, InPropertyPath, Operation)
```

<a id="sym-1512997"></a>

## PropertyPathHelpers::PerformArrayOperation

Source/Runtime/PropertyPath/Private/PropertyPathHelpers.cpp, строка 1317 · function

```
bool PropertyPathHelpers::PerformArrayOperation(UObject * InContainer,const FString & InPropertyPath,TFunctionRef<bool (FScriptArrayHelper &,int32)> InOperation)
```

AST · строки 1317–1321

```
1319 Объявляет — FInternalArrayOperationResolver Resolver(InOperation);
1320 Возвращает ResolvePropertyPath(InContainer, InPropertyPath, Resolver)
```

<a id="sym-1512998"></a>

## PropertyPathHelpers::PerformArrayOperation

Source/Runtime/PropertyPath/Private/PropertyPathHelpers.cpp, строка 1323 · function

```
bool PropertyPathHelpers::PerformArrayOperation(UObject * InContainer,const FCachedPropertyPath & InPropertyPath,TFunctionRef<bool (FScriptArrayHelper &,int32)> InOperation)
```

AST · строки 1323–1327

```
1325 Объявляет — FInternalArrayOperationResolver Resolver(InOperation);
1326 Возвращает ResolvePropertyPath(InContainer, InPropertyPath, Resolver)
```

<a id="sym-1512999"></a>

## FPropertyPathModule::StartupModule

Source/Runtime/PropertyPath/Private/PropertyPathModule.cpp, строка 11 · function

```
void FPropertyPathModule::StartupModule()
```

AST · строки 11–11

```
11 Пустое тело функции.
```

<a id="sym-1513000"></a>

## FPropertyPathModule::ShutdownModule

Source/Runtime/PropertyPath/Private/PropertyPathModule.cpp, строка 12 · function

```
void FPropertyPathModule::ShutdownModule()
```

AST · строки 12–12

```
12 Пустое тело функции.
```

