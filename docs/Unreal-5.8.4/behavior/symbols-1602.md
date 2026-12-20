# Записи 1601001–1602000

[По модулям](README.md) · [Предыдущий том](symbols-1601.md) · [Следующий том](symbols-1603.md)

<a id="sym-1601001"></a>

## SAndroidWebBrowserWidget::HandleReceivedError

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWidget.cpp, строка 848 · function

```
void SAndroidWebBrowserWidget::HandleReceivedError(jint ErrorCode,jstring,jstring JUrl)
```

AST · строки 848–867

```
850 Объявляет — JNIEnv* JEnv = FAndroidApplication::GetJavaEnv();
852 Объявляет — FString Url = FJavaHelper::FStringFromParam(JEnv, JUrl);
853 Если (WebBrowserWindowPtr.IsValid())
855   Объявляет — TSharedPtr<FAndroidWebBrowserWindow> BrowserWindow = WebBrowserWindowPtr.Pin();
856   Если (BrowserWindow.IsValid())
858     Объявляет — FGraphEventRef OnNotifyDocumentError = FFunctionGraphTask::CreateAndDispatchWhenReady([&]() { BrowserWindow->NotifyDocumentError(Url, ErrorCode); }, TStatId(), NULL, ENamedThreads::GameThread);
863     Объявляет — FAppEventManager::GameThreadTicker Ticker;
864     Вызывает FTaskGraphInterface::Get().WaitUntilTaskCompletes(OnNotifyDocumentError)
```

<a id="sym-1601002"></a>

## SAndroidWebBrowserWidget::HandleReceivedError::__anon7997bbfb0c02

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWidget.cpp, строка 859 · function

```
SAndroidWebBrowserWidget::HandleReceivedError::__anon7997bbfb0c02()
```

Лямбда AST · строки 859–861

```
858 Захват лямбды — [&]
860 Вызывает BrowserWindow->NotifyDocumentError(Url, ErrorCode)
```

<a id="sym-1601003"></a>

## SAndroidWebBrowserWidget::FloatingCloseButtonPressed

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWidget.cpp, строка 869 · function

```
void SAndroidWebBrowserWidget::FloatingCloseButtonPressed()
```

AST · строки 869–885

```
871 Если (WebBrowserWindowPtr.IsValid())
873   Объявляет — TSharedPtr<FAndroidWebBrowserWindow> BrowserWindow = WebBrowserWindowPtr.Pin();
874   Если (BrowserWindow.IsValid())
876     Объявляет — FGraphEventRef OnRequestClose = FFunctionGraphTask::CreateAndDispatchWhenReady([&]() { BrowserWindow->FloatingCloseButtonPressed(); }, TStatId(), NULL, ENamedThreads::GameThread);
881     Объявляет — FAppEventManager::GameThreadTicker Ticker;
882     Вызывает FTaskGraphInterface::Get().WaitUntilTaskCompletes(OnRequestClose)
```

<a id="sym-1601004"></a>

## SAndroidWebBrowserWidget::FloatingCloseButtonPressed::__anon7997bbfb0d02

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWidget.cpp, строка 877 · function

```
SAndroidWebBrowserWidget::FloatingCloseButtonPressed::__anon7997bbfb0d02()
```

Лямбда AST · строки 877–879

```
876 Захват лямбды — [&]
878 Вызывает BrowserWindow->FloatingCloseButtonPressed()
```

<a id="sym-1601005"></a>

## UE::Jni::FWebViewControl::FloatingCloseButtonPressed

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWidget.cpp, строка 889 · function

```
void JNICALL UE::Jni::FWebViewControl::FloatingCloseButtonPressed(JNIEnv * JEnv,jobject Client)
```

Границы Ctags · строки 889–896

```
891 Объявляет — TSharedPtr<SAndroidWebBrowserWidget> Widget = SAndroidWebBrowserWidget::GetWidgetPtr(JEnv, Client);
892 Если (Widget.IsValid())
894   Вызывает Widget->FloatingCloseButtonPressed()
```

<a id="sym-1601006"></a>

## UE::Jni::FWebViewControl::FViewClient::shouldInterceptRequestImpl

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWidget.cpp, строка 898 · function

```
UE::Jni::Java::Lang::TArray<jbyte> * JNICALL UE::Jni::FWebViewControl::FViewClient::shouldInterceptRequestImpl(JNIEnv * JEnv,jobject Client,jstring JUrl)
```

Границы Ctags · строки 898–909

```
900 Объявляет — TSharedPtr<SAndroidWebBrowserWidget> Widget = SAndroidWebBrowserWidget::GetWidgetPtr(JEnv, Client);
901 Если (Widget.IsValid())
903   Возвращает reinterpret_cast<Java::Lang::TArray<jbyte>*>(Widget->HandleShouldInterceptRequest(JUrl))
905 Иначе
907   Возвращает nullptr
```

<a id="sym-1601007"></a>

## UE::Jni::FWebViewControl::FViewClient::shouldOverrideUrlLoading

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWidget.cpp, строка 911 · function

```
jboolean JNICALL UE::Jni::FWebViewControl::FViewClient::shouldOverrideUrlLoading(JNIEnv * JEnv,jobject Client,Android::WebKit::FWebView *,jstring JUrl)
```

Границы Ctags · строки 911–922

```
913 Объявляет — TSharedPtr<SAndroidWebBrowserWidget> Widget = SAndroidWebBrowserWidget::GetWidgetPtr(JEnv, Client);
914 Если (Widget.IsValid())
916   Возвращает Widget->HandleShouldOverrideUrlLoading(JUrl)
918 Иначе
920   Возвращает false
```

<a id="sym-1601008"></a>

## UE::Jni::FWebViewControl::FViewClient::onPageLoad

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWidget.cpp, строка 924 · function

```
void JNICALL UE::Jni::FWebViewControl::FViewClient::onPageLoad(JNIEnv * JEnv,jobject Client,jstring JUrl,jboolean bIsLoading,jint HistorySize,jint HistoryPosition)
```

Границы Ctags · строки 924–931

```
926 Объявляет — TSharedPtr<SAndroidWebBrowserWidget> Widget = SAndroidWebBrowserWidget::GetWidgetPtr(JEnv, Client);
927 Если (Widget.IsValid())
929   Вызывает Widget->HandlePageLoad(JUrl, bIsLoading, HistorySize, HistoryPosition)
```

<a id="sym-1601009"></a>

## UE::Jni::FWebViewControl::FViewClient::onReceivedError

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWidget.cpp, строка 933 · function

```
void JNICALL UE::Jni::FWebViewControl::FViewClient::onReceivedError(JNIEnv * JEnv,jobject Client,Android::WebKit::FWebView *,jint ErrorCode,jstring Description,jstring JUrl)
```

Границы Ctags · строки 933–940

```
935 Объявляет — TSharedPtr<SAndroidWebBrowserWidget> Widget = SAndroidWebBrowserWidget::GetWidgetPtr(JEnv, Client);
936 Если (Widget.IsValid())
938   Вызывает Widget->HandleReceivedError(ErrorCode, Description, JUrl)
```

<a id="sym-1601010"></a>

## UE::Jni::FWebViewControl::FChromeClient::onJsAlert

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWidget.cpp, строка 942 · function

```
jboolean JNICALL UE::Jni::FWebViewControl::FChromeClient::onJsAlert(JNIEnv * JEnv,jobject Client,Android::WebKit::FWebView *,jstring JUrl,jstring Message,Android::WebKit::FJsResult * Result)
```

Границы Ctags · строки 942–953

```
944 Объявляет — TSharedPtr<SAndroidWebBrowserWidget> Widget = SAndroidWebBrowserWidget::GetWidgetPtr(JEnv, Client);
945 Если (Widget.IsValid())
947   Возвращает Widget->HandleJsDialog(EWebBrowserDialogType::Alert, JUrl, Message, Result)
949 Иначе
951   Возвращает false
```

<a id="sym-1601011"></a>

## UE::Jni::FWebViewControl::FChromeClient::onJsBeforeUnload

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWidget.cpp, строка 955 · function

```
jboolean JNICALL UE::Jni::FWebViewControl::FChromeClient::onJsBeforeUnload(JNIEnv * JEnv,jobject Client,Android::WebKit::FWebView *,jstring JUrl,jstring Message,Android::WebKit::FJsResult * Result)
```

Границы Ctags · строки 955–966

```
957 Объявляет — TSharedPtr<SAndroidWebBrowserWidget> Widget = SAndroidWebBrowserWidget::GetWidgetPtr(JEnv, Client);
958 Если (Widget.IsValid())
960   Возвращает Widget->HandleJsDialog(EWebBrowserDialogType::Unload, JUrl, Message, Result)
962 Иначе
964   Возвращает false
```

<a id="sym-1601012"></a>

## UE::Jni::FWebViewControl::FChromeClient::onJsConfirm

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWidget.cpp, строка 968 · function

```
jboolean JNICALL UE::Jni::FWebViewControl::FChromeClient::onJsConfirm(JNIEnv * JEnv,jobject Client,Android::WebKit::FWebView *,jstring JUrl,jstring Message,Android::WebKit::FJsResult * Result)
```

Границы Ctags · строки 968–979

```
970 Объявляет — TSharedPtr<SAndroidWebBrowserWidget> Widget = SAndroidWebBrowserWidget::GetWidgetPtr(JEnv, Client);
971 Если (Widget.IsValid())
973   Возвращает Widget->HandleJsDialog(EWebBrowserDialogType::Confirm, JUrl, Message, Result)
975 Иначе
977   Возвращает false
```

<a id="sym-1601013"></a>

## UE::Jni::FWebViewControl::FChromeClient::onJsPrompt

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWidget.cpp, строка 981 · function

```
jboolean JNICALL UE::Jni::FWebViewControl::FChromeClient::onJsPrompt(JNIEnv * JEnv,jobject Client,Android::WebKit::FWebView *,jstring JUrl,jstring Message,jstring DefaultValue,Android::WebKit::FJsPromptResult * Result)
```

Границы Ctags · строки 981–992

```
983 Объявляет — TSharedPtr<SAndroidWebBrowserWidget> Widget = SAndroidWebBrowserWidget::GetWidgetPtr(JEnv, Client);
984 Если (Widget.IsValid())
986   Возвращает Widget->HandleJsPrompt(JUrl, Message, DefaultValue, Result)
988 Иначе
990   Возвращает false
```

<a id="sym-1601014"></a>

## UE::Jni::FWebViewControl::FChromeClient::onReceivedTitle

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWidget.cpp, строка 994 · function

```
void JNICALL UE::Jni::FWebViewControl::FChromeClient::onReceivedTitle(JNIEnv * JEnv,jobject Client,Android::WebKit::FWebView *,jstring Title)
```

Границы Ctags · строки 994–1001

```
996 Объявляет — TSharedPtr<SAndroidWebBrowserWidget> Widget = SAndroidWebBrowserWidget::GetWidgetPtr(JEnv, Client);
997 Если (Widget.IsValid())
999   Вызывает Widget->HandleReceivedTitle(Title)
```

<a id="sym-1601015"></a>

## SAndroidWebBrowserWidget::SLATE_BEGIN_ARGS

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWidget.h, строка 30 · function

```
SAndroidWebBrowserWidget::SLATE_BEGIN_ARGS(SAndroidWebBrowserWidget)
```

AST · строки 30–34

```
31 Инициализирует — : _InitialURL("about:blank") , _UseTransparency(false) , _EnablePaymentRequest(false)
34 Пустое тело функции.
```

<a id="sym-1601016"></a>

## SAndroidWebBrowserWidget::SLATE_ARGUMENT

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWidget.h, строка 36 · prototype

```
SAndroidWebBrowserWidget::SLATE_ARGUMENT(FString,InitialURL)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1601017"></a>

## SAndroidWebBrowserWidget::SLATE_ARGUMENT

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWidget.h, строка 37 · prototype

```
SAndroidWebBrowserWidget::SLATE_ARGUMENT(bool,UseTransparency)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1601018"></a>

## SAndroidWebBrowserWidget::SLATE_ARGUMENT

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWidget.h, строка 38 · prototype

```
SAndroidWebBrowserWidget::SLATE_ARGUMENT(TSharedPtr<FAndroidWebBrowserWindow>,WebBrowserWindow)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1601019"></a>

## SAndroidWebBrowserWidget::SLATE_ARGUMENT

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWidget.h, строка 39 · prototype

```
SAndroidWebBrowserWidget::SLATE_ARGUMENT(FString,UserAgentApplication)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1601020"></a>

## SAndroidWebBrowserWidget::SLATE_ARGUMENT

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWidget.h, строка 40 · prototype

```
SAndroidWebBrowserWidget::SLATE_ARGUMENT(bool,EnablePaymentRequest)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1601021"></a>

## SAndroidWebBrowserWidget::~SAndroidWebBrowserWidget

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWidget.h, строка 45 · prototype

```
SAndroidWebBrowserWidget::~SAndroidWebBrowserWidget()
```

[Разбор связанной реализации](symbols-1601.md#sym-1600958)

<a id="sym-1601022"></a>

## SAndroidWebBrowserWidget::Construct

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWidget.h, строка 47 · prototype

```
void SAndroidWebBrowserWidget::Construct(const FArguments & Args)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600960)

<a id="sym-1601023"></a>

## SAndroidWebBrowserWidget::OnPaint

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWidget.h, строка 49 · prototype

```
int32 SAndroidWebBrowserWidget::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1601.md#sym-1600966)

<a id="sym-1601024"></a>

## SAndroidWebBrowserWidget::Tick

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWidget.h, строка 50 · prototype

```
void SAndroidWebBrowserWidget::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600961)

<a id="sym-1601025"></a>

## SAndroidWebBrowserWidget::ComputeDesiredSize

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWidget.h, строка 51 · prototype

```
FVector2D SAndroidWebBrowserWidget::ComputeDesiredSize(float) const
```

[Разбор связанной реализации](symbols-1601.md#sym-1600967)

<a id="sym-1601026"></a>

## SAndroidWebBrowserWidget::ExecuteJavascript

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWidget.h, строка 53 · prototype

```
void SAndroidWebBrowserWidget::ExecuteJavascript(const FString & Script)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600968)

<a id="sym-1601027"></a>

## SAndroidWebBrowserWidget::LoadURL

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWidget.h, строка 54 · prototype

```
void SAndroidWebBrowserWidget::LoadURL(const FString & NewURL)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600969)

<a id="sym-1601028"></a>

## SAndroidWebBrowserWidget::LoadString

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWidget.h, строка 55 · prototype

```
void SAndroidWebBrowserWidget::LoadString(const FString & Content,const FString & BaseUrl)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600970)

<a id="sym-1601029"></a>

## SAndroidWebBrowserWidget::StopLoad

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWidget.h, строка 57 · prototype

```
void SAndroidWebBrowserWidget::StopLoad()
```

[Разбор связанной реализации](symbols-1601.md#sym-1600971)

<a id="sym-1601030"></a>

## SAndroidWebBrowserWidget::Reload

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWidget.h, строка 58 · prototype

```
void SAndroidWebBrowserWidget::Reload()
```

[Разбор связанной реализации](symbols-1601.md#sym-1600972)

<a id="sym-1601031"></a>

## SAndroidWebBrowserWidget::Close

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWidget.h, строка 59 · prototype

```
void SAndroidWebBrowserWidget::Close()
```

[Разбор связанной реализации](symbols-1601.md#sym-1600973)

<a id="sym-1601032"></a>

## SAndroidWebBrowserWidget::ShowFloatingCloseButton

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWidget.h, строка 60 · prototype

```
void SAndroidWebBrowserWidget::ShowFloatingCloseButton(bool bShow,bool bDraggable)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600974)

<a id="sym-1601033"></a>

## SAndroidWebBrowserWidget::GoBack

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWidget.h, строка 61 · prototype

```
void SAndroidWebBrowserWidget::GoBack()
```

[Разбор связанной реализации](symbols-1601.md#sym-1600975)

<a id="sym-1601034"></a>

## SAndroidWebBrowserWidget::GoForward

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWidget.h, строка 62 · prototype

```
void SAndroidWebBrowserWidget::GoForward()
```

[Разбор связанной реализации](symbols-1601.md#sym-1600976)

<a id="sym-1601035"></a>

## SAndroidWebBrowserWidget::CanGoBack

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWidget.h, строка 63 · prototype

```
bool SAndroidWebBrowserWidget::CanGoBack()
```

[Разбор связанной реализации](symbols-1601.md#sym-1600977)

<a id="sym-1601036"></a>

## SAndroidWebBrowserWidget::CanGoForward

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWidget.h, строка 64 · prototype

```
bool SAndroidWebBrowserWidget::CanGoForward()
```

[Разбор связанной реализации](symbols-1601.md#sym-1600978)

<a id="sym-1601037"></a>

## SAndroidWebBrowserWidget::FloatingCloseButtonPressed

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWidget.h, строка 65 · prototype

```
void SAndroidWebBrowserWidget::FloatingCloseButtonPressed()
```

[Разбор связанной реализации](symbols-1602.md#sym-1601003)

<a id="sym-1601038"></a>

## SAndroidWebBrowserWidget::OnMouseButtonDown

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWidget.h, строка 67 · prototype

```
FReply SAndroidWebBrowserWidget::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600983)

<a id="sym-1601039"></a>

## SAndroidWebBrowserWidget::OnMouseButtonUp

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWidget.h, строка 68 · prototype

```
FReply SAndroidWebBrowserWidget::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600984)

<a id="sym-1601040"></a>

## SAndroidWebBrowserWidget::OnMouseMove

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWidget.h, строка 69 · prototype

```
FReply SAndroidWebBrowserWidget::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600985)

<a id="sym-1601041"></a>

## SAndroidWebBrowserWidget::SendTouchDown

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWidget.h, строка 71 · prototype

```
void SAndroidWebBrowserWidget::SendTouchDown(FVector2D Position)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600979)

<a id="sym-1601042"></a>

## SAndroidWebBrowserWidget::SendTouchUp

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWidget.h, строка 72 · prototype

```
void SAndroidWebBrowserWidget::SendTouchUp(FVector2D Position)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600980)

<a id="sym-1601043"></a>

## SAndroidWebBrowserWidget::SendTouchMove

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWidget.h, строка 73 · prototype

```
void SAndroidWebBrowserWidget::SendTouchMove(FVector2D Position)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600981)

<a id="sym-1601044"></a>

## SAndroidWebBrowserWidget::OnKeyDown

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWidget.h, строка 75 · prototype

```
FReply SAndroidWebBrowserWidget::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600986)

<a id="sym-1601045"></a>

## SAndroidWebBrowserWidget::OnKeyUp

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWidget.h, строка 76 · prototype

```
FReply SAndroidWebBrowserWidget::OnKeyUp(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600987)

<a id="sym-1601046"></a>

## SAndroidWebBrowserWidget::OnKeyChar

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWidget.h, строка 77 · prototype

```
FReply SAndroidWebBrowserWidget::OnKeyChar(const FGeometry & MyGeometry,const FCharacterEvent & InCharacterEvent)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600988)

<a id="sym-1601047"></a>

## SAndroidWebBrowserWidget::HandleShouldInterceptRequest

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWidget.h, строка 81 · prototype

```
jbyteArray SAndroidWebBrowserWidget::HandleShouldInterceptRequest(jstring JUrl)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600990)

<a id="sym-1601048"></a>

## SAndroidWebBrowserWidget::HandleShouldOverrideUrlLoading

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWidget.h, строка 83 · prototype

```
bool SAndroidWebBrowserWidget::HandleShouldOverrideUrlLoading(jstring JUrl)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600993)

<a id="sym-1601049"></a>

## SAndroidWebBrowserWidget::HandleJsDialog

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWidget.h, строка 84 · function

```
bool SAndroidWebBrowserWidget::HandleJsDialog(EWebBrowserDialogType Type,jstring JUrl,jstring MessageText,jobject ResultCallback)
```

AST · строки 84–88

```
86 Объявляет — TSharedPtr<IWebBrowserDialog> Dialog(new FWebBrowserDialog(Type, MessageText, ResultCallback));
87 Возвращает HandleJsDialog(Dialog)
```

<a id="sym-1601050"></a>

## SAndroidWebBrowserWidget::HandleJsPrompt

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWidget.h, строка 90 · function

```
bool SAndroidWebBrowserWidget::HandleJsPrompt(jstring JUrl,jstring MessageText,jstring DefaultPrompt,jobject ResultCallback)
```

AST · строки 90–94

```
92 Объявляет — TSharedPtr<IWebBrowserDialog> Dialog(new FWebBrowserDialog(MessageText, DefaultPrompt, ResultCallback));
93 Возвращает HandleJsDialog(Dialog)
```

<a id="sym-1601051"></a>

## SAndroidWebBrowserWidget::HandleReceivedTitle

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWidget.h, строка 96 · prototype

```
void SAndroidWebBrowserWidget::HandleReceivedTitle(jstring JTitle)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600997)

<a id="sym-1601052"></a>

## SAndroidWebBrowserWidget::HandlePageLoad

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWidget.h, строка 97 · prototype

```
void SAndroidWebBrowserWidget::HandlePageLoad(jstring JUrl,bool bIsLoading,int InHistorySize,int InHistoryPosition)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600999)

<a id="sym-1601053"></a>

## SAndroidWebBrowserWidget::HandleReceivedError

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWidget.h, строка 98 · prototype

```
void SAndroidWebBrowserWidget::HandleReceivedError(jint ErrorCode,jstring JMessage,jstring JUrl)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601001)

<a id="sym-1601054"></a>

## SAndroidWebBrowserWidget::GetWidgetPtr

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWidget.h, строка 102 · prototype

```
TSharedPtr<SAndroidWebBrowserWidget> SAndroidWebBrowserWidget::GetWidgetPtr(JNIEnv * JEnv,jobject Jobj)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600957)

Комментарий исходника

```
Helper to get the native widget pointer from a Java callback.
Jobj can either be a WebViewControl, a WebViewControl.ViewClient or WebViewControl.ChromeClient instance
```

<a id="sym-1601055"></a>

## SAndroidWebBrowserWidget::SetWebBrowserVisibility

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWidget.h, строка 105 · prototype

```
void SAndroidWebBrowserWidget::SetWebBrowserVisibility(bool InIsVisible)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600989)

Комментарий исходника

```
set the native control's visibility
```

<a id="sym-1601056"></a>

## SAndroidWebBrowserWidget::HandleJsDialog

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWidget.h, строка 110 · prototype

```
bool SAndroidWebBrowserWidget::HandleJsDialog(TSharedPtr<IWebBrowserDialog> & Dialog)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600995)

<a id="sym-1601057"></a>

## SAndroidWebBrowserWidget::ConvertMouseEventToLocal

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWidget.h, строка 116 · prototype

```
FVector2D SAndroidWebBrowserWidget::ConvertMouseEventToLocal(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1601.md#sym-1600982)

<a id="sym-1601058"></a>

## FAndroidWebBrowserWindow::FAndroidWebBrowserWindow

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.cpp, строка 26 · function

```
FAndroidWebBrowserWindow::FAndroidWebBrowserWindow(FString InUrl,TOptional<FString> InContentsToLoad,bool InShowErrorMessage,bool InThumbMouseButtonNavigation,bool InUseTransparency,bool bInJSBindingToLoweringEnabled,const FString & InUserAgentApplication,bool bMobileJSReturnInDict,bool bInEnablePaymentRequest)
```

AST · строки 26–59

```
27 Инициализирует — : CurrentUrl(MoveTemp(InUrl)) , ContentsToLoad(MoveTemp(InContentsToLoad)) , UserAgentApplication(InUserAgentApplication) , bUseTransparency(InUseTransparency) , bEnablePaymentRequest(bInEnablePaymentRequest) , DocumentState(EWebBrowserDocumentState::NoDocument) , ErrorCode(0) , AndroidWindowSize(FIntPoint(1024, 768)) , bIsDisabled(false) , bIsVisible(true) , bTickedLastFrame(true)
39 Объявляет — bool bInjectJSOnPageStarted = false;
40 Вызывает GConfig->GetBool(TEXT("Browser"), TEXT("bInjectJSOnPageStarted"), bInjectJSOnPageStarted, GEngineIni)
41 Записывает в Scripting значение MakeShared<FMobileJSScripting>(bInJSBindingToLoweringEnabled, bInjectJSOnPageStarted, bMobileJSReturnInDict)
43 Объявляет — FString WebViewTextureSize;
44 Если (GConfig->GetString(TEXT("/Script/AndroidRuntimeSettings.AndroidRuntimeSettings"), TEXT("WebViewTextureSize"), WebViewTextureSize, GEngineIni))
46   Объявляет — TArray<FString> ResolutionVector;
47   Объявляет — int ParseCount = WebViewTextureSize.ParseIntoArray(ResolutionVector, TEXT(","), false);
48   Вызывает ensureMsgf(ParseCount == 2, TEXT("WebViewTextureSize variable not properly formatted."))
50   Если (ParseCount == 2)
52     Объявляет — int32 Width = FCString::Atof(*ResolutionVector[0]);
53     Объявляет — int32 Height = FCString::Atof(*ResolutionVector[1]);
55     Записывает в AndroidWindowSize.X значение FMath::Max(1, Width)
56     Записывает в AndroidWindowSize.Y значение FMath::Max(1, Height)
```

<a id="sym-1601059"></a>

## FAndroidWebBrowserWindow::~FAndroidWebBrowserWindow

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.cpp, строка 61 · function

```
FAndroidWebBrowserWindow::~FAndroidWebBrowserWindow()
```

Передаёт управление CloseBrowser с аргументами true, false. Сам вызов записан как отдельная инструкция.

AST · строки 61–64

```
63 Вызывает CloseBrowser(true, false)
```

<a id="sym-1601060"></a>

## FAndroidWebBrowserWindow::LoadURL

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.cpp, строка 66 · function

```
void FAndroidWebBrowserWindow::LoadURL(FString NewURL)
```

Передаёт управление BrowserWidget->LoadURL с аргументами NewURL. Сам вызов записан как отдельная инструкция.

AST · строки 66–69

```
68 Вызывает BrowserWidget->LoadURL(NewURL)
```

<a id="sym-1601061"></a>

## FAndroidWebBrowserWindow::LoadString

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.cpp, строка 71 · function

```
void FAndroidWebBrowserWindow::LoadString(FString Contents,FString DummyURL)
```

Передаёт управление BrowserWidget->LoadString с аргументами Contents, DummyURL. Сам вызов записан как отдельная инструкция.

AST · строки 71–74

```
73 Вызывает BrowserWidget->LoadString(Contents, DummyURL)
```

<a id="sym-1601062"></a>

## FAndroidWebBrowserWindow::CreateWidget

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.cpp, строка 76 · function

```
TSharedRef<SWidget> FAndroidWebBrowserWindow::CreateWidget()
```

AST · строки 76–91

```
78 Объявляет — TSharedRef<SAndroidWebBrowserWidget> BrowserWidgetRef = SNew(SAndroidWebBrowserWidget) .UseTransparency(bUseTransparency) .InitialURL(CurrentUrl) .UserAgentApplication(UserAgentApplication) .WebBrowserWindow(SharedThis(this)) .EnablePaymentRequest(bEnablePaymentRequest);
86 Записывает в BrowserWidget значение BrowserWidgetRef
88 Вызывает Scripting->SetWindow(SharedThis(this))
90 Возвращает BrowserWidgetRef
```

<a id="sym-1601063"></a>

## FAndroidWebBrowserWindow::SetViewportSize

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.cpp, строка 93 · function

```
void FAndroidWebBrowserWindow::SetViewportSize(FIntPoint WindowSize,FIntPoint WindowPos)
```

Выполняет присваивание AndroidWindowSize из WindowSize. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 93–96

```
95 Записывает в AndroidWindowSize значение WindowSize
```

<a id="sym-1601064"></a>

## FAndroidWebBrowserWindow::GetViewportSize

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.cpp, строка 98 · function

```
FIntPoint FAndroidWebBrowserWindow::GetViewportSize() const
```

AST · строки 98–101

```
100 Возвращает AndroidWindowSize
```

<a id="sym-1601065"></a>

## FAndroidWebBrowserWindow::GetTexture

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.cpp, строка 103 · function

```
FSlateShaderResource * FAndroidWebBrowserWindow::GetTexture(bool bIsPopup)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 103–106

```
105 Возвращает nullptr
```

<a id="sym-1601066"></a>

## FAndroidWebBrowserWindow::IsValid

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.cpp, строка 108 · function

```
bool FAndroidWebBrowserWindow::IsValid() const
```

Возвращает результат BrowserWidget.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–111

```
110 Возвращает BrowserWidget.IsValid()
```

<a id="sym-1601067"></a>

## FAndroidWebBrowserWindow::IsInitialized

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.cpp, строка 113 · function

```
bool FAndroidWebBrowserWindow::IsInitialized() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 113–116

```
115 Возвращает true
```

<a id="sym-1601068"></a>

## FAndroidWebBrowserWindow::IsClosing

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.cpp, строка 118 · function

```
bool FAndroidWebBrowserWindow::IsClosing() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 118–121

```
120 Возвращает false
```

<a id="sym-1601069"></a>

## FAndroidWebBrowserWindow::GetDocumentLoadingState

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.cpp, строка 123 · function

```
EWebBrowserDocumentState FAndroidWebBrowserWindow::GetDocumentLoadingState() const
```

AST · строки 123–126

```
125 Возвращает DocumentState
```

<a id="sym-1601070"></a>

## FAndroidWebBrowserWindow::GetTitle

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.cpp, строка 128 · function

```
FString FAndroidWebBrowserWindow::GetTitle() const
```

AST · строки 128–131

```
130 Возвращает Title
```

<a id="sym-1601071"></a>

## FAndroidWebBrowserWindow::GetUrl

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.cpp, строка 133 · function

```
FString FAndroidWebBrowserWindow::GetUrl() const
```

AST · строки 133–136

```
135 Возвращает CurrentUrl
```

<a id="sym-1601072"></a>

## FAndroidWebBrowserWindow::OnKeyDown

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.cpp, строка 138 · function

```
bool FAndroidWebBrowserWindow::OnKeyDown(const FKeyEvent & InKeyEvent)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 138–142

```
141 Возвращает false
```

<a id="sym-1601073"></a>

## FAndroidWebBrowserWindow::OnKeyUp

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.cpp, строка 144 · function

```
bool FAndroidWebBrowserWindow::OnKeyUp(const FKeyEvent & InKeyEvent)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 144–148

```
147 Возвращает false
```

<a id="sym-1601074"></a>

## FAndroidWebBrowserWindow::OnKeyChar

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.cpp, строка 150 · function

```
bool FAndroidWebBrowserWindow::OnKeyChar(const FCharacterEvent & InCharacterEvent)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 150–154

```
153 Возвращает false
```

<a id="sym-1601075"></a>

## FAndroidWebBrowserWindow::ConvertMouseEventToLocal

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.cpp, строка 156 · function

```
FVector2D FAndroidWebBrowserWindow::ConvertMouseEventToLocal(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent,bool bIsPopup)
```

AST · строки 156–164

```
158 Объявляет — FGeometry MouseGeometry = MyGeometry;
160 Объявляет — float DPIScale = MouseGeometry.Scale;
161 Объявляет — FVector2D LocalPos = MouseGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition()) * DPIScale;
163 Возвращает LocalPos
```

<a id="sym-1601076"></a>

## FAndroidWebBrowserWindow::OnMouseButtonDown

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.cpp, строка 166 · function

```
FReply FAndroidWebBrowserWindow::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent,bool bIsPopup)
```

AST · строки 166–180

```
168 Объявляет — FReply Reply = FReply::Unhandled();
179 Возвращает Reply
```

<a id="sym-1601077"></a>

## FAndroidWebBrowserWindow::OnMouseButtonUp

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.cpp, строка 182 · function

```
FReply FAndroidWebBrowserWindow::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent,bool bIsPopup)
```

AST · строки 182–196

```
184 Объявляет — FReply Reply = FReply::Unhandled();
195 Возвращает Reply
```

<a id="sym-1601078"></a>

## FAndroidWebBrowserWindow::OnMouseButtonDoubleClick

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.cpp, строка 198 · function

```
FReply FAndroidWebBrowserWindow::OnMouseButtonDoubleClick(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent,bool bIsPopup)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 198–201

```
200 Возвращает FReply::Unhandled()
```

<a id="sym-1601079"></a>

## FAndroidWebBrowserWindow::OnMouseMove

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.cpp, строка 203 · function

```
FReply FAndroidWebBrowserWindow::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent,bool bIsPopup)
```

AST · строки 203–217

```
205 Объявляет — FReply Reply = FReply::Unhandled();
216 Возвращает Reply
```

<a id="sym-1601080"></a>

## FAndroidWebBrowserWindow::OnMouseLeave

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.cpp, строка 219 · function

```
void FAndroidWebBrowserWindow::OnMouseLeave(const FPointerEvent & MouseEvent)
```

AST · строки 219–221

```
220 Пустое тело функции.
```

<a id="sym-1601081"></a>

## FAndroidWebBrowserWindow::SetSupportsMouseWheel

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.cpp, строка 223 · function

```
void FAndroidWebBrowserWindow::SetSupportsMouseWheel(bool bValue)
```

AST · строки 223–225

```
224 Пустое тело функции.
```

<a id="sym-1601082"></a>

## FAndroidWebBrowserWindow::GetSupportsMouseWheel

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.cpp, строка 227 · function

```
bool FAndroidWebBrowserWindow::GetSupportsMouseWheel() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 227–230

```
229 Возвращает false
```

<a id="sym-1601083"></a>

## FAndroidWebBrowserWindow::OnMouseWheel

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.cpp, строка 232 · function

```
FReply FAndroidWebBrowserWindow::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent,bool bIsPopup)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 232–235

```
234 Возвращает FReply::Unhandled()
```

<a id="sym-1601084"></a>

## FAndroidWebBrowserWindow::OnTouchGesture

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.cpp, строка 237 · function

```
FReply FAndroidWebBrowserWindow::OnTouchGesture(const FGeometry & MyGeometry,const FPointerEvent & GestureEvent,bool bIsPopup)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 237–240

```
239 Возвращает FReply::Unhandled()
```

<a id="sym-1601085"></a>

## FAndroidWebBrowserWindow::OnFocus

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.cpp, строка 242 · function

```
void FAndroidWebBrowserWindow::OnFocus(bool SetFocus,bool bIsPopup)
```

AST · строки 242–244

```
243 Пустое тело функции.
```

<a id="sym-1601086"></a>

## FAndroidWebBrowserWindow::OnCaptureLost

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.cpp, строка 246 · function

```
void FAndroidWebBrowserWindow::OnCaptureLost()
```

AST · строки 246–248

```
247 Пустое тело функции.
```

<a id="sym-1601087"></a>

## FAndroidWebBrowserWindow::CanGoBack

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.cpp, строка 250 · function

```
bool FAndroidWebBrowserWindow::CanGoBack() const
```

Возвращает результат BrowserWidget->CanGoBack без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 250–253

```
252 Возвращает BrowserWidget->CanGoBack()
```

<a id="sym-1601088"></a>

## FAndroidWebBrowserWindow::GoBack

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.cpp, строка 255 · function

```
void FAndroidWebBrowserWindow::GoBack()
```

Передаёт управление BrowserWidget->GoBack без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 255–258

```
257 Вызывает BrowserWidget->GoBack()
```

<a id="sym-1601089"></a>

## FAndroidWebBrowserWindow::CanGoForward

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.cpp, строка 260 · function

```
bool FAndroidWebBrowserWindow::CanGoForward() const
```

Возвращает результат BrowserWidget->CanGoForward без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 260–263

```
262 Возвращает BrowserWidget->CanGoForward()
```

<a id="sym-1601090"></a>

## FAndroidWebBrowserWindow::GoForward

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.cpp, строка 265 · function

```
void FAndroidWebBrowserWindow::GoForward()
```

Передаёт управление BrowserWidget->GoForward без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 265–268

```
267 Вызывает BrowserWidget->GoForward()
```

<a id="sym-1601091"></a>

## FAndroidWebBrowserWindow::IsLoading

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.cpp, строка 270 · function

```
bool FAndroidWebBrowserWindow::IsLoading() const
```

Результат определяет оператор != для левого операнда DocumentState и правого операнда EWebBrowserDocumentState::Loading.

AST · строки 270–273

```
272 Возвращает DocumentState != EWebBrowserDocumentState::Loading
```

<a id="sym-1601092"></a>

## FAndroidWebBrowserWindow::Reload

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.cpp, строка 275 · function

```
void FAndroidWebBrowserWindow::Reload()
```

Передаёт управление BrowserWidget->Reload без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 275–278

```
277 Вызывает BrowserWidget->Reload()
```

<a id="sym-1601093"></a>

## FAndroidWebBrowserWindow::StopLoad

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.cpp, строка 280 · function

```
void FAndroidWebBrowserWindow::StopLoad()
```

Передаёт управление BrowserWidget->StopLoad без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 280–283

```
282 Вызывает BrowserWidget->StopLoad()
```

<a id="sym-1601094"></a>

## FAndroidWebBrowserWindow::GetSource

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.cpp, строка 285 · function

```
void FAndroidWebBrowserWindow::GetSource(TFunction<void (const FString &)> Callback) const
```

AST · строки 285–292

```
288 Вызывает GetPageSourceCallback.Emplace(Callback)
291 Вызывает const_cast<FAndroidWebBrowserWindow*>(this)->ExecuteJavascript(JSMessageGetSourceScript)
```

<a id="sym-1601095"></a>

## FAndroidWebBrowserWindow::GetLoadError

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.cpp, строка 294 · function

```
int FAndroidWebBrowserWindow::GetLoadError()
```

AST · строки 294–297

```
296 Возвращает ErrorCode
```

<a id="sym-1601096"></a>

## FAndroidWebBrowserWindow::NotifyDocumentError

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.cpp, строка 299 · function

```
void FAndroidWebBrowserWindow::NotifyDocumentError(const FString & InCurrentUrl,int InErrorCode)
```

AST · строки 299–310

```
301 Если (!CurrentUrl.Equals(InCurrentUrl, ESearchCase::CaseSensitive))
303   Записывает в CurrentUrl значение InCurrentUrl
304   Вызывает UrlChangedEvent.Broadcast(CurrentUrl)
307 Записывает в ErrorCode значение InErrorCode
308 Записывает в DocumentState значение EWebBrowserDocumentState::Error
309 Вызывает DocumentStateChangedEvent.Broadcast(DocumentState)
```

<a id="sym-1601097"></a>

## FAndroidWebBrowserWindow::NotifyDocumentLoadingStateChange

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.cpp, строка 312 · function

```
void FAndroidWebBrowserWindow::NotifyDocumentLoadingStateChange(const FString & InCurrentUrl,bool IsLoading)
```

AST · строки 312–344

```
317 Объявляет — bool bIsNotError = DocumentState != EWebBrowserDocumentState::Error;
318 Если (IsLoading || bIsNotError)
320   Если (!CurrentUrl.Equals(InCurrentUrl, ESearchCase::CaseSensitive))
322     Записывает в CurrentUrl значение InCurrentUrl
323     Вызывает UrlChangedEvent.Broadcast(CurrentUrl)
326   Если (bIsNotError && !InCurrentUrl.StartsWith("javascript:"))
328     Если (IsLoading)
330       Вызывает Scripting->PageStarted(SharedThis(this))
332     Иначе
334       Вызывает Scripting->PageLoaded(SharedThis(this))
337   Записывает в ErrorCode значение 0
338   Записывает в DocumentState значение IsLoading ? EWebBrowserDocumentState::Loading : EWebBrowserDocumentState::Completed
341   Вызывает DocumentStateChangedEvent.Broadcast(DocumentState)
```

<a id="sym-1601098"></a>

## FAndroidWebBrowserWindow::SetIsDisabled

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.cpp, строка 346 · function

```
void FAndroidWebBrowserWindow::SetIsDisabled(bool bValue)
```

Выполняет присваивание bIsDisabled из bValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 346–349

```
348 Записывает в bIsDisabled значение bValue
```

<a id="sym-1601099"></a>

## FAndroidWebBrowserWindow::GetParentWindow

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.cpp, строка 351 · function

```
TSharedPtr<SWindow> FAndroidWebBrowserWindow::GetParentWindow() const
```

AST · строки 351–354

```
353 Возвращает ParentWindow
```

<a id="sym-1601100"></a>

## FAndroidWebBrowserWindow::SetParentWindow

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.cpp, строка 356 · function

```
void FAndroidWebBrowserWindow::SetParentWindow(TSharedPtr<SWindow> Window)
```

Выполняет присваивание ParentWindow из Window. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 356–359

```
358 Записывает в ParentWindow значение Window
```

<a id="sym-1601101"></a>

## FAndroidWebBrowserWindow::ShowFloatingCloseButton

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.cpp, строка 361 · function

```
void FAndroidWebBrowserWindow::ShowFloatingCloseButton(bool bShow,bool bDraggable)
```

Передаёт управление BrowserWidget->ShowFloatingCloseButton с аргументами bShow, bDraggable. Сам вызов записан как отдельная инструкция.

AST · строки 361–364

```
363 Вызывает BrowserWidget->ShowFloatingCloseButton(bShow, bDraggable)
```

<a id="sym-1601102"></a>

## FAndroidWebBrowserWindow::ExecuteJavascript

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.cpp, строка 366 · function

```
void FAndroidWebBrowserWindow::ExecuteJavascript(const FString & Script)
```

Передаёт управление BrowserWidget->ExecuteJavascript с аргументами Script. Сам вызов записан как отдельная инструкция.

AST · строки 366–369

```
368 Вызывает BrowserWidget->ExecuteJavascript(Script)
```

<a id="sym-1601103"></a>

## FAndroidWebBrowserWindow::CloseBrowser

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.cpp, строка 371 · function

```
void FAndroidWebBrowserWindow::CloseBrowser(bool bForce,bool bBlockTillClosed)
```

Передаёт управление BrowserWidget->Close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 371–374

```
373 Вызывает BrowserWidget->Close()
```

<a id="sym-1601104"></a>

## FAndroidWebBrowserWindow::OnJsMessageReceived

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.cpp, строка 376 · function

```
bool FAndroidWebBrowserWindow::OnJsMessageReceived(const FString & Command,const TArray<FString> & Params,const FString & Origin)
```

AST · строки 376–385

```
378 Если ( Command.Equals(JSGetSourceCommand, ESearchCase::CaseSensitive) && GetPageSourceCallback.IsSet() && Params.Num() == 1)
380   Вызывает GetPageSourceCallback.GetValue()(Params[0])
381   Вызывает GetPageSourceCallback.Reset()
382   Возвращает true
384 Возвращает Scripting->OnJsMessageReceived(Command, Params, Origin)
```

<a id="sym-1601105"></a>

## FAndroidWebBrowserWindow::BindUObject

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.cpp, строка 387 · function

```
void FAndroidWebBrowserWindow::BindUObject(const FString & Name,UObject * Object,bool bIsPermanent)
```

AST · строки 387–390

```
389 Вызывает Scripting->BindUObject(SharedThis(this), Name, Object, bIsPermanent)
```

<a id="sym-1601106"></a>

## FAndroidWebBrowserWindow::UnbindUObject

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.cpp, строка 392 · function

```
void FAndroidWebBrowserWindow::UnbindUObject(const FString & Name,UObject * Object,bool bIsPermanent)
```

AST · строки 392–395

```
394 Вызывает Scripting->UnbindUObject(SharedThis(this), Name, Object, bIsPermanent)
```

<a id="sym-1601107"></a>

## FAndroidWebBrowserWindow::CheckTickActivity

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.cpp, строка 397 · function

```
void FAndroidWebBrowserWindow::CheckTickActivity()
```

AST · строки 397–406

```
399 Если (bIsVisible != bTickedLastFrame)
401   Записывает в bIsVisible значение bTickedLastFrame
402   Вызывает BrowserWidget->SetWebBrowserVisibility(bIsVisible)
405 Записывает в bTickedLastFrame значение false
```

<a id="sym-1601108"></a>

## FAndroidWebBrowserWindow::SetTickLastFrame

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.cpp, строка 408 · function

```
void FAndroidWebBrowserWindow::SetTickLastFrame()
```

AST · строки 408–411

```
410 Записывает в bTickedLastFrame значение !bIsDisabled
```

<a id="sym-1601109"></a>

## FAndroidWebBrowserWindow::IsVisible

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.cpp, строка 413 · function

```
bool FAndroidWebBrowserWindow::IsVisible()
```

AST · строки 413–416

```
415 Возвращает bIsVisible
```

<a id="sym-1601110"></a>

## FAndroidWebBrowserWindow::FloatingCloseButtonPressed

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.cpp, строка 418 · function

```
void FAndroidWebBrowserWindow::FloatingCloseButtonPressed()
```

AST · строки 418–424

```
420 Если (OnFloatingCloseButtonPressed().IsBound())
422   Вызывает OnFloatingCloseButtonPressed().Execute()
```

<a id="sym-1601111"></a>

## FAndroidWebBrowserWindow::OnDragEnter

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.cpp, строка 426 · function

```
void FAndroidWebBrowserWindow::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 426–429

```
427 Пустое тело функции.
```

<a id="sym-1601112"></a>

## FAndroidWebBrowserWindow::OnDragOver

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.cpp, строка 431 · function

```
FReply FAndroidWebBrowserWindow::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 431–435

```
434 Возвращает FReply::Unhandled()
```

<a id="sym-1601113"></a>

## FAndroidWebBrowserWindow::OnDragLeave

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.cpp, строка 437 · function

```
void FAndroidWebBrowserWindow::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

AST · строки 437–440

```
438 Пустое тело функции.
```

<a id="sym-1601114"></a>

## FAndroidWebBrowserWindow::OnDrop

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.cpp, строка 442 · function

```
FReply FAndroidWebBrowserWindow::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 442–446

```
445 Возвращает FReply::Unhandled()
```

<a id="sym-1601115"></a>

## FAndroidWebBrowserWindow::FAndroidWebBrowserWindow

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.h, строка 42 · prototype

```
FAndroidWebBrowserWindow::FAndroidWebBrowserWindow(FString Url,TOptional<FString> ContentsToLoad,bool bShowErrorMessage,bool bThumbMouseButtonNavigation,bool bUseTransparency,bool bJSBindingToLoweringEnabled,const FString & InUserAgentApplication,bool bMobileJSReturnInDict,bool bInEnablePaymentRequest)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601058)

Комментарий исходника

```
Creates and initializes a new instance.

@param Url The Initial URL that will be loaded.
@param ContentsToLoad Optional string to load as a web page.
@param bShowErrorMessage Whether to show an error message in case of loading errors.
@param bThumbMouseButtonNavigation Whether to allow forward and back navigation via the mouse thumb buttons.
@param bUseTransparency Whether to enable transparency.
@param bJSBindingToLoweringEnabled Whether we ToLower all JavaScript member names.
@param bMobileJSReturnInDict Whether to pass a UObject wrapper function's return value in a dictionary with the property's name or not.
@param bInEnablePaymentRequest Whether to enable the W3C PaymentRequest API on this window
```

<a id="sym-1601116"></a>

## FAndroidWebBrowserWindow::CreateWidget

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.h, строка 47 · prototype

```
TSharedRef<SWidget> FAndroidWebBrowserWindow::CreateWidget()
```

[Разбор связанной реализации](symbols-1602.md#sym-1601062)

Комментарий исходника

```
Create the SWidget for this WebBrowserWindow
```

<a id="sym-1601117"></a>

## FAndroidWebBrowserWindow::~FAndroidWebBrowserWindow

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.h, строка 51 · prototype

```
FAndroidWebBrowserWindow::~FAndroidWebBrowserWindow()
```

[Разбор связанной реализации](symbols-1602.md#sym-1601059)

Комментарий исходника

```
Virtual Destructor.
```

<a id="sym-1601118"></a>

## FAndroidWebBrowserWindow::LoadURL

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.h, строка 57 · prototype

```
void FAndroidWebBrowserWindow::LoadURL(FString NewURL)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601060)

<a id="sym-1601119"></a>

## FAndroidWebBrowserWindow::LoadString

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.h, строка 58 · prototype

```
void FAndroidWebBrowserWindow::LoadString(FString Contents,FString DummyURL)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601061)

<a id="sym-1601120"></a>

## FAndroidWebBrowserWindow::SetViewportSize

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.h, строка 59 · prototype

```
void FAndroidWebBrowserWindow::SetViewportSize(FIntPoint WindowSize,FIntPoint WindowPos)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601063)

<a id="sym-1601121"></a>

## FAndroidWebBrowserWindow::GetViewportSize

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.h, строка 60 · prototype

```
FIntPoint FAndroidWebBrowserWindow::GetViewportSize() const
```

[Разбор связанной реализации](symbols-1602.md#sym-1601064)

<a id="sym-1601122"></a>

## FAndroidWebBrowserWindow::GetTexture

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.h, строка 61 · prototype

```
FSlateShaderResource * FAndroidWebBrowserWindow::GetTexture(bool bIsPopup=false)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601065)

<a id="sym-1601123"></a>

## FAndroidWebBrowserWindow::IsValid

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.h, строка 62 · prototype

```
bool FAndroidWebBrowserWindow::IsValid() const
```

[Разбор связанной реализации](symbols-1602.md#sym-1601066)

<a id="sym-1601124"></a>

## FAndroidWebBrowserWindow::IsInitialized

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.h, строка 63 · prototype

```
bool FAndroidWebBrowserWindow::IsInitialized() const
```

[Разбор связанной реализации](symbols-1602.md#sym-1601067)

<a id="sym-1601125"></a>

## FAndroidWebBrowserWindow::IsClosing

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.h, строка 64 · prototype

```
bool FAndroidWebBrowserWindow::IsClosing() const
```

[Разбор связанной реализации](symbols-1602.md#sym-1601068)

<a id="sym-1601126"></a>

## FAndroidWebBrowserWindow::GetDocumentLoadingState

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.h, строка 65 · prototype

```
EWebBrowserDocumentState FAndroidWebBrowserWindow::GetDocumentLoadingState() const
```

[Разбор связанной реализации](symbols-1602.md#sym-1601069)

<a id="sym-1601127"></a>

## FAndroidWebBrowserWindow::GetTitle

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.h, строка 66 · prototype

```
FString FAndroidWebBrowserWindow::GetTitle() const
```

[Разбор связанной реализации](symbols-1602.md#sym-1601070)

<a id="sym-1601128"></a>

## FAndroidWebBrowserWindow::GetUrl

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.h, строка 67 · prototype

```
FString FAndroidWebBrowserWindow::GetUrl() const
```

[Разбор связанной реализации](symbols-1602.md#sym-1601071)

<a id="sym-1601129"></a>

## FAndroidWebBrowserWindow::GetSource

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.h, строка 68 · prototype

```
void FAndroidWebBrowserWindow::GetSource(TFunction<void (const FString &)> Callback) const
```

[Разбор связанной реализации](symbols-1602.md#sym-1601094)

<a id="sym-1601130"></a>

## FAndroidWebBrowserWindow::OnKeyDown

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.h, строка 69 · prototype

```
bool FAndroidWebBrowserWindow::OnKeyDown(const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601072)

<a id="sym-1601131"></a>

## FAndroidWebBrowserWindow::OnKeyUp

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.h, строка 70 · prototype

```
bool FAndroidWebBrowserWindow::OnKeyUp(const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601073)

<a id="sym-1601132"></a>

## FAndroidWebBrowserWindow::OnKeyChar

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.h, строка 71 · prototype

```
bool FAndroidWebBrowserWindow::OnKeyChar(const FCharacterEvent & InCharacterEvent)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601074)

<a id="sym-1601133"></a>

## FAndroidWebBrowserWindow::OnMouseButtonDown

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.h, строка 72 · prototype

```
FReply FAndroidWebBrowserWindow::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent,bool bIsPopup)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601076)

<a id="sym-1601134"></a>

## FAndroidWebBrowserWindow::OnMouseButtonUp

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.h, строка 73 · prototype

```
FReply FAndroidWebBrowserWindow::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent,bool bIsPopup)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601077)

<a id="sym-1601135"></a>

## FAndroidWebBrowserWindow::OnMouseButtonDoubleClick

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.h, строка 74 · prototype

```
FReply FAndroidWebBrowserWindow::OnMouseButtonDoubleClick(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent,bool bIsPopup)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601078)

<a id="sym-1601136"></a>

## FAndroidWebBrowserWindow::OnMouseMove

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.h, строка 75 · prototype

```
FReply FAndroidWebBrowserWindow::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent,bool bIsPopup)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601079)

<a id="sym-1601137"></a>

## FAndroidWebBrowserWindow::OnMouseLeave

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.h, строка 76 · prototype

```
void FAndroidWebBrowserWindow::OnMouseLeave(const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601080)

<a id="sym-1601138"></a>

## FAndroidWebBrowserWindow::SetSupportsMouseWheel

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.h, строка 77 · prototype

```
void FAndroidWebBrowserWindow::SetSupportsMouseWheel(bool bValue)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601081)

<a id="sym-1601139"></a>

## FAndroidWebBrowserWindow::GetSupportsMouseWheel

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.h, строка 78 · prototype

```
bool FAndroidWebBrowserWindow::GetSupportsMouseWheel() const
```

[Разбор связанной реализации](symbols-1602.md#sym-1601082)

<a id="sym-1601140"></a>

## FAndroidWebBrowserWindow::OnMouseWheel

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.h, строка 79 · prototype

```
FReply FAndroidWebBrowserWindow::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent,bool bIsPopup)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601083)

<a id="sym-1601141"></a>

## FAndroidWebBrowserWindow::OnTouchGesture

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.h, строка 80 · prototype

```
FReply FAndroidWebBrowserWindow::OnTouchGesture(const FGeometry & MyGeometry,const FPointerEvent & GestureEvent,bool bIsPopup)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601084)

<a id="sym-1601142"></a>

## FAndroidWebBrowserWindow::OnFocus

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.h, строка 81 · prototype

```
void FAndroidWebBrowserWindow::OnFocus(bool SetFocus,bool bIsPopup)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601085)

<a id="sym-1601143"></a>

## FAndroidWebBrowserWindow::OnCaptureLost

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.h, строка 82 · prototype

```
void FAndroidWebBrowserWindow::OnCaptureLost()
```

[Разбор связанной реализации](symbols-1602.md#sym-1601086)

<a id="sym-1601144"></a>

## FAndroidWebBrowserWindow::OnDragEnter

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.h, строка 83 · prototype

```
void FAndroidWebBrowserWindow::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601111)

<a id="sym-1601145"></a>

## FAndroidWebBrowserWindow::OnDragOver

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.h, строка 84 · prototype

```
FReply FAndroidWebBrowserWindow::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601112)

<a id="sym-1601146"></a>

## FAndroidWebBrowserWindow::OnDragLeave

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.h, строка 85 · prototype

```
void FAndroidWebBrowserWindow::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601113)

<a id="sym-1601147"></a>

## FAndroidWebBrowserWindow::OnDrop

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.h, строка 86 · prototype

```
FReply FAndroidWebBrowserWindow::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601114)

<a id="sym-1601148"></a>

## FAndroidWebBrowserWindow::CanGoBack

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.h, строка 87 · prototype

```
bool FAndroidWebBrowserWindow::CanGoBack() const
```

[Разбор связанной реализации](symbols-1602.md#sym-1601087)

<a id="sym-1601149"></a>

## FAndroidWebBrowserWindow::GoBack

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.h, строка 88 · prototype

```
void FAndroidWebBrowserWindow::GoBack()
```

[Разбор связанной реализации](symbols-1602.md#sym-1601088)

<a id="sym-1601150"></a>

## FAndroidWebBrowserWindow::CanGoForward

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.h, строка 89 · prototype

```
bool FAndroidWebBrowserWindow::CanGoForward() const
```

[Разбор связанной реализации](symbols-1602.md#sym-1601089)

<a id="sym-1601151"></a>

## FAndroidWebBrowserWindow::GoForward

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.h, строка 90 · prototype

```
void FAndroidWebBrowserWindow::GoForward()
```

[Разбор связанной реализации](symbols-1602.md#sym-1601090)

<a id="sym-1601152"></a>

## FAndroidWebBrowserWindow::IsLoading

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.h, строка 91 · prototype

```
bool FAndroidWebBrowserWindow::IsLoading() const
```

[Разбор связанной реализации](symbols-1602.md#sym-1601091)

<a id="sym-1601153"></a>

## FAndroidWebBrowserWindow::Reload

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.h, строка 92 · prototype

```
void FAndroidWebBrowserWindow::Reload()
```

[Разбор связанной реализации](symbols-1602.md#sym-1601092)

<a id="sym-1601154"></a>

## FAndroidWebBrowserWindow::StopLoad

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.h, строка 93 · prototype

```
void FAndroidWebBrowserWindow::StopLoad()
```

[Разбор связанной реализации](symbols-1602.md#sym-1601093)

<a id="sym-1601155"></a>

## FAndroidWebBrowserWindow::ExecuteJavascript

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.h, строка 94 · prototype

```
void FAndroidWebBrowserWindow::ExecuteJavascript(const FString & Script)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601102)

<a id="sym-1601156"></a>

## FAndroidWebBrowserWindow::CloseBrowser

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.h, строка 95 · prototype

```
void FAndroidWebBrowserWindow::CloseBrowser(bool bForce,bool bBlockTillClosed)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601103)

<a id="sym-1601157"></a>

## FAndroidWebBrowserWindow::BindUObject

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.h, строка 96 · prototype

```
void FAndroidWebBrowserWindow::BindUObject(const FString & Name,UObject * Object,bool bIsPermanent=true)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601105)

<a id="sym-1601158"></a>

## FAndroidWebBrowserWindow::UnbindUObject

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.h, строка 97 · prototype

```
void FAndroidWebBrowserWindow::UnbindUObject(const FString & Name,UObject * Object=nullptr,bool bIsPermanent=true)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601106)

<a id="sym-1601159"></a>

## FAndroidWebBrowserWindow::GetLoadError

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.h, строка 98 · prototype

```
int FAndroidWebBrowserWindow::GetLoadError()
```

[Разбор связанной реализации](symbols-1602.md#sym-1601095)

<a id="sym-1601160"></a>

## FAndroidWebBrowserWindow::SetIsDisabled

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.h, строка 99 · prototype

```
void FAndroidWebBrowserWindow::SetIsDisabled(bool bValue)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601098)

<a id="sym-1601161"></a>

## FAndroidWebBrowserWindow::GetParentWindow

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.h, строка 100 · prototype

```
TSharedPtr<SWindow> FAndroidWebBrowserWindow::GetParentWindow() const
```

[Разбор связанной реализации](symbols-1602.md#sym-1601099)

<a id="sym-1601162"></a>

## FAndroidWebBrowserWindow::SetParentWindow

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.h, строка 101 · prototype

```
void FAndroidWebBrowserWindow::SetParentWindow(TSharedPtr<SWindow> Window)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601100)

<a id="sym-1601163"></a>

## FAndroidWebBrowserWindow::ShowFloatingCloseButton

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.h, строка 102 · prototype

```
void FAndroidWebBrowserWindow::ShowFloatingCloseButton(bool bShow,bool bDraggable)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601101)

<a id="sym-1601164"></a>

## FAndroidWebBrowserWindow::DECLARE_DERIVED_EVENT

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.h, строка 104 · prototype

```
FAndroidWebBrowserWindow::DECLARE_DERIVED_EVENT(FAndroidWebBrowserWindow,IWebBrowserWindow::FOnDocumentStateChanged,FOnDocumentStateChanged)
```

[Одноимённые определения макроса](macros.md#macro-266)

<a id="sym-1601165"></a>

## FAndroidWebBrowserWindow::OnDocumentStateChanged

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.h, строка 105 · function

```
FOnDocumentStateChanged & FAndroidWebBrowserWindow::OnDocumentStateChanged()
```

Границы Ctags · строки 105–108

```
107 Возвращает DocumentStateChangedEvent
```

<a id="sym-1601166"></a>

## FAndroidWebBrowserWindow::DECLARE_DERIVED_EVENT

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.h, строка 110 · prototype

```
FAndroidWebBrowserWindow::DECLARE_DERIVED_EVENT(FAndroidWebBrowserWindow,IWebBrowserWindow::FOnTitleChanged,FOnTitleChanged)
```

[Одноимённые определения макроса](macros.md#macro-266)

<a id="sym-1601167"></a>

## FAndroidWebBrowserWindow::OnTitleChanged

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.h, строка 111 · function

```
FOnTitleChanged & FAndroidWebBrowserWindow::OnTitleChanged()
```

Границы Ctags · строки 111–114

```
113 Возвращает TitleChangedEvent
```

<a id="sym-1601168"></a>

## FAndroidWebBrowserWindow::DECLARE_DERIVED_EVENT

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.h, строка 116 · prototype

```
FAndroidWebBrowserWindow::DECLARE_DERIVED_EVENT(FAndroidWebBrowserWindow,IWebBrowserWindow::FOnUrlChanged,FOnUrlChanged)
```

[Одноимённые определения макроса](macros.md#macro-266)

<a id="sym-1601169"></a>

## FAndroidWebBrowserWindow::OnUrlChanged

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.h, строка 117 · function

```
FOnUrlChanged & FAndroidWebBrowserWindow::OnUrlChanged()
```

Границы Ctags · строки 117–120

```
119 Возвращает UrlChangedEvent
```

<a id="sym-1601170"></a>

## FAndroidWebBrowserWindow::DECLARE_DERIVED_EVENT

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.h, строка 122 · prototype

```
FAndroidWebBrowserWindow::DECLARE_DERIVED_EVENT(FAndroidWebBrowserWindow,IWebBrowserWindow::FOnToolTip,FOnToolTip)
```

[Одноимённые определения макроса](macros.md#macro-266)

<a id="sym-1601171"></a>

## FAndroidWebBrowserWindow::OnToolTip

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.h, строка 123 · function

```
FOnToolTip & FAndroidWebBrowserWindow::OnToolTip()
```

Границы Ctags · строки 123–126

```
125 Возвращает ToolTipEvent
```

<a id="sym-1601172"></a>

## FAndroidWebBrowserWindow::DECLARE_DERIVED_EVENT

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.h, строка 128 · prototype

```
FAndroidWebBrowserWindow::DECLARE_DERIVED_EVENT(FAndroidWebBrowserWindow,IWebBrowserWindow::FOnNeedsRedraw,FOnNeedsRedraw)
```

[Одноимённые определения макроса](macros.md#macro-266)

<a id="sym-1601173"></a>

## FAndroidWebBrowserWindow::OnNeedsRedraw

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.h, строка 129 · function

```
FOnNeedsRedraw & FAndroidWebBrowserWindow::OnNeedsRedraw()
```

Границы Ctags · строки 129–132

```
131 Возвращает NeedsRedrawEvent
```

<a id="sym-1601174"></a>

## FAndroidWebBrowserWindow::OnBeforeBrowse

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.h, строка 134 · function

```
FOnBeforeBrowse & FAndroidWebBrowserWindow::OnBeforeBrowse()
```

Границы Ctags · строки 134–137

```
136 Возвращает BeforeBrowseDelegate
```

<a id="sym-1601175"></a>

## FAndroidWebBrowserWindow::OnLoadUrl

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.h, строка 139 · function

```
FOnLoadUrl & FAndroidWebBrowserWindow::OnLoadUrl()
```

Границы Ctags · строки 139–142

```
141 Возвращает LoadUrlDelegate
```

<a id="sym-1601176"></a>

## FAndroidWebBrowserWindow::OnCreateWindow

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.h, строка 144 · function

```
FOnCreateWindow & FAndroidWebBrowserWindow::OnCreateWindow()
```

Границы Ctags · строки 144–147

```
146 Возвращает CreateWindowDelegate
```

<a id="sym-1601177"></a>

## FAndroidWebBrowserWindow::OnCloseWindow

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.h, строка 149 · function

```
FOnCloseWindow & FAndroidWebBrowserWindow::OnCloseWindow()
```

Границы Ctags · строки 149–152

```
151 Возвращает CloseWindowDelegate
```

<a id="sym-1601178"></a>

## FAndroidWebBrowserWindow::OnFloatingCloseButtonPressed

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.h, строка 154 · function

```
FOnFloatingCloseButtonPressed & FAndroidWebBrowserWindow::OnFloatingCloseButtonPressed()
```

Границы Ctags · строки 154–157

```
156 Возвращает FloatingCloseButtonPressedDelegate
```

<a id="sym-1601179"></a>

## FAndroidWebBrowserWindow::OnCursorQuery

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.h, строка 159 · function

```
FCursorReply FAndroidWebBrowserWindow::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent)
```

Возвращает результат FCursorReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 159–162

```
161 Возвращает FCursorReply::Unhandled()
```

<a id="sym-1601180"></a>

## FAndroidWebBrowserWindow::OnBeforePopup

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.h, строка 164 · function

```
FOnBeforePopupDelegate & FAndroidWebBrowserWindow::OnBeforePopup()
```

Границы Ctags · строки 164–167

```
166 Возвращает BeforePopupDelegate
```

<a id="sym-1601181"></a>

## FAndroidWebBrowserWindow::OnBeforeResourceLoad

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.h, строка 169 · function

```
FOnBeforeResourceLoadDelegate & FAndroidWebBrowserWindow::OnBeforeResourceLoad()
```

Границы Ctags · строки 169–172

```
171 Возвращает BeforeResourceLoadDelegate
```

<a id="sym-1601182"></a>

## FAndroidWebBrowserWindow::OnResourceLoadComplete

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.h, строка 174 · function

```
FOnResourceLoadCompleteDelegate & FAndroidWebBrowserWindow::OnResourceLoadComplete()
```

Границы Ctags · строки 174–177

```
176 Возвращает ResourceLoadCompleteDelegate
```

<a id="sym-1601183"></a>

## FAndroidWebBrowserWindow::OnConsoleMessage

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.h, строка 179 · function

```
FOnConsoleMessageDelegate & FAndroidWebBrowserWindow::OnConsoleMessage()
```

Границы Ctags · строки 179–182

```
181 Возвращает ConsoleMessageDelegate
```

<a id="sym-1601184"></a>

## FAndroidWebBrowserWindow::DECLARE_DERIVED_EVENT

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.h, строка 184 · prototype

```
FAndroidWebBrowserWindow::DECLARE_DERIVED_EVENT(FAndroidWebBrowserWindow,IWebBrowserWindow::FOnShowPopup,FOnShowPopup)
```

[Одноимённые определения макроса](macros.md#macro-266)

<a id="sym-1601185"></a>

## FAndroidWebBrowserWindow::OnShowPopup

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.h, строка 185 · function

```
FOnShowPopup & FAndroidWebBrowserWindow::OnShowPopup()
```

Границы Ctags · строки 185–188

```
187 Возвращает ShowPopupEvent
```

<a id="sym-1601186"></a>

## FAndroidWebBrowserWindow::DECLARE_DERIVED_EVENT

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.h, строка 190 · prototype

```
FAndroidWebBrowserWindow::DECLARE_DERIVED_EVENT(FAndroidWebBrowserWindow,IWebBrowserWindow::FOnDismissPopup,FOnDismissPopup)
```

[Одноимённые определения макроса](macros.md#macro-266)

<a id="sym-1601187"></a>

## FAndroidWebBrowserWindow::OnDismissPopup

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.h, строка 191 · function

```
FOnDismissPopup & FAndroidWebBrowserWindow::OnDismissPopup()
```

Границы Ctags · строки 191–194

```
193 Возвращает DismissPopupEvent
```

<a id="sym-1601188"></a>

## FAndroidWebBrowserWindow::OnShowDialog

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.h, строка 196 · function

```
FOnShowDialog & FAndroidWebBrowserWindow::OnShowDialog()
```

Границы Ctags · строки 196–199

```
198 Возвращает ShowDialogDelegate
```

<a id="sym-1601189"></a>

## FAndroidWebBrowserWindow::OnDismissAllDialogs

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.h, строка 201 · function

```
FOnDismissAllDialogs & FAndroidWebBrowserWindow::OnDismissAllDialogs()
```

Границы Ctags · строки 201–204

```
203 Возвращает DismissAllDialogsDelegate
```

<a id="sym-1601190"></a>

## FAndroidWebBrowserWindow::OnSuppressContextMenu

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.h, строка 206 · function

```
FOnSuppressContextMenu & FAndroidWebBrowserWindow::OnSuppressContextMenu()
```

Границы Ctags · строки 206–209

```
208 Возвращает SuppressContextMenuDelgate
```

<a id="sym-1601191"></a>

## FAndroidWebBrowserWindow::OnDragWindow

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.h, строка 211 · function

```
FOnDragWindow & FAndroidWebBrowserWindow::OnDragWindow()
```

Границы Ctags · строки 211–214

```
213 Возвращает DragWindowDelegate
```

<a id="sym-1601192"></a>

## FAndroidWebBrowserWindow::OnUnhandledKeyDown

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.h, строка 216 · function

```
FOnUnhandledKeyDown & FAndroidWebBrowserWindow::OnUnhandledKeyDown()
```

Границы Ctags · строки 216–219

```
218 Возвращает UnhandledKeyDownDelegate
```

<a id="sym-1601193"></a>

## FAndroidWebBrowserWindow::OnUnhandledKeyUp

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.h, строка 221 · function

```
FOnUnhandledKeyUp & FAndroidWebBrowserWindow::OnUnhandledKeyUp()
```

Границы Ctags · строки 221–224

```
223 Возвращает UnhandledKeyUpDelegate
```

<a id="sym-1601194"></a>

## FAndroidWebBrowserWindow::OnUnhandledKeyChar

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.h, строка 226 · function

```
FOnUnhandledKeyChar & FAndroidWebBrowserWindow::OnUnhandledKeyChar()
```

Границы Ctags · строки 226–229

```
228 Возвращает UnhandledKeyCharDelegate
```

<a id="sym-1601195"></a>

## FAndroidWebBrowserWindow::CheckTickActivity

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.h, строка 236 · prototype

```
void FAndroidWebBrowserWindow::CheckTickActivity()
```

[Разбор связанной реализации](symbols-1602.md#sym-1601107)

Комментарий исходника

```
Called from the WebBrowserSingleton tick event. Should test whether the widget got a tick from Slate last frame and set the state to hidden if not.
```

<a id="sym-1601196"></a>

## FAndroidWebBrowserWindow::SetTickLastFrame

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.h, строка 241 · prototype

```
void FAndroidWebBrowserWindow::SetTickLastFrame()
```

[Разбор связанной реализации](symbols-1602.md#sym-1601108)

Комментарий исходника

```
Signal from the widget, meaning that the widget is still active
```

<a id="sym-1601197"></a>

## FAndroidWebBrowserWindow::IsVisible

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.h, строка 246 · prototype

```
bool FAndroidWebBrowserWindow::IsVisible()
```

[Разбор связанной реализации](symbols-1602.md#sym-1601109)

Комментарий исходника

```
Browser's visibility
```

<a id="sym-1601198"></a>

## FAndroidWebBrowserWindow::FloatingCloseButtonPressed

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.h, строка 251 · prototype

```
void FAndroidWebBrowserWindow::FloatingCloseButtonPressed()
```

[Разбор связанной реализации](symbols-1602.md#sym-1601110)

Комментарий исходника

```
Webvew floating close button was pressed
```

<a id="sym-1601199"></a>

## FAndroidWebBrowserWindow::SetTitle

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.h, строка 254 · function

```
void FAndroidWebBrowserWindow::SetTitle(const FString & InTitle)
```

AST · строки 254–258

```
256 Записывает в Title значение InTitle
257 Вызывает OnTitleChanged().Broadcast(Title)
```

<a id="sym-1601200"></a>

## FAndroidWebBrowserWindow::NotifyDocumentError

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.h, строка 260 · prototype

```
void FAndroidWebBrowserWindow::NotifyDocumentError(const FString & InCurrentUrl,int InErrorCode)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601096)

<a id="sym-1601201"></a>

## FAndroidWebBrowserWindow::NotifyDocumentLoadingStateChange

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.h, строка 261 · prototype

```
void FAndroidWebBrowserWindow::NotifyDocumentLoadingStateChange(const FString & InCurrentUrl,bool IsLoading)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601097)

<a id="sym-1601202"></a>

## FAndroidWebBrowserWindow::OnJsMessageReceived

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.h, строка 263 · prototype

```
bool FAndroidWebBrowserWindow::OnJsMessageReceived(const FString & Command,const TArray<FString> & Params,const FString & Origin)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601104)

<a id="sym-1601203"></a>

## FAndroidWebBrowserWindow::ConvertMouseEventToLocal

Source/Runtime/WebBrowser/Private/Android/AndroidWebBrowserWindow.h, строка 265 · prototype

```
FVector2D FAndroidWebBrowserWindow::ConvertMouseEventToLocal(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent,bool bIsPopup)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601075)

<a id="sym-1601204"></a>

## FAppleCookieManager::FAppleCookieManager

Source/Runtime/WebBrowser/Private/Apple/AppleCookieManager.cpp, строка 19 · function

```
FAppleCookieManager::FAppleCookieManager()
```

AST · строки 19–21

```
20 Пустое тело функции.
```

<a id="sym-1601205"></a>

## FAppleCookieManager::~FAppleCookieManager

Source/Runtime/WebBrowser/Private/Apple/AppleCookieManager.cpp, строка 23 · function

```
FAppleCookieManager::~FAppleCookieManager()
```

AST · строки 23–25

```
24 Пустое тело функции.
```

<a id="sym-1601206"></a>

## FAppleCookieManager::SetCookie

Source/Runtime/WebBrowser/Private/Apple/AppleCookieManager.cpp, строка 27 · function

```
void FAppleCookieManager::SetCookie(const FString & URL,const FCookie & Cookie,TFunction<void (bool)> Completed)
```

AST · строки 27–34

```
30 Если (Completed)
32   Вызывает Completed(false)
```

<a id="sym-1601207"></a>

## FAppleCookieManager::DeleteCookies

Source/Runtime/WebBrowser/Private/Apple/AppleCookieManager.cpp, строка 36 · function

```
void FAppleCookieManager::DeleteCookies(const FString & URL,const FString & CookieName,TFunction<void (int)> Completed)
```

Текст тела в диапазоне Ctags · строки 36–76

```
38 Директива препроцессора — #if !PLATFORM_TVOS
39 Строка реализации — FString CapturedURL = URL;
40 Строка реализации — UE_LOGF(LogTemp, Warning, "Deleting cookies for %ls", *URL);
42 Строка реализации — dispatch_async(dispatch_get_main_queue(), ^
45 Строка реализации — WKHTTPCookieStore* Storage = [WKWebsiteDataStore dataStoreForIdentifier: CookieManagerIdentifier].httpCookieStore;
46 Строка реализации — bool CapturedURLEmpty = CapturedURL.IsEmpty();
48 Строка реализации — [Storage getAllCookies: ^(NSArray<NSHTTPCookie*>* Cookies)
50 Цикл — for (NSHTTPCookie* Cookie in Cookies)
52 Строка реализации — FString Domain([Cookie domain]);
53 Строка реализации — FString Path([Cookie path]);
54 Строка реализации — FString CookieUrl = Domain + Path;
55 Строка реализации — FString URLTest = CapturedURL;
57 Условие в исходнике — if (CookieUrl.Contains(CapturedURL) || CapturedURLEmpty)
59 Строка реализации — [Storage deleteCookie:Cookie completionHandler:nil];
64 Строка реализации — [FAppleAsyncTask CreateTaskWithBlock:^bool(void)
66 Условие в исходнике — if (Completed)
68 Строка реализации — Completed(true);
70 Возвращает — return true;
71 Строка реализации — }];
72 Строка реализации — }];
74 Строка реализации — });
75 Директива препроцессора — #endif
```

<a id="sym-1601208"></a>

## FAppleCookieManager::SetCookie

Source/Runtime/WebBrowser/Private/Apple/AppleCookieManager.h, строка 24 · prototype

```
void FAppleCookieManager::SetCookie(const FString & URL,const FCookie & Cookie,TFunction<void (bool)> Completed=nullptr)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601206)

<a id="sym-1601209"></a>

## FAppleCookieManager::DeleteCookies

Source/Runtime/WebBrowser/Private/Apple/AppleCookieManager.h, строка 25 · prototype

```
void FAppleCookieManager::DeleteCookies(const FString & URL=TEXT (""),const FString & CookieName=TEXT (""),TFunction<void (int)> Completed=nullptr)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601207)

<a id="sym-1601210"></a>

## FAppleCookieManager::FAppleCookieManager

Source/Runtime/WebBrowser/Private/Apple/AppleCookieManager.h, строка 29 · prototype

```
FAppleCookieManager::FAppleCookieManager()
```

[Разбор связанной реализации](symbols-1602.md#sym-1601204)

<a id="sym-1601211"></a>

## FAppleCookieManager::~FAppleCookieManager

Source/Runtime/WebBrowser/Private/Apple/AppleCookieManager.h, строка 30 · prototype

```
FAppleCookieManager::~FAppleCookieManager()
```

[Разбор связанной реализации](symbols-1602.md#sym-1601205)

<a id="sym-1601212"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 43 · prototype

```
DEFINE_LOG_CATEGORY(LogAppleWebBrowser)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1601213"></a>

## SAppleWebBrowserWidget::SLATE_BEGIN_ARGS

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 56 · function

```
SAppleWebBrowserWidget::SLATE_BEGIN_ARGS(SAppleWebBrowserWidget)
```

AST · строки 56–60

```
57 Инициализирует — : _InitialURL("about:blank") , _UseTransparency(false) , _AllowScreenshots(true)
60 Пустое тело функции.
```

<a id="sym-1601214"></a>

## SAppleWebBrowserWidget::SLATE_ARGUMENT

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 62 · prototype

```
SAppleWebBrowserWidget::SLATE_ARGUMENT(FString,InitialURL)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1601215"></a>

## SAppleWebBrowserWidget::SLATE_ARGUMENT

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 63 · prototype

```
SAppleWebBrowserWidget::SLATE_ARGUMENT(bool,UseTransparency)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1601216"></a>

## SAppleWebBrowserWidget::SLATE_ARGUMENT

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 64 · prototype

```
SAppleWebBrowserWidget::SLATE_ARGUMENT(bool,AllowScreenshots)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1601217"></a>

## SAppleWebBrowserWidget::SLATE_ARGUMENT

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 65 · prototype

```
SAppleWebBrowserWidget::SLATE_ARGUMENT(TSharedPtr<FWebBrowserWindow>,WebBrowserWindow)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1601218"></a>

## SAppleWebBrowserWidget::SLATE_ARGUMENT

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 66 · prototype

```
SAppleWebBrowserWidget::SLATE_ARGUMENT(FString,UserAgentApplication)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1601219"></a>

## SAppleWebBrowserWidget::SAppleWebBrowserWidget

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 70 · function

```
SLATE_END_ARGS () SAppleWebBrowserWidget::SAppleWebBrowserWidget()
```

AST · строки 70–72

```
71 Инициализирует — : WebViewWrapper(nil)
72 Пустое тело функции.
```

<a id="sym-1601220"></a>

## SAppleWebBrowserWidget::Construct

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 74 · function

```
void SAppleWebBrowserWidget::Construct(const FArguments & Args)
```

AST с фрагментами · строки 74–171

```
76 Записывает в WebBrowserWindowPtr значение Args._WebBrowserWindow
77 Записывает в Is3DBrowser значение false
78 Записывает в bAcquiredInitialFocus значение false
79 Записывает в bFocused значение false
81 Объявляет — bool bEnableFloatingCloseButton = false;
82 Вызывает GConfig->GetBool(TEXT("Browser"), TEXT("bEnableFloatingCloseButton"), bEnableFloatingCloseButton, GEngineIni)
84 Обновляет WebViewWrapper операцией = [AppleWebViewWrapper alloc]; [WebViewWrapper create : this userAgentApplication : Args._UserAgentApplication.GetNSString() useTransparency : Args._UseTransparency enableFloatingCloseButton : bEnableFloatingCloseButton]; TSharedRef<SAppleWebBrowserWidget> SharedThis = StaticCastSharedPtr<SAppleWebBrowserWidget>(AsShared().ToSharedPtr()). с ToSharedRef()
90 Ветка препроцессора — #if !PLATFORM_TVOS
91   Записывает в OnSafeFrameChangedEventHandle значение FCoreDelegates::OnSafeFrameChangedEvent.AddLambda( [this]() { if (WebViewWrapper != nil) { [WebViewWrapper didRotate]; } })
100   Записывает в TextureSamplePool значение new FWebBrowserTextureSamplePool()
101   Записывает в WebBrowserTextureSamplesQueue значение MakeShared<FWebBrowserTextureSampleQueue, ESPMode::ThreadSafe>()
102   Записывает в WebBrowserTexture значение nullptr
103   Записывает в WebBrowserMaterial значение nullptr
104   Записывает в WebBrowserBrush значение nullptr
106   Фрагмент с неоднозначным синтаксисом — [WebViewWrapper setUsingIndirectRendering: false]; [WebViewWrapper setAllowingScreenshots: Args._AllowScreenshots]
107   Операция — ;
110   Записывает в WebBrowserTexture значение NewObject<UWebBrowserTexture>((UObject*)GetTransientPackage(), NAME_None, RF_Transient | RF_Public)
112   Если (WebBrowserTexture.IsValid())
114     Вызывает WebBrowserTexture->UpdateResource()
115     Вызывает WebBrowserTexture->AddToRoot()
119   Объявляет — IWebBrowserSingleton* WebBrowserSingleton = IWebBrowserModule::Get().GetSingleton();
121   Объявляет — UMaterialInterface* DefaultWBMaterial = Args._UseTransparency ? WebBrowserSingleton->GetDefaultTranslucentMaterial() : WebBrowserSingleton->GetDefaultMaterial();
122   Если (WebBrowserSingleton && DefaultWBMaterial)
125     Записывает в WebBrowserMaterial значение UMaterialInstanceDynamic::Create(DefaultWBMaterial, nullptr)
127     Если (WebBrowserMaterial.IsValid())
129       Вызывает WebBrowserMaterial->SetTextureParameterValue("SlateUI", WebBrowserTexture.Get())
130       Вызывает WebBrowserMaterial->AddToRoot()
133       Записывает в WebBrowserBrush значение MakeShareable(new FSlateBrush())
135       Вызывает WebBrowserBrush->SetResourceObject(WebBrowserMaterial.Get())
140   Если ([WebViewWrapper isAllowingScreenshots] && !WebBrowserBrush.IsValid())
142     Вызывает UE_LOGF(LogTemp, Warning, "SAppleWebBrowserWidget is allowing screenshots but the requisite materials were not found!")
144   Иначе
144     Если ([WebViewWrapper isAllowingScreenshots]) { FSlateApplication::Get().OnPreScreenshot().AddSP(SharedThis, &SAppleWebBrowserWidget::OnTakingScreenshot); } #endif FCoreDelegates::OnEnginePreExit.AddSP(SharedThis, &SAppleWebBrowserWidget::OnEnginePreExit); UICommandList = MakeShareable(new FUICommandList()); UICommandList->MapAction(FGenericCommands::Get().Cut, FExecuteAction::CreateRaw(this, &SAppleWebBrowserWidget::CutSelectedTextToClipboard), FCanExecuteAction::CreateRaw(this, &SAppleWebBrowserWidget::CanExecuteCut) )
157       Операция — ;
159   Вызывает UICommandList->MapAction(FGenericCommands::Get().Paste, FExecuteAction::CreateRaw(this, &SAppleWebBrowserWidget::PasteTextFromClipboard), FCanExecuteAction::CreateRaw(this, &SAppleWebBrowserWidget::CanExecutePaste), EUIActionRepeatMode::RepeatEnabled )
165   Вызывает UICommandList->MapAction(FGenericCommands::Get().Copy, FExecuteAction::CreateRaw(this, &SAppleWebBrowserWidget::CopySelectedTextToClipboard), FCanExecuteAction::CreateRaw(this, &SAppleWebBrowserWidget::CanExecuteCopy) )
170   Вызывает LoadURL(Args._InitialURL)
```

<a id="sym-1601221"></a>

## SAppleWebBrowserWidget::Construct::__anonaf74bf1e0102

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 92 · function

```
SAppleWebBrowserWidget::Construct::__anonaf74bf1e0102()
```

Лямбда AST с фрагментами · строки 92–97

```
91 Захват лямбды — [this]
93 Если (WebViewWrapper != nil)
95   Фрагмент с неоднозначным синтаксисом — [WebViewWrapper didRotate]
95   Операция — ;
```

<a id="sym-1601222"></a>

## SAppleWebBrowserWidget::CanExecuteCut

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 173 · function

```
bool SAppleWebBrowserWidget::CanExecuteCut() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 173–176

```
175 Возвращает true
```

<a id="sym-1601223"></a>

## SAppleWebBrowserWidget::CutSelectedTextToClipboard

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 178 · function

```
void SAppleWebBrowserWidget::CutSelectedTextToClipboard()
```

AST с фрагментами · строки 178–186

```
180 Ветка препроцессора — #if !PLATFORM_TVOS
181   Если (WebViewWrapper != nil)
183     Фрагмент с неоднозначным синтаксисом — [(id)WebViewWrapper.WebView cut:nil]
183     Операция — ;
```

<a id="sym-1601224"></a>

## SAppleWebBrowserWidget::CanExecuteCopy

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 188 · function

```
bool SAppleWebBrowserWidget::CanExecuteCopy() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 188–191

```
190 Возвращает true
```

<a id="sym-1601225"></a>

## SAppleWebBrowserWidget::CopySelectedTextToClipboard

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 193 · function

```
void SAppleWebBrowserWidget::CopySelectedTextToClipboard()
```

AST с фрагментами · строки 193–201

```
195 Ветка препроцессора — #if !PLATFORM_TVOS
196   Если (WebViewWrapper != nil)
198     Фрагмент с неоднозначным синтаксисом — [(id)WebViewWrapper.WebView copy:nil]
198     Операция — ;
```

<a id="sym-1601226"></a>

## SAppleWebBrowserWidget::CanExecutePaste

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 203 · function

```
bool SAppleWebBrowserWidget::CanExecutePaste() const
```

AST · строки 203–216

```
205 Объявляет — bool bCanExecute = true;
208 Объявляет — FString ClipboardContent;
209 Вызывает FPlatformApplicationMisc::ClipboardPaste(ClipboardContent)
210 Если (ClipboardContent.IsEmpty())
212   Записывает в bCanExecute значение false
215 Возвращает bCanExecute
```

<a id="sym-1601227"></a>

## SAppleWebBrowserWidget::PasteTextFromClipboard

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 218 · function

```
void SAppleWebBrowserWidget::PasteTextFromClipboard()
```

AST с фрагментами · строки 218–229

```
220 Ветка препроцессора — #if !PLATFORM_TVOS
221   Объявляет — FString PastedText;
222   Вызывает FPlatformApplicationMisc::ClipboardPaste(PastedText)
224   Если (PastedText.Len() > 0 && WebViewWrapper != nil)
226     Фрагмент с неоднозначным синтаксисом — [(id)WebViewWrapper.WebView paste:nil]
226     Операция — ;
```

<a id="sym-1601228"></a>

## SAppleWebBrowserWidget::UsingIndirectRendering

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 231 · function

```
bool SAppleWebBrowserWidget::UsingIndirectRendering() const
```

AST с фрагментами · строки 231–234

```
233 Возвращает Is3DBrowser || (WebViewWrapper != nil && [WebViewWrapper isUsingIndirectRendering])
```

<a id="sym-1601229"></a>

## SAppleWebBrowserWidget::OnTakingScreenshot

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 236 · function

```
void SAppleWebBrowserWidget::OnTakingScreenshot(TSharedRef<SWidget> Widget)
```

AST с фрагментами · строки 236–255

```
238 Если (![WebViewWrapper isAllowingScreenshots] || (!CurrentWidgetPath.IsValid() && !FSlateApplication::Get().GeneratePathToWidgetUnchecked(AsShared(), CurrentWidgetPath))
241   Завершает вызов без значения
244 Объявляет — bool bIsVisible = !WebBrowserWindowPtr.IsValid() || WebBrowserWindowPtr.Pin()->IsVisible();
246 Если (CurrentWidgetPath.ContainsWidget(&Widget.Get()) && WebViewWrapper != nil && !Is3DBrowser && bIsVisible)
251   Фрагмент с неоднозначным синтаксисом — [WebViewWrapper setUsingIndirectRendering: true]
251   Операция — ;
254 Записывает в bTakingScreenshot значение true
```

<a id="sym-1601230"></a>

## SAppleWebBrowserWidget::OnEnginePreExit

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 257 · function

```
void SAppleWebBrowserWidget::OnEnginePreExit()
```

AST с фрагментами · строки 257–263

```
259 Если (WebViewWrapper != nil)
261   Фрагмент с неоднозначным синтаксисом — [WebViewWrapper disableCallbacksOnShutdown]
261   Операция — ;
```

<a id="sym-1601231"></a>

## SAppleWebBrowserWidget::ScreenshotFinished

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 265 · function

```
void SAppleWebBrowserWidget::ScreenshotFinished()
```

AST с фрагментами · строки 265–279

```
267 Фрагмент с неоднозначным синтаксисом — if(WebViewWrapper != nil && [WebViewWrapper isUsingIndirectRendering]) { check([WebViewWrapper isAllowingScreenshots]); bForceRecomputeWindowOnPaint = true; bTakingScreenshot = false; if(!Is3DBrowser) { [WebViewWrapper setUsingIndirectRendering: false]; } }
```

<a id="sym-1601232"></a>

## SAppleWebBrowserWidget::UpdateFrameWithViewport

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 281 · function

```
void SAppleWebBrowserWidget::UpdateFrameWithViewport(FIntPoint WindowSize,FIntPoint WindowPos)
```

AST с фрагментами · строки 281–352

```
282 Объявляет — CGRect NewFrame;
283 Ветка препроцессора — #if PLATFORM_MAC
284   Объявляет — TSharedPtr<FWebBrowserWindow> BrowserWindow = WebBrowserWindowPtr.Pin();
286   Если (!BrowserWindow.IsValid() || !BrowserWindow->GetParentWindow().IsValid() || !BrowserWindow->GetParentWindow()->GetNativeWindow().IsValid())
289     Завершает вызов без значения
292   Объявляет — TSharedPtr<FGenericWindow> EnclosedWindow = WebBrowserWindowPtr.Pin()->GetParentWindow()->GetNativeWindow();
294   Если (!Is3DBrowser)
296     Объявляет — NSWindow* ParentWindow = (NSWindow*)EnclosedWindow->GetOSWindowHandle();
297     Объявляет — float ScaleFactor = [ParentWindow backingScaleFactor];
298     Объявляет — const FVector2D CocoaPosition = FMacApplication::ConvertSlatePositionToCocoa(WindowPos.X, WindowPos.Y);
300     Обновляет WindowSize.X операцией /= с ScaleFactor
301     Обновляет WindowSize.Y операцией /= с ScaleFactor
303     Объявляет — NSRect ParentFrame = [ParentWindow frame];
304     Объявляет — NSRect Rect = NSMakeRect(CocoaPosition.X - ParentFrame.origin.x, (CocoaPosition.Y - ParentFrame.origin.y) - WindowSize.Y, FMath::Max(WindowSize.X, 1), FMath::Max(WindowSize.Y, 1));
306     Обновляет Rect операцией = [ParentWindow frameRectForContentRect : Rect]; // CGRect and NSRect have the same memory layout с NewFrame = NSRectToCGRect(Rect)
311     Если (PastEnclosedWindow != EnclosedWindow)
313       Записывает в WindowFrame значение NewFrame
314       Записывает в PastEnclosedWindow значение EnclosedWindow
315       Вызывает LeaveDeadWindow()
319       Если (CurrentWidgetPath.IsValid())
321         Записывает в CurrentWidgetPath значение FWidgetPath{}
325   Ветка препроцессора — #else
327     Объявляет — UIView* View = [IOSAppDelegate GetDelegate].IOSView;
328     Объявляет — CGFloat ContentScaleFactor = View.contentScaleFactor;
330     Записывает в NewFrame.size.width значение FMath::RoundToInt(WindowSize.X / ContentScaleFactor)
331     Записывает в NewFrame.size.height значение FMath::RoundToInt(WindowSize.Y / ContentScaleFactor)
333     Записывает в NewFrame.origin.x значение FMath::RoundToInt(WindowPos.X / ContentScaleFactor)
334     Записывает в NewFrame.origin.y значение FMath::RoundToInt(WindowPos.Y / ContentScaleFactor)
338 Если (!UsingIndirectRendering() && (bForceRecomputeWindowOnPaint || NewFrame.size.width != WindowFrame.size.width || NewFrame.size.height != WindowFrame.size.height))
343   Записывает в WindowFrame значение NewFrame
344   Записывает в bForceRecomputeWindowOnPaint значение false
347 Ветка препроцессора — #if PLATFORM_IOS
348   Фрагмент с неоднозначным синтаксисом — [WebViewWrapper updateframe : WindowFrame window : nil]
348   Операция — ;
349   Ветка препроцессора — #else
350     Фрагмент с неоднозначным синтаксисом — [WebViewWrapper updateframe : WindowFrame window : EnclosedWindow.Get()]
350     Операция — ;
```

<a id="sym-1601233"></a>

## SAppleWebBrowserWidget::CreateWebBrowserTextureIfNeeded

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 354 · function

```
void SAppleWebBrowserWidget::CreateWebBrowserTextureIfNeeded(FRHICommandListImmediate & RHICmdList,AppleWebViewWrapper * NativeWebBrowser,FIntPoint Size)
```

AST с фрагментами · строки 354–382

```
357 Вызывает check(IsInRenderingThread())
359 Объявляет — FTextureRHIRef VideoTexture = [NativeWebBrowser GetVideoTexture];
360 Объявляет — bool bStaleVideoTexture = VideoTexture != nullptr && VideoTexture->GetSizeXY() != Size;
362 Если ((VideoTexture == nullptr || bStaleVideoTexture) && Size.X > 0 && Size.Y > 0)
367   Объявляет — const FRHITextureCreateDesc Desc = FRHITextureCreateDesc::Create2D(TEXT("SAppleWebBrowserWidget_VideoTexture"), Size, PF_R8G8B8A8) .SetFlags(ETextureCreateFlags::CPUWritable | ETextureCreateFlags::CPUReadback);
371   Записывает в VideoTexture значение RHICmdList.CreateTexture(Desc)
372   Фрагмент с неоднозначным синтаксисом — [NativeWebBrowser SetVideoTexture : VideoTexture]
372   Операция — ;
374   Если (VideoTexture == nullptr)
376     Вызывает UE_LOGF(LogAppleWebBrowser, Warning, "CreateTexture failed!")
377     Завершает вызов без значения
380   Фрагмент с неоднозначным синтаксисом — [NativeWebBrowser SetVideoTextureValid : false]
380   Операция — ;
```

<a id="sym-1601234"></a>

## SAppleWebBrowserWidget::WriteWebBrowserTexture

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 384 · function

```
void SAppleWebBrowserWidget::WriteWebBrowserTexture(AppleWebViewWrapper * NativeWebBrowserPtr,FGuid PlayerGuid,FIntPoint Size)
```

AST файла с фрагментами · строки 384–588

```
389 Если (bTakingScreenshot)
391   Вызывает ENQUEUE_RENDER_COMMAND(CreateWebBrowserTexture)([NativeWebBrowserPtr, PlayerGuid, Size](FRHICommandListImmediate& RHICmdList) { CreateWebBrowserTextureIfNeeded(RHICmdList, NativeWebBrowserPtr, Size); })
395   Вызывает FlushRenderingCommands()
398 Обновляет ENQUEUE_RENDER_COMMAND(WriteWebBrowser)( [NativeWebBrowserPtr, PlayerGuid, Size](FRHICommandListImmediate& RHICmdList) { AppleWebViewWrapper* NativeWebBrowser = NativeWebBrowserPtr; if (NativeWebBrowser == nil) { return; } CreateWebBrowserTextureIfNeeded(RHICmdList, NativeWebBrowserPtr, Size); FTextureRHIRef VideoTexture = [NativeWebBrowser GetVideoTexture]; if(VideoTexture == nil) { return; } if ([NativeWebBrowser UpdateVideoFrame : VideoTexture->GetNativeResource()]) { // if region changed, need to reregister UV scale/offset //UE_LOGF(LogAppleWebBrowser, Log, "UpdateVideoFrame RT: %ls", *Params.PlayerGuid.ToString()); } if (![NativeWebBrowser IsVideoTextureValid]) { FSamplerStateInitializerRHI SamplerStateInitializer(SF_Bilinear, AM_Clamp, AM_Clamp, AM_Clamp); FSamplerStateRHIRef SamplerStateRHI = RHICreateSamplerState(SamplerStateInitializer); FExternalTextureRegistry::Get().RegisterExternalTexture(PlayerGuid, VideoTexture, SamplerStateRHI); [NativeWebBrowser SetVideoTextureValid : true]; } }); if(bTakingScreenshot) { FlushRenderingCommands(); } } void Tick(const FGeometry& AllottedGeometry, const double InCurrentTime, const float InDeltaTime) { if (WebViewWrapper != nil) { if (WebBrowserWindowPtr.IsValid()) { TSharedPtr<FWebBrowserWindow> WebBrowserWindow = WebBrowserWindowPtr.Pin(); WebBrowserWindow->SetTickLastFrame(); if (TSharedPtr<SWindow> ParentWindow = WebBrowserWindow->GetParentWindow()) { bool ShouldSet3DBrowser = ParentWindow->IsVirtualWindow(); if (Is3DBrowser != ShouldSet3DBrowser) { Is3DBrowser = ShouldSet3DBrowser; [WebViewWrapper set3D : Is3DBrowser]; } } } // If we are a 3D browser, we should let the Widget Interaction component fully control focus // Otherwise, to keep parity with CEF, we should initially gain focus on the WebBrowser widget. if(!bAcquiredInitialFocus && !Is3DBrowser && InKeyWindow()) { FSlateApplication::Get().SetKeyboardFocus(SharedThis(this), EFocusCause::SetDirectly); FSlateApplication::Get().ReleaseAllPointerCapture(); bAcquiredInitialFocus = true; } FVector2D Position = AllottedGeometry.GetAccumulatedRenderTransform().GetTranslation(); FVector2D Size = TransformVector(AllottedGeometry.GetAccumulatedRenderTransform(), AllottedGeometry.GetLocalSize()); FSlateRect SlateRect = AllottedGeometry.GetRenderBoundingRect(); UpdateFrameWithViewport(FIntPoint(static_cast<int32_t>(Size.X), static_cast<int32_t>(Size.Y)), FIntPoint(static_cast<int32_t>(Position.X), static_cast<int32_t>(Position.Y))); #if WITH_MULTI_VIEW_SLATE_WINDOW_SUPPORT { TSharedPtr<FWebBrowserWindow> WebBrowserWindow = WebBrowserWindowPtr.Pin(); if(WebBrowserWindow.IsValid()) { TSharedPtr<SWindow> ParentWindow = WebBrowserWindow->GetParentWindow(); if([WebViewWrapper isReadyToAddToNativeLayer] && LastSlateLayer.IsSet() && ParentWindow.IsValid()) { int32 LayerId = LastSlateLayer.GetValue(); TSharedPtr<SWindow> PastNativeLayerWindow = LastNativeLayerCreatedInWindow.Pin(); bool bWasLayerAlreadyCreated = LastNativeLayerCreated.IsSet() && LastNativeLayerCreated.GetValue() == LayerId && PastNativeLayerWindow.IsValid() && PastNativeLayerWindow == ParentWindow; if(!bWasLayerAlreadyCreated) { UE_LOGF(LogAppleWebBrowser, Display, "The native layer was not created for SAppleWebBrowserWidget %p on layer %d, creating...", this, LayerId); if(LastNativeLayerCreated.IsSet() && PastNativeLayerWindow.IsValid()) { FSlateApplication::Get().GetRenderer()->DeleteNativeLayer(LastNativeLayerCreated.GetValue(), *PastNativeLayerWindow); } FSlateApplication::Get().GetRenderer()->CreateNativeLayer(LayerId, *ParentWindow, WebViewWrapper.WebViewContainer); LastNativeLayerCreated = LayerId; LastNativeLayerCreatedInWindow = ParentWindow; } } } } #endif #if !PLATFORM_TVOS if ([WebViewWrapper isAllowingScreenshots] || UsingIndirectRendering()) { if(!bFirstScreenshotTaken && !Is3DBrowser) { // If we are allowing screenshots in 2D mode, we want to take one // screenshot at first to make sure that everything gets properly // initialized and the indirect texture set up properly. [WebViewWrapper setUsingIndirectRendering: true]; bTakingScreenshot = true; bFirstScreenshotTaken = true; } else if(bFirstScreenshotTaken && !Is3DBrowser && !bTakingScreenshot) { // we shouldn't be switching to the expensive screenshot mode when we don't need to! return; } if (WebBrowserTexture.IsValid()) { TSharedPtr<FWebBrowserTextureSample, ESPMode::ThreadSafe> WebBrowserTextureSample; WebBrowserTextureSamplesQueue->Peek(WebBrowserTextureSample); WebBrowserTexture->TickResource(WebBrowserTextureSample); } if (WebBrowserTexture.IsValid()) { TSharedPtr<FWebBrowserWindow> WebBrowserWindow = WebBrowserWindowPtr.Pin(); bool TextureWritten = false; FIntPoint ViewportSize{WindowFrame.size.width, WindowFrame.size.height}; if(Is3DBrowser) { // GetViewportSize not 100% accurate in 3D mode, we use it as a // reasonable default if we need to only ViewportSize = WebBrowserWindow->GetViewportSize(); if(TSharedPtr<SWindow> ParentWindow = WebBrowserWindow->GetParentWindow()) { FVector2f WindowSize = ParentWindow->GetSizeInScreen(); ViewportSize.X = static_cast<int32>(WindowSize.X); ViewportSize.Y = static_cast<int32>(WindowSize.Y); #if !PLATFORM_MAC // needs to be on main thread for getScreenScale dispatch_async(dispatch_get_main_queue(), ^ { FIntPoint ScaledViewportSize = ViewportSize; CGFloat ScreenScale = [WebViewWrapper getScreenScale]; ScaledViewportSize.X *= ScreenScale; ScaledViewportSize.Y *= ScreenScale; WriteWebBrowserTexture(WebViewWrapper, WebBrowserTexture->GetExternalTextureGuid(), ScaledViewportSize); }); TextureWritten = true; #endif } } if(!TextureWritten) { WriteWebBrowserTexture(WebViewWrapper, WebBrowserTexture->GetExternalTextureGuid(), ViewportSize); } } } #endif } } int32 OnPaint(const FPaintArgs& Args, const FGeometry& AllottedGeometry, const FSlateRect& MyCullingRect, FSlateWindowElementList& OutDrawElements, int32 LayerId, const FWidgetStyle& InWidgetStyle, bool bParentEnabled) операцией const { #if !PLATFORM_TVOS bool bIsVisible = с !WebBrowserWindowPtr.IsValid() || WebBrowserWindowPtr.Pin()->IsVisible()
579 Если (bIsVisible && UsingIndirectRendering() && WebBrowserBrush.IsValid())
581   Вызывает FSlateDrawElement::MakeBox(OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(), WebBrowserBrush.Get(), ESlateDrawEffect::None)
583 Операция — #endif
585 Записывает в LastSlateLayer значение LayerId
587 Возвращает LayerId
```

<a id="sym-1601235"></a>

## SAppleWebBrowserWidget::WriteWebBrowserTexture::__anonaf74bf1e0202

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 392 · function

```
SAppleWebBrowserWidget::WriteWebBrowserTexture::__anonaf74bf1e0202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 392–394

```
391 Захват лямбды — [NativeWebBrowserPtr, PlayerGuid, Size]
393 Вызывает CreateWebBrowserTextureIfNeeded(RHICmdList, NativeWebBrowserPtr, Size)
```

<a id="sym-1601236"></a>

## SAppleWebBrowserWidget::WriteWebBrowserTexture::__anonaf74bf1e0302

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 400 · function

```
SAppleWebBrowserWidget::WriteWebBrowserTexture::__anonaf74bf1e0302(FRHICommandListImmediate& RHICmdList)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-1601236)

<a id="sym-1601237"></a>

## SAppleWebBrowserWidget::Tick

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 438 · function

```
void SAppleWebBrowserWidget::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST с фрагментами · строки 438–572

```
440 Если (WebViewWrapper != nil)
442   Если (WebBrowserWindowPtr.IsValid())
444     Объявляет — TSharedPtr<FWebBrowserWindow> WebBrowserWindow = WebBrowserWindowPtr.Pin();
445     Вызывает WebBrowserWindow->SetTickLastFrame()
446     Если (TSharedPtr<SWindow> ParentWindow = WebBrowserWindow->GetParentWindow())
448       Объявляет — bool ShouldSet3DBrowser = ParentWindow->IsVirtualWindow();
449       Если (Is3DBrowser != ShouldSet3DBrowser)
451         Записывает в Is3DBrowser значение ShouldSet3DBrowser
452         Фрагмент с неоднозначным синтаксисом — [WebViewWrapper set3D : Is3DBrowser]
452         Операция — ;
459   Если (!bAcquiredInitialFocus && !Is3DBrowser && InKeyWindow())
461     Вызывает FSlateApplication::Get().SetKeyboardFocus(SharedThis(this), EFocusCause::SetDirectly)
462     Вызывает FSlateApplication::Get().ReleaseAllPointerCapture()
463     Записывает в bAcquiredInitialFocus значение true
466   Объявляет — FVector2D Position = AllottedGeometry.GetAccumulatedRenderTransform().GetTranslation();
467   Объявляет — FVector2D Size = TransformVector(AllottedGeometry.GetAccumulatedRenderTransform(), AllottedGeometry.GetLocalSize());
468   Объявляет — FSlateRect SlateRect = AllottedGeometry.GetRenderBoundingRect();
470   Вызывает UpdateFrameWithViewport(FIntPoint(static_cast<int32_t>(Size.X), static_cast<int32_t>(Size.Y)), FIntPoint(static_cast<int32_t>(Position.X), static_cast<int32_t>(Position.Y)))
472   Ветка препроцессора — #if WITH_MULTI_VIEW_SLATE_WINDOW_SUPPORT
474     Объявляет — TSharedPtr<FWebBrowserWindow> WebBrowserWindow = WebBrowserWindowPtr.Pin();
475     Если (WebBrowserWindow.IsValid())
477       Объявляет — TSharedPtr<SWindow> ParentWindow = WebBrowserWindow->GetParentWindow();
479       Если ([WebViewWrapper isReadyToAddToNativeLayer] && LastSlateLayer.IsSet() && ParentWindow.IsValid())
481         Объявляет — int32 LayerId = LastSlateLayer.GetValue();
482         Объявляет — TSharedPtr<SWindow> PastNativeLayerWindow = LastNativeLayerCreatedInWindow.Pin();
483         Объявляет — bool bWasLayerAlreadyCreated = LastNativeLayerCreated.IsSet() && LastNativeLayerCreated.GetValue() == LayerId && PastNativeLayerWindow.IsValid() && PastNativeLayerWindow == ParentWindow;
486         Если (!bWasLayerAlreadyCreated)
488           Вызывает UE_LOGF(LogAppleWebBrowser, Display, "The native layer was not created for SAppleWebBrowserWidget %p on layer %d, creating...", this, LayerId)
490           Если (LastNativeLayerCreated.IsSet() && PastNativeLayerWindow.IsValid())
492             Вызывает FSlateApplication::Get().GetRenderer()->DeleteNativeLayer(LastNativeLayerCreated.GetValue(), *PastNativeLayerWindow)
495           Вызывает FSlateApplication::Get().GetRenderer()->CreateNativeLayer(LayerId, *ParentWindow, WebViewWrapper.WebViewContainer)
496           Записывает в LastNativeLayerCreated значение LayerId
497           Записывает в LastNativeLayerCreatedInWindow значение ParentWindow
504   Ветка препроцессора — #if !PLATFORM_TVOS
505     Если ([WebViewWrapper isAllowingScreenshots] || UsingIndirectRendering())
507       Если (!bFirstScreenshotTaken && !Is3DBrowser)
512         Фрагмент с неоднозначным синтаксисом — [WebViewWrapper setUsingIndirectRendering: true]
512         Операция — ;
513         Записывает в bTakingScreenshot значение true
514         Записывает в bFirstScreenshotTaken значение true
516       Иначе
516         Если (bFirstScreenshotTaken && !Is3DBrowser && !bTakingScreenshot)
519           Завершает вызов без значения
522       Если (WebBrowserTexture.IsValid())
524         Объявляет — TSharedPtr<FWebBrowserTextureSample, ESPMode::ThreadSafe> WebBrowserTextureSample;
525         Вызывает WebBrowserTextureSamplesQueue->Peek(WebBrowserTextureSample)
527         Вызывает WebBrowserTexture->TickResource(WebBrowserTextureSample)
530       Если (WebBrowserTexture.IsValid())
532         Объявляет — TSharedPtr<FWebBrowserWindow> WebBrowserWindow = WebBrowserWindowPtr.Pin();
533         Объявляет — bool TextureWritten = false;
535         Объявляет — FIntPoint ViewportSize{WindowFrame.size.width, WindowFrame.size.height};
537         Если (Is3DBrowser)
541           Записывает в ViewportSize значение WebBrowserWindow->GetViewportSize()
543           Если (TSharedPtr<SWindow> ParentWindow = WebBrowserWindow->GetParentWindow())
545             Объявляет — FVector2f WindowSize = ParentWindow->GetSizeInScreen();
546             Записывает в ViewportSize.X значение static_cast<int32>(WindowSize.X)
547             Записывает в ViewportSize.Y значение static_cast<int32>(WindowSize.Y)
548             Ветка препроцессора — #if !PLATFORM_MAC
550               Вызывает dispatch_async(dispatch_get_main_queue(), ^ { FIntPoint ScaledViewportSize = ViewportSize; CGFloat ScreenScale = [WebViewWrapper getScreenScale]; ScaledViewportSize.X *= ScreenScale; ScaledViewportSize.Y *= ScreenScale; WriteWebBrowserTexture(WebViewWrapper, WebBrowserTexture->GetExternalTextureGuid(), ScaledViewportSize); })
559               Записывает в TextureWritten значение true
564         Если (!TextureWritten)
566           Вызывает WriteWebBrowserTexture(WebViewWrapper, WebBrowserTexture->GetExternalTextureGuid(), ViewportSize)
```

<a id="sym-1601238"></a>

## SAppleWebBrowserWidget::OnPaint

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 574 · function

```
int32 SAppleWebBrowserWidget::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 574–588

```
576 Ветка препроцессора — #if !PLATFORM_TVOS
577   Объявляет — bool bIsVisible = !WebBrowserWindowPtr.IsValid() || WebBrowserWindowPtr.Pin()->IsVisible();
579   Если (bIsVisible && UsingIndirectRendering() && WebBrowserBrush.IsValid())
581     Вызывает FSlateDrawElement::MakeBox(OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(), WebBrowserBrush.Get(), ESlateDrawEffect::None)
585 Записывает в LastSlateLayer значение LayerId
587 Возвращает LayerId
```

<a id="sym-1601239"></a>

## SAppleWebBrowserWidget::ComputeDesiredSize

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 590 · function

```
FVector2D SAppleWebBrowserWidget::ComputeDesiredSize(float) const
```

Возвращает результат FVector2D с аргументами 640, 480. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 590–593

```
592 Возвращает FVector2D(640, 480)
```

<a id="sym-1601240"></a>

## SAppleWebBrowserWidget::LoadURL

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 595 · function

```
void SAppleWebBrowserWidget::LoadURL(const FString & InNewURL)
```

AST с фрагментами · строки 595–601

```
597 Если (WebViewWrapper != nil)
599   Фрагмент с неоднозначным синтаксисом — [WebViewWrapper loadurl : [NSURL URLWithString : [NSString stringWithUTF8String : TCHAR_TO_UTF8(*InNewURL)]]]
599   Операция — ;
```

<a id="sym-1601241"></a>

## SAppleWebBrowserWidget::LoadString

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 603 · function

```
void SAppleWebBrowserWidget::LoadString(const FString & InContents,const FString & InDummyURL)
```

AST с фрагментами · строки 603–609

```
605 Если (WebViewWrapper != nil)
607   Фрагмент с неоднозначным синтаксисом — [WebViewWrapper loadstring : [NSString stringWithUTF8String : TCHAR_TO_UTF8(*InContents)]
607   Операция — dummyurl : [NSURL URLWithString : [NSString stringWithUTF8String : TCHAR_TO_UTF8(*InDummyURL)]]];
```

<a id="sym-1601242"></a>

## SAppleWebBrowserWidget::StopLoad

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 611 · function

```
void SAppleWebBrowserWidget::StopLoad()
```

AST с фрагментами · строки 611–617

```
613 Если (WebViewWrapper != nil)
615   Фрагмент с неоднозначным синтаксисом — [WebViewWrapper stopLoading]
615   Операция — ;
```

<a id="sym-1601243"></a>

## SAppleWebBrowserWidget::Reload

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 619 · function

```
void SAppleWebBrowserWidget::Reload()
```

AST с фрагментами · строки 619–625

```
621 Если (WebViewWrapper != nil)
623   Фрагмент с неоднозначным синтаксисом — [WebViewWrapper reload]
623   Операция — ;
```

<a id="sym-1601244"></a>

## SAppleWebBrowserWidget::Close

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 627 · function

```
void SAppleWebBrowserWidget::Close()
```

AST с фрагментами · строки 627–673

```
629 Если (LastNativeLayerCreated.IsSet())
631   Объявляет — TSharedPtr<SWindow> NativeLayerWindow = LastNativeLayerCreatedInWindow.Pin();
633   Если (NativeLayerWindow.IsValid())
635     Вызывает FSlateApplication::Get().GetRenderer()->DeleteNativeLayer(LastNativeLayerCreated.GetValue(), *NativeLayerWindow)
639   Вызывает LastNativeLayerCreated.Reset()
642 Ветка препроцессора — #if !PLATFORM_TVOS
643   Вызывает FCoreDelegates::OnSafeFrameChangedEvent.Remove(OnSafeFrameChangedEventHandle)
645 Если (WebViewWrapper != nil)
647   Фрагмент с неоднозначным синтаксисом — [WebViewWrapper close]; [WebViewWrapper release]
648   Операция — ;
649   Записывает в WebViewWrapper значение nil
651 Вызывает WebBrowserWindowPtr.Reset()
653 Ветка препроцессора — #if !PLATFORM_TVOS
654   Операция — delete TextureSamplePool
655   Записывает в TextureSamplePool значение nullptr
657   Вызывает WebBrowserTextureSamplesQueue->RequestFlush()
658   Если (WebBrowserBrush.IsValid())
660     Вызывает WebBrowserBrush->SetResourceObject(nullptr)
662   Если (WebBrowserMaterial.IsValid())
664     Вызывает WebBrowserMaterial->RemoveFromRoot()
665     Записывает в WebBrowserMaterial значение nullptr
667   Если (WebBrowserTexture.IsValid())
669     Вызывает WebBrowserTexture->RemoveFromRoot()
670     Записывает в WebBrowserTexture значение nullptr
```

<a id="sym-1601245"></a>

## SAppleWebBrowserWidget::ShowFloatingCloseButton

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 675 · function

```
void SAppleWebBrowserWidget::ShowFloatingCloseButton(bool bShow,bool bDraggable)
```

AST с фрагментами · строки 675–681

```
677 Если (WebViewWrapper != nil)
679   Фрагмент с неоднозначным синтаксисом — [WebViewWrapper showFloatingCloseButton: bShow setDraggable: bDraggable]
679   Операция — ;
```

<a id="sym-1601246"></a>

## SAppleWebBrowserWidget::GoBack

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 683 · function

```
void SAppleWebBrowserWidget::GoBack()
```

AST с фрагментами · строки 683–689

```
685 Если (WebViewWrapper != nil)
687   Фрагмент с неоднозначным синтаксисом — [WebViewWrapper goBack]
687   Операция — ;
```

<a id="sym-1601247"></a>

## SAppleWebBrowserWidget::GoForward

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 691 · function

```
void SAppleWebBrowserWidget::GoForward()
```

AST с фрагментами · строки 691–697

```
693 Если (WebViewWrapper != nil)
695   Фрагмент с неоднозначным синтаксисом — [WebViewWrapper goForward]
695   Операция — ;
```

<a id="sym-1601248"></a>

## SAppleWebBrowserWidget::CanGoBack

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 700 · function

```
bool SAppleWebBrowserWidget::CanGoBack()
```

AST с фрагментами · строки 700–707

```
702 Если (WebViewWrapper != nil)
704   Возвращает [WebViewWrapper canGoBack]
706 Возвращает false
```

<a id="sym-1601249"></a>

## SAppleWebBrowserWidget::CanGoForward

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 709 · function

```
bool SAppleWebBrowserWidget::CanGoForward()
```

AST с фрагментами · строки 709–716

```
711 Если (WebViewWrapper != nil)
713   Возвращает [WebViewWrapper canGoForward]
715 Возвращает false
```

<a id="sym-1601250"></a>

## SAppleWebBrowserWidget::SetWebBrowserVisibility

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 718 · function

```
void SAppleWebBrowserWidget::SetWebBrowserVisibility(bool InIsVisible)
```

AST с фрагментами · строки 718–726

```
720 Если (WebViewWrapper != nil)
722   Вызывает UE_LOGF(LogAppleWebBrowser, Warning, "SetWebBrowserVisibility %d!", InIsVisible)
724   Фрагмент с неоднозначным синтаксисом — [WebViewWrapper setVisibility : InIsVisible]
724   Операция — ;
```

<a id="sym-1601251"></a>

## SAppleWebBrowserWidget::HandleOnBeforePopup

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 728 · function

```
bool SAppleWebBrowserWidget::HandleOnBeforePopup(const FString & UrlStr,const FString & FrameName)
```

AST · строки 728–736

```
730 Объявляет — TSharedPtr<FWebBrowserWindow> BrowserWindow = WebBrowserWindowPtr.Pin();
731 Если (BrowserWindow.IsValid() && BrowserWindow->OnBeforePopup().IsBound())
733   Возвращает BrowserWindow->OnBeforePopup().Execute(UrlStr, FrameName)
735 Возвращает false
```

<a id="sym-1601252"></a>

## SAppleWebBrowserWidget::HandleShouldOverrideUrlLoading

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 738 · function

```
bool SAppleWebBrowserWidget::HandleShouldOverrideUrlLoading(const FString & Url)
```

AST с фрагментами · строки 738–767

```
741 Если (WebBrowserWindowPtr.IsValid() && !Url.Equals(TEXT("about:blank")) && !Url.Equals(TEXT("about:srcdoc")))
744   Объявляет — NSString* UrlString = [NSString stringWithUTF8String : TCHAR_TO_UTF8(*Url)];
745   Объявляет — TWeakPtr<FWebBrowserWindow> AsyncWebBrowserWindowPtr = WebBrowserWindowPtr;
748   Фрагмент с неоднозначным синтаксисом — [FAppleAsyncTask CreateTaskWithBlock : ^
748   Вложенное определение — bool(void)
764   Фрагмент с неоднозначным синтаксисом — ]
764   Операция — ;
766 Возвращает true
```

<a id="sym-1601253"></a>

## SAppleWebBrowserWidget::HandleReceivedTitle

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 769 · function

```
void SAppleWebBrowserWidget::HandleReceivedTitle(const FString & Title)
```

AST · строки 769–779

```
771 Если (WebBrowserWindowPtr.IsValid())
773   Объявляет — TSharedPtr<FWebBrowserWindow> BrowserWindow = WebBrowserWindowPtr.Pin();
774   Если (BrowserWindow.IsValid() && !BrowserWindow->GetTitle().Equals(Title))
776     Вызывает BrowserWindow->SetTitle(Title)
```

<a id="sym-1601254"></a>

## SAppleWebBrowserWidget::ProcessScriptMessage

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 781 · function

```
void SAppleWebBrowserWidget::ProcessScriptMessage(const FString & InMessage)
```

AST с фрагментами · строки 781–814

```
783 Если (WebBrowserWindowPtr.IsValid())
785   Объявляет — FString Message = InMessage;
786   Объявляет — TWeakPtr<FWebBrowserWindow> AsyncWebBrowserWindowPtr = WebBrowserWindowPtr;
788   Фрагмент с неоднозначным синтаксисом — [FAppleAsyncTask CreateTaskWithBlock : ^
788   Вложенное определение — bool(void)
812   Фрагмент с неоднозначным синтаксисом — ]
812   Операция — ;
```

<a id="sym-1601255"></a>

## SAppleWebBrowserWidget::HandlePageLoad

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 816 · function

```
void SAppleWebBrowserWidget::HandlePageLoad(const FString & InCurrentUrl,bool bIsLoading)
```

AST · строки 816–826

```
818 Если (WebBrowserWindowPtr.IsValid())
820   Объявляет — TSharedPtr<FWebBrowserWindow> BrowserWindow = WebBrowserWindowPtr.Pin();
821   Если (BrowserWindow.IsValid())
823     Вызывает BrowserWindow->NotifyDocumentLoadingStateChange(InCurrentUrl, bIsLoading)
```

<a id="sym-1601256"></a>

## SAppleWebBrowserWidget::HandleReceivedError

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 828 · function

```
void SAppleWebBrowserWidget::HandleReceivedError(int ErrorCode,const FString & InCurrentUrl)
```

AST · строки 828–838

```
830 Если (WebBrowserWindowPtr.IsValid())
832   Объявляет — TSharedPtr<FWebBrowserWindow> BrowserWindow = WebBrowserWindowPtr.Pin();
833   Если (BrowserWindow.IsValid())
835     Вызывает BrowserWindow->NotifyDocumentError(InCurrentUrl, ErrorCode)
```

<a id="sym-1601257"></a>

## SAppleWebBrowserWidget::ExecuteJavascript

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 840 · function

```
void SAppleWebBrowserWidget::ExecuteJavascript(const FString & Script)
```

AST с фрагментами · строки 840–846

```
842 Если (WebViewWrapper != nil)
844   Фрагмент с неоднозначным синтаксисом — [WebViewWrapper executejavascript : [NSString stringWithUTF8String : TCHAR_TO_UTF8(*Script)]]
844   Операция — ;
```

<a id="sym-1601258"></a>

## SAppleWebBrowserWidget::FloatingCloseButtonPressed

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 848 · function

```
void SAppleWebBrowserWidget::FloatingCloseButtonPressed()
```

AST с фрагментами · строки 848–865

```
850 Если (WebBrowserWindowPtr.IsValid())
852   Объявляет — TWeakPtr<FWebBrowserWindow> AsyncWebBrowserWindowPtr = WebBrowserWindowPtr;
854   Ветка препроцессора — #if !PLATFORM_MAC
855     Фрагмент с неоднозначным синтаксисом — [FAppleAsyncTask CreateTaskWithBlock : ^
855     Вложенное определение — bool(void)
862     Фрагмент с неоднозначным синтаксисом — ]
862     Операция — ;
```

<a id="sym-1601259"></a>

## SAppleWebBrowserWidget::LeaveDeadWindow

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 867 · function

```
void SAppleWebBrowserWidget::LeaveDeadWindow()
```

AST с фрагментами · строки 867–873

```
869 Если (WebViewWrapper != nil)
871   Фрагмент с неоднозначным синтаксисом — [WebViewWrapper leaveDeadWindow]
871   Операция — ;
```

<a id="sym-1601260"></a>

## SAppleWebBrowserWidget::OnFocus

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 875 · function

```
void SAppleWebBrowserWidget::OnFocus(bool SetFocus)
```

AST · строки 875–899

```
877 Если (SetFocus && !Is3D())
879   Если (IsInGameThread())
881     Вызывает FSlateApplication::Get().ReleaseAllPointerCapture()
883   Иначе
885     Объявляет — FGraphEventRef PointerReleaseEvent = FFunctionGraphTask::CreateAndDispatchWhenReady([]() { FSlateApplication::Get().ReleaseAllPointerCapture(); }, TStatId(), nullptr, ENamedThreads::GameThread);
888     Вызывает FTaskGraphInterface::Get().WaitUntilTaskCompletes(PointerReleaseEvent)
891 Иначе
891   Если (!FSlateApplication::Get().IsActive() && bFocused)
895     Записывает в bAcquiredInitialFocus значение false
898 Записывает в bFocused значение SetFocus
```

<a id="sym-1601261"></a>

## SAppleWebBrowserWidget::OnFocus::__anonaf74bf1e0402

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 885 · function

```
SAppleWebBrowserWidget::OnFocus::__anonaf74bf1e0402()
```

Лямбда AST · строки 885–887

```
885 Захват лямбды — []
886 Вызывает FSlateApplication::Get().ReleaseAllPointerCapture()
```

<a id="sym-1601262"></a>

## SAppleWebBrowserWidget::Is3D

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 901 · function

```
bool SAppleWebBrowserWidget::Is3D() const
```

AST · строки 901–904

```
903 Возвращает Is3DBrowser
```

<a id="sym-1601263"></a>

## SAppleWebBrowserWidget::InKeyWindow

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 906 · function

```
bool SAppleWebBrowserWidget::InKeyWindow()
```

AST с фрагментами · строки 906–909

```
908 Возвращает WebViewWrapper != nil && [WebViewWrapper inKeyWindow]
```

<a id="sym-1601264"></a>

## SAppleWebBrowserWidget::ProcessCommandBindings

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 911 · function

```
bool SAppleWebBrowserWidget::ProcessCommandBindings(const FKeyEvent & InKeyEvent)
```

AST с фрагментами · строки 911–914

```
913 Возвращает WebViewWrapper != nil && [WebViewWrapper isVisible] && UICommandList->ProcessCommandBindings(InKeyEvent)
```

<a id="sym-1601265"></a>

## SAppleWebBrowserWidget::~SAppleWebBrowserWidget

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 916 · function

```
SAppleWebBrowserWidget::~SAppleWebBrowserWidget()
```

Передаёт управление Close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 916–919

```
918 Вызывает Close()
```

<a id="sym-1601266"></a>

## dispatch_get_main_queue

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 1007 · prototype

```
dispatch_async (,^{ self.WebViewContainer = ; [self.WebViewContainer setOpaque : NO]; [self.WebViewContainer setBackgroundColor : [UIColor clearColor]]; WKWebViewConfiguration* theConfiguration = ; self.UserContentController = ; theConfiguration.websiteDataStore = [WKWebsiteDataStore dataStoreForIdentifier: FAppleCookieManager::CookieManagerIdentifier]; [theConfiguration.preferences setValue:@YES forKey:@"allowFileAccessFromFileURLs"]; [theConfiguration.preferences setValue:@YES forKey:@"developerExtrasEnabled"]; NSString* MessageHandlerName = [NSString stringWithFString : FMobileJSScripting::JSMessageHandler]; [self.UserContentController addScriptMessageHandler:self name: MessageHandlerName]; theConfiguration.applicationNameForUserAgent = UserAgentApplication; theConfiguration.userContentController = self.UserContentController; self.WebView = ; self.WebView.inspectable = Inspectable; [self.WebViewContainer addSubview : WebView]; self.WebView.navigationDelegate = self; self.WebView.UIDelegate = self; self.WebView.scrollView.bounces = NO; if (InUseTransparency) { [self.WebView setOpaque : NO]; [self.WebView setBackgroundColor : [UIColor clearColor]]; } else { [self.WebView setOpaque : YES]; } if (bEnableFloatingCloseButton) { CloseButton = MakeCloseButton(); [self.WebView addSubview : CloseButton]; CloseButton.TapHandler = [^ { if(WebBrowserWidget != nil) { WebBrowserWidget->FloatingCloseButtonPressed(); } } copy]; } [theConfiguration release]; [self setDefaultVisibility]; }) dispatch_get_main_queue()
```

Реализация для этой записи пока не установлена.

<a id="sym-1601267"></a>

## dispatch_get_main_queue

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 1085 · prototype

```
dispatch_async (,^{ if (CloseButton) { [CloseButton setupLayout]; } }) dispatch_get_main_queue()
```

Реализация для этой записи пока не установлена.

<a id="sym-1601268"></a>

## dispatch_get_main_queue

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 1148 · prototype

```
dispatch_async (,^{ [self cleanup]; }) dispatch_get_main_queue()
```

Реализация для этой записи пока не установлена.

<a id="sym-1601269"></a>

## dispatch_get_main_queue

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 1157 · prototype

```
dispatch_async (,^{ if (CloseButton) { [CloseButton showButton:bShow setDraggable: bDraggable]; } else { UE_LOGF(LogAppleWebBrowser, Warning, "[PlatformWebBrowser]: Close button not enabled in config. Add config for Engine:[Browser]bEnableFloatingCloseButton=true"); } }) dispatch_get_main_queue()
```

Реализация для этой записи пока не установлена.

<a id="sym-1601270"></a>

## __anonaf74bf1e0502

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 1218 · function

```
__anonaf74bf1e0502()
```

Лямбда AST · строки 1218–1235

```
1217 Захват лямбды — [self]
1219 Если (const TSharedPtr<SWindow> ActiveWindow = FSlateApplication::Get().GetActiveTopLevelWindow())
1221   Объявляет — FMacWindow* MacGameWindow = static_cast<FMacWindow*>(ActiveWindow->GetNativeWindow().Get());
1223   Если (MacGameWindow != nullptr)
1225     Объявляет — FCocoaWindow* GameCocoaWindow = MacGameWindow->GetWindowHandle();
1227     Записывает в Current3DWindow значение ActiveWindow
1228     Записывает в self.GameWindowView значение GameCocoaWindow.openGLView
1231 Иначе
1233   Записывает в bNeedsAddToView значение true
```

<a id="sym-1601271"></a>

## dispatch_get_main_queue

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 1197 · prototype

```
dispatch_async (,^{ if (self.WebView != nil) { self.WebView.inspectable = Inspectable; if(Is3DBrowser) { if(bNeedsAddToView || !Current3DWindow.IsValid()) { self.WebViewContainer.alphaValue = 0.0; bNeedsAddToView = false; AsyncTask(ENamedThreads::Type::GameThread, [self]() {} ); } else if(GameWindowView != nil) { [self.GameWindowView addSubview : WebViewContainer]; self.GameWindowView = nil; } } else { self.WebViewContainer.frame = self.DesiredFrame; self.WebView.frame = WebViewContainer.bounds; } if (bNeedsAddToView) { [self.WebViewContainer setOpaque : NO]; [self.WebViewContainer setBackgroundColor : [UIColor clearColor]]; ; if (CloseButton != nil) { [CloseButton setupLayout]; } bNeedsAddToView = false; bReadyToAddToNativeLayer = true; } else { if (NextContent != nil) { [self.WebView loadHTMLString : NextContent baseURL : NextURL]; NextContent = nil; NextURL = nil; } else if (NextURL != nil) { NSURLRequest *nsrequest = [NSURLRequest requestWithURL : NextURL]; [self.WebView loadRequest : nsrequest]; NextURL = nil; } } } }) dispatch_get_main_queue()
```

Реализация для этой записи пока не установлена.

<a id="sym-1601272"></a>

## dispatch_get_main_queue

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 1323 · prototype

```
dispatch_async (,^{ const char* InJavaScriptCString = [InJavaScript UTF8String]; FString InJavaScriptFString = FString(InJavaScriptCString); [self.WebView evaluateJavaScript : InJavaScript completionHandler : ^(id Object, NSError* Error) { if(Error != nil) { const char *domainString = [Error.domain UTF8String]; } }]; }) dispatch_get_main_queue()
```

Реализация для этой записи пока не установлена.

<a id="sym-1601273"></a>

## dispatch_get_main_queue

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 1345 · prototype

```
dispatch_async (,^{ self.NextURL = InURL; }) dispatch_get_main_queue()
```

Реализация для этой записи пока не установлена.

<a id="sym-1601274"></a>

## dispatch_get_main_queue

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 1353 · prototype

```
dispatch_async (,^{ self.NextContent = InString; self.NextURL = InURL; }) dispatch_get_main_queue()
```

Реализация для этой записи пока не установлена.

<a id="sym-1601275"></a>

## dispatch_get_main_queue

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 1372 · prototype

```
dispatch_async (,^{ if (Is3DBrowser != InIs3DBrowser) { Is3DBrowser = InIs3DBrowser; [self setDefaultVisibility]; } }) dispatch_get_main_queue()
```

Реализация для этой записи пока не установлена.

<a id="sym-1601276"></a>

## dispatch_get_main_queue

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 1397 · prototype

```
dispatch_async (,^{ if (Is3DBrowser) { [self.WebViewContainer setHidden : YES]; } else { [self.WebViewContainer setHidden : NO]; } }) dispatch_get_main_queue()
```

Реализация для этой записи пока не установлена.

<a id="sym-1601277"></a>

## dispatch_get_main_queue

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 1414 · prototype

```
dispatch_async (,^{ if (InIsVisible) { [self setDefaultVisibility]; } else { [self.WebViewContainer setHidden : YES]; } }) dispatch_get_main_queue()
```

Реализация для этой записи пока не установлена.

<a id="sym-1601278"></a>

## dispatch_get_main_queue

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 1440 · prototype

```
dispatch_async (,^{ [self.WebView stopLoading]; }) dispatch_get_main_queue()
```

Реализация для этой записи пока не установлена.

<a id="sym-1601279"></a>

## dispatch_get_main_queue

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 1455 · prototype

```
dispatch_async (,^{ [self.WebView reload]; }) dispatch_get_main_queue()
```

Реализация для этой записи пока не установлена.

<a id="sym-1601280"></a>

## dispatch_get_main_queue

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 1465 · prototype

```
dispatch_async (,^{ [self.WebView goBack]; }) dispatch_get_main_queue()
```

Реализация для этой записи пока не установлена.

<a id="sym-1601281"></a>

## dispatch_get_main_queue

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 1475 · prototype

```
dispatch_async (,^{ [self.WebView goForward]; }) dispatch_get_main_queue()
```

Реализация для этой записи пока не установлена.

<a id="sym-1601282"></a>

## synchronized

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 1523 · function

```
synchronized(self)
```

AST с фрагментами · строки 1523–1528

```
1525 Объявляет — id<MTLTexture> ptrToMetalTexture = (id<MTLTexture>)ptr;
1527 Фрагмент с неоднозначным синтаксисом — [self updateWebViewMetalTexture : ptrToMetalTexture]
1527 Операция — ;
```

<a id="sym-1601283"></a>

## CGColorSpaceRelease

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 1594 · prototype

```
CGColorSpaceRelease(ColorSpace)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 69](symbols-1602.md#sym-1601468)

<a id="sym-1601284"></a>

## CGContextRelease

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 1595 · prototype

```
CGContextRelease(WebViewContext)
```

Реализация для этой записи пока не установлена.

<a id="sym-1601285"></a>

## dispatch_get_main_queue

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 1603 · prototype

```
dispatch_sync (,^{ @autoreleasepool { WKSnapshotConfiguration *SnapshotConfig = ; NSUInteger TextureWidth = [texture width]; NSUInteger TextureHeight = [texture height]; NSUInteger Width = TextureWidth; NSUInteger Height = TextureHeight; if(Is3DBrowser) { WebView.frame = CGRectMake(0, 0, Width, Height); } SnapshotConfig.rect = CGRectMake(0, 0, WebView.bounds.size.width, WebView.bounds.size.height); [WebView takeSnapshotWithConfiguration : SnapshotConfig completionHandler : ^ void(NSImage *Image, NSError *Error) { if(Error != nil) { UE_LOGF(LogAppleWebBrowser, Error, "takeSnapshotWithConfiguration errored with NSError %lld!", Error.code); } else if(Is3DBrowser) { [self replaceMetalTexture: texture fromImage: Image]; } else if(bAllowScreenshots) { if(LastWebViewScreenshot != nil) { [LastWebViewScreenshot release]; } LastWebViewScreenshot = Image; [LastWebViewScreenshot retain]; } Image = nil; [SnapshotConfig release]; if(!Is3DBrowser && [self isUsingIndirectRendering]) { dispatch_semaphore_signal(semaphore); } }]; } }) dispatch_get_main_queue()
```

Реализация для этой записи пока не установлена.

<a id="sym-1601286"></a>

## dispatch_semaphore_wait

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 1681 · prototype

```
dispatch_semaphore_wait(semaphore,DISPATCH_TIME_FOREVER)
```

Комментарий исходника

```
Wait on the render thread for the screenshot to complete on the main thread.
Afterwards, we wait to copy that screenshot over to the metal texture to
make this one synchronous operation. This makes Slate screenshotting work as
expected without needing a WebKit screenshot from a previous frame.
```

<a id="sym-1601287"></a>

## dispatch_get_main_queue

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 1683 · prototype

```
dispatch_sync (,^{ check(bAllowScreenshots); [self replaceMetalTexture: texture fromImage: LastWebViewScreenshot]; }) dispatch_get_main_queue()
```

Реализация для этой записи пока не установлена.

<a id="sym-1601288"></a>

## UrlStr

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 1720 · prototype

```
FString UrlStr()
```

Реализация для этой записи пока не установлена.

<a id="sym-1601289"></a>

## UrlStr

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 1738 · prototype

```
FString UrlStr()
```

Реализация для этой записи пока не установлена.

<a id="sym-1601290"></a>

## InDecisionHandler

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 1745 · prototype

```
InDecisionHandler(WKNavigationActionPolicyCancel)
```

Комментарий исходника

```
Launched the URL in external browser, don't open the link here too
```

<a id="sym-1601291"></a>

## InDecisionHandler

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 1751 · prototype

```
InDecisionHandler(WKNavigationActionPolicyAllow)
```

Реализация для этой записи пока не установлена.

<a id="sym-1601292"></a>

## InDecisionHandler

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 1757 · prototype

```
InDecisionHandler(WKNavigationActionPolicyCancel)
```

Реализация для этой записи пока не установлена.

<a id="sym-1601293"></a>

## FWebBrowserWindow::FWebBrowserWindow

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 1839 · function

```
FWebBrowserWindow::FWebBrowserWindow(FString InUrl,TOptional<FString> InContentsToLoad,bool InShowErrorMessage,bool InThumbMouseButtonNavigation,bool InUseTransparency,bool bInJSBindingToLoweringEnabled,FString InUserAgentApplication,bool bMobileJSReturnInDict)
```

AST · строки 1839–1856

```
1840 Инициализирует — : CurrentUrl(MoveTemp(InUrl)) , UserAgentApplication(MoveTemp(InUserAgentApplication)) , ContentsToLoad(MoveTemp(InContentsToLoad)) , bUseTransparency(InUseTransparency) , DocumentState(EWebBrowserDocumentState::NoDocument) , ErrorCode(0) , WindowSize(FIntPoint(500, 500)) , bIsDisabled(false) , bIsVisible(true) , bTickedLastFrame(true)
1851 Объявляет — bool bInjectJSOnPageStarted = false;
1852 Вызывает GConfig->GetBool(TEXT("Browser"), TEXT("bInjectJSOnPageStarted"), bInjectJSOnPageStarted, GEngineIni)
1854 Записывает в Scripting значение MakeShared<FMobileJSScripting>(bInJSBindingToLoweringEnabled, bInjectJSOnPageStarted, bMobileJSReturnInDict)
1855 Записывает в WebView3DInput значение MakeShared<FWebView3DInputHandler>()
```

<a id="sym-1601294"></a>

## FWebBrowserWindow::~FWebBrowserWindow

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 1858 · function

```
FWebBrowserWindow::~FWebBrowserWindow()
```

Передаёт управление CloseBrowser с аргументами true, false. Сам вызов записан как отдельная инструкция.

AST · строки 1858–1861

```
1860 Вызывает CloseBrowser(true, false)
```

<a id="sym-1601295"></a>

## FWebBrowserWindow::LoadURL

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 1863 · function

```
void FWebBrowserWindow::LoadURL(FString NewURL)
```

Передаёт управление BrowserWidget->LoadURL с аргументами NewURL. Сам вызов записан как отдельная инструкция.

AST · строки 1863–1866

```
1865 Вызывает BrowserWidget->LoadURL(NewURL)
```

<a id="sym-1601296"></a>

## FWebBrowserWindow::LoadString

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 1868 · function

```
void FWebBrowserWindow::LoadString(FString Contents,FString DummyURL)
```

Передаёт управление BrowserWidget->LoadString с аргументами Contents, DummyURL. Сам вызов записан как отдельная инструкция.

AST · строки 1868–1871

```
1870 Вызывает BrowserWidget->LoadString(Contents, DummyURL)
```

<a id="sym-1601297"></a>

## FWebBrowserWindow::GetWebBrowserRenderTransform

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 1873 · function

```
TOptional<FSlateRenderTransform> FWebBrowserWindow::GetWebBrowserRenderTransform() const
```

Возвращает результат FSlateRenderTransform без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1873–1876

```
1875 Возвращает FSlateRenderTransform()
```

<a id="sym-1601298"></a>

## FWebBrowserWindow::CreateWidget

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 1878 · function

```
TSharedRef<SViewport> FWebBrowserWindow::CreateWidget()
```

AST · строки 1878–1893

```
1880 Объявляет — TSharedRef<SAppleWebBrowserWidget> BrowserWidgetRef = SNew(SAppleWebBrowserWidget) .UseTransparency(bUseTransparency) .InitialURL(CurrentUrl) .UserAgentApplication(UserAgentApplication) .WebBrowserWindow(SharedThis(this)) .RenderTransform(this, &FWebBrowserWindow::GetWebBrowserRenderTransform);
1888 Записывает в BrowserWidget значение BrowserWidgetRef
1890 Вызывает Scripting->SetWindow(SharedThis(this))
1892 Возвращает BrowserWidgetRef
```

<a id="sym-1601299"></a>

## FWebBrowserWindow::SetViewportSize

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 1895 · function

```
void FWebBrowserWindow::SetViewportSize(FIntPoint ViewportSize,FIntPoint ViewportPos)
```

AST · строки 1895–1902

```
1897 Записывает в WindowSize значение ViewportSize
1898 Если (BrowserWidget != nullptr)
1900   Вызывает BrowserWidget->UpdateFrameWithViewport(WindowSize, ViewportPos)
```

<a id="sym-1601300"></a>

## FWebBrowserWindow::GetViewportSize

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 1904 · function

```
FIntPoint FWebBrowserWindow::GetViewportSize() const
```

AST · строки 1904–1907

```
1906 Возвращает WindowSize
```

<a id="sym-1601301"></a>

## FWebBrowserWindow::GetTexture

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 1909 · function

```
FSlateShaderResource * FWebBrowserWindow::GetTexture(bool bIsPopup)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 1909–1912

```
1911 Возвращает nullptr
```

<a id="sym-1601302"></a>

## FWebBrowserWindow::IsValid

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 1914 · function

```
bool FWebBrowserWindow::IsValid() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1914–1917

```
1916 Возвращает true
```

<a id="sym-1601303"></a>

## FWebBrowserWindow::IsInitialized

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 1919 · function

```
bool FWebBrowserWindow::IsInitialized() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1919–1922

```
1921 Возвращает true
```

<a id="sym-1601304"></a>

## FWebBrowserWindow::IsClosing

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 1924 · function

```
bool FWebBrowserWindow::IsClosing() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1924–1927

```
1926 Возвращает false
```

<a id="sym-1601305"></a>

## FWebBrowserWindow::Is3D

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 1929 · function

```
bool FWebBrowserWindow::Is3D()
```

AST · строки 1929–1932

```
1931 Возвращает BrowserWidget != nil ? BrowserWidget->Is3D() : false
```

<a id="sym-1601306"></a>

## FWebBrowserWindow::GetDocumentLoadingState

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 1934 · function

```
EWebBrowserDocumentState FWebBrowserWindow::GetDocumentLoadingState() const
```

AST · строки 1934–1937

```
1936 Возвращает DocumentState
```

<a id="sym-1601307"></a>

## FWebBrowserWindow::GetTitle

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 1939 · function

```
FString FWebBrowserWindow::GetTitle() const
```

AST · строки 1939–1942

```
1941 Возвращает Title
```

<a id="sym-1601308"></a>

## FWebBrowserWindow::GetUrl

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 1944 · function

```
FString FWebBrowserWindow::GetUrl() const
```

AST · строки 1944–1947

```
1946 Возвращает CurrentUrl
```

<a id="sym-1601309"></a>

## FWebBrowserWindow::OnKeyDown

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 1949 · function

```
bool FWebBrowserWindow::OnKeyDown(const FKeyEvent & InKeyEvent)
```

AST · строки 1949–1965

```
1951 Если (Is3D())
1953   Вызывает WebView3DInput->SendKeyEventToJS(*this, "keydown", InKeyEvent)
1955 Иначе
1958   Если (!BrowserWidget.IsValid() || !BrowserWidget->ProcessCommandBindings(InKeyEvent))
1960     Вызывает RedirectNSEvent()
1964 Возвращает true
```

<a id="sym-1601310"></a>

## FWebBrowserWindow::OnKeyUp

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 1967 · function

```
bool FWebBrowserWindow::OnKeyUp(const FKeyEvent & InKeyEvent)
```

AST · строки 1967–1978

```
1969 Если (Is3D())
1971   Вызывает WebView3DInput->SendKeyEventToJS(*this, "keyup", InKeyEvent)
1973 Иначе
1975   Вызывает RedirectNSEvent()
1977 Возвращает true
```

<a id="sym-1601311"></a>

## FWebBrowserWindow::OnKeyChar

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 1980 · function

```
bool FWebBrowserWindow::OnKeyChar(const FCharacterEvent & InCharacterEvent)
```

AST · строки 1980–1987

```
1982 Если (Is3D())
1984   Вызывает WebView3DInput->SendCharEventToJS(*this, InCharacterEvent)
1986 Возвращает true
```

<a id="sym-1601312"></a>

## FWebBrowserWindow::RedirectNSEvent

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 1989 · function

```
void FWebBrowserWindow::RedirectNSEvent()
```

AST · строки 1989–2001

```
1992 Ветка препроцессора — #if PLATFORM_MAC
1993   Если (const TSharedPtr<GenericApplication> Application = FSlateApplication::Get().GetPlatformApplication())
1995     Если (BrowserWidget != nullptr && BrowserWidget->InKeyWindow())
1997       Вызывает static_cast<FMacApplication*>(Application.Get())->ResendLastEvent()
```

<a id="sym-1601313"></a>

## FWebBrowserWindow::OnMouseButtonDown

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 2003 · function

```
FReply FWebBrowserWindow::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent,bool bIsPopup)
```

AST · строки 2003–2011

```
2005 Если (Is3D())
2007   Вызывает WebView3DInput->SendMouseEventToJS(*this, "down", MouseEvent)
2010 Возвращает FReply::Handled().ReleaseMouseCapture().ReleaseMouseLock()
```

<a id="sym-1601314"></a>

## FWebBrowserWindow::OnMouseButtonUp

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 2013 · function

```
FReply FWebBrowserWindow::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent,bool bIsPopup)
```

AST · строки 2013–2022

```
2015 Если (Is3D())
2017   Вызывает WebView3DInput->SendMouseEventToJS(*this, "up", MouseEvent)
2018   Вызывает WebView3DInput->SendMouseEventToJS(*this, "click", MouseEvent)
2021 Возвращает FReply::Handled().ReleaseMouseCapture().ReleaseMouseLock()
```

<a id="sym-1601315"></a>

## FWebBrowserWindow::OnMouseButtonDoubleClick

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 2024 · function

```
FReply FWebBrowserWindow::OnMouseButtonDoubleClick(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent,bool bIsPopup)
```

AST · строки 2024–2032

```
2026 Если (Is3D())
2028   Вызывает WebView3DInput->SendMouseEventToJS(*this, "dblclick", MouseEvent)
2031 Возвращает FReply::Handled().ReleaseMouseCapture().ReleaseMouseLock()
```

<a id="sym-1601316"></a>

## FWebBrowserWindow::OnMouseMove

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 2034 · function

```
FReply FWebBrowserWindow::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent,bool bIsPopup)
```

AST · строки 2034–2042

```
2036 Если (Is3D())
2038   Вызывает WebView3DInput->SendMouseEventToJS(*this, "move", MouseEvent)
2041 Возвращает FReply::Handled().ReleaseMouseCapture().ReleaseMouseLock()
```

<a id="sym-1601317"></a>

## FWebBrowserWindow::OnMouseLeave

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 2044 · function

```
void FWebBrowserWindow::OnMouseLeave(const FPointerEvent & MouseEvent)
```

AST · строки 2044–2046

```
2045 Пустое тело функции.
```

<a id="sym-1601318"></a>

## FWebBrowserWindow::SetSupportsMouseWheel

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 2048 · function

```
void FWebBrowserWindow::SetSupportsMouseWheel(bool bValue)
```

AST · строки 2048–2051

```
2049 Пустое тело функции.
```

<a id="sym-1601319"></a>

## FWebBrowserWindow::GetSupportsMouseWheel

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 2053 · function

```
bool FWebBrowserWindow::GetSupportsMouseWheel() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2053–2056

```
2055 Возвращает false
```

<a id="sym-1601320"></a>

## FWebBrowserWindow::OnMouseWheel

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 2058 · function

```
FReply FWebBrowserWindow::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent,bool bIsPopup)
```

AST · строки 2058–2066

```
2060 Если (Is3D())
2062   Вызывает WebView3DInput->SendMouseEventToJS(*this, "wheel", MouseEvent)
2065 Возвращает FReply::Handled()
```

<a id="sym-1601321"></a>

## FWebBrowserWindow::OnTouchGesture

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 2068 · function

```
FReply FWebBrowserWindow::OnTouchGesture(const FGeometry & MyGeometry,const FPointerEvent & GestureEvent,bool bIsPopup)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2068–2071

```
2070 Возвращает FReply::Unhandled()
```

<a id="sym-1601322"></a>

## FWebBrowserWindow::OnFocus

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 2074 · function

```
void FWebBrowserWindow::OnFocus(bool SetFocus,bool bIsPopup)
```

AST · строки 2074–2080

```
2076 Если (BrowserWidget != nullptr)
2078   Вызывает BrowserWidget->OnFocus(SetFocus)
```

<a id="sym-1601323"></a>

## FWebBrowserWindow::OnCaptureLost

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 2082 · function

```
void FWebBrowserWindow::OnCaptureLost()
```

AST · строки 2082–2084

```
2083 Пустое тело функции.
```

<a id="sym-1601324"></a>

## FWebBrowserWindow::CanGoBack

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 2086 · function

```
bool FWebBrowserWindow::CanGoBack() const
```

Возвращает результат BrowserWidget->CanGoBack без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2086–2089

```
2088 Возвращает BrowserWidget->CanGoBack()
```

<a id="sym-1601325"></a>

## FWebBrowserWindow::GoBack

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 2091 · function

```
void FWebBrowserWindow::GoBack()
```

Передаёт управление BrowserWidget->GoBack без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2091–2094

```
2093 Вызывает BrowserWidget->GoBack()
```

<a id="sym-1601326"></a>

## FWebBrowserWindow::CanGoForward

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 2096 · function

```
bool FWebBrowserWindow::CanGoForward() const
```

Возвращает результат BrowserWidget->CanGoForward без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2096–2099

```
2098 Возвращает BrowserWidget->CanGoForward()
```

<a id="sym-1601327"></a>

## FWebBrowserWindow::GoForward

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 2101 · function

```
void FWebBrowserWindow::GoForward()
```

Передаёт управление BrowserWidget->GoForward без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2101–2104

```
2103 Вызывает BrowserWidget->GoForward()
```

<a id="sym-1601328"></a>

## FWebBrowserWindow::IsLoading

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 2106 · function

```
bool FWebBrowserWindow::IsLoading() const
```

Результат определяет оператор != для левого операнда DocumentState и правого операнда EWebBrowserDocumentState::Loading.

AST · строки 2106–2109

```
2108 Возвращает DocumentState != EWebBrowserDocumentState::Loading
```

<a id="sym-1601329"></a>

## FWebBrowserWindow::Reload

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 2111 · function

```
void FWebBrowserWindow::Reload()
```

Передаёт управление BrowserWidget->Reload без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2111–2114

```
2113 Вызывает BrowserWidget->Reload()
```

<a id="sym-1601330"></a>

## FWebBrowserWindow::StopLoad

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 2116 · function

```
void FWebBrowserWindow::StopLoad()
```

Передаёт управление BrowserWidget->StopLoad без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2116–2119

```
2118 Вызывает BrowserWidget->StopLoad()
```

<a id="sym-1601331"></a>

## FWebBrowserWindow::GetSource

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 2121 · function

```
void FWebBrowserWindow::GetSource(TFunction<void (const FString &)> Callback) const
```

AST · строки 2121–2128

```
2124 Вызывает GetPageSourceCallback.Emplace(Callback)
2127 Вызывает const_cast<FWebBrowserWindow*>(this)->ExecuteJavascript(JSMessageGetSourceScript)
```

<a id="sym-1601332"></a>

## FWebBrowserWindow::GetLoadError

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 2130 · function

```
int FWebBrowserWindow::GetLoadError()
```

AST · строки 2130–2133

```
2132 Возвращает ErrorCode
```

<a id="sym-1601333"></a>

## FWebBrowserWindow::NotifyDocumentError

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 2135 · function

```
void FWebBrowserWindow::NotifyDocumentError(const FString & InCurrentUrl,int InErrorCode)
```

AST · строки 2135–2146

```
2137 Если (!CurrentUrl.Equals(InCurrentUrl, ESearchCase::CaseSensitive))
2139   Записывает в CurrentUrl значение InCurrentUrl
2140   Вызывает UrlChangedEvent.Broadcast(CurrentUrl)
2143 Записывает в ErrorCode значение InErrorCode
2144 Записывает в DocumentState значение EWebBrowserDocumentState::Error
2145 Вызывает DocumentStateChangedEvent.Broadcast(DocumentState)
```

<a id="sym-1601334"></a>

## FWebBrowserWindow::NotifyDocumentLoadingStateChange

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 2148 · function

```
void FWebBrowserWindow::NotifyDocumentLoadingStateChange(const FString & InCurrentUrl,bool IsLoading)
```

AST · строки 2148–2179

```
2152 Объявляет — bool bIsNotError = DocumentState != EWebBrowserDocumentState::Error;
2153 Если (IsLoading || bIsNotError)
2155   Если (!CurrentUrl.Equals(InCurrentUrl, ESearchCase::CaseSensitive))
2157     Записывает в CurrentUrl значение InCurrentUrl
2158     Вызывает UrlChangedEvent.Broadcast(CurrentUrl)
2161   Если (bIsNotError && !InCurrentUrl.StartsWith("javascript:"))
2163     Если (IsLoading)
2165       Вызывает Scripting->PageStarted(SharedThis(this))
2167     Иначе
2169       Вызывает Scripting->PageLoaded(SharedThis(this))
2172   Записывает в ErrorCode значение 0
2173   Записывает в DocumentState значение IsLoading ? EWebBrowserDocumentState::Loading : EWebBrowserDocumentState::Completed
2176   Вызывает DocumentStateChangedEvent.Broadcast(DocumentState)
```

<a id="sym-1601335"></a>

## FWebBrowserWindow::SetIsDisabled

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 2181 · function

```
void FWebBrowserWindow::SetIsDisabled(bool bValue)
```

Выполняет присваивание bIsDisabled из bValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2181–2184

```
2183 Записывает в bIsDisabled значение bValue
```

<a id="sym-1601336"></a>

## FWebBrowserWindow::GetParentWindow

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 2186 · function

```
TSharedPtr<SWindow> FWebBrowserWindow::GetParentWindow() const
```

AST · строки 2186–2193

```
2188 Если (ParentWindow.IsValid())
2190   Возвращает ParentWindow.Pin()
2192 Возвращает nullptr
```

<a id="sym-1601337"></a>

## FWebBrowserWindow::SetParentWindow

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 2195 · function

```
void FWebBrowserWindow::SetParentWindow(TSharedPtr<SWindow> Window)
```

Выполняет присваивание ParentWindow из Window. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 2195–2198

```
2197 Записывает в ParentWindow значение Window
```

<a id="sym-1601338"></a>

## FWebBrowserWindow::ShowFloatingCloseButton

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 2200 · function

```
void FWebBrowserWindow::ShowFloatingCloseButton(bool bShow,bool bDraggable)
```

AST · строки 2200–2206

```
2202 Если (BrowserWidget)
2204   Вызывает BrowserWidget->ShowFloatingCloseButton(bShow, bDraggable)
```

<a id="sym-1601339"></a>

## FWebBrowserWindow::ExecuteJavascript

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 2208 · function

```
void FWebBrowserWindow::ExecuteJavascript(const FString & Script)
```

Передаёт управление BrowserWidget->ExecuteJavascript с аргументами Script. Сам вызов записан как отдельная инструкция.

AST · строки 2208–2211

```
2210 Вызывает BrowserWidget->ExecuteJavascript(Script)
```

<a id="sym-1601340"></a>

## FWebBrowserWindow::CloseBrowser

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 2213 · function

```
void FWebBrowserWindow::CloseBrowser(bool bForce,bool bBlockTillClosed)
```

Передаёт управление BrowserWidget->Close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2213–2216

```
2215 Вызывает BrowserWidget->Close()
```

<a id="sym-1601341"></a>

## FWebBrowserWindow::OnJsMessageReceived

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 2218 · function

```
bool FWebBrowserWindow::OnJsMessageReceived(const FString & Command,const TArray<FString> & Params,const FString & Origin)
```

AST · строки 2218–2227

```
2220 Если (Command.Equals(JSGetSourceCommand, ESearchCase::CaseSensitive) && GetPageSourceCallback.IsSet() && Params.Num() == 1)
2222   Вызывает GetPageSourceCallback.GetValue()(Params[0])
2223   Вызывает GetPageSourceCallback.Reset()
2224   Возвращает true
2226 Возвращает Scripting->OnJsMessageReceived(Command, Params, Origin)
```

<a id="sym-1601342"></a>

## FWebBrowserWindow::BindUObject

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 2229 · function

```
void FWebBrowserWindow::BindUObject(const FString & Name,UObject * Object,bool bIsPermanent)
```

Передаёт управление Scripting->BindUObject с аргументами Name, Object, bIsPermanent. Сам вызов записан как отдельная инструкция.

AST · строки 2229–2232

```
2231 Вызывает Scripting->BindUObject(Name, Object, bIsPermanent)
```

<a id="sym-1601343"></a>

## FWebBrowserWindow::UnbindUObject

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 2234 · function

```
void FWebBrowserWindow::UnbindUObject(const FString & Name,UObject * Object,bool bIsPermanent)
```

Передаёт управление Scripting->UnbindUObject с аргументами Name, Object, bIsPermanent. Сам вызов записан как отдельная инструкция.

AST · строки 2234–2237

```
2236 Вызывает Scripting->UnbindUObject(Name, Object, bIsPermanent)
```

<a id="sym-1601344"></a>

## FWebBrowserWindow::CheckTickActivity

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 2239 · function

```
void FWebBrowserWindow::CheckTickActivity()
```

AST · строки 2239–2250

```
2241 Если (bIsVisible != bTickedLastFrame)
2243   Записывает в bIsVisible значение bTickedLastFrame
2244   Вызывает BrowserWidget->SetWebBrowserVisibility(bIsVisible)
2247 Записывает в bTickedLastFrame значение false
2249 Вызывает BrowserWidget->ScreenshotFinished()
```

<a id="sym-1601345"></a>

## FWebBrowserWindow::SetTickLastFrame

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 2252 · function

```
void FWebBrowserWindow::SetTickLastFrame()
```

AST · строки 2252–2255

```
2254 Записывает в bTickedLastFrame значение !bIsDisabled
```

<a id="sym-1601346"></a>

## FWebBrowserWindow::IsVisible

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 2257 · function

```
bool FWebBrowserWindow::IsVisible()
```

AST · строки 2257–2260

```
2259 Возвращает bIsVisible
```

<a id="sym-1601347"></a>

## FWebBrowserWindow::FloatingCloseButtonPressed

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 2262 · function

```
void FWebBrowserWindow::FloatingCloseButtonPressed()
```

AST · строки 2262–2268

```
2264 Если (OnFloatingCloseButtonPressed().IsBound())
2266   Вызывает OnFloatingCloseButtonPressed().Execute()
```

<a id="sym-1601348"></a>

## FWebBrowserWindow::OnDragEnter

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 2270 · function

```
void FWebBrowserWindow::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 2270–2273

```
2271 Пустое тело функции.
```

<a id="sym-1601349"></a>

## FWebBrowserWindow::OnDragOver

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 2275 · function

```
FReply FWebBrowserWindow::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2275–2279

```
2278 Возвращает FReply::Unhandled()
```

<a id="sym-1601350"></a>

## FWebBrowserWindow::OnDragLeave

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 2281 · function

```
void FWebBrowserWindow::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

AST · строки 2281–2284

```
2282 Пустое тело функции.
```

<a id="sym-1601351"></a>

## FWebBrowserWindow::OnDrop

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.cpp, строка 2286 · function

```
FReply FWebBrowserWindow::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2286–2290

```
2289 Возвращает FReply::Unhandled()
```

<a id="sym-1601352"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.h, строка 31 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAppleWebBrowser,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1601353"></a>

## FWebBrowserWindow::FWebBrowserWindow

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.h, строка 150 · prototype

```
FWebBrowserWindow::FWebBrowserWindow(FString InUrl,TOptional<FString> InContentsToLoad,bool ShowErrorMessage,bool bThumbMouseButtonNavigation,bool bUseTransparency,bool bInJSBindingToLoweringEnabled,FString InUserAgentApplication,bool bMobileJSReturnInDict)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601293)

Комментарий исходника

```
Creates and initializes a new instance.

@param InUrl The Initial URL that will be loaded.
@param InContentsToLoad Optional string to load as a web page.
@param InShowErrorMessage Whether to show an error message in case of loading errors.
```

<a id="sym-1601354"></a>

## FWebBrowserWindow::CreateWidget

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.h, строка 155 · prototype

```
TSharedRef<SViewport> FWebBrowserWindow::CreateWidget()
```

[Разбор связанной реализации](symbols-1602.md#sym-1601298)

Комментарий исходника

```
Create the SWidget for this WebBrowserWindow
```

<a id="sym-1601355"></a>

## FWebBrowserWindow::~FWebBrowserWindow

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.h, строка 159 · prototype

```
FWebBrowserWindow::~FWebBrowserWindow()
```

[Разбор связанной реализации](symbols-1602.md#sym-1601294)

Комментарий исходника

```
Virtual Destructor.
```

<a id="sym-1601356"></a>

## FWebBrowserWindow::LoadURL

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.h, строка 165 · prototype

```
void FWebBrowserWindow::LoadURL(FString NewURL)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601295)

<a id="sym-1601357"></a>

## FWebBrowserWindow::LoadString

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.h, строка 166 · prototype

```
void FWebBrowserWindow::LoadString(FString Contents,FString DummyURL)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601296)

<a id="sym-1601358"></a>

## FWebBrowserWindow::SetViewportSize

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.h, строка 167 · prototype

```
void FWebBrowserWindow::SetViewportSize(FIntPoint ViewportWindowSize,FIntPoint WindowPos)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601299)

<a id="sym-1601359"></a>

## FWebBrowserWindow::GetViewportSize

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.h, строка 168 · prototype

```
FIntPoint FWebBrowserWindow::GetViewportSize() const
```

[Разбор связанной реализации](symbols-1602.md#sym-1601300)

<a id="sym-1601360"></a>

## FWebBrowserWindow::GetTexture

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.h, строка 169 · prototype

```
FSlateShaderResource * FWebBrowserWindow::GetTexture(bool bIsPopup=false)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601301)

<a id="sym-1601361"></a>

## FWebBrowserWindow::IsValid

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.h, строка 170 · prototype

```
bool FWebBrowserWindow::IsValid() const
```

[Разбор связанной реализации](symbols-1602.md#sym-1601302)

<a id="sym-1601362"></a>

## FWebBrowserWindow::IsInitialized

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.h, строка 171 · prototype

```
bool FWebBrowserWindow::IsInitialized() const
```

[Разбор связанной реализации](symbols-1602.md#sym-1601303)

<a id="sym-1601363"></a>

## FWebBrowserWindow::IsClosing

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.h, строка 172 · prototype

```
bool FWebBrowserWindow::IsClosing() const
```

[Разбор связанной реализации](symbols-1602.md#sym-1601304)

<a id="sym-1601364"></a>

## FWebBrowserWindow::GetDocumentLoadingState

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.h, строка 173 · prototype

```
EWebBrowserDocumentState FWebBrowserWindow::GetDocumentLoadingState() const
```

[Разбор связанной реализации](symbols-1602.md#sym-1601306)

<a id="sym-1601365"></a>

## FWebBrowserWindow::GetTitle

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.h, строка 174 · prototype

```
FString FWebBrowserWindow::GetTitle() const
```

[Разбор связанной реализации](symbols-1602.md#sym-1601307)

<a id="sym-1601366"></a>

## FWebBrowserWindow::GetUrl

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.h, строка 175 · prototype

```
FString FWebBrowserWindow::GetUrl() const
```

[Разбор связанной реализации](symbols-1602.md#sym-1601308)

<a id="sym-1601367"></a>

## FWebBrowserWindow::OnKeyDown

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.h, строка 176 · prototype

```
bool FWebBrowserWindow::OnKeyDown(const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601309)

<a id="sym-1601368"></a>

## FWebBrowserWindow::OnKeyUp

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.h, строка 177 · prototype

```
bool FWebBrowserWindow::OnKeyUp(const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601310)

<a id="sym-1601369"></a>

## FWebBrowserWindow::OnKeyChar

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.h, строка 178 · prototype

```
bool FWebBrowserWindow::OnKeyChar(const FCharacterEvent & InCharacterEvent)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601311)

<a id="sym-1601370"></a>

## FWebBrowserWindow::OnMouseButtonDown

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.h, строка 179 · prototype

```
FReply FWebBrowserWindow::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent,bool bIsPopup)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601313)

<a id="sym-1601371"></a>

## FWebBrowserWindow::OnMouseButtonUp

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.h, строка 180 · prototype

```
FReply FWebBrowserWindow::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent,bool bIsPopup)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601314)

<a id="sym-1601372"></a>

## FWebBrowserWindow::OnMouseButtonDoubleClick

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.h, строка 181 · prototype

```
FReply FWebBrowserWindow::OnMouseButtonDoubleClick(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent,bool bIsPopup)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601315)

<a id="sym-1601373"></a>

## FWebBrowserWindow::OnMouseMove

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.h, строка 182 · prototype

```
FReply FWebBrowserWindow::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent,bool bIsPopup)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601316)

<a id="sym-1601374"></a>

## FWebBrowserWindow::OnMouseLeave

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.h, строка 183 · prototype

```
void FWebBrowserWindow::OnMouseLeave(const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601317)

<a id="sym-1601375"></a>

## FWebBrowserWindow::SetSupportsMouseWheel

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.h, строка 184 · prototype

```
void FWebBrowserWindow::SetSupportsMouseWheel(bool bValue)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601318)

<a id="sym-1601376"></a>

## FWebBrowserWindow::GetSupportsMouseWheel

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.h, строка 185 · prototype

```
bool FWebBrowserWindow::GetSupportsMouseWheel() const
```

[Разбор связанной реализации](symbols-1602.md#sym-1601319)

<a id="sym-1601377"></a>

## FWebBrowserWindow::OnMouseWheel

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.h, строка 186 · prototype

```
FReply FWebBrowserWindow::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent,bool bIsPopup)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601320)

<a id="sym-1601378"></a>

## FWebBrowserWindow::OnTouchGesture

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.h, строка 187 · prototype

```
FReply FWebBrowserWindow::OnTouchGesture(const FGeometry & MyGeometry,const FPointerEvent & GestureEvent,bool bIsPopup)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601321)

<a id="sym-1601379"></a>

## FWebBrowserWindow::OnFocus

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.h, строка 188 · prototype

```
void FWebBrowserWindow::OnFocus(bool SetFocus,bool bIsPopup)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601322)

<a id="sym-1601380"></a>

## FWebBrowserWindow::OnCaptureLost

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.h, строка 189 · prototype

```
void FWebBrowserWindow::OnCaptureLost()
```

[Разбор связанной реализации](symbols-1602.md#sym-1601323)

<a id="sym-1601381"></a>

## FWebBrowserWindow::OnDragEnter

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.h, строка 190 · prototype

```
void FWebBrowserWindow::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601348)

<a id="sym-1601382"></a>

## FWebBrowserWindow::OnDragOver

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.h, строка 191 · prototype

```
FReply FWebBrowserWindow::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601349)

<a id="sym-1601383"></a>

## FWebBrowserWindow::OnDragLeave

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.h, строка 192 · prototype

```
void FWebBrowserWindow::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601350)

<a id="sym-1601384"></a>

## FWebBrowserWindow::OnDrop

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.h, строка 193 · prototype

```
FReply FWebBrowserWindow::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601351)

<a id="sym-1601385"></a>

## FWebBrowserWindow::CanGoBack

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.h, строка 194 · prototype

```
bool FWebBrowserWindow::CanGoBack() const
```

[Разбор связанной реализации](symbols-1602.md#sym-1601324)

<a id="sym-1601386"></a>

## FWebBrowserWindow::GoBack

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.h, строка 195 · prototype

```
void FWebBrowserWindow::GoBack()
```

[Разбор связанной реализации](symbols-1602.md#sym-1601325)

<a id="sym-1601387"></a>

## FWebBrowserWindow::CanGoForward

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.h, строка 196 · prototype

```
bool FWebBrowserWindow::CanGoForward() const
```

[Разбор связанной реализации](symbols-1602.md#sym-1601326)

<a id="sym-1601388"></a>

## FWebBrowserWindow::GoForward

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.h, строка 197 · prototype

```
void FWebBrowserWindow::GoForward()
```

[Разбор связанной реализации](symbols-1602.md#sym-1601327)

<a id="sym-1601389"></a>

## FWebBrowserWindow::IsLoading

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.h, строка 198 · prototype

```
bool FWebBrowserWindow::IsLoading() const
```

[Разбор связанной реализации](symbols-1602.md#sym-1601328)

<a id="sym-1601390"></a>

## FWebBrowserWindow::Reload

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.h, строка 199 · prototype

```
void FWebBrowserWindow::Reload()
```

[Разбор связанной реализации](symbols-1602.md#sym-1601329)

<a id="sym-1601391"></a>

## FWebBrowserWindow::StopLoad

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.h, строка 200 · prototype

```
void FWebBrowserWindow::StopLoad()
```

[Разбор связанной реализации](symbols-1602.md#sym-1601330)

<a id="sym-1601392"></a>

## FWebBrowserWindow::ExecuteJavascript

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.h, строка 201 · prototype

```
void FWebBrowserWindow::ExecuteJavascript(const FString & Script)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601339)

<a id="sym-1601393"></a>

## FWebBrowserWindow::CloseBrowser

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.h, строка 202 · prototype

```
void FWebBrowserWindow::CloseBrowser(bool bForce,bool bBlockTillClosed)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601340)

<a id="sym-1601394"></a>

## FWebBrowserWindow::BindUObject

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.h, строка 203 · prototype

```
void FWebBrowserWindow::BindUObject(const FString & Name,UObject * Object,bool bIsPermanent=true)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601342)

<a id="sym-1601395"></a>

## FWebBrowserWindow::UnbindUObject

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.h, строка 204 · prototype

```
void FWebBrowserWindow::UnbindUObject(const FString & Name,UObject * Object=nullptr,bool bIsPermanent=true)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601343)

<a id="sym-1601396"></a>

## FWebBrowserWindow::GetSource

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.h, строка 205 · prototype

```
void FWebBrowserWindow::GetSource(TFunction<void (const FString &)> Callback) const
```

[Разбор связанной реализации](symbols-1602.md#sym-1601331)

<a id="sym-1601397"></a>

## FWebBrowserWindow::GetLoadError

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.h, строка 206 · prototype

```
int FWebBrowserWindow::GetLoadError()
```

[Разбор связанной реализации](symbols-1602.md#sym-1601332)

<a id="sym-1601398"></a>

## FWebBrowserWindow::SetIsDisabled

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.h, строка 207 · prototype

```
void FWebBrowserWindow::SetIsDisabled(bool bValue)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601335)

<a id="sym-1601399"></a>

## FWebBrowserWindow::GetParentWindow

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.h, строка 208 · prototype

```
TSharedPtr<SWindow> FWebBrowserWindow::GetParentWindow() const
```

[Разбор связанной реализации](symbols-1602.md#sym-1601336)

<a id="sym-1601400"></a>

## FWebBrowserWindow::SetParentWindow

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.h, строка 209 · prototype

```
void FWebBrowserWindow::SetParentWindow(TSharedPtr<SWindow> Window)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601337)

<a id="sym-1601401"></a>

## FWebBrowserWindow::ShowFloatingCloseButton

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.h, строка 210 · prototype

```
void FWebBrowserWindow::ShowFloatingCloseButton(bool bShow,bool bDraggable)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601338)

<a id="sym-1601402"></a>

## FWebBrowserWindow::DECLARE_DERIVED_EVENT

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.h, строка 214 · prototype

```
FWebBrowserWindow::DECLARE_DERIVED_EVENT(FWebBrowserWindow,IWebBrowserWindow::FOnDocumentStateChanged,FOnDocumentStateChanged)
```

[Одноимённые определения макроса](macros.md#macro-266)

<a id="sym-1601403"></a>

## FWebBrowserWindow::OnDocumentStateChanged

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.h, строка 215 · function

```
FOnDocumentStateChanged & FWebBrowserWindow::OnDocumentStateChanged()
```

Границы Ctags · строки 215–218

```
217 Возвращает DocumentStateChangedEvent
```

<a id="sym-1601404"></a>

## FWebBrowserWindow::DECLARE_DERIVED_EVENT

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.h, строка 220 · prototype

```
FWebBrowserWindow::DECLARE_DERIVED_EVENT(FWebBrowserWindow,IWebBrowserWindow::FOnTitleChanged,FOnTitleChanged)
```

[Одноимённые определения макроса](macros.md#macro-266)

<a id="sym-1601405"></a>

## FWebBrowserWindow::OnTitleChanged

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.h, строка 221 · function

```
FOnTitleChanged & FWebBrowserWindow::OnTitleChanged()
```

Границы Ctags · строки 221–224

```
223 Возвращает TitleChangedEvent
```

<a id="sym-1601406"></a>

## FWebBrowserWindow::DECLARE_DERIVED_EVENT

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.h, строка 226 · prototype

```
FWebBrowserWindow::DECLARE_DERIVED_EVENT(FWebBrowserWindow,IWebBrowserWindow::FOnUrlChanged,FOnUrlChanged)
```

[Одноимённые определения макроса](macros.md#macro-266)

<a id="sym-1601407"></a>

## FWebBrowserWindow::OnUrlChanged

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.h, строка 227 · function

```
FOnUrlChanged & FWebBrowserWindow::OnUrlChanged()
```

Границы Ctags · строки 227–230

```
229 Возвращает UrlChangedEvent
```

<a id="sym-1601408"></a>

## FWebBrowserWindow::DECLARE_DERIVED_EVENT

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.h, строка 232 · prototype

```
FWebBrowserWindow::DECLARE_DERIVED_EVENT(FWebBrowserWindow,IWebBrowserWindow::FOnToolTip,FOnToolTip)
```

[Одноимённые определения макроса](macros.md#macro-266)

<a id="sym-1601409"></a>

## FWebBrowserWindow::OnToolTip

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.h, строка 233 · function

```
FOnToolTip & FWebBrowserWindow::OnToolTip()
```

Границы Ctags · строки 233–236

```
235 Возвращает ToolTipEvent
```

<a id="sym-1601410"></a>

## FWebBrowserWindow::DECLARE_DERIVED_EVENT

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.h, строка 238 · prototype

```
FWebBrowserWindow::DECLARE_DERIVED_EVENT(FWebBrowserWindow,IWebBrowserWindow::FOnNeedsRedraw,FOnNeedsRedraw)
```

[Одноимённые определения макроса](macros.md#macro-266)

<a id="sym-1601411"></a>

## FWebBrowserWindow::OnNeedsRedraw

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.h, строка 239 · function

```
FOnNeedsRedraw & FWebBrowserWindow::OnNeedsRedraw()
```

Границы Ctags · строки 239–242

```
241 Возвращает NeedsRedrawEvent
```

<a id="sym-1601412"></a>

## FWebBrowserWindow::OnBeforeBrowse

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.h, строка 244 · function

```
FOnBeforeBrowse & FWebBrowserWindow::OnBeforeBrowse()
```

Границы Ctags · строки 244–247

```
246 Возвращает BeforeBrowseDelegate
```

<a id="sym-1601413"></a>

## FWebBrowserWindow::OnLoadUrl

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.h, строка 249 · function

```
FOnLoadUrl & FWebBrowserWindow::OnLoadUrl()
```

Границы Ctags · строки 249–252

```
251 Возвращает LoadUrlDelegate
```

<a id="sym-1601414"></a>

## FWebBrowserWindow::OnCreateWindow

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.h, строка 254 · function

```
FOnCreateWindow & FWebBrowserWindow::OnCreateWindow()
```

Границы Ctags · строки 254–257

```
256 Возвращает CreateWindowDelegate
```

<a id="sym-1601415"></a>

## FWebBrowserWindow::OnCloseWindow

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.h, строка 259 · function

```
FOnCloseWindow & FWebBrowserWindow::OnCloseWindow()
```

Границы Ctags · строки 259–262

```
261 Возвращает CloseWindowDelegate
```

<a id="sym-1601416"></a>

## FWebBrowserWindow::OnFloatingCloseButtonPressed

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.h, строка 264 · function

```
FOnFloatingCloseButtonPressed & FWebBrowserWindow::OnFloatingCloseButtonPressed()
```

Границы Ctags · строки 264–267

```
266 Возвращает FloatingCloseButtonPressedDelegate
```

<a id="sym-1601417"></a>

## FWebBrowserWindow::OnCursorQuery

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.h, строка 269 · function

```
FCursorReply FWebBrowserWindow::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent)
```

Возвращает результат FCursorReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 269–273

```
272 Возвращает FCursorReply::Unhandled()
```

<a id="sym-1601418"></a>

## FWebBrowserWindow::OnBeforeResourceLoad

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.h, строка 275 · function

```
FOnBeforeResourceLoadDelegate & FWebBrowserWindow::OnBeforeResourceLoad()
```

Границы Ctags · строки 275–278

```
277 Возвращает BeforeResourceLoadDelegate
```

<a id="sym-1601419"></a>

## FWebBrowserWindow::OnResourceLoadComplete

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.h, строка 280 · function

```
FOnResourceLoadCompleteDelegate & FWebBrowserWindow::OnResourceLoadComplete()
```

Границы Ctags · строки 280–283

```
282 Возвращает ResourceLoadCompleteDelegate
```

<a id="sym-1601420"></a>

## FWebBrowserWindow::OnConsoleMessage

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.h, строка 285 · function

```
FOnConsoleMessageDelegate & FWebBrowserWindow::OnConsoleMessage()
```

Границы Ctags · строки 285–288

```
287 Возвращает ConsoleMessageDelegate
```

<a id="sym-1601421"></a>

## FWebBrowserWindow::OnBeforePopup

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.h, строка 290 · function

```
FOnBeforePopupDelegate & FWebBrowserWindow::OnBeforePopup()
```

Границы Ctags · строки 290–293

```
292 Возвращает BeforePopupDelegate
```

<a id="sym-1601422"></a>

## FWebBrowserWindow::DECLARE_DERIVED_EVENT

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.h, строка 295 · prototype

```
FWebBrowserWindow::DECLARE_DERIVED_EVENT(FWebBrowserWindow,IWebBrowserWindow::FOnShowPopup,FOnShowPopup)
```

[Одноимённые определения макроса](macros.md#macro-266)

<a id="sym-1601423"></a>

## FWebBrowserWindow::OnShowPopup

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.h, строка 296 · function

```
FOnShowPopup & FWebBrowserWindow::OnShowPopup()
```

Границы Ctags · строки 296–299

```
298 Возвращает ShowPopupEvent
```

<a id="sym-1601424"></a>

## FWebBrowserWindow::DECLARE_DERIVED_EVENT

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.h, строка 301 · prototype

```
FWebBrowserWindow::DECLARE_DERIVED_EVENT(FWebBrowserWindow,IWebBrowserWindow::FOnDismissPopup,FOnDismissPopup)
```

[Одноимённые определения макроса](macros.md#macro-266)

<a id="sym-1601425"></a>

## FWebBrowserWindow::OnDismissPopup

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.h, строка 302 · function

```
FOnDismissPopup & FWebBrowserWindow::OnDismissPopup()
```

Границы Ctags · строки 302–305

```
304 Возвращает DismissPopupEvent
```

<a id="sym-1601426"></a>

## FWebBrowserWindow::OnShowDialog

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.h, строка 307 · function

```
FOnShowDialog & FWebBrowserWindow::OnShowDialog()
```

Границы Ctags · строки 307–310

```
309 Возвращает ShowDialogDelegate
```

<a id="sym-1601427"></a>

## FWebBrowserWindow::OnDismissAllDialogs

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.h, строка 312 · function

```
FOnDismissAllDialogs & FWebBrowserWindow::OnDismissAllDialogs()
```

Границы Ctags · строки 312–315

```
314 Возвращает DismissAllDialogsDelegate
```

<a id="sym-1601428"></a>

## FWebBrowserWindow::OnSuppressContextMenu

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.h, строка 317 · function

```
FOnSuppressContextMenu & FWebBrowserWindow::OnSuppressContextMenu()
```

Границы Ctags · строки 317–320

```
319 Возвращает SuppressContextMenuDelgate
```

<a id="sym-1601429"></a>

## FWebBrowserWindow::OnDragWindow

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.h, строка 322 · function

```
FOnDragWindow & FWebBrowserWindow::OnDragWindow()
```

Границы Ctags · строки 322–325

```
324 Возвращает DragWindowDelegate
```

<a id="sym-1601430"></a>

## FWebBrowserWindow::NotifyDocumentLoadingStateChange

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.h, строка 327 · prototype

```
void FWebBrowserWindow::NotifyDocumentLoadingStateChange(const FString & InCurrentUrl,bool IsLoading)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601334)

<a id="sym-1601431"></a>

## FWebBrowserWindow::NotifyDocumentError

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.h, строка 329 · prototype

```
void FWebBrowserWindow::NotifyDocumentError(const FString & InCurrentUrl,int InErrorCode)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601333)

<a id="sym-1601432"></a>

## FWebBrowserWindow::OnJsMessageReceived

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.h, строка 331 · prototype

```
bool FWebBrowserWindow::OnJsMessageReceived(const FString & Command,const TArray<FString> & Params,const FString & Origin)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601341)

<a id="sym-1601433"></a>

## FWebBrowserWindow::OnUnhandledKeyDown

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.h, строка 333 · function

```
FOnUnhandledKeyDown & FWebBrowserWindow::OnUnhandledKeyDown()
```

Границы Ctags · строки 333–336

```
335 Возвращает UnhandledKeyDownDelegate
```

<a id="sym-1601434"></a>

## FWebBrowserWindow::OnUnhandledKeyUp

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.h, строка 338 · function

```
FOnUnhandledKeyUp & FWebBrowserWindow::OnUnhandledKeyUp()
```

Границы Ctags · строки 338–341

```
340 Возвращает UnhandledKeyUpDelegate
```

<a id="sym-1601435"></a>

## FWebBrowserWindow::OnUnhandledKeyChar

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.h, строка 343 · function

```
FOnUnhandledKeyChar & FWebBrowserWindow::OnUnhandledKeyChar()
```

Границы Ctags · строки 343–346

```
345 Возвращает UnhandledKeyCharDelegate
```

<a id="sym-1601436"></a>

## FWebBrowserWindow::NotifyUrlChanged

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.h, строка 348 · prototype

```
void FWebBrowserWindow::NotifyUrlChanged(const FString & InCurrentUrl)
```

Реализация для этой записи пока не установлена.

<a id="sym-1601437"></a>

## FWebBrowserWindow::CheckTickActivity

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.h, строка 353 · prototype

```
void FWebBrowserWindow::CheckTickActivity()
```

[Разбор связанной реализации](symbols-1602.md#sym-1601344)

Комментарий исходника

```
Called from the WebBrowserSingleton tick event. Should test whether the widget got a tick from Slate last frame and set the state to hidden if not.
```

<a id="sym-1601438"></a>

## FWebBrowserWindow::SetTickLastFrame

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.h, строка 358 · prototype

```
void FWebBrowserWindow::SetTickLastFrame()
```

[Разбор связанной реализации](symbols-1602.md#sym-1601345)

Комментарий исходника

```
Signal from the widget, meaning that the widget is still active
```

<a id="sym-1601439"></a>

## FWebBrowserWindow::IsVisible

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.h, строка 363 · prototype

```
bool FWebBrowserWindow::IsVisible()
```

[Разбор связанной реализации](symbols-1602.md#sym-1601346)

Комментарий исходника

```
Browser's visibility
```

<a id="sym-1601440"></a>

## FWebBrowserWindow::Is3D

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.h, строка 365 · prototype

```
bool FWebBrowserWindow::Is3D()
```

[Разбор связанной реализации](symbols-1602.md#sym-1601305)

<a id="sym-1601441"></a>

## FWebBrowserWindow::FloatingCloseButtonPressed

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.h, строка 370 · prototype

```
void FWebBrowserWindow::FloatingCloseButtonPressed()
```

[Разбор связанной реализации](symbols-1602.md#sym-1601347)

Комментарий исходника

```
Webview floating close button was pressed
```

<a id="sym-1601442"></a>

## FWebBrowserWindow::SetTitle

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.h, строка 373 · function

```
void FWebBrowserWindow::SetTitle(const FString & InTitle)
```

AST · строки 373–377

```
375 Записывает в Title значение InTitle
376 Вызывает OnTitleChanged().Broadcast(Title)
```

<a id="sym-1601443"></a>

## FWebBrowserWindow::GetWebBrowserRenderTransform

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.h, строка 381 · prototype

```
TOptional<FSlateRenderTransform> FWebBrowserWindow::GetWebBrowserRenderTransform() const
```

[Разбор связанной реализации](symbols-1602.md#sym-1601297)

<a id="sym-1601444"></a>

## FWebBrowserWindow::RedirectNSEvent

Source/Runtime/WebBrowser/Private/Apple/ApplePlatformWebBrowser.h, строка 382 · prototype

```
void FWebBrowserWindow::RedirectNSEvent()
```

[Разбор связанной реализации](symbols-1602.md#sym-1601312)

<a id="sym-1601445"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/WebBrowser/Private/Apple/WebView3DInputHandler.cpp, строка 14 · prototype

```
DEFINE_LOG_CATEGORY(LogWebView3DInputHandler)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1601446"></a>

## FWebView3DInputHandler::FWebView3DInputHandler

Source/Runtime/WebBrowser/Private/Apple/WebView3DInputHandler.cpp, строка 16 · function

```
FWebView3DInputHandler::FWebView3DInputHandler()
```

AST · строки 16–23

```
17 Инициализирует — : bCtrlKeyDown(false) , bAltKeyDown(false) , bCmdKeyDown(false) , bShiftKeyDown(false) , bCapsLockOn(false)
22 Пустое тело функции.
```

<a id="sym-1601447"></a>

## FWebView3DInputHandler::BoolToString

Source/Runtime/WebBrowser/Private/Apple/WebView3DInputHandler.cpp, строка 25 · function

```
FString FWebView3DInputHandler::BoolToString(bool InBool)
```

AST · строки 25–28

```
27 Возвращает InBool ? "true" : "false"
```

<a id="sym-1601448"></a>

## FWebView3DInputHandler::GetModifierKeyStatus

Source/Runtime/WebBrowser/Private/Apple/WebView3DInputHandler.cpp, строка 30 · function

```
FString FWebView3DInputHandler::GetModifierKeyStatus()
```

AST · строки 30–35

```
32 Возвращает FString::Printf(TEXT("altKey: %s, ctrlKey: %s, metaKey: %s, shiftKey: %s"), *BoolToString(bAltKeyDown), *BoolToString(bCtrlKeyDown), *BoolToString(bCmdKeyDown), *BoolToString(bShiftKeyDown))
```

<a id="sym-1601449"></a>

## FWebView3DInputHandler::CheckIfCharacterIsInputable

Source/Runtime/WebBrowser/Private/Apple/WebView3DInputHandler.cpp, строка 37 · function

```
bool FWebView3DInputHandler::CheckIfCharacterIsInputable(TCHAR CharToInput)
```

AST с фрагментами · строки 37–42

```
40 Возвращает ![NSCharacterSet.illegalCharacterSet characterIsMember: CharToInput] && ![NSCharacterSet.controlCharacterSet characterIsMember: CharToInput]
```

<a id="sym-1601450"></a>

## FWebView3DInputHandler::GetCurrentJSElement

Source/Runtime/WebBrowser/Private/Apple/WebView3DInputHandler.cpp, строка 44 · function

```
FString FWebView3DInputHandler::GetCurrentJSElement()
```

AST · строки 44–47

```
46 Возвращает FString::Printf(TEXT("document.elementFromPoint(%f, %f)"), MousePos.X, MousePos.Y)
```

<a id="sym-1601451"></a>

## FWebView3DInputHandler::SendMouseEventToJS

Source/Runtime/WebBrowser/Private/Apple/WebView3DInputHandler.cpp, строка 49 · function

```
void FWebView3DInputHandler::SendMouseEventToJS(IWebBrowserWindow & InWindow,const FString & EventName,const FPointerEvent & MouseEvent)
```

AST · строки 49–150

```
51 Записывает в MousePos значение MouseEvent.GetScreenSpacePosition()
52 Объявляет — TSet<FKey> PressedButtons = MouseEvent.GetPressedButtons();
53 Объявляет — FKey EffectingButton = MouseEvent.GetEffectingButton();
54 Объявляет — int32_t PressedButtonSum = 0;
55 Объявляет — FString DispatchEventJS;
57 Если (EffectingButton != EKeys::Invalid)
59   Вызывает PressedButtons.Add(EffectingButton)
62 Перебор — for(FKey Button : PressedButtons)
64   Если (Button == EKeys::LeftMouseButton)
66     Обновляет PressedButtonSum операцией += с 1
68   Иначе
68     Если (Button == EKeys::RightMouseButton)
70       Обновляет PressedButtonSum операцией += с 2
72     Иначе
72       Если (Button == EKeys::MiddleMouseButton)
74         Обновляет PressedButtonSum операцией += с 4
78 Объявляет — FString CurrentJSElement = FWebView3DInputHandler::GetCurrentJSElement();
79 Объявляет — FString BaseDispatch = FString::Printf(TEXT("%s.dispatchEvent"), *CurrentJSElement);
80 Объявляет — FString BaseMouseEventData = FString::Printf(TEXT("view: window, clientX: %f, clientY: %f, buttons: %d, bubbles: true, %s"), MousePos.X, MousePos.Y, PressedButtonSum, *GetModifierKeyStatus());
83 Объявляет — FString MouseEventName = EventName;
84 Объявляет — FString PointerEventName;
86 Если (EventName == "wheel")
89   Объявляет — float WheelDelta = MouseEvent.GetWheelDelta();
90   Объявляет — float ScrollDelta = InWindow.GetViewportSize().Y * WheelDelta;
92   Объявляет — FString UpdateScrollJS = FString::Printf(TEXT("window.scrollBy(0.0, %f)"), ScrollDelta);
93   Вызывает InWindow.ExecuteJavascript(UpdateScrollJS)
95   Записывает в DispatchEventJS значение FString::Printf(TEXT("%s(new WheelEvent(\"%s\", {%s, deltaY: %f}))"), *BaseDispatch, *EventName, *BaseMouseEventData, ScrollDelta)
97 Иначе
101   Если (EventName != "click" && EventName != "dblclick")
103     Записывает в MouseEventName значение FString::Printf(TEXT("mouse%s"), *EventName)
104     Записывает в PointerEventName значение FString::Printf(TEXT("pointer%s"), *EventName)
107   Если (EffectingButton != EKeys::Invalid)
109     Объявляет — int32_t PressedButton = 0;
111     Если (EffectingButton == EKeys::LeftMouseButton)
113       Записывает в PressedButton значение 0
115     Иначе
115       Если (EffectingButton == EKeys::RightMouseButton)
117         Записывает в PressedButton значение 2
119       Иначе
119         Если (EffectingButton == EKeys::MiddleMouseButton)
121           Записывает в PressedButton значение 1
125     Записывает в DispatchEventJS значение FString::Printf(TEXT("%s(new MouseEvent(\"%s\", {%s, button: %d}))"), *BaseDispatch, *MouseEventName, *BaseMouseEventData, PressedButton)
128     Если (PointerEventName.Len() > 0)
130       Вызывает InWindow.ExecuteJavascript(DispatchEventJS)
132       Записывает в DispatchEventJS значение FString::Printf(TEXT("%s(new PointerEvent(\"%s\", {%s, button: %d}))"), *BaseDispatch, *PointerEventName, *BaseMouseEventData, PressedButton)
136   Иначе
138     Записывает в DispatchEventJS значение FString::Printf(TEXT("%s(new MouseEvent(\"%s\", {%s}))"), *BaseDispatch, *MouseEventName, *BaseMouseEventData)
140     Если (PointerEventName.Len() > 0)
142       Вызывает InWindow.ExecuteJavascript(DispatchEventJS)
144       Записывает в DispatchEventJS значение FString::Printf(TEXT("%s(new PointerEvent(\"%s\", {%s}))"), *BaseDispatch, *PointerEventName, *BaseMouseEventData)
149 Вызывает InWindow.ExecuteJavascript(DispatchEventJS)
```

<a id="sym-1601452"></a>

## FWebView3DInputHandler::DispatchInputEvent

Source/Runtime/WebBrowser/Private/Apple/WebView3DInputHandler.cpp, строка 152 · function

```
void FWebView3DInputHandler::DispatchInputEvent(IWebBrowserWindow & InWindow,const FString & InputType,TCHAR * InputData)
```

AST · строки 152–194

```
154 Объявляет — FString CurrentJSElement = GetCurrentJSElement();
155 Объявляет — FString InputDataString;
156 Объявляет — FString BaseInputEvent;
158 Если (InputData != nullptr)
160   Записывает в InputDataString значение FString(1, InputData).ReplaceCharWithEscapedChar()
162   Если (bCapsLockOn || bShiftKeyDown)
164     Записывает в InputDataString значение InputDataString.ToUpper()
167   Записывает в BaseInputEvent значение FString::Printf(TEXT("data: \"%s\", inputType: \"%s\", isComposing: false"), *InputDataString, *InputType)
169 Иначе
171   Записывает в BaseInputEvent значение FString::Printf(TEXT("data: null, inputType: \"%s\", isComposing: false"), *InputType)
174 Объявляет — FString BeforeInputJS = FString::Printf(TEXT("%s.dispatchEvent(new InputEvent(\"beforeinput\", {%s}))"), *CurrentJSElement, *BaseInputEvent);
176 Вызывает InWindow.ExecuteJavascript(BeforeInputJS)
178 Если (InputType == "insertText" && InputData != nullptr)
180   Объявляет — FString ContentJS = FString::Printf(TEXT("%s.value += \"%s\";"), *CurrentJSElement, *InputDataString);
182   Вызывает InWindow.ExecuteJavascript(ContentJS)
184 Иначе
184   Если (InputType == "deleteContentBackward")
186     Объявляет — FString ContentJS = FString::Printf(TEXT("%s.value = %s.value.slice(0, -1);"), *CurrentJSElement, *CurrentJSElement);
188     Вызывает InWindow.ExecuteJavascript(ContentJS)
191 Объявляет — FString InputJS = FString::Printf(TEXT("%s.dispatchEvent(new InputEvent(\"input\", {%s}))"), *CurrentJSElement, *BaseInputEvent);
193 Вызывает InWindow.ExecuteJavascript(InputJS)
```

<a id="sym-1601453"></a>

## FWebView3DInputHandler::SendCharEventToJS

Source/Runtime/WebBrowser/Private/Apple/WebView3DInputHandler.cpp, строка 196 · function

```
void FWebView3DInputHandler::SendCharEventToJS(IWebBrowserWindow & InWindow,const FCharacterEvent & CharEvent)
```

AST · строки 196–209

```
199 Объявляет — TCHAR InputChar = CharEvent.GetCharacter();
201 Если (CheckIfCharacterIsInputable(InputChar))
203   Вызывает DispatchInputEvent(InWindow, "insertText", &InputChar)
205 Иначе
207   Вызывает UE_LOGF(LogWebView3DInputHandler, Verbose, "Uninputable character received, ignoring")
```

<a id="sym-1601454"></a>

## FWebView3DInputHandler::UpdateModifierKeys

Source/Runtime/WebBrowser/Private/Apple/WebView3DInputHandler.cpp, строка 211 · function

```
void FWebView3DInputHandler::UpdateModifierKeys(const FKey & Key,bool KeyDown)
```

AST · строки 211–233

```
213 Если (Key == EKeys::LeftControl || Key == EKeys::RightControl)
215   Записывает в bCtrlKeyDown значение KeyDown
217 Иначе
217   Если (Key == EKeys::LeftAlt || Key == EKeys::RightAlt)
219     Записывает в bAltKeyDown значение KeyDown
221   Иначе
221     Если (Key == EKeys::LeftCommand || Key == EKeys::RightCommand)
223       Записывает в bCmdKeyDown значение KeyDown
225     Иначе
225       Если (Key == EKeys::LeftShift || Key == EKeys::RightShift)
227         Записывает в bShiftKeyDown значение KeyDown
229       Иначе
229         Если (Key == EKeys::CapsLock)
231           Записывает в bCapsLockOn значение KeyDown
```

<a id="sym-1601455"></a>

## FWebView3DInputHandler::SendKeyEventToJS

Source/Runtime/WebBrowser/Private/Apple/WebView3DInputHandler.cpp, строка 235 · function

```
void FWebView3DInputHandler::SendKeyEventToJS(IWebBrowserWindow & InWindow,const FString & EventName,const FKeyEvent & KeyEvent)
```

AST · строки 235–276

```
238 Вызывает check(EventName == "keyup" || EventName == "keydown")
240 Объявляет — FString CurrentJSElement = GetCurrentJSElement();
241 Объявляет — FString DispatchEventJS;
242 Объявляет — FKey Key = KeyEvent.GetKey();
243 Объявляет — bool KeyDown = EventName == "keydown";
244 Объявляет — uint32 CharacterKeyU32 = KeyEvent.GetCharacter();
245 Объявляет — uint32 KeyEventCode = KeyEvent.GetKeyCode();
248 Вызывает UpdateModifierKeys(Key, KeyDown)
250 Если (CharacterKeyU32 == 0)
252   Ветка препроцессора — #if PLATFORM_MAC
253     Если (Key.IsModifierKey())
255       Записывает в KeyEventCode значение FMacPlatformInput::GetMacNativeModifierKeyCode(KeyEventCode)
259   Записывает в DispatchEventJS значение FString::Printf(TEXT("%s.dispatchEvent(new KeyboardEvent(\"%s\", {code: %d, %s}));"), *CurrentJSElement, *EventName, KeyEventCode, *GetModifierKeyStatus())
262 Иначе
264   Объявляет — FString KeyEventCharacter = FString(reinterpret_cast<TCHAR*>(&CharacterKeyU32), 1).ReplaceCharWithEscapedChar();
266   Записывает в DispatchEventJS значение FString::Printf(TEXT("%s.dispatchEvent(new KeyboardEvent(\"%s\", {code: %d, key: \"%s\", %s}));"), *CurrentJSElement, *EventName, KeyEventCode, *KeyEventCharacter, *GetModifierKeyStatus())
270 Вызывает InWindow.ExecuteJavascript(DispatchEventJS)
272 Если (KeyDown && (Key == EKeys::BackSpace || Key == EKeys::Delete))
274   Вызывает DispatchInputEvent(InWindow, "deleteContentBackward", nullptr)
```

<a id="sym-1601456"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/WebBrowser/Private/Apple/WebView3DInputHandler.h, строка 9 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogWebView3DInputHandler,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1601457"></a>

## FWebView3DInputHandler::FWebView3DInputHandler

Source/Runtime/WebBrowser/Private/Apple/WebView3DInputHandler.h, строка 22 · prototype

```
FWebView3DInputHandler::FWebView3DInputHandler()
```

[Разбор связанной реализации](symbols-1602.md#sym-1601446)

<a id="sym-1601458"></a>

## FWebView3DInputHandler::SendMouseEventToJS

Source/Runtime/WebBrowser/Private/Apple/WebView3DInputHandler.h, строка 24 · prototype

```
void FWebView3DInputHandler::SendMouseEventToJS(IWebBrowserWindow & InWindow,const FString & EventName,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601451)

<a id="sym-1601459"></a>

## FWebView3DInputHandler::SendCharEventToJS

Source/Runtime/WebBrowser/Private/Apple/WebView3DInputHandler.h, строка 26 · prototype

```
void FWebView3DInputHandler::SendCharEventToJS(IWebBrowserWindow & InWindow,const FCharacterEvent & CharEvent)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601453)

<a id="sym-1601460"></a>

## FWebView3DInputHandler::SendKeyEventToJS

Source/Runtime/WebBrowser/Private/Apple/WebView3DInputHandler.h, строка 27 · prototype

```
void FWebView3DInputHandler::SendKeyEventToJS(IWebBrowserWindow & InWindow,const FString & EventName,const FKeyEvent & KeyEvent)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601455)

<a id="sym-1601461"></a>

## FWebView3DInputHandler::BoolToString

Source/Runtime/WebBrowser/Private/Apple/WebView3DInputHandler.h, строка 31 · prototype

```
FString FWebView3DInputHandler::BoolToString(bool InBool)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601447)

<a id="sym-1601462"></a>

## FWebView3DInputHandler::GetCurrentJSElement

Source/Runtime/WebBrowser/Private/Apple/WebView3DInputHandler.h, строка 32 · prototype

```
FString FWebView3DInputHandler::GetCurrentJSElement()
```

[Разбор связанной реализации](symbols-1602.md#sym-1601450)

<a id="sym-1601463"></a>

## FWebView3DInputHandler::DispatchInputEvent

Source/Runtime/WebBrowser/Private/Apple/WebView3DInputHandler.h, строка 34 · prototype

```
void FWebView3DInputHandler::DispatchInputEvent(IWebBrowserWindow & InWindow,const FString & InputType,TCHAR * InputData)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601452)

<a id="sym-1601464"></a>

## FWebView3DInputHandler::GetModifierKeyStatus

Source/Runtime/WebBrowser/Private/Apple/WebView3DInputHandler.h, строка 36 · prototype

```
FString FWebView3DInputHandler::GetModifierKeyStatus()
```

[Разбор связанной реализации](symbols-1602.md#sym-1601448)

<a id="sym-1601465"></a>

## FWebView3DInputHandler::CheckIfCharacterIsInputable

Source/Runtime/WebBrowser/Private/Apple/WebView3DInputHandler.h, строка 37 · prototype

```
bool FWebView3DInputHandler::CheckIfCharacterIsInputable(TCHAR CharToInput)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601449)

<a id="sym-1601466"></a>

## FWebView3DInputHandler::UpdateModifierKeys

Source/Runtime/WebBrowser/Private/Apple/WebView3DInputHandler.h, строка 39 · prototype

```
void FWebView3DInputHandler::UpdateModifierKeys(const FKey & Key,bool KeyDown)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601454)

<a id="sym-1601467"></a>

## FDefaultSymmetricTextureColorFn::operator ()

Source/Runtime/WebBrowser/Private/Apple/WebViewCloseButton.cpp, строка 35 · function

```
uint32_t FDefaultSymmetricTextureColorFn::operator ()(uint32_t In)
```

AST · строки 35–35

```
35 Возвращает In
```

<a id="sym-1601468"></a>

## CreateSymmetricTexture

Source/Runtime/WebBrowser/Private/Apple/WebViewCloseButton.cpp, строка 38 · function

```
UIImage * CreateSymmetricTexture(const uint8_t Data[16* 16],TFunction<uint32_t (uint32_t)> && ColorFn=FDefaultSymmetricTextureColorFn ())
```

AST · строки 38–79

```
40 Объявляет — uint32_t TextureData[32 * 32];
42 Цикл — for (int Row = 0; Row < 16; ++Row)
44   Цикл — for (int Col = 0; Col < 16; ++Col)
46     Объявляет — const uint32_t Gray = Data[Row * 16 + Col];
47     Объявляет — const uint32_t Color = ColorFn(0xFFFFFF | (Gray << 24));
49     Операция — #define Q1 Row*32+Col
50     Операция — #define Q2 Row*32+(32 - Col - 1)
51     Операция — #define Q3 (32 - Row - 1)*32+Col
52     Операция — #define Q4 (32 - Row - 1)*32+(32 - Col - 1)
53     Записывает в TextureData[Q1] значение Color
54     Записывает в TextureData[Q2] значение Color
55     Записывает в TextureData[Q3] значение Color
56     Записывает в TextureData[Q4] значение Color
57     Операция — #undef Q1
58     Операция — #undef Q2
59     Операция — #undef Q3
60     Операция — #undef Q4
64 Вызывает UIGraphicsBeginImageContext(CGSizeMake(32, 32))
65 Объявляет — CGColorSpaceRef ColorSpace = CGColorSpaceCreateDeviceRGB();
66 Объявляет — CGBitmapInfo BitmapInfo = kCGImageAlphaFirst | kCGBitmapByteOrder32Little;
67 Объявляет — CGDataProviderRef DataProvider = CGDataProviderCreateWithData(NULL, TextureData, sizeof(TextureData), NULL);
68 Объявляет — CGImageRef ImageRef = CGImageCreate(32, 32, 8, 32, 32 * 4, ColorSpace, BitmapInfo, DataProvider, NULL, NO, kCGRenderingIntentDefault);
69 Вызывает CGColorSpaceRelease(ColorSpace)
70 Вызывает CGDataProviderRelease(DataProvider)
72 Объявляет — CGContextRef G = UIGraphicsGetCurrentContext();
73 Вызывает CGContextClearRect(G, CGRectMake(0, 0, 32, 32))
74 Вызывает CGContextDrawImage(G, CGRectMake(0, 0, 32, 32), ImageRef)
75 Объявляет — UIImage* Result = UIGraphicsGetImageFromCurrentImageContext();
76 Вызывает UIGraphicsEndImageContext()
78 Возвращает Result
```

<a id="sym-1601469"></a>

## CreateTintedImage

Source/Runtime/WebBrowser/Private/Apple/WebViewCloseButton.cpp, строка 81 · function

```
UIImage * CreateTintedImage(UIImage * SourceImage,UIColor * TintColor)
```

AST с фрагментами · строки 81–176

```
83 Объявляет — bool bNeedsTint = false;
84 Объявляет — CGFloat Red, Green, Blue, Alpha;
85 Если ([TintColor getRed:&Red green:&Green blue:&Blue alpha:&Alpha]) { bNeedsTint = Red < 0.99 || Green < 0.99 || Blue < 0.99 || Alpha < 0.99; }
89   Операция — else { bNeedsTint = !CGColorEqualToColor(UIColor.whiteColor.CGColor, TintColor.CGColor)
```

<a id="sym-1601470"></a>

## TapHandler

Source/Runtime/WebBrowser/Private/Apple/WebViewCloseButton.cpp, строка 246 · prototype

```
self. TapHandler()
```

Реализация для этой записи пока не установлена.

<a id="sym-1601471"></a>

## MakeCloseButton

Source/Runtime/WebBrowser/Private/Apple/WebViewCloseButton.cpp, строка 380 · function

```
@end WebViewCloseButton * MakeCloseButton()
```

AST с фрагментами · строки 380–397

```
382 Объявляет — WebViewCloseButton* Button = [[WebViewCloseButton alloc] initWithFrame:CGRectZero]; Button.translatesAutoresizingMaskIntoConstraints = NO;
384 Записывает в Button.opaque значение NO
386 Объявляет — UIImage* XImage = CreateSymmetricTexture(XTextureData);
389 Объявляет — CGFloat InsetWhite = (GFullscreenCloseButtonSize - GFullscreenCloseButtonInnerXInnerSize) / 2.0;
390 Объявляет — CGFloat InsetDark = (GFullscreenCloseButtonSize - GFullscreenCloseButtonInnerXOuterSize) / 2.0;
391 Фрагмент с неоднозначным синтаксисом — [Button addDrawingLayerTexture:XImage textureMultiply:UIColor.blackColor blendMode:kCGBlendModeNormal inset:InsetDark forTouchDown:NO]; [Button addDrawingLayerTexture:XImage textureMultiply:UIColor.whiteColor blendMode:kCGBlendModeNormal inset:InsetWhite forTouchDown:NO]; [Button addDrawingLayerTexture:XImage textureMultiply:UIColor.whiteColor blendMode:kCGBlendModeNormal inset:InsetDark forTouchDown:YES]; [Button addDrawingLayerTexture:XImage textureMultiply:UIColor.blackColor blendMode:kCGBlendModeNormal inset:InsetWhite forTouchDown:YES]
394 Операция — ;
396 Возвращает Button
```

<a id="sym-1601472"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserApp.cpp, строка 12 · prototype

```
DEFINE_LOG_CATEGORY(LogCEFBrowser)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1601473"></a>

## FCEFBrowserApp::FCEFBrowserApp

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserApp.cpp, строка 21 · function

```
FCEFBrowserApp::FCEFBrowserApp()
```

AST · строки 21–24

```
22 Инициализирует — : MessagePumpCountdown(0)
23 Пустое тело функции.
```

<a id="sym-1601474"></a>

## FCEFBrowserApp::OnBeforeChildProcessLaunch

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserApp.cpp, строка 26 · function

```
void FCEFBrowserApp::OnBeforeChildProcessLaunch(CefRefPtr<CefCommandLine> CommandLine)
```

AST · строки 26–28

```
27 Пустое тело функции.
```

<a id="sym-1601475"></a>

## FCEFBrowserApp::OnBeforeCommandLineProcessing

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserApp.cpp, строка 30 · function

```
void FCEFBrowserApp::OnBeforeCommandLineProcessing(const CefString & ProcessType,CefRefPtr<CefCommandLine> CommandLine)
```

AST · строки 30–94

```
32 Если (bCEFGPUAcceleration)
34   Вызывает UE_LOGF(LogCEFBrowser, Log, "CEF GPU acceleration enabled")
35   Вызывает CommandLine->AppendSwitch("enable-gpu")
36   Вызывает CommandLine->AppendSwitch("enable-gpu-compositing")
38   Ветка препроцессора — #if PLATFORM_WINDOWS
41     Объявляет — const uint64_t AdapterLuid = FCEFWebBrowserWindowRHIHelper::GetRHIAdapterLuid();
42     Если (AdapterLuid)
44       Вызывает CommandLine->AppendSwitchWithValue("use-angle", "d3d11")
45       Вызывает CommandLine->AppendSwitchWithValue("use-adapter-luid", *FString::Printf(TEXT("%u,%u"), static_cast<uint32_t>(AdapterLuid >> 32), static_cast<uint32_t>(AdapterLuid & 0xFFFFFFFF)))
51 Иначе
53   Вызывает UE_LOGF(LogCEFBrowser, Log, "CEF GPU acceleration disabled")
54   Вызывает CommandLine->AppendSwitch("disable-gpu")
55   Вызывает CommandLine->AppendSwitch("disable-gpu-compositing")
58 Ветка препроцессора — #if PLATFORM_LINUX
59   Вызывает CommandLine->AppendSwitchWithValue("ozone-platform", "headless")
62   Ветка препроцессора — #if 0
63     Вызывает CommandLine->AppendSwitchWithValue("use-gl", "angle")
64     Вызывает CommandLine->AppendSwitchWithValue("use-angle", "vulkan")
65     Вызывает CommandLine->AppendSwitchWithValue("use-vulkan", "native")
66     Вызывает CommandLine->AppendSwitchWithValue("enable-features", "Vulkan")
67     Ветка препроцессора — #else
68       Вызывает CommandLine->AppendSwitchWithValue("use-gl", "angle")
69       Вызывает CommandLine->AppendSwitchWithValue("use-angle", "gl")
73 Вызывает CommandLine->AppendSwitch("enable-begin-frame-scheduling")
74 Вызывает CommandLine->AppendSwitch("disable-pinch")
77 Вызывает CommandLine->AppendSwitch("disable-background-networking")
78 Вызывает CommandLine->AppendSwitch("disable-component-update")
79 Вызывает CommandLine->AppendSwitch("disable-domain-reliability")
80 Вызывает CommandLine->AppendSwitch("disable-extensions")
81 Вызывает CommandLine->AppendSwitch("disable-gpu-shader-disk-cache")
82 Вызывает CommandLine->AppendSwitch("disable-sync")
84 Ветка препроцессора — #if PLATFORM_MAC
85   Вызывает CommandLine->AppendSwitch("use-mock-keychain")
88 Вызывает CommandLine->AppendSwitchWithValue("ipc-connection-timeout", "120")
89 Вызывает CommandLine->AppendSwitchWithValue("test-memory-log-delay-in-minutes", "10000")
```

<a id="sym-1601476"></a>

## FCEFBrowserApp::OnScheduleMessagePumpWork

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserApp.cpp, строка 96 · function

```
void FCEFBrowserApp::OnScheduleMessagePumpWork(int64_t delay_ms)
```

AST · строки 96–107

```
98 Объявляет — FScopeLock Lock(&MessagePumpCountdownCS);
102 Если (delay_ms < 0)
104   Записывает в delay_ms значение 0
106 Записывает в MessagePumpCountdown значение delay_ms
```

<a id="sym-1601477"></a>

## FCEFBrowserApp::TickMessagePump

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserApp.cpp, строка 109 · function

```
bool FCEFBrowserApp::TickMessagePump(float DeltaTime,bool bForce)
```

AST · строки 109–160

```
111 Объявляет — bool bPump = false;
113 Объявляет — FScopeLock Lock(&MessagePumpCountdownCS);
116 Если (MessagePumpCountdown >= 0)
118   Обновляет MessagePumpCountdown операцией -= с (DeltaTime * 1000)
119   Если (MessagePumpCountdown <= 0)
121     Записывает в bPump значение true
124   Если (bPump || bForce)
127     Записывает в MessagePumpCountdown значение -1
132 Ветка препроцессора — #ifdef DEBUG_CEFMESSAGELOOP_FRAMERATE
133   Объявляет — static float SecondsFrameRate = 0;
134   Объявляет — static int NumFrames = 0;
135   Обновляет SecondsFrameRate операцией += с DeltaTime
137 Если (bPump || bForce)
139   Ветка препроцессора — #ifdef DEBUG_CEFMESSAGELOOP_FRAMERATE
140     Операция — ++NumFrames
141     Если (NumFrames % 100 == 0 || SecondsFrameRate > 5.0f)
143       Вызывает UE_LOGF(LogCEFBrowser, Log, "CefDoMessageLoopWork call Frame Rate %0.2f", NumFrames / std::max(SecondsFrameRate, 0.01f))
144       Записывает в SecondsFrameRate значение 0
145       Записывает в NumFrames значение 0
148     Объявляет — static double LastTickTime = FPlatformTime::Seconds();
149     Объявляет — double BeforeSec = FPlatformTime::Seconds();
151   Вызывает CefDoMessageLoopWork()
152   Ветка препроцессора — #ifdef DEBUG_CEFMESSAGELOOP_FRAMERATE
153     Объявляет — double AfterSec = FPlatformTime::Seconds();
154     Вызывает UE_LOGF(LogCEFBrowser, Verbose, "FCEFBrowserApp::TickMessagePump %u ms %u ms %ls", static_cast<uint32_t>((BeforeSec - LastTickTime) * 1000), static_cast<uint32_t>((AfterSec - BeforeSec) * 1000), bForce ? TEXT("FORCED") : TEXT(""))
155     Записывает в LastTickTime значение BeforeSec
157   Возвращает true
159 Возвращает false
```

<a id="sym-1601478"></a>

## FCEFBrowserApp::OnAlreadyRunningAppRelaunch

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserApp.cpp, строка 162 · function

```
bool FCEFBrowserApp::OnAlreadyRunningAppRelaunch(CefRefPtr<CefCommandLine> CommandLine,const CefString & CurrentDirectory)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 162–166

```
165 Возвращает true
```

<a id="sym-1601479"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserApp.h, строка 12 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogCEFBrowser,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1601480"></a>

## FCEFBrowserApp::FCEFBrowserApp

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserApp.h, строка 25 · prototype

```
FCEFBrowserApp::FCEFBrowserApp()
```

[Разбор связанной реализации](symbols-1602.md#sym-1601473)

Комментарий исходника

```
Default Constructor
```

<a id="sym-1601481"></a>

## FCEFBrowserApp::TickMessagePump

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserApp.h, строка 28 · prototype

```
bool FCEFBrowserApp::TickMessagePump(float DeltaTime,bool bForce)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601477)

Комментарий исходника

```
Used to pump the CEF message loop whenever OnScheduleMessagePumpWork is triggered
```

<a id="sym-1601482"></a>

## FCEFBrowserApp::GetBrowserProcessHandler

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserApp.h, строка 32 · function

```
CefRefPtr<CefBrowserProcessHandler> FCEFBrowserApp::GetBrowserProcessHandler()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 32–32

```
32 Возвращает this
```

<a id="sym-1601483"></a>

## FCEFBrowserApp::OnBeforeCommandLineProcessing

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserApp.h, строка 33 · prototype

```
void FCEFBrowserApp::OnBeforeCommandLineProcessing(const CefString & ProcessType,CefRefPtr<CefCommandLine> CommandLine)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601475)

<a id="sym-1601484"></a>

## FCEFBrowserApp::OnBeforeChildProcessLaunch

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserApp.h, строка 35 · prototype

```
void FCEFBrowserApp::OnBeforeChildProcessLaunch(CefRefPtr<CefCommandLine> CommandLine)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601474)

Комментарий исходника

```
CefBrowserProcessHandler methods:
```

<a id="sym-1601485"></a>

## FCEFBrowserApp::OnScheduleMessagePumpWork

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserApp.h, строка 36 · prototype

```
void FCEFBrowserApp::OnScheduleMessagePumpWork(int64_t delay_ms)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601476)

<a id="sym-1601486"></a>

## FCEFBrowserApp::OnAlreadyRunningAppRelaunch

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserApp.h, строка 37 · prototype

```
bool FCEFBrowserApp::OnAlreadyRunningAppRelaunch(CefRefPtr<CefCommandLine> CommandLine,const CefString & CurrentDirectory)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601478)

<a id="sym-1601487"></a>

## FCEFBrowserApp::IMPLEMENT_REFCOUNTING

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserApp.h, строка 40 · prototype

```
FCEFBrowserApp::IMPLEMENT_REFCOUNTING(FCEFBrowserApp)
```

[Одноимённые определения макроса](macros.md#macro-662)

Комментарий исходника

```
Include the default reference counting implementation.
```

<a id="sym-1601488"></a>

## FCEFBrowserByteResource::FCEFBrowserByteResource

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserByteResource.cpp, строка 7 · function

```
FCEFBrowserByteResource::FCEFBrowserByteResource(const CefRefPtr<CefPostDataElement> & PostData,const FString & InMimeType)
```

AST · строки 7–18

```
8 Инициализирует — : Position(0) , Buffer(nullptr) , MimeType(InMimeType)
12 Записывает в Size значение PostData->GetBytesCount()
13 Если (Size > 0)
15   Записывает в Buffer значение new unsigned char[Size]
16   Вызывает PostData->GetBytes(Size, Buffer)
```

<a id="sym-1601489"></a>

## FCEFBrowserByteResource::~FCEFBrowserByteResource

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserByteResource.cpp, строка 20 · function

```
FCEFBrowserByteResource::~FCEFBrowserByteResource()
```

AST · строки 20–23

```
22 Операция — delete[] Buffer
```

<a id="sym-1601490"></a>

## FCEFBrowserByteResource::Cancel

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserByteResource.cpp, строка 25 · function

```
void FCEFBrowserByteResource::Cancel()
```

AST · строки 25–28

```
26 Пустое тело функции.
```

<a id="sym-1601491"></a>

## FCEFBrowserByteResource::GetResponseHeaders

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserByteResource.cpp, строка 30 · function

```
void FCEFBrowserByteResource::GetResponseHeaders(CefRefPtr<CefResponse> Response,int64_t & ResponseLength,CefString & RedirectUrl)
```

AST · строки 30–36

```
32 Вызывает Response->SetMimeType(TCHAR_TO_WCHAR(*MimeType))
33 Вызывает Response->SetStatus(200)
34 Вызывает Response->SetStatusText("OK")
35 Записывает в ResponseLength значение Size
```

<a id="sym-1601492"></a>

## FCEFBrowserByteResource::ProcessRequest

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserByteResource.cpp, строка 38 · function

```
bool FCEFBrowserByteResource::ProcessRequest(CefRefPtr<CefRequest> Request,CefRefPtr<CefCallback> Callback)
```

AST · строки 38–42

```
40 Вызывает Callback->Continue()
41 Возвращает true
```

<a id="sym-1601493"></a>

## FCEFBrowserByteResource::ReadResponse

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserByteResource.cpp, строка 44 · function

```
bool FCEFBrowserByteResource::ReadResponse(void * DataOut,int BytesToRead,int & BytesRead,CefRefPtr<CefCallback> Callback)
```

AST · строки 44–55

```
46 Объявляет — int32 BytesLeft = Size - Position;
47 Записывает в BytesRead значение BytesLeft >= BytesToRead ? BytesToRead : BytesLeft
48 Если (BytesRead > 0)
50   Вызывает FMemory::Memcpy(DataOut, Buffer + Position, BytesRead)
51   Обновляет Position операцией += с BytesRead
52   Возвращает true
54 Возвращает false
```

<a id="sym-1601494"></a>

## FCEFBrowserByteResource::FCEFBrowserByteResource

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserByteResource.h, строка 23 · prototype

```
FCEFBrowserByteResource::FCEFBrowserByteResource(const CefRefPtr<CefPostDataElement> & PostData,const FString & InMimeType)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601488)

<a id="sym-1601495"></a>

## FCEFBrowserByteResource::~FCEFBrowserByteResource

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserByteResource.h, строка 24 · prototype

```
FCEFBrowserByteResource::~FCEFBrowserByteResource()
```

[Разбор связанной реализации](symbols-1602.md#sym-1601489)

<a id="sym-1601496"></a>

## FCEFBrowserByteResource::Cancel

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserByteResource.h, строка 27 · prototype

```
void FCEFBrowserByteResource::Cancel()
```

[Разбор связанной реализации](symbols-1602.md#sym-1601490)

Комментарий исходника

```
CefResourceHandler interface
```

<a id="sym-1601497"></a>

## FCEFBrowserByteResource::GetResponseHeaders

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserByteResource.h, строка 28 · prototype

```
void FCEFBrowserByteResource::GetResponseHeaders(CefRefPtr<CefResponse> Response,int64_t & ResponseLength,CefString & RedirectUrl)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601491)

<a id="sym-1601498"></a>

## FCEFBrowserByteResource::ProcessRequest

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserByteResource.h, строка 29 · prototype

```
bool FCEFBrowserByteResource::ProcessRequest(CefRefPtr<CefRequest> Request,CefRefPtr<CefCallback> Callback)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601492)

<a id="sym-1601499"></a>

## FCEFBrowserByteResource::ReadResponse

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserByteResource.h, строка 30 · prototype

```
bool FCEFBrowserByteResource::ReadResponse(void * DataOut,int BytesToRead,int & BytesRead,CefRefPtr<CefCallback> Callback)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601493)

<a id="sym-1601500"></a>

## FCEFBrowserByteResource::IMPLEMENT_REFCOUNTING

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserByteResource.h, строка 39 · prototype

```
FCEFBrowserByteResource::IMPLEMENT_REFCOUNTING(FCEFBrowserByteResource)
```

[Одноимённые определения макроса](macros.md#macro-662)

Комментарий исходника

```
Include the default reference counting implementation.
```

<a id="sym-1601501"></a>

## FCEFBrowserClosureTask::FCEFBrowserClosureTask

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserClosureTask.h, строка 15 · function

```
FCEFBrowserClosureTask::FCEFBrowserClosureTask(CefRefPtr<CefBaseRefCounted> InHandle,TFunction<void ()> InClosure)
```

AST · строки 15–18

```
16 Инициализирует — : Handle(InHandle) , Closure(InClosure)
18 Пустое тело функции.
```

<a id="sym-1601502"></a>

## FCEFBrowserClosureTask::Execute

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserClosureTask.h, строка 20 · function

```
void FCEFBrowserClosureTask::Execute()
```

Передаёт управление Closure без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 20–23

```
22 Вызывает Closure()
```

<a id="sym-1601503"></a>

## FCEFBrowserClosureTask::IMPLEMENT_REFCOUNTING

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserClosureTask.h, строка 28 · prototype

```
FCEFBrowserClosureTask::IMPLEMENT_REFCOUNTING(FCEFBrowserClosureTask)
```

[Одноимённые определения макроса](macros.md#macro-662)

<a id="sym-1601504"></a>

## LogCEFLoad

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserHandler.cpp, строка 27 · function

```
void LogCEFLoad(const FString & Msg,CefRefPtr<CefRequest> Request)
```

AST · строки 27–35

```
29 Объявляет — auto url = Request->GetURL();
30 Объявляет — auto type = Request->GetResourceType();
31 Если (type == CefRequest::ResourceType::RT_MAIN_FRAME || type == CefRequest::ResourceType::RT_XHR || type == CefRequest::ResourceType::RT_SUB_RESOURCE|| type == CefRequest::ResourceType::RT_SUB_FRAME)
33   Вызывает GLog->Logf(ELogVerbosity::Display, TEXT("%s :%s type:%s"), *Msg, url.c_str(), *ResourceTypeToString(type))
```

<a id="sym-1601505"></a>

## FCEFBrowserHandler::FCEFBrowserHandler

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserHandler.cpp, строка 45 · function

```
FCEFBrowserHandler::FCEFBrowserHandler(bool InUseTransparency,bool InInterceptLoadRequests,const TArray<FString> & InAltRetryDomains,const TArray<FString> & InAuthorizationHeaderAllowListURLS)
```

AST · строки 45–54

```
46 Инициализирует — : bUseTransparency(InUseTransparency), bAllowAllCookies(false), bInterceptLoadRequests(InInterceptLoadRequests), AltRetryDomains(InAltRetryDomains), AuthorizationHeaderAllowListURLS(InAuthorizationHeaderAllowListURLS)
53 Записывает в bAllowAllCookies значение FParse::Param(FCommandLine::Get(), TEXT("CefAllowAllCookies"))
```

<a id="sym-1601506"></a>

## FCEFBrowserHandler::OnTitleChange

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserHandler.cpp, строка 56 · function

```
void FCEFBrowserHandler::OnTitleChange(CefRefPtr<CefBrowser> Browser,const CefString & Title)
```

AST · строки 56–64

```
58 Объявляет — TSharedPtr<FCEFWebBrowserWindow> BrowserWindow = BrowserWindowPtr.Pin();
60 Если (BrowserWindow.IsValid())
62   Вызывает BrowserWindow->SetTitle(Title)
```

<a id="sym-1601507"></a>

## FCEFBrowserHandler::OnAddressChange

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserHandler.cpp, строка 66 · function

```
void FCEFBrowserHandler::OnAddressChange(CefRefPtr<CefBrowser> Browser,CefRefPtr<CefFrame> Frame,const CefString & Url)
```

AST · строки 66–77

```
68 Если (Frame->IsMain())
70   Объявляет — TSharedPtr<FCEFWebBrowserWindow> BrowserWindow = BrowserWindowPtr.Pin();
72   Если (BrowserWindow.IsValid())
74     Вызывает BrowserWindow->SetUrl(Url)
```

<a id="sym-1601508"></a>

## FCEFBrowserHandler::OnTooltip

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserHandler.cpp, строка 79 · function

```
bool FCEFBrowserHandler::OnTooltip(CefRefPtr<CefBrowser> Browser,CefString & Text)
```

AST · строки 79–88

```
81 Объявляет — TSharedPtr<FCEFWebBrowserWindow> BrowserWindow = BrowserWindowPtr.Pin();
82 Если (BrowserWindow.IsValid())
84   Вызывает BrowserWindow->SetToolTip(Text)
87 Возвращает false
```

<a id="sym-1601509"></a>

## FCEFBrowserHandler::OnConsoleMessage

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserHandler.cpp, строка 90 · function

```
bool FCEFBrowserHandler::OnConsoleMessage(CefRefPtr<CefBrowser> Browser,cef_log_severity_t level,const CefString & Message,const CefString & Source,int Line)
```

AST · строки 90–95

```
92 Вызывает ConsoleMessageDelegate.ExecuteIfBound(Browser, level, Message, Source, Line)
94 Возвращает false
```

<a id="sym-1601510"></a>

## FCEFBrowserHandler::OnAfterCreated

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserHandler.cpp, строка 97 · function

```
void FCEFBrowserHandler::OnAfterCreated(CefRefPtr<CefBrowser> Browser)
```

AST · строки 97–132

```
99 Если (Browser->IsPopup())
101   Объявляет — TSharedPtr<FCEFWebBrowserWindow> BrowserWindowParent = ParentHandler.get() ? ParentHandler->BrowserWindowPtr.Pin() : nullptr;
102   Если (BrowserWindowParent.IsValid() && ParentHandler->OnCreateWindow().IsBound())
104     Объявляет — TSharedPtr<FWebBrowserWindowInfo> NewBrowserWindowInfo = MakeShareable(new FWebBrowserWindowInfo(Browser, this));
105     Объявляет — TSharedPtr<IWebBrowserWindow> NewBrowserWindow = IWebBrowserModule::Get().GetSingleton()->CreateBrowserWindow( BrowserWindowParent, NewBrowserWindowInfo );
112     Объявляет — TSharedPtr<FCEFWebBrowserWindow> HandlerSpecificBrowserWindow = StaticCastSharedPtr<FCEFWebBrowserWindow>(NewBrowserWindow);
113     Записывает в BrowserWindowPtr значение HandlerSpecificBrowserWindow
117     Объявляет — bool bUIWindowCreated = ParentHandler->OnCreateWindow().Execute(TWeakPtr<IWebBrowserWindow>(NewBrowserWindow), TWeakPtr<IWebBrowserPopupFeatures>(BrowserPopupFeatures));
118     Если (!bUIWindowCreated)
120       Вызывает NewBrowserWindow->CloseBrowser(true)
122     Иначе
124       Вызывает checkf(!NewBrowserWindow.IsUnique(), TEXT("Handler indicated that new window UI was created, but failed to save the new WebBrowserWindow instance."))
127   Иначе
129     Вызывает Browser->GetHost()->CloseBrowser(true)
```

<a id="sym-1601511"></a>

## FCEFBrowserHandler::DoClose

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserHandler.cpp, строка 134 · function

```
bool FCEFBrowserHandler::DoClose(CefRefPtr<CefBrowser> Browser)
```

AST · строки 134–162

```
136 Объявляет — TSharedPtr<FCEFWebBrowserWindow> BrowserWindow = BrowserWindowPtr.Pin();
137 Если (BrowserWindow.IsValid())
139   Вызывает BrowserWindow->OnBrowserClosing()
141 Ветка препроцессора — #if PLATFORM_WINDOWS
143   Объявляет — HWND NativeWindowHandle = Browser->GetHost()->GetWindowHandle();
144   Если (NativeWindowHandle != nullptr)
146     Объявляет — HWND ParentWindow = ::GetParent(NativeWindowHandle);
148     Если (ParentWindow)
150       Объявляет — HWND FocusHandle = ::GetFocus();
151       Если (FocusHandle && (FocusHandle == NativeWindowHandle || ::IsChild(NativeWindowHandle, FocusHandle)))
154         Вызывает ::SetFocus(ParentWindow)
157       Вызывает ::SetParent(NativeWindowHandle, nullptr)
161 Возвращает false
```

<a id="sym-1601512"></a>

## FCEFBrowserHandler::OnBeforeClose

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserHandler.cpp, строка 164 · function

```
void FCEFBrowserHandler::OnBeforeClose(CefRefPtr<CefBrowser> Browser)
```

AST · строки 164–172

```
166 Объявляет — TSharedPtr<FCEFWebBrowserWindow> BrowserWindow = BrowserWindowPtr.Pin();
167 Если (BrowserWindow.IsValid())
169   Вызывает BrowserWindow->OnBrowserClosed()
```

<a id="sym-1601513"></a>

## FCEFBrowserHandler::OnBeforePopup

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserHandler.cpp, строка 174 · function

```
bool FCEFBrowserHandler::OnBeforePopup(CefRefPtr<CefBrowser> Browser,CefRefPtr<CefFrame> Frame,const CefString & TargetUrl,const CefString & TargetFrameName,const CefPopupFeatures & PopupFeatures,CefWindowInfo & OutWindowInfo,CefRefPtr<CefClient> & OutClient,CefBrowserSettings & OutSettings,bool * OutNoJavascriptAccess)
```

AST · строки 174–228

```
176 Объявляет — FString URL = WCHAR_TO_TCHAR(TargetUrl.ToWString().c_str());
177 Объявляет — FString FrameName = WCHAR_TO_TCHAR(TargetFrameName.ToWString().c_str());
182 Если ((OnBeforePopup().IsBound() && OnBeforePopup().Execute(URL, FrameName)) || !OnCreateWindow().IsBound())
184   Возвращает true
186 Иначе
188   Объявляет — TSharedPtr<FCEFBrowserPopupFeatures> NewBrowserPopupFeatures = MakeShareable(new FCEFBrowserPopupFeatures(PopupFeatures));
189   Объявляет — bool bIsDevtools = URL.Contains(TEXT("chrome-devtools"));
190   Объявляет — bool shouldUseTransparency = bIsDevtools ? false : bUseTransparency;
191   Вызывает NewBrowserPopupFeatures->SetResizable(bIsDevtools)
193   Объявляет — cef_color_t Alpha = shouldUseTransparency ? 0 : CefColorGetA(OutSettings.background_color);
194   Объявляет — cef_color_t R = CefColorGetR(OutSettings.background_color);
195   Объявляет — cef_color_t G = CefColorGetG(OutSettings.background_color);
196   Объявляет — cef_color_t B = CefColorGetB(OutSettings.background_color);
197   Записывает в OutSettings.background_color значение CefColorSetARGB(Alpha, R, G, B)
199   Объявляет — CefRefPtr<FCEFBrowserHandler> NewHandler(new FCEFBrowserHandler(shouldUseTransparency, true /*InterceptLoadRequests*/));
200   Записывает в NewHandler->ParentHandler значение this
201   Вызывает NewHandler->SetPopupFeatures(NewBrowserPopupFeatures)
202   Записывает в OutClient значение NewHandler
205   Ветка препроцессора — #if PLATFORM_LINUX
206     Вызывает OutWindowInfo.SetAsWindowless(kNullWindowHandle)
207     Ветка препроцессора — #elif PLATFORM_WINDOWS
208       Вызывает OutWindowInfo.SetAsWindowless(kNullWindowHandle)
209       Записывает в OutWindowInfo.shared_texture_enabled значение 0
210       Ветка препроцессора — #elif PLATFORM_MAC
211         Вызывает OutWindowInfo.SetAsWindowless(kNullWindowHandle)
212         Объявляет — TSharedPtr<FCEFWebBrowserWindow> BrowserWindow = BrowserWindowPtr.Pin();
213         Если (BrowserWindow.IsValid())
215           Записывает в OutWindowInfo.shared_texture_enabled значение BrowserWindow->UsingAcceleratedPaint() ? 1 : 0
217         Иначе
219           Записывает в OutWindowInfo.shared_texture_enabled значение 0
221         Ветка препроцессора — #else
222           Вызывает OutWindowInfo.SetAsWindowless(kNullWindowHandle)
226   Возвращает false
```

<a id="sym-1601514"></a>

## FCEFBrowserHandler::OnCertificateError

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserHandler.cpp, строка 230 · function

```
bool FCEFBrowserHandler::OnCertificateError(CefRefPtr<CefBrowser> Browser,cef_errorcode_t CertError,const CefString & RequestUrl,CefRefPtr<CefSSLInfo> SslInfo,CefRefPtr<CefCallback> Callback)
```

AST · строки 230–236

```
233 Объявляет — CefString ErrorText = "Certificate error";
234 Вызывает OnLoadError(Browser, Browser->GetMainFrame(), CertError, ErrorText, RequestUrl)
235 Возвращает false
```

<a id="sym-1601515"></a>

## FCEFBrowserHandler::OnLoadError

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserHandler.cpp, строка 238 · function

```
void FCEFBrowserHandler::OnLoadError(CefRefPtr<CefBrowser> Browser,CefRefPtr<CefFrame> Frame,CefLoadHandler::ErrorCode InErrorCode,const CefString & ErrorText,const CefString & FailedUrl)
```

AST · строки 238–262

```
241 Если (Frame->IsMain())
243   Объявляет — TSharedPtr<FCEFWebBrowserWindow> BrowserWindow = BrowserWindowPtr.Pin();
245   Если (BrowserWindow.IsValid())
247     Если (AltRetryDomains.Num() > 0 && AltRetryDomainIdx < (uint32)AltRetryDomains.Num())
249       Объявляет — FString Url = WCHAR_TO_TCHAR(FailedUrl.ToWString().c_str());
250       Объявляет — FString OriginalUrlDomain = FPlatformHttp::GetUrlDomain(Url);
251       Если (!OriginalUrlDomain.IsEmpty())
253         Объявляет — const FString NewUrl(Url.Replace(*OriginalUrlDomain, *AltRetryDomains[AltRetryDomainIdx++]));
254         Вызывает BrowserWindow->LoadURL(NewUrl)
255         Завершает вызов без значения
259     Вызывает BrowserWindow->NotifyDocumentError(InErrorCode, ErrorText, FailedUrl)
```

<a id="sym-1601516"></a>

## FCEFBrowserHandler::OnLoadStart

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserHandler.cpp, строка 264 · function

```
void FCEFBrowserHandler::OnLoadStart(CefRefPtr<CefBrowser> Browser,CefRefPtr<CefFrame> Frame,TransitionType CefTransitionType)
```

AST · строки 264–266

```
265 Пустое тело функции.
```

<a id="sym-1601517"></a>

## FCEFBrowserHandler::OnLoadingStateChange

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserHandler.cpp, строка 268 · function

```
void FCEFBrowserHandler::OnLoadingStateChange(CefRefPtr<CefBrowser> Browser,bool bIsLoading,bool bCanGoBack,bool bCanGoForward)
```

AST · строки 268–276

```
270 Объявляет — TSharedPtr<FCEFWebBrowserWindow> BrowserWindow = BrowserWindowPtr.Pin();
272 Если (BrowserWindow.IsValid())
274   Вызывает BrowserWindow->NotifyDocumentLoadingStateChange(bIsLoading)
```

<a id="sym-1601518"></a>

## FCEFBrowserHandler::GetRootScreenRect

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserHandler.cpp, строка 278 · function

```
bool FCEFBrowserHandler::GetRootScreenRect(CefRefPtr<CefBrowser> Browser,CefRect & Rect)
```

AST · строки 278–291

```
280 Если (CefCurrentlyOn(TID_UI) && FSlateApplication::IsInitialized())
283   Объявляет — FDisplayMetrics DisplayMetrics;
284   Вызывает FSlateApplication::Get().GetDisplayMetrics(DisplayMetrics)
285   Записывает в Rect.width значение DisplayMetrics.PrimaryDisplayWidth
286   Записывает в Rect.height значение DisplayMetrics.PrimaryDisplayHeight
287   Возвращает true
290 Возвращает false
```

<a id="sym-1601519"></a>

## FCEFBrowserHandler::GetViewRect

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserHandler.cpp, строка 293 · function

```
void FCEFBrowserHandler::GetViewRect(CefRefPtr<CefBrowser> Browser,CefRect & Rect)
```

AST · строки 293–307

```
295 Объявляет — TSharedPtr<FCEFWebBrowserWindow> BrowserWindow = BrowserWindowPtr.Pin();
297 Если (BrowserWindow.IsValid())
299   Вызывает BrowserWindow->GetViewRect(Rect)
301 Иначе
304   Записывает в Rect.x значение Rect.y = 0
305   Записывает в Rect.width значение Rect.height = 1
```

<a id="sym-1601520"></a>

## FCEFBrowserHandler::OnPaint

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserHandler.cpp, строка 309 · function

```
void FCEFBrowserHandler::OnPaint(CefRefPtr<CefBrowser> Browser,PaintElementType Type,const RectList & DirtyRects,const void * Buffer,int Width,int Height)
```

AST · строки 309–317

```
311 Объявляет — TSharedPtr<FCEFWebBrowserWindow> BrowserWindow = BrowserWindowPtr.Pin();
313 Если (BrowserWindow.IsValid())
315   Вызывает BrowserWindow->OnPaint(Type, DirtyRects, Buffer, Width, Height)
```

<a id="sym-1601521"></a>

## FCEFBrowserHandler::OnAcceleratedPaint

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserHandler.cpp, строка 319 · function

```
void FCEFBrowserHandler::OnAcceleratedPaint(CefRefPtr<CefBrowser> Browser,PaintElementType Type,const RectList & DirtyRects,const CefAcceleratedPaintInfo & SharedHandle)
```

AST · строки 319–327

```
321 Объявляет — TSharedPtr<FCEFWebBrowserWindow> BrowserWindow = BrowserWindowPtr.Pin();
323 Если (BrowserWindow.IsValid())
325   Вызывает BrowserWindow->OnAcceleratedPaint(Type, DirtyRects, SharedHandle)
```

<a id="sym-1601522"></a>

## FCEFBrowserHandler::OnCursorChange

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserHandler.cpp, строка 329 · function

```
bool FCEFBrowserHandler::OnCursorChange(CefRefPtr<CefBrowser> Browser,CefCursorHandle Cursor,cef_cursor_type_t Type,const CefCursorInfo & CustomCursorInfo)
```

AST · строки 329–338

```
331 Объявляет — TSharedPtr<FCEFWebBrowserWindow> BrowserWindow = BrowserWindowPtr.Pin();
333 Если (BrowserWindow.IsValid())
335   Возвращает BrowserWindow->OnCursorChange(Cursor, Type, CustomCursorInfo)
337 Возвращает false
```

<a id="sym-1601523"></a>

## FCEFBrowserHandler::OnPopupShow

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserHandler.cpp, строка 340 · function

```
void FCEFBrowserHandler::OnPopupShow(CefRefPtr<CefBrowser> Browser,bool bShow)
```

AST · строки 340–349

```
342 Объявляет — TSharedPtr<FCEFWebBrowserWindow> BrowserWindow = BrowserWindowPtr.Pin();
344 Если (BrowserWindow.IsValid())
346   Вызывает BrowserWindow->ShowPopupMenu(bShow)
```

<a id="sym-1601524"></a>

## FCEFBrowserHandler::OnPopupSize

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserHandler.cpp, строка 351 · function

```
void FCEFBrowserHandler::OnPopupSize(CefRefPtr<CefBrowser> Browser,const CefRect & Rect)
```

AST · строки 351–359

```
353 Объявляет — TSharedPtr<FCEFWebBrowserWindow> BrowserWindow = BrowserWindowPtr.Pin();
355 Если (BrowserWindow.IsValid())
357   Вызывает BrowserWindow->SetPopupMenuPosition(Rect)
```

<a id="sym-1601525"></a>

## FCEFBrowserHandler::GetScreenInfo

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserHandler.cpp, строка 361 · function

```
bool FCEFBrowserHandler::GetScreenInfo(CefRefPtr<CefBrowser> Browser,CefScreenInfo & ScreenInfo)
```

AST · строки 361–381

```
363 Объявляет — TSharedPtr<FWebBrowserWindow> BrowserWindow = BrowserWindowPtr.Pin();
364 Записывает в ScreenInfo.depth значение 24
366 Если (BrowserWindow.IsValid() && BrowserWindow->GetParentWindow().IsValid())
368   Записывает в ScreenInfo.device_scale_factor значение BrowserWindow->GetParentWindow()->GetNativeWindow()->GetDPIScaleFactor()
370 Иначе
370   Если (!IWebBrowserModule::Get().GetSingleton()->IsShuttingDown())
372     Объявляет — FDisplayMetrics DisplayMetrics;
373     Вызывает FDisplayMetrics::RebuildDisplayMetrics(DisplayMetrics)
374     Записывает в ScreenInfo.device_scale_factor значение FPlatformApplicationMisc::GetDPIScaleFactorAtPoint(DisplayMetrics.PrimaryDisplayWorkAreaRect.Left, DisplayMetrics.PrimaryDisplayWorkAreaRect.Top)
376   Иначе
378     Записывает в ScreenInfo.device_scale_factor значение 1.0f
380 Возвращает true
```

<a id="sym-1601526"></a>

## FCEFBrowserHandler::OnImeCompositionRangeChanged

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserHandler.cpp, строка 385 · function

```
void FCEFBrowserHandler::OnImeCompositionRangeChanged(CefRefPtr<CefBrowser> Browser,const CefRange & SelectionRange,const CefRenderHandler::RectList & CharacterBounds)
```

AST · строки 385–392

```
387 Объявляет — TSharedPtr<FCEFWebBrowserWindow> BrowserWindow = BrowserWindowPtr.Pin();
388 Если (BrowserWindow.IsValid())
390   Вызывает BrowserWindow->OnImeCompositionRangeChanged(Browser, SelectionRange, CharacterBounds)
```

<a id="sym-1601527"></a>

## FCEFBrowserHandler::OnTextSelectionChanged

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserHandler.cpp, строка 394 · function

```
void FCEFBrowserHandler::OnTextSelectionChanged(CefRefPtr<CefBrowser> Browser,const CefString & SelectedText,const CefRange & SelectionRange)
```

AST · строки 394–401

```
396 Объявляет — TSharedPtr<FCEFWebBrowserWindow> BrowserWindow = BrowserWindowPtr.Pin();
397 Если (BrowserWindow.IsValid())
399   Вызывает BrowserWindow->OnTextSelectionChanged(Browser, SelectedText, SelectionRange)
```

<a id="sym-1601528"></a>

## FCEFBrowserHandler::OnBeforeResourceLoad

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserHandler.cpp, строка 405 · function

```
CefResourceRequestHandler::ReturnValue FCEFBrowserHandler::OnBeforeResourceLoad(CefRefPtr<CefBrowser> Browser,CefRefPtr<CefFrame> Frame,CefRefPtr<CefRequest> Request,CefRefPtr<CefCallback> Callback)
```

AST · строки 405–492

```
407 Если (Request->IsReadOnly())
409   Вызывает LOG_CEF_LOAD("FCEFBrowserHandler::OnBeforeResourceLoad - readonly")
412   Возвращает RV_CONTINUE
416 Вызывает CefPostTask(TID_UI, new FCEFBrowserClosureTask(this, [=, this]() { const FString LanguageHeaderText("Accept-Language"); const FString LocaleCode = FWebBrowserSingleton::GetCurrentLocaleCode(); CefRequest::HeaderMap HeaderMap; Request->GetHeaderMap(HeaderMap); auto LanguageHeader = HeaderMap.find(TCHAR_TO_WCHAR(*LanguageHeaderText)); if (LanguageHeader != HeaderMap.end()) { (*LanguageHeader).second = TCHAR_TO_WCHAR(*LocaleCode); } else { HeaderMap.insert(std::pair<CefString, CefString>(TCHAR_TO_WCHAR(*LanguageHeaderText), TCHAR_TO_WCHAR(*LocaleCode))); } LOG_CEF_LOAD("FCEFBrowserHandler::OnBeforeResourceLoad"); if (BeforeResourceLoadDelegate.IsBound()) { // Allow appending the Authorization header if this was NOT a RT_XHR type of page load bool bAllowCredentials = URLRequestAllowsCredentials(WCHAR_TO_TCHAR(Request->GetURL().ToWString().c_str())); FRequestHeaders AdditionalHeaders; BeforeResourceLoadDelegate.Execute(Request->GetURL(), Request->GetResourceType(), AdditionalHeaders, bAllowCredentials); for (auto Iter = AdditionalHeaders.CreateConstIterator(); Iter; ++Iter) { const FString& Header = Iter.Key(); const FString& Value = Iter.Value(); HeaderMap.insert(std::pair<CefString, CefString>(TCHAR_TO_WCHAR(*Header), TCHAR_TO_WCHAR(*Value))); } } TSharedPtr<FCEFWebBrowserWindow> BrowserWindow = BrowserWindowPtr.Pin(); if (BrowserWindow.IsValid()) { TOptional<FString> Contents = BrowserWindow->GetResourceContent(Frame, Request); if (Contents.IsSet()) { // pass the text we'd like to come back as a response to the request post data
				CefRefPtr<CefPostData> PostData = CefPostData::Create();
				CefRefPtr<CefPostDataElement> Element = CefPostDataElement::Create();
				FTCHARToUTF8 UTF8String(*Contents.GetValue());
				Element->SetToBytes(UTF8String.Length(), UTF8String.Get());
				PostData->AddElement(Element);
				Request->SetPostData(PostData);

				// Set a custom request header, so we know the mime type if it was specified as a hash on the dummy URL
				std::string Url = Request->GetURL().ToString();
				std::string::size_type HashPos = Url.find_last_of('#'); if (HashPos != std::string::npos) { std::string MimeType = Url.substr(HashPos + 1); HeaderMap.insert(std::pair<CefString, CefString>(TCHAR_TO_WCHAR(TEXT("Content-Type")), MimeType)); } // Change http method to tell GetResourceHandler to return the content Request->SetMethod(TCHAR_TO_WCHAR(*CustomContentMethod)); } } if (Request->IsReadOnly()) { LOG_CEF_LOAD("FCEFBrowserHandler::OnBeforeResourceLoad - readonly"); } else { Request->SetHeaderMap(HeaderMap); } Callback->Continue(); }))
491 Возвращает RV_CONTINUE_ASYNC
```

<a id="sym-1601529"></a>

## FCEFBrowserHandler::OnBeforeResourceLoad::__anon660c54310102

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserHandler.cpp, строка 417 · function

```
FCEFBrowserHandler::OnBeforeResourceLoad::__anon660c54310102()
```

Лямбда AST · строки 417–488

```
416 Захват лямбды — [=, this]
418 Объявляет — const FString LanguageHeaderText("Accept-Language");
419 Объявляет — const FString LocaleCode = FWebBrowserSingleton::GetCurrentLocaleCode();
420 Объявляет — CefRequest::HeaderMap HeaderMap;
421 Вызывает Request->GetHeaderMap(HeaderMap)
422 Объявляет — auto LanguageHeader = HeaderMap.find(TCHAR_TO_WCHAR(*LanguageHeaderText));
423 Если (LanguageHeader != HeaderMap.end())
425   Записывает в (*LanguageHeader).second значение TCHAR_TO_WCHAR(*LocaleCode)
427 Иначе
429   Вызывает HeaderMap.insert(std::pair<CefString, CefString>(TCHAR_TO_WCHAR(*LanguageHeaderText), TCHAR_TO_WCHAR(*LocaleCode)))
432 Вызывает LOG_CEF_LOAD("FCEFBrowserHandler::OnBeforeResourceLoad")
434 Если (BeforeResourceLoadDelegate.IsBound())
437   Объявляет — bool bAllowCredentials = URLRequestAllowsCredentials(WCHAR_TO_TCHAR(Request->GetURL().ToWString().c_str()));
438   Объявляет — FRequestHeaders AdditionalHeaders;
439   Вызывает BeforeResourceLoadDelegate.Execute(Request->GetURL(), Request->GetResourceType(), AdditionalHeaders, bAllowCredentials)
441   Цикл — for (auto Iter = AdditionalHeaders.CreateConstIterator(); Iter; ++Iter)
443     Объявляет — const FString& Header = Iter.Key();
444     Объявляет — const FString& Value = Iter.Value();
446     Вызывает HeaderMap.insert(std::pair<CefString, CefString>(TCHAR_TO_WCHAR(*Header), TCHAR_TO_WCHAR(*Value)))
450 Объявляет — TSharedPtr<FCEFWebBrowserWindow> BrowserWindow = BrowserWindowPtr.Pin();
452 Если (BrowserWindow.IsValid())
454   Объявляет — TOptional<FString> Contents = BrowserWindow->GetResourceContent(Frame, Request);
455   Если (Contents.IsSet())
458     Объявляет — CefRefPtr<CefPostData> PostData = CefPostData::Create();
459     Объявляет — CefRefPtr<CefPostDataElement> Element = CefPostDataElement::Create();
460     Объявляет — FTCHARToUTF8 UTF8String(*Contents.GetValue());
461     Вызывает Element->SetToBytes(UTF8String.Length(), UTF8String.Get())
462     Вызывает PostData->AddElement(Element)
463     Вызывает Request->SetPostData(PostData)
466     Объявляет — std::string Url = Request->GetURL().ToString();
467     Объявляет — std::string::size_type HashPos = Url.find_last_of('#');
468     Если (HashPos != std::string::npos)
470       Объявляет — std::string MimeType = Url.substr(HashPos + 1);
471       Вызывает HeaderMap.insert(std::pair<CefString, CefString>(TCHAR_TO_WCHAR(TEXT("Content-Type")), MimeType))
475     Вызывает Request->SetMethod(TCHAR_TO_WCHAR(*CustomContentMethod))
479 Если (Request->IsReadOnly())
481   Вызывает LOG_CEF_LOAD("FCEFBrowserHandler::OnBeforeResourceLoad - readonly")
483 Иначе
485   Вызывает Request->SetHeaderMap(HeaderMap)
487 Вызывает Callback->Continue()
```

<a id="sym-1601530"></a>

## FCEFBrowserHandler::OnResourceLoadComplete

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserHandler.cpp, строка 494 · function

```
void FCEFBrowserHandler::OnResourceLoadComplete(CefRefPtr<CefBrowser> Browser,CefRefPtr<CefFrame> Frame,CefRefPtr<CefRequest> Request,CefRefPtr<CefResponse> Response,URLRequestStatus Status,int64_t Received_content_length)
```

AST · строки 494–513

```
496 Вызывает LOG_CEF_LOAD("FCEFBrowserHandler::OnResourceLoadComplete")
499 Вызывает CefPostTask(TID_UI, new FCEFBrowserClosureTask(this, [=, this]() { auto resType = Request->GetResourceType(); const FString URL = WCHAR_TO_TCHAR(Request->GetURL().ToWString().c_str()); if (MainFrameLoadTypes.Contains(URL)) { // CEF has a bug where it confuses a MAIN_FRAME load for a XHR one, so fix it up here if we detect it. resType = CefRequest::ResourceType::RT_MAIN_FRAME; } ResourceLoadCompleteDelegate.ExecuteIfBound(Request->GetURL(), resType, Status, Received_content_length); // this load is done, clear the request from our map MainFrameLoadTypes.Remove(URL); }))
```

<a id="sym-1601531"></a>

## FCEFBrowserHandler::OnResourceLoadComplete::__anon660c54310202

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserHandler.cpp, строка 500 · function

```
FCEFBrowserHandler::OnResourceLoadComplete::__anon660c54310202()
```

Лямбда AST · строки 500–512

```
499 Захват лямбды — [=, this]
501 Объявляет — auto resType = Request->GetResourceType();
502 Объявляет — const FString URL = WCHAR_TO_TCHAR(Request->GetURL().ToWString().c_str());
503 Если (MainFrameLoadTypes.Contains(URL))
506   Записывает в resType значение CefRequest::ResourceType::RT_MAIN_FRAME
508 Вызывает ResourceLoadCompleteDelegate.ExecuteIfBound(Request->GetURL(), resType, Status, Received_content_length)
511 Вызывает MainFrameLoadTypes.Remove(URL)
```

<a id="sym-1601532"></a>

## FCEFBrowserHandler::OnResourceRedirect

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserHandler.cpp, строка 515 · function

```
void FCEFBrowserHandler::OnResourceRedirect(CefRefPtr<CefBrowser> browser,CefRefPtr<CefFrame> Frame,CefRefPtr<CefRequest> Request,CefRefPtr<CefResponse> Response,CefString & new_url)
```

AST · строки 515–524

```
517 Вызывает LOG_CEF_LOAD("FCEFBrowserHandler::OnResourceRedirect")
519 Вызывает CefPostTask(TID_UI, new FCEFBrowserClosureTask(this, [=, this]() { // this load is effectively done, clear the request from our map MainFrameLoadTypes.Remove(WCHAR_TO_TCHAR(Request->GetURL().ToWString().c_str())); }))
```

<a id="sym-1601533"></a>

## FCEFBrowserHandler::OnResourceRedirect::__anon660c54310302

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserHandler.cpp, строка 520 · function

```
FCEFBrowserHandler::OnResourceRedirect::__anon660c54310302()
```

Лямбда AST · строки 520–523

```
519 Захват лямбды — [=, this]
522 Вызывает MainFrameLoadTypes.Remove(WCHAR_TO_TCHAR(Request->GetURL().ToWString().c_str()))
```

<a id="sym-1601534"></a>

## FCEFBrowserHandler::OnRenderProcessTerminated

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserHandler.cpp, строка 527 · function

```
void FCEFBrowserHandler::OnRenderProcessTerminated(CefRefPtr<CefBrowser> Browser,TerminationStatus Status,int error_code,const CefString & error_string)
```

AST · строки 527–534

```
529 Объявляет — TSharedPtr<FCEFWebBrowserWindow> BrowserWindow = BrowserWindowPtr.Pin();
530 Если (BrowserWindow.IsValid())
532   Вызывает BrowserWindow->OnRenderProcessTerminated(Status)
```

<a id="sym-1601535"></a>

## FCEFBrowserHandler::OnBeforeBrowse

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserHandler.cpp, строка 536 · function

```
bool FCEFBrowserHandler::OnBeforeBrowse(CefRefPtr<CefBrowser> Browser,CefRefPtr<CefFrame> Frame,CefRefPtr<CefRequest> Request,bool user_gesture,bool IsRedirect)
```

AST · строки 536–559

```
538 Объявляет — CefRequest::ResourceType RequestType = Request->GetResourceType();
541 Если (RequestType == CefRequest::ResourceType::RT_MAIN_FRAME || RequestType == CefRequest::ResourceType::RT_SUB_FRAME || RequestType == CefRequest::ResourceType::RT_SUB_RESOURCE)
544   Вызывает MainFrameLoadTypes.Add(WCHAR_TO_TCHAR(Request->GetURL().ToWString().c_str()), RequestType)
548 Объявляет — TSharedPtr<FCEFWebBrowserWindow> BrowserWindow = BrowserWindowPtr.Pin();
549 Если (BrowserWindow.IsValid())
551   Вызывает LOG_CEF_LOAD("FCEFBrowserHandler::OnBeforeBrowse")
552   Если (BrowserWindow->OnBeforeBrowse(Browser, Frame, Request, user_gesture, IsRedirect))
554     Возвращает true
558 Возвращает false
```

<a id="sym-1601536"></a>

## FCEFBrowserHandler::GetResourceHandler

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserHandler.cpp, строка 561 · function

```
CefRefPtr<CefResourceHandler> FCEFBrowserHandler::GetResourceHandler(CefRefPtr<CefBrowser> Browser,CefRefPtr<CefFrame> Frame,CefRefPtr<CefRequest> Request)
```

AST · строки 561–586

```
564 Если (Request->GetMethod() == TCHAR_TO_WCHAR(*CustomContentMethod))
567   Если (Request->GetPostData() && Request->GetPostData()->GetElementCount() > 0)
570     Объявляет — FString MimeType = "text/html";
571     Объявляет — CefRequest::HeaderMap HeaderMap;
572     Вызывает Request->GetHeaderMap(HeaderMap)
573     Объявляет — auto ContentOverride = HeaderMap.find(TCHAR_TO_WCHAR(TEXT("Content-Type")));
574     Если (ContentOverride != HeaderMap.end())
576       Записывает в MimeType значение WCHAR_TO_TCHAR(ContentOverride->second.ToWString().c_str())
580     Объявляет — CefPostData::ElementVector Elements;
581     Вызывает Request->GetPostData()->GetElements(Elements)
582     Возвращает new FCEFBrowserByteResource(Elements[0], MimeType)
585 Возвращает nullptr
```

<a id="sym-1601537"></a>

## FCEFBrowserHandler::GetResourceRequestHandler

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserHandler.cpp, строка 588 · function

```
CefRefPtr<CefResourceRequestHandler> FCEFBrowserHandler::GetResourceRequestHandler(CefRefPtr<CefBrowser> Browser,CefRefPtr<CefFrame> Frame,CefRefPtr<CefRequest> Request,bool is_navigation,bool is_download,const CefString & request_initiator,bool & disable_default_handling)
```

AST · строки 588–596

```
590 Вызывает LOG_CEF_LOAD("FCEFBrowserHandler::GetResourceRequestHandler")
591 Если (bInterceptLoadRequests)
593   Возвращает this
595 Возвращает nullptr
```

<a id="sym-1601538"></a>

## FCEFBrowserHandler::SetBrowserWindow

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserHandler.cpp, строка 598 · function

```
void FCEFBrowserHandler::SetBrowserWindow(TSharedPtr<FCEFWebBrowserWindow> InBrowserWindow)
```

AST · строки 598–614

```
600 Записывает в BrowserWindowPtr значение InBrowserWindow
602 Если (InBrowserWindow.IsValid())
605   Объявляет — CefRefPtr<CefProcessMessage> SetValueMessage = CefProcessMessage::Create(TCHAR_TO_WCHAR(TEXT("CEF::STARTUP")));
606   Объявляет — CefRefPtr<CefListValue> MessageArguments = SetValueMessage->GetArgumentList();
607   Объявляет — CefRefPtr<CefDictionaryValue> Bindings = InBrowserWindow->GetProcessInfo();
608   Если (Bindings.get())
610     Вызывает MessageArguments->SetDictionary(0, Bindings)
612   Вызывает InBrowserWindow->GetCefBrowser()->GetMainFrame()->SendProcessMessage(PID_RENDERER, SetValueMessage)
```

<a id="sym-1601539"></a>

## FCEFBrowserHandler::OnProcessMessageReceived

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserHandler.cpp, строка 616 · function

```
bool FCEFBrowserHandler::OnProcessMessageReceived(CefRefPtr<CefBrowser> Browser,CefRefPtr<CefFrame> Frame,CefProcessId SourceProcess,CefRefPtr<CefProcessMessage> Message)
```

AST · строки 616–653

```
618 Если (IWebBrowserModule::Get().GetSingleton()->IsShuttingDown())
620   Вызывает UE_LOGF(LogWebBrowser, Warning, "Received a process message while the module is shutting down, ignoring.")
621   Возвращает false
624 Объявляет — bool Retval = false;
625 Объявляет — FString MessageName = WCHAR_TO_TCHAR(Message->GetName().ToWString().c_str());
626 Объявляет — TSharedPtr<FCEFWebBrowserWindow> BrowserWindow = BrowserWindowPtr.Pin();
627 Если (BrowserWindow.IsValid())
629   Если (MessageName.StartsWith(TEXT("CEF::BROWSERCREATED")))
632     Объявляет — CefRefPtr<CefProcessMessage> SetValueMessage = CefProcessMessage::Create(TCHAR_TO_WCHAR(TEXT("CEF::STARTUP")));
633     Объявляет — CefRefPtr<CefListValue> MessageArguments = SetValueMessage->GetArgumentList();
634     Объявляет — CefRefPtr<CefDictionaryValue> Bindings = BrowserWindow->GetProcessInfo();
635     Если (Bindings.get())
637       Вызывает MessageArguments->SetDictionary(0, Bindings)
641     Вызывает CefPostTask(TID_UI, new FCEFBrowserClosureTask(this, [=]() { Frame->SendProcessMessage(PID_RENDERER, SetValueMessage); }))
647   Иначе
649     Записывает в Retval значение BrowserWindow->OnProcessMessageReceived(Browser, Frame, SourceProcess, Message)
652 Возвращает Retval
```

<a id="sym-1601540"></a>

## FCEFBrowserHandler::OnProcessMessageReceived::__anon660c54310402

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserHandler.cpp, строка 642 · function

```
FCEFBrowserHandler::OnProcessMessageReceived::__anon660c54310402()
```

Лямбда AST · строки 642–644

```
641 Захват лямбды — [=]
643 Вызывает Frame->SendProcessMessage(PID_RENDERER, SetValueMessage)
```

<a id="sym-1601541"></a>

## FCEFBrowserHandler::ShowDevTools

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserHandler.cpp, строка 655 · function

```
bool FCEFBrowserHandler::ShowDevTools(const CefRefPtr<CefBrowser> & Browser)
```

AST · строки 655–685

```
657 Объявляет — CefPoint Point;
658 Объявляет — CefString TargetUrl = "chrome-devtools://devtools/devtools.html";
659 Объявляет — CefString TargetFrameName = "devtools";
660 Объявляет — CefPopupFeatures PopupFeatures;
661 Объявляет — CefWindowInfo WindowInfo;
662 Объявляет — CefRefPtr<CefClient> NewClient;
663 Объявляет — CefBrowserSettings BrowserSettings;
664 Объявляет — bool NoJavascriptAccess = false;
666 Записывает в PopupFeatures.xSet значение false
667 Записывает в PopupFeatures.ySet значение false
668 Записывает в PopupFeatures.heightSet значение false
669 Записывает в PopupFeatures.widthSet значение false
670 Записывает в PopupFeatures.isPopup значение true
673 Записывает в BrowserSettings.windowless_frame_rate значение 60
675 Записывает в BrowserSettings.background_color значение CefColorSetARGB(255, 255, 255, 255)
678 Объявляет — bool bSuppressWindowCreation = OnBeforePopup(Browser, Browser->GetFocusedFrame(), TargetUrl, TargetFrameName, PopupFeatures, WindowInfo, NewClient, BrowserSettings, &NoJavascriptAccess);
680 Если (!bSuppressWindowCreation)
682   Вызывает Browser->GetHost()->ShowDevTools(WindowInfo, NewClient, BrowserSettings, Point)
684 Возвращает !bSuppressWindowCreation
```

<a id="sym-1601542"></a>

## FCEFBrowserHandler::OnKeyEvent

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserHandler.cpp, строка 687 · function

```
bool FCEFBrowserHandler::OnKeyEvent(CefRefPtr<CefBrowser> Browser,const CefKeyEvent & Event,CefEventHandle OsEvent)
```

AST с фрагментами · строки 687–751

```
690 Если ( (Event.type == KEYEVENT_RAWKEYDOWN || Event.type == KEYEVENT_KEYDOWN || Event.type == KEYEVENT_CHAR) && #if PLATFORM_MAC (Event.modifiers == (EVENTFLAG_COMMAND_DOWN | EVENTFLAG_SHIFT_DOWN)) && #else (Event.modifiers == (EVENTFLAG_CONTROL_DOWN | EVENTFLAG_SHIFT_DOWN)) && #endif (Event.windows_key_code == 'I' || Event.unmodified_character == 'i' || Event.unmodified_character == 'I') && IWebBrowserModule::Get().GetSingleton()->IsDevToolsShortcutEnabled() )
701   Возвращает ShowDevTools(Browser)
704 Ветка препроцессора — #if PLATFORM_MAC
706   Если ( (Event.type == KEYEVENT_RAWKEYDOWN || Event.type == KEYEVENT_KEYDOWN) && (Event.modifiers & EVENTFLAG_COMMAND_DOWN) != 0 && (Event.modifiers & EVENTFLAG_CONTROL_DOWN) == 0 && (Event.modifiers & EVENTFLAG_ALT_DOWN) == 0 && ( (Event.modifiers & EVENTFLAG_SHIFT_DOWN) == 0 || Event.unmodified_character == 'z' ) )
713     Объявляет — CefRefPtr<CefFrame> Frame = Browser->GetFocusedFrame();
714     Если (Frame)
716       Выбор ветви — switch (Event.unmodified_character)
718         Ветка 'a'
719           Вызывает Frame->SelectAll()
720           Возвращает true
721         Ветка 'c'
722           Вызывает Frame->Copy()
723           Возвращает true
724         Ветка 'v'
725           Вызывает Frame->Paste()
726           Возвращает true
727         Ветка 'x'
728           Вызывает Frame->Cut()
729           Возвращает true
730         Ветка 'z'
731           Если ( (Event.modifiers & EVENTFLAG_SHIFT_DOWN) == 0 )
733             Вызывает Frame->Undo()
735           Иначе
737             Вызывает Frame->Redo()
739           Возвращает true
744 Объявляет — TSharedPtr<FCEFWebBrowserWindow> BrowserWindow = BrowserWindowPtr.Pin();
745 Если (BrowserWindow.IsValid())
747   Возвращает BrowserWindow->OnUnhandledKeyEvent(Event)
750 Возвращает false
```

<a id="sym-1601543"></a>

## FCEFBrowserHandler::OnJSDialog

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserHandler.cpp, строка 753 · function

```
bool FCEFBrowserHandler::OnJSDialog(CefRefPtr<CefBrowser> Browser,const CefString & OriginUrl,JSDialogType DialogType,const CefString & MessageText,const CefString & DefaultPromptText,CefRefPtr<CefJSDialogCallback> Callback,bool & OutSuppressMessage)
```

AST · строки 753–762

```
755 Объявляет — bool Retval = false;
756 Объявляет — TSharedPtr<FCEFWebBrowserWindow> BrowserWindow = BrowserWindowPtr.Pin();
757 Если (BrowserWindow.IsValid())
759   Записывает в Retval значение BrowserWindow->OnJSDialog(DialogType, MessageText, DefaultPromptText, Callback, OutSuppressMessage)
761 Возвращает Retval
```

<a id="sym-1601544"></a>

## FCEFBrowserHandler::OnBeforeUnloadDialog

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserHandler.cpp, строка 764 · function

```
bool FCEFBrowserHandler::OnBeforeUnloadDialog(CefRefPtr<CefBrowser> Browser,const CefString & MessageText,bool IsReload,CefRefPtr<CefJSDialogCallback> Callback)
```

AST · строки 764–773

```
766 Объявляет — bool Retval = false;
767 Объявляет — TSharedPtr<FCEFWebBrowserWindow> BrowserWindow = BrowserWindowPtr.Pin();
768 Если (BrowserWindow.IsValid())
770   Записывает в Retval значение BrowserWindow->OnBeforeUnloadDialog(MessageText, IsReload, Callback)
772 Возвращает Retval
```

<a id="sym-1601545"></a>

## FCEFBrowserHandler::OnResetDialogState

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserHandler.cpp, строка 775 · function

```
void FCEFBrowserHandler::OnResetDialogState(CefRefPtr<CefBrowser> Browser)
```

AST · строки 775–782

```
777 Объявляет — TSharedPtr<FCEFWebBrowserWindow> BrowserWindow = BrowserWindowPtr.Pin();
778 Если (BrowserWindow.IsValid())
780   Вызывает BrowserWindow->OnResetDialogState()
```

<a id="sym-1601546"></a>

## FCEFBrowserHandler::OnBeforeContextMenu

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserHandler.cpp, строка 784 · function

```
void FCEFBrowserHandler::OnBeforeContextMenu(CefRefPtr<CefBrowser> Browser,CefRefPtr<CefFrame> Frame,CefRefPtr<CefContextMenuParams> Params,CefRefPtr<CefMenuModel> Model)
```

AST · строки 784–791

```
786 Объявляет — TSharedPtr<FCEFWebBrowserWindow> BrowserWindow = BrowserWindowPtr.Pin();
787 Если (BrowserWindow.IsValid() && BrowserWindow->OnSuppressContextMenu().IsBound() && BrowserWindow->OnSuppressContextMenu().Execute())
789   Вызывает Model->Clear()
```

<a id="sym-1601547"></a>

## FCEFBrowserHandler::OnDraggableRegionsChanged

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserHandler.cpp, строка 793 · function

```
void FCEFBrowserHandler::OnDraggableRegionsChanged(CefRefPtr<CefBrowser> Browser,CefRefPtr<CefFrame> frame,const std::vector<CefDraggableRegion> & Regions)
```

AST · строки 793–807

```
795 Объявляет — TSharedPtr<FCEFWebBrowserWindow> BrowserWindow = BrowserWindowPtr.Pin();
796 Если (BrowserWindow.IsValid())
798   Объявляет — TArray<FWebBrowserDragRegion> DragRegions;
799   Цикл — for (uint32 Idx = 0; Idx < Regions.size(); Idx++)
801     Вызывает DragRegions.Add(FWebBrowserDragRegion( FIntRect(Regions[Idx].bounds.x, Regions[Idx].bounds.y, Regions[Idx].bounds.x + Regions[Idx].bounds.width, Regions[Idx].bounds.y + Regions[Idx].bounds.height), Regions[Idx].draggable ? true : false))
805   Вызывает BrowserWindow->UpdateDragRegions(DragRegions)
```

<a id="sym-1601548"></a>

## FCEFBrowserHandler::OnFileDialog

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserHandler.cpp, строка 809 · function

```
bool FCEFBrowserHandler::OnFileDialog(CefRefPtr<CefBrowser> Browser,FileDialogMode Mode,const CefString & Title,const CefString & DefaultFilePath,const std::vector<CefString> & AcceptFilters,const std::vector<CefString> & AcceptExtensions,const std::vector<CefString> & AcceptDescriptions,CefRefPtr<CefFileDialogCallback> Callback)
```

AST · строки 809–822

```
811 Объявляет — bool Retval = false;
812 Объявляет — TSharedPtr<FCEFWebBrowserWindow> BrowserWindow = BrowserWindowPtr.Pin();
813 Если (BrowserWindow.IsValid())
815   Записывает в Retval значение BrowserWindow->OnFileDialog(Mode, Title, DefaultFilePath, AcceptFilters, AcceptExtensions, AcceptDescriptions, Callback)
821 Возвращает Retval
```

<a id="sym-1601549"></a>

## FCEFBrowserHandler::GetCookieAccessFilter

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserHandler.cpp, строка 824 · function

```
CefRefPtr<CefCookieAccessFilter> FCEFBrowserHandler::GetCookieAccessFilter(CefRefPtr<CefBrowser> Browser,CefRefPtr<CefFrame> Frame,CefRefPtr<CefRequest> Request)
```

AST · строки 824–841

```
826 Объявляет — FString Url = WCHAR_TO_TCHAR(Request->GetURL().ToWString().c_str());
827 Объявляет — TArray<FString> UrlParts;
828 Если (Url.ParseIntoArray(UrlParts, TEXT("/"), true) >= 2)
830   Если (UrlParts[1].Contains(TEXT(".epicgames.com")) || UrlParts[1].Contains(TEXT(".epicgames.net")))
836     Возвращает this
840 Возвращает nullptr
```

<a id="sym-1601550"></a>

## FCEFBrowserHandler::CanSaveCookie

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserHandler.cpp, строка 843 · function

```
bool FCEFBrowserHandler::CanSaveCookie(CefRefPtr<CefBrowser> browser,CefRefPtr<CefFrame> frame,CefRefPtr<CefRequest> request,CefRefPtr<CefResponse> response,const CefCookie & cookie)
```

AST · строки 843–857

```
845 Если (bAllowAllCookies)
847   Возвращает true
851 Если (CefString(&cookie.name).ToString() == "store-token" || CefString(&cookie.name) == "EPIC_SESSION_DIESEL")
853   Возвращает false
856 Возвращает true
```

<a id="sym-1601551"></a>

## FCEFBrowserHandler::CanSendCookie

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserHandler.cpp, строка 859 · function

```
bool FCEFBrowserHandler::CanSendCookie(CefRefPtr<CefBrowser> Browser,CefRefPtr<CefFrame> Frame,CefRefPtr<CefRequest> Request,const CefCookie & Cookie)
```

AST · строки 859–878

```
861 Если (bAllowAllCookies)
863   Возвращает true
866 Объявляет — FString RequestURL(WCHAR_TO_TCHAR(Request->GetURL().ToWString().c_str()));
867 Объявляет — FString ReffererURL(WCHAR_TO_TCHAR(Request->GetReferrerURL().ToWString().c_str()));
868 Если (ReffererURL.Contains("marketplace-website-node-launcher-") && RequestURL.Contains("graphql.epicgames.com"))
871   Если (CefString(&Cookie.name).ToString() == "ecma")
873     Возвращает false
877 Возвращает true
```

<a id="sym-1601552"></a>

## FCEFBrowserHandler::URLRequestAllowsCredentials

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserHandler.cpp, строка 881 · function

```
bool FCEFBrowserHandler::URLRequestAllowsCredentials(const FString & URL) const
```

AST · строки 881–898

```
884 Если (MainFrameLoadTypes.Find(URL) != nullptr)
886   Возвращает true
890 Перебор — for (const FString& AuthorizationHeaderAllowListURL : AuthorizationHeaderAllowListURLS)
892   Если (URL.Contains(AuthorizationHeaderAllowListURL))
894     Возвращает true
897 Возвращает false
```

<a id="sym-1601553"></a>

## FCEFBrowserHandler::FCEFBrowserHandler

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserHandler.h, строка 46 · prototype

```
FCEFBrowserHandler::FCEFBrowserHandler(bool InUseTransparency,bool InInterceptLoadRequests,const TArray<FString> & AltRetryDomains=TArray<FString> (),const TArray<FString> & AuthorizationHeaderAllowListURLS=TArray<FString> ())
```

[Разбор связанной реализации](symbols-1602.md#sym-1601505)

Комментарий исходника

```
Default constructor.
```

<a id="sym-1601554"></a>

## FCEFBrowserHandler::SetBrowserWindow

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserHandler.h, строка 53 · prototype

```
void FCEFBrowserHandler::SetBrowserWindow(TSharedPtr<FCEFWebBrowserWindow> InBrowserWindow)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601538)

Комментарий исходника

```
Pass in a pointer to our Browser Window so that events can be passed on.

@param InBrowserWindow The browser window this will be handling.
```

<a id="sym-1601555"></a>

## FCEFBrowserHandler::SetPopupFeatures

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserHandler.h, строка 60 · function

```
void FCEFBrowserHandler::SetPopupFeatures(const TSharedPtr<FCEFBrowserPopupFeatures> & InPopupFeatures)
```

Выполняет присваивание BrowserPopupFeatures из InPopupFeatures. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 60–63

```
62 Записывает в BrowserPopupFeatures значение InPopupFeatures
```

<a id="sym-1601556"></a>

## FCEFBrowserHandler::GetDisplayHandler

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserHandler.h, строка 66 · function

```
CefRefPtr<CefDisplayHandler> FCEFBrowserHandler::GetDisplayHandler()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 66–66

```
66 Возвращает this
```

<a id="sym-1601557"></a>

## FCEFBrowserHandler::GetLifeSpanHandler

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserHandler.h, строка 67 · function

```
CefRefPtr<CefLifeSpanHandler> FCEFBrowserHandler::GetLifeSpanHandler()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 67–67

```
67 Возвращает this
```

<a id="sym-1601558"></a>

## FCEFBrowserHandler::GetLoadHandler

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserHandler.h, строка 68 · function

```
CefRefPtr<CefLoadHandler> FCEFBrowserHandler::GetLoadHandler()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 68–68

```
68 Возвращает this
```

<a id="sym-1601559"></a>

## FCEFBrowserHandler::GetRenderHandler

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserHandler.h, строка 69 · function

```
CefRefPtr<CefRenderHandler> FCEFBrowserHandler::GetRenderHandler()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 69–69

```
69 Возвращает this
```

<a id="sym-1601560"></a>

## FCEFBrowserHandler::GetRequestHandler

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserHandler.h, строка 70 · function

```
CefRefPtr<CefRequestHandler> FCEFBrowserHandler::GetRequestHandler()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 70–70

```
70 Возвращает this
```

<a id="sym-1601561"></a>

## FCEFBrowserHandler::GetKeyboardHandler

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserHandler.h, строка 71 · function

```
CefRefPtr<CefKeyboardHandler> FCEFBrowserHandler::GetKeyboardHandler()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 71–71

```
71 Возвращает this
```

<a id="sym-1601562"></a>

## FCEFBrowserHandler::GetJSDialogHandler

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserHandler.h, строка 72 · function

```
CefRefPtr<CefJSDialogHandler> FCEFBrowserHandler::GetJSDialogHandler()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 72–72

```
72 Возвращает this
```

<a id="sym-1601563"></a>

## FCEFBrowserHandler::GetContextMenuHandler

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserHandler.h, строка 73 · function

```
CefRefPtr<CefContextMenuHandler> FCEFBrowserHandler::GetContextMenuHandler()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 73–73

```
73 Возвращает this
```

<a id="sym-1601564"></a>

## FCEFBrowserHandler::GetDragHandler

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserHandler.h, строка 74 · function

```
CefRefPtr<CefDragHandler> FCEFBrowserHandler::GetDragHandler()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 74–74

```
74 Возвращает this
```

<a id="sym-1601565"></a>

## FCEFBrowserHandler::GetDialogHandler

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserHandler.h, строка 75 · function

```
CefRefPtr<CefDialogHandler> FCEFBrowserHandler::GetDialogHandler()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 75–75

```
75 Возвращает this
```

<a id="sym-1601566"></a>

## FCEFBrowserHandler::GetCookieAccessFilter

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserHandler.h, строка 76 · prototype

```
CefRefPtr<CefCookieAccessFilter> FCEFBrowserHandler::GetCookieAccessFilter(CefRefPtr<CefBrowser> Browser,CefRefPtr<CefFrame> Frame,CefRefPtr<CefRequest> Request)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601549)

<a id="sym-1601567"></a>

## FCEFBrowserHandler::OnProcessMessageReceived

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserHandler.h, строка 77 · prototype

```
bool FCEFBrowserHandler::OnProcessMessageReceived(CefRefPtr<CefBrowser> Browser,CefRefPtr<CefFrame> frame,CefProcessId SourceProcess,CefRefPtr<CefProcessMessage> Message)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601539)

<a id="sym-1601568"></a>

## FCEFBrowserHandler::OnTitleChange

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserHandler.h, строка 80 · prototype

```
void FCEFBrowserHandler::OnTitleChange(CefRefPtr<CefBrowser> Browser,const CefString & Title)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601506)

Комментарий исходника

```
CefDisplayHandler Interface
```

<a id="sym-1601569"></a>

## FCEFBrowserHandler::OnAddressChange

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserHandler.h, строка 81 · prototype

```
void FCEFBrowserHandler::OnAddressChange(CefRefPtr<CefBrowser> Browser,CefRefPtr<CefFrame> Frame,const CefString & Url)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601507)

<a id="sym-1601570"></a>

## FCEFBrowserHandler::OnTooltip

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserHandler.h, строка 82 · prototype

```
bool FCEFBrowserHandler::OnTooltip(CefRefPtr<CefBrowser> Browser,CefString & Text)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601508)

<a id="sym-1601571"></a>

## FCEFBrowserHandler::OnConsoleMessage

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserHandler.h, строка 83 · prototype

```
bool FCEFBrowserHandler::OnConsoleMessage(CefRefPtr<CefBrowser> Browser,cef_log_severity_t level,const CefString & Message,const CefString & Source,int Line)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601509)

<a id="sym-1601572"></a>

## FCEFBrowserHandler::OnAfterCreated

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserHandler.h, строка 86 · prototype

```
void FCEFBrowserHandler::OnAfterCreated(CefRefPtr<CefBrowser> Browser)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601510)

Комментарий исходника

```
CefLifeSpanHandler Interface
```

<a id="sym-1601573"></a>

## FCEFBrowserHandler::DoClose

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserHandler.h, строка 87 · prototype

```
bool FCEFBrowserHandler::DoClose(CefRefPtr<CefBrowser> Browser)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601511)

<a id="sym-1601574"></a>

## FCEFBrowserHandler::OnBeforeClose

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserHandler.h, строка 88 · prototype

```
void FCEFBrowserHandler::OnBeforeClose(CefRefPtr<CefBrowser> Browser)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601512)

<a id="sym-1601575"></a>

## FCEFBrowserHandler::OnBeforePopup

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserHandler.h, строка 89 · function

```
bool FCEFBrowserHandler::OnBeforePopup(CefRefPtr<CefBrowser> Browser,CefRefPtr<CefFrame> Frame,int,const CefString & Target_Url,const CefString & Target_Frame_Name,CefLifeSpanHandler::WindowOpenDisposition,bool,const CefPopupFeatures & PopupFeatures,CefWindowInfo & WindowInfo,CefRefPtr<CefClient> & Client,CefBrowserSettings & Settings,CefRefPtr<CefDictionaryValue> & extra_info,bool * no_javascript_access)
```

Возвращает результат OnBeforePopup с аргументами Browser, Frame, Target_Url, Target_Frame_Name, PopupFeatures, WindowInfo, Client, Settings, no_javascript_access. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–106

```
105 Возвращает OnBeforePopup(Browser, Frame, Target_Url, Target_Frame_Name, PopupFeatures, WindowInfo, Client, Settings, no_javascript_access)
```

<a id="sym-1601576"></a>

## FCEFBrowserHandler::OnBeforePopup

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserHandler.h, строка 107 · prototype

```
bool FCEFBrowserHandler::OnBeforePopup(CefRefPtr<CefBrowser> Browser,CefRefPtr<CefFrame> Frame,const CefString & Target_Url,const CefString & Target_Frame_Name,const CefPopupFeatures & PopupFeatures,CefWindowInfo & WindowInfo,CefRefPtr<CefClient> & Client,CefBrowserSettings & Settings,bool * no_javascript_access)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601513)

<a id="sym-1601577"></a>

## FCEFBrowserHandler::OnLoadError

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserHandler.h, строка 110 · prototype

```
void FCEFBrowserHandler::OnLoadError(CefRefPtr<CefBrowser> Browser,CefRefPtr<CefFrame> Frame,CefLoadHandler::ErrorCode InErrorCode,const CefString & ErrorText,const CefString & FailedUrl)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601515)

Комментарий исходника

```
CefLoadHandler Interface
```

<a id="sym-1601578"></a>

## FCEFBrowserHandler::OnLoadingStateChange

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserHandler.h, строка 111 · prototype

```
void FCEFBrowserHandler::OnLoadingStateChange(CefRefPtr<CefBrowser> browser,bool isLoading,bool canGoBack,bool canGoForward)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601517)

<a id="sym-1601579"></a>

## FCEFBrowserHandler::OnLoadStart

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserHandler.h, строка 112 · prototype

```
void FCEFBrowserHandler::OnLoadStart(CefRefPtr<CefBrowser> Browser,CefRefPtr<CefFrame> Frame,TransitionType CefTransitionType)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601516)

<a id="sym-1601580"></a>

## FCEFBrowserHandler::GetRootScreenRect

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserHandler.h, строка 115 · prototype

```
bool FCEFBrowserHandler::GetRootScreenRect(CefRefPtr<CefBrowser> Browser,CefRect & Rect)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601518)

Комментарий исходника

```
CefRenderHandler Interface
```

<a id="sym-1601581"></a>

## FCEFBrowserHandler::GetViewRect

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserHandler.h, строка 116 · prototype

```
void FCEFBrowserHandler::GetViewRect(CefRefPtr<CefBrowser> Browser,CefRect & Rect)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601519)

<a id="sym-1601582"></a>

## FCEFBrowserHandler::OnPaint

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserHandler.h, строка 117 · prototype

```
void FCEFBrowserHandler::OnPaint(CefRefPtr<CefBrowser> Browser,PaintElementType Type,const RectList & DirtyRects,const void * Buffer,int Width,int Height)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601520)

<a id="sym-1601583"></a>

## FCEFBrowserHandler::OnAcceleratedPaint

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserHandler.h, строка 118 · prototype

```
void FCEFBrowserHandler::OnAcceleratedPaint(CefRefPtr<CefBrowser> Browser,PaintElementType Type,const RectList & DirtyRects,const CefAcceleratedPaintInfo & SharedHandle)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601521)

<a id="sym-1601584"></a>

## FCEFBrowserHandler::OnPopupShow

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserHandler.h, строка 119 · prototype

```
void FCEFBrowserHandler::OnPopupShow(CefRefPtr<CefBrowser> Browser,bool bShow)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601523)

<a id="sym-1601585"></a>

## FCEFBrowserHandler::OnPopupSize

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserHandler.h, строка 120 · prototype

```
void FCEFBrowserHandler::OnPopupSize(CefRefPtr<CefBrowser> Browser,const CefRect & Rect)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601524)

<a id="sym-1601586"></a>

## FCEFBrowserHandler::GetScreenInfo

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserHandler.h, строка 121 · prototype

```
bool FCEFBrowserHandler::GetScreenInfo(CefRefPtr<CefBrowser> Browser,CefScreenInfo & ScreenInfo)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601525)

<a id="sym-1601587"></a>

## FCEFBrowserHandler::OnCursorChange

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserHandler.h, строка 124 · prototype

```
bool FCEFBrowserHandler::OnCursorChange(CefRefPtr<CefBrowser> browser,CefCursorHandle cursor,cef_cursor_type_t type,const CefCursorInfo & custom_cursor_info)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601522)

Комментарий исходника

```
CefDisplayHandler interface
```

<a id="sym-1601588"></a>

## FCEFBrowserHandler::OnImeCompositionRangeChanged

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserHandler.h, строка 126 · prototype

```
void FCEFBrowserHandler::OnImeCompositionRangeChanged(CefRefPtr<CefBrowser> Browser,const CefRange & SelectionRange,const CefRenderHandler::RectList & CharacterBounds)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601526)

<a id="sym-1601589"></a>

## FCEFBrowserHandler::OnTextSelectionChanged

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserHandler.h, строка 127 · prototype

```
void FCEFBrowserHandler::OnTextSelectionChanged(CefRefPtr<CefBrowser> Browser,const CefString & SelectedText,const CefRange & SelectionRange)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601527)

<a id="sym-1601590"></a>

## FCEFBrowserHandler::OnBeforeResourceLoad

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserHandler.h, строка 131 · prototype

```
CefResourceRequestHandler::ReturnValue FCEFBrowserHandler::OnBeforeResourceLoad(CefRefPtr<CefBrowser> Browser,CefRefPtr<CefFrame> Frame,CefRefPtr<CefRequest> Request,CefRefPtr<CefCallback> Callback)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601528)

Комментарий исходника

```
CefRequestHandler Interface
```

<a id="sym-1601591"></a>

## FCEFBrowserHandler::OnResourceLoadComplete

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserHandler.h, строка 132 · prototype

```
void FCEFBrowserHandler::OnResourceLoadComplete(CefRefPtr<CefBrowser> Browser,CefRefPtr<CefFrame> Frame,CefRefPtr<CefRequest> Request,CefRefPtr<CefResponse> Response,URLRequestStatus Status,int64_t Received_content_length)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601530)

<a id="sym-1601592"></a>

## FCEFBrowserHandler::OnResourceRedirect

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserHandler.h, строка 133 · prototype

```
void FCEFBrowserHandler::OnResourceRedirect(CefRefPtr<CefBrowser> browser,CefRefPtr<CefFrame> frame,CefRefPtr<CefRequest> request,CefRefPtr<CefResponse> response,CefString & new_url)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601532)

<a id="sym-1601593"></a>

## FCEFBrowserHandler::OnRenderProcessTerminated

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserHandler.h, строка 134 · prototype

```
void FCEFBrowserHandler::OnRenderProcessTerminated(CefRefPtr<CefBrowser> Browser,TerminationStatus Status,int error_code,const CefString & error_string)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601534)

<a id="sym-1601594"></a>

## FCEFBrowserHandler::OnBeforeBrowse

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserHandler.h, строка 135 · prototype

```
bool FCEFBrowserHandler::OnBeforeBrowse(CefRefPtr<CefBrowser> Browser,CefRefPtr<CefFrame> Frame,CefRefPtr<CefRequest> Request,bool user_gesture,bool IsRedirect)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601535)

<a id="sym-1601595"></a>

## FCEFBrowserHandler::GetResourceHandler

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserHandler.h, строка 136 · prototype

```
CefRefPtr<CefResourceHandler> FCEFBrowserHandler::GetResourceHandler(CefRefPtr<CefBrowser> Browser,CefRefPtr<CefFrame> Frame,CefRefPtr<CefRequest> Request)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601536)

<a id="sym-1601596"></a>

## FCEFBrowserHandler::OnCertificateError

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserHandler.h, строка 137 · prototype

```
bool FCEFBrowserHandler::OnCertificateError(CefRefPtr<CefBrowser> Browser,cef_errorcode_t CertError,const CefString & RequestUrl,CefRefPtr<CefSSLInfo> SslInfo,CefRefPtr<CefCallback> Callback)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601514)

<a id="sym-1601597"></a>

## FCEFBrowserHandler::GetResourceRequestHandler

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserHandler.h, строка 138 · prototype

```
CefRefPtr<CefResourceRequestHandler> FCEFBrowserHandler::GetResourceRequestHandler(CefRefPtr<CefBrowser> browser,CefRefPtr<CefFrame> frame,CefRefPtr<CefRequest> request,bool is_navigation,bool is_download,const CefString & request_initiator,bool & disable_default_handling)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601537)

<a id="sym-1601598"></a>

## FCEFBrowserHandler::OnKeyEvent

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserHandler.h, строка 141 · prototype

```
bool FCEFBrowserHandler::OnKeyEvent(CefRefPtr<CefBrowser> Browser,const CefKeyEvent & Event,CefEventHandle OsEvent)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601542)

Комментарий исходника

```
CefKeyboardHandler interface
```

<a id="sym-1601599"></a>

## FCEFBrowserHandler::CanSaveCookie

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserHandler.h, строка 144 · prototype

```
bool FCEFBrowserHandler::CanSaveCookie(CefRefPtr<CefBrowser> Browser,CefRefPtr<CefFrame> Frame,CefRefPtr<CefRequest> Request,CefRefPtr<CefResponse> Response,const CefCookie & Cookie)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601550)

Комментарий исходника

```
CefCookieAccessFilter interface
```

<a id="sym-1601600"></a>

## FCEFBrowserHandler::CanSendCookie

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserHandler.h, строка 145 · prototype

```
bool FCEFBrowserHandler::CanSendCookie(CefRefPtr<CefBrowser> Browser,CefRefPtr<CefFrame> Frame,CefRefPtr<CefRequest> Request,const CefCookie & Cookie)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601551)

<a id="sym-1601601"></a>

## FCEFBrowserHandler::OnJSDialog

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserHandler.h, строка 148 · prototype

```
bool FCEFBrowserHandler::OnJSDialog(CefRefPtr<CefBrowser> Browser,const CefString & OriginUrl,JSDialogType DialogType,const CefString & MessageText,const CefString & DefaultPromptText,CefRefPtr<CefJSDialogCallback> Callback,bool & OutSuppressMessage)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601543)

Комментарий исходника

```
CefJSDialogHandler interface
```

<a id="sym-1601602"></a>

## FCEFBrowserHandler::OnBeforeUnloadDialog

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserHandler.h, строка 149 · prototype

```
bool FCEFBrowserHandler::OnBeforeUnloadDialog(CefRefPtr<CefBrowser> Browser,const CefString & MessageText,bool IsReload,CefRefPtr<CefJSDialogCallback> Callback)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601544)

<a id="sym-1601603"></a>

## FCEFBrowserHandler::OnResetDialogState

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserHandler.h, строка 150 · prototype

```
void FCEFBrowserHandler::OnResetDialogState(CefRefPtr<CefBrowser> Browser)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601545)

<a id="sym-1601604"></a>

## FCEFBrowserHandler::OnBeforeContextMenu

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserHandler.h, строка 153 · prototype

```
void FCEFBrowserHandler::OnBeforeContextMenu(CefRefPtr<CefBrowser> Browser,CefRefPtr<CefFrame> Frame,CefRefPtr<CefContextMenuParams> Params,CefRefPtr<CefMenuModel> Model)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601546)

Комментарий исходника

```
CefContextMenuHandler interface
```

<a id="sym-1601605"></a>

## FCEFBrowserHandler::OnDraggableRegionsChanged

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserHandler.h, строка 156 · prototype

```
void FCEFBrowserHandler::OnDraggableRegionsChanged(CefRefPtr<CefBrowser> Browser,CefRefPtr<CefFrame> frame,const std::vector<CefDraggableRegion> & Regions)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601547)

Комментарий исходника

```
CefDragHandler interface
```

<a id="sym-1601606"></a>

## FCEFBrowserHandler::OnFileDialog

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserHandler.h, строка 159 · prototype

```
bool FCEFBrowserHandler::OnFileDialog(CefRefPtr<CefBrowser> Browser,FileDialogMode Mode,const CefString & Title,const CefString & DefaultFilePath,const std::vector<CefString> & AcceptFilters,const std::vector<CefString> & AcceptExtensions,const std::vector<CefString> & AcceptDescriptions,CefRefPtr<CefFileDialogCallback> Callback)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601548)

Комментарий исходника

```
CefDialogHandler interface
```

<a id="sym-1601607"></a>

## FCEFBrowserHandler::OnBeforePopup

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserHandler.h, строка 162 · function

```
IWebBrowserWindow::FOnBeforePopupDelegate & FCEFBrowserHandler::OnBeforePopup()
```

Границы Ctags · строки 162–165

```
164 Возвращает BeforePopupDelegate
```

<a id="sym-1601608"></a>

## FCEFBrowserHandler::OnCreateWindow

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserHandler.h, строка 167 · function

```
IWebBrowserWindow::FOnCreateWindow & FCEFBrowserHandler::OnCreateWindow()
```

Границы Ctags · строки 167–170

```
169 Возвращает CreateWindowDelegate
```

<a id="sym-1601609"></a>

## FCEFBrowserHandler::DECLARE_DELEGATE_FourParams

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserHandler.h, строка 173 · prototype

```
FCEFBrowserHandler::DECLARE_DELEGATE_FourParams(FOnBeforeResourceLoadDelegate,const CefString &,CefRequest::ResourceType,FRequestHeaders &,const bool)
```

Явное объявление · строки 173–173

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnBeforeResourceLoadDelegate,const CefString &,CefRequest::ResourceType,FRequestHeaders &,const bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:75  UE_PRIVATE_DECLARE_DELEGATE( DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-1601610"></a>

## FCEFBrowserHandler::OnBeforeResourceLoad

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserHandler.h, строка 174 · function

```
FOnBeforeResourceLoadDelegate & FCEFBrowserHandler::OnBeforeResourceLoad()
```

Границы Ctags · строки 174–177

```
176 Возвращает BeforeResourceLoadDelegate
```

<a id="sym-1601611"></a>

## FCEFBrowserHandler::DECLARE_DELEGATE_FourParams

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserHandler.h, строка 179 · prototype

```
FCEFBrowserHandler::DECLARE_DELEGATE_FourParams(FOnResourceLoadCompleteDelegate,const CefString &,CefRequest::ResourceType,CefResourceRequestHandler::URLRequestStatus,int64)
```

Явное объявление · строки 179–179

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnResourceLoadCompleteDelegate,const CefString &,CefRequest::ResourceType,CefResourceRequestHandler::URLRequestStatus,int64). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:75  UE_PRIVATE_DECLARE_DELEGATE( DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-1601612"></a>

## FCEFBrowserHandler::OnResourceLoadComplete

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserHandler.h, строка 180 · function

```
FOnResourceLoadCompleteDelegate & FCEFBrowserHandler::OnResourceLoadComplete()
```

Границы Ctags · строки 180–183

```
182 Возвращает ResourceLoadCompleteDelegate
```

<a id="sym-1601613"></a>

## FCEFBrowserHandler::DECLARE_DELEGATE_FiveParams

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserHandler.h, строка 185 · prototype

```
FCEFBrowserHandler::DECLARE_DELEGATE_FiveParams(FOnConsoleMessageDelegate,CefRefPtr<CefBrowser>,cef_log_severity_t,const CefString &,const CefString &,int32)
```

Явное объявление · строки 185–185

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnConsoleMessageDelegate,CefRefPtr<CefBrowser>,cef_log_severity_t,const CefString &,const CefString &,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:84  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type, Param5Type))
```

<a id="sym-1601614"></a>

## FCEFBrowserHandler::OnConsoleMessage

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserHandler.h, строка 186 · function

```
FOnConsoleMessageDelegate & FCEFBrowserHandler::OnConsoleMessage()
```

Границы Ctags · строки 186–189

```
188 Возвращает ConsoleMessageDelegate
```

<a id="sym-1601615"></a>

## FCEFBrowserHandler::URLRequestAllowsCredentials

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserHandler.h, строка 191 · prototype

```
bool FCEFBrowserHandler::URLRequestAllowsCredentials(const FString & URL) const
```

[Разбор связанной реализации](symbols-1602.md#sym-1601552)

<a id="sym-1601616"></a>

## FCEFBrowserHandler::ShowDevTools

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserHandler.h, строка 195 · prototype

```
bool FCEFBrowserHandler::ShowDevTools(const CefRefPtr<CefBrowser> & Browser)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601541)

<a id="sym-1601617"></a>

## FCEFBrowserHandler::IMPLEMENT_REFCOUNTING

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserHandler.h, строка 235 · prototype

```
FCEFBrowserHandler::IMPLEMENT_REFCOUNTING(FCEFBrowserHandler)
```

[Одноимённые определения макроса](macros.md#macro-662)

Комментарий исходника

```
Include the default reference counting implementation.
```

<a id="sym-1601618"></a>

## FCEFBrowserPopupFeatures::FCEFBrowserPopupFeatures

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserPopupFeatures.cpp, строка 7 · function

```
FCEFBrowserPopupFeatures::FCEFBrowserPopupFeatures()
```

AST · строки 7–25

```
8 Инициализирует — : X(0) , bXSet(false) , Y(0) , bYSet(false) , Width(0) , bWidthSet(false) , Height(0) , bHeightSet(false) , bMenuBarVisible(true) , bStatusBarVisible(false) , bToolBarVisible(true) , bLocationBarVisible(true) , bScrollbarsVisible(true) , bResizable(true) , bIsFullscreen(false) , bIsDialog(false)
24 Пустое тело функции.
```

<a id="sym-1601619"></a>

## FCEFBrowserPopupFeatures::FCEFBrowserPopupFeatures

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserPopupFeatures.cpp, строка 28 · function

```
FCEFBrowserPopupFeatures::FCEFBrowserPopupFeatures(const CefPopupFeatures & PopupFeatures)
```

AST · строки 28–48

```
30 Записывает в X значение PopupFeatures.x
31 Записывает в bXSet значение PopupFeatures.xSet ? true : false
32 Записывает в Y значение PopupFeatures.y
33 Записывает в bYSet значение PopupFeatures.ySet ? true : false
34 Записывает в Width значение PopupFeatures.width
35 Записывает в bWidthSet значение PopupFeatures.widthSet ? true : false
36 Записывает в Height значение PopupFeatures.height
37 Записывает в bHeightSet значение PopupFeatures.heightSet ? true : false
38 Записывает в bMenuBarVisible значение PopupFeatures.isPopup ? false : true
39 Записывает в bStatusBarVisible значение PopupFeatures.isPopup ? false : true
40 Записывает в bToolBarVisible значение PopupFeatures.isPopup ? false : true
41 Записывает в bScrollbarsVisible значение PopupFeatures.isPopup ? false : true
44 Записывает в bLocationBarVisible значение false
45 Записывает в bResizable значение false
46 Записывает в bIsFullscreen значение false
47 Записывает в bIsDialog значение false
```

<a id="sym-1601620"></a>

## FCEFBrowserPopupFeatures::~FCEFBrowserPopupFeatures

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserPopupFeatures.cpp, строка 50 · function

```
FCEFBrowserPopupFeatures::~FCEFBrowserPopupFeatures()
```

AST · строки 50–52

```
51 Пустое тело функции.
```

<a id="sym-1601621"></a>

## FCEFBrowserPopupFeatures::SetResizable

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserPopupFeatures.cpp, строка 54 · function

```
void FCEFBrowserPopupFeatures::SetResizable(const bool bResize)
```

Выполняет присваивание bResizable из bResize. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 54–57

```
56 Записывает в bResizable значение bResize
```

<a id="sym-1601622"></a>

## FCEFBrowserPopupFeatures::GetX

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserPopupFeatures.cpp, строка 59 · function

```
int FCEFBrowserPopupFeatures::GetX() const
```

AST · строки 59–62

```
61 Возвращает X
```

<a id="sym-1601623"></a>

## FCEFBrowserPopupFeatures::IsXSet

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserPopupFeatures.cpp, строка 64 · function

```
bool FCEFBrowserPopupFeatures::IsXSet() const
```

AST · строки 64–67

```
66 Возвращает bXSet
```

<a id="sym-1601624"></a>

## FCEFBrowserPopupFeatures::GetY

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserPopupFeatures.cpp, строка 69 · function

```
int FCEFBrowserPopupFeatures::GetY() const
```

AST · строки 69–72

```
71 Возвращает Y
```

<a id="sym-1601625"></a>

## FCEFBrowserPopupFeatures::IsYSet

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserPopupFeatures.cpp, строка 74 · function

```
bool FCEFBrowserPopupFeatures::IsYSet() const
```

AST · строки 74–77

```
76 Возвращает bYSet
```

<a id="sym-1601626"></a>

## FCEFBrowserPopupFeatures::GetWidth

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserPopupFeatures.cpp, строка 79 · function

```
int FCEFBrowserPopupFeatures::GetWidth() const
```

AST · строки 79–82

```
81 Возвращает Width
```

<a id="sym-1601627"></a>

## FCEFBrowserPopupFeatures::IsWidthSet

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserPopupFeatures.cpp, строка 84 · function

```
bool FCEFBrowserPopupFeatures::IsWidthSet() const
```

AST · строки 84–87

```
86 Возвращает bWidthSet
```

<a id="sym-1601628"></a>

## FCEFBrowserPopupFeatures::GetHeight

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserPopupFeatures.cpp, строка 89 · function

```
int FCEFBrowserPopupFeatures::GetHeight() const
```

AST · строки 89–92

```
91 Возвращает Height
```

<a id="sym-1601629"></a>

## FCEFBrowserPopupFeatures::IsHeightSet

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserPopupFeatures.cpp, строка 94 · function

```
bool FCEFBrowserPopupFeatures::IsHeightSet() const
```

AST · строки 94–97

```
96 Возвращает bHeightSet
```

<a id="sym-1601630"></a>

## FCEFBrowserPopupFeatures::IsMenuBarVisible

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserPopupFeatures.cpp, строка 99 · function

```
bool FCEFBrowserPopupFeatures::IsMenuBarVisible() const
```

AST · строки 99–102

```
101 Возвращает bMenuBarVisible
```

<a id="sym-1601631"></a>

## FCEFBrowserPopupFeatures::IsStatusBarVisible

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserPopupFeatures.cpp, строка 104 · function

```
bool FCEFBrowserPopupFeatures::IsStatusBarVisible() const
```

AST · строки 104–107

```
106 Возвращает bStatusBarVisible
```

<a id="sym-1601632"></a>

## FCEFBrowserPopupFeatures::IsToolBarVisible

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserPopupFeatures.cpp, строка 109 · function

```
bool FCEFBrowserPopupFeatures::IsToolBarVisible() const
```

AST · строки 109–112

```
111 Возвращает bToolBarVisible
```

<a id="sym-1601633"></a>

## FCEFBrowserPopupFeatures::IsLocationBarVisible

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserPopupFeatures.cpp, строка 114 · function

```
bool FCEFBrowserPopupFeatures::IsLocationBarVisible() const
```

AST · строки 114–117

```
116 Возвращает bLocationBarVisible
```

<a id="sym-1601634"></a>

## FCEFBrowserPopupFeatures::IsScrollbarsVisible

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserPopupFeatures.cpp, строка 119 · function

```
bool FCEFBrowserPopupFeatures::IsScrollbarsVisible() const
```

AST · строки 119–122

```
121 Возвращает bScrollbarsVisible
```

<a id="sym-1601635"></a>

## FCEFBrowserPopupFeatures::IsResizable

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserPopupFeatures.cpp, строка 124 · function

```
bool FCEFBrowserPopupFeatures::IsResizable() const
```

AST · строки 124–127

```
126 Возвращает bResizable
```

<a id="sym-1601636"></a>

## FCEFBrowserPopupFeatures::IsFullscreen

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserPopupFeatures.cpp, строка 129 · function

```
bool FCEFBrowserPopupFeatures::IsFullscreen() const
```

AST · строки 129–132

```
131 Возвращает bIsFullscreen
```

<a id="sym-1601637"></a>

## FCEFBrowserPopupFeatures::IsDialog

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserPopupFeatures.cpp, строка 134 · function

```
bool FCEFBrowserPopupFeatures::IsDialog() const
```

AST · строки 134–137

```
136 Возвращает bIsDialog
```

<a id="sym-1601638"></a>

## FCEFBrowserPopupFeatures::GetAdditionalFeatures

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserPopupFeatures.cpp, строка 139 · function

```
TArray<FString> FCEFBrowserPopupFeatures::GetAdditionalFeatures() const
```

AST · строки 139–143

```
141 Объявляет — TArray<FString> Empty;
142 Возвращает Empty
```

<a id="sym-1601639"></a>

## FCEFBrowserPopupFeatures::FCEFBrowserPopupFeatures

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserPopupFeatures.h, строка 23 · prototype

```
FCEFBrowserPopupFeatures::FCEFBrowserPopupFeatures()
```

[Разбор связанной реализации](symbols-1602.md#sym-1601618)

<a id="sym-1601640"></a>

## FCEFBrowserPopupFeatures::FCEFBrowserPopupFeatures

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserPopupFeatures.h, строка 24 · prototype

```
FCEFBrowserPopupFeatures::FCEFBrowserPopupFeatures(const CefPopupFeatures & PopupFeatures)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601619)

<a id="sym-1601641"></a>

## FCEFBrowserPopupFeatures::~FCEFBrowserPopupFeatures

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserPopupFeatures.h, строка 25 · prototype

```
FCEFBrowserPopupFeatures::~FCEFBrowserPopupFeatures()
```

[Разбор связанной реализации](symbols-1602.md#sym-1601620)

<a id="sym-1601642"></a>

## FCEFBrowserPopupFeatures::SetResizable

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserPopupFeatures.h, строка 26 · prototype

```
void FCEFBrowserPopupFeatures::SetResizable(const bool bResize)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601621)

<a id="sym-1601643"></a>

## FCEFBrowserPopupFeatures::GetX

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserPopupFeatures.h, строка 30 · prototype

```
int FCEFBrowserPopupFeatures::GetX() const
```

[Разбор связанной реализации](symbols-1602.md#sym-1601622)

<a id="sym-1601644"></a>

## FCEFBrowserPopupFeatures::IsXSet

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserPopupFeatures.h, строка 31 · prototype

```
bool FCEFBrowserPopupFeatures::IsXSet() const
```

[Разбор связанной реализации](symbols-1602.md#sym-1601623)

<a id="sym-1601645"></a>

## FCEFBrowserPopupFeatures::GetY

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserPopupFeatures.h, строка 32 · prototype

```
int FCEFBrowserPopupFeatures::GetY() const
```

[Разбор связанной реализации](symbols-1602.md#sym-1601624)

<a id="sym-1601646"></a>

## FCEFBrowserPopupFeatures::IsYSet

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserPopupFeatures.h, строка 33 · prototype

```
bool FCEFBrowserPopupFeatures::IsYSet() const
```

[Разбор связанной реализации](symbols-1602.md#sym-1601625)

<a id="sym-1601647"></a>

## FCEFBrowserPopupFeatures::GetWidth

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserPopupFeatures.h, строка 34 · prototype

```
int FCEFBrowserPopupFeatures::GetWidth() const
```

[Разбор связанной реализации](symbols-1602.md#sym-1601626)

<a id="sym-1601648"></a>

## FCEFBrowserPopupFeatures::IsWidthSet

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserPopupFeatures.h, строка 35 · prototype

```
bool FCEFBrowserPopupFeatures::IsWidthSet() const
```

[Разбор связанной реализации](symbols-1602.md#sym-1601627)

<a id="sym-1601649"></a>

## FCEFBrowserPopupFeatures::GetHeight

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserPopupFeatures.h, строка 36 · prototype

```
int FCEFBrowserPopupFeatures::GetHeight() const
```

[Разбор связанной реализации](symbols-1602.md#sym-1601628)

<a id="sym-1601650"></a>

## FCEFBrowserPopupFeatures::IsHeightSet

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserPopupFeatures.h, строка 37 · prototype

```
bool FCEFBrowserPopupFeatures::IsHeightSet() const
```

[Разбор связанной реализации](symbols-1602.md#sym-1601629)

<a id="sym-1601651"></a>

## FCEFBrowserPopupFeatures::IsMenuBarVisible

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserPopupFeatures.h, строка 38 · prototype

```
bool FCEFBrowserPopupFeatures::IsMenuBarVisible() const
```

[Разбор связанной реализации](symbols-1602.md#sym-1601630)

<a id="sym-1601652"></a>

## FCEFBrowserPopupFeatures::IsStatusBarVisible

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserPopupFeatures.h, строка 39 · prototype

```
bool FCEFBrowserPopupFeatures::IsStatusBarVisible() const
```

[Разбор связанной реализации](symbols-1602.md#sym-1601631)

<a id="sym-1601653"></a>

## FCEFBrowserPopupFeatures::IsToolBarVisible

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserPopupFeatures.h, строка 40 · prototype

```
bool FCEFBrowserPopupFeatures::IsToolBarVisible() const
```

[Разбор связанной реализации](symbols-1602.md#sym-1601632)

<a id="sym-1601654"></a>

## FCEFBrowserPopupFeatures::IsLocationBarVisible

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserPopupFeatures.h, строка 41 · prototype

```
bool FCEFBrowserPopupFeatures::IsLocationBarVisible() const
```

[Разбор связанной реализации](symbols-1602.md#sym-1601633)

<a id="sym-1601655"></a>

## FCEFBrowserPopupFeatures::IsScrollbarsVisible

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserPopupFeatures.h, строка 42 · prototype

```
bool FCEFBrowserPopupFeatures::IsScrollbarsVisible() const
```

[Разбор связанной реализации](symbols-1602.md#sym-1601634)

<a id="sym-1601656"></a>

## FCEFBrowserPopupFeatures::IsResizable

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserPopupFeatures.h, строка 43 · prototype

```
bool FCEFBrowserPopupFeatures::IsResizable() const
```

[Разбор связанной реализации](symbols-1602.md#sym-1601635)

<a id="sym-1601657"></a>

## FCEFBrowserPopupFeatures::IsFullscreen

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserPopupFeatures.h, строка 44 · prototype

```
bool FCEFBrowserPopupFeatures::IsFullscreen() const
```

[Разбор связанной реализации](symbols-1602.md#sym-1601636)

<a id="sym-1601658"></a>

## FCEFBrowserPopupFeatures::IsDialog

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserPopupFeatures.h, строка 45 · prototype

```
bool FCEFBrowserPopupFeatures::IsDialog() const
```

[Разбор связанной реализации](symbols-1602.md#sym-1601637)

<a id="sym-1601659"></a>

## FCEFBrowserPopupFeatures::GetAdditionalFeatures

Source/Runtime/WebBrowser/Private/CEF/CEFBrowserPopupFeatures.h, строка 46 · prototype

```
TArray<FString> FCEFBrowserPopupFeatures::GetAdditionalFeatures() const
```

[Разбор связанной реализации](symbols-1602.md#sym-1601638)

<a id="sym-1601660"></a>

## FCEFCapturedFrame::SetBufferAsB8G8R8A8

Source/Runtime/WebBrowser/Private/CEF/CEFCapturedFrame.cpp, строка 12 · function

```
bool FCEFCapturedFrame::SetBufferAsB8G8R8A8(const void * InBufferB8G8R8A8,const int32 InBufferWidth,const int32 InBufferHeight,const bool bSkipTransparencyTest)
```

AST · строки 12–41

```
14 Если (!InBufferB8G8R8A8 || InBufferWidth <= 0 || InBufferHeight <= 0)
16   Вызывает ClearBuffer()
17   Возвращает false
22 Если (!bSkipTransparencyTest && (static_cast<const uint8*>(InBufferB8G8R8A8)[3] == 0x0))
24   Возвращает false
28 Если (InBufferWidth != BufferDimensions.X || InBufferHeight != BufferDimensions.Y)
30   Записывает в BufferDimensions значение FUintPoint(InBufferWidth, InBufferHeight)
32   Объявляет — const TArray<uint8>::SizeType NumBytes = BufferDimensions.X * BufferDimensions.Y * BUFFER_ELEMENT_SIZE;
33   Если (BufferData.Num() != NumBytes)
35     Вызывает BufferData.SetNum(NumBytes)
37   Вызывает FMemory::Memcpy(BufferData.GetData(), InBufferB8G8R8A8, NumBytes)
40 Возвращает true
```

<a id="sym-1601661"></a>

## FCEFCapturedFrame::ClearBuffer

Source/Runtime/WebBrowser/Private/CEF/CEFCapturedFrame.cpp, строка 43 · function

```
bool FCEFCapturedFrame::ClearBuffer()
```

AST · строки 43–48

```
45 Вызывает BufferData.Empty()
46 Записывает в BufferDimensions значение FUintPoint::ZeroValue
47 Возвращает true
```

<a id="sym-1601662"></a>

## FCEFCapturedFrame::IsEmpty

Source/Runtime/WebBrowser/Private/CEF/CEFCapturedFrame.cpp, строка 50 · function

```
bool FCEFCapturedFrame::IsEmpty() const
```

Возвращает результат BufferData.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–53

```
52 Возвращает BufferData.IsEmpty()
```

<a id="sym-1601663"></a>

## FCEFCapturedFrame::CreateSlateTextureData

Source/Runtime/WebBrowser/Private/CEF/CEFCapturedFrame.cpp, строка 55 · function

```
FSlateTextureData * FCEFCapturedFrame::CreateSlateTextureData(const FIntPoint & TextureSize) const
```

AST · строки 55–78

```
57 Если (BufferData.IsEmpty() || TextureSize.X <= 0 || TextureSize.Y <= 0)
59   Возвращает new FSlateTextureData(nullptr, 0, 0, BUFFER_ELEMENT_SIZE)
62 Объявляет — const FUintPoint TextureSizeChecked = (FUintPoint)TextureSize;
63 Если (BufferDimensions == TextureSizeChecked)
65   Возвращает new FSlateTextureData(BufferData.GetData(), BufferDimensions.X, BufferDimensions.Y, BUFFER_ELEMENT_SIZE)
68 Объявляет — TArray<uint8> TextureDataBuffer;
69 Вызывает TextureDataBuffer.SetNum(TextureSizeChecked.X * TextureSizeChecked.Y * BUFFER_ELEMENT_SIZE)
70 Цикл — for (uint32 Row = 0, MaxRow = std::min(BufferDimensions.Y, TextureSizeChecked.Y); Row < MaxRow; ++Row)
72   Объявляет — const size_t SourceOffset = Row * BufferDimensions.X * BUFFER_ELEMENT_SIZE;
73   Объявляет — const size_t TargetOffset = Row * TextureSizeChecked.X * BUFFER_ELEMENT_SIZE;
74   Вызывает FMemory::Memcpy(TextureDataBuffer.GetData() + TargetOffset, BufferData.GetData() + SourceOffset, std::min(BufferDimensions.X, TextureSizeChecked.X) * BUFFER_ELEMENT_SIZE)
77 Возвращает new FSlateTextureData(TextureSizeChecked.X, TextureSizeChecked.Y, BUFFER_ELEMENT_SIZE, std::move(TextureDataBuffer))
```

<a id="sym-1601664"></a>

## FCEFCapturedFrame::SetBufferAsB8G8R8A8

Source/Runtime/WebBrowser/Private/CEF/CEFCapturedFrame.h, строка 19 · prototype

```
bool FCEFCapturedFrame::SetBufferAsB8G8R8A8(const void * InBufferB8G8R8A8,const int32 InBufferWidth,const int32 InBufferHeight,const bool bSkipTransparencyTest)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601660)

<a id="sym-1601665"></a>

## FCEFCapturedFrame::ClearBuffer

Source/Runtime/WebBrowser/Private/CEF/CEFCapturedFrame.h, строка 20 · prototype

```
bool FCEFCapturedFrame::ClearBuffer()
```

[Разбор связанной реализации](symbols-1602.md#sym-1601661)

<a id="sym-1601666"></a>

## FCEFCapturedFrame::IsEmpty

Source/Runtime/WebBrowser/Private/CEF/CEFCapturedFrame.h, строка 22 · prototype

```
bool FCEFCapturedFrame::IsEmpty() const
```

[Разбор связанной реализации](symbols-1602.md#sym-1601662)

<a id="sym-1601667"></a>

## FCEFCapturedFrame::CreateSlateTextureData

Source/Runtime/WebBrowser/Private/CEF/CEFCapturedFrame.h, строка 24 · prototype

```
FSlateTextureData * FCEFCapturedFrame::CreateSlateTextureData(const FIntPoint & TextureSize) const
```

[Разбор связанной реализации](symbols-1602.md#sym-1601663)

<a id="sym-1601668"></a>

## FCefCookieManager::~FCefCookieManager

Source/Runtime/WebBrowser/Private/CEF/CEFCookieManager.cpp, строка 16 · function

```
FCefCookieManager::~FCefCookieManager()
```

AST · строки 16–17

```
17 Пустое тело функции.
```

<a id="sym-1601669"></a>

## FCefCookieManager::SetCookie

Source/Runtime/WebBrowser/Private/CEF/CEFCookieManager.cpp, строка 19 · function

```
void FCefCookieManager::SetCookie(const FString & URL,const FCookie & Cookie,TFunction<void (bool)> Completed)
```

AST · строки 19–58

```
21 Объявляет — CefRefPtr<FSetCookieFunctionCallback> Callback = Completed ? new FSetCookieFunctionCallback(Completed) : nullptr;
23 Объявляет — CefCookie CefCookie;
24 Записывает в CefString(&CefCookie.name) значение TCHAR_TO_WCHAR(*Cookie.Name)
25 Записывает в CefString(&CefCookie.value) значение TCHAR_TO_WCHAR(*Cookie.Value)
26 Записывает в CefString(&CefCookie.domain) значение TCHAR_TO_WCHAR(*Cookie.Domain)
27 Записывает в CefString(&CefCookie.path) значение TCHAR_TO_WCHAR(*Cookie.Path)
28 Записывает в CefCookie.secure значение Cookie.bSecure
29 Записывает в CefCookie.httponly значение Cookie.bHttpOnly
30 Записывает в CefCookie.has_expires значение Cookie.bHasExpires
32 Объявляет — cef_time_t CefTime;
33 Записывает в CefTime.year значение Cookie.Expires.GetYear()
34 Записывает в CefTime.month значение Cookie.Expires.GetMonth()
35 Записывает в CefTime.day_of_month значение Cookie.Expires.GetDay()
36 Записывает в CefTime.hour значение Cookie.Expires.GetHour()
37 Записывает в CefTime.minute значение Cookie.Expires.GetMinute()
38 Записывает в CefTime.second значение Cookie.Expires.GetSecond()
39 Записывает в CefTime.millisecond значение Cookie.Expires.GetMillisecond()
41 Объявляет — const EDayOfWeek DayOfWeek = Cookie.Expires.GetDayOfWeek();
43 Если (DayOfWeek == EDayOfWeek::Sunday)
45   Записывает в CefTime.day_of_week значение 0
47 Иначе
49   Записывает в CefTime.day_of_week значение ((int32)DayOfWeek) + 1
52 Вызывает cef_time_to_basetime(&CefTime, &CefCookie.expires)
54 Если (!CookieManager->SetCookie(TCHAR_TO_WCHAR(*URL), CefCookie, Callback))
56   Вызывает Callback->OnComplete(false)
```

<a id="sym-1601670"></a>

## FCefCookieManager::DeleteCookies

Source/Runtime/WebBrowser/Private/CEF/CEFCookieManager.cpp, строка 60 · function

```
void FCefCookieManager::DeleteCookies(const FString & URL,const FString & CookieName,TFunction<void (int)> Completed)
```

AST · строки 60–67

```
62 Объявляет — CefRefPtr<FDeleteCookiesFunctionCallback> Callback = Completed ? new FDeleteCookiesFunctionCallback(Completed) : nullptr;
63 Если (!CookieManager->DeleteCookies(TCHAR_TO_WCHAR(*URL), TCHAR_TO_WCHAR(*CookieName), Callback))
65   Вызывает Callback->OnComplete(-1)
```

<a id="sym-1601671"></a>

## FCefCookieManager::FCefCookieManager

Source/Runtime/WebBrowser/Private/CEF/CEFCookieManager.cpp, строка 71 · function

```
FCefCookieManager::FCefCookieManager(const CefRefPtr<CefCookieManager> & InCookieManager)
```

AST · строки 71–74

```
73 Инициализирует — : CookieManager(InCookieManager)
74 Пустое тело функции.
```

<a id="sym-1601672"></a>

## FCefCookieManager::FDeleteCookiesFunctionCallback::FDeleteCookiesFunctionCallback

Source/Runtime/WebBrowser/Private/CEF/CEFCookieManager.cpp, строка 82 · function

```
FCefCookieManager::FDeleteCookiesFunctionCallback::FDeleteCookiesFunctionCallback(const TFunction<void (int)> & InCallback)
```

AST · строки 82–84

```
83 Инициализирует — : Callback(InCallback)
84 Пустое тело функции.
```

<a id="sym-1601673"></a>

## FCefCookieManager::FDeleteCookiesFunctionCallback::OnComplete

Source/Runtime/WebBrowser/Private/CEF/CEFCookieManager.cpp, строка 86 · function

```
void FCefCookieManager::FDeleteCookiesFunctionCallback::OnComplete(int NumDeleted)
```

AST · строки 86–90

```
89 Вызывает CefPostTask(TID_UI, new FDeleteCookiesNotificationTask(Callback, NumDeleted))
```

<a id="sym-1601674"></a>

## FCefCookieManager::FDeleteCookiesFunctionCallback::IMPLEMENT_REFCOUNTING

Source/Runtime/WebBrowser/Private/CEF/CEFCookieManager.cpp, строка 92 · prototype

```
FCefCookieManager::FDeleteCookiesFunctionCallback::IMPLEMENT_REFCOUNTING(FDeleteCookiesFunctionCallback)
```

[Одноимённые определения макроса](macros.md#macro-662)

<a id="sym-1601675"></a>

## FCefCookieManager::FSetCookieFunctionCallback::FSetCookieFunctionCallback

Source/Runtime/WebBrowser/Private/CEF/CEFCookieManager.cpp, строка 101 · function

```
FCefCookieManager::FSetCookieFunctionCallback::FSetCookieFunctionCallback(const TFunction<void (bool)> & InCallback)
```

AST · строки 101–103

```
102 Инициализирует — : Callback(InCallback)
103 Пустое тело функции.
```

<a id="sym-1601676"></a>

## FCefCookieManager::FSetCookieFunctionCallback::OnComplete

Source/Runtime/WebBrowser/Private/CEF/CEFCookieManager.cpp, строка 105 · function

```
void FCefCookieManager::FSetCookieFunctionCallback::OnComplete(bool bSuccess)
```

AST · строки 105–109

```
108 Вызывает CefPostTask(TID_UI, new FSetCookieNotificationTask(Callback, bSuccess))
```

<a id="sym-1601677"></a>

## FCefCookieManager::FSetCookieFunctionCallback::IMPLEMENT_REFCOUNTING

Source/Runtime/WebBrowser/Private/CEF/CEFCookieManager.cpp, строка 111 · prototype

```
FCefCookieManager::FSetCookieFunctionCallback::IMPLEMENT_REFCOUNTING(FSetCookieFunctionCallback)
```

[Одноимённые определения макроса](macros.md#macro-662)

<a id="sym-1601678"></a>

## FCefCookieManager::FDeleteCookiesNotificationTask::FDeleteCookiesNotificationTask

Source/Runtime/WebBrowser/Private/CEF/CEFCookieManager.cpp, строка 123 · function

```
FCefCookieManager::FDeleteCookiesNotificationTask::FDeleteCookiesNotificationTask(const TFunction<void (int)> & InCallback,int InValue)
```

AST · строки 123–126

```
124 Инициализирует — : Callback(InCallback) , Value(InValue)
126 Пустое тело функции.
```

<a id="sym-1601679"></a>

## FCefCookieManager::FDeleteCookiesNotificationTask::Execute

Source/Runtime/WebBrowser/Private/CEF/CEFCookieManager.cpp, строка 128 · function

```
void FCefCookieManager::FDeleteCookiesNotificationTask::Execute()
```

Передаёт управление Callback с аргументами Value. Сам вызов записан как отдельная инструкция.

AST · строки 128–131

```
130 Вызывает Callback(Value)
```

<a id="sym-1601680"></a>

## FCefCookieManager::FDeleteCookiesNotificationTask::IMPLEMENT_REFCOUNTING

Source/Runtime/WebBrowser/Private/CEF/CEFCookieManager.cpp, строка 133 · prototype

```
FCefCookieManager::FDeleteCookiesNotificationTask::IMPLEMENT_REFCOUNTING(FDeleteCookiesNotificationTask)
```

[Одноимённые определения макроса](macros.md#macro-662)

<a id="sym-1601681"></a>

## FCefCookieManager::FSetCookieNotificationTask::FSetCookieNotificationTask

Source/Runtime/WebBrowser/Private/CEF/CEFCookieManager.cpp, строка 145 · function

```
FCefCookieManager::FSetCookieNotificationTask::FSetCookieNotificationTask(const TFunction<void (bool)> & InCallback,bool InSuccess)
```

AST · строки 145–148

```
146 Инициализирует — : Callback(InCallback) , bSuccess(InSuccess)
148 Пустое тело функции.
```

<a id="sym-1601682"></a>

## FCefCookieManager::FSetCookieNotificationTask::Execute

Source/Runtime/WebBrowser/Private/CEF/CEFCookieManager.cpp, строка 150 · function

```
void FCefCookieManager::FSetCookieNotificationTask::Execute()
```

Передаёт управление Callback с аргументами bSuccess. Сам вызов записан как отдельная инструкция.

AST · строки 150–153

```
152 Вызывает Callback(bSuccess)
```

<a id="sym-1601683"></a>

## FCefCookieManager::FSetCookieNotificationTask::IMPLEMENT_REFCOUNTING

Source/Runtime/WebBrowser/Private/CEF/CEFCookieManager.cpp, строка 155 · prototype

```
FCefCookieManager::FSetCookieNotificationTask::IMPLEMENT_REFCOUNTING(FSetCookieNotificationTask)
```

[Одноимённые определения макроса](macros.md#macro-662)

<a id="sym-1601684"></a>

## FCefWebBrowserCookieManagerFactory::Create

Source/Runtime/WebBrowser/Private/CEF/CEFCookieManager.cpp, строка 165 · function

```
TSharedRef<IWebBrowserCookieManager> FCefWebBrowserCookieManagerFactory::Create(const CefRefPtr<CefCookieManager> & CookieManager)
```

AST · строки 165–170

```
168 Возвращает MakeShareable(new FCefCookieManager( CookieManager))
```

<a id="sym-1601685"></a>

## FCEFImeHandler::FCEFImeHandler

Source/Runtime/WebBrowser/Private/CEF/CEFImeHandler.cpp, строка 10 · function

```
FCEFImeHandler::FCEFImeHandler(CefRefPtr<CefBrowser> Browser)
```

AST · строки 10–17

```
11 Инициализирует — : InternalCefBrowser(Browser) , TextInputMethodSystem(nullptr) , bHasFocus(false) , bContextWasActiveWhenFocusLost(false)
15 Пустое тело функции.
```

<a id="sym-1601686"></a>

## FCEFImeHandler::OnProcessMessageReceived

Source/Runtime/WebBrowser/Private/CEF/CEFImeHandler.cpp, строка 19 · function

```
bool FCEFImeHandler::OnProcessMessageReceived(CefRefPtr<CefBrowser> Browser,CefProcessId SourceProcess,CefRefPtr<CefProcessMessage> Message)
```

AST · строки 19–28

```
21 Объявляет — bool Result = false;
22 Объявляет — FString MessageName = WCHAR_TO_TCHAR(Message->GetName().ToWString().c_str());
23 Если (MessageName == TEXT("UE::IME::FocusChanged"))
25   Записывает в Result значение HandleFocusChangedMessage(Message->GetArgumentList())
27 Возвращает Result
```

<a id="sym-1601687"></a>

## FCEFImeHandler::SendProcessMessage

Source/Runtime/WebBrowser/Private/CEF/CEFImeHandler.cpp, строка 30 · function

```
void FCEFImeHandler::SendProcessMessage(CefRefPtr<CefProcessMessage> Message)
```

AST · строки 30–36

```
32 Если (IsValid() && InternalCefBrowser->GetMainFrame())
34   Вызывает InternalCefBrowser->GetMainFrame()->SendProcessMessage(PID_RENDERER, Message)
```

<a id="sym-1601688"></a>

## FCEFImeHandler::BindInputMethodSystem

Source/Runtime/WebBrowser/Private/CEF/CEFImeHandler.cpp, строка 38 · function

```
void FCEFImeHandler::BindInputMethodSystem(ITextInputMethodSystem * InTextInputMethodSystem)
```

AST · строки 38–45

```
40 Записывает в TextInputMethodSystem значение InTextInputMethodSystem
41 Если (TextInputMethodSystem && TextInputMethodContext.IsValid())
43   Записывает в TextInputMethodChangeNotifier значение TextInputMethodSystem->RegisterContext(TextInputMethodContext.ToSharedRef())
```

<a id="sym-1601689"></a>

## FCEFImeHandler::UnbindInputMethodSystem

Source/Runtime/WebBrowser/Private/CEF/CEFImeHandler.cpp, строка 47 · function

```
void FCEFImeHandler::UnbindInputMethodSystem()
```

AST · строки 47–54

```
49 Если (TextInputMethodContext.IsValid())
51   Вызывает DestroyContext()
53 Записывает в TextInputMethodSystem значение nullptr
```

<a id="sym-1601690"></a>

## FCEFImeHandler::ActivateContext

Source/Runtime/WebBrowser/Private/CEF/CEFImeHandler.cpp, строка 56 · function

```
void FCEFImeHandler::ActivateContext()
```

AST · строки 56–80

```
58 Если (!TextInputMethodSystem)
60   Завершает вызов без значения
63 Если (!TextInputMethodContext.IsValid())
65   Записывает в TextInputMethodContext значение FCEFTextInputMethodContext::Create(SharedThis(this))
66   Записывает в TextInputMethodChangeNotifier значение TextInputMethodSystem->RegisterContext(TextInputMethodContext.ToSharedRef())
67   Если (TextInputMethodChangeNotifier.IsValid())
69     Вызывает TextInputMethodChangeNotifier->NotifyLayoutChanged(ITextInputMethodChangeNotifier::ELayoutChangeType::Created)
73 Вызывает TextInputMethodContext->UpdateCachedSlateWindow()
75 Объявляет — TSharedRef<FCEFTextInputMethodContext> TextInputMethodContextRef = TextInputMethodContext.ToSharedRef();
76 Если (!TextInputMethodSystem->IsActiveContext(TextInputMethodContextRef))
78   Вызывает TextInputMethodSystem->ActivateContext(TextInputMethodContextRef)
```

<a id="sym-1601691"></a>

## FCEFImeHandler::DeactivateContext

Source/Runtime/WebBrowser/Private/CEF/CEFImeHandler.cpp, строка 82 · function

```
void FCEFImeHandler::DeactivateContext()
```

AST · строки 82–103

```
84 Если (!TextInputMethodSystem || !TextInputMethodContext.IsValid())
86   Завершает вызов без значения
89 Объявляет — TSharedRef<FCEFTextInputMethodContext> TextInputMethodContextRef = TextInputMethodContext.ToSharedRef();
90 Если (TextInputMethodSystem->IsActiveContext(TextInputMethodContextRef))
93   Если (TextInputMethodContextRef->IsComposing())
95     Вызывает TextInputMethodContextRef->AbortComposition()
96     Если (TextInputMethodChangeNotifier.IsValid())
98       Вызывает TextInputMethodChangeNotifier->CancelComposition()
101   Вызывает TextInputMethodSystem->DeactivateContext(TextInputMethodContextRef)
```

<a id="sym-1601692"></a>

## FCEFImeHandler::DestroyContext

Source/Runtime/WebBrowser/Private/CEF/CEFImeHandler.cpp, строка 105 · function

```
void FCEFImeHandler::DestroyContext()
```

AST · строки 105–120

```
107 Если (!TextInputMethodContext.IsValid())
109   Завершает вызов без значения
112 Если (TextInputMethodSystem)
114   Вызывает DeactivateContext()
115   Вызывает TextInputMethodSystem->UnregisterContext(TextInputMethodContext.ToSharedRef())
118 Вызывает TextInputMethodChangeNotifier.Reset()
119 Вызывает TextInputMethodContext.Reset()
```

<a id="sym-1601693"></a>

## FCEFImeHandler::HandleFocusChangedMessage

Source/Runtime/WebBrowser/Private/CEF/CEFImeHandler.cpp, строка 122 · function

```
bool FCEFImeHandler::HandleFocusChangedMessage(CefRefPtr<CefListValue> MessageArguments)
```

AST · строки 122–155

```
124 Если (MessageArguments->GetSize() == 1 && MessageArguments->GetType(0) == VTYPE_STRING)
127   Вызывает DeactivateContext()
128   Возвращает true
130 Иначе
130   Если (MessageArguments->GetSize() == 8 && MessageArguments->GetType(0) == VTYPE_STRING && MessageArguments->GetType(1) == VTYPE_STRING && MessageArguments->GetType(2) == VTYPE_BOOL && MessageArguments->GetType(3) == VTYPE_STRING && MessageArguments->GetType(4) == VTYPE_INT && MessageArguments->GetType(5) == VTYPE_INT && MessageArguments->GetType(6) == VTYPE_INT && MessageArguments->GetType(7) == VTYPE_INT)
140     Объявляет — FString Type = WCHAR_TO_TCHAR(MessageArguments->GetString(0).ToWString().c_str());
141     Объявляет — bool bIsEditable = MessageArguments->GetBool(2);
143     Если (Type == TEXT("DOM_NODE_TYPE_ELEMENT") && bIsEditable)
145       Вызывает ActivateContext()
147     Иначе
149       Вызывает DeactivateContext()
151     Возвращает true
154 Возвращает false
```

<a id="sym-1601694"></a>

## FCEFImeHandler::UnbindCefBrowser

Source/Runtime/WebBrowser/Private/CEF/CEFImeHandler.cpp, строка 157 · function

```
void FCEFImeHandler::UnbindCefBrowser()
```

AST · строки 157–163

```
159 Если (TextInputMethodContext.IsValid())
161   Вызывает DestroyContext()
```

<a id="sym-1601695"></a>

## FCEFImeHandler::CacheBrowserSlateInfo

Source/Runtime/WebBrowser/Private/CEF/CEFImeHandler.cpp, строка 165 · function

```
void FCEFImeHandler::CacheBrowserSlateInfo(const TSharedRef<SWidget> & Widget)
```

Выполняет присваивание InternalBrowserSlateWidget из Widget. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 165–168

```
167 Записывает в InternalBrowserSlateWidget значение Widget
```

<a id="sym-1601696"></a>

## FCEFImeHandler::SetFocus

Source/Runtime/WebBrowser/Private/CEF/CEFImeHandler.cpp, строка 170 · function

```
void FCEFImeHandler::SetFocus(bool bInFocus)
```

AST · строки 170–197

```
173 Если (bInFocus == bHasFocus)
175   Завершает вызов без значения
178 Записывает в bHasFocus значение bInFocus
180 Если (!TextInputMethodSystem || !TextInputMethodContext.IsValid())
182   Завершает вызов без значения
185 Если (!bInFocus)
188   Записывает в bContextWasActiveWhenFocusLost значение TextInputMethodSystem->IsActiveContext(TextInputMethodContext.ToSharedRef())
189   Вызывает DeactivateContext()
191 Иначе
191   Если (bContextWasActiveWhenFocusLost)
195     Вызывает ActivateContext()
```

<a id="sym-1601697"></a>

## FCEFImeHandler::UpdateCachedGeometry

Source/Runtime/WebBrowser/Private/CEF/CEFImeHandler.cpp, строка 199 · function

```
void FCEFImeHandler::UpdateCachedGeometry(const FGeometry & AllottedGeometry)
```

AST · строки 199–209

```
201 Если (TextInputMethodContext.IsValid() && TextInputMethodContext->UpdateCachedGeometry(AllottedGeometry))
204   Если (TextInputMethodChangeNotifier.IsValid())
206     Вызывает TextInputMethodChangeNotifier->NotifyLayoutChanged(ITextInputMethodChangeNotifier::ELayoutChangeType::Changed)
```

<a id="sym-1601698"></a>

## FCEFImeHandler::CEFCompositionRangeChanged

Source/Runtime/WebBrowser/Private/CEF/CEFImeHandler.cpp, строка 211 · function

```
void FCEFImeHandler::CEFCompositionRangeChanged(const CefRange & SelectionRange,const CefRenderHandler::RectList & CharacterBounds)
```

AST · строки 211–221

```
213 Если (TextInputMethodContext.IsValid() && TextInputMethodContext->CEFCompositionRangeChanged(SelectionRange, CharacterBounds))
216   Если (TextInputMethodChangeNotifier.IsValid())
218     Вызывает TextInputMethodChangeNotifier->NotifyLayoutChanged(ITextInputMethodChangeNotifier::ELayoutChangeType::Changed)
```

<a id="sym-1601699"></a>

## FCEFImeHandler::CEFTextSelectionChanged

Source/Runtime/WebBrowser/Private/CEF/CEFImeHandler.cpp, строка 223 · function

```
void FCEFImeHandler::CEFTextSelectionChanged(const CefString & SelectedText,const CefRange & SelectionRange)
```

AST · строки 223–233

```
225 Если (TextInputMethodContext.IsValid() && TextInputMethodContext->CEFTextSelectionChanged(SelectedText, SelectionRange))
228   Если (TextInputMethodChangeNotifier.IsValid())
230     Вызывает TextInputMethodChangeNotifier->NotifySelectionChanged()
```

<a id="sym-1601700"></a>

## FCEFImeHandler::FCEFImeHandler

Source/Runtime/WebBrowser/Private/CEF/CEFImeHandler.h, строка 43 · prototype

```
FCEFImeHandler::FCEFImeHandler(CefRefPtr<CefBrowser> Browser)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601685)

<a id="sym-1601701"></a>

## FCEFImeHandler::UnbindCefBrowser

Source/Runtime/WebBrowser/Private/CEF/CEFImeHandler.h, строка 45 · prototype

```
void FCEFImeHandler::UnbindCefBrowser()
```

[Разбор связанной реализации](symbols-1602.md#sym-1601694)

<a id="sym-1601702"></a>

## FCEFImeHandler::CacheBrowserSlateInfo

Source/Runtime/WebBrowser/Private/CEF/CEFImeHandler.h, строка 46 · prototype

```
void FCEFImeHandler::CacheBrowserSlateInfo(const TSharedRef<SWidget> & Widget)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601695)

<a id="sym-1601703"></a>

## FCEFImeHandler::SetFocus

Source/Runtime/WebBrowser/Private/CEF/CEFImeHandler.h, строка 47 · prototype

```
void FCEFImeHandler::SetFocus(bool bInFocus)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601696)

<a id="sym-1601704"></a>

## FCEFImeHandler::UpdateCachedGeometry

Source/Runtime/WebBrowser/Private/CEF/CEFImeHandler.h, строка 48 · prototype

```
void FCEFImeHandler::UpdateCachedGeometry(const FGeometry & AllottedGeometry)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601697)

<a id="sym-1601705"></a>

## FCEFImeHandler::CEFCompositionRangeChanged

Source/Runtime/WebBrowser/Private/CEF/CEFImeHandler.h, строка 56 · prototype

```
void FCEFImeHandler::CEFCompositionRangeChanged(const CefRange & SelectionRange,const CefRenderHandler::RectList & CharacterBounds)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601698)

Комментарий исходника

```
Called when the IME composition DOM node has changed.

@param SelectionRange The range of characters that have been selected.
@param CharacterBounds The bounds of each character in view coordinates.
```

<a id="sym-1601706"></a>

## FCEFImeHandler::CEFTextSelectionChanged

Source/Runtime/WebBrowser/Private/CEF/CEFImeHandler.h, строка 63 · prototype

```
void FCEFImeHandler::CEFTextSelectionChanged(const CefString & SelectedText,const CefRange & SelectionRange)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601699)

Комментарий исходника

```
Called when the text selection has changed for a text field in a web page, used for IME.
@param SelectedText The selected text.
@param SelectionRange The range of characters that have been selected.
```

<a id="sym-1601707"></a>

## FCEFImeHandler::OnProcessMessageReceived

Source/Runtime/WebBrowser/Private/CEF/CEFImeHandler.h, строка 73 · prototype

```
bool FCEFImeHandler::OnProcessMessageReceived(CefRefPtr<CefBrowser> Browser,CefProcessId SourceProcess,CefRefPtr<CefProcessMessage> Message)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601686)

Комментарий исходника

```
Called when a message was received from the renderer process.

@param Browser The CefBrowser for this window.
@param SourceProcess The process id of the sender of the message. Currently always PID_RENDERER.
@param Message The actual message.
@return true if the message was handled, else false.
```

<a id="sym-1601708"></a>

## FCEFImeHandler::SendProcessMessage

Source/Runtime/WebBrowser/Private/CEF/CEFImeHandler.h, строка 81 · prototype

```
void FCEFImeHandler::SendProcessMessage(CefRefPtr<CefProcessMessage> Message)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601687)

Комментарий исходника

```
Sends a message to the renderer process.
See https://bitbucket.org/chromiumembedded/cef/wiki/GeneralUsage#markdown-header-inter-process-communication-ipc for more information.

@param Message the message to send to the renderer process
```

<a id="sym-1601709"></a>

## FCEFImeHandler::BindInputMethodSystem

Source/Runtime/WebBrowser/Private/CEF/CEFImeHandler.h, строка 85 · prototype

```
void FCEFImeHandler::BindInputMethodSystem(ITextInputMethodSystem * InTextInputMethodSystem)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601688)

<a id="sym-1601710"></a>

## FCEFImeHandler::UnbindInputMethodSystem

Source/Runtime/WebBrowser/Private/CEF/CEFImeHandler.h, строка 86 · prototype

```
void FCEFImeHandler::UnbindInputMethodSystem()
```

[Разбор связанной реализации](symbols-1602.md#sym-1601689)

<a id="sym-1601711"></a>

## FCEFImeHandler::IsValid

Source/Runtime/WebBrowser/Private/CEF/CEFImeHandler.h, строка 91 · function

```
bool FCEFImeHandler::IsValid()
```

AST · строки 91–94

```
93 Возвращает InternalCefBrowser.get() != nullptr
```

<a id="sym-1601712"></a>

## FCEFImeHandler::ActivateContext

Source/Runtime/WebBrowser/Private/CEF/CEFImeHandler.h, строка 96 · prototype

```
void FCEFImeHandler::ActivateContext()
```

[Разбор связанной реализации](symbols-1602.md#sym-1601690)

<a id="sym-1601713"></a>

## FCEFImeHandler::DeactivateContext

Source/Runtime/WebBrowser/Private/CEF/CEFImeHandler.h, строка 97 · prototype

```
void FCEFImeHandler::DeactivateContext()
```

[Разбор связанной реализации](symbols-1602.md#sym-1601691)

<a id="sym-1601714"></a>

## FCEFImeHandler::DestroyContext

Source/Runtime/WebBrowser/Private/CEF/CEFImeHandler.h, строка 98 · prototype

```
void FCEFImeHandler::DestroyContext()
```

[Разбор связанной реализации](symbols-1602.md#sym-1601692)

<a id="sym-1601715"></a>

## FCEFImeHandler::HandleFocusChangedMessage

Source/Runtime/WebBrowser/Private/CEF/CEFImeHandler.h, строка 101 · prototype

```
bool FCEFImeHandler::HandleFocusChangedMessage(CefRefPtr<CefListValue> MessageArguments)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601693)

Комментарий исходника

```
Message handling helpers
```

<a id="sym-1601716"></a>

## __anonb064683f0111::CopyContainerValue

Source/Runtime/WebBrowser/Private/CEF/CEFJSScripting.cpp, строка 21 · function

```
bool __anonb064683f0111::CopyContainerValue(DestContainerType DestContainer,SrcContainerType SrcContainer,DestKeyType DestKey,SrcKeyType SrcKey)
```

AST · строки 21–46

```
23 Выбор ветви — switch (SrcContainer->GetType(SrcKey))
25   Ветка VTYPE_NULL
26     Возвращает DestContainer->SetNull(DestKey)
27   Ветка VTYPE_BOOL
28     Возвращает DestContainer->SetBool(DestKey, SrcContainer->GetBool(SrcKey))
29   Ветка VTYPE_INT
30     Возвращает DestContainer->SetInt(DestKey, SrcContainer->GetInt(SrcKey))
31   Ветка VTYPE_DOUBLE
32     Возвращает DestContainer->SetDouble(DestKey, SrcContainer->GetDouble(SrcKey))
33   Ветка VTYPE_STRING
34     Возвращает DestContainer->SetString(DestKey, SrcContainer->GetString(SrcKey))
35   Ветка VTYPE_BINARY
36     Возвращает DestContainer->SetBinary(DestKey, SrcContainer->GetBinary(SrcKey))
37   Ветка VTYPE_DICTIONARY
38     Возвращает DestContainer->SetDictionary(DestKey, SrcContainer->GetDictionary(SrcKey))
39   Ветка VTYPE_LIST
40     Возвращает DestContainer->SetList(DestKey, SrcContainer->GetList(SrcKey))
41   Ветка VTYPE_INVALID
42   Ветка default
43     Возвращает false
```

<a id="sym-1601717"></a>

## FCEFJSScripting::ConvertStruct

Source/Runtime/WebBrowser/Private/CEF/CEFJSScripting.cpp, строка 49 · function

```
CefRefPtr<CefDictionaryValue> FCEFJSScripting::ConvertStruct(UStruct * TypeInfo,const void * StructPtr)
```

AST · строки 49–59

```
51 Объявляет — FCEFJSStructSerializerBackend Backend (SharedThis(this));
52 Вызывает FStructSerializer::Serialize(StructPtr, *TypeInfo, Backend)
54 Объявляет — CefRefPtr<CefDictionaryValue> Result = CefDictionaryValue::Create();
55 Вызывает Result->SetString("$type", "struct")
56 Вызывает Result->SetString("$ue4Type", TCHAR_TO_WCHAR(*GetBindingName(TypeInfo)))
57 Вызывает Result->SetDictionary("$value", Backend.GetResult())
58 Возвращает Result
```

<a id="sym-1601718"></a>

## FCEFJSScripting::ConvertObject

Source/Runtime/WebBrowser/Private/CEF/CEFJSScripting.cpp, строка 61 · function

```
CefRefPtr<CefDictionaryValue> FCEFJSScripting::ConvertObject(UObject * Object)
```

AST · строки 61–79

```
63 Объявляет — CefRefPtr<CefDictionaryValue> Result = CefDictionaryValue::Create();
64 Вызывает RetainBinding(Object)
66 Объявляет — UClass* Class = Object->GetClass();
67 Объявляет — CefRefPtr<CefListValue> MethodNames = CefListValue::Create();
68 Объявляет — int32 MethodIndex = 0;
69 Цикл — for (TFieldIterator<UFunction> FunctionIt(Class, EFieldIteratorFlags::IncludeSuper); FunctionIt; ++FunctionIt)
71   Объявляет — UFunction* Function = *FunctionIt;
72   Вызывает MethodNames->SetString(MethodIndex++, TCHAR_TO_WCHAR(*GetBindingName(Function)))
75 Вызывает Result->SetString("$type", "uobject")
76 Вызывает Result->SetString("$id", TCHAR_TO_WCHAR(*PtrToGuid(Object).ToString(EGuidFormats::Digits)))
77 Вызывает Result->SetList("$methods", MethodNames)
78 Возвращает Result
```

<a id="sym-1601719"></a>

## FCEFJSScripting::OnProcessMessageReceived

Source/Runtime/WebBrowser/Private/CEF/CEFJSScripting.cpp, строка 82 · function

```
bool FCEFJSScripting::OnProcessMessageReceived(CefRefPtr<CefBrowser> Browser,CefProcessId SourceProcess,CefRefPtr<CefProcessMessage> Message)
```

AST · строки 82–95

```
84 Объявляет — bool Result = false;
85 Объявляет — FString MessageName = WCHAR_TO_TCHAR(Message->GetName().ToWString().c_str());
86 Если (MessageName == TEXT("UE::ExecuteUObjectMethod"))
88   Записывает в Result значение HandleExecuteUObjectMethodMessage(Message->GetArgumentList())
90 Иначе
90   Если (MessageName == TEXT("UE::ReleaseUObject"))
92     Записывает в Result значение HandleReleaseUObjectMessage(Message->GetArgumentList())
94 Возвращает Result
```

<a id="sym-1601720"></a>

## FCEFJSScripting::SendProcessMessage

Source/Runtime/WebBrowser/Private/CEF/CEFJSScripting.cpp, строка 97 · function

```
void FCEFJSScripting::SendProcessMessage(CefRefPtr<CefProcessMessage> Message)
```

AST · строки 97–103

```
99 Если (IsValid() && InternalCefBrowser->GetMainFrame())
101   Вызывает InternalCefBrowser->GetMainFrame()->SendProcessMessage(PID_RENDERER, Message)
```

<a id="sym-1601721"></a>

## FCEFJSScripting::GetPermanentBindings

Source/Runtime/WebBrowser/Private/CEF/CEFJSScripting.cpp, строка 105 · function

```
CefRefPtr<CefDictionaryValue> FCEFJSScripting::GetPermanentBindings()
```

AST · строки 105–116

```
107 Объявляет — CefRefPtr<CefDictionaryValue> Result = CefDictionaryValue::Create();
109 Объявляет — TMap<FString, UObject*> CachedPermanentUObjectsByName = PermanentUObjectsByName;
111 Перебор — for(auto& Entry : CachedPermanentUObjectsByName)
113   Вызывает Result->SetDictionary(TCHAR_TO_WCHAR(*Entry.Key), ConvertObject(Entry.Value))
115 Возвращает Result
```

<a id="sym-1601722"></a>

## FCEFJSScripting::BindUObject

Source/Runtime/WebBrowser/Private/CEF/CEFJSScripting.cpp, строка 119 · function

```
void FCEFJSScripting::BindUObject(const FString & Name,UObject * Object,bool bIsPermanent)
```

AST · строки 119–148

```
121 Объявляет — const FString ExposedName = GetBindingName(Name, Object);
122 Объявляет — CefRefPtr<CefDictionaryValue> Converted = ConvertObject(Object);
123 Если (bIsPermanent)
126   Если (BoundObjects[Object].bIsPermanent)
128     Завершает вызов без значения
131   Если (PermanentUObjectsByName.Contains(ExposedName))
133     Завершает вызов без значения
135   Записывает в BoundObjects[Object] значение {true, -1}
136   Вызывает PermanentUObjectsByName.Add(ExposedName, Object)
139 Объявляет — CefRefPtr<CefProcessMessage> SetValueMessage = CefProcessMessage::Create(TCHAR_TO_WCHAR(TEXT("UE::SetValue")));
140 Объявляет — CefRefPtr<CefListValue>MessageArguments = SetValueMessage->GetArgumentList();
141 Объявляет — CefRefPtr<CefDictionaryValue> Value = CefDictionaryValue::Create();
142 Вызывает Value->SetString("name", TCHAR_TO_WCHAR(*ExposedName))
143 Вызывает Value->SetDictionary("value", Converted)
144 Вызывает Value->SetBool("permanent", bIsPermanent)
146 Вызывает MessageArguments->SetDictionary(0, Value)
147 Вызывает SendProcessMessage(SetValueMessage)
```

<a id="sym-1601723"></a>

## FCEFJSScripting::UnbindUObject

Source/Runtime/WebBrowser/Private/CEF/CEFJSScripting.cpp, строка 150 · function

```
void FCEFJSScripting::UnbindUObject(const FString & Name,UObject * Object,bool bIsPermanent)
```

AST · строки 150–178

```
152 Объявляет — const FString ExposedName = GetBindingName(Name, Object);
154 Если (bIsPermanent)
157   Если (PermanentUObjectsByName.Contains(ExposedName) && (Object == nullptr || PermanentUObjectsByName[ExposedName] == Object))
159     Записывает в Object значение PermanentUObjectsByName.FindAndRemoveChecked(ExposedName)
160     Вызывает BoundObjects.Remove(Object)
161     Завершает вызов без значения
163   Иначе
165     Завершает вызов без значения
169 Объявляет — CefRefPtr<CefProcessMessage> DeleteValueMessage = CefProcessMessage::Create(TCHAR_TO_WCHAR(TEXT("UE::DeleteValue")));
170 Объявляет — CefRefPtr<CefListValue>MessageArguments = DeleteValueMessage->GetArgumentList();
171 Объявляет — CefRefPtr<CefDictionaryValue> Info = CefDictionaryValue::Create();
172 Вызывает Info->SetString("name", TCHAR_TO_WCHAR(*ExposedName))
173 Вызывает Info->SetString("id", TCHAR_TO_WCHAR(*PtrToGuid(Object).ToString(EGuidFormats::Digits)))
174 Вызывает Info->SetBool("permanent", bIsPermanent)
176 Вызывает MessageArguments->SetDictionary(0, Info)
177 Вызывает SendProcessMessage(DeleteValueMessage)
```

<a id="sym-1601724"></a>

## FCEFJSScripting::HandleReleaseUObjectMessage

Source/Runtime/WebBrowser/Private/CEF/CEFJSScripting.cpp, строка 180 · function

```
bool FCEFJSScripting::HandleReleaseUObjectMessage(CefRefPtr<CefListValue> MessageArguments)
```

AST · строки 180–204

```
182 Объявляет — FGuid ObjectKey;
184 Если (MessageArguments->GetSize() != 1 || MessageArguments->GetType(0) != VTYPE_STRING)
187   Возвращает false
190 Если (!FGuid::Parse(FString(WCHAR_TO_TCHAR(MessageArguments->GetString(0).ToWString().c_str())), ObjectKey))
193   Возвращает false
196 Объявляет — UObject* Object = GuidToPtr(ObjectKey);
197 Если ( Object == nullptr )
200   Возвращает false
202 Вызывает ReleaseBinding(Object)
203 Возвращает true
```

<a id="sym-1601725"></a>

## FCEFJSScripting::HandleExecuteUObjectMethodMessage

Source/Runtime/WebBrowser/Private/CEF/CEFJSScripting.cpp, строка 206 · function

```
bool FCEFJSScripting::HandleExecuteUObjectMethodMessage(CefRefPtr<CefListValue> MessageArguments)
```

AST · строки 206–344

```
208 Объявляет — FGuid ObjectKey;
210 Если (MessageArguments->GetSize() != 4 || MessageArguments->GetType(0) != VTYPE_STRING || MessageArguments->GetType(1) != VTYPE_STRING || MessageArguments->GetType(2) != VTYPE_STRING || MessageArguments->GetType(3) != VTYPE_LIST )
218   Возвращает false
221 Если (!FGuid::Parse(FString(WCHAR_TO_TCHAR(MessageArguments->GetString(0).ToWString().c_str())), ObjectKey))
224   Возвращает false
228 Объявляет — FGuid ResultCallbackId;
229 Если (!FGuid::Parse(FString(WCHAR_TO_TCHAR(MessageArguments->GetString(2).ToWString().c_str())), ResultCallbackId))
232   Возвращает false
235 Объявляет — UObject* Object = GuidToPtr(ObjectKey);
236 Если (Object == nullptr)
239   Вызывает InvokeJSErrorResult(ResultCallbackId, TEXT("Unknown UObject ID"))
240   Возвращает true
243 Объявляет — FName MethodName = WCHAR_TO_TCHAR(MessageArguments->GetString(1).ToWString().c_str());
244 Объявляет — UFunction* Function = Object->FindFunction(MethodName);
245 Если (!Function)
247   Вызывает InvokeJSErrorResult(ResultCallbackId, TEXT("Unknown UObject Function"))
248   Возвращает true
251 Объявляет — uint16 ParamsSize = Function->ParmsSize;
252 Объявляет — uint8* Params = nullptr;
253 Объявляет — FProperty* ReturnParam = nullptr;
254 Объявляет — FProperty* PromiseParam = nullptr;
256 Если (ParamsSize > 0)
259   Объявляет — CefRefPtr<CefDictionaryValue> NamedArgs = CefDictionaryValue::Create();
260   Объявляет — int32 CurrentArg = 0;
261   Объявляет — CefRefPtr<CefListValue> CefArgs = MessageArguments->GetList(3);
262   Цикл — for ( TFieldIterator<FProperty> It(Function); It; ++It )
264     Объявляет — FProperty* Param = *It;
265     Если (Param->PropertyFlags & CPF_Parm)
267       Если (Param->PropertyFlags & CPF_ReturnParm)
269         Записывает в ReturnParam значение Param
271       Иначе
273         Объявляет — FStructProperty *StructProperty = CastField<FStructProperty>(Param);
274         Если (StructProperty && StructProperty->Struct->IsChildOf(FWebJSResponse::StaticStruct()))
276           Записывает в PromiseParam значение Param
278         Иначе
280           Вызывает CopyContainerValue(NamedArgs, CefArgs, CefString(TCHAR_TO_WCHAR(*GetBindingName(Param))), CurrentArg)
281           Операция — CurrentArg++
288   Вызывает check(nullptr == Params)
289   Записывает в Params значение (uint8*)FMemory::Malloc(Function->GetStructureSize())
290   Вызывает Function->InitializeStruct(Params)
291   Объявляет — FCEFJSStructDeserializerBackend Backend = FCEFJSStructDeserializerBackend(SharedThis(this), NamedArgs);
292   Вызывает FStructDeserializer::Deserialize(Params, *Function, Backend)
295 Если (PromiseParam)
297   Объявляет — FWebJSResponse* PromisePtr = PromiseParam->ContainerPtrToValuePtr<FWebJSResponse>(Params);
298   Если (PromisePtr)
300     Записывает в *PromisePtr значение FWebJSResponse(SharedThis(this), ResultCallbackId)
304 Вызывает Object->ProcessEvent(Function, Params)
305 Объявляет — CefRefPtr<CefListValue> Results = CefListValue::Create();
307 Если ( ! PromiseParam )
309   Если ( ReturnParam )
311     Объявляет — FStructSerializerPolicies ReturnPolicies;
312     Записывает в ReturnPolicies.PropertyFilter значение [&](const FProperty* CandidateProperty, const FProperty* ParentProperty) { return ParentProperty != nullptr || CandidateProperty == ReturnParam; }
316     Объявляет — FCEFJSStructSerializerBackend ReturnBackend(SharedThis(this));
317     Вызывает FStructSerializer::Serialize(Params, *Function, ReturnBackend, ReturnPolicies)
318     Объявляет — CefRefPtr<CefDictionaryValue> ResultDict = ReturnBackend.GetResult();
321     Вызывает CopyContainerValue(Results, ResultDict, 0, TCHAR_TO_WCHAR(*GetBindingName(ReturnParam)))
323   Вызывает InvokeJSFunction(ResultCallbackId, Results, false)
326 Если (Params)
329   Цикл — for (TFieldIterator<FProperty> It(Function); It && It->HasAnyPropertyFlags(CPF_Parm); ++It)
331     Если (It->HasAnyPropertyFlags(CPF_NoDestructor) || !It->IsInContainer(Function->GetStructureSize()))
333       Переходит к следующей итерации — continue;
336     Вызывает It->DestroyValue_InContainer(Params)
339   Вызывает FMemory::Free(Params)
340   Записывает в Params значение nullptr
343 Возвращает true
```

<a id="sym-1601726"></a>

## FCEFJSScripting::HandleExecuteUObjectMethodMessage::__anonb064683f0202

Source/Runtime/WebBrowser/Private/CEF/CEFJSScripting.cpp, строка 313 · function

```
FCEFJSScripting::HandleExecuteUObjectMethodMessage::__anonb064683f0202(const FProperty* CandidateProperty, const FProperty* ParentProperty)
```

Лямбда AST · строки 313–315

```
312 Захват лямбды — [&]
314 Возвращает ParentProperty != nullptr || CandidateProperty == ReturnParam
```

<a id="sym-1601727"></a>

## FCEFJSScripting::UnbindCefBrowser

Source/Runtime/WebBrowser/Private/CEF/CEFJSScripting.cpp, строка 346 · function

```
void FCEFJSScripting::UnbindCefBrowser()
```

Выполняет присваивание InternalCefBrowser из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 346–349

```
348 Записывает в InternalCefBrowser значение nullptr
```

<a id="sym-1601728"></a>

## FCEFJSScripting::InvokeJSErrorResult

Source/Runtime/WebBrowser/Private/CEF/CEFJSScripting.cpp, строка 351 · function

```
void FCEFJSScripting::InvokeJSErrorResult(FGuid FunctionId,const FString & Error)
```

AST · строки 351–356

```
353 Объявляет — CefRefPtr<CefListValue> FunctionArguments = CefListValue::Create();
354 Вызывает FunctionArguments->SetString(0, TCHAR_TO_WCHAR(*Error))
355 Вызывает InvokeJSFunction(FunctionId, FunctionArguments, true)
```

<a id="sym-1601729"></a>

## FCEFJSScripting::InvokeJSFunction

Source/Runtime/WebBrowser/Private/CEF/CEFJSScripting.cpp, строка 358 · function

```
void FCEFJSScripting::InvokeJSFunction(FGuid FunctionId,int32 ArgCount,FWebJSParam Arguments[],bool bIsError)
```

AST · строки 358–366

```
360 Объявляет — CefRefPtr<CefListValue> FunctionArguments = CefListValue::Create();
361 Цикл — for ( int32 i=0; i<ArgCount; i++)
363   Вызывает SetConverted(FunctionArguments, i, Arguments[i])
365 Вызывает InvokeJSFunction(FunctionId, FunctionArguments, bIsError)
```

<a id="sym-1601730"></a>

## FCEFJSScripting::InvokeJSFunction

Source/Runtime/WebBrowser/Private/CEF/CEFJSScripting.cpp, строка 368 · function

```
void FCEFJSScripting::InvokeJSFunction(FGuid FunctionId,const CefRefPtr<CefListValue> & FunctionArguments,bool bIsError)
```

AST · строки 368–376

```
370 Объявляет — CefRefPtr<CefProcessMessage> Message = CefProcessMessage::Create(TCHAR_TO_WCHAR(TEXT("UE::ExecuteJSFunction")));
371 Объявляет — CefRefPtr<CefListValue> MessageArguments = Message->GetArgumentList();
372 Вызывает MessageArguments->SetString(0, TCHAR_TO_WCHAR(*FunctionId.ToString(EGuidFormats::Digits)))
373 Вызывает MessageArguments->SetList(1, FunctionArguments)
374 Вызывает MessageArguments->SetBool(2, bIsError)
375 Вызывает SendProcessMessage(Message)
```

<a id="sym-1601731"></a>

## FCEFJSScripting::FCEFJSScripting

Source/Runtime/WebBrowser/Private/CEF/CEFJSScripting.h, строка 48 · function

```
FCEFJSScripting::FCEFJSScripting(CefRefPtr<CefBrowser> Browser,bool bJSBindingToLoweringEnabled)
```

AST · строки 48–51

```
49 Инициализирует — : FWebJSScripting(bJSBindingToLoweringEnabled) , InternalCefBrowser(Browser)
51 Пустое тело функции.
```

<a id="sym-1601732"></a>

## FCEFJSScripting::UnbindCefBrowser

Source/Runtime/WebBrowser/Private/CEF/CEFJSScripting.h, строка 53 · prototype

```
void FCEFJSScripting::UnbindCefBrowser()
```

[Разбор связанной реализации](symbols-1602.md#sym-1601727)

<a id="sym-1601733"></a>

## FCEFJSScripting::BindUObject

Source/Runtime/WebBrowser/Private/CEF/CEFJSScripting.h, строка 55 · prototype

```
void FCEFJSScripting::BindUObject(const FString & Name,UObject * Object,bool bIsPermanent=true)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601722)

<a id="sym-1601734"></a>

## FCEFJSScripting::UnbindUObject

Source/Runtime/WebBrowser/Private/CEF/CEFJSScripting.h, строка 56 · prototype

```
void FCEFJSScripting::UnbindUObject(const FString & Name,UObject * Object=nullptr,bool bIsPermanent=true)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601723)

<a id="sym-1601735"></a>

## FCEFJSScripting::OnProcessMessageReceived

Source/Runtime/WebBrowser/Private/CEF/CEFJSScripting.h, строка 66 · prototype

```
bool FCEFJSScripting::OnProcessMessageReceived(CefRefPtr<CefBrowser> Browser,CefProcessId SourceProcess,CefRefPtr<CefProcessMessage> Message)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601719)

Комментарий исходника

```
Called when a message was received from the renderer process.

@param Browser The CefBrowser for this window.
@param SourceProcess The process id of the sender of the message. Currently always PID_RENDERER.
@param Message The actual message.
@return true if the message was handled, else false.
```

<a id="sym-1601736"></a>

## FCEFJSScripting::SendProcessMessage

Source/Runtime/WebBrowser/Private/CEF/CEFJSScripting.h, строка 74 · prototype

```
void FCEFJSScripting::SendProcessMessage(CefRefPtr<CefProcessMessage> Message)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601720)

Комментарий исходника

```
Sends a message to the renderer process.
See https://bitbucket.org/chromiumembedded/cef/wiki/GeneralUsage#markdown-header-inter-process-communication-ipc for more information.

@param Message the message to send to the renderer process
```

<a id="sym-1601737"></a>

## FCEFJSScripting::ConvertStruct

Source/Runtime/WebBrowser/Private/CEF/CEFJSScripting.h, строка 76 · prototype

```
CefRefPtr<CefDictionaryValue> FCEFJSScripting::ConvertStruct(UStruct * TypeInfo,const void * StructPtr)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601717)

<a id="sym-1601738"></a>

## FCEFJSScripting::ConvertObject

Source/Runtime/WebBrowser/Private/CEF/CEFJSScripting.h, строка 77 · prototype

```
CefRefPtr<CefDictionaryValue> FCEFJSScripting::ConvertObject(UObject * Object)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601718)

<a id="sym-1601739"></a>

## FCEFJSScripting::SetConverted

Source/Runtime/WebBrowser/Private/CEF/CEFJSScripting.h, строка 81 · function

```
bool FCEFJSScripting::SetConverted(CefRefPtr<ContainerType> Container,KeyType Key,FWebJSParam & Param)
```

AST · строки 81–136

```
83 Выбор ветви — switch (Param.Tag)
85   Ветка FWebJSParam::PTYPE_NULL
86     Возвращает Container->SetNull(Key)
87   Ветка FWebJSParam::PTYPE_BOOL
88     Возвращает Container->SetBool(Key, Param.BoolValue)
89   Ветка FWebJSParam::PTYPE_DOUBLE
90     Возвращает Container->SetDouble(Key, Param.DoubleValue)
91   Ветка FWebJSParam::PTYPE_INT
92     Возвращает Container->SetInt(Key, Param.IntValue)
93   Ветка FWebJSParam::PTYPE_STRING
95     Объявляет — CefString ConvertedString = TCHAR_TO_WCHAR(**Param.StringValue);
96     Возвращает Container->SetString(Key, ConvertedString)
98   Ветка FWebJSParam::PTYPE_OBJECT
100     Если (Param.ObjectValue == nullptr)
102       Возвращает Container->SetNull(Key)
104     Иначе
106       Объявляет — CefRefPtr<CefDictionaryValue> ConvertedObject = ConvertObject(Param.ObjectValue);
107       Возвращает Container->SetDictionary(Key, ConvertedObject)
110   Ветка FWebJSParam::PTYPE_STRUCT
112     Объявляет — CefRefPtr<CefDictionaryValue> ConvertedStruct = ConvertStruct(Param.StructValue->GetTypeInfo(), Param.StructValue->GetData());
113     Возвращает Container->SetDictionary(Key, ConvertedStruct)
115   Ветка FWebJSParam::PTYPE_ARRAY
117     Объявляет — CefRefPtr<CefListValue> ConvertedArray = CefListValue::Create();
118     Цикл — for(int i=0; i < Param.ArrayValue->Num(); ++i)
120       Вызывает SetConverted(ConvertedArray, i, (*Param.ArrayValue)[i])
122     Возвращает Container->SetList(Key, ConvertedArray)
124   Ветка FWebJSParam::PTYPE_MAP
126     Объявляет — CefRefPtr<CefDictionaryValue> ConvertedMap = CefDictionaryValue::Create();
127     Перебор — for(auto& Pair : *Param.MapValue)
129       Вызывает SetConverted(ConvertedMap, TCHAR_TO_WCHAR(*Pair.Key), Pair.Value)
131     Возвращает Container->SetDictionary(Key, ConvertedMap)
133   Ветка default
134     Возвращает false
```

<a id="sym-1601740"></a>

## FCEFJSScripting::GetPermanentBindings

Source/Runtime/WebBrowser/Private/CEF/CEFJSScripting.h, строка 138 · prototype

```
CefRefPtr<CefDictionaryValue> FCEFJSScripting::GetPermanentBindings()
```

[Разбор связанной реализации](symbols-1602.md#sym-1601721)

<a id="sym-1601741"></a>

## FCEFJSScripting::InvokeJSFunction

Source/Runtime/WebBrowser/Private/CEF/CEFJSScripting.h, строка 140 · prototype

```
void FCEFJSScripting::InvokeJSFunction(FGuid FunctionId,int32 ArgCount,FWebJSParam Arguments[],bool bIsError=false)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601729)

<a id="sym-1601742"></a>

## FCEFJSScripting::InvokeJSFunction

Source/Runtime/WebBrowser/Private/CEF/CEFJSScripting.h, строка 141 · prototype

```
void FCEFJSScripting::InvokeJSFunction(FGuid FunctionId,const CefRefPtr<CefListValue> & FunctionArguments,bool bIsError=false)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601730)

<a id="sym-1601743"></a>

## FCEFJSScripting::InvokeJSErrorResult

Source/Runtime/WebBrowser/Private/CEF/CEFJSScripting.h, строка 142 · prototype

```
void FCEFJSScripting::InvokeJSErrorResult(FGuid FunctionId,const FString & Error)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601728)

<a id="sym-1601744"></a>

## FCEFJSScripting::ConvertStructArgImpl

Source/Runtime/WebBrowser/Private/CEF/CEFJSScripting.h, строка 145 · prototype

```
bool FCEFJSScripting::ConvertStructArgImpl(uint8 * Args,FProperty * Param,CefRefPtr<CefListValue> List,int32 Index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1601745"></a>

## FCEFJSScripting::IsValid

Source/Runtime/WebBrowser/Private/CEF/CEFJSScripting.h, строка 147 · function

```
bool FCEFJSScripting::IsValid()
```

AST · строки 147–150

```
149 Возвращает InternalCefBrowser.get() != nullptr
```

<a id="sym-1601746"></a>

## FCEFJSScripting::HandleExecuteUObjectMethodMessage

Source/Runtime/WebBrowser/Private/CEF/CEFJSScripting.h, строка 154 · prototype

```
bool FCEFJSScripting::HandleExecuteUObjectMethodMessage(CefRefPtr<CefListValue> MessageArguments)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601725)

<a id="sym-1601747"></a>

## FCEFJSScripting::HandleReleaseUObjectMessage

Source/Runtime/WebBrowser/Private/CEF/CEFJSScripting.h, строка 155 · prototype

```
bool FCEFJSScripting::HandleReleaseUObjectMessage(CefRefPtr<CefListValue> MessageArguments)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601724)

<a id="sym-1601748"></a>

## __anon49733c1c0111::GetNumeric

Source/Runtime/WebBrowser/Private/CEF/CEFJSStructDeserializerBackend.cpp, строка 14 · function

```
ValueType __anon49733c1c0111::GetNumeric(CefRefPtr<ContainerType> Container,KeyType Key)
```

AST · строки 14–32

```
16 Выбор ветви — switch(Container->GetType(Key))
18   Ветка VTYPE_BOOL
19     Возвращает static_cast<ValueType>(Container->GetBool(Key))
20   Ветка VTYPE_INT
21     Возвращает static_cast<ValueType>(Container->GetInt(Key))
22   Ветка VTYPE_DOUBLE
23     Возвращает static_cast<ValueType>(Container->GetDouble(Key))
24   Ветка VTYPE_STRING
25   Ветка VTYPE_DICTIONARY
26   Ветка VTYPE_LIST
27   Ветка VTYPE_NULL
28   Ветка VTYPE_BINARY
29   Ветка default
30     Возвращает static_cast<ValueType>(0)
```

<a id="sym-1601749"></a>

## __anon49733c1c0111::AssignTokenFromContainer

Source/Runtime/WebBrowser/Private/CEF/CEFJSStructDeserializerBackend.cpp, строка 35 · function

```
void __anon49733c1c0111::AssignTokenFromContainer(ContainerType Container,KeyType Key,EStructDeserializerBackendTokens & OutToken,FString & PropertyName,TSharedPtr<ICefContainerWalker> & Retval)
```

AST · строки 35–72

```
37 Выбор ветви — switch (Container->GetType(Key))
39   Ветка VTYPE_NULL
40   Ветка VTYPE_BOOL
41   Ветка VTYPE_INT
42   Ветка VTYPE_DOUBLE
43   Ветка VTYPE_STRING
44     Записывает в OutToken значение EStructDeserializerBackendTokens::Property
45     Выходит из ближайшего цикла или switch — break;
46   Ветка VTYPE_DICTIONARY
48     Объявляет — CefRefPtr<CefDictionaryValue> Dictionary = Container->GetDictionary(Key);
49     Если (Dictionary->GetType("$type") == VTYPE_STRING )
51       Записывает в OutToken значение EStructDeserializerBackendTokens::Property
53     Иначе
55       Объявляет — TSharedPtr<ICefContainerWalker> NewWalker(new FCefDictionaryValueWalker(Retval, Dictionary));
56       Записывает в Retval значение NewWalker->GetNextToken(OutToken, PropertyName)
58     Выходит из ближайшего цикла или switch — break;
60   Ветка VTYPE_LIST
62     Объявляет — TSharedPtr<ICefContainerWalker> NewWalker(new FCefListValueWalker(Retval, Container->GetList(Key)));
63     Записывает в Retval значение NewWalker->GetNextToken(OutToken, PropertyName)
64     Выходит из ближайшего цикла или switch — break;
66   Ветка VTYPE_BINARY
67   Ветка VTYPE_INVALID
68   Ветка default
69     Записывает в OutToken значение EStructDeserializerBackendTokens::Error
70     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1601750"></a>

## __anon49733c1c0111::GetPropertyValuePtr

Source/Runtime/WebBrowser/Private/CEF/CEFJSStructDeserializerBackend.cpp, строка 84 · function

```
void * __anon49733c1c0111::GetPropertyValuePtr(FProperty * Property,FProperty * Outer,void * Data,int32 ArrayIndex)
```

AST · строки 84–107

```
86 Вызывает check(Property)
88 Если (FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Outer))
90   Если (ArrayProperty->Inner != Property)
92     Возвращает nullptr
95   Объявляет — FScriptArrayHelper ArrayHelper(ArrayProperty, ArrayProperty->template ContainerPtrToValuePtr<void>(Data));
96   Объявляет — int32 Index = ArrayHelper.AddValue();
98   Возвращает ArrayHelper.GetRawPtr(Index)
101 Если (ArrayIndex >= Property->ArrayDim)
103   Возвращает nullptr
106 Возвращает Property->template ContainerPtrToValuePtr<void>(Data, ArrayIndex)
```

<a id="sym-1601751"></a>

## __anon49733c1c0111::SetPropertyValue

Source/Runtime/WebBrowser/Private/CEF/CEFJSStructDeserializerBackend.cpp, строка 120 · function

```
bool __anon49733c1c0111::SetPropertyValue(PropertyType * Property,FProperty * Outer,void * Data,int32 ArrayIndex,const ValueType & Value)
```

AST · строки 120–129

```
122 Если (void* Ptr = GetPropertyValuePtr(Property, Outer, Data, ArrayIndex))
124   Записывает в *(ValueType*)Ptr значение Value
125   Возвращает true
128 Возвращает false
```

<a id="sym-1601752"></a>

## __anon49733c1c0111::ReadNumericProperty

Source/Runtime/WebBrowser/Private/CEF/CEFJSStructDeserializerBackend.cpp, строка 132 · function

```
bool __anon49733c1c0111::ReadNumericProperty(FProperty * Property,FProperty * Outer,void * Data,int32 ArrayIndex,CefRefPtr<ContainerType> Container,KeyType Key)
```

AST · строки 132–143

```
134 Операция — typedef typename PropertyType::TCppType TCppType;
135 Если (PropertyType* TypedProperty = CastField<PropertyType>(Property))
137   Возвращает SetPropertyValue(TypedProperty, Outer, Data, ArrayIndex, GetNumeric<TCppType>(Container, Key))
139 Иначе
141   Возвращает false
```

<a id="sym-1601753"></a>

## __anon49733c1c0111::ReadBoolProperty

Source/Runtime/WebBrowser/Private/CEF/CEFJSStructDeserializerBackend.cpp, строка 146 · function

```
bool __anon49733c1c0111::ReadBoolProperty(FProperty * Property,FProperty * Outer,void * Data,int32 ArrayIndex,CefRefPtr<ContainerType> Container,KeyType Key)
```

AST · строки 146–154

```
148 Если (FBoolProperty* BoolProperty = CastField<FBoolProperty>(Property))
150   Возвращает SetPropertyValue(BoolProperty, Outer, Data, ArrayIndex, GetNumeric<int>(Container, Key)!=0)
152 Возвращает false
```

<a id="sym-1601754"></a>

## __anon49733c1c0111::ReadJSFunctionProperty

Source/Runtime/WebBrowser/Private/CEF/CEFJSStructDeserializerBackend.cpp, строка 157 · function

```
bool __anon49733c1c0111::ReadJSFunctionProperty(TSharedPtr<FCEFJSScripting> Scripting,FProperty * Property,FProperty * Outer,void * Data,int32 ArrayIndex,CefRefPtr<ContainerType> Container,KeyType Key)
```

AST · строки 157–179

```
159 Если (Container->GetType(Key) != VTYPE_DICTIONARY || !Property->IsA<FStructProperty>())
161   Возвращает false
163 Объявляет — CefRefPtr<CefDictionaryValue> Dictionary = Container->GetDictionary(Key);
164 Объявляет — FStructProperty* StructProperty = CastField<FStructProperty>(Property);
166 Если ( !StructProperty || StructProperty->Struct != FWebJSFunction::StaticStruct())
168   Возвращает false
171 Объявляет — FGuid CallbackID;
172 Если (!FGuid::Parse(FString(WCHAR_TO_TCHAR(Dictionary->GetString("$id").ToWString().c_str())), CallbackID))
175   Возвращает false
177 Объявляет — FWebJSFunction CallbackObject(Scripting, CallbackID);
178 Возвращает SetPropertyValue(StructProperty, Outer, Data, ArrayIndex, CallbackObject)
```

<a id="sym-1601755"></a>

## __anon49733c1c0111::ReadStringProperty

Source/Runtime/WebBrowser/Private/CEF/CEFJSStructDeserializerBackend.cpp, строка 182 · function

```
bool __anon49733c1c0111::ReadStringProperty(FProperty * Property,FProperty * Outer,void * Data,int32 ArrayIndex,CefRefPtr<ContainerType> Container,KeyType Key)
```

AST · строки 182–238

```
184 Если (Container->GetType(Key) == VTYPE_STRING)
186   Объявляет — FString StringValue = WCHAR_TO_TCHAR(Container->GetString(Key).ToWString().c_str());
188   Если (FStrProperty* StrProperty = CastField<FStrProperty>(Property))
190     Возвращает SetPropertyValue(StrProperty, Outer, Data, ArrayIndex, StringValue)
193   Если (FNameProperty* NameProperty = CastField<FNameProperty>(Property))
195     Возвращает SetPropertyValue(NameProperty, Outer, Data, ArrayIndex, FName(*StringValue))
198   Если (FTextProperty* TextProperty = CastField<FTextProperty>(Property))
200     Возвращает SetPropertyValue(TextProperty, Outer, Data, ArrayIndex, FText::FromString(StringValue))
203   Если (FByteProperty* ByteProperty = CastField<FByteProperty>(Property))
205     Если (!ByteProperty->Enum)
207       Возвращает false
210     Объявляет — int32 Index = ByteProperty->Enum->GetIndexByNameString(StringValue);
211     Если (Index == INDEX_NONE)
213       Возвращает false
216     Возвращает SetPropertyValue(ByteProperty, Outer, Data, ArrayIndex, (uint8)ByteProperty->Enum->GetValueByIndex(Index))
219   Если (FEnumProperty* EnumProperty = CastField<FEnumProperty>(Property))
221     Объявляет — int32 Index = EnumProperty->GetEnum()->GetIndexByNameString(StringValue);
222     Если (Index == INDEX_NONE)
224       Возвращает false
227     Если (void* ElementPtr = GetPropertyValuePtr(EnumProperty, Outer, Data, ArrayIndex))
229       Вызывает EnumProperty->GetUnderlyingProperty()->SetIntPropertyValue(ElementPtr, EnumProperty->GetEnum()->GetValueByIndex(Index))
230       Возвращает true
233     Возвращает false
237 Возвращает false
```

<a id="sym-1601756"></a>

## __anon49733c1c0111::ReadProperty

Source/Runtime/WebBrowser/Private/CEF/CEFJSStructDeserializerBackend.cpp, строка 241 · function

```
bool __anon49733c1c0111::ReadProperty(TSharedPtr<FCEFJSScripting> Scripting,FProperty * Property,FProperty * Outer,void * Data,int32 ArrayIndex,CefRefPtr<ContainerType> Container,KeyType Key)
```

AST · строки 241–256

```
243 Возвращает ReadBoolProperty(Property, Outer, Data, ArrayIndex, Container, Key) || ReadStringProperty(Property, Outer, Data, ArrayIndex, Container, Key) || ReadNumericProperty<FByteProperty>(Property, Outer, Data, ArrayIndex, Container, Key) || ReadNumericProperty<FInt8Property>(Property, Outer, Data, ArrayIndex, Container, Key) || ReadNumericProperty<FInt16Property>(Property, Outer, Data, ArrayIndex, Container, Key) || ReadNumericProperty<FIntProperty>(Property, Outer, Data, ArrayIndex, Container, Key) || ReadNumericProperty<FInt64Property>(Property, Outer, Data, ArrayIndex, Container, Key) || ReadNumericProperty<FUInt16Property>(Property, Outer, Data, ArrayIndex, Container, Key) || ReadNumericProperty<FUInt32Property>(Property, Outer, Data, ArrayIndex, Container, Key) || ReadNumericProperty<FUInt64Property>(Property, Outer, Data, ArrayIndex, Container, Key) || ReadNumericProperty<FFloatProperty>(Property, Outer, Data, ArrayIndex, Container, Key) || ReadNumericProperty<FDoubleProperty>(Property, Outer, Data, ArrayIndex, Container, Key) || ReadJSFunctionProperty(Scripting, Property, Outer, Data, ArrayIndex, Container, Key)
```

<a id="sym-1601757"></a>

## FCefListValueWalker::GetNextToken

Source/Runtime/WebBrowser/Private/CEF/CEFJSStructDeserializerBackend.cpp, строка 259 · function

```
TSharedPtr<ICefContainerWalker> FCefListValueWalker::GetNextToken(EStructDeserializerBackendTokens & OutToken,FString & PropertyName)
```

AST · строки 259–278

```
261 Объявляет — TSharedPtr<ICefContainerWalker> Retval = SharedThis(this);
262 Операция — Index++
263 Если (Index == -1)
265   Записывает в OutToken значение EStructDeserializerBackendTokens::ArrayStart
267 Иначе
267   Если ( Index < List->GetSize() )
269     Вызывает AssignTokenFromContainer(List, Index, OutToken, PropertyName, Retval)
270     Записывает в PropertyName значение FString()
272   Иначе
274     Записывает в OutToken значение EStructDeserializerBackendTokens::ArrayEnd
275     Записывает в Retval значение Parent
277 Возвращает Retval
```

<a id="sym-1601758"></a>

## FCefListValueWalker::ReadProperty

Source/Runtime/WebBrowser/Private/CEF/CEFJSStructDeserializerBackend.cpp, строка 280 · function

```
bool FCefListValueWalker::ReadProperty(TSharedPtr<FCEFJSScripting> Scripting,FProperty * Property,FProperty * Outer,void * Data,int32 ArrayIndex)
```

AST · строки 280–283

```
282 Возвращает ::ReadProperty(Scripting, Property, Outer, Data, ArrayIndex, List, Index)
```

<a id="sym-1601759"></a>

## FCefDictionaryValueWalker::GetNextToken

Source/Runtime/WebBrowser/Private/CEF/CEFJSStructDeserializerBackend.cpp, строка 285 · function

```
TSharedPtr<ICefContainerWalker> FCefDictionaryValueWalker::GetNextToken(EStructDeserializerBackendTokens & OutToken,FString & PropertyName)
```

AST · строки 285–304

```
287 Объявляет — TSharedPtr<ICefContainerWalker> Retval = SharedThis(this);
288 Операция — Index++
289 Если (Index == -1)
291   Записывает в OutToken значение EStructDeserializerBackendTokens::StructureStart
293 Иначе
293   Если ( Index < Keys.size() )
295     Вызывает AssignTokenFromContainer(Dictionary, Keys[Index], OutToken, PropertyName, Retval)
296     Записывает в PropertyName значение WCHAR_TO_TCHAR(Keys[Index].ToWString().c_str())
298   Иначе
300     Записывает в OutToken значение EStructDeserializerBackendTokens::StructureEnd
301     Записывает в Retval значение Parent
303 Возвращает Retval
```

<a id="sym-1601760"></a>

## FCefDictionaryValueWalker::ReadProperty

Source/Runtime/WebBrowser/Private/CEF/CEFJSStructDeserializerBackend.cpp, строка 306 · function

```
bool FCefDictionaryValueWalker::ReadProperty(TSharedPtr<FCEFJSScripting> Scripting,FProperty * Property,FProperty * Outer,void * Data,int32 ArrayIndex)
```

AST · строки 306–309

```
308 Возвращает ::ReadProperty(Scripting, Property, Outer, Data, ArrayIndex, Dictionary, Keys[Index])
```

<a id="sym-1601761"></a>

## FCEFJSStructDeserializerBackend::GetCurrentPropertyName

Source/Runtime/WebBrowser/Private/CEF/CEFJSStructDeserializerBackend.cpp, строка 317 · function

```
const FString & FCEFJSStructDeserializerBackend::GetCurrentPropertyName() const
```

Границы Ctags · строки 317–320

```
319 Возвращает CurrentPropertyName
```

<a id="sym-1601762"></a>

## FCEFJSStructDeserializerBackend::GetDebugString

Source/Runtime/WebBrowser/Private/CEF/CEFJSStructDeserializerBackend.cpp, строка 323 · function

```
FString FCEFJSStructDeserializerBackend::GetDebugString() const
```

AST · строки 323–326

```
325 Возвращает CurrentPropertyName
```

<a id="sym-1601763"></a>

## FCEFJSStructDeserializerBackend::GetLastErrorMessage

Source/Runtime/WebBrowser/Private/CEF/CEFJSStructDeserializerBackend.cpp, строка 329 · function

```
const FString & FCEFJSStructDeserializerBackend::GetLastErrorMessage() const
```

Границы Ctags · строки 329–332

```
331 Возвращает CurrentPropertyName
```

<a id="sym-1601764"></a>

## FCEFJSStructDeserializerBackend::GetNextToken

Source/Runtime/WebBrowser/Private/CEF/CEFJSStructDeserializerBackend.cpp, строка 335 · function

```
bool FCEFJSStructDeserializerBackend::GetNextToken(EStructDeserializerBackendTokens & OutToken)
```

AST · строки 335–346

```
337 Если (Walker.IsValid())
339   Записывает в Walker значение Walker->GetNextToken(OutToken, CurrentPropertyName)
340   Возвращает true
342 Иначе
344   Возвращает false
```

<a id="sym-1601765"></a>

## FCEFJSStructDeserializerBackend::ReadProperty

Source/Runtime/WebBrowser/Private/CEF/CEFJSStructDeserializerBackend.cpp, строка 349 · function

```
bool FCEFJSStructDeserializerBackend::ReadProperty(FProperty * Property,FProperty * Outer,void * Data,int32 ArrayIndex)
```

Возвращает результат Walker->ReadProperty с аргументами Scripting, Property, Outer, Data, ArrayIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 349–352

```
351 Возвращает Walker->ReadProperty(Scripting, Property, Outer, Data, ArrayIndex)
```

<a id="sym-1601766"></a>

## FCEFJSStructDeserializerBackend::SkipArray

Source/Runtime/WebBrowser/Private/CEF/CEFJSStructDeserializerBackend.cpp, строка 355 · function

```
void FCEFJSStructDeserializerBackend::SkipArray()
```

AST · строки 355–373

```
357 Объявляет — EStructDeserializerBackendTokens Token;
358 Объявляет — int32 depth = 1;
359 Цикл с условием — while (GetNextToken(Token) && depth > 0)
361   Выбор ветви — switch (Token)
363     Ветка EStructDeserializerBackendTokens::ArrayEnd
364       Операция — depth --
365       Выходит из ближайшего цикла или switch — break;
366     Ветка EStructDeserializerBackendTokens::ArrayStart
367       Операция — depth ++
368       Выходит из ближайшего цикла или switch — break;
369     Ветка default
370       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1601767"></a>

## FCEFJSStructDeserializerBackend::SkipStructure

Source/Runtime/WebBrowser/Private/CEF/CEFJSStructDeserializerBackend.cpp, строка 375 · function

```
void FCEFJSStructDeserializerBackend::SkipStructure()
```

AST · строки 375–393

```
377 Объявляет — EStructDeserializerBackendTokens Token;
378 Объявляет — int32 depth = 1;
379 Цикл с условием — while (GetNextToken(Token) && depth > 0)
381   Выбор ветви — switch (Token)
383     Ветка EStructDeserializerBackendTokens::StructureEnd
384       Операция — depth --
385       Выходит из ближайшего цикла или switch — break;
386     Ветка EStructDeserializerBackendTokens::StructureStart
387       Операция — depth ++
388       Выходит из ближайшего цикла или switch — break;
389     Ветка default
390       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1601768"></a>

## ICefContainerWalker::ICefContainerWalker

Source/Runtime/WebBrowser/Private/CEF/CEFJSStructDeserializerBackend.h, строка 49 · function

```
ICefContainerWalker::ICefContainerWalker(TSharedPtr<ICefContainerWalker> InParent)
```

AST · строки 49–51

```
50 Инициализирует — : Parent(InParent)
51 Пустое тело функции.
```

<a id="sym-1601769"></a>

## ICefContainerWalker::~ICefContainerWalker

Source/Runtime/WebBrowser/Private/CEF/CEFJSStructDeserializerBackend.h, строка 52 · prototype

```
ICefContainerWalker::~ICefContainerWalker()
```

Явное объявление · строки 52–52

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1601770"></a>

## ICefContainerWalker::GetNextToken

Source/Runtime/WebBrowser/Private/CEF/CEFJSStructDeserializerBackend.h, строка 54 · prototype

```
TSharedPtr<ICefContainerWalker> ICefContainerWalker::GetNextToken(EStructDeserializerBackendTokens & OutToken,FString & PropertyName)
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1601771"></a>

## ICefContainerWalker::ReadProperty

Source/Runtime/WebBrowser/Private/CEF/CEFJSStructDeserializerBackend.h, строка 55 · prototype

```
bool ICefContainerWalker::ReadProperty(TSharedPtr<FCEFJSScripting> Scripting,FProperty * Property,FProperty * Outer,void * Data,int32 ArrayIndex)
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1601772"></a>

## FCefListValueWalker::FCefListValueWalker

Source/Runtime/WebBrowser/Private/CEF/CEFJSStructDeserializerBackend.h, строка 64 · function

```
FCefListValueWalker::FCefListValueWalker(TSharedPtr<ICefContainerWalker> InParent,CefRefPtr<CefListValue> InList)
```

AST · строки 64–68

```
65 Инициализирует — : ICefContainerWalker(InParent) , List(InList) , Index(-2)
68 Пустое тело функции.
```

<a id="sym-1601773"></a>

## FCefListValueWalker::GetNextToken

Source/Runtime/WebBrowser/Private/CEF/CEFJSStructDeserializerBackend.h, строка 70 · prototype

```
TSharedPtr<ICefContainerWalker> FCefListValueWalker::GetNextToken(EStructDeserializerBackendTokens & OutToken,FString & PropertyName)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601757)

<a id="sym-1601774"></a>

## FCefListValueWalker::ReadProperty

Source/Runtime/WebBrowser/Private/CEF/CEFJSStructDeserializerBackend.h, строка 71 · prototype

```
bool FCefListValueWalker::ReadProperty(TSharedPtr<FCEFJSScripting> Scripting,FProperty * Property,FProperty * Outer,void * Data,int32 ArrayIndex)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601758)

<a id="sym-1601775"></a>

## FCefDictionaryValueWalker::FCefDictionaryValueWalker

Source/Runtime/WebBrowser/Private/CEF/CEFJSStructDeserializerBackend.h, строка 81 · function

```
FCefDictionaryValueWalker::FCefDictionaryValueWalker(TSharedPtr<ICefContainerWalker> InParent,CefRefPtr<CefDictionaryValue> InDictionary)
```

AST · строки 81–87

```
82 Инициализирует — : ICefContainerWalker(InParent) , Dictionary(InDictionary) , Index(-2)
86 Вызывает Dictionary->GetKeys(Keys)
```

<a id="sym-1601776"></a>

## FCefDictionaryValueWalker::GetNextToken

Source/Runtime/WebBrowser/Private/CEF/CEFJSStructDeserializerBackend.h, строка 89 · prototype

```
TSharedPtr<ICefContainerWalker> FCefDictionaryValueWalker::GetNextToken(EStructDeserializerBackendTokens & OutToken,FString & PropertyName)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601759)

<a id="sym-1601777"></a>

## FCefDictionaryValueWalker::ReadProperty

Source/Runtime/WebBrowser/Private/CEF/CEFJSStructDeserializerBackend.h, строка 90 · prototype

```
bool FCefDictionaryValueWalker::ReadProperty(TSharedPtr<FCEFJSScripting> Scripting,FProperty * Property,FProperty * Outer,void * Data,int32 ArrayIndex)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601760)

<a id="sym-1601778"></a>

## FCEFJSStructDeserializerBackend::FCEFJSStructDeserializerBackend

Source/Runtime/WebBrowser/Private/CEF/CEFJSStructDeserializerBackend.h, строка 111 · function

```
FCEFJSStructDeserializerBackend::FCEFJSStructDeserializerBackend(TSharedPtr<FCEFJSScripting> InScripting,CefRefPtr<CefDictionaryValue> InDictionary)
```

AST · строки 111–115

```
112 Инициализирует — : Scripting(InScripting) , Walker(new FCefDictionaryValueWalker(nullptr, InDictionary)) , CurrentPropertyName()
115 Пустое тело функции.
```

<a id="sym-1601779"></a>

## FCEFJSStructDeserializerBackend::GetCurrentPropertyName

Source/Runtime/WebBrowser/Private/CEF/CEFJSStructDeserializerBackend.h, строка 121 · prototype

```
const FString & FCEFJSStructDeserializerBackend::GetCurrentPropertyName() const
```

[Разбор связанной реализации](symbols-1602.md#sym-1601761)

<a id="sym-1601780"></a>

## FCEFJSStructDeserializerBackend::GetDebugString

Source/Runtime/WebBrowser/Private/CEF/CEFJSStructDeserializerBackend.h, строка 122 · prototype

```
FString FCEFJSStructDeserializerBackend::GetDebugString() const
```

[Разбор связанной реализации](symbols-1602.md#sym-1601762)

<a id="sym-1601781"></a>

## FCEFJSStructDeserializerBackend::GetLastErrorMessage

Source/Runtime/WebBrowser/Private/CEF/CEFJSStructDeserializerBackend.h, строка 123 · prototype

```
const FString & FCEFJSStructDeserializerBackend::GetLastErrorMessage() const
```

[Разбор связанной реализации](symbols-1602.md#sym-1601763)

<a id="sym-1601782"></a>

## FCEFJSStructDeserializerBackend::GetNextToken

Source/Runtime/WebBrowser/Private/CEF/CEFJSStructDeserializerBackend.h, строка 124 · prototype

```
bool FCEFJSStructDeserializerBackend::GetNextToken(EStructDeserializerBackendTokens & OutToken)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601764)

<a id="sym-1601783"></a>

## FCEFJSStructDeserializerBackend::ReadProperty

Source/Runtime/WebBrowser/Private/CEF/CEFJSStructDeserializerBackend.h, строка 125 · prototype

```
bool FCEFJSStructDeserializerBackend::ReadProperty(FProperty * Property,FProperty * Outer,void * Data,int32 ArrayIndex)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601765)

<a id="sym-1601784"></a>

## FCEFJSStructDeserializerBackend::SkipArray

Source/Runtime/WebBrowser/Private/CEF/CEFJSStructDeserializerBackend.h, строка 126 · prototype

```
void FCEFJSStructDeserializerBackend::SkipArray()
```

[Разбор связанной реализации](symbols-1602.md#sym-1601766)

<a id="sym-1601785"></a>

## FCEFJSStructDeserializerBackend::SkipStructure

Source/Runtime/WebBrowser/Private/CEF/CEFJSStructDeserializerBackend.h, строка 127 · prototype

```
void FCEFJSStructDeserializerBackend::SkipStructure()
```

[Разбор связанной реализации](symbols-1602.md#sym-1601767)

<a id="sym-1601786"></a>

## GetBindingName

Source/Runtime/WebBrowser/Private/CEF/CEFJSStructSerializerBackend.cpp, строка 11 · function

```
FString GetBindingName(const TSharedPtr<FCEFJSScripting> & Scripting,const FProperty * ValueProperty)
```

Возвращает результат Scripting->GetBindingName с аргументами ValueProperty. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11–14

```
13 Возвращает Scripting->GetBindingName(ValueProperty)
```

<a id="sym-1601787"></a>

## FCEFJSStructSerializerBackend::AddNull

Source/Runtime/WebBrowser/Private/CEF/CEFJSStructSerializerBackend.cpp, строка 19 · function

```
void FCEFJSStructSerializerBackend::AddNull(const FStructSerializerState & State)
```

AST · строки 19–30

```
21 Объявляет — StackItem& Current = Stack.Top();
22 Выбор ветви — switch (Current.Kind)
23   Ветка StackItem::STYPE_DICTIONARY
24     Вызывает Current.DictionaryValue->SetNull(TCHAR_TO_WCHAR(*GetBindingName(Scripting, State.ValueProperty)))
25     Выходит из ближайшего цикла или switch — break;
26   Ветка StackItem::STYPE_LIST
27     Вызывает Current.ListValue->SetNull(Current.ListValue->GetSize())
28     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1601788"></a>

## FCEFJSStructSerializerBackend::Add

Source/Runtime/WebBrowser/Private/CEF/CEFJSStructSerializerBackend.cpp, строка 33 · function

```
void FCEFJSStructSerializerBackend::Add(const FStructSerializerState & State,bool Value)
```

AST · строки 33–44

```
35 Объявляет — StackItem& Current = Stack.Top();
36 Выбор ветви — switch (Current.Kind)
37   Ветка StackItem::STYPE_DICTIONARY
38     Вызывает Current.DictionaryValue->SetBool(TCHAR_TO_WCHAR(*GetBindingName(Scripting, State.ValueProperty)), Value)
39     Выходит из ближайшего цикла или switch — break;
40   Ветка StackItem::STYPE_LIST
41     Вызывает Current.ListValue->SetBool(Current.ListValue->GetSize(), Value)
42     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1601789"></a>

## FCEFJSStructSerializerBackend::Add

Source/Runtime/WebBrowser/Private/CEF/CEFJSStructSerializerBackend.cpp, строка 47 · function

```
void FCEFJSStructSerializerBackend::Add(const FStructSerializerState & State,int32 Value)
```

AST · строки 47–58

```
49 Объявляет — StackItem& Current = Stack.Top();
50 Выбор ветви — switch (Current.Kind)
51   Ветка StackItem::STYPE_DICTIONARY
52     Вызывает Current.DictionaryValue->SetInt(TCHAR_TO_WCHAR(*GetBindingName(Scripting, State.ValueProperty)), Value)
53     Выходит из ближайшего цикла или switch — break;
54   Ветка StackItem::STYPE_LIST
55     Вызывает Current.ListValue->SetInt(Current.ListValue->GetSize(), Value)
56     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1601790"></a>

## FCEFJSStructSerializerBackend::Add

Source/Runtime/WebBrowser/Private/CEF/CEFJSStructSerializerBackend.cpp, строка 61 · function

```
void FCEFJSStructSerializerBackend::Add(const FStructSerializerState & State,double Value)
```

AST · строки 61–72

```
63 Объявляет — StackItem& Current = Stack.Top();
64 Выбор ветви — switch (Current.Kind)
65   Ветка StackItem::STYPE_DICTIONARY
66     Вызывает Current.DictionaryValue->SetDouble(TCHAR_TO_WCHAR(*GetBindingName(Scripting, State.ValueProperty)), Value)
67     Выходит из ближайшего цикла или switch — break;
68   Ветка StackItem::STYPE_LIST
69     Вызывает Current.ListValue->SetDouble(Current.ListValue->GetSize(), Value)
70     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1601791"></a>

## FCEFJSStructSerializerBackend::Add

Source/Runtime/WebBrowser/Private/CEF/CEFJSStructSerializerBackend.cpp, строка 75 · function

```
void FCEFJSStructSerializerBackend::Add(const FStructSerializerState & State,FString Value)
```

AST · строки 75–86

```
77 Объявляет — StackItem& Current = Stack.Top();
78 Выбор ветви — switch (Current.Kind)
79   Ветка StackItem::STYPE_DICTIONARY
80     Вызывает Current.DictionaryValue->SetString(TCHAR_TO_WCHAR(*GetBindingName(Scripting, State.ValueProperty)), TCHAR_TO_WCHAR(*Value))
81     Выходит из ближайшего цикла или switch — break;
82   Ветка StackItem::STYPE_LIST
83     Вызывает Current.ListValue->SetString(Current.ListValue->GetSize(), TCHAR_TO_WCHAR(*Value))
84     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1601792"></a>

## FCEFJSStructSerializerBackend::Add

Source/Runtime/WebBrowser/Private/CEF/CEFJSStructSerializerBackend.cpp, строка 89 · function

```
void FCEFJSStructSerializerBackend::Add(const FStructSerializerState & State,UObject * Value)
```

AST · строки 89–100

```
91 Объявляет — StackItem& Current = Stack.Top();
92 Выбор ветви — switch (Current.Kind)
93   Ветка StackItem::STYPE_DICTIONARY
94     Вызывает Current.DictionaryValue->SetDictionary(TCHAR_TO_WCHAR(*GetBindingName(Scripting, State.ValueProperty)), Scripting->ConvertObject(Value))
95     Выходит из ближайшего цикла или switch — break;
96   Ветка StackItem::STYPE_LIST
97     Вызывает Current.ListValue->SetDictionary(Current.ListValue->GetSize(), Scripting->ConvertObject(Value))
98     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1601793"></a>

## FCEFJSStructSerializerBackend::BeginArray

Source/Runtime/WebBrowser/Private/CEF/CEFJSStructSerializerBackend.cpp, строка 106 · function

```
void FCEFJSStructSerializerBackend::BeginArray(const FStructSerializerState & State)
```

AST · строки 106–110

```
108 Объявляет — CefRefPtr<CefListValue> ListValue = CefListValue::Create();
109 Вызывает Stack.Push(StackItem(GetBindingName(Scripting, State.ValueProperty), ListValue))
```

<a id="sym-1601794"></a>

## FCEFJSStructSerializerBackend::BeginStructure

Source/Runtime/WebBrowser/Private/CEF/CEFJSStructSerializerBackend.cpp, строка 113 · function

```
void FCEFJSStructSerializerBackend::BeginStructure(const FStructSerializerState & State)
```

AST · строки 113–133

```
115 Если (State.KeyProperty != nullptr)
117   Объявляет — FString KeyString;
118   Вызывает State.KeyProperty->ExportTextItem_Direct(KeyString, State.KeyData, nullptr, nullptr, PPF_None)
120   Объявляет — CefRefPtr<CefDictionaryValue> DictionaryValue = CefDictionaryValue::Create();
121   Вызывает Stack.Push(StackItem(KeyString, DictionaryValue))
123 Иначе
123   Если (State.ValueProperty != nullptr)
125     Объявляет — CefRefPtr<CefDictionaryValue> DictionaryValue = CefDictionaryValue::Create();
126     Вызывает Stack.Push(StackItem(GetBindingName(Scripting, State.ValueProperty), DictionaryValue))
128   Иначе
130     Записывает в Result значение CefDictionaryValue::Create()
131     Вызывает Stack.Push(StackItem(FString(), Result))
```

<a id="sym-1601795"></a>

## FCEFJSStructSerializerBackend::EndArray

Source/Runtime/WebBrowser/Private/CEF/CEFJSStructSerializerBackend.cpp, строка 136 · function

```
void FCEFJSStructSerializerBackend::EndArray(const FStructSerializerState &)
```

AST · строки 136–151

```
138 Объявляет — StackItem Previous = Stack.Pop();
139 Вызывает check(Previous.Kind == StackItem::STYPE_LIST)
140 Вызывает check(Stack.Num() > 0)
141 Объявляет — StackItem& Current = Stack.Top();
143 Выбор ветви — switch (Current.Kind)
144   Ветка StackItem::STYPE_DICTIONARY
145     Вызывает Current.DictionaryValue->SetList(TCHAR_TO_WCHAR(*Previous.Name), Previous.ListValue)
146     Выходит из ближайшего цикла или switch — break;
147   Ветка StackItem::STYPE_LIST
148     Вызывает Current.ListValue->SetList(Current.ListValue->GetSize(), Previous.ListValue)
149     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1601796"></a>

## FCEFJSStructSerializerBackend::EndStructure

Source/Runtime/WebBrowser/Private/CEF/CEFJSStructSerializerBackend.cpp, строка 154 · function

```
void FCEFJSStructSerializerBackend::EndStructure(const FStructSerializerState &)
```

AST · строки 154–176

```
156 Объявляет — StackItem Previous = Stack.Pop();
157 Вызывает check(Previous.Kind == StackItem::STYPE_DICTIONARY)
159 Если (Stack.Num() > 0)
161   Объявляет — StackItem& Current = Stack.Top();
163   Выбор ветви — switch (Current.Kind)
164     Ветка StackItem::STYPE_DICTIONARY
165       Вызывает Current.DictionaryValue->SetDictionary(TCHAR_TO_WCHAR(*Previous.Name), Previous.DictionaryValue)
166       Выходит из ближайшего цикла или switch — break;
167     Ветка StackItem::STYPE_LIST
168       Вызывает Current.ListValue->SetDictionary(Current.ListValue->GetSize(), Previous.DictionaryValue)
169       Выходит из ближайшего цикла или switch — break;
172 Иначе
174   Вызывает check(Result == Previous.DictionaryValue)
```

<a id="sym-1601797"></a>

## FCEFJSStructSerializerBackend::WriteComment

Source/Runtime/WebBrowser/Private/CEF/CEFJSStructSerializerBackend.cpp, строка 179 · function

```
void FCEFJSStructSerializerBackend::WriteComment(const FString & Comment)
```

AST · строки 179–182

```
180 Пустое тело функции.
```

<a id="sym-1601798"></a>

## FCEFJSStructSerializerBackend::WriteProperty

Source/Runtime/WebBrowser/Private/CEF/CEFJSStructSerializerBackend.cpp, строка 185 · function

```
void FCEFJSStructSerializerBackend::WriteProperty(const FStructSerializerState & State,int32 ArrayIndex)
```

AST · строки 185–285

```
188 Если (State.FieldType == FBoolProperty::StaticClass())
190   Вызывает Add(State, CastFieldChecked<FBoolProperty>(State.ValueProperty)->GetPropertyValue_InContainer(State.ValueData, ArrayIndex))
194 Иначе
194   Если (State.FieldType == FEnumProperty::StaticClass())
196     Объявляет — FEnumProperty* EnumProperty = CastFieldChecked<FEnumProperty>(State.ValueProperty);
198     Вызывает Add(State, EnumProperty->GetEnum()->GetNameStringByValue(EnumProperty->GetUnderlyingProperty()->GetSignedIntPropertyValue(EnumProperty->ContainerPtrToValuePtr<void>(State.ValueData, ArrayIndex))))
200   Иначе
200     Если (State.FieldType == FByteProperty::StaticClass())
202       Объявляет — FByteProperty* ByteProperty = CastFieldChecked<FByteProperty>(State.ValueProperty);
204       Если (ByteProperty->IsEnum())
206         Вызывает Add(State, ByteProperty->Enum->GetNameStringByValue(ByteProperty->GetPropertyValue_InContainer(State.ValueData, ArrayIndex)))
208       Иначе
210         Вызывает Add(State, (double)ByteProperty->GetPropertyValue_InContainer(State.ValueData, ArrayIndex))
215     Иначе
215       Если (State.FieldType == FDoubleProperty::StaticClass())
217         Вызывает Add(State, CastFieldChecked<FDoubleProperty>(State.ValueProperty)->GetPropertyValue_InContainer(State.ValueData, ArrayIndex))
219       Иначе
219         Если (State.FieldType == FFloatProperty::StaticClass())
221           Вызывает Add(State, CastFieldChecked<FFloatProperty>(State.ValueProperty)->GetPropertyValue_InContainer(State.ValueData, ArrayIndex))
225         Иначе
225           Если (State.FieldType == FIntProperty::StaticClass())
227             Вызывает Add(State, (int32)CastFieldChecked<FIntProperty>(State.ValueProperty)->GetPropertyValue_InContainer(State.ValueData, ArrayIndex))
229           Иначе
229             Если (State.FieldType == FInt8Property::StaticClass())
231               Вызывает Add(State, (int32)CastFieldChecked<FInt8Property>(State.ValueProperty)->GetPropertyValue_InContainer(State.ValueData, ArrayIndex))
233             Иначе
233               Если (State.FieldType == FInt16Property::StaticClass())
235                 Вызывает Add(State, (int32)CastFieldChecked<FInt16Property>(State.ValueProperty)->GetPropertyValue_InContainer(State.ValueData, ArrayIndex))
237               Иначе
237                 Если (State.FieldType == FInt64Property::StaticClass())
239                   Вызывает Add(State, (double)CastFieldChecked<FInt64Property>(State.ValueProperty)->GetPropertyValue_InContainer(State.ValueData, ArrayIndex))
243                 Иначе
243                   Если (State.FieldType == FUInt16Property::StaticClass())
245                     Вызывает Add(State, (int32)CastFieldChecked<FUInt16Property>(State.ValueProperty)->GetPropertyValue_InContainer(State.ValueData, ArrayIndex))
247                   Иначе
247                     Если (State.FieldType == FUInt32Property::StaticClass())
249                       Вызывает Add(State, (double)CastFieldChecked<FUInt32Property>(State.ValueProperty)->GetPropertyValue_InContainer(State.ValueData, ArrayIndex))
251                     Иначе
251                       Если (State.FieldType == FUInt64Property::StaticClass())
253                         Вызывает Add(State, (double)CastFieldChecked<FUInt64Property>(State.ValueProperty)->GetPropertyValue_InContainer(State.ValueData, ArrayIndex))
257                       Иначе
257                         Если (State.FieldType == FNameProperty::StaticClass())
259                           Вызывает Add(State, CastFieldChecked<FNameProperty>(State.ValueProperty)->GetPropertyValue_InContainer(State.ValueData, ArrayIndex).ToString())
261                         Иначе
261                           Если (State.FieldType == FStrProperty::StaticClass())
263                             Вызывает Add(State, CastFieldChecked<FStrProperty>(State.ValueProperty)->GetPropertyValue_InContainer(State.ValueData, ArrayIndex))
265                           Иначе
265                             Если (State.FieldType == FTextProperty::StaticClass())
267                               Вызывает Add(State, CastFieldChecked<FTextProperty>(State.ValueProperty)->GetPropertyValue_InContainer(State.ValueData, ArrayIndex).ToString())
271                             Иначе
271                               Если (FClassProperty* ClassProperty = CastField<FClassProperty>(State.ValueProperty))
273                                 Вызывает Add(State, ClassProperty->GetPropertyValue_InContainer(State.ValueData, ArrayIndex)->GetPathName())
275                               Иначе
275                                 Если (FObjectProperty* ObjectProperty = CastField<FObjectProperty>(State.ValueProperty))
277                                   Вызывает Add(State, ObjectProperty->GetPropertyValue_InContainer(State.ValueData, ArrayIndex))
281                                 Иначе
283                                   Вызывает GLog->Logf(ELogVerbosity::Warning, TEXT("FCEFJSStructSerializerBackend: Property %s cannot be serialized, because its type (%s) is not supported"), *State.ValueProperty->GetName(), *State.ValueType->GetName())
```

<a id="sym-1601799"></a>

## FCEFJSStructSerializerBackend::FCEFJSStructSerializerBackend

Source/Runtime/WebBrowser/Private/CEF/CEFJSStructSerializerBackend.h, строка 59 · function

```
FCEFJSStructSerializerBackend::FCEFJSStructSerializerBackend(TSharedPtr<FCEFJSScripting> InScripting)
```

AST · строки 59–61

```
60 Инициализирует — : Scripting(InScripting), Stack(), Result()
61 Пустое тело функции.
```

<a id="sym-1601800"></a>

## FCEFJSStructSerializerBackend::GetResult

Source/Runtime/WebBrowser/Private/CEF/CEFJSStructSerializerBackend.h, строка 63 · function

```
CefRefPtr<CefDictionaryValue> FCEFJSStructSerializerBackend::GetResult()
```

AST · строки 63–66

```
65 Возвращает Result
```

<a id="sym-1601801"></a>

## FCEFJSStructSerializerBackend::BeginArray

Source/Runtime/WebBrowser/Private/CEF/CEFJSStructSerializerBackend.h, строка 72 · prototype

```
void FCEFJSStructSerializerBackend::BeginArray(const FStructSerializerState & State)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601793)

<a id="sym-1601802"></a>

## FCEFJSStructSerializerBackend::BeginStructure

Source/Runtime/WebBrowser/Private/CEF/CEFJSStructSerializerBackend.h, строка 73 · prototype

```
void FCEFJSStructSerializerBackend::BeginStructure(const FStructSerializerState & State)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601794)

<a id="sym-1601803"></a>

## FCEFJSStructSerializerBackend::EndArray

Source/Runtime/WebBrowser/Private/CEF/CEFJSStructSerializerBackend.h, строка 74 · prototype

```
void FCEFJSStructSerializerBackend::EndArray(const FStructSerializerState & State)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601795)

<a id="sym-1601804"></a>

## FCEFJSStructSerializerBackend::EndStructure

Source/Runtime/WebBrowser/Private/CEF/CEFJSStructSerializerBackend.h, строка 75 · prototype

```
void FCEFJSStructSerializerBackend::EndStructure(const FStructSerializerState & State)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601796)

<a id="sym-1601805"></a>

## FCEFJSStructSerializerBackend::WriteComment

Source/Runtime/WebBrowser/Private/CEF/CEFJSStructSerializerBackend.h, строка 76 · prototype

```
void FCEFJSStructSerializerBackend::WriteComment(const FString & Comment)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601797)

<a id="sym-1601806"></a>

## FCEFJSStructSerializerBackend::WriteProperty

Source/Runtime/WebBrowser/Private/CEF/CEFJSStructSerializerBackend.h, строка 77 · prototype

```
void FCEFJSStructSerializerBackend::WriteProperty(const FStructSerializerState & State,int32 ArrayIndex=0)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601798)

<a id="sym-1601807"></a>

## FCEFJSStructSerializerBackend::StackItem::StackItem

Source/Runtime/WebBrowser/Private/CEF/CEFJSStructSerializerBackend.h, строка 88 · function

```
FCEFJSStructSerializerBackend::StackItem::StackItem(const FString & InName,CefRefPtr<CefDictionaryValue> InDictionary)
```

AST · строки 88–93

```
89 Инициализирует — : Kind(STYPE_DICTIONARY) , Name(InName) , DictionaryValue(InDictionary) , ListValue()
93 Пустое тело функции.
```

<a id="sym-1601808"></a>

## FCEFJSStructSerializerBackend::StackItem::StackItem

Source/Runtime/WebBrowser/Private/CEF/CEFJSStructSerializerBackend.h, строка 95 · function

```
FCEFJSStructSerializerBackend::StackItem::StackItem(const FString & InName,CefRefPtr<CefListValue> InList)
```

AST · строки 95–100

```
96 Инициализирует — : Kind(STYPE_LIST) , Name(InName) , DictionaryValue() , ListValue(InList)
100 Пустое тело функции.
```

<a id="sym-1601809"></a>

## FCEFJSStructSerializerBackend::AddNull

Source/Runtime/WebBrowser/Private/CEF/CEFJSStructSerializerBackend.h, строка 108 · prototype

```
void FCEFJSStructSerializerBackend::AddNull(const FStructSerializerState & State)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601787)

<a id="sym-1601810"></a>

## FCEFJSStructSerializerBackend::Add

Source/Runtime/WebBrowser/Private/CEF/CEFJSStructSerializerBackend.h, строка 109 · prototype

```
void FCEFJSStructSerializerBackend::Add(const FStructSerializerState & State,bool Value)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601788)

<a id="sym-1601811"></a>

## FCEFJSStructSerializerBackend::Add

Source/Runtime/WebBrowser/Private/CEF/CEFJSStructSerializerBackend.h, строка 110 · prototype

```
void FCEFJSStructSerializerBackend::Add(const FStructSerializerState & State,int32 Value)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601789)

<a id="sym-1601812"></a>

## FCEFJSStructSerializerBackend::Add

Source/Runtime/WebBrowser/Private/CEF/CEFJSStructSerializerBackend.h, строка 111 · prototype

```
void FCEFJSStructSerializerBackend::Add(const FStructSerializerState & State,double Value)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601790)

<a id="sym-1601813"></a>

## FCEFJSStructSerializerBackend::Add

Source/Runtime/WebBrowser/Private/CEF/CEFJSStructSerializerBackend.h, строка 112 · prototype

```
void FCEFJSStructSerializerBackend::Add(const FStructSerializerState & State,FString Value)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601791)

<a id="sym-1601814"></a>

## FCEFJSStructSerializerBackend::Add

Source/Runtime/WebBrowser/Private/CEF/CEFJSStructSerializerBackend.h, строка 113 · prototype

```
void FCEFJSStructSerializerBackend::Add(const FStructSerializerState & State,UObject * Value)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601792)

<a id="sym-1601815"></a>

## FCEFResourceContextHandler::FCEFResourceContextHandler

Source/Runtime/WebBrowser/Private/CEF/CEFResourceContextHandler.cpp, строка 15 · function

```
FCEFResourceContextHandler::FCEFResourceContextHandler(FWebBrowserSingleton * InOwningSingleton)
```

AST · строки 15–17

```
15 Инициализирует — : OwningSingleton(InOwningSingleton)
17 Пустое тело функции.
```

<a id="sym-1601816"></a>

## ResourceTypeToString

Source/Runtime/WebBrowser/Private/CEF/CEFResourceContextHandler.cpp, строка 20 · function

```
FString ResourceTypeToString(const CefRequest::ResourceType & Type)
```

AST · строки 20–104

```
22 Объявляет — const static FString ResourceType_MainFrame("MAIN_FRAME");
23 Объявляет — const static FString ResourceType_SubFrame("SUB_FRAME");
24 Объявляет — const static FString ResourceType_StyleSheet("STYLESHEET");
25 Объявляет — const static FString ResourceType_Script("SCRIPT");
26 Объявляет — const static FString ResourceType_Image("IMAGE");
27 Объявляет — const static FString ResourceType_FontResource("FONT_RESOURCE");
28 Объявляет — const static FString ResourceType_SubResource("SUB_RESOURCE");
29 Объявляет — const static FString ResourceType_Object("OBJECT");
30 Объявляет — const static FString ResourceType_Media("MEDIA");
31 Объявляет — const static FString ResourceType_Worker("WORKER");
32 Объявляет — const static FString ResourceType_SharedWorker("SHARED_WORKER");
33 Объявляет — const static FString ResourceType_Prefetch("PREFETCH");
34 Объявляет — const static FString ResourceType_Favicon("FAVICON");
35 Объявляет — const static FString ResourceType_XHR("XHR");
36 Объявляет — const static FString ResourceType_Ping("PING");
37 Объявляет — const static FString ResourceType_ServiceWorker("SERVICE_WORKER");
38 Объявляет — const static FString ResourceType_CspReport("CSP_REPORT");
39 Объявляет — const static FString ResourceType_PluginResource("PLUGIN_RESOURCE");
40 Объявляет — const static FString ResourceType_Unknown("UNKNOWN");
42 Объявляет — FString TypeStr;
43 Выбор ветви — switch (Type)
45   Ветка CefRequest::ResourceType::RT_MAIN_FRAME
46     Записывает в TypeStr значение ResourceType_MainFrame
47     Выходит из ближайшего цикла или switch — break;
48   Ветка CefRequest::ResourceType::RT_SUB_FRAME
49     Записывает в TypeStr значение ResourceType_SubFrame
50     Выходит из ближайшего цикла или switch — break;
51   Ветка CefRequest::ResourceType::RT_STYLESHEET
52     Записывает в TypeStr значение ResourceType_StyleSheet
53     Выходит из ближайшего цикла или switch — break;
54   Ветка CefRequest::ResourceType::RT_SCRIPT
55     Записывает в TypeStr значение ResourceType_Script
56     Выходит из ближайшего цикла или switch — break;
57   Ветка CefRequest::ResourceType::RT_IMAGE
58     Записывает в TypeStr значение ResourceType_Image
59     Выходит из ближайшего цикла или switch — break;
60   Ветка CefRequest::ResourceType::RT_FONT_RESOURCE
61     Записывает в TypeStr значение ResourceType_FontResource
62     Выходит из ближайшего цикла или switch — break;
63   Ветка CefRequest::ResourceType::RT_SUB_RESOURCE
64     Записывает в TypeStr значение ResourceType_SubResource
65     Выходит из ближайшего цикла или switch — break;
66   Ветка CefRequest::ResourceType::RT_OBJECT
67     Записывает в TypeStr значение ResourceType_Object
68     Выходит из ближайшего цикла или switch — break;
69   Ветка CefRequest::ResourceType::RT_MEDIA
70     Записывает в TypeStr значение ResourceType_Media
71     Выходит из ближайшего цикла или switch — break;
72   Ветка CefRequest::ResourceType::RT_WORKER
73     Записывает в TypeStr значение ResourceType_Worker
74     Выходит из ближайшего цикла или switch — break;
75   Ветка CefRequest::ResourceType::RT_SHARED_WORKER
76     Записывает в TypeStr значение ResourceType_SharedWorker
77     Выходит из ближайшего цикла или switch — break;
78   Ветка CefRequest::ResourceType::RT_PREFETCH
79     Записывает в TypeStr значение ResourceType_Prefetch
80     Выходит из ближайшего цикла или switch — break;
81   Ветка CefRequest::ResourceType::RT_FAVICON
82     Записывает в TypeStr значение ResourceType_Favicon
83     Выходит из ближайшего цикла или switch — break;
84   Ветка CefRequest::ResourceType::RT_XHR
85     Записывает в TypeStr значение ResourceType_XHR
86     Выходит из ближайшего цикла или switch — break;
87   Ветка CefRequest::ResourceType::RT_PING
88     Записывает в TypeStr значение ResourceType_Ping
89     Выходит из ближайшего цикла или switch — break;
90   Ветка CefRequest::ResourceType::RT_SERVICE_WORKER
91     Записывает в TypeStr значение ResourceType_ServiceWorker
92     Выходит из ближайшего цикла или switch — break;
93   Ветка CefRequest::ResourceType::RT_CSP_REPORT
94     Записывает в TypeStr значение ResourceType_CspReport
95     Выходит из ближайшего цикла или switch — break;
96   Ветка CefRequest::ResourceType::RT_PLUGIN_RESOURCE
97     Записывает в TypeStr значение ResourceType_PluginResource
98     Выходит из ближайшего цикла или switch — break;
99   Ветка default
100     Записывает в TypeStr значение ResourceType_Unknown
101     Выходит из ближайшего цикла или switch — break;
103 Возвращает TypeStr
```

<a id="sym-1601817"></a>

## FCEFResourceContextHandler::OnBeforeResourceLoad

Source/Runtime/WebBrowser/Private/CEF/CEFResourceContextHandler.cpp, строка 106 · function

```
CefResourceRequestHandler::ReturnValue FCEFResourceContextHandler::OnBeforeResourceLoad(CefRefPtr<CefBrowser> Browser,CefRefPtr<CefFrame> Frame,CefRefPtr<CefRequest> Request,CefRefPtr<CefCallback> Callback)
```

AST · строки 106–163

```
108 Ветка препроцессора — #ifdef DEBUG_ONBEFORELOAD
109   Объявляет — auto url = Request->GetURL();
110   Объявляет — auto type = Request->GetResourceType();
111   Объявляет — auto method = Request->GetMethod();
112   Если (type == CefRequest::ResourceType::RT_MAIN_FRAME || type == CefRequest::ResourceType::RT_XHR || type == CefRequest::ResourceType::RT_SUB_RESOURCE)
114     Вызывает GLog->Logf(ELogVerbosity::Display, TEXT("FCEFResourceContextHandler::OnBeforeResourceLoad :%s type:%s method:%s"), url.c_str(), *ResourceTypeToString(type), method.c_str())
118 Если (Request->IsReadOnly())
121   Возвращает RV_CONTINUE
125 Вызывает CefPostTask(TID_UI, new FCEFBrowserClosureTask(this, [=, this]() { const FString LanguageHeaderText("Accept-Language"); const FString LocaleCode = FWebBrowserSingleton::GetCurrentLocaleCode(); CefRequest::HeaderMap HeaderMap; Request->GetHeaderMap(HeaderMap); auto LanguageHeader = HeaderMap.find(TCHAR_TO_WCHAR(*LanguageHeaderText)); if (LanguageHeader != HeaderMap.end()) { (*LanguageHeader).second = TCHAR_TO_WCHAR(*LocaleCode); } else { HeaderMap.insert(std::pair<CefString, CefString>(TCHAR_TO_WCHAR(*LanguageHeaderText), TCHAR_TO_WCHAR(*LocaleCode))); } bool bAllowCredentials = false; if (OwningSingleton != nullptr) { bAllowCredentials = OwningSingleton->URLRequestAllowsCredentials(WCHAR_TO_TCHAR(Request->GetURL().ToWString().c_str())); } FContextRequestHeaders AdditionalHeaders; BeforeResourceLoadDelegate.ExecuteIfBound(WCHAR_TO_TCHAR(Request->GetURL().ToWString().c_str()), ResourceTypeToString(Request->GetResourceType()), AdditionalHeaders, bAllowCredentials); for (auto Iter = AdditionalHeaders.CreateConstIterator(); Iter; ++Iter) { const FString Header = Iter.Key(); const FString Value = Iter.Value(); HeaderMap.insert(std::pair<CefString, CefString>(TCHAR_TO_WCHAR(*Header), TCHAR_TO_WCHAR(*Value))); } Request->SetHeaderMap(HeaderMap); Callback->Continue(); }))
162 Возвращает RV_CONTINUE_ASYNC
```

<a id="sym-1601818"></a>

## FCEFResourceContextHandler::OnBeforeResourceLoad::__anon1750b49a0102

Source/Runtime/WebBrowser/Private/CEF/CEFResourceContextHandler.cpp, строка 126 · function

```
FCEFResourceContextHandler::OnBeforeResourceLoad::__anon1750b49a0102()
```

Лямбда AST · строки 126–159

```
125 Захват лямбды — [=, this]
127 Объявляет — const FString LanguageHeaderText("Accept-Language");
128 Объявляет — const FString LocaleCode = FWebBrowserSingleton::GetCurrentLocaleCode();
129 Объявляет — CefRequest::HeaderMap HeaderMap;
130 Вызывает Request->GetHeaderMap(HeaderMap)
131 Объявляет — auto LanguageHeader = HeaderMap.find(TCHAR_TO_WCHAR(*LanguageHeaderText));
132 Если (LanguageHeader != HeaderMap.end())
134   Записывает в (*LanguageHeader).second значение TCHAR_TO_WCHAR(*LocaleCode)
136 Иначе
138   Вызывает HeaderMap.insert(std::pair<CefString, CefString>(TCHAR_TO_WCHAR(*LanguageHeaderText), TCHAR_TO_WCHAR(*LocaleCode)))
141 Объявляет — bool bAllowCredentials = false;
142 Если (OwningSingleton != nullptr)
144   Записывает в bAllowCredentials значение OwningSingleton->URLRequestAllowsCredentials(WCHAR_TO_TCHAR(Request->GetURL().ToWString().c_str()))
146 Объявляет — FContextRequestHeaders AdditionalHeaders;
147 Вызывает BeforeResourceLoadDelegate.ExecuteIfBound(WCHAR_TO_TCHAR(Request->GetURL().ToWString().c_str()), ResourceTypeToString(Request->GetResourceType()), AdditionalHeaders, bAllowCredentials)
149 Цикл — for (auto Iter = AdditionalHeaders.CreateConstIterator(); Iter; ++Iter)
151   Объявляет — const FString Header = Iter.Key();
152   Объявляет — const FString Value = Iter.Value();
153   Вызывает HeaderMap.insert(std::pair<CefString, CefString>(TCHAR_TO_WCHAR(*Header), TCHAR_TO_WCHAR(*Value)))
156 Вызывает Request->SetHeaderMap(HeaderMap)
158 Вызывает Callback->Continue()
```

<a id="sym-1601819"></a>

## FCEFResourceContextHandler::GetResourceRequestHandler

Source/Runtime/WebBrowser/Private/CEF/CEFResourceContextHandler.cpp, строка 167 · function

```
CefRefPtr<CefResourceRequestHandler> FCEFResourceContextHandler::GetResourceRequestHandler(CefRefPtr<CefBrowser> browser,CefRefPtr<CefFrame> frame,CefRefPtr<CefRequest> request,bool is_navigation,bool is_download,const CefString & request_initiator,bool & disable_default_handling)
```

AST · строки 167–179

```
170 Ветка препроцессора — #ifdef DEBUG_ONBEFORELOAD
171   Объявляет — auto url = request->GetURL();
172   Объявляет — auto type = request->GetResourceType();
173   Если (type == CefRequest::ResourceType::RT_MAIN_FRAME || type == CefRequest::ResourceType::RT_XHR || type == CefRequest::ResourceType::RT_SUB_RESOURCE)
175     Вызывает GLog->Logf(ELogVerbosity::Display, TEXT("FCEFResourceContextHandler::GetResourceRequestHandler :%s type:%s"), url.c_str(), *ResourceTypeToString(type))
178 Возвращает this
```

<a id="sym-1601820"></a>

## ResourceTypeToString

Source/Runtime/WebBrowser/Private/CEF/CEFResourceContextHandler.h, строка 14 · prototype

```
FString ResourceTypeToString(const CefRequest::ResourceType & Type)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601816)

<a id="sym-1601821"></a>

## FCEFResourceContextHandler::FCEFResourceContextHandler

Source/Runtime/WebBrowser/Private/CEF/CEFResourceContextHandler.h, строка 28 · prototype

```
FCEFResourceContextHandler::FCEFResourceContextHandler(FWebBrowserSingleton * InOwningSingleton)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601815)

Комментарий исходника

```
Default constructor.
```

<a id="sym-1601822"></a>

## FCEFResourceContextHandler::OnBeforeResourceLoad

Source/Runtime/WebBrowser/Private/CEF/CEFResourceContextHandler.h, строка 33 · prototype

```
CefResourceRequestHandler::ReturnValue FCEFResourceContextHandler::OnBeforeResourceLoad(CefRefPtr<CefBrowser> Browser,CefRefPtr<CefFrame> Frame,CefRefPtr<CefRequest> Request,CefRefPtr<CefCallback> Callback)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601817)

Комментарий исходника

```
CefResourceRequestHandler Interface
```

<a id="sym-1601823"></a>

## FCEFResourceContextHandler::GetResourceRequestHandler

Source/Runtime/WebBrowser/Private/CEF/CEFResourceContextHandler.h, строка 36 · prototype

```
CefRefPtr<CefResourceRequestHandler> FCEFResourceContextHandler::GetResourceRequestHandler(CefRefPtr<CefBrowser> browser,CefRefPtr<CefFrame> frame,CefRefPtr<CefRequest> request,bool is_navigation,bool is_download,const CefString & request_initiator,bool & disable_default_handling)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601819)

Комментарий исходника

```
CefRequestContextHandler Interface
```

<a id="sym-1601824"></a>

## FCEFResourceContextHandler::OnBeforeLoad

Source/Runtime/WebBrowser/Private/CEF/CEFResourceContextHandler.h, строка 40 · function

```
FOnBeforeContextResourceLoadDelegate & FCEFResourceContextHandler::OnBeforeLoad()
```

Границы Ctags · строки 40–43

```
42 Возвращает BeforeResourceLoadDelegate
```

<a id="sym-1601825"></a>

## FCEFResourceContextHandler::IMPLEMENT_REFCOUNTING

Source/Runtime/WebBrowser/Private/CEF/CEFResourceContextHandler.h, строка 53 · prototype

```
FCEFResourceContextHandler::IMPLEMENT_REFCOUNTING(FCEFResourceContextHandler)
```

[Одноимённые определения макроса](macros.md#macro-662)

Комментарий исходника

```
Include the default reference counting implementation.
```

<a id="sym-1601826"></a>

## FHandlerHeaderSetter::FHandlerHeaderSetter

Source/Runtime/WebBrowser/Private/CEF/CEFSchemeHandler.cpp, строка 14 · function

```
FHandlerHeaderSetter::FHandlerHeaderSetter(CefRefPtr<CefResponse> & InResponse,int64_t & InContentLength,CefString & InRedirectUrl)
```

AST · строки 14–20

```
15 Инициализирует — : Response(InResponse) , ContentLength(InContentLength) , RedirectUrl(InRedirectUrl) , StatusCode(INDEX_NONE)
19 Пустое тело функции.
```

<a id="sym-1601827"></a>

## FHandlerHeaderSetter::~FHandlerHeaderSetter

Source/Runtime/WebBrowser/Private/CEF/CEFSchemeHandler.cpp, строка 22 · function

```
FHandlerHeaderSetter::~FHandlerHeaderSetter()
```

AST · строки 22–36

```
24 Если (Headers.size() > 0)
26   Вызывает Response->SetHeaderMap(Headers)
28 Если (StatusCode != INDEX_NONE)
30   Вызывает Response->SetStatus(StatusCode)
32 Если (MimeType.length() > 0)
34   Вызывает Response->SetMimeType(MimeType)
```

<a id="sym-1601828"></a>

## FHandlerHeaderSetter::SetMimeType

Source/Runtime/WebBrowser/Private/CEF/CEFSchemeHandler.cpp, строка 38 · function

```
void FHandlerHeaderSetter::SetMimeType(const TCHAR * InMimeType)
```

AST · строки 38–41

```
40 Записывает в MimeType значение TCHAR_TO_WCHAR(InMimeType)
```

<a id="sym-1601829"></a>

## FHandlerHeaderSetter::SetStatusCode

Source/Runtime/WebBrowser/Private/CEF/CEFSchemeHandler.cpp, строка 43 · function

```
void FHandlerHeaderSetter::SetStatusCode(int32 InStatusCode)
```

Выполняет присваивание StatusCode из InStatusCode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 43–46

```
45 Записывает в StatusCode значение InStatusCode
```

<a id="sym-1601830"></a>

## FHandlerHeaderSetter::SetContentLength

Source/Runtime/WebBrowser/Private/CEF/CEFSchemeHandler.cpp, строка 48 · function

```
void FHandlerHeaderSetter::SetContentLength(int32 InContentLength)
```

Выполняет присваивание ContentLength из InContentLength. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 48–51

```
50 Записывает в ContentLength значение InContentLength
```

<a id="sym-1601831"></a>

## FHandlerHeaderSetter::SetRedirect

Source/Runtime/WebBrowser/Private/CEF/CEFSchemeHandler.cpp, строка 53 · function

```
void FHandlerHeaderSetter::SetRedirect(const TCHAR * InRedirectUrl)
```

AST · строки 53–56

```
55 Записывает в RedirectUrl значение TCHAR_TO_WCHAR(InRedirectUrl)
```

<a id="sym-1601832"></a>

## FHandlerHeaderSetter::SetHeader

Source/Runtime/WebBrowser/Private/CEF/CEFSchemeHandler.cpp, строка 58 · function

```
void FHandlerHeaderSetter::SetHeader(const TCHAR * Key,const TCHAR * Value)
```

AST · строки 58–61

```
60 Вызывает Headers.insert(std::make_pair(CefString(TCHAR_TO_WCHAR(Key)), CefString(TCHAR_TO_WCHAR(Value))))
```

<a id="sym-1601833"></a>

## FCefSchemeHandler::FCefSchemeHandler

Source/Runtime/WebBrowser/Private/CEF/CEFSchemeHandler.cpp, строка 76 · function

```
FCefSchemeHandler::FCefSchemeHandler(TUniquePtr<IWebBrowserSchemeHandler> && InHandlerImplementation)
```

AST · строки 76–79

```
77 Инициализирует — : HandlerImplementation(MoveTemp(InHandlerImplementation))
78 Пустое тело функции.
```

<a id="sym-1601834"></a>

## FCefSchemeHandler::~FCefSchemeHandler

Source/Runtime/WebBrowser/Private/CEF/CEFSchemeHandler.cpp, строка 81 · function

```
FCefSchemeHandler::~FCefSchemeHandler()
```

AST · строки 81–83

```
82 Пустое тело функции.
```

<a id="sym-1601835"></a>

## FCefSchemeHandler::ProcessRequest

Source/Runtime/WebBrowser/Private/CEF/CEFSchemeHandler.cpp, строка 86 · function

```
bool FCefSchemeHandler::ProcessRequest(CefRefPtr<CefRequest> Request,CefRefPtr<CefCallback> Callback)
```

AST · строки 86–97

```
88 Если (HandlerImplementation.IsValid())
90   Возвращает HandlerImplementation->ProcessRequest( WCHAR_TO_TCHAR(Request->GetMethod().ToWString().c_str()), WCHAR_TO_TCHAR(Request->GetURL().ToWString().c_str()), FSimpleDelegate::CreateLambda([Callback](){ Callback->Continue(); }) )
96 Возвращает false
```

<a id="sym-1601836"></a>

## FCefSchemeHandler::ProcessRequest::__anonbd7f60420102

Source/Runtime/WebBrowser/Private/CEF/CEFSchemeHandler.cpp, строка 93 · function

```
FCefSchemeHandler::ProcessRequest::__anonbd7f60420102()
```

Лямбда AST · строки 93–93

```
93 Захват лямбды — [Callback]
93 Вызывает Callback->Continue()
```

<a id="sym-1601837"></a>

## FCefSchemeHandler::GetResponseHeaders

Source/Runtime/WebBrowser/Private/CEF/CEFSchemeHandler.cpp, строка 99 · function

```
void FCefSchemeHandler::GetResponseHeaders(CefRefPtr<CefResponse> Response,int64_t & ResponseLength,CefString & RedirectUrl)
```

AST · строки 99–106

```
101 Если (ensure(HandlerImplementation.IsValid()))
103   Объявляет — FHandlerHeaderSetter Headers(Response, ResponseLength, RedirectUrl);
104   Вызывает HandlerImplementation->GetResponseHeaders(Headers)
```

<a id="sym-1601838"></a>

## FCefSchemeHandler::ReadResponse

Source/Runtime/WebBrowser/Private/CEF/CEFSchemeHandler.cpp, строка 108 · function

```
bool FCefSchemeHandler::ReadResponse(void * DataOut,int BytesToRead,int & BytesRead,CefRefPtr<CefCallback> Callback)
```

AST · строки 108–121

```
110 Если (ensure(HandlerImplementation.IsValid()))
112   Возвращает HandlerImplementation->ReadResponse( (uint8*)DataOut, BytesToRead, BytesRead, FSimpleDelegate::CreateLambda([Callback](){ Callback->Continue(); }) )
119 Записывает в BytesRead значение 0
120 Возвращает false
```

<a id="sym-1601839"></a>

## FCefSchemeHandler::ReadResponse::__anonbd7f60420202

Source/Runtime/WebBrowser/Private/CEF/CEFSchemeHandler.cpp, строка 116 · function

```
FCefSchemeHandler::ReadResponse::__anonbd7f60420202()
```

Лямбда AST · строки 116–116

```
116 Захват лямбды — [Callback]
116 Вызывает Callback->Continue()
```

<a id="sym-1601840"></a>

## FCefSchemeHandler::Cancel

Source/Runtime/WebBrowser/Private/CEF/CEFSchemeHandler.cpp, строка 123 · function

```
void FCefSchemeHandler::Cancel()
```

AST · строки 123–129

```
125 Если (HandlerImplementation.IsValid())
127   Вызывает HandlerImplementation->Cancel()
```

<a id="sym-1601841"></a>

## FCefSchemeHandler::IMPLEMENT_REFCOUNTING

Source/Runtime/WebBrowser/Private/CEF/CEFSchemeHandler.cpp, строка 136 · prototype

```
FCefSchemeHandler::IMPLEMENT_REFCOUNTING(FCefSchemeHandler)
```

[Одноимённые определения макроса](macros.md#macro-662)

Комментарий исходника

```
Include CEF ref counting.
```

<a id="sym-1601842"></a>

## FCefSchemeHandlerFactory::FCefSchemeHandlerFactory

Source/Runtime/WebBrowser/Private/CEF/CEFSchemeHandler.cpp, строка 145 · function

```
FCefSchemeHandlerFactory::FCefSchemeHandlerFactory(IWebBrowserSchemeHandlerFactory * InWebBrowserSchemeHandlerFactory)
```

AST · строки 145–148

```
146 Инициализирует — : WebBrowserSchemeHandlerFactory(InWebBrowserSchemeHandlerFactory)
147 Пустое тело функции.
```

<a id="sym-1601843"></a>

## FCefSchemeHandlerFactory::Create

Source/Runtime/WebBrowser/Private/CEF/CEFSchemeHandler.cpp, строка 151 · function

```
CefRefPtr<CefResourceHandler> FCefSchemeHandlerFactory::Create(CefRefPtr<CefBrowser> Browser,CefRefPtr<CefFrame> Frame,const CefString & Scheme,CefRefPtr<CefRequest> Request)
```

AST · строки 151–156

```
153 Возвращает new FCefSchemeHandler(WebBrowserSchemeHandlerFactory->Create( WCHAR_TO_TCHAR(Request->GetMethod().ToWString().c_str()), WCHAR_TO_TCHAR(Request->GetURL().ToWString().c_str())))
```

<a id="sym-1601844"></a>

## FCefSchemeHandlerFactory::IsUsing

Source/Runtime/WebBrowser/Private/CEF/CEFSchemeHandler.cpp, строка 159 · function

```
bool FCefSchemeHandlerFactory::IsUsing(IWebBrowserSchemeHandlerFactory * InWebBrowserSchemeHandlerFactory)
```

Результат определяет оператор == для левого операнда WebBrowserSchemeHandlerFactory и правого операнда InWebBrowserSchemeHandlerFactory.

AST · строки 159–162

```
161 Возвращает WebBrowserSchemeHandlerFactory == InWebBrowserSchemeHandlerFactory
```

<a id="sym-1601845"></a>

## FCefSchemeHandlerFactory::IMPLEMENT_REFCOUNTING

Source/Runtime/WebBrowser/Private/CEF/CEFSchemeHandler.cpp, строка 168 · prototype

```
FCefSchemeHandlerFactory::IMPLEMENT_REFCOUNTING(FCefSchemeHandlerFactory)
```

[Одноимённые определения макроса](macros.md#macro-662)

Комментарий исходника

```
Include CEF ref counting.
```

<a id="sym-1601846"></a>

## FCefSchemeHandlerFactories::AddSchemeHandlerFactory

Source/Runtime/WebBrowser/Private/CEF/CEFSchemeHandler.cpp, строка 171 · function

```
void FCefSchemeHandlerFactories::AddSchemeHandlerFactory(FString Scheme,FString Domain,IWebBrowserSchemeHandlerFactory * WebBrowserSchemeHandlerFactory)
```

AST · строки 171–177

```
173 Вызывает checkf(WebBrowserSchemeHandlerFactory != nullptr, TEXT("WebBrowserSchemeHandlerFactory must be provided."))
174 Объявляет — CefRefPtr<CefSchemeHandlerFactory> Factory = new FCefSchemeHandlerFactory(WebBrowserSchemeHandlerFactory);
175 Вызывает CefRegisterSchemeHandlerFactory(TCHAR_TO_WCHAR(*Scheme), TCHAR_TO_WCHAR(*Domain), Factory)
176 Вызывает SchemeHandlerFactories.Emplace(MoveTemp(Scheme), MoveTemp(Domain), MoveTemp(Factory))
```

<a id="sym-1601847"></a>

## FCefSchemeHandlerFactories::RemoveSchemeHandlerFactory

Source/Runtime/WebBrowser/Private/CEF/CEFSchemeHandler.cpp, строка 179 · function

```
void FCefSchemeHandlerFactories::RemoveSchemeHandlerFactory(IWebBrowserSchemeHandlerFactory * WebBrowserSchemeHandlerFactory)
```

AST · строки 179–186

```
181 Вызывает checkf(WebBrowserSchemeHandlerFactory != nullptr, TEXT("WebBrowserSchemeHandlerFactory must be provided."))
182 Вызывает SchemeHandlerFactories.RemoveAll([WebBrowserSchemeHandlerFactory](const FFactory& Element) { return ((FCefSchemeHandlerFactory*)Element.Factory.get())->IsUsing(WebBrowserSchemeHandlerFactory); })
```

<a id="sym-1601848"></a>

## FCefSchemeHandlerFactories::RemoveSchemeHandlerFactory::__anonbd7f60420302

Source/Runtime/WebBrowser/Private/CEF/CEFSchemeHandler.cpp, строка 183 · function

```
FCefSchemeHandlerFactories::RemoveSchemeHandlerFactory::__anonbd7f60420302(const FFactory& Element)
```

Лямбда AST · строки 183–185

```
182 Захват лямбды — [WebBrowserSchemeHandlerFactory]
184 Возвращает ((FCefSchemeHandlerFactory*)Element.Factory.get())->IsUsing(WebBrowserSchemeHandlerFactory)
```

<a id="sym-1601849"></a>

## FCefSchemeHandlerFactories::RegisterFactoriesWith

Source/Runtime/WebBrowser/Private/CEF/CEFSchemeHandler.cpp, строка 188 · function

```
void FCefSchemeHandlerFactories::RegisterFactoriesWith(CefRefPtr<CefRequestContext> & Context)
```

AST · строки 188–197

```
190 Если (Context)
192   Перебор — for (const FFactory& SchemeHandlerFactory : SchemeHandlerFactories)
194     Вызывает Context->RegisterSchemeHandlerFactory(TCHAR_TO_WCHAR(*SchemeHandlerFactory.Scheme), TCHAR_TO_WCHAR(*SchemeHandlerFactory.Domain), SchemeHandlerFactory.Factory)
```

<a id="sym-1601850"></a>

## FCefSchemeHandlerFactories::FFactory::FFactory

Source/Runtime/WebBrowser/Private/CEF/CEFSchemeHandler.cpp, строка 199 · function

```
FCefSchemeHandlerFactories::FFactory::FFactory(FString InScheme,FString InDomain,CefRefPtr<CefSchemeHandlerFactory> InFactory)
```

Границы Ctags · строки 199–204

```
203 Пустое тело функции.
```

<a id="sym-1601851"></a>

## FCefSchemeHandlerFactories::AddSchemeHandlerFactory

Source/Runtime/WebBrowser/Private/CEF/CEFSchemeHandler.h, строка 24 · prototype

```
void FCefSchemeHandlerFactories::AddSchemeHandlerFactory(FString Scheme,FString Domain,IWebBrowserSchemeHandlerFactory * WebBrowserSchemeHandlerFactory)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601846)

Комментарий исходника

```
Adds a custom scheme handler factory, for a given scheme and domain. The domain is ignored if the scheme is not a browser built in scheme,
and all requests will go through this factory.
@param Scheme                            The scheme name to handle.
@param Domain                            The domain name to handle on the scheme. Ignored if scheme is not a built in scheme.
@param WebBrowserSchemeHandlerFactory    The factory implementation for creating request handlers for this scheme.
```

<a id="sym-1601852"></a>

## FCefSchemeHandlerFactories::RemoveSchemeHandlerFactory

Source/Runtime/WebBrowser/Private/CEF/CEFSchemeHandler.h, строка 30 · prototype

```
void FCefSchemeHandlerFactories::RemoveSchemeHandlerFactory(IWebBrowserSchemeHandlerFactory * WebBrowserSchemeHandlerFactory)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601847)

Комментарий исходника

```
Remove a custom scheme handler factory. The factory may still be used by existing open browser windows, but will no longer be provided for new ones.
@param WebBrowserSchemeHandlerFactory    The factory implementation to remove.
```

<a id="sym-1601853"></a>

## FCefSchemeHandlerFactories::RegisterFactoriesWith

Source/Runtime/WebBrowser/Private/CEF/CEFSchemeHandler.h, строка 36 · prototype

```
void FCefSchemeHandlerFactories::RegisterFactoriesWith(CefRefPtr<CefRequestContext> & Context)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601849)

Комментарий исходника

```
Register all scheme handler factories with the provided request context.
@param Context   The context.
```

<a id="sym-1601854"></a>

## FCefSchemeHandlerFactories::FFactory::FFactory

Source/Runtime/WebBrowser/Private/CEF/CEFSchemeHandler.h, строка 45 · prototype

```
FCefSchemeHandlerFactories::FFactory::FFactory(FString Scheme,FString Domain,CefRefPtr<CefSchemeHandlerFactory> Factory)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601850)

<a id="sym-1601855"></a>

## FCEFTextInputMethodContext::Create

Source/Runtime/WebBrowser/Private/CEF/CEFTextInputMethodContext.cpp, строка 12 · function

```
TSharedRef<FCEFTextInputMethodContext> FCEFTextInputMethodContext::Create(const TSharedRef<FCEFImeHandler> & InOwner)
```

AST · строки 12–15

```
14 Возвращает MakeShareable(new FCEFTextInputMethodContext(InOwner))
```

<a id="sym-1601856"></a>

## FCEFTextInputMethodContext::FCEFTextInputMethodContext

Source/Runtime/WebBrowser/Private/CEF/CEFTextInputMethodContext.cpp, строка 17 · function

```
FCEFTextInputMethodContext::FCEFTextInputMethodContext(const TSharedRef<FCEFImeHandler> & InOwner)
```

AST · строки 17–26

```
18 Инициализирует — : Owner(InOwner) , bIsComposing(false) , CompositionBeginIndex(0) , SelectionRangeBeginIndex(0) , SelectionRangeLength(0) , SelectionCaretPosition(ECaretPosition::Ending)
24 Пустое тело функции.
```

<a id="sym-1601857"></a>

## FCEFTextInputMethodContext::AbortComposition

Source/Runtime/WebBrowser/Private/CEF/CEFTextInputMethodContext.cpp, строка 28 · function

```
void FCEFTextInputMethodContext::AbortComposition()
```

AST · строки 28–33

```
30 Записывает в bIsComposing значение false
31 Вызывает Owner->InternalCefBrowser->GetHost()->ImeCancelComposition()
32 Вызывает ResetComposition()
```

<a id="sym-1601858"></a>

## FCEFTextInputMethodContext::UpdateCachedGeometry

Source/Runtime/WebBrowser/Private/CEF/CEFTextInputMethodContext.cpp, строка 35 · function

```
bool FCEFTextInputMethodContext::UpdateCachedGeometry(const FGeometry & AllottedGeometry)
```

AST · строки 35–45

```
37 Объявляет — bool bCachedGeometryUpdated = false;
38 Если (CachedGeometry != AllottedGeometry)
40   Записывает в CachedGeometry значение AllottedGeometry
41   Записывает в bCachedGeometryUpdated значение true
44 Возвращает bCachedGeometryUpdated
```

<a id="sym-1601859"></a>

## FCEFTextInputMethodContext::CEFCompositionRangeChanged

Source/Runtime/WebBrowser/Private/CEF/CEFTextInputMethodContext.cpp, строка 47 · function

```
bool FCEFTextInputMethodContext::CEFCompositionRangeChanged(const CefRange & SelectionRange,const CefRenderHandler::RectList & CharacterBounds)
```

AST · строки 47–58

```
49 Если (bIsComposing)
51   Если (CharacterBounds != CefCompositionBounds)
53     Записывает в CefCompositionBounds значение CharacterBounds
54     Возвращает true
57 Возвращает false
```

<a id="sym-1601860"></a>

## FCEFTextInputMethodContext::CEFTextSelectionChanged

Source/Runtime/WebBrowser/Private/CEF/CEFTextInputMethodContext.cpp, строка 60 · function

```
bool FCEFTextInputMethodContext::CEFTextSelectionChanged(const CefString & SelectedText,const CefRange & SelectionRange)
```

AST · строки 60–77

```
64 Если (bIsComposing && (SelectionRangeBeginIndex == SelectionRange.from || SelectionRangeBeginIndex == (SelectionRange.from + CompositionString.Len())))
67   Возвращает false
70 Записывает в SelectionRangeBeginIndex значение SelectionRange.from
71 Записывает в SelectionRangeLength значение (SelectionRange.to - SelectionRange.from)
74 Записывает в CompositionBeginIndex значение SelectionRangeBeginIndex
75 Вызывает CompositionSequence.Empty()
76 Возвращает bIsComposing
```

<a id="sym-1601861"></a>

## FCEFTextInputMethodContext::IsComposing

Source/Runtime/WebBrowser/Private/CEF/CEFTextInputMethodContext.cpp, строка 79 · function

```
bool FCEFTextInputMethodContext::IsComposing()
```

AST · строки 79–82

```
81 Возвращает bIsComposing
```

<a id="sym-1601862"></a>

## FCEFTextInputMethodContext::IsReadOnly

Source/Runtime/WebBrowser/Private/CEF/CEFTextInputMethodContext.cpp, строка 84 · function

```
bool FCEFTextInputMethodContext::IsReadOnly()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 84–87

```
86 Возвращает false
```

<a id="sym-1601863"></a>

## FCEFTextInputMethodContext::GetTextLength

Source/Runtime/WebBrowser/Private/CEF/CEFTextInputMethodContext.cpp, строка 89 · function

```
uint32 FCEFTextInputMethodContext::GetTextLength()
```

Возвращает результат CompositionSequence.Len без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–92

```
91 Возвращает CompositionSequence.Len()
```

<a id="sym-1601864"></a>

## FCEFTextInputMethodContext::GetSelectionRange

Source/Runtime/WebBrowser/Private/CEF/CEFTextInputMethodContext.cpp, строка 94 · function

```
void FCEFTextInputMethodContext::GetSelectionRange(uint32 & BeginIndex,uint32 & Length,ECaretPosition & CaretPosition)
```

AST · строки 94–99

```
96 Записывает в BeginIndex значение SelectionRangeBeginIndex - CompositionBeginIndex
97 Записывает в Length значение SelectionRangeLength
98 Записывает в CaretPosition значение SelectionCaretPosition
```

<a id="sym-1601865"></a>

## FCEFTextInputMethodContext::SetSelectionRange

Source/Runtime/WebBrowser/Private/CEF/CEFTextInputMethodContext.cpp, строка 101 · function

```
void FCEFTextInputMethodContext::SetSelectionRange(const uint32 BeginIndex,const uint32 Length,const ECaretPosition CaretPosition)
```

AST · строки 101–106

```
103 Записывает в SelectionRangeBeginIndex значение BeginIndex + CompositionBeginIndex
104 Записывает в SelectionRangeLength значение Length
105 Записывает в SelectionCaretPosition значение CaretPosition
```

<a id="sym-1601866"></a>

## FCEFTextInputMethodContext::GetTextInRange

Source/Runtime/WebBrowser/Private/CEF/CEFTextInputMethodContext.cpp, строка 108 · function

```
void FCEFTextInputMethodContext::GetTextInRange(const uint32 BeginIndex,const uint32 Length,FString & OutString)
```

AST · строки 108–111

```
110 Записывает в OutString значение CompositionSequence.Mid(BeginIndex, Length)
```

<a id="sym-1601867"></a>

## FCEFTextInputMethodContext::SetTextInRange

Source/Runtime/WebBrowser/Private/CEF/CEFTextInputMethodContext.cpp, строка 113 · function

```
void FCEFTextInputMethodContext::SetTextInRange(const uint32 BeginIndex,const uint32 Length,const FString & InString)
```

AST · строки 113–139

```
115 Объявляет — FString NewCompositionSequence;
116 Если (BeginIndex > 0)
118   Записывает в NewCompositionSequence значение CompositionSequence.Mid(0, BeginIndex)
121 Обновляет NewCompositionSequence операцией += с InString
123 Если ((int32)(BeginIndex + Length) < CompositionSequence.Len())
125   Обновляет NewCompositionSequence операцией += с CompositionSequence.Mid(BeginIndex + Length, CompositionSequence.Len() - (BeginIndex + Length))
128 Записывает в CompositionSequence значение NewCompositionSequence
130 Записывает в CompositionString значение InString
132 Объявляет — CefString Str = TCHAR_TO_WCHAR(*CompositionString);
134 Вызывает Owner->InternalCefBrowser->GetHost()->ImeSetComposition( Str, {}, CefRange(UINT32_MAX, UINT32_MAX), CefRange(0, CompositionString.Len()))
```

<a id="sym-1601868"></a>

## FCEFTextInputMethodContext::GetCharacterIndexFromPoint

Source/Runtime/WebBrowser/Private/CEF/CEFTextInputMethodContext.cpp, строка 141 · function

```
int32 FCEFTextInputMethodContext::GetCharacterIndexFromPoint(const FVector2D & Point)
```

AST · строки 141–157

```
143 Объявляет — int32 ResultIdx = INDEX_NONE;
145 Объявляет — const FVector2D LocalPoint = CachedGeometry.AbsoluteToLocal(Point);
146 Объявляет — CefPoint CefLocalPoint = CefPoint(FMath::RoundToInt(LocalPoint.X), FMath::RoundToInt(LocalPoint.Y));
148 Цикл — for (uint32 CharIdx = 0; CharIdx < CefCompositionBounds.size(); CharIdx++)
150   Если (CefCompositionBounds[CharIdx].Contains(CefLocalPoint))
152     Записывает в ResultIdx значение CharIdx
153     Выходит из ближайшего цикла или switch — break;
156 Возвращает ResultIdx
```

<a id="sym-1601869"></a>

## FCEFTextInputMethodContext::GetTextBounds

Source/Runtime/WebBrowser/Private/CEF/CEFTextInputMethodContext.cpp, строка 159 · function

```
bool FCEFTextInputMethodContext::GetTextBounds(const uint32 BeginIndex,const uint32 Length,FVector2D & Position,FVector2D & Size)
```

AST · строки 159–209

```
161 Если (CefCompositionBounds.size() < BeginIndex || CefCompositionBounds.size() < BeginIndex + Length)
164   Если (CefCompositionBounds.size() > 0)
167     Записывает в Position значение CachedGeometry.LocalToAbsolute(FVector2D(CefCompositionBounds[0].x, CefCompositionBounds[0].y))
168     Записывает в Size значение FVector2D(CefCompositionBounds[0].width, CefCompositionBounds[0].height)
169     Возвращает false
171   Иначе
174     Вызывает GetScreenBounds(Position, Size)
175     Возвращает true
179 Объявляет — FVector2D LocalSpaceMin(FLT_MAX, FLT_MAX);
180 Объявляет — FVector2D LocalSpaceMax(-FLT_MAX, -FLT_MAX);
182 Цикл — for (uint32 CharIdx = BeginIndex; CharIdx < BeginIndex + Length; CharIdx++)
184   Если (LocalSpaceMin.X > CefCompositionBounds[CharIdx].x)
186     Записывает в LocalSpaceMin.X значение CefCompositionBounds[CharIdx].x
189   Если (LocalSpaceMax.X < CefCompositionBounds[CharIdx].x + CefCompositionBounds[CharIdx].width)
191     Записывает в LocalSpaceMax.X значение CefCompositionBounds[CharIdx].x + CefCompositionBounds[CharIdx].width
194   Если (LocalSpaceMin.Y > CefCompositionBounds[CharIdx].y)
196     Записывает в LocalSpaceMin.Y значение CefCompositionBounds[CharIdx].y
199   Если (LocalSpaceMax.Y < CefCompositionBounds[CharIdx].y + CefCompositionBounds[CharIdx].height)
201     Записывает в LocalSpaceMax.Y значение CefCompositionBounds[CharIdx].y + CefCompositionBounds[CharIdx].height
205 Записывает в Position значение CachedGeometry.LocalToAbsolute(LocalSpaceMin)
206 Записывает в Size значение LocalSpaceMax - LocalSpaceMin
208 Возвращает false
```

<a id="sym-1601870"></a>

## FCEFTextInputMethodContext::GetScreenBounds

Source/Runtime/WebBrowser/Private/CEF/CEFTextInputMethodContext.cpp, строка 211 · function

```
void FCEFTextInputMethodContext::GetScreenBounds(FVector2D & Position,FVector2D & Size)
```

AST · строки 211–215

```
213 Записывает в Position значение CachedGeometry.GetAccumulatedRenderTransform().GetTranslation()
214 Записывает в Size значение TransformVector(CachedGeometry.GetAccumulatedRenderTransform(), CachedGeometry.GetLocalSize())
```

<a id="sym-1601871"></a>

## FCEFTextInputMethodContext::UpdateCachedSlateWindow

Source/Runtime/WebBrowser/Private/CEF/CEFTextInputMethodContext.cpp, строка 217 · function

```
bool FCEFTextInputMethodContext::UpdateCachedSlateWindow()
```

AST · строки 217–229

```
219 Объявляет — const TSharedPtr<SWidget> CachedSlateWidgetPtr = Owner->InternalBrowserSlateWidget.Pin();
220 Если (!CachedSlateWidgetPtr.IsValid())
222   Возвращает false
225 Объявляет — TWeakPtr<SWindow> OldSlateWindow = CachedSlateWindow;
226 Записывает в CachedSlateWindow значение FSlateApplication::Get().FindWidgetWindow(CachedSlateWidgetPtr.ToSharedRef())
228 Возвращает OldSlateWindow != CachedSlateWindow
```

<a id="sym-1601872"></a>

## FCEFTextInputMethodContext::GetWindow

Source/Runtime/WebBrowser/Private/CEF/CEFTextInputMethodContext.cpp, строка 231 · function

```
TSharedPtr<FGenericWindow> FCEFTextInputMethodContext::GetWindow()
```

AST · строки 231–235

```
233 Объявляет — const TSharedPtr<SWindow> SlateWindow = CachedSlateWindow.Pin();
234 Возвращает SlateWindow.IsValid() ? SlateWindow->GetNativeWindow() : nullptr
```

<a id="sym-1601873"></a>

## FCEFTextInputMethodContext::BeginComposition

Source/Runtime/WebBrowser/Private/CEF/CEFTextInputMethodContext.cpp, строка 237 · function

```
void FCEFTextInputMethodContext::BeginComposition()
```

AST · строки 237–243

```
239 Если (!bIsComposing)
241   Записывает в bIsComposing значение true
```

<a id="sym-1601874"></a>

## FCEFTextInputMethodContext::UpdateCompositionRange

Source/Runtime/WebBrowser/Private/CEF/CEFTextInputMethodContext.cpp, строка 245 · function

```
void FCEFTextInputMethodContext::UpdateCompositionRange(const int32 InBeginIndex,const uint32 InLength)
```

AST · строки 245–247

```
246 Пустое тело функции.
```

<a id="sym-1601875"></a>

## FCEFTextInputMethodContext::EndComposition

Source/Runtime/WebBrowser/Private/CEF/CEFTextInputMethodContext.cpp, строка 249 · function

```
void FCEFTextInputMethodContext::EndComposition()
```

AST · строки 249–266

```
251 Если (bIsComposing)
253   Записывает в bIsComposing значение false
255   Если (CompositionString.Len() > 0)
257     Объявляет — CefString Result = TCHAR_TO_WCHAR(*CompositionString);
258     Вызывает Owner->InternalCefBrowser->GetHost()->ImeCommitText(Result, CefRange(UINT32_MAX, UINT32_MAX), 0)
260   Иначе
262     Вызывает Owner->InternalCefBrowser->GetHost()->ImeCancelComposition()
264   Вызывает ResetComposition()
```

<a id="sym-1601876"></a>

## FCEFTextInputMethodContext::ResetComposition

Source/Runtime/WebBrowser/Private/CEF/CEFTextInputMethodContext.cpp, строка 268 · function

```
void FCEFTextInputMethodContext::ResetComposition()
```

AST · строки 268–272

```
270 Вызывает CompositionString.Empty()
271 Вызывает CefCompositionBounds.clear()
```

<a id="sym-1601877"></a>

## FCEFTextInputMethodContext::~FCEFTextInputMethodContext

Source/Runtime/WebBrowser/Private/CEF/CEFTextInputMethodContext.h, строка 46 · prototype

```
FCEFTextInputMethodContext::~FCEFTextInputMethodContext()
```

Явное объявление · строки 46–46

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1601878"></a>

## FCEFTextInputMethodContext::Create

Source/Runtime/WebBrowser/Private/CEF/CEFTextInputMethodContext.h, строка 48 · prototype

```
TSharedRef<FCEFTextInputMethodContext> FCEFTextInputMethodContext::Create(const TSharedRef<FCEFImeHandler> & InOwner)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601855)

<a id="sym-1601879"></a>

## FCEFTextInputMethodContext::AbortComposition

Source/Runtime/WebBrowser/Private/CEF/CEFTextInputMethodContext.h, строка 50 · prototype

```
void FCEFTextInputMethodContext::AbortComposition()
```

[Разбор связанной реализации](symbols-1602.md#sym-1601857)

<a id="sym-1601880"></a>

## FCEFTextInputMethodContext::UpdateCachedGeometry

Source/Runtime/WebBrowser/Private/CEF/CEFTextInputMethodContext.h, строка 52 · prototype

```
bool FCEFTextInputMethodContext::UpdateCachedGeometry(const FGeometry & AllottedGeometry)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601858)

<a id="sym-1601881"></a>

## FCEFTextInputMethodContext::UpdateCachedSlateWindow

Source/Runtime/WebBrowser/Private/CEF/CEFTextInputMethodContext.h, строка 53 · prototype

```
bool FCEFTextInputMethodContext::UpdateCachedSlateWindow()
```

[Разбор связанной реализации](symbols-1602.md#sym-1601871)

<a id="sym-1601882"></a>

## FCEFTextInputMethodContext::CEFCompositionRangeChanged

Source/Runtime/WebBrowser/Private/CEF/CEFTextInputMethodContext.h, строка 55 · prototype

```
bool FCEFTextInputMethodContext::CEFCompositionRangeChanged(const CefRange & SelectionRange,const CefRenderHandler::RectList & CharacterBounds)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601859)

<a id="sym-1601883"></a>

## FCEFTextInputMethodContext::CEFTextSelectionChanged

Source/Runtime/WebBrowser/Private/CEF/CEFTextInputMethodContext.h, строка 56 · prototype

```
bool FCEFTextInputMethodContext::CEFTextSelectionChanged(const CefString & SelectedText,const CefRange & SelectionRange)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601860)

<a id="sym-1601884"></a>

## FCEFTextInputMethodContext::ResetComposition

Source/Runtime/WebBrowser/Private/CEF/CEFTextInputMethodContext.h, строка 59 · prototype

```
void FCEFTextInputMethodContext::ResetComposition()
```

[Разбор связанной реализации](symbols-1602.md#sym-1601876)

<a id="sym-1601885"></a>

## FCEFTextInputMethodContext::IsComposing

Source/Runtime/WebBrowser/Private/CEF/CEFTextInputMethodContext.h, строка 64 · prototype

```
bool FCEFTextInputMethodContext::IsComposing()
```

[Разбор связанной реализации](symbols-1602.md#sym-1601861)

Комментарий исходника

```
ITextInputMethodContext Interface
```

<a id="sym-1601886"></a>

## FCEFTextInputMethodContext::IsReadOnly

Source/Runtime/WebBrowser/Private/CEF/CEFTextInputMethodContext.h, строка 67 · prototype

```
bool FCEFTextInputMethodContext::IsReadOnly()
```

[Разбор связанной реализации](symbols-1602.md#sym-1601862)

<a id="sym-1601887"></a>

## FCEFTextInputMethodContext::GetTextLength

Source/Runtime/WebBrowser/Private/CEF/CEFTextInputMethodContext.h, строка 68 · prototype

```
uint32 FCEFTextInputMethodContext::GetTextLength()
```

[Разбор связанной реализации](symbols-1602.md#sym-1601863)

<a id="sym-1601888"></a>

## FCEFTextInputMethodContext::GetSelectionRange

Source/Runtime/WebBrowser/Private/CEF/CEFTextInputMethodContext.h, строка 69 · prototype

```
void FCEFTextInputMethodContext::GetSelectionRange(uint32 & BeginIndex,uint32 & Length,ECaretPosition & CaretPosition)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601864)

<a id="sym-1601889"></a>

## FCEFTextInputMethodContext::SetSelectionRange

Source/Runtime/WebBrowser/Private/CEF/CEFTextInputMethodContext.h, строка 70 · prototype

```
void FCEFTextInputMethodContext::SetSelectionRange(const uint32 BeginIndex,const uint32 Length,const ECaretPosition CaretPosition)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601865)

<a id="sym-1601890"></a>

## FCEFTextInputMethodContext::GetTextInRange

Source/Runtime/WebBrowser/Private/CEF/CEFTextInputMethodContext.h, строка 71 · prototype

```
void FCEFTextInputMethodContext::GetTextInRange(const uint32 BeginIndex,const uint32 Length,FString & OutString)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601866)

<a id="sym-1601891"></a>

## FCEFTextInputMethodContext::SetTextInRange

Source/Runtime/WebBrowser/Private/CEF/CEFTextInputMethodContext.h, строка 72 · prototype

```
void FCEFTextInputMethodContext::SetTextInRange(const uint32 BeginIndex,const uint32 Length,const FString & InString)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601867)

<a id="sym-1601892"></a>

## FCEFTextInputMethodContext::GetCharacterIndexFromPoint

Source/Runtime/WebBrowser/Private/CEF/CEFTextInputMethodContext.h, строка 73 · prototype

```
int32 FCEFTextInputMethodContext::GetCharacterIndexFromPoint(const FVector2D & Point)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601868)

<a id="sym-1601893"></a>

## FCEFTextInputMethodContext::GetTextBounds

Source/Runtime/WebBrowser/Private/CEF/CEFTextInputMethodContext.h, строка 74 · prototype

```
bool FCEFTextInputMethodContext::GetTextBounds(const uint32 BeginIndex,const uint32 Length,FVector2D & Position,FVector2D & Size)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601869)

<a id="sym-1601894"></a>

## FCEFTextInputMethodContext::GetScreenBounds

Source/Runtime/WebBrowser/Private/CEF/CEFTextInputMethodContext.h, строка 75 · prototype

```
void FCEFTextInputMethodContext::GetScreenBounds(FVector2D & Position,FVector2D & Size)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601870)

<a id="sym-1601895"></a>

## FCEFTextInputMethodContext::GetWindow

Source/Runtime/WebBrowser/Private/CEF/CEFTextInputMethodContext.h, строка 76 · prototype

```
TSharedPtr<FGenericWindow> FCEFTextInputMethodContext::GetWindow()
```

[Разбор связанной реализации](symbols-1602.md#sym-1601872)

<a id="sym-1601896"></a>

## FCEFTextInputMethodContext::BeginComposition

Source/Runtime/WebBrowser/Private/CEF/CEFTextInputMethodContext.h, строка 77 · prototype

```
void FCEFTextInputMethodContext::BeginComposition()
```

[Разбор связанной реализации](symbols-1602.md#sym-1601873)

<a id="sym-1601897"></a>

## FCEFTextInputMethodContext::UpdateCompositionRange

Source/Runtime/WebBrowser/Private/CEF/CEFTextInputMethodContext.h, строка 78 · prototype

```
void FCEFTextInputMethodContext::UpdateCompositionRange(const int32 InBeginIndex,const uint32 InLength)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601874)

<a id="sym-1601898"></a>

## FCEFTextInputMethodContext::EndComposition

Source/Runtime/WebBrowser/Private/CEF/CEFTextInputMethodContext.h, строка 79 · prototype

```
void FCEFTextInputMethodContext::EndComposition()
```

[Разбор связанной реализации](symbols-1602.md#sym-1601875)

<a id="sym-1601899"></a>

## FCEFTextInputMethodContext::FCEFTextInputMethodContext

Source/Runtime/WebBrowser/Private/CEF/CEFTextInputMethodContext.h, строка 82 · prototype

```
FCEFTextInputMethodContext::FCEFTextInputMethodContext(const TSharedRef<FCEFImeHandler> & InOwner)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601856)

<a id="sym-1601900"></a>

## FCEFWebBrowserDialog::~FCEFWebBrowserDialog

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserDialog.h, строка 38 · prototype

```
FCEFWebBrowserDialog::~FCEFWebBrowserDialog()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1601901"></a>

## FCEFWebBrowserDialog::GetType

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserDialog.h, строка 42 · function

```
EWebBrowserDialogType FCEFWebBrowserDialog::GetType()
```

AST · строки 42–45

```
44 Возвращает Type
```

<a id="sym-1601902"></a>

## FCEFWebBrowserDialog::GetMessageText

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserDialog.h, строка 47 · function

```
const FText & FCEFWebBrowserDialog::GetMessageText()
```

Границы Ctags · строки 47–50

```
49 Возвращает MessageText
```

<a id="sym-1601903"></a>

## FCEFWebBrowserDialog::GetDefaultPrompt

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserDialog.h, строка 52 · function

```
const FText & FCEFWebBrowserDialog::GetDefaultPrompt()
```

Границы Ctags · строки 52–55

```
54 Возвращает DefaultPrompt
```

<a id="sym-1601904"></a>

## FCEFWebBrowserDialog::IsReload

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserDialog.h, строка 57 · function

```
bool FCEFWebBrowserDialog::IsReload()
```

AST · строки 57–61

```
59 Вызывает check(Type == EWebBrowserDialogType::Unload)
60 Возвращает bIsReload
```

<a id="sym-1601905"></a>

## FCEFWebBrowserDialog::Continue

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserDialog.h, строка 63 · function

```
void FCEFWebBrowserDialog::Continue(bool Success=true,const FText & UserResponse=FText::GetEmpty ())
```

AST · строки 63–67

```
65 Вызывает check(Type == EWebBrowserDialogType::Prompt || UserResponse.IsEmpty())
66 Вызывает Callback->Continue(Success, TCHAR_TO_WCHAR(*UserResponse.ToString()))
```

<a id="sym-1601906"></a>

## FCEFWebBrowserDialog::FCEFWebBrowserDialog

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserDialog.h, строка 80 · function

```
FCEFWebBrowserDialog::FCEFWebBrowserDialog(CefJSDialogHandler::JSDialogType InDialogType,const CefString & InMessageText,const CefString & InDefaultPrompt,CefRefPtr<CefJSDialogCallback> InCallback)
```

AST · строки 80–86

```
81 Инициализирует — : Type((EWebBrowserDialogType)InDialogType) , MessageText(FText::FromString(WCHAR_TO_TCHAR(InMessageText.ToWString().c_str()))) , DefaultPrompt(FText::FromString(WCHAR_TO_TCHAR(InDefaultPrompt.ToWString().c_str()))) , bIsReload(false) , Callback(InCallback)
86 Пустое тело функции.
```

<a id="sym-1601907"></a>

## FCEFWebBrowserDialog::FCEFWebBrowserDialog

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserDialog.h, строка 89 · function

```
FCEFWebBrowserDialog::FCEFWebBrowserDialog(const CefString & InMessageText,bool InIsReload,CefRefPtr<CefJSDialogCallback> InCallback)
```

AST · строки 89–95

```
90 Инициализирует — : Type(EWebBrowserDialogType::Unload) , MessageText(FText::FromString(WCHAR_TO_TCHAR(InMessageText.ToWString().c_str()))) , DefaultPrompt(FText::GetEmpty()) , bIsReload(InIsReload) , Callback(InCallback)
95 Пустое тело функции.
```

<a id="sym-1601908"></a>

## __anon2aeabb690111::FWebBrowserClosureVisitor::FWebBrowserClosureVisitor

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 260 · function

```
__anon2aeabb690111::FWebBrowserClosureVisitor::FWebBrowserClosureVisitor(TFunction<void (const FString &)> InClosure)
```

AST · строки 260–262

```
261 Инициализирует — : Closure(InClosure)
262 Пустое тело функции.
```

<a id="sym-1601909"></a>

## __anon2aeabb690111::FWebBrowserClosureVisitor::Visit

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 264 · function

```
void __anon2aeabb690111::FWebBrowserClosureVisitor::Visit(const CefString & String)
```

AST · строки 264–267

```
266 Вызывает Closure(FString(WCHAR_TO_TCHAR(String.ToWString().c_str())))
```

<a id="sym-1601910"></a>

## __anon2aeabb690111::FWebBrowserClosureVisitor::IMPLEMENT_REFCOUNTING

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 271 · prototype

```
__anon2aeabb690111::FWebBrowserClosureVisitor::IMPLEMENT_REFCOUNTING(FWebBrowserClosureVisitor)
```

[Одноимённые определения макроса](macros.md#macro-662)

<a id="sym-1601911"></a>

## FBrowserBufferedVideo::FBrowserBufferedVideo

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 281 · function

```
FBrowserBufferedVideo::FBrowserBufferedVideo(uint32 NumFrames)
```

AST · строки 281–289

```
282 Инициализирует — : FrameWriteIndex(0) , FrameReadIndex(0) , FrameCountThisEngineTick(0) , FrameCount(0) , FrameNumberOfLastRender(-1)
288 Вызывает Frames.SetNum(NumFrames)
```

<a id="sym-1601912"></a>

## FBrowserBufferedVideo::~FBrowserBufferedVideo

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 291 · function

```
FBrowserBufferedVideo::~FBrowserBufferedVideo()
```

AST · строки 291–293

```
292 Пустое тело функции.
```

<a id="sym-1601913"></a>

## FBrowserBufferedVideo::SubmitFrame

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 299 · function

```
bool FBrowserBufferedVideo::SubmitFrame(int32 InWidth,int32 InHeight,const void * Buffer,FIntRect Dirty)
```

AST · строки 299–326

```
305 Вызывает check(IsInGameThread())
306 Вызывает check(Buffer != nullptr)
308 Объявляет — const uint32 NumBytesPerPixel = 4;
309 Объявляет — FFrame& Frame = Frames[FrameWriteIndex];
312 Если (FrameWriteIndex == FrameReadIndex && FrameCount > 0)
314   Вызывает Frame.ReleaseTextureData()
315   Записывает в FrameReadIndex значение (FrameReadIndex + 1) % Frames.Num()
318 Вызывает check(Frame.SlateTextureData == nullptr)
319 Записывает в Frame.SlateTextureData значение new FSlateTextureData((uint8*)Buffer, InWidth, InHeight, NumBytesPerPixel)
321 Записывает в FrameWriteIndex значение (FrameWriteIndex + 1) % Frames.Num()
322 Записывает в FrameCount значение FMath::Min(Frames.Num(), FrameCount + 1)
323 Операция — FrameCountThisEngineTick++
325 Возвращает FrameCountThisEngineTick == 1
```

<a id="sym-1601914"></a>

## FBrowserBufferedVideo::GetNextFrameTextureData

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 332 · function

```
FSlateTextureData * FBrowserBufferedVideo::GetNextFrameTextureData()
```

AST · строки 332–350

```
335 Вызывает check(IsInGameThread())
336 Объявляет — FSlateTextureData* SlateTextureData = nullptr;
337 Если (FrameCount > 0)
340   Объявляет — FFrame& Frame = Frames[FrameReadIndex];
341   Записывает в SlateTextureData значение Frame.SlateTextureData
344   Записывает в Frame.SlateTextureData значение nullptr
345   Записывает в FrameReadIndex значение (FrameReadIndex + 1) % Frames.Num()
346   Операция — FrameCount--
348 Записывает в FrameCountThisEngineTick значение 0
349 Возвращает SlateTextureData
```

<a id="sym-1601915"></a>

## FBrowserBufferedVideo::FFrame::FFrame

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 355 · function

```
FBrowserBufferedVideo::FFrame::FFrame()
```

AST · строки 355–357

```
356 Инициализирует — : SlateTextureData(nullptr)
357 Пустое тело функции.
```

<a id="sym-1601916"></a>

## FBrowserBufferedVideo::FFrame::~FFrame

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 359 · function

```
FBrowserBufferedVideo::FFrame::~FFrame()
```

Передаёт управление ReleaseTextureData без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 359–362

```
361 Вызывает ReleaseTextureData()
```

<a id="sym-1601917"></a>

## FBrowserBufferedVideo::FFrame::ReleaseTextureData

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 364 · function

```
void FBrowserBufferedVideo::FFrame::ReleaseTextureData()
```

AST · строки 364–371

```
366 Если (SlateTextureData)
368   Операция — delete SlateTextureData
370 Записывает в SlateTextureData значение nullptr
```

<a id="sym-1601918"></a>

## FCEFWebBrowserWindow::FCEFWebBrowserWindow

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 389 · function

```
FCEFWebBrowserWindow::FCEFWebBrowserWindow(CefRefPtr<CefBrowser> InBrowser,CefRefPtr<FCEFBrowserHandler> InHandler,FString InUrl,TOptional<FString> InContentsToLoad,FString InUserAgentProduct,bool bInShowErrorMessage,bool bInThumbMouseButtonNavigation,bool bInUseTransparency,bool bInJSBindingToLoweringEnabled,bool bInUsingAcceleratedPaint)
```

AST · строки 389–458

```
390 Инициализирует — : DocumentState(EWebBrowserDocumentState::NoDocument) , InternalCefBrowser(InBrowser) , WebBrowserHandler(InHandler) , CurrentUrl(InUrl) , UserAgentProduct(InUserAgentProduct) , ViewportSize(FIntPoint::ZeroValue) , ViewportDPIScaleFactor(1.0f) , ViewportScaleFactor(1.0f) , bIsClosing(false) , bIsInitialized(false) , ContentsToLoad(InContentsToLoad) , bShowErrorMessage(bInShowErrorMessage) , bThumbMouseButtonNavigation(bInThumbMouseButtonNavigation) , bUseTransparency(bInUseTransparency) , bUsingAcceleratedPaint(bInUsingAcceleratedPaint) , Cursor(EMouseCursor::Default) , bIsDisabled(false) , bIsHidden(false) , bTickedLastFrame(true) , bDraggingWindow(false) , PreviousKeyDownEvent() , PreviousKeyUpEvent() , PreviousCharacterEvent() , bIgnoreKeyDownEvent(false) , bIgnoreKeyUpEvent(false) , bIgnoreCharacterEvent(false) , bMainHasFocus(false) , bPopupHasFocus(false) , bSupportsMouseWheel(true) , bShowPopupRequested(false) , bRecoverFromRenderProcessCrash(false) , ErrorCode(0) , bDeferNavigations(false) #if PLATFORM_MAC , LastPaintedSharedHandle(nullptr) #endif , Scripting(new FCEFJSScripting(InBrowser, bInJSBindingToLoweringEnabled)) #if !PLATFORM_LINUX , Ime(new FCEFImeHandler(InBrowser)) #endif , RHIRenderHelper(nullptr) #if PLATFORM_WINDOWS || PLATFORM_MAC , bInDirectHwndMode(false) #endif , bHasCorrectNativeCefBuffer(true) , NumFramesSinceViewportResize(0)
437 Вызывает check(InBrowser.get() != nullptr)
438 Вызывает check(!bUsingAcceleratedPaint || CanSupportAcceleratedPaint())
440 Записывает в UpdatableTextures[PET_VIEW] значение nullptr
441 Записывает в UpdatableTextures[PET_POPUP] значение nullptr
443 Если (!CreateInitialTextures())
445   Вызывает ReleaseTextures()
448 Ветка препроцессора — #if PLATFORM_WINDOWS || PLATFORM_MAC
449   Если (InternalCefBrowser->GetHost()->GetWindowHandle() != nullptr)
451     Записывает в bInDirectHwndMode значение true
455 Ветка препроцессора — #if USE_BUFFERED_VIDEO
456   Записывает в BufferedVideo значение TUniquePtr<FBrowserBufferedVideo>(new FBrowserBufferedVideo(4))
```

<a id="sym-1601919"></a>

## FCEFWebBrowserWindow::ReleaseTextures

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 460 · function

```
void FCEFWebBrowserWindow::ReleaseTextures()
```

AST · строки 460–503

```
462 Перебор — for (int Type : { PET_VIEW, PET_POPUP })
464   Если (UpdatableTextures[Type] != nullptr)
466     Объявляет — FSlateUpdatableTexture* TextureToRelease = UpdatableTextures[Type];
468     Если (IsInGameThread())
470       Если (FSlateApplication::IsInitialized())
472         Если (bUsingAcceleratedPaint && RHIRenderHelper)
474           Вызывает RHIRenderHelper->ReleaseSlateUpdatableTexture(TextureToRelease)
476         Иначе
476           Если (FSlateRenderer* Renderer = FSlateApplication::Get().GetRenderer())
478             Вызывает Renderer->ReleaseUpdatableTexture(TextureToRelease)
482     Иначе
482       Если (FTaskGraphInterface::IsRunning())
484         Вызывает AsyncTask(ENamedThreads::GameThread, [this, TextureToRelease]() { if (FSlateApplication::IsInitialized()) { if (bUsingAcceleratedPaint && RHIRenderHelper) { RHIRenderHelper->ReleaseSlateUpdatableTexture(TextureToRelease); } else if (FSlateRenderer* Renderer = FSlateApplication::Get().GetRenderer()) { Renderer->ReleaseUpdatableTexture(TextureToRelease); } } })
500     Записывает в UpdatableTextures[Type] значение nullptr
```

<a id="sym-1601920"></a>

## FCEFWebBrowserWindow::ReleaseTextures::__anon2aeabb690202

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 485 · function

```
FCEFWebBrowserWindow::ReleaseTextures::__anon2aeabb690202()
```

Лямбда AST · строки 485–497

```
484 Захват лямбды — [this, TextureToRelease]
486 Если (FSlateApplication::IsInitialized())
488   Если (bUsingAcceleratedPaint && RHIRenderHelper)
490     Вызывает RHIRenderHelper->ReleaseSlateUpdatableTexture(TextureToRelease)
492   Иначе
492     Если (FSlateRenderer* Renderer = FSlateApplication::Get().GetRenderer())
494       Вызывает Renderer->ReleaseUpdatableTexture(TextureToRelease)
```

<a id="sym-1601921"></a>

## FCEFWebBrowserWindow::CreateInitialTextures

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 505 · function

```
bool FCEFWebBrowserWindow::CreateInitialTextures()
```

AST · строки 505–569

```
507 Если (FSlateApplication::IsInitialized())
509   Если (FSlateRenderer* Renderer = FSlateApplication::Get().GetRenderer())
511     Если (Renderer->HasLostDevice())
513       Возвращает false
516     Если (bUsingAcceleratedPaint)
518       Если (FCEFWebBrowserWindowRHIHelper::BUseSupportedRHIRenderer() && !RHIRenderHelper)
520         Вызывает RHIRenderHelper.Reset(new FCEFWebBrowserWindowRHIHelper)
523         Записывает в UpdatableTextures[PET_VIEW] значение RHIRenderHelper->CreateSlateUpdatableTexture({ 1, 1 })
524         Записывает в UpdatableTextures[PET_POPUP] значение RHIRenderHelper->CreateSlateUpdatableTexture({ 1, 1 })
526         Возвращает true
529       Возвращает false
534     Объявляет — TArray<uint8> RawData;
535     Вызывает RawData.AddZeroed(4)
536     Записывает в UpdatableTextures[PET_VIEW] значение Renderer->CreateUpdatableTexture(1, 1)
538     Если (Renderer->HasLostDevice())
540       Возвращает false
543     Вызывает UpdatableTextures[PET_VIEW]->UpdateTextureThreadSafeRaw(1, 1, RawData.GetData())
545     Если (Renderer->HasLostDevice())
547       Возвращает false
550     Записывает в UpdatableTextures[PET_POPUP] значение Renderer->CreateUpdatableTexture(1, 1)
552     Если (Renderer->HasLostDevice())
554       Возвращает false
557     Вызывает UpdatableTextures[PET_POPUP]->UpdateTextureThreadSafeRaw(1, 1, RawData.GetData())
559     Если (Renderer->HasLostDevice())
561       Возвращает false
564     Возвращает true
568 Возвращает false
```

<a id="sym-1601922"></a>

## FCEFWebBrowserWindow::~FCEFWebBrowserWindow

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 571 · function

```
FCEFWebBrowserWindow::~FCEFWebBrowserWindow()
```

AST · строки 571–588

```
573 Вызывает WebBrowserHandler->OnCreateWindow().Unbind()
574 Вызывает WebBrowserHandler->OnBeforePopup().Unbind()
575 Вызывает WebBrowserHandler->OnBeforeResourceLoad().Unbind()
576 Вызывает WebBrowserHandler->OnResourceLoadComplete().Unbind()
577 Вызывает WebBrowserHandler->OnConsoleMessage().Unbind()
578 Если (IsValid())
580   Вызывает CloseBrowser(true, false)
583 Вызывает ReleaseTextures()
585 Вызывает BufferedVideo.Reset()
587 Вызывает UE_LOGF(LogWebBrowser, Log, "Deleting browser for Url=%ls.", *CurrentUrl)
```

<a id="sym-1601923"></a>

## FCEFWebBrowserWindow::LoadURL

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 590 · function

```
void FCEFWebBrowserWindow::LoadURL(FString NewURL)
```

AST · строки 590–593

```
592 Вызывает RequestNavigationInternal(NewURL, FString())
```

<a id="sym-1601924"></a>

## FCEFWebBrowserWindow::LoadString

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 595 · function

```
void FCEFWebBrowserWindow::LoadString(FString Contents,FString DummyURL)
```

Передаёт управление RequestNavigationInternal с аргументами DummyURL, Contents. Сам вызов записан как отдельная инструкция.

AST · строки 595–598

```
597 Вызывает RequestNavigationInternal(DummyURL, Contents)
```

<a id="sym-1601925"></a>

## FCEFWebBrowserWindow::CreateWidget

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 600 · function

```
TSharedRef<SViewport> FCEFWebBrowserWindow::CreateWidget()
```

AST · строки 600–613

```
602 Объявляет — TSharedRef<SViewport> BrowserWidgetRef = SNew(SViewport) .EnableGammaCorrection(false) .EnableBlending(bUseTransparency) .IgnoreTextureAlpha(!bUseTransparency);
608 Ветка препроцессора — #if !PLATFORM_LINUX
609   Вызывает Ime->CacheBrowserSlateInfo(BrowserWidgetRef)
612 Возвращает BrowserWidgetRef
```

<a id="sym-1601926"></a>

## FCEFWebBrowserWindow::BlockInputInDirectHwndMode

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 615 · function

```
bool FCEFWebBrowserWindow::BlockInputInDirectHwndMode() const
```

AST · строки 615–624

```
617 Ветка препроцессора — #if PLATFORM_WINDOWS
618   Возвращает bInDirectHwndMode
619   Ветка препроцессора — #elif PLATFORM_MAC
620     Возвращает bInDirectHwndMode
621     Ветка препроцессора — #else
622       Возвращает false
```

<a id="sym-1601927"></a>

## FCEFWebBrowserWindow::SetViewportSize

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 626 · function

```
void FCEFWebBrowserWindow::SetViewportSize(FIntPoint WindowSize,FIntPoint WindowPos)
```

AST с фрагментами · строки 626–720

```
629 Если (!bIsDisabled)
631   Вызывает SetIsHidden(false)
633 Записывает в bTickedLastFrame значение true
635 Объявляет — float WindowDPIScaleFactor = 1.0f;
636 Если (TSharedPtr<SWindow> ParentWindowPtr = ParentWindow.Pin())
638   Записывает в WindowDPIScaleFactor значение ParentWindowPtr->GetNativeWindow()->GetDPIScaleFactor()
641 Записывает в ViewportPos значение WindowPos
644 Если ((WindowSize.X > 0 && WindowSize.Y > 0 && ViewportSize != WindowSize) || WindowDPIScaleFactor != ViewportDPIScaleFactor)
646   Записывает в ViewportSize значение WindowSize
647   Записывает в ViewportDPIScaleFactor значение WindowDPIScaleFactor
648   Объявляет — FIntPoint WindowSizeScaled = (FVector2D(WindowSize) * WindowDPIScaleFactor).IntPoint();
650   Если (IsValid() && WindowSizeScaled.X > 0 && WindowSizeScaled.Y > 0)
652     Ветка препроцессора — #if PLATFORM_WINDOWS
653       Объявляет — HWND NativeHandle = InternalCefBrowser->GetHost()->GetWindowHandle();
654       Если (NativeHandle)
656         Объявляет — HWND Parent = ::GetParent(NativeHandle);
658         Объявляет — RECT ParentRect = { 0, 0, 0, 0 };
659         Если (Parent)
661           Вызывает ::GetWindowRect(Parent, &ParentRect)
664         Вызывает ::SetWindowPos(NativeHandle, 0, WindowPos.X - ParentRect.left, WindowPos.Y - ParentRect.top, WindowSizeScaled.X, WindowSizeScaled.Y, 0)
666       Ветка препроцессора — #elif PLATFORM_MAC
667         Объявляет — CefWindowHandle NativeWindowHandle = InternalCefBrowser->GetHost()->GetWindowHandle();
668         Если (NativeWindowHandle)
670           Объявляет — NSView* browserView = CAST_CEF_WINDOW_HANDLE_TO_NSVIEW(NativeWindowHandle);
671           Если (TSharedPtr<SWindow> ParentWindowPtr = ParentWindow.Pin())
673             Объявляет — NSWindow* parentWindow = (NSWindow*)ParentWindowPtr->GetNativeWindow()->GetOSWindowHandle();
675             Объявляет — const FVector2D CocoaPosition = FMacApplication::ConvertSlatePositionToCocoa(WindowPos.X, WindowPos.Y);
676             Объявляет — NSRect parentFrame = [parentWindow frame];
677             Объявляет — NSRect Rect = NSMakeRect(CocoaPosition.X - parentFrame.origin.x, (CocoaPosition.Y - parentFrame.origin.y) - WindowSize.Y, FMath::Max(WindowSize.X, 1), FMath::Max(WindowSize.Y, 1));
678             Операция — Rect
684     Вызывает RequestCefResize()
688     Если (bUsingAcceleratedPaint && RHIRenderHelper)
690       Записывает в UpdatableTextures[PET_VIEW] значение RHIRenderHelper->ResizeSlateUpdatableTexture(UpdatableTextures[PET_VIEW], WindowSizeScaled)
692     Иначе
692       Если (CapturedCefFrame.IsValid() && !CapturedCefFrame->IsEmpty() && NumFramesSinceViewportResize < 10)
694         Объявляет — FSlateRenderer* Renderer = GetRenderer();
695         Если (!Renderer)
697           Завершает вызов без значения
700         Объявляет — FSlateUpdatableTexture* ResizedTexture = Renderer->CreateUpdatableTexture(WindowSizeScaled.X, WindowSizeScaled.Y);
701         Вызывает HandleRenderingError()
702         Если (!ResizedTexture)
704           Завершает вызов без значения
708         Вызывает ResizedTexture->UpdateTextureThreadSafeWithTextureData(CapturedCefFrame->CreateSlateTextureData(WindowSizeScaled))
709         Вызывает HandleRenderingError()
711         Вызывает Renderer->ReleaseUpdatableTexture(UpdatableTextures[PET_VIEW])
712         Вызывает HandleRenderingError()
714         Записывает в UpdatableTextures[PET_VIEW] значение ResizedTexture
717     Записывает в NumFramesSinceViewportResize значение 0
```

<a id="sym-1601928"></a>

## FCEFWebBrowserWindow::GetTexture

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 722 · function

```
FSlateShaderResource * FCEFWebBrowserWindow::GetTexture(bool bIsPopup)
```

AST · строки 722–729

```
724 Если (UpdatableTextures[bIsPopup? PET_POPUP : PET_VIEW] != nullptr)
726   Возвращает UpdatableTextures[bIsPopup? PET_POPUP : PET_VIEW]->GetSlateResource()
728 Возвращает nullptr
```

<a id="sym-1601929"></a>

## FCEFWebBrowserWindow::IsValid

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 731 · function

```
bool FCEFWebBrowserWindow::IsValid() const
```

AST · строки 731–734

```
733 Возвращает InternalCefBrowser.get() != nullptr
```

<a id="sym-1601930"></a>

## FCEFWebBrowserWindow::IsInitialized

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 736 · function

```
bool FCEFWebBrowserWindow::IsInitialized() const
```

AST · строки 736–739

```
738 Возвращает bIsInitialized
```

<a id="sym-1601931"></a>

## FCEFWebBrowserWindow::IsClosing

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 741 · function

```
bool FCEFWebBrowserWindow::IsClosing() const
```

AST · строки 741–744

```
743 Возвращает bIsClosing
```

<a id="sym-1601932"></a>

## FCEFWebBrowserWindow::GetDocumentLoadingState

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 746 · function

```
EWebBrowserDocumentState FCEFWebBrowserWindow::GetDocumentLoadingState() const
```

AST · строки 746–749

```
748 Возвращает DocumentState
```

<a id="sym-1601933"></a>

## FCEFWebBrowserWindow::GetTitle

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 751 · function

```
FString FCEFWebBrowserWindow::GetTitle() const
```

AST · строки 751–754

```
753 Возвращает Title
```

<a id="sym-1601934"></a>

## FCEFWebBrowserWindow::GetUrl

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 756 · function

```
FString FCEFWebBrowserWindow::GetUrl() const
```

AST · строки 756–769

```
758 Если (InternalCefBrowser != nullptr)
760   Объявляет — CefRefPtr<CefFrame> MainFrame = InternalCefBrowser->GetMainFrame();
762   Если (MainFrame != nullptr)
764     Возвращает CurrentUrl
768 Возвращает FString()
```

<a id="sym-1601935"></a>

## FCEFWebBrowserWindow::GetSource

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 771 · function

```
void FCEFWebBrowserWindow::GetSource(TFunction<void (const FString &)> Callback) const
```

AST · строки 771–781

```
773 Если (IsValid())
775   Вызывает InternalCefBrowser->GetMainFrame()->GetSource(new FWebBrowserClosureVisitor(Callback))
777 Иначе
779   Вызывает Callback(FString())
```

<a id="sym-1601936"></a>

## FCEFWebBrowserWindow::PopulateCefKeyEvent

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 783 · function

```
void FCEFWebBrowserWindow::PopulateCefKeyEvent(const FKeyEvent & InKeyEvent,CefKeyEvent & OutKeyEvent)
```

AST с фрагментами · строки 783–1190

```
785 Ветка препроцессора — #if PLATFORM_MAC
786   Записывает в OutKeyEvent.native_key_code значение InKeyEvent.GetKeyCode()
788   Объявляет — FKey Key = InKeyEvent.GetKey();
789   Если (Key == EKeys::BackSpace)
791     Записывает в OutKeyEvent.unmodified_character значение kBackspaceCharCode
793   Иначе
793     Если (Key == EKeys::Tab)
795       Записывает в OutKeyEvent.unmodified_character значение kTabCharCode
797     Иначе
797       Если (Key == EKeys::Enter)
799         Записывает в OutKeyEvent.unmodified_character значение kReturnCharCode
801       Иначе
801         Если (Key == EKeys::Pause)
803           Записывает в OutKeyEvent.unmodified_character значение NSPauseFunctionKey
805         Иначе
805           Если (Key == EKeys::Escape)
807             Записывает в OutKeyEvent.unmodified_character значение kEscapeCharCode
809           Иначе
809             Если (Key == EKeys::PageUp)
811               Записывает в OutKeyEvent.unmodified_character значение NSPageUpFunctionKey
813             Иначе
813               Если (Key == EKeys::PageDown)
815                 Записывает в OutKeyEvent.unmodified_character значение NSPageDownFunctionKey
817               Иначе
817                 Если (Key == EKeys::End)
819                   Записывает в OutKeyEvent.unmodified_character значение NSEndFunctionKey
821                 Иначе
821                   Если (Key == EKeys::Home)
823                     Записывает в OutKeyEvent.unmodified_character значение NSHomeFunctionKey
825                   Иначе
825                     Если (Key == EKeys::Left)
827                       Записывает в OutKeyEvent.unmodified_character значение NSLeftArrowFunctionKey
829                     Иначе
829                       Если (Key == EKeys::Up)
831                         Записывает в OutKeyEvent.unmodified_character значение NSUpArrowFunctionKey
833                       Иначе
833                         Если (Key == EKeys::Right)
835                           Записывает в OutKeyEvent.unmodified_character значение NSRightArrowFunctionKey
837                         Иначе
837                           Если (Key == EKeys::Down)
839                             Записывает в OutKeyEvent.unmodified_character значение NSDownArrowFunctionKey
841                           Иначе
841                             Если (Key == EKeys::Insert)
843                               Записывает в OutKeyEvent.unmodified_character значение NSInsertFunctionKey
845                             Иначе
845                               Если (Key == EKeys::Delete)
847                                 Записывает в OutKeyEvent.unmodified_character значение kDeleteCharCode
849                               Иначе
849                                 Если (Key == EKeys::F1)
851                                   Записывает в OutKeyEvent.unmodified_character значение NSF1FunctionKey
853                                 Иначе
853                                   Если (Key == EKeys::F2)
855                                     Записывает в OutKeyEvent.unmodified_character значение NSF2FunctionKey
857                                   Иначе
857                                     Если (Key == EKeys::F3)
859                                       Записывает в OutKeyEvent.unmodified_character значение NSF3FunctionKey
861                                     Иначе
861                                       Если (Key == EKeys::F4)
863                                         Записывает в OutKeyEvent.unmodified_character значение NSF4FunctionKey
865                                       Иначе
865                                         Если (Key == EKeys::F5)
867                                           Записывает в OutKeyEvent.unmodified_character значение NSF5FunctionKey
869                                         Иначе
869                                           Если (Key == EKeys::F6)
871                                             Записывает в OutKeyEvent.unmodified_character значение NSF6FunctionKey
873                                           Иначе
873                                             Если (Key == EKeys::F7)
875                                               Записывает в OutKeyEvent.unmodified_character значение NSF7FunctionKey
877                                             Иначе
877                                               Если (Key == EKeys::F8)
879                                                 Записывает в OutKeyEvent.unmodified_character значение NSF8FunctionKey
881                                               Иначе
881                                                 Если (Key == EKeys::F9)
883                                                   Записывает в OutKeyEvent.unmodified_character значение NSF9FunctionKey
885                                                 Иначе
885                                                   Если (Key == EKeys::F10)
887                                                     Записывает в OutKeyEvent.unmodified_character значение NSF10FunctionKey
889                                                   Иначе
889                                                     Если (Key == EKeys::F11)
891                                                       Записывает в OutKeyEvent.unmodified_character значение NSF11FunctionKey
893                                                     Иначе
893                                                       Если (Key == EKeys::F12)
895                                                         Записывает в OutKeyEvent.unmodified_character значение NSF12FunctionKey
897                                                       Иначе
897                                                         Если (Key == EKeys::CapsLock)
899                                                           Записывает в OutKeyEvent.unmodified_character значение 0
900                                                           Записывает в OutKeyEvent.native_key_code значение kVK_CapsLock
902                                                         Иначе
902                                                           Если (Key.IsModifierKey())
905                                                             Записывает в OutKeyEvent.unmodified_character значение 0
908                                                             Если (Key == EKeys::LeftCommand)
910                                                               Записывает в OutKeyEvent.native_key_code значение kVK_Command
912                                                             Иначе
912                                                               Если (Key == EKeys::LeftShift)
914                                                                 Записывает в OutKeyEvent.native_key_code значение kVK_Shift
916                                                               Иначе
916                                                                 Если (Key == EKeys::LeftAlt)
918                                                                   Записывает в OutKeyEvent.native_key_code значение kVK_Option
920                                                                 Иначе
920                                                                   Если (Key == EKeys::LeftControl)
922                                                                     Записывает в OutKeyEvent.native_key_code значение kVK_Control
924                                                                   Иначе
924                                                                     Если (Key == EKeys::RightCommand)
927                                                                       Записывает в OutKeyEvent.native_key_code значение kVK_Command-1
929                                                                     Иначе
929                                                                       Если (Key == EKeys::RightShift)
931                                                                         Записывает в OutKeyEvent.native_key_code значение kVK_RightShift
933                                                                       Иначе
933                                                                         Если (Key == EKeys::RightAlt)
935                                                                           Записывает в OutKeyEvent.native_key_code значение kVK_RightOption
937                                                                         Иначе
937                                                                           Если (Key == EKeys::RightControl)
939                                                                             Записывает в OutKeyEvent.native_key_code значение kVK_RightControl
942                                                           Иначе
944                                                             Записывает в OutKeyEvent.unmodified_character значение InKeyEvent.GetCharacter()
946   Записывает в OutKeyEvent.character значение OutKeyEvent.unmodified_character
948   Ветка препроцессора — #elif PLATFORM_LINUX
949     Записывает в OutKeyEvent.native_key_code значение InKeyEvent.GetKeyCode()
950     Объявляет — FKey Key = InKeyEvent.GetKey();
952     Операция — #define LETTER_KEY_MACRO(val, vkey) else if (Key == EKeys::val) \ { \ OutKeyEvent.unmodified_character = InKeyEvent.GetCharacter(); \ OutKeyEvent.windows_key_code = vkey; \ } \
958     Если (Key == EKeys::BackSpace)
960       Записывает в OutKeyEvent.windows_key_code значение VKEY_BACK
962     Иначе
962       Если (Key == EKeys::Tab)
964         Записывает в OutKeyEvent.windows_key_code значение VKEY_TAB
966       Иначе
966         Если (Key == EKeys::Enter)
968           Записывает в OutKeyEvent.windows_key_code значение VKEY_RETURN
970         Иначе
970           Если (Key == EKeys::Pause)
972             Записывает в OutKeyEvent.windows_key_code значение VKEY_PAUSE
974           Иначе
974             Если (Key == EKeys::Escape)
976               Записывает в OutKeyEvent.windows_key_code значение VKEY_ESCAPE
978             Иначе
978               Если (Key == EKeys::PageUp)
980                 Записывает в OutKeyEvent.windows_key_code значение VKEY_PRIOR
982               Иначе
982                 Если (Key == EKeys::PageDown)
984                   Записывает в OutKeyEvent.windows_key_code значение VKEY_NEXT
986                 Иначе
986                   Если (Key == EKeys::End)
988                     Записывает в OutKeyEvent.windows_key_code значение VKEY_END
990                   Иначе
990                     Если (Key == EKeys::Home)
992                       Записывает в OutKeyEvent.windows_key_code значение VKEY_HOME
994                     Иначе
994                       Если (Key == EKeys::Left)
996                         Записывает в OutKeyEvent.windows_key_code значение VKEY_LEFT
998                       Иначе
998                         Если (Key == EKeys::Up)
1000                           Записывает в OutKeyEvent.windows_key_code значение VKEY_UP
1002                         Иначе
1002                           Если (Key == EKeys::Right)
1004                             Записывает в OutKeyEvent.windows_key_code значение VKEY_RIGHT
1006                           Иначе
1006                             Если (Key == EKeys::Down)
1008                               Записывает в OutKeyEvent.windows_key_code значение VKEY_DOWN
1010                             Иначе
1010                               Если (Key == EKeys::Insert)
1012                                 Записывает в OutKeyEvent.windows_key_code значение VKEY_INSERT
1014                               Иначе
1014                                 Если (Key == EKeys::Delete)
1016                                   Записывает в OutKeyEvent.windows_key_code значение VKEY_DELETE
1018                                 Иначе
1018                                   Если (Key == EKeys::F1)
1020                                     Записывает в OutKeyEvent.windows_key_code значение VKEY_F1
1022                                   Иначе
1022                                     Если (Key == EKeys::F2)
1024                                       Записывает в OutKeyEvent.windows_key_code значение VKEY_F2
1026                                     Иначе
1026                                       Если (Key == EKeys::F3)
1028                                         Записывает в OutKeyEvent.windows_key_code значение VKEY_F3
1030                                       Иначе
1030                                         Если (Key == EKeys::F4)
1032                                           Записывает в OutKeyEvent.windows_key_code значение VKEY_F4
1034                                         Иначе
1034                                           Если (Key == EKeys::F5)
1036                                             Записывает в OutKeyEvent.windows_key_code значение VKEY_F5
1038                                           Иначе
1038                                             Если (Key == EKeys::F6)
1040                                               Записывает в OutKeyEvent.windows_key_code значение VKEY_F6
1042                                             Иначе
1042                                               Если (Key == EKeys::F7)
1044                                                 Записывает в OutKeyEvent.windows_key_code значение VKEY_F7
1046                                               Иначе
1046                                                 Если (Key == EKeys::F8)
1048                                                   Записывает в OutKeyEvent.windows_key_code значение VKEY_F8
1050                                                 Иначе
1050                                                   Если (Key == EKeys::F9)
1052                                                     Записывает в OutKeyEvent.windows_key_code значение VKEY_F9
1054                                                   Иначе
1054                                                     Если (Key == EKeys::F10)
1056                                                       Записывает в OutKeyEvent.windows_key_code значение VKEY_F10
1058                                                     Иначе
1058                                                       Если (Key == EKeys::F11)
1060                                                         Записывает в OutKeyEvent.windows_key_code значение VKEY_F11
1062                                                       Иначе
1062                                                         Если (Key == EKeys::F12)
1064                                                           Записывает в OutKeyEvent.windows_key_code значение VKEY_F12
1066                                                         Иначе
1066                                                           Если (Key == EKeys::CapsLock)
1068                                                             Записывает в OutKeyEvent.windows_key_code значение VKEY_CAPITAL
1070                                                           Иначе
1070                                                             Если (Key == EKeys::LeftCommand)
1072                                                               Записывает в OutKeyEvent.windows_key_code значение VKEY_MENU
1074                                                             Иначе
1074                                                               Если (Key == EKeys::LeftShift)
1076                                                                 Записывает в OutKeyEvent.windows_key_code значение VKEY_SHIFT
1078                                                               Иначе
1078                                                                 Если (Key == EKeys::LeftAlt)
1080                                                                   Записывает в OutKeyEvent.windows_key_code значение VKEY_MENU
1082                                                                 Иначе
1082                                                                   Если (Key == EKeys::LeftControl)
1084                                                                     Записывает в OutKeyEvent.windows_key_code значение VKEY_CONTROL
1086                                                                   Иначе
1086                                                                     Если (Key == EKeys::RightCommand)
1088                                                                       Записывает в OutKeyEvent.windows_key_code значение VKEY_MENU
1090                                                                     Иначе
1090                                                                       Если (Key == EKeys::RightShift)
1092                                                                         Записывает в OutKeyEvent.windows_key_code значение VKEY_SHIFT
1094                                                                       Иначе
1094                                                                         Если (Key == EKeys::RightAlt)
1096                                                                           Записывает в OutKeyEvent.windows_key_code значение VKEY_MENU
1098                                                                         Иначе
1098                                                                           Если (Key == EKeys::RightControl)
1100                                                                             Записывает в OutKeyEvent.windows_key_code значение VKEY_CONTROL
1102                                                                           Иначе
1102                                                                             Если (Key == EKeys::NumPadOne)
1104                                                                               Записывает в OutKeyEvent.windows_key_code значение VKEY_NUMPAD1
1106                                                                             Иначе
1106                                                                               Если (Key == EKeys::NumPadTwo)
1108                                                                                 Записывает в OutKeyEvent.windows_key_code значение VKEY_NUMPAD2
1110                                                                               Иначе
1110                                                                                 Если (Key == EKeys::NumPadThree)
1112                                                                                   Записывает в OutKeyEvent.windows_key_code значение VKEY_NUMPAD3
1114                                                                                 Иначе
1114                                                                                   Если (Key == EKeys::NumPadFour)
1116                                                                                     Записывает в OutKeyEvent.windows_key_code значение VKEY_NUMPAD4
1118                                                                                   Иначе
1118                                                                                     Если (Key == EKeys::NumPadFive)
1120                                                                                       Записывает в OutKeyEvent.windows_key_code значение VKEY_NUMPAD5
1122                                                                                     Иначе
1122                                                                                       Если (Key == EKeys::NumPadSix)
1124                                                                                         Записывает в OutKeyEvent.windows_key_code значение VKEY_NUMPAD6
1126                                                                                       Иначе
1126                                                                                         Если (Key == EKeys::NumPadSeven)
1128                                                                                           Записывает в OutKeyEvent.windows_key_code значение VKEY_NUMPAD7
1130                                                                                         Иначе
1130                                                                                           Если (Key == EKeys::NumPadEight)
1132                                                                                             Записывает в OutKeyEvent.windows_key_code значение VKEY_NUMPAD8
1134                                                                                           Иначе
1134                                                                                             Если (Key == EKeys::NumPadNine)
1136                                                                                               Записывает в OutKeyEvent.windows_key_code значение VKEY_NUMPAD9
1138                                                                                             Иначе
1138                                                                                               Если (Key == EKeys::NumPadZero)
1140                                                                                                 Записывает в OutKeyEvent.windows_key_code значение VKEY_NUMPAD0
1142     Вызывает LETTER_KEY_MACRO( A, VKEY_A)
1143     Вызывает LETTER_KEY_MACRO( B, VKEY_B)
1144     Вызывает LETTER_KEY_MACRO( C, VKEY_C)
1145     Вызывает LETTER_KEY_MACRO( D, VKEY_D)
1146     Вызывает LETTER_KEY_MACRO( E, VKEY_E)
1147     Вызывает LETTER_KEY_MACRO( F, VKEY_F)
1148     Вызывает LETTER_KEY_MACRO( G, VKEY_G)
1149     Вызывает LETTER_KEY_MACRO( H, VKEY_H)
1150     Вызывает LETTER_KEY_MACRO( I, VKEY_I)
1151     Вызывает LETTER_KEY_MACRO( J, VKEY_J)
1152     Вызывает LETTER_KEY_MACRO( K, VKEY_K)
1153     Вызывает LETTER_KEY_MACRO( L, VKEY_L)
1154     Вызывает LETTER_KEY_MACRO( M, VKEY_M)
1155     Вызывает LETTER_KEY_MACRO( N, VKEY_N)
1156     Вызывает LETTER_KEY_MACRO( O, VKEY_O)
1157     Вызывает LETTER_KEY_MACRO( P, VKEY_P)
1158     Вызывает LETTER_KEY_MACRO( Q, VKEY_Q)
1159     Вызывает LETTER_KEY_MACRO( R, VKEY_R)
1160     Вызывает LETTER_KEY_MACRO( S, VKEY_S)
1161     Вызывает LETTER_KEY_MACRO( T, VKEY_T)
1162     Вызывает LETTER_KEY_MACRO( U, VKEY_U)
1163     Вызывает LETTER_KEY_MACRO( V, VKEY_V)
1164     Вызывает LETTER_KEY_MACRO( W, VKEY_W)
1165     Вызывает LETTER_KEY_MACRO( X, VKEY_X)
1166     Вызывает LETTER_KEY_MACRO( Y, VKEY_Y)
1167     Вызывает LETTER_KEY_MACRO( Z, VKEY_Z)
1168     Вызывает LETTER_KEY_MACRO( Zero, VKEY_0)
1169     Вызывает LETTER_KEY_MACRO( One, VKEY_1)
1170     Вызывает LETTER_KEY_MACRO( Two, VKEY_2)
1171     Вызывает LETTER_KEY_MACRO( Three, VKEY_3)
1172     Вызывает LETTER_KEY_MACRO( Four, VKEY_4)
1173     Вызывает LETTER_KEY_MACRO( Five, VKEY_5)
1174     Вызывает LETTER_KEY_MACRO( Six, VKEY_6)
1175     Вызывает LETTER_KEY_MACRO( Seven, VKEY_7)
1176     Вызывает LETTER_KEY_MACRO( Eight, VKEY_8)
1177     Вызывает LETTER_KEY_MACRO( Nine, VKEY_9)
1178     Операция — else { OutKeyEvent.unmodified_character = InKeyEvent.GetCharacter()
1181     Записывает в OutKeyEvent.windows_key_code значение VKEY_UNKNOWN
1182     Фрагмент с неоднозначным синтаксисом — }
1183     Ветка препроцессора — #else
1184       Записывает в OutKeyEvent.windows_key_code значение InKeyEvent.GetKeyCode()
1187 Записывает в OutKeyEvent.modifiers значение GetCefKeyboardModifiers(InKeyEvent)
```

<a id="sym-1601937"></a>

## FilterSystemKeyChord

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 1193 · function

```
bool FilterSystemKeyChord(const FKeyEvent & InKeyEvent)
```

AST · строки 1193–1209

```
1195 Если (InKeyEvent.IsControlDown())
1198   Если (InKeyEvent.GetKey() == EKeys::Tilde)
1200     Возвращает true
1203   Если (InKeyEvent.GetKey() == EKeys::H)
1205     Возвращает true
1208 Возвращает false
```

<a id="sym-1601938"></a>

## FCEFWebBrowserWindow::OnKeyDown

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 1212 · function

```
bool FCEFWebBrowserWindow::OnKeyDown(const FKeyEvent & InKeyEvent)
```

AST · строки 1212–1230

```
1214 Если (IsValid() && !BlockInputInDirectHwndMode() && !bIgnoreKeyDownEvent)
1216   Ветка препроцессора — #if PLATFORM_MAC
1217     Если (FilterSystemKeyChord(InKeyEvent))
1219       Возвращает false
1222   Записывает в PreviousKeyDownEvent значение InKeyEvent
1223   Объявляет — CefKeyEvent KeyEvent;
1224   Вызывает PopulateCefKeyEvent(InKeyEvent, KeyEvent)
1225   Записывает в KeyEvent.type значение KEYEVENT_RAWKEYDOWN
1226   Вызывает InternalCefBrowser->GetHost()->SendKeyEvent(KeyEvent)
1227   Возвращает true
1229 Возвращает false
```

<a id="sym-1601939"></a>

## FCEFWebBrowserWindow::OnKeyUp

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 1232 · function

```
bool FCEFWebBrowserWindow::OnKeyUp(const FKeyEvent & InKeyEvent)
```

AST · строки 1232–1250

```
1234 Если (IsValid() && !BlockInputInDirectHwndMode() && !bIgnoreKeyUpEvent)
1236   Ветка препроцессора — #if PLATFORM_MAC
1237     Если (FilterSystemKeyChord(InKeyEvent))
1239       Возвращает false
1242   Записывает в PreviousKeyUpEvent значение InKeyEvent
1243   Объявляет — CefKeyEvent KeyEvent;
1244   Вызывает PopulateCefKeyEvent(InKeyEvent, KeyEvent)
1245   Записывает в KeyEvent.type значение KEYEVENT_KEYUP
1246   Вызывает InternalCefBrowser->GetHost()->SendKeyEvent(KeyEvent)
1247   Возвращает true
1249 Возвращает false
```

<a id="sym-1601940"></a>

## FCEFWebBrowserWindow::OnKeyChar

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 1252 · function

```
bool FCEFWebBrowserWindow::OnKeyChar(const FCharacterEvent & InCharacterEvent)
```

AST · строки 1252–1287

```
1254 Если (IsValid() && !BlockInputInDirectHwndMode() && !bIgnoreCharacterEvent)
1256   Записывает в PreviousCharacterEvent значение InCharacterEvent
1257   Объявляет — CefKeyEvent KeyEvent;
1258   Ветка препроцессора — #if PLATFORM_MAC || PLATFORM_LINUX
1259     Записывает в KeyEvent.character значение InCharacterEvent.GetCharacter()
1260     Записывает в KeyEvent.windows_key_code значение InCharacterEvent.GetCharacter()
1261     Ветка препроцессора — #else
1262       Записывает в KeyEvent.windows_key_code значение InCharacterEvent.GetCharacter()
1264   Записывает в KeyEvent.type значение KEYEVENT_CHAR
1265   Записывает в KeyEvent.modifiers значение GetCefInputModifiers(InCharacterEvent)
1266   Ветка препроцессора — #if PLATFORM_WINDOWS
1267     Если (InCharacterEvent.IsAltDown() && InCharacterEvent.IsControlDown())
1273       Объявляет — HKL CurrentKBLayout = ::GetKeyboardLayout(0);
1274       Объявляет — SHORT ScanResult = ::VkKeyScanExW(InCharacterEvent.GetCharacter(), CurrentKBLayout);
1275       Если (((ScanResult >> 8) & 0xFF) == (2 | 4))
1278         Обновляет KeyEvent.modifiers операцией &= с ~(EVENTFLAG_CONTROL_DOWN | EVENTFLAG_ALT_DOWN)
1279         Обновляет KeyEvent.modifiers операцией |= с EVENTFLAG_ALTGR_DOWN
1283   Вызывает InternalCefBrowser->GetHost()->SendKeyEvent(KeyEvent)
1284   Возвращает true
1286 Возвращает false
```

<a id="sym-1601941"></a>

## FCEFWebBrowserWindow::SlateModifiersFromCefModifiers

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 1289 · function

```
FModifierKeysState FCEFWebBrowserWindow::SlateModifiersFromCefModifiers(const CefKeyEvent & CefEvent)
```

AST · строки 1289–1300

```
1291 Возвращает FModifierKeysState((CefEvent.modifiers & EVENTFLAG_SHIFT_DOWN) != 0, (CefEvent.modifiers & EVENTFLAG_SHIFT_DOWN) != 0, (CefEvent.modifiers & EVENTFLAG_CONTROL_DOWN) != 0, (CefEvent.modifiers & EVENTFLAG_CONTROL_DOWN) != 0, (CefEvent.modifiers & EVENTFLAG_ALT_DOWN) != 0, (CefEvent.modifiers & EVENTFLAG_ALT_DOWN) != 0, (CefEvent.modifiers & EVENTFLAG_COMMAND_DOWN) != 0, (CefEvent.modifiers & EVENTFLAG_COMMAND_DOWN) != 0, (CefEvent.modifiers & EVENTFLAG_CAPS_LOCK_ON) != 0)
```

<a id="sym-1601942"></a>

## FCEFWebBrowserWindow::OnUnhandledKeyEvent

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 1308 · function

```
bool FCEFWebBrowserWindow::OnUnhandledKeyEvent(const CefKeyEvent & CefEvent)
```

AST · строки 1308–1403

```
1310 Объявляет — bool bWasHandled = false;
1311 Если (IsValid())
1313   Объявляет — CefWindowHandle NativeHandle = InternalCefBrowser->GetHost()->GetWindowHandle();
1315   Выбор ветви — switch (CefEvent.type)
1317     Ветка KEYEVENT_RAWKEYDOWN
1318     Ветка KEYEVENT_KEYDOWN
1319       Если (PreviousKeyDownEvent.IsSet())
1321         Записывает в bWasHandled значение OnUnhandledKeyDown().IsBound() && OnUnhandledKeyDown().Execute(PreviousKeyDownEvent.GetValue())
1322         Если (!bWasHandled && FSlateApplication::IsInitialized())
1325           Записывает в bIgnoreKeyDownEvent значение true
1326           Записывает в bWasHandled значение FSlateApplication::Get().ProcessKeyDownEvent(PreviousKeyDownEvent.GetValue())
1327           Записывает в bIgnoreKeyDownEvent значение false
1329         Вызывает PreviousKeyDownEvent.Reset()
1331       Иначе
1331         Если (NativeHandle && FSlateApplication::IsInitialized())
1333           Объявляет — FKey const Key = FInputKeyManager::Get().GetKeyFromCodes(CefEvent.windows_key_code, 0);
1335           Если (Key.IsValid())
1337             Объявляет — FKeyEvent KeyEvent(Key, SlateModifiersFromCefModifiers(CefEvent), FSlateApplication::Get().GetUserIndexForKeyboard(), false, 0, CefEvent.windows_key_code);
1339             Записывает в bIgnoreKeyDownEvent значение true
1340             Записывает в bWasHandled значение FSlateApplication::Get().ProcessKeyDownEvent(KeyEvent)
1341             Записывает в bIgnoreKeyDownEvent значение false
1344       Выходит из ближайшего цикла или switch — break;
1345     Ветка KEYEVENT_KEYUP
1346       Если (PreviousKeyUpEvent.IsSet())
1348         Записывает в bWasHandled значение OnUnhandledKeyUp().IsBound() && OnUnhandledKeyUp().Execute(PreviousKeyUpEvent.GetValue())
1349         Если (!bWasHandled && FSlateApplication::IsInitialized())
1352           Записывает в bIgnoreKeyUpEvent значение true
1353           Записывает в bWasHandled значение FSlateApplication::Get().ProcessKeyUpEvent(PreviousKeyUpEvent.GetValue())
1354           Записывает в bIgnoreKeyUpEvent значение false
1356         Вызывает PreviousKeyUpEvent.Reset()
1358       Иначе
1358         Если (NativeHandle && FSlateApplication::IsInitialized())
1360           Объявляет — FKey const Key = FInputKeyManager::Get().GetKeyFromCodes(CefEvent.windows_key_code, 0);
1361           Объявляет — FKeyEvent KeyEvent(Key, SlateModifiersFromCefModifiers(CefEvent), FSlateApplication::Get().GetUserIndexForKeyboard(), false, 0, CefEvent.windows_key_code);
1363           Записывает в bIgnoreKeyUpEvent значение true
1364           Записывает в bWasHandled значение FSlateApplication::Get().ProcessKeyUpEvent(KeyEvent)
1365           Записывает в bIgnoreKeyUpEvent значение false
1368       Выходит из ближайшего цикла или switch — break;
1369     Ветка KEYEVENT_CHAR
1370       Если (PreviousCharacterEvent.IsSet())
1372         Записывает в bWasHandled значение OnUnhandledKeyChar().IsBound() && OnUnhandledKeyChar().Execute(PreviousCharacterEvent.GetValue())
1373         Если (!bWasHandled && FSlateApplication::IsInitialized())
1376           Записывает в bIgnoreCharacterEvent значение true
1377           Записывает в bWasHandled значение FSlateApplication::Get().ProcessKeyCharEvent(PreviousCharacterEvent.GetValue())
1378           Записывает в bIgnoreCharacterEvent значение false
1380         Вызывает PreviousCharacterEvent.Reset()
1382       Иначе
1382         Если (NativeHandle && FSlateApplication::IsInitialized())
1384           Объявляет — FCharacterEvent CharacterEvent(CefEvent.character, SlateModifiersFromCefModifiers(CefEvent), FSlateApplication::Get().GetUserIndexForKeyboard(), false);
1386           Записывает в bIgnoreCharacterEvent значение true
1387           Записывает в bWasHandled значение FSlateApplication::Get().ProcessKeyCharEvent(CharacterEvent)
1388           Записывает в bIgnoreCharacterEvent значение false
1390       Выходит из ближайшего цикла или switch — break;
1391     Ветка default
1392       Выходит из ближайшего цикла или switch — break;
1396 Ветка препроцессора — #if PLATFORM_MAC
1399   Возвращает true
1402 Возвращает bWasHandled
```

<a id="sym-1601943"></a>

## FCEFWebBrowserWindow::OnJSDialog

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 1405 · function

```
bool FCEFWebBrowserWindow::OnJSDialog(CefJSDialogHandler::JSDialogType DialogType,const CefString & MessageText,const CefString & DefaultPromptText,CefRefPtr<CefJSDialogCallback> Callback,bool & OutSuppressMessage)
```

AST · строки 1405–1441

```
1407 Объявляет — bool Retval = false;
1408 Если (OnShowDialog().IsBound())
1410   Объявляет — TSharedPtr<IWebBrowserDialog> Dialog(new FCEFWebBrowserDialog(DialogType, MessageText, DefaultPromptText, Callback));
1411   Объявляет — EWebBrowserDialogEventResponse EventResponse = OnShowDialog().Execute(TWeakPtr<IWebBrowserDialog>(Dialog));
1412   Выбор ветви — switch (EventResponse)
1414     Ветка EWebBrowserDialogEventResponse::Handled
1415       Записывает в Retval значение true
1416       Выходит из ближайшего цикла или switch — break;
1417     Ветка EWebBrowserDialogEventResponse::Continue
1418       Если (DialogType == JSDIALOGTYPE_ALERT)
1421         Записывает в OutSuppressMessage значение true
1422         Записывает в Retval значение false
1424       Иначе
1426         Вызывает Callback->Continue(true, DefaultPromptText)
1427         Записывает в Retval значение true
1429       Выходит из ближайшего цикла или switch — break;
1430     Ветка EWebBrowserDialogEventResponse::Ignore
1431       Записывает в OutSuppressMessage значение true
1432       Записывает в Retval значение false
1433       Выходит из ближайшего цикла или switch — break;
1434     Ветка EWebBrowserDialogEventResponse::Unhandled
1435     Ветка default
1436       Записывает в Retval значение false
1437       Выходит из ближайшего цикла или switch — break;
1440 Возвращает Retval
```

<a id="sym-1601944"></a>

## FCEFWebBrowserWindow::OnFileDialog

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 1443 · function

```
bool FCEFWebBrowserWindow::OnFileDialog(CefDialogHandler::FileDialogMode Mode,const CefString & DialogTitle,const CefString & DefaultFilePath,const std::vector<CefString> & AcceptFilters,const std::vector<CefString> & AcceptExtensions,const std::vector<CefString> & AcceptDescriptions,CefRefPtr<CefFileDialogCallback> Callback)
```

AST · строки 1443–1457

```
1445 Ветка препроцессора — #if WITH_EDITOR
1446   Возвращает false
1447   Ветка препроцессора — #else
1448     Объявляет — bool bAllowFileDialogsInClientBuilds = false;
1449     Вызывает GConfig->GetBool(TEXT("Browser"), TEXT("bAllowFileDialogsInClientBuilds"), bAllowFileDialogsInClientBuilds, GEngineIni)
1450     Если (!bAllowFileDialogsInClientBuilds)
1452       Вызывает UE_LOGF(LogWebBrowser, Warning, "FileDialogs are prevented by default in client builds. Set bAllowFileDialogsInClientBuilds=true under [Browser] in Engine.ini to enable.")
1453       Возвращает true
1455     Возвращает false
```

<a id="sym-1601945"></a>

## FCEFWebBrowserWindow::OnBeforeUnloadDialog

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 1459 · function

```
bool FCEFWebBrowserWindow::OnBeforeUnloadDialog(const CefString & MessageText,bool IsReload,CefRefPtr<CefJSDialogCallback> Callback)
```

AST · строки 1459–1486

```
1461 Объявляет — bool Retval = false;
1462 Если (OnShowDialog().IsBound())
1464   Объявляет — TSharedPtr<IWebBrowserDialog> Dialog(new FCEFWebBrowserDialog(MessageText, IsReload, Callback));
1465   Объявляет — EWebBrowserDialogEventResponse EventResponse = OnShowDialog().Execute(TWeakPtr<IWebBrowserDialog>(Dialog));
1466   Выбор ветви — switch (EventResponse)
1468     Ветка EWebBrowserDialogEventResponse::Handled
1469       Записывает в Retval значение true
1470       Выходит из ближайшего цикла или switch — break;
1471     Ветка EWebBrowserDialogEventResponse::Continue
1472       Вызывает Callback->Continue(true, CefString())
1473       Записывает в Retval значение true
1474       Выходит из ближайшего цикла или switch — break;
1475     Ветка EWebBrowserDialogEventResponse::Ignore
1476       Вызывает Callback->Continue(false, CefString())
1477       Записывает в Retval значение true
1478       Выходит из ближайшего цикла или switch — break;
1479     Ветка EWebBrowserDialogEventResponse::Unhandled
1480     Ветка default
1481       Записывает в Retval значение false
1482       Выходит из ближайшего цикла или switch — break;
1485 Возвращает Retval
```

<a id="sym-1601946"></a>

## FCEFWebBrowserWindow::OnResetDialogState

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 1488 · function

```
void FCEFWebBrowserWindow::OnResetDialogState()
```

AST · строки 1488–1491

```
1490 Вызывает OnDismissAllDialogs().ExecuteIfBound()
```

<a id="sym-1601947"></a>

## FCEFWebBrowserWindow::OnRenderProcessTerminated

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 1493 · function

```
void FCEFWebBrowserWindow::OnRenderProcessTerminated(CefRequestHandler::TerminationStatus Status)
```

AST · строки 1493–1503

```
1495 Если (bRecoverFromRenderProcessCrash)
1497   Записывает в bRecoverFromRenderProcessCrash значение false
1498   Вызывает NotifyDocumentError((int)ERR_FAILED)
1501 Записывает в bRecoverFromRenderProcessCrash значение true
1502 Вызывает Reload()
```

<a id="sym-1601948"></a>

## FCEFWebBrowserWindow::OnMouseButtonDown

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 1505 · function

```
FReply FCEFWebBrowserWindow::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent,bool bIsPopup)
```

AST · строки 1505–1533

```
1507 Объявляет — FReply Reply = FReply::Unhandled();
1508 Если (IsValid() && !BlockInputInDirectHwndMode())
1510   Объявляет — FKey Button = MouseEvent.GetEffectingButton();
1512   Объявляет — bool bIsCefSupportedButton = (Button == EKeys::LeftMouseButton || Button == EKeys::RightMouseButton || Button == EKeys::MiddleMouseButton);
1514   Если (bIsCefSupportedButton)
1516     Объявляет — CefBrowserHost::MouseButtonType Type = (Button == EKeys::LeftMouseButton ? MBT_LEFT : ( Button == EKeys::RightMouseButton ? MBT_RIGHT : MBT_MIDDLE));
1520     Объявляет — CefMouseEvent Event = GetCefMouseEvent(MyGeometry, MouseEvent, bIsPopup);
1523     Если (Type == MBT_LEFT && IsInDragRegion(FIntPoint(Event.x, Event.y)))
1525       Записывает в bDraggingWindow значение true
1528     Вызывает InternalCefBrowser->GetHost()->SendMouseClickEvent(Event, Type, false,1)
1529     Записывает в Reply значение FReply::Handled()
1532 Возвращает Reply
```

<a id="sym-1601949"></a>

## FCEFWebBrowserWindow::OnMouseButtonUp

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 1535 · function

```
FReply FCEFWebBrowserWindow::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent,bool bIsPopup)
```

AST · строки 1535–1579

```
1537 Объявляет — FReply Reply = FReply::Unhandled();
1538 Если (IsValid() && !BlockInputInDirectHwndMode())
1540   Объявляет — FKey Button = MouseEvent.GetEffectingButton();
1542   Объявляет — bool bIsCefSupportedButton = (Button == EKeys::LeftMouseButton || Button == EKeys::RightMouseButton || Button == EKeys::MiddleMouseButton);
1544   Если (bIsCefSupportedButton)
1546     Объявляет — CefBrowserHost::MouseButtonType Type = (Button == EKeys::LeftMouseButton ? MBT_LEFT : ( Button == EKeys::RightMouseButton ? MBT_RIGHT : MBT_MIDDLE));
1550     Если (Type == MBT_LEFT)
1552       Записывает в bDraggingWindow значение false
1555     Объявляет — CefMouseEvent Event = GetCefMouseEvent(MyGeometry, MouseEvent, bIsPopup);
1556     Вызывает InternalCefBrowser->GetHost()->SendMouseClickEvent(Event, Type, true, 1)
1557     Записывает в Reply значение FReply::Handled()
1559   Иначе
1559     Если (Button == EKeys::ThumbMouseButton && bThumbMouseButtonNavigation)
1561       Если (CanGoBack())
1563         Вызывает GoBack()
1564         Записывает в Reply значение FReply::Handled()
1568     Иначе
1568       Если (Button == EKeys::ThumbMouseButton2 && bThumbMouseButtonNavigation)
1570         Если (CanGoForward())
1572           Вызывает GoForward()
1573           Записывает в Reply значение FReply::Handled()
1578 Возвращает Reply
```

<a id="sym-1601950"></a>

## FCEFWebBrowserWindow::OnMouseButtonDoubleClick

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 1581 · function

```
FReply FCEFWebBrowserWindow::OnMouseButtonDoubleClick(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent,bool bIsPopup)
```

AST · строки 1581–1602

```
1583 Объявляет — FReply Reply = FReply::Unhandled();
1584 Если (IsValid() && !BlockInputInDirectHwndMode())
1586   Объявляет — FKey Button = MouseEvent.GetEffectingButton();
1588   Объявляет — bool bIsCefSupportedButton = (Button == EKeys::LeftMouseButton || Button == EKeys::RightMouseButton || Button == EKeys::MiddleMouseButton);
1590   Если (bIsCefSupportedButton)
1592     Объявляет — CefBrowserHost::MouseButtonType Type = (Button == EKeys::LeftMouseButton ? MBT_LEFT : ( Button == EKeys::RightMouseButton ? MBT_RIGHT : MBT_MIDDLE));
1596     Объявляет — CefMouseEvent Event = GetCefMouseEvent(MyGeometry, MouseEvent, bIsPopup);
1597     Вызывает InternalCefBrowser->GetHost()->SendMouseClickEvent(Event, Type, false, 2)
1598     Записывает в Reply значение FReply::Handled()
1601 Возвращает Reply
```

<a id="sym-1601951"></a>

## FCEFWebBrowserWindow::OnMouseMove

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 1604 · function

```
FReply FCEFWebBrowserWindow::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent,bool bIsPopup)
```

AST · строки 1604–1633

```
1606 Объявляет — FReply Reply = FReply::Unhandled();
1607 Если (IsValid() && !BlockInputInDirectHwndMode())
1609   Объявляет — CefMouseEvent Event = GetCefMouseEvent(MyGeometry, MouseEvent, bIsPopup);
1611   Объявляет — bool bEventConsumedByDragCallback = false;
1612   Объявляет — FIntRect test;
1613   Если (bDraggingWindow && OnDragWindow().IsBound())
1615     Если (MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton))
1617       Записывает в bEventConsumedByDragCallback значение OnDragWindow().Execute(MouseEvent)
1619     Иначе
1621       Записывает в bDraggingWindow значение false
1625   Если (!bEventConsumedByDragCallback)
1627     Вызывает InternalCefBrowser->GetHost()->SendMouseMoveEvent(Event, false /*mouseLeave*/)
1630   Записывает в Reply значение FReply::Handled()
1632 Возвращает Reply
```

<a id="sym-1601952"></a>

## FCEFWebBrowserWindow::OnMouseLeave

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 1635 · function

```
void FCEFWebBrowserWindow::OnMouseLeave(const FPointerEvent & MouseEvent)
```

AST · строки 1635–1648

```
1638 Вызывает SetToolTip(CefString())
1642 Если (IsValid() && !BlockInputInDirectHwndMode() && MouseEvent.GetPressedButtons().IsEmpty())
1645   Объявляет — CefMouseEvent DummyEvent;
1646   Вызывает InternalCefBrowser->GetHost()->SendMouseMoveEvent(DummyEvent, true /*mouseLeave*/)
```

<a id="sym-1601953"></a>

## FCEFWebBrowserWindow::SetSupportsMouseWheel

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 1650 · function

```
void FCEFWebBrowserWindow::SetSupportsMouseWheel(bool bValue)
```

Выполняет присваивание bSupportsMouseWheel из bValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1650–1653

```
1652 Записывает в bSupportsMouseWheel значение bValue
```

<a id="sym-1601954"></a>

## FCEFWebBrowserWindow::GetSupportsMouseWheel

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 1655 · function

```
bool FCEFWebBrowserWindow::GetSupportsMouseWheel() const
```

AST · строки 1655–1658

```
1657 Возвращает bSupportsMouseWheel
```

<a id="sym-1601955"></a>

## FCEFWebBrowserWindow::OnTouchGesture

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 1660 · function

```
FReply FCEFWebBrowserWindow::OnTouchGesture(const FGeometry & MyGeometry,const FPointerEvent & GestureEvent,bool bIsPopup)
```

AST · строки 1660–1676

```
1662 Объявляет — FReply Reply = FReply::Unhandled();
1663 Если (IsValid() && bSupportsMouseWheel && !BlockInputInDirectHwndMode())
1665   Объявляет — const EGestureEvent GestureType = GestureEvent.GetGestureType();
1666   Объявляет — const FVector2D& GestureDelta = GestureEvent.GetGestureDelta();
1667   Если (GestureType == EGestureEvent::Scroll)
1669     Объявляет — CefMouseEvent Event = GetCefMouseEvent(MyGeometry, GestureEvent, bIsPopup);
1670     Вызывает InternalCefBrowser->GetHost()->SendMouseWheelEvent(Event, GestureDelta.X, GestureDelta.Y)
1671     Записывает в Reply значение FReply::Handled()
1675 Возвращает Reply
```

<a id="sym-1601956"></a>

## FCEFWebBrowserWindow::OnMouseWheel

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 1678 · function

```
FReply FCEFWebBrowserWindow::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent,bool bIsPopup)
```

AST · строки 1678–1703

```
1680 Объявляет — FReply Reply = FReply::Unhandled();
1681 Если (IsValid() && bSupportsMouseWheel && !BlockInputInDirectHwndMode())
1683   Ветка препроцессора — #if PLATFORM_WINDOWS
1686     Объявляет — const float SpinFactor = 120.0f;
1687     Ветка препроцессора — #else
1690       Объявляет — const float SpinFactor = 50.0f;
1692   Объявляет — const float TrueDelta = MouseEvent.GetWheelDelta() * SpinFactor;
1693   Если (fabs(TrueDelta) > 0.001f)
1695     Объявляет — CefMouseEvent Event = GetCefMouseEvent(MyGeometry, MouseEvent, bIsPopup);
1696     Вызывает InternalCefBrowser->GetHost()->SendMouseWheelEvent(Event, MouseEvent.IsShiftDown() ? TrueDelta : 0, !MouseEvent.IsShiftDown() ? TrueDelta : 0)
1700   Записывает в Reply значение FReply::Handled()
1702 Возвращает Reply
```

<a id="sym-1601957"></a>

## FCEFWebBrowserWindow::OnFocus

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 1705 · function

```
void FCEFWebBrowserWindow::OnFocus(bool SetFocus,bool bIsPopup)
```

AST · строки 1705–1725

```
1707 Если (bIsPopup)
1709   Записывает в bPopupHasFocus значение SetFocus
1711 Иначе
1713   Записывает в bMainHasFocus значение SetFocus
1716 Ветка препроцессора — #if !PLATFORM_LINUX
1717   Вызывает Ime->SetFocus(!bPopupHasFocus && bMainHasFocus)
1721 Если (IsValid() && !bPopupHasFocus)
1723   Вызывает InternalCefBrowser->GetHost()->SetFocus(bMainHasFocus)
```

<a id="sym-1601958"></a>

## FCEFWebBrowserWindow::OnCaptureLost

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 1727 · function

```
void FCEFWebBrowserWindow::OnCaptureLost()
```

AST · строки 1727–1733

```
1729 Если (IsValid())
1731   Вызывает InternalCefBrowser->GetHost()->SendCaptureLostEvent()
```

<a id="sym-1601959"></a>

## FCEFWebBrowserWindow::CanGoBack

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 1735 · function

```
bool FCEFWebBrowserWindow::CanGoBack() const
```

AST · строки 1735–1742

```
1737 Если (IsValid())
1739   Возвращает InternalCefBrowser->CanGoBack()
1741 Возвращает false
```

<a id="sym-1601960"></a>

## FCEFWebBrowserWindow::GoBack

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 1744 · function

```
void FCEFWebBrowserWindow::GoBack()
```

AST · строки 1744–1750

```
1746 Если (IsValid())
1748   Вызывает InternalCefBrowser->GoBack()
```

<a id="sym-1601961"></a>

## FCEFWebBrowserWindow::CanGoForward

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 1752 · function

```
bool FCEFWebBrowserWindow::CanGoForward() const
```

AST · строки 1752–1759

```
1754 Если (IsValid())
1756   Возвращает InternalCefBrowser->CanGoForward()
1758 Возвращает false
```

<a id="sym-1601962"></a>

## FCEFWebBrowserWindow::GoForward

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 1761 · function

```
void FCEFWebBrowserWindow::GoForward()
```

AST · строки 1761–1767

```
1763 Если (IsValid())
1765   Вызывает InternalCefBrowser->GoForward()
```

<a id="sym-1601963"></a>

## FCEFWebBrowserWindow::IsLoading

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 1769 · function

```
bool FCEFWebBrowserWindow::IsLoading() const
```

AST · строки 1769–1776

```
1771 Если (IsValid())
1773   Возвращает InternalCefBrowser->IsLoading()
1775 Возвращает false
```

<a id="sym-1601964"></a>

## FCEFWebBrowserWindow::Reload

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 1778 · function

```
void FCEFWebBrowserWindow::Reload()
```

AST · строки 1778–1784

```
1780 Если (IsValid())
1782   Вызывает InternalCefBrowser->Reload()
```

<a id="sym-1601965"></a>

## FCEFWebBrowserWindow::StopLoad

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 1786 · function

```
void FCEFWebBrowserWindow::StopLoad()
```

AST · строки 1786–1792

```
1788 Если (IsValid())
1790   Вызывает InternalCefBrowser->StopLoad()
```

<a id="sym-1601966"></a>

## FCEFWebBrowserWindow::ExecuteJavascript

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 1794 · function

```
void FCEFWebBrowserWindow::ExecuteJavascript(const FString & Script)
```

AST · строки 1794–1801

```
1796 Если (IsValid())
1798   Объявляет — CefRefPtr<CefFrame> frame = InternalCefBrowser->GetMainFrame();
1799   Вызывает frame->ExecuteJavaScript(TCHAR_TO_UTF8(*Script), frame->GetURL(), 0)
```

<a id="sym-1601967"></a>

## FCEFWebBrowserWindow::CloseBrowser

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 1804 · function

```
void FCEFWebBrowserWindow::CloseBrowser(bool bForce,bool bBlockTillClosed)
```

AST с фрагментами · строки 1804–1856

```
1806 Если (IsValid())
1808   Объявляет — CefRefPtr<CefBrowserHost> Host = InternalCefBrowser->GetHost();
1809   Ветка препроцессора — #if PLATFORM_MAC
1810     Объявляет — CefWindowHandle NativeWindowHandle = Host->GetWindowHandle();
1811     Если (NativeWindowHandle != nullptr)
1813       Объявляет — NSView *browserView = CAST_CEF_WINDOW_HANDLE_TO_NSVIEW(NativeWindowHandle);
1814       Если (browserView != nil)
1816         Фрагмент с неоднозначным синтаксисом — [browserView removeFromSuperview]
1816         Операция — ;
1822   Вызывает CefPostTask(TID_UI, new FCEFBrowserClosureTask(nullptr, [=]() { // if blocking till closed for the close here Host->CloseBrowser(bForce||bBlockTillClosed); }))
1829   Если (bBlockTillClosed && ensure(FSlateApplication::IsInitialized()))
1831     Вызывает SetIsHidden(true)
1832     Объявляет — float CloseWaitTimeout = 1.0f;
1835     Вызывает GConfig->GetFloat(TEXT("Browser"), TEXT("CloseWaitTimeout"), CloseWaitTimeout, GEngineIni)
1836     Если (IsEngineExitRequested())
1839       Вызывает GConfig->GetFloat(TEXT("Browser"), TEXT("CloseWaitTimeoutAppExit"), CloseWaitTimeout, GEngineIni)
1841     Объявляет — const double StartWaitAppTime = FPlatformTime::Seconds();
1842     Цикл с условием — while (InternalCefBrowser != nullptr)
1844       Если (FPlatformTime::Seconds() - StartWaitAppTime > CloseWaitTimeout)
1846         Вызывает UE_LOGF(LogWebBrowser, Error, "CloseBrowser - took more than %0.2f second to close. Abandoning wait...", CloseWaitTimeout)
1847         Выходит из ближайшего цикла или switch — break;
1849       Вызывает FPlatformProcess::Sleep(0.01f)
1851       Вызывает FSlateApplication::Get().PumpMessages()
1852       Вызывает CefDoMessageLoopWork()
```

<a id="sym-1601968"></a>

## FCEFWebBrowserWindow::CloseBrowser::__anon2aeabb690302

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 1823 · function

```
FCEFWebBrowserWindow::CloseBrowser::__anon2aeabb690302()
```

Лямбда AST · строки 1823–1826

```
1822 Захват лямбды — [=]
1825 Вызывает Host->CloseBrowser(bForce||bBlockTillClosed)
```

<a id="sym-1601969"></a>

## FCEFWebBrowserWindow::GetCefBrowser

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 1858 · function

```
CefRefPtr<CefBrowser> FCEFWebBrowserWindow::GetCefBrowser()
```

AST · строки 1858–1861

```
1860 Возвращает InternalCefBrowser
```

<a id="sym-1601970"></a>

## FCEFWebBrowserWindow::SetTitle

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 1863 · function

```
void FCEFWebBrowserWindow::SetTitle(const CefString & InTitle)
```

AST · строки 1863–1867

```
1865 Записывает в Title значение WCHAR_TO_TCHAR(InTitle.ToWString().c_str())
1866 Вызывает TitleChangedEvent.Broadcast(Title)
```

<a id="sym-1601971"></a>

## FCEFWebBrowserWindow::SetUrl

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 1869 · function

```
void FCEFWebBrowserWindow::SetUrl(const CefString & Url)
```

AST · строки 1869–1873

```
1871 Записывает в CurrentUrl значение WCHAR_TO_TCHAR(Url.ToWString().c_str())
1872 Вызывает OnUrlChanged().Broadcast(CurrentUrl)
```

<a id="sym-1601972"></a>

## FCEFWebBrowserWindow::SetToolTip

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 1875 · function

```
void FCEFWebBrowserWindow::SetToolTip(const CefString & CefToolTip)
```

AST · строки 1875–1883

```
1877 Объявляет — FString NewToolTipText = WCHAR_TO_TCHAR(CefToolTip.ToWString().c_str());
1878 Если (ToolTipText != NewToolTipText)
1880   Записывает в ToolTipText значение NewToolTipText
1881   Вызывает OnToolTip().Broadcast(ToolTipText)
```

<a id="sym-1601973"></a>

## FCEFWebBrowserWindow::GetViewRect

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 1885 · function

```
void FCEFWebBrowserWindow::GetViewRect(CefRect & Rect)
```

AST · строки 1885–1898

```
1887 Если (ViewportSize == FIntPoint::ZeroValue)
1889   Записывает в Rect.width значение 1
1890   Записывает в Rect.height значение 1
1892 Иначе
1895   Записывает в Rect.width значение FMath::Max(ViewportSize.X, 1)
1896   Записывает в Rect.height значение FMath::Max(ViewportSize.Y, 1)
```

<a id="sym-1601974"></a>

## FCEFWebBrowserWindow::GetLoadError

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 1900 · function

```
int FCEFWebBrowserWindow::GetLoadError()
```

AST · строки 1900–1903

```
1902 Возвращает ErrorCode
```

<a id="sym-1601975"></a>

## FCEFWebBrowserWindow::NotifyDocumentError

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 1905 · function

```
void FCEFWebBrowserWindow::NotifyDocumentError(CefLoadHandler::ErrorCode InErrorCode,const CefString & ErrorText,const CefString & FailedUrl)
```

AST · строки 1905–1944

```
1910 Объявляет — FString Url = WCHAR_TO_TCHAR(FailedUrl.ToWString().c_str());
1912 Если (InErrorCode == ERR_ABORTED)
1915   Если (!PendingAbortUrl.IsEmpty() && PendingAbortUrl == Url)
1917     Вызывает PendingAbortUrl.Empty()
1918     Записывает в bDeferNavigations значение false
1920     Если (HasPendingNavigation())
1922       Вызывает ProcessPendingNavigation()
1925   Завершает вызов без значения
1928 Если (IsShowingErrorMessages())
1931   Объявляет — FFormatNamedArguments Args;
1933   Вызывает Args.Add(TEXT("FailedUrl"), FText::FromString(Url))
1934   Вызывает Args.Add(TEXT("ErrorText"), FText::FromString(WCHAR_TO_TCHAR(ErrorText.ToWString().c_str())))
1935   Вызывает Args.Add(TEXT("ErrorCode"), FText::AsNumber((int)InErrorCode))
1937   Объявляет — FText ErrorMsg = FText::Format(NSLOCTEXT("WebBrowserHandler", "WebBrowserLoadError", "Failed to load URL {FailedUrl} with error {ErrorText} ({ErrorCode})."), Args);
1938   Объявляет — FString ErrorHTML = TEXT("<html><body bgcolor=\"white\"><h2>") + ErrorMsg.ToString() + TEXT("</h2></body></html>");
1940   Вызывает LoadString(ErrorHTML, Url)
1943 Вызывает NotifyDocumentError((int)InErrorCode)
```

<a id="sym-1601976"></a>

## FCEFWebBrowserWindow::NotifyDocumentError

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 1946 · function

```
void FCEFWebBrowserWindow::NotifyDocumentError(int InErrorCode)
```

AST · строки 1946–1951

```
1948 Записывает в ErrorCode значение InErrorCode
1949 Записывает в DocumentState значение EWebBrowserDocumentState::Error
1950 Вызывает DocumentStateChangedEvent.Broadcast(DocumentState)
```

<a id="sym-1601977"></a>

## FCEFWebBrowserWindow::NotifyDocumentLoadingStateChange

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 1953 · function

```
void FCEFWebBrowserWindow::NotifyDocumentLoadingStateChange(bool IsLoading)
```

AST · строки 1953–1988

```
1955 Если (!IsLoading)
1957   Записывает в bIsInitialized значение true
1959   Если (bRecoverFromRenderProcessCrash)
1961     Записывает в bRecoverFromRenderProcessCrash значение false
1963     Вызывает SetIsHidden(true)
1964     Вызывает SetIsHidden(false)
1968   Вызывает ExecuteJavascript(TEXT("document.dispatchEvent(new CustomEvent('ue:ready', {details: window.ue}));"))
1972   Если (bMainHasFocus && IsValid() && !InternalCefBrowser->GetHost()->GetWindowHandle())
1974     Вызывает InternalCefBrowser->GetHost()->SetFocus(true)
1980 Если (IsLoading || DocumentState != EWebBrowserDocumentState::Error)
1982   Записывает в ErrorCode значение 0
1983   Записывает в DocumentState значение IsLoading ? EWebBrowserDocumentState::Loading : EWebBrowserDocumentState::Completed
1986   Вызывает DocumentStateChangedEvent.Broadcast(DocumentState)
```

<a id="sym-1601978"></a>

## FCEFWebBrowserWindow::GetRenderer

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 1990 · function

```
FSlateRenderer * const FCEFWebBrowserWindow::GetRenderer()
```

AST · строки 1990–2005

```
1992 Если (FSlateApplication::IsInitialized())
1994   Если (FSlateRenderer* Renderer = FSlateApplication::Get().GetRenderer())
1996     Если (!Renderer->HasLostDevice())
1998       Возвращает Renderer
2003 Вызывает ReleaseTextures()
2004 Возвращает nullptr
```

<a id="sym-1601979"></a>

## FCEFWebBrowserWindow::HandleRenderingError

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 2007 · function

```
void FCEFWebBrowserWindow::HandleRenderingError()
```

Передаёт управление GetRenderer без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2007–2011

```
2010 Вызывает GetRenderer()
```

<a id="sym-1601980"></a>

## FCEFWebBrowserWindow::OnPaint

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 2013 · function

```
void FCEFWebBrowserWindow::OnPaint(CefRenderHandler::PaintElementType Type,const CefRenderHandler::RectList & DirtyRects,const void * Buffer,int Width,int Height)
```

AST · строки 2013–2121

```
2015 Если (!Buffer || Width <= 0 || Height <= 0)
2017   Завершает вызов без значения
2020 Объявляет — const FIntRect DirtyRect = (DirtyRects.size() == 1) ? FIntRect(DirtyRects[0].x, DirtyRects[0].y, DirtyRects[0].x + DirtyRects[0].width, DirtyRects[0].y + DirtyRects[0].height) : FIntRect();
2021 Объявляет — const FIntRect ViewportRect = FIntRect(0, 0, ViewportSize.X, ViewportSize.Y).Scale(ViewportDPIScaleFactor);
2022 Если (DirtyRect.IsEmpty() || ViewportRect.IsEmpty())
2024   Завершает вызов без значения
2027 Операция — ++NumFramesSinceViewportResize
2029 Ветка препроцессора — #if UE_CEF_HAS_RESIZE_BUG
2030   Если (Type == PET_VIEW)
2032     Объявляет — const bool bWasCorrectNativeCefBuffer = bHasCorrectNativeCefBuffer;
2033     Записывает в bHasCorrectNativeCefBuffer значение (FIntPoint(Width, Height) == ViewportRect.Size())
2035     Если (!bHasCorrectNativeCefBuffer)
2037       Вызывает UE_LOGF(LogWebBrowser, Verbose, "FCEFWebBrowserWindow::OnPaint: Frame size still wrong after %zu frames: %dx%d -> %dx%d (%d,%d %dx%d)", NumFramesSinceViewportResize, ViewportRect.Width(), ViewportRect.Height(), Width, Height, DirtyRect.Min.X, DirtyRect.Min.Y, DirtyRect.Width(), DirtyRect.Height())
2039     Иначе
2039       Если (!bWasCorrectNativeCefBuffer)
2041         Вызывает UE_LOGF(LogWebBrowser, Verbose, "FCEFWebBrowserWindow::OnPaint: Frame size OK again after %zu frames: %dx%d -> %dx%d (%d,%d %dx%d)", NumFramesSinceViewportResize, ViewportRect.Width(), ViewportRect.Height(), Width, Height, DirtyRect.Min.X, DirtyRect.Min.Y, DirtyRect.Width(), DirtyRect.Height())
2044     Если (CapturedCefFrame.IsValid())
2047       Если (!CapturedCefFrame->SetBufferAsB8G8R8A8(Buffer, Width, Height, bHasCorrectNativeCefBuffer))
2049         Вызывает UE_LOGF(LogWebBrowser, Verbose, "FCEFWebBrowserWindow::OnPaint: Detected corrupted CEF frame!")
2051         Записывает в NumFramesSinceViewportResize значение MIN_FRAMES_FOR_CEF_RESIZE
2052         Завершает вызов без значения
2058 Объявляет — bool bNeedsRedraw = false;
2059 Если (bUsingAcceleratedPaint)
2061   Вызывает UE_LOGF(LogWebBrowser, Error, "Accelerated CEF rendering selected but OnPaint called. Disabling accelerated rendering for this browser window.")
2062   Записывает в bUsingAcceleratedPaint значение false
2063   Если (UpdatableTextures[Type] != nullptr)
2065     Если (RHIRenderHelper)
2067       Вызывает RHIRenderHelper->ReleaseSlateUpdatableTexture(UpdatableTextures[Type])
2068       Записывает в UpdatableTextures[Type] значение nullptr
2073 Если (UpdatableTextures[Type] == nullptr)
2075   Если (FSlateRenderer* const Renderer = GetRenderer())
2077     Записывает в UpdatableTextures[Type] значение Renderer->CreateUpdatableTexture(Width, Height)
2078     Вызывает HandleRenderingError()
2082 Если (UpdatableTextures[Type] != nullptr)
2084   Если (Type == PET_VIEW && BufferedVideo.IsValid())
2087     Записывает в bNeedsRedraw значение BufferedVideo->SubmitFrame(Width, Height, Buffer, DirtyRect)
2089   Иначе
2091     Если (Type == PET_VIEW && !bHasCorrectNativeCefBuffer)
2093       Если (CapturedCefFrame.IsValid() && !CapturedCefFrame->IsEmpty())
2096         Вызывает UpdatableTextures[Type]->UpdateTextureThreadSafeWithTextureData(CapturedCefFrame->CreateSlateTextureData(ViewportRect.Size()))
2097         Вызывает HandleRenderingError()
2100     Иначе
2102       Вызывает UpdatableTextures[Type]->UpdateTextureThreadSafeRaw(Width, Height, Buffer, DirtyRect)
2103       Вызывает HandleRenderingError()
2104       Записывает в bNeedsRedraw значение true
2107     Если (Type == PET_POPUP && bShowPopupRequested)
2109       Записывает в bShowPopupRequested значение false
2110       Записывает в bPopupHasFocus значение true
2111       Вызывает OnShowPopup().Broadcast(PopupRect)
2116 Записывает в bIsInitialized значение true
2117 Если (bNeedsRedraw)
2119   Вызывает NeedsRedrawEvent.Broadcast()
```

<a id="sym-1601981"></a>

## FCEFWebBrowserWindow::OnAcceleratedPaint

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 2123 · function

```
void FCEFWebBrowserWindow::OnAcceleratedPaint(CefRenderHandler::PaintElementType Type,const CefRenderHandler::RectList & DirtyRects,const CefAcceleratedPaintInfo & Info)
```

AST · строки 2123–2212

```
2125 Объявляет — FIntRect DirtyRect = (DirtyRects.size() == 1) ? FIntRect(DirtyRects[0].x, DirtyRects[0].y, DirtyRects[0].x + DirtyRects[0].width, DirtyRects[0].y + DirtyRects[0].height) : FIntRect();
2126 Объявляет — FIntRect ViewportRect = FIntRect(0, 0, ViewportSize.X, ViewportSize.Y).Scale(ViewportDPIScaleFactor);
2127 Если (DirtyRect.IsEmpty() || ViewportRect.IsEmpty())
2129   Завершает вызов без значения
2132 Операция — ++NumFramesSinceViewportResize
2134 Объявляет — bool bNeedsRedraw = false;
2135 Если (!bUsingAcceleratedPaint)
2137   Вызывает UE_LOGF(LogWebBrowser, Error, "Accelerated CEF rendering NOT selected but OnAcceleratedPaint called. Enabling accelerated rendering for this browser window.")
2138   Записывает в bUsingAcceleratedPaint значение true
2139   Если (UpdatableTextures[Type] != nullptr)
2141     Если (FSlateRenderer* const Renderer = GetRenderer())
2143       Вызывает Renderer->ReleaseUpdatableTexture(UpdatableTextures[Type])
2144       Вызывает HandleRenderingError()
2145       Записывает в UpdatableTextures[Type] значение nullptr
2150 Ветка препроцессора — # if PLATFORM_WINDOWS
2151   Объявляет — void* SharedHandle = Info.shared_texture_handle;
2152   Ветка препроцессора — # elif PLATFORM_MAC
2153     Объявляет — void* SharedHandle = Info.shared_texture_io_surface;
2154     Ветка препроцессора — # else
2155       Объявляет — void* SharedHandle = nullptr;
2158 Ветка препроцессора — #if PLATFORM_MAC
2161   Если (LastPaintedSharedHandle == SharedHandle)
2162     Завершает вызов без значения
2163   Записывает в LastPaintedSharedHandle значение SharedHandle
2166 Ветка препроцессора — #if UE_CEF_HAS_RESIZE_BUG
2167   Если (Type == PET_VIEW)
2169     Объявляет — bool bWasCorrectNativeCefBuffer = bHasCorrectNativeCefBuffer;
2170     Ветка препроцессора — #if CEF_VERSION_MAJOR >= 147
2171       Объявляет — const FIntRect SourceRect = FIntRect(Info.extra.content_rect.x, Info.extra.content_rect.y, Info.extra.content_rect.x + Info.extra.content_rect.width, Info.extra.content_rect.y + Info.extra.content_rect.height);
2172       Ветка препроцессора — #else
2173         Объявляет — const FIntRect SourceRect = DirtyRect;
2175     Записывает в bHasCorrectNativeCefBuffer значение (SourceRect == ViewportRect)
2176     Если (!bHasCorrectNativeCefBuffer)
2178       Вызывает UE_LOGF(LogWebBrowser, Verbose, "FCEFWebBrowserWindow::OnAcceleratedPaint: Frame size still wrong after %zu frames: %dx%d -> %dx%d (%d, %d)", NumFramesSinceViewportResize, ViewportRect.Width(), ViewportRect.Height(), SourceRect.Width(), SourceRect.Height(), SourceRect.Min.X, SourceRect.Min.Y)
2180     Иначе
2180       Если (!bWasCorrectNativeCefBuffer)
2182         Вызывает UE_LOGF(LogWebBrowser, Verbose, "FCEFWebBrowserWindow::OnAcceleratedPaint: Frame size OK again after %zu frames: %dx%d -> %dx%d (%d, %d)", NumFramesSinceViewportResize, ViewportRect.Width(), ViewportRect.Height(), SourceRect.Width(), SourceRect.Height(), SourceRect.Min.X, SourceRect.Min.Y)
2187     Если (SourceRect.Min.X > 0 || SourceRect.Min.Y > 0)
2190       Записывает в NumFramesSinceViewportResize значение MIN_FRAMES_FOR_CEF_RESIZE
2191       Завершает вызов без значения
2196 Если (RHIRenderHelper && RHIRenderHelper->CopySharedTextureSync(UpdatableTextures[Type], SharedHandle, DirtyRect))
2198   Записывает в bNeedsRedraw значение true
2199   Если (Type == PET_POPUP && bShowPopupRequested)
2201     Записывает в bShowPopupRequested значение false
2202     Записывает в bPopupHasFocus значение true
2203     Вызывает OnShowPopup().Broadcast(PopupRect)
2207 Записывает в bIsInitialized значение true
2208 Если (bNeedsRedraw)
2210   Вызывает NeedsRedrawEvent.Broadcast()
```

<a id="sym-1601982"></a>

## FCEFWebBrowserWindow::UpdateVideoBuffering

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 2215 · function

```
void FCEFWebBrowserWindow::UpdateVideoBuffering()
```

AST · строки 2215–2226

```
2217 Если (BufferedVideo.IsValid() && UpdatableTextures[PET_VIEW] != nullptr)
2219   Объявляет — FSlateTextureData* SlateTextureData = BufferedVideo->GetNextFrameTextureData();
2220   Если (SlateTextureData != nullptr)
2222     Вызывает UpdatableTextures[PET_VIEW]->UpdateTextureThreadSafeWithTextureData(SlateTextureData)
2223     Вызывает HandleRenderingError()
```

<a id="sym-1601983"></a>

## FCEFWebBrowserWindow::LoadCustomCEF3Cursor

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 2229 · function

```
bool FCEFWebBrowserWindow::LoadCustomCEF3Cursor(cef_cursor_type_t Type)
```

AST · строки 2229–2303

```
2232 Операция — #define IDC_PAN_EAST 25846
2233 Операция — #define IDC_PAN_MIDDLE 25847
2234 Операция — #define IDC_PAN_MIDDLE_HORIZONTAL 25848
2235 Операция — #define IDC_PAN_MIDDLE_VERTICAL 25849
2236 Операция — #define IDC_PAN_NORTH 25850
2237 Операция — #define IDC_PAN_NORTH_EAST 25851
2238 Операция — #define IDC_PAN_NORTH_WEST 25852
2239 Операция — #define IDC_PAN_SOUTH 25853
2240 Операция — #define IDC_PAN_SOUTH_EAST 25854
2241 Операция — #define IDC_PAN_SOUTH_WEST 25855
2242 Операция — #define IDC_PAN_WEST 25856
2244 Если (!FSlateApplication::IsInitialized())
2246   Возвращает false
2249 Объявляет — HINSTANCE CEF3ModuleHandle = (HINSTANCE)CEF3Utils::GetCEF3ModuleHandle();
2250 Если (CEF3ModuleHandle != nullptr)
2252   Объявляет — HCURSOR customCursor = 0;
2253   Выбор ветви — switch (Type)
2254     Ветка CT_MIDDLE_PANNING_HORIZONTAL
2255       Записывает в customCursor значение LoadCursor(CEF3ModuleHandle, MAKEINTRESOURCE(IDC_PAN_MIDDLE_HORIZONTAL))
2256       Выходит из ближайшего цикла или switch — break;
2257     Ветка CT_MIDDLE_PANNING_VERTICAL
2258       Записывает в customCursor значение LoadCursor(CEF3ModuleHandle, MAKEINTRESOURCE(IDC_PAN_MIDDLE_VERTICAL))
2259       Выходит из ближайшего цикла или switch — break;
2260     Ветка CT_MIDDLEPANNING
2261       Записывает в customCursor значение LoadCursor(CEF3ModuleHandle, MAKEINTRESOURCE(IDC_PAN_MIDDLE))
2262       Выходит из ближайшего цикла или switch — break;
2263     Ветка CT_SOUTHPANNING
2264       Записывает в customCursor значение LoadCursor(CEF3ModuleHandle, MAKEINTRESOURCE(IDC_PAN_SOUTH))
2265       Выходит из ближайшего цикла или switch — break;
2266     Ветка CT_NORTHPANNING
2267       Записывает в customCursor значение LoadCursor(CEF3ModuleHandle, MAKEINTRESOURCE(IDC_PAN_NORTH))
2268       Выходит из ближайшего цикла или switch — break;
2269     Ветка CT_EASTPANNING
2270       Записывает в customCursor значение LoadCursor(CEF3ModuleHandle, MAKEINTRESOURCE(IDC_PAN_EAST))
2271       Выходит из ближайшего цикла или switch — break;
2272     Ветка CT_WESTPANNING
2273       Записывает в customCursor значение LoadCursor(CEF3ModuleHandle, MAKEINTRESOURCE(IDC_PAN_WEST))
2274       Выходит из ближайшего цикла или switch — break;
2275     Ветка CT_NORTHEASTPANNING
2276       Записывает в customCursor значение LoadCursor(CEF3ModuleHandle, MAKEINTRESOURCE(IDC_PAN_NORTH_EAST))
2277       Выходит из ближайшего цикла или switch — break;
2278     Ветка CT_NORTHWESTPANNING
2279       Записывает в customCursor значение LoadCursor(CEF3ModuleHandle, MAKEINTRESOURCE(IDC_PAN_NORTH_WEST))
2280       Выходит из ближайшего цикла или switch — break;
2281     Ветка CT_SOUTHEASTPANNING
2282       Записывает в customCursor значение LoadCursor(CEF3ModuleHandle, MAKEINTRESOURCE(IDC_PAN_SOUTH_EAST))
2283       Выходит из ближайшего цикла или switch — break;
2284     Ветка CT_SOUTHWESTPANNING
2285       Записывает в customCursor значение LoadCursor(CEF3ModuleHandle, MAKEINTRESOURCE(IDC_PAN_SOUTH_WEST))
2286       Выходит из ближайшего цикла или switch — break;
2289   Если (customCursor)
2291     Объявляет — TSharedPtr<ICursor> PlatformCursor = FSlateApplication::Get().GetPlatformCursor();
2293     Если (PlatformCursor.IsValid())
2295       Вызывает PlatformCursor->SetTypeShape(EMouseCursor::Custom, (void*)customCursor)
2296       Записывает в Cursor значение EMouseCursor::Custom
2297       Вызывает ::SetCursor(customCursor)
2299     Возвращает true
2302 Возвращает false
```

<a id="sym-1601984"></a>

## FCEFWebBrowserWindow::OnCursorChange

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 2306 · function

```
bool FCEFWebBrowserWindow::OnCursorChange(CefCursorHandle CefCursor,cef_cursor_type_t Type,const CefCursorInfo & CustomCursorInfo)
```

AST · строки 2306–2407

```
2308 Если (!FSlateApplication::IsInitialized())
2310   Возвращает false
2313 Выбор ветви — switch (Type)
2315   Ветка CT_NONE
2316     Записывает в Cursor значение EMouseCursor::None
2317     Выходит из ближайшего цикла или switch — break;
2318   Ветка CT_POINTER
2319     Записывает в Cursor значение EMouseCursor::Default
2320     Выходит из ближайшего цикла или switch — break;
2321   Ветка CT_IBEAM
2322     Записывает в Cursor значение EMouseCursor::TextEditBeam
2323     Выходит из ближайшего цикла или switch — break;
2324   Ветка препроцессора — #if PLATFORM_WINDOWS || PLATFORM_MAC
2325     Ветка default
2328       Ветка препроцессора — #if PLATFORM_WINDOWS
2330         Если (LoadCustomCEF3Cursor(Type))
2332           Возвращает true
2335       Объявляет — TSharedPtr<ICursor> PlatformCursor = FSlateApplication::Get().GetPlatformCursor();
2337       Если (PlatformCursor.IsValid())
2339         Вызывает PlatformCursor->SetTypeShape(EMouseCursor::Custom, (void*)CefCursor)
2340         Записывает в Cursor значение EMouseCursor::Custom
2343       Выходит из ближайшего цикла или switch — break;
2344     Ветка препроцессора — #else
2346       Ветка CT_VERTICALTEXT
2347         Записывает в Cursor значение EMouseCursor::TextEditBeam
2348         Выходит из ближайшего цикла или switch — break;
2349       Ветка CT_EASTRESIZE
2350       Ветка CT_WESTRESIZE
2351       Ветка CT_EASTWESTRESIZE
2352       Ветка CT_COLUMNRESIZE
2353         Записывает в Cursor значение EMouseCursor::ResizeLeftRight
2354         Выходит из ближайшего цикла или switch — break;
2355       Ветка CT_NORTHRESIZE
2356       Ветка CT_SOUTHRESIZE
2357       Ветка CT_NORTHSOUTHRESIZE
2358       Ветка CT_ROWRESIZE
2359         Записывает в Cursor значение EMouseCursor::ResizeUpDown
2360         Выходит из ближайшего цикла или switch — break;
2361       Ветка CT_NORTHWESTRESIZE
2362       Ветка CT_SOUTHEASTRESIZE
2363       Ветка CT_NORTHWESTSOUTHEASTRESIZE
2364         Записывает в Cursor значение EMouseCursor::ResizeSouthEast
2365         Выходит из ближайшего цикла или switch — break;
2366       Ветка CT_NORTHEASTRESIZE
2367       Ветка CT_SOUTHWESTRESIZE
2368       Ветка CT_NORTHEASTSOUTHWESTRESIZE
2369         Записывает в Cursor значение EMouseCursor::ResizeSouthWest
2370         Выходит из ближайшего цикла или switch — break;
2371       Ветка CT_MOVE
2372       Ветка CT_MIDDLEPANNING
2373       Ветка CT_EASTPANNING
2374       Ветка CT_NORTHPANNING
2375       Ветка CT_NORTHEASTPANNING
2376       Ветка CT_NORTHWESTPANNING
2377       Ветка CT_SOUTHPANNING
2378       Ветка CT_SOUTHEASTPANNING
2379       Ветка CT_SOUTHWESTPANNING
2380       Ветка CT_WESTPANNING
2381         Записывает в Cursor значение EMouseCursor::CardinalCross
2382         Выходит из ближайшего цикла или switch — break;
2383       Ветка CT_CROSS
2384         Записывает в Cursor значение EMouseCursor::Crosshairs
2385         Выходит из ближайшего цикла или switch — break;
2386       Ветка CT_HAND
2387         Записывает в Cursor значение EMouseCursor::Hand
2388         Выходит из ближайшего цикла или switch — break;
2389       Ветка CT_GRAB
2390         Записывает в Cursor значение EMouseCursor::GrabHand
2391         Выходит из ближайшего цикла или switch — break;
2392       Ветка CT_GRABBING
2393         Записывает в Cursor значение EMouseCursor::GrabHandClosed
2394         Выходит из ближайшего цикла или switch — break;
2395       Ветка CT_NOTALLOWED
2396       Ветка CT_NODROP
2397         Записывает в Cursor значение EMouseCursor::SlashedCircle
2398         Выходит из ближайшего цикла или switch — break;
2399       Ветка default
2400         Записывает в Cursor значение EMouseCursor::Default
2401         Выходит из ближайшего цикла или switch — break;
2405 Вызывает FSlateApplication::Get().QueryCursor()
2406 Возвращает false
```

<a id="sym-1601985"></a>

## TransitionTypeToSourceEnum

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 2409 · function

```
EWebTransitionSource TransitionTypeToSourceEnum(const CefRequest::TransitionType & Type)
```

AST · строки 2409–2421

```
2411 Объявляет — CefRequest::TransitionType TransitionSource = (CefRequest::TransitionType)(Type & TT_SOURCE_MASK);
2412 Выбор ветви — switch (TransitionSource)
2414   Ветка TT_LINK
2414     Возвращает EWebTransitionSource::Link
2415   Ветка TT_EXPLICIT
2415     Возвращает EWebTransitionSource::Explicit
2416   Ветка TT_AUTO_SUBFRAME
2416     Возвращает EWebTransitionSource::AutoSubframe
2417   Ветка TT_FORM_SUBMIT
2417     Возвращает EWebTransitionSource::FormSubmit
2418   Ветка TT_RELOAD
2418     Возвращает EWebTransitionSource::Reload
2419   Ветка default
2419     Возвращает EWebTransitionSource::Unknown
```

<a id="sym-1601986"></a>

## TransitionTypeToSourceQualifierEnum

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 2423 · function

```
EWebTransitionSourceQualifier TransitionTypeToSourceQualifierEnum(const CefRequest::TransitionType & Type)
```

AST · строки 2423–2436

```
2425 Объявляет — CefRequest::TransitionType TransitionSourceQualifier = (CefRequest::TransitionType)(Type & TT_QUALIFIER_MASK);
2426 Выбор ветви — switch (TransitionSourceQualifier)
2428   Ветка TT_BLOCKED_FLAG
2428     Возвращает EWebTransitionSourceQualifier::Blocked
2429   Ветка TT_FORWARD_BACK_FLAG
2429     Возвращает EWebTransitionSourceQualifier::ForwardBack
2430   Ветка TT_CHAIN_START_FLAG
2430     Возвращает EWebTransitionSourceQualifier::ChainStart
2431   Ветка TT_CHAIN_END_FLAG
2431     Возвращает EWebTransitionSourceQualifier::ChainEnd
2432   Ветка TT_CLIENT_REDIRECT_FLAG
2432     Возвращает EWebTransitionSourceQualifier::ClientRedirect
2433   Ветка TT_SERVER_REDIRECT_FLAG
2433     Возвращает EWebTransitionSourceQualifier::ServerRedirect
2434   Ветка default
2434     Возвращает EWebTransitionSourceQualifier::Unknown
```

<a id="sym-1601987"></a>

## FCEFWebBrowserWindow::OnBeforeBrowse

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 2438 · function

```
bool FCEFWebBrowserWindow::OnBeforeBrowse(CefRefPtr<CefBrowser> Browser,CefRefPtr<CefFrame> Frame,CefRefPtr<CefRequest> Request,bool user_gesture,bool bIsRedirect)
```

AST · строки 2438–2484

```
2440 Если (InternalCefBrowser != nullptr && InternalCefBrowser->IsSame(Browser))
2442   Объявляет — CefRefPtr<CefFrame> MainFrame = InternalCefBrowser->GetMainFrame();
2443   Если (MainFrame.get() != nullptr)
2445     Если (OnBeforeBrowse().IsBound())
2447       Объявляет — FString Url = WCHAR_TO_TCHAR(Request->GetURL().ToWString().c_str());
2448       Объявляет — bool bIsMainFrame = Frame->IsMain();
2450       Объявляет — FWebNavigationRequest RequestDetails;
2451       Записывает в RequestDetails.bIsRedirect значение bIsRedirect
2452       Записывает в RequestDetails.bIsMainFrame значение bIsMainFrame
2454       Объявляет — const CefRequest::TransitionType RequestTransitionType = Request->GetTransitionType();
2455       Записывает в RequestDetails.TransitionSource значение TransitionTypeToSourceEnum(RequestTransitionType)
2456       Записывает в RequestDetails.TransitionSourceQualifier значение TransitionTypeToSourceQualifierEnum(RequestTransitionType)
2457       Записывает в RequestDetails.bIsExplicitTransition значение RequestDetails.TransitionSource == EWebTransitionSource::Explicit
2459       Если (bIsMainFrame)
2462         Записывает в bDeferNavigations значение true
2465       Объявляет — bool bHandled = OnBeforeBrowse().Execute(Url, RequestDetails);
2466       Если (bIsMainFrame)
2469         Записывает в bDeferNavigations значение bHandled && !bIsRedirect
2470         Если (bDeferNavigations)
2472           Записывает в PendingAbortUrl значение Url
2474         Иначе
2474           Если (HasPendingNavigation())
2476             Вызывает ProcessPendingNavigation()
2479       Возвращает bHandled
2483 Возвращает false
```

<a id="sym-1601988"></a>

## URLRequestSTatusToString

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 2488 · function

```
FString URLRequestSTatusToString(const CefResourceRequestHandler::URLRequestStatus & Status)
```

AST · строки 2488–2519

```
2490 Объявляет — const static FString URLRequestStatus_Success("SUCCESS");
2491 Объявляет — const static FString URLRequestStatus_IoPending("IO_PENDING");
2492 Объявляет — const static FString URLRequestStatus_Canceled("CANCELED");
2493 Объявляет — const static FString URLRequestStatus_Failed("FAILED");
2494 Объявляет — const static FString URLRequestStatus_Unknown("UNKNOWN");
2496 Объявляет — FString StatusStr;
2497 Выбор ветви — switch (Status)
2499   Ветка CefResourceRequestHandler::URLRequestStatus::UR_SUCCESS
2500     Записывает в StatusStr значение URLRequestStatus_Success
2501     Выходит из ближайшего цикла или switch — break;
2502   Ветка CefResourceRequestHandler::URLRequestStatus::UR_IO_PENDING
2503     Записывает в StatusStr значение URLRequestStatus_IoPending
2504     Выходит из ближайшего цикла или switch — break;
2505   Ветка CefResourceRequestHandler::URLRequestStatus::UR_CANCELED
2506     Записывает в StatusStr значение URLRequestStatus_Canceled
2507     Выходит из ближайшего цикла или switch — break;
2508   Ветка CefResourceRequestHandler::URLRequestStatus::UR_FAILED
2509     Записывает в StatusStr значение URLRequestStatus_Failed
2510     Выходит из ближайшего цикла или switch — break;
2511   Ветка CefResourceRequestHandler::URLRequestStatus::UR_UNKNOWN
2512     Записывает в StatusStr значение URLRequestStatus_Unknown
2513     Выходит из ближайшего цикла или switch — break;
2514   Ветка default
2515     Записывает в StatusStr значение URLRequestStatus_Unknown
2516     Выходит из ближайшего цикла или switch — break;
2518 Возвращает StatusStr
```

<a id="sym-1601989"></a>

## FCEFWebBrowserWindow::HandleOnBeforeResourceLoad

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 2521 · function

```
void FCEFWebBrowserWindow::HandleOnBeforeResourceLoad(const CefString & URL,CefRequest::ResourceType Type,FRequestHeaders & AdditionalHeaders,const bool AllowUserCredentials)
```

AST · строки 2521–2524

```
2523 Вызывает BeforeResourceLoadDelegate.ExecuteIfBound(WCHAR_TO_TCHAR(URL.ToWString().c_str()), ResourceTypeToString(Type), AdditionalHeaders, AllowUserCredentials)
```

<a id="sym-1601990"></a>

## FCEFWebBrowserWindow::HandleOnResourceLoadComplete

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 2526 · function

```
void FCEFWebBrowserWindow::HandleOnResourceLoadComplete(const CefString & URL,CefRequest::ResourceType Type,CefResourceRequestHandler::URLRequestStatus Status,int64 ContentLength)
```

AST · строки 2526–2529

```
2528 Вызывает ResourceLoadCompleteDelegate.ExecuteIfBound(WCHAR_TO_TCHAR(URL.ToWString().c_str()), ResourceTypeToString(Type), URLRequestSTatusToString(Status), ContentLength)
```

<a id="sym-1601991"></a>

## CefLogSeverityToWebBrowser

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 2531 · function

```
EWebBrowserConsoleLogSeverity CefLogSeverityToWebBrowser(cef_log_severity_t Level)
```

AST · строки 2531–2551

```
2533 Выбор ветви — switch (Level)
2535   Ветка LOGSEVERITY_VERBOSE
2536     Возвращает EWebBrowserConsoleLogSeverity::Verbose
2539   Ветка LOGSEVERITY_INFO
2540     Возвращает EWebBrowserConsoleLogSeverity::Info
2541   Ветка LOGSEVERITY_WARNING
2542     Возвращает EWebBrowserConsoleLogSeverity::Warning
2543   Ветка LOGSEVERITY_ERROR
2544     Возвращает EWebBrowserConsoleLogSeverity::Error
2545   Ветка LOGSEVERITY_FATAL
2546     Возвращает EWebBrowserConsoleLogSeverity::Fatal
2547   Ветка LOGSEVERITY_DEFAULT
2548   Ветка default
2549     Возвращает EWebBrowserConsoleLogSeverity::Default
```

<a id="sym-1601992"></a>

## FCEFWebBrowserWindow::HandleOnConsoleMessage

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 2553 · function

```
void FCEFWebBrowserWindow::HandleOnConsoleMessage(CefRefPtr<CefBrowser> Browser,cef_log_severity_t Level,const CefString & Message,const CefString & Source,int32 Line)
```

AST · строки 2553–2556

```
2555 Вызывает ConsoleMessageDelegate.ExecuteIfBound(WCHAR_TO_TCHAR(Message.ToWString().c_str()), WCHAR_TO_TCHAR(Source.ToWString().c_str()), Line, CefLogSeverityToWebBrowser(Level))
```

<a id="sym-1601993"></a>

## FCEFWebBrowserWindow::GetResourceContent

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 2558 · function

```
TOptional<FString> FCEFWebBrowserWindow::GetResourceContent(CefRefPtr<CefFrame> Frame,CefRefPtr<CefRequest> Request)
```

AST · строки 2558–2578

```
2560 Если (ContentsToLoad.IsSet())
2562   Объявляет — FString Contents = ContentsToLoad.GetValue();
2563   Вызывает ContentsToLoad.Reset()
2564   Возвращает Contents
2566 Если (OnLoadUrl().IsBound())
2568   Объявляет — FString Method = WCHAR_TO_TCHAR(Request->GetMethod().ToWString().c_str());
2569   Объявляет — FString Url = WCHAR_TO_TCHAR(Request->GetURL().ToWString().c_str());
2570   Объявляет — FString Response;
2571   Если (OnLoadUrl().Execute(Method, Url, Response))
2573     Возвращает Response
2577 Возвращает TOptional<FString>()
```

<a id="sym-1601994"></a>

## FCEFWebBrowserWindow::GetCefKeyboardModifiers

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 2581 · function

```
int32 FCEFWebBrowserWindow::GetCefKeyboardModifiers(const FKeyEvent & KeyEvent)
```

AST · строки 2581–2615

```
2583 Объявляет — int32 Modifiers = GetCefInputModifiers(KeyEvent);
2585 Объявляет — const FKey Key = KeyEvent.GetKey();
2586 Если (Key == EKeys::LeftAlt || Key == EKeys::LeftCommand || Key == EKeys::LeftControl || Key == EKeys::LeftShift)
2591   Обновляет Modifiers операцией |= с EVENTFLAG_IS_LEFT
2593 Если (Key == EKeys::RightAlt || Key == EKeys::RightCommand || Key == EKeys::RightControl || Key == EKeys::RightShift)
2598   Обновляет Modifiers операцией |= с EVENTFLAG_IS_RIGHT
2600 Если (Key == EKeys::NumPadZero || Key == EKeys::NumPadOne || Key == EKeys::NumPadTwo || Key == EKeys::NumPadThree || Key == EKeys::NumPadFour || Key == EKeys::NumPadFive || Key == EKeys::NumPadSix || Key == EKeys::NumPadSeven || Key == EKeys::NumPadEight || Key == EKeys::NumPadNine)
2611   Обновляет Modifiers операцией |= с EVENTFLAG_IS_KEY_PAD
2614 Возвращает Modifiers
```

<a id="sym-1601995"></a>

## FCEFWebBrowserWindow::GetCefMouseModifiers

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 2617 · function

```
int32 FCEFWebBrowserWindow::GetCefMouseModifiers(const FPointerEvent & InMouseEvent)
```

AST · строки 2617–2635

```
2619 Объявляет — int32 Modifiers = GetCefInputModifiers(InMouseEvent);
2621 Если (InMouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton))
2623   Обновляет Modifiers операцией |= с EVENTFLAG_LEFT_MOUSE_BUTTON
2625 Если (InMouseEvent.IsMouseButtonDown(EKeys::MiddleMouseButton))
2627   Обновляет Modifiers операцией |= с EVENTFLAG_MIDDLE_MOUSE_BUTTON
2629 Если (InMouseEvent.IsMouseButtonDown(EKeys::RightMouseButton))
2631   Обновляет Modifiers операцией |= с EVENTFLAG_RIGHT_MOUSE_BUTTON
2634 Возвращает Modifiers
```

<a id="sym-1601996"></a>

## FCEFWebBrowserWindow::GetCefMouseEvent

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 2637 · function

```
CefMouseEvent FCEFWebBrowserWindow::GetCefMouseEvent(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent,bool bIsPopup)
```

AST · строки 2637–2656

```
2639 Объявляет — FVector2D LocalPos = MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition());
2642 Если (bIsPopup)
2644   Обновляет LocalPos операцией += с FVector2D(PopupRect.Min) * ViewportScaleFactor
2646 Иначе
2648   Обновляет LocalPos операцией *= с ViewportScaleFactor
2651 Объявляет — CefMouseEvent Event;
2652 Записывает в Event.x значение LocalPos.X
2653 Записывает в Event.y значение LocalPos.Y
2654 Записывает в Event.modifiers значение GetCefMouseModifiers(MouseEvent)
2655 Возвращает Event
```

<a id="sym-1601997"></a>

## FCEFWebBrowserWindow::GetCefInputModifiers

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 2658 · function

```
int32 FCEFWebBrowserWindow::GetCefInputModifiers(const FInputEvent & InputEvent)
```

AST · строки 2658–2694

```
2660 Объявляет — int32 Modifiers = 0;
2662 Если (InputEvent.IsShiftDown())
2664   Обновляет Modifiers операцией |= с EVENTFLAG_SHIFT_DOWN
2666 Если (InputEvent.IsControlDown())
2668   Ветка препроцессора — #if PLATFORM_MAC
2670     Обновляет Modifiers операцией |= с EVENTFLAG_COMMAND_DOWN
2671     Ветка препроцессора — #else
2672       Обновляет Modifiers операцией |= с EVENTFLAG_CONTROL_DOWN
2675 Если (InputEvent.IsAltDown())
2677   Обновляет Modifiers операцией |= с EVENTFLAG_ALT_DOWN
2679 Если (InputEvent.IsCommandDown())
2681   Ветка препроцессора — #if PLATFORM_MAC
2683     Обновляет Modifiers операцией |= с EVENTFLAG_CONTROL_DOWN
2684     Ветка препроцессора — #else
2685       Обновляет Modifiers операцией |= с EVENTFLAG_COMMAND_DOWN
2688 Если (InputEvent.AreCapsLocked())
2690   Обновляет Modifiers операцией |= с EVENTFLAG_CAPS_LOCK_ON
2693 Возвращает Modifiers
```

<a id="sym-1601998"></a>

## FCEFWebBrowserWindow::CanSupportAcceleratedPaint

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 2696 · function

```
bool FCEFWebBrowserWindow::CanSupportAcceleratedPaint()
```

AST · строки 2696–2715

```
2698 Объявляет — static bool DisableAcceleratedPaint = FParse::Param(FCommandLine::Get(), TEXT("nocefaccelpaint"));
2699 Если (DisableAcceleratedPaint)
2701   Возвращает false
2705 Ветка препроцессора — #if PLATFORM_LINUX
2706   Возвращает false
2707   Ветка препроцессора — #elif PLATFORM_WINDOWS
2708     Возвращает FCEFWebBrowserWindowRHIHelper::BUseSupportedRHIRenderer()
2709     Ветка препроцессора — #elif PLATFORM_MAC
2710       Возвращает false
2711       Ветка препроцессора — #else
2712         Возвращает false
```

<a id="sym-1601999"></a>

## FCEFWebBrowserWindow::UpdateCachedGeometry

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 2717 · function

```
void FCEFWebBrowserWindow::UpdateCachedGeometry(const FGeometry & AllottedGeometry)
```

AST · строки 2717–2726

```
2720 Записывает в ViewportScaleFactor значение AllottedGeometry.Scale / ViewportDPIScaleFactor
2722 Ветка препроцессора — #if !PLATFORM_LINUX
2724   Вызывает Ime->UpdateCachedGeometry(AllottedGeometry)
```

<a id="sym-1602000"></a>

## FCEFWebBrowserWindow::CheckTickActivity

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 2728 · function

```
void FCEFWebBrowserWindow::CheckTickActivity()
```

AST · строки 2728–2746

```
2731 Если (bIsHidden || !IsValid() || IsLoading() || ViewportSize == FIntPoint::ZeroValue)
2733   Завершает вызов без значения
2740 Если (!bTickedLastFrame)
2742   Вызывает SetIsHidden(true)
2745 Записывает в bTickedLastFrame значение false
```

