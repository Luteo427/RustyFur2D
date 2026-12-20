# Записи 1467001–1468000

[По модулям](README.md) · [Предыдущий том](symbols-1467.md) · [Следующий том](symbols-1469.md)

<a id="sym-1467001"></a>

## FDefaultGameMoviePlayer::SetupLoadingScreenFromIni

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.h, строка 91 · prototype

```
void FDefaultGameMoviePlayer::SetupLoadingScreenFromIni()
```

[Разбор связанной реализации](symbols-1467.md#sym-1466955)

<a id="sym-1467002"></a>

## FDefaultGameMoviePlayer::SetViewportDPIScale

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.h, строка 92 · prototype

```
void FDefaultGameMoviePlayer::SetViewportDPIScale(float InViewportDPIScale)
```

[Разбор связанной реализации](symbols-1467.md#sym-1466957)

<a id="sym-1467003"></a>

## FDefaultGameMoviePlayer::IsInitialized

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.h, строка 94 · function

```
bool FDefaultGameMoviePlayer::IsInitialized() const
```

AST · строки 94–94

```
94 Возвращает bInitialized
```

<a id="sym-1467004"></a>

## FDefaultGameMoviePlayer::IsStartupMoviePlaying

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.h, строка 97 · function

```
bool FDefaultGameMoviePlayer::IsStartupMoviePlaying() const
```

AST · строки 97–97

```
97 Возвращает IsMoviePlaying
```

<a id="sym-1467005"></a>

## FDefaultGameMoviePlayer::OnPrepareLoadingScreen

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.h, строка 99 · function

```
FOnPrepareLoadingScreen & FDefaultGameMoviePlayer::OnPrepareLoadingScreen()
```

Границы Ctags · строки 99–99

```
99 Возвращает OnPrepareLoadingScreenDelegate
```

<a id="sym-1467006"></a>

## FDefaultGameMoviePlayer::OnMoviePlaybackStarted

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.h, строка 100 · function

```
FOnMoviePlaybackStarted & FDefaultGameMoviePlayer::OnMoviePlaybackStarted()
```

Границы Ctags · строки 100–100

```
100 Возвращает OnMoviePlaybackStartedDelegate
```

<a id="sym-1467007"></a>

## FDefaultGameMoviePlayer::OnMoviePlaybackTick

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.h, строка 101 · function

```
FOnMoviePlaybackTick & FDefaultGameMoviePlayer::OnMoviePlaybackTick()
```

Границы Ctags · строки 101–101

```
101 Возвращает OnMoviePlaybackTickDelegate
```

<a id="sym-1467008"></a>

## FDefaultGameMoviePlayer::OnMoviePlaybackFinished

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.h, строка 102 · function

```
FOnMoviePlaybackFinished & FDefaultGameMoviePlayer::OnMoviePlaybackFinished()
```

Границы Ctags · строки 102–102

```
102 Возвращает OnMoviePlaybackFinishedDelegate
```

<a id="sym-1467009"></a>

## FDefaultGameMoviePlayer::OnMovieClipFinished

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.h, строка 103 · function

```
FOnMovieClipFinished & FDefaultGameMoviePlayer::OnMovieClipFinished()
```

Границы Ctags · строки 103–103

```
103 Возвращает OnMovieClipFinishedDelegate
```

<a id="sym-1467010"></a>

## FDefaultGameMoviePlayer::BlockingStarted

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.h, строка 106 · prototype

```
void FDefaultGameMoviePlayer::BlockingStarted()
```

[Разбор связанной реализации](symbols-1467.md#sym-1466946)

Комментарий исходника

```
IMoviePlayerProxyServer interface.
```

<a id="sym-1467011"></a>

## FDefaultGameMoviePlayer::BlockingTick

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.h, строка 107 · prototype

```
void FDefaultGameMoviePlayer::BlockingTick()
```

[Разбор связанной реализации](symbols-1467.md#sym-1466947)

<a id="sym-1467012"></a>

## FDefaultGameMoviePlayer::BlockingFinished

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.h, строка 108 · prototype

```
void FDefaultGameMoviePlayer::BlockingFinished()
```

[Разбор связанной реализации](symbols-1467.md#sym-1466948)

<a id="sym-1467013"></a>

## FDefaultGameMoviePlayer::SetIsSlateThreadAllowed

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.h, строка 109 · prototype

```
void FDefaultGameMoviePlayer::SetIsSlateThreadAllowed(bool bInIsSlateThreadAllowed)
```

[Разбор связанной реализации](symbols-1467.md#sym-1466949)

<a id="sym-1467014"></a>

## FDefaultGameMoviePlayer::Tick

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.h, строка 112 · prototype

```
void FDefaultGameMoviePlayer::Tick(FRHICommandListImmediate & RHICmdList,float DeltaTime)
```

[Разбор связанной реализации](symbols-1467.md#sym-1466950)

Комментарий исходника

```
FTickableObjectRenderThread interface
```

<a id="sym-1467015"></a>

## FDefaultGameMoviePlayer::GetStatId

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.h, строка 113 · prototype

```
TStatId FDefaultGameMoviePlayer::GetStatId() const
```

[Разбор связанной реализации](symbols-1467.md#sym-1466952)

<a id="sym-1467016"></a>

## FDefaultGameMoviePlayer::IsTickable

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.h, строка 114 · prototype

```
bool FDefaultGameMoviePlayer::IsTickable() const
```

[Разбор связанной реализации](symbols-1467.md#sym-1466953)

<a id="sym-1467017"></a>

## FDefaultGameMoviePlayer::OnLoadingScreenMouseButtonDown

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.h, строка 117 · prototype

```
FReply FDefaultGameMoviePlayer::OnLoadingScreenMouseButtonDown(const FGeometry & Geometry,const FPointerEvent & PointerEvent)
```

[Разбор связанной реализации](symbols-1467.md#sym-1466964)

Комментарий исходника

```
Callback for clicking on the viewport
```

<a id="sym-1467018"></a>

## FDefaultGameMoviePlayer::OnLoadingScreenKeyDown

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.h, строка 118 · prototype

```
FReply FDefaultGameMoviePlayer::OnLoadingScreenKeyDown(const FGeometry & Geometry,const FKeyEvent & KeyEvent)
```

[Разбор связанной реализации](symbols-1467.md#sym-1466965)

<a id="sym-1467019"></a>

## FDefaultGameMoviePlayer::SetSlateOverlayWidget

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.h, строка 120 · prototype

```
void FDefaultGameMoviePlayer::SetSlateOverlayWidget(TSharedPtr<SWidget> NewOverlayWidget)
```

[Разбор связанной реализации](symbols-1467.md#sym-1466969)

<a id="sym-1467020"></a>

## FDefaultGameMoviePlayer::WillAutoCompleteWhenLoadFinishes

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.h, строка 122 · prototype

```
bool FDefaultGameMoviePlayer::WillAutoCompleteWhenLoadFinishes()
```

[Разбор связанной реализации](symbols-1467.md#sym-1466970)

<a id="sym-1467021"></a>

## FDefaultGameMoviePlayer::GetMovieName

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.h, строка 124 · prototype

```
FString FDefaultGameMoviePlayer::GetMovieName()
```

[Разбор связанной реализации](symbols-1467.md#sym-1466971)

<a id="sym-1467022"></a>

## FDefaultGameMoviePlayer::IsLastMovieInPlaylist

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.h, строка 125 · prototype

```
bool FDefaultGameMoviePlayer::IsLastMovieInPlaylist()
```

[Разбор связанной реализации](symbols-1467.md#sym-1466972)

<a id="sym-1467023"></a>

## FDefaultGameMoviePlayer::ForceCompletion

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.h, строка 127 · prototype

```
void FDefaultGameMoviePlayer::ForceCompletion()
```

[Разбор связанной реализации](symbols-1467.md#sym-1466977)

<a id="sym-1467024"></a>

## FDefaultGameMoviePlayer::Suspend

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.h, строка 128 · prototype

```
void FDefaultGameMoviePlayer::Suspend()
```

[Разбор связанной реализации](symbols-1467.md#sym-1466978)

<a id="sym-1467025"></a>

## FDefaultGameMoviePlayer::Resume

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.h, строка 129 · prototype

```
void FDefaultGameMoviePlayer::Resume()
```

[Разбор связанной реализации](symbols-1467.md#sym-1466979)

<a id="sym-1467026"></a>

## FDefaultGameMoviePlayer::SetIsPlayOnBlockingEnabled

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.h, строка 131 · prototype

```
void FDefaultGameMoviePlayer::SetIsPlayOnBlockingEnabled(bool bIsEnabled)
```

[Разбор связанной реализации](symbols-1467.md#sym-1466980)

<a id="sym-1467027"></a>

## FDefaultGameMoviePlayer::GetViewportDPIScale

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.h, строка 133 · prototype

```
float FDefaultGameMoviePlayer::GetViewportDPIScale() const
```

[Разбор связанной реализации](symbols-1467.md#sym-1466976)

<a id="sym-1467028"></a>

## FDefaultGameMoviePlayer::OnMainWindowClosed

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.h, строка 135 · prototype

```
void FDefaultGameMoviePlayer::OnMainWindowClosed(const TSharedRef<SWindow> & Window)
```

[Разбор связанной реализации](symbols-1467.md#sym-1466930)

<a id="sym-1467029"></a>

## FDefaultGameMoviePlayer::TickStreamer

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.h, строка 140 · prototype

```
void FDefaultGameMoviePlayer::TickStreamer(FRHICommandListImmediate & RHICmdList,float DeltaTime)
```

[Разбор связанной реализации](symbols-1467.md#sym-1466951)

Комментарий исходника

```
Ticks the underlying MovieStreamer.  Must be done exactly once before each DrawWindows call.
```

<a id="sym-1467030"></a>

## FDefaultGameMoviePlayer::MovieStreamingIsPrepared

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.h, строка 143 · prototype

```
bool FDefaultGameMoviePlayer::MovieStreamingIsPrepared() const
```

[Разбор связанной реализации](symbols-1467.md#sym-1466958)

Комментарий исходника

```
True if we have both a registered movie streamer and movies to stream
```

<a id="sym-1467031"></a>

## FDefaultGameMoviePlayer::IsMovieStreamingFinished

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.h, строка 146 · prototype

```
bool FDefaultGameMoviePlayer::IsMovieStreamingFinished() const
```

[Разбор связанной реализации](symbols-1467.md#sym-1466945)

Комментарий исходника

```
True if movie streamer has finished streaming all the movies it wanted to
```

<a id="sym-1467032"></a>

## FDefaultGameMoviePlayer::GetMovieSize

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.h, строка 149 · prototype

```
FVector2D FDefaultGameMoviePlayer::GetMovieSize() const
```

[Разбор связанной реализации](symbols-1467.md#sym-1466959)

Комментарий исходника

```
Callbacks for movie sizing for the movie viewport
```

<a id="sym-1467033"></a>

## FDefaultGameMoviePlayer::GetMovieWidth

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.h, строка 150 · prototype

```
FOptionalSize FDefaultGameMoviePlayer::GetMovieWidth() const
```

[Разбор связанной реализации](symbols-1467.md#sym-1466960)

<a id="sym-1467034"></a>

## FDefaultGameMoviePlayer::GetMovieHeight

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.h, строка 151 · prototype

```
FOptionalSize FDefaultGameMoviePlayer::GetMovieHeight() const
```

[Разбор связанной реализации](symbols-1467.md#sym-1466961)

<a id="sym-1467035"></a>

## FDefaultGameMoviePlayer::GetSlateBackgroundVisibility

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.h, строка 152 · prototype

```
EVisibility FDefaultGameMoviePlayer::GetSlateBackgroundVisibility() const
```

[Разбор связанной реализации](symbols-1467.md#sym-1466962)

<a id="sym-1467036"></a>

## FDefaultGameMoviePlayer::GetViewportVisibility

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.h, строка 153 · prototype

```
EVisibility FDefaultGameMoviePlayer::GetViewportVisibility() const
```

[Разбор связанной реализации](symbols-1467.md#sym-1466963)

<a id="sym-1467037"></a>

## FDefaultGameMoviePlayer::OnPreLoadMap

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.h, строка 156 · prototype

```
void FDefaultGameMoviePlayer::OnPreLoadMap(const FString & LevelName)
```

[Разбор связанной реализации](symbols-1467.md#sym-1466967)

Комментарий исходника

```
Called via a delegate in the engine when maps start to load
```

<a id="sym-1467038"></a>

## FDefaultGameMoviePlayer::OnPostLoadMap

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.h, строка 159 · prototype

```
void FDefaultGameMoviePlayer::OnPostLoadMap(UWorld * LoadedWorld)
```

[Разбор связанной реализации](symbols-1467.md#sym-1466968)

Комментарий исходника

```
Called via a delegate in the engine when maps finish loading
```

<a id="sym-1467039"></a>

## FDefaultGameMoviePlayer::CanPlayMovie

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.h, строка 162 · prototype

```
bool FDefaultGameMoviePlayer::CanPlayMovie() const
```

[Разбор связанной реализации](symbols-1467.md#sym-1466938)

Комментарий исходника

```
Check if the device can render on a parallel thread on the initial loading
```

<a id="sym-1467040"></a>

## FDefaultGameMoviePlayer::FDefaultGameMoviePlayer

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.h, строка 164 · prototype

```
FDefaultGameMoviePlayer::FDefaultGameMoviePlayer()
```

[Разбор связанной реализации](symbols-1467.md#sym-1466924)

<a id="sym-1467041"></a>

## FDefaultGameMoviePlayer::OnAnyDown

Source/Runtime/MoviePlayer/Private/DefaultGameMoviePlayer.h, строка 166 · prototype

```
FReply FDefaultGameMoviePlayer::OnAnyDown()
```

[Разбор связанной реализации](symbols-1467.md#sym-1466966)

<a id="sym-1467042"></a>

## IMPLEMENT_MODULE

Source/Runtime/MoviePlayer/Private/MoviePlayer.cpp, строка 18 · prototype

```
IMPLEMENT_MODULE(FDefaultModuleImpl,MoviePlayer)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1467043"></a>

## SLoadingScreenTestWidget::SLATE_BEGIN_ARGS

Source/Runtime/MoviePlayer/Private/MoviePlayer.cpp, строка 25 · function

```
SLoadingScreenTestWidget::SLATE_BEGIN_ARGS(SLoadingScreenTestWidget)
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-1467044"></a>

## SLoadingScreenTestWidget::SLATE_END_ARGS

Source/Runtime/MoviePlayer/Private/MoviePlayer.cpp, строка 26 · function

```
SLoadingScreenTestWidget::SLATE_END_ARGS()
```

Границы Ctags · строки 26–49

```
30 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(SThrobber) .Visibility(this, &SLoadingScreenTestWidget::GetLoadIndicatorVisibility) ] +SVerticalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(STextBlock) .Text(NSLOCTEXT("MoviePlayerTestLoadingScreen", "LoadingComplete", "Loading complete!")) .Visibility(this, &SLoadingScreenTestWidget::GetMessageIndicatorVisibility) ] ]
```

<a id="sym-1467045"></a>

## SLoadingScreenTestWidget::GetLoadIndicatorVisibility

Source/Runtime/MoviePlayer/Private/MoviePlayer.cpp, строка 52 · function

```
EVisibility SLoadingScreenTestWidget::GetLoadIndicatorVisibility() const
```

AST · строки 52–55

```
54 Возвращает GetMoviePlayer()->IsLoadingFinished() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-1467046"></a>

## SLoadingScreenTestWidget::GetMessageIndicatorVisibility

Source/Runtime/MoviePlayer/Private/MoviePlayer.cpp, строка 57 · function

```
EVisibility SLoadingScreenTestWidget::GetMessageIndicatorVisibility() const
```

AST · строки 57–60

```
59 Возвращает GetMoviePlayer()->IsLoadingFinished() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-1467047"></a>

## FLoadingScreenAttributes::IsValid

Source/Runtime/MoviePlayer/Private/MoviePlayer.cpp, строка 64 · function

```
bool FLoadingScreenAttributes::IsValid() const
```

AST · строки 64–64

```
64 Возвращает WidgetLoadingScreen.IsValid() || MoviePaths.Num() > 0
```

<a id="sym-1467048"></a>

## FLoadingScreenAttributes::NewTestLoadingScreenWidget

Source/Runtime/MoviePlayer/Private/MoviePlayer.cpp, строка 66 · function

```
TSharedRef<SWidget> FLoadingScreenAttributes::NewTestLoadingScreenWidget()
```

Возвращает результат SNew с аргументами SLoadingScreenTestWidget. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–69

```
68 Возвращает SNew(SLoadingScreenTestWidget)
```

<a id="sym-1467049"></a>

## CreateMoviePlayer

Source/Runtime/MoviePlayer/Private/MoviePlayer.cpp, строка 71 · function

```
void CreateMoviePlayer()
```

AST · строки 71–85

```
74 Если (!GetMoviePlayer())
76   Если (!IsMoviePlayerEnabled() || GUsingNullRHI)
78     Возвращает FNullGameMoviePlayer::Create()
80   Иначе
82     Возвращает FDefaultGameMoviePlayer::Create()
```

<a id="sym-1467050"></a>

## DestroyMoviePlayer

Source/Runtime/MoviePlayer/Private/MoviePlayer.cpp, строка 87 · function

```
void DestroyMoviePlayer()
```

AST · строки 87–103

```
89 Объявляет — IGameMoviePlayer* MoviePlayer = GetMoviePlayer();
91 Если (MoviePlayer)
94   Если (!IsMoviePlayerEnabled() || GUsingNullRHI)
96     Возвращает FNullGameMoviePlayer::Destroy()
98   Иначе
100     Возвращает FDefaultGameMoviePlayer::Destroy()
```

<a id="sym-1467051"></a>

## GetMoviePlayer

Source/Runtime/MoviePlayer/Private/MoviePlayer.cpp, строка 106 · function

```
IGameMoviePlayer * GetMoviePlayer()
```

AST · строки 106–116

```
108 Если (!FCommandLine::IsInitialized() || !IsMoviePlayerEnabled() || GUsingNullRHI)
110   Возвращает FNullGameMoviePlayer::Get()
112 Иначе
114   Возвращает FDefaultGameMoviePlayer::Get()
```

<a id="sym-1467052"></a>

## GetMoviePlayerRef

Source/Runtime/MoviePlayer/Private/MoviePlayer.cpp, строка 118 · function

```
IGameMoviePlayer & GetMoviePlayerRef()
```

Границы Ctags · строки 118–121

```
120 Возвращает *GetMoviePlayer()
```

<a id="sym-1467053"></a>

## IsMoviePlayerEnabled

Source/Runtime/MoviePlayer/Private/MoviePlayer.cpp, строка 123 · function

```
bool IsMoviePlayerEnabled()
```

AST · строки 123–133

```
125 Объявляет — bool bEnabled = !GIsEditor && !IsRunningDedicatedServer() && !IsRunningCommandlet() && GUseThreadedRendering;
127 Ветка препроцессора — #if !UE_BUILD_SHIPPING
128   Объявляет — static bool bNoLoadingScreen = FParse::Param(FCommandLine::Get(), TEXT("NoLoadingScreen"));
129   Обновляет bEnabled операцией &= с !bNoLoadingScreen
132 Возвращает bEnabled
```

<a id="sym-1467054"></a>

## UMoviePlayerSettings::UMoviePlayerSettings

Source/Runtime/MoviePlayer/Private/MoviePlayerSettings.cpp, строка 10 · function

```
UMoviePlayerSettings::UMoviePlayerSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–13

```
11 Инициализирует — : Super(ObjectInitializer)
12 Пустое тело функции.
```

<a id="sym-1467055"></a>

## FSlateLoadingThreadTask::FSlateLoadingThreadTask

Source/Runtime/MoviePlayer/Private/MoviePlayerThreading.cpp, строка 25 · function

```
FSlateLoadingThreadTask::FSlateLoadingThreadTask(class FSlateLoadingSynchronizationMechanism & InSyncMechanism)
```

AST · строки 25–28

```
26 Инициализирует — : SyncMechanism(&InSyncMechanism)
27 Пустое тело функции.
```

<a id="sym-1467056"></a>

## FSlateLoadingThreadTask::Init

Source/Runtime/MoviePlayer/Private/MoviePlayerThreading.cpp, строка 31 · prototype

```
bool FSlateLoadingThreadTask::Init()
```

[Разбор связанной реализации](symbols-1468.md#sym-1467072)

Комментарий исходника

```
FRunnable interface
```

<a id="sym-1467057"></a>

## FSlateLoadingThreadTask::Run

Source/Runtime/MoviePlayer/Private/MoviePlayerThreading.cpp, строка 32 · prototype

```
uint32 FSlateLoadingThreadTask::Run()
```

[Разбор связанной реализации](symbols-1468.md#sym-1467073)

<a id="sym-1467058"></a>

## FSlateLoadingThreadTask::Exit

Source/Runtime/MoviePlayer/Private/MoviePlayerThreading.cpp, строка 33 · prototype

```
void FSlateLoadingThreadTask::Exit()
```

[Разбор связанной реализации](symbols-1468.md#sym-1467074)

<a id="sym-1467059"></a>

## FSlateLoadingThreadTask::Stop

Source/Runtime/MoviePlayer/Private/MoviePlayerThreading.cpp, строка 34 · prototype

```
void FSlateLoadingThreadTask::Stop()
```

[Разбор связанной реализации](symbols-1468.md#sym-1467075)

<a id="sym-1467060"></a>

## FSlateLoadingSynchronizationMechanism::FSlateLoadingSynchronizationMechanism

Source/Runtime/MoviePlayer/Private/MoviePlayerThreading.cpp, строка 42 · function

```
FSlateLoadingSynchronizationMechanism::FSlateLoadingSynchronizationMechanism(TSharedPtr<FMoviePlayerWidgetRenderer,ESPMode::ThreadSafe> InWidgetRenderer,const TSharedPtr<IMovieStreamer,ESPMode::ThreadSafe> & InMovieStreamer)
```

AST · строки 42–48

```
45 Инициализирует — : WidgetRenderer(InWidgetRenderer) , MovieStreamer(InMovieStreamer)
47 Пустое тело функции.
```

<a id="sym-1467061"></a>

## FSlateLoadingSynchronizationMechanism::~FSlateLoadingSynchronizationMechanism

Source/Runtime/MoviePlayer/Private/MoviePlayerThreading.cpp, строка 50 · function

```
FSlateLoadingSynchronizationMechanism::~FSlateLoadingSynchronizationMechanism()
```

Передаёт управление DestroySlateThread без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 50–53

```
52 Вызывает DestroySlateThread()
```

<a id="sym-1467062"></a>

## FSlateLoadingSynchronizationMechanism::Initialize

Source/Runtime/MoviePlayer/Private/MoviePlayerThreading.cpp, строка 55 · function

```
void FSlateLoadingSynchronizationMechanism::Initialize()
```

AST · строки 55–69

```
57 Вызывает check(IsInGameThread())
59 Вызывает ResetSlateDrawPassEnqueued()
60 Вызывает SetSlateMainLoopRunning()
62 Записывает в bMainLoopRunning значение true
64 Объявляет — FString ThreadName = "SlateLoadingThread";
65 Вызывает ThreadName.AppendInt(LoadingThreadInstanceCounter.Increment())
67 Записывает в SlateRunnableTask значение new FSlateLoadingThreadTask( *this )
68 Записывает в SlateLoadingThread значение FRunnableThread::Create(SlateRunnableTask, *ThreadName)
```

<a id="sym-1467063"></a>

## FSlateLoadingSynchronizationMechanism::DestroySlateThread

Source/Runtime/MoviePlayer/Private/MoviePlayerThreading.cpp, строка 71 · function

```
void FSlateLoadingSynchronizationMechanism::DestroySlateThread()
```

AST · строки 71–91

```
73 Вызывает check(IsInGameThread())
75 Если (SlateLoadingThread)
77   Вызывает IsRunningSlateMainLoop.Reset()
79   Цикл с условием — while (bMainLoopRunning)
81     Вызывает FPlatformApplicationMisc::PumpMessages(false)
83     Вызывает FPlatformProcess::Sleep(0.001f)
86   Операция — delete SlateLoadingThread
87   Операция — delete SlateRunnableTask
88   Записывает в SlateLoadingThread значение nullptr
89   Записывает в SlateRunnableTask значение nullptr
```

<a id="sym-1467064"></a>

## FSlateLoadingSynchronizationMechanism::IsSlateDrawPassEnqueued

Source/Runtime/MoviePlayer/Private/MoviePlayerThreading.cpp, строка 93 · function

```
bool FSlateLoadingSynchronizationMechanism::IsSlateDrawPassEnqueued()
```

AST · строки 93–96

```
95 Возвращает IsSlateDrawEnqueued.GetValue() != 0
```

<a id="sym-1467065"></a>

## FSlateLoadingSynchronizationMechanism::SetSlateDrawPassEnqueued

Source/Runtime/MoviePlayer/Private/MoviePlayerThreading.cpp, строка 98 · function

```
void FSlateLoadingSynchronizationMechanism::SetSlateDrawPassEnqueued()
```

Передаёт управление IsSlateDrawEnqueued.Set с аргументами 1. Сам вызов записан как отдельная инструкция.

AST · строки 98–101

```
100 Вызывает IsSlateDrawEnqueued.Set(1)
```

<a id="sym-1467066"></a>

## FSlateLoadingSynchronizationMechanism::ResetSlateDrawPassEnqueued

Source/Runtime/MoviePlayer/Private/MoviePlayerThreading.cpp, строка 103 · function

```
void FSlateLoadingSynchronizationMechanism::ResetSlateDrawPassEnqueued()
```

Передаёт управление IsSlateDrawEnqueued.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 103–106

```
105 Вызывает IsSlateDrawEnqueued.Reset()
```

<a id="sym-1467067"></a>

## FSlateLoadingSynchronizationMechanism::IsSlateMainLoopRunning

Source/Runtime/MoviePlayer/Private/MoviePlayerThreading.cpp, строка 108 · function

```
bool FSlateLoadingSynchronizationMechanism::IsSlateMainLoopRunning()
```

AST · строки 108–111

```
110 Возвращает IsRunningSlateMainLoop.GetValue() != 0
```

<a id="sym-1467068"></a>

## FSlateLoadingSynchronizationMechanism::SetSlateMainLoopRunning

Source/Runtime/MoviePlayer/Private/MoviePlayerThreading.cpp, строка 113 · function

```
void FSlateLoadingSynchronizationMechanism::SetSlateMainLoopRunning()
```

Передаёт управление IsRunningSlateMainLoop.Set с аргументами 1. Сам вызов записан как отдельная инструкция.

AST · строки 113–116

```
115 Вызывает IsRunningSlateMainLoop.Set(1)
```

<a id="sym-1467069"></a>

## FSlateLoadingSynchronizationMechanism::ResetSlateMainLoopRunning

Source/Runtime/MoviePlayer/Private/MoviePlayerThreading.cpp, строка 118 · function

```
void FSlateLoadingSynchronizationMechanism::ResetSlateMainLoopRunning()
```

Передаёт управление IsRunningSlateMainLoop.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 118–121

```
120 Вызывает IsRunningSlateMainLoop.Reset()
```

<a id="sym-1467070"></a>

## FSlateLoadingSynchronizationMechanism::SlateThreadInitFailed

Source/Runtime/MoviePlayer/Private/MoviePlayerThreading.cpp, строка 123 · function

```
void FSlateLoadingSynchronizationMechanism::SlateThreadInitFailed()
```

Выполняет присваивание bMainLoopRunning из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 123–126

```
125 Записывает в bMainLoopRunning значение false
```

<a id="sym-1467071"></a>

## FSlateLoadingSynchronizationMechanism::SlateThreadRunMainLoop

Source/Runtime/MoviePlayer/Private/MoviePlayerThreading.cpp, строка 128 · function

```
void FSlateLoadingSynchronizationMechanism::SlateThreadRunMainLoop()
```

AST с фрагментами · строки 128–188

```
130 Объявляет — double LastTime = FPlatformTime::Seconds();
132 Цикл с условием — while (IsSlateMainLoopRunning())
135   Фрагмент с неоднозначным синтаксисом — checkCode( const int32 CurrentThreadId = FPlatformTLS::GetCurrentThreadId(); const int32 PreviousThreadId = FPlatformAtomics::InterlockedCompareExchange((int32*)&GSlateLoadingThreadId, CurrentThreadId, CurrentThreadId); check(PreviousThreadId == CurrentThreadId) )
139   Операция — ;
141   Объявляет — double CurrentTime = FPlatformTime::Seconds();
142   Объявляет — double DeltaTime = CurrentTime - LastTime;
145   Объявляет — const double MaxTickRate = 1.0/60.0f;
147   Объявляет — const double TimeToWait = MaxTickRate - DeltaTime;
149   Если ( TimeToWait > 0 )
151     Вызывает FPlatformProcess::Sleep((float)TimeToWait)
152     Записывает в CurrentTime значение FPlatformTime::Seconds()
153     Записывает в DeltaTime значение CurrentTime - LastTime
156   Если (FSlateApplication::IsInitialized() && !IsSlateDrawPassEnqueued())
159     Если (MovieStreamer.IsValid())
161       Вызывает MovieStreamer->TickPreEngine()
162       Вызывает MovieStreamer->TickPostEngine()
165     Объявляет — FSlateRenderer* MainSlateRenderer = FSlateApplication::Get().GetRenderer();
166     Объявляет — FScopeLock ScopeLock(MainSlateRenderer->GetResourceCriticalSection());
168     Вызывает WidgetRenderer->DrawWindow((float)DeltaTime)
170     Вызывает SetSlateDrawPassEnqueued()
173     Если (MovieStreamer.IsValid())
175       Вызывает MovieStreamer->TickPostRender()
179   Записывает в LastTime значение CurrentTime
182 Цикл с условием — while (IsSlateDrawPassEnqueued())
184   Вызывает FPlatformProcess::Sleep(1.f / 60.f)
187 Записывает в bMainLoopRunning значение false
```

<a id="sym-1467072"></a>

## FSlateLoadingThreadTask::Init

Source/Runtime/MoviePlayer/Private/MoviePlayerThreading.cpp, строка 191 · function

```
bool FSlateLoadingThreadTask::Init()
```

AST · строки 191–204

```
195 Объявляет — const int32 PreviousValue = FPlatformAtomics::InterlockedCompareExchange((int32*)&GSlateLoadingThreadId, FPlatformTLS::GetCurrentThreadId(), 0);
197 Объявляет — bool bSuccess = PreviousValue == 0;
198 Вызывает ensureMsgf(bSuccess, TEXT("Only one system can use the SlateThread at the same time. GetMoviePlayer is not compatible with PreLoadScreen."))
199 Если (!bSuccess)
201   Вызывает SyncMechanism->SlateThreadInitFailed()
203 Возвращает bSuccess
```

<a id="sym-1467073"></a>

## FSlateLoadingThreadTask::Run

Source/Runtime/MoviePlayer/Private/MoviePlayerThreading.cpp, строка 206 · function

```
uint32 FSlateLoadingThreadTask::Run()
```

AST · строки 206–214

```
208 Объявляет — FTaskTagScope Scope(ETaskTag::ESlateThread);
209 Вызывает check( GSlateLoadingThreadId == FPlatformTLS::GetCurrentThreadId() )
211 Вызывает SyncMechanism->SlateThreadRunMainLoop()
213 Возвращает 0
```

<a id="sym-1467074"></a>

## FSlateLoadingThreadTask::Exit

Source/Runtime/MoviePlayer/Private/MoviePlayerThreading.cpp, строка 216 · function

```
void FSlateLoadingThreadTask::Exit()
```

AST · строки 216–222

```
219 Объявляет — const int32 CurrentThreadId = FPlatformTLS::GetCurrentThreadId();
220 Объявляет — const int32 PreviousThreadId = FPlatformAtomics::InterlockedCompareExchange((int32*)&GSlateLoadingThreadId, 0, CurrentThreadId);
221 Вызывает check(PreviousThreadId == CurrentThreadId)
```

<a id="sym-1467075"></a>

## FSlateLoadingThreadTask::Stop

Source/Runtime/MoviePlayer/Private/MoviePlayerThreading.cpp, строка 224 · function

```
void FSlateLoadingThreadTask::Stop()
```

AST · строки 224–228

```
226 Вызывает SyncMechanism->ResetSlateDrawPassEnqueued()
227 Вызывает SyncMechanism->ResetSlateMainLoopRunning()
```

<a id="sym-1467076"></a>

## FSlateLoadingSynchronizationMechanism::FSlateLoadingSynchronizationMechanism

Source/Runtime/MoviePlayer/Private/MoviePlayerThreading.h, строка 19 · prototype

```
FSlateLoadingSynchronizationMechanism::FSlateLoadingSynchronizationMechanism(TSharedPtr<FMoviePlayerWidgetRenderer,ESPMode::ThreadSafe> InWidgetRenderer,const TSharedPtr<IMovieStreamer,ESPMode::ThreadSafe> & InMovieStreamer)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467060)

<a id="sym-1467077"></a>

## FSlateLoadingSynchronizationMechanism::~FSlateLoadingSynchronizationMechanism

Source/Runtime/MoviePlayer/Private/MoviePlayerThreading.h, строка 22 · prototype

```
FSlateLoadingSynchronizationMechanism::~FSlateLoadingSynchronizationMechanism()
```

[Разбор связанной реализации](symbols-1468.md#sym-1467061)

<a id="sym-1467078"></a>

## FSlateLoadingSynchronizationMechanism::Initialize

Source/Runtime/MoviePlayer/Private/MoviePlayerThreading.h, строка 25 · prototype

```
void FSlateLoadingSynchronizationMechanism::Initialize()
```

[Разбор связанной реализации](symbols-1468.md#sym-1467062)

Комментарий исходника

```
Sets up the locks in their proper initial state for running
```

<a id="sym-1467079"></a>

## FSlateLoadingSynchronizationMechanism::DestroySlateThread

Source/Runtime/MoviePlayer/Private/MoviePlayerThreading.h, строка 28 · prototype

```
void FSlateLoadingSynchronizationMechanism::DestroySlateThread()
```

[Разбор связанной реализации](symbols-1468.md#sym-1467063)

Комментарий исходника

```
Cleans up the slate thread
```

<a id="sym-1467080"></a>

## FSlateLoadingSynchronizationMechanism::IsSlateDrawPassEnqueued

Source/Runtime/MoviePlayer/Private/MoviePlayerThreading.h, строка 31 · prototype

```
bool FSlateLoadingSynchronizationMechanism::IsSlateDrawPassEnqueued()
```

[Разбор связанной реализации](symbols-1468.md#sym-1467064)

Комментарий исходника

```
Handles the strict alternation of the slate drawing passes
```

<a id="sym-1467081"></a>

## FSlateLoadingSynchronizationMechanism::SetSlateDrawPassEnqueued

Source/Runtime/MoviePlayer/Private/MoviePlayerThreading.h, строка 32 · prototype

```
void FSlateLoadingSynchronizationMechanism::SetSlateDrawPassEnqueued()
```

[Разбор связанной реализации](symbols-1468.md#sym-1467065)

<a id="sym-1467082"></a>

## FSlateLoadingSynchronizationMechanism::ResetSlateDrawPassEnqueued

Source/Runtime/MoviePlayer/Private/MoviePlayerThreading.h, строка 33 · prototype

```
void FSlateLoadingSynchronizationMechanism::ResetSlateDrawPassEnqueued()
```

[Разбор связанной реализации](symbols-1468.md#sym-1467066)

<a id="sym-1467083"></a>

## FSlateLoadingSynchronizationMechanism::IsSlateMainLoopRunning

Source/Runtime/MoviePlayer/Private/MoviePlayerThreading.h, строка 36 · prototype

```
bool FSlateLoadingSynchronizationMechanism::IsSlateMainLoopRunning()
```

[Разбор связанной реализации](symbols-1468.md#sym-1467067)

Комментарий исходника

```
Handles the counter to determine if the slate thread should keep running
```

<a id="sym-1467084"></a>

## FSlateLoadingSynchronizationMechanism::SetSlateMainLoopRunning

Source/Runtime/MoviePlayer/Private/MoviePlayerThreading.h, строка 37 · prototype

```
void FSlateLoadingSynchronizationMechanism::SetSlateMainLoopRunning()
```

[Разбор связанной реализации](symbols-1468.md#sym-1467068)

<a id="sym-1467085"></a>

## FSlateLoadingSynchronizationMechanism::ResetSlateMainLoopRunning

Source/Runtime/MoviePlayer/Private/MoviePlayerThreading.h, строка 38 · prototype

```
void FSlateLoadingSynchronizationMechanism::ResetSlateMainLoopRunning()
```

[Разбор связанной реализации](symbols-1468.md#sym-1467069)

<a id="sym-1467086"></a>

## FSlateLoadingSynchronizationMechanism::SlateThreadRunMainLoop

Source/Runtime/MoviePlayer/Private/MoviePlayerThreading.h, строка 41 · prototype

```
void FSlateLoadingSynchronizationMechanism::SlateThreadRunMainLoop()
```

[Разбор связанной реализации](symbols-1468.md#sym-1467071)

Комментарий исходника

```
The main loop to be run from the Slate thread
```

<a id="sym-1467087"></a>

## FSlateLoadingSynchronizationMechanism::SlateThreadInitFailed

Source/Runtime/MoviePlayer/Private/MoviePlayerThreading.h, строка 43 · prototype

```
void FSlateLoadingSynchronizationMechanism::SlateThreadInitFailed()
```

[Разбор связанной реализации](symbols-1468.md#sym-1467070)

Комментарий исходника

```
The main loop could not be initialized
```

<a id="sym-1467088"></a>

## FNullGameMoviePlayer::Create

Source/Runtime/MoviePlayer/Private/NullMoviePlayer.h, строка 13 · function

```
void FNullGameMoviePlayer::Create()
```

AST · строки 13–19

```
15 Вызывает check(IsInGameThread() && !IsInSlateThread())
16 Вызывает check(!MoviePlayer.IsValid())
18 Записывает в MoviePlayer значение MakeShareable(new FNullGameMoviePlayer)
```

<a id="sym-1467089"></a>

## FNullGameMoviePlayer::Destroy

Source/Runtime/MoviePlayer/Private/NullMoviePlayer.h, строка 21 · function

```
void FNullGameMoviePlayer::Destroy()
```

AST · строки 21–26

```
23 Вызывает check(IsInGameThread() && !IsInSlateThread())
25 Вызывает MoviePlayer.Reset()
```

<a id="sym-1467090"></a>

## FNullGameMoviePlayer::Get

Source/Runtime/MoviePlayer/Private/NullMoviePlayer.h, строка 28 · function

```
FNullGameMoviePlayer * FNullGameMoviePlayer::Get()
```

Возвращает результат MoviePlayer.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает MoviePlayer.Get()
```

<a id="sym-1467091"></a>

## FNullGameMoviePlayer::RegisterMovieStreamer

Source/Runtime/MoviePlayer/Private/NullMoviePlayer.h, строка 34 · function

```
void FNullGameMoviePlayer::RegisterMovieStreamer(TSharedPtr<class IMovieStreamer,ESPMode::ThreadSafe> InMovieStreamer)
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-1467092"></a>

## FNullGameMoviePlayer::Initialize

Source/Runtime/MoviePlayer/Private/NullMoviePlayer.h, строка 35 · function

```
void FNullGameMoviePlayer::Initialize(class FSlateRenderer & InSlateRenderer,TSharedPtr<SWindow> RenderTarget=nullptr)
```

AST · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-1467093"></a>

## FNullGameMoviePlayer::Shutdown

Source/Runtime/MoviePlayer/Private/NullMoviePlayer.h, строка 36 · function

```
void FNullGameMoviePlayer::Shutdown()
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-1467094"></a>

## FNullGameMoviePlayer::PassLoadingScreenWindowBackToGame

Source/Runtime/MoviePlayer/Private/NullMoviePlayer.h, строка 37 · function

```
void FNullGameMoviePlayer::PassLoadingScreenWindowBackToGame() const
```

AST · строки 37–37

```
37 Пустое тело функции.
```

<a id="sym-1467095"></a>

## FNullGameMoviePlayer::SetupLoadingScreen

Source/Runtime/MoviePlayer/Private/NullMoviePlayer.h, строка 38 · function

```
void FNullGameMoviePlayer::SetupLoadingScreen(const FLoadingScreenAttributes & InLoadingScreenAttributes)
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-1467096"></a>

## FNullGameMoviePlayer::HasEarlyStartupMovie

Source/Runtime/MoviePlayer/Private/NullMoviePlayer.h, строка 39 · function

```
bool FNullGameMoviePlayer::HasEarlyStartupMovie() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 39–39

```
39 Возвращает false
```

<a id="sym-1467097"></a>

## FNullGameMoviePlayer::IsInitialized

Source/Runtime/MoviePlayer/Private/NullMoviePlayer.h, строка 40 · function

```
bool FNullGameMoviePlayer::IsInitialized() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 40–40

```
40 Возвращает false
```

<a id="sym-1467098"></a>

## FNullGameMoviePlayer::PlayEarlyStartupMovies

Source/Runtime/MoviePlayer/Private/NullMoviePlayer.h, строка 41 · function

```
bool FNullGameMoviePlayer::PlayEarlyStartupMovies()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 41–41

```
41 Возвращает false
```

<a id="sym-1467099"></a>

## FNullGameMoviePlayer::PlayMovie

Source/Runtime/MoviePlayer/Private/NullMoviePlayer.h, строка 42 · function

```
bool FNullGameMoviePlayer::PlayMovie()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 42–42

```
42 Возвращает false
```

<a id="sym-1467100"></a>

## FNullGameMoviePlayer::StopMovie

Source/Runtime/MoviePlayer/Private/NullMoviePlayer.h, строка 43 · function

```
void FNullGameMoviePlayer::StopMovie()
```

AST · строки 43–43

```
43 Пустое тело функции.
```

<a id="sym-1467101"></a>

## FNullGameMoviePlayer::WaitForMovieToFinish

Source/Runtime/MoviePlayer/Private/NullMoviePlayer.h, строка 44 · function

```
void FNullGameMoviePlayer::WaitForMovieToFinish(bool bAllowEngineTick=false)
```

AST · строки 44–44

```
44 Пустое тело функции.
```

<a id="sym-1467102"></a>

## FNullGameMoviePlayer::IsLoadingFinished

Source/Runtime/MoviePlayer/Private/NullMoviePlayer.h, строка 45 · function

```
bool FNullGameMoviePlayer::IsLoadingFinished() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 45–45

```
45 Возвращает true
```

<a id="sym-1467103"></a>

## FNullGameMoviePlayer::IsMovieCurrentlyPlaying

Source/Runtime/MoviePlayer/Private/NullMoviePlayer.h, строка 46 · function

```
bool FNullGameMoviePlayer::IsMovieCurrentlyPlaying() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 46–46

```
46 Возвращает false
```

<a id="sym-1467104"></a>

## FNullGameMoviePlayer::LoadingScreenIsPrepared

Source/Runtime/MoviePlayer/Private/NullMoviePlayer.h, строка 47 · function

```
bool FNullGameMoviePlayer::LoadingScreenIsPrepared() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 47–47

```
47 Возвращает false
```

<a id="sym-1467105"></a>

## FNullGameMoviePlayer::SetupLoadingScreenFromIni

Source/Runtime/MoviePlayer/Private/NullMoviePlayer.h, строка 48 · function

```
void FNullGameMoviePlayer::SetupLoadingScreenFromIni()
```

AST · строки 48–48

```
48 Пустое тело функции.
```

<a id="sym-1467106"></a>

## FNullGameMoviePlayer::OnPrepareLoadingScreen

Source/Runtime/MoviePlayer/Private/NullMoviePlayer.h, строка 49 · function

```
FOnPrepareLoadingScreen & FNullGameMoviePlayer::OnPrepareLoadingScreen()
```

Границы Ctags · строки 49–49

```
49 Возвращает OnPrepareLoadingScreenDelegate
```

<a id="sym-1467107"></a>

## FNullGameMoviePlayer::OnMoviePlaybackStarted

Source/Runtime/MoviePlayer/Private/NullMoviePlayer.h, строка 50 · function

```
FOnMoviePlaybackStarted & FNullGameMoviePlayer::OnMoviePlaybackStarted()
```

Границы Ctags · строки 50–50

```
50 Возвращает OnMoviePlaybackStartedDelegate
```

<a id="sym-1467108"></a>

## FNullGameMoviePlayer::OnMoviePlaybackTick

Source/Runtime/MoviePlayer/Private/NullMoviePlayer.h, строка 51 · function

```
FOnMoviePlaybackTick & FNullGameMoviePlayer::OnMoviePlaybackTick()
```

Границы Ctags · строки 51–51

```
51 Возвращает OnMoviePlaybackTickDelegate
```

<a id="sym-1467109"></a>

## FNullGameMoviePlayer::OnMoviePlaybackFinished

Source/Runtime/MoviePlayer/Private/NullMoviePlayer.h, строка 52 · function

```
FOnMoviePlaybackFinished & FNullGameMoviePlayer::OnMoviePlaybackFinished()
```

Границы Ctags · строки 52–52

```
52 Возвращает OnMoviePlaybackFinishedDelegate
```

<a id="sym-1467110"></a>

## FNullGameMoviePlayer::OnMovieClipFinished

Source/Runtime/MoviePlayer/Private/NullMoviePlayer.h, строка 53 · function

```
FOnMovieClipFinished & FNullGameMoviePlayer::OnMovieClipFinished()
```

Границы Ctags · строки 53–53

```
53 Возвращает OnMovieClipFinishedDelegate
```

<a id="sym-1467111"></a>

## FNullGameMoviePlayer::SetSlateOverlayWidget

Source/Runtime/MoviePlayer/Private/NullMoviePlayer.h, строка 54 · function

```
void FNullGameMoviePlayer::SetSlateOverlayWidget(TSharedPtr<SWidget> NewOverlayWidget)
```

AST · строки 54–54

```
54 Пустое тело функции.
```

<a id="sym-1467112"></a>

## FNullGameMoviePlayer::WillAutoCompleteWhenLoadFinishes

Source/Runtime/MoviePlayer/Private/NullMoviePlayer.h, строка 55 · function

```
bool FNullGameMoviePlayer::WillAutoCompleteWhenLoadFinishes()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 55–55

```
55 Возвращает false
```

<a id="sym-1467113"></a>

## FNullGameMoviePlayer::GetMovieName

Source/Runtime/MoviePlayer/Private/NullMoviePlayer.h, строка 56 · function

```
FString FNullGameMoviePlayer::GetMovieName()
```

Возвращает результат TEXT с аргументами "". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–56

```
56 Возвращает TEXT("")
```

<a id="sym-1467114"></a>

## FNullGameMoviePlayer::IsLastMovieInPlaylist

Source/Runtime/MoviePlayer/Private/NullMoviePlayer.h, строка 57 · function

```
bool FNullGameMoviePlayer::IsLastMovieInPlaylist()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 57–57

```
57 Возвращает false
```

<a id="sym-1467115"></a>

## FNullGameMoviePlayer::FNullGameMoviePlayer

Source/Runtime/MoviePlayer/Private/NullMoviePlayer.h, строка 61 · function

```
FNullGameMoviePlayer::FNullGameMoviePlayer()
```

AST · строки 61–61

```
61 Пустое тело функции.
```

<a id="sym-1467116"></a>

## FMovieViewport::FMovieViewport

Source/Runtime/MoviePlayer/Public/MoviePlayer.h, строка 33 · function

```
FMovieViewport::FMovieViewport()
```

AST · строки 33–33

```
33 Инициализирует — : DefaultSize(ForceInitToZero)
33 Пустое тело функции.
```

<a id="sym-1467117"></a>

## FMovieViewport::~FMovieViewport

Source/Runtime/MoviePlayer/Public/MoviePlayer.h, строка 34 · prototype

```
FMovieViewport::~FMovieViewport()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1467118"></a>

## FMovieViewport::GetSize

Source/Runtime/MoviePlayer/Public/MoviePlayer.h, строка 37 · function

```
FIntPoint FMovieViewport::GetSize() const
```

AST · строки 37–41

```
39 Объявляет — TSharedPtr<FSlateTexture2DRHIRef, ESPMode::ThreadSafe> SlateTextureSharedPtr = SlateTexture.Pin();
40 Возвращает SlateTextureSharedPtr.IsValid() ? FIntPoint(SlateTextureSharedPtr->GetWidth(), SlateTextureSharedPtr->GetHeight()) : DefaultSize
```

<a id="sym-1467119"></a>

## FMovieViewport::GetViewportRenderTargetTexture

Source/Runtime/MoviePlayer/Public/MoviePlayer.h, строка 43 · function

```
class:FSlateShaderResource * FMovieViewport::GetViewportRenderTargetTexture() const
```

AST · строки 43–46

```
45 Возвращает SlateTexture.IsValid() ? SlateTexture.Pin().Get() : NULL
```

<a id="sym-1467120"></a>

## FMovieViewport::RequiresVsync

Source/Runtime/MoviePlayer/Public/MoviePlayer.h, строка 48 · function

```
bool FMovieViewport::RequiresVsync() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 48–51

```
50 Возвращает false
```

<a id="sym-1467121"></a>

## FMovieViewport::SetTexture

Source/Runtime/MoviePlayer/Public/MoviePlayer.h, строка 53 · function

```
void FMovieViewport::SetTexture(TWeakPtr<FSlateTexture2DRHIRef,ESPMode::ThreadSafe> InTexture)
```

Выполняет присваивание SlateTexture из InTexture. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 53–56

```
55 Записывает в SlateTexture значение InTexture
```

<a id="sym-1467122"></a>

## FMovieViewport::SetDefaultSize

Source/Runtime/MoviePlayer/Public/MoviePlayer.h, строка 59 · function

```
void FMovieViewport::SetDefaultSize(FIntPoint InSize)
```

Выполняет присваивание DefaultSize из InSize. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 59–62

```
61 Записывает в DefaultSize значение InSize
```

<a id="sym-1467123"></a>

## IMovieStreamer::Init

Source/Runtime/MoviePlayer/Public/MoviePlayer.h, строка 81 · prototype

```
bool IMovieStreamer::Init(const TArray<FString> & MoviePaths,TEnumAsByte<EMoviePlaybackType> inPlaybackType)
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1467124"></a>

## IMovieStreamer::PreviousViewportInterface

Source/Runtime/MoviePlayer/Public/MoviePlayer.h, строка 84 · function

```
void IMovieStreamer::PreviousViewportInterface(const TSharedPtr<ISlateViewport> & PreviousViewportInterface)
```

Границы Ctags · строки 84–84

```
84 Пустое тело функции.
```

<a id="sym-1467125"></a>

## IMovieStreamer::ForceCompletion

Source/Runtime/MoviePlayer/Public/MoviePlayer.h, строка 87 · prototype

```
void IMovieStreamer::ForceCompletion()
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1467126"></a>

## IMovieStreamer::Tick

Source/Runtime/MoviePlayer/Public/MoviePlayer.h, строка 90 · prototype

```
bool IMovieStreamer::Tick(FRHICommandListBase & RHICmdList,float DeltaTime)
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1467127"></a>

## IMovieStreamer::GetViewportInterface

Source/Runtime/MoviePlayer/Public/MoviePlayer.h, строка 93 · prototype

```
TSharedPtr<class ISlateViewport> IMovieStreamer::GetViewportInterface()
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1467128"></a>

## IMovieStreamer::GetAspectRatio

Source/Runtime/MoviePlayer/Public/MoviePlayer.h, строка 96 · prototype

```
float IMovieStreamer::GetAspectRatio() const
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1467129"></a>

## IMovieStreamer::GetMovieName

Source/Runtime/MoviePlayer/Public/MoviePlayer.h, строка 99 · prototype

```
FString IMovieStreamer::GetMovieName()
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1467130"></a>

## IMovieStreamer::IsLastMovieInPlaylist

Source/Runtime/MoviePlayer/Public/MoviePlayer.h, строка 102 · prototype

```
bool IMovieStreamer::IsLastMovieInPlaylist()
```

Явное объявление · строки 102–102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1467131"></a>

## IMovieStreamer::Cleanup

Source/Runtime/MoviePlayer/Public/MoviePlayer.h, строка 105 · prototype

```
void IMovieStreamer::Cleanup()
```

Явное объявление · строки 105–105

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1467132"></a>

## IMovieStreamer::GetTexture

Source/Runtime/MoviePlayer/Public/MoviePlayer.h, строка 107 · function

```
FTextureRHIRef IMovieStreamer::GetTexture()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 107–107

```
107 Возвращает nullptr
```

<a id="sym-1467133"></a>

## IMovieStreamer::~IMovieStreamer

Source/Runtime/MoviePlayer/Public/MoviePlayer.h, строка 109 · prototype

```
IMovieStreamer::~IMovieStreamer()
```

Явное объявление · строки 109–109

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1467134"></a>

## IMovieStreamer::DECLARE_EVENT_OneParam

Source/Runtime/MoviePlayer/Public/MoviePlayer.h, строка 111 · prototype

```
IMovieStreamer::DECLARE_EVENT_OneParam(IMovieStreamer,FOnCurrentMovieClipFinished,const FString &)
```

Явное объявление · строки 111–111

```
Объявляет событие. Аргументы объявления — (IMovieStreamer,FOnCurrentMovieClipFinished,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1467135"></a>

## IMovieStreamer::BroadcastCurrentMovieClipFinished

Source/Runtime/MoviePlayer/Public/MoviePlayer.h, строка 114 · function

```
void IMovieStreamer::BroadcastCurrentMovieClipFinished(const FString & MovieClipThatFinished)
```

AST · строки 114–114

```
114 Вызывает OnCurrentMovieClipFinished().Broadcast(MovieClipThatFinished)
```

<a id="sym-1467136"></a>

## IMovieStreamer::Suspend

Source/Runtime/MoviePlayer/Public/MoviePlayer.h, строка 117 · function

```
void IMovieStreamer::Suspend()
```

Границы Ctags · строки 117–117

```
117 Пустое тело функции.
```

<a id="sym-1467137"></a>

## IMovieStreamer::Resume

Source/Runtime/MoviePlayer/Public/MoviePlayer.h, строка 118 · function

```
void IMovieStreamer::Resume()
```

Границы Ctags · строки 118–118

```
118 Пустое тело функции.
```

<a id="sym-1467138"></a>

## IMovieStreamer::TickPreEngine

Source/Runtime/MoviePlayer/Public/MoviePlayer.h, строка 122 · function

```
void IMovieStreamer::TickPreEngine()
```

Границы Ctags · строки 122–122

```
122 Пустое тело функции.
```

<a id="sym-1467139"></a>

## IMovieStreamer::TickPostEngine

Source/Runtime/MoviePlayer/Public/MoviePlayer.h, строка 124 · function

```
void IMovieStreamer::TickPostEngine()
```

Границы Ctags · строки 124–124

```
124 Пустое тело функции.
```

<a id="sym-1467140"></a>

## IMovieStreamer::TickPostRender

Source/Runtime/MoviePlayer/Public/MoviePlayer.h, строка 126 · function

```
void IMovieStreamer::TickPostRender()
```

Границы Ctags · строки 126–126

```
126 Пустое тело функции.
```

<a id="sym-1467141"></a>

## FLoadingScreenAttributes::FLoadingScreenAttributes

Source/Runtime/MoviePlayer/Public/MoviePlayer.h, строка 134 · function

```
FLoadingScreenAttributes::FLoadingScreenAttributes()
```

AST · строки 134–141

```
135 Инициализирует — : MinimumLoadingScreenDisplayTime(-1.0f) , bAutoCompleteWhenLoadingCompletes(true) , bMoviesAreSkippable(true) , bWaitForManualStop(false) , bAllowInEarlyStartup(false) , bAllowEngineTick(false) , PlaybackType(EMoviePlaybackType::MT_Normal)
141 Пустое тело функции.
```

<a id="sym-1467142"></a>

## FLoadingScreenAttributes::IsValid

Source/Runtime/MoviePlayer/Public/MoviePlayer.h, строка 171 · prototype

```
bool FLoadingScreenAttributes::IsValid() const
```

[Разбор связанной реализации](symbols-1468.md#sym-1467047)

Комментарий исходника

```
True if there is either a standalone widget or any movie paths or both.
```

<a id="sym-1467143"></a>

## FLoadingScreenAttributes::NewTestLoadingScreenWidget

Source/Runtime/MoviePlayer/Public/MoviePlayer.h, строка 174 · prototype

```
TSharedRef<class SWidget> FLoadingScreenAttributes::NewTestLoadingScreenWidget()
```

[Разбор связанной реализации](symbols-1468.md#sym-1467048)

Комментарий исходника

```
Creates a simple test loading screen widget.
```

<a id="sym-1467144"></a>

## IGameMoviePlayer::RegisterMovieStreamer

Source/Runtime/MoviePlayer/Public/MoviePlayer.h, строка 183 · prototype

```
void IGameMoviePlayer::RegisterMovieStreamer(TSharedPtr<IMovieStreamer,ESPMode::ThreadSafe> InMovieStreamer)
```

Явное объявление · строки 183–183

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1467145"></a>

## IGameMoviePlayer::Initialize

Source/Runtime/MoviePlayer/Public/MoviePlayer.h, строка 186 · prototype

```
void IGameMoviePlayer::Initialize(class FSlateRenderer & InSlateRenderer,TSharedPtr<SWindow> RenderTarget=nullptr)
```

Явное объявление · строки 186–186

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1467146"></a>

## IGameMoviePlayer::Shutdown

Source/Runtime/MoviePlayer/Public/MoviePlayer.h, строка 189 · prototype

```
void IGameMoviePlayer::Shutdown()
```

Явное объявление · строки 189–189

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1467147"></a>

## IGameMoviePlayer::PassLoadingScreenWindowBackToGame

Source/Runtime/MoviePlayer/Public/MoviePlayer.h, строка 192 · prototype

```
void IGameMoviePlayer::PassLoadingScreenWindowBackToGame() const
```

Явное объявление · строки 192–192

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1467148"></a>

## IGameMoviePlayer::SetupLoadingScreen

Source/Runtime/MoviePlayer/Public/MoviePlayer.h, строка 195 · prototype

```
void IGameMoviePlayer::SetupLoadingScreen(const FLoadingScreenAttributes & InLoadingScreenAttributes)
```

Явное объявление · строки 195–195

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1467149"></a>

## IGameMoviePlayer::DECLARE_EVENT

Source/Runtime/MoviePlayer/Public/MoviePlayer.h, строка 198 · prototype

```
IGameMoviePlayer::DECLARE_EVENT(IGameMoviePlayer,FOnPrepareLoadingScreen)
```

Явное объявление · строки 198–198

```
Объявляет событие. Аргументы объявления — (IGameMoviePlayer,FOnPrepareLoadingScreen). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-1467150"></a>

## IGameMoviePlayer::HasEarlyStartupMovie

Source/Runtime/MoviePlayer/Public/MoviePlayer.h, строка 204 · prototype

```
bool IGameMoviePlayer::HasEarlyStartupMovie() const
```

Явное объявление · строки 204–204

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1467151"></a>

## IGameMoviePlayer::PlayEarlyStartupMovies

Source/Runtime/MoviePlayer/Public/MoviePlayer.h, строка 211 · prototype

```
bool IGameMoviePlayer::PlayEarlyStartupMovies()
```

Явное объявление · строки 211–211

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1467152"></a>

## IGameMoviePlayer::IsInitialized

Source/Runtime/MoviePlayer/Public/MoviePlayer.h, строка 216 · prototype

```
bool IGameMoviePlayer::IsInitialized() const
```

Явное объявление · строки 216–216

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1467153"></a>

## IGameMoviePlayer::PlayMovie

Source/Runtime/MoviePlayer/Public/MoviePlayer.h, строка 222 · prototype

```
bool IGameMoviePlayer::PlayMovie()
```

Явное объявление · строки 222–222

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1467154"></a>

## IGameMoviePlayer::StopMovie

Source/Runtime/MoviePlayer/Public/MoviePlayer.h, строка 227 · prototype

```
void IGameMoviePlayer::StopMovie()
```

Явное объявление · строки 227–227

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1467155"></a>

## IGameMoviePlayer::WaitForMovieToFinish

Source/Runtime/MoviePlayer/Public/MoviePlayer.h, строка 230 · prototype

```
void IGameMoviePlayer::WaitForMovieToFinish(bool bAllowEngineTick=false)
```

Явное объявление · строки 230–230

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1467156"></a>

## IGameMoviePlayer::IsLoadingFinished

Source/Runtime/MoviePlayer/Public/MoviePlayer.h, строка 233 · prototype

```
bool IGameMoviePlayer::IsLoadingFinished() const
```

Явное объявление · строки 233–233

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1467157"></a>

## IGameMoviePlayer::IsMovieCurrentlyPlaying

Source/Runtime/MoviePlayer/Public/MoviePlayer.h, строка 236 · prototype

```
bool IGameMoviePlayer::IsMovieCurrentlyPlaying() const
```

Явное объявление · строки 236–236

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1467158"></a>

## IGameMoviePlayer::LoadingScreenIsPrepared

Source/Runtime/MoviePlayer/Public/MoviePlayer.h, строка 239 · prototype

```
bool IGameMoviePlayer::LoadingScreenIsPrepared() const
```

Явное объявление · строки 239–239

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1467159"></a>

## IGameMoviePlayer::SetupLoadingScreenFromIni

Source/Runtime/MoviePlayer/Public/MoviePlayer.h, строка 242 · prototype

```
void IGameMoviePlayer::SetupLoadingScreenFromIni()
```

Явное объявление · строки 242–242

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1467160"></a>

## IGameMoviePlayer::GetMovieName

Source/Runtime/MoviePlayer/Public/MoviePlayer.h, строка 245 · prototype

```
FString IGameMoviePlayer::GetMovieName()
```

Явное объявление · строки 245–245

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1467161"></a>

## IGameMoviePlayer::IsLastMovieInPlaylist

Source/Runtime/MoviePlayer/Public/MoviePlayer.h, строка 248 · prototype

```
bool IGameMoviePlayer::IsLastMovieInPlaylist()
```

Явное объявление · строки 248–248

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1467162"></a>

## IGameMoviePlayer::DECLARE_EVENT

Source/Runtime/MoviePlayer/Public/MoviePlayer.h, строка 251 · prototype

```
IGameMoviePlayer::DECLARE_EVENT(IGameMoviePlayer,FOnMoviePlaybackStarted)
```

Явное объявление · строки 251–251

```
Объявляет событие. Аргументы объявления — (IGameMoviePlayer,FOnMoviePlaybackStarted). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-1467163"></a>

## IGameMoviePlayer::DECLARE_EVENT_OneParam

Source/Runtime/MoviePlayer/Public/MoviePlayer.h, строка 255 · prototype

```
IGameMoviePlayer::DECLARE_EVENT_OneParam(IGameMoviePlayer,FOnMoviePlaybackTick,float DeltaTime)
```

Явное объявление · строки 255–255

```
Объявляет событие. Аргументы объявления — (IGameMoviePlayer,FOnMoviePlaybackTick,float DeltaTime). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1467164"></a>

## IGameMoviePlayer::DECLARE_EVENT

Source/Runtime/MoviePlayer/Public/MoviePlayer.h, строка 258 · prototype

```
IGameMoviePlayer::DECLARE_EVENT(IGameMoviePlayer,FOnMoviePlaybackFinished)
```

Явное объявление · строки 258–258

```
Объявляет событие. Аргументы объявления — (IGameMoviePlayer,FOnMoviePlaybackFinished). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-1467165"></a>

## IGameMoviePlayer::DECLARE_EVENT_OneParam

Source/Runtime/MoviePlayer/Public/MoviePlayer.h, строка 261 · prototype

```
IGameMoviePlayer::DECLARE_EVENT_OneParam(IGameMoviePlayer,FOnMovieClipFinished,const FString &)
```

Явное объявление · строки 261–261

```
Объявляет событие. Аргументы объявления — (IGameMoviePlayer,FOnMovieClipFinished,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1467166"></a>

## IGameMoviePlayer::SetSlateOverlayWidget

Source/Runtime/MoviePlayer/Public/MoviePlayer.h, строка 265 · prototype

```
void IGameMoviePlayer::SetSlateOverlayWidget(TSharedPtr<SWidget> NewOverlayWidget)
```

Явное объявление · строки 265–265

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1467167"></a>

## IGameMoviePlayer::SetViewportDPIScale

Source/Runtime/MoviePlayer/Public/MoviePlayer.h, строка 267 · function

```
void IGameMoviePlayer::SetViewportDPIScale(float InViewportDPIScale)
```

AST · строки 267–267

```
267 Пустое тело функции.
```

<a id="sym-1467168"></a>

## IGameMoviePlayer::BroadcastMoviePlaybackFinished

Source/Runtime/MoviePlayer/Public/MoviePlayer.h, строка 269 · function

```
void IGameMoviePlayer::BroadcastMoviePlaybackFinished()
```

AST · строки 269–269

```
269 Вызывает OnMoviePlaybackFinished().Broadcast()
```

<a id="sym-1467169"></a>

## IGameMoviePlayer::BroadcastMovieClipFinished

Source/Runtime/MoviePlayer/Public/MoviePlayer.h, строка 270 · function

```
void IGameMoviePlayer::BroadcastMovieClipFinished(const FString & MovieClipThatFinished)
```

AST · строки 270–270

```
270 Вызывает OnMovieClipFinished().Broadcast(MovieClipThatFinished)
```

<a id="sym-1467170"></a>

## IGameMoviePlayer::WillAutoCompleteWhenLoadFinishes

Source/Runtime/MoviePlayer/Public/MoviePlayer.h, строка 273 · prototype

```
bool IGameMoviePlayer::WillAutoCompleteWhenLoadFinishes()
```

Явное объявление · строки 273–273

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1467171"></a>

## IGameMoviePlayer::~IGameMoviePlayer

Source/Runtime/MoviePlayer/Public/MoviePlayer.h, строка 275 · prototype

```
IGameMoviePlayer::~IGameMoviePlayer()
```

Явное объявление · строки 275–275

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1467172"></a>

## IGameMoviePlayer::IsStartupMoviePlaying

Source/Runtime/MoviePlayer/Public/MoviePlayer.h, строка 278 · function

```
bool IGameMoviePlayer::IsStartupMoviePlaying() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 278–278

```
278 Возвращает false
```

<a id="sym-1467173"></a>

## IGameMoviePlayer::ForceCompletion

Source/Runtime/MoviePlayer/Public/MoviePlayer.h, строка 279 · function

```
void IGameMoviePlayer::ForceCompletion()
```

Границы Ctags · строки 279–279

```
279 Пустое тело функции.
```

<a id="sym-1467174"></a>

## IGameMoviePlayer::Suspend

Source/Runtime/MoviePlayer/Public/MoviePlayer.h, строка 280 · function

```
void IGameMoviePlayer::Suspend()
```

Границы Ctags · строки 280–280

```
280 Пустое тело функции.
```

<a id="sym-1467175"></a>

## IGameMoviePlayer::Resume

Source/Runtime/MoviePlayer/Public/MoviePlayer.h, строка 281 · function

```
void IGameMoviePlayer::Resume()
```

Границы Ctags · строки 281–281

```
281 Пустое тело функции.
```

<a id="sym-1467176"></a>

## IGameMoviePlayer::SetIsPlayOnBlockingEnabled

Source/Runtime/MoviePlayer/Public/MoviePlayer.h, строка 284 · function

```
void IGameMoviePlayer::SetIsPlayOnBlockingEnabled(bool bIsEnabled)
```

AST · строки 284–284

```
284 Пустое тело функции.
```

<a id="sym-1467177"></a>

## CreateMoviePlayer

Source/Runtime/MoviePlayer/Public/MoviePlayer.h, строка 288 · prototype

```
void CreateMoviePlayer()
```

[Разбор связанной реализации](symbols-1468.md#sym-1467049)

Комментарий исходника

```
Creates the movie player
```

<a id="sym-1467178"></a>

## DestroyMoviePlayer

Source/Runtime/MoviePlayer/Public/MoviePlayer.h, строка 291 · prototype

```
void DestroyMoviePlayer()
```

[Разбор связанной реализации](symbols-1468.md#sym-1467050)

Комментарий исходника

```
Destroys the movie player
```

<a id="sym-1467179"></a>

## GetMoviePlayer

Source/Runtime/MoviePlayer/Public/MoviePlayer.h, строка 294 · prototype

```
IGameMoviePlayer * GetMoviePlayer()
```

[Разбор связанной реализации](symbols-1468.md#sym-1467051)

Комментарий исходника

```
Gets the movie player singleton for the engine.
```

<a id="sym-1467180"></a>

## GetMoviePlayerRef

Source/Runtime/MoviePlayer/Public/MoviePlayer.h, строка 296 · prototype

```
IGameMoviePlayer & GetMoviePlayerRef()
```

[Разбор связанной реализации](symbols-1468.md#sym-1467052)

<a id="sym-1467181"></a>

## IsMoviePlayerEnabled

Source/Runtime/MoviePlayer/Public/MoviePlayer.h, строка 299 · prototype

```
bool IsMoviePlayerEnabled()
```

[Разбор связанной реализации](symbols-1468.md#sym-1467053)

Комментарий исходника

```
Returns true if the movie player is enabled.
```

<a id="sym-1467182"></a>

## IMPLEMENT_MODULE

Source/Runtime/MoviePlayerProxy/Private/MoviePlayerProxy.cpp, строка 7 · prototype

```
IMPLEMENT_MODULE(FDefaultModuleImpl,MoviePlayerProxy)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1467183"></a>

## FMoviePlayerProxy::BlockingStarted

Source/Runtime/MoviePlayerProxy/Private/MoviePlayerProxy.cpp, строка 11 · function

```
void FMoviePlayerProxy::BlockingStarted()
```

AST · строки 11–17

```
13 Если (Server != nullptr)
15   Вызывает Server->BlockingStarted()
```

<a id="sym-1467184"></a>

## FMoviePlayerProxy::BlockingTick

Source/Runtime/MoviePlayerProxy/Private/MoviePlayerProxy.cpp, строка 19 · function

```
void FMoviePlayerProxy::BlockingTick()
```

AST · строки 19–25

```
21 Если (Server != nullptr)
23   Вызывает Server->BlockingTick()
```

<a id="sym-1467185"></a>

## FMoviePlayerProxy::BlockingFinished

Source/Runtime/MoviePlayerProxy/Private/MoviePlayerProxy.cpp, строка 27 · function

```
void FMoviePlayerProxy::BlockingFinished()
```

AST · строки 27–29

```
28 Пустое тело функции.
```

<a id="sym-1467186"></a>

## FMoviePlayerProxy::BlockingForceFinished

Source/Runtime/MoviePlayerProxy/Private/MoviePlayerProxy.cpp, строка 31 · function

```
void FMoviePlayerProxy::BlockingForceFinished()
```

AST · строки 31–37

```
33 Если (Server != nullptr)
35   Вызывает Server->BlockingFinished()
```

<a id="sym-1467187"></a>

## FMoviePlayerProxy::SetIsSlateThreadAllowed

Source/Runtime/MoviePlayerProxy/Private/MoviePlayerProxy.cpp, строка 39 · function

```
void FMoviePlayerProxy::SetIsSlateThreadAllowed(bool bInIsSlateThreadAllowed)
```

AST · строки 39–45

```
41 Если (Server != nullptr)
43   Вызывает Server->SetIsSlateThreadAllowed(bInIsSlateThreadAllowed)
```

<a id="sym-1467188"></a>

## FMoviePlayerProxy::RegisterServer

Source/Runtime/MoviePlayerProxy/Private/MoviePlayerProxy.cpp, строка 47 · function

```
void FMoviePlayerProxy::RegisterServer(IMoviePlayerProxyServer * InServer)
```

Выполняет присваивание Server из InServer. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 47–50

```
49 Записывает в Server значение InServer
```

<a id="sym-1467189"></a>

## FMoviePlayerProxy::UnregisterServer

Source/Runtime/MoviePlayerProxy/Private/MoviePlayerProxy.cpp, строка 52 · function

```
void FMoviePlayerProxy::UnregisterServer()
```

Выполняет присваивание Server из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 52–55

```
54 Записывает в Server значение nullptr
```

<a id="sym-1467190"></a>

## FMoviePlayerProxy::BlockingStarted

Source/Runtime/MoviePlayerProxy/Public/MoviePlayerProxy.h, строка 21 · prototype

```
void FMoviePlayerProxy::BlockingStarted()
```

[Разбор связанной реализации](symbols-1468.md#sym-1467183)

Комментарий исходника

```
Call this before doing a blocking operation on the game thread so that the movie player can activate.
```

<a id="sym-1467191"></a>

## FMoviePlayerProxy::BlockingTick

Source/Runtime/MoviePlayerProxy/Public/MoviePlayerProxy.h, строка 23 · prototype

```
void FMoviePlayerProxy::BlockingTick()
```

[Разбор связанной реализации](symbols-1468.md#sym-1467184)

Комментарий исходника

```
Call this periodically during a blocking operation on the game thread.
```

<a id="sym-1467192"></a>

## FMoviePlayerProxy::BlockingFinished

Source/Runtime/MoviePlayerProxy/Public/MoviePlayerProxy.h, строка 25 · prototype

```
void FMoviePlayerProxy::BlockingFinished()
```

[Разбор связанной реализации](symbols-1468.md#sym-1467185)

Комментарий исходника

```
Call this once the blocking operation is done to shut down the movie player.
```

<a id="sym-1467193"></a>

## FMoviePlayerProxy::BlockingForceFinished

Source/Runtime/MoviePlayerProxy/Public/MoviePlayerProxy.h, строка 27 · prototype

```
void FMoviePlayerProxy::BlockingForceFinished()
```

[Разбор связанной реализации](symbols-1468.md#sym-1467186)

Комментарий исходника

```
Call this to make sure the movie player is no longer running.
```

<a id="sym-1467194"></a>

## FMoviePlayerProxy::SetIsSlateThreadAllowed

Source/Runtime/MoviePlayerProxy/Public/MoviePlayerProxy.h, строка 29 · prototype

```
void FMoviePlayerProxy::SetIsSlateThreadAllowed(bool bInIsSlateThreadAllowed)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467187)

Комментарий исходника

```
Call this to prevent the movie player from using the Slate thread.
```

<a id="sym-1467195"></a>

## FMoviePlayerProxy::RegisterServer

Source/Runtime/MoviePlayerProxy/Public/MoviePlayerProxy.h, строка 31 · prototype

```
void FMoviePlayerProxy::RegisterServer(IMoviePlayerProxyServer * InServer)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467188)

Комментарий исходника

```
Call this to hook up a server.
```

<a id="sym-1467196"></a>

## FMoviePlayerProxy::UnregisterServer

Source/Runtime/MoviePlayerProxy/Public/MoviePlayerProxy.h, строка 33 · prototype

```
void FMoviePlayerProxy::UnregisterServer()
```

[Разбор связанной реализации](symbols-1468.md#sym-1467189)

Комментарий исходника

```
Call this to unregister the current server.
```

<a id="sym-1467197"></a>

## FMoviePlayerProxyBlock::FMoviePlayerProxyBlock

Source/Runtime/MoviePlayerProxy/Public/MoviePlayerProxy.h, строка 54 · function

```
FMoviePlayerProxyBlock::FMoviePlayerProxyBlock()
```

AST · строки 54–58

```
55 Инициализирует — : bIsBlockDone(false)
57 Вызывает FMoviePlayerProxy::BlockingStarted()
```

<a id="sym-1467198"></a>

## FMoviePlayerProxyBlock::~FMoviePlayerProxyBlock

Source/Runtime/MoviePlayerProxy/Public/MoviePlayerProxy.h, строка 60 · function

```
FMoviePlayerProxyBlock::~FMoviePlayerProxyBlock()
```

Передаёт управление Finish без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 60–63

```
62 Вызывает Finish()
```

<a id="sym-1467199"></a>

## FMoviePlayerProxyBlock::Finish

Source/Runtime/MoviePlayerProxy/Public/MoviePlayerProxy.h, строка 66 · function

```
void FMoviePlayerProxyBlock::Finish()
```

AST · строки 66–73

```
68 Если (bIsBlockDone == false)
70   Записывает в bIsBlockDone значение true
71   Вызывает FMoviePlayerProxy::BlockingFinished()
```

<a id="sym-1467200"></a>

## IMoviePlayerProxyServer::BlockingStarted

Source/Runtime/MoviePlayerProxy/Public/MoviePlayerProxyServer.h, строка 15 · prototype

```
void IMoviePlayerProxyServer::BlockingStarted()
```

Явное объявление · строки 15–15

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1467201"></a>

## IMoviePlayerProxyServer::BlockingTick

Source/Runtime/MoviePlayerProxy/Public/MoviePlayerProxyServer.h, строка 17 · prototype

```
void IMoviePlayerProxyServer::BlockingTick()
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1467202"></a>

## IMoviePlayerProxyServer::BlockingFinished

Source/Runtime/MoviePlayerProxy/Public/MoviePlayerProxyServer.h, строка 19 · prototype

```
void IMoviePlayerProxyServer::BlockingFinished()
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1467203"></a>

## IMoviePlayerProxyServer::SetIsSlateThreadAllowed

Source/Runtime/MoviePlayerProxy/Public/MoviePlayerProxyServer.h, строка 21 · prototype

```
void IMoviePlayerProxyServer::SetIsSlateThreadAllowed(bool bInIsSlateThreadAllowed)
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1467204"></a>

## UMovieSceneReplaceableBindingBase::SetupDefaults

Source/Runtime/MovieScene/Private/Bindings/MovieSceneReplaceableBinding.cpp, строка 27 · function

```
void UMovieSceneReplaceableBindingBase::SetupDefaults(UObject * SpawnedObject,FGuid ObjectBindingId,UMovieScene & OwnerMovieScene)
```

AST · строки 27–43

```
29 Вызывает Super::SetupDefaults(SpawnedObject, ObjectBindingId, OwnerMovieScene)
31 Объявляет — UMovieSceneBindingLifetimeTrack* BindingLifetimeTrack = Cast<UMovieSceneBindingLifetimeTrack>(OwnerMovieScene.FindTrack(UMovieSceneBindingLifetimeTrack::StaticClass(), ObjectBindingId, NAME_None));
32 Если (!BindingLifetimeTrack)
34   Записывает в BindingLifetimeTrack значение Cast<UMovieSceneBindingLifetimeTrack>(OwnerMovieScene.AddTrack(UMovieSceneBindingLifetimeTrack::StaticClass(), ObjectBindingId))
37 Если (BindingLifetimeTrack && BindingLifetimeTrack->GetAllSections().IsEmpty())
39   Объявляет — UMovieSceneBindingLifetimeSection* BindingLifetimeSection = Cast<UMovieSceneBindingLifetimeSection>(BindingLifetimeTrack->CreateNewSection());
40   Вызывает BindingLifetimeSection->SetRange(TRange<FFrameNumber>::All())
41   Вызывает BindingLifetimeTrack->AddSection(*BindingLifetimeSection)
```

<a id="sym-1467205"></a>

## UMovieSceneReplaceableBindingBase::GetBindingTrackCustomIconOverlay

Source/Runtime/MovieScene/Private/Bindings/MovieSceneReplaceableBinding.cpp, строка 45 · function

```
FSlateIcon UMovieSceneReplaceableBindingBase::GetBindingTrackCustomIconOverlay() const
```

AST · строки 45–48

```
47 Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), "Sequencer.ReplaceableIconOverlay")
```

<a id="sym-1467206"></a>

## UMovieSceneReplaceableBindingBase::GetBindingTrackIconTooltip

Source/Runtime/MovieScene/Private/Bindings/MovieSceneReplaceableBinding.cpp, строка 50 · function

```
FText UMovieSceneReplaceableBindingBase::GetBindingTrackIconTooltip() const
```

Возвращает результат LOCTEXT с аргументами "CustomReplaceableTooltip", "This item is dynamically bound at runtime, and may spawn a preview object in Editor within Sequencer". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–53

```
52 Возвращает LOCTEXT("CustomReplaceableTooltip", "This item is dynamically bound at runtime, and may spawn a preview object in Editor within Sequencer")
```

<a id="sym-1467207"></a>

## UMovieSceneReplaceableBindingBase::SupportsConversionFromBinding

Source/Runtime/MovieScene/Private/Bindings/MovieSceneReplaceableBinding.cpp, строка 56 · function

```
bool UMovieSceneReplaceableBindingBase::SupportsConversionFromBinding(const FMovieSceneBindingReference & BindingReference,const UObject * SourceObject) const
```

Возвращает результат SupportsBindingCreationFromObject с аргументами SourceObject. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–59

```
58 Возвращает SupportsBindingCreationFromObject(SourceObject)
```

<a id="sym-1467208"></a>

## UMovieSceneReplaceableBindingBase::CreateCustomBindingFromBinding

Source/Runtime/MovieScene/Private/Bindings/MovieSceneReplaceableBinding.cpp, строка 61 · function

```
UMovieSceneCustomBinding * UMovieSceneReplaceableBindingBase::CreateCustomBindingFromBinding(const FMovieSceneBindingReference & BindingReference,UObject * SourceObject,UMovieScene & OwnerMovieScene)
```

Возвращает результат CreateNewCustomBinding с аргументами SourceObject, OwnerMovieScene. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–64

```
63 Возвращает CreateNewCustomBinding(SourceObject, OwnerMovieScene)
```

<a id="sym-1467209"></a>

## UMovieSceneReplaceableBindingBase::GetBoundObjectClass

Source/Runtime/MovieScene/Private/Bindings/MovieSceneReplaceableBinding.cpp, строка 68 · function

```
UClass * UMovieSceneReplaceableBindingBase::GetBoundObjectClass() const
```

AST · строки 68–76

```
71 Если (TSubclassOf<UMovieSceneSpawnableBindingBase> SpawnableBindingClass = GetInnerSpawnableClass())
73   Возвращает SpawnableBindingClass->GetDefaultObject<UMovieSceneSpawnableBindingBase>()->GetBoundObjectClass()
75 Возвращает AActor::StaticClass()
```

<a id="sym-1467210"></a>

## UMovieSceneReplaceableBindingBase::SupportsBindingCreationFromObject

Source/Runtime/MovieScene/Private/Bindings/MovieSceneReplaceableBinding.cpp, строка 78 · function

```
bool UMovieSceneReplaceableBindingBase::SupportsBindingCreationFromObject(const UObject * SourceObject) const
```

AST · строки 78–86

```
81 Если (TSubclassOf<UMovieSceneSpawnableBindingBase> SpawnableBindingClass = GetInnerSpawnableClass())
83   Возвращает SpawnableBindingClass->GetDefaultObject<UMovieSceneSpawnableBindingBase>()->SupportsBindingCreationFromObject(SourceObject)
85 Возвращает false
```

<a id="sym-1467211"></a>

## UMovieSceneReplaceableBindingBase::WillSpawnObject

Source/Runtime/MovieScene/Private/Bindings/MovieSceneReplaceableBinding.cpp, строка 88 · function

```
bool UMovieSceneReplaceableBindingBase::WillSpawnObject(TSharedRef<const UE::MovieScene::FSharedPlaybackState> SharedPlaybackState) const
```

AST · строки 88–103

```
90 Ветка препроцессора — #if WITH_EDITOR
91   Если (UObject* WorldContext = SharedPlaybackState->GetPlaybackContext())
93     Если (UWorld* World = WorldContext->GetWorld())
95       Если (World->WorldType == EWorldType::Editor)
97         Возвращает true
102 Возвращает false
```

<a id="sym-1467212"></a>

## UMovieSceneReplaceableBindingBase::ResolveBinding

Source/Runtime/MovieScene/Private/Bindings/MovieSceneReplaceableBinding.cpp, строка 105 · function

```
FMovieSceneBindingResolveResult UMovieSceneReplaceableBindingBase::ResolveBinding(const FMovieSceneBindingResolveParams & ResolveParams,int32 BindingIndex,TSharedRef<const UE::MovieScene::FSharedPlaybackState> SharedPlaybackState) const
```

AST · строки 105–130

```
107 Ветка препроцессора — #if WITH_EDITOR
108   Если (UObject* WorldContext = SharedPlaybackState->GetPlaybackContext())
110     Если (UWorld* World = WorldContext->GetWorld())
112       Если (World->WorldType == EWorldType::Editor && PreviewSpawnable)
114         Объявляет — FMovieSceneBindingResolveResult Result = PreviewSpawnable->ResolveBinding(ResolveParams, BindingIndex, SharedPlaybackState);
115         Перебор — for (TObjectPtr<UObject> Object : Result.Objects)
117           Если (AActor* Actor = Cast<AActor>(Object.Get()))
120             Вызывает Actor->Tags.AddUnique(UE::MovieScene::ReplaceableBinding::SequencerPreviewActorTag)
123         Возвращает Result
129 Возвращает ResolveRuntimeBindingInternal(ResolveParams, BindingIndex, SharedPlaybackState)
```

<a id="sym-1467213"></a>

## UMovieSceneReplaceableBindingBase::AsSpawnable

Source/Runtime/MovieScene/Private/Bindings/MovieSceneReplaceableBinding.cpp, строка 133 · function

```
const UMovieSceneSpawnableBindingBase * UMovieSceneReplaceableBindingBase::AsSpawnable(TSharedRef<const UE::MovieScene::FSharedPlaybackState> SharedPlaybackState) const
```

AST · строки 133–149

```
135 Ветка препроцессора — #if WITH_EDITOR
136   Если (UObject* WorldContext = SharedPlaybackState->GetPlaybackContext())
138     Если (UWorld* World = WorldContext->GetWorld())
140       Если (World->WorldType == EWorldType::Editor)
142         Возвращает PreviewSpawnable
148 Возвращает nullptr
```

<a id="sym-1467214"></a>

## UMovieSceneReplaceableBindingBase::CreateInnerSpawnable

Source/Runtime/MovieScene/Private/Bindings/MovieSceneReplaceableBinding.cpp, строка 151 · function

```
UMovieSceneSpawnableBindingBase * UMovieSceneReplaceableBindingBase::CreateInnerSpawnable(UObject * SourceObject,UMovieScene & OwnerMovieScene)
```

AST · строки 151–160

```
153 Если (TSubclassOf<UMovieSceneSpawnableBindingBase> SpawnableClass = GetInnerSpawnableClass())
155   Вызывает ensure(!SpawnableClass->HasAnyClassFlags(EClassFlags::CLASS_Abstract))
157   Возвращает Cast<UMovieSceneSpawnableBindingBase>(SpawnableClass->GetDefaultObject<UMovieSceneSpawnableBindingBase>()->CreateNewCustomBinding(SourceObject, OwnerMovieScene))
159 Возвращает nullptr
```

<a id="sym-1467215"></a>

## UMovieSceneReplaceableBindingBase::CreateNewCustomBinding

Source/Runtime/MovieScene/Private/Bindings/MovieSceneReplaceableBinding.cpp, строка 162 · function

```
UMovieSceneCustomBinding * UMovieSceneReplaceableBindingBase::CreateNewCustomBinding(UObject * SourceObject,UMovieScene & OwnerMovieScene)
```

AST · строки 162–175

```
164 Объявляет — UMovieSceneReplaceableBindingBase* NewCustomBinding = nullptr;
166 Объявляет — const FName TemplateName = MakeUniqueObjectName(&OwnerMovieScene, UObject::StaticClass(), SourceObject ? SourceObject->GetFName() : GetClass()->GetFName());
167 Объявляет — const FName InstancedBindingName = MakeUniqueObjectName(&OwnerMovieScene, UObject::StaticClass(), *FString(TemplateName.ToString() + TEXT("_CustomBinding")));
169 Записывает в NewCustomBinding значение NewObject<UMovieSceneReplaceableBindingBase>(&OwnerMovieScene, GetClass(), InstancedBindingName, RF_Transactional)
170 Ветка препроцессора — #if WITH_EDITORONLY_DATA
171   Записывает в NewCustomBinding->PreviewSpawnable значение NewCustomBinding->CreateInnerSpawnable(SourceObject, OwnerMovieScene)
173 Вызывает NewCustomBinding->InitReplaceableBinding(SourceObject, OwnerMovieScene)
174 Возвращает NewCustomBinding
```

<a id="sym-1467216"></a>

## UMovieSceneReplaceableBindingBase::PostDuplicate

Source/Runtime/MovieScene/Private/Bindings/MovieSceneReplaceableBinding.cpp, строка 177 · function

```
void UMovieSceneReplaceableBindingBase::PostDuplicate(EDuplicateMode::Type DuplicateMode)
```

AST · строки 177–193

```
179 Вызывает Super::PostDuplicate(DuplicateMode)
181 Ветка препроцессора — #if WITH_EDITOR
182   Если (PreviewSpawnable != nullptr)
185     Если (UMovieScene* OwnerMovieScene = GetTypedOuter<UMovieScene>(); OwnerMovieScene != nullptr && PreviewSpawnable->GetTypedOuter<UMovieScene>() != OwnerMovieScene)
189       Записывает в PreviewSpawnable значение Cast<UMovieSceneSpawnableBindingBase>(StaticDuplicateObject(PreviewSpawnable, OwnerMovieScene))
```

<a id="sym-1467217"></a>

## UMovieSceneSpawnableBindingBase::SpawnObject

Source/Runtime/MovieScene/Private/Bindings/MovieSceneSpawnableBinding.cpp, строка 30 · function

```
UObject * UMovieSceneSpawnableBindingBase::SpawnObject(const FGuid & BindingId,int32 BindingIndex,UMovieScene & MovieScene,FMovieSceneSequenceIDRef TemplateID,TSharedRef<const UE::MovieScene::FSharedPlaybackState> SharedPlaybackState)
```

AST · строки 30–104

```
32 Объявляет — UWorld* WorldContext = GetWorldContext(SharedPlaybackState);
34 Если (WorldContext == nullptr)
36   Вызывает UE_LOGF(LogMovieScene, Warning, "Can't find world to spawn '%ls' into, defaulting to Persistent level", *MovieScene.GetName())
38   Записывает в WorldContext значение GWorld
41 Объявляет — FName SpawnName = GetSpawnName(BindingId, MovieScene, TemplateID, SharedPlaybackState);
44 Если (!SpawnName.IsNone())
46   Объявляет — UObject* ExistingObject = StaticFindObjectFast(nullptr, WorldContext->PersistentLevel.Get(), SpawnName);
47   Если (ExistingObject)
49     Объявляет — FName DefunctName = MakeUniqueObjectName(WorldContext->PersistentLevel.Get(), ExistingObject->GetClass());
50     Вызывает ExistingObject->Rename(*DefunctName.ToString(), nullptr)
56 Объявляет — UObject* SpawnedObject = SpawnObjectInternal(WorldContext, SpawnName, BindingId, BindingIndex, MovieScene, TemplateID, SharedPlaybackState);
58 Если (!SpawnedObject)
60   Возвращает nullptr
63 Ветка препроцессора — #if WITH_EDITOR
64   Если (GIsEditor)
67     Вызывает SpawnedObject->SetFlags(RF_Transactional)
72 Если (AActor* SpawnedActor = Cast<AActor>(SpawnedObject))
75   Ветка препроцессора — #if WITH_EDITOR
76     Записывает в SpawnedActor->bIsEditorPreviewActor значение false
79   Объявляет — static const FName SequencerActorTag("SequencerActor");
81   Вызывает SpawnedActor->Tags.AddUnique(SequencerActorTag)
83   Ветка препроцессора — #if WITH_EDITOR
84     Если (GIsEditor)
89       Перебор — for (UActorComponent* Component : SpawnedActor->GetComponents())
91         Если (Component)
93           Вызывает Component->SetFlags(RF_Transactional)
101 Вызывает PostSpawnObject(SpawnedObject, WorldContext, BindingId, BindingIndex, MovieScene, TemplateID, SharedPlaybackState)
103 Возвращает SpawnedObject
```

<a id="sym-1467218"></a>

## UMovieSceneSpawnableBindingBase::DestroySpawnedObject

Source/Runtime/MovieScene/Private/Bindings/MovieSceneSpawnableBinding.cpp, строка 106 · function

```
void UMovieSceneSpawnableBindingBase::DestroySpawnedObject(UObject * Object)
```

AST · строки 106–134

```
108 Если (!Object)
110   Завершает вызов без значения
112 Ветка препроцессора — #if WITH_EDITOR
113   Если (GIsEditor)
116     Вызывает Object->ClearFlags(RF_Transactional)
118   Если (AActor* Actor = Cast<AActor>(Object))
122     Перебор — for (UActorComponent* Component : Actor->GetComponents())
124       Если (Component)
126         Вызывает Component->ClearFlags(RF_Transactional)
133 Вызывает DestroySpawnedObjectInternal(Object)
```

<a id="sym-1467219"></a>

## UMovieSceneSpawnableBindingBase::SetupDefaults

Source/Runtime/MovieScene/Private/Bindings/MovieSceneSpawnableBinding.cpp, строка 137 · function

```
void UMovieSceneSpawnableBindingBase::SetupDefaults(UObject * SpawnedObject,FGuid ObjectBindingId,UMovieScene & OwnerMovieScene)
```

AST · строки 137–174

```
139 Вызывает Super::SetupDefaults(SpawnedObject, ObjectBindingId, OwnerMovieScene)
158 Объявляет — UMovieSceneSpawnTrack* SpawnTrack = Cast<UMovieSceneSpawnTrack>(OwnerMovieScene.FindTrack(UMovieSceneSpawnTrack::StaticClass(), ObjectBindingId, NAME_None));
159 Если (!SpawnTrack)
161   Записывает в SpawnTrack значение Cast<UMovieSceneSpawnTrack>(OwnerMovieScene.AddTrack(UMovieSceneSpawnTrack::StaticClass(), ObjectBindingId))
164 Если (SpawnTrack && SpawnTrack->GetAllSections().Num() == 0)
166   Вызывает SpawnTrack->Modify()
168   Объявляет — UMovieSceneBoolSection* SpawnSection = Cast<UMovieSceneBoolSection>(SpawnTrack->CreateNewSection());
169   Вызывает SpawnSection->GetChannel().SetDefault(true)
170   Вызывает SpawnSection->SetRange(TRange<FFrameNumber>::All())
171   Вызывает SpawnTrack->AddSection(*SpawnSection)
172   Вызывает SpawnTrack->SetObjectId(ObjectBindingId)
```

<a id="sym-1467220"></a>

## UMovieSceneSpawnableBindingBase::GetBindingTrackCustomIconOverlay

Source/Runtime/MovieScene/Private/Bindings/MovieSceneSpawnableBinding.cpp, строка 176 · function

```
FSlateIcon UMovieSceneSpawnableBindingBase::GetBindingTrackCustomIconOverlay() const
```

AST · строки 176–179

```
178 Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), "Sequencer.SpawnableIconOverlay")
```

<a id="sym-1467221"></a>

## UMovieSceneSpawnableBindingBase::GetBindingTrackIconTooltip

Source/Runtime/MovieScene/Private/Bindings/MovieSceneSpawnableBinding.cpp, строка 181 · function

```
FText UMovieSceneSpawnableBindingBase::GetBindingTrackIconTooltip() const
```

Возвращает результат LOCTEXT с аргументами "CustomSpawnableTooltip", "This item is spawned by sequencer by a custom spawnable binding according to this object's spawn track.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 181–184

```
183 Возвращает LOCTEXT("CustomSpawnableTooltip", "This item is spawned by sequencer by a custom spawnable binding according to this object's spawn track.")
```

<a id="sym-1467222"></a>

## UMovieSceneSpawnableBindingBase::GetWorldContext

Source/Runtime/MovieScene/Private/Bindings/MovieSceneSpawnableBinding.cpp, строка 188 · function

```
UWorld * UMovieSceneSpawnableBindingBase::GetWorldContext(TSharedRef<const UE::MovieScene::FSharedPlaybackState> SharedPlaybackState) const
```

AST · строки 188–192

```
190 Объявляет — UObject* PlaybackContext = SharedPlaybackState->GetPlaybackContext();
191 Возвращает PlaybackContext ? PlaybackContext->GetWorld() : nullptr
```

<a id="sym-1467223"></a>

## UMovieSceneSpawnableBindingBase::ResolveBinding

Source/Runtime/MovieScene/Private/Bindings/MovieSceneSpawnableBinding.cpp, строка 194 · function

```
FMovieSceneBindingResolveResult UMovieSceneSpawnableBindingBase::ResolveBinding(const FMovieSceneBindingResolveParams & ResolveParams,int32 BindingIndex,TSharedRef<const UE::MovieScene::FSharedPlaybackState> SharedPlaybackState) const
```

AST · строки 194–205

```
196 Объявляет — FMovieSceneBindingResolveResult Result;
197 Объявляет — const FMovieSceneSpawnRegister* SpawnRegister = SharedPlaybackState->FindCapability<FMovieSceneSpawnRegister>();
198 Объявляет — UObject* SpawnedObject = SpawnRegister ? SpawnRegister->FindSpawnedObject(ResolveParams.ObjectBindingID, ResolveParams.SequenceID, BindingIndex).Get() : nullptr;
199 Если (SpawnedObject)
201   Вызывает Result.Objects.Add(SpawnedObject)
202   Записывает в Result.Object значение SpawnedObject
204 Возвращает Result
```

<a id="sym-1467224"></a>

## UMovieSceneSpawnableBindingBase::AsSpawnable

Source/Runtime/MovieScene/Private/Bindings/MovieSceneSpawnableBinding.cpp, строка 207 · function

```
const UMovieSceneSpawnableBindingBase * UMovieSceneSpawnableBindingBase::AsSpawnable(TSharedRef<const UE::MovieScene::FSharedPlaybackState> SharedPlaybackState) const
```

AST · строки 207–210

```
209 Возвращает Cast<UMovieSceneSpawnableBindingBase>(this)
```

<a id="sym-1467225"></a>

## FMovieSceneAudioTriggerChannel::EvaluatePossibleTriggers

Source/Runtime/MovieScene/Private/Channels/MovieSceneAudioTriggerChannel.cpp, строка 12 · function

```
bool FMovieSceneAudioTriggerChannel::EvaluatePossibleTriggers(const FMovieSceneContext & InContext,FMoveSceneAudioTriggerState & InState,bool & OutTriggered) const
```

AST · строки 12–41

```
14 Объявляет — FFrameTime CurrentTime = InContext.GetTime();
16 Если (Times.Num())
18   Объявляет — bool bHasGoneBackwards = InState.PreviousUpdateTime.IsSet() && *InState.PreviousUpdateTime > CurrentTime;
21   Если (bHasGoneBackwards || InContext.GetDirection() == EPlayDirection::Backwards)
23     Вызывает InState.PreviousIndex.Reset()
24     Вызывает InState.PreviousUpdateTime.Reset()
27   Если (InContext.GetDirection() == EPlayDirection::Forwards)
29     Объявляет — const int32 Index = FMath::Max(0, Algo::UpperBound(Times, CurrentTime.FrameNumber) - 1);
30     Если (Times.IsValidIndex(Index) && CurrentTime.FrameNumber > Times[Index] )
32       Объявляет — bool bNewIndex = InState.PreviousIndex.IsSet() ? Index > *InState.PreviousIndex : true;
33       Записывает в OutTriggered значение bNewIndex
34       Записывает в InState.PreviousIndex значение Index
35       Записывает в InState.PreviousUpdateTime значение CurrentTime
36       Возвращает true
40 Возвращает false
```

<a id="sym-1467226"></a>

## FMovieSceneAudioTriggerChannel::GetKeys

Source/Runtime/MovieScene/Private/Channels/MovieSceneAudioTriggerChannel.cpp, строка 43 · function

```
void FMovieSceneAudioTriggerChannel::GetKeys(const TRange<FFrameNumber> & WithinRange,TArray<FFrameNumber> * OutKeyTimes,TArray<FKeyHandle> * OutKeyHandles)
```

AST · строки 43–46

```
45 Вызывает GetData().GetKeys(WithinRange, OutKeyTimes, OutKeyHandles)
```

<a id="sym-1467227"></a>

## FMovieSceneAudioTriggerChannel::GetKeyTimes

Source/Runtime/MovieScene/Private/Channels/MovieSceneAudioTriggerChannel.cpp, строка 48 · function

```
void FMovieSceneAudioTriggerChannel::GetKeyTimes(TArrayView<const FKeyHandle> InHandles,TArrayView<FFrameNumber> OutKeyTimes)
```

AST · строки 48–51

```
50 Вызывает GetData().GetKeyTimes(InHandles, OutKeyTimes)
```

<a id="sym-1467228"></a>

## FMovieSceneAudioTriggerChannel::SetKeyTimes

Source/Runtime/MovieScene/Private/Channels/MovieSceneAudioTriggerChannel.cpp, строка 53 · function

```
void FMovieSceneAudioTriggerChannel::SetKeyTimes(TArrayView<const FKeyHandle> InHandles,TArrayView<const FFrameNumber> InKeyTimes)
```

AST · строки 53–56

```
55 Вызывает GetData().SetKeyTimes(InHandles, InKeyTimes)
```

<a id="sym-1467229"></a>

## FMovieSceneAudioTriggerChannel::DuplicateKeys

Source/Runtime/MovieScene/Private/Channels/MovieSceneAudioTriggerChannel.cpp, строка 58 · function

```
void FMovieSceneAudioTriggerChannel::DuplicateKeys(TArrayView<const FKeyHandle> InHandles,TArrayView<FKeyHandle> OutNewHandles)
```

AST · строки 58–61

```
60 Вызывает GetData().DuplicateKeys(InHandles, OutNewHandles)
```

<a id="sym-1467230"></a>

## FMovieSceneAudioTriggerChannel::DeleteKeys

Source/Runtime/MovieScene/Private/Channels/MovieSceneAudioTriggerChannel.cpp, строка 63 · function

```
void FMovieSceneAudioTriggerChannel::DeleteKeys(TArrayView<const FKeyHandle> InHandles)
```

AST · строки 63–66

```
65 Вызывает GetData().DeleteKeys(InHandles)
```

<a id="sym-1467231"></a>

## FMovieSceneAudioTriggerChannel::DeleteKeysFrom

Source/Runtime/MovieScene/Private/Channels/MovieSceneAudioTriggerChannel.cpp, строка 68 · function

```
void FMovieSceneAudioTriggerChannel::DeleteKeysFrom(FFrameNumber InTime,bool bDeleteKeysBefore)
```

AST · строки 68–71

```
70 Вызывает GetData().DeleteKeysFrom(InTime, bDeleteKeysBefore)
```

<a id="sym-1467232"></a>

## FMovieSceneAudioTriggerChannel::RemapTimes

Source/Runtime/MovieScene/Private/Channels/MovieSceneAudioTriggerChannel.cpp, строка 73 · function

```
void FMovieSceneAudioTriggerChannel::RemapTimes(const UE::MovieScene::IRetimingInterface & Retimer)
```

AST · строки 73–76

```
75 Вызывает GetData().RemapTimes(Retimer)
```

<a id="sym-1467233"></a>

## FMovieSceneAudioTriggerChannel::ComputeEffectiveRange

Source/Runtime/MovieScene/Private/Channels/MovieSceneAudioTriggerChannel.cpp, строка 78 · function

```
TRange<FFrameNumber> FMovieSceneAudioTriggerChannel::ComputeEffectiveRange() const
```

AST · строки 78–81

```
80 Возвращает GetData().GetTotalRange()
```

<a id="sym-1467234"></a>

## FMovieSceneAudioTriggerChannel::GetNumKeys

Source/Runtime/MovieScene/Private/Channels/MovieSceneAudioTriggerChannel.cpp, строка 83 · function

```
int32 FMovieSceneAudioTriggerChannel::GetNumKeys() const
```

Возвращает результат Times.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–86

```
85 Возвращает Times.Num()
```

<a id="sym-1467235"></a>

## FMovieSceneAudioTriggerChannel::Reset

Source/Runtime/MovieScene/Private/Channels/MovieSceneAudioTriggerChannel.cpp, строка 88 · function

```
void FMovieSceneAudioTriggerChannel::Reset()
```

AST · строки 88–93

```
90 Вызывает Times.Reset()
91 Вызывает Values.Reset()
92 Вызывает KeyHandles.Reset()
```

<a id="sym-1467236"></a>

## FMovieSceneAudioTriggerChannel::Optimize

Source/Runtime/MovieScene/Private/Channels/MovieSceneAudioTriggerChannel.cpp, строка 95 · function

```
void FMovieSceneAudioTriggerChannel::Optimize(const FKeyDataOptimizationParams & InParameters)
```

Передаёт управление UE::MovieScene::Optimize с аргументами this, InParameters. Сам вызов записан как отдельная инструкция.

AST · строки 95–98

```
97 Вызывает UE::MovieScene::Optimize(this, InParameters)
```

<a id="sym-1467237"></a>

## FMovieSceneAudioTriggerChannel::GetHandle

Source/Runtime/MovieScene/Private/Channels/MovieSceneAudioTriggerChannel.cpp, строка 100 · function

```
FKeyHandle FMovieSceneAudioTriggerChannel::GetHandle(int32 Index)
```

AST · строки 100–103

```
102 Возвращает GetData().GetHandle(Index)
```

<a id="sym-1467238"></a>

## FMovieSceneAudioTriggerChannel::GetIndex

Source/Runtime/MovieScene/Private/Channels/MovieSceneAudioTriggerChannel.cpp, строка 105 · function

```
int32 FMovieSceneAudioTriggerChannel::GetIndex(FKeyHandle Handle)
```

AST · строки 105–108

```
107 Возвращает GetData().GetIndex(Handle)
```

<a id="sym-1467239"></a>

## FMovieSceneAudioTriggerChannel::Offset

Source/Runtime/MovieScene/Private/Channels/MovieSceneAudioTriggerChannel.cpp, строка 110 · function

```
void FMovieSceneAudioTriggerChannel::Offset(FFrameNumber DeltaPosition)
```

AST · строки 110–113

```
112 Вызывает GetData().Offset(DeltaPosition)
```

<a id="sym-1467240"></a>

## FMovieSceneBoolChannel::SerializeFromMismatchedTag

Source/Runtime/MovieScene/Private/Channels/MovieSceneBoolChannel.cpp, строка 12 · function

```
bool FMovieSceneBoolChannel::SerializeFromMismatchedTag(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

AST · строки 12–43

```
14 Объявляет — static const FName IntegralCurveName("IntegralCurve");
15 Если (Tag.GetType().IsStruct(IntegralCurveName))
17   Объявляет — FIntegralCurve IntegralCurve;
18   Вызывает FIntegralCurve::StaticStruct()->SerializeItem(Slot, &IntegralCurve, nullptr)
20   Если (IntegralCurve.GetDefaultValue() != MAX_int32)
22     Записывает в bHasDefaultValue значение true
23     Записывает в DefaultValue значение IntegralCurve.GetDefaultValue() != 0
26   Вызывает Times.Reserve(IntegralCurve.GetNumKeys())
27   Вызывает Values.Reserve(IntegralCurve.GetNumKeys())
29   Объявляет — FFrameRate LegacyFrameRate = GetLegacyConversionFrameRate();
31   Объявляет — int32 Index = 0;
32   Цикл — for (auto It = IntegralCurve.GetKeyIterator(); It; ++It)
34     Объявляет — FFrameNumber KeyTime = UpgradeLegacyMovieSceneTime(nullptr, LegacyFrameRate, It->Time);
36     Объявляет — bool Val = It->Value != 0;
37     Вызывает ConvertInsertAndSort<bool>(Index++, KeyTime, Val, Times, Values)
39   Возвращает true
42 Возвращает false
```

<a id="sym-1467241"></a>

## FMovieSceneBoolChannel::Evaluate

Source/Runtime/MovieScene/Private/Channels/MovieSceneBoolChannel.cpp, строка 45 · function

```
bool FMovieSceneBoolChannel::Evaluate(FFrameTime InTime,bool & OutValue) const
```

AST · строки 45–109

```
47 Если (Times.Num())
49   Объявляет — const FFrameNumber MinFrame = Times[0];
50   Объявляет — const FFrameNumber MaxFrame = Times.Last();
52   Если (InTime < FFrameTime(MinFrame))
54     Если (PreInfinityExtrap == RCCE_None)
56       Возвращает false
59     Если (PreInfinityExtrap == RCCE_Constant || PreInfinityExtrap == RCCE_Linear)
61       Записывает в OutValue значение Values[0]
62       Возвращает true
65   Иначе
65     Если (InTime > FFrameTime(MaxFrame))
67       Если (PostInfinityExtrap == RCCE_None)
69         Возвращает false
72       Если (PostInfinityExtrap == RCCE_Constant || PostInfinityExtrap == RCCE_Linear)
74         Записывает в OutValue значение Values.Last()
75         Возвращает true
80   Объявляет — UE::MovieScene::FCycleParams Params = UE::MovieScene::CycleTime(MinFrame, MaxFrame, InTime);
83   Если (InTime < FFrameTime(MinFrame))
85     Если (PreInfinityExtrap == RCCE_Oscillate)
87       Вызывает Params.Oscillate(MinFrame.Value, MaxFrame.Value)
90   Иначе
90     Если (InTime > FFrameTime(MaxFrame))
92       Если (PostInfinityExtrap == RCCE_Oscillate)
94         Вызывает Params.Oscillate(MinFrame.Value, MaxFrame.Value)
98   Объявляет — const int32 Index = FMath::Max(0, Algo::UpperBound(Times, Params.Time)-1);
99   Записывает в OutValue значение Values[Index]
100   Возвращает true
102 Иначе
102   Если (bHasDefaultValue)
104     Записывает в OutValue значение DefaultValue
105     Возвращает true
108 Возвращает false
```

<a id="sym-1467242"></a>

## FMovieSceneBoolChannel::GetKeys

Source/Runtime/MovieScene/Private/Channels/MovieSceneBoolChannel.cpp, строка 111 · function

```
void FMovieSceneBoolChannel::GetKeys(const TRange<FFrameNumber> & WithinRange,TArray<FFrameNumber> * OutKeyTimes,TArray<FKeyHandle> * OutKeyHandles)
```

AST · строки 111–114

```
113 Вызывает GetData().GetKeys(WithinRange, OutKeyTimes, OutKeyHandles)
```

<a id="sym-1467243"></a>

## FMovieSceneBoolChannel::GetKeyTimes

Source/Runtime/MovieScene/Private/Channels/MovieSceneBoolChannel.cpp, строка 116 · function

```
void FMovieSceneBoolChannel::GetKeyTimes(TArrayView<const FKeyHandle> InHandles,TArrayView<FFrameNumber> OutKeyTimes)
```

AST · строки 116–119

```
118 Вызывает GetData().GetKeyTimes(InHandles, OutKeyTimes)
```

<a id="sym-1467244"></a>

## FMovieSceneBoolChannel::SetKeyTimes

Source/Runtime/MovieScene/Private/Channels/MovieSceneBoolChannel.cpp, строка 121 · function

```
void FMovieSceneBoolChannel::SetKeyTimes(TArrayView<const FKeyHandle> InHandles,TArrayView<const FFrameNumber> InKeyTimes)
```

AST · строки 121–124

```
123 Вызывает GetData().SetKeyTimes(InHandles, InKeyTimes)
```

<a id="sym-1467245"></a>

## FMovieSceneBoolChannel::DuplicateKeys

Source/Runtime/MovieScene/Private/Channels/MovieSceneBoolChannel.cpp, строка 126 · function

```
void FMovieSceneBoolChannel::DuplicateKeys(TArrayView<const FKeyHandle> InHandles,TArrayView<FKeyHandle> OutNewHandles)
```

AST · строки 126–129

```
128 Вызывает GetData().DuplicateKeys(InHandles, OutNewHandles)
```

<a id="sym-1467246"></a>

## FMovieSceneBoolChannel::DeleteKeys

Source/Runtime/MovieScene/Private/Channels/MovieSceneBoolChannel.cpp, строка 131 · function

```
void FMovieSceneBoolChannel::DeleteKeys(TArrayView<const FKeyHandle> InHandles)
```

AST · строки 131–134

```
133 Вызывает GetData().DeleteKeys(InHandles)
```

<a id="sym-1467247"></a>

## FMovieSceneBoolChannel::DeleteKeysFrom

Source/Runtime/MovieScene/Private/Channels/MovieSceneBoolChannel.cpp, строка 136 · function

```
void FMovieSceneBoolChannel::DeleteKeysFrom(FFrameNumber InTime,bool bDeleteKeysBefore)
```

AST · строки 136–149

```
139 Если (GetData().GetTimes().Num() > 0)
141   Объявляет — bool Value = false;
142   Если (Evaluate(InTime, Value))
144     Вызывает GetData().UpdateOrAddKey(InTime, Value)
148 Вызывает GetData().DeleteKeysFrom(InTime, bDeleteKeysBefore)
```

<a id="sym-1467248"></a>

## FMovieSceneBoolChannel::RemapTimes

Source/Runtime/MovieScene/Private/Channels/MovieSceneBoolChannel.cpp, строка 151 · function

```
void FMovieSceneBoolChannel::RemapTimes(const UE::MovieScene::IRetimingInterface & Retimer)
```

AST · строки 151–154

```
153 Вызывает GetData().RemapTimes(Retimer)
```

<a id="sym-1467249"></a>

## FMovieSceneBoolChannel::ComputeEffectiveRange

Source/Runtime/MovieScene/Private/Channels/MovieSceneBoolChannel.cpp, строка 157 · function

```
TRange<FFrameNumber> FMovieSceneBoolChannel::ComputeEffectiveRange() const
```

AST · строки 157–160

```
159 Возвращает GetData().GetTotalRange()
```

<a id="sym-1467250"></a>

## FMovieSceneBoolChannel::GetNumKeys

Source/Runtime/MovieScene/Private/Channels/MovieSceneBoolChannel.cpp, строка 162 · function

```
int32 FMovieSceneBoolChannel::GetNumKeys() const
```

Возвращает результат Times.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 162–165

```
164 Возвращает Times.Num()
```

<a id="sym-1467251"></a>

## FMovieSceneBoolChannel::Reset

Source/Runtime/MovieScene/Private/Channels/MovieSceneBoolChannel.cpp, строка 167 · function

```
void FMovieSceneBoolChannel::Reset()
```

AST · строки 167–173

```
169 Вызывает Times.Reset()
170 Вызывает Values.Reset()
171 Вызывает KeyHandles.Reset()
172 Записывает в bHasDefaultValue значение false
```

<a id="sym-1467252"></a>

## FMovieSceneBoolChannel::Optimize

Source/Runtime/MovieScene/Private/Channels/MovieSceneBoolChannel.cpp, строка 175 · function

```
void FMovieSceneBoolChannel::Optimize(const FKeyDataOptimizationParams & InParameters)
```

Передаёт управление UE::MovieScene::Optimize с аргументами this, InParameters. Сам вызов записан как отдельная инструкция.

AST · строки 175–178

```
177 Вызывает UE::MovieScene::Optimize(this, InParameters)
```

<a id="sym-1467253"></a>

## FMovieSceneBoolChannel::Offset

Source/Runtime/MovieScene/Private/Channels/MovieSceneBoolChannel.cpp, строка 180 · function

```
void FMovieSceneBoolChannel::Offset(FFrameNumber DeltaPosition)
```

AST · строки 180–183

```
182 Вызывает GetData().Offset(DeltaPosition)
```

<a id="sym-1467254"></a>

## FMovieSceneBoolChannel::GetHandle

Source/Runtime/MovieScene/Private/Channels/MovieSceneBoolChannel.cpp, строка 185 · function

```
FKeyHandle FMovieSceneBoolChannel::GetHandle(int32 Index)
```

AST · строки 185–188

```
187 Возвращает GetData().GetHandle(Index)
```

<a id="sym-1467255"></a>

## FMovieSceneBoolChannel::GetIndex

Source/Runtime/MovieScene/Private/Channels/MovieSceneBoolChannel.cpp, строка 190 · function

```
int32 FMovieSceneBoolChannel::GetIndex(FKeyHandle Handle)
```

AST · строки 190–193

```
192 Возвращает GetData().GetIndex(Handle)
```

<a id="sym-1467256"></a>

## FMovieSceneBoolChannel::ClearDefault

Source/Runtime/MovieScene/Private/Channels/MovieSceneBoolChannel.cpp, строка 195 · function

```
void FMovieSceneBoolChannel::ClearDefault()
```

Выполняет присваивание bHasDefaultValue из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 195–198

```
197 Записывает в bHasDefaultValue значение false
```

<a id="sym-1467257"></a>

## FMovieSceneByteChannel::SerializeFromMismatchedTag

Source/Runtime/MovieScene/Private/Channels/MovieSceneByteChannel.cpp, строка 12 · function

```
bool FMovieSceneByteChannel::SerializeFromMismatchedTag(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

AST · строки 12–45

```
14 Объявляет — static const FName IntegralCurveName("IntegralCurve");
15 Если (Tag.GetType().IsStruct(IntegralCurveName))
17   Объявляет — FIntegralCurve IntegralCurve;
18   Вызывает FIntegralCurve::StaticStruct()->SerializeItem(Slot, &IntegralCurve, nullptr)
20   Если (IntegralCurve.GetDefaultValue() != MAX_int32)
22     Записывает в bHasDefaultValue значение true
24     Записывает в DefaultValue значение static_cast<uint8>(IntegralCurve.GetDefaultValue())
27   Вызывает Times.Reserve(IntegralCurve.GetNumKeys())
28   Вызывает Values.Reserve(IntegralCurve.GetNumKeys())
30   Объявляет — FFrameRate LegacyFrameRate = GetLegacyConversionFrameRate();
32   Объявляет — int32 Index = 0;
33   Цикл — for (auto It = IntegralCurve.GetKeyIterator(); It; ++It)
35     Объявляет — FFrameNumber KeyTime = UpgradeLegacyMovieSceneTime(nullptr, LegacyFrameRate, It->Time);
38     Объявляет — uint8 Val = static_cast<uint8>(It->Value);
39     Вызывает ConvertInsertAndSort<uint8>(Index++, KeyTime, Val, Times, Values)
41   Возвращает true
44 Возвращает false
```

<a id="sym-1467258"></a>

## FMovieSceneByteChannel::Evaluate

Source/Runtime/MovieScene/Private/Channels/MovieSceneByteChannel.cpp, строка 47 · function

```
bool FMovieSceneByteChannel::Evaluate(FFrameTime InTime,uint8 & OutValue) const
```

AST · строки 47–116

```
49 Если (Times.Num())
51   Объявляет — const FFrameNumber MinFrame = Times[0];
52   Объявляет — const FFrameNumber MaxFrame = Times.Last();
54   Если (InTime < FFrameTime(MinFrame))
56     Если (PreInfinityExtrap == RCCE_None)
58       Возвращает false
61     Если (PreInfinityExtrap == RCCE_Constant || PreInfinityExtrap == RCCE_Linear)
63       Записывает в OutValue значение Values[0]
64       Возвращает true
67   Иначе
67     Если (InTime > FFrameTime(MaxFrame))
69       Если (PostInfinityExtrap == RCCE_None)
71         Возвращает false
74       Если (PostInfinityExtrap == RCCE_Constant || PostInfinityExtrap == RCCE_Linear)
76         Записывает в OutValue значение Values.Last()
77         Возвращает true
82   Объявляет — UE::MovieScene::FCycleParams Params = UE::MovieScene::CycleTime(MinFrame, MaxFrame, InTime);
86   Объявляет — const double FirstValue = double(Values[0]);
87   Объявляет — const double LastValue = double(Values.Last());
88   Если (InTime < FFrameTime(MinFrame))
90     Выбор ветви — switch (PreInfinityExtrap)
92       Ветка RCCE_CycleWithOffset
92         Вызывает Params.ComputePreValueOffset(FirstValue, LastValue)
92         Выходит из ближайшего цикла или switch — break;
93       Ветка RCCE_Oscillate
93         Вызывает Params.Oscillate(MinFrame.Value, MaxFrame.Value)
93         Выходит из ближайшего цикла или switch — break;
96   Иначе
96     Если (InTime > FFrameTime(MaxFrame))
98       Выбор ветви — switch (PostInfinityExtrap)
100         Ветка RCCE_CycleWithOffset
100           Вызывает Params.ComputePostValueOffset(FirstValue, LastValue)
100           Выходит из ближайшего цикла или switch — break;
101         Ветка RCCE_Oscillate
101           Вызывает Params.Oscillate(MinFrame.Value, MaxFrame.Value)
101           Выходит из ближайшего цикла или switch — break;
105   Объявляет — const int32 Index = FMath::Max(0, Algo::UpperBound(Times, Params.Time)-1);
106   Записывает в OutValue значение Values[Index] + (uint8)(Params.ValueOffset + 0.5)
107   Возвращает true
109 Иначе
109   Если (bHasDefaultValue)
111     Записывает в OutValue значение DefaultValue
112     Возвращает true
115 Возвращает false
```

<a id="sym-1467259"></a>

## FMovieSceneByteChannel::GetKeys

Source/Runtime/MovieScene/Private/Channels/MovieSceneByteChannel.cpp, строка 118 · function

```
void FMovieSceneByteChannel::GetKeys(const TRange<FFrameNumber> & WithinRange,TArray<FFrameNumber> * OutKeyTimes,TArray<FKeyHandle> * OutKeyHandles)
```

AST · строки 118–121

```
120 Вызывает GetData().GetKeys(WithinRange, OutKeyTimes, OutKeyHandles)
```

<a id="sym-1467260"></a>

## FMovieSceneByteChannel::GetKeyTimes

Source/Runtime/MovieScene/Private/Channels/MovieSceneByteChannel.cpp, строка 123 · function

```
void FMovieSceneByteChannel::GetKeyTimes(TArrayView<const FKeyHandle> InHandles,TArrayView<FFrameNumber> OutKeyTimes)
```

AST · строки 123–126

```
125 Вызывает GetData().GetKeyTimes(InHandles, OutKeyTimes)
```

<a id="sym-1467261"></a>

## FMovieSceneByteChannel::SetKeyTimes

Source/Runtime/MovieScene/Private/Channels/MovieSceneByteChannel.cpp, строка 128 · function

```
void FMovieSceneByteChannel::SetKeyTimes(TArrayView<const FKeyHandle> InHandles,TArrayView<const FFrameNumber> InKeyTimes)
```

AST · строки 128–131

```
130 Вызывает GetData().SetKeyTimes(InHandles, InKeyTimes)
```

<a id="sym-1467262"></a>

## FMovieSceneByteChannel::DuplicateKeys

Source/Runtime/MovieScene/Private/Channels/MovieSceneByteChannel.cpp, строка 133 · function

```
void FMovieSceneByteChannel::DuplicateKeys(TArrayView<const FKeyHandle> InHandles,TArrayView<FKeyHandle> OutNewHandles)
```

AST · строки 133–136

```
135 Вызывает GetData().DuplicateKeys(InHandles, OutNewHandles)
```

<a id="sym-1467263"></a>

## FMovieSceneByteChannel::DeleteKeys

Source/Runtime/MovieScene/Private/Channels/MovieSceneByteChannel.cpp, строка 138 · function

```
void FMovieSceneByteChannel::DeleteKeys(TArrayView<const FKeyHandle> InHandles)
```

AST · строки 138–141

```
140 Вызывает GetData().DeleteKeys(InHandles)
```

<a id="sym-1467264"></a>

## FMovieSceneByteChannel::DeleteKeysFrom

Source/Runtime/MovieScene/Private/Channels/MovieSceneByteChannel.cpp, строка 143 · function

```
void FMovieSceneByteChannel::DeleteKeysFrom(FFrameNumber InTime,bool bDeleteKeysBefore)
```

AST · строки 143–156

```
146 Если (GetData().GetTimes().Num() > 0)
148   Объявляет — uint8 Value = 0;
149   Если (Evaluate(InTime, Value))
151     Вызывает GetData().UpdateOrAddKey(InTime, Value)
155 Вызывает GetData().DeleteKeysFrom(InTime, bDeleteKeysBefore)
```

<a id="sym-1467265"></a>

## FMovieSceneByteChannel::RemapTimes

Source/Runtime/MovieScene/Private/Channels/MovieSceneByteChannel.cpp, строка 158 · function

```
void FMovieSceneByteChannel::RemapTimes(const UE::MovieScene::IRetimingInterface & Retimer)
```

AST · строки 158–161

```
160 Вызывает GetData().RemapTimes(Retimer)
```

<a id="sym-1467266"></a>

## FMovieSceneByteChannel::ComputeEffectiveRange

Source/Runtime/MovieScene/Private/Channels/MovieSceneByteChannel.cpp, строка 164 · function

```
TRange<FFrameNumber> FMovieSceneByteChannel::ComputeEffectiveRange() const
```

AST · строки 164–167

```
166 Возвращает GetData().GetTotalRange()
```

<a id="sym-1467267"></a>

## FMovieSceneByteChannel::GetNumKeys

Source/Runtime/MovieScene/Private/Channels/MovieSceneByteChannel.cpp, строка 169 · function

```
int32 FMovieSceneByteChannel::GetNumKeys() const
```

Возвращает результат Times.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 169–172

```
171 Возвращает Times.Num()
```

<a id="sym-1467268"></a>

## FMovieSceneByteChannel::Reset

Source/Runtime/MovieScene/Private/Channels/MovieSceneByteChannel.cpp, строка 174 · function

```
void FMovieSceneByteChannel::Reset()
```

AST · строки 174–180

```
176 Вызывает Times.Reset()
177 Вызывает Values.Reset()
178 Вызывает KeyHandles.Reset()
179 Записывает в bHasDefaultValue значение false
```

<a id="sym-1467269"></a>

## FMovieSceneByteChannel::Optimize

Source/Runtime/MovieScene/Private/Channels/MovieSceneByteChannel.cpp, строка 182 · function

```
void FMovieSceneByteChannel::Optimize(const FKeyDataOptimizationParams & InParameters)
```

Передаёт управление UE::MovieScene::Optimize с аргументами this, InParameters. Сам вызов записан как отдельная инструкция.

AST · строки 182–185

```
184 Вызывает UE::MovieScene::Optimize(this, InParameters)
```

<a id="sym-1467270"></a>

## FMovieSceneByteChannel::Offset

Source/Runtime/MovieScene/Private/Channels/MovieSceneByteChannel.cpp, строка 187 · function

```
void FMovieSceneByteChannel::Offset(FFrameNumber DeltaPosition)
```

AST · строки 187–190

```
189 Вызывает GetData().Offset(DeltaPosition)
```

<a id="sym-1467271"></a>

## FMovieSceneByteChannel::ClearDefault

Source/Runtime/MovieScene/Private/Channels/MovieSceneByteChannel.cpp, строка 192 · function

```
void FMovieSceneByteChannel::ClearDefault()
```

Выполняет присваивание bHasDefaultValue из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 192–195

```
194 Записывает в bHasDefaultValue значение false
```

<a id="sym-1467272"></a>

## FMovieSceneChannel::GetKeyTime

Source/Runtime/MovieScene/Private/Channels/MovieSceneChannel.cpp, строка 9 · function

```
void FMovieSceneChannel::GetKeyTime(const FKeyHandle InHandle,FFrameNumber & OutKeyTime)
```

AST · строки 9–12

```
11 Вызывает GetKeyTimes(MakeArrayView(&InHandle, 1), MakeArrayView(&OutKeyTime, 1))
```

<a id="sym-1467273"></a>

## FMovieSceneChannel::SetKeyTime

Source/Runtime/MovieScene/Private/Channels/MovieSceneChannel.cpp, строка 14 · function

```
void FMovieSceneChannel::SetKeyTime(const FKeyHandle InHandle,const FFrameNumber InKeyTime)
```

AST · строки 14–17

```
16 Вызывает SetKeyTimes(MakeArrayView(&InHandle, 1), MakeArrayView(&InKeyTime, 1))
```

<a id="sym-1467274"></a>

## FMovieSceneChannel::ChangeFrameResolution

Source/Runtime/MovieScene/Private/Channels/MovieSceneChannel.cpp, строка 19 · function

```
void FMovieSceneChannel::ChangeFrameResolution(FFrameRate SourceRate,FFrameRate DestinationRate)
```

Передаёт управление RemapTimes с аргументами UE::MovieScene::FFrameRateRetiming{ SourceRate, DestinationRate }. Сам вызов записан как отдельная инструкция.

AST · строки 19–22

```
21 Вызывает RemapTimes(UE::MovieScene::FFrameRateRetiming{ SourceRate, DestinationRate })
```

<a id="sym-1467275"></a>

## UE::MovieScene::EvaluateTime

Source/Runtime/MovieScene/Private/Channels/MovieSceneChannelData.cpp, строка 13 · function

```
void UE::MovieScene::EvaluateTime(TArrayView<const FFrameNumber> InTimes,FFrameTime InTime,int32 & OutIndex1,int32 & OutIndex2)
```

AST · строки 13–20

```
15 Объявляет — const int32 Index2 = Algo::UpperBound(InTimes, InTime.FrameNumber);
16 Объявляет — const int32 Index1 = Index2 - 1;
18 Записывает в OutIndex1 значение Index1 >= 0 ? Index1 : INDEX_NONE
19 Записывает в OutIndex2 значение Index2 < InTimes.Num() ? Index2 : INDEX_NONE
```

<a id="sym-1467276"></a>

## UE::MovieScene::EvaluateTime

Source/Runtime/MovieScene/Private/Channels/MovieSceneChannelData.cpp, строка 22 · function

```
void UE::MovieScene::EvaluateTime(TArrayView<const FFrameNumber> InTimes,FFrameTime InTime,int32 & OutIndex1,int32 & OutIndex2,double & OutInterp)
```

AST · строки 22–42

```
24 Объявляет — const int32 Index2 = Algo::UpperBound(InTimes, InTime.FrameNumber);
25 Объявляет — const int32 Index1 = Index2 - 1;
27 Записывает в OutIndex1 значение Index1 >= 0 ? Index1 : INDEX_NONE
28 Записывает в OutIndex2 значение Index2 < InTimes.Num() ? Index2 : INDEX_NONE
30 Если (Index1 >= 0 && Index2 < InTimes.Num())
33   Объявляет — const int32 Time1 = InTimes[Index1].Value, Time2 = InTimes[Index2].Value;
34   Объявляет — const int32 Difference = Time2 - Time1;
36   Записывает в OutInterp значение (InTime.AsDecimal() - Time1) / double(Difference)
38 Иначе
40   Записывает в OutInterp значение 0.f
```

<a id="sym-1467277"></a>

## UE::MovieScene::FindRange

Source/Runtime/MovieScene/Private/Channels/MovieSceneChannelData.cpp, строка 44 · function

```
void UE::MovieScene::FindRange(TArrayView<const FFrameNumber> InTimes,FFrameNumber PredicateTime,FFrameNumber InTolerance,int32 MaxNum,int32 & OutMin,int32 & OutMax)
```

AST · строки 44–90

```
46 Объявляет — const int32 LowerBound = Algo::LowerBound(InTimes, PredicateTime);
48 Объявляет — int32 MinIndex = LowerBound, MaxIndex = LowerBound;
49 Объявляет — int32 FwdIndex = LowerBound, BwdIndex = LowerBound-1;
51 Цикл — for (;MaxIndex - MinIndex < MaxNum;)
53   Объявляет — const bool bConsiderFwdIndex = FwdIndex < InTimes.Num() && FMath::Abs(InTimes[FwdIndex] - PredicateTime) <= InTolerance;
54   Объявляет — const bool bConsiderBwdIndex = BwdIndex >= 0 && FMath::Abs(InTimes[BwdIndex] - PredicateTime) <= InTolerance;
56   Если (bConsiderFwdIndex && bConsiderBwdIndex)
58     Объявляет — const FFrameNumber FwdDifference = FMath::Abs(PredicateTime - InTimes[FwdIndex]);
59     Объявляет — const FFrameNumber BwdDifference = FMath::Abs(PredicateTime - InTimes[BwdIndex]);
61     Если (FwdDifference < BwdDifference)
63       Записывает в MaxIndex значение ++FwdIndex
65     Иначе
67       Записывает в MinIndex значение BwdIndex--
70   Иначе
70     Если (bConsiderFwdIndex)
72       Записывает в MaxIndex значение ++FwdIndex
74       Записывает в BwdIndex значение INDEX_NONE
76     Иначе
76       Если (bConsiderBwdIndex)
78         Записывает в MinIndex значение BwdIndex--
80         Записывает в FwdIndex значение InTimes.Num()
82       Иначе
84         Выходит из ближайшего цикла или switch — break;
88 Записывает в OutMin значение MinIndex
89 Записывает в OutMax значение MaxIndex
```

<a id="sym-1467278"></a>

## FMovieSceneChannelData::FMovieSceneChannelData

Source/Runtime/MovieScene/Private/Channels/MovieSceneChannelData.cpp, строка 95 · function

```
FMovieSceneChannelData::FMovieSceneChannelData(FMovieSceneChannel * InChannel,TArray<FFrameNumber> * InTimes,FKeyHandleLookupTable * InKeyHandles)
```

AST · строки 95–97

```
96 Инициализирует — : Times(InTimes), KeyHandles(InKeyHandles), OwningChannel(InChannel)
97 Пустое тело функции.
```

<a id="sym-1467279"></a>

## FMovieSceneChannelData::FMovieSceneChannelData

Source/Runtime/MovieScene/Private/Channels/MovieSceneChannelData.cpp, строка 99 · function

```
FMovieSceneChannelData::FMovieSceneChannelData(TArray<FFrameNumber> * InTimes,FKeyHandleLookupTable * InKeyHandles,FMovieSceneChannel * InChannel)
```

AST · строки 99–101

```
100 Инициализирует — : Times(InTimes), KeyHandles(InKeyHandles), OwningChannel(InChannel)
101 Пустое тело функции.
```

<a id="sym-1467280"></a>

## FMovieSceneChannelData::GetHandle

Source/Runtime/MovieScene/Private/Channels/MovieSceneChannelData.cpp, строка 103 · function

```
FKeyHandle FMovieSceneChannelData::GetHandle(int32 Index)
```

AST · строки 103–108

```
105 Вызывает check(Times->IsValidIndex(Index))
106 Вызывает ensureMsgf(KeyHandles, TEXT("This channel does not contain key handles"))
107 Возвращает KeyHandles ? KeyHandles->FindOrAddKeyHandle(Index) : FKeyHandle::Invalid()
```

<a id="sym-1467281"></a>

## FMovieSceneChannelData::GetIndex

Source/Runtime/MovieScene/Private/Channels/MovieSceneChannelData.cpp, строка 110 · function

```
int32 FMovieSceneChannelData::GetIndex(FKeyHandle Handle)
```

AST · строки 110–114

```
112 Вызывает ensureMsgf(KeyHandles, TEXT("This channel does not contain key handles"))
113 Возвращает KeyHandles ? KeyHandles->GetIndex(Handle) : INDEX_NONE
```

<a id="sym-1467282"></a>

## FMovieSceneChannelData::FindKey

Source/Runtime/MovieScene/Private/Channels/MovieSceneChannelData.cpp, строка 116 · function

```
int32 FMovieSceneChannelData::FindKey(FFrameNumber InTime,FFrameNumber InTolerance)
```

AST · строки 116–126

```
118 Объявляет — int32 MinIndex = 0, MaxIndex = 0;
119 Вызывает UE::MovieScene::FindRange(*Times, InTime, InTolerance, 1, MinIndex, MaxIndex)
120 Если (Times->IsValidIndex(MinIndex) && FMath::Abs((*Times)[MinIndex] - InTime) <= InTolerance)
122   Возвращает MinIndex
125 Возвращает INDEX_NONE
```

<a id="sym-1467283"></a>

## FMovieSceneChannelData::FindKeys

Source/Runtime/MovieScene/Private/Channels/MovieSceneChannelData.cpp, строка 128 · function

```
void FMovieSceneChannelData::FindKeys(FFrameNumber InTime,int32 MaxNum,int32 & OutMinIndex,int32 & OutMaxIndex,int32 InTolerance)
```

Передаёт управление UE::MovieScene::FindRange с аргументами *Times, InTime, InTolerance, MaxNum, OutMinIndex, OutMaxIndex. Сам вызов записан как отдельная инструкция.

AST · строки 128–131

```
130 Вызывает UE::MovieScene::FindRange(*Times, InTime, InTolerance, MaxNum, OutMinIndex, OutMaxIndex)
```

<a id="sym-1467284"></a>

## FMovieSceneChannelData::AddKeyInternal

Source/Runtime/MovieScene/Private/Channels/MovieSceneChannelData.cpp, строка 133 · function

```
int32 FMovieSceneChannelData::AddKeyInternal(FFrameNumber InTime)
```

AST · строки 133–143

```
135 Объявляет — const int32 InsertIndex = Algo::UpperBound(*Times, InTime);
137 Вызывает Times->Insert(InTime, InsertIndex)
138 Если (KeyHandles)
140   Вызывает KeyHandles->AllocateHandle(InsertIndex)
142 Возвращает InsertIndex
```

<a id="sym-1467285"></a>

## FMovieSceneChannelData::ReplaceKeyHandlesInternal

Source/Runtime/MovieScene/Private/Channels/MovieSceneChannelData.cpp, строка 145 · function

```
void FMovieSceneChannelData::ReplaceKeyHandlesInternal(TConstArrayView<int32> KeyIndices,TConstArrayView<FKeyHandle> NewHandles)
```

AST · строки 145–155

```
147 Если (ensureMsgf(KeyHandles, TEXT("This channel does not contain key handles")) && ensure(KeyIndices.Num() == NewHandles.Num()))
150   Цикл — for (int32 Index = 0; Index < KeyIndices.Num(); ++Index)
152     Вызывает KeyHandles->ReplaceHandle(KeyIndices[Index], NewHandles[Index])
```

<a id="sym-1467286"></a>

## FMovieSceneChannelData::MoveKeyInternal

Source/Runtime/MovieScene/Private/Channels/MovieSceneChannelData.cpp, строка 157 · function

```
int32 FMovieSceneChannelData::MoveKeyInternal(int32 KeyIndex,FFrameNumber InNewTime)
```

AST · строки 157–198

```
159 Вызывает check(Times->IsValidIndex(KeyIndex))
160 Объявляет — FFrameNumber OldTime = (*Times)[KeyIndex];
161 Объявляет — int32 NewIndex = Algo::LowerBound(*Times, InNewTime);
162 Если (NewIndex < KeyIndex || NewIndex > KeyIndex+1)
165   Если (NewIndex > KeyIndex)
167     Операция — --NewIndex
172   Вызывает Times->RemoveAt(KeyIndex, EAllowShrinking::No)
173   Вызывает Times->Insert(InNewTime, NewIndex)
175   Если (KeyHandles)
177     Вызывает KeyHandles->MoveHandle(KeyIndex, NewIndex)
179   Если (OwningChannel && OwningChannel->OnKeyMovedEvent().IsBound())
181     Объявляет — TArray<FKeyMoveEventItem> Items;
182     Вызывает Items.Add(FKeyMoveEventItem(KeyIndex, OldTime, NewIndex,InNewTime))
183     Вызывает OwningChannel->OnKeyMovedEvent().Broadcast(OwningChannel, Items)
185   Возвращает NewIndex
187 Иначе
189   Если (OwningChannel && OwningChannel->OnKeyMovedEvent().IsBound())
191     Объявляет — TArray<FKeyMoveEventItem> Items;
192     Вызывает Items.Add(FKeyMoveEventItem(KeyIndex, OldTime, KeyIndex, InNewTime))
193     Вызывает OwningChannel->OnKeyMovedEvent().Broadcast(OwningChannel, Items)
195   Записывает в (*Times)[KeyIndex] значение InNewTime
196   Возвращает KeyIndex
```

<a id="sym-1467287"></a>

## FMovieSceneChannelData::GetTotalRange

Source/Runtime/MovieScene/Private/Channels/MovieSceneChannelData.cpp, строка 201 · function

```
TRange<FFrameNumber> FMovieSceneChannelData::GetTotalRange() const
```

AST · строки 201–204

```
203 Возвращает Times->Num() ? TRange<FFrameNumber>((*Times)[0], TRangeBound<FFrameNumber>::Inclusive((*Times)[Times->Num()-1])) : TRange<FFrameNumber>::Empty()
```

<a id="sym-1467288"></a>

## FMovieSceneChannelData::ChangeFrameResolution

Source/Runtime/MovieScene/Private/Channels/MovieSceneChannelData.cpp, строка 206 · function

```
void FMovieSceneChannelData::ChangeFrameResolution(FFrameRate SourceRate,FFrameRate DestinationRate)
```

AST · строки 206–212

```
208 Цикл — for (int32 Index = 0; Index < Times->Num(); ++Index)
210   Записывает в (*Times)[Index] значение ConvertFrameTime((*Times)[Index], SourceRate, DestinationRate).RoundToFrame()
```

<a id="sym-1467289"></a>

## FMovieSceneChannelData::GetKeys

Source/Runtime/MovieScene/Private/Channels/MovieSceneChannelData.cpp, строка 214 · function

```
void FMovieSceneChannelData::GetKeys(const TRange<FFrameNumber> & WithinRange,TArray<FFrameNumber> * OutKeyTimes,TArray<FKeyHandle> * OutKeyHandles)
```

AST · строки 214–243

```
216 Если (!Times->Num())
218   Завершает вызов без значения
221 Объявляет — const int32 FirstIndex = WithinRange.GetLowerBound().IsClosed() ? Algo::LowerBound(*Times, WithinRange.GetLowerBoundValue()) : 0;
222 Объявляет — const int32 LastIndex = WithinRange.GetUpperBound().IsClosed() ? Algo::UpperBound(*Times, WithinRange.GetUpperBoundValue()) : Times->Num();
224 Объявляет — const int32 NumInRange = LastIndex - FirstIndex;
225 Если (NumInRange > 0)
227   Если (OutKeyTimes)
229     Вызывает OutKeyTimes->Reserve(OutKeyTimes->Num() + NumInRange)
230     Вызывает OutKeyTimes->Append(&(*Times)[FirstIndex], NumInRange)
233   Если (OutKeyHandles)
235     Вызывает OutKeyHandles->Reserve(OutKeyHandles->Num() + NumInRange)
237     Цикл — for (int32 Index = FirstIndex; Index < LastIndex; ++Index)
239       Вызывает OutKeyHandles->Add(GetHandle(Index))
```

<a id="sym-1467290"></a>

## FMovieSceneChannelData::GetKeyTimes

Source/Runtime/MovieScene/Private/Channels/MovieSceneChannelData.cpp, строка 245 · function

```
void FMovieSceneChannelData::GetKeyTimes(TArrayView<const FKeyHandle> InHandles,TArrayView<FFrameNumber> OutKeyTimes)
```

AST · строки 245–257

```
247 Вызывает check(InHandles.Num() == OutKeyTimes.Num())
249 Цикл — for (int32 Index = 0; Index < InHandles.Num(); ++Index)
251   Объявляет — const int32 KeyIndex = GetIndex(InHandles[Index]);
252   Если (Times->IsValidIndex(KeyIndex))
254     Записывает в OutKeyTimes[Index] значение (*Times)[KeyIndex]
```

<a id="sym-1467291"></a>

## FMovieSceneChannelData::Offset

Source/Runtime/MovieScene/Private/Channels/MovieSceneChannelData.cpp, строка 259 · function

```
void FMovieSceneChannelData::Offset(FFrameNumber DeltaTime)
```

AST · строки 259–283

```
261 Если (OwningChannel == nullptr || OwningChannel->OnKeyMovedEvent().IsBound() == false)
263   Перебор — for (FFrameNumber& Time : *Times)
265     Обновляет Time операцией += с DeltaTime
268 Иначе
270   Объявляет — TArray<FKeyMoveEventItem> Items;
271   Цикл — for (int32 Index = 0; Index < Times->Num(); ++Index)
273     Объявляет — const FFrameNumber OldTime = (*Times)[Index];
274     Объявляет — FFrameNumber NewTime = OldTime + DeltaTime;
275     Вызывает Items.Add(FKeyMoveEventItem(Index, OldTime, Index, NewTime))
276     Записывает в (*Times)[Index] значение NewTime
278   Вызывает OwningChannel->OnKeyMovedEvent().Broadcast(OwningChannel, Items)
```

<a id="sym-1467292"></a>

## FMovieSceneChannelMetaData::FMovieSceneChannelMetaData

Source/Runtime/MovieScene/Private/Channels/MovieSceneChannelEditorData.cpp, строка 25 · function

```
FMovieSceneChannelMetaData::FMovieSceneChannelMetaData()
```

AST · строки 25–37

```
26 Инициализирует — : bEnabled(true) , bCanCollapseToTrack(true) , bRelativeToSection(false) , SortOrder(0) , bCanBeKeyed(true) , bSortEmptyGroupsLast(true) , bInvertValue(false) , bCanPreserveRatio(false) , bPreserveRatio(false) , Name(NAME_None) , KeyOffset(0)
37 Пустое тело функции.
```

<a id="sym-1467293"></a>

## FMovieSceneChannelMetaData::FMovieSceneChannelMetaData

Source/Runtime/MovieScene/Private/Channels/MovieSceneChannelEditorData.cpp, строка 39 · function

```
FMovieSceneChannelMetaData::FMovieSceneChannelMetaData(FName InName,FText InDisplayText,FText InGroup,bool bInEnabled)
```

AST · строки 39–53

```
40 Инициализирует — : bEnabled(bInEnabled) , bCanCollapseToTrack(true) , bRelativeToSection(false) , SortOrder(0) , bCanBeKeyed(true) , bSortEmptyGroupsLast(true) , bInvertValue(false) , bCanPreserveRatio(false) , bPreserveRatio(false) , Name(InName) , DisplayText(InDisplayText) , Group(InGroup) , KeyOffset(0)
53 Пустое тело функции.
```

<a id="sym-1467294"></a>

## FMovieSceneChannelMetaData::SetIdentifiers

Source/Runtime/MovieScene/Private/Channels/MovieSceneChannelEditorData.cpp, строка 55 · function

```
void FMovieSceneChannelMetaData::SetIdentifiers(FName InName,FText InDisplayText,FText InGroup)
```

AST · строки 55–60

```
57 Записывает в Group значение InGroup
58 Записывает в Name значение InName
59 Записывает в DisplayText значение InDisplayText
```

<a id="sym-1467295"></a>

## FMovieSceneChannelMetaData::GetPropertyMetaData

Source/Runtime/MovieScene/Private/Channels/MovieSceneChannelEditorData.cpp, строка 62 · function

```
FString FMovieSceneChannelMetaData::GetPropertyMetaData(const FName & InKey) const
```

Возвращает результат PropertyMetaData.FindRef с аргументами InKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–65

```
64 Возвращает PropertyMetaData.FindRef(InKey)
```

<a id="sym-1467296"></a>

## FMovieSceneChannelMetaData::GetOffsetTime

Source/Runtime/MovieScene/Private/Channels/MovieSceneChannelEditorData.cpp, строка 67 · function

```
FFrameNumber FMovieSceneChannelMetaData::GetOffsetTime(const UMovieSceneSection * InSection) const
```

AST · строки 67–73

```
69 Объявляет — FFrameNumber OffsetTime = (bRelativeToSection && InSection->HasStartFrame()) ? InSection->GetInclusiveStartFrame() : 0;
72 Возвращает OffsetTime + KeyOffset.Get()
```

<a id="sym-1467297"></a>

## FMovieSceneChannelHandle::FMovieSceneChannelHandle

Source/Runtime/MovieScene/Private/Channels/MovieSceneChannelHandle.cpp, строка 16 · function

```
FMovieSceneChannelHandle::FMovieSceneChannelHandle()
```

AST · строки 16–19

```
17 Инициализирует — : ChannelTypeName(NAME_None) , ChannelIndex(INDEX_NONE)
19 Пустое тело функции.
```

<a id="sym-1467298"></a>

## FMovieSceneChannelHandle::FMovieSceneChannelHandle

Source/Runtime/MovieScene/Private/Channels/MovieSceneChannelHandle.cpp, строка 21 · function

```
FMovieSceneChannelHandle::FMovieSceneChannelHandle(TWeakPtr<FMovieSceneChannelProxy> InWeakChannelProxy,FName InChannelTypeName,int32 InChannelIndex)
```

AST · строки 21–25

```
22 Инициализирует — : WeakChannelProxy(InWeakChannelProxy) , ChannelTypeName(InChannelTypeName) , ChannelIndex(InChannelIndex)
25 Пустое тело функции.
```

<a id="sym-1467299"></a>

## FMovieSceneChannelHandle::Get

Source/Runtime/MovieScene/Private/Channels/MovieSceneChannelHandle.cpp, строка 27 · function

```
FMovieSceneChannel * FMovieSceneChannelHandle::Get() const
```

AST · строки 27–44

```
29 Объявляет — TSharedPtr<FMovieSceneChannelProxy> PinnedProxy = WeakChannelProxy.Pin();
30 Если (PinnedProxy.IsValid())
32   Объявляет — const FMovieSceneChannelEntry* Entry = PinnedProxy->FindEntry(ChannelTypeName);
33   Если (Entry)
35     Объявляет — TArrayView<FMovieSceneChannel* const> Channels = Entry->GetChannels();
36     Если (ensureMsgf(Channels.IsValidIndex(ChannelIndex), TEXT("Channel handle created with an invalid index.")))
38       Возвращает Channels[ChannelIndex]
43 Возвращает nullptr
```

<a id="sym-1467300"></a>

## FMovieSceneChannelHandle::GetChannelTypeName

Source/Runtime/MovieScene/Private/Channels/MovieSceneChannelHandle.cpp, строка 46 · function

```
FName FMovieSceneChannelHandle::GetChannelTypeName() const
```

AST · строки 46–49

```
48 Возвращает ChannelTypeName
```

<a id="sym-1467301"></a>

## FMovieSceneChannelHandle::GetChannelIndex

Source/Runtime/MovieScene/Private/Channels/MovieSceneChannelHandle.cpp, строка 51 · function

```
int32 FMovieSceneChannelHandle::GetChannelIndex() const
```

AST · строки 51–54

```
53 Возвращает ChannelIndex
```

<a id="sym-1467302"></a>

## FMovieSceneChannelHandle::GetMetaData

Source/Runtime/MovieScene/Private/Channels/MovieSceneChannelHandle.cpp, строка 58 · function

```
const FMovieSceneChannelMetaData * FMovieSceneChannelHandle::GetMetaData() const
```

AST · строки 58–75

```
60 Объявляет — TSharedPtr<FMovieSceneChannelProxy> PinnedProxy = WeakChannelProxy.Pin();
61 Если (PinnedProxy.IsValid())
63   Объявляет — const FMovieSceneChannelEntry* Entry = PinnedProxy->FindEntry(ChannelTypeName);
64   Если (Entry)
66     Объявляет — TArrayView<const FMovieSceneChannelMetaData> MetaData = Entry->GetMetaData();
67     Если (ensureMsgf(MetaData.IsValidIndex(ChannelIndex), TEXT("Channel handle created with an invalid index.")))
69       Возвращает &MetaData[ChannelIndex]
74 Возвращает nullptr
```

<a id="sym-1467303"></a>

## FMovieSceneChannelHandle::GetExtendedEditorData

Source/Runtime/MovieScene/Private/Channels/MovieSceneChannelHandle.cpp, строка 77 · function

```
const void * FMovieSceneChannelHandle::GetExtendedEditorData() const
```

AST · строки 77–90

```
79 Объявляет — TSharedPtr<FMovieSceneChannelProxy> PinnedProxy = WeakChannelProxy.Pin();
80 Если (PinnedProxy.IsValid())
82   Объявляет — const FMovieSceneChannelEntry* Entry = PinnedProxy->FindEntry(ChannelTypeName);
83   Если (Entry)
85     Возвращает Entry->GetExtendedEditorData(ChannelIndex)
89 Возвращает nullptr
```

<a id="sym-1467304"></a>

## FMovieSceneChannelHandle::TrackChannelTypeNameInternal

Source/Runtime/MovieScene/Private/Channels/MovieSceneChannelHandle.cpp, строка 98 · function

```
void FMovieSceneChannelHandle::TrackChannelTypeNameInternal(UStruct * ChannelType)
```

AST · строки 98–105

```
100 Объявляет — FName ChannelName = ChannelType->GetFName();
101 Если (!UE::MovieScene::GChannelTypeNamesToClassTypes.Contains(ChannelName))
103   Вызывает UE::MovieScene::GChannelTypeNamesToClassTypes.Add(ChannelName, ChannelType)
```

<a id="sym-1467305"></a>

## FMovieSceneChannelHandle::GetChannelTypeByName

Source/Runtime/MovieScene/Private/Channels/MovieSceneChannelHandle.cpp, строка 106 · function

```
UStruct * FMovieSceneChannelHandle::GetChannelTypeByName(FName ChannelName)
```

AST · строки 106–109

```
108 Возвращает UE::MovieScene::GChannelTypeNamesToClassTypes.FindRef(ChannelName).Get()
```

<a id="sym-1467306"></a>

## FMovieSceneChannelHandle::IsCastValidInternal

Source/Runtime/MovieScene/Private/Channels/MovieSceneChannelHandle.cpp, строка 111 · function

```
bool FMovieSceneChannelHandle::IsCastValidInternal(UStruct * OtherType) const
```

AST · строки 111–122

```
113 Если (OtherType->GetFName() != ChannelTypeName)
115   Объявляет — UStruct* ThisType = GetChannelTypeByName(ChannelTypeName);
116   Если (!ThisType || !(ThisType->IsChildOf(OtherType) || OtherType->IsChildOf(ThisType)))
118     Возвращает false
121 Возвращает true
```

<a id="sym-1467307"></a>

## UMovieSceneChannelOverrideContainer::GetOverrideCandidates

Source/Runtime/MovieScene/Private/Channels/MovieSceneChannelOverrideContainer.cpp, строка 10 · function

```
void UMovieSceneChannelOverrideContainer::GetOverrideCandidates(FName InDefaultChannelTypeName,FOverrideCandidates & OutCandidates)
```

AST · строки 10–24

```
12 Цикл — for (TObjectIterator<UClass> ClassIterator; ClassIterator; ++ClassIterator)
14   Если (ClassIterator->IsChildOf(UMovieSceneChannelOverrideContainer::StaticClass()) && !ClassIterator->HasAnyClassFlags(CLASS_Abstract | CLASS_Deprecated | CLASS_NewerVersionExists))
17     Объявляет — const UMovieSceneChannelOverrideContainer* OverrideContainer = ClassIterator->GetDefaultObject<UMovieSceneChannelOverrideContainer>();
18     Если (OverrideContainer && OverrideContainer->SupportsOverride(InDefaultChannelTypeName))
20       Вызывает OutCandidates.Add(TSubclassOf<UMovieSceneChannelOverrideContainer>(*ClassIterator))
```

<a id="sym-1467308"></a>

## FMovieSceneChannelProxy::NumChannels

Source/Runtime/MovieScene/Private/Channels/MovieSceneChannelProxy.cpp, строка 7 · function

```
int32 FMovieSceneChannelProxy::NumChannels() const
```

AST · строки 7–15

```
9 Объявляет — int32 Num = 0;
10 Перебор — for (const FMovieSceneChannelEntry& Entry : Entries)
12   Обновляет Num операцией += с Entry.GetChannels().Num()
14 Возвращает Num
```

<a id="sym-1467309"></a>

## FMovieSceneChannelProxy::MakeHandle

Source/Runtime/MovieScene/Private/Channels/MovieSceneChannelProxy.cpp, строка 17 · function

```
FMovieSceneChannelHandle FMovieSceneChannelProxy::MakeHandle(FName ChannelTypeName,int32 Index)
```

AST · строки 17–21

```
19 Объявляет — TWeakPtr<FMovieSceneChannelProxy> WeakProxy = AsShared();
20 Возвращает FMovieSceneChannelHandle(WeakProxy, ChannelTypeName, Index)
```

<a id="sym-1467310"></a>

## FMovieSceneChannelProxy::FindEntry

Source/Runtime/MovieScene/Private/Channels/MovieSceneChannelProxy.cpp, строка 23 · function

```
const FMovieSceneChannelEntry * FMovieSceneChannelProxy::FindEntry(FName ChannelTypeName) const
```

AST · строки 23–33

```
25 Объявляет — const int32 ChannelTypeIndex = Algo::BinarySearchBy(Entries, ChannelTypeName, &FMovieSceneChannelEntry::ChannelTypeName, FNameLexicalLess());
27 Если (ChannelTypeIndex != INDEX_NONE)
29   Возвращает &Entries[ChannelTypeIndex]
32 Возвращает nullptr
```

<a id="sym-1467311"></a>

## FMovieSceneChannelProxy::FindIndex

Source/Runtime/MovieScene/Private/Channels/MovieSceneChannelProxy.cpp, строка 35 · function

```
int32 FMovieSceneChannelProxy::FindIndex(FName ChannelTypeName,const FMovieSceneChannel * ChannelPtr) const
```

AST · строки 35–44

```
37 Объявляет — const FMovieSceneChannelEntry* FoundEntry = FindEntry(ChannelTypeName);
38 Если (FoundEntry)
40   Возвращает FoundEntry->GetChannels().IndexOfByKey(ChannelPtr)
43 Возвращает INDEX_NONE
```

<a id="sym-1467312"></a>

## FMovieSceneChannelProxy::GetChannel

Source/Runtime/MovieScene/Private/Channels/MovieSceneChannelProxy.cpp, строка 46 · function

```
FMovieSceneChannel * FMovieSceneChannelProxy::GetChannel(FName ChannelTypeName,int32 ChannelIndex) const
```

AST · строки 46–54

```
48 Если (const FMovieSceneChannelEntry* Entry = FindEntry(ChannelTypeName))
50   Объявляет — TArrayView<FMovieSceneChannel* const> Channels = Entry->GetChannels();
51   Возвращает Channels.IsValidIndex(ChannelIndex) ? Channels[ChannelIndex] : nullptr
53 Возвращает nullptr
```

<a id="sym-1467313"></a>

## FMovieSceneChannelProxy::EnsureHandlesByNamePopulated

Source/Runtime/MovieScene/Private/Channels/MovieSceneChannelProxy.cpp, строка 58 · function

```
void FMovieSceneChannelProxy::EnsureHandlesByNamePopulated() const
```

AST · строки 58–80

```
60 Если (bHandlesByNamePopulated)
62   Завершает вызов без значения
65 Записывает в bHandlesByNamePopulated значение true
66 Вызывает HandlesByName.Empty()
68 Объявляет — TWeakPtr<FMovieSceneChannelProxy> WeakNonConstThis = const_cast<FMovieSceneChannelProxy*>(this)->AsShared();
70 Перебор — for (const FMovieSceneChannelEntry& Entry : Entries)
72   Объявляет — const FName ChannelTypeName = Entry.GetChannelTypeName();
73   Объявляет — TArrayView<const FMovieSceneChannelMetaData> ChannelMetaDatas = Entry.GetMetaData();
74   Цикл — for (int32 Index = 0; Index < ChannelMetaDatas.Num(); ++Index)
76     Объявляет — const FMovieSceneChannelMetaData& ChannelMetaData = ChannelMetaDatas[Index];
77     Вызывает HandlesByName.Add(ChannelMetaData.Name, FMovieSceneChannelHandle(WeakNonConstThis, ChannelTypeName, Index))
```

<a id="sym-1467314"></a>

## FMovieSceneChannelProxy::GetChannelByName

Source/Runtime/MovieScene/Private/Channels/MovieSceneChannelProxy.cpp, строка 82 · function

```
FMovieSceneChannelHandle FMovieSceneChannelProxy::GetChannelByName(FName ChannelName) const
```

AST · строки 82–90

```
84 Вызывает EnsureHandlesByNamePopulated()
85 Если (const FMovieSceneChannelHandle* Handle = HandlesByName.Find(ChannelName))
87   Возвращает *Handle
89 Возвращает FMovieSceneChannelHandle()
```

<a id="sym-1467315"></a>

## FMovieSceneTangentData::Serialize

Source/Runtime/MovieScene/Private/Channels/MovieSceneCurveChannelCommon.cpp, строка 10 · function

```
bool FMovieSceneTangentData::Serialize(FArchive & Ar)
```

AST · строки 10–36

```
12 Вызывает Ar.UsingCustomVersion(FSequencerObjectVersion::GUID)
13 Если (Ar.CustomVer(FSequencerObjectVersion::GUID) < FSequencerObjectVersion::SerializeFloatChannel)
15   Возвращает false
18 Если (Ar.CustomVer(FSequencerObjectVersion::GUID) < FSequencerObjectVersion::SerializeFloatChannelCompletely)
20   Операция — Ar << ArriveTangent
21   Операция — Ar << LeaveTangent
22   Операция — Ar << TangentWeightMode
23   Операция — Ar << ArriveTangentWeight
24   Операция — Ar << LeaveTangentWeight
26 Иначе
28   Операция — Ar << ArriveTangent
29   Операция — Ar << LeaveTangent
30   Операция — Ar << ArriveTangentWeight
31   Операция — Ar << LeaveTangentWeight
32   Операция — Ar << TangentWeightMode
35 Возвращает true
```

<a id="sym-1467316"></a>

## FMovieSceneTangentData::operator ==

Source/Runtime/MovieScene/Private/Channels/MovieSceneCurveChannelCommon.cpp, строка 38 · function

```
bool FMovieSceneTangentData::operator ==(const FMovieSceneTangentData & TangentData) const
```

AST · строки 38–41

```
40 Возвращает (ArriveTangent == TangentData.ArriveTangent) && (LeaveTangent == TangentData.LeaveTangent) && (TangentWeightMode == TangentData.TangentWeightMode) && (ArriveTangentWeight == TangentData.ArriveTangentWeight) && (LeaveTangentWeight == TangentData.LeaveTangentWeight)
```

<a id="sym-1467317"></a>

## FMovieSceneTangentData::operator !=

Source/Runtime/MovieScene/Private/Channels/MovieSceneCurveChannelCommon.cpp, строка 43 · function

```
bool FMovieSceneTangentData::operator !=(const FMovieSceneTangentData & Other) const
```

AST · строки 43–46

```
45 Возвращает !(*this == Other)
```

<a id="sym-1467318"></a>

## UE::MovieScene::EvalForTwoKeys

Source/Runtime/MovieScene/Private/Channels/MovieSceneCurveChannelImpl.cpp, строка 42 · function

```
ChannelType::CurveValueType UE::MovieScene::EvalForTwoKeys(const typename ChannelType::ChannelValueType & Key1,FFrameNumber Key1Time,const typename ChannelType::ChannelValueType & Key2,FFrameNumber Key2Time,FFrameNumber InTime,FFrameRate DisplayRate)
```

AST · строки 42–89

```
48 Операция — using CurveValueType = typename ChannelType::CurveValueType;
50 Объявляет — double DecimalRate = DisplayRate.AsDecimal();
52 Объявляет — double Diff = (double)(Key2Time - Key1Time).Value;
53 Обновляет Diff операцией /= с DecimalRate
54 Объявляет — const int CheckBothLinear = GSequencerLinearCubicInterpolation;
56 Если (Diff > 0)
58   Если (Key1.InterpMode != RCIM_Constant)
60     Объявляет — const double Alpha = ((double)(InTime - Key1Time).Value / DecimalRate) / Diff;
61     Объявляет — const CurveValueType P0 = Key1.Value;
62     Объявляет — const CurveValueType P3 = Key2.Value;
64     Если (Key1.InterpMode == RCIM_Linear && (!CheckBothLinear || Key2.InterpMode != RCIM_Cubic))
66       Возвращает FMath::Lerp(P0, P3, Alpha)
68     Иначе
70       Объявляет — double LeaveTangent = Key1.Tangent.LeaveTangent * DecimalRate;
71       Объявляет — double ArriveTangent = Key2.Tangent.ArriveTangent * DecimalRate;
73       Объявляет — const double OneThird = 1.0 / 3.0;
74       Объявляет — const CurveValueType P1 = P0 + (LeaveTangent * Diff * OneThird);
75       Объявляет — const CurveValueType P2 = P3 - (ArriveTangent * Diff * OneThird);
77       Возвращает UE::Curves::BezierInterp(P0, P1, P2, P3, Alpha)
80   Иначе
82     Возвращает InTime < Key2Time ? Key1.Value : Key2.Value
85 Иначе
87   Возвращает Key1.Value
```

<a id="sym-1467319"></a>

## UE::MovieScene::CycleTime

Source/Runtime/MovieScene/Private/Channels/MovieSceneCurveChannelImpl.cpp, строка 91 · function

```
FCycleParams UE::MovieScene::CycleTime(FFrameNumber MinFrame,FFrameNumber MaxFrame,FFrameTime InTime)
```

AST · строки 91–123

```
93 Объявляет — int64 Duration = int64(MaxFrame.Value) - int64(MinFrame.Value);
94 Если (Duration > MAX_int32)
96   Возвращает FCycleParams(InTime, 0)
99 Объявляет — FCycleParams Params(InTime, static_cast<int32>(Duration));
100 Если (Params.Duration == 0)
102   Записывает в Params.Time значение MaxFrame
103   Записывает в Params.CycleCount значение 0
105 Иначе
105   Если (InTime < MinFrame)
107     Объявляет — const int64 CycleCount = (int64(MaxFrame.Value) - int64(InTime.FrameNumber.Value)) / Params.Duration;
109     Записывает в Params.CycleCount значение static_cast<int32>(-CycleCount)
110     Записывает в Params.Time значение InTime
111     Записывает в Params.Time.FrameNumber.Value значение static_cast<int32>(int64(Params.Time.FrameNumber.Value) + int64(Params.Duration)*CycleCount)
113   Иначе
113     Если (InTime > MaxFrame)
115       Объявляет — const int64 CycleCount = (int64(InTime.FrameNumber.Value) - int64(MinFrame.Value)) / Params.Duration;
117       Записывает в Params.CycleCount значение static_cast<int32>(CycleCount)
118       Записывает в Params.Time значение InTime
119       Записывает в Params.Time.FrameNumber.Value значение static_cast<int32>(int64(Params.Time.FrameNumber.Value) - int64(Params.Duration) * CycleCount)
122 Возвращает Params
```

<a id="sym-1467320"></a>

## TMovieSceneCurveChannelImpl::Set

Source/Runtime/MovieScene/Private/Channels/MovieSceneCurveChannelImpl.cpp, строка 130 · function

```
void TMovieSceneCurveChannelImpl::Set(ChannelType * InChannel,TArray<FFrameNumber> InTimes,TArray<ChannelValueType> InValues)
```

AST · строки 130–142

```
132 Вызывает check(InTimes.Num() == InValues.Num())
134 Записывает в InChannel->Times значение MoveTemp(InTimes)
135 Записывает в InChannel->Values значение MoveTemp(InValues)
137 Вызывает InChannel->KeyHandles.Reset()
138 Цикл — for (int32 Index = 0; Index < InChannel->Times.Num(); ++Index)
140   Вызывает InChannel->KeyHandles.AllocateHandle(Index)
```

<a id="sym-1467321"></a>

## TMovieSceneCurveChannelImpl::InsertKeyInternal

Source/Runtime/MovieScene/Private/Channels/MovieSceneCurveChannelImpl.cpp, строка 145 · function

```
int32 TMovieSceneCurveChannelImpl::InsertKeyInternal(ChannelType * InChannel,FFrameNumber InTime)
```

AST · строки 145–155

```
147 Объявляет — const int32 InsertIndex = Algo::UpperBound(InChannel->Times, InTime);
149 Вызывает InChannel->Times.Insert(InTime, InsertIndex)
150 Вызывает InChannel->Values.Insert(ChannelValueType(), InsertIndex)
152 Вызывает InChannel->KeyHandles.AllocateHandle(InsertIndex)
154 Возвращает InsertIndex
```

<a id="sym-1467322"></a>

## TMovieSceneCurveChannelImpl::AddConstantKey

Source/Runtime/MovieScene/Private/Channels/MovieSceneCurveChannelImpl.cpp, строка 158 · function

```
int32 TMovieSceneCurveChannelImpl::AddConstantKey(ChannelType * InChannel,FFrameNumber InTime,CurveValueType InValue)
```

AST · строки 158–169

```
160 Объявляет — const int32 Index = InsertKeyInternal(InChannel, InTime);
162 Объявляет — ChannelValueType& Value = InChannel->Values[Index];
163 Записывает в Value.Value значение InValue
164 Записывает в Value.InterpMode значение RCIM_Constant
166 Вызывает AutoSetTangents(InChannel)
168 Возвращает Index
```

<a id="sym-1467323"></a>

## TMovieSceneCurveChannelImpl::AddLinearKey

Source/Runtime/MovieScene/Private/Channels/MovieSceneCurveChannelImpl.cpp, строка 172 · function

```
int32 TMovieSceneCurveChannelImpl::AddLinearKey(ChannelType * InChannel,FFrameNumber InTime,CurveValueType InValue)
```

AST · строки 172–183

```
174 Объявляет — const int32 Index = InsertKeyInternal(InChannel, InTime);
176 Объявляет — ChannelValueType& Value = InChannel->Values[Index];
177 Записывает в Value.Value значение InValue
178 Записывает в Value.InterpMode значение RCIM_Linear
180 Вызывает AutoSetTangents(InChannel)
182 Возвращает Index
```

<a id="sym-1467324"></a>

## TMovieSceneCurveChannelImpl::AddCubicKey

Source/Runtime/MovieScene/Private/Channels/MovieSceneCurveChannelImpl.cpp, строка 186 · function

```
int32 TMovieSceneCurveChannelImpl::AddCubicKey(ChannelType * InChannel,FFrameNumber InTime,CurveValueType InValue,ERichCurveTangentMode TangentMode,const FMovieSceneTangentData & Tangent)
```

AST · строки 186–199

```
188 Объявляет — const int32 Index = InsertKeyInternal(InChannel, InTime);
190 Объявляет — ChannelValueType& Value = InChannel->Values[Index];
191 Записывает в Value.Value значение InValue
192 Записывает в Value.InterpMode значение RCIM_Cubic
193 Записывает в Value.TangentMode значение TangentMode
194 Записывает в Value.Tangent значение Tangent
196 Вызывает AutoSetTangents(InChannel)
198 Возвращает Index
```

<a id="sym-1467325"></a>

## TMovieSceneCurveChannelImpl::CacheExtrapolation

Source/Runtime/MovieScene/Private/Channels/MovieSceneCurveChannelImpl.cpp, строка 202 · function

```
bool TMovieSceneCurveChannelImpl::CacheExtrapolation(const ChannelType * InChannel,FFrameTime InTime,UE::MovieScene::Interpolation::FCachedInterpolation & OutValue)
```

AST · строки 202–291

```
204 Объявляет — using namespace UE::MovieScene::Interpolation;
207 Если (InTime < InChannel->Times[0])
209   Если (InChannel->PreInfinityExtrap == RCCE_None)
211     Возвращает false
214   Объявляет — FCachedInterpolationRange Range = FCachedInterpolationRange::Until(InChannel->Times[0]);
216   Если (InChannel->PreInfinityExtrap == RCCE_Constant)
218     Записывает в OutValue значение FCachedInterpolation(Range, FConstantValue(InChannel->Times[0], InChannel->Values[0].Value))
219     Возвращает true
222   Если (InChannel->PreInfinityExtrap == RCCE_Linear)
224     Объявляет — const ChannelValueType FirstValue = InChannel->Values[0];
226     Если (FirstValue.InterpMode == RCIM_Constant)
228       Записывает в OutValue значение FCachedInterpolation(Range, FConstantValue(InChannel->Times[0], FirstValue.Value))
230     Иначе
230       Если (FirstValue.InterpMode == RCIM_Cubic)
232         Записывает в OutValue значение FCachedInterpolation(Range, FLinearInterpolation(InChannel->Times[0], FirstValue.Tangent.ArriveTangent, FirstValue.Value))
234       Иначе
234         Если (FirstValue.InterpMode == RCIM_Linear)
236           Объявляет — const int32 InterpStartFrame = InChannel->Times[1].Value;
238           Объявляет — const double DY = InChannel->Values[1].Value - FirstValue.Value;
239           Объявляет — const double DX = InChannel->Times[1].Value - InChannel->Times[0].Value;
240           Объявляет — const double Coefficient = DX == 0.0 ? 0.0 : DY/DX;
242           Записывает в OutValue значение FCachedInterpolation(Range, FLinearInterpolation(InChannel->Times[0], Coefficient, FirstValue.Value))
244     Возвращает true
247 Иначе
247   Если (InTime > InChannel->Times.Last())
249     Если (InChannel->PostInfinityExtrap == RCCE_None)
251       Возвращает false
254     Объявляет — FCachedInterpolationRange Range = FCachedInterpolationRange::From(InChannel->Times.Last());
256     Если (InChannel->PostInfinityExtrap == RCCE_Constant)
258       Записывает в OutValue значение FCachedInterpolation(Range, FConstantValue(InChannel->Times.Last(), InChannel->Values.Last().Value))
259       Возвращает true
262     Если (InChannel->PostInfinityExtrap == RCCE_Linear)
264       Объявляет — const ChannelValueType LastValue = InChannel->Values.Last();
266       Если (LastValue.InterpMode == RCIM_Constant)
268         Записывает в OutValue значение FCachedInterpolation(Range, FConstantValue(InChannel->Times.Last(), LastValue.Value))
270       Иначе
270         Если (LastValue.InterpMode == RCIM_Cubic)
272           Записывает в OutValue значение FCachedInterpolation(Range, FLinearInterpolation(InChannel->Times.Last(), LastValue.Tangent.LeaveTangent, LastValue.Value))
274         Иначе
274           Если (LastValue.InterpMode == RCIM_Linear)
276             Объявляет — const int32 NumKeys = InChannel->Times.Num();
277             Объявляет — const int32 InterpStartFrame = InChannel->Times[NumKeys-2].Value;
278             Объявляет — const int32 DeltaFrame = InChannel->Times.Last().Value - InterpStartFrame;
280             Объявляет — const double DY = LastValue.Value - InChannel->Values[NumKeys-2].Value;
281             Объявляет — const double DX = InChannel->Times.Last().Value - InChannel->Times[NumKeys-2].Value;
282             Объявляет — const double Coefficient = DX == 0.0 ? 0.0 : DY/DX;
284             Записывает в OutValue значение FCachedInterpolation(Range, FLinearInterpolation(InChannel->Times.Last(), Coefficient, LastValue.Value))
286       Возвращает true
290 Возвращает false
```

<a id="sym-1467326"></a>

## TMovieSceneCurveChannelImpl::GetInterpolationForTime

Source/Runtime/MovieScene/Private/Channels/MovieSceneCurveChannelImpl.cpp, строка 294 · function

```
UE::MovieScene::Interpolation::FCachedInterpolation TMovieSceneCurveChannelImpl::GetInterpolationForTime(const ChannelType * InChannel,FFrameTime InTime)
```

Возвращает результат GetInterpolationForTime с аргументами InChannel, nullptr, InTime. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 294–297

```
296 Возвращает GetInterpolationForTime(InChannel, nullptr, InTime)
```

<a id="sym-1467327"></a>

## TMovieSceneCurveChannelImpl::GetInterpolationForTime

Source/Runtime/MovieScene/Private/Channels/MovieSceneCurveChannelImpl.cpp, строка 300 · function

```
UE::MovieScene::Interpolation::FCachedInterpolation TMovieSceneCurveChannelImpl::GetInterpolationForTime(const ChannelType * InChannel,FTimeEvaluationCache * InOutEvaluationCache,FFrameTime InTime)
```

AST · строки 300–406

```
302 Объявляет — using namespace UE::MovieScene;
303 Объявляет — using namespace UE::MovieScene::Interpolation;
305 Объявляет — const int32 NumKeys = InChannel->Times.Num();
308 Если (NumKeys == 0)
310   Если (InChannel->bHasDefaultValue)
312     Возвращает FCachedInterpolation(FCachedInterpolationRange::Infinite(), FConstantValue(0, InChannel->DefaultValue))
315   Возвращает FCachedInterpolation()
319 Если (NumKeys == 1)
321   Возвращает FCachedInterpolation(FCachedInterpolationRange::Infinite(), FConstantValue(InChannel->Times[0], InChannel->Values[0].Value))
327 Объявляет — FCachedInterpolation ExtrapolatedCache;
328 Если (CacheExtrapolation(InChannel, InTime, ExtrapolatedCache))
330   Возвращает ExtrapolatedCache
335 Объявляет — const FFrameNumber MinFrame = InChannel->Times[0];
336 Объявляет — const FFrameNumber MaxFrame = InChannel->Times.Last();
339 Объявляет — FCycleParams Params = CycleTime(MinFrame, MaxFrame, InTime);
342 Если (InTime < FFrameTime(MinFrame))
344   Выбор ветви — switch (InChannel->PreInfinityExtrap)
346     Ветка RCCE_CycleWithOffset
346       Вызывает Params.ComputePreValueOffset(InChannel->Values[0].Value, InChannel->Values[NumKeys-1].Value)
346       Выходит из ближайшего цикла или switch — break;
347     Ветка RCCE_Oscillate
347       Вызывает Params.Oscillate(MinFrame.Value, MaxFrame.Value)
347       Выходит из ближайшего цикла или switch — break;
350 Иначе
350   Если (InTime > FFrameTime(MaxFrame))
352     Выбор ветви — switch (InChannel->PostInfinityExtrap)
354       Ветка RCCE_CycleWithOffset
354         Вызывает Params.ComputePostValueOffset(InChannel->Values[0].Value, InChannel->Values[NumKeys-1].Value)
354         Выходит из ближайшего цикла или switch — break;
355       Ветка RCCE_Oscillate
355         Вызывает Params.Oscillate(MinFrame.Value, MaxFrame.Value)
355         Выходит из ближайшего цикла или switch — break;
359 Если (!ensureMsgf(Params.Time.FrameNumber >= MinFrame && Params.Time.FrameNumber <= MaxFrame, TEXT("Invalid time computed for float channel evaluation")))
361   Возвращает FCachedInterpolation()
365 Объявляет — double Interp = 0.0;
366 Объявляет — int32 Index1 = INDEX_NONE, Index2 = INDEX_NONE;
369 Если (InOutEvaluationCache && InOutEvaluationCache->CachedNumFrames == INDEX_NONE)
371   Вызывает UE::MovieScene::EvaluateTime(InChannel->Times, Params.Time, InOutEvaluationCache->Index1, InOutEvaluationCache->Index2, InOutEvaluationCache->InterpValue)
372   Записывает в InOutEvaluationCache->CachedNumFrames значение InChannel->Times.Num()
373   Записывает в InOutEvaluationCache->CacheFrameTime значение Params.Time
377 Если (InOutEvaluationCache && InOutEvaluationCache->CachedNumFrames == InChannel->Times.Num() && InOutEvaluationCache->CacheFrameTime == Params.Time)
379   Записывает в Interp значение InOutEvaluationCache->InterpValue
380   Записывает в Index1 значение InOutEvaluationCache->Index1
381   Записывает в Index2 значение InOutEvaluationCache->Index2
383 Иначе
385   Вызывает UE::MovieScene::EvaluateTime(InChannel->Times, Params.Time, Index1, Index2, Interp)
388 Если (Index1 == INDEX_NONE)
392   Объявляет — FCachedInterpolationRange Range = FCachedInterpolationRange::Only(Params.Time.GetFrame());
393   Возвращает FCachedInterpolation(Range, FConstantValue(InChannel->Times[Index2], Params.ValueOffset + InChannel->Values[Index2].Value))
395 Иначе
395   Если (Index2 == INDEX_NONE)
399     Объявляет — FCachedInterpolationRange Range = FCachedInterpolationRange::Only(Params.Time.GetFrame());
400     Возвращает FCachedInterpolation(Range, FConstantValue(InChannel->Times[Index1], Params.ValueOffset + InChannel->Values[Index1].Value))
402   Иначе
404     Возвращает GetInterpolationForKey(InChannel, Index1, Index2, &Params)
```

<a id="sym-1467328"></a>

## TMovieSceneCurveChannelImpl::GetInterpolationForKey

Source/Runtime/MovieScene/Private/Channels/MovieSceneCurveChannelImpl.cpp, строка 409 · function

```
UE::MovieScene::Interpolation::FCachedInterpolation TMovieSceneCurveChannelImpl::GetInterpolationForKey(const ChannelType * InChannel,int32 Index,const UE::MovieScene::FCycleParams * Params)
```

AST · строки 409–421

```
411 Объявляет — using namespace UE::MovieScene::Interpolation;
412 Вызывает check(InChannel->Times.IsValidIndex(Index))
414 Если (Index == InChannel->Times.Num() - 1)
416   Объявляет — FCachedInterpolationRange Range = FCachedInterpolationRange::Only(InChannel->Times.Last());
417   Возвращает FCachedInterpolation(Range, FConstantValue(Range.Start, InChannel->Values.Last().Value))
420 Возвращает GetInterpolationForKey(InChannel, Index, Index+1, Params)
```

<a id="sym-1467329"></a>

## TMovieSceneCurveChannelImpl::GetInterpolationForKey

Source/Runtime/MovieScene/Private/Channels/MovieSceneCurveChannelImpl.cpp, строка 424 · function

```
UE::MovieScene::Interpolation::FCachedInterpolation TMovieSceneCurveChannelImpl::GetInterpolationForKey(const ChannelType * InChannel,int32 Index1,int32 Index2,const UE::MovieScene::FCycleParams * Params)
```

AST · строки 424–541

```
426 Объявляет — using namespace UE::MovieScene::Interpolation;
428 Вызывает check(InChannel->Times.IsValidIndex(Index1) && InChannel->Times.IsValidIndex(Index2))
431 Объявляет — const double DX = InChannel->Times[Index2].Value - InChannel->Times[Index1].Value;
434 Объявляет — ChannelValueType Key1 = InChannel->Values[Index1];
435 Объявляет — ChannelValueType Key2 = InChannel->Values[Index2];
440 Объявляет — const FFrameNumber CycleOffset = Params ? Params->CycleCount*Params->Duration : 0;
441 Объявляет — const double ValueOffset = Params ? Params->ValueOffset : 0.0;
443 Объявляет — const FFrameNumber MinFrame = InChannel->Times[0];
444 Объявляет — const FFrameNumber MaxFrame = InChannel->Times.Last();
447 Объявляет — FFrameNumber Time1, Time2;
450 Объявляет — double V1 = ValueOffset + Key1.Value;
451 Объявляет — double T1 = Key1.Tangent.LeaveTangent;
452 Объявляет — double W1 = Key1.Tangent.LeaveTangentWeight;
453 Объявляет — bool bIsWeighted1 = (Key1.Tangent.TangentWeightMode == RCTWM_WeightedBoth || Key1.Tangent.TangentWeightMode == RCTWM_WeightedLeave);
456 Объявляет — double V2 = ValueOffset + Key2.Value;
457 Объявляет — double T2 = Key2.Tangent.ArriveTangent;
458 Объявляет — double W2 = Key2.Tangent.ArriveTangentWeight;
459 Объявляет — bool bIsWeighted2 = (Key2.Tangent.TangentWeightMode == RCTWM_WeightedBoth || Key2.Tangent.TangentWeightMode == RCTWM_WeightedArrive);
463 Если (Params && Params->ShouldMirrorCurve())
465   Вызывает Swap(V1, V2)
466   Вызывает Swap(T1, T2)
467   Вызывает Swap(W1, W2)
468   Вызывает Swap(bIsWeighted1, bIsWeighted2)
470   Записывает в T1 значение -T1
471   Записывает в T2 значение -T2
479   Записывает в Time1 значение MinFrame + (MaxFrame - InChannel->Times[Index2]) + CycleOffset
480   Записывает в Time2 значение MinFrame + (MaxFrame - InChannel->Times[Index1]) + CycleOffset
482 Иначе
485   Записывает в Time1 значение InChannel->Times[Index1] + CycleOffset
486   Записывает в Time2 значение InChannel->Times[Index2] + CycleOffset
490 Объявляет — FCachedInterpolationRange Range = FCachedInterpolationRange::Finite(Time1, Time2);
494 Объявляет — TEnumAsByte<ERichCurveInterpMode> InterpMode = Key1.InterpMode;
495 Объявляет — const int CheckBothLinear = GSequencerLinearCubicInterpolation;
496 Если (InterpMode == RCIM_Linear && (CheckBothLinear && Key2.InterpMode == RCIM_Cubic))
498   Записывает в InterpMode значение RCIM_Cubic
501 Выбор ветви — switch (InterpMode)
503   Ветка RCIM_Cubic
505     Если (V1 == V2 && T1 == 0 && T2 == 0 && W1 == 0 && W2 == 0)
507       Возвращает FCachedInterpolation(Range, FConstantValue(Time1, V1))
510     Иначе
510       Если (bIsWeighted1 || bIsWeighted2)
512         Возвращает FCachedInterpolation(Range, FWeightedCubicInterpolation( InChannel->TickResolution, Time1, Time1, V1, T1, W1, bIsWeighted1, Time2, V2, T2, W2, bIsWeighted2 ))
518       Иначе
520         Возвращает FCachedInterpolation(Range, FCubicBezierInterpolation(Time1, DX, V1, V2, T1, T2))
523     Выходит из ближайшего цикла или switch — break;
525   Ветка RCIM_Linear
527     Объявляет — const double DY = V2 - V1;
528     Если (DY == 0.0)
530       Возвращает FCachedInterpolation(Range, FConstantValue(Time1, V1))
532     Иначе
534       Возвращает FCachedInterpolation(Range, FLinearInterpolation(Time1, DY/DX, V1))
538   Ветка default
539     Возвращает FCachedInterpolation(Range, FConstantValue(Time1, V1))
```

<a id="sym-1467330"></a>

## TMovieSceneCurveChannelImpl::Evaluate

Source/Runtime/MovieScene/Private/Channels/MovieSceneCurveChannelImpl.cpp, строка 544 · function

```
bool TMovieSceneCurveChannelImpl::Evaluate(const ChannelType * InChannel,FFrameTime InTime,CurveValueType & OutValue)
```

Возвращает результат EvaluateCached с аргументами InChannel, nullptr, InTime, OutValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 544–547

```
546 Возвращает EvaluateCached(InChannel, nullptr, InTime, OutValue)
```

<a id="sym-1467331"></a>

## TMovieSceneCurveChannelImpl::EvaluateWithCache

Source/Runtime/MovieScene/Private/Channels/MovieSceneCurveChannelImpl.cpp, строка 550 · function

```
bool TMovieSceneCurveChannelImpl::EvaluateWithCache(const ChannelType * InChannel,FTimeEvaluationCache * InOutEvaluationCache,FFrameTime InTime,CurveValueType & OutValue)
```

AST · строки 550–554

```
552 Объявляет — using namespace UE::MovieScene;
553 Возвращает EvaluateCached(InChannel, InOutEvaluationCache, InTime, OutValue)
```

<a id="sym-1467332"></a>

## TMovieSceneCurveChannelImpl::EvaluateCached

Source/Runtime/MovieScene/Private/Channels/MovieSceneCurveChannelImpl.cpp, строка 557 · function

```
bool TMovieSceneCurveChannelImpl::EvaluateCached(const ChannelType * InChannel,FTimeEvaluationCache * InOutEvaluationCache,FFrameTime InTime,CurveValueType & OutValue)
```

AST · строки 557–566

```
559 Объявляет — double ResultValue = 0.0;
560 Если (GetInterpolationForTime(InChannel, InOutEvaluationCache, InTime).Evaluate(InTime, ResultValue))
562   Записывает в OutValue значение static_cast<CurveValueType>(ResultValue)
563   Возвращает true
565 Возвращает false
```

<a id="sym-1467333"></a>

## signNoZero

Source/Runtime/MovieScene/Private/Channels/MovieSceneCurveChannelImpl.cpp, строка 569 · function

```
int signNoZero(ChannelValueType val)
```

AST · строки 569–572

```
571 Возвращает (ChannelValueType(0) < val) ? -1 : 1
```

<a id="sym-1467334"></a>

## ClampTangent

Source/Runtime/MovieScene/Private/Channels/MovieSceneCurveChannelImpl.cpp, строка 575 · function

```
ChannelValueType ClampTangent(ChannelValueType NewTangent,ChannelValueType PreviousSlope,ChannelValueType NextSlope)
```

AST · строки 575–591

```
577 Если (signNoZero(PreviousSlope) != signNoZero(NextSlope) || signNoZero(NewTangent) != signNoZero(NextSlope))
580   Записывает в NewTangent значение 0.0
582 Иначе
582   Если (NextSlope >= 0)
584     Записывает в NewTangent значение FMath::Min(FMath::Min(NewTangent, NextSlope), PreviousSlope)
586   Иначе
588     Записывает в NewTangent значение FMath::Max(FMath::Max(NewTangent, NextSlope), PreviousSlope)
590 Возвращает NewTangent
```

<a id="sym-1467335"></a>

## TMovieSceneCurveChannelImpl::CalcSmartTangent

Source/Runtime/MovieScene/Private/Channels/MovieSceneCurveChannelImpl.cpp, строка 593 · function

```
float TMovieSceneCurveChannelImpl::CalcSmartTangent(ChannelType * InChannel,int32 Index)
```

AST · строки 593–679

```
595 Объявляет — ChannelValueType& ThisKey = InChannel->Values[Index];
596 Объявляет — int32 PrevIndex = Index - 1;
597 Объявляет — ChannelValueType PrevKey = InChannel->Values[PrevIndex];
599 Объявляет — int32 NextIndex = Index + 1;
600 Объявляет — ChannelValueType NextKey = InChannel->Values[NextIndex];
602 Объявляет — float NewTangent = 0.0f;
605 Если ((GCachedSequencerAutoTangentInterpolation == 2)|| (ThisKey.Value > PrevKey.Value && ThisKey.Value < NextKey.Value) || (ThisKey.Value < PrevKey.Value && ThisKey.Value > NextKey.Value))
608   Если (GCachedSequencerAutoTangentInterpolation != 2)
610     Цикл с условием — while (NextIndex <= (InChannel->Values.Num() - 2) && FMath::IsNearlyZero(NextKey.Tangent.ArriveTangent) && NextKey.InterpMode == RCIM_Cubic && (NextKey.TangentMode == RCTM_Auto || NextKey.TangentMode == RCTM_SmartAuto) && ((NextKey.Value > ThisKey.Value && NextKey.Value < InChannel->Values[NextIndex + 1].Value) || (NextKey.Value < ThisKey.Value && NextKey.Value > InChannel->Values[NextIndex + 1].Value)))
616       Операция — ++NextIndex
617       Записывает в NextKey значение InChannel->Values[NextIndex]
621   Объявляет — const CurveValueType OneThird = static_cast<CurveValueType>(1.0 / 3.0);
622   Объявляет — const CurveValueType TwoThird = static_cast<CurveValueType>(2.0 / 3.0);
624   Объявляет — const double TimeToPrevious = FMath::Max<double>(KINDA_SMALL_NUMBER, InChannel->Times[Index].Value - InChannel->Times[PrevIndex].Value);
625   Объявляет — const double OneThirdTimeToPrevious = OneThird * TimeToPrevious;
626   Объявляет — CurveValueType PrevY = PrevKey.Value + (PrevKey.Tangent.LeaveTangent * OneThirdTimeToPrevious);
628   Объявляет — const double TimeToNext = FMath::Max<double>(KINDA_SMALL_NUMBER, InChannel->Times[NextIndex].Value - InChannel->Times[Index].Value);
629   Объявляет — const double OneThirdTimeToNext = OneThird * TimeToNext;
630   Объявляет — CurveValueType NextY = NextKey.Value - (NextKey.Tangent.ArriveTangent * OneThirdTimeToNext);
633   Записывает в NewTangent значение ((ThisKey.Value - PrevY) + (NextY - ThisKey.Value)) / (TwoThird * TimeToPrevious + TwoThird * TimeToNext)
637   Если (GCachedSequencerAutoTangentInterpolation == 2)
640     Если (FMath::IsNearlyEqual(ThisKey.Value, NextKey.Value) && NextKey.InterpMode == RCIM_Cubic && (NextKey.TangentMode == RCTM_Auto || NextKey.TangentMode == RCTM_SmartAuto))
642       Записывает в NewTangent значение 0.0
644     Иначе
646       Объявляет — const double PreviousSlope = (ThisKey.Value - PrevY) / (TwoThird * TimeToPrevious);
647       Объявляет — const double NextSlope = (NextY - ThisKey.Value) / (TwoThird * TimeToNext);
648       Записывает в NewTangent значение ClampTangent<double>(NewTangent, PreviousSlope, NextSlope)
651   Иначе
653     Объявляет — const float BlendToNextRange = CVarSequencerSmartAutoBlendLocationPercentage->GetFloat();
654     Объявляет — const double ValDiff = FMath::Abs<double>(NextKey.Value - PrevKey.Value);
655     Объявляет — const double OurDiff = FMath::Abs<double>(ThisKey.Value - PrevKey.Value);
657     Объявляет — double PercDiff = OurDiff / ValDiff;
658     Объявляет — float NextTangent = (NextKey.InterpMode == RCIM_Cubic && (NextKey.TangentMode == RCTM_Auto || NextKey.TangentMode == RCTM_SmartAuto)) ? 0.0 : NextKey.Tangent.ArriveTangent;
660     Объявляет — float PrevTangent = (PrevKey.InterpMode == RCIM_Cubic && (PrevKey.TangentMode == RCTM_Auto || PrevKey.TangentMode == RCTM_SmartAuto)) ? 0.0 : PrevKey.Tangent.LeaveTangent;
662     Если (BlendToNextRange >= 0.0f && BlendToNextRange <= 1.0f)
664       Записывает в NextTangent значение PrevTangent = 0.0
665       Если (PercDiff > BlendToNextRange)
667         Записывает в PercDiff значение (PercDiff - BlendToNextRange) / (1.0 - BlendToNextRange)
668         Записывает в NewTangent значение NewTangent * (1.0 - PercDiff) + (PercDiff * NextTangent)
670       Иначе
670         Если (PercDiff < (1.0 - BlendToNextRange))
672           Записывает в PercDiff значение PercDiff / (1.0 - BlendToNextRange)
673           Записывает в NewTangent значение NewTangent * PercDiff + (1.0 - PercDiff) * PrevTangent
678 Возвращает NewTangent
```

<a id="sym-1467336"></a>

## TMovieSceneCurveChannelImpl::AutoSetTangents

Source/Runtime/MovieScene/Private/Channels/MovieSceneCurveChannelImpl.cpp, строка 682 · function

```
void TMovieSceneCurveChannelImpl::AutoSetTangents(ChannelType * InChannel,float Tension)
```

AST · строки 682–833

```
684 Если (InChannel->Values.Num() < 2)
686   Завершает вызов без значения
690 Объявляет — ChannelValueType& FirstValue = InChannel->Values[0];
691 Если (FirstValue.InterpMode == RCIM_Linear)
693   Записывает в FirstValue.Tangent.TangentWeightMode значение RCTWM_WeightedNone
694   Объявляет — ChannelValueType& NextKey = InChannel->Values[1];
695   Объявляет — const double NextTimeDiff = FMath::Max<double>(KINDA_SMALL_NUMBER, InChannel->Times[1].Value - InChannel->Times[0].Value);
696   Объявляет — const double NewTangent = (NextKey.Value - FirstValue.Value) / NextTimeDiff;
697   Записывает в FirstValue.Tangent.LeaveTangent значение NewTangent
699 Иначе
699   Если (FirstValue.InterpMode == RCIM_Cubic && (FirstValue.TangentMode == RCTM_Auto || FirstValue.TangentMode == RCTM_SmartAuto))
701     Записывает в FirstValue.Tangent.LeaveTangent значение FirstValue.Tangent.ArriveTangent = 0.0f
702     Записывает в FirstValue.Tangent.TangentWeightMode значение RCTWM_WeightedNone
707 Объявляет — ChannelValueType& LastValue = InChannel->Values.Last();
708 Если (LastValue.InterpMode == RCIM_Linear)
710   Записывает в LastValue.Tangent.TangentWeightMode значение RCTWM_WeightedNone
711   Объявляет — int32 Index = InChannel->Values.Num() - 1;
712   Объявляет — ChannelValueType& PrevKey = InChannel->Values[Index-1];
713   Объявляет — const double PrevTimeDiff = FMath::Max<double>(KINDA_SMALL_NUMBER, InChannel->Times[Index].Value - InChannel->Times[Index - 1].Value);
714   Объявляет — const double NewTangent = (LastValue.Value - PrevKey.Value) / PrevTimeDiff;
715   Записывает в LastValue.Tangent.ArriveTangent значение NewTangent
717 Иначе
717   Если (LastValue.InterpMode == RCIM_Cubic && (LastValue.TangentMode == RCTM_Auto || LastValue.TangentMode == RCTM_SmartAuto))
719     Записывает в LastValue.Tangent.LeaveTangent значение LastValue.Tangent.ArriveTangent = 0.0f
720     Записывает в LastValue.Tangent.TangentWeightMode значение RCTWM_WeightedNone
724 Объявляет — const int32 MaxSmartAutoIterations = 10;
726 Объявляет — int32 SmartAutoCount = 0;
727 Цикл — for (int32 Index = 1; Index < InChannel->Values.Num() - 1; ++Index)
729   Объявляет — ChannelValueType PrevKey = InChannel->Values[Index-1];
730   Объявляет — ChannelValueType& ThisKey = InChannel->Values[Index ];
732   Если (ThisKey.InterpMode == RCIM_Cubic && (ThisKey.TangentMode == RCTM_Auto || ThisKey.TangentMode == RCTM_SmartAuto))
734     Объявляет — ChannelValueType NextKey = InChannel->Values[Index + 1];
735     Объявляет — float NewTangent = 0.0f;
736     Объявляет — double PrevToNextTimeDiff = FMath::Max<double>(KINDA_SMALL_NUMBER, InChannel->Times[Index + 1].Value - InChannel->Times[Index - 1].Value);
737     Если (ThisKey.TangentMode == RCTM_SmartAuto)
739       Записывает в NewTangent значение CalcSmartTangent(InChannel, Index)
742       Если (FMath::IsNearlyZero(ThisKey.Tangent.ArriveTangent,1e-3f) == false && FMath::IsNearlyEqual(ThisKey.Tangent.ArriveTangent, NewTangent,1e-3f) == false)
744         Если (SmartAutoCount < MaxSmartAutoIterations && Index >= 2)
746           Операция — ++SmartAutoCount
747           Обновляет Index операцией -= с 2
749         Иначе
751           Записывает в SmartAutoCount значение 0
754       Иначе
756         Записывает в SmartAutoCount значение 0
759     Иначе
759       Если (GCachedSequencerAutoTangentInterpolation == 0)
763         Объявляет — CurveValueType ValueNewTangent = 0.0;
764         Вызывает AutoCalcTangent(PrevKey.Value, ThisKey.Value, NextKey.Value, Tension, ValueNewTangent)
765         Записывает в NewTangent значение ValueNewTangent
766         Обновляет NewTangent операцией /= с PrevToNextTimeDiff
768       Иначе
770         Если (GCachedSequencerAutoTangentInterpolation >= 1)
773           Если ((ThisKey.Value > PrevKey.Value && ThisKey.Value < NextKey.Value) || (ThisKey.Value < PrevKey.Value && ThisKey.Value > NextKey.Value))
776             Объявляет — CurveValueType ValueNewTangent = 0.0;
777             Вызывает AutoCalcTangent(PrevKey.Value, ThisKey.Value, NextKey.Value, Tension, ValueNewTangent)
778             Записывает в NewTangent значение ValueNewTangent
779             Обновляет NewTangent операцией /= с PrevToNextTimeDiff
780             Если (GCachedSequencerAutoTangentInterpolation < 2)
783               Объявляет — const double AverageToZeroRange = 0.85;
784               Объявляет — const double ValDiff = FMath::Abs<double>(NextKey.Value - PrevKey.Value);
785               Объявляет — const double OurDiff = FMath::Abs<double>(ThisKey.Value - PrevKey.Value);
787               Объявляет — double PercDiff = OurDiff / ValDiff;
788               Если (PercDiff > AverageToZeroRange)
790                 Записывает в PercDiff значение (PercDiff - AverageToZeroRange) / (1.0 - AverageToZeroRange)
791                 Записывает в NewTangent значение NewTangent * (1.0 - PercDiff)
793               Иначе
793                 Если (PercDiff < (1.0 - AverageToZeroRange))
795                   Записывает в PercDiff значение PercDiff / (1.0 - AverageToZeroRange)
796                   Записывает в NewTangent значение NewTangent * PercDiff
800             Иначе
800               Если (GCachedSequencerAutoTangentInterpolation == 2)
802                 Объявляет — const double TwoThird = 2.0 / 3.0;
803                 Объявляет — const double TimeToPrevious = FMath::Max<double>(KINDA_SMALL_NUMBER, InChannel->Times[Index].Value - InChannel->Times[Index - 1].Value);
804                 Объявляет — const double TimeToNext = FMath::Max<double>(KINDA_SMALL_NUMBER, InChannel->Times[Index + 1].Value - InChannel->Times[Index].Value);
805                 Объявляет — const double PreviousSlope = (ThisKey.Value - PrevKey.Value) / (TwoThird * TimeToPrevious);
806                 Объявляет — const double NextSlope = (NextKey.Value - ThisKey.Value) / (TwoThird * TimeToNext);
807                 Записывает в NewTangent значение ClampTangent<double>(NewTangent, PreviousSlope, NextSlope)
816     Записывает в ThisKey.Tangent.LeaveTangent значение ThisKey.Tangent.ArriveTangent = (double)NewTangent
817     Записывает в ThisKey.Tangent.TangentWeightMode значение RCTWM_WeightedNone
819   Иначе
819     Если (ThisKey.InterpMode == RCIM_Linear)
821       Записывает в ThisKey.Tangent.TangentWeightMode значение RCTWM_WeightedNone
822       Объявляет — ChannelValueType& NextKey = InChannel->Values[Index + 1];
824       Объявляет — const double PrevTimeDiff = FMath::Max<double>(KINDA_SMALL_NUMBER, InChannel->Times[Index].Value - InChannel->Times[Index - 1].Value);
825       Объявляет — double NewTangent = (ThisKey.Value - PrevKey.Value) / PrevTimeDiff;
826       Записывает в ThisKey.Tangent.ArriveTangent значение NewTangent
828       Объявляет — const double NextTimeDiff = FMath::Max<double>(KINDA_SMALL_NUMBER, InChannel->Times[Index + 1].Value - InChannel->Times[Index].Value);
829       Записывает в NewTangent значение (NextKey.Value - ThisKey.Value) / NextTimeDiff
830       Записывает в ThisKey.Tangent.LeaveTangent значение NewTangent
```

<a id="sym-1467337"></a>

## TMovieSceneCurveChannelImpl::DeleteKeysFrom

Source/Runtime/MovieScene/Private/Channels/MovieSceneCurveChannelImpl.cpp, строка 836 · function

```
void TMovieSceneCurveChannelImpl::DeleteKeysFrom(ChannelType * InChannel,FFrameNumber InTime,bool bDeleteKeysBefore)
```

AST · строки 836–855

```
839 Объявляет — TMovieSceneChannelData<ChannelValueType> ChannelData(InChannel->GetData());
840 Если (ChannelData.GetTimes().Num() > 0)
842   Объявляет — int32 KeyHandleIndex = ChannelData.FindKey(InTime);
843   Если (KeyHandleIndex == INDEX_NONE)
845     Объявляет — CurveValueType Value = 0;
846     Если (Evaluate(InChannel, InTime, Value))
848       Объявляет — EMovieSceneKeyInterpolation Interpolation = GetInterpolationMode(InChannel, InTime, EMovieSceneKeyInterpolation::SmartAuto);
849       Вызывает AddKeyToChannel(InChannel, InTime, Value, Interpolation)
854 Вызывает ChannelData.DeleteKeysFrom(InTime, bDeleteKeysBefore)
```

<a id="sym-1467338"></a>

## TMovieSceneCurveChannelImpl::ChangeFrameResolution

Source/Runtime/MovieScene/Private/Channels/MovieSceneCurveChannelImpl.cpp, строка 858 · function

```
void TMovieSceneCurveChannelImpl::ChangeFrameResolution(ChannelType * InChannel,FFrameRate SourceRate,FFrameRate DestinationRate)
```

AST · строки 858–861

```
860 Вызывает RemapTimes(InChannel, UE::MovieScene::FFrameRateRetiming(SourceRate, DestinationRate))
```

<a id="sym-1467339"></a>

## TMovieSceneCurveChannelImpl::RemapTimes

Source/Runtime/MovieScene/Private/Channels/MovieSceneCurveChannelImpl.cpp, строка 864 · function

```
void TMovieSceneCurveChannelImpl::RemapTimes(ChannelType * InChannel,const UE::MovieScene::IRetimingInterface & Retimer)
```

AST · строки 864–877

```
866 Вызывает check(InChannel->Times.Num() == InChannel->Values.Num())
868 Объявляет — double IntervalFactor = Retimer.GetScale();
869 Вызывает InChannel->GetData().RemapTimes(Retimer)
871 Цикл — for (int32 Index = 0; Index < InChannel->Times.Num(); ++Index)
873   Объявляет — ChannelValueType& Value = InChannel->Values[Index];
874   Обновляет Value.Tangent.ArriveTangent операцией *= с IntervalFactor
875   Обновляет Value.Tangent.LeaveTangent операцией *= с IntervalFactor
```

<a id="sym-1467340"></a>

## TMovieSceneCurveChannelImpl::Optimize

Source/Runtime/MovieScene/Private/Channels/MovieSceneCurveChannelImpl.cpp, строка 880 · function

```
void TMovieSceneCurveChannelImpl::Optimize(ChannelType * InChannel,const FKeyDataOptimizationParams & InParameters)
```

AST · строки 880–922

```
882 Объявляет — TMovieSceneChannelData<ChannelValueType> ChannelData = InChannel->GetData();
883 Объявляет — TArray<FFrameNumber> OutKeyTimes;
884 Объявляет — TArray<FKeyHandle> OutKeyHandles;
886 Вызывает InChannel->GetKeys(InParameters.Range, &OutKeyTimes, &OutKeyHandles)
888 Если (OutKeyHandles.Num() > 2)
890   Объявляет — int32 MostRecentKeepKeyIndex = 0;
891   Объявляет — TArray<FKeyHandle> KeysToRemove;
893   Цикл — for (int32 TestIndex = 1; TestIndex < OutKeyHandles.Num() - 1; ++TestIndex)
895     Объявляет — int32 Index = ChannelData.GetIndex(OutKeyHandles[TestIndex]);
896     Объявляет — int32 NextIndex = ChannelData.GetIndex(OutKeyHandles[TestIndex+1]);
898     Объявляет — const CurveValueType KeyValue = ChannelData.GetValues()[Index].Value;
899     Объявляет — const CurveValueType ValueWithoutKey = UE::MovieScene::EvalForTwoKeys<ChannelType>( ChannelData.GetValues()[MostRecentKeepKeyIndex], ChannelData.GetTimes()[MostRecentKeepKeyIndex].Value, ChannelData.GetValues()[NextIndex], ChannelData.GetTimes()[NextIndex].Value, ChannelData.GetTimes()[Index].Value, InParameters.DisplayRate);
905     Если (FMath::Abs(ValueWithoutKey - KeyValue) > InParameters.Tolerance)
907       Записывает в MostRecentKeepKeyIndex значение Index
909     Иначе
911       Вызывает KeysToRemove.Add(OutKeyHandles[TestIndex])
915   Вызывает ChannelData.DeleteKeys(KeysToRemove)
917   Если (InParameters.bAutoSetInterpolation)
919     Вызывает AutoSetTangents(InChannel)
```

<a id="sym-1467341"></a>

## TMovieSceneCurveChannelImpl::GetInterpolationMode

Source/Runtime/MovieScene/Private/Channels/MovieSceneCurveChannelImpl.cpp, строка 926 · function

```
EMovieSceneKeyInterpolation TMovieSceneCurveChannelImpl::GetInterpolationMode(ChannelType * InChannel,const FFrameNumber & InTime,EMovieSceneKeyInterpolation DefaultInterpolationMode)
```

AST · строки 926–971

```
928 Объявляет — auto ChannelData = InChannel->GetData();
929 Объявляет — const TArrayView<const ChannelValueType> Values = ChannelData.GetValues();
930 Объявляет — const TArrayView<FFrameNumber> Times = ChannelData.GetTimes();
931 Если (Times.Num() > 0)
934   Объявляет — int32 Index = Algo::LowerBound(Times, InTime) - 1;
935   Если (Index < 0)
937     Записывает в Index значение 0
939   Объявляет — const ChannelValueType& Value = Values[Index];
940   Выбор ветви — switch (Value.InterpMode.GetValue())
942     Ветка RCIM_Linear
943       Возвращает EMovieSceneKeyInterpolation::Linear
944       Выходит из ближайшего цикла или switch — break;
945     Ветка RCIM_Constant
946       Возвращает EMovieSceneKeyInterpolation::Constant
947       Выходит из ближайшего цикла или switch — break;
949     Ветка RCIM_Cubic
951       Выбор ветви — switch (Value.TangentMode.GetValue())
953         Ветка RCTM_Auto
954           Возвращает EMovieSceneKeyInterpolation::Auto
955           Выходит из ближайшего цикла или switch — break;
956         Ветка RCTM_SmartAuto
957           Возвращает EMovieSceneKeyInterpolation::SmartAuto
958           Выходит из ближайшего цикла или switch — break;
959         Ветка RCTM_Break
960           Возвращает EMovieSceneKeyInterpolation::Break
961           Выходит из ближайшего цикла или switch — break;
962         Ветка RCTM_User
963           Возвращает EMovieSceneKeyInterpolation::User
964           Выходит из ближайшего цикла или switch — break;
966       Выходит из ближайшего цикла или switch — break;
970 Возвращает DefaultInterpolationMode
```

<a id="sym-1467342"></a>

## TMovieSceneCurveChannelImpl::GetTangentValue

Source/Runtime/MovieScene/Private/Channels/MovieSceneCurveChannelImpl.cpp, строка 974 · function

```
double TMovieSceneCurveChannelImpl::GetTangentValue(ChannelType * InChannel,const FFrameNumber InFrameTime,const float InFloatValue,double DeltaTime)
```

AST · строки 974–1015

```
977 Если (FMath::IsNearlyZero(DeltaTime))
979   Записывает в DeltaTime значение 0.1
982 Объявляет — double InValue = InFloatValue;
983 Объявляет — FFrameRate TickResolution = InChannel->GetTickResolution();
984 Объявляет — const double InTime = TickResolution.AsSeconds(InFrameTime);
986 Объявляет — double TargetTime = InTime + DeltaTime;
987 Объявляет — CurveValueType CurveTargetValue = 0;
988 Объявляет — CurveValueType CurveValue = 0;
989 Вызывает Evaluate(InChannel, InFrameTime, CurveValue)
990 Вызывает Evaluate(InChannel, TargetTime * TickResolution, CurveTargetValue)
991 Объявляет — double TargetValue = CurveTargetValue;
992 Объявляет — double Value = CurveValue;
993 Объявляет — double TangentValue = (TargetValue - InValue) / FMath::Abs(DeltaTime);
995 Объявляет — double PrevTangent = DBL_MAX;
996 Объявляет — int32 Count = 10;
1000 Цикл с условием — while (!FMath::IsNearlyEqual(FMath::Abs(TangentValue), FMath::Abs(PrevTangent)) && Count > 0)
1003   Записывает в PrevTangent значение TangentValue
1004   Обновляет DeltaTime операцией /= с 2.0
1005   Записывает в TargetTime значение InTime + DeltaTime
1008   Вызывает Evaluate(InChannel, TargetTime * TickResolution, CurveTargetValue)
1009   Записывает в TargetValue значение CurveTargetValue
1010   Записывает в TangentValue значение (TargetValue - InValue) / FMath::Abs(DeltaTime)
1012   Операция — --Count
1014 Возвращает TangentValue * TickResolution.AsInterval()
```

<a id="sym-1467343"></a>

## TMovieSceneCurveChannelImpl::AddKeyToChannel

Source/Runtime/MovieScene/Private/Channels/MovieSceneCurveChannelImpl.cpp, строка 1018 · function

```
FKeyHandle TMovieSceneCurveChannelImpl::AddKeyToChannel(ChannelType * InChannel,FFrameNumber InFrameNumber,float InValue,EMovieSceneKeyInterpolation Interpolation)
```

AST · строки 1018–1064

```
1020 Объявляет — TMovieSceneChannelData<ChannelValueType> ChannelData = InChannel->GetData();
1021 Объявляет — int32 ExistingIndex = ChannelData.FindKey(InFrameNumber);
1022 Если (ExistingIndex != INDEX_NONE)
1024   Объявляет — ChannelValueType& Value = ChannelData.GetValues()[ExistingIndex];
1025   Записывает в Value.Value значение InValue
1026   Вызывает AutoSetTangents(InChannel)
1028 Иначе
1030   Объявляет — FMovieSceneTangentData TangentData;
1031   Если ((Interpolation == EMovieSceneKeyInterpolation::User || Interpolation == EMovieSceneKeyInterpolation::Break) && ChannelData.GetTimes().Num() >= 2)
1036     Объявляет — TRange<FFrameNumber> Range = ChannelData.GetTotalRange();
1037     Если (Range.Contains(InFrameNumber))
1039       Объявляет — const double DeltaTime = 0.1;
1041       Объявляет — const float ArriveTangent = -GetTangentValue(InChannel, InFrameNumber, InValue, -DeltaTime);
1044       Объявляет — const float LeaveTangent = GetTangentValue(InChannel, InFrameNumber, InValue, DeltaTime);
1046       Записывает в TangentData.ArriveTangent значение TangentData.LeaveTangent = (ArriveTangent + LeaveTangent) * 0.5f
1051   Выбор ветви — switch (Interpolation)
1053     Ветка EMovieSceneKeyInterpolation::SmartAuto
1053       Записывает в ExistingIndex значение InChannel->AddCubicKey(InFrameNumber, InValue, RCTM_SmartAuto)
1053       Выходит из ближайшего цикла или switch — break;
1054     Ветка EMovieSceneKeyInterpolation::Auto
1054       Записывает в ExistingIndex значение InChannel->AddCubicKey(InFrameNumber, InValue, RCTM_Auto)
1054       Выходит из ближайшего цикла или switch — break;
1055     Ветка EMovieSceneKeyInterpolation::User
1055       Записывает в ExistingIndex значение InChannel->AddCubicKey(InFrameNumber, InValue, RCTM_User,TangentData)
1055       Выходит из ближайшего цикла или switch — break;
1056     Ветка EMovieSceneKeyInterpolation::Break
1056       Записывает в ExistingIndex значение InChannel->AddCubicKey(InFrameNumber, InValue, RCTM_Break,TangentData)
1056       Выходит из ближайшего цикла или switch — break;
1057     Ветка EMovieSceneKeyInterpolation::Linear
1057       Записывает в ExistingIndex значение InChannel->AddLinearKey(InFrameNumber, InValue)
1057       Выходит из ближайшего цикла или switch — break;
1058     Ветка EMovieSceneKeyInterpolation::Constant
1058       Записывает в ExistingIndex значение InChannel->AddConstantKey(InFrameNumber, InValue)
1058       Выходит из ближайшего цикла или switch — break;
1063 Возвращает InChannel->GetData().GetHandle(ExistingIndex)
```

<a id="sym-1467344"></a>

## TMovieSceneCurveChannelImpl::Dilate

Source/Runtime/MovieScene/Private/Channels/MovieSceneCurveChannelImpl.cpp, строка 1067 · function

```
void TMovieSceneCurveChannelImpl::Dilate(ChannelType * InChannel,FFrameNumber Origin,float DilationFactor)
```

AST · строки 1067–1075

```
1069 Объявляет — TArrayView<FFrameNumber> Times = InChannel->GetData().GetTimes();
1070 Перебор — for (FFrameNumber& Time : Times)
1072   Записывает в Time значение Origin + FFrameNumber(FMath::FloorToInt((Time - Origin).Value * DilationFactor))
1074 Вызывает AutoSetTangents(InChannel)
```

<a id="sym-1467345"></a>

## TMovieSceneCurveChannelImpl::AssignValue

Source/Runtime/MovieScene/Private/Channels/MovieSceneCurveChannelImpl.cpp, строка 1078 · function

```
void TMovieSceneCurveChannelImpl::AssignValue(ChannelType * InChannel,FKeyHandle InKeyHandle,typename ChannelType::CurveValueType InValue)
```

AST · строки 1078–1087

```
1080 Объявляет — TMovieSceneChannelData<ChannelValueType> ChannelData = InChannel->GetData();
1081 Объявляет — int32 ValueIndex = ChannelData.GetIndex(InKeyHandle);
1083 Если (ValueIndex != INDEX_NONE)
1085   Записывает в ChannelData.GetValues()[ValueIndex].Value значение InValue
```

<a id="sym-1467346"></a>

## TMovieSceneCurveChannelImpl::PopulateCurvePoints

Source/Runtime/MovieScene/Private/Channels/MovieSceneCurveChannelImpl.cpp, строка 1090 · function

```
void TMovieSceneCurveChannelImpl::PopulateCurvePoints(const ChannelType * InChannel,double StartTimeSeconds,double EndTimeSeconds,double TimeThreshold,CurveValueType ValueThreshold,FFrameRate InTickResolution,TArray<TTuple<double,double>> & OutPoints)
```

AST · строки 1090–1103

```
1092 Если (InChannel)
1094   Вызывает UE::MovieScene::DrawBezierCurve( *InChannel, InTickResolution, TimeThreshold, ValueThreshold, StartTimeSeconds, EndTimeSeconds, OutPoints)
```

<a id="sym-1467347"></a>

## TMovieSceneCurveChannelImpl::ValueExistsAtTime

Source/Runtime/MovieScene/Private/Channels/MovieSceneCurveChannelImpl.cpp, строка 1106 · function

```
bool TMovieSceneCurveChannelImpl::ValueExistsAtTime(const ChannelType * Channel,FFrameNumber InFrameNumber,typename ChannelType::CurveValueType Value)
```

AST · строки 1106–1112

```
1108 Объявляет — const FFrameTime FrameTime(InFrameNumber);
1110 Объявляет — CurveValueType ExistingValue = 0.0;
1111 Возвращает Channel->Evaluate(FrameTime, ExistingValue) && FMath::IsNearlyEqual(ExistingValue, Value, (CurveValueType)KINDA_SMALL_NUMBER)
```

<a id="sym-1467348"></a>

## TMovieSceneCurveChannelImpl::ValueExistsAtTime

Source/Runtime/MovieScene/Private/Channels/MovieSceneCurveChannelImpl.cpp, строка 1115 · function

```
bool TMovieSceneCurveChannelImpl::ValueExistsAtTime(const ChannelType * Channel,FFrameNumber InFrameNumber,const typename ChannelType::ChannelValueType & InValue)
```

Возвращает результат ValueExistsAtTime с аргументами Channel, InFrameNumber, InValue.Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1115–1118

```
1117 Возвращает ValueExistsAtTime(Channel, InFrameNumber, InValue.Value)
```

<a id="sym-1467349"></a>

## TMovieSceneCurveChannelImpl::Serialize

Source/Runtime/MovieScene/Private/Channels/MovieSceneCurveChannelImpl.cpp, строка 1121 · function

```
bool TMovieSceneCurveChannelImpl::Serialize(ChannelType * InChannel,FArchive & Ar)
```

AST · строки 1121–1222

```
1123 Вызывает Ar.UsingCustomVersion(FSequencerObjectVersion::GUID)
1124 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
1125 Если (Ar.CustomVer(FSequencerObjectVersion::GUID) < FSequencerObjectVersion::SerializeFloatChannelCompletely && Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::SerializeFloatChannelShowCurve)
1128   Возвращает false
1131 Объявляет — const bool bSerializeShowCurve = ( Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) >= FFortniteMainBranchObjectVersion::SerializeFloatChannelShowCurve);
1134 Операция — Ar << InChannel->PreInfinityExtrap
1135 Операция — Ar << InChannel->PostInfinityExtrap
1140 Если (Ar.IsLoading())
1142   Объявляет — int32 CurrentSerializedElementSize = sizeof(FFrameNumber);
1143   Объявляет — int32 SerializedElementSize = 0;
1144   Операция — Ar << SerializedElementSize
1145   Если (SerializedElementSize != CurrentSerializedElementSize || Ar.IsByteSwapping())
1147     Операция — Ar << InChannel->Times
1149   Иначе
1151     Вызывает InChannel->Times.CountBytes(Ar)
1152     Объявляет — int32 NewArrayNum = 0;
1153     Операция — Ar << NewArrayNum
1154     Вызывает InChannel->Times.Empty(NewArrayNum)
1155     Если (NewArrayNum > 0)
1157       Вызывает InChannel->Times.AddUninitialized(NewArrayNum)
1158       Вызывает Ar.Serialize(InChannel->Times.GetData(), NewArrayNum * SerializedElementSize)
1161   Записывает в CurrentSerializedElementSize значение sizeof(ChannelValueType)
1162   Операция — Ar << SerializedElementSize
1164   Если (SerializedElementSize != CurrentSerializedElementSize || Ar.IsByteSwapping())
1166     Операция — Ar << InChannel->Values
1168   Иначе
1170     Вызывает InChannel->Values.CountBytes(Ar)
1171     Объявляет — int32 NewArrayNum = 0;
1172     Операция — Ar << NewArrayNum
1173     Вызывает InChannel->Values.Empty(NewArrayNum)
1174     Если (NewArrayNum > 0)
1176       Вызывает InChannel->Values.AddUninitialized(NewArrayNum)
1177       Вызывает Ar.Serialize(InChannel->Values.GetData(), NewArrayNum * SerializedElementSize)
1181 Иначе
1181   Если (Ar.IsSaving())
1183     Объявляет — int32 SerializedElementSize = sizeof(FFrameNumber);
1184     Операция — Ar << SerializedElementSize
1185     Вызывает InChannel->Times.CountBytes(Ar)
1186     Объявляет — int32 ArrayCount = InChannel->Times.Num();
1187     Операция — Ar << ArrayCount
1188     Если (ArrayCount > 0)
1190       Вызывает Ar.Serialize(InChannel->Times.GetData(), ArrayCount * SerializedElementSize)
1192     Вызывает InChannel->Values.CountBytes(Ar)
1193     Записывает в SerializedElementSize значение sizeof(ChannelValueType)
1194     Операция — Ar << SerializedElementSize
1195     Записывает в ArrayCount значение InChannel->Values.Num()
1196     Операция — Ar << ArrayCount
1197     Если (ArrayCount > 0)
1199       Вызывает Ar.Serialize(InChannel->Values.GetData(), ArrayCount * SerializedElementSize)
1203 Операция — Ar << InChannel->DefaultValue
1204 Операция — Ar << InChannel->bHasDefaultValue
1205 Операция — Ar << InChannel->TickResolution.Numerator
1206 Операция — Ar << InChannel->TickResolution.Denominator
1207 Если (Ar.IsTransacting())
1209   Операция — Ar << InChannel->KeyHandles
1212 Если (bSerializeShowCurve)
1214   Ветка препроцессора — #if WITH_EDITOR
1215     Операция — Ar << InChannel->bShowCurve
1216     Ветка препроцессора — #else
1217       Объявляет — bool bUnused = false;
1218       Операция — Ar << bUnused
1221 Возвращает true
```

<a id="sym-1467350"></a>

## TMovieSceneCurveChannelImpl::SerializeFromRichCurve

Source/Runtime/MovieScene/Private/Channels/MovieSceneCurveChannelImpl.cpp, строка 1225 · function

```
bool TMovieSceneCurveChannelImpl::SerializeFromRichCurve(ChannelType * InChannel,const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

AST · строки 1225–1271

```
1227 Объявляет — static const FName RichCurveName("RichCurve");
1229 Вызывает check(InChannel)
1231 Если (Tag.GetType().IsStruct(RichCurveName))
1233   Объявляет — FRichCurve RichCurve;
1234   Вызывает FRichCurve::StaticStruct()->SerializeItem(Slot, &RichCurve, nullptr)
1236   Если (RichCurve.GetDefaultValue() != MAX_flt)
1238     Записывает в InChannel->bHasDefaultValue значение true
1239     Записывает в InChannel->DefaultValue значение RichCurve.GetDefaultValue()
1242   Записывает в InChannel->PreInfinityExtrap значение RichCurve.PreInfinityExtrap
1243   Записывает в InChannel->PostInfinityExtrap значение RichCurve.PostInfinityExtrap
1245   Вызывает InChannel->Times.Reserve(RichCurve.GetNumKeys())
1246   Вызывает InChannel->Values.Reserve(RichCurve.GetNumKeys())
1248   Объявляет — const FFrameRate LegacyFrameRate = GetLegacyConversionFrameRate();
1249   Объявляет — const float Interval = LegacyFrameRate.AsInterval();
1251   Объявляет — int32 Index = 0;
1252   Цикл — for (auto It = RichCurve.GetKeyIterator(); It; ++It)
1254     Объявляет — const FRichCurveKey& Key = *It;
1256     Объявляет — FFrameNumber KeyTime = UpgradeLegacyMovieSceneTime(nullptr, LegacyFrameRate, It->Time);
1258     Объявляет — ChannelValueType NewValue;
1259     Записывает в NewValue.Value значение Key.Value
1260     Записывает в NewValue.InterpMode значение Key.InterpMode
1261     Записывает в NewValue.TangentMode значение Key.TangentMode
1262     Записывает в NewValue.Tangent.ArriveTangent значение Key.ArriveTangent * Interval
1263     Записывает в NewValue.Tangent.LeaveTangent значение Key.LeaveTangent * Interval
1264     Вызывает ConvertInsertAndSort<ChannelValueType>(Index++, KeyTime, NewValue, InChannel->Times, InChannel->Values)
1267   Возвращает true
1270 Возвращает false
```

<a id="sym-1467351"></a>

## TMovieSceneCurveChannelImpl::SerializeChannelValue

Source/Runtime/MovieScene/Private/Channels/MovieSceneCurveChannelImpl.cpp, строка 1274 · function

```
bool TMovieSceneCurveChannelImpl::SerializeChannelValue(ChannelValueType & InValue,FArchive & Ar)
```

AST · строки 1274–1323

```
1276 Вызывает Ar.UsingCustomVersion(FSequencerObjectVersion::GUID)
1277 Если (Ar.CustomVer(FSequencerObjectVersion::GUID) < FSequencerObjectVersion::SerializeFloatChannel)
1279   Возвращает false
1282 Если (std::is_same_v<CurveValueType, double>)
1284   Если (Ar.UEVer() >= EUnrealEngineObjectUE5Version::LARGE_WORLD_COORDINATES)
1286     Операция — Ar << InValue.Value
1288   Иначе
1291     Вызывает checkf(Ar.IsLoading(), TEXT("float -> double conversion applied outside of load!"))
1292     Объявляет — float TempValue = (float)InValue.Value;
1293     Операция — Ar << TempValue
1294     Записывает в InValue.Value значение (double)TempValue
1297 Иначе
1299   Операция — Ar << InValue.Value
1302 Если (Ar.CustomVer(FSequencerObjectVersion::GUID) < FSequencerObjectVersion::SerializeFloatChannelCompletely)
1306   Операция — Ar << InValue.InterpMode
1307   Операция — Ar << InValue.TangentMode
1308   Операция — Ar << InValue.Tangent
1310 Иначе
1312   Операция — Ar << InValue.Tangent.ArriveTangent
1313   Операция — Ar << InValue.Tangent.LeaveTangent
1314   Операция — Ar << InValue.Tangent.ArriveTangentWeight
1315   Операция — Ar << InValue.Tangent.LeaveTangentWeight
1316   Операция — Ar << InValue.Tangent.TangentWeightMode
1317   Операция — Ar << InValue.InterpMode
1318   Операция — Ar << InValue.TangentMode
1319   Операция — Ar << InValue.PaddingByte
1322 Возвращает true
```

<a id="sym-1467352"></a>

## TMovieSceneCurveChannelImpl::Evaluate

Source/Runtime/MovieScene/Private/Channels/MovieSceneCurveChannelImpl.h, строка 43 · prototype

```
bool TMovieSceneCurveChannelImpl::Evaluate(const ChannelType * InChannel,FFrameTime InTime,CurveValueType & OutValue)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467330)

Комментарий исходника

```
Evaluate this channel with the frame resolution
```

<a id="sym-1467353"></a>

## TMovieSceneCurveChannelImpl::GetInterpolationForTime

Source/Runtime/MovieScene/Private/Channels/MovieSceneCurveChannelImpl.h, строка 48 · prototype

```
UE::MovieScene::Interpolation::FCachedInterpolation TMovieSceneCurveChannelImpl::GetInterpolationForTime(const ChannelType * InChannel,FFrameTime InTime)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467326)

Комментарий исходника

```
Evaluate this channel by returning a cachable interpolation structure
```

<a id="sym-1467354"></a>

## TMovieSceneCurveChannelImpl::GetInterpolationForTime

Source/Runtime/MovieScene/Private/Channels/MovieSceneCurveChannelImpl.h, строка 49 · prototype

```
UE::MovieScene::Interpolation::FCachedInterpolation TMovieSceneCurveChannelImpl::GetInterpolationForTime(const ChannelType * InChannel,FTimeEvaluationCache * InOutEvaluationCache,FFrameTime InTime)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467327)

<a id="sym-1467355"></a>

## TMovieSceneCurveChannelImpl::GetInterpolationForKey

Source/Runtime/MovieScene/Private/Channels/MovieSceneCurveChannelImpl.h, строка 51 · prototype

```
UE::MovieScene::Interpolation::FCachedInterpolation TMovieSceneCurveChannelImpl::GetInterpolationForKey(const ChannelType * InChannel,int32 KeyIndex,const UE::MovieScene::FCycleParams * Params=nullptr)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467328)

<a id="sym-1467356"></a>

## TMovieSceneCurveChannelImpl::GetInterpolationForKey

Source/Runtime/MovieScene/Private/Channels/MovieSceneCurveChannelImpl.h, строка 52 · prototype

```
UE::MovieScene::Interpolation::FCachedInterpolation TMovieSceneCurveChannelImpl::GetInterpolationForKey(const ChannelType * InChannel,int32 KeyIndex1,int32 KeyIndex2,const UE::MovieScene::FCycleParams * Params=nullptr)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467329)

<a id="sym-1467357"></a>

## TMovieSceneCurveChannelImpl::EvaluateWithCache

Source/Runtime/MovieScene/Private/Channels/MovieSceneCurveChannelImpl.h, строка 55 · prototype

```
bool TMovieSceneCurveChannelImpl::EvaluateWithCache(const ChannelType * InChannel,FTimeEvaluationCache * InOutEvaluationCache,FFrameTime InTime,CurveValueType & OutValue)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467331)

Комментарий исходника

```
Evaluate this channel at provided FrameTime, using or populating cached time to frame-number(s) calculation
```

<a id="sym-1467358"></a>

## TMovieSceneCurveChannelImpl::PopulateCurvePoints

Source/Runtime/MovieScene/Private/Channels/MovieSceneCurveChannelImpl.h, строка 61 · prototype

```
void TMovieSceneCurveChannelImpl::PopulateCurvePoints(const ChannelType * InChannel,double StartTimeSeconds,double EndTimeSeconds,double TimeThreshold,CurveValueType ValueThreshold,FFrameRate TickResolution,TArray<TTuple<double,double>> & OutPoints)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467346)

Комментарий исходника

```
Populate the specified array with times and values that represent the smooth interpolation of 
the given channel across the specified range
```

<a id="sym-1467359"></a>

## TMovieSceneCurveChannelImpl::ValueExistsAtTime

Source/Runtime/MovieScene/Private/Channels/MovieSceneCurveChannelImpl.h, строка 64 · prototype

```
bool TMovieSceneCurveChannelImpl::ValueExistsAtTime(const ChannelType * Channel,FFrameNumber InFrameNumber,typename ChannelType::CurveValueType Value)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467347)

Комментарий исходника

```
Checks if the given value is the curve channel's value at the given time
```

<a id="sym-1467360"></a>

## TMovieSceneCurveChannelImpl::ValueExistsAtTime

Source/Runtime/MovieScene/Private/Channels/MovieSceneCurveChannelImpl.h, строка 67 · prototype

```
bool TMovieSceneCurveChannelImpl::ValueExistsAtTime(const ChannelType * Channel,FFrameNumber InFrameNumber,const typename ChannelType::ChannelValueType & InValue)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467348)

Комментарий исходника

```
Checks if the given value is the curve channel's value at the given time
```

<a id="sym-1467361"></a>

## TMovieSceneCurveChannelImpl::Set

Source/Runtime/MovieScene/Private/Channels/MovieSceneCurveChannelImpl.h, строка 74 · prototype

```
void TMovieSceneCurveChannelImpl::Set(ChannelType * InChannel,TArray<FFrameNumber> InTimes,TArray<ChannelValueType> InValues)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467320)

Комментарий исходника

```
Set the channel's times and values to the requested values
```

<a id="sym-1467362"></a>

## TMovieSceneCurveChannelImpl::AddConstantKey

Source/Runtime/MovieScene/Private/Channels/MovieSceneCurveChannelImpl.h, строка 77 · prototype

```
int32 TMovieSceneCurveChannelImpl::AddConstantKey(ChannelType * InChannel,FFrameNumber InTime,CurveValueType InValue)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467322)

Комментарий исходника

```
Adds a constant key
```

<a id="sym-1467363"></a>

## TMovieSceneCurveChannelImpl::AddLinearKey

Source/Runtime/MovieScene/Private/Channels/MovieSceneCurveChannelImpl.h, строка 80 · prototype

```
int32 TMovieSceneCurveChannelImpl::AddLinearKey(ChannelType * InChannel,FFrameNumber InTime,CurveValueType InValue)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467323)

Комментарий исходника

```
Adds a linear interpolation key
```

<a id="sym-1467364"></a>

## TMovieSceneCurveChannelImpl::AddCubicKey

Source/Runtime/MovieScene/Private/Channels/MovieSceneCurveChannelImpl.h, строка 83 · prototype

```
int32 TMovieSceneCurveChannelImpl::AddCubicKey(ChannelType * InChannel,FFrameNumber InTime,CurveValueType InValue,ERichCurveTangentMode TangentMode=RCTM_Auto,const FMovieSceneTangentData & Tangent=FMovieSceneTangentData ())
```

[Разбор связанной реализации](symbols-1468.md#sym-1467324)

Комментарий исходника

```
Adds a cubic interpolation key
```

<a id="sym-1467365"></a>

## TMovieSceneCurveChannelImpl::CalcSmartTangent

Source/Runtime/MovieScene/Private/Channels/MovieSceneCurveChannelImpl.h, строка 86 · prototype

```
float TMovieSceneCurveChannelImpl::CalcSmartTangent(ChannelType * InChannel,int32 Index)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467335)

Комментарий исходника

```
Calculated smart tangent at that index
```

<a id="sym-1467366"></a>

## TMovieSceneCurveChannelImpl::AutoSetTangents

Source/Runtime/MovieScene/Private/Channels/MovieSceneCurveChannelImpl.h, строка 89 · prototype

```
void TMovieSceneCurveChannelImpl::AutoSetTangents(ChannelType * InChannel,float Tension=0.f)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467336)

Комментарий исходника

```
Auto-sets all tangents in the channel's curve
```

<a id="sym-1467367"></a>

## TMovieSceneCurveChannelImpl::DeleteKeysFrom

Source/Runtime/MovieScene/Private/Channels/MovieSceneCurveChannelImpl.h, строка 92 · prototype

```
void TMovieSceneCurveChannelImpl::DeleteKeysFrom(ChannelType * InChannel,FFrameNumber InTime,bool bDeleteKeysBefore)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467337)

Комментарий исходника

```
Delete keys before or after the given time
```

<a id="sym-1467368"></a>

## TMovieSceneCurveChannelImpl::ChangeFrameResolution

Source/Runtime/MovieScene/Private/Channels/MovieSceneCurveChannelImpl.h, строка 96 · prototype

```
void TMovieSceneCurveChannelImpl::ChangeFrameResolution(ChannelType * InChannel,FFrameRate SourceRate,FFrameRate DestinationRate)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467338)

Комментарий исходника

```
Change the frame resolution of the channel
```

<a id="sym-1467369"></a>

## TMovieSceneCurveChannelImpl::RemapTimes

Source/Runtime/MovieScene/Private/Channels/MovieSceneCurveChannelImpl.h, строка 99 · prototype

```
void TMovieSceneCurveChannelImpl::RemapTimes(ChannelType * InChannel,const UE::MovieScene::IRetimingInterface & Retimer)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467339)

Комментарий исходника

```
Remap key positions using a custom remap interface
```

<a id="sym-1467370"></a>

## TMovieSceneCurveChannelImpl::Optimize

Source/Runtime/MovieScene/Private/Channels/MovieSceneCurveChannelImpl.h, строка 102 · prototype

```
void TMovieSceneCurveChannelImpl::Optimize(ChannelType * InChannel,const FKeyDataOptimizationParams & InParameters)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467340)

Комментарий исходника

```
Optimize the channel's curve
```

<a id="sym-1467371"></a>

## TMovieSceneCurveChannelImpl::AddKeyToChannel

Source/Runtime/MovieScene/Private/Channels/MovieSceneCurveChannelImpl.h, строка 105 · prototype

```
FKeyHandle TMovieSceneCurveChannelImpl::AddKeyToChannel(ChannelType * InChannel,FFrameNumber InFrameNumber,float InValue,EMovieSceneKeyInterpolation Interpolation)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467343)

Комментарий исходника

```
Add a new key to a channel at a given time
```

<a id="sym-1467372"></a>

## TMovieSceneCurveChannelImpl::GetTangentValue

Source/Runtime/MovieScene/Private/Channels/MovieSceneCurveChannelImpl.h, строка 108 · prototype

```
double TMovieSceneCurveChannelImpl::GetTangentValue(ChannelType * InChannel,const FFrameNumber InFrameTime,const float InValue,double InDeltaTime)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467342)

Комментарий исходника

```
Get Tangent Value at the specified time with specified delta in seconds
```

<a id="sym-1467373"></a>

## TMovieSceneCurveChannelImpl::GetInterpolationMode

Source/Runtime/MovieScene/Private/Channels/MovieSceneCurveChannelImpl.h, строка 118 · prototype

```
EMovieSceneKeyInterpolation TMovieSceneCurveChannelImpl::GetInterpolationMode(ChannelType * InChannel,const FFrameNumber & InTime,EMovieSceneKeyInterpolation DefaultInterpolationMode)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467341)

Комментарий исходника

```
Get the interpolation mode to use at a specified time

@param InChannel          The channel to find the interpolation mode
@param InTime             The time we are looking for an interpolation mode
@param DefaultInterpolationMode Current default interpolation mode, may be returned as the current mode
@return Interpolation mode to use at that frame
```

<a id="sym-1467374"></a>

## TMovieSceneCurveChannelImpl::CacheExtrapolation

Source/Runtime/MovieScene/Private/Channels/MovieSceneCurveChannelImpl.h, строка 127 · prototype

```
bool TMovieSceneCurveChannelImpl::CacheExtrapolation(const ChannelType * InChannel,FFrameTime InTime,UE::MovieScene::Interpolation::FCachedInterpolation & OutValue)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467325)

Комментарий исходника

```
Evaluate this channel's extrapolation by populating a cachable structure. Assumes more than 1 key is present.

@param InTime     The time to evaluate at
@param OutValue   A value to receive the result
@return true if the time was evaluated with extrapolation, false otherwise
```

<a id="sym-1467375"></a>

## TMovieSceneCurveChannelImpl::Dilate

Source/Runtime/MovieScene/Private/Channels/MovieSceneCurveChannelImpl.h, строка 130 · prototype

```
void TMovieSceneCurveChannelImpl::Dilate(ChannelType * InChannel,FFrameNumber Origin,float DilationFactor)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467344)

Комментарий исходника

```
Dilate channel data.
```

<a id="sym-1467376"></a>

## TMovieSceneCurveChannelImpl::AssignValue

Source/Runtime/MovieScene/Private/Channels/MovieSceneCurveChannelImpl.h, строка 133 · prototype

```
void TMovieSceneCurveChannelImpl::AssignValue(ChannelType * InChannel,FKeyHandle InKeyHandle,typename ChannelType::CurveValueType InValue)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467345)

Комментарий исходника

```
Assigns a given value on a key
```

<a id="sym-1467377"></a>

## TMovieSceneCurveChannelImpl::Serialize

Source/Runtime/MovieScene/Private/Channels/MovieSceneCurveChannelImpl.h, строка 138 · prototype

```
bool TMovieSceneCurveChannelImpl::Serialize(ChannelType * InChannel,FArchive & Ar)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467349)

Комментарий исходника

```
Serialize the channel
```

<a id="sym-1467378"></a>

## TMovieSceneCurveChannelImpl::SerializeFromRichCurve

Source/Runtime/MovieScene/Private/Channels/MovieSceneCurveChannelImpl.h, строка 141 · prototype

```
bool TMovieSceneCurveChannelImpl::SerializeFromRichCurve(ChannelType * InChannel,const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467350)

Комментарий исходника

```
Serialization helper
```

<a id="sym-1467379"></a>

## TMovieSceneCurveChannelImpl::SerializeChannelValue

Source/Runtime/MovieScene/Private/Channels/MovieSceneCurveChannelImpl.h, строка 144 · prototype

```
bool TMovieSceneCurveChannelImpl::SerializeChannelValue(ChannelValueType & InValue,FArchive & Ar)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467351)

Комментарий исходника

```
Serialize a channel value
```

<a id="sym-1467380"></a>

## TMovieSceneCurveChannelImpl::CopyChannel

Source/Runtime/MovieScene/Private/Channels/MovieSceneCurveChannelImpl.h, строка 151 · prototype

```
void TMovieSceneCurveChannelImpl::CopyChannel(const OtherChannelType * InSourceChannel,ChannelType * OutDestinationChannel)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467383)

Комментарий исходника

```
Copy a channel of another type into a channel of our type, using a simple cast of values.
```

<a id="sym-1467381"></a>

## TMovieSceneCurveChannelImpl::InsertKeyInternal

Source/Runtime/MovieScene/Private/Channels/MovieSceneCurveChannelImpl.h, строка 161 · prototype

```
int32 TMovieSceneCurveChannelImpl::InsertKeyInternal(ChannelType * InChannel,FFrameNumber InTime)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467321)

Комментарий исходника

```
Insert a key with a default value at the given time.

@param InTime  The time to insert the key at
@return The index of the new key
```

<a id="sym-1467382"></a>

## TMovieSceneCurveChannelImpl::EvaluateCached

Source/Runtime/MovieScene/Private/Channels/MovieSceneCurveChannelImpl.h, строка 163 · prototype

```
bool TMovieSceneCurveChannelImpl::EvaluateCached(const ChannelType * InChannel,FTimeEvaluationCache * InOutEvaluationCache,FFrameTime InTime,CurveValueType & OutValue)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467332)

<a id="sym-1467383"></a>

## TMovieSceneCurveChannelImpl::CopyChannel

Source/Runtime/MovieScene/Private/Channels/MovieSceneCurveChannelImpl.h, строка 168 · function

```
void TMovieSceneCurveChannelImpl::CopyChannel(const OtherChannelType * InSourceChannel,ChannelType * OutDestinationChannel)
```

AST · строки 168–201

```
170 Операция — using OtherChannelValueType = typename OtherChannelType::ChannelValueType;
171 Операция — using OtherCurveValueType = typename OtherChannelType::CurveValueType;
173 Записывает в OutDestinationChannel->PreInfinityExtrap значение InSourceChannel->PreInfinityExtrap
174 Записывает в OutDestinationChannel->PostInfinityExtrap значение InSourceChannel->PostInfinityExtrap
176 Объявляет — TOptional<OtherCurveValueType> OtherChannelDefaultValue = InSourceChannel->GetDefault();
177 Записывает в OutDestinationChannel->DefaultValue значение (CurveValueType)OtherChannelDefaultValue.Get(0.f)
178 Записывает в OutDestinationChannel->bHasDefaultValue значение OtherChannelDefaultValue.IsSet()
180 Объявляет — TArrayView<const FFrameNumber> OtherChannelTimes = InSourceChannel->GetTimes();
181 Объявляет — TArrayView<const OtherChannelValueType> OtherChannelValues = InSourceChannel->GetValues();
182 Вызывает OutDestinationChannel->Times.Empty(OtherChannelTimes.Num())
183 Вызывает OutDestinationChannel->Values.Empty(OtherChannelValues.Num())
184 Цикл — for (int32 Index = 0; Index < OtherChannelTimes.Num(); ++Index)
186   Вызывает OutDestinationChannel->Times.Add(OtherChannelTimes[Index])
188   Объявляет — const OtherChannelValueType& OtherChannelValue = OtherChannelValues[Index];
189   Объявляет — ChannelValueType NewDoubleValue((CurveValueType)OtherChannelValue.Value);
190   Записывает в NewDoubleValue.Tangent значение OtherChannelValue.Tangent
191   Записывает в NewDoubleValue.InterpMode значение OtherChannelValue.InterpMode
192   Записывает в NewDoubleValue.TangentMode значение OtherChannelValue.TangentMode
193   Вызывает OutDestinationChannel->Values.Add(NewDoubleValue)
196 Записывает в OutDestinationChannel->TickResolution значение InSourceChannel->GetTickResolution()
198 Ветка препроцессора — #if WITH_EDITORONLY_DATA
199   Записывает в OutDestinationChannel->bShowCurve значение InSourceChannel->GetShowCurve()
```

<a id="sym-1467384"></a>

## UE::MovieScene::OnRemapChannelKeyTime

Source/Runtime/MovieScene/Private/Channels/MovieSceneDoubleChannel.cpp, строка 26 · function

```
void UE::MovieScene::OnRemapChannelKeyTime(const FMovieSceneChannel * Channel,const IRetimingInterface & Retimer,FFrameNumber PreviousTime,FFrameNumber CurrentTime,FMovieSceneDoubleValue & InOutValue)
```

AST · строки 26–56

```
28 Если (InOutValue.InterpMode == ERichCurveInterpMode::RCIM_Cubic)
32   Объявляет — FFrameTime Diff = 0.25 * static_cast<const FMovieSceneDoubleChannel*>(Channel)->GetTickResolution();
34   Объявляет — const double StretchFactor = (Retimer.RemapTime(FFrameTime(PreviousTime + Diff)) - CurrentTime).AsDecimal() / Diff.AsDecimal();
35   Если (!FMath::IsNearlyEqual(StretchFactor, 1.0) && !FMath::IsNearlyEqual(StretchFactor, 0.0))
37     Если (InOutValue.Tangent.ArriveTangent != 0.0)
39       Записывает в InOutValue.Tangent.ArriveTangent значение static_cast<float>(InOutValue.Tangent.ArriveTangent / StretchFactor)
41     Иначе
43       Записывает в InOutValue.Tangent.ArriveTangentWeight значение static_cast<float>(InOutValue.Tangent.ArriveTangentWeight * StretchFactor)
46     Если (InOutValue.Tangent.LeaveTangent != 0.0)
48       Записывает в InOutValue.Tangent.LeaveTangent значение static_cast<float>(InOutValue.Tangent.LeaveTangent / StretchFactor)
50     Иначе
52       Записывает в InOutValue.Tangent.LeaveTangentWeight значение static_cast<float>(InOutValue.Tangent.LeaveTangentWeight * StretchFactor)
```

<a id="sym-1467385"></a>

## UE::MovieScene::Interpolation::FDoubleChannelPiecewiseData::HasDefaultValue

Source/Runtime/MovieScene/Private/Channels/MovieSceneDoubleChannel.cpp, строка 65 · function

```
bool UE::MovieScene::Interpolation::FDoubleChannelPiecewiseData::HasDefaultValue() const
```

AST · строки 65–68

```
67 Возвращает Channel->GetDefault().IsSet()
```

<a id="sym-1467386"></a>

## UE::MovieScene::Interpolation::FDoubleChannelPiecewiseData::GetDefaultValue

Source/Runtime/MovieScene/Private/Channels/MovieSceneDoubleChannel.cpp, строка 69 · function

```
double UE::MovieScene::Interpolation::FDoubleChannelPiecewiseData::GetDefaultValue() const
```

AST · строки 69–72

```
71 Возвращает Channel->GetDefault().Get(0.0)
```

<a id="sym-1467387"></a>

## UE::MovieScene::Interpolation::FDoubleChannelPiecewiseData::PreExtrapolate

Source/Runtime/MovieScene/Private/Channels/MovieSceneDoubleChannel.cpp, строка 73 · function

```
double UE::MovieScene::Interpolation::FDoubleChannelPiecewiseData::PreExtrapolate(const FFrameTime & InTime) const
```

AST · строки 73–78

```
75 Объявляет — double Result = 0.0;
76 Вызывает TMovieSceneCurveChannelImpl<FMovieSceneDoubleChannel>::Evaluate(Channel, InTime, Result)
77 Возвращает Result
```

<a id="sym-1467388"></a>

## UE::MovieScene::Interpolation::FDoubleChannelPiecewiseData::PostExtrapolate

Source/Runtime/MovieScene/Private/Channels/MovieSceneDoubleChannel.cpp, строка 79 · function

```
double UE::MovieScene::Interpolation::FDoubleChannelPiecewiseData::PostExtrapolate(const FFrameTime & InTime) const
```

AST · строки 79–84

```
81 Объявляет — double Result = 0.0;
82 Вызывает TMovieSceneCurveChannelImpl<FMovieSceneDoubleChannel>::Evaluate(Channel, InTime, Result)
83 Возвращает Result
```

<a id="sym-1467389"></a>

## UE::MovieScene::Interpolation::FDoubleChannelPiecewiseData::NumPieces

Source/Runtime/MovieScene/Private/Channels/MovieSceneDoubleChannel.cpp, строка 85 · function

```
int32 UE::MovieScene::Interpolation::FDoubleChannelPiecewiseData::NumPieces() const
```

AST · строки 85–88

```
87 Возвращает FMath::Max(0, Channel->GetData().GetValues().Num() - 1)
```

<a id="sym-1467390"></a>

## UE::MovieScene::Interpolation::FDoubleChannelPiecewiseData::GetIndexOfPieceByTime

Source/Runtime/MovieScene/Private/Channels/MovieSceneDoubleChannel.cpp, строка 89 · function

```
int32 UE::MovieScene::Interpolation::FDoubleChannelPiecewiseData::GetIndexOfPieceByTime(const FFrameTime & Time) const
```

AST · строки 89–93

```
91 Объявляет — TArrayView<const FFrameNumber> Times = Channel->GetData().GetTimes();
92 Возвращает FMath::Max(Algo::UpperBound(Times, Time)-1, 0)
```

<a id="sym-1467391"></a>

## UE::MovieScene::Interpolation::FDoubleChannelPiecewiseData::GetPieceByIndex

Source/Runtime/MovieScene/Private/Channels/MovieSceneDoubleChannel.cpp, строка 94 · function

```
Interpolation::FCachedInterpolation UE::MovieScene::Interpolation::FDoubleChannelPiecewiseData::GetPieceByIndex(int32 Index) const
```

AST · строки 94–97

```
96 Возвращает TMovieSceneCurveChannelImpl<FMovieSceneDoubleChannel>::GetInterpolationForKey(Channel, Index)
```

<a id="sym-1467392"></a>

## UE::MovieScene::Interpolation::FDoubleChannelPiecewiseData::GetPieceByTime

Source/Runtime/MovieScene/Private/Channels/MovieSceneDoubleChannel.cpp, строка 98 · function

```
Interpolation::FCachedInterpolation UE::MovieScene::Interpolation::FDoubleChannelPiecewiseData::GetPieceByTime(const FFrameTime & Time) const
```

AST · строки 98–101

```
100 Возвращает TMovieSceneCurveChannelImpl<FMovieSceneDoubleChannel>::GetInterpolationForTime(Channel, Time)
```

<a id="sym-1467393"></a>

## UE::MovieScene::Interpolation::FDoubleChannelPiecewiseData::GetFiniteStart

Source/Runtime/MovieScene/Private/Channels/MovieSceneDoubleChannel.cpp, строка 102 · function

```
FFrameNumber UE::MovieScene::Interpolation::FDoubleChannelPiecewiseData::GetFiniteStart() const
```

AST · строки 102–105

```
104 Возвращает Channel->GetData().GetTimes()[0]
```

<a id="sym-1467394"></a>

## UE::MovieScene::Interpolation::FDoubleChannelPiecewiseData::GetFiniteEnd

Source/Runtime/MovieScene/Private/Channels/MovieSceneDoubleChannel.cpp, строка 106 · function

```
FFrameNumber UE::MovieScene::Interpolation::FDoubleChannelPiecewiseData::GetFiniteEnd() const
```

AST · строки 106–109

```
108 Возвращает Channel->GetData().GetTimes().Last()
```

<a id="sym-1467395"></a>

## UE::MovieScene::Interpolation::FDoubleChannelPiecewiseData::GetPreExtrapolation

Source/Runtime/MovieScene/Private/Channels/MovieSceneDoubleChannel.cpp, строка 110 · function

```
ERichCurveExtrapolation UE::MovieScene::Interpolation::FDoubleChannelPiecewiseData::GetPreExtrapolation() const
```

AST · строки 110–113

```
112 Возвращает Channel->PreInfinityExtrap
```

<a id="sym-1467396"></a>

## UE::MovieScene::Interpolation::FDoubleChannelPiecewiseData::GetPostExtrapolation

Source/Runtime/MovieScene/Private/Channels/MovieSceneDoubleChannel.cpp, строка 114 · function

```
ERichCurveExtrapolation UE::MovieScene::Interpolation::FDoubleChannelPiecewiseData::GetPostExtrapolation() const
```

AST · строки 114–117

```
116 Возвращает Channel->PostInfinityExtrap
```

<a id="sym-1467397"></a>

## UE::MovieScene::Interpolation::FDoubleChannelPiecewiseData::GetStartingValue

Source/Runtime/MovieScene/Private/Channels/MovieSceneDoubleChannel.cpp, строка 118 · function

```
double UE::MovieScene::Interpolation::FDoubleChannelPiecewiseData::GetStartingValue() const
```

AST · строки 118–121

```
120 Возвращает Channel->GetData().GetValues()[0].Value
```

<a id="sym-1467398"></a>

## UE::MovieScene::Interpolation::FDoubleChannelPiecewiseData::GetEndingValue

Source/Runtime/MovieScene/Private/Channels/MovieSceneDoubleChannel.cpp, строка 122 · function

```
double UE::MovieScene::Interpolation::FDoubleChannelPiecewiseData::GetEndingValue() const
```

AST · строки 122–125

```
124 Возвращает Channel->GetData().GetValues().Last().Value
```

<a id="sym-1467399"></a>

## FMovieSceneDoubleValue::Serialize

Source/Runtime/MovieScene/Private/Channels/MovieSceneDoubleChannel.cpp, строка 132 · function

```
bool FMovieSceneDoubleValue::Serialize(FArchive & Ar)
```

AST · строки 132–135

```
134 Возвращает TMovieSceneCurveChannelImpl<FMovieSceneDoubleChannel>::SerializeChannelValue(*this, Ar)
```

<a id="sym-1467400"></a>

## FMovieSceneDoubleValue::operator ==

Source/Runtime/MovieScene/Private/Channels/MovieSceneDoubleChannel.cpp, строка 137 · function

```
bool FMovieSceneDoubleValue::operator ==(const FMovieSceneDoubleValue & DoubleValue) const
```

AST · строки 137–140

```
139 Возвращает (Value == DoubleValue.Value) && (InterpMode == DoubleValue.InterpMode) && (TangentMode == DoubleValue.TangentMode) && (Tangent == DoubleValue.Tangent)
```

<a id="sym-1467401"></a>

## FMovieSceneDoubleValue::operator !=

Source/Runtime/MovieScene/Private/Channels/MovieSceneDoubleChannel.cpp, строка 142 · function

```
bool FMovieSceneDoubleValue::operator !=(const FMovieSceneDoubleValue & Other) const
```

AST · строки 142–145

```
144 Возвращает !(*this == Other)
```

<a id="sym-1467402"></a>

## FMovieSceneDoubleChannel::AddConstantKey

Source/Runtime/MovieScene/Private/Channels/MovieSceneDoubleChannel.cpp, строка 147 · function

```
int32 FMovieSceneDoubleChannel::AddConstantKey(FFrameNumber InTime,double InValue)
```

Возвращает результат FMovieSceneDoubleChannelImpl::AddConstantKey с аргументами this, InTime, InValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 147–150

```
149 Возвращает FMovieSceneDoubleChannelImpl::AddConstantKey(this, InTime, InValue)
```

<a id="sym-1467403"></a>

## FMovieSceneDoubleChannel::AddLinearKey

Source/Runtime/MovieScene/Private/Channels/MovieSceneDoubleChannel.cpp, строка 152 · function

```
int32 FMovieSceneDoubleChannel::AddLinearKey(FFrameNumber InTime,double InValue)
```

Возвращает результат FMovieSceneDoubleChannelImpl::AddLinearKey с аргументами this, InTime, InValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–155

```
154 Возвращает FMovieSceneDoubleChannelImpl::AddLinearKey(this, InTime, InValue)
```

<a id="sym-1467404"></a>

## FMovieSceneDoubleChannel::AddCubicKey

Source/Runtime/MovieScene/Private/Channels/MovieSceneDoubleChannel.cpp, строка 157 · function

```
int32 FMovieSceneDoubleChannel::AddCubicKey(FFrameNumber InTime,double InValue,ERichCurveTangentMode TangentMode,const FMovieSceneTangentData & Tangent)
```

Возвращает результат FMovieSceneDoubleChannelImpl::AddCubicKey с аргументами this, InTime, InValue, TangentMode, Tangent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 157–160

```
159 Возвращает FMovieSceneDoubleChannelImpl::AddCubicKey(this, InTime, InValue, TangentMode, Tangent)
```

<a id="sym-1467405"></a>

## FMovieSceneDoubleChannel::Evaluate

Source/Runtime/MovieScene/Private/Channels/MovieSceneDoubleChannel.cpp, строка 162 · function

```
bool FMovieSceneDoubleChannel::Evaluate(FFrameTime InTime,double & OutValue) const
```

Возвращает результат FMovieSceneDoubleChannelImpl::Evaluate с аргументами this, InTime, OutValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 162–165

```
164 Возвращает FMovieSceneDoubleChannelImpl::Evaluate(this, InTime, OutValue)
```

<a id="sym-1467406"></a>

## FMovieSceneDoubleChannel::Evaluate

Source/Runtime/MovieScene/Private/Channels/MovieSceneDoubleChannel.cpp, строка 167 · function

```
bool FMovieSceneDoubleChannel::Evaluate(FFrameTime InTime,float & OutValue) const
```

AST · строки 167–173

```
169 Объявляет — double Temp;
170 Объявляет — const bool bResult = Evaluate(InTime, Temp);
171 Записывает в OutValue значение (float)Temp
172 Возвращает bResult
```

<a id="sym-1467407"></a>

## FMovieSceneDoubleChannel::GetInterpolationForTime

Source/Runtime/MovieScene/Private/Channels/MovieSceneDoubleChannel.cpp, строка 175 · function

```
UE::MovieScene::Interpolation::FCachedInterpolation FMovieSceneDoubleChannel::GetInterpolationForTime(FFrameTime InTime) const
```

Возвращает результат FMovieSceneDoubleChannelImpl::GetInterpolationForTime с аргументами this, InTime. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 175–178

```
177 Возвращает FMovieSceneDoubleChannelImpl::GetInterpolationForTime(this, InTime)
```

<a id="sym-1467408"></a>

## FMovieSceneDoubleChannel::Set

Source/Runtime/MovieScene/Private/Channels/MovieSceneDoubleChannel.cpp, строка 180 · function

```
void FMovieSceneDoubleChannel::Set(TArray<FFrameNumber> InTimes,TArray<FMovieSceneDoubleValue> InValues)
```

Передаёт управление FMovieSceneDoubleChannelImpl::Set с аргументами this, InTimes, InValues. Сам вызов записан как отдельная инструкция.

AST · строки 180–183

```
182 Вызывает FMovieSceneDoubleChannelImpl::Set(this, InTimes, InValues)
```

<a id="sym-1467409"></a>

## FMovieSceneDoubleChannel::SetKeysOnly

Source/Runtime/MovieScene/Private/Channels/MovieSceneDoubleChannel.cpp, строка 185 · function

```
void FMovieSceneDoubleChannel::SetKeysOnly(TArrayView<FFrameNumber> InTimes,TArrayView<FMovieSceneDoubleValue> InValues)
```

AST · строки 185–193

```
187 Вызывает check(InTimes.Num() == InValues.Num())
189 Записывает в Times значение MoveTemp(InTimes)
190 Записывает в Values значение MoveTemp(InValues)
192 Вызывает KeyHandles.Reset()
```

<a id="sym-1467410"></a>

## FMovieSceneDoubleChannel::AutoSetTangents

Source/Runtime/MovieScene/Private/Channels/MovieSceneDoubleChannel.cpp, строка 195 · function

```
void FMovieSceneDoubleChannel::AutoSetTangents(float Tension)
```

Передаёт управление FMovieSceneDoubleChannelImpl::AutoSetTangents с аргументами this, Tension. Сам вызов записан как отдельная инструкция.

AST · строки 195–198

```
197 Вызывает FMovieSceneDoubleChannelImpl::AutoSetTangents(this, Tension)
```

<a id="sym-1467411"></a>

## FMovieSceneDoubleChannel::PopulateCurvePoints

Source/Runtime/MovieScene/Private/Channels/MovieSceneDoubleChannel.cpp, строка 200 · function

```
void FMovieSceneDoubleChannel::PopulateCurvePoints(double StartTimeSeconds,double EndTimeSeconds,double TimeThreshold,double ValueThreshold,FFrameRate InTickResolution,TArray<TTuple<double,double>> & InOutPoints) const
```

Передаёт управление FMovieSceneDoubleChannelImpl::PopulateCurvePoints с аргументами this, StartTimeSeconds, EndTimeSeconds, TimeThreshold, ValueThreshold, InTickResolution, InOutPoints. Сам вызов записан как отдельная инструкция.

AST · строки 200–203

```
202 Вызывает FMovieSceneDoubleChannelImpl::PopulateCurvePoints(this, StartTimeSeconds, EndTimeSeconds, TimeThreshold, ValueThreshold, InTickResolution, InOutPoints)
```

<a id="sym-1467412"></a>

## FMovieSceneDoubleChannel::GetKeys

Source/Runtime/MovieScene/Private/Channels/MovieSceneDoubleChannel.cpp, строка 205 · function

```
void FMovieSceneDoubleChannel::GetKeys(const TRange<FFrameNumber> & WithinRange,TArray<FFrameNumber> * OutKeyTimes,TArray<FKeyHandle> * OutKeyHandles)
```

AST · строки 205–208

```
207 Вызывает GetData().GetKeys(WithinRange, OutKeyTimes, OutKeyHandles)
```

<a id="sym-1467413"></a>

## FMovieSceneDoubleChannel::GetKeyTimes

Source/Runtime/MovieScene/Private/Channels/MovieSceneDoubleChannel.cpp, строка 210 · function

```
void FMovieSceneDoubleChannel::GetKeyTimes(TArrayView<const FKeyHandle> InHandles,TArrayView<FFrameNumber> OutKeyTimes)
```

AST · строки 210–213

```
212 Вызывает GetData().GetKeyTimes(InHandles, OutKeyTimes)
```

<a id="sym-1467414"></a>

## FMovieSceneDoubleChannel::SetKeyTimes

Source/Runtime/MovieScene/Private/Channels/MovieSceneDoubleChannel.cpp, строка 215 · function

```
void FMovieSceneDoubleChannel::SetKeyTimes(TArrayView<const FKeyHandle> InHandles,TArrayView<const FFrameNumber> InKeyTimes)
```

AST · строки 215–219

```
217 Вызывает GetData().SetKeyTimes(InHandles, InKeyTimes)
218 Вызывает AutoSetTangents()
```

<a id="sym-1467415"></a>

## FMovieSceneDoubleChannel::DuplicateKeys

Source/Runtime/MovieScene/Private/Channels/MovieSceneDoubleChannel.cpp, строка 221 · function

```
void FMovieSceneDoubleChannel::DuplicateKeys(TArrayView<const FKeyHandle> InHandles,TArrayView<FKeyHandle> OutNewHandles)
```

AST · строки 221–224

```
223 Вызывает GetData().DuplicateKeys(InHandles, OutNewHandles)
```

<a id="sym-1467416"></a>

## FMovieSceneDoubleChannel::DeleteKeys

Source/Runtime/MovieScene/Private/Channels/MovieSceneDoubleChannel.cpp, строка 226 · function

```
void FMovieSceneDoubleChannel::DeleteKeys(TArrayView<const FKeyHandle> InHandles)
```

AST · строки 226–230

```
228 Вызывает GetData().DeleteKeys(InHandles)
229 Вызывает AutoSetTangents()
```

<a id="sym-1467417"></a>

## FMovieSceneDoubleChannel::DeleteKeysFrom

Source/Runtime/MovieScene/Private/Channels/MovieSceneDoubleChannel.cpp, строка 232 · function

```
void FMovieSceneDoubleChannel::DeleteKeysFrom(FFrameNumber InTime,bool bDeleteKeysBefore)
```

Передаёт управление FMovieSceneDoubleChannelImpl::DeleteKeysFrom с аргументами this, InTime, bDeleteKeysBefore. Сам вызов записан как отдельная инструкция.

AST · строки 232–235

```
234 Вызывает FMovieSceneDoubleChannelImpl::DeleteKeysFrom(this, InTime, bDeleteKeysBefore)
```

<a id="sym-1467418"></a>

## FMovieSceneDoubleChannel::RemapTimes

Source/Runtime/MovieScene/Private/Channels/MovieSceneDoubleChannel.cpp, строка 237 · function

```
void FMovieSceneDoubleChannel::RemapTimes(const UE::MovieScene::IRetimingInterface & Retimer)
```

Передаёт управление FMovieSceneDoubleChannelImpl::RemapTimes с аргументами this, Retimer. Сам вызов записан как отдельная инструкция.

AST · строки 237–240

```
239 Вызывает FMovieSceneDoubleChannelImpl::RemapTimes(this, Retimer)
```

<a id="sym-1467419"></a>

## FMovieSceneDoubleChannel::ComputeEffectiveRange

Source/Runtime/MovieScene/Private/Channels/MovieSceneDoubleChannel.cpp, строка 242 · function

```
TRange<FFrameNumber> FMovieSceneDoubleChannel::ComputeEffectiveRange() const
```

AST · строки 242–245

```
244 Возвращает GetData().GetTotalRange()
```

<a id="sym-1467420"></a>

## FMovieSceneDoubleChannel::GetNumKeys

Source/Runtime/MovieScene/Private/Channels/MovieSceneDoubleChannel.cpp, строка 247 · function

```
int32 FMovieSceneDoubleChannel::GetNumKeys() const
```

Возвращает результат Times.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 247–250

```
249 Возвращает Times.Num()
```

<a id="sym-1467421"></a>

## FMovieSceneDoubleChannel::Reset

Source/Runtime/MovieScene/Private/Channels/MovieSceneDoubleChannel.cpp, строка 252 · function

```
void FMovieSceneDoubleChannel::Reset()
```

AST · строки 252–258

```
254 Вызывает Times.Reset()
255 Вызывает Values.Reset()
256 Вызывает KeyHandles.Reset()
257 Записывает в bHasDefaultValue значение false
```

<a id="sym-1467422"></a>

## FMovieSceneDoubleChannel::PostEditChange

Source/Runtime/MovieScene/Private/Channels/MovieSceneDoubleChannel.cpp, строка 260 · function

```
void FMovieSceneDoubleChannel::PostEditChange()
```

Передаёт управление AutoSetTangents без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 260–263

```
262 Вызывает AutoSetTangents()
```

<a id="sym-1467423"></a>

## FMovieSceneDoubleChannel::Offset

Source/Runtime/MovieScene/Private/Channels/MovieSceneDoubleChannel.cpp, строка 265 · function

```
void FMovieSceneDoubleChannel::Offset(FFrameNumber DeltaPosition)
```

AST · строки 265–269

```
267 Вызывает GetData().Offset(DeltaPosition)
268 Вызывает AutoSetTangents()
```

<a id="sym-1467424"></a>

## FMovieSceneDoubleChannel::GetHandle

Source/Runtime/MovieScene/Private/Channels/MovieSceneDoubleChannel.cpp, строка 271 · function

```
FKeyHandle FMovieSceneDoubleChannel::GetHandle(int32 Index)
```

AST · строки 271–274

```
273 Возвращает GetData().GetHandle(Index)
```

<a id="sym-1467425"></a>

## FMovieSceneDoubleChannel::GetIndex

Source/Runtime/MovieScene/Private/Channels/MovieSceneDoubleChannel.cpp, строка 276 · function

```
int32 FMovieSceneDoubleChannel::GetIndex(FKeyHandle Handle)
```

AST · строки 276–279

```
278 Возвращает GetData().GetIndex(Handle)
```

<a id="sym-1467426"></a>

## FMovieSceneDoubleChannel::Optimize

Source/Runtime/MovieScene/Private/Channels/MovieSceneDoubleChannel.cpp, строка 281 · function

```
void FMovieSceneDoubleChannel::Optimize(const FKeyDataOptimizationParams & Params)
```

Передаёт управление FMovieSceneDoubleChannelImpl::Optimize с аргументами this, Params. Сам вызов записан как отдельная инструкция.

AST · строки 281–284

```
283 Вызывает FMovieSceneDoubleChannelImpl::Optimize(this, Params)
```

<a id="sym-1467427"></a>

## FMovieSceneDoubleChannel::ClearDefault

Source/Runtime/MovieScene/Private/Channels/MovieSceneDoubleChannel.cpp, строка 286 · function

```
void FMovieSceneDoubleChannel::ClearDefault()
```

Выполняет присваивание bHasDefaultValue из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 286–289

```
288 Записывает в bHasDefaultValue значение false
```

<a id="sym-1467428"></a>

## FMovieSceneDoubleChannel::GetCycleCount

Source/Runtime/MovieScene/Private/Channels/MovieSceneDoubleChannel.cpp, строка 291 · function

```
int32 FMovieSceneDoubleChannel::GetCycleCount(FFrameTime InTime) const
```

AST · строки 291–320

```
293 Если (Times.Num() == 0)
295   Возвращает 0
298 Если (InTime < Times[0])
300   Выбор ветви — switch (PreInfinityExtrap)
302     Ветка RCCE_None
302       Возвращает -1
303     Ветка RCCE_Constant
303       Возвращает -1
304     Ветка RCCE_Linear
304       Возвращает -1
305     Ветка default
305       Выходит из ближайшего цикла или switch — break;
308 Иначе
308   Если (InTime > Times.Last())
310     Выбор ветви — switch (PostInfinityExtrap)
312       Ветка RCCE_None
312         Возвращает 1
313       Ветка RCCE_Constant
313         Возвращает 1
314       Ветка RCCE_Linear
314         Возвращает 1
315       Ветка default
315         Выходит из ближайшего цикла или switch — break;
319 Возвращает UE::MovieScene::CycleTime(Times[0], Times.Last(), InTime).CycleCount
```

<a id="sym-1467429"></a>

## FMovieSceneDoubleChannel::GetCycleRange

Source/Runtime/MovieScene/Private/Channels/MovieSceneDoubleChannel.cpp, строка 322 · function

```
TRange<FFrameNumber> FMovieSceneDoubleChannel::GetCycleRange(int32 InCycleCount) const
```

AST · строки 322–350

```
324 Если (Times.Num() <= 0)
326   Возвращает TRange<FFrameNumber>::All()
329 Объявляет — const bool bCyclePre = PreInfinityExtrap == RCCE_Cycle || PreInfinityExtrap == RCCE_CycleWithOffset || PreInfinityExtrap == RCCE_Oscillate;
330 Объявляет — const bool bCyclePost = PostInfinityExtrap == RCCE_Cycle || PostInfinityExtrap == RCCE_CycleWithOffset || PostInfinityExtrap == RCCE_Oscillate;
332 Если (InCycleCount == 0 || (InCycleCount < 0 && bCyclePre) || (InCycleCount > 0 && bCyclePost))
334   Объявляет — const FFrameNumber MinFrame = Times[0];
335   Объявляет — const FFrameNumber MaxFrame = Times.Last();
336   Объявляет — const FFrameNumber Offset = (MaxFrame - MinFrame) * InCycleCount;
338   Возвращает TRange<FFrameNumber>::Inclusive(MinFrame+Offset, MaxFrame+Offset)
340 Иначе
340   Если (InCycleCount < 0 && (PreInfinityExtrap == RCCE_Linear || PreInfinityExtrap == RCCE_Constant))
342     Возвращает TRange<FFrameNumber>(TRangeBound<FFrameNumber>::Open(), Times[0])
344   Иначе
344     Если (InCycleCount > 0 && (PostInfinityExtrap == RCCE_Linear || PostInfinityExtrap == RCCE_Constant))
346       Возвращает TRange<FFrameNumber>(TRangeBound<FFrameNumber>::Exclusive(Times.Last()), TRangeBound<FFrameNumber>::Open())
349 Возвращает TRange<FFrameNumber>::Empty()
```

<a id="sym-1467430"></a>

## FMovieSceneDoubleChannel::InverseEvaluateBetween

Source/Runtime/MovieScene/Private/Channels/MovieSceneDoubleChannel.cpp, строка 352 · function

```
bool FMovieSceneDoubleChannel::InverseEvaluateBetween(double InValue,FFrameTime StartTime,FFrameTime EndTime,const TFunctionRef<bool (FFrameTime)> & VisitorCallback) const
```

AST · строки 352–408

```
354 Объявляет — using namespace UE::MovieScene;
356 Если (Values.Num() == 0)
358   Если (bHasDefaultValue && InValue == DefaultValue)
361     Возвращает VisitorCallback(0)
365   Возвращает true
368 Если (Values.Num() == 1)
370   Если (InValue == Values[0].Value)
373     Возвращает VisitorCallback(0)
377   Возвращает true
380 Объявляет — FFrameTime TmpSolutions[4];
382 Объявляет — Interpolation::FCachedInterpolation Interp = FMovieSceneDoubleChannelImpl::GetInterpolationForTime(this, StartTime);
383 Цикл с условием — while (Interp.IsValid())
385   Объявляет — const int32 LocalNumSolutions = Interp.InverseEvaluate(InValue, TmpSolutions);
387   Цикл — for (int32 SolutionIndex = 0; SolutionIndex < LocalNumSolutions; ++SolutionIndex)
389     Если (!VisitorCallback(TmpSolutions[SolutionIndex]))
391       Возвращает false
396   Объявляет — FFrameNumber ThisInterpEnd = Interp.GetRange().End;
397   Если (ThisInterpEnd != TNumericLimits<FFrameNumber>::Max() && ThisInterpEnd < EndTime)
399     Записывает в Interp значение FMovieSceneDoubleChannelImpl::GetInterpolationForTime(this, ThisInterpEnd+1)
401   Иначе
403     Записывает в Interp значение Interpolation::FCachedInterpolation()
407 Возвращает true
```

<a id="sym-1467431"></a>

## FMovieSceneDoubleChannel::InverseEvaluate

Source/Runtime/MovieScene/Private/Channels/MovieSceneDoubleChannel.cpp, строка 410 · function

```
TOptional<FFrameTime> FMovieSceneDoubleChannel::InverseEvaluate(double InValue,FFrameTime InTimeHint,UE::MovieScene::EInverseEvaluateFlags Flags) const
```

AST · строки 410–580

```
412 Объявляет — using namespace UE::MovieScene;
414 Если (Values.Num() == 0)
416   Если (bHasDefaultValue && InValue == DefaultValue)
419     Возвращает FFrameTime(0)
423   Возвращает TOptional<FFrameTime>()
426 Если (Values.Num() == 1)
428   Если (InValue == Values[0].Value)
431     Возвращает FFrameTime(0)
435   Возвращает TOptional<FFrameTime>()
439 Объявляет — int32 MaxIterations = Times.Num()*2;
440 Если (EnumHasAnyFlags(Flags, EInverseEvaluateFlags::Cycle) && (PreInfinityExtrap == RCCE_CycleWithOffset || PostInfinityExtrap == RCCE_CycleWithOffset))
442   Объявляет — const double ValueOffset = Values.Last().Value - Values[0].Value;
443   Если (!FMath::IsNearlyZero(ValueOffset))
445     Записывает в MaxIterations значение 1000
449 Объявляет — const FFrameNumber MinFrame = Times[0];
450 Объявляет — const FFrameNumber MaxFrame = Times.Last();
451 Объявляет — const int32 TimeHintCycle = CycleTime(MinFrame, MaxFrame, InTimeHint).CycleCount;
454 Объявляет — Interpolation::FCachedInterpolation NextInterp = FMovieSceneDoubleChannelImpl::GetInterpolationForTime(this, InTimeHint);
455 Если (!NextInterp.IsValid())
457   Возвращает TOptional<FFrameTime>()
461 Объявляет — Interpolation::FCachedInterpolation PrevInterp = EnumHasAnyFlags(Flags, EInverseEvaluateFlags::Backwards) ? FMovieSceneDoubleChannelImpl::GetInterpolationForTime(this, NextInterp.GetRange().Start-1) : Interpolation::FCachedInterpolation();
467 Объявляет — FFrameTime TmpSolutions[4];
468 Объявляет — TOptional<FFrameTime> Result;
469 Объявляет — TOptional<int32> ResultCycleDiff;
471 Объявляет — double Difference = std::numeric_limits<double>::max();
473 Объявляет — int32 IterationCount = 0;
476 Объявляет — auto ReportSolution = [Flags, InTimeHint, TimeHintCycle, MinFrame, MaxFrame, &Result, &Difference, &ResultCycleDiff](FFrameTime InResult) { // Reject solutions that occur at the same time hint if we're not searching with the equal flag
		if (!EnumHasAnyFlags(Flags, EInverseEvaluateFlags::Equal) && InResult == InTimeHint)
		{
			return false;
		}

		// Reject solutions that occur before the time hint if we're not searching backwards if (!EnumHasAnyFlags(Flags, EInverseEvaluateFlags::Backwards) && InResult < InTimeHint) { return false; } // Reject solutions that occur after the time hint if we're not searching forwards
		if (!EnumHasAnyFlags(Flags, EInverseEvaluateFlags::Forwards) && InResult > InTimeHint)
		{
			return false;
		}

		const int32 SolutionCycle = CycleTime(MinFrame, MaxFrame, InResult).CycleCount;

		// Reject solutions that occur in a different cycle if we don't allow cycling if(!EnumHasAnyFlags(Flags, EInverseEvaluateFlags::Cycle) && SolutionCycle != TimeHintCycle) { return false; } const double ThisDiff = FMath::Abs((InResult - InTimeHint).AsDecimal()); const int32 CycleDiff = FMath::Abs(SolutionCycle - TimeHintCycle); if (Result.IsSet()) { if (CycleDiff > ResultCycleDiff.GetValue()) { return false; } if (ThisDiff > Difference) { return false; } } Result = InResult; Difference = ThisDiff; ResultCycleDiff = CycleDiff; return true; };
527 Цикл с условием — while (NextInterp.IsValid() && IterationCount < MaxIterations)
529   Операция — ++IterationCount
531   Объявляет — const int32 LocalNumSolutions = NextInterp.InverseEvaluate(InValue, TmpSolutions);
533   Цикл — for (int32 SolutionIndex = 0; SolutionIndex < LocalNumSolutions; ++SolutionIndex)
535     Вызывает ReportSolution(TmpSolutions[SolutionIndex])
538   Если (!Result.IsSet() && EnumHasAnyFlags(Flags, EInverseEvaluateFlags::Forwards))
541     Объявляет — FFrameNumber ThisInterpEnd = NextInterp.GetRange().End;
542     Если (ThisInterpEnd < TNumericLimits<FFrameNumber>::Max())
544       Записывает в NextInterp значение FMovieSceneDoubleChannelImpl::GetInterpolationForTime(this, ThisInterpEnd+1)
545       Переходит к следующей итерации — continue;
550   Выходит из ближайшего цикла или switch — break;
554 Цикл с условием — while (PrevInterp.IsValid() && IterationCount < MaxIterations)
556   Операция — ++IterationCount
558   Объявляет — const int32 LocalNumSolutions = PrevInterp.InverseEvaluate(InValue, TmpSolutions);
559   Цикл — for (int32 SolutionIndex = 0; SolutionIndex < LocalNumSolutions; ++SolutionIndex)
561     Вызывает ReportSolution(TmpSolutions[SolutionIndex])
564   Если (!Result.IsSet())
567     Объявляет — FFrameNumber ThisInterpStart = PrevInterp.GetRange().Start;
568     Если (ThisInterpStart > TNumericLimits<FFrameNumber>::Lowest())
570       Записывает в PrevInterp значение FMovieSceneDoubleChannelImpl::GetInterpolationForTime(this, ThisInterpStart-1)
571       Переходит к следующей итерации — continue;
576   Выходит из ближайшего цикла или switch — break;
579 Возвращает Result
```

<a id="sym-1467432"></a>

## FMovieSceneDoubleChannel::InverseEvaluate::__anona658702d0102

Source/Runtime/MovieScene/Private/Channels/MovieSceneDoubleChannel.cpp, строка 477 · function

```
FMovieSceneDoubleChannel::InverseEvaluate::__anona658702d0102(FFrameTime InResult)
```

Лямбда AST · строки 477–523

```
476 Захват лямбды — [Flags, InTimeHint, TimeHintCycle, MinFrame, MaxFrame, &Result, &Difference, &ResultCycleDiff]
479 Если (!EnumHasAnyFlags(Flags, EInverseEvaluateFlags::Equal) && InResult == InTimeHint)
481   Возвращает false
485 Если (!EnumHasAnyFlags(Flags, EInverseEvaluateFlags::Backwards) && InResult < InTimeHint)
487   Возвращает false
491 Если (!EnumHasAnyFlags(Flags, EInverseEvaluateFlags::Forwards) && InResult > InTimeHint)
493   Возвращает false
496 Объявляет — const int32 SolutionCycle = CycleTime(MinFrame, MaxFrame, InResult).CycleCount;
499 Если (!EnumHasAnyFlags(Flags, EInverseEvaluateFlags::Cycle) && SolutionCycle != TimeHintCycle)
501   Возвращает false
504 Объявляет — const double ThisDiff = FMath::Abs((InResult - InTimeHint).AsDecimal());
505 Объявляет — const int32 CycleDiff = FMath::Abs(SolutionCycle - TimeHintCycle);
507 Если (Result.IsSet())
509   Если (CycleDiff > ResultCycleDiff.GetValue())
511     Возвращает false
513   Если (ThisDiff > Difference)
515     Возвращает false
519 Записывает в Result значение InResult
520 Записывает в Difference значение ThisDiff
521 Записывает в ResultCycleDiff значение CycleDiff
522 Возвращает true
```

<a id="sym-1467433"></a>

## FMovieSceneDoubleChannel::ComputeExtents

Source/Runtime/MovieScene/Private/Channels/MovieSceneDoubleChannel.cpp, строка 582 · function

```
UE::MovieScene::Interpolation::FInterpolationExtents FMovieSceneDoubleChannel::ComputeExtents(FFrameTime StartTime,FFrameTime EndTime) const
```

AST · строки 582–588

```
584 Объявляет — using namespace UE::MovieScene;
585 Объявляет — using namespace UE::MovieScene::Interpolation;
587 Возвращает ComputePiecewiseExtents(FDoubleChannelPiecewiseData{ this }, StartTime, EndTime)
```

<a id="sym-1467434"></a>

## FMovieSceneDoubleChannel::AsPiecewiseCurve

Source/Runtime/MovieScene/Private/Channels/MovieSceneDoubleChannel.cpp, строка 590 · function

```
UE::MovieScene::FPiecewiseCurve FMovieSceneDoubleChannel::AsPiecewiseCurve(bool bWithPreAndPostInfinityExtrap) const
```

AST · строки 590–658

```
592 Объявляет — using namespace UE::MovieScene;
593 Объявляет — using namespace UE::MovieScene::Interpolation;
595 Объявляет — FPiecewiseCurve Curve;
597 Если (Times.Num() == 0)
599   Если (bHasDefaultValue)
601     Вызывает Curve.Values.Add(FCachedInterpolation(FCachedInterpolationRange::Infinite(), FConstantValue(0, DefaultValue)))
603   Возвращает Curve
606 Если (bWithPreAndPostInfinityExtrap && PreInfinityExtrap != RCCE_None)
608   Объявляет — Interpolation::FCachedInterpolation PreExtrap;
609   Если (FMovieSceneDoubleChannelImpl::CacheExtrapolation(this, Times[0] - 1, PreExtrap))
611     Вызывает Curve.Values.Emplace(PreExtrap)
613   Иначе
615     Вызывает ensureMsgf(false, TEXT("Unrepresentable extrapolation mode encountered for piecewise curve"))
619 Вызывает Curve.Values.Reserve(Times.Num())
620 Цикл — for (int32 Index = 0; Index < Times.Num() - 1; ++Index)
622   Объявляет — using namespace UE::MovieScene::Interpolation;
625   Объявляет — const bool bNoRange = Index == Times.Num() - 1 || Times[Index] == Times[Index + 1];
629   Если (bNoRange)
631     Объявляет — FCachedInterpolationRange Range = FCachedInterpolationRange::Only(Times[Index]);
632     Вызывает Curve.Values.Emplace(Range, FConstantValue(Range.Start, Values[Index].Value))
634   Иначе
636     Объявляет — Interpolation::FCachedInterpolation Interp = FMovieSceneDoubleChannelImpl::GetInterpolationForKey(this, Index);
637     Если (ensure(Interp.IsValid()))
639       Вызывает Curve.Values.Add(MoveTemp(Interp))
644 Если (bWithPreAndPostInfinityExtrap && PostInfinityExtrap != RCCE_None)
646   Объявляет — Interpolation::FCachedInterpolation PostExtrap;
647   Если (FMovieSceneDoubleChannelImpl::CacheExtrapolation(this, Times.Last() + 1, PostExtrap))
649     Вызывает Curve.Values.Emplace(PostExtrap)
651   Иначе
653     Вызывает ensureMsgf(false, TEXT("Unrepresentable extrapolation mode encountered for piecewise curve"))
657 Возвращает Curve
```

<a id="sym-1467435"></a>

## GetInterpolationMode

Source/Runtime/MovieScene/Private/Channels/MovieSceneDoubleChannel.cpp, строка 660 · function

```
EMovieSceneKeyInterpolation GetInterpolationMode(FMovieSceneDoubleChannel * InChannel,const FFrameNumber & InTime,EMovieSceneKeyInterpolation DefaultInterpolationMode)
```

AST · строки 660–663

```
662 Возвращает TMovieSceneCurveChannelImpl<FMovieSceneDoubleChannel>::GetInterpolationMode(InChannel, InTime, DefaultInterpolationMode)
```

<a id="sym-1467436"></a>

## AddKeyToChannel

Source/Runtime/MovieScene/Private/Channels/MovieSceneDoubleChannel.cpp, строка 665 · function

```
FKeyHandle AddKeyToChannel(FMovieSceneDoubleChannel * Channel,FFrameNumber InFrameNumber,double InValue,EMovieSceneKeyInterpolation Interpolation)
```

AST · строки 665–668

```
667 Возвращает TMovieSceneCurveChannelImpl<FMovieSceneDoubleChannel>::AddKeyToChannel(Channel, InFrameNumber, InValue, Interpolation)
```

<a id="sym-1467437"></a>

## Dilate

Source/Runtime/MovieScene/Private/Channels/MovieSceneDoubleChannel.cpp, строка 670 · function

```
void Dilate(FMovieSceneDoubleChannel * InChannel,FFrameNumber Origin,double DilationFactor)
```

AST · строки 670–673

```
672 Возвращает TMovieSceneCurveChannelImpl<FMovieSceneDoubleChannel>::Dilate(InChannel, Origin, DilationFactor)
```

<a id="sym-1467438"></a>

## ValueExistsAtTime

Source/Runtime/MovieScene/Private/Channels/MovieSceneDoubleChannel.cpp, строка 675 · function

```
bool ValueExistsAtTime(const FMovieSceneDoubleChannel * InChannel,FFrameNumber InFrameNumber,const FMovieSceneDoubleValue & InValue)
```

AST · строки 675–678

```
677 Возвращает TMovieSceneCurveChannelImpl<FMovieSceneDoubleChannel>::ValueExistsAtTime(InChannel, InFrameNumber, InValue)
```

<a id="sym-1467439"></a>

## ValueExistsAtTime

Source/Runtime/MovieScene/Private/Channels/MovieSceneDoubleChannel.cpp, строка 680 · function

```
bool ValueExistsAtTime(const FMovieSceneDoubleChannel * InChannel,FFrameNumber InFrameNumber,double InValue)
```

AST · строки 680–683

```
682 Возвращает TMovieSceneCurveChannelImpl<FMovieSceneDoubleChannel>::ValueExistsAtTime(InChannel, InFrameNumber, InValue)
```

<a id="sym-1467440"></a>

## ValueExistsAtTime

Source/Runtime/MovieScene/Private/Channels/MovieSceneDoubleChannel.cpp, строка 685 · function

```
bool ValueExistsAtTime(const FMovieSceneDoubleChannel * InChannel,FFrameNumber InFrameNumber,float InValue)
```

AST · строки 685–688

```
687 Возвращает TMovieSceneCurveChannelImpl<FMovieSceneDoubleChannel>::ValueExistsAtTime(InChannel, InFrameNumber, (double)InValue)
```

<a id="sym-1467441"></a>

## AssignValue

Source/Runtime/MovieScene/Private/Channels/MovieSceneDoubleChannel.cpp, строка 690 · function

```
void AssignValue(FMovieSceneDoubleChannel * InChannel,FKeyHandle InKeyHandle,double InValue)
```

AST · строки 690–693

```
692 Возвращает TMovieSceneCurveChannelImpl<FMovieSceneDoubleChannel>::AssignValue(InChannel, InKeyHandle, InValue)
```

<a id="sym-1467442"></a>

## AssignValue

Source/Runtime/MovieScene/Private/Channels/MovieSceneDoubleChannel.cpp, строка 695 · function

```
void AssignValue(FMovieSceneDoubleChannel * InChannel,FKeyHandle InKeyHandle,float InValue)
```

AST · строки 695–698

```
697 Возвращает TMovieSceneCurveChannelImpl<FMovieSceneDoubleChannel>::AssignValue(InChannel, InKeyHandle, (double)InValue)
```

<a id="sym-1467443"></a>

## InvertValue

Source/Runtime/MovieScene/Private/Channels/MovieSceneDoubleChannel.cpp, строка 700 · function

```
void InvertValue(double & InOutValue)
```

AST · строки 700–703

```
702 Записывает в InOutValue значение -InOutValue
```

<a id="sym-1467444"></a>

## ReciprocalValue

Source/Runtime/MovieScene/Private/Channels/MovieSceneDoubleChannel.cpp, строка 705 · function

```
void ReciprocalValue(double & InOutValue)
```

AST · строки 705–713

```
707 Объявляет — double OriginalValue = InOutValue;
709 Если (InOutValue != 0)
711   Записывает в InOutValue значение 1.0 / InOutValue
```

<a id="sym-1467445"></a>

## TransformValue

Source/Runtime/MovieScene/Private/Channels/MovieSceneDoubleChannel.cpp, строка 715 · function

```
void TransformValue(double & InOutValue,const FMovieSceneChannelTraitsTransform<double> & Transform)
```

AST · строки 715–724

```
717 Объявляет — double OriginalValue = InOutValue;
719 Если (Transform.Scale != 0.0)
721   Записывает в InOutValue значение (InOutValue - Transform.Pivot) * Transform.Scale + Transform.Pivot
723 Обновляет InOutValue операцией += с Transform.Offset
```

<a id="sym-1467446"></a>

## FMovieSceneDoubleChannel::AddKeys

Source/Runtime/MovieScene/Private/Channels/MovieSceneDoubleChannel.cpp, строка 726 · function

```
void FMovieSceneDoubleChannel::AddKeys(const TArray<FFrameNumber> & InTimes,const TArray<FMovieSceneDoubleValue> & InValues)
```

AST · строки 726–737

```
728 Вызывает check(InTimes.Num() == InValues.Num())
729 Объявляет — int32 Index = Times.Num();
730 Вызывает Times.Append(InTimes)
731 Вызывает Values.Append(InValues)
732 Цикл — for (; Index < Times.Num(); ++Index)
734   Вызывает KeyHandles.AllocateHandle(Index)
736 Вызывает AutoSetTangents()
```

<a id="sym-1467447"></a>

## FMovieSceneDoubleChannel::UpdateOrAddKeys

Source/Runtime/MovieScene/Private/Channels/MovieSceneDoubleChannel.cpp, строка 739 · function

```
void FMovieSceneDoubleChannel::UpdateOrAddKeys(const TArrayView<const FFrameNumber> InTimes,const TArrayView<FMovieSceneDoubleValue> InValues)
```

AST · строки 739–744

```
741 Вызывает GetData().UpdateOrAddKeys(InTimes, InValues)
743 Вызывает AutoSetTangents()
```

<a id="sym-1467448"></a>

## FMovieSceneDoubleChannel::GetShowCurve

Source/Runtime/MovieScene/Private/Channels/MovieSceneDoubleChannel.cpp, строка 748 · function

```
bool FMovieSceneDoubleChannel::GetShowCurve() const
```

AST · строки 748–751

```
750 Возвращает bShowCurve
```

<a id="sym-1467449"></a>

## FMovieSceneDoubleChannel::SetShowCurve

Source/Runtime/MovieScene/Private/Channels/MovieSceneDoubleChannel.cpp, строка 753 · function

```
void FMovieSceneDoubleChannel::SetShowCurve(bool bInShowCurve)
```

Выполняет присваивание bShowCurve из bInShowCurve. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 753–756

```
755 Записывает в bShowCurve значение bInShowCurve
```

<a id="sym-1467450"></a>

## FMovieSceneDoubleChannel::Serialize

Source/Runtime/MovieScene/Private/Channels/MovieSceneDoubleChannel.cpp, строка 760 · function

```
bool FMovieSceneDoubleChannel::Serialize(FArchive & Ar)
```

Возвращает результат FMovieSceneDoubleChannelImpl::Serialize с аргументами this, Ar. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 760–763

```
762 Возвращает FMovieSceneDoubleChannelImpl::Serialize(this, Ar)
```

<a id="sym-1467451"></a>

## FMovieSceneDoubleChannel::SerializeFromMismatchedTag

Source/Runtime/MovieScene/Private/Channels/MovieSceneDoubleChannel.cpp, строка 765 · function

```
bool FMovieSceneDoubleChannel::SerializeFromMismatchedTag(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

AST · строки 765–802

```
768 Объявляет — const bool bSeralizedFromRichCurve = FMovieSceneDoubleChannelImpl::SerializeFromRichCurve(this, Tag, Slot);
769 Если (bSeralizedFromRichCurve)
771   Возвращает true
775 Объявляет — static const FName FloatChannelName("MovieSceneFloatChannel");
776 Если (Tag.GetType().IsStruct(FloatChannelName))
781   Объявляет — FMovieSceneFloatChannel TempChannel;
790   Вызывает TMovieSceneCurveChannelImpl<FMovieSceneFloatChannel>::CopyChannel(this, &TempChannel)
793   Вызывает FMovieSceneFloatChannel::StaticStruct()->SerializeItem(Slot, &TempChannel, nullptr)
796   Вызывает FMovieSceneDoubleChannelImpl::CopyChannel(&TempChannel, this)
798   Возвращает true
801 Возвращает false
```

<a id="sym-1467452"></a>

## UE::MovieScene::Private::PopulateCurvePoints

Source/Runtime/MovieScene/Private/Channels/MovieSceneDrawBezierCurve.h, строка 25 · prototype

```
requires CSupportsBezierCurvePainting<ChannelType> void UE::MovieScene::Private::PopulateCurvePoints(const ChannelType & InChannel,const FFrameRate & InTickResolution,const double InTimeThreshold,const CurveValueType InValueThreshold,const double InStartTimeSeconds,const double InEndTimeSeconds,TArray<TTuple<double,double>> & OutPoints)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467455)

<a id="sym-1467453"></a>

## UE::MovieScene::Private::RefineCurvePoints

Source/Runtime/MovieScene/Private/Channels/MovieSceneDrawBezierCurve.h, строка 28 · prototype

```
requires CSupportsBezierCurvePainting<ChannelType> void UE::MovieScene::Private::RefineCurvePoints(const ChannelType & InChannel,FFrameRate InTickResolution,double TimeThreshold,CurveValueType ValueThreshold,TArray<TTuple<double,double>> & OutPoints)
```

[Разбор связанной реализации](symbols-1468.md#sym-1467456)

<a id="sym-1467454"></a>

## UE::MovieScene::DrawBezierCurve

Source/Runtime/MovieScene/Private/Channels/MovieSceneDrawBezierCurve.h, строка 43 · function

```
requires CSupportsBezierCurvePainting<ChannelType> void UE::MovieScene::DrawBezierCurve(const ChannelType & InChannel,const FFrameRate & InTickResolution,const double InTimeThreshold,const double InValueThreshold,const double InStartTimeSeconds,const double InEndTimeSeconds,TArray<TTuple<double,double>> & OutInterpolatingPoints)
```

AST · строки 43–100

```
53 Операция — using ChannelValueType = typename ChannelType::ChannelValueType;
56 Операция — using CurveValueType = typename ChannelType::CurveValueType;
58 Объявляет — const ERichCurveExtrapolation PreInfinityExtrapolation = InChannel.PreInfinityExtrap;
59 Объявляет — const ERichCurveExtrapolation PostInfinityExtrapolation = InChannel.PostInfinityExtrap;
61 Объявляет — const TArrayView<const FFrameNumber> Times = InChannel.GetTimes();
62 Объявляет — const TArrayView<const ChannelValueType> Values = InChannel.GetValues();
64 Объявляет — const bool bComplexPreInfinityExtrapolation = PreInfinityExtrapolation == ERichCurveExtrapolation::RCCE_Cycle || PreInfinityExtrapolation == ERichCurveExtrapolation::RCCE_CycleWithOffset || PreInfinityExtrapolation == ERichCurveExtrapolation::RCCE_Oscillate;
69 Объявляет — const bool bComplexPostInfinityExtrapolation = PostInfinityExtrapolation == ERichCurveExtrapolation::RCCE_Cycle || PostInfinityExtrapolation == ERichCurveExtrapolation::RCCE_CycleWithOffset || PostInfinityExtrapolation == ERichCurveExtrapolation::RCCE_Oscillate;
74 Объявляет — const bool bDrawComplexPrePostInfinityExtrapolation = (bComplexPreInfinityExtrapolation || bComplexPostInfinityExtrapolation) && (Times.Num() > 1 && Values.Num() > 1);
78 Если (bDrawComplexPrePostInfinityExtrapolation)
80   Вызывает UE::MovieScene::Private::FMovieSceneDrawInfiniteBezierCurve<ChannelType, ChannelValueType, CurveValueType>( InChannel, InTickResolution, InTimeThreshold, InValueThreshold, InStartTimeSeconds, InEndTimeSeconds, OutInterpolatingPoints)
89 Иначе
91   Вызывает Private::PopulateCurvePoints<ChannelType, ChannelValueType, CurveValueType>( InChannel, InTickResolution, InTimeThreshold, InValueThreshold, InStartTimeSeconds, InEndTimeSeconds, OutInterpolatingPoints)
```

<a id="sym-1467455"></a>

## UE::MovieScene::Private::PopulateCurvePoints

Source/Runtime/MovieScene/Private/Channels/MovieSceneDrawBezierCurve.h, строка 120 · function

```
requires CSupportsBezierCurvePainting<ChannelType> void UE::MovieScene::Private::PopulateCurvePoints(const ChannelType & InChannel,const FFrameRate & InTickResolution,const double InTimeThreshold,const CurveValueType InValueThreshold,const double InStartTimeSeconds,const double InEndTimeSeconds,TArray<TTuple<double,double>> & OutPoints)
```

AST · строки 120–163

```
129 Объявляет — const FFrameNumber StartFrame = (InStartTimeSeconds * InTickResolution).FloorToFrame();
130 Объявляет — const FFrameNumber EndFrame = (InEndTimeSeconds * InTickResolution).CeilToFrame();
132 Объявляет — const TArrayView<const FFrameNumber> Times = InChannel.GetTimes();
133 Объявляет — const TArrayView<const ChannelValueType> Values = InChannel.GetValues();
135 Объявляет — const int32 StartingIndex = Algo::UpperBound(Times, StartFrame);
136 Объявляет — const int32 EndingIndex = Algo::LowerBound(Times, EndFrame);
139 Объявляет — CurveValueType EvaluatedValue;
140 Если (InChannel.Evaluate(StartFrame, EvaluatedValue))
142   Вызывает OutPoints.Emplace(StartFrame / InTickResolution, static_cast<double>(EvaluatedValue))
146 Цикл — for (int32 KeyIndex = StartingIndex; KeyIndex < EndingIndex; ++KeyIndex)
148   Вызывает OutPoints.Emplace(Times[KeyIndex] / InTickResolution, static_cast<double>(Values[KeyIndex].Value))
152 Если (InChannel.Evaluate(EndFrame, EvaluatedValue))
154   Вызывает OutPoints.Emplace(EndFrame / InTickResolution, static_cast<double>(EvaluatedValue))
157 Объявляет — int32 OldSize = OutPoints.Num();
158 Тело цикла — do
160   Записывает в OldSize значение OutPoints.Num()
161   Вызывает Private::RefineCurvePoints<ChannelType, CurveValueType>(InChannel, InTickResolution, InTimeThreshold, InValueThreshold, OutPoints)
158 Условие продолжения — (OldSize != OutPoints.Num())
```

<a id="sym-1467456"></a>

## UE::MovieScene::Private::RefineCurvePoints

Source/Runtime/MovieScene/Private/Channels/MovieSceneDrawBezierCurve.h, строка 177 · function

```
requires CSupportsBezierCurvePainting<ChannelType> void UE::MovieScene::Private::RefineCurvePoints(const ChannelType & InChannel,FFrameRate InTickResolution,double InTimeThreshold,CurveValueType InValueThreshold,TArray<TTuple<double,double>> & OutPoints)
```

AST · строки 177–223

```
184 Объявляет — const float InterpTimes[] = { 0.25f, 0.5f, 0.6f };
186 Цикл — for (int32 Index = 0; Index < OutPoints.Num() - 1; ++Index)
188   Объявляет — TTuple<double, double> Lower = OutPoints[Index];
189   Объявляет — TTuple<double, double> Upper = OutPoints[Index + 1];
191   Если ((Upper.Get<0>() - Lower.Get<0>()) >= InTimeThreshold)
193     Объявляет — bool bSegmentIsLinear = true;
195     Объявляет — TTuple<double, double> Evaluated[UE_ARRAY_COUNT(InterpTimes)] = { TTuple<double, double>(0, 0) };
197     Цикл — for (int32 InterpIndex = 0; InterpIndex < UE_ARRAY_COUNT(InterpTimes); ++InterpIndex)
199       Объявляет — double& EvalTime = Evaluated[InterpIndex].Get<0>();
201       Записывает в EvalTime значение FMath::Lerp(Lower.Get<0>(), Upper.Get<0>(), InterpTimes[InterpIndex])
203       Объявляет — CurveValueType Value = 0.0;
204       Вызывает InChannel.Evaluate(EvalTime * InTickResolution, Value)
206       Объявляет — const CurveValueType LinearValue = FMath::Lerp(Lower.Get<1>(), Upper.Get<1>(), InterpTimes[InterpIndex]);
207       Если (bSegmentIsLinear)
209         Записывает в bSegmentIsLinear значение FMath::IsNearlyEqual(Value, LinearValue, InValueThreshold)
212       Записывает в Evaluated[InterpIndex].Get<1>() значение Value
215     Если (!bSegmentIsLinear)
218       Вызывает OutPoints.Insert(Evaluated, UE_ARRAY_COUNT(Evaluated), Index + 1)
219       Операция — --Index
```

<a id="sym-1467457"></a>

## UE::MovieScene::Private::FMovieSceneDrawInfiniteBezierCurve::FMovieSceneDrawInfiniteBezierCurve

Source/Runtime/MovieScene/Private/Channels/MovieSceneDrawBezierCurve.h, строка 244 · function

```
UE::MovieScene::Private::FMovieSceneDrawInfiniteBezierCurve::FMovieSceneDrawInfiniteBezierCurve(const ChannelType & InChannel,const FFrameRate & InTickResolution,const double & InTimeThreshold,const double & InValueThreshold,const double & InStartTimeSeconds,const double & InEndTimeSeconds,TArray<TTuple<double,double>> & OutInterpolatingPoints)
```

AST · строки 244–365

```
252 Инициализирует — : Channel(InChannel) , TickResolution(InTickResolution) , TimeThreshold(InTimeThreshold) , ValueThreshold(InValueThreshold) , StartTimeSeconds(InStartTimeSeconds) , EndTimeSeconds(InEndTimeSeconds)
259 Записывает в PreInfinityExtrapolation значение InChannel.PreInfinityExtrap
260 Записывает в PostInfinityExtrapolation значение InChannel.PostInfinityExtrap
262 Объявляет — const TArrayView<const FFrameNumber> Times = InChannel.GetTimes();
263 Объявляет — const TArrayView<const ChannelValueType> Values = InChannel.GetValues();
265 Записывает в bComplexPreInfinityExtrapolation значение PreInfinityExtrapolation == ERichCurveExtrapolation::RCCE_Cycle || PreInfinityExtrapolation == ERichCurveExtrapolation::RCCE_CycleWithOffset || PreInfinityExtrapolation == ERichCurveExtrapolation::RCCE_Oscillate
270 Записывает в bComplexPostInfinityExtrapolation значение PostInfinityExtrapolation == ERichCurveExtrapolation::RCCE_Cycle || PostInfinityExtrapolation == ERichCurveExtrapolation::RCCE_CycleWithOffset || PostInfinityExtrapolation == ERichCurveExtrapolation::RCCE_Oscillate
275 Объявляет — const bool bDrawComplexPrePostInfinityExtrapolation = (bComplexPreInfinityExtrapolation || bComplexPostInfinityExtrapolation) && (Times.Num() > 1 && Values.Num() > 1);
279 Если (!ensure(bDrawComplexPrePostInfinityExtrapolation))
281   Вызывает PopulateCurvePoints<ChannelType, ChannelValueType, CurveValueType>( InChannel, InTickResolution, InTimeThreshold, InValueThreshold, InStartTimeSeconds, InEndTimeSeconds, OutInterpolatingPoints)
290   Завершает вызов без значения
293 Записывает в CurveStartSeconds значение Times[0] / TickResolution
294 Записывает в CurveEndSeconds значение Times.Last() / TickResolution
295 Записывает в CurveDurationSeconds значение CurveEndSeconds - CurveStartSeconds
297 Записывает в VisibleCurveStartSeconds значение FMath::Max(CurveStartSeconds, StartTimeSeconds)
298 Записывает в VisibleCurveEndSeconds значение FMath::Min(CurveEndSeconds, EndTimeSeconds)
300 Записывает в PreInfinityDuration значение CurveStartSeconds - StartTimeSeconds
301 Записывает в PostInfinityDuration значение EndTimeSeconds - CurveEndSeconds
303 Записывает в bPreInfinityVisible значение PreInfinityDuration > 0.0
304 Записывает в bPostInfinityVisible значение PostInfinityDuration > 0.0
306 Записывает в bPreInfinityOscillates значение PreInfinityExtrapolation == ERichCurveExtrapolation::RCCE_Oscillate
307 Записывает в bPostInfinityOscillates значение PostInfinityExtrapolation == ERichCurveExtrapolation::RCCE_Oscillate
310 Объявляет — double InterpolationStartSeconds;
311 Объявляет — double InterpolationEndSeconds;
312 Вызывает GetInterpolationRangeSeconds(InterpolationStartSeconds, InterpolationEndSeconds)
314 Объявляет — TArray<TTuple<double, double>> CurveInterpolatingPoints;
315 Вызывает PopulateCurvePoints<ChannelType, ChannelValueType, CurveValueType>( InChannel, TickResolution, TimeThreshold, ValueThreshold, InterpolationStartSeconds, InterpolationEndSeconds, CurveInterpolatingPoints)
326 Если (!CurveInterpolatingPoints.IsEmpty())
328   Если (CurveInterpolatingPoints[0].Get<0>() < CurveStartSeconds)
330     Записывает в CurveInterpolatingPoints[0] значение MakeTuple(CurveStartSeconds, static_cast<double>(Values[0].Value))
333   Если (CurveInterpolatingPoints.Last().Get<0>() > CurveEndSeconds)
335     Записывает в CurveInterpolatingPoints.Last() значение MakeTuple(CurveEndSeconds, static_cast<double>(Values.Last().Value))
340 Если (bPreInfinityVisible)
342   Если (bComplexPreInfinityExtrapolation)
344     Вызывает DrawPreInfinityExtrapolationComplex(CurveInterpolatingPoints, OutInterpolatingPoints)
346   Иначе
348     Вызывает DrawPreInfinityExtrapolationLine(CurveInterpolatingPoints, OutInterpolatingPoints)
352 Вызывает OutInterpolatingPoints.Append(CurveInterpolatingPoints)
354 Если (bPostInfinityVisible)
356   Если (bComplexPostInfinityExtrapolation)
358     Вызывает DrawPostInfinityExtrapolationComplex(CurveInterpolatingPoints, OutInterpolatingPoints)
360   Иначе
362     Вызывает DrawPostInfinityExtrapolationLine(CurveInterpolatingPoints, OutInterpolatingPoints)
```

<a id="sym-1467458"></a>

## UE::MovieScene::Private::FMovieSceneDrawInfiniteBezierCurve::GetInterpolationRangeSeconds

Source/Runtime/MovieScene/Private/Channels/MovieSceneDrawBezierCurve.h, строка 435 · function

```
void UE::MovieScene::Private::FMovieSceneDrawInfiniteBezierCurve::GetInterpolationRangeSeconds(double & OutInterpolationStartSeconds,double & OutInterpolationEndSeconds)
```

AST · строки 435–498

```
438 Объявляет — const double TranslatedPreInfinityStartSeconds = [this]() { if (bPreInfinityVisible && bComplexPreInfinityExtrapolation) { return bPreInfinityOscillates ? CurveStartSeconds : FMath::Max(CurveStartSeconds, CurveEndSeconds - PreInfinityDuration); } else { return VisibleCurveStartSeconds; } }();
452 Объявляет — const double TranslatedPreInfinityEndSeconds = [this]() { if (bPreInfinityVisible && bComplexPreInfinityExtrapolation) { return bPreInfinityOscillates ? FMath::Min(CurveEndSeconds, CurveStartSeconds + PreInfinityDuration) : CurveEndSeconds; } else { return VisibleCurveEndSeconds; } }();
467 Объявляет — const double TranslatedPostInfinityStartSeconds = [this]() { if (bPostInfinityVisible && bComplexPostInfinityExtrapolation) { return bPostInfinityOscillates ? FMath::Max(CurveStartSeconds, CurveEndSeconds - PostInfinityDuration) : CurveStartSeconds; } else { return VisibleCurveStartSeconds; } }();
482 Объявляет — const double TranslatedPostInfinityEndSeconds = [this]() { if (bPostInfinityVisible && bComplexPostInfinityExtrapolation) { return bPostInfinityOscillates ? CurveEndSeconds : FMath::Min(CurveEndSeconds, CurveStartSeconds + PostInfinityDuration); } else { return VisibleCurveEndSeconds; } }();
496 Записывает в OutInterpolationStartSeconds значение FMath::Min3(VisibleCurveStartSeconds, TranslatedPreInfinityStartSeconds, TranslatedPostInfinityStartSeconds)
497 Записывает в OutInterpolationEndSeconds значение FMath::Max3(VisibleCurveEndSeconds, TranslatedPreInfinityEndSeconds, TranslatedPostInfinityEndSeconds)
```

<a id="sym-1467459"></a>

## UE::MovieScene::Private::FMovieSceneDrawInfiniteBezierCurve::GetInterpolationRangeSeconds::__anon45dd77520102

Source/Runtime/MovieScene/Private/Channels/MovieSceneDrawBezierCurve.h, строка 439 · function

```
UE::MovieScene::Private::FMovieSceneDrawInfiniteBezierCurve::GetInterpolationRangeSeconds::__anon45dd77520102()
```

Лямбда AST · строки 439–450

```
438 Захват лямбды — [this]
440 Если (bPreInfinityVisible && bComplexPreInfinityExtrapolation)
442   Возвращает bPreInfinityOscillates ? CurveStartSeconds : FMath::Max(CurveStartSeconds, CurveEndSeconds - PreInfinityDuration)
446 Иначе
448   Возвращает VisibleCurveStartSeconds
```

<a id="sym-1467460"></a>

## UE::MovieScene::Private::FMovieSceneDrawInfiniteBezierCurve::GetInterpolationRangeSeconds::__anon45dd77520202

Source/Runtime/MovieScene/Private/Channels/MovieSceneDrawBezierCurve.h, строка 453 · function

```
UE::MovieScene::Private::FMovieSceneDrawInfiniteBezierCurve::GetInterpolationRangeSeconds::__anon45dd77520202()
```

Лямбда AST · строки 453–464

```
452 Захват лямбды — [this]
454 Если (bPreInfinityVisible && bComplexPreInfinityExtrapolation)
456   Возвращает bPreInfinityOscillates ? FMath::Min(CurveEndSeconds, CurveStartSeconds + PreInfinityDuration) : CurveEndSeconds
460 Иначе
462   Возвращает VisibleCurveEndSeconds
```

<a id="sym-1467461"></a>

## UE::MovieScene::Private::FMovieSceneDrawInfiniteBezierCurve::GetInterpolationRangeSeconds::__anon45dd77520302

Source/Runtime/MovieScene/Private/Channels/MovieSceneDrawBezierCurve.h, строка 468 · function

```
UE::MovieScene::Private::FMovieSceneDrawInfiniteBezierCurve::GetInterpolationRangeSeconds::__anon45dd77520302()
```

Лямбда AST · строки 468–479

```
467 Захват лямбды — [this]
469 Если (bPostInfinityVisible && bComplexPostInfinityExtrapolation)
471   Возвращает bPostInfinityOscillates ? FMath::Max(CurveStartSeconds, CurveEndSeconds - PostInfinityDuration) : CurveStartSeconds
475 Иначе
477   Возвращает VisibleCurveStartSeconds
```

<a id="sym-1467462"></a>

## UE::MovieScene::Private::FMovieSceneDrawInfiniteBezierCurve::GetInterpolationRangeSeconds::__anon45dd77520402

Source/Runtime/MovieScene/Private/Channels/MovieSceneDrawBezierCurve.h, строка 483 · function

```
UE::MovieScene::Private::FMovieSceneDrawInfiniteBezierCurve::GetInterpolationRangeSeconds::__anon45dd77520402()
```

Лямбда AST · строки 483–494

```
482 Захват лямбды — [this]
484 Если (bPostInfinityVisible && bComplexPostInfinityExtrapolation)
486   Возвращает bPostInfinityOscillates ? CurveEndSeconds : FMath::Min(CurveEndSeconds, CurveStartSeconds + PostInfinityDuration)
490 Иначе
492   Возвращает VisibleCurveEndSeconds
```

<a id="sym-1467463"></a>

## UE::MovieScene::Private::FMovieSceneDrawInfiniteBezierCurve::DrawPreInfinityExtrapolationLine

Source/Runtime/MovieScene/Private/Channels/MovieSceneDrawBezierCurve.h, строка 501 · function

```
void UE::MovieScene::Private::FMovieSceneDrawInfiniteBezierCurve::DrawPreInfinityExtrapolationLine(const TArray<TTuple<double,double>> & InCurveInterpolatingPoints,TArray<TTuple<double,double>> & OutInterpolatingPoints)
```

AST · строки 501–528

```
503 Объявляет — const FVector2D FirstKey(InCurveInterpolatingPoints[0].Get<0>(), InCurveInterpolatingPoints[0].Get<1>());
505 Если (PreInfinityExtrapolation == ERichCurveExtrapolation::RCCE_None || PreInfinityExtrapolation == ERichCurveExtrapolation::RCCE_Constant)
508   Вызывает OutInterpolatingPoints.Emplace(StartTimeSeconds, FirstKey.Y)
510 Иначе
510   Если (PreInfinityExtrapolation == ERichCurveExtrapolation::RCCE_Linear)
512     Объявляет — const FFrameNumber StartFrame = (StartTimeSeconds * TickResolution).FloorToFrame();
514     Объявляет — CurveValueType EvaluatedValue;
515     Если (Channel.Evaluate(StartFrame, EvaluatedValue))
517       Вызывает OutInterpolatingPoints.Emplace(StartTimeSeconds, EvaluatedValue)
519     Иначе
521       Вызывает OutInterpolatingPoints.Emplace(StartTimeSeconds, FirstKey.Y)
524   Иначе
526     Вызывает ensureMsgf(0, TEXT("Unhandled enum value"))
```

<a id="sym-1467464"></a>

## UE::MovieScene::Private::FMovieSceneDrawInfiniteBezierCurve::DrawPreInfinityExtrapolationComplex

Source/Runtime/MovieScene/Private/Channels/MovieSceneDrawBezierCurve.h, строка 531 · function

```
void UE::MovieScene::Private::FMovieSceneDrawInfiniteBezierCurve::DrawPreInfinityExtrapolationComplex(const TArray<TTuple<double,double>> & InCurveInterpolatingPoints,TArray<TTuple<double,double>> & OutInterpolatingPoints)
```

AST · строки 531–585

```
533 Объявляет — const FVector2D FirstKey(InCurveInterpolatingPoints[0].Get<0>(), InCurveInterpolatingPoints[0].Get<1>());
534 Объявляет — const FVector2D LastKey(InCurveInterpolatingPoints.Last().Get<0>(), InCurveInterpolatingPoints.Last().Get<1>());
536 Объявляет — const double InfinityOffset = FirstKey.X - StartTimeSeconds;
538 Если (FMath::IsNearlyZero(CurveDurationSeconds))
541   Вызывает OutInterpolatingPoints.Emplace( StartTimeSeconds, FirstKey.Y)
545   Вызывает OutInterpolatingPoints.Emplace( FirstKey.X, FirstKey.Y)
549 Иначе
552   Объявляет — const double StartTime = FirstKey.X;
553   Объявляет — const double ValueOffset = PreInfinityExtrapolation == ERichCurveExtrapolation::RCCE_CycleWithOffset ? LastKey.Y - FirstKey.Y : 0.0;
557   Объявляет — const int32 NumIterations = static_cast<int32>(InfinityOffset / CurveDurationSeconds) + 1;
558   Цикл — for (int32 Iteration = NumIterations; Iteration > 0; Iteration--)
560     Объявляет — const bool bReverse = PreInfinityExtrapolation == ERichCurveExtrapolation::RCCE_Oscillate && Iteration % 2 != 0;
562     Если (bReverse)
564       Цикл — for (int32 PointIndex = InCurveInterpolatingPoints.Num() - 1; PointIndex >= 0; PointIndex--)
567         Объявляет — const double Time = 2 * StartTime + CurveDurationSeconds - InCurveInterpolatingPoints[PointIndex].Get<0>() - CurveDurationSeconds * Iteration;
568         Объявляет — const double Value = InCurveInterpolatingPoints[PointIndex].Get<1>() - ValueOffset * Iteration;
570         Вызывает OutInterpolatingPoints.Emplace(Time, Value)
573     Иначе
575       Перебор — for (const TTuple<double, double>& Point : InCurveInterpolatingPoints)
577         Объявляет — const double Time = Point.Get<0>() - CurveDurationSeconds * Iteration;
578         Объявляет — const double Value = Point.Get<1>() - ValueOffset * Iteration;
580         Вызывает OutInterpolatingPoints.Emplace(Time, Value)
```

<a id="sym-1467465"></a>

## UE::MovieScene::Private::FMovieSceneDrawInfiniteBezierCurve::DrawPostInfinityExtrapolationLine

Source/Runtime/MovieScene/Private/Channels/MovieSceneDrawBezierCurve.h, строка 588 · function

```
void UE::MovieScene::Private::FMovieSceneDrawInfiniteBezierCurve::DrawPostInfinityExtrapolationLine(const TArray<TTuple<double,double>> & InCurveInterpolatingPoints,TArray<TTuple<double,double>> & OutInterpolatingPoints)
```

AST · строки 588–615

```
590 Объявляет — const FVector2D LastKey(InCurveInterpolatingPoints.Last().Get<0>(), InCurveInterpolatingPoints.Last().Get<1>());
592 Если (PostInfinityExtrapolation == ERichCurveExtrapolation::RCCE_None || PostInfinityExtrapolation == ERichCurveExtrapolation::RCCE_Constant)
595   Вызывает OutInterpolatingPoints.Emplace(EndTimeSeconds, LastKey.Y)
597 Иначе
597   Если (PostInfinityExtrapolation == ERichCurveExtrapolation::RCCE_Linear)
599     Объявляет — const FFrameNumber EndFrame = (EndTimeSeconds * TickResolution).CeilToFrame();
601     Объявляет — CurveValueType EvaluatedValue;
602     Если (Channel.Evaluate(EndFrame, EvaluatedValue))
604       Вызывает OutInterpolatingPoints.Emplace(EndTimeSeconds, EvaluatedValue)
606     Иначе
608       Вызывает OutInterpolatingPoints.Emplace(EndTimeSeconds, LastKey.Y)
611   Иначе
613     Вызывает ensureMsgf(0, TEXT("Unhandled enum value"))
```

<a id="sym-1467466"></a>

## UE::MovieScene::Private::FMovieSceneDrawInfiniteBezierCurve::DrawPostInfinityExtrapolationComplex

Source/Runtime/MovieScene/Private/Channels/MovieSceneDrawBezierCurve.h, строка 618 · function

```
void UE::MovieScene::Private::FMovieSceneDrawInfiniteBezierCurve::DrawPostInfinityExtrapolationComplex(const TArray<TTuple<double,double>> & InCurveInterpolatingPoints,TArray<TTuple<double,double>> & OutInterpolatingPoints)
```

AST · строки 618–672

```
620 Объявляет — const FVector2D FirstKey(InCurveInterpolatingPoints[0].Get<0>(), InCurveInterpolatingPoints[0].Get<1>());
621 Объявляет — const FVector2D LastKey(InCurveInterpolatingPoints.Last().Get<0>(), InCurveInterpolatingPoints.Last().Get<1>());
623 Объявляет — const double InfinityOffset = EndTimeSeconds - LastKey.X;
625 Если (FMath::IsNearlyZero(CurveDurationSeconds))
628   Вызывает OutInterpolatingPoints.Emplace( LastKey.X, LastKey.Y)
632   Вызывает OutInterpolatingPoints.Emplace( EndTimeSeconds, LastKey.Y)
636 Иначе
639   Объявляет — const double StartTime = FirstKey.X;
640   Объявляет — const double ValueOffset = PostInfinityExtrapolation == ERichCurveExtrapolation::RCCE_CycleWithOffset ? LastKey.Y - FirstKey.Y : 0.0;
644   Объявляет — const int32 NumIterations = static_cast<int32>(InfinityOffset / CurveDurationSeconds) + 1;
645   Цикл — for (int32 Iteration = 1; Iteration <= NumIterations; Iteration++)
647     Объявляет — const bool bReverse = PostInfinityExtrapolation == ERichCurveExtrapolation::RCCE_Oscillate && Iteration % 2 != 0;
649     Если (bReverse)
651       Цикл — for (int32 PointIndex = InCurveInterpolatingPoints.Num() - 1; PointIndex >= 0; PointIndex--)
654         Объявляет — const double Time = 2 * StartTime + CurveDurationSeconds - InCurveInterpolatingPoints[PointIndex].Get<0>() + CurveDurationSeconds * Iteration;
655         Объявляет — const double Value = InCurveInterpolatingPoints[PointIndex].Get<1>() - ValueOffset * Iteration;
657         Вызывает OutInterpolatingPoints.Emplace(Time, Value)
660     Иначе
662       Перебор — for (const TTuple<double, double>& Point : InCurveInterpolatingPoints)
664         Объявляет — const double Time = Point.Get<0>() + CurveDurationSeconds * Iteration;
665         Объявляет — const double Value = Point.Get<1>() + ValueOffset * Iteration;
667         Вызывает OutInterpolatingPoints.Emplace(Time, Value)
```

<a id="sym-1467467"></a>

## UE::MovieScene::OnRemapChannelKeyTime

Source/Runtime/MovieScene/Private/Channels/MovieSceneFloatChannel.cpp, строка 23 · function

```
void UE::MovieScene::OnRemapChannelKeyTime(const FMovieSceneChannel * Channel,const IRetimingInterface & Retimer,FFrameNumber PreviousTime,FFrameNumber CurrentTime,FMovieSceneFloatValue & InOutValue)
```

AST · строки 23–53

```
25 Если (InOutValue.InterpMode == ERichCurveInterpMode::RCIM_Cubic)
29   Объявляет — FFrameTime Diff = 0.25 * static_cast<const FMovieSceneFloatChannel*>(Channel)->GetTickResolution();
31   Объявляет — const double StretchFactor = (Retimer.RemapTime(FFrameTime(PreviousTime + Diff)) - CurrentTime).AsDecimal() / Diff.AsDecimal();
32   Если (!FMath::IsNearlyEqual(StretchFactor, 1.0) && !FMath::IsNearlyEqual(StretchFactor, 0.0))
34     Если (InOutValue.Tangent.ArriveTangent != 0.0)
36       Записывает в InOutValue.Tangent.ArriveTangent значение static_cast<float>(InOutValue.Tangent.ArriveTangent / StretchFactor)
38     Иначе
40       Записывает в InOutValue.Tangent.ArriveTangentWeight значение static_cast<float>(InOutValue.Tangent.ArriveTangentWeight * StretchFactor)
43     Если (InOutValue.Tangent.LeaveTangent != 0.0)
45       Записывает в InOutValue.Tangent.LeaveTangent значение static_cast<float>(InOutValue.Tangent.LeaveTangent / StretchFactor)
47     Иначе
49       Записывает в InOutValue.Tangent.LeaveTangentWeight значение static_cast<float>(InOutValue.Tangent.LeaveTangentWeight * StretchFactor)
```

<a id="sym-1467468"></a>

## UE::MovieScene::Interpolation::FFloatChannelPiecewiseData::HasDefaultValue

Source/Runtime/MovieScene/Private/Channels/MovieSceneFloatChannel.cpp, строка 62 · function

```
bool UE::MovieScene::Interpolation::FFloatChannelPiecewiseData::HasDefaultValue() const
```

AST · строки 62–65

```
64 Возвращает Channel->GetDefault().IsSet()
```

<a id="sym-1467469"></a>

## UE::MovieScene::Interpolation::FFloatChannelPiecewiseData::GetDefaultValue

Source/Runtime/MovieScene/Private/Channels/MovieSceneFloatChannel.cpp, строка 66 · function

```
double UE::MovieScene::Interpolation::FFloatChannelPiecewiseData::GetDefaultValue() const
```

AST · строки 66–69

```
68 Возвращает Channel->GetDefault().Get(0.0)
```

<a id="sym-1467470"></a>

## UE::MovieScene::Interpolation::FFloatChannelPiecewiseData::PreExtrapolate

Source/Runtime/MovieScene/Private/Channels/MovieSceneFloatChannel.cpp, строка 70 · function

```
double UE::MovieScene::Interpolation::FFloatChannelPiecewiseData::PreExtrapolate(const FFrameTime & InTime) const
```

AST · строки 70–75

```
72 Объявляет — float Result = 0.0;
73 Вызывает TMovieSceneCurveChannelImpl<FMovieSceneFloatChannel>::Evaluate(Channel, InTime, Result)
74 Возвращает Result
```

<a id="sym-1467471"></a>

## UE::MovieScene::Interpolation::FFloatChannelPiecewiseData::PostExtrapolate

Source/Runtime/MovieScene/Private/Channels/MovieSceneFloatChannel.cpp, строка 76 · function

```
double UE::MovieScene::Interpolation::FFloatChannelPiecewiseData::PostExtrapolate(const FFrameTime & InTime) const
```

AST · строки 76–81

```
78 Объявляет — float Result = 0.0;
79 Вызывает TMovieSceneCurveChannelImpl<FMovieSceneFloatChannel>::Evaluate(Channel, InTime, Result)
80 Возвращает Result
```

<a id="sym-1467472"></a>

## UE::MovieScene::Interpolation::FFloatChannelPiecewiseData::NumPieces

Source/Runtime/MovieScene/Private/Channels/MovieSceneFloatChannel.cpp, строка 82 · function

```
int32 UE::MovieScene::Interpolation::FFloatChannelPiecewiseData::NumPieces() const
```

AST · строки 82–85

```
84 Возвращает FMath::Max(0, Channel->GetData().GetValues().Num() - 1)
```

<a id="sym-1467473"></a>

## UE::MovieScene::Interpolation::FFloatChannelPiecewiseData::GetIndexOfPieceByTime

Source/Runtime/MovieScene/Private/Channels/MovieSceneFloatChannel.cpp, строка 86 · function

```
int32 UE::MovieScene::Interpolation::FFloatChannelPiecewiseData::GetIndexOfPieceByTime(const FFrameTime & Time) const
```

AST · строки 86–90

```
88 Объявляет — TArrayView<const FFrameNumber> Times = Channel->GetData().GetTimes();
89 Возвращает FMath::Max(Algo::UpperBound(Times, Time)-1, 0)
```

<a id="sym-1467474"></a>

## UE::MovieScene::Interpolation::FFloatChannelPiecewiseData::GetPieceByIndex

Source/Runtime/MovieScene/Private/Channels/MovieSceneFloatChannel.cpp, строка 91 · function

```
Interpolation::FCachedInterpolation UE::MovieScene::Interpolation::FFloatChannelPiecewiseData::GetPieceByIndex(int32 Index) const
```

AST · строки 91–94

```
93 Возвращает TMovieSceneCurveChannelImpl<FMovieSceneFloatChannel>::GetInterpolationForKey(Channel, Index)
```

<a id="sym-1467475"></a>

## UE::MovieScene::Interpolation::FFloatChannelPiecewiseData::GetPieceByTime

Source/Runtime/MovieScene/Private/Channels/MovieSceneFloatChannel.cpp, строка 95 · function

```
Interpolation::FCachedInterpolation UE::MovieScene::Interpolation::FFloatChannelPiecewiseData::GetPieceByTime(const FFrameTime & Time) const
```

AST · строки 95–98

```
97 Возвращает TMovieSceneCurveChannelImpl<FMovieSceneFloatChannel>::GetInterpolationForTime(Channel, Time)
```

<a id="sym-1467476"></a>

## UE::MovieScene::Interpolation::FFloatChannelPiecewiseData::GetFiniteStart

Source/Runtime/MovieScene/Private/Channels/MovieSceneFloatChannel.cpp, строка 99 · function

```
FFrameNumber UE::MovieScene::Interpolation::FFloatChannelPiecewiseData::GetFiniteStart() const
```

AST · строки 99–102

```
101 Возвращает Channel->GetData().GetTimes()[0]
```

<a id="sym-1467477"></a>

## UE::MovieScene::Interpolation::FFloatChannelPiecewiseData::GetFiniteEnd

Source/Runtime/MovieScene/Private/Channels/MovieSceneFloatChannel.cpp, строка 103 · function

```
FFrameNumber UE::MovieScene::Interpolation::FFloatChannelPiecewiseData::GetFiniteEnd() const
```

AST · строки 103–106

```
105 Возвращает Channel->GetData().GetTimes().Last()
```

<a id="sym-1467478"></a>

## UE::MovieScene::Interpolation::FFloatChannelPiecewiseData::GetPreExtrapolation

Source/Runtime/MovieScene/Private/Channels/MovieSceneFloatChannel.cpp, строка 107 · function

```
ERichCurveExtrapolation UE::MovieScene::Interpolation::FFloatChannelPiecewiseData::GetPreExtrapolation() const
```

AST · строки 107–110

```
109 Возвращает Channel->PreInfinityExtrap
```

<a id="sym-1467479"></a>

## UE::MovieScene::Interpolation::FFloatChannelPiecewiseData::GetPostExtrapolation

Source/Runtime/MovieScene/Private/Channels/MovieSceneFloatChannel.cpp, строка 111 · function

```
ERichCurveExtrapolation UE::MovieScene::Interpolation::FFloatChannelPiecewiseData::GetPostExtrapolation() const
```

AST · строки 111–114

```
113 Возвращает Channel->PostInfinityExtrap
```

<a id="sym-1467480"></a>

## UE::MovieScene::Interpolation::FFloatChannelPiecewiseData::GetStartingValue

Source/Runtime/MovieScene/Private/Channels/MovieSceneFloatChannel.cpp, строка 115 · function

```
double UE::MovieScene::Interpolation::FFloatChannelPiecewiseData::GetStartingValue() const
```

AST · строки 115–118

```
117 Возвращает Channel->GetData().GetValues()[0].Value
```

<a id="sym-1467481"></a>

## UE::MovieScene::Interpolation::FFloatChannelPiecewiseData::GetEndingValue

Source/Runtime/MovieScene/Private/Channels/MovieSceneFloatChannel.cpp, строка 119 · function

```
double UE::MovieScene::Interpolation::FFloatChannelPiecewiseData::GetEndingValue() const
```

AST · строки 119–122

```
121 Возвращает Channel->GetData().GetValues().Last().Value
```

<a id="sym-1467482"></a>

## FMovieSceneFloatValue::Serialize

Source/Runtime/MovieScene/Private/Channels/MovieSceneFloatChannel.cpp, строка 127 · function

```
bool FMovieSceneFloatValue::Serialize(FArchive & Ar)
```

AST · строки 127–130

```
129 Возвращает TMovieSceneCurveChannelImpl<FMovieSceneFloatChannel>::SerializeChannelValue(*this, Ar)
```

<a id="sym-1467483"></a>

## FMovieSceneFloatValue::operator ==

Source/Runtime/MovieScene/Private/Channels/MovieSceneFloatChannel.cpp, строка 132 · function

```
bool FMovieSceneFloatValue::operator ==(const FMovieSceneFloatValue & FloatValue) const
```

AST · строки 132–135

```
134 Возвращает (Value == FloatValue.Value) && (InterpMode == FloatValue.InterpMode) && (TangentMode == FloatValue.TangentMode) && (Tangent == FloatValue.Tangent)
```

<a id="sym-1467484"></a>

## FMovieSceneFloatValue::operator !=

Source/Runtime/MovieScene/Private/Channels/MovieSceneFloatChannel.cpp, строка 137 · function

```
bool FMovieSceneFloatValue::operator !=(const FMovieSceneFloatValue & Other) const
```

AST · строки 137–140

```
139 Возвращает !(*this == Other)
```

<a id="sym-1467485"></a>

## FMovieSceneFloatChannel::FMovieSceneFloatChannel

Source/Runtime/MovieScene/Private/Channels/MovieSceneFloatChannel.cpp, строка 142 · function

```
FMovieSceneFloatChannel::FMovieSceneFloatChannel()
```

AST · строки 142–151

```
143 Инициализирует — : PreInfinityExtrap(RCCE_Constant) , PostInfinityExtrap(RCCE_Constant) , DefaultValue(0.f) , bHasDefaultValue(false) #if WITH_EDITORONLY_DATA , bShowCurve(false)
150 Пустое тело функции.
```

<a id="sym-1467486"></a>

## FMovieSceneFloatChannel::~FMovieSceneFloatChannel

Source/Runtime/MovieScene/Private/Channels/MovieSceneFloatChannel.cpp, строка 153 · prototype

```
FMovieSceneFloatChannel::~FMovieSceneFloatChannel()
```

Явное объявление · строки 153–153

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1467487"></a>

## FMovieSceneFloatChannel::ComputeExtents

Source/Runtime/MovieScene/Private/Channels/MovieSceneFloatChannel.cpp, строка 155 · function

```
UE::MovieScene::Interpolation::FInterpolationExtents FMovieSceneFloatChannel::ComputeExtents(FFrameTime StartTime,FFrameTime EndTime) const
```

AST · строки 155–161

```
157 Объявляет — using namespace UE::MovieScene;
158 Объявляет — using namespace UE::MovieScene::Interpolation;
160 Возвращает ComputePiecewiseExtents(FFloatChannelPiecewiseData{ this }, StartTime, EndTime)
```

<a id="sym-1467488"></a>

## FMovieSceneFloatChannel::AsPiecewiseCurve

Source/Runtime/MovieScene/Private/Channels/MovieSceneFloatChannel.cpp, строка 163 · function

```
UE::MovieScene::FPiecewiseCurve FMovieSceneFloatChannel::AsPiecewiseCurve(bool bWithPreAndPostInfinityExtrap) const
```

AST · строки 163–231

```
165 Объявляет — using namespace UE::MovieScene;
166 Объявляет — using namespace UE::MovieScene::Interpolation;
168 Объявляет — FPiecewiseCurve Curve;
170 Если (Times.IsEmpty())
172   Если (bHasDefaultValue)
174     Вызывает Curve.Values.Add(FCachedInterpolation(FCachedInterpolationRange::Infinite(), FConstantValue(0, DefaultValue)))
176   Возвращает Curve
179 Если (bWithPreAndPostInfinityExtrap && PreInfinityExtrap != RCCE_None)
181   Объявляет — Interpolation::FCachedInterpolation PreExtrap;
182   Если (FMovieSceneFloatChannelImpl::CacheExtrapolation(this, Times[0] - 1, PreExtrap))
184     Вызывает Curve.Values.Emplace(PreExtrap)
186   Иначе
188     Вызывает ensureMsgf(false, TEXT("Unrepresentable extrapolation mode encountered for piecewise curve"))
192 Вызывает Curve.Values.Reserve(Times.Num())
193 Цикл — for (int32 Index = 0; Index < Times.Num() - 1; ++Index)
195   Объявляет — using namespace UE::MovieScene::Interpolation;
198   Объявляет — const bool bNoRange = Index == Times.Num() - 1 || Times[Index] == Times[Index + 1];
202   Если (bNoRange)
204     Объявляет — FCachedInterpolationRange Range = FCachedInterpolationRange::Only(Times[Index]);
205     Вызывает Curve.Values.Emplace(Range, FConstantValue(Range.Start, Values[Index].Value))
207   Иначе
209     Объявляет — Interpolation::FCachedInterpolation Interp = FMovieSceneFloatChannelImpl::GetInterpolationForKey(this, Index);
210     Если (ensure(Interp.IsValid()))
212       Вызывает Curve.Values.Add(MoveTemp(Interp))
217 Если (bWithPreAndPostInfinityExtrap && PostInfinityExtrap != RCCE_None)
219   Объявляет — Interpolation::FCachedInterpolation PostExtrap;
220   Если (FMovieSceneFloatChannelImpl::CacheExtrapolation(this, Times.Last() + 1, PostExtrap))
222     Вызывает Curve.Values.Emplace(PostExtrap)
224   Иначе
226     Вызывает ensureMsgf(false, TEXT("Unrepresentable extrapolation mode encountered for piecewise curve"))
230 Возвращает Curve
```

<a id="sym-1467489"></a>

## FMovieSceneFloatChannel::AddConstantKey

Source/Runtime/MovieScene/Private/Channels/MovieSceneFloatChannel.cpp, строка 233 · function

```
int32 FMovieSceneFloatChannel::AddConstantKey(FFrameNumber InTime,float InValue)
```

Возвращает результат FMovieSceneFloatChannelImpl::AddConstantKey с аргументами this, InTime, InValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 233–236

```
235 Возвращает FMovieSceneFloatChannelImpl::AddConstantKey(this, InTime, InValue)
```

<a id="sym-1467490"></a>

## FMovieSceneFloatChannel::AddLinearKey

Source/Runtime/MovieScene/Private/Channels/MovieSceneFloatChannel.cpp, строка 238 · function

```
int32 FMovieSceneFloatChannel::AddLinearKey(FFrameNumber InTime,float InValue)
```

Возвращает результат FMovieSceneFloatChannelImpl::AddLinearKey с аргументами this, InTime, InValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 238–241

```
240 Возвращает FMovieSceneFloatChannelImpl::AddLinearKey(this, InTime, InValue)
```

<a id="sym-1467491"></a>

## FMovieSceneFloatChannel::AddCubicKey

Source/Runtime/MovieScene/Private/Channels/MovieSceneFloatChannel.cpp, строка 243 · function

```
int32 FMovieSceneFloatChannel::AddCubicKey(FFrameNumber InTime,float InValue,ERichCurveTangentMode TangentMode,const FMovieSceneTangentData & Tangent)
```

Возвращает результат FMovieSceneFloatChannelImpl::AddCubicKey с аргументами this, InTime, InValue, TangentMode, Tangent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 243–246

```
245 Возвращает FMovieSceneFloatChannelImpl::AddCubicKey(this, InTime, InValue, TangentMode, Tangent)
```

<a id="sym-1467492"></a>

## FMovieSceneFloatChannel::Evaluate

Source/Runtime/MovieScene/Private/Channels/MovieSceneFloatChannel.cpp, строка 248 · function

```
bool FMovieSceneFloatChannel::Evaluate(FFrameTime InTime,float & OutValue) const
```

Возвращает результат FMovieSceneFloatChannelImpl::Evaluate с аргументами this, InTime, OutValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 248–251

```
250 Возвращает FMovieSceneFloatChannelImpl::Evaluate(this, InTime, OutValue)
```

<a id="sym-1467493"></a>

## FMovieSceneFloatChannel::GetInterpolationForTime

Source/Runtime/MovieScene/Private/Channels/MovieSceneFloatChannel.cpp, строка 253 · function

```
UE::MovieScene::Interpolation::FCachedInterpolation FMovieSceneFloatChannel::GetInterpolationForTime(FFrameTime InTime) const
```

Возвращает результат FMovieSceneFloatChannelImpl::GetInterpolationForTime с аргументами this, InTime. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 253–256

```
255 Возвращает FMovieSceneFloatChannelImpl::GetInterpolationForTime(this, InTime)
```

<a id="sym-1467494"></a>

## FMovieSceneFloatChannel::Set

Source/Runtime/MovieScene/Private/Channels/MovieSceneFloatChannel.cpp, строка 258 · function

```
void FMovieSceneFloatChannel::Set(TArray<FFrameNumber> InTimes,TArray<FMovieSceneFloatValue> InValues)
```

Передаёт управление FMovieSceneFloatChannelImpl::Set с аргументами this, InTimes, InValues. Сам вызов записан как отдельная инструкция.

AST · строки 258–261

```
260 Вызывает FMovieSceneFloatChannelImpl::Set(this, InTimes, InValues)
```

<a id="sym-1467495"></a>

## FMovieSceneFloatChannel::SetKeysOnly

Source/Runtime/MovieScene/Private/Channels/MovieSceneFloatChannel.cpp, строка 263 · function

```
void FMovieSceneFloatChannel::SetKeysOnly(TArrayView<FFrameNumber> InTimes,TArrayView<FMovieSceneFloatValue> InValues)
```

AST · строки 263–271

```
265 Вызывает check(InTimes.Num() == InValues.Num())
267 Записывает в Times значение MoveTemp(InTimes)
268 Записывает в Values значение MoveTemp(InValues)
270 Вызывает KeyHandles.Reset()
```

<a id="sym-1467496"></a>

## FMovieSceneFloatChannel::AutoSetTangents

Source/Runtime/MovieScene/Private/Channels/MovieSceneFloatChannel.cpp, строка 273 · function

```
void FMovieSceneFloatChannel::AutoSetTangents(float Tension)
```

Передаёт управление FMovieSceneFloatChannelImpl::AutoSetTangents с аргументами this, Tension. Сам вызов записан как отдельная инструкция.

AST · строки 273–276

```
275 Вызывает FMovieSceneFloatChannelImpl::AutoSetTangents(this, Tension)
```

<a id="sym-1467497"></a>

## FMovieSceneFloatChannel::PopulateCurvePoints

Source/Runtime/MovieScene/Private/Channels/MovieSceneFloatChannel.cpp, строка 278 · function

```
void FMovieSceneFloatChannel::PopulateCurvePoints(double StartTimeSeconds,double EndTimeSeconds,double TimeThreshold,float ValueThreshold,FFrameRate InTickResolution,TArray<TTuple<double,double>> & InOutPoints) const
```

Передаёт управление FMovieSceneFloatChannelImpl::PopulateCurvePoints с аргументами this, StartTimeSeconds, EndTimeSeconds, TimeThreshold, ValueThreshold, InTickResolution, InOutPoints. Сам вызов записан как отдельная инструкция.

AST · строки 278–281

```
280 Вызывает FMovieSceneFloatChannelImpl::PopulateCurvePoints(this, StartTimeSeconds, EndTimeSeconds, TimeThreshold, ValueThreshold, InTickResolution, InOutPoints)
```

<a id="sym-1467498"></a>

## FMovieSceneFloatChannel::GetKeys

Source/Runtime/MovieScene/Private/Channels/MovieSceneFloatChannel.cpp, строка 283 · function

```
void FMovieSceneFloatChannel::GetKeys(const TRange<FFrameNumber> & WithinRange,TArray<FFrameNumber> * OutKeyTimes,TArray<FKeyHandle> * OutKeyHandles)
```

AST · строки 283–286

```
285 Вызывает GetData().GetKeys(WithinRange, OutKeyTimes, OutKeyHandles)
```

<a id="sym-1467499"></a>

## FMovieSceneFloatChannel::GetKeyTimes

Source/Runtime/MovieScene/Private/Channels/MovieSceneFloatChannel.cpp, строка 288 · function

```
void FMovieSceneFloatChannel::GetKeyTimes(TArrayView<const FKeyHandle> InHandles,TArrayView<FFrameNumber> OutKeyTimes)
```

AST · строки 288–291

```
290 Вызывает GetData().GetKeyTimes(InHandles, OutKeyTimes)
```

<a id="sym-1467500"></a>

## FMovieSceneFloatChannel::SetKeyTimes

Source/Runtime/MovieScene/Private/Channels/MovieSceneFloatChannel.cpp, строка 293 · function

```
void FMovieSceneFloatChannel::SetKeyTimes(TArrayView<const FKeyHandle> InHandles,TArrayView<const FFrameNumber> InKeyTimes)
```

AST · строки 293–297

```
295 Вызывает GetData().SetKeyTimes(InHandles, InKeyTimes)
296 Вызывает AutoSetTangents()
```

<a id="sym-1467501"></a>

## FMovieSceneFloatChannel::DuplicateKeys

Source/Runtime/MovieScene/Private/Channels/MovieSceneFloatChannel.cpp, строка 299 · function

```
void FMovieSceneFloatChannel::DuplicateKeys(TArrayView<const FKeyHandle> InHandles,TArrayView<FKeyHandle> OutNewHandles)
```

AST · строки 299–302

```
301 Вызывает GetData().DuplicateKeys(InHandles, OutNewHandles)
```

<a id="sym-1467502"></a>

## FMovieSceneFloatChannel::DeleteKeys

Source/Runtime/MovieScene/Private/Channels/MovieSceneFloatChannel.cpp, строка 304 · function

```
void FMovieSceneFloatChannel::DeleteKeys(TArrayView<const FKeyHandle> InHandles)
```

AST · строки 304–308

```
306 Вызывает GetData().DeleteKeys(InHandles)
307 Вызывает AutoSetTangents()
```

<a id="sym-1467503"></a>

## FMovieSceneFloatChannel::DeleteKeysFrom

Source/Runtime/MovieScene/Private/Channels/MovieSceneFloatChannel.cpp, строка 310 · function

```
void FMovieSceneFloatChannel::DeleteKeysFrom(FFrameNumber InTime,bool bDeleteKeysBefore)
```

AST · строки 310–314

```
312 Вызывает FMovieSceneFloatChannelImpl::DeleteKeysFrom(this, InTime, bDeleteKeysBefore)
313 Вызывает AutoSetTangents()
```

<a id="sym-1467504"></a>

## FMovieSceneFloatChannel::RemapTimes

Source/Runtime/MovieScene/Private/Channels/MovieSceneFloatChannel.cpp, строка 316 · function

```
void FMovieSceneFloatChannel::RemapTimes(const UE::MovieScene::IRetimingInterface & Retimer)
```

Передаёт управление FMovieSceneFloatChannelImpl::RemapTimes с аргументами this, Retimer. Сам вызов записан как отдельная инструкция.

AST · строки 316–319

```
318 Вызывает FMovieSceneFloatChannelImpl::RemapTimes(this, Retimer)
```

<a id="sym-1467505"></a>

## FMovieSceneFloatChannel::ComputeEffectiveRange

Source/Runtime/MovieScene/Private/Channels/MovieSceneFloatChannel.cpp, строка 321 · function

```
TRange<FFrameNumber> FMovieSceneFloatChannel::ComputeEffectiveRange() const
```

AST · строки 321–324

```
323 Возвращает GetData().GetTotalRange()
```

<a id="sym-1467506"></a>

## FMovieSceneFloatChannel::GetNumKeys

Source/Runtime/MovieScene/Private/Channels/MovieSceneFloatChannel.cpp, строка 326 · function

```
int32 FMovieSceneFloatChannel::GetNumKeys() const
```

Возвращает результат Times.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 326–329

```
328 Возвращает Times.Num()
```

<a id="sym-1467507"></a>

## FMovieSceneFloatChannel::Reset

Source/Runtime/MovieScene/Private/Channels/MovieSceneFloatChannel.cpp, строка 331 · function

```
void FMovieSceneFloatChannel::Reset()
```

AST · строки 331–337

```
333 Вызывает Times.Reset()
334 Вызывает Values.Reset()
335 Вызывает KeyHandles.Reset()
336 Записывает в bHasDefaultValue значение false
```

<a id="sym-1467508"></a>

## FMovieSceneFloatChannel::PostEditChange

Source/Runtime/MovieScene/Private/Channels/MovieSceneFloatChannel.cpp, строка 339 · function

```
void FMovieSceneFloatChannel::PostEditChange()
```

Передаёт управление AutoSetTangents без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 339–342

```
341 Вызывает AutoSetTangents()
```

<a id="sym-1467509"></a>

## FMovieSceneFloatChannel::Offset

Source/Runtime/MovieScene/Private/Channels/MovieSceneFloatChannel.cpp, строка 344 · function

```
void FMovieSceneFloatChannel::Offset(FFrameNumber DeltaPosition)
```

AST · строки 344–348

```
346 Вызывает GetData().Offset(DeltaPosition)
347 Вызывает AutoSetTangents()
```

<a id="sym-1467510"></a>

## FMovieSceneFloatChannel::GetHandle

Source/Runtime/MovieScene/Private/Channels/MovieSceneFloatChannel.cpp, строка 350 · function

```
FKeyHandle FMovieSceneFloatChannel::GetHandle(int32 Index)
```

AST · строки 350–353

```
352 Возвращает GetData().GetHandle(Index)
```

<a id="sym-1467511"></a>

## FMovieSceneFloatChannel::GetIndex

Source/Runtime/MovieScene/Private/Channels/MovieSceneFloatChannel.cpp, строка 355 · function

```
int32 FMovieSceneFloatChannel::GetIndex(FKeyHandle Handle)
```

AST · строки 355–358

```
357 Возвращает GetData().GetIndex(Handle)
```

<a id="sym-1467512"></a>

## FMovieSceneFloatChannel::Optimize

Source/Runtime/MovieScene/Private/Channels/MovieSceneFloatChannel.cpp, строка 360 · function

```
void FMovieSceneFloatChannel::Optimize(const FKeyDataOptimizationParams & Params)
```

Передаёт управление FMovieSceneFloatChannelImpl::Optimize с аргументами this, Params. Сам вызов записан как отдельная инструкция.

AST · строки 360–363

```
362 Вызывает FMovieSceneFloatChannelImpl::Optimize(this, Params)
```

<a id="sym-1467513"></a>

## FMovieSceneFloatChannel::ClearDefault

Source/Runtime/MovieScene/Private/Channels/MovieSceneFloatChannel.cpp, строка 365 · function

```
void FMovieSceneFloatChannel::ClearDefault()
```

Выполняет присваивание bHasDefaultValue из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 365–368

```
367 Записывает в bHasDefaultValue значение false
```

<a id="sym-1467514"></a>

## GetInterpolationMode

Source/Runtime/MovieScene/Private/Channels/MovieSceneFloatChannel.cpp, строка 370 · function

```
EMovieSceneKeyInterpolation GetInterpolationMode(FMovieSceneFloatChannel * InChannel,const FFrameNumber & InTime,EMovieSceneKeyInterpolation DefaultInterpolationMode)
```

AST · строки 370–373

```
372 Возвращает TMovieSceneCurveChannelImpl<FMovieSceneFloatChannel>::GetInterpolationMode(InChannel, InTime, DefaultInterpolationMode)
```

<a id="sym-1467515"></a>

## AddKeyToChannel

Source/Runtime/MovieScene/Private/Channels/MovieSceneFloatChannel.cpp, строка 375 · function

```
FKeyHandle AddKeyToChannel(FMovieSceneFloatChannel * Channel,FFrameNumber InFrameNumber,float InValue,EMovieSceneKeyInterpolation Interpolation)
```

AST · строки 375–378

```
377 Возвращает TMovieSceneCurveChannelImpl<FMovieSceneFloatChannel>::AddKeyToChannel(Channel, InFrameNumber, InValue, Interpolation)
```

<a id="sym-1467516"></a>

## Dilate

Source/Runtime/MovieScene/Private/Channels/MovieSceneFloatChannel.cpp, строка 380 · function

```
void Dilate(FMovieSceneFloatChannel * InChannel,FFrameNumber Origin,float DilationFactor)
```

AST · строки 380–383

```
382 Возвращает TMovieSceneCurveChannelImpl<FMovieSceneFloatChannel>::Dilate(InChannel, Origin, DilationFactor)
```

<a id="sym-1467517"></a>

## ValueExistsAtTime

Source/Runtime/MovieScene/Private/Channels/MovieSceneFloatChannel.cpp, строка 385 · function

```
bool ValueExistsAtTime(const FMovieSceneFloatChannel * InChannel,FFrameNumber InFrameNumber,float InValue)
```

AST · строки 385–388

```
387 Возвращает TMovieSceneCurveChannelImpl<FMovieSceneFloatChannel>::ValueExistsAtTime(InChannel, InFrameNumber, InValue)
```

<a id="sym-1467518"></a>

## ValueExistsAtTime

Source/Runtime/MovieScene/Private/Channels/MovieSceneFloatChannel.cpp, строка 390 · function

```
bool ValueExistsAtTime(const FMovieSceneFloatChannel * InChannel,FFrameNumber InFrameNumber,const FMovieSceneFloatValue & InValue)
```

AST · строки 390–393

```
392 Возвращает TMovieSceneCurveChannelImpl<FMovieSceneFloatChannel>::ValueExistsAtTime(InChannel, InFrameNumber, InValue)
```

<a id="sym-1467519"></a>

## AssignValue

Source/Runtime/MovieScene/Private/Channels/MovieSceneFloatChannel.cpp, строка 395 · function

```
void AssignValue(FMovieSceneFloatChannel * InChannel,FKeyHandle InKeyHandle,float InValue)
```

AST · строки 395–398

```
397 Возвращает TMovieSceneCurveChannelImpl<FMovieSceneFloatChannel>::AssignValue(InChannel, InKeyHandle, InValue)
```

<a id="sym-1467520"></a>

## InvertValue

Source/Runtime/MovieScene/Private/Channels/MovieSceneFloatChannel.cpp, строка 400 · function

```
void InvertValue(float & InOutValue)
```

AST · строки 400–403

```
402 Записывает в InOutValue значение -InOutValue
```

<a id="sym-1467521"></a>

## ReciprocalValue

Source/Runtime/MovieScene/Private/Channels/MovieSceneFloatChannel.cpp, строка 405 · function

```
void ReciprocalValue(float & InOutValue)
```

AST · строки 405–411

```
407 Если (InOutValue != 0.f)
409   Записывает в InOutValue значение 1.0f / InOutValue
```

<a id="sym-1467522"></a>

## TransformValue

Source/Runtime/MovieScene/Private/Channels/MovieSceneFloatChannel.cpp, строка 413 · function

```
void TransformValue(float & InOutValue,const FMovieSceneChannelTraitsTransform<float> & Transform)
```

AST · строки 413–420

```
415 Если (Transform.Scale != 0.f)
417   Записывает в InOutValue значение (InOutValue - Transform.Pivot) * Transform.Scale + Transform.Pivot
419 Обновляет InOutValue операцией += с Transform.Offset
```

<a id="sym-1467523"></a>

## FMovieSceneFloatChannel::AddKeys

Source/Runtime/MovieScene/Private/Channels/MovieSceneFloatChannel.cpp, строка 422 · function

```
void FMovieSceneFloatChannel::AddKeys(const TArray<FFrameNumber> & InTimes,const TArray<FMovieSceneFloatValue> & InValues)
```

AST · строки 422–433

```
424 Вызывает check(InTimes.Num() == InValues.Num())
425 Объявляет — int32 Index = Times.Num();
426 Вызывает Times.Append(InTimes)
427 Вызывает Values.Append(InValues)
428 Цикл — for (; Index < Times.Num(); ++Index)
430   Вызывает KeyHandles.AllocateHandle(Index)
432 Вызывает AutoSetTangents()
```

<a id="sym-1467524"></a>

## FMovieSceneFloatChannel::UpdateOrAddKeys

Source/Runtime/MovieScene/Private/Channels/MovieSceneFloatChannel.cpp, строка 435 · function

```
void FMovieSceneFloatChannel::UpdateOrAddKeys(const TArrayView<const FFrameNumber> InTimes,const TArrayView<FMovieSceneFloatValue> InValues)
```

AST · строки 435–440

```
437 Вызывает GetData().UpdateOrAddKeys(InTimes, InValues)
439 Вызывает AutoSetTangents()
```

<a id="sym-1467525"></a>

## FMovieSceneFloatChannel::GetShowCurve

Source/Runtime/MovieScene/Private/Channels/MovieSceneFloatChannel.cpp, строка 444 · function

```
bool FMovieSceneFloatChannel::GetShowCurve() const
```

AST · строки 444–447

```
446 Возвращает bShowCurve
```

<a id="sym-1467526"></a>

## FMovieSceneFloatChannel::SetShowCurve

Source/Runtime/MovieScene/Private/Channels/MovieSceneFloatChannel.cpp, строка 449 · function

```
void FMovieSceneFloatChannel::SetShowCurve(bool bInShowCurve)
```

Выполняет присваивание bShowCurve из bInShowCurve. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 449–452

```
451 Записывает в bShowCurve значение bInShowCurve
```

<a id="sym-1467527"></a>

## FMovieSceneFloatChannel::Serialize

Source/Runtime/MovieScene/Private/Channels/MovieSceneFloatChannel.cpp, строка 456 · function

```
bool FMovieSceneFloatChannel::Serialize(FArchive & Ar)
```

Возвращает результат FMovieSceneFloatChannelImpl::Serialize с аргументами this, Ar. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 456–459

```
458 Возвращает FMovieSceneFloatChannelImpl::Serialize(this, Ar)
```

<a id="sym-1467528"></a>

## FMovieSceneFloatChannel::PostSerialize

Source/Runtime/MovieScene/Private/Channels/MovieSceneFloatChannel.cpp, строка 462 · function

```
void FMovieSceneFloatChannel::PostSerialize(const FArchive & Ar)
```

AST · строки 462–492

```
464 Если (Ar.CustomVer(FSequencerObjectVersion::GUID) < FSequencerObjectVersion::ModifyLinearKeysForOldInterp)
466   Объявляет — bool bNeedAutoSetAlso = false;
468   Если (Values.Num() >= 2)
470     Цикл — for (int32 Index = 1; Index < Values.Num(); ++Index)
472       Объявляет — FMovieSceneFloatValue PrevKey = Values[Index - 1];
473       Объявляет — FMovieSceneFloatValue& ThisKey = Values[Index];
475       Если (ThisKey.InterpMode == RCIM_Cubic && PrevKey.InterpMode == RCIM_Linear)
477         Записывает в ThisKey.Tangent.TangentWeightMode значение RCTWM_WeightedNone
478         Записывает в ThisKey.TangentMode значение RCTM_Break
480         Объявляет — const float PrevTimeDiff = FMath::Max<double>(KINDA_SMALL_NUMBER, Times[Index].Value - Times[Index - 1].Value);
481         Объявляет — float NewTangent = (ThisKey.Value - PrevKey.Value) / PrevTimeDiff;
482         Записывает в ThisKey.Tangent.ArriveTangent значение NewTangent
483         Записывает в bNeedAutoSetAlso значение true
487   Если (bNeedAutoSetAlso)
489     Вызывает AutoSetTangents()
```

<a id="sym-1467529"></a>

## FMovieSceneFloatChannel::SerializeFromMismatchedTag

Source/Runtime/MovieScene/Private/Channels/MovieSceneFloatChannel.cpp, строка 495 · function

```
bool FMovieSceneFloatChannel::SerializeFromMismatchedTag(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

Возвращает результат FMovieSceneFloatChannelImpl::SerializeFromRichCurve с аргументами this, Tag, Slot. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 495–498

```
497 Возвращает FMovieSceneFloatChannelImpl::SerializeFromRichCurve(this, Tag, Slot)
```

<a id="sym-1467530"></a>

## FMovieSceneIntegerChannel::SerializeFromMismatchedTag

Source/Runtime/MovieScene/Private/Channels/MovieSceneIntegerChannel.cpp, строка 13 · function

```
bool FMovieSceneIntegerChannel::SerializeFromMismatchedTag(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

AST · строки 13–44

```
15 Объявляет — static const FName IntegralCurveName("IntegralCurve");
16 Если (Tag.GetType().IsStruct(IntegralCurveName))
18   Объявляет — FIntegralCurve IntegralCurve;
19   Вызывает FIntegralCurve::StaticStruct()->SerializeItem(Slot, &IntegralCurve, nullptr)
21   Если (IntegralCurve.GetDefaultValue() != MAX_int32)
23     Записывает в bHasDefaultValue значение true
24     Записывает в DefaultValue значение IntegralCurve.GetDefaultValue()
27   Вызывает Times.Reserve(IntegralCurve.GetNumKeys())
28   Вызывает Values.Reserve(IntegralCurve.GetNumKeys())
30   Объявляет — FFrameRate LegacyFrameRate = GetLegacyConversionFrameRate();
32   Объявляет — int32 Index = 0;
33   Цикл — for (auto It = IntegralCurve.GetKeyIterator(); It; ++It)
35     Объявляет — FFrameNumber KeyTime = UpgradeLegacyMovieSceneTime(nullptr, LegacyFrameRate, It->Time);
37     Объявляет — int32 Val = It->Value;
38     Вызывает ConvertInsertAndSort<int32>(Index++, KeyTime, Val, Times, Values)
40   Возвращает true
43 Возвращает false
```

<a id="sym-1467531"></a>

## FMovieSceneIntegerChannel::Evaluate

Source/Runtime/MovieScene/Private/Channels/MovieSceneIntegerChannel.cpp, строка 46 · function

```
bool FMovieSceneIntegerChannel::Evaluate(FFrameTime InTime,int64 & OutValue) const
```

AST · строки 46–52

```
48 Объявляет — double InterpValue = 0.;
49 Объявляет — bool bReturnValue = EvaluateInterp(InTime, InterpValue);
50 Записывает в OutValue значение FMath::FloorToInt(InterpValue)
51 Возвращает bReturnValue
```

<a id="sym-1467532"></a>

## FMovieSceneIntegerChannel::EvaluateInterp

Source/Runtime/MovieScene/Private/Channels/MovieSceneIntegerChannel.cpp, строка 54 · function

```
bool FMovieSceneIntegerChannel::EvaluateInterp(FFrameTime InTime,double & OutValue) const
```

AST · строки 54–139

```
56 Если (Times.Num())
58   Объявляет — const FFrameNumber MinFrame = Times[0];
59   Объявляет — const FFrameNumber MaxFrame = Times.Last();
61   Если (InTime < FFrameTime(MinFrame))
63     Если (PreInfinityExtrap == RCCE_None)
65       Возвращает false
68     Если (PreInfinityExtrap == RCCE_Constant || PreInfinityExtrap == RCCE_Linear)
70       Записывает в OutValue значение Values[0]
71       Возвращает true
74   Иначе
74     Если (InTime > FFrameTime(MaxFrame))
76       Если (PostInfinityExtrap == RCCE_None)
78         Возвращает false
81       Если (PostInfinityExtrap == RCCE_Constant || PostInfinityExtrap == RCCE_Linear)
83         Записывает в OutValue значение Values.Last()
84         Возвращает true
89   Объявляет — UE::MovieScene::FCycleParams Params = UE::MovieScene::CycleTime(MinFrame, MaxFrame, InTime);
93   Объявляет — const double FirstValue = double(Values[0]);
94   Объявляет — const double LastValue = double(Values.Last());
95   Если (InTime < FFrameTime(MinFrame))
97     Выбор ветви — switch (PreInfinityExtrap)
99       Ветка RCCE_CycleWithOffset
99         Вызывает Params.ComputePreValueOffset(FirstValue, LastValue)
99         Выходит из ближайшего цикла или switch — break;
100       Ветка RCCE_Oscillate
100         Вызывает Params.Oscillate(MinFrame.Value, MaxFrame.Value)
100         Выходит из ближайшего цикла или switch — break;
103   Иначе
103     Если (InTime > FFrameTime(MaxFrame))
105       Выбор ветви — switch (PostInfinityExtrap)
107         Ветка RCCE_CycleWithOffset
107           Вызывает Params.ComputePostValueOffset(FirstValue, LastValue)
107           Выходит из ближайшего цикла или switch — break;
108         Ветка RCCE_Oscillate
108           Вызывает Params.Oscillate(MinFrame.Value, MaxFrame.Value)
108           Выходит из ближайшего цикла или switch — break;
112   Объявляет — const int32 Index = FMath::Max(0, Algo::UpperBound(Times, Params.Time) - 1);
114   Если (bInterpolateLinearKeys && Index < Times.Num() - 1)
116     Объявляет — const double LowerValue = Values[Index];
117     Объявляет — const double UpperValue = Values[Index+1];
118     Объявляет — const double LowerTime = FFrameTime(Times[Index]).AsDecimal();
119     Объявляет — const double UpperTime = FFrameTime(Times[Index+1]).AsDecimal();
121     Объявляет — const double Interp = (Params.Time.AsDecimal() - LowerTime) / (UpperTime - LowerTime);
123     Объявляет — const double Value = FMath::Lerp(LowerValue, UpperValue, Interp);
124     Записывает в OutValue значение Value + Params.ValueOffset + 0.5
126   Иначе
128     Записывает в OutValue значение Values[Index] + (int32)(Params.ValueOffset + 0.5)
130   Возвращает true
132 Иначе
132   Если (bHasDefaultValue)
134     Записывает в OutValue значение DefaultValue
135     Возвращает true
138 Возвращает false
```

<a id="sym-1467533"></a>

## FMovieSceneIntegerChannel::GetKeys

Source/Runtime/MovieScene/Private/Channels/MovieSceneIntegerChannel.cpp, строка 141 · function

```
void FMovieSceneIntegerChannel::GetKeys(const TRange<FFrameNumber> & WithinRange,TArray<FFrameNumber> * OutKeyTimes,TArray<FKeyHandle> * OutKeyHandles)
```

AST · строки 141–144

```
143 Вызывает GetData().GetKeys(WithinRange, OutKeyTimes, OutKeyHandles)
```

<a id="sym-1467534"></a>

## FMovieSceneIntegerChannel::GetKeyTimes

Source/Runtime/MovieScene/Private/Channels/MovieSceneIntegerChannel.cpp, строка 146 · function

```
void FMovieSceneIntegerChannel::GetKeyTimes(TArrayView<const FKeyHandle> InHandles,TArrayView<FFrameNumber> OutKeyTimes)
```

AST · строки 146–149

```
148 Вызывает GetData().GetKeyTimes(InHandles, OutKeyTimes)
```

<a id="sym-1467535"></a>

## FMovieSceneIntegerChannel::SetKeyTimes

Source/Runtime/MovieScene/Private/Channels/MovieSceneIntegerChannel.cpp, строка 151 · function

```
void FMovieSceneIntegerChannel::SetKeyTimes(TArrayView<const FKeyHandle> InHandles,TArrayView<const FFrameNumber> InKeyTimes)
```

AST · строки 151–154

```
153 Вызывает GetData().SetKeyTimes(InHandles, InKeyTimes)
```

<a id="sym-1467536"></a>

## FMovieSceneIntegerChannel::DuplicateKeys

Source/Runtime/MovieScene/Private/Channels/MovieSceneIntegerChannel.cpp, строка 156 · function

```
void FMovieSceneIntegerChannel::DuplicateKeys(TArrayView<const FKeyHandle> InHandles,TArrayView<FKeyHandle> OutNewHandles)
```

AST · строки 156–159

```
158 Вызывает GetData().DuplicateKeys(InHandles, OutNewHandles)
```

<a id="sym-1467537"></a>

## FMovieSceneIntegerChannel::DeleteKeys

Source/Runtime/MovieScene/Private/Channels/MovieSceneIntegerChannel.cpp, строка 161 · function

```
void FMovieSceneIntegerChannel::DeleteKeys(TArrayView<const FKeyHandle> InHandles)
```

AST · строки 161–164

```
163 Вызывает GetData().DeleteKeys(InHandles)
```

<a id="sym-1467538"></a>

## FMovieSceneIntegerChannel::DeleteKeysFrom

Source/Runtime/MovieScene/Private/Channels/MovieSceneIntegerChannel.cpp, строка 166 · function

```
void FMovieSceneIntegerChannel::DeleteKeysFrom(FFrameNumber InTime,bool bDeleteKeysBefore)
```

AST · строки 166–179

```
169 Если (GetData().GetTimes().Num() > 0)
171   Объявляет — int32 Value = 0;
172   Если (Evaluate(InTime, Value))
174     Вызывает GetData().UpdateOrAddKey(InTime, Value)
178 Вызывает GetData().DeleteKeysFrom(InTime, bDeleteKeysBefore)
```

<a id="sym-1467539"></a>

## FMovieSceneIntegerChannel::RemapTimes

Source/Runtime/MovieScene/Private/Channels/MovieSceneIntegerChannel.cpp, строка 181 · function

```
void FMovieSceneIntegerChannel::RemapTimes(const UE::MovieScene::IRetimingInterface & Retimer)
```

AST · строки 181–184

```
183 Вызывает GetData().RemapTimes(Retimer)
```

<a id="sym-1467540"></a>

## FMovieSceneIntegerChannel::ComputeEffectiveRange

Source/Runtime/MovieScene/Private/Channels/MovieSceneIntegerChannel.cpp, строка 186 · function

```
TRange<FFrameNumber> FMovieSceneIntegerChannel::ComputeEffectiveRange() const
```

AST · строки 186–189

```
188 Возвращает GetData().GetTotalRange()
```

<a id="sym-1467541"></a>

## FMovieSceneIntegerChannel::GetNumKeys

Source/Runtime/MovieScene/Private/Channels/MovieSceneIntegerChannel.cpp, строка 191 · function

```
int32 FMovieSceneIntegerChannel::GetNumKeys() const
```

Возвращает результат Times.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 191–194

```
193 Возвращает Times.Num()
```

<a id="sym-1467542"></a>

## FMovieSceneIntegerChannel::Reset

Source/Runtime/MovieScene/Private/Channels/MovieSceneIntegerChannel.cpp, строка 196 · function

```
void FMovieSceneIntegerChannel::Reset()
```

AST · строки 196–202

```
198 Вызывает Times.Reset()
199 Вызывает Values.Reset()
200 Вызывает KeyHandles.Reset()
201 Записывает в bHasDefaultValue значение false
```

<a id="sym-1467543"></a>

## FMovieSceneIntegerChannel::Optimize

Source/Runtime/MovieScene/Private/Channels/MovieSceneIntegerChannel.cpp, строка 204 · function

```
void FMovieSceneIntegerChannel::Optimize(const FKeyDataOptimizationParams & InParameters)
```

Передаёт управление UE::MovieScene::Optimize с аргументами this, InParameters. Сам вызов записан как отдельная инструкция.

AST · строки 204–207

```
206 Вызывает UE::MovieScene::Optimize(this, InParameters)
```

<a id="sym-1467544"></a>

## FMovieSceneIntegerChannel::Offset

Source/Runtime/MovieScene/Private/Channels/MovieSceneIntegerChannel.cpp, строка 209 · function

```
void FMovieSceneIntegerChannel::Offset(FFrameNumber DeltaPosition)
```

AST · строки 209–212

```
211 Вызывает GetData().Offset(DeltaPosition)
```

<a id="sym-1467545"></a>

## FMovieSceneIntegerChannel::GetHandle

Source/Runtime/MovieScene/Private/Channels/MovieSceneIntegerChannel.cpp, строка 214 · function

```
FKeyHandle FMovieSceneIntegerChannel::GetHandle(int32 Index)
```

AST · строки 214–217

```
216 Возвращает GetData().GetHandle(Index)
```

<a id="sym-1467546"></a>

## FMovieSceneIntegerChannel::GetIndex

Source/Runtime/MovieScene/Private/Channels/MovieSceneIntegerChannel.cpp, строка 219 · function

```
int32 FMovieSceneIntegerChannel::GetIndex(FKeyHandle Handle)
```

AST · строки 219–222

```
221 Возвращает GetData().GetIndex(Handle)
```

<a id="sym-1467547"></a>

## FMovieSceneIntegerChannel::ClearDefault

Source/Runtime/MovieScene/Private/Channels/MovieSceneIntegerChannel.cpp, строка 224 · function

```
void FMovieSceneIntegerChannel::ClearDefault()
```

Выполняет присваивание bHasDefaultValue из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 224–227

```
226 Записывает в bHasDefaultValue значение false
```

<a id="sym-1467548"></a>

## UE::MovieScene::Interpolation::FInterpolationExtents::IsValid

Source/Runtime/MovieScene/Private/Channels/MovieSceneInterpolation.cpp, строка 20 · function

```
bool UE::MovieScene::Interpolation::FInterpolationExtents::IsValid() const
```

AST · строки 20–23

```
22 Возвращает MinValue != std::numeric_limits<double>::max() && MaxValue != std::numeric_limits<double>::lowest()
```

<a id="sym-1467549"></a>

## UE::MovieScene::Interpolation::FInterpolationExtents::AddPoint

Source/Runtime/MovieScene/Private/Channels/MovieSceneInterpolation.cpp, строка 25 · function

```
void UE::MovieScene::Interpolation::FInterpolationExtents::AddPoint(double Value,FFrameTime Time)
```

AST · строки 25–37

```
27 Если (Value < MinValue)
29   Записывает в MinValue значение Value
30   Записывает в MinValueTime значение Time
32 Если (Value > MaxValue)
34   Записывает в MaxValue значение Value
35   Записывает в MaxValueTime значение Time
```

<a id="sym-1467550"></a>

## UE::MovieScene::Interpolation::FInterpolationExtents::Combine

Source/Runtime/MovieScene/Private/Channels/MovieSceneInterpolation.cpp, строка 39 · function

```
void UE::MovieScene::Interpolation::FInterpolationExtents::Combine(const FInterpolationExtents & Other)
```

AST · строки 39–46

```
41 Если (Other.IsValid())
43   Вызывает AddPoint(Other.MinValue, Other.MinValueTime)
44   Вызывает AddPoint(Other.MaxValue, Other.MaxValueTime)
```

<a id="sym-1467551"></a>

## UE::MovieScene::Interpolation::FCachedInterpolationRange::Empty

Source/Runtime/MovieScene/Private/Channels/MovieSceneInterpolation.cpp, строка 48 · function

```
FCachedInterpolationRange UE::MovieScene::Interpolation::FCachedInterpolationRange::Empty()
```

AST · строки 48–51

```
50 Возвращает FCachedInterpolationRange{ 0, -1 }
```

<a id="sym-1467552"></a>

## UE::MovieScene::Interpolation::FCachedInterpolationRange::Finite

Source/Runtime/MovieScene/Private/Channels/MovieSceneInterpolation.cpp, строка 52 · function

```
FCachedInterpolationRange UE::MovieScene::Interpolation::FCachedInterpolationRange::Finite(FFrameNumber InStart,FFrameNumber InEnd)
```

AST · строки 52–55

```
54 Возвращает FCachedInterpolationRange{ InStart, InEnd }
```

<a id="sym-1467553"></a>

## UE::MovieScene::Interpolation::FCachedInterpolationRange::Infinite

Source/Runtime/MovieScene/Private/Channels/MovieSceneInterpolation.cpp, строка 56 · function

```
FCachedInterpolationRange UE::MovieScene::Interpolation::FCachedInterpolationRange::Infinite()
```

AST · строки 56–59

```
58 Возвращает FCachedInterpolationRange{ TNumericLimits<FFrameNumber>::Lowest(), TNumericLimits<FFrameNumber>::Max() }
```

<a id="sym-1467554"></a>

## UE::MovieScene::Interpolation::FCachedInterpolationRange::Only

Source/Runtime/MovieScene/Private/Channels/MovieSceneInterpolation.cpp, строка 60 · function

```
FCachedInterpolationRange UE::MovieScene::Interpolation::FCachedInterpolationRange::Only(FFrameNumber InTime)
```

AST · строки 60–67

```
62 Объявляет — const FFrameNumber EndTime = InTime < TNumericLimits<FFrameNumber>::Max() ? InTime + 1 : InTime;
66 Возвращает FCachedInterpolationRange{ InTime, EndTime }
```

<a id="sym-1467555"></a>

## UE::MovieScene::Interpolation::FCachedInterpolationRange::From

Source/Runtime/MovieScene/Private/Channels/MovieSceneInterpolation.cpp, строка 68 · function

```
FCachedInterpolationRange UE::MovieScene::Interpolation::FCachedInterpolationRange::From(FFrameNumber InStart)
```

AST · строки 68–71

```
70 Возвращает FCachedInterpolationRange{ InStart, TNumericLimits<FFrameNumber>::Max() }
```

<a id="sym-1467556"></a>

## UE::MovieScene::Interpolation::FCachedInterpolationRange::Until

Source/Runtime/MovieScene/Private/Channels/MovieSceneInterpolation.cpp, строка 72 · function

```
FCachedInterpolationRange UE::MovieScene::Interpolation::FCachedInterpolationRange::Until(FFrameNumber InEnd)
```

AST · строки 72–75

```
74 Возвращает FCachedInterpolationRange{ TNumericLimits<FFrameNumber>::Lowest(), InEnd }
```

<a id="sym-1467557"></a>

## UE::MovieScene::Interpolation::FCachedInterpolationRange::Contains

Source/Runtime/MovieScene/Private/Channels/MovieSceneInterpolation.cpp, строка 76 · function

```
bool UE::MovieScene::Interpolation::FCachedInterpolationRange::Contains(FFrameNumber FrameNumber) const
```

AST · строки 76–79

```
78 Возвращает FrameNumber >= Start && (FrameNumber < End || End == TNumericLimits<FFrameNumber>::Max())
```

<a id="sym-1467558"></a>

## UE::MovieScene::Interpolation::FCachedInterpolationRange::IsEmpty

Source/Runtime/MovieScene/Private/Channels/MovieSceneInterpolation.cpp, строка 81 · function

```
bool UE::MovieScene::Interpolation::FCachedInterpolationRange::IsEmpty() const
```

Результат определяет оператор >= для левого операнда Start и правого операнда End.

AST · строки 81–84

```
83 Возвращает Start >= End
```

<a id="sym-1467559"></a>

## UE::MovieScene::Interpolation::FCachedInterpolation::FCachedInterpolation

Source/Runtime/MovieScene/Private/Channels/MovieSceneInterpolation.cpp, строка 86 · function

```
UE::MovieScene::Interpolation::FCachedInterpolation::FCachedInterpolation()
```

AST · строки 86–90

```
87 Инициализирует — : Data(TInPlaceType<FInvalidValue>()) , Range(FCachedInterpolationRange::Empty())
89 Пустое тело функции.
```

<a id="sym-1467560"></a>

## UE::MovieScene::Interpolation::FCachedInterpolation::FCachedInterpolation

Source/Runtime/MovieScene/Private/Channels/MovieSceneInterpolation.cpp, строка 92 · function

```
UE::MovieScene::Interpolation::FCachedInterpolation::FCachedInterpolation(const FCachedInterpolationRange & InRange,const FConstantValue & Constant)
```

AST · строки 92–96

```
93 Инициализирует — : Data(TInPlaceType<FConstantValue>(), Constant) , Range(InRange)
95 Пустое тело функции.
```

<a id="sym-1467561"></a>

## UE::MovieScene::Interpolation::FCachedInterpolation::FCachedInterpolation

Source/Runtime/MovieScene/Private/Channels/MovieSceneInterpolation.cpp, строка 98 · function

```
UE::MovieScene::Interpolation::FCachedInterpolation::FCachedInterpolation(const FCachedInterpolationRange & InRange,const FLinearInterpolation & Linear)
```

AST · строки 98–102

```
99 Инициализирует — : Data(TInPlaceType<FLinearInterpolation>(), Linear) , Range(InRange)
101 Пустое тело функции.
```

<a id="sym-1467562"></a>

## UE::MovieScene::Interpolation::FCachedInterpolation::FCachedInterpolation

Source/Runtime/MovieScene/Private/Channels/MovieSceneInterpolation.cpp, строка 104 · function

```
UE::MovieScene::Interpolation::FCachedInterpolation::FCachedInterpolation(const FCachedInterpolationRange & InRange,const FQuadraticInterpolation & Quadratic)
```

AST · строки 104–108

```
105 Инициализирует — : Data(TInPlaceType<FQuadraticInterpolation>(), Quadratic) , Range(InRange)
107 Пустое тело функции.
```

<a id="sym-1467563"></a>

## UE::MovieScene::Interpolation::FCachedInterpolation::FCachedInterpolation

Source/Runtime/MovieScene/Private/Channels/MovieSceneInterpolation.cpp, строка 110 · function

```
UE::MovieScene::Interpolation::FCachedInterpolation::FCachedInterpolation(const FCachedInterpolationRange & InRange,const FCubicInterpolation & Cubic)
```

AST · строки 110–114

```
111 Инициализирует — : Data(TInPlaceType<FCubicInterpolation>(), Cubic) , Range(InRange)
113 Пустое тело функции.
```

<a id="sym-1467564"></a>

## UE::MovieScene::Interpolation::FCachedInterpolation::FCachedInterpolation

Source/Runtime/MovieScene/Private/Channels/MovieSceneInterpolation.cpp, строка 116 · function

```
UE::MovieScene::Interpolation::FCachedInterpolation::FCachedInterpolation(const FCachedInterpolationRange & InRange,const FQuarticInterpolation & Quartic)
```

AST · строки 116–120

```
117 Инициализирует — : Data(TInPlaceType<FQuarticInterpolation>(), Quartic) , Range(InRange)
119 Пустое тело функции.
```

<a id="sym-1467565"></a>

## UE::MovieScene::Interpolation::FCachedInterpolation::FCachedInterpolation

Source/Runtime/MovieScene/Private/Channels/MovieSceneInterpolation.cpp, строка 122 · function

```
UE::MovieScene::Interpolation::FCachedInterpolation::FCachedInterpolation(const FCachedInterpolationRange & InRange,const FCubicBezierInterpolation & Cubic)
```

AST · строки 122–126

```
123 Инициализирует — : Data(TInPlaceType<FCubicBezierInterpolation>(), Cubic) , Range(InRange)
125 Пустое тело функции.
```

<a id="sym-1467566"></a>

## UE::MovieScene::Interpolation::FCachedInterpolation::FCachedInterpolation

Source/Runtime/MovieScene/Private/Channels/MovieSceneInterpolation.cpp, строка 128 · function

```
UE::MovieScene::Interpolation::FCachedInterpolation::FCachedInterpolation(const FCachedInterpolationRange & InRange,const FWeightedCubicInterpolation & WeightedCubic)
```

AST · строки 128–132

```
129 Инициализирует — : Data(TInPlaceType<FWeightedCubicInterpolation>(), WeightedCubic) , Range(InRange)
131 Пустое тело функции.
```

<a id="sym-1467567"></a>

## UE::MovieScene::Interpolation::FCachedInterpolation::IsValid

Source/Runtime/MovieScene/Private/Channels/MovieSceneInterpolation.cpp, строка 134 · function

```
bool UE::MovieScene::Interpolation::FCachedInterpolation::IsValid() const
```

AST · строки 134–137

```
136 Возвращает !Range.IsEmpty()
```

<a id="sym-1467568"></a>

## UE::MovieScene::Interpolation::FCachedInterpolation::IsCacheValidForTime

Source/Runtime/MovieScene/Private/Channels/MovieSceneInterpolation.cpp, строка 139 · function

```
bool UE::MovieScene::Interpolation::FCachedInterpolation::IsCacheValidForTime(FFrameNumber FrameNumber) const
```

Возвращает результат Range.Contains с аргументами FrameNumber. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 139–142

```
141 Возвращает Range.Contains(FrameNumber)
```

<a id="sym-1467569"></a>

## UE::MovieScene::Interpolation::FCachedInterpolation::GetRange

Source/Runtime/MovieScene/Private/Channels/MovieSceneInterpolation.cpp, строка 144 · function

```
FCachedInterpolationRange UE::MovieScene::Interpolation::FCachedInterpolation::GetRange() const
```

AST · строки 144–147

```
146 Возвращает Range
```

<a id="sym-1467570"></a>

## UE::MovieScene::Interpolation::FCachedInterpolation::ComputeExtents

Source/Runtime/MovieScene/Private/Channels/MovieSceneInterpolation.cpp, строка 149 · function

```
FInterpolationExtents UE::MovieScene::Interpolation::FCachedInterpolation::ComputeExtents() const
```

Возвращает результат ComputeExtents с аргументами Range.Start, Range.End. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 149–152

```
151 Возвращает ComputeExtents(Range.Start, Range.End)
```

<a id="sym-1467571"></a>

## UE::MovieScene::Interpolation::FCachedInterpolation::ComputeExtents

Source/Runtime/MovieScene/Private/Channels/MovieSceneInterpolation.cpp, строка 154 · function

```
FInterpolationExtents UE::MovieScene::Interpolation::FCachedInterpolation::ComputeExtents(FFrameTime From,FFrameTime To) const
```

AST · строки 154–244

```
156 Объявляет — FInterpolationExtents Extents;
158 Если (const FConstantValue* Constant = Data.TryGet<FConstantValue>())
160   Вызывает Extents.AddPoint(Constant->Value, From)
161   Вызывает Extents.AddPoint(Constant->Value, To)
163 Иначе
163   Если (const FLinearInterpolation* Linear = Data.TryGet<FLinearInterpolation>())
165     Вызывает Extents.AddPoint(Linear->Evaluate(From), From)
166     Вызывает Extents.AddPoint(Linear->Evaluate(To), To)
168   Иначе
168     Если (const FQuadraticInterpolation* Quadratic = Data.TryGet<FQuadraticInterpolation>())
170       Вызывает Extents.AddPoint(Quadratic->Evaluate(From), From)
171       Вызывает Extents.AddPoint(Quadratic->Evaluate(To), To)
173       Объявляет — FLinearInterpolation Derivative = Quadratic->Derivative();
175       Объявляет — FFrameTime Solutions[1];
176       Объявляет — const int32 NumSolutions = Derivative.SolveWithin(From, To, 0.0, Solutions);
177       Вызывает check(NumSolutions <= 1)
178       Если (NumSolutions > 0)
180         Вызывает Extents.AddPoint(Quadratic->Evaluate(Solutions[0]), Solutions[0])
183     Иначе
183       Если (const FCubicInterpolation* Cubic = Data.TryGet<FCubicInterpolation>())
185         Вызывает Extents.AddPoint(Cubic->Evaluate(From), From)
186         Вызывает Extents.AddPoint(Cubic->Evaluate(To), To)
188         Объявляет — FQuadraticInterpolation Derivative = Cubic->Derivative();
190         Объявляет — FFrameTime Solutions[2];
191         Объявляет — const int32 NumSolutions = Derivative.SolveWithin(From, To, 0.0, Solutions);
192         Вызывает check(NumSolutions <= 2)
193         Цикл — for (int32 Index = 0; Index < NumSolutions; ++Index)
195           Вызывает Extents.AddPoint(Cubic->Evaluate(Solutions[Index]), Solutions[Index])
198       Иначе
198         Если (const FQuarticInterpolation* Quartic = Data.TryGet<FQuarticInterpolation>())
200           Вызывает Extents.AddPoint(Quartic->Evaluate(From), From)
201           Вызывает Extents.AddPoint(Quartic->Evaluate(To), To)
203           Объявляет — FCubicInterpolation Derivative = Quartic->Derivative();
205           Объявляет — FFrameTime Solutions[3];
206           Объявляет — const int32 NumSolutions = Derivative.SolveWithin(From, To, 0.0, Solutions);
207           Вызывает check(NumSolutions <= 3)
208           Цикл — for (int32 Index = 0; Index < NumSolutions; ++Index)
210             Вызывает Extents.AddPoint(Quartic->Evaluate(Solutions[Index]), Solutions[Index])
213         Иначе
213           Если (const FCubicBezierInterpolation* CubicBezier = Data.TryGet<FCubicBezierInterpolation>())
215             Объявляет — const double Origin = CubicBezier->Origin.Value;
216             Объявляет — const double DX = CubicBezier->DX;
218             Вызывает Extents.AddPoint(CubicBezier->Evaluate(From), From)
219             Вызывает Extents.AddPoint(CubicBezier->Evaluate(To), To)
221             Объявляет — FQuadraticInterpolation Derivative = CubicBezier->Derivative();
223             Объявляет — FFrameTime Solutions[2];
224             Объявляет — const int32 NumSolutions = Derivative.SolveWithin(From, To, 0.0, Solutions);
225             Вызывает check(NumSolutions <= 2)
226             Цикл — for (int32 Index = 0; Index < NumSolutions; ++Index)
228               Вызывает Extents.AddPoint(CubicBezier->Evaluate(Solutions[Index]), Solutions[Index])
231           Иначе
231             Если (const FWeightedCubicInterpolation* WeightedCubic = Data.TryGet<FWeightedCubicInterpolation>())
233               Вызывает Extents.AddPoint(WeightedCubic->Evaluate(From), From)
234               Вызывает Extents.AddPoint(WeightedCubic->Evaluate(To), To)
237 Вызывает ensureMsgf( Extents.MinValueTime >= From && Extents.MinValueTime <= To && Extents.MaxValueTime >= From && Extents.MaxValueTime <= To, TEXT("ComputeExtents resulted in Min: %f and Max: %f, but expected to be between From: %f To: %f"), Extents.MinValueTime.AsDecimal(), Extents.MaxValueTime.AsDecimal(), From.AsDecimal(), To.AsDecimal())
243 Возвращает Extents
```

<a id="sym-1467572"></a>

## UE::MovieScene::Interpolation::FCachedInterpolation::Evaluate

Source/Runtime/MovieScene/Private/Channels/MovieSceneInterpolation.cpp, строка 246 · function

```
bool UE::MovieScene::Interpolation::FCachedInterpolation::Evaluate(FFrameTime Time,double & OutResult) const
```

AST · строки 246–285

```
248 Если (const FConstantValue* Constant = Data.TryGet<FConstantValue>())
250   Записывает в OutResult значение Constant->Value
251   Возвращает true
253 Иначе
253   Если (const FLinearInterpolation* Linear = Data.TryGet<FLinearInterpolation>())
255     Записывает в OutResult значение Linear->Evaluate(Time)
256     Возвращает true
258   Иначе
258     Если (const FQuadraticInterpolation* Quadratic = Data.TryGet<FQuadraticInterpolation>())
260       Записывает в OutResult значение Quadratic->Evaluate(Time)
261       Возвращает true
263     Иначе
263       Если (const FCubicInterpolation* Cubic = Data.TryGet<FCubicInterpolation>())
265         Записывает в OutResult значение Cubic->Evaluate(Time)
266         Возвращает true
268       Иначе
268         Если (const FQuarticInterpolation* Quartic = Data.TryGet<FQuarticInterpolation>())
270           Записывает в OutResult значение Quartic->Evaluate(Time)
271           Возвращает true
273         Иначе
273           Если (const FCubicBezierInterpolation* CubicBezier = Data.TryGet<FCubicBezierInterpolation>())
275             Записывает в OutResult значение CubicBezier->Evaluate(Time)
276             Возвращает true
278           Иначе
278             Если (const FWeightedCubicInterpolation* WeightedCubic = Data.TryGet<FWeightedCubicInterpolation>())
280               Записывает в OutResult значение WeightedCubic->Evaluate(Time)
281               Возвращает true
284 Возвращает false
```

<a id="sym-1467573"></a>

## UE::MovieScene::Interpolation::FCachedInterpolation::Offset

Source/Runtime/MovieScene/Private/Channels/MovieSceneInterpolation.cpp, строка 287 · function

```
void UE::MovieScene::Interpolation::FCachedInterpolation::Offset(double Amount)
```

AST · строки 287–321

```
289 Если (FConstantValue* Constant = Data.TryGet<FConstantValue>())
291   Обновляет Constant->Value операцией += с Amount
293 Иначе
293   Если (FLinearInterpolation* Linear = Data.TryGet<FLinearInterpolation>())
295     Обновляет Linear->Constant операцией += с Amount
297   Иначе
297     Если (FQuadraticInterpolation* Quadratic = Data.TryGet<FQuadraticInterpolation>())
299       Обновляет Quadratic->Constant операцией += с Amount
301     Иначе
301       Если (FCubicInterpolation* Cubic = Data.TryGet<FCubicInterpolation>())
303         Обновляет Cubic->Constant операцией += с Amount
305       Иначе
305         Если (FQuarticInterpolation* Quartic = Data.TryGet<FQuarticInterpolation>())
307           Обновляет Quartic->Constant операцией += с Amount
309         Иначе
309           Если (FCubicBezierInterpolation* CubicBezier = Data.TryGet<FCubicBezierInterpolation>())
311             Обновляет CubicBezier->P0 операцией += с Amount
312             Обновляет CubicBezier->P1 операцией += с Amount
313             Обновляет CubicBezier->P2 операцией += с Amount
314             Обновляет CubicBezier->P3 операцией += с Amount
316           Иначе
316             Если (FWeightedCubicInterpolation* WeightedCubic = Data.TryGet<FWeightedCubicInterpolation>())
318               Обновляет WeightedCubic->StartKeyValue операцией += с Amount
319               Обновляет WeightedCubic->EndKeyValue операцией += с Amount
```

<a id="sym-1467574"></a>

## UE::MovieScene::Interpolation::FCachedInterpolation::ComputeIntegral

Source/Runtime/MovieScene/Private/Channels/MovieSceneInterpolation.cpp, строка 323 · function

```
TOptional<FCachedInterpolation> UE::MovieScene::Interpolation::FCachedInterpolation::ComputeIntegral(double ConstantOffset) const
```

AST · строки 323–354

```
325 Если (const FConstantValue* Constant = Data.TryGet<FConstantValue>())
327   Возвращает FCachedInterpolation(Range, Constant->Integral(ConstantOffset))
329 Иначе
329   Если (const FLinearInterpolation* Linear = Data.TryGet<FLinearInterpolation>())
331     Возвращает FCachedInterpolation(Range, Linear->Integral(ConstantOffset))
333   Иначе
333     Если (const FQuadraticInterpolation* Quadratic = Data.TryGet<FQuadraticInterpolation>())
335       Возвращает FCachedInterpolation(Range, Quadratic->Integral(ConstantOffset))
337     Иначе
337       Если (const FCubicInterpolation* Cubic = Data.TryGet<FCubicInterpolation>())
339         Возвращает FCachedInterpolation(Range, Cubic->Integral(ConstantOffset))
341       Иначе
341         Если (const FQuarticInterpolation* Quartic = Data.TryGet<FQuarticInterpolation>())
343           Вызывает checkf(false, TEXT("Unable to compute the integral of a quartic. Although the math is easy, quintic curves are practically impossible to solve."))
345         Иначе
345           Если (const FCubicBezierInterpolation* CubicBezier = Data.TryGet<FCubicBezierInterpolation>())
347             Возвращает FCachedInterpolation(Range, CubicBezier->Integral(ConstantOffset))
349           Иначе
349             Если (const FWeightedCubicInterpolation* WeightedCubic = Data.TryGet<FWeightedCubicInterpolation>())
353 Возвращает TOptional<FCachedInterpolation>()
```

<a id="sym-1467575"></a>

## UE::MovieScene::Interpolation::FCachedInterpolation::ComputeDerivative

Source/Runtime/MovieScene/Private/Channels/MovieSceneInterpolation.cpp, строка 356 · function

```
TOptional<FCachedInterpolation> UE::MovieScene::Interpolation::FCachedInterpolation::ComputeDerivative() const
```

AST · строки 356–387

```
358 Если (const FConstantValue* Constant = Data.TryGet<FConstantValue>())
360   Возвращает FCachedInterpolation(Range, Constant->Derivative())
362 Иначе
362   Если (const FLinearInterpolation* Linear = Data.TryGet<FLinearInterpolation>())
364     Возвращает FCachedInterpolation(Range, Linear->Derivative())
366   Иначе
366     Если (const FQuadraticInterpolation* Quadratic = Data.TryGet<FQuadraticInterpolation>())
368       Возвращает FCachedInterpolation(Range, Quadratic->Derivative())
370     Иначе
370       Если (const FCubicInterpolation* Cubic = Data.TryGet<FCubicInterpolation>())
372         Возвращает FCachedInterpolation(Range, Cubic->Derivative())
374       Иначе
374         Если (const FQuarticInterpolation* Quartic = Data.TryGet<FQuarticInterpolation>())
376           Возвращает FCachedInterpolation(Range, Quartic->Derivative())
378         Иначе
378           Если (const FCubicBezierInterpolation* CubicBezier = Data.TryGet<FCubicBezierInterpolation>())
380             Возвращает FCachedInterpolation(Range, CubicBezier->Derivative())
382           Иначе
382             Если (const FWeightedCubicInterpolation* WeightedCubic = Data.TryGet<FWeightedCubicInterpolation>())
386 Возвращает TOptional<FCachedInterpolation>()
```

<a id="sym-1467576"></a>

## UE::MovieScene::Interpolation::FCachedInterpolation::InverseEvaluate

Source/Runtime/MovieScene/Private/Channels/MovieSceneInterpolation.cpp, строка 389 · function

```
int32 UE::MovieScene::Interpolation::FCachedInterpolation::InverseEvaluate(double InValue,TInterpSolutions<FFrameTime,4> OutResults) const
```

AST · строки 389–462

```
391 Объявляет — int32 NumSolutions = 0;
392 Если (const FConstantValue* Constant = Data.TryGet<FConstantValue>())
394   Если (InValue == Constant->Value)
396     Если (Range.Start == TNumericLimits<FFrameNumber>::Lowest())
398       Если (Range.End == TNumericLimits<FFrameNumber>::Lowest())
400         Записывает в OutResults[0] значение FFrameTime()
402       Иначе
404         Записывает в OutResults[0] значение Range.End
407     Иначе
409       Записывает в OutResults[0] значение Range.Start
411     Записывает в NumSolutions значение 1
414   Вызывает check(NumSolutions <= 1)
416 Иначе
416   Если (const FLinearInterpolation* Linear = Data.TryGet<FLinearInterpolation>())
418     Записывает в NumSolutions значение Linear->Solve(InValue, OutResults)
419     Вызывает check(NumSolutions <= 1)
421   Иначе
421     Если (const FQuadraticInterpolation* Quadratic = Data.TryGet<FQuadraticInterpolation>())
423       Записывает в NumSolutions значение Quadratic->Solve(InValue, OutResults)
424       Вызывает check(NumSolutions <= 2)
426     Иначе
426       Если (const FCubicInterpolation* Cubic = Data.TryGet<FCubicInterpolation>())
428         Записывает в NumSolutions значение Cubic->Solve(InValue, OutResults)
429         Вызывает check(NumSolutions <= 3)
431       Иначе
431         Если (const FQuarticInterpolation* Quartic = Data.TryGet<FQuarticInterpolation>())
433           Записывает в NumSolutions значение Quartic->Solve(InValue, OutResults)
434           Вызывает check(NumSolutions <= 4)
436         Иначе
436           Если (const FCubicBezierInterpolation* CubicBezier = Data.TryGet<FCubicBezierInterpolation>())
438             Записывает в NumSolutions значение CubicBezier->Solve(InValue, OutResults)
439             Вызывает check(NumSolutions <= 2)
441           Иначе
441             Если (const FWeightedCubicInterpolation* WeightedCubic = Data.TryGet<FWeightedCubicInterpolation>())
443               Записывает в NumSolutions значение WeightedCubic->Solve(InValue, OutResults)
444               Вызывает check(NumSolutions <= 2)
448 Объявляет — int32 WritePos = 0;
449 Цикл — for (int32 Index = 0; Index < NumSolutions; ++Index)
451   Если (OutResults[Index] >= Range.Start && OutResults[Index] <= Range.End)
453     Если (Index != WritePos)
455       Записывает в OutResults[WritePos] значение OutResults[Index]
457     Операция — ++WritePos
461 Возвращает WritePos
```

<a id="sym-1467577"></a>

## UE::MovieScene::Interpolation::FConstantValue::Derivative

Source/Runtime/MovieScene/Private/Channels/MovieSceneInterpolation.cpp, строка 464 · function

```
FConstantValue UE::MovieScene::Interpolation::FConstantValue::Derivative() const
```

Возвращает результат FConstantValue с аргументами Origin, 0.0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 464–467

```
466 Возвращает FConstantValue(Origin, 0.0)
```

<a id="sym-1467578"></a>

## UE::MovieScene::Interpolation::FConstantValue::Integral

Source/Runtime/MovieScene/Private/Channels/MovieSceneInterpolation.cpp, строка 469 · function

```
FLinearInterpolation UE::MovieScene::Interpolation::FConstantValue::Integral(double ConstantOffset) const
```

Возвращает результат FLinearInterpolation с аргументами Origin, Value, ConstantOffset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 469–472

```
471 Возвращает FLinearInterpolation(Origin, Value, ConstantOffset)
```

<a id="sym-1467579"></a>

## UE::MovieScene::Interpolation::FLinearInterpolation::Evaluate

Source/Runtime/MovieScene/Private/Channels/MovieSceneInterpolation.cpp, строка 474 · function

```
double UE::MovieScene::Interpolation::FLinearInterpolation::Evaluate(FFrameTime InTime) const
```

AST · строки 474–477

```
476 Возвращает Coefficient*(InTime - Origin).AsDecimal() + Constant
```

<a id="sym-1467580"></a>

## UE::MovieScene::Interpolation::FLinearInterpolation::Solve

Source/Runtime/MovieScene/Private/Channels/MovieSceneInterpolation.cpp, строка 479 · function

```
int32 UE::MovieScene::Interpolation::FLinearInterpolation::Solve(double Value,TInterpSolutions<FFrameTime,1> OutResults) const
```

AST · строки 479–492

```
481 Если (Coefficient != 0.0)
483   Записывает в OutResults[0] значение FFrameTime::FromDecimal((Value - Constant) / Coefficient) + Origin
484   Возвращает 1
486 Иначе
486   Если (Value == Constant)
488     Записывает в OutResults[0] значение FFrameTime::FromDecimal(Constant)
489     Возвращает 1
491 Возвращает 0
```

<a id="sym-1467581"></a>

## UE::MovieScene::Interpolation::FLinearInterpolation::SolveWithin

Source/Runtime/MovieScene/Private/Channels/MovieSceneInterpolation.cpp, строка 494 · function

```
int32 UE::MovieScene::Interpolation::FLinearInterpolation::SolveWithin(FFrameTime Start,FFrameTime End,double Value,TInterpSolutions<FFrameTime,1> OutResults) const
```

AST · строки 494–506

```
496 Если (Value == Constant)
498   Записывает в OutResults[0] значение Start
499   Возвращает 1
501 Если (Solve(Value, OutResults) == 1 && OutResults[0] >= Start && OutResults[0] < End)
503   Возвращает 1
505 Возвращает 0
```

<a id="sym-1467582"></a>

## UE::MovieScene::Interpolation::FLinearInterpolation::Derivative

Source/Runtime/MovieScene/Private/Channels/MovieSceneInterpolation.cpp, строка 508 · function

```
FConstantValue UE::MovieScene::Interpolation::FLinearInterpolation::Derivative() const
```

Возвращает результат FConstantValue с аргументами Origin, Coefficient. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 508–511

```
510 Возвращает FConstantValue(Origin, Coefficient)
```

<a id="sym-1467583"></a>

## UE::MovieScene::Interpolation::FLinearInterpolation::Integral

Source/Runtime/MovieScene/Private/Channels/MovieSceneInterpolation.cpp, строка 513 · function

```
FQuadraticInterpolation UE::MovieScene::Interpolation::FLinearInterpolation::Integral(double ConstantOffset) const
```

Возвращает результат FQuadraticInterpolation с аргументами Origin, 0.5*Coefficient, Constant, ConstantOffset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 513–516

```
515 Возвращает FQuadraticInterpolation(Origin, 0.5*Coefficient, Constant, ConstantOffset)
```

<a id="sym-1467584"></a>

## UE::MovieScene::Interpolation::FQuadraticInterpolation::Evaluate

Source/Runtime/MovieScene/Private/Channels/MovieSceneInterpolation.cpp, строка 518 · function

```
double UE::MovieScene::Interpolation::FQuadraticInterpolation::Evaluate(FFrameTime InTime) const
```

AST · строки 518–522

```
520 Объявляет — const double X = (InTime - Origin).AsDecimal();
521 Возвращает A*X*X + B*X + Constant
```

<a id="sym-1467585"></a>

## UE::MovieScene::Interpolation::FQuadraticInterpolation::Solve

Source/Runtime/MovieScene/Private/Channels/MovieSceneInterpolation.cpp, строка 524 · function

```
int32 UE::MovieScene::Interpolation::FQuadraticInterpolation::Solve(double Value,TInterpSolutions<FFrameTime,2> OutResults) const
```

AST · строки 524–533

```
526 Объявляет — const double C = Constant - Value;
529 Записывает в OutResults[0] значение FFrameTime::FromDecimal( (-B + FMath::Sqrt(B*B - 4.0*A*C)) / (2.0*A) ) + Origin
530 Записывает в OutResults[1] значение FFrameTime::FromDecimal( (-B - FMath::Sqrt(B*B - 4.0*A*C)) / (2.0*A) ) + Origin
532 Возвращает 2
```

<a id="sym-1467586"></a>

## UE::MovieScene::Interpolation::FQuadraticInterpolation::SolveWithin

Source/Runtime/MovieScene/Private/Channels/MovieSceneInterpolation.cpp, строка 535 · function

```
int32 UE::MovieScene::Interpolation::FQuadraticInterpolation::SolveWithin(FFrameTime Start,FFrameTime End,double Value,TInterpSolutions<FFrameTime,2> OutResults) const
```

AST · строки 535–553

```
537 Вызывает Solve(Value, OutResults)
539 Если (OutResults[0] < Start || OutResults[0] >= End)
541   Если (OutResults[1] < Start || OutResults[1] >= End)
543     Возвращает 0
545   Записывает в OutResults[0] значение OutResults[1]
546   Возвращает 1
548 Если (OutResults[1] < Start || OutResults[1] >= End)
550   Возвращает 1
552 Возвращает 2
```

<a id="sym-1467587"></a>

## UE::MovieScene::Interpolation::FQuadraticInterpolation::Derivative

Source/Runtime/MovieScene/Private/Channels/MovieSceneInterpolation.cpp, строка 555 · function

```
FLinearInterpolation UE::MovieScene::Interpolation::FQuadraticInterpolation::Derivative() const
```

Возвращает результат FLinearInterpolation с аргументами Origin, 2.0*A, B. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 555–558

```
557 Возвращает FLinearInterpolation(Origin, 2.0*A, B)
```

<a id="sym-1467588"></a>

## UE::MovieScene::Interpolation::FQuadraticInterpolation::Integral

Source/Runtime/MovieScene/Private/Channels/MovieSceneInterpolation.cpp, строка 560 · function

```
FCubicInterpolation UE::MovieScene::Interpolation::FQuadraticInterpolation::Integral(double ConstantOffset) const
```

Возвращает результат FCubicInterpolation с аргументами Origin, A/3.0, B/2.0, Constant, ConstantOffset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 560–563

```
562 Возвращает FCubicInterpolation(Origin, A/3.0, B/2.0, Constant, ConstantOffset)
```

<a id="sym-1467589"></a>

## UE::MovieScene::Interpolation::FCubicInterpolation::Evaluate

Source/Runtime/MovieScene/Private/Channels/MovieSceneInterpolation.cpp, строка 565 · function

```
double UE::MovieScene::Interpolation::FCubicInterpolation::Evaluate(FFrameTime InTime) const
```

AST · строки 565–574

```
567 Если (FMath::IsNearlyEqual(DX, 0.0))
569   Возвращает A
572 Объявляет — const double X = (InTime - Origin).AsDecimal() / DX;
573 Возвращает A*X*X*X + B*X*X + C*X + Constant
```

<a id="sym-1467590"></a>

## UE::MovieScene::Interpolation::FCubicInterpolation::Solve

Source/Runtime/MovieScene/Private/Channels/MovieSceneInterpolation.cpp, строка 576 · function

```
int32 UE::MovieScene::Interpolation::FCubicInterpolation::Solve(double Value,TInterpSolutions<FFrameTime,3> OutResults) const
```

AST · строки 576–594

```
578 Объявляет — double Coefficients[4] = { Constant-Value, C, B, A, };
585 Объявляет — double Solutions[3];
586 Объявляет — const int32 NumRealSolutions = UE::Curves::SolveCubic(Coefficients, Solutions);
588 Цикл — for (int32 Index = 0; Index < NumRealSolutions; ++Index)
590   Записывает в OutResults[Index] значение DX*FFrameTime::FromDecimal(Solutions[Index])+Origin
593 Возвращает NumRealSolutions
```

<a id="sym-1467591"></a>

## UE::MovieScene::Interpolation::FCubicInterpolation::SolveWithin

Source/Runtime/MovieScene/Private/Channels/MovieSceneInterpolation.cpp, строка 596 · function

```
int32 UE::MovieScene::Interpolation::FCubicInterpolation::SolveWithin(FFrameTime Start,FFrameTime End,double Value,TInterpSolutions<FFrameTime,3> OutResults) const
```

AST · строки 596–615

```
598 Объявляет — int32 NumSolutions = Solve(Value, OutResults);
601 Объявляет — int32 WritePos = 0;
602 Цикл — for (int32 Index = 0; Index < NumSolutions; ++Index)
604   Если (OutResults[Index] >= Start && OutResults[Index] <= End)
606     Если (Index != WritePos)
608       Записывает в OutResults[WritePos] значение OutResults[Index]
610     Операция — ++WritePos
614 Возвращает WritePos
```

<a id="sym-1467592"></a>

## UE::MovieScene::Interpolation::FCubicInterpolation::Derivative

Source/Runtime/MovieScene/Private/Channels/MovieSceneInterpolation.cpp, строка 617 · function

```
FQuadraticInterpolation UE::MovieScene::Interpolation::FCubicInterpolation::Derivative() const
```

AST · строки 617–620

```
619 Возвращает FQuadraticInterpolation(Origin, 3.0*A/(DX*DX*DX), 2.0*B/(DX*DX), C/DX)
```

<a id="sym-1467593"></a>

## UE::MovieScene::Interpolation::FCubicInterpolation::Integral

Source/Runtime/MovieScene/Private/Channels/MovieSceneInterpolation.cpp, строка 622 · function

```
FQuarticInterpolation UE::MovieScene::Interpolation::FCubicInterpolation::Integral(double ConstantOffset) const
```

Возвращает результат FQuarticInterpolation с аргументами Origin, A*DX/4.0, B*DX/3.0, C*DX/2.0, DX*Constant, ConstantOffset, DX. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 622–625

```
624 Возвращает FQuarticInterpolation(Origin, A*DX/4.0, B*DX/3.0, C*DX/2.0, DX*Constant, ConstantOffset, DX)
```

<a id="sym-1467594"></a>

## UE::MovieScene::Interpolation::FQuarticInterpolation::Evaluate

Source/Runtime/MovieScene/Private/Channels/MovieSceneInterpolation.cpp, строка 627 · function

```
double UE::MovieScene::Interpolation::FQuarticInterpolation::Evaluate(FFrameTime InTime) const
```

AST · строки 627–636

```
629 Если (FMath::IsNearlyEqual(DX, 0.0))
631   Возвращает A
634 Объявляет — const double X = (InTime - Origin).AsDecimal() / DX;
635 Возвращает A*X*X*X*X + B*X*X*X + C*X*X + D*X + Constant
```

<a id="sym-1467595"></a>

## UE::MovieScene::Interpolation::FQuarticInterpolation::Derivative

Source/Runtime/MovieScene/Private/Channels/MovieSceneInterpolation.cpp, строка 638 · function

```
FCubicInterpolation UE::MovieScene::Interpolation::FQuarticInterpolation::Derivative() const
```

Возвращает результат FCubicInterpolation с аргументами Origin, 4.0*A, 3.0*B, 2.0*C, D, DX. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 638–641

```
640 Возвращает FCubicInterpolation(Origin, 4.0*A, 3.0*B, 2.0*C, D, DX)
```

<a id="sym-1467596"></a>

## UE::MovieScene::Interpolation::FQuarticInterpolation::Solve

Source/Runtime/MovieScene/Private/Channels/MovieSceneInterpolation.cpp, строка 643 · function

```
int32 UE::MovieScene::Interpolation::FQuarticInterpolation::Solve(double Value,TInterpSolutions<FFrameTime,4> OutResults) const
```

AST · строки 643–730

```
647 Объявляет — const double A_ = 1.0;
648 Объявляет — const double B_ = B/A;
649 Объявляет — const double C_ = C/A;
650 Объявляет — const double D_ = D/A;
651 Объявляет — const double E_ = (Constant - Value)/A;
654 Объявляет — const double P = C_ - (3.0*B_*B_) / 8.0;
655 Объявляет — const double Q = D_ - (B_*C_)/2.0 + (B_*B_*B_)/8.0;
656 Объявляет — const double R = E_ - (B_*D_)/4.0 + (B_*B_*C_)/16.0 - (3.0*B_*B_*B_*B_)/256.0;
681 Объявляет — double Coefficients[4] = { -(Q*Q), // d (P*P - 4.0*R), // c (2.0*P), // b 1.0, // a };
688 Объявляет — double Solutions[3];
689 Объявляет — const int32 NumSolutions = UE::Curves::SolveCubic(Coefficients, Solutions);
691 Объявляет — int32 SolutionToUse = INDEX_NONE;
694 Цикл — for (int32 Index = 0; Index < NumSolutions; ++Index)
696   Записывает в SolutionToUse значение Index
699   Если (Solutions[Index] > 0.0)
701     Выходит из ближайшего цикла или switch — break;
705 Объявляет — int32 SolutionIndex = 0;
706 Если (SolutionToUse != INDEX_NONE)
708   Объявляет — const double U = FMath::Sqrt(FMath::Abs(Solutions[0]));
709   Объявляет — const double S = -U;
710   Объявляет — const double T = (U*U*U + P*U + Q) / (2.0*U);
711   Объявляет — const double V = T - (Q / U);
713   Объявляет — const double USquaredMinusFourV = U*U - 4.0*V;
714   Объявляет — const double SSquaredMinusFourT = S*S - 4.0*T;
715   Объявляет — const double BOverFourA = B_ / (4.0*A_);
717   Если (USquaredMinusFourV >= 0.0)
719     Записывает в OutResults[SolutionIndex++] значение FFrameTime::FromDecimal(( (-U + FMath::Sqrt(USquaredMinusFourV)) / 2.0 ) - BOverFourA) + Origin
720     Записывает в OutResults[SolutionIndex++] значение FFrameTime::FromDecimal(( (-U - FMath::Sqrt(USquaredMinusFourV)) / 2.0 ) - BOverFourA) + Origin
722   Если (SSquaredMinusFourT >= 0.0)
724     Записывает в OutResults[SolutionIndex++] значение FFrameTime::FromDecimal(( (-S + FMath::Sqrt(SSquaredMinusFourT)) / 2.0 ) - BOverFourA) + Origin
725     Записывает в OutResults[SolutionIndex++] значение FFrameTime::FromDecimal(( (-S - FMath::Sqrt(SSquaredMinusFourT)) / 2.0 ) - BOverFourA) + Origin
729 Возвращает SolutionIndex
```

<a id="sym-1467597"></a>

## UE::MovieScene::Interpolation::FQuarticInterpolation::SolveWithin

Source/Runtime/MovieScene/Private/Channels/MovieSceneInterpolation.cpp, строка 732 · function

```
int32 UE::MovieScene::Interpolation::FQuarticInterpolation::SolveWithin(FFrameTime Start,FFrameTime End,double Value,TInterpSolutions<FFrameTime,4> OutResults) const
```

AST · строки 732–751

```
734 Объявляет — int32 NumSolutions = Solve(Value, OutResults);
737 Объявляет — int32 WritePos = 0;
738 Цикл — for (int32 Index = 0; Index < NumSolutions; ++Index)
740   Если (OutResults[Index] >= Start && OutResults[Index] <= End)
742     Если (Index != WritePos)
744       Записывает в OutResults[WritePos] значение OutResults[Index]
746     Операция — ++WritePos
750 Возвращает WritePos
```

<a id="sym-1467598"></a>

## UE::MovieScene::Interpolation::FCubicBezierInterpolation::FCubicBezierInterpolation

Source/Runtime/MovieScene/Private/Channels/MovieSceneInterpolation.cpp, строка 753 · function

```
UE::MovieScene::Interpolation::FCubicBezierInterpolation::FCubicBezierInterpolation(FFrameNumber InOrigin,double InDX,double InStartValue,double InEndValue,double InStartTangent,double InEndTangent)
```

AST · строки 753–763

```
754 Инициализирует — : DX(InDX) , Origin(InOrigin)
757 Объявляет — constexpr double OneThird = 1.0 / 3.0;
759 Записывает в P0 значение InStartValue
760 Записывает в P1 значение P0 + (InStartTangent * DX * OneThird)
761 Записывает в P3 значение InEndValue
762 Записывает в P2 значение P3 - (InEndTangent * DX * OneThird)
```

<a id="sym-1467599"></a>

## UE::MovieScene::Interpolation::FCubicBezierInterpolation::AsCubic

Source/Runtime/MovieScene/Private/Channels/MovieSceneInterpolation.cpp, строка 765 · function

```
FCubicInterpolation UE::MovieScene::Interpolation::FCubicBezierInterpolation::AsCubic() const
```

AST · строки 765–786

```
770 Объявляет — const double OneOverDxCubed = 1.0 / (DX * DX * DX);
771 Объявляет — const double OneOverDxSquared = 1.0 / (DX * DX);
772 Объявляет — const double OneOverDx = 1.0 / (DX);
774 Объявляет — const double A = OneOverDxCubed*(-P0 + 3.0*P1 - 3.0*P2 + P3);
775 Объявляет — const double B = OneOverDxSquared*(3.0*P0 - 6.0*P1 + 3.0*P2);
776 Объявляет — const double C = OneOverDx*3.0*(-P0 + P1);
777 Объявляет — const double D = P0;
779 Возвращает FCubicInterpolation( Origin, A, B, C, D, 1.0)
```

<a id="sym-1467600"></a>

## UE::MovieScene::Interpolation::FCubicBezierInterpolation::Evaluate

Source/Runtime/MovieScene/Private/Channels/MovieSceneInterpolation.cpp, строка 788 · function

```
double UE::MovieScene::Interpolation::FCubicBezierInterpolation::Evaluate(FFrameTime InTime) const
```

AST · строки 788–797

```
790 Если (FMath::IsNearlyEqual(DX, 0.0))
792   Возвращает P3
795 Объявляет — const float Interp = static_cast<float>((InTime - Origin).AsDecimal() / DX);
796 Возвращает UE::Curves::BezierInterp(P0, P1, P2, P3, Interp)
```

<a id="sym-1467601"></a>

## UE::MovieScene::Interpolation::FCubicBezierInterpolation::Derivative

Source/Runtime/MovieScene/Private/Channels/MovieSceneInterpolation.cpp, строка 799 · function

```
FQuadraticInterpolation UE::MovieScene::Interpolation::FCubicBezierInterpolation::Derivative() const
```

AST · строки 799–802

```
801 Возвращает AsCubic().Derivative()
```

<a id="sym-1467602"></a>

## UE::MovieScene::Interpolation::FCubicBezierInterpolation::Integral

Source/Runtime/MovieScene/Private/Channels/MovieSceneInterpolation.cpp, строка 803 · function

```
FQuarticInterpolation UE::MovieScene::Interpolation::FCubicBezierInterpolation::Integral(double ConstantOffset) const
```

AST · строки 803–806

```
805 Возвращает AsCubic().Integral(ConstantOffset)
```

<a id="sym-1467603"></a>

## UE::MovieScene::Interpolation::FCubicBezierInterpolation::Solve

Source/Runtime/MovieScene/Private/Channels/MovieSceneInterpolation.cpp, строка 808 · function

```
int32 UE::MovieScene::Interpolation::FCubicBezierInterpolation::Solve(double InValue,TInterpSolutions<FFrameTime,4> OutResults) const
```

AST · строки 808–837

```
814 Объявляет — double Coefficients[4] = { (P0-InValue), // d (-3.0 * P0 + 3.0 * P1), // c (3.0 * P0 - 6.0 * P1 + 3.0 * P2), // b (-P0 + 3.0 * P1 - 3.0 * P2 + P3), // a };
821 Объявляет — double Solutions[3];
822 Объявляет — const int32 NumRealSolutions = UE::Curves::SolveCubic(Coefficients, Solutions);
824 Объявляет — int32 NumSolutionsWithinRange = 0;
825 Цикл — for (int32 Index = 0; Index < NumRealSolutions; ++Index)
827   Объявляет — double Solution = Solutions[Index];
829   Если (Solution >= -UE_SMALL_NUMBER && Solution <= 1.0 + UE_SMALL_NUMBER)
831     Записывает в Solution значение FMath::Clamp(Solution, 0.0, 1.0)
832     Записывает в OutResults[NumSolutionsWithinRange++] значение FFrameTime::FromDecimal(Solution*DX) + Origin
836 Возвращает NumSolutionsWithinRange
```

<a id="sym-1467604"></a>

## UE::MovieScene::Interpolation::FWeightedCubicInterpolation::FWeightedCubicInterpolation

Source/Runtime/MovieScene/Private/Channels/MovieSceneInterpolation.cpp, строка 839 · function

```
UE::MovieScene::Interpolation::FWeightedCubicInterpolation::FWeightedCubicInterpolation(FFrameRate TickResolution,FFrameNumber InOrigin,FFrameNumber StartTime,double StartValue,double StartTangent,double StartTangentWeight,bool bStartIsWeighted,FFrameNumber EndTime,double EndValue,double EndTangent,double EndTangentWeight,bool bEndIsWeighted)
```

AST · строки 839–937

```
855 Объявляет — constexpr double OneThird = 1.0 / 3.0;
857 Объявляет — const float TimeInterval = TickResolution.AsInterval();
858 Объявляет — const float ToSeconds = 1.0f / TimeInterval;
860 Объявляет — const double Time1 = TickResolution.AsSeconds(StartTime);
861 Объявляет — const double Time2 = TickResolution.AsSeconds(EndTime);
862 Объявляет — const double DXInSeconds = Time2 - Time1;
864 Записывает в Origin значение InOrigin
865 Записывает в DX значение (EndTime - StartTime).Value
866 Записывает в StartKeyValue значение StartValue
867 Записывает в EndKeyValue значение EndValue
869 Объявляет — double StartCosAngle, StartSinAngle, StartAngle;
872 Записывает в StartAngle значение FMath::Atan(StartTangent * ToSeconds)
873 Вызывает FMath::SinCos(&StartSinAngle, &StartCosAngle, StartAngle)
875 Если (bStartIsWeighted)
877   Записывает в StartWeight значение StartTangentWeight
879 Иначе
881   Объявляет — const double LeaveTangentNormalized = StartTangent / TimeInterval;
882   Объявляет — const double DY = LeaveTangentNormalized * DXInSeconds;
883   Записывает в StartWeight значение FMath::Sqrt(DXInSeconds*DXInSeconds + DY*DY) * OneThird
886 Объявляет — double StartKeyTanX = StartCosAngle * StartWeight + Time1;
887 Записывает в StartKeyTanY значение StartSinAngle * StartWeight + StartValue
889 Объявляет — double EndCosAngle, EndSinAngle, EndAngle;
892 Записывает в EndAngle значение FMath::Atan(EndTangent * ToSeconds)
893 Вызывает FMath::SinCos(&EndSinAngle, &EndCosAngle, EndAngle)
895 Если (bEndIsWeighted)
897   Записывает в EndWeight значение EndTangentWeight
899 Иначе
901   Объявляет — const double ArriveTangentNormalized = EndTangent / TimeInterval;
902   Объявляет — const double DY = ArriveTangentNormalized * DXInSeconds;
903   Записывает в EndWeight значение FMath::Sqrt(DXInSeconds*DXInSeconds + DY*DY) * OneThird
906 Объявляет — double EndKeyTanX = -EndCosAngle * EndWeight + Time2;
907 Записывает в EndKeyTanY значение -EndSinAngle * EndWeight + EndValue
909 Если (GAvoidOverlappingWeightedTangents)
911   Если (EndKeyTanX < StartKeyTanX)
914     Объявляет — const double Overlap = StartKeyTanX - EndKeyTanX;
915     Объявляет — double FirstXDistance = StartKeyTanX - Time1;
916     Объявляет — double SecondXDistance = Time2 - EndKeyTanX;
917     Объявляет — const double Total = FirstXDistance + SecondXDistance;
918     Объявляет — const double FirstProportion = FirstXDistance / Total;
919     Объявляет — const double SecondProption = SecondXDistance / Total;
920     Объявляет — const double MoveFirstBack = Overlap * FirstProportion;
921     Объявляет — const double MoveSecondForward = Overlap * SecondProption;
923     Обновляет StartKeyTanX операцией -= с MoveFirstBack
924     Записывает в FirstXDistance значение StartKeyTanX - Time1
925     Объявляет — const double FirstYDistance = (FirstXDistance)*FMath::Tan(StartAngle);
926     Записывает в StartKeyTanY значение FirstYDistance + StartValue
928     Обновляет EndKeyTanX операцией += с MoveSecondForward
929     Записывает в SecondXDistance значение Time2 - EndKeyTanX
930     Объявляет — const double SecondYDistance = (SecondXDistance) * -FMath::Tan(EndAngle);
931     Записывает в EndKeyTanY значение SecondYDistance + EndValue
935 Записывает в NormalizedStartTanDX значение (StartKeyTanX - Time1) / DXInSeconds
936 Записывает в NormalizedEndTanDX значение (EndKeyTanX - Time1) / DXInSeconds
```

<a id="sym-1467605"></a>

## UE::MovieScene::Interpolation::FWeightedCubicInterpolation::Evaluate

Source/Runtime/MovieScene/Private/Channels/MovieSceneInterpolation.cpp, строка 939 · function

```
double UE::MovieScene::Interpolation::FWeightedCubicInterpolation::Evaluate(FFrameTime InTime) const
```

AST · строки 939–987

```
941 Объявляет — const double Interp = (InTime - Origin).AsDecimal() / DX;
943 Объявляет — double Coeff[4];
944 Объявляет — double Results[3];
947 Вызывает UE::Curves::BezierToPower( 0.0, NormalizedStartTanDX, NormalizedEndTanDX, 1.0, &(Coeff[3]), &(Coeff[2]), &(Coeff[1]), &(Coeff[0]) )
952 Записывает в Coeff[0] значение Coeff[0] - Interp
954 Объявляет — const int32 NumResults = UE::Curves::SolveCubic(Coeff, Results);
955 Объявляет — double NewInterp = Interp;
956 Если (NumResults == 1)
958   Записывает в NewInterp значение Results[0]
960 Иначе
962   Записывает в NewInterp значение TNumericLimits<double>::Lowest()
963   Перебор — for (double Result : Results)
965     Если ((Result > 0.0 || FMath::IsNearlyEqual(Result, 0.0)) && (Result < 1.0 || FMath::IsNearlyEqual(Result, 1.0)))
967       Если (NewInterp < 0.0 || Result > NewInterp)
969         Записывает в NewInterp значение Result
974   Если (NewInterp == TNumericLimits<double>::Lowest())
976     Записывает в NewInterp значение 0.0
981 Объявляет — const double P0 = StartKeyValue;
982 Объявляет — const double P1 = StartKeyTanY;
983 Объявляет — const double P3 = EndKeyValue;
984 Объявляет — const double P2 = EndKeyTanY;
986 Возвращает UE::Curves::BezierInterp(P0, P1, P2, P3, static_cast<float>(NewInterp))
```

<a id="sym-1467606"></a>

## UE::MovieScene::Interpolation::FWeightedCubicInterpolation::Solve

Source/Runtime/MovieScene/Private/Channels/MovieSceneInterpolation.cpp, строка 989 · function

```
int32 UE::MovieScene::Interpolation::FWeightedCubicInterpolation::Solve(double InValue,TInterpSolutions<FFrameTime,4> OutResults) const
```

AST · строки 989–1028

```
992 Объявляет — const double P0 = StartKeyValue;
993 Объявляет — const double P1 = StartKeyTanY;
994 Объявляет — const double P3 = EndKeyValue;
995 Объявляет — const double P2 = EndKeyTanY;
1001 Объявляет — double Coefficients[4] = { (P0-InValue), // d (-3.0 * P0 + 3.0 * P1), // c (3.0 * P0 - 6.0 * P1 + 3.0 * P2), // b (-P0 + 3.0 * P1 - 3.0 * P2 + P3), // a };
1008 Объявляет — double Solutions[3];
1009 Объявляет — const int32 NumRealSolutions = UE::Curves::SolveCubic(Coefficients, Solutions);
1011 Объявляет — FFrameTime InitialSolutions[3];
1012 Объявляет — int32 NumSolutionsWithinRange = 0;
1013 Цикл — for (int32 Index = 0; Index < NumRealSolutions; ++Index)
1015   Объявляет — double Solution = Solutions[Index];
1017   Если (Solution >= -UE_SMALL_NUMBER && Solution <= 1.0 + UE_SMALL_NUMBER)
1019     Записывает в Solution значение FMath::Clamp(Solution, 0.0, 1.0)
1022     Записывает в Solution значение UE::Curves::BezierInterp(0.0, NormalizedStartTanDX, NormalizedEndTanDX, 1.0, static_cast<float>(Solution))
1023     Записывает в OutResults[NumSolutionsWithinRange++] значение FFrameTime::FromDecimal(Solution*DX) + Origin
1027 Возвращает NumSolutionsWithinRange
```

<a id="sym-1467607"></a>

## FMovieSceneObjectPathChannelKeyValue::SerializeFromMismatchedTag

Source/Runtime/MovieScene/Private/Channels/MovieSceneObjectPathChannel.cpp, строка 8 · function

```
bool FMovieSceneObjectPathChannelKeyValue::SerializeFromMismatchedTag(const FPropertyTag & Tag,FStructuredArchive::FSlot Slot)
```

AST · строки 8–30

```
10 Если (Tag.Type == NAME_SoftObjectProperty)
12   Объявляет — FSoftObjectPtr OldProperty;
13   Операция — Slot << OldProperty
15   Записывает в SoftPtr значение OldProperty.ToSoftObjectPath()
16   Если (OldProperty.ToSoftObjectPath().GetSubPathString().Len() == 0)
19     Объявляет — UObject* RawObject = OldProperty.LoadSynchronous();
22     Если (RawObject && !RawObject->GetTypedOuter<UWorld>())
24       Записывает в HardPtr значение RawObject
27   Возвращает true
29 Возвращает false
```

<a id="sym-1467608"></a>

## FMovieSceneObjectPathChannelKeyValue::FMovieSceneObjectPathChannelKeyValue

Source/Runtime/MovieScene/Private/Channels/MovieSceneObjectPathChannel.cpp, строка 32 · function

```
FMovieSceneObjectPathChannelKeyValue::FMovieSceneObjectPathChannelKeyValue(UObject * InObject)
```

AST · строки 32–37

```
33 Инициализирует — : SoftPtr(nullptr) , HardPtr(nullptr)
36 Записывает в *this значение InObject
```

<a id="sym-1467609"></a>

## FMovieSceneObjectPathChannelKeyValue::operator =

Source/Runtime/MovieScene/Private/Channels/MovieSceneObjectPathChannel.cpp, строка 39 · function

```
FMovieSceneObjectPathChannelKeyValue & FMovieSceneObjectPathChannelKeyValue::operator =(UObject * NewObject)
```

Границы Ctags · строки 39–53

```
42 Если (!NewObject || NewObject->GetTypedOuter<UWorld>())
44   Записывает в HardPtr значение nullptr
46 Иначе
48   Записывает в HardPtr значение NewObject
51 Записывает в SoftPtr значение NewObject
52 Возвращает *this
```

<a id="sym-1467610"></a>

## FMovieSceneObjectPathChannelKeyValue::Get

Source/Runtime/MovieScene/Private/Channels/MovieSceneObjectPathChannel.cpp, строка 55 · function

```
UObject * FMovieSceneObjectPathChannelKeyValue::Get() const
```

AST · строки 55–74

```
57 Если (!HardPtr && !SoftPtr.IsNull())
59   Объявляет — UObject* ResolvedPtr = SoftPtr.Get();
60   Если (!ResolvedPtr)
62     Записывает в ResolvedPtr значение SoftPtr.LoadSynchronous()
66   Если (ResolvedPtr && !ResolvedPtr->GetTypedOuter<UWorld>())
68     Записывает в HardPtr значение ResolvedPtr
70   Возвращает ResolvedPtr
73 Возвращает HardPtr
```

<a id="sym-1467611"></a>

## FMovieSceneObjectPathChannel::Evaluate

Source/Runtime/MovieScene/Private/Channels/MovieSceneObjectPathChannel.cpp, строка 76 · function

```
bool FMovieSceneObjectPathChannel::Evaluate(FFrameTime InTime,UObject * & OutValue) const
```

AST · строки 76–91

```
78 Если (Times.Num())
80   Объявляет — const int32 Index = FMath::Max(0, Algo::UpperBound(Times, InTime.FrameNumber)-1);
81   Записывает в OutValue значение Values[Index].Get()
82   Возвращает true
84 Иначе
84   Если (!DefaultValue.GetSoftPtr().IsNull())
86     Записывает в OutValue значение DefaultValue.Get()
87     Возвращает true
90 Возвращает false
```

<a id="sym-1467612"></a>

## FMovieSceneObjectPathChannel::GetKeys

Source/Runtime/MovieScene/Private/Channels/MovieSceneObjectPathChannel.cpp, строка 93 · function

```
void FMovieSceneObjectPathChannel::GetKeys(const TRange<FFrameNumber> & WithinRange,TArray<FFrameNumber> * OutKeyTimes,TArray<FKeyHandle> * OutKeyHandles)
```

AST · строки 93–96

```
95 Вызывает GetData().GetKeys(WithinRange, OutKeyTimes, OutKeyHandles)
```

<a id="sym-1467613"></a>

## FMovieSceneObjectPathChannel::GetKeyTimes

Source/Runtime/MovieScene/Private/Channels/MovieSceneObjectPathChannel.cpp, строка 98 · function

```
void FMovieSceneObjectPathChannel::GetKeyTimes(TArrayView<const FKeyHandle> InHandles,TArrayView<FFrameNumber> OutKeyTimes)
```

AST · строки 98–101

```
100 Вызывает GetData().GetKeyTimes(InHandles, OutKeyTimes)
```

<a id="sym-1467614"></a>

## FMovieSceneObjectPathChannel::SetKeyTimes

Source/Runtime/MovieScene/Private/Channels/MovieSceneObjectPathChannel.cpp, строка 103 · function

```
void FMovieSceneObjectPathChannel::SetKeyTimes(TArrayView<const FKeyHandle> InHandles,TArrayView<const FFrameNumber> InKeyTimes)
```

AST · строки 103–106

```
105 Вызывает GetData().SetKeyTimes(InHandles, InKeyTimes)
```

<a id="sym-1467615"></a>

## FMovieSceneObjectPathChannel::DuplicateKeys

Source/Runtime/MovieScene/Private/Channels/MovieSceneObjectPathChannel.cpp, строка 108 · function

```
void FMovieSceneObjectPathChannel::DuplicateKeys(TArrayView<const FKeyHandle> InHandles,TArrayView<FKeyHandle> OutNewHandles)
```

AST · строки 108–111

```
110 Вызывает GetData().DuplicateKeys(InHandles, OutNewHandles)
```

<a id="sym-1467616"></a>

## FMovieSceneObjectPathChannel::DeleteKeysFrom

Source/Runtime/MovieScene/Private/Channels/MovieSceneObjectPathChannel.cpp, строка 113 · function

```
void FMovieSceneObjectPathChannel::DeleteKeysFrom(FFrameNumber InTime,bool bDeleteKeysBefore)
```

AST · строки 113–126

```
116 Если (GetData().GetTimes().Num() > 0)
118   Объявляет — UObject* Value = nullptr;
119   Если (Evaluate(InTime, Value))
121     Вызывает GetData().UpdateOrAddKey(InTime, Value)
125 Вызывает GetData().DeleteKeysFrom(InTime, bDeleteKeysBefore)
```

<a id="sym-1467617"></a>

## FMovieSceneObjectPathChannel::DeleteKeys

Source/Runtime/MovieScene/Private/Channels/MovieSceneObjectPathChannel.cpp, строка 128 · function

```
void FMovieSceneObjectPathChannel::DeleteKeys(TArrayView<const FKeyHandle> InHandles)
```

AST · строки 128–131

```
130 Вызывает GetData().DeleteKeys(InHandles)
```

<a id="sym-1467618"></a>

## FMovieSceneObjectPathChannel::RemapTimes

Source/Runtime/MovieScene/Private/Channels/MovieSceneObjectPathChannel.cpp, строка 133 · function

```
void FMovieSceneObjectPathChannel::RemapTimes(const UE::MovieScene::IRetimingInterface & Retimer)
```

AST · строки 133–136

```
135 Вызывает GetData().RemapTimes(Retimer)
```

<a id="sym-1467619"></a>

## FMovieSceneObjectPathChannel::ComputeEffectiveRange

Source/Runtime/MovieScene/Private/Channels/MovieSceneObjectPathChannel.cpp, строка 138 · function

```
TRange<FFrameNumber> FMovieSceneObjectPathChannel::ComputeEffectiveRange() const
```

AST · строки 138–141

```
140 Возвращает GetData().GetTotalRange()
```

<a id="sym-1467620"></a>

## FMovieSceneObjectPathChannel::GetNumKeys

Source/Runtime/MovieScene/Private/Channels/MovieSceneObjectPathChannel.cpp, строка 143 · function

```
int32 FMovieSceneObjectPathChannel::GetNumKeys() const
```

Возвращает результат Times.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 143–146

```
145 Возвращает Times.Num()
```

<a id="sym-1467621"></a>

## FMovieSceneObjectPathChannel::Reset

Source/Runtime/MovieScene/Private/Channels/MovieSceneObjectPathChannel.cpp, строка 148 · function

```
void FMovieSceneObjectPathChannel::Reset()
```

AST · строки 148–151

```
150 Возвращает GetData().Reset()
```

<a id="sym-1467622"></a>

## FMovieSceneObjectPathChannel::Offset

Source/Runtime/MovieScene/Private/Channels/MovieSceneObjectPathChannel.cpp, строка 153 · function

```
void FMovieSceneObjectPathChannel::Offset(FFrameNumber DeltaPosition)
```

AST · строки 153–156

```
155 Вызывает GetData().Offset(DeltaPosition)
```

<a id="sym-1467623"></a>

## FMovieSceneObjectPathChannel::GetHandle

Source/Runtime/MovieScene/Private/Channels/MovieSceneObjectPathChannel.cpp, строка 158 · function

```
FKeyHandle FMovieSceneObjectPathChannel::GetHandle(int32 Index)
```

AST · строки 158–161

```
160 Возвращает GetData().GetHandle(Index)
```

<a id="sym-1467624"></a>

## FMovieSceneObjectPathChannel::GetIndex

Source/Runtime/MovieScene/Private/Channels/MovieSceneObjectPathChannel.cpp, строка 163 · function

```
int32 FMovieSceneObjectPathChannel::GetIndex(FKeyHandle Handle)
```

AST · строки 163–166

```
165 Возвращает GetData().GetIndex(Handle)
```

<a id="sym-1467625"></a>

## FMovieSceneObjectPathChannel::Optimize

Source/Runtime/MovieScene/Private/Channels/MovieSceneObjectPathChannel.cpp, строка 168 · function

```
void FMovieSceneObjectPathChannel::Optimize(const FKeyDataOptimizationParams & InParameters)
```

AST · строки 168–169

```
169 Пустое тело функции.
```

<a id="sym-1467626"></a>

## FMovieSceneObjectPathChannel::ClearDefault

Source/Runtime/MovieScene/Private/Channels/MovieSceneObjectPathChannel.cpp, строка 171 · function

```
void FMovieSceneObjectPathChannel::ClearDefault()
```

Передаёт управление RemoveDefault без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 171–174

```
173 Вызывает RemoveDefault()
```

<a id="sym-1467627"></a>

## FMovieSceneObjectPathChannel::SetDefault

Source/Runtime/MovieScene/Private/Channels/MovieSceneObjectPathChannel.cpp, строка 176 · function

```
void FMovieSceneObjectPathChannel::SetDefault(const FMovieSceneObjectPathChannelKeyValue & InDefaultValue)
```

Выполняет присваивание DefaultValue из InDefaultValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 176–179

```
178 Записывает в DefaultValue значение InDefaultValue
```

<a id="sym-1467628"></a>

## UE::MovieScene::FPiecewiseCurve::Integral

Source/Runtime/MovieScene/Private/Channels/MovieScenePiecewiseCurve.cpp, строка 9 · function

```
FPiecewiseCurve UE::MovieScene::FPiecewiseCurve::Integral() const
```

AST · строки 9–28

```
11 Объявляет — using namespace Interpolation;
13 Объявляет — FPiecewiseCurve IntegralCurve;
15 Объявляет — double IntegralOffset = 0.0;
17 Перебор — for (const FCachedInterpolation& Value : Values)
19   Объявляет — TOptional<FCachedInterpolation> IntegralPiece = Value.ComputeIntegral(IntegralOffset);
20   Если (ensure(IntegralPiece.IsSet()))
22     Вызывает IntegralPiece->Evaluate(Value.GetRange().End, IntegralOffset)
23     Вызывает IntegralCurve.Values.Emplace(IntegralPiece.GetValue())
27 Возвращает IntegralCurve
```

<a id="sym-1467629"></a>

## UE::MovieScene::FPiecewiseCurve::Derivative

Source/Runtime/MovieScene/Private/Channels/MovieScenePiecewiseCurve.cpp, строка 31 · function

```
FPiecewiseCurve UE::MovieScene::FPiecewiseCurve::Derivative() const
```

AST · строки 31–46

```
33 Объявляет — using namespace Interpolation;
35 Объявляет — FPiecewiseCurve DerivativeCurve;
37 Перебор — for (const FCachedInterpolation& Value : Values)
39   Объявляет — TOptional<FCachedInterpolation> DerivativePiece = Value.ComputeDerivative();
40   Если (ensure(DerivativePiece.IsSet()))
42     Вызывает DerivativeCurve.Values.Emplace(DerivativePiece.GetValue())
45 Возвращает DerivativeCurve
```

<a id="sym-1467630"></a>

## UE::MovieScene::FPiecewiseCurve::Offset

Source/Runtime/MovieScene/Private/Channels/MovieScenePiecewiseCurve.cpp, строка 49 · function

```
void UE::MovieScene::FPiecewiseCurve::Offset(double Amount)
```

AST · строки 49–57

```
51 Объявляет — using namespace Interpolation;
53 Перебор — for (FCachedInterpolation& Value : Values)
55   Вызывает Value.Offset(Amount)
```

<a id="sym-1467631"></a>

## UE::MovieScene::FPiecewiseCurve::GetInterpolationForTime

Source/Runtime/MovieScene/Private/Channels/MovieScenePiecewiseCurve.cpp, строка 60 · function

```
Interpolation::FCachedInterpolation UE::MovieScene::FPiecewiseCurve::GetInterpolationForTime(FFrameTime InTime) const
```

AST · строки 60–73

```
62 Объявляет — using namespace Interpolation;
64 Перебор — for (const FCachedInterpolation& Interp : Values)
66   Если (Interp.GetRange().Contains(InTime.FrameNumber))
68     Возвращает Interp
72 Возвращает FCachedInterpolation()
```

<a id="sym-1467632"></a>

## UE::MovieScene::FPiecewiseCurve::Evaluate

Source/Runtime/MovieScene/Private/Channels/MovieScenePiecewiseCurve.cpp, строка 76 · function

```
bool UE::MovieScene::FPiecewiseCurve::Evaluate(FFrameTime InTime,double & OutResult) const
```

AST · строки 76–86

```
78 Объявляет — using namespace Interpolation;
80 Объявляет — FCachedInterpolation Interp = GetInterpolationForTime(InTime);
81 Если (Interp.IsValid())
83   Возвращает Interp.Evaluate(InTime, OutResult)
85 Возвращает false
```

<a id="sym-1467633"></a>

## UE::MovieScene::FPiecewiseCurve::InverseEvaluate

Source/Runtime/MovieScene/Private/Channels/MovieScenePiecewiseCurve.cpp, строка 89 · function

```
TOptional<FFrameTime> UE::MovieScene::FPiecewiseCurve::InverseEvaluate(double InValue,FFrameTime InTimeHint,EInverseEvaluateFlags Flags) const
```

AST · строки 89–234

```
91 Объявляет — using namespace UE::MovieScene::Interpolation;
94 Если (Values.Num() == 0)
97   Возвращает TOptional<FFrameTime>()
101 Объявляет — int32 MaxIterations = Values.Num();
103 Объявляет — const FFrameNumber MinFrame = Values[0].GetRange().Start;
104 Объявляет — const FFrameNumber MaxFrame = Values.Last().GetRange().End;
105 Объявляет — const int32 TimeHintCycle = 0;
108 Объявляет — FCachedInterpolation NextInterp = GetInterpolationForTime(InTimeHint);
109 Если (!NextInterp.IsValid())
111   Возвращает TOptional<FFrameTime>()
115 Объявляет — FCachedInterpolation PrevInterp = EnumHasAnyFlags(Flags, EInverseEvaluateFlags::Backwards) ? GetInterpolationForTime(NextInterp.GetRange().Start-1) : FCachedInterpolation();
121 Объявляет — FFrameTime TmpSolutions[4];
122 Объявляет — TOptional<FFrameTime> Result;
123 Объявляет — TOptional<int32> ResultCycleDiff;
125 Объявляет — double Difference = std::numeric_limits<double>::max();
127 Объявляет — int32 IterationCount = 0;
130 Объявляет — auto ReportSolution = [Flags, InTimeHint, TimeHintCycle, MinFrame, MaxFrame, &Result, &Difference, &ResultCycleDiff](FFrameTime InResult) { // Reject solutions that occur at the same time hint if we're not searching with the equal flag
		if (!EnumHasAnyFlags(Flags, EInverseEvaluateFlags::Equal) && InResult == InTimeHint)
		{
			return false;
		}

		// Reject solutions that occur before the time hint if we're not searching backwards if (!EnumHasAnyFlags(Flags, EInverseEvaluateFlags::Backwards) && InResult < InTimeHint) { return false; } // Reject solutions that occur after the time hint if we're not searching forwards
		if (!EnumHasAnyFlags(Flags, EInverseEvaluateFlags::Forwards) && InResult > InTimeHint)
		{
			return false;
		}

		const int32 SolutionCycle = 0;//CycleTime(MinFrame, MaxFrame, InResult).CycleCount;

		// Reject solutions that occur in a different cycle if we don't allow cycling if(!EnumHasAnyFlags(Flags, EInverseEvaluateFlags::Cycle) && SolutionCycle != TimeHintCycle) { return false; } const double ThisDiff = FMath::Abs((InResult - InTimeHint).AsDecimal()); const int32 CycleDiff = FMath::Abs(SolutionCycle - TimeHintCycle); if (Result.IsSet()) { if (CycleDiff > ResultCycleDiff.GetValue()) { return false; } if (ThisDiff > Difference) { return false; } } Result = InResult; Difference = ThisDiff; ResultCycleDiff = CycleDiff; return true; };
181 Цикл с условием — while (NextInterp.IsValid() && IterationCount < MaxIterations)
183   Операция — ++IterationCount
185   Объявляет — const int32 LocalNumSolutions = NextInterp.InverseEvaluate(InValue, TmpSolutions);
187   Цикл — for (int32 SolutionIndex = 0; SolutionIndex < LocalNumSolutions; ++SolutionIndex)
189     Вызывает ReportSolution(TmpSolutions[SolutionIndex])
192   Если (!Result.IsSet() && EnumHasAnyFlags(Flags, EInverseEvaluateFlags::Forwards))
195     Объявляет — FFrameNumber ThisInterpEnd = NextInterp.GetRange().End;
196     Если (ThisInterpEnd < TNumericLimits<FFrameNumber>::Max())
198       Записывает в NextInterp значение GetInterpolationForTime(ThisInterpEnd+1)
199       Переходит к следующей итерации — continue;
204   Выходит из ближайшего цикла или switch — break;
208 Цикл с условием — while (PrevInterp.IsValid() && IterationCount < MaxIterations)
210   Операция — ++IterationCount
212   Объявляет — const int32 LocalNumSolutions = PrevInterp.InverseEvaluate(InValue, TmpSolutions);
213   Цикл — for (int32 SolutionIndex = 0; SolutionIndex < LocalNumSolutions; ++SolutionIndex)
215     Вызывает ReportSolution(TmpSolutions[SolutionIndex])
218   Если (!Result.IsSet())
221     Объявляет — FFrameNumber ThisInterpStart = PrevInterp.GetRange().Start;
222     Если (ThisInterpStart > TNumericLimits<FFrameNumber>::Lowest())
224       Записывает в PrevInterp значение GetInterpolationForTime(ThisInterpStart-1)
225       Переходит к следующей итерации — continue;
230   Выходит из ближайшего цикла или switch — break;
233 Возвращает Result
```

<a id="sym-1467634"></a>

## UE::MovieScene::FPiecewiseCurve::InverseEvaluate::__anonf731553c0102

Source/Runtime/MovieScene/Private/Channels/MovieScenePiecewiseCurve.cpp, строка 131 · function

```
UE::MovieScene::FPiecewiseCurve::InverseEvaluate::__anonf731553c0102(FFrameTime InResult)
```

Лямбда AST · строки 131–177

```
130 Захват лямбды — [Flags, InTimeHint, TimeHintCycle, MinFrame, MaxFrame, &Result, &Difference, &ResultCycleDiff]
133 Если (!EnumHasAnyFlags(Flags, EInverseEvaluateFlags::Equal) && InResult == InTimeHint)
135   Возвращает false
139 Если (!EnumHasAnyFlags(Flags, EInverseEvaluateFlags::Backwards) && InResult < InTimeHint)
141   Возвращает false
145 Если (!EnumHasAnyFlags(Flags, EInverseEvaluateFlags::Forwards) && InResult > InTimeHint)
147   Возвращает false
150 Объявляет — const int32 SolutionCycle = 0;
153 Если (!EnumHasAnyFlags(Flags, EInverseEvaluateFlags::Cycle) && SolutionCycle != TimeHintCycle)
155   Возвращает false
158 Объявляет — const double ThisDiff = FMath::Abs((InResult - InTimeHint).AsDecimal());
159 Объявляет — const int32 CycleDiff = FMath::Abs(SolutionCycle - TimeHintCycle);
161 Если (Result.IsSet())
163   Если (CycleDiff > ResultCycleDiff.GetValue())
165     Возвращает false
167   Если (ThisDiff > Difference)
169     Возвращает false
173 Записывает в Result значение InResult
174 Записывает в Difference значение ThisDiff
175 Записывает в ResultCycleDiff значение CycleDiff
176 Возвращает true
```

<a id="sym-1467635"></a>

## UE::MovieScene::FPiecewiseCurve::InverseEvaluateBetween

Source/Runtime/MovieScene/Private/Channels/MovieScenePiecewiseCurve.cpp, строка 237 · function

```
bool UE::MovieScene::FPiecewiseCurve::InverseEvaluateBetween(double InValue,FFrameTime StartTime,FFrameTime EndTime,const TFunctionRef<bool (FFrameTime)> & VisitorCallback) const
```

AST · строки 237–275

```
239 Объявляет — using namespace UE::MovieScene::Interpolation;
241 Если (Values.Num() == 0)
244   Возвращает true
247 Объявляет — FFrameTime TmpSolutions[4];
249 Объявляет — FCachedInterpolation Interp = GetInterpolationForTime(StartTime);
250 Цикл с условием — while (Interp.IsValid())
252   Объявляет — const int32 LocalNumSolutions = Interp.InverseEvaluate(InValue, TmpSolutions);
254   Цикл — for (int32 SolutionIndex = 0; SolutionIndex < LocalNumSolutions; ++SolutionIndex)
256     Если (!VisitorCallback(TmpSolutions[SolutionIndex]))
258       Возвращает false
263   Объявляет — FFrameNumber ThisInterpEnd = Interp.GetRange().End;
264   Если (ThisInterpEnd != TNumericLimits<FFrameNumber>::Max() && ThisInterpEnd < EndTime)
266     Записывает в Interp значение GetInterpolationForTime(ThisInterpEnd+1)
268   Иначе
270     Записывает в Interp значение FCachedInterpolation()
274 Возвращает true
```

<a id="sym-1467636"></a>

## UE::MovieScene::FPiecewiseCurveData::HasDefaultValue

Source/Runtime/MovieScene/Private/Channels/MovieScenePiecewiseCurve.cpp, строка 278 · function

```
bool UE::MovieScene::FPiecewiseCurveData::HasDefaultValue() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 278–281

```
280 Возвращает false
```

<a id="sym-1467637"></a>

## UE::MovieScene::FPiecewiseCurveData::GetDefaultValue

Source/Runtime/MovieScene/Private/Channels/MovieScenePiecewiseCurve.cpp, строка 283 · function

```
double UE::MovieScene::FPiecewiseCurveData::GetDefaultValue() const
```

AST · строки 283–286

```
285 Возвращает 0.0
```

<a id="sym-1467638"></a>

## UE::MovieScene::FPiecewiseCurveData::PreExtrapolate

Source/Runtime/MovieScene/Private/Channels/MovieScenePiecewiseCurve.cpp, строка 288 · function

```
double UE::MovieScene::FPiecewiseCurveData::PreExtrapolate(const FFrameTime & Time) const
```

AST · строки 288–291

```
290 Возвращает 0.0
```

<a id="sym-1467639"></a>

## UE::MovieScene::FPiecewiseCurveData::PostExtrapolate

Source/Runtime/MovieScene/Private/Channels/MovieScenePiecewiseCurve.cpp, строка 293 · function

```
double UE::MovieScene::FPiecewiseCurveData::PostExtrapolate(const FFrameTime & Time) const
```

AST · строки 293–296

```
295 Возвращает 0.0
```

<a id="sym-1467640"></a>

## UE::MovieScene::FPiecewiseCurveData::NumPieces

Source/Runtime/MovieScene/Private/Channels/MovieScenePiecewiseCurve.cpp, строка 298 · function

```
int32 UE::MovieScene::FPiecewiseCurveData::NumPieces() const
```

Возвращает результат Channel->Values.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 298–301

```
300 Возвращает Channel->Values.Num()
```

<a id="sym-1467641"></a>

## UE::MovieScene::FPiecewiseCurveData::GetIndexOfPieceByTime

Source/Runtime/MovieScene/Private/Channels/MovieScenePiecewiseCurve.cpp, строка 303 · function

```
int32 UE::MovieScene::FPiecewiseCurveData::GetIndexOfPieceByTime(const FFrameTime & Time) const
```

AST · строки 303–314

```
305 Объявляет — using namespace Interpolation;
307 Объявляет — const int32 Index = Algo::UpperBoundBy(Channel->Values, Time.FrameNumber, [](const Interpolation::FCachedInterpolation& In) { return In.GetRange().Start; })-1;
308 Если (Index >= 0 && Index < Channel->Values.Num() && Channel->Values[Index].GetRange().Contains(Time.FrameNumber))
310   Возвращает Index
313 Возвращает INDEX_NONE
```

<a id="sym-1467642"></a>

## UE::MovieScene::FPiecewiseCurveData::GetIndexOfPieceByTime::__anonf731553c0202

Source/Runtime/MovieScene/Private/Channels/MovieScenePiecewiseCurve.cpp, строка 307 · function

```
UE::MovieScene::FPiecewiseCurveData::GetIndexOfPieceByTime::__anonf731553c0202(const Interpolation::FCachedInterpolation& In)
```

Лямбда AST · строки 307–307

```
307 Захват лямбды — []
307 Возвращает In.GetRange().Start
```

<a id="sym-1467643"></a>

## UE::MovieScene::FPiecewiseCurveData::GetPieceByIndex

Source/Runtime/MovieScene/Private/Channels/MovieScenePiecewiseCurve.cpp, строка 316 · function

```
Interpolation::FCachedInterpolation UE::MovieScene::FPiecewiseCurveData::GetPieceByIndex(int32 Index) const
```

Возвращает результат индексирования Channel->Values значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Channel->Values.

AST · строки 316–319

```
318 Возвращает Channel->Values[Index]
```

<a id="sym-1467644"></a>

## UE::MovieScene::FPiecewiseCurveData::GetPieceByTime

Source/Runtime/MovieScene/Private/Channels/MovieScenePiecewiseCurve.cpp, строка 321 · function

```
Interpolation::FCachedInterpolation UE::MovieScene::FPiecewiseCurveData::GetPieceByTime(const FFrameTime & Time) const
```

AST · строки 321–325

```
323 Объявляет — int32 Index = GetIndexOfPieceByTime(Time);
324 Возвращает Channel->Values.IsValidIndex(Index) ? GetPieceByIndex(Index) : Interpolation::FCachedInterpolation()
```

<a id="sym-1467645"></a>

## UE::MovieScene::FPiecewiseCurveData::GetFiniteStart

Source/Runtime/MovieScene/Private/Channels/MovieScenePiecewiseCurve.cpp, строка 327 · function

```
FFrameNumber UE::MovieScene::FPiecewiseCurveData::GetFiniteStart() const
```

AST · строки 327–330

```
329 Возвращает Channel->Values[0].GetRange().Start
```

<a id="sym-1467646"></a>

## UE::MovieScene::FPiecewiseCurveData::GetFiniteEnd

Source/Runtime/MovieScene/Private/Channels/MovieScenePiecewiseCurve.cpp, строка 332 · function

```
FFrameNumber UE::MovieScene::FPiecewiseCurveData::GetFiniteEnd() const
```

AST · строки 332–335

```
334 Возвращает Channel->Values.Last().GetRange().End
```

<a id="sym-1467647"></a>

## UE::MovieScene::FPiecewiseCurveData::GetPreExtrapolation

Source/Runtime/MovieScene/Private/Channels/MovieScenePiecewiseCurve.cpp, строка 337 · function

```
ERichCurveExtrapolation UE::MovieScene::FPiecewiseCurveData::GetPreExtrapolation() const
```

AST · строки 337–340

```
339 Возвращает RCCE_None
```

<a id="sym-1467648"></a>

## UE::MovieScene::FPiecewiseCurveData::GetPostExtrapolation

Source/Runtime/MovieScene/Private/Channels/MovieScenePiecewiseCurve.cpp, строка 342 · function

```
ERichCurveExtrapolation UE::MovieScene::FPiecewiseCurveData::GetPostExtrapolation() const
```

AST · строки 342–345

```
344 Возвращает RCCE_None
```

<a id="sym-1467649"></a>

## UE::MovieScene::FPiecewiseCurveData::GetStartingValue

Source/Runtime/MovieScene/Private/Channels/MovieScenePiecewiseCurve.cpp, строка 347 · function

```
double UE::MovieScene::FPiecewiseCurveData::GetStartingValue() const
```

AST · строки 347–352

```
349 Объявляет — double Value = 0.0;
350 Вызывает Channel->Values[0].Evaluate(Channel->Values[0].GetRange().Start, Value)
351 Возвращает Value
```

<a id="sym-1467650"></a>

## UE::MovieScene::FPiecewiseCurveData::GetEndingValue

Source/Runtime/MovieScene/Private/Channels/MovieScenePiecewiseCurve.cpp, строка 354 · function

```
double UE::MovieScene::FPiecewiseCurveData::GetEndingValue() const
```

AST · строки 354–359

```
356 Объявляет — double Value = 0.0;
357 Вызывает Channel->Values.Last().Evaluate(Channel->Values.Last().GetRange().End, Value)
358 Возвращает Value
```

<a id="sym-1467651"></a>

## UMovieSceneSectionChannelOverrideRegistry::UMovieSceneSectionChannelOverrideRegistry

Source/Runtime/MovieScene/Private/Channels/MovieSceneSectionChannelOverrideRegistry.cpp, строка 13 · function

```
UMovieSceneSectionChannelOverrideRegistry::UMovieSceneSectionChannelOverrideRegistry()
```

AST · строки 13–15

```
14 Пустое тело функции.
```

<a id="sym-1467652"></a>

## UMovieSceneSectionChannelOverrideRegistry::AddChannel

Source/Runtime/MovieScene/Private/Channels/MovieSceneSectionChannelOverrideRegistry.cpp, строка 17 · function

```
void UMovieSceneSectionChannelOverrideRegistry::AddChannel(FName ChannelName,UMovieSceneChannelOverrideContainer * ChannelContainer)
```

AST · строки 17–21

```
19 Вызывает Modify()
20 Вызывает Overrides.Emplace(ChannelName, ChannelContainer)
```

<a id="sym-1467653"></a>

## UMovieSceneSectionChannelOverrideRegistry::ContainsChannel

Source/Runtime/MovieScene/Private/Channels/MovieSceneSectionChannelOverrideRegistry.cpp, строка 23 · function

```
bool UMovieSceneSectionChannelOverrideRegistry::ContainsChannel(FName ChannelName) const
```

Возвращает результат Overrides.Contains с аргументами ChannelName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает Overrides.Contains(ChannelName)
```

<a id="sym-1467654"></a>

## UMovieSceneSectionChannelOverrideRegistry::NumChannels

Source/Runtime/MovieScene/Private/Channels/MovieSceneSectionChannelOverrideRegistry.cpp, строка 28 · function

```
int32 UMovieSceneSectionChannelOverrideRegistry::NumChannels() const
```

Возвращает результат Overrides.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает Overrides.Num()
```

<a id="sym-1467655"></a>

## UMovieSceneSectionChannelOverrideRegistry::GetChannel

Source/Runtime/MovieScene/Private/Channels/MovieSceneSectionChannelOverrideRegistry.cpp, строка 33 · function

```
UMovieSceneChannelOverrideContainer * UMovieSceneSectionChannelOverrideRegistry::GetChannel(FName ChannelName) const
```

Возвращает результат Overrides.FindRef с аргументами ChannelName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает Overrides.FindRef(ChannelName)
```

<a id="sym-1467656"></a>

## UMovieSceneSectionChannelOverrideRegistry::RemoveChannel

Source/Runtime/MovieScene/Private/Channels/MovieSceneSectionChannelOverrideRegistry.cpp, строка 38 · function

```
void UMovieSceneSectionChannelOverrideRegistry::RemoveChannel(FName ChannelName)
```

AST · строки 38–42

```
40 Вызывает Modify()
41 Вызывает Overrides.Remove(ChannelName)
```

<a id="sym-1467657"></a>

## UMovieSceneSectionChannelOverrideRegistry::ImportEntityImpl

Source/Runtime/MovieScene/Private/Channels/MovieSceneSectionChannelOverrideRegistry.cpp, строка 44 · function

```
void UMovieSceneSectionChannelOverrideRegistry::ImportEntityImpl(const UE::MovieScene::FChannelOverrideEntityImportParams & OverrideParams,const UE::MovieScene::FEntityImportParams & ImportParams,UE::MovieScene::FImportedEntity * OutImportedEntity)
```

AST · строки 44–51

```
46 Объявляет — TObjectPtr<UMovieSceneChannelOverrideContainer>* ContainerPtr = Overrides.Find(OverrideParams.ChannelName);
47 Если (ensure(ContainerPtr))
49   Вызывает (*ContainerPtr)->ImportEntityImpl(OverrideParams, ImportParams, OutImportedEntity)
```

<a id="sym-1467658"></a>

## UMovieSceneSectionChannelOverrideRegistry::PopulateEvaluationFieldImpl

Source/Runtime/MovieScene/Private/Channels/MovieSceneSectionChannelOverrideRegistry.cpp, строка 53 · function

```
void UMovieSceneSectionChannelOverrideRegistry::PopulateEvaluationFieldImpl(const TRange<FFrameNumber> & EffectiveRange,const FMovieSceneEvaluationFieldEntityMetaData & InMetaData,FMovieSceneEntityComponentFieldBuilder * OutFieldBuilder,UMovieSceneSection & OwnerSection)
```

AST · строки 53–107

```
55 Объявляет — using namespace UE::MovieScene;
57 Объявляет — IMovieSceneChannelOverrideProvider* OverrideProvider = Cast<IMovieSceneChannelOverrideProvider>(GetOuter());
58 Если (ensure(OverrideProvider))
62   Объявляет — TSet<FMovieSceneChannel*> ActiveChannels;
63   Объявляет — FMovieSceneChannelProxy& ChannelProxy = OwnerSection.GetChannelProxy();
64   Перебор — for (const FMovieSceneChannelEntry& ChannelEntry : ChannelProxy.GetAllEntries())
67     Объявляет — TArrayView<FMovieSceneChannel* const> Channels = ChannelEntry.GetChannels();
68     Объявляет — const int32 NumChannels = Channels.Num();
70     Ветка препроцессора — #if WITH_EDITOR
71       Объявляет — TArrayView<const FMovieSceneChannelMetaData> ChannelMetaDatas = ChannelEntry.GetMetaData();
72       Вызывает checkf(Channels.Num() == ChannelMetaDatas.Num(), TEXT("Expected matching arrays between channels and channel metadatas!"))
75     Цикл — for (int32 ChannelIndex = 0; ChannelIndex < NumChannels; ++ChannelIndex)
77       Ветка препроцессора — #if WITH_EDITOR
78         Объявляет — const FMovieSceneChannelMetaData& ChannelMetaData = ChannelMetaDatas[ChannelIndex];
79         Объявляет — const bool bIsChannelEnabled = ChannelMetaData.bEnabled;
80         Ветка препроцессора — #else
84           Объявляет — const bool bIsChannelEnabled = true;
87       Если (bIsChannelEnabled)
89         Вызывает ActiveChannels.Add(Channels[ChannelIndex])
94   Объявляет — FChannelOverrideProviderTraitsHandle ChannelOverrideTraits = OverrideProvider->GetChannelOverrideProviderTraits();
95   Вызывает check(ChannelOverrideTraits.IsValid())
96   Перебор — for (const TPair<FName, TObjectPtr<UMovieSceneChannelOverrideContainer>>& Override : Overrides)
98     Если (ActiveChannels.Contains(Override.Value->GetChannel()))
100       Объявляет — const int32 EntityID = ChannelOverrideTraits->GetChannelOverrideEntityID(Override.Key);
101       Объявляет — const int32 EntityIndex = OutFieldBuilder->FindOrAddEntity(&OwnerSection, EntityID);
102       Объявляет — const int32 MetaDataIndex = OutFieldBuilder->AddMetaData(InMetaData);
103       Вызывает OutFieldBuilder->AddPersistentEntity(EffectiveRange, EntityIndex, MetaDataIndex)
```

<a id="sym-1467659"></a>

## UMovieSceneSectionChannelOverrideRegistry::OnPostPaste

Source/Runtime/MovieScene/Private/Channels/MovieSceneSectionChannelOverrideRegistry.cpp, строка 111 · function

```
void UMovieSceneSectionChannelOverrideRegistry::OnPostPaste()
```

AST · строки 111–122

```
113 Вызывает ClearFlags(RF_Transient)
115 Перебор — for (TPair<FName, TObjectPtr<UMovieSceneChannelOverrideContainer>> Pair : Overrides)
117   Если (ensure(Pair.Value))
119     Вызывает Pair.Value->ClearFlags(RF_Transient)
```

<a id="sym-1467660"></a>

## UMovieSceneSectionChannelOverrideRegistry::PostEditUndo

Source/Runtime/MovieScene/Private/Channels/MovieSceneSectionChannelOverrideRegistry.cpp, строка 124 · function

```
void UMovieSceneSectionChannelOverrideRegistry::PostEditUndo()
```

AST · строки 124–135

```
126 Вызывает Super::PostEditUndo()
128 Если (UMovieSceneSection* Section = GetTypedOuter<UMovieSceneSection>())
130   Если (IMovieSceneChannelOverrideProvider* OverrideProvider = Cast<IMovieSceneChannelOverrideProvider>(Section))
132     Вызывает OverrideProvider->OnChannelOverridesChanged()
```

<a id="sym-1467661"></a>

## Dilate

Source/Runtime/MovieScene/Private/Channels/MovieSceneTimeWarpChannel.cpp, строка 7 · function

```
void Dilate(FMovieSceneTimeWarpChannel * InChannel,FFrameNumber Origin,double DilationFactor)
```

AST · строки 7–20

```
9 Если (InChannel->Domain == UE::MovieScene::ETimeWarpChannelDomain::PlayRate)
12   Перебор — for (FMovieSceneDoubleValue& Value : InChannel->GetData().GetValues())
14     Обновляет Value.Value операцией /= с DilationFactor
19 Вызывает Dilate(static_cast<FMovieSceneDoubleChannel*>(InChannel), Origin, DilationFactor)
```

<a id="sym-1467662"></a>

## FMovieSceneTrackCompilerArgs::FMovieSceneTrackCompilerArgs

Source/Runtime/MovieScene/Private/Compilation/IMovieSceneTrackTemplateProducer.cpp, строка 13 · function

```
FMovieSceneTrackCompilerArgs::FMovieSceneTrackCompilerArgs(UMovieSceneTrack * InTrack,IMovieSceneTemplateGenerator * InGenerator)
```

AST · строки 13–27

```
14 Инициализирует — : Track(InTrack) , Generator(InGenerator)
17 Вызывает check(Track)
19 Если (UMovieSceneSequence* OuterSequence = Track->GetTypedOuter<UMovieSceneSequence>())
21   Записывает в DefaultCompletionMode значение OuterSequence->DefaultCompletionMode
23 Иначе
25   Записывает в DefaultCompletionMode значение EMovieSceneCompletionMode::RestoreState
```

<a id="sym-1467663"></a>

## IMovieSceneTrackTemplateProducer::GenerateTrackTemplate

Source/Runtime/MovieScene/Private/Compilation/IMovieSceneTrackTemplateProducer.cpp, строка 29 · function

```
FMovieSceneEvaluationTrack IMovieSceneTrackTemplateProducer::GenerateTrackTemplate(UMovieSceneTrack * SourceTrack) const
```

AST · строки 29–48

```
31 Объявляет — FMovieSceneEvaluationTrack TrackTemplate = FMovieSceneEvaluationTrack(FGuid());
34 Объявляет — struct FTemplateGeneratorStub : IMovieSceneTemplateGenerator { virtual void AddOwnedTrack(FMovieSceneEvaluationTrack&& InTrackTemplate, const UMovieSceneTrack& SourceTrack) override {} } Generator;
39 Вызывает TrackTemplate.SetSourceTrack(SourceTrack)
41 Объявляет — FMovieSceneTrackCompilerArgs Args(SourceTrack, &Generator);
42 Если (CustomCompile(TrackTemplate, Args) == EMovieSceneCompileResult::Unimplemented)
44   Вызывает Compile(TrackTemplate, Args)
47 Возвращает TrackTemplate
```

<a id="sym-1467664"></a>

## IMovieSceneTrackTemplateProducer::GenerateTrackTemplate::FTemplateGeneratorStub::AddOwnedTrack

Source/Runtime/MovieScene/Private/Compilation/IMovieSceneTrackTemplateProducer.cpp, строка 36 · function

```
void IMovieSceneTrackTemplateProducer::GenerateTrackTemplate::FTemplateGeneratorStub::AddOwnedTrack(FMovieSceneEvaluationTrack && InTrackTemplate,const UMovieSceneTrack & SourceTrack)
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-1467665"></a>

## IMovieSceneTrackTemplateProducer::GenerateTemplate

Source/Runtime/MovieScene/Private/Compilation/IMovieSceneTrackTemplateProducer.cpp, строка 51 · function

```
void IMovieSceneTrackTemplateProducer::GenerateTemplate(const FMovieSceneTrackCompilerArgs & Args) const
```

AST · строки 51–70

```
53 Объявляет — FMovieSceneEvaluationTrack NewTrackTemplate(Args.ObjectBindingId);
55 Вызывает NewTrackTemplate.SetPreAndPostrollConditions(Args.Track->EvalOptions.bEvaluateInPreroll, Args.Track->EvalOptions.bEvaluateInPostroll)
57 Объявляет — EMovieSceneCompileResult Result = CustomCompile(NewTrackTemplate, Args);
58 Если (Result == EMovieSceneCompileResult::Unimplemented)
60   Записывает в Result значение Compile(NewTrackTemplate, Args)
63 Если (Result == EMovieSceneCompileResult::Success)
65   Вызывает NewTrackTemplate.SetSourceTrack(Args.Track)
66   Вызывает PostCompile(NewTrackTemplate, Args)
68   Вызывает Args.Generator->AddOwnedTrack(MoveTemp(NewTrackTemplate), *Args.Track)
```

<a id="sym-1467666"></a>

## IMovieSceneTrackTemplateProducer::Compile

Source/Runtime/MovieScene/Private/Compilation/IMovieSceneTrackTemplateProducer.cpp, строка 73 · function

```
EMovieSceneCompileResult IMovieSceneTrackTemplateProducer::Compile(FMovieSceneEvaluationTrack & OutTrack,const FMovieSceneTrackCompilerArgs & Args) const
```

AST · строки 73–94

```
75 Перебор — for (const UMovieSceneSection* Section : Args.Track->GetAllSections())
77   Объявляет — const TRange<FFrameNumber> SectionRange = Section->GetTrueRange();
78   Если (!Section->IsActive() || SectionRange.IsEmpty())
80     Переходит к следующей итерации — continue;
83   Объявляет — FMovieSceneEvalTemplatePtr NewTemplate = CreateTemplateForSection(*Section);
84   Если (NewTemplate.IsValid())
86     Вызывает NewTemplate->SetCompletionMode(Section->GetCompletionMode() == EMovieSceneCompletionMode::ProjectDefault ? Args.DefaultCompletionMode : Section->GetCompletionMode())
87     Вызывает NewTemplate->SetSourceSection(Section)
89     Вызывает OutTrack.AddChildTemplate(MoveTemp(NewTemplate))
93 Возвращает EMovieSceneCompileResult::Success
```

<a id="sym-1467667"></a>

## GetMovieSceneModule

Source/Runtime/MovieScene/Private/Compilation/MovieSceneCompiledDataManager.cpp, строка 54 · function

```
IMovieSceneModule & GetMovieSceneModule()
```

Границы Ctags · строки 54–67

```
56 Объявляет — static TWeakPtr<IMovieSceneModule> WeakMovieSceneModule;
58 Объявляет — TSharedPtr<IMovieSceneModule> Shared = WeakMovieSceneModule.Pin();
59 Если (!Shared.IsValid())
61   Записывает в WeakMovieSceneModule значение IMovieSceneModule::Get().GetWeakPtr()
62   Записывает в Shared значение WeakMovieSceneModule.Pin()
64 Вызывает check(Shared.IsValid())
66 Возвращает *Shared
```

<a id="sym-1467668"></a>

## FMovieSceneCompileDataManagerGenerator::FMovieSceneCompileDataManagerGenerator

Source/Runtime/MovieScene/Private/Compilation/MovieSceneCompiledDataManager.cpp, строка 72 · function

```
FMovieSceneCompileDataManagerGenerator::FMovieSceneCompileDataManagerGenerator(UMovieSceneCompiledDataManager * InCompiledDataManager)
```

AST · строки 72–77

```
74 Записывает в CompiledDataManager значение InCompiledDataManager
75 Записывает в Entry значение nullptr
76 Записывает в Template значение nullptr
```

<a id="sym-1467669"></a>

## FMovieSceneCompileDataManagerGenerator::Reset

Source/Runtime/MovieScene/Private/Compilation/MovieSceneCompiledDataManager.cpp, строка 79 · function

```
void FMovieSceneCompileDataManagerGenerator::Reset(FMovieSceneCompiledDataEntry * InEntry)
```

AST · строки 79–85

```
81 Вызывает check(InEntry)
83 Записывает в Entry значение InEntry
84 Записывает в Template значение CompiledDataManager->TrackTemplates.Find(Entry->DataID.Value)
```

<a id="sym-1467670"></a>

## FMovieSceneCompileDataManagerGenerator::AddOwnedTrack

Source/Runtime/MovieScene/Private/Compilation/MovieSceneCompiledDataManager.cpp, строка 87 · function

```
void FMovieSceneCompileDataManagerGenerator::AddOwnedTrack(FMovieSceneEvaluationTrack && InTrackTemplate,const UMovieSceneTrack & SourceTrack)
```

AST · строки 87–97

```
89 Вызывает check(Entry)
91 Если (!Template)
93   Записывает в Template значение &CompiledDataManager->TrackTemplates.FindOrAdd(Entry->DataID.Value)
96 Вызывает Template->AddTrack(SourceTrack.GetSignature(), MoveTemp(InTrackTemplate))
```

<a id="sym-1467671"></a>

## FGatherParameters::FGatherParameters

Source/Runtime/MovieScene/Private/Compilation/MovieSceneCompiledDataManager.cpp, строка 146 · function

```
FGatherParameters::FGatherParameters()
```

AST · строки 146–153

```
147 Инициализирует — : SequenceID(MovieSceneSequenceID::Root) , RootClampRange(TRange<FFrameNumber>::All()) , LocalClampRange(RootClampRange) , Flags(ESectionEvaluationFlags::None) , HierarchicalBias(0) , AccumulatedFlags(EMovieSceneSubSectionFlags::None)
153 Пустое тело функции.
```

<a id="sym-1467672"></a>

## FGatherParameters::CreateForSubData

Source/Runtime/MovieScene/Private/Compilation/MovieSceneCompiledDataManager.cpp, строка 155 · function

```
FGatherParameters FGatherParameters::CreateForSubData(const FMovieSceneSubSequenceData & SubData,FMovieSceneSequenceID InSubSequenceID) const
```

AST · строки 155–181

```
157 Объявляет — using namespace UE::MovieScene;
159 Объявляет — FGatherParameters SubParams;
161 Записывает в SubParams.SequenceID значение InSubSequenceID
162 Записывает в SubParams.RootClampRange значение this->RootClampRange
163 Записывает в SubParams.LocalClampRange значение UE::MovieScene::ConvertToDiscreteRange(SubData.RootToSequenceTransform.ComputeTraversedHull(this->RootClampRange))
164 Записывает в SubParams.Flags значение this->Flags
165 Записывает в SubParams.RootToSequenceTransform значение SubData.RootToSequenceTransform
166 Ветка препроцессора — #if WITH_EDITORONLY_DATA
167   Записывает в SubParams.RootToUnwarpedLocalTransform значение SubData.RootToUnwarpedLocalTransform
168   Записывает в SubParams.StartTimeBreadcrumbs значение SubData.StartTimeBreadcrumbs
169   Записывает в SubParams.EndTimeBreadcrumbs значение SubData.EndTimeBreadcrumbs
170   Ветка препроцессора — #else
171     Записывает в SubParams.StartTimeBreadcrumbs значение this->StartTimeBreadcrumbs
172     Записывает в SubParams.EndTimeBreadcrumbs значение this->EndTimeBreadcrumbs
173     Вызывает SubParams.RootToSequenceTransform.TransformTime(DiscreteInclusiveLower(SubData.ParentPlayRange.Value), FTransformTimeParams().AppendBreadcrumbs(SubParams.StartTimeBreadcrumbs))
174     Вызывает SubParams.RootToSequenceTransform.TransformTime(DiscreteExclusiveUpper(SubData.ParentPlayRange.Value), FTransformTimeParams().AppendBreadcrumbs(SubParams.EndTimeBreadcrumbs))
176 Записывает в SubParams.HierarchicalBias значение SubData.HierarchicalBias
177 Записывает в SubParams.AccumulatedFlags значение SubData.AccumulatedFlags
178 Записывает в SubParams.NetworkMask значение this->NetworkMask
180 Возвращает SubParams
```

<a id="sym-1467673"></a>

## FGatherParameters::SetClampRange

Source/Runtime/MovieScene/Private/Compilation/MovieSceneCompiledDataManager.cpp, строка 183 · function

```
void FGatherParameters::SetClampRange(TRange<FFrameNumber> InNewRootClampRange)
```

AST · строки 183–187

```
185 Записывает в RootClampRange значение InNewRootClampRange
186 Записывает в LocalClampRange значение UE::MovieScene::ConvertToDiscreteRange(RootToSequenceTransform.ComputeTraversedHull(InNewRootClampRange))
```

<a id="sym-1467674"></a>

## FGatherParameters::ClampRoot

Source/Runtime/MovieScene/Private/Compilation/MovieSceneCompiledDataManager.cpp, строка 190 · function

```
TRange<FFrameNumber> FGatherParameters::ClampRoot(const TRange<FFrameNumber> & InRootRange) const
```

AST · строки 190–193

```
192 Возвращает TRange<FFrameNumber>::Intersection(RootClampRange, InRootRange)
```

<a id="sym-1467675"></a>

## FGatherParameters::TransformLocalRange

Source/Runtime/MovieScene/Private/Compilation/MovieSceneCompiledDataManager.cpp, строка 195 · function

```
void FGatherParameters::TransformLocalRange(const TRange<FFrameNumber> & InLocalRange,TFunctionRef<bool (TRange<FFrameTime>)> InVisitor) const
```

AST · строки 195–308

```
197 Объявляет — using namespace UE::MovieScene;
199 Объявляет — TRange<FFrameTime> Range = ConvertToFrameTimeRange(InLocalRange);
201 Объявляет — FMovieSceneInverseSequenceTransform SequenceToRootTransform = RootToSequenceTransform.Inverse();
204 Если (SequenceToRootTransform.IsLinear())
206   Объявляет — FMovieSceneTimeTransform LinearTransform = SequenceToRootTransform.AsLinear();
208   Если (!Range.GetLowerBound().IsOpen())
210     Вызывает Range.SetLowerBoundValue(Range.GetLowerBoundValue() * LinearTransform)
212   Если (!Range.GetUpperBound().IsOpen())
214     Вызывает Range.SetUpperBoundValue(Range.GetUpperBoundValue() * LinearTransform)
218   Если (Range.GetLowerBound().IsClosed() && Range.GetUpperBound().IsClosed() && Range.GetLowerBoundValue() > Range.GetUpperBoundValue())
221     Объявляет — const auto OldLower = Range.GetLowerBound();
222     Объявляет — const auto OldUpper = Range.GetUpperBound();
223     Вызывает Range.SetLowerBound(OldUpper)
224     Вызывает Range.SetUpperBound(OldLower)
227   Вызывает InVisitor(Range)
228   Завершает вызов без значения
235 Если (Range.GetLowerBound().IsOpen() || Range.GetUpperBound().IsOpen())
237   Записывает в Range значение TRange<FFrameTime>::Intersection(Range, RootToSequenceTransform.ComputeTraversedHull(ConvertToFrameTimeRange(RootClampRange)))
241 Если (Range.GetLowerBound().IsOpen() && !RootClampRange.GetLowerBound().IsOpen())
243   Объявляет — TRangeBound<FFrameNumber> LowerBound = RootClampRange.GetLowerBound();
244   Объявляет — FFrameTime NewTime = RootToSequenceTransform.TransformTime(LowerBound.GetValue());
245   Если (LowerBound.IsInclusive())
247     Вызывает Range.SetLowerBound(TRangeBound<FFrameTime>::Inclusive(NewTime))
249   Иначе
251     Вызывает Range.SetLowerBound(TRangeBound<FFrameTime>::Exclusive(NewTime))
254 Если (Range.GetUpperBound().IsOpen() && !RootClampRange.GetUpperBound().IsOpen())
256   Объявляет — TRangeBound<FFrameNumber> UpperBound = RootClampRange.GetUpperBound();
257   Объявляет — FFrameTime NewTime = RootToSequenceTransform.TransformTime(UpperBound.GetValue());
258   Если (UpperBound.IsInclusive())
260     Вызывает Range.SetUpperBound(TRangeBound<FFrameTime>::Inclusive(NewTime))
262   Иначе
264     Вызывает Range.SetUpperBound(TRangeBound<FFrameTime>::Exclusive(NewTime))
269 Если (Range.GetLowerBound().IsClosed() && Range.GetUpperBound().IsClosed() && Range.GetLowerBoundValue() > Range.GetUpperBoundValue())
272   Объявляет — const auto OldLower = Range.GetLowerBound();
273   Объявляет — const auto OldUpper = Range.GetUpperBound();
274   Вызывает Range.SetLowerBound(OldUpper)
275   Вызывает Range.SetUpperBound(OldLower)
278 Если (Range.GetLowerBound().IsOpen() && Range.GetUpperBound().IsOpen())
281   Вызывает InVisitor(Range)
283 Иначе
283   Если (!Range.GetLowerBound().IsOpen() && !Range.GetUpperBound().IsOpen())
286     Вызывает SequenceToRootTransform.TransformFiniteRangeWithinRange(Range, InVisitor, StartTimeBreadcrumbs, EndTimeBreadcrumbs)
288   Иначе
288     Если (Range.GetLowerBound().IsOpen())
291       Объявляет — TOptional<FFrameTime> Time = SequenceToRootTransform.TryTransformTime(Range.GetUpperBoundValue(), EndTimeBreadcrumbs);
292       Если (Time)
294         Вызывает Range.SetUpperBoundValue(Time->FloorToFrame())
295         Вызывает InVisitor(Range)
298     Иначе
298       Если (Range.GetUpperBound().IsOpen())
301         Объявляет — TOptional<FFrameTime> Time = SequenceToRootTransform.TryTransformTime(Range.GetLowerBoundValue(), StartTimeBreadcrumbs);
302         Если (Time)
304           Вызывает Range.SetLowerBoundValue(Time->FloorToFrame())
305           Вызывает InVisitor(Range)
```

<a id="sym-1467676"></a>

## FTrackGatherParameters::FTrackGatherParameters

Source/Runtime/MovieScene/Private/Compilation/MovieSceneCompiledDataManager.cpp, строка 342 · function

```
FTrackGatherParameters::FTrackGatherParameters(UMovieSceneCompiledDataManager * InCompiledDataManager)
```

AST · строки 342–344

```
343 Инициализирует — : TemplateGenerator(InCompiledDataManager)
344 Пустое тело функции.
```

<a id="sym-1467677"></a>

## FTrackGatherParameters::CreateForSubData

Source/Runtime/MovieScene/Private/Compilation/MovieSceneCompiledDataManager.cpp, строка 346 · function

```
FTrackGatherParameters FTrackGatherParameters::CreateForSubData(const FMovieSceneSubSequenceData & SubData,FMovieSceneSequenceID InSubSequenceID) const
```

AST · строки 346–352

```
348 Объявляет — FTrackGatherParameters SubParams;
349 Записывает в static_cast<FGatherParameters&>(SubParams) значение FGatherParameters::CreateForSubData(SubData, InSubSequenceID)
350 Записывает в SubParams.TemplateGenerator значение this->TemplateGenerator
351 Возвращает SubParams
```

<a id="sym-1467678"></a>

## FTrackGatherParameters::FTrackGatherParameters

Source/Runtime/MovieScene/Private/Compilation/MovieSceneCompiledDataManager.cpp, строка 359 · function

```
FTrackGatherParameters::FTrackGatherParameters()
```

AST · строки 359–361

```
360 Инициализирует — : TemplateGenerator(nullptr)
361 Пустое тело функции.
```

<a id="sym-1467679"></a>

## SortPredicate

Source/Runtime/MovieScene/Private/Compilation/MovieSceneCompiledDataManager.cpp, строка 365 · function

```
bool SortPredicate(const FCompileOnTheFlyData & A,const FCompileOnTheFlyData & B)
```

AST · строки 365–383

```
367 Если (A.GroupEvaluationPriority != B.GroupEvaluationPriority)
369   Возвращает A.GroupEvaluationPriority > B.GroupEvaluationPriority
371 Иначе
371   Если (A.HierarchicalBias != B.HierarchicalBias)
373     Возвращает A.HierarchicalBias < B.HierarchicalBias
375   Иначе
375     Если (A.EvaluationPriority != B.EvaluationPriority)
377       Возвращает A.EvaluationPriority > B.EvaluationPriority
379     Иначе
381       Возвращает A.ChildPriority > B.ChildPriority
```

<a id="sym-1467680"></a>

## AddPtrsToGroup

Source/Runtime/MovieScene/Private/Compilation/MovieSceneCompiledDataManager.cpp, строка 385 · function

```
void AddPtrsToGroup(FMovieSceneEvaluationGroup * OutGroup,TArray<FMovieSceneFieldEntry_EvaluationTrack> & InitTrackLUT,TArray<FMovieSceneFieldEntry_ChildTemplate> & InitSectionLUT,TArray<FMovieSceneFieldEntry_EvaluationTrack> & EvalTrackLUT,TArray<FMovieSceneFieldEntry_ChildTemplate> & EvalSectionLUT)
```

AST · строки 385–413

```
393 Если (!InitTrackLUT.Num() && !EvalTrackLUT.Num())
395   Завершает вызов без значения
398 Объявляет — FMovieSceneEvaluationGroupLUTIndex Index;
399 Записывает в Index.NumInitPtrs значение InitTrackLUT.Num()
400 Записывает в Index.NumEvalPtrs значение EvalTrackLUT.Num()
402 Вызывает OutGroup->LUTIndices.Add(Index)
403 Вызывает OutGroup->TrackLUT.Append(InitTrackLUT)
404 Вызывает OutGroup->TrackLUT.Append(EvalTrackLUT)
406 Вызывает OutGroup->SectionLUT.Append(InitSectionLUT)
407 Вызывает OutGroup->SectionLUT.Append(EvalSectionLUT)
409 Вызывает InitTrackLUT.Reset()
410 Вызывает InitSectionLUT.Reset()
411 Вызывает EvalTrackLUT.Reset()
412 Вызывает EvalSectionLUT.Reset()
```

<a id="sym-1467681"></a>

## FMovieSceneCompiledDataEntry::FMovieSceneCompiledDataEntry

Source/Runtime/MovieScene/Private/Compilation/MovieSceneCompiledDataManager.cpp, строка 415 · function

```
FMovieSceneCompiledDataEntry::FMovieSceneCompiledDataEntry()
```

AST · строки 415–418

```
416 Инициализирует — : AccumulatedFlags(EMovieSceneSequenceFlags::None) , AccumulatedMask(EMovieSceneSequenceCompilerMask::None)
418 Пустое тело функции.
```

<a id="sym-1467682"></a>

## FMovieSceneCompiledDataEntry::GetSequence

Source/Runtime/MovieScene/Private/Compilation/MovieSceneCompiledDataManager.cpp, строка 420 · function

```
UMovieSceneSequence * FMovieSceneCompiledDataEntry::GetSequence() const
```

AST · строки 420–423

```
422 Возвращает CastChecked<UMovieSceneSequence>(SequenceKey.ResolveObjectPtr(), ECastCheckedType::NullAllowed)
```

<a id="sym-1467683"></a>

## UMovieSceneCompiledData::UMovieSceneCompiledData

Source/Runtime/MovieScene/Private/Compilation/MovieSceneCompiledDataManager.cpp, строка 425 · function

```
UMovieSceneCompiledData::UMovieSceneCompiledData()
```

AST · строки 425–430

```
427 Записывает в AccumulatedMask значение EMovieSceneSequenceCompilerMask::None
428 Записывает в AllocatedMask значение EMovieSceneSequenceCompilerMask::None
429 Записывает в AccumulatedFlags значение EMovieSceneSequenceFlags::None
```

<a id="sym-1467684"></a>

## UMovieSceneCompiledData::Reset

Source/Runtime/MovieScene/Private/Compilation/MovieSceneCompiledDataManager.cpp, строка 432 · function

```
void UMovieSceneCompiledData::Reset()
```

AST · строки 432–444

```
434 Записывает в EvaluationTemplate значение FMovieSceneEvaluationTemplate()
435 Записывает в Hierarchy значение FMovieSceneSequenceHierarchy()
436 Записывает в EntityComponentField значение FMovieSceneEntityComponentField()
437 Записывает в TrackTemplateField значение FMovieSceneEvaluationField()
438 Вызывает DeterminismFences.Reset()
439 Вызывает CompiledSignature.Invalidate()
440 Вызывает CompilerVersion.Invalidate()
441 Записывает в AccumulatedMask значение EMovieSceneSequenceCompilerMask::None
442 Записывает в AllocatedMask значение EMovieSceneSequenceCompilerMask::None
443 Записывает в AccumulatedFlags значение EMovieSceneSequenceFlags::None
```

<a id="sym-1467685"></a>

## UMovieSceneCompiledData::AppendToClassSchema

Source/Runtime/MovieScene/Private/Compilation/MovieSceneCompiledDataManager.cpp, строка 447 · function

```
void UMovieSceneCompiledData::AppendToClassSchema(FAppendToClassSchemaContext & Context)
```

AST · строки 447–460

```
449 Вызывает Super::AppendToClassSchema(Context)
455 Объявляет — FGuid ParsedCompilerVersion;
456 Если (FGuid::Parse(GMovieSceneCompilerVersion, ParsedCompilerVersion))
458   Вызывает Context.Update(&ParsedCompilerVersion, sizeof(ParsedCompilerVersion))
```

<a id="sym-1467686"></a>

## UMovieSceneCompiledDataManager::UMovieSceneCompiledDataManager

Source/Runtime/MovieScene/Private/Compilation/MovieSceneCompiledDataManager.cpp, строка 463 · function

```
UMovieSceneCompiledDataManager::UMovieSceneCompiledDataManager()
```

AST · строки 463–519

```
465 Объявляет — const bool bParsed = FGuid::Parse(GMovieSceneCompilerVersion, CompilerVersion);
466 Вызывает ensureMsgf(bParsed, TEXT("Invalid compiler version specified - this will break any persistent compiled data"))
468 Вызывает IConsoleManager::Get().RegisterConsoleVariableSink_Handle(FConsoleCommandDelegate::CreateUObject(this, &UMovieSceneCompiledDataManager::ConsoleVariableSink))
470 Записывает в ReallocationVersion значение 0
471 Записывает в NetworkMask значение EMovieSceneServerClientMask::All
473 Объявляет — auto OnPackageReloaded = [this](const EPackageReloadPhase InPackageReloadPhase, FPackageReloadedEvent* InPackageReloadedEvent) { if (InPackageReloadPhase != EPackageReloadPhase::OnPackageFixup) { return; } for (const TPair<UObject*, UObject*>& Pair : InPackageReloadedEvent->GetRepointedObjects()) { UMovieSceneSequence* OldSequence = Cast<UMovieSceneSequence>(Pair.Key); UMovieSceneSequence* NewSequence = Cast<UMovieSceneSequence>(Pair.Value); if (OldSequence && NewSequence) { FMovieSceneCompiledDataID DataID = this->SequenceToDataIDs.FindRef(OldSequence); if (DataID.IsValid()) { // Repoint the data ID for the old sequence to the new sequence { FMovieSceneCompiledDataEntry& Entry = CompiledDataEntries[DataID.Value]; this->SequenceToDataIDs.Remove(Entry.SequenceKey); // Entry is a ref here, so care is taken to ensure we do not allocate CompiledDataEntries while the ref is around Entry = FMovieSceneCompiledDataEntry(); Entry.SequenceKey = NewSequence; Entry.DataID = DataID; this->SequenceToDataIDs.Add(Entry.SequenceKey, DataID); } // Destroy all the old compiled data as it is no longer valid this->Hierarchies.Remove(DataID.Value); this->TrackTemplates.Remove(DataID.Value); this->TrackTemplateFields.Remove(DataID.Value); this->EntityComponentFields.Remove(DataID.Value); ++this->ReallocationVersion; } } } };
514 Если (!HasAnyFlags(RF_ClassDefaultObject))
516   Вызывает FCoreUObjectDelegates::OnPackageReloaded.AddWeakLambda(this, OnPackageReloaded)
517   Вызывает ActiveManagers.Add(this)
```

<a id="sym-1467687"></a>

## UMovieSceneCompiledDataManager::UMovieSceneCompiledDataManager::__anon2cda684e0102

Source/Runtime/MovieScene/Private/Compilation/MovieSceneCompiledDataManager.cpp, строка 474 · function

```
UMovieSceneCompiledDataManager::UMovieSceneCompiledDataManager::__anon2cda684e0102(const EPackageReloadPhase InPackageReloadPhase, FPackageReloadedEvent* InPackageReloadedEvent)
```

Лямбда AST · строки 474–512

```
473 Захват лямбды — [this]
475 Если (InPackageReloadPhase != EPackageReloadPhase::OnPackageFixup)
477   Завершает вызов без значения
480 Перебор — for (const TPair<UObject*, UObject*>& Pair : InPackageReloadedEvent->GetRepointedObjects())
482   Объявляет — UMovieSceneSequence* OldSequence = Cast<UMovieSceneSequence>(Pair.Key);
483   Объявляет — UMovieSceneSequence* NewSequence = Cast<UMovieSceneSequence>(Pair.Value);
484   Если (OldSequence && NewSequence)
486     Объявляет — FMovieSceneCompiledDataID DataID = this->SequenceToDataIDs.FindRef(OldSequence);
487     Если (DataID.IsValid())
491       Объявляет — FMovieSceneCompiledDataEntry& Entry = CompiledDataEntries[DataID.Value];
492       Вызывает this->SequenceToDataIDs.Remove(Entry.SequenceKey)
495       Записывает в Entry значение FMovieSceneCompiledDataEntry()
496       Записывает в Entry.SequenceKey значение NewSequence
497       Записывает в Entry.DataID значение DataID
499       Вызывает this->SequenceToDataIDs.Add(Entry.SequenceKey, DataID)
503       Вызывает this->Hierarchies.Remove(DataID.Value)
504       Вызывает this->TrackTemplates.Remove(DataID.Value)
505       Вызывает this->TrackTemplateFields.Remove(DataID.Value)
506       Вызывает this->EntityComponentFields.Remove(DataID.Value)
508       Операция — ++this->ReallocationVersion
```

<a id="sym-1467688"></a>

## UMovieSceneCompiledDataManager::BeginDestroy

Source/Runtime/MovieScene/Private/Compilation/MovieSceneCompiledDataManager.cpp, строка 521 · function

```
void UMovieSceneCompiledDataManager::BeginDestroy()
```

AST · строки 521–525

```
523 Вызывает ActiveManagers.Remove(this)
524 Вызывает Super::BeginDestroy()
```

<a id="sym-1467689"></a>

## UMovieSceneCompiledDataManager::ReportSequenceDestroyed

Source/Runtime/MovieScene/Private/Compilation/MovieSceneCompiledDataManager.cpp, строка 527 · function

```
void UMovieSceneCompiledDataManager::ReportSequenceDestroyed(UMovieSceneSequence * InSequence)
```

AST · строки 527–536

```
529 Если (!GExitPurge)
531   Перебор — for (UMovieSceneCompiledDataManager* Manager : ActiveManagers)
533     Вызывает Manager->Reset(InSequence)
```

<a id="sym-1467690"></a>

## UMovieSceneCompiledDataManager::DestroyAllData

Source/Runtime/MovieScene/Private/Compilation/MovieSceneCompiledDataManager.cpp, строка 538 · function

```
void UMovieSceneCompiledDataManager::DestroyAllData()
```

AST · строки 538–556

```
541 Цикл — for (int32 Index = 0; Index < CompiledDataEntries.GetMaxIndex(); ++Index)
543   Если (CompiledDataEntries.IsAllocated(Index))
545     Объявляет — FMovieSceneCompiledDataEntry& Entry = CompiledDataEntries[Index];
546     Записывает в Entry.CompiledSignature значение FGuid()
547     Записывает в Entry.AccumulatedFlags значение EMovieSceneSequenceFlags::None
548     Записывает в Entry.AccumulatedMask значение EMovieSceneSequenceCompilerMask::None
552 Вызывает Hierarchies.Empty()
553 Вызывает TrackTemplates.Empty()
554 Вызывает TrackTemplateFields.Empty()
555 Вызывает EntityComponentFields.Empty()
```

<a id="sym-1467691"></a>

## UMovieSceneCompiledDataManager::ConsoleVariableSink

Source/Runtime/MovieScene/Private/Compilation/MovieSceneCompiledDataManager.cpp, строка 558 · function

```
void UMovieSceneCompiledDataManager::ConsoleVariableSink()
```

AST · строки 558–568

```
560 Объявляет — FGuid NewCompilerVersion;
561 Объявляет — const bool bParsed = FGuid::Parse(GMovieSceneCompilerVersion, NewCompilerVersion);
562 Вызывает ensureMsgf(bParsed, TEXT("Invalid compiler version specific - this will break any persistent compiled data"))
564 Если (CompilerVersion != NewCompilerVersion)
566   Вызывает DestroyAllData()
```

<a id="sym-1467692"></a>

## UMovieSceneCompiledDataManager::CopyCompiledData

Source/Runtime/MovieScene/Private/Compilation/MovieSceneCompiledDataManager.cpp, строка 570 · function

```
void UMovieSceneCompiledDataManager::CopyCompiledData(UMovieSceneSequence * Sequence)
```

AST · строки 570–609

```
572 Объявляет — UMovieSceneCompiledData* CompiledData = Sequence->GetOrCreateCompiledData();
573 Вызывает CompiledData->Reset()
575 Объявляет — FMovieSceneCompiledDataID DataID = GetDataID(Sequence);
576 Вызывает Compile(DataID, Sequence)
578 Если (const FMovieSceneSequenceHierarchy* Hierarchy = FindHierarchy(DataID))
580   Записывает в CompiledData->Hierarchy значение *Hierarchy
581   Обновляет CompiledData->AllocatedMask операцией |= с EMovieSceneSequenceCompilerMask::Hierarchy
583 Если (const FMovieSceneEvaluationTemplate* TrackTemplate = FindTrackTemplate(DataID))
585   Записывает в CompiledData->EvaluationTemplate значение *TrackTemplate
586   Обновляет CompiledData->AllocatedMask операцией |= с EMovieSceneSequenceCompilerMask::EvaluationTemplate
588 Если (const FMovieSceneEvaluationField* TrackTemplateField = FindTrackTemplateField(DataID))
590   Если (Sequence->IsPlayableDirectly())
592     Записывает в CompiledData->TrackTemplateField значение *TrackTemplateField
593     Обновляет CompiledData->AllocatedMask операцией |= с EMovieSceneSequenceCompilerMask::EvaluationTemplateField
596 Если (const FMovieSceneEntityComponentField* EntityComponentField = FindEntityComponentField(DataID))
598   Записывает в CompiledData->EntityComponentField значение *EntityComponentField
599   Обновляет CompiledData->AllocatedMask операцией |= с EMovieSceneSequenceCompilerMask::EntityComponentField
602 Объявляет — const FMovieSceneCompiledDataEntry& DataEntry = CompiledDataEntries[DataID.Value];
603 Записывает в CompiledData->DeterminismFences значение DataEntry.DeterminismFences
604 Записывает в CompiledData->CompiledSignature значение Sequence->GetSignature()
605 Записывает в CompiledData->CompilerVersion значение CompilerVersion
606 Записывает в CompiledData->AccumulatedMask значение DataEntry.AccumulatedMask
607 Записывает в CompiledData->AccumulatedFlags значение DataEntry.AccumulatedFlags
608 Записывает в CompiledData->CompiledFlags значение DataEntry.CompiledFlags
```

<a id="sym-1467693"></a>

## UMovieSceneCompiledDataManager::LoadCompiledData

Source/Runtime/MovieScene/Private/Compilation/MovieSceneCompiledDataManager.cpp, строка 611 · function

```
void UMovieSceneCompiledDataManager::LoadCompiledData(UMovieSceneSequence * Sequence)
```

AST · строки 611–658

```
614 Объявляет — FScopeLock AsyncLoadLock(&AsyncLoadCriticalSection);
616 Объявляет — UMovieSceneCompiledData* CompiledData = Sequence->GetCompiledData();
617 Если (CompiledData)
619   Объявляет — FMovieSceneCompiledDataID DataID = GetDataID(Sequence);
621   Если (CompiledData->CompilerVersion != CompilerVersion)
623     Обновляет CompiledDataEntries[DataID.Value].AccumulatedFlags операцией |= с EMovieSceneSequenceFlags::Volatile
624     Завершает вызов без значения
627   Если (EnumHasAnyFlags(CompiledData->AllocatedMask, EMovieSceneSequenceCompilerMask::Hierarchy))
629     Вызывает Hierarchies.Add(DataID.Value, MoveTemp(CompiledData->Hierarchy))
631   Если (EnumHasAnyFlags(CompiledData->AllocatedMask, EMovieSceneSequenceCompilerMask::EvaluationTemplate))
633     Вызывает TrackTemplates.Add(DataID.Value, MoveTemp(CompiledData->EvaluationTemplate))
635   Если (EnumHasAnyFlags(CompiledData->AllocatedMask, EMovieSceneSequenceCompilerMask::EvaluationTemplateField))
637     Вызывает TrackTemplateFields.Add(DataID.Value, MoveTemp(CompiledData->TrackTemplateField))
639   Если (EnumHasAnyFlags(CompiledData->AllocatedMask, EMovieSceneSequenceCompilerMask::EntityComponentField))
641     Вызывает EntityComponentFields.Add(DataID.Value, MoveTemp(CompiledData->EntityComponentField))
644   Объявляет — FMovieSceneCompiledDataEntry* EntryPtr = GetEntryPtr(DataID);
646   Записывает в EntryPtr->DeterminismFences значение MoveTemp(CompiledData->DeterminismFences)
647   Записывает в EntryPtr->CompiledSignature значение CompiledData->CompiledSignature
648   Записывает в EntryPtr->AccumulatedMask значение CompiledData->AccumulatedMask
649   Записывает в EntryPtr->AccumulatedFlags значение CompiledData->AccumulatedFlags
650   Записывает в EntryPtr->CompiledFlags значение CompiledData->CompiledFlags
652   Операция — ++ReallocationVersion
654 Иначе
656   Вызывает Reset(Sequence)
```

<a id="sym-1467694"></a>

## UMovieSceneCompiledDataManager::CanMarkSignedObjectAsChangedDuringCook

Source/Runtime/MovieScene/Private/Compilation/MovieSceneCompiledDataManager.cpp, строка 660 · function

```
bool UMovieSceneCompiledDataManager::CanMarkSignedObjectAsChangedDuringCook(UMovieSceneSequence * Sequence) const
```

AST · строки 660–675

```
662 Объявляет — const FMovieSceneCompiledDataID DataID = FindDataID(Sequence);
663 Если (!DataID.IsValid())
667   Возвращает true
670 Объявляет — const FMovieSceneCompiledDataEntry* EntryPtr = GetEntryPtr(DataID);
674 Возвращает !EntryPtr->CompiledSignature.IsValid()
```

<a id="sym-1467695"></a>

## UMovieSceneCompiledDataManager::SetEmulatedNetworkMask

Source/Runtime/MovieScene/Private/Compilation/MovieSceneCompiledDataManager.cpp, строка 677 · function

```
void UMovieSceneCompiledDataManager::SetEmulatedNetworkMask(EMovieSceneServerClientMask NewMask)
```

AST · строки 677–681

```
679 Вызывает DestroyAllData()
680 Записывает в NetworkMask значение NewMask
```

<a id="sym-1467696"></a>

## UMovieSceneCompiledDataManager::Reset

Source/Runtime/MovieScene/Private/Compilation/MovieSceneCompiledDataManager.cpp, строка 683 · function

```
void UMovieSceneCompiledDataManager::Reset(UMovieSceneSequence * Sequence)
```

AST · строки 683–694

```
688 Объявляет — FMovieSceneCompiledDataID DataID = SequenceToDataIDs.FindRef(Sequence);
689 Если (DataID.IsValid())
691   Вызывает DestroyData(DataID)
692   Вызывает SequenceToDataIDs.Remove(Sequence)
```

<a id="sym-1467697"></a>

## UMovieSceneCompiledDataManager::FindDataID

Source/Runtime/MovieScene/Private/Compilation/MovieSceneCompiledDataManager.cpp, строка 696 · function

```
FMovieSceneCompiledDataID UMovieSceneCompiledDataManager::FindDataID(UMovieSceneSequence * Sequence) const
```

Возвращает результат SequenceToDataIDs.FindRef с аргументами Sequence. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 696–699

```
698 Возвращает SequenceToDataIDs.FindRef(Sequence)
```

<a id="sym-1467698"></a>

## UMovieSceneCompiledDataManager::GetDataID

Source/Runtime/MovieScene/Private/Compilation/MovieSceneCompiledDataManager.cpp, строка 701 · function

```
FMovieSceneCompiledDataID UMovieSceneCompiledDataManager::GetDataID(UMovieSceneSequence * Sequence)
```

AST · строки 701–722

```
703 Вызывает check(Sequence)
705 Объявляет — FMovieSceneCompiledDataID ExistingDataID = FindDataID(Sequence);
706 Если (ExistingDataID.IsValid())
708   Возвращает ExistingDataID
711 Объявляет — const int32 Index = CompiledDataEntries.Add(FMovieSceneCompiledDataEntry());
713 Записывает в ExistingDataID значение FMovieSceneCompiledDataID { Index }
714 Объявляет — FMovieSceneCompiledDataEntry& NewEntry = CompiledDataEntries[Index];
716 Записывает в NewEntry.SequenceKey значение Sequence
717 Записывает в NewEntry.DataID значение ExistingDataID
718 Записывает в NewEntry.AccumulatedFlags значение Sequence->GetFlags()
720 Вызывает SequenceToDataIDs.Add(Sequence, ExistingDataID)
721 Возвращает ExistingDataID
```

<a id="sym-1467699"></a>

## UMovieSceneCompiledDataManager::GetSubDataID

Source/Runtime/MovieScene/Private/Compilation/MovieSceneCompiledDataManager.cpp, строка 724 · function

```
FMovieSceneCompiledDataID UMovieSceneCompiledDataManager::GetSubDataID(FMovieSceneCompiledDataID DataID,FMovieSceneSequenceID SubSequenceID)
```

AST · строки 724–744

```
726 Если (SubSequenceID == MovieSceneSequenceID::Root)
728   Возвращает DataID
731 Объявляет — const FMovieSceneSequenceHierarchy* Hierarchy = FindHierarchy(DataID);
732 Если (Hierarchy)
734   Объявляет — const FMovieSceneSubSequenceData* SubData = Hierarchy->FindSubData(SubSequenceID);
735   Объявляет — UMovieSceneSequence* SubSequence = SubData ? SubData->GetSequence() : nullptr;
737   Если (SubSequence)
739     Возвращает GetDataID(SubSequence)
743 Возвращает FMovieSceneCompiledDataID()
```

<a id="sym-1467700"></a>

## UMovieSceneCompiledDataManager::GetPrecompiledData

Source/Runtime/MovieScene/Private/Compilation/MovieSceneCompiledDataManager.cpp, строка 749 · function

```
UMovieSceneCompiledDataManager * UMovieSceneCompiledDataManager::GetPrecompiledData(EMovieSceneServerClientMask EmulatedMask)
```

AST · строки 749–769

```
751 Вызывает ensureMsgf(!GExitPurge, TEXT("Attempting to access precompiled data manager during shutdown - this is undefined behavior since the manager may have already been destroyed, or could be unconstrictible"))
753 Если (EmulatedMask == EMovieSceneServerClientMask::Client)
755   Объявляет — static UMovieSceneCompiledDataManager* GEmulatedClientDataManager = NewObject<UMovieSceneCompiledDataManager>(GetTransientPackage(), "EmulatedClientDataManager", RF_MarkAsRootSet);
756   Записывает в GEmulatedClientDataManager->NetworkMask значение EMovieSceneServerClientMask::Client
757   Возвращает GEmulatedClientDataManager
760 Если (EmulatedMask == EMovieSceneServerClientMask::Server)
762   Объявляет — static UMovieSceneCompiledDataManager* GEmulatedServerDataManager = NewObject<UMovieSceneCompiledDataManager>(GetTransientPackage(), "EmulatedServerDataManager", RF_MarkAsRootSet);
763   Записывает в GEmulatedServerDataManager->NetworkMask значение EMovieSceneServerClientMask::Server
764   Возвращает GEmulatedServerDataManager
767 Объявляет — static UMovieSceneCompiledDataManager* GPrecompiledDataManager = NewObject<UMovieSceneCompiledDataManager>(GetTransientPackage(), "PrecompiledDataManager", RF_MarkAsRootSet);
768 Возвращает GPrecompiledDataManager
```

<a id="sym-1467701"></a>

## UMovieSceneCompiledDataManager::GetPrecompiledData

Source/Runtime/MovieScene/Private/Compilation/MovieSceneCompiledDataManager.cpp, строка 773 · function

```
UMovieSceneCompiledDataManager * UMovieSceneCompiledDataManager::GetPrecompiledData()
```

AST · строки 773–779

```
775 Вызывает ensureMsgf(!GExitPurge, TEXT("Attempting to access precompiled data manager during shutdown - this is undefined behavior since the manager may have already been destroyed, or could be unconstrictible"))
777 Объявляет — static UMovieSceneCompiledDataManager* GPrecompiledDataManager = NewObject<UMovieSceneCompiledDataManager>(GetTransientPackage(), "PrecompiledDataManager", RF_MarkAsRootSet);
778 Возвращает GPrecompiledDataManager
```

<a id="sym-1467702"></a>

## UMovieSceneCompiledDataManager::DestroyData

Source/Runtime/MovieScene/Private/Compilation/MovieSceneCompiledDataManager.cpp, строка 783 · function

```
void UMovieSceneCompiledDataManager::DestroyData(FMovieSceneCompiledDataID DataID)
```

AST · строки 783–793

```
785 Вызывает check(DataID.IsValid() && CompiledDataEntries.IsValidIndex(DataID.Value))
787 Вызывает Hierarchies.Remove(DataID.Value)
788 Вызывает TrackTemplates.Remove(DataID.Value)
789 Вызывает TrackTemplateFields.Remove(DataID.Value)
790 Вызывает EntityComponentFields.Remove(DataID.Value)
792 Вызывает CompiledDataEntries.RemoveAt(DataID.Value)
```

<a id="sym-1467703"></a>

## UMovieSceneCompiledDataManager::DestroyTemplate

Source/Runtime/MovieScene/Private/Compilation/MovieSceneCompiledDataManager.cpp, строка 795 · function

```
void UMovieSceneCompiledDataManager::DestroyTemplate(FMovieSceneCompiledDataID DataID)
```

AST · строки 795–804

```
797 Вызывает check(DataID.IsValid() && CompiledDataEntries.IsValidIndex(DataID.Value))
800 Объявляет — const FMovieSceneCompiledDataEntry& Entry = CompiledDataEntries[DataID.Value];
801 Вызывает SequenceToDataIDs.Remove(Entry.SequenceKey)
803 Вызывает DestroyData(DataID)
```

<a id="sym-1467704"></a>

## UMovieSceneCompiledDataManager::IsDirty

Source/Runtime/MovieScene/Private/Compilation/MovieSceneCompiledDataManager.cpp, строка 806 · function

```
bool UMovieSceneCompiledDataManager::IsDirty(const FMovieSceneCompiledDataEntry & Entry) const
```

AST · строки 806–838

```
808 Если (!Entry.GetSequence())
810   Возвращает false
813 Если (Entry.CompiledSignature != Entry.GetSequence()->GetSignature())
815   Возвращает true
818 Если (const FMovieSceneSequenceHierarchy* Hierarchy = FindHierarchy(Entry.DataID))
820   Перебор — for (const TTuple<FMovieSceneSequenceID, FMovieSceneSubSequenceData>& Pair : Hierarchy->AllSubSequenceData())
822     Если (UMovieSceneSequence* SubSequence = Pair.Value.GetSequence())
824       Объявляет — FMovieSceneCompiledDataID SubDataID = FindDataID(SubSequence);
825       Если (!SubDataID.IsValid() || CompiledDataEntries[SubDataID.Value].CompiledSignature != SubSequence->GetSignature())
827         Возвращает true
830     Иначе
832       Возвращает true
837 Возвращает false
```

<a id="sym-1467705"></a>

## UMovieSceneCompiledDataManager::IsDirty

Source/Runtime/MovieScene/Private/Compilation/MovieSceneCompiledDataManager.cpp, строка 840 · function

```
bool UMovieSceneCompiledDataManager::IsDirty(FMovieSceneCompiledDataID CompiledDataID) const
```

AST · строки 840–844

```
842 Вызывает check(CompiledDataID.IsValid() && CompiledDataEntries.IsValidIndex(CompiledDataID.Value))
843 Возвращает IsDirty(CompiledDataEntries[CompiledDataID.Value])
```

<a id="sym-1467706"></a>

## UMovieSceneCompiledDataManager::IsDirty

Source/Runtime/MovieScene/Private/Compilation/MovieSceneCompiledDataManager.cpp, строка 846 · function

```
bool UMovieSceneCompiledDataManager::IsDirty(UMovieSceneSequence * Sequence) const
```

AST · строки 846–857

```
848 Объявляет — FMovieSceneCompiledDataID ExistingDataID = FindDataID(Sequence);
849 Если (ExistingDataID.IsValid())
851   Вызывает check(CompiledDataEntries.IsValidIndex(ExistingDataID.Value))
852   Объявляет — FMovieSceneCompiledDataEntry Entry = CompiledDataEntries[ExistingDataID.Value];
853   Возвращает IsDirty(Entry)
856 Возвращает true
```

<a id="sym-1467707"></a>

## UMovieSceneCompiledDataManager::ValidateEntry

Source/Runtime/MovieScene/Private/Compilation/MovieSceneCompiledDataManager.cpp, строка 859 · function

```
bool UMovieSceneCompiledDataManager::ValidateEntry(FMovieSceneCompiledDataID DataID,UMovieSceneSequence * Sequence) const
```

AST · строки 859–878

```
861 Если (!ensureMsgf( CompiledDataEntries.IsValidIndex(DataID.Value), TEXT("Given DataID %d is not valid! (%d entries in the data manager)"), DataID.Value, CompiledDataEntries.Num()))
865   Возвращает false
868 Объявляет — const FMovieSceneCompiledDataEntry& Entry = CompiledDataEntries[DataID.Value];
869 Объявляет — UMovieSceneSequence* EntrySequence = Entry.GetSequence();
870 Если (!ensureMsgf( EntrySequence == Sequence, TEXT("Unexpected sequence for data ID! Expected '%s', but data manager has '%s'."), *GetNameSafe(Sequence), *GetNameSafe(EntrySequence)))
874   Возвращает false
877 Возвращает true
```

<a id="sym-1467708"></a>

## UMovieSceneCompiledDataManager::Compile

Source/Runtime/MovieScene/Private/Compilation/MovieSceneCompiledDataManager.cpp, строка 880 · function

```
void UMovieSceneCompiledDataManager::Compile(FMovieSceneCompiledDataID DataID)
```

Передаёт управление Compile с аргументами DataID, NetworkMask. Сам вызов записан как отдельная инструкция.

AST · строки 880–883

```
882 Вызывает Compile(DataID, NetworkMask)
```

<a id="sym-1467709"></a>

## UMovieSceneCompiledDataManager::Compile

Source/Runtime/MovieScene/Private/Compilation/MovieSceneCompiledDataManager.cpp, строка 886 · function

```
void UMovieSceneCompiledDataManager::Compile(FMovieSceneCompiledDataID DataID,EMovieSceneServerClientMask InNetworkMask)
```

AST · строки 886–892

```
888 Вызывает check(DataID.IsValid() && CompiledDataEntries.IsValidIndex(DataID.Value))
889 Объявляет — UMovieSceneSequence* Sequence = CompiledDataEntries[DataID.Value].GetSequence();
890 Вызывает check(Sequence)
891 Вызывает Compile(DataID, Sequence, InNetworkMask)
```

<a id="sym-1467710"></a>

## UMovieSceneCompiledDataManager::Compile

Source/Runtime/MovieScene/Private/Compilation/MovieSceneCompiledDataManager.cpp, строка 894 · function

```
FMovieSceneCompiledDataID UMovieSceneCompiledDataManager::Compile(UMovieSceneSequence * Sequence)
```

AST · строки 894–899

```
896 Объявляет — FMovieSceneCompiledDataID DataID = GetDataID(Sequence);
897 Вызывает Compile(DataID, Sequence)
898 Возвращает DataID
```

<a id="sym-1467711"></a>

## UMovieSceneCompiledDataManager::Compile

Source/Runtime/MovieScene/Private/Compilation/MovieSceneCompiledDataManager.cpp, строка 901 · function

```
void UMovieSceneCompiledDataManager::Compile(FMovieSceneCompiledDataID DataID,UMovieSceneSequence * Sequence)
```

Передаёт управление Compile с аргументами DataID, Sequence, NetworkMask. Сам вызов записан как отдельная инструкция.

AST · строки 901–904

```
903 Вызывает Compile(DataID, Sequence, NetworkMask)
```

<a id="sym-1467712"></a>

## UMovieSceneCompiledDataManager::Compile

Source/Runtime/MovieScene/Private/Compilation/MovieSceneCompiledDataManager.cpp, строка 906 · function

```
void UMovieSceneCompiledDataManager::Compile(FMovieSceneCompiledDataID DataID,UMovieSceneSequence * Sequence,EMovieSceneServerClientMask InNetworkMask)
```

AST · строки 906–1089

```
908 Вызывает check(DataID.IsValid() && CompiledDataEntries.IsValidIndex(DataID.Value))
909 Объявляет — FMovieSceneCompiledDataEntry Entry = CompiledDataEntries[DataID.Value];
910 Если (!IsDirty(Entry))
912   Завершает вызов без значения
915 Объявляет — FMovieSceneGatheredCompilerData GatheredData;
916 Объявляет — FTrackGatherParameters Params(this);
918 Вызывает Entry.DeterminismFences.Empty()
919 Записывает в Entry.AccumulatedFlags значение Sequence->GetFlags()
920 Вызывает Params.TemplateGenerator.Reset(&Entry)
921 Записывает в Params.NetworkMask значение InNetworkMask
924 Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
925 Если (ensure(MovieScene))
927   Перебор — for (TObjectPtr<UObject> DecorationObject : MovieScene->GetDecorations())
929     Если (IMovieSceneDecoration* Decoration = Cast<IMovieSceneDecoration>(DecorationObject))
931       Вызывает Decoration->OnPreDecorationCompiled()
935   Вызывает MovieScene->ResetGeneratedConditions()
940 Объявляет — FMovieSceneSequenceHierarchy NewHierarchy;
941 Объявляет — const bool bHasHierarchy = CompileHierarchy(Sequence, Params, &NewHierarchy);
945 Если (Params.NetworkMask == EMovieSceneServerClientMask::All && NewHierarchy.GetAccumulatedNetworkMask() != EMovieSceneServerClientMask::All)
947   Обновляет Entry.AccumulatedFlags операцией |= с EMovieSceneSequenceFlags::Volatile
950 Если (IMovieSceneDeterminismSource* DeterminismSource = Cast<IMovieSceneDeterminismSource>(Sequence))
952   Вызывает DeterminismSource->PopulateDeterminismData(GatheredData.DeterminismData, TRange<FFrameNumber>::All())
955 Объявляет — TSet<FGuid> GatheredSignatures;
958 Если (ensure(MovieScene))
961   Вызывает ensure(!MovieScene->RemoveNullTracks())
963   Перебор — for (const FMovieSceneMarkedFrame& Mark : MovieScene->GetMarkedFrames())
965     Если (Mark.bIsDeterminismFence)
967       Вызывает GatheredData.DeterminismData.Fences.Emplace(Mark.FrameNumber, Mark.bIsInclusiveTime)
971   Если (UMovieSceneTrack* Track = MovieScene->GetCameraCutTrack())
973     Вызывает CompileTrack(&Entry, nullptr, Track, Params, &GatheredSignatures, &GatheredData)
976   Перебор — for (UMovieSceneTrack* Track : MovieScene->GetTracks())
978     Вызывает CompileTrack(&Entry, nullptr, Track, Params, &GatheredSignatures, &GatheredData)
981   Перебор — for (const FMovieSceneBinding& ObjectBinding : ((const UMovieScene*)MovieScene)->GetBindings())
983     Перебор — for (UMovieSceneTrack* Track : ObjectBinding.GetTracks())
985       Вызывает CompileTrack(&Entry, &ObjectBinding, Track, Params, &GatheredSignatures, &GatheredData)
993 Объявляет — FMovieSceneEntityComponentField ThisSequenceEntityField;
996 Записывает в GatheredData.EntityField значение &ThisSequenceEntityField
997 Вызывает Gather(Entry, Sequence, Params, &GatheredData)
998 Записывает в GatheredData.EntityField значение nullptr
1003 Если (ThisSequenceEntityField.IsEmpty())
1005   Вызывает EntityComponentFields.Remove(DataID.Value)
1007 Иначе
1010   Записывает в EntityComponentFields.FindOrAdd(DataID.Value) значение MoveTemp(ThisSequenceEntityField)
1011   Обновляет GatheredData.AccumulatedMask операцией |= с EMovieSceneSequenceCompilerMask::EntityComponentField
1016 Если (bHasHierarchy)
1018   Вызывает CompileSubSequences(NewHierarchy, Params, &GatheredData)
1019   Обновляет Entry.AccumulatedFlags операцией |= с GatheredData.InheritedFlags
1020   Обновляет Entry.AccumulatedMask операцией |= с GatheredData.AccumulatedMask
1025 Если (FMovieSceneEvaluationTemplate* TrackTemplate = TrackTemplates.Find(Entry.DataID.Value))
1027   Вызывает TrackTemplate->RemoveStaleData(GatheredSignatures)
1030 Вызывает CompileTrackTemplateField(&Entry, NewHierarchy, &GatheredData)
1034 Если (bHasHierarchy)
1036   Записывает в Hierarchies.FindOrAdd(DataID.Value) значение MoveTemp(NewHierarchy)
1038 Иначе
1040   Вызывает Hierarchies.Remove(DataID.Value)
1045 Записывает в Entry.CompiledFlags.bParentSequenceRequiresLowerFence значение GatheredData.DeterminismData.bParentSequenceRequiresLowerFence
1046 Записывает в Entry.CompiledFlags.bParentSequenceRequiresUpperFence значение GatheredData.DeterminismData.bParentSequenceRequiresUpperFence
1047 Записывает в Entry.CompiledSignature значение Sequence->GetSignature()
1048 Записывает в Entry.AccumulatedMask значение GatheredData.AccumulatedMask
1049 Записывает в Entry.DeterminismFences значение MoveTemp(GatheredData.DeterminismData.Fences)
1050 Если (Entry.DeterminismFences.Num())
1052   Вызывает Algo::SortBy(Entry.DeterminismFences, &FMovieSceneDeterminismFence::FrameNumber)
1053   Объявляет — const int32 NewNum = Algo::Unique(Entry.DeterminismFences);
1054   Если (NewNum != Entry.DeterminismFences.Num())
1056     Вызывает Entry.DeterminismFences.SetNum(NewNum)
1060 Записывает в CompiledDataEntries[DataID.Value] значение Entry
1061 Операция — ++ReallocationVersion
1063 Перебор — for (TObjectPtr<UObject> DecorationObject : Sequence->GetMovieScene()->GetDecorations())
1065   Если (IMovieSceneDecoration* Decoration = Cast<IMovieSceneDecoration>(DecorationObject))
1067     Вызывает Decoration->OnPostDecorationCompiled()
1071 Ветка препроцессора — #if 0
1072   Ветка препроцессора — #if !NO_LOGGING
1073     Если (bHasHierarchy)
1075       Объявляет — FMovieSceneSequenceHierarchy* HierarchyToLog = Hierarchies.Find(DataID.Value);
1076       Если (ensure(HierarchyToLog))
1078         Вызывает UE_LOGF(LogMovieScene, Log, "Newly compiled sequence hierarchy:")
1079         Вызывает HierarchyToLog->LogHierarchy()
1080         Вызывает HierarchyToLog->LogSubSequenceTree()
1083     Иначе
1085       Вызывает UE_LOGF(LogMovieScene, Log, "No sequence hierarchy")
```

<a id="sym-1467713"></a>

## UMovieSceneCompiledDataManager::Gather

Source/Runtime/MovieScene/Private/Compilation/MovieSceneCompiledDataManager.cpp, строка 1092 · function

```
void UMovieSceneCompiledDataManager::Gather(const FMovieSceneCompiledDataEntry & Entry,UMovieSceneSequence * Sequence,const FTrackGatherParameters & Params,FMovieSceneGatheredCompilerData * OutCompilerData) const
```

AST · строки 1092–1132

```
1094 Объявляет — const FMovieSceneEvaluationTemplate* TrackTemplate = FindTrackTemplate(Entry.DataID);
1096 Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
1098 Если (ensure(MovieScene))
1101   Если (OutCompilerData->EntityField)
1103     Объявляет — FMovieSceneEntityComponentFieldBuilder FieldBuilder(OutCompilerData->EntityField);
1104     Перебор — for (TObjectPtr<UObject> DecorationObject : MovieScene->GetDecorations())
1106       Если (IMovieSceneEntityProvider* Provider = Cast<IMovieSceneEntityProvider>(DecorationObject))
1108         Объявляет — FMovieSceneEvaluationFieldEntityMetaData MetaData;
1109         Вызывает Provider->PopulateEvaluationField(TRange<FFrameNumber>::All(), MetaData, &FieldBuilder)
1114   Если (UMovieSceneTrack* Track = MovieScene->GetCameraCutTrack())
1116     Вызывает GatherTrack(nullptr, Track, Params, TrackTemplate, OutCompilerData)
1119   Перебор — for (UMovieSceneTrack* Track : MovieScene->GetTracks())
1121     Вызывает GatherTrack(nullptr, Track, Params, TrackTemplate, OutCompilerData)
1124   Перебор — for (const FMovieSceneBinding& ObjectBinding : ((const UMovieScene*)MovieScene)->GetBindings())
1126     Перебор — for (UMovieSceneTrack* Track : ObjectBinding.GetTracks())
1128       Вызывает GatherTrack(&ObjectBinding, Track, Params, TrackTemplate, OutCompilerData)
```

<a id="sym-1467714"></a>

## UMovieSceneCompiledDataManager::CompileSubSequences

Source/Runtime/MovieScene/Private/Compilation/MovieSceneCompiledDataManager.cpp, строка 1134 · function

```
void UMovieSceneCompiledDataManager::CompileSubSequences(const FMovieSceneSequenceHierarchy & Hierarchy,const FTrackGatherParameters & Params,FMovieSceneGatheredCompilerData * OutCompilerData)
```

AST · строки 1134–1230

```
1136 Объявляет — using namespace UE::MovieScene;
1138 Обновляет OutCompilerData->AccumulatedMask операцией |= с EMovieSceneSequenceCompilerMask::Hierarchy
1141 Перебор — for (const TTuple<FMovieSceneSequenceID, FMovieSceneSubSequenceData>& Pair : Hierarchy.AllSubSequenceData())
1143   Если (UMovieSceneSequence* SubSequence = Pair.Value.GetSequence())
1145     Вызывает Compile(SubSequence)
1149 Объявляет — const TMovieSceneEvaluationTree<FMovieSceneSubSequenceTreeEntry>& SubSequenceTree = Hierarchy.GetTree();
1153 Операция — struct FSubSequenceItMetaData { int32 LastIterIndex = INDEX_NONE; TOptional<FFrameNumber> TrailingFence; }
1159 Объявляет — TSortedMap<FMovieSceneSequenceID, FSubSequenceItMetaData> ItMetaData;
1162 Объявляет — FMovieSceneEvaluationTreeRangeIterator SubSequenceIt = SubSequenceTree.IterateFromLowerBound(Params.RootClampRange.GetLowerBound());
1163 Цикл — for ( int32 ItIndex = 0; SubSequenceIt && SubSequenceIt.Range().Overlaps(Params.RootClampRange); ++SubSequenceIt, ++ItIndex)
1166   Перебор — for (const FMovieSceneSubSequenceTreeEntry& SubSequenceEntry : SubSequenceTree.GetAllData(SubSequenceIt.Node()))
1168     Объявляет — FMovieSceneSequenceID SubSequenceID = SubSequenceEntry.SequenceID;
1170     Объявляет — const FMovieSceneSubSequenceData* SubData = Hierarchy.FindSubData(SubSequenceID);
1171     Вызывает checkf(SubData, TEXT("Sub data could not be found for a sequence that exists in the sub sequence tree - this indicates an error while populating the sub sequence hierarchy tree."))
1173     Объявляет — UMovieSceneSequence* SubSequence = SubData->GetSequence();
1174     Если (SubSequence)
1176       Объявляет — FTrackGatherParameters SubSectionGatherParams = Params.CreateForSubData(*SubData, SubSequenceID);
1177       Обновляет SubSectionGatherParams.Flags операцией |= с SubSequenceEntry.Flags
1178       Вызывает SubSectionGatherParams.SetClampRange(SubSequenceIt.Range())
1181       Объявляет — FMovieSceneCompiledDataID SubDataID = GetDataID(SubSequence);
1182       Вызывает check(SubDataID.IsValid())
1185       Объявляет — FMovieSceneCompiledDataEntry SubEntry = CompiledDataEntries[SubDataID.Value];
1186       Если (TrackTemplates.Contains(SubDataID.Value))
1188         Вызывает Gather(SubEntry, SubSequence, SubSectionGatherParams, OutCompilerData)
1192       Обновляет OutCompilerData->InheritedFlags операцией |= с (CompiledDataEntries[SubDataID.Value].AccumulatedFlags & EMovieSceneSequenceFlags::InheritedFlags)
1193       Обновляет OutCompilerData->AccumulatedMask операцией |= с SubEntry.AccumulatedMask
1195       Объявляет — FSubSequenceItMetaData* MetaData = &ItMetaData.FindOrAdd(SubSequenceID);
1197       Объявляет — const bool bWasEvaluatedLastFrame = MetaData->LastIterIndex != INDEX_NONE && MetaData->LastIterIndex == ItIndex-1;
1198       Если (SubEntry.CompiledFlags.bParentSequenceRequiresLowerFence && bWasEvaluatedLastFrame == false)
1200         Вызывает OutCompilerData->DeterminismData.Fences.Add(DiscreteInclusiveLower(SubSequenceIt.Range()))
1202       Если (SubEntry.CompiledFlags.bParentSequenceRequiresUpperFence)
1204         Записывает в MetaData->TrailingFence значение DiscreteExclusiveUpper(SubSequenceIt.Range())
1208       Если (!SubData->OuterToInnerTransform.IsLinear() && (SubEntry.CompiledFlags.bParentSequenceRequiresUpperFence || SubEntry.CompiledFlags.bParentSequenceRequiresLowerFence) )
1210         Вызывает SubData->OuterToInnerTransform.ExtractBoundariesWithinRange(SubSequenceIt.Range().GetLowerBoundValue(), SubSequenceIt.Range().GetUpperBoundValue(), [OutCompilerData](FFrameTime FrameTime) { OutCompilerData->DeterminismData.Fences.Add(FrameTime.FrameNumber); return true; })
1217       Записывает в MetaData->LastIterIndex значение ItIndex
1221   Перебор — for (TPair<FMovieSceneSequenceID, FSubSequenceItMetaData>& Pair : ItMetaData)
1223     Если (Pair.Value.LastIterIndex == ItIndex-1 && Pair.Value.TrailingFence.IsSet())
1225       Вызывает OutCompilerData->DeterminismData.Fences.Add(Pair.Value.TrailingFence.GetValue())
1226       Вызывает Pair.Value.TrailingFence.Reset()
```

<a id="sym-1467715"></a>

## UMovieSceneCompiledDataManager::CompileSubSequences::__anon2cda684e0202

Source/Runtime/MovieScene/Private/Compilation/MovieSceneCompiledDataManager.cpp, строка 1211 · function

```
UMovieSceneCompiledDataManager::CompileSubSequences::__anon2cda684e0202(FFrameTime FrameTime)
```

Лямбда AST · строки 1211–1214

```
1210 Захват лямбды — [OutCompilerData]
1212 Вызывает OutCompilerData->DeterminismData.Fences.Add(FrameTime.FrameNumber)
1213 Возвращает true
```

<a id="sym-1467716"></a>

## UMovieSceneCompiledDataManager::CompileTrackTemplateField

Source/Runtime/MovieScene/Private/Compilation/MovieSceneCompiledDataManager.cpp, строка 1233 · function

```
void UMovieSceneCompiledDataManager::CompileTrackTemplateField(FMovieSceneCompiledDataEntry * OutEntry,const FMovieSceneSequenceHierarchy & Hierarchy,FMovieSceneGatheredCompilerData * InCompilerData)
```

AST · строки 1233–1278

```
1235 Если (!EnumHasAnyFlags(InCompilerData->AccumulatedMask, EMovieSceneSequenceCompilerMask::EvaluationTemplate))
1237   Вызывает TrackTemplateFields.Remove(OutEntry->DataID.Value)
1238   Завершает вызов без значения
1242 Объявляет — FMovieSceneEvaluationField* TrackTemplateField = &TrackTemplateFields.FindOrAdd(OutEntry->DataID.Value);
1245 Записывает в *TrackTemplateField значение FMovieSceneEvaluationField()
1247 Обновляет InCompilerData->AccumulatedMask операцией |= с EMovieSceneSequenceCompilerMask::EvaluationTemplateField
1249 Объявляет — TArray<FCompileOnTheFlyData> CompileData;
1250 Цикл — for (FMovieSceneEvaluationTreeRangeIterator It(InCompilerData->TrackTemplates); It; ++It)
1252   Вызывает CompileData.Reset()
1254   Объявляет — TRange<FFrameNumber> FieldRange = It.Range();
1255   Перебор — for (const FCompileOnTheFlyData& TrackData : InCompilerData->TrackTemplates.GetAllData(It.Node()))
1257     Вызывает CompileData.Add(TrackData)
1264   Вызывает CompileData.Sort(SortPredicate)
1267   Объявляет — FMovieSceneEvaluationGroup EvaluationGroup;
1268   Вызывает PopulateEvaluationGroup(CompileData, &EvaluationGroup)
1271   Объявляет — TMovieSceneEvaluationTreeDataIterator<FMovieSceneSubSequenceTreeEntry> SubSequences = Hierarchy.GetTree().GetAllData(Hierarchy.GetTree().IterateFromLowerBound(FieldRange.GetLowerBound()).Node());
1273   Объявляет — FMovieSceneEvaluationMetaData MetaData;
1274   Вызывает PopulateMetaData(Hierarchy, CompileData, SubSequences, &MetaData)
1276   Вызывает TrackTemplateField->Add(FieldRange, MoveTemp(EvaluationGroup), MoveTemp(MetaData))
```

<a id="sym-1467717"></a>

## UMovieSceneCompiledDataManager::PopulateEvaluationGroup

Source/Runtime/MovieScene/Private/Compilation/MovieSceneCompiledDataManager.cpp, строка 1281 · function

```
void UMovieSceneCompiledDataManager::PopulateEvaluationGroup(const TArray<FCompileOnTheFlyData> & SortedCompileData,FMovieSceneEvaluationGroup * OutGroup)
```

AST · строки 1281–1343

```
1283 Вызывает check(OutGroup)
1284 Если (SortedCompileData.Num() == 0)
1286   Завершает вызов без значения
1289 Объявляет — static TArray<FMovieSceneFieldEntry_EvaluationTrack> InitTrackLUT;
1290 Объявляет — static TArray<FMovieSceneFieldEntry_ChildTemplate> InitSectionLUT;
1292 Объявляет — static TArray<FMovieSceneFieldEntry_EvaluationTrack> EvalTrackLUT;
1293 Объявляет — static TArray<FMovieSceneFieldEntry_ChildTemplate> EvalSectionLUT;
1295 Вызывает InitTrackLUT.Reset()
1296 Вызывает InitSectionLUT.Reset()
1297 Вызывает EvalTrackLUT.Reset()
1298 Вызывает EvalSectionLUT.Reset()
1301 Объявляет — FName LastEvaluationGroup = SortedCompileData[0].EvaluationGroup;
1303 Объявляет — int32 Index = 0;
1304 Цикл с условием — while (Index < SortedCompileData.Num())
1306   Объявляет — const FCompileOnTheFlyData& Data = SortedCompileData[Index];
1309   Если (Data.EvaluationGroup != LastEvaluationGroup)
1312     Вызывает AddPtrsToGroup(OutGroup, InitTrackLUT, InitSectionLUT, EvalTrackLUT, EvalSectionLUT)
1314   Записывает в LastEvaluationGroup значение Data.EvaluationGroup
1317   Объявляет — FMovieSceneEvaluationFieldTrackPtr MatchTrack = Data.Track;
1319   Объявляет — uint16 NumChildren = 0;
1320   Цикл — for ( ; Index < SortedCompileData.Num() && SortedCompileData[Index].Track == MatchTrack; ++Index)
1322     Если (SortedCompileData[Index].Child.ChildIndex != uint16(-1))
1324       Операция — ++NumChildren
1326       Если (Data.bRequiresInit)
1328         Вызывает InitSectionLUT.Add(SortedCompileData[Index].Child)
1330       Вызывает EvalSectionLUT.Add(SortedCompileData[Index].Child)
1334   Объявляет — FMovieSceneFieldEntry_EvaluationTrack Entry{ Data.Track, NumChildren };
1335   Если (Data.bRequiresInit)
1337     Вызывает InitTrackLUT.Add(Entry)
1339   Вызывает EvalTrackLUT.Add(Entry)
1342 Вызывает AddPtrsToGroup(OutGroup, InitTrackLUT, InitSectionLUT, EvalTrackLUT, EvalSectionLUT)
```

<a id="sym-1467718"></a>

## UMovieSceneCompiledDataManager::PopulateMetaData

Source/Runtime/MovieScene/Private/Compilation/MovieSceneCompiledDataManager.cpp, строка 1346 · function

```
void UMovieSceneCompiledDataManager::PopulateMetaData(const FMovieSceneSequenceHierarchy & RootHierarchy,const TArray<FCompileOnTheFlyData> & SortedCompileData,TMovieSceneEvaluationTreeDataIterator<FMovieSceneSubSequenceTreeEntry> SubSequences,FMovieSceneEvaluationMetaData * OutMetaData)
```

AST · строки 1346–1391

```
1348 Вызывает check(OutMetaData)
1349 Вызывает OutMetaData->Reset()
1351 Объявляет — uint16 SetupIndex = 0;
1352 Объявляет — uint16 TearDownIndex = 0;
1353 Перебор — for (const FCompileOnTheFlyData& CompileData : SortedCompileData)
1355   Если (CompileData.bRequiresInit)
1357     Объявляет — uint32 ChildIndex = CompileData.Child.ChildIndex == uint16(-1) ? uint32(-1) : CompileData.Child.ChildIndex;
1359     Объявляет — FMovieSceneEvaluationKey TrackKey(CompileData.Track.SequenceID, CompileData.Track.TrackIdentifier, ChildIndex);
1360     Вызывает OutMetaData->ActiveEntities.Add(FMovieSceneOrderedEvaluationKey{ TrackKey, SetupIndex++, (CompileData.bPriorityTearDown ? TearDownIndex : uint16(MAX_uint16-TearDownIndex)) })
1361     Операция — ++TearDownIndex
1366 Перебор — for (const FCompileOnTheFlyData& CompileData : SortedCompileData)
1368   Если (!CompileData.bRequiresInit)
1370     Объявляет — uint32 ChildIndex = CompileData.Child.ChildIndex == uint16(-1) ? uint32(-1) : CompileData.Child.ChildIndex;
1372     Объявляет — FMovieSceneEvaluationKey TrackKey(CompileData.Track.SequenceID, CompileData.Track.TrackIdentifier, ChildIndex);
1373     Вызывает OutMetaData->ActiveEntities.Add(FMovieSceneOrderedEvaluationKey{ TrackKey, SetupIndex++, (CompileData.bPriorityTearDown ? TearDownIndex : uint16(MAX_uint16-TearDownIndex)) })
1374     Операция — ++TearDownIndex
1378 Вызывает Algo::SortBy(OutMetaData->ActiveEntities, &FMovieSceneOrderedEvaluationKey::Key)
1381 Вызывает OutMetaData->ActiveSequences.Reset()
1382 Вызывает OutMetaData->ActiveSequences.Add(MovieSceneSequenceID::Root)
1384 Перебор — for (const FMovieSceneSubSequenceTreeEntry& SubSequenceEntry : SubSequences)
1386   Вызывает OutMetaData->ActiveSequences.Add(SubSequenceEntry.SequenceID)
1389 Вызывает OutMetaData->ActiveSequences.Sort()
```

<a id="sym-1467719"></a>

## UMovieSceneCompiledDataManager::CompileTrack

Source/Runtime/MovieScene/Private/Compilation/MovieSceneCompiledDataManager.cpp, строка 1394 · function

```
void UMovieSceneCompiledDataManager::CompileTrack(FMovieSceneCompiledDataEntry * OutEntry,const FMovieSceneBinding * ObjectBinding,UMovieSceneTrack * Track,const FTrackGatherParameters & Params,TSet<FGuid> * OutCompiledSignatures,FMovieSceneGatheredCompilerData * OutCompilerData)
```

AST · строки 1394–1489

```
1396 Объявляет — using namespace UE::MovieScene;
1398 Вызывает check(Track)
1399 Вызывает check(OutCompiledSignatures)
1401 Объявляет — const bool bTrackMatchesFlags = ( Params.Flags == ESectionEvaluationFlags::None ) || ( EnumHasAnyFlags(Params.Flags, ESectionEvaluationFlags::PreRoll) && Track->EvalOptions.bEvaluateInPreroll ) || ( EnumHasAnyFlags(Params.Flags, ESectionEvaluationFlags::PostRoll) && Track->EvalOptions.bEvaluateInPostroll );
1405 Если (!bTrackMatchesFlags)
1407   Завершает вызов без значения
1410 Если (Track->IsEvalDisabled())
1412   Завершает вызов без значения
1415 Объявляет — UMovieSceneSequence* Sequence = OutEntry->GetSequence();
1416 Вызывает check(Sequence)
1420 Объявляет — FMovieSceneTrackIdentifier TrackIdentifier;
1421 Объявляет — FMovieSceneEvaluationTemplate* TrackTemplate = nullptr;
1422 Если (const IMovieSceneTrackTemplateProducer* TrackTemplateProducer = Cast<const IMovieSceneTrackTemplateProducer>(Track))
1424   Записывает в TrackTemplate значение &TrackTemplates.FindOrAdd(OutEntry->DataID.Value)
1426   Вызывает check(TrackTemplate)
1428   Записывает в TrackIdentifier значение TrackTemplate->GetLedger().FindTrackIdentifier(Track->GetSignature())
1430   Если (!TrackIdentifier)
1433     Объявляет — FMovieSceneTrackCompilerArgs Args(Track, &Params.TemplateGenerator);
1434     Если (ObjectBinding)
1436       Записывает в Args.ObjectBindingId значение ObjectBinding->GetObjectGuid()
1439     Записывает в Args.DefaultCompletionMode значение Sequence->DefaultCompletionMode
1441     Вызывает TrackTemplateProducer->GenerateTemplate(Args)
1443     Записывает в TrackIdentifier значение TrackTemplate->GetLedger().FindTrackIdentifier(Track->GetSignature())
1446   Если (TrackIdentifier)
1448     Вызывает OutCompiledSignatures->Add(Track->GetSignature())
1451   Обновляет OutCompilerData->AccumulatedMask операцией |= с EMovieSceneSequenceCompilerMask::EvaluationTemplate
1456 Если (IMovieSceneDeterminismSource* DeterminismSource = Cast<IMovieSceneDeterminismSource>(Track))
1458   Вызывает DeterminismSource->PopulateDeterminismData(OutCompilerData->DeterminismData, TRange<FFrameNumber>::All())
1461 Объявляет — const FMovieSceneTrackEvaluationField& EvaluationField = Track->GetEvaluationField();
1462 Объявляет — const EMovieSceneCompletionMode DefaultCompletionMode = Sequence->DefaultCompletionMode;
1463 Объявляет — const bool bAddKeepStateDeterminismFences = CVarAddKeepStateDeterminismFences.GetValueOnGameThread();
1464 Перебор — for (const FMovieSceneTrackEvaluationFieldEntry& Entry : EvaluationField.Entries)
1466   Если (bAddKeepStateDeterminismFences && Entry.Section)
1469     Объявляет — const TRange<FFrameNumber> SectionRange = Entry.Section->GetRange();
1470     Объявляет — const EMovieSceneCompletionMode SectionCompletionMode = Entry.Section->GetCompletionMode();
1471     Если (SectionRange.HasUpperBound() && (SectionCompletionMode == EMovieSceneCompletionMode::KeepState || (SectionCompletionMode == EMovieSceneCompletionMode::ProjectDefault && DefaultCompletionMode == EMovieSceneCompletionMode::KeepState)))
1478       Объявляет — const FFrameNumber FenceTime(SectionRange.GetUpperBoundValue());
1479       Вызывает OutCompilerData->DeterminismData.Fences.Add(FenceTime)
1483   Объявляет — IMovieSceneDeterminismSource* DeterminismSource = Cast<IMovieSceneDeterminismSource>(Entry.Section);
1484   Если (DeterminismSource)
1486     Вызывает DeterminismSource->PopulateDeterminismData(OutCompilerData->DeterminismData, Entry.Range)
```

<a id="sym-1467720"></a>

## UMovieSceneCompiledDataManager::GatherTrack

Source/Runtime/MovieScene/Private/Compilation/MovieSceneCompiledDataManager.cpp, строка 1491 · function

```
void UMovieSceneCompiledDataManager::GatherTrack(const FMovieSceneBinding * ObjectBinding,UMovieSceneTrack * Track,const FTrackGatherParameters & Params,const FMovieSceneEvaluationTemplate * TrackTemplate,FMovieSceneGatheredCompilerData * OutCompilerData) const
```

AST · строки 1491–1724

```
1493 Объявляет — using namespace UE::MovieScene;
1495 Вызывает check(Track)
1497 Объявляет — const bool bTrackMatchesFlags = ( Params.Flags == ESectionEvaluationFlags::None ) || ( EnumHasAnyFlags(Params.Flags, ESectionEvaluationFlags::PreRoll) && Track->EvalOptions.bEvaluateInPreroll ) || ( EnumHasAnyFlags(Params.Flags, ESectionEvaluationFlags::PostRoll) && Track->EvalOptions.bEvaluateInPostroll );
1501 Если (!bTrackMatchesFlags)
1503   Завершает вызов без значения
1506 Если (Track->IsEvalDisabled())
1508   Завершает вызов без значения
1512 Объявляет — FMovieSceneTrackPreCompileResult PreCompileResult;
1513 Вызывает Track->PreCompile(PreCompileResult)
1515 Объявляет — const FMovieSceneTrackEvaluationField& EvaluationField = Track->GetEvaluationField();
1519 Если (OutCompilerData->EntityField)
1521   Объявляет — FMovieSceneEntityComponentFieldBuilder FieldBuilder(OutCompilerData->EntityField);
1523   Если (ObjectBinding)
1525     Записывает в FieldBuilder.GetSharedMetaData().ObjectBindingID значение ObjectBinding->GetObjectGuid()
1528   Перебор — for (UObject* Decoration : Track->GetActiveDecorations())
1530     Если (IMovieSceneEntityProvider* Provider = Cast<IMovieSceneEntityProvider>(Decoration))
1532       Объявляет — FMovieSceneEvaluationFieldEntityMetaData MetaData(PreCompileResult.DefaultMetaData);
1533       Записывает в MetaData.bEvaluateInSequencePreRoll значение Track->EvalOptions.bEvaluateInPreroll
1534       Записывает в MetaData.bEvaluateInSequencePostRoll значение Track->EvalOptions.bEvaluateInPostroll
1535       Записывает в MetaData.Condition значение Track->ConditionContainer.Condition
1537       Вызывает Provider->PopulateEvaluationField(Params.LocalClampRange, MetaData, &FieldBuilder)
1541     Если (IMovieSceneSectionProviderDecoration* SectionProvider = Cast<IMovieSceneSectionProviderDecoration>(Decoration))
1543       Перебор — for (UMovieSceneSection* Section : SectionProvider->GetSections())
1545         Если (!Section || !Section->IsActive())
1547           Переходит к следующей итерации — continue;
1550         Объявляет — TRange<FFrameNumber> SectionRange = Section->GetRange();
1551         Объявляет — TRange<FFrameNumber> EffectiveRange = TRange<FFrameNumber>::Intersection(Params.LocalClampRange, SectionRange);
1552         Если (EffectiveRange.IsEmpty())
1554           Переходит к следующей итерации — continue;
1557         Объявляет — FMovieSceneEvaluationFieldEntityMetaData MetaData(PreCompileResult.DefaultMetaData);
1558         Записывает в MetaData.bEvaluateInSequencePreRoll значение Track->EvalOptions.bEvaluateInPreroll
1559         Записывает в MetaData.bEvaluateInSequencePostRoll значение Track->EvalOptions.bEvaluateInPostroll
1560         Записывает в MetaData.Condition значение Track->ConditionContainer.Condition
1563         Объявляет — IMovieSceneEntityProvider* SectionEntityProvider = Cast<IMovieSceneEntityProvider>(Section);
1564         Если (SectionEntityProvider)
1566           Если (!SectionEntityProvider->PopulateEvaluationField(EffectiveRange, MetaData, &FieldBuilder))
1568             Объявляет — const int32 EntityIndex = FieldBuilder.FindOrAddEntity(Section, 0);
1569             Объявляет — const int32 MetaDataIndex = FieldBuilder.AddMetaData(MetaData);
1570             Вызывает FieldBuilder.AddPersistentEntity(EffectiveRange, EntityIndex, MetaDataIndex)
1573         Иначе
1575           Объявляет — const int32 EntityIndex = FieldBuilder.FindOrAddEntity(Section, 0);
1576           Объявляет — const int32 MetaDataIndex = FieldBuilder.AddMetaData(MetaData);
1577           Вызывает FieldBuilder.AddPersistentEntity(EffectiveRange, EntityIndex, MetaDataIndex)
1583   Объявляет — IMovieSceneEntityProvider* TrackEntityProvider = Cast<IMovieSceneEntityProvider>(Track);
1586   Если (TrackEntityProvider)
1588     Объявляет — FMovieSceneEvaluationFieldEntityMetaData MetaData(PreCompileResult.DefaultMetaData);
1589     Записывает в MetaData.bEvaluateInSequencePreRoll значение Track->EvalOptions.bEvaluateInPreroll
1590     Записывает в MetaData.bEvaluateInSequencePostRoll значение Track->EvalOptions.bEvaluateInPostroll
1591     Записывает в MetaData.Condition значение Track->ConditionContainer.Condition
1593     Вызывает TrackEntityProvider->PopulateEvaluationField(Params.LocalClampRange, MetaData, &FieldBuilder)
1595   Иначе
1595     Перебор — for (const FMovieSceneTrackEvaluationFieldEntry& Entry : EvaluationField.Entries)
1597       Если (Entry.Section && Track->IsRowEvalDisabled(Entry.Section->GetRowIndex()))
1599         Переходит к следующей итерации — continue;
1602       Ветка препроцессора — #if WITH_EDITOR
1603         Если (Entry.Section && Entry.Section->IsLocalEvalDisabled())
1605           Переходит к следующей итерации — continue;
1609       Объявляет — IMovieSceneEntityProvider* EntityProvider = Cast<IMovieSceneEntityProvider>(Entry.Section);
1610       Если (!EntityProvider)
1612         Переходит к следующей итерации — continue;
1616       Объявляет — TRange<FFrameNumber> EffectiveRange = TRange<FFrameNumber>::Intersection(Params.LocalClampRange, Entry.Range);
1617       Если (!EffectiveRange.IsEmpty())
1619         Объявляет — FMovieSceneEvaluationFieldEntityMetaData MetaData(PreCompileResult.DefaultMetaData);
1621         Записывает в MetaData.ForcedTime значение Entry.ForcedTime
1622         Записывает в MetaData.Flags значение Entry.Flags
1623         Записывает в MetaData.bEvaluateInSequencePreRoll значение Track->EvalOptions.bEvaluateInPreroll
1624         Записывает в MetaData.bEvaluateInSequencePostRoll значение Track->EvalOptions.bEvaluateInPostroll
1626         Записывает в MetaData.Condition значение MovieSceneHelpers::GetSequenceCondition(Track, Entry.Section, true)
1628         Если (!EntityProvider->PopulateEvaluationField(EffectiveRange, MetaData, &FieldBuilder))
1630           Объявляет — const int32 EntityIndex = FieldBuilder.FindOrAddEntity(Entry.Section, 0);
1631           Объявляет — const int32 MetaDataIndex = FieldBuilder.AddMetaData(MetaData);
1633           Вызывает FieldBuilder.AddPersistentEntity(EffectiveRange, EntityIndex, MetaDataIndex)
1641 Объявляет — FMovieSceneTrackIdentifier TrackIdentifier = TrackTemplate ? TrackTemplate->GetLedger().FindTrackIdentifier(Track->GetSignature()) : FMovieSceneTrackIdentifier();
1642 Если (TrackIdentifier)
1645   Перебор — for (const FMovieSceneTrackEvaluationFieldEntry& Entry : EvaluationField.Entries)
1648     Объявляет — FMovieSceneInverseSequenceTransform SequenceToRootTransform = Params.RootToSequenceTransform.Inverse();
1650     Объявляет — auto VisitWarpedRootRange = [this, &Entry, &Params, &OutCompilerData, TrackIdentifier, TrackTemplate, Track](TRange<FFrameTime> InRange) { TRange<FFrameNumber> ClampedRangeRoot = Params.ClampRoot(ConvertToDiscreteRange(InRange)); UMovieSceneSection* Section = Entry.Section; if (Section && Track->IsRowEvalDisabled(Section->GetRowIndex())) { return true; } #if WITH_EDITOR if (Section && Section->IsLocalEvalDisabled()) { return true; } #endif if (ClampedRangeRoot.IsEmpty()) { return true; } const FMovieSceneEvaluationTrack* EvaluationTrack = TrackTemplate->FindTrack(TrackIdentifier); check(EvaluationTrack); // Get the correct template for the sub sequence FCompileOnTheFlyData CompileData; CompileData.Track = FMovieSceneEvaluationFieldTrackPtr(Params.SequenceID, TrackIdentifier); CompileData.EvaluationPriority = EvaluationTrack->GetEvaluationPriority(); CompileData.EvaluationGroup = EvaluationTrack->GetEvaluationGroup(); CompileData.GroupEvaluationPriority = GetMovieSceneModule().GetEvaluationGroupParameters(CompileData.EvaluationGroup).EvaluationPriority; CompileData.HierarchicalBias = Params.HierarchicalBias; CompileData.bPriorityTearDown = EvaluationTrack->HasTearDownPriority(); auto FindChildWithSection = [Section](const FMovieSceneEvalTemplatePtr& ChildTemplate) { return ChildTemplate.IsValid() && ChildTemplate->GetSourceSection() == Section; }; const int32 ChildTemplateIndex = Section ? EvaluationTrack->GetChildTemplates().IndexOfByPredicate(FindChildWithSection) : INDEX_NONE; if (ChildTemplateIndex != INDEX_NONE) { check(ChildTemplateIndex >= 0 && ChildTemplateIndex < TNumericLimits<uint16>::Max()); ESectionEvaluationFlags Flags = Params.Flags == ESectionEvaluationFlags::None ? Entry.Flags : Params.Flags; if (EnumHasAnyFlags(Params.AccumulatedFlags, EMovieSceneSubSectionFlags::OverrideRestoreState)) { Flags |= ESectionEvaluationFlags::ForceRestoreState; } else if (EnumHasAnyFlags(Params.AccumulatedFlags, EMovieSceneSubSectionFlags::OverrideKeepState)) { Flags |= ESectionEvaluationFlags::ForceKeepState; } CompileData.ChildPriority = Entry.LegacySortOrder; CompileData.Child = FMovieSceneFieldEntry_ChildTemplate((uint16)ChildTemplateIndex, Flags, Entry.ForcedTime); CompileData.bRequiresInit = EvaluationTrack->GetChildTemplate(ChildTemplateIndex).RequiresInitialization(); } else { CompileData.ChildPriority = 0; CompileData.Child = FMovieSceneFieldEntry_ChildTemplate{}; CompileData.bRequiresInit = false; } OutCompilerData->TrackTemplates.Add(ClampedRangeRoot, CompileData); return true; };
1721     Вызывает Params.TransformLocalRange(Entry.Range, VisitWarpedRootRange)
```

<a id="sym-1467721"></a>

## UMovieSceneCompiledDataManager::GatherTrack::__anon2cda684e0302

Source/Runtime/MovieScene/Private/Compilation/MovieSceneCompiledDataManager.cpp, строка 1651 · function

```
UMovieSceneCompiledDataManager::GatherTrack::__anon2cda684e0302(TRange<FFrameTime> InRange)
```

Лямбда AST · строки 1651–1719

```
1650 Захват лямбды — [this, &Entry, &Params, &OutCompilerData, TrackIdentifier, TrackTemplate, Track]
1652 Объявляет — TRange<FFrameNumber> ClampedRangeRoot = Params.ClampRoot(ConvertToDiscreteRange(InRange));
1653 Объявляет — UMovieSceneSection* Section = Entry.Section;
1655 Если (Section && Track->IsRowEvalDisabled(Section->GetRowIndex()))
1657   Возвращает true
1660 Ветка препроцессора — #if WITH_EDITOR
1661   Если (Section && Section->IsLocalEvalDisabled())
1663     Возвращает true
1667 Если (ClampedRangeRoot.IsEmpty())
1669   Возвращает true
1672 Объявляет — const FMovieSceneEvaluationTrack* EvaluationTrack = TrackTemplate->FindTrack(TrackIdentifier);
1673 Вызывает check(EvaluationTrack)
1676 Объявляет — FCompileOnTheFlyData CompileData;
1678 Записывает в CompileData.Track значение FMovieSceneEvaluationFieldTrackPtr(Params.SequenceID, TrackIdentifier)
1679 Записывает в CompileData.EvaluationPriority значение EvaluationTrack->GetEvaluationPriority()
1680 Записывает в CompileData.EvaluationGroup значение EvaluationTrack->GetEvaluationGroup()
1681 Записывает в CompileData.GroupEvaluationPriority значение GetMovieSceneModule().GetEvaluationGroupParameters(CompileData.EvaluationGroup).EvaluationPriority
1682 Записывает в CompileData.HierarchicalBias значение Params.HierarchicalBias
1683 Записывает в CompileData.bPriorityTearDown значение EvaluationTrack->HasTearDownPriority()
1685 Объявляет — auto FindChildWithSection = [Section](const FMovieSceneEvalTemplatePtr& ChildTemplate) { return ChildTemplate.IsValid() && ChildTemplate->GetSourceSection() == Section; };
1690 Объявляет — const int32 ChildTemplateIndex = Section ? EvaluationTrack->GetChildTemplates().IndexOfByPredicate(FindChildWithSection) : INDEX_NONE;
1691 Если (ChildTemplateIndex != INDEX_NONE)
1693   Вызывает check(ChildTemplateIndex >= 0 && ChildTemplateIndex < TNumericLimits<uint16>::Max())
1695   Объявляет — ESectionEvaluationFlags Flags = Params.Flags == ESectionEvaluationFlags::None ? Entry.Flags : Params.Flags;
1697   Если (EnumHasAnyFlags(Params.AccumulatedFlags, EMovieSceneSubSectionFlags::OverrideRestoreState))
1699     Обновляет Flags операцией |= с ESectionEvaluationFlags::ForceRestoreState
1701   Иначе
1701     Если (EnumHasAnyFlags(Params.AccumulatedFlags, EMovieSceneSubSectionFlags::OverrideKeepState))
1703       Обновляет Flags операцией |= с ESectionEvaluationFlags::ForceKeepState
1706   Записывает в CompileData.ChildPriority значение Entry.LegacySortOrder
1707   Записывает в CompileData.Child значение FMovieSceneFieldEntry_ChildTemplate((uint16)ChildTemplateIndex, Flags, Entry.ForcedTime)
1708   Записывает в CompileData.bRequiresInit значение EvaluationTrack->GetChildTemplate(ChildTemplateIndex).RequiresInitialization()
1710 Иначе
1712   Записывает в CompileData.ChildPriority значение 0
1713   Записывает в CompileData.Child значение FMovieSceneFieldEntry_ChildTemplate{}
1714   Записывает в CompileData.bRequiresInit значение false
1717 Вызывает OutCompilerData->TrackTemplates.Add(ClampedRangeRoot, CompileData)
1718 Возвращает true
```

<a id="sym-1467722"></a>

## UMovieSceneCompiledDataManager::GatherTrack::__anon2cda684e0302::__anon2cda684e0402

Source/Runtime/MovieScene/Private/Compilation/MovieSceneCompiledDataManager.cpp, строка 1686 · function

```
UMovieSceneCompiledDataManager::GatherTrack::__anon2cda684e0302::__anon2cda684e0402(const FMovieSceneEvalTemplatePtr& ChildTemplate)
```

Лямбда AST · строки 1686–1688

```
1685 Захват лямбды — [Section]
1687 Возвращает ChildTemplate.IsValid() && ChildTemplate->GetSourceSection() == Section
```

<a id="sym-1467723"></a>

## UMovieSceneCompiledDataManager::CompileHierarchy

Source/Runtime/MovieScene/Private/Compilation/MovieSceneCompiledDataManager.cpp, строка 1726 · function

```
bool UMovieSceneCompiledDataManager::CompileHierarchy(UMovieSceneSequence * Sequence,FMovieSceneSequenceHierarchy * InOutHierarchy,EMovieSceneServerClientMask InNetworkMask)
```

AST · строки 1726–1731

```
1728 Объявляет — FGatherParameters Params;
1729 Записывает в Params.NetworkMask значение InNetworkMask
1730 Возвращает CompileHierarchy(Sequence, Params, InOutHierarchy)
```

<a id="sym-1467724"></a>

## UMovieSceneCompiledDataManager::CompileHierarchy

Source/Runtime/MovieScene/Private/Compilation/MovieSceneCompiledDataManager.cpp, строка 1733 · function

```
bool UMovieSceneCompiledDataManager::CompileHierarchy(UMovieSceneSequence * Sequence,const FGatherParameters & Params,FMovieSceneSequenceHierarchy * InOutHierarchy)
```

AST · строки 1733–1766

```
1735 Объявляет — using namespace UE::MovieScene;
1737 Объявляет — UE::MovieScene::FSubSequencePath RootPath;
1739 Объявляет — const FGatherParameters* ParamsToUse = &Params;
1741 Объявляет — bool bContainsTimeWarp = false;
1743 Если (Params.SequenceID == MovieSceneSequenceID::Root)
1745   Объявляет — UMovieSceneTimeWarpDecoration* TimeWarp = Sequence->GetMovieScene()->FindDecoration<UMovieSceneTimeWarpDecoration>();
1746   Если (TimeWarp)
1748     Объявляет — FMovieSceneSequenceTransform TimeWarpTransform = TimeWarp->GenerateTransform();
1751     Если (!TimeWarpTransform.IsIdentity())
1753       Вызывает InOutHierarchy->SetRootTransform(FMovieSceneSequenceTransform(MoveTemp(TimeWarpTransform)))
1754       Записывает в bContainsTimeWarp значение true
1760 Объявляет — const bool bContainsSubSequences = GenerateSubSequenceData(Sequence, *ParamsToUse, FMovieSceneEvaluationOperand(), &RootPath, InOutHierarchy);
1763 Вызывает PopulateSubSequenceTree(Sequence, *ParamsToUse, &RootPath, InOutHierarchy)
1765 Возвращает bContainsSubSequences || bContainsTimeWarp
```

<a id="sym-1467725"></a>

## UMovieSceneCompiledDataManager::GenerateSubSequenceData

Source/Runtime/MovieScene/Private/Compilation/MovieSceneCompiledDataManager.cpp, строка 1768 · function

```
bool UMovieSceneCompiledDataManager::GenerateSubSequenceData(UMovieSceneSequence * SubSequence,const FGatherParameters & Params,const FMovieSceneEvaluationOperand & Operand,UE::MovieScene::FSubSequencePath * RootPath,FMovieSceneSequenceHierarchy * InOutHierarchy)
```

AST · строки 1768–1804

```
1770 Объявляет — using namespace UE::MovieScene;
1772 Объявляет — UMovieScene* MovieScene = SubSequence ? SubSequence->GetMovieScene() : nullptr;
1773 Если (!MovieScene)
1775   Возвращает false
1778 Вызывает check(RootPath && InOutHierarchy)
1780 Объявляет — bool bContainsSubSequences = false;
1782 Перебор — for (UMovieSceneTrack* Track : MovieScene->GetTracks())
1784   Если (UMovieSceneSubTrack* SubTrack = Cast<UMovieSceneSubTrack>(Track))
1786     Обновляет bContainsSubSequences операцией |= с GenerateSubSequenceData(SubTrack, Params, Operand, RootPath, InOutHierarchy)
1790 Перебор — for (const FMovieSceneBinding& ObjectBinding : ((const UMovieScene*)MovieScene)->GetBindings())
1792   Перебор — for (UMovieSceneTrack* Track : ObjectBinding.GetTracks())
1794     Если (UMovieSceneSubTrack* SubTrack = Cast<UMovieSceneSubTrack>(Track))
1796       Объявляет — const FMovieSceneEvaluationOperand ChildOperand(Params.SequenceID, ObjectBinding.GetObjectGuid());
1798       Обновляет bContainsSubSequences операцией |= с GenerateSubSequenceData(SubTrack, Params, ChildOperand, RootPath, InOutHierarchy)
1803 Возвращает bContainsSubSequences
```

<a id="sym-1467726"></a>

## UMovieSceneCompiledDataManager::GenerateSubSequenceData

Source/Runtime/MovieScene/Private/Compilation/MovieSceneCompiledDataManager.cpp, строка 1806 · function

```
bool UMovieSceneCompiledDataManager::GenerateSubSequenceData(UMovieSceneSubTrack * SubTrack,const FGatherParameters & Params,const FMovieSceneEvaluationOperand & Operand,UE::MovieScene::FSubSequencePath * RootPath,FMovieSceneSequenceHierarchy * InOutHierarchy)
```

AST · строки 1806–1887

```
1808 Объявляет — using namespace UE::MovieScene;
1810 Объявляет — bool bContainsSubSequences = false;
1812 Вызывает check(SubTrack && RootPath)
1814 Объявляет — const FMovieSceneSequenceID ParentSequenceID = Params.SequenceID;
1816 Перебор — for (UMovieSceneSection* Section : SubTrack->GetAllSections())
1818   Если (SubTrack->IsRowEvalDisabled(Section->GetRowIndex()))
1820     Переходит к следующей итерации — continue;
1823   Объявляет — UMovieSceneSubSection* SubSection = Cast<UMovieSceneSubSection>(Section);
1824   Если (!SubSection)
1826     Переходит к следующей итерации — continue;
1832   Объявляет — UMovieSceneSequence* SubSequence = SubSection->GetSequence();
1833   Если (!SubSequence)
1835     Переходит к следующей итерации — continue;
1838   Объявляет — UMovieScene* MovieScene = SubSequence->GetMovieScene();
1839   Если (!MovieScene)
1841     Переходит к следующей итерации — continue;
1844   Объявляет — const FMovieSceneSequenceID InnerSequenceID = RootPath->ResolveChildSequenceID(SubSection->GetSequenceID());
1846   Объявляет — FSubSequenceInstanceDataParams InstanceParams{ InnerSequenceID, Operand };
1847   Объявляет — FMovieSceneSubSequenceData NewSubData = SubSection->GenerateSubSequenceData(InstanceParams);
1851   Объявляет — TRange<FFrameNumber> InnerClampRange = (Params.LocalClampRange.GetLowerBound().IsOpen() || Params.LocalClampRange.GetUpperBound().IsOpen()) ? Params.LocalClampRange : ConvertToDiscreteRange(NewSubData.OuterToInnerTransform.ComputeTraversedHull(Params.LocalClampRange));
1856   Записывает в NewSubData.PlayRange значение TRange<FFrameNumber>::Intersection(InnerClampRange, NewSubData.PlayRange.Value)
1857   Записывает в NewSubData.RootToSequenceTransform значение NewSubData.RootToSequenceTransform * Params.RootToSequenceTransform
1858   Ветка препроцессора — #if WITH_EDITORONLY_DATA
1859     Записывает в NewSubData.RootToUnwarpedLocalTransform значение NewSubData.RootToUnwarpedLocalTransform * Params.RootToUnwarpedLocalTransform
1861   Записывает в NewSubData.HierarchicalBias значение Params.HierarchicalBias + NewSubData.HierarchicalBias
1862   Записывает в NewSubData.AccumulatedFlags значение UE::MovieScene::AccumulateChildSubSectionFlags(Params.AccumulatedFlags, NewSubData.AccumulatedFlags)
1864   Ветка препроцессора — #if WITH_EDITORONLY_DATA
1865     Вызывает NewSubData.StartTimeBreadcrumbs.CombineWithOuterBreadcrumbs(Params.StartTimeBreadcrumbs)
1866     Вызывает NewSubData.EndTimeBreadcrumbs.CombineWithOuterBreadcrumbs(Params.EndTimeBreadcrumbs)
1870   Вызывает InOutHierarchy->Add(NewSubData, InnerSequenceID, ParentSequenceID)
1873   Объявляет — FGatherParameters SubParams = Params.CreateForSubData(NewSubData, InnerSequenceID);
1877   Записывает в SubParams.LocalClampRange значение NewSubData.PlayRange.Value
1879   Вызывает RootPath->PushGeneration(InnerSequenceID, NewSubData.DeterministicSequenceID)
1880   Вызывает GenerateSubSequenceData(SubSequence, SubParams, Operand, RootPath, InOutHierarchy)
1881   Вызывает RootPath->PopGenerations(1)
1883   Записывает в bContainsSubSequences значение true
1886 Возвращает bContainsSubSequences
```

<a id="sym-1467727"></a>

## UMovieSceneCompiledDataManager::PopulateSubSequenceTree

Source/Runtime/MovieScene/Private/Compilation/MovieSceneCompiledDataManager.cpp, строка 1889 · function

```
void UMovieSceneCompiledDataManager::PopulateSubSequenceTree(UMovieSceneSequence * SubSequence,const FGatherParameters & Params,UE::MovieScene::FSubSequencePath * RootPath,FMovieSceneSequenceHierarchy * InOutHierarchy)
```

AST · строки 1889–1917

```
1891 Объявляет — UMovieScene* MovieScene = SubSequence ? SubSequence->GetMovieScene() : nullptr;
1892 Если (!MovieScene)
1894   Завершает вызов без значения
1897 Вызывает check(RootPath && InOutHierarchy)
1899 Перебор — for (UMovieSceneTrack* Track : MovieScene->GetTracks())
1901   Если (UMovieSceneSubTrack* SubTrack = Cast<UMovieSceneSubTrack>(Track))
1903     Вызывает PopulateSubSequenceTree(SubTrack, Params, RootPath, InOutHierarchy)
1907 Перебор — for (const FMovieSceneBinding& ObjectBinding : ((const UMovieScene*)MovieScene)->GetBindings())
1909   Перебор — for (UMovieSceneTrack* Track : ObjectBinding.GetTracks())
1911     Если (UMovieSceneSubTrack* SubTrack = Cast<UMovieSceneSubTrack>(Track))
1913       Вызывает PopulateSubSequenceTree(SubTrack, Params, RootPath, InOutHierarchy)
```

<a id="sym-1467728"></a>

## UMovieSceneCompiledDataManager::PopulateSubSequenceTree

Source/Runtime/MovieScene/Private/Compilation/MovieSceneCompiledDataManager.cpp, строка 1919 · function

```
void UMovieSceneCompiledDataManager::PopulateSubSequenceTree(UMovieSceneSubTrack * SubTrack,const FGatherParameters & Params,UE::MovieScene::FSubSequencePath * RootPath,FMovieSceneSequenceHierarchy * InOutHierarchy)
```

AST · строки 1919–1999

```
1921 Объявляет — using namespace UE::MovieScene;
1923 Вызывает check(SubTrack && RootPath)
1925 Объявляет — const bool bTrackMatchesFlags = ( Params.Flags == ESectionEvaluationFlags::None ) || ( EnumHasAnyFlags(Params.Flags, ESectionEvaluationFlags::PreRoll) && SubTrack->EvalOptions.bEvaluateInPreroll ) || ( EnumHasAnyFlags(Params.Flags, ESectionEvaluationFlags::PostRoll) && SubTrack->EvalOptions.bEvaluateInPostroll );
1929 Если (!bTrackMatchesFlags)
1931   Завершает вызов без значения
1934 Если (SubTrack->IsEvalDisabled())
1936   Завершает вызов без значения
1939 Объявляет — UMovieSceneSequence* OuterSequence = SubTrack->GetTypedOuter<UMovieSceneSequence>();
1940 Если (!OuterSequence)
1942   Завершает вызов без значения
1945 Перебор — for (const FMovieSceneTrackEvaluationFieldEntry& Entry : SubTrack->GetEvaluationField().Entries)
1947   Объявляет — UMovieSceneSubSection* SubSection = Cast<UMovieSceneSubSection>(Entry.Section);
1948   Если (!SubSection || SubSection->GetSequence() == nullptr || SubSection->GetSequence()->GetMovieScene() == nullptr)
1950     Переходит к следующей итерации — continue;
1953   Если (SubTrack->IsRowEvalDisabled(SubSection->GetRowIndex()))
1955     Переходит к следующей итерации — continue;
1958   Объявляет — EMovieSceneServerClientMask NewMask = Params.NetworkMask & SubSection->GetNetworkMask();
1959   Если (NewMask == EMovieSceneServerClientMask::None)
1961     Переходит к следующей итерации — continue;
1964   Вызывает InOutHierarchy->AccumulateNetworkMask(SubSection->GetNetworkMask())
1966   Объявляет — const FMovieSceneSequenceID SubSequenceID = RootPath->ResolveChildSequenceID(SubSection->GetSequenceID());
1967   Объявляет — const FMovieSceneSubSequenceData* SubData = InOutHierarchy->FindSubData(SubSequenceID);
1969   Вызывает checkf(SubData, TEXT("Unable to locate sub-data for a sub section that appears in the track's evaluation field - this indicates that the section is being evaluated even though it is not active"))
1971   Объявляет — auto AddRange = [&Params, &Entry, &RootPath, InOutHierarchy, NewMask, SubData, SubSequenceID](TRange<FFrameTime> Range) { TRange<FFrameNumber> FrameRange = Params.ClampRoot(ConvertToDiscreteRange(Range)); if (!FrameRange.IsEmpty()) { FGatherParameters SubParams = Params.CreateForSubData(*SubData, SubSequenceID); SubParams.SetClampRange(FrameRange); SubParams.Flags |= Entry.Flags; SubParams.NetworkMask = NewMask; const ESectionEvaluationFlags SubEntryFlags = Entry.Flags | Params.Flags; InOutHierarchy->AddRange(FrameRange, SubSequenceID, SubEntryFlags); // Recurse into the sub sequence RootPath->PushGeneration(SubSequenceID, SubData->DeterministicSequenceID); { PopulateSubSequenceTree(SubData->GetSequence(), SubParams, RootPath, InOutHierarchy); } RootPath->PopGenerations(1); } return true; };
1997   Вызывает Params.TransformLocalRange(Entry.Range, AddRange)
```

<a id="sym-1467729"></a>

## UMovieSceneCompiledDataManager::PopulateSubSequenceTree::__anon2cda684e0502

Source/Runtime/MovieScene/Private/Compilation/MovieSceneCompiledDataManager.cpp, строка 1972 · function

```
UMovieSceneCompiledDataManager::PopulateSubSequenceTree::__anon2cda684e0502(TRange<FFrameTime> Range)
```

Лямбда AST · строки 1972–1995

```
1971 Захват лямбды — [&Params, &Entry, &RootPath, InOutHierarchy, NewMask, SubData, SubSequenceID]
1973 Объявляет — TRange<FFrameNumber> FrameRange = Params.ClampRoot(ConvertToDiscreteRange(Range));
1975 Если (!FrameRange.IsEmpty())
1977   Объявляет — FGatherParameters SubParams = Params.CreateForSubData(*SubData, SubSequenceID);
1978   Вызывает SubParams.SetClampRange(FrameRange)
1979   Обновляет SubParams.Flags операцией |= с Entry.Flags
1980   Записывает в SubParams.NetworkMask значение NewMask
1982   Объявляет — const ESectionEvaluationFlags SubEntryFlags = Entry.Flags | Params.Flags;
1984   Вызывает InOutHierarchy->AddRange(FrameRange, SubSequenceID, SubEntryFlags)
1987   Вызывает RootPath->PushGeneration(SubSequenceID, SubData->DeterministicSequenceID)
1989   Вызывает PopulateSubSequenceTree(SubData->GetSequence(), SubParams, RootPath, InOutHierarchy)
1991   Вызывает RootPath->PopGenerations(1)
1994 Возвращает true
```

<a id="sym-1467730"></a>

## UMovieSceneCompiledDataManager::GetLoopingSubSectionEndTime

Source/Runtime/MovieScene/Private/Compilation/MovieSceneCompiledDataManager.cpp, строка 2001 · function

```
TOptional<FFrameNumber> UMovieSceneCompiledDataManager::GetLoopingSubSectionEndTime(const UMovieSceneSequence * InRootSequence,const UMovieSceneSubSection * SubSection,const FGatherParameters & Params)
```

AST · строки 2001–2025

```
2003 Объявляет — using namespace UE::MovieScene;
2005 Объявляет — TRangeBound<FFrameNumber> SectionRangeEnd = SubSection->SectionRange.GetUpperBound();
2006 Если (!SectionRangeEnd.IsOpen())
2008   Возвращает DiscreteExclusiveUpper(SectionRangeEnd)
2013 Если (const UMovieScene* MovieScene = InRootSequence->GetMovieScene())
2015   Объявляет — const TRange<FFrameNumber> PlaybackRange = MovieScene->GetPlaybackRange();
2016   Если (!PlaybackRange.GetUpperBound().IsOpen())
2018     Возвращает DiscreteExclusiveUpper(PlaybackRange.GetUpperBound())
2024 Возвращает TOptional<FFrameNumber>()
```

<a id="sym-1467731"></a>

## UE::MovieScene::GetEditorVolatilityFlags

Source/Runtime/MovieScene/Private/Compilation/MovieSceneCompiledVolatilityManager.cpp, строка 26 · function

```
EMovieSceneSequenceFlags UE::MovieScene::GetEditorVolatilityFlags()
```

AST · строки 26–33

```
28 Ветка препроцессора — #if WITH_EDITOR
29   Возвращает GVolatileSequencesInEditor ? EMovieSceneSequenceFlags::Volatile : EMovieSceneSequenceFlags::None
30   Ветка препроцессора — #else
31     Возвращает EMovieSceneSequenceFlags::None
```

<a id="sym-1467732"></a>

## UE::MovieScene::FCompiledDataVolatilityManager::Construct

Source/Runtime/MovieScene/Private/Compilation/MovieSceneCompiledVolatilityManager.cpp, строка 36 · function

```
TUniquePtr<FCompiledDataVolatilityManager> UE::MovieScene::FCompiledDataVolatilityManager::Construct(TSharedRef<const FSharedPlaybackState> SharedPlaybackState)
```

AST · строки 36–57

```
38 Объявляет — FMovieSceneCompiledDataID RootDataID = SharedPlaybackState->GetRootCompiledDataID();
39 Объявляет — UMovieSceneCompiledDataManager* CompiledDataManager = SharedPlaybackState->GetCompiledDataManager();
41 Объявляет — const FMovieSceneCompiledDataEntry& Entry = CompiledDataManager->GetEntryRef(RootDataID);
42 Объявляет — EMovieSceneSequenceFlags SequenceFlags = Entry.AccumulatedFlags | GetEditorVolatilityFlags();
43 Если (!EnumHasAnyFlags(SequenceFlags, EMovieSceneSequenceFlags::Volatile))
48   Если (Entry.CompiledSignature.IsValid())
50     Возвращает nullptr
54 Объявляет — TUniquePtr<FCompiledDataVolatilityManager> VolatilityManager = MakeUnique<FCompiledDataVolatilityManager>(SharedPlaybackState);
55 Вызывает VolatilityManager->ConditionalRecompile()
56 Возвращает VolatilityManager
```

<a id="sym-1467733"></a>

## UE::MovieScene::FCompiledDataVolatilityManager::FCompiledDataVolatilityManager

Source/Runtime/MovieScene/Private/Compilation/MovieSceneCompiledVolatilityManager.cpp, строка 59 · function

```
UE::MovieScene::FCompiledDataVolatilityManager::FCompiledDataVolatilityManager(TSharedRef<const FSharedPlaybackState> SharedPlaybackState)
```

AST · строки 59–62

```
60 Инициализирует — : WeakSharedPlaybackState(SharedPlaybackState)
61 Пустое тело функции.
```

<a id="sym-1467734"></a>

## UE::MovieScene::FCompiledDataVolatilityManager::HasBeenRecompiled

Source/Runtime/MovieScene/Private/Compilation/MovieSceneCompiledVolatilityManager.cpp, строка 64 · function

```
bool UE::MovieScene::FCompiledDataVolatilityManager::HasBeenRecompiled() const
```

AST · строки 64–88

```
66 Объявляет — TSharedPtr<const FSharedPlaybackState> SharedPlaybackState = WeakSharedPlaybackState.Pin();
67 Объявляет — FMovieSceneCompiledDataID RootDataID = SharedPlaybackState->GetRootCompiledDataID();
68 Объявляет — UMovieSceneCompiledDataManager* CompiledDataManager = SharedPlaybackState->GetCompiledDataManager();
70 Если (HasSequenceBeenRecompiled(RootDataID, MovieSceneSequenceID::Root))
72   Возвращает true
75 Если (const FMovieSceneSequenceHierarchy* Hierarchy = CompiledDataManager->FindHierarchy(RootDataID))
77   Перебор — for (const TTuple<FMovieSceneSequenceID, FMovieSceneSubSequenceData>& Pair : Hierarchy->AllSubSequenceData())
79     Объявляет — FMovieSceneCompiledDataID SubDataID = CompiledDataManager->GetSubDataID(RootDataID, Pair.Key);
80     Если (SubDataID.IsValid() && HasSequenceBeenRecompiled(SubDataID, Pair.Key))
82       Возвращает true
87 Возвращает false
```

<a id="sym-1467735"></a>

## UE::MovieScene::FCompiledDataVolatilityManager::HasSequenceBeenRecompiled

Source/Runtime/MovieScene/Private/Compilation/MovieSceneCompiledVolatilityManager.cpp, строка 90 · function

```
bool UE::MovieScene::FCompiledDataVolatilityManager::HasSequenceBeenRecompiled(FMovieSceneCompiledDataID DataID,FMovieSceneSequenceID SequenceID) const
```

AST · строки 90–98

```
92 Объявляет — const FGuid* CachedSignature = CachedCompilationSignatures.Find(SequenceID);
94 Объявляет — TSharedPtr<const FSharedPlaybackState> SharedPlaybackState = WeakSharedPlaybackState.Pin();
95 Объявляет — UMovieSceneCompiledDataManager* CompiledDataManager = SharedPlaybackState->GetCompiledDataManager();
96 Объявляет — const FMovieSceneCompiledDataEntry& CompiledEntry = CompiledDataManager->GetEntryRef(DataID);
97 Возвращает CachedSignature == nullptr || *CachedSignature != CompiledEntry.CompiledSignature
```

<a id="sym-1467736"></a>

## UE::MovieScene::FCompiledDataVolatilityManager::ConditionalRecompile

Source/Runtime/MovieScene/Private/Compilation/MovieSceneCompiledVolatilityManager.cpp, строка 100 · function

```
bool UE::MovieScene::FCompiledDataVolatilityManager::ConditionalRecompile()
```

AST · строки 100–146

```
102 Объявляет — bool bRecompiled = false;
104 Объявляет — TSharedPtr<const FSharedPlaybackState> SharedPlaybackState = WeakSharedPlaybackState.Pin();
105 Объявляет — FMovieSceneCompiledDataID RootDataID = SharedPlaybackState->GetRootCompiledDataID();
106 Объявляет — UMovieSceneCompiledDataManager* CompiledDataManager = SharedPlaybackState->GetCompiledDataManager();
107 Если (CompiledDataManager->IsDirty(RootDataID))
116   Объявляет — EMovieSceneServerClientMask NetworkMask = CompiledDataManager->GetNetworkMask();
117   Объявляет — UObject* PlaybackContext = SharedPlaybackState->GetPlaybackContext();
118   Объявляет — UWorld* World = PlaybackContext ? PlaybackContext->GetWorld() : nullptr;
120   Если (World)
122     Объявляет — ENetMode NetMode = World->GetNetMode();
123     Если (NetMode == ENetMode::NM_DedicatedServer)
125       Записывает в NetworkMask значение EMovieSceneServerClientMask::Server
127     Иначе
127       Если (NetMode == ENetMode::NM_Client)
129         Записывает в NetworkMask значение EMovieSceneServerClientMask::Client
132   Вызывает CompiledDataManager->Compile(RootDataID, NetworkMask)
133   Записывает в bRecompiled значение true
135 Иначе
137   Записывает в bRecompiled значение HasBeenRecompiled()
140 Если (bRecompiled)
142   Вызывает UpdateCachedSignatures()
145 Возвращает bRecompiled
```

<a id="sym-1467737"></a>

## UE::MovieScene::FCompiledDataVolatilityManager::UpdateCachedSignatures

Source/Runtime/MovieScene/Private/Compilation/MovieSceneCompiledVolatilityManager.cpp, строка 148 · function

```
void UE::MovieScene::FCompiledDataVolatilityManager::UpdateCachedSignatures()
```

AST · строки 148–190

```
150 Вызывает CachedCompilationSignatures.Reset()
152 Объявляет — TSharedPtr<const FSharedPlaybackState> SharedPlaybackState = WeakSharedPlaybackState.Pin();
153 Объявляет — FMovieSceneCompiledDataID RootDataID = SharedPlaybackState->GetRootCompiledDataID();
154 Объявляет — UMovieSceneCompiledDataManager* CompiledDataManager = SharedPlaybackState->GetCompiledDataManager();
155 Объявляет — FMovieSceneEvaluationState* State = SharedPlaybackState->FindCapability<FMovieSceneEvaluationState>();
158 Объявляет — const FMovieSceneCompiledDataEntry& RootEntry = CompiledDataManager->GetEntryRef(RootDataID);
159 Вызывает CachedCompilationSignatures.Add(MovieSceneSequenceID::Root, RootEntry.CompiledSignature)
161 Объявляет — UMovieSceneSequence* RootSequence = RootEntry.GetSequence();
162 Если (RootSequence && State)
164   Вызывает State->AssignSequence(MovieSceneSequenceID::Root, *RootSequence, SharedPlaybackState.ToSharedRef())
168 Если (const FMovieSceneSequenceHierarchy* Hierarchy = CompiledDataManager->FindHierarchy(RootDataID))
170   Перебор — for (const TTuple<FMovieSceneSequenceID, FMovieSceneSubSequenceData>& SubData : Hierarchy->AllSubSequenceData())
172     Объявляет — const FMovieSceneCompiledDataID SubDataID = CompiledDataManager->GetSubDataID(RootDataID, SubData.Key);
173     Если (!SubDataID.IsValid())
175       Вызывает UE_LOGF(LogMovieScene, Error, "Invalid SubDataID for: %ls", *SubData.Value.Sequence.ToString())
176       Переходит к следующей итерации — continue;
179     Объявляет — const FMovieSceneCompiledDataEntry& SubEntry = CompiledDataManager->GetEntryRef(SubDataID);
181     Вызывает CachedCompilationSignatures.Add(SubData.Key, SubEntry.CompiledSignature)
183     Объявляет — UMovieSceneSequence* Sequence = SubData.Value.GetSequence();
184     Если (Sequence && State)
186       Вызывает State->AssignSequence(SubData.Key, *Sequence, SharedPlaybackState.ToSharedRef())
```

<a id="sym-1467738"></a>

## MovieSceneSegmentCompiler::EvaluateNearestSegment

Source/Runtime/MovieScene/Private/Compilation/MovieSceneCompilerRules.cpp, строка 6 · function

```
TOptional<FMovieSceneSegment> MovieSceneSegmentCompiler::EvaluateNearestSegment(const TRange<FFrameNumber> & Range,const FMovieSceneSegment * PreviousSegment,const FMovieSceneSegment * NextSegment)
```

AST · строки 6–34

```
8 Если (PreviousSegment)
11   Объявляет — FFrameNumber PreviousSegmentRangeBound = PreviousSegment->Range.GetUpperBoundValue();
13   Объявляет — FMovieSceneSegment EmptySpace(Range);
14   Перебор — for (FSectionEvaluationData Data : PreviousSegment->Impls)
16     Вызывает EmptySpace.Impls.Add(FSectionEvaluationData(Data.ImplIndex, PreviousSegmentRangeBound))
18   Возвращает EmptySpace
20 Иначе
20   Если (NextSegment)
23     Объявляет — FFrameNumber NextSegmentRangeBound = NextSegment->Range.GetLowerBoundValue();
25     Объявляет — FMovieSceneSegment EmptySpace(Range);
26     Перебор — for (FSectionEvaluationData Data : NextSegment->Impls)
28       Вызывает EmptySpace.Impls.Add(FSectionEvaluationData(Data.ImplIndex, NextSegmentRangeBound))
30     Возвращает EmptySpace
33 Возвращает TOptional<FMovieSceneSegment>()
```

<a id="sym-1467739"></a>

## MovieSceneSegmentCompiler::AlwaysEvaluateSection

Source/Runtime/MovieScene/Private/Compilation/MovieSceneCompilerRules.cpp, строка 36 · function

```
bool MovieSceneSegmentCompiler::AlwaysEvaluateSection(const FMovieSceneSectionData & InSectionData)
```

AST · строки 36–39

```
38 Возвращает InSectionData.Section->GetBlendType().IsValid() || EnumHasAnyFlags(InSectionData.Flags, ESectionEvaluationFlags::PreRoll | ESectionEvaluationFlags::PostRoll)
```

<a id="sym-1467740"></a>

## MovieSceneSegmentCompiler::FilterOutUnderlappingSections

Source/Runtime/MovieScene/Private/Compilation/MovieSceneCompilerRules.cpp, строка 41 · function

```
void MovieSceneSegmentCompiler::FilterOutUnderlappingSections(FSegmentBlendData & BlendData)
```

AST · строки 41–66

```
43 Если (!BlendData.Num())
45   Завершает вызов без значения
48 Объявляет — int32 HighestOverlap = TNumericLimits<int32>::Lowest();
49 Перебор — for (const FMovieSceneSectionData& SectionData : BlendData)
51   Если (!AlwaysEvaluateSection(SectionData))
53     Записывает в HighestOverlap значение FMath::Max(HighestOverlap, SectionData.Section->GetOverlapPriority())
58 Цикл — for (int32 RemoveAtIndex = BlendData.Num() - 1; RemoveAtIndex >= 0; --RemoveAtIndex)
60   Объявляет — const FMovieSceneSectionData& SectionData = BlendData[RemoveAtIndex];
61   Если (SectionData.Section->GetOverlapPriority() != HighestOverlap && !AlwaysEvaluateSection(SectionData))
63     Вызывает BlendData.RemoveAt(RemoveAtIndex, EAllowShrinking::No)
```

<a id="sym-1467741"></a>

## MovieSceneSegmentCompiler::ChooseLowestRowIndex

Source/Runtime/MovieScene/Private/Compilation/MovieSceneCompilerRules.cpp, строка 68 · function

```
void MovieSceneSegmentCompiler::ChooseLowestRowIndex(FSegmentBlendData & BlendData)
```

AST · строки 68–93

```
70 Если (!BlendData.Num())
72   Завершает вызов без значения
75 Объявляет — int32 LowestRowIndex = TNumericLimits<int32>::Max();
76 Перебор — for (const FMovieSceneSectionData& SectionData : BlendData)
78   Если (!AlwaysEvaluateSection(SectionData))
80     Записывает в LowestRowIndex значение FMath::Min(LowestRowIndex, SectionData.Section->GetRowIndex())
85 Цикл — for (int32 RemoveAtIndex = BlendData.Num() - 1; RemoveAtIndex >= 0; --RemoveAtIndex)
87   Объявляет — const FMovieSceneSectionData& SectionData = BlendData[RemoveAtIndex];
88   Если (SectionData.Section->GetRowIndex() > LowestRowIndex && !AlwaysEvaluateSection(SectionData))
90     Вызывает BlendData.RemoveAt(RemoveAtIndex, EAllowShrinking::No)
```

<a id="sym-1467742"></a>

## MovieSceneSegmentCompiler::BlendSegmentLegacySectionOrder

Source/Runtime/MovieScene/Private/Compilation/MovieSceneCompilerRules.cpp, строка 96 · function

```
void MovieSceneSegmentCompiler::BlendSegmentLegacySectionOrder(FSegmentBlendData & BlendData)
```

AST · строки 96–103

```
98 Если (BlendData.Num() > 1)
100   Вызывает Algo::SortBy(BlendData, &FMovieSceneSectionData::TemplateIndex)
101   Вызывает BlendData.RemoveAt(1, BlendData.Num() - 1, EAllowShrinking::No)
```

<a id="sym-1467743"></a>

## UE::MovieScene::FEvaluationTreePopulationRules::SortSections

Source/Runtime/MovieScene/Private/Compilation/MovieSceneEvaluationTreePopulationRules.cpp, строка 12 · function

```
void UE::MovieScene::FEvaluationTreePopulationRules::SortSections(TArrayView<UMovieSceneSection * const> Sections,TArray<FSortedSection,TInlineAllocator<16>> & SortedSections,FSectionSortPredicate Predicate)
```

AST · строки 12–29

```
14 Цикл — for (int32 SectionIndex = 0; SectionIndex < Sections.Num(); ++SectionIndex)
16   Объявляет — UMovieSceneSection* Section = Sections[SectionIndex];
18   Если (Section && Section->IsActive())
20     Объявляет — const TRange<FFrameNumber> SectionRange = Section->GetRange();
21     Если (!SectionRange.IsEmpty())
23       Вызывает SortedSections.Add(FSortedSection(*Section, SectionIndex))
28 Вызывает SortedSections.Sort(Predicate)
```

<a id="sym-1467744"></a>

## UE::MovieScene::FEvaluationTreePopulationRules::Blended

Source/Runtime/MovieScene/Private/Compilation/MovieSceneEvaluationTreePopulationRules.cpp, строка 31 · function

```
void UE::MovieScene::FEvaluationTreePopulationRules::Blended(TArrayView<UMovieSceneSection * const> Sections,TMovieSceneEvaluationTree<FMovieSceneTrackEvaluationData> & OutTree)
```

AST · строки 31–44

```
33 Перебор — for (UMovieSceneSection* Section : Sections)
35   Если (Section && Section->IsActive())
37     Объявляет — const TRange<FFrameNumber> SectionRange = Section->GetRange();
38     Если (!SectionRange.IsEmpty())
40       Вызывает OutTree.Add(SectionRange, FMovieSceneTrackEvaluationData::FromSection(Section))
```

<a id="sym-1467745"></a>

## UE::MovieScene::FEvaluationTreePopulationRules::Blended

Source/Runtime/MovieScene/Private/Compilation/MovieSceneEvaluationTreePopulationRules.cpp, строка 46 · function

```
void UE::MovieScene::FEvaluationTreePopulationRules::Blended(TArrayView<UMovieSceneSection * const> Sections,TMovieSceneEvaluationTree<FMovieSceneTrackEvaluationData> & OutTree,FSectionSortPredicate Predicate)
```

AST · строки 46–56

```
48 Объявляет — TArray<FSortedSection, TInlineAllocator<16>> SortedSections;
49 Вызывает SortSections(Sections, SortedSections, Predicate)
51 Перебор — for (const FSortedSection& SectionEntry : SortedSections)
53   Объявляет — UMovieSceneSection* Section = Sections[SectionEntry.Index];
54   Вызывает OutTree.Add(Section->GetRange(), FMovieSceneTrackEvaluationData::FromSection(Section))
```

<a id="sym-1467746"></a>

## UE::MovieScene::FEvaluationTreePopulationRules::HighPass

Source/Runtime/MovieScene/Private/Compilation/MovieSceneEvaluationTreePopulationRules.cpp, строка 58 · function

```
void UE::MovieScene::FEvaluationTreePopulationRules::HighPass(TArrayView<UMovieSceneSection * const> Sections,TMovieSceneEvaluationTree<FMovieSceneTrackEvaluationData> & OutTree)
```

Передаёт управление HighPassCustom с аргументами Sections, OutTree, FSortedSection::SortByOverlapPriorityAndRow. Сам вызов записан как отдельная инструкция.

AST · строки 58–61

```
60 Вызывает HighPassCustom(Sections, OutTree, FSortedSection::SortByOverlapPriorityAndRow)
```

<a id="sym-1467747"></a>

## UE::MovieScene::FEvaluationTreePopulationRules::HighPassPerRow

Source/Runtime/MovieScene/Private/Compilation/MovieSceneEvaluationTreePopulationRules.cpp, строка 63 · function

```
void UE::MovieScene::FEvaluationTreePopulationRules::HighPassPerRow(TArrayView<UMovieSceneSection * const> Sections,TMovieSceneEvaluationTree<FMovieSceneTrackEvaluationData> & OutTree)
```

Передаёт управление HighPassCustomPerRow с аргументами Sections, OutTree, FSortedSection::SortByOverlapPriorityAndRow. Сам вызов записан как отдельная инструкция.

AST · строки 63–66

```
65 Вызывает HighPassCustomPerRow(Sections, OutTree, FSortedSection::SortByOverlapPriorityAndRow)
```

<a id="sym-1467748"></a>

## UE::MovieScene::FEvaluationTreePopulationRules::HighPassCustom

Source/Runtime/MovieScene/Private/Compilation/MovieSceneEvaluationTreePopulationRules.cpp, строка 68 · function

```
void UE::MovieScene::FEvaluationTreePopulationRules::HighPassCustom(TArrayView<UMovieSceneSection * const> Sections,TMovieSceneEvaluationTree<FMovieSceneTrackEvaluationData> & OutTree,FSectionSortPredicate Predicate)
```

AST · строки 68–91

```
70 Если (Sections.Num() == 0)
72   Завершает вызов без значения
75 Объявляет — TArray<FSortedSection, TInlineAllocator<16>> SortedSections;
76 Вызывает SortSections(Sections, SortedSections, Predicate)
78 Объявляет — bool bCurrentHasBlendType = false;
80 Объявляет — auto CanBlendOrNothingExistsAtTime = [&OutTree, &bCurrentHasBlendType](FMovieSceneEvaluationTreeNodeHandle Node) { return bCurrentHasBlendType || (OutTree.GetAllData(Node).IsValid() == false); };
85 Перебор — for (const FSortedSection& SectionEntry : SortedSections)
87   Объявляет — UMovieSceneSection* Section = Sections[SectionEntry.Index];
88   Записывает в bCurrentHasBlendType значение Section->GetBlendType().IsValid()
89   Вызывает OutTree.AddSelective(Section->GetRange(), FMovieSceneTrackEvaluationData::FromSection(Section), CanBlendOrNothingExistsAtTime)
```

<a id="sym-1467749"></a>

## UE::MovieScene::FEvaluationTreePopulationRules::HighPassCustom::__anon106d9aaa0102

Source/Runtime/MovieScene/Private/Compilation/MovieSceneEvaluationTreePopulationRules.cpp, строка 81 · function

```
UE::MovieScene::FEvaluationTreePopulationRules::HighPassCustom::__anon106d9aaa0102(FMovieSceneEvaluationTreeNodeHandle Node)
```

Лямбда AST · строки 81–83

```
80 Захват лямбды — [&OutTree, &bCurrentHasBlendType]
82 Возвращает bCurrentHasBlendType || (OutTree.GetAllData(Node).IsValid() == false)
```

<a id="sym-1467750"></a>

## UE::MovieScene::FEvaluationTreePopulationRules::HighPassCustomPerRow

Source/Runtime/MovieScene/Private/Compilation/MovieSceneEvaluationTreePopulationRules.cpp, строка 93 · function

```
void UE::MovieScene::FEvaluationTreePopulationRules::HighPassCustomPerRow(TArrayView<UMovieSceneSection * const> Sections,TMovieSceneEvaluationTree<FMovieSceneTrackEvaluationData> & OutTree,FSectionSortPredicate Predicate)
```

AST · строки 93–131

```
95 Если (Sections.Num() == 0)
97   Завершает вызов без значения
100 Объявляет — TArray<FSortedSection, TInlineAllocator<16>> SortedSections;
101 Вызывает SortSections(Sections, SortedSections, Predicate)
103 Объявляет — int32 CurrentRowIndex = 0;
104 Объявляет — bool bCurrentHasBlendType = false;
106 Объявляет — auto CanBlendOrRowIsVacantAtTime = [&OutTree, &CurrentRowIndex, &bCurrentHasBlendType](FMovieSceneEvaluationTreeNodeHandle Node) { if (bCurrentHasBlendType) { return true; } for (FMovieSceneTrackEvaluationData Data : OutTree.GetAllData(Node)) { if (Data.Section.Get()->GetRowIndex() == CurrentRowIndex) { return false; } } return true; };
124 Перебор — for (const FSortedSection& SectionEntry : SortedSections)
126   Объявляет — UMovieSceneSection* Section = Sections[SectionEntry.Index];
127   Записывает в CurrentRowIndex значение SectionEntry.Row()
128   Записывает в bCurrentHasBlendType значение Section->GetBlendType().IsValid()
129   Вызывает OutTree.AddSelective(Section->GetRange(), FMovieSceneTrackEvaluationData::FromSection(Section), CanBlendOrRowIsVacantAtTime)
```

<a id="sym-1467751"></a>

## UE::MovieScene::FEvaluationTreePopulationRules::HighPassCustomPerRow::__anon106d9aaa0202

Source/Runtime/MovieScene/Private/Compilation/MovieSceneEvaluationTreePopulationRules.cpp, строка 107 · function

```
UE::MovieScene::FEvaluationTreePopulationRules::HighPassCustomPerRow::__anon106d9aaa0202(FMovieSceneEvaluationTreeNodeHandle Node)
```

Лямбда AST · строки 107–122

```
106 Захват лямбды — [&OutTree, &CurrentRowIndex, &bCurrentHasBlendType]
108 Если (bCurrentHasBlendType)
110   Возвращает true
113 Перебор — for (FMovieSceneTrackEvaluationData Data : OutTree.GetAllData(Node))
115   Если (Data.Section.Get()->GetRowIndex() == CurrentRowIndex)
117     Возвращает false
121 Возвращает true
```

<a id="sym-1467752"></a>

## UE::MovieScene::FEvaluationTreePopulationRules::PopulateNearestSection

Source/Runtime/MovieScene/Private/Compilation/MovieSceneEvaluationTreePopulationRules.cpp, строка 133 · function

```
void UE::MovieScene::FEvaluationTreePopulationRules::PopulateNearestSection(TArrayView<UMovieSceneSection * const> Sections,TMovieSceneEvaluationTree<FMovieSceneTrackEvaluationData> & OutTree)
```

AST · строки 133–180

```
135 Если (OutTree.IsEmpty())
137   Завершает вызов без значения
141 Объявляет — TArray<TTuple<TRange<FFrameNumber>, FMovieSceneTrackEvaluationData>> RangesToInsert;
143 Цикл — for (FMovieSceneEvaluationTreeRangeIterator It(OutTree); It; ++It)
145   Объявляет — const bool bContainsSection = OutTree.GetAllData(It.Node()).IsValid();
146   Если (!bContainsSection)
148     Объявляет — FFrameNumber ForcedTime;
150     Объявляет — FMovieSceneEvaluationTreeRangeIterator NodeToCopy = It.Next();
151     Если (!NodeToCopy)
153       Записывает в NodeToCopy значение It.Previous()
154       Записывает в ForcedTime значение UE::MovieScene::DiscreteExclusiveUpper(NodeToCopy.Range())
156     Иначе
158       Записывает в ForcedTime значение UE::MovieScene::DiscreteInclusiveLower(NodeToCopy.Range())
161     Если (NodeToCopy)
163       Объявляет — TMovieSceneEvaluationTreeDataIterator<FMovieSceneTrackEvaluationData> DataIt = OutTree.GetAllData(NodeToCopy.Node());
164       Цикл с условием — while (DataIt)
166         Объявляет — FMovieSceneTrackEvaluationData DataItCopy = *DataIt;
167         Записывает в DataItCopy.ForcedTime значение ForcedTime
169         Вызывает RangesToInsert.Add(MakeTuple(It.Range(), DataItCopy))
170         Операция — ++DataIt
176 Перебор — for (const TTuple<TRange<FFrameNumber>, FMovieSceneTrackEvaluationData>& Pair : RangesToInsert)
178   Вызывает OutTree.Add(Pair.Get<0>(), Pair.Get<1>())
```

<a id="sym-1467753"></a>

## FMovieSceneAdditiveCameraTrackBlender::SortByStartTime

Source/Runtime/MovieScene/Private/Compilation/MovieSceneSegmentCompiler.cpp, строка 8 · function

```
bool FMovieSceneAdditiveCameraTrackBlender::SortByStartTime(const FMovieSceneSectionData & A,const FMovieSceneSectionData & B)
```

AST · строки 8–11

```
10 Возвращает TRangeBound<FFrameNumber>::MinLower(A.Section->GetRange().GetLowerBound(), B.Section->GetRange().GetLowerBound()) == A.Section->GetRange().GetLowerBound()
```

<a id="sym-1467754"></a>

## UMovieSceneCondition::EvaluateCondition

Source/Runtime/MovieScene/Private/Conditions/MovieSceneCondition.cpp, строка 9 · function

```
bool UMovieSceneCondition::EvaluateCondition(FGuid BindingGuid,FMovieSceneSequenceID SequenceID,TSharedRef<const UE::MovieScene::FSharedPlaybackState> SharedPlaybackState) const
```

AST с фрагментами · строки 9–25

```
12 Ветка препроцессора — #if WITH_EDITORONLY_DATA
13   Если (bEditorForceTrue)
15     Возвращает true
17   Фрагмент с неоднозначным синтаксисом — else
20 Объявляет — bool bConditionResult = EvaluateConditionInternal(BindingGuid, SequenceID, SharedPlaybackState);
22 Возвращает bInvert ? !bConditionResult : bConditionResult
```

<a id="sym-1467755"></a>

## UMovieSceneCondition::ComputeCacheKey

Source/Runtime/MovieScene/Private/Conditions/MovieSceneCondition.cpp, строка 27 · function

```
uint32 UMovieSceneCondition::ComputeCacheKey(FGuid BindingGuid,FMovieSceneSequenceID SequenceID,TSharedRef<const UE::MovieScene::FSharedPlaybackState> SharedPlaybackState,UObject * EntityOwner) const
```

AST · строки 27–44

```
31 Объявляет — uint32 HashResult = GetTypeHash(this);
33 Объявляет — EMovieSceneConditionScope Scope = GetScopeInternal();
34 Если (Scope == EMovieSceneConditionScope::Binding)
36   Записывает в HashResult значение HashCombineFast(HashCombineFast(HashResult, GetTypeHash(BindingGuid)), GetTypeHash(SequenceID))
38 Иначе
38   Если (Scope == EMovieSceneConditionScope::OwnerObject && EntityOwner != nullptr)
40     Записывает в HashResult значение HashCombineFast(HashResult, GetTypeHash(EntityOwner))
43 Возвращает HashResult
```

<a id="sym-1467756"></a>

## UMovieSceneCondition::EvaluateConditionInternal

Source/Runtime/MovieScene/Private/Conditions/MovieSceneCondition.cpp, строка 46 · function

```
bool UMovieSceneCondition::EvaluateConditionInternal(FGuid BindingGuid,FMovieSceneSequenceID SequenceID,TSharedRef<const UE::MovieScene::FSharedPlaybackState> SharedPlaybackState) const
```

AST · строки 46–54

```
48 Объявляет — TArray<TObjectPtr<UObject>> BoundObjects;
49 Вызывает Algo::Transform(SharedPlaybackState->FindBoundObjects(BindingGuid, SequenceID), BoundObjects, [](const TWeakObjectPtr<> BoundObject) { return BoundObject.Get(); })
51 Объявляет — FMovieSceneConditionContext ConditionContext{ SharedPlaybackState->GetPlaybackContext(), FMovieSceneBindingProxy(BindingGuid, SharedPlaybackState->GetSequence(SequenceID)), BoundObjects};
53 Возвращает BP_EvaluateCondition(ConditionContext)
```

<a id="sym-1467757"></a>

## UMovieSceneCondition::EvaluateConditionInternal::__anone2600d6e0102

Source/Runtime/MovieScene/Private/Conditions/MovieSceneCondition.cpp, строка 49 · function

```
UMovieSceneCondition::EvaluateConditionInternal::__anone2600d6e0102(const TWeakObjectPtr<> BoundObject)
```

Лямбда AST · строки 49–49

```
49 Захват лямбды — []
49 Возвращает BoundObject.Get()
```

<a id="sym-1467758"></a>

## UMovieSceneCondition::BP_GetScope_Implementation

Source/Runtime/MovieScene/Private/Conditions/MovieSceneCondition.cpp, строка 56 · function

```
EMovieSceneConditionScope UMovieSceneCondition::BP_GetScope_Implementation() const
```

AST · строки 56–59

```
58 Возвращает EMovieSceneConditionScope::Global
```

<a id="sym-1467759"></a>

## UMovieSceneCondition::GetScopeInternal

Source/Runtime/MovieScene/Private/Conditions/MovieSceneCondition.cpp, строка 61 · function

```
EMovieSceneConditionScope UMovieSceneCondition::GetScopeInternal() const
```

Возвращает результат BP_GetScope без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–64

```
63 Возвращает BP_GetScope()
```

<a id="sym-1467760"></a>

## UMovieSceneCondition::BP_GetCheckFrequency_Implementation

Source/Runtime/MovieScene/Private/Conditions/MovieSceneCondition.cpp, строка 66 · function

```
EMovieSceneConditionCheckFrequency UMovieSceneCondition::BP_GetCheckFrequency_Implementation() const
```

AST · строки 66–69

```
68 Возвращает EMovieSceneConditionCheckFrequency::Once
```

<a id="sym-1467761"></a>

## UMovieSceneCondition::GetCheckFrequencyInternal

Source/Runtime/MovieScene/Private/Conditions/MovieSceneCondition.cpp, строка 71 · function

```
EMovieSceneConditionCheckFrequency UMovieSceneCondition::GetCheckFrequencyInternal() const
```

Возвращает результат BP_GetCheckFrequency без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–74

```
73 Возвращает BP_GetCheckFrequency()
```

<a id="sym-1467762"></a>

## UMovieSceneCondition::CanCacheResult

Source/Runtime/MovieScene/Private/Conditions/MovieSceneCondition.cpp, строка 76 · function

```
bool UMovieSceneCondition::CanCacheResult(TSharedRef<const UE::MovieScene::FSharedPlaybackState> SharedPlaybackState) const
```

AST · строки 76–94

```
78 Ветка препроцессора — #if WITH_EDITOR
81   Если (UObject* Context = SharedPlaybackState->GetPlaybackContext())
83     Если (UWorld* World = Context->GetWorld())
85       Если (World->IsEditorWorld() && !World->IsPlayInEditor())
87         Возвращает false
93 Возвращает GetCheckFrequencyInternal() != EMovieSceneConditionCheckFrequency::OnTick
```

<a id="sym-1467763"></a>

## UMovieSceneCondition::GetConditionScope

Source/Runtime/MovieScene/Private/Conditions/MovieSceneCondition.cpp, строка 96 · function

```
EMovieSceneConditionScope UMovieSceneCondition::GetConditionScope() const
```

Возвращает результат GetScopeInternal без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–99

```
98 Возвращает GetScopeInternal()
```

<a id="sym-1467764"></a>

## UMovieSceneGroupCondition::ComputeCacheKey

Source/Runtime/MovieScene/Private/Conditions/MovieSceneGroupCondition.cpp, строка 12 · function

```
uint32 UMovieSceneGroupCondition::ComputeCacheKey(FGuid BindingGuid,FMovieSceneSequenceID SequenceID,TSharedRef<const UE::MovieScene::FSharedPlaybackState> SharedPlaybackState,UObject * EntityOwner) const
```

AST · строки 12–26

```
15 Объявляет — uint32 HashResult = GetTypeHash(this);
17 Перебор — for(const FMovieSceneConditionContainer& SubCondition : SubConditions)
19   Если (SubCondition.Condition)
21     Записывает в HashResult значение HashCombineFast(HashResult, SubCondition.Condition->ComputeCacheKey(BindingGuid, SequenceID, SharedPlaybackState, EntityOwner))
25 Возвращает HashResult
```

<a id="sym-1467765"></a>

## UMovieSceneGroupCondition::EvaluateConditionInternal

Source/Runtime/MovieScene/Private/Conditions/MovieSceneGroupCondition.cpp, строка 28 · function

```
bool UMovieSceneGroupCondition::EvaluateConditionInternal(FGuid BindingGuid,FMovieSceneSequenceID SequenceID,TSharedRef<const UE::MovieScene::FSharedPlaybackState> SharedPlaybackState) const
```

AST · строки 28–66

```
30 Объявляет — bool bResult = (Operator == EMovieSceneGroupConditionOperator::And);
31 Объявляет — UMovieSceneSignedObject* ConditionOwner = GetTypedOuter<UMovieSceneSignedObject>();
32 Перебор — for (const FMovieSceneConditionContainer& ConditionContainer : SubConditions)
34   Если (ConditionContainer.Condition)
37     Объявляет — bool bLocalResult = MovieSceneHelpers::EvaluateSequenceCondition(BindingGuid, SequenceID, ConditionContainer.Condition, ConditionOwner, SharedPlaybackState);
38     Выбор ветви — switch (Operator)
40       Ветка EMovieSceneGroupConditionOperator::And
41         Если (!bLocalResult)
43           Возвращает false
45         Выходит из ближайшего цикла или switch — break;
46       Ветка EMovieSceneGroupConditionOperator::Or
47         Если (bLocalResult)
49           Возвращает true
51         Выходит из ближайшего цикла или switch — break;
52       Ветка EMovieSceneGroupConditionOperator::Xor
53         Если (bLocalResult && !bResult)
55           Записывает в bResult значение true
57         Иначе
57           Если (bLocalResult && bResult)
59             Возвращает false
61         Выходит из ближайшего цикла или switch — break;
65 Возвращает bResult
```

<a id="sym-1467766"></a>

## UMovieSceneGroupCondition::CanCacheResult

Source/Runtime/MovieScene/Private/Conditions/MovieSceneGroupCondition.cpp, строка 68 · function

```
bool UMovieSceneGroupCondition::CanCacheResult(TSharedRef<const UE::MovieScene::FSharedPlaybackState> SharedPlaybackState) const
```

AST · строки 68–71

```
70 Возвращает Algo::AllOf(SubConditions, [SharedPlaybackState](const FMovieSceneConditionContainer& SubCondition) { return !SubCondition.Condition || SubCondition.Condition->CanCacheResult(SharedPlaybackState);})
```

<a id="sym-1467767"></a>

## UMovieSceneGroupCondition::CanCacheResult::__anon6021a2fb0102

Source/Runtime/MovieScene/Private/Conditions/MovieSceneGroupCondition.cpp, строка 70 · function

```
UMovieSceneGroupCondition::CanCacheResult::__anon6021a2fb0102(const FMovieSceneConditionContainer& SubCondition)
```

Лямбда AST · строки 70–70

```
70 Захват лямбды — [SharedPlaybackState]
70 Возвращает !SubCondition.Condition || SubCondition.Condition->CanCacheResult(SharedPlaybackState)
```

<a id="sym-1467768"></a>

## FMovieSceneDecorationContainer::FindDecoration

Source/Runtime/MovieScene/Private/Decorations/MovieSceneDecorationContainer.cpp, строка 12 · function

```
UObject * FMovieSceneDecorationContainer::FindDecoration(const TSubclassOf<UObject> & InClass) const
```

AST · строки 12–26

```
14 Если (UClass* Class = InClass.Get())
17   Перебор — for (UObject* Decoration : Decorations)
19     Если (Decoration && Decoration->IsA(Class))
21       Возвращает Decoration
25 Возвращает nullptr
```

<a id="sym-1467769"></a>

## FMovieSceneDecorationContainer::AddDecoration

Source/Runtime/MovieScene/Private/Decorations/MovieSceneDecorationContainer.cpp, строка 28 · function

```
void FMovieSceneDecorationContainer::AddDecoration(UObject * InDecoration,UObject * Outer,TFunctionRef<void (UObject *)> Event)
```

AST · строки 28–44

```
30 Вызывает check(InDecoration && Outer)
32 Если (!ensureMsgf(FindDecoration(InDecoration->GetClass()) == nullptr, TEXT("Attempting to add a decoration when one of the same type already exists. This request will be ignored.")))
34   Завершает вызов без значения
37 Если (!ensureMsgf(InDecoration->IsIn(Outer->GetOutermost()), TEXT("Attempting to add a decoration from a different pacakge - this is not allowed.")))
39   Завершает вызов без значения
42 Вызывает Decorations.Add(InDecoration)
43 Вызывает Event(InDecoration)
```

<a id="sym-1467770"></a>

## FMovieSceneDecorationContainer::GetOrCreateDecoration

Source/Runtime/MovieScene/Private/Decorations/MovieSceneDecorationContainer.cpp, строка 46 · function

```
UObject * FMovieSceneDecorationContainer::GetOrCreateDecoration(const TSubclassOf<UObject> & InClass,UObject * Outer,TFunctionRef<void (UObject *)> Event)
```

AST · строки 46–56

```
48 Объявляет — UObject* Found = FindDecoration(InClass);
49 Если (!Found)
51   Записывает в Found значение NewObject<UObject>(Outer, InClass, NAME_None, RF_Transactional)
52   Вызывает Decorations.Add(Found)
53   Вызывает Event(Found)
55 Возвращает Found
```

<a id="sym-1467771"></a>

## FMovieSceneDecorationContainer::RemoveDecoration

Source/Runtime/MovieScene/Private/Decorations/MovieSceneDecorationContainer.cpp, строка 58 · function

```
void FMovieSceneDecorationContainer::RemoveDecoration(const TSubclassOf<UObject> & InClass,TFunctionRef<void (UObject *)> Event)
```

AST · строки 58–71

```
60 Если (UClass* Class = InClass.Get())
62   Цикл — for (int32 Index = Decorations.Num()-1; Index >= 0; --Index)
64     Если (Decorations[Index] && Decorations[Index]->IsA(Class))
66       Вызывает Event(Decorations[Index])
67       Вызывает Decorations.RemoveAtSwap(Index)
```

<a id="sym-1467772"></a>

## FMovieSceneDecorationContainer::GetDecorations

Source/Runtime/MovieScene/Private/Decorations/MovieSceneDecorationContainer.cpp, строка 73 · function

```
TArrayView<const TObjectPtr<UObject>> FMovieSceneDecorationContainer::GetDecorations() const
```

AST · строки 73–76

```
75 Возвращает Decorations
```

<a id="sym-1467773"></a>

## UMovieSceneDecorationContainerObject::Serialize

Source/Runtime/MovieScene/Private/Decorations/MovieSceneDecorationContainer.cpp, строка 78 · function

```
void UMovieSceneDecorationContainerObject::Serialize(FArchive & Ar)
```

AST · строки 78–90

```
80 Вызывает Super::Serialize(Ar)
83 Вызывает Decorations.RemoveNulls()
86 Если (Ar.IsLoading())
88   Вызывает DisabledDecorations.Remove(nullptr)
```

<a id="sym-1467774"></a>

## UMovieSceneDecorationContainerObject::AddDecoration

Source/Runtime/MovieScene/Private/Decorations/MovieSceneDecorationContainer.cpp, строка 92 · function

```
void UMovieSceneDecorationContainerObject::AddDecoration(UObject * InDecoration)
```

AST · строки 92–98

```
94 Вызывает Decorations.AddDecoration(InDecoration, this, [this](UObject* Decoration){ this->OnDecorationAdded(Decoration); })
97 Вызывает MarkAsChanged()
```

<a id="sym-1467775"></a>

## UMovieSceneDecorationContainerObject::AddDecoration::__anon2daefeb30102

Source/Runtime/MovieScene/Private/Decorations/MovieSceneDecorationContainer.cpp, строка 94 · function

```
UMovieSceneDecorationContainerObject::AddDecoration::__anon2daefeb30102(UObject* Decoration)
```

Лямбда AST · строки 94–96

```
94 Захват лямбды — [this]
95 Вызывает this->OnDecorationAdded(Decoration)
```

<a id="sym-1467776"></a>

## UMovieSceneDecorationContainerObject::GetOrCreateDecoration

Source/Runtime/MovieScene/Private/Decorations/MovieSceneDecorationContainer.cpp, строка 100 · function

```
UObject * UMovieSceneDecorationContainerObject::GetOrCreateDecoration(const TSubclassOf<UObject> & InClass)
```

AST · строки 100–107

```
102 Объявляет — UObject* Result = Decorations.GetOrCreateDecoration(InClass, this, [this](UObject* Decoration){ this->OnDecorationAdded(Decoration); });
105 Вызывает MarkAsChanged()
106 Возвращает Result
```

<a id="sym-1467777"></a>

## UMovieSceneDecorationContainerObject::GetOrCreateDecoration::__anon2daefeb30202

Source/Runtime/MovieScene/Private/Decorations/MovieSceneDecorationContainer.cpp, строка 102 · function

```
UMovieSceneDecorationContainerObject::GetOrCreateDecoration::__anon2daefeb30202(UObject* Decoration)
```

Лямбда AST · строки 102–104

```
102 Захват лямбды — [this]
103 Вызывает this->OnDecorationAdded(Decoration)
```

<a id="sym-1467778"></a>

## UMovieSceneDecorationContainerObject::RemoveDecoration

Source/Runtime/MovieScene/Private/Decorations/MovieSceneDecorationContainer.cpp, строка 109 · function

```
void UMovieSceneDecorationContainerObject::RemoveDecoration(const TSubclassOf<UObject> & InClass)
```

AST · строки 109–117

```
111 Вызывает Decorations.RemoveDecoration(InClass, [this](UObject* Decoration){ MutedDecorations.Remove(Decoration); DisabledDecorations.Remove(Decoration); this->OnDecorationRemoved(Decoration); })
116 Вызывает MarkAsChanged()
```

<a id="sym-1467779"></a>

## UMovieSceneDecorationContainerObject::RemoveDecoration::__anon2daefeb30302

Source/Runtime/MovieScene/Private/Decorations/MovieSceneDecorationContainer.cpp, строка 111 · function

```
UMovieSceneDecorationContainerObject::RemoveDecoration::__anon2daefeb30302(UObject* Decoration)
```

Лямбда AST · строки 111–115

```
111 Захват лямбды — [this]
112 Вызывает MutedDecorations.Remove(Decoration)
113 Вызывает DisabledDecorations.Remove(Decoration)
114 Вызывает this->OnDecorationRemoved(Decoration)
```

<a id="sym-1467780"></a>

## UMovieSceneDecorationContainerObject::IsDecorationMuted

Source/Runtime/MovieScene/Private/Decorations/MovieSceneDecorationContainer.cpp, строка 119 · function

```
bool UMovieSceneDecorationContainerObject::IsDecorationMuted(const UObject * Decoration) const
```

Возвращает результат MutedDecorations.Contains с аргументами Decoration. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 119–122

```
121 Возвращает MutedDecorations.Contains(Decoration)
```

<a id="sym-1467781"></a>

## UMovieSceneDecorationContainerObject::SetDecorationMuted

Source/Runtime/MovieScene/Private/Decorations/MovieSceneDecorationContainer.cpp, строка 124 · function

```
void UMovieSceneDecorationContainerObject::SetDecorationMuted(UObject * Decoration,bool bMuted)
```

AST · строки 124–140

```
126 Если (bMuted)
128   Если (MutedDecorations.Add(Decoration).IsValidId())
130     Вызывает MarkAsChanged()
133 Иначе
135   Если (MutedDecorations.Remove(Decoration) > 0)
137     Вызывает MarkAsChanged()
```

<a id="sym-1467782"></a>

## UMovieSceneDecorationContainerObject::IsDecorationDisabled

Source/Runtime/MovieScene/Private/Decorations/MovieSceneDecorationContainer.cpp, строка 142 · function

```
bool UMovieSceneDecorationContainerObject::IsDecorationDisabled(const UObject * Decoration) const
```

Возвращает результат DisabledDecorations.Contains с аргументами Decoration. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 142–145

```
144 Возвращает DisabledDecorations.Contains(Decoration)
```

<a id="sym-1467783"></a>

## UMovieSceneDecorationContainerObject::SetDecorationDisabled

Source/Runtime/MovieScene/Private/Decorations/MovieSceneDecorationContainer.cpp, строка 147 · function

```
void UMovieSceneDecorationContainerObject::SetDecorationDisabled(UObject * Decoration,bool bDisabled)
```

AST · строки 147–167

```
149 Объявляет — const bool bCurrentlyDisabled = DisabledDecorations.Contains(Decoration);
150 Если (bDisabled == bCurrentlyDisabled)
152   Завершает вызов без значения
155 Вызывает Modify()
157 Если (bDisabled)
159   Вызывает DisabledDecorations.Add(Decoration)
161 Иначе
163   Вызывает DisabledDecorations.Remove(Decoration)
166 Вызывает MarkAsChanged()
```

<a id="sym-1467784"></a>

## UMovieSceneDecorationContainerObject::IsDecorationActive

Source/Runtime/MovieScene/Private/Decorations/MovieSceneDecorationContainer.cpp, строка 169 · function

```
bool UMovieSceneDecorationContainerObject::IsDecorationActive(const UObject * Decoration) const
```

AST · строки 169–172

```
171 Возвращает !IsDecorationMuted(Decoration) && !IsDecorationDisabled(Decoration)
```

<a id="sym-1467785"></a>

## UMovieSceneDecorationContainerObject::GetActiveDecorations

Source/Runtime/MovieScene/Private/Decorations/MovieSceneDecorationContainer.cpp, строка 174 · function

```
TArray<UObject * > UMovieSceneDecorationContainerObject::GetActiveDecorations() const
```

AST · строки 174–185

```
176 Объявляет — TArray<UObject*> Result;
177 Перебор — for (const TObjectPtr<UObject>& Decoration : Decorations.GetDecorations())
179   Если (Decoration && IsDecorationActive(Decoration))
181     Вызывает Result.Add(Decoration)
184 Возвращает Result
```

<a id="sym-1467786"></a>

## UMovieSceneLanguagePreviewDecoration::FindLocalizedAsset

Source/Runtime/MovieScene/Private/Decorations/MovieSceneLanguagePreviewDecoration.cpp, строка 11 · function

```
UObject * UMovieSceneLanguagePreviewDecoration::FindLocalizedAsset(UObject * InUnlocalizedAsset,const UMovieSceneSection * Section)
```

AST · строки 11–31

```
13 Вызывает check(Section)
15 Ветка препроцессора — #if WITH_EDITORONLY_DATA
17   Если (InUnlocalizedAsset != nullptr)
20     Объявляет — UMovieSceneLanguagePreviewDecoration* This = Section->GetTypedOuter<UMovieScene>()->FindDecoration<UMovieSceneLanguagePreviewDecoration>();
21     Если (This)
23       Возвращает This->FindLocalizedAsset(InUnlocalizedAsset)
30 Возвращает InUnlocalizedAsset
```

<a id="sym-1467787"></a>

## UMovieSceneLanguagePreviewDecoration::FindLocalizedAsset

Source/Runtime/MovieScene/Private/Decorations/MovieSceneLanguagePreviewDecoration.cpp, строка 33 · function

```
UObject * UMovieSceneLanguagePreviewDecoration::FindLocalizedAsset(UObject * InUnlocalizedAsset) const
```

AST · строки 33–56

```
36 Ветка препроцессора — #if WITH_EDITORONLY_DATA
39   Если (InUnlocalizedAsset != nullptr && PreviewLanguage.Len() != 0)
41     Объявляет — FString LocalizedPackageName = FPackageName::GetLocalizedPackagePath(InUnlocalizedAsset->GetOutermost()->GetPathName(), PreviewLanguage);
42     Если (LocalizedPackageName.Len() != 0)
45       Объявляет — UObject* LocalizedAsset = LoadObject<UObject>(nullptr, *FString(LocalizedPackageName + TEXT(".") + InUnlocalizedAsset->GetName()));
46       Если (LocalizedAsset)
48         Возвращает LocalizedAsset
55 Возвращает InUnlocalizedAsset
```

<a id="sym-1467788"></a>

## UMovieSceneMuteSoloDecoration::UMovieSceneMuteSoloDecoration

Source/Runtime/MovieScene/Private/Decorations/MovieSceneMuteSoloDecoration.cpp, строка 7 · function

```
UMovieSceneMuteSoloDecoration::UMovieSceneMuteSoloDecoration()
```

Передаёт управление SetFlags с аргументами RF_Transient. Сам вызов записан как отдельная инструкция.

AST · строки 7–11

```
10 Вызывает SetFlags(RF_Transient)
```

<a id="sym-1467789"></a>

## UMovieSceneScalingAnchors::UMovieSceneScalingAnchors

Source/Runtime/MovieScene/Private/Decorations/MovieSceneScalingAnchors.cpp, строка 21 · function

```
UMovieSceneScalingAnchors::UMovieSceneScalingAnchors()
```

AST · строки 21–23

```
22 Пустое тело функции.
```

<a id="sym-1467790"></a>

## UMovieSceneScalingAnchors::Serialize

Source/Runtime/MovieScene/Private/Decorations/MovieSceneScalingAnchors.cpp, строка 25 · function

```
void UMovieSceneScalingAnchors::Serialize(FArchive & Ar)
```

AST · строки 25–34

```
27 Вызывает Super::Serialize(Ar)
29 Если (Ar.IsLoading())
32   Вызывает ScalingDrivers.Remove(nullptr)
```

<a id="sym-1467791"></a>

## UMovieSceneScalingAnchors::OnDecorationAdded

Source/Runtime/MovieScene/Private/Decorations/MovieSceneScalingAnchors.cpp, строка 36 · function

```
void UMovieSceneScalingAnchors::OnDecorationAdded(UMovieScene * MovieScene)
```

AST · строки 36–46

```
38 Объявляет — UMovieSceneTimeWarpDecoration* TimeWarp = MovieScene->GetOrCreateDecoration<UMovieSceneTimeWarpDecoration>();
39 Вызывает TimeWarp->AddTimeWarpSource(this)
41 Ветка препроцессора — #if 0
43   Объявляет — UMovieSceneTimeWarpRegistryDecoration* TimewarpRegistry = MovieScene->GetOrCreateDecoration<UMovieSceneTimeWarpRegistryDecoration>();
44   Вызывает TimewarpRegistry->SetDefaultTimeWarp(this)
```

<a id="sym-1467792"></a>

## UMovieSceneScalingAnchors::OnDecorationRemoved

Source/Runtime/MovieScene/Private/Decorations/MovieSceneScalingAnchors.cpp, строка 48 · function

```
void UMovieSceneScalingAnchors::OnDecorationRemoved()
```

AST · строки 48–76

```
50 Объявляет — UMovieScene* MovieScene = GetTypedOuter<UMovieScene>();
51 Если (!MovieScene)
53   Завершает вызов без значения
56 Если (UMovieSceneTimeWarpDecoration* TimeWarp = MovieScene->FindDecoration<UMovieSceneTimeWarpDecoration>())
58   Вызывает TimeWarp->RemoveTimeWarpSource(this)
60   Если (!TimeWarp->HasAnySources())
62     Вызывает MovieScene->RemoveDecoration<UMovieSceneTimeWarpDecoration>()
65 Ветка препроцессора — #if 0
66   Если (UMovieSceneTimeWarpRegistryDecoration* TimeWarp = MovieScene->FindDecoration<UMovieSceneTimeWarpRegistryDecoration>())
68     Вызывает TimeWarp->SetDefaultTimeWarp(nullptr)
70     Если (!TimeWarp->HasAnySources())
72       Вызывает MovieScene->RemoveDecoration<UMovieSceneTimeWarpDecoration>()
```

<a id="sym-1467793"></a>

## UMovieSceneScalingAnchors::ResetScaling

Source/Runtime/MovieScene/Private/Decorations/MovieSceneScalingAnchors.cpp, строка 78 · function

```
void UMovieSceneScalingAnchors::ResetScaling()
```

AST · строки 78–83

```
80 Вызывает PlayRate.Reset()
81 Записывает в bUpToDate значение false
82 Записывает в bPlayRateCurveIsUpToDate значение false
```

<a id="sym-1467794"></a>

## UMovieSceneScalingAnchors::GenerateTimeWarpTransform

Source/Runtime/MovieScene/Private/Decorations/MovieSceneScalingAnchors.cpp, строка 85 · function

```
FMovieSceneNestedSequenceTransform UMovieSceneScalingAnchors::GenerateTimeWarpTransform()
```

AST · строки 85–88

```
87 Возвращает FMovieSceneNestedSequenceTransform(0, FMovieSceneTimeWarpVariant(this))
```

<a id="sym-1467795"></a>

## UMovieSceneScalingAnchors::IsTimeWarpActive

Source/Runtime/MovieScene/Private/Decorations/MovieSceneScalingAnchors.cpp, строка 90 · function

```
bool UMovieSceneScalingAnchors::IsTimeWarpActive() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 90–93

```
92 Возвращает true
```

<a id="sym-1467796"></a>

## UMovieSceneScalingAnchors::SetIsTimeWarpActive

Source/Runtime/MovieScene/Private/Decorations/MovieSceneScalingAnchors.cpp, строка 95 · function

```
void UMovieSceneScalingAnchors::SetIsTimeWarpActive(bool bInActive)
```

AST · строки 95–98

```
96 Пустое тело функции.
```

<a id="sym-1467797"></a>

## UMovieSceneScalingAnchors::GetTimeWarpSortOrder

Source/Runtime/MovieScene/Private/Decorations/MovieSceneScalingAnchors.cpp, строка 100 · function

```
int32 UMovieSceneScalingAnchors::GetTimeWarpSortOrder() const
```

AST · строки 100–103

```
102 Возвращает MIN_int32
```

<a id="sym-1467798"></a>

## UMovieSceneScalingAnchors::AddScalingDriver

Source/Runtime/MovieScene/Private/Decorations/MovieSceneScalingAnchors.cpp, строка 105 · function

```
void UMovieSceneScalingAnchors::AddScalingDriver(TScriptInterface<IMovieSceneScalingDriver> InDriver)
```

AST · строки 105–109

```
107 Вызывает ScalingDrivers.AddUnique(InDriver)
108 Вызывает ResetScaling()
```

<a id="sym-1467799"></a>

## UMovieSceneScalingAnchors::RemoveScalingDriver

Source/Runtime/MovieScene/Private/Decorations/MovieSceneScalingAnchors.cpp, строка 111 · function

```
void UMovieSceneScalingAnchors::RemoveScalingDriver(TScriptInterface<IMovieSceneScalingDriver> InDriver)
```

AST · строки 111–115

```
113 Вызывает ScalingDrivers.Remove(InDriver)
114 Вызывает ResetScaling()
```

<a id="sym-1467800"></a>

## UMovieSceneScalingAnchors::HasAnyScalingDrivers

Source/Runtime/MovieScene/Private/Decorations/MovieSceneScalingAnchors.cpp, строка 117 · function

```
bool UMovieSceneScalingAnchors::HasAnyScalingDrivers() const
```

AST · строки 117–120

```
119 Возвращает !ScalingDrivers.IsEmpty()
```

<a id="sym-1467801"></a>

## UMovieSceneScalingAnchors::GetOrCreateScalingGroup

Source/Runtime/MovieScene/Private/Decorations/MovieSceneScalingAnchors.cpp, строка 122 · function

```
FMovieSceneAnchorsScalingGroup & UMovieSceneScalingAnchors::GetOrCreateScalingGroup(const FGuid & Guid)
```

Возвращает результат ScalingGroups.FindOrAdd с аргументами Guid. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 122–125

```
124 Возвращает ScalingGroups.FindOrAdd(Guid)
```

<a id="sym-1467802"></a>

## UMovieSceneScalingAnchors::FindScalingGroup

Source/Runtime/MovieScene/Private/Decorations/MovieSceneScalingAnchors.cpp, строка 127 · function

```
FMovieSceneAnchorsScalingGroup * UMovieSceneScalingAnchors::FindScalingGroup(const FGuid & Guid)
```

Возвращает результат ScalingGroups.Find с аргументами Guid. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 127–130

```
129 Возвращает ScalingGroups.Find(Guid)
```

<a id="sym-1467803"></a>

## UMovieSceneScalingAnchors::GetInitialAnchors

Source/Runtime/MovieScene/Private/Decorations/MovieSceneScalingAnchors.cpp, строка 132 · function

```
const TMap<FGuid,FMovieSceneScalingAnchor> & UMovieSceneScalingAnchors::GetInitialAnchors() const
```

Границы Ctags · строки 132–135

```
134 Возвращает InitialAnchors
```

<a id="sym-1467804"></a>

## UMovieSceneScalingAnchors::GetCurrentAnchors

Source/Runtime/MovieScene/Private/Decorations/MovieSceneScalingAnchors.cpp, строка 137 · function

```
const TMap<FGuid,FMovieSceneScalingAnchor> & UMovieSceneScalingAnchors::GetCurrentAnchors() const
```

Границы Ctags · строки 137–140

```
139 Возвращает CurrentAnchors
```

<a id="sym-1467805"></a>

## UMovieSceneScalingAnchors::RemoveScalingGroup

Source/Runtime/MovieScene/Private/Decorations/MovieSceneScalingAnchors.cpp, строка 142 · function

```
void UMovieSceneScalingAnchors::RemoveScalingGroup(const FGuid & Guid)
```

Передаёт управление ScalingGroups.Remove с аргументами Guid. Сам вызов записан как отдельная инструкция.

AST · строки 142–145

```
144 Вызывает ScalingGroups.Remove(Guid)
```

<a id="sym-1467806"></a>

## UMovieSceneScalingAnchors::GetScalingGroups

Source/Runtime/MovieScene/Private/Decorations/MovieSceneScalingAnchors.cpp, строка 147 · function

```
const TMap<FGuid,FMovieSceneAnchorsScalingGroup> & UMovieSceneScalingAnchors::GetScalingGroups() const
```

Границы Ctags · строки 147–150

```
149 Возвращает ScalingGroups
```

<a id="sym-1467807"></a>

## UMovieSceneScalingAnchors::OnPreDecorationCompiled

Source/Runtime/MovieScene/Private/Decorations/MovieSceneScalingAnchors.cpp, строка 152 · function

```
void UMovieSceneScalingAnchors::OnPreDecorationCompiled()
```

AST · строки 152–162

```
154 Вызывает InitialAnchors.Reset()
156 Перебор — for (TScriptInterface<IMovieSceneScalingDriver> Source : ScalingDrivers)
158   Вызывает Source->PopulateInitialAnchors(InitialAnchors)
161 Вызывает ResetScaling()
```

<a id="sym-1467808"></a>

## UMovieSceneScalingAnchors::PopulateChannelProxy

Source/Runtime/MovieScene/Private/Decorations/MovieSceneScalingAnchors.cpp, строка 164 · function

```
EMovieSceneChannelProxyType UMovieSceneScalingAnchors::PopulateChannelProxy(FMovieSceneChannelProxyData & OutProxyData,EAllowTopLevelChannels AllowTopLevel)
```

AST · строки 164–183

```
166 Ветка препроцессора — #if WITH_EDITOR
167   Объявляет — UMovieScene* MovieScene = GetTypedOuter<UMovieScene>();
169   Объявляет — FMovieSceneChannelMetaData ChannelMetaData;
170   Записывает в ChannelMetaData.Name значение "Anchors"
171   Записывает в ChannelMetaData.bCanCollapseToTrack значение (AllowTopLevel == EAllowTopLevelChannels::Yes)
172   Записывает в ChannelMetaData.DisplayText значение NSLOCTEXT("MovieSceneScalingAnchors", "Anchors_Label", "Anchors")
173   Записывает в ChannelMetaData.WeakOwningObject значение this
174   Записывает в ChannelMetaData.bRelativeToSection значение true
176   Вызывает OutProxyData.Add(PlayRate, ChannelMetaData)
178   Ветка препроцессора — #else
179     Вызывает OutProxyData.Add(PlayRate)
182 Возвращает EMovieSceneChannelProxyType::Static
```

<a id="sym-1467809"></a>

## UMovieSceneScalingAnchors::DeleteChannel

Source/Runtime/MovieScene/Private/Decorations/MovieSceneScalingAnchors.cpp, строка 185 · function

```
bool UMovieSceneScalingAnchors::DeleteChannel(FMovieSceneTimeWarpVariant & OutVariant,FName ChannelName)
```

AST · строки 185–193

```
187 Если (ChannelName == "PlayRate")
189   Вызывает OutVariant.Set(1.0)
190   Возвращает true
192 Возвращает false
```

<a id="sym-1467810"></a>

## UMovieSceneScalingAnchors::UpdateCurve

Source/Runtime/MovieScene/Private/Decorations/MovieSceneScalingAnchors.cpp, строка 195 · function

```
void UMovieSceneScalingAnchors::UpdateCurve(UMovieScenePlayRateCurve * Curve) const
```

AST · строки 195–399

```
197 Если (bPlayRateCurveIsUpToDate)
199   Завершает вызов без значения
202 Записывает в bPlayRateCurveIsUpToDate значение true
204 Записывает в Curve->bUpToDate значение false
205 Вызывает Curve->PlayRate.Reset()
207 Объявляет — FFrameNumber PlaybackStart = UE::MovieScene::DiscreteInclusiveLower(GetTypedOuter<UMovieScene>()->GetPlaybackRange());
209 Записывает в Curve->AnchorMode значение EMovieScenePlayRateCurveAnchorMode::Manual
210 Записывает в Curve->PlaybackStartFrame значение 0
212 Вызывает CurrentAnchors.Reset()
214 Перебор — for (TScriptInterface<IMovieSceneScalingDriver> Source : ScalingDrivers)
216   Вызывает Source->PopulateAnchors(CurrentAnchors)
219 Если (CurrentAnchors.Num() == 0)
221   Вызывает Curve->PlayRate.SetDefault(1.0)
222   Завершает вызов без значения
225 Операция — struct FSort { bool operator()(const TPair<FGuid, FMovieSceneScalingAnchor>& A, const TPair<FGuid, FMovieSceneScalingAnchor>& B) const { return A.Get<1>().Position < B.Get<1>().Position; } }
234 Операция — struct FScaledAnchor { FGuid ID; FMovieSceneScalingAnchor InitialAnchor; FMovieSceneScalingAnchor CurrentAnchor; FMovieSceneScalingAnchor ScaledAnchor; }
241 Объявляет — TArray<FScaledAnchor> SortedAnchors;
242 Перебор — for (TPair<FGuid, FMovieSceneScalingAnchor> Pair : InitialAnchors)
244   Если (FMovieSceneScalingAnchor* NewAnchor = CurrentAnchors.Find(Pair.Key))
247     Объявляет — int32 Index = Algo::LowerBoundBy(SortedAnchors, Pair.Value.Position, [](FScaledAnchor In) { return In.InitialAnchor.Position; });
248     Вызывает SortedAnchors.Insert(FScaledAnchor{ Pair.Key, Pair.Value, *NewAnchor, Pair.Value }, Index)
253 Объявляет — FFrameNumber KeyTime = 0;
255 Объявляет — FFrameNumber CumulativeScaleOffset = 0;
257 Объявляет — TOptional<FFrameNumber> LastAnchorPosition;
259 Объявляет — TOptional<FFrameNumber> LastAnchorInitialPosition;
262 Вызывает Curve->PlayRate.AddConstantKey(SortedAnchors[0].ScaledAnchor.Position - 100, 1.0)
265 Объявляет — TArray<int32> OverlappingIndex;
269 Цикл — for (int32 Index = 0; Index < SortedAnchors.Num(); ++Index)
271   Объявляет — FScaledAnchor& Entry = SortedAnchors[Index];
275   Записывает в Entry.ScaledAnchor.Position значение CumulativeScaleOffset + Entry.CurrentAnchor.Position
276   Записывает в Entry.ScaledAnchor.Duration значение Entry.CurrentAnchor.Duration
279   Обновляет CumulativeScaleOffset операцией += с (Entry.CurrentAnchor.Position - Entry.InitialAnchor.Position)
282   Если (LastAnchorInitialPosition.IsSet() && !FMath::IsNearlyZero(double(Entry.InitialAnchor.Position.Value - LastAnchorInitialPosition->Value)))
284     Объявляет — const double PlayRateToThisAnchor = double(Entry.ScaledAnchor.Position.Value - LastAnchorPosition->Value) / double(Entry.InitialAnchor.Position.Value - LastAnchorInitialPosition->Value);
285     Вызывает Curve->PlayRate.AddConstantKey(KeyTime, PlayRateToThisAnchor)
289   Записывает в KeyTime значение Entry.ScaledAnchor.Position
290   Записывает в LastAnchorPosition значение Entry.ScaledAnchor.Position
291   Записывает в LastAnchorInitialPosition значение Entry.InitialAnchor.Position
294   Вызывает CurrentAnchors.Add(Entry.ID, Entry.ScaledAnchor)
296   Если (Entry.InitialAnchor.Duration <= 0.0 || Entry.CurrentAnchor.Duration <= 0.0)
299     Переходит к следующей итерации — continue;
304   Объявляет — FFrameNumber OverlapBoundary = Entry.ScaledAnchor.Position + Entry.ScaledAnchor.Duration;
305   Объявляет — FFrameNumber InitialOverlapBoundary = Entry.InitialAnchor.Position + Entry.InitialAnchor.Duration;
307   Объявляет — FFrameNumber MaxTime = OverlapBoundary;
308   Объявляет — FFrameNumber InitialMaxTime = InitialOverlapBoundary;
312   Вызывает OverlappingIndex.Reset(1)
313   Вызывает OverlappingIndex.Add(Index)
315   Цикл с условием — while (Index < SortedAnchors.Num()-1 && OverlappingIndex.Num() != 0)
317     Объявляет — const FScaledAnchor& LastOverlap = SortedAnchors[OverlappingIndex.Last()];
321     Цикл — for (int32 NextIndex = Index+1; NextIndex < SortedAnchors.Num(); ++NextIndex, ++Index)
323       Объявляет — FScaledAnchor& NextEntry = SortedAnchors[NextIndex];
325       Если (NextEntry.InitialAnchor.Position >= LastOverlap.InitialAnchor.Position + LastOverlap.InitialAnchor.Duration)
329         Вызывает OverlappingIndex.Pop()
330         Выходит из ближайшего цикла или switch — break;
333       Объявляет — const double DurationScale = double(LastOverlap.ScaledAnchor.Duration) / double(LastOverlap.InitialAnchor.Duration);
336       Объявляет — double NextAnchorPosition = LastOverlap.ScaledAnchor.Position.Value + (NextEntry.CurrentAnchor.Position.Value - LastOverlap.CurrentAnchor.Position.Value) * DurationScale;
337       Записывает в NextEntry.ScaledAnchor.Position значение FMath::RoundToInt32(NextAnchorPosition)
338       Записывает в NextEntry.ScaledAnchor.Duration значение NextEntry.CurrentAnchor.Duration
341       Вызывает CurrentAnchors.Add(NextEntry.ID, NextEntry.ScaledAnchor)
345       Если (NextEntry.ScaledAnchor.Position + NextEntry.ScaledAnchor.Duration > OverlapBoundary)
348         Объявляет — const double OverlapScale = double(InitialOverlapBoundary.Value - LastAnchorInitialPosition->Value) / double(OverlapBoundary.Value - LastAnchorPosition->Value);
349         Вызывает Curve->PlayRate.AddConstantKey(KeyTime, OverlapScale)
352         Записывает в KeyTime значение OverlapBoundary
353         Записывает в LastAnchorPosition значение OverlapBoundary
354         Записывает в LastAnchorInitialPosition значение InitialOverlapBoundary
357         Записывает в OverlapBoundary значение NextEntry.ScaledAnchor.Position + NextEntry.ScaledAnchor.Duration
358         Записывает в InitialOverlapBoundary значение NextEntry.InitialAnchor.Position + NextEntry.InitialAnchor.Duration
361         Записывает в MaxTime значение OverlapBoundary
362         Если (InitialOverlapBoundary > InitialMaxTime)
364           Записывает в InitialMaxTime значение InitialOverlapBoundary
369       Если (NextEntry.CurrentAnchor.Duration > 0)
371         Вызывает OverlappingIndex.Add(NextIndex)
372         Операция — ++Index
373         Выходит из ближайшего цикла или switch — break;
379   Обновляет CumulativeScaleOffset операцией += с (MaxTime - Entry.ScaledAnchor.Position) - (InitialMaxTime - Entry.InitialAnchor.Position)
382   Объявляет — const FFrameNumber InitialRemainingRange = InitialOverlapBoundary - LastAnchorInitialPosition.GetValue();
383   Объявляет — const FFrameNumber RemainingRange = OverlapBoundary - LastAnchorPosition.GetValue();
384   Если (InitialRemainingRange != 0 && RemainingRange != 0)
387     Объявляет — const double OverlapScale = double(InitialRemainingRange.Value) / double(RemainingRange.Value);
388     Вызывает Curve->PlayRate.AddConstantKey(KeyTime, OverlapScale)
391     Записывает в KeyTime значение OverlapBoundary
392     Записывает в LastAnchorPosition значение OverlapBoundary
393     Записывает в LastAnchorInitialPosition значение InitialOverlapBoundary
398 Вызывает Curve->PlayRate.AddConstantKey(*LastAnchorPosition, 1.0)
```

<a id="sym-1467811"></a>

## UMovieSceneScalingAnchors::UpdateCurve::FSort::operator ()

Source/Runtime/MovieScene/Private/Decorations/MovieSceneScalingAnchors.cpp, строка 227 · function

```
bool UMovieSceneScalingAnchors::UpdateCurve::FSort::operator ()(const TPair<FGuid,FMovieSceneScalingAnchor> & A,const TPair<FGuid,FMovieSceneScalingAnchor> & B) const
```

AST · строки 227–230

```
229 Возвращает A.Get<1>().Position < B.Get<1>().Position
```

<a id="sym-1467812"></a>

## UMovieSceneScalingAnchors::UpdateCurve::__anonb140e3570102

Source/Runtime/MovieScene/Private/Decorations/MovieSceneScalingAnchors.cpp, строка 247 · function

```
UMovieSceneScalingAnchors::UpdateCurve::__anonb140e3570102(FScaledAnchor In)
```

Лямбда AST · строки 247–247

```
247 Захват лямбды — []
247 Возвращает In.InitialAnchor.Position
```

<a id="sym-1467813"></a>

## UMovieSceneScalingAnchors::Initialize

Source/Runtime/MovieScene/Private/Decorations/MovieSceneScalingAnchors.cpp, строка 401 · function

```
UMovieScenePlayRateCurve * UMovieSceneScalingAnchors::Initialize(TSharedPtr<UE::MovieScene::FSharedPlaybackState> SharedPlaybackState) const
```

AST · строки 401–419

```
403 Объявляет — UMovieScenePlayRateCurve* ContextPlayRate = NewObject<UMovieScenePlayRateCurve>(SharedPlaybackState->GetPlaybackContext());
404 Вызывает UpdateCurve(ContextPlayRate)
406 Ветка препроцессора — #if 0
408   Объявляет — UMovieScene* MovieScene = GetTypedOuter<UMovieScene>();
409   Объявляет — TRange<FFrameNumber> PlaybackRange = MovieScene->GetPlaybackRange();
411   Объявляет — FFrameNumber StartTime = PlaybackRange.GetLowerBoundValue();
412   Объявляет — FFrameNumber EndTime = PlaybackRange.GetLowerBoundValue();
414   Объявляет — TOptional<FFrameTime> NewEndTime = Curve->GetTimeWarpCurve().InverseEvaluate(EndTime.Value, EndTime, UE::MovieScene::EInverseEvaluateFlags::AnyDirection);
416   Записывает в NewDuration значение NewEndTime.Get(FFrameTime(EndTime)) - StartTime
418 Возвращает ContextPlayRate
```

<a id="sym-1467814"></a>

## UMovieSceneScalingAnchors::UpdateFromSource

Source/Runtime/MovieScene/Private/Decorations/MovieSceneScalingAnchors.cpp, строка 421 · function

```
void UMovieSceneScalingAnchors::UpdateFromSource() const
```

AST · строки 421–424

```
423 Вызывает UpdateCurve(const_cast<UMovieSceneScalingAnchors*>(this))
```

<a id="sym-1467815"></a>

## UMovieSceneScalingAnchors::ComputeTraversedHull

Source/Runtime/MovieScene/Private/Decorations/MovieSceneScalingAnchors.cpp, строка 426 · function

```
TRange<FFrameTime> UMovieSceneScalingAnchors::ComputeTraversedHull(const TRange<FFrameTime> & Range) const
```

AST · строки 426–430

```
428 Вызывает UpdateFromSource()
429 Возвращает Super::ComputeTraversedHull(Range)
```

<a id="sym-1467816"></a>

## UMovieSceneScalingAnchors::RemapTime

Source/Runtime/MovieScene/Private/Decorations/MovieSceneScalingAnchors.cpp, строка 432 · function

```
FFrameTime UMovieSceneScalingAnchors::RemapTime(FFrameTime In) const
```

AST · строки 432–436

```
434 Вызывает UpdateFromSource()
435 Возвращает Super::RemapTime(In)
```

<a id="sym-1467817"></a>

## UMovieSceneScalingAnchors::InverseRemapTimeCycled

Source/Runtime/MovieScene/Private/Decorations/MovieSceneScalingAnchors.cpp, строка 438 · function

```
TOptional<FFrameTime> UMovieSceneScalingAnchors::InverseRemapTimeCycled(FFrameTime InValue,FFrameTime InTimeHint,const UE::MovieScene::FInverseTransformTimeParams & Params) const
```

AST · строки 438–442

```
440 Вызывает UpdateFromSource()
441 Возвращает Super::InverseRemapTimeCycled(InValue, InTimeHint, Params)
```

<a id="sym-1467818"></a>

## UMovieSceneScalingAnchors::InverseRemapTimeWithinRange

Source/Runtime/MovieScene/Private/Decorations/MovieSceneScalingAnchors.cpp, строка 444 · function

```
bool UMovieSceneScalingAnchors::InverseRemapTimeWithinRange(FFrameTime InTime,FFrameTime RangeStart,FFrameTime RangeEnd,const TFunctionRef<bool (FFrameTime)> & VisitorCallback) const
```

AST · строки 444–448

```
446 Вызывает UpdateFromSource()
447 Возвращает Super::InverseRemapTimeWithinRange(InTime, RangeStart, RangeEnd, VisitorCallback)
```

<a id="sym-1467819"></a>

## UMovieSceneScalingAnchors::ScaleBy

Source/Runtime/MovieScene/Private/Decorations/MovieSceneScalingAnchors.cpp, строка 450 · function

```
void UMovieSceneScalingAnchors::ScaleBy(double UnwarpedScaleFactor)
```

AST · строки 450–453

```
451 Пустое тело функции.
```

<a id="sym-1467820"></a>

## UMovieSceneSectionAnchorsDecoration::OnReconstruct

Source/Runtime/MovieScene/Private/Decorations/MovieSceneSectionAnchorsDecoration.cpp, строка 10 · function

```
void UMovieSceneSectionAnchorsDecoration::OnReconstruct(UMovieScene * MovieScene)
```

AST · строки 10–20

```
12 Вызывает MovieScene->Modify()
14 Объявляет — UMovieSceneScalingAnchors* Anchors = MovieScene->GetOrCreateDecoration<UMovieSceneScalingAnchors>();
16 Вызывает Anchors->Modify()
17 Вызывает Anchors->AddScalingDriver(this)
19 Записывает в StartAnchor значение FGuid::NewGuid()
```

<a id="sym-1467821"></a>

## UMovieSceneSectionAnchorsDecoration::OnDestroy

Source/Runtime/MovieScene/Private/Decorations/MovieSceneSectionAnchorsDecoration.cpp, строка 22 · function

```
void UMovieSceneSectionAnchorsDecoration::OnDestroy(UMovieScene * MovieScene)
```

AST · строки 22–34

```
24 Если (UMovieSceneScalingAnchors* Anchors = MovieScene->FindDecoration<UMovieSceneScalingAnchors>())
26   Вызывает Anchors->Modify()
27   Вызывает Anchors->RemoveScalingDriver(this)
29   Если (!Anchors->HasAnyScalingDrivers())
31     Вызывает MovieScene->RemoveDecoration<UMovieSceneScalingAnchors>()
```

<a id="sym-1467822"></a>

## UMovieSceneSectionAnchorsDecoration::PopulateInitialAnchors

Source/Runtime/MovieScene/Private/Decorations/MovieSceneSectionAnchorsDecoration.cpp, строка 36 · function

```
void UMovieSceneSectionAnchorsDecoration::PopulateInitialAnchors(TMap<FGuid,FMovieSceneScalingAnchor> & OutAnchors)
```

AST · строки 36–43

```
38 Объявляет — IMovieSceneScalingDriver* SectionImpl = Cast<IMovieSceneScalingDriver>(GetTypedOuter<UMovieSceneSection>());
39 Если (SectionImpl)
41   Вызывает SectionImpl->PopulateInitialAnchors(OutAnchors)
```

<a id="sym-1467823"></a>

## UMovieSceneSectionAnchorsDecoration::PopulateAnchors

Source/Runtime/MovieScene/Private/Decorations/MovieSceneSectionAnchorsDecoration.cpp, строка 45 · function

```
void UMovieSceneSectionAnchorsDecoration::PopulateAnchors(TMap<FGuid,FMovieSceneScalingAnchor> & OutAnchors)
```

AST · строки 45–52

```
47 Объявляет — IMovieSceneScalingDriver* SectionImpl = Cast<IMovieSceneScalingDriver>(GetTypedOuter<UMovieSceneSection>());
48 Если (SectionImpl)
50   Вызывает SectionImpl->PopulateAnchors(OutAnchors)
```

<a id="sym-1467824"></a>

## UMovieSceneSectionAnchorsDecoration::PostEditImport

Source/Runtime/MovieScene/Private/Decorations/MovieSceneSectionAnchorsDecoration.cpp, строка 54 · function

```
void UMovieSceneSectionAnchorsDecoration::PostEditImport()
```

AST · строки 54–58

```
57 Записывает в StartAnchor значение FGuid::NewGuid()
```

<a id="sym-1467825"></a>

## UMovieSceneTimeWarpDecoration::GenerateTransform

Source/Runtime/MovieScene/Private/Decorations/MovieSceneTimeWarpDecoration.cpp, строка 9 · function

```
FMovieSceneSequenceTransform UMovieSceneTimeWarpDecoration::GenerateTransform() const
```

AST · строки 9–28

```
11 Объявляет — FMovieSceneSequenceTransform CombinedTransform;
13 Вызывает Algo::SortBy(Sources, &IMovieSceneTimeWarpSource::GetTimeWarpSortOrder)
15 Перебор — for (TScriptInterface<IMovieSceneTimeWarpSource> Source : Sources)
17   Объявляет — FMovieSceneNestedSequenceTransform TimeWarpTransform = Source->GenerateTimeWarpTransform();
20   Если (!TimeWarpTransform.IsIdentity())
22     Вызывает CombinedTransform.Add(TimeWarpTransform)
27 Возвращает CombinedTransform
```

<a id="sym-1467826"></a>

## UMovieSceneTimeWarpDecoration::OnCompiled

Source/Runtime/MovieScene/Private/Decorations/MovieSceneTimeWarpDecoration.cpp, строка 30 · function

```
void UMovieSceneTimeWarpDecoration::OnCompiled()
```

AST · строки 30–33

```
31 Пустое тело функции.
```

<a id="sym-1467827"></a>

## UMovieSceneTimeWarpDecoration::AddTimeWarpSource

Source/Runtime/MovieScene/Private/Decorations/MovieSceneTimeWarpDecoration.cpp, строка 35 · function

```
void UMovieSceneTimeWarpDecoration::AddTimeWarpSource(TScriptInterface<IMovieSceneTimeWarpSource> InSource)
```

Передаёт управление Sources.AddUnique с аргументами InSource. Сам вызов записан как отдельная инструкция.

AST · строки 35–38

```
37 Вызывает Sources.AddUnique(InSource)
```

<a id="sym-1467828"></a>

## UMovieSceneTimeWarpDecoration::RemoveTimeWarpSource

Source/Runtime/MovieScene/Private/Decorations/MovieSceneTimeWarpDecoration.cpp, строка 40 · function

```
void UMovieSceneTimeWarpDecoration::RemoveTimeWarpSource(TScriptInterface<IMovieSceneTimeWarpSource> InSource)
```

Передаёт управление Sources.Remove с аргументами InSource. Сам вызов записан как отдельная инструкция.

AST · строки 40–43

```
42 Вызывает Sources.Remove(InSource)
```

<a id="sym-1467829"></a>

## UMovieSceneTimeWarpDecoration::ImportEntityImpl

Source/Runtime/MovieScene/Private/Decorations/MovieSceneTimeWarpDecoration.cpp, строка 45 · function

```
void UMovieSceneTimeWarpDecoration::ImportEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

AST · строки 45–48

```
46 Пустое тело функции.
```

<a id="sym-1467830"></a>

## UMovieSceneTimeWarpDecoration::PopulateEvaluationFieldImpl

Source/Runtime/MovieScene/Private/Decorations/MovieSceneTimeWarpDecoration.cpp, строка 49 · function

```
bool UMovieSceneTimeWarpDecoration::PopulateEvaluationFieldImpl(const TRange<FFrameNumber> & EffectiveRange,const FMovieSceneEvaluationFieldEntityMetaData & InMetaData,FMovieSceneEntityComponentFieldBuilder * OutFieldBuilder)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 49–52

```
51 Возвращает true
```

<a id="sym-1467831"></a>

## UMovieSceneTimeWarpDecoration::Serialize

Source/Runtime/MovieScene/Private/Decorations/MovieSceneTimeWarpDecoration.cpp, строка 54 · function

```
void UMovieSceneTimeWarpDecoration::Serialize(FArchive & Ar)
```

AST · строки 54–61

```
56 Вызывает Super::Serialize(Ar)
57 Если (Ar.IsLoading())
59   Вызывает Sources.Remove(nullptr)
```

<a id="sym-1467832"></a>

## UMovieSceneTrackRowDecoration::UMovieSceneTrackRowDecoration

Source/Runtime/MovieScene/Private/Decorations/MovieSceneTrackRowDecoration.cpp, строка 7 · function

```
UMovieSceneTrackRowDecoration::UMovieSceneTrackRowDecoration()
```

Передаёт управление SetFlags с аргументами RF_Transient. Сам вызов записан как отдельная инструкция.

AST · строки 7–11

```
10 Вызывает SetFlags(RF_Transient)
```

<a id="sym-1467833"></a>

## UMovieSceneTrackRowDecoration::SetMuted

Source/Runtime/MovieScene/Private/Decorations/MovieSceneTrackRowDecoration.cpp, строка 13 · function

```
void UMovieSceneTrackRowDecoration::SetMuted(int32 InRowIndex,bool bMuted)
```

AST · строки 13–21

```
15 Если (!MuteSoloData.Contains(InRowIndex))
17   Вызывает MuteSoloData.Add(InRowIndex, FMovieSceneMuteSoloData())
20 Записывает в MuteSoloData[InRowIndex].bMuted значение bMuted
```

<a id="sym-1467834"></a>

## UMovieSceneTrackRowDecoration::IsMuted

Source/Runtime/MovieScene/Private/Decorations/MovieSceneTrackRowDecoration.cpp, строка 23 · function

```
bool UMovieSceneTrackRowDecoration::IsMuted(int32 InRowIndex) const
```

AST · строки 23–30

```
25 Если (MuteSoloData.Contains(InRowIndex))
27   Возвращает MuteSoloData[InRowIndex].bMuted
29 Возвращает false
```

<a id="sym-1467835"></a>

## UMovieSceneTrackRowDecoration::SetSoloed

Source/Runtime/MovieScene/Private/Decorations/MovieSceneTrackRowDecoration.cpp, строка 32 · function

```
void UMovieSceneTrackRowDecoration::SetSoloed(int32 InRowIndex,bool bSoloed)
```

AST · строки 32–40

```
34 Если (!MuteSoloData.Contains(InRowIndex))
36   Вызывает MuteSoloData.Add(InRowIndex, FMovieSceneMuteSoloData())
39 Записывает в MuteSoloData[InRowIndex].bSoloed значение bSoloed
```

<a id="sym-1467836"></a>

## UMovieSceneTrackRowDecoration::IsSoloed

Source/Runtime/MovieScene/Private/Decorations/MovieSceneTrackRowDecoration.cpp, строка 42 · function

```
bool UMovieSceneTrackRowDecoration::IsSoloed(int32 InRowIndex) const
```

AST · строки 42–49

```
44 Если (MuteSoloData.Contains(InRowIndex))
46   Возвращает MuteSoloData[InRowIndex].bSoloed
48 Возвращает false
```

<a id="sym-1467837"></a>

## UMovieSceneTrackRowDecoration::OnRowIndicesChanged

Source/Runtime/MovieScene/Private/Decorations/MovieSceneTrackRowDecoration.cpp, строка 51 · function

```
void UMovieSceneTrackRowDecoration::OnRowIndicesChanged(const TMap<int32,int32> & NewToOldRowIndices)
```

AST · строки 51–63

```
53 Объявляет — TMap<int32, FMovieSceneMuteSoloData> OldMuteSoloData = MuteSoloData;
55 Вызывает MuteSoloData.Empty()
56 Перебор — for (const TPair<int32, int32>& NewToOldRowIndex : NewToOldRowIndices)
58   Если (OldMuteSoloData.Contains(NewToOldRowIndex.Value))
60     Вызывает MuteSoloData.Add(NewToOldRowIndex.Key, OldMuteSoloData[NewToOldRowIndex.Value])
```

<a id="sym-1467838"></a>

## FNavigationToolSerializedTreeNode::GetParentTreeNode

Source/Runtime/MovieScene/Private/EditorSequenceNavigationDefs.cpp, строка 7 · function

```
const FNavigationToolSerializedTreeNode * FNavigationToolSerializedTreeNode::GetParentTreeNode() const
```

AST · строки 7–22

```
9 Если (!OwningTree || &OwningTree->GetRootNode() == this)
11   Возвращает nullptr
14 Объявляет — const FNavigationToolSerializedTreeNode* FoundParentTreeNode = nullptr;
16 Если (const FNavigationToolSerializedItem* const ParentItem = OwningTree->GetItemAtIndex(ParentIndex))
18   Записывает в FoundParentTreeNode значение OwningTree->FindTreeNode(*ParentItem)
21 Возвращает FoundParentTreeNode ? FoundParentTreeNode : &OwningTree->GetRootNode()
```

<a id="sym-1467839"></a>

## FNavigationToolSerializedTreeNode::CalculateHeight

Source/Runtime/MovieScene/Private/EditorSequenceNavigationDefs.cpp, строка 24 · function

```
int32 FNavigationToolSerializedTreeNode::CalculateHeight() const
```

AST · строки 24–36

```
26 Объявляет — int32 Height = 0;
28 Объявляет — const FNavigationToolSerializedTreeNode* ParentTreeNode = GetParentTreeNode();
29 Цикл с условием — while (ParentTreeNode)
31   Операция — ++Height
32   Записывает в ParentTreeNode значение ParentTreeNode->GetParentTreeNode()
35 Возвращает Height
```

<a id="sym-1467840"></a>

## FNavigationToolSerializedTreeNode::FindPath

Source/Runtime/MovieScene/Private/EditorSequenceNavigationDefs.cpp, строка 38 · function

```
TArray<const FNavigationToolSerializedTreeNode * > FNavigationToolSerializedTreeNode::FindPath(const TArray<const FNavigationToolSerializedTreeNode * > & InItems) const
```

AST · строки 38–57

```
40 Объявляет — TArray<const FNavigationToolSerializedTreeNode*> Path;
41 Перебор — for (const FNavigationToolSerializedTreeNode* Item : InItems)
43   Вызывает Path.Reset()
44   Объявляет — const FNavigationToolSerializedTreeNode* CurrentItem = Item;
45   Цикл с условием — while (CurrentItem)
47     Если (this == CurrentItem)
49       Вызывает Algo::Reverse(Path)
50       Возвращает Path
52     Вызывает Path.Add(CurrentItem)
53     Записывает в CurrentItem значение CurrentItem->GetParentTreeNode()
56 Возвращает TArray<const FNavigationToolSerializedTreeNode*>()
```

<a id="sym-1467841"></a>

## FNavigationToolSerializedTreeNode::Reset

Source/Runtime/MovieScene/Private/EditorSequenceNavigationDefs.cpp, строка 59 · function

```
void FNavigationToolSerializedTreeNode::Reset()
```

AST · строки 59–65

```
61 Записывает в GlobalIndex значение INDEX_NONE
62 Записывает в LocalIndex значение INDEX_NONE
63 Записывает в ParentIndex значение INDEX_NONE
64 Вызывает ChildrenIndices.Reset()
```

<a id="sym-1467842"></a>

## FNavigationToolSerializedTree::FNavigationToolSerializedTree

Source/Runtime/MovieScene/Private/EditorSequenceNavigationDefs.cpp, строка 67 · function

```
FNavigationToolSerializedTree::FNavigationToolSerializedTree()
```

Выполняет присваивание RootNode.OwningTree из this. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 67–70

```
69 Записывает в RootNode.OwningTree значение this
```

<a id="sym-1467843"></a>

## FNavigationToolSerializedTree::PostSerialize

Source/Runtime/MovieScene/Private/EditorSequenceNavigationDefs.cpp, строка 72 · function

```
void FNavigationToolSerializedTree::PostSerialize(const FArchive & Ar)
```

AST · строки 72–78

```
74 Если (Ar.IsLoading())
76   Вызывает UpdateTreeNodes()
```

<a id="sym-1467844"></a>

## FNavigationToolSerializedTree::FindTreeNode

Source/Runtime/MovieScene/Private/EditorSequenceNavigationDefs.cpp, строка 80 · function

```
FNavigationToolSerializedTreeNode * FNavigationToolSerializedTree::FindTreeNode(const FNavigationToolSerializedItem & InItem)
```

AST · строки 80–87

```
82 Если (InItem.IsValid())
84   Возвращает ItemTreeMap.Find(InItem)
86 Возвращает nullptr
```

<a id="sym-1467845"></a>

## FNavigationToolSerializedTree::FindTreeNode

Source/Runtime/MovieScene/Private/EditorSequenceNavigationDefs.cpp, строка 89 · function

```
const FNavigationToolSerializedTreeNode * FNavigationToolSerializedTree::FindTreeNode(const FNavigationToolSerializedItem & InItem) const
```

AST · строки 89–96

```
91 Если (InItem.IsValid())
93   Возвращает ItemTreeMap.Find(InItem)
95 Возвращает nullptr
```

<a id="sym-1467846"></a>

## FNavigationToolSerializedTree::GetItemAtIndex

Source/Runtime/MovieScene/Private/EditorSequenceNavigationDefs.cpp, строка 98 · function

```
const FNavigationToolSerializedItem * FNavigationToolSerializedTree::GetItemAtIndex(int32 InIndex) const
```

AST · строки 98–105

```
100 Если (SceneItems.IsValidIndex(InIndex))
102   Возвращает &SceneItems[InIndex]
104 Возвращает nullptr
```

<a id="sym-1467847"></a>

## FNavigationToolSerializedTree::GetOrAddTreeNode

Source/Runtime/MovieScene/Private/EditorSequenceNavigationDefs.cpp, строка 107 · function

```
FNavigationToolSerializedTreeNode & FNavigationToolSerializedTree::GetOrAddTreeNode(const FNavigationToolSerializedItem & InItem,const FNavigationToolSerializedItem & InParentItem)
```

Границы Ctags · строки 107–130

```
109 Если (FNavigationToolSerializedTreeNode* const ExistingNode = FindTreeNode(InItem))
111   Возвращает *ExistingNode
115 Вызывает checkSlow(!SceneItems.Contains(InItem))
117 Объявляет — FNavigationToolSerializedTreeNode* ParentNode = FindTreeNode(InParentItem);
118 Если (!ParentNode)
120   Записывает в ParentNode значение &RootNode
123 Объявляет — FNavigationToolSerializedTreeNode TreeNode;
124 Записывает в TreeNode.GlobalIndex значение SceneItems.Add(InItem)
125 Записывает в TreeNode.LocalIndex значение ParentNode->ChildrenIndices.Add(TreeNode.GlobalIndex)
126 Записывает в TreeNode.ParentIndex значение ParentNode->GlobalIndex
127 Записывает в TreeNode.OwningTree значение this
129 Возвращает ItemTreeMap.Add(InItem, MoveTemp(TreeNode))
```

<a id="sym-1467848"></a>

## FNavigationToolSerializedTree::FindLowestCommonAncestor

Source/Runtime/MovieScene/Private/EditorSequenceNavigationDefs.cpp, строка 132 · function

```
const FNavigationToolSerializedTreeNode * FNavigationToolSerializedTree::FindLowestCommonAncestor(const TArray<const FNavigationToolSerializedTreeNode * > & InItems)
```

AST · строки 132–171

```
134 Объявляет — TSet<const FNavigationToolSerializedTreeNode*> IntersectedAncestors;
136 Перебор — for (const FNavigationToolSerializedTreeNode* Item : InItems)
138   Объявляет — const FNavigationToolSerializedTreeNode* Parent = Item->GetParentTreeNode();
139   Объявляет — TSet<const FNavigationToolSerializedTreeNode*> ItemAncestors;
141   Цикл с условием — while (Parent)
143     Вызывает ItemAncestors.Add(Parent)
144     Записывает в Parent значение Parent->GetParentTreeNode()
147   Если (IntersectedAncestors.Num() == 0)
149     Записывает в IntersectedAncestors значение ItemAncestors
151   Иначе
153     Записывает в IntersectedAncestors значение IntersectedAncestors.Intersect(ItemAncestors)
155     Если (IntersectedAncestors.Num() == 1)
157       Выходит из ближайшего цикла или switch — break;
162 Объявляет — const FNavigationToolSerializedTreeNode* LowestCommonAncestor = nullptr;
163 Перебор — for (const FNavigationToolSerializedTreeNode* Item : IntersectedAncestors)
165   Если (!LowestCommonAncestor || Item->CalculateHeight() > LowestCommonAncestor->CalculateHeight())
167     Записывает в LowestCommonAncestor значение Item
170 Возвращает LowestCommonAncestor
```

<a id="sym-1467849"></a>

## FNavigationToolSerializedTree::CompareTreeItemOrder

Source/Runtime/MovieScene/Private/EditorSequenceNavigationDefs.cpp, строка 173 · function

```
bool FNavigationToolSerializedTree::CompareTreeItemOrder(const FNavigationToolSerializedTreeNode * InA,const FNavigationToolSerializedTreeNode * InB)
```

AST · строки 173–207

```
175 Если (!InA || !InB)
177   Возвращает false
179 Если (const FNavigationToolSerializedTreeNode* LowestCommonAncestor = FindLowestCommonAncestor({InA, InB}))
181   Объявляет — const TArray<const FNavigationToolSerializedTreeNode*> PathToA = LowestCommonAncestor->FindPath({InA});
182   Объявляет — const TArray<const FNavigationToolSerializedTreeNode*> PathToB = LowestCommonAncestor->FindPath({InB});
184   Объявляет — int32 Index = 0;
186   Объявляет — int32 PathAIndex = -1;
187   Объявляет — int32 PathBIndex = -1;
189   Цикл с условием — while (PathAIndex == PathBIndex)
191     Если (!PathToA.IsValidIndex(Index))
193       Возвращает true
195     Если (!PathToB.IsValidIndex(Index))
197       Возвращает false
200     Записывает в PathAIndex значение PathToA[Index]->GetLocalIndex()
201     Записывает в PathBIndex значение PathToB[Index]->GetLocalIndex()
202     Операция — Index++
204   Возвращает PathAIndex < PathBIndex
206 Возвращает false
```

<a id="sym-1467850"></a>

## FNavigationToolSerializedTree::Reset

Source/Runtime/MovieScene/Private/EditorSequenceNavigationDefs.cpp, строка 209 · function

```
void FNavigationToolSerializedTree::Reset()
```

AST · строки 209–214

```
211 Вызывает RootNode.Reset()
212 Вызывает ItemTreeMap.Reset()
213 Вызывает SceneItems.Reset()
```

<a id="sym-1467851"></a>

## FNavigationToolSerializedTree::UpdateTreeNodes

Source/Runtime/MovieScene/Private/EditorSequenceNavigationDefs.cpp, строка 216 · function

```
void FNavigationToolSerializedTree::UpdateTreeNodes()
```

AST · строки 216–223

```
218 Перебор — for (TPair<FNavigationToolSerializedItem, FNavigationToolSerializedTreeNode>& Pair : ItemTreeMap)
220   Объявляет — FNavigationToolSerializedTreeNode& Node = Pair.Value;
221   Записывает в Node.OwningTree значение this
```

<a id="sym-1467852"></a>

## UE::MovieScene::FHierarchicalBlendTarget::FHierarchicalBlendTarget

Source/Runtime/MovieScene/Private/EntitySystem/BuiltInComponentTypes.cpp, строка 28 · function

```
UE::MovieScene::FHierarchicalBlendTarget::FHierarchicalBlendTarget()
```

AST · строки 28–34

```
29 Инициализирует — : Capacity(InlineCapacity)
32 Операция — static_assert(sizeof(Data) == sizeof(GInitialBlendTargets));
33 Вызывает FMemory::Memcpy(this->Data, GInitialBlendTargets, sizeof(Data))
```

<a id="sym-1467853"></a>

## UE::MovieScene::FHierarchicalBlendTarget::FHierarchicalBlendTarget

Source/Runtime/MovieScene/Private/EntitySystem/BuiltInComponentTypes.cpp, строка 36 · function

```
UE::MovieScene::FHierarchicalBlendTarget::FHierarchicalBlendTarget(const FHierarchicalBlendTarget & RHS)
```

AST · строки 36–49

```
37 Инициализирует — : Capacity(InlineCapacity)
40 Если (RHS.Capacity != InlineCapacity)
42   Объявляет — int16* NewAllocation = new int16[RHS.Capacity];
43   Записывает в Capacity значение RHS.Capacity
44   Записывает в *reinterpret_cast<int16**>(Data) значение NewAllocation
48 Вызывает FMemory::Memcpy(this->GetMemory(), RHS.GetMemory(), sizeof(int16)*Capacity)
```

<a id="sym-1467854"></a>

## UE::MovieScene::FHierarchicalBlendTarget::operator =

Source/Runtime/MovieScene/Private/EntitySystem/BuiltInComponentTypes.cpp, строка 51 · function

```
FHierarchicalBlendTarget & UE::MovieScene::FHierarchicalBlendTarget::operator =(const FHierarchicalBlendTarget & RHS)
```

Границы Ctags · строки 51–71

```
54 Если (this->Capacity != RHS.Capacity)
56   Вызывает FreeAllocation()
60 Если (RHS.Capacity != InlineCapacity)
62   Объявляет — int16* NewAllocation = new int16[RHS.Capacity];
63   Записывает в *reinterpret_cast<int16**>(Data) значение NewAllocation
66 Записывает в Capacity значение RHS.Capacity
69 Вызывает FMemory::Memcpy(this->GetMemory(), RHS.GetMemory(), sizeof(int16)*Capacity)
70 Возвращает *this
```

<a id="sym-1467855"></a>

## UE::MovieScene::FHierarchicalBlendTarget::FHierarchicalBlendTarget

Source/Runtime/MovieScene/Private/EntitySystem/BuiltInComponentTypes.cpp, строка 73 · function

```
UE::MovieScene::FHierarchicalBlendTarget::FHierarchicalBlendTarget(FHierarchicalBlendTarget && RHS)
```

AST · строки 73–82

```
74 Инициализирует — : Capacity(RHS.Capacity)
76 Вызывает FMemory::Memcpy(this->Data, RHS.Data, sizeof(Data))
79 Записывает в RHS.Capacity значение InlineCapacity
80 Операция — static_assert(sizeof(Data) == sizeof(GInitialBlendTargets));
81 Вызывает FMemory::Memcpy(RHS.Data, GInitialBlendTargets, sizeof(Data))
```

<a id="sym-1467856"></a>

## UE::MovieScene::FHierarchicalBlendTarget::operator =

Source/Runtime/MovieScene/Private/EntitySystem/BuiltInComponentTypes.cpp, строка 84 · function

```
FHierarchicalBlendTarget & UE::MovieScene::FHierarchicalBlendTarget::operator =(FHierarchicalBlendTarget && RHS)
```

Границы Ctags · строки 84–99

```
87 Вызывает FreeAllocation()
90 Записывает в Capacity значение RHS.Capacity
91 Вызывает FMemory::Memcpy(this->Data, RHS.Data, sizeof(Data))
94 Записывает в RHS.Capacity значение InlineCapacity
95 Операция — static_assert(sizeof(Data) == sizeof(GInitialBlendTargets));
96 Вызывает FMemory::Memcpy(RHS.Data, GInitialBlendTargets, sizeof(Data))
98 Возвращает *this
```

<a id="sym-1467857"></a>

## UE::MovieScene::FHierarchicalBlendTarget::~FHierarchicalBlendTarget

Source/Runtime/MovieScene/Private/EntitySystem/BuiltInComponentTypes.cpp, строка 101 · function

```
UE::MovieScene::FHierarchicalBlendTarget::~FHierarchicalBlendTarget()
```

Передаёт управление FreeAllocation без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 101–104

```
103 Вызывает FreeAllocation()
```

<a id="sym-1467858"></a>

## UE::MovieScene::FHierarchicalBlendTarget::FreeAllocation

Source/Runtime/MovieScene/Private/EntitySystem/BuiltInComponentTypes.cpp, строка 106 · function

```
void UE::MovieScene::FHierarchicalBlendTarget::FreeAllocation()
```

AST · строки 106–117

```
109 Если (Capacity != InlineCapacity)
111   Операция — delete[] GetMemory()
115   Записывает в Capacity значение InlineCapacity
```

<a id="sym-1467859"></a>

## UE::MovieScene::FHierarchicalBlendTarget::Grow

Source/Runtime/MovieScene/Private/EntitySystem/BuiltInComponentTypes.cpp, строка 119 · function

```
void UE::MovieScene::FHierarchicalBlendTarget::Grow(uint16 NewCapacity)
```

AST · строки 119–140

```
121 Объявляет — int16* NewAllocation = new int16[NewCapacity];
122 Объявляет — int16* OldAllocation = GetMemory();
125 Вызывает FMemory::Memmove(NewAllocation, OldAllocation, Capacity*sizeof(int16))
128 Цикл — for (uint16 Index = Capacity; Index < NewCapacity; ++Index)
130   Записывает в NewAllocation[Index] значение GInvalidBlendTarget
133 Если (Capacity != InlineCapacity)
135   Операция — delete[] OldAllocation
138 Записывает в Capacity значение NewCapacity
139 Записывает в *reinterpret_cast<int16**>(Data) значение NewAllocation
```

<a id="sym-1467860"></a>

## UE::MovieScene::FHierarchicalBlendTarget::Add

Source/Runtime/MovieScene/Private/EntitySystem/BuiltInComponentTypes.cpp, строка 142 · function

```
void UE::MovieScene::FHierarchicalBlendTarget::Add(int16 InValue)
```

AST · строки 142–190

```
144 Объявляет — TArrayView<int16> HBiasChain = GetAllEntries();
146 Объявляет — const int32 Index = Algo::LowerBound(HBiasChain, InValue, TGreater<>());
148 Если (Index < HBiasChain.Num() && HBiasChain[Index] == InValue)
151   Завершает вызов без значения
155 Объявляет — const bool bAtMaxCapacity = HBiasChain[Capacity-1] != GInvalidBlendTarget;
156 Объявляет — const bool bNeedToGrow = bAtMaxCapacity || Index >= Capacity;
158 Если (bNeedToGrow)
160   Если (Capacity == InlineCapacity)
162     Вызывает Grow(16u)
164   Иначе
166     Вызывает Grow(Capacity + 16u)
170   Записывает в HBiasChain значение GetAllEntries()
174 Если (Index < Capacity-1 && HBiasChain[Index] != GInvalidBlendTarget)
182   Объявляет — void* Src = &HBiasChain[Index];
183   Объявляет — void* Dst = &HBiasChain[Index + 1];
184   Объявляет — int32 NumToRelocate = Capacity-Index-1;
185   Вызывает FMemory::Memmove(Dst, Src, sizeof(int16)*NumToRelocate)
189 Записывает в HBiasChain[Index] значение InValue
```

<a id="sym-1467861"></a>

## UE::MovieScene::FHierarchicalBlendTarget::Num

Source/Runtime/MovieScene/Private/EntitySystem/BuiltInComponentTypes.cpp, строка 192 · function

```
int32 UE::MovieScene::FHierarchicalBlendTarget::Num() const
```

AST · строки 192–196

```
194 Объявляет — TArrayView<const int16> HBiasChain = GetAllEntries();
195 Возвращает Algo::LowerBound(HBiasChain, GInvalidBlendTarget, TGreater<>())
```

<a id="sym-1467862"></a>

## UE::MovieScene::FHierarchicalBlendTarget::operator []

Source/Runtime/MovieScene/Private/EntitySystem/BuiltInComponentTypes.cpp, строка 198 · function

```
int16 UE::MovieScene::FHierarchicalBlendTarget::operator [](int32 Index) const
```

AST · строки 198–202

```
200 Вызывает check(Index < static_cast<int32>(Capacity))
201 Возвращает GetAllEntries()[Index]
```

<a id="sym-1467863"></a>

## UE::MovieScene::FHierarchicalBlendTarget::GetMemory

Source/Runtime/MovieScene/Private/EntitySystem/BuiltInComponentTypes.cpp, строка 204 · function

```
int16 * UE::MovieScene::FHierarchicalBlendTarget::GetMemory()
```

AST · строки 204–207

```
206 Возвращает const_cast<int16*>(const_cast<const FHierarchicalBlendTarget*>(this)->GetMemory())
```

<a id="sym-1467864"></a>

## UE::MovieScene::FHierarchicalBlendTarget::GetMemory

Source/Runtime/MovieScene/Private/EntitySystem/BuiltInComponentTypes.cpp, строка 209 · function

```
const int16 * UE::MovieScene::FHierarchicalBlendTarget::GetMemory() const
```

AST · строки 209–219

```
211 Если (Capacity == InlineCapacity)
213   Возвращает reinterpret_cast<const int16*>(Data)
215 Иначе
217   Возвращает *reinterpret_cast<const int16* const*>(Data)
```

<a id="sym-1467865"></a>

## UE::MovieScene::FHierarchicalBlendTarget::GetAllEntries

Source/Runtime/MovieScene/Private/EntitySystem/BuiltInComponentTypes.cpp, строка 221 · function

```
TArrayView<int16> UE::MovieScene::FHierarchicalBlendTarget::GetAllEntries()
```

AST · строки 221–224

```
223 Возвращает MakeArrayView(GetMemory(), Capacity)
```

<a id="sym-1467866"></a>

## UE::MovieScene::FHierarchicalBlendTarget::GetAllEntries

Source/Runtime/MovieScene/Private/EntitySystem/BuiltInComponentTypes.cpp, строка 226 · function

```
TArrayView<const int16> UE::MovieScene::FHierarchicalBlendTarget::GetAllEntries() const
```

AST · строки 226–229

```
228 Возвращает MakeArrayView(GetMemory(), Capacity)
```

<a id="sym-1467867"></a>

## UE::MovieScene::FHierarchicalBlendTarget::AsArray

Source/Runtime/MovieScene/Private/EntitySystem/BuiltInComponentTypes.cpp, строка 231 · function

```
TArrayView<const int16> UE::MovieScene::FHierarchicalBlendTarget::AsArray() const
```

AST · строки 231–234

```
233 Возвращает GetAllEntries().Left(Num())
```

<a id="sym-1467868"></a>

## UE::MovieScene::FObjectComponent::IsStrongReference

Source/Runtime/MovieScene/Private/EntitySystem/BuiltInComponentTypes.cpp, строка 236 · function

```
bool UE::MovieScene::FObjectComponent::IsStrongReference() const
```

AST · строки 236–239

```
238 Возвращает ObjectKey == FObjectKey()
```

<a id="sym-1467869"></a>

## UE::MovieScene::FObjectComponent::GetObject

Source/Runtime/MovieScene/Private/EntitySystem/BuiltInComponentTypes.cpp, строка 241 · function

```
UObject * UE::MovieScene::FObjectComponent::GetObject() const
```

AST · строки 241–248

```
243 Если (IsStrongReference())
245   Возвращает ObjectPtr
247 Возвращает ObjectKey.ResolveObjectPtr()
```

<a id="sym-1467870"></a>

## UE::MovieScene::AddReferencedObjectForComponent

Source/Runtime/MovieScene/Private/EntitySystem/BuiltInComponentTypes.cpp, строка 250 · function

```
void UE::MovieScene::AddReferencedObjectForComponent(FReferenceCollector * ReferenceCollector,FObjectComponent * ComponentData)
```

AST · строки 250–256

```
252 Если (ComponentData->IsStrongReference())
254   Вызывает ReferenceCollector->AddReferencedObject(ComponentData->ObjectPtr)
```

<a id="sym-1467871"></a>

## UE::MovieScene::FBoundObjectKeyInitializer::Run

Source/Runtime/MovieScene/Private/EntitySystem/BuiltInComponentTypes.cpp, строка 263 · function

```
void UE::MovieScene::FBoundObjectKeyInitializer::Run(const FEntityRange & Range,const FEntityAllocationWriteContext & WriteContext)
```

AST · строки 263–274

```
265 Объявляет — FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
267 Объявляет — TComponentReader<UObject*> Objects = Range.Allocation->ReadComponents(BuiltInComponents->BoundObject);
268 Объявляет — TComponentWriter<FObjectKey> ObjectKeys = Range.Allocation->WriteComponents(BuiltInComponents->BoundObjectKey, WriteContext);
270 Цикл — for (int32 Index = 0; Index < Range.Num; ++Index)
272   Записывает в ObjectKeys[Range.ComponentStartOffset + Index] значение Objects[Range.ComponentStartOffset + Index]
```

<a id="sym-1467872"></a>

## UE::MovieScene::FBuiltInComponentTypes::FBuiltInComponentTypes

Source/Runtime/MovieScene/Private/EntitySystem/BuiltInComponentTypes.cpp, строка 277 · function

```
UE::MovieScene::FBuiltInComponentTypes::FBuiltInComponentTypes()
```

AST с фрагментами · строки 277–656

```
279 Объявляет — using namespace UE::MovieScene;
281 Объявляет — FComponentRegistry* ComponentRegistry = UMovieSceneEntitySystemLinker::GetComponents();
283 Вызывает ComponentRegistry->NewComponentType(&ParentEntity, TEXT("Parent Entity"))
284 Вызывает ComponentRegistry->NewComponentType(&SequenceID, TEXT("Sequence ID"))
285 Вызывает ComponentRegistry->NewComponentType(&InstanceHandle, TEXT("Instance Handle"))
286 Вызывает ComponentRegistry->NewComponentType(&RootInstanceHandle, TEXT("Root Instance Handle"))
288 Вызывает ComponentRegistry->NewComponentType(&EvalTime, TEXT("Eval Time"))
289 Вызывает ComponentRegistry->NewComponentType(&EvalSeconds, TEXT("Eval Seconds"))
291 Вызывает ComponentRegistry->NewComponentType(&Group, TEXT("Entity Group"))
293 Вызывает ComponentRegistry->NewComponentType(&BoundObjectKey, TEXT("Bound Object Key"))
295 Вызывает ComponentRegistry->NewComponentTypeNoAddReferencedObjects(&BoundObject, TEXT("Bound Object"))
297 Вызывает ComponentRegistry->NewComponentType(&PropertyBinding, TEXT("Property Binding"), EComponentTypeFlags::CopyToOutput)
298 Вызывает ComponentRegistry->NewComponentType(&GenericObjectBinding, TEXT("Generic Object Binding ID"))
299 Вызывает ComponentRegistry->NewComponentType(&BoundObjectResolver, TEXT("Bound Object Resolver"))
300 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS ComponentRegistry->NewComponentType(&SceneComponentBinding, TEXT("[DEPRECATED] USceneComponent Binding ID"));
302 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS ComponentRegistry->NewComponentType(&SpawnableBinding, TEXT("Spawnable Binding"));
304 Вызывает ComponentRegistry->NewComponentType(&TrackInstance, TEXT("Track Instance"))
305 Вызывает ComponentRegistry->NewComponentType(&BoolChannel, TEXT("Bool Channel"))
306 Вызывает ComponentRegistry->NewComponentType(&ByteChannel, TEXT("Byte Channel"))
307 Вызывает ComponentRegistry->NewComponentType(&IntegerChannel, TEXT("Integer Channel"))
308 Вызывает ComponentRegistry->NewComponentType(&FloatChannel[0], TEXT("Float Channel 0"))
309 Вызывает ComponentRegistry->NewComponentType(&FloatChannel[1], TEXT("Float Channel 1"))
310 Вызывает ComponentRegistry->NewComponentType(&FloatChannel[2], TEXT("Float Channel 2"))
311 Вызывает ComponentRegistry->NewComponentType(&FloatChannel[3], TEXT("Float Channel 3"))
312 Вызывает ComponentRegistry->NewComponentType(&FloatChannel[4], TEXT("Float Channel 4"))
313 Вызывает ComponentRegistry->NewComponentType(&FloatChannel[5], TEXT("Float Channel 5"))
314 Вызывает ComponentRegistry->NewComponentType(&FloatChannel[6], TEXT("Float Channel 6"))
315 Вызывает ComponentRegistry->NewComponentType(&FloatChannel[7], TEXT("Float Channel 7"))
316 Вызывает ComponentRegistry->NewComponentType(&FloatChannel[8], TEXT("Float Channel 8"))
317 Вызывает ComponentRegistry->NewComponentType(&DoubleChannel[0], TEXT("Double Channel 0"))
318 Вызывает ComponentRegistry->NewComponentType(&DoubleChannel[1], TEXT("Double Channel 1"))
319 Вызывает ComponentRegistry->NewComponentType(&DoubleChannel[2], TEXT("Double Channel 2"))
320 Вызывает ComponentRegistry->NewComponentType(&DoubleChannel[3], TEXT("Double Channel 3"))
321 Вызывает ComponentRegistry->NewComponentType(&DoubleChannel[4], TEXT("Double Channel 4"))
322 Вызывает ComponentRegistry->NewComponentType(&DoubleChannel[5], TEXT("Double Channel 5"))
323 Вызывает ComponentRegistry->NewComponentType(&DoubleChannel[6], TEXT("Double Channel 6"))
324 Вызывает ComponentRegistry->NewComponentType(&DoubleChannel[7], TEXT("Double Channel 7"))
325 Вызывает ComponentRegistry->NewComponentType(&DoubleChannel[8], TEXT("Double Channel 8"))
326 Вызывает ComponentRegistry->NewComponentType(&WeightChannel, TEXT("Weight Channel"))
327 Вызывает ComponentRegistry->NewComponentType(&StringChannel, TEXT("String Channel"))
328 Вызывает ComponentRegistry->NewComponentType(&TextChannel, TEXT("Text Channel"))
329 Вызывает ComponentRegistry->NewComponentType(&ObjectPathChannel, TEXT("Object Path Channel"))
331 Вызывает ComponentRegistry->NewComponentType(&CachedInterpolation[0], TEXT("Cached Interpolation [0]"))
332 Вызывает ComponentRegistry->NewComponentType(&CachedInterpolation[1], TEXT("Cached Interpolation [1]"))
333 Вызывает ComponentRegistry->NewComponentType(&CachedInterpolation[2], TEXT("Cached Interpolation [2]"))
334 Вызывает ComponentRegistry->NewComponentType(&CachedInterpolation[3], TEXT("Cached Interpolation [3]"))
335 Вызывает ComponentRegistry->NewComponentType(&CachedInterpolation[4], TEXT("Cached Interpolation [4]"))
336 Вызывает ComponentRegistry->NewComponentType(&CachedInterpolation[5], TEXT("Cached Interpolation [5]"))
337 Вызывает ComponentRegistry->NewComponentType(&CachedInterpolation[6], TEXT("Cached Interpolation [6]"))
338 Вызывает ComponentRegistry->NewComponentType(&CachedInterpolation[7], TEXT("Cached Interpolation [7]"))
339 Вызывает ComponentRegistry->NewComponentType(&CachedInterpolation[8], TEXT("Cached Interpolation [8]"))
340 Вызывает ComponentRegistry->NewComponentType(&CachedWeightChannelInterpolation, TEXT("Cached Weight Channel Interpolation"))
342 Вызывает ComponentRegistry->NewComponentType(&Easing, TEXT("Easing"))
343 Вызывает ComponentRegistry->NewComponentType(&EasingResult, TEXT("Easing Result"))
344 Вызывает ComponentRegistry->NewComponentType(&HierarchicalEasingChannel, TEXT("Hierarchical Easing Channel"))
345 Вызывает ComponentRegistry->NewComponentType(&HierarchicalBlendTarget, TEXT("Hierarchical Blend Target"))
346 Вызывает ComponentRegistry->NewComponentType(&HierarchicalEasingProvider, TEXT("Hierarchical Easing Provider"))
348 Вызывает ComponentRegistry->NewComponentType(&BlenderType, TEXT("Blender System Type"), EComponentTypeFlags::CopyToChildren)
349 Вызывает ComponentRegistry->NewComponentType(&BlendingOrder, TEXT("Blending Order"))
350 Вызывает ComponentRegistry->NewComponentType(&BlendChannelInput, TEXT("Blend Channel Input"))
351 Вызывает ComponentRegistry->NewComponentType(&HierarchicalBias, TEXT("Hierarchical Bias"))
352 Вызывает ComponentRegistry->NewComponentType(&BlendChannelOutput, TEXT("Blend Channel Output"))
353 Вызывает ComponentRegistry->NewComponentType(&InitialValueIndex, TEXT("Initial Value Index"), EComponentTypeFlags::MigrateToOutput)
355 Вызывает ComponentRegistry->NewComponentType(&CustomPropertyIndex, TEXT("Custom Property Index"))
356 Вызывает ComponentRegistry->NewComponentType(&FastPropertyOffset, TEXT("Fast Property Offset"))
357 Вызывает ComponentRegistry->NewComponentType(&SlowProperty, TEXT("Slow Property Binding"))
358 Вызывает ComponentRegistry->NewComponentType(&VariantPropertyTypeIndex,TEXT("Variant Property Type Index"))
359 Вызывает ComponentRegistry->NewComponentType(&BoolResult, TEXT("Bool Result"))
360 Вызывает ComponentRegistry->NewComponentType(&ByteResult, TEXT("Byte Result"))
361 Вызывает ComponentRegistry->NewComponentType(&IntegerResult, TEXT("Integer Result"))
362 Вызывает ComponentRegistry->NewComponentType(&DoubleResult[0], TEXT("Double Result 0"))
363 Вызывает ComponentRegistry->NewComponentType(&DoubleResult[1], TEXT("Double Result 1"))
364 Вызывает ComponentRegistry->NewComponentType(&DoubleResult[2], TEXT("Double Result 2"))
365 Вызывает ComponentRegistry->NewComponentType(&DoubleResult[3], TEXT("Double Result 3"))
366 Вызывает ComponentRegistry->NewComponentType(&DoubleResult[4], TEXT("Double Result 4"))
367 Вызывает ComponentRegistry->NewComponentType(&DoubleResult[5], TEXT("Double Result 5"))
368 Вызывает ComponentRegistry->NewComponentType(&DoubleResult[6], TEXT("Double Result 6"))
369 Вызывает ComponentRegistry->NewComponentType(&DoubleResult[7], TEXT("Double Result 7"))
370 Вызывает ComponentRegistry->NewComponentType(&DoubleResult[8], TEXT("Double Result 8"))
371 Вызывает ComponentRegistry->NewComponentType(&StringResult, TEXT("String Result"))
372 Вызывает ComponentRegistry->NewComponentType(&TextResult, TEXT("Text Result"))
373 Вызывает ComponentRegistry->NewComponentType(&ObjectResult, TEXT("Object Result"))
374 Вызывает ComponentRegistry->NewComponentType(&TimeWarp, TEXT("Time Warp"))
376 Вызывает ComponentRegistry->NewComponentType(&BaseByte, TEXT("Base Byte"))
377 Вызывает ComponentRegistry->NewComponentType(&BaseInteger, TEXT("Base Integer"))
378 Вызывает ComponentRegistry->NewComponentType(&BaseDouble[0], TEXT("Base Double 0"))
379 Вызывает ComponentRegistry->NewComponentType(&BaseDouble[1], TEXT("Base Double 1"))
380 Вызывает ComponentRegistry->NewComponentType(&BaseDouble[2], TEXT("Base Double 2"))
381 Вызывает ComponentRegistry->NewComponentType(&BaseDouble[3], TEXT("Base Double 3"))
382 Вызывает ComponentRegistry->NewComponentType(&BaseDouble[4], TEXT("Base Double 4"))
383 Вызывает ComponentRegistry->NewComponentType(&BaseDouble[5], TEXT("Base Double 5"))
384 Вызывает ComponentRegistry->NewComponentType(&BaseDouble[6], TEXT("Base Double 6"))
385 Вызывает ComponentRegistry->NewComponentType(&BaseDouble[7], TEXT("Base Double 7"))
386 Вызывает ComponentRegistry->NewComponentType(&BaseDouble[8], TEXT("Base Double 8"))
388 Вызывает ComponentRegistry->NewComponentType(&BaseValueEvalTime, TEXT("Base Value Eval Time"))
389 Вызывает ComponentRegistry->NewComponentType(&BaseValueEvalSeconds, TEXT("Base Value Eval Seconds"))
391 Вызывает ComponentRegistry->NewComponentType(&WeightResult, TEXT("Weight Result"))
392 Вызывает ComponentRegistry->NewComponentType(&WeightAndEasingResult, TEXT("Weight/Easing Result"))
394 Вызывает ComponentRegistry->NewComponentType(&TrackInstance, TEXT("Track Instance"))
395 Вызывает ComponentRegistry->NewComponentType(&TrackInstanceInput, TEXT("Track Instance Input"))
397 Вызывает ComponentRegistry->NewComponentType(&EvaluationHook, TEXT("Evaluation Hook"))
398 Вызывает ComponentRegistry->NewComponentType(&EvaluationHookFlags, TEXT("Evaluation Hook Flags"), EComponentTypeFlags::Preserved)
399 Вызывает ComponentRegistry->NewComponentType(&Condition, TEXT("Condition"))
401 Вызывает ComponentRegistry->NewComponentType(&Interrogation.InputKey, TEXT("Interrogation Input"))
402 Вызывает ComponentRegistry->NewComponentType(&Interrogation.Instance, TEXT("Interrogation Instance"))
403 Вызывает ComponentRegistry->NewComponentType(&Interrogation.OutputKey, TEXT("Interrogation Output"))
405 Вызывает ComponentRegistry->NewComponentType(&BindingLifetime, TEXT("Binding Lifetime"))
407 Записывает в Tags.RestoreState значение ComponentRegistry->NewTag(TEXT("Is Restore State Entity"))
408 Записывает в Tags.IgnoreHierarchicalBias значение ComponentRegistry->NewTag(TEXT("Ignore Hierarchical Bias"))
409 Записывает в Tags.BlendHierarchicalBias значение ComponentRegistry->NewTag(TEXT("Blend Hierarchical Bias"))
411 Записывает в Tags.AbsoluteBlend значение ComponentRegistry->NewTag(TEXT("Is Absolute Blend"))
412 Записывает в Tags.RelativeBlend значение ComponentRegistry->NewTag(TEXT("Is Relative Blend"))
413 Записывает в Tags.AdditiveBlend значение ComponentRegistry->NewTag(TEXT("Is Additive Blend"))
414 Записывает в Tags.AdditiveFromBaseBlend значение ComponentRegistry->NewTag(TEXT("Is Additive From Base Blend"))
415 Записывает в Tags.OverrideBlend значение ComponentRegistry->NewTag(TEXT("Is Override Blend"))
417 Записывает в Tags.AdditiveAnimation значение ComponentRegistry->NewTag(TEXT("Is Additive Animation"))
419 Записывает в Tags.NeedsLink значение ComponentRegistry->NewTag(TEXT("Needs Link"))
420 Записывает в Tags.NeedsUnlink значение ComponentRegistry->NewTag(TEXT("Needs Unlink"))
421 Записывает в Tags.HasUnresolvedBinding значение ComponentRegistry->NewTag(TEXT("Has Unresolved Binding"))
422 Записывает в Tags.HasAssignedInitialValue значение ComponentRegistry->NewTag(TEXT("Has Assigned Initial Value"), EComponentTypeFlags::MigrateToOutput)
423 Записывает в Tags.Root значение ComponentRegistry->NewTag(TEXT("Root"))
424 Записывает в Tags.SubInstance значение ComponentRegistry->NewTag(TEXT("Sub Instance"), EComponentTypeFlags::CopyToChildren)
425 Записывает в Tags.ImportedEntity значение ComponentRegistry->NewTag(TEXT("Imported Entity"))
426 Записывает в Tags.Finished значение ComponentRegistry->NewTag(TEXT("Finished Evaluating"))
427 Записывает в Tags.Ignored значение ComponentRegistry->NewTag(TEXT("Ignored"))
428 Записывает в Tags.DontOptimizeConstants значение ComponentRegistry->NewTag(TEXT("Don't Optimize Constants"))
429 Записывает в Tags.FixedTime значение ComponentRegistry->NewTag(TEXT("Fixed Time"))
430 Записывает в Tags.PreRoll значение ComponentRegistry->NewTag(TEXT("Pre Roll"))
431 Записывает в Tags.SectionPreRoll значение ComponentRegistry->NewTag(TEXT("Section Pre Roll"))
432 Записывает в Tags.AlwaysCacheInitialValue значение ComponentRegistry->NewTag(TEXT("Always Cache Initial Value"), EComponentTypeFlags::CopyToOutput)
433 Записывает в Tags.OldStyleSpawnable значение ComponentRegistry->NewTag(TEXT("Old Style Spawnable"))
434 Записывает в Tags.ExternalBlending значение ComponentRegistry->NewTag(TEXT("External Blending"))
436 Записывает в SymbolicTags.CreatesEntities значение ComponentRegistry->NewTag(TEXT("~~ SYMBOLIC ~~ Creates Entities"))
438 Вызывает FinishedMask.SetAll({ Tags.NeedsUnlink, Tags.Finished })
441 Объявляет — FMutuallyInclusiveComponentParams ObjectKeyParams;
442 Записывает в ObjectKeyParams.CustomInitializer значение MakeUnique<FBoundObjectKeyInitializer>()
443 Записывает в ObjectKeyParams.Type значение EMutuallyInclusiveComponentType::Mandatory
445 Вызывает ComponentRegistry->Factories.DefineMutuallyInclusiveComponents(BoundObject, { BoundObjectKey }, MoveTemp(ObjectKeyParams))
449 Вызывает ComponentRegistry->Factories.DefineChildComponent(Tags.NeedsLink)
452 Вызывает ComponentRegistry->Factories.DefineChildComponent(Tags.RestoreState, Tags.RestoreState)
453 Вызывает ComponentRegistry->Factories.DefineChildComponent(Tags.IgnoreHierarchicalBias, Tags.IgnoreHierarchicalBias)
454 Вызывает ComponentRegistry->Factories.DefineChildComponent(Tags.BlendHierarchicalBias, Tags.BlendHierarchicalBias)
455 Вызывает ComponentRegistry->Factories.DefineChildComponent(Tags.AbsoluteBlend, Tags.AbsoluteBlend)
456 Вызывает ComponentRegistry->Factories.DefineChildComponent(Tags.RelativeBlend, Tags.RelativeBlend)
457 Вызывает ComponentRegistry->Factories.DefineChildComponent(Tags.AdditiveBlend, Tags.AdditiveBlend)
458 Вызывает ComponentRegistry->Factories.DefineChildComponent(Tags.OverrideBlend, Tags.OverrideBlend)
459 Вызывает ComponentRegistry->Factories.DefineChildComponent(Tags.AdditiveFromBaseBlend, Tags.AdditiveFromBaseBlend)
460 Вызывает ComponentRegistry->Factories.DefineChildComponent(Tags.AdditiveAnimation, Tags.AdditiveAnimation)
461 Вызывает ComponentRegistry->Factories.DefineChildComponent(Tags.FixedTime, Tags.FixedTime)
462 Вызывает ComponentRegistry->Factories.DefineChildComponent(Tags.PreRoll, Tags.PreRoll)
463 Вызывает ComponentRegistry->Factories.DefineChildComponent(Tags.SectionPreRoll,Tags.SectionPreRoll)
464 Вызывает ComponentRegistry->Factories.DefineChildComponent(Tags.AlwaysCacheInitialValue,Tags.AlwaysCacheInitialValue)
466 Вызывает ComponentRegistry->Factories.DefineMutuallyInclusiveComponent(Tags.SectionPreRoll,Tags.PreRoll)
468 Вызывает ComponentRegistry->Factories.DuplicateChildComponent(EvalTime)
469 Вызывает ComponentRegistry->Factories.DuplicateChildComponent(EvalSeconds)
470 Вызывает ComponentRegistry->Factories.DuplicateChildComponent(BaseValueEvalTime)
471 Вызывает ComponentRegistry->Factories.DuplicateChildComponent(BaseValueEvalSeconds)
473 Вызывает ComponentRegistry->Factories.DuplicateChildComponent(SequenceID)
474 Вызывает ComponentRegistry->Factories.DuplicateChildComponent(InstanceHandle)
475 Вызывает ComponentRegistry->Factories.DuplicateChildComponent(RootInstanceHandle)
476 Вызывает ComponentRegistry->Factories.DuplicateChildComponent(PropertyBinding)
477 Вызывает ComponentRegistry->Factories.DuplicateChildComponent(HierarchicalBias)
478 Вызывает ComponentRegistry->Factories.DuplicateChildComponent(BlendingOrder)
479 Вызывает ComponentRegistry->Factories.DuplicateChildComponent(BindingLifetime)
480 Вызывает ComponentRegistry->Factories.ConditionallyDuplicateChildComponent(GenericObjectBinding, FComponentMask({BindingLifetime}))
485 Вызывает ComponentRegistry->Factories.DefineChildComponent(FComponentTypeID::Invalid(), ParentEntity)
490 Вызывает ComponentRegistry->Factories.DuplicateChildComponent(BoolChannel)
491 Вызывает ComponentRegistry->Factories.DuplicateChildComponent(BoolResult)
492 Вызывает ComponentRegistry->Factories.DefineMutuallyInclusiveComponent(BoolChannel, BoolResult)
493 Вызывает ComponentRegistry->Factories.DefineMutuallyInclusiveComponent(BoolResult, EvalTime)
498 Вызывает ComponentRegistry->Factories.DuplicateChildComponent(ByteChannel)
499 Вызывает ComponentRegistry->Factories.DuplicateChildComponent(ByteResult)
500 Вызывает ComponentRegistry->Factories.DefineMutuallyInclusiveComponent(ByteChannel, ByteResult)
501 Вызывает ComponentRegistry->Factories.DefineMutuallyInclusiveComponent(ByteChannel, EvalTime)
503 Вызывает ComponentRegistry->Factories.DefineComplexInclusiveComponents( FComplexInclusivityFilter::All({ ByteResult, BaseValueEvalTime, Tags.AdditiveFromBaseBlend }), BaseByte)
510 Вызывает ComponentRegistry->Factories.DuplicateChildComponent(IntegerChannel)
511 Вызывает ComponentRegistry->Factories.DuplicateChildComponent(IntegerResult)
512 Вызывает ComponentRegistry->Factories.DefineMutuallyInclusiveComponent(IntegerChannel, IntegerResult)
513 Вызывает ComponentRegistry->Factories.DefineMutuallyInclusiveComponent(IntegerChannel, EvalTime)
515 Вызывает ComponentRegistry->Factories.DefineComplexInclusiveComponents( FComplexInclusivityFilter::All({ IntegerResult, BaseValueEvalTime, Tags.AdditiveFromBaseBlend }), BaseInteger)
522 Операция — static_assert( UE_ARRAY_COUNT(FloatChannel) == UE_ARRAY_COUNT(BaseDouble), "Base floats and float results should have the same size.");
525 Операция — static_assert( UE_ARRAY_COUNT(FloatChannel) == UE_ARRAY_COUNT(CachedInterpolation), "Float channel flags and flor channels should have the same size.");
530 Цикл — for (int32 Index = 0; Index < UE_ARRAY_COUNT(FloatChannel); ++Index)
532   Вызывает ComponentRegistry->Factories.DuplicateChildComponent(FloatChannel[Index])
533   Вызывает ComponentRegistry->Factories.DefineMutuallyInclusiveComponent(FloatChannel[Index], DoubleResult[Index])
534   Вызывает ComponentRegistry->Factories.DefineMutuallyInclusiveComponent(FloatChannel[Index], EvalTime)
535   Вызывает ComponentRegistry->Factories.DefineMutuallyInclusiveComponent(FloatChannel[Index], CachedInterpolation[Index])
541 Операция — static_assert( UE_ARRAY_COUNT(DoubleChannel) == UE_ARRAY_COUNT(BaseDouble), "Base doubles and double results should have the same size.");
544 Операция — static_assert( UE_ARRAY_COUNT(DoubleChannel) == UE_ARRAY_COUNT(CachedInterpolation), "Double channel flags and flor channels should have the same size.");
549 Цикл — for (int32 Index = 0; Index < UE_ARRAY_COUNT(DoubleChannel); ++Index)
551   Вызывает ComponentRegistry->Factories.DuplicateChildComponent(DoubleChannel[Index])
552   Вызывает ComponentRegistry->Factories.DuplicateChildComponent(DoubleResult[Index])
553   Вызывает ComponentRegistry->Factories.DefineMutuallyInclusiveComponent(DoubleChannel[Index], DoubleResult[Index])
554   Вызывает ComponentRegistry->Factories.DefineMutuallyInclusiveComponent(DoubleChannel[Index], EvalTime)
555   Вызывает ComponentRegistry->Factories.DefineMutuallyInclusiveComponent(DoubleChannel[Index], CachedInterpolation[Index])
561 Цикл — for (int32 Index = 0; Index < UE_ARRAY_COUNT(DoubleResult); ++Index)
563   Вызывает ResultToBase.Add(DoubleResult[Index], BaseDouble[Index])
567 Цикл — for (int32 Index = 0; Index < UE_ARRAY_COUNT(BaseDouble); ++Index)
569   Вызывает ComponentRegistry->Factories.DefineComplexInclusiveComponents( FComplexInclusivityFilter::All({ DoubleResult[Index], BaseValueEvalTime, Tags.AdditiveFromBaseBlend }), BaseDouble[Index])
576 Вызывает ComponentRegistry->Factories.DefineComplexInclusiveComponents( FComplexInclusivityFilter::All({ EvalSeconds, BaseValueEvalTime }), BaseValueEvalSeconds)
584 Вызывает ComponentRegistry->Factories.DuplicateChildComponent(Easing)
585 Вызывает ComponentRegistry->Factories.DuplicateChildComponent(HierarchicalEasingChannel)
588 Вызывает ComponentRegistry->Factories.DefineMutuallyInclusiveComponent(Easing, EvalTime)
589 Вызывает ComponentRegistry->Factories.DefineMutuallyInclusiveComponent(Easing, EasingResult)
595 Вызывает ComponentRegistry->Factories.DuplicateChildComponent(WeightChannel)
596 Вызывает ComponentRegistry->Factories.DuplicateChildComponent(WeightResult)
599 Вызывает ComponentRegistry->Factories.DefineMutuallyInclusiveComponent(WeightChannel, EvalTime)
600 Вызывает ComponentRegistry->Factories.DefineMutuallyInclusiveComponent(WeightChannel, WeightResult)
601 Вызывает ComponentRegistry->Factories.DefineMutuallyInclusiveComponent(WeightChannel, CachedWeightChannelInterpolation)
606 Вызывает ComponentRegistry->Factories.DefineMutuallyInclusiveComponent(HierarchicalEasingChannel, WeightAndEasingResult)
607 Вызывает ComponentRegistry->Factories.DefineMutuallyInclusiveComponent(EasingResult, WeightAndEasingResult)
608 Вызывает ComponentRegistry->Factories.DefineMutuallyInclusiveComponent(WeightResult, WeightAndEasingResult)
613 Вызывает ComponentRegistry->Factories.DuplicateChildComponent(StringChannel)
614 Вызывает ComponentRegistry->Factories.DuplicateChildComponent(StringResult)
616 Вызывает ComponentRegistry->Factories.DefineMutuallyInclusiveComponent(StringChannel, EvalTime)
617 Вызывает ComponentRegistry->Factories.DefineMutuallyInclusiveComponent(StringChannel, StringResult)
622 Вызывает ComponentRegistry->Factories.DuplicateChildComponent(TextChannel)
623 Вызывает ComponentRegistry->Factories.DuplicateChildComponent(TextResult)
625 Вызывает ComponentRegistry->Factories.DefineMutuallyInclusiveComponent(TextChannel, EvalTime)
626 Вызывает ComponentRegistry->Factories.DefineMutuallyInclusiveComponent(TextChannel, TextResult)
632 Вызывает ComponentRegistry->Factories.DuplicateChildComponent(ObjectPathChannel)
633 Вызывает ComponentRegistry->Factories.DuplicateChildComponent(ObjectResult)
636 Вызывает ComponentRegistry->Factories.DefineMutuallyInclusiveComponent(ObjectPathChannel, EvalTime)
637 Вызывает ComponentRegistry->Factories.DefineMutuallyInclusiveComponent(ObjectPathChannel, ObjectResult)
642 Объявляет — auto InitInput = [](const FMovieSceneTrackInstanceComponent& InInstance, FTrackInstanceInputComponent& OutInput) { OutInput.Section = InInstance.Owner; };
646 Вызывает ComponentRegistry->Factories.DefineChildComponent(TrackInstance, TrackInstanceInput, InitInput)
650 Вызывает ComponentRegistry->Factories.DefineChildComponent(EvaluationHook, EvaluationHook)
651 Вызывает ComponentRegistry->Factories.DefineMutuallyInclusiveComponent(EvaluationHook, EvalTime)
652 Вызывает ComponentRegistry->Factories.DefineMutuallyInclusiveComponent(EvaluationHook, EvaluationHookFlags)
655 Вызывает RequiresInstantiationMask.Set(Tags.NeedsLink)
```

<a id="sym-1467873"></a>

## UE::MovieScene::FBuiltInComponentTypes::FBuiltInComponentTypes::__anon09642f400102

Source/Runtime/MovieScene/Private/EntitySystem/BuiltInComponentTypes.cpp, строка 643 · function

```
UE::MovieScene::FBuiltInComponentTypes::FBuiltInComponentTypes::__anon09642f400102(const FMovieSceneTrackInstanceComponent& InInstance, FTrackInstanceInputComponent& OutInput)
```

Лямбда AST · строки 643–645

```
642 Захват лямбды — []
644 Записывает в OutInput.Section значение InInstance.Owner
```

<a id="sym-1467874"></a>

## UE::MovieScene::FBuiltInComponentTypes::~FBuiltInComponentTypes

Source/Runtime/MovieScene/Private/EntitySystem/BuiltInComponentTypes.cpp, строка 658 · function

```
UE::MovieScene::FBuiltInComponentTypes::~FBuiltInComponentTypes()
```

AST · строки 658–660

```
659 Пустое тело функции.
```

<a id="sym-1467875"></a>

## UE::MovieScene::FBuiltInComponentTypes::Destroy

Source/Runtime/MovieScene/Private/EntitySystem/BuiltInComponentTypes.cpp, строка 662 · function

```
void UE::MovieScene::FBuiltInComponentTypes::Destroy()
```

AST · строки 662–666

```
664 Вызывает GMovieSceneBuiltInComponentTypes.Reset()
665 Записывает в GMovieSceneBuiltInComponentTypesDestroyed значение true
```

<a id="sym-1467876"></a>

## UE::MovieScene::FBuiltInComponentTypes::Get

Source/Runtime/MovieScene/Private/EntitySystem/BuiltInComponentTypes.cpp, строка 668 · function

```
FBuiltInComponentTypes * UE::MovieScene::FBuiltInComponentTypes::Get()
```

AST · строки 668–676

```
670 Если (!GMovieSceneBuiltInComponentTypes.IsValid())
672   Вызывает check(!GMovieSceneBuiltInComponentTypesDestroyed)
673   Вызывает GMovieSceneBuiltInComponentTypes.Reset(new FBuiltInComponentTypes)
675 Возвращает GMovieSceneBuiltInComponentTypes.Get()
```

<a id="sym-1467877"></a>

## UE::MovieScene::FBuiltInComponentTypes::GetBaseValueComponentType

Source/Runtime/MovieScene/Private/EntitySystem/BuiltInComponentTypes.cpp, строка 678 · function

```
FComponentTypeID UE::MovieScene::FBuiltInComponentTypes::GetBaseValueComponentType(const FComponentTypeID & InResultComponentType)
```

AST · строки 678–685

```
680 Если (FComponentTypeID* BaseComponentType = ResultToBase.Find(InResultComponentType))
682   Возвращает *BaseComponentType
684 Возвращает FComponentTypeID::Invalid()
```

<a id="sym-1467878"></a>

## UE::MovieScene::FEntityAllocationIterator::FEntityAllocationIterator

Source/Runtime/MovieScene/Private/EntitySystem/EntityAllocationIterator.cpp, строка 13 · function

```
UE::MovieScene::FEntityAllocationIterator::FEntityAllocationIterator(const FEntityManager * InManager)
```

AST · строки 13–17

```
14 Инициализирует — : Filter(nullptr) , Manager(InManager) , AllocationIndex(Manager->EntityAllocationMasks.GetMaxIndex())
17 Пустое тело функции.
```

<a id="sym-1467879"></a>

## UE::MovieScene::FEntityAllocationIterator::FEntityAllocationIterator

Source/Runtime/MovieScene/Private/EntitySystem/EntityAllocationIterator.cpp, строка 19 · function

```
UE::MovieScene::FEntityAllocationIterator::FEntityAllocationIterator(const FEntityManager * InManager,const FEntityComponentFilter * InFilter)
```

AST · строки 19–25

```
20 Инициализирует — : Filter(InFilter) , Manager(InManager)
23 Вызывает Manager->EnterIteration()
24 Записывает в AllocationIndex значение FindMatchingAllocationStartingAt(0)
```

<a id="sym-1467880"></a>

## UE::MovieScene::FEntityAllocationIterator::FEntityAllocationIterator

Source/Runtime/MovieScene/Private/EntitySystem/EntityAllocationIterator.cpp, строка 27 · function

```
UE::MovieScene::FEntityAllocationIterator::FEntityAllocationIterator(FEntityAllocationIterator && RHS)
```

AST · строки 27–30

```
29 Записывает в *this значение MoveTemp(RHS)
```

<a id="sym-1467881"></a>

## UE::MovieScene::FEntityAllocationIterator::operator =

Source/Runtime/MovieScene/Private/EntitySystem/EntityAllocationIterator.cpp, строка 32 · function

```
FEntityAllocationIterator & UE::MovieScene::FEntityAllocationIterator::operator =(FEntityAllocationIterator && RHS)
```

Границы Ctags · строки 32–41

```
34 Записывает в Manager значение RHS.Manager
35 Записывает в Filter значение RHS.Filter
36 Записывает в AllocationIndex значение RHS.AllocationIndex
39 Записывает в RHS.Filter значение nullptr
40 Возвращает *this
```

<a id="sym-1467882"></a>

## UE::MovieScene::FEntityAllocationIterator::~FEntityAllocationIterator

Source/Runtime/MovieScene/Private/EntitySystem/EntityAllocationIterator.cpp, строка 43 · function

```
UE::MovieScene::FEntityAllocationIterator::~FEntityAllocationIterator()
```

AST · строки 43–49

```
45 Если (Filter)
47   Вызывает Manager->ExitIteration()
```

<a id="sym-1467883"></a>

## UE::MovieScene::FEntityAllocationIterator::operator !=

Source/Runtime/MovieScene/Private/EntitySystem/EntityAllocationIterator.cpp, строка 51 · function

```
bool UE::MovieScene::FEntityAllocationIterator::operator !=(const FEntityAllocationIterator & Other) const
```

Результат определяет оператор != для левого операнда AllocationIndex и правого операнда Other.AllocationIndex.

AST · строки 51–54

```
53 Возвращает AllocationIndex != Other.AllocationIndex
```

<a id="sym-1467884"></a>

## UE::MovieScene::FEntityAllocationIterator::operator ++

Source/Runtime/MovieScene/Private/EntitySystem/EntityAllocationIterator.cpp, строка 56 · function

```
FEntityAllocationIterator & UE::MovieScene::FEntityAllocationIterator::operator ++()
```

Границы Ctags · строки 56–60

```
58 Записывает в AllocationIndex значение FindMatchingAllocationStartingAt(AllocationIndex + 1)
59 Возвращает *this
```

<a id="sym-1467885"></a>

## UE::MovieScene::FEntityAllocationIterator::operator *

Source/Runtime/MovieScene/Private/EntitySystem/EntityAllocationIterator.cpp, строка 63 · function

```
FEntityAllocationIteratorItem UE::MovieScene::FEntityAllocationIterator::operator *() const
```

Возвращает результат FEntityAllocationIteratorItem с аргументами Manager, AllocationIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–66

```
65 Возвращает FEntityAllocationIteratorItem(Manager, AllocationIndex)
```

<a id="sym-1467886"></a>

## UE::MovieScene::FEntityAllocationIterator::FindMatchingAllocationStartingAt

Source/Runtime/MovieScene/Private/EntitySystem/EntityAllocationIterator.cpp, строка 69 · function

```
int32 UE::MovieScene::FEntityAllocationIterator::FindMatchingAllocationStartingAt(int32 Index) const
```

AST · строки 69–95

```
71 Объявляет — const FEntityComponentFilter& GlobalIterationFilter = Manager->GetGlobalIterationFilter();
72 Объявляет — const bool bHasGlobalFilter = GlobalIterationFilter.IsValid();
73 Цикл — for ( ; Index < Manager->EntityAllocationMasks.GetMaxIndex(); ++Index)
75   Если (!Manager->EntityAllocationMasks.IsAllocated(Index))
77     Переходит к следующей итерации — continue;
80   Если (bHasGlobalFilter == true)
82     Если (!GlobalIterationFilter.Match(Manager->EntityAllocationMasks[Index]))
84       Переходит к следующей итерации — continue;
88   Если (Filter->Match(Manager->EntityAllocationMasks[Index]) && Manager->EntityAllocations[Index]->Num() > 0)
90     Возвращает Index
94 Возвращает Index
```

<a id="sym-1467887"></a>

## UE::MovieScene::FEntityImportParams::GetObjectBindingID

Source/Runtime/MovieScene/Private/EntitySystem/IMovieSceneEntityProvider.cpp, строка 19 · function

```
FGuid UE::MovieScene::FEntityImportParams::GetObjectBindingID() const
```

AST · строки 19–22

```
21 Возвращает SharedMetaData ? SharedMetaData->ObjectBindingID : FGuid()
```

<a id="sym-1467888"></a>

## UE::MovieScene::FImportedEntity::Manufacture

Source/Runtime/MovieScene/Private/EntitySystem/IMovieSceneEntityProvider.cpp, строка 24 · function

```
FMovieSceneEntityID UE::MovieScene::FImportedEntity::Manufacture(const FEntityImportParams & Params,FEntityManager * EntityManager)
```

AST · строки 24–67

```
26 Объявляет — using namespace MovieScene;
28 Объявляет — FBuiltInComponentTypes* Components = FBuiltInComponentTypes::Get();
30 Объявляет — auto BaseBuilder = FEntityBuilder() .AddTag(Components->Tags.NeedsLink) .AddTag(Components->Tags.ImportedEntity) .AddTagConditional(Components->Tags.AlwaysCacheInitialValue, Params.Sequence.bDynamicWeighting) .AddConditional(Components->SequenceID, Params.Sequence.SequenceID, Params.Sequence.SequenceID != MovieSceneSequenceID::Root) .AddConditional(Components->RootInstanceHandle, Params.Sequence.RootInstanceHandle, Params.Sequence.RootInstanceHandle.IsValid()) .AddConditional(Components->InstanceHandle, Params.Sequence.InstanceHandle, Params.Sequence.InstanceHandle.IsValid()) .AddConditional(Components->Condition, Params.EntityMetaData ? Params.EntityMetaData->Condition.Get() : nullptr, Params.EntityMetaData && Params.EntityMetaData->Condition.IsValid());
39 Объявляет — FEntityAllocationWriteContext WriteContext(*EntityManager);
41 Объявляет — bool bAddMutualComponents = false;
43 Объявляет — FComponentMask NewMask;
44 Вызывает BaseBuilder.GenerateType(EntityManager, NewMask, bAddMutualComponents)
45 Перебор — for (TInlineValue<IEntityBuilder>& Builder : Builders)
47   Вызывает Builder->GenerateType(EntityManager, NewMask, bAddMutualComponents)
50 Объявляет — FMutualComponentInitializers MutualInitializers;
51 Объявляет — EMutuallyInclusiveComponentType MutualTypes = bAddMutualComponents ? EMutuallyInclusiveComponentType::All : EMutuallyInclusiveComponentType::Mandatory;
52 Вызывает EntityManager->GetComponents()->Factories.ComputeMutuallyInclusiveComponents(MutualTypes, NewMask, MutualInitializers)
54 Объявляет — FEntityInfo NewEntity = EntityManager->AllocateEntity(NewMask);
56 Вызывает BaseBuilder.Initialize(EntityManager, NewEntity)
57 Перебор — for (TInlineValue<IEntityBuilder>& Builder : Builders)
59   Вызывает Builder->Initialize(EntityManager, NewEntity)
64 Вызывает MutualInitializers.Execute(NewEntity.Data.AsRange(), WriteContext)
66 Возвращает NewEntity.EntityID
```

<a id="sym-1467889"></a>

## IMovieSceneEntityProvider::ImportEntity

Source/Runtime/MovieScene/Private/EntitySystem/IMovieSceneEntityProvider.cpp, строка 72 · function

```
void IMovieSceneEntityProvider::ImportEntity(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

Передаёт управление ImportEntityImpl с аргументами EntityLinker, Params, OutImportedEntity. Сам вызов записан как отдельная инструкция.

AST · строки 72–75

```
74 Вызывает ImportEntityImpl(EntityLinker, Params, OutImportedEntity)
```

<a id="sym-1467890"></a>

## IMovieSceneEntityProvider::InterrogateEntity

Source/Runtime/MovieScene/Private/EntitySystem/IMovieSceneEntityProvider.cpp, строка 77 · function

```
void IMovieSceneEntityProvider::InterrogateEntity(UMovieSceneEntitySystemLinker * EntityLinker,const FEntityImportParams & Params,FImportedEntity * OutImportedEntity)
```

Передаёт управление InterrogateEntityImpl с аргументами EntityLinker, Params, OutImportedEntity. Сам вызов записан как отдельная инструкция.

AST · строки 77–80

```
79 Вызывает InterrogateEntityImpl(EntityLinker, Params, OutImportedEntity)
```

<a id="sym-1467891"></a>

## UE::MovieScene::IEntitySystemScheduler::AddNullTask

Source/Runtime/MovieScene/Private/EntitySystem/IMovieSceneTaskScheduler.cpp, строка 9 · function

```
FTaskID UE::MovieScene::IEntitySystemScheduler::AddNullTask()
```

AST · строки 9–12

```
11 Возвращает static_cast<FEntitySystemScheduler*>(this)->AddNullTask()
```

<a id="sym-1467892"></a>

## UE::MovieScene::IEntitySystemScheduler::AddTask

Source/Runtime/MovieScene/Private/EntitySystem/IMovieSceneTaskScheduler.cpp, строка 14 · function

```
FTaskID UE::MovieScene::IEntitySystemScheduler::AddTask(const FTaskParams & InParams,TSharedPtr<ITaskContext> InTaskContext,TaskFunctionPtr InTaskFunction)
```

AST · строки 14–17

```
16 Возвращает static_cast<FEntitySystemScheduler*>(this)->AddTask(InParams, InTaskContext, InTaskFunction)
```

<a id="sym-1467893"></a>

## UE::MovieScene::IEntitySystemScheduler::CreateForkedAllocationTask

Source/Runtime/MovieScene/Private/EntitySystem/IMovieSceneTaskScheduler.cpp, строка 19 · function

```
FTaskID UE::MovieScene::IEntitySystemScheduler::CreateForkedAllocationTask(const FTaskParams & InParams,TSharedPtr<ITaskContext> InTaskContext,TaskFunctionPtr InTaskFunction,TFunctionRef<void (FEntityAllocationIteratorItem,TArray<FPreLockedDataPtr> &)> InPreLockFunc,const FEntityComponentFilter & Filter,const FComponentMask & ReadDeps,const FComponentMask & WriteDeps)
```

AST · строки 19–22

```
21 Возвращает static_cast<FEntitySystemScheduler*>(this)->CreateForkedAllocationTask(InParams, InTaskContext, InTaskFunction, InPreLockFunc, Filter, ReadDeps, WriteDeps)
```

<a id="sym-1467894"></a>

## UE::MovieScene::IEntitySystemScheduler::AddPrerequisite

Source/Runtime/MovieScene/Private/EntitySystem/IMovieSceneTaskScheduler.cpp, строка 24 · function

```
void UE::MovieScene::IEntitySystemScheduler::AddPrerequisite(FTaskID Prerequisite,FTaskID Subsequent)
```

AST · строки 24–27

```
26 Возвращает static_cast<FEntitySystemScheduler*>(this)->AddPrerequisite(Prerequisite, Subsequent)
```

<a id="sym-1467895"></a>

## UE::MovieScene::IEntitySystemScheduler::AddChildBack

Source/Runtime/MovieScene/Private/EntitySystem/IMovieSceneTaskScheduler.cpp, строка 29 · function

```
void UE::MovieScene::IEntitySystemScheduler::AddChildBack(FTaskID Parent,FTaskID Child)
```

AST · строки 29–32

```
31 Возвращает static_cast<FEntitySystemScheduler*>(this)->AddChildBack(Parent, Child)
```

<a id="sym-1467896"></a>

## UE::MovieScene::IEntitySystemScheduler::AddChildFront

Source/Runtime/MovieScene/Private/EntitySystem/IMovieSceneTaskScheduler.cpp, строка 34 · function

```
void UE::MovieScene::IEntitySystemScheduler::AddChildFront(FTaskID Parent,FTaskID Child)
```

AST · строки 34–37

```
36 Возвращает static_cast<FEntitySystemScheduler*>(this)->AddChildFront(Parent, Child)
```

<a id="sym-1467897"></a>

## UMovieSceneBindingLifetimeSystem::UMovieSceneBindingLifetimeSystem

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneBindingLifetimeSystem.cpp, строка 30 · function

```
UMovieSceneBindingLifetimeSystem::UMovieSceneBindingLifetimeSystem(const FObjectInitializer & ObjInit)
```

AST · строки 30–44

```
31 Инициализирует — : Super(ObjInit)
33 Объявляет — using namespace UE::MovieScene;
35 Записывает в Phase значение UE::MovieScene::ESystemPhase::Spawn | UE::MovieScene::ESystemPhase::Instantiation
36 Объявляет — FBuiltInComponentTypes* BuiltInComponentTypes = FBuiltInComponentTypes::Get();
37 Записывает в RelevantComponent значение BuiltInComponentTypes->BindingLifetime
39 Если (HasAnyFlags(RF_ClassDefaultObject))
41   Вызывает DefineImplicitPrerequisite(GetClass(), UMovieSceneSpawnablesSystem::StaticClass())
42   Вызывает DefineImplicitPrerequisite(UMovieSceneGenericBoundObjectInstantiator::StaticClass(), GetClass())
```

<a id="sym-1467898"></a>

## UMovieSceneBindingLifetimeSystem::OnRun

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneBindingLifetimeSystem.cpp, строка 46 · function

```
void UMovieSceneBindingLifetimeSystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

AST · строки 46–156

```
48 Объявляет — using namespace UE::MovieScene;
49 Объявляет — FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
51 Если (!Linker->EntityManager.Contains(FEntityComponentFilter().Any({ BuiltInComponents->Tags.NeedsLink, BuiltInComponents->Tags.NeedsUnlink })))
53   Завершает вызов без значения
56 Объявляет — FInstanceRegistry* InstanceRegistry = Linker->GetInstanceRegistry();
57 Объявляет — TSharedRef<FMovieSceneEntitySystemRunner> Runner = Linker->GetRunner();
59 Если (Runner->GetCurrentPhase() == ESystemPhase::Spawn)
61   Объявляет — bool bLink = false;
62   Объявляет — auto SetBindingActivation = [InstanceRegistry, &bLink](FMovieSceneEntityID EntityID, FGuid ObjectBindingID, const UObject* const* OptionalBoundObject, FInstanceHandle InstanceHandle, const FMovieSceneBindingLifetimeComponentData& BindingLifetime) { const FSequenceInstance& SequenceInstance = InstanceRegistry->GetInstance(InstanceHandle); FMovieSceneSequenceID SequenceID = SequenceInstance.GetSequenceID(); TSharedRef<const FSharedPlaybackState> SharedPlaybackState = SequenceInstance.GetSharedPlaybackState(); FMovieSceneEvaluationState* EvaluationState = SharedPlaybackState->FindCapability<FMovieSceneEvaluationState>(); IMovieScenePlayer* Player = FPlayerIndexPlaybackCapability::GetPlayer(SharedPlaybackState); if (EvaluationState) { // For now we use the linking/unlinking of the inactive ranges to set the binding activations if (BindingLifetime.BindingLifetimeState == EMovieSceneBindingLifetimeState::Inactive) { EvaluationState->SetBindingActivation(ObjectBindingID, SequenceID, !bLink); } else if (!bLink) { if (OptionalBoundObject) { if (UObject* BoundObject = const_cast<UObject*>(*OptionalBoundObject)) { if (BoundObject->Implements<UMovieSceneBindingEventReceiverInterface>()) { const TScriptInterface<IMovieSceneBindingEventReceiverInterface> BindingEventReceiver = BoundObject; if (BindingEventReceiver.GetObject() && Player) { FMovieSceneObjectBindingID BindingID = UE::MovieScene::FRelativeObjectBindingID(MovieSceneSequenceID::Root, SequenceID, ObjectBindingID, SharedPlaybackState); // The OnBound event is handled by the BindingLifetimeActivationSystem IMovieSceneBindingEventReceiverInterface::Execute_OnObjectUnboundBySequencer(BindingEventReceiver.GetObject(), Cast<UMovieSceneSequencePlayer>(Player->AsUObject()), BindingID); } } } } // Invalidate the binding, forcing it to be rebound EvaluationState->Invalidate(ObjectBindingID, SequenceID); } } };
102   Вызывает FEntityTaskBuilder() .ReadEntityIDs() .Read(BuiltInComponents->GenericObjectBinding) .ReadOptional(BuiltInComponents->BoundObject) .Read(BuiltInComponents->InstanceHandle) .Read(BuiltInComponents->BindingLifetime) .FilterAll({ BuiltInComponents->Tags.NeedsUnlink }) .Iterate_PerEntity(&Linker->EntityManager, SetBindingActivation)
112   Записывает в bLink значение true
113   Вызывает FEntityTaskBuilder() .ReadEntityIDs() .Read(BuiltInComponents->GenericObjectBinding) .ReadOptional(BuiltInComponents->BoundObject) .Read(BuiltInComponents->InstanceHandle) .Read(BuiltInComponents->BindingLifetime) .FilterAll({ BuiltInComponents->Tags.NeedsLink }) .Iterate_PerEntity(&Linker->EntityManager, SetBindingActivation)
122 Иначе
124   Объявляет — auto SendBoundMessage = [InstanceRegistry](FMovieSceneEntityID EntityID, FGuid ObjectBindingID, FInstanceHandle InstanceHandle, const FMovieSceneBindingLifetimeComponentData& BindingLifetime, UObject* BoundObject) { const FSequenceInstance& SequenceInstance = InstanceRegistry->GetInstance(InstanceHandle); FMovieSceneSequenceID SequenceID = SequenceInstance.GetSequenceID(); TSharedRef<const FSharedPlaybackState> SharedPlaybackState = SequenceInstance.GetSharedPlaybackState(); IMovieScenePlayer* Player = FPlayerIndexPlaybackCapability::GetPlayer(SharedPlaybackState); // For now we use the linking/unlinking of the inactive ranges to set the binding activations if (BindingLifetime.BindingLifetimeState == EMovieSceneBindingLifetimeState::Active) { if (BoundObject && BoundObject->Implements<UMovieSceneBindingEventReceiverInterface>()) { TScriptInterface<IMovieSceneBindingEventReceiverInterface> BindingEventReceiver = BoundObject; if (BindingEventReceiver.GetObject() && Player) { FMovieSceneObjectBindingID BindingID = UE::MovieScene::FRelativeObjectBindingID(MovieSceneSequenceID::Root, SequenceID, ObjectBindingID, SharedPlaybackState); // The OnBound event is handled by the BindingLifetimeActivationSystem IMovieSceneBindingEventReceiverInterface::Execute_OnObjectBoundBySequencer(BindingEventReceiver.GetObject(), Cast<UMovieSceneSequencePlayer>(Player->AsUObject()), BindingID); } } } };
147   Вызывает FEntityTaskBuilder() .ReadEntityIDs() .Read(BuiltInComponents->GenericObjectBinding) .Read(BuiltInComponents->InstanceHandle) .Read(BuiltInComponents->BindingLifetime) .Read(BuiltInComponents->BoundObject) .FilterAll({ BuiltInComponents->Tags.NeedsLink }) .Iterate_PerEntity(&Linker->EntityManager, SendBoundMessage)
```

<a id="sym-1467899"></a>

## UMovieSceneBindingLifetimeSystem::OnRun::__anonf7d613de0102

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneBindingLifetimeSystem.cpp, строка 63 · function

```
UMovieSceneBindingLifetimeSystem::OnRun::__anonf7d613de0102(FMovieSceneEntityID EntityID, FGuid ObjectBindingID, const UObject* const* OptionalBoundObject, FInstanceHandle InstanceHandle, const FMovieSceneBindingLifetimeComponentData& BindingLifetime)
```

Лямбда AST · строки 63–100

```
62 Захват лямбды — [InstanceRegistry, &bLink]
64 Объявляет — const FSequenceInstance& SequenceInstance = InstanceRegistry->GetInstance(InstanceHandle);
66 Объявляет — FMovieSceneSequenceID SequenceID = SequenceInstance.GetSequenceID();
67 Объявляет — TSharedRef<const FSharedPlaybackState> SharedPlaybackState = SequenceInstance.GetSharedPlaybackState();
68 Объявляет — FMovieSceneEvaluationState* EvaluationState = SharedPlaybackState->FindCapability<FMovieSceneEvaluationState>();
69 Объявляет — IMovieScenePlayer* Player = FPlayerIndexPlaybackCapability::GetPlayer(SharedPlaybackState);
70 Если (EvaluationState)
73   Если (BindingLifetime.BindingLifetimeState == EMovieSceneBindingLifetimeState::Inactive)
75     Вызывает EvaluationState->SetBindingActivation(ObjectBindingID, SequenceID, !bLink)
77   Иначе
77     Если (!bLink)
79       Если (OptionalBoundObject)
81         Если (UObject* BoundObject = const_cast<UObject*>(*OptionalBoundObject))
83           Если (BoundObject->Implements<UMovieSceneBindingEventReceiverInterface>())
85             Объявляет — const TScriptInterface<IMovieSceneBindingEventReceiverInterface> BindingEventReceiver = BoundObject;
86             Если (BindingEventReceiver.GetObject() && Player)
88               Объявляет — FMovieSceneObjectBindingID BindingID = UE::MovieScene::FRelativeObjectBindingID(MovieSceneSequenceID::Root, SequenceID, ObjectBindingID, SharedPlaybackState);
90               Вызывает IMovieSceneBindingEventReceiverInterface::Execute_OnObjectUnboundBySequencer(BindingEventReceiver.GetObject(), Cast<UMovieSceneSequencePlayer>(Player->AsUObject()), BindingID)
97       Вызывает EvaluationState->Invalidate(ObjectBindingID, SequenceID)
```

<a id="sym-1467900"></a>

## UMovieSceneBindingLifetimeSystem::OnRun::__anonf7d613de0202

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneBindingLifetimeSystem.cpp, строка 125 · function

```
UMovieSceneBindingLifetimeSystem::OnRun::__anonf7d613de0202(FMovieSceneEntityID EntityID, FGuid ObjectBindingID, FInstanceHandle InstanceHandle, const FMovieSceneBindingLifetimeComponentData& BindingLifetime, UObject* BoundObject)
```

Лямбда AST · строки 125–145

```
124 Захват лямбды — [InstanceRegistry]
126 Объявляет — const FSequenceInstance& SequenceInstance = InstanceRegistry->GetInstance(InstanceHandle);
128 Объявляет — FMovieSceneSequenceID SequenceID = SequenceInstance.GetSequenceID();
129 Объявляет — TSharedRef<const FSharedPlaybackState> SharedPlaybackState = SequenceInstance.GetSharedPlaybackState();
130 Объявляет — IMovieScenePlayer* Player = FPlayerIndexPlaybackCapability::GetPlayer(SharedPlaybackState);
132 Если (BindingLifetime.BindingLifetimeState == EMovieSceneBindingLifetimeState::Active)
134   Если (BoundObject && BoundObject->Implements<UMovieSceneBindingEventReceiverInterface>())
136     Объявляет — TScriptInterface<IMovieSceneBindingEventReceiverInterface> BindingEventReceiver = BoundObject;
137     Если (BindingEventReceiver.GetObject() && Player)
139       Объявляет — FMovieSceneObjectBindingID BindingID = UE::MovieScene::FRelativeObjectBindingID(MovieSceneSequenceID::Root, SequenceID, ObjectBindingID, SharedPlaybackState);
141       Вызывает IMovieSceneBindingEventReceiverInterface::Execute_OnObjectBoundBySequencer(BindingEventReceiver.GetObject(), Cast<UMovieSceneSequencePlayer>(Player->AsUObject()), BindingID)
```

<a id="sym-1467901"></a>

## UMovieSceneBlenderSystem::GetBlenderSystemClass

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneBlenderSystem.cpp, строка 19 · function

```
TSubclassOf<UMovieSceneBlenderSystem> UMovieSceneBlenderSystem::GetBlenderSystemClass(FMovieSceneBlenderSystemID InSystemID)
```

AST · строки 19–25

```
21 Объявляет — using namespace UE::MovieScene;
23 Объявляет — TSubclassOf<UMovieSceneBlenderSystem>* BlenderClass = GBlenderSystemRegistry.Find(InSystemID);
24 Возвращает BlenderClass ? *BlenderClass : TSubclassOf<UMovieSceneBlenderSystem>()
```

<a id="sym-1467902"></a>

## UMovieSceneBlenderSystem::UMovieSceneBlenderSystem

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneBlenderSystem.cpp, строка 27 · function

```
UMovieSceneBlenderSystem::UMovieSceneBlenderSystem(const FObjectInitializer & ObjInit)
```

AST · строки 27–57

```
28 Инициализирует — : Super(ObjInit)
30 Объявляет — using namespace UE::MovieScene;
32 Записывает в SystemCategories значение UE::MovieScene::EEntitySystemCategory::BlenderSystems
33 Записывает в SelectionPriority значение DefaultPriority
35 Если (HasAnyFlags(RF_ClassDefaultObject))
38   Если (GetClass() != UMovieSceneBlenderSystem::StaticClass())
41     Записывает в SystemID значение FMovieSceneBlenderSystemID(GBlenderSystemRegistry.Num())
42     Вызывает GBlenderSystemRegistry.Add(SystemID, GetClass())
44     Объявляет — FComponentRegistry* ComponentRegistry = UMovieSceneEntitySystemLinker::GetComponents();
45     Записывает в BlenderTypeTag значение ComponentRegistry->NewTag(*GetName())
48 Иначе
50   Объявляет — UMovieSceneBlenderSystem* CDO = GetClass()->GetDefaultObject<UMovieSceneBlenderSystem>();
52   Записывает в SystemID значение CDO->SystemID
53   Записывает в BlenderTypeTag значение CDO->BlenderTypeTag
55   Вызывает checkf(SystemID.IsValid(), TEXT("Blender system wasn't registered correctly on init!"))
```

<a id="sym-1467903"></a>

## UMovieSceneBlenderSystem::GetBlenderSystemID

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneBlenderSystem.cpp, строка 59 · function

```
FMovieSceneBlenderSystemID UMovieSceneBlenderSystem::GetBlenderSystemID() const
```

AST · строки 59–62

```
61 Возвращает SystemID
```

<a id="sym-1467904"></a>

## UMovieSceneBlenderSystem::AllocateBlendChannel

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneBlenderSystem.cpp, строка 64 · function

```
FMovieSceneBlendChannelID UMovieSceneBlenderSystem::AllocateBlendChannel()
```

AST · строки 64–74

```
66 Объявляет — int32 NewBlendChannel = AllocatedBlendChannels.FindAndSetFirstZeroBit();
67 Если (NewBlendChannel == INDEX_NONE)
69   Записывает в NewBlendChannel значение AllocatedBlendChannels.Add(true)
72 Вызывает checkf(NewBlendChannel < TNumericLimits<uint16>::Max(), TEXT("Maximum number of active blends reached - this indicates either a leak, or more than 65535 blend channels are genuinely required"))
73 Возвращает FMovieSceneBlendChannelID { SystemID, static_cast<uint16>(NewBlendChannel) }
```

<a id="sym-1467905"></a>

## UMovieSceneBlenderSystem::ReleaseBlendChannel

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneBlenderSystem.cpp, строка 77 · function

```
void UMovieSceneBlenderSystem::ReleaseBlendChannel(FMovieSceneBlendChannelID BlendID)
```

AST · строки 77–81

```
79 Вызывает ensureMsgf(BlendID.SystemID == SystemID, TEXT("This given blend channel wasn't allocated by this blender system!"))
80 Записывает в AllocatedBlendChannels[BlendID.ChannelID] значение false
```

<a id="sym-1467906"></a>

## UMovieSceneBlenderSystem::IsRelevantImpl

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneBlenderSystem.cpp, строка 84 · function

```
bool UMovieSceneBlenderSystem::IsRelevantImpl(UMovieSceneEntitySystemLinker * InLinker) const
```

AST · строки 84–87

```
86 Возвращает AllocatedBlendChannels.Find(true) != INDEX_NONE
```

<a id="sym-1467907"></a>

## UMovieSceneBlenderSystem::CompactBlendChannels

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneBlenderSystem.cpp, строка 90 · function

```
void UMovieSceneBlenderSystem::CompactBlendChannels()
```

AST · строки 90–102

```
93 Объявляет — const int32 LastBlendIndex = AllocatedBlendChannels.FindLast(true);
94 Если (LastBlendIndex == INDEX_NONE)
96   Вызывает AllocatedBlendChannels.Empty()
98 Иначе
98   Если (LastBlendIndex < AllocatedBlendChannels.Num() - 1)
100     Вызывает AllocatedBlendChannels.RemoveAt(LastBlendIndex + 1, AllocatedBlendChannels.Num() - LastBlendIndex - 1)
```

<a id="sym-1467908"></a>

## FMovieSceneBlendChannelID::GetSystemClass

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneBlenderSystemTypes.cpp, строка 9 · function

```
TSubclassOf<UMovieSceneBlenderSystem> FMovieSceneBlendChannelID::GetSystemClass() const
```

Возвращает результат UMovieSceneBlenderSystem::GetBlenderSystemClass с аргументами SystemID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 9–12

```
11 Возвращает UMovieSceneBlenderSystem::GetBlenderSystemClass(SystemID)
```

<a id="sym-1467909"></a>

## FMovieSceneBlendChannelID::FindSystem

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneBlenderSystemTypes.cpp, строка 14 · function

```
UMovieSceneBlenderSystem * FMovieSceneBlendChannelID::FindSystem(const UMovieSceneEntitySystemLinker * Linker) const
```

AST · строки 14–18

```
16 Объявляет — TSubclassOf<UMovieSceneBlenderSystem> SystemClass = GetSystemClass();
17 Возвращает CastChecked<UMovieSceneBlenderSystem>(Linker->FindSystem(SystemClass))
```

<a id="sym-1467910"></a>

## UMovieSceneGenericBoundObjectInstantiator::UMovieSceneGenericBoundObjectInstantiator

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneBoundObjectInstantiator.cpp, строка 17 · function

```
UMovieSceneGenericBoundObjectInstantiator::UMovieSceneGenericBoundObjectInstantiator(const FObjectInitializer & ObjInit)
```

AST · строки 17–30

```
18 Инициализирует — : Super(ObjInit)
20 Объявляет — using namespace UE::MovieScene;
22 Объявляет — FBuiltInComponentTypes* Components = FBuiltInComponentTypes::Get();
23 Записывает в RelevantComponent значение Components->GenericObjectBinding
25 Если (HasAnyFlags(RF_ClassDefaultObject))
27   Вызывает DefineComponentProducer(GetClass(), Components->BoundObject)
28   Вызывает DefineComponentProducer(GetClass(), Components->SymbolicTags.CreatesEntities)
```

<a id="sym-1467911"></a>

## UMovieSceneGenericBoundObjectInstantiator::OnRun

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneBoundObjectInstantiator.cpp, строка 32 · function

```
void UMovieSceneGenericBoundObjectInstantiator::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

AST · строки 32–51

```
34 Объявляет — using namespace UE::MovieScene;
36 Объявляет — FBuiltInComponentTypes* Components = FBuiltInComponentTypes::Get();
38 Вызывает UnlinkStaleObjectBindings(Components->GenericObjectBinding)
40 Объявляет — FBoundObjectTask BoundObjectTask(Linker);
43 Вызывает FEntityTaskBuilder() .ReadEntityIDs() .Read(Components->InstanceHandle) .Read(Components->GenericObjectBinding) .ReadOptional(Components->BoundObjectResolver) .FilterAny({ Components->Tags.NeedsLink, Components->Tags.HasUnresolvedBinding }) .FilterNone({ Components->Tags.NeedsUnlink }) .RunInline_PerAllocation(&Linker->EntityManager, BoundObjectTask)
```

<a id="sym-1467912"></a>

## UMovieSceneBoundSceneComponentInstantiator::UMovieSceneBoundSceneComponentInstantiator

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneBoundSceneComponentInstantiator.cpp, строка 24 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UMovieSceneBoundSceneComponentInstantiator::UMovieSceneBoundSceneComponentInstantiator(const FObjectInitializer & ObjInit)
```

AST · строки 24–36

```
25 Инициализирует — : Super(ObjInit)
27 Объявляет — using namespace UE::MovieScene;
29 Объявляет — FBuiltInComponentTypes* Components = FBuiltInComponentTypes::Get();
30 Записывает в RelevantComponent значение Components->SceneComponentBinding
32 Если (HasAnyFlags(RF_ClassDefaultObject))
34   Вызывает DefineImplicitPrerequisite(GetClass(), UMovieSceneGenericBoundObjectInstantiator::StaticClass())
```

<a id="sym-1467913"></a>

## UMovieSceneBoundSceneComponentInstantiator::OnRun

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneBoundSceneComponentInstantiator.cpp, строка 38 · function

```
void UMovieSceneBoundSceneComponentInstantiator::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

AST · строки 38–72

```
40 Объявляет — using namespace UE::MovieScene;
42 Объявляет — FBuiltInComponentTypes* Components = FBuiltInComponentTypes::Get();
44 Объявляет — struct FSceneComponentBindingMutation : IMovieSceneEntityMutation { virtual void CreateMutation(FEntityManager* EntityManager, FComponentMask* InOutEntityComponentTypes) const override { FBuiltInComponentTypes* Components = FBuiltInComponentTypes::Get(); InOutEntityComponentTypes->SetAll({ Components->GenericObjectBinding, Components->BoundObjectResolver }); } virtual void InitializeAllocation(FEntityAllocation* Allocation, const FComponentMask& AllocationType) const { FBuiltInComponentTypes* Components = FBuiltInComponentTypes::Get(); const FGuid* SceneComponentBindings = Allocation->ReadComponents(Components->SceneComponentBinding).AsPtr(); FGuid* GenericObjectBindings = Allocation->WriteComponents(Components->GenericObjectBinding, FEntityAllocationWriteContext::NewAllocation()).AsPtr(); FBoundObjectResolver* BoundObjectResolvers = Allocation->WriteComponents(Components->BoundObjectResolver, FEntityAllocationWriteContext::NewAllocation()).AsPtr(); const int32 Num = Allocation->Num(); FMemory::Memcpy(GenericObjectBindings, SceneComponentBindings, sizeof(FGuid)*Num); for (int32 Index = 0; Index < Num; ++Index) { BoundObjectResolvers[Index] = MovieSceneHelpers::ResolveSceneComponentBoundObject; } } } Mutation;
70 Вызывает Linker->EntityManager.MutateAll( FEntityComponentFilter().All({ Components->SceneComponentBinding }), Mutation)
```

<a id="sym-1467914"></a>

## UMovieSceneBoundSceneComponentInstantiator::OnRun::FSceneComponentBindingMutation::CreateMutation

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneBoundSceneComponentInstantiator.cpp, строка 46 · function

```
void UMovieSceneBoundSceneComponentInstantiator::OnRun::FSceneComponentBindingMutation::CreateMutation(FEntityManager * EntityManager,FComponentMask * InOutEntityComponentTypes) const
```

AST · строки 46–50

```
48 Объявляет — FBuiltInComponentTypes* Components = FBuiltInComponentTypes::Get();
49 Вызывает InOutEntityComponentTypes->SetAll({ Components->GenericObjectBinding, Components->BoundObjectResolver })
```

<a id="sym-1467915"></a>

## UMovieSceneBoundSceneComponentInstantiator::OnRun::FSceneComponentBindingMutation::InitializeAllocation

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneBoundSceneComponentInstantiator.cpp, строка 51 · function

```
void UMovieSceneBoundSceneComponentInstantiator::OnRun::FSceneComponentBindingMutation::InitializeAllocation(FEntityAllocation * Allocation,const FComponentMask & AllocationType) const
```

AST · строки 51–66

```
53 Объявляет — FBuiltInComponentTypes* Components = FBuiltInComponentTypes::Get();
55 Объявляет — const FGuid* SceneComponentBindings = Allocation->ReadComponents(Components->SceneComponentBinding).AsPtr();
56 Объявляет — FGuid* GenericObjectBindings = Allocation->WriteComponents(Components->GenericObjectBinding, FEntityAllocationWriteContext::NewAllocation()).AsPtr();
57 Объявляет — FBoundObjectResolver* BoundObjectResolvers = Allocation->WriteComponents(Components->BoundObjectResolver, FEntityAllocationWriteContext::NewAllocation()).AsPtr();
59 Объявляет — const int32 Num = Allocation->Num();
60 Вызывает FMemory::Memcpy(GenericObjectBindings, SceneComponentBindings, sizeof(FGuid)*Num)
62 Цикл — for (int32 Index = 0; Index < Num; ++Index)
64   Записывает в BoundObjectResolvers[Index] значение MovieSceneHelpers::ResolveSceneComponentBoundObject
```

<a id="sym-1467916"></a>

## UE::MovieScene::FCachedEntityManagerState::Update

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneCachedEntityFilterResult.cpp, строка 12 · function

```
ECachedEntityManagerState UE::MovieScene::FCachedEntityManagerState::Update(const FEntityManager & InEntityManager)
```

AST · строки 12–21

```
14 Если (InEntityManager.HasStructureChangedSince(LastSystemVersion))
16   Записывает в LastSystemVersion значение InEntityManager.GetSystemSerial()
17   Возвращает ECachedEntityManagerState::Stale
20 Возвращает ECachedEntityManagerState::UpToDate
```

<a id="sym-1467917"></a>

## UE::MovieScene::FCachedEntityFilterResult_Match::Matches

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneCachedEntityFilterResult.cpp, строка 24 · function

```
bool UE::MovieScene::FCachedEntityFilterResult_Match::Matches(const FEntityManager & InEntityManager)
```

AST · строки 24–32

```
26 Если (Cache.Update(InEntityManager) == ECachedEntityManagerState::Stale)
28   Записывает в bContainsMatch значение InEntityManager.Contains(Filter)
31 Возвращает bContainsMatch
```

<a id="sym-1467918"></a>

## UE::MovieScene::FCachedEntityFilterResult_Match::Invalidate

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneCachedEntityFilterResult.cpp, строка 34 · function

```
void UE::MovieScene::FCachedEntityFilterResult_Match::Invalidate()
```

AST · строки 34–38

```
36 Вызывает Cache.Invalidate()
37 Записывает в bContainsMatch значение false
```

<a id="sym-1467919"></a>

## UE::MovieScene::FCachedEntityFilterResult_Allocations::GetMatchingAllocations

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneCachedEntityFilterResult.cpp, строка 43 · function

```
TArrayView<FEntityAllocation * const> UE::MovieScene::FCachedEntityFilterResult_Allocations::GetMatchingAllocations(const FEntityManager & InEntityManager)
```

AST · строки 43–55

```
45 Если (Cache.Update(InEntityManager) == ECachedEntityManagerState::Stale)
47   Вызывает MatchedEntityAllocations.Empty()
48   Перебор — for (FEntityAllocation* Allocation : InEntityManager.Iterate(&Filter))
50     Вызывает MatchedEntityAllocations.Add(Allocation)
54 Возвращает MatchedEntityAllocations
```

<a id="sym-1467920"></a>

## UE::MovieScene::FCachedEntityFilterResult_Allocations::Invalidate

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneCachedEntityFilterResult.cpp, строка 59 · function

```
void UE::MovieScene::FCachedEntityFilterResult_Allocations::Invalidate()
```

AST · строки 59–63

```
61 Вызывает Cache.Invalidate()
62 Вызывает MatchedEntityAllocations.Empty()
```

<a id="sym-1467921"></a>

## UE::MovieScene::AccessorToString

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneComponentAccessors.cpp, строка 15 · function

```
void UE::MovieScene::AccessorToString(const FReadAccess * In,FEntityManager * EntityManager,FString & OutString)
```

AST · строки 15–19

```
17 Объявляет — const FComponentTypeInfo& ComponentTypeInfo = EntityManager->GetComponents()->GetComponentTypeChecked(In->ComponentType);
18 Обновляет OutString операцией += с FString::Printf(TEXT("\n\tRead: %s %s"), *ComponentTypeInfo.DebugInfo->DebugName, ComponentTypeInfo.DebugInfo->DebugTypeName)
```

<a id="sym-1467922"></a>

## UE::MovieScene::AccessorToString

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneComponentAccessors.cpp, строка 20 · function

```
void UE::MovieScene::AccessorToString(const FWriteAccess * In,FEntityManager * EntityManager,FString & OutString)
```

AST · строки 20–24

```
22 Объявляет — const FComponentTypeInfo& ComponentTypeInfo = EntityManager->GetComponents()->GetComponentTypeChecked(In->ComponentType);
23 Обновляет OutString операцией += с FString::Printf(TEXT("\n\tWrite: %s %s"), *ComponentTypeInfo.DebugInfo->DebugName, ComponentTypeInfo.DebugInfo->DebugTypeName)
```

<a id="sym-1467923"></a>

## UE::MovieScene::AccessorToString

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneComponentAccessors.cpp, строка 25 · function

```
void UE::MovieScene::AccessorToString(const FOptionalReadAccess * In,FEntityManager * EntityManager,FString & OutString)
```

AST · строки 25–32

```
27 Если (In->ComponentType)
29   Объявляет — const FComponentTypeInfo& ComponentTypeInfo = EntityManager->GetComponents()->GetComponentTypeChecked(In->ComponentType);
30   Обновляет OutString операцией += с FString::Printf(TEXT("\n\tRead (Optional): %s %s"), *ComponentTypeInfo.DebugInfo->DebugName, ComponentTypeInfo.DebugInfo->DebugTypeName)
```

<a id="sym-1467924"></a>

## UE::MovieScene::AccessorToString

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneComponentAccessors.cpp, строка 33 · function

```
void UE::MovieScene::AccessorToString(const FOptionalWriteAccess * In,FEntityManager * EntityManager,FString & OutString)
```

AST · строки 33–40

```
35 Если (In->ComponentType)
37   Объявляет — const FComponentTypeInfo& ComponentTypeInfo = EntityManager->GetComponents()->GetComponentTypeChecked(In->ComponentType);
38   Обновляет OutString операцией += с FString::Printf(TEXT("\n\tWrite (Optional): %s %s"), *ComponentTypeInfo.DebugInfo->DebugName, ComponentTypeInfo.DebugInfo->DebugTypeName)
```

<a id="sym-1467925"></a>

## UE::MovieScene::AccessorToString

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneComponentAccessors.cpp, строка 41 · function

```
void UE::MovieScene::AccessorToString(const FEntityIDAccess *,FEntityManager * EntityManager,FString & OutString)
```

AST · строки 41–44

```
43 Обновляет OutString операцией += с TEXT("\n\tRead: Entity IDs")
```

<a id="sym-1467926"></a>

## UE::MovieScene::OneOfAccessorToString

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneComponentAccessors.cpp, строка 45 · function

```
void UE::MovieScene::OneOfAccessorToString(const FOptionalReadAccess * In,FEntityManager * EntityManager,FString & OutString)
```

AST · строки 45–52

```
47 Если (In->ComponentType)
49   Объявляет — const FComponentTypeInfo& ComponentTypeInfo = EntityManager->GetComponents()->GetComponentTypeChecked(In->ComponentType);
50   Записывает в OutString значение FString::Printf(TEXT("%s %s"), *ComponentTypeInfo.DebugInfo->DebugName, ComponentTypeInfo.DebugInfo->DebugTypeName)
```

<a id="sym-1467927"></a>

## UE::MovieScene::FComponentRegistry::NewTag

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneComponentRegistry.cpp, строка 12 · function

```
FComponentTypeID UE::MovieScene::FComponentRegistry::NewTag(const TCHAR * const DebugName,EComponentTypeFlags Flags)
```

AST · строки 12–38

```
14 Объявляет — FComponentTypeInfo NewTypeInfo;
16 Записывает в NewTypeInfo.Sizeof значение 0
17 Записывает в NewTypeInfo.Alignment значение 0
18 Записывает в NewTypeInfo.bIsZeroConstructType значение 1
19 Записывает в NewTypeInfo.bIsTriviallyDestructable значение 1
20 Записывает в NewTypeInfo.bIsTriviallyCopyAssignable значение 1
21 Записывает в NewTypeInfo.bIsPreserved значение EnumHasAnyFlags(Flags, EComponentTypeFlags::Preserved)
22 Записывает в NewTypeInfo.bIsCopiedToOutput значение EnumHasAnyFlags(Flags, EComponentTypeFlags::CopyToOutput)
23 Записывает в NewTypeInfo.bIsMigratedToOutput значение EnumHasAnyFlags(Flags, EComponentTypeFlags::MigrateToOutput)
25 Ветка препроцессора — #if UE_MOVIESCENE_ENTITY_DEBUG
26   Записывает в NewTypeInfo.DebugInfo значение MakeUnique<FComponentTypeDebugInfo>()
27   Записывает в NewTypeInfo.DebugInfo->DebugName значение DebugName
28   Записывает в NewTypeInfo.DebugInfo->DebugTypeName значение TEXT("TAG")
31 Объявляет — FComponentTypeID NewType = NewComponentTypeInternal(MoveTemp(NewTypeInfo));
33 Если (EnumHasAnyFlags(Flags, EComponentTypeFlags::CopyToChildren))
35   Вызывает Factories.DefineChildComponent(NewType, NewType)
37 Возвращает NewType
```

<a id="sym-1467928"></a>

## UE::MovieScene::FComponentRegistry::NewComponentTypeInternal

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneComponentRegistry.cpp, строка 40 · function

```
FComponentTypeID UE::MovieScene::FComponentRegistry::NewComponentTypeInternal(FComponentTypeInfo && TypeInfo)
```

AST · строки 40–76

```
42 Вызывает check(ComponentTypes.Num() < MaximumNumComponentsSupported-1)
44 Объявляет — const bool bAddToPreservationMask = TypeInfo.bIsPreserved;
45 Объявляет — const bool bAddToCopyMask = TypeInfo.bIsCopiedToOutput;
46 Объявляет — const bool bAddToMigrationMask = TypeInfo.bIsMigratedToOutput;
47 Объявляет — const bool bIsTag = TypeInfo.IsTag();
49 Объявляет — const int32 InsertedIndex = ComponentTypes.Add(MoveTemp(TypeInfo));
52 Объявляет — FComponentTypeID NewComponentType = FComponentTypeID::FromBitIndex(InsertedIndex);
54 Если (bAddToPreservationMask)
56   Вызывает PreservationMask.Set(NewComponentType)
59 Если (bAddToCopyMask)
61   Вызывает CopyAndMigrationMask.Set(NewComponentType)
64 Если (bAddToMigrationMask)
66   Вызывает MigrationMask.Set(NewComponentType)
67   Вызывает CopyAndMigrationMask.Set(NewComponentType)
70 Если (!bIsTag)
72   Вызывает NonTagComponentMask.Set(NewComponentType)
75 Возвращает FComponentTypeID::FromBitIndex(InsertedIndex)
```

<a id="sym-1467929"></a>

## UE::MovieScene::FComponentRegistry::GetComponentTypeChecked

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneComponentRegistry.cpp, строка 78 · function

```
const FComponentTypeInfo & UE::MovieScene::FComponentRegistry::GetComponentTypeChecked(FComponentTypeID ComponentTypeID) const
```

Границы Ctags · строки 78–82

```
80 Вызывает check(ComponentTypes.IsValidIndex(ComponentTypeID.BitIndex()))
81 Возвращает ComponentTypes[ComponentTypeID.BitIndex()]
```

<a id="sym-1467930"></a>

## UE::MovieScene::FDecomposedValue::Decompose

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneDecompositionQuery.cpp, строка 12 · function

```
void UE::MovieScene::FDecomposedValue::Decompose(FMovieSceneEntityID EntityID,FWeightedValue & ThisValue,EDecomposedValueBlendType & OutBlendType,FAccumulatedWeightedValue & Absolutes,FAccumulatedWeightedValue & Additives) const
```

AST · строки 12–53

```
20 Перебор — for (TTuple<FMovieSceneEntityID, FWeightedValue> Pair : DecomposedAbsolutes)
22   Если (Pair.Get<0>() == EntityID)
24     Записывает в ThisValue значение Pair.Value
25     Записывает в OutBlendType значение EDecomposedValueBlendType::Absolute
27   Иначе
29     Вызывает Absolutes.AccumulateThis(Pair.Value)
32 Перебор — for (TTuple<FMovieSceneEntityID, FWeightedValue> Pair : DecomposedAdditives)
34   Если (Pair.Get<0>() == EntityID)
36     Записывает в ThisValue значение Pair.Value
37     Записывает в OutBlendType значение (Pair.Value.BaseValue != 0.f) ? EDecomposedValueBlendType::AdditiveFromBase : EDecomposedValueBlendType::Additive
40   Иначе
42     Вызывает Additives.AccumulateThis(Pair.Value)
45 Перебор — for (TTuple<FMovieSceneEntityID, FWeightedValue> Pair : DecomposedOverrides)
47   Если (Pair.Get<0>() == EntityID)
49     Записывает в ThisValue значение Pair.Value
50     Записывает в OutBlendType значение EDecomposedValueBlendType::Override
```

<a id="sym-1467931"></a>

## UE::MovieScene::AddToValue

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneDecompositionQuery.cpp, строка 54 · function

```
void UE::MovieScene::AddToValue(FWeightedValue & Data,double & OutCurrentValue)
```

AST · строки 54–72

```
56 Если (Data.bIsAdditive)
58   Обновляет OutCurrentValue операцией += с (Data.Value * Data.Weight)
60 Иначе
62   Если (Data.Weight >= 1.0)
64     Записывает в OutCurrentValue значение Data.Value
66   Иначе
68     Записывает в OutCurrentValue значение (OutCurrentValue * (1.0 - Data.Weight)) + (Data.Value * Data.Weight)
```

<a id="sym-1467932"></a>

## UE::MovieScene::FDecomposedValue::Recompose

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneDecompositionQuery.cpp, строка 73 · function

```
double UE::MovieScene::FDecomposedValue::Recompose(FMovieSceneEntityID RecomposeEntity,double CurrentValue,const double * InitialValue) const
```

AST · строки 73–278

```
92 Объявляет — FWeightedValue Channel;
93 Объявляет — EDecomposedValueBlendType BlendType(EDecomposedValueBlendType::Absolute);
94 Объявляет — FAccumulatedWeightedValue OtherAbsolute;
95 Объявляет — FAccumulatedWeightedValue OtherAdditive;
96 Вызывает Decompose(RecomposeEntity, Channel, BlendType, OtherAbsolute, OtherAdditive)
98 Объявляет — FAccumulatedWeightedValue ResultAbsolute = Result.Absolute;
99 Объявляет — const bool bIsAdditive = (BlendType == EDecomposedValueBlendType::Additive || BlendType == EDecomposedValueBlendType::AdditiveFromBase);
101 Объявляет — const bool bIsOverride = (BlendType == EDecomposedValueBlendType::Override);
102 Объявляет — float TotalAbsoluteWeight = ResultAbsolute.TotalWeight + OtherAbsolute.TotalWeight;
103 Если (!bIsAdditive && !bIsOverride)
105   Обновляет TotalAbsoluteWeight операцией += с Channel.Weight
107 Если (TotalAbsoluteWeight < 1.f && InitialValue != nullptr)
111   Объявляет — const float InitialValueWeight = (1.f - TotalAbsoluteWeight);
112   Записывает в ResultAbsolute.Total значение (*InitialValue) * InitialValueWeight + ResultAbsolute.Total
113   Записывает в ResultAbsolute.TotalWeight значение InitialValueWeight + ResultAbsolute.TotalWeight
114   Записывает в TotalAbsoluteWeight значение 1.f
119 Если (OtherAbsolute.TotalWeight == 0.f && OtherAdditive.TotalWeight == 0.f)
123   Если (bIsOverride && AllDecomposedOverrides.Num() > 0)
125     Вызывает AllDecomposedOverrides.Sort()
126     Объявляет — double OverrideValue = ResultAbsolute.Total;
127     Объявляет — double PreviousValue = OverrideValue;
128     Объявляет — double ExtraValue = 0.0;
129     Перебор — for(FWeightedValue& Data: AllDecomposedOverrides)
131       Если (Data.BlendingOrder < Channel.BlendingOrder)
133         Вызывает AddToValue(Data, OverrideValue)
134         Записывает в PreviousValue значение OverrideValue
136       Иначе
136         Если (Data.BlendingOrder > Channel.BlendingOrder)
138           Вызывает AddToValue(Data, ExtraValue)
141     Если (Channel.bIsAdditive)
143       Объявляет — const double Difference = CurrentValue - ExtraValue - PreviousValue;
144       Возвращает (Channel.Weight == 0.f ? Difference : (Difference / Channel.Weight))
146     Иначе
148       Объявляет — const double Difference = (CurrentValue - ExtraValue) - (PreviousValue * (1.0 - Channel.Weight));
149       Возвращает (Channel.Weight == 0.f ? Difference : (Difference / Channel.Weight))
153   Иначе
153     Если (bIsAdditive)
156       Объявляет — const double WeightedAdditiveResult = CurrentValue - ResultAbsolute.Normalize() - Result.Additive;
157       Возвращает (Channel.Weight == 0.f ? WeightedAdditiveResult : WeightedAdditiveResult / Channel.Weight) + Channel.BaseValue
159     Иначе
178       Если (Channel.Weight == 0.f)
183         Возвращает (CurrentValue - Result.Additive) * (Result.Absolute.TotalWeight + 1.f) - Result.Absolute.Total
185       Иначе
188         Объявляет — const double WeightedAbsoluteResult = (CurrentValue - Result.Additive) * TotalAbsoluteWeight - ResultAbsolute.Total;
189         Возвращает (Channel.Weight == 0.f ? WeightedAbsoluteResult : WeightedAbsoluteResult / Channel.Weight)
203 Если (Channel.Weight == 0.f)
205   Возвращает Channel.Value
218 Если (bIsAdditive)
220   Объявляет — const double ThisAdditive = Channel.Get();
221   Объявляет — const double AllOtherAbsolutes = ResultAbsolute.Accumulate(OtherAbsolute).Normalize();
225   Если (OtherAdditive.Total + ThisAdditive == 0.f)
227     Объявляет — const double WeightedChannelAdditive = (CurrentValue - AllOtherAbsolutes - Result.Additive);
228     Возвращает (Channel.Weight == 0.f) ? (WeightedChannelAdditive + Channel.BaseValue) : (WeightedChannelAdditive / Channel.Weight + Channel.BaseValue)
234   Объявляет — const double DecomposeFactor = ThisAdditive / (OtherAdditive.Total + ThisAdditive);
235   Объявляет — const double WeightedChannelAdditive = (CurrentValue - AllOtherAbsolutes - Result.Additive) * DecomposeFactor;
236   Возвращает (Channel.Weight == 0.f) ? (WeightedChannelAdditive + Channel.BaseValue) : (WeightedChannelAdditive / Channel.Weight + Channel.BaseValue)
238 Иначе
238   Если (DecomposedAdditives.Num() != 0)
243     Возвращает Channel.Value
245   Иначе
265     Объявляет — const FAccumulatedWeightedValue TotalAbsolutes = ResultAbsolute.Accumulate(OtherAbsolute).Accumulate(Channel);
266     Если (TotalAbsolutes.TotalWeight == 0.f)
268       Объявляет — const double ChannelDelta = CurrentValue - Result.Additive;
269       Возвращает Channel.Value + ChannelDelta
271     Иначе
273       Объявляет — const double ActualValue = TotalAbsolutes.Normalize() + Result.Additive;
274       Объявляет — const double ChannelDelta = (CurrentValue - ActualValue);
275       Возвращает Channel.Value + ChannelDelta
```

<a id="sym-1467933"></a>

## UE::MovieScene::FChildEntityFactory::Num

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityFactory.cpp, строка 18 · function

```
int32 UE::MovieScene::FChildEntityFactory::Num() const
```

Возвращает результат ParentEntityOffsets.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает ParentEntityOffsets.Num()
```

<a id="sym-1467934"></a>

## UE::MovieScene::FChildEntityFactory::GetCurrentIndex

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityFactory.cpp, строка 23 · function

```
int32 UE::MovieScene::FChildEntityFactory::GetCurrentIndex() const
```

AST · строки 23–30

```
25 Если (const int32* CurrentOffset = CurrentEntityOffsets.GetData())
27   Возвращает CurrentOffset - ParentEntityOffsets.GetData()
29 Возвращает INDEX_NONE
```

<a id="sym-1467935"></a>

## UE::MovieScene::FChildEntityFactory::Apply

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityFactory.cpp, строка 32 · function

```
void UE::MovieScene::FChildEntityFactory::Apply(UMovieSceneEntitySystemLinker * Linker,FEntityAllocationProxy ParentAllocationProxy)
```

AST · строки 32–93

```
34 Объявляет — const FComponentMask ParentType = ParentAllocationProxy.GetAllocationType();
36 Объявляет — FComponentMask DerivedEntityType;
37 Объявляет — FMutualComponentInitializers MutualInitializers;
40 Вызывает GenerateDerivedType(DerivedEntityType)
42 Вызывает Linker->EntityManager.GetComponents()->Factories.ComputeChildComponents(ParentType, DerivedEntityType)
43 Вызывает Linker->EntityManager.GetComponents()->Factories.ComputeMutuallyInclusiveComponents(EMutuallyInclusiveComponentType::All, DerivedEntityType, MutualInitializers)
46 Объявляет — const bool bHasAnyType = DerivedEntityType.Find(true) != INDEX_NONE;
47 Если (!bHasAnyType)
49   Завершает вызов без значения
52 Объявляет — const int32 NumToAdd = Num();
54 Объявляет — int32 CurrentParentOffset = 0;
55 Объявляет — const FEntityAllocation* ParentAllocation = ParentAllocationProxy.GetAllocation();
56 Объявляет — FEntityAllocationWriteContext WriteContext(Linker->EntityManager);
60 Цикл с условием — while(CurrentParentOffset < NumToAdd)
63   Объявляет — int32 NumAdded = NumToAdd - CurrentParentOffset;
65   Объявляет — FEntityDataLocation NewLinkerEntities = Linker->EntityManager.AllocateContiguousEntities(DerivedEntityType, &NumAdded);
66   Объявляет — FEntityRange ChildRange{ NewLinkerEntities.Allocation, NewLinkerEntities.ComponentOffset, NumAdded };
68   Записывает в CurrentEntityOffsets значение MakeArrayView(ParentEntityOffsets.GetData() + CurrentParentOffset, NumAdded)
70   Если (TOptionalComponentWriter<FMovieSceneEntityID> ParentEntityIDs = ChildRange.Allocation->TryWriteComponents(FBuiltInComponentTypes::Get()->ParentEntity, WriteContext))
73     Объявляет — TArrayView<const FMovieSceneEntityID> ParentIDs = ParentAllocation->GetEntityIDs();
74     Цикл — for (int32 Index = 0; Index < ChildRange.Num; ++Index)
76       Объявляет — const int32 ParentIndex = CurrentEntityOffsets[Index];
77       Объявляет — const int32 ChildIndex = ChildRange.ComponentStartOffset + Index;
79       Записывает в ParentEntityIDs[ChildIndex] значение ParentIDs[ParentIndex]
84   Вызывает InitializeAllocation(Linker, ParentType, DerivedEntityType, ParentAllocation, CurrentEntityOffsets, ChildRange)
86   Вызывает MutualInitializers.Execute(ChildRange, WriteContext)
87   Вызывает Linker->EntityManager.InitializeChildAllocation(ParentType, DerivedEntityType, ParentAllocation, CurrentEntityOffsets, ChildRange)
89   Обновляет CurrentParentOffset операцией += с NumAdded
92 Вызывает PostInitialize(Linker)
```

<a id="sym-1467936"></a>

## UE::MovieScene::FObjectFactoryBatch::Add

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityFactory.cpp, строка 96 · function

```
void UE::MovieScene::FObjectFactoryBatch::Add(int32 EntityIndex,UObject * BoundObject)
```

AST · строки 96–100

```
98 Вызывает ParentEntityOffsets.Add(EntityIndex)
99 Вызывает ObjectsToAssign.Add(BoundObject)
```

<a id="sym-1467937"></a>

## UE::MovieScene::FObjectFactoryBatch::GenerateDerivedType

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityFactory.cpp, строка 102 · function

```
void UE::MovieScene::FObjectFactoryBatch::GenerateDerivedType(FComponentMask & OutNewEntityType)
```

AST · строки 102–105

```
104 Вызывает OutNewEntityType.Set(FBuiltInComponentTypes::Get()->BoundObject)
```

<a id="sym-1467938"></a>

## UE::MovieScene::FObjectFactoryBatch::InitializeAllocation

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityFactory.cpp, строка 107 · function

```
void UE::MovieScene::FObjectFactoryBatch::InitializeAllocation(UMovieSceneEntitySystemLinker * Linker,const FComponentMask & ParentType,const FComponentMask & ChildType,const FEntityAllocation * ParentAllocation,TArrayView<const int32> ParentAllocationOffsets,const FEntityRange & InChildEntityRange)
```

AST · строки 107–141

```
109 Объявляет — TSortedMap<UObject*, FMovieSceneEntityID, TInlineAllocator<8>> ChildMatchScratch;
111 Объявляет — TComponentTypeID<UObject*> BoundObject = FBuiltInComponentTypes::Get()->BoundObject;
112 Объявляет — TComponentTypeID<FMovieSceneEntityID> ParentEntity = FBuiltInComponentTypes::Get()->ParentEntity;
114 Объявляет — TArrayView<const FMovieSceneEntityID> ParentIDs = ParentAllocation->GetEntityIDs();
116 Объявляет — FEntityAllocationWriteContext WriteContext = FEntityAllocationWriteContext::NewAllocation();
118 Объявляет — const FEntityAllocation* Allocation = nullptr;
119 Объявляет — int32 ComponentStartOffset = 0;
120 Объявляет — int32 Num = 0;
122 Объявляет — TArrayView<const FMovieSceneEntityID> ChildEntityIDs = InChildEntityRange.Allocation->GetEntityIDs();
123 Объявляет — TComponentReader<FMovieSceneEntityID> ParentIDComponents = InChildEntityRange.Allocation->ReadComponents(ParentEntity);
124 Объявляет — TComponentWriter<UObject*> BoundObjectComponents = InChildEntityRange.Allocation->WriteComponents(BoundObject, WriteContext);
126 Объявляет — int32 Index = GetCurrentIndex();
127 Цикл — for (int32 ChildIndex = InChildEntityRange.ComponentStartOffset; ChildIndex < InChildEntityRange.ComponentStartOffset + InChildEntityRange.Num; ++ChildIndex)
129   Объявляет — FMovieSceneEntityID Parent = ParentIDComponents[ChildIndex];
130   Объявляет — FMovieSceneEntityID Child = ChildEntityIDs[ChildIndex];
132   Объявляет — UObject* Object = ObjectsToAssign[Index++];
133   Записывает в BoundObjectComponents[ChildIndex] значение Object
135   Если (FMovieSceneEntityID OldEntityToPreserve = StaleEntitiesToPreserve->FindRef(MakeTuple(Object, Parent)))
137     Вызывает PreservedEntities.Add(Child, OldEntityToPreserve)
139   Вызывает Linker->EntityManager.AddChild(Parent, Child)
```

<a id="sym-1467939"></a>

## UE::MovieScene::FObjectFactoryBatch::PostInitialize

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityFactory.cpp, строка 143 · function

```
void UE::MovieScene::FObjectFactoryBatch::PostInitialize(UMovieSceneEntitySystemLinker * InLinker)
```

AST · строки 143–151

```
145 Объявляет — FComponentMask PreservationMask = InLinker->EntityManager.GetComponents()->GetPreservationMask();
147 Перебор — for (TTuple<FMovieSceneEntityID, FMovieSceneEntityID> Pair : PreservedEntities)
149   Вызывает InLinker->EntityManager.CombineComponents(Pair.Key, Pair.Value, &PreservationMask)
```

<a id="sym-1467940"></a>

## UE::MovieScene::FBoundObjectTask::FBoundObjectTask

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityFactory.cpp, строка 153 · function

```
UE::MovieScene::FBoundObjectTask::FBoundObjectTask(UMovieSceneEntitySystemLinker * InLinker)
```

AST · строки 153–155

```
154 Инициализирует — : Linker(InLinker)
155 Пустое тело функции.
```

<a id="sym-1467941"></a>

## UE::MovieScene::FBoundObjectTask::Apply

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityFactory.cpp, строка 157 · function

```
void UE::MovieScene::FBoundObjectTask::Apply()
```

AST · строки 157–167

```
159 Перебор — for (TTuple<FEntityAllocationProxy, FObjectFactoryBatch>& Pair : Batches)
162   Если (Pair.Value.Num() != 0)
164     Вызывает Pair.Value.Apply(Linker, Pair.Key)
```

<a id="sym-1467942"></a>

## UE::MovieScene::FBoundObjectTask::ForEachAllocation

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityFactory.cpp, строка 169 · function

```
void UE::MovieScene::FBoundObjectTask::ForEachAllocation(FEntityAllocationProxy AllocationProxy,FReadEntityIDs EntityIDs,TRead<FInstanceHandle> Instances,TRead<FGuid> ObjectBindings,TReadOptional<FBoundObjectResolver> Resolvers)
```

AST · строки 169–269

```
171 Объявляет — const FEntityAllocation* Allocation = AllocationProxy.GetAllocation();
172 Объявляет — const FComponentTypeID TagHasUnresolvedBinding = FBuiltInComponentTypes::Get()->Tags.HasUnresolvedBinding;
175 Объявляет — const bool bWasUnresolvedBinding = Allocation->FindComponentHeader(TagHasUnresolvedBinding) != nullptr;
177 Объявляет — FObjectFactoryBatch& Batch = Batches.Emplace(AllocationProxy);
178 Записывает в Batch.StaleEntitiesToPreserve значение &StaleEntitiesToPreserve
180 Объявляет — const int32 Num = Allocation->Num();
182 Объявляет — TOptionalComponentReader<TObjectPtr<const UMovieSceneCondition>> Conditions = Allocation->TryReadComponents(FBuiltInComponentTypes::Get()->Condition);
184 Объявляет — FInstanceRegistry* InstanceRegistry = Linker->GetInstanceRegistry();
187 Объявляет — TComponentTypeID<UObject*> BoundObjectComponent = FBuiltInComponentTypes::Get()->BoundObject;
189 Объявляет — const FBoundObjectResolver* ResolverPtr = Resolvers.AsPtr();
191 Цикл — for (int32 Index = 0; Index < Num; ++Index)
193   Объявляет — FMovieSceneEntityID ParentID = EntityIDs[Index];
196   Объявляет — const int32 StartNum = EntitiesToDiscard.Num();
197   Вызывает Linker->EntityManager.GetImmediateChildren(ParentID, EntitiesToDiscard)
200   Цикл — for (int32 ChildIndex = StartNum; ChildIndex < EntitiesToDiscard.Num(); ++ChildIndex)
202     Объявляет — FMovieSceneEntityID ChildID = EntitiesToDiscard[ChildIndex];
203     Объявляет — TOptionalComponentReader<UObject*> ObjectPtr = Linker->EntityManager.ReadComponent(ChildID, BoundObjectComponent);
204     Если (ObjectPtr)
206       Вызывает StaleEntitiesToPreserve.Add(MakeTuple(*ObjectPtr, ParentID), ChildID)
210   Объявляет — bool bIsResolvedBinding = false;
212   Объявляет — const FSequenceInstance& SequenceInstance = InstanceRegistry->GetInstance(Instances[Index]);
213   Объявляет — TArrayView<TWeakObjectPtr<>> BoundObjects = SequenceInstance.GetSharedPlaybackState()->FindBoundObjects(ObjectBindings[Index], SequenceInstance.GetSequenceID());
214   Объявляет — const FSequenceInstance& RootInstance = InstanceRegistry->GetInstance(SequenceInstance.GetRootInstanceHandle());
216   Объявляет — bool bCheckedCondition = false;
217   Перебор — for (TWeakObjectPtr<> WeakObject : BoundObjects)
219     Объявляет — UObject* Object = WeakObject.Get();
222     Если (ResolverPtr && Object)
224       Записывает в Object значение (ResolverPtr[Index])(Object)
227     Если (Object)
229       Если (!ensureMsgf(!FBuiltInComponentTypes::IsBoundObjectGarbage(Object), TEXT("Attempting to bind an object that is garbage or unreachable")))
231         Переходит к следующей итерации — continue;
234       Если (!bCheckedCondition && Conditions && Conditions[Index] && Conditions[Index]->GetConditionScope() != EMovieSceneConditionScope::Global)
240         Записывает в bCheckedCondition значение true
241         Если (!RootInstance.EvaluateCondition(ObjectBindings[Index], SequenceInstance.GetSequenceID(), Conditions[Index], Conditions[Index]->GetTypedOuter<UMovieSceneSignedObject>()))
244           Выходит из ближайшего цикла или switch — break;
249       Вызывает Batch.Add(Index, Object)
250       Записывает в bIsResolvedBinding значение true
255   Если (bIsResolvedBinding && bWasUnresolvedBinding)
258     Объявляет — constexpr bool bAddComponent = false;
259     Вызывает EntityMutations.Add(FEntityMutationData{ ParentID, TagHasUnresolvedBinding, bAddComponent })
261   Иначе
261     Если (!bIsResolvedBinding && !bWasUnresolvedBinding)
264       Объявляет — constexpr bool bAddComponent = true;
265       Вызывает EntityMutations.Add(FEntityMutationData{ ParentID, TagHasUnresolvedBinding, bAddComponent })
```

<a id="sym-1467943"></a>

## UE::MovieScene::FBoundObjectTask::PostTask

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityFactory.cpp, строка 271 · function

```
void UE::MovieScene::FBoundObjectTask::PostTask()
```

AST · строки 271–292

```
273 Вызывает Apply()
275 Объявляет — FComponentTypeID NeedsUnlink = FBuiltInComponentTypes::Get()->Tags.NeedsUnlink;
276 Перебор — for (FMovieSceneEntityID Discard : EntitiesToDiscard)
278   Вызывает Linker->EntityManager.AddComponent(Discard, NeedsUnlink, EEntityRecursion::Full)
281 Перебор — for (FEntityMutationData Mutation : EntityMutations)
283   Если (Mutation.bAddComponent)
285     Вызывает Linker->EntityManager.AddComponent(Mutation.EntityID, Mutation.ComponentTypeID)
287   Иначе
289     Вызывает Linker->EntityManager.RemoveComponent(Mutation.EntityID, Mutation.ComponentTypeID)
```

<a id="sym-1467944"></a>

## UE::MovieScene::FEntityFactories::DefineChildComponent

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityFactory.cpp, строка 294 · function

```
void UE::MovieScene::FEntityFactories::DefineChildComponent(TInlineValue<FChildEntityInitializer> && InInitializer)
```

AST · строки 294–301

```
296 Вызывает check(InInitializer.IsValid())
298 Вызывает DefineChildComponent(InInitializer->GetParentComponent(), InInitializer->GetChildComponent())
300 Вызывает ChildInitializers.Add(MoveTemp(InInitializer))
```

<a id="sym-1467945"></a>

## UE::MovieScene::FEntityFactories::DefineMutuallyInclusiveComponents

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityFactory.cpp, строка 303 · function

```
void UE::MovieScene::FEntityFactories::DefineMutuallyInclusiveComponents(FComponentTypeID InComponentA,std::initializer_list<FComponentTypeID> InMutualComponents)
```

Передаёт управление MutualInclusivityGraph.DefineMutualInclusionRule с аргументами InComponentA, InMutualComponents. Сам вызов записан как отдельная инструкция.

AST · строки 303–306

```
305 Вызывает MutualInclusivityGraph.DefineMutualInclusionRule(InComponentA, InMutualComponents)
```

<a id="sym-1467946"></a>

## UE::MovieScene::FEntityFactories::DefineMutuallyInclusiveComponents

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityFactory.cpp, строка 308 · function

```
void UE::MovieScene::FEntityFactories::DefineMutuallyInclusiveComponents(FComponentTypeID InComponentA,std::initializer_list<FComponentTypeID> InMutualComponents,FMutuallyInclusiveComponentParams && Params)
```

AST · строки 308–311

```
310 Вызывает MutualInclusivityGraph.DefineMutualInclusionRule(InComponentA, InMutualComponents, MoveTemp(Params))
```

<a id="sym-1467947"></a>

## UE::MovieScene::FEntityFactories::DefineComplexInclusiveComponents

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityFactory.cpp, строка 313 · function

```
void UE::MovieScene::FEntityFactories::DefineComplexInclusiveComponents(const FComplexInclusivityFilter & InFilter,FComponentTypeID InComponent)
```

Передаёт управление MutualInclusivityGraph.DefineComplexInclusionRule с аргументами InFilter, { InComponent }. Сам вызов записан как отдельная инструкция.

AST · строки 313–316

```
315 Вызывает MutualInclusivityGraph.DefineComplexInclusionRule(InFilter, { InComponent })
```

<a id="sym-1467948"></a>

## UE::MovieScene::FEntityFactories::DefineComplexInclusiveComponents

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityFactory.cpp, строка 318 · function

```
void UE::MovieScene::FEntityFactories::DefineComplexInclusiveComponents(const FComplexInclusivityFilter & InFilter,std::initializer_list<FComponentTypeID> InComponents,FMutuallyInclusiveComponentParams && Params)
```

AST · строки 318–321

```
320 Вызывает MutualInclusivityGraph.DefineComplexInclusionRule(InFilter, InComponents, MoveTemp(Params))
```

<a id="sym-1467949"></a>

## UE::MovieScene::FEntityFactories::ComputeChildComponents

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityFactory.cpp, строка 323 · function

```
int32 UE::MovieScene::FEntityFactories::ComputeChildComponents(const FComponentMask & ParentComponentMask,FComponentMask & ChildComponentMask)
```

AST · строки 323–352

```
325 Объявляет — int32 NumNewComponents = 0;
328 Объявляет — FComponentTypeID InvalidComponent = FComponentTypeID::Invalid();
329 Цикл — for (auto Child = ParentToChildComponentTypes.CreateConstKeyIterator(InvalidComponent); Child; ++Child)
331   Если (!ChildComponentMask.Contains(Child.Value()))
333     Вызывает ChildComponentMask.Set(Child.Value())
334     Операция — ++NumNewComponents
338 Цикл — for (FComponentMaskIterator It = ParentComponentMask.Iterate(); It; ++It)
340   Объявляет — FComponentTypeID ParentComponent = FComponentTypeID::FromBitIndex(It.GetIndex());
341   Цикл — for (auto Child = ParentToChildComponentTypes.CreateConstKeyIterator(ParentComponent); Child; ++Child)
343     Если (!ChildComponentMask.Contains(Child.Value()))
345       Вызывает ChildComponentMask.Set(Child.Value())
346       Операция — ++NumNewComponents
351 Возвращает NumNewComponents
```

<a id="sym-1467950"></a>

## UE::MovieScene::FEntityFactories::ComputeMutuallyInclusiveComponents

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityFactory.cpp, строка 354 · function

```
int32 UE::MovieScene::FEntityFactories::ComputeMutuallyInclusiveComponents(EMutuallyInclusiveComponentType MutualTypes,FComponentMask & ComponentMask,FMutualComponentInitializers & OutInitializers)
```

Возвращает результат MutualInclusivityGraph.ComputeMutuallyInclusiveComponents с аргументами MutualTypes, ComponentMask, ComponentMask, OutInitializers. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 354–357

```
356 Возвращает MutualInclusivityGraph.ComputeMutuallyInclusiveComponents(MutualTypes, ComponentMask, ComponentMask, OutInitializers)
```

<a id="sym-1467951"></a>

## UE::MovieScene::FEntityFactories::RunInitializers

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityFactory.cpp, строка 359 · function

```
void UE::MovieScene::FEntityFactories::RunInitializers(const FComponentMask & ParentType,const FComponentMask & ChildType,const FEntityAllocation * ParentAllocation,TArrayView<const int32> ParentAllocationOffsets,const FEntityRange & InChildEntityRange)
```

AST · строки 359–369

```
362 Перебор — for (TInlineValue<FChildEntityInitializer>& ChildInit : ChildInitializers)
364   Если (ChildInit->IsRelevant(ParentType, ChildType))
366     Вызывает ChildInit->Run(InChildEntityRange, ParentAllocation, ParentAllocationOffsets)
```

<a id="sym-1467952"></a>

## UE::MovieScene::FEntityGroupBuilder::FEntityGroupBuilder

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityGroupingSystem.cpp, строка 19 · function

```
UE::MovieScene::FEntityGroupBuilder::FEntityGroupBuilder(UMovieSceneEntityGroupingSystem * InOwner,FEntityGroupingPolicyKey InPolicyKey)
```

AST · строки 19–23

```
20 Инициализирует — : Owner(InOwner) , PolicyKey(InPolicyKey)
22 Пустое тело функции.
```

<a id="sym-1467953"></a>

## UE::MovieScene::FEntityGroupBuilder::AddEntityToGroup

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityGroupingSystem.cpp, строка 25 · function

```
void UE::MovieScene::FEntityGroupBuilder::AddEntityToGroup(const FMovieSceneEntityID & InEntity,const FEntityGroupID & InNewGroupID)
```

AST · строки 25–49

```
27 Объявляет — const int32 EntityIndex = InEntity.AsIndex();
29 Если (ensure(InNewGroupID.HasGroup()))
31   Объявляет — const bool bAlreadyHasGroup = Owner->EntityIDToGroup.IsValidIndex(EntityIndex);
32   Если (bAlreadyHasGroup)
35     Объявляет — FEntityGroupID OldGroupID = Owner->EntityIDToGroup[EntityIndex];
36     Если (OldGroupID == InNewGroupID)
39       Завершает вызов без значения
41     Вызывает RemoveEntityFromGroup(InEntity, OldGroupID)
44   Объявляет — UMovieSceneEntityGroupingSystem::FEntityGroupInfo& GroupInfo = Owner->Groups.FindOrAdd(InNewGroupID);
46   Операция — ++GroupInfo.NumEntities
47   Вызывает Owner->EntityIDToGroup.Insert(EntityIndex, InNewGroupID)
```

<a id="sym-1467954"></a>

## UE::MovieScene::FEntityGroupBuilder::RemoveEntityFromGroup

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityGroupingSystem.cpp, строка 51 · function

```
void UE::MovieScene::FEntityGroupBuilder::RemoveEntityFromGroup(const FMovieSceneEntityID & InEntity,const FEntityGroupID & InPreviousGroupID)
```

AST · строки 51–89

```
53 Объявляет — const int32 EntityIndex = InEntity.AsIndex();
55 Если (ensure(InPreviousGroupID.HasGroup()) && Owner->EntityIDToGroup.IsValidIndex(EntityIndex))
57   Вызывает ensureMsgf(InPreviousGroupID == Owner->EntityIDToGroup[EntityIndex], TEXT("Attempting to remove an entity from the wrong group!"))
59   Вызывает Owner->EntityIDToGroup.RemoveAt(InEntity.AsIndex())
62   Объявляет — UMovieSceneEntityGroupingSystem::FEntityGroupInfo* PreviousGroup = Owner->Groups.Find(InPreviousGroupID);
63   Если (ensureAlways(PreviousGroup))
65     Операция — using FEntityGroupingHandlerInfo = UMovieSceneEntityGroupingSystem::FEntityGroupingHandlerInfo;
67     Операция — --PreviousGroup->NumEntities
68     Если (PreviousGroup->NumEntities <= 0)
70       Вызывает ensure(PreviousGroup->NumEntities == 0)
84       Вызывает Owner->EmptyGroupIndices.PadToNum(InPreviousGroupID.GroupIndex + 1, false)
85       Записывает в Owner->EmptyGroupIndices[InPreviousGroupID.GroupIndex] значение true
```

<a id="sym-1467955"></a>

## UE::MovieScene::FEntityGroupBuilder::ReportUsedGroupIndex

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityGroupingSystem.cpp, строка 91 · function

```
void UE::MovieScene::FEntityGroupBuilder::ReportUsedGroupIndex(int32 GroupIndex)
```

AST · строки 91–97

```
93 Если (Owner->EmptyGroupIndices.IsValidIndex(GroupIndex))
95   Записывает в Owner->EmptyGroupIndices[GroupIndex] значение false
```

<a id="sym-1467956"></a>

## UE::MovieScene::FEntityGroupBuilder::AllocateGroupIndex

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityGroupingSystem.cpp, строка 99 · function

```
int32 UE::MovieScene::FEntityGroupBuilder::AllocateGroupIndex()
```

Возвращает результат Owner->AllocateGroupIndex с аргументами PolicyKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–102

```
101 Возвращает Owner->AllocateGroupIndex(PolicyKey)
```

<a id="sym-1467957"></a>

## UE::MovieScene::FAddGroupMutation::FAddGroupMutation

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityGroupingSystem.cpp, строка 110 · function

```
UE::MovieScene::FAddGroupMutation::FAddGroupMutation(UMovieSceneEntityGroupingSystem * InSystem)
```

AST · строки 110–114

```
111 Инициализирует — : System(InSystem)
113 Записывает в BuiltInComponents значение FBuiltInComponentTypes::Get()
```

<a id="sym-1467958"></a>

## UE::MovieScene::FAddGroupMutation::CreateMutation

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityGroupingSystem.cpp, строка 116 · function

```
void UE::MovieScene::FAddGroupMutation::CreateMutation(FEntityManager * EntityManager,FComponentMask * InOutEntityComponentTypes) const
```

AST · строки 116–126

```
118 Перебор — for (const UMovieSceneEntityGroupingSystem::FEntityGroupingHandlerInfo& HandlerInfo : System->GroupHandlers)
120   Если (HandlerInfo.ComponentFilter.Match(*InOutEntityComponentTypes))
122     Вызывает InOutEntityComponentTypes->Set(BuiltInComponents->Group)
123     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1467959"></a>

## UE::MovieScene::FAddGroupMutation::InitializeAllocation

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityGroupingSystem.cpp, строка 128 · function

```
void UE::MovieScene::FAddGroupMutation::InitializeAllocation(FEntityAllocation * Allocation,const FComponentMask & AllocationType) const
```

AST · строки 128–151

```
130 Объявляет — FEntityAllocationWriteContext WriteContext = FEntityAllocationWriteContext::NewAllocation();
131 Объявляет — TComponentWriter<FEntityGroupID> GroupIDs = Allocation->WriteComponents(BuiltInComponents->Group, WriteContext);
135 Объявляет — FEntityGroupingPolicyKey PolicyKey;
136 Цикл — for (auto It = System->GroupHandlers.CreateConstIterator(); It; ++It)
138   Если (It->ComponentFilter.Match(AllocationType))
140     Записывает в PolicyKey значение FEntityGroupingPolicyKey(It.GetIndex())
141     Выходит из ближайшего цикла или switch — break;
144 Вызывает ensure(PolicyKey.IsValid())
146 Объявляет — const int32 Num = Allocation->Num();
147 Цикл — for (int32 Index = 0; Index < Num; ++Index)
149   Записывает в GroupIDs[Index] значение FEntityGroupID(PolicyKey, INDEX_NONE)
```

<a id="sym-1467960"></a>

## UE::MovieScene::FUpdateGroupsTask::FUpdateGroupsTask

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityGroupingSystem.cpp, строка 163 · function

```
UE::MovieScene::FUpdateGroupsTask::FUpdateGroupsTask(UMovieSceneEntityGroupingSystem * InSystem,bool bInFreeGroupIDs=true)
```

AST · строки 163–168

```
164 Инициализирует — : System(InSystem) , BuiltInComponents(nullptr) , bFreeGroupIDs(bInFreeGroupIDs)
167 Пустое тело функции.
```

<a id="sym-1467961"></a>

## UE::MovieScene::FUpdateGroupsTask::ForEachAllocation

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityGroupingSystem.cpp, строка 170 · function

```
void UE::MovieScene::FUpdateGroupsTask::ForEachAllocation(FEntityAllocationIteratorItem Item,FReadEntityIDs EntityIDs,TWrite<FEntityGroupID> GroupComponents)
```

AST · строки 170–190

```
172 Объявляет — TBitArray<> MatchingHandlers;
173 Объявляет — const FComponentMask& AllocationType = Item.GetAllocationType();
174 Вызывает GatherMatchingGroupingHandlers(AllocationType, MatchingHandlers)
176 Вызывает ensureMsgf( MatchingHandlers.CountSetBits() <= 1, TEXT("Found more than one matching grouping handler for an entity allocation. " "Entities cannot belong to more than one group, so we will only process the first one!"))
181 Объявляет — const int32 HandlerIndex = MatchingHandlers.Find(true);
182 Если (ensureMsgf( HandlerIndex != INDEX_NONE, TEXT("No matching gropuing handling for entity allocation even though it has a group ID component!")))
186   Объявляет — FEntityGroupingHandlerInfo& HandlerInfo = System->GroupHandlers[HandlerIndex];
187   Объявляет — FEntityGroupBuilder Builder(System, FEntityGroupingPolicyKey{ HandlerIndex });
188   Вызывает HandlerInfo.Handler->ProcessAllocation(Item, EntityIDs, GroupComponents, &Builder)
```

<a id="sym-1467962"></a>

## UE::MovieScene::FUpdateGroupsTask::GatherMatchingGroupingHandlers

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityGroupingSystem.cpp, строка 192 · function

```
void UE::MovieScene::FUpdateGroupsTask::GatherMatchingGroupingHandlers(const FComponentMask & AllocationType,TBitArray<> & OutMatchingHandlers)
```

AST · строки 192–203

```
194 Цикл — for (auto It = System->GroupHandlers.CreateConstIterator(); It; ++It)
196   Если (It->ComponentFilter.Match(AllocationType))
198     Объявляет — int32 Index = It.GetIndex();
199     Вызывает OutMatchingHandlers.PadToNum(Index + 1, false)
200     Записывает в OutMatchingHandlers[Index] значение true
```

<a id="sym-1467963"></a>

## UE::MovieScene::FUpdateGroupsTask::PostTask

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityGroupingSystem.cpp, строка 205 · function

```
void UE::MovieScene::FUpdateGroupsTask::PostTask()
```

AST · строки 205–211

```
207 Если (bFreeGroupIDs)
209   Вызывает System->FreeEmptyGroups()
```

<a id="sym-1467964"></a>

## UMovieSceneEntityGroupingSystem::UMovieSceneEntityGroupingSystem

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityGroupingSystem.cpp, строка 216 · function

```
UMovieSceneEntityGroupingSystem::UMovieSceneEntityGroupingSystem(const FObjectInitializer & ObjInit)
```

AST · строки 216–242

```
217 Инициализирует — : Super(ObjInit)
219 Объявляет — using namespace UE::MovieScene;
221 Объявляет — FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
223 Записывает в SystemCategories значение EEntitySystemCategory::Core
224 Записывает в Phase значение ESystemPhase::Instantiation
225 Записывает в RelevantComponent значение BuiltInComponents->Group
229 Вызывает GroupHandlers.Reserve(2)
231 Если (HasAnyFlags(RF_ClassDefaultObject))
234   Вызывает DefineComponentProducer(GetClass(), BuiltInComponents->Group)
239   Вызывает DefineComponentConsumer(GetClass(), BuiltInComponents->BoundObject)
240   Вызывает DefineImplicitPrerequisite(UMovieSceneRootInstantiatorSystem::StaticClass(), GetClass())
```

<a id="sym-1467965"></a>

## UMovieSceneEntityGroupingSystem::IsRelevantImpl

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityGroupingSystem.cpp, строка 244 · function

```
bool UMovieSceneEntityGroupingSystem::IsRelevantImpl(UMovieSceneEntitySystemLinker * InLinker) const
```

AST · строки 244–248

```
247 Возвращает !GroupHandlers.IsEmpty()
```

<a id="sym-1467966"></a>

## UMovieSceneEntityGroupingSystem::AllocateGroupIndex

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityGroupingSystem.cpp, строка 250 · function

```
int32 UMovieSceneEntityGroupingSystem::AllocateGroupIndex(FEntityGroupingPolicyKey InPolicy)
```

Возвращает результат AllocatedGroupIndices.Emplace с аргументами InPolicy. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 250–253

```
252 Возвращает AllocatedGroupIndices.Emplace(InPolicy)
```

<a id="sym-1467967"></a>

## UMovieSceneEntityGroupingSystem::FreeEmptyGroups

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityGroupingSystem.cpp, строка 255 · function

```
void UMovieSceneEntityGroupingSystem::FreeEmptyGroups()
```

AST · строки 255–275

```
257 Если (EmptyGroupIndices.Find(true) == INDEX_NONE)
259   Завершает вызов без значения
263 Цикл — for (TConstSetBitIterator<> It(EmptyGroupIndices); It; ++It)
265   Объявляет — const int32 GroupIndex = It.GetIndex();
266   Объявляет — FEntityGroupingPolicyKey Policy = AllocatedGroupIndices[GroupIndex];
268   Вызывает GroupHandlers[Policy.Index].Handler->OnGroupIndexFreed(GroupIndex)
271   Вызывает Groups.Remove(FEntityGroupID{ Policy, GroupIndex })
272   Вызывает AllocatedGroupIndices.RemoveAt(GroupIndex)
274 Вызывает EmptyGroupIndices.Empty()
```

<a id="sym-1467968"></a>

## UMovieSceneEntityGroupingSystem::OnRun

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityGroupingSystem.cpp, строка 277 · function

```
void UMovieSceneEntityGroupingSystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

AST · строки 277–311

```
279 Объявляет — using namespace UE::MovieScene;
281 Объявляет — FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
284 Объявляет — FEntityComponentFilter BroadFilter;
285 Вызывает BroadFilter.Any({ BuiltInComponents->Tags.NeedsLink })
286 Объявляет — FAddGroupMutation Mutation(this);
287 Вызывает Linker->EntityManager.MutateAll(BroadFilter, Mutation)
290 Объявляет — FUpdateGroupsTask GroupTask(this);
291 Вызывает FEntityTaskBuilder() .ReadEntityIDs() .Write(BuiltInComponents->Group) .FilterAny({ BuiltInComponents->Tags.NeedsLink, BuiltInComponents->Tags.NeedsUnlink }) .RunInline_PerAllocation(&Linker->EntityManager, GroupTask)
297 Ветка препроцессора — #if DO_CHECK && !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
298   Цикл — for (int32 EntityIndex = 0; EntityIndex < EntityIDToGroup.GetMaxIndex(); ++EntityIndex)
300     Если (!EntityIDToGroup.IsValidIndex(EntityIndex))
302       Переходит к следующей итерации — continue;
305     Объявляет — TReadOptional<FEntityGroupID> GroupComponent = Linker->EntityManager.ReadComponent(FMovieSceneEntityID::FromIndex(EntityIndex), BuiltInComponents->Group);
306     Вызывает ensureMsgf( GroupComponent.IsValid() && *GroupComponent == EntityIDToGroup[EntityIndex], TEXT("Found mismatch between group cache and group component!"))
```

<a id="sym-1467969"></a>

## UMovieSceneEntityGroupingSystem::OnLink

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityGroupingSystem.cpp, строка 313 · function

```
void UMovieSceneEntityGroupingSystem::OnLink()
```

AST · строки 313–318

```
315 Ветка препроцессора — #if WITH_EDITOR
316   Вызывает FCoreUObjectDelegates::OnObjectsReplaced.AddUObject(this, &UMovieSceneEntityGroupingSystem::OnObjectsReplaced)
```

<a id="sym-1467970"></a>

## UMovieSceneEntityGroupingSystem::OnUnlink

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityGroupingSystem.cpp, строка 320 · function

```
void UMovieSceneEntityGroupingSystem::OnUnlink()
```

AST · строки 320–332

```
322 Объявляет — const bool bIsEmpty = GroupHandlers.Num() == 0 && Groups.IsEmpty();
323 Если (!ensure(bIsEmpty))
325   Вызывает GroupHandlers.Empty()
326   Вызывает Groups.Empty()
329 Ветка препроцессора — #if WITH_EDITOR
330   Вызывает FCoreUObjectDelegates::OnObjectsReplaced.RemoveAll(this)
```

<a id="sym-1467971"></a>

## UMovieSceneEntityGroupingSystem::OnCleanTaggedGarbage

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityGroupingSystem.cpp, строка 334 · function

```
void UMovieSceneEntityGroupingSystem::OnCleanTaggedGarbage()
```

AST · строки 334–354

```
336 Объявляет — using namespace UE::MovieScene;
343 Объявляет — FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
347 Объявляет — const bool bFreeGroupIDs = false;
348 Объявляет — FUpdateGroupsTask GroupTask(this, bFreeGroupIDs);
349 Вызывает FEntityTaskBuilder() .ReadEntityIDs() .Write(BuiltInComponents->Group) .FilterAny({ BuiltInComponents->Tags.NeedsUnlink }) .RunInline_PerAllocation(&Linker->EntityManager, GroupTask)
```

<a id="sym-1467972"></a>

## UMovieSceneEntityGroupingSystem::OnObjectsReplaced

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityGroupingSystem.cpp, строка 357 · function

```
void UMovieSceneEntityGroupingSystem::OnObjectsReplaced(const TMap<UObject *,UObject * > & ReplacementMap)
```

AST · строки 357–363

```
359 Перебор — for (const FEntityGroupingHandlerInfo& HandlerInfo : GroupHandlers)
361   Вызывает HandlerInfo.Handler->OnObjectsReplaced(ReplacementMap)
```

<a id="sym-1467973"></a>

## UMovieSceneEntityGroupingSystem::RemoveGrouping

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityGroupingSystem.cpp, строка 366 · function

```
void UMovieSceneEntityGroupingSystem::RemoveGrouping(FEntityGroupingPolicyKey InPolicyKey)
```

AST · строки 366–385

```
368 Объявляет — using namespace UE::MovieScene;
370 Вызывает check(InPolicyKey.IsValid())
373 Объявляет — TArray<FEntityGroupID> ExistingGroupIDs;
374 Вызывает Groups.GetKeys(ExistingGroupIDs)
375 Перебор — for (const FEntityGroupID& ExistingGroupID : ExistingGroupIDs)
377   Если (!ensureMsgf(ExistingGroupID.PolicyKey != InPolicyKey, TEXT("Found leftover group from policy being removed")))
379     Вызывает Groups.Remove(ExistingGroupID)
384 Вызывает GroupHandlers.RemoveAt(InPolicyKey.Index)
```

<a id="sym-1467974"></a>

## UE::MovieScene::FEntityHandle::IsValid

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityIDs.cpp, строка 11 · function

```
bool UE::MovieScene::FEntityHandle::IsValid(const FEntityManager & InEntityManager) const
```

Возвращает результат InEntityManager.IsHandleValid с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11–14

```
13 Возвращает InEntityManager.IsHandleValid(*this)
```

<a id="sym-1467975"></a>

## UE::MovieScene::FComponentTypeIDFilter::Passes

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityIDs.cpp, строка 16 · function

```
bool UE::MovieScene::FComponentTypeIDFilter::Passes(const FComponentMask & Type) const
```

AST · строки 16–20

```
18 Объявляет — FComponentTypeID ConditionComponent = GetComponentType();
19 Возвращает !ConditionComponent || Type.Contains(ConditionComponent) == PassFlag
```

<a id="sym-1467976"></a>

## UMovieSceneEntityInstantiatorSystem::UMovieSceneEntityInstantiatorSystem

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityInstantiatorSystem.cpp, строка 16 · function

```
UMovieSceneEntityInstantiatorSystem::UMovieSceneEntityInstantiatorSystem(const FObjectInitializer & ObjInit)
```

AST · строки 16–20

```
17 Инициализирует — : Super(ObjInit)
19 Записывает в Phase значение UE::MovieScene::ESystemPhase::Instantiation
```

<a id="sym-1467977"></a>

## UMovieSceneEntityInstantiatorSystem::UnlinkStaleObjectBindings

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityInstantiatorSystem.cpp, строка 22 · function

```
void UMovieSceneEntityInstantiatorSystem::UnlinkStaleObjectBindings(UE::MovieScene::TComponentTypeID<FGuid> BindingType)
```

AST · строки 22–63

```
24 Объявляет — using namespace UE::MovieScene;
26 Вызывает MOVIESCENE_DETAILED_SCOPE_CYCLE_COUNTER(MovieSceneEval_UnlinkStaleObjectBindings)
28 Вызывает check(Linker)
30 Объявляет — FInstanceRegistry* InstanceRegistry = Linker->GetInstanceRegistry();
31 Если (!InstanceRegistry->HasInvalidatedBindings())
33   Завершает вызов без значения
36 Объявляет — FBuiltInComponentTypes* Components = FBuiltInComponentTypes::Get();
38 Объявляет — TArray<FMovieSceneEntityID> StaleEntities;
40 Объявляет — auto GatherStaleBindings = [InstanceRegistry, &StaleEntities](FMovieSceneEntityID EntityID, FInstanceHandle InstanceHandle, const FGuid& InObjectBindingID) { if (InstanceRegistry->IsBindingInvalidated(InObjectBindingID, InstanceHandle)) { StaleEntities.Add(EntityID); } };
49 Вызывает FEntityTaskBuilder() .ReadEntityIDs() .Read(Components->InstanceHandle) .Read(BindingType) .FilterAll({ Components->Tags.ImportedEntity }) .FilterNone({ Components->Tags.NeedsUnlink }) .Iterate_PerEntity(&Linker->EntityManager, GatherStaleBindings)
57 Перебор — for (FMovieSceneEntityID Entity : StaleEntities)
60   Вызывает Linker->EntityManager.AddComponent(Entity, Components->Tags.NeedsLink)
61   Вызывает Linker->EntityManager.AddComponent(Entity, Components->Tags.NeedsUnlink, EEntityRecursion::Children)
```

<a id="sym-1467978"></a>

## UMovieSceneEntityInstantiatorSystem::UnlinkStaleObjectBindings::__anonb08b5fb10102

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityInstantiatorSystem.cpp, строка 41 · function

```
UMovieSceneEntityInstantiatorSystem::UnlinkStaleObjectBindings::__anonb08b5fb10102(FMovieSceneEntityID EntityID, FInstanceHandle InstanceHandle, const FGuid& InObjectBindingID)
```

Лямбда AST · строки 41–46

```
40 Захват лямбды — [InstanceRegistry, &StaleEntities]
42 Если (InstanceRegistry->IsBindingInvalidated(InObjectBindingID, InstanceHandle))
44   Вызывает StaleEntities.Add(EntityID)
```

<a id="sym-1467979"></a>

## UMovieSceneEntityInstantiatorSystem::UnlinkStaleObjectBindings

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityInstantiatorSystem.cpp, строка 66 · function

```
void UMovieSceneEntityInstantiatorSystem::UnlinkStaleObjectBindings(UE::MovieScene::TComponentTypeID<FMovieSceneObjectBindingID> BindingType)
```

AST · строки 66–126

```
68 Объявляет — using namespace UE::MovieScene;
70 Вызывает check(Linker)
72 Объявляет — FInstanceRegistry* InstanceRegistry = Linker->GetInstanceRegistry();
73 Если (!InstanceRegistry->HasInvalidatedBindings())
75   Завершает вызов без значения
78 Объявляет — FBuiltInComponentTypes* Components = FBuiltInComponentTypes::Get();
80 Объявляет — TArray<FMovieSceneEntityID> StaleEntities;
82 Объявляет — auto GatherStaleBindings = [InstanceRegistry, &StaleEntities](FMovieSceneEntityID EntityID, FInstanceHandle InstanceHandle, FMovieSceneObjectBindingID InObjectBindingID) { const FSequenceInstance* TargetInstance = &InstanceRegistry->GetInstance(InstanceHandle); FMovieSceneSequenceID ThisSequenceID = TargetInstance->GetSequenceID(); FMovieSceneSequenceID RemappedSequenceID = InObjectBindingID.ResolveSequenceID(ThisSequenceID, TargetInstance->GetSharedPlaybackState()); if (RemappedSequenceID == ThisSequenceID) { if (InstanceRegistry->IsBindingInvalidated(InObjectBindingID.GetGuid(), InstanceHandle)) { StaleEntities.Add(EntityID); } } else { if (!TargetInstance->IsRootSequence()) { TargetInstance = &InstanceRegistry->GetInstance(TargetInstance->GetRootInstanceHandle()); } FInstanceHandle SubInstance = TargetInstance->FindSubInstance(RemappedSequenceID); if (!InstanceRegistry->IsHandleValid(SubInstance) || InstanceRegistry->IsBindingInvalidated(InObjectBindingID.GetGuid(), SubInstance)) { StaleEntities.Add(EntityID); } } };
112 Вызывает FEntityTaskBuilder() .ReadEntityIDs() .Read(Components->InstanceHandle) .Read(BindingType) .FilterAll({ Components->Tags.ImportedEntity }) .FilterNone({ Components->Tags.NeedsUnlink }) .Iterate_PerEntity(&Linker->EntityManager, GatherStaleBindings)
120 Перебор — for (FMovieSceneEntityID Entity : StaleEntities)
123   Вызывает Linker->EntityManager.AddComponent(Entity, Components->Tags.NeedsLink)
124   Вызывает Linker->EntityManager.AddComponent(Entity, Components->Tags.NeedsUnlink, EEntityRecursion::Children)
```

<a id="sym-1467980"></a>

## UMovieSceneEntityInstantiatorSystem::UnlinkStaleObjectBindings::__anonb08b5fb10202

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityInstantiatorSystem.cpp, строка 83 · function

```
UMovieSceneEntityInstantiatorSystem::UnlinkStaleObjectBindings::__anonb08b5fb10202(FMovieSceneEntityID EntityID, FInstanceHandle InstanceHandle, FMovieSceneObjectBindingID InObjectBindingID)
```

Лямбда AST · строки 83–109

```
82 Захват лямбды — [InstanceRegistry, &StaleEntities]
84 Объявляет — const FSequenceInstance* TargetInstance = &InstanceRegistry->GetInstance(InstanceHandle);
86 Объявляет — FMovieSceneSequenceID ThisSequenceID = TargetInstance->GetSequenceID();
87 Объявляет — FMovieSceneSequenceID RemappedSequenceID = InObjectBindingID.ResolveSequenceID(ThisSequenceID, TargetInstance->GetSharedPlaybackState());
89 Если (RemappedSequenceID == ThisSequenceID)
91   Если (InstanceRegistry->IsBindingInvalidated(InObjectBindingID.GetGuid(), InstanceHandle))
93     Вызывает StaleEntities.Add(EntityID)
96 Иначе
98   Если (!TargetInstance->IsRootSequence())
100     Записывает в TargetInstance значение &InstanceRegistry->GetInstance(TargetInstance->GetRootInstanceHandle())
103   Объявляет — FInstanceHandle SubInstance = TargetInstance->FindSubInstance(RemappedSequenceID);
104   Если (!InstanceRegistry->IsHandleValid(SubInstance) || InstanceRegistry->IsBindingInvalidated(InObjectBindingID.GetGuid(), SubInstance))
106     Вызывает StaleEntities.Add(EntityID)
```

<a id="sym-1467981"></a>

## UE::MovieScene::FEntityLedger::UpdateEntities

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityLedger.cpp, строка 21 · function

```
void UE::MovieScene::FEntityLedger::UpdateEntities(UMovieSceneEntitySystemLinker * Linker,const FEntityImportSequenceParams & ImportParams,const FMovieSceneEntityComponentField * EntityField,const FMovieSceneEvaluationFieldEntitySet & NewEntities)
```

AST · строки 21–26

```
23 Объявляет — FMovieSceneEvaluationFieldEntitySet OutConditionalEntities;
24 Объявляет — TMap<uint32, bool> ConditionResultCache;
25 Вызывает UpdateEntities(Linker, ImportParams, EntityField, NewEntities, OutConditionalEntities, ConditionResultCache)
```

<a id="sym-1467982"></a>

## UE::MovieScene::FEntityLedger::UpdateEntities

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityLedger.cpp, строка 28 · function

```
void UE::MovieScene::FEntityLedger::UpdateEntities(UMovieSceneEntitySystemLinker * Linker,const FEntityImportSequenceParams & ImportParams,const FMovieSceneEntityComponentField * EntityField,const FMovieSceneEvaluationFieldEntitySet & NewEntities,FMovieSceneEvaluationFieldEntitySet & OutConditionalEntities,TMap<uint32,bool> & ConditionResultCache)
```

AST · строки 28–75

```
30 Объявляет — FInstanceRegistry* InstanceRegistry = Linker->GetInstanceRegistry();
31 Если (NewEntities.Num() != 0)
34   Если (ImportedEntities.Num() != 0)
36     Объявляет — FComponentMask FinishedMask = FBuiltInComponentTypes::Get()->FinishedMask;
38     Цикл — for (auto It = ImportedEntities.CreateIterator(); It; ++It)
40       Если (!NewEntities.Contains(It.Key()))
42         Если (It.Value().EntityID)
44           Вызывает Linker->EntityManager.AddComponents(It.Value().EntityID, FinishedMask, EEntityRecursion::Full)
46         Вызывает It.RemoveCurrent()
52   Если (ImportedEntities.Num() == 0 || bInvalidated)
54     Перебор — for (const FMovieSceneEvaluationFieldEntityQuery& Query : NewEntities)
56       Вызывает ImportEntity(Linker, ImportParams, EntityField, Query, OutConditionalEntities, ConditionResultCache)
59   Иначе
59     Перебор — for (const FMovieSceneEvaluationFieldEntityQuery& Query : NewEntities)
61       Объявляет — FImportedEntityData Existing = ImportedEntities.FindRef(Query.Entity.Key);
62       Если (!Existing.EntityID || Existing.MetaDataIndex != Query.MetaDataIndex)
64         Вызывает ImportEntity(Linker, ImportParams, EntityField, Query, OutConditionalEntities, ConditionResultCache)
68 Иначе
70   Вызывает UnlinkEverything(Linker)
74 Записывает в bInvalidated значение false
```

<a id="sym-1467983"></a>

## UE::MovieScene::FEntityLedger::UpdateOneShotEntities

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityLedger.cpp, строка 77 · function

```
void UE::MovieScene::FEntityLedger::UpdateOneShotEntities(UMovieSceneEntitySystemLinker * Linker,const FEntityImportSequenceParams & ImportParams,const FMovieSceneEntityComponentField * EntityField,const FMovieSceneEvaluationFieldEntitySet & NewEntities)
```

AST · строки 77–81

```
79 Объявляет — TMap<uint32, bool> ConditionResultCache;
80 Вызывает UpdateOneShotEntities(Linker, ImportParams, EntityField, NewEntities, ConditionResultCache)
```

<a id="sym-1467984"></a>

## UE::MovieScene::FEntityLedger::UpdateOneShotEntities

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityLedger.cpp, строка 83 · function

```
void UE::MovieScene::FEntityLedger::UpdateOneShotEntities(UMovieSceneEntitySystemLinker * Linker,const FEntityImportSequenceParams & ImportParams,const FMovieSceneEntityComponentField * EntityField,const FMovieSceneEvaluationFieldEntitySet & NewEntities,TMap<uint32,bool> & ConditionResultCache)
```

AST · строки 83–163

```
85 Вызывает checkf(OneShotEntities.Num() == 0, TEXT("One shot entities should not be updated multiple times per-evaluation. They must not have gotten cleaned up correctly."))
86 Если (NewEntities.Num() == 0)
88   Завершает вызов без значения
91 Объявляет — FEntityImportParams Params;
92 Записывает в Params.Sequence значение ImportParams
94 Объявляет — FMovieSceneEvaluationFieldEntitySet DummyEntitySet;
95 Перебор — for (const FMovieSceneEvaluationFieldEntityQuery& Query : NewEntities)
97   Объявляет — UObject* EntityOwner = Query.Entity.Key.EntityOwner.Get();
98   Объявляет — IMovieSceneEntityProvider* Provider = Cast<IMovieSceneEntityProvider>(EntityOwner);
99   Если (!Provider)
101     Переходит к следующей итерации — continue;
104   Записывает в Params.EntityID значение Query.Entity.Key.EntityID
106   Если (EntityField)
108     Записывает в Params.EntityMetaData значение EntityField->FindMetaData(Query)
109     Записывает в Params.SharedMetaData значение EntityField->FindSharedMetaData(Query)
112   Если (ImportParams.bPreRoll && (Params.EntityMetaData == nullptr || Params.EntityMetaData->bEvaluateInSequencePreRoll == false))
114     Завершает вызов без значения
116   Если (ImportParams.bPostRoll && (Params.EntityMetaData == nullptr || Params.EntityMetaData->bEvaluateInSequencePostRoll == false))
118     Завершает вызов без значения
122   Если (!CanImportEntity(Linker, ImportParams, EntityField, Query, DummyEntitySet, ConditionResultCache))
124     Завершает вызов без значения
127   Объявляет — FImportedEntity ImportedEntity;
128   Вызывает Provider->ImportEntity(Linker, Params, &ImportedEntity)
130   Если (!ImportedEntity.IsEmpty())
132     Если (UMovieSceneDecorationContainerObject* DecorationContainer = Cast<UMovieSceneDecorationContainerObject>(EntityOwner))
134       Перебор — for (UObject* Decoration : DecorationContainer->GetDecorations())
136         Если (IMovieSceneEntityDecorator* EntityDecorator = Cast<IMovieSceneEntityDecorator>(Decoration))
138           Вызывает EntityDecorator->ExtendEntity(Linker, Params, &ImportedEntity)
143     Если (UMovieSceneSection* Section = Cast<UMovieSceneSection>(EntityOwner))
145       Вызывает Section->BuildDefaultComponents(Linker, Params, &ImportedEntity)
147       Если (UMovieSceneTrack* Track = Section->GetTypedOuter<UMovieSceneTrack>())
149         Перебор — for (UObject* Decoration : Track->GetDecorations())
151           Если (IMovieSceneEntityDecorator* EntityDecorator = Cast<IMovieSceneEntityDecorator>(Decoration))
153             Вызывает EntityDecorator->ExtendEntity(Linker, Params, &ImportedEntity)
159     Объявляет — FMovieSceneEntityID NewEntityID = ImportedEntity.Manufacture(Params, &Linker->EntityManager);
160     Вызывает OneShotEntities.Add(NewEntityID)
```

<a id="sym-1467985"></a>

## UE::MovieScene::FEntityLedger::UpdateConditionalEntities

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityLedger.cpp, строка 165 · function

```
void UE::MovieScene::FEntityLedger::UpdateConditionalEntities(UMovieSceneEntitySystemLinker * Linker,const FEntityImportSequenceParams & ImportParams,const FMovieSceneEntityComponentField * EntityField,const FMovieSceneEvaluationFieldEntitySet & ConditionalEntities)
```

AST · строки 165–248

```
167 Если (ConditionalEntities.Num() == 0 || EntityField == nullptr)
169   Завершает вызов без значения
172 Объявляет — FEntityImportParams Params;
173 Записывает в Params.Sequence значение ImportParams
174 Объявляет — FMovieSceneEvaluationFieldEntitySet DummyEntitySet;
175 Объявляет — TMap<uint32, bool> ConditionResultCache;
176 Вызывает ConditionResultCache.Reserve(ConditionalEntities.Num())
177 Перебор — for (const FMovieSceneEvaluationFieldEntityQuery& Query : ConditionalEntities)
179   Записывает в Params.EntityID значение Query.Entity.Key.EntityID
181   Если (EntityField)
183     Записывает в Params.EntityMetaData значение EntityField->FindMetaData(Query)
184     Записывает в Params.SharedMetaData значение EntityField->FindSharedMetaData(Query)
188   Объявляет — bool bConditionPassed = CanImportEntity(Linker, ImportParams, EntityField, Query, DummyEntitySet, ConditionResultCache, true);
190   Объявляет — FImportedEntityData& EntityData = ImportedEntities.FindOrAdd(Query.Entity.Key);
191   Если (bConditionPassed && (!EntityData.EntityID || EntityData.MetaDataIndex != Query.MetaDataIndex))
194     Записывает в EntityData.MetaDataIndex значение Query.MetaDataIndex
195     Объявляет — UObject* EntityOwner = Query.Entity.Key.EntityOwner.Get();
196     Объявляет — IMovieSceneEntityProvider* Provider = Cast<IMovieSceneEntityProvider>(EntityOwner);
197     Если (!Provider)
199       Завершает вызов без значения
202     Объявляет — FImportedEntity ImportedEntity;
203     Вызывает Provider->ImportEntity(Linker, Params, &ImportedEntity)
205     Если (!ImportedEntity.IsEmpty())
207       Если (UMovieSceneDecorationContainerObject* DecorationContainer = Cast<UMovieSceneDecorationContainerObject>(EntityOwner))
209         Перебор — for (UObject* Decoration : DecorationContainer->GetDecorations())
211           Если (IMovieSceneEntityDecorator* EntityDecorator = Cast<IMovieSceneEntityDecorator>(Decoration))
213             Вызывает EntityDecorator->ExtendEntity(Linker, Params, &ImportedEntity)
218       Если (UMovieSceneSection* Section = Cast<UMovieSceneSection>(EntityOwner))
220         Вызывает Section->BuildDefaultComponents(Linker, Params, &ImportedEntity)
222         Если (UMovieSceneTrack* Track = Section->GetTypedOuter<UMovieSceneTrack>())
224           Перебор — for (UObject* Decoration : Track->GetDecorations())
226             Если (IMovieSceneEntityDecorator* EntityDecorator = Cast<IMovieSceneEntityDecorator>(Decoration))
228               Вызывает EntityDecorator->ExtendEntity(Linker, Params, &ImportedEntity)
234       Объявляет — FMovieSceneEntityID NewEntityID = ImportedEntity.Manufacture(Params, &Linker->EntityManager);
236       Вызывает Linker->EntityManager.ReplaceEntityID(EntityData.EntityID, NewEntityID)
239   Иначе
239     Если (!bConditionPassed && EntityData.EntityID)
242       Объявляет — FComponentMask FinishedMask = FBuiltInComponentTypes::Get()->FinishedMask;
243       Вызывает Linker->EntityManager.AddComponents(EntityData.EntityID, FinishedMask, EEntityRecursion::Full)
244       Записывает в EntityData.EntityID значение FMovieSceneEntityID()
245       Записывает в EntityData.MetaDataIndex значение INDEX_NONE
```

<a id="sym-1467986"></a>

## UE::MovieScene::FEntityLedger::Invalidate

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityLedger.cpp, строка 250 · function

```
void UE::MovieScene::FEntityLedger::Invalidate()
```

Выполняет присваивание bInvalidated из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 250–253

```
252 Записывает в bInvalidated значение true
```

<a id="sym-1467987"></a>

## UE::MovieScene::FEntityLedger::IsEmpty

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityLedger.cpp, строка 255 · function

```
bool UE::MovieScene::FEntityLedger::IsEmpty() const
```

AST · строки 255–258

```
257 Возвращает ImportedEntities.Num() == 0
```

<a id="sym-1467988"></a>

## UE::MovieScene::FEntityLedger::HasImportedEntity

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityLedger.cpp, строка 260 · function

```
bool UE::MovieScene::FEntityLedger::HasImportedEntity(const FMovieSceneEvaluationFieldEntityKey & EntityKey) const
```

Возвращает результат ImportedEntities.Contains с аргументами EntityKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 260–263

```
262 Возвращает ImportedEntities.Contains(EntityKey)
```

<a id="sym-1467989"></a>

## UE::MovieScene::FEntityLedger::FindImportedEntity

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityLedger.cpp, строка 265 · function

```
FMovieSceneEntityID UE::MovieScene::FEntityLedger::FindImportedEntity(const FMovieSceneEvaluationFieldEntityKey & EntityKey) const
```

AST · строки 265–268

```
267 Возвращает ImportedEntities.FindRef(EntityKey).EntityID
```

<a id="sym-1467990"></a>

## UE::MovieScene::FEntityLedger::FindImportedEntities

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityLedger.cpp, строка 270 · function

```
void UE::MovieScene::FEntityLedger::FindImportedEntities(TWeakObjectPtr<UObject> EntityOwner,TArray<FMovieSceneEntityID> & OutEntityIDs) const
```

AST · строки 270–279

```
272 Перебор — for (const TPair<FMovieSceneEvaluationFieldEntityKey, FImportedEntityData>& Pair : ImportedEntities)
274   Если (Pair.Key.EntityOwner == EntityOwner)
276     Вызывает OutEntityIDs.Add(Pair.Value.EntityID)
```

<a id="sym-1467991"></a>

## UE::MovieScene::FEntityLedger::CanImportEntity

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityLedger.cpp, строка 281 · function

```
bool UE::MovieScene::FEntityLedger::CanImportEntity(UMovieSceneEntitySystemLinker * Linker,const FEntityImportSequenceParams & ImportParams,const FMovieSceneEntityComponentField * EntityField,const FMovieSceneEvaluationFieldEntityQuery & Query,FMovieSceneEvaluationFieldEntitySet & OutPerTickConditionalEntities,TMap<uint32,bool> & ConditionResultCache,bool bUpdatingPerTickEntities)
```

AST · строки 281–335

```
284 Объявляет — const FMovieSceneEvaluationFieldEntityMetaData* EntityMetadata = EntityField ? EntityField->FindMetaData(Query) : nullptr;
285 Если (!EntityMetadata || !EntityMetadata->Condition)
287   Возвращает true
291 Объявляет — const FInstanceRegistry* InstanceRegistry = Linker->GetInstanceRegistry();
292 Объявляет — const FSequenceInstance& SequenceInstance = InstanceRegistry->GetInstance(ImportParams.InstanceHandle);
294 Объявляет — bool bCanCacheResult = EntityMetadata->Condition->CanCacheResult(SequenceInstance.GetSharedPlaybackState());
295 Если (!bCanCacheResult)
298   Вызывает OutPerTickConditionalEntities.Add(Query)
301 Объявляет — FGuid BindingID;
303 Если (EntityField)
305   Если (const FMovieSceneEvaluationFieldSharedEntityMetaData* SharedMetadata = EntityField->FindSharedMetaData(Query))
307     Записывает в BindingID значение SharedMetadata->ObjectBindingID
314 Если (!bUpdatingPerTickEntities && BindingID.IsValid() && EntityMetadata->Condition->GetConditionScope() != EMovieSceneConditionScope::Global)
316   Возвращает true
319 Объявляет — uint32 CacheKey = EntityMetadata->Condition->ComputeCacheKey(BindingID, ImportParams.SequenceID, SequenceInstance.GetSharedPlaybackState(), Query.Entity.Key.EntityOwner.Get());
321 Если (bool* CachedResult = ConditionResultCache.Find(CacheKey))
323   Возвращает *CachedResult
325 Иначе
327   Объявляет — bool bResult = EntityMetadata->Condition->EvaluateCondition(BindingID, ImportParams.SequenceID, SequenceInstance.GetSharedPlaybackState());
329   Если (bCanCacheResult || bUpdatingPerTickEntities)
331     Вызывает ConditionResultCache.Add(CacheKey, bResult)
333   Возвращает bResult
```

<a id="sym-1467992"></a>

## UE::MovieScene::FEntityLedger::ImportEntity

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityLedger.cpp, строка 337 · function

```
void UE::MovieScene::FEntityLedger::ImportEntity(UMovieSceneEntitySystemLinker * Linker,const FEntityImportSequenceParams & ImportParams,const FMovieSceneEntityComponentField * EntityField,const FMovieSceneEvaluationFieldEntityQuery & Query)
```

AST · строки 337–342

```
339 Объявляет — FMovieSceneEvaluationFieldEntitySet OutConditionalEntities;
340 Объявляет — TMap<uint32, bool> ConditionResultCache;
341 Вызывает ImportEntity(Linker, ImportParams, EntityField, Query, OutConditionalEntities, ConditionResultCache)
```

<a id="sym-1467993"></a>

## UE::MovieScene::FEntityLedger::ImportEntity

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityLedger.cpp, строка 344 · function

```
void UE::MovieScene::FEntityLedger::ImportEntity(UMovieSceneEntitySystemLinker * Linker,const FEntityImportSequenceParams & ImportParams,const FMovieSceneEntityComponentField * EntityField,const FMovieSceneEvaluationFieldEntityQuery & Query,FMovieSceneEvaluationFieldEntitySet & OutPerTickConditionalEntities,TMap<uint32,bool> & ConditionResultCache)
```

AST · строки 344–437

```
347 Объявляет — FImportedEntityData& EntityData = ImportedEntities.FindOrAdd(Query.Entity.Key);
348 Записывает в EntityData.MetaDataIndex значение Query.MetaDataIndex
350 Объявляет — UObject* EntityOwner = Query.Entity.Key.EntityOwner.Get();
351 Объявляет — IMovieSceneEntityProvider* Provider = Cast<IMovieSceneEntityProvider>(EntityOwner);
352 Если (!Provider)
354   Завершает вызов без значения
357 Объявляет — FEntityImportParams Params;
358 Записывает в Params.Sequence значение ImportParams
359 Записывает в Params.EntityID значение Query.Entity.Key.EntityID
361 Если (EntityField)
363   Записывает в Params.EntityMetaData значение EntityField->FindMetaData(Query)
364   Записывает в Params.SharedMetaData значение EntityField->FindSharedMetaData(Query)
367 Объявляет — bool bUnsupportedPrePostRoll = false;
368 Если (ImportParams.bPreRoll && (Params.EntityMetaData == nullptr || Params.EntityMetaData->bEvaluateInSequencePreRoll == false))
370   Записывает в bUnsupportedPrePostRoll значение true
372 Иначе
372   Если (ImportParams.bPostRoll && (Params.EntityMetaData == nullptr || Params.EntityMetaData->bEvaluateInSequencePostRoll == false))
374     Записывает в bUnsupportedPrePostRoll значение true
376 Если (bUnsupportedPrePostRoll)
378   Если (EntityData.EntityID)
382     Вызывает Linker->EntityManager.AddComponents(EntityData.EntityID, FBuiltInComponentTypes::Get()->FinishedMask, EEntityRecursion::Full)
383     Записывает в EntityData.EntityID значение FMovieSceneEntityID()
385   Завершает вызов без значения
389 Если (!CanImportEntity(Linker, ImportParams, EntityField, Query, OutPerTickConditionalEntities, ConditionResultCache))
392   Если (EntityData.EntityID)
394     Объявляет — FComponentMask FinishedMask = FBuiltInComponentTypes::Get()->FinishedMask;
395     Вызывает Linker->EntityManager.AddComponents(EntityData.EntityID, FinishedMask, EEntityRecursion::Full)
396     Записывает в EntityData.EntityID значение FMovieSceneEntityID()
398   Завершает вызов без значения
401 Объявляет — FImportedEntity ImportedEntity;
402 Вызывает Provider->ImportEntity(Linker, Params, &ImportedEntity)
404 Если (!ImportedEntity.IsEmpty())
406   Если (UMovieSceneDecorationContainerObject* DecorationContainer = Cast<UMovieSceneDecorationContainerObject>(EntityOwner))
408     Перебор — for (UObject* Decoration : DecorationContainer->GetDecorations())
410       Если (IMovieSceneEntityDecorator* EntityDecorator = Cast<IMovieSceneEntityDecorator>(Decoration))
412         Вызывает EntityDecorator->ExtendEntity(Linker, Params, &ImportedEntity)
417   Если (UMovieSceneSection* Section = Cast<UMovieSceneSection>(EntityOwner))
419     Вызывает Section->BuildDefaultComponents(Linker, Params, &ImportedEntity)
421     Если (UMovieSceneTrack* Track = Section->GetTypedOuter<UMovieSceneTrack>())
423       Перебор — for (UObject* Decoration : Track->GetDecorations())
425         Если (IMovieSceneEntityDecorator* EntityDecorator = Cast<IMovieSceneEntityDecorator>(Decoration))
427           Вызывает EntityDecorator->ExtendEntity(Linker, Params, &ImportedEntity)
433   Объявляет — FMovieSceneEntityID NewEntityID = ImportedEntity.Manufacture(Params, &Linker->EntityManager);
435   Вызывает Linker->EntityManager.ReplaceEntityID(EntityData.EntityID, NewEntityID)
```

<a id="sym-1467994"></a>

## UE::MovieScene::FEntityLedger::UnlinkEverything

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityLedger.cpp, строка 439 · function

```
void UE::MovieScene::FEntityLedger::UnlinkEverything(UMovieSceneEntitySystemLinker * Linker,EUnlinkEverythingMode UnlinkMode)
```

AST · строки 439–456

```
441 Объявляет — FComponentTypeID NeedsLink = FBuiltInComponentTypes::Get()->Tags.NeedsLink;
442 Объявляет — FComponentMask FinishedMask = FBuiltInComponentTypes::Get()->FinishedMask;
444 Перебор — for (TPair<FMovieSceneEvaluationFieldEntityKey, FImportedEntityData>& Pair : ImportedEntities)
446   Если (Pair.Value.EntityID)
448     Если (UnlinkMode == EUnlinkEverythingMode::CleanGarbage)
450       Вызывает Linker->EntityManager.RemoveComponent(Pair.Value.EntityID, NeedsLink, EEntityRecursion::Full)
452     Вызывает Linker->EntityManager.AddComponents(Pair.Value.EntityID, FinishedMask, EEntityRecursion::Full)
455 Вызывает ImportedEntities.Empty()
```

<a id="sym-1467995"></a>

## UE::MovieScene::FEntityLedger::UnlinkOneShots

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityLedger.cpp, строка 458 · function

```
void UE::MovieScene::FEntityLedger::UnlinkOneShots(UMovieSceneEntitySystemLinker * Linker)
```

AST · строки 458–467

```
460 Объявляет — FComponentMask FinishedMask = FBuiltInComponentTypes::Get()->FinishedMask;
462 Перебор — for (FMovieSceneEntityID Entity : OneShotEntities)
464   Вызывает Linker->EntityManager.AddComponents(Entity, FinishedMask, EEntityRecursion::Full)
466 Вызывает OneShotEntities.Empty()
```

<a id="sym-1467996"></a>

## UE::MovieScene::FEntityLedger::CleanupLinkerEntities

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityLedger.cpp, строка 469 · function

```
void UE::MovieScene::FEntityLedger::CleanupLinkerEntities(const TSet<FMovieSceneEntityID> & LinkerEntities)
```

AST · строки 469–486

```
471 Цикл — for (int32 Index = OneShotEntities.Num()-1; Index >= 0; --Index)
473   Если (LinkerEntities.Contains(OneShotEntities[Index]))
475     Вызывает OneShotEntities.RemoveAtSwap(Index, EAllowShrinking::No)
478 Цикл — for (auto It = ImportedEntities.CreateIterator(); It; ++It)
480   Объявляет — FMovieSceneEntityID EntityID = It.Value().EntityID;
481   Если (EntityID && LinkerEntities.Contains(EntityID))
483     Вызывает It.RemoveCurrent()
```

<a id="sym-1467997"></a>

## UE::MovieScene::FEntityLedger::TagGarbage

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityLedger.cpp, строка 488 · function

```
void UE::MovieScene::FEntityLedger::TagGarbage(UMovieSceneEntitySystemLinker * Linker)
```

AST · строки 488–505

```
490 Объявляет — FComponentTypeID NeedsLink = FBuiltInComponentTypes::Get()->Tags.NeedsLink;
491 Объявляет — FComponentTypeID NeedsUnlink = FBuiltInComponentTypes::Get()->Tags.NeedsUnlink;
493 Цикл — for (auto It = ImportedEntities.CreateIterator(); It; ++It)
495   Если (!It.Key().EntityOwner.IsValid())
497     Если (It.Value().EntityID)
499       Вызывает Linker->EntityManager.RemoveComponent(It.Value().EntityID, NeedsLink, EEntityRecursion::Full)
500       Вызывает Linker->EntityManager.AddComponent(It.Value().EntityID, NeedsUnlink, EEntityRecursion::Full)
502     Вызывает It.RemoveCurrent()
```

<a id="sym-1467998"></a>

## UE::MovieScene::FEntityLedger::Contains

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityLedger.cpp, строка 507 · function

```
bool UE::MovieScene::FEntityLedger::Contains(UMovieSceneEntitySystemLinker * Linker,const FEntityComponentFilter & Filter) const
```

AST · строки 507–539

```
509 Объявляет — bool bResult = false;
511 Объявляет — auto Visit = [&Filter, &bResult, Linker](FMovieSceneEntityID EntityID) { bResult = Filter.Match(Linker->EntityManager.GetEntityType(EntityID)); };
516 Перебор — for (FMovieSceneEntityID EntityID : OneShotEntities)
518   Вызывает Visit(EntityID)
519   Вызывает Linker->EntityManager.IterateChildren_ParentFirst(EntityID, Visit)
521   Если (bResult)
523     Возвращает true
527 Перебор — for (const TPair<FMovieSceneEvaluationFieldEntityKey, FImportedEntityData>& Pair : ImportedEntities)
529   Вызывает Visit(Pair.Value.EntityID)
530   Вызывает Linker->EntityManager.IterateChildren_ParentFirst(Pair.Value.EntityID, Visit)
532   Если (bResult)
534     Возвращает true
538 Возвращает bResult
```

<a id="sym-1467999"></a>

## UE::MovieScene::FEntityLedger::Contains::__anone40d66df0102

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityLedger.cpp, строка 512 · function

```
UE::MovieScene::FEntityLedger::Contains::__anone40d66df0102(FMovieSceneEntityID EntityID)
```

Лямбда AST · строки 512–514

```
511 Захват лямбды — [&Filter, &bResult, Linker]
513 Записывает в bResult значение Filter.Match(Linker->EntityManager.GetEntityType(EntityID))
```

<a id="sym-1468000"></a>

## UE::MovieScene::FEntityLedger::MutateAll

Source/Runtime/MovieScene/Private/EntitySystem/MovieSceneEntityLedger.cpp, строка 541 · function

```
void UE::MovieScene::FEntityLedger::MutateAll(UMovieSceneEntitySystemLinker * Linker,const FEntityComponentFilter & Filter,const IMovieScenePerEntityMutation & Mutation) const
```

AST · строки 541–572

```
543 Объявляет — auto Visit = [&Filter, &Mutation, Linker](FMovieSceneEntityID EntityID) { const FComponentMask& ExistingType = Linker->EntityManager.GetEntityType(EntityID); if (Filter.Match(ExistingType)) { FComponentMask NewType = ExistingType; Mutation.CreateMutation(&Linker->EntityManager, &NewType); if (!NewType.CompareSetBits(ExistingType)) { Linker->EntityManager.ChangeEntityType(EntityID, NewType); FEntityInfo EntityInfo = Linker->EntityManager.GetEntity(EntityID); Mutation.InitializeEntities(EntityInfo.Data.AsRange(), NewType); } } };
561 Перебор — for (FMovieSceneEntityID EntityID : OneShotEntities)
563   Вызывает Visit(EntityID)
564   Вызывает Linker->EntityManager.IterateChildren_ParentFirst(EntityID, Visit)
567 Перебор — for (const TPair<FMovieSceneEvaluationFieldEntityKey, FImportedEntityData>& Pair : ImportedEntities)
569   Вызывает Visit(Pair.Value.EntityID)
570   Вызывает Linker->EntityManager.IterateChildren_ParentFirst(Pair.Value.EntityID, Visit)
```

