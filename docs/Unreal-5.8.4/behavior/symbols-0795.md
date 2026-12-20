# Записи 794001–795000

[По модулям](README.md) · [Предыдущий том](symbols-0794.md) · [Следующий том](symbols-0796.md)

<a id="sym-794001"></a>

## IWebBrowserNativeProxyModule::DECLARE_EVENT_OneParam

Plugins/Runtime/WebBrowserNativeProxy/Source/WebBrowserNativeProxy/Public/WebBrowserNativeProxyModule.h, строка 59 · prototype

```
IWebBrowserNativeProxyModule::DECLARE_EVENT_OneParam(IWebBrowserNativeProxyModule,FOnBrowserAvailableEvent,const TSharedRef<IWebBrowserWindow> &)
```

Явное объявление · строки 59–59

```
Объявляет событие. Аргументы объявления — (IWebBrowserNativeProxyModule,FOnBrowserAvailableEvent,const TSharedRef<IWebBrowserWindow> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-794002"></a>

## IWebBrowserNativeProxyModule::OnBrowserAvailable

Plugins/Runtime/WebBrowserNativeProxy/Source/WebBrowserNativeProxy/Public/WebBrowserNativeProxyModule.h, строка 60 · prototype

```
FOnBrowserAvailableEvent & IWebBrowserNativeProxyModule::OnBrowserAvailable()
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-794003"></a>

## UWebBrowser::UWebBrowser

Plugins/Runtime/WebBrowserWidget/Source/WebBrowserWidget/Private/WebBrowser.cpp, строка 17 · function

```
UWebBrowser::UWebBrowser(const FObjectInitializer & ObjectInitializer)
```

AST · строки 17–26

```
18 Инициализирует — : Super(ObjectInitializer)
20 Записывает в bIsVariable значение true
24 Записывает в DefaultMaterial значение IWebBrowserModule::Get().GetSingleton()->GetDefaultMaterial()
25 Записывает в DefaultTranslucentMaterial значение IWebBrowserModule::Get().GetSingleton()->GetDefaultTranslucentMaterial()
```

<a id="sym-794004"></a>

## UWebBrowser::LoadURL

Plugins/Runtime/WebBrowserWidget/Source/WebBrowserWidget/Private/WebBrowser.cpp, строка 28 · function

```
void UWebBrowser::LoadURL(FString NewURL)
```

AST · строки 28–34

```
30 Если ( WebBrowserWidget.IsValid() )
32   Возвращает WebBrowserWidget->LoadURL(NewURL)
```

<a id="sym-794005"></a>

## UWebBrowser::LoadString

Plugins/Runtime/WebBrowserWidget/Source/WebBrowserWidget/Private/WebBrowser.cpp, строка 36 · function

```
void UWebBrowser::LoadString(FString Contents,FString DummyURL)
```

AST · строки 36–42

```
38 Если ( WebBrowserWidget.IsValid() )
40   Возвращает WebBrowserWidget->LoadString(Contents, DummyURL)
```

<a id="sym-794006"></a>

## UWebBrowser::ExecuteJavascript

Plugins/Runtime/WebBrowserWidget/Source/WebBrowserWidget/Private/WebBrowser.cpp, строка 44 · function

```
void UWebBrowser::ExecuteJavascript(const FString & ScriptText)
```

AST · строки 44–50

```
46 Если (WebBrowserWidget.IsValid())
48   Возвращает WebBrowserWidget->ExecuteJavascript(ScriptText)
```

<a id="sym-794007"></a>

## UWebBrowser::GetTitleText

Plugins/Runtime/WebBrowserWidget/Source/WebBrowserWidget/Private/WebBrowser.cpp, строка 52 · function

```
FText UWebBrowser::GetTitleText() const
```

AST · строки 52–60

```
54 Если ( WebBrowserWidget.IsValid() )
56   Возвращает WebBrowserWidget->GetTitleText()
59 Возвращает FText::GetEmpty()
```

<a id="sym-794008"></a>

## UWebBrowser::GetUrl

Plugins/Runtime/WebBrowserWidget/Source/WebBrowserWidget/Private/WebBrowser.cpp, строка 62 · function

```
FString UWebBrowser::GetUrl() const
```

AST · строки 62–70

```
64 Если (WebBrowserWidget.IsValid())
66   Возвращает WebBrowserWidget->GetUrl()
69 Возвращает FString()
```

<a id="sym-794009"></a>

## UWebBrowser::ReleaseSlateResources

Plugins/Runtime/WebBrowserWidget/Source/WebBrowserWidget/Private/WebBrowser.cpp, строка 72 · function

```
void UWebBrowser::ReleaseSlateResources(bool bReleaseChildren)
```

AST · строки 72–77

```
74 Вызывает Super::ReleaseSlateResources(bReleaseChildren)
76 Вызывает WebBrowserWidget.Reset()
```

<a id="sym-794010"></a>

## UWebBrowser::RebuildWidget

Plugins/Runtime/WebBrowserWidget/Source/WebBrowserWidget/Private/WebBrowser.cpp, строка 79 · function

```
TSharedRef<SWidget> UWebBrowser::RebuildWidget()
```

AST · строки 79–103

```
81 Если ( IsDesignTime() )
83   Возвращает SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("Web Browser", "Web Browser")) ]
91 Иначе
93   Записывает в WebBrowserWidget значение SNew(SWebBrowser) .InitialURL(InitialURL) .ShowControls(false) .SupportsTransparency(bSupportsTransparency) .OnUrlChanged(BIND_UOBJECT_DELEGATE(FOnTextChanged, HandleOnUrlChanged)) .OnBeforePopup(BIND_UOBJECT_DELEGATE(FOnBeforePopupDelegate, HandleOnBeforePopup)) .OnConsoleMessage(BIND_UOBJECT_DELEGATE(FOnConsoleMessageDelegate, HandleOnConsoleMessage))
101   Возвращает WebBrowserWidget.ToSharedRef()
```

<a id="sym-794011"></a>

## UWebBrowser::SynchronizeProperties

Plugins/Runtime/WebBrowserWidget/Source/WebBrowserWidget/Private/WebBrowser.cpp, строка 105 · function

```
void UWebBrowser::SynchronizeProperties()
```

AST · строки 105–113

```
107 Вызывает Super::SynchronizeProperties()
109 Если ( WebBrowserWidget.IsValid() )
```

<a id="sym-794012"></a>

## UWebBrowser::HandleOnUrlChanged

Plugins/Runtime/WebBrowserWidget/Source/WebBrowserWidget/Private/WebBrowser.cpp, строка 115 · function

```
void UWebBrowser::HandleOnUrlChanged(const FText & InText)
```

Передаёт управление OnUrlChanged.Broadcast с аргументами InText. Сам вызов записан как отдельная инструкция.

AST · строки 115–118

```
117 Вызывает OnUrlChanged.Broadcast(InText)
```

<a id="sym-794013"></a>

## UWebBrowser::HandleOnConsoleMessage

Plugins/Runtime/WebBrowserWidget/Source/WebBrowserWidget/Private/WebBrowser.cpp, строка 120 · function

```
void UWebBrowser::HandleOnConsoleMessage(const FString & Message,const FString & Source,int32 Line,EWebBrowserConsoleLogSeverity Severity)
```

Передаёт управление OnConsoleMessage.Broadcast с аргументами Message, Source, Line. Сам вызов записан как отдельная инструкция.

AST · строки 120–123

```
122 Вызывает OnConsoleMessage.Broadcast(Message, Source, Line)
```

<a id="sym-794014"></a>

## UWebBrowser::HandleOnBeforePopup

Plugins/Runtime/WebBrowserWidget/Source/WebBrowserWidget/Private/WebBrowser.cpp, строка 125 · function

```
bool UWebBrowser::HandleOnBeforePopup(FString URL,FString Frame)
```

AST · строки 125–150

```
127 Если (OnBeforePopup.IsBound())
129   Если (IsInGameThread())
131     Вызывает OnBeforePopup.Broadcast(URL, Frame)
133   Иначе
136     Объявляет — TWeakObjectPtr<UWebBrowser> WeakThis = this;
137     Вызывает FFunctionGraphTask::CreateAndDispatchWhenReady([WeakThis, URL, Frame]() { if (WeakThis.IsValid()) { WeakThis->HandleOnBeforePopup(URL, Frame); } }, TStatId(), nullptr, ENamedThreads::GameThread)
146   Возвращает true
149 Возвращает false
```

<a id="sym-794015"></a>

## UWebBrowser::HandleOnBeforePopup::__anon16e593b00102

Plugins/Runtime/WebBrowserWidget/Source/WebBrowserWidget/Private/WebBrowser.cpp, строка 138 · function

```
UWebBrowser::HandleOnBeforePopup::__anon16e593b00102()
```

Лямбда AST · строки 138–143

```
137 Захват лямбды — [WeakThis, URL, Frame]
139 Если (WeakThis.IsValid())
141   Вызывает WeakThis->HandleOnBeforePopup(URL, Frame)
```

<a id="sym-794016"></a>

## UWebBrowser::GetPaletteCategory

Plugins/Runtime/WebBrowserWidget/Source/WebBrowserWidget/Private/WebBrowser.cpp, строка 154 · function

```
const FText UWebBrowser::GetPaletteCategory()
```

Возвращает результат LOCTEXT с аргументами "Experimental", "Experimental". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 154–157

```
156 Возвращает LOCTEXT("Experimental", "Experimental")
```

<a id="sym-794017"></a>

## UWebBrowserAssetManager::UWebBrowserAssetManager

Plugins/Runtime/WebBrowserWidget/Source/WebBrowserWidget/Private/WebBrowserAssetManager.cpp, строка 13 · function

```
UWebBrowserAssetManager::UWebBrowserAssetManager(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–23

```
14 Инициализирует — : Super(ObjectInitializer) , DefaultMaterial(FSoftObjectPath(FString(TEXT("/Engine/WebBrowser/WebTexture_M.WebTexture_M")))), DefaultTranslucentMaterial(FSoftObjectPath(FString(TEXT("/Engine/WebBrowser/WebTexture_TM.WebTexture_TM"))))
18 Ветка препроцессора — #if WITH_EDITOR || PLATFORM_ANDROID || PLATFORM_IOS
20   Вызывает UWebBrowserTexture::StaticClass()
```

<a id="sym-794018"></a>

## UWebBrowserAssetManager::LoadDefaultMaterials

Plugins/Runtime/WebBrowserWidget/Source/WebBrowserWidget/Private/WebBrowserAssetManager.cpp, строка 25 · function

```
void UWebBrowserAssetManager::LoadDefaultMaterials()
```

AST · строки 25–29

```
27 Вызывает DefaultMaterial.LoadSynchronous()
28 Вызывает DefaultTranslucentMaterial.LoadSynchronous()
```

<a id="sym-794019"></a>

## UWebBrowserAssetManager::GetDefaultMaterial

Plugins/Runtime/WebBrowserWidget/Source/WebBrowserWidget/Private/WebBrowserAssetManager.cpp, строка 31 · function

```
UMaterial * UWebBrowserAssetManager::GetDefaultMaterial()
```

Возвращает результат DefaultMaterial.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает DefaultMaterial.Get()
```

<a id="sym-794020"></a>

## UWebBrowserAssetManager::GetDefaultTranslucentMaterial

Plugins/Runtime/WebBrowserWidget/Source/WebBrowserWidget/Private/WebBrowserAssetManager.cpp, строка 36 · function

```
UMaterial * UWebBrowserAssetManager::GetDefaultTranslucentMaterial()
```

Возвращает результат DefaultTranslucentMaterial.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–39

```
38 Возвращает DefaultTranslucentMaterial.Get()
```

<a id="sym-794021"></a>

## FWebBrowserWidgetModule::StartupModule

Plugins/Runtime/WebBrowserWidget/Source/WebBrowserWidget/Private/WebBrowserWidgetModule.cpp, строка 15 · function

```
void FWebBrowserWidgetModule::StartupModule()
```

Передаёт управление IWebBrowserModule::Get без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 15–18

```
17 Вызывает IWebBrowserModule::Get()
```

<a id="sym-794022"></a>

## FWebBrowserWidgetModule::ShutdownModule

Plugins/Runtime/WebBrowserWidget/Source/WebBrowserWidget/Private/WebBrowserWidgetModule.cpp, строка 20 · function

```
void FWebBrowserWidgetModule::ShutdownModule()
```

AST · строки 20–22

```
21 Пустое тело функции.
```

<a id="sym-794023"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/WebBrowserWidget/Source/WebBrowserWidget/Private/WebBrowserWidgetModule.cpp, строка 27 · prototype

```
IMPLEMENT_MODULE(FWebBrowserWidgetModule,WebBrowserWidget)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-794024"></a>

## UWebBrowser::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/WebBrowserWidget/Source/WebBrowserWidget/Public/WebBrowser.h, строка 20 · prototype

```
UWebBrowser::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnUrlChanged,const FText &,Text)
```

Явное объявление · строки 20–20

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnUrlChanged,const FText &,Text). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-794025"></a>

## UWebBrowser::DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Plugins/Runtime/WebBrowserWidget/Source/WebBrowserWidget/Public/WebBrowser.h, строка 21 · prototype

```
UWebBrowser::DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FOnBeforePopup,FString,URL,FString,Frame)
```

Явное объявление · строки 21–21

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnBeforePopup,FString,URL,FString,Frame). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-794026"></a>

## UWebBrowser::DECLARE_DYNAMIC_MULTICAST_DELEGATE_ThreeParams

Plugins/Runtime/WebBrowserWidget/Source/WebBrowserWidget/Public/WebBrowser.h, строка 22 · prototype

```
UWebBrowser::DECLARE_DYNAMIC_MULTICAST_DELEGATE_ThreeParams(FOnConsoleMessage,const FString &,Message,const FString &,Source,int32,Line)
```

Явное объявление · строки 22–22

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnConsoleMessage,const FString &,Message,const FString &,Source,int32,Line). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:71  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name))
```

<a id="sym-794027"></a>

## UWebBrowser::LoadURL

Plugins/Runtime/WebBrowserWidget/Source/WebBrowserWidget/Public/WebBrowser.h, строка 30 · prototype

```
void UWebBrowser::LoadURL(FString NewURL)
```

[Разбор связанной реализации](symbols-0795.md#sym-794004)

Комментарий исходника

```
Load the specified URL

@param NewURL New URL to load
```

<a id="sym-794028"></a>

## UWebBrowser::LoadString

Plugins/Runtime/WebBrowserWidget/Source/WebBrowserWidget/Public/WebBrowser.h, строка 39 · prototype

```
void UWebBrowser::LoadString(FString Contents,FString DummyURL)
```

[Разбор связанной реализации](symbols-0795.md#sym-794005)

Комментарий исходника

```
Load a string as data to create a web page

@param Contents String to load
@param DummyURL Dummy URL for the page
```

<a id="sym-794029"></a>

## UWebBrowser::ExecuteJavascript

Plugins/Runtime/WebBrowserWidget/Source/WebBrowserWidget/Public/WebBrowser.h, строка 47 · prototype

```
void UWebBrowser::ExecuteJavascript(const FString & ScriptText)
```

[Разбор связанной реализации](symbols-0795.md#sym-794006)

Комментарий исходника

```
Executes a JavaScript string in the context of the web page

@param ScriptText JavaScript string to execute
```

<a id="sym-794030"></a>

## UWebBrowser::GetTitleText

Plugins/Runtime/WebBrowserWidget/Source/WebBrowserWidget/Public/WebBrowser.h, строка 53 · prototype

```
FText UWebBrowser::GetTitleText() const
```

[Разбор связанной реализации](symbols-0795.md#sym-794007)

Комментарий исходника

```
Get the current title of the web page
```

<a id="sym-794031"></a>

## UWebBrowser::GetUrl

Plugins/Runtime/WebBrowserWidget/Source/WebBrowserWidget/Public/WebBrowser.h, строка 61 · prototype

```
FString UWebBrowser::GetUrl() const
```

[Разбор связанной реализации](symbols-0795.md#sym-794008)

Комментарий исходника

```
Gets the currently loaded URL.

@return The URL, or empty string if no document is loaded.
```

<a id="sym-794032"></a>

## UWebBrowser::SynchronizeProperties

Plugins/Runtime/WebBrowserWidget/Source/WebBrowserWidget/Public/WebBrowser.h, строка 78 · prototype

```
void UWebBrowser::SynchronizeProperties()
```

[Разбор связанной реализации](symbols-0795.md#sym-794011)

Комментарий исходника

```
~ Begin UWidget interface
```

<a id="sym-794033"></a>

## UWebBrowser::ReleaseSlateResources

Plugins/Runtime/WebBrowserWidget/Source/WebBrowserWidget/Public/WebBrowser.h, строка 81 · prototype

```
void UWebBrowser::ReleaseSlateResources(bool bReleaseChildren)
```

[Разбор связанной реализации](symbols-0795.md#sym-794009)

<a id="sym-794034"></a>

## UWebBrowser::GetPaletteCategory

Plugins/Runtime/WebBrowserWidget/Source/WebBrowserWidget/Public/WebBrowser.h, строка 84 · prototype

```
const FText UWebBrowser::GetPaletteCategory()
```

[Разбор связанной реализации](symbols-0795.md#sym-794016)

<a id="sym-794035"></a>

## UWebBrowser::RebuildWidget

Plugins/Runtime/WebBrowserWidget/Source/WebBrowserWidget/Public/WebBrowser.h, строка 104 · prototype

```
TSharedRef<SWidget> UWebBrowser::RebuildWidget()
```

[Разбор связанной реализации](symbols-0795.md#sym-794010)

Комментарий исходника

```
UWidget interface
```

<a id="sym-794036"></a>

## UWebBrowser::HandleOnConsoleMessage

Plugins/Runtime/WebBrowserWidget/Source/WebBrowserWidget/Public/WebBrowser.h, строка 107 · prototype

```
void UWebBrowser::HandleOnConsoleMessage(const FString & Message,const FString & Source,int32 Line,EWebBrowserConsoleLogSeverity Severity)
```

[Разбор связанной реализации](symbols-0795.md#sym-794013)

<a id="sym-794037"></a>

## UWebBrowser::HandleOnUrlChanged

Plugins/Runtime/WebBrowserWidget/Source/WebBrowserWidget/Public/WebBrowser.h, строка 108 · prototype

```
void UWebBrowser::HandleOnUrlChanged(const FText & Text)
```

[Разбор связанной реализации](symbols-0795.md#sym-794012)

<a id="sym-794038"></a>

## UWebBrowser::HandleOnBeforePopup

Plugins/Runtime/WebBrowserWidget/Source/WebBrowserWidget/Public/WebBrowser.h, строка 109 · prototype

```
bool UWebBrowser::HandleOnBeforePopup(FString URL,FString Frame)
```

[Разбор связанной реализации](symbols-0795.md#sym-794014)

<a id="sym-794039"></a>

## UWebBrowserAssetManager::LoadDefaultMaterials

Plugins/Runtime/WebBrowserWidget/Source/WebBrowserWidget/Public/WebBrowserAssetManager.h, строка 21 · prototype

```
void UWebBrowserAssetManager::LoadDefaultMaterials()
```

[Разбор связанной реализации](symbols-0795.md#sym-794018)

<a id="sym-794040"></a>

## UWebBrowserAssetManager::GetDefaultMaterial

Plugins/Runtime/WebBrowserWidget/Source/WebBrowserWidget/Public/WebBrowserAssetManager.h, строка 24 · prototype

```
UMaterial * UWebBrowserAssetManager::GetDefaultMaterial()
```

[Разбор связанной реализации](symbols-0795.md#sym-794019)

<a id="sym-794041"></a>

## UWebBrowserAssetManager::GetDefaultTranslucentMaterial

Plugins/Runtime/WebBrowserWidget/Source/WebBrowserWidget/Public/WebBrowserAssetManager.h, строка 26 · prototype

```
UMaterial * UWebBrowserAssetManager::GetDefaultTranslucentMaterial()
```

[Разбор связанной реализации](symbols-0795.md#sym-794020)

<a id="sym-794042"></a>

## IWebBrowserWidgetModule::Get

Plugins/Runtime/WebBrowserWidget/Source/WebBrowserWidget/Public/WebBrowserWidgetModule.h, строка 22 · function

```
IWebBrowserWidgetModule & IWebBrowserWidgetModule::Get()
```

Границы Ctags · строки 22–25

```
24 Возвращает FModuleManager::LoadModuleChecked<IWebBrowserWidgetModule>( "WebBrowserWidget" )
```

<a id="sym-794043"></a>

## IWebBrowserWidgetModule::IsAvailable

Plugins/Runtime/WebBrowserWidget/Source/WebBrowserWidget/Public/WebBrowserWidgetModule.h, строка 32 · function

```
bool IWebBrowserWidgetModule::IsAvailable()
```

AST · строки 32–35

```
34 Возвращает FModuleManager::Get().IsModuleLoaded( "WebBrowserWidget" )
```

<a id="sym-794044"></a>

## FWebMAudioBackendNull::InitializePlatform

Plugins/Runtime/WebMMoviePlayer/Source/WebMMoviePlayer/Private/Audio/Null/WebMAudioBackend.h, строка 19 · function

```
bool FWebMAudioBackendNull::InitializePlatform()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 19–19

```
19 Возвращает true
```

<a id="sym-794045"></a>

## FWebMAudioBackendNull::ShutdownPlatform

Plugins/Runtime/WebMMoviePlayer/Source/WebMMoviePlayer/Private/Audio/Null/WebMAudioBackend.h, строка 20 · function

```
void FWebMAudioBackendNull::ShutdownPlatform()
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-794046"></a>

## FWebMAudioBackendNull::StartStreaming

Plugins/Runtime/WebMMoviePlayer/Source/WebMMoviePlayer/Private/Audio/Null/WebMAudioBackend.h, строка 21 · function

```
bool FWebMAudioBackendNull::StartStreaming(int32 SampleRate,int32 NumOfChannels,EStreamState StreamState)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 21–21

```
21 Возвращает true
```

<a id="sym-794047"></a>

## FWebMAudioBackendNull::StopStreaming

Plugins/Runtime/WebMMoviePlayer/Source/WebMMoviePlayer/Private/Audio/Null/WebMAudioBackend.h, строка 22 · function

```
void FWebMAudioBackendNull::StopStreaming()
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-794048"></a>

## FWebMAudioBackendNull::SendAudio

Plugins/Runtime/WebMMoviePlayer/Source/WebMMoviePlayer/Private/Audio/Null/WebMAudioBackend.h, строка 23 · function

```
bool FWebMAudioBackendNull::SendAudio(const FTimespan & Timespan,const uint8 * Buffer,size_t BufferSize)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 23–23

```
23 Возвращает true
```

<a id="sym-794049"></a>

## FWebMAudioBackendNull::Pause

Plugins/Runtime/WebMMoviePlayer/Source/WebMMoviePlayer/Private/Audio/Null/WebMAudioBackend.h, строка 25 · function

```
void FWebMAudioBackendNull::Pause(bool bPause)
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-794050"></a>

## FWebMAudioBackendNull::IsPaused

Plugins/Runtime/WebMMoviePlayer/Source/WebMMoviePlayer/Private/Audio/Null/WebMAudioBackend.h, строка 26 · function

```
bool FWebMAudioBackendNull::IsPaused() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 26–26

```
26 Возвращает false
```

<a id="sym-794051"></a>

## FWebMAudioBackendNull::Tick

Plugins/Runtime/WebMMoviePlayer/Source/WebMMoviePlayer/Private/Audio/Null/WebMAudioBackend.h, строка 27 · function

```
void FWebMAudioBackendNull::Tick(float DeltaTime)
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-794052"></a>

## FWebMAudioBackendSDL::FWebMAudioBackendSDL

Plugins/Runtime/WebMMoviePlayer/Source/WebMMoviePlayer/Private/Audio/Unix/WebMAudioBackend.h, строка 25 · prototype

```
FWebMAudioBackendSDL::FWebMAudioBackendSDL()
```

[Разбор связанной реализации](symbols-0795.md#sym-794063)

<a id="sym-794053"></a>

## FWebMAudioBackendSDL::~FWebMAudioBackendSDL

Plugins/Runtime/WebMMoviePlayer/Source/WebMMoviePlayer/Private/Audio/Unix/WebMAudioBackend.h, строка 26 · prototype

```
FWebMAudioBackendSDL::~FWebMAudioBackendSDL()
```

[Разбор связанной реализации](symbols-0795.md#sym-794064)

<a id="sym-794054"></a>

## FWebMAudioBackendSDL::InitializePlatform

Plugins/Runtime/WebMMoviePlayer/Source/WebMMoviePlayer/Private/Audio/Unix/WebMAudioBackend.h, строка 29 · prototype

```
bool FWebMAudioBackendSDL::InitializePlatform()
```

[Разбор связанной реализации](symbols-0795.md#sym-794065)

Комментарий исходника

```
~ IWebMAudioBackend interface
```

<a id="sym-794055"></a>

## FWebMAudioBackendSDL::ShutdownPlatform

Plugins/Runtime/WebMMoviePlayer/Source/WebMMoviePlayer/Private/Audio/Unix/WebMAudioBackend.h, строка 30 · prototype

```
void FWebMAudioBackendSDL::ShutdownPlatform()
```

[Разбор связанной реализации](symbols-0795.md#sym-794066)

<a id="sym-794056"></a>

## FWebMAudioBackendSDL::StartStreaming

Plugins/Runtime/WebMMoviePlayer/Source/WebMMoviePlayer/Private/Audio/Unix/WebMAudioBackend.h, строка 31 · prototype

```
bool FWebMAudioBackendSDL::StartStreaming(int32 SampleRate,int32 NumOfChannels,EStreamState StreamState)
```

[Разбор связанной реализации](symbols-0795.md#sym-794067)

<a id="sym-794057"></a>

## FWebMAudioBackendSDL::StopStreaming

Plugins/Runtime/WebMMoviePlayer/Source/WebMMoviePlayer/Private/Audio/Unix/WebMAudioBackend.h, строка 32 · prototype

```
void FWebMAudioBackendSDL::StopStreaming()
```

[Разбор связанной реализации](symbols-0795.md#sym-794068)

<a id="sym-794058"></a>

## FWebMAudioBackendSDL::SendAudio

Plugins/Runtime/WebMMoviePlayer/Source/WebMMoviePlayer/Private/Audio/Unix/WebMAudioBackend.h, строка 33 · prototype

```
bool FWebMAudioBackendSDL::SendAudio(const FTimespan & Timespan,const uint8 * Buffer,size_t BufferSize)
```

[Разбор связанной реализации](symbols-0795.md#sym-794069)

<a id="sym-794059"></a>

## FWebMAudioBackendSDL::Pause

Plugins/Runtime/WebMMoviePlayer/Source/WebMMoviePlayer/Private/Audio/Unix/WebMAudioBackend.h, строка 35 · prototype

```
void FWebMAudioBackendSDL::Pause(bool bPause)
```

[Разбор связанной реализации](symbols-0795.md#sym-794070)

<a id="sym-794060"></a>

## FWebMAudioBackendSDL::IsPaused

Plugins/Runtime/WebMMoviePlayer/Source/WebMMoviePlayer/Private/Audio/Unix/WebMAudioBackend.h, строка 36 · prototype

```
bool FWebMAudioBackendSDL::IsPaused() const
```

[Разбор связанной реализации](symbols-0795.md#sym-794071)

<a id="sym-794061"></a>

## FWebMAudioBackendSDL::Tick

Plugins/Runtime/WebMMoviePlayer/Source/WebMMoviePlayer/Private/Audio/Unix/WebMAudioBackend.h, строка 37 · prototype

```
void FWebMAudioBackendSDL::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0795.md#sym-794072)

<a id="sym-794062"></a>

## FWebMAudioBackendSDL::GetDefaultDeviceName

Plugins/Runtime/WebMMoviePlayer/Source/WebMMoviePlayer/Private/Audio/Unix/WebMAudioBackend.h, строка 38 · prototype

```
FString FWebMAudioBackendSDL::GetDefaultDeviceName()
```

[Разбор связанной реализации](symbols-0795.md#sym-794073)

<a id="sym-794063"></a>

## FWebMAudioBackendSDL::FWebMAudioBackendSDL

Plugins/Runtime/WebMMoviePlayer/Source/WebMMoviePlayer/Private/Audio/Unix/WebMAudioBackendSDL.cpp, строка 7 · function

```
FWebMAudioBackendSDL::FWebMAudioBackendSDL()
```

AST · строки 7–12

```
8 Инициализирует — : AudioStream(nullptr) , bSDLInitialized(false) , bPaused(false)
11 Пустое тело функции.
```

<a id="sym-794064"></a>

## FWebMAudioBackendSDL::~FWebMAudioBackendSDL

Plugins/Runtime/WebMMoviePlayer/Source/WebMMoviePlayer/Private/Audio/Unix/WebMAudioBackendSDL.cpp, строка 14 · function

```
FWebMAudioBackendSDL::~FWebMAudioBackendSDL()
```

Передаёт управление ShutdownPlatform без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 14–17

```
16 Вызывает ShutdownPlatform()
```

<a id="sym-794065"></a>

## FWebMAudioBackendSDL::InitializePlatform

Plugins/Runtime/WebMMoviePlayer/Source/WebMMoviePlayer/Private/Audio/Unix/WebMAudioBackendSDL.cpp, строка 19 · function

```
bool FWebMAudioBackendSDL::InitializePlatform()
```

AST · строки 19–33

```
21 Объявляет — int32 Result = SDL_InitSubSystem(SDL_INIT_AUDIO);
22 Если (Result < 0)
24   Вызывает UE_LOGF(LogWebMMoviePlayer, Error, "SDL_InitSubSystem create failed: %d", Result)
25   Записывает в bSDLInitialized значение false
26   Возвращает false
28 Иначе
30   Записывает в bSDLInitialized значение true
31   Возвращает true
```

<a id="sym-794066"></a>

## FWebMAudioBackendSDL::ShutdownPlatform

Plugins/Runtime/WebMMoviePlayer/Source/WebMMoviePlayer/Private/Audio/Unix/WebMAudioBackendSDL.cpp, строка 35 · function

```
void FWebMAudioBackendSDL::ShutdownPlatform()
```

AST · строки 35–45

```
37 Вызывает StopStreaming()
39 Если (bSDLInitialized)
42   Вызывает SDL_QuitSubSystem(SDL_INIT_AUDIO)
43   Записывает в bSDLInitialized значение false
```

<a id="sym-794067"></a>

## FWebMAudioBackendSDL::StartStreaming

Plugins/Runtime/WebMMoviePlayer/Source/WebMMoviePlayer/Private/Audio/Unix/WebMAudioBackendSDL.cpp, строка 47 · function

```
bool FWebMAudioBackendSDL::StartStreaming(int32 SampleRate,int32 NumOfChannels,EStreamState StreamState)
```

AST · строки 47–67

```
49 Если (!bSDLInitialized)
51   Возвращает false
54 Объявляет — SDL_AudioSpec AudioSpec = {SDL_AUDIO_S16LE, NumOfChannels, SampleRate };
56 Записывает в AudioStream значение SDL_OpenAudioDeviceStream(SDL_AUDIO_DEVICE_DEFAULT_PLAYBACK, &AudioSpec, nullptr, nullptr)
58 Если (!AudioStream)
60   Вызывает UE_LOGF(LogWebMMoviePlayer, Error, "SDL_OpenAudioDevice failed")
61   Возвращает false
63 Иначе
65   Возвращает true
```

<a id="sym-794068"></a>

## FWebMAudioBackendSDL::StopStreaming

Plugins/Runtime/WebMMoviePlayer/Source/WebMMoviePlayer/Private/Audio/Unix/WebMAudioBackendSDL.cpp, строка 69 · function

```
void FWebMAudioBackendSDL::StopStreaming()
```

AST · строки 69–76

```
71 Если (AudioStream)
73   Вызывает SDL_CloseAudioDevice(SDL_GetAudioStreamDevice(AudioStream))
74   Записывает в AudioStream значение nullptr
```

<a id="sym-794069"></a>

## FWebMAudioBackendSDL::SendAudio

Plugins/Runtime/WebMMoviePlayer/Source/WebMMoviePlayer/Private/Audio/Unix/WebMAudioBackendSDL.cpp, строка 78 · function

```
bool FWebMAudioBackendSDL::SendAudio(const FTimespan & Timespan,const uint8 * Buffer,size_t BufferSize)
```

AST · строки 78–95

```
81 Объявляет — int32 Result = SDL_PutAudioStreamData(AudioStream, Buffer, BufferSize);
82 Если (Result < 0)
84   Вызывает UE_LOGF(LogWebMMoviePlayer, Error, "SDL_QueueAudio failed: %d", Result)
85   Возвращает false
87 Иначе
89   Если (!bPaused)
91     Вызывает SDL_ResumeAudioDevice(SDL_GetAudioStreamDevice(AudioStream))
93   Возвращает true
```

<a id="sym-794070"></a>

## FWebMAudioBackendSDL::Pause

Plugins/Runtime/WebMMoviePlayer/Source/WebMMoviePlayer/Private/Audio/Unix/WebMAudioBackendSDL.cpp, строка 97 · function

```
void FWebMAudioBackendSDL::Pause(bool bPause)
```

AST · строки 97–104

```
99 Записывает в bPaused значение bPause
100 Если (bPause)
101   Вызывает SDL_PauseAudioDevice(SDL_GetAudioStreamDevice(AudioStream))
102 Иначе
103   Вызывает SDL_ResumeAudioDevice(SDL_GetAudioStreamDevice(AudioStream))
```

<a id="sym-794071"></a>

## FWebMAudioBackendSDL::IsPaused

Plugins/Runtime/WebMMoviePlayer/Source/WebMMoviePlayer/Private/Audio/Unix/WebMAudioBackendSDL.cpp, строка 106 · function

```
bool FWebMAudioBackendSDL::IsPaused() const
```

AST · строки 106–109

```
108 Возвращает bPaused
```

<a id="sym-794072"></a>

## FWebMAudioBackendSDL::Tick

Plugins/Runtime/WebMMoviePlayer/Source/WebMMoviePlayer/Private/Audio/Unix/WebMAudioBackendSDL.cpp, строка 111 · function

```
void FWebMAudioBackendSDL::Tick(float DeltaTime)
```

AST · строки 111–113

```
112 Пустое тело функции.
```

<a id="sym-794073"></a>

## FWebMAudioBackendSDL::GetDefaultDeviceName

Plugins/Runtime/WebMMoviePlayer/Source/WebMMoviePlayer/Private/Audio/Unix/WebMAudioBackendSDL.cpp, строка 115 · function

```
FString FWebMAudioBackendSDL::GetDefaultDeviceName()
```

AST · строки 115–118

```
117 Возвращает {}
```

<a id="sym-794074"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/WebMMoviePlayer/Source/WebMMoviePlayer/Private/WebMMovieCommon.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogWebMMoviePlayer,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-794075"></a>

## FWebMMoviePlayerModule::StartupModule

Plugins/Runtime/WebMMoviePlayer/Source/WebMMoviePlayer/Private/WebMMoviePlayer.cpp, строка 20 · function

```
void FWebMMoviePlayerModule::StartupModule()
```

AST · строки 20–27

```
22 Ветка препроцессора — #if WITH_WEBM_STARTUP_MOVIES
23   Объявляет — FWebMMovieStreamer *Streamer = new FWebMMovieStreamer;
24   Записывает в WebMMovieStreamer значение MakeShareable(Streamer)
25   Вызывает GetMoviePlayer()->RegisterMovieStreamer(WebMMovieStreamer)
```

<a id="sym-794076"></a>

## FWebMMoviePlayerModule::ShutdownModule

Plugins/Runtime/WebMMoviePlayer/Source/WebMMoviePlayer/Private/WebMMoviePlayer.cpp, строка 29 · function

```
void FWebMMoviePlayerModule::ShutdownModule()
```

AST · строки 29–34

```
31 Ветка препроцессора — #if WITH_WEBM_STARTUP_MOVIES
32   Вызывает WebMMovieStreamer.Reset()
```

<a id="sym-794077"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/WebMMoviePlayer/Source/WebMMoviePlayer/Private/WebMMovieStreamer.cpp, строка 17 · prototype

```
DEFINE_LOG_CATEGORY(LogWebMMoviePlayer)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-794078"></a>

## FWebMMovieStreamer::FWebMMovieStreamer

Plugins/Runtime/WebMMoviePlayer/Source/WebMMoviePlayer/Private/WebMMovieStreamer.cpp, строка 20 · function

```
FWebMMovieStreamer::FWebMMovieStreamer()
```

AST · строки 20–29

```
21 Инициализирует — : AudioBackend(MakeUnique<FWebMAudioBackend>()) , Viewport(MakeShareable(new FMovieViewport())) , VideoFramesCurrentlyProcessing(0) , StartTime(0) , bPlaying(false) , bPaused(false) , TicksLeftToWaitPostCompletion(0)
28 Пустое тело функции.
```

<a id="sym-794079"></a>

## FWebMMovieStreamer::~FWebMMovieStreamer

Plugins/Runtime/WebMMoviePlayer/Source/WebMMoviePlayer/Private/WebMMovieStreamer.cpp, строка 31 · function

```
FWebMMovieStreamer::~FWebMMovieStreamer()
```

Передаёт управление Cleanup без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 31–34

```
33 Вызывает Cleanup()
```

<a id="sym-794080"></a>

## FWebMMovieStreamer::Cleanup

Plugins/Runtime/WebMMoviePlayer/Source/WebMMoviePlayer/Private/WebMMovieStreamer.cpp, строка 36 · function

```
void FWebMMovieStreamer::Cleanup()
```

AST · строки 36–58

```
38 Записывает в bPlaying значение false
39 Записывает в bPaused значение false
40 Записывает в VideoFramesCurrentlyProcessing значение 0
41 Записывает в TicksLeftToWaitPostCompletion значение 0
44 Если (ResumeHandle.IsValid())
46   Вызывает FCoreDelegates::ApplicationHasEnteredForegroundDelegate.Remove(ResumeHandle)
47   Вызывает ResumeHandle.Reset()
50 Если (PauseHandle.IsValid())
52   Вызывает FCoreDelegates::ApplicationWillEnterBackgroundDelegate.Remove(PauseHandle)
53   Вызывает PauseHandle.Reset()
56 Вызывает ReleaseAcquiredResources()
57 Вызывает AudioBackend->ShutdownPlatform()
```

<a id="sym-794081"></a>

## FWebMMovieStreamer::GetTexture

Plugins/Runtime/WebMMoviePlayer/Source/WebMMoviePlayer/Private/WebMMovieStreamer.cpp, строка 60 · function

```
FTextureRHIRef FWebMMovieStreamer::GetTexture()
```

AST · строки 60–63

```
62 Возвращает SlateVideoTexture.IsValid() ? SlateVideoTexture->GetRHIRef() : nullptr
```

<a id="sym-794082"></a>

## FWebMMovieStreamer::Init

Plugins/Runtime/WebMMoviePlayer/Source/WebMMoviePlayer/Private/WebMMovieStreamer.cpp, строка 65 · function

```
bool FWebMMovieStreamer::Init(const TArray<FString> & InMoviePaths,TEnumAsByte<EMoviePlaybackType> InPlaybackType)
```

AST · строки 65–86

```
69 Вызывает AudioBackend->InitializePlatform()
72 Вызывает MovieQueue.Append(InMoviePaths)
75 Если (!ResumeHandle.IsValid())
77   Записывает в ResumeHandle значение FCoreDelegates::ApplicationHasEnteredForegroundDelegate.AddRaw(this, &FWebMMovieStreamer::HandleApplicationHasEnteredForeground)
79 Если (!PauseHandle.IsValid())
81   Записывает в PauseHandle значение FCoreDelegates::ApplicationWillEnterBackgroundDelegate.AddRaw(this, &FWebMMovieStreamer::HandleApplicationWillEnterBackground)
85 Возвращает StartNextMovie()
```

<a id="sym-794083"></a>

## FWebMMovieStreamer::StartNextMovie

Plugins/Runtime/WebMMoviePlayer/Source/WebMMoviePlayer/Private/WebMMovieStreamer.cpp, строка 88 · function

```
bool FWebMMovieStreamer::StartNextMovie()
```

AST · строки 88–147

```
90 Вызывает checkf(!bPaused, TEXT("Should not start next movie when paused!"))
92 Если (MovieQueue.Num() > 0)
94   Вызывает ReleaseAcquiredResources()
96   Записывает в MovieName значение MovieQueue[0]
98   Вызывает MovieQueue.RemoveAt(0)
100   Объявляет — FString MoviePath = FPaths::ProjectContentDir() + TEXT("Movies/") + MovieName + TEXT(".webm");
102   Если (FPaths::FileExists(MoviePath))
104     Вызывает Container.Reset(new FWebMContainer())
106   Иначе
108     Вызывает UE_LOGF(LogWebMMoviePlayer, Error, "Movie '%ls' not found.", *MoviePath)
110     Записывает в MovieName значение FString()
111     Возвращает false
114   Вызывает UE_LOGF(LogWebMMoviePlayer, Log, "Starting '%ls'", *MoviePath)
116   Если (!Container->Open(MoviePath))
118     Записывает в MovieName значение FString()
119     Возвращает false
122   Записывает в Samples значение MakeShareable(new FMediaSamples())
123   Вызывает AudioDecoder.Reset(new FWebMAudioDecoder(*this))
124   Вызывает VideoDecoder.Reset(new FWebMVideoDecoder(*this))
126   Объявляет — FWebMAudioTrackInfo DefaultAudioTrack = Container->GetCurrentAudioTrackInfo();
127   Вызывает check(DefaultAudioTrack.bIsValid)
129   Объявляет — FWebMVideoTrackInfo DefaultVideoTrack = Container->GetCurrentVideoTrackInfo();
130   Вызывает check(DefaultVideoTrack.bIsValid)
132   Вызывает AudioDecoder->Initialize(DefaultAudioTrack.CodecName, DefaultAudioTrack.SampleRate, DefaultAudioTrack.NumOfChannels, DefaultAudioTrack.CodecPrivateData, DefaultAudioTrack.CodecPrivateDataSize)
133   Вызывает VideoDecoder->Initialize(DefaultVideoTrack.CodecName)
135   Вызывает AudioBackend->StartStreaming(DefaultAudioTrack.SampleRate, DefaultAudioTrack.NumOfChannels, FWebMAudioBackend::EStreamState::NewMovie)
137   Записывает в StartTime значение FPlatformTime::Seconds()
138   Записывает в bPlaying значение true
140   Возвращает true
142 Иначе
144   Вызывает UE_LOGF(LogWebMMoviePlayer, Log, "No Movie to start.")
145   Возвращает false
```

<a id="sym-794084"></a>

## FWebMMovieStreamer::GetMovieName

Plugins/Runtime/WebMMoviePlayer/Source/WebMMoviePlayer/Private/WebMMovieStreamer.cpp, строка 149 · function

```
FString FWebMMovieStreamer::GetMovieName()
```

AST · строки 149–152

```
151 Возвращает MovieName
```

<a id="sym-794085"></a>

## FWebMMovieStreamer::IsLastMovieInPlaylist

Plugins/Runtime/WebMMoviePlayer/Source/WebMMoviePlayer/Private/WebMMovieStreamer.cpp, строка 154 · function

```
bool FWebMMovieStreamer::IsLastMovieInPlaylist()
```

AST · строки 154–157

```
156 Возвращает MovieQueue.Num() == 0
```

<a id="sym-794086"></a>

## FWebMMovieStreamer::Tick

Plugins/Runtime/WebMMoviePlayer/Source/WebMMoviePlayer/Private/WebMMovieStreamer.cpp, строка 159 · function

```
bool FWebMMovieStreamer::Tick(FRHICommandListBase & RHICmdList,float InDeltaTime)
```

AST · строки 159–201

```
161 Вызывает AudioBackend->Tick(InDeltaTime)
163 Если (LIKELY(bPlaying && !bPaused))
165   Если (TicksLeftToWaitPostCompletion)
167     Если (--TicksLeftToWaitPostCompletion <= 0)
169       Записывает в TicksLeftToWaitPostCompletion значение 0
170       Возвращает !StartNextMovie()
173     Возвращает false
176   Объявляет — bool bHaveThingsToDo = false;
178   Обновляет bHaveThingsToDo операцией |= с DisplayFrames(InDeltaTime)
179   Обновляет bHaveThingsToDo операцией |= с SendAudio(InDeltaTime)
181   Обновляет bHaveThingsToDo операцией |= с ReadMoreFrames()
183   Если (!bHaveThingsToDo)
186     Записывает в TicksLeftToWaitPostCompletion значение 1
187     Вызывает Viewport->SetTexture(nullptr)
189   Возвращает false
191 Иначе
191   Если (bPaused)
194     Возвращает false
196   Иначе
199     Возвращает true
```

<a id="sym-794087"></a>

## FWebMMovieStreamer::GetViewportInterface

Plugins/Runtime/WebMMoviePlayer/Source/WebMMoviePlayer/Private/WebMMovieStreamer.cpp, строка 203 · function

```
TSharedPtr<class ISlateViewport> FWebMMovieStreamer::GetViewportInterface()
```

AST · строки 203–206

```
205 Возвращает Viewport
```

<a id="sym-794088"></a>

## FWebMMovieStreamer::GetAspectRatio

Plugins/Runtime/WebMMoviePlayer/Source/WebMMoviePlayer/Private/WebMMovieStreamer.cpp, строка 208 · function

```
float FWebMMovieStreamer::GetAspectRatio() const
```

AST · строки 208–211

```
210 Возвращает static_cast<float>(Viewport->GetSize().X) / static_cast<float>(Viewport->GetSize().Y)
```

<a id="sym-794089"></a>

## FWebMMovieStreamer::ForceCompletion

Plugins/Runtime/WebMMoviePlayer/Source/WebMMoviePlayer/Private/WebMMovieStreamer.cpp, строка 213 · function

```
void FWebMMovieStreamer::ForceCompletion()
```

AST · строки 213–221

```
215 Если (bPlaying)
217   Записывает в bPlaying значение false
220 Вызывает MovieQueue.Empty()
```

<a id="sym-794090"></a>

## FWebMMovieStreamer::ReleaseAcquiredResources

Plugins/Runtime/WebMMoviePlayer/Source/WebMMoviePlayer/Private/WebMMovieStreamer.cpp, строка 223 · function

```
void FWebMMovieStreamer::ReleaseAcquiredResources()
```

AST · строки 223–234

```
225 Вызывает VideoDecoder.Reset()
226 Вызывает AudioDecoder.Reset()
227 Вызывает Samples.Reset()
228 Вызывает Container.Reset()
230 Вызывает SlateVideoTexture.Reset()
231 Вызывает Viewport->SetTexture(nullptr)
233 Вызывает AudioBackend->StopStreaming()
```

<a id="sym-794091"></a>

## FWebMMovieStreamer::DisplayFrames

Plugins/Runtime/WebMMoviePlayer/Source/WebMMoviePlayer/Private/WebMMovieStreamer.cpp, строка 236 · function

```
bool FWebMMovieStreamer::DisplayFrames(float InDeltaTime)
```

AST · строки 236–267

```
238 Если (!SlateVideoTexture.IsValid())
240   Записывает в SlateVideoTexture значение MakeShareable(new FSlateTexture2DRHIRef(nullptr, 0, 0))
243 Объявляет — double CurrentTime = FPlatformTime::Seconds();
244 Объявляет — double MovieTime = CurrentTime - StartTime;
246 Объявляет — TSharedPtr<IMediaTextureSample, ESPMode::ThreadSafe> VideoSample;
247 Объявляет — TRange<FTimespan> TimeRange(FTimespan::Zero(), FTimespan::FromSeconds(MovieTime));
248 Объявляет — bool bFoundSample = Samples->FetchVideo(TimeRange, VideoSample);
250 Если (bFoundSample && VideoSample)
252   Операция — VideoFramesCurrentlyProcessing--
254   Объявляет — FWebMMediaTextureSample* WebMSample = StaticCast<FWebMMediaTextureSample*>(VideoSample.Get());
256   Если (SlateVideoTexture->IsValid())
258     Вызывает SlateVideoTexture->ReleaseRHI()
261   Вызывает SlateVideoTexture->SetRHIRef(WebMSample->GetTextureRef(), WebMSample->GetDim().X, WebMSample->GetDim().Y)
263   Вызывает Viewport->SetTexture(SlateVideoTexture)
266 Возвращает Samples->NumVideoSamples() > 0 || VideoDecoder->IsBusy()
```

<a id="sym-794092"></a>

## FWebMMovieStreamer::SendAudio

Plugins/Runtime/WebMMoviePlayer/Source/WebMMoviePlayer/Private/WebMMovieStreamer.cpp, строка 269 · function

```
bool FWebMMovieStreamer::SendAudio(float InDeltaTime)
```

AST · строки 269–286

```
273 Объявляет — TSharedPtr<IMediaAudioSample, ESPMode::ThreadSafe> AudioSample;
274 Объявляет — TRange<FTimespan> TimeRange(FTimespan::Zero(), FTimespan::MaxValue());
275 Объявляет — bool bFoundSample = Samples->FetchAudio(TimeRange, AudioSample);
277 Цикл с условием — while (bFoundSample && AudioSample)
279   Объявляет — FWebMMediaAudioSample* WebMSample = StaticCast<FWebMMediaAudioSample*>(AudioSample.Get());
280   Вызывает AudioBackend->SendAudio(WebMSample->GetTime().Time, WebMSample->GetDataBuffer().GetData(), WebMSample->GetDataBuffer().Num())
282   Записывает в bFoundSample значение Samples->FetchAudio(TimeRange, AudioSample)
285 Возвращает Samples->NumAudioSamples() > 0 || AudioDecoder->IsBusy()
```

<a id="sym-794093"></a>

## FWebMMovieStreamer::ReadMoreFrames

Plugins/Runtime/WebMMoviePlayer/Source/WebMMoviePlayer/Private/WebMMovieStreamer.cpp, строка 288 · function

```
bool FWebMMovieStreamer::ReadMoreFrames()
```

AST · строки 288–316

```
290 Объявляет — FTimespan ReadBufferLength = FTimespan::FromSeconds(1.0 / 30.0);
292 Объявляет — TArray<TSharedPtr<FWebMFrame, ESPMode::ThreadSafe>> AudioFrames;
293 Объявляет — TArray<TSharedPtr<FWebMFrame, ESPMode::ThreadSafe>> VideoFrames;
295 Вызывает Container->ReadFrames(ReadBufferLength, AudioFrames, VideoFrames)
297 Вызывает VideoFramesToDecodeLater.Enqueue(VideoFrames)
300 Цикл с условием — while (!VideoFramesToDecodeLater.IsEmpty() && VideoFramesCurrentlyProcessing < 5)
302   Если (VideoFramesToDecodeLater.Dequeue(VideoFrames))
304     Обновляет VideoFramesCurrentlyProcessing операцией += с VideoFrames.Num()
305     Вызывает VideoDecoder->DecodeVideoFramesAsync(VideoFrames)
310 Если (AudioFrames.Num() > 0)
312   Вызывает AudioDecoder->DecodeAudioFramesAsync(AudioFrames)
315 Возвращает VideoFrames.Num() > 0 || AudioFrames.Num() > 0
```

<a id="sym-794094"></a>

## FWebMMovieStreamer::AddVideoSampleFromDecodingThread

Plugins/Runtime/WebMMoviePlayer/Source/WebMMoviePlayer/Private/WebMMovieStreamer.cpp, строка 318 · function

```
void FWebMMovieStreamer::AddVideoSampleFromDecodingThread(TSharedRef<FWebMMediaTextureSample,ESPMode::ThreadSafe> Sample)
```

Передаёт управление Samples->AddVideo с аргументами Sample. Сам вызов записан как отдельная инструкция.

AST · строки 318–321

```
320 Вызывает Samples->AddVideo(Sample)
```

<a id="sym-794095"></a>

## FWebMMovieStreamer::AddAudioSampleFromDecodingThread

Plugins/Runtime/WebMMoviePlayer/Source/WebMMoviePlayer/Private/WebMMovieStreamer.cpp, строка 323 · function

```
void FWebMMovieStreamer::AddAudioSampleFromDecodingThread(TSharedRef<FWebMMediaAudioSample,ESPMode::ThreadSafe> Sample)
```

Передаёт управление Samples->AddAudio с аргументами Sample. Сам вызов записан как отдельная инструкция.

AST · строки 323–326

```
325 Вызывает Samples->AddAudio(Sample)
```

<a id="sym-794096"></a>

## FWebMMovieStreamer::HandleApplicationWillEnterBackground

Plugins/Runtime/WebMMoviePlayer/Source/WebMMoviePlayer/Private/WebMMovieStreamer.cpp, строка 328 · function

```
void FWebMMovieStreamer::HandleApplicationWillEnterBackground()
```

AST · строки 328–338

```
330 Вызывает UE_LOGF(LogWebMMoviePlayer, Log, "FWebMMovieStreamer::HandleApplicationWillEnterBackground, pausing - we were %ls", bPaused ? TEXT("paused") : TEXT("not paused"))
332 Если (!bPaused)
334   Записывает в TimeAtEnteringBackground значение FPlatformTime::Seconds()
335   Вызывает AudioBackend->Pause(true)
336   Записывает в bPaused значение true
```

<a id="sym-794097"></a>

## FWebMMovieStreamer::HandleApplicationHasEnteredForeground

Plugins/Runtime/WebMMoviePlayer/Source/WebMMoviePlayer/Private/WebMMovieStreamer.cpp, строка 340 · function

```
void FWebMMovieStreamer::HandleApplicationHasEnteredForeground()
```

AST · строки 340–353

```
342 Вызывает UE_LOGF(LogWebMMoviePlayer, Log, "FWebMMovieStreamer::HandleApplicationHasEnteredForeground, unpausing - we were %ls", bPaused ? TEXT("paused") : TEXT("not paused"))
344 Если (bPaused)
346   Объявляет — double PrevStartTimeForLog = StartTime;
347   Объявляет — double TimeSpentInBackground = FPlatformTime::Seconds() - TimeAtEnteringBackground;
348   Обновляет StartTime операцией += с TimeSpentInBackground
349   Вызывает AudioBackend->Pause(false)
350   Записывает в bPaused значение false
351   Вызывает UE_LOGF(LogWebMMoviePlayer, Log, "Spent %f seconds in background, adjusting start time from %f to %f", TimeSpentInBackground, PrevStartTimeForLog, StartTime)
```

<a id="sym-794098"></a>

## FWebMMovieStreamer::FWebMMovieStreamer

Plugins/Runtime/WebMMoviePlayer/Source/WebMMoviePlayer/Private/WebMMovieStreamer.h, строка 23 · prototype

```
FWebMMovieStreamer::FWebMMovieStreamer()
```

[Разбор связанной реализации](symbols-0795.md#sym-794078)

<a id="sym-794099"></a>

## FWebMMovieStreamer::~FWebMMovieStreamer

Plugins/Runtime/WebMMoviePlayer/Source/WebMMoviePlayer/Private/WebMMovieStreamer.h, строка 24 · prototype

```
FWebMMovieStreamer::~FWebMMovieStreamer()
```

[Разбор связанной реализации](symbols-0795.md#sym-794079)

<a id="sym-794100"></a>

## FWebMMovieStreamer::AddVideoSampleFromDecodingThread

Plugins/Runtime/WebMMoviePlayer/Source/WebMMoviePlayer/Private/WebMMovieStreamer.h, строка 27 · prototype

```
void FWebMMovieStreamer::AddVideoSampleFromDecodingThread(TSharedRef<FWebMMediaTextureSample,ESPMode::ThreadSafe> Sample)
```

[Разбор связанной реализации](symbols-0795.md#sym-794094)

Комментарий исходника

```
~ IWebMSamplesSink interface
```

<a id="sym-794101"></a>

## FWebMMovieStreamer::AddAudioSampleFromDecodingThread

Plugins/Runtime/WebMMoviePlayer/Source/WebMMoviePlayer/Private/WebMMovieStreamer.h, строка 28 · prototype

```
void FWebMMovieStreamer::AddAudioSampleFromDecodingThread(TSharedRef<FWebMMediaAudioSample,ESPMode::ThreadSafe> Sample)
```

[Разбор связанной реализации](symbols-0795.md#sym-794095)

<a id="sym-794102"></a>

## FWebMMovieStreamer::ReportVideoDecodingError

Plugins/Runtime/WebMMoviePlayer/Source/WebMMoviePlayer/Private/WebMMovieStreamer.h, строка 29 · function

```
void FWebMMovieStreamer::ReportVideoDecodingError(FString InErrorMessage)
```

AST · строки 29–29

```
29 Пустое тело функции.
```

<a id="sym-794103"></a>

## FWebMMovieStreamer::ReportAudioDecodingError

Plugins/Runtime/WebMMoviePlayer/Source/WebMMoviePlayer/Private/WebMMovieStreamer.h, строка 30 · function

```
void FWebMMovieStreamer::ReportAudioDecodingError(FString InErrorMessage)
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-794104"></a>

## FWebMMovieStreamer::Init

Plugins/Runtime/WebMMoviePlayer/Source/WebMMoviePlayer/Private/WebMMovieStreamer.h, строка 33 · prototype

```
bool FWebMMovieStreamer::Init(const TArray<FString> & InMoviePaths,TEnumAsByte<EMoviePlaybackType> InPlaybackType)
```

[Разбор связанной реализации](symbols-0795.md#sym-794082)

Комментарий исходника

```
~ IMediaOutput interface
```

<a id="sym-794105"></a>

## FWebMMovieStreamer::ForceCompletion

Plugins/Runtime/WebMMoviePlayer/Source/WebMMoviePlayer/Private/WebMMovieStreamer.h, строка 34 · prototype

```
void FWebMMovieStreamer::ForceCompletion()
```

[Разбор связанной реализации](symbols-0795.md#sym-794089)

<a id="sym-794106"></a>

## FWebMMovieStreamer::Tick

Plugins/Runtime/WebMMoviePlayer/Source/WebMMoviePlayer/Private/WebMMovieStreamer.h, строка 35 · prototype

```
bool FWebMMovieStreamer::Tick(FRHICommandListBase & RHICmdList,float InDeltaTime)
```

[Разбор связанной реализации](symbols-0795.md#sym-794086)

<a id="sym-794107"></a>

## FWebMMovieStreamer::GetViewportInterface

Plugins/Runtime/WebMMoviePlayer/Source/WebMMoviePlayer/Private/WebMMovieStreamer.h, строка 36 · prototype

```
TSharedPtr<class ISlateViewport> FWebMMovieStreamer::GetViewportInterface()
```

[Разбор связанной реализации](symbols-0795.md#sym-794087)

<a id="sym-794108"></a>

## FWebMMovieStreamer::GetAspectRatio

Plugins/Runtime/WebMMoviePlayer/Source/WebMMoviePlayer/Private/WebMMovieStreamer.h, строка 37 · prototype

```
float FWebMMovieStreamer::GetAspectRatio() const
```

[Разбор связанной реализации](symbols-0795.md#sym-794088)

<a id="sym-794109"></a>

## FWebMMovieStreamer::GetMovieName

Plugins/Runtime/WebMMoviePlayer/Source/WebMMoviePlayer/Private/WebMMovieStreamer.h, строка 38 · prototype

```
FString FWebMMovieStreamer::GetMovieName()
```

[Разбор связанной реализации](symbols-0795.md#sym-794084)

<a id="sym-794110"></a>

## FWebMMovieStreamer::IsLastMovieInPlaylist

Plugins/Runtime/WebMMoviePlayer/Source/WebMMoviePlayer/Private/WebMMovieStreamer.h, строка 39 · prototype

```
bool FWebMMovieStreamer::IsLastMovieInPlaylist()
```

[Разбор связанной реализации](symbols-0795.md#sym-794085)

<a id="sym-794111"></a>

## FWebMMovieStreamer::Cleanup

Plugins/Runtime/WebMMoviePlayer/Source/WebMMoviePlayer/Private/WebMMovieStreamer.h, строка 40 · prototype

```
void FWebMMovieStreamer::Cleanup()
```

[Разбор связанной реализации](symbols-0795.md#sym-794080)

<a id="sym-794112"></a>

## FWebMMovieStreamer::GetTexture

Plugins/Runtime/WebMMoviePlayer/Source/WebMMoviePlayer/Private/WebMMovieStreamer.h, строка 41 · prototype

```
FTextureRHIRef FWebMMovieStreamer::GetTexture()
```

[Разбор связанной реализации](symbols-0795.md#sym-794081)

<a id="sym-794113"></a>

## FWebMMovieStreamer::OnCurrentMovieClipFinished

Plugins/Runtime/WebMMoviePlayer/Source/WebMMoviePlayer/Private/WebMMovieStreamer.h, строка 44 · function

```
FOnCurrentMovieClipFinished & FWebMMovieStreamer::OnCurrentMovieClipFinished()
```

Границы Ctags · строки 44–44

```
44 Возвращает OnCurrentMovieClipFinishedDelegate
```

<a id="sym-794114"></a>

## FWebMMovieStreamer::StartNextMovie

Plugins/Runtime/WebMMoviePlayer/Source/WebMMoviePlayer/Private/WebMMovieStreamer.h, строка 77 · prototype

```
bool FWebMMovieStreamer::StartNextMovie()
```

[Разбор связанной реализации](symbols-0795.md#sym-794083)

<a id="sym-794115"></a>

## FWebMMovieStreamer::ReleaseAcquiredResources

Plugins/Runtime/WebMMoviePlayer/Source/WebMMoviePlayer/Private/WebMMovieStreamer.h, строка 78 · prototype

```
void FWebMMovieStreamer::ReleaseAcquiredResources()
```

[Разбор связанной реализации](symbols-0795.md#sym-794090)

<a id="sym-794116"></a>

## FWebMMovieStreamer::DisplayFrames

Plugins/Runtime/WebMMoviePlayer/Source/WebMMoviePlayer/Private/WebMMovieStreamer.h, строка 79 · prototype

```
bool FWebMMovieStreamer::DisplayFrames(float InDeltaTime)
```

[Разбор связанной реализации](symbols-0795.md#sym-794091)

<a id="sym-794117"></a>

## FWebMMovieStreamer::SendAudio

Plugins/Runtime/WebMMoviePlayer/Source/WebMMoviePlayer/Private/WebMMovieStreamer.h, строка 80 · prototype

```
bool FWebMMovieStreamer::SendAudio(float InDeltaTime)
```

[Разбор связанной реализации](symbols-0795.md#sym-794092)

<a id="sym-794118"></a>

## FWebMMovieStreamer::ReadMoreFrames

Plugins/Runtime/WebMMoviePlayer/Source/WebMMoviePlayer/Private/WebMMovieStreamer.h, строка 81 · prototype

```
bool FWebMMovieStreamer::ReadMoreFrames()
```

[Разбор связанной реализации](symbols-0795.md#sym-794093)

<a id="sym-794119"></a>

## FWebMMovieStreamer::HandleApplicationHasEnteredForeground

Plugins/Runtime/WebMMoviePlayer/Source/WebMMoviePlayer/Private/WebMMovieStreamer.h, строка 84 · prototype

```
void FWebMMovieStreamer::HandleApplicationHasEnteredForeground()
```

[Разбор связанной реализации](symbols-0795.md#sym-794097)

Комментарий исходника

```
Callback for when the application resumed in the foreground.
```

<a id="sym-794120"></a>

## FWebMMovieStreamer::HandleApplicationWillEnterBackground

Plugins/Runtime/WebMMoviePlayer/Source/WebMMoviePlayer/Private/WebMMovieStreamer.h, строка 87 · prototype

```
void FWebMMovieStreamer::HandleApplicationWillEnterBackground()
```

[Разбор связанной реализации](symbols-0795.md#sym-794096)

Комментарий исходника

```
Callback for when the application is being paused in the background.
```

<a id="sym-794121"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Runtime/Windows/MSGameOSSSelector/Source/MSGameOSSSelector/Private/MSGameOSSSelectorModule.cpp, строка 59 · prototype

```
THIRD_PARTY_INCLUDES_START THIRD_PARTY_INCLUDES_END DEFINE_LOG_CATEGORY_STATIC(MSGameOSSSelector,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-794122"></a>

## FMSGameOSSSelectorModule::StartupModule

Plugins/Runtime/Windows/MSGameOSSSelector/Source/MSGameOSSSelector/Private/MSGameOSSSelectorModule.cpp, строка 66 · function

```
void FMSGameOSSSelectorModule::StartupModule()
```

AST · строки 66–91

```
68 Объявляет — const bool bForceNoOSSGDK = FParse::Param(FCommandLine::Get(), TEXT("ForceNoOSSGDK"));
69 Если (!bForceNoOSSGDK)
71   Объявляет — const bool bForceOSSGDK = FParse::Param(FCommandLine::Get(), TEXT("ForceOSSGDK"));
72   Если (bForceOSSGDK || IsPackagedProcess())
74     Записывает в bHasModifiedConfiguration значение TryModifyConfiguration()
77     Если (bHasModifiedConfiguration)
79       Объявляет — TArray<FString> AdditionalModulesToLoad;
80       Вызывает GConfig->GetArray(TEXT("MSGameOSSSelector"), TEXT("AdditionalModulesToLoad"), AdditionalModulesToLoad, GEngineIni)
81       Перебор — for (const FString& AdditionalModule : AdditionalModulesToLoad)
83         Если (FModuleManager::Get().ModuleExists(*AdditionalModule))
85           Вызывает FModuleManager::Get().LoadModule(*AdditionalModule)
```

<a id="sym-794123"></a>

## FMSGameOSSSelectorModule::HasModifiedConfiguration

Plugins/Runtime/Windows/MSGameOSSSelector/Source/MSGameOSSSelector/Private/MSGameOSSSelectorModule.cpp, строка 93 · function

```
bool FMSGameOSSSelectorModule::HasModifiedConfiguration() const
```

AST · строки 93–96

```
95 Возвращает bHasModifiedConfiguration
```

<a id="sym-794124"></a>

## FMSGameOSSSelectorModule::TryModifyConfiguration

Plugins/Runtime/Windows/MSGameOSSSelector/Source/MSGameOSSSelector/Private/MSGameOSSSelectorModule.cpp, строка 100 · function

```
bool FMSGameOSSSelectorModule::TryModifyConfiguration() const
```

AST · строки 100–138

```
103 Объявляет — TArray<FString> AdditionalModulesToLoad;
104 Вызывает GConfig->GetArray(TEXT("OnlineSubsystem"), TEXT("AdditionalModulesToLoad"), AdditionalModulesToLoad, GEngineIni)
105 Если (!AdditionalModulesToLoad.Contains(TEXT("MSGameOSSSelector")))
107   Вызывает UE_LOGF(MSGameOSSSelector, Error, "OSS configuration was not modified - make sure your WindowsEngine.ini has:\n[OnlineSubsystem]\n+AdditionalModulesToLoad=MSGameOSSSelector")
108   Возвращает false
112 Ветка препроцессора — #if !WITH_GRDK
113   Вызывает UE_LOGF(MSGameOSSSelector, Error, "OSS configuration was not modified - game was not built with GDK support")
114   Возвращает false
115   Ветка препроцессора — #else
118     Объявляет — const TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(TEXT("MSGameOSSSelector"));
119     Объявляет — const FString PluginConfigDir = FPaths::GetPath(Plugin->GetDescriptorFileName()) / TEXT("Config");
120     Объявляет — const int32 NumPluginConfigs = LoadConfigFiles(PluginConfigDir, TEXT("MSGameOSS"));
123     Объявляет — const FString ProjectConfigDir = FPaths::Combine(FPaths::ProjectConfigDir(), TEXT("Windows"), TEXT("MSGameOSS"));
124     Объявляет — const int32 NumProjectConfigs = LoadConfigFiles(ProjectConfigDir, TEXT("Windows"));
127     Если ((NumPluginConfigs+NumProjectConfigs) == 0)
129       Вызывает UE_LOGF(MSGameOSSSelector, Error, "OSS configuration was not modified - no config files added")
130       Возвращает false
132     Иначе
134       Вызывает UE_LOGF(MSGameOSSSelector, Log, "OSS configuration modified (%d config files)", NumPluginConfigs+NumProjectConfigs)
135       Возвращает true
```

<a id="sym-794125"></a>

## FMSGameOSSSelectorModule::LoadConfigFiles

Plugins/Runtime/Windows/MSGameOSSSelector/Source/MSGameOSSSelector/Private/MSGameOSSSelectorModule.cpp, строка 141 · function

```
int32 FMSGameOSSSelectorModule::LoadConfigFiles(const FString & ConfigDir,const TCHAR * ConfigFilePrefix) const
```

AST · строки 141–165

```
143 Объявляет — TArray<FString> ConfigFiles;
144 Вызывает IFileManager::Get().FindFiles(ConfigFiles, *ConfigDir, *FString::Printf(TEXT("%s*.ini"), ConfigFilePrefix))
146 Объявляет — int32 NumConfigs = 0;
147 Перебор — for (const FString& ConfigFile : ConfigFiles)
150   Объявляет — FString BaseConfigFile = FPaths::GetBaseFilename(ConfigFile);
151   Вызывает BaseConfigFile.RemoveFromStart(ConfigFilePrefix, ESearchCase::IgnoreCase)
154   Если (FConfigBranch* FoundConfig = GConfig->FindBranch(*BaseConfigFile, FString()))
156     Если (FoundConfig->AddDynamicLayerToHierarchy( FPaths::Combine(ConfigDir, ConfigFile) ))
158       Операция — NumConfigs++
163 Вызывает UE_CLOG(NumConfigs < ConfigFiles.Num(), MSGameOSSSelector, Warning, TEXT("Only loaded %d/%d ini files from %s"), NumConfigs, ConfigFiles.Num(), *ConfigDir)
164 Возвращает NumConfigs
```

<a id="sym-794126"></a>

## FMSGameOSSSelectorModule::IsPackagedProcess

Plugins/Runtime/Windows/MSGameOSSSelector/Source/MSGameOSSSelector/Private/MSGameOSSSelectorModule.cpp, строка 171 · function

```
bool FMSGameOSSSelectorModule::IsPackagedProcess() const
```

AST с фрагментами · строки 171–214

```
174 Ветка препроцессора — #if WITH_EDITOR
175   Возвращает false
176   Ветка препроцессора — #else
179     Объявляет — HMODULE hModule = ::GetModuleHandleW(TEXT("kernel32.dll"));
180     Если (hModule == nullptr)
182       Возвращает false
186     Объявляет — PRAGMA_DISABLE_CAST_FUNCTION_TYPE_MISMATCH_WARNINGS // unsafe conversion from 'type of expression' to 'type required' typedef LONG(WINAPI *GetCurrentPackageFullNameProc)(UINT32*, PWSTR);
188     Объявляет — GetCurrentPackageFullNameProc fnGetCurrentPackageFullName = (GetCurrentPackageFullNameProc)::GetProcAddress(hModule, "GetCurrentPackageFullName");
189     Объявляет — PRAGMA_ENABLE_CAST_FUNCTION_TYPE_MISMATCH_WARNINGS if (fnGetCurrentPackageFullName == nullptr)
193     Возвращает false
197     Объявляет — UINT32 BufferLength = 0;
198     Объявляет — LONG Result = fnGetCurrentPackageFullName(&BufferLength, nullptr);
199     Если (Result != ERROR_INSUFFICIENT_BUFFER)
201       Возвращает false
205     Объявляет — TUniquePtr<WCHAR[]> Buffer = MakeUnique<WCHAR[]>(BufferLength);
206     Записывает в Result значение fnGetCurrentPackageFullName(&BufferLength, Buffer.Get())
207     Если (Result != ERROR_SUCCESS)
209       Возвращает false
212     Возвращает true
```

<a id="sym-794127"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/Windows/MSGameOSSSelector/Source/MSGameOSSSelector/Private/MSGameOSSSelectorModule.cpp, строка 220 · prototype

```
IMPLEMENT_MODULE(FMSGameOSSSelectorModule,MSGameOSSSelector)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-794128"></a>

## IMSGameOSSSelectorModule::Get

Plugins/Runtime/Windows/MSGameOSSSelector/Source/MSGameOSSSelector/Public/MSGameOSSSelectorModule.h, строка 16 · function

```
IMSGameOSSSelectorModule & IMSGameOSSSelectorModule::Get()
```

Границы Ctags · строки 16–19

```
18 Возвращает FModuleManager::LoadModuleChecked<IMSGameOSSSelectorModule>("MSGameOSSSelector")
```

<a id="sym-794129"></a>

## IMSGameOSSSelectorModule::HasModifiedConfiguration

Plugins/Runtime/Windows/MSGameOSSSelector/Source/MSGameOSSSelector/Public/MSGameOSSSelectorModule.h, строка 24 · prototype

```
bool IMSGameOSSSelectorModule::HasModifiedConfiguration() const
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-794130"></a>

## FMSGameStoreModule::StartupModule

Plugins/Runtime/Windows/MSGameStore/Source/MSGameStore/Private/MSGameStoreModule.cpp, строка 19 · function

```
void FMSGameStoreModule::StartupModule()
```

AST · строки 19–22

```
21 Записывает в bIsPackaged значение DetectPackagedProcess()
```

<a id="sym-794131"></a>

## FMSGameStoreModule::IsPackaged

Plugins/Runtime/Windows/MSGameStore/Source/MSGameStore/Private/MSGameStoreModule.cpp, строка 24 · function

```
bool FMSGameStoreModule::IsPackaged() const
```

AST · строки 24–27

```
26 Возвращает bIsPackaged
```

<a id="sym-794132"></a>

## FMSGameStoreModule::GetChunkInstaller

Plugins/Runtime/Windows/MSGameStore/Source/MSGameStore/Private/MSGameStoreModule.cpp, строка 29 · function

```
IPlatformChunkInstall * FMSGameStoreModule::GetChunkInstaller() const
```

AST · строки 29–43

```
31 Если (!IsPackaged())
33   Возвращает nullptr
36 Объявляет — IPlatformChunkInstallModule* PlatformChunkInstallModule = FModuleManager::LoadModulePtr<IPlatformChunkInstallModule>(TEXT("GDKPackageChunkInstall"));
37 Если (PlatformChunkInstallModule == nullptr)
39   Возвращает nullptr
42 Возвращает PlatformChunkInstallModule->GetPlatformChunkInstall()
```

<a id="sym-794133"></a>

## FMSGameStoreModule::DetectPackagedProcess

Plugins/Runtime/Windows/MSGameStore/Source/MSGameStore/Private/MSGameStoreModule.cpp, строка 48 · function

```
bool FMSGameStoreModule::DetectPackagedProcess()
```

AST с фрагментами · строки 48–95

```
51 Ветка препроцессора — #if WITH_EDITOR
52   Возвращает false
53   Ветка препроцессора — #else
56     Объявляет — HMODULE hModule = ::GetModuleHandleW(TEXT("kernel32.dll"));
57     Если (hModule == nullptr)
59       Возвращает false
63     Объявляет — PRAGMA_DISABLE_CAST_FUNCTION_TYPE_MISMATCH_WARNINGS // unsafe conversion from 'type of expression' to 'type required' typedef LONG(WINAPI *GetCurrentPackageFullNameProc)(UINT32*, PWSTR);
65     Объявляет — GetCurrentPackageFullNameProc fnGetCurrentPackageFullName = (GetCurrentPackageFullNameProc)::GetProcAddress(hModule, "GetCurrentPackageFullName");
66     Объявляет — PRAGMA_ENABLE_CAST_FUNCTION_TYPE_MISMATCH_WARNINGS if (fnGetCurrentPackageFullName == nullptr)
70     Возвращает false
74     Объявляет — UINT32 BufferLength = 0;
75     Объявляет — LONG Result = fnGetCurrentPackageFullName(&BufferLength, nullptr);
76     Если (Result != ERROR_INSUFFICIENT_BUFFER)
78       Возвращает false
82     Объявляет — TUniquePtr<WCHAR[]> Buffer = MakeUnique<WCHAR[]>(BufferLength);
83     Записывает в Result значение fnGetCurrentPackageFullName(&BufferLength, Buffer.Get())
84     Если (Result != ERROR_SUCCESS)
86       Возвращает false
90     Объявляет — FString PackageFullName(Buffer.Get());
91     Вызывает UE_LOGF(LogInit, Log, "AppX Package: %ls", *PackageFullName)
93     Возвращает true
```

<a id="sym-794134"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/Windows/MSGameStore/Source/MSGameStore/Private/MSGameStoreModule.cpp, строка 100 · prototype

```
IMPLEMENT_MODULE(FMSGameStoreModule,MSGameStore)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-794135"></a>

## IMSGameStoreModule::Get

Plugins/Runtime/Windows/MSGameStore/Source/MSGameStore/Public/MSGameStoreModule.h, строка 17 · function

```
IMSGameStoreModule & IMSGameStoreModule::Get()
```

Границы Ctags · строки 17–20

```
19 Возвращает FModuleManager::LoadModuleChecked<IMSGameStoreModule>("MSGameStore")
```

<a id="sym-794136"></a>

## IMSGameStoreModule::IsPackaged

Plugins/Runtime/Windows/MSGameStore/Source/MSGameStore/Public/MSGameStoreModule.h, строка 25 · prototype

```
bool IMSGameStoreModule::IsPackaged() const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-794137"></a>

## IMSGameStoreModule::GetChunkInstaller

Plugins/Runtime/Windows/MSGameStore/Source/MSGameStore/Public/MSGameStoreModule.h, строка 31 · prototype

```
IPlatformChunkInstall * IMSGameStoreModule::GetChunkInstaller() const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-794138"></a>

## FMSGamingRuntimeModule::StartupModule

Plugins/Runtime/Windows/MSGamingRuntime/Source/MSGamingRuntime/Private/MSGamingRuntimeModule.cpp, строка 29 · function

```
void FMSGamingRuntimeModule::StartupModule()
```

AST · строки 29–50

```
31 Ветка препроцессора — #if WITH_GRDK && WITH_EDITOR
33   Вызывает EnsureInitialized()
34   Вызывает FEditorDelegates::PreBeginPIE.AddRaw(this, &FMSGamingRuntimeModule::OnBeginPIE)
35   Вызывает FEditorDelegates::EndPIE.AddRaw(this, &FMSGamingRuntimeModule::OnEndPIE)
36   Ветка препроцессора — #elif WITH_GRDK
38     Объявляет — bool bLazyInitialize = true;
39     Вызывает GConfig->GetBool(ConfigSection, TEXT("bLazyInitialize"), bLazyInitialize, GEngineIni)
40     Если (!bLazyInitialize)
42       Вызывает EnsureInitialized()
44     Ветка препроцессора — #else
46       Вызывает UE_LOGF(LogInit, Warning, "This title was not built with GDK support")
47       Записывает в bIsInitialized значение true
```

<a id="sym-794139"></a>

## FMSGamingRuntimeModule::ShutdownModule

Plugins/Runtime/Windows/MSGamingRuntime/Source/MSGamingRuntime/Private/MSGamingRuntimeModule.cpp, строка 53 · function

```
void FMSGamingRuntimeModule::ShutdownModule()
```

AST · строки 53–61

```
55 Записывает в bIsAvailable значение false
57 Ветка препроцессора — #if WITH_GRDK && WITH_EDITOR
58   Вызывает FEditorDelegates::PreBeginPIE.RemoveAll(this)
59   Вызывает FEditorDelegates::EndPIE.RemoveAll(this)
```

<a id="sym-794140"></a>

## FMSGamingRuntimeModule::IsAvailable

Plugins/Runtime/Windows/MSGamingRuntime/Source/MSGamingRuntime/Private/MSGamingRuntimeModule.cpp, строка 64 · function

```
bool FMSGamingRuntimeModule::IsAvailable() const
```

AST · строки 64–71

```
66 Ветка препроцессора — #if WITH_GRDK
67   Вызывает EnsureInitialized()
70 Возвращает bIsAvailable
```

<a id="sym-794141"></a>

## FMSGamingRuntimeModule::OnBeginPIE

Plugins/Runtime/Windows/MSGamingRuntime/Source/MSGamingRuntime/Private/MSGamingRuntimeModule.cpp, строка 77 · function

```
void FMSGamingRuntimeModule::OnBeginPIE(const bool)
```

AST · строки 77–93

```
79 Объявляет — bool bRestartRuntimeForPIE = true;
80 Если (GConfig->GetBool(ConfigSection, TEXT("bRestartRuntimeForPIE"), bRestartRuntimeForPIE, GEngineIni ) && bRestartRuntimeForPIE)
82   Если (bIsAvailable)
84     Вызывает UE_LOGF(LogGDK, Log, "Shutting down previous GDK environment for PIE")
85     Вызывает IGDKRuntimeModule::Get().Internal_TeardownForPIE()
88   Вызывает UE_LOGF(LogGDK, Log, "Initializing GDK environment for PIE")
89   Вызывает IGDKRuntimeModule::Get().Internal_InitForPIE()
90   Записывает в bIsAvailable значение IGDKRuntimeModule::Get().IsAvailable()
91   Записывает в bIsInitialized значение true
```

<a id="sym-794142"></a>

## FMSGamingRuntimeModule::OnEndPIE

Plugins/Runtime/Windows/MSGamingRuntime/Source/MSGamingRuntime/Private/MSGamingRuntimeModule.cpp, строка 95 · function

```
void FMSGamingRuntimeModule::OnEndPIE(const bool)
```

AST · строки 95–107

```
97 Объявляет — bool bRestartRuntimeForPIE = true;
98 Если (GConfig->GetBool(ConfigSection, TEXT("bRestartRuntimeForPIE"), bRestartRuntimeForPIE, GEngineIni ) && bRestartRuntimeForPIE)
100   Вызывает ExecuteOnGameThread(UE_SOURCE_LOCATION, [this]() { UE_LOGF(LogGDK, Log, "Shutting down GDK environment for PIE"); IGDKRuntimeModule::Get().Internal_TeardownForPIE(); bIsAvailable = false; })
```

<a id="sym-794143"></a>

## FMSGamingRuntimeModule::OnEndPIE::__anon7dc7c5270102

Plugins/Runtime/Windows/MSGamingRuntime/Source/MSGamingRuntime/Private/MSGamingRuntimeModule.cpp, строка 101 · function

```
FMSGamingRuntimeModule::OnEndPIE::__anon7dc7c5270102()
```

Лямбда AST · строки 101–105

```
100 Захват лямбды — [this]
102 Вызывает UE_LOGF(LogGDK, Log, "Shutting down GDK environment for PIE")
103 Вызывает IGDKRuntimeModule::Get().Internal_TeardownForPIE()
104 Записывает в bIsAvailable значение false
```

<a id="sym-794144"></a>

## FMSGamingRuntimeModule::EnsureInitialized

Plugins/Runtime/Windows/MSGamingRuntime/Source/MSGamingRuntime/Private/MSGamingRuntimeModule.cpp, строка 111 · function

```
void FMSGamingRuntimeModule::EnsureInitialized() const
```

AST · строки 111–120

```
113 Если (!bIsInitialized)
115   Вызывает FModuleManager::Get().LoadModuleChecked(TEXT("GDKRuntime"))
116   Записывает в bIsAvailable значение IGDKRuntimeModule::Get().IsAvailable()
118   Записывает в bIsInitialized значение true
```

<a id="sym-794145"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/Windows/MSGamingRuntime/Source/MSGamingRuntime/Private/MSGamingRuntimeModule.cpp, строка 128 · prototype

```
IMPLEMENT_MODULE(FMSGamingRuntimeModule,MSGamingRuntime)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-794146"></a>

## IMSGamingRuntimeModule::Get

Plugins/Runtime/Windows/MSGamingRuntime/Source/MSGamingRuntime/Public/MSGamingRuntimeModule.h, строка 16 · function

```
IMSGamingRuntimeModule & IMSGamingRuntimeModule::Get()
```

Границы Ctags · строки 16–19

```
18 Возвращает FModuleManager::LoadModuleChecked<IMSGamingRuntimeModule>("MSGamingRuntime")
```

<a id="sym-794147"></a>

## IMSGamingRuntimeModule::IsAvailable

Plugins/Runtime/Windows/MSGamingRuntime/Source/MSGamingRuntime/Public/MSGamingRuntimeModule.h, строка 25 · prototype

```
bool IMSGamingRuntimeModule::IsAvailable() const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-794148"></a>

## UMSGamingSettings::UMSGamingSettings

Plugins/Runtime/Windows/MSGamingSupport/Source/MSGamingSupportEditor/Private/MSGamingSettings.cpp, строка 7 · function

```
UMSGamingSettings::UMSGamingSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–10

```
8 Инициализирует — : Super(ObjectInitializer)
9 Пустое тело функции.
```

<a id="sym-794149"></a>

## UMSGamingSettings::GetPlatformName

Plugins/Runtime/Windows/MSGamingSupport/Source/MSGamingSupportEditor/Private/MSGamingSettings.h, строка 20 · function

```
const TCHAR * UMSGamingSettings::GetPlatformName() const
```

Возвращает результат TEXT с аргументами "Win64". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает TEXT("Win64")
```

<a id="sym-794150"></a>

## UMSGamingSettings::OverrideConfigSection

Plugins/Runtime/Windows/MSGamingSupport/Source/MSGamingSupportEditor/Private/MSGamingSettings.h, строка 25 · function

```
void UMSGamingSettings::OverrideConfigSection(FString & InOutSectionName)
```

AST · строки 25–28

```
27 Записывает в InOutSectionName значение TEXT("/Script/MSGamingSupport.MSGamingSettings")
```

<a id="sym-794151"></a>

## FMSGamingSettingsDetails::FMSGamingSettingsDetails

Plugins/Runtime/Windows/MSGamingSupport/Source/MSGamingSupportEditor/Private/MSGamingSettingsDetails.cpp, строка 22 · function

```
FMSGamingSettingsDetails::FMSGamingSettingsDetails()
```

AST · строки 22–25

```
23 Инициализирует — : FGDKTargetSettingsDetails(TEXT("Win64"))
24 Пустое тело функции.
```

<a id="sym-794152"></a>

## FMSGamingSettingsDetails::CustomizeDetails

Plugins/Runtime/Windows/MSGamingSupport/Source/MSGamingSupportEditor/Private/MSGamingSettingsDetails.cpp, строка 27 · function

```
void FMSGamingSettingsDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 27–51

```
29 Вызывает FGDKTargetSettingsDetails::CustomizeDetails(DetailBuilder)
31 Ветка препроцессора — #if 0 // disabling this for the moment because a developer may have the MSGameStore plugin enabled in a custom build target but would still need to edit the packaging properties in the editor. Can revisit in the future - perhaps grouping these items under a separarate 'packaging' banner?
33   Объявляет — TSharedPtr<IPlugin> MSGameStorePlugin = IPluginManager::Get().FindPlugin(TEXT("MSGameStore"));
34   Если (!MSGameStorePlugin.IsValid() || !MSGameStorePlugin->IsEnabled())
36     Объявляет — const char* PackagingCategories[] = { "Chunk Install", "Packaging", };
42     Перебор — for (const char* PackagingCategory : PackagingCategories)
44       Вызывает DetailBuilder.HideCategory(PackagingCategory)
47     Объявляет — TSharedRef<IPropertyHandle> TopLevelProperty = DetailBuilder.GetProperty( DetailBuilder.GetTopLevelProperty() );
48     Вызывает HideMSGameStoreProperties(DetailBuilder, TopLevelProperty)
```

<a id="sym-794153"></a>

## FMSGamingSettingsDetails::HideMSGameStoreProperties

Plugins/Runtime/Windows/MSGamingSupport/Source/MSGamingSupportEditor/Private/MSGamingSettingsDetails.cpp, строка 53 · function

```
void FMSGamingSettingsDetails::HideMSGameStoreProperties(IDetailLayoutBuilder & DetailBuilder,TSharedRef<IPropertyHandle> PropertyHandle)
```

AST · строки 53–69

```
55 Объявляет — static const FName ForMSGameStoreMetaData("ForMSGameStore");
56 Если (PropertyHandle->HasMetaData(ForMSGameStoreMetaData))
58   Вызывает DetailBuilder.HideProperty(PropertyHandle)
61 Объявляет — uint32 NumChildren = 0;
62 Вызывает PropertyHandle->GetNumChildren(NumChildren)
64 Цикл — for (uint32 ChildIndex = 0; ChildIndex < NumChildren; ChildIndex++)
66   Объявляет — TSharedRef<IPropertyHandle> ChildPropertyHandle = PropertyHandle->GetChildHandle(ChildIndex).ToSharedRef();
67   Вызывает HideMSGameStoreProperties(DetailBuilder, ChildPropertyHandle)
```

<a id="sym-794154"></a>

## FMSGamingSettingsDetails::AddAdditionalGettingStartedItems

Plugins/Runtime/Windows/MSGamingSupport/Source/MSGamingSupportEditor/Private/MSGamingSettingsDetails.cpp, строка 71 · function

```
void FMSGamingSettingsDetails::AddAdditionalGettingStartedItems(TSharedPtr<class SHorizontalBox> GettingStartedBox,TWeakObjectPtr<class UGDKTargetSettings> GDKTargetSettings,const TSharedRef<class IPropertyUtilities> PropertyUtilities)
```

AST · строки 71–94

```
73 Объявляет — UClass* WinGDKTargetSettingsClass = FindObject<UClass>(nullptr, TEXT("/Script/WinGDKPlatformEditor.WinGDKTargetSettings") );
74 Объявляет — TWeakObjectPtr<UGDKTargetSettings> WinGDKTargetSettings = WinGDKTargetSettingsClass ? Cast<UGDKTargetSettings>(WinGDKTargetSettingsClass->GetDefaultObject()) : nullptr;
76 Если (WinGDKTargetSettings != nullptr && IsGDKConfigured(WinGDKTargetSettings.Get()))
78   Операция — GettingStartedBox->AddSlot() .AutoWidth() .Padding(8,0,0,0) .VAlign(VAlign_Center) [ SNew(SButton) .Text(LOCTEXT("ImportFromWinGDK", "Import From WinGDK Platform")) .ToolTipText(LOCTEXT("ImportFromWinGDKToolTip", "Copy the settings & packaging resources from the WinGDK platform to get things started")) .ButtonStyle(FAppStyle::Get(), "Button") .OnClicked_Lambda([this, GDKTargetSettings, WinGDKTargetSettings, PropertyUtilities]() { OnClickImportFromWinGDK(GDKTargetSettings.Get(), WinGDKTargetSettings.Get(), PropertyUtilities); return FReply::Handled(); }) ]
```

<a id="sym-794155"></a>

## FMSGamingSettingsDetails::AddAdditionalGettingStartedItems::__anon42503ded0102

Plugins/Runtime/Windows/MSGamingSupport/Source/MSGamingSupportEditor/Private/MSGamingSettingsDetails.cpp, строка 88 · function

```
FMSGamingSettingsDetails::AddAdditionalGettingStartedItems::__anon42503ded0102()
```

Лямбда AST · строки 88–91

```
87 Захват лямбды — [this, GDKTargetSettings, WinGDKTargetSettings, PropertyUtilities]
89 Вызывает OnClickImportFromWinGDK(GDKTargetSettings.Get(), WinGDKTargetSettings.Get(), PropertyUtilities)
90 Возвращает FReply::Handled()
```

<a id="sym-794156"></a>

## FMSGamingSettingsDetails::OnClickImportFromWinGDK

Plugins/Runtime/Windows/MSGamingSupport/Source/MSGamingSupportEditor/Private/MSGamingSettingsDetails.cpp, строка 96 · function

```
void FMSGamingSettingsDetails::OnClickImportFromWinGDK(UGDKTargetSettings * GDKTargetSettings,UGDKTargetSettings * WinGDKTargetSettings,const TSharedRef<class IPropertyUtilities> PropertyUtilities)
```

AST · строки 96–167

```
99 Цикл — for (FProperty* Property = WinGDKTargetSettings->GetClass()->PropertyLink; Property; Property = Property->PropertyLinkNext)
101   Объявляет — FName PropertyName = Property->GetFName();
102   Если (FProperty* DestProperty = FindFProperty<FProperty>(GDKTargetSettings->GetClass(), PropertyName))
105     Если (!FObjectEditorUtils::MigratePropertyValue(WinGDKTargetSettings, Property, GDKTargetSettings, DestProperty))
107       Переходит к следующей итерации — continue;
110     Вызывает NotifyPropertyChanged(DestProperty, GDKTargetSettings, PropertyUtilities)
115 Объявляет — const FString SrcDir = FPaths::ConvertRelativePathToFull( FPaths::ProjectPlatformExtensionDir(TEXT("WinGDK")) / TEXT("Build/Resources/") ).Replace(TEXT("/"), TEXT("\\"));
116 Объявляет — const FString DstDir = FPaths::ConvertRelativePathToFull( FPaths::ProjectDir() / TEXT("Build/Windows/MSGaming/Resources/") ).Replace(TEXT("/"), TEXT("\\"));
118 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
119 Вызывает PlatformFile.CreateDirectoryTree(*DstDir)
121 Объявляет — bool bResourceFilesCopied = false;
122 Объявляет — bool bResourceFilesAddedToSourceControl = false;
123 Объявляет — const TCHAR* ResourceFileNames[] = { TEXT("Logo.png"), TEXT("StoreLogo.png"), TEXT("SplashScreen.png"), TEXT("SmallLogo.png"), TEXT("Square480x480Logo.png") };
131 Цикл — for (int Index = 0; Index < UE_ARRAY_COUNT(ResourceFileNames); Index++)
133   Объявляет — const FString SrcFile = SrcDir / ResourceFileNames[Index];
134   Объявляет — const FString DstFile = DstDir / ResourceFileNames[Index];
135   Если (!PlatformFile.FileExists(*DstFile) && PlatformFile.CopyFile(*DstFile, *SrcFile) )
137     Записывает в bResourceFilesCopied значение true
138     Если (ISourceControlModule::Get().IsEnabled())
140       Объявляет — ISourceControlProvider& SourceControlProvider = ISourceControlModule::Get().GetProvider();
141       Обновляет bResourceFilesAddedToSourceControl операцией |= с (SourceControlProvider.Execute(ISourceControlOperation::Create<FMarkForAdd>(), DstFile) == ECommandResult::Succeeded)
148 Вызывает PropertyUtilities->ForceRefresh()
151 Объявляет — FText DstDirText = FText::FromString(*DstDir);
152 Если (bResourceFilesAddedToSourceControl)
154   Вызывает FMessageDialog::Open(EAppMsgType::Ok, FText::Format( LOCTEXT("ResImagesInSC", "Packaging resource images have copied to \"{0}\" and added to source control"), DstDirText ) )
156 Иначе
156   Если (bResourceFilesCopied)
158     Вызывает FMessageDialog::Open(EAppMsgType::Ok, FText::Format( LOCTEXT("ResImagesCopied", "Packaging resource images have copied to \"{0}\""), DstDirText ) )
160   Иначе
162     Вызывает FMessageDialog::Open(EAppMsgType::Ok, FText::Format( LOCTEXT("ResImagesNotCopied", "No packaging resource images have been copied to \"{0}\""), DstDirText ) )
166 Вызывает FPlatformProcess::ExploreFolder(*DstDir)
```

<a id="sym-794157"></a>

## FMSGamingSettingsDetails::FMSGamingSettingsDetails

Plugins/Runtime/Windows/MSGamingSupport/Source/MSGamingSupportEditor/Private/MSGamingSettingsDetails.h, строка 12 · prototype

```
FMSGamingSettingsDetails::FMSGamingSettingsDetails()
```

[Разбор связанной реализации](symbols-0795.md#sym-794151)

<a id="sym-794158"></a>

## FMSGamingSettingsDetails::MakeInstance

Plugins/Runtime/Windows/MSGamingSupport/Source/MSGamingSupportEditor/Private/MSGamingSettingsDetails.h, строка 13 · function

```
TSharedRef<IDetailCustomization> FMSGamingSettingsDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FMSGamingSettingsDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–16

```
15 Возвращает MakeShareable(new FMSGamingSettingsDetails)
```

<a id="sym-794159"></a>

## FMSGamingSettingsDetails::CustomizeDetails

Plugins/Runtime/Windows/MSGamingSupport/Source/MSGamingSupportEditor/Private/MSGamingSettingsDetails.h, строка 19 · prototype

```
void FMSGamingSettingsDetails::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0795.md#sym-794152)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-794160"></a>

## FMSGamingSettingsDetails::HideMSGameStoreProperties

Plugins/Runtime/Windows/MSGamingSupport/Source/MSGamingSupportEditor/Private/MSGamingSettingsDetails.h, строка 22 · prototype

```
void FMSGamingSettingsDetails::HideMSGameStoreProperties(IDetailLayoutBuilder & DetailBuilder,TSharedRef<IPropertyHandle> PropertyHandle)
```

[Разбор связанной реализации](symbols-0795.md#sym-794153)

<a id="sym-794161"></a>

## FMSGamingSettingsDetails::OnClickImportFromWinGDK

Plugins/Runtime/Windows/MSGamingSupport/Source/MSGamingSupportEditor/Private/MSGamingSettingsDetails.h, строка 24 · prototype

```
void FMSGamingSettingsDetails::OnClickImportFromWinGDK(class UGDKTargetSettings * GDKTargetSettings,UGDKTargetSettings * WinGDKTargetSettings,const TSharedRef<class IPropertyUtilities> PropertyUtilities)
```

[Разбор связанной реализации](symbols-0795.md#sym-794156)

<a id="sym-794162"></a>

## FMSGamingSettingsDetails::AddAdditionalGettingStartedItems

Plugins/Runtime/Windows/MSGamingSupport/Source/MSGamingSupportEditor/Private/MSGamingSettingsDetails.h, строка 25 · prototype

```
void FMSGamingSettingsDetails::AddAdditionalGettingStartedItems(TSharedPtr<class SHorizontalBox> GettingStartedBox,TWeakObjectPtr<class UGDKTargetSettings> GDKTargetSettings,const TSharedRef<class IPropertyUtilities> PropertyUtilities)
```

[Разбор связанной реализации](symbols-0795.md#sym-794154)

<a id="sym-794163"></a>

## FMSGamingSupportEditorModule::StartupModule

Plugins/Runtime/Windows/MSGamingSupport/Source/MSGamingSupportEditor/Private/MSGamingSupportEditorModule.cpp, строка 16 · function

```
void FMSGamingSupportEditorModule::StartupModule()
```

AST · строки 16–36

```
19 Объявляет — FPropertyEditorModule* PropertyModule = FModuleManager::GetModulePtr<FPropertyEditorModule>("PropertyEditor");
20 Если (PropertyModule != nullptr)
22   Объявляет — static FName MSGamingSettings("MSGamingSettings");
23   Вызывает PropertyModule->RegisterCustomClassLayout(MSGamingSettings, FOnGetDetailCustomizationInstance::CreateStatic(&FMSGamingSettingsDetails::MakeInstance))
27 Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
28 Если (SettingsModule != nullptr)
30   Вызывает SettingsModule->RegisterSettings("Project", "Plugins", "MS Gaming", LOCTEXT("MSGSettingName", "MS Gaming (PC GDK)"), LOCTEXT("MSGSettingsDescription", "Configure the MS Gaming plugins"), GetMutableDefault<UMSGamingSettings>() )
```

<a id="sym-794164"></a>

## FMSGamingSupportEditorModule::ShutdownModule

Plugins/Runtime/Windows/MSGamingSupport/Source/MSGamingSupportEditor/Private/MSGamingSupportEditorModule.cpp, строка 38 · function

```
void FMSGamingSupportEditorModule::ShutdownModule()
```

AST · строки 38–45

```
40 Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
41 Если (SettingsModule != nullptr)
43   Вызывает SettingsModule->UnregisterSettings("Project", "Plugins", "MS Gaming")
```

<a id="sym-794165"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/Windows/MSGamingSupport/Source/MSGamingSupportEditor/Private/MSGamingSupportEditorModule.cpp, строка 50 · prototype

```
IMPLEMENT_MODULE(FMSGamingSupportEditorModule,MSGamingSupportEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-794166"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Runtime/Windows/WinDualShock/Source/WinDualShock/Private/WinDualShock.cpp, строка 41 · prototype

```
THIRD_PARTY_INCLUDES_START THIRD_PARTY_INCLUDES_END DEFINE_LOG_CATEGORY_STATIC(LogWinDualShock,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-794167"></a>

## FWinDualShock::FWinDualShock

Plugins/Runtime/Windows/WinDualShock/Source/WinDualShock/Private/WinDualShock.cpp, строка 52 · function

```
FWinDualShock::FWinDualShock(const TSharedRef<FGenericApplicationMessageHandler> & InMessageHandler)
```

AST · строки 52–114

```
53 Инициализирует — : MessageHandler(InMessageHandler)
56 Объявляет — bool bDSTouchEvents = false;
57 Объявляет — bool bDSTouchAxisButtons = false;
58 Объявляет — bool bDSMouseEvents = false;
59 Объявляет — bool bDSMotionEvents = false;
61 Если (GConfig)
64   Вызывает GConfig->GetBool(TEXT("SonyController"), TEXT("bDSTouchEvents"), bDSTouchEvents, GEngineIni)
67   Вызывает GConfig->GetBool(TEXT("SonyController"), TEXT("bDSTouchAxisButtons"), bDSTouchAxisButtons, GEngineIni)
70   Вызывает GConfig->GetBool(TEXT("SonyController"), TEXT("bDSMouseEvents"), bDSMouseEvents, GEngineIni)
73   Вызывает GConfig->GetBool(TEXT("SonyController"), TEXT("bDSMotionEvents"), bDSMotionEvents, GEngineIni)
79 Вызывает FAudioThread::RunCommandOnAudioThread([this]() { float DSPadSpeakerGain = 1.f; float DSHeadphonesGain = 1.f; float DSMicrophoneGain = 1.f; float DSOutputGain = 1.f; // Configure SonyControllers gain (between 0.0-1.0, default 1.0) GConfig->GetFloat(TEXT("SonyController"), TEXT("DSPadSpeakerGain"), DSPadSpeakerGain, GEngineIni); GConfig->GetFloat(TEXT("SonyController"), TEXT("DSHeadphonesGain"), DSHeadphonesGain, GEngineIni); GConfig->GetFloat(TEXT("SonyController"), TEXT("DSMicrophoneGain"), DSMicrophoneGain, GEngineIni); if (GEngine) { if (auto MainAudioDevice = GEngine->GetMainAudioDevice()) { DSOutputGain = 1.0f / FMath::Clamp(MainAudioDevice->GetPlatformAudioHeadroom(), TNumericLimits<float>::Min(), 1.f); } } Controllers.SetAudioGain(DSPadSpeakerGain, DSHeadphonesGain, DSMicrophoneGain, DSOutputGain); })
101 Вызывает Controllers.SetEmitTouchEvents(bDSTouchEvents)
102 Вызывает Controllers.SetEmitTouchAxisEvents(bDSTouchAxisButtons)
103 Вызывает Controllers.SetEmitMouseEvents(bDSMouseEvents)
104 Вызывает Controllers.SetEmitMotionEvents(bDSMotionEvents)
106 Цикл — for (int32 UserIndex = 0; UserIndex < SCE_USER_SERVICE_MAX_LOGIN_USERS; UserIndex++)
108   Объявляет — FWinDualShockControllers::FControllerState& State = Controllers.GetControllerState(UserIndex);
109   Если (State.RefCount == 0)
111     Вызывает Controllers.ConnectStateToUser(SCE_USER_SERVICE_STATIC_USER_ID_1 + UserIndex, UserIndex)
```

<a id="sym-794168"></a>

## FWinDualShock::FWinDualShock::__anonb5bd47600102

Plugins/Runtime/Windows/WinDualShock/Source/WinDualShock/Private/WinDualShock.cpp, строка 80 · function

```
FWinDualShock::FWinDualShock::__anonb5bd47600102()
```

Лямбда AST · строки 80–99

```
79 Захват лямбды — [this]
81 Объявляет — float DSPadSpeakerGain = 1.f;
82 Объявляет — float DSHeadphonesGain = 1.f;
83 Объявляет — float DSMicrophoneGain = 1.f;
84 Объявляет — float DSOutputGain = 1.f;
87 Вызывает GConfig->GetFloat(TEXT("SonyController"), TEXT("DSPadSpeakerGain"), DSPadSpeakerGain, GEngineIni)
88 Вызывает GConfig->GetFloat(TEXT("SonyController"), TEXT("DSHeadphonesGain"), DSHeadphonesGain, GEngineIni)
89 Вызывает GConfig->GetFloat(TEXT("SonyController"), TEXT("DSMicrophoneGain"), DSMicrophoneGain, GEngineIni)
91 Если (GEngine)
93   Если (auto MainAudioDevice = GEngine->GetMainAudioDevice())
95     Записывает в DSOutputGain значение 1.0f / FMath::Clamp(MainAudioDevice->GetPlatformAudioHeadroom(), TNumericLimits<float>::Min(), 1.f)
98 Вызывает Controllers.SetAudioGain(DSPadSpeakerGain, DSHeadphonesGain, DSMicrophoneGain, DSOutputGain)
```

<a id="sym-794169"></a>

## FWinDualShock::~FWinDualShock

Plugins/Runtime/Windows/WinDualShock/Source/WinDualShock/Private/WinDualShock.cpp, строка 116 · function

```
FWinDualShock::~FWinDualShock()
```

AST · строки 116–118

```
117 Пустое тело функции.
```

<a id="sym-794170"></a>

## FWinDualShock::GetThreadAffinity

Plugins/Runtime/Windows/WinDualShock/Source/WinDualShock/Private/WinDualShock.cpp, строка 120 · function

```
EInputDeviceThreadAffinity FWinDualShock::GetThreadAffinity() const
```

AST · строки 120–120

```
120 Возвращает EInputDeviceThreadAffinity::InputThreadSafe
```

<a id="sym-794171"></a>

## FWinDualShock::Tick

Plugins/Runtime/Windows/WinDualShock/Source/WinDualShock/Private/WinDualShock.cpp, строка 122 · function

```
void FWinDualShock::Tick(float DeltaTime)
```

AST · строки 122–124

```
123 Пустое тело функции.
```

<a id="sym-794172"></a>

## FWinDualShock::IsGamepadAttached

Plugins/Runtime/Windows/WinDualShock/Source/WinDualShock/Private/WinDualShock.cpp, строка 126 · function

```
bool FWinDualShock::IsGamepadAttached() const
```

Возвращает результат Controllers.IsGamepadAttached без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–129

```
128 Возвращает Controllers.IsGamepadAttached()
```

<a id="sym-794173"></a>

## FWinDualShock::SendControllerEvents

Plugins/Runtime/Windows/WinDualShock/Source/WinDualShock/Private/WinDualShock.cpp, строка 131 · function

```
void FWinDualShock::SendControllerEvents()
```

AST с фрагментами · строки 131–153

```
133 Цикл — for (int32 UserIndex = 0; UserIndex < SCE_USER_SERVICE_MAX_LOGIN_USERS; UserIndex++)
138   Если (Controllers.GetControllerTypeIdentifier(UserIndex) == ESonyControllerType::None)
140     Вызывает Controllers.RefreshControllerType(UserIndex)
144   Если (Controllers.GetControllerTypeIdentifier(UserIndex) != ESonyControllerType::None)
146     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS FInputDeviceScope InputScope(this, InputClassName, UserIndex, Controllers.GetControllerTypeIdentifierName(UserIndex));
148     Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS Controllers.SendControllerEvents(UserIndex, MessageHandler);
152 Вызывает UpdateAudioDevices()
```

<a id="sym-794174"></a>

## FWinDualShock::SetChannelValue

Plugins/Runtime/Windows/WinDualShock/Source/WinDualShock/Private/WinDualShock.cpp, строка 155 · function

```
void FWinDualShock::SetChannelValue(int32 ControllerId,FForceFeedbackChannelType ChannelType,float Value)
```

Передаёт управление Controllers.SetForceFeedbackChannelValue с аргументами ControllerId, ChannelType, Value. Сам вызов записан как отдельная инструкция.

AST · строки 155–158

```
157 Вызывает Controllers.SetForceFeedbackChannelValue(ControllerId, ChannelType, Value)
```

<a id="sym-794175"></a>

## FWinDualShock::SetChannelValues

Plugins/Runtime/Windows/WinDualShock/Source/WinDualShock/Private/WinDualShock.cpp, строка 160 · function

```
void FWinDualShock::SetChannelValues(int32 ControllerId,const FForceFeedbackValues & Values)
```

Передаёт управление Controllers.SetForceFeedbackChannelValues с аргументами ControllerId, Values. Сам вызов записан как отдельная инструкция.

AST · строки 160–163

```
162 Вызывает Controllers.SetForceFeedbackChannelValues(ControllerId, Values)
```

<a id="sym-794176"></a>

## FWinDualShock::SetMessageHandler

Plugins/Runtime/Windows/WinDualShock/Source/WinDualShock/Private/WinDualShock.cpp, строка 165 · function

```
void FWinDualShock::SetMessageHandler(const TSharedRef<FGenericApplicationMessageHandler> & InMessageHandler)
```

Выполняет присваивание MessageHandler из InMessageHandler. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 165–168

```
167 Записывает в MessageHandler значение InMessageHandler
```

<a id="sym-794177"></a>

## FWinDualShock::Exec

Plugins/Runtime/Windows/WinDualShock/Source/WinDualShock/Private/WinDualShock.cpp, строка 170 · function

```
bool FWinDualShock::Exec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 170–173

```
172 Возвращает false
```

<a id="sym-794178"></a>

## FWinDualShock::SetDeviceProperty

Plugins/Runtime/Windows/WinDualShock/Source/WinDualShock/Private/WinDualShock.cpp, строка 175 · function

```
void FWinDualShock::SetDeviceProperty(int32 ControllerId,const FInputDeviceProperty * Property)
```

Передаёт управление Controllers.SetDeviceProperty с аргументами ControllerId, Property. Сам вызов записан как отдельная инструкция.

AST · строки 175–178

```
177 Вызывает Controllers.SetDeviceProperty(ControllerId, Property)
```

<a id="sym-794179"></a>

## FWinDualShock::AddAudioDevice

Plugins/Runtime/Windows/WinDualShock/Source/WinDualShock/Private/WinDualShock.cpp, строка 180 · function

```
void FWinDualShock::AddAudioDevice(const FDeviceKey & DeviceKey,TSharedRef<IWinDualShockAudioDevice> Device)
```

AST · строки 180–186

```
182 Если (!DeviceMap.Contains(DeviceKey))
184   Вызывает DeviceMap.Add(DeviceKey, Device)
```

<a id="sym-794180"></a>

## FWinDualShock::GetAudioDevice

Plugins/Runtime/Windows/WinDualShock/Source/WinDualShock/Private/WinDualShock.cpp, строка 189 · function

```
TSharedRef<IWinDualShockAudioDevice> FWinDualShock::GetAudioDevice(const FDeviceKey & DeviceKey,LAMBDA && CreateDevice)
```

AST · строки 189–196

```
191 Если (!DeviceMap.Contains(DeviceKey))
193   Вызывает DeviceMap.Add(DeviceKey, CreateDevice())
195 Возвращает DeviceMap[DeviceKey]
```

<a id="sym-794181"></a>

## FWinDualShock::GetOutputGain

Plugins/Runtime/Windows/WinDualShock/Source/WinDualShock/Private/WinDualShock.cpp, строка 198 · function

```
float FWinDualShock::GetOutputGain()
```

Возвращает результат Controllers.GetOutputGain без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 198–201

```
200 Возвращает Controllers.GetOutputGain()
```

<a id="sym-794182"></a>

## FWinDualShock::GetContainerRegistryPath

Plugins/Runtime/Windows/WinDualShock/Source/WinDualShock/Private/WinDualShock.cpp, строка 203 · function

```
FString FWinDualShock::GetContainerRegistryPath(int32 UserIndex)
```

Возвращает результат Controllers.GetContainerRegistryPath с аргументами UserIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 203–206

```
205 Возвращает Controllers.GetContainerRegistryPath(UserIndex)
```

<a id="sym-794183"></a>

## FWinDualShock::UpdateAudioDevices

Plugins/Runtime/Windows/WinDualShock/Source/WinDualShock/Private/WinDualShock.cpp, строка 209 · function

```
void FWinDualShock::UpdateAudioDevices()
```

AST · строки 209–232

```
211 Объявляет — TArray<FDeviceKey> DevicesToDelete;
212 Перебор — for (auto& Device : DeviceMap)
214   Если (Device.Value->GetEndpointCount() == 0)
216     Вызывает DevicesToDelete.Add(Device.Key)
217     Переходит к следующей итерации — continue;
219   Если (Controllers.GetSupportsAudio(Device.Key.UserIndex))
221     Вызывает Device.Value->SetupAudio(Controllers.GetControllerTypeIdentifier(Device.Key.UserIndex))
223   Иначе
225     Вызывает Device.Value->TearDownAudio()
228 Перебор — for (FDeviceKey& Key : DevicesToDelete)
230   Вызывает DeviceMap.Remove(Key)
```

<a id="sym-794184"></a>

## FWinDualShockAudioDeviceImpl::FWinDualShockAudioDeviceImpl

Plugins/Runtime/Windows/WinDualShock/Source/WinDualShock/Private/WinDualShock.cpp, строка 248 · function

```
FWinDualShockAudioDeviceImpl::FWinDualShockAudioDeviceImpl(FWinDualShock * InInputDevice,const FDeviceKey & InDeviceKey)
```

AST · строки 248–251

```
249 Инициализирует — : IWinDualShockAudioDevice(InDeviceKey), InputDevice(InInputDevice)
250 Пустое тело функции.
```

<a id="sym-794185"></a>

## FWinDualShockAudioDeviceImpl::~FWinDualShockAudioDeviceImpl

Plugins/Runtime/Windows/WinDualShock/Source/WinDualShock/Private/WinDualShock.cpp, строка 253 · function

```
FWinDualShockAudioDeviceImpl::~FWinDualShockAudioDeviceImpl()
```

Передаёт управление TearDownAudioInternal без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 253–256

```
255 Вызывает TearDownAudioInternal()
```

<a id="sym-794186"></a>

## FWinDualShockAudioDeviceImpl::SetInputDevice

Plugins/Runtime/Windows/WinDualShock/Source/WinDualShock/Private/WinDualShock.cpp, строка 258 · function

```
void FWinDualShockAudioDeviceImpl::SetInputDevice(FWinDualShock * InInputDevice)
```

Выполняет присваивание InputDevice из InInputDevice. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 258–261

```
260 Записывает в InputDevice значение InInputDevice
```

<a id="sym-794187"></a>

## FWinDualShockAudioDeviceImpl::PushAudio

Plugins/Runtime/Windows/WinDualShock/Source/WinDualShock/Private/WinDualShock.cpp, строка 263 · function

```
void FWinDualShockAudioDeviceImpl::PushAudio(EWinDualShockPortType PortType,const TArrayView<const float> & InAudio,const int32 & NumChannels)
```

AST · строки 263–333

```
265 Если (InAudio.Num() == 0 || !bAudioIsSetup.load() || !InputDevice)
266   Завершает вызов без значения
268 Объявляет — float OutputGain = InputDevice->GetOutputGain();
269 Если (PortType == EWinDualShockPortType::PadSpeakers)
271   Если (!AudioDevice.IsStreamStarted() && AudioPadSpeakerBuffer->Count() >= EWinDualShockDefaults::NumFrames)
273     Если (AudioDevice.NumOutputChannels == 2)
274       Вызывает SubmitBuffer<2>()
275     Иначе
276       Вызывает SubmitBuffer<4>()
277     Вызывает AudioDevice.StartStream()
280   Вызывает check(NumChannels == 1 || NumChannels == 2)
281   Вызывает check(AudioPadSpeakerBuffer)
283   Если (NumChannels == 1)
286     Объявляет — const float* s = InAudio.GetData();
288     Цикл — for (int32 i = 0; i < InAudio.Num(); i++)
290       Объявляет — float left = *s;
291       Объявляет — float right = *s++;
292       Вызывает AudioPadSpeakerBuffer->Enqueue(left * OutputGain)
293       Вызывает AudioPadSpeakerBuffer->Enqueue(right * OutputGain)
296   Иначе
299     Объявляет — const float* s = InAudio.GetData();
300     Цикл — for (int32 i = 0; i < (InAudio.Num() / 2); i++)
302       Объявляет — float left = *s++;
303       Объявляет — float right = *s++;
304       Вызывает AudioPadSpeakerBuffer->Enqueue(left * OutputGain)
305       Вызывает AudioPadSpeakerBuffer->Enqueue(right * OutputGain)
309 Иначе
309   Если (PortType == EWinDualShockPortType::Vibration)
311     Если (!AudioDevice.IsStreamStarted() && AudioVibrationBuffer->Count() >= EWinDualShockDefaults::NumFrames)
313       Если (AudioDevice.NumOutputChannels == 2)
314         Вызывает SubmitBuffer<2>()
315       Иначе
316         Вызывает SubmitBuffer<4>()
317       Вызывает AudioDevice.StartStream()
320     Вызывает check(NumChannels == 2)
321     Вызывает check(AudioVibrationBuffer)
323     Объявляет — const float* s = InAudio.GetData();
324     Цикл — for (int32 i = 0; i < (InAudio.Num() / 2); i++)
326       Объявляет — float left = *s++;
327       Объявляет — float right = *s++;
329       Вызывает AudioVibrationBuffer->Enqueue(left * OutputGain)
330       Вызывает AudioVibrationBuffer->Enqueue(right * OutputGain)
```

<a id="sym-794188"></a>

## FWinDualShockAudioDeviceImpl::SubmitBuffer

Plugins/Runtime/Windows/WinDualShock/Source/WinDualShock/Private/WinDualShock.cpp, строка 336 · function

```
void FWinDualShockAudioDeviceImpl::SubmitBuffer()
```

AST · строки 336–363

```
338 Объявляет — float value;
339 Объявляет — float* pOutput = AudioDevice.OutputBuffer.GetData();
341 Цикл — for (int32 frame = 0; frame < EWinDualShockDefaults::NumFrames; frame++)
343   Записывает в value значение 0
344   Вызывает AudioPadSpeakerBuffer->Dequeue(value)
345   Записывает в *pOutput++ значение value
347   Записывает в value значение 0
348   Вызывает AudioPadSpeakerBuffer->Dequeue(value)
349   Записывает в *pOutput++ значение value
351   Если (channels == 4)
353     Записывает в value значение 0
354     Вызывает AudioVibrationBuffer->Dequeue(value)
355     Записывает в *pOutput++ значение value
357     Записывает в value значение 0
358     Вызывает AudioVibrationBuffer->Dequeue(value)
359     Записывает в *pOutput++ значение value
362 Вызывает AudioDevice.SubmitBuffer(CallbackInfo)
```

<a id="sym-794189"></a>

## FWinDualShockAudioDeviceImpl::SetupAudio

Plugins/Runtime/Windows/WinDualShock/Source/WinDualShock/Private/WinDualShock.cpp, строка 365 · function

```
void FWinDualShockAudioDeviceImpl::SetupAudio(ESonyControllerType ControllerType)
```

AST · строки 365–442

```
367 Если (bAudioIsSetup.load() || !InputDevice)
369   Завершает вызов без значения
372 Объявляет — FString RegPath = InputDevice->GetContainerRegistryPath(DeviceKey.UserIndex);
373 Если (RegPath.IsEmpty())
375   Объявляет — static bool bWarningShown = false;
376   Если (!bWarningShown)
378     Вызывает UE_LOGF(LogWinDualShock, Warning, "This version of libscepad doesn't provide a registry container query API, no audio will be setup.")
379     Записывает в bWarningShown значение true
381   Завершает вызов без значения
384 Объявляет — HKEY hRegKey;
385 Если (RegOpenKeyEx(HKEY_LOCAL_MACHINE, FTCHARToWChar(*RegPath).Get(), 0, KEY_QUERY_VALUE, &hRegKey) != ERROR_SUCCESS)
387   Вызывает UE_LOGF(LogWinDualShock, Warning, "Could not query registry.")
388   Завершает вызов без значения
391 Объявляет — FString OutputDeviceId, InputDeviceId;
393 Объявляет — int32 ValueIndex = 0;
395 Тело цикла — do
397   Объявляет — DWORD ValueNameLength = 2048;
398   Объявляет — WCHAR ValueName[2048];
400   Объявляет — auto res = RegEnumValue(hRegKey, ValueIndex++, ValueName, &ValueNameLength, NULL, NULL, NULL, NULL);
402   Если (res != ERROR_SUCCESS)
404     Выходит из ближайшего цикла или switch — break;
407   Объявляет — FString Key = WCHAR_TO_TCHAR(ValueName);
408   Объявляет — FString Prefix = TEXT("SWD\\MMDEVAPI\\");
410   Если (Key.StartsWith(TEXT("SWD\\MMDEVAPI\\{0.0.0.00000000}")))
412     Записывает в OutputDeviceId значение Key.RightChop(Prefix.Len())
414   Иначе
414     Если (Key.StartsWith(TEXT("SWD\\MMDEVAPI\\{0.0.1.00000000}")))
416       Записывает в InputDeviceId значение Key.RightChop(Prefix.Len())
419   Если (!OutputDeviceId.IsEmpty() && !InputDeviceId.IsEmpty())
420     Выходит из ближайшего цикла или switch — break;
395 Условие продолжения — (ValueIndex < 256)
424 Вызывает RegCloseKey(hRegKey)
426 Если (OutputDeviceId.IsEmpty() || InputDeviceId.IsEmpty())
428   Вызывает UE_LOGF(LogWinDualShock, Warning, "Couldn't locate device id for user=%d", DeviceKey.UserIndex)
431 Если (!AudioDevice.Initialize(OutputDeviceId, ControllerType))
433   Вызывает UE_LOGF(LogWinDualShock, Warning, "Could not initialize audio for user=%d", DeviceKey.UserIndex)
434   Завершает вызов без значения
437 Объявляет — uint32 NumOutputChannels = AudioDevice.NumOutputChannels;
438 Записывает в CallbackInfo.Context значение this
439 Записывает в AudioPadSpeakerBuffer значение new TCircularQueue<float>(EWinDualShockDefaults::NumFrames * NumOutputChannels * EWinDualShockDefaults::QueueDepth + 1)
440 Записывает в AudioVibrationBuffer значение new TCircularQueue<float>(EWinDualShockDefaults::NumFrames * NumOutputChannels * EWinDualShockDefaults::QueueDepth + 1)
441 Вызывает bAudioIsSetup.store(true, std::memory_order_release)
```

<a id="sym-794190"></a>

## FWinDualShockAudioDeviceImpl::TearDownAudio

Plugins/Runtime/Windows/WinDualShock/Source/WinDualShock/Private/WinDualShock.cpp, строка 444 · function

```
void FWinDualShockAudioDeviceImpl::TearDownAudio()
```

Передаёт управление TearDownAudioInternal без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 444–447

```
446 Вызывает TearDownAudioInternal()
```

<a id="sym-794191"></a>

## FWinDualShockAudioDeviceImpl::FXAudio2VoiceCallback::FXAudio2VoiceCallback

Plugins/Runtime/Windows/WinDualShock/Source/WinDualShock/Private/WinDualShock.cpp, строка 458 · function

```
FWinDualShockAudioDeviceImpl::FXAudio2VoiceCallback::FXAudio2VoiceCallback()
```

AST · строки 458–458

```
458 Пустое тело функции.
```

<a id="sym-794192"></a>

## FWinDualShockAudioDeviceImpl::FXAudio2VoiceCallback::~FXAudio2VoiceCallback

Plugins/Runtime/Windows/WinDualShock/Source/WinDualShock/Private/WinDualShock.cpp, строка 459 · function

```
FWinDualShockAudioDeviceImpl::FXAudio2VoiceCallback::~FXAudio2VoiceCallback()
```

AST · строки 459–459

```
459 Пустое тело функции.
```

<a id="sym-794193"></a>

## FWinDualShockAudioDeviceImpl::FXAudio2VoiceCallback::OnVoiceProcessingPassStart

Plugins/Runtime/Windows/WinDualShock/Source/WinDualShock/Private/WinDualShock.cpp, строка 462 · function

```
void STDCALL FWinDualShockAudioDeviceImpl::FXAudio2VoiceCallback::OnVoiceProcessingPassStart(UINT32 BytesRequired)
```

AST · строки 462–462

```
462 Пустое тело функции.
```

<a id="sym-794194"></a>

## FWinDualShockAudioDeviceImpl::FXAudio2VoiceCallback::OnVoiceProcessingPassEnd

Plugins/Runtime/Windows/WinDualShock/Source/WinDualShock/Private/WinDualShock.cpp, строка 463 · function

```
void STDCALL FWinDualShockAudioDeviceImpl::FXAudio2VoiceCallback::OnVoiceProcessingPassEnd()
```

AST · строки 463–463

```
463 Пустое тело функции.
```

<a id="sym-794195"></a>

## FWinDualShockAudioDeviceImpl::FXAudio2VoiceCallback::OnStreamEnd

Plugins/Runtime/Windows/WinDualShock/Source/WinDualShock/Private/WinDualShock.cpp, строка 464 · function

```
void STDCALL FWinDualShockAudioDeviceImpl::FXAudio2VoiceCallback::OnStreamEnd()
```

AST · строки 464–464

```
464 Пустое тело функции.
```

<a id="sym-794196"></a>

## FWinDualShockAudioDeviceImpl::FXAudio2VoiceCallback::OnBufferStart

Plugins/Runtime/Windows/WinDualShock/Source/WinDualShock/Private/WinDualShock.cpp, строка 465 · function

```
void STDCALL FWinDualShockAudioDeviceImpl::FXAudio2VoiceCallback::OnBufferStart(void * BufferContext)
```

AST · строки 465–465

```
465 Пустое тело функции.
```

<a id="sym-794197"></a>

## FWinDualShockAudioDeviceImpl::FXAudio2VoiceCallback::OnLoopEnd

Plugins/Runtime/Windows/WinDualShock/Source/WinDualShock/Private/WinDualShock.cpp, строка 466 · function

```
void STDCALL FWinDualShockAudioDeviceImpl::FXAudio2VoiceCallback::OnLoopEnd(void * BufferContext)
```

AST · строки 466–466

```
466 Пустое тело функции.
```

<a id="sym-794198"></a>

## FWinDualShockAudioDeviceImpl::FXAudio2VoiceCallback::OnVoiceError

Plugins/Runtime/Windows/WinDualShock/Source/WinDualShock/Private/WinDualShock.cpp, строка 467 · function

```
void STDCALL FWinDualShockAudioDeviceImpl::FXAudio2VoiceCallback::OnVoiceError(void * BufferContext,HRESULT Error)
```

AST · строки 467–467

```
467 Пустое тело функции.
```

<a id="sym-794199"></a>

## FWinDualShockAudioDeviceImpl::FXAudio2VoiceCallback::OnBufferEnd

Plugins/Runtime/Windows/WinDualShock/Source/WinDualShock/Private/WinDualShock.cpp, строка 469 · function

```
void STDCALL FWinDualShockAudioDeviceImpl::FXAudio2VoiceCallback::OnBufferEnd(void * BufferContext)
```

AST · строки 469–478

```
471 Объявляет — FCallbackInfo* ud = (FCallbackInfo*)BufferContext;
472 Объявляет — FWinDualShockAudioDeviceImpl* us = ud->Context;
474 Если (us->AudioDevice.NumOutputChannels == 2)
475   Вызывает us->SubmitBuffer<2>()
476 Иначе
477   Вызывает us->SubmitBuffer<4>()
```

<a id="sym-794200"></a>

## FWinDualShockAudioDeviceImpl::FXAudio2Device::Initialize

Plugins/Runtime/Windows/WinDualShock/Source/WinDualShock/Private/WinDualShock.cpp, строка 484 · function

```
bool FWinDualShockAudioDeviceImpl::FXAudio2Device::Initialize(const FString & OutputDeviceId,ESonyControllerType ControllerType)
```

AST · строки 484–559

```
486 Объявляет — HRESULT hr;
487 Записывает в hr значение XAudio2Create(&Context, 0, XAUDIO2_DEFAULT_PROCESSOR)
488 Если (FAILED(hr))
490   Если (hr != LastInitFailureHr)
492     Вызывает UE_LOGF(LogWinDualShock, Warning, "Could not create XAudio2 instance hr:%x", hr)
493     Записывает в LastInitFailureHr значение hr
495   Вызывает Shutdown()
496   Возвращает false
499 Записывает в NumOutputChannels значение ControllerType == ESonyControllerType::DualSense ? 4 : 2
500 Записывает в hr значение Context->CreateMasteringVoice( &MasterVoice, NumOutputChannels, EWinDualShockDefaults::SampleRate, 0, TCHAR_TO_WCHAR(*OutputDeviceId), nullptr, AudioCategory_GameEffects )
509 Если (FAILED(hr))
511   Если (hr != LastInitFailureHr)
513     Вызывает UE_LOGF(LogWinDualShock, Warning, "Could not create XAudio2 mastering voice hr:%x", hr)
514     Записывает в LastInitFailureHr значение hr
516   Вызывает Shutdown()
517   Возвращает false
520 Записывает в hr значение Context->StartEngine()
521 Если (FAILED(hr))
523   Если (hr != LastInitFailureHr)
525     Вызывает UE_LOGF(LogWinDualShock, Warning, "Could not start XAudio2 engine hr:%x", hr)
526     Записывает в LastInitFailureHr значение hr
528   Вызывает Shutdown()
529   Возвращает false
532 Объявляет — WAVEFORMATEX Format = { 0 };
533 Записывает в Format.nChannels значение NumOutputChannels
534 Записывает в Format.nSamplesPerSec значение EWinDualShockDefaults::SampleRate
535 Записывает в Format.wFormatTag значение WAVE_FORMAT_IEEE_FLOAT
536 Записывает в Format.nAvgBytesPerSec значение Format.nSamplesPerSec * sizeof(float) * Format.nChannels
537 Записывает в Format.nBlockAlign значение sizeof(float) * Format.nChannels
538 Записывает в Format.wBitsPerSample значение sizeof(float) * 8
539 Записывает в hr значение Context->CreateSourceVoice( &SourceVoice, &Format, XAUDIO2_VOICE_NOPITCH, XAUDIO2_DEFAULT_FREQ_RATIO, &OutputVoiceCallback)
545 Если (FAILED(hr))
547   Если (hr != LastInitFailureHr)
549     Вызывает UE_LOGF(LogWinDualShock, Warning, "Could not create XAudio2 source voice hr:%x", hr)
550     Записывает в LastInitFailureHr значение hr
552   Вызывает Shutdown()
553   Возвращает false
556 Вызывает OutputBuffer.SetNumZeroed(EWinDualShockDefaults::NumFrames * NumOutputChannels)
558 Возвращает true
```

<a id="sym-794201"></a>

## FWinDualShockAudioDeviceImpl::FXAudio2Device::Shutdown

Plugins/Runtime/Windows/WinDualShock/Source/WinDualShock/Private/WinDualShock.cpp, строка 561 · function

```
void FWinDualShockAudioDeviceImpl::FXAudio2Device::Shutdown()
```

AST · строки 561–590

```
563 Если (Context)
565   Вызывает Context->StopEngine()
567 Если (SourceVoice)
569   Вызывает SourceVoice->DestroyVoice()
570   Записывает в SourceVoice значение nullptr
572 Если (MasterVoice)
574   Вызывает MasterVoice->DestroyVoice()
575   Записывает в MasterVoice значение nullptr
577 Вызывает SAFE_RELEASE(Context)
579 Если (XAudio2Dll)
581   Если (!FreeLibrary(XAudio2Dll))
583     Вызывает UE_LOGF(LogAudioMixer, Warning, "FXAudio2Device failed to free XAudio2 Dll")
586   Записывает в XAudio2Dll значение nullptr
589 Записывает в bStreamStarted значение false
```

<a id="sym-794202"></a>

## FWinDualShockAudioDeviceImpl::FXAudio2Device::SubmitBuffer

Plugins/Runtime/Windows/WinDualShock/Source/WinDualShock/Private/WinDualShock.cpp, строка 592 · function

```
void FWinDualShockAudioDeviceImpl::FXAudio2Device::SubmitBuffer(FCallbackInfo & InCallbackInfo) const
```

AST · строки 592–606

```
594 Объявляет — XAUDIO2_BUFFER XAudio2Buffer = { 0 };
595 Записывает в XAudio2Buffer.AudioBytes значение EWinDualShockDefaults::NumFrames * NumOutputChannels * sizeof(float)
596 Записывает в XAudio2Buffer.pAudioData значение (const BYTE*)OutputBuffer.GetData()
597 Записывает в XAudio2Buffer.pContext значение &InCallbackInfo
600 Объявляет — HRESULT hr;
601 Записывает в hr значение SourceVoice->SubmitSourceBuffer(&XAudio2Buffer)
602 Если (FAILED(hr))
604   Вызывает UE_LOGF(LogAudioMixer, Warning, "SubmitSourceBuffer failed %x", hr)
```

<a id="sym-794203"></a>

## FWinDualShockAudioDeviceImpl::FXAudio2Device::StartStream

Plugins/Runtime/Windows/WinDualShock/Source/WinDualShock/Private/WinDualShock.cpp, строка 608 · function

```
void FWinDualShockAudioDeviceImpl::FXAudio2Device::StartStream()
```

AST · строки 608–615

```
610 Если (!bStreamStarted)
612   Записывает в bStreamStarted значение true
613   Вызывает SourceVoice->Start()
```

<a id="sym-794204"></a>

## FWinDualShockAudioDeviceImpl::FXAudio2Device::IsStreamStarted

Plugins/Runtime/Windows/WinDualShock/Source/WinDualShock/Private/WinDualShock.cpp, строка 617 · function

```
bool FWinDualShockAudioDeviceImpl::FXAudio2Device::IsStreamStarted() const
```

AST · строки 617–620

```
619 Возвращает bStreamStarted
```

<a id="sym-794205"></a>

## FWinDualShockAudioDeviceImpl::FXAudio2Device::IsInitialized

Plugins/Runtime/Windows/WinDualShock/Source/WinDualShock/Private/WinDualShock.cpp, строка 622 · function

```
bool FWinDualShockAudioDeviceImpl::FXAudio2Device::IsInitialized() const
```

Результат определяет оператор != для левого операнда Context и правого операнда nullptr.

AST · строки 622–625

```
624 Возвращает Context != nullptr
```

<a id="sym-794206"></a>

## FWinDualShockAudioDeviceImpl::TearDownAudioInternal

Plugins/Runtime/Windows/WinDualShock/Source/WinDualShock/Private/WinDualShock.cpp, строка 651 · function

```
void FWinDualShockAudioDeviceImpl::TearDownAudioInternal()
```

AST · строки 651–673

```
653 Если (bAudioIsSetup.load())
655   Вызывает bAudioIsSetup.store(false, std::memory_order_release)
656   Если (AudioDevice.IsInitialized())
658     Вызывает AudioDevice.Shutdown()
661   Если (AudioPadSpeakerBuffer)
663     Операция — delete AudioPadSpeakerBuffer
664     Записывает в AudioPadSpeakerBuffer значение NULL
667   Если (AudioVibrationBuffer)
669     Операция — delete AudioVibrationBuffer
670     Записывает в AudioVibrationBuffer значение NULL
```

<a id="sym-794207"></a>

## FExternalDualShockEndpointFactory::FExternalDualShockEndpointFactory

Plugins/Runtime/Windows/WinDualShock/Source/WinDualShock/Private/WinDualShock.cpp, строка 680 · function

```
FExternalDualShockEndpointFactory::FExternalDualShockEndpointFactory(TMap<FDeviceKey,TSharedRef<FWinDualShockAudioDeviceImpl>> & InEarlyDeviceMap)
```

AST · строки 680–683

```
681 Инициализирует — : EarlyDeviceMap(InEarlyDeviceMap)
682 Пустое тело функции.
```

<a id="sym-794208"></a>

## FExternalDualShockEndpointFactory::Register

Plugins/Runtime/Windows/WinDualShock/Source/WinDualShock/Private/WinDualShock.cpp, строка 685 · function

```
void FExternalDualShockEndpointFactory::Register()
```

AST · строки 685–689

```
687 Вызывает IAudioEndpointFactory::RegisterEndpointType(this)
688 Записывает в bIsImplemented значение true
```

<a id="sym-794209"></a>

## FExternalDualShockEndpointFactory::~FExternalDualShockEndpointFactory

Plugins/Runtime/Windows/WinDualShock/Source/WinDualShock/Private/WinDualShock.cpp, строка 691 · function

```
FExternalDualShockEndpointFactory::~FExternalDualShockEndpointFactory()
```

Передаёт управление IAudioEndpointFactory::UnregisterEndpointType с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 691–694

```
693 Вызывает IAudioEndpointFactory::UnregisterEndpointType(this)
```

<a id="sym-794210"></a>

## FExternalDualShockEndpointFactory::GetEndpointTypeName

Plugins/Runtime/Windows/WinDualShock/Source/WinDualShock/Private/WinDualShock.cpp, строка 696 · function

```
FName FExternalDualShockEndpointFactory::GetEndpointTypeName()
```

AST · строки 696–713

```
698 Если (PortType == EWinDualShockPortType::Vibration)
700   Объявляет — static FName VibrationPortName = TEXT("Vibration Output");
701   Возвращает VibrationPortName
703 Иначе
703   Если (PortType == EWinDualShockPortType::PadSpeakers)
705     Объявляет — static FName PadSpeakersPortName = TEXT("Pad Speaker Output");
706     Возвращает PadSpeakersPortName
708   Иначе
710     Вызывает checkNoEntry()
711     Возвращает FName()
```

<a id="sym-794211"></a>

## FExternalDualShockEndpointFactory::CreateNewEndpointInstance

Plugins/Runtime/Windows/WinDualShock/Source/WinDualShock/Private/WinDualShock.cpp, строка 715 · function

```
TUniquePtr<IAudioEndpoint> FExternalDualShockEndpointFactory::CreateNewEndpointInstance(const FAudioPluginInitializationParams & InitInfo,const IAudioEndpointSettingsProxy & InitialSettings)
```

AST · строки 715–731

```
717 Объявляет — const FDualShockExternalEndpointSettings& Settings = DowncastSoundfieldRef<const FDualShockExternalEndpointSettings>(InitialSettings);
718 Объявляет — FDeviceKey DeviceKey = { InitInfo.AudioDevicePtr->DeviceID, Settings.ControllerIndex };
719 Объявляет — auto AudioDeviceCreateFn = [this, DeviceKey]() { return MakeShareable(new FWinDualShockAudioDeviceImpl(InputDevice, DeviceKey)); };
723 Объявляет — TSharedRef<IWinDualShockAudioDevice> Device = InputDevice ? InputDevice->GetAudioDevice(DeviceKey, AudioDeviceCreateFn) : GetEarlyAudioDevice(DeviceKey, AudioDeviceCreateFn);
725 Объявляет — FExternalWinDualShockEndpoint<PortType>* Endpoint = new FExternalWinDualShockEndpoint<PortType>(Device);
726 Если (!Endpoint->IsEndpointAllowed())
728   Вызывает UE_LOGF(LogWinDualShock, Warning, "Only one instance of %ls endpoint submit is allowed.  Additional instances ignored.", *GetEndpointTypeName().ToString())
730 Возвращает TUniquePtr<IAudioEndpoint>(Endpoint)
```

<a id="sym-794212"></a>

## FExternalDualShockEndpointFactory::CreateNewEndpointInstance::__anonb5bd47600202

Plugins/Runtime/Windows/WinDualShock/Source/WinDualShock/Private/WinDualShock.cpp, строка 720 · function

```
FExternalDualShockEndpointFactory::CreateNewEndpointInstance::__anonb5bd47600202()
```

Лямбда AST · строки 720–722

```
719 Захват лямбды — [this, DeviceKey]
721 Возвращает MakeShareable(new FWinDualShockAudioDeviceImpl(InputDevice, DeviceKey))
```

<a id="sym-794213"></a>

## FExternalDualShockEndpointFactory::GetCustomSettingsClass

Plugins/Runtime/Windows/WinDualShock/Source/WinDualShock/Private/WinDualShock.cpp, строка 733 · function

```
UClass * FExternalDualShockEndpointFactory::GetCustomSettingsClass() const
```

Возвращает результат UDualShockExternalEndpointSettings::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 733–736

```
735 Возвращает UDualShockExternalEndpointSettings::StaticClass()
```

<a id="sym-794214"></a>

## FExternalDualShockEndpointFactory::GetDefaultSettings

Plugins/Runtime/Windows/WinDualShock/Source/WinDualShock/Private/WinDualShock.cpp, строка 739 · function

```
const UAudioEndpointSettingsBase * FExternalDualShockEndpointFactory::GetDefaultSettings() const
```

AST · строки 739–742

```
741 Возвращает GetDefault<UDualShockExternalEndpointSettings>()
```

<a id="sym-794215"></a>

## FExternalDualShockEndpointFactory::SetInputDevice

Plugins/Runtime/Windows/WinDualShock/Source/WinDualShock/Private/WinDualShock.cpp, строка 744 · function

```
void FExternalDualShockEndpointFactory::SetInputDevice(FWinDualShock * InInputDevice)
```

Выполняет присваивание InputDevice из InInputDevice. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 744–747

```
746 Записывает в InputDevice значение InInputDevice
```

<a id="sym-794216"></a>

## FExternalDualShockEndpointFactory::GetEarlyAudioDevice

Plugins/Runtime/Windows/WinDualShock/Source/WinDualShock/Private/WinDualShock.cpp, строка 751 · function

```
TSharedRef<IWinDualShockAudioDevice> FExternalDualShockEndpointFactory::GetEarlyAudioDevice(const FDeviceKey & DeviceKey,LAMBDA && CreateDevice)
```

AST · строки 751–758

```
753 Если (!EarlyDeviceMap.Contains(DeviceKey))
755   Вызывает EarlyDeviceMap.Add(DeviceKey, CreateDevice())
757 Возвращает EarlyDeviceMap[DeviceKey]
```

<a id="sym-794217"></a>

## FWinDualShockPlugin::FWinDualShockPlugin

Plugins/Runtime/Windows/WinDualShock/Source/WinDualShock/Private/WinDualShock.cpp, строка 777 · function

```
FWinDualShockPlugin::FWinDualShockPlugin()
```

AST · строки 777–780

```
778 Инициализирует — : PadSpeakerEndpoint(EarlyDeviceMap), VibrationEndpoint(EarlyDeviceMap)
779 Пустое тело функции.
```

<a id="sym-794218"></a>

## FWinDualShockPlugin::~FWinDualShockPlugin

Plugins/Runtime/Windows/WinDualShock/Source/WinDualShock/Private/WinDualShock.cpp, строка 782 · function

```
FWinDualShockPlugin::~FWinDualShockPlugin()
```

AST · строки 782–784

```
783 Пустое тело функции.
```

<a id="sym-794219"></a>

## FWinDualShockPlugin::StartupModule

Plugins/Runtime/Windows/WinDualShock/Source/WinDualShock/Private/WinDualShock.cpp, строка 786 · function

```
void FWinDualShockPlugin::StartupModule()
```

AST · строки 786–797

```
788 Вызывает IInputDeviceModule::StartupModule()
792 Если (FGenericPlatformMisc::IsPreferredInputDevice(GetPreferredDeviceAPIString()))
794   Вызывает PadSpeakerEndpoint.Register()
795   Вызывает VibrationEndpoint.Register()
```

<a id="sym-794220"></a>

## FWinDualShockPlugin::CreateInputDevice

Plugins/Runtime/Windows/WinDualShock/Source/WinDualShock/Private/WinDualShock.cpp, строка 800 · function

```
TSharedPtr<class IInputDevice> FWinDualShockPlugin::CreateInputDevice(const TSharedRef<FGenericApplicationMessageHandler> & InMessageHandler)
```

AST · строки 800–817

```
802 Ветка препроцессора — #if DUALSHOCK4_SUPPORT
803   Объявляет — FWinDualShock* InputDevice = new FWinDualShock(InMessageHandler);
804   Вызывает PadSpeakerEndpoint.SetInputDevice(InputDevice)
805   Вызывает VibrationEndpoint.SetInputDevice(InputDevice)
807   Перебор — for (auto& Device : EarlyDeviceMap)
809     Вызывает Device.Value->SetInputDevice(InputDevice)
810     Вызывает InputDevice->AddAudioDevice(Device.Key, Device.Value)
812   Вызывает EarlyDeviceMap.Reset()
813   Возвращает TSharedPtr< class IInputDevice >(InputDevice)
814   Ветка препроцессора — #else
815     Возвращает TSharedPtr< class IInputDevice >(nullptr)
```

<a id="sym-794221"></a>

## FWinDualShockPlugin::GetPreferredDeviceAPIString

Plugins/Runtime/Windows/WinDualShock/Source/WinDualShock/Private/WinDualShock.cpp, строка 819 · function

```
const TCHAR * FWinDualShockPlugin::GetPreferredDeviceAPIString() const
```

AST · строки 819–823

```
821 Объявляет — static const TCHAR* APIName = TEXT("WinDualShock");
822 Возвращает APIName
```

<a id="sym-794222"></a>

## FDeviceKey::operator ==

Plugins/Runtime/Windows/WinDualShock/Source/WinDualShock/Private/WinDualShock.h, строка 35 · function

```
bool FDeviceKey::operator ==(const FDeviceKey & Other) const
```

AST · строки 35–38

```
37 Возвращает DeviceID == Other.DeviceID && UserIndex == Other.UserIndex
```

<a id="sym-794223"></a>

## GetTypeHash

Plugins/Runtime/Windows/WinDualShock/Source/WinDualShock/Private/WinDualShock.h, строка 41 · function

```
uint32 GetTypeHash(const FDeviceKey & InKey)
```

Возвращает результат HashCombine с аргументами InKey.DeviceID, InKey.UserIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает HashCombine(InKey.DeviceID, InKey.UserIndex)
```

<a id="sym-794224"></a>

## IWinDualShockAudioDevice::IWinDualShockAudioDevice

Plugins/Runtime/Windows/WinDualShock/Source/WinDualShock/Private/WinDualShock.h, строка 55 · function

```
IWinDualShockAudioDevice::IWinDualShockAudioDevice(const FDeviceKey & InDeviceKey)
```

AST · строки 55–58

```
56 Инициализирует — : DeviceKey(InDeviceKey)
57 Пустое тело функции.
```

<a id="sym-794225"></a>

## IWinDualShockAudioDevice::SetupAudio

Plugins/Runtime/Windows/WinDualShock/Source/WinDualShock/Private/WinDualShock.h, строка 63 · prototype

```
void IWinDualShockAudioDevice::SetupAudio(ESonyControllerType ControllerType)
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-794226"></a>

## IWinDualShockAudioDevice::TearDownAudio

Plugins/Runtime/Windows/WinDualShock/Source/WinDualShock/Private/WinDualShock.h, строка 68 · prototype

```
void IWinDualShockAudioDevice::TearDownAudio()
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-794227"></a>

## IWinDualShockAudioDevice::PushAudio

Plugins/Runtime/Windows/WinDualShock/Source/WinDualShock/Private/WinDualShock.h, строка 73 · prototype

```
void IWinDualShockAudioDevice::PushAudio(EWinDualShockPortType PortType,const TArrayView<const float> & InAudio,const int32 & NumChannels)
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-794228"></a>

## IWinDualShockAudioDevice::AddEndpoint

Plugins/Runtime/Windows/WinDualShock/Source/WinDualShock/Private/WinDualShock.h, строка 79 · function

```
bool IWinDualShockAudioDevice::AddEndpoint(EWinDualShockPortType PortType)
```

AST · строки 79–83

```
81 Объявляет — int PreviousCount = EndpointCount[PortType]++;
82 Возвращает PreviousCount == 0
```

<a id="sym-794229"></a>

## IWinDualShockAudioDevice::RemoveEndpoint

Plugins/Runtime/Windows/WinDualShock/Source/WinDualShock/Private/WinDualShock.h, строка 84 · function

```
void IWinDualShockAudioDevice::RemoveEndpoint(EWinDualShockPortType PortType)
```

AST · строки 84–87

```
86 Операция — EndpointCount[PortType]--
```

<a id="sym-794230"></a>

## IWinDualShockAudioDevice::GetEndpointCount

Plugins/Runtime/Windows/WinDualShock/Source/WinDualShock/Private/WinDualShock.h, строка 88 · function

```
int IWinDualShockAudioDevice::GetEndpointCount() const
```

AST · строки 88–92

```
90 Операция — static_assert(WinDualShockPortType_Count == 2);
91 Возвращает EndpointCount[0] + EndpointCount[1]
```

<a id="sym-794231"></a>

## IWinDualShockAudioDevice::GetDeviceKey

Plugins/Runtime/Windows/WinDualShock/Source/WinDualShock/Private/WinDualShock.h, строка 94 · function

```
FDeviceKey IWinDualShockAudioDevice::GetDeviceKey() const
```

AST · строки 94–97

```
96 Возвращает DeviceKey
```

<a id="sym-794232"></a>

## FWinDualShockControllers::FWinDualShockControllers

Plugins/Runtime/Windows/WinDualShock/Source/WinDualShock/Private/WinDualShockControllers.h, строка 21 · function

```
FWinDualShockControllers::FWinDualShockControllers()
```

AST · строки 21–24

```
22 Инициализирует — : FPlatformControllers()
23 Пустое тело функции.
```

<a id="sym-794233"></a>

## FWinDualShockControllers::~FWinDualShockControllers

Plugins/Runtime/Windows/WinDualShock/Source/WinDualShock/Private/WinDualShockControllers.h, строка 26 · prototype

```
FWinDualShockControllers::~FWinDualShockControllers()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-794234"></a>

## FWinDualShockControllers::SetAudioGain

Plugins/Runtime/Windows/WinDualShock/Source/WinDualShock/Private/WinDualShockControllers.h, строка 28 · function

```
void FWinDualShockControllers::SetAudioGain(float InPadSpeakerGain,float InHeadphonesGain,float InMicrophoneGain,float InOutputGain)
```

AST · строки 28–38

```
30 Записывает в PadSpeakerGain значение InPadSpeakerGain
31 Записывает в HeadphonesGain значение InHeadphonesGain
32 Записывает в MicrophoneGain значение InMicrophoneGain
33 Записывает в OutputGain значение InOutputGain
34 Цикл — for (int32 UserIndex = 0; UserIndex < SCE_USER_SERVICE_MAX_LOGIN_USERS; UserIndex++)
36   Записывает в bGainChanged[UserIndex] значение true
```

<a id="sym-794235"></a>

## FWinDualShockControllers::GetOutputGain

Plugins/Runtime/Windows/WinDualShock/Source/WinDualShock/Private/WinDualShockControllers.h, строка 40 · function

```
float FWinDualShockControllers::GetOutputGain()
```

AST · строки 40–43

```
42 Возвращает OutputGain
```

<a id="sym-794236"></a>

## FWinDualShockControllers::GetSupportsAudio

Plugins/Runtime/Windows/WinDualShock/Source/WinDualShock/Private/WinDualShockControllers.h, строка 45 · function

```
bool FWinDualShockControllers::GetSupportsAudio(int32 UserIndex) const
```

Возвращает результат индексирования bSupportsAudio значением UserIndex. Проверка допустимости индекса внутри оператора [] зависит от типа bSupportsAudio.

AST · строки 45–48

```
47 Возвращает bSupportsAudio[UserIndex]
```

<a id="sym-794237"></a>

## FWinDualShockControllers::RefreshControllerType

Plugins/Runtime/Windows/WinDualShock/Source/WinDualShock/Private/WinDualShockControllers.h, строка 50 · function

```
void FWinDualShockControllers::RefreshControllerType(int32 UserIndex)
```

AST · строки 50–53

```
52 Записывает в ControllerTypeIdentifiers[UserIndex] значение GetControllerType(UserIndex)
```

<a id="sym-794238"></a>

## FWinDualShockControllers::OwnsMostRecentlyUsedDevice

Plugins/Runtime/Windows/WinDualShock/Source/WinDualShock/Private/WinDualShockControllers.h, строка 59 · function

```
bool FWinDualShockControllers::OwnsMostRecentlyUsedDevice(int32 ControllerId) const
```

AST · строки 59–82

```
62 Объявляет — const FPlatformUserId UserId = IPlatformInputDeviceMapper::Get().GetPlatformUserForUserIndex(ControllerId);
63 Объявляет — UInputDeviceSubsystem* DeviceSubsystem = UInputDeviceSubsystem::Get();
64 Вызывает check(DeviceSubsystem)
65 Объявляет — const FInputDeviceId MostRecentDevice = DeviceSubsystem->GetMostRecentlyUsedInputDeviceId(UserId);
68 Цикл — for (int32 UserIndex=0; UserIndex < SCE_USER_SERVICE_MAX_LOGIN_USERS; ++UserIndex)
70   Объявляет — const FControllerState& ControllerState = ControllerStates[UserIndex];
74   Объявляет — const FInputDeviceId OurDeviceId = InternalDeviceIdMappings.FindDeviceId(ControllerState.Handle);
75   Если (OurDeviceId == MostRecentDevice)
77     Возвращает true
81 Возвращает false
```

<a id="sym-794239"></a>

## FWinDualShockControllers::SetForceFeedbackChannelValue

Plugins/Runtime/Windows/WinDualShock/Source/WinDualShock/Private/WinDualShockControllers.h, строка 84 · function

```
void FWinDualShockControllers::SetForceFeedbackChannelValue(int32 ControllerId,FForceFeedbackChannelType ChannelType,float Value)
```

AST · строки 84–93

```
87 Если (!OwnsMostRecentlyUsedDevice(ControllerId))
89   Завершает вызов без значения
92 Вызывает FPlatformControllers::SetForceFeedbackChannelValue(ControllerId, ChannelType, Value)
```

<a id="sym-794240"></a>

## FWinDualShockControllers::SetForceFeedbackChannelValues

Plugins/Runtime/Windows/WinDualShock/Source/WinDualShock/Private/WinDualShockControllers.h, строка 95 · function

```
void FWinDualShockControllers::SetForceFeedbackChannelValues(int32 ControllerId,const FForceFeedbackValues & Values)
```

AST · строки 95–104

```
98 Если (!OwnsMostRecentlyUsedDevice(ControllerId))
100   Завершает вызов без значения
103 Вызывает FPlatformControllers::SetForceFeedbackChannelValues(ControllerId, Values)
```

<a id="sym-794241"></a>

## FExternalWinDualShockEndpoint::FExternalWinDualShockEndpoint

Plugins/Runtime/Windows/WinDualShock/Source/WinDualShock/Private/WinDualShockExternalEndpoints.h, строка 23 · function

```
FExternalWinDualShockEndpoint::FExternalWinDualShockEndpoint(TSharedRef<IWinDualShockAudioDevice> InDevice)
```

AST · строки 23–26

```
24 Инициализирует — : Device(InDevice), bAllowedEndpoint(InDevice->AddEndpoint(PortType))
25 Пустое тело функции.
```

<a id="sym-794242"></a>

## FExternalWinDualShockEndpoint::~FExternalWinDualShockEndpoint

Plugins/Runtime/Windows/WinDualShock/Source/WinDualShock/Private/WinDualShockExternalEndpoints.h, строка 28 · function

```
FExternalWinDualShockEndpoint::~FExternalWinDualShockEndpoint()
```

Передаёт управление Device->RemoveEndpoint с аргументами PortType. Сам вызов записан как отдельная инструкция.

AST · строки 28–31

```
30 Вызывает Device->RemoveEndpoint(PortType)
```

<a id="sym-794243"></a>

## FExternalWinDualShockEndpoint::IsEndpointAllowed

Plugins/Runtime/Windows/WinDualShock/Source/WinDualShock/Private/WinDualShockExternalEndpoints.h, строка 33 · function

```
bool FExternalWinDualShockEndpoint::IsEndpointAllowed() const
```

AST · строки 33–36

```
35 Возвращает bAllowedEndpoint
```

<a id="sym-794244"></a>

## FExternalWinDualShockEndpoint::GetSampleRate

Plugins/Runtime/Windows/WinDualShock/Source/WinDualShock/Private/WinDualShockExternalEndpoints.h, строка 39 · function

```
float FExternalWinDualShockEndpoint::GetSampleRate() const
```

AST · строки 39–42

```
41 Возвращает EWinDualShockDefaults::SampleRate
```

<a id="sym-794245"></a>

## FExternalWinDualShockEndpoint::GetNumChannels

Plugins/Runtime/Windows/WinDualShock/Source/WinDualShock/Private/WinDualShockExternalEndpoints.h, строка 44 · function

```
int32 FExternalWinDualShockEndpoint::GetNumChannels() const
```

AST · строки 44–59

```
46 Если (PortType == EWinDualShockPortType::Vibration)
48   Возвращает EWinDualShockDefaults::VibrationChannels
50 Иначе
50   Если (PortType == EWinDualShockPortType::PadSpeakers)
52     Возвращает EWinDualShockDefaults::PadSpeakerChannels
54   Иначе
56     Вызывает checkNoEntry()
57     Возвращает 0
```

<a id="sym-794246"></a>

## FExternalWinDualShockEndpoint::EndpointRequiresCallback

Plugins/Runtime/Windows/WinDualShock/Source/WinDualShock/Private/WinDualShockExternalEndpoints.h, строка 61 · function

```
bool FExternalWinDualShockEndpoint::EndpointRequiresCallback() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 61–64

```
63 Возвращает true
```

<a id="sym-794247"></a>

## FExternalWinDualShockEndpoint::GetDesiredNumFrames

Plugins/Runtime/Windows/WinDualShock/Source/WinDualShock/Private/WinDualShockExternalEndpoints.h, строка 66 · function

```
int32 FExternalWinDualShockEndpoint::GetDesiredNumFrames() const
```

AST · строки 66–69

```
68 Возвращает EWinDualShockDefaults::NumFrames
```

<a id="sym-794248"></a>

## FExternalWinDualShockEndpoint::OnAudioCallback

Plugins/Runtime/Windows/WinDualShock/Source/WinDualShock/Private/WinDualShockExternalEndpoints.h, строка 71 · function

```
bool FExternalWinDualShockEndpoint::OnAudioCallback(const TArrayView<const float> & InAudio,const int32 & NumChannels,const IAudioEndpointSettingsProxy * InSettings)
```

AST · строки 71–80

```
73 Вызывает check(NumChannels == GetNumChannels())
75 Если (bAllowedEndpoint)
77   Вызывает Device->PushAudio(PortType, InAudio, NumChannels)
79 Возвращает true
```

<a id="sym-794249"></a>

## FExternalWinDualShockEndpoint::IsImplemented

Plugins/Runtime/Windows/WinDualShock/Source/WinDualShock/Private/WinDualShockExternalEndpoints.h, строка 82 · function

```
bool FExternalWinDualShockEndpoint::IsImplemented()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 82–85

```
84 Возвращает true
```

<a id="sym-794250"></a>

## UDualShockExternalEndpointSettings::GetProxy

Plugins/Runtime/Windows/WinDualShock/Source/WinDualShock/Public/WinDualShockSettings.h, строка 22 · function

```
TUniquePtr<IAudioEndpointSettingsProxy> UDualShockExternalEndpointSettings::GetProxy() const
```

AST · строки 22–27

```
24 Объявляет — FDualShockExternalEndpointSettings* Settings = new FDualShockExternalEndpointSettings();
25 Записывает в Settings->ControllerIndex значение ControllerIndex
26 Возвращает TUniquePtr<IAudioEndpointSettingsProxy>(Settings)
```

<a id="sym-794251"></a>

## UDualShockSoundfieldEndpointSettings::GetProxy

Plugins/Runtime/Windows/WinDualShock/Source/WinDualShock/Public/WinDualShockSettings.h, строка 40 · function

```
TUniquePtr<ISoundfieldEndpointSettingsProxy> UDualShockSoundfieldEndpointSettings::GetProxy() const
```

AST · строки 40–45

```
42 Объявляет — FDualShockSoundfieldEndpointSettings* Settings = new FDualShockSoundfieldEndpointSettings();
43 Записывает в Settings->ControllerIndex значение ControllerIndex
44 Возвращает TUniquePtr<ISoundfieldEndpointSettingsProxy>(Settings)
```

<a id="sym-794252"></a>

## UDualShockSpatializationSettings::GetProxy

Plugins/Runtime/Windows/WinDualShock/Source/WinDualShock/Public/WinDualShockSettings.h, строка 62 · function

```
TUniquePtr<ISoundfieldEncodingSettingsProxy> UDualShockSpatializationSettings::GetProxy() const
```

AST · строки 62–70

```
64 Объявляет — FDualShockSpatializationSettings* Settings = new FDualShockSpatializationSettings();
65 Записывает в Settings->Spread значение Spread
66 Записывает в Settings->Priority значение Priority
67 Записывает в Settings->Passthrough значение Passthrough
69 Возвращает TUniquePtr<ISoundfieldEncodingSettingsProxy>(Settings)
```

<a id="sym-794253"></a>

## FDualShockSpatializationSettings::GetUniqueId

Plugins/Runtime/Windows/WinDualShock/Source/WinDualShock/Public/WinDualShockSettingsProxies.h, строка 30 · function

```
uint32 FDualShockSpatializationSettings::GetUniqueId() const
```

AST · строки 30–33

```
32 Возвращает FCrc::MemCrc32(this, sizeof(*this))
```

<a id="sym-794254"></a>

## FDualShockSpatializationSettings::Duplicate

Plugins/Runtime/Windows/WinDualShock/Source/WinDualShock/Public/WinDualShockSettingsProxies.h, строка 36 · function

```
TUniquePtr<ISoundfieldEncodingSettingsProxy> FDualShockSpatializationSettings::Duplicate() const
```

AST · строки 36–39

```
38 Возвращает TUniquePtr<ISoundfieldEncodingSettingsProxy>(new FDualShockSpatializationSettings(*this))
```

<a id="sym-794255"></a>

## FWindowsPlatformTextField::FWindowsPlatformTextField

Plugins/Runtime/Windows/WinVirtualKeyboard/Source/WinVirtualKeyboard/Private/WinVirtualKeyboardModule.cpp, строка 77 · function

```
FWindowsPlatformTextField::FWindowsPlatformTextField(ComPtr<ICoreInputView> InView,ComPtr<ICoreInputView3> InView3,ComPtr<ICoreInputView4> InView4)
```

AST · строки 77–82

```
78 Инициализирует — : View(InView) , View3(InView3) , View4(InView4)
81 Пустое тело функции.
```

<a id="sym-794256"></a>

## FWindowsPlatformTextField::~FWindowsPlatformTextField

Plugins/Runtime/Windows/WinVirtualKeyboard/Source/WinVirtualKeyboard/Private/WinVirtualKeyboardModule.cpp, строка 84 · function

```
FWindowsPlatformTextField::~FWindowsPlatformTextField()
```

Передаёт управление UnregisterEvents без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 84–87

```
86 Вызывает UnregisterEvents()
```

<a id="sym-794257"></a>

## FWindowsPlatformTextField::ShowVirtualKeyboard

Plugins/Runtime/Windows/WinVirtualKeyboard/Source/WinVirtualKeyboard/Private/WinVirtualKeyboardModule.cpp, строка 90 · function

```
void FWindowsPlatformTextField::ShowVirtualKeyboard(bool bShow,int32 UserIndex,TSharedPtr<IVirtualKeyboardEntry> TextEntryWidget)
```

AST · строки 90–106

```
92 Объявляет — HRESULT hResult;
93 Объявляет — boolean Success = 0;
95 Если (bShow)
97   Записывает в hResult значение View3->TryShowWithKind(DesiredInputKind, &Success)
99 Иначе
101   Записывает в hResult значение View3->TryHide(&Success)
104 Объявляет — bool bSuccess = SUCCEEDED(hResult) && Success;
105 Вызывает UE_CLOGF(!bSuccess, PLATFORM_GLOBAL_LOG_CATEGORY, Error, "WinVirtualKeyboard %ls failed. hResult=0x%X, Result=%ls", bShow ? TEXT("show") : TEXT("hide"), hResult, Success ? TEXT("true") : TEXT("false"))
```

<a id="sym-794258"></a>

## FWindowsPlatformTextField::OnVirtualKeyboardShowing

Plugins/Runtime/Windows/WinVirtualKeyboard/Source/WinVirtualKeyboard/Private/WinVirtualKeyboardModule.cpp, строка 109 · function

```
HRESULT FWindowsPlatformTextField::OnVirtualKeyboardShowing(ICoreInputView *,ICoreInputViewShowingEventArgs *)
```

AST · строки 109–127

```
111 Если (!DeferredShowDelegate.IsValid())
114   Объявляет — auto DeferredShowCallback = [this]( float DeltaTime ) { FPlatformRect VkRect = GWithOcclusionRect ? LastOcclusionRect : FPlatformRect{0,0,0,0}; FSlateApplication::Get().GetPlatformApplication()->OnVirtualKeyboardShown().Broadcast(VkRect); SetDebugDrawRect(VkRect); DeferredShowDelegate.Reset(); return false; };
123   Записывает в DeferredShowDelegate значение FTSTicker::GetCoreTicker().AddTicker( FTickerDelegate::CreateLambda(DeferredShowCallback), GShowEventDelaySeconds )
126 Возвращает S_OK
```

<a id="sym-794259"></a>

## FWindowsPlatformTextField::OnVirtualKeyboardShowing::__anond9e27d540102

Plugins/Runtime/Windows/WinVirtualKeyboard/Source/WinVirtualKeyboard/Private/WinVirtualKeyboardModule.cpp, строка 115 · function

```
FWindowsPlatformTextField::OnVirtualKeyboardShowing::__anond9e27d540102( float DeltaTime )
```

Лямбда AST · строки 115–122

```
114 Захват лямбды — [this]
116 Объявляет — FPlatformRect VkRect = GWithOcclusionRect ? LastOcclusionRect : FPlatformRect{0,0,0,0};
117 Вызывает FSlateApplication::Get().GetPlatformApplication()->OnVirtualKeyboardShown().Broadcast(VkRect)
118 Вызывает SetDebugDrawRect(VkRect)
120 Вызывает DeferredShowDelegate.Reset()
121 Возвращает false
```

<a id="sym-794260"></a>

## FWindowsPlatformTextField::OnVirtualKeyboardHiding

Plugins/Runtime/Windows/WinVirtualKeyboard/Source/WinVirtualKeyboard/Private/WinVirtualKeyboardModule.cpp, строка 130 · function

```
HRESULT FWindowsPlatformTextField::OnVirtualKeyboardHiding(ICoreInputView *,ICoreInputViewHidingEventArgs *)
```

AST · строки 130–145

```
132 Если (DeferredShowDelegate.IsValid())
135   Вызывает FTSTicker::GetCoreTicker().RemoveTicker(DeferredShowDelegate)
136   Вызывает DeferredShowDelegate.Reset()
138 Иначе
140   Вызывает FSlateApplication::Get().GetPlatformApplication()->OnVirtualKeyboardHidden().Broadcast()
141   Вызывает ClearDebugDrawRect()
144 Возвращает S_OK
```

<a id="sym-794261"></a>

## FWindowsPlatformTextField::OnOcclusionsChanged

Plugins/Runtime/Windows/WinVirtualKeyboard/Source/WinVirtualKeyboard/Private/WinVirtualKeyboardModule.cpp, строка 148 · function

```
HRESULT FWindowsPlatformTextField::OnOcclusionsChanged(ICoreInputView *,ICoreInputViewOcclusionsChangedEventArgs * Args)
```

AST · строки 148–191

```
150 Объявляет — HRESULT hResult;
152 Объявляет — ComPtr<Foundation::Collections::IVectorView<CoreInputViewOcclusion*>> Occlusions;
153 Записывает в hResult значение Args->get_Occlusions(&Occlusions)
154 Если (SUCCEEDED(hResult))
156   Объявляет — unsigned int OcclusionsNum = 0;
157   Записывает в hResult значение Occlusions->get_Size(&OcclusionsNum)
158   Если (SUCCEEDED(hResult) && OcclusionsNum > 0)
161     Объявляет — bool bFound = false;
162     Объявляет — FPlatformRect MaxRect(INT32_MAX,INT32_MAX,INT32_MIN,INT32_MIN);
163     Цикл — for (unsigned int OcclusionIndex = 0; OcclusionIndex < OcclusionsNum; OcclusionIndex++)
165       Объявляет — ComPtr<ICoreInputViewOcclusion> Occlusion;
166       Записывает в hResult значение Occlusions->GetAt(OcclusionIndex, &Occlusion)
167       Если (SUCCEEDED(hResult))
169         Объявляет — Foundation::Rect OccludingRect;
170         Записывает в hResult значение Occlusion->get_OccludingRect(&OccludingRect)
171         Если (SUCCEEDED(hResult) && OccludingRect.Y != 0)
173           Записывает в MaxRect.Left значение FMath::Min(MaxRect.Left, FMath::RoundToInt32(OccludingRect.X))
174           Записывает в MaxRect.Top значение FMath::Min(MaxRect.Top, FMath::RoundToInt32(OccludingRect.Y))
175           Записывает в MaxRect.Right значение FMath::Max(MaxRect.Right, FMath::RoundToInt32(OccludingRect.X) + FMath::RoundToInt32(OccludingRect.Width))
176           Записывает в MaxRect.Bottom значение FMath::Max(MaxRect.Bottom, FMath::RoundToInt32(OccludingRect.Y) + FMath::RoundToInt32(OccludingRect.Height))
178           Записывает в bFound значение true
183     Если (bFound)
185       Записывает в LastOcclusionRect значение MaxRect
190 Возвращает S_OK
```

<a id="sym-794262"></a>

## FWindowsPlatformTextField::RegisterEvents

Plugins/Runtime/Windows/WinVirtualKeyboard/Source/WinVirtualKeyboard/Private/WinVirtualKeyboardModule.cpp, строка 194 · function

```
bool FWindowsPlatformTextField::RegisterEvents()
```

AST · строки 194–223

```
196 Объявляет — HRESULT hResult;
199 Записывает в hResult значение View4->add_PrimaryViewShowing(Callback<Foundation::ITypedEventHandler<CoreInputView*, CoreInputViewShowingEventArgs*>>(this, &FWindowsPlatformTextField::OnVirtualKeyboardShowing).Get(), &PrimaryViewShowingToken)
200 Если (FAILED(hResult))
202   Вызывает UE_LOGF(PLATFORM_GLOBAL_LOG_CATEGORY, Error, "WinVirtualKeyboard will be unavailable: can't register 'showing' callback. hResult=0x%X", hResult)
203   Возвращает false
207 Записывает в hResult значение View4->add_PrimaryViewHiding(Callback<Foundation::ITypedEventHandler<CoreInputView*, CoreInputViewHidingEventArgs*>>(this, &FWindowsPlatformTextField::OnVirtualKeyboardHiding).Get(), &PrimaryViewHidingToken)
208 Если (FAILED(hResult))
210   Вызывает UE_LOGF(PLATFORM_GLOBAL_LOG_CATEGORY, Error, "WinVirtualKeyboard will be unavailable: can't register 'hiding' callback. hResult=0x%X", hResult)
211   Возвращает false
215 Записывает в hResult значение View->add_OcclusionsChanged(Callback<Foundation::ITypedEventHandler<CoreInputView*, CoreInputViewOcclusionsChangedEventArgs*>>(this, &FWindowsPlatformTextField::OnOcclusionsChanged).Get(), &OcclusionsChangedToken)
216 Если (FAILED(hResult))
218   Вызывает UE_LOGF(PLATFORM_GLOBAL_LOG_CATEGORY, Error, "WinVirtualKeyboard will be unavailable: can't register 'occlusion changed' callback. hResult=0x%X", hResult)
219   Возвращает false
222 Возвращает true
```

<a id="sym-794263"></a>

## FWindowsPlatformTextField::UnregisterEvents

Plugins/Runtime/Windows/WinVirtualKeyboard/Source/WinVirtualKeyboard/Private/WinVirtualKeyboardModule.cpp, строка 226 · function

```
void FWindowsPlatformTextField::UnregisterEvents()
```

AST · строки 226–239

```
228 Если (DeferredShowDelegate.IsValid())
230   Вызывает FTSTicker::GetCoreTicker().RemoveTicker(DeferredShowDelegate)
231   Вызывает DeferredShowDelegate.Reset()
234 Вызывает View4->remove_PrimaryViewShowing(PrimaryViewShowingToken)
235 Вызывает View4->remove_PrimaryViewHiding(PrimaryViewHidingToken)
236 Вызывает View->remove_OcclusionsChanged(OcclusionsChangedToken)
238 Вызывает ClearDebugDrawRect()
```

<a id="sym-794264"></a>

## FWindowsPlatformTextField::SetDebugDrawRect

Plugins/Runtime/Windows/WinVirtualKeyboard/Source/WinVirtualKeyboard/Private/WinVirtualKeyboardModule.cpp, строка 241 · function

```
void FWindowsPlatformTextField::SetDebugDrawRect(const FPlatformRect & DrawRect)
```

AST · строки 241–258

```
243 Ветка препроцессора — #if WITH_DEBUG_DRAW
244   Вызывает ClearDebugDrawRect()
246   Если (GDrawOcclusionRect)
248     Объявляет — auto DebugDraw = [this, DebugRect = DrawRect]( UCanvas* Canvas, APlayerController*) { FCanvasBoxItem Box( FVector2D(DebugRect.Left, DebugRect.Top), FVector2D(DebugRect.Right-DebugRect.Left, DebugRect.Bottom-DebugRect.Top) ); Box.SetColor(FLinearColor::Yellow); Box.LineThickness = 4.0f; Canvas->DrawItem(Box); };
255     Записывает в DebugDrawDelegate значение UDebugDrawService::Register( TEXT("Game"), FDebugDrawDelegate::CreateLambda(DebugDraw))
```

<a id="sym-794265"></a>

## FWindowsPlatformTextField::SetDebugDrawRect::__anond9e27d540202

Plugins/Runtime/Windows/WinVirtualKeyboard/Source/WinVirtualKeyboard/Private/WinVirtualKeyboardModule.cpp, строка 249 · function

```
FWindowsPlatformTextField::SetDebugDrawRect::__anond9e27d540202( UCanvas* Canvas, APlayerController*)
```

Лямбда AST · строки 249–254

```
248 Захват лямбды — [this, DebugRect = DrawRect]
250 Объявляет — FCanvasBoxItem Box( FVector2D(DebugRect.Left, DebugRect.Top), FVector2D(DebugRect.Right-DebugRect.Left, DebugRect.Bottom-DebugRect.Top) );
251 Вызывает Box.SetColor(FLinearColor::Yellow)
252 Записывает в Box.LineThickness значение 4.0f
253 Вызывает Canvas->DrawItem(Box)
```

<a id="sym-794266"></a>

## FWindowsPlatformTextField::ClearDebugDrawRect

Plugins/Runtime/Windows/WinVirtualKeyboard/Source/WinVirtualKeyboard/Private/WinVirtualKeyboardModule.cpp, строка 261 · function

```
void FWindowsPlatformTextField::ClearDebugDrawRect()
```

AST · строки 261–267

```
263 Ветка препроцессора — #if WITH_DEBUG_DRAW
264   Вызывает UDebugDrawService::Unregister(DebugDrawDelegate)
265   Вызывает DebugDrawDelegate.Reset()
```

<a id="sym-794267"></a>

## FWindowsVirtualKeyboardModule::StartupModule

Plugins/Runtime/Windows/WinVirtualKeyboard/Source/WinVirtualKeyboard/Private/WinVirtualKeyboardModule.cpp, строка 293 · function

```
void FWindowsVirtualKeyboardModule::StartupModule()
```

AST · строки 293–296

```
295 Вызывает IModularFeatures::Get().RegisterModularFeature(IPlatformTextFieldFactory::FeatureName, this)
```

<a id="sym-794268"></a>

## FWindowsVirtualKeyboardModule::ShutdownModule

Plugins/Runtime/Windows/WinVirtualKeyboard/Source/WinVirtualKeyboard/Private/WinVirtualKeyboardModule.cpp, строка 298 · function

```
void FWindowsVirtualKeyboardModule::ShutdownModule()
```

AST · строки 298–301

```
300 Вызывает IModularFeatures::Get().UnregisterModularFeature(IPlatformTextFieldFactory::FeatureName, this)
```

<a id="sym-794269"></a>

## FWindowsVirtualKeyboardModule::CreateInstance

Plugins/Runtime/Windows/WinVirtualKeyboard/Source/WinVirtualKeyboard/Private/WinVirtualKeyboardModule.cpp, строка 305 · function

```
TUniquePtr<IPlatformTextField> FWindowsVirtualKeyboardModule::CreateInstance()
```

AST · строки 305–350

```
307 Объявляет — HRESULT hResult;
311 Объявляет — ComPtr<ICoreInputViewStatics> ViewStatics;
312 Записывает в hResult значение RoGetActivationFactory( HStringReference(RuntimeClass_Windows_UI_ViewManagement_Core_CoreInputView).Get(), __uuidof(ICoreInputViewStatics), &ViewStatics)
313 Если (FAILED(hResult))
315   Вызывает UE_LOGF(PLATFORM_GLOBAL_LOG_CATEGORY, Warning, "WinVirtualKeyboard will be unavailable: can't get view statics 0x%X", hResult)
316   Возвращает nullptr
319 Объявляет — ComPtr<ICoreInputView> View;
320 Записывает в hResult значение ViewStatics->GetForCurrentView(&View)
321 Если (FAILED(hResult))
323   Вызывает UE_LOGF(PLATFORM_GLOBAL_LOG_CATEGORY, Warning, "WinVirtualKeyboard will be unavailable: can't get current view 0x%X", hResult)
324   Возвращает nullptr
327 Объявляет — ComPtr<ICoreInputView3> View3;
328 Записывает в hResult значение View.As(&View3)
329 Если (FAILED(hResult))
331   Вызывает UE_LOGF(PLATFORM_GLOBAL_LOG_CATEGORY, Warning, "WinVirtualKeyboard will be unavailable: can't get view3 0x%X", hResult)
332   Возвращает nullptr
335 Объявляет — ComPtr<ICoreInputView4> View4;
336 Записывает в hResult значение View.As(&View4)
337 Если (FAILED(hResult))
339   Вызывает UE_LOGF(PLATFORM_GLOBAL_LOG_CATEGORY, Warning, "WinVirtualKeyboard will be unavailable: can't get view4 0x%X", hResult)
340   Возвращает nullptr
343 Объявляет — TUniquePtr<FWindowsPlatformTextField> Instance = MakeUnique<FWindowsPlatformTextField>(View, View3, View4);
344 Если (!Instance->RegisterEvents())
346   Возвращает nullptr
349 Возвращает MoveTemp(Instance)
```

<a id="sym-794270"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/Windows/WinVirtualKeyboard/Source/WinVirtualKeyboard/Private/WinVirtualKeyboardModule.cpp, строка 354 · prototype

```
IMPLEMENT_MODULE(FWindowsVirtualKeyboardModule,WinVirtualKeyboard)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-794271"></a>

## FXInputDeviceModule::CreateInputDevice

Plugins/Runtime/Windows/XInputDevice/Source/XInputDevice/Private/XInputDeviceModule.cpp, строка 7 · function

```
TSharedPtr<IInputDevice> FXInputDeviceModule::CreateInputDevice(const TSharedRef<FGenericApplicationMessageHandler> & InMessageHandler)
```

Возвращает результат XInputInterface::Create с аргументами InMessageHandler, true /* bShouldBePrimaryDevice */. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7–10

```
9 Возвращает XInputInterface::Create(InMessageHandler, true /* bShouldBePrimaryDevice */)
```

<a id="sym-794272"></a>

## FXInputDeviceModule::CreateInputDevice

Plugins/Runtime/Windows/XInputDevice/Source/XInputDevice/Private/XInputDeviceModule.cpp, строка 12 · function

```
TSharedPtr<IInputDevice> FXInputDeviceModule::CreateInputDevice(const TSharedRef<FGenericApplicationMessageHandler> & InMessageHandler,FInputDeviceCreationParameters InParameters)
```

Возвращает результат XInputInterface::Create с аргументами InMessageHandler, InParameters.bInitAsPrimaryDevice. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–16

```
15 Возвращает XInputInterface::Create(InMessageHandler, InParameters.bInitAsPrimaryDevice)
```

<a id="sym-794273"></a>

## FXInputDeviceModule::GetPreferredDeviceAPIString

Plugins/Runtime/Windows/XInputDevice/Source/XInputDevice/Private/XInputDeviceModule.cpp, строка 18 · function

```
const TCHAR * FXInputDeviceModule::GetPreferredDeviceAPIString() const
```

AST · строки 18–22

```
20 Объявляет — static const TCHAR* APIName = TEXT("XInput");
21 Возвращает APIName
```

<a id="sym-794274"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Runtime/Windows/XInputDevice/Source/XInputDevice/Private/XInputInterface.cpp, строка 29 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogXInput,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-794275"></a>

## XInputInterface::Create

Plugins/Runtime/Windows/XInputDevice/Source/XInputDevice/Private/XInputInterface.cpp, строка 31 · function

```
TSharedRef<XInputInterface> XInputInterface::Create(const TSharedRef<FGenericApplicationMessageHandler> & InMessageHandler,bool bShouldBePrimaryDevice)
```

AST · строки 31–34

```
33 Возвращает MakeShareable( new XInputInterface( InMessageHandler, bShouldBePrimaryDevice ) )
```

<a id="sym-794276"></a>

## XInputInterface::XInputInterface

Plugins/Runtime/Windows/XInputDevice/Source/XInputDevice/Private/XInputInterface.cpp, строка 37 · function

```
XInputInterface::XInputInterface(const TSharedRef<FGenericApplicationMessageHandler> & InMessageHandler,bool bShouldBePrimaryDevice)
```

AST · строки 37–108

```
38 Инициализирует — : bIsPrimaryDevice(bShouldBePrimaryDevice), MessageHandler(InMessageHandler)
40 Цикл — for ( int32 ControllerIndex=0; ControllerIndex < MAX_NUM_XINPUT_CONTROLLERS; ++ControllerIndex )
42   Объявляет — FControllerState& ControllerState = ControllerStates[ControllerIndex];
43   Вызывает FMemory::Memzero( &ControllerState, sizeof(FControllerState) )
45   Записывает в ControllerState.ControllerId значение ControllerIndex
46   Записывает в ControllerState.LeftTriggerReleaseDeadZone значение FDynamicReleaseDeadZone()
47   Записывает в ControllerState.RightTriggerReleaseDeadZone значение FDynamicReleaseDeadZone()
50 Записывает в bIsGamepadAttached значение false
51 Записывает в bNeedsControllerStateUpdate значение true
52 Записывает в InitialButtonRepeatDelay значение 0.2f
53 Записывает в ButtonRepeatDelay значение 0.1f
55 Вызывает GConfig->GetFloat(TEXT("/Script/Engine.InputSettings"), TEXT("InitialButtonRepeatDelay"), InitialButtonRepeatDelay, GInputIni)
56 Вызывает GConfig->GetFloat(TEXT("/Script/Engine.InputSettings"), TEXT("ButtonRepeatDelay"), ButtonRepeatDelay, GInputIni)
59 Записывает в X360ToXboxControllerMapping[0] значение 0
60 Записывает в X360ToXboxControllerMapping[1] значение 1
61 Записывает в X360ToXboxControllerMapping[2] значение 2
62 Записывает в X360ToXboxControllerMapping[3] значение 3
63 Записывает в X360ToXboxControllerMapping[4] значение 4
64 Записывает в X360ToXboxControllerMapping[5] значение 5
65 Записывает в X360ToXboxControllerMapping[6] значение 7
66 Записывает в X360ToXboxControllerMapping[7] значение 6
67 Записывает в X360ToXboxControllerMapping[8] значение 8
68 Записывает в X360ToXboxControllerMapping[9] значение 9
69 Записывает в X360ToXboxControllerMapping[10] значение 10
70 Записывает в X360ToXboxControllerMapping[11] значение 11
71 Записывает в X360ToXboxControllerMapping[12] значение 12
72 Записывает в X360ToXboxControllerMapping[13] значение 13
73 Записывает в X360ToXboxControllerMapping[14] значение 14
74 Записывает в X360ToXboxControllerMapping[15] значение 15
75 Записывает в X360ToXboxControllerMapping[16] значение 16
76 Записывает в X360ToXboxControllerMapping[17] значение 17
77 Записывает в X360ToXboxControllerMapping[18] значение 18
78 Записывает в X360ToXboxControllerMapping[19] значение 19
79 Записывает в X360ToXboxControllerMapping[20] значение 20
80 Записывает в X360ToXboxControllerMapping[21] значение 21
81 Записывает в X360ToXboxControllerMapping[22] значение 22
82 Записывает в X360ToXboxControllerMapping[23] значение 23
84 Записывает в Buttons[0] значение FGamepadKeyNames::FaceButtonBottom
85 Записывает в Buttons[1] значение FGamepadKeyNames::FaceButtonRight
86 Записывает в Buttons[2] значение FGamepadKeyNames::FaceButtonLeft
87 Записывает в Buttons[3] значение FGamepadKeyNames::FaceButtonTop
88 Записывает в Buttons[4] значение FGamepadKeyNames::LeftShoulder
89 Записывает в Buttons[5] значение FGamepadKeyNames::RightShoulder
90 Записывает в Buttons[6] значение FGamepadKeyNames::SpecialRight
91 Записывает в Buttons[7] значение FGamepadKeyNames::SpecialLeft
92 Записывает в Buttons[8] значение FGamepadKeyNames::LeftThumb
93 Записывает в Buttons[9] значение FGamepadKeyNames::RightThumb
94 Записывает в Buttons[10] значение FGamepadKeyNames::LeftTriggerThreshold
95 Записывает в Buttons[11] значение FGamepadKeyNames::RightTriggerThreshold
96 Записывает в Buttons[12] значение FGamepadKeyNames::DPadUp
97 Записывает в Buttons[13] значение FGamepadKeyNames::DPadDown
98 Записывает в Buttons[14] значение FGamepadKeyNames::DPadLeft
99 Записывает в Buttons[15] значение FGamepadKeyNames::DPadRight
100 Записывает в Buttons[16] значение FGamepadKeyNames::LeftStickUp
101 Записывает в Buttons[17] значение FGamepadKeyNames::LeftStickDown
102 Записывает в Buttons[18] значение FGamepadKeyNames::LeftStickLeft
103 Записывает в Buttons[19] значение FGamepadKeyNames::LeftStickRight
104 Записывает в Buttons[20] значение FGamepadKeyNames::RightStickUp
105 Записывает в Buttons[21] значение FGamepadKeyNames::RightStickDown
106 Записывает в Buttons[22] значение FGamepadKeyNames::RightStickLeft
107 Записывает в Buttons[23] значение FGamepadKeyNames::RightStickRight
```

<a id="sym-794277"></a>

## ShortToNormalizedFloat

Plugins/Runtime/Windows/XInputDevice/Source/XInputDevice/Private/XInputInterface.cpp, строка 110 · function

```
float ShortToNormalizedFloat(int16 AxisVal)
```

AST · строки 110–115

```
113 Объявляет — const float Norm = (AxisVal <= 0 ? 32768.f : 32767.f);
114 Возвращает float(AxisVal) / Norm
```

<a id="sym-794278"></a>

## XInputInterface::GetPlatformUserAndDevice

Plugins/Runtime/Windows/XInputDevice/Source/XInputDevice/Private/XInputInterface.cpp, строка 120 · function

```
void XInputInterface::GetPlatformUserAndDevice(int32 InControllerId,EInputDeviceConnectionState InDeviceState,FPlatformUserId & OutPlatformUserId,FInputDeviceId & OutDeviceId)
```

AST · строки 120–162

```
122 Если (bIsPrimaryDevice)
124   Записывает в OutDeviceId значение InternalDeviceIdMappings.GetOrCreateDeviceId(InControllerId)
126   Объявляет — IPlatformInputDeviceMapper& DeviceMapper = IPlatformInputDeviceMapper::Get();
129   Если (InDeviceState == EInputDeviceConnectionState::Connected)
131     Записывает в OutPlatformUserId значение DeviceMapper.GetPlatformUserForNewlyConnectedDevice()
134   Иначе
134     Если (InDeviceState == EInputDeviceConnectionState::Disconnected)
136       Записывает в OutPlatformUserId значение DeviceMapper.GetUserForUnpairedInputDevices()
138     Иначе
140       Записывает в OutPlatformUserId значение DeviceMapper.GetUserForInputDevice(OutDeviceId)
144   Если (InDeviceState == EInputDeviceConnectionState::Connected)
148     Объявляет — FInputDeviceDescriptor Desc;
149     Записывает в Desc.InputDeviceName значение XInputInterfaceName
150     Записывает в Desc.HardwareDeviceHandle значение OutDeviceId
151     Записывает в Desc.HardwareDeviceIdentifier значение FName(*XInputControllerIdentifier)
152     Вызывает FInputDeviceRegistry::RegisterDevice(Desc)
154     Вызывает DeviceMapper.Internal_MapInputDeviceToUser(OutDeviceId, OutPlatformUserId, InDeviceState)
157 Иначе
160   Записывает в OutDeviceId значение FInputDeviceId::CreateFromInternalId(InControllerId)
```

<a id="sym-794279"></a>

## XInputInterface::SetDynamicTriggerThreshold

Plugins/Runtime/Windows/XInputDevice/Source/XInputDevice/Private/XInputInterface.cpp, строка 164 · function

```
void XInputInterface::SetDynamicTriggerThreshold(const int32 InControllerId,const EInputDeviceTriggerMask TriggerMask,const float Threshold)
```

AST · строки 164–191

```
166 Цикл — for (int32 ControllerIndex = 0; ControllerIndex < MAX_NUM_XINPUT_CONTROLLERS; ++ControllerIndex)
168   Объявляет — FControllerState& ControllerState = ControllerStates[ControllerIndex];
170   Если (ControllerState.ControllerId == InControllerId)
172     Выбор ветви — switch (TriggerMask)
174       Ветка EInputDeviceTriggerMask::Left
175         Вызывает ControllerState.LeftTriggerReleaseDeadZone.OverrideDeadZone(Threshold)
176         Выходит из ближайшего цикла или switch — break;
177       Ветка EInputDeviceTriggerMask::Right
178         Вызывает ControllerState.RightTriggerReleaseDeadZone.OverrideDeadZone(Threshold)
179         Выходит из ближайшего цикла или switch — break;
180       Ветка EInputDeviceTriggerMask::All
181         Вызывает ControllerState.LeftTriggerReleaseDeadZone.OverrideDeadZone(Threshold)
182         Вызывает ControllerState.RightTriggerReleaseDeadZone.OverrideDeadZone(Threshold)
183         Выходит из ближайшего цикла или switch — break;
184       Ветка EInputDeviceTriggerMask::None
185       Ветка default
186         Выходит из ближайшего цикла или switch — break;
188     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-794280"></a>

## UE::XInputInterface::Private::GetInputDeviceConnectionState

Plugins/Runtime/Windows/XInputDevice/Source/XInputDevice/Private/XInputInterface.cpp, строка 195 · function

```
EInputDeviceConnectionState UE::XInputInterface::Private::GetInputDeviceConnectionState(bool bWasConnected,bool bControllerStateIsConnected)
```

AST · строки 195–206

```
197 Если (!bWasConnected && bControllerStateIsConnected)
199   Возвращает EInputDeviceConnectionState::Connected
201 Иначе
201   Если (bWasConnected && !bControllerStateIsConnected)
203     Возвращает EInputDeviceConnectionState::Disconnected
205 Возвращает EInputDeviceConnectionState::Unknown
```

<a id="sym-794281"></a>

## XInputInterface::SendControllerEvents

Plugins/Runtime/Windows/XInputDevice/Source/XInputDevice/Private/XInputInterface.cpp, строка 209 · function

```
void XInputInterface::SendControllerEvents()
```

AST с фрагментами · строки 209–405

```
211 Объявляет — bool bWereConnected[MAX_NUM_XINPUT_CONTROLLERS];
212 Объявляет — XINPUT_STATE XInputStates[MAX_NUM_XINPUT_CONTROLLERS];
214 Записывает в bIsGamepadAttached значение false
215 Цикл — for ( int32 ControllerIndex=0; ControllerIndex < MAX_NUM_XINPUT_CONTROLLERS; ++ControllerIndex )
217   Объявляет — FControllerState& ControllerState = ControllerStates[ControllerIndex];
219   Записывает в bWereConnected[ControllerIndex] значение ControllerState.bIsConnected
221   Если (ControllerState.bIsConnected || bNeedsControllerStateUpdate || ForceControllerStateUpdate != 0)
223     Объявляет — XINPUT_STATE& XInputState = XInputStates[ControllerIndex];
224     Вызывает FMemory::Memzero( &XInputState, sizeof(XINPUT_STATE) )
226     Записывает в ControllerState.bIsConnected значение ( XInputGetState( ControllerIndex, &XInputState ) == ERROR_SUCCESS ) ? true : false
228     Если (ControllerState.bIsConnected)
230       Записывает в bIsGamepadAttached значение true
235 Цикл — for ( int32 ControllerIndex = 0; ControllerIndex < MAX_NUM_XINPUT_CONTROLLERS; ++ControllerIndex )
237   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS // Set input scope, there doesn't seem to be a reliable way to differentiate 360 vs Xbox one controllers so use generic name FInputDeviceScope InputScope(this, XInputInterfaceName, ControllerIndex, XInputControllerIdentifier);
240   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS FControllerState
242   Записывает в & ControllerState значение ControllerStates[ControllerIndex]
244   Объявляет — const bool bWasConnected = bWereConnected[ControllerIndex];
248   Если ( ControllerState.bIsConnected || bWasConnected )
250     Объявляет — const XINPUT_STATE& XInputState = XInputStates[ControllerIndex];
252     Объявляет — FPlatformUserId PlatformUser = PLATFORMUSERID_NONE;
253     Объявляет — FInputDeviceId InputDevice = INPUTDEVICEID_NONE;
254     Объявляет — const EInputDeviceConnectionState ConnectionState = UE::XInputInterface::Private::GetInputDeviceConnectionState(bWasConnected, ControllerState.bIsConnected);
255     Вызывает GetPlatformUserAndDevice(ControllerState.ControllerId, ConnectionState, OUT PlatformUser, OUT InputDevice)
260     Если (!PlatformUser.IsValid() && ConnectionState == EInputDeviceConnectionState::Disconnected)
262       Записывает в PlatformUser значение ControllerState.LastUsedValidPlatformUserId
266     Если (!PlatformUser.IsValid() && bIsPrimaryDevice)
268       Завершает вызов без значения
271     Объявляет — bool bLeftTriggerPressed = XInputState.Gamepad.bLeftTrigger > XINPUT_GAMEPAD_TRIGGER_THRESHOLD;
272     Объявляет — bool bRightTriggerPressed = XInputState.Gamepad.bRightTrigger > XINPUT_GAMEPAD_TRIGGER_THRESHOLD;
274     Записывает в bLeftTriggerPressed значение ControllerState.LeftTriggerReleaseDeadZone.IsPressed(XInputState.Gamepad.bLeftTrigger, bLeftTriggerPressed)
275     Записывает в bRightTriggerPressed значение ControllerState.RightTriggerReleaseDeadZone.IsPressed(XInputState.Gamepad.bRightTrigger, bRightTriggerPressed)
277     Объявляет — bool CurrentStates[MAX_NUM_CONTROLLER_BUTTONS] = {0};
280     Записывает в CurrentStates[X360ToXboxControllerMapping[0]] значение !!(XInputState.Gamepad.wButtons & XINPUT_GAMEPAD_A)
281     Записывает в CurrentStates[X360ToXboxControllerMapping[1]] значение !!(XInputState.Gamepad.wButtons & XINPUT_GAMEPAD_B)
282     Записывает в CurrentStates[X360ToXboxControllerMapping[2]] значение !!(XInputState.Gamepad.wButtons & XINPUT_GAMEPAD_X)
283     Записывает в CurrentStates[X360ToXboxControllerMapping[3]] значение !!(XInputState.Gamepad.wButtons & XINPUT_GAMEPAD_Y)
284     Записывает в CurrentStates[X360ToXboxControllerMapping[4]] значение !!(XInputState.Gamepad.wButtons & XINPUT_GAMEPAD_LEFT_SHOULDER)
285     Записывает в CurrentStates[X360ToXboxControllerMapping[5]] значение !!(XInputState.Gamepad.wButtons & XINPUT_GAMEPAD_RIGHT_SHOULDER)
286     Записывает в CurrentStates[X360ToXboxControllerMapping[6]] значение !!(XInputState.Gamepad.wButtons & XINPUT_GAMEPAD_BACK)
287     Записывает в CurrentStates[X360ToXboxControllerMapping[7]] значение !!(XInputState.Gamepad.wButtons & XINPUT_GAMEPAD_START)
288     Записывает в CurrentStates[X360ToXboxControllerMapping[8]] значение !!(XInputState.Gamepad.wButtons & XINPUT_GAMEPAD_LEFT_THUMB)
289     Записывает в CurrentStates[X360ToXboxControllerMapping[9]] значение !!(XInputState.Gamepad.wButtons & XINPUT_GAMEPAD_RIGHT_THUMB)
290     Записывает в CurrentStates[X360ToXboxControllerMapping[10]] значение !!(bLeftTriggerPressed)
291     Записывает в CurrentStates[X360ToXboxControllerMapping[11]] значение !!(bRightTriggerPressed)
292     Записывает в CurrentStates[X360ToXboxControllerMapping[12]] значение !!(XInputState.Gamepad.wButtons & XINPUT_GAMEPAD_DPAD_UP)
293     Записывает в CurrentStates[X360ToXboxControllerMapping[13]] значение !!(XInputState.Gamepad.wButtons & XINPUT_GAMEPAD_DPAD_DOWN)
294     Записывает в CurrentStates[X360ToXboxControllerMapping[14]] значение !!(XInputState.Gamepad.wButtons & XINPUT_GAMEPAD_DPAD_LEFT)
295     Записывает в CurrentStates[X360ToXboxControllerMapping[15]] значение !!(XInputState.Gamepad.wButtons & XINPUT_GAMEPAD_DPAD_RIGHT)
296     Записывает в CurrentStates[X360ToXboxControllerMapping[16]] значение !!(XInputState.Gamepad.sThumbLY > XINPUT_GAMEPAD_LEFT_THUMB_DEADZONE)
297     Записывает в CurrentStates[X360ToXboxControllerMapping[17]] значение !!(XInputState.Gamepad.sThumbLY < -XINPUT_GAMEPAD_LEFT_THUMB_DEADZONE)
298     Записывает в CurrentStates[X360ToXboxControllerMapping[18]] значение !!(XInputState.Gamepad.sThumbLX < -XINPUT_GAMEPAD_LEFT_THUMB_DEADZONE)
299     Записывает в CurrentStates[X360ToXboxControllerMapping[19]] значение !!(XInputState.Gamepad.sThumbLX > XINPUT_GAMEPAD_LEFT_THUMB_DEADZONE)
300     Записывает в CurrentStates[X360ToXboxControllerMapping[20]] значение !!(XInputState.Gamepad.sThumbRY > XINPUT_GAMEPAD_RIGHT_THUMB_DEADZONE)
301     Записывает в CurrentStates[X360ToXboxControllerMapping[21]] значение !!(XInputState.Gamepad.sThumbRY < -XINPUT_GAMEPAD_RIGHT_THUMB_DEADZONE)
302     Записывает в CurrentStates[X360ToXboxControllerMapping[22]] значение !!(XInputState.Gamepad.sThumbRX < -XINPUT_GAMEPAD_RIGHT_THUMB_DEADZONE)
303     Записывает в CurrentStates[X360ToXboxControllerMapping[23]] значение !!(XInputState.Gamepad.sThumbRX > XINPUT_GAMEPAD_RIGHT_THUMB_DEADZONE)
306     Объявляет — auto OnControllerAnalog = [this, &PlatformUser, &InputDevice](const FName& GamePadKey, const auto NewAxisValue, const float NewAxisValueNormalized, auto& OldAxisValue, const auto DeadZone) { if (OldAxisValue != NewAxisValue || FMath::Abs((int32)NewAxisValue) > DeadZone) { MessageHandler->OnControllerAnalog(GamePadKey, PlatformUser, InputDevice, NewAxisValueNormalized); UE_LOGF(LogXInput, VeryVerbose, "[%s] PlatUser: %d DeviceId %d Key: '%ls'     Value: %.3f", __func__, PlatformUser.GetInternalId(), InputDevice.GetId(), *GamePadKey.ToString(), NewAxisValueNormalized); } OldAxisValue = NewAxisValue; };
317     Объявляет — const auto& Gamepad = XInputState.Gamepad;
319     Вызывает OnControllerAnalog(FGamepadKeyNames::LeftAnalogX, Gamepad.sThumbLX, ShortToNormalizedFloat(Gamepad.sThumbLX), ControllerState.LeftXAnalog, XINPUT_GAMEPAD_LEFT_THUMB_DEADZONE)
320     Вызывает OnControllerAnalog(FGamepadKeyNames::LeftAnalogY, Gamepad.sThumbLY, ShortToNormalizedFloat(Gamepad.sThumbLY), ControllerState.LeftYAnalog, XINPUT_GAMEPAD_LEFT_THUMB_DEADZONE)
322     Вызывает OnControllerAnalog(FGamepadKeyNames::RightAnalogX, Gamepad.sThumbRX, ShortToNormalizedFloat(Gamepad.sThumbRX), ControllerState.RightXAnalog, XINPUT_GAMEPAD_RIGHT_THUMB_DEADZONE)
323     Вызывает OnControllerAnalog(FGamepadKeyNames::RightAnalogY, Gamepad.sThumbRY, ShortToNormalizedFloat(Gamepad.sThumbRY), ControllerState.RightYAnalog, XINPUT_GAMEPAD_RIGHT_THUMB_DEADZONE)
325     Вызывает OnControllerAnalog(FGamepadKeyNames::LeftTriggerAnalog, Gamepad.bLeftTrigger, Gamepad.bLeftTrigger / 255.f, ControllerState.LeftTriggerAnalog, XINPUT_GAMEPAD_TRIGGER_THRESHOLD)
326     Вызывает OnControllerAnalog(FGamepadKeyNames::RightTriggerAnalog, Gamepad.bRightTrigger, Gamepad.bRightTrigger / 255.f, ControllerState.RightTriggerAnalog, XINPUT_GAMEPAD_TRIGGER_THRESHOLD)
328     Объявляет — const double CurrentTime = FPlatformTime::Seconds();
331     Цикл — for (int32 ButtonIndex = 0; ButtonIndex < MAX_NUM_CONTROLLER_BUTTONS; ++ButtonIndex)
333       Если (CurrentStates[ButtonIndex] != ControllerState.ButtonStates[ButtonIndex])
335         Если ( CurrentStates[ButtonIndex] )
337           Вызывает MessageHandler->OnControllerButtonPressed( Buttons[ButtonIndex], PlatformUser, InputDevice, false )
339           Вызывает UE_LOGF(LogXInput, Verbose, "[%s] OnControllerButtonPressed PlatUser: %d DeviceId %d Key: '%ls' bIsRepeat: false", __func__, PlatformUser.GetInternalId(), InputDevice.GetId(), *Buttons[ButtonIndex].ToString())
342         Иначе
344           Вызывает MessageHandler->OnControllerButtonReleased( Buttons[ButtonIndex], PlatformUser, InputDevice, false )
346           Вызывает UE_LOGF(LogXInput, Verbose, "[%s] OnControllerButtonReleased PlatUser: %d DeviceId %d Key: '%ls' bIsRepeat: false", __func__, PlatformUser.GetInternalId(), InputDevice.GetId(), *Buttons[ButtonIndex].ToString())
350         Если ( CurrentStates[ButtonIndex] != 0 )
353           Записывает в ControllerState.NextRepeatTime[ButtonIndex] значение CurrentTime + InitialButtonRepeatDelay
356       Иначе
356         Если ( CurrentStates[ButtonIndex] != 0 && ControllerState.NextRepeatTime[ButtonIndex] <= CurrentTime )
358           Вызывает MessageHandler->OnControllerButtonPressed( Buttons[ButtonIndex], PlatformUser, InputDevice, true )
360           Вызывает UE_LOGF(LogXInput, Verbose, "[%s] OnControllerButtonPressed PlatUser: %d DeviceId %d Key: '%ls' bIsRepeat: true", __func__, PlatformUser.GetInternalId(), InputDevice.GetId(), *Buttons[ButtonIndex].ToString())
364           Записывает в ControllerState.NextRepeatTime[ButtonIndex] значение CurrentTime + ButtonRepeatDelay
368       Записывает в ControllerState.ButtonStates[ButtonIndex] значение CurrentStates[ButtonIndex]
373     Объявляет — const float LargeValue = (ControllerState.ForceFeedback.LeftLarge > ControllerState.ForceFeedback.RightLarge ? ControllerState.ForceFeedback.LeftLarge : ControllerState.ForceFeedback.RightLarge);
374     Объявляет — const float SmallValue = (ControllerState.ForceFeedback.LeftSmall > ControllerState.ForceFeedback.RightSmall ? ControllerState.ForceFeedback.LeftSmall : ControllerState.ForceFeedback.RightSmall);
376     Если (!FMath::IsNearlyEqual(LargeValue, ControllerState.LastLargeValue) || !FMath::IsNearlyEqual(SmallValue, ControllerState.LastSmallValue))
378       Объявляет — XINPUT_VIBRATION VibrationState;
379       Записывает в VibrationState.wLeftMotorSpeed значение ( ::WORD ) ( LargeValue * 65535.0f )
380       Записывает в VibrationState.wRightMotorSpeed значение ( ::WORD ) ( SmallValue * 65535.0f )
382       Вызывает XInputSetState( ( ::DWORD ) ControllerState.ControllerId, &VibrationState )
384       Записывает в ControllerState.LastLargeValue значение LargeValue
385       Записывает в ControllerState.LastSmallValue значение SmallValue
389     Если (PlatformUser.IsValid())
391       Записывает в ControllerState.LastUsedValidPlatformUserId значение PlatformUser
397     Если (ConnectionState == EInputDeviceConnectionState::Disconnected)
399       Вызывает IPlatformInputDeviceMapper::Get().Internal_MapInputDeviceToUser(InputDevice, IPlatformInputDeviceMapper::Get().GetUserForUnpairedInputDevices(), ConnectionState)
404 Записывает в bNeedsControllerStateUpdate значение false
```

<a id="sym-794282"></a>

## XInputInterface::SendControllerEvents::__anon4ed9eee50102

Plugins/Runtime/Windows/XInputDevice/Source/XInputDevice/Private/XInputInterface.cpp, строка 306 · function

```
XInputInterface::SendControllerEvents::__anon4ed9eee50102(const FName& GamePadKey, const auto NewAxisValue, const float NewAxisValueNormalized, auto& OldAxisValue, const auto DeadZone)
```

Лямбда AST · строки 306–315

```
306 Захват лямбды — [this, &PlatformUser, &InputDevice]
307 Если (OldAxisValue != NewAxisValue || FMath::Abs((int32)NewAxisValue) > DeadZone)
309   Вызывает MessageHandler->OnControllerAnalog(GamePadKey, PlatformUser, InputDevice, NewAxisValueNormalized)
311   Вызывает UE_LOGF(LogXInput, VeryVerbose, "[%s] PlatUser: %d DeviceId %d Key: '%ls'     Value: %.3f", __func__, PlatformUser.GetInternalId(), InputDevice.GetId(), *GamePadKey.ToString(), NewAxisValueNormalized)
314 Записывает в OldAxisValue значение NewAxisValue
```

<a id="sym-794283"></a>

## XInputInterface::SetMessageHandler

Plugins/Runtime/Windows/XInputDevice/Source/XInputDevice/Private/XInputInterface.cpp, строка 408 · function

```
void XInputInterface::SetMessageHandler(const TSharedRef<FGenericApplicationMessageHandler> & InMessageHandler)
```

Выполняет присваивание MessageHandler из InMessageHandler. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 408–411

```
410 Записывает в MessageHandler значение InMessageHandler
```

<a id="sym-794284"></a>

## XInputInterface::SetDeviceProperty

Plugins/Runtime/Windows/XInputDevice/Source/XInputDevice/Private/XInputInterface.cpp, строка 413 · function

```
void XInputInterface::SetDeviceProperty(int32 ControllerId,const FInputDeviceProperty * Property)
```

AST · строки 413–429

```
416 Объявляет — static const FName UpdateRequestedName = TEXT("Request_Device_Update");
417 Если (Property)
419   Если (Property->Name == UpdateRequestedName)
421     Вызывает SetNeedsControllerStateUpdate()
423   Иначе
423     Если (Property->Name == FInputDeviceTriggerDynamicReleaseDeadZoneProperty::PropertyName())
425       Объявляет — const FInputDeviceTriggerDynamicReleaseDeadZoneProperty* TriggerReleaseThreshold = static_cast<const FInputDeviceTriggerDynamicReleaseDeadZoneProperty*>(Property);
426       Вызывает SetDynamicTriggerThreshold(ControllerId, TriggerReleaseThreshold->AffectedTriggers, TriggerReleaseThreshold->DeadZone)
```

<a id="sym-794285"></a>

## XInputInterface::SetChannelValue

Plugins/Runtime/Windows/XInputDevice/Source/XInputDevice/Private/XInputInterface.cpp, строка 431 · function

```
void XInputInterface::SetChannelValue(int32 ControllerId,const FForceFeedbackChannelType ChannelType,const float Value)
```

AST · строки 431–474

```
433 Объявляет — const FPlatformUserId UserId = IPlatformInputDeviceMapper::Get().GetPlatformUserForUserIndex(ControllerId);
435 Объявляет — UInputDeviceSubsystem* DeviceSubsystem = UInputDeviceSubsystem::Get();
436 Вызывает check(DeviceSubsystem)
439 Объявляет — const FInputDeviceId MostRecentDevice = DeviceSubsystem->GetLatestDeviceOfType(UserId, EHardwareDevicePrimaryType::Gamepad);
441 Если (ControllerId >= 0 && ControllerId < MAX_NUM_XINPUT_CONTROLLERS)
443   Цикл — for (int32 i = 0; i < MAX_NUM_XINPUT_CONTROLLERS; ++i)
445     Объявляет — FControllerState& ControllerState = ControllerStates[ i ];
447     Объявляет — const FInputDeviceId CurrentDeviceId = InternalDeviceIdMappings.FindDeviceId(ControllerState.ControllerId);
449     Если (ControllerState.bIsConnected && ControllerState.LastUsedValidPlatformUserId == UserId && CurrentDeviceId.IsValid() && MostRecentDevice == CurrentDeviceId)
453       Выбор ветви — switch( ChannelType )
455         Ветка FForceFeedbackChannelType::LEFT_LARGE
456           Записывает в ControllerState.ForceFeedback.LeftLarge значение Value
457           Выходит из ближайшего цикла или switch — break;
459         Ветка FForceFeedbackChannelType::LEFT_SMALL
460           Записывает в ControllerState.ForceFeedback.LeftSmall значение Value
461           Выходит из ближайшего цикла или switch — break;
463         Ветка FForceFeedbackChannelType::RIGHT_LARGE
464           Записывает в ControllerState.ForceFeedback.RightLarge значение Value
465           Выходит из ближайшего цикла или switch — break;
467         Ветка FForceFeedbackChannelType::RIGHT_SMALL
468           Записывает в ControllerState.ForceFeedback.RightSmall значение Value
469           Выходит из ближайшего цикла или switch — break;
```

<a id="sym-794286"></a>

## XInputInterface::SetChannelValues

Plugins/Runtime/Windows/XInputDevice/Source/XInputDevice/Private/XInputInterface.cpp, строка 476 · function

```
void XInputInterface::SetChannelValues(int32 ControllerId,const FForceFeedbackValues & Values)
```

AST · строки 476–509

```
478 Объявляет — const FPlatformUserId UserId = IPlatformInputDeviceMapper::Get().GetPlatformUserForUserIndex(ControllerId);
480 Объявляет — UInputDeviceSubsystem* DeviceSubsystem = UInputDeviceSubsystem::Get();
481 Вызывает check(DeviceSubsystem)
482 Объявляет — const FInputDeviceId MostRecentDevice = DeviceSubsystem->GetLatestDeviceOfType(UserId, EHardwareDevicePrimaryType::Gamepad);
484 Если (ControllerId >= 0 && ControllerId < MAX_NUM_XINPUT_CONTROLLERS)
486   Цикл — for (int32 i = 0; i < MAX_NUM_XINPUT_CONTROLLERS; ++i)
488     Объявляет — FControllerState& ControllerState = ControllerStates[ i ];
490     Объявляет — const FInputDeviceId CurrentDeviceId = InternalDeviceIdMappings.FindDeviceId(ControllerState.ControllerId);
492     Если (ControllerState.bIsConnected && ControllerState.LastUsedValidPlatformUserId == UserId)
495       Если (CurrentDeviceId.IsValid() && CurrentDeviceId == MostRecentDevice)
497         Записывает в ControllerState.ForceFeedback значение Values
502       Иначе
504         Записывает в ControllerState.ForceFeedback значение FForceFeedbackValues()
```

<a id="sym-794287"></a>

## XInputInterface::Create

Plugins/Runtime/Windows/XInputDevice/Source/XInputDevice/Private/XInputInterface.h, строка 28 · prototype

```
TSharedRef<XInputInterface> XInputInterface::Create(const TSharedRef<FGenericApplicationMessageHandler> & InMessageHandler,bool bShouldBePrimaryDevice)
```

[Разбор связанной реализации](symbols-0795.md#sym-794275)

<a id="sym-794288"></a>

## XInputInterface::SendControllerEvents

Plugins/Runtime/Windows/XInputDevice/Source/XInputDevice/Private/XInputInterface.h, строка 35 · prototype

```
void XInputInterface::SendControllerEvents()
```

[Разбор связанной реализации](symbols-0795.md#sym-794281)

Комментарий исходника

```
Poll for controller state and send events if needed

@param PathToJoystickCaptureWidget	The path to the joystick capture widget.  If invalid this function does not poll
```

<a id="sym-794289"></a>

## XInputInterface::SetMessageHandler

Plugins/Runtime/Windows/XInputDevice/Source/XInputDevice/Private/XInputInterface.h, строка 37 · prototype

```
void XInputInterface::SetMessageHandler(const TSharedRef<FGenericApplicationMessageHandler> & InMessageHandler)
```

[Разбор связанной реализации](symbols-0795.md#sym-794283)

<a id="sym-794290"></a>

## XInputInterface::SetNeedsControllerStateUpdate

Plugins/Runtime/Windows/XInputDevice/Source/XInputDevice/Private/XInputInterface.h, строка 39 · function

```
void XInputInterface::SetNeedsControllerStateUpdate()
```

Выполняет присваивание bNeedsControllerStateUpdate из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 39–39

```
39 Записывает в bNeedsControllerStateUpdate значение true
```

<a id="sym-794291"></a>

## XInputInterface::SetChannelValue

Plugins/Runtime/Windows/XInputDevice/Source/XInputDevice/Private/XInputInterface.h, строка 49 · prototype

```
void XInputInterface::SetChannelValue(int32 ControllerId,const FForceFeedbackChannelType ChannelType,const float Value)
```

[Разбор связанной реализации](symbols-0795.md#sym-794285)

Комментарий исходника

```
Sets the strength/speed of the given channel for the given controller id.
NOTE: If the channel is not supported, the call will silently fail

@param ControllerId the id of the controller whose value is to be set
@param ChannelType the type of channel whose value should be set
@param Value strength or speed of feedback, 0.0f to 1.0f. 0.0f will disable
```

<a id="sym-794292"></a>

## XInputInterface::SetDeviceProperty

Plugins/Runtime/Windows/XInputDevice/Source/XInputDevice/Private/XInputInterface.h, строка 58 · prototype

```
void XInputInterface::SetDeviceProperty(int32 ControllerId,const FInputDeviceProperty * Property)
```

[Разбор связанной реализации](symbols-0795.md#sym-794284)

Комментарий исходника

```
Sets a property for a given controller id.
Will be ignored for devices which don't support the property.

@param ControllerId the id of the controller whose property is to be applied
@param Property Base class pointer to property that will be applied
```

<a id="sym-794293"></a>

## XInputInterface::SetChannelValues

Plugins/Runtime/Windows/XInputDevice/Source/XInputDevice/Private/XInputInterface.h, строка 67 · prototype

```
void XInputInterface::SetChannelValues(int32 ControllerId,const FForceFeedbackValues & Values)
```

[Разбор связанной реализации](symbols-0795.md#sym-794286)

Комментарий исходника

```
Sets the strength/speed of all the channels for the given controller id.
NOTE: Unsupported channels are silently ignored

@param ControllerId the id of the controller whose value is to be set
@param Values strength or speed of feedback for all channels
```

<a id="sym-794294"></a>

## XInputInterface::IsGamepadAttached

Plugins/Runtime/Windows/XInputDevice/Source/XInputDevice/Private/XInputInterface.h, строка 69 · function

```
bool XInputInterface::IsGamepadAttached() const
```

AST · строки 69–69

```
69 Возвращает bIsGamepadAttached
```

<a id="sym-794295"></a>

## XInputInterface::Tick

Plugins/Runtime/Windows/XInputDevice/Source/XInputDevice/Private/XInputInterface.h, строка 70 · function

```
void XInputInterface::Tick(float DeltaTime)
```

Границы Ctags · строки 70–70

```
70 Пустое тело функции.
```

<a id="sym-794296"></a>

## XInputInterface::Exec

Plugins/Runtime/Windows/XInputDevice/Source/XInputDevice/Private/XInputInterface.h, строка 71 · function

```
bool XInputInterface::Exec(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 71–71

```
71 Возвращает false
```

<a id="sym-794297"></a>

## XInputInterface::GetThreadAffinity

Plugins/Runtime/Windows/XInputDevice/Source/XInputDevice/Private/XInputInterface.h, строка 74 · function

```
EInputDeviceThreadAffinity XInputInterface::GetThreadAffinity() const
```

AST · строки 74–74

```
74 Возвращает EInputDeviceThreadAffinity::InputThreadSafe
```

<a id="sym-794298"></a>

## XInputInterface::XInputInterface

Plugins/Runtime/Windows/XInputDevice/Source/XInputDevice/Private/XInputInterface.h, строка 78 · prototype

```
XInputInterface::XInputInterface(const TSharedRef<FGenericApplicationMessageHandler> & MessageHandler,bool bShouldBePrimaryDevice)
```

[Разбор связанной реализации](symbols-0795.md#sym-794276)

<a id="sym-794299"></a>

## XInputInterface::GetPlatformUserAndDevice

Plugins/Runtime/Windows/XInputDevice/Source/XInputDevice/Private/XInputInterface.h, строка 83 · prototype

```
void XInputInterface::GetPlatformUserAndDevice(int32 InControllerId,EInputDeviceConnectionState InDeviceState,FPlatformUserId & OutPlatformUserId,FInputDeviceId & OutDeviceId)
```

[Разбор связанной реализации](symbols-0795.md#sym-794278)

Комментарий исходника

```
Maps the given controller id to the platform user and device id. It will use the device mapper when used with the input system.
```

<a id="sym-794300"></a>

## XInputInterface::SetDynamicTriggerThreshold

Plugins/Runtime/Windows/XInputDevice/Source/XInputDevice/Private/XInputInterface.h, строка 86 · prototype

```
void XInputInterface::SetDynamicTriggerThreshold(const int32 ControllerId,const EInputDeviceTriggerMask TriggerMask,const float Threshold)
```

[Разбор связанной реализации](symbols-0795.md#sym-794279)

Комментарий исходника

```
Sets dynamic trigger release threshold for the given trigger(s) on the given controller.
```

<a id="sym-794301"></a>

## FXInputDeviceModule::CreateInputDevice

Plugins/Runtime/Windows/XInputDevice/Source/XInputDevice/Public/XInputDeviceModule.h, строка 14 · prototype

```
TSharedPtr<IInputDevice> FXInputDeviceModule::CreateInputDevice(const TSharedRef<FGenericApplicationMessageHandler> & InMessageHandler)
```

[Разбор связанной реализации](symbols-0795.md#sym-794271)

Комментарий исходника

```
~ Begin IInputDeviceModule interface
```

<a id="sym-794302"></a>

## FXInputDeviceModule::CreateInputDevice

Plugins/Runtime/Windows/XInputDevice/Source/XInputDevice/Public/XInputDeviceModule.h, строка 15 · prototype

```
TSharedPtr<IInputDevice> FXInputDeviceModule::CreateInputDevice(const TSharedRef<FGenericApplicationMessageHandler> & InMessageHandler,FInputDeviceCreationParameters InParameters)
```

[Разбор связанной реализации](symbols-0795.md#sym-794272)

<a id="sym-794303"></a>

## FXInputDeviceModule::GetPreferredDeviceAPIString

Plugins/Runtime/Windows/XInputDevice/Source/XInputDevice/Public/XInputDeviceModule.h, строка 16 · prototype

```
const TCHAR * FXInputDeviceModule::GetPreferredDeviceAPIString() const
```

[Разбор связанной реализации](symbols-0795.md#sym-794273)

<a id="sym-794304"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/WindowsDeviceProfileSelector/Source/WindowsDeviceProfileSelector/Private/WindowsDeviceProfileSelectorModule.cpp, строка 12 · prototype

```
IMPLEMENT_MODULE(FWindowsDeviceProfileSelectorModule,WindowsDeviceProfileSelector)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-794305"></a>

## GetRHIDeviceProfileNames

Plugins/Runtime/WindowsDeviceProfileSelector/Source/WindowsDeviceProfileSelector/Private/WindowsDeviceProfileSelectorModule.cpp, строка 15 · function

```
TSet<FString> GetRHIDeviceProfileNames(const FString & BaseProfileName)
```

AST · строки 15–45

```
20 Перебор — for (TCHAR C : BaseProfileName)
22   Вызывает checkf(FChar::IsAlnum(C) || C == TCHAR('_'), TEXT("BaseProfileName '%s' contains unexpected character '%c'"), *BaseProfileName, C)
26 Объявляет — TSet<FString> RHIProfileNames;
27 Объявляет — const FConfigFile* DeviceProfilesConfig = GConfig->Find(GDeviceProfilesIni);
28 Если (DeviceProfilesConfig == nullptr)
30   Возвращает RHIProfileNames
33 Объявляет — const FRegexPattern RHIProfilePattern( FString::Printf(TEXT("^%s_(\\w+) DeviceProfile$"), *BaseProfileName));
35 Объявляет — const int32 DeviceProfileSuffixLen = FString(TEXT(" DeviceProfile")).Len();
36 Перебор — for (const auto& [SectionName, Section] : *DeviceProfilesConfig)
38   Объявляет — FRegexMatcher Matcher(RHIProfilePattern, SectionName);
39   Если (Matcher.FindNext())
41     Вызывает RHIProfileNames.Add(SectionName.Left(SectionName.Len() - DeviceProfileSuffixLen))
44 Возвращает RHIProfileNames
```

<a id="sym-794306"></a>

## FWindowsDeviceProfileSelectorModule::StartupModule

Plugins/Runtime/WindowsDeviceProfileSelector/Source/WindowsDeviceProfileSelector/Private/WindowsDeviceProfileSelectorModule.cpp, строка 48 · function

```
void FWindowsDeviceProfileSelectorModule::StartupModule()
```

AST · строки 48–50

```
49 Пустое тело функции.
```

<a id="sym-794307"></a>

## FWindowsDeviceProfileSelectorModule::ShutdownModule

Plugins/Runtime/WindowsDeviceProfileSelector/Source/WindowsDeviceProfileSelector/Private/WindowsDeviceProfileSelectorModule.cpp, строка 53 · function

```
void FWindowsDeviceProfileSelectorModule::ShutdownModule()
```

AST · строки 53–55

```
54 Пустое тело функции.
```

<a id="sym-794308"></a>

## FWindowsDeviceProfileSelectorModule::GetRuntimeDeviceProfileName

Plugins/Runtime/WindowsDeviceProfileSelector/Source/WindowsDeviceProfileSelector/Private/WindowsDeviceProfileSelectorModule.cpp, строка 57 · function

```
const FString FWindowsDeviceProfileSelectorModule::GetRuntimeDeviceProfileName()
```

AST · строки 57–112

```
59 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FWindowsDeviceProfileSelectorModule::GetRuntimeDeviceProfileName)
61 Объявляет — static FString ProfileName;
63 Если (ProfileName.IsEmpty())
65   Ветка препроцессора — #if defined(WINDOWS_OVERRIDE_DEVICEPROFILE_NAME)
67     Записывает в ProfileName значение WINDOWS_OVERRIDE_DEVICEPROFILE_NAME
68     Ветка препроцессора — #elif UE_IS_COOKED_EDITOR
70       Записывает в ProfileName значение TEXT("WindowsCookedEditor")
71       Ветка препроцессора — #else
73         Записывает в ProfileName значение FPlatformProperties::PlatformName()
76   Если (FApp::CanEverRender())
80     Объявляет — TSet<FString> ConfigRHIProfileNames = GetRHIDeviceProfileNames(ProfileName);
82     Если (ConfigRHIProfileNames.Num() > 0)
84       Объявляет — FString TmpProfileName = ProfileName + TCHAR('_') + GetSelectedDynamicRHIModuleName(false);
85       Если (ConfigRHIProfileNames.Contains(TmpProfileName))
88         Записывает в ProfileName значение MoveTemp(TmpProfileName)
90       Иначе
90         Если (TmpProfileName.Contains(TEXT("_ES31")))
92           Записывает в TmpProfileName значение ProfileName + TEXT("_ES31")
93           Если (ConfigRHIProfileNames.Contains(TmpProfileName))
96             Записывает в ProfileName значение MoveTemp(TmpProfileName)
104 Объявляет — const FString* ConfigProfile = FPlatformMisc::GetConfigRulesVariable(TEXT("Profile"));
105 Если (ConfigProfile != nullptr)
107   Записывает в ProfileName значение *ConfigProfile
108   Вызывает UE_LOGF(LogWindows, Log, "Using ConfigRules Profile: [%ls]", *ProfileName)
111 Возвращает ProfileName
```

<a id="sym-794309"></a>

## FWindowsDeviceProfileSelectorModule::GetRuntimeDeviceProfileName

Plugins/Runtime/WindowsDeviceProfileSelector/Source/WindowsDeviceProfileSelector/Private/WindowsDeviceProfileSelectorModule.h, строка 17 · prototype

```
const FString FWindowsDeviceProfileSelectorModule::GetRuntimeDeviceProfileName()
```

[Разбор связанной реализации](symbols-0795.md#sym-794308)

Комментарий исходника

```
~ Begin IDeviceProfileSelectorModule Interface
```

<a id="sym-794310"></a>

## FWindowsDeviceProfileSelectorModule::StartupModule

Plugins/Runtime/WindowsDeviceProfileSelector/Source/WindowsDeviceProfileSelector/Private/WindowsDeviceProfileSelectorModule.h, строка 22 · prototype

```
void FWindowsDeviceProfileSelectorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0795.md#sym-794306)

Комментарий исходника

```
~ Begin IModuleInterface Interface
```

<a id="sym-794311"></a>

## FWindowsDeviceProfileSelectorModule::ShutdownModule

Plugins/Runtime/WindowsDeviceProfileSelector/Source/WindowsDeviceProfileSelector/Private/WindowsDeviceProfileSelectorModule.h, строка 23 · prototype

```
void FWindowsDeviceProfileSelectorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0795.md#sym-794307)

<a id="sym-794312"></a>

## FWindowsDeviceProfileSelectorModule::~FWindowsDeviceProfileSelectorModule

Plugins/Runtime/WindowsDeviceProfileSelector/Source/WindowsDeviceProfileSelector/Private/WindowsDeviceProfileSelectorModule.h, строка 30 · prototype

```
FWindowsDeviceProfileSelectorModule::~FWindowsDeviceProfileSelectorModule()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-794313"></a>

## FWindowsMoviePlayerModule::StartupModule

Plugins/Runtime/WindowsMoviePlayer/Source/WindowsMoviePlayer/Private/WindowsMoviePlayer.cpp, строка 21 · function

```
void FWindowsMoviePlayerModule::StartupModule()
```

AST · строки 21–50

```
23 Объявляет — bool bLoadSuccessful = true;
25 Если (!LoadMediaLibrary(TEXT("shlwapi.dll")))
27   Записывает в bLoadSuccessful значение false
29 Если (!LoadMediaLibrary(TEXT("mf.dll")))
31   Записывает в bLoadSuccessful значение false
33 Если (!LoadMediaLibrary(TEXT("mfplat.dll")))
35   Записывает в bLoadSuccessful значение false
37 Если (!LoadMediaLibrary(TEXT("mfplay.dll")))
39   Записывает в bLoadSuccessful значение false
42 Если ( bLoadSuccessful )
44   Объявляет — HRESULT Hr = MFStartup(MF_VERSION);
45   Вызывает check(SUCCEEDED(Hr))
47   Записывает в MovieStreamer значение MakeShareable(new FMediaFoundationMovieStreamer)
48   Вызывает FCoreDelegates::RegisterMovieStreamerDelegate.Broadcast(MovieStreamer)
```

<a id="sym-794314"></a>

## FWindowsMoviePlayerModule::ShutdownModule

Plugins/Runtime/WindowsMoviePlayer/Source/WindowsMoviePlayer/Private/WindowsMoviePlayer.cpp, строка 52 · function

```
void FWindowsMoviePlayerModule::ShutdownModule()
```

AST · строки 52–60

```
54 Если ( MovieStreamer.IsValid())
56   Вызывает FCoreDelegates::UnRegisterMovieStreamerDelegate.Broadcast(MovieStreamer)
57   Вызывает MovieStreamer.Reset()
58   Вызывает MFShutdown()
```

<a id="sym-794315"></a>

## FWindowsMoviePlayerModule::LoadMediaLibrary

Plugins/Runtime/WindowsMoviePlayer/Source/WindowsMoviePlayer/Private/WindowsMoviePlayer.cpp, строка 62 · function

```
bool FWindowsMoviePlayerModule::LoadMediaLibrary(const FString & Library)
```

AST · строки 62–80

```
64 Если (LoadLibraryW(*Library) == NULL)
66   Объявляет — uint32 ErrorCode = GetLastError();
67   Если (ErrorCode == ERROR_MOD_NOT_FOUND)
69     Вызывает UE_LOGF(LogWindowsMoviePlayer, Log, "Could not load %ls. Library not found.", *Library)
71   Иначе
73     Вызывает UE_LOGF(LogWindowsMoviePlayer, Warning, "Could not load %ls. Error=%d", *Library, ErrorCode)
76   Возвращает false
79 Возвращает true
```

<a id="sym-794316"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/WindowsMoviePlayer/Source/WindowsMoviePlayer/Private/WindowsMovieStreamer.cpp, строка 31 · prototype

```
DEFINE_LOG_CATEGORY(LogWindowsMoviePlayer)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-794317"></a>

## FMediaFoundationMovieStreamer::FMediaFoundationMovieStreamer

Plugins/Runtime/WindowsMoviePlayer/Source/WindowsMoviePlayer/Private/WindowsMovieStreamer.cpp, строка 33 · function

```
FMediaFoundationMovieStreamer::FMediaFoundationMovieStreamer()
```

AST · строки 33–41

```
34 Инициализирует — : TextureData() , VideoPlayer(NULL) , SampleGrabberCallback(NULL) , bUseSound(true)
39 Записывает в MovieViewport значение MakeShareable(new FMovieViewport())
40 Записывает в PlaybackType значение MT_Normal
```

<a id="sym-794318"></a>

## FMediaFoundationMovieStreamer::~FMediaFoundationMovieStreamer

Plugins/Runtime/WindowsMoviePlayer/Source/WindowsMoviePlayer/Private/WindowsMovieStreamer.cpp, строка 43 · function

```
FMediaFoundationMovieStreamer::~FMediaFoundationMovieStreamer()
```

AST · строки 43–51

```
45 Вызывает CloseMovie()
46 Вызывает CleanupRenderingResources()
48 Вызывает FlushRenderingCommands()
50 Вызывает TextureFreeList.Empty()
```

<a id="sym-794319"></a>

## FMediaFoundationMovieStreamer::Init

Plugins/Runtime/WindowsMoviePlayer/Source/WindowsMoviePlayer/Private/WindowsMovieStreamer.cpp, строка 53 · function

```
bool FMediaFoundationMovieStreamer::Init(const TArray<FString> & MoviePaths,TEnumAsByte<EMoviePlaybackType> inPlaybackType)
```

AST · строки 53–67

```
55 Если (MoviePaths.Num() == 0)
57   Возвращает false
60 Записывает в MovieIndex значение 0
61 Записывает в PlaybackType значение inPlaybackType
62 Записывает в StoredMoviePaths значение MoviePaths
64 Вызывает MovieViewport->SetTexture(nullptr)
66 Возвращает OpenNextMovie()
```

<a id="sym-794320"></a>

## FMediaFoundationMovieStreamer::ForceCompletion

Plugins/Runtime/WindowsMoviePlayer/Source/WindowsMoviePlayer/Private/WindowsMovieStreamer.cpp, строка 69 · function

```
void FMediaFoundationMovieStreamer::ForceCompletion()
```

Передаёт управление CloseMovie без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 69–72

```
71 Вызывает CloseMovie()
```

<a id="sym-794321"></a>

## FMediaFoundationMovieStreamer::ConvertSample

Plugins/Runtime/WindowsMoviePlayer/Source/WindowsMoviePlayer/Private/WindowsMovieStreamer.cpp, строка 74 · function

```
void FMediaFoundationMovieStreamer::ConvertSample(FRHICommandList & RHICmdList)
```

AST · строки 74–169

```
76 Объявляет — const bool SrgbOutput = false;
77 Объявляет — const bool bSampleIsOutputSrgb = false;
79 Объявляет — const FMovieTrackFormat& SourceFormat = VideoPlayer->GetVideoTrackFormat();
80 Объявляет — const EPixelFormat InputPixelFormat = PF_B8G8R8A8;
83 Объявляет — const bool SrgbTexture = false;
84 Объявляет — const ETextureCreateFlags InputCreateFlags = SrgbTexture ? TexCreate_SRGB : TexCreate_None;
87 Если (!InputTarget.IsValid() || (InputTarget->GetSizeXY() != SourceFormat.BufferDim) || (InputTarget->GetFormat() != InputPixelFormat) || ((InputTarget->GetFlags() & TexCreate_SRGB) != InputCreateFlags))
89   Объявляет — const FRHITextureCreateDesc Desc = FRHITextureCreateDesc::Create2D(TEXT("FMediaFoundationMovieStreamer")) .SetExtent(SourceFormat.BufferDim) .SetFormat(InputPixelFormat) .SetFlags(InputCreateFlags | ETextureCreateFlags::RenderTargetable | ETextureCreateFlags::ShaderResource) .SetInitialState(ERHIAccess::SRVMask);
96   Записывает в InputTarget значение RHICmdList.CreateTexture(Desc)
100 Объявляет — FUpdateTextureRegion2D Region(0, 0, 0, 0, SourceFormat.BufferDim.X, SourceFormat.BufferDim.Y);
101 Вызывает RHICmdList.UpdateTexture2D(InputTarget, 0, Region, SourceFormat.BufferStride, TextureData.GetData())
104 Объявляет — const FIntPoint OutputDim = SourceFormat.OutputDim;
106 Объявляет — FSlateTexture2DRHIRef* CurrentTexture = Texture.Get();
107 Объявляет — FRHITexture* RenderTarget = CurrentTexture->GetRHIRef();
110 Вызывает RHICmdList.Transition(FRHITransitionInfo(RenderTarget, ERHIAccess::Unknown, ERHIAccess::RTV))
112 Объявляет — FRHIRenderPassInfo RPInfo(RenderTarget, ERenderTargetActions::Load_Store);
113 Вызывает RHICmdList.BeginRenderPass(RPInfo, TEXT("WindowsMovieConvertSample"))
115 Объявляет — FGraphicsPipelineStateInitializer GraphicsPSOInit;
117 Вызывает RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit)
118 Вызывает RHICmdList.SetViewport(0, 0, 0.0f, OutputDim.X, OutputDim.Y, 1.0f)
120 Записывает в GraphicsPSOInit.DepthStencilState значение TStaticDepthStencilState<false, CF_Always>::GetRHI()
121 Записывает в GraphicsPSOInit.RasterizerState значение TStaticRasterizerState<>::GetRHI()
122 Записывает в GraphicsPSOInit.BlendState значение TStaticBlendStateWriteMask<CW_RGBA, CW_NONE, CW_NONE, CW_NONE, CW_NONE, CW_NONE, CW_NONE, CW_NONE>::GetRHI()
123 Записывает в GraphicsPSOInit.PrimitiveType значение PT_TriangleStrip
126 Объявляет — auto ShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
127 Объявляет — TShaderMapRef<FMediaShadersVS> VertexShader(ShaderMap);
129 Записывает в GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI значение GMediaVertexDeclaration.VertexDeclarationRHI
130 Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение VertexShader.GetVertexShader()
132 Объявляет — bool bValidFormat = true;
133 Выбор ветви — switch (SourceFormat.SampleFormat)
135   Ветка EMediaTextureSampleFormat::CharBMP
137     Объявляет — TShaderMapRef<FBMPConvertPS> ConvertShader(ShaderMap);
138     Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение ConvertShader.GetPixelShader()
139     Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0)
140     Вызывает SetShaderParametersLegacyPS(RHICmdList, ConvertShader, InputTarget, OutputDim, bSampleIsOutputSrgb && !SrgbOutput)
142     Выходит из ближайшего цикла или switch — break;
144   Ветка EMediaTextureSampleFormat::CharYUY2
146     Объявляет — TShaderMapRef<FYUY2ConvertPS> ConvertShader(ShaderMap);
147     Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение ConvertShader.GetPixelShader()
148     Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0)
149     Вызывает SetShaderParametersLegacyPS(RHICmdList, ConvertShader, InputTarget, OutputDim, MediaShaders::YuvToRgbRec709Scaled, MediaShaders::YUVOffset8bits, bSampleIsOutputSrgb)
151     Выходит из ближайшего цикла или switch — break;
153   Ветка default
154     Записывает в bValidFormat значение false
157 Если (bValidFormat)
160   Объявляет — FBufferRHIRef VertexBuffer = CreateTempMediaVertexBuffer(RHICmdList);
161   Вызывает RHICmdList.SetStreamSource(0, VertexBuffer, 0)
163   Вызывает RHICmdList.SetViewport(0, 0, 0.0f, OutputDim.X, OutputDim.Y, 1.0f)
164   Вызывает RHICmdList.DrawPrimitive(0, 2, 1)
167 Вызывает RHICmdList.EndRenderPass()
168 Вызывает RHICmdList.Transition(FRHITransitionInfo(RenderTarget, ERHIAccess::Unknown, ERHIAccess::SRVGraphics))
```

<a id="sym-794322"></a>

## FMediaFoundationMovieStreamer::Tick

Plugins/Runtime/WindowsMoviePlayer/Source/WindowsMoviePlayer/Private/WindowsMovieStreamer.cpp, строка 171 · function

```
bool FMediaFoundationMovieStreamer::Tick(FRHICommandListBase & RHICmdList,float DeltaTime)
```

AST · строки 171–237

```
173 Объявляет — FSlateTexture2DRHIRef* CurrentTexture = Texture.Get();
175 Если (CurrentTexture && !CurrentTexture->IsInitialized())
177   Вызывает CurrentTexture->InitResource(RHICmdList)
180 Если (CurrentTexture && SampleGrabberCallback->GetIsSampleReadyToUpdate())
182   Объявляет — const FMovieTrackFormat& SourceFormat = VideoPlayer->GetVideoTrackFormat();
183   Если (SourceFormat.SampleFormat == EMediaTextureSampleFormat::CharBGRA && SourceFormat.BufferDim == SourceFormat.OutputDim)
185     Объявляет — uint32 Stride;
186     Объявляет — uint8* DestTextureData = (uint8*)RHICmdList.GetAsImmediate().LockTexture2D( CurrentTexture->GetTypedResource(), 0, RLM_WriteOnly, Stride, false );
187     Вызывает FMemory::Memcpy( DestTextureData, TextureData.GetData(), TextureData.Num())
188     Вызывает RHICmdList.GetAsImmediate().UnlockTexture2D( CurrentTexture->GetTypedResource(), 0, false )
190   Иначе
192     Вызывает ConvertSample(RHICmdList.GetAsImmediate())
195   Если (MovieViewport->GetViewportRenderTargetTexture() == nullptr)
197     Вызывает MovieViewport->SetTexture(Texture)
200   Вызывает SampleGrabberCallback->SetNeedNewSample()
203 Если (!VideoPlayer->MovieIsRunning())
206   Если (VideoPlayer->FailedToCreateMediaSink() && bUseSound)
209     Записывает в bUseSound значение false
210     Операция — --MovieIndex
213   Вызывает CloseMovie()
214   Если ((MovieIndex + 1) < StoredMoviePaths.Num())
216     Операция — ++MovieIndex
217     Если (OpenNextMovie())
219       Вызывает MovieViewport->SetTexture(Texture)
222   Иначе
222     Если (PlaybackType != MT_Normal)
224       Записывает в MovieIndex значение PlaybackType == MT_LoadingLoop ? StoredMoviePaths.Num() - 1 : 0
225       Если (OpenNextMovie())
227         Вызывает MovieViewport->SetTexture(Texture)
230     Иначе
232       Возвращает true
236 Возвращает false
```

<a id="sym-794323"></a>

## FMediaFoundationMovieStreamer::GetMovieName

Plugins/Runtime/WindowsMoviePlayer/Source/WindowsMoviePlayer/Private/WindowsMovieStreamer.cpp, строка 239 · function

```
FString FMediaFoundationMovieStreamer::GetMovieName()
```

AST · строки 239–242

```
241 Возвращает StoredMoviePaths.IsValidIndex(MovieIndex) ? StoredMoviePaths[MovieIndex] : TEXT("")
```

<a id="sym-794324"></a>

## FMediaFoundationMovieStreamer::IsLastMovieInPlaylist

Plugins/Runtime/WindowsMoviePlayer/Source/WindowsMoviePlayer/Private/WindowsMovieStreamer.cpp, строка 244 · function

```
bool FMediaFoundationMovieStreamer::IsLastMovieInPlaylist()
```

AST · строки 244–247

```
246 Возвращает MovieIndex == (StoredMoviePaths.Num() - 1)
```

<a id="sym-794325"></a>

## FMediaFoundationMovieStreamer::Cleanup

Plugins/Runtime/WindowsMoviePlayer/Source/WindowsMoviePlayer/Private/WindowsMovieStreamer.cpp, строка 250 · function

```
void FMediaFoundationMovieStreamer::Cleanup()
```

Передаёт управление CleanupRenderingResources без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 250–253

```
252 Вызывает CleanupRenderingResources()
```

<a id="sym-794326"></a>

## FMediaFoundationMovieStreamer::OpenNextMovie

Plugins/Runtime/WindowsMoviePlayer/Source/WindowsMoviePlayer/Private/WindowsMovieStreamer.cpp, строка 255 · function

```
bool FMediaFoundationMovieStreamer::OpenNextMovie()
```

AST · строки 255–303

```
257 Вызывает check(StoredMoviePaths.Num() > 0 && MovieIndex < StoredMoviePaths.Num())
258 Объявляет — FString MoviePath = FPaths::ProjectContentDir() + TEXT("Movies/") + StoredMoviePaths[MovieIndex];
260 Записывает в SampleGrabberCallback значение new FSampleGrabberCallback(TextureData)
262 Записывает в VideoPlayer значение new FVideoPlayer()
263 Объявляет — FIntPoint VideoDimensions = VideoPlayer->OpenFile(MoviePath, SampleGrabberCallback, bUseSound);
265 Если ( VideoDimensions != FIntPoint::ZeroValue )
267   Вызывает TextureData.Empty()
269   Если ( TextureFreeList.Num() > 0 )
271     Записывает в Texture значение TextureFreeList.Pop()
273     Если ( Texture->GetWidth() != VideoDimensions.X || Texture->GetHeight() != VideoDimensions.Y )
275       Объявляет — FSlateTexture2DRHIRef* TextureRHIRef = Texture.Get();
276       Вызывает ENQUEUE_RENDER_COMMAND(UpdateMovieTexture)( [TextureRHIRef, VideoDimensions](FRHICommandListImmediate& RHICmdList) { TextureRHIRef->Resize(VideoDimensions.X, VideoDimensions.Y); })
283   Иначе
285     Объявляет — const bool bCreateEmptyTexture = true;
286     Записывает в Texture значение MakeShareable(new FSlateTexture2DRHIRef(VideoDimensions.X, VideoDimensions.Y, PF_B8G8R8A8, NULL, TexCreate_RenderTargetable, bCreateEmptyTexture))
288     Объявляет — FSlateTexture2DRHIRef* TextureRHIRef = Texture.Get();
289     Вызывает ENQUEUE_RENDER_COMMAND(InitMovieTexture)( [TextureRHIRef](FRHICommandListImmediate& RHICmdList) { TextureRHIRef->InitResource(RHICmdList); })
296   Вызывает VideoPlayer->StartPlayback()
297   Возвращает true
299 Иначе
301   Возвращает false
```

<a id="sym-794327"></a>

## FMediaFoundationMovieStreamer::OpenNextMovie::__anon6adafa200102

Plugins/Runtime/WindowsMoviePlayer/Source/WindowsMoviePlayer/Private/WindowsMovieStreamer.cpp, строка 278 · function

```
FMediaFoundationMovieStreamer::OpenNextMovie::__anon6adafa200102(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 278–280

```
277 Захват лямбды — [TextureRHIRef, VideoDimensions]
279 Вызывает TextureRHIRef->Resize(VideoDimensions.X, VideoDimensions.Y)
```

<a id="sym-794328"></a>

## FMediaFoundationMovieStreamer::OpenNextMovie::__anon6adafa200202

Plugins/Runtime/WindowsMoviePlayer/Source/WindowsMoviePlayer/Private/WindowsMovieStreamer.cpp, строка 291 · function

```
FMediaFoundationMovieStreamer::OpenNextMovie::__anon6adafa200202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 291–293

```
290 Захват лямбды — [TextureRHIRef]
292 Вызывает TextureRHIRef->InitResource(RHICmdList)
```

<a id="sym-794329"></a>

## FMediaFoundationMovieStreamer::CloseMovie

Plugins/Runtime/WindowsMoviePlayer/Source/WindowsMoviePlayer/Private/WindowsMovieStreamer.cpp, строка 305 · function

```
void FMediaFoundationMovieStreamer::CloseMovie()
```

AST · строки 305–328

```
307 Вызывает BroadcastCurrentMovieClipFinished(GetMovieName())
309 Если (Texture.IsValid())
311   Вызывает TextureFreeList.Add(Texture)
313   Вызывает MovieViewport->SetTexture(NULL)
314   Вызывает Texture.Reset()
317 Если (VideoPlayer)
319   Вызывает VideoPlayer->Shutdown()
320   Вызывает VideoPlayer->Release()
321   Записывает в VideoPlayer значение NULL
323 Если (SampleGrabberCallback)
325   Вызывает SampleGrabberCallback->Release()
326   Записывает в SampleGrabberCallback значение NULL
```

<a id="sym-794330"></a>

## FMediaFoundationMovieStreamer::CleanupRenderingResources

Plugins/Runtime/WindowsMoviePlayer/Source/WindowsMoviePlayer/Private/WindowsMovieStreamer.cpp, строка 330 · function

```
void FMediaFoundationMovieStreamer::CleanupRenderingResources()
```

AST · строки 330–338

```
332 Цикл — for( int32 TextureIndex = 0; TextureIndex < TextureFreeList.Num(); ++TextureIndex )
334   Вызывает BeginReleaseResource( TextureFreeList[TextureIndex].Get() )
337 Вызывает InputTarget.SafeRelease()
```

<a id="sym-794331"></a>

## FVideoPlayer::QueryInterface

Plugins/Runtime/WindowsMoviePlayer/Source/WindowsMoviePlayer/Private/WindowsMovieStreamer.cpp, строка 344 · function

```
STDMETHODIMP FVideoPlayer::QueryInterface(REFIID RefID,void ** Object)
```

AST · строки 344–352

```
346 Объявляет — static const QITAB QITab[] = { QITABENT(FVideoPlayer, IMFAsyncCallback), { 0 } };
351 Возвращает QISearch(this, QITab, RefID, Object)
```

<a id="sym-794332"></a>

## STDMETHODIMP_

Plugins/Runtime/WindowsMoviePlayer/Source/WindowsMoviePlayer/Private/WindowsMovieStreamer.cpp, строка 357 · function

```
STDMETHODIMP_(ULONG)
```

Возвращает результат FPlatformAtomics::InterlockedIncrement с аргументами &RefCount. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 357–360

```
359 Возвращает FPlatformAtomics::InterlockedIncrement(&RefCount)
```

<a id="sym-794333"></a>

## STDMETHODIMP_

Plugins/Runtime/WindowsMoviePlayer/Source/WindowsMoviePlayer/Private/WindowsMovieStreamer.cpp, строка 362 · function

```
STDMETHODIMP_(ULONG)
```

Границы Ctags · строки 362–367

```
364 Объявляет — int32 Ref = FPlatformAtomics::InterlockedDecrement(&RefCount);
365 Если (Ref == 0)
365   Операция — delete this
366 Возвращает Ref
```

<a id="sym-794334"></a>

## FVideoPlayer::Invoke

Plugins/Runtime/WindowsMoviePlayer/Source/WindowsMoviePlayer/Private/WindowsMovieStreamer.cpp, строка 369 · function

```
HRESULT FVideoPlayer::Invoke(IMFAsyncResult * AsyncResult)
```

AST · строки 369–458

```
371 Объявляет — TComPtr<IMFMediaEvent> Event;
372 Объявляет — HRESULT HResult = MediaSession->EndGetEvent(AsyncResult, &Event);
373 Если (FAILED(HResult))
375   Возвращает S_OK
379 Объявляет — MediaEventType EventType = MEUnknown;
380 Записывает в HResult значение Event->GetType(&EventType)
381 Если (FAILED(HResult))
383   Возвращает S_OK
387 Объявляет — HRESULT EventStatus = S_FALSE;
388 Записывает в HResult значение Event->GetStatus(&EventStatus)
389 Если (FAILED(HResult))
391   Возвращает S_OK
394 Объявляет — bool bRequestNextEvent = true;
395 Объявляет — bool bFinishedAndClose = false;
396 Выбор ветви — switch (EventType)
398   Ветка MESinkInvalidated
400     Записывает в bFinishedAndClose значение true
401     Выходит из ближайшего цикла или switch — break;
403   Ветка MESessionClosed
404     Записывает в bFinishedAndClose значение true
405     Выходит из ближайшего цикла или switch — break;
407   Ветка MESessionTopologySet
408     Если (!SUCCEEDED(EventStatus))
410       Если (EventStatus == MF_E_CANNOT_CREATE_SINK)
412         Записывает в bFailedToCreateMediaSink значение true
416       Записывает в bFinishedAndClose значение true
418     Выходит из ближайшего цикла или switch — break;
420   Ветка MEEndOfPresentation
421     Если (MovieIsRunning())
423       Вызывает MovieIsFinished.Set(1)
425     Выходит из ближайшего цикла или switch — break;
427   Ветка MEError
428     Если (MovieIsRunning())
431       Записывает в bFinishedAndClose значение true
433     Выходит из ближайшего цикла или switch — break;
435   Ветка default
436     Выходит из ближайшего цикла или switch — break;
439 Если (bFinishedAndClose)
441   Вызывает MovieIsFinished.Set(1)
442   Вызывает CloseIsPosted.Set(1)
443   Записывает в bRequestNextEvent значение false
446 Если (bRequestNextEvent)
448   Записывает в HResult значение MediaSession->BeginGetEvent(this, NULL)
449   Если (FAILED(HResult))
451     Вызывает MovieIsFinished.Set(1)
452     Вызывает CloseIsPosted.Set(1)
453     Возвращает S_OK
457 Возвращает S_OK
```

<a id="sym-794335"></a>

## FVideoPlayer::OpenFile

Plugins/Runtime/WindowsMoviePlayer/Source/WindowsMoviePlayer/Private/WindowsMovieStreamer.cpp, строка 460 · function

```
FIntPoint FVideoPlayer::OpenFile(const FString & FilePath,class FSampleGrabberCallback * SampleGrabberCallback,bool bUseSound)
```

AST · строки 460–502

```
462 Объявляет — FIntPoint OutDimensions = FIntPoint::ZeroValue;
464 Объявляет — HRESULT HResult = S_OK;
467 Записывает в HResult значение MFCreateMediaSession(NULL, &MediaSession)
468 Вызывает check(SUCCEEDED(HResult))
470 Записывает в HResult значение MediaSession->BeginGetEvent(this, NULL)
471 Вызывает check(SUCCEEDED(HResult))
475 Объявляет — IMFSourceResolver* SourceResolver = NULL;
476 Объявляет — IUnknown* Source = NULL;
477 Записывает в HResult значение MFCreateSourceResolver(&SourceResolver)
478 Вызывает check(SUCCEEDED(HResult))
481 Объявляет — FString PathPlusExt = FString::Printf( TEXT("%s.%s"), *FilePath, TEXT("mp4") );
483 Объявляет — MF_OBJECT_TYPE ObjectType = MF_OBJECT_INVALID;
484 Записывает в HResult значение SourceResolver->CreateObjectFromURL(*PathPlusExt, MF_RESOLUTION_MEDIASOURCE, NULL, &ObjectType, &Source)
485 Вызывает SourceResolver->Release()
486 Если ( SUCCEEDED(HResult ) )
488   Записывает в HResult значение Source->QueryInterface(IID_PPV_ARGS(&MediaSource))
489   Вызывает Source->Release()
491   Записывает в OutDimensions значение SetPlaybackTopology(SampleGrabberCallback, bUseSound)
493 Иначе
495   Вызывает UE_LOGF(LogWindowsMoviePlayer, Log, "Unable to load movie: %ls", *PathPlusExt )
496   Вызывает MovieIsFinished.Set(1)
501 Возвращает OutDimensions
```

<a id="sym-794336"></a>

## FVideoPlayer::StartPlayback

Plugins/Runtime/WindowsMoviePlayer/Source/WindowsMoviePlayer/Private/WindowsMovieStreamer.cpp, строка 504 · function

```
void FVideoPlayer::StartPlayback()
```

AST · строки 504–514

```
506 Вызывает check(MediaSession != NULL)
508 Объявляет — PROPVARIANT VariantStart;
509 Вызывает PropVariantInit(&VariantStart)
511 Объявляет — HRESULT HResult = MediaSession->Start(&GUID_NULL, &VariantStart);
512 Вызывает check(SUCCEEDED(HResult))
513 Вызывает PropVariantClear(&VariantStart)
```

<a id="sym-794337"></a>

## FVideoPlayer::Shutdown

Plugins/Runtime/WindowsMoviePlayer/Source/WindowsMoviePlayer/Private/WindowsMovieStreamer.cpp, строка 516 · function

```
void FVideoPlayer::Shutdown()
```

AST · строки 516–542

```
518 Если (MediaSession)
520   Объявляет — HRESULT HResult = MediaSession->Close();
521   Если (SUCCEEDED(HResult))
523     Цикл с условием — while (CloseIsPosted.GetValue() == 0)
525       Вызывает FPlatformProcess::Sleep(0.010f)
530 Если (MediaSource)
532   Вызывает MediaSource->Shutdown()
533   Вызывает MediaSource->Release()
534   Записывает в MediaSource значение NULL
536 Если (MediaSession)
538   Вызывает MediaSession->Shutdown()
539   Вызывает MediaSession->Release()
540   Записывает в MediaSession значение NULL
```

<a id="sym-794338"></a>

## FVideoPlayer::SetPlaybackTopology

Plugins/Runtime/WindowsMoviePlayer/Source/WindowsMoviePlayer/Private/WindowsMovieStreamer.cpp, строка 544 · function

```
FIntPoint FVideoPlayer::SetPlaybackTopology(FSampleGrabberCallback * SampleGrabberCallback,bool bUseSound)
```

AST · строки 544–588

```
546 Объявляет — FIntPoint OutDimensions = FIntPoint(ForceInit);
548 Объявляет — HRESULT HResult = S_OK;
550 Объявляет — IMFPresentationDescriptor* PresentationDesc = NULL;
551 Записывает в HResult значение MediaSource->CreatePresentationDescriptor(&PresentationDesc)
552 Вызывает check(SUCCEEDED(HResult))
554 Объявляет — IMFTopology* Topology = NULL;
555 Записывает в HResult значение MFCreateTopology(&Topology)
556 Вызывает check(SUCCEEDED(HResult))
558 Объявляет — DWORD StreamCount = 0;
559 Записывает в HResult значение PresentationDesc->GetStreamDescriptorCount(&StreamCount)
560 Вызывает check(SUCCEEDED(HResult))
562 Цикл — for (uint32 i = 0; i < StreamCount; ++i)
564   Объявляет — BOOL bSelected = 0;
565   Объявляет — IMFStreamDescriptor* StreamDesc = NULL;
566   Записывает в HResult значение PresentationDesc->GetStreamDescriptorByIndex(i, &bSelected, &StreamDesc)
567   Вызывает check(SUCCEEDED(HResult))
569   Если (bSelected)
571     Объявляет — FIntPoint VideoDimensions = AddStreamToTopology(Topology, PresentationDesc, StreamDesc, SampleGrabberCallback, bUseSound);
572     Если (VideoDimensions != FIntPoint(ForceInit))
574       Записывает в OutDimensions значение VideoDimensions
578   Вызывает StreamDesc->Release()
581 Записывает в HResult значение MediaSession->SetTopology(0, Topology)
582 Вызывает check(SUCCEEDED(HResult))
584 Вызывает Topology->Release()
585 Вызывает PresentationDesc->Release()
587 Возвращает OutDimensions
```

<a id="sym-794339"></a>

## FVideoPlayer::AddStreamToTopology

Plugins/Runtime/WindowsMoviePlayer/Source/WindowsMoviePlayer/Private/WindowsMovieStreamer.cpp, строка 590 · function

```
FIntPoint FVideoPlayer::AddStreamToTopology(IMFTopology * Topology,IMFPresentationDescriptor * PresentationDesc,IMFStreamDescriptor * StreamDesc,FSampleGrabberCallback * SampleGrabberCallback,bool bUseSound)
```

AST · строки 590–753

```
592 Объявляет — FIntPoint OutDimensions = FIntPoint(ForceInit);
594 Объявляет — HRESULT HResult = S_OK;
596 Объявляет — IMFActivate* SinkActivate = NULL;
598 Объявляет — IMFMediaTypeHandler* Handler = NULL;
599 Записывает в HResult значение StreamDesc->GetMediaTypeHandler(&Handler)
600 Вызывает check(SUCCEEDED(HResult))
602 Объявляет — GUID MajorType;
603 Записывает в HResult значение Handler->GetMajorType(&MajorType)
604 Вызывает check(SUCCEEDED(HResult))
606 Если (MajorType == MFMediaType_Audio)
608   Если (!bUseSound)
610     Вызывает SAFE_RELEASE(Handler)
611     Возвращает FIntPoint(ForceInit)
614   Записывает в HResult значение MFCreateAudioRendererActivate(&SinkActivate)
615   Вызывает check(SUCCEEDED(HResult))
619   Если (IsInGameThread())
621     Если (IHeadMountedDisplayModule::IsAvailable())
623       Записывает в HMDAudioOutputDevice значение IHeadMountedDisplayModule::Get().GetAudioOutputDevice()
625     Иначе
627       Вызывает HMDAudioOutputDevice.Reset()
630   Если (!HMDAudioOutputDevice.IsEmpty())
632     Записывает в HResult значение SinkActivate->SetString(MF_AUDIO_RENDERER_ATTRIBUTE_ENDPOINT_ID, *HMDAudioOutputDevice)
633     Вызывает check(SUCCEEDED(HResult))
636 Иначе
636   Если (MajorType == MFMediaType_Video)
639     Объявляет — IMFMediaType* OutputType = NULL;
640     Записывает в HResult значение Handler->GetCurrentMediaType(&OutputType)
641     Вызывает check(SUCCEEDED(HResult))
643     Объявляет — IMFMediaType* InputType = NULL;
644     Записывает в HResult значение MFCreateMediaType(&InputType)
645     Вызывает check(SUCCEEDED(HResult))
646     Объявляет — UINT32 Width = 0, Height = 0;
647     Записывает в HResult значение MFGetAttributeSize(OutputType, MF_MT_FRAME_SIZE, &Width, &Height)
648     Вызывает check(SUCCEEDED(HResult))
650     Объявляет — GUID SourceVideoSubType;
651     Записывает в HResult значение OutputType->GetGUID(MF_MT_SUBTYPE, &SourceVideoSubType)
652     Вызывает check(SUCCEEDED(HResult))
654     Записывает в HResult значение InputType->SetGUID(MF_MT_MAJOR_TYPE, MFMediaType_Video)
655     Вызывает check(SUCCEEDED(HResult))
657     Записывает в VideoTrackFormat.OutputDim значение FIntPoint(Width, Height)
659     Объявляет — const bool Uncompressed = (SourceVideoSubType == MFVideoFormat_RGB555) || (SourceVideoSubType == MFVideoFormat_RGB565) || (SourceVideoSubType == MFVideoFormat_RGB24) || (SourceVideoSubType == MFVideoFormat_RGB32) || (SourceVideoSubType == MFVideoFormat_ARGB32);
666     Если (Uncompressed)
669       Записывает в HResult значение InputType->SetGUID(MF_MT_SUBTYPE, MFVideoFormat_RGB32)
670       Вызывает check(SUCCEEDED(HResult))
672       Записывает в VideoTrackFormat.SampleFormat значение EMediaTextureSampleFormat::CharBMP
673       Записывает в VideoTrackFormat.BufferDim значение VideoTrackFormat.OutputDim
674       Записывает в VideoTrackFormat.BufferStride значение VideoTrackFormat.OutputDim.X * 4
676     Иначе
678       Записывает в HResult значение InputType->SetGUID(MF_MT_SUBTYPE, MFVideoFormat_YUY2)
679       Вызывает check(SUCCEEDED(HResult))
681       Записывает в VideoTrackFormat.SampleFormat значение EMediaTextureSampleFormat::CharYUY2
683       Объявляет — int32 AlignedOutputX = VideoTrackFormat.OutputDim.X;
685       Если ((SourceVideoSubType == MFVideoFormat_H264) || (SourceVideoSubType == MFVideoFormat_H264_ES))
687         Записывает в AlignedOutputX значение Align(AlignedOutputX, 16)
690       Объявляет — int32 SampleStride = AlignedOutputX * 2;
692       Если (SampleStride < 0)
694         Записывает в SampleStride значение -SampleStride
697       Записывает в VideoTrackFormat.BufferDim значение FIntPoint(AlignedOutputX / 2, VideoTrackFormat.OutputDim.Y)
698       Записывает в VideoTrackFormat.BufferStride значение SampleStride
702     Записывает в HResult значение InputType->SetUINT32(MF_MT_ALL_SAMPLES_INDEPENDENT, TRUE)
703     Вызывает check(SUCCEEDED(HResult))
704     Записывает в HResult значение MFCreateSampleGrabberSinkActivate(InputType, SampleGrabberCallback, &SinkActivate)
706     Вызывает check(SUCCEEDED(HResult))
707     Вызывает SAFE_RELEASE(InputType)
709     Вызывает SAFE_RELEASE(OutputType)
711     Записывает в OutDimensions значение FIntPoint(Width, Height)
714 Вызывает SAFE_RELEASE(Handler)
717 Объявляет — IMFTopologyNode* SourceNode = NULL;
719 Записывает в HResult значение MFCreateTopologyNode(MF_TOPOLOGY_SOURCESTREAM_NODE, &SourceNode)
720 Вызывает check(SUCCEEDED(HResult))
721 Записывает в HResult значение SourceNode->SetUnknown(MF_TOPONODE_SOURCE, MediaSource)
722 Вызывает check(SUCCEEDED(HResult))
723 Записывает в HResult значение SourceNode->SetUnknown(MF_TOPONODE_PRESENTATION_DESCRIPTOR, PresentationDesc)
724 Вызывает check(SUCCEEDED(HResult))
725 Записывает в HResult значение SourceNode->SetUnknown(MF_TOPONODE_STREAM_DESCRIPTOR, StreamDesc)
726 Вызывает check(SUCCEEDED(HResult))
727 Записывает в HResult значение Topology->AddNode(SourceNode)
728 Вызывает check(SUCCEEDED(HResult))
731 Объявляет — IMFTopologyNode* OutputNode = NULL;
733 Записывает в HResult значение MFCreateTopologyNode(MF_TOPOLOGY_OUTPUT_NODE, &OutputNode)
734 Вызывает check(SUCCEEDED(HResult))
735 Записывает в HResult значение OutputNode->SetObject(SinkActivate)
736 Вызывает check(SUCCEEDED(HResult))
737 Записывает в HResult значение OutputNode->SetUINT32(MF_TOPONODE_STREAMID, 0)
738 Вызывает check(SUCCEEDED(HResult))
739 Записывает в HResult значение OutputNode->SetUINT32(MF_TOPONODE_NOSHUTDOWN_ON_REMOVE, 0)
740 Вызывает check(SUCCEEDED(HResult))
741 Записывает в HResult значение Topology->AddNode(OutputNode)
742 Вызывает check(SUCCEEDED(HResult))
745 Записывает в HResult значение SourceNode->ConnectOutput(0, OutputNode, 0)
746 Вызывает check(SUCCEEDED(HResult))
748 Вызывает SAFE_RELEASE(SourceNode)
749 Вызывает SAFE_RELEASE(OutputNode)
750 Вызывает SAFE_RELEASE(SinkActivate)
752 Возвращает OutDimensions
```

<a id="sym-794340"></a>

## FSampleGrabberCallback::QueryInterface

Plugins/Runtime/WindowsMoviePlayer/Source/WindowsMoviePlayer/Private/WindowsMovieStreamer.cpp, строка 761 · function

```
STDMETHODIMP FSampleGrabberCallback::QueryInterface(REFIID RefID,void ** Object)
```

AST · строки 761–770

```
763 Объявляет — static const QITAB QITab[] = { QITABENT(FSampleGrabberCallback, IMFSampleGrabberSinkCallback), QITABENT(FSampleGrabberCallback, IMFClockStateSink), { 0 } };
769 Возвращает QISearch(this, QITab, RefID, Object)
```

<a id="sym-794341"></a>

## STDMETHODIMP_

Plugins/Runtime/WindowsMoviePlayer/Source/WindowsMoviePlayer/Private/WindowsMovieStreamer.cpp, строка 775 · function

```
STDMETHODIMP_(ULONG)
```

Возвращает результат FPlatformAtomics::InterlockedIncrement с аргументами &RefCount. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 775–778

```
777 Возвращает FPlatformAtomics::InterlockedIncrement(&RefCount)
```

<a id="sym-794342"></a>

## STDMETHODIMP_

Plugins/Runtime/WindowsMoviePlayer/Source/WindowsMoviePlayer/Private/WindowsMovieStreamer.cpp, строка 780 · function

```
STDMETHODIMP_(ULONG)
```

Границы Ctags · строки 780–789

```
782 Объявляет — int32 Ref = FPlatformAtomics::InterlockedDecrement(&RefCount);
783 Если (Ref == 0)
785   Операция — delete this
788 Возвращает Ref
```

<a id="sym-794343"></a>

## FSampleGrabberCallback::OnProcessSample

Plugins/Runtime/WindowsMoviePlayer/Source/WindowsMoviePlayer/Private/WindowsMovieStreamer.cpp, строка 791 · function

```
STDMETHODIMP FSampleGrabberCallback::OnProcessSample(REFGUID MajorMediaType,DWORD SampleFlags,LONGLONG SampleTime,LONGLONG SampleDuration,const BYTE * SampleBuffer,DWORD SampleSize)
```

AST · строки 791–805

```
793 Если (VideoSampleReady.GetValue() == 0)
795   Вызывает TextureData.SetNum(SampleSize, EAllowShrinking::No)
796   Если (SampleSize > 0)
798     Вызывает FMemory::Memcpy(TextureData.GetData(), SampleBuffer, SampleSize)
801   Вызывает VideoSampleReady.Set(1)
804 Возвращает S_OK
```

<a id="sym-794344"></a>

## FSampleGrabberCallback::GetIsSampleReadyToUpdate

Plugins/Runtime/WindowsMoviePlayer/Source/WindowsMoviePlayer/Private/WindowsMovieStreamer.cpp, строка 807 · function

```
bool FSampleGrabberCallback::GetIsSampleReadyToUpdate() const
```

AST · строки 807–810

```
809 Возвращает VideoSampleReady.GetValue() != 0
```

<a id="sym-794345"></a>

## FSampleGrabberCallback::SetNeedNewSample

Plugins/Runtime/WindowsMoviePlayer/Source/WindowsMoviePlayer/Private/WindowsMovieStreamer.cpp, строка 812 · function

```
void FSampleGrabberCallback::SetNeedNewSample()
```

Передаёт управление VideoSampleReady.Set с аргументами 0. Сам вызов записан как отдельная инструкция.

AST · строки 812–815

```
814 Вызывает VideoSampleReady.Set(0)
```

<a id="sym-794346"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/WindowsMoviePlayer/Source/WindowsMoviePlayer/Private/WindowsMovieStreamer.h, строка 16 · prototype

```
THIRD_PARTY_INCLUDES_START THIRD_PARTY_INCLUDES_END DECLARE_LOG_CATEGORY_EXTERN(LogWindowsMoviePlayer,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-794347"></a>

## FMediaFoundationMovieStreamer::FMediaFoundationMovieStreamer

Plugins/Runtime/WindowsMoviePlayer/Source/WindowsMoviePlayer/Private/WindowsMovieStreamer.h, строка 23 · prototype

```
FMediaFoundationMovieStreamer::FMediaFoundationMovieStreamer()
```

[Разбор связанной реализации](symbols-0795.md#sym-794317)

<a id="sym-794348"></a>

## FMediaFoundationMovieStreamer::~FMediaFoundationMovieStreamer

Plugins/Runtime/WindowsMoviePlayer/Source/WindowsMoviePlayer/Private/WindowsMovieStreamer.h, строка 24 · prototype

```
FMediaFoundationMovieStreamer::~FMediaFoundationMovieStreamer()
```

[Разбор связанной реализации](symbols-0795.md#sym-794318)

<a id="sym-794349"></a>

## FMediaFoundationMovieStreamer::Init

Plugins/Runtime/WindowsMoviePlayer/Source/WindowsMoviePlayer/Private/WindowsMovieStreamer.h, строка 27 · prototype

```
bool FMediaFoundationMovieStreamer::Init(const TArray<FString> & MoviePaths,TEnumAsByte<EMoviePlaybackType> inPlaybackType)
```

[Разбор связанной реализации](symbols-0795.md#sym-794319)

Комментарий исходника

```
IMovieStreamer interface
```

<a id="sym-794350"></a>

## FMediaFoundationMovieStreamer::ForceCompletion

Plugins/Runtime/WindowsMoviePlayer/Source/WindowsMoviePlayer/Private/WindowsMovieStreamer.h, строка 28 · prototype

```
void FMediaFoundationMovieStreamer::ForceCompletion()
```

[Разбор связанной реализации](symbols-0795.md#sym-794320)

<a id="sym-794351"></a>

## FMediaFoundationMovieStreamer::Tick

Plugins/Runtime/WindowsMoviePlayer/Source/WindowsMoviePlayer/Private/WindowsMovieStreamer.h, строка 29 · prototype

```
bool FMediaFoundationMovieStreamer::Tick(FRHICommandListBase & RHICmdList,float DeltaTime)
```

[Разбор связанной реализации](symbols-0795.md#sym-794322)

<a id="sym-794352"></a>

## FMediaFoundationMovieStreamer::GetViewportInterface

Plugins/Runtime/WindowsMoviePlayer/Source/WindowsMoviePlayer/Private/WindowsMovieStreamer.h, строка 30 · function

```
TSharedPtr<class ISlateViewport> FMediaFoundationMovieStreamer::GetViewportInterface()
```

AST · строки 30–33

```
32 Возвращает MovieViewport
```

<a id="sym-794353"></a>

## FMediaFoundationMovieStreamer::GetAspectRatio

Plugins/Runtime/WindowsMoviePlayer/Source/WindowsMoviePlayer/Private/WindowsMovieStreamer.h, строка 34 · function

```
float FMediaFoundationMovieStreamer::GetAspectRatio() const
```

AST · строки 34–37

```
36 Возвращает (float)MovieViewport->GetSize().X / (float)MovieViewport->GetSize().Y
```

<a id="sym-794354"></a>

## FMediaFoundationMovieStreamer::Cleanup

Plugins/Runtime/WindowsMoviePlayer/Source/WindowsMoviePlayer/Private/WindowsMovieStreamer.h, строка 38 · prototype

```
void FMediaFoundationMovieStreamer::Cleanup()
```

[Разбор связанной реализации](symbols-0795.md#sym-794325)

<a id="sym-794355"></a>

## FMediaFoundationMovieStreamer::GetMovieName

Plugins/Runtime/WindowsMoviePlayer/Source/WindowsMoviePlayer/Private/WindowsMovieStreamer.h, строка 40 · prototype

```
FString FMediaFoundationMovieStreamer::GetMovieName()
```

[Разбор связанной реализации](symbols-0795.md#sym-794323)

<a id="sym-794356"></a>

## FMediaFoundationMovieStreamer::IsLastMovieInPlaylist

Plugins/Runtime/WindowsMoviePlayer/Source/WindowsMoviePlayer/Private/WindowsMovieStreamer.h, строка 41 · prototype

```
bool FMediaFoundationMovieStreamer::IsLastMovieInPlaylist()
```

[Разбор связанной реализации](symbols-0795.md#sym-794324)

<a id="sym-794357"></a>

## FMediaFoundationMovieStreamer::OnCurrentMovieClipFinished

Plugins/Runtime/WindowsMoviePlayer/Source/WindowsMoviePlayer/Private/WindowsMovieStreamer.h, строка 44 · function

```
FOnCurrentMovieClipFinished & FMediaFoundationMovieStreamer::OnCurrentMovieClipFinished()
```

Границы Ctags · строки 44–44

```
44 Возвращает OnCurrentMovieClipFinishedDelegate
```

<a id="sym-794358"></a>

## FMediaFoundationMovieStreamer::GetTexture

Plugins/Runtime/WindowsMoviePlayer/Source/WindowsMoviePlayer/Private/WindowsMovieStreamer.h, строка 46 · function

```
FTextureRHIRef FMediaFoundationMovieStreamer::GetTexture()
```

AST · строки 46–46

```
46 Возвращает Texture.IsValid() ? Texture->GetRHIRef() : nullptr
```

<a id="sym-794359"></a>

## FMediaFoundationMovieStreamer::OpenNextMovie

Plugins/Runtime/WindowsMoviePlayer/Source/WindowsMoviePlayer/Private/WindowsMovieStreamer.h, строка 50 · prototype

```
bool FMediaFoundationMovieStreamer::OpenNextMovie()
```

[Разбор связанной реализации](symbols-0795.md#sym-794326)

Комментарий исходника

```
Opens up the next movie in the movie path queue
```

<a id="sym-794360"></a>

## FMediaFoundationMovieStreamer::CloseMovie

Plugins/Runtime/WindowsMoviePlayer/Source/WindowsMoviePlayer/Private/WindowsMovieStreamer.h, строка 52 · prototype

```
void FMediaFoundationMovieStreamer::CloseMovie()
```

[Разбор связанной реализации](symbols-0795.md#sym-794329)

Комментарий исходника

```
Closes the currently running video
```

<a id="sym-794361"></a>

## FMediaFoundationMovieStreamer::CleanupRenderingResources

Plugins/Runtime/WindowsMoviePlayer/Source/WindowsMoviePlayer/Private/WindowsMovieStreamer.h, строка 54 · prototype

```
void FMediaFoundationMovieStreamer::CleanupRenderingResources()
```

[Разбор связанной реализации](symbols-0795.md#sym-794330)

Комментарий исходника

```
Cleans up rendering resources once movies are done playing
```

<a id="sym-794362"></a>

## FMediaFoundationMovieStreamer::ConvertSample

Plugins/Runtime/WindowsMoviePlayer/Source/WindowsMoviePlayer/Private/WindowsMovieStreamer.h, строка 56 · prototype

```
void FMediaFoundationMovieStreamer::ConvertSample(FRHICommandList & RHICmdList)
```

[Разбор связанной реализации](symbols-0795.md#sym-794321)

Комментарий исходника

```
Use shader to generate final image
```

<a id="sym-794363"></a>

## FMovieTrackFormat::FMovieTrackFormat

Plugins/Runtime/WindowsMoviePlayer/Source/WindowsMoviePlayer/Private/WindowsMovieStreamer.h, строка 94 · function

```
FMovieTrackFormat::FMovieTrackFormat()
```

AST · строки 94–100

```
94 Инициализирует — : BufferDim(FIntPoint(0, 0)), BufferStride(0), OutputDim(FIntPoint(0, 0)), SampleFormat(EMediaTextureSampleFormat::Undefined)
99 Пустое тело функции.
```

<a id="sym-794364"></a>

## FVideoPlayer::FVideoPlayer

Plugins/Runtime/WindowsMoviePlayer/Source/WindowsMoviePlayer/Private/WindowsMovieStreamer.h, строка 112 · function

```
FVideoPlayer::FVideoPlayer()
```

AST · строки 112–120

```
113 Инициализирует — : RefCount(1) , MediaSession(NULL) , MediaSource(NULL) , MovieIsFinished(0) , CloseIsPosted(0) , bFailedToCreateMediaSink(false)
119 Пустое тело функции.
```

<a id="sym-794365"></a>

## FVideoPlayer::~FVideoPlayer

Plugins/Runtime/WindowsMoviePlayer/Source/WindowsMoviePlayer/Private/WindowsMovieStreamer.h, строка 122 · function

```
FVideoPlayer::~FVideoPlayer()
```

AST · строки 122–126

```
124 Вызывает check(MediaSession == NULL)
125 Вызывает Shutdown()
```

<a id="sym-794366"></a>

## FVideoPlayer::QueryInterface

Plugins/Runtime/WindowsMoviePlayer/Source/WindowsMoviePlayer/Private/WindowsMovieStreamer.h, строка 129 · prototype

```
STDMETHODIMP FVideoPlayer::QueryInterface(REFIID RefID,void ** Object)
```

[Разбор связанной реализации](symbols-0795.md#sym-794331)

Комментарий исходника

```
IUnknown interface
```

<a id="sym-794367"></a>

## FVideoPlayer::AddRef

Plugins/Runtime/WindowsMoviePlayer/Source/WindowsMoviePlayer/Private/WindowsMovieStreamer.h, строка 130 · prototype

```
ULONG FVideoPlayer::AddRef()
```

Реализация для этой записи пока не установлена.

<a id="sym-794368"></a>

## FVideoPlayer::Release

Plugins/Runtime/WindowsMoviePlayer/Source/WindowsMoviePlayer/Private/WindowsMovieStreamer.h, строка 131 · prototype

```
ULONG FVideoPlayer::Release()
```

Реализация для этой записи пока не установлена.

<a id="sym-794369"></a>

## FVideoPlayer::GetParameters

Plugins/Runtime/WindowsMoviePlayer/Source/WindowsMoviePlayer/Private/WindowsMovieStreamer.h, строка 134 · function

```
STDMETHODIMP FVideoPlayer::GetParameters(unsigned long *,unsigned long *)
```

AST · строки 134–134

```
134 Возвращает E_NOTIMPL
```

<a id="sym-794370"></a>

## FVideoPlayer::Invoke

Plugins/Runtime/WindowsMoviePlayer/Source/WindowsMoviePlayer/Private/WindowsMovieStreamer.h, строка 135 · prototype

```
STDMETHODIMP FVideoPlayer::Invoke(IMFAsyncResult * AsyncResult)
```

Реализация для этой записи пока не установлена.

<a id="sym-794371"></a>

## FVideoPlayer::OpenFile

Plugins/Runtime/WindowsMoviePlayer/Source/WindowsMoviePlayer/Private/WindowsMovieStreamer.h, строка 138 · prototype

```
FIntPoint FVideoPlayer::OpenFile(const FString & FilePath,class FSampleGrabberCallback * SampleGrabberCallback,bool bUseSound)
```

[Разбор связанной реализации](symbols-0795.md#sym-794335)

Комментарий исходника

```
Opens the specified file, and returns the video dimensions
```

<a id="sym-794372"></a>

## FVideoPlayer::StartPlayback

Plugins/Runtime/WindowsMoviePlayer/Source/WindowsMoviePlayer/Private/WindowsMovieStreamer.h, строка 140 · prototype

```
void FVideoPlayer::StartPlayback()
```

[Разбор связанной реализации](symbols-0795.md#sym-794336)

Комментарий исходника

```
Starts the video player playback
```

<a id="sym-794373"></a>

## FVideoPlayer::Shutdown

Plugins/Runtime/WindowsMoviePlayer/Source/WindowsMoviePlayer/Private/WindowsMovieStreamer.h, строка 142 · prototype

```
void FVideoPlayer::Shutdown()
```

[Разбор связанной реализации](symbols-0795.md#sym-794337)

Комментарий исходника

```
Shuts the video player down, destroying all threads with it
```

<a id="sym-794374"></a>

## FVideoPlayer::MovieIsRunning

Plugins/Runtime/WindowsMoviePlayer/Source/WindowsMoviePlayer/Private/WindowsMovieStreamer.h, строка 145 · function

```
bool FVideoPlayer::MovieIsRunning() const
```

AST · строки 145–145

```
145 Возвращает MovieIsFinished.GetValue() == 0
```

<a id="sym-794375"></a>

## FVideoPlayer::GetVideoTrackFormat

Plugins/Runtime/WindowsMoviePlayer/Source/WindowsMoviePlayer/Private/WindowsMovieStreamer.h, строка 147 · function

```
const FMovieTrackFormat & FVideoPlayer::GetVideoTrackFormat() const
```

Границы Ctags · строки 147–147

```
147 Возвращает VideoTrackFormat
```

<a id="sym-794376"></a>

## FVideoPlayer::FailedToCreateMediaSink

Plugins/Runtime/WindowsMoviePlayer/Source/WindowsMoviePlayer/Private/WindowsMovieStreamer.h, строка 150 · function

```
bool FVideoPlayer::FailedToCreateMediaSink() const
```

AST · строки 150–150

```
150 Возвращает bFailedToCreateMediaSink
```

<a id="sym-794377"></a>

## FVideoPlayer::SetPlaybackTopology

Plugins/Runtime/WindowsMoviePlayer/Source/WindowsMoviePlayer/Private/WindowsMovieStreamer.h, строка 154 · prototype

```
FIntPoint FVideoPlayer::SetPlaybackTopology(class FSampleGrabberCallback * SampleGrabberCallback,bool bUseSound)
```

[Разбор связанной реализации](symbols-0795.md#sym-794338)

Комментарий исходника

```
Sets up the topology of all the nodes in the media session, returning the video dimensions
```

<a id="sym-794378"></a>

## FVideoPlayer::AddStreamToTopology

Plugins/Runtime/WindowsMoviePlayer/Source/WindowsMoviePlayer/Private/WindowsMovieStreamer.h, строка 156 · prototype

```
FIntPoint FVideoPlayer::AddStreamToTopology(IMFTopology * Topology,IMFPresentationDescriptor * PresentationDesc,IMFStreamDescriptor * StreamDesc,class FSampleGrabberCallback * SampleGrabberCallback,bool bUseSound)
```

[Разбор связанной реализации](symbols-0795.md#sym-794339)

Комментарий исходника

```
Adds a single audio or video stream to the passed in topology, returning video dimensions if applicable
```

<a id="sym-794379"></a>

## FSampleGrabberCallback::FSampleGrabberCallback

Plugins/Runtime/WindowsMoviePlayer/Source/WindowsMoviePlayer/Private/WindowsMovieStreamer.h, строка 187 · function

```
FSampleGrabberCallback::FSampleGrabberCallback(TArray<uint8> & InTextureData)
```

AST · строки 187–191

```
188 Инициализирует — : RefCount(1) , TextureData(InTextureData)
190 Пустое тело функции.
```

<a id="sym-794380"></a>

## FSampleGrabberCallback::~FSampleGrabberCallback

Plugins/Runtime/WindowsMoviePlayer/Source/WindowsMoviePlayer/Private/WindowsMovieStreamer.h, строка 193 · function

```
FSampleGrabberCallback::~FSampleGrabberCallback()
```

AST · строки 193–195

```
194 Пустое тело функции.
```

<a id="sym-794381"></a>

## FSampleGrabberCallback::QueryInterface

Plugins/Runtime/WindowsMoviePlayer/Source/WindowsMoviePlayer/Private/WindowsMovieStreamer.h, строка 199 · prototype

```
STDMETHODIMP FSampleGrabberCallback::QueryInterface(REFIID RefID,void ** Object)
```

[Разбор связанной реализации](symbols-0795.md#sym-794340)

Комментарий исходника

```
IUnknown interface
```

<a id="sym-794382"></a>

## FSampleGrabberCallback::AddRef

Plugins/Runtime/WindowsMoviePlayer/Source/WindowsMoviePlayer/Private/WindowsMovieStreamer.h, строка 200 · prototype

```
ULONG FSampleGrabberCallback::AddRef()
```

Реализация для этой записи пока не установлена.

<a id="sym-794383"></a>

## FSampleGrabberCallback::Release

Plugins/Runtime/WindowsMoviePlayer/Source/WindowsMoviePlayer/Private/WindowsMovieStreamer.h, строка 201 · prototype

```
ULONG FSampleGrabberCallback::Release()
```

Реализация для этой записи пока не установлена.

<a id="sym-794384"></a>

## FSampleGrabberCallback::OnClockStart

Plugins/Runtime/WindowsMoviePlayer/Source/WindowsMoviePlayer/Private/WindowsMovieStreamer.h, строка 204 · function

```
STDMETHODIMP FSampleGrabberCallback::OnClockStart(MFTIME SystemTime,LONGLONG llClockStartOffset)
```

AST · строки 204–204

```
204 Возвращает S_OK
```

<a id="sym-794385"></a>

## FSampleGrabberCallback::OnClockStop

Plugins/Runtime/WindowsMoviePlayer/Source/WindowsMoviePlayer/Private/WindowsMovieStreamer.h, строка 205 · function

```
STDMETHODIMP FSampleGrabberCallback::OnClockStop(MFTIME SystemTime)
```

AST · строки 205–205

```
205 Возвращает S_OK
```

<a id="sym-794386"></a>

## FSampleGrabberCallback::OnClockPause

Plugins/Runtime/WindowsMoviePlayer/Source/WindowsMoviePlayer/Private/WindowsMovieStreamer.h, строка 206 · function

```
STDMETHODIMP FSampleGrabberCallback::OnClockPause(MFTIME SystemTime)
```

AST · строки 206–206

```
206 Возвращает S_OK
```

<a id="sym-794387"></a>

## FSampleGrabberCallback::OnClockRestart

Plugins/Runtime/WindowsMoviePlayer/Source/WindowsMoviePlayer/Private/WindowsMovieStreamer.h, строка 207 · function

```
STDMETHODIMP FSampleGrabberCallback::OnClockRestart(MFTIME SystemTime)
```

AST · строки 207–207

```
207 Возвращает S_OK
```

<a id="sym-794388"></a>

## FSampleGrabberCallback::OnClockSetRate

Plugins/Runtime/WindowsMoviePlayer/Source/WindowsMoviePlayer/Private/WindowsMovieStreamer.h, строка 208 · function

```
STDMETHODIMP FSampleGrabberCallback::OnClockSetRate(MFTIME SystemTime,float flRate)
```

AST · строки 208–208

```
208 Возвращает S_OK
```

<a id="sym-794389"></a>

## FSampleGrabberCallback::OnSetPresentationClock

Plugins/Runtime/WindowsMoviePlayer/Source/WindowsMoviePlayer/Private/WindowsMovieStreamer.h, строка 211 · function

```
STDMETHODIMP FSampleGrabberCallback::OnSetPresentationClock(IMFPresentationClock * Clock)
```

AST · строки 211–211

```
211 Возвращает S_OK
```

<a id="sym-794390"></a>

## FSampleGrabberCallback::OnProcessSample

Plugins/Runtime/WindowsMoviePlayer/Source/WindowsMoviePlayer/Private/WindowsMovieStreamer.h, строка 212 · prototype

```
STDMETHODIMP FSampleGrabberCallback::OnProcessSample(REFGUID MajorMediaType,DWORD SampleFlags,LONGLONG SampleTime,LONGLONG SampleDuration,const BYTE * SampleBuffer,DWORD SampleSize)
```

[Разбор связанной реализации](symbols-0795.md#sym-794343)

<a id="sym-794391"></a>

## FSampleGrabberCallback::OnShutdown

Plugins/Runtime/WindowsMoviePlayer/Source/WindowsMoviePlayer/Private/WindowsMovieStreamer.h, строка 215 · function

```
STDMETHODIMP FSampleGrabberCallback::OnShutdown()
```

AST · строки 215–215

```
215 Возвращает S_OK
```

<a id="sym-794392"></a>

## FSampleGrabberCallback::GetIsSampleReadyToUpdate

Plugins/Runtime/WindowsMoviePlayer/Source/WindowsMoviePlayer/Private/WindowsMovieStreamer.h, строка 218 · prototype

```
bool FSampleGrabberCallback::GetIsSampleReadyToUpdate() const
```

[Разбор связанной реализации](symbols-0795.md#sym-794344)

Комментарий исходника

```
True if we have a new sample for readback
```

<a id="sym-794393"></a>

## FSampleGrabberCallback::SetNeedNewSample

Plugins/Runtime/WindowsMoviePlayer/Source/WindowsMoviePlayer/Private/WindowsMovieStreamer.h, строка 221 · prototype

```
void FSampleGrabberCallback::SetNeedNewSample()
```

[Разбор связанной реализации](symbols-0795.md#sym-794345)

Комментарий исходника

```
Tells this callback that we need a new sample to read back
```

<a id="sym-794394"></a>

## FWorldConditionBase::~FWorldConditionBase

Plugins/Runtime/WorldConditions/Source/WorldConditions/Private/WorldConditionBase.cpp, строка 7 · function

```
FWorldConditionBase::~FWorldConditionBase()
```

AST · строки 7–10

```
8 Пустое тело функции.
```

<a id="sym-794395"></a>

## FWorldConditionBase::GetDescription

Plugins/Runtime/WorldConditions/Source/WorldConditions/Private/WorldConditionBase.cpp, строка 12 · function

```
FText FWorldConditionBase::GetDescription() const
```

AST · строки 12–19

```
14 Ветка препроцессора — #if WITH_EDITORONLY_DATA
15   Возвращает StaticStruct()->GetDisplayNameText()
16   Ветка препроцессора — #else
17     Возвращает FText::FromString(StaticStruct()->GetAuthoredName())
```

<a id="sym-794396"></a>

## FWorldConditionBase::Initialize

Plugins/Runtime/WorldConditions/Source/WorldConditions/Private/WorldConditionBase.cpp, строка 21 · function

```
bool FWorldConditionBase::Initialize(const UWorldConditionSchema & Schema)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 21–24

```
23 Возвращает true
```

<a id="sym-794397"></a>

## FWorldConditionBase::Activate

Plugins/Runtime/WorldConditions/Source/WorldConditions/Private/WorldConditionBase.cpp, строка 26 · function

```
bool FWorldConditionBase::Activate(const FWorldConditionContext & Context) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 26–29

```
28 Возвращает true
```

<a id="sym-794398"></a>

## FWorldConditionBase::IsTrue

Plugins/Runtime/WorldConditions/Source/WorldConditions/Private/WorldConditionBase.cpp, строка 31 · function

```
FWorldConditionResult FWorldConditionBase::IsTrue(const FWorldConditionContext & Context) const
```

Возвращает результат FWorldConditionResult с аргументами EWorldConditionResultValue::IsTrue, bCanCacheResult. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает FWorldConditionResult(EWorldConditionResultValue::IsTrue, bCanCacheResult)
```

<a id="sym-794399"></a>

## FWorldConditionBase::Deactivate

Plugins/Runtime/WorldConditions/Source/WorldConditions/Private/WorldConditionBase.cpp, строка 36 · function

```
void FWorldConditionBase::Deactivate(const FWorldConditionContext & Context) const
```

AST · строки 36–39

```
37 Пустое тело функции.
```

<a id="sym-794400"></a>

## FWorldConditionContext::Activate

Plugins/Runtime/WorldConditions/Source/WorldConditions/Private/WorldConditionContext.cpp, строка 6 · function

```
bool FWorldConditionContext::Activate() const
```

AST · строки 6–57

```
8 Если (!QueryState.IsInitialized())
10   Возвращает false
13 Если (QueryState.AreConditionsActivated())
15   Вызывает UE_VLOG_UELOG(QueryState.GetOwner(), LogWorldCondition, Warning, TEXT("Conditions already actived. Validate the call site to avoid redundant activation."))
16   Возвращает true
19 Объявляет — const FWorldConditionQuerySharedDefinition* SharedDefinition = QueryState.GetSharedDefinition();
20 Если (SharedDefinition == nullptr)
23   Возвращает true
26 Объявляет — const FInstancedStructContainer& Conditions = SharedDefinition->GetConditions();
28 Цикл — for (int32 Index = 0; Index < Conditions.Num(); Index++)
30   Объявляет — const FWorldConditionBase& Condition = Conditions[Index].Get<const FWorldConditionBase>();
31   Объявляет — FWorldConditionItem& Item = QueryState.GetItem(Index);
32   Записывает в Item.Operator значение Condition.GetOperator()
33   Записывает в Item.NextExpressionDepth значение Condition.GetNextExpressionDepth()
36 Объявляет — bool bSuccess = true;
37 Цикл — for (int32 Index = 0; Index < Conditions.Num(); Index++)
39   Объявляет — const FWorldConditionBase& Condition = Conditions[Index].Get<const FWorldConditionBase>();
40   Если (!Condition.Activate(*this))
42     Вызывает UE_VLOG_UELOG(QueryState.GetOwner(), LogWorldCondition, Error, TEXT("Failed to activate condition at index %d"), Index)
43     Записывает в bSuccess значение false
47 Если (LIKELY(bSuccess))
49   Вызывает QueryState.SetConditionsActivated(true)
51 Иначе
53   Вызывает Deactivate()
56 Возвращает bSuccess
```

<a id="sym-794401"></a>

## FWorldConditionContext::IsTrue

Plugins/Runtime/WorldConditions/Source/WorldConditions/Private/WorldConditionContext.cpp, строка 59 · function

```
bool FWorldConditionContext::IsTrue() const
```

AST · строки 59–131

```
61 Если (!QueryState.IsInitialized())
63   Возвращает false
66 Если (QueryState.GetCachedResult() != EWorldConditionResultValue::Invalid)
68   Возвращает QueryState.GetCachedResult() == EWorldConditionResultValue::IsTrue
71 Объявляет — const FWorldConditionQuerySharedDefinition* SharedDefinition = QueryState.GetSharedDefinition();
72 Если (SharedDefinition == nullptr)
75   Возвращает true
78 Если (!ensureMsgf(QueryState.AreConditionsActivated(), TEXT("Can not evaluate non activated conditions. Activate must be called first.")))
80   Возвращает false
83 Операция — static_assert(UE::WorldCondition::MaxExpressionDepth == 4);
84 Объявляет — EWorldConditionResultValue Results[UE::WorldCondition::MaxExpressionDepth + 1] = { EWorldConditionResultValue::Invalid, EWorldConditionResultValue::Invalid, EWorldConditionResultValue::Invalid, EWorldConditionResultValue::Invalid, EWorldConditionResultValue::Invalid };
85 Объявляет — EWorldConditionOperator Operators[UE::WorldCondition::MaxExpressionDepth + 1] = { EWorldConditionOperator::Copy, EWorldConditionOperator::Copy, EWorldConditionOperator::Copy, EWorldConditionOperator::Copy, EWorldConditionOperator::Copy };
86 Объявляет — int32 Depth = 0;
88 Объявляет — bool bAllConditionsCanBeCached = true;
90 Цикл — for (int32 Index = 0; Index < QueryState.GetNumConditions(); Index++)
92   Объявляет — FWorldConditionItem& Item = QueryState.GetItem(Index);
93   Объявляет — const int32 NextExpressionDepth = Item.NextExpressionDepth;
95   Записывает в Operators[Depth] значение Item.Operator
97   Записывает в Depth значение FMath::Max(Depth, NextExpressionDepth)
99   Объявляет — EWorldConditionResultValue CurrResult = Item.CachedResult;
100   Если (CurrResult == EWorldConditionResultValue::Invalid)
102     Объявляет — const FInstancedStructContainer& Conditions = SharedDefinition->GetConditions();
103     Вызывает check(Conditions.Num() == QueryState.GetNumConditions())
104     Объявляет — const FWorldConditionBase& Condition = Conditions[Index].Get<const FWorldConditionBase>();
105     Объявляет — FWorldConditionResult ConditionResult = Condition.IsTrue(*this);
106     Записывает в CurrResult значение UE::WorldCondition::Invert(ConditionResult.Value, Condition.ShouldInvertResult())
109     Записывает в Item.CachedResult значение ConditionResult.bCanBeCached ? CurrResult : EWorldConditionResultValue::Invalid
111     Обновляет bAllConditionsCanBeCached операцией &= с ConditionResult.bCanBeCached
114   Операция — Depth++
115   Записывает в Results[Depth] значение CurrResult
117   Цикл с условием — while (Depth > NextExpressionDepth)
119     Операция — Depth--
120     Записывает в Results[Depth] значение UE::WorldCondition::MergeResults(Operators[Depth], Results[Depth], Results[Depth + 1])
121     Записывает в Operators[Depth] значение EWorldConditionOperator::Copy
125 Объявляет — const EWorldConditionResultValue FinalResult = Results[0];
127 Вызывает QueryState.SetCachedResult(bAllConditionsCanBeCached ? FinalResult : EWorldConditionResultValue::Invalid)
129 Возвращает FinalResult == EWorldConditionResultValue::IsTrue
```

<a id="sym-794402"></a>

## FWorldConditionContext::Deactivate

Plugins/Runtime/WorldConditions/Source/WorldConditions/Private/WorldConditionContext.cpp, строка 133 · function

```
void FWorldConditionContext::Deactivate() const
```

AST · строки 133–152

```
135 Если (!QueryState.IsInitialized())
137   Завершает вызов без значения
140 Если (const FWorldConditionQuerySharedDefinition* SharedDefinition = QueryState.GetSharedDefinition())
142   Объявляет — const FInstancedStructContainer& Conditions = SharedDefinition->GetConditions();
143   Цикл — for (int32 Index = 0; Index < Conditions.Num(); Index++)
145     Объявляет — const FWorldConditionBase& ConditionDef = Conditions[Index].Get<const FWorldConditionBase>();
146     Вызывает ConditionDef.Deactivate(*this)
150 Вызывает QueryState.SetConditionsActivated(false)
151 Вызывает QueryState.Free()
```

<a id="sym-794403"></a>

## FWorldConditionCustomVersion::FWorldConditionCustomVersion

Plugins/Runtime/WorldConditions/Source/WorldConditions/Private/WorldConditionQuery.cpp, строка 33 · function

```
FWorldConditionCustomVersion::FWorldConditionCustomVersion()
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-794404"></a>

## FWorldConditionResultInvalidationHandle::InvalidateResult

Plugins/Runtime/WorldConditions/Source/WorldConditions/Private/WorldConditionQuery.cpp, строка 46 · function

```
void FWorldConditionResultInvalidationHandle::InvalidateResult() const
```

AST · строки 46–61

```
48 Объявляет — const TSharedPtr<uint8> StateMemory = WeakStateMemory.Pin();
49 Если (StateMemory.IsValid())
51   Объявляет — EWorldConditionResultValue* CachedResult = reinterpret_cast<EWorldConditionResultValue*>(StateMemory.Get() + FWorldConditionQueryState::CachedResultOffset);
52   Объявляет — FWorldConditionItem* Item = reinterpret_cast<FWorldConditionItem*>(StateMemory.Get() + ItemOffset);
53   Записывает в *CachedResult значение EWorldConditionResultValue::Invalid
54   Записывает в Item->CachedResult значение EWorldConditionResultValue::Invalid
56 Иначе
58   Вызывает UE_LOGF(LogWorldCondition, Warning, "World Condition: Trying to access freed state memory while calling InvalidateResult(). " "Make sure you are calling Deactivate() on your world condition query, and that you unregister any delegates on world conditions.")
```

<a id="sym-794405"></a>

## FWorldConditionQueryState::~FWorldConditionQueryState

Plugins/Runtime/WorldConditions/Source/WorldConditions/Private/WorldConditionQuery.cpp, строка 68 · function

```
FWorldConditionQueryState::~FWorldConditionQueryState()
```

AST · строки 68–118

```
72 Объявляет — const FWorldConditionQuerySharedDefinition* Definition = GetSharedDefinition();
73 Если (IsInitialized() && Definition != nullptr)
75   Если (AreConditionsActivated())
80     Объявляет — const bool bCanInspectOwner = !IsGarbageCollecting();
81     Если (bCanInspectOwner && IsValid(Owner))
84       Вызывает UE_LOGF(LogWorldCondition, Warning, "World Condition: State %p owned by %ls is still active on destructor, " "calling Deactivate() without context data, might leak memory or resources.", this, *GetFullNameSafe(Owner))
89       Объявляет — const FWorldConditionContextData ContextData(*Definition->GetSchemaClass().GetDefaultObject());
90       Объявляет — const FWorldConditionContext Context(*this, ContextData);
91       Вызывает Context.Deactivate()
93     Иначе
97       Вызывает UE_LOGF(LogWorldCondition, Warning, "World Condition: State %p is still active on destructor (%ls), " "calling Free() without Deactivate(), might leak memory or resources.", this, bCanInspectOwner ? TEXT("invalid Owner") : TEXT("inside garbage collection"))
102       Вызывает Free()
105   Иначе
108     Вызывает Free()
112 Если (Memory.IsValid())
115   Вызывает UE_LOGF(LogWorldCondition, Error, "World Condition: State %p has still allocated memory in destructor, might leak memory.", Memory.Get())
116   Записывает в Memory значение nullptr
```

<a id="sym-794406"></a>

## FWorldConditionQueryState::Initialize

Plugins/Runtime/WorldConditions/Source/WorldConditions/Private/WorldConditionQuery.cpp, строка 120 · function

```
void FWorldConditionQueryState::Initialize(const UObject & InOwner,const FWorldConditionQueryDefinition & QueryDefinition)
```

AST · строки 120–123

```
122 Вызывает InitializeInternal(&InOwner, QueryDefinition.GetSharedDefinitionStruct())
```

<a id="sym-794407"></a>

## FWorldConditionQueryState::InitializeInternal

Plugins/Runtime/WorldConditions/Source/WorldConditions/Private/WorldConditionQuery.cpp, строка 125 · function

```
void FWorldConditionQueryState::InitializeInternal(const UObject * InOwner,const FSharedStruct InSharedDefinition)
```

AST · строки 125–199

```
127 Если (IsInitialized())
129   Вызывает Free()
132 Записывает в Owner значение InOwner
134 Объявляет — FWorldConditionQuerySharedDefinition* Definition = InSharedDefinition.GetPtr<FWorldConditionQuerySharedDefinition>();
135 Если (Definition == nullptr || Definition->GetStateSize() == 0)
139   Вызывает SharedDefinition.Reset()
140   Записывает в NumConditions значение 0
141   Записывает в bIsInitialized значение true
142   Завершает вызов без значения
145 Если (!Definition->IsLinked())
147   Вызывает UE_LOGF(LogWorldCondition, Error, "World Condition: Trying to initialize query state with invalid definition for %ls.", *GetNameSafe(Owner))
148   Завершает вызов без значения
151 Записывает в SharedDefinition значение InSharedDefinition
153 Объявляет — const FInstancedStructContainer& Conditions = Definition->GetConditions();
156 Записывает в NumConditions значение IntCastChecked<uint8>(Conditions.Num())
158 Объявляет — uint8* AllocatedMemory = static_cast<uint8*>(FMemory::Malloc(Definition->GetStateSize(), Definition->GetStateMinAlignment()));
159 Записывает в Memory значение TSharedPtr<uint8>(AllocatedMemory, /* Deleter */[](uint8* Obj) { FMemory::Free(Obj); })
166 Объявляет — EWorldConditionResultValue& CachedResult = *reinterpret_cast<EWorldConditionResultValue*>(AllocatedMemory + CachedResultOffset);
167 Записывает в CachedResult значение EWorldConditionResultValue::Invalid
170 Цикл — for (int32 Index = 0; Index < static_cast<int32>(NumConditions); Index++)
172   Операция — new (AllocatedMemory + ItemsOffset + sizeof(FWorldConditionItem) * Index) FWorldConditionItem()
176 Цикл — for (int32 Index = 0; Index < static_cast<int32>(NumConditions); Index++)
178   Объявляет — const FWorldConditionBase& Condition = Conditions[Index].Get<const FWorldConditionBase>();
179   Если (Condition.GetStateDataOffset() == 0)
181     Переходит к следующей итерации — continue;
183   Объявляет — uint8* StateMemory = AllocatedMemory + Condition.GetStateDataOffset();
184   Если (Condition.IsStateObject())
186     Операция — new (StateMemory) FWorldConditionStateObject()
187     Объявляет — FWorldConditionStateObject& StateObject = *reinterpret_cast<FWorldConditionStateObject*>(StateMemory);
188     Объявляет — const UClass* StateClass = Cast<UClass>(Condition.GetRuntimeStateType()->Get());
189     Записывает в StateObject.Object значение NewObject<UObject>(const_cast<UObject*>(Owner.Get()), StateClass)
191   Иначе
193     Объявляет — const UScriptStruct* StateScriptStruct = Cast<UScriptStruct>(Condition.GetRuntimeStateType()->Get());
194     Вызывает StateScriptStruct->InitializeStruct(StateMemory)
198 Записывает в bIsInitialized значение true
```

<a id="sym-794408"></a>

## FWorldConditionQueryState::InitializeInternal::__anon90af70ab0102

Plugins/Runtime/WorldConditions/Source/WorldConditions/Private/WorldConditionQuery.cpp, строка 161 · function

```
FWorldConditionQueryState::InitializeInternal::__anon90af70ab0102(uint8* Obj)
```

Лямбда AST · строки 161–163

```
160 Захват лямбды — []
162 Вызывает FMemory::Free(Obj)
```

<a id="sym-794409"></a>

## FWorldConditionQueryState::Free

Plugins/Runtime/WorldConditions/Source/WorldConditions/Private/WorldConditionQuery.cpp, строка 201 · function

```
void FWorldConditionQueryState::Free()
```

AST · строки 201–242

```
203 Если (!Memory.IsValid())
205   Записывает в NumConditions значение 0
206   Вызывает SharedDefinition.Reset()
207   Записывает в bIsInitialized значение false
208   Завершает вызов без значения
211 Объявляет — const FWorldConditionQuerySharedDefinition* Definition = SharedDefinition.GetPtr<FWorldConditionQuerySharedDefinition>();
212 Вызывает check(Definition != nullptr)
217 Объявляет — const FInstancedStructContainer& Conditions = Definition->GetConditions();
218 Цикл — for (int32 Index = 0; Index < static_cast<int32>(NumConditions); Index++)
220   Объявляет — const FWorldConditionBase& Condition = Conditions[Index].Get<const FWorldConditionBase>();
221   Если (Condition.GetStateDataOffset() == 0)
223     Переходит к следующей итерации — continue;
225   Объявляет — uint8* StateMemory = Memory.Get() + Condition.GetStateDataOffset();
226   Если (Condition.IsStateObject())
228     Объявляет — FWorldConditionStateObject& StateObject = *reinterpret_cast<FWorldConditionStateObject*>(Memory.Get() + Condition.GetStateDataOffset());
229     Вызывает StateObject.~FWorldConditionStateObject()
231   Иначе
233     Объявляет — const UScriptStruct* StateScriptStruct = Cast<UScriptStruct>(Condition.GetRuntimeStateType()->Get());
234     Вызывает StateScriptStruct->DestroyStruct(StateMemory)
238 Записывает в Memory значение nullptr
239 Записывает в NumConditions значение 0
240 Вызывает SharedDefinition.Reset()
241 Записывает в bIsInitialized значение false
```

<a id="sym-794410"></a>

## FWorldConditionQueryState::AddStructReferencedObjects

Plugins/Runtime/WorldConditions/Source/WorldConditions/Private/WorldConditionQuery.cpp, строка 244 · function

```
void FWorldConditionQueryState::AddStructReferencedObjects(class FReferenceCollector & Collector)
```

AST · строки 244–289

```
246 Вызывает Collector.AddReferencedObject(Owner)
248 Объявляет — FWorldConditionQuerySharedDefinition* Definition = SharedDefinition.GetPtr<FWorldConditionQuerySharedDefinition>();
249 Если (Definition != nullptr)
251   Вызывает Collector.AddPropertyReferencesWithStructARO(FWorldConditionQuerySharedDefinition::StaticStruct(), Definition)
254 Если (!Memory.IsValid() || Definition == nullptr)
256   Завершает вызов без значения
259 Объявляет — const FInstancedStructContainer& Conditions = Definition->GetConditions();
261 Вызывает check(NumConditions == Conditions.Num())
263 Цикл — for (int32 Index = 0, Num = Conditions.Num(); Index < Num; Index++)
265   Объявляет — const FWorldConditionBase& Condition = Conditions[Index].Get<const FWorldConditionBase>();
266   Если (Condition.GetStateDataOffset() == 0)
268     Переходит к следующей итерации — continue;
271   Объявляет — uint8* StateMemory = Memory.Get() + Condition.GetStateDataOffset();
272   Если (Condition.IsStateObject())
274     Объявляет — FWorldConditionStateObject& StateObject = *reinterpret_cast<FWorldConditionStateObject*>(StateMemory);
275     Вызывает Collector.AddReferencedObject(StateObject.Object)
277   Иначе
279     Если (auto* StateScriptStructPtr = Condition.GetRuntimeStateType(); StateScriptStructPtr && *StateScriptStructPtr)
281       Если (const UScriptStruct* ScriptStruct = Cast<const UScriptStruct>(*StateScriptStructPtr))
283         Вызывает Collector.AddReferencedObject(*StateScriptStructPtr, Owner)
284         Вызывает Collector.AddPropertyReferencesWithStructARO(ScriptStruct, StateMemory, Owner)
```

<a id="sym-794411"></a>

## FWorldConditionQueryState::GetInvalidationHandle

Plugins/Runtime/WorldConditions/Source/WorldConditions/Private/WorldConditionQuery.cpp, строка 291 · function

```
FWorldConditionResultInvalidationHandle FWorldConditionQueryState::GetInvalidationHandle(const FWorldConditionBase & Condition) const
```

AST · строки 291–297

```
293 Вызывает check(bIsInitialized)
294 Вызывает check(Memory.IsValid() && Condition.GetConditionIndex() < NumConditions)
295 Объявляет — const int32 ItemOffset = ItemsOffset + Condition.GetConditionIndex() * sizeof(FWorldConditionItem);
296 Возвращает FWorldConditionResultInvalidationHandle(Memory, ItemOffset)
```

<a id="sym-794412"></a>

## FWorldConditionQuerySharedDefinition::Set

Plugins/Runtime/WorldConditions/Source/WorldConditions/Private/WorldConditionQuery.cpp, строка 304 · function

```
void FWorldConditionQuerySharedDefinition::Set(const TSubclassOf<UWorldConditionSchema> InSchema,const TArrayView<FConstStructView> InConditions)
```

AST · строки 304–310

```
306 Записывает в SchemaClass значение InSchema
307 Записывает в Conditions значение InConditions
308 Записывает в StateMinAlignment значение 8
309 Записывает в StateSize значение 0
```

<a id="sym-794413"></a>

## FWorldConditionQuerySharedDefinition::Set

Plugins/Runtime/WorldConditions/Source/WorldConditions/Private/WorldConditionQuery.cpp, строка 312 · function

```
void FWorldConditionQuerySharedDefinition::Set(const TSubclassOf<UWorldConditionSchema> InSchema,const TArrayView<FStructView> InConditions)
```

AST · строки 312–318

```
314 Записывает в SchemaClass значение InSchema
315 Записывает в Conditions значение InConditions
316 Записывает в StateMinAlignment значение 8
317 Записывает в StateSize значение 0
```

<a id="sym-794414"></a>

## FWorldConditionQuerySharedDefinition::PostSerialize

Plugins/Runtime/WorldConditions/Source/WorldConditions/Private/WorldConditionQuery.cpp, строка 320 · function

```
void FWorldConditionQuerySharedDefinition::PostSerialize(const FArchive & Ar)
```

AST · строки 320–355

```
323 Если (Ar.IsLoading())
325   Объявляет — const FUObjectSerializeContext* LoadContext = FUObjectThreadContext::Get().GetSerializeContext();
326   Объявляет — const UObject* SerializedObject = LoadContext ? LoadContext->SerializedObject : nullptr;
328   Если (!Link(SerializedObject))
330     Вызывает UE_SUPPRESS(LogWorldCondition, Error, { TStringBuilder<256> PropertyPath; if (const FArchiveSerializedPropertyChain* PropertyChain = Ar.GetSerializedPropertyChain()) { const int32 MaxProperties = PropertyChain->GetNumProperties(); for (int32 PropertyNum = 0; PropertyNum < MaxProperties; PropertyNum++) { if (const FProperty* CurrProperty = PropertyChain->GetPropertyFromRoot(PropertyNum)) { if (PropertyPath.Len() > 0) { PropertyPath << TEXT('.'); } PropertyPath << CurrProperty->GetFName(); } } } UE_LOGF(LogWorldCondition, Error, "World Condition: Failed to link query for property '%ls' in '%ls'" , *PropertyPath , *GetPathNameSafe(SerializedObject)); })
```

<a id="sym-794415"></a>

## FWorldConditionQuerySharedDefinition::Identical

Plugins/Runtime/WorldConditions/Source/WorldConditions/Private/WorldConditionQuery.cpp, строка 357 · function

```
bool FWorldConditionQuerySharedDefinition::Identical(const FWorldConditionQuerySharedDefinition * Other,uint32 PortFlags) const
```

AST · строки 357–373

```
359 Если (!Other)
361   Возвращает false
364 Если (SchemaClass != Other->SchemaClass || StateMinAlignment != Other->StateMinAlignment || StateSize != Other->StateSize || bIsLinked != Other->bIsLinked)
369   Возвращает false
372 Возвращает Conditions.Identical(&Other->Conditions, PortFlags)
```

<a id="sym-794416"></a>

## FWorldConditionQuerySharedDefinition::Link

Plugins/Runtime/WorldConditions/Source/WorldConditions/Private/WorldConditionQuery.cpp, строка 376 · function

```
bool FWorldConditionQuerySharedDefinition::Link(const UObject * Outer)
```

AST · строки 376–461

```
378 Объявляет — bool bResult = true;
380 Записывает в StateMinAlignment значение 0
381 Записывает в StateSize значение 0
382 Записывает в bIsLinked значение false
384 Объявляет — const UWorldConditionSchema* Schema = SchemaClass.GetDefaultObject();
385 Если (!Schema)
387   Вызывает UE_LOGF(LogWorldCondition, Error, "World Condition: invalid schema class %ls in a query definition for %ls." , *GetPathNameSafe(*SchemaClass) , *GetPathNameSafe(Outer))
390   Возвращает false
394 Объявляет — int32 MinAlignment = 8;
395 Объявляет — int32 Offset = 0;
398 Обновляет Offset операцией += с sizeof(EWorldConditionResultValue)
401 Записывает в Offset значение Align(Offset, alignof(FWorldConditionItem))
402 Вызывает check(Offset == FWorldConditionQueryState::ItemsOffset)
403 Обновляет Offset операцией += с sizeof(FWorldConditionItem) * Conditions.Num()
406 Цикл — for (int32 Index = 0; Index < Conditions.Num(); Index++)
408   Объявляет — FWorldConditionBase* Condition = Conditions[Index].GetPtr<FWorldConditionBase>();
409   Если (!Condition)
411     Вызывает UE_LOGF(LogWorldCondition, Error, "World Condition: Encountered empty condition in a query definition for %ls. This may be caused by the query using a struct from a plugin that is not loaded, or the condition type is removed.", *GetNameSafe(Outer))
413     Возвращает false
415   Записывает в Condition->ConditionIndex значение Index
417   Если (auto* StateStruct = Condition->GetRuntimeStateType(); StateStruct && *StateStruct)
419     Объявляет — int32 StructMinAlignment = 0;
420     Объявляет — int32 StructSize = 0;
422     Если (const UScriptStruct* ScriptStruct = Cast<const UScriptStruct>(*StateStruct))
424       Записывает в StructMinAlignment значение ScriptStruct->GetMinAlignment()
425       Записывает в StructSize значение ScriptStruct->GetStructureSize()
426       Записывает в Condition->bIsStateObject значение false
428     Иначе
428       Если (const UClass* Class = Cast<const UClass>(*StateStruct))
430         Записывает в StructMinAlignment значение FWorldConditionStateObject::StaticStruct()->GetMinAlignment()
431         Записывает в StructSize значение FWorldConditionStateObject::StaticStruct()->GetStructureSize()
432         Записывает в Condition->bIsStateObject значение true
435     Вызывает check(StructMinAlignment > 0 && StructSize > 0)
437     Записывает в Offset значение Align(Offset, StructMinAlignment)
438     Записывает в Condition->StateDataOffset значение IntCastChecked<uint16>(Offset)
440     Обновляет Offset операцией += с StructSize
441     Записывает в MinAlignment значение FMath::Max(MinAlignment, StructMinAlignment)
443   Иначе
445     Записывает в Condition->StateDataOffset значение 0
449 Записывает в StateMinAlignment значение uint8(MinAlignment)
450 Записывает в StateSize значение uint16(Offset)
452 Цикл — for (int32 Index = 0; Index < Conditions.Num(); Index++)
454   Объявляет — FWorldConditionBase& Condition = Conditions[Index].Get<FWorldConditionBase>();
455   Обновляет bResult операцией &= с Condition.Initialize(*Schema)
458 Записывает в bIsLinked значение bResult
460 Возвращает bResult
```

<a id="sym-794417"></a>

## FWorldConditionQueryDefinition::IsValid

Plugins/Runtime/WorldConditions/Source/WorldConditions/Private/WorldConditionQuery.cpp, строка 467 · function

```
bool FWorldConditionQueryDefinition::IsValid() const
```

AST · строки 467–471

```
469 Объявляет — const FWorldConditionQuerySharedDefinition* Definition = SharedDefinition.GetPtr<FWorldConditionQuerySharedDefinition>();
470 Возвращает Definition != nullptr && Definition->IsLinked()
```

<a id="sym-794418"></a>

## FWorldConditionQueryDefinition::SetSchemaClass

Plugins/Runtime/WorldConditions/Source/WorldConditions/Private/WorldConditionQuery.cpp, строка 473 · function

```
void FWorldConditionQueryDefinition::SetSchemaClass(const TSubclassOf<UWorldConditionSchema> InSchema)
```

Выполняет присваивание SchemaClass из InSchema. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 473–476

```
475 Записывает в SchemaClass значение InSchema
```

<a id="sym-794419"></a>

## FWorldConditionQueryDefinition::Initialize

Plugins/Runtime/WorldConditions/Source/WorldConditions/Private/WorldConditionQuery.cpp, строка 479 · function

```
bool FWorldConditionQueryDefinition::Initialize(const UObject * Outer,const TSubclassOf<UWorldConditionSchema> InSchemaClass,const TConstArrayView<FWorldConditionEditable> InConditions)
```

AST · строки 479–484

```
481 Записывает в SchemaClass значение InSchemaClass
482 Записывает в EditableConditions значение InConditions
483 Возвращает Initialize(Outer)
```

<a id="sym-794420"></a>

## FWorldConditionQueryDefinition::GetDescription

Plugins/Runtime/WorldConditions/Source/WorldConditions/Private/WorldConditionQuery.cpp, строка 487 · function

```
FText FWorldConditionQueryDefinition::GetDescription() const
```

AST · строки 487–562

```
489 Объявляет — const FWorldConditionQuerySharedDefinition* Definition = SharedDefinition.GetPtr<FWorldConditionQuerySharedDefinition>();
490 Если (Definition == nullptr)
492   Возвращает LOCTEXT("Empty", "Empty")
495 Объявляет — const FInstancedStructContainer& Conditions = Definition->GetConditions();
496 Если (Conditions.Num() == 0)
498   Возвращает LOCTEXT("Empty", "Empty")
501 Объявляет — TStringBuilder<256> Builder;
503 Объявляет — const FWorldConditionBase* PrevCondition = nullptr;
504 Цикл — for (int32 Index = 0; Index < Conditions.Num(); Index++)
506   Объявляет — const FWorldConditionBase& Condition = Conditions[Index].Get<const FWorldConditionBase>();
507   Объявляет — const int32 CurrDepth = PrevCondition ? PrevCondition->GetNextExpressionDepth() : 0;
508   Объявляет — const int32 NextDepth = Condition.GetNextExpressionDepth();
509   Объявляет — const int32 DeltaDepth = NextDepth - CurrDepth;
510   Объявляет — const int32 OpenParens = FMath::Max(0, DeltaDepth);
511   Объявляет — const int32 CloseParens = FMath::Max(0, -DeltaDepth);
514   Объявляет — FText Operator;
515   Если (Index == 0)
517     Записывает в Operator значение LOCTEXT("IfOperator", "IF")
519   Иначе
519     Если (Condition.GetOperator() == EWorldConditionOperator::And)
521       Записывает в Operator значение LOCTEXT("AndOperator", "AND")
523     Иначе
523       Если (Condition.GetOperator() == EWorldConditionOperator::Or)
525         Записывает в Operator значение LOCTEXT("OrOperator", "OR")
527       Иначе
529         Вызывает ensureMsgf(false, TEXT("Unhandled operator %s\n"), *UEnum::GetValueAsString(Condition.GetOperator()))
530         Выходит из ближайшего цикла или switch — break;
532   Вызывает Builder.Append(Operator.ToString())
533   Вызывает Builder.AppendChar(' ')
536   Цикл — for (int32 Paren = 0; Paren < OpenParens; Paren++)
538     Вызывает Builder.AppendChar('(')
542   Объявляет — FText ConditionDesc = Condition.GetDescription();
543   Вызывает Builder.AppendChar('[')
544   Вызывает Builder.Append(ConditionDesc.ToString())
545   Вызывает Builder.AppendChar(']')
548   Цикл — for (int32 Paren = 0; Paren < CloseParens; Paren++)
550     Вызывает Builder.AppendChar(')')
553   Если ((Index + 1) < Conditions.Num())
555     Вызывает Builder.AppendChar(' ')
558   Записывает в PrevCondition значение &Condition
561 Возвращает FText::FromString(Builder.ToString())
```

<a id="sym-794421"></a>

## FWorldConditionQueryDefinition::Initialize

Plugins/Runtime/WorldConditions/Source/WorldConditions/Private/WorldConditionQuery.cpp, строка 564 · function

```
bool FWorldConditionQueryDefinition::Initialize(const UObject * Outer,const EInitializationMode InitializationMode)
```

AST · строки 564–644

```
566 Если (InitializationMode == EInitializationMode::UseExistingSharedDefinitionOnEmptyConditions && EditableConditions.IsEmpty())
569   Возвращает true
572 Объявляет — FConstSharedStruct OldSharedDefinition = SharedDefinition;
573 Вызывает SharedDefinition.Reset()
575 Если (!::IsValid(SchemaClass))
577   Вызывает UE_LOGF(LogWorldCondition, Warning, "World Condition: Failed to initialize query for %ls due to missing schema.", *GetFullNameSafe(Outer))
578   Возвращает false
581 Объявляет — const UWorldConditionSchema* Schema = SchemaClass.GetDefaultObject();
584 Объявляет — TArray<FStructView> ValidConditions;
585 Вызывает ValidConditions.Reserve(EditableConditions.Num())
586 Перебор — for (FWorldConditionEditable& EditableCondition : EditableConditions)
588   Если (EditableCondition.Condition.IsValid())
590     Если (Schema->IsStructAllowed(EditableCondition.Condition.GetScriptStruct()))
592       Объявляет — FWorldConditionBase& Condition = EditableCondition.Condition.GetMutable<FWorldConditionBase>();
594       Записывает в Condition.NextExpressionDepth значение EditableCondition.ExpressionDepth
595       Записывает в Condition.Operator значение EditableCondition.Operator
596       Записывает в Condition.bInvert значение EditableCondition.bInvert
598       Вызывает ValidConditions.Add(EditableCondition.Condition)
600     Иначе
602       Вызывает UE_LOGF(LogWorldCondition, Warning, "World Condition: Query for %ls contains condition of type %ls that is not allowed by schema %ls.", *GetFullNameSafe(Outer), *GetNameSafe(EditableCondition.Condition.GetScriptStruct()), *GetNameSafe(Schema))
608 Если (ValidConditions.IsEmpty())
611   Возвращает true
616 Если (ValidConditions.Num() > 0)
618   Объявляет — FWorldConditionBase& Condition = ValidConditions[0].Get<FWorldConditionBase>();
619   Записывает в Condition.Operator значение EWorldConditionOperator::Copy
622 Цикл — for (int32 Index = 0; Index < ValidConditions.Num(); Index++)
624   Объявляет — uint8 NextExpressionDepth = 0;
625   Если ((Index + 1) < ValidConditions.Num())
627     Объявляет — const FWorldConditionBase& NextCondition = ValidConditions[Index + 1].Get<FWorldConditionBase>();
628     Записывает в NextExpressionDepth значение NextCondition.NextExpressionDepth
631   Объявляет — FWorldConditionBase& Condition = ValidConditions[Index].Get<FWorldConditionBase>();
632   Записывает в Condition.NextExpressionDepth значение NextExpressionDepth
634   Записывает в Condition.ConditionIndex значение Index
638 Записывает в SharedDefinition значение FSharedStruct::Make<FWorldConditionQuerySharedDefinition>()
639 Объявляет — FWorldConditionQuerySharedDefinition& Definition = SharedDefinition.Get<FWorldConditionQuerySharedDefinition>();
640 Вызывает Definition.Set(SchemaClass, ValidConditions)
641 Вызывает Definition.Link(Outer)
643 Возвращает true
```

<a id="sym-794422"></a>

## FWorldConditionQueryDefinition::Serialize

Plugins/Runtime/WorldConditions/Source/WorldConditions/Private/WorldConditionQuery.cpp, строка 646 · function

```
bool FWorldConditionQueryDefinition::Serialize(FArchive & Ar)
```

AST с фрагментами · строки 646–754

```
648 Вызывает Ar.UsingCustomVersion(FWorldConditionCustomVersion::GUID)
650 Ветка препроцессора — #if WITH_EDITORONLY_DATA
655   Объявляет — TArray<FWorldConditionEditable> ConditionsToRestore;
656   Если (Ar.IsSaving() && Ar.IsCooking())
659     Записывает в ConditionsToRestore значение MoveTemp(EditableConditions)
661   Операция — ON_SCOPE_EXIT { if (ConditionsToRestore.Num()) { EditableConditions = MoveTemp(ConditionsToRestore); } }
677   Если (Ar.IsSaving() && Ar.IsPersistent() && !SharedDefinition.IsValid() && EditableConditions.Num() > 0)
682     Объявляет — const FUObjectSerializeContext* LoadContext = FUObjectThreadContext::Get().GetSerializeContext();
683     Объявляет — const UObject* Outer = LoadContext ? LoadContext->SerializedObject : nullptr;
684     Вызывает Initialize(Outer)
690 Если (Ar.IsLoading() || Ar.IsSaving() || Ar.IsCountingMemory() || Ar.IsObjectReferenceCollector())
692   Если (Ar.WantBinaryPropertySerialization())
694     Вызывает StaticStruct()->SerializeBin(Ar, this)
696   Иначе
698     Вызывает StaticStruct()->SerializeTaggedProperties(Ar, (uint8*)this, StaticStruct(), nullptr)
702 Если (Ar.CustomVer(FWorldConditionCustomVersion::GUID) >= FWorldConditionCustomVersion::StructSharedDefinition)
705   Объявляет — bool bHasSharedDefinition = SharedDefinition.IsValid();
706   Операция — Ar << bHasSharedDefinition
708   Если (Ar.IsLoading())
710     Если (bHasSharedDefinition)
712       Записывает в SharedDefinition значение FSharedStruct::Make<FWorldConditionQuerySharedDefinition>()
714     Иначе
716       Вызывает SharedDefinition.Reset()
720   Объявляет — FWorldConditionQuerySharedDefinition* RawDefinition = SharedDefinition.GetPtr<FWorldConditionQuerySharedDefinition>();
721   Если (RawDefinition && (Ar.IsLoading() || Ar.IsSaving() || Ar.IsCountingMemory() || Ar.IsObjectReferenceCollector()))
724     Объявляет — UScriptStruct* Struct = TBaseStructure<FWorldConditionQuerySharedDefinition>::Get();
726     Если (Ar.WantBinaryPropertySerialization())
728       Вызывает Struct->SerializeBin(Ar, RawDefinition)
730     Иначе
732       Вызывает Struct->SerializeTaggedProperties(Ar, (uint8*)RawDefinition, Struct, nullptr)
736     Вызывает RawDefinition->PostSerialize(Ar)
740 Ветка препроцессора — #if WITH_EDITORONLY_DATA
743   Если (Ar.IsLoading() && !SharedDefinition.IsValid() && EditableConditions.Num() > 0)
747     Объявляет — const FUObjectSerializeContext* LoadContext = FUObjectThreadContext::Get().GetSerializeContext();
748     Объявляет — const UObject* Outer = LoadContext ? LoadContext->SerializedObject : nullptr;
749     Вызывает Initialize(Outer)
753 Возвращает true
```

<a id="sym-794423"></a>

## FWorldConditionQueryDefinition::ImportTextItem

Plugins/Runtime/WorldConditions/Source/WorldConditions/Private/WorldConditionQuery.cpp, строка 756 · function

```
bool FWorldConditionQueryDefinition::ImportTextItem(const TCHAR * & Buffer,int32 PortFlags,UObject * Parent,FOutputDevice * ErrorText,FArchive * InSerializingArchive)
```

AST · строки 756–778

```
758 Если (const TCHAR* Result = TBaseStructure<FWorldConditionQueryDefinition>::Get()->ImportText(Buffer, this, Parent, PortFlags, ErrorText, TEXT("FWorldConditionQueryDefinition"), /*bAllowNativeOverride*/false))
760   Ветка препроцессора — #if WITH_EDITORONLY_DATA
761     Вызывает Initialize(Parent)
762     Ветка препроцессора — #else
767       Вызывает Initialize(Parent, EInitializationMode::ResetSharedDefinitionOnEmptyConditions)
770       Вызывает EditableConditions.Reset()
773   Записывает в Buffer значение Result
774   Возвращает true
777 Возвращает false
```

<a id="sym-794424"></a>

## FWorldConditionQueryDefinition::ExportTextItem

Plugins/Runtime/WorldConditions/Source/WorldConditions/Private/WorldConditionQuery.cpp, строка 780 · function

```
bool FWorldConditionQueryDefinition::ExportTextItem(FString & ValueStr,FWorldConditionQueryDefinition const & DefaultValue,class UObject * Parent,int32 PortFlags,class UObject * ExportRootScope) const
```

AST · строки 780–792

```
782 Ветка препроцессора — #if WITH_EDITOR
783   Если (PortFlags & PPF_PropertyWindow)
785     Объявляет — const FText Desc = GetDescription();
786     Записывает в ValueStr значение Desc.ToString()
787     Возвращает true
791 Возвращает false
```

<a id="sym-794425"></a>

## FWorldConditionQueryDefinition::AddStructReferencedObjects

Plugins/Runtime/WorldConditions/Source/WorldConditions/Private/WorldConditionQuery.cpp, строка 794 · function

```
void FWorldConditionQueryDefinition::AddStructReferencedObjects(FReferenceCollector & Collector) const
```

AST · строки 794–800

```
796 Если (FWorldConditionQuerySharedDefinition* Definition = SharedDefinition.GetPtr<FWorldConditionQuerySharedDefinition>())
798   Вызывает Collector.AddPropertyReferencesWithStructARO(FWorldConditionQuerySharedDefinition::StaticStruct(), Definition)
```

<a id="sym-794426"></a>

## FWorldConditionQueryDefinition::Identical

Plugins/Runtime/WorldConditions/Source/WorldConditions/Private/WorldConditionQuery.cpp, строка 802 · function

```
bool FWorldConditionQueryDefinition::Identical(const FWorldConditionQueryDefinition * Other,uint32 PortFlags) const
```

AST · строки 802–832

```
804 Если (!Other)
806   Возвращает false
809 Если (SchemaClass != Other->SchemaClass || SharedDefinition.IsValid() != Other->SharedDefinition.IsValid())
812   Возвращает false
815 Объявляет — const FWorldConditionQuerySharedDefinition* Definition = SharedDefinition.GetPtr<FWorldConditionQuerySharedDefinition>();
816 Объявляет — const FWorldConditionQuerySharedDefinition* OtherDefinition = Other->SharedDefinition.GetPtr<FWorldConditionQuerySharedDefinition>();
817 Если (Definition != nullptr && OtherDefinition != nullptr && !Definition->Identical(OtherDefinition, PortFlags))
821   Возвращает false
824 Ветка препроцессора — #if WITH_EDITORONLY_DATA
825   Если (EditableConditions != Other->EditableConditions)
827     Возвращает false
831 Возвращает true
```

<a id="sym-794427"></a>

## FWorldConditionQueryDefinition::TryRetargetingPathToConditions

Plugins/Runtime/WorldConditions/Source/WorldConditions/Private/WorldConditionQuery.cpp, строка 834 · function

```
bool FWorldConditionQueryDefinition::TryRetargetingPathToConditions(FPropertyBindingPath & InOutPath)
```

AST · строки 834–875

```
836 Объявляет — bool bConditionPathUpdated = false;
843 Объявляет — TArrayView<FPropertyBindingPathSegment> AllSegments = InOutPath.GetMutableSegments();
846 Объявляет — const FName EditableConditionsName("EditableConditions");
847 Цикл — for (int32 SegmentIndex = 0; SegmentIndex < AllSegments.Num(); ++SegmentIndex)
849   Объявляет — FPropertyBindingPathSegment& Segment = AllSegments[SegmentIndex];
850   Если (Segment.GetName() == EditableConditionsName)
852     Объявляет — const int32 NextSegmentIndex = SegmentIndex + 1;
853     Если (AllSegments.IsValidIndex(NextSegmentIndex))
855       Объявляет — const int32 EditableConditionIndex = Segment.GetArrayIndex();
856       Объявляет — const UStruct* InternalConditionStruct = AllSegments[NextSegmentIndex].GetInstanceStruct();
858       Записывает в AllSegments[SegmentIndex] значение FPropertyBindingPathSegment(GET_MEMBER_NAME_CHECKED(FWorldConditionQueryDefinition, SharedDefinition) , INDEX_NONE , FWorldConditionQuerySharedDefinition::StaticStruct() , EPropertyBindingPropertyAccessType::SharedStruct)
863       Записывает в AllSegments[NextSegmentIndex] значение FPropertyBindingPathSegment(GET_MEMBER_NAME_CHECKED(FWorldConditionQuerySharedDefinition, Conditions) , EditableConditionIndex , InternalConditionStruct , EPropertyBindingPropertyAccessType::StructInstanceContainer)
868       Записывает в bConditionPathUpdated значение true
870     Выходит из ближайшего цикла или switch — break;
874 Возвращает bConditionPathUpdated
```

<a id="sym-794428"></a>

## FWorldConditionQuery::DebugInitialize

Plugins/Runtime/WorldConditions/Source/WorldConditions/Private/WorldConditionQuery.cpp, строка 882 · function

```
bool FWorldConditionQuery::DebugInitialize(const UObject * Outer,const TSubclassOf<UWorldConditionSchema> InSchemaClass,const TConstArrayView<FWorldConditionEditable> InConditions)
```

AST · строки 882–890

```
884 Если (IsActive())
886   Возвращает false
889 Возвращает QueryDefinition.Initialize(Outer, InSchemaClass, InConditions)
```

<a id="sym-794429"></a>

## FWorldConditionQuery::Activate

Plugins/Runtime/WorldConditions/Source/WorldConditions/Private/WorldConditionQuery.cpp, строка 893 · function

```
bool FWorldConditionQuery::Activate(const UObject & InOwner,const FWorldConditionContextData & ContextData) const
```

AST · строки 893–903

```
895 Вызывает QueryState.Initialize(InOwner, QueryDefinition)
896 Если (!QueryState.IsInitialized())
898   Возвращает false
901 Объявляет — const FWorldConditionContext Context(QueryState, ContextData);
902 Возвращает Context.Activate()
```

<a id="sym-794430"></a>

## FWorldConditionQuery::IsTrue

Plugins/Runtime/WorldConditions/Source/WorldConditions/Private/WorldConditionQuery.cpp, строка 905 · function

```
bool FWorldConditionQuery::IsTrue(const FWorldConditionContextData & ContextData) const
```

AST · строки 905–909

```
907 Объявляет — const FWorldConditionContext Context(QueryState, ContextData);
908 Возвращает Context.IsTrue()
```

<a id="sym-794431"></a>

## FWorldConditionQuery::Deactivate

Plugins/Runtime/WorldConditions/Source/WorldConditions/Private/WorldConditionQuery.cpp, строка 911 · function

```
void FWorldConditionQuery::Deactivate(const FWorldConditionContextData & ContextData) const
```

AST · строки 911–915

```
913 Объявляет — const FWorldConditionContext Context(QueryState, ContextData);
914 Возвращает Context.Deactivate()
```

<a id="sym-794432"></a>

## FWorldConditionQuery::IsActive

Plugins/Runtime/WorldConditions/Source/WorldConditions/Private/WorldConditionQuery.cpp, строка 917 · function

```
bool FWorldConditionQuery::IsActive() const
```

Возвращает результат QueryState.IsInitialized без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 917–920

```
919 Возвращает QueryState.IsInitialized()
```

<a id="sym-794433"></a>

## UWorldConditionSchema::GetContextDataDescs

Plugins/Runtime/WorldConditions/Source/WorldConditions/Private/WorldConditionSchema.cpp, строка 9 · function

```
TConstArrayView<FWorldConditionContextDataDesc> UWorldConditionSchema::GetContextDataDescs() const
```

AST · строки 9–12

```
11 Возвращает ContextDataDescs
```

<a id="sym-794434"></a>

## UWorldConditionSchema::GetContextDataDescByRef

Plugins/Runtime/WorldConditions/Source/WorldConditions/Private/WorldConditionSchema.cpp, строка 14 · function

```
const FWorldConditionContextDataDesc * UWorldConditionSchema::GetContextDataDescByRef(const FWorldConditionContextDataRef & Ref) const
```

AST · строки 14–17

```
16 Возвращает Ref.IsValid() ? &ContextDataDescs[Ref.Index] : nullptr
```

<a id="sym-794435"></a>

## UWorldConditionSchema::GetContextDataDescByIndex

Plugins/Runtime/WorldConditions/Source/WorldConditions/Private/WorldConditionSchema.cpp, строка 19 · function

```
const FWorldConditionContextDataDesc & UWorldConditionSchema::GetContextDataDescByIndex(const int32 Index) const
```

Возвращает результат индексирования ContextDataDescs значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа ContextDataDescs.

Границы Ctags · строки 19–22

```
21 Возвращает ContextDataDescs[Index]
```

<a id="sym-794436"></a>

## UWorldConditionSchema::GetContextDataTypeByRef

Plugins/Runtime/WorldConditions/Source/WorldConditions/Private/WorldConditionSchema.cpp, строка 24 · function

```
EWorldConditionContextDataType UWorldConditionSchema::GetContextDataTypeByRef(const FWorldConditionContextDataRef & Ref) const
```

AST · строки 24–27

```
26 Возвращает Ref.IsValid() ? ContextDataDescs[Ref.Index].Type : EWorldConditionContextDataType::Persistent
```

<a id="sym-794437"></a>

## UWorldConditionSchema::GetContextDataTypeByIndex

Plugins/Runtime/WorldConditions/Source/WorldConditions/Private/WorldConditionSchema.cpp, строка 29 · function

```
EWorldConditionContextDataType UWorldConditionSchema::GetContextDataTypeByIndex(const int32 Index) const
```

AST · строки 29–32

```
31 Возвращает ContextDataDescs[Index].Type
```

<a id="sym-794438"></a>

## UWorldConditionSchema::GetContextDataRefByName

Plugins/Runtime/WorldConditions/Source/WorldConditions/Private/WorldConditionSchema.cpp, строка 34 · function

```
FWorldConditionContextDataRef UWorldConditionSchema::GetContextDataRefByName(const FName DataName,const UStruct * Struct) const
```

AST · строки 34–38

```
36 Объявляет — const int32 Index = GetContextDataIndexByName(DataName, Struct);
37 Возвращает (Index == INDEX_NONE) ? FWorldConditionContextDataRef() : FWorldConditionContextDataRef(DataName, Index)
```

<a id="sym-794439"></a>

## UWorldConditionSchema::GetContextDataIndexByName

Plugins/Runtime/WorldConditions/Source/WorldConditions/Private/WorldConditionSchema.cpp, строка 40 · function

```
int32 UWorldConditionSchema::GetContextDataIndexByName(const FName DataName,const UStruct * Struct) const
```

AST · строки 40–46

```
42 Возвращает ContextDataDescs.IndexOfByPredicate([DataName, Struct](const FWorldConditionContextDataDesc& Desc) { return Desc.Name == DataName && Desc.MatchesType(Struct); })
```

<a id="sym-794440"></a>

## UWorldConditionSchema::GetContextDataIndexByName::__anon4182d2460102

Plugins/Runtime/WorldConditions/Source/WorldConditions/Private/WorldConditionSchema.cpp, строка 43 · function

```
UWorldConditionSchema::GetContextDataIndexByName::__anon4182d2460102(const FWorldConditionContextDataDesc& Desc)
```

Лямбда AST · строки 43–45

```
42 Захват лямбды — [DataName, Struct]
44 Возвращает Desc.Name == DataName && Desc.MatchesType(Struct)
```

<a id="sym-794441"></a>

## UWorldConditionSchema::GetContextDataDescByName

Plugins/Runtime/WorldConditions/Source/WorldConditions/Private/WorldConditionSchema.cpp, строка 48 · function

```
const FWorldConditionContextDataDesc * UWorldConditionSchema::GetContextDataDescByName(const FName DataName,const TArray<const UStruct * > & Structs) const
```

AST · строки 48–57

```
50 Возвращает ContextDataDescs.FindByPredicate([DataName, &Structs](const FWorldConditionContextDataDesc& Desc) { return Desc.Name == DataName && Algo::AnyOf(Structs, [&Desc] (const UStruct* Struct) { return Desc.MatchesType(Struct); }); })
```

<a id="sym-794442"></a>

## UWorldConditionSchema::GetContextDataDescByName::__anon4182d2460202

Plugins/Runtime/WorldConditions/Source/WorldConditions/Private/WorldConditionSchema.cpp, строка 51 · function

```
UWorldConditionSchema::GetContextDataDescByName::__anon4182d2460202(const FWorldConditionContextDataDesc& Desc)
```

Лямбда AST · строки 51–56

```
50 Захват лямбды — [DataName, &Structs]
52 Возвращает Desc.Name == DataName && Algo::AnyOf(Structs, [&Desc] (const UStruct* Struct) { return Desc.MatchesType(Struct); })
```

<a id="sym-794443"></a>

## UWorldConditionSchema::GetContextDataDescByName::__anon4182d2460202::__anon4182d2460302

Plugins/Runtime/WorldConditions/Source/WorldConditions/Private/WorldConditionSchema.cpp, строка 53 · function

```
UWorldConditionSchema::GetContextDataDescByName::__anon4182d2460202::__anon4182d2460302(const UStruct* Struct)
```

Лямбда AST · строки 53–55

```
52 Захват лямбды — [&Desc]
54 Возвращает Desc.MatchesType(Struct)
```

<a id="sym-794444"></a>

## UWorldConditionSchema::AddContextDataDesc

Plugins/Runtime/WorldConditions/Source/WorldConditions/Private/WorldConditionSchema.cpp, строка 59 · function

```
FWorldConditionContextDataRef UWorldConditionSchema::AddContextDataDesc(const FName InName,const UStruct * InStruct,const EWorldConditionContextDataType InType)
```

AST · строки 59–64

```
61 Объявляет — const int32 Index = ContextDataDescs.Num();
62 Вызывает ContextDataDescs.Emplace(InName, InStruct, InType)
63 Возвращает FWorldConditionContextDataRef(InName, Index)
```

<a id="sym-794445"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/WorldConditions/Source/WorldConditions/Private/WorldConditionTypes.cpp, строка 7 · prototype

```
DEFINE_LOG_CATEGORY(LogWorldCondition)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-794446"></a>

## FWorldConditionsModule::StartupModule

Plugins/Runtime/WorldConditions/Source/WorldConditions/Private/WorldConditionsModule.cpp, строка 9 · prototype

```
void FWorldConditionsModule::StartupModule()
```

Реализация для этой записи пока не установлена.

<a id="sym-794447"></a>

## FWorldConditionsModule::ShutdownModule

Plugins/Runtime/WorldConditions/Source/WorldConditions/Private/WorldConditionsModule.cpp, строка 10 · prototype

```
void FWorldConditionsModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0795.md#sym-794449)

<a id="sym-794448"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/WorldConditions/Source/WorldConditions/Private/WorldConditionsModule.cpp, строка 13 · function

```
IMPLEMENT_MODULE(FWorldConditionsModule,WorldConditions)
```

Границы Ctags · строки 13–17

```
16 Пустое тело функции.
```

<a id="sym-794449"></a>

## FWorldConditionsModule::ShutdownModule

Plugins/Runtime/WorldConditions/Source/WorldConditions/Private/WorldConditionsModule.cpp, строка 19 · function

```
void FWorldConditionsModule::ShutdownModule()
```

AST · строки 19–21

```
20 Пустое тело функции.
```

<a id="sym-794450"></a>

## FWorldConditionBase::FWorldConditionBase

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionBase.h, строка 121 · function

```
FWorldConditionBase::FWorldConditionBase()
```

AST · строки 121–126

```
122 Инициализирует — : bIsStateObject(false) , bCanCacheResult(true) , bInvert(false)
125 Пустое тело функции.
```

<a id="sym-794451"></a>

## FWorldConditionBase::~FWorldConditionBase

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionBase.h, строка 127 · prototype

```
UE_API FWorldConditionBase::~FWorldConditionBase()
```

[Разбор связанной реализации](symbols-0795.md#sym-794394)

<a id="sym-794452"></a>

## FWorldConditionBase::GetRuntimeStateType

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionBase.h, строка 130 · function

```
TObjectPtr<const UStruct> * FWorldConditionBase::GetRuntimeStateType() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 130–130

```
130 Возвращает nullptr
```

<a id="sym-794453"></a>

## FWorldConditionBase::GetDescription

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionBase.h, строка 133 · prototype

```
UE_API FText FWorldConditionBase::GetDescription() const
```

[Разбор связанной реализации](symbols-0795.md#sym-794395)

Комментарий исходника

```
@return Description to be shown in the UI or any debug tool.
```

<a id="sym-794454"></a>

## FWorldConditionBase::Initialize

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionBase.h, строка 143 · prototype

```
UE_API bool FWorldConditionBase::Initialize(const UWorldConditionSchema & Schema)
```

[Разбор связанной реализации](symbols-0795.md#sym-794396)

Комментарий исходника

```
Initializes the condition to be used with a specific schema.
This is called on PostLoad(), or during editing to make sure the data stays in sync with the schema.
This is the place to resolve all the Context Data References,
and set bCanCacheResult based on if the context data type.
@param Schema The schema to initialize the condition for.
@return True if init succeeded.
```

<a id="sym-794455"></a>

## FWorldConditionBase::Activate

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionBase.h, строка 151 · prototype

```
UE_API bool FWorldConditionBase::Activate(const FWorldConditionContext & Context) const
```

[Разбор связанной реализации](symbols-0795.md#sym-794397)

Комментарий исходника

```
Called to activate the condition.
The state data for the conditions can be accessed via the Context.
@param Context Context that stores the context data and state of the query.
@return True if activation succeeded.
```

<a id="sym-794456"></a>

## FWorldConditionBase::IsTrue

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionBase.h, строка 159 · prototype

```
UE_API FWorldConditionResult FWorldConditionBase::IsTrue(const FWorldConditionContext & Context) const
```

[Разбор связанной реализации](symbols-0795.md#sym-794398)

Комментарий исходника

```
Called to check the condition state.
The state data for the conditions can be accessed via the Context.
@param Context Context that stores the context data and state of the query.
@return The state of the condition.
```

<a id="sym-794457"></a>

## FWorldConditionBase::Deactivate

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionBase.h, строка 166 · prototype

```
UE_API void FWorldConditionBase::Deactivate(const FWorldConditionContext & Context) const
```

[Разбор связанной реализации](symbols-0795.md#sym-794399)

Комментарий исходника

```
Called to deactivate the condition.
The state data for the conditions can be accessed via the Context.
@param Context Context that stores the context data and state of the query.
```

<a id="sym-794458"></a>

## FWorldConditionBase::GetStateDataOffset

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionBase.h, строка 169 · function

```
uint16 FWorldConditionBase::GetStateDataOffset() const
```

AST · строки 169–169

```
169 Возвращает StateDataOffset
```

<a id="sym-794459"></a>

## FWorldConditionBase::GetConditionIndex

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionBase.h, строка 172 · function

```
uint8 FWorldConditionBase::GetConditionIndex() const
```

AST · строки 172–172

```
172 Возвращает ConditionIndex
```

<a id="sym-794460"></a>

## FWorldConditionBase::IsStateObject

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionBase.h, строка 175 · function

```
bool FWorldConditionBase::IsStateObject() const
```

AST · строки 175–175

```
175 Возвращает bIsStateObject
```

<a id="sym-794461"></a>

## FWorldConditionBase::ShouldInvertResult

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionBase.h, строка 178 · function

```
bool FWorldConditionBase::ShouldInvertResult() const
```

AST · строки 178–178

```
178 Возвращает bInvert
```

<a id="sym-794462"></a>

## FWorldConditionBase::GetOperator

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionBase.h, строка 181 · function

```
EWorldConditionOperator FWorldConditionBase::GetOperator() const
```

AST · строки 181–181

```
181 Возвращает Operator
```

<a id="sym-794463"></a>

## FWorldConditionBase::GetNextExpressionDepth

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionBase.h, строка 184 · function

```
uint8 FWorldConditionBase::GetNextExpressionDepth() const
```

AST · строки 184–184

```
184 Возвращает NextExpressionDepth
```

<a id="sym-794464"></a>

## FWorldConditionContextData::FWorldConditionContextData

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionContext.h, строка 58 · prototype

```
FWorldConditionContextData::FWorldConditionContextData()
```

Явное объявление · строки 58–58

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-794465"></a>

## FWorldConditionContextData::FWorldConditionContextData

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionContext.h, строка 61 · prototype

```
FWorldConditionContextData::FWorldConditionContextData(const FWorldConditionContextData & Other)
```

Явное объявление · строки 61–61

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-794466"></a>

## FWorldConditionContextData::FWorldConditionContextData

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionContext.h, строка 62 · prototype

```
FWorldConditionContextData::FWorldConditionContextData(FWorldConditionContextData && Other)
```

Явное объявление · строки 62–62

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-794467"></a>

## FWorldConditionContextData::operator =

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionContext.h, строка 63 · prototype

```
FWorldConditionContextData & FWorldConditionContextData::operator =(const FWorldConditionContextData & Other)
```

Явное объявление · строки 63–63

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-794468"></a>

## FWorldConditionContextData::operator =

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionContext.h, строка 64 · prototype

```
FWorldConditionContextData & FWorldConditionContextData::operator =(FWorldConditionContextData && Other)
```

Явное объявление · строки 64–64

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-794469"></a>

## FWorldConditionContextData::FWorldConditionContextData

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionContext.h, строка 66 · function

```
FWorldConditionContextData::FWorldConditionContextData(const UWorldConditionSchema & InSchema)
```

Передаёт управление SetSchema с аргументами InSchema. Сам вызов записан как отдельная инструкция.

AST · строки 66–69

```
68 Вызывает SetSchema(InSchema)
```

<a id="sym-794470"></a>

## FWorldConditionContextData::IsValid

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionContext.h, строка 72 · function

```
bool FWorldConditionContextData::IsValid() const
```

Результат определяет оператор != для левого операнда Schema и правого операнда nullptr.

AST · строки 72–72

```
72 Возвращает Schema != nullptr
```

<a id="sym-794471"></a>

## FWorldConditionContextData::IsSchemaChildOf

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionContext.h, строка 75 · function

```
bool FWorldConditionContextData::IsSchemaChildOf(const UWorldConditionSchema * OtherSchema) const
```

AST · строки 75–78

```
77 Возвращает Schema && OtherSchema && Schema->IsA(OtherSchema->GetClass())
```

<a id="sym-794472"></a>

## FWorldConditionContextData::GetSchema

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionContext.h, строка 81 · function

```
const UWorldConditionSchema * FWorldConditionContextData::GetSchema() const
```

AST · строки 81–81

```
81 Возвращает Schema
```

<a id="sym-794473"></a>

## FWorldConditionContextData::SetSchema

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionContext.h, строка 84 · function

```
void FWorldConditionContextData::SetSchema(const UWorldConditionSchema & InSchema)
```

AST · строки 84–92

```
86 Записывает в Schema значение &InSchema
87 Вызывает Views.Init(FWorldConditionDataView(), Schema->GetContextDataDescs().Num())
88 Цикл — for (int32 Index = 0; Index < Views.Num(); Index++)
90   Записывает в Views[Index] значение FWorldConditionDataView(Schema->GetContextDataTypeByIndex(Index))
```

<a id="sym-794474"></a>

## FWorldConditionContextData::SetContextData

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionContext.h, строка 95 · function

```
bool FWorldConditionContextData::SetContextData(const FWorldConditionContextDataRef & Ref,const FConstStructView StructView)
```

AST · строки 95–105

```
97 Вызывает check(Schema)
98 Если (Ref.IsValid())
100   Вызывает check(StructView.GetScriptStruct()->IsChildOf(Schema->GetContextDataDescByRef(Ref)->Struct))
101   Записывает в Views[Ref.GetIndex()] значение FWorldConditionDataView(StructView, Schema->GetContextDataTypeByRef(Ref))
102   Возвращает true
104 Возвращает false
```

<a id="sym-794475"></a>

## FWorldConditionContextData::SetContextData

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionContext.h, строка 109 · function

```
TEnableIf<!TIsDerivedFrom<T,UObject>::IsDerived,bool>::Type FWorldConditionContextData::SetContextData(const FWorldConditionContextDataRef & Ref,const T * Value)
```

AST · строки 109–119

```
111 Вызывает check(Schema)
112 Если (Ref.IsValid())
114   Вызывает check(TBaseStructure<T>::Get()->IsChildOf(Schema->GetContextDataDescByRef(Ref)->Struct))
115   Записывает в Views[Ref.GetIndex()] значение FWorldConditionDataView(TBaseStructure<T>::Get(), reinterpret_cast<const uint8*>(Value), Schema->GetContextDataTypeByRef(Ref))
116   Возвращает true
118 Возвращает false
```

<a id="sym-794476"></a>

## FWorldConditionContextData::SetContextData

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionContext.h, строка 123 · function

```
TEnableIf<TIsDerivedFrom<T,UObject>::IsDerived,bool>::Type FWorldConditionContextData::SetContextData(const FWorldConditionContextDataRef & Ref,const T * Object)
```

AST · строки 123–133

```
125 Вызывает check(Schema)
126 Если (Ref.IsValid())
128   Вызывает check(Object == nullptr || Object->GetClass()->IsChildOf(Schema->GetContextDataDescByRef(Ref)->Struct))
129   Записывает в Views[Ref.GetIndex()] значение FWorldConditionDataView(Object, Schema->GetContextDataTypeByRef(Ref))
130   Возвращает true
132 Возвращает false
```

<a id="sym-794477"></a>

## FWorldConditionContextData::SetContextData

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionContext.h, строка 137 · function

```
TEnableIf<!TIsDerivedFrom<T,UObject>::IsDerived,bool>::Type FWorldConditionContextData::SetContextData(const FName Name,const T * Value)
```

AST · строки 137–148

```
139 Вызывает check(Schema)
140 Объявляет — const int32 Index = Schema->GetContextDataIndexByName(Name, TBaseStructure<T>::Get());
141 Если (Index != INDEX_NONE)
143   Вызывает check(TBaseStructure<T>::Get()->IsChildOf(Schema->GetContextDataDescByIndex(Index).Struct))
144   Записывает в Views[Index] значение FWorldConditionDataView(TBaseStructure<T>::Get(), reinterpret_cast<const uint8*>(Value), Schema->GetContextDataTypeByIndex(Index))
145   Возвращает true
147 Возвращает false
```

<a id="sym-794478"></a>

## FWorldConditionContextData::SetContextData

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionContext.h, строка 152 · function

```
TEnableIf<TIsDerivedFrom<T,UObject>::IsDerived,bool>::Type FWorldConditionContextData::SetContextData(const FName Name,const T * Object)
```

AST · строки 152–163

```
154 Вызывает check(Schema)
155 Объявляет — const int32 Index = Schema->GetContextDataIndexByName(Name, T::StaticClass());
156 Если (Index != INDEX_NONE)
158   Вызывает check(Object == nullptr || Object->GetClass()->IsChildOf(Schema->GetContextDataDescByIndex(Index).Struct))
159   Записывает в Views[Index] значение FWorldConditionDataView(Object, Schema->GetContextDataTypeByIndex(Index))
160   Возвращает true
162 Возвращает false
```

<a id="sym-794479"></a>

## FWorldConditionContextData::GetContextDataType

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionContext.h, строка 166 · function

```
EWorldConditionContextDataType FWorldConditionContextData::GetContextDataType(const FWorldConditionContextDataRef & Ref) const
```

AST · строки 166–170

```
168 Вызывает check(Ref.IsValid())
169 Возвращает Views[Ref.GetIndex()].GetType()
```

<a id="sym-794480"></a>

## FWorldConditionContextData::GetContextDataPtr

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionContext.h, строка 174 · function

```
T * FWorldConditionContextData::GetContextDataPtr(const FWorldConditionContextDataRef & Ref) const
```

AST · строки 174–178

```
176 Вызывает check(Ref.IsValid())
177 Возвращает Views[Ref.GetIndex()].template GetPtr<T>()
```

<a id="sym-794481"></a>

## FWorldConditionContextData::TryGetContextDataPtr

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionContext.h, строка 182 · function

```
T * FWorldConditionContextData::TryGetContextDataPtr(const FWorldConditionContextDataRef & Ref) const
```

AST · строки 182–186

```
184 Вызывает check(Ref.IsValid())
185 Возвращает Views[Ref.GetIndex()].template TryGetPtr<T>()
```

<a id="sym-794482"></a>

## FWorldConditionContext::FWorldConditionContext

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionContext.h, строка 202 · function

```
FWorldConditionContext::FWorldConditionContext(FWorldConditionQueryState & InQueryState,const FWorldConditionContextData & InContextData)
```

AST · строки 202–207

```
203 Инициализирует — : QueryState(InQueryState) , ContextData(InContextData)
206 Записывает в World значение IsValid(QueryState.GetOwner()) ? QueryState.GetOwner()->GetWorld() : nullptr
```

<a id="sym-794483"></a>

## FWorldConditionContext::FWorldConditionContext

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionContext.h, строка 210 · prototype

```
FWorldConditionContext::FWorldConditionContext(const FWorldConditionContext & Other)
```

Явное объявление · строки 210–210

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-794484"></a>

## FWorldConditionContext::FWorldConditionContext

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionContext.h, строка 211 · prototype

```
FWorldConditionContext::FWorldConditionContext(FWorldConditionContext && Other)
```

Явное объявление · строки 211–211

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-794485"></a>

## FWorldConditionContext::operator =

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionContext.h, строка 212 · prototype

```
FWorldConditionContext & FWorldConditionContext::operator =(const FWorldConditionContext & Other)
```

Явное объявление · строки 212–212

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-794486"></a>

## FWorldConditionContext::operator =

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionContext.h, строка 213 · prototype

```
FWorldConditionContext & FWorldConditionContext::operator =(FWorldConditionContext && Other)
```

Явное объявление · строки 213–213

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-794487"></a>

## FWorldConditionContext::GetOwner

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionContext.h, строка 216 · function

```
const UObject * FWorldConditionContext::GetOwner() const
```

Возвращает результат QueryState.GetOwner без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 216–216

```
216 Возвращает QueryState.GetOwner()
```

<a id="sym-794488"></a>

## FWorldConditionContext::GetWorld

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionContext.h, строка 219 · function

```
UWorld * FWorldConditionContext::GetWorld() const
```

AST · строки 219–219

```
219 Возвращает World
```

<a id="sym-794489"></a>

## FWorldConditionContext::GetSchema

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionContext.h, строка 222 · function

```
const UWorldConditionSchema * FWorldConditionContext::GetSchema() const
```

Возвращает результат ContextData.GetSchema без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 222–222

```
222 Возвращает ContextData.GetSchema()
```

<a id="sym-794490"></a>

## FWorldConditionContext::GetContextDataType

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionContext.h, строка 225 · function

```
EWorldConditionContextDataType FWorldConditionContext::GetContextDataType(const FWorldConditionContextDataRef & Ref) const
```

Возвращает результат ContextData.GetContextDataType с аргументами Ref. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 225–228

```
227 Возвращает ContextData.GetContextDataType(Ref)
```

<a id="sym-794491"></a>

## FWorldConditionContext::GetContextDataPtr

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionContext.h, строка 232 · function

```
T * FWorldConditionContext::GetContextDataPtr(const FWorldConditionContextDataRef & Ref) const
```

AST · строки 232–235

```
234 Возвращает ContextData.template GetContextDataPtr<T>(Ref)
```

<a id="sym-794492"></a>

## FWorldConditionContext::GetContextDataTuplePtr

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionContext.h, строка 242 · function

```
TTuple<T * ...> FWorldConditionContext::GetContextDataTuplePtr(const FWorldConditionContextDataRef & Ref) const
```

AST · строки 242–245

```
244 Возвращает TTuple<T*...>(ContextData.template TryGetContextDataPtr<T>(Ref)...)
```

<a id="sym-794493"></a>

## FWorldConditionContext::GetState

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionContext.h, строка 249 · function

```
T::FStateType & FWorldConditionContext::GetState(const T & Condition) const
```

Границы Ctags · строки 249–253

```
251 Операция — static_assert(TIsDerivedFrom<T, FWorldConditionBase>::IsDerived, "Expecting Conditions to derive from FWorldConditionBase.");
252 Возвращает QueryState.GetStateStruct(Condition).template Get<typename T::FStateType>()
```

<a id="sym-794494"></a>

## FWorldConditionContext::GetState

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionContext.h, строка 257 · function

```
T::UStateType & FWorldConditionContext::GetState(const T & Condition) const
```

Границы Ctags · строки 257–261

```
259 Операция — static_assert(TIsDerivedFrom<T, FWorldConditionBase>::IsDerived, "Expecting Conditions to derive from FWorldConditionBase.");
260 Возвращает *CastChecked<typename T::UStateType>(QueryState.GetStateObject(Condition))
```

<a id="sym-794495"></a>

## FWorldConditionContext::GetQueryState

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionContext.h, строка 264 · function

```
FWorldConditionQueryState & FWorldConditionContext::GetQueryState() const
```

Границы Ctags · строки 264–264

```
264 Возвращает QueryState
```

<a id="sym-794496"></a>

## FWorldConditionContext::GetInvalidationHandle

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionContext.h, строка 272 · function

```
FWorldConditionResultInvalidationHandle FWorldConditionContext::GetInvalidationHandle(const FWorldConditionBase & Condition) const
```

Возвращает результат QueryState.GetInvalidationHandle с аргументами Condition. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 272–275

```
274 Возвращает QueryState.GetInvalidationHandle(Condition)
```

<a id="sym-794497"></a>

## FWorldConditionContext::Activate

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionContext.h, строка 281 · prototype

```
UE_API bool FWorldConditionContext::Activate() const
```

[Разбор связанной реализации](symbols-0795.md#sym-794400)

Комментарий исходника

```
Calls Activate() on the world conditions in the query.
@return true of the activation succeeded, or false if failed. Failed queries will return false when IsTrue() is called.
```

<a id="sym-794498"></a>

## FWorldConditionContext::IsTrue

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionContext.h, строка 289 · prototype

```
UE_API bool FWorldConditionContext::IsTrue() const
```

[Разбор связанной реализации](symbols-0795.md#sym-794401)

Комментарий исходника

```
Evaluates the result of the query.
Intermediate results may be cached, and are stored in the query state.
If a cached result is invalidated, or the query relies on dynamic context data, IsTrue() is called on the necessary conditions.
@return the value of the query condition expression.
```

<a id="sym-794499"></a>

## FWorldConditionContext::Deactivate

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionContext.h, строка 294 · prototype

```
UE_API void FWorldConditionContext::Deactivate() const
```

[Разбор связанной реализации](symbols-0795.md#sym-794402)

Комментарий исходника

```
Calls Deactivate() on the world conditions in the query.
```

<a id="sym-794500"></a>

## FWorldConditionEditable::FWorldConditionEditable

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionQuery.h, строка 44 · prototype

```
FWorldConditionEditable::FWorldConditionEditable()
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-794501"></a>

## FWorldConditionEditable::FWorldConditionEditable

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionQuery.h, строка 46 · function

```
FWorldConditionEditable::FWorldConditionEditable(const uint8 InExpressionDepth,const EWorldConditionOperator InOperator,const FConstStructView InCondition)
```

AST · строки 46–51

```
47 Инициализирует — : ExpressionDepth(InExpressionDepth) , Operator(InOperator) , Condition(InCondition)
50 Пустое тело функции.
```

<a id="sym-794502"></a>

## FWorldConditionEditable::FWorldConditionEditable

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionQuery.h, строка 53 · function

```
FWorldConditionEditable::FWorldConditionEditable(const uint8 InExpressionDepth,const EWorldConditionOperator InOperator,const bool bInInvert,const FConstStructView InCondition)
```

AST · строки 53–59

```
54 Инициализирует — : ExpressionDepth(InExpressionDepth) , Operator(InOperator) , bInvert(bInInvert) , Condition(InCondition)
58 Пустое тело функции.
```

<a id="sym-794503"></a>

## FWorldConditionEditable::Reset

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionQuery.h, строка 61 · function

```
void FWorldConditionEditable::Reset()
```

AST · строки 61–66

```
63 Записывает в Operator значение EWorldConditionOperator::And
64 Записывает в ExpressionDepth значение 0
65 Вызывает Condition.Reset()
```

<a id="sym-794504"></a>

## FWorldConditionEditable::operator ==

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionQuery.h, строка 68 · function

```
bool FWorldConditionEditable::operator ==(const FWorldConditionEditable & Other) const
```

AST · строки 68–74

```
70 Возвращает ExpressionDepth == Other.ExpressionDepth && Operator == Other.Operator && bInvert == Other.bInvert && Condition == Other.Condition
```

<a id="sym-794505"></a>

## FWorldConditionEditable::operator !=

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionQuery.h, строка 76 · function

```
bool FWorldConditionEditable::operator !=(const FWorldConditionEditable & Other) const
```

AST · строки 76–79

```
78 Возвращает !(*this == Other)
```

<a id="sym-794506"></a>

## FWorldConditionQuerySharedDefinition::FWorldConditionQuerySharedDefinition

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionQuery.h, строка 107 · function

```
FWorldConditionQuerySharedDefinition::FWorldConditionQuerySharedDefinition()
```

AST · строки 107–110

```
108 Инициализирует — : bIsLinked(false)
109 Пустое тело функции.
```

<a id="sym-794507"></a>

## FWorldConditionQuerySharedDefinition::PostSerialize

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionQuery.h, строка 112 · prototype

```
UE_API void FWorldConditionQuerySharedDefinition::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-0795.md#sym-794414)

<a id="sym-794508"></a>

## FWorldConditionQuerySharedDefinition::Identical

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionQuery.h, строка 113 · prototype

```
UE_API bool FWorldConditionQuerySharedDefinition::Identical(const FWorldConditionQuerySharedDefinition * Other,uint32 PortFlags) const
```

[Разбор связанной реализации](symbols-0795.md#sym-794415)

<a id="sym-794509"></a>

## FWorldConditionQuerySharedDefinition::GetSchemaClass

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionQuery.h, строка 116 · function

```
TSubclassOf<UWorldConditionSchema> FWorldConditionQuerySharedDefinition::GetSchemaClass() const
```

AST · строки 116–119

```
118 Возвращает SchemaClass
```

<a id="sym-794510"></a>

## FWorldConditionQuerySharedDefinition::GetConditions

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionQuery.h, строка 122 · function

```
const FInstancedStructContainer & FWorldConditionQuerySharedDefinition::GetConditions() const
```

Границы Ctags · строки 122–125

```
124 Возвращает Conditions
```

<a id="sym-794511"></a>

## FWorldConditionQuerySharedDefinition::GetStateSize

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionQuery.h, строка 128 · function

```
int32 FWorldConditionQuerySharedDefinition::GetStateSize() const
```

AST · строки 128–131

```
130 Возвращает StateSize
```

<a id="sym-794512"></a>

## FWorldConditionQuerySharedDefinition::GetStateMinAlignment

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionQuery.h, строка 134 · function

```
int32 FWorldConditionQuerySharedDefinition::GetStateMinAlignment() const
```

AST · строки 134–137

```
136 Возвращает StateMinAlignment
```

<a id="sym-794513"></a>

## FWorldConditionQuerySharedDefinition::IsLinked

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionQuery.h, строка 140 · function

```
bool FWorldConditionQuerySharedDefinition::IsLinked() const
```

AST · строки 140–143

```
142 Возвращает bIsLinked
```

<a id="sym-794514"></a>

## FWorldConditionQuerySharedDefinition::Link

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionQuery.h, строка 148 · prototype

```
UE_API bool FWorldConditionQuerySharedDefinition::Link(const UObject * Outer)
```

[Разбор связанной реализации](symbols-0795.md#sym-794416)

Комментарий исходника

```
Updates the state memory layout and initializes the conditions.
```

<a id="sym-794515"></a>

## FWorldConditionQuerySharedDefinition::Set

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionQuery.h, строка 151 · prototype

```
UE_API void FWorldConditionQuerySharedDefinition::Set(const TSubclassOf<UWorldConditionSchema> InSchema,const TArrayView<FConstStructView> InConditions)
```

[Разбор связанной реализации](symbols-0795.md#sym-794412)

Комментарий исходника

```
Sets the definition data.
```

<a id="sym-794516"></a>

## FWorldConditionQuerySharedDefinition::Set

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionQuery.h, строка 152 · prototype

```
UE_API void FWorldConditionQuerySharedDefinition::Set(const TSubclassOf<UWorldConditionSchema> InSchema,const TArrayView<FStructView> InConditions)
```

[Разбор связанной реализации](symbols-0795.md#sym-794413)

<a id="sym-794517"></a>

## FWorldConditionQueryDefinition::SetSchemaClass

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionQuery.h, строка 195 · prototype

```
UE_API void FWorldConditionQueryDefinition::SetSchemaClass(const TSubclassOf<UWorldConditionSchema> InSchema)
```

[Разбор связанной реализации](symbols-0795.md#sym-794418)

Комментарий исходника

```
Sets the schema class that is used to create the conditions.
```

<a id="sym-794518"></a>

## FWorldConditionQueryDefinition::GetSchemaClass

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionQuery.h, строка 198 · function

```
TSubclassOf<UWorldConditionSchema> FWorldConditionQueryDefinition::GetSchemaClass() const
```

AST · строки 198–201

```
200 Возвращает SchemaClass
```

<a id="sym-794519"></a>

## FWorldConditionQueryDefinition::IsValid

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionQuery.h, строка 204 · prototype

```
UE_API bool FWorldConditionQueryDefinition::IsValid() const
```

[Разбор связанной реализации](symbols-0795.md#sym-794417)

Комментарий исходника

```
@return true of the definition has conditions and has been initialized.
```

<a id="sym-794520"></a>

## FWorldConditionQueryDefinition::Initialize

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionQuery.h, строка 242 · prototype

```
UE_API bool FWorldConditionQueryDefinition::Initialize(const UObject * Outer,EInitializationMode InitializationMode=EInitializationMode::Default)
```

[Разбор связанной реализации](symbols-0795.md#sym-794421)

Комментарий исходника

```
Initialized the condition from editable data.
@param Outer Used in logging error messages, optional
@param InitializationMode Indicates how the method will handle an empty list of Editable conditions
@return true if initialization succeeded.
```

<a id="sym-794521"></a>

## FWorldConditionQueryDefinition::Serialize

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionQuery.h, строка 244 · prototype

```
UE_API bool FWorldConditionQueryDefinition::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0795.md#sym-794422)

<a id="sym-794522"></a>

## FWorldConditionQueryDefinition::ImportTextItem

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionQuery.h, строка 245 · prototype

```
UE_API bool FWorldConditionQueryDefinition::ImportTextItem(const TCHAR * & Buffer,int32 PortFlags,UObject * Parent,FOutputDevice * ErrorText,FArchive * InSerializingArchive=nullptr)
```

[Разбор связанной реализации](symbols-0795.md#sym-794423)

<a id="sym-794523"></a>

## FWorldConditionQueryDefinition::ExportTextItem

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionQuery.h, строка 246 · prototype

```
UE_API bool FWorldConditionQueryDefinition::ExportTextItem(FString & ValueStr,FWorldConditionQueryDefinition const & DefaultValue,class UObject * Parent,int32 PortFlags,class UObject * ExportRootScope) const
```

[Разбор связанной реализации](symbols-0795.md#sym-794424)

<a id="sym-794524"></a>

## FWorldConditionQueryDefinition::AddStructReferencedObjects

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionQuery.h, строка 247 · prototype

```
UE_API void FWorldConditionQueryDefinition::AddStructReferencedObjects(FReferenceCollector & Collector) const
```

[Разбор связанной реализации](symbols-0795.md#sym-794425)

<a id="sym-794525"></a>

## FWorldConditionQueryDefinition::Identical

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionQuery.h, строка 248 · prototype

```
UE_API bool FWorldConditionQueryDefinition::Identical(const FWorldConditionQueryDefinition * Other,uint32 PortFlags) const
```

[Разбор связанной реализации](symbols-0795.md#sym-794426)

<a id="sym-794526"></a>

## FWorldConditionQueryDefinition::Initialize

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionQuery.h, строка 252 · prototype

```
UE_API bool FWorldConditionQueryDefinition::Initialize(const UObject * Outer,const TSubclassOf<UWorldConditionSchema> InSchemaClass,const TConstArrayView<FWorldConditionEditable> InConditions)
```

[Разбор связанной реализации](symbols-0795.md#sym-794419)

Комментарий исходника

```
Initialized the condition with specific data.
```

<a id="sym-794527"></a>

## FWorldConditionQueryDefinition::AddCondition

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionQuery.h, строка 255 · function

```
void FWorldConditionQueryDefinition::AddCondition(const FWorldConditionEditable & NewCondition)
```

Передаёт управление EditableConditions.Add с аргументами NewCondition. Сам вызов записан как отдельная инструкция.

AST · строки 255–258

```
257 Вызывает EditableConditions.Add(NewCondition)
```

<a id="sym-794528"></a>

## FWorldConditionQueryDefinition::GetDescription

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionQuery.h, строка 262 · prototype

```
UE_API FText FWorldConditionQueryDefinition::GetDescription() const
```

[Разбор связанной реализации](symbols-0795.md#sym-794420)

Комментарий исходника

```
@returns description of the query expression.
```

<a id="sym-794529"></a>

## FWorldConditionQueryDefinition::GetSharedDefinition

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionQuery.h, строка 264 · function

```
FWorldConditionQuerySharedDefinition * FWorldConditionQueryDefinition::GetSharedDefinition() const
```

AST · строки 264–267

```
266 Возвращает SharedDefinition.GetPtr<FWorldConditionQuerySharedDefinition>()
```

<a id="sym-794530"></a>

## FWorldConditionQueryDefinition::GetSharedDefinitionStruct

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionQuery.h, строка 269 · function

```
FSharedStruct FWorldConditionQueryDefinition::GetSharedDefinitionStruct() const
```

AST · строки 269–272

```
271 Возвращает SharedDefinition
```

<a id="sym-794531"></a>

## FWorldConditionQueryDefinition::TryRetargetingPathToConditions

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionQuery.h, строка 274 · prototype

```
UE_API bool FWorldConditionQueryDefinition::TryRetargetingPathToConditions(FPropertyBindingPath & InOutPath)
```

[Разбор связанной реализации](symbols-0795.md#sym-794427)

<a id="sym-794532"></a>

## FWorldConditionItem::FWorldConditionItem

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionQuery.h, строка 319 · prototype

```
FWorldConditionItem::FWorldConditionItem()
```

Явное объявление · строки 319–319

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-794533"></a>

## FWorldConditionItem::FWorldConditionItem

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionQuery.h, строка 321 · function

```
FWorldConditionItem::FWorldConditionItem(const EWorldConditionOperator InOperator,const uint8 InNextExpressionDepth)
```

AST · строки 321–325

```
322 Инициализирует — : Operator(InOperator) , NextExpressionDepth(InNextExpressionDepth)
324 Пустое тело функции.
```

<a id="sym-794534"></a>

## FWorldConditionResultInvalidationHandle::FWorldConditionResultInvalidationHandle

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionQuery.h, строка 357 · prototype

```
FWorldConditionResultInvalidationHandle::FWorldConditionResultInvalidationHandle()
```

Явное объявление · строки 357–357

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-794535"></a>

## FWorldConditionResultInvalidationHandle::IsValid

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionQuery.h, строка 360 · function

```
bool FWorldConditionResultInvalidationHandle::IsValid() const
```

Возвращает результат WeakStateMemory.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 360–360

```
360 Возвращает WeakStateMemory.IsValid()
```

<a id="sym-794536"></a>

## FWorldConditionResultInvalidationHandle::Reset

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionQuery.h, строка 363 · function

```
void FWorldConditionResultInvalidationHandle::Reset()
```

AST · строки 363–367

```
365 Записывает в WeakStateMemory значение nullptr
366 Записывает в ItemOffset значение 0
```

<a id="sym-794537"></a>

## FWorldConditionResultInvalidationHandle::InvalidateResult

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionQuery.h, строка 372 · prototype

```
UE_API void FWorldConditionResultInvalidationHandle::InvalidateResult() const
```

[Разбор связанной реализации](symbols-0795.md#sym-794404)

Комментарий исходника

```
When called invalidates the result of the query and condition.
```

<a id="sym-794538"></a>

## FWorldConditionResultInvalidationHandle::FWorldConditionResultInvalidationHandle

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionQuery.h, строка 376 · function

```
FWorldConditionResultInvalidationHandle::FWorldConditionResultInvalidationHandle(const TWeakPtr<uint8> & InStateMemory,const int32 InItemOffset)
```

AST · строки 376–380

```
377 Инициализирует — : WeakStateMemory(InStateMemory) , ItemOffset(InItemOffset)
379 Пустое тело функции.
```

<a id="sym-794539"></a>

## FWorldConditionQueryState::FWorldConditionQueryState

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionQuery.h, строка 401 · function

```
FWorldConditionQueryState::FWorldConditionQueryState()
```

AST · строки 401–405

```
402 Инициализирует — : bIsInitialized(false) , bAreConditionsActivated(false)
404 Пустое тело функции.
```

<a id="sym-794540"></a>

## FWorldConditionQueryState::FWorldConditionQueryState

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionQuery.h, строка 407 · function

```
FWorldConditionQueryState::FWorldConditionQueryState(const FWorldConditionQueryState & Other)
```

AST · строки 407–411

```
408 Инициализирует — : FWorldConditionQueryState()
409 Пустое тело функции.
```

<a id="sym-794541"></a>

## FWorldConditionQueryState::FWorldConditionQueryState

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionQuery.h, строка 413 · function

```
FWorldConditionQueryState::FWorldConditionQueryState(FWorldConditionQueryState && Other)
```

AST · строки 413–421

```
414 Инициализирует — : NumConditions(Other.NumConditions) , bIsInitialized(Other.bIsInitialized) , bAreConditionsActivated(Other.bAreConditionsActivated) , Memory(MoveTemp(Other.Memory)) , SharedDefinition(MoveTemp(Other.SharedDefinition)) , Owner(MoveTemp(Other.Owner))
420 Пустое тело функции.
```

<a id="sym-794542"></a>

## FWorldConditionQueryState::operator =

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionQuery.h, строка 423 · function

```
FWorldConditionQueryState & FWorldConditionQueryState::operator =(FWorldConditionQueryState && Other)
```

Границы Ctags · строки 423–436

```
425 Если (this == &Other)
427   Возвращает *this
429 Записывает в NumConditions значение Other.NumConditions
430 Записывает в bIsInitialized значение Other.bIsInitialized
431 Записывает в bAreConditionsActivated значение Other.bAreConditionsActivated
432 Записывает в Memory значение MoveTemp(Other.Memory)
433 Записывает в SharedDefinition значение MoveTemp(Other.SharedDefinition)
434 Записывает в Owner значение MoveTemp(Other.Owner)
435 Возвращает *this
```

<a id="sym-794543"></a>

## FWorldConditionQueryState::~FWorldConditionQueryState

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionQuery.h, строка 438 · prototype

```
UE_API FWorldConditionQueryState::~FWorldConditionQueryState()
```

[Разбор связанной реализации](symbols-0795.md#sym-794405)

<a id="sym-794544"></a>

## FWorldConditionQueryState::operator =

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionQuery.h, строка 440 · function

```
FWorldConditionQueryState & FWorldConditionQueryState::operator =(const FWorldConditionQueryState & RHS)
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 440–444

```
443 Возвращает *this
```

<a id="sym-794545"></a>

## FWorldConditionQueryState::IsInitialized

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionQuery.h, строка 447 · function

```
bool FWorldConditionQueryState::IsInitialized() const
```

AST · строки 447–450

```
449 Возвращает bIsInitialized
```

<a id="sym-794546"></a>

## FWorldConditionQueryState::Initialize

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionQuery.h, строка 457 · prototype

```
UE_API void FWorldConditionQueryState::Initialize(const UObject & Owner,const FWorldConditionQueryDefinition & QueryDefinition)
```

[Разбор связанной реализации](symbols-0795.md#sym-794406)

Комментарий исходника

```
Initialized the state for a specific query definition.
@param Owner Owner of any objects created during Init().
@param QueryDefinition definition of the state to initialize.
```

<a id="sym-794547"></a>

## FWorldConditionQueryState::Free

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionQuery.h, строка 463 · prototype

```
UE_API void FWorldConditionQueryState::Free()
```

[Разбор связанной реализации](symbols-0795.md#sym-794409)

Комментарий исходника

```
Frees the allocated data and objects. The definition must be the same as used in init
as it is used to traverse the structure in memory.
```

<a id="sym-794548"></a>

## FWorldConditionQueryState::AreConditionsActivated

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionQuery.h, строка 466 · function

```
bool FWorldConditionQueryState::AreConditionsActivated() const
```

AST · строки 466–469

```
468 Возвращает bAreConditionsActivated
```

<a id="sym-794549"></a>

## FWorldConditionQueryState::SetConditionsActivated

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionQuery.h, строка 472 · function

```
void FWorldConditionQueryState::SetConditionsActivated(const bool bConditionsActivated)
```

Выполняет присваивание bAreConditionsActivated из bConditionsActivated. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 472–475

```
474 Записывает в bAreConditionsActivated значение bConditionsActivated
```

<a id="sym-794550"></a>

## FWorldConditionQueryState::GetCachedResult

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionQuery.h, строка 478 · function

```
EWorldConditionResultValue FWorldConditionQueryState::GetCachedResult() const
```

AST · строки 478–483

```
480 Вызывает check(bIsInitialized)
482 Возвращает Memory.IsValid() ? *reinterpret_cast<EWorldConditionResultValue*>(Memory.Get() + CachedResultOffset) : EWorldConditionResultValue::IsTrue
```

<a id="sym-794551"></a>

## FWorldConditionQueryState::GetItem

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionQuery.h, строка 486 · function

```
FWorldConditionItem & FWorldConditionQueryState::GetItem(const int32 Index) const
```

Границы Ctags · строки 486–491

```
488 Вызывает check(bIsInitialized)
489 Вызывает check(Memory.IsValid() && Index >= 0 && Index < static_cast<int32>(NumConditions))
490 Возвращает *reinterpret_cast<FWorldConditionItem*>(Memory.Get() + ItemsOffset + Index * sizeof(FWorldConditionItem))
```

<a id="sym-794552"></a>

## FWorldConditionQueryState::GetStateObject

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionQuery.h, строка 494 · function

```
UObject * FWorldConditionQueryState::GetStateObject(const FWorldConditionBase & Condition) const
```

AST · строки 494–502

```
496 Вызывает check(bIsInitialized)
497 Вызывает check(Condition.GetStateDataOffset() > 0)
498 Вызывает check(Condition.IsStateObject())
499 Вызывает check(Memory.IsValid())
500 Объявляет — const FWorldConditionStateObject& StateObject = *reinterpret_cast<FWorldConditionStateObject*>(Memory.Get() + Condition.GetStateDataOffset());
501 Возвращает StateObject.Object
```

<a id="sym-794553"></a>

## FWorldConditionQueryState::GetStateStruct

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionQuery.h, строка 505 · function

```
FStructView FWorldConditionQueryState::GetStateStruct(const FWorldConditionBase & Condition) const
```

AST · строки 505–514

```
507 Вызывает check(bIsInitialized)
508 Вызывает check(Condition.GetStateDataOffset() > 0)
509 Вызывает check (!Condition.IsStateObject())
510 Объявляет — const UScriptStruct* ScriptStruct = Cast<UScriptStruct>(Condition.GetRuntimeStateType()->Get());
511 Вызывает check(ScriptStruct)
512 Вызывает check(Memory.IsValid())
513 Возвращает FStructView(Cast<UScriptStruct>(Condition.GetRuntimeStateType()->Get()), Memory.Get() + Condition.GetStateDataOffset())
```

<a id="sym-794554"></a>

## FWorldConditionQueryState::GetNumConditions

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionQuery.h, строка 517 · function

```
int32 FWorldConditionQueryState::GetNumConditions() const
```

AST · строки 517–517

```
517 Возвращает NumConditions
```

<a id="sym-794555"></a>

## FWorldConditionQueryState::AddStructReferencedObjects

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionQuery.h, строка 520 · prototype

```
UE_API void FWorldConditionQueryState::AddStructReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0795.md#sym-794410)

Комментарий исходника

```
Adds referenced objects to the collector.
```

<a id="sym-794556"></a>

## FWorldConditionQueryState::GetInvalidationHandle

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionQuery.h, строка 528 · prototype

```
UE_API FWorldConditionResultInvalidationHandle FWorldConditionQueryState::GetInvalidationHandle(const FWorldConditionBase & Condition) const
```

[Разбор связанной реализации](symbols-0795.md#sym-794411)

Комментарий исходника

```
Returns handle that can be used to invalidate specific condition and recalculate the condition.
The handle can be acquired via FWorldConditionContext or FWorldConditionQueryState
and is guaranteed to be valid while the query is active.
@return Invalidation handle.
```

<a id="sym-794557"></a>

## FWorldConditionQueryState::GetOwner

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionQuery.h, строка 531 · function

```
const UObject * FWorldConditionQueryState::GetOwner() const
```

AST · строки 531–531

```
531 Возвращает Owner
```

<a id="sym-794558"></a>

## FWorldConditionQueryState::GetSharedDefinition

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionQuery.h, строка 534 · function

```
const FWorldConditionQuerySharedDefinition * FWorldConditionQueryState::GetSharedDefinition() const
```

AST · строки 534–537

```
536 Возвращает SharedDefinition.GetPtr<FWorldConditionQuerySharedDefinition>()
```

<a id="sym-794559"></a>

## FWorldConditionQueryState::SetCachedResult

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionQuery.h, строка 540 · function

```
void FWorldConditionQueryState::SetCachedResult(const EWorldConditionResultValue InResult) const
```

AST · строки 540–548

```
542 Вызывает check(bIsInitialized)
543 Если (Memory.IsValid())
545   Объявляет — EWorldConditionResultValue& CachedResult = *reinterpret_cast<EWorldConditionResultValue*>(Memory.Get() + CachedResultOffset);
546   Записывает в CachedResult значение InResult
```

<a id="sym-794560"></a>

## FWorldConditionQueryState::InitializeInternal

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionQuery.h, строка 558 · prototype

```
UE_API void FWorldConditionQueryState::InitializeInternal(const UObject * InOwner,const FSharedStruct InSharedDefinition)
```

[Разбор связанной реализации](symbols-0795.md#sym-794407)

<a id="sym-794561"></a>

## FWorldConditionQuery::IsActive

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionQuery.h, строка 589 · prototype

```
UE_API bool FWorldConditionQuery::IsActive() const
```

[Разбор связанной реализации](symbols-0795.md#sym-794432)

Комментарий исходника

```
@return True if the query is activated.
```

<a id="sym-794562"></a>

## FWorldConditionQuery::Activate

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionQuery.h, строка 597 · prototype

```
UE_API bool FWorldConditionQuery::Activate(const UObject & Owner,const FWorldConditionContextData & ContextData) const
```

[Разбор связанной реализации](symbols-0795.md#sym-794429)

Комментарий исходника

```
Activates the world conditions in the query.
@param Owner Owner of any objects created during Activate().
@param ContextData ContextData that matches the schema of the query.
@return true of the activation succeeded, or false if failed. Failed queries will return false when IsTrue() is called.
```

<a id="sym-794563"></a>

## FWorldConditionQuery::IsTrue

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionQuery.h, строка 605 · prototype

```
UE_API bool FWorldConditionQuery::IsTrue(const FWorldConditionContextData & ContextData) const
```

[Разбор связанной реализации](symbols-0795.md#sym-794430)

Комментарий исходника

```
Returns the result of the query. Cached state is returned if it is available,
if update is needed or the query has dynamic context data, IsTrue() is called on the necessary conditions.
@param ContextData ContextData that matches the schema of the query.
@return the value of the query condition expression.
```

<a id="sym-794564"></a>

## FWorldConditionQuery::Deactivate

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionQuery.h, строка 611 · prototype

```
UE_API void FWorldConditionQuery::Deactivate(const FWorldConditionContextData & ContextData) const
```

[Разбор связанной реализации](symbols-0795.md#sym-794431)

Комментарий исходника

```
Deactivates the world conditions in the query.
@param ContextData ContextData that matches the schema of the query.
```

<a id="sym-794565"></a>

## FWorldConditionQuery::DebugInitialize

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionQuery.h, строка 618 · prototype

```
UE_API bool FWorldConditionQuery::DebugInitialize(const UObject * Outer,const TSubclassOf<UWorldConditionSchema> InSchemaClass,const TConstArrayView<FWorldConditionEditable> InConditions)
```

[Разбор связанной реализации](symbols-0795.md#sym-794428)

Комментарий исходника

```
Initializes a query from array of conditions for testing.
@return true of the query was created and initialized.
```

<a id="sym-794566"></a>

## UWorldConditionSchema::IsStructAllowed

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionSchema.h, строка 51 · function

```
bool UWorldConditionSchema::IsStructAllowed(const UScriptStruct * InScriptStruct) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 51–51

```
51 Возвращает false
```

<a id="sym-794567"></a>

## UWorldConditionSchema::GetContextDataDescs

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionSchema.h, строка 54 · prototype

```
UE_API TConstArrayView<FWorldConditionContextDataDesc> UWorldConditionSchema::GetContextDataDescs() const
```

[Разбор связанной реализации](symbols-0795.md#sym-794433)

Комментарий исходника

```
@return All condition descriptors.
```

<a id="sym-794568"></a>

## UWorldConditionSchema::GetContextDataDescByName

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionSchema.h, строка 57 · prototype

```
UE_API const FWorldConditionContextDataDesc * UWorldConditionSchema::GetContextDataDescByName(const FName DataName,const TArray<const UStruct * > & Structs) const
```

[Разбор связанной реализации](symbols-0795.md#sym-794441)

Комментарий исходника

```
@return Context data descriptor of specific name and types.
```

<a id="sym-794569"></a>

## UWorldConditionSchema::GetContextDataDescByRef

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionSchema.h, строка 60 · prototype

```
UE_API const FWorldConditionContextDataDesc * UWorldConditionSchema::GetContextDataDescByRef(const FWorldConditionContextDataRef & Ref) const
```

[Разбор связанной реализации](symbols-0795.md#sym-794434)

Комментарий исходника

```
@return Context data descriptor of specific name and type.
```

<a id="sym-794570"></a>

## UWorldConditionSchema::GetContextDataDescByIndex

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionSchema.h, строка 63 · prototype

```
UE_API const FWorldConditionContextDataDesc & UWorldConditionSchema::GetContextDataDescByIndex(const int32 Index) const
```

[Разбор связанной реализации](symbols-0795.md#sym-794435)

Комментарий исходника

```
@return Context data descriptor of specified index.
```

<a id="sym-794571"></a>

## UWorldConditionSchema::GetContextDataTypeByRef

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionSchema.h, строка 66 · prototype

```
UE_API EWorldConditionContextDataType UWorldConditionSchema::GetContextDataTypeByRef(const FWorldConditionContextDataRef & Ref) const
```

[Разбор связанной реализации](symbols-0795.md#sym-794436)

Комментарий исходника

```
@return Context data type based on reference.
```

<a id="sym-794572"></a>

## UWorldConditionSchema::GetContextDataTypeByIndex

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionSchema.h, строка 69 · prototype

```
UE_API EWorldConditionContextDataType UWorldConditionSchema::GetContextDataTypeByIndex(const int32 Index) const
```

[Разбор связанной реализации](symbols-0795.md#sym-794437)

Комментарий исходника

```
@return Context data type based on index.
```

<a id="sym-794573"></a>

## UWorldConditionSchema::GetContextDataRefByName

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionSchema.h, строка 72 · prototype

```
UE_API FWorldConditionContextDataRef UWorldConditionSchema::GetContextDataRefByName(const FName DataName,const UStruct * Struct) const
```

[Разбор связанной реализации](symbols-0795.md#sym-794438)

Комментарий исходника

```
@return Context data reference of specific name and type.
```

<a id="sym-794574"></a>

## UWorldConditionSchema::GetContextDataIndexByName

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionSchema.h, строка 75 · prototype

```
UE_API int32 UWorldConditionSchema::GetContextDataIndexByName(const FName DataName,const UStruct * Struct) const
```

[Разбор связанной реализации](symbols-0795.md#sym-794439)

Комментарий исходника

```
@return Context data index by name.
```

<a id="sym-794575"></a>

## UWorldConditionSchema::ResolveContextDataRef

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionSchema.h, строка 84 · function

```
TEnableIf<TIsDerivedFrom<Head,UObject>::IsDerived,bool>::Type UWorldConditionSchema::ResolveContextDataRef(FWorldConditionContextDataRef & Ref) const
```

AST · строки 84–94

```
86 Объявляет — const int32 Index = GetContextDataIndexByName(Ref.Name, Head::StaticClass());
87 Если (Index == INDEX_NONE)
89   Возвращает ResolveContextDataRef<NextHead, Tail...>(Ref)
92 Записывает в Ref.Index значение IntCastChecked<uint8>(Index)
93 Возвращает true
```

<a id="sym-794576"></a>

## UWorldConditionSchema::ResolveContextDataRef

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionSchema.h, строка 103 · function

```
TEnableIf<TIsDerivedFrom<Head,UObject>::IsDerived,bool>::Type UWorldConditionSchema::ResolveContextDataRef(FWorldConditionContextDataRef & Ref) const
```

AST · строки 103–114

```
105 Объявляет — const int32 Index = GetContextDataIndexByName(Ref.Name, Head::StaticClass());
106 Если (Index == INDEX_NONE)
108   Записывает в Ref.Index значение FWorldConditionContextDataRef::InvalidIndex
109   Возвращает false
112 Записывает в Ref.Index значение IntCastChecked<uint8>(Index)
113 Возвращает true
```

<a id="sym-794577"></a>

## UWorldConditionSchema::ResolveContextDataRef

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionSchema.h, строка 123 · function

```
TEnableIf<!TIsDerivedFrom<Head,UObject>::IsDerived,bool>::Type UWorldConditionSchema::ResolveContextDataRef(FWorldConditionContextDataRef & Ref) const
```

AST · строки 123–132

```
125 Объявляет — const int32 Index = GetContextDataIndexByName(Ref.Name, TBaseStructure<Head>::Get());
126 Если (Index == INDEX_NONE)
128   Возвращает ResolveContextDataRef<NextHead, Tail...>(Ref)
130 Записывает в Ref.Index значение IntCastChecked<uint8>(Index)
131 Возвращает true
```

<a id="sym-794578"></a>

## UWorldConditionSchema::ResolveContextDataRef

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionSchema.h, строка 141 · function

```
TEnableIf<!TIsDerivedFrom<Head,UObject>::IsDerived,bool>::Type UWorldConditionSchema::ResolveContextDataRef(FWorldConditionContextDataRef & Ref) const
```

AST · строки 141–151

```
143 Объявляет — const int32 Index = GetContextDataIndexByName(Ref.Name, TBaseStructure<Head>::Get());
144 Если (Index == INDEX_NONE)
146   Записывает в Ref.Index значение FWorldConditionContextDataRef::InvalidIndex
147   Возвращает false
149 Записывает в Ref.Index значение IntCastChecked<uint8>(Index)
150 Возвращает true
```

<a id="sym-794579"></a>

## UWorldConditionSchema::AddContextDataDesc

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionSchema.h, строка 156 · prototype

```
UE_API FWorldConditionContextDataRef UWorldConditionSchema::AddContextDataDesc(const FName InName,const UStruct * InStruct,const EWorldConditionContextDataType InType)
```

[Разбор связанной реализации](symbols-0795.md#sym-794444)

Комментарий исходника

```
Adds a context data descriptor and returns reference to it.
```

<a id="sym-794580"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionTypes.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogWorldCondition,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-794581"></a>

## FWorldConditionResult::FWorldConditionResult

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionTypes.h, строка 31 · prototype

```
FWorldConditionResult::FWorldConditionResult()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-794582"></a>

## FWorldConditionResult::FWorldConditionResult

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionTypes.h, строка 32 · function

```
FWorldConditionResult::FWorldConditionResult(const EWorldConditionResultValue Result,const bool bCanResultBeCached)
```

AST · строки 32–36

```
33 Инициализирует — : Value(Result) , bCanBeCached(bCanResultBeCached)
35 Пустое тело функции.
```

<a id="sym-794583"></a>

## UE::WorldCondition::MergeResults

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionTypes.h, строка 65 · function

```
EWorldConditionResultValue UE::WorldCondition::MergeResults(const EWorldConditionOperator Operator,const EWorldConditionResultValue InLeft,const EWorldConditionResultValue InRight)
```

AST · строки 65–73

```
67 Объявляет — const uint8 Left = (uint8)InLeft & 1;
68 Объявляет — const uint8 Right = (uint8)InRight & 1;
69 Объявляет — const uint8 ResultAnd = Left & Right;
70 Объявляет — const uint8 ResultOr = Left | Right;
71 Объявляет — const uint8 Result = (Operator == EWorldConditionOperator::And) ? ResultAnd : ResultOr;
72 Возвращает (Operator == EWorldConditionOperator::Copy) ? InRight : (EWorldConditionResultValue)Result
```

<a id="sym-794584"></a>

## UE::WorldCondition::Invert

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionTypes.h, строка 76 · function

```
EWorldConditionResultValue UE::WorldCondition::Invert(const EWorldConditionResultValue InResult,const bool bInvert)
```

AST · строки 76–83

```
78 Если (InResult == EWorldConditionResultValue::Invalid)
80   Возвращает EWorldConditionResultValue::Invalid
82 Возвращает ((InResult == EWorldConditionResultValue::IsTrue) ^ bInvert) ? EWorldConditionResultValue::IsTrue : EWorldConditionResultValue::IsFalse
```

<a id="sym-794585"></a>

## UE::WorldCondition::FromOptional

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionTypes.h, строка 85 · function

```
EWorldConditionResultValue UE::WorldCondition::FromOptional(const TOptional<bool> & InOptionalBool)
```

AST · строки 85–92

```
87 Если (!InOptionalBool.IsSet())
89   Возвращает EWorldConditionResultValue::Invalid
91 Возвращает InOptionalBool.GetValue() ? EWorldConditionResultValue::IsTrue : EWorldConditionResultValue::IsFalse
```

<a id="sym-794586"></a>

## FWorldConditionContextDataDesc::FWorldConditionContextDataDesc

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionTypes.h, строка 118 · prototype

```
FWorldConditionContextDataDesc::FWorldConditionContextDataDesc()
```

Явное объявление · строки 118–118

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-794587"></a>

## FWorldConditionContextDataDesc::FWorldConditionContextDataDesc

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionTypes.h, строка 119 · function

```
FWorldConditionContextDataDesc::FWorldConditionContextDataDesc(const FName InName,const UStruct * InStruct,const EWorldConditionContextDataType InType)
```

AST · строки 119–124

```
120 Инициализирует — : Struct(InStruct) , Name(InName) , Type(InType)
123 Пустое тело функции.
```

<a id="sym-794588"></a>

## FWorldConditionContextDataDesc::MatchesType

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionTypes.h, строка 126 · function

```
bool FWorldConditionContextDataDesc::MatchesType(const UStruct * TypeToMatch) const
```

AST · строки 126–144

```
128 Если (!Struct)
130   Возвращает false
133 Если (Struct->IsChildOf(TypeToMatch))
135   Возвращает true
138 Если (const UClass* DescClass = Cast<UClass>(Struct))
140   Возвращает DescClass->ImplementsInterface(Cast<UClass>(TypeToMatch))
143 Возвращает false
```

<a id="sym-794589"></a>

## FWorldConditionContextDataRef::FWorldConditionContextDataRef

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionTypes.h, строка 172 · prototype

```
FWorldConditionContextDataRef::FWorldConditionContextDataRef()
```

Явное объявление · строки 172–172

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-794590"></a>

## FWorldConditionContextDataRef::FWorldConditionContextDataRef

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionTypes.h, строка 174 · function

```
FWorldConditionContextDataRef::FWorldConditionContextDataRef(const FName InName,const uint8 InIndex=InvalidIndex)
```

AST · строки 174–178

```
175 Инициализирует — : Name(InName) , Index(InIndex)
177 Пустое тело функции.
```

<a id="sym-794591"></a>

## FWorldConditionContextDataRef::IsValid

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionTypes.h, строка 181 · function

```
bool FWorldConditionContextDataRef::IsValid() const
```

Результат определяет оператор != для левого операнда Index и правого операнда InvalidIndex.

AST · строки 181–181

```
181 Возвращает Index != InvalidIndex
```

<a id="sym-794592"></a>

## FWorldConditionContextDataRef::GetIndex

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionTypes.h, строка 184 · function

```
uint8 FWorldConditionContextDataRef::GetIndex() const
```

AST · строки 184–184

```
184 Возвращает Index
```

<a id="sym-794593"></a>

## FWorldConditionContextDataRef::GetName

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionTypes.h, строка 187 · function

```
FName FWorldConditionContextDataRef::GetName() const
```

AST · строки 187–187

```
187 Возвращает Name
```

<a id="sym-794594"></a>

## FWorldConditionDataView::FWorldConditionDataView

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionTypes.h, строка 205 · prototype

```
FWorldConditionDataView::FWorldConditionDataView()
```

Явное объявление · строки 205–205

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-794595"></a>

## FWorldConditionDataView::FWorldConditionDataView

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionTypes.h, строка 207 · function

```
FWorldConditionDataView::FWorldConditionDataView(const EWorldConditionContextDataType InType)
```

AST · строки 207–210

```
208 Инициализирует — : Type(InType)
209 Пустое тело функции.
```

<a id="sym-794596"></a>

## FWorldConditionDataView::FWorldConditionDataView

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionTypes.h, строка 213 · function

```
FWorldConditionDataView::FWorldConditionDataView(const UScriptStruct * InScriptStruct,const uint8 * InMemory,const EWorldConditionContextDataType InType)
```

AST · строки 213–220

```
214 Инициализирует — : Struct(InScriptStruct) , Memory(InMemory) , Type(InType)
219 Вызывает check(!Memory || (Memory && Struct))
```

<a id="sym-794597"></a>

## FWorldConditionDataView::FWorldConditionDataView

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionTypes.h, строка 223 · function

```
FWorldConditionDataView::FWorldConditionDataView(const UObject * Object,const EWorldConditionContextDataType InType)
```

AST · строки 223–230

```
224 Инициализирует — : Struct(Object ? Object->GetClass() : nullptr) , Memory(reinterpret_cast<const uint8*>(Object)) , Type(InType)
229 Вызывает check(!Memory || (Memory && Struct))
```

<a id="sym-794598"></a>

## FWorldConditionDataView::FWorldConditionDataView

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionTypes.h, строка 233 · function

```
FWorldConditionDataView::FWorldConditionDataView(FConstStructView StructView,const EWorldConditionContextDataType InType)
```

AST · строки 233–240

```
234 Инициализирует — : Struct(StructView.GetScriptStruct()) , Memory(StructView.GetMemory()) , Type(InType)
239 Вызывает check(!Memory || (Memory && Struct))
```

<a id="sym-794599"></a>

## FWorldConditionDataView::IsValid

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionTypes.h, строка 243 · function

```
bool FWorldConditionDataView::IsValid() const
```

AST · строки 243–246

```
245 Возвращает Memory != nullptr && Struct != nullptr
```

<a id="sym-794600"></a>

## FWorldConditionDataView::GetPtr

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionTypes.h, строка 250 · function

```
TEnableIf<TIsDerivedFrom<T,UObject>::IsDerived,T * >::Type FWorldConditionDataView::GetPtr() const
```

AST · строки 250–256

```
253 Вызывает check(!Memory || (Memory && Struct))
254 Вызывает check(!Struct || Struct->IsChildOf(T::StaticClass()))
255 Возвращает ((T*)Memory)
```

<a id="sym-794601"></a>

## FWorldConditionDataView::GetPtr

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionTypes.h, строка 260 · function

```
TEnableIf<!TIsDerivedFrom<T,UObject>::IsDerived,T * >::Type FWorldConditionDataView::GetPtr() const
```

AST · строки 260–266

```
263 Вызывает check(!Memory || (Memory && Struct))
264 Вызывает check(!Struct || Struct->IsChildOf(TBaseStructure<T>::Get()))
265 Возвращает ((T*)Memory)
```

<a id="sym-794602"></a>

## FWorldConditionDataView::TryGetPtr

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionTypes.h, строка 270 · function

```
TEnableIf<TIsDerivedFrom<T,UObject>::IsDerived,T * >::Type FWorldConditionDataView::TryGetPtr() const
```

AST · строки 270–280

```
273 Вызывает check(!Memory || (Memory && Struct))
274 Если (Struct && Struct->IsChildOf(T::StaticClass()))
276   Возвращает ((T*)Memory)
279 Возвращает nullptr
```

<a id="sym-794603"></a>

## FWorldConditionDataView::TryGetPtr

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionTypes.h, строка 284 · function

```
TEnableIf<!TIsDerivedFrom<T,UObject>::IsDerived,T * >::Type FWorldConditionDataView::TryGetPtr() const
```

AST · строки 284–294

```
287 Вызывает check(!Memory || (Memory && Struct))
288 Если (Struct && Struct->IsChildOf(TBaseStructure<T>::Get()))
290   Возвращает ((T*)Memory)
293 Возвращает nullptr
```

<a id="sym-794604"></a>

## FWorldConditionDataView::GetStruct

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionTypes.h, строка 297 · function

```
const UStruct * FWorldConditionDataView::GetStruct() const
```

AST · строки 297–297

```
297 Возвращает Struct
```

<a id="sym-794605"></a>

## FWorldConditionDataView::GetMemory

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionTypes.h, строка 300 · function

```
const uint8 * FWorldConditionDataView::GetMemory() const
```

AST · строки 300–300

```
300 Возвращает Memory
```

<a id="sym-794606"></a>

## FWorldConditionDataView::GetType

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionTypes.h, строка 303 · function

```
EWorldConditionContextDataType FWorldConditionDataView::GetType() const
```

AST · строки 303–303

```
303 Возвращает Type
```

<a id="sym-794607"></a>

## IWorldConditionsModule::Get

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionsModule.h, строка 21 · function

```
IWorldConditionsModule & IWorldConditionsModule::Get()
```

Границы Ctags · строки 21–24

```
23 Возвращает FModuleManager::LoadModuleChecked<IWorldConditionsModule>("WorldConditions")
```

<a id="sym-794608"></a>

## IWorldConditionsModule::IsAvailable

Plugins/Runtime/WorldConditions/Source/WorldConditions/Public/WorldConditionsModule.h, строка 31 · function

```
bool IWorldConditionsModule::IsAvailable()
```

AST · строки 31–34

```
33 Возвращает FModuleManager::Get().IsModuleLoaded("WorldConditions")
```

<a id="sym-794609"></a>

## FWorldConditionContextDataRefDetails::MakeInstance

Plugins/Runtime/WorldConditions/Source/WorldConditionsEditor/Private/Customizations/WorldConditionContextDataRefDetails.cpp, строка 15 · function

```
TSharedRef<IPropertyTypeCustomization> FWorldConditionContextDataRefDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FWorldConditionContextDataRefDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает MakeShareable(new FWorldConditionContextDataRefDetails)
```

<a id="sym-794610"></a>

## FWorldConditionContextDataRefDetails::CustomizeHeader

Plugins/Runtime/WorldConditions/Source/WorldConditionsEditor/Private/Customizations/WorldConditionContextDataRefDetails.cpp, строка 20 · function

```
void FWorldConditionContextDataRefDetails::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 20–45

```
22 Записывает в StructProperty значение StructPropertyHandle
23 Записывает в PropUtils значение StructCustomizationUtils.GetPropertyUtilities().Get()
25 Вызывает CacheContextData()
27 Операция — HeaderRow .NameContent() [ StructPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .VAlign(VAlign_Center) [ SNew(SComboButton) .OnGetMenuContent(this, &FWorldConditionContextDataRefDetails::OnGetContent) .ContentPadding(FMargin(6.f, 0.f)) .ButtonContent() [ SNew(STextBlock) .Text(this, &FWorldConditionContextDataRefDetails::GetCurrentDesc) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ]
```

<a id="sym-794611"></a>

## FWorldConditionContextDataRefDetails::CustomizeChildren

Plugins/Runtime/WorldConditions/Source/WorldConditionsEditor/Private/Customizations/WorldConditionContextDataRefDetails.cpp, строка 47 · function

```
void FWorldConditionContextDataRefDetails::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 47–49

```
48 Пустое тело функции.
```

<a id="sym-794612"></a>

## FWorldConditionContextDataRefDetails::CacheContextData

Plugins/Runtime/WorldConditions/Source/WorldConditionsEditor/Private/Customizations/WorldConditionContextDataRefDetails.cpp, строка 51 · function

```
void FWorldConditionContextDataRefDetails::CacheContextData()
```

AST с фрагментами · строки 51–143

```
54 Объявляет — static const FName BaseStructMetaName(TEXT("BaseStruct"));
55 Объявляет — static const FName BaseClassMetaName(TEXT("BaseClass"));
57 Объявляет — const FString BaseStructsName = StructProperty->GetMetaData(BaseStructMetaName);
58 Объявляет — const FString BaseClassesName = StructProperty->GetMetaData(BaseClassMetaName);
60 Объявляет — TArray<FString> ParsedStructsNames;
61 Объявляет — TArray<FString> ParsedClassesNames;
63 Если (!BaseStructsName.IsEmpty())
65   Вызывает BaseStructsName.ParseIntoArray(ParsedStructsNames, TEXT(","), true)
68 Если (!BaseClassesName.IsEmpty())
70   Вызывает BaseClassesName.ParseIntoArray(ParsedClassesNames, TEXT(","), true)
73 Перебор — for (FString& StructNameString : ParsedStructsNames)
75   Вызывает StructNameString.TrimStartAndEndInline()
76   Если (UStruct* StructType = UClass::TryFindTypeSlow<UScriptStruct>(StructNameString))
78     Вызывает BaseStructs.Emplace(StructType)
82 Перебор — for (FString& ClassNameString : ParsedClassesNames)
84   Вызывает ClassNameString.TrimStartAndEndInline()
85   Если (UStruct* StructType = UClass::TryFindTypeSlow<UClass>(ClassNameString))
87     Вызывает BaseStructs.Emplace(StructType)
91 Если (BaseStructs.IsEmpty())
93   Вызывает check(StructProperty.IsValid() && StructProperty->IsValidHandle())
94   Вызывает UE_LOGF(LogWorldCondition, Error, "%ls: Could not find BaseStructs '%ls' nor BaseClasses '%ls' based on the property metadata, expecting full struct name separated by commas if multiple.", *FString(StructProperty->GetPropertyPath()), *BaseStructsName, *BaseClassesName)
99 Записывает в Schema значение nullptr
101 Объявляет — TSharedPtr<IPropertyHandle> CurrentProperty = StructProperty;
102 Цикл с условием — while (CurrentProperty.IsValid() && !Schema)
104   Объявляет — const FProperty* Property = CurrentProperty->GetProperty();
105   Если (const FStructProperty* CurrentStructProperty = CastField<FStructProperty>(Property))
107     Если (CurrentStructProperty->Struct == TBaseStructure<FWorldConditionQueryDefinition>::Get())
110       Объявляет — TArray<void*> RawNodeData;
111       Вызывает CurrentProperty->AccessRawData(RawNodeData)
112       Перебор — for (void* Data : RawNodeData)
114         Если (const FWorldConditionQueryDefinition* QueryDefinition = static_cast<FWorldConditionQueryDefinition*>(Data))
116           Записывает в Schema значение QueryDefinition->GetSchemaClass().GetDefaultObject()
117           Если (Schema)
119             Выходит из ближайшего цикла или switch — break;
126   Записывает в CurrentProperty значение CurrentProperty->GetParentHandle()
129 Если (Schema && !BaseStructs.IsEmpty())
131   Вызывает CachedContextData.Reset()
132   Перебор — for (const FWorldConditionContextDataDesc& Desc : Schema->GetContextDataDescs())
134     Перебор — for (const UStruct* BaseStruct : BaseStructs)
136       Если (Desc.MatchesType(BaseStruct))
138         Вызывает CachedContextData.AddUnique(Desc.Name)
```

<a id="sym-794613"></a>

## FWorldConditionContextDataRefDetails::OnGetContent

Plugins/Runtime/WorldConditions/Source/WorldConditionsEditor/Private/Customizations/WorldConditionContextDataRefDetails.cpp, строка 145 · function

```
TSharedRef<SWidget> FWorldConditionContextDataRefDetails::OnGetContent() const
```

AST · строки 145–164

```
147 Объявляет — FMenuBuilder MenuBuilder(true, NULL);
149 Объявляет — FUIAction ClearItemAction(FExecuteAction::CreateSP(const_cast<FWorldConditionContextDataRefDetails*>(this), &FWorldConditionContextDataRefDetails::OnSetContextData, FName()));
150 Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("None", "None"), FText::GetEmpty(), FSlateIcon(), ClearItemAction)
152 Если (CachedContextData.Num() > 0)
154   Вызывает MenuBuilder.AddSeparator()
157 Перебор — for (const FName& ContextDataName : CachedContextData)
159   Объявляет — FUIAction ItemAction(FExecuteAction::CreateSP(const_cast<FWorldConditionContextDataRefDetails*>(this), &FWorldConditionContextDataRefDetails::OnSetContextData, ContextDataName));
160   Вызывает MenuBuilder.AddMenuEntry(FText::FromName(ContextDataName), FText::GetEmpty(), FSlateIcon(), ItemAction)
163 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-794614"></a>

## FWorldConditionContextDataRefDetails::GetCurrentDesc

Plugins/Runtime/WorldConditions/Source/WorldConditionsEditor/Private/Customizations/WorldConditionContextDataRefDetails.cpp, строка 166 · function

```
FText FWorldConditionContextDataRefDetails::GetCurrentDesc() const
```

AST · строки 166–183

```
168 Если (!Schema)
170   Возвращает FText::GetEmpty()
173 Если (const FWorldConditionContextDataRef* DataRef = GetCommonContextDataRef())
175   Если (const FWorldConditionContextDataDesc* Desc = Schema->GetContextDataDescByName(DataRef->Name, BaseStructs))
177     Возвращает FText::FromName(Desc->Name)
179   Возвращает LOCTEXT("None", "None")
182 Возвращает LOCTEXT("MultipleSelected", "Multiple Selected")
```

<a id="sym-794615"></a>

## FWorldConditionContextDataRefDetails::GetCommonContextDataRef

Plugins/Runtime/WorldConditions/Source/WorldConditionsEditor/Private/Customizations/WorldConditionContextDataRefDetails.cpp, строка 185 · function

```
FWorldConditionContextDataRef * FWorldConditionContextDataRefDetails::GetCommonContextDataRef() const
```

AST · строки 185–204

```
187 Вызывает check(StructProperty)
189 Объявляет — FWorldConditionContextDataRef* Result = nullptr;
191 Объявляет — TArray<void*> RawNodeData;
192 Вызывает StructProperty->AccessRawData(RawNodeData)
194 Перебор — for (void* Data : RawNodeData)
196   Если (Data)
198     Записывает в Result значение static_cast<FWorldConditionContextDataRef*>(Data)
199     Выходит из ближайшего цикла или switch — break;
203 Возвращает Result
```

<a id="sym-794616"></a>

## FWorldConditionContextDataRefDetails::OnSetContextData

Plugins/Runtime/WorldConditions/Source/WorldConditionsEditor/Private/Customizations/WorldConditionContextDataRefDetails.cpp, строка 206 · function

```
void FWorldConditionContextDataRefDetails::OnSetContextData(const FName ContextDataName) const
```

AST · строки 206–230

```
208 Вызывает check(StructProperty)
210 Объявляет — TArray<void*> RawNodeData;
211 Вызывает StructProperty->AccessRawData(RawNodeData)
213 Вызывает GEditor->BeginTransaction(LOCTEXT("SelectReference", "Select Reference"))
215 Вызывает StructProperty->NotifyPreChange()
217 Перебор — for (void* Data : RawNodeData)
219   Если (FWorldConditionContextDataRef* DataRef = static_cast<FWorldConditionContextDataRef*>(Data))
221     Записывает в DataRef->Name значение ContextDataName
222     Записывает в DataRef->Index значение FWorldConditionContextDataRef::InvalidIndex
226 Вызывает StructProperty->NotifyPostChange(EPropertyChangeType::ValueSet)
227 Вызывает StructProperty->NotifyFinishedChangingProperties()
229 Вызывает GEditor->EndTransaction()
```

<a id="sym-794617"></a>

## FWorldConditionContextDataRefDetails::MakeInstance

Plugins/Runtime/WorldConditions/Source/WorldConditionsEditor/Private/Customizations/WorldConditionContextDataRefDetails.h, строка 21 · prototype

```
TSharedRef<IPropertyTypeCustomization> FWorldConditionContextDataRefDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0795.md#sym-794609)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-794618"></a>

## FWorldConditionContextDataRefDetails::CustomizeHeader

Plugins/Runtime/WorldConditions/Source/WorldConditionsEditor/Private/Customizations/WorldConditionContextDataRefDetails.h, строка 25 · prototype

```
void FWorldConditionContextDataRefDetails::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0795.md#sym-794610)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-794619"></a>

## FWorldConditionContextDataRefDetails::CustomizeChildren

Plugins/Runtime/WorldConditions/Source/WorldConditionsEditor/Private/Customizations/WorldConditionContextDataRefDetails.h, строка 26 · prototype

```
void FWorldConditionContextDataRefDetails::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0795.md#sym-794611)

<a id="sym-794620"></a>

## FWorldConditionContextDataRefDetails::CacheContextData

Plugins/Runtime/WorldConditions/Source/WorldConditionsEditor/Private/Customizations/WorldConditionContextDataRefDetails.h, строка 28 · prototype

```
void FWorldConditionContextDataRefDetails::CacheContextData()
```

[Разбор связанной реализации](symbols-0795.md#sym-794612)

<a id="sym-794621"></a>

## FWorldConditionContextDataRefDetails::OnGetContent

Plugins/Runtime/WorldConditions/Source/WorldConditionsEditor/Private/Customizations/WorldConditionContextDataRefDetails.h, строка 29 · prototype

```
TSharedRef<SWidget> FWorldConditionContextDataRefDetails::OnGetContent() const
```

[Разбор связанной реализации](symbols-0795.md#sym-794613)

<a id="sym-794622"></a>

## FWorldConditionContextDataRefDetails::GetCurrentDesc

Plugins/Runtime/WorldConditions/Source/WorldConditionsEditor/Private/Customizations/WorldConditionContextDataRefDetails.h, строка 30 · prototype

```
FText FWorldConditionContextDataRefDetails::GetCurrentDesc() const
```

[Разбор связанной реализации](symbols-0795.md#sym-794614)

<a id="sym-794623"></a>

## FWorldConditionContextDataRefDetails::OnSetContextData

Plugins/Runtime/WorldConditions/Source/WorldConditionsEditor/Private/Customizations/WorldConditionContextDataRefDetails.h, строка 32 · prototype

```
void FWorldConditionContextDataRefDetails::OnSetContextData(const FName ContextDataName) const
```

[Разбор связанной реализации](symbols-0795.md#sym-794616)

<a id="sym-794624"></a>

## FWorldConditionContextDataRefDetails::GetCommonContextDataRef

Plugins/Runtime/WorldConditions/Source/WorldConditionsEditor/Private/Customizations/WorldConditionContextDataRefDetails.h, строка 33 · prototype

```
FWorldConditionContextDataRef * FWorldConditionContextDataRefDetails::GetCommonContextDataRef() const
```

[Разбор связанной реализации](symbols-0795.md#sym-794615)

<a id="sym-794625"></a>

## FWorldConditionStructFilter::IsStructAllowed

Plugins/Runtime/WorldConditions/Source/WorldConditionsEditor/Private/Customizations/WorldConditionEditableDetails.cpp, строка 31 · function

```
bool FWorldConditionStructFilter::IsStructAllowed(const FStructViewerInitializationOptions & InInitOptions,const UScriptStruct * InStruct,TSharedRef<FStructViewerFilterFuncs> InFilterFuncs)
```

AST · строки 31–50

```
33 Если (!InStruct || InStruct == BaseStruct)
35   Возвращает false
38 Если (Schema && !Schema->IsStructAllowed(InStruct))
40   Возвращает false
43 Если (InStruct->HasMetaData(TEXT("Hidden")))
45   Возвращает false
49 Возвращает !BaseStruct || InStruct->IsChildOf(BaseStruct)
```

<a id="sym-794626"></a>

## FWorldConditionStructFilter::IsUnloadedStructAllowed

Plugins/Runtime/WorldConditions/Source/WorldConditionsEditor/Private/Customizations/WorldConditionEditableDetails.cpp, строка 52 · function

```
bool FWorldConditionStructFilter::IsUnloadedStructAllowed(const FStructViewerInitializationOptions & InInitOptions,const FSoftObjectPath & InStructPath,TSharedRef<FStructViewerFilterFuncs> InFilterFuncs)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 52–55

```
54 Возвращает false
```

<a id="sym-794627"></a>

## FWorldConditionEditableDetails::MakeInstance

Plugins/Runtime/WorldConditions/Source/WorldConditionsEditor/Private/Customizations/WorldConditionEditableDetails.cpp, строка 59 · function

```
TSharedRef<IPropertyTypeCustomization> FWorldConditionEditableDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FWorldConditionEditableDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–62

```
61 Возвращает MakeShareable(new FWorldConditionEditableDetails)
```

<a id="sym-794628"></a>

## FWorldConditionEditableDetails::CustomizeHeader

Plugins/Runtime/WorldConditions/Source/WorldConditionsEditor/Private/Customizations/WorldConditionEditableDetails.cpp, строка 64 · function

```
void FWorldConditionEditableDetails::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 64–207

```
66 Записывает в StructProperty значение StructPropertyHandle
67 Записывает в PropUtils значение StructCustomizationUtils.GetPropertyUtilities().Get()
69 Записывает в ConditionProperty значение StructProperty->GetChildHandle(TEXT("Condition"))
70 Записывает в ExpressionDepthProperty значение StructProperty->GetChildHandle(TEXT("ExpressionDepth"))
71 Записывает в OperatorProperty значение StructProperty->GetChildHandle(TEXT("Operator"))
72 Записывает в InvertProperty значение StructProperty->GetChildHandle(TEXT("bInvert"))
74 Вызывает check(ConditionProperty.IsValid())
75 Вызывает check(ExpressionDepthProperty.IsValid())
76 Вызывает check(OperatorProperty.IsValid())
77 Вызывает check(InvertProperty.IsValid())
79 Вызывает CacheSchema()
81 Объявляет — const FIsResetToDefaultVisible IsResetVisible = FIsResetToDefaultVisible::CreateSP(this, &FWorldConditionEditableDetails::ShouldResetToDefault);
82 Объявляет — const FResetToDefaultHandler ResetHandler = FResetToDefaultHandler::CreateSP(this, &FWorldConditionEditableDetails::ResetToDefault);
83 Объявляет — const FResetToDefaultOverride ResetOverride = FResetToDefaultOverride::Create(IsResetVisible, ResetHandler);
85 Вызывает HeaderRow .CopyAction(FUIAction(FExecuteAction::CreateSP(this, &FWorldConditionEditableDetails::OnCopyCondition))) .PasteAction(FUIAction( FExecuteAction::CreateSP(this, &FWorldConditionEditableDetails::OnPasteCondition), FCanExecuteAction::CreateSP(this, &FWorldConditionEditableDetails::CanPasteCondition))) .WholeRowContent() .VAlign(VAlign_Center) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(2.0f) [ SNew(SHorizontalBox) // Indent + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SBox) .WidthOverride(this, &FWorldConditionEditableDetails::GetIndentSize) [ SNew(SComboButton) .ComboButtonStyle(FWorldConditionEditorStyle::Get(), "Condition.Indent.ComboBox") .ContentPadding(2.0f) .HasDownArrow(false) .VAlign(VAlign_Center) .OnGetMenuContent(this, &FWorldConditionEditableDetails::OnGetIndentContent) .ButtonContent() [ SNew(STextBlock) .Text(FText::FromString(TEXT(">"))) .Font(IDetailLayoutBuilder::GetDetailFont()) .ToolTipText(LOCTEXT("DepthTooltip", "Depth of the expression row, controls parentheses and evaluation order.")) ] ] ] // Operator + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SBox) .WidthOverride(30.0f) .Padding(FMargin(2, 4)) .VAlign(VAlign_Center) [ SNew(SComboButton) .IsEnabled(TAttribute<bool>(this, &FWorldConditionEditableDetails::IsOperatorEnabled)) .ComboButtonStyle(FWorldConditionEditorStyle::Get(), "Condition.Operator.ComboBox") .ButtonColorAndOpacity(this, &FWorldConditionEditableDetails::GetOperatorColor) .HasDownArrow(false) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .OnGetMenuContent(this, &FWorldConditionEditableDetails::OnGetOperatorContent) .ButtonContent() [ SNew(STextBlock) .TextStyle(FWorldConditionEditorStyle::Get(), "Condition.Operator") .Text(this, &FWorldConditionEditableDetails::GetOperatorText) ] ] ] // Open parens + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .TextStyle(FWorldConditionEditorStyle::Get(), "Condition.Parens") .Text(this, &FWorldConditionEditableDetails::GetOpenParens) ] // Not + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(SBox) .Padding(FMargin(8, 0, 4, 0)) .VAlign(VAlign_Center) .Visibility(this, &FWorldConditionEditableDetails::GetInvertVisibility) [ SNew(STextBlock) .TextStyle(FWorldConditionEditorStyle::Get(), "Condition.Operator") .Text(LOCTEXT("NotOperator","NOT")) ] ] // Class picker + SHorizontalBox::Slot() .AutoWidth() .Padding(FMargin(FMargin(4.0f, 0.0f, 0.0f, 0.0f))) .VAlign(VAlign_Center) [ SAssignNew(ComboButton, SComboButton) .OnGetMenuContent(this, &FWorldConditionEditableDetails::GeneratePicker) .ContentPadding(0.f) .ButtonContent() [ SNew(STextBlock) .Text(this, &FWorldConditionEditableDetails::GetDisplayValueString) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ] // Close parens + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .TextStyle(FWorldConditionEditorStyle::Get(), "Condition.Parens") .Text(this, &FWorldConditionEditableDetails::GetCloseParens) ] ] + SHorizontalBox::Slot() .AutoWidth() [ StructPropertyHandle->CreateDefaultPropertyButtonWidgets() ] ] .OverrideResetToDefault(ResetOverride)
```

<a id="sym-794629"></a>

## FWorldConditionEditableDetails::CustomizeChildren

Plugins/Runtime/WorldConditions/Source/WorldConditionsEditor/Private/Customizations/WorldConditionEditableDetails.cpp, строка 209 · function

```
void FWorldConditionEditableDetails::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 209–218

```
211 Вызывает check(ConditionProperty)
212 Вызывает check(InvertProperty)
214 Вызывает StructBuilder.AddProperty(InvertProperty.ToSharedRef())
216 Объявляет — TSharedRef<FInstancedStructDataDetails> NodeDetails = MakeShareable(new FInstancedStructDataDetails(ConditionProperty));
217 Вызывает StructBuilder.AddCustomBuilder(NodeDetails)
```

<a id="sym-794630"></a>

## FWorldConditionEditableDetails::CacheSchema

Plugins/Runtime/WorldConditions/Source/WorldConditionsEditor/Private/Customizations/WorldConditionEditableDetails.cpp, строка 220 · function

```
void FWorldConditionEditableDetails::CacheSchema()
```

AST · строки 220–251

```
223 Записывает в Schema значение nullptr
225 Объявляет — TSharedPtr<IPropertyHandle> CurrentProperty = StructProperty;
226 Цикл с условием — while (CurrentProperty.IsValid() && !Schema)
228   Объявляет — const FProperty* Property = CurrentProperty->GetProperty();
229   Если (const FStructProperty* CurrentStructProperty = CastField<FStructProperty>(Property))
231     Если (CurrentStructProperty->Struct == TBaseStructure<FWorldConditionQueryDefinition>::Get())
234       Объявляет — TArray<void*> RawNodeData;
235       Вызывает CurrentProperty->AccessRawData(RawNodeData)
236       Перебор — for (void* Data : RawNodeData)
238         Если (const FWorldConditionQueryDefinition* QueryDefinition = static_cast<FWorldConditionQueryDefinition*>(Data))
240           Записывает в Schema значение QueryDefinition->GetSchemaClass().GetDefaultObject()
241           Если (Schema)
243             Выходит из ближайшего цикла или switch — break;
249   Записывает в CurrentProperty значение CurrentProperty->GetParentHandle()
```

<a id="sym-794631"></a>

## FWorldConditionEditableDetails::ShouldResetToDefault

Plugins/Runtime/WorldConditions/Source/WorldConditionsEditor/Private/Customizations/WorldConditionEditableDetails.cpp, строка 253 · function

```
bool FWorldConditionEditableDetails::ShouldResetToDefault(TSharedPtr<IPropertyHandle> PropertyHandle) const
```

AST · строки 253–275

```
255 Вызывает check(StructProperty)
257 Объявляет — bool bAnyValid = false;
259 Объявляет — TArray<const void*> RawNodeData;
260 Вызывает StructProperty->AccessRawData(RawNodeData)
261 Перебор — for (const void* Data : RawNodeData)
263   Если (const FWorldConditionEditable* Condition = static_cast<const FWorldConditionEditable*>(Data))
265     Если (Condition->Condition.IsValid())
267       Записывает в bAnyValid значение true
268       Выходит из ближайшего цикла или switch — break;
274 Возвращает bAnyValid
```

<a id="sym-794632"></a>

## FWorldConditionEditableDetails::ResetToDefault

Plugins/Runtime/WorldConditions/Source/WorldConditionsEditor/Private/Customizations/WorldConditionEditableDetails.cpp, строка 278 · function

```
void FWorldConditionEditableDetails::ResetToDefault(TSharedPtr<IPropertyHandle> PropertyHandle)
```

AST · строки 278–305

```
280 Вызывает check(StructProperty)
282 Вызывает GEditor->BeginTransaction(LOCTEXT("OnResetToDefault", "Reset to default"))
284 Вызывает StructProperty->NotifyPreChange()
286 Объявляет — TArray<void*> RawNodeData;
287 Вызывает StructProperty->AccessRawData(RawNodeData)
288 Перебор — for (void* Data : RawNodeData)
290   Если (FWorldConditionEditable* Node = static_cast<FWorldConditionEditable*>(Data))
292     Вызывает Node->Reset()
296 Вызывает StructProperty->NotifyPostChange(EPropertyChangeType::ValueSet)
297 Вызывает StructProperty->NotifyFinishedChangingProperties()
299 Вызывает GEditor->EndTransaction()
301 Если (PropUtils)
303   Вызывает PropUtils->ForceRefresh()
```

<a id="sym-794633"></a>

## FWorldConditionEditableDetails::GetInvertVisibility

Plugins/Runtime/WorldConditions/Source/WorldConditionsEditor/Private/Customizations/WorldConditionEditableDetails.cpp, строка 307 · function

```
EVisibility FWorldConditionEditableDetails::GetInvertVisibility() const
```

AST · строки 307–315

```
309 Вызывает check(InvertProperty)
311 Объявляет — bool bInvert = false;
312 Вызывает InvertProperty->GetValue(bInvert)
314 Возвращает bInvert ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-794634"></a>

## FWorldConditionEditableDetails::GetIndentSize

Plugins/Runtime/WorldConditions/Source/WorldConditionsEditor/Private/Customizations/WorldConditionEditableDetails.cpp, строка 317 · function

```
FOptionalSize FWorldConditionEditableDetails::GetIndentSize() const
```

AST · строки 317–320

```
319 Возвращает FOptionalSize(15.0f + GetExpressionDepth() * 30.0f)
```

<a id="sym-794635"></a>

## FWorldConditionEditableDetails::OnGetIndentContent

Plugins/Runtime/WorldConditions/Source/WorldConditionsEditor/Private/Customizations/WorldConditionEditableDetails.cpp, строка 322 · function

```
TSharedRef<SWidget> FWorldConditionEditableDetails::OnGetIndentContent() const
```

AST · строки 322–336

```
324 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
326 Цикл — for (int32 Depth = 0; Depth < UE::WorldCondition::MaxExpressionDepth; Depth++)
328   Объявляет — FUIAction ItemAction( FExecuteAction::CreateSP(this, &FWorldConditionEditableDetails::SetExpressionDepth, Depth), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FWorldConditionEditableDetails::IsExpressionDepth, Depth));
332   Вызывает MenuBuilder.AddMenuEntry(FText::AsNumber(Depth), TAttribute<FText>(), FSlateIcon(), ItemAction, FName(), EUserInterfaceActionType::Check)
335 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-794636"></a>

## FWorldConditionEditableDetails::GetExpressionDepth

Plugins/Runtime/WorldConditions/Source/WorldConditionsEditor/Private/Customizations/WorldConditionEditableDetails.cpp, строка 338 · function

```
int32 FWorldConditionEditableDetails::GetExpressionDepth() const
```

AST · строки 338–346

```
340 Вызывает check(ExpressionDepthProperty)
342 Объявляет — uint8 Depth = 0;
343 Вызывает ExpressionDepthProperty->GetValue(Depth)
345 Возвращает Depth
```

<a id="sym-794637"></a>

## FWorldConditionEditableDetails::SetExpressionDepth

Plugins/Runtime/WorldConditions/Source/WorldConditionsEditor/Private/Customizations/WorldConditionEditableDetails.cpp, строка 348 · function

```
void FWorldConditionEditableDetails::SetExpressionDepth(const int32 Depth) const
```

AST · строки 348–353

```
350 Вызывает check(ExpressionDepthProperty)
352 Вызывает ExpressionDepthProperty->SetValue((uint8)FMath::Clamp(Depth, 0, UE::WorldCondition::MaxExpressionDepth - 1))
```

<a id="sym-794638"></a>

## FWorldConditionEditableDetails::IsExpressionDepth

Plugins/Runtime/WorldConditions/Source/WorldConditionsEditor/Private/Customizations/WorldConditionEditableDetails.cpp, строка 355 · function

```
bool FWorldConditionEditableDetails::IsExpressionDepth(const int32 Depth) const
```

AST · строки 355–358

```
357 Возвращает Depth == GetExpressionDepth()
```

<a id="sym-794639"></a>

## FWorldConditionEditableDetails::GetOperatorText

Plugins/Runtime/WorldConditions/Source/WorldConditionsEditor/Private/Customizations/WorldConditionEditableDetails.cpp, строка 360 · function

```
FText FWorldConditionEditableDetails::GetOperatorText() const
```

AST · строки 360–388

```
362 Вызывает check(OperatorProperty)
365 Если (IsFirstItem())
367   Возвращает LOCTEXT("IfOperator", "IF")
370 Объявляет — uint8 Value = 0;
371 Вызывает OperatorProperty->GetValue(Value)
372 Объявляет — const EWorldConditionOperator Operator = (EWorldConditionOperator)Value;
374 Если (Operator == EWorldConditionOperator::And)
376   Возвращает LOCTEXT("AndOperator", "AND")
378 Иначе
378   Если (Operator == EWorldConditionOperator::Or)
380     Возвращает LOCTEXT("OrOperator", "OR")
382   Иначе
384     Вызывает ensureMsgf(false, TEXT("Unhandled Operator %s"), *UEnum::GetValueAsString(Operator))
387 Возвращает FText::GetEmpty()
```

<a id="sym-794640"></a>

## FWorldConditionEditableDetails::GetOperatorColor

Plugins/Runtime/WorldConditions/Source/WorldConditionsEditor/Private/Customizations/WorldConditionEditableDetails.cpp, строка 390 · function

```
FSlateColor FWorldConditionEditableDetails::GetOperatorColor() const
```

AST · строки 390–418

```
392 Вызывает check(OperatorProperty)
394 Если (IsFirstItem())
396   Возвращает FStyleColors::Transparent
399 Объявляет — uint8 Value = 0;
400 Вызывает OperatorProperty->GetValue(Value)
401 Объявляет — const EWorldConditionOperator Operator = (EWorldConditionOperator)Value;
403 Если (Operator == EWorldConditionOperator::And)
405   Возвращает FStyleColors::AccentPink
407 Иначе
407   Если (Operator == EWorldConditionOperator::Or)
409     Возвращает FStyleColors::AccentBlue
411   Иначе
413     Вызывает ensureMsgf(false, TEXT("Unhandled Operator %s"), *UEnum::GetValueAsString(Operator))
416 Возвращает FStyleColors::Transparent
```

<a id="sym-794641"></a>

## FWorldConditionEditableDetails::OnGetOperatorContent

Plugins/Runtime/WorldConditions/Source/WorldConditionsEditor/Private/Customizations/WorldConditionEditableDetails.cpp, строка 420 · function

```
TSharedRef<SWidget> FWorldConditionEditableDetails::OnGetOperatorContent() const
```

AST · строки 420–436

```
422 Объявляет — FMenuBuilder MenuBuilder(true, NULL);
424 Объявляет — FUIAction AndAction( FExecuteAction::CreateSP(this, &FWorldConditionEditableDetails::SetOperator, EWorldConditionOperator::And), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FWorldConditionEditableDetails::IsOperator, EWorldConditionOperator::And));
428 Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("AndOperator", "AND"), TAttribute<FText>(), FSlateIcon(), AndAction, FName(), EUserInterfaceActionType::Check)
430 Объявляет — FUIAction OrAction(FExecuteAction::CreateSP(this, &FWorldConditionEditableDetails::SetOperator, EWorldConditionOperator::Or), FCanExecuteAction(), FIsActionChecked::CreateSP(this, &FWorldConditionEditableDetails::IsOperator, EWorldConditionOperator::Or));
433 Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("OrOperator", "OR"), TAttribute<FText>(), FSlateIcon(), OrAction, FName(), EUserInterfaceActionType::Check)
435 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-794642"></a>

## FWorldConditionEditableDetails::IsOperatorEnabled

Plugins/Runtime/WorldConditions/Source/WorldConditionsEditor/Private/Customizations/WorldConditionEditableDetails.cpp, строка 438 · function

```
bool FWorldConditionEditableDetails::IsOperatorEnabled() const
```

AST · строки 438–441

```
440 Возвращает !IsFirstItem()
```

<a id="sym-794643"></a>

## FWorldConditionEditableDetails::SetOperator

Plugins/Runtime/WorldConditions/Source/WorldConditionsEditor/Private/Customizations/WorldConditionEditableDetails.cpp, строка 443 · function

```
void FWorldConditionEditableDetails::SetOperator(const EWorldConditionOperator Operator) const
```

AST · строки 443–448

```
445 Вызывает check(OperatorProperty)
447 Вызывает OperatorProperty->SetValue((uint8)Operator)
```

<a id="sym-794644"></a>

## FWorldConditionEditableDetails::IsOperator

Plugins/Runtime/WorldConditions/Source/WorldConditionsEditor/Private/Customizations/WorldConditionEditableDetails.cpp, строка 450 · function

```
bool FWorldConditionEditableDetails::IsOperator(const EWorldConditionOperator Operator) const
```

AST · строки 450–459

```
452 Вызывает check(OperatorProperty)
454 Объявляет — uint8 Value = 0;
455 Вызывает OperatorProperty->GetValue(Value)
456 Объявляет — const EWorldConditionOperator CurrOperator = (EWorldConditionOperator)Value;
458 Возвращает CurrOperator == Operator
```

<a id="sym-794645"></a>

## FWorldConditionEditableDetails::IsFirstItem

Plugins/Runtime/WorldConditions/Source/WorldConditionsEditor/Private/Customizations/WorldConditionEditableDetails.cpp, строка 461 · function

```
bool FWorldConditionEditableDetails::IsFirstItem() const
```

AST · строки 461–465

```
463 Вызывает check(StructProperty)
464 Возвращает StructProperty->GetIndexInArray() == 0
```

<a id="sym-794646"></a>

## FWorldConditionEditableDetails::GetCurrExpressionDepth

Plugins/Runtime/WorldConditions/Source/WorldConditionsEditor/Private/Customizations/WorldConditionEditableDetails.cpp, строка 467 · function

```
int32 FWorldConditionEditableDetails::GetCurrExpressionDepth() const
```

AST · строки 467–471

```
470 Возвращает IsFirstItem() ? 0 : GetExpressionDepth()
```

<a id="sym-794647"></a>

## FWorldConditionEditableDetails::GetNextExpressionDepth

Plugins/Runtime/WorldConditions/Source/WorldConditionsEditor/Private/Customizations/WorldConditionEditableDetails.cpp, строка 473 · function

```
int32 FWorldConditionEditableDetails::GetNextExpressionDepth() const
```

AST · строки 473–516

```
476 Вызывает check(StructProperty)
477 Объявляет — TSharedPtr<IPropertyHandle> ParentProp = StructProperty->GetParentHandle();
478 Если (!ParentProp.IsValid())
480   Возвращает 0
482 Объявляет — TSharedPtr<IPropertyHandleArray> ParentArray = ParentProp->AsArray();
483 Если (!ParentArray.IsValid())
485   Возвращает 0
488 Объявляет — uint32 NumElements = 0;
489 Если (ParentArray->GetNumElements(NumElements) != FPropertyAccess::Success)
491   Возвращает 0
494 Объявляет — const int32 NextIndex = StructProperty->GetIndexInArray() + 1;
495 Если (NextIndex >= (int32)NumElements)
497   Возвращает 0
500 Объявляет — TSharedPtr<IPropertyHandle> NextStructProperty = ParentArray->GetElement(NextIndex);
501 Если (!NextStructProperty.IsValid())
503   Возвращает 0
506 Объявляет — TSharedPtr<IPropertyHandle> NextExpressionDepthProperty = NextStructProperty->GetChildHandle(TEXT("ExpressionDepth"));
507 Если (!NextExpressionDepthProperty.IsValid())
509   Возвращает 0
512 Объявляет — uint8 Indent = 0;
513 Вызывает NextExpressionDepthProperty->GetValue(Indent)
515 Возвращает Indent
```

<a id="sym-794648"></a>

## FWorldConditionEditableDetails::GetOpenParens

Plugins/Runtime/WorldConditions/Source/WorldConditionsEditor/Private/Customizations/WorldConditionEditableDetails.cpp, строка 518 · function

```
FText FWorldConditionEditableDetails::GetOpenParens() const
```

AST · строки 518–551

```
520 Вызывает check(ExpressionDepthProperty)
522 Объявляет — const int32 CurrDepth = GetCurrExpressionDepth();
523 Объявляет — const int32 NextDepth = GetNextExpressionDepth();
524 Объявляет — const int32 DeltaDepth = NextDepth - CurrDepth;
525 Объявляет — const int32 OpenParens = FMath::Max(0, DeltaDepth);
527 Объявляет — FText Result = FText::GetEmpty();
529 Операция — static_assert(UE::WorldCondition::MaxExpressionDepth == 4);
530 Выбор ветви — switch (OpenParens)
532   Ветка 0
533     Выходит из ближайшего цикла или switch — break;
534   Ветка 1
535     Записывает в Result значение FText::FromString(TEXT("("))
536     Выходит из ближайшего цикла или switch — break;
537   Ветка 2
538     Записывает в Result значение FText::FromString(TEXT("(("))
539     Выходит из ближайшего цикла или switch — break;
540   Ветка 3
541     Записывает в Result значение FText::FromString(TEXT("((("))
542     Выходит из ближайшего цикла или switch — break;
543   Ветка 4
544     Записывает в Result значение FText::FromString(TEXT("(((("))
545     Выходит из ближайшего цикла или switch — break;
546   Ветка default
547     Вызывает ensureMsgf(false, TEXT("Max %d parenthesis supported, got %d."), UE::WorldCondition::MaxExpressionDepth, OpenParens)
550 Возвращает Result
```

<a id="sym-794649"></a>

## FWorldConditionEditableDetails::GetCloseParens

Plugins/Runtime/WorldConditions/Source/WorldConditionsEditor/Private/Customizations/WorldConditionEditableDetails.cpp, строка 553 · function

```
FText FWorldConditionEditableDetails::GetCloseParens() const
```

AST · строки 553–586

```
555 Вызывает check(ExpressionDepthProperty)
557 Объявляет — const int32 CurrDepth = GetCurrExpressionDepth();
558 Объявляет — const int32 NextDepth = GetNextExpressionDepth();
559 Объявляет — const int32 DeltaDepth = NextDepth - CurrDepth;
560 Объявляет — const int32 CloseParens = FMath::Max(0, -DeltaDepth);
562 Объявляет — FText Result = FText::GetEmpty();
564 Операция — static_assert(UE::WorldCondition::MaxExpressionDepth == 4);
565 Выбор ветви — switch (CloseParens)
567   Ветка 0
568     Выходит из ближайшего цикла или switch — break;
569   Ветка 1
570     Записывает в Result значение FText::FromString(TEXT(")"))
571     Выходит из ближайшего цикла или switch — break;
572   Ветка 2
573     Записывает в Result значение FText::FromString(TEXT("))"))
574     Выходит из ближайшего цикла или switch — break;
575   Ветка 3
576     Записывает в Result значение FText::FromString(TEXT(")))"))
577     Выходит из ближайшего цикла или switch — break;
578   Ветка 4
579     Записывает в Result значение FText::FromString(TEXT("))))"))
580     Выходит из ближайшего цикла или switch — break;
581   Ветка default
582     Вызывает ensureMsgf(false, TEXT("Max %d parenthesis supported, got %d."), UE::WorldCondition::MaxExpressionDepth, CloseParens)
585 Возвращает Result
```

<a id="sym-794650"></a>

## FWorldConditionEditableDetails::GetDisplayValueString

Plugins/Runtime/WorldConditions/Source/WorldConditionsEditor/Private/Customizations/WorldConditionEditableDetails.cpp, строка 588 · function

```
FText FWorldConditionEditableDetails::GetDisplayValueString() const
```

AST · строки 588–598

```
590 Если (const FWorldConditionEditable* EditableCondition = GetCommonCondition())
592   Если (const FWorldConditionBase* Condition = EditableCondition->Condition.GetPtr<FWorldConditionBase>())
594     Возвращает Condition->GetDescription()
597 Возвращает LOCTEXT("ValueNone", "None")
```

<a id="sym-794651"></a>

## FWorldConditionEditableDetails::GeneratePicker

Plugins/Runtime/WorldConditions/Source/WorldConditionsEditor/Private/Customizations/WorldConditionEditableDetails.cpp, строка 600 · function

```
TSharedRef<SWidget> FWorldConditionEditableDetails::GeneratePicker()
```

AST · строки 600–626

```
602 Объявляет — TSharedRef<FWorldConditionStructFilter> StructFilter = MakeShared<FWorldConditionStructFilter>();
603 Записывает в StructFilter->BaseStruct значение TBaseStructure<FWorldConditionBase>::Get()
604 Записывает в StructFilter->Schema значение Schema
606 Объявляет — FStructViewerInitializationOptions Options;
607 Записывает в Options.bShowNoneOption значение true
608 Записывает в Options.StructFilter значение StructFilter
609 Записывает в Options.NameTypeToDisplay значение EStructViewerNameTypeToDisplay::DisplayName
610 Записывает в Options.DisplayMode значение EStructViewerDisplayMode::ListView
611 Записывает в Options.bAllowViewOptions значение true
613 Объявляет — const FOnStructPicked OnPicked(FOnStructPicked::CreateRaw(this, &FWorldConditionEditableDetails::OnStructPicked));
615 Возвращает SNew(SBox) .WidthOverride(280) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .MaxHeight(500) [ FModuleManager::LoadModuleChecked<FStructViewerModule>("StructViewer").CreateStructViewer(Options, OnPicked) ] ]
```

<a id="sym-794652"></a>

## FWorldConditionEditableDetails::OnStructPicked

Plugins/Runtime/WorldConditions/Source/WorldConditionsEditor/Private/Customizations/WorldConditionEditableDetails.cpp, строка 628 · function

```
void FWorldConditionEditableDetails::OnStructPicked(const UScriptStruct * InStruct) const
```

AST · строки 628–658

```
630 Вызывает check(StructProperty)
632 Объявляет — TArray<void*> RawNodeData;
633 Вызывает StructProperty->AccessRawData(RawNodeData)
635 Вызывает GEditor->BeginTransaction(LOCTEXT("SelectCondition", "Select Condition"))
637 Вызывает StructProperty->NotifyPreChange()
639 Перебор — for (void* Data : RawNodeData)
641   Если (FWorldConditionEditable* Condition = static_cast<FWorldConditionEditable*>(Data))
643     Вызывает Condition->Condition.InitializeAs(InStruct)
647 Вызывает StructProperty->NotifyPostChange(EPropertyChangeType::ValueSet)
648 Вызывает StructProperty->NotifyFinishedChangingProperties()
650 Вызывает GEditor->EndTransaction()
652 Вызывает ComboButton->SetIsOpen(false)
654 Если (PropUtils)
656   Вызывает PropUtils->ForceRefresh()
```

<a id="sym-794653"></a>

## FWorldConditionEditableDetails::OnCopyCondition

Plugins/Runtime/WorldConditions/Source/WorldConditionsEditor/Private/Customizations/WorldConditionEditableDetails.cpp, строка 660 · function

```
void FWorldConditionEditableDetails::OnCopyCondition() const
```

AST · строки 660–665

```
662 Объявляет — FString Value;
663 Вызывает StructProperty->GetValueAsFormattedString(Value, PPF_Copy)
664 Вызывает FPlatformApplicationMisc::ClipboardCopy(*Value)
```

<a id="sym-794654"></a>

## FWorldConditionEditableDetails::CanPasteCondition

Plugins/Runtime/WorldConditions/Source/WorldConditionsEditor/Private/Customizations/WorldConditionEditableDetails.cpp, строка 667 · function

```
bool FWorldConditionEditableDetails::CanPasteCondition() const
```

AST · строки 667–699

```
670 Если (!Schema)
672   Возвращает false
675 Объявляет — FString ClipboardText;
676 Вызывает FPlatformApplicationMisc::ClipboardPaste(ClipboardText)
677 Если (ClipboardText.IsEmpty())
679   Возвращает false
683 Объявляет — FWorldConditionEditable TempEditable;
684 Объявляет — const TCHAR* Buffer = *ClipboardText;
685 Объявляет — const TCHAR* Result = FWorldConditionEditable::StaticStruct()->ImportText( Buffer, &TempEditable, nullptr, PPF_Copy, nullptr, FWorldConditionEditable::StaticStruct()->GetName());
687 Если (!Result)
689   Возвращает false
693 Если (TempEditable.Condition.IsValid())
695   Возвращает Schema->IsStructAllowed(TempEditable.Condition.GetScriptStruct())
698 Возвращает true
```

<a id="sym-794655"></a>

## FWorldConditionEditableDetails::OnPasteCondition

Plugins/Runtime/WorldConditions/Source/WorldConditionsEditor/Private/Customizations/WorldConditionEditableDetails.cpp, строка 701 · function

```
void FWorldConditionEditableDetails::OnPasteCondition() const
```

AST · строки 701–711

```
703 Объявляет — FString Value;
704 Вызывает FPlatformApplicationMisc::ClipboardPaste(Value)
706 Если (!Value.IsEmpty())
708   Объявляет — FScopedTransaction Transaction(LOCTEXT("PasteCondition", "Paste Condition"));
709   Вызывает StructProperty->SetValueFromFormattedString(Value, EPropertyValueSetFlags::InstanceObjects)
```

<a id="sym-794656"></a>

## FWorldConditionEditableDetails::GetCommonCondition

Plugins/Runtime/WorldConditions/Source/WorldConditionsEditor/Private/Customizations/WorldConditionEditableDetails.cpp, строка 713 · function

```
const FWorldConditionEditable * FWorldConditionEditableDetails::GetCommonCondition() const
```

AST · строки 713–740

```
715 Вызывает check(StructProperty)
717 Объявляет — bool bMultipleValues = false;
718 Объявляет — TArray<void*> RawData;
719 Вызывает StructProperty->AccessRawData(RawData)
721 Объявляет — const FWorldConditionEditable* CommonCondition = nullptr;
723 Перебор — for (void* Data : RawData)
725   Если (const FWorldConditionEditable* Condition = static_cast<FWorldConditionEditable*>(Data))
727     Если (!bMultipleValues && Condition)
729       Записывает в CommonCondition значение Condition
731     Иначе
731       Если (CommonCondition != Condition)
733         Записывает в CommonCondition значение nullptr
734         Записывает в bMultipleValues значение true
739 Возвращает CommonCondition
```

<a id="sym-794657"></a>

## FWorldConditionEditableDetails::MakeInstance

Plugins/Runtime/WorldConditions/Source/WorldConditionsEditor/Private/Customizations/WorldConditionEditableDetails.h, строка 25 · prototype

```
TSharedRef<IPropertyTypeCustomization> FWorldConditionEditableDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0795.md#sym-794627)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-794658"></a>

## FWorldConditionEditableDetails::CustomizeHeader

Plugins/Runtime/WorldConditions/Source/WorldConditionsEditor/Private/Customizations/WorldConditionEditableDetails.h, строка 29 · prototype

```
void FWorldConditionEditableDetails::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0795.md#sym-794628)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-794659"></a>

## FWorldConditionEditableDetails::CustomizeChildren

Plugins/Runtime/WorldConditions/Source/WorldConditionsEditor/Private/Customizations/WorldConditionEditableDetails.h, строка 30 · prototype

```
void FWorldConditionEditableDetails::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0795.md#sym-794629)

<a id="sym-794660"></a>

## FWorldConditionEditableDetails::CacheSchema

Plugins/Runtime/WorldConditions/Source/WorldConditionsEditor/Private/Customizations/WorldConditionEditableDetails.h, строка 32 · prototype

```
void FWorldConditionEditableDetails::CacheSchema()
```

[Разбор связанной реализации](symbols-0795.md#sym-794630)

<a id="sym-794661"></a>

## FWorldConditionEditableDetails::ShouldResetToDefault

Plugins/Runtime/WorldConditions/Source/WorldConditionsEditor/Private/Customizations/WorldConditionEditableDetails.h, строка 34 · prototype

```
bool FWorldConditionEditableDetails::ShouldResetToDefault(TSharedPtr<IPropertyHandle> PropertyHandle) const
```

[Разбор связанной реализации](symbols-0795.md#sym-794631)

<a id="sym-794662"></a>

## FWorldConditionEditableDetails::ResetToDefault

Plugins/Runtime/WorldConditions/Source/WorldConditionsEditor/Private/Customizations/WorldConditionEditableDetails.h, строка 35 · prototype

```
void FWorldConditionEditableDetails::ResetToDefault(TSharedPtr<IPropertyHandle> PropertyHandle)
```

[Разбор связанной реализации](symbols-0795.md#sym-794632)

<a id="sym-794663"></a>

## FWorldConditionEditableDetails::GetInvertVisibility

Plugins/Runtime/WorldConditions/Source/WorldConditionsEditor/Private/Customizations/WorldConditionEditableDetails.h, строка 37 · prototype

```
EVisibility FWorldConditionEditableDetails::GetInvertVisibility() const
```

[Разбор связанной реализации](symbols-0795.md#sym-794633)

<a id="sym-794664"></a>

## FWorldConditionEditableDetails::GetIndentSize

Plugins/Runtime/WorldConditions/Source/WorldConditionsEditor/Private/Customizations/WorldConditionEditableDetails.h, строка 39 · prototype

```
FOptionalSize FWorldConditionEditableDetails::GetIndentSize() const
```

[Разбор связанной реализации](symbols-0795.md#sym-794634)

<a id="sym-794665"></a>

## FWorldConditionEditableDetails::OnGetIndentContent

Plugins/Runtime/WorldConditions/Source/WorldConditionsEditor/Private/Customizations/WorldConditionEditableDetails.h, строка 40 · prototype

```
TSharedRef<SWidget> FWorldConditionEditableDetails::OnGetIndentContent() const
```

[Разбор связанной реализации](symbols-0795.md#sym-794635)

<a id="sym-794666"></a>

## FWorldConditionEditableDetails::GetExpressionDepth

Plugins/Runtime/WorldConditions/Source/WorldConditionsEditor/Private/Customizations/WorldConditionEditableDetails.h, строка 42 · prototype

```
int32 FWorldConditionEditableDetails::GetExpressionDepth() const
```

[Разбор связанной реализации](symbols-0795.md#sym-794636)

<a id="sym-794667"></a>

## FWorldConditionEditableDetails::SetExpressionDepth

Plugins/Runtime/WorldConditions/Source/WorldConditionsEditor/Private/Customizations/WorldConditionEditableDetails.h, строка 43 · prototype

```
void FWorldConditionEditableDetails::SetExpressionDepth(const int32 Depth) const
```

[Разбор связанной реализации](symbols-0795.md#sym-794637)

<a id="sym-794668"></a>

## FWorldConditionEditableDetails::IsExpressionDepth

Plugins/Runtime/WorldConditions/Source/WorldConditionsEditor/Private/Customizations/WorldConditionEditableDetails.h, строка 44 · prototype

```
bool FWorldConditionEditableDetails::IsExpressionDepth(const int32 Depth) const
```

[Разбор связанной реализации](symbols-0795.md#sym-794638)

<a id="sym-794669"></a>

## FWorldConditionEditableDetails::GetOperatorText

Plugins/Runtime/WorldConditions/Source/WorldConditionsEditor/Private/Customizations/WorldConditionEditableDetails.h, строка 46 · prototype

```
FText FWorldConditionEditableDetails::GetOperatorText() const
```

[Разбор связанной реализации](symbols-0795.md#sym-794639)

<a id="sym-794670"></a>

## FWorldConditionEditableDetails::GetOperatorColor

Plugins/Runtime/WorldConditions/Source/WorldConditionsEditor/Private/Customizations/WorldConditionEditableDetails.h, строка 47 · prototype

```
FSlateColor FWorldConditionEditableDetails::GetOperatorColor() const
```

[Разбор связанной реализации](symbols-0795.md#sym-794640)

<a id="sym-794671"></a>

## FWorldConditionEditableDetails::OnGetOperatorContent

Plugins/Runtime/WorldConditions/Source/WorldConditionsEditor/Private/Customizations/WorldConditionEditableDetails.h, строка 48 · prototype

```
TSharedRef<SWidget> FWorldConditionEditableDetails::OnGetOperatorContent() const
```

[Разбор связанной реализации](symbols-0795.md#sym-794641)

<a id="sym-794672"></a>

## FWorldConditionEditableDetails::IsOperatorEnabled

Plugins/Runtime/WorldConditions/Source/WorldConditionsEditor/Private/Customizations/WorldConditionEditableDetails.h, строка 49 · prototype

```
bool FWorldConditionEditableDetails::IsOperatorEnabled() const
```

[Разбор связанной реализации](symbols-0795.md#sym-794642)

<a id="sym-794673"></a>

## FWorldConditionEditableDetails::SetOperator

Plugins/Runtime/WorldConditions/Source/WorldConditionsEditor/Private/Customizations/WorldConditionEditableDetails.h, строка 51 · prototype

```
void FWorldConditionEditableDetails::SetOperator(const EWorldConditionOperator Operator) const
```

[Разбор связанной реализации](symbols-0795.md#sym-794643)

<a id="sym-794674"></a>

## FWorldConditionEditableDetails::IsOperator

Plugins/Runtime/WorldConditions/Source/WorldConditionsEditor/Private/Customizations/WorldConditionEditableDetails.h, строка 52 · prototype

```
bool FWorldConditionEditableDetails::IsOperator(const EWorldConditionOperator Operator) const
```

[Разбор связанной реализации](symbols-0795.md#sym-794644)

<a id="sym-794675"></a>

## FWorldConditionEditableDetails::IsFirstItem

Plugins/Runtime/WorldConditions/Source/WorldConditionsEditor/Private/Customizations/WorldConditionEditableDetails.h, строка 54 · prototype

```
bool FWorldConditionEditableDetails::IsFirstItem() const
```

[Разбор связанной реализации](symbols-0795.md#sym-794645)

<a id="sym-794676"></a>

## FWorldConditionEditableDetails::GetCurrExpressionDepth

Plugins/Runtime/WorldConditions/Source/WorldConditionsEditor/Private/Customizations/WorldConditionEditableDetails.h, строка 55 · prototype

```
int32 FWorldConditionEditableDetails::GetCurrExpressionDepth() const
```

[Разбор связанной реализации](symbols-0795.md#sym-794646)

<a id="sym-794677"></a>

## FWorldConditionEditableDetails::GetNextExpressionDepth

Plugins/Runtime/WorldConditions/Source/WorldConditionsEditor/Private/Customizations/WorldConditionEditableDetails.h, строка 56 · prototype

```
int32 FWorldConditionEditableDetails::GetNextExpressionDepth() const
```

[Разбор связанной реализации](symbols-0795.md#sym-794647)

<a id="sym-794678"></a>

## FWorldConditionEditableDetails::GetOpenParens

Plugins/Runtime/WorldConditions/Source/WorldConditionsEditor/Private/Customizations/WorldConditionEditableDetails.h, строка 58 · prototype

```
FText FWorldConditionEditableDetails::GetOpenParens() const
```

[Разбор связанной реализации](symbols-0795.md#sym-794648)

<a id="sym-794679"></a>

## FWorldConditionEditableDetails::GetCloseParens

Plugins/Runtime/WorldConditions/Source/WorldConditionsEditor/Private/Customizations/WorldConditionEditableDetails.h, строка 59 · prototype

```
FText FWorldConditionEditableDetails::GetCloseParens() const
```

[Разбор связанной реализации](symbols-0795.md#sym-794649)

<a id="sym-794680"></a>

## FWorldConditionEditableDetails::GetDisplayValueString

Plugins/Runtime/WorldConditions/Source/WorldConditionsEditor/Private/Customizations/WorldConditionEditableDetails.h, строка 61 · prototype

```
FText FWorldConditionEditableDetails::GetDisplayValueString() const
```

[Разбор связанной реализации](symbols-0795.md#sym-794650)

<a id="sym-794681"></a>

## FWorldConditionEditableDetails::GeneratePicker

Plugins/Runtime/WorldConditions/Source/WorldConditionsEditor/Private/Customizations/WorldConditionEditableDetails.h, строка 63 · prototype

```
TSharedRef<SWidget> FWorldConditionEditableDetails::GeneratePicker()
```

[Разбор связанной реализации](symbols-0795.md#sym-794651)

<a id="sym-794682"></a>

## FWorldConditionEditableDetails::OnStructPicked

Plugins/Runtime/WorldConditions/Source/WorldConditionsEditor/Private/Customizations/WorldConditionEditableDetails.h, строка 64 · prototype

```
void FWorldConditionEditableDetails::OnStructPicked(const UScriptStruct * InStruct) const
```

[Разбор связанной реализации](symbols-0795.md#sym-794652)

<a id="sym-794683"></a>

## FWorldConditionEditableDetails::OnCopyCondition

Plugins/Runtime/WorldConditions/Source/WorldConditionsEditor/Private/Customizations/WorldConditionEditableDetails.h, строка 66 · prototype

```
void FWorldConditionEditableDetails::OnCopyCondition() const
```

[Разбор связанной реализации](symbols-0795.md#sym-794653)

<a id="sym-794684"></a>

## FWorldConditionEditableDetails::CanPasteCondition

Plugins/Runtime/WorldConditions/Source/WorldConditionsEditor/Private/Customizations/WorldConditionEditableDetails.h, строка 67 · prototype

```
bool FWorldConditionEditableDetails::CanPasteCondition() const
```

[Разбор связанной реализации](symbols-0795.md#sym-794654)

<a id="sym-794685"></a>

## FWorldConditionEditableDetails::OnPasteCondition

Plugins/Runtime/WorldConditions/Source/WorldConditionsEditor/Private/Customizations/WorldConditionEditableDetails.h, строка 68 · prototype

```
void FWorldConditionEditableDetails::OnPasteCondition() const
```

[Разбор связанной реализации](symbols-0795.md#sym-794655)

<a id="sym-794686"></a>

## FWorldConditionEditableDetails::GetCommonCondition

Plugins/Runtime/WorldConditions/Source/WorldConditionsEditor/Private/Customizations/WorldConditionEditableDetails.h, строка 70 · prototype

```
const FWorldConditionEditable * FWorldConditionEditableDetails::GetCommonCondition() const
```

[Разбор связанной реализации](symbols-0795.md#sym-794656)

<a id="sym-794687"></a>

## FWorldConditionQueryDefinitionDetails::MakeInstance

Plugins/Runtime/WorldConditions/Source/WorldConditionsEditor/Private/Customizations/WorldConditionQueryDefinitionDetails.cpp, строка 10 · function

```
TSharedRef<IPropertyTypeCustomization> FWorldConditionQueryDefinitionDetails::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FWorldConditionQueryDefinitionDetails. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10–13

```
12 Возвращает MakeShareable(new FWorldConditionQueryDefinitionDetails)
```

<a id="sym-794688"></a>

## FWorldConditionQueryDefinitionDetails::CustomizeHeader

Plugins/Runtime/WorldConditions/Source/WorldConditionsEditor/Private/Customizations/WorldConditionQueryDefinitionDetails.cpp, строка 15 · function

```
void FWorldConditionQueryDefinitionDetails::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 15–36

```
17 Записывает в StructProperty значение StructPropertyHandle
18 Записывает в PropUtils значение StructCustomizationUtils.GetPropertyUtilities().Get()
20 Записывает в EditableConditionsProperty значение StructProperty->GetChildHandle(TEXT("EditableConditions"))
23 Вызывает StructProperty->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FWorldConditionQueryDefinitionDetails::InitializeDefinition))
24 Вызывает StructProperty->SetOnChildPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FWorldConditionQueryDefinitionDetails::InitializeDefinition))
26 Операция — HeaderRow .NameContent() [ StructPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MinDesiredWidth(170.f) [ EditableConditionsProperty->CreatePropertyValueWidget() ]
```

<a id="sym-794689"></a>

## FWorldConditionQueryDefinitionDetails::CustomizeChildren

Plugins/Runtime/WorldConditions/Source/WorldConditionsEditor/Private/Customizations/WorldConditionQueryDefinitionDetails.cpp, строка 38 · function

```
void FWorldConditionQueryDefinitionDetails::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 38–52

```
40 Вызывает check(EditableConditionsProperty.IsValid())
43 Если (EditableConditionsProperty.IsValid())
45   Объявляет — const TSharedRef<FDetailArrayBuilder> Builder = MakeShareable(new FDetailArrayBuilder(EditableConditionsProperty.ToSharedRef(), /*InGenerateHeader*/ false, /*InDisplayResetToDefault*/ true, /*InDisplayElementNum*/ false));
46   Вызывает Builder->OnGenerateArrayElementWidget(FOnGenerateArrayElementWidget::CreateLambda([](TSharedRef<IPropertyHandle> PropertyHandle, int32 ArrayIndex, IDetailChildrenBuilder& ChildrenBuilder) { ChildrenBuilder.AddProperty(PropertyHandle); }))
50   Вызывает StructBuilder.AddCustomBuilder(Builder)
```

<a id="sym-794690"></a>

## FWorldConditionQueryDefinitionDetails::CustomizeChildren::__anona7fa11bc0102

Plugins/Runtime/WorldConditions/Source/WorldConditionsEditor/Private/Customizations/WorldConditionQueryDefinitionDetails.cpp, строка 47 · function

```
FWorldConditionQueryDefinitionDetails::CustomizeChildren::__anona7fa11bc0102(TSharedRef<IPropertyHandle> PropertyHandle, int32 ArrayIndex, IDetailChildrenBuilder& ChildrenBuilder)
```

Лямбда AST · строки 47–49

```
46 Захват лямбды — []
48 Вызывает ChildrenBuilder.AddProperty(PropertyHandle)
```

<a id="sym-794691"></a>

## FWorldConditionQueryDefinitionDetails::InitializeDefinition

Plugins/Runtime/WorldConditions/Source/WorldConditionsEditor/Private/Customizations/WorldConditionQueryDefinitionDetails.cpp, строка 54 · function

```
void FWorldConditionQueryDefinitionDetails::InitializeDefinition() const
```

AST · строки 54–93

```
56 Вызывает check(StructProperty)
58 Объявляет — TArray<void*> RawData;
59 Объявляет — TArray<UObject*> OuterObjects;
61 Вызывает StructProperty->AccessRawData(RawData)
62 Вызывает StructProperty->GetOuterObjects(OuterObjects)
65 Если (OuterObjects.Num() == 0)
67   Объявляет — TArray<UPackage*> OuterPackages;
68   Вызывает StructProperty->GetOuterPackages(OuterPackages)
69   Перебор — for (UPackage* Package : OuterPackages)
71     Если (UObject* Asset = Package->FindAssetInPackage())
73       Вызывает OuterObjects.Add(Asset)
77   Если (OuterObjects.Num() != RawData.Num())
79     Вызывает ensureMsgf(false, TEXT("Cannot edit World Condition Definition in this context, cannot find a valid outer object."))
80     Завершает вызов без значения
84 Вызывает check(RawData.Num() == OuterObjects.Num())
86 Цикл — for (int32 Index = 0; Index < RawData.Num(); Index++)
88   Если (FWorldConditionQueryDefinition* QueryDefinition = static_cast<FWorldConditionQueryDefinition*>(RawData[Index]))
90     Вызывает QueryDefinition->Initialize(OuterObjects[Index])
```

<a id="sym-794692"></a>

## FWorldConditionQueryDefinitionDetails::MakeInstance

Plugins/Runtime/WorldConditions/Source/WorldConditionsEditor/Private/Customizations/WorldConditionQueryDefinitionDetails.h, строка 18 · prototype

```
TSharedRef<IPropertyTypeCustomization> FWorldConditionQueryDefinitionDetails::MakeInstance()
```

[Разбор связанной реализации](symbols-0795.md#sym-794687)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-794693"></a>

## FWorldConditionQueryDefinitionDetails::CustomizeHeader

Plugins/Runtime/WorldConditions/Source/WorldConditionsEditor/Private/Customizations/WorldConditionQueryDefinitionDetails.h, строка 22 · prototype

```
void FWorldConditionQueryDefinitionDetails::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0795.md#sym-794688)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-794694"></a>

## FWorldConditionQueryDefinitionDetails::CustomizeChildren

Plugins/Runtime/WorldConditions/Source/WorldConditionsEditor/Private/Customizations/WorldConditionQueryDefinitionDetails.h, строка 23 · prototype

```
void FWorldConditionQueryDefinitionDetails::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0795.md#sym-794689)

<a id="sym-794695"></a>

## FWorldConditionQueryDefinitionDetails::InitializeDefinition

Plugins/Runtime/WorldConditions/Source/WorldConditionsEditor/Private/Customizations/WorldConditionQueryDefinitionDetails.h, строка 25 · prototype

```
void FWorldConditionQueryDefinitionDetails::InitializeDefinition() const
```

[Разбор связанной реализации](symbols-0795.md#sym-794691)

<a id="sym-794696"></a>

## FWorldConditionEditorStyle::Instance

Plugins/Runtime/WorldConditions/Source/WorldConditionsEditor/Private/WorldConditionEditorStyle.cpp, строка 10 · prototype

```
TUniquePtr<FWorldConditionEditorStyle> FWorldConditionEditorStyle::Instance(nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-794697"></a>

## FWorldConditionEditorStyle::FWorldConditionEditorStyle

Plugins/Runtime/WorldConditions/Source/WorldConditionsEditor/Private/WorldConditionEditorStyle.cpp, строка 13 · function

```
FWorldConditionEditorStyle::FWorldConditionEditorStyle()
```

AST · строки 13–55

```
13 Инициализирует — : FSlateStyleSet("WorldConditionEditorStyle")
15 Объявляет — const FTextBlockStyle& NormalText = FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("NormalText");
16 Объявляет — const FComboButtonStyle& ComboButtonStyle = FCoreStyle::Get().GetWidgetStyle<FComboButtonStyle>("ComboButton");
19 Объявляет — const FButtonStyle OperatorButton = FButtonStyle() .SetNormal(FSlateRoundedBoxBrush(FStyleColors::AccentGreen.GetSpecifiedColor().Desaturate(0.3f), 4.0f)) .SetHovered(FSlateRoundedBoxBrush(FStyleColors::AccentGreen.GetSpecifiedColor().Desaturate(0.2f), 4.0f)) .SetPressed(FSlateRoundedBoxBrush(FStyleColors::AccentGreen.GetSpecifiedColor().Desaturate(0.1f), 4.0f)) .SetNormalForeground(FStyleColors::Foreground) .SetHoveredForeground(FStyleColors::ForegroundHover) .SetPressedForeground(FStyleColors::ForegroundHover) .SetDisabledForeground(FStyleColors::ForegroundHover) .SetNormalPadding(FMargin(2, 2, 2, 2)) .SetPressedPadding(FMargin(2, 3, 2, 1));
30 Вызывает Set("Condition.Operator.ComboBox", FComboButtonStyle(ComboButtonStyle).SetButtonStyle(OperatorButton))
32 Вызывает Set("Condition.Operator", FTextBlockStyle(NormalText) .SetFont(FAppStyle::GetFontStyle(TEXT("PropertyWindow.BoldFont"))) .SetFontSize(7))
36 Вызывает Set("Condition.Parens", FTextBlockStyle(NormalText) .SetFont(FAppStyle::GetFontStyle(TEXT("PropertyWindow.NormalFont"))) .SetFontSize(12))
41 Объявляет — const FButtonStyle IndentButton = FButtonStyle() .SetNormal(FSlateRoundedBoxBrush(FLinearColor::Transparent, 2.0f)) .SetHovered(FSlateRoundedBoxBrush(FStyleColors::Background, 2.0f, FStyleColors::InputOutline, 1.0f)) .SetPressed(FSlateRoundedBoxBrush(FStyleColors::Background, 2.0f, FStyleColors::Hover, 1.0f)) .SetNormalForeground(FStyleColors::Transparent) .SetHoveredForeground(FStyleColors::Hover) .SetPressedForeground(FStyleColors::Foreground) .SetNormalPadding(FMargin(2, 2, 2, 2)) .SetPressedPadding(FMargin(2, 3, 2, 1));
51 Вызывает Set("Condition.Indent.ComboBox", FComboButtonStyle(ComboButtonStyle).SetButtonStyle(IndentButton))
54 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-794698"></a>

## FWorldConditionEditorStyle::~FWorldConditionEditorStyle

Plugins/Runtime/WorldConditions/Source/WorldConditionsEditor/Private/WorldConditionEditorStyle.cpp, строка 57 · function

```
FWorldConditionEditorStyle::~FWorldConditionEditorStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 57–60

```
59 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-794699"></a>

## FWorldConditionEditorStyle::Get

Plugins/Runtime/WorldConditions/Source/WorldConditionsEditor/Private/WorldConditionEditorStyle.cpp, строка 62 · function

```
FWorldConditionEditorStyle & FWorldConditionEditorStyle::Get()
```

Границы Ctags · строки 62–69

```
64 Если (!Instance.IsValid())
66   Записывает в Instance значение TUniquePtr<FWorldConditionEditorStyle>(new FWorldConditionEditorStyle)
68 Возвращает *(Instance.Get())
```

<a id="sym-794700"></a>

## FWorldConditionEditorStyle::Shutdown

Plugins/Runtime/WorldConditions/Source/WorldConditionsEditor/Private/WorldConditionEditorStyle.cpp, строка 71 · function

```
void FWorldConditionEditorStyle::Shutdown()
```

Передаёт управление Instance.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 71–74

```
73 Вызывает Instance.Reset()
```

<a id="sym-794701"></a>

## FWorldConditionEditorStyle::Get

Plugins/Runtime/WorldConditions/Source/WorldConditionsEditor/Private/WorldConditionEditorStyle.h, строка 12 · prototype

```
FWorldConditionEditorStyle & FWorldConditionEditorStyle::Get()
```

[Разбор связанной реализации](symbols-0795.md#sym-794699)

<a id="sym-794702"></a>

## FWorldConditionEditorStyle::Shutdown

Plugins/Runtime/WorldConditions/Source/WorldConditionsEditor/Private/WorldConditionEditorStyle.h, строка 13 · prototype

```
void FWorldConditionEditorStyle::Shutdown()
```

[Разбор связанной реализации](symbols-0795.md#sym-794700)

<a id="sym-794703"></a>

## FWorldConditionEditorStyle::FWorldConditionEditorStyle

Plugins/Runtime/WorldConditions/Source/WorldConditionsEditor/Private/WorldConditionEditorStyle.h, строка 17 · prototype

```
FWorldConditionEditorStyle::FWorldConditionEditorStyle()
```

[Разбор связанной реализации](symbols-0795.md#sym-794697)

<a id="sym-794704"></a>

## FWorldConditionsEditorModule::StartupModule

Plugins/Runtime/WorldConditions/Source/WorldConditionsEditor/Private/WorldConditionsEditorModule.cpp, строка 17 · prototype

```
void FWorldConditionsEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0795.md#sym-794707)

<a id="sym-794705"></a>

## FWorldConditionsEditorModule::ShutdownModule

Plugins/Runtime/WorldConditions/Source/WorldConditionsEditor/Private/WorldConditionsEditorModule.cpp, строка 18 · prototype

```
void FWorldConditionsEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0795.md#sym-794708)

<a id="sym-794706"></a>

## FWorldConditionsEditorModule::RegisterComponentVisualizer

Plugins/Runtime/WorldConditions/Source/WorldConditionsEditor/Private/WorldConditionsEditorModule.cpp, строка 20 · prototype

```
void FWorldConditionsEditorModule::RegisterComponentVisualizer(FName ComponentClassName,TSharedPtr<FComponentVisualizer> Visualizer)
```

Реализация для этой записи пока не установлена.

<a id="sym-794707"></a>

## FWorldConditionsEditorModule::StartupModule

Plugins/Runtime/WorldConditions/Source/WorldConditionsEditor/Private/WorldConditionsEditorModule.cpp, строка 26 · function

```
void FWorldConditionsEditorModule::StartupModule()
```

AST · строки 26–37

```
28 Вызывает FWorldConditionEditorStyle::Get()
31 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
32 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout("WorldConditionEditable", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FWorldConditionEditableDetails::MakeInstance))
33 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout("WorldConditionQueryDefinition", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FWorldConditionQueryDefinitionDetails::MakeInstance))
34 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout("WorldConditionContextDataRef", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FWorldConditionContextDataRefDetails::MakeInstance))
36 Вызывает PropertyModule.NotifyCustomizationModuleChanged()
```

<a id="sym-794708"></a>

## FWorldConditionsEditorModule::ShutdownModule

Plugins/Runtime/WorldConditions/Source/WorldConditionsEditor/Private/WorldConditionsEditorModule.cpp, строка 39 · function

```
void FWorldConditionsEditorModule::ShutdownModule()
```

AST · строки 39–51

```
42 Если (FModuleManager::Get().IsModuleLoaded("PropertyEditor"))
44   Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
45   Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout("WorldConditionEditable")
46   Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout("WorldConditionQueryDefinition")
47   Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout("WorldConditionContextDataRef")
50 Вызывает FWorldConditionEditorStyle::Shutdown()
```

<a id="sym-794709"></a>

## IWorldConditionsEditorModule::Get

Plugins/Runtime/WorldConditions/Source/WorldConditionsEditor/Public/WorldConditionsEditorModule.h, строка 21 · function

```
IWorldConditionsEditorModule & IWorldConditionsEditorModule::Get()
```

Границы Ctags · строки 21–24

```
23 Возвращает FModuleManager::LoadModuleChecked<IWorldConditionsEditorModule>("WorldConditionsEditor")
```

<a id="sym-794710"></a>

## IWorldConditionsEditorModule::IsAvailable

Plugins/Runtime/WorldConditions/Source/WorldConditionsEditor/Public/WorldConditionsEditorModule.h, строка 31 · function

```
bool IWorldConditionsEditorModule::IsAvailable()
```

AST · строки 31–34

```
33 Возвращает FModuleManager::Get().IsModuleLoaded("WorldConditionsEditor")
```

<a id="sym-794711"></a>

## FWorldConditionTest_Init::InstantTest

Plugins/Runtime/WorldConditions/Source/WorldConditionsTestSuite/Private/WorldConditionsTest.cpp, строка 18 · function

```
bool FWorldConditionTest_Init::InstantTest()
```

AST · строки 18–39

```
20 Объявляет — FWorldConditionQueryDefinition Definition;
21 Объявляет — const bool bInitialized = Definition.Initialize(&GetWorld(), UWorldConditionTestSchema::StaticClass(), { FWorldConditionEditable(0, EWorldConditionOperator::Copy, FConstStructView::Make(FWorldConditionTest())), FWorldConditionEditable(0, EWorldConditionOperator::And, FConstStructView::Make(FWorldConditionTest())), });
27 Вызывает AITEST_TRUE("Query definition should get initialized", bInitialized)
29 Объявляет — FWorldConditionQueryState State;
30 Вызывает State.Initialize(GetWorld(), Definition)
31 Вызывает AITEST_TRUE("Query state should get initialized", State.IsInitialized())
32 Вызывает AITEST_EQUAL("Query state should have 2 conditions", State.GetNumConditions(), 2)
33 Вызывает AITEST_EQUAL("Query state condition 1 operator should be And", State.GetItem(1).Operator, EWorldConditionOperator::And)
35 Вызывает State.Free()
36 Вызывает AITEST_EQUAL("Query state should have 0 conditions", State.GetNumConditions(), 0)
38 Возвращает true
```

<a id="sym-794712"></a>

## FWorldConditionTest_Eval::InstantTest

Plugins/Runtime/WorldConditions/Source/WorldConditionsTestSuite/Private/WorldConditionsTest.cpp, строка 45 · function

```
bool FWorldConditionTest_Eval::InstantTest()
```

AST · строки 45–74

```
47 Объявляет — FWorldConditionQuery Query;
48 Объявляет — const bool bInitialized = Query.DebugInitialize(&GetWorld(), UWorldConditionTestSchema::StaticClass(), { FWorldConditionEditable(0, EWorldConditionOperator::Copy, FConstStructView::Make(FWorldConditionTest(1))), FWorldConditionEditable(0, EWorldConditionOperator::And, FConstStructView::Make(FWorldConditionTest(1))) });
54 Вызывает AITEST_TRUE("Query should get initialized", bInitialized)
56 Объявляет — const FWorldConditionTestData TestData(1);
58 Объявляет — const UWorldConditionTestSchema* TestSchema = GetDefault<UWorldConditionTestSchema>();
59 Объявляет — FWorldConditionContextData ContextData(*TestSchema);
60 Объявляет — const bool bContextDataSet = ContextData.SetContextData(TestSchema->GetValueRef(), &TestData);
61 Вызывает AITEST_TRUE("Query context data should be set", bContextDataSet)
63 Объявляет — const bool bActivated = Query.Activate(GetWorld(), ContextData);
64 Вызывает AITEST_TRUE("Query should get activated", bActivated)
65 Вызывает AITEST_TRUE("Query should be active", Query.IsActive())
67 Объявляет — const bool bResult = Query.IsTrue(ContextData);
68 Вызывает AITEST_TRUE("Query result should be true", bResult)
70 Вызывает Query.Deactivate(ContextData)
71 Вызывает AITEST_FALSE("Query should not be active", Query.IsActive())
73 Возвращает true
```

<a id="sym-794713"></a>

## FWorldConditionTest_EvalInvert::InstantTest

Plugins/Runtime/WorldConditions/Source/WorldConditionsTestSuite/Private/WorldConditionsTest.cpp, строка 80 · function

```
bool FWorldConditionTest_EvalInvert::InstantTest()
```

AST · строки 80–109

```
82 Объявляет — FWorldConditionQuery Query;
83 Объявляет — const bool bInitialized = Query.DebugInitialize(&GetWorld(), UWorldConditionTestSchema::StaticClass(), { FWorldConditionEditable(0, EWorldConditionOperator::Copy, FConstStructView::Make(FWorldConditionTest(1))), FWorldConditionEditable(0, EWorldConditionOperator::And, /*bInvert*/true, FConstStructView::Make(FWorldConditionTest(0))) });
89 Вызывает AITEST_TRUE("Query should get initialized", bInitialized)
91 Объявляет — const FWorldConditionTestData TestData(1);
93 Объявляет — const UWorldConditionTestSchema* TestSchema = GetDefault<UWorldConditionTestSchema>();
94 Объявляет — FWorldConditionContextData ContextData(*TestSchema);
95 Объявляет — const bool bContextDataSet = ContextData.SetContextData(TestSchema->GetValueRef(), &TestData);
96 Вызывает AITEST_TRUE("Query context data should be set", bContextDataSet)
98 Объявляет — const bool bActivated = Query.Activate(GetWorld(), ContextData);
99 Вызывает AITEST_TRUE("Query should get activated", bActivated)
100 Вызывает AITEST_TRUE("Query should be active", Query.IsActive())
102 Объявляет — const bool bResult = Query.IsTrue(ContextData);
103 Вызывает AITEST_TRUE("Query result should be true", bResult)
105 Вызывает Query.Deactivate(ContextData)
106 Вызывает AITEST_FALSE("Query should not be active", Query.IsActive())
108 Возвращает true
```

<a id="sym-794714"></a>

## FWorldConditionTest_CachedEval::InstantTest

Plugins/Runtime/WorldConditions/Source/WorldConditionsTestSuite/Private/WorldConditionsTest.cpp, строка 115 · function

```
bool FWorldConditionTest_CachedEval::InstantTest()
```

AST · строки 115–162

```
117 Объявляет — FWorldConditionQuery Query;
118 Объявляет — const bool bInitialized = Query.DebugInitialize(&GetWorld(), UWorldConditionTestCachedSchema::StaticClass(), { FWorldConditionEditable(0, EWorldConditionOperator::Copy, FConstStructView::Make(FWorldConditionTestCached(1))), FWorldConditionEditable(0, EWorldConditionOperator::And, FConstStructView::Make(FWorldConditionTestCached(1))) });
124 Вызывает AITEST_TRUE("Query should get initialized", bInitialized)
126 Объявляет — FWorldConditionTestData TestData(1);
128 Объявляет — const UWorldConditionTestCachedSchema* TestSchema = GetDefault<UWorldConditionTestCachedSchema>();
129 Объявляет — FWorldConditionContextData ContextData(*TestSchema);
130 Объявляет — const bool bContextDataSet = ContextData.SetContextData(TestSchema->GetValueRef(), &TestData);
131 Вызывает AITEST_TRUE("Query context data should be set", bContextDataSet)
133 Объявляет — const bool bActivated = Query.Activate(GetWorld(), ContextData);
134 Вызывает AITEST_TRUE("Query should get activated", bActivated)
135 Вызывает AITEST_TRUE("Query should be active", Query.IsActive())
137 Объявляет — const bool bResult1 = Query.IsTrue(ContextData);
138 Вызывает AITEST_TRUE("Query result should be true", bResult1)
139 Вызывает AITEST_EQUAL("Test data should have been accessed 2 times", TestData.AccessCount, 2)
142 Объявляет — const bool bResult2 = Query.IsTrue(ContextData);
143 Вызывает AITEST_TRUE("Query result should be true", bResult2)
144 Вызывает AITEST_EQUAL("Test data should have been accessed 2 times", TestData.AccessCount, 2)
147 Записывает в TestData.Value значение 0
148 Если (TestData.ValueChanged.IsBound())
150   Вызывает TestData.ValueChanged.Broadcast()
154 Объявляет — const bool bResult3 = Query.IsTrue(ContextData);
155 Вызывает AITEST_FALSE("Query result should be false", bResult3)
156 Вызывает AITEST_EQUAL("Test data should have been accessed 4 times", TestData.AccessCount, 4)
158 Вызывает Query.Deactivate(ContextData)
159 Вызывает AITEST_FALSE("Query should not be active", Query.IsActive())
161 Возвращает true
```

<a id="sym-794715"></a>

## FWorldConditionTest_EvalComplex::InstantTest

Plugins/Runtime/WorldConditions/Source/WorldConditionsTestSuite/Private/WorldConditionsTest.cpp, строка 168 · function

```
bool FWorldConditionTest_EvalComplex::InstantTest()
```

AST · строки 168–205

```
170 Объявляет — FWorldConditionQuery Query;
171 Объявляет — const bool bInitialized = Query.DebugInitialize(&GetWorld(), UWorldConditionTestSchema::StaticClass(), { FWorldConditionEditable(/*Depth*/0, EWorldConditionOperator::Copy, FConstStructView::Make(FWorldConditionTest(0))), // if (A FWorldConditionEditable(/*Depth*/1, EWorldConditionOperator::Or, FConstStructView::Make(FWorldConditionTest(1))), // . || B) FWorldConditionEditable(/*Depth*/0, EWorldConditionOperator::And, FConstStructView::Make(FWorldConditionTest(1))), // && ( (C FWorldConditionEditable(/*Depth*/2, EWorldConditionOperator::And, FConstStructView::Make(FWorldConditionTest(1))), // . . && D) FWorldConditionEditable(/*Depth*/1, EWorldConditionOperator::Or, FConstStructView::Make(FWorldConditionTest(0))), // . || E) });
180 Вызывает AITEST_TRUE("Query should get initialized", bInitialized)
182 Объявляет — FWorldConditionTestData TestData(1);
184 Объявляет — const UWorldConditionTestSchema* TestSchema = GetDefault<UWorldConditionTestSchema>();
185 Объявляет — FWorldConditionContextData ContextData(*TestSchema);
186 Объявляет — const bool bContextDataSet = ContextData.SetContextData(TestSchema->GetValueRef(), &TestData);
187 Вызывает AITEST_TRUE("Query context data should be set", bContextDataSet)
189 Объявляет — const bool bActivated = Query.Activate(GetWorld(), ContextData);
190 Вызывает AITEST_TRUE("Query should get activated", bActivated)
191 Вызывает AITEST_TRUE("Query should be active", Query.IsActive())
193 Объявляет — const bool bResult1 = Query.IsTrue(ContextData);
194 Вызывает AITEST_TRUE("Query result1 should be true", bResult1)
196 Записывает в TestData.Value значение 0
198 Объявляет — const bool bResult2 = Query.IsTrue(ContextData);
199 Вызывает AITEST_TRUE("Query result2 should be true", bResult2)
201 Вызывает Query.Deactivate(ContextData)
202 Вызывает AITEST_FALSE("Query should not be active", Query.IsActive())
204 Возвращает true
```

<a id="sym-794716"></a>

## FWorldConditionTest_Empty::InstantTest

Plugins/Runtime/WorldConditions/Source/WorldConditionsTestSuite/Private/WorldConditionsTest.cpp, строка 211 · function

```
bool FWorldConditionTest_Empty::InstantTest()
```

AST · строки 211–235

```
213 Объявляет — FWorldConditionQuery Query;
214 Объявляет — const bool bInitialized = Query.DebugInitialize(&GetWorld(), UWorldConditionTestSchema::StaticClass(),{});
216 Вызывает AITEST_TRUE("Query should get initialized", bInitialized)
218 Объявляет — FWorldConditionTestData TestData(1);
219 Объявляет — const UWorldConditionTestSchema* TestSchema = GetDefault<UWorldConditionTestSchema>();
220 Объявляет — FWorldConditionContextData ContextData(*TestSchema);
221 Объявляет — const bool bContextDataSet = ContextData.SetContextData(TestSchema->GetValueRef(), &TestData);
222 Вызывает AITEST_TRUE("Query context data should be set", bContextDataSet)
224 Объявляет — const bool bActivated = Query.Activate(GetWorld(), ContextData);
225 Вызывает AITEST_TRUE("Query should get activated", bActivated)
226 Вызывает AITEST_TRUE("Query should be active", Query.IsActive())
228 Объявляет — const bool bResult1 = Query.IsTrue(ContextData);
229 Вызывает AITEST_TRUE("Query result1 should be true", bResult1)
231 Вызывает Query.Deactivate(ContextData)
232 Вызывает AITEST_FALSE("Query should not be active", Query.IsActive())
234 Возвращает true
```

<a id="sym-794717"></a>

## FWorldConditionTest_FailingActivate::InstantTest

Plugins/Runtime/WorldConditions/Source/WorldConditionsTestSuite/Private/WorldConditionsTest.cpp, строка 241 · function

```
bool FWorldConditionTest_FailingActivate::InstantTest()
```

AST · строки 241–273

```
243 Объявляет — FWorldConditionQuery Query;
244 Объявляет — const bool bInitialized = Query.DebugInitialize(&GetWorld(), UWorldConditionTestSchema::StaticClass(), { FWorldConditionEditable(0, EWorldConditionOperator::Copy, FConstStructView::Make(FWorldConditionTest(1))), FWorldConditionEditable(0, EWorldConditionOperator::And, FConstStructView::Make(FWorldConditionTest(1, false))) // this conditions fails to activate });
250 Вызывает AITEST_TRUE("Query should get initialized", bInitialized)
252 Объявляет — const FWorldConditionTestData TestData(1);
254 Объявляет — const UWorldConditionTestSchema* TestSchema = GetDefault<UWorldConditionTestSchema>();
255 Объявляет — FWorldConditionContextData ContextData(*TestSchema);
256 Объявляет — const bool bContextDataSet = ContextData.SetContextData(TestSchema->GetValueRef(), &TestData);
257 Вызывает AITEST_TRUE("Query context data should be set", bContextDataSet)
260 Вызывает LOG_SCOPE_VERBOSITY_OVERRIDE(LogWorldCondition, ELogVerbosity::Fatal)
261 Объявляет — const bool bActivated = Query.Activate(GetWorld(), ContextData);
262 Вызывает AITEST_FALSE("Query should not get activated", bActivated)
263 Вызывает AITEST_FALSE("Query should not be active", Query.IsActive())
266 Объявляет — const bool bResult = Query.IsTrue(ContextData);
267 Вызывает AITEST_FALSE("Query result should be false", bResult)
269 Вызывает Query.Deactivate(ContextData)
270 Вызывает AITEST_FALSE("Query should not be active", Query.IsActive())
272 Возвращает true
```

<a id="sym-794718"></a>

## FWorldConditionTest_Serialization::InstantTest

Plugins/Runtime/WorldConditions/Source/WorldConditionsTestSuite/Private/WorldConditionsTest.cpp, строка 279 · function

```
bool FWorldConditionTest_Serialization::InstantTest()
```

AST · строки 279–308

```
281 Объявляет — UWorldConditionOwnerClass* Owner = NewAutoDestroyObject<UWorldConditionOwnerClass>();
282 Объявляет — const bool bInitialized = Owner->Definition.Initialize(&GetWorld(), UWorldConditionTestSchema::StaticClass(), { FWorldConditionEditable(0, EWorldConditionOperator::Copy, FConstStructView::Make(FWorldConditionTest())), FWorldConditionEditable(0, EWorldConditionOperator::And, FConstStructView::Make(FWorldConditionTest())), });
288 Вызывает AITEST_TRUE("Query definition should get initialized", bInitialized)
289 Вызывает AITEST_EQUAL("Query successfully initialized definition should be valid", bInitialized, Owner->Definition.IsValid())
291 Объявляет — TArray<uint8> Data;
292 Объявляет — FMemoryWriter Writer(Data);
293 Объявляет — FObjectAndNameAsStringProxyArchive WriterProxy(Writer, /*bInLoadIfFindFails*/true);
294 Вызывает Owner->Serialize(WriterProxy)
297 Записывает в Owner значение NewAutoDestroyObject<UWorldConditionOwnerClass>()
299 Объявляет — FUObjectSerializeContext* SerializeContext = FUObjectThreadContext::Get().GetSerializeContext();
300 Объявляет — TGuardValue<UObject*> SerializedObjectScope(SerializeContext->SerializedObject, Owner);
301 Объявляет — FMemoryReader Reader(Data);
302 Объявляет — FObjectAndNameAsStringProxyArchive ReaderProxy(Reader, /*bInLoadIfFindFails*/true);
303 Вызывает Owner->Serialize(ReaderProxy)
305 Вызывает AITEST_TRUE("Query definition should be initialized after loading", Owner->Definition.IsValid())
307 Возвращает true
```

<a id="sym-794719"></a>

## FWorldConditionTest_SerializationInStruct::InstantTest

Plugins/Runtime/WorldConditions/Source/WorldConditionsTestSuite/Private/WorldConditionsTest.cpp, строка 317 · function

```
bool FWorldConditionTest_SerializationInStruct::InstantTest()
```

AST · строки 317–345

```
319 Объявляет — UWorldConditionOwnerClassWithNestedStruct* Owner = NewAutoDestroyObject<UWorldConditionOwnerClassWithNestedStruct>();
320 Объявляет — const bool bInitialized = Owner->Container.Definition.Initialize(&GetWorld(), UWorldConditionTestSchema::StaticClass(), { FWorldConditionEditable(0, EWorldConditionOperator::Copy, FConstStructView::Make(FWorldConditionTest())), FWorldConditionEditable(0, EWorldConditionOperator::And, FConstStructView::Make(FWorldConditionTest())), });
326 Вызывает AITEST_TRUE("Query definition should get initialized", bInitialized)
327 Вызывает AITEST_TRUE("Query definition should be valid before serialization", Owner->Container.Definition.IsValid())
329 Объявляет — TArray<uint8> Data;
330 Объявляет — FMemoryWriter Writer(Data);
331 Объявляет — FObjectAndNameAsStringProxyArchive WriterProxy(Writer, /*bInLoadIfFindFails*/true);
332 Вызывает Owner->Serialize(WriterProxy)
337 Записывает в Owner значение NewAutoDestroyObject<UWorldConditionOwnerClassWithNestedStruct>()
338 Объявляет — FMemoryReader Reader(Data);
339 Объявляет — FObjectAndNameAsStringProxyArchive ReaderProxy(Reader, /*bInLoadIfFindFails*/true);
340 Вызывает Owner->Serialize(ReaderProxy)
342 Вызывает AITEST_TRUE("Query definition nested in a struct should be linked after loading", Owner->Container.Definition.IsValid())
344 Возвращает true
```

<a id="sym-794720"></a>

## FWorldConditionTest_Description::InstantTest

Plugins/Runtime/WorldConditions/Source/WorldConditionsTestSuite/Private/WorldConditionsTest.cpp, строка 351 · function

```
bool FWorldConditionTest_Description::InstantTest()
```

AST · строки 351–384

```
353 Объявляет — TArray<FWorldConditionEditable> Conditions = { FWorldConditionEditable(/*Depth*/0, EWorldConditionOperator::Copy, FConstStructView::Make(FWorldConditionTest(0))), // if (A FWorldConditionEditable(/*Depth*/1, EWorldConditionOperator::Or, FConstStructView::Make(FWorldConditionTest(1))), // . || B) FWorldConditionEditable(/*Depth*/0, EWorldConditionOperator::And, FConstStructView::Make(FWorldConditionTest(1))), // && ( (C FWorldConditionEditable(/*Depth*/2, EWorldConditionOperator::And, FConstStructView::Make(FWorldConditionTest(1))), // . . && D) FWorldConditionEditable(/*Depth*/1, EWorldConditionOperator::Or, FConstStructView::Make(FWorldConditionTest(0))), // . || E) };
361 Объявляет — FWorldConditionQueryDefinition Definition;
362 Объявляет — const bool bInitialized = Definition.Initialize(&GetWorld(), UWorldConditionTestSchema::StaticClass(), Conditions);
363 Вызывает AITEST_TRUE("Query definition should get initialized", bInitialized)
365 Объявляет — auto GetDescriptionString = [](const FWorldConditionEditable& EditableCondition) { const FWorldConditionTest& Condition = EditableCondition.Condition.Get<const FWorldConditionTest>(); return Condition.GetDescription().ToString(); };
371 Объявляет — const FString Expected = TEXT("IF ([") + GetDescriptionString(Conditions[0]) + TEXT("] OR [") + GetDescriptionString(Conditions[1]) + TEXT("]) AND (([") + GetDescriptionString(Conditions[2]) + TEXT("] AND [") + GetDescriptionString(Conditions[3]) + TEXT("]) OR [") + GetDescriptionString(Conditions[4]) + TEXT("])");
379 Объявляет — const FText Desc = Definition.GetDescription();
381 Вызывает AITEST_EQUAL("Query text shold match expected result.", Desc.ToString(), Expected)
383 Возвращает true
```

<a id="sym-794721"></a>

## FWorldConditionTest_Description::InstantTest::__anonc7d624520102

Plugins/Runtime/WorldConditions/Source/WorldConditionsTestSuite/Private/WorldConditionsTest.cpp, строка 366 · function

```
FWorldConditionTest_Description::InstantTest::__anonc7d624520102(const FWorldConditionEditable& EditableCondition)
```

Лямбда AST · строки 366–369

```
365 Захват лямбды — []
367 Объявляет — const FWorldConditionTest& Condition = EditableCondition.Condition.Get<const FWorldConditionTest>();
368 Возвращает Condition.GetDescription().ToString()
```

<a id="sym-794722"></a>

## FWorldConditionTestData::FWorldConditionTestData

Plugins/Runtime/WorldConditions/Source/WorldConditionsTestSuite/Public/WorldConditionTestTypes.h, строка 14 · prototype

```
FWorldConditionTestData::FWorldConditionTestData()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-794723"></a>

## FWorldConditionTestData::FWorldConditionTestData

Plugins/Runtime/WorldConditions/Source/WorldConditionsTestSuite/Public/WorldConditionTestTypes.h, строка 15 · function

```
FWorldConditionTestData::FWorldConditionTestData(const int32 InValue)
```

AST · строки 15–15

```
15 Инициализирует — : Value(InValue)
15 Пустое тело функции.
```

<a id="sym-794724"></a>

## UWorldConditionTestSchema::UWorldConditionTestSchema

Plugins/Runtime/WorldConditions/Source/WorldConditionsTestSuite/Public/WorldConditionTestTypes.h, строка 28 · function

```
UWorldConditionTestSchema::UWorldConditionTestSchema(const FObjectInitializer & ObjectInitializer)
```

AST · строки 28–33

```
29 Инициализирует — : Super(ObjectInitializer)
31 Записывает в ActorRef значение AddContextDataDesc(TEXT("Actor"), AActor::StaticClass(), EWorldConditionContextDataType::Persistent)
32 Записывает в ValueRef значение AddContextDataDesc(TEXT("Value"), FWorldConditionTestData::StaticStruct(), EWorldConditionContextDataType::Dynamic)
```

<a id="sym-794725"></a>

## UWorldConditionTestSchema::IsStructAllowed

Plugins/Runtime/WorldConditions/Source/WorldConditionsTestSuite/Public/WorldConditionTestTypes.h, строка 35 · function

```
bool UWorldConditionTestSchema::IsStructAllowed(const UScriptStruct * InScriptStruct) const
```

AST · строки 35–38

```
37 Возвращает InScriptStruct && InScriptStruct->IsChildOf(TBaseStructure<FWorldConditionBase>::Get())
```

<a id="sym-794726"></a>

## UWorldConditionTestSchema::GetActorRef

Plugins/Runtime/WorldConditions/Source/WorldConditionsTestSuite/Public/WorldConditionTestTypes.h, строка 40 · function

```
FWorldConditionContextDataRef UWorldConditionTestSchema::GetActorRef() const
```

AST · строки 40–40

```
40 Возвращает ActorRef
```

<a id="sym-794727"></a>

## UWorldConditionTestSchema::GetValueRef

Plugins/Runtime/WorldConditions/Source/WorldConditionsTestSuite/Public/WorldConditionTestTypes.h, строка 41 · function

```
FWorldConditionContextDataRef UWorldConditionTestSchema::GetValueRef() const
```

AST · строки 41–41

```
41 Возвращает ValueRef
```

<a id="sym-794728"></a>

## UWorldConditionTestCachedSchema::UWorldConditionTestCachedSchema

Plugins/Runtime/WorldConditions/Source/WorldConditionsTestSuite/Public/WorldConditionTestTypes.h, строка 55 · function

```
UWorldConditionTestCachedSchema::UWorldConditionTestCachedSchema(const FObjectInitializer & ObjectInitializer)
```

AST · строки 55–59

```
56 Инициализирует — : Super(ObjectInitializer)
58 Записывает в ValueRef значение AddContextDataDesc(TEXT("Value"), FWorldConditionTestData::StaticStruct(), EWorldConditionContextDataType::Persistent)
```

<a id="sym-794729"></a>

## UWorldConditionTestCachedSchema::IsStructAllowed

Plugins/Runtime/WorldConditions/Source/WorldConditionsTestSuite/Public/WorldConditionTestTypes.h, строка 61 · function

```
bool UWorldConditionTestCachedSchema::IsStructAllowed(const UScriptStruct * InScriptStruct) const
```

AST · строки 61–64

```
63 Возвращает InScriptStruct && InScriptStruct->IsChildOf(TBaseStructure<FWorldConditionBase>::Get())
```

<a id="sym-794730"></a>

## UWorldConditionTestCachedSchema::GetValueRef

Plugins/Runtime/WorldConditions/Source/WorldConditionsTestSuite/Public/WorldConditionTestTypes.h, строка 66 · function

```
FWorldConditionContextDataRef UWorldConditionTestCachedSchema::GetValueRef() const
```

AST · строки 66–66

```
66 Возвращает ValueRef
```

<a id="sym-794731"></a>

## FWorldConditionTest::FWorldConditionTest

Plugins/Runtime/WorldConditions/Source/WorldConditionsTestSuite/Public/WorldConditionTestTypes.h, строка 78 · prototype

```
FWorldConditionTest::FWorldConditionTest()
```

Явное объявление · строки 78–78

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-794732"></a>

## FWorldConditionTest::FWorldConditionTest

Plugins/Runtime/WorldConditions/Source/WorldConditionsTestSuite/Public/WorldConditionTestTypes.h, строка 79 · function

```
FWorldConditionTest::FWorldConditionTest(const int32 InTestValue,const bool bInActivateResult=true)
```

AST · строки 79–79

```
79 Инициализирует — : TestValue(InTestValue), bActivateResult(bInActivateResult)
79 Пустое тело функции.
```

<a id="sym-794733"></a>

## FWorldConditionTest::GetRuntimeStateType

Plugins/Runtime/WorldConditions/Source/WorldConditionsTestSuite/Public/WorldConditionTestTypes.h, строка 81 · function

```
TObjectPtr<const UStruct> * FWorldConditionTest::GetRuntimeStateType() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 81–81

```
81 Возвращает nullptr
```

<a id="sym-794734"></a>

## FWorldConditionTest::Initialize

Plugins/Runtime/WorldConditions/Source/WorldConditionsTestSuite/Public/WorldConditionTestTypes.h, строка 83 · function

```
bool FWorldConditionTest::Initialize(const UWorldConditionSchema & Schema)
```

AST · строки 83–93

```
85 Объявляет — const UWorldConditionTestSchema* TestSchema = Cast<UWorldConditionTestSchema>(&Schema);
86 Если (TestSchema == nullptr)
88   Возвращает false
90 Записывает в ValueRef значение TestSchema->GetValueRef()
91 Записывает в bCanCacheResult значение false
92 Возвращает true
```

<a id="sym-794735"></a>

## FWorldConditionTest::Activate

Plugins/Runtime/WorldConditions/Source/WorldConditionsTestSuite/Public/WorldConditionTestTypes.h, строка 95 · function

```
bool FWorldConditionTest::Activate(const FWorldConditionContext & Context) const
```

AST · строки 95–98

```
97 Возвращает bActivateResult
```

<a id="sym-794736"></a>

## FWorldConditionTest::IsTrue

Plugins/Runtime/WorldConditions/Source/WorldConditionsTestSuite/Public/WorldConditionTestTypes.h, строка 100 · function

```
FWorldConditionResult FWorldConditionTest::IsTrue(const FWorldConditionContext & Context) const
```

AST · строки 100–111

```
102 Объявляет — FWorldConditionResult Result(EWorldConditionResultValue::IsFalse, bCanCacheResult);
103 Если (const FWorldConditionTestData* TestData = Context.GetContextDataPtr<FWorldConditionTestData>(ValueRef))
105   Если (TestData->Value == TestValue)
107     Записывает в Result.Value значение EWorldConditionResultValue::IsTrue
110 Возвращает Result
```

<a id="sym-794737"></a>

## FWorldConditionTest::Deactivate

Plugins/Runtime/WorldConditions/Source/WorldConditionsTestSuite/Public/WorldConditionTestTypes.h, строка 113 · function

```
void FWorldConditionTest::Deactivate(const FWorldConditionContext & Context) const
```

AST · строки 113–115

```
114 Пустое тело функции.
```

<a id="sym-794738"></a>

## FWorldConditionTest::GetDescription

Plugins/Runtime/WorldConditions/Source/WorldConditionsTestSuite/Public/WorldConditionTestTypes.h, строка 117 · function

```
FText FWorldConditionTest::GetDescription() const
```

AST · строки 117–120

```
119 Возвращает FText::Format(FText::FromString(TEXT("Value == {0}")), FText::AsNumber(TestValue))
```

<a id="sym-794739"></a>

## FWorldConditionTestCached::FWorldConditionTestCached

Plugins/Runtime/WorldConditions/Source/WorldConditionsTestSuite/Public/WorldConditionTestTypes.h, строка 144 · prototype

```
FWorldConditionTestCached::FWorldConditionTestCached()
```

Явное объявление · строки 144–144

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-794740"></a>

## FWorldConditionTestCached::FWorldConditionTestCached

Plugins/Runtime/WorldConditions/Source/WorldConditionsTestSuite/Public/WorldConditionTestTypes.h, строка 145 · function

```
FWorldConditionTestCached::FWorldConditionTestCached(const int32 InTestValue)
```

AST · строки 145–145

```
145 Инициализирует — : TestValue(InTestValue)
145 Пустое тело функции.
```

<a id="sym-794741"></a>

## FWorldConditionTestCached::GetRuntimeStateType

Plugins/Runtime/WorldConditions/Source/WorldConditionsTestSuite/Public/WorldConditionTestTypes.h, строка 149 · function

```
TObjectPtr<const UStruct> * FWorldConditionTestCached::GetRuntimeStateType() const
```

AST · строки 149–153

```
151 Объявляет — static TObjectPtr<const UStruct> Ptr{FStateType::StaticStruct()};
152 Возвращает &Ptr
```

<a id="sym-794742"></a>

## FWorldConditionTestCached::Initialize

Plugins/Runtime/WorldConditions/Source/WorldConditionsTestSuite/Public/WorldConditionTestTypes.h, строка 155 · function

```
bool FWorldConditionTestCached::Initialize(const UWorldConditionSchema & Schema)
```

AST · строки 155–167

```
157 Объявляет — const UWorldConditionTestCachedSchema* TestSchema = Cast<UWorldConditionTestCachedSchema>(&Schema);
158 Если (TestSchema == nullptr)
160   Возвращает false
162 Записывает в ValueRef значение TestSchema->GetValueRef()
164 Записывает в bCanCacheResult значение Schema.GetContextDataTypeByRef(ValueRef) == EWorldConditionContextDataType::Persistent
166 Возвращает true
```

<a id="sym-794743"></a>

## FWorldConditionTestCached::Activate

Plugins/Runtime/WorldConditions/Source/WorldConditionsTestSuite/Public/WorldConditionTestTypes.h, строка 169 · function

```
bool FWorldConditionTestCached::Activate(const FWorldConditionContext & Context) const
```

AST · строки 169–188

```
171 Если (Context.GetContextDataType(ValueRef) == EWorldConditionContextDataType::Persistent)
173   Если (const FWorldConditionTestData* TestData = Context.GetContextDataPtr<FWorldConditionTestData>(ValueRef))
175     Объявляет — FStateType& State = Context.GetState(*this);
176     Объявляет — FWorldConditionTestData* MutableTestData = const_cast<FWorldConditionTestData*>(TestData);
177     Записывает в State.DelegateHandle значение MutableTestData->ValueChanged.AddLambda([InvalidationHandle = Context.GetInvalidationHandle(*this)]() { InvalidationHandle.InvalidateResult(); })
182     Возвращает true
184   Возвращает false
187 Возвращает true
```

<a id="sym-794744"></a>

## FWorldConditionTestCached::Activate::__anon927d9d1d0102

Plugins/Runtime/WorldConditions/Source/WorldConditionsTestSuite/Public/WorldConditionTestTypes.h, строка 178 · function

```
FWorldConditionTestCached::Activate::__anon927d9d1d0102()
```

Лямбда AST · строки 178–180

```
177 Захват лямбды — [InvalidationHandle = Context.GetInvalidationHandle(*this)]
179 Вызывает InvalidationHandle.InvalidateResult()
```

<a id="sym-794745"></a>

## FWorldConditionTestCached::IsTrue

Plugins/Runtime/WorldConditions/Source/WorldConditionsTestSuite/Public/WorldConditionTestTypes.h, строка 190 · function

```
FWorldConditionResult FWorldConditionTestCached::IsTrue(const FWorldConditionContext & Context) const
```

AST · строки 190–203

```
192 Объявляет — FWorldConditionResult Result(EWorldConditionResultValue::IsFalse, bCanCacheResult);
193 Если (const FWorldConditionTestData* TestData = Context.GetContextDataPtr<FWorldConditionTestData>(ValueRef))
195   Объявляет — FWorldConditionTestData* MutableTestData = const_cast<FWorldConditionTestData*>(TestData);
196   Операция — MutableTestData->AccessCount++
197   Если (TestData->Value == TestValue)
199     Записывает в Result.Value значение EWorldConditionResultValue::IsTrue
202 Возвращает Result
```

<a id="sym-794746"></a>

## FWorldConditionTestCached::Deactivate

Plugins/Runtime/WorldConditions/Source/WorldConditionsTestSuite/Public/WorldConditionTestTypes.h, строка 205 · function

```
void FWorldConditionTestCached::Deactivate(const FWorldConditionContext & Context) const
```

AST · строки 205–217

```
207 Объявляет — FStateType& State = Context.GetState(*this);
208 Если (State.DelegateHandle.IsValid())
210   Если (const FWorldConditionTestData* TestData = Context.GetContextDataPtr<FWorldConditionTestData>(ValueRef))
212     Объявляет — FWorldConditionTestData* MutableTestData = const_cast<FWorldConditionTestData*>(TestData);
213     Вызывает MutableTestData->ValueChanged.Remove(State.DelegateHandle)
214     Вызывает State.DelegateHandle.Reset()
```

<a id="sym-794747"></a>

## IWorldConditionsTestSuiteModule::Get

Plugins/Runtime/WorldConditions/Source/WorldConditionsTestSuite/Public/WorldConditionsTestSuiteModule.h, строка 21 · function

```
IWorldConditionsTestSuiteModule & IWorldConditionsTestSuiteModule::Get()
```

Границы Ctags · строки 21–24

```
23 Возвращает FModuleManager::LoadModuleChecked<IWorldConditionsTestSuiteModule>("WorldConditionsTestSuite")
```

<a id="sym-794748"></a>

## IWorldConditionsTestSuiteModule::IsAvailable

Plugins/Runtime/WorldConditions/Source/WorldConditionsTestSuite/Public/WorldConditionsTestSuiteModule.h, строка 31 · function

```
bool IWorldConditionsTestSuiteModule::IsAvailable()
```

AST · строки 31–34

```
33 Возвращает FModuleManager::Get().IsModuleLoaded("WorldConditionsTestSuite")
```

<a id="sym-794749"></a>

## UE::XRScribe::ReadXrTypeList

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPIDecoder.cpp, строка 11 · function

```
int32 UE::XRScribe::ReadXrTypeList(const FOpenXRAPIPacketBase & Packet,int32 OffsetToListData,uint32 TypeCount,XrType * DstTypeList)
```

AST · строки 11–21

```
13 Объявляет — const uint8* const PacketBaseAddress = reinterpret_cast<const uint8*>(&Packet);
14 Объявляет — const uint8* const PropertiesBaseAddress = PacketBaseAddress + OffsetToListData;
16 Объявляет — const int32 ListBytes = static_cast<int32>(TypeCount * sizeof(XrType));
18 Вызывает FMemory::Memcpy(static_cast<void*>(DstTypeList), PropertiesBaseAddress, ListBytes)
20 Возвращает ListBytes
```

<a id="sym-794750"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::FOpenXRCaptureDecoder

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPIDecoder.cpp, строка 23 · function

```
UE::XRScribe::FOpenXRCaptureDecoder::FOpenXRCaptureDecoder()
```

AST · строки 23–92

```
25 Перебор — for (ApiDecodeFn& Fn : DecodeFnTable)
27   Записывает в Fn значение nullptr
30 Записывает в DecodeFnTable[(uint32)EOpenXRAPIPacketId::EnumerateApiLayerProperties] значение &FOpenXRCaptureDecoder::DecodeEnumerateApiLayerProperties
31 Записывает в DecodeFnTable[(uint32)EOpenXRAPIPacketId::EnumerateInstanceExtensionProperties] значение &FOpenXRCaptureDecoder::DecodeEnumerateInstanceExtensionProperties
32 Записывает в DecodeFnTable[(uint32)EOpenXRAPIPacketId::CreateInstance] значение &FOpenXRCaptureDecoder::DecodeCreateInstance
33 Записывает в DecodeFnTable[(uint32)EOpenXRAPIPacketId::DestroyInstance] значение &FOpenXRCaptureDecoder::DecodeDestroyInstance
34 Записывает в DecodeFnTable[(uint32)EOpenXRAPIPacketId::GetInstanceProperties] значение &FOpenXRCaptureDecoder::DecodeGetInstanceProperties
35 Записывает в DecodeFnTable[(uint32)EOpenXRAPIPacketId::PollEvent] значение nullptr
36 Записывает в DecodeFnTable[(uint32)EOpenXRAPIPacketId::ResultToString] значение nullptr
37 Записывает в DecodeFnTable[(uint32)EOpenXRAPIPacketId::StructureTypeToString] значение nullptr
38 Записывает в DecodeFnTable[(uint32)EOpenXRAPIPacketId::GetSystem] значение &FOpenXRCaptureDecoder::DecodeGetSystem
39 Записывает в DecodeFnTable[(uint32)EOpenXRAPIPacketId::GetSystemProperties] значение &FOpenXRCaptureDecoder::DecodeGetSystemProperties
40 Записывает в DecodeFnTable[(uint32)EOpenXRAPIPacketId::EnumerateEnvironmentBlendModes] значение &FOpenXRCaptureDecoder::DecodeEnumerateEnvironmentBlendModes
41 Записывает в DecodeFnTable[(uint32)EOpenXRAPIPacketId::CreateSession] значение &FOpenXRCaptureDecoder::DecodeCreateSession
42 Записывает в DecodeFnTable[(uint32)EOpenXRAPIPacketId::DestroySession] значение &FOpenXRCaptureDecoder::DecodeDestroySession
43 Записывает в DecodeFnTable[(uint32)EOpenXRAPIPacketId::EnumerateReferenceSpaces] значение &FOpenXRCaptureDecoder::DecodeEnumerateReferenceSpaces
44 Записывает в DecodeFnTable[(uint32)EOpenXRAPIPacketId::CreateReferenceSpace] значение &FOpenXRCaptureDecoder::DecodeCreateReferenceSpace
45 Записывает в DecodeFnTable[(uint32)EOpenXRAPIPacketId::GetReferenceSpaceBoundsRect] значение &FOpenXRCaptureDecoder::DecodeGetReferenceSpaceBoundsRect
46 Записывает в DecodeFnTable[(uint32)EOpenXRAPIPacketId::CreateActionSpace] значение &FOpenXRCaptureDecoder::DecodeCreateActionSpace
47 Записывает в DecodeFnTable[(uint32)EOpenXRAPIPacketId::LocateSpace] значение &FOpenXRCaptureDecoder::DecodeLocateSpace
48 Записывает в DecodeFnTable[(uint32)EOpenXRAPIPacketId::DestroySpace] значение &FOpenXRCaptureDecoder::DecodeDestroySpace
49 Записывает в DecodeFnTable[(uint32)EOpenXRAPIPacketId::EnumerateViewConfigurations] значение &FOpenXRCaptureDecoder::DecodeEnumerateViewConfigurations
50 Записывает в DecodeFnTable[(uint32)EOpenXRAPIPacketId::GetViewConfigurationProperties] значение &FOpenXRCaptureDecoder::DecodeGetViewConfigurationProperties
51 Записывает в DecodeFnTable[(uint32)EOpenXRAPIPacketId::EnumerateViewConfigurationViews] значение &FOpenXRCaptureDecoder::DecodeEnumerateViewConfigurationViews
52 Записывает в DecodeFnTable[(uint32)EOpenXRAPIPacketId::EnumerateSwapchainFormats] значение &FOpenXRCaptureDecoder::DecodeEnumerateSwapchainFormats
53 Записывает в DecodeFnTable[(uint32)EOpenXRAPIPacketId::CreateSwapchain] значение &FOpenXRCaptureDecoder::DecodeCreateSwapchain
54 Записывает в DecodeFnTable[(uint32)EOpenXRAPIPacketId::DestroySwapchain] значение &FOpenXRCaptureDecoder::DecodeDestroySwapchain
55 Записывает в DecodeFnTable[(uint32)EOpenXRAPIPacketId::EnumerateSwapchainImages] значение &FOpenXRCaptureDecoder::DecodeEnumerateSwapchainImages
56 Записывает в DecodeFnTable[(uint32)EOpenXRAPIPacketId::AcquireSwapchainImage] значение &FOpenXRCaptureDecoder::DecodeAcquireSwapchainImage
57 Записывает в DecodeFnTable[(uint32)EOpenXRAPIPacketId::WaitSwapchainImage] значение &FOpenXRCaptureDecoder::DecodeWaitSwapchainImage
58 Записывает в DecodeFnTable[(uint32)EOpenXRAPIPacketId::ReleaseSwapchainImage] значение &FOpenXRCaptureDecoder::DecodeReleaseSwapchainImage
59 Записывает в DecodeFnTable[(uint32)EOpenXRAPIPacketId::BeginSession] значение &FOpenXRCaptureDecoder::DecodeBeginSession
60 Записывает в DecodeFnTable[(uint32)EOpenXRAPIPacketId::EndSession] значение &FOpenXRCaptureDecoder::DecodeEndSession
61 Записывает в DecodeFnTable[(uint32)EOpenXRAPIPacketId::RequestExitSession] значение &FOpenXRCaptureDecoder::DecodeRequestExitSession
62 Записывает в DecodeFnTable[(uint32)EOpenXRAPIPacketId::WaitFrame] значение &FOpenXRCaptureDecoder::DecodeWaitFrame
63 Записывает в DecodeFnTable[(uint32)EOpenXRAPIPacketId::BeginFrame] значение &FOpenXRCaptureDecoder::DecodeBeginFrame
64 Записывает в DecodeFnTable[(uint32)EOpenXRAPIPacketId::EndFrame] значение &FOpenXRCaptureDecoder::DecodeEndFrame
65 Записывает в DecodeFnTable[(uint32)EOpenXRAPIPacketId::LocateViews] значение &FOpenXRCaptureDecoder::DecodeLocateViews
66 Записывает в DecodeFnTable[(uint32)EOpenXRAPIPacketId::StringToPath] значение &FOpenXRCaptureDecoder::DecodeStringToPath
67 Записывает в DecodeFnTable[(uint32)EOpenXRAPIPacketId::PathToString] значение &FOpenXRCaptureDecoder::DecodePathToString
68 Записывает в DecodeFnTable[(uint32)EOpenXRAPIPacketId::CreateActionSet] значение &FOpenXRCaptureDecoder::DecodeCreateActionSet
69 Записывает в DecodeFnTable[(uint32)EOpenXRAPIPacketId::DestroyActionSet] значение &FOpenXRCaptureDecoder::DecodeDestroyActionSet
70 Записывает в DecodeFnTable[(uint32)EOpenXRAPIPacketId::CreateAction] значение &FOpenXRCaptureDecoder::DecodeCreateAction
71 Записывает в DecodeFnTable[(uint32)EOpenXRAPIPacketId::DestroyAction] значение &FOpenXRCaptureDecoder::DecodeDestroyAction
72 Записывает в DecodeFnTable[(uint32)EOpenXRAPIPacketId::SuggestInteractionProfileBindings] значение &FOpenXRCaptureDecoder::DecodeSuggestInteractionProfileBindings
73 Записывает в DecodeFnTable[(uint32)EOpenXRAPIPacketId::AttachSessionActionSets] значение &FOpenXRCaptureDecoder::DecodeAttachSessionActionSets
74 Записывает в DecodeFnTable[(uint32)EOpenXRAPIPacketId::GetCurrentInteractionProfile] значение &FOpenXRCaptureDecoder::DecodeGetCurrentInteractionProfile
75 Записывает в DecodeFnTable[(uint32)EOpenXRAPIPacketId::GetActionStateBoolean] значение &FOpenXRCaptureDecoder::DecodeGetActionStateBoolean
76 Записывает в DecodeFnTable[(uint32)EOpenXRAPIPacketId::GetActionStateFloat] значение &FOpenXRCaptureDecoder::DecodeGetActionStateFloat
77 Записывает в DecodeFnTable[(uint32)EOpenXRAPIPacketId::GetActionStateVector2F] значение &FOpenXRCaptureDecoder::DecodeGetActionStateVector2f
78 Записывает в DecodeFnTable[(uint32)EOpenXRAPIPacketId::GetActionStatePose] значение &FOpenXRCaptureDecoder::DecodeGetActionStatePose
79 Записывает в DecodeFnTable[(uint32)EOpenXRAPIPacketId::SyncActions] значение &FOpenXRCaptureDecoder::DecodeSyncActions
80 Записывает в DecodeFnTable[(uint32)EOpenXRAPIPacketId::EnumerateBoundSourcesForAction] значение nullptr
81 Записывает в DecodeFnTable[(uint32)EOpenXRAPIPacketId::GetInputSourceLocalizedName] значение nullptr
82 Записывает в DecodeFnTable[(uint32)EOpenXRAPIPacketId::ApplyHapticFeedback] значение &FOpenXRCaptureDecoder::DecodeApplyHapticFeedback
83 Записывает в DecodeFnTable[(uint32)EOpenXRAPIPacketId::StopHapticFeedback] значение &FOpenXRCaptureDecoder::DecodeStopHapticFeedback
84 Записывает в DecodeFnTable[(uint32)EOpenXRAPIPacketId::InitializeLoaderKHR] значение &FOpenXRCaptureDecoder::DecodeInitializeLoaderKHR
85 Записывает в DecodeFnTable[(uint32)EOpenXRAPIPacketId::GetVisibilityMaskKHR] значение &FOpenXRCaptureDecoder::DecodeGetVisibilityMaskKHR
86 Ветка препроцессора — #if defined(XR_USE_GRAPHICS_API_D3D11)
87   Записывает в DecodeFnTable[(uint32)EOpenXRAPIPacketId::GetD3D11GraphicsRequirementsKHR] значение &FOpenXRCaptureDecoder::DecodeGetD3D11GraphicsRequirementsKHR
89 Ветка препроцессора — #if defined(XR_USE_GRAPHICS_API_D3D12)
90   Записывает в DecodeFnTable[(uint32)EOpenXRAPIPacketId::GetD3D12GraphicsRequirementsKHR] значение &FOpenXRCaptureDecoder::DecodeGetD3D12GraphicsRequirementsKHR
```

<a id="sym-794751"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::~FOpenXRCaptureDecoder

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPIDecoder.cpp, строка 94 · function

```
UE::XRScribe::FOpenXRCaptureDecoder::~FOpenXRCaptureDecoder()
```

AST · строки 94–94

```
94 Пустое тело функции.
```

<a id="sym-794752"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::DecodeDataFromMemory

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPIDecoder.cpp, строка 96 · function

```
bool UE::XRScribe::FOpenXRCaptureDecoder::DecodeDataFromMemory()
```

AST с фрагментами · строки 96–135

```
98 Объявляет — const int64 NumBytes = EncodedData.Num();
99 Объявляет — int64 CurByteIndex = 0;
100 Объявляет — int64 CurPacketIndex = 0;
102 Цикл с условием — while (CurByteIndex < NumBytes)
104   Объявляет — const FOpenXRAPIPacketBase* NextPacket = reinterpret_cast<const FOpenXRAPIPacketBase*>(&EncodedData[CurByteIndex]);
106   Если (NextPacket->Padding0 != FOpenXRAPIPacketBase::MagicPacketByte)
108     Вызывает UE_LOGF(LogXRScribeEmulate, Error, "Encountered invalid magic byte in packet %lld while decoding capture", CurPacketIndex)
109     Возвращает false
112   Если (NextPacket->ApiId < EOpenXRAPIPacketId::EnumerateApiLayerProperties || NextPacket->ApiId > EOpenXRAPIPacketId::NumValidAPIPacketIds)
114     Вызывает UE_LOGF(LogXRScribeEmulate, Error, "Encountered invalid API ID in packet %lld while decoding capture", CurPacketIndex)
115     Возвращает false
118   Вызывает check(DecodeFnTable[(uint32)NextPacket->ApiId] != nullptr)
121   Объявляет — const bool bValid = (this->*DecodeFnTable[(uint32)NextPacket->ApiId])(*NextPacket);
122   Если (!bValid)
124     Вызывает UE_LOGF(LogXRScribeEmulate, Error, "Encountered invalid XrResult in packet %lld while decoding capture", CurPacketIndex)
125     Возвращает false
128   Записывает в CurByteIndex значение EncodedData.Tell()
129   Операция — CurPacketIndex++
132 Вызывает check(CurByteIndex == NumBytes)
134 Возвращает true
```

<a id="sym-794753"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::DecodeEnumerateApiLayerProperties

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPIDecoder.cpp, строка 140 · function

```
bool UE::XRScribe::FOpenXRCaptureDecoder::DecodeEnumerateApiLayerProperties(const FOpenXRAPIPacketBase & BasePacket)
```

AST · строки 140–159

```
142 Вызывает check(BasePacket.ApiId == EOpenXRAPIPacketId::EnumerateApiLayerProperties)
144 Если (BasePacket.Result != XR_SUCCESS)
146   Возвращает false
149 Объявляет — FOpenXREnumerateApiLayerPropertiesPacket Data(XrResult::XR_ERROR_RUNTIME_FAILURE);
151 Операция — EncodedData << Data
153 Если (!Data.LayerProperties.IsEmpty())
155   Записывает в ApiLayerProperties значение MoveTemp(Data.LayerProperties)
158 Возвращает true
```

<a id="sym-794754"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::DecodeEnumerateInstanceExtensionProperties

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPIDecoder.cpp, строка 161 · function

```
bool UE::XRScribe::FOpenXRCaptureDecoder::DecodeEnumerateInstanceExtensionProperties(const FOpenXRAPIPacketBase & BasePacket)
```

AST · строки 161–185

```
163 Вызывает check(BasePacket.ApiId == EOpenXRAPIPacketId::EnumerateInstanceExtensionProperties)
165 Если (BasePacket.Result != XR_SUCCESS)
167   Возвращает false
170 Объявляет — FOpenXREnumerateInstanceExtensionPropertiesPacket Data(XrResult::XR_ERROR_RUNTIME_FAILURE);
172 Операция — EncodedData << Data
174 Если (Data.LayerName[0] != 0)
176   Возвращает false
179 Если (!Data.ExtensionProperties.IsEmpty())
181   Записывает в InstanceExtensionProperties значение MoveTemp(Data.ExtensionProperties)
184 Возвращает true
```

<a id="sym-794755"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::DecodeCreateInstance

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPIDecoder.cpp, строка 187 · function

```
bool UE::XRScribe::FOpenXRCaptureDecoder::DecodeCreateInstance(const FOpenXRAPIPacketBase & BasePacket)
```

AST · строки 187–205

```
189 Вызывает check(BasePacket.ApiId == EOpenXRAPIPacketId::CreateInstance)
191 Если (BasePacket.Result != XR_SUCCESS)
193   Возвращает false
196 Объявляет — FOpenXRCreateInstancePacket Data(XrResult::XR_ERROR_RUNTIME_FAILURE);
198 Операция — EncodedData << Data
200 Записывает в ValidInstanceCreateFlags значение Data.CreateFlags
201 Записывает в RequestedLayerNames значение MoveTemp(Data.EnabledLayerNames)
202 Записывает в RequestedExtensionNames значение MoveTemp(Data.EnabledExtensionNames)
204 Возвращает true
```

<a id="sym-794756"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::DecodeDestroyInstance

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPIDecoder.cpp, строка 207 · function

```
bool UE::XRScribe::FOpenXRCaptureDecoder::DecodeDestroyInstance(const FOpenXRAPIPacketBase & BasePacket)
```

AST · строки 207–222

```
209 Вызывает check(BasePacket.ApiId == EOpenXRAPIPacketId::DestroyInstance)
211 Если (BasePacket.Result != XR_SUCCESS)
213   Возвращает false
216 Объявляет — FOpenXRDestroyInstancePacket Data(XrResult::XR_ERROR_RUNTIME_FAILURE);
218 Операция — EncodedData << Data
219 Возвращает true
```

<a id="sym-794757"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::DecodeGetInstanceProperties

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPIDecoder.cpp, строка 224 · function

```
bool UE::XRScribe::FOpenXRCaptureDecoder::DecodeGetInstanceProperties(const FOpenXRAPIPacketBase & BasePacket)
```

AST · строки 224–239

```
226 Вызывает check(BasePacket.ApiId == EOpenXRAPIPacketId::GetInstanceProperties)
228 Если (BasePacket.Result != XR_SUCCESS)
230   Возвращает false
233 Объявляет — FOpenXRGetInstancePropertiesPacket Data(XrResult::XR_ERROR_RUNTIME_FAILURE);
235 Операция — EncodedData << Data
237 Записывает в InstanceProperties значение MoveTemp(Data.InstanceProperties)
238 Возвращает true
```

<a id="sym-794758"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::DecodeGetSystem

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPIDecoder.cpp, строка 241 · function

```
bool UE::XRScribe::FOpenXRCaptureDecoder::DecodeGetSystem(const FOpenXRAPIPacketBase & BasePacket)
```

AST · строки 241–256

```
243 Вызывает check(BasePacket.ApiId == EOpenXRAPIPacketId::GetSystem)
245 Если (BasePacket.Result != XR_SUCCESS)
247   Возвращает false
250 Объявляет — FOpenXRGetSystemPacket Data(XrResult::XR_ERROR_RUNTIME_FAILURE);
252 Операция — EncodedData << Data
254 Записывает в SystemGetInfo значение MoveTemp(Data.SystemGetInfo)
255 Возвращает true
```

<a id="sym-794759"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::DecodeGetSystemProperties

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPIDecoder.cpp, строка 258 · function

```
bool UE::XRScribe::FOpenXRCaptureDecoder::DecodeGetSystemProperties(const FOpenXRAPIPacketBase & BasePacket)
```

AST · строки 258–273

```
260 Вызывает check(BasePacket.ApiId == EOpenXRAPIPacketId::GetSystemProperties)
262 Если (BasePacket.Result != XR_SUCCESS)
264   Возвращает false
267 Объявляет — FOpenXRGetSystemPropertiesPacket Data(XrResult::XR_ERROR_RUNTIME_FAILURE);
269 Операция — EncodedData << Data
271 Записывает в SystemProperties значение MoveTemp(Data.SystemProperties)
272 Возвращает true
```

<a id="sym-794760"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::DecodeEnumerateEnvironmentBlendModes

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPIDecoder.cpp, строка 275 · function

```
bool UE::XRScribe::FOpenXRCaptureDecoder::DecodeEnumerateEnvironmentBlendModes(const FOpenXRAPIPacketBase & BasePacket)
```

AST · строки 275–299

```
277 Вызывает check(BasePacket.ApiId == EOpenXRAPIPacketId::EnumerateEnvironmentBlendModes)
279 Если (BasePacket.Result != XR_SUCCESS)
281   Возвращает false
284 Объявляет — FOpenXREnumerateEnvironmentBlendModesPacket Data(XrResult::XR_ERROR_RUNTIME_FAILURE);
286 Операция — EncodedData << Data
288 Если ((Data.ViewConfigurationType == XR_VIEW_CONFIGURATION_TYPE_PRIMARY_STEREO) && !Data.EnvironmentBlendModes.IsEmpty())
291   Записывает в EnvironmentBlendModes значение MoveTemp(Data.EnvironmentBlendModes)
293 Иначе
298 Возвращает true
```

<a id="sym-794761"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::DecodeCreateSession

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPIDecoder.cpp, строка 301 · function

```
bool UE::XRScribe::FOpenXRCaptureDecoder::DecodeCreateSession(const FOpenXRAPIPacketBase & BasePacket)
```

AST · строки 301–316

```
303 Вызывает check(BasePacket.ApiId == EOpenXRAPIPacketId::CreateSession)
305 Если (BasePacket.Result != XR_SUCCESS)
307   Возвращает false
310 Объявляет — FOpenXRCreateSessionPacket Data(XrResult::XR_ERROR_RUNTIME_FAILURE);
312 Операция — EncodedData << Data
314 Записывает в SessionCreateInfo значение Data.SessionCreateInfo
315 Возвращает true
```

<a id="sym-794762"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::DecodeDestroySession

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPIDecoder.cpp, строка 318 · function

```
bool UE::XRScribe::FOpenXRCaptureDecoder::DecodeDestroySession(const FOpenXRAPIPacketBase & BasePacket)
```

AST · строки 318–333

```
320 Вызывает check(BasePacket.ApiId == EOpenXRAPIPacketId::DestroySession)
322 Если (BasePacket.Result != XR_SUCCESS)
324   Возвращает false
327 Объявляет — FOpenXRDestroySessionPacket Data(XrResult::XR_ERROR_RUNTIME_FAILURE);
329 Операция — EncodedData << Data
330 Возвращает true
```

<a id="sym-794763"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::DecodeEnumerateReferenceSpaces

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPIDecoder.cpp, строка 335 · function

```
bool UE::XRScribe::FOpenXRCaptureDecoder::DecodeEnumerateReferenceSpaces(const FOpenXRAPIPacketBase & BasePacket)
```

AST · строки 335–354

```
337 Вызывает check(BasePacket.ApiId == EOpenXRAPIPacketId::EnumerateReferenceSpaces)
339 Если (BasePacket.Result != XR_SUCCESS)
341   Возвращает false
344 Объявляет — FOpenXREnumerateReferenceSpacesPacket Data(XrResult::XR_ERROR_RUNTIME_FAILURE);
346 Операция — EncodedData << Data
348 Если (!Data.Spaces.IsEmpty())
350   Записывает в ReferenceSpaceTypes значение MoveTemp(Data.Spaces)
353 Возвращает true
```

<a id="sym-794764"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::DecodeCreateReferenceSpace

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPIDecoder.cpp, строка 356 · function

```
bool UE::XRScribe::FOpenXRCaptureDecoder::DecodeCreateReferenceSpace(const FOpenXRAPIPacketBase & BasePacket)
```

AST · строки 356–372

```
358 Вызывает check(BasePacket.ApiId == EOpenXRAPIPacketId::CreateReferenceSpace)
360 Если (BasePacket.Result != XR_SUCCESS)
362   Возвращает false
365 Объявляет — FOpenXRCreateReferenceSpacePacket Data(XrResult::XR_ERROR_RUNTIME_FAILURE);
367 Операция — EncodedData << Data
369 Вызывает ReferenceSpaceMap.Add(Data.Space, Data.ReferenceSpaceCreateInfo.referenceSpaceType)
370 Вызывает CreatedReferenceSpaces.Add(Data)
371 Возвращает true
```

<a id="sym-794765"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::DecodeGetReferenceSpaceBoundsRect

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPIDecoder.cpp, строка 374 · function

```
bool UE::XRScribe::FOpenXRCaptureDecoder::DecodeGetReferenceSpaceBoundsRect(const FOpenXRAPIPacketBase & BasePacket)
```

AST · строки 374–391

```
376 Вызывает check(BasePacket.ApiId == EOpenXRAPIPacketId::GetReferenceSpaceBoundsRect)
380 Объявляет — FOpenXRGetReferenceSpaceBoundsRectPacket Data(XrResult::XR_ERROR_RUNTIME_FAILURE);
382 Операция — EncodedData << Data
384 Если (Data.Result == XR_SUCCESS)
386   Вызывает ReferenceSpaceBounds.Add(Data.ReferenceSpaceType, Data.Bounds)
390 Возвращает true
```

<a id="sym-794766"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::DecodeCreateActionSpace

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPIDecoder.cpp, строка 393 · function

```
bool UE::XRScribe::FOpenXRCaptureDecoder::DecodeCreateActionSpace(const FOpenXRAPIPacketBase & BasePacket)
```

AST · строки 393–409

```
395 Вызывает check(BasePacket.ApiId == EOpenXRAPIPacketId::CreateActionSpace)
397 Если (BasePacket.Result != XR_SUCCESS)
399   Возвращает false
402 Объявляет — FOpenXRCreateActionSpacePacket Data(XrResult::XR_ERROR_RUNTIME_FAILURE);
404 Операция — EncodedData << Data
406 Вызывает ActionSpaceMap.Add(Data.Space, Data.ActionSpaceCreateInfo.action)
407 Вызывает CreatedActionSpaces.Add(Data)
408 Возвращает true
```

<a id="sym-794767"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::DecodeLocateSpace

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPIDecoder.cpp, строка 411 · function

```
bool UE::XRScribe::FOpenXRCaptureDecoder::DecodeLocateSpace(const FOpenXRAPIPacketBase & BasePacket)
```

AST · строки 411–436

```
413 Вызывает check(BasePacket.ApiId == EOpenXRAPIPacketId::LocateSpace)
415 Если (BasePacket.Result != XR_SUCCESS)
417   Возвращает false
420 Объявляет — FOpenXRLocateSpacePacket Data(XrResult::XR_ERROR_RUNTIME_FAILURE);
422 Операция — EncodedData << Data
424 Если (!SpaceLocations.Contains(Data.Space))
426   Вызывает SpaceLocations.Add(Data.Space)
434 Вызывает SpaceLocations[Data.Space].Add(Data)
435 Возвращает true
```

<a id="sym-794768"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::DecodeDestroySpace

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPIDecoder.cpp, строка 438 · function

```
bool UE::XRScribe::FOpenXRCaptureDecoder::DecodeDestroySpace(const FOpenXRAPIPacketBase & BasePacket)
```

AST · строки 438–453

```
440 Вызывает check(BasePacket.ApiId == EOpenXRAPIPacketId::DestroySpace)
442 Если (BasePacket.Result != XR_SUCCESS)
444   Возвращает false
447 Объявляет — FOpenXRDestroySpacePacket Data(XrResult::XR_ERROR_RUNTIME_FAILURE);
449 Операция — EncodedData << Data
450 Возвращает true
```

<a id="sym-794769"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::DecodeEnumerateViewConfigurations

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPIDecoder.cpp, строка 455 · function

```
bool UE::XRScribe::FOpenXRCaptureDecoder::DecodeEnumerateViewConfigurations(const FOpenXRAPIPacketBase & BasePacket)
```

AST · строки 455–474

```
457 Вызывает check(BasePacket.ApiId == EOpenXRAPIPacketId::EnumerateViewConfigurations)
459 Если (BasePacket.Result != XR_SUCCESS)
461   Возвращает false
464 Объявляет — FOpenXREnumerateViewConfigurationsPacket Data(XrResult::XR_ERROR_RUNTIME_FAILURE);
466 Операция — EncodedData << Data
468 Если (!Data.ViewConfigurationTypes.IsEmpty())
470   Записывает в ViewConfigurationTypes значение MoveTemp(Data.ViewConfigurationTypes)
473 Возвращает true
```

<a id="sym-794770"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::DecodeGetViewConfigurationProperties

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPIDecoder.cpp, строка 476 · function

```
bool UE::XRScribe::FOpenXRCaptureDecoder::DecodeGetViewConfigurationProperties(const FOpenXRAPIPacketBase & BasePacket)
```

AST · строки 476–491

```
478 Вызывает check(BasePacket.ApiId == EOpenXRAPIPacketId::GetViewConfigurationProperties)
480 Если (BasePacket.Result != XR_SUCCESS)
482   Возвращает false
485 Объявляет — FOpenXRGetViewConfigurationPropertiesPacket Data(XrResult::XR_ERROR_RUNTIME_FAILURE);
487 Операция — EncodedData << Data
489 Вызывает ViewConfigurationProperties.Add(Data.ViewConfigurationType, Data.ConfigurationProperties)
490 Возвращает true
```

<a id="sym-794771"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::DecodeEnumerateViewConfigurationViews

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPIDecoder.cpp, строка 493 · function

```
bool UE::XRScribe::FOpenXRCaptureDecoder::DecodeEnumerateViewConfigurationViews(const FOpenXRAPIPacketBase & BasePacket)
```

AST · строки 493–512

```
495 Вызывает check(BasePacket.ApiId == EOpenXRAPIPacketId::EnumerateViewConfigurationViews)
497 Если (BasePacket.Result != XR_SUCCESS)
499   Возвращает false
502 Объявляет — FOpenXREnumerateViewConfigurationViewsPacket Data(XrResult::XR_ERROR_RUNTIME_FAILURE);
504 Операция — EncodedData << Data
506 Если (!Data.Views.IsEmpty())
508   Вызывает ViewConfigurationViews.Add(Data.ViewConfigurationType, Data.Views)
511 Возвращает true
```

<a id="sym-794772"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::DecodeEnumerateSwapchainFormats

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPIDecoder.cpp, строка 514 · function

```
bool UE::XRScribe::FOpenXRCaptureDecoder::DecodeEnumerateSwapchainFormats(const FOpenXRAPIPacketBase & BasePacket)
```

AST · строки 514–533

```
516 Вызывает check(BasePacket.ApiId == EOpenXRAPIPacketId::EnumerateSwapchainFormats)
518 Если (BasePacket.Result != XR_SUCCESS)
520   Возвращает false
523 Объявляет — FOpenXREnumerateSwapchainFormatsPacket Data(XrResult::XR_ERROR_RUNTIME_FAILURE);
525 Операция — EncodedData << Data
527 Если (!Data.Formats.IsEmpty())
529   Записывает в SwapchainFormats значение MoveTemp(Data.Formats)
532 Возвращает true
```

<a id="sym-794773"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::DecodeCreateSwapchain

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPIDecoder.cpp, строка 535 · function

```
bool UE::XRScribe::FOpenXRCaptureDecoder::DecodeCreateSwapchain(const FOpenXRAPIPacketBase & BasePacket)
```

AST · строки 535–550

```
537 Вызывает check(BasePacket.ApiId == EOpenXRAPIPacketId::CreateSwapchain)
539 Если (BasePacket.Result != XR_SUCCESS)
541   Возвращает false
544 Объявляет — FOpenXRCreateSwapchainPacket Data(XrResult::XR_ERROR_RUNTIME_FAILURE);
546 Операция — EncodedData << Data
547 Возвращает true
```

<a id="sym-794774"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::DecodeDestroySwapchain

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPIDecoder.cpp, строка 552 · function

```
bool UE::XRScribe::FOpenXRCaptureDecoder::DecodeDestroySwapchain(const FOpenXRAPIPacketBase & BasePacket)
```

AST · строки 552–567

```
554 Вызывает check(BasePacket.ApiId == EOpenXRAPIPacketId::DestroySwapchain)
556 Если (BasePacket.Result != XR_SUCCESS)
558   Возвращает false
561 Объявляет — FOpenXRDestroySwapchainPacket Data(XrResult::XR_ERROR_RUNTIME_FAILURE);
563 Операция — EncodedData << Data
564 Возвращает true
```

<a id="sym-794775"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::DecodeEnumerateSwapchainImages

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPIDecoder.cpp, строка 569 · function

```
bool UE::XRScribe::FOpenXRCaptureDecoder::DecodeEnumerateSwapchainImages(const FOpenXRAPIPacketBase & BasePacket)
```

AST · строки 569–584

```
571 Вызывает check(BasePacket.ApiId == EOpenXRAPIPacketId::EnumerateSwapchainImages)
573 Если (BasePacket.Result != XR_SUCCESS)
575   Возвращает false
578 Объявляет — FOpenXREnumerateSwapchainImagesPacket Data(XrResult::XR_ERROR_RUNTIME_FAILURE);
580 Операция — EncodedData << Data
581 Возвращает true
```

<a id="sym-794776"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::DecodeAcquireSwapchainImage

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPIDecoder.cpp, строка 586 · function

```
bool UE::XRScribe::FOpenXRCaptureDecoder::DecodeAcquireSwapchainImage(const FOpenXRAPIPacketBase & BasePacket)
```

AST · строки 586–601

```
588 Вызывает check(BasePacket.ApiId == EOpenXRAPIPacketId::AcquireSwapchainImage)
590 Если (BasePacket.Result != XR_SUCCESS)
592   Возвращает false
595 Объявляет — FOpenXRAcquireSwapchainImagePacket Data(XrResult::XR_ERROR_RUNTIME_FAILURE);
597 Операция — EncodedData << Data
598 Возвращает true
```

<a id="sym-794777"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::DecodeWaitSwapchainImage

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPIDecoder.cpp, строка 603 · function

```
bool UE::XRScribe::FOpenXRCaptureDecoder::DecodeWaitSwapchainImage(const FOpenXRAPIPacketBase & BasePacket)
```

AST · строки 603–618

```
605 Вызывает check(BasePacket.ApiId == EOpenXRAPIPacketId::WaitSwapchainImage)
607 Если (BasePacket.Result != XR_SUCCESS)
609   Возвращает false
612 Объявляет — FOpenXRWaitSwapchainImagePacket Data(XrResult::XR_ERROR_RUNTIME_FAILURE);
614 Операция — EncodedData << Data
615 Возвращает true
```

<a id="sym-794778"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::DecodeReleaseSwapchainImage

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPIDecoder.cpp, строка 619 · function

```
bool UE::XRScribe::FOpenXRCaptureDecoder::DecodeReleaseSwapchainImage(const FOpenXRAPIPacketBase & BasePacket)
```

AST · строки 619–634

```
621 Вызывает check(BasePacket.ApiId == EOpenXRAPIPacketId::ReleaseSwapchainImage)
623 Если (BasePacket.Result != XR_SUCCESS)
625   Возвращает false
628 Объявляет — FOpenXRReleaseSwapchainImagePacket Data(XrResult::XR_ERROR_RUNTIME_FAILURE);
630 Операция — EncodedData << Data
631 Возвращает true
```

<a id="sym-794779"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::DecodeBeginSession

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPIDecoder.cpp, строка 635 · function

```
bool UE::XRScribe::FOpenXRCaptureDecoder::DecodeBeginSession(const FOpenXRAPIPacketBase & BasePacket)
```

AST · строки 635–650

```
637 Вызывает check(BasePacket.ApiId == EOpenXRAPIPacketId::BeginSession)
639 Если (BasePacket.Result != XR_SUCCESS)
641   Возвращает false
644 Объявляет — FOpenXRBeginSessionPacket Data(XrResult::XR_ERROR_RUNTIME_FAILURE);
646 Операция — EncodedData << Data
647 Возвращает true
```

<a id="sym-794780"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::DecodeEndSession

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPIDecoder.cpp, строка 652 · function

```
bool UE::XRScribe::FOpenXRCaptureDecoder::DecodeEndSession(const FOpenXRAPIPacketBase & BasePacket)
```

AST · строки 652–667

```
654 Вызывает check(BasePacket.ApiId == EOpenXRAPIPacketId::EndSession)
656 Если (BasePacket.Result != XR_SUCCESS)
658   Возвращает false
661 Объявляет — FOpenXREndSessionPacket Data(XrResult::XR_ERROR_RUNTIME_FAILURE);
663 Операция — EncodedData << Data
664 Возвращает true
```

<a id="sym-794781"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::DecodeRequestExitSession

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPIDecoder.cpp, строка 669 · function

```
bool UE::XRScribe::FOpenXRCaptureDecoder::DecodeRequestExitSession(const FOpenXRAPIPacketBase & BasePacket)
```

AST · строки 669–684

```
671 Вызывает check(BasePacket.ApiId == EOpenXRAPIPacketId::RequestExitSession)
673 Если (BasePacket.Result != XR_SUCCESS)
675   Возвращает false
678 Объявляет — FOpenXRRequestExitSessionPacket Data(XrResult::XR_ERROR_RUNTIME_FAILURE);
680 Операция — EncodedData << Data
681 Возвращает true
```

<a id="sym-794782"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::DecodeWaitFrame

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPIDecoder.cpp, строка 686 · function

```
bool UE::XRScribe::FOpenXRCaptureDecoder::DecodeWaitFrame(const FOpenXRAPIPacketBase & BasePacket)
```

AST · строки 686–701

```
688 Вызывает check(BasePacket.ApiId == EOpenXRAPIPacketId::WaitFrame)
690 Если (BasePacket.Result != XR_SUCCESS)
692   Возвращает false
695 Объявляет — FOpenXRWaitFramePacket Data(XrResult::XR_ERROR_RUNTIME_FAILURE);
697 Операция — EncodedData << Data
699 Вызывает WaitFrames.Add(Data)
700 Возвращает true
```

<a id="sym-794783"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::DecodeBeginFrame

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPIDecoder.cpp, строка 703 · function

```
bool UE::XRScribe::FOpenXRCaptureDecoder::DecodeBeginFrame(const FOpenXRAPIPacketBase & BasePacket)
```

AST · строки 703–719

```
705 Вызывает check(BasePacket.ApiId == EOpenXRAPIPacketId::BeginFrame)
708 Если (BasePacket.Result != XR_SUCCESS && BasePacket.Result != XR_FRAME_DISCARDED)
710   Возвращает false
713 Объявляет — FOpenXRBeginFramePacket Data(XrResult::XR_ERROR_RUNTIME_FAILURE);
715 Операция — EncodedData << Data
716 Возвращает true
```

<a id="sym-794784"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::DecodeEndFrame

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPIDecoder.cpp, строка 721 · function

```
bool UE::XRScribe::FOpenXRCaptureDecoder::DecodeEndFrame(const FOpenXRAPIPacketBase & BasePacket)
```

AST · строки 721–736

```
723 Вызывает check(BasePacket.ApiId == EOpenXRAPIPacketId::EndFrame)
725 Если (BasePacket.Result != XR_SUCCESS)
727   Возвращает false
730 Объявляет — FOpenXREndFramePacket Data(XrResult::XR_ERROR_RUNTIME_FAILURE);
732 Операция — EncodedData << Data
733 Возвращает true
```

<a id="sym-794785"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::DecodeLocateViews

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPIDecoder.cpp, строка 738 · function

```
bool UE::XRScribe::FOpenXRCaptureDecoder::DecodeLocateViews(const FOpenXRAPIPacketBase & BasePacket)
```

AST · строки 738–762

```
740 Вызывает check(BasePacket.ApiId == EOpenXRAPIPacketId::LocateViews)
742 Если (BasePacket.Result != XR_SUCCESS)
744   Возвращает false
747 Объявляет — FOpenXRLocateViewsPacket Data(XrResult::XR_ERROR_RUNTIME_FAILURE);
749 Операция — EncodedData << Data
751 Если (!ViewLocations.Contains(Data.ViewLocateInfo.viewConfigurationType))
753   Вызывает ViewLocations.Add(Data.ViewLocateInfo.viewConfigurationType)
756 Если (Data.Views.Num() > 0)
758   Вызывает ViewLocations[Data.ViewLocateInfo.viewConfigurationType].Add(Data)
761 Возвращает true
```

<a id="sym-794786"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::DecodeStringToPath

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPIDecoder.cpp, строка 764 · function

```
bool UE::XRScribe::FOpenXRCaptureDecoder::DecodeStringToPath(const FOpenXRAPIPacketBase & BasePacket)
```

AST · строки 764–781

```
766 Вызывает check(BasePacket.ApiId == EOpenXRAPIPacketId::StringToPath)
768 Если (BasePacket.Result != XR_SUCCESS)
770   Возвращает false
773 Объявляет — FOpenXRStringToPathPacket Data(XrResult::XR_ERROR_RUNTIME_FAILURE);
775 Операция — EncodedData << Data
777 Вызывает PathToStringMap.Add(Data.GeneratedPath, FName(ANSI_TO_TCHAR(Data.PathStringToWrite.GetData())))
778 Возвращает true
```

<a id="sym-794787"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::DecodePathToString

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPIDecoder.cpp, строка 783 · function

```
bool UE::XRScribe::FOpenXRCaptureDecoder::DecodePathToString(const FOpenXRAPIPacketBase & BasePacket)
```

AST · строки 783–798

```
785 Вызывает check(BasePacket.ApiId == EOpenXRAPIPacketId::PathToString)
787 Если (BasePacket.Result != XR_SUCCESS)
789   Возвращает false
792 Объявляет — FOpenXRPathToStringPacket Data(XrResult::XR_ERROR_RUNTIME_FAILURE);
794 Операция — EncodedData << Data
795 Возвращает true
```

<a id="sym-794788"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::DecodeCreateActionSet

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPIDecoder.cpp, строка 800 · function

```
bool UE::XRScribe::FOpenXRCaptureDecoder::DecodeCreateActionSet(const FOpenXRAPIPacketBase & BasePacket)
```

AST · строки 800–815

```
802 Вызывает check(BasePacket.ApiId == EOpenXRAPIPacketId::CreateActionSet)
804 Если (BasePacket.Result != XR_SUCCESS)
806   Возвращает false
809 Объявляет — FOpenXRCreateActionSetPacket Data(XrResult::XR_ERROR_RUNTIME_FAILURE);
811 Операция — EncodedData << Data
812 Возвращает true
```

<a id="sym-794789"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::DecodeDestroyActionSet

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPIDecoder.cpp, строка 817 · function

```
bool UE::XRScribe::FOpenXRCaptureDecoder::DecodeDestroyActionSet(const FOpenXRAPIPacketBase & BasePacket)
```

AST · строки 817–832

```
819 Вызывает check(BasePacket.ApiId == EOpenXRAPIPacketId::DestroyActionSet)
821 Если (BasePacket.Result != XR_SUCCESS)
823   Возвращает false
826 Объявляет — FOpenXRDestroyActionSetPacket Data(XrResult::XR_ERROR_RUNTIME_FAILURE);
828 Операция — EncodedData << Data
829 Возвращает true
```

<a id="sym-794790"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::DecodeCreateAction

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPIDecoder.cpp, строка 834 · function

```
bool UE::XRScribe::FOpenXRCaptureDecoder::DecodeCreateAction(const FOpenXRAPIPacketBase & BasePacket)
```

AST · строки 834–849

```
836 Вызывает check(BasePacket.ApiId == EOpenXRAPIPacketId::CreateAction)
838 Если (BasePacket.Result != XR_SUCCESS)
840   Возвращает false
843 Объявляет — FOpenXRCreateActionPacket Data(XrResult::XR_ERROR_RUNTIME_FAILURE);
845 Операция — EncodedData << Data
847 Вызывает CreatedActions.Add(Data)
848 Возвращает true
```

<a id="sym-794791"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::DecodeDestroyAction

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPIDecoder.cpp, строка 851 · function

```
bool UE::XRScribe::FOpenXRCaptureDecoder::DecodeDestroyAction(const FOpenXRAPIPacketBase & BasePacket)
```

AST · строки 851–866

```
853 Вызывает check(BasePacket.ApiId == EOpenXRAPIPacketId::DestroyAction)
855 Если (BasePacket.Result != XR_SUCCESS)
857   Возвращает false
860 Объявляет — FOpenXRDestroyActionPacket Data(XrResult::XR_ERROR_RUNTIME_FAILURE);
862 Операция — EncodedData << Data
863 Возвращает true
```

<a id="sym-794792"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::DecodeSuggestInteractionProfileBindings

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPIDecoder.cpp, строка 868 · function

```
bool UE::XRScribe::FOpenXRCaptureDecoder::DecodeSuggestInteractionProfileBindings(const FOpenXRAPIPacketBase & BasePacket)
```

AST · строки 868–885

```
870 Вызывает check(BasePacket.ApiId == EOpenXRAPIPacketId::SuggestInteractionProfileBindings)
872 Если (BasePacket.Result != XR_SUCCESS)
874   Возвращает false
877 Объявляет — FOpenXRSuggestInteractionProfileBindingsPacket Data(XrResult::XR_ERROR_RUNTIME_FAILURE);
879 Операция — EncodedData << Data
881 Вызывает check(PathToStringMap.Contains(Data.InteractionProfile))
882 Вызывает StringToSuggestedBindingsMap.Add(PathToStringMap[Data.InteractionProfile], Data.SuggestedBindings)
884 Возвращает true
```

<a id="sym-794793"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::DecodeAttachSessionActionSets

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPIDecoder.cpp, строка 887 · function

```
bool UE::XRScribe::FOpenXRCaptureDecoder::DecodeAttachSessionActionSets(const FOpenXRAPIPacketBase & BasePacket)
```

AST · строки 887–902

```
889 Вызывает check(BasePacket.ApiId == EOpenXRAPIPacketId::AttachSessionActionSets)
891 Если (BasePacket.Result != XR_SUCCESS)
893   Возвращает false
896 Объявляет — FOpenXRAttachSessionActionSetsPacket Data(XrResult::XR_ERROR_RUNTIME_FAILURE);
898 Операция — EncodedData << Data
899 Возвращает true
```

<a id="sym-794794"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::DecodeGetCurrentInteractionProfile

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPIDecoder.cpp, строка 904 · function

```
bool UE::XRScribe::FOpenXRCaptureDecoder::DecodeGetCurrentInteractionProfile(const FOpenXRAPIPacketBase & BasePacket)
```

AST · строки 904–919

```
906 Вызывает check(BasePacket.ApiId == EOpenXRAPIPacketId::GetCurrentInteractionProfile)
908 Если (BasePacket.Result != XR_SUCCESS)
910   Возвращает false
913 Объявляет — FOpenXRGetCurrentInteractionProfilePacket Data(XrResult::XR_ERROR_RUNTIME_FAILURE);
915 Операция — EncodedData << Data
916 Возвращает true
```

<a id="sym-794795"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::DecodeGetActionStateBoolean

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPIDecoder.cpp, строка 921 · function

```
bool UE::XRScribe::FOpenXRCaptureDecoder::DecodeGetActionStateBoolean(const FOpenXRAPIPacketBase & BasePacket)
```

AST · строки 921–941

```
923 Вызывает check(BasePacket.ApiId == EOpenXRAPIPacketId::GetActionStateBoolean)
925 Если (BasePacket.Result != XR_SUCCESS)
927   Возвращает false
930 Объявляет — FOpenXRGetActionStateBooleanPacket Data(XrResult::XR_ERROR_RUNTIME_FAILURE);
932 Операция — EncodedData << Data
934 Если (!BooleanActionStates.Contains(Data.GetInfoBoolean.action))
936   Вызывает BooleanActionStates.Add(Data.GetInfoBoolean.action)
938 Вызывает BooleanActionStates[Data.GetInfoBoolean.action].Add(Data)
940 Возвращает true
```

<a id="sym-794796"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::DecodeGetActionStateFloat

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPIDecoder.cpp, строка 943 · function

```
bool UE::XRScribe::FOpenXRCaptureDecoder::DecodeGetActionStateFloat(const FOpenXRAPIPacketBase & BasePacket)
```

AST · строки 943–963

```
945 Вызывает check(BasePacket.ApiId == EOpenXRAPIPacketId::GetActionStateFloat)
947 Если (BasePacket.Result != XR_SUCCESS)
949   Возвращает false
952 Объявляет — FOpenXRGetActionStateFloatPacket Data(XrResult::XR_ERROR_RUNTIME_FAILURE);
954 Операция — EncodedData << Data
956 Если (!FloatActionStates.Contains(Data.GetInfoFloat.action))
958   Вызывает FloatActionStates.Add(Data.GetInfoFloat.action)
960 Вызывает FloatActionStates[Data.GetInfoFloat.action].Add(Data)
962 Возвращает true
```

<a id="sym-794797"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::DecodeGetActionStateVector2f

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPIDecoder.cpp, строка 965 · function

```
bool UE::XRScribe::FOpenXRCaptureDecoder::DecodeGetActionStateVector2f(const FOpenXRAPIPacketBase & BasePacket)
```

AST · строки 965–985

```
967 Вызывает check(BasePacket.ApiId == EOpenXRAPIPacketId::GetActionStateVector2F)
969 Если (BasePacket.Result != XR_SUCCESS)
971   Возвращает false
974 Объявляет — FOpenXRGetActionStateVector2fPacket Data(XrResult::XR_ERROR_RUNTIME_FAILURE);
976 Операция — EncodedData << Data
978 Если (!VectorActionStates.Contains(Data.GetInfoVector2f.action))
980   Вызывает VectorActionStates.Add(Data.GetInfoVector2f.action)
982 Вызывает VectorActionStates[Data.GetInfoVector2f.action].Add(Data)
984 Возвращает true
```

<a id="sym-794798"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::DecodeGetActionStatePose

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPIDecoder.cpp, строка 987 · function

```
bool UE::XRScribe::FOpenXRCaptureDecoder::DecodeGetActionStatePose(const FOpenXRAPIPacketBase & BasePacket)
```

AST · строки 987–1007

```
989 Вызывает check(BasePacket.ApiId == EOpenXRAPIPacketId::GetActionStatePose)
991 Если (BasePacket.Result != XR_SUCCESS)
993   Возвращает false
996 Объявляет — FOpenXRGetActionStatePosePacket Data(XrResult::XR_ERROR_RUNTIME_FAILURE);
998 Операция — EncodedData << Data
1000 Если (!PoseActionStates.Contains(Data.GetInfoPose.action))
1002   Вызывает PoseActionStates.Add(Data.GetInfoPose.action)
1004 Вызывает PoseActionStates[Data.GetInfoPose.action].Add(Data)
1006 Возвращает true
```

<a id="sym-794799"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::DecodeSyncActions

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPIDecoder.cpp, строка 1009 · function

```
bool UE::XRScribe::FOpenXRCaptureDecoder::DecodeSyncActions(const FOpenXRAPIPacketBase & BasePacket)
```

AST · строки 1009–1025

```
1011 Вызывает check(BasePacket.ApiId == EOpenXRAPIPacketId::SyncActions)
1014 Если (BasePacket.Result != XR_SUCCESS && BasePacket.Result != XR_SESSION_NOT_FOCUSED)
1016   Возвращает false
1019 Объявляет — FOpenXRSyncActionsPacket Data(XrResult::XR_ERROR_RUNTIME_FAILURE);
1021 Операция — EncodedData << Data
1023 Вызывает SyncActions.Add(Data)
1024 Возвращает true
```

<a id="sym-794800"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::DecodeApplyHapticFeedback

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPIDecoder.cpp, строка 1036 · function

```
bool UE::XRScribe::FOpenXRCaptureDecoder::DecodeApplyHapticFeedback(const FOpenXRAPIPacketBase & BasePacket)
```

AST · строки 1036–1049

```
1038 Вызывает check(BasePacket.ApiId == EOpenXRAPIPacketId::ApplyHapticFeedback)
1040 Если (BasePacket.Result != XR_SUCCESS)
1042   Возвращает false
1045 Объявляет — FOpenXRApplyHapticFeedbackPacket Data(XrResult::XR_ERROR_RUNTIME_FAILURE);
1047 Операция — EncodedData << Data
1048 Возвращает true
```

<a id="sym-794801"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::DecodeStopHapticFeedback

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPIDecoder.cpp, строка 1051 · function

```
bool UE::XRScribe::FOpenXRCaptureDecoder::DecodeStopHapticFeedback(const FOpenXRAPIPacketBase & BasePacket)
```

AST · строки 1051–1064

```
1053 Вызывает check(BasePacket.ApiId == EOpenXRAPIPacketId::StopHapticFeedback)
1055 Если (BasePacket.Result != XR_SUCCESS)
1057   Возвращает false
1060 Объявляет — FOpenXRStopHapticFeedbackPacket Data(XrResult::XR_ERROR_RUNTIME_FAILURE);
1062 Операция — EncodedData << Data
1063 Возвращает true
```

<a id="sym-794802"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::DecodeInitializeLoaderKHR

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPIDecoder.cpp, строка 1066 · function

```
bool UE::XRScribe::FOpenXRCaptureDecoder::DecodeInitializeLoaderKHR(const FOpenXRAPIPacketBase & BasePacket)
```

AST · строки 1066–1079

```
1068 Вызывает check(BasePacket.ApiId == EOpenXRAPIPacketId::InitializeLoaderKHR)
1070 Если (BasePacket.Result != XR_SUCCESS)
1072   Возвращает false
1075 Объявляет — FOpenXRInitializeLoaderKHRPacket Data(XrResult::XR_ERROR_RUNTIME_FAILURE);
1077 Операция — EncodedData << Data
1078 Возвращает true
```

<a id="sym-794803"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::DecodeGetVisibilityMaskKHR

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPIDecoder.cpp, строка 1081 · function

```
bool UE::XRScribe::FOpenXRCaptureDecoder::DecodeGetVisibilityMaskKHR(const FOpenXRAPIPacketBase & BasePacket)
```

AST · строки 1081–1094

```
1083 Вызывает check(BasePacket.ApiId == EOpenXRAPIPacketId::GetVisibilityMaskKHR)
1085 Если (BasePacket.Result != XR_SUCCESS)
1087   Возвращает false
1090 Объявляет — FOpenXRGetVisibilityMaskKHRPacket Data(XrResult::XR_ERROR_RUNTIME_FAILURE);
1092 Операция — EncodedData << Data
1093 Возвращает true
```

<a id="sym-794804"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::DecodeGetD3D11GraphicsRequirementsKHR

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPIDecoder.cpp, строка 1097 · function

```
bool UE::XRScribe::FOpenXRCaptureDecoder::DecodeGetD3D11GraphicsRequirementsKHR(const FOpenXRAPIPacketBase & BasePacket)
```

AST · строки 1097–1110

```
1099 Вызывает check(BasePacket.ApiId == EOpenXRAPIPacketId::GetD3D11GraphicsRequirementsKHR)
1101 Если (BasePacket.Result != XR_SUCCESS)
1103   Возвращает false
1106 Объявляет — FOpenXRGetD3D11GraphicsRequirementsKHRPacket Data(XrResult::XR_ERROR_RUNTIME_FAILURE);
1108 Операция — EncodedData << Data
1109 Возвращает true
```

<a id="sym-794805"></a>

## UE::XRScribe::FOpenXRCaptureDecoder::DecodeGetD3D12GraphicsRequirementsKHR

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPIDecoder.cpp, строка 1114 · function

```
bool UE::XRScribe::FOpenXRCaptureDecoder::DecodeGetD3D12GraphicsRequirementsKHR(const FOpenXRAPIPacketBase & BasePacket)
```

AST · строки 1114–1127

```
1116 Вызывает check(BasePacket.ApiId == EOpenXRAPIPacketId::GetD3D12GraphicsRequirementsKHR)
1118 Если (BasePacket.Result != XR_SUCCESS)
1120   Возвращает false
1123 Объявляет — FOpenXRGetD3D12GraphicsRequirementsKHRPacket Data(XrResult::XR_ERROR_RUNTIME_FAILURE);
1125 Операция — EncodedData << Data
1126 Возвращает true
```

<a id="sym-794806"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::FOpenXRCaptureEncoder

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPIEncoder.cpp, строка 13 · function

```
UE::XRScribe::FOpenXRCaptureEncoder::FOpenXRCaptureEncoder()
```

AST · строки 13–15

```
14 Пустое тело функции.
```

<a id="sym-794807"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::~FOpenXRCaptureEncoder

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPIEncoder.cpp, строка 17 · function

```
UE::XRScribe::FOpenXRCaptureEncoder::~FOpenXRCaptureEncoder()
```

AST · строки 17–19

```
18 Пустое тело функции.
```

<a id="sym-794808"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::WritePacketData

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPIEncoder.cpp, строка 22 · function

```
void UE::XRScribe::FOpenXRCaptureEncoder::WritePacketData(PacketType & Data)
```

AST · строки 22–28

```
26 Объявляет — FWriteScopeLock Lock(CaptureWriteMutex);
27 Операция — *this << Data
```

<a id="sym-794809"></a>

## UE::XRScribe::NumElementsToWrite

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPIEncoder.cpp, строка 30 · function

```
uint32 UE::XRScribe::NumElementsToWrite(uint32 CapacityCount,const uint32 * GeneratedCount)
```

AST · строки 30–34

```
32 Вызывает check(GeneratedCount != nullptr)
33 Возвращает FMath::Min(CapacityCount, *GeneratedCount)
```

<a id="sym-794810"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::EncodeEnumerateApiLayerProperties

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPIEncoder.cpp, строка 36 · function

```
void UE::XRScribe::FOpenXRCaptureEncoder::EncodeEnumerateApiLayerProperties(const XrResult Result,const uint32_t propertyCapacityInput,const uint32_t * propertyCountOutput,const XrApiLayerProperties * properties)
```

AST · строки 36–45

```
39 Объявляет — FOpenXREnumerateApiLayerPropertiesPacket Data(Result);
40 Вызывает check(Data.ApiId == EOpenXRAPIPacketId::EnumerateApiLayerProperties)
42 Вызывает Data.LayerProperties.Append(properties, NumElementsToWrite(propertyCapacityInput, propertyCountOutput))
44 Вызывает WritePacketData(Data)
```

<a id="sym-794811"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::EncodeEnumerateInstanceExtensionProperties

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPIEncoder.cpp, строка 47 · function

```
void UE::XRScribe::FOpenXRCaptureEncoder::EncodeEnumerateInstanceExtensionProperties(const XrResult Result,const char * layerName,const uint32_t propertyCapacityInput,const uint32_t * propertyCountOutput,const XrExtensionProperties * properties)
```

AST · строки 47–65

```
50 Объявляет — FOpenXREnumerateInstanceExtensionPropertiesPacket Data(Result);
51 Вызывает check(Data.ApiId == EOpenXRAPIPacketId::EnumerateInstanceExtensionProperties)
53 Если (layerName != nullptr)
55   Вызывает FCStringAnsi::Strncpy(Data.LayerName.GetData(), layerName, XR_MAX_API_LAYER_NAME_SIZE)
57 Иначе
59   Записывает в Data.LayerName[0] значение 0
62 Вызывает Data.ExtensionProperties.Append(properties, NumElementsToWrite(propertyCapacityInput, propertyCountOutput))
64 Вызывает WritePacketData(Data)
```

<a id="sym-794812"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::EncodeCreateInstance

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPIEncoder.cpp, строка 67 · function

```
void UE::XRScribe::FOpenXRCaptureEncoder::EncodeCreateInstance(const XrResult Result,const XrInstanceCreateInfo * createInfo,const XrInstance * instance)
```

AST · строки 67–100

```
70 Объявляет — FOpenXRCreateInstancePacket Data(Result);
71 Вызывает check(Data.ApiId == EOpenXRAPIPacketId::CreateInstance)
73 Вызывает check(createInfo != nullptr)
74 Вызывает check(instance != nullptr)
76 Записывает в Data.CreateFlags значение createInfo->createFlags
77 Записывает в Data.ApplicationInfo значение createInfo->applicationInfo
79 Вызывает Data.EnabledLayerNames.AddDefaulted(createInfo->enabledApiLayerCount)
80 Цикл — for (uint32 ApiLayerIndex = 0; ApiLayerIndex < createInfo->enabledApiLayerCount; ApiLayerIndex++)
82   Вызывает FCStringAnsi::Strncpy( Data.EnabledLayerNames[ApiLayerIndex].GetData(), createInfo->enabledApiLayerNames[ApiLayerIndex], XR_MAX_API_LAYER_NAME_SIZE)
88 Вызывает Data.EnabledExtensionNames.AddDefaulted(createInfo->enabledExtensionCount)
89 Цикл — for (uint32 ExtensionIndex = 0; ExtensionIndex < createInfo->enabledExtensionCount; ExtensionIndex++)
91   Вызывает FCStringAnsi::Strncpy( Data.EnabledExtensionNames[ExtensionIndex].GetData(), createInfo->enabledExtensionNames[ExtensionIndex], XR_MAX_EXTENSION_NAME_SIZE)
97 Записывает в Data.GeneratedInstance значение *instance
99 Вызывает WritePacketData(Data)
```

<a id="sym-794813"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::EncodeDestroyInstance

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPIEncoder.cpp, строка 102 · function

```
void UE::XRScribe::FOpenXRCaptureEncoder::EncodeDestroyInstance(const XrResult Result,const XrInstance instance)
```

AST · строки 102–110

```
104 Объявляет — FOpenXRDestroyInstancePacket Data(Result);
105 Вызывает check(Data.ApiId == EOpenXRAPIPacketId::DestroyInstance)
107 Записывает в Data.Instance значение instance
109 Вызывает WritePacketData(Data)
```

<a id="sym-794814"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::EncodeGetInstanceProperties

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPIEncoder.cpp, строка 112 · function

```
void UE::XRScribe::FOpenXRCaptureEncoder::EncodeGetInstanceProperties(const XrResult Result,const XrInstance instance,const XrInstanceProperties * instanceProperties)
```

AST · строки 112–122

```
115 Объявляет — FOpenXRGetInstancePropertiesPacket Data(Result);
116 Вызывает check(Data.ApiId == EOpenXRAPIPacketId::GetInstanceProperties)
118 Записывает в Data.Instance значение instance
119 Записывает в Data.InstanceProperties значение *instanceProperties
121 Вызывает WritePacketData(Data)
```

<a id="sym-794815"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::EncodePollEvent

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPIEncoder.cpp, строка 124 · function

```
void UE::XRScribe::FOpenXRCaptureEncoder::EncodePollEvent(const XrResult Result,const XrInstance instance,const XrEventDataBuffer * eventData)
```

AST · строки 124–129

```
125 Пустое тело функции.
```

<a id="sym-794816"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::EncodeResultToString

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPIEncoder.cpp, строка 131 · function

```
void UE::XRScribe::FOpenXRCaptureEncoder::EncodeResultToString(const XrResult Result,const XrInstance instance,const XrResult value,const char buffer[XR_MAX_RESULT_STRING_SIZE])
```

AST · строки 131–135

```
132 Пустое тело функции.
```

<a id="sym-794817"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::EncodeStructureTypeToString

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPIEncoder.cpp, строка 137 · function

```
void UE::XRScribe::FOpenXRCaptureEncoder::EncodeStructureTypeToString(const XrResult Result,const XrInstance instance,const XrStructureType value,const char buffer[XR_MAX_STRUCTURE_NAME_SIZE])
```

AST · строки 137–141

```
138 Пустое тело функции.
```

<a id="sym-794818"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::EncodeGetSystem

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPIEncoder.cpp, строка 143 · function

```
void UE::XRScribe::FOpenXRCaptureEncoder::EncodeGetSystem(const XrResult Result,const XrInstance instance,const XrSystemGetInfo * getInfo,const XrSystemId * systemId)
```

AST · строки 143–153

```
145 Объявляет — FOpenXRGetSystemPacket Data(Result);
146 Вызывает check(Data.ApiId == EOpenXRAPIPacketId::GetSystem)
148 Записывает в Data.Instance значение instance
149 Записывает в Data.SystemGetInfo значение *getInfo
150 Записывает в Data.SystemId значение *systemId
152 Вызывает WritePacketData(Data)
```

<a id="sym-794819"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::EncodeGetSystemProperties

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPIEncoder.cpp, строка 155 · function

```
void UE::XRScribe::FOpenXRCaptureEncoder::EncodeGetSystemProperties(const XrResult Result,const XrInstance instance,const XrSystemId systemId,const XrSystemProperties * properties)
```

AST · строки 155–165

```
157 Объявляет — FOpenXRGetSystemPropertiesPacket Data(Result);
158 Вызывает check(Data.ApiId == EOpenXRAPIPacketId::GetSystemProperties)
160 Записывает в Data.Instance значение instance
161 Записывает в Data.SystemId значение systemId
162 Записывает в Data.SystemProperties значение *properties
164 Вызывает WritePacketData(Data)
```

<a id="sym-794820"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::EncodeEnumerateEnvironmentBlendModes

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPIEncoder.cpp, строка 167 · function

```
void UE::XRScribe::FOpenXRCaptureEncoder::EncodeEnumerateEnvironmentBlendModes(const XrResult Result,const XrInstance instance,const XrSystemId systemId,XrViewConfigurationType viewConfigurationType,const uint32_t environmentBlendModeCapacityInput,const uint32_t * environmentBlendModeCountOutput,const XrEnvironmentBlendMode * environmentBlendModes)
```

AST · строки 167–179

```
169 Объявляет — FOpenXREnumerateEnvironmentBlendModesPacket Data(Result);
170 Вызывает check(Data.ApiId == EOpenXRAPIPacketId::EnumerateEnvironmentBlendModes)
172 Записывает в Data.Instance значение instance
173 Записывает в Data.SystemId значение systemId
174 Записывает в Data.ViewConfigurationType значение viewConfigurationType
176 Вызывает Data.EnvironmentBlendModes.Append(environmentBlendModes, NumElementsToWrite(environmentBlendModeCapacityInput, environmentBlendModeCountOutput))
178 Вызывает WritePacketData(Data)
```

<a id="sym-794821"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::EncodeCreateSession

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPIEncoder.cpp, строка 181 · function

```
void UE::XRScribe::FOpenXRCaptureEncoder::EncodeCreateSession(const XrResult Result,const XrInstance instance,const XrSessionCreateInfo * createInfo,const XrSession * session)
```

AST · строки 181–191

```
183 Объявляет — FOpenXRCreateSessionPacket Data(Result);
184 Вызывает check(Data.ApiId == EOpenXRAPIPacketId::CreateSession)
186 Записывает в Data.Instance значение instance
187 Записывает в Data.SessionCreateInfo значение *createInfo
188 Записывает в Data.Session значение *session
190 Вызывает WritePacketData(Data)
```

<a id="sym-794822"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::EncodeDestroySession

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPIEncoder.cpp, строка 193 · function

```
void UE::XRScribe::FOpenXRCaptureEncoder::EncodeDestroySession(const XrResult Result,const XrSession session)
```

AST · строки 193–201

```
195 Объявляет — FOpenXRDestroySessionPacket Data(Result);
196 Вызывает check(Data.ApiId == EOpenXRAPIPacketId::DestroySession)
198 Записывает в Data.Session значение session
200 Вызывает WritePacketData(Data)
```

<a id="sym-794823"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::EncodeEnumerateReferenceSpaces

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPIEncoder.cpp, строка 203 · function

```
void UE::XRScribe::FOpenXRCaptureEncoder::EncodeEnumerateReferenceSpaces(const XrResult Result,const XrSession session,const uint32_t spaceCapacityInput,const uint32_t * spaceCountOutput,const XrReferenceSpaceType * spaces)
```

AST · строки 203–213

```
205 Объявляет — FOpenXREnumerateReferenceSpacesPacket Data(Result);
206 Вызывает check(Data.ApiId == EOpenXRAPIPacketId::EnumerateReferenceSpaces)
208 Записывает в Data.Session значение session
210 Вызывает Data.Spaces.Append(spaces, NumElementsToWrite(spaceCapacityInput, spaceCountOutput))
212 Вызывает WritePacketData(Data)
```

<a id="sym-794824"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::EncodeCreateReferenceSpace

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPIEncoder.cpp, строка 215 · function

```
void UE::XRScribe::FOpenXRCaptureEncoder::EncodeCreateReferenceSpace(const XrResult Result,const XrSession session,const XrReferenceSpaceCreateInfo * createInfo,const XrSpace * space)
```

AST · строки 215–225

```
217 Объявляет — FOpenXRCreateReferenceSpacePacket Data(Result);
218 Вызывает check(Data.ApiId == EOpenXRAPIPacketId::CreateReferenceSpace)
220 Записывает в Data.Session значение session
221 Записывает в Data.ReferenceSpaceCreateInfo значение *createInfo
222 Записывает в Data.Space значение *space
224 Вызывает WritePacketData(Data)
```

<a id="sym-794825"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::EncodeGetReferenceSpaceBoundsRect

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPIEncoder.cpp, строка 227 · function

```
void UE::XRScribe::FOpenXRCaptureEncoder::EncodeGetReferenceSpaceBoundsRect(const XrResult Result,const XrSession session,const XrReferenceSpaceType referenceSpaceType,const XrExtent2Df * bounds)
```

AST · строки 227–237

```
229 Объявляет — FOpenXRGetReferenceSpaceBoundsRectPacket Data(Result);
230 Вызывает check(Data.ApiId == EOpenXRAPIPacketId::GetReferenceSpaceBoundsRect)
232 Записывает в Data.Session значение session
233 Записывает в Data.ReferenceSpaceType значение referenceSpaceType
234 Записывает в Data.Bounds значение *bounds
236 Вызывает WritePacketData(Data)
```

<a id="sym-794826"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::EncodeCreateActionSpace

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPIEncoder.cpp, строка 239 · function

```
void UE::XRScribe::FOpenXRCaptureEncoder::EncodeCreateActionSpace(const XrResult Result,const XrSession session,const XrActionSpaceCreateInfo * createInfo,const XrSpace * space)
```

AST · строки 239–249

```
241 Объявляет — FOpenXRCreateActionSpacePacket Data(Result);
242 Вызывает check(Data.ApiId == EOpenXRAPIPacketId::CreateActionSpace)
244 Записывает в Data.Session значение session
245 Записывает в Data.ActionSpaceCreateInfo значение *createInfo
246 Записывает в Data.Space значение *space
248 Вызывает WritePacketData(Data)
```

<a id="sym-794827"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::EncodeLocateSpace

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPIEncoder.cpp, строка 251 · function

```
void UE::XRScribe::FOpenXRCaptureEncoder::EncodeLocateSpace(const XrResult Result,const XrSpace space,const XrSpace baseSpace,const XrTime time,const XrSpaceLocation * location)
```

AST · строки 251–262

```
253 Объявляет — FOpenXRLocateSpacePacket Data(Result);
254 Вызывает check(Data.ApiId == EOpenXRAPIPacketId::LocateSpace)
256 Записывает в Data.Space значение space
257 Записывает в Data.BaseSpace значение baseSpace
258 Записывает в Data.Time значение time
259 Записывает в Data.Location значение *location
261 Вызывает WritePacketData(Data)
```

<a id="sym-794828"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::EncodeDestroySpace

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPIEncoder.cpp, строка 264 · function

```
void UE::XRScribe::FOpenXRCaptureEncoder::EncodeDestroySpace(const XrResult Result,const XrSpace space)
```

AST · строки 264–272

```
266 Объявляет — FOpenXRDestroySpacePacket Data(Result);
267 Вызывает check(Data.ApiId == EOpenXRAPIPacketId::DestroySpace)
269 Записывает в Data.Space значение space
271 Вызывает WritePacketData(Data)
```

<a id="sym-794829"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::EncodeEnumerateViewConfigurations

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPIEncoder.cpp, строка 274 · function

```
void UE::XRScribe::FOpenXRCaptureEncoder::EncodeEnumerateViewConfigurations(const XrResult Result,const XrInstance instance,const XrSystemId systemId,const uint32_t viewConfigurationTypeCapacityInput,const uint32_t * viewConfigurationTypeCountOutput,const XrViewConfigurationType * viewConfigurationTypes)
```

AST · строки 274–284

```
276 Объявляет — FOpenXREnumerateViewConfigurationsPacket Data(Result);
277 Вызывает check(Data.ApiId == EOpenXRAPIPacketId::EnumerateViewConfigurations)
279 Записывает в Data.Instance значение instance
280 Записывает в Data.SystemId значение systemId
281 Вызывает Data.ViewConfigurationTypes.Append(viewConfigurationTypes, NumElementsToWrite(viewConfigurationTypeCapacityInput, viewConfigurationTypeCountOutput))
283 Вызывает WritePacketData(Data)
```

<a id="sym-794830"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::EncodeGetViewConfigurationProperties

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPIEncoder.cpp, строка 286 · function

```
void UE::XRScribe::FOpenXRCaptureEncoder::EncodeGetViewConfigurationProperties(const XrResult Result,const XrInstance instance,const XrSystemId systemId,const XrViewConfigurationType viewConfigurationType,const XrViewConfigurationProperties * configurationProperties)
```

AST · строки 286–297

```
288 Объявляет — FOpenXRGetViewConfigurationPropertiesPacket Data(Result);
289 Вызывает check(Data.ApiId == EOpenXRAPIPacketId::GetViewConfigurationProperties)
291 Записывает в Data.Instance значение instance
292 Записывает в Data.SystemId значение systemId
293 Записывает в Data.ViewConfigurationType значение viewConfigurationType
294 Записывает в Data.ConfigurationProperties значение *configurationProperties
296 Вызывает WritePacketData(Data)
```

<a id="sym-794831"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::EncodeEnumerateViewConfigurationViews

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPIEncoder.cpp, строка 299 · function

```
void UE::XRScribe::FOpenXRCaptureEncoder::EncodeEnumerateViewConfigurationViews(const XrResult Result,const XrInstance instance,const XrSystemId systemId,const XrViewConfigurationType viewConfigurationType,const uint32_t viewCapacityInput,const uint32_t * viewCountOutput,const XrViewConfigurationView * views)
```

AST · строки 299–310

```
301 Объявляет — FOpenXREnumerateViewConfigurationViewsPacket Data(Result);
302 Вызывает check(Data.ApiId == EOpenXRAPIPacketId::EnumerateViewConfigurationViews)
304 Записывает в Data.Instance значение instance
305 Записывает в Data.SystemId значение systemId
306 Записывает в Data.ViewConfigurationType значение viewConfigurationType
307 Вызывает Data.Views.Append(views, NumElementsToWrite(viewCapacityInput, viewCountOutput))
309 Вызывает WritePacketData(Data)
```

<a id="sym-794832"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::EncodeEnumerateSwapchainFormats

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPIEncoder.cpp, строка 312 · function

```
void UE::XRScribe::FOpenXRCaptureEncoder::EncodeEnumerateSwapchainFormats(const XrResult Result,const XrSession session,const uint32_t formatCapacityInput,const uint32_t * formatCountOutput,int64_t * formats)
```

AST · строки 312–321

```
314 Объявляет — FOpenXREnumerateSwapchainFormatsPacket Data(Result);
315 Вызывает check(Data.ApiId == EOpenXRAPIPacketId::EnumerateSwapchainFormats)
317 Записывает в Data.Session значение session
318 Вызывает Data.Formats.Append(formats, NumElementsToWrite(formatCapacityInput, formatCountOutput))
320 Вызывает WritePacketData(Data)
```

<a id="sym-794833"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::EncodeCreateSwapchain

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPIEncoder.cpp, строка 323 · function

```
void UE::XRScribe::FOpenXRCaptureEncoder::EncodeCreateSwapchain(const XrResult Result,const XrSession session,const XrSwapchainCreateInfo * createInfo,const XrSwapchain * swapchain)
```

AST · строки 323–333

```
325 Объявляет — FOpenXRCreateSwapchainPacket Data(Result);
326 Вызывает check(Data.ApiId == EOpenXRAPIPacketId::CreateSwapchain)
328 Записывает в Data.Session значение session
329 Записывает в Data.SwapchainCreateInfo значение *createInfo
330 Записывает в Data.Swapchain значение *swapchain
332 Вызывает WritePacketData(Data)
```

<a id="sym-794834"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::EncodeDestroySwapchain

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPIEncoder.cpp, строка 335 · function

```
void UE::XRScribe::FOpenXRCaptureEncoder::EncodeDestroySwapchain(const XrResult Result,const XrSwapchain swapchain)
```

AST · строки 335–343

```
337 Объявляет — FOpenXRDestroySwapchainPacket Data(Result);
338 Вызывает check(Data.ApiId == EOpenXRAPIPacketId::DestroySwapchain)
340 Записывает в Data.Swapchain значение swapchain
342 Вызывает WritePacketData(Data)
```

<a id="sym-794835"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::EncodeEnumerateSwapchainImages

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPIEncoder.cpp, строка 345 · function

```
void UE::XRScribe::FOpenXRCaptureEncoder::EncodeEnumerateSwapchainImages(const XrResult Result,const XrSwapchain swapchain,const uint32_t imageCapacityInput,const uint32_t * imageCountOutput,const XrSwapchainImageBaseHeader * images)
```

AST · строки 345–357

```
347 Объявляет — FOpenXREnumerateSwapchainImagesPacket Data(Result);
348 Вызывает check(Data.ApiId == EOpenXRAPIPacketId::EnumerateSwapchainImages)
350 Записывает в Data.Swapchain значение swapchain
351 Вызывает Data.Images.Append(images, NumElementsToWrite(imageCapacityInput, imageCountOutput))
356 Вызывает WritePacketData(Data)
```

<a id="sym-794836"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::EncodeAcquireSwapchainImage

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPIEncoder.cpp, строка 359 · function

```
void UE::XRScribe::FOpenXRCaptureEncoder::EncodeAcquireSwapchainImage(const XrResult Result,const XrSwapchain swapchain,const XrSwapchainImageAcquireInfo * acquireInfo,const uint32_t * index)
```

AST · строки 359–369

```
361 Объявляет — FOpenXRAcquireSwapchainImagePacket Data(Result);
362 Вызывает check(Data.ApiId == EOpenXRAPIPacketId::AcquireSwapchainImage)
364 Записывает в Data.Swapchain значение swapchain
365 Записывает в Data.AcquireInfo значение *acquireInfo
366 Записывает в Data.Index значение *index
368 Вызывает WritePacketData(Data)
```

<a id="sym-794837"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::EncodeWaitSwapchainImage

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPIEncoder.cpp, строка 371 · function

```
void UE::XRScribe::FOpenXRCaptureEncoder::EncodeWaitSwapchainImage(const XrResult Result,const XrSwapchain swapchain,const XrSwapchainImageWaitInfo * waitInfo)
```

AST · строки 371–380

```
373 Объявляет — FOpenXRWaitSwapchainImagePacket Data(Result);
374 Вызывает check(Data.ApiId == EOpenXRAPIPacketId::WaitSwapchainImage)
376 Записывает в Data.Swapchain значение swapchain
377 Записывает в Data.WaitInfo значение *waitInfo
379 Вызывает WritePacketData(Data)
```

<a id="sym-794838"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::EncodeReleaseSwapchainImage

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPIEncoder.cpp, строка 382 · function

```
void UE::XRScribe::FOpenXRCaptureEncoder::EncodeReleaseSwapchainImage(const XrResult Result,const XrSwapchain swapchain,const XrSwapchainImageReleaseInfo * releaseInfo)
```

AST · строки 382–391

```
384 Объявляет — FOpenXRReleaseSwapchainImagePacket Data(Result);
385 Вызывает check(Data.ApiId == EOpenXRAPIPacketId::ReleaseSwapchainImage)
387 Записывает в Data.Swapchain значение swapchain
388 Записывает в Data.ReleaseInfo значение *releaseInfo
390 Вызывает WritePacketData(Data)
```

<a id="sym-794839"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::EncodeBeginSession

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPIEncoder.cpp, строка 393 · function

```
void UE::XRScribe::FOpenXRCaptureEncoder::EncodeBeginSession(const XrResult Result,const XrSession session,const XrSessionBeginInfo * beginInfo)
```

AST · строки 393–402

```
395 Объявляет — FOpenXRBeginSessionPacket Data(Result);
396 Вызывает check(Data.ApiId == EOpenXRAPIPacketId::BeginSession)
398 Записывает в Data.Session значение session
399 Записывает в Data.SessionBeginInfo значение *beginInfo
401 Вызывает WritePacketData(Data)
```

<a id="sym-794840"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::EncodeEndSession

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPIEncoder.cpp, строка 404 · function

```
void UE::XRScribe::FOpenXRCaptureEncoder::EncodeEndSession(const XrResult Result,const XrSession session)
```

AST · строки 404–412

```
406 Объявляет — FOpenXREndSessionPacket Data(Result);
407 Вызывает check(Data.ApiId == EOpenXRAPIPacketId::EndSession)
409 Записывает в Data.Session значение session
411 Вызывает WritePacketData(Data)
```

<a id="sym-794841"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::EncodeRequestExitSession

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPIEncoder.cpp, строка 414 · function

```
void UE::XRScribe::FOpenXRCaptureEncoder::EncodeRequestExitSession(const XrResult Result,const XrSession session)
```

AST · строки 414–422

```
416 Объявляет — FOpenXRRequestExitSessionPacket Data(Result);
417 Вызывает check(Data.ApiId == EOpenXRAPIPacketId::RequestExitSession)
419 Записывает в Data.Session значение session
421 Вызывает WritePacketData(Data)
```

<a id="sym-794842"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::EncodeWaitFrame

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPIEncoder.cpp, строка 424 · function

```
void UE::XRScribe::FOpenXRCaptureEncoder::EncodeWaitFrame(const XrResult Result,const XrSession session,const XrFrameWaitInfo * frameWaitInfo,const XrFrameState * frameState)
```

AST · строки 424–434

```
426 Объявляет — FOpenXRWaitFramePacket Data(Result);
427 Вызывает check(Data.ApiId == EOpenXRAPIPacketId::WaitFrame)
429 Записывает в Data.Session значение session
430 Записывает в Data.FrameWaitInfo значение *frameWaitInfo
431 Записывает в Data.FrameState значение *frameState
433 Вызывает WritePacketData(Data)
```

<a id="sym-794843"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::EncodeBeginFrame

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPIEncoder.cpp, строка 436 · function

```
void UE::XRScribe::FOpenXRCaptureEncoder::EncodeBeginFrame(const XrResult Result,const XrSession session,const XrFrameBeginInfo * frameBeginInfo)
```

AST · строки 436–445

```
438 Объявляет — FOpenXRBeginFramePacket Data(Result);
439 Вызывает check(Data.ApiId == EOpenXRAPIPacketId::BeginFrame)
441 Записывает в Data.Session значение session
442 Записывает в Data.FrameBeginInfo значение *frameBeginInfo
444 Вызывает WritePacketData(Data)
```

<a id="sym-794844"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::EncodeEndFrame

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPIEncoder.cpp, строка 446 · function

```
void UE::XRScribe::FOpenXRCaptureEncoder::EncodeEndFrame(const XrResult Result,const XrSession session,const XrFrameEndInfo * frameEndInfo)
```

AST · строки 446–490

```
448 Объявляет — FOpenXREndFramePacket Data(Result);
449 Вызывает check(Data.ApiId == EOpenXRAPIPacketId::EndFrame)
451 Записывает в Data.Session значение session
452 Записывает в Data.DisplayTime значение frameEndInfo->displayTime
453 Записывает в Data.EnvironmentBlendMode значение frameEndInfo->environmentBlendMode
455 Объявляет — TArray<XrCompositionLayerQuad> QuadLayers;
456 Объявляет — TArray<XrCompositionLayerProjection> ProjectionLayers;
457 Объявляет — TArray<XrCompositionLayerProjectionView> ProjectionViews;
459 Вызывает Data.Layers.Reserve(frameEndInfo->layerCount)
460 Цикл — for (uint32 LayerIndex = 0; LayerIndex < frameEndInfo->layerCount; LayerIndex++)
462   Вызывает Data.Layers.Add(*frameEndInfo->layers[LayerIndex])
464   Если ((*frameEndInfo->layers[LayerIndex]).type == XR_TYPE_COMPOSITION_LAYER_QUAD)
466     Объявляет — const XrCompositionLayerQuad* QuadLayer = reinterpret_cast<const XrCompositionLayerQuad*>(frameEndInfo->layers[LayerIndex]);
467     Вызывает QuadLayers.Add(*QuadLayer)
469   Иначе
469     Если ((*frameEndInfo->layers[LayerIndex]).type == XR_TYPE_COMPOSITION_LAYER_PROJECTION)
471       Объявляет — const XrCompositionLayerProjection* ProjectionLayer = reinterpret_cast<const XrCompositionLayerProjection*>(frameEndInfo->layers[LayerIndex]);
472       Вызывает ProjectionLayers.Add(*ProjectionLayer)
474       Цикл — for (uint32 ViewIndex = 0; ViewIndex < ProjectionLayer->viewCount; ViewIndex++)
476         Вызывает ProjectionViews.Add(ProjectionLayer->views[ViewIndex])
479     Иначе
482       Вызывает check(0)
485 Записывает в Data.QuadLayers значение MoveTemp(QuadLayers)
486 Записывает в Data.ProjectionLayers значение MoveTemp(ProjectionLayers)
487 Записывает в Data.ProjectionViews значение MoveTemp(ProjectionViews)
489 Вызывает WritePacketData(Data)
```

<a id="sym-794845"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::EncodeLocateViews

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPIEncoder.cpp, строка 492 · function

```
void UE::XRScribe::FOpenXRCaptureEncoder::EncodeLocateViews(const XrResult Result,const XrSession session,const XrViewLocateInfo * viewLocateInfo,const XrViewState * viewState,const uint32_t viewCapacityInput,const uint32_t * viewCountOutput,const XrView * views)
```

AST · строки 492–503

```
494 Объявляет — FOpenXRLocateViewsPacket Data(Result);
495 Вызывает check(Data.ApiId == EOpenXRAPIPacketId::LocateViews)
497 Записывает в Data.Session значение session
498 Записывает в Data.ViewLocateInfo значение *viewLocateInfo
499 Записывает в Data.ViewState значение *viewState
500 Вызывает Data.Views.Append(views, NumElementsToWrite(viewCapacityInput, viewCountOutput))
502 Вызывает WritePacketData(Data)
```

<a id="sym-794846"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::EncodeStringToPath

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPIEncoder.cpp, строка 505 · function

```
void UE::XRScribe::FOpenXRCaptureEncoder::EncodeStringToPath(const XrResult Result,const XrInstance instance,const char * pathString,const XrPath * path)
```

AST · строки 505–515

```
507 Объявляет — FOpenXRStringToPathPacket Data(Result);
508 Вызывает check(Data.ApiId == EOpenXRAPIPacketId::StringToPath)
510 Записывает в Data.Instance значение instance
511 Вызывает FCStringAnsi::Strncpy(Data.PathStringToWrite.GetData(), pathString, XR_MAX_PATH_LENGTH)
512 Записывает в Data.GeneratedPath значение *path
514 Вызывает WritePacketData(Data)
```

<a id="sym-794847"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::EncodePathToString

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPIEncoder.cpp, строка 517 · function

```
void UE::XRScribe::FOpenXRCaptureEncoder::EncodePathToString(const XrResult Result,const XrInstance instance,const XrPath path,const uint32_t bufferCapacityInput,const uint32_t * bufferCountOutput,const char * buffer)
```

AST · строки 517–532

```
519 Объявляет — FOpenXRPathToStringPacket Data(Result);
520 Вызывает check(Data.ApiId == EOpenXRAPIPacketId::PathToString)
522 Записывает в Data.Instance значение instance
523 Записывает в Data.ExistingPath значение path
525 Объявляет — const uint32 MaxBufferLen = FMath::Min((uint32)XR_MAX_PATH_LENGTH, NumElementsToWrite(bufferCapacityInput, bufferCountOutput));
526 Если (MaxBufferLen > 0)
528   Вызывает FCStringAnsi::Strncpy(Data.PathStringToRead.GetData(), buffer, MaxBufferLen)
531 Вызывает WritePacketData(Data)
```

<a id="sym-794848"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::EncodeCreateActionSet

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPIEncoder.cpp, строка 534 · function

```
void UE::XRScribe::FOpenXRCaptureEncoder::EncodeCreateActionSet(const XrResult Result,const XrInstance instance,const XrActionSetCreateInfo * createInfo,const XrActionSet * actionSet)
```

AST · строки 534–544

```
536 Объявляет — FOpenXRCreateActionSetPacket Data(Result);
537 Вызывает check(Data.ApiId == EOpenXRAPIPacketId::CreateActionSet)
539 Записывает в Data.Instance значение instance
540 Записывает в Data.ActionSetCreateInfo значение *createInfo
541 Записывает в Data.ActionSet значение *actionSet
543 Вызывает WritePacketData(Data)
```

<a id="sym-794849"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::EncodeDestroyActionSet

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPIEncoder.cpp, строка 546 · function

```
void UE::XRScribe::FOpenXRCaptureEncoder::EncodeDestroyActionSet(const XrResult Result,const XrActionSet actionSet)
```

AST · строки 546–554

```
548 Объявляет — FOpenXRDestroyActionSetPacket Data(Result);
549 Вызывает check(Data.ApiId == EOpenXRAPIPacketId::DestroyActionSet)
551 Записывает в Data.ActionSet значение actionSet
553 Вызывает WritePacketData(Data)
```

<a id="sym-794850"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::EncodeCreateAction

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPIEncoder.cpp, строка 556 · function

```
void UE::XRScribe::FOpenXRCaptureEncoder::EncodeCreateAction(const XrResult Result,const XrActionSet actionSet,const XrActionCreateInfo * createInfo,const XrAction * action)
```

AST · строки 556–572

```
558 Объявляет — FOpenXRCreateActionPacket Data(Result);
559 Вызывает check(Data.ApiId == EOpenXRAPIPacketId::CreateAction)
561 Записывает в Data.ActionSet значение actionSet
562 Вызывает FCStringAnsi::Strncpy(Data.ActionName.GetData(), createInfo->actionName, XR_MAX_ACTION_NAME_SIZE)
563 Записывает в Data.ActionType значение createInfo->actionType
564 Если (createInfo->countSubactionPaths > 0)
566   Вызывает Data.SubactionPaths.Append(createInfo->subactionPaths, createInfo->countSubactionPaths)
568 Вызывает FCStringAnsi::Strncpy(Data.LocalizedActionName.GetData(), createInfo->localizedActionName, XR_MAX_LOCALIZED_ACTION_NAME_SIZE)
569 Записывает в Data.Action значение *action
571 Вызывает WritePacketData(Data)
```

<a id="sym-794851"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::EncodeDestroyAction

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPIEncoder.cpp, строка 574 · function

```
void UE::XRScribe::FOpenXRCaptureEncoder::EncodeDestroyAction(const XrResult Result,const XrAction action)
```

AST · строки 574–582

```
576 Объявляет — FOpenXRDestroyActionPacket Data(Result);
577 Вызывает check(Data.ApiId == EOpenXRAPIPacketId::DestroyAction)
579 Записывает в Data.Action значение action
581 Вызывает WritePacketData(Data)
```

<a id="sym-794852"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::EncodeSuggestInteractionProfileBindings

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPIEncoder.cpp, строка 584 · function

```
void UE::XRScribe::FOpenXRCaptureEncoder::EncodeSuggestInteractionProfileBindings(const XrResult Result,const XrInstance instance,const XrInteractionProfileSuggestedBinding * suggestedBindings)
```

AST · строки 584–597

```
586 Объявляет — FOpenXRSuggestInteractionProfileBindingsPacket Data(Result);
587 Вызывает check(Data.ApiId == EOpenXRAPIPacketId::SuggestInteractionProfileBindings)
589 Записывает в Data.Instance значение instance
590 Записывает в Data.InteractionProfile значение suggestedBindings->interactionProfile
591 Если (suggestedBindings->countSuggestedBindings > 0)
593   Вызывает Data.SuggestedBindings.Append(suggestedBindings->suggestedBindings, suggestedBindings->countSuggestedBindings)
596 Вызывает WritePacketData(Data)
```

<a id="sym-794853"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::EncodeAttachSessionActionSets

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPIEncoder.cpp, строка 599 · function

```
void UE::XRScribe::FOpenXRCaptureEncoder::EncodeAttachSessionActionSets(const XrResult Result,const XrSession session,const XrSessionActionSetsAttachInfo * attachInfo)
```

AST · строки 599–611

```
601 Объявляет — FOpenXRAttachSessionActionSetsPacket Data(Result);
602 Вызывает check(Data.ApiId == EOpenXRAPIPacketId::AttachSessionActionSets)
604 Записывает в Data.Session значение session
605 Если (attachInfo->countActionSets > 0)
607   Вызывает Data.ActionSets.Append(attachInfo->actionSets, attachInfo->countActionSets)
610 Вызывает WritePacketData(Data)
```

<a id="sym-794854"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::EncodeGetCurrentInteractionProfile

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPIEncoder.cpp, строка 613 · function

```
void UE::XRScribe::FOpenXRCaptureEncoder::EncodeGetCurrentInteractionProfile(const XrResult Result,const XrSession session,const XrPath topLevelUserPath,const XrInteractionProfileState * interactionProfile)
```

AST · строки 613–623

```
615 Объявляет — FOpenXRGetCurrentInteractionProfilePacket Data(Result);
616 Вызывает check(Data.ApiId == EOpenXRAPIPacketId::GetCurrentInteractionProfile)
618 Записывает в Data.Session значение session
619 Записывает в Data.TopLevelUserPath значение topLevelUserPath
620 Записывает в Data.InteractionProfile значение *interactionProfile
622 Вызывает WritePacketData(Data)
```

<a id="sym-794855"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::EncodeGetActionStateBoolean

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPIEncoder.cpp, строка 625 · function

```
void UE::XRScribe::FOpenXRCaptureEncoder::EncodeGetActionStateBoolean(const XrResult Result,const XrSession session,const XrActionStateGetInfo * getInfo,const XrActionStateBoolean * state)
```

AST · строки 625–635

```
627 Объявляет — FOpenXRGetActionStateBooleanPacket Data(Result);
628 Вызывает check(Data.ApiId == EOpenXRAPIPacketId::GetActionStateBoolean)
630 Записывает в Data.Session значение session
631 Записывает в Data.GetInfoBoolean значение *getInfo
632 Записывает в Data.BooleanState значение *state
634 Вызывает WritePacketData(Data)
```

<a id="sym-794856"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::EncodeGetActionStateFloat

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPIEncoder.cpp, строка 637 · function

```
void UE::XRScribe::FOpenXRCaptureEncoder::EncodeGetActionStateFloat(const XrResult Result,const XrSession session,const XrActionStateGetInfo * getInfo,const XrActionStateFloat * state)
```

AST · строки 637–647

```
639 Объявляет — FOpenXRGetActionStateFloatPacket Data(Result);
640 Вызывает check(Data.ApiId == EOpenXRAPIPacketId::GetActionStateFloat)
642 Записывает в Data.Session значение session
643 Записывает в Data.GetInfoFloat значение *getInfo
644 Записывает в Data.FloatState значение *state
646 Вызывает WritePacketData(Data)
```

<a id="sym-794857"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::EncodeGetActionStateVector2f

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPIEncoder.cpp, строка 648 · function

```
void UE::XRScribe::FOpenXRCaptureEncoder::EncodeGetActionStateVector2f(const XrResult Result,const XrSession session,const XrActionStateGetInfo * getInfo,const XrActionStateVector2f * state)
```

AST · строки 648–658

```
650 Объявляет — FOpenXRGetActionStateVector2fPacket Data(Result);
651 Вызывает check(Data.ApiId == EOpenXRAPIPacketId::GetActionStateVector2F)
653 Записывает в Data.Session значение session
654 Записывает в Data.GetInfoVector2f значение *getInfo
655 Записывает в Data.Vector2fState значение *state
657 Вызывает WritePacketData(Data)
```

<a id="sym-794858"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::EncodeGetActionStatePose

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPIEncoder.cpp, строка 659 · function

```
void UE::XRScribe::FOpenXRCaptureEncoder::EncodeGetActionStatePose(const XrResult Result,const XrSession session,const XrActionStateGetInfo * getInfo,const XrActionStatePose * state)
```

AST · строки 659–669

```
661 Объявляет — FOpenXRGetActionStatePosePacket Data(Result);
662 Вызывает check(Data.ApiId == EOpenXRAPIPacketId::GetActionStatePose)
664 Записывает в Data.Session значение session
665 Записывает в Data.GetInfoPose значение *getInfo
666 Записывает в Data.PoseState значение *state
668 Вызывает WritePacketData(Data)
```

<a id="sym-794859"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::EncodeSyncActions

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPIEncoder.cpp, строка 671 · function

```
void UE::XRScribe::FOpenXRCaptureEncoder::EncodeSyncActions(const XrResult Result,const XrSession session,const XrActionsSyncInfo * syncInfo)
```

AST · строки 671–683

```
673 Объявляет — FOpenXRSyncActionsPacket Data(Result);
674 Вызывает check(Data.ApiId == EOpenXRAPIPacketId::SyncActions)
676 Записывает в Data.Session значение session
677 Если (syncInfo->countActiveActionSets > 0)
679   Вызывает Data.ActiveActionSets.Append(syncInfo->activeActionSets, syncInfo->countActiveActionSets)
682 Вызывает WritePacketData(Data)
```

<a id="sym-794860"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::EncodeEnumerateBoundSourcesForAction

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPIEncoder.cpp, строка 685 · function

```
void UE::XRScribe::FOpenXRCaptureEncoder::EncodeEnumerateBoundSourcesForAction(const XrResult Result,const XrSession session,const XrBoundSourcesForActionEnumerateInfo * enumerateInfo,const uint32_t sourceCapacityInput,const uint32_t * sourceCountOutput,const XrPath * sources)
```

AST · строки 685–700

```
686 Пустое тело функции.
```

<a id="sym-794861"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::EncodeGetInputSourceLocalizedName

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPIEncoder.cpp, строка 702 · function

```
void UE::XRScribe::FOpenXRCaptureEncoder::EncodeGetInputSourceLocalizedName(const XrResult Result,const XrSession session,const XrInputSourceLocalizedNameGetInfo * getInfo,const uint32_t bufferCapacityInput,const uint32_t * bufferCountOutput,const char * buffer)
```

AST · строки 702–718

```
703 Пустое тело функции.
```

<a id="sym-794862"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::EncodeApplyHapticFeedback

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPIEncoder.cpp, строка 720 · function

```
void UE::XRScribe::FOpenXRCaptureEncoder::EncodeApplyHapticFeedback(const XrResult Result,const XrSession session,const XrHapticActionInfo * hapticActionInfo,const XrHapticBaseHeader * hapticFeedback)
```

AST · строки 720–732

```
722 Объявляет — FOpenXRApplyHapticFeedbackPacket Data(Result);
723 Вызывает check(Data.ApiId == EOpenXRAPIPacketId::ApplyHapticFeedback)
725 Записывает в Data.Session значение session
726 Записывает в Data.HapticActionInfo значение *hapticActionInfo
727 Записывает в Data.HapticFeedback значение *hapticFeedback
731 Вызывает WritePacketData(Data)
```

<a id="sym-794863"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::EncodeStopHapticFeedback

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPIEncoder.cpp, строка 734 · function

```
void UE::XRScribe::FOpenXRCaptureEncoder::EncodeStopHapticFeedback(const XrResult Result,const XrSession session,const XrHapticActionInfo * hapticActionInfo)
```

AST · строки 734–743

```
736 Объявляет — FOpenXRStopHapticFeedbackPacket Data(Result);
737 Вызывает check(Data.ApiId == EOpenXRAPIPacketId::StopHapticFeedback)
739 Записывает в Data.Session значение session
740 Записывает в Data.HapticActionInfo значение *hapticActionInfo
742 Вызывает WritePacketData(Data)
```

<a id="sym-794864"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::EncodeInitializeLoaderKHR

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPIEncoder.cpp, строка 746 · function

```
void UE::XRScribe::FOpenXRCaptureEncoder::EncodeInitializeLoaderKHR(const XrResult Result,const XrLoaderInitInfoBaseHeaderKHR * loaderInitInfo)
```

AST · строки 746–756

```
748 Объявляет — FOpenXRInitializeLoaderKHRPacket Data(Result);
749 Вызывает check(Data.ApiId == EOpenXRAPIPacketId::InitializeLoaderKHR)
751 Записывает в Data.LoaderInitInfo значение *loaderInitInfo
753 Вызывает check(0)
755 Вызывает WritePacketData(Data)
```

<a id="sym-794865"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::EncodeGetVisibilityMaskKHR

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPIEncoder.cpp, строка 759 · function

```
void UE::XRScribe::FOpenXRCaptureEncoder::EncodeGetVisibilityMaskKHR(const XrResult Result,const XrSession session,const XrViewConfigurationType viewConfigurationType,const uint32_t viewIndex,const XrVisibilityMaskTypeKHR visibilityMaskType,const XrVisibilityMaskKHR * visibilityMask)
```

AST · строки 759–773

```
761 Объявляет — FOpenXRGetVisibilityMaskKHRPacket Data(Result);
762 Вызывает check(Data.ApiId == EOpenXRAPIPacketId::GetVisibilityMaskKHR)
764 Записывает в Data.Session значение session
765 Записывает в Data.ViewConfigurationType значение viewConfigurationType
766 Записывает в Data.ViewIndex значение viewIndex
767 Записывает в Data.VisibilityMaskType значение visibilityMaskType
769 Вызывает Data.Vertices.Append(visibilityMask->vertices, NumElementsToWrite(visibilityMask->vertexCapacityInput, &visibilityMask->vertexCountOutput))
770 Вызывает Data.Indices.Append(visibilityMask->indices, NumElementsToWrite(visibilityMask->indexCapacityInput, &visibilityMask->indexCountOutput))
772 Вызывает WritePacketData(Data)
```

<a id="sym-794866"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::EncodeGetD3D11GraphicsRequirementsKHR

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPIEncoder.cpp, строка 776 · function

```
void UE::XRScribe::FOpenXRCaptureEncoder::EncodeGetD3D11GraphicsRequirementsKHR(const XrResult Result,const XrInstance instance,const XrSystemId systemId,const XrGraphicsRequirementsD3D11KHR * graphicsRequirements)
```

AST · строки 776–786

```
778 Объявляет — FOpenXRGetD3D11GraphicsRequirementsKHRPacket Data(Result);
779 Вызывает check(Data.ApiId == EOpenXRAPIPacketId::GetD3D11GraphicsRequirementsKHR)
781 Записывает в Data.Instance значение instance
782 Записывает в Data.SystemId значение systemId
783 Записывает в Data.GraphicsRequirementsD3D11 значение *graphicsRequirements
785 Вызывает WritePacketData(Data)
```

<a id="sym-794867"></a>

## UE::XRScribe::FOpenXRCaptureEncoder::EncodeGetD3D12GraphicsRequirementsKHR

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPIEncoder.cpp, строка 790 · function

```
void UE::XRScribe::FOpenXRCaptureEncoder::EncodeGetD3D12GraphicsRequirementsKHR(const XrResult Result,const XrInstance instance,const XrSystemId systemId,const XrGraphicsRequirementsD3D12KHR * graphicsRequirements)
```

AST · строки 790–800

```
792 Объявляет — FOpenXRGetD3D12GraphicsRequirementsKHRPacket Data(Result);
793 Вызывает check(Data.ApiId == EOpenXRAPIPacketId::GetD3D12GraphicsRequirementsKHR)
795 Записывает в Data.Instance значение instance
796 Записывает в Data.SystemId значение systemId
797 Записывает в Data.GraphicsRequirementsD3D12 значение *graphicsRequirements
799 Вызывает WritePacketData(Data)
```

<a id="sym-794868"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPISurface.cpp, строка 19 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogXRScribeAPI,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-794869"></a>

## UE::XRScribe::xrGetInstanceProcAddr

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPISurface.cpp, строка 51 · function

```
XRAPI_ATTR XrResult XRAPI_CALL UE::XRScribe::xrGetInstanceProcAddr(XrInstance instance,const char * name,PFN_xrVoidFunction * function)
```

AST · строки 51–98

```
59 Если (instance == XR_NULL_HANDLE)
61   Объявляет — PFN_xrVoidFunction* itr = GlobalFunctionMap.Find(name);
62   Если (itr)
64     Записывает в *function значение *itr
65     Возвращает XrResult::XR_SUCCESS
67   Иначе
69     Записывает в *function значение nullptr
70     Возвращает XrResult::XR_ERROR_HANDLE_INVALID
74 Иначе
76   Объявляет — PFN_xrVoidFunction* itr = InstanceFunctionMap.Find(name);
77   Если (itr)
79     Если (ExtensionFunctionGateMap.Contains(name))
81       Объявляет — IOpenXRAPILayerManager& APISurface = IOpenXRAPILayerManager::Get();
82       Если (!APISurface.GetActiveLayer()->SupportsInstanceExtension(StringCast<ANSICHAR>(*ExtensionFunctionGateMap[name]).Get()))
84         Записывает в *function значение nullptr
85         Возвращает XrResult::XR_ERROR_FUNCTION_UNSUPPORTED
89     Записывает в *function значение *itr
90     Возвращает XrResult::XR_SUCCESS
92   Иначе
94     Записывает в *function значение nullptr
95     Возвращает XrResult::XR_ERROR_FUNCTION_UNSUPPORTED
```

<a id="sym-794870"></a>

## UE::XRScribe::xrEnumerateApiLayerProperties

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPISurface.cpp, строка 102 · function

```
XRAPI_ATTR XrResult XRAPI_CALL UE::XRScribe::xrEnumerateApiLayerProperties(uint32_t propertyCapacityInput,uint32_t * propertyCountOutput,XrApiLayerProperties * properties)
```

AST · строки 102–109

```
107 Объявляет — IOpenXRAPILayerManager& APISurface = IOpenXRAPILayerManager::Get();
108 Возвращает APISurface.GetActiveLayer()->XrLayerEnumerateApiLayerProperties(propertyCapacityInput, propertyCountOutput, properties)
```

<a id="sym-794871"></a>

## UE::XRScribe::xrEnumerateInstanceExtensionProperties

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPISurface.cpp, строка 111 · function

```
XRAPI_ATTR XrResult XRAPI_CALL UE::XRScribe::xrEnumerateInstanceExtensionProperties(const char * layerName,uint32_t propertyCapacityInput,uint32_t * propertyCountOutput,XrExtensionProperties * properties)
```

AST · строки 111–119

```
117 Объявляет — IOpenXRAPILayerManager& APISurface = IOpenXRAPILayerManager::Get();
118 Возвращает APISurface.GetActiveLayer()->XrLayerEnumerateInstanceExtensionProperties(layerName, propertyCapacityInput, propertyCountOutput, properties)
```

<a id="sym-794872"></a>

## UE::XRScribe::xrCreateInstance

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPISurface.cpp, строка 121 · function

```
XRAPI_ATTR XrResult XRAPI_CALL UE::XRScribe::xrCreateInstance(const XrInstanceCreateInfo * createInfo,XrInstance * instance)
```

AST · строки 121–127

```
125 Объявляет — IOpenXRAPILayerManager& APISurface = IOpenXRAPILayerManager::Get();
126 Возвращает APISurface.GetActiveLayer()->XrLayerCreateInstance(createInfo, instance)
```

<a id="sym-794873"></a>

## UE::XRScribe::xrDestroyInstance

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPISurface.cpp, строка 131 · function

```
XRAPI_ATTR XrResult XRAPI_CALL UE::XRScribe::xrDestroyInstance(XrInstance instance)
```

AST · строки 131–136

```
134 Объявляет — IOpenXRAPILayerManager& APISurface = IOpenXRAPILayerManager::Get();
135 Возвращает APISurface.GetActiveLayer()->XrLayerDestroyInstance(instance)
```

<a id="sym-794874"></a>

## UE::XRScribe::xrGetInstanceProperties

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPISurface.cpp, строка 138 · function

```
XRAPI_ATTR XrResult XRAPI_CALL UE::XRScribe::xrGetInstanceProperties(XrInstance instance,XrInstanceProperties * instanceProperties)
```

AST · строки 138–144

```
142 Объявляет — IOpenXRAPILayerManager& APISurface = IOpenXRAPILayerManager::Get();
143 Возвращает APISurface.GetActiveLayer()->XrLayerGetInstanceProperties(instance, instanceProperties)
```

<a id="sym-794875"></a>

## UE::XRScribe::xrPollEvent

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPISurface.cpp, строка 146 · function

```
XRAPI_ATTR XrResult XRAPI_CALL UE::XRScribe::xrPollEvent(XrInstance instance,XrEventDataBuffer * eventData)
```

AST · строки 146–152

```
150 Объявляет — IOpenXRAPILayerManager& APISurface = IOpenXRAPILayerManager::Get();
151 Возвращает APISurface.GetActiveLayer()->XrLayerPollEvent(instance, eventData)
```

<a id="sym-794876"></a>

## UE::XRScribe::xrResultToString

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPISurface.cpp, строка 154 · function

```
XRAPI_ATTR XrResult XRAPI_CALL UE::XRScribe::xrResultToString(XrInstance instance,XrResult value,char buffer[XR_MAX_RESULT_STRING_SIZE])
```

AST · строки 154–161

```
159 Объявляет — IOpenXRAPILayerManager& APISurface = IOpenXRAPILayerManager::Get();
160 Возвращает APISurface.GetActiveLayer()->XrLayerResultToString(instance, value, buffer)
```

<a id="sym-794877"></a>

## UE::XRScribe::xrStructureTypeToString

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPISurface.cpp, строка 163 · function

```
XRAPI_ATTR XrResult XRAPI_CALL UE::XRScribe::xrStructureTypeToString(XrInstance instance,XrStructureType value,char buffer[XR_MAX_STRUCTURE_NAME_SIZE])
```

AST · строки 163–170

```
168 Объявляет — IOpenXRAPILayerManager& APISurface = IOpenXRAPILayerManager::Get();
169 Возвращает APISurface.GetActiveLayer()->XrLayerStructureTypeToString(instance, value, buffer)
```

<a id="sym-794878"></a>

## UE::XRScribe::xrGetSystem

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPISurface.cpp, строка 172 · function

```
XRAPI_ATTR XrResult XRAPI_CALL UE::XRScribe::xrGetSystem(XrInstance instance,const XrSystemGetInfo * getInfo,XrSystemId * systemId)
```

AST · строки 172–179

```
177 Объявляет — IOpenXRAPILayerManager& APISurface = IOpenXRAPILayerManager::Get();
178 Возвращает APISurface.GetActiveLayer()->XrLayerGetSystem(instance, getInfo, systemId)
```

<a id="sym-794879"></a>

## UE::XRScribe::xrGetSystemProperties

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPISurface.cpp, строка 181 · function

```
XRAPI_ATTR XrResult XRAPI_CALL UE::XRScribe::xrGetSystemProperties(XrInstance instance,XrSystemId systemId,XrSystemProperties * properties)
```

AST · строки 181–188

```
186 Объявляет — IOpenXRAPILayerManager& APISurface = IOpenXRAPILayerManager::Get();
187 Возвращает APISurface.GetActiveLayer()->XrLayerGetSystemProperties(instance, systemId, properties)
```

<a id="sym-794880"></a>

## UE::XRScribe::xrEnumerateEnvironmentBlendModes

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPISurface.cpp, строка 190 · function

```
XRAPI_ATTR XrResult XRAPI_CALL UE::XRScribe::xrEnumerateEnvironmentBlendModes(XrInstance instance,XrSystemId systemId,XrViewConfigurationType viewConfigurationType,uint32_t environmentBlendModeCapacityInput,uint32_t * environmentBlendModeCountOutput,XrEnvironmentBlendMode * environmentBlendModes)
```

AST · строки 190–200

```
198 Объявляет — IOpenXRAPILayerManager& APISurface = IOpenXRAPILayerManager::Get();
199 Возвращает APISurface.GetActiveLayer()->XrLayerEnumerateEnvironmentBlendModes(instance, systemId, viewConfigurationType, environmentBlendModeCapacityInput, environmentBlendModeCountOutput,environmentBlendModes)
```

<a id="sym-794881"></a>

## UE::XRScribe::xrCreateSession

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPISurface.cpp, строка 202 · function

```
XRAPI_ATTR XrResult XRAPI_CALL UE::XRScribe::xrCreateSession(XrInstance instance,const XrSessionCreateInfo * createInfo,XrSession * session)
```

AST · строки 202–209

```
207 Объявляет — IOpenXRAPILayerManager& APISurface = IOpenXRAPILayerManager::Get();
208 Возвращает APISurface.GetActiveLayer()->XrLayerCreateSession(instance, createInfo, session)
```

<a id="sym-794882"></a>

## UE::XRScribe::xrDestroySession

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPISurface.cpp, строка 211 · function

```
XRAPI_ATTR XrResult XRAPI_CALL UE::XRScribe::xrDestroySession(XrSession session)
```

AST · строки 211–216

```
214 Объявляет — IOpenXRAPILayerManager& APISurface = IOpenXRAPILayerManager::Get();
215 Возвращает APISurface.GetActiveLayer()->XrLayerDestroySession(session)
```

<a id="sym-794883"></a>

## UE::XRScribe::xrEnumerateReferenceSpaces

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPISurface.cpp, строка 218 · function

```
XRAPI_ATTR XrResult XRAPI_CALL UE::XRScribe::xrEnumerateReferenceSpaces(XrSession session,uint32_t spaceCapacityInput,uint32_t * spaceCountOutput,XrReferenceSpaceType * spaces)
```

AST · строки 218–226

```
224 Объявляет — IOpenXRAPILayerManager& APISurface = IOpenXRAPILayerManager::Get();
225 Возвращает APISurface.GetActiveLayer()->XrLayerEnumerateReferenceSpaces(session, spaceCapacityInput, spaceCountOutput, spaces)
```

<a id="sym-794884"></a>

## UE::XRScribe::xrCreateReferenceSpace

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPISurface.cpp, строка 228 · function

```
XRAPI_ATTR XrResult XRAPI_CALL UE::XRScribe::xrCreateReferenceSpace(XrSession session,const XrReferenceSpaceCreateInfo * createInfo,XrSpace * space)
```

AST · строки 228–235

```
233 Объявляет — IOpenXRAPILayerManager& APISurface = IOpenXRAPILayerManager::Get();
234 Возвращает APISurface.GetActiveLayer()->XrLayerCreateReferenceSpace(session, createInfo, space)
```

<a id="sym-794885"></a>

## UE::XRScribe::xrGetReferenceSpaceBoundsRect

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPISurface.cpp, строка 237 · function

```
XRAPI_ATTR XrResult XRAPI_CALL UE::XRScribe::xrGetReferenceSpaceBoundsRect(XrSession session,XrReferenceSpaceType referenceSpaceType,XrExtent2Df * bounds)
```

AST · строки 237–244

```
242 Объявляет — IOpenXRAPILayerManager& APISurface = IOpenXRAPILayerManager::Get();
243 Возвращает APISurface.GetActiveLayer()->XrLayerGetReferenceSpaceBoundsRect(session, referenceSpaceType, bounds)
```

<a id="sym-794886"></a>

## UE::XRScribe::xrCreateActionSpace

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPISurface.cpp, строка 246 · function

```
XRAPI_ATTR XrResult XRAPI_CALL UE::XRScribe::xrCreateActionSpace(XrSession session,const XrActionSpaceCreateInfo * createInfo,XrSpace * space)
```

AST · строки 246–253

```
251 Объявляет — IOpenXRAPILayerManager& APISurface = IOpenXRAPILayerManager::Get();
252 Возвращает APISurface.GetActiveLayer()->XrLayerCreateActionSpace(session, createInfo, space)
```

<a id="sym-794887"></a>

## UE::XRScribe::xrLocateSpace

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPISurface.cpp, строка 255 · function

```
XRAPI_ATTR XrResult XRAPI_CALL UE::XRScribe::xrLocateSpace(XrSpace space,XrSpace baseSpace,XrTime time,XrSpaceLocation * location)
```

AST · строки 255–263

```
261 Объявляет — IOpenXRAPILayerManager& APISurface = IOpenXRAPILayerManager::Get();
262 Возвращает APISurface.GetActiveLayer()->XrLayerLocateSpace(space, baseSpace, time, location)
```

<a id="sym-794888"></a>

## UE::XRScribe::xrDestroySpace

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPISurface.cpp, строка 265 · function

```
XRAPI_ATTR XrResult XRAPI_CALL UE::XRScribe::xrDestroySpace(XrSpace space)
```

AST · строки 265–270

```
268 Объявляет — IOpenXRAPILayerManager& APISurface = IOpenXRAPILayerManager::Get();
269 Возвращает APISurface.GetActiveLayer()->XrLayerDestroySpace(space)
```

<a id="sym-794889"></a>

## UE::XRScribe::xrEnumerateViewConfigurations

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPISurface.cpp, строка 272 · function

```
XRAPI_ATTR XrResult XRAPI_CALL UE::XRScribe::xrEnumerateViewConfigurations(XrInstance instance,XrSystemId systemId,uint32_t viewConfigurationTypeCapacityInput,uint32_t * viewConfigurationTypeCountOutput,XrViewConfigurationType * viewConfigurationTypes)
```

AST · строки 272–281

```
279 Объявляет — IOpenXRAPILayerManager& APISurface = IOpenXRAPILayerManager::Get();
280 Возвращает APISurface.GetActiveLayer()->XrLayerEnumerateViewConfigurations(instance, systemId, viewConfigurationTypeCapacityInput, viewConfigurationTypeCountOutput, viewConfigurationTypes)
```

<a id="sym-794890"></a>

## UE::XRScribe::xrGetViewConfigurationProperties

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPISurface.cpp, строка 283 · function

```
XRAPI_ATTR XrResult XRAPI_CALL UE::XRScribe::xrGetViewConfigurationProperties(XrInstance instance,XrSystemId systemId,XrViewConfigurationType viewConfigurationType,XrViewConfigurationProperties * configurationProperties)
```

AST · строки 283–291

```
289 Объявляет — IOpenXRAPILayerManager& APISurface = IOpenXRAPILayerManager::Get();
290 Возвращает APISurface.GetActiveLayer()->XrLayerGetViewConfigurationProperties(instance, systemId, viewConfigurationType, configurationProperties)
```

<a id="sym-794891"></a>

## UE::XRScribe::xrEnumerateViewConfigurationViews

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPISurface.cpp, строка 293 · function

```
XRAPI_ATTR XrResult XRAPI_CALL UE::XRScribe::xrEnumerateViewConfigurationViews(XrInstance instance,XrSystemId systemId,XrViewConfigurationType viewConfigurationType,uint32_t viewCapacityInput,uint32_t * viewCountOutput,XrViewConfigurationView * views)
```

AST · строки 293–303

```
301 Объявляет — IOpenXRAPILayerManager& APISurface = IOpenXRAPILayerManager::Get();
302 Возвращает APISurface.GetActiveLayer()->XrLayerEnumerateViewConfigurationViews(instance, systemId, viewConfigurationType, viewCapacityInput, viewCountOutput, views)
```

<a id="sym-794892"></a>

## UE::XRScribe::xrEnumerateSwapchainFormats

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPISurface.cpp, строка 305 · function

```
XRAPI_ATTR XrResult XRAPI_CALL UE::XRScribe::xrEnumerateSwapchainFormats(XrSession session,uint32_t formatCapacityInput,uint32_t * formatCountOutput,int64_t * formats)
```

AST · строки 305–313

```
311 Объявляет — IOpenXRAPILayerManager& APISurface = IOpenXRAPILayerManager::Get();
312 Возвращает APISurface.GetActiveLayer()->XrLayerEnumerateSwapchainFormats(session, formatCapacityInput, formatCountOutput, formats)
```

<a id="sym-794893"></a>

## UE::XRScribe::xrCreateSwapchain

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPISurface.cpp, строка 315 · function

```
XRAPI_ATTR XrResult XRAPI_CALL UE::XRScribe::xrCreateSwapchain(XrSession session,const XrSwapchainCreateInfo * createInfo,XrSwapchain * swapchain)
```

AST · строки 315–322

```
320 Объявляет — IOpenXRAPILayerManager& APISurface = IOpenXRAPILayerManager::Get();
321 Возвращает APISurface.GetActiveLayer()->XrLayerCreateSwapchain(session, createInfo, swapchain)
```

<a id="sym-794894"></a>

## UE::XRScribe::xrDestroySwapchain

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPISurface.cpp, строка 324 · function

```
XRAPI_ATTR XrResult XRAPI_CALL UE::XRScribe::xrDestroySwapchain(XrSwapchain swapchain)
```

AST · строки 324–329

```
327 Объявляет — IOpenXRAPILayerManager& APISurface = IOpenXRAPILayerManager::Get();
328 Возвращает APISurface.GetActiveLayer()->XrLayerDestroySwapchain(swapchain)
```

<a id="sym-794895"></a>

## UE::XRScribe::xrEnumerateSwapchainImages

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPISurface.cpp, строка 331 · function

```
XRAPI_ATTR XrResult XRAPI_CALL UE::XRScribe::xrEnumerateSwapchainImages(XrSwapchain swapchain,uint32_t imageCapacityInput,uint32_t * imageCountOutput,XrSwapchainImageBaseHeader * images)
```

AST · строки 331–339

```
337 Объявляет — IOpenXRAPILayerManager& APISurface = IOpenXRAPILayerManager::Get();
338 Возвращает APISurface.GetActiveLayer()->XrLayerEnumerateSwapchainImages(swapchain, imageCapacityInput, imageCountOutput, images)
```

<a id="sym-794896"></a>

## UE::XRScribe::xrAcquireSwapchainImage

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPISurface.cpp, строка 341 · function

```
XRAPI_ATTR XrResult XRAPI_CALL UE::XRScribe::xrAcquireSwapchainImage(XrSwapchain swapchain,const XrSwapchainImageAcquireInfo * acquireInfo,uint32_t * index)
```

AST · строки 341–348

```
346 Объявляет — IOpenXRAPILayerManager& APISurface = IOpenXRAPILayerManager::Get();
347 Возвращает APISurface.GetActiveLayer()->XrLayerAcquireSwapchainImage(swapchain, acquireInfo, index)
```

<a id="sym-794897"></a>

## UE::XRScribe::xrWaitSwapchainImage

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPISurface.cpp, строка 350 · function

```
XRAPI_ATTR XrResult XRAPI_CALL UE::XRScribe::xrWaitSwapchainImage(XrSwapchain swapchain,const XrSwapchainImageWaitInfo * waitInfo)
```

AST · строки 350–356

```
354 Объявляет — IOpenXRAPILayerManager& APISurface = IOpenXRAPILayerManager::Get();
355 Возвращает APISurface.GetActiveLayer()->XrLayerWaitSwapchainImage(swapchain, waitInfo)
```

<a id="sym-794898"></a>

## UE::XRScribe::xrReleaseSwapchainImage

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPISurface.cpp, строка 358 · function

```
XRAPI_ATTR XrResult XRAPI_CALL UE::XRScribe::xrReleaseSwapchainImage(XrSwapchain swapchain,const XrSwapchainImageReleaseInfo * releaseInfo)
```

AST · строки 358–364

```
362 Объявляет — IOpenXRAPILayerManager& APISurface = IOpenXRAPILayerManager::Get();
363 Возвращает APISurface.GetActiveLayer()->XrLayerReleaseSwapchainImage(swapchain, releaseInfo)
```

<a id="sym-794899"></a>

## UE::XRScribe::xrBeginSession

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPISurface.cpp, строка 366 · function

```
XRAPI_ATTR XrResult XRAPI_CALL UE::XRScribe::xrBeginSession(XrSession session,const XrSessionBeginInfo * beginInfo)
```

AST · строки 366–372

```
370 Объявляет — IOpenXRAPILayerManager& APISurface = IOpenXRAPILayerManager::Get();
371 Возвращает APISurface.GetActiveLayer()->XrLayerBeginSession(session, beginInfo)
```

<a id="sym-794900"></a>

## UE::XRScribe::xrEndSession

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPISurface.cpp, строка 374 · function

```
XRAPI_ATTR XrResult XRAPI_CALL UE::XRScribe::xrEndSession(XrSession session)
```

AST · строки 374–379

```
377 Объявляет — IOpenXRAPILayerManager& APISurface = IOpenXRAPILayerManager::Get();
378 Возвращает APISurface.GetActiveLayer()->XrLayerEndSession(session)
```

<a id="sym-794901"></a>

## UE::XRScribe::xrRequestExitSession

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPISurface.cpp, строка 381 · function

```
XRAPI_ATTR XrResult XRAPI_CALL UE::XRScribe::xrRequestExitSession(XrSession session)
```

AST · строки 381–386

```
384 Объявляет — IOpenXRAPILayerManager& APISurface = IOpenXRAPILayerManager::Get();
385 Возвращает APISurface.GetActiveLayer()->XrLayerRequestExitSession(session)
```

<a id="sym-794902"></a>

## UE::XRScribe::xrWaitFrame

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPISurface.cpp, строка 388 · function

```
XRAPI_ATTR XrResult XRAPI_CALL UE::XRScribe::xrWaitFrame(XrSession session,const XrFrameWaitInfo * frameWaitInfo,XrFrameState * frameState)
```

AST · строки 388–395

```
393 Объявляет — IOpenXRAPILayerManager& APISurface = IOpenXRAPILayerManager::Get();
394 Возвращает APISurface.GetActiveLayer()->XrLayerWaitFrame(session, frameWaitInfo, frameState)
```

<a id="sym-794903"></a>

## UE::XRScribe::xrBeginFrame

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPISurface.cpp, строка 397 · function

```
XRAPI_ATTR XrResult XRAPI_CALL UE::XRScribe::xrBeginFrame(XrSession session,const XrFrameBeginInfo * frameBeginInfo)
```

AST · строки 397–403

```
401 Объявляет — IOpenXRAPILayerManager& APISurface = IOpenXRAPILayerManager::Get();
402 Возвращает APISurface.GetActiveLayer()->XrLayerBeginFrame(session, frameBeginInfo)
```

<a id="sym-794904"></a>

## UE::XRScribe::xrEndFrame

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPISurface.cpp, строка 405 · function

```
XRAPI_ATTR XrResult XRAPI_CALL UE::XRScribe::xrEndFrame(XrSession session,const XrFrameEndInfo * frameEndInfo)
```

AST · строки 405–411

```
409 Объявляет — IOpenXRAPILayerManager& APISurface = IOpenXRAPILayerManager::Get();
410 Возвращает APISurface.GetActiveLayer()->XrLayerEndFrame(session, frameEndInfo)
```

<a id="sym-794905"></a>

## UE::XRScribe::xrLocateViews

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPISurface.cpp, строка 413 · function

```
XRAPI_ATTR XrResult XRAPI_CALL UE::XRScribe::xrLocateViews(XrSession session,const XrViewLocateInfo * viewLocateInfo,XrViewState * viewState,uint32_t viewCapacityInput,uint32_t * viewCountOutput,XrView * views)
```

AST · строки 413–423

```
421 Объявляет — IOpenXRAPILayerManager& APISurface = IOpenXRAPILayerManager::Get();
422 Возвращает APISurface.GetActiveLayer()->XrLayerLocateViews(session, viewLocateInfo, viewState, viewCapacityInput, viewCountOutput, views)
```

<a id="sym-794906"></a>

## UE::XRScribe::xrStringToPath

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPISurface.cpp, строка 425 · function

```
XRAPI_ATTR XrResult XRAPI_CALL UE::XRScribe::xrStringToPath(XrInstance instance,const char * pathString,XrPath * path)
```

AST · строки 425–432

```
430 Объявляет — IOpenXRAPILayerManager& APISurface = IOpenXRAPILayerManager::Get();
431 Возвращает APISurface.GetActiveLayer()->XrLayerStringToPath(instance, pathString, path)
```

<a id="sym-794907"></a>

## UE::XRScribe::xrPathToString

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPISurface.cpp, строка 434 · function

```
XRAPI_ATTR XrResult XRAPI_CALL UE::XRScribe::xrPathToString(XrInstance instance,XrPath path,uint32_t bufferCapacityInput,uint32_t * bufferCountOutput,char * buffer)
```

AST · строки 434–443

```
441 Объявляет — IOpenXRAPILayerManager& APISurface = IOpenXRAPILayerManager::Get();
442 Возвращает APISurface.GetActiveLayer()->XrLayerPathToString(instance, path, bufferCapacityInput, bufferCountOutput, buffer)
```

<a id="sym-794908"></a>

## UE::XRScribe::xrCreateActionSet

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPISurface.cpp, строка 445 · function

```
XRAPI_ATTR XrResult XRAPI_CALL UE::XRScribe::xrCreateActionSet(XrInstance instance,const XrActionSetCreateInfo * createInfo,XrActionSet * actionSet)
```

AST · строки 445–452

```
450 Объявляет — IOpenXRAPILayerManager& APISurface = IOpenXRAPILayerManager::Get();
451 Возвращает APISurface.GetActiveLayer()->XrLayerCreateActionSet(instance, createInfo, actionSet)
```

<a id="sym-794909"></a>

## UE::XRScribe::xrDestroyActionSet

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPISurface.cpp, строка 454 · function

```
XRAPI_ATTR XrResult XRAPI_CALL UE::XRScribe::xrDestroyActionSet(XrActionSet actionSet)
```

AST · строки 454–459

```
457 Объявляет — IOpenXRAPILayerManager& APISurface = IOpenXRAPILayerManager::Get();
458 Возвращает APISurface.GetActiveLayer()->XrLayerDestroyActionSet(actionSet)
```

<a id="sym-794910"></a>

## UE::XRScribe::xrCreateAction

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPISurface.cpp, строка 461 · function

```
XRAPI_ATTR XrResult XRAPI_CALL UE::XRScribe::xrCreateAction(XrActionSet actionSet,const XrActionCreateInfo * createInfo,XrAction * action)
```

AST · строки 461–468

```
466 Объявляет — IOpenXRAPILayerManager& APISurface = IOpenXRAPILayerManager::Get();
467 Возвращает APISurface.GetActiveLayer()->XrLayerCreateAction(actionSet, createInfo, action)
```

<a id="sym-794911"></a>

## UE::XRScribe::xrDestroyAction

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPISurface.cpp, строка 470 · function

```
XRAPI_ATTR XrResult XRAPI_CALL UE::XRScribe::xrDestroyAction(XrAction action)
```

AST · строки 470–475

```
473 Объявляет — IOpenXRAPILayerManager& APISurface = IOpenXRAPILayerManager::Get();
474 Возвращает APISurface.GetActiveLayer()->XrLayerDestroyAction(action)
```

<a id="sym-794912"></a>

## UE::XRScribe::xrSuggestInteractionProfileBindings

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPISurface.cpp, строка 477 · function

```
XRAPI_ATTR XrResult XRAPI_CALL UE::XRScribe::xrSuggestInteractionProfileBindings(XrInstance instance,const XrInteractionProfileSuggestedBinding * suggestedBindings)
```

AST · строки 477–483

```
481 Объявляет — IOpenXRAPILayerManager& APISurface = IOpenXRAPILayerManager::Get();
482 Возвращает APISurface.GetActiveLayer()->XrLayerSuggestInteractionProfileBindings(instance, suggestedBindings)
```

<a id="sym-794913"></a>

## UE::XRScribe::xrAttachSessionActionSets

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPISurface.cpp, строка 485 · function

```
XRAPI_ATTR XrResult XRAPI_CALL UE::XRScribe::xrAttachSessionActionSets(XrSession session,const XrSessionActionSetsAttachInfo * attachInfo)
```

AST · строки 485–491

```
489 Объявляет — IOpenXRAPILayerManager& APISurface = IOpenXRAPILayerManager::Get();
490 Возвращает APISurface.GetActiveLayer()->XrLayerAttachSessionActionSets(session, attachInfo)
```

<a id="sym-794914"></a>

## UE::XRScribe::xrGetCurrentInteractionProfile

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPISurface.cpp, строка 493 · function

```
XRAPI_ATTR XrResult XRAPI_CALL UE::XRScribe::xrGetCurrentInteractionProfile(XrSession session,XrPath topLevelUserPath,XrInteractionProfileState * interactionProfile)
```

AST · строки 493–500

```
498 Объявляет — IOpenXRAPILayerManager& APISurface = IOpenXRAPILayerManager::Get();
499 Возвращает APISurface.GetActiveLayer()->XrLayerGetCurrentInteractionProfile(session, topLevelUserPath, interactionProfile)
```

<a id="sym-794915"></a>

## UE::XRScribe::xrGetActionStateBoolean

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPISurface.cpp, строка 502 · function

```
XRAPI_ATTR XrResult XRAPI_CALL UE::XRScribe::xrGetActionStateBoolean(XrSession session,const XrActionStateGetInfo * getInfo,XrActionStateBoolean * state)
```

AST · строки 502–509

```
507 Объявляет — IOpenXRAPILayerManager& APISurface = IOpenXRAPILayerManager::Get();
508 Возвращает APISurface.GetActiveLayer()->XrLayerGetActionStateBoolean(session, getInfo, state)
```

<a id="sym-794916"></a>

## UE::XRScribe::xrGetActionStateFloat

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPISurface.cpp, строка 511 · function

```
XRAPI_ATTR XrResult XRAPI_CALL UE::XRScribe::xrGetActionStateFloat(XrSession session,const XrActionStateGetInfo * getInfo,XrActionStateFloat * state)
```

AST · строки 511–518

```
516 Объявляет — IOpenXRAPILayerManager& APISurface = IOpenXRAPILayerManager::Get();
517 Возвращает APISurface.GetActiveLayer()->XrLayerGetActionStateFloat(session, getInfo, state)
```

<a id="sym-794917"></a>

## UE::XRScribe::xrGetActionStateVector2f

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPISurface.cpp, строка 520 · function

```
XRAPI_ATTR XrResult XRAPI_CALL UE::XRScribe::xrGetActionStateVector2f(XrSession session,const XrActionStateGetInfo * getInfo,XrActionStateVector2f * state)
```

AST · строки 520–527

```
525 Объявляет — IOpenXRAPILayerManager& APISurface = IOpenXRAPILayerManager::Get();
526 Возвращает APISurface.GetActiveLayer()->XrLayerGetActionStateVector2f(session, getInfo, state)
```

<a id="sym-794918"></a>

## UE::XRScribe::xrGetActionStatePose

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPISurface.cpp, строка 529 · function

```
XRAPI_ATTR XrResult XRAPI_CALL UE::XRScribe::xrGetActionStatePose(XrSession session,const XrActionStateGetInfo * getInfo,XrActionStatePose * state)
```

AST · строки 529–536

```
534 Объявляет — IOpenXRAPILayerManager& APISurface = IOpenXRAPILayerManager::Get();
535 Возвращает APISurface.GetActiveLayer()->XrLayerGetActionStatePose(session, getInfo, state)
```

<a id="sym-794919"></a>

## UE::XRScribe::xrSyncActions

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPISurface.cpp, строка 538 · function

```
XRAPI_ATTR XrResult XRAPI_CALL UE::XRScribe::xrSyncActions(XrSession session,const XrActionsSyncInfo * syncInfo)
```

AST · строки 538–544

```
542 Объявляет — IOpenXRAPILayerManager& APISurface = IOpenXRAPILayerManager::Get();
543 Возвращает APISurface.GetActiveLayer()->XrLayerSyncActions(session, syncInfo)
```

<a id="sym-794920"></a>

## UE::XRScribe::xrEnumerateBoundSourcesForAction

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPISurface.cpp, строка 546 · function

```
XRAPI_ATTR XrResult XRAPI_CALL UE::XRScribe::xrEnumerateBoundSourcesForAction(XrSession session,const XrBoundSourcesForActionEnumerateInfo * enumerateInfo,uint32_t sourceCapacityInput,uint32_t * sourceCountOutput,XrPath * sources)
```

AST · строки 546–555

```
553 Объявляет — IOpenXRAPILayerManager& APISurface = IOpenXRAPILayerManager::Get();
554 Возвращает APISurface.GetActiveLayer()->XrLayerEnumerateBoundSourcesForAction(session, enumerateInfo, sourceCapacityInput, sourceCountOutput, sources)
```

<a id="sym-794921"></a>

## UE::XRScribe::xrGetInputSourceLocalizedName

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPISurface.cpp, строка 557 · function

```
XRAPI_ATTR XrResult XRAPI_CALL UE::XRScribe::xrGetInputSourceLocalizedName(XrSession session,const XrInputSourceLocalizedNameGetInfo * getInfo,uint32_t bufferCapacityInput,uint32_t * bufferCountOutput,char * buffer)
```

AST · строки 557–566

```
564 Объявляет — IOpenXRAPILayerManager& APISurface = IOpenXRAPILayerManager::Get();
565 Возвращает APISurface.GetActiveLayer()->XrLayerGetInputSourceLocalizedName(session, getInfo, bufferCapacityInput, bufferCountOutput, buffer)
```

<a id="sym-794922"></a>

## UE::XRScribe::xrApplyHapticFeedback

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPISurface.cpp, строка 568 · function

```
XRAPI_ATTR XrResult XRAPI_CALL UE::XRScribe::xrApplyHapticFeedback(XrSession session,const XrHapticActionInfo * hapticActionInfo,const XrHapticBaseHeader * hapticFeedback)
```

AST · строки 568–575

```
573 Объявляет — IOpenXRAPILayerManager& APISurface = IOpenXRAPILayerManager::Get();
574 Возвращает APISurface.GetActiveLayer()->XrLayerApplyHapticFeedback(session, hapticActionInfo, hapticFeedback)
```

<a id="sym-794923"></a>

## UE::XRScribe::xrStopHapticFeedback

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPISurface.cpp, строка 577 · function

```
XRAPI_ATTR XrResult XRAPI_CALL UE::XRScribe::xrStopHapticFeedback(XrSession session,const XrHapticActionInfo * hapticActionInfo)
```

AST · строки 577–583

```
581 Объявляет — IOpenXRAPILayerManager& APISurface = IOpenXRAPILayerManager::Get();
582 Возвращает APISurface.GetActiveLayer()->XrLayerStopHapticFeedback(session, hapticActionInfo)
```

<a id="sym-794924"></a>

## UE::XRScribe::xrInitializeLoaderKHR

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPISurface.cpp, строка 588 · function

```
XRAPI_ATTR XrResult XRAPI_CALL UE::XRScribe::xrInitializeLoaderKHR(const XrLoaderInitInfoBaseHeaderKHR * loaderInitInfo)
```

AST · строки 588–593

```
591 Объявляет — IOpenXRAPILayerManager& APISurface = IOpenXRAPILayerManager::Get();
592 Возвращает APISurface.GetActiveLayer()->XrLayerInitializeLoaderKHR(loaderInitInfo)
```

<a id="sym-794925"></a>

## UE::XRScribe::xrGetVisibilityMaskKHR

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPISurface.cpp, строка 598 · function

```
XRAPI_ATTR XrResult XRAPI_CALL UE::XRScribe::xrGetVisibilityMaskKHR(XrSession session,XrViewConfigurationType viewConfigurationType,uint32_t viewIndex,XrVisibilityMaskTypeKHR visibilityMaskType,XrVisibilityMaskKHR * visibilityMask)
```

AST · строки 598–607

```
605 Объявляет — IOpenXRAPILayerManager& APISurface = IOpenXRAPILayerManager::Get();
606 Возвращает APISurface.GetActiveLayer()->XrLayerGetVisibilityMaskKHR(session, viewConfigurationType, viewIndex, visibilityMaskType, visibilityMask)
```

<a id="sym-794926"></a>

## UE::XRScribe::xrGetD3D11GraphicsRequirementsKHR

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPISurface.cpp, строка 611 · function

```
XRAPI_ATTR XrResult XRAPI_CALL UE::XRScribe::xrGetD3D11GraphicsRequirementsKHR(XrInstance instance,XrSystemId systemId,XrGraphicsRequirementsD3D11KHR * graphicsRequirements)
```

AST · строки 611–618

```
616 Объявляет — IOpenXRAPILayerManager& APISurface = IOpenXRAPILayerManager::Get();
617 Возвращает APISurface.GetActiveLayer()->XrLayerGetD3D11GraphicsRequirementsKHR(instance, systemId, graphicsRequirements)
```

<a id="sym-794927"></a>

## UE::XRScribe::xrGetD3D12GraphicsRequirementsKHR

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPISurface.cpp, строка 623 · function

```
XRAPI_ATTR XrResult XRAPI_CALL UE::XRScribe::xrGetD3D12GraphicsRequirementsKHR(XrInstance instance,XrSystemId systemId,XrGraphicsRequirementsD3D12KHR * graphicsRequirements)
```

AST · строки 623–630

```
628 Объявляет — IOpenXRAPILayerManager& APISurface = IOpenXRAPILayerManager::Get();
629 Возвращает APISurface.GetActiveLayer()->XrLayerGetD3D12GraphicsRequirementsKHR(instance, systemId, graphicsRequirements)
```

<a id="sym-794928"></a>

## UE::XRScribe::BuildFunctionMaps

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPISurface.cpp, строка 657 · function

```
void UE::XRScribe::BuildFunctionMaps()
```

AST · строки 657–679

```
659 Вызывает ENUM_XR_ENTRYPOINTS_GLOBAL(XRSCRIBE_MAP_GLOBAL_FUNCTION)
660 Вызывает ENUM_XR_ENTRYPOINTS(XRSCRIBE_MAP_INSTANCE_FUNCTION)
663 Вызывает ENUM_XR_ENTRYPOINTS_GLOBAL_EXTENSION(XRSCRIBE_MAP_GLOBAL_FUNCTION)
666 Вызывает UE::XRScribe::InstanceFunctionMap.Add(FString(TEXT("xrGetVisibilityMaskKHR")), reinterpret_cast<PFN_xrVoidFunction>(reinterpret_cast<void*>(UE::XRScribe::xrGetVisibilityMaskKHR)))
667 Вызывает UE::XRScribe::ExtensionFunctionGateMap.Add(FString(TEXT("xrGetVisibilityMaskKHR")), FString(TEXT("XR_KHR_visibility_mask")))
669 Ветка препроцессора — #ifdef XR_USE_GRAPHICS_API_D3D11
670   Вызывает UE::XRScribe::InstanceFunctionMap.Add(FString(TEXT("xrGetD3D11GraphicsRequirementsKHR")), reinterpret_cast<PFN_xrVoidFunction>(reinterpret_cast<void*>(UE::XRScribe::xrGetD3D11GraphicsRequirementsKHR)))
671   Вызывает UE::XRScribe::ExtensionFunctionGateMap.Add(FString(TEXT("xrGetD3D11GraphicsRequirementsKHR")), FString(TEXT("XR_KHR_D3D11_enable")))
674 Ветка препроцессора — #ifdef XR_USE_GRAPHICS_API_D3D12
675   Вызывает UE::XRScribe::InstanceFunctionMap.Add(FString(TEXT("xrGetD3D12GraphicsRequirementsKHR")), reinterpret_cast<PFN_xrVoidFunction>(reinterpret_cast<void*>(UE::XRScribe::xrGetD3D12GraphicsRequirementsKHR)))
676   Вызывает UE::XRScribe::ExtensionFunctionGateMap.Add(FString(TEXT("xrGetD3D12GraphicsRequirementsKHR")), FString(TEXT("XR_KHR_D3D12_enable")))
```

<a id="sym-794929"></a>

## UE::XRScribe::ClearFunctionMaps

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPISurface.cpp, строка 684 · function

```
void UE::XRScribe::ClearFunctionMaps()
```

AST · строки 684–688

```
686 Вызывает GlobalFunctionMap.Reset()
687 Вызывает InstanceFunctionMap.Reset()
```

<a id="sym-794930"></a>

## UE::XRScribe::DetermineRunMode

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPISurface.cpp, строка 690 · function

```
EXRScribeRunMode UE::XRScribe::DetermineRunMode(EXRScribeRunMode FallbackRunMode,FString & EmulationLoadPath)
```

AST · строки 690–729

```
694 Объявляет — EXRScribeRunMode RunModeFromConfig = EXRScribeRunMode::Emulate;
695 Объявляет — const bool bModeReadFromConfig = GConfig->GetInt(TEXT("/Script/XRScribe.XRScribeDeveloperSettings"), TEXT("XRScribe.RunMode"), (int32&)RunModeFromConfig, GEngineIni);
696 Если (!bModeReadFromConfig)
698   Записывает в RunModeFromConfig значение FallbackRunMode
701 Объявляет — bool bEmulationCLI = false;
702 Записывает в EmulationLoadPath значение FPaths::ProjectSavedDir() / TEXT("Capture.xrs")
704 Объявляет — FString RequestedEmulationProfile;
705 Записывает в bEmulationCLI значение FParse::Value(FCommandLine::Get(), TEXT("-xremu="), RequestedEmulationProfile)
706 Если (bEmulationCLI)
708   Вызывает UE_LOGF(LogXRScribeAPI, Log, "xremu command-line argument detected to emulate built-in capture")
710   Объявляет — FString ExtrasDir = IPluginManager::Get().FindPlugin("XRScribe")->GetBaseDir() / TEXT("Extras");
711   Если (RequestedEmulationProfile == TEXT("mq2"))
713     Записывает в EmulationLoadPath значение ExtrasDir / TEXT("mq2.xrs")
714     Вызывает UE_LOGF(LogXRScribeAPI, Log, "mq2 built-in capture requested")
716   Иначе
716     Если (RequestedEmulationProfile == TEXT("vi"))
718       Записывает в EmulationLoadPath значение ExtrasDir / TEXT("vi.xrs")
719       Вызывает UE_LOGF(LogXRScribeAPI, Log, "vi built-in capture requested")
721     Иначе
723       Вызывает UE_LOGF(LogXRScribeAPI, Warning, "Unknown built-in capture, deferring to config run-mode")
724       Записывает в bEmulationCLI значение false
728 Возвращает bEmulationCLI ? EXRScribeRunMode::Emulate : RunModeFromConfig
```

<a id="sym-794931"></a>

## UE::XRScribe::FOpenXRAPILayerManager::FOpenXRAPILayerManager

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPISurface.cpp, строка 734 · function

```
UE::XRScribe::FOpenXRAPILayerManager::FOpenXRAPILayerManager()
```

AST · строки 734–738

```
736 Записывает в CaptureLayer значение MakeShared<FOpenXRCaptureLayer, ESPMode::ThreadSafe>()
737 Записывает в EmulationLayer значение MakeShared<FOpenXREmulationLayer, ESPMode::ThreadSafe>()
```

<a id="sym-794932"></a>

## UE::XRScribe::FOpenXRAPILayerManager::~FOpenXRAPILayerManager

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPISurface.cpp, строка 740 · function

```
UE::XRScribe::FOpenXRAPILayerManager::~FOpenXRAPILayerManager()
```

AST · строки 740–740

```
740 Пустое тело функции.
```

<a id="sym-794933"></a>

## UE::XRScribe::FOpenXRAPILayerManager::GetActiveLayer

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPISurface.cpp, строка 742 · function

```
IOpenXRAPILayer * UE::XRScribe::FOpenXRAPILayerManager::GetActiveLayer() const
```

Возвращает результат ActiveLayer.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 742–745

```
744 Возвращает ActiveLayer.Get()
```

<a id="sym-794934"></a>

## UE::XRScribe::FOpenXRAPILayerManager::SetFallbackRunMode

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPISurface.cpp, строка 747 · function

```
void UE::XRScribe::FOpenXRAPILayerManager::SetFallbackRunMode(int32 Fallback)
```

AST · строки 747–758

```
749 Если ((Fallback >= (int32)EXRScribeRunMode::Capture) && (Fallback <= (int32)EXRScribeRunMode::Emulate))
752   Записывает в FallbackRunMode значение (EXRScribeRunMode)Fallback
754 Иначе
756   Вызывает UE_LOGF(LogXRScribeAPI, Warning, "Invalid run mode override specified (%d), ignoring", Fallback)
```

<a id="sym-794935"></a>

## UE::XRScribe::FOpenXRAPILayerManager::SetChainedGetProcAddr

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPISurface.cpp, строка 760 · function

```
bool UE::XRScribe::FOpenXRAPILayerManager::SetChainedGetProcAddr(PFN_xrGetInstanceProcAddr InChainedGetProcAddr)
```

AST · строки 760–806

```
762 Записывает в ChainedGetProcAddr значение InChainedGetProcAddr
764 Объявляет — FString EmulationLoadPath;
765 Объявляет — const EXRScribeRunMode SelectedRunMode = DetermineRunMode(FallbackRunMode, EmulationLoadPath);
767 Если (SelectedRunMode == EXRScribeRunMode::Capture)
769   Вызывает UE_LOGF(LogXRScribeAPI, Log, "Capture layer selected")
771   Если (InChainedGetProcAddr != nullptr)
773     Вызывает UE_LOGF(LogXRScribeAPI, Log, "Valid PFN_xrGetInstanceProcAddr handed off to Capture Layer")
774     Записывает в ActiveLayer значение CaptureLayer
775     Вызывает CaptureLayer->SetChainedGetProcAddr(ChainedGetProcAddr)
776     Возвращает true
778   Иначе
780     Вызывает UE_LOGF(LogXRScribeAPI, Warning, "Invalid PFN_xrGetInstanceProcAddr, Capture Layer disabled")
781     Возвращает false
784 Иначе
784   Если (SelectedRunMode == EXRScribeRunMode::Emulate)
786     Вызывает UE_LOGF(LogXRScribeAPI, Log, "Emulation layer selected")
787     Записывает в ActiveLayer значение EmulationLayer
788     Объявляет — const bool bEmulationLoadedCapture = reinterpret_cast<FOpenXREmulationLayer*>(EmulationLayer.Get())->LoadCaptureFromFile(EmulationLoadPath);
790     Если (bEmulationLoadedCapture)
792       Вызывает UE_LOGF(LogXRScribeAPI, Log, "Emulation Layer enabled")
794     Иначе
796       Вызывает UE_LOGF(LogXRScribeAPI, Log, "Emulation Layer disabled - unable to load the capture file.")
799     Возвращает bEmulationLoadedCapture
801   Иначе
803     Вызывает check(0)
805 Возвращает false
```

<a id="sym-794936"></a>

## UE::XRScribe::IOpenXRAPILayerManager::Get

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeAPISurface.cpp, строка 820 · function

```
IOpenXRAPILayerManager & UE::XRScribe::IOpenXRAPILayerManager::Get()
```

Границы Ctags · строки 820–823

```
822 Возвращает OpenXRAPISurface
```

<a id="sym-794937"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeCaptureLayer.cpp, строка 12 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogXRScribeCapture,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-794938"></a>

## UE::XRScribe::FOpenXRCaptureLayer::SaveCaptureToFile

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeCaptureLayer.cpp, строка 17 · function

```
void UE::XRScribe::FOpenXRCaptureLayer::SaveCaptureToFile()
```

AST · строки 17–33

```
20 Объявляет — const FString CaptureFilePath = FPaths::ProjectSavedDir() / TEXT("Capture.xrs");
21 Объявляет — TArrayView<const uint8> SaveDataView(CaptureEncoder.GetData(), CaptureEncoder.Num());
22 Объявляет — const bool FileSaveResult = FFileHelper::SaveArrayToFile(SaveDataView, *CaptureFilePath);
24 Если (FileSaveResult)
26   Вызывает UE_LOGF(LogXRScribeCapture, Log, "Capture file saved to disk: %ls", *CaptureFilePath)
29 Иначе
31   Вызывает UE_LOGF(LogXRScribeCapture, Error, "Failed to save capture file to disk")
```

<a id="sym-794939"></a>

## UE::XRScribe::FOpenXRCaptureLayer::FOpenXRCaptureLayer

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeCaptureLayer.cpp, строка 35 · function

```
UE::XRScribe::FOpenXRCaptureLayer::FOpenXRCaptureLayer()
```

AST · строки 35–44

```
37 Вызывает NativeSupportedExtensionNames.Add(ANSI_TO_TCHAR(XR_KHR_VISIBILITY_MASK_EXTENSION_NAME))
38 Ветка препроцессора — #if defined(XR_USE_GRAPHICS_API_D3D11)
39   Вызывает NativeSupportedExtensionNames.Add(ANSI_TO_TCHAR(XR_KHR_D3D11_ENABLE_EXTENSION_NAME))
41 Ветка препроцессора — #if defined(XR_USE_GRAPHICS_API_D3D12)
42   Вызывает NativeSupportedExtensionNames.Add(ANSI_TO_TCHAR(XR_KHR_D3D12_ENABLE_EXTENSION_NAME))
```

<a id="sym-794940"></a>

## UE::XRScribe::FOpenXRCaptureLayer::~FOpenXRCaptureLayer

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeCaptureLayer.cpp, строка 46 · function

```
UE::XRScribe::FOpenXRCaptureLayer::~FOpenXRCaptureLayer()
```

AST · строки 46–48

```
47 Пустое тело функции.
```

<a id="sym-794941"></a>

## UE::XRScribe::GetProcAddrHelper

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeCaptureLayer.cpp, строка 50 · function

```
void UE::XRScribe::GetProcAddrHelper(PFN_xrGetInstanceProcAddr GetProcAddr,XrInstance Instance,const char * FuncName,PFN_xrVoidFunction * FuncPtr)
```

AST · строки 50–58

```
52 Объявляет — XrResult GetResult = GetProcAddr(Instance, FuncName, FuncPtr);
54 Если (GetResult != XrResult::XR_SUCCESS)
56   Вызывает UE_LOGF(LogXRScribeCapture, Warning, "Failed to obtain proc address for %ls", ANSI_TO_TCHAR(FuncName))
```

<a id="sym-794942"></a>

## UE::XRScribe::FOpenXRCaptureLayer::SetChainedGetProcAddr

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeCaptureLayer.cpp, строка 60 · function

```
void UE::XRScribe::FOpenXRCaptureLayer::SetChainedGetProcAddr(PFN_xrGetInstanceProcAddr InChainedGetProcAddr)
```

AST · строки 60–98

```
62 Вызывает check(InChainedGetProcAddr != nullptr)
63 Записывает в FunctionPassthroughs.GetInstanceProcAddr значение InChainedGetProcAddr
65 Вызывает GetProcAddrHelper(FunctionPassthroughs.GetInstanceProcAddr, XR_NULL_HANDLE, "xrEnumerateApiLayerProperties", reinterpret_cast<PFN_xrVoidFunction*>(&FunctionPassthroughs.EnumerateApiLayerProperties))
66 Вызывает GetProcAddrHelper(FunctionPassthroughs.GetInstanceProcAddr, XR_NULL_HANDLE, "xrEnumerateInstanceExtensionProperties", reinterpret_cast<PFN_xrVoidFunction*>(&FunctionPassthroughs.EnumerateInstanceExtensionProperties))
67 Вызывает GetProcAddrHelper(FunctionPassthroughs.GetInstanceProcAddr, XR_NULL_HANDLE, "xrCreateInstance", reinterpret_cast<PFN_xrVoidFunction*>(&FunctionPassthroughs.CreateInstance))
73 Объявляет — uint32_t NumExtensions = 0;
74 Объявляет — XrResult Result = FunctionPassthroughs.EnumerateInstanceExtensionProperties(nullptr, 0, &NumExtensions, nullptr);
75 Вызывает ensure(Result == XR_SUCCESS)
76 Вызывает CaptureEncoder.EncodeEnumerateInstanceExtensionProperties(Result, nullptr, 0, &NumExtensions, nullptr)
79 Объявляет — TArray<XrExtensionProperties> TotalExtensionProperties;
80 Вызывает TotalExtensionProperties.AddZeroed(NumExtensions)
81 Перебор — for (XrExtensionProperties& Property : TotalExtensionProperties)
83   Записывает в Property.type значение XR_TYPE_EXTENSION_PROPERTIES
86 Записывает в Result значение FunctionPassthroughs.EnumerateInstanceExtensionProperties(nullptr, NumExtensions, &NumExtensions, TotalExtensionProperties.GetData())
87 Вызывает ensure(Result == XR_SUCCESS)
88 Вызывает CaptureEncoder.EncodeEnumerateInstanceExtensionProperties(Result, nullptr, NumExtensions, &NumExtensions, TotalExtensionProperties.GetData())
90 Перебор — for (const XrExtensionProperties& RuntimeExtensionProperty : TotalExtensionProperties)
92   Если (NativeSupportedExtensionNames.Contains(FString(ANSI_TO_TCHAR(RuntimeExtensionProperty.extensionName))))
94     Вызывает PassthruInstanceSupportedExtensions.Add(RuntimeExtensionProperty)
```

<a id="sym-794943"></a>

## UE::XRScribe::FOpenXRCaptureLayer::SupportsInstanceExtension

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeCaptureLayer.cpp, строка 100 · function

```
bool UE::XRScribe::FOpenXRCaptureLayer::SupportsInstanceExtension(const ANSICHAR * ExtensionName)
```

AST · строки 100–103

```
102 Возвращает CaptureActiveExtensionNames.Contains(FString(ANSI_TO_TCHAR(ExtensionName)))
```

<a id="sym-794944"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerEnumerateApiLayerProperties

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeCaptureLayer.cpp, строка 106 · function

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerEnumerateApiLayerProperties(uint32_t propertyCapacityInput,uint32_t * propertyCountOutput,XrApiLayerProperties * properties)
```

AST · строки 106–111

```
108 Объявляет — const XrResult Result = FunctionPassthroughs.EnumerateApiLayerProperties(propertyCapacityInput, propertyCountOutput, properties);
109 Вызывает CaptureEncoder.EncodeEnumerateApiLayerProperties(Result, propertyCapacityInput, propertyCountOutput, properties)
110 Возвращает Result
```

<a id="sym-794945"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerEnumerateInstanceExtensionProperties

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeCaptureLayer.cpp, строка 113 · function

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerEnumerateInstanceExtensionProperties(const char * layerName,uint32_t propertyCapacityInput,uint32_t * propertyCountOutput,XrExtensionProperties * properties)
```

AST · строки 113–149

```
115 Если (layerName != nullptr)
117   Вызывает UE_LOGF(LogXRScribeCapture, Error, "Capture layer does not support layer-specific extensions")
118   Возвращает XR_ERROR_RUNTIME_FAILURE
121 Если (propertyCapacityInput == 0)
123   Если (propertyCountOutput == nullptr)
125     Возвращает XR_ERROR_VALIDATION_FAILURE
127   Записывает в *propertyCountOutput значение PassthruInstanceSupportedExtensions.Num()
129 Иначе
131   Если ((propertyCountOutput == nullptr) || (properties == nullptr))
134     Возвращает XR_ERROR_VALIDATION_FAILURE
136   Если (propertyCapacityInput < (uint32)PassthruInstanceSupportedExtensions.Num())
138     Возвращает XR_ERROR_SIZE_INSUFFICIENT
141   Объявляет — const uint32 NumPropertiesToCopy = PassthruInstanceSupportedExtensions.Num();
142   Записывает в *propertyCountOutput значение NumPropertiesToCopy
144   Вызывает FMemory::Memcpy(properties, PassthruInstanceSupportedExtensions.GetData(), NumPropertiesToCopy * sizeof(XrExtensionProperties))
148 Возвращает XR_SUCCESS
```

<a id="sym-794946"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerCreateInstance

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeCaptureLayer.cpp, строка 151 · function

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerCreateInstance(const XrInstanceCreateInfo * createInfo,XrInstance * instance)
```

AST · строки 151–241

```
153 Объявляет — const XrResult Result = FunctionPassthroughs.CreateInstance(createInfo, instance);
154 Вызывает CaptureEncoder.EncodeCreateInstance(Result, createInfo, instance)
156 Если (Result == XR_SUCCESS)
158   Вызывает GetProcAddrHelper(FunctionPassthroughs.GetInstanceProcAddr, *instance, "xrDestroyInstance", reinterpret_cast<PFN_xrVoidFunction*>(&FunctionPassthroughs.DestroyInstance))
159   Вызывает GetProcAddrHelper(FunctionPassthroughs.GetInstanceProcAddr, *instance, "xrGetInstanceProperties", reinterpret_cast<PFN_xrVoidFunction*>(&FunctionPassthroughs.GetInstanceProperties))
160   Вызывает GetProcAddrHelper(FunctionPassthroughs.GetInstanceProcAddr, *instance, "xrPollEvent", reinterpret_cast<PFN_xrVoidFunction*>(&FunctionPassthroughs.PollEvent))
161   Вызывает GetProcAddrHelper(FunctionPassthroughs.GetInstanceProcAddr, *instance, "xrResultToString", reinterpret_cast<PFN_xrVoidFunction*>(&FunctionPassthroughs.ResultToString))
162   Вызывает GetProcAddrHelper(FunctionPassthroughs.GetInstanceProcAddr, *instance, "xrStructureTypeToString", reinterpret_cast<PFN_xrVoidFunction*>(&FunctionPassthroughs.StructureTypeToString))
163   Вызывает GetProcAddrHelper(FunctionPassthroughs.GetInstanceProcAddr, *instance, "xrGetSystem", reinterpret_cast<PFN_xrVoidFunction*>(&FunctionPassthroughs.GetSystem))
164   Вызывает GetProcAddrHelper(FunctionPassthroughs.GetInstanceProcAddr, *instance, "xrGetSystemProperties", reinterpret_cast<PFN_xrVoidFunction*>(&FunctionPassthroughs.GetSystemProperties))
165   Вызывает GetProcAddrHelper(FunctionPassthroughs.GetInstanceProcAddr, *instance, "xrEnumerateEnvironmentBlendModes", reinterpret_cast<PFN_xrVoidFunction*>(&FunctionPassthroughs.EnumerateEnvironmentBlendModes))
166   Вызывает GetProcAddrHelper(FunctionPassthroughs.GetInstanceProcAddr, *instance, "xrCreateSession", reinterpret_cast<PFN_xrVoidFunction*>(&FunctionPassthroughs.CreateSession))
167   Вызывает GetProcAddrHelper(FunctionPassthroughs.GetInstanceProcAddr, *instance, "xrDestroySession", reinterpret_cast<PFN_xrVoidFunction*>(&FunctionPassthroughs.DestroySession))
168   Вызывает GetProcAddrHelper(FunctionPassthroughs.GetInstanceProcAddr, *instance, "xrEnumerateReferenceSpaces", reinterpret_cast<PFN_xrVoidFunction*>(&FunctionPassthroughs.EnumerateReferenceSpaces))
169   Вызывает GetProcAddrHelper(FunctionPassthroughs.GetInstanceProcAddr, *instance, "xrCreateReferenceSpace", reinterpret_cast<PFN_xrVoidFunction*>(&FunctionPassthroughs.CreateReferenceSpace))
170   Вызывает GetProcAddrHelper(FunctionPassthroughs.GetInstanceProcAddr, *instance, "xrGetReferenceSpaceBoundsRect", reinterpret_cast<PFN_xrVoidFunction*>(&FunctionPassthroughs.GetReferenceSpaceBoundsRect))
171   Вызывает GetProcAddrHelper(FunctionPassthroughs.GetInstanceProcAddr, *instance, "xrCreateActionSpace", reinterpret_cast<PFN_xrVoidFunction*>(&FunctionPassthroughs.CreateActionSpace))
172   Вызывает GetProcAddrHelper(FunctionPassthroughs.GetInstanceProcAddr, *instance, "xrLocateSpace", reinterpret_cast<PFN_xrVoidFunction*>(&FunctionPassthroughs.LocateSpace))
173   Вызывает GetProcAddrHelper(FunctionPassthroughs.GetInstanceProcAddr, *instance, "xrDestroySpace", reinterpret_cast<PFN_xrVoidFunction*>(&FunctionPassthroughs.DestroySpace))
174   Вызывает GetProcAddrHelper(FunctionPassthroughs.GetInstanceProcAddr, *instance, "xrEnumerateViewConfigurations", reinterpret_cast<PFN_xrVoidFunction*>(&FunctionPassthroughs.EnumerateViewConfigurations))
175   Вызывает GetProcAddrHelper(FunctionPassthroughs.GetInstanceProcAddr, *instance, "xrGetViewConfigurationProperties", reinterpret_cast<PFN_xrVoidFunction*>(&FunctionPassthroughs.GetViewConfigurationProperties))
176   Вызывает GetProcAddrHelper(FunctionPassthroughs.GetInstanceProcAddr, *instance, "xrEnumerateViewConfigurationViews", reinterpret_cast<PFN_xrVoidFunction*>(&FunctionPassthroughs.EnumerateViewConfigurationViews))
177   Вызывает GetProcAddrHelper(FunctionPassthroughs.GetInstanceProcAddr, *instance, "xrEnumerateSwapchainFormats", reinterpret_cast<PFN_xrVoidFunction*>(&FunctionPassthroughs.EnumerateSwapchainFormats))
178   Вызывает GetProcAddrHelper(FunctionPassthroughs.GetInstanceProcAddr, *instance, "xrCreateSwapchain", reinterpret_cast<PFN_xrVoidFunction*>(&FunctionPassthroughs.CreateSwapchain))
179   Вызывает GetProcAddrHelper(FunctionPassthroughs.GetInstanceProcAddr, *instance, "xrDestroySwapchain", reinterpret_cast<PFN_xrVoidFunction*>(&FunctionPassthroughs.DestroySwapchain))
180   Вызывает GetProcAddrHelper(FunctionPassthroughs.GetInstanceProcAddr, *instance, "xrEnumerateSwapchainImages", reinterpret_cast<PFN_xrVoidFunction*>(&FunctionPassthroughs.EnumerateSwapchainImages))
181   Вызывает GetProcAddrHelper(FunctionPassthroughs.GetInstanceProcAddr, *instance, "xrAcquireSwapchainImage", reinterpret_cast<PFN_xrVoidFunction*>(&FunctionPassthroughs.AcquireSwapchainImage))
182   Вызывает GetProcAddrHelper(FunctionPassthroughs.GetInstanceProcAddr, *instance, "xrWaitSwapchainImage", reinterpret_cast<PFN_xrVoidFunction*>(&FunctionPassthroughs.WaitSwapchainImage))
183   Вызывает GetProcAddrHelper(FunctionPassthroughs.GetInstanceProcAddr, *instance, "xrReleaseSwapchainImage", reinterpret_cast<PFN_xrVoidFunction*>(&FunctionPassthroughs.ReleaseSwapchainImage))
184   Вызывает GetProcAddrHelper(FunctionPassthroughs.GetInstanceProcAddr, *instance, "xrBeginSession", reinterpret_cast<PFN_xrVoidFunction*>(&FunctionPassthroughs.BeginSession))
185   Вызывает GetProcAddrHelper(FunctionPassthroughs.GetInstanceProcAddr, *instance, "xrEndSession", reinterpret_cast<PFN_xrVoidFunction*>(&FunctionPassthroughs.EndSession))
186   Вызывает GetProcAddrHelper(FunctionPassthroughs.GetInstanceProcAddr, *instance, "xrRequestExitSession", reinterpret_cast<PFN_xrVoidFunction*>(&FunctionPassthroughs.RequestExitSession))
187   Вызывает GetProcAddrHelper(FunctionPassthroughs.GetInstanceProcAddr, *instance, "xrWaitFrame", reinterpret_cast<PFN_xrVoidFunction*>(&FunctionPassthroughs.WaitFrame))
188   Вызывает GetProcAddrHelper(FunctionPassthroughs.GetInstanceProcAddr, *instance, "xrBeginFrame", reinterpret_cast<PFN_xrVoidFunction*>(&FunctionPassthroughs.BeginFrame))
189   Вызывает GetProcAddrHelper(FunctionPassthroughs.GetInstanceProcAddr, *instance, "xrEndFrame", reinterpret_cast<PFN_xrVoidFunction*>(&FunctionPassthroughs.EndFrame))
190   Вызывает GetProcAddrHelper(FunctionPassthroughs.GetInstanceProcAddr, *instance, "xrLocateViews", reinterpret_cast<PFN_xrVoidFunction*>(&FunctionPassthroughs.LocateViews))
191   Вызывает GetProcAddrHelper(FunctionPassthroughs.GetInstanceProcAddr, *instance, "xrStringToPath", reinterpret_cast<PFN_xrVoidFunction*>(&FunctionPassthroughs.StringToPath))
192   Вызывает GetProcAddrHelper(FunctionPassthroughs.GetInstanceProcAddr, *instance, "xrPathToString", reinterpret_cast<PFN_xrVoidFunction*>(&FunctionPassthroughs.PathToString))
193   Вызывает GetProcAddrHelper(FunctionPassthroughs.GetInstanceProcAddr, *instance, "xrCreateActionSet", reinterpret_cast<PFN_xrVoidFunction*>(&FunctionPassthroughs.CreateActionSet))
194   Вызывает GetProcAddrHelper(FunctionPassthroughs.GetInstanceProcAddr, *instance, "xrDestroyActionSet", reinterpret_cast<PFN_xrVoidFunction*>(&FunctionPassthroughs.DestroyActionSet))
195   Вызывает GetProcAddrHelper(FunctionPassthroughs.GetInstanceProcAddr, *instance, "xrCreateAction", reinterpret_cast<PFN_xrVoidFunction*>(&FunctionPassthroughs.CreateAction))
196   Вызывает GetProcAddrHelper(FunctionPassthroughs.GetInstanceProcAddr, *instance, "xrDestroyAction", reinterpret_cast<PFN_xrVoidFunction*>(&FunctionPassthroughs.DestroyAction))
197   Вызывает GetProcAddrHelper(FunctionPassthroughs.GetInstanceProcAddr, *instance, "xrSuggestInteractionProfileBindings", reinterpret_cast<PFN_xrVoidFunction*>(&FunctionPassthroughs.SuggestInteractionProfileBindings))
198   Вызывает GetProcAddrHelper(FunctionPassthroughs.GetInstanceProcAddr, *instance, "xrAttachSessionActionSets", reinterpret_cast<PFN_xrVoidFunction*>(&FunctionPassthroughs.AttachSessionActionSets))
199   Вызывает GetProcAddrHelper(FunctionPassthroughs.GetInstanceProcAddr, *instance, "xrGetCurrentInteractionProfile", reinterpret_cast<PFN_xrVoidFunction*>(&FunctionPassthroughs.GetCurrentInteractionProfile))
200   Вызывает GetProcAddrHelper(FunctionPassthroughs.GetInstanceProcAddr, *instance, "xrGetActionStateBoolean", reinterpret_cast<PFN_xrVoidFunction*>(&FunctionPassthroughs.GetActionStateBoolean))
201   Вызывает GetProcAddrHelper(FunctionPassthroughs.GetInstanceProcAddr, *instance, "xrGetActionStateFloat", reinterpret_cast<PFN_xrVoidFunction*>(&FunctionPassthroughs.GetActionStateFloat))
202   Вызывает GetProcAddrHelper(FunctionPassthroughs.GetInstanceProcAddr, *instance, "xrGetActionStateVector2f", reinterpret_cast<PFN_xrVoidFunction*>(&FunctionPassthroughs.GetActionStateVector2f))
203   Вызывает GetProcAddrHelper(FunctionPassthroughs.GetInstanceProcAddr, *instance, "xrGetActionStatePose", reinterpret_cast<PFN_xrVoidFunction*>(&FunctionPassthroughs.GetActionStatePose))
204   Вызывает GetProcAddrHelper(FunctionPassthroughs.GetInstanceProcAddr, *instance, "xrSyncActions", reinterpret_cast<PFN_xrVoidFunction*>(&FunctionPassthroughs.SyncActions))
205   Вызывает GetProcAddrHelper(FunctionPassthroughs.GetInstanceProcAddr, *instance, "xrEnumerateBoundSourcesForAction", reinterpret_cast<PFN_xrVoidFunction*>(&FunctionPassthroughs.EnumerateBoundSourcesForAction))
206   Вызывает GetProcAddrHelper(FunctionPassthroughs.GetInstanceProcAddr, *instance, "xrGetInputSourceLocalizedName", reinterpret_cast<PFN_xrVoidFunction*>(&FunctionPassthroughs.GetInputSourceLocalizedName))
207   Вызывает GetProcAddrHelper(FunctionPassthroughs.GetInstanceProcAddr, *instance, "xrApplyHapticFeedback", reinterpret_cast<PFN_xrVoidFunction*>(&FunctionPassthroughs.ApplyHapticFeedback))
208   Вызывает GetProcAddrHelper(FunctionPassthroughs.GetInstanceProcAddr, *instance, "xrStopHapticFeedback", reinterpret_cast<PFN_xrVoidFunction*>(&FunctionPassthroughs.StopHapticFeedback))
211   Если (createInfo->enabledExtensionCount > 0)
213     Вызывает CaptureActiveExtensionNames.Reserve(createInfo->enabledExtensionCount)
216     Цикл — for (uint32 ExtensionIndex = 0; ExtensionIndex < createInfo->enabledExtensionCount; ExtensionIndex++)
218       Вызывает CaptureActiveExtensionNames.Add(ANSI_TO_TCHAR(createInfo->enabledExtensionNames[ExtensionIndex]))
221     Если (CaptureActiveExtensionNames.Contains(XR_KHR_VISIBILITY_MASK_EXTENSION_NAME))
223       Вызывает GetProcAddrHelper(FunctionPassthroughs.GetInstanceProcAddr, *instance, "xrGetVisibilityMaskKHR", reinterpret_cast<PFN_xrVoidFunction*>(&FunctionPassthroughs.GetVisibilityMaskKHR))
225     Ветка препроцессора — #if defined(XR_USE_GRAPHICS_API_D3D11)
226       Если (CaptureActiveExtensionNames.Contains(XR_KHR_D3D11_ENABLE_EXTENSION_NAME))
228         Вызывает GetProcAddrHelper(FunctionPassthroughs.GetInstanceProcAddr, *instance, "xrGetD3D11GraphicsRequirementsKHR", reinterpret_cast<PFN_xrVoidFunction*>(&FunctionPassthroughs.GetD3D11GraphicsRequirementsKHR))
231     Ветка препроцессора — #if defined(XR_USE_GRAPHICS_API_D3D12)
232       Если (CaptureActiveExtensionNames.Contains(XR_KHR_D3D12_ENABLE_EXTENSION_NAME))
234         Вызывает GetProcAddrHelper(FunctionPassthroughs.GetInstanceProcAddr, *instance, "xrGetD3D12GraphicsRequirementsKHR", reinterpret_cast<PFN_xrVoidFunction*>(&FunctionPassthroughs.GetD3D12GraphicsRequirementsKHR))
240 Возвращает Result
```

<a id="sym-794947"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerDestroyInstance

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeCaptureLayer.cpp, строка 244 · function

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerDestroyInstance(XrInstance instance)
```

AST · строки 244–249

```
246 Объявляет — const XrResult Result = FunctionPassthroughs.DestroyInstance(instance);
247 Вызывает CaptureEncoder.EncodeDestroyInstance(Result, instance)
248 Возвращает Result
```

<a id="sym-794948"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerGetInstanceProperties

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeCaptureLayer.cpp, строка 251 · function

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerGetInstanceProperties(XrInstance instance,XrInstanceProperties * instanceProperties)
```

AST · строки 251–256

```
253 Объявляет — const XrResult Result = FunctionPassthroughs.GetInstanceProperties(instance, instanceProperties);
254 Вызывает CaptureEncoder.EncodeGetInstanceProperties(Result, instance, instanceProperties)
255 Возвращает Result
```

<a id="sym-794949"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerPollEvent

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeCaptureLayer.cpp, строка 258 · function

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerPollEvent(XrInstance instance,XrEventDataBuffer * eventData)
```

AST · строки 258–263

```
260 Объявляет — const XrResult Result = FunctionPassthroughs.PollEvent(instance, eventData);
261 Вызывает CaptureEncoder.EncodePollEvent(Result, instance, eventData)
262 Возвращает Result
```

<a id="sym-794950"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerResultToString

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeCaptureLayer.cpp, строка 265 · function

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerResultToString(XrInstance instance,XrResult value,char buffer[XR_MAX_RESULT_STRING_SIZE])
```

AST · строки 265–270

```
267 Объявляет — const XrResult Result = FunctionPassthroughs.ResultToString(instance, value, buffer);
268 Вызывает CaptureEncoder.EncodeResultToString(Result, instance, value, buffer)
269 Возвращает Result
```

<a id="sym-794951"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerStructureTypeToString

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeCaptureLayer.cpp, строка 272 · function

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerStructureTypeToString(XrInstance instance,XrStructureType value,char buffer[XR_MAX_STRUCTURE_NAME_SIZE])
```

AST · строки 272–277

```
274 Объявляет — const XrResult Result = FunctionPassthroughs.StructureTypeToString(instance, value, buffer);
275 Вызывает CaptureEncoder.EncodeStructureTypeToString(Result, instance, value, buffer)
276 Возвращает Result
```

<a id="sym-794952"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerGetSystem

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeCaptureLayer.cpp, строка 279 · function

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerGetSystem(XrInstance instance,const XrSystemGetInfo * getInfo,XrSystemId * systemId)
```

AST · строки 279–286

```
281 Объявляет — const XrResult Result = FunctionPassthroughs.GetSystem(instance, getInfo, systemId);
282 Вызывает CaptureEncoder.EncodeGetSystem(Result, instance, getInfo, systemId)
283 Возвращает Result
```

<a id="sym-794953"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerGetSystemProperties

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeCaptureLayer.cpp, строка 288 · function

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerGetSystemProperties(XrInstance instance,XrSystemId systemId,XrSystemProperties * properties)
```

AST · строки 288–293

```
290 Объявляет — const XrResult Result = FunctionPassthroughs.GetSystemProperties(instance, systemId, properties);
291 Вызывает CaptureEncoder.EncodeGetSystemProperties(Result, instance, systemId, properties)
292 Возвращает Result
```

<a id="sym-794954"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerEnumerateEnvironmentBlendModes

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeCaptureLayer.cpp, строка 295 · function

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerEnumerateEnvironmentBlendModes(XrInstance instance,XrSystemId systemId,XrViewConfigurationType viewConfigurationType,uint32_t environmentBlendModeCapacityInput,uint32_t * environmentBlendModeCountOutput,XrEnvironmentBlendMode * environmentBlendModes)
```

AST · строки 295–300

```
297 Объявляет — const XrResult Result = FunctionPassthroughs.EnumerateEnvironmentBlendModes(instance, systemId, viewConfigurationType, environmentBlendModeCapacityInput, environmentBlendModeCountOutput, environmentBlendModes);
298 Вызывает CaptureEncoder.EncodeEnumerateEnvironmentBlendModes(Result, instance, systemId, viewConfigurationType, environmentBlendModeCapacityInput, environmentBlendModeCountOutput, environmentBlendModes)
299 Возвращает Result
```

<a id="sym-794955"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerCreateSession

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeCaptureLayer.cpp, строка 302 · function

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerCreateSession(XrInstance instance,const XrSessionCreateInfo * createInfo,XrSession * session)
```

AST · строки 302–307

```
304 Объявляет — const XrResult Result = FunctionPassthroughs.CreateSession(instance, createInfo, session);
305 Вызывает CaptureEncoder.EncodeCreateSession(Result, instance, createInfo, session)
306 Возвращает Result
```

<a id="sym-794956"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerDestroySession

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeCaptureLayer.cpp, строка 309 · function

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerDestroySession(XrSession session)
```

AST · строки 309–314

```
311 Объявляет — const XrResult Result = FunctionPassthroughs.DestroySession(session);
312 Вызывает CaptureEncoder.EncodeDestroySession(Result, session)
313 Возвращает Result
```

<a id="sym-794957"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerEnumerateReferenceSpaces

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeCaptureLayer.cpp, строка 316 · function

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerEnumerateReferenceSpaces(XrSession session,uint32_t spaceCapacityInput,uint32_t * spaceCountOutput,XrReferenceSpaceType * spaces)
```

AST · строки 316–321

```
318 Объявляет — const XrResult Result = FunctionPassthroughs.EnumerateReferenceSpaces(session, spaceCapacityInput, spaceCountOutput, spaces);
319 Вызывает CaptureEncoder.EncodeEnumerateReferenceSpaces(Result, session, spaceCapacityInput, spaceCountOutput, spaces)
320 Возвращает Result
```

<a id="sym-794958"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerCreateReferenceSpace

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeCaptureLayer.cpp, строка 323 · function

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerCreateReferenceSpace(XrSession session,const XrReferenceSpaceCreateInfo * createInfo,XrSpace * space)
```

AST · строки 323–328

```
325 Объявляет — const XrResult Result = FunctionPassthroughs.CreateReferenceSpace(session, createInfo, space);
326 Вызывает CaptureEncoder.EncodeCreateReferenceSpace(Result, session, createInfo, space)
327 Возвращает Result
```

<a id="sym-794959"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerGetReferenceSpaceBoundsRect

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeCaptureLayer.cpp, строка 329 · function

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerGetReferenceSpaceBoundsRect(XrSession session,XrReferenceSpaceType referenceSpaceType,XrExtent2Df * bounds)
```

AST · строки 329–334

```
331 Объявляет — const XrResult Result = FunctionPassthroughs.GetReferenceSpaceBoundsRect(session, referenceSpaceType, bounds);
332 Вызывает CaptureEncoder.EncodeGetReferenceSpaceBoundsRect(Result, session, referenceSpaceType, bounds)
333 Возвращает Result
```

<a id="sym-794960"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerCreateActionSpace

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeCaptureLayer.cpp, строка 335 · function

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerCreateActionSpace(XrSession session,const XrActionSpaceCreateInfo * createInfo,XrSpace * space)
```

AST · строки 335–340

```
337 Объявляет — const XrResult Result = FunctionPassthroughs.CreateActionSpace(session, createInfo, space);
338 Вызывает CaptureEncoder.EncodeCreateActionSpace(Result, session, createInfo, space)
339 Возвращает Result
```

<a id="sym-794961"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerLocateSpace

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeCaptureLayer.cpp, строка 341 · function

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerLocateSpace(XrSpace space,XrSpace baseSpace,XrTime time,XrSpaceLocation * location)
```

AST · строки 341–346

```
343 Объявляет — const XrResult Result = FunctionPassthroughs.LocateSpace(space, baseSpace, time, location);
344 Вызывает CaptureEncoder.EncodeLocateSpace(Result, space, baseSpace, time, location)
345 Возвращает Result
```

<a id="sym-794962"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerDestroySpace

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeCaptureLayer.cpp, строка 347 · function

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerDestroySpace(XrSpace space)
```

AST · строки 347–352

```
349 Объявляет — const XrResult Result = FunctionPassthroughs.DestroySpace(space);
350 Вызывает CaptureEncoder.EncodeDestroySpace(Result, space)
351 Возвращает Result
```

<a id="sym-794963"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerEnumerateViewConfigurations

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeCaptureLayer.cpp, строка 353 · function

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerEnumerateViewConfigurations(XrInstance instance,XrSystemId systemId,uint32_t viewConfigurationTypeCapacityInput,uint32_t * viewConfigurationTypeCountOutput,XrViewConfigurationType * viewConfigurationTypes)
```

AST · строки 353–358

```
355 Объявляет — const XrResult Result = FunctionPassthroughs.EnumerateViewConfigurations(instance, systemId, viewConfigurationTypeCapacityInput, viewConfigurationTypeCountOutput, viewConfigurationTypes);
356 Вызывает CaptureEncoder.EncodeEnumerateViewConfigurations(Result, instance, systemId, viewConfigurationTypeCapacityInput, viewConfigurationTypeCountOutput, viewConfigurationTypes)
357 Возвращает Result
```

<a id="sym-794964"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerGetViewConfigurationProperties

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeCaptureLayer.cpp, строка 359 · function

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerGetViewConfigurationProperties(XrInstance instance,XrSystemId systemId,XrViewConfigurationType viewConfigurationType,XrViewConfigurationProperties * configurationProperties)
```

AST · строки 359–365

```
362 Объявляет — const XrResult Result = FunctionPassthroughs.GetViewConfigurationProperties(instance, systemId, viewConfigurationType, configurationProperties);
363 Вызывает CaptureEncoder.EncodeGetViewConfigurationProperties(Result, instance, systemId, viewConfigurationType, configurationProperties)
364 Возвращает Result
```

<a id="sym-794965"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerEnumerateViewConfigurationViews

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeCaptureLayer.cpp, строка 366 · function

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerEnumerateViewConfigurationViews(XrInstance instance,XrSystemId systemId,XrViewConfigurationType viewConfigurationType,uint32_t viewCapacityInput,uint32_t * viewCountOutput,XrViewConfigurationView * views)
```

AST · строки 366–371

```
368 Объявляет — const XrResult Result = FunctionPassthroughs.EnumerateViewConfigurationViews(instance, systemId, viewConfigurationType, viewCapacityInput, viewCountOutput, views);
369 Вызывает CaptureEncoder.EncodeEnumerateViewConfigurationViews(Result, instance, systemId, viewConfigurationType, viewCapacityInput, viewCountOutput, views)
370 Возвращает Result
```

<a id="sym-794966"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerEnumerateSwapchainFormats

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeCaptureLayer.cpp, строка 372 · function

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerEnumerateSwapchainFormats(XrSession session,uint32_t formatCapacityInput,uint32_t * formatCountOutput,int64_t * formats)
```

AST · строки 372–377

```
374 Объявляет — const XrResult Result = FunctionPassthroughs.EnumerateSwapchainFormats(session, formatCapacityInput, formatCountOutput, formats);
375 Вызывает CaptureEncoder.EncodeEnumerateSwapchainFormats(Result, session, formatCapacityInput, formatCountOutput, formats)
376 Возвращает Result
```

<a id="sym-794967"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerCreateSwapchain

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeCaptureLayer.cpp, строка 378 · function

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerCreateSwapchain(XrSession session,const XrSwapchainCreateInfo * createInfo,XrSwapchain * swapchain)
```

AST · строки 378–383

```
380 Объявляет — const XrResult Result = FunctionPassthroughs.CreateSwapchain(session, createInfo, swapchain);
381 Вызывает CaptureEncoder.EncodeCreateSwapchain(Result, session, createInfo, swapchain)
382 Возвращает Result
```

<a id="sym-794968"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerDestroySwapchain

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeCaptureLayer.cpp, строка 384 · function

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerDestroySwapchain(XrSwapchain swapchain)
```

AST · строки 384–389

```
386 Объявляет — const XrResult Result = FunctionPassthroughs.DestroySwapchain(swapchain);
387 Вызывает CaptureEncoder.EncodeDestroySwapchain(Result, swapchain)
388 Возвращает Result
```

<a id="sym-794969"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerEnumerateSwapchainImages

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeCaptureLayer.cpp, строка 390 · function

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerEnumerateSwapchainImages(XrSwapchain swapchain,uint32_t imageCapacityInput,uint32_t * imageCountOutput,XrSwapchainImageBaseHeader * images)
```

AST · строки 390–395

```
392 Объявляет — const XrResult Result = FunctionPassthroughs.EnumerateSwapchainImages(swapchain, imageCapacityInput, imageCountOutput, images);
393 Вызывает CaptureEncoder.EncodeEnumerateSwapchainImages(Result, swapchain, imageCapacityInput, imageCountOutput, images)
394 Возвращает Result
```

<a id="sym-794970"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerAcquireSwapchainImage

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeCaptureLayer.cpp, строка 396 · function

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerAcquireSwapchainImage(XrSwapchain swapchain,const XrSwapchainImageAcquireInfo * acquireInfo,uint32_t * index)
```

AST · строки 396–401

```
398 Объявляет — const XrResult Result = FunctionPassthroughs.AcquireSwapchainImage(swapchain, acquireInfo, index);
399 Вызывает CaptureEncoder.EncodeAcquireSwapchainImage(Result, swapchain, acquireInfo, index)
400 Возвращает Result
```

<a id="sym-794971"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerWaitSwapchainImage

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeCaptureLayer.cpp, строка 402 · function

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerWaitSwapchainImage(XrSwapchain swapchain,const XrSwapchainImageWaitInfo * waitInfo)
```

AST · строки 402–407

```
404 Объявляет — const XrResult Result = FunctionPassthroughs.WaitSwapchainImage(swapchain, waitInfo);
405 Вызывает CaptureEncoder.EncodeWaitSwapchainImage(Result, swapchain, waitInfo)
406 Возвращает Result
```

<a id="sym-794972"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerReleaseSwapchainImage

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeCaptureLayer.cpp, строка 408 · function

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerReleaseSwapchainImage(XrSwapchain swapchain,const XrSwapchainImageReleaseInfo * releaseInfo)
```

AST · строки 408–413

```
410 Объявляет — const XrResult Result = FunctionPassthroughs.ReleaseSwapchainImage(swapchain, releaseInfo);
411 Вызывает CaptureEncoder.EncodeReleaseSwapchainImage(Result, swapchain, releaseInfo)
412 Возвращает Result
```

<a id="sym-794973"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerBeginSession

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeCaptureLayer.cpp, строка 414 · function

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerBeginSession(XrSession session,const XrSessionBeginInfo * beginInfo)
```

AST · строки 414–419

```
416 Объявляет — const XrResult Result = FunctionPassthroughs.BeginSession(session, beginInfo);
417 Вызывает CaptureEncoder.EncodeBeginSession(Result, session, beginInfo)
418 Возвращает Result
```

<a id="sym-794974"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerEndSession

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeCaptureLayer.cpp, строка 420 · function

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerEndSession(XrSession session)
```

AST · строки 420–430

```
422 Объявляет — const XrResult Result = FunctionPassthroughs.EndSession(session);
423 Вызывает CaptureEncoder.EncodeEndSession(Result, session)
427 Вызывает SaveCaptureToFile()
429 Возвращает Result
```

<a id="sym-794975"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerRequestExitSession

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeCaptureLayer.cpp, строка 431 · function

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerRequestExitSession(XrSession session)
```

AST · строки 431–436

```
433 Объявляет — const XrResult Result = FunctionPassthroughs.RequestExitSession(session);
434 Вызывает CaptureEncoder.EncodeRequestExitSession(Result, session)
435 Возвращает Result
```

<a id="sym-794976"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerWaitFrame

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeCaptureLayer.cpp, строка 437 · function

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerWaitFrame(XrSession session,const XrFrameWaitInfo * frameWaitInfo,XrFrameState * frameState)
```

AST · строки 437–442

```
439 Объявляет — const XrResult Result = FunctionPassthroughs.WaitFrame(session, frameWaitInfo, frameState);
440 Вызывает CaptureEncoder.EncodeWaitFrame(Result, session, frameWaitInfo, frameState)
441 Возвращает Result
```

<a id="sym-794977"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerBeginFrame

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeCaptureLayer.cpp, строка 443 · function

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerBeginFrame(XrSession session,const XrFrameBeginInfo * frameBeginInfo)
```

AST · строки 443–448

```
445 Объявляет — const XrResult Result = FunctionPassthroughs.BeginFrame(session, frameBeginInfo);
446 Вызывает CaptureEncoder.EncodeBeginFrame(Result, session, frameBeginInfo)
447 Возвращает Result
```

<a id="sym-794978"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerEndFrame

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeCaptureLayer.cpp, строка 449 · function

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerEndFrame(XrSession session,const XrFrameEndInfo * frameEndInfo)
```

AST · строки 449–454

```
451 Объявляет — const XrResult Result = FunctionPassthroughs.EndFrame(session, frameEndInfo);
452 Вызывает CaptureEncoder.EncodeEndFrame(Result, session, frameEndInfo)
453 Возвращает Result
```

<a id="sym-794979"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerLocateViews

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeCaptureLayer.cpp, строка 455 · function

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerLocateViews(XrSession session,const XrViewLocateInfo * viewLocateInfo,XrViewState * viewState,uint32_t viewCapacityInput,uint32_t * viewCountOutput,XrView * views)
```

AST · строки 455–460

```
457 Объявляет — const XrResult Result = FunctionPassthroughs.LocateViews(session, viewLocateInfo, viewState, viewCapacityInput, viewCountOutput, views);
458 Вызывает CaptureEncoder.EncodeLocateViews(Result, session, viewLocateInfo, viewState, viewCapacityInput, viewCountOutput, views)
459 Возвращает Result
```

<a id="sym-794980"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerStringToPath

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeCaptureLayer.cpp, строка 461 · function

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerStringToPath(XrInstance instance,const char * pathString,XrPath * path)
```

AST · строки 461–466

```
463 Объявляет — const XrResult Result = FunctionPassthroughs.StringToPath(instance, pathString, path);
464 Вызывает CaptureEncoder.EncodeStringToPath(Result, instance, pathString, path)
465 Возвращает Result
```

<a id="sym-794981"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerPathToString

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeCaptureLayer.cpp, строка 467 · function

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerPathToString(XrInstance instance,XrPath path,uint32_t bufferCapacityInput,uint32_t * bufferCountOutput,char * buffer)
```

AST · строки 467–472

```
469 Объявляет — const XrResult Result = FunctionPassthroughs.PathToString(instance, path, bufferCapacityInput, bufferCountOutput, buffer);
470 Вызывает CaptureEncoder.EncodePathToString(Result, instance, path, bufferCapacityInput, bufferCountOutput, buffer)
471 Возвращает Result
```

<a id="sym-794982"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerCreateActionSet

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeCaptureLayer.cpp, строка 473 · function

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerCreateActionSet(XrInstance instance,const XrActionSetCreateInfo * createInfo,XrActionSet * actionSet)
```

AST · строки 473–478

```
475 Объявляет — const XrResult Result = FunctionPassthroughs.CreateActionSet(instance, createInfo, actionSet);
476 Вызывает CaptureEncoder.EncodeCreateActionSet(Result, instance, createInfo, actionSet)
477 Возвращает Result
```

<a id="sym-794983"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerDestroyActionSet

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeCaptureLayer.cpp, строка 479 · function

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerDestroyActionSet(XrActionSet actionSet)
```

AST · строки 479–484

```
481 Объявляет — const XrResult Result = FunctionPassthroughs.DestroyActionSet(actionSet);
482 Вызывает CaptureEncoder.EncodeDestroyActionSet(Result, actionSet)
483 Возвращает Result
```

<a id="sym-794984"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerCreateAction

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeCaptureLayer.cpp, строка 485 · function

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerCreateAction(XrActionSet actionSet,const XrActionCreateInfo * createInfo,XrAction * action)
```

AST · строки 485–490

```
487 Объявляет — const XrResult Result = FunctionPassthroughs.CreateAction(actionSet, createInfo, action);
488 Вызывает CaptureEncoder.EncodeCreateAction(Result, actionSet, createInfo, action)
489 Возвращает Result
```

<a id="sym-794985"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerDestroyAction

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeCaptureLayer.cpp, строка 491 · function

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerDestroyAction(XrAction action)
```

AST · строки 491–496

```
493 Объявляет — const XrResult Result = FunctionPassthroughs.DestroyAction(action);
494 Вызывает CaptureEncoder.EncodeDestroyAction(Result, action)
495 Возвращает Result
```

<a id="sym-794986"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerSuggestInteractionProfileBindings

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeCaptureLayer.cpp, строка 497 · function

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerSuggestInteractionProfileBindings(XrInstance instance,const XrInteractionProfileSuggestedBinding * suggestedBindings)
```

AST · строки 497–502

```
499 Объявляет — const XrResult Result = FunctionPassthroughs.SuggestInteractionProfileBindings(instance, suggestedBindings);
500 Вызывает CaptureEncoder.EncodeSuggestInteractionProfileBindings(Result, instance, suggestedBindings)
501 Возвращает Result
```

<a id="sym-794987"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerAttachSessionActionSets

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeCaptureLayer.cpp, строка 503 · function

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerAttachSessionActionSets(XrSession session,const XrSessionActionSetsAttachInfo * attachInfo)
```

AST · строки 503–508

```
505 Объявляет — const XrResult Result = FunctionPassthroughs.AttachSessionActionSets(session, attachInfo);
506 Вызывает CaptureEncoder.EncodeAttachSessionActionSets(Result, session, attachInfo)
507 Возвращает Result
```

<a id="sym-794988"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerGetCurrentInteractionProfile

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeCaptureLayer.cpp, строка 509 · function

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerGetCurrentInteractionProfile(XrSession session,XrPath topLevelUserPath,XrInteractionProfileState * interactionProfile)
```

AST · строки 509–514

```
511 Объявляет — const XrResult Result = FunctionPassthroughs.GetCurrentInteractionProfile(session, topLevelUserPath, interactionProfile);
512 Вызывает CaptureEncoder.EncodeGetCurrentInteractionProfile(Result, session, topLevelUserPath, interactionProfile)
513 Возвращает Result
```

<a id="sym-794989"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerGetActionStateBoolean

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeCaptureLayer.cpp, строка 515 · function

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerGetActionStateBoolean(XrSession session,const XrActionStateGetInfo * getInfo,XrActionStateBoolean * state)
```

AST · строки 515–520

```
517 Объявляет — const XrResult Result = FunctionPassthroughs.GetActionStateBoolean(session, getInfo, state);
518 Вызывает CaptureEncoder.EncodeGetActionStateBoolean(Result, session, getInfo, state)
519 Возвращает Result
```

<a id="sym-794990"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerGetActionStateFloat

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeCaptureLayer.cpp, строка 521 · function

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerGetActionStateFloat(XrSession session,const XrActionStateGetInfo * getInfo,XrActionStateFloat * state)
```

AST · строки 521–526

```
523 Объявляет — const XrResult Result = FunctionPassthroughs.GetActionStateFloat(session, getInfo, state);
524 Вызывает CaptureEncoder.EncodeGetActionStateFloat(Result, session, getInfo, state)
525 Возвращает Result
```

<a id="sym-794991"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerGetActionStateVector2f

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeCaptureLayer.cpp, строка 527 · function

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerGetActionStateVector2f(XrSession session,const XrActionStateGetInfo * getInfo,XrActionStateVector2f * state)
```

AST · строки 527–532

```
529 Объявляет — const XrResult Result = FunctionPassthroughs.GetActionStateVector2f(session, getInfo, state);
530 Вызывает CaptureEncoder.EncodeGetActionStateVector2f(Result, session, getInfo, state)
531 Возвращает Result
```

<a id="sym-794992"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerGetActionStatePose

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeCaptureLayer.cpp, строка 533 · function

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerGetActionStatePose(XrSession session,const XrActionStateGetInfo * getInfo,XrActionStatePose * state)
```

AST · строки 533–538

```
535 Объявляет — const XrResult Result = FunctionPassthroughs.GetActionStatePose(session, getInfo, state);
536 Вызывает CaptureEncoder.EncodeGetActionStatePose(Result, session, getInfo, state)
537 Возвращает Result
```

<a id="sym-794993"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerSyncActions

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeCaptureLayer.cpp, строка 539 · function

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerSyncActions(XrSession session,const XrActionsSyncInfo * syncInfo)
```

AST · строки 539–544

```
541 Объявляет — const XrResult Result = FunctionPassthroughs.SyncActions(session, syncInfo);
542 Вызывает CaptureEncoder.EncodeSyncActions(Result, session, syncInfo)
543 Возвращает Result
```

<a id="sym-794994"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerEnumerateBoundSourcesForAction

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeCaptureLayer.cpp, строка 545 · function

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerEnumerateBoundSourcesForAction(XrSession session,const XrBoundSourcesForActionEnumerateInfo * enumerateInfo,uint32_t sourceCapacityInput,uint32_t * sourceCountOutput,XrPath * sources)
```

AST · строки 545–550

```
547 Объявляет — const XrResult Result = FunctionPassthroughs.EnumerateBoundSourcesForAction(session, enumerateInfo, sourceCapacityInput, sourceCountOutput, sources);
548 Вызывает CaptureEncoder.EncodeEnumerateBoundSourcesForAction(Result, session, enumerateInfo, sourceCapacityInput, sourceCountOutput, sources)
549 Возвращает Result
```

<a id="sym-794995"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerGetInputSourceLocalizedName

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeCaptureLayer.cpp, строка 551 · function

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerGetInputSourceLocalizedName(XrSession session,const XrInputSourceLocalizedNameGetInfo * getInfo,uint32_t bufferCapacityInput,uint32_t * bufferCountOutput,char * buffer)
```

AST · строки 551–556

```
553 Объявляет — const XrResult Result = FunctionPassthroughs.GetInputSourceLocalizedName(session, getInfo, bufferCapacityInput, bufferCountOutput, buffer);
554 Вызывает CaptureEncoder.EncodeGetInputSourceLocalizedName(Result, session, getInfo, bufferCapacityInput, bufferCountOutput, buffer)
555 Возвращает Result
```

<a id="sym-794996"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerApplyHapticFeedback

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeCaptureLayer.cpp, строка 557 · function

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerApplyHapticFeedback(XrSession session,const XrHapticActionInfo * hapticActionInfo,const XrHapticBaseHeader * hapticFeedback)
```

AST · строки 557–562

```
559 Объявляет — const XrResult Result = FunctionPassthroughs.ApplyHapticFeedback(session, hapticActionInfo, hapticFeedback);
560 Вызывает CaptureEncoder.EncodeApplyHapticFeedback(Result, session, hapticActionInfo, hapticFeedback)
561 Возвращает Result
```

<a id="sym-794997"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerStopHapticFeedback

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeCaptureLayer.cpp, строка 563 · function

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerStopHapticFeedback(XrSession session,const XrHapticActionInfo * hapticActionInfo)
```

AST · строки 563–568

```
565 Объявляет — const XrResult Result = FunctionPassthroughs.StopHapticFeedback(session, hapticActionInfo);
566 Вызывает CaptureEncoder.EncodeStopHapticFeedback(Result, session, hapticActionInfo)
567 Возвращает Result
```

<a id="sym-794998"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerInitializeLoaderKHR

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeCaptureLayer.cpp, строка 573 · function

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerInitializeLoaderKHR(const XrLoaderInitInfoBaseHeaderKHR * loaderInitInfo)
```

AST · строки 573–578

```
577 Возвращает XrResult::XR_ERROR_FUNCTION_UNSUPPORTED
```

<a id="sym-794999"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerGetVisibilityMaskKHR

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeCaptureLayer.cpp, строка 583 · function

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerGetVisibilityMaskKHR(XrSession session,XrViewConfigurationType viewConfigurationType,uint32_t viewIndex,XrVisibilityMaskTypeKHR visibilityMaskType,XrVisibilityMaskKHR * visibilityMask)
```

AST · строки 583–588

```
585 Объявляет — const XrResult Result = FunctionPassthroughs.GetVisibilityMaskKHR(session, viewConfigurationType, viewIndex, visibilityMaskType, visibilityMask);
586 Вызывает CaptureEncoder.EncodeGetVisibilityMaskKHR(Result, session, viewConfigurationType, viewIndex, visibilityMaskType, visibilityMask)
587 Возвращает Result
```

<a id="sym-795000"></a>

## UE::XRScribe::FOpenXRCaptureLayer::XrLayerGetD3D11GraphicsRequirementsKHR

Plugins/Runtime/XR/XRScribe/Source/XRScribe/Private/XRScribeCaptureLayer.cpp, строка 592 · function

```
XrResult UE::XRScribe::FOpenXRCaptureLayer::XrLayerGetD3D11GraphicsRequirementsKHR(XrInstance instance,XrSystemId systemId,XrGraphicsRequirementsD3D11KHR * graphicsRequirements)
```

AST · строки 592–597

```
594 Объявляет — const XrResult Result = FunctionPassthroughs.GetD3D11GraphicsRequirementsKHR(instance, systemId, graphicsRequirements);
595 Вызывает CaptureEncoder.EncodeGetD3D11GraphicsRequirementsKHR(Result, instance, systemId, graphicsRequirements)
596 Возвращает Result
```

