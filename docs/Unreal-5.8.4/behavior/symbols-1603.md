# Записи 1602001–1603000

[По модулям](README.md) · [Предыдущий том](symbols-1602.md) · [Следующий том](symbols-1604.md)

<a id="sym-1602001"></a>

## FCEFWebBrowserWindow::RequestNavigationInternal

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 2748 · function

```
void FCEFWebBrowserWindow::RequestNavigationInternal(FString Url,FString Contents)
```

AST · строки 2748–2766

```
2750 Если (!IsValid())
2752   Завершает вызов без значения
2755 Объявляет — CefRefPtr<CefFrame> MainFrame = InternalCefBrowser->GetMainFrame();
2756 Если (MainFrame.get() != nullptr)
2758   Записывает в ContentsToLoad значение Contents.IsEmpty() ? TOptional<FString>() : Contents
2759   Записывает в PendingLoadUrl значение Url
2761   Если (!bDeferNavigations)
2763     Вызывает ProcessPendingNavigation()
```

<a id="sym-1602002"></a>

## FCEFWebBrowserWindow::HasPendingNavigation

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 2768 · function

```
bool FCEFWebBrowserWindow::HasPendingNavigation()
```

AST · строки 2768–2771

```
2770 Возвращает !PendingLoadUrl.IsEmpty()
```

<a id="sym-1602003"></a>

## FCEFWebBrowserWindow::ProcessPendingNavigation

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 2773 · function

```
void FCEFWebBrowserWindow::ProcessPendingNavigation()
```

AST с фрагментами · строки 2773–2800

```
2775 Если (!IsValid() || bDeferNavigations || !HasPendingNavigation())
2777   Завершает вызов без значения
2780 Объявляет — CefRefPtr<CefFrame> MainFrame = InternalCefBrowser->GetMainFrame();
2781 Если (MainFrame.get() != nullptr)
2783   Объявляет — CefString Url = TCHAR_TO_WCHAR(*PendingLoadUrl);
2784   Вызывает PendingLoadUrl.Empty()
2785   Ветка препроцессора — #if PLATFORM_MAC
2786     Если ([NSThread isMainThread]) { MainFrame->LoadURL(Url); }
2790       Операция — else { MainThreadCall(^{ MainFrame->LoadURL(Url); }); }
2796     Ветка препроцессора — #else
2797       Вызывает MainFrame->LoadURL(Url)
```

<a id="sym-1602004"></a>

## FCEFWebBrowserWindow::SetIsHidden

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 2802 · function

```
void FCEFWebBrowserWindow::SetIsHidden(bool bValue)
```

Текст тела в диапазоне Ctags · строки 2802–2872

```
2804 Условие в исходнике — if (bIsHidden == bValue)
2806 Возвращает — return;
2808 Строка реализации — bIsHidden = bValue;
2809 Условие в исходнике — if (IsValid())
2811 Строка реализации — CefRefPtr<CefBrowserHost> BrowserHost = InternalCefBrowser->GetHost();
2812 Директива препроцессора — #if PLATFORM_WINDOWS
2813 Строка реализации — HWND NativeWindowHandle = BrowserHost->GetWindowHandle();
2814 Условие в исходнике — if (NativeWindowHandle != nullptr)
2817 Строка реализации — ::ShowWindow(NativeWindowHandle, bIsHidden ? SW_HIDE : SW_SHOW);
2819 Условие в исходнике — if (bIsHidden)
2821 Строка реализации — TSharedPtr<SWindow> ParentWindowPtr = ParentWindow.Pin();
2822 Условие в исходнике — if (::IsWindowEnabled(NativeWindowHandle) && ParentWindowPtr.IsValid())
2824 Строка реализации — ::SetFocus((HWND)ParentWindowPtr->GetNativeWindow()->GetOSWindowHandle());
2829 Строка реализации — SetWindowPos(NativeWindowHandle, NULL, 0, 0, 0, 0, SWP_NOZORDER | SWP_NOMOVE | SWP_NOACTIVATE);
2831 Альтернативная ветвь — else
2834 Строка реализации — HWND Parent = ::GetParent(NativeWindowHandle);
2836 Строка реализации — RECT ParentRect = { 0, 0, 0, 0 };
2837 Условие в исходнике — if (Parent)
2839 Строка реализации — ::GetWindowRect(Parent, &ParentRect);
2842 Строка реализации — FIntPoint WindowSizeScaled = (FVector2D(ViewportSize) * ViewportDPIScaleFactor).IntPoint();
2844 Строка реализации — ::SetWindowPos(NativeWindowHandle, 0, ViewportPos.X - ParentRect.left, ViewportPos.Y - ParentRect.top, WindowSizeScaled.X, WindowSizeScaled.Y, 0);
2847 Альтернативная ветвь — else
2849 Директива препроцессора — #elif PLATFORM_MAC
2850 Строка реализации — CefWindowHandle NativeWindowHandle = BrowserHost->GetWindowHandle();
2851 Условие в исходнике — if (NativeWindowHandle != nullptr)
2853 Строка реализации — NSView *browserView = CAST_CEF_WINDOW_HANDLE_TO_NSVIEW(NativeWindowHandle);
2854 Условие в исходнике — if (bIsHidden)
2856 Строка реализации — [browserView setHidden:YES];
2858 Альтернативная ветвь — else
2860 Строка реализации — [browserView setHidden:NO];
2864 Альтернативная ветвь — else
2866 Директива препроцессора — #endif
2867 Строка реализации — BrowserHost->WasHidden(bIsHidden);
2868 Директива препроцессора — #if PLATFORM_WINDOWS || PLATFORM_MAC
2870 Директива препроцессора — #endif
```

<a id="sym-1602005"></a>

## FCEFWebBrowserWindow::SetIsDisabled

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 2874 · function

```
void FCEFWebBrowserWindow::SetIsDisabled(bool bValue)
```

AST · строки 2874–2882

```
2876 Если (bIsDisabled == bValue)
2878   Завершает вызов без значения
2880 Записывает в bIsDisabled значение bValue
2881 Вызывает SetIsHidden(bIsDisabled)
```

<a id="sym-1602006"></a>

## FCEFWebBrowserWindow::GetParentWindow

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 2884 · function

```
TSharedPtr<SWindow> FCEFWebBrowserWindow::GetParentWindow() const
```

AST · строки 2884–2888

```
2886 Объявляет — TSharedPtr<SWindow> ParentWindowPtr = ParentWindow.Pin();
2887 Возвращает ParentWindowPtr
```

<a id="sym-1602007"></a>

## FCEFWebBrowserWindow::SetParentWindow

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 2890 · function

```
void FCEFWebBrowserWindow::SetParentWindow(TSharedPtr<SWindow> Window)
```

AST · строки 2890–2911

```
2892 Записывает в ParentWindow значение Window
2893 Ветка препроцессора — #if PLATFORM_WINDOWS
2894   Если (IsValid())
2896     Объявляет — CefRefPtr<CefBrowserHost> BrowserHost = InternalCefBrowser->GetHost();
2898     Объявляет — HWND NativeWindowHandle = BrowserHost->GetWindowHandle();
2899     Если (NativeWindowHandle != nullptr)
2901       Объявляет — TSharedPtr<SWindow> ParentWindowPtr = ParentWindow.Pin();
2902       Объявляет — void* ParentWindowHandle = (ParentWindow.IsValid() && ParentWindowPtr->GetNativeWindow().IsValid()) ? ParentWindowPtr->GetNativeWindow()->GetOSWindowHandle() : nullptr;
2903       Если (ParentWindowHandle != nullptr)
2906         Вызывает ::SetParent(NativeWindowHandle, (HWND)ParentWindowHandle)
```

<a id="sym-1602008"></a>

## FCEFWebBrowserWindow::GetProcessInfo

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 2913 · function

```
CefRefPtr<CefDictionaryValue> FCEFWebBrowserWindow::GetProcessInfo()
```

AST · строки 2913–2923

```
2915 Объявляет — CefRefPtr<CefDictionaryValue> Retval = nullptr;
2916 Если (IsValid())
2918   Записывает в Retval значение CefDictionaryValue::Create()
2919   Вызывает Retval->SetInt("browser", InternalCefBrowser->GetIdentifier())
2920   Вызывает Retval->SetDictionary("bindings", Scripting->GetPermanentBindings())
2922 Возвращает Retval
```

<a id="sym-1602009"></a>

## FCEFWebBrowserWindow::SetCaptureCefFrames

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 2925 · function

```
void FCEFWebBrowserWindow::SetCaptureCefFrames(const bool bValue)
```

AST · строки 2925–2940

```
2927 Ветка препроцессора — #if UE_CEF_HAS_RESIZE_BUG
2928   Если (bValue)
2930     Если (!CapturedCefFrame.IsValid())
2932       Записывает в CapturedCefFrame значение MakeShared<FCEFCapturedFrame>()
2935   Иначе
2937     Вызывает CapturedCefFrame.Reset()
```

<a id="sym-1602010"></a>

## FCEFWebBrowserWindow::HasResizeBug

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 2942 · function

```
bool FCEFWebBrowserWindow::HasResizeBug() const
```

AST · строки 2942–2949

```
2944 Ветка препроцессора — #if UE_CEF_HAS_RESIZE_BUG
2945   Возвращает true
2946   Ветка препроцессора — #else
2947     Возвращает false
```

<a id="sym-1602011"></a>

## FCEFWebBrowserWindow::IsCefResizeNeeded

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 2951 · function

```
bool FCEFWebBrowserWindow::IsCefResizeNeeded() const
```

AST · строки 2951–2959

```
2953 Если (!bHasCorrectNativeCefBuffer && NumFramesSinceViewportResize >= MIN_FRAMES_FOR_CEF_RESIZE)
2955   Вызывает UE_LOGF(LogWebBrowser, Verbose, "FCEFWebBrowserWindow::IsCefResizeNeeded: Forcing CEF resize")
2956   Возвращает true
2958 Возвращает false
```

<a id="sym-1602012"></a>

## FCEFWebBrowserWindow::RequestCefResize

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 2961 · function

```
void FCEFWebBrowserWindow::RequestCefResize()
```

AST · строки 2961–2979

```
2963 Если (!IsValid())
2965   Завершает вызов без значения
2968 Вызывает InternalCefBrowser->GetHost()->WasResized()
2972 Ветка препроцессора — #if UE_CEF_HAS_RESIZE_BUG
2973   Вызывает InternalCefBrowser->GetHost()->Invalidate(PET_VIEW)
2974   Если (bPopupHasFocus)
2976     Вызывает InternalCefBrowser->GetHost()->Invalidate(PET_POPUP)
```

<a id="sym-1602013"></a>

## FCEFWebBrowserWindow::OnProcessMessageReceived

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 2981 · function

```
bool FCEFWebBrowserWindow::OnProcessMessageReceived(CefRefPtr<CefBrowser> Browser,CefRefPtr<CefFrame> frame,CefProcessId SourceProcess,CefRefPtr<CefProcessMessage> Message)
```

AST · строки 2981–3014

```
2983 Если (IsClosing())
2985   Вызывает UE_LOGF(LogWebBrowser, Warning, "Received a process message for a browser window in closing state, ignoring.")
2986   Возвращает false
2988 Если (!IsValid())
2990   Вызывает UE_LOGF(LogWebBrowser, Warning, "Received a process message for a browser window in invalid state, ignoring.")
2991   Возвращает false
2993 Если (!Browser || !Browser->IsValid())
2995   Вызывает UE_LOGF(LogWebBrowser, Warning, "Received a process message with an invalid browser state, ignoring.")
2996   Возвращает false
2999 Объявляет — bool bHandled = Scripting->OnProcessMessageReceived(Browser, SourceProcess, Message);
3001 Если (!bHandled)
3003   Ветка препроцессора — #if PLATFORM_MAC
3004     Если (!bInDirectHwndMode)
3006       Записывает в bHandled значение Ime->OnProcessMessageReceived(Browser, SourceProcess, Message)
3008     Ветка препроцессора — #elif PLATFORM_WINDOWS
3009       Записывает в bHandled значение Ime->OnProcessMessageReceived(Browser, SourceProcess, Message)
3013 Возвращает bHandled
```

<a id="sym-1602014"></a>

## FCEFWebBrowserWindow::BindUObject

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 3016 · function

```
void FCEFWebBrowserWindow::BindUObject(const FString & Name,UObject * Object,bool bIsPermanent)
```

Передаёт управление Scripting->BindUObject с аргументами Name, Object, bIsPermanent. Сам вызов записан как отдельная инструкция.

AST · строки 3016–3019

```
3018 Вызывает Scripting->BindUObject(Name, Object, bIsPermanent)
```

<a id="sym-1602015"></a>

## FCEFWebBrowserWindow::UnbindUObject

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 3021 · function

```
void FCEFWebBrowserWindow::UnbindUObject(const FString & Name,UObject * Object,bool bIsPermanent)
```

Передаёт управление Scripting->UnbindUObject с аргументами Name, Object, bIsPermanent. Сам вызов записан как отдельная инструкция.

AST · строки 3021–3024

```
3023 Вызывает Scripting->UnbindUObject(Name, Object, bIsPermanent)
```

<a id="sym-1602016"></a>

## FCEFWebBrowserWindow::BindInputMethodSystem

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 3026 · function

```
void FCEFWebBrowserWindow::BindInputMethodSystem(ITextInputMethodSystem * TextInputMethodSystem)
```

AST · строки 3026–3031

```
3028 Ветка препроцессора — #if !PLATFORM_LINUX
3029   Вызывает Ime->BindInputMethodSystem(TextInputMethodSystem)
```

<a id="sym-1602017"></a>

## FCEFWebBrowserWindow::UnbindInputMethodSystem

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 3033 · function

```
void FCEFWebBrowserWindow::UnbindInputMethodSystem()
```

AST · строки 3033–3038

```
3035 Ветка препроцессора — #if !PLATFORM_LINUX
3036   Вызывает Ime->UnbindInputMethodSystem()
```

<a id="sym-1602018"></a>

## FCEFWebBrowserWindow::OnBrowserClosing

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 3040 · function

```
void FCEFWebBrowserWindow::OnBrowserClosing()
```

Выполняет присваивание bIsClosing из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 3040–3043

```
3042 Записывает в bIsClosing значение true
```

<a id="sym-1602019"></a>

## FCEFWebBrowserWindow::OnBrowserClosed

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 3045 · function

```
void FCEFWebBrowserWindow::OnBrowserClosed()
```

AST · строки 3045–3057

```
3047 Если (OnCloseWindow().IsBound())
3049   Вызывает OnCloseWindow().Execute(TWeakPtr<IWebBrowserWindow>(SharedThis(this)))
3052 Вызывает Scripting->UnbindCefBrowser()
3053 Ветка препроцессора — #if !PLATFORM_LINUX
3054   Вызывает Ime->UnbindCefBrowser()
3056 Записывает в InternalCefBrowser значение nullptr
```

<a id="sym-1602020"></a>

## FCEFWebBrowserWindow::SetPopupMenuPosition

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 3059 · function

```
void FCEFWebBrowserWindow::SetPopupMenuPosition(CefRect CefPopupSize)
```

AST · строки 3059–3071

```
3062 Объявляет — const FIntPoint PopupPosition = (FVector2D(CefPopupSize.x, CefPopupSize.y) / ViewportScaleFactor).IntPoint();
3063 Записывает в PopupRect значение FIntRect(PopupPosition, PopupPosition + FIntPoint(CefPopupSize.width, CefPopupSize.height))
3066 Если (bUsingAcceleratedPaint && RHIRenderHelper)
3068   Объявляет — const FIntPoint TextureSize = (FVector2D(CefPopupSize.width, CefPopupSize.height) * ViewportDPIScaleFactor).IntPoint();
3069   Записывает в UpdatableTextures[PET_POPUP] значение RHIRenderHelper->ResizeSlateUpdatableTexture(UpdatableTextures[PET_POPUP], TextureSize)
```

<a id="sym-1602021"></a>

## FCEFWebBrowserWindow::ShowPopupMenu

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 3073 · function

```
void FCEFWebBrowserWindow::ShowPopupMenu(bool bShow)
```

AST · строки 3073–3086

```
3075 Если (bShow)
3077   Записывает в bShowPopupRequested значение true
3079 Иначе
3081   Записывает в bPopupHasFocus значение false
3082   Записывает в bShowPopupRequested значение false
3083   Записывает в PopupRect значение FIntRect()
3084   Вызывает OnDismissPopup().Broadcast()
```

<a id="sym-1602022"></a>

## FCEFWebBrowserWindow::OnImeCompositionRangeChanged

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 3088 · function

```
void FCEFWebBrowserWindow::OnImeCompositionRangeChanged(CefRefPtr<CefBrowser> Browser,const CefRange & SelectionRange,const CefRenderHandler::RectList & CharacterBounds)
```

AST · строки 3088–3099

```
3093 Если (InternalCefBrowser != nullptr && InternalCefBrowser->IsSame(Browser))
3095   Ветка препроцессора — #if !PLATFORM_LINUX
3096     Вызывает Ime->CEFCompositionRangeChanged(SelectionRange, CharacterBounds)
```

<a id="sym-1602023"></a>

## FCEFWebBrowserWindow::OnTextSelectionChanged

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 3101 · function

```
void FCEFWebBrowserWindow::OnTextSelectionChanged(CefRefPtr<CefBrowser> Browser,const CefString & SelectedText,const CefRange & SelectionRange)
```

AST · строки 3101–3112

```
3106 Если (InternalCefBrowser != nullptr && InternalCefBrowser->IsSame(Browser))
3108   Ветка препроцессора — #if !PLATFORM_LINUX
3109     Вызывает Ime->CEFTextSelectionChanged(SelectedText, SelectionRange)
```

<a id="sym-1602024"></a>

## FCEFWebBrowserWindow::UpdateDragRegions

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 3114 · function

```
void FCEFWebBrowserWindow::UpdateDragRegions(const TArray<FWebBrowserDragRegion> & Regions)
```

Выполняет присваивание DragRegions из Regions. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 3114–3117

```
3116 Записывает в DragRegions значение Regions
```

<a id="sym-1602025"></a>

## FCEFWebBrowserWindow::IsInDragRegion

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 3119 · function

```
bool FCEFWebBrowserWindow::IsInDragRegion(const FIntPoint & Point)
```

AST · строки 3119–3132

```
3124 Цикл — for (int32 Idx = DragRegions.Num() - 1; Idx >= 0; --Idx)
3126   Если (DragRegions[Idx].Rect.Contains(Point))
3128     Возвращает DragRegions[Idx].bDraggable
3131 Возвращает false
```

<a id="sym-1602026"></a>

## FCEFWebBrowserWindow::OnDragEnter

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 3134 · function

```
void FCEFWebBrowserWindow::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 3134–3199

```
3136 Если (!IsValid())
3138   Завершает вызов без значения
3141 Объявляет — TSharedPtr<FExternalDragOperation> ExternalDragOp = DragDropEvent.GetOperationAs<FExternalDragOperation>();
3142 Если (!ExternalDragOp.IsValid())
3144   Завершает вызов без значения
3147 Объявляет — CefRefPtr<CefDragData> DragData = CefDragData::Create();
3149 Если (ExternalDragOp->HasFiles())
3151   Объявляет — const TArray<FString>& Files = ExternalDragOp->GetFiles();
3152   Перебор — for (const FString& FilePath : Files)
3154     Вызывает DragData->AddFile(TCHAR_TO_WCHAR(*FilePath), CefString())
3158 Если (ExternalDragOp->HasText())
3160   Объявляет — const FString& Text = ExternalDragOp->GetText();
3161   Если (Text.StartsWith(TEXT("file://")))
3166     Объявляет — FString FilePath = Text.RightChop(7);
3168     Если (FilePath.Len() >= 3 && FilePath[2] == TEXT(':'))
3170       Записывает в FilePath значение FilePath.RightChop(1)
3173     Если (FilePath.Len() >= 2 && FilePath[1] != TEXT(':') && FilePath[0] != TEXT('/'))
3175       Вызывает FilePath.InsertAt(0, TEXT('/'))
3179     Записывает в FilePath значение FPlatformHttp::UrlDecode(FilePath)
3180     Вызывает FPaths::NormalizeFilename(FilePath)
3182     Вызывает DragData->AddFile(TCHAR_TO_WCHAR(*FilePath), CefString())
3184   Иначе
3184     Если (Text.StartsWith(TEXT("http://")) || Text.StartsWith(TEXT("https://")))
3186       Вызывает DragData->SetLinkURL(TCHAR_TO_WCHAR(*Text))
3187       Вызывает DragData->SetLinkTitle(TCHAR_TO_WCHAR(*Text))
3189     Иначе
3191       Вызывает DragData->SetFragmentText(TCHAR_TO_WCHAR(*Text))
3196 Объявляет — CefMouseEvent MouseEvent = GetCefMouseEvent(MyGeometry, DragDropEvent, false);
3198 Вызывает InternalCefBrowser->GetHost()->DragTargetDragEnter(DragData, MouseEvent, DRAG_OPERATION_COPY)
```

<a id="sym-1602027"></a>

## FCEFWebBrowserWindow::OnDragOver

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 3201 · function

```
FReply FCEFWebBrowserWindow::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 3201–3230

```
3203 Если (!IsValid())
3205   Возвращает FReply::Unhandled()
3208 Объявляет — TSharedPtr<FExternalDragOperation> ExternalDragOp = DragDropEvent.GetOperationAs<FExternalDragOperation>();
3209 Если (!ExternalDragOp.IsValid())
3211   Возвращает FReply::Unhandled()
3215 Если (!ExternalDragOp->HasFiles() && !ExternalDragOp->HasText())
3217   Возвращает FReply::Unhandled()
3221 Объявляет — CefMouseEvent MouseEvent = GetCefMouseEvent(MyGeometry, DragDropEvent, false);
3224 Объявляет — CefBrowserHost::DragOperationsMask AllowedOps = static_cast<CefBrowserHost::DragOperationsMask>( DRAG_OPERATION_COPY | DRAG_OPERATION_MOVE | DRAG_OPERATION_LINK);
3227 Вызывает InternalCefBrowser->GetHost()->DragTargetDragOver(MouseEvent, AllowedOps)
3229 Возвращает FReply::Handled()
```

<a id="sym-1602028"></a>

## FCEFWebBrowserWindow::OnDragLeave

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 3232 · function

```
void FCEFWebBrowserWindow::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

AST · строки 3232–3246

```
3234 Если (!IsValid())
3236   Завершает вызов без значения
3239 Объявляет — TSharedPtr<FExternalDragOperation> ExternalDragOp = DragDropEvent.GetOperationAs<FExternalDragOperation>();
3240 Если (!ExternalDragOp.IsValid())
3242   Завершает вызов без значения
3245 Вызывает InternalCefBrowser->GetHost()->DragTargetDragLeave()
```

<a id="sym-1602029"></a>

## FCEFWebBrowserWindow::OnDrop

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.cpp, строка 3248 · function

```
FReply FCEFWebBrowserWindow::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 3248–3273

```
3250 Если (!IsValid())
3252   Возвращает FReply::Unhandled()
3255 Объявляет — TSharedPtr<FExternalDragOperation> ExternalDragOp = DragDropEvent.GetOperationAs<FExternalDragOperation>();
3256 Если (!ExternalDragOp.IsValid())
3258   Возвращает FReply::Unhandled()
3262 Если (!ExternalDragOp->HasFiles() && !ExternalDragOp->HasText())
3264   Возвращает FReply::Unhandled()
3268 Объявляет — CefMouseEvent MouseEvent = GetCefMouseEvent(MyGeometry, DragDropEvent, false);
3270 Вызывает InternalCefBrowser->GetHost()->DragTargetDrop(MouseEvent)
3272 Возвращает FReply::Handled()
```

<a id="sym-1602030"></a>

## FWebBrowserWindowInfo::FWebBrowserWindowInfo

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 48 · function

```
FWebBrowserWindowInfo::FWebBrowserWindowInfo(CefRefPtr<CefBrowser> InBrowser,CefRefPtr<FCEFBrowserHandler> InHandler)
```

AST · строки 48–51

```
49 Инициализирует — : Browser(InBrowser) , Handler(InHandler)
51 Пустое тело функции.
```

<a id="sym-1602031"></a>

## FWebBrowserDragRegion::FWebBrowserDragRegion

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 61 · function

```
FWebBrowserDragRegion::FWebBrowserDragRegion(const FIntRect & InRect,bool bInDraggable)
```

AST · строки 61–64

```
62 Инициализирует — : Rect(InRect) , bDraggable(bInDraggable)
64 Пустое тело функции.
```

<a id="sym-1602032"></a>

## FCEFWebBrowserWindow::FCEFWebBrowserWindow

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 100 · prototype

```
FCEFWebBrowserWindow::FCEFWebBrowserWindow(CefRefPtr<CefBrowser> Browser,CefRefPtr<FCEFBrowserHandler> Handler,FString Url,TOptional<FString> ContentsToLoad,FString UserAgentProduct,bool bShowErrorMessage,bool bThumbMouseButtonNavigation,bool bUseTransparency,bool bJSBindingToLoweringEnabled,bool bUsingAcceleratedPaint)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601918)

Комментарий исходника

```
Creates and initializes a new instance.

@param Browser The CefBrowser object representing this browser window.
@param Handler Pointer to the CEF handler for this window.
@param Url The Initial URL that will be loaded.
@param ContentsToLoad Optional string to load as a web page.
@param UserAgentProduct the product part of the user agent string for HTTP requests sent by this window.
@param bShowErrorMessage Whether to show an error message in case of loading errors.
@param bThumbMouseButtonNavigation Whether to allow forward and back navigation via the mouse thumb buttons.
@param bUseTransparency Whether to enable transparency.
@param bJSBindingToLoweringEnabled Whether we ToLower all JavaScript member names.
```

<a id="sym-1602033"></a>

## FCEFWebBrowserWindow::CreateWidget

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 105 · prototype

```
TSharedRef<SViewport> FCEFWebBrowserWindow::CreateWidget()
```

[Разбор связанной реализации](symbols-1602.md#sym-1601925)

Комментарий исходника

```
Create the SWidget for this WebBrowserWindow
```

<a id="sym-1602034"></a>

## FCEFWebBrowserWindow::~FCEFWebBrowserWindow

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 109 · prototype

```
FCEFWebBrowserWindow::~FCEFWebBrowserWindow()
```

[Разбор связанной реализации](symbols-1602.md#sym-1601922)

Комментарий исходника

```
Virtual Destructor.
```

<a id="sym-1602035"></a>

## FCEFWebBrowserWindow::IsShowingErrorMessages

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 111 · function

```
bool FCEFWebBrowserWindow::IsShowingErrorMessages() const
```

AST · строки 111–111

```
111 Возвращает bShowErrorMessage
```

<a id="sym-1602036"></a>

## FCEFWebBrowserWindow::IsThumbMouseButtonNavigationEnabled

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 112 · function

```
bool FCEFWebBrowserWindow::IsThumbMouseButtonNavigationEnabled() const
```

AST · строки 112–112

```
112 Возвращает bThumbMouseButtonNavigation
```

<a id="sym-1602037"></a>

## FCEFWebBrowserWindow::UseTransparency

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 113 · function

```
bool FCEFWebBrowserWindow::UseTransparency() const
```

AST · строки 113–113

```
113 Возвращает bUseTransparency
```

<a id="sym-1602038"></a>

## FCEFWebBrowserWindow::UsingAcceleratedPaint

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 114 · function

```
bool FCEFWebBrowserWindow::UsingAcceleratedPaint() const
```

AST · строки 114–114

```
114 Возвращает bUsingAcceleratedPaint
```

<a id="sym-1602039"></a>

## FCEFWebBrowserWindow::GetUserAgentProduct

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 115 · function

```
FString FCEFWebBrowserWindow::GetUserAgentProduct() const
```

AST · строки 115–115

```
115 Возвращает UserAgentProduct
```

<a id="sym-1602040"></a>

## FCEFWebBrowserWindow::LoadURL

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 121 · prototype

```
void FCEFWebBrowserWindow::LoadURL(FString NewURL)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601923)

<a id="sym-1602041"></a>

## FCEFWebBrowserWindow::LoadString

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 122 · prototype

```
void FCEFWebBrowserWindow::LoadString(FString Contents,FString DummyURL)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601924)

<a id="sym-1602042"></a>

## FCEFWebBrowserWindow::SetViewportSize

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 123 · prototype

```
void FCEFWebBrowserWindow::SetViewportSize(FIntPoint WindowSize,FIntPoint WindowPos)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601927)

<a id="sym-1602043"></a>

## FCEFWebBrowserWindow::GetViewportSize

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 124 · function

```
FIntPoint FCEFWebBrowserWindow::GetViewportSize() const
```

AST · строки 124–124

```
124 Возвращает FIntPoint::NoneValue
```

<a id="sym-1602044"></a>

## FCEFWebBrowserWindow::GetTexture

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 125 · prototype

```
FSlateShaderResource * FCEFWebBrowserWindow::GetTexture(bool bIsPopup=false)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601928)

<a id="sym-1602045"></a>

## FCEFWebBrowserWindow::IsValid

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 126 · prototype

```
bool FCEFWebBrowserWindow::IsValid() const
```

[Разбор связанной реализации](symbols-1602.md#sym-1601929)

<a id="sym-1602046"></a>

## FCEFWebBrowserWindow::IsInitialized

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 127 · prototype

```
bool FCEFWebBrowserWindow::IsInitialized() const
```

[Разбор связанной реализации](symbols-1602.md#sym-1601930)

<a id="sym-1602047"></a>

## FCEFWebBrowserWindow::IsClosing

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 128 · prototype

```
bool FCEFWebBrowserWindow::IsClosing() const
```

[Разбор связанной реализации](symbols-1602.md#sym-1601931)

<a id="sym-1602048"></a>

## FCEFWebBrowserWindow::GetDocumentLoadingState

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 129 · prototype

```
EWebBrowserDocumentState FCEFWebBrowserWindow::GetDocumentLoadingState() const
```

[Разбор связанной реализации](symbols-1602.md#sym-1601932)

<a id="sym-1602049"></a>

## FCEFWebBrowserWindow::GetTitle

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 130 · prototype

```
FString FCEFWebBrowserWindow::GetTitle() const
```

[Разбор связанной реализации](symbols-1602.md#sym-1601933)

<a id="sym-1602050"></a>

## FCEFWebBrowserWindow::GetUrl

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 131 · prototype

```
FString FCEFWebBrowserWindow::GetUrl() const
```

[Разбор связанной реализации](symbols-1602.md#sym-1601934)

<a id="sym-1602051"></a>

## FCEFWebBrowserWindow::GetSource

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 132 · prototype

```
void FCEFWebBrowserWindow::GetSource(TFunction<void (const FString &)> Callback) const
```

[Разбор связанной реализации](symbols-1602.md#sym-1601935)

<a id="sym-1602052"></a>

## FCEFWebBrowserWindow::OnKeyDown

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 133 · prototype

```
bool FCEFWebBrowserWindow::OnKeyDown(const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601938)

<a id="sym-1602053"></a>

## FCEFWebBrowserWindow::OnKeyUp

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 134 · prototype

```
bool FCEFWebBrowserWindow::OnKeyUp(const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601939)

<a id="sym-1602054"></a>

## FCEFWebBrowserWindow::OnKeyChar

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 135 · prototype

```
bool FCEFWebBrowserWindow::OnKeyChar(const FCharacterEvent & InCharacterEvent)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601940)

<a id="sym-1602055"></a>

## FCEFWebBrowserWindow::OnMouseButtonDown

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 136 · prototype

```
FReply FCEFWebBrowserWindow::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent,bool bIsPopup)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601948)

<a id="sym-1602056"></a>

## FCEFWebBrowserWindow::OnMouseButtonUp

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 137 · prototype

```
FReply FCEFWebBrowserWindow::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent,bool bIsPopup)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601949)

<a id="sym-1602057"></a>

## FCEFWebBrowserWindow::OnMouseButtonDoubleClick

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 138 · prototype

```
FReply FCEFWebBrowserWindow::OnMouseButtonDoubleClick(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent,bool bIsPopup)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601950)

<a id="sym-1602058"></a>

## FCEFWebBrowserWindow::OnMouseMove

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 139 · prototype

```
FReply FCEFWebBrowserWindow::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent,bool bIsPopup)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601951)

<a id="sym-1602059"></a>

## FCEFWebBrowserWindow::OnMouseLeave

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 140 · prototype

```
void FCEFWebBrowserWindow::OnMouseLeave(const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601952)

<a id="sym-1602060"></a>

## FCEFWebBrowserWindow::SetSupportsMouseWheel

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 141 · prototype

```
void FCEFWebBrowserWindow::SetSupportsMouseWheel(bool bValue)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601953)

<a id="sym-1602061"></a>

## FCEFWebBrowserWindow::GetSupportsMouseWheel

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 142 · prototype

```
bool FCEFWebBrowserWindow::GetSupportsMouseWheel() const
```

[Разбор связанной реализации](symbols-1602.md#sym-1601954)

<a id="sym-1602062"></a>

## FCEFWebBrowserWindow::OnMouseWheel

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 143 · prototype

```
FReply FCEFWebBrowserWindow::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent,bool bIsPopup)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601956)

<a id="sym-1602063"></a>

## FCEFWebBrowserWindow::OnTouchGesture

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 144 · prototype

```
FReply FCEFWebBrowserWindow::OnTouchGesture(const FGeometry & MyGeometry,const FPointerEvent & GestureEvent,bool bIsPopup)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601955)

<a id="sym-1602064"></a>

## FCEFWebBrowserWindow::OnFocus

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 145 · prototype

```
void FCEFWebBrowserWindow::OnFocus(bool SetFocus,bool bIsPopup)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601957)

<a id="sym-1602065"></a>

## FCEFWebBrowserWindow::OnCaptureLost

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 146 · prototype

```
void FCEFWebBrowserWindow::OnCaptureLost()
```

[Разбор связанной реализации](symbols-1602.md#sym-1601958)

<a id="sym-1602066"></a>

## FCEFWebBrowserWindow::OnDragEnter

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 147 · prototype

```
void FCEFWebBrowserWindow::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602026)

<a id="sym-1602067"></a>

## FCEFWebBrowserWindow::OnDragOver

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 148 · prototype

```
FReply FCEFWebBrowserWindow::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602027)

<a id="sym-1602068"></a>

## FCEFWebBrowserWindow::OnDragLeave

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 149 · prototype

```
void FCEFWebBrowserWindow::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602028)

<a id="sym-1602069"></a>

## FCEFWebBrowserWindow::OnDrop

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 150 · prototype

```
FReply FCEFWebBrowserWindow::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602029)

<a id="sym-1602070"></a>

## FCEFWebBrowserWindow::CanGoBack

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 152 · prototype

```
bool FCEFWebBrowserWindow::CanGoBack() const
```

[Разбор связанной реализации](symbols-1602.md#sym-1601959)

<a id="sym-1602071"></a>

## FCEFWebBrowserWindow::GoBack

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 153 · prototype

```
void FCEFWebBrowserWindow::GoBack()
```

[Разбор связанной реализации](symbols-1602.md#sym-1601960)

<a id="sym-1602072"></a>

## FCEFWebBrowserWindow::CanGoForward

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 154 · prototype

```
bool FCEFWebBrowserWindow::CanGoForward() const
```

[Разбор связанной реализации](symbols-1602.md#sym-1601961)

<a id="sym-1602073"></a>

## FCEFWebBrowserWindow::GoForward

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 155 · prototype

```
void FCEFWebBrowserWindow::GoForward()
```

[Разбор связанной реализации](symbols-1602.md#sym-1601962)

<a id="sym-1602074"></a>

## FCEFWebBrowserWindow::IsLoading

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 156 · prototype

```
bool FCEFWebBrowserWindow::IsLoading() const
```

[Разбор связанной реализации](symbols-1602.md#sym-1601963)

<a id="sym-1602075"></a>

## FCEFWebBrowserWindow::Reload

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 157 · prototype

```
void FCEFWebBrowserWindow::Reload()
```

[Разбор связанной реализации](symbols-1602.md#sym-1601964)

<a id="sym-1602076"></a>

## FCEFWebBrowserWindow::StopLoad

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 158 · prototype

```
void FCEFWebBrowserWindow::StopLoad()
```

[Разбор связанной реализации](symbols-1602.md#sym-1601965)

<a id="sym-1602077"></a>

## FCEFWebBrowserWindow::ExecuteJavascript

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 159 · prototype

```
void FCEFWebBrowserWindow::ExecuteJavascript(const FString & Script)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601966)

<a id="sym-1602078"></a>

## FCEFWebBrowserWindow::CloseBrowser

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 160 · prototype

```
void FCEFWebBrowserWindow::CloseBrowser(bool bForce,bool bBlockTillClosed)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601967)

<a id="sym-1602079"></a>

## FCEFWebBrowserWindow::BindUObject

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 161 · prototype

```
void FCEFWebBrowserWindow::BindUObject(const FString & Name,UObject * Object,bool bIsPermanent=true)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602014)

<a id="sym-1602080"></a>

## FCEFWebBrowserWindow::UnbindUObject

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 162 · prototype

```
void FCEFWebBrowserWindow::UnbindUObject(const FString & Name,UObject * Object=nullptr,bool bIsPermanent=true)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602015)

<a id="sym-1602081"></a>

## FCEFWebBrowserWindow::BindInputMethodSystem

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 163 · prototype

```
void FCEFWebBrowserWindow::BindInputMethodSystem(ITextInputMethodSystem * TextInputMethodSystem)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602016)

<a id="sym-1602082"></a>

## FCEFWebBrowserWindow::UnbindInputMethodSystem

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 164 · prototype

```
void FCEFWebBrowserWindow::UnbindInputMethodSystem()
```

[Разбор связанной реализации](symbols-1603.md#sym-1602017)

<a id="sym-1602083"></a>

## FCEFWebBrowserWindow::GetLoadError

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 165 · prototype

```
int FCEFWebBrowserWindow::GetLoadError()
```

[Разбор связанной реализации](symbols-1602.md#sym-1601974)

<a id="sym-1602084"></a>

## FCEFWebBrowserWindow::SetIsDisabled

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 166 · prototype

```
void FCEFWebBrowserWindow::SetIsDisabled(bool bValue)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602005)

<a id="sym-1602085"></a>

## FCEFWebBrowserWindow::GetParentWindow

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 167 · prototype

```
TSharedPtr<SWindow> FCEFWebBrowserWindow::GetParentWindow() const
```

[Разбор связанной реализации](symbols-1603.md#sym-1602006)

<a id="sym-1602086"></a>

## FCEFWebBrowserWindow::SetParentWindow

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 168 · prototype

```
void FCEFWebBrowserWindow::SetParentWindow(TSharedPtr<SWindow> Window)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602007)

<a id="sym-1602087"></a>

## FCEFWebBrowserWindow::ShowFloatingCloseButton

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 169 · function

```
void FCEFWebBrowserWindow::ShowFloatingCloseButton(bool bShow,bool bDraggable)
```

AST · строки 169–171

```
170 Пустое тело функции.
```

<a id="sym-1602088"></a>

## FCEFWebBrowserWindow::DECLARE_DERIVED_EVENT

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 173 · prototype

```
FCEFWebBrowserWindow::DECLARE_DERIVED_EVENT(FCEFWebBrowserWindow,IWebBrowserWindow::FOnDocumentStateChanged,FOnDocumentStateChanged)
```

[Одноимённые определения макроса](macros.md#macro-266)

<a id="sym-1602089"></a>

## FCEFWebBrowserWindow::OnDocumentStateChanged

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 174 · function

```
FOnDocumentStateChanged & FCEFWebBrowserWindow::OnDocumentStateChanged()
```

Границы Ctags · строки 174–177

```
176 Возвращает DocumentStateChangedEvent
```

<a id="sym-1602090"></a>

## FCEFWebBrowserWindow::DECLARE_DERIVED_EVENT

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 179 · prototype

```
FCEFWebBrowserWindow::DECLARE_DERIVED_EVENT(FCEFWebBrowserWindow,IWebBrowserWindow::FOnTitleChanged,FOnTitleChanged)
```

[Одноимённые определения макроса](macros.md#macro-266)

<a id="sym-1602091"></a>

## FCEFWebBrowserWindow::OnTitleChanged

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 180 · function

```
FOnTitleChanged & FCEFWebBrowserWindow::OnTitleChanged()
```

Границы Ctags · строки 180–183

```
182 Возвращает TitleChangedEvent
```

<a id="sym-1602092"></a>

## FCEFWebBrowserWindow::DECLARE_DERIVED_EVENT

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 185 · prototype

```
FCEFWebBrowserWindow::DECLARE_DERIVED_EVENT(FCEFWebBrowserWindow,IWebBrowserWindow::FOnUrlChanged,FOnUrlChanged)
```

[Одноимённые определения макроса](macros.md#macro-266)

<a id="sym-1602093"></a>

## FCEFWebBrowserWindow::OnUrlChanged

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 186 · function

```
FOnUrlChanged & FCEFWebBrowserWindow::OnUrlChanged()
```

Границы Ctags · строки 186–189

```
188 Возвращает UrlChangedEvent
```

<a id="sym-1602094"></a>

## FCEFWebBrowserWindow::DECLARE_DERIVED_EVENT

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 191 · prototype

```
FCEFWebBrowserWindow::DECLARE_DERIVED_EVENT(FCEFWebBrowserWindow,IWebBrowserWindow::FOnToolTip,FOnToolTip)
```

[Одноимённые определения макроса](macros.md#macro-266)

<a id="sym-1602095"></a>

## FCEFWebBrowserWindow::OnToolTip

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 192 · function

```
FOnToolTip & FCEFWebBrowserWindow::OnToolTip()
```

Границы Ctags · строки 192–195

```
194 Возвращает ToolTipEvent
```

<a id="sym-1602096"></a>

## FCEFWebBrowserWindow::DECLARE_DERIVED_EVENT

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 197 · prototype

```
FCEFWebBrowserWindow::DECLARE_DERIVED_EVENT(FCEFWebBrowserWindow,IWebBrowserWindow::FOnNeedsRedraw,FOnNeedsRedraw)
```

[Одноимённые определения макроса](macros.md#macro-266)

<a id="sym-1602097"></a>

## FCEFWebBrowserWindow::OnNeedsRedraw

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 198 · function

```
FOnNeedsRedraw & FCEFWebBrowserWindow::OnNeedsRedraw()
```

Границы Ctags · строки 198–201

```
200 Возвращает NeedsRedrawEvent
```

<a id="sym-1602098"></a>

## FCEFWebBrowserWindow::OnBeforeBrowse

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 203 · function

```
FOnBeforeBrowse & FCEFWebBrowserWindow::OnBeforeBrowse()
```

Границы Ctags · строки 203–206

```
205 Возвращает BeforeBrowseDelegate
```

<a id="sym-1602099"></a>

## FCEFWebBrowserWindow::OnLoadUrl

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 208 · function

```
FOnLoadUrl & FCEFWebBrowserWindow::OnLoadUrl()
```

Границы Ctags · строки 208–211

```
210 Возвращает LoadUrlDelegate
```

<a id="sym-1602100"></a>

## FCEFWebBrowserWindow::OnCreateWindow

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 213 · function

```
FOnCreateWindow & FCEFWebBrowserWindow::OnCreateWindow()
```

Возвращает результат WebBrowserHandler->OnCreateWindow без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 213–216

```
215 Возвращает WebBrowserHandler->OnCreateWindow()
```

<a id="sym-1602101"></a>

## FCEFWebBrowserWindow::OnCloseWindow

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 218 · function

```
FOnCloseWindow & FCEFWebBrowserWindow::OnCloseWindow()
```

Границы Ctags · строки 218–221

```
220 Возвращает CloseWindowDelegate
```

<a id="sym-1602102"></a>

## FCEFWebBrowserWindow::OnFloatingCloseButtonPressed

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 223 · function

```
FOnFloatingCloseButtonPressed & FCEFWebBrowserWindow::OnFloatingCloseButtonPressed()
```

Границы Ctags · строки 223–226

```
225 Возвращает FloatingCloseButtonPressedDelegate
```

<a id="sym-1602103"></a>

## FCEFWebBrowserWindow::OnCursorQuery

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 228 · function

```
FCursorReply FCEFWebBrowserWindow::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent)
```

AST · строки 228–231

```
230 Возвращает Cursor == EMouseCursor::Default ? FCursorReply::Unhandled() : FCursorReply::Cursor(Cursor)
```

<a id="sym-1602104"></a>

## FCEFWebBrowserWindow::OnBeforePopup

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 233 · function

```
FOnBeforePopupDelegate & FCEFWebBrowserWindow::OnBeforePopup()
```

Возвращает результат WebBrowserHandler->OnBeforePopup без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 233–236

```
235 Возвращает WebBrowserHandler->OnBeforePopup()
```

<a id="sym-1602105"></a>

## FCEFWebBrowserWindow::OnBeforeResourceLoad

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 238 · function

```
FOnBeforeResourceLoadDelegate & FCEFWebBrowserWindow::OnBeforeResourceLoad()
```

Границы Ctags · строки 238–246

```
240 Если (!WebBrowserHandler->OnBeforeResourceLoad().IsBoundToObject(this))
242   Вызывает WebBrowserHandler->OnBeforeResourceLoad().BindSP(this, &FCEFWebBrowserWindow::HandleOnBeforeResourceLoad)
245 Возвращает BeforeResourceLoadDelegate
```

<a id="sym-1602106"></a>

## FCEFWebBrowserWindow::OnResourceLoadComplete

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 248 · function

```
FOnResourceLoadCompleteDelegate & FCEFWebBrowserWindow::OnResourceLoadComplete()
```

Границы Ctags · строки 248–256

```
250 Если (!WebBrowserHandler->OnResourceLoadComplete().IsBoundToObject(this))
252   Вызывает WebBrowserHandler->OnResourceLoadComplete().BindSP(this, &FCEFWebBrowserWindow::HandleOnResourceLoadComplete)
255 Возвращает ResourceLoadCompleteDelegate
```

<a id="sym-1602107"></a>

## FCEFWebBrowserWindow::OnConsoleMessage

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 258 · function

```
FOnConsoleMessageDelegate & FCEFWebBrowserWindow::OnConsoleMessage()
```

Границы Ctags · строки 258–266

```
260 Если (!WebBrowserHandler->OnConsoleMessage().IsBoundToObject(this))
262   Вызывает WebBrowserHandler->OnConsoleMessage().BindSP(this, &FCEFWebBrowserWindow::HandleOnConsoleMessage)
265 Возвращает ConsoleMessageDelegate
```

<a id="sym-1602108"></a>

## FCEFWebBrowserWindow::DECLARE_DERIVED_EVENT

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 268 · prototype

```
FCEFWebBrowserWindow::DECLARE_DERIVED_EVENT(FCEFWebBrowserWindow,IWebBrowserWindow::FOnShowPopup,FOnShowPopup)
```

[Одноимённые определения макроса](macros.md#macro-266)

<a id="sym-1602109"></a>

## FCEFWebBrowserWindow::OnShowPopup

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 269 · function

```
FOnShowPopup & FCEFWebBrowserWindow::OnShowPopup()
```

Границы Ctags · строки 269–272

```
271 Возвращает ShowPopupEvent
```

<a id="sym-1602110"></a>

## FCEFWebBrowserWindow::DECLARE_DERIVED_EVENT

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 274 · prototype

```
FCEFWebBrowserWindow::DECLARE_DERIVED_EVENT(FCEFWebBrowserWindow,IWebBrowserWindow::FOnDismissPopup,FOnDismissPopup)
```

[Одноимённые определения макроса](macros.md#macro-266)

<a id="sym-1602111"></a>

## FCEFWebBrowserWindow::OnDismissPopup

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 275 · function

```
FOnDismissPopup & FCEFWebBrowserWindow::OnDismissPopup()
```

Границы Ctags · строки 275–278

```
277 Возвращает DismissPopupEvent
```

<a id="sym-1602112"></a>

## FCEFWebBrowserWindow::OnShowDialog

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 280 · function

```
FOnShowDialog & FCEFWebBrowserWindow::OnShowDialog()
```

Границы Ctags · строки 280–283

```
282 Возвращает ShowDialogDelegate
```

<a id="sym-1602113"></a>

## FCEFWebBrowserWindow::OnDismissAllDialogs

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 285 · function

```
FOnDismissAllDialogs & FCEFWebBrowserWindow::OnDismissAllDialogs()
```

Границы Ctags · строки 285–288

```
287 Возвращает DismissAllDialogsDelegate
```

<a id="sym-1602114"></a>

## FCEFWebBrowserWindow::OnSuppressContextMenu

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 290 · function

```
FOnSuppressContextMenu & FCEFWebBrowserWindow::OnSuppressContextMenu()
```

Границы Ctags · строки 290–293

```
292 Возвращает SuppressContextMenuDelgate
```

<a id="sym-1602115"></a>

## FCEFWebBrowserWindow::OnDragWindow

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 295 · function

```
FOnDragWindow & FCEFWebBrowserWindow::OnDragWindow()
```

Границы Ctags · строки 295–298

```
297 Возвращает DragWindowDelegate
```

<a id="sym-1602116"></a>

## FCEFWebBrowserWindow::OnUnhandledKeyDown

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 300 · function

```
FOnUnhandledKeyDown & FCEFWebBrowserWindow::OnUnhandledKeyDown()
```

Границы Ctags · строки 300–303

```
302 Возвращает UnhandledKeyDownDelegate
```

<a id="sym-1602117"></a>

## FCEFWebBrowserWindow::OnUnhandledKeyUp

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 305 · function

```
FOnUnhandledKeyUp & FCEFWebBrowserWindow::OnUnhandledKeyUp()
```

Границы Ctags · строки 305–308

```
307 Возвращает UnhandledKeyUpDelegate
```

<a id="sym-1602118"></a>

## FCEFWebBrowserWindow::OnUnhandledKeyChar

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 310 · function

```
FOnUnhandledKeyChar & FCEFWebBrowserWindow::OnUnhandledKeyChar()
```

Границы Ctags · строки 310–313

```
312 Возвращает UnhandledKeyCharDelegate
```

<a id="sym-1602119"></a>

## FCEFWebBrowserWindow::GetCefBrowser

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 322 · prototype

```
CefRefPtr<CefBrowser> FCEFWebBrowserWindow::GetCefBrowser()
```

[Разбор связанной реализации](symbols-1602.md#sym-1601969)

Комментарий исходника

```
Used to obtain the internal CEF browser.

@return The bound CEF browser.
```

<a id="sym-1602120"></a>

## FCEFWebBrowserWindow::SetTitle

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 329 · prototype

```
void FCEFWebBrowserWindow::SetTitle(const CefString & InTitle)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601970)

Комментарий исходника

```
Sets the Title of this window.

@param InTitle The new title of this window.
```

<a id="sym-1602121"></a>

## FCEFWebBrowserWindow::SetUrl

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 336 · prototype

```
void FCEFWebBrowserWindow::SetUrl(const CefString & InUrl)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601971)

Комментарий исходника

```
Sets the url of this window.

@param InUrl The new url of this window.
```

<a id="sym-1602122"></a>

## FCEFWebBrowserWindow::SetToolTip

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 343 · prototype

```
void FCEFWebBrowserWindow::SetToolTip(const CefString & InToolTip)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601972)

Комментарий исходника

```
Sets the tool tip for this window.

@param InToolTip The text to show in the ToolTip. Empty string for no tool tip.
```

<a id="sym-1602123"></a>

## FCEFWebBrowserWindow::GetViewRect

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 351 · prototype

```
void FCEFWebBrowserWindow::GetViewRect(CefRect & Rect)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601973)

Комментарий исходника

```
Get the current proportions of this window.

@param Rect Reference to CefRect to store sizes.
@return Whether Rect was set up correctly.
```

<a id="sym-1602124"></a>

## FCEFWebBrowserWindow::NotifyDocumentError

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 354 · prototype

```
void FCEFWebBrowserWindow::NotifyDocumentError(CefLoadHandler::ErrorCode InErrorCode,const CefString & ErrorText,const CefString & FailedUrl)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601975)

Комментарий исходника

```
Notifies when document loading has failed.
```

<a id="sym-1602125"></a>

## FCEFWebBrowserWindow::NotifyDocumentError

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 357 · prototype

```
void FCEFWebBrowserWindow::NotifyDocumentError(int ErrorCode)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601976)

Комментарий исходника

```
Notifies clients that document loading has failed.
```

<a id="sym-1602126"></a>

## FCEFWebBrowserWindow::NotifyDocumentLoadingStateChange

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 364 · prototype

```
void FCEFWebBrowserWindow::NotifyDocumentLoadingStateChange(bool IsLoading)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601977)

Комментарий исходника

```
Notifies clients that the loading state of the document has changed.

@param IsLoading Whether the document is loading (false = completed).
```

<a id="sym-1602127"></a>

## FCEFWebBrowserWindow::OnPaint

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 375 · prototype

```
void FCEFWebBrowserWindow::OnPaint(CefRenderHandler::PaintElementType Type,const CefRenderHandler::RectList & DirtyRects,const void * Buffer,int Width,int Height)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601980)

Комментарий исходника

```
Called when there is an update to the rendered web page.

@param Type Paint type.
@param DirtyRects List of image areas that have been changed.
@param Buffer Pointer to the raw texture data.
@param Width Width of the texture.
@param Height Height of the texture.
```

<a id="sym-1602128"></a>

## FCEFWebBrowserWindow::OnAcceleratedPaint

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 384 · prototype

```
void FCEFWebBrowserWindow::OnAcceleratedPaint(CefRenderHandler::PaintElementType type,const CefRenderHandler::RectList & DirtyRects,const CefAcceleratedPaintInfo & Info)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601981)

Комментарий исходника

```
Called when there is an update to the rendered web page.

@param Type Paint type.
@param DirtyRects List of image areas that have been changed.
@param SharedHandle the handle for a D3D11 Texture2D that can be accessed via ID3D11Device using the OpenSharedResource method
```

<a id="sym-1602129"></a>

## FCEFWebBrowserWindow::OnCursorChange

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 391 · prototype

```
bool FCEFWebBrowserWindow::OnCursorChange(CefCursorHandle Cursor,cef_cursor_type_t Type,const CefCursorInfo & CustomCursorInfo)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601984)

Комментарий исходника

```
Called when cursor would change due to web browser interaction.

@param Cursor Handle to CEF mouse cursor.
```

<a id="sym-1602130"></a>

## FCEFWebBrowserWindow::OnProcessMessageReceived

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 401 · prototype

```
bool FCEFWebBrowserWindow::OnProcessMessageReceived(CefRefPtr<CefBrowser> Browser,CefRefPtr<CefFrame> frame,CefProcessId SourceProcess,CefRefPtr<CefProcessMessage> Message)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602013)

Комментарий исходника

```
Called when a message was received from the renderer process.

@param Browser The CefBrowser for this window.
@param SourceProcess The process id of the sender of the message. Currently always PID_RENDERER.
@param Message The actual message.
@return true if the message was handled, else false.
```

<a id="sym-1602131"></a>

## FCEFWebBrowserWindow::OnBeforeBrowse

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 413 · prototype

```
bool FCEFWebBrowserWindow::OnBeforeBrowse(CefRefPtr<CefBrowser> Browser,CefRefPtr<CefFrame> Frame,CefRefPtr<CefRequest> Request,bool user_gesture,bool bIsRedirect)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601987)

Комментарий исходника

```
Called before browser navigation.

@param Browser The CefBrowser for this window.
@param Frame The CefFrame the request came from.
@param Request The CefRequest containing web request info.
@param user_gesture true if the navigation was a result of a gesture, false otherwise.
@param bIsRedirect true if the navigation was a result of redirection, false otherwise.
@return true if the navigation was handled and no further processing of the navigation request should be disabled, false if the navigation should be handled by the default CEF implementation.
```

<a id="sym-1602132"></a>

## FCEFWebBrowserWindow::HandleOnBeforeResourceLoad

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 415 · prototype

```
void FCEFWebBrowserWindow::HandleOnBeforeResourceLoad(const CefString & URL,CefRequest::ResourceType Type,FRequestHeaders & AdditionalHeaders,const bool AllowUserCredentials)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601989)

<a id="sym-1602133"></a>

## FCEFWebBrowserWindow::HandleOnResourceLoadComplete

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 416 · prototype

```
void FCEFWebBrowserWindow::HandleOnResourceLoadComplete(const CefString & URL,CefRequest::ResourceType Type,CefResourceRequestHandler::URLRequestStatus Status,int64 ContentLength)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601990)

<a id="sym-1602134"></a>

## FCEFWebBrowserWindow::HandleOnConsoleMessage

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 417 · prototype

```
void FCEFWebBrowserWindow::HandleOnConsoleMessage(CefRefPtr<CefBrowser> Browser,cef_log_severity_t Level,const CefString & Message,const CefString & Source,int32 Line)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601992)

<a id="sym-1602135"></a>

## FCEFWebBrowserWindow::GetResourceContent

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 424 · prototype

```
TOptional<FString> FCEFWebBrowserWindow::GetResourceContent(CefRefPtr<CefFrame> Frame,CefRefPtr<CefRequest> Request)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601993)

Комментарий исходника

```
Called before loading a resource to allow overriding the content for a request.

@return string content representing the content to show for the URL or an unset value to fetch the URL normally.
```

<a id="sym-1602136"></a>

## FCEFWebBrowserWindow::SlateModifiersFromCefModifiers

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 429 · prototype

```
FModifierKeysState FCEFWebBrowserWindow::SlateModifiersFromCefModifiers(const CefKeyEvent & CefEvent)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601941)

Комментарий исходника

```
Convenience function to translate modifier keys from Cef keyboard event
```

<a id="sym-1602137"></a>

## FCEFWebBrowserWindow::OnUnhandledKeyEvent

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 434 · prototype

```
bool FCEFWebBrowserWindow::OnUnhandledKeyEvent(const CefKeyEvent & CefEvent)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601942)

Комментарий исходника

```
Called when browser reports a key event that was not handled by it
```

<a id="sym-1602138"></a>

## FCEFWebBrowserWindow::OnJSDialog

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 439 · prototype

```
bool FCEFWebBrowserWindow::OnJSDialog(CefJSDialogHandler::JSDialogType DialogType,const CefString & MessageText,const CefString & DefaultPromptText,CefRefPtr<CefJSDialogCallback> Callback,bool & OutSuppressMessage)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601943)

Комментарий исходника

```
Handle showing javascript dialogs
```

<a id="sym-1602139"></a>

## FCEFWebBrowserWindow::OnFileDialog

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 444 · prototype

```
bool FCEFWebBrowserWindow::OnFileDialog(CefDialogHandler::FileDialogMode Mode,const CefString & DialogTitle,const CefString & DefaultFilePath,const std::vector<CefString> & AcceptFilters,const std::vector<CefString> & AcceptExtensions,const std::vector<CefString> & AcceptDescriptions,CefRefPtr<CefFileDialogCallback> Callback)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601944)

Комментарий исходника

```
Handle showing the file select / upload dialogs
```

<a id="sym-1602140"></a>

## FCEFWebBrowserWindow::OnBeforeUnloadDialog

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 449 · prototype

```
bool FCEFWebBrowserWindow::OnBeforeUnloadDialog(const CefString & MessageText,bool IsReload,CefRefPtr<CefJSDialogCallback> Callback)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601945)

Комментарий исходника

```
Handle showing unload confirmation dialogs
```

<a id="sym-1602141"></a>

## FCEFWebBrowserWindow::OnResetDialogState

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 454 · prototype

```
void FCEFWebBrowserWindow::OnResetDialogState()
```

[Разбор связанной реализации](symbols-1602.md#sym-1601946)

Комментарий исходника

```
Notify when any and all pending dialogs should be canceled
```

<a id="sym-1602142"></a>

## FCEFWebBrowserWindow::OnRenderProcessTerminated

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 459 · prototype

```
void FCEFWebBrowserWindow::OnRenderProcessTerminated(CefRequestHandler::TerminationStatus Status)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601947)

Комментарий исходника

```
Called when render process was terminated abnormally.
```

<a id="sym-1602143"></a>

## FCEFWebBrowserWindow::RequestCreateWindow

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 468 · prototype

```
bool FCEFWebBrowserWindow::RequestCreateWindow(const TSharedRef<IWebBrowserWindow> & NewBrowserWindow,const TSharedPtr<IWebBrowserPopupFeatures> & BrowserPopupFeatures)
```

Комментарий исходника

```
Called when the browser requests a new UI window

@param NewBrowserWindow The web browser window to display in the new UI window.
@param BrowserPopupFeatures The popup features and settings for the browser window.
@return true if the UI window was created, false otherwise.
```

<a id="sym-1602144"></a>

## FCEFWebBrowserWindow::OnBrowserClosing

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 477 · prototype

```
void FCEFWebBrowserWindow::OnBrowserClosing()
```

[Разбор связанной реализации](symbols-1603.md#sym-1602018)

Комментарий исходника

```
Called once the browser begins closing procedures.
```

<a id="sym-1602145"></a>

## FCEFWebBrowserWindow::OnBrowserClosed

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 482 · prototype

```
void FCEFWebBrowserWindow::OnBrowserClosed()
```

[Разбор связанной реализации](symbols-1603.md#sym-1602019)

Комментарий исходника

```
Called once the browser is closed.
```

<a id="sym-1602146"></a>

## FCEFWebBrowserWindow::SetPopupMenuPosition

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 490 · prototype

```
void FCEFWebBrowserWindow::SetPopupMenuPosition(CefRect PopupSize)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602020)

Комментарий исходника

```
Called to set the popup menu position and size. For the accelerated paint path,
the size is used to pre-create the popup texture at the correct dimensions.

@param PopupSize The location and size of the popup widget.
```

<a id="sym-1602147"></a>

## FCEFWebBrowserWindow::ShowPopupMenu

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 497 · prototype

```
void FCEFWebBrowserWindow::ShowPopupMenu(bool bShow)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602021)

Комментарий исходника

```
Called to request that the popup widget is shown or hidden.

@param bShow true for showing the popup, false for hiding it.
```

<a id="sym-1602148"></a>

## FCEFWebBrowserWindow::OnImeCompositionRangeChanged

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 505 · prototype

```
void FCEFWebBrowserWindow::OnImeCompositionRangeChanged(CefRefPtr<CefBrowser> Browser,const CefRange & SelectionRange,const CefRenderHandler::RectList & CharacterBounds)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602022)

Комментарий исходника

```
Called when the IME composition DOM node has changed.
@param Browser The CefBrowser for this window.
@param SelectionRange The range of characters that have been selected.
@param CharacterBounds The bounds of each character in view coordinates.
```

<a id="sym-1602149"></a>

## FCEFWebBrowserWindow::OnTextSelectionChanged

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 516 · prototype

```
void FCEFWebBrowserWindow::OnTextSelectionChanged(CefRefPtr<CefBrowser> Browser,const CefString & SelectedText,const CefRange & SelectionRange)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602023)

Комментарий исходника

```
Called when the text selection has changed for a text field in a web page, used for IME.
@param Browser The CefBrowser for this window.
@param SelectedText The selected text.
@param SelectionRange The range of characters that have been selected.
```

<a id="sym-1602150"></a>

## FCEFWebBrowserWindow::UpdateDragRegions

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 521 · prototype

```
void FCEFWebBrowserWindow::UpdateDragRegions(const TArray<FWebBrowserDragRegion> & Regions)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602024)

<a id="sym-1602151"></a>

## FCEFWebBrowserWindow::GetCefKeyboardModifiers

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 531 · prototype

```
int32 FCEFWebBrowserWindow::GetCefKeyboardModifiers(const FKeyEvent & KeyEvent)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601994)

Комментарий исходника

```
Gets the Cef Keyboard Modifiers based on a Key Event.

@param KeyEvent The Key event.
@return Bits representing keyboard modifiers.
```

<a id="sym-1602152"></a>

## FCEFWebBrowserWindow::GetCefMouseModifiers

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 539 · prototype

```
int32 FCEFWebBrowserWindow::GetCefMouseModifiers(const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601995)

Комментарий исходника

```
Gets the Cef Mouse Modifiers based on a Mouse Event.

@param InMouseEvent The Mouse event.
@return Bits representing mouse modifiers.
```

<a id="sym-1602153"></a>

## FCEFWebBrowserWindow::GetCefInputModifiers

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 547 · prototype

```
int32 FCEFWebBrowserWindow::GetCefInputModifiers(const FInputEvent & InputEvent)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601997)

Комментарий исходника

```
Gets the Cef Input Modifiers based on an Input Event.

@param InputEvent The Input event.
@return Bits representing input modifiers.
```

<a id="sym-1602154"></a>

## FCEFWebBrowserWindow::CanSupportAcceleratedPaint

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 555 · prototype

```
bool FCEFWebBrowserWindow::CanSupportAcceleratedPaint()
```

[Разбор связанной реализации](symbols-1602.md#sym-1601998)

Комментарий исходника

```
Is this platform able to support the accelerated paint path for CEF. 

@return true if supported AND enabled on this platform, false otherwise.
```

<a id="sym-1602155"></a>

## FCEFWebBrowserWindow::UpdateCachedGeometry

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 561 · prototype

```
void FCEFWebBrowserWindow::UpdateCachedGeometry(const FGeometry & AllottedGeometry)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601999)

Комментарий исходника

```
Called from the WebBrowserViewport tick event. Allows us to cache the geometry and use it for coordinate transformations.
```

<a id="sym-1602156"></a>

## FCEFWebBrowserWindow::CheckTickActivity

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 566 · prototype

```
void FCEFWebBrowserWindow::CheckTickActivity()
```

[Разбор связанной реализации](symbols-1602.md#sym-1602000)

Комментарий исходника

```
Called from the WebBrowserSingleton tick event. Should test wether the widget got a tick from Slate last frame and set the state to hidden if not.
```

<a id="sym-1602157"></a>

## FCEFWebBrowserWindow::UpdateVideoBuffering

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 571 · prototype

```
void FCEFWebBrowserWindow::UpdateVideoBuffering()
```

[Разбор связанной реализации](symbols-1602.md#sym-1601982)

Комментарий исходника

```
Called from the engine tick.
```

<a id="sym-1602158"></a>

## FCEFWebBrowserWindow::GetProcessInfo

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 577 · prototype

```
CefRefPtr<CefDictionaryValue> FCEFWebBrowserWindow::GetProcessInfo()
```

[Разбор связанной реализации](symbols-1603.md#sym-1602008)

Комментарий исходника

```
Called on every browser window when CEF launches a new render process.
Used to ensure global JS objects are registered as soon as possible.
```

<a id="sym-1602159"></a>

## FCEFWebBrowserWindow::URLRequestAllowsCredentials

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 582 · function

```
bool FCEFWebBrowserWindow::URLRequestAllowsCredentials(const FString & URL) const
```

Возвращает результат WebBrowserHandler->URLRequestAllowsCredentials с аргументами URL. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 582–582

```
582 Возвращает WebBrowserHandler->URLRequestAllowsCredentials(URL)
```

<a id="sym-1602160"></a>

## FCEFWebBrowserWindow::SetCaptureCefFrames

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 588 · prototype

```
void FCEFWebBrowserWindow::SetCaptureCefFrames(const bool bValue)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602009)

Комментарий исходника

```
Whether we should use a workaround for this bug -
https://github.com/chromiumembedded/cef/issues/3826
```

<a id="sym-1602161"></a>

## FCEFWebBrowserWindow::HasResizeBug

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 593 · prototype

```
bool FCEFWebBrowserWindow::HasResizeBug() const
```

[Разбор связанной реализации](symbols-1603.md#sym-1602010)

Комментарий исходника

```
Whether the CEF version we're using has a resize bug that sometimes requires requesting new frames after a resize.
```

<a id="sym-1602162"></a>

## FCEFWebBrowserWindow::IsCefResizeNeeded

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 598 · prototype

```
bool FCEFWebBrowserWindow::IsCefResizeNeeded() const
```

[Разбор связанной реализации](symbols-1603.md#sym-1602011)

Комментарий исходника

```
Indicates a CEF resize is needed, using heuristics to avoid too many resize requests during an active drag-resize.
```

<a id="sym-1602163"></a>

## FCEFWebBrowserWindow::RequestCefResize

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 603 · prototype

```
void FCEFWebBrowserWindow::RequestCefResize()
```

[Разбор связанной реализации](symbols-1603.md#sym-1602012)

Комментарий исходника

```
Requests a resize of the CEF webview to ViewportSize
```

<a id="sym-1602164"></a>

## FCEFWebBrowserWindow::GetRenderer

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 608 · prototype

```
FSlateRenderer * const FCEFWebBrowserWindow::GetRenderer()
```

[Разбор связанной реализации](symbols-1602.md#sym-1601978)

Комментарий исходника

```
@return the currently valid renderer, if available
```

<a id="sym-1602165"></a>

## FCEFWebBrowserWindow::HandleRenderingError

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 611 · prototype

```
void FCEFWebBrowserWindow::HandleRenderingError()
```

[Разбор связанной реализации](symbols-1602.md#sym-1601979)

Комментарий исходника

```
Checks whether an error with the renderer occurred and handles it if one has
```

<a id="sym-1602166"></a>

## FCEFWebBrowserWindow::ReleaseTextures

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 614 · prototype

```
void FCEFWebBrowserWindow::ReleaseTextures()
```

[Разбор связанной реализации](symbols-1602.md#sym-1601919)

Комментарий исходника

```
Releases the updatable textures
```

<a id="sym-1602167"></a>

## FCEFWebBrowserWindow::CreateInitialTextures

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 617 · prototype

```
bool FCEFWebBrowserWindow::CreateInitialTextures()
```

[Разбор связанной реализации](symbols-1602.md#sym-1601921)

Комментарий исходника

```
Creates the initial updatable textures
```

<a id="sym-1602168"></a>

## FCEFWebBrowserWindow::RequestNavigationInternal

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 620 · prototype

```
void FCEFWebBrowserWindow::RequestNavigationInternal(FString Url,FString Contents)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602001)

Комментарий исходника

```
Executes or defers a LoadUrl navigation
```

<a id="sym-1602169"></a>

## FCEFWebBrowserWindow::HasPendingNavigation

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 623 · prototype

```
bool FCEFWebBrowserWindow::HasPendingNavigation()
```

[Разбор связанной реализации](symbols-1603.md#sym-1602002)

Комментарий исходника

```
Specifies whether or not we have a pending deferred navigation
```

<a id="sym-1602170"></a>

## FCEFWebBrowserWindow::ProcessPendingNavigation

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 626 · prototype

```
void FCEFWebBrowserWindow::ProcessPendingNavigation()
```

[Разбор связанной реализации](symbols-1603.md#sym-1602003)

Комментарий исходника

```
Executes navigation on a pending deferred navigation
```

<a id="sym-1602171"></a>

## FCEFWebBrowserWindow::SetIsHidden

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 629 · prototype

```
void FCEFWebBrowserWindow::SetIsHidden(bool bValue)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602004)

Комментарий исходника

```
Helper that calls WasHidden on the CEF host object when the value changes
```

<a id="sym-1602172"></a>

## FCEFWebBrowserWindow::PopulateCefKeyEvent

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 632 · prototype

```
void FCEFWebBrowserWindow::PopulateCefKeyEvent(const FKeyEvent & InKeyEvent,CefKeyEvent & OutKeyEvent)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601936)

Комментарий исходника

```
Used by the key down and up handlers to convert Slate key events to the CEF equivalent.
```

<a id="sym-1602173"></a>

## FCEFWebBrowserWindow::GetCefMouseEvent

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 635 · prototype

```
CefMouseEvent FCEFWebBrowserWindow::GetCefMouseEvent(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent,bool bIsPopup)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601996)

Комментарий исходника

```
Used to convert a FPointerEvent to a CefMouseEvent
```

<a id="sym-1602174"></a>

## FCEFWebBrowserWindow::IsInDragRegion

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 638 · prototype

```
bool FCEFWebBrowserWindow::IsInDragRegion(const FIntPoint & Point)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602025)

Комментарий исходника

```
Specifies whether or not a point falls within any tagged drag regions that are draggable.
```

<a id="sym-1602175"></a>

## FCEFWebBrowserWindow::BlockInputInDirectHwndMode

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 640 · prototype

```
bool FCEFWebBrowserWindow::BlockInputInDirectHwndMode() const
```

[Разбор связанной реализации](symbols-1602.md#sym-1601926)

<a id="sym-1602176"></a>

## FCEFWebBrowserWindow::LoadCustomCEF3Cursor

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindow.h, строка 644 · prototype

```
bool FCEFWebBrowserWindow::LoadCustomCEF3Cursor(cef_cursor_type_t Type)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601983)

Комментарий исходника

```
manually load cursor icons from the CEF3 dll if needed, working around a CEF3 bug
```

<a id="sym-1602177"></a>

## GetDXGIAdapterFromRHI

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindowRHIHelper.cpp, строка 29 · function

```
TComPtr<IDXGIAdapter> GetDXGIAdapterFromRHI()
```

AST · строки 29–68

```
31 Объявляет — TComPtr<IDXGIAdapter> DXGIAdapter;
33 Ветка препроцессора — #if WITH_ENGINE
34   Объявляет — const ERHIInterfaceType RHIType = GDynamicRHI ? GDynamicRHI->GetInterfaceType() : ERHIInterfaceType::Hidden;
35   Если (RHIType == ERHIInterfaceType::D3D11)
37     Объявляет — TComPtr<IDXGIDevice> DXGIDevice;
38     Если (HRESULT Hr = GetID3D11DynamicRHI()->RHIGetDevice()->QueryInterface(IID_PPV_ARGS(&DXGIDevice)); FAILED(Hr))
40       Вызывает UE_LOGF(LogWebBrowser, Error, "GetDXGIAdapter() - - ID3D11Device::QueryInterface 0x%x", Hr)
41       Возвращает DXGIAdapter
43     Если (HRESULT Hr = DXGIDevice->GetAdapter(&DXGIAdapter); FAILED(Hr))
45       Вызывает UE_LOGF(LogWebBrowser, Error, "GetDXGIAdapter() - - IDXGIDevice::GetAdapter 0x%x", Hr)
46       Возвращает DXGIAdapter
49   Иначе
49     Если (RHIType == ERHIInterfaceType::D3D12)
51       Объявляет — const LUID Luid = GetID3D12DynamicRHI()->RHIGetDevice_NoMGPU()->GetAdapterLuid();
53       Объявляет — TComPtr<IDXGIFactory4> DXGIFactory;
54       Если (HRESULT Hr = CreateDXGIFactory1(IID_PPV_ARGS(&DXGIFactory)); FAILED(Hr))
56         Вызывает UE_LOGF(LogWebBrowser, Error, "GetDXGIAdapter() - - CreateDXGIFactory1 0x%x", Hr)
57         Возвращает DXGIAdapter
59       Если (HRESULT Hr = DXGIFactory->EnumAdapterByLuid(Luid, IID_PPV_ARGS(&DXGIAdapter)); FAILED(Hr))
61         Вызывает UE_LOGF(LogWebBrowser, Error, "GetDXGIAdapter() - - IDXGIFactory4::EnumAdapterByLuid 0x%x", Hr)
62         Возвращает DXGIAdapter
67 Возвращает DXGIAdapter
```

<a id="sym-1602178"></a>

## FCEFWebBrowserWindowRHIHelper::FCEFWebBrowserWindowRHIHelper

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindowRHIHelper.cpp, строка 72 · function

```
FCEFWebBrowserWindowRHIHelper::FCEFWebBrowserWindowRHIHelper()
```

AST · строки 72–93

```
74 Ветка препроцессора — #if WITH_ENGINE
75   Ветка препроцессора — #if PLATFORM_WINDOWS
77     Объявляет — TComPtr<IDXGIAdapter> DXGIAdapter = GetDXGIAdapterFromRHI();
79     Объявляет — const D3D_FEATURE_LEVEL FeatureLevels[] = { D3D_FEATURE_LEVEL_11_1, D3D_FEATURE_LEVEL_11_0, };
85     Если (HRESULT Hr = D3D11CreateDevice(DXGIAdapter.Get(), DXGIAdapter.Get() ? D3D_DRIVER_TYPE_UNKNOWN : D3D_DRIVER_TYPE_HARDWARE, nullptr, 0, FeatureLevels, UE_ARRAY_COUNT(FeatureLevels), D3D11_SDK_VERSION, &D3D11Device, nullptr, &D3D11DeviceContext); FAILED(Hr))
88       Вызывает UE_LOGF(LogWebBrowser, Error, "FCEFWebBrowserWindowRHIHelper::FCEFWebBrowserWindowRHIHelper() - - D3D11CreateDevice 0x%x", Hr)
89       Завершает вызов без значения
```

<a id="sym-1602179"></a>

## FCEFWebBrowserWindowRHIHelper::BUseSupportedRHIRenderer

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindowRHIHelper.cpp, строка 95 · function

```
bool FCEFWebBrowserWindowRHIHelper::BUseSupportedRHIRenderer()
```

AST · строки 95–107

```
97 Ветка препроцессора — #if WITH_ENGINE
98   Вызывает checkf(GDynamicRHI, TEXT("WebBrowserWindow is instantiated before GDynamicRHI is initialized! CEF requires RHI resources to be available for accelerated rendering, please delay the instantiation."))
99   Объявляет — const ERHIInterfaceType RHIType = GDynamicRHI ? GDynamicRHI->GetInterfaceType() : ERHIInterfaceType::Hidden;
101   Возвращает (RHIType == ERHIInterfaceType::D3D11 || RHIType == ERHIInterfaceType::D3D12) // Disable during automation as the GPU process often fails to initialize on build machines && !GIsAutomationTesting && !GIsBuildMachine
104   Ветка препроцессора — #else
105     Возвращает false
```

<a id="sym-1602180"></a>

## FCEFWebBrowserWindowRHIHelper::GetRHIAdapterLuid

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindowRHIHelper.cpp, строка 109 · function

```
uint64_t FCEFWebBrowserWindowRHIHelper::GetRHIAdapterLuid()
```

AST · строки 109–137

```
111 Объявляет — uint64_t AdapterLuid = 0;
113 Ветка препроцессора — #if WITH_ENGINE
114   Ветка препроцессора — #if PLATFORM_WINDOWS
115     Объявляет — LUID Luid = {};
116     Вызывает checkf(GDynamicRHI, TEXT("WebBrowserModule is instantiated before GDynamicRHI is initialized! CEF requires RHI resources to be available for accelerated rendering, please delay the instantiation."))
117     Объявляет — const ERHIInterfaceType RHIType = GDynamicRHI ? GDynamicRHI->GetInterfaceType() : ERHIInterfaceType::Hidden;
118     Если (RHIType == ERHIInterfaceType::D3D11)
120       Объявляет — TComPtr<IDXGIAdapter> DXGIAdapter = GetDXGIAdapterFromRHI();
121       Объявляет — DXGI_ADAPTER_DESC Desc = {};
122       Если (DXGIAdapter.IsValid() && SUCCEEDED(DXGIAdapter->GetDesc(&Desc)))
124         Записывает в Luid значение Desc.AdapterLuid
127     Иначе
127       Если (RHIType == ERHIInterfaceType::D3D12)
129         Записывает в Luid значение GetID3D12DynamicRHI()->RHIGetDevice_NoMGPU()->GetAdapterLuid()
132     Записывает в AdapterLuid значение (static_cast<uint64_t>(Luid.HighPart) << 32) | static_cast<uint64_t>(Luid.LowPart)
136 Возвращает AdapterLuid
```

<a id="sym-1602181"></a>

## FCEFWebBrowserWindowRHIHelper::CreateSlateUpdatableTexture

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindowRHIHelper.cpp, строка 139 · function

```
FSlateUpdatableTexture * FCEFWebBrowserWindowRHIHelper::CreateSlateUpdatableTexture(const FIntPoint & TextureSize)
```

AST · строки 139–153

```
141 Ветка препроцессора — #if WITH_ENGINE
142   Ветка препроцессора — #if PLATFORM_WINDOWS
144     Объявляет — FSlateTexture2DRHIRef* SlateTexture = new FSlateTexture2DRHIRef(TextureSize.X, TextureSize.Y, PF_B8G8R8A8, nullptr, ETextureCreateFlags::Shared | ETextureCreateFlags::RenderTargetable, true);
145     Вызывает BeginInitResource(SlateTexture)
146     Возвращает SlateTexture
147     Ветка препроцессора — #else
148       Возвращает nullptr
150   Ветка препроцессора — #else
151     Возвращает nullptr
```

<a id="sym-1602182"></a>

## FCEFWebBrowserWindowRHIHelper::ReleaseSlateUpdatableTexture

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindowRHIHelper.cpp, строка 155 · function

```
void FCEFWebBrowserWindowRHIHelper::ReleaseSlateUpdatableTexture(FSlateUpdatableTexture * SlateTexture)
```

AST · строки 155–168

```
157 Ветка препроцессора — #if WITH_ENGINE
158   Ветка препроцессора — #if PLATFORM_WINDOWS
159     Если (!SlateTexture)
161       Завершает вызов без значения
164     Вызывает SlateTextureHandles.Remove(SlateTexture)
165     Вызывает SlateTexture->Cleanup()
```

<a id="sym-1602183"></a>

## FCEFWebBrowserWindowRHIHelper::ResizeSlateUpdatableTexture

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindowRHIHelper.cpp, строка 170 · function

```
FSlateUpdatableTexture * FCEFWebBrowserWindowRHIHelper::ResizeSlateUpdatableTexture(FSlateUpdatableTexture * SlateTexture,const FIntPoint & TextureSize)
```

AST · строки 170–223

```
172 Ветка препроцессора — #if WITH_ENGINE
173   Ветка препроцессора — #if PLATFORM_WINDOWS
174     Если (!SlateTexture)
176       Вызывает UE_LOGF(LogWebBrowser, Error, "FCEFWebBrowserWindowRHIHelper::ResizeSlateUpdatableTexture() - invalid SlateTexture!")
177       Возвращает nullptr
180     Если (TextureSize.X <= 0 || TextureSize.Y <= 0)
182       Вызывает UE_LOGF(LogWebBrowser, Error, "FCEFWebBrowserWindowRHIHelper::ResizeSlateUpdatableTexture() - invalid SlateTexture!")
183       Возвращает nullptr
186     Если (!EnsureShareable(SlateTexture))
188       Вызывает UE_LOGF(LogWebBrowser, Error, "FCEFWebBrowserWindowRHIHelper::ResizeSlateUpdatableTexture() - SlateTexture not shareable!")
189       Вызывает ReleaseSlateUpdatableTexture(SlateTexture)
190       Возвращает nullptr
193     Если (SlateTexture->GetSlateResource()->GetWidth() == TextureSize.X && SlateTexture->GetSlateResource()->GetHeight() == TextureSize.Y)
195       Возвращает SlateTexture
198     Объявляет — FSlateUpdatableTexture* NewSlateTexture = CreateSlateUpdatableTexture(TextureSize);
200     Вызывает FlushRenderingCommands()
202     Объявляет — FIntRect DirtyRect = { 0, 0, std::min(static_cast<int>(SlateTexture->GetSlateResource()->GetWidth()), TextureSize.X), std::min(static_cast<int>(SlateTexture->GetSlateResource()->GetHeight()), TextureSize.Y) };
209     Если (!CopySharedTextureSync(NewSlateTexture, (HANDLE)SlateTextureHandles.FindRef(SlateTexture).Get(), DirtyRect))
211       Вызывает UE_LOGF(LogWebBrowser, Error, "FCEFWebBrowserWindowRHIHelper::ResizeSlateUpdatableTexture() - Failed to copy SlateTexture into NewSlateTexture!")
214     Вызывает ReleaseSlateUpdatableTexture(SlateTexture)
216     Возвращает NewSlateTexture
217     Ветка препроцессора — #else
218       Возвращает nullptr
220   Ветка препроцессора — #else
221     Возвращает nullptr
```

<a id="sym-1602184"></a>

## FCEFWebBrowserWindowRHIHelper::EnsureShareable

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindowRHIHelper.cpp, строка 225 · function

```
bool FCEFWebBrowserWindowRHIHelper::EnsureShareable(FSlateUpdatableTexture * SlateTexture)
```

AST · строки 225–293

```
227 Ветка препроцессора — #if WITH_ENGINE
228   Если (!SlateTexture)
230     Вызывает UE_LOGF(LogWebBrowser, Error, "FCEFWebBrowserWindowRHIHelper::EnsureShareable() - Invalid SlateTexture")
231     Возвращает false
234   Если (TSharedPtr<void>* HandlePtr = SlateTextureHandles.Find(SlateTexture); HandlePtr)
237     Возвращает HandlePtr->Get() != nullptr
240   Ветка препроцессора — #if PLATFORM_WINDOWS
241     Объявляет — FTextureRHIRef Slate2DRef = static_cast<FSlateTexture2DRHIRef*>(SlateTexture)->GetRHIRef();
242     Если (!Slate2DRef.IsValid() || !Slate2DRef->GetNativeResource())
245       Вызывает UE_LOGF(LogWebBrowser, Error, "FCEFWebBrowserWindowRHIHelper::EnsureShareable() - SlateTexture is not ready!")
246       Возвращает false
249     Объявляет — HANDLE SharedHandle = nullptr;
252     Объявляет — const ERHIInterfaceType RHIType = GDynamicRHI ? GDynamicRHI->GetInterfaceType() : ERHIInterfaceType::Hidden;
253     Если (RHIType == ERHIInterfaceType::D3D11)
255       Объявляет — TComPtr<IDXGIResource> DXGIResource;
256       Если (HRESULT Hr = static_cast<ID3D11Texture2D*>(Slate2DRef->GetNativeResource())->QueryInterface(IID_PPV_ARGS(&DXGIResource)); FAILED(Hr))
258         Вызывает UE_LOGF(LogWebBrowser, Error, "FCEFWebBrowserWindowRHIHelper::EnsureShareable() - - ID3D11Texture2D::QueryInterface 0x%x", Hr)
260       Иначе
260         Если (Hr = DXGIResource->GetSharedHandle(&SharedHandle); FAILED(Hr))
262           Вызывает UE_LOGF(LogWebBrowser, Error, "FCEFWebBrowserWindowRHIHelper::EnsureShareable() - - IDXGIResource::GetSharedHandle 0x%x", Hr)
266       Вызывает SlateTextureHandles.Add(SlateTexture, MakeShareable(SharedHandle, [](HANDLE _LegacySharedHandle) {}))
268     Иначе
268       Если (RHIType == ERHIInterfaceType::D3D12)
270         Если (HRESULT Hr = GetID3D12DynamicRHI()->RHIGetDevice_NoMGPU()->CreateSharedHandle(static_cast<ID3D12Resource*>(Slate2DRef->GetNativeResource()), NULL, GENERIC_ALL, NULL, &SharedHandle); FAILED(Hr))
272           Вызывает UE_LOGF(LogWebBrowser, Error, "FCEFWebBrowserWindowRHIHelper::EnsureShareable() - - ID3D12Device::CreateSharedHandle 0x%x", Hr)
276         Вызывает SlateTextureHandles.Add(SlateTexture, MakeShareable(SharedHandle, [](HANDLE _NTSharedHandle) { if (_NTSharedHandle) { CloseHandle(_NTSharedHandle); } }))
285     Возвращает SharedHandle != nullptr
286     Ветка препроцессора — #else
287       Возвращает false
289   Ветка препроцессора — #else
290     Возвращает false
```

<a id="sym-1602185"></a>

## FCEFWebBrowserWindowRHIHelper::EnsureShareable::__anonc18aab8c0102

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindowRHIHelper.cpp, строка 266 · function

```
FCEFWebBrowserWindowRHIHelper::EnsureShareable::__anonc18aab8c0102(HANDLE _LegacySharedHandle)
```

Лямбда AST · строки 266–266

```
266 Захват лямбды — []
266 Пустое тело функции.
```

<a id="sym-1602186"></a>

## FCEFWebBrowserWindowRHIHelper::EnsureShareable::__anonc18aab8c0202

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindowRHIHelper.cpp, строка 277 · function

```
FCEFWebBrowserWindowRHIHelper::EnsureShareable::__anonc18aab8c0202(HANDLE _NTSharedHandle)
```

Лямбда AST · строки 277–282

```
276 Захват лямбды — []
278 Если (_NTSharedHandle)
280   Вызывает CloseHandle(_NTSharedHandle)
```

<a id="sym-1602187"></a>

## FCEFWebBrowserWindowRHIHelper::CopySharedTextureSync

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindowRHIHelper.cpp, строка 295 · function

```
bool FCEFWebBrowserWindowRHIHelper::CopySharedTextureSync(FSlateUpdatableTexture * SlateTexture,void * SharedHandle,const FIntRect & DirtyIn)
```

AST · строки 295–418

```
297 Ветка препроцессора — #if WITH_ENGINE
298   Если (!EnsureShareable(SlateTexture))
300     Возвращает false
303   Ветка препроцессора — #if PLATFORM_WINDOWS
304     Если (!D3D11Device.IsValid() || !D3D11DeviceContext.IsValid())
306       Возвращает false
309     Объявляет — TComPtr<ID3D11Device1> D3D11Device1;
310     Если (HRESULT Hr = D3D11Device->QueryInterface(IID_PPV_ARGS(&D3D11Device1)); FAILED(Hr))
312       Вызывает UE_LOGF(LogWebBrowser, Error, "FCEFWebBrowserWindowRHIHelper::CopySharedTextureSync() - - ID3D11Device::QueryInterface 0x%x", Hr)
313       Возвращает false
316     Объявляет — TComPtr<ID3D11Texture2D> SourceTexture;
317     Если (HRESULT Hr = D3D11Device1->OpenSharedResource1((HANDLE)SharedHandle, IID_PPV_ARGS(&SourceTexture)); FAILED(Hr))
320       Если (HRESULT Hr2 = D3D11Device1->OpenSharedResource((HANDLE)SharedHandle, IID_PPV_ARGS(&SourceTexture)); FAILED(Hr2))
322         Вызывает UE_LOGF(LogWebBrowser, Error, "FCEFWebBrowserWindowRHIHelper::CopySharedTextureSync() - - ID3D11Device1::OpenSharedResource[1] 0x%x [0x%x]", Hr2, Hr)
323         Возвращает false
327     Объявляет — TComPtr<ID3D11Texture2D> DestTexture;
328     Объявляет — const ERHIInterfaceType RHIType = GDynamicRHI ? GDynamicRHI->GetInterfaceType() : ERHIInterfaceType::Hidden;
329     Если (RHIType == ERHIInterfaceType::D3D11)
331       Если (HRESULT Hr = D3D11Device->OpenSharedResource((HANDLE)SlateTextureHandles.FindRef(SlateTexture).Get(), IID_PPV_ARGS(&DestTexture)); FAILED(Hr))
333         Вызывает UE_LOGF(LogWebBrowser, Error, "FCEFWebBrowserWindowRHIHelper::CopySharedTextureSync() - - ID3D11Device::OpenSharedResource 0x%x", Hr)
334         Возвращает false
337     Иначе
337       Если (RHIType == ERHIInterfaceType::D3D12)
339         Если (HRESULT Hr = D3D11Device1->OpenSharedResource1((HANDLE)SlateTextureHandles.FindRef(SlateTexture).Get(), IID_PPV_ARGS(&DestTexture)); FAILED(Hr))
341           Вызывает UE_LOGF(LogWebBrowser, Error, "FCEFWebBrowserWindowRHIHelper::CopySharedTextureSync() - - ID3D11Device1::OpenSharedResource1 0x%x", Hr)
342           Возвращает false
347     Объявляет — D3D11_TEXTURE2D_DESC SourceTextureDesc = {};
348     Вызывает SourceTexture->GetDesc(&SourceTextureDesc)
349     Объявляет — D3D11_TEXTURE2D_DESC DestTextureDesc = {};
350     Вызывает DestTexture->GetDesc(&DestTextureDesc)
352     Объявляет — D3D11_BOX SourceDirtyBox = {};
353     Записывает в SourceDirtyBox.left значение std::max(0, DirtyIn.Min.X)
354     Записывает в SourceDirtyBox.right значение std::min({ static_cast<int>(SourceTextureDesc.Width), static_cast<int>(DestTextureDesc.Width), std::max(0, DirtyIn.Max.X) })
355     Записывает в SourceDirtyBox.top значение std::max(0, DirtyIn.Min.Y)
356     Записывает в SourceDirtyBox.bottom значение std::min({ static_cast<int>(SourceTextureDesc.Height), static_cast<int>(DestTextureDesc.Height), std::max(0, DirtyIn.Max.Y) })
357     Записывает в SourceDirtyBox.front значение 0
358     Записывает в SourceDirtyBox.back значение 1
360     Если (SourceDirtyBox.right <= SourceDirtyBox.left || SourceDirtyBox.bottom <= SourceDirtyBox.top)
362       Возвращает false
365     Вызывает D3D11DeviceContext->CopySubresourceRegion( DestTexture.Get(), 0, // pDstResource, DstSubresource SourceDirtyBox.left, SourceDirtyBox.top, 0, // DstX, DstY, DstZ SourceTexture.Get(), 0, // pSrcResource, SrcSubresource &SourceDirtyBox // pSrcBox )
373     Вызывает D3D11DeviceContext->Flush()
376     Объявляет — D3D11_QUERY_DESC QueryDesc = {};
377     Записывает в QueryDesc.Query значение D3D11_QUERY_EVENT
378     Объявляет — TComPtr<ID3D11Query> Query;
379     Если (HRESULT Hr = D3D11Device1->CreateQuery(&QueryDesc, &Query); FAILED(Hr))
381       Вызывает UE_LOGF(LogWebBrowser, Error, "FCEFWebBrowserWindowRHIHelper::CopySharedTextureSync() - ID3D11Device1::CreateQuery 0x%x", Hr)
382       Возвращает false
384     Вызывает D3D11DeviceContext->End(Query.Get())
385     Объявляет — BOOL bIsDone = false;
386     Объявляет — HRESULT Hr = S_OK;
387     Цикл — for (;;)
389       Записывает в Hr значение D3D11DeviceContext->GetData(Query.Get(), &bIsDone, sizeof(bIsDone), 0)
390       Если (FAILED(Hr))
392         Вызывает UE_LOGF(LogWebBrowser, Error, "FCEFWebBrowserWindowRHIHelper::CopySharedTextureSync() - ID3D11DeviceContext::GetData  0x%x", Hr)
393         Возвращает false
397       Если (Hr == S_OK && bIsDone)
399         Выходит из ближайшего цикла или switch — break;
403       Если (!SwitchToThread())
405         Вызывает Sleep(0)
409     Возвращает true
410     Ветка препроцессора — #else
411       Вызывает UE_LOGF(LogWebBrowser, Error, "FCEFWebBrowserWindowRHIHelper::CopySharedTextureSync() - missing implementation")
412       Возвращает false
414   Ветка препроцессора — #else
415     Вызывает UE_LOGF(LogWebBrowser, Error, "FCEFWebBrowserWindowRHIHelper::CopySharedTextureSync() - unsupported usage, RHI renderer but missing engine")
416     Возвращает false
```

<a id="sym-1602188"></a>

## FCEFWebBrowserWindowRHIHelper::FCEFWebBrowserWindowRHIHelper

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindowRHIHelper.h, строка 28 · prototype

```
FCEFWebBrowserWindowRHIHelper::FCEFWebBrowserWindowRHIHelper()
```

[Разбор связанной реализации](symbols-1603.md#sym-1602178)

<a id="sym-1602189"></a>

## FCEFWebBrowserWindowRHIHelper::~FCEFWebBrowserWindowRHIHelper

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindowRHIHelper.h, строка 29 · prototype

```
FCEFWebBrowserWindowRHIHelper::~FCEFWebBrowserWindowRHIHelper()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1602190"></a>

## FCEFWebBrowserWindowRHIHelper::BUseSupportedRHIRenderer

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindowRHIHelper.h, строка 31 · prototype

```
bool FCEFWebBrowserWindowRHIHelper::BUseSupportedRHIRenderer()
```

[Разбор связанной реализации](symbols-1603.md#sym-1602179)

<a id="sym-1602191"></a>

## FCEFWebBrowserWindowRHIHelper::GetRHIAdapterLuid

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindowRHIHelper.h, строка 32 · prototype

```
uint64_t FCEFWebBrowserWindowRHIHelper::GetRHIAdapterLuid()
```

[Разбор связанной реализации](symbols-1603.md#sym-1602180)

<a id="sym-1602192"></a>

## FCEFWebBrowserWindowRHIHelper::CreateSlateUpdatableTexture

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindowRHIHelper.h, строка 35 · prototype

```
FSlateUpdatableTexture * FCEFWebBrowserWindowRHIHelper::CreateSlateUpdatableTexture(const FIntPoint & TextureSize)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602181)

<a id="sym-1602193"></a>

## FCEFWebBrowserWindowRHIHelper::ReleaseSlateUpdatableTexture

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindowRHIHelper.h, строка 36 · prototype

```
void FCEFWebBrowserWindowRHIHelper::ReleaseSlateUpdatableTexture(FSlateUpdatableTexture * SlateTexture)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602182)

<a id="sym-1602194"></a>

## FCEFWebBrowserWindowRHIHelper::ResizeSlateUpdatableTexture

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindowRHIHelper.h, строка 37 · prototype

```
FSlateUpdatableTexture * FCEFWebBrowserWindowRHIHelper::ResizeSlateUpdatableTexture(FSlateUpdatableTexture * SlateTexture,const FIntPoint & TextureSize)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602183)

<a id="sym-1602195"></a>

## FCEFWebBrowserWindowRHIHelper::CopySharedTextureSync

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindowRHIHelper.h, строка 39 · prototype

```
bool FCEFWebBrowserWindowRHIHelper::CopySharedTextureSync(FSlateUpdatableTexture * SlateTexture,void * SharedHandle,const FIntRect & DirtyIn)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602187)

<a id="sym-1602196"></a>

## FCEFWebBrowserWindowRHIHelper::EnsureShareable

Source/Runtime/WebBrowser/Private/CEF/CEFWebBrowserWindowRHIHelper.h, строка 42 · prototype

```
bool FCEFWebBrowserWindowRHIHelper::EnsureShareable(FSlateUpdatableTexture * SlateTexture)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602184)

<a id="sym-1602197"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/WebBrowser/Private/MobileJS/MobileJSScripting.cpp, строка 20 · prototype

```
DEFINE_LOG_CATEGORY(LogMobileJSScripting)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1602198"></a>

## __anonf6614c900111::WriteValue

Source/Runtime/WebBrowser/Private/MobileJS/MobileJSScripting.cpp, строка 148 · function

```
void __anonf6614c900111::WriteValue(FJsonWriterRef Writer,const FString & Key,const ValueType & Value)
```

Передаёт управление Writer->WriteValue с аргументами Key, Value. Сам вызов записан как отдельная инструкция.

AST · строки 148–151

```
150 Вызывает Writer->WriteValue(Key, Value)
```

<a id="sym-1602199"></a>

## __anonf6614c900111::WriteNull

Source/Runtime/WebBrowser/Private/MobileJS/MobileJSScripting.cpp, строка 152 · function

```
void __anonf6614c900111::WriteNull(FJsonWriterRef Writer,const FString & Key)
```

Передаёт управление Writer->WriteNull с аргументами Key. Сам вызов записан как отдельная инструкция.

AST · строки 152–155

```
154 Вызывает Writer->WriteNull(Key)
```

<a id="sym-1602200"></a>

## __anonf6614c900111::WriteArrayStart

Source/Runtime/WebBrowser/Private/MobileJS/MobileJSScripting.cpp, строка 156 · function

```
void __anonf6614c900111::WriteArrayStart(FJsonWriterRef Writer,const FString & Key)
```

Передаёт управление Writer->WriteArrayStart с аргументами Key. Сам вызов записан как отдельная инструкция.

AST · строки 156–159

```
158 Вызывает Writer->WriteArrayStart(Key)
```

<a id="sym-1602201"></a>

## __anonf6614c900111::WriteObjectStart

Source/Runtime/WebBrowser/Private/MobileJS/MobileJSScripting.cpp, строка 160 · function

```
void __anonf6614c900111::WriteObjectStart(FJsonWriterRef Writer,const FString & Key)
```

Передаёт управление Writer->WriteObjectStart с аргументами Key. Сам вызов записан как отдельная инструкция.

AST · строки 160–163

```
162 Вызывает Writer->WriteObjectStart(Key)
```

<a id="sym-1602202"></a>

## __anonf6614c900111::WriteRaw

Source/Runtime/WebBrowser/Private/MobileJS/MobileJSScripting.cpp, строка 164 · function

```
void __anonf6614c900111::WriteRaw(FJsonWriterRef Writer,const FString & Key,const FString & Value)
```

Передаёт управление Writer->WriteRawJSONValue с аргументами Key, Value. Сам вызов записан как отдельная инструкция.

AST · строки 164–167

```
166 Вызывает Writer->WriteRawJSONValue(Key, Value)
```

<a id="sym-1602203"></a>

## __anonf6614c900111::WriteValue

Source/Runtime/WebBrowser/Private/MobileJS/MobileJSScripting.cpp, строка 168 · function

```
void __anonf6614c900111::WriteValue(FJsonWriterRef Writer,const int,const ValueType & Value)
```

Передаёт управление Writer->WriteValue с аргументами Value. Сам вызов записан как отдельная инструкция.

AST · строки 168–171

```
170 Вызывает Writer->WriteValue(Value)
```

<a id="sym-1602204"></a>

## __anonf6614c900111::WriteNull

Source/Runtime/WebBrowser/Private/MobileJS/MobileJSScripting.cpp, строка 172 · function

```
void __anonf6614c900111::WriteNull(FJsonWriterRef Writer,int)
```

Передаёт управление Writer->WriteNull без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 172–175

```
174 Вызывает Writer->WriteNull()
```

<a id="sym-1602205"></a>

## __anonf6614c900111::WriteArrayStart

Source/Runtime/WebBrowser/Private/MobileJS/MobileJSScripting.cpp, строка 176 · function

```
void __anonf6614c900111::WriteArrayStart(FJsonWriterRef Writer,int)
```

Передаёт управление Writer->WriteArrayStart без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 176–179

```
178 Вызывает Writer->WriteArrayStart()
```

<a id="sym-1602206"></a>

## __anonf6614c900111::WriteObjectStart

Source/Runtime/WebBrowser/Private/MobileJS/MobileJSScripting.cpp, строка 180 · function

```
void __anonf6614c900111::WriteObjectStart(FJsonWriterRef Writer,int)
```

Передаёт управление Writer->WriteObjectStart без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 180–183

```
182 Вызывает Writer->WriteObjectStart()
```

<a id="sym-1602207"></a>

## __anonf6614c900111::WriteRaw

Source/Runtime/WebBrowser/Private/MobileJS/MobileJSScripting.cpp, строка 184 · function

```
void __anonf6614c900111::WriteRaw(FJsonWriterRef Writer,int,const FString & Value)
```

Передаёт управление Writer->WriteRawJSONValue с аргументами Value. Сам вызов записан как отдельная инструкция.

AST · строки 184–187

```
186 Вызывает Writer->WriteRawJSONValue(Value)
```

<a id="sym-1602208"></a>

## __anonf6614c900111::WriteJsParam

Source/Runtime/WebBrowser/Private/MobileJS/MobileJSScripting.cpp, строка 190 · function

```
bool __anonf6614c900111::WriteJsParam(FMobileJSScriptingRef Scripting,FJsonWriterRef Writer,const KeyType & Key,FWebJSParam & Param)
```

AST · строки 190–252

```
192 Выбор ветви — switch (Param.Tag)
194   Ветка FWebJSParam::PTYPE_NULL
195     Вызывает WriteNull(Writer, Key)
196     Выходит из ближайшего цикла или switch — break;
197   Ветка FWebJSParam::PTYPE_BOOL
198     Вызывает WriteValue(Writer, Key, Param.BoolValue)
199     Выходит из ближайшего цикла или switch — break;
200   Ветка FWebJSParam::PTYPE_DOUBLE
201     Вызывает WriteValue(Writer, Key, Param.DoubleValue)
202     Выходит из ближайшего цикла или switch — break;
203   Ветка FWebJSParam::PTYPE_INT
204     Вызывает WriteValue(Writer, Key, Param.IntValue)
205     Выходит из ближайшего цикла или switch — break;
206   Ветка FWebJSParam::PTYPE_STRING
207     Вызывает WriteValue(Writer, Key, *Param.StringValue)
208     Выходит из ближайшего цикла или switch — break;
209   Ветка FWebJSParam::PTYPE_OBJECT
211     Если (Param.ObjectValue == nullptr)
213       Вызывает WriteNull(Writer, Key)
215     Иначе
217       Объявляет — FString ConvertedObject = Scripting->ConvertObject(Param.ObjectValue);
218       Вызывает WriteRaw(Writer, Key, ConvertedObject)
220     Выходит из ближайшего цикла или switch — break;
222   Ветка FWebJSParam::PTYPE_STRUCT
224     Объявляет — FString ConvertedStruct = Scripting->ConvertStruct(Param.StructValue->GetTypeInfo(), Param.StructValue->GetData());
225     Вызывает WriteRaw(Writer, Key, ConvertedStruct)
226     Выходит из ближайшего цикла или switch — break;
228   Ветка FWebJSParam::PTYPE_ARRAY
230     Вызывает WriteArrayStart(Writer, Key)
231     Цикл — for(int i=0; i < Param.ArrayValue->Num(); ++i)
233       Вызывает WriteJsParam(Scripting, Writer, i, (*Param.ArrayValue)[i])
235     Вызывает Writer->WriteArrayEnd()
236     Выходит из ближайшего цикла или switch — break;
238   Ветка FWebJSParam::PTYPE_MAP
240     Вызывает WriteObjectStart(Writer, Key)
241     Перебор — for(auto& Pair : *Param.MapValue)
243       Вызывает WriteJsParam(Scripting, Writer, *Pair.Key, Pair.Value)
245     Вызывает Writer->WriteObjectEnd()
246     Выходит из ближайшего цикла или switch — break;
248   Ветка default
249     Возвращает false
251 Возвращает true
```

<a id="sym-1602209"></a>

## FMobileJSScripting::AddPermanentBind

Source/Runtime/WebBrowser/Private/MobileJS/MobileJSScripting.cpp, строка 255 · function

```
void FMobileJSScripting::AddPermanentBind(const FString & Name,UObject * Object)
```

AST · строки 255–271

```
257 Объявляет — const FString ExposedName = GetBindingName(Name, Object);
260 Если (BoundObjects[Object].bIsPermanent)
262   Завершает вызов без значения
265 Если (PermanentUObjectsByName.Contains(ExposedName))
267   Завершает вызов без значения
269 Записывает в BoundObjects[Object] значение { true, -1 }
270 Вызывает PermanentUObjectsByName.Add(ExposedName, Object)
```

<a id="sym-1602210"></a>

## FMobileJSScripting::RemovePermanentBind

Source/Runtime/WebBrowser/Private/MobileJS/MobileJSScripting.cpp, строка 273 · function

```
void FMobileJSScripting::RemovePermanentBind(const FString & Name,UObject * Object)
```

AST · строки 273–288

```
275 Объявляет — const FString ExposedName = GetBindingName(Name, Object);
278 Если (PermanentUObjectsByName.Contains(ExposedName) && (Object == nullptr || PermanentUObjectsByName[ExposedName] == Object))
280   Записывает в Object значение PermanentUObjectsByName.FindAndRemoveChecked(ExposedName)
281   Вызывает BoundObjects.Remove(Object)
282   Завершает вызов без значения
284 Иначе
286   Завершает вызов без значения
```

<a id="sym-1602211"></a>

## FMobileJSScripting::BindUObject

Source/Runtime/WebBrowser/Private/MobileJS/MobileJSScripting.cpp, строка 290 · function

```
void FMobileJSScripting::BindUObject(const FString & Name,UObject * Object,bool bIsPermanent)
```

AST · строки 290–301

```
292 Объявляет — TSharedPtr<IWebBrowserWindow> Window = WindowPtr.Pin();
293 Если (Window.IsValid())
295   Вызывает BindUObject(Window.ToSharedRef(), Name, Object, bIsPermanent)
297 Иначе
297   Если (bIsPermanent)
299     Вызывает AddPermanentBind(Name, Object)
```

<a id="sym-1602212"></a>

## FMobileJSScripting::UnbindUObject

Source/Runtime/WebBrowser/Private/MobileJS/MobileJSScripting.cpp, строка 303 · function

```
void FMobileJSScripting::UnbindUObject(const FString & Name,UObject * Object,bool bIsPermanent)
```

AST · строки 303–314

```
305 Объявляет — TSharedPtr<IWebBrowserWindow> Window = WindowPtr.Pin();
306 Если (Window.IsValid())
308   Вызывает UnbindUObject(Window.ToSharedRef(), Name, Object, bIsPermanent)
310 Иначе
310   Если (bIsPermanent)
312     Вызывает RemovePermanentBind(Name, Object)
```

<a id="sym-1602213"></a>

## FMobileJSScripting::BindUObject

Source/Runtime/WebBrowser/Private/MobileJS/MobileJSScripting.cpp, строка 316 · function

```
void FMobileJSScripting::BindUObject(const TSharedRef<class IWebBrowserWindow> & InWindow,const FString & Name,UObject * Object,bool bIsPermanent)
```

AST · строки 316–333

```
318 Записывает в WindowPtr значение InWindow
320 Объявляет — const FString ExposedName = GetBindingName(Name, Object);
321 Объявляет — FString Converted = ConvertObject(Object);
322 Если (bIsPermanent)
324   Вызывает AddPermanentBind(Name, Object)
327 Вызывает InitializeScript(InWindow)
328 Объявляет — FString SetValueScript = FString::Printf(TEXT("window.ue['%s'] = %s;"), *ExposedName.ReplaceCharWithEscapedChar(), *Converted);
329 Вызывает SetValueScript.Append(ScriptingPostInit)
331 Вызывает InWindow->ExecuteJavascript(SetValueScript)
332 Вызывает InWindow->ExecuteJavascript(ScriptingPostInit)
```

<a id="sym-1602214"></a>

## FMobileJSScripting::UnbindUObject

Source/Runtime/WebBrowser/Private/MobileJS/MobileJSScripting.cpp, строка 335 · function

```
void FMobileJSScripting::UnbindUObject(const TSharedRef<class IWebBrowserWindow> & InWindow,const FString & Name,UObject * Object,bool bIsPermanent)
```

AST · строки 335–347

```
337 Записывает в WindowPtr значение InWindow
339 Объявляет — const FString ExposedName = GetBindingName(Name, Object);
340 Если (bIsPermanent)
342   Вызывает RemovePermanentBind(Name, Object)
345 Объявляет — FString DeleteValueScript = FString::Printf(TEXT("delete window.ue['%s'];"), *ExposedName.ReplaceCharWithEscapedChar());
346 Вызывает InWindow->ExecuteJavascript(DeleteValueScript)
```

<a id="sym-1602215"></a>

## FMobileJSScripting::OnJsMessageReceived

Source/Runtime/WebBrowser/Private/MobileJS/MobileJSScripting.cpp, строка 349 · function

```
bool FMobileJSScripting::OnJsMessageReceived(const FString & Command,const TArray<FString> & Params,const FString & Origin)
```

AST · строки 349–362

```
351 Объявляет — bool Result = false;
352 Если (Command == ExecuteMethodCommand)
354   Записывает в Result значение HandleExecuteUObjectMethodMessage(Params)
356 Иначе
358   Вызывает UE_LOGF(LogMobileJSScripting, Error, "Unknown JS message received: %ls", *Command)
361 Возвращает Result
```

<a id="sym-1602216"></a>

## FMobileJSScripting::ConvertStruct

Source/Runtime/WebBrowser/Private/MobileJS/MobileJSScripting.cpp, строка 364 · function

```
FString FMobileJSScripting::ConvertStruct(UStruct * TypeInfo,const void * StructPtr)
```

AST · строки 364–377

```
366 Объявляет — TSharedRef<FJsonObject> OutJson(new FJsonObject());
367 Если (FJsonObjectConverter::UStructToJsonObject(TypeInfo, StructPtr, OutJson))
369   Объявляет — FString StringToFill;
370   Объявляет — auto Writer = TJsonWriterFactory<TCHAR, TCondensedJsonPrintPolicy<TCHAR>>::Create(&StringToFill);
371   Если (FJsonSerializer::Serialize(OutJson, Writer))
373     Возвращает StringToFill
376 Возвращает TEXT("undefined")
```

<a id="sym-1602217"></a>

## FMobileJSScripting::ConvertObject

Source/Runtime/WebBrowser/Private/MobileJS/MobileJSScripting.cpp, строка 379 · function

```
FString FMobileJSScripting::ConvertObject(UObject * Object)
```

AST · строки 379–435

```
381 Вызывает RetainBinding(Object)
382 Объявляет — UClass* Class = Object->GetClass();
384 Объявляет — FString ObjectGuidString = *PtrToGuid(Object).ToString(EGuidFormats::Digits);
385 Объявляет — bool first = true;
386 Объявляет — FString Result = "(function(){ return Object.create({";
387 Цикл — for (TFieldIterator<UFunction> FunctionIt(Class, EFieldIteratorFlags::IncludeSuper); FunctionIt; ++FunctionIt)
389   Объявляет — UFunction* Function = *FunctionIt;
390   Если (!first)
392     Вызывает Result.Append(TEXT(","))
394   Иначе
396     Записывает в first значение false
398   Вызывает Result.Append(*GetBindingName(Function))
399   Вызывает Result.Append(TEXT(": function "))
400   Вызывает Result.Append(*GetBindingName(Function))
401   Вызывает Result.Append(TEXT(" ("))
403   Объявляет — bool firstArg = true;
404   Цикл — for ( TFieldIterator<FProperty> It(Function); It; ++It )
406     Объявляет — FProperty* Param = *It;
407     Если (Param->PropertyFlags & CPF_Parm && ! (Param->PropertyFlags & CPF_ReturnParm) )
409       Объявляет — FStructProperty *StructProperty = CastField<FStructProperty>(Param);
410       Если (!StructProperty || !StructProperty->Struct->IsChildOf(FWebJSResponse::StaticStruct()))
412         Если (!firstArg)
414           Вызывает Result.Append(TEXT(", "))
416         Иначе
418           Записывает в firstArg значение false
420         Вызывает Result.Append(*GetBindingName(Param))
425   Вызывает Result.Append(TEXT(")"))
426   Вызывает Result.Append(TEXT(" {return window.ue.$.executeMethod(\""))
427   Вызывает Result.Append(ObjectGuidString)
428   Вызывает Result.Append(TEXT("\", arguments)}"))
430 Вызывает Result.Append(TEXT("},{"))
431 Вызывает Result.Append(TEXT("$id: {writable: false, configurable:false, enumerable: false, value: '"))
432 Вызывает Result.Append(ObjectGuidString)
433 Вызывает Result.Append(TEXT("'}})})()"))
434 Возвращает Result
```

<a id="sym-1602218"></a>

## FMobileJSScripting::InvokeJSFunction

Source/Runtime/WebBrowser/Private/MobileJS/MobileJSScripting.cpp, строка 437 · function

```
void FMobileJSScripting::InvokeJSFunction(FGuid FunctionId,int32 ArgCount,FWebJSParam Arguments[],bool bIsError)
```

AST · строки 437–458

```
439 Объявляет — TSharedPtr<IWebBrowserWindow> Window = WindowPtr.Pin();
440 Если (Window.IsValid())
442   Объявляет — FString CallbackScript = FString::Printf(TEXT("window.ue.$.invokeCallback('%s', %s, "), *FunctionId.ToString(EGuidFormats::Digits), (bIsError)?TEXT("true"):TEXT("false"));
444   Объявляет — TArray<uint8> Buffer;
445   Объявляет — FMemoryWriter MemoryWriter(Buffer);
446   Объявляет — FJsonWriterRef JsonWriter = TJsonWriter<>::Create(&MemoryWriter);
447   Вызывает JsonWriter->WriteArrayStart()
448   Цикл — for(int i=0; i<ArgCount; i++)
450     Вызывает WriteJsParam(SharedThis(this), JsonWriter, i, Arguments[i])
452   Вызывает JsonWriter->WriteArrayEnd()
453   Вызывает CallbackScript.Append((TCHAR*)Buffer.GetData(), Buffer.Num()/sizeof(TCHAR))
455   Вызывает CallbackScript.Append(TEXT(")"))
456   Вызывает Window->ExecuteJavascript(CallbackScript)
```

<a id="sym-1602219"></a>

## FMobileJSScripting::InvokeJSFunctionRaw

Source/Runtime/WebBrowser/Private/MobileJS/MobileJSScripting.cpp, строка 460 · function

```
void FMobileJSScripting::InvokeJSFunctionRaw(FGuid FunctionId,const FString & RawJSValue,bool bIsError)
```

AST · строки 460–469

```
462 Объявляет — TSharedPtr<IWebBrowserWindow> Window = WindowPtr.Pin();
463 Если (Window.IsValid())
465   Объявляет — FString CallbackScript = FString::Printf(TEXT("window.ue.$.invokeCallback('%s', %s, [%s])"), *FunctionId.ToString(EGuidFormats::Digits), (bIsError)?TEXT("true"):TEXT("false"), *RawJSValue);
467   Вызывает Window->ExecuteJavascript(CallbackScript)
```

<a id="sym-1602220"></a>

## FMobileJSScripting::InvokeJSErrorResult

Source/Runtime/WebBrowser/Private/MobileJS/MobileJSScripting.cpp, строка 471 · function

```
void FMobileJSScripting::InvokeJSErrorResult(FGuid FunctionId,const FString & Error)
```

AST · строки 471–476

```
473 Объявляет — FWebJSParam Args[1] = {FWebJSParam(Error)};
474 Вызывает UE_LOGF(LogMobileJSScripting, Error, "JS Error %ls", *Error)
475 Вызывает InvokeJSFunction(FunctionId, 1, Args, true)
```

<a id="sym-1602221"></a>

## FMobileJSScripting::HandleExecuteUObjectMethodMessage

Source/Runtime/WebBrowser/Private/MobileJS/MobileJSScripting.cpp, строка 478 · function

```
bool FMobileJSScripting::HandleExecuteUObjectMethodMessage(const TArray<FString> & MessageArgs)
```

AST · строки 478–636

```
480 Если (MessageArgs.Num() != 4)
482   Вызывает UE_LOGF(LogMobileJSScripting, Error, "insufficent num of args expected 4 got %d", MessageArgs.Num())
483   Возвращает false
486 Объявляет — FGuid ObjectKey;
487 Если (!FGuid::Parse(MessageArgs[0], ObjectKey))
490   Вызывает UE_LOGF(LogMobileJSScripting, Error, "JS GUID %ls was invalid", *MessageArgs[0])
491   Возвращает false
494 Объявляет — FGuid ResultCallbackId;
495 Если (!FGuid::Parse(MessageArgs[1], ResultCallbackId))
498   Вызывает UE_LOGF(LogMobileJSScripting, Error, "JS GUID %ls was invalid", *MessageArgs[1])
499   Возвращает false
502 Объявляет — UObject* Object = GuidToPtr(ObjectKey);
503 Если (Object == nullptr)
506   Вызывает InvokeJSErrorResult(ResultCallbackId, TEXT("Unknown UObject ID"))
507   Возвращает true
510 Объявляет — FName MethodName = FName(*MessageArgs[2]);
511 Объявляет — UFunction* Function = Object->FindFunction(MethodName);
512 Если (!Function)
514   Вызывает InvokeJSErrorResult(ResultCallbackId, TEXT("Unknown UObject Function"))
515   Возвращает true
519 Объявляет — uint16 ParamsSize = Function->ParmsSize;
520 Объявляет — TArray<uint8> Params;
521 Объявляет — FProperty* ReturnParam = nullptr;
522 Объявляет — FProperty* PromiseParam = nullptr;
524 Если (ParamsSize > 0)
527   Цикл — for ( TFieldIterator<FProperty> It(Function); It; ++It )
529     Объявляет — FProperty* Param = *It;
530     Если (Param->PropertyFlags & CPF_Parm)
532       Если (Param->PropertyFlags & CPF_ReturnParm)
534         Записывает в ReturnParam значение Param
536       Иначе
538         Объявляет — FStructProperty *StructProperty = CastField<FStructProperty>(Param);
539         Если (StructProperty && StructProperty->Struct->IsChildOf(FWebJSResponse::StaticStruct()))
541           Записывает в PromiseParam значение Param
544       Если (ReturnParam && PromiseParam)
546         Выходит из ближайшего цикла или switch — break;
552   Вызывает Params.AddUninitialized(Function->GetStructureSize())
553   Вызывает Function->InitializeStruct(Params.GetData())
555   Объявляет — FMobileJSStructDeserializerBackend Backend = FMobileJSStructDeserializerBackend(SharedThis(this), MessageArgs[3]);
556   Вызывает FStructDeserializer::Deserialize(Params.GetData(), *Function, Backend)
559 Если (PromiseParam)
561   Объявляет — FWebJSResponse* PromisePtr = PromiseParam->ContainerPtrToValuePtr<FWebJSResponse>(Params.GetData());
562   Если (PromisePtr)
564     Записывает в *PromisePtr значение FWebJSResponse(SharedThis(this), ResultCallbackId)
568 Вызывает Object->ProcessEvent(Function, Params.GetData())
569 Если ( ! PromiseParam )
571   Если ( ReturnParam )
573     Объявляет — FStructSerializerPolicies ReturnPolicies;
574     Записывает в ReturnPolicies.PropertyFilter значение [&](const FProperty* CandidateProperty, const FProperty* ParentProperty) { return ParentProperty != nullptr || CandidateProperty == ReturnParam; }
578     Объявляет — FMobileJSStructSerializerBackend ReturnBackend = FMobileJSStructSerializerBackend(SharedThis(this));
579     Вызывает FStructSerializer::Serialize(Params.GetData(), *Function, ReturnBackend, ReturnPolicies)
582     Объявляет — FString ResultJS = ReturnBackend.ToString();
584     Если (!bDefaultJSReturnInDict)
586       Объявляет — FString ParsedJS;
587       Объявляет — TSharedPtr<FJsonObject> JsonObj = MakeShareable(new FJsonObject);
589       Объявляет — TSharedPtr<TJsonWriter<>> Writer = TJsonWriterFactory<>::Create(&ParsedJS);
590       Объявляет — TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(ResultJS);
592       Если (FJsonSerializer::Deserialize(Reader, JsonObj))
594         Объявляет — FString ReturnValueFieldName = "ReturnValue";
596         Объявляет — TArray<TSharedPtr<FJsonValue>> ValuesArray;
597         Объявляет — TSharedPtr<FJsonValue> ReturnValueField = JsonObj->TryGetField(ReturnValueFieldName);
599         Вызывает ValuesArray.Add(ReturnValueField)
601         Вызывает FJsonSerializer::Serialize(ValuesArray, *Writer, true)
604       Вызывает ParsedJS.RemoveFromStart("[\n", ESearchCase::Type::CaseSensitive)
605       Вызывает ParsedJS.RemoveFromEnd("\n]", ESearchCase::Type::CaseSensitive)
607       Вызывает ParsedJS.TrimStartInline()
608       Вызывает ParsedJS.TrimEndInline()
610       Вызывает InvokeJSFunctionRaw(ResultCallbackId, ParsedJS, false)
611     Иначе
612       Вызывает InvokeJSFunctionRaw(ResultCallbackId, ResultJS, false)
615   Иначе
617     Вызывает InvokeJSFunction(ResultCallbackId, 0, nullptr, false)
621 Если (Params.Num() > 0)
624   Цикл — for (TFieldIterator<FProperty> It(Function); It && It->HasAnyPropertyFlags(CPF_Parm); ++It)
626     Если (It->HasAnyPropertyFlags(CPF_NoDestructor) || !It->IsInContainer(Function->GetStructureSize()))
628       Переходит к следующей итерации — continue;
631     Вызывает It->DestroyValue_InContainer(Params.GetData())
635 Возвращает true
```

<a id="sym-1602222"></a>

## FMobileJSScripting::HandleExecuteUObjectMethodMessage::__anonf6614c900202

Source/Runtime/WebBrowser/Private/MobileJS/MobileJSScripting.cpp, строка 575 · function

```
FMobileJSScripting::HandleExecuteUObjectMethodMessage::__anonf6614c900202(const FProperty* CandidateProperty, const FProperty* ParentProperty)
```

Лямбда AST · строки 575–577

```
574 Захват лямбды — [&]
576 Возвращает ParentProperty != nullptr || CandidateProperty == ReturnParam
```

<a id="sym-1602223"></a>

## FMobileJSScripting::InitializeScript

Source/Runtime/WebBrowser/Private/MobileJS/MobileJSScripting.cpp, строка 638 · function

```
void FMobileJSScripting::InitializeScript(const TSharedRef<class IWebBrowserWindow> & InWindow)
```

AST · строки 638–671

```
640 Записывает в WindowPtr значение InWindow
642 Объявляет — FString Script = ScriptingInit;
644 Объявляет — FIntPoint Viewport = InWindow->GetViewportSize();
645 Объявляет — int32 ScreenWidth = Viewport.X;
646 Объявляет — int32 ScreenHeight = Viewport.Y;
647 Ветка препроцессора — #if PLATFORM_ANDROID
648   Если (const FString* ScreenWidthVar = FAndroidMisc::GetConfigRulesVariable(TEXT("ScreenWidth")))
650     Записывает в ScreenWidth значение FCString::Atoi(**ScreenWidthVar)
652   Если (const FString* ScreenHeightVar = FAndroidMisc::GetConfigRulesVariable(TEXT("ScreenHeight")))
654     Записывает в ScreenHeight значение FCString::Atoi(**ScreenHeightVar)
656   Вызывает Script.Append(TEXT("window.uePlatform = \"Android\";\n"))
657   Ветка препроцессора — #elif PLATFORM_IOS
658     Вызывает Script.Append(TEXT("window.uePlatform = \"iOS\";\n"))
659     Ветка препроцессора — #elif PLATFORM_MAC
660       Вызывает Script.Append(TEXT("window.uePlatform = \"macOS\";\n"))
662 Вызывает Script.Append(*FString::Printf(TEXT( "window.ueDeviceWidth = %d;\n" "window.ueDeviceHeight= %d;\n" "window.ueWindowWidth = %d;\n" "window.ueWindowHeight = %d;\n"), ScreenWidth, ScreenHeight, Viewport.X, Viewport.Y))
669 Вызывает Script.Append(ScriptingPostInit)
670 Вызывает InWindow->ExecuteJavascript(Script)
```

<a id="sym-1602224"></a>

## FMobileJSScripting::PageStarted

Source/Runtime/WebBrowser/Private/MobileJS/MobileJSScripting.cpp, строка 673 · function

```
void FMobileJSScripting::PageStarted(const TSharedRef<class IWebBrowserWindow> & InWindow)
```

AST · строки 673–681

```
675 Вызывает SetWindow(InWindow)
677 Если (bInjectJSOnPageStarted )
679   Вызывает InjectJavascript(InWindow)
```

<a id="sym-1602225"></a>

## FMobileJSScripting::PageLoaded

Source/Runtime/WebBrowser/Private/MobileJS/MobileJSScripting.cpp, строка 683 · function

```
void FMobileJSScripting::PageLoaded(const TSharedRef<class IWebBrowserWindow> & InWindow)
```

AST · строки 683–691

```
685 Вызывает SetWindow(InWindow)
687 Если (!bInjectJSOnPageStarted)
689   Вызывает InjectJavascript(InWindow)
```

<a id="sym-1602226"></a>

## FMobileJSScripting::InjectJavascript

Source/Runtime/WebBrowser/Private/MobileJS/MobileJSScripting.cpp, строка 693 · function

```
void FMobileJSScripting::InjectJavascript(const TSharedRef<class IWebBrowserWindow> & Window)
```

AST · строки 693–720

```
696 Цикл — for (TMap<TObjectPtr<UObject>, ObjectBinding>::TIterator It(BoundObjects); It; ++It)
698   Если (!It->Value.bIsPermanent)
700     Вызывает It.RemoveCurrent()
704 Вызывает InitializeScript(Window)
705 Объявляет — FString Script;
707 Если (GIsRunning)
712   Перебор — for (auto& Item : PermanentUObjectsByName)
714     Вызывает Script.Append(*FString::Printf(TEXT("window.ue['%s'] = %s;"), *Item.Key.ReplaceCharWithEscapedChar(), *ConvertObject(Item.Value)))
718 Вызывает Script.Append(ScriptingPostInit)
719 Вызывает Window->ExecuteJavascript(Script)
```

<a id="sym-1602227"></a>

## FMobileJSScripting::FMobileJSScripting

Source/Runtime/WebBrowser/Private/MobileJS/MobileJSScripting.cpp, строка 722 · function

```
FMobileJSScripting::FMobileJSScripting(bool bJSBindingToLoweringEnabled,bool bInjectJSOnPageStarted,bool bDefaultJSReturnInDict)
```

AST · строки 722–727

```
723 Инициализирует — : FWebJSScripting(bJSBindingToLoweringEnabled) , bInjectJSOnPageStarted(bInjectJSOnPageStarted) , bDefaultJSReturnInDict(bDefaultJSReturnInDict)
726 Пустое тело функции.
```

<a id="sym-1602228"></a>

## FMobileJSScripting::SetWindow

Source/Runtime/WebBrowser/Private/MobileJS/MobileJSScripting.cpp, строка 729 · function

```
void FMobileJSScripting::SetWindow(const TSharedRef<class IWebBrowserWindow> & InWindow)
```

Выполняет присваивание WindowPtr из InWindow. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 729–732

```
731 Записывает в WindowPtr значение InWindow
```

<a id="sym-1602229"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/WebBrowser/Private/MobileJS/MobileJSScripting.h, строка 11 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogMobileJSScripting,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1602230"></a>

## FMobileJSScripting::FMobileJSScripting

Source/Runtime/WebBrowser/Private/MobileJS/MobileJSScripting.h, строка 27 · prototype

```
FMobileJSScripting::FMobileJSScripting(bool bJSBindingToLoweringEnabled,bool bInjectJSOnPageStarted,bool bDefaultJSReturnInDict)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602227)

<a id="sym-1602231"></a>

## FMobileJSScripting::BindUObject

Source/Runtime/WebBrowser/Private/MobileJS/MobileJSScripting.h, строка 29 · prototype

```
void FMobileJSScripting::BindUObject(const FString & Name,UObject * Object,bool bIsPermanent=true)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602211)

<a id="sym-1602232"></a>

## FMobileJSScripting::UnbindUObject

Source/Runtime/WebBrowser/Private/MobileJS/MobileJSScripting.h, строка 30 · prototype

```
void FMobileJSScripting::UnbindUObject(const FString & Name,UObject * Object=nullptr,bool bIsPermanent=true)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602212)

<a id="sym-1602233"></a>

## FMobileJSScripting::BindUObject

Source/Runtime/WebBrowser/Private/MobileJS/MobileJSScripting.h, строка 31 · prototype

```
void FMobileJSScripting::BindUObject(const TSharedRef<class IWebBrowserWindow> & InWindow,const FString & Name,UObject * Object,bool bIsPermanent=true)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602213)

<a id="sym-1602234"></a>

## FMobileJSScripting::UnbindUObject

Source/Runtime/WebBrowser/Private/MobileJS/MobileJSScripting.h, строка 32 · prototype

```
void FMobileJSScripting::UnbindUObject(const TSharedRef<class IWebBrowserWindow> & InWindow,const FString & Name,UObject * Object=nullptr,bool bIsPermanent=true)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602214)

<a id="sym-1602235"></a>

## FMobileJSScripting::OnJsMessageReceived

Source/Runtime/WebBrowser/Private/MobileJS/MobileJSScripting.h, строка 41 · prototype

```
bool FMobileJSScripting::OnJsMessageReceived(const FString & Command,const TArray<FString> & Params,const FString & Origin)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602215)

Комментарий исходника

```
Called when a message was received from the browser process.

@param Command The command sent from the browser.
@param Params Command-specific data.
@return true if the message was handled, else false.
```

<a id="sym-1602236"></a>

## FMobileJSScripting::ConvertStruct

Source/Runtime/WebBrowser/Private/MobileJS/MobileJSScripting.h, строка 43 · prototype

```
FString FMobileJSScripting::ConvertStruct(UStruct * TypeInfo,const void * StructPtr)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602216)

<a id="sym-1602237"></a>

## FMobileJSScripting::ConvertObject

Source/Runtime/WebBrowser/Private/MobileJS/MobileJSScripting.h, строка 44 · prototype

```
FString FMobileJSScripting::ConvertObject(UObject * Object)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602217)

<a id="sym-1602238"></a>

## FMobileJSScripting::InvokeJSFunction

Source/Runtime/WebBrowser/Private/MobileJS/MobileJSScripting.h, строка 46 · prototype

```
void FMobileJSScripting::InvokeJSFunction(FGuid FunctionId,int32 ArgCount,FWebJSParam Arguments[],bool bIsError=false)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602218)

<a id="sym-1602239"></a>

## FMobileJSScripting::InvokeJSErrorResult

Source/Runtime/WebBrowser/Private/MobileJS/MobileJSScripting.h, строка 47 · prototype

```
void FMobileJSScripting::InvokeJSErrorResult(FGuid FunctionId,const FString & Error)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602220)

<a id="sym-1602240"></a>

## FMobileJSScripting::PageStarted

Source/Runtime/WebBrowser/Private/MobileJS/MobileJSScripting.h, строка 48 · prototype

```
void FMobileJSScripting::PageStarted(const TSharedRef<class IWebBrowserWindow> & InWindow)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602224)

<a id="sym-1602241"></a>

## FMobileJSScripting::PageLoaded

Source/Runtime/WebBrowser/Private/MobileJS/MobileJSScripting.h, строка 49 · prototype

```
void FMobileJSScripting::PageLoaded(const TSharedRef<class IWebBrowserWindow> & InWindow)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602225)

<a id="sym-1602242"></a>

## FMobileJSScripting::SetWindow

Source/Runtime/WebBrowser/Private/MobileJS/MobileJSScripting.h, строка 50 · prototype

```
void FMobileJSScripting::SetWindow(const TSharedRef<class IWebBrowserWindow> & InWindow)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602228)

<a id="sym-1602243"></a>

## FMobileJSScripting::InitializeScript

Source/Runtime/WebBrowser/Private/MobileJS/MobileJSScripting.h, строка 53 · prototype

```
void FMobileJSScripting::InitializeScript(const TSharedRef<class IWebBrowserWindow> & InWindow)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602223)

<a id="sym-1602244"></a>

## FMobileJSScripting::InjectJavascript

Source/Runtime/WebBrowser/Private/MobileJS/MobileJSScripting.h, строка 54 · prototype

```
void FMobileJSScripting::InjectJavascript(const TSharedRef<class IWebBrowserWindow> & InWindow)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602226)

<a id="sym-1602245"></a>

## FMobileJSScripting::InvokeJSFunctionRaw

Source/Runtime/WebBrowser/Private/MobileJS/MobileJSScripting.h, строка 55 · prototype

```
void FMobileJSScripting::InvokeJSFunctionRaw(FGuid FunctionId,const FString & JSValue,bool bIsError=false)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602219)

<a id="sym-1602246"></a>

## FMobileJSScripting::IsValid

Source/Runtime/WebBrowser/Private/MobileJS/MobileJSScripting.h, строка 56 · function

```
bool FMobileJSScripting::IsValid()
```

AST · строки 56–59

```
58 Возвращает WindowPtr.Pin().IsValid()
```

<a id="sym-1602247"></a>

## FMobileJSScripting::AddPermanentBind

Source/Runtime/WebBrowser/Private/MobileJS/MobileJSScripting.h, строка 60 · prototype

```
void FMobileJSScripting::AddPermanentBind(const FString & Name,UObject * Object)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602209)

<a id="sym-1602248"></a>

## FMobileJSScripting::RemovePermanentBind

Source/Runtime/WebBrowser/Private/MobileJS/MobileJSScripting.h, строка 61 · prototype

```
void FMobileJSScripting::RemovePermanentBind(const FString & Name,UObject * Object)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602210)

<a id="sym-1602249"></a>

## FMobileJSScripting::HandleExecuteUObjectMethodMessage

Source/Runtime/WebBrowser/Private/MobileJS/MobileJSScripting.h, строка 65 · prototype

```
bool FMobileJSScripting::HandleExecuteUObjectMethodMessage(const TArray<FString> & Params)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602221)

<a id="sym-1602250"></a>

## __anon8ba8a26d0111::SetPropertyValue

Source/Runtime/WebBrowser/Private/MobileJS/MobileJSStructDeserializerBackend.cpp, строка 25 · function

```
bool __anon8ba8a26d0111::SetPropertyValue(FProperty * Property,FProperty * Outer,void * Data,int32 ArrayIndex,const PropertyType & Value)
```

AST · строки 25–62

```
27 Объявляет — PropertyType* ValuePtr = nullptr;
28 Объявляет — FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Outer);
30 Если (ArrayProperty != nullptr)
32   Если (ArrayProperty->Inner != Property)
34     Возвращает false
37   Объявляет — FScriptArrayHelper ArrayHelper(ArrayProperty, ArrayProperty->template ContainerPtrToValuePtr<void>(Data));
38   Объявляет — int32 Index = ArrayHelper.AddValue();
40   Записывает в ValuePtr значение (PropertyType*)ArrayHelper.GetRawPtr(Index)
42 Иначе
44   Объявляет — FPropertyType* TypedProperty = CastField<FPropertyType>(Property);
46   Если (TypedProperty == nullptr || ArrayIndex >= TypedProperty->ArrayDim)
48     Возвращает false
51   Записывает в ValuePtr значение TypedProperty->template ContainerPtrToValuePtr<PropertyType>(Data, ArrayIndex)
54 Если (ValuePtr == nullptr)
56   Возвращает false
59 Записывает в *ValuePtr значение Value
61 Возвращает true
```

<a id="sym-1602251"></a>

## FMobileJSStructDeserializerBackend::ReadProperty

Source/Runtime/WebBrowser/Private/MobileJS/MobileJSStructDeserializerBackend.cpp, строка 65 · function

```
bool FMobileJSStructDeserializerBackend::ReadProperty(FProperty * Property,FProperty * Outer,void * Data,int32 ArrayIndex)
```

AST · строки 65–94

```
67 Выбор ветви — switch (GetLastNotation())
69   Ветка EJsonNotation::String
71     Если (Property->IsA<FStructProperty>())
73       Объявляет — FStructProperty* StructProperty = CastField<FStructProperty>(Property);
75       Если ( StructProperty->Struct == FWebJSFunction::StaticStruct())
78         Объявляет — FGuid CallbackID;
79         Если (!FGuid::Parse(GetReader()->GetValueAsString(), CallbackID))
81           Возвращает false
84         Объявляет — FWebJSFunction CallbackObject(Scripting, CallbackID);
85         Возвращает SetPropertyValue<FStructProperty, FWebJSFunction>(Property, Outer, Data, ArrayIndex, CallbackObject)
89     Выходит из ближайшего цикла или switch — break;
93 Возвращает FJsonStructDeserializerBackend::ReadProperty(Property, Outer, Data, ArrayIndex)
```

<a id="sym-1602252"></a>

## FMobileJSStructDeserializerBackend::FMobileJSStructDeserializerBackend

Source/Runtime/WebBrowser/Private/MobileJS/MobileJSStructDeserializerBackend.cpp, строка 96 · function

```
FMobileJSStructDeserializerBackend::FMobileJSStructDeserializerBackend(FMobileJSScriptingRef InScripting,const FString & JsonString)
```

AST · строки 96–106

```
97 Инициализирует — : FJsonStructDeserializerBackend(Reader) , Scripting(InScripting) , JsonData() , Reader(JsonData)
103 Объявляет — FTCHARToUTF16 UTF16String(*JsonString, JsonString.Len());
105 Вызывает JsonData.Append((uint8*)UTF16String.Get(), UTF16String.Length() * sizeof(UTF16CHAR))
```

<a id="sym-1602253"></a>

## FMobileJSStructDeserializerBackend::FMobileJSStructDeserializerBackend

Source/Runtime/WebBrowser/Private/MobileJS/MobileJSStructDeserializerBackend.h, строка 17 · prototype

```
FMobileJSStructDeserializerBackend::FMobileJSStructDeserializerBackend(FMobileJSScriptingRef InScripting,const FString & JsonString)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602252)

<a id="sym-1602254"></a>

## FMobileJSStructDeserializerBackend::ReadProperty

Source/Runtime/WebBrowser/Private/MobileJS/MobileJSStructDeserializerBackend.h, строка 19 · prototype

```
bool FMobileJSStructDeserializerBackend::ReadProperty(FProperty * Property,FProperty * Outer,void * Data,int32 ArrayIndex)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602251)

<a id="sym-1602255"></a>

## FMobileJSStructSerializerBackend::WriteProperty

Source/Runtime/WebBrowser/Private/MobileJS/MobileJSStructSerializerBackend.cpp, строка 12 · function

```
void FMobileJSStructSerializerBackend::WriteProperty(const FStructSerializerState & State,int32 ArrayIndex)
```

AST · строки 12–24

```
15 Если (FObjectProperty* ObjectProperty = CastField<FObjectProperty>(State.ValueProperty))
17   Вызывает WriteUObject(State, ObjectProperty->GetPropertyValue_InContainer(State.ValueData, ArrayIndex))
20 Иначе
22   Вызывает FJsonStructSerializerBackend::WriteProperty(State, ArrayIndex)
```

<a id="sym-1602256"></a>

## FMobileJSStructSerializerBackend::WriteUObject

Source/Runtime/WebBrowser/Private/MobileJS/MobileJSStructSerializerBackend.cpp, строка 26 · function

```
void FMobileJSStructSerializerBackend::WriteUObject(const FStructSerializerState & State,UObject * Value)
```

AST · строки 26–44

```
29 Объявляет — FString RawValue = Scripting->ConvertObject(Value);
30 Если ((State.ValueProperty == nullptr) || (State.ValueProperty->ArrayDim > 1) || (State.ValueProperty->GetOwner<FArrayProperty>() != nullptr))
32   Вызывает GetWriter()->WriteRawJSONValue(RawValue)
34 Иначе
34   Если (State.KeyProperty != nullptr)
36     Объявляет — FString KeyString;
37     Вызывает State.KeyProperty->ExportTextItem_Direct(KeyString, State.KeyData, nullptr, nullptr, PPF_None)
38     Вызывает GetWriter()->WriteRawJSONValue(KeyString, RawValue)
40   Иначе
42     Вызывает GetWriter()->WriteRawJSONValue(Scripting->GetBindingName(State.ValueProperty), RawValue)
```

<a id="sym-1602257"></a>

## FMobileJSStructSerializerBackend::ToString

Source/Runtime/WebBrowser/Private/MobileJS/MobileJSStructSerializerBackend.cpp, строка 46 · function

```
FString FMobileJSStructSerializerBackend::ToString()
```

AST · строки 46–51

```
48 Вызывает ReturnBuffer.Add(0)
49 Вызывает ReturnBuffer.Add(0)
50 Возвращает UTF16_TO_TCHAR((UTF16CHAR*)ReturnBuffer.GetData())
```

<a id="sym-1602258"></a>

## FMobileJSStructSerializerBackend::FMobileJSStructSerializerBackend

Source/Runtime/WebBrowser/Private/MobileJS/MobileJSStructSerializerBackend.cpp, строка 53 · function

```
FMobileJSStructSerializerBackend::FMobileJSStructSerializerBackend(TSharedRef<class FMobileJSScripting> InScripting)
```

AST · строки 53–59

```
54 Инициализирует — : FJsonStructSerializerBackend(Writer, EStructSerializerBackendFlags::None) , Scripting(InScripting) , ReturnBuffer() , Writer(ReturnBuffer)
58 Пустое тело функции.
```

<a id="sym-1602259"></a>

## FMobileJSStructSerializerBackend::FMobileJSStructSerializerBackend

Source/Runtime/WebBrowser/Private/MobileJS/MobileJSStructSerializerBackend.h, строка 30 · prototype

```
FMobileJSStructSerializerBackend::FMobileJSStructSerializerBackend(FMobileJSScriptingRef InScripting)
```

Комментарий исходника

```
Creates and initializes a new instance.

@param InScripting An instance of a web browser scripting obnject.
```

<a id="sym-1602260"></a>

## FMobileJSStructSerializerBackend::WriteProperty

Source/Runtime/WebBrowser/Private/MobileJS/MobileJSStructSerializerBackend.h, строка 33 · prototype

```
void FMobileJSStructSerializerBackend::WriteProperty(const FStructSerializerState & State,int32 ArrayIndex=0)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602255)

<a id="sym-1602261"></a>

## FMobileJSStructSerializerBackend::ToString

Source/Runtime/WebBrowser/Private/MobileJS/MobileJSStructSerializerBackend.h, строка 35 · prototype

```
FString FMobileJSStructSerializerBackend::ToString()
```

[Разбор связанной реализации](symbols-1603.md#sym-1602257)

<a id="sym-1602262"></a>

## FMobileJSStructSerializerBackend::WriteUObject

Source/Runtime/WebBrowser/Private/MobileJS/MobileJSStructSerializerBackend.h, строка 38 · prototype

```
void FMobileJSStructSerializerBackend::WriteUObject(const FStructSerializerState & State,UObject * Value)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602256)

<a id="sym-1602263"></a>

## NativeFuncs::WriteValue

Source/Runtime/WebBrowser/Private/Native/NativeJSScripting.cpp, строка 19 · function

```
void NativeFuncs::WriteValue(FJsonWriterRef Writer,const FString & Key,const ValueType & Value)
```

Передаёт управление Writer->WriteValue с аргументами Key, Value. Сам вызов записан как отдельная инструкция.

AST · строки 19–22

```
21 Вызывает Writer->WriteValue(Key, Value)
```

<a id="sym-1602264"></a>

## NativeFuncs::WriteNull

Source/Runtime/WebBrowser/Private/Native/NativeJSScripting.cpp, строка 23 · function

```
void NativeFuncs::WriteNull(FJsonWriterRef Writer,const FString & Key)
```

Передаёт управление Writer->WriteNull с аргументами Key. Сам вызов записан как отдельная инструкция.

AST · строки 23–26

```
25 Вызывает Writer->WriteNull(Key)
```

<a id="sym-1602265"></a>

## NativeFuncs::WriteArrayStart

Source/Runtime/WebBrowser/Private/Native/NativeJSScripting.cpp, строка 27 · function

```
void NativeFuncs::WriteArrayStart(FJsonWriterRef Writer,const FString & Key)
```

Передаёт управление Writer->WriteArrayStart с аргументами Key. Сам вызов записан как отдельная инструкция.

AST · строки 27–30

```
29 Вызывает Writer->WriteArrayStart(Key)
```

<a id="sym-1602266"></a>

## NativeFuncs::WriteObjectStart

Source/Runtime/WebBrowser/Private/Native/NativeJSScripting.cpp, строка 31 · function

```
void NativeFuncs::WriteObjectStart(FJsonWriterRef Writer,const FString & Key)
```

Передаёт управление Writer->WriteObjectStart с аргументами Key. Сам вызов записан как отдельная инструкция.

AST · строки 31–34

```
33 Вызывает Writer->WriteObjectStart(Key)
```

<a id="sym-1602267"></a>

## NativeFuncs::WriteRaw

Source/Runtime/WebBrowser/Private/Native/NativeJSScripting.cpp, строка 35 · function

```
void NativeFuncs::WriteRaw(FJsonWriterRef Writer,const FString & Key,const FString & Value)
```

Передаёт управление Writer->WriteRawJSONValue с аргументами Key, Value. Сам вызов записан как отдельная инструкция.

AST · строки 35–38

```
37 Вызывает Writer->WriteRawJSONValue(Key, Value)
```

<a id="sym-1602268"></a>

## NativeFuncs::WriteValue

Source/Runtime/WebBrowser/Private/Native/NativeJSScripting.cpp, строка 39 · function

```
void NativeFuncs::WriteValue(FJsonWriterRef Writer,const int,const ValueType & Value)
```

Передаёт управление Writer->WriteValue с аргументами Value. Сам вызов записан как отдельная инструкция.

AST · строки 39–42

```
41 Вызывает Writer->WriteValue(Value)
```

<a id="sym-1602269"></a>

## NativeFuncs::WriteNull

Source/Runtime/WebBrowser/Private/Native/NativeJSScripting.cpp, строка 43 · function

```
void NativeFuncs::WriteNull(FJsonWriterRef Writer,int)
```

Передаёт управление Writer->WriteNull без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 43–46

```
45 Вызывает Writer->WriteNull()
```

<a id="sym-1602270"></a>

## NativeFuncs::WriteArrayStart

Source/Runtime/WebBrowser/Private/Native/NativeJSScripting.cpp, строка 47 · function

```
void NativeFuncs::WriteArrayStart(FJsonWriterRef Writer,int)
```

Передаёт управление Writer->WriteArrayStart без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 47–50

```
49 Вызывает Writer->WriteArrayStart()
```

<a id="sym-1602271"></a>

## NativeFuncs::WriteObjectStart

Source/Runtime/WebBrowser/Private/Native/NativeJSScripting.cpp, строка 51 · function

```
void NativeFuncs::WriteObjectStart(FJsonWriterRef Writer,int)
```

Передаёт управление Writer->WriteObjectStart без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 51–54

```
53 Вызывает Writer->WriteObjectStart()
```

<a id="sym-1602272"></a>

## NativeFuncs::WriteRaw

Source/Runtime/WebBrowser/Private/Native/NativeJSScripting.cpp, строка 55 · function

```
void NativeFuncs::WriteRaw(FJsonWriterRef Writer,int,const FString & Value)
```

Передаёт управление Writer->WriteRawJSONValue с аргументами Value. Сам вызов записан как отдельная инструкция.

AST · строки 55–58

```
57 Вызывает Writer->WriteRawJSONValue(Value)
```

<a id="sym-1602273"></a>

## NativeFuncs::WriteJsParam

Source/Runtime/WebBrowser/Private/Native/NativeJSScripting.cpp, строка 61 · function

```
bool NativeFuncs::WriteJsParam(FNativeJSScriptingRef Scripting,FJsonWriterRef Writer,const KeyType & Key,FWebJSParam & Param)
```

AST · строки 61–123

```
63 Выбор ветви — switch (Param.Tag)
65   Ветка FWebJSParam::PTYPE_NULL
66     Вызывает WriteNull(Writer, Key)
67     Выходит из ближайшего цикла или switch — break;
68   Ветка FWebJSParam::PTYPE_BOOL
69     Вызывает WriteValue(Writer, Key, Param.BoolValue)
70     Выходит из ближайшего цикла или switch — break;
71   Ветка FWebJSParam::PTYPE_DOUBLE
72     Вызывает WriteValue(Writer, Key, Param.DoubleValue)
73     Выходит из ближайшего цикла или switch — break;
74   Ветка FWebJSParam::PTYPE_INT
75     Вызывает WriteValue(Writer, Key, Param.IntValue)
76     Выходит из ближайшего цикла или switch — break;
77   Ветка FWebJSParam::PTYPE_STRING
78     Вызывает WriteValue(Writer, Key, *Param.StringValue)
79     Выходит из ближайшего цикла или switch — break;
80   Ветка FWebJSParam::PTYPE_OBJECT
82     Если (Param.ObjectValue == nullptr)
84       Вызывает WriteNull(Writer, Key)
86     Иначе
88       Объявляет — FString ConvertedObject = Scripting->ConvertObject(Param.ObjectValue);
89       Вызывает WriteRaw(Writer, Key, ConvertedObject)
91     Выходит из ближайшего цикла или switch — break;
93   Ветка FWebJSParam::PTYPE_STRUCT
95     Объявляет — FString ConvertedStruct = Scripting->ConvertStruct(Param.StructValue->GetTypeInfo(), Param.StructValue->GetData());
96     Вызывает WriteRaw(Writer, Key, ConvertedStruct)
97     Выходит из ближайшего цикла или switch — break;
99   Ветка FWebJSParam::PTYPE_ARRAY
101     Вызывает WriteArrayStart(Writer, Key)
102     Цикл — for(int i=0; i < Param.ArrayValue->Num(); ++i)
104       Вызывает WriteJsParam(Scripting, Writer, i, (*Param.ArrayValue)[i])
106     Вызывает Writer->WriteArrayEnd()
107     Выходит из ближайшего цикла или switch — break;
109   Ветка FWebJSParam::PTYPE_MAP
111     Вызывает WriteObjectStart(Writer, Key)
112     Перебор — for(auto& Pair : *Param.MapValue)
114       Вызывает WriteJsParam(Scripting, Writer, *Pair.Key, Pair.Value)
116     Вызывает Writer->WriteObjectEnd()
117     Выходит из ближайшего цикла или switch — break;
119   Ветка default
120     Возвращает false
122 Возвращает true
```

<a id="sym-1602274"></a>

## GetObjectPostInitScript

Source/Runtime/WebBrowser/Private/Native/NativeJSScripting.cpp, строка 127 · function

```
FString GetObjectPostInitScript(const FString & Name,const FString & FullyQualifiedName)
```

AST · строки 127–130

```
129 Возвращает FString::Printf(TEXT("(function(){document.dispatchEvent(new CustomEvent('%s:ready', {details: %s}));})();"), *Name, *FullyQualifiedName)
```

<a id="sym-1602275"></a>

## FNativeJSScripting::BindUObject

Source/Runtime/WebBrowser/Private/Native/NativeJSScripting.cpp, строка 132 · function

```
void FNativeJSScripting::BindUObject(const FString & Name,UObject * Object,bool bIsPermanent)
```

AST · строки 132–160

```
134 Объявляет — const FString ExposedName = GetBindingName(Name, Object);
136 Объявляет — FString Converted = ConvertObject(Object);
137 Если (bIsPermanent)
140   Если (PermanentUObjectsByName.Contains(ExposedName) || BoundObjects[Object].bIsPermanent)
142     Завершает вызов без значения
145   Записывает в BoundObjects[Object] значение {true, -1}
146   Вызывает PermanentUObjectsByName.Add(ExposedName, Object)
149 Если (!bLoaded)
151   Вызывает PageLoaded()
153 Иначе
155   Объявляет — const FString& EscapedName = ExposedName.ReplaceCharWithEscapedChar();
156   Объявляет — FString SetValueScript = FString::Printf(TEXT("window.ue['%s'] = %s;"), *EscapedName, *Converted);
157   Вызывает SetValueScript.Append(GetObjectPostInitScript(EscapedName, FString::Printf(TEXT("window.ue['%s']"), *EscapedName)))
158   Вызывает ExecuteJavascript(SetValueScript)
```

<a id="sym-1602276"></a>

## FNativeJSScripting::ExecuteJavascript

Source/Runtime/WebBrowser/Private/Native/NativeJSScripting.cpp, строка 162 · function

```
void FNativeJSScripting::ExecuteJavascript(const FString & Javascript)
```

AST · строки 162–169

```
164 Объявляет — TSharedPtr<FNativeWebBrowserProxy> Window = WindowPtr.Pin();
165 Если (Window.IsValid())
167   Вызывает Window->ExecuteJavascript(Javascript)
```

<a id="sym-1602277"></a>

## FNativeJSScripting::UnbindUObject

Source/Runtime/WebBrowser/Private/Native/NativeJSScripting.cpp, строка 171 · function

```
void FNativeJSScripting::UnbindUObject(const FString & Name,UObject * Object,bool bIsPermanent)
```

AST · строки 171–191

```
173 Объявляет — const FString ExposedName = GetBindingName(Name, Object);
174 Если (bIsPermanent)
177   Если (PermanentUObjectsByName.Contains(ExposedName) && (Object == nullptr || PermanentUObjectsByName[ExposedName] == Object))
179     Записывает в Object значение PermanentUObjectsByName.FindAndRemoveChecked(ExposedName)
180     Вызывает BoundObjects.Remove(Object)
181     Завершает вызов без значения
183   Иначе
185     Завершает вызов без значения
189 Объявляет — FString DeleteValueScript = FString::Printf(TEXT("delete window.ue['%s'];"), *ExposedName.ReplaceCharWithEscapedChar());
190 Вызывает ExecuteJavascript(DeleteValueScript)
```

<a id="sym-1602278"></a>

## ParseParams

Source/Runtime/WebBrowser/Private/Native/NativeJSScripting.cpp, строка 193 · function

```
int32 ParseParams(const FString & ParamStr,TArray<FString> & OutArray)
```

AST · строки 193–215

```
195 Вызывает OutArray.Reset()
196 Объявляет — const TCHAR *Start = *ParamStr;
197 Если (Start && *Start != TEXT('\0'))
199   Объявляет — int32 DelimLimit = 4;
200   Цикл с условием — while (const TCHAR *At = FCString::Strstr(Start, TEXT("/")))
202     Вызывает OutArray.Emplace(FString::ConstructFromPtrSize(Start, At - Start))
203     Записывает в Start значение At + 1
204     Если (--DelimLimit == 0)
206       Выходит из ближайшего цикла или switch — break;
209   Если (*Start)
211     Вызывает OutArray.Emplace(Start)
214 Возвращает OutArray.Num()
```

<a id="sym-1602279"></a>

## FNativeJSScripting::OnJsMessageReceived

Source/Runtime/WebBrowser/Private/Native/NativeJSScripting.cpp, строка 217 · function

```
bool FNativeJSScripting::OnJsMessageReceived(const FString & Message)
```

AST · строки 217–234

```
219 Вызывает check(IsInGameThread())
221 Объявляет — bool Result = false;
222 Объявляет — TArray<FString> Params;
223 Если (ParseParams(Message, Params))
225   Объявляет — FString Command = Params[0];
226   Вызывает Params.RemoveAt(0, 1)
228   Если (Command == NativeFuncs::ExecuteMethodCommand)
230     Записывает в Result значение HandleExecuteUObjectMethodMessage(Params)
233 Возвращает Result
```

<a id="sym-1602280"></a>

## FNativeJSScripting::ConvertStruct

Source/Runtime/WebBrowser/Private/Native/NativeJSScripting.cpp, строка 236 · function

```
FString FNativeJSScripting::ConvertStruct(UStruct * TypeInfo,const void * StructPtr)
```

AST · строки 236–248

```
238 Объявляет — TArray<uint8> ReturnBuffer;
239 Объявляет — FMemoryWriter Writer(ReturnBuffer);
241 Объявляет — FNativeJSStructSerializerBackend ReturnBackend = FNativeJSStructSerializerBackend(SharedThis(this), Writer);
242 Вызывает FStructSerializer::Serialize(StructPtr, *TypeInfo, ReturnBackend)
245 Вызывает ReturnBuffer.Add(0)
246 Вызывает ReturnBuffer.Add(0)
247 Возвращает UTF16_TO_TCHAR((UTF16CHAR*)ReturnBuffer.GetData())
```

<a id="sym-1602281"></a>

## FNativeJSScripting::ConvertObject

Source/Runtime/WebBrowser/Private/Native/NativeJSScripting.cpp, строка 250 · function

```
FString FNativeJSScripting::ConvertObject(UObject * Object)
```

AST · строки 250–309

```
252 Вызывает RetainBinding(Object)
253 Объявляет — UClass* Class = Object->GetClass();
255 Объявляет — bool first = true;
256 Объявляет — FString Result = "(function(){ return Object.create({";
257 Цикл — for (TFieldIterator<UFunction> FunctionIt(Class, EFieldIteratorFlags::IncludeSuper); FunctionIt; ++FunctionIt)
259   Объявляет — UFunction* Function = *FunctionIt;
260   Если (!first)
262     Вызывает Result.Append(TEXT(","))
264   Иначе
266     Записывает в first значение false
268   Вызывает Result.Append(*GetBindingName(Function))
269   Вызывает Result.Append(TEXT(": function "))
270   Вызывает Result.Append(*GetBindingName(Function))
271   Вызывает Result.Append(TEXT(" ("))
273   Объявляет — bool firstArg = true;
274   Цикл — for ( TFieldIterator<FProperty> It(Function); It; ++It )
276     Объявляет — FProperty* Param = *It;
277     Если (Param->PropertyFlags & CPF_Parm && ! (Param->PropertyFlags & CPF_ReturnParm) )
279       Объявляет — FStructProperty *StructProperty = CastField<FStructProperty>(Param);
280       Если (!StructProperty || !StructProperty->Struct->IsChildOf(FWebJSResponse::StaticStruct()))
282         Если (!firstArg)
284           Вызывает Result.Append(TEXT(", "))
286         Иначе
288           Записывает в firstArg значение false
290         Вызывает Result.Append(*GetBindingName(Param))
295   Вызывает Result.Append(TEXT(")"))
298   Объявляет — int32 Priority = Function->RPCResponseId == 0 ? 2 : FMath::Clamp((int32)Function->RPCResponseId, 1, 5) - 1;
300   Вызывает Result.Append(TEXT(" {return window.ue.$.executeMethod('"))
301   Вызывает Result.Append(FString::FromInt(Priority))
302   Вызывает Result.Append(TEXT("',this.$id, arguments)}"))
304 Вызывает Result.Append(TEXT("},{"))
305 Вызывает Result.Append(TEXT("$id: {writable: false, configurable:false, enumerable: false, value: '"))
306 Вызывает Result.Append(*PtrToGuid(Object).ToString(EGuidFormats::Digits))
307 Вызывает Result.Append(TEXT("'}})})()"))
308 Возвращает Result
```

<a id="sym-1602282"></a>

## FNativeJSScripting::InvokeJSFunction

Source/Runtime/WebBrowser/Private/Native/NativeJSScripting.cpp, строка 311 · function

```
void FNativeJSScripting::InvokeJSFunction(FGuid FunctionId,int32 ArgCount,FWebJSParam Arguments[],bool bIsError)
```

AST · строки 311–335

```
313 Если (!IsValid())
315   Завершает вызов без значения
318 Объявляет — FString CallbackScript = FString::Printf(TEXT("window.ue.$.invokeCallback('%s', %s, "), *FunctionId.ToString(EGuidFormats::Digits), (bIsError) ? TEXT("true") : TEXT("false"));
320 Объявляет — TArray<uint8> Buffer;
321 Объявляет — FMemoryWriter MemoryWriter(Buffer);
322 Объявляет — NativeFuncs::FJsonWriterRef JsonWriter = TJsonWriter<>::Create(&MemoryWriter);
323 Вызывает JsonWriter->WriteArrayStart()
324 Цикл — for (int i = 0; i < ArgCount; i++)
326   Вызывает NativeFuncs::WriteJsParam(SharedThis(this), JsonWriter, i, Arguments[i])
328 Вызывает JsonWriter->WriteArrayEnd()
329 Вызывает CallbackScript.Append((TCHAR*)Buffer.GetData(), Buffer.Num() / sizeof(TCHAR))
331 Вызывает CallbackScript.Append(TEXT(")"))
333 Вызывает ExecuteJavascript(CallbackScript)
```

<a id="sym-1602283"></a>

## FNativeJSScripting::InvokeJSFunctionRaw

Source/Runtime/WebBrowser/Private/Native/NativeJSScripting.cpp, строка 337 · function

```
void FNativeJSScripting::InvokeJSFunctionRaw(FGuid FunctionId,const FString & RawJSValue,bool bIsError)
```

AST · строки 337–347

```
339 Если (!IsValid())
341   Завершает вызов без значения
344 Объявляет — FString CallbackScript = FString::Printf(TEXT("window.ue.$.invokeCallback('%s', %s, [%s])"), *FunctionId.ToString(EGuidFormats::Digits), (bIsError)?TEXT("true"):TEXT("false"), *RawJSValue);
346 Вызывает ExecuteJavascript(CallbackScript)
```

<a id="sym-1602284"></a>

## FNativeJSScripting::InvokeJSErrorResult

Source/Runtime/WebBrowser/Private/Native/NativeJSScripting.cpp, строка 349 · function

```
void FNativeJSScripting::InvokeJSErrorResult(FGuid FunctionId,const FString & Error)
```

AST · строки 349–353

```
351 Объявляет — FWebJSParam Args[1] = {FWebJSParam(Error)};
352 Вызывает InvokeJSFunction(FunctionId, 1, Args, true)
```

<a id="sym-1602285"></a>

## FNativeJSScripting::HandleExecuteUObjectMethodMessage

Source/Runtime/WebBrowser/Private/Native/NativeJSScripting.cpp, строка 355 · function

```
bool FNativeJSScripting::HandleExecuteUObjectMethodMessage(const TArray<FString> & MessageArgs)
```

AST · строки 355–497

```
357 Если (MessageArgs.Num() != 4)
359   Возвращает false
362 Объявляет — const FString& ObjectIdStr = MessageArgs[0];
363 Объявляет — FGuid ObjectKey;
364 Объявляет — UObject* Object = nullptr;
365 Если (FGuid::Parse(ObjectIdStr, ObjectKey))
367   Записывает в Object значение GuidToPtr(ObjectKey)
369 Иначе
369   Если (PermanentUObjectsByName.Contains(ObjectIdStr))
371     Записывает в Object значение PermanentUObjectsByName[ObjectIdStr]
374 Если (Object == nullptr)
377   Возвращает false
381 Объявляет — FGuid ResultCallbackId;
382 Если (!FGuid::Parse(MessageArgs[1], ResultCallbackId))
385   Возвращает false
388 Объявляет — FName MethodName = FName(*MessageArgs[2]);
389 Объявляет — UFunction* Function = Object->FindFunction(MethodName);
390 Если (!Function)
392   Вызывает InvokeJSErrorResult(ResultCallbackId, TEXT("Unknown UObject Function"))
393   Возвращает true
397 Объявляет — uint16 ParamsSize = Function->ParmsSize;
398 Объявляет — TArray<uint8> Params;
399 Объявляет — FProperty* ReturnParam = nullptr;
400 Объявляет — FProperty* PromiseParam = nullptr;
402 Если (ParamsSize > 0)
405   Цикл — for ( TFieldIterator<FProperty> It(Function); It; ++It )
407     Объявляет — FProperty* Param = *It;
408     Если (Param->PropertyFlags & CPF_Parm)
410       Если (Param->PropertyFlags & CPF_ReturnParm)
412         Записывает в ReturnParam значение Param
414       Иначе
416         Объявляет — FStructProperty *StructProperty = CastField<FStructProperty>(Param);
417         Если (StructProperty && StructProperty->Struct->IsChildOf(FWebJSResponse::StaticStruct()))
419           Записывает в PromiseParam значение Param
422       Если (ReturnParam && PromiseParam)
424         Выходит из ближайшего цикла или switch — break;
430   Вызывает Params.AddUninitialized(ParamsSize)
431   Вызывает Function->InitializeStruct(Params.GetData())
434   Объявляет — FTCHARToUTF16 UTF16String(*MessageArgs[3], MessageArgs[3].Len());
436   Объявляет — TArray<uint8> JsonData;
437   Вызывает JsonData.Append((uint8*)UTF16String.Get(), UTF16String.Length() * sizeof(UTF16CHAR))
439   Объявляет — FMemoryReader Reader(JsonData);
440   Объявляет — FNativeJSStructDeserializerBackend Backend = FNativeJSStructDeserializerBackend(SharedThis(this), Reader);
441   Вызывает FStructDeserializer::Deserialize(Params.GetData(), *Function, Backend)
444 Если (PromiseParam)
446   Объявляет — FWebJSResponse* PromisePtr = PromiseParam->ContainerPtrToValuePtr<FWebJSResponse>(Params.GetData());
447   Если (PromisePtr)
449     Записывает в *PromisePtr значение FWebJSResponse(SharedThis(this), ResultCallbackId)
453 Вызывает Object->ProcessEvent(Function, Params.GetData())
454 Если ( ! PromiseParam )
456   Если ( ReturnParam )
458     Объявляет — FStructSerializerPolicies ReturnPolicies;
459     Записывает в ReturnPolicies.PropertyFilter значение [&ReturnParam](const FProperty* CandidateProperty, const FProperty* ParentProperty) { return ParentProperty != nullptr || CandidateProperty == ReturnParam; }
463     Объявляет — TArray<uint8> ReturnBuffer;
464     Объявляет — FMemoryWriter Writer(ReturnBuffer);
466     Объявляет — FNativeJSStructSerializerBackend ReturnBackend = FNativeJSStructSerializerBackend(SharedThis(this), Writer);
467     Вызывает FStructSerializer::Serialize(Params.GetData(), *Function, ReturnBackend, ReturnPolicies)
470     Вызывает ReturnBuffer.Add(0)
471     Вызывает ReturnBuffer.Add(0)
472     Объявляет — const FString ResultJS = UTF16_TO_TCHAR((UTF16CHAR*)ReturnBuffer.GetData());
474     Вызывает InvokeJSFunctionRaw(ResultCallbackId, ResultJS, false)
476   Иначе
478     Вызывает InvokeJSFunction(ResultCallbackId, 0, nullptr, false)
482 Если (Params.Num() > 0)
485   Цикл — for (TFieldIterator<FProperty> It(Function); It && It->HasAnyPropertyFlags(CPF_Parm); ++It)
487     Если (It->HasAnyPropertyFlags(CPF_NoDestructor) || !It->IsInContainer(Function->GetStructureSize()))
489       Переходит к следующей итерации — continue;
492     Вызывает It->DestroyValue_InContainer(Params.GetData())
496 Возвращает true
```

<a id="sym-1602286"></a>

## FNativeJSScripting::HandleExecuteUObjectMethodMessage::__anon7a1164f10102

Source/Runtime/WebBrowser/Private/Native/NativeJSScripting.cpp, строка 460 · function

```
FNativeJSScripting::HandleExecuteUObjectMethodMessage::__anon7a1164f10102(const FProperty* CandidateProperty, const FProperty* ParentProperty)
```

Лямбда AST · строки 460–462

```
459 Захват лямбды — [&ReturnParam]
461 Возвращает ParentProperty != nullptr || CandidateProperty == ReturnParam
```

<a id="sym-1602287"></a>

## FNativeJSScripting::GetInitializeScript

Source/Runtime/WebBrowser/Private/Native/NativeJSScripting.cpp, строка 499 · function

```
FString FNativeJSScripting::GetInitializeScript()
```

AST с фрагментами · строки 499–629

```
501 Объявляет — const FString NativeScriptingInit = TEXT("(function() {")
503 Вызывает TEXT("var util = Object.create({")
508 Вызывает TEXT("uuid: function()")
509 Вызывает TEXT("{")
510 Вызывает TEXT("	var b = new Uint8Array(16); window.crypto.getRandomValues(b);")
511 Вызывает TEXT("	b[6] = b[6]&0xf|0x40; b[8]=b[8]&0x3f|0x80;")
512 Вызывает TEXT("	return Array.prototype.reduce.call(b, function(a,i){return a+((0x100|i).toString(16).substring(1))},'').toUpperCase();")
513 Вызывает TEXT("}, ")
519 Вызывает TEXT("registerCallback: function(callback)")
520 Вызывает TEXT("{")
521 Вызывает TEXT("	var key;")
522 Вызывает TEXT("	for(key in this.callbacks)")
523 Вызывает TEXT("	{")
524 Вызывает TEXT("		if (!this.callbacks[key].isOneShot && this.callbacks[key].accept === callback)")
525 Вызывает TEXT("		{")
526 Вызывает TEXT("			return key;")
527 Вызывает TEXT("		}")
528 Вызывает TEXT("	}")
529 Вызывает TEXT("	key = this.uuid();")
530 Вызывает TEXT("	this.callbacks[key] = {accept:callback, reject:callback, bIsOneShot:false};")
531 Вызывает TEXT("	return key;")
532 Вызывает TEXT("}, ")
534 Вызывает TEXT("registerPromise: function(accept, reject, name)")
535 Вызывает TEXT("{")
536 Вызывает TEXT("	var key = this.uuid();")
537 Вызывает TEXT("	this.callbacks[key] = {accept:accept, reject:reject, bIsOneShot:true, name:name};")
538 Вызывает TEXT("	return key;")
539 Вызывает TEXT("}, ")
542 Вызывает TEXT("returnValToObj: function(args)")
543 Вызывает TEXT("{")
544 Вызывает TEXT("	return Array.prototype.map.call(args, function(item){return item.ReturnValue || item});")
545 Вызывает TEXT("}, ")
548 Вызывает TEXT("invokeCallback: function(key, bIsError, args)")
549 Вызывает TEXT("{")
550 Вызывает TEXT("	var callback = this.callbacks[key];")
551 Вызывает TEXT("	if (typeof callback === 'undefined')")
552 Вызывает TEXT("	{")
553 Вызывает TEXT("		console.error('Unknown callback id', key);")
554 Вызывает TEXT("		return;")
555 Вызывает TEXT("	}")
556 Вызывает TEXT("	if (callback.bIsOneShot)")
557 Вызывает TEXT("	{")
558 Вызывает TEXT("		callback.iwanttodeletethis=true;")
559 Вызывает TEXT("		delete this.callbacks[key];")
560 Вызывает TEXT("	}")
561 Вызывает TEXT("	callback[bIsError?'reject':'accept'].apply(window, this.returnValToObj(args));")
562 Вызывает TEXT("}, ")
566 Вызывает TEXT("argsToDict: function(args)")
567 Вызывает TEXT("{")
568 Вызывает TEXT("	var res = {};")
569 Вызывает TEXT("	args.callee.toString().match(/\\((.+?)\\)/)[1].split(/\\s*,\\s*/).forEach(function(name, idx){res[name]=args[idx]});")
570 Вызывает TEXT("	return res;")
571 Вызывает TEXT("}, ")
574 Вызывает TEXT("sendMessage: function()")
575 Вызывает TEXT("{")
578 Вызывает TEXT("  var delimiter = '/';")
580 Ветка препроцессора — #if PLATFORM_ANDROID
581   Вызывает TEXT("  if(window.JSBridge){")
582   Вызывает TEXT("    window.JSBridge.postMessage('', 'browserProxy', 'handlejs', Array.prototype.slice.call(arguments).join(delimiter));")
583   Вызывает TEXT("  }")
584   Ветка препроцессора — #else
585     Вызывает TEXT("  if(window.webkit && window.webkit.messageHandlers && window.webkit.messageHandlers.browserProxy){")
586     Вызывает TEXT("    window.webkit.messageHandlers.browserProxy.postMessage(Array.prototype.slice.call(arguments).join(delimiter));")
587     Вызывает TEXT("  }")
589 Вызывает TEXT("}, ")
593 Вызывает TEXT("customReplacer: function(key, value)")
594 Вызывает TEXT("{")
595 Вызывает TEXT("	if (typeof value === 'function')")
596 Вызывает TEXT("	{")
597 Вызывает TEXT("		return window.ue.$.registerCallback(value);")
598 Вызывает TEXT("	}")
599 Вызывает TEXT("	return value;")
600 Вызывает TEXT("},")
604 Вызывает TEXT("executeMethod: function(priority, id, args)")
605 Вызывает TEXT("{")
606 Вызывает TEXT("	var self = this;")
609 Вызывает TEXT("	var promiseID;")
610 Вызывает TEXT("	var promise = new Promise(function (accept, reject) ")
611 Вызывает TEXT("	{")
612 Вызывает TEXT("		promiseID = self.registerPromise(accept, reject, args.callee.name)")
613 Вызывает TEXT("	});")
616 Операция — TEXT("	this.sendMessage(priority, '") + NativeFuncs::ExecuteMethodCommand + TEXT("', id, promiseID, args.callee.name, JSON.stringify(this.argsToDict(args), this.customReplacer));")
619 Вызывает TEXT("	return promise;")
620 Вызывает TEXT("}")
621 Вызывает TEXT("},{callbacks: {value:{}}});")
624 Вызывает TEXT("window.ue = Object.create({}, {'$': {writable: false, configurable:false, enumerable: false, value:util}});")
625 Вызывает TEXT("})();")
628 Возвращает NativeScriptingInit
```

<a id="sym-1602288"></a>

## FNativeJSScripting::PageLoaded

Source/Runtime/WebBrowser/Private/Native/NativeJSScripting.cpp, строка 631 · function

```
void FNativeJSScripting::PageLoaded()
```

AST · строки 631–661

```
634 Цикл — for (decltype(BoundObjects)::TIterator It(BoundObjects); It; ++It)
636   Если (!It->Value.bIsPermanent)
638     Вызывает It.RemoveCurrent()
642 Объявляет — FString Script = GetInitializeScript();
644 Перебор — for(auto& Item : PermanentUObjectsByName)
646   Вызывает Script.Append(*FString::Printf(TEXT("window.ue['%s'] = %s;"), *Item.Key.ReplaceCharWithEscapedChar(), *ConvertObject(Item.Value)))
650 Перебор — for (auto& Item : PermanentUObjectsByName)
652   Объявляет — const FString& Name = Item.Key.ReplaceCharWithEscapedChar();
653   Вызывает Script.Append(GetObjectPostInitScript(Name, FString::Printf(TEXT("window.ue['%s']"), *Name)))
657 Вызывает Script.Append(GetObjectPostInitScript(TEXT("ue"), TEXT("window.ue")))
659 Записывает в bLoaded значение true
660 Вызывает ExecuteJavascript(Script)
```

<a id="sym-1602289"></a>

## FNativeJSScripting::FNativeJSScripting

Source/Runtime/WebBrowser/Private/Native/NativeJSScripting.cpp, строка 663 · function

```
FNativeJSScripting::FNativeJSScripting(bool bJSBindingToLoweringEnabled,TSharedRef<FNativeWebBrowserProxy> Window)
```

AST · строки 663–668

```
664 Инициализирует — : FWebJSScripting(bJSBindingToLoweringEnabled) , bLoaded(false)
667 Записывает в WindowPtr значение Window
```

<a id="sym-1602290"></a>

## FNativeJSScripting::FNativeJSScripting

Source/Runtime/WebBrowser/Private/Native/NativeJSScripting.h, строка 24 · prototype

```
FNativeJSScripting::FNativeJSScripting(bool bJSBindingToLoweringEnabled,TSharedRef<FNativeWebBrowserProxy> Window)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602289)

<a id="sym-1602291"></a>

## FNativeJSScripting::BindUObject

Source/Runtime/WebBrowser/Private/Native/NativeJSScripting.h, строка 26 · prototype

```
void FNativeJSScripting::BindUObject(const FString & Name,UObject * Object,bool bIsPermanent=true)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602275)

<a id="sym-1602292"></a>

## FNativeJSScripting::UnbindUObject

Source/Runtime/WebBrowser/Private/Native/NativeJSScripting.h, строка 27 · prototype

```
void FNativeJSScripting::UnbindUObject(const FString & Name,UObject * Object=nullptr,bool bIsPermanent=true)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602277)

<a id="sym-1602293"></a>

## FNativeJSScripting::OnJsMessageReceived

Source/Runtime/WebBrowser/Private/Native/NativeJSScripting.h, строка 29 · prototype

```
bool FNativeJSScripting::OnJsMessageReceived(const FString & Message)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602279)

<a id="sym-1602294"></a>

## FNativeJSScripting::ConvertStruct

Source/Runtime/WebBrowser/Private/Native/NativeJSScripting.h, строка 31 · prototype

```
FString FNativeJSScripting::ConvertStruct(UStruct * TypeInfo,const void * StructPtr)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602280)

<a id="sym-1602295"></a>

## FNativeJSScripting::ConvertObject

Source/Runtime/WebBrowser/Private/Native/NativeJSScripting.h, строка 32 · prototype

```
FString FNativeJSScripting::ConvertObject(UObject * Object)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602281)

<a id="sym-1602296"></a>

## FNativeJSScripting::InvokeJSFunction

Source/Runtime/WebBrowser/Private/Native/NativeJSScripting.h, строка 34 · prototype

```
void FNativeJSScripting::InvokeJSFunction(FGuid FunctionId,int32 ArgCount,FWebJSParam Arguments[],bool bIsError=false)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602282)

<a id="sym-1602297"></a>

## FNativeJSScripting::InvokeJSErrorResult

Source/Runtime/WebBrowser/Private/Native/NativeJSScripting.h, строка 35 · prototype

```
void FNativeJSScripting::InvokeJSErrorResult(FGuid FunctionId,const FString & Error)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602284)

<a id="sym-1602298"></a>

## FNativeJSScripting::PageLoaded

Source/Runtime/WebBrowser/Private/Native/NativeJSScripting.h, строка 36 · prototype

```
void FNativeJSScripting::PageLoaded()
```

[Разбор связанной реализации](symbols-1603.md#sym-1602288)

<a id="sym-1602299"></a>

## FNativeJSScripting::GetInitializeScript

Source/Runtime/WebBrowser/Private/Native/NativeJSScripting.h, строка 39 · prototype

```
FString FNativeJSScripting::GetInitializeScript()
```

[Разбор связанной реализации](symbols-1603.md#sym-1602287)

<a id="sym-1602300"></a>

## FNativeJSScripting::InvokeJSFunctionRaw

Source/Runtime/WebBrowser/Private/Native/NativeJSScripting.h, строка 40 · prototype

```
void FNativeJSScripting::InvokeJSFunctionRaw(FGuid FunctionId,const FString & JSValue,bool bIsError=false)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602283)

<a id="sym-1602301"></a>

## FNativeJSScripting::IsValid

Source/Runtime/WebBrowser/Private/Native/NativeJSScripting.h, строка 41 · function

```
bool FNativeJSScripting::IsValid()
```

AST · строки 41–44

```
43 Возвращает WindowPtr.Pin().IsValid()
```

<a id="sym-1602302"></a>

## FNativeJSScripting::HandleExecuteUObjectMethodMessage

Source/Runtime/WebBrowser/Private/Native/NativeJSScripting.h, строка 47 · prototype

```
bool FNativeJSScripting::HandleExecuteUObjectMethodMessage(const TArray<FString> & Params)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602285)

Комментарий исходника

```
Message handling helpers
```

<a id="sym-1602303"></a>

## FNativeJSScripting::ExecuteJavascript

Source/Runtime/WebBrowser/Private/Native/NativeJSScripting.h, строка 48 · prototype

```
void FNativeJSScripting::ExecuteJavascript(const FString & Javascript)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602276)

<a id="sym-1602304"></a>

## NativeFuncs::SetPropertyValue

Source/Runtime/WebBrowser/Private/Native/NativeJSStructDeserializerBackend.cpp, строка 22 · function

```
bool NativeFuncs::SetPropertyValue(FProperty * Property,FProperty * Outer,void * Data,int32 ArrayIndex,const PropertyType & Value)
```

AST · строки 22–59

```
24 Объявляет — PropertyType* ValuePtr = nullptr;
25 Объявляет — FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Outer);
27 Если (ArrayProperty != nullptr)
29   Если (ArrayProperty->Inner != Property)
31     Возвращает false
34   Объявляет — FScriptArrayHelper ArrayHelper(ArrayProperty, ArrayProperty->template ContainerPtrToValuePtr<void>(Data));
35   Объявляет — int32 Index = ArrayHelper.AddValue();
37   Записывает в ValuePtr значение (PropertyType*)ArrayHelper.GetRawPtr(Index)
39 Иначе
41   Объявляет — FPropertyType* TypedProperty = CastField<FPropertyType>(Property);
43   Если (TypedProperty == nullptr || ArrayIndex >= TypedProperty->ArrayDim)
45     Возвращает false
48   Записывает в ValuePtr значение TypedProperty->template ContainerPtrToValuePtr<PropertyType>(Data, ArrayIndex)
51 Если (ValuePtr == nullptr)
53   Возвращает false
56 Записывает в *ValuePtr значение Value
58 Возвращает true
```

<a id="sym-1602305"></a>

## FNativeJSStructDeserializerBackend::ReadProperty

Source/Runtime/WebBrowser/Private/Native/NativeJSStructDeserializerBackend.cpp, строка 63 · function

```
bool FNativeJSStructDeserializerBackend::ReadProperty(FProperty * Property,FProperty * Outer,void * Data,int32 ArrayIndex)
```

AST · строки 63–92

```
65 Выбор ветви — switch (GetLastNotation())
67   Ветка EJsonNotation::String
69     Если (Property->IsA<FStructProperty>())
71       Объявляет — FStructProperty* StructProperty = CastField<FStructProperty>(Property);
73       Если ( StructProperty->Struct == FWebJSFunction::StaticStruct())
76         Объявляет — FGuid CallbackID;
77         Если (!FGuid::Parse(GetReader()->GetValueAsString(), CallbackID))
79           Возвращает false
82         Объявляет — FWebJSFunction CallbackObject(Scripting, CallbackID);
83         Возвращает NativeFuncs::SetPropertyValue<FStructProperty, FWebJSFunction>(Property, Outer, Data, ArrayIndex, CallbackObject)
87     Выходит из ближайшего цикла или switch — break;
91 Возвращает FJsonStructDeserializerBackend::ReadProperty(Property, Outer, Data, ArrayIndex)
```

<a id="sym-1602306"></a>

## FNativeJSStructDeserializerBackend::FNativeJSStructDeserializerBackend

Source/Runtime/WebBrowser/Private/Native/NativeJSStructDeserializerBackend.cpp, строка 94 · function

```
FNativeJSStructDeserializerBackend::FNativeJSStructDeserializerBackend(FNativeJSScriptingRef InScripting,FMemoryReader & Reader)
```

AST · строки 94–98

```
95 Инициализирует — : FJsonStructDeserializerBackend(Reader) , Scripting(InScripting)
97 Пустое тело функции.
```

<a id="sym-1602307"></a>

## FNativeJSStructDeserializerBackend::FNativeJSStructDeserializerBackend

Source/Runtime/WebBrowser/Private/Native/NativeJSStructDeserializerBackend.h, строка 14 · prototype

```
FNativeJSStructDeserializerBackend::FNativeJSStructDeserializerBackend(FNativeJSScriptingRef InScripting,FMemoryReader & Reader)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602306)

<a id="sym-1602308"></a>

## FNativeJSStructDeserializerBackend::ReadProperty

Source/Runtime/WebBrowser/Private/Native/NativeJSStructDeserializerBackend.h, строка 16 · prototype

```
bool FNativeJSStructDeserializerBackend::ReadProperty(FProperty * Property,FProperty * Outer,void * Data,int32 ArrayIndex)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602305)

<a id="sym-1602309"></a>

## FNativeJSStructSerializerBackend::WriteProperty

Source/Runtime/WebBrowser/Private/Native/NativeJSStructSerializerBackend.cpp, строка 10 · function

```
void FNativeJSStructSerializerBackend::WriteProperty(const FStructSerializerState & State,int32 ArrayIndex)
```

AST · строки 10–22

```
13 Если (FObjectProperty* ObjectProperty = CastField<FObjectProperty>(State.ValueProperty))
15   Вызывает WriteUObject(State, CastFieldChecked<FObjectProperty>(State.ValueProperty)->GetPropertyValue_InContainer(State.ValueData, ArrayIndex))
18 Иначе
20   Вызывает FJsonStructSerializerBackend::WriteProperty(State, ArrayIndex)
```

<a id="sym-1602310"></a>

## FNativeJSStructSerializerBackend::WriteUObject

Source/Runtime/WebBrowser/Private/Native/NativeJSStructSerializerBackend.cpp, строка 24 · function

```
void FNativeJSStructSerializerBackend::WriteUObject(const FStructSerializerState & State,UObject * Value)
```

AST · строки 24–42

```
27 Объявляет — FString RawValue = Scripting->ConvertObject(Value);
28 Если ((State.ValueProperty == nullptr) || (State.ValueProperty->ArrayDim > 1) || State.ValueProperty->GetOwner< FArrayProperty>())
30   Вызывает GetWriter()->WriteRawJSONValue(RawValue)
32 Иначе
32   Если (State.KeyProperty != nullptr)
34     Объявляет — FString KeyString;
35     Вызывает State.KeyProperty->ExportTextItem_Direct(KeyString, State.KeyData, nullptr, nullptr, PPF_None)
36     Вызывает GetWriter()->WriteRawJSONValue(KeyString, RawValue)
38   Иначе
40     Вызывает GetWriter()->WriteRawJSONValue(Scripting->GetBindingName(State.ValueProperty), RawValue)
```

<a id="sym-1602311"></a>

## FNativeJSStructSerializerBackend::FNativeJSStructSerializerBackend

Source/Runtime/WebBrowser/Private/Native/NativeJSStructSerializerBackend.cpp, строка 44 · function

```
FNativeJSStructSerializerBackend::FNativeJSStructSerializerBackend(TSharedRef<class FNativeJSScripting> InScripting,FMemoryWriter & Writer)
```

AST · строки 44–48

```
45 Инициализирует — : FJsonStructSerializerBackend(Writer, EStructSerializerBackendFlags::Default) , Scripting(InScripting)
47 Пустое тело функции.
```

<a id="sym-1602312"></a>

## FNativeJSStructSerializerBackend::FNativeJSStructSerializerBackend

Source/Runtime/WebBrowser/Private/Native/NativeJSStructSerializerBackend.h, строка 27 · prototype

```
FNativeJSStructSerializerBackend::FNativeJSStructSerializerBackend(FNativeJSScriptingRef InScripting,FMemoryWriter & Writer)
```

Комментарий исходника

```
Creates and initializes a new instance.

@param InScripting An instance of a web browser scripting obnject.
```

<a id="sym-1602313"></a>

## FNativeJSStructSerializerBackend::WriteProperty

Source/Runtime/WebBrowser/Private/Native/NativeJSStructSerializerBackend.h, строка 30 · prototype

```
void FNativeJSStructSerializerBackend::WriteProperty(const FStructSerializerState & State,int32 ArrayIndex=0)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602309)

<a id="sym-1602314"></a>

## FNativeJSStructSerializerBackend::WriteUObject

Source/Runtime/WebBrowser/Private/Native/NativeJSStructSerializerBackend.h, строка 33 · prototype

```
void FNativeJSStructSerializerBackend::WriteUObject(const FStructSerializerState & State,UObject * Value)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602310)

<a id="sym-1602315"></a>

## FNativeWebBrowserProxy::FNativeWebBrowserProxy

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.cpp, строка 9 · function

```
FNativeWebBrowserProxy::FNativeWebBrowserProxy(bool bInJSBindingToLoweringEnabled)
```

AST · строки 9–13

```
10 Инициализирует — : bJSBindingToLoweringEnabled(bInJSBindingToLoweringEnabled)
11 Пустое тело функции.
```

<a id="sym-1602316"></a>

## FNativeWebBrowserProxy::Initialize

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.cpp, строка 15 · function

```
void FNativeWebBrowserProxy::Initialize()
```

AST · строки 15–19

```
17 Записывает в Scripting значение MakeShareable(new FNativeJSScripting(bJSBindingToLoweringEnabled, SharedThis(this)))
18 Вызывает FEmbeddedDelegates::GetNativeToEmbeddedParamsDelegateForSubsystem(TEXT("browserProxy")).AddRaw(this, &FNativeWebBrowserProxy::HandleEmbeddedCommunication)
```

<a id="sym-1602317"></a>

## FNativeWebBrowserProxy::~FNativeWebBrowserProxy

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.cpp, строка 21 · function

```
FNativeWebBrowserProxy::~FNativeWebBrowserProxy()
```

AST · строки 21–24

```
23 Вызывает FEmbeddedDelegates::GetNativeToEmbeddedParamsDelegateForSubsystem(TEXT("browserProxy")).RemoveAll(this)
```

<a id="sym-1602318"></a>

## FNativeWebBrowserProxy::OnJsMessageReceived

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.cpp, строка 26 · function

```
bool FNativeWebBrowserProxy::OnJsMessageReceived(const FString & Message)
```

Возвращает результат Scripting->OnJsMessageReceived с аргументами Message. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает Scripting->OnJsMessageReceived(Message)
```

<a id="sym-1602319"></a>

## FNativeWebBrowserProxy::HandleEmbeddedCommunication

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.cpp, строка 31 · function

```
void FNativeWebBrowserProxy::HandleEmbeddedCommunication(const FEmbeddedCallParamsHelper & Params)
```

AST · строки 31–51

```
33 Объявляет — FString Error;
34 Если (Params.Command == "handlejs")
36   Объявляет — FString Message = Params.Parameters.FindRef(TEXT("script"));
37   Если (!Message.IsEmpty())
39     Если (!OnJsMessageReceived(Message))
41       Записывает в Error значение TEXT("Command failed")
45 Иначе
45   Если (Params.Command == "pageload")
47     Вызывает Scripting->PageLoaded()
50 Вызывает Params.OnCompleteDelegate(FEmbeddedCommunicationMap(), Error)
```

<a id="sym-1602320"></a>

## FNativeWebBrowserProxy::LoadURL

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.cpp, строка 53 · function

```
void FNativeWebBrowserProxy::LoadURL(FString NewURL)
```

AST · строки 53–55

```
54 Пустое тело функции.
```

<a id="sym-1602321"></a>

## FNativeWebBrowserProxy::LoadString

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.cpp, строка 57 · function

```
void FNativeWebBrowserProxy::LoadString(FString Contents,FString DummyURL)
```

AST · строки 57–59

```
58 Пустое тело функции.
```

<a id="sym-1602322"></a>

## FNativeWebBrowserProxy::SetViewportSize

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.cpp, строка 61 · function

```
void FNativeWebBrowserProxy::SetViewportSize(FIntPoint WindowSize,FIntPoint WindowPos)
```

AST · строки 61–63

```
62 Пустое тело функции.
```

<a id="sym-1602323"></a>

## FNativeWebBrowserProxy::GetViewportSize

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.cpp, строка 65 · function

```
FIntPoint FNativeWebBrowserProxy::GetViewportSize() const
```

Возвращает результат FIntPoint с аргументами ForceInitToZero. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–68

```
67 Возвращает FIntPoint(ForceInitToZero)
```

<a id="sym-1602324"></a>

## FNativeWebBrowserProxy::GetTexture

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.cpp, строка 70 · function

```
FSlateShaderResource * FNativeWebBrowserProxy::GetTexture(bool bIsPopup)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 70–73

```
72 Возвращает nullptr
```

<a id="sym-1602325"></a>

## FNativeWebBrowserProxy::IsValid

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.cpp, строка 75 · function

```
bool FNativeWebBrowserProxy::IsValid() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 75–78

```
77 Возвращает false
```

<a id="sym-1602326"></a>

## FNativeWebBrowserProxy::IsInitialized

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.cpp, строка 80 · function

```
bool FNativeWebBrowserProxy::IsInitialized() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 80–83

```
82 Возвращает true
```

<a id="sym-1602327"></a>

## FNativeWebBrowserProxy::IsClosing

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.cpp, строка 85 · function

```
bool FNativeWebBrowserProxy::IsClosing() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 85–88

```
87 Возвращает false
```

<a id="sym-1602328"></a>

## FNativeWebBrowserProxy::GetDocumentLoadingState

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.cpp, строка 90 · function

```
EWebBrowserDocumentState FNativeWebBrowserProxy::GetDocumentLoadingState() const
```

AST · строки 90–93

```
92 Возвращает EWebBrowserDocumentState::Loading
```

<a id="sym-1602329"></a>

## FNativeWebBrowserProxy::GetTitle

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.cpp, строка 95 · function

```
FString FNativeWebBrowserProxy::GetTitle() const
```

Возвращает результат TEXT с аргументами "". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 95–98

```
97 Возвращает TEXT("")
```

<a id="sym-1602330"></a>

## FNativeWebBrowserProxy::GetUrl

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.cpp, строка 100 · function

```
FString FNativeWebBrowserProxy::GetUrl() const
```

Возвращает результат TEXT с аргументами "". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–103

```
102 Возвращает TEXT("")
```

<a id="sym-1602331"></a>

## FNativeWebBrowserProxy::GetSource

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.cpp, строка 105 · function

```
void FNativeWebBrowserProxy::GetSource(TFunction<void (const FString &)> Callback) const
```

AST · строки 105–108

```
107 Вызывает Callback(FString())
```

<a id="sym-1602332"></a>

## FNativeWebBrowserProxy::SetSupportsMouseWheel

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.cpp, строка 110 · function

```
void FNativeWebBrowserProxy::SetSupportsMouseWheel(bool bValue)
```

AST · строки 110–113

```
111 Пустое тело функции.
```

<a id="sym-1602333"></a>

## FNativeWebBrowserProxy::GetSupportsMouseWheel

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.cpp, строка 115 · function

```
bool FNativeWebBrowserProxy::GetSupportsMouseWheel() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 115–118

```
117 Возвращает false
```

<a id="sym-1602334"></a>

## FNativeWebBrowserProxy::OnKeyDown

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.cpp, строка 120 · function

```
bool FNativeWebBrowserProxy::OnKeyDown(const FKeyEvent & InKeyEvent)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 120–123

```
122 Возвращает false
```

<a id="sym-1602335"></a>

## FNativeWebBrowserProxy::OnKeyUp

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.cpp, строка 125 · function

```
bool FNativeWebBrowserProxy::OnKeyUp(const FKeyEvent & InKeyEvent)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 125–128

```
127 Возвращает false
```

<a id="sym-1602336"></a>

## FNativeWebBrowserProxy::OnKeyChar

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.cpp, строка 130 · function

```
bool FNativeWebBrowserProxy::OnKeyChar(const FCharacterEvent & InCharacterEvent)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 130–133

```
132 Возвращает false
```

<a id="sym-1602337"></a>

## FNativeWebBrowserProxy::OnMouseButtonDown

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.cpp, строка 135 · function

```
FReply FNativeWebBrowserProxy::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent,bool bIsPopup)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–138

```
137 Возвращает FReply::Unhandled()
```

<a id="sym-1602338"></a>

## FNativeWebBrowserProxy::OnMouseButtonUp

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.cpp, строка 140 · function

```
FReply FNativeWebBrowserProxy::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent,bool bIsPopup)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 140–143

```
142 Возвращает FReply::Unhandled()
```

<a id="sym-1602339"></a>

## FNativeWebBrowserProxy::OnMouseButtonDoubleClick

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.cpp, строка 145 · function

```
FReply FNativeWebBrowserProxy::OnMouseButtonDoubleClick(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent,bool bIsPopup)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 145–148

```
147 Возвращает FReply::Unhandled()
```

<a id="sym-1602340"></a>

## FNativeWebBrowserProxy::OnMouseMove

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.cpp, строка 150 · function

```
FReply FNativeWebBrowserProxy::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent,bool bIsPopup)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 150–153

```
152 Возвращает FReply::Unhandled()
```

<a id="sym-1602341"></a>

## FNativeWebBrowserProxy::OnMouseLeave

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.cpp, строка 155 · function

```
void FNativeWebBrowserProxy::OnMouseLeave(const FPointerEvent & MouseEvent)
```

AST · строки 155–157

```
156 Пустое тело функции.
```

<a id="sym-1602342"></a>

## FNativeWebBrowserProxy::OnMouseWheel

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.cpp, строка 159 · function

```
FReply FNativeWebBrowserProxy::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent,bool bIsPopup)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 159–162

```
161 Возвращает FReply::Unhandled()
```

<a id="sym-1602343"></a>

## FNativeWebBrowserProxy::OnFocus

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.cpp, строка 165 · function

```
void FNativeWebBrowserProxy::OnFocus(bool SetFocus,bool bIsPopup)
```

AST · строки 165–167

```
166 Пустое тело функции.
```

<a id="sym-1602344"></a>

## FNativeWebBrowserProxy::OnCaptureLost

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.cpp, строка 169 · function

```
void FNativeWebBrowserProxy::OnCaptureLost()
```

AST · строки 169–171

```
170 Пустое тело функции.
```

<a id="sym-1602345"></a>

## FNativeWebBrowserProxy::CanGoBack

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.cpp, строка 173 · function

```
bool FNativeWebBrowserProxy::CanGoBack() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 173–176

```
175 Возвращает false
```

<a id="sym-1602346"></a>

## FNativeWebBrowserProxy::GoBack

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.cpp, строка 178 · function

```
void FNativeWebBrowserProxy::GoBack()
```

AST · строки 178–180

```
179 Пустое тело функции.
```

<a id="sym-1602347"></a>

## FNativeWebBrowserProxy::CanGoForward

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.cpp, строка 182 · function

```
bool FNativeWebBrowserProxy::CanGoForward() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 182–185

```
184 Возвращает false
```

<a id="sym-1602348"></a>

## FNativeWebBrowserProxy::GoForward

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.cpp, строка 187 · function

```
void FNativeWebBrowserProxy::GoForward()
```

AST · строки 187–189

```
188 Пустое тело функции.
```

<a id="sym-1602349"></a>

## FNativeWebBrowserProxy::IsLoading

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.cpp, строка 191 · function

```
bool FNativeWebBrowserProxy::IsLoading() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 191–194

```
193 Возвращает false
```

<a id="sym-1602350"></a>

## FNativeWebBrowserProxy::Reload

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.cpp, строка 196 · function

```
void FNativeWebBrowserProxy::Reload()
```

AST · строки 196–198

```
197 Пустое тело функции.
```

<a id="sym-1602351"></a>

## FNativeWebBrowserProxy::StopLoad

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.cpp, строка 200 · function

```
void FNativeWebBrowserProxy::StopLoad()
```

AST · строки 200–202

```
201 Пустое тело функции.
```

<a id="sym-1602352"></a>

## FNativeWebBrowserProxy::ExecuteJavascript

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.cpp, строка 204 · function

```
void FNativeWebBrowserProxy::ExecuteJavascript(const FString & Script)
```

AST · строки 204–211

```
206 Объявляет — FEmbeddedCallParamsHelper CallHelper;
207 Записывает в CallHelper.Command значение TEXT("execjs")
208 Записывает в CallHelper.Parameters значение { { TEXT("script"), Script } }
210 Вызывает FEmbeddedDelegates::GetEmbeddedToNativeParamsDelegateForSubsystem(TEXT("webview")).Broadcast(CallHelper)
```

<a id="sym-1602353"></a>

## FNativeWebBrowserProxy::CloseBrowser

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.cpp, строка 213 · function

```
void FNativeWebBrowserProxy::CloseBrowser(bool bForce,bool bBlockTillClosed)
```

AST · строки 213–215

```
214 Пустое тело функции.
```

<a id="sym-1602354"></a>

## FNativeWebBrowserProxy::BindUObject

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.cpp, строка 217 · function

```
void FNativeWebBrowserProxy::BindUObject(const FString & Name,UObject * Object,bool bIsPermanent)
```

Передаёт управление Scripting->BindUObject с аргументами Name, Object, bIsPermanent. Сам вызов записан как отдельная инструкция.

AST · строки 217–220

```
219 Вызывает Scripting->BindUObject(Name, Object, bIsPermanent)
```

<a id="sym-1602355"></a>

## FNativeWebBrowserProxy::UnbindUObject

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.cpp, строка 222 · function

```
void FNativeWebBrowserProxy::UnbindUObject(const FString & Name,UObject * Object,bool bIsPermanent)
```

Передаёт управление Scripting->UnbindUObject с аргументами Name, Object, bIsPermanent. Сам вызов записан как отдельная инструкция.

AST · строки 222–225

```
224 Вызывает Scripting->UnbindUObject(Name, Object, bIsPermanent)
```

<a id="sym-1602356"></a>

## FNativeWebBrowserProxy::GetLoadError

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.cpp, строка 227 · function

```
int FNativeWebBrowserProxy::GetLoadError()
```

AST · строки 227–230

```
229 Возвращает 0
```

<a id="sym-1602357"></a>

## FNativeWebBrowserProxy::SetIsDisabled

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.cpp, строка 232 · function

```
void FNativeWebBrowserProxy::SetIsDisabled(bool bValue)
```

AST · строки 232–234

```
233 Пустое тело функции.
```

<a id="sym-1602358"></a>

## FNativeWebBrowserProxy::GetParentWindow

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.cpp, строка 236 · function

```
TSharedPtr<SWindow> FNativeWebBrowserProxy::GetParentWindow() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 236–239

```
238 Возвращает nullptr
```

<a id="sym-1602359"></a>

## FNativeWebBrowserProxy::SetParentWindow

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.cpp, строка 241 · function

```
void FNativeWebBrowserProxy::SetParentWindow(TSharedPtr<SWindow> Window)
```

AST · строки 241–243

```
242 Пустое тело функции.
```

<a id="sym-1602360"></a>

## FNativeWebBrowserProxy::OnDragEnter

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.cpp, строка 245 · function

```
void FNativeWebBrowserProxy::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 245–248

```
246 Пустое тело функции.
```

<a id="sym-1602361"></a>

## FNativeWebBrowserProxy::OnDragOver

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.cpp, строка 250 · function

```
FReply FNativeWebBrowserProxy::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 250–254

```
253 Возвращает FReply::Unhandled()
```

<a id="sym-1602362"></a>

## FNativeWebBrowserProxy::OnDragLeave

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.cpp, строка 256 · function

```
void FNativeWebBrowserProxy::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

AST · строки 256–259

```
257 Пустое тело функции.
```

<a id="sym-1602363"></a>

## FNativeWebBrowserProxy::OnDrop

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.cpp, строка 261 · function

```
FReply FNativeWebBrowserProxy::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

Возвращает результат FReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 261–265

```
264 Возвращает FReply::Unhandled()
```

<a id="sym-1602364"></a>

## FNativeWebBrowserProxy::FNativeWebBrowserProxy

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.h, строка 16 · prototype

```
FNativeWebBrowserProxy::FNativeWebBrowserProxy(bool bJSBindingToLoweringEnabled)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602315)

<a id="sym-1602365"></a>

## FNativeWebBrowserProxy::Initialize

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.h, строка 17 · prototype

```
void FNativeWebBrowserProxy::Initialize()
```

[Разбор связанной реализации](symbols-1603.md#sym-1602316)

<a id="sym-1602366"></a>

## FNativeWebBrowserProxy::HandleEmbeddedCommunication

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.h, строка 18 · prototype

```
void FNativeWebBrowserProxy::HandleEmbeddedCommunication(const struct FEmbeddedCallParamsHelper & Params)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602319)

<a id="sym-1602367"></a>

## FNativeWebBrowserProxy::OnJsMessageReceived

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.h, строка 19 · prototype

```
bool FNativeWebBrowserProxy::OnJsMessageReceived(const FString & Message)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602318)

<a id="sym-1602368"></a>

## FNativeWebBrowserProxy::~FNativeWebBrowserProxy

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.h, строка 22 · prototype

```
FNativeWebBrowserProxy::~FNativeWebBrowserProxy()
```

[Разбор связанной реализации](symbols-1603.md#sym-1602317)

<a id="sym-1602369"></a>

## FNativeWebBrowserProxy::LoadURL

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.h, строка 27 · prototype

```
void FNativeWebBrowserProxy::LoadURL(FString NewURL)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602320)

<a id="sym-1602370"></a>

## FNativeWebBrowserProxy::LoadString

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.h, строка 28 · prototype

```
void FNativeWebBrowserProxy::LoadString(FString Contents,FString DummyURL)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602321)

<a id="sym-1602371"></a>

## FNativeWebBrowserProxy::SetViewportSize

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.h, строка 29 · prototype

```
void FNativeWebBrowserProxy::SetViewportSize(FIntPoint WindowSize,FIntPoint WindowPos)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602322)

<a id="sym-1602372"></a>

## FNativeWebBrowserProxy::GetViewportSize

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.h, строка 30 · prototype

```
FIntPoint FNativeWebBrowserProxy::GetViewportSize() const
```

[Разбор связанной реализации](symbols-1603.md#sym-1602323)

<a id="sym-1602373"></a>

## FNativeWebBrowserProxy::GetTexture

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.h, строка 32 · prototype

```
class:FSlateShaderResource * FNativeWebBrowserProxy::GetTexture(bool bIsPopup=false)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602324)

<a id="sym-1602374"></a>

## FNativeWebBrowserProxy::IsValid

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.h, строка 33 · prototype

```
bool FNativeWebBrowserProxy::IsValid() const
```

[Разбор связанной реализации](symbols-1603.md#sym-1602325)

<a id="sym-1602375"></a>

## FNativeWebBrowserProxy::IsInitialized

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.h, строка 34 · prototype

```
bool FNativeWebBrowserProxy::IsInitialized() const
```

[Разбор связанной реализации](symbols-1603.md#sym-1602326)

<a id="sym-1602376"></a>

## FNativeWebBrowserProxy::IsClosing

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.h, строка 35 · prototype

```
bool FNativeWebBrowserProxy::IsClosing() const
```

[Разбор связанной реализации](symbols-1603.md#sym-1602327)

<a id="sym-1602377"></a>

## FNativeWebBrowserProxy::GetDocumentLoadingState

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.h, строка 36 · prototype

```
EWebBrowserDocumentState FNativeWebBrowserProxy::GetDocumentLoadingState() const
```

[Разбор связанной реализации](symbols-1603.md#sym-1602328)

<a id="sym-1602378"></a>

## FNativeWebBrowserProxy::GetTitle

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.h, строка 37 · prototype

```
FString FNativeWebBrowserProxy::GetTitle() const
```

[Разбор связанной реализации](symbols-1603.md#sym-1602329)

<a id="sym-1602379"></a>

## FNativeWebBrowserProxy::GetUrl

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.h, строка 38 · prototype

```
FString FNativeWebBrowserProxy::GetUrl() const
```

[Разбор связанной реализации](symbols-1603.md#sym-1602330)

<a id="sym-1602380"></a>

## FNativeWebBrowserProxy::GetSource

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.h, строка 39 · prototype

```
void FNativeWebBrowserProxy::GetSource(TFunction<void (const FString &)> Callback) const
```

[Разбор связанной реализации](symbols-1603.md#sym-1602331)

<a id="sym-1602381"></a>

## FNativeWebBrowserProxy::OnKeyDown

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.h, строка 40 · prototype

```
bool FNativeWebBrowserProxy::OnKeyDown(const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602334)

<a id="sym-1602382"></a>

## FNativeWebBrowserProxy::OnKeyUp

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.h, строка 41 · prototype

```
bool FNativeWebBrowserProxy::OnKeyUp(const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602335)

<a id="sym-1602383"></a>

## FNativeWebBrowserProxy::OnKeyChar

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.h, строка 42 · prototype

```
bool FNativeWebBrowserProxy::OnKeyChar(const FCharacterEvent & InCharacterEvent)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602336)

<a id="sym-1602384"></a>

## FNativeWebBrowserProxy::SetSupportsMouseWheel

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.h, строка 43 · prototype

```
void FNativeWebBrowserProxy::SetSupportsMouseWheel(bool bValue)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602332)

<a id="sym-1602385"></a>

## FNativeWebBrowserProxy::GetSupportsMouseWheel

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.h, строка 44 · prototype

```
bool FNativeWebBrowserProxy::GetSupportsMouseWheel() const
```

[Разбор связанной реализации](symbols-1603.md#sym-1602333)

<a id="sym-1602386"></a>

## FNativeWebBrowserProxy::OnMouseButtonDown

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.h, строка 46 · prototype

```
FReply FNativeWebBrowserProxy::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent,bool bIsPopup)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602337)

<a id="sym-1602387"></a>

## FNativeWebBrowserProxy::OnMouseButtonUp

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.h, строка 47 · prototype

```
FReply FNativeWebBrowserProxy::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent,bool bIsPopup)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602338)

<a id="sym-1602388"></a>

## FNativeWebBrowserProxy::OnMouseButtonDoubleClick

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.h, строка 48 · prototype

```
FReply FNativeWebBrowserProxy::OnMouseButtonDoubleClick(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent,bool bIsPopup)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602339)

<a id="sym-1602389"></a>

## FNativeWebBrowserProxy::OnMouseMove

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.h, строка 49 · prototype

```
FReply FNativeWebBrowserProxy::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent,bool bIsPopup)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602340)

<a id="sym-1602390"></a>

## FNativeWebBrowserProxy::OnMouseLeave

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.h, строка 50 · prototype

```
void FNativeWebBrowserProxy::OnMouseLeave(const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602341)

<a id="sym-1602391"></a>

## FNativeWebBrowserProxy::OnMouseWheel

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.h, строка 51 · prototype

```
FReply FNativeWebBrowserProxy::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent,bool bIsPopup)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602342)

<a id="sym-1602392"></a>

## FNativeWebBrowserProxy::OnDragWindow

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.h, строка 52 · function

```
FOnDragWindow & FNativeWebBrowserProxy::OnDragWindow()
```

Границы Ctags · строки 52–55

```
54 Возвращает DragWindowDelegate
```

<a id="sym-1602393"></a>

## FNativeWebBrowserProxy::OnFocus

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.h, строка 56 · prototype

```
void FNativeWebBrowserProxy::OnFocus(bool SetFocus,bool bIsPopup)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602343)

<a id="sym-1602394"></a>

## FNativeWebBrowserProxy::OnCaptureLost

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.h, строка 57 · prototype

```
void FNativeWebBrowserProxy::OnCaptureLost()
```

[Разбор связанной реализации](symbols-1603.md#sym-1602344)

<a id="sym-1602395"></a>

## FNativeWebBrowserProxy::OnDragEnter

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.h, строка 58 · prototype

```
void FNativeWebBrowserProxy::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602360)

<a id="sym-1602396"></a>

## FNativeWebBrowserProxy::OnDragOver

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.h, строка 59 · prototype

```
FReply FNativeWebBrowserProxy::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602361)

<a id="sym-1602397"></a>

## FNativeWebBrowserProxy::OnDragLeave

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.h, строка 60 · prototype

```
void FNativeWebBrowserProxy::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602362)

<a id="sym-1602398"></a>

## FNativeWebBrowserProxy::OnDrop

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.h, строка 61 · prototype

```
FReply FNativeWebBrowserProxy::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602363)

<a id="sym-1602399"></a>

## FNativeWebBrowserProxy::CanGoBack

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.h, строка 62 · prototype

```
bool FNativeWebBrowserProxy::CanGoBack() const
```

[Разбор связанной реализации](symbols-1603.md#sym-1602345)

<a id="sym-1602400"></a>

## FNativeWebBrowserProxy::GoBack

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.h, строка 63 · prototype

```
void FNativeWebBrowserProxy::GoBack()
```

[Разбор связанной реализации](symbols-1603.md#sym-1602346)

<a id="sym-1602401"></a>

## FNativeWebBrowserProxy::CanGoForward

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.h, строка 64 · prototype

```
bool FNativeWebBrowserProxy::CanGoForward() const
```

[Разбор связанной реализации](symbols-1603.md#sym-1602347)

<a id="sym-1602402"></a>

## FNativeWebBrowserProxy::GoForward

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.h, строка 65 · prototype

```
void FNativeWebBrowserProxy::GoForward()
```

[Разбор связанной реализации](symbols-1603.md#sym-1602348)

<a id="sym-1602403"></a>

## FNativeWebBrowserProxy::IsLoading

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.h, строка 66 · prototype

```
bool FNativeWebBrowserProxy::IsLoading() const
```

[Разбор связанной реализации](symbols-1603.md#sym-1602349)

<a id="sym-1602404"></a>

## FNativeWebBrowserProxy::Reload

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.h, строка 67 · prototype

```
void FNativeWebBrowserProxy::Reload()
```

[Разбор связанной реализации](symbols-1603.md#sym-1602350)

<a id="sym-1602405"></a>

## FNativeWebBrowserProxy::StopLoad

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.h, строка 68 · prototype

```
void FNativeWebBrowserProxy::StopLoad()
```

[Разбор связанной реализации](symbols-1603.md#sym-1602351)

<a id="sym-1602406"></a>

## FNativeWebBrowserProxy::ExecuteJavascript

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.h, строка 69 · prototype

```
void FNativeWebBrowserProxy::ExecuteJavascript(const FString & Script)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602352)

<a id="sym-1602407"></a>

## FNativeWebBrowserProxy::CloseBrowser

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.h, строка 70 · prototype

```
void FNativeWebBrowserProxy::CloseBrowser(bool bForce,bool bBlockTillClosed)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602353)

<a id="sym-1602408"></a>

## FNativeWebBrowserProxy::BindUObject

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.h, строка 71 · prototype

```
void FNativeWebBrowserProxy::BindUObject(const FString & Name,UObject * Object,bool bIsPermanent=true)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602354)

<a id="sym-1602409"></a>

## FNativeWebBrowserProxy::UnbindUObject

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.h, строка 72 · prototype

```
void FNativeWebBrowserProxy::UnbindUObject(const FString & Name,UObject * Object=nullptr,bool bIsPermanent=true)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602355)

<a id="sym-1602410"></a>

## FNativeWebBrowserProxy::GetLoadError

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.h, строка 73 · prototype

```
int FNativeWebBrowserProxy::GetLoadError()
```

[Разбор связанной реализации](symbols-1603.md#sym-1602356)

<a id="sym-1602411"></a>

## FNativeWebBrowserProxy::SetIsDisabled

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.h, строка 74 · prototype

```
void FNativeWebBrowserProxy::SetIsDisabled(bool bValue)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602357)

<a id="sym-1602412"></a>

## FNativeWebBrowserProxy::GetParentWindow

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.h, строка 75 · prototype

```
TSharedPtr<SWindow> FNativeWebBrowserProxy::GetParentWindow() const
```

[Разбор связанной реализации](symbols-1603.md#sym-1602358)

<a id="sym-1602413"></a>

## FNativeWebBrowserProxy::SetParentWindow

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.h, строка 76 · prototype

```
void FNativeWebBrowserProxy::SetParentWindow(TSharedPtr<SWindow> Window)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602359)

<a id="sym-1602414"></a>

## FNativeWebBrowserProxy::ShowFloatingCloseButton

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.h, строка 77 · function

```
void FNativeWebBrowserProxy::ShowFloatingCloseButton(bool bShow,bool bDraggable)
```

AST · строки 77–79

```
78 Пустое тело функции.
```

<a id="sym-1602415"></a>

## FNativeWebBrowserProxy::DECLARE_DERIVED_EVENT

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.h, строка 82 · prototype

```
FNativeWebBrowserProxy::DECLARE_DERIVED_EVENT(FNativeWebBrowserProxy,IWebBrowserWindow::FOnDocumentStateChanged,FOnDocumentStateChanged)
```

[Одноимённые определения макроса](macros.md#macro-266)

Комментарий исходника

```
@todo: None of these are actually called at the moment.
```

<a id="sym-1602416"></a>

## FNativeWebBrowserProxy::OnDocumentStateChanged

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.h, строка 83 · function

```
FOnDocumentStateChanged & FNativeWebBrowserProxy::OnDocumentStateChanged()
```

Границы Ctags · строки 83–86

```
85 Возвращает DocumentStateChangedEvent
```

<a id="sym-1602417"></a>

## FNativeWebBrowserProxy::DECLARE_DERIVED_EVENT

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.h, строка 88 · prototype

```
FNativeWebBrowserProxy::DECLARE_DERIVED_EVENT(FNativeWebBrowserProxy,IWebBrowserWindow::FOnTitleChanged,FOnTitleChanged)
```

[Одноимённые определения макроса](macros.md#macro-266)

<a id="sym-1602418"></a>

## FNativeWebBrowserProxy::OnTitleChanged

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.h, строка 89 · function

```
FOnTitleChanged & FNativeWebBrowserProxy::OnTitleChanged()
```

Границы Ctags · строки 89–92

```
91 Возвращает TitleChangedEvent
```

<a id="sym-1602419"></a>

## FNativeWebBrowserProxy::DECLARE_DERIVED_EVENT

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.h, строка 94 · prototype

```
FNativeWebBrowserProxy::DECLARE_DERIVED_EVENT(FNativeWebBrowserProxy,IWebBrowserWindow::FOnUrlChanged,FOnUrlChanged)
```

[Одноимённые определения макроса](macros.md#macro-266)

<a id="sym-1602420"></a>

## FNativeWebBrowserProxy::OnUrlChanged

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.h, строка 95 · function

```
FOnUrlChanged & FNativeWebBrowserProxy::OnUrlChanged()
```

Границы Ctags · строки 95–98

```
97 Возвращает UrlChangedEvent
```

<a id="sym-1602421"></a>

## FNativeWebBrowserProxy::DECLARE_DERIVED_EVENT

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.h, строка 100 · prototype

```
FNativeWebBrowserProxy::DECLARE_DERIVED_EVENT(FNativeWebBrowserProxy,IWebBrowserWindow::FOnToolTip,FOnToolTip)
```

[Одноимённые определения макроса](macros.md#macro-266)

<a id="sym-1602422"></a>

## FNativeWebBrowserProxy::OnToolTip

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.h, строка 101 · function

```
FOnToolTip & FNativeWebBrowserProxy::OnToolTip()
```

Границы Ctags · строки 101–104

```
103 Возвращает ToolTipEvent
```

<a id="sym-1602423"></a>

## FNativeWebBrowserProxy::DECLARE_DERIVED_EVENT

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.h, строка 106 · prototype

```
FNativeWebBrowserProxy::DECLARE_DERIVED_EVENT(FNativeWebBrowserProxy,IWebBrowserWindow::FOnNeedsRedraw,FOnNeedsRedraw)
```

[Одноимённые определения макроса](macros.md#macro-266)

<a id="sym-1602424"></a>

## FNativeWebBrowserProxy::OnNeedsRedraw

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.h, строка 107 · function

```
FOnNeedsRedraw & FNativeWebBrowserProxy::OnNeedsRedraw()
```

Границы Ctags · строки 107–110

```
109 Возвращает NeedsRedrawEvent
```

<a id="sym-1602425"></a>

## FNativeWebBrowserProxy::OnBeforeBrowse

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.h, строка 112 · function

```
FOnBeforeBrowse & FNativeWebBrowserProxy::OnBeforeBrowse()
```

Границы Ctags · строки 112–115

```
114 Возвращает BeforeBrowseDelegate
```

<a id="sym-1602426"></a>

## FNativeWebBrowserProxy::OnLoadUrl

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.h, строка 117 · function

```
FOnLoadUrl & FNativeWebBrowserProxy::OnLoadUrl()
```

Границы Ctags · строки 117–120

```
119 Возвращает LoadUrlDelegate
```

<a id="sym-1602427"></a>

## FNativeWebBrowserProxy::OnCreateWindow

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.h, строка 122 · function

```
FOnCreateWindow & FNativeWebBrowserProxy::OnCreateWindow()
```

Границы Ctags · строки 122–125

```
124 Возвращает CreateWindowDelegate
```

<a id="sym-1602428"></a>

## FNativeWebBrowserProxy::OnCloseWindow

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.h, строка 127 · function

```
FOnCloseWindow & FNativeWebBrowserProxy::OnCloseWindow()
```

Границы Ctags · строки 127–130

```
129 Возвращает CloseWindowDelegate
```

<a id="sym-1602429"></a>

## FNativeWebBrowserProxy::OnCursorQuery

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.h, строка 132 · function

```
FCursorReply FNativeWebBrowserProxy::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent)
```

Возвращает результат FCursorReply::Unhandled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–135

```
134 Возвращает FCursorReply::Unhandled()
```

<a id="sym-1602430"></a>

## FNativeWebBrowserProxy::OnBeforePopup

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.h, строка 137 · function

```
FOnBeforePopupDelegate & FNativeWebBrowserProxy::OnBeforePopup()
```

Границы Ctags · строки 137–140

```
139 Возвращает BeforePopupDelegate
```

<a id="sym-1602431"></a>

## FNativeWebBrowserProxy::OnBeforeResourceLoad

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.h, строка 142 · function

```
FOnBeforeResourceLoadDelegate & FNativeWebBrowserProxy::OnBeforeResourceLoad()
```

Границы Ctags · строки 142–145

```
144 Возвращает BeforeResourceLoadDelegate
```

<a id="sym-1602432"></a>

## FNativeWebBrowserProxy::OnResourceLoadComplete

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.h, строка 147 · function

```
FOnResourceLoadCompleteDelegate & FNativeWebBrowserProxy::OnResourceLoadComplete()
```

Границы Ctags · строки 147–150

```
149 Возвращает ResourceLoadCompleteDelegate
```

<a id="sym-1602433"></a>

## FNativeWebBrowserProxy::OnConsoleMessage

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.h, строка 152 · function

```
FOnConsoleMessageDelegate & FNativeWebBrowserProxy::OnConsoleMessage()
```

Границы Ctags · строки 152–155

```
154 Возвращает ConsoleMessageDelegate
```

<a id="sym-1602434"></a>

## FNativeWebBrowserProxy::DECLARE_DERIVED_EVENT

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.h, строка 157 · prototype

```
FNativeWebBrowserProxy::DECLARE_DERIVED_EVENT(FNativeWebBrowserProxy,IWebBrowserWindow::FOnShowPopup,FOnShowPopup)
```

[Одноимённые определения макроса](macros.md#macro-266)

<a id="sym-1602435"></a>

## FNativeWebBrowserProxy::OnShowPopup

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.h, строка 158 · function

```
FOnShowPopup & FNativeWebBrowserProxy::OnShowPopup()
```

Границы Ctags · строки 158–161

```
160 Возвращает ShowPopupEvent
```

<a id="sym-1602436"></a>

## FNativeWebBrowserProxy::DECLARE_DERIVED_EVENT

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.h, строка 163 · prototype

```
FNativeWebBrowserProxy::DECLARE_DERIVED_EVENT(FNativeWebBrowserProxy,IWebBrowserWindow::FOnDismissPopup,FOnDismissPopup)
```

[Одноимённые определения макроса](macros.md#macro-266)

<a id="sym-1602437"></a>

## FNativeWebBrowserProxy::OnDismissPopup

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.h, строка 164 · function

```
FOnDismissPopup & FNativeWebBrowserProxy::OnDismissPopup()
```

Границы Ctags · строки 164–167

```
166 Возвращает DismissPopupEvent
```

<a id="sym-1602438"></a>

## FNativeWebBrowserProxy::OnShowDialog

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.h, строка 169 · function

```
FOnShowDialog & FNativeWebBrowserProxy::OnShowDialog()
```

Границы Ctags · строки 169–172

```
171 Возвращает ShowDialogDelegate
```

<a id="sym-1602439"></a>

## FNativeWebBrowserProxy::OnDismissAllDialogs

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.h, строка 174 · function

```
FOnDismissAllDialogs & FNativeWebBrowserProxy::OnDismissAllDialogs()
```

Границы Ctags · строки 174–177

```
176 Возвращает DismissAllDialogsDelegate
```

<a id="sym-1602440"></a>

## FNativeWebBrowserProxy::OnSuppressContextMenu

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.h, строка 179 · function

```
FOnSuppressContextMenu & FNativeWebBrowserProxy::OnSuppressContextMenu()
```

Границы Ctags · строки 179–182

```
181 Возвращает SuppressContextMenuDelgate
```

<a id="sym-1602441"></a>

## FNativeWebBrowserProxy::OnUnhandledKeyDown

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.h, строка 184 · function

```
FOnUnhandledKeyDown & FNativeWebBrowserProxy::OnUnhandledKeyDown()
```

Границы Ctags · строки 184–187

```
186 Возвращает UnhandledKeyDownDelegate
```

<a id="sym-1602442"></a>

## FNativeWebBrowserProxy::OnUnhandledKeyUp

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.h, строка 189 · function

```
FOnUnhandledKeyUp & FNativeWebBrowserProxy::OnUnhandledKeyUp()
```

Границы Ctags · строки 189–192

```
191 Возвращает UnhandledKeyUpDelegate
```

<a id="sym-1602443"></a>

## FNativeWebBrowserProxy::OnUnhandledKeyChar

Source/Runtime/WebBrowser/Private/Native/NativeWebBrowserProxy.h, строка 194 · function

```
FOnUnhandledKeyChar & FNativeWebBrowserProxy::OnUnhandledKeyChar()
```

Границы Ctags · строки 194–197

```
196 Возвращает UnhandledKeyCharDelegate
```

<a id="sym-1602444"></a>

## SWebBrowser::SWebBrowser

Source/Runtime/WebBrowser/Private/SWebBrowser.cpp, строка 16 · function

```
SWebBrowser::SWebBrowser()
```

AST · строки 16–18

```
17 Пустое тело функции.
```

<a id="sym-1602445"></a>

## SWebBrowser::~SWebBrowser

Source/Runtime/WebBrowser/Private/SWebBrowser.cpp, строка 20 · function

```
SWebBrowser::~SWebBrowser()
```

AST · строки 20–25

```
22 Ветка препроцессора — #if WITH_CEF3
23   Вызывает UnbindInputMethodSystem()
```

<a id="sym-1602446"></a>

## SWebBrowser::Tick

Source/Runtime/WebBrowser/Private/SWebBrowser.cpp, строка 27 · function

```
void SWebBrowser::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 27–43

```
29 Вызывает SCompoundWidget::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
31 Ветка препроцессора — #if WITH_EDITOR
32   Ветка препроцессора — #if WITH_CEF3
33     Если (WebBrowserWindow.IsValid())
35       Объявляет — const TSharedPtr<FCEFWebBrowserWindow> CefWebBrowserWindow = StaticCastSharedPtr<FCEFWebBrowserWindow>(WebBrowserWindow);
36       Если (CefWebBrowserWindow.IsValid() && CefWebBrowserWindow->HasResizeBug() && CefWebBrowserWindow->IsCefResizeNeeded())
38         Вызывает CefWebBrowserWindow->RequestCefResize()
```

<a id="sym-1602447"></a>

## SWebBrowser::Construct

Source/Runtime/WebBrowser/Private/SWebBrowser.cpp, строка 45 · function

```
void SWebBrowser::Construct(const FArguments & InArgs,const TSharedPtr<IWebBrowserWindow> & InWebBrowserWindow)
```

AST · строки 45–196

```
47 Записывает в OnLoadCompleted значение InArgs._OnLoadCompleted
48 Записывает в OnLoadError значение InArgs._OnLoadError
49 Записывает в OnLoadStarted значение InArgs._OnLoadStarted
50 Записывает в OnTitleChanged значение InArgs._OnTitleChanged
51 Записывает в OnUrlChanged значение InArgs._OnUrlChanged
52 Записывает в OnBeforeNavigation значение InArgs._OnBeforeNavigation
53 Записывает в OnLoadUrl значение InArgs._OnLoadUrl
54 Записывает в OnShowDialog значение InArgs._OnShowDialog
55 Записывает в OnDismissAllDialogs значение InArgs._OnDismissAllDialogs
56 Записывает в OnBeforePopup значение InArgs._OnBeforePopup
57 Записывает в OnConsoleMessage значение InArgs._OnConsoleMessage
58 Записывает в OnCreateWindow значение InArgs._OnCreateWindow
59 Записывает в OnCloseWindow значение InArgs._OnCloseWindow
60 Записывает в bShowInitialThrobber значение InArgs._ShowInitialThrobber
62 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(SHorizontalBox) .Visibility((InArgs._ShowControls || InArgs._ShowAddressBar) ? EVisibility::Visible : EVisibility::Collapsed) + SHorizontalBox::Slot() .Padding(0, 5) .AutoWidth() [ SNew(SHorizontalBox) .Visibility(InArgs._ShowControls ? EVisibility::Visible : EVisibility::Collapsed) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .Text(LOCTEXT("Back","Back")) .IsEnabled(this, &SWebBrowser::CanGoBack) .OnClicked(this, &SWebBrowser::OnBackClicked) ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .Text(LOCTEXT("Forward", "Forward")) .IsEnabled(this, &SWebBrowser::CanGoForward) .OnClicked(this, &SWebBrowser::OnForwardClicked) ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .Text(this, &SWebBrowser::GetReloadButtonText) .OnClicked(this, &SWebBrowser::OnReloadClicked) ] +SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) .HAlign(HAlign_Right) .Padding(5) [ SNew(STextBlock) .Visibility(InArgs._ShowAddressBar ? EVisibility::Collapsed : EVisibility::Visible ) .Text(this, &SWebBrowser::GetTitleText) .Justification(ETextJustify::Right) ] ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Fill) .Padding(5.f, 5.f) [ // @todo: A proper addressbar widget should go here, for now we use a simple textbox. SAssignNew(InputText, SEditableTextBox) .Visibility(InArgs._ShowAddressBar ? EVisibility::Visible : EVisibility::Collapsed) .OnTextCommitted(this, &SWebBrowser::OnUrlTextCommitted) .Text(this, &SWebBrowser::GetAddressBarUrlText) .SelectAllTextWhenFocused(true) .ClearKeyboardFocusOnCommit(true) .RevertTextOnEscape(true) ] ] +SVerticalBox::Slot() [ SNew(SOverlay) + SOverlay::Slot() [ SAssignNew(BrowserView, SWebBrowserView, InWebBrowserWindow) .ParentWindow(InArgs._ParentWindow) .InitialURL(InArgs._InitialURL) .ContentsToLoad(InArgs._ContentsToLoad) .UserAgentApplication(InArgs._UserAgentApplication) .ShowErrorMessage(InArgs._ShowErrorMessage) .SupportsTransparency(InArgs._SupportsTransparency) .SupportsThumbMouseButtonNavigation(InArgs._SupportsThumbMouseButtonNavigation) .BackgroundColor(InArgs._BackgroundColor) .PopupMenuMethod(InArgs._PopupMenuMethod) .ViewportSize(InArgs._ViewportSize) .OnLoadCompleted(OnLoadCompleted) .OnLoadError(OnLoadError) .OnLoadStarted(OnLoadStarted) .OnTitleChanged(OnTitleChanged) .OnUrlChanged(OnUrlChanged) .OnBeforePopup(OnBeforePopup) .OnCreateWindow(OnCreateWindow) .OnCloseWindow(OnCloseWindow) .OnBeforeNavigation(OnBeforeNavigation) .OnLoadUrl(OnLoadUrl) .OnShowDialog(OnShowDialog) .OnDismissAllDialogs(OnDismissAllDialogs) .Visibility(this, &SWebBrowser::GetViewportVisibility) .OnSuppressContextMenu(InArgs._OnSuppressContextMenu) .OnDragWindow(InArgs._OnDragWindow) .OnConsoleMessage(OnConsoleMessage) .BrowserFrameRate(InArgs._BrowserFrameRate) ] + SOverlay::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(SCircularThrobber) .Radius(10.0f) .ToolTipText(LOCTEXT("LoadingThrobberToolTip", "Loading page...")) .Visibility(this, &SWebBrowser::GetLoadingThrobberVisibility) ] ] ]
173 Записывает в WebBrowserWindow значение (InWebBrowserWindow.IsValid() ? InWebBrowserWindow : BrowserView->GetBrowserWindow())
176 Ветка препроцессора — #if WITH_CEF3
177   Если (WebBrowserWindow.IsValid())
179     Объявляет — const TSharedPtr<FCEFWebBrowserWindow> CefWebBrowserWindow = StaticCastSharedPtr<FCEFWebBrowserWindow>(WebBrowserWindow);
180     Если (CefWebBrowserWindow.IsValid())
182       Вызывает CefWebBrowserWindow->SetCaptureCefFrames(InArgs._UseSmoothResizing)
188   Если (FSlateApplication::IsInitialized())
190     Если (ITextInputMethodSystem* InputMethodSystem = FSlateApplication::Get().GetTextInputMethodSystem())
192       Вызывает BindInputMethodSystem(InputMethodSystem)
```

<a id="sym-1602448"></a>

## SWebBrowser::LoadURL

Source/Runtime/WebBrowser/Private/SWebBrowser.cpp, строка 198 · function

```
void SWebBrowser::LoadURL(FString NewURL)
```

AST · строки 198–204

```
200 Если (BrowserView.IsValid())
202   Вызывает BrowserView->LoadURL(MoveTemp(NewURL))
```

<a id="sym-1602449"></a>

## SWebBrowser::LoadString

Source/Runtime/WebBrowser/Private/SWebBrowser.cpp, строка 206 · function

```
void SWebBrowser::LoadString(FString Contents,FString DummyURL)
```

AST · строки 206–212

```
208 Если (BrowserView.IsValid())
210   Вызывает BrowserView->LoadString(MoveTemp(Contents), MoveTemp(DummyURL))
```

<a id="sym-1602450"></a>

## SWebBrowser::Reload

Source/Runtime/WebBrowser/Private/SWebBrowser.cpp, строка 214 · function

```
void SWebBrowser::Reload()
```

AST · строки 214–220

```
216 Если (BrowserView.IsValid())
218   Вызывает BrowserView->Reload()
```

<a id="sym-1602451"></a>

## SWebBrowser::StopLoad

Source/Runtime/WebBrowser/Private/SWebBrowser.cpp, строка 222 · function

```
void SWebBrowser::StopLoad()
```

AST · строки 222–228

```
224 Если (BrowserView.IsValid())
226   Вызывает BrowserView->StopLoad()
```

<a id="sym-1602452"></a>

## SWebBrowser::GetTitleText

Source/Runtime/WebBrowser/Private/SWebBrowser.cpp, строка 230 · function

```
FText SWebBrowser::GetTitleText() const
```

AST · строки 230–237

```
232 Если (BrowserView.IsValid())
234   Возвращает BrowserView->GetTitleText()
236 Возвращает LOCTEXT("InvalidWindow", "Browser Window is not valid/supported")
```

<a id="sym-1602453"></a>

## SWebBrowser::GetUrl

Source/Runtime/WebBrowser/Private/SWebBrowser.cpp, строка 239 · function

```
FString SWebBrowser::GetUrl() const
```

AST · строки 239–247

```
241 Если (BrowserView.IsValid())
243   Возвращает BrowserView->GetUrl()
246 Возвращает FString()
```

<a id="sym-1602454"></a>

## SWebBrowser::GetAddressBarUrlText

Source/Runtime/WebBrowser/Private/SWebBrowser.cpp, строка 249 · function

```
FText SWebBrowser::GetAddressBarUrlText() const
```

AST · строки 249–256

```
251 Если (BrowserView.IsValid())
253   Возвращает BrowserView->GetAddressBarUrlText()
255 Возвращает FText::GetEmpty()
```

<a id="sym-1602455"></a>

## SWebBrowser::IsLoaded

Source/Runtime/WebBrowser/Private/SWebBrowser.cpp, строка 258 · function

```
bool SWebBrowser::IsLoaded() const
```

AST · строки 258–266

```
260 Если (BrowserView.IsValid())
262   Возвращает BrowserView->IsLoaded()
265 Возвращает false
```

<a id="sym-1602456"></a>

## SWebBrowser::IsLoading

Source/Runtime/WebBrowser/Private/SWebBrowser.cpp, строка 268 · function

```
bool SWebBrowser::IsLoading() const
```

AST · строки 268–276

```
270 Если (BrowserView.IsValid())
272   Возвращает BrowserView->IsLoading()
275 Возвращает false
```

<a id="sym-1602457"></a>

## SWebBrowser::CanGoBack

Source/Runtime/WebBrowser/Private/SWebBrowser.cpp, строка 278 · function

```
bool SWebBrowser::CanGoBack() const
```

AST · строки 278–285

```
280 Если (BrowserView.IsValid())
282   Возвращает BrowserView->CanGoBack()
284 Возвращает false
```

<a id="sym-1602458"></a>

## SWebBrowser::GoBack

Source/Runtime/WebBrowser/Private/SWebBrowser.cpp, строка 287 · function

```
void SWebBrowser::GoBack()
```

AST · строки 287–293

```
289 Если (BrowserView.IsValid())
291   Вызывает BrowserView->GoBack()
```

<a id="sym-1602459"></a>

## SWebBrowser::OnBackClicked

Source/Runtime/WebBrowser/Private/SWebBrowser.cpp, строка 295 · function

```
FReply SWebBrowser::OnBackClicked()
```

AST · строки 295–299

```
297 Вызывает GoBack()
298 Возвращает FReply::Handled()
```

<a id="sym-1602460"></a>

## SWebBrowser::CanGoForward

Source/Runtime/WebBrowser/Private/SWebBrowser.cpp, строка 301 · function

```
bool SWebBrowser::CanGoForward() const
```

AST · строки 301–308

```
303 Если (BrowserView.IsValid())
305   Возвращает BrowserView->CanGoForward()
307 Возвращает false
```

<a id="sym-1602461"></a>

## SWebBrowser::GoForward

Source/Runtime/WebBrowser/Private/SWebBrowser.cpp, строка 310 · function

```
void SWebBrowser::GoForward()
```

AST · строки 310–316

```
312 Если (BrowserView.IsValid())
314   Вызывает BrowserView->GoForward()
```

<a id="sym-1602462"></a>

## SWebBrowser::OnForwardClicked

Source/Runtime/WebBrowser/Private/SWebBrowser.cpp, строка 318 · function

```
FReply SWebBrowser::OnForwardClicked()
```

AST · строки 318–322

```
320 Вызывает GoForward()
321 Возвращает FReply::Handled()
```

<a id="sym-1602463"></a>

## SWebBrowser::GetReloadButtonText

Source/Runtime/WebBrowser/Private/SWebBrowser.cpp, строка 324 · function

```
FText SWebBrowser::GetReloadButtonText() const
```

AST · строки 324–337

```
326 Объявляет — static FText ReloadText = LOCTEXT("Reload", "Reload");
327 Объявляет — static FText StopText = LOCTEXT("StopText", "Stop");
329 Если (BrowserView.IsValid())
331   Если (BrowserView->IsLoading())
333     Возвращает StopText
336 Возвращает ReloadText
```

<a id="sym-1602464"></a>

## SWebBrowser::OnReloadClicked

Source/Runtime/WebBrowser/Private/SWebBrowser.cpp, строка 339 · function

```
FReply SWebBrowser::OnReloadClicked()
```

AST · строки 339–350

```
341 Если (IsLoading())
343   Вызывает StopLoad()
345 Иначе
347   Вызывает Reload()
349 Возвращает FReply::Handled()
```

<a id="sym-1602465"></a>

## SWebBrowser::OnUrlTextCommitted

Source/Runtime/WebBrowser/Private/SWebBrowser.cpp, строка 352 · function

```
void SWebBrowser::OnUrlTextCommitted(const FText & NewText,ETextCommit::Type CommitType)
```

AST · строки 352–358

```
354 Если (CommitType == ETextCommit::OnEnter)
356   Вызывает LoadURL(NewText.ToString())
```

<a id="sym-1602466"></a>

## SWebBrowser::GetViewportVisibility

Source/Runtime/WebBrowser/Private/SWebBrowser.cpp, строка 360 · function

```
EVisibility SWebBrowser::GetViewportVisibility() const
```

AST · строки 360–367

```
362 Если (!bForceThrobber && (!bShowInitialThrobber || BrowserView->IsInitialized()))
364   Возвращает EVisibility::Visible
366 Возвращает EVisibility::Hidden
```

<a id="sym-1602467"></a>

## SWebBrowser::GetLoadingThrobberVisibility

Source/Runtime/WebBrowser/Private/SWebBrowser.cpp, строка 369 · function

```
EVisibility SWebBrowser::GetLoadingThrobberVisibility() const
```

AST · строки 369–376

```
371 Если (bForceThrobber || (bShowInitialThrobber && !BrowserView->IsInitialized()))
373   Возвращает EVisibility::Visible
375 Возвращает EVisibility::Hidden
```

<a id="sym-1602468"></a>

## SWebBrowser::ExecuteJavascript

Source/Runtime/WebBrowser/Private/SWebBrowser.cpp, строка 379 · function

```
void SWebBrowser::ExecuteJavascript(const FString & ScriptText)
```

AST · строки 379–385

```
381 Если (BrowserView.IsValid())
383   Вызывает BrowserView->ExecuteJavascript(ScriptText)
```

<a id="sym-1602469"></a>

## SWebBrowser::GetSource

Source/Runtime/WebBrowser/Private/SWebBrowser.cpp, строка 387 · function

```
void SWebBrowser::GetSource(TFunction<void (const FString &)> Callback) const
```

AST · строки 387–393

```
389 Если (BrowserView.IsValid())
391   Вызывает BrowserView->GetSource(Callback)
```

<a id="sym-1602470"></a>

## SWebBrowser::BindUObject

Source/Runtime/WebBrowser/Private/SWebBrowser.cpp, строка 395 · function

```
void SWebBrowser::BindUObject(const FString & Name,UObject * Object,bool bIsPermanent)
```

AST · строки 395–401

```
397 Если (BrowserView.IsValid())
399   Вызывает BrowserView->BindUObject(Name, Object, bIsPermanent)
```

<a id="sym-1602471"></a>

## SWebBrowser::UnbindUObject

Source/Runtime/WebBrowser/Private/SWebBrowser.cpp, строка 403 · function

```
void SWebBrowser::UnbindUObject(const FString & Name,UObject * Object,bool bIsPermanent)
```

AST · строки 403–409

```
405 Если (BrowserView.IsValid())
407   Вызывает BrowserView->UnbindUObject(Name, Object, bIsPermanent)
```

<a id="sym-1602472"></a>

## SWebBrowser::BindAdapter

Source/Runtime/WebBrowser/Private/SWebBrowser.cpp, строка 411 · function

```
void SWebBrowser::BindAdapter(const TSharedRef<IWebBrowserAdapter> & Adapter)
```

AST · строки 411–417

```
413 Если (BrowserView.IsValid())
415   Вызывает BrowserView->BindAdapter(Adapter)
```

<a id="sym-1602473"></a>

## SWebBrowser::UnbindAdapter

Source/Runtime/WebBrowser/Private/SWebBrowser.cpp, строка 419 · function

```
void SWebBrowser::UnbindAdapter(const TSharedRef<IWebBrowserAdapter> & Adapter)
```

AST · строки 419–425

```
421 Если (BrowserView.IsValid())
423   Вызывает BrowserView->UnbindAdapter(Adapter)
```

<a id="sym-1602474"></a>

## SWebBrowser::BindInputMethodSystem

Source/Runtime/WebBrowser/Private/SWebBrowser.cpp, строка 427 · function

```
void SWebBrowser::BindInputMethodSystem(ITextInputMethodSystem * TextInputMethodSystem)
```

AST · строки 427–447

```
429 Вызывает UnbindInputMethodSystem()
431 Если (!TextInputMethodSystem || !FSlateApplication::IsInitialized())
433   Завершает вызов без значения
437 Если (BrowserView.IsValid())
439   Вызывает BrowserView->BindInputMethodSystem(TextInputMethodSystem)
442 Ветка препроцессора — #if WITH_CEF3
444   Записывает в InputMethodSystemSlatePreShutdownDelegateHandle значение FSlateApplication::Get().OnPreShutdown().AddSP( SharedThis(this), &SWebBrowser::UnbindInputMethodSystem)
```

<a id="sym-1602475"></a>

## SWebBrowser::UnbindInputMethodSystem

Source/Runtime/WebBrowser/Private/SWebBrowser.cpp, строка 449 · function

```
void SWebBrowser::UnbindInputMethodSystem()
```

AST · строки 449–469

```
451 Если (!FSlateApplication::IsInitialized())
453   Завершает вызов без значения
457 Если (BrowserView.IsValid())
459   Вызывает BrowserView->UnbindInputMethodSystem()
462 Ветка препроцессора — #if WITH_CEF3
463   Если (InputMethodSystemSlatePreShutdownDelegateHandle.IsValid())
465     Вызывает FSlateApplication::Get().OnPreShutdown().Remove(InputMethodSystemSlatePreShutdownDelegateHandle)
466     Вызывает InputMethodSystemSlatePreShutdownDelegateHandle.Reset()
```

<a id="sym-1602476"></a>

## SWebBrowser::SetParentWindow

Source/Runtime/WebBrowser/Private/SWebBrowser.cpp, строка 471 · function

```
void SWebBrowser::SetParentWindow(TSharedPtr<SWindow> Window)
```

AST · строки 471–477

```
473 Если (BrowserView.IsValid())
475   Вызывает BrowserView->SetParentWindow(Window)
```

<a id="sym-1602477"></a>

## SWebBrowser::ShowThrobber

Source/Runtime/WebBrowser/Private/SWebBrowser.cpp, строка 479 · function

```
void SWebBrowser::ShowThrobber()
```

Выполняет присваивание bForceThrobber из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 479–482

```
481 Записывает в bForceThrobber значение true
```

<a id="sym-1602478"></a>

## SWebBrowser::HideThrobber

Source/Runtime/WebBrowser/Private/SWebBrowser.cpp, строка 484 · function

```
void SWebBrowser::HideThrobber()
```

Выполняет присваивание bForceThrobber из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 484–487

```
486 Записывает в bForceThrobber значение false
```

<a id="sym-1602479"></a>

## SWebBrowser::OnFocusReceived

Source/Runtime/WebBrowser/Private/SWebBrowser.cpp, строка 489 · function

```
FReply SWebBrowser::OnFocusReceived(const FGeometry & MyGeometry,const FFocusEvent & InFocusEvent)
```

AST · строки 489–499

```
491 Если (BrowserView.IsValid() && InFocusEvent.GetCause() == EFocusCause::SetDirectly)
493   Объявляет — FReply Reply = FReply::Handled();
494   Вызывает Reply.SetUserFocus(BrowserView.ToSharedRef(), InFocusEvent.GetCause(), true)
495   Возвращает Reply
498 Возвращает SCompoundWidget::OnFocusReceived(MyGeometry, InFocusEvent)
```

<a id="sym-1602480"></a>

## SWebBrowserView::SWebBrowserView

Source/Runtime/WebBrowser/Private/SWebBrowserView.cpp, строка 31 · function

```
SWebBrowserView::SWebBrowserView()
```

AST · строки 31–33

```
32 Пустое тело функции.
```

<a id="sym-1602481"></a>

## SWebBrowserView::~SWebBrowserView

Source/Runtime/WebBrowser/Private/SWebBrowserView.cpp, строка 35 · function

```
SWebBrowserView::~SWebBrowserView()
```

AST · строки 35–81

```
37 Если (BrowserWindow.IsValid())
39   Вызывает BrowserWindow->OnDocumentStateChanged().RemoveAll(this)
40   Вызывает BrowserWindow->OnNeedsRedraw().RemoveAll(this)
41   Вызывает BrowserWindow->OnTitleChanged().RemoveAll(this)
42   Вызывает BrowserWindow->OnUrlChanged().RemoveAll(this)
43   Вызывает BrowserWindow->OnToolTip().RemoveAll(this)
44   Вызывает BrowserWindow->OnShowPopup().RemoveAll(this)
45   Вызывает BrowserWindow->OnDismissPopup().RemoveAll(this)
47   Вызывает BrowserWindow->OnShowDialog().Unbind()
48   Вызывает BrowserWindow->OnDismissAllDialogs().Unbind()
49   Вызывает BrowserWindow->OnCreateWindow().Unbind()
50   Вызывает BrowserWindow->OnCloseWindow().Unbind()
51   Вызывает BrowserWindow->OnSuppressContextMenu().Unbind()
52   Вызывает BrowserWindow->OnDragWindow().Unbind()
53   Вызывает BrowserWindow->OnConsoleMessage().Unbind()
55   Если (BrowserWindow->OnBeforeBrowse().IsBoundToObject(this))
57     Вызывает BrowserWindow->OnBeforeBrowse().Unbind()
60   Если (BrowserWindow->OnLoadUrl().IsBoundToObject(this))
62     Вызывает BrowserWindow->OnLoadUrl().Unbind()
65   Если (BrowserWindow->OnBeforePopup().IsBoundToObject(this))
67     Вызывает BrowserWindow->OnBeforePopup().Unbind()
71 Объявляет — TSharedPtr<SWindow> SlateParentWindow = SlateParentWindowPtr.Pin();
72 Если (SlateParentWindow.IsValid())
74   Вызывает SlateParentWindow->GetOnWindowDeactivatedEvent().RemoveAll(this)
77 Если (SlateParentWindow.IsValid())
79   Вызывает SlateParentWindow->GetOnWindowActivatedEvent().RemoveAll(this)
```

<a id="sym-1602482"></a>

## SWebBrowserView::Construct

Source/Runtime/WebBrowser/Private/SWebBrowserView.cpp, строка 83 · function

```
void SWebBrowserView::Construct(const FArguments & InArgs,const TSharedPtr<IWebBrowserWindow> & InWebBrowserWindow)
```

AST · строки 83–243

```
85 Записывает в OnLoadCompleted значение InArgs._OnLoadCompleted
86 Записывает в OnLoadError значение InArgs._OnLoadError
87 Записывает в OnLoadStarted значение InArgs._OnLoadStarted
88 Записывает в OnTitleChanged значение InArgs._OnTitleChanged
89 Записывает в OnUrlChanged значение InArgs._OnUrlChanged
90 Записывает в OnBeforeNavigation значение InArgs._OnBeforeNavigation
91 Записывает в OnLoadUrl значение InArgs._OnLoadUrl
92 Записывает в OnShowDialog значение InArgs._OnShowDialog
93 Записывает в OnDismissAllDialogs значение InArgs._OnDismissAllDialogs
94 Записывает в OnBeforePopup значение InArgs._OnBeforePopup
95 Записывает в OnCreateWindow значение InArgs._OnCreateWindow
96 Записывает в OnCloseWindow значение InArgs._OnCloseWindow
97 Записывает в OnFloatingCloseButtonPressed значение InArgs._OnFloatingCloseButtonPressed
98 Записывает в AddressBarUrl значение FText::FromString(InArgs._InitialURL)
99 Записывает в PopupMenuMethod значение InArgs._PopupMenuMethod
100 Записывает в OnUnhandledKeyDown значение InArgs._OnUnhandledKeyDown
101 Записывает в OnUnhandledKeyUp значение InArgs._OnUnhandledKeyUp
102 Записывает в OnUnhandledKeyChar значение InArgs._OnUnhandledKeyChar
103 Записывает в OnConsoleMessage значение InArgs._OnConsoleMessage
105 Записывает в BrowserWindow значение InWebBrowserWindow
106 Если (!BrowserWindow.IsValid())
109   Объявляет — static bool AllowCEF = !FParse::Param(FCommandLine::Get(), TEXT("nocef"));
110   Объявляет — bool bBrowserEnabled = true;
111   Вызывает GConfig->GetBool(TEXT("Browser"), TEXT("bEnabled"), bBrowserEnabled, GEngineIni)
112   Если (AllowCEF && bBrowserEnabled)
114     Объявляет — FCreateBrowserWindowSettings Settings;
115     Записывает в Settings.InitialURL значение InArgs._InitialURL
116     Записывает в Settings.bUseTransparency значение InArgs._SupportsTransparency
117     Записывает в Settings.bInterceptLoadRequests значение InArgs._InterceptLoadRequests
118     Записывает в Settings.bThumbMouseButtonNavigation значение InArgs._SupportsThumbMouseButtonNavigation
119     Записывает в Settings.ContentsToLoad значение InArgs._ContentsToLoad
120     Записывает в Settings.UserAgentApplication значение InArgs._UserAgentApplication
121     Записывает в Settings.bShowErrorMessage значение InArgs._ShowErrorMessage
122     Записывает в Settings.BackgroundColor значение InArgs._BackgroundColor
123     Записывает в Settings.BrowserFrameRate значение InArgs._BrowserFrameRate
124     Записывает в Settings.Context значение InArgs._ContextSettings
125     Записывает в Settings.AltRetryDomains значение InArgs._AltRetryDomains
126     Записывает в Settings.bEnablePaymentRequest значение InArgs._EnablePaymentRequest
129     Если (IWebBrowserModule::IsAvailable() && IWebBrowserModule::Get().IsWebModuleAvailable())
131       Записывает в BrowserWindow значение IWebBrowserModule::Get().GetSingleton()->CreateBrowserWindow(Settings)
136 Записывает в SlateParentWindowPtr значение InArgs._ParentWindow
138 Если (BrowserWindow.IsValid())
140   Ветка препроцессора — #ifndef DUMMY_WEB_BROWSER
142     Объявляет — const auto& BrowserWidgetRef = static_cast<FWebBrowserWindow*>(BrowserWindow.Get())->CreateWidget();
143     Операция — ChildSlot [ BrowserWidgetRef ]
147     Записывает в BrowserWidget значение BrowserWidgetRef
150   Если (OnCreateWindow.IsBound())
152     Вызывает BrowserWindow->OnCreateWindow().BindSP(this, &SWebBrowserView::HandleCreateWindow)
155   Если (OnCloseWindow.IsBound())
157     Вызывает BrowserWindow->OnCloseWindow().BindSP(this, &SWebBrowserView::HandleCloseWindow)
160   Если (OnFloatingCloseButtonPressed.IsBound())
162     Вызывает BrowserWindow->OnFloatingCloseButtonPressed().BindSP(this, &SWebBrowserView::HandleFloatingCloseButtonPressed)
165   Вызывает BrowserWindow->OnDocumentStateChanged().AddSP(this, &SWebBrowserView::HandleBrowserWindowDocumentStateChanged)
166   Вызывает BrowserWindow->OnNeedsRedraw().AddSP(this, &SWebBrowserView::HandleBrowserWindowNeedsRedraw)
167   Вызывает BrowserWindow->OnTitleChanged().AddSP(this, &SWebBrowserView::HandleTitleChanged)
168   Вызывает BrowserWindow->OnUrlChanged().AddSP(this, &SWebBrowserView::HandleUrlChanged)
169   Вызывает BrowserWindow->OnToolTip().AddSP(this, &SWebBrowserView::HandleToolTip)
170   Записывает в OnCreateToolTip значение InArgs._OnCreateToolTip
172   Если (!BrowserWindow->OnBeforeBrowse().IsBound())
174     Вызывает BrowserWindow->OnBeforeBrowse().BindSP(this, &SWebBrowserView::HandleBeforeNavigation)
176   Иначе
178     Вызывает check(!OnBeforeNavigation.IsBound())
181   Если (!BrowserWindow->OnLoadUrl().IsBound())
183     Вызывает BrowserWindow->OnLoadUrl().BindSP(this, &SWebBrowserView::HandleLoadUrl)
185   Иначе
187     Вызывает check(!OnLoadUrl.IsBound())
190   Если (!BrowserWindow->OnBeforePopup().IsBound())
192     Вызывает BrowserWindow->OnBeforePopup().BindSP(this, &SWebBrowserView::HandleBeforePopup)
194   Иначе
196     Вызывает check(!OnBeforePopup.IsBound())
199   Если (!BrowserWindow->OnUnhandledKeyDown().IsBound())
201     Вызывает BrowserWindow->OnUnhandledKeyDown().BindSP(this, &SWebBrowserView::UnhandledKeyDown)
204   Если (!BrowserWindow->OnUnhandledKeyUp().IsBound())
206     Вызывает BrowserWindow->OnUnhandledKeyUp().BindSP(this, &SWebBrowserView::UnhandledKeyUp)
209   Если (!BrowserWindow->OnUnhandledKeyChar().IsBound())
211     Вызывает BrowserWindow->OnUnhandledKeyChar().BindSP(this, &SWebBrowserView::UnhandledKeyChar)
214   Вызывает BrowserWindow->OnShowDialog().BindSP(this, &SWebBrowserView::HandleShowDialog)
215   Вызывает BrowserWindow->OnDismissAllDialogs().BindSP(this, &SWebBrowserView::HandleDismissAllDialogs)
216   Вызывает BrowserWindow->OnShowPopup().AddSP(this, &SWebBrowserView::HandleShowPopup)
217   Вызывает BrowserWindow->OnDismissPopup().AddSP(this, &SWebBrowserView::HandleDismissPopup)
219   Вызывает BrowserWindow->OnSuppressContextMenu().BindSP(this, &SWebBrowserView::HandleSuppressContextMenu)
222   Записывает в OnSuppressContextMenu значение InArgs._OnSuppressContextMenu
224   Вызывает BrowserWindow->OnDragWindow().BindSP(this, &SWebBrowserView::HandleDrag)
225   Записывает в OnDragWindow значение InArgs._OnDragWindow
227   Если (!BrowserWindow->OnConsoleMessage().IsBound())
229     Вызывает BrowserWindow->OnConsoleMessage().BindSP(this, &SWebBrowserView::HandleConsoleMessage)
232   Записывает в BrowserViewport значение MakeShareable(new FWebBrowserViewport(BrowserWindow))
233   Ветка препроцессора — #if WITH_CEF3 || PLATFORM_APPLE
234     Вызывает BrowserWidget->SetViewportInterface(BrowserViewport.ToSharedRef())
237   Вызывает SetupParentWindowHandlers()
239 Иначе
241   Вызывает OnLoadError.ExecuteIfBound()
```

<a id="sym-1602483"></a>

## SWebBrowserView::OnPaint

Source/Runtime/WebBrowser/Private/SWebBrowserView.cpp, строка 245 · function

```
int32 SWebBrowserView::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 245–270

```
247 Если (!SlateParentWindowPtr.IsValid())
249   Объявляет — SWebBrowserView* MutableThis = const_cast<SWebBrowserView*>(this);
250   Вызывает MutableThis->SetupParentWindowHandlers()
253 Объявляет — int32 Layer = SCompoundWidget::OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled);
256 Объявляет — SWindow* ParentWindow = OutDrawElements.GetPaintWindow();
258 Объявляет — TSharedRef<SWindow> SlateParentWindowRef = StaticCastSharedRef<SWindow>(ParentWindow->AsShared());
260 Если (!SlateParentWindowPtr.IsValid() || SlateParentWindowPtr != SlateParentWindowRef)
262   Записывает в SlateParentWindowPtr значение SlateParentWindowRef
263   Если (BrowserWindow.IsValid())
265     Вызывает BrowserWindow->SetParentWindow(SlateParentWindowRef)
269 Возвращает Layer
```

<a id="sym-1602484"></a>

## SWebBrowserView::HandleWindowDeactivated

Source/Runtime/WebBrowser/Private/SWebBrowserView.cpp, строка 272 · function

```
void SWebBrowserView::HandleWindowDeactivated()
```

AST · строки 272–278

```
274 Если (BrowserViewport.IsValid())
276   Вызывает BrowserViewport->OnFocusLost(FFocusEvent())
```

<a id="sym-1602485"></a>

## SWebBrowserView::OnFocusReceived

Source/Runtime/WebBrowser/Private/SWebBrowserView.cpp, строка 280 · function

```
FReply SWebBrowserView::OnFocusReceived(const FGeometry & MyGeometry,const FFocusEvent & InFocusEvent)
```

AST · строки 280–299

```
282 Объявляет — FReply Reply = FReply::Handled();
283 Если (InFocusEvent.GetCause() != EFocusCause::Cleared)
285   Если (BrowserWidget.IsValid())
287     Вызывает Reply.SetUserFocus(BrowserWidget.ToSharedRef(), InFocusEvent.GetCause())
289   Иначе
291     Вызывает Reply.SetUserFocus(this->AsShared())
293   Если (BrowserWindow.IsValid())
295     Вызывает BrowserWindow->OnFocus(true, false)
298 Возвращает Reply
```

<a id="sym-1602486"></a>

## SWebBrowserView::OnDragEnter

Source/Runtime/WebBrowser/Private/SWebBrowserView.cpp, строка 301 · function

```
void SWebBrowserView::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 301–307

```
303 Если (BrowserWindow.IsValid())
305   Вызывает BrowserWindow->OnDragEnter(MyGeometry, DragDropEvent)
```

<a id="sym-1602487"></a>

## SWebBrowserView::OnDragOver

Source/Runtime/WebBrowser/Private/SWebBrowserView.cpp, строка 309 · function

```
FReply SWebBrowserView::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 309–316

```
311 Если (BrowserWindow.IsValid())
313   Возвращает BrowserWindow->OnDragOver(MyGeometry, DragDropEvent)
315 Возвращает FReply::Unhandled()
```

<a id="sym-1602488"></a>

## SWebBrowserView::OnDragLeave

Source/Runtime/WebBrowser/Private/SWebBrowserView.cpp, строка 318 · function

```
void SWebBrowserView::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

AST · строки 318–324

```
320 Если (BrowserWindow.IsValid())
322   Вызывает BrowserWindow->OnDragLeave(DragDropEvent)
```

<a id="sym-1602489"></a>

## SWebBrowserView::OnDrop

Source/Runtime/WebBrowser/Private/SWebBrowserView.cpp, строка 326 · function

```
FReply SWebBrowserView::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 326–333

```
328 Если (BrowserWindow.IsValid())
330   Возвращает BrowserWindow->OnDrop(MyGeometry, DragDropEvent)
332 Возвращает FReply::Unhandled()
```

<a id="sym-1602490"></a>

## SWebBrowserView::HandleWindowActivated

Source/Runtime/WebBrowser/Private/SWebBrowserView.cpp, строка 335 · function

```
void SWebBrowserView::HandleWindowActivated()
```

AST · строки 335–344

```
337 Если (BrowserViewport.IsValid())
339   Если (HasAnyUserFocusOrFocusedDescendants())
341     Вызывает BrowserViewport->OnFocusReceived(FFocusEvent())
```

<a id="sym-1602491"></a>

## SWebBrowserView::LoadURL

Source/Runtime/WebBrowser/Private/SWebBrowserView.cpp, строка 346 · function

```
void SWebBrowserView::LoadURL(FString NewURL)
```

AST · строки 346–353

```
348 Записывает в AddressBarUrl значение FText::FromString(NewURL)
349 Если (BrowserWindow.IsValid())
351   Вызывает BrowserWindow->LoadURL(MoveTemp(NewURL))
```

<a id="sym-1602492"></a>

## SWebBrowserView::LoadString

Source/Runtime/WebBrowser/Private/SWebBrowserView.cpp, строка 355 · function

```
void SWebBrowserView::LoadString(FString Contents,FString DummyURL)
```

AST · строки 355–361

```
357 Если (BrowserWindow.IsValid())
359   Вызывает BrowserWindow->LoadString(MoveTemp(Contents), MoveTemp(DummyURL))
```

<a id="sym-1602493"></a>

## SWebBrowserView::Reload

Source/Runtime/WebBrowser/Private/SWebBrowserView.cpp, строка 363 · function

```
void SWebBrowserView::Reload()
```

AST · строки 363–369

```
365 Если (BrowserWindow.IsValid())
367   Вызывает BrowserWindow->Reload()
```

<a id="sym-1602494"></a>

## SWebBrowserView::StopLoad

Source/Runtime/WebBrowser/Private/SWebBrowserView.cpp, строка 371 · function

```
void SWebBrowserView::StopLoad()
```

AST · строки 371–377

```
373 Если (BrowserWindow.IsValid())
375   Вызывает BrowserWindow->StopLoad()
```

<a id="sym-1602495"></a>

## SWebBrowserView::GetTitleText

Source/Runtime/WebBrowser/Private/SWebBrowserView.cpp, строка 379 · function

```
FText SWebBrowserView::GetTitleText() const
```

AST · строки 379–386

```
381 Если (BrowserWindow.IsValid())
383   Возвращает FText::FromString(BrowserWindow->GetTitle())
385 Возвращает LOCTEXT("InvalidWindow", "Browser Window is not valid/supported")
```

<a id="sym-1602496"></a>

## SWebBrowserView::GetUrl

Source/Runtime/WebBrowser/Private/SWebBrowserView.cpp, строка 388 · function

```
FString SWebBrowserView::GetUrl() const
```

AST · строки 388–396

```
390 Если (BrowserWindow.IsValid())
392   Возвращает BrowserWindow->GetUrl()
395 Возвращает FString()
```

<a id="sym-1602497"></a>

## SWebBrowserView::GetAddressBarUrlText

Source/Runtime/WebBrowser/Private/SWebBrowserView.cpp, строка 398 · function

```
FText SWebBrowserView::GetAddressBarUrlText() const
```

AST · строки 398–405

```
400 Если (BrowserWindow.IsValid())
402   Возвращает AddressBarUrl
404 Возвращает FText::GetEmpty()
```

<a id="sym-1602498"></a>

## SWebBrowserView::IsLoaded

Source/Runtime/WebBrowser/Private/SWebBrowserView.cpp, строка 407 · function

```
bool SWebBrowserView::IsLoaded() const
```

AST · строки 407–415

```
409 Если (BrowserWindow.IsValid())
411   Возвращает (BrowserWindow->GetDocumentLoadingState() == EWebBrowserDocumentState::Completed)
414 Возвращает false
```

<a id="sym-1602499"></a>

## SWebBrowserView::IsLoading

Source/Runtime/WebBrowser/Private/SWebBrowserView.cpp, строка 417 · function

```
bool SWebBrowserView::IsLoading() const
```

AST · строки 417–425

```
419 Если (BrowserWindow.IsValid())
421   Возвращает (BrowserWindow->GetDocumentLoadingState() == EWebBrowserDocumentState::Loading)
424 Возвращает false
```

<a id="sym-1602500"></a>

## SWebBrowserView::CanGoBack

Source/Runtime/WebBrowser/Private/SWebBrowserView.cpp, строка 427 · function

```
bool SWebBrowserView::CanGoBack() const
```

AST · строки 427–434

```
429 Если (BrowserWindow.IsValid())
431   Возвращает BrowserWindow->CanGoBack()
433 Возвращает false
```

<a id="sym-1602501"></a>

## SWebBrowserView::GoBack

Source/Runtime/WebBrowser/Private/SWebBrowserView.cpp, строка 436 · function

```
void SWebBrowserView::GoBack()
```

AST · строки 436–442

```
438 Если (BrowserWindow.IsValid())
440   Вызывает BrowserWindow->GoBack()
```

<a id="sym-1602502"></a>

## SWebBrowserView::CanGoForward

Source/Runtime/WebBrowser/Private/SWebBrowserView.cpp, строка 444 · function

```
bool SWebBrowserView::CanGoForward() const
```

AST · строки 444–451

```
446 Если (BrowserWindow.IsValid())
448   Возвращает BrowserWindow->CanGoForward()
450 Возвращает false
```

<a id="sym-1602503"></a>

## SWebBrowserView::GoForward

Source/Runtime/WebBrowser/Private/SWebBrowserView.cpp, строка 453 · function

```
void SWebBrowserView::GoForward()
```

AST · строки 453–459

```
455 Если (BrowserWindow.IsValid())
457   Вызывает BrowserWindow->GoForward()
```

<a id="sym-1602504"></a>

## SWebBrowserView::IsInitialized

Source/Runtime/WebBrowser/Private/SWebBrowserView.cpp, строка 461 · function

```
bool SWebBrowserView::IsInitialized() const
```

AST · строки 461–464

```
463 Возвращает BrowserWindow.IsValid() && BrowserWindow->IsInitialized()
```

<a id="sym-1602505"></a>

## SWebBrowserView::SetupParentWindowHandlers

Source/Runtime/WebBrowser/Private/SWebBrowserView.cpp, строка 466 · function

```
void SWebBrowserView::SetupParentWindowHandlers()
```

AST · строки 466–488

```
468 Если (!SlateParentWindowPtr.IsValid())
470   Записывает в SlateParentWindowPtr значение FSlateApplication::Get().FindWidgetWindow(SharedThis(this))
472   Объявляет — TSharedPtr<SWindow> SlateParentWindow = SlateParentWindowPtr.Pin();
473   Если (SlateParentWindow.IsValid() && BrowserWindow.IsValid())
475     Если (!SlateParentWindow->GetOnWindowDeactivatedEvent().IsBoundToObject(this))
477       Вызывает SlateParentWindow->GetOnWindowDeactivatedEvent().AddSP(this, &SWebBrowserView::HandleWindowDeactivated)
480     Если (!SlateParentWindow->GetOnWindowActivatedEvent().IsBoundToObject(this))
482       Вызывает SlateParentWindow->GetOnWindowActivatedEvent().AddSP(this, &SWebBrowserView::HandleWindowActivated)
485     Вызывает BrowserWindow->SetParentWindow(SlateParentWindow)
```

<a id="sym-1602506"></a>

## SWebBrowserView::HandleBrowserWindowDocumentStateChanged

Source/Runtime/WebBrowser/Private/SWebBrowserView.cpp, строка 490 · function

```
void SWebBrowserView::HandleBrowserWindowDocumentStateChanged(EWebBrowserDocumentState NewState)
```

AST · строки 490–516

```
492 Выбор ветви — switch (NewState)
494   Ветка EWebBrowserDocumentState::Completed
496     Если (BrowserWindow.IsValid())
498       Перебор — for (auto Adapter : Adapters)
500         Вызывает Adapter->ConnectTo(BrowserWindow.ToSharedRef())
504     Вызывает OnLoadCompleted.ExecuteIfBound()
506     Выходит из ближайшего цикла или switch — break;
508   Ветка EWebBrowserDocumentState::Error
509     Вызывает OnLoadError.ExecuteIfBound()
510     Выходит из ближайшего цикла или switch — break;
512   Ветка EWebBrowserDocumentState::Loading
513     Вызывает OnLoadStarted.ExecuteIfBound()
514     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1602507"></a>

## SWebBrowserView::HandleBrowserWindowNeedsRedraw

Source/Runtime/WebBrowser/Private/SWebBrowserView.cpp, строка 518 · function

```
void SWebBrowserView::HandleBrowserWindowNeedsRedraw()
```

AST · строки 518–525

```
520 Если (FSlateApplication::IsInitialized() && FSlateApplication::Get().IsSlateAsleep())
523   Вызывает RegisterActiveTimer(0.f, FWidgetActiveTimerDelegate::CreateLambda([this](double InCurrentTime, float InDeltaTime) { return EActiveTimerReturnType::Stop; }))
```

<a id="sym-1602508"></a>

## SWebBrowserView::HandleBrowserWindowNeedsRedraw::__anon58624b140102

Source/Runtime/WebBrowser/Private/SWebBrowserView.cpp, строка 523 · function

```
SWebBrowserView::HandleBrowserWindowNeedsRedraw::__anon58624b140102(double InCurrentTime, float InDeltaTime)
```

Лямбда AST · строки 523–523

```
523 Захват лямбды — [this]
523 Возвращает EActiveTimerReturnType::Stop
```

<a id="sym-1602509"></a>

## SWebBrowserView::HandleTitleChanged

Source/Runtime/WebBrowser/Private/SWebBrowserView.cpp, строка 527 · function

```
void SWebBrowserView::HandleTitleChanged(FString NewTitle)
```

AST · строки 527–531

```
529 Объявляет — const FText NewTitleText = FText::FromString(NewTitle);
530 Вызывает OnTitleChanged.ExecuteIfBound(NewTitleText)
```

<a id="sym-1602510"></a>

## SWebBrowserView::HandleUrlChanged

Source/Runtime/WebBrowser/Private/SWebBrowserView.cpp, строка 533 · function

```
void SWebBrowserView::HandleUrlChanged(FString NewUrl)
```

AST · строки 533–541

```
535 Записывает в AddressBarUrl значение FText::FromString(NewUrl)
537 Вызывает AsyncTask(ENamedThreads::Type::GameThread, [this] { OnUrlChanged.ExecuteIfBound(AddressBarUrl); })
```

<a id="sym-1602511"></a>

## SWebBrowserView::HandleUrlChanged::__anon58624b140202

Source/Runtime/WebBrowser/Private/SWebBrowserView.cpp, строка 538 · function

```
SWebBrowserView::HandleUrlChanged::__anon58624b140202
```

Лямбда AST · строки 538–540

```
537 Захват лямбды — [this]
539 Вызывает OnUrlChanged.ExecuteIfBound(AddressBarUrl)
```

<a id="sym-1602512"></a>

## SWebBrowserView::CloseBrowser

Source/Runtime/WebBrowser/Private/SWebBrowserView.cpp, строка 543 · function

```
void SWebBrowserView::CloseBrowser()
```

Передаёт управление BrowserWindow->CloseBrowser с аргументами true /*force*/, true /*block until closed*/. Сам вызов записан как отдельная инструкция.

AST · строки 543–546

```
545 Вызывает BrowserWindow->CloseBrowser(true /*force*/, true /*block until closed*/)
```

<a id="sym-1602513"></a>

## SWebBrowserView::ShowFloatingCloseButton

Source/Runtime/WebBrowser/Private/SWebBrowserView.cpp, строка 548 · function

```
void SWebBrowserView::ShowFloatingCloseButton(bool bShow,bool bDraggable)
```

Передаёт управление BrowserWindow->ShowFloatingCloseButton с аргументами bShow, bDraggable. Сам вызов записан как отдельная инструкция.

AST · строки 548–551

```
550 Вызывает BrowserWindow->ShowFloatingCloseButton(bShow, bDraggable)
```

<a id="sym-1602514"></a>

## SWebBrowserView::GetBrowserWindow

Source/Runtime/WebBrowser/Private/SWebBrowserView.cpp, строка 553 · function

```
TSharedPtr<IWebBrowserWindow> SWebBrowserView::GetBrowserWindow() const
```

AST · строки 553–556

```
555 Возвращает BrowserWindow
```

<a id="sym-1602515"></a>

## SWebBrowserView::HandleToolTip

Source/Runtime/WebBrowser/Private/SWebBrowserView.cpp, строка 558 · function

```
void SWebBrowserView::HandleToolTip(FString ToolTipText)
```

AST · строки 558–575

```
560 Если (ToolTipText.IsEmpty())
562   Вызывает FSlateApplication::Get().CloseToolTip()
563   Вызывает SetToolTip(nullptr)
565 Иначе
565   Если (OnCreateToolTip.IsBound())
567     Вызывает SetToolTip(OnCreateToolTip.Execute(FText::FromString(ToolTipText)))
568     Вызывает FSlateApplication::Get().UpdateToolTip(true)
570   Иначе
572     Вызывает SetToolTipText(FText::FromString(ToolTipText))
573     Вызывает FSlateApplication::Get().UpdateToolTip(true)
```

<a id="sym-1602516"></a>

## SWebBrowserView::HandleBeforeNavigation

Source/Runtime/WebBrowser/Private/SWebBrowserView.cpp, строка 577 · function

```
bool SWebBrowserView::HandleBeforeNavigation(const FString & Url,const FWebNavigationRequest & Request)
```

AST · строки 577–584

```
579 Если (OnBeforeNavigation.IsBound())
581   Возвращает OnBeforeNavigation.Execute(Url, Request)
583 Возвращает false
```

<a id="sym-1602517"></a>

## SWebBrowserView::HandleLoadUrl

Source/Runtime/WebBrowser/Private/SWebBrowserView.cpp, строка 586 · function

```
bool SWebBrowserView::HandleLoadUrl(const FString & Method,const FString & Url,FString & OutResponse)
```

AST · строки 586–593

```
588 Если (OnLoadUrl.IsBound())
590   Возвращает OnLoadUrl.Execute(Method, Url, OutResponse)
592 Возвращает false
```

<a id="sym-1602518"></a>

## SWebBrowserView::HandleShowDialog

Source/Runtime/WebBrowser/Private/SWebBrowserView.cpp, строка 595 · function

```
EWebBrowserDialogEventResponse SWebBrowserView::HandleShowDialog(const TWeakPtr<IWebBrowserDialog> & DialogParams)
```

AST · строки 595–602

```
597 Если (OnShowDialog.IsBound())
599   Возвращает OnShowDialog.Execute(DialogParams)
601 Возвращает EWebBrowserDialogEventResponse::Unhandled
```

<a id="sym-1602519"></a>

## SWebBrowserView::HandleDismissAllDialogs

Source/Runtime/WebBrowser/Private/SWebBrowserView.cpp, строка 604 · function

```
void SWebBrowserView::HandleDismissAllDialogs()
```

Передаёт управление OnDismissAllDialogs.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 604–607

```
606 Вызывает OnDismissAllDialogs.ExecuteIfBound()
```

<a id="sym-1602520"></a>

## SWebBrowserView::HandleBeforePopup

Source/Runtime/WebBrowser/Private/SWebBrowserView.cpp, строка 610 · function

```
bool SWebBrowserView::HandleBeforePopup(FString URL,FString Target)
```

AST · строки 610–618

```
612 Если (OnBeforePopup.IsBound())
614   Возвращает OnBeforePopup.Execute(URL, Target)
617 Возвращает false
```

<a id="sym-1602521"></a>

## SWebBrowserView::ExecuteJavascript

Source/Runtime/WebBrowser/Private/SWebBrowserView.cpp, строка 620 · function

```
void SWebBrowserView::ExecuteJavascript(const FString & ScriptText)
```

AST · строки 620–626

```
622 Если (BrowserWindow.IsValid())
624   Вызывает BrowserWindow->ExecuteJavascript(ScriptText)
```

<a id="sym-1602522"></a>

## SWebBrowserView::GetSource

Source/Runtime/WebBrowser/Private/SWebBrowserView.cpp, строка 628 · function

```
void SWebBrowserView::GetSource(TFunction<void (const FString &)> Callback) const
```

AST · строки 628–634

```
630 Если (BrowserWindow.IsValid())
632   Вызывает BrowserWindow->GetSource(Callback)
```

<a id="sym-1602523"></a>

## SWebBrowserView::HandleCreateWindow

Source/Runtime/WebBrowser/Private/SWebBrowserView.cpp, строка 637 · function

```
bool SWebBrowserView::HandleCreateWindow(const TWeakPtr<IWebBrowserWindow> & NewBrowserWindow,const TWeakPtr<IWebBrowserPopupFeatures> & PopupFeatures)
```

AST · строки 637–644

```
639 Если (OnCreateWindow.IsBound())
641   Возвращает OnCreateWindow.Execute(NewBrowserWindow, PopupFeatures)
643 Возвращает false
```

<a id="sym-1602524"></a>

## SWebBrowserView::HandleCloseWindow

Source/Runtime/WebBrowser/Private/SWebBrowserView.cpp, строка 646 · function

```
bool SWebBrowserView::HandleCloseWindow(const TWeakPtr<IWebBrowserWindow> & NewBrowserWindow)
```

AST · строки 646–653

```
648 Если (OnCloseWindow.IsBound())
650   Возвращает OnCloseWindow.Execute(NewBrowserWindow)
652 Возвращает false
```

<a id="sym-1602525"></a>

## SWebBrowserView::HandleFloatingCloseButtonPressed

Source/Runtime/WebBrowser/Private/SWebBrowserView.cpp, строка 655 · function

```
void SWebBrowserView::HandleFloatingCloseButtonPressed()
```

AST · строки 655–661

```
657 Если (OnFloatingCloseButtonPressed.IsBound())
659   Вызывает OnFloatingCloseButtonPressed.Execute()
```

<a id="sym-1602526"></a>

## SWebBrowserView::BindUObject

Source/Runtime/WebBrowser/Private/SWebBrowserView.cpp, строка 663 · function

```
void SWebBrowserView::BindUObject(const FString & Name,UObject * Object,bool bIsPermanent)
```

AST · строки 663–669

```
665 Если (BrowserWindow.IsValid())
667   Вызывает BrowserWindow->BindUObject(Name, Object, bIsPermanent)
```

<a id="sym-1602527"></a>

## SWebBrowserView::UnbindUObject

Source/Runtime/WebBrowser/Private/SWebBrowserView.cpp, строка 671 · function

```
void SWebBrowserView::UnbindUObject(const FString & Name,UObject * Object,bool bIsPermanent)
```

AST · строки 671–677

```
673 Если (BrowserWindow.IsValid())
675   Вызывает BrowserWindow->UnbindUObject(Name, Object, bIsPermanent)
```

<a id="sym-1602528"></a>

## SWebBrowserView::BindAdapter

Source/Runtime/WebBrowser/Private/SWebBrowserView.cpp, строка 679 · function

```
void SWebBrowserView::BindAdapter(const TSharedRef<IWebBrowserAdapter> & Adapter)
```

AST · строки 679–686

```
681 Вызывает Adapters.Add(Adapter)
682 Если (BrowserWindow.IsValid())
684   Вызывает Adapter->ConnectTo(BrowserWindow.ToSharedRef())
```

<a id="sym-1602529"></a>

## SWebBrowserView::UnbindAdapter

Source/Runtime/WebBrowser/Private/SWebBrowserView.cpp, строка 688 · function

```
void SWebBrowserView::UnbindAdapter(const TSharedRef<IWebBrowserAdapter> & Adapter)
```

AST · строки 688–695

```
690 Вызывает Adapters.Remove(Adapter)
691 Если (BrowserWindow.IsValid())
693   Вызывает Adapter->DisconnectFrom(BrowserWindow.ToSharedRef())
```

<a id="sym-1602530"></a>

## SWebBrowserView::BindInputMethodSystem

Source/Runtime/WebBrowser/Private/SWebBrowserView.cpp, строка 697 · function

```
void SWebBrowserView::BindInputMethodSystem(ITextInputMethodSystem * TextInputMethodSystem)
```

AST · строки 697–703

```
699 Если (BrowserWindow.IsValid())
701   Вызывает BrowserWindow->BindInputMethodSystem(TextInputMethodSystem)
```

<a id="sym-1602531"></a>

## SWebBrowserView::UnbindInputMethodSystem

Source/Runtime/WebBrowser/Private/SWebBrowserView.cpp, строка 705 · function

```
void SWebBrowserView::UnbindInputMethodSystem()
```

AST · строки 705–711

```
707 Если (BrowserWindow.IsValid())
709   Вызывает BrowserWindow->UnbindInputMethodSystem()
```

<a id="sym-1602532"></a>

## SWebBrowserView::HandleShowPopup

Source/Runtime/WebBrowser/Private/SWebBrowserView.cpp, строка 713 · function

```
void SWebBrowserView::HandleShowPopup(const FIntRect & PopupSize)
```

AST с фрагментами · строки 713–746

```
715 Вызывает check(!PopupMenuPtr.IsValid())
717 Объявляет — TSharedPtr<SViewport> MenuContent;
718 Вызывает SAssignNew(MenuContent, SViewport) .ViewportSize(PopupSize.Size()) .EnableGammaCorrection(false) .EnableBlending(false) .IgnoreTextureAlpha(true) .Visibility(EVisibility::Visible)
724 Записывает в MenuViewport значение MakeShareable(new FWebBrowserViewport(BrowserWindow, true))
725 Вызывает MenuContent->SetViewportInterface(MenuViewport.ToSharedRef())
727 Объявляет — FWidgetPath WidgetPath;
728 Вызывает FSlateApplication::Get().GeneratePathToWidgetUnchecked(SharedThis(this), WidgetPath)
730 Если (WidgetPath.IsValid())
732   Объявляет — TSharedRef< SWidget > MenuContentRef = MenuContent.ToSharedRef();
733   Объявляет — const FGeometry& BrowserGeometry = WidgetPath.Widgets.Last().Geometry;
734   Объявляет — const FVector2D NewPosition = BrowserGeometry.LocalToAbsolute(PopupSize.Min);
737   Объявляет — TSharedPtr<IMenu> NewMenu = FSlateApplication::Get().PushMenu(SharedThis(this), WidgetPath, MenuContentRef, NewPosition, FPopupTransitionEffect( FPopupTransitionEffect::ComboButton ), false);
739   Если (NewMenu.IsValid())
741     Вызывает NewMenu->GetOnMenuDismissed().AddSP(this, &SWebBrowserView::HandleMenuDismissed)
742     Записывает в PopupMenuPtr значение NewMenu
```

<a id="sym-1602533"></a>

## SWebBrowserView::HandleMenuDismissed

Source/Runtime/WebBrowser/Private/SWebBrowserView.cpp, строка 748 · function

```
void SWebBrowserView::HandleMenuDismissed(TSharedRef<IMenu>)
```

Передаёт управление PopupMenuPtr.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 748–751

```
750 Вызывает PopupMenuPtr.Reset()
```

<a id="sym-1602534"></a>

## SWebBrowserView::HandleDismissPopup

Source/Runtime/WebBrowser/Private/SWebBrowserView.cpp, строка 753 · function

```
void SWebBrowserView::HandleDismissPopup()
```

AST · строки 753–760

```
755 Если (PopupMenuPtr.IsValid())
757   Вызывает PopupMenuPtr.Pin()->Dismiss()
758   Вызывает FSlateApplication::Get().SetKeyboardFocus(SharedThis(this), EFocusCause::SetDirectly)
```

<a id="sym-1602535"></a>

## SWebBrowserView::HandleSuppressContextMenu

Source/Runtime/WebBrowser/Private/SWebBrowserView.cpp, строка 762 · function

```
bool SWebBrowserView::HandleSuppressContextMenu()
```

AST · строки 762–770

```
764 Если (OnSuppressContextMenu.IsBound())
766   Возвращает OnSuppressContextMenu.Execute()
769 Возвращает false
```

<a id="sym-1602536"></a>

## SWebBrowserView::HandleDrag

Source/Runtime/WebBrowser/Private/SWebBrowserView.cpp, строка 772 · function

```
bool SWebBrowserView::HandleDrag(const FPointerEvent & MouseEvent)
```

AST · строки 772–779

```
774 Если (OnDragWindow.IsBound())
776   Возвращает OnDragWindow.Execute(MouseEvent)
778 Возвращает false
```

<a id="sym-1602537"></a>

## SWebBrowserView::UnhandledKeyDown

Source/Runtime/WebBrowser/Private/SWebBrowserView.cpp, строка 781 · function

```
bool SWebBrowserView::UnhandledKeyDown(const FKeyEvent & KeyEvent)
```

AST · строки 781–788

```
783 Если (OnUnhandledKeyDown.IsBound())
785   Возвращает OnUnhandledKeyDown.Execute(KeyEvent)
787 Возвращает false
```

<a id="sym-1602538"></a>

## SWebBrowserView::UnhandledKeyUp

Source/Runtime/WebBrowser/Private/SWebBrowserView.cpp, строка 790 · function

```
bool SWebBrowserView::UnhandledKeyUp(const FKeyEvent & KeyEvent)
```

AST · строки 790–797

```
792 Если (OnUnhandledKeyUp.IsBound())
794   Возвращает OnUnhandledKeyUp.Execute(KeyEvent)
796 Возвращает false
```

<a id="sym-1602539"></a>

## SWebBrowserView::UnhandledKeyChar

Source/Runtime/WebBrowser/Private/SWebBrowserView.cpp, строка 799 · function

```
bool SWebBrowserView::UnhandledKeyChar(const FCharacterEvent & CharacterEvent)
```

AST · строки 799–806

```
801 Если (OnUnhandledKeyChar.IsBound())
803   Возвращает OnUnhandledKeyChar.Execute(CharacterEvent)
805 Возвращает false
```

<a id="sym-1602540"></a>

## SWebBrowserView::SetParentWindow

Source/Runtime/WebBrowser/Private/SWebBrowserView.cpp, строка 808 · function

```
void SWebBrowserView::SetParentWindow(TSharedPtr<SWindow> Window)
```

AST · строки 808–815

```
810 Вызывает SetupParentWindowHandlers()
811 Если (BrowserWindow.IsValid())
813   Вызывает BrowserWindow->SetParentWindow(Window)
```

<a id="sym-1602541"></a>

## SWebBrowserView::SetBrowserKeyboardFocus

Source/Runtime/WebBrowser/Private/SWebBrowserView.cpp, строка 817 · function

```
void SWebBrowserView::SetBrowserKeyboardFocus()
```

AST · строки 817–820

```
819 Вызывает BrowserWindow->OnFocus(HasAnyUserFocusOrFocusedDescendants(), false)
```

<a id="sym-1602542"></a>

## SWebBrowserView::HandleConsoleMessage

Source/Runtime/WebBrowser/Private/SWebBrowserView.cpp, строка 822 · function

```
void SWebBrowserView::HandleConsoleMessage(const FString & Message,const FString & Source,int32 Line,EWebBrowserConsoleLogSeverity Serverity)
```

Передаёт управление OnConsoleMessage.ExecuteIfBound с аргументами Message, Source, Line, Serverity. Сам вызов записан как отдельная инструкция.

AST · строки 822–825

```
824 Вызывает OnConsoleMessage.ExecuteIfBound(Message, Source, Line, Serverity)
```

<a id="sym-1602543"></a>

## FDefaultWebBrowserAdapter::GetName

Source/Runtime/WebBrowser/Private/WebBrowserAdapter.cpp, строка 15 · function

```
FString FDefaultWebBrowserAdapter::GetName() const
```

AST · строки 15–18

```
17 Возвращает Name
```

<a id="sym-1602544"></a>

## FDefaultWebBrowserAdapter::IsPermanent

Source/Runtime/WebBrowser/Private/WebBrowserAdapter.cpp, строка 20 · function

```
bool FDefaultWebBrowserAdapter::IsPermanent() const
```

AST · строки 20–23

```
22 Возвращает bIsPermanent
```

<a id="sym-1602545"></a>

## FDefaultWebBrowserAdapter::ConnectTo

Source/Runtime/WebBrowser/Private/WebBrowserAdapter.cpp, строка 25 · function

```
void FDefaultWebBrowserAdapter::ConnectTo(const TSharedRef<IWebBrowserWindow> & BrowserWindow)
```

AST · строки 25–36

```
27 Если (JSBridge != nullptr)
29   Вызывает BrowserWindow->BindUObject(Name, JSBridge, bIsPermanent)
32 Если (!ConnectScriptText.IsEmpty())
34   Вызывает BrowserWindow->ExecuteJavascript(ConnectScriptText)
```

<a id="sym-1602546"></a>

## FDefaultWebBrowserAdapter::DisconnectFrom

Source/Runtime/WebBrowser/Private/WebBrowserAdapter.cpp, строка 38 · function

```
void FDefaultWebBrowserAdapter::DisconnectFrom(const TSharedRef<IWebBrowserWindow> & BrowserWindow)
```

AST · строки 38–49

```
40 Если (!DisconnectScriptText.IsEmpty())
42   Вызывает BrowserWindow->ExecuteJavascript(DisconnectScriptText)
45 Если (JSBridge != nullptr)
47   Вызывает BrowserWindow->UnbindUObject(Name, JSBridge, bIsPermanent)
```

<a id="sym-1602547"></a>

## FDefaultWebBrowserAdapter::AddReferencedObjects

Source/Runtime/WebBrowser/Private/WebBrowserAdapter.cpp, строка 52 · function

```
void FDefaultWebBrowserAdapter::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 52–58

```
54 Если (JSBridge != nullptr)
56   Вызывает Collector.AddReferencedObject(JSBridge)
```

<a id="sym-1602548"></a>

## FDefaultWebBrowserAdapter::GetReferencerName

Source/Runtime/WebBrowser/Private/WebBrowserAdapter.cpp, строка 59 · function

```
FString FDefaultWebBrowserAdapter::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FDefaultWebBrowserAdapter". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–62

```
61 Возвращает TEXT("FDefaultWebBrowserAdapter")
```

<a id="sym-1602549"></a>

## FDefaultWebBrowserAdapter::FDefaultWebBrowserAdapter

Source/Runtime/WebBrowser/Private/WebBrowserAdapter.cpp, строка 66 · function

```
FDefaultWebBrowserAdapter::FDefaultWebBrowserAdapter(const FString InName,const FString InConnectScriptText,const FString InDisconnectScriptText,UObject * InJSBridge,const bool InIsPermanent)
```

AST · строки 66–77

```
72 Инициализирует — : Name(InName) , ConnectScriptText(InConnectScriptText) , DisconnectScriptText(InDisconnectScriptText) , JSBridge(InJSBridge) , bIsPermanent(InIsPermanent)
77 Пустое тело функции.
```

<a id="sym-1602550"></a>

## FWebBrowserAdapterFactory::Create

Source/Runtime/WebBrowser/Private/WebBrowserAdapter.cpp, строка 92 · function

```
TSharedRef<IWebBrowserAdapter> FWebBrowserAdapterFactory::Create(const FString & Name,UObject * JSBridge,bool IsPermanent)
```

AST · строки 92–95

```
94 Возвращает MakeShareable(new FDefaultWebBrowserAdapter(Name, FString(), FString(), JSBridge, IsPermanent))
```

<a id="sym-1602551"></a>

## FWebBrowserAdapterFactory::Create

Source/Runtime/WebBrowser/Private/WebBrowserAdapter.cpp, строка 97 · function

```
TSharedRef<IWebBrowserAdapter> FWebBrowserAdapterFactory::Create(const FString & Name,UObject * JSBridge,bool IsPermanent,const FString & ConnectScriptText,const FString & DisconnectScriptText)
```

AST · строки 97–100

```
99 Возвращает MakeShareable(new FDefaultWebBrowserAdapter(Name, ConnectScriptText, DisconnectScriptText, JSBridge, IsPermanent))
```

<a id="sym-1602552"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/WebBrowser/Private/WebBrowserLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogWebBrowser,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1602553"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/WebBrowser/Private/WebBrowserModule.cpp, строка 21 · prototype

```
DEFINE_LOG_CATEGORY(LogWebBrowser)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1602554"></a>

## IWebBrowserModule::MakeUserAgentApplication

Source/Runtime/WebBrowser/Private/WebBrowserModule.cpp, строка 25 · function

```
FString IWebBrowserModule::MakeUserAgentApplication(const FString & ApplicationName,const FString & ApplicationVersion)
```

AST · строки 25–28

```
27 Возвращает FString::Printf(TEXT("%s/%s UnrealEngine/%s"), *ApplicationName, ApplicationVersion.IsEmpty() ? TEXT("1.0") : *ApplicationVersion, *FEngineVersion::Current().ToString())
```

<a id="sym-1602555"></a>

## FWebBrowserInitSettings::FWebBrowserInitSettings

Source/Runtime/WebBrowser/Private/WebBrowserModule.cpp, строка 30 · function

```
FWebBrowserInitSettings::FWebBrowserInitSettings()
```

AST · строки 30–33

```
31 Инициализирует — : ProductVersion(IWebBrowserModule::MakeUserAgentApplication(FApp::GetProjectName(), FApp::GetBuildVersion()))
32 Пустое тело функции.
```

<a id="sym-1602556"></a>

## FWebBrowserModule::StartupModule

Source/Runtime/WebBrowser/Private/WebBrowserModule.cpp, строка 39 · prototype

```
void FWebBrowserModule::StartupModule()
```

[Разбор связанной реализации](symbols-1603.md#sym-1602562)

Комментарий исходника

```
IModuleInterface Interface
```

<a id="sym-1602557"></a>

## FWebBrowserModule::ShutdownModule

Source/Runtime/WebBrowser/Private/WebBrowserModule.cpp, строка 40 · prototype

```
void FWebBrowserModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-1603.md#sym-1602563)

<a id="sym-1602558"></a>

## FWebBrowserModule::IsWebModuleAvailable

Source/Runtime/WebBrowser/Private/WebBrowserModule.cpp, строка 43 · prototype

```
bool FWebBrowserModule::IsWebModuleAvailable() const
```

[Разбор связанной реализации](symbols-1603.md#sym-1602566)

<a id="sym-1602559"></a>

## FWebBrowserModule::GetSingleton

Source/Runtime/WebBrowser/Private/WebBrowserModule.cpp, строка 44 · prototype

```
IWebBrowserSingleton * FWebBrowserModule::GetSingleton()
```

[Разбор связанной реализации](symbols-1603.md#sym-1602565)

<a id="sym-1602560"></a>

## FWebBrowserModule::CustomInitialize

Source/Runtime/WebBrowser/Private/WebBrowserModule.cpp, строка 45 · prototype

```
bool FWebBrowserModule::CustomInitialize(const FWebBrowserInitSettings & WebBrowserInitSettings)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602564)

<a id="sym-1602561"></a>

## IMPLEMENT_MODULE

Source/Runtime/WebBrowser/Private/WebBrowserModule.cpp, строка 58 · prototype

```
IMPLEMENT_MODULE(FWebBrowserModule,WebBrowser)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1602562"></a>

## FWebBrowserModule::StartupModule

Source/Runtime/WebBrowser/Private/WebBrowserModule.cpp, строка 60 · function

```
void FWebBrowserModule::StartupModule()
```

AST · строки 60–96

```
62 Ветка препроцессора — #if WITH_CEF3
63   Если (!IsRunningCommandlet())
65     Вызывает CEF3Utils::BackupCEF3Logfile(FPaths::ProjectLogDir())
67   Записывает в bLoadedCEFModule значение CEF3Utils::LoadCEF3Modules(true)
68   Если (!bLoadedCEFModule)
70     Завершает вызов без значения
72   Ветка препроцессора — #if PLATFORM_MAC
75     Записывает в CEFLibraryLoader значение new CefScopedLibraryLoader()
76     Если (!CEFLibraryLoader->LoadInMain(TCHAR_TO_ANSI(*CEF3Utils::GetCEF3ModulePath())))
78       Вызывает UE_LOGF(LogWebBrowser, Error, "Chromium loader initialization failed")
79       Завершает вызов без значения
82   Объявляет — const int CefVersionMajor = cef_version_info(0);
83   Объявляет — const int CefVersionMinor = cef_version_info(1);
84   Объявляет — const int CefVersionPatch = cef_version_info(2);
85   Объявляет — const int CefCommitNumber = cef_version_info(3);
86   Вызывает UE_LOGF(LogWebBrowser, Log, "Loaded CEF3 version %i.%i.%i.%i from %ls", CefVersionMajor, CefVersionMinor, CefVersionPatch, CefCommitNumber, *CEF3Utils::GetCEF3ModulePath())
87   Если (CefVersionMajor != CEF_VERSION_MAJOR || CefVersionMinor != CEF_VERSION_MINOR || CefVersionPatch != CEF_VERSION_PATCH || CefCommitNumber != CEF_COMMIT_NUMBER)
89     Вызывает UE_LOGF(LogWebBrowser, Warning, "CEF3 loaded version mismatch! Module was built against %i.%i.%i.%i, check if library loading path is correct", CEF_VERSION_MAJOR, CEF_VERSION_MINOR, CEF_VERSION_PATCH, CEF_COMMIT_NUMBER)
91   Иначе
93     Записывает в bMatchingCEFVersion значение true
```

<a id="sym-1602563"></a>

## FWebBrowserModule::ShutdownModule

Source/Runtime/WebBrowser/Private/WebBrowserModule.cpp, строка 98 · function

```
void FWebBrowserModule::ShutdownModule()
```

AST · строки 98–115

```
100 Если (WebBrowserSingleton != nullptr)
102   Операция — delete WebBrowserSingleton
103   Записывает в WebBrowserSingleton значение nullptr
106 Ветка препроцессора — #if WITH_CEF3
107   Вызывает CEF3Utils::UnloadCEF3Modules()
108   Записывает в bLoadedCEFModule значение false
109   Записывает в bMatchingCEFVersion значение false
110   Ветка препроцессора — #if PLATFORM_MAC
111     Операция — delete CEFLibraryLoader
112     Записывает в CEFLibraryLoader значение nullptr
```

<a id="sym-1602564"></a>

## FWebBrowserModule::CustomInitialize

Source/Runtime/WebBrowser/Private/WebBrowserModule.cpp, строка 117 · function

```
bool FWebBrowserModule::CustomInitialize(const FWebBrowserInitSettings & WebBrowserInitSettings)
```

AST · строки 117–125

```
119 Если (WebBrowserSingleton == nullptr)
121   Записывает в WebBrowserSingleton значение new FWebBrowserSingleton(WebBrowserInitSettings)
122   Возвращает true
124 Возвращает false
```

<a id="sym-1602565"></a>

## FWebBrowserModule::GetSingleton

Source/Runtime/WebBrowser/Private/WebBrowserModule.cpp, строка 127 · function

```
IWebBrowserSingleton * FWebBrowserModule::GetSingleton()
```

AST · строки 127–134

```
129 Если (WebBrowserSingleton == nullptr)
131   Записывает в WebBrowserSingleton значение new FWebBrowserSingleton(FWebBrowserInitSettings())
133 Возвращает WebBrowserSingleton
```

<a id="sym-1602566"></a>

## FWebBrowserModule::IsWebModuleAvailable

Source/Runtime/WebBrowser/Private/WebBrowserModule.cpp, строка 137 · function

```
bool FWebBrowserModule::IsWebModuleAvailable() const
```

AST · строки 137–144

```
139 Ветка препроцессора — #if WITH_CEF3
140   Возвращает bLoadedCEFModule && bMatchingCEFVersion
141   Ветка препроцессора — #else
142     Возвращает true
```

<a id="sym-1602567"></a>

## FWebBrowserSingleton::ApplicationCacheDir

Source/Runtime/WebBrowser/Private/WebBrowserSingleton.cpp, строка 103 · function

```
FWebBrowserSingleton::ApplicationCacheDir() const
```

AST с фрагментами · строки 103–132

```
105 Ветка препроцессора — #if PLATFORM_MAC
107   Объявляет — static TCHAR Result[MAC_MAX_PATH] = TEXT("");
108   Если (!Result[0])
110     Операция — SCOPED_AUTORELEASE_POOL
111     Объявляет — NSString *CacheBaseDir = [NSSearchPathForDirectoriesInDomains(NSCachesDirectory, NSUserDomainMask, YES) objectAtIndex: 0]; NSString* BundleID = [[NSBundle mainBundle] bundleIdentifier];
113     Если (!BundleID)
115       Операция — BundleID
115       Фрагмент с неоднозначным синтаксисом — = [[NSProcessInfo processInfo] processName]
117     Вызывает check(BundleID)
119     Объявляет — NSString* AppCacheDir = [CacheBaseDir stringByAppendingPathComponent: BundleID]; FPlatformString::CFStringToTCHAR((CFStringRef)AppCacheDir, Result);
122   Возвращает FString(Result)
123   Ветка препроцессора — #else
125     Если (FPaths::ShouldSaveToUserDir())
127       Возвращает FPaths::ProjectSavedDir()
130     Возвращает FPaths::Combine(FPlatformProcess::UserSettingsDir(), FApp::GetEpicProductIdentifier(), FApp::HasProjectName() ? FApp::GetProjectName() : TEXT("Editor"))
```

<a id="sym-1602568"></a>

## FWebBrowserWindowFactory::~FWebBrowserWindowFactory

Source/Runtime/WebBrowser/Private/WebBrowserSingleton.cpp, строка 140 · function

```
FWebBrowserWindowFactory::~FWebBrowserWindowFactory()
```

AST · строки 140–141

```
141 Пустое тело функции.
```

<a id="sym-1602569"></a>

## FWebBrowserWindowFactory::Create

Source/Runtime/WebBrowser/Private/WebBrowserSingleton.cpp, строка 143 · function

```
TSharedPtr<IWebBrowserWindow> FWebBrowserWindowFactory::Create(TSharedPtr<FCEFWebBrowserWindow> & BrowserWindowParent,TSharedPtr<FWebBrowserWindowInfo> & BrowserWindowInfo)
```

AST · строки 143–150

```
147 Возвращает IWebBrowserModule::Get().GetSingleton()->CreateBrowserWindow( BrowserWindowParent, BrowserWindowInfo)
```

<a id="sym-1602570"></a>

## FWebBrowserWindowFactory::Create

Source/Runtime/WebBrowser/Private/WebBrowserSingleton.cpp, строка 152 · function

```
TSharedPtr<IWebBrowserWindow> FWebBrowserWindowFactory::Create(void * OSWindowHandle,FString InitialURL,bool bUseTransparency,bool bThumbMouseButtonNavigation,bool bInterceptLoadRequests=true,TOptional<FString> ContentsToLoad=TOptional<FString> (),TOptional<FString> UserAgentApplication=TOptional<FString> (),bool ShowErrorMessage=true,FColor BackgroundColor=FColor (255,255,255,255),bool bMobileJSReturnInDict=true)
```

AST · строки 152–177

```
164 Объявляет — FCreateBrowserWindowSettings Settings;
165 Записывает в Settings.OSWindowHandle значение OSWindowHandle
166 Записывает в Settings.InitialURL значение MoveTemp(InitialURL)
167 Записывает в Settings.bUseTransparency значение bUseTransparency
168 Записывает в Settings.bThumbMouseButtonNavigation значение bThumbMouseButtonNavigation
169 Записывает в Settings.ContentsToLoad значение MoveTemp(ContentsToLoad)
170 Записывает в Settings.UserAgentApplication значение MoveTemp(UserAgentApplication)
171 Записывает в Settings.bShowErrorMessage значение ShowErrorMessage
172 Записывает в Settings.BackgroundColor значение BackgroundColor
173 Записывает в Settings.bInterceptLoadRequests значение bInterceptLoadRequests
174 Записывает в Settings.bMobileJSReturnInDict значение bMobileJSReturnInDict
176 Возвращает IWebBrowserModule::Get().GetSingleton()->CreateBrowserWindow(Settings)
```

<a id="sym-1602571"></a>

## FNoWebBrowserWindowFactory::~FNoWebBrowserWindowFactory

Source/Runtime/WebBrowser/Private/WebBrowserSingleton.cpp, строка 185 · function

```
FNoWebBrowserWindowFactory::~FNoWebBrowserWindowFactory()
```

AST · строки 185–186

```
186 Пустое тело функции.
```

<a id="sym-1602572"></a>

## FNoWebBrowserWindowFactory::Create

Source/Runtime/WebBrowser/Private/WebBrowserSingleton.cpp, строка 188 · function

```
TSharedPtr<IWebBrowserWindow> FNoWebBrowserWindowFactory::Create(TSharedPtr<FCEFWebBrowserWindow> & BrowserWindowParent,TSharedPtr<FWebBrowserWindowInfo> & BrowserWindowInfo)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 188–193

```
192 Возвращает nullptr
```

<a id="sym-1602573"></a>

## FNoWebBrowserWindowFactory::Create

Source/Runtime/WebBrowser/Private/WebBrowserSingleton.cpp, строка 195 · function

```
TSharedPtr<IWebBrowserWindow> FNoWebBrowserWindowFactory::Create(void * OSWindowHandle,FString InitialURL,bool bUseTransparency,bool bThumbMouseButtonNavigation,bool bInterceptLoadRequests=true,TOptional<FString> ContentsToLoad=TOptional<FString> (),TOptional<FString> UserAgentApplication=TOptional<FString> (),bool ShowErrorMessage=true,FColor BackgroundColor=FColor (255,255,255,255),bool bMobileJSReturnInDict=true)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 195–208

```
207 Возвращает nullptr
```

<a id="sym-1602574"></a>

## MakeUserAgentProductString

Source/Runtime/WebBrowser/Private/WebBrowserSingleton.cpp, строка 213 · function

```
FString MakeUserAgentProductString(const FString & UserAgentApplication)
```

AST · строки 213–217

```
216 Возвращает FString::Printf(TEXT("%s Chrome/%d.%d.%d.%d"), *UserAgentApplication, CHROME_VERSION_MAJOR, CHROME_VERSION_MINOR, CHROME_VERSION_BUILD, CHROME_VERSION_PATCH)
```

<a id="sym-1602575"></a>

## FPosixSignalPreserver::FPosixSignalPreserver

Source/Runtime/WebBrowser/Private/WebBrowserSingleton.cpp, строка 223 · function

```
FPosixSignalPreserver::FPosixSignalPreserver()
```

AST · строки 223–235

```
225 Объявляет — struct sigaction Sigact;
226 Цикл — for (uint32 i = 0; i < UE_ARRAY_COUNT(PreserveSignals); ++i)
228   Вызывает FMemory::Memset(&Sigact, 0, sizeof(Sigact))
229   Если (sigaction(PreserveSignals[i], nullptr, &Sigact) != 0)
231     Вызывает UE_LOGF(LogWebBrowser, Warning, "Failed to backup signal handler for %i.", PreserveSignals[i])
233   Записывает в OriginalSignalHandlers[i] значение Sigact
```

<a id="sym-1602576"></a>

## FPosixSignalPreserver::~FPosixSignalPreserver

Source/Runtime/WebBrowser/Private/WebBrowserSingleton.cpp, строка 237 · function

```
FPosixSignalPreserver::~FPosixSignalPreserver()
```

AST · строки 237–246

```
239 Цикл — for (uint32 i = 0; i < UE_ARRAY_COUNT(PreserveSignals); ++i)
241   Если (sigaction(PreserveSignals[i], &OriginalSignalHandlers[i], nullptr) != 0)
243     Вызывает UE_LOGF(LogWebBrowser, Warning, "Failed to restore signal handler for %i.", PreserveSignals[i])
```

<a id="sym-1602577"></a>

## IsCEFLockFileCreated

Source/Runtime/WebBrowser/Private/WebBrowserSingleton.cpp, строка 257 · function

```
bool IsCEFLockFileCreated(const FString & LockFile)
```

AST · строки 257–262

```
260 Объявляет — struct stat FileInfo;
261 Возвращает lstat(TCHAR_TO_UTF8(*LockFile), &FileInfo) != -1 && S_ISLNK(FileInfo.st_mode)
```

<a id="sym-1602578"></a>

## IsValidCEFLockFile

Source/Runtime/WebBrowser/Private/WebBrowserSingleton.cpp, строка 264 · function

```
bool IsValidCEFLockFile(const FString & LockFile)
```

AST с фрагментами · строки 264–291

```
267 Объявляет — char Buffer[128];
268 Объявляет — const ssize_t Len = readlink(TCHAR_TO_UTF8(*LockFile), Buffer, sizeof(Buffer));
269 Если (Len <= -1 || Len >= sizeof(Buffer))
271   Возвращает false
273 Записывает в Buffer[Len] значение '\0'
274 Объявляет — FString LockFileValue = UTF8_TO_TCHAR(Buffer);
276 Объявляет — int32 PidStartIndex = 0;
277 Если (!LockFileValue.FindLastChar(TEXT('-'), PidStartIndex))
279   Возвращает false
282 Объявляет — uint32 Pid = 0;
283 Если (!LexTryParseString(Pid, *LockFileValue.RightChop(++PidStartIndex)))
285   Возвращает false
288 Объявляет — FProcHandle Handle = FPlatformProcess::OpenProcess(Pid);
289 Операция — ON_SCOPE_EXIT{ FPlatformProcess::CloseProc(Handle); }
290 Возвращает FPlatformProcess::IsProcRunning(Handle)
```

<a id="sym-1602579"></a>

## FWebBrowserSingleton::FWebBrowserSingleton

Source/Runtime/WebBrowser/Private/WebBrowserSingleton.cpp, строка 296 · function

```
FWebBrowserSingleton::FWebBrowserSingleton(const FWebBrowserInitSettings & WebBrowserInitSettings)
```

Границы Ctags с фрагментами · строки 296–510

```
313 Ветка препроцессора — #if WITH_CEF3
317   Объявляет — bool bAllowCEF = (!IsRunningCommandlet() || (IsAllowCommandletRendering() && FParse::Param(FCommandLine::Get(), TEXT("AllowCommandletCEF")))) && FApp::CanEverRender() && !FParse::Param(FCommandLine::Get(), TEXT("nocef")) && IWebBrowserModule::Get().IsWebModuleAvailable();
320   Если (bAllowCEF)
323     Вызывает check(IsInGameThread())
326     Ветка препроцессора — #if PLATFORM_WINDOWS
327       Объявляет — CefMainArgs MainArgs(hInstance);
328       Ветка препроцессора — #else
329         Объявляет — CefMainArgs MainArgs;
332     Объявляет — bool bVerboseLogging = FParse::Param(FCommandLine::Get(), TEXT("cefverbose")) || FParse::Param(FCommandLine::Get(), TEXT("debuglog"));
334     Записывает в CEFBrowserApp значение new FCEFBrowserApp
337     Объявляет — CefSettings Settings;
338     Записывает в Settings.no_sandbox значение true
339     Записывает в Settings.command_line_args_disabled значение true
340     Записывает в Settings.external_message_pump значение true
342     Записывает в Settings.multi_threaded_message_loop значение false
345     Записывает в Settings.background_color значение CefColorSetARGB(255, 0, 0, 0)
347     Ветка препроцессора — #if PLATFORM_LINUX
348       Записывает в Settings.windowless_rendering_enabled значение true
351     Объявляет — FString CefLogFile(FPaths::Combine(*FPaths::ProjectLogDir(), TEXT("cef3.log")));
352     Записывает в CefLogFile значение FPaths::ConvertRelativePathToFull(CefLogFile)
353     Записывает в CefString(&Settings.log_file) значение TCHAR_TO_WCHAR(*CefLogFile)
354     Записывает в Settings.log_severity значение bVerboseLogging ? LOGSEVERITY_VERBOSE : LOGSEVERITY_WARNING
356     Объявляет — uint16 DebugPort;
357     Если (FParse::Value(FCommandLine::Get(), TEXT("cefdebug="), DebugPort))
359       Записывает в Settings.remote_debugging_port значение DebugPort
363     Объявляет — FString LocaleCode = GetCurrentLocaleCode();
364     Записывает в CefString(&Settings.locale) значение TCHAR_TO_WCHAR(*LocaleCode)
366     Объявляет — FString UserAgentProduct = MakeUserAgentProductString(UserAgentApplication);
367     Записывает в CefString(&Settings.user_agent_product) значение TCHAR_TO_WCHAR(*UserAgentProduct)
369     Ветка препроцессора — #if CEF3_DEFAULT_CACHE
371       Вызывает ClearOldCacheFolders(ApplicationCacheDir(), TEXT("webcache"))
374       Объявляет — const FString CachePathBase(FPaths::Combine(ApplicationCacheDir(), TEXT("webcache")));
375       Объявляет — FString CachePath = FPaths::ConvertRelativePathToFull(GenerateWebCacheFolderName(CachePathBase));
376       Записывает в CefString(&Settings.cache_path) значение TCHAR_TO_WCHAR(*CachePath)
380     Объявляет — FString ResourcesPath(FPaths::Combine(*FPaths::EngineDir(), CEF3_RESOURCES_DIR));
381     Записывает в ResourcesPath значение FPaths::ConvertRelativePathToFull(ResourcesPath)
382     Если (!FPaths::DirectoryExists(ResourcesPath))
384       Вызывает UE_LOGF(LogWebBrowser, Error, "Chromium Resources information not found at: %ls.", *ResourcesPath)
386     Записывает в CefString(&Settings.resources_dir_path) значение TCHAR_TO_WCHAR(*ResourcesPath)
388     Ветка препроцессора — #if !PLATFORM_MAC
390       Объявляет — FString LocalesPath(FPaths::Combine(*ResourcesPath, TEXT("locales")));
391       Записывает в LocalesPath значение FPaths::ConvertRelativePathToFull(LocalesPath)
392       Если (!FPaths::DirectoryExists(LocalesPath))
394         Вызывает UE_LOGF(LogWebBrowser, Error, "Chromium Locales information not found at: %ls.", *LocalesPath)
396       Записывает в CefString(&Settings.locales_dir_path) значение TCHAR_TO_WCHAR(*LocalesPath)
397       Ветка препроцессора — #else
400         Объявляет — FString LocalePakPath = ResourcesPath + TEXT("/") + LocaleCode.Replace(TEXT("-"), TEXT("_")) + TEXT(".lproj/locale.pak");
401         Если (!FPaths::FileExists(LocalePakPath))
403           Объявляет — FCultureRef Culture = FInternationalization::Get().GetCurrentCulture();
404           Записывает в LocaleCode значение Culture->GetTwoLetterISOLanguageName()
405           Записывает в LocalePakPath значение ResourcesPath + TEXT("/") + LocaleCode + TEXT(".lproj/locale.pak")
406           Если (FPaths::FileExists(LocalePakPath))
408             Записывает в CefString(&Settings.locale) значение TCHAR_TO_WCHAR(*LocaleCode)
413         Объявляет — FString CefFrameworkPath(FPaths::Combine(*FPaths::EngineDir(), CEF3_FRAMEWORK_DIR));
414         Записывает в CefFrameworkPath значение FPaths::ConvertRelativePathToFull(CefFrameworkPath)
415         Записывает в CefString(&Settings.framework_dir_path) значение TCHAR_TO_WCHAR(*CefFrameworkPath)
416         Записывает в CefString(&Settings.main_bundle_path) значение TCHAR_TO_WCHAR(*CefFrameworkPath)
420     Объявляет — FString SubProcessPath(FPaths::Combine(*FPaths::EngineDir(), CEF3_SUBPROCES_EXE));
421     Записывает в SubProcessPath значение FPaths::ConvertRelativePathToFull(SubProcessPath)
423     Если (!IPlatformFile::GetPlatformPhysical().FileExists(*SubProcessPath))
425       Вызывает UE_LOGF(LogWebBrowser, Error, "EpicWebHelper.exe not found, check that this program has been built and is placed in: %ls.", *SubProcessPath)
427     Записывает в CefString(&Settings.browser_subprocess_path) значение TCHAR_TO_WCHAR(*SubProcessPath)
429     Ветка препроцессора — #if PLATFORM_MAC || PLATFORM_LINUX
431       Объявляет — FPosixSignalPreserver PosixSignalPreserver;
435     Объявляет — PRAGMA_DISABLE_UNREACHABLE_CODE_WARNINGS // only windows uses retries, but restructuring for other platforms is not worth it for (int NumRetries = 0;
436     Операция — NumRetries <= CEF3_INIT_MAX_RETRIES
436     Фрагмент с неоднозначным синтаксисом — ++NumRetries)
438     Объявляет — PRAGMA_RESTORE_UNREACHABLE_CODE_WARNINGS bCEFInitialized = CefInitialize(MainArgs, Settings, CEFBrowserApp.get(), nullptr);
440     Если (bCEFInitialized)
442       Выходит из ближайшего цикла или switch — break;
445     Объявляет — const int CefExitCode = CefGetExitCode();
452     Если (CefExitCode == CEF_RESULT_CODE_NORMAL_EXIT_PROCESS_NOTIFIED && NumRetries < CEF3_INIT_MAX_RETRIES)
454       Ветка препроцессора — #if PLATFORM_WINDOWS
455         Вызывает UE_LOGF(LogWebBrowser, Warning, "Detected concurrent CEF initialization for cache dir %ls! Retrying... (%d of %d)", *CachePath, NumRetries + 1, CEF3_INIT_MAX_RETRIES)
462         Объявляет — TCHAR CEFModuleFileName[MAX_PATH] = {};
463         Вызывает GetModuleFileName((HMODULE)CEF3Utils::GetCEF3ModuleHandle(), CEFModuleFileName, MAX_PATH)
464         Если (!__FUnloadDelayLoadedDLL2(TCHAR_TO_UTF8(*FPaths::GetCleanFilename(CEFModuleFileName))))
467           Вызывает UE_LOGF(LogWebBrowser, Error, "Unable to cleanly reload CEF DLL, can't retry initialization!")
468           Выходит из ближайшего цикла или switch — break;
471         Вызывает CEF3Utils::UnloadCEF3Modules()
472         Вызывает CEF3Utils::LoadCEF3Modules(true)
477         Записывает в CachePath значение FPaths::ConvertRelativePathToFull(GenerateWebCacheFolderName(CachePathBase))
478         Записывает в CefString(&Settings.cache_path) значение TCHAR_TO_WCHAR(*CachePath)
479         Переходит к следующей итерации — continue;
480         Ветка препроцессора — #else
482           Вызывает UE_LOGF(LogWebBrowser, Warning, "Another CEF instance is already running with cache dir %ls! WebBrowser module won't be functional.", *CachePath)
483           Выходит из ближайшего цикла или switch — break;
486     Вызывает UE_LOGF(LogWebBrowser, Error, "CEF initialization for cache dir %ls failed with exit code %d!", *CachePath, CefExitCode)
487     Выходит из ближайшего цикла или switch — break;
490     Вызывает ensure(bCEFInitialized)
493     Вызывает FPlatformProcess::SetThreadName(*FName(NAME_GameThread).GetPlainNameString())
495     Если (bCEFInitialized)
497       Записывает в DefaultCookieManager значение FCefWebBrowserCookieManagerFactory::Create(CefCookieManager::GetGlobalManager(nullptr))
500   Ветка препроцессора — #elif (PLATFORM_MAC || PLATFORM_IOS) && !BUILD_EMBEDDED_APP
501     Записывает в DefaultCookieManager значение MakeShareable(new FAppleCookieManager())
502     Ветка препроцессора — #elif PLATFORM_ANDROID
503       Записывает в DefaultCookieManager значение MakeShareable(new FAndroidCookieManager())
506 Ветка препроцессора — #if WITH_ENGINE
507   Вызывает DefaultMaterial.LoadSynchronous()
508   Вызывает DefaultTranslucentMaterial.LoadSynchronous()
```

<a id="sym-1602580"></a>

## FWebBrowserSingleton::WaitForTaskQueueFlush

Source/Runtime/WebBrowser/Private/WebBrowserSingleton.cpp, строка 514 · function

```
void FWebBrowserSingleton::WaitForTaskQueueFlush()
```

AST · строки 514–539

```
517 Записывает в bTaskQueueFlushed значение false
518 Вызывает CefPostTask(TID_UI, new FCEFBrowserClosureTask(nullptr, [this]() { bTaskQueueFlushed = true; }))
523 Объявляет — const double StartWaitAppTime = FPlatformTime::Seconds();
524 Цикл с условием — while (!bTaskQueueFlushed)
526   Вызывает FPlatformProcess::Sleep(0.01f)
528   Если (FSlateApplication::IsInitialized())
530     Вызывает FSlateApplication::Get().PumpMessages()
532   Вызывает CefDoMessageLoopWork()
534   Если (FPlatformTime::Seconds() - StartWaitAppTime > 1.0f)
536     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1602581"></a>

## FWebBrowserSingleton::WaitForTaskQueueFlush::__anon52b3a6390102

Source/Runtime/WebBrowser/Private/WebBrowserSingleton.cpp, строка 519 · function

```
FWebBrowserSingleton::WaitForTaskQueueFlush::__anon52b3a6390102()
```

Лямбда AST · строки 519–521

```
518 Захват лямбды — [this]
520 Записывает в bTaskQueueFlushed значение true
```

<a id="sym-1602582"></a>

## FWebBrowserSingleton::~FWebBrowserSingleton

Source/Runtime/WebBrowser/Private/WebBrowserSingleton.cpp, строка 543 · function

```
FWebBrowserSingleton::~FWebBrowserSingleton()
```

AST · строки 543–596

```
545 Ветка препроцессора — #if WITH_CEF3
546   Если (bCEFInitialized)
549     Объявляет — FScopeLock Lock(&WindowInterfacesCS);
551     Цикл — for (int32 Index = 0; Index < WindowInterfaces.Num(); ++Index)
553       Объявляет — auto BrowserWindow = WindowInterfaces[Index].Pin();
554       Если (BrowserWindow.IsValid() && BrowserWindow->IsValid())
557         Вызывает BrowserWindow->InternalCefBrowser->GetHost()->CloseBrowser(true)
561     Вызывает WindowInterfaces.Reset()
565     Вызывает CefClearSchemeHandlerFactories()
566     Перебор — for (const TPair<FString, CefRefPtr<CefRequestContext>>& RequestContextPair : RequestContexts)
568       Вызывает RequestContextPair.Value->ClearSchemeHandlerFactories()
571     Вызывает RequestContexts.Reset()
574     Перебор — for (const TPair <FString,CefRefPtr<FCEFResourceContextHandler>>& HandlerPair : RequestResourceHandlers)
576       Вызывает HandlerPair.Value->OnBeforeLoad().Unbind()
579     Вызывает RequestResourceHandlers.Reset()
581     Записывает в CEFBrowserApp значение nullptr
583     Вызывает WaitForTaskQueueFlush()
586     Вызывает CefShutdown()
588   Записывает в bCEFInitialized значение false
589   Ветка препроцессора — #elif PLATFORM_IOS || PLATFORM_SPECIFIC_WEB_BROWSER || (PLATFORM_ANDROID && USE_ANDROID_JNI)
591     Объявляет — FScopeLock Lock(&WindowInterfacesCS);
593     Вызывает WindowInterfaces.Reset()
```

<a id="sym-1602583"></a>

## FWebBrowserSingleton::IsShuttingDown

Source/Runtime/WebBrowser/Private/WebBrowserSingleton.cpp, строка 598 · function

```
bool FWebBrowserSingleton::IsShuttingDown() const
```

AST · строки 598–605

```
600 Ветка препроцессора — #if WITH_CEF3
601   Возвращает bCEFInitialized && !CEFBrowserApp
602   Ветка препроцессора — #else
603     Возвращает false
```

<a id="sym-1602584"></a>

## FWebBrowserSingleton::GetWebBrowserWindowFactory

Source/Runtime/WebBrowser/Private/WebBrowserSingleton.cpp, строка 607 · function

```
TSharedRef<IWebBrowserWindowFactory> FWebBrowserSingleton::GetWebBrowserWindowFactory() const
```

AST · строки 607–610

```
609 Возвращает WebBrowserWindowFactory
```

<a id="sym-1602585"></a>

## FWebBrowserSingleton::CreateBrowserWindow

Source/Runtime/WebBrowser/Private/WebBrowserSingleton.cpp, строка 612 · function

```
TSharedPtr<IWebBrowserWindow> FWebBrowserSingleton::CreateBrowserWindow(TSharedPtr<FCEFWebBrowserWindow> & BrowserWindowParent,TSharedPtr<FWebBrowserWindowInfo> & BrowserWindowInfo)
```

AST · строки 612–639

```
617 Ветка препроцессора — #if WITH_CEF3
618   Если (bCEFInitialized)
620     Объявляет — TOptional<FString> ContentsToLoad;
622     Объявляет — bool bShowErrorMessage = BrowserWindowParent->IsShowingErrorMessages();
623     Объявляет — bool bThumbMouseButtonNavigation = BrowserWindowParent->IsThumbMouseButtonNavigationEnabled();
624     Объявляет — bool bUseTransparency = BrowserWindowParent->UseTransparency();
625     Объявляет — bool bUsingAcceleratedPaint = BrowserWindowParent->UsingAcceleratedPaint();
626     Объявляет — FString UserAgentProduct = BrowserWindowParent->GetUserAgentProduct();
627     Объявляет — FString InitialURL = WCHAR_TO_TCHAR(BrowserWindowInfo->Browser->GetMainFrame()->GetURL().ToWString().c_str());
628     Объявляет — TSharedPtr<FCEFWebBrowserWindow> NewBrowserWindow(new FCEFWebBrowserWindow(BrowserWindowInfo->Browser, BrowserWindowInfo->Handler, InitialURL, ContentsToLoad, UserAgentProduct, bShowErrorMessage, bThumbMouseButtonNavigation, bUseTransparency, bJSBindingsToLoweringEnabled, bUsingAcceleratedPaint));
629     Вызывает BrowserWindowInfo->Handler->SetBrowserWindow(NewBrowserWindow)
631     Объявляет — FScopeLock Lock(&WindowInterfacesCS);
632     Вызывает WindowInterfaces.Add(NewBrowserWindow)
634     Вызывает NewBrowserWindow->GetCefBrowser()->GetHost()->SetWindowlessFrameRate(BrowserWindowParent->GetCefBrowser()->GetHost()->GetWindowlessFrameRate())
635     Возвращает NewBrowserWindow
638 Возвращает nullptr
```

<a id="sym-1602586"></a>

## FWebBrowserSingleton::CreateBrowserWindow

Source/Runtime/WebBrowser/Private/WebBrowserSingleton.cpp, строка 641 · function

```
TSharedPtr<IWebBrowserWindow> FWebBrowserSingleton::CreateBrowserWindow(const FCreateBrowserWindowSettings & WindowSettings)
```

AST с фрагментами · строки 641–826

```
643 Объявляет — bool bBrowserEnabled = true;
644 Вызывает GConfig->GetBool(TEXT("Browser"), TEXT("bEnabled"), bBrowserEnabled, GEngineIni)
645 Если (!bBrowserEnabled || !FApp::CanEverRender())
647   Возвращает nullptr
650 Ветка препроцессора — #if WITH_CEF3
651   Если (bCEFInitialized)
654     Объявляет — CefWindowInfo WindowInfo;
657     Объявляет — CefBrowserSettings BrowserSettings;
663     Записывает в BrowserSettings.background_color значение CefColorSetARGB(WindowSettings.bUseTransparency ? 0 : WindowSettings.BackgroundColor.A, WindowSettings.BackgroundColor.R, WindowSettings.BackgroundColor.G, WindowSettings.BackgroundColor.B)
665     Ветка препроцессора — #if PLATFORM_WINDOWS
667       Если (WindowSettings.OSWindowHandle != nullptr)
669         Объявляет — RECT ClientRect = { 0, 0, 0, 0 };
670         Если (!GetClientRect((HWND)WindowSettings.OSWindowHandle, &ClientRect))
672           Вызывает UE_LOGF(LogWebBrowser, Error, "Failed to get client rect")
674         Объявляет — RECT WindowRect = {};
675         Объявляет — float DPIScale = 1.0f;
676         Если (!GetWindowRect((HWND)WindowSettings.OSWindowHandle, &WindowRect))
678           Вызывает UE_LOGF(LogWebBrowser, Error, "Failed to get window rect")
680         Иначе
682           Записывает в DPIScale значение FPlatformApplicationMisc::GetDPIScaleFactorAtPoint(WindowRect.left, WindowRect.top)
684         Вызывает WindowInfo.SetAsChild((CefWindowHandle)WindowSettings.OSWindowHandle, { 0, 0, static_cast<int>((ClientRect.right - ClientRect.left) / DPIScale), static_cast<int>((ClientRect.bottom - ClientRect.top) / DPIScale) })
686       Фрагмент с неоднозначным синтаксисом — else
690     Вызывает WindowInfo.SetAsWindowless(kNullWindowHandle)
691     Записывает в WindowInfo.shared_texture_enabled значение FCEFWebBrowserWindow::CanSupportAcceleratedPaint() ? 1 : 0
692     Объявляет — int BrowserFrameRate = WindowSettings.BrowserFrameRate;
693     Если (FCEFWebBrowserWindow::CanSupportAcceleratedPaint() && BrowserFrameRate == 24)
696       Записывает в BrowserFrameRate значение 60
698     Записывает в BrowserSettings.windowless_frame_rate значение BrowserFrameRate
701     Объявляет — FString UserAgentProduct = MakeUserAgentProductString(WindowSettings.UserAgentApplication.Get(UserAgentApplication /*DefaultValue*/));
704     Ветка препроцессора — #if PLATFORM_WINDOWS || PLATFORM_LINUX
705       Записывает в CefString(&BrowserSettings.user_agent_product) значение TCHAR_TO_WCHAR(*UserAgentProduct)
708     Объявляет — TArray<FString> AuthorizationHeaderAllowListURLS;
709     Вызывает GConfig->GetArray(TEXT("Browser"), TEXT("AuthorizationHeaderAllowListURLS"), AuthorizationHeaderAllowListURLS, GEngineIni)
712     Объявляет — CefRefPtr<FCEFBrowserHandler> NewHandler(new FCEFBrowserHandler(WindowSettings.bUseTransparency, WindowSettings.bInterceptLoadRequests ,WindowSettings.AltRetryDomains, AuthorizationHeaderAllowListURLS));
714     Объявляет — CefRefPtr<CefRequestContext> RequestContext = nullptr;
715     Если (WindowSettings.Context.IsSet())
717       Объявляет — const FBrowserContextSettings Context = WindowSettings.Context.GetValue();
718       Объявляет — const CefRefPtr<CefRequestContext>* ExistingRequestContext = RequestContexts.Find(Context.Id);
720       Если (ExistingRequestContext == nullptr)
722         Объявляет — CefRequestContextSettings RequestContextSettings;
723         Записывает в CefString(&RequestContextSettings.accept_language_list) значение Context.AcceptLanguageList.IsEmpty() ? TCHAR_TO_WCHAR(*GetCurrentLocaleCode()) : TCHAR_TO_WCHAR(*Context.AcceptLanguageList)
724         Записывает в CefString(&RequestContextSettings.cache_path) значение TCHAR_TO_WCHAR(*GenerateWebCacheFolderName(Context.CookieStorageLocation))
725         Записывает в RequestContextSettings.persist_session_cookies значение Context.bPersistSessionCookies
727         Объявляет — CefRefPtr<FCEFResourceContextHandler> ResourceContextHandler = new FCEFResourceContextHandler(this);
728         Записывает в ResourceContextHandler->OnBeforeLoad() значение Context.OnBeforeContextResourceLoad
729         Вызывает RequestResourceHandlers.Add(Context.Id, ResourceContextHandler)
732         Записывает в RequestContext значение CefRequestContext::CreateContext(RequestContextSettings, ResourceContextHandler)
733         Вызывает RequestContexts.Add(Context.Id, RequestContext)
735       Иначе
737         Записывает в RequestContext значение *ExistingRequestContext
739       Вызывает SchemeHandlerFactories.RegisterFactoriesWith(RequestContext)
740       Вызывает UE_LOGF(LogWebBrowser, Log, "Creating browser for ContextId=%ls.", *WindowSettings.Context.GetValue().Id)
742     Если (RequestContext == nullptr)
745       Записывает в RequestContext значение CefRequestContext::GetGlobalContext()
749     Объявляет — CefRefPtr<CefBrowser> Browser = CefBrowserHost::CreateBrowserSync(WindowInfo, NewHandler.get(), TCHAR_TO_WCHAR(*WindowSettings.InitialURL), BrowserSettings, nullptr, RequestContext);
750     Если (Browser.get())
753       Объявляет — TSharedPtr<FCEFWebBrowserWindow> NewBrowserWindow = MakeShareable(new FCEFWebBrowserWindow( Browser, NewHandler, WindowSettings.InitialURL, WindowSettings.ContentsToLoad, UserAgentProduct, WindowSettings.bShowErrorMessage, WindowSettings.bThumbMouseButtonNavigation, WindowSettings.bUseTransparency, bJSBindingsToLoweringEnabled, WindowInfo.shared_texture_enabled == 1 ? true : false));
764       Вызывает NewHandler->SetBrowserWindow(NewBrowserWindow)
766       Объявляет — FScopeLock Lock(&WindowInterfacesCS);
767       Вызывает WindowInterfaces.Add(NewBrowserWindow)
770       Возвращает NewBrowserWindow
773   Возвращает nullptr
774   Ветка препроцессора — #elif PLATFORM_ANDROID && USE_ANDROID_JNI
776     Объявляет — TSharedPtr<FAndroidWebBrowserWindow> NewBrowserWindow = MakeShareable(new FAndroidWebBrowserWindow( WindowSettings.InitialURL, WindowSettings.ContentsToLoad, WindowSettings.bShowErrorMessage, WindowSettings.bThumbMouseButtonNavigation, WindowSettings.bUseTransparency, bJSBindingsToLoweringEnabled, WindowSettings.UserAgentApplication.Get(UserAgentApplication /*DefaultValue*/), WindowSettings.bMobileJSReturnInDict, WindowSettings.bEnablePaymentRequest));
788     Объявляет — FScopeLock Lock(&WindowInterfacesCS);
789     Вызывает WindowInterfaces.Add(NewBrowserWindow)
791     Возвращает NewBrowserWindow
792     Ветка препроцессора — #elif PLATFORM_IOS || PLATFORM_MAC
794       Объявляет — TSharedPtr<FWebBrowserWindow> NewBrowserWindow = MakeShareable(new FWebBrowserWindow( WindowSettings.InitialURL, WindowSettings.ContentsToLoad, WindowSettings.bShowErrorMessage, WindowSettings.bThumbMouseButtonNavigation, WindowSettings.bUseTransparency, bJSBindingsToLoweringEnabled, WindowSettings.UserAgentApplication.Get(UserAgentApplication /*DefaultValue*/), WindowSettings.bMobileJSReturnInDict));
805       Объявляет — FScopeLock Lock(&WindowInterfacesCS);
806       Вызывает WindowInterfaces.Add(NewBrowserWindow)
808       Возвращает NewBrowserWindow
809       Ветка препроцессора — #elif PLATFORM_SPECIFIC_WEB_BROWSER
811         Объявляет — TSharedPtr<FWebBrowserWindow> NewBrowserWindow = MakeShareable(new FWebBrowserWindow( WindowSettings.InitialURL, WindowSettings.ContentsToLoad, WindowSettings.bShowErrorMessage, WindowSettings.bThumbMouseButtonNavigation, WindowSettings.bUseTransparency));
819         Объявляет — FScopeLock Lock(&WindowInterfacesCS);
820         Вызывает WindowInterfaces.Add(NewBrowserWindow)
822         Возвращает NewBrowserWindow
823         Ветка препроцессора — #else
824           Возвращает nullptr
```

<a id="sym-1602587"></a>

## FWebBrowserSingleton::CreateNativeBrowserProxy

Source/Runtime/WebBrowser/Private/WebBrowserSingleton.cpp, строка 829 · function

```
TSharedPtr<IWebBrowserWindow> FWebBrowserSingleton::CreateNativeBrowserProxy()
```

AST · строки 829–836

```
831 Объявляет — TSharedPtr<FNativeWebBrowserProxy> NewBrowserWindow = MakeShareable(new FNativeWebBrowserProxy( bJSBindingsToLoweringEnabled ));
834 Вызывает NewBrowserWindow->Initialize()
835 Возвращает NewBrowserWindow
```

<a id="sym-1602588"></a>

## FWebBrowserSingleton::Tick

Source/Runtime/WebBrowser/Private/WebBrowserSingleton.cpp, строка 839 · function

```
bool FWebBrowserSingleton::Tick(float DeltaTime)
```

AST · строки 839–979

```
841 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FWebBrowserSingleton_Tick)
843 Ветка препроцессора — #if WITH_CEF3
844   Если (bCEFInitialized)
847     Объявляет — FScopeLock Lock(&WindowInterfacesCS);
848     Объявляет — bool bIsSlateAwake = FSlateApplication::IsInitialized() && !FSlateApplication::Get().IsSlateAsleep();
850     Цикл — for (int32 Index = WindowInterfaces.Num() - 1; Index >= 0; --Index)
852       Если (!WindowInterfaces[Index].IsValid())
854         Вызывает WindowInterfaces.RemoveAt(Index)
856       Иначе
856         Если (bIsSlateAwake)
858           Объявляет — TSharedPtr<FCEFWebBrowserWindow> BrowserWindow = WindowInterfaces[Index].Pin();
859           Если (BrowserWindow.IsValid())
862             Вызывает BrowserWindow->CheckTickActivity()
868     Если (CEFBrowserApp != nullptr)
870       Объявляет — bool bForceMessageLoop = false;
871       Вызывает GConfig->GetBool(TEXT("Browser"), TEXT("bForceMessageLoop"), bForceMessageLoop, GEngineIni)
874       Объявляет — static const int MaxFrameRateClamp = 60;
875       Объявляет — int32 MinMessageLoopHz = 1;
876       Вызывает GConfig->GetInt(TEXT("Browser"), TEXT("MinMessageLoopHertz"), MinMessageLoopHz, GEngineIni)
877       Записывает в MinMessageLoopHz значение FMath::Clamp(MinMessageLoopHz, 1, 60)
880       Объявляет — int32 MaxForcedMessageLoopHz = 15;
881       Вызывает GConfig->GetInt(TEXT("Browser"), TEXT("MaxForcedMessageLoopHertz"), MaxForcedMessageLoopHz, GEngineIni)
882       Записывает в MaxForcedMessageLoopHz значение FMath::Clamp(MaxForcedMessageLoopHz, MinMessageLoopHz, 60)
889       Объявляет — float MinMessageLoopSeconds = 1.0f / MinMessageLoopHz;
890       Объявляет — float MaxForcedMessageLoopSeconds = 1.0f / MaxForcedMessageLoopHz;
892       Объявляет — static float SecondsSinceLastPump = 0;
893       Объявляет — static float SecondsSinceLastAppFocusCheck = MaxForcedMessageLoopSeconds;
894       Объявляет — static float SecondsToNextForcedPump = MaxForcedMessageLoopSeconds;
897       Обновляет SecondsSinceLastPump операцией += с DeltaTime
898       Обновляет SecondsSinceLastAppFocusCheck операцией += с DeltaTime
900       Обновляет SecondsToNextForcedPump операцией -= с DeltaTime
902       Объявляет — bool bWantForce = bForceMessageLoop;
903       Объявляет — bool bCanForce = SecondsToNextForcedPump <= 0;
904       Объявляет — bool bMustForce = SecondsSinceLastPump >= MinMessageLoopSeconds;
905       Если (SecondsSinceLastAppFocusCheck > MinMessageLoopSeconds && WindowInterfaces.Num() > 0)
907         Записывает в SecondsSinceLastAppFocusCheck значение 0
909         Записывает в bAppIsFocused значение FPlatformApplicationMisc::IsThisApplicationForeground()
912       Объявляет — bool bAppIsFocusedAndWebWindows = WindowInterfaces.Num() > 0 && bAppIsFocused;
915       Если (bWantForce == false && bMustForce == false && bAppIsFocusedAndWebWindows == true )
917         Цикл — for (int32 Index = 0; Index < WindowInterfaces.Num(); Index++)
919           Если (WindowInterfaces[Index].IsValid())
921             Объявляет — TSharedPtr<FCEFWebBrowserWindow> BrowserWindow = WindowInterfaces[Index].Pin();
922             Если (BrowserWindow->GetParentWindow().IsValid())
924               Объявляет — TSharedPtr<SWindow> BrowserParentWindow = BrowserWindow->GetParentWindow();
925               Если (!BrowserParentWindow->IsWindowMinimized())
927                 Записывает в bWantForce значение true
935       Если (CEFBrowserApp->TickMessagePump(DeltaTime, (bWantForce && bCanForce) || bMustForce))
937         Записывает в SecondsSinceLastPump значение 0
938         Записывает в SecondsToNextForcedPump значение MaxForcedMessageLoopSeconds
943     Цикл — for (int32 Index = 0; Index < WindowInterfaces.Num(); Index++)
945       Если (WindowInterfaces[Index].IsValid())
947         Объявляет — TSharedPtr<FCEFWebBrowserWindow> BrowserWindow = WindowInterfaces[Index].Pin();
948         Если (BrowserWindow.IsValid())
950           Вызывает BrowserWindow->UpdateVideoBuffering()
956   Ветка препроцессора — #elif PLATFORM_APPLE || PLATFORM_SPECIFIC_WEB_BROWSER || (PLATFORM_ANDROID && USE_ANDROID_JNI)
957     Объявляет — FScopeLock Lock(&WindowInterfacesCS);
958     Объявляет — bool bIsSlateAwake = FSlateApplication::IsInitialized() && !FSlateApplication::Get().IsSlateAsleep();
960     Цикл — for (int32 Index = WindowInterfaces.Num() - 1; Index >= 0; --Index)
962       Если (!WindowInterfaces[Index].IsValid())
964         Вызывает WindowInterfaces.RemoveAt(Index)
966       Иначе
966         Если (bIsSlateAwake)
968           Объявляет — TSharedPtr<IWebBrowserWindow> BrowserWindow = WindowInterfaces[Index].Pin();
969           Если (BrowserWindow.IsValid())
972             Вызывает BrowserWindow->CheckTickActivity()
978 Возвращает true
```

<a id="sym-1602589"></a>

## FWebBrowserSingleton::GetCurrentLocaleCode

Source/Runtime/WebBrowser/Private/WebBrowserSingleton.cpp, строка 981 · function

```
FString FWebBrowserSingleton::GetCurrentLocaleCode()
```

AST · строки 981–991

```
983 Объявляет — FCultureRef Culture = FInternationalization::Get().GetCurrentCulture();
984 Объявляет — FString LocaleCode = Culture->GetTwoLetterISOLanguageName();
985 Объявляет — FString Country = Culture->GetRegion();
986 Если (!Country.IsEmpty())
988   Записывает в LocaleCode значение LocaleCode + TEXT("-") + Country
990 Возвращает LocaleCode
```

<a id="sym-1602590"></a>

## FWebBrowserSingleton::GetCookieManager

Source/Runtime/WebBrowser/Private/WebBrowserSingleton.cpp, строка 993 · function

```
TSharedPtr<IWebBrowserCookieManager> FWebBrowserSingleton::GetCookieManager(TOptional<FString> ContextId) const
```

AST · строки 993–1016

```
995 Если (ContextId.IsSet())
997   Ветка препроцессора — #if WITH_CEF3
998     Если (bCEFInitialized)
1000       Объявляет — const CefRefPtr<CefRequestContext>* ExistingContext = RequestContexts.Find(ContextId.GetValue());
1002       Если (ExistingContext && ExistingContext->get())
1005         Возвращает FCefWebBrowserCookieManagerFactory::Create((*ExistingContext)->GetCookieManager(nullptr))
1007       Иначе
1009         Вызывает UE_LOGF(LogWebBrowser, Log, "No cookie manager for ContextId=%ls.  Using default cookie manager", *ContextId.GetValue())
1015 Возвращает DefaultCookieManager
```

<a id="sym-1602591"></a>

## FWebBrowserSingleton::URLRequestAllowsCredentials

Source/Runtime/WebBrowser/Private/WebBrowserSingleton.cpp, строка 1019 · function

```
bool FWebBrowserSingleton::URLRequestAllowsCredentials(const FString & URL)
```

AST · строки 1019–1034

```
1021 Объявляет — FScopeLock Lock(&WindowInterfacesCS);
1024 Цикл — for (int32 Index = WindowInterfaces.Num() - 1; Index >= 0; --Index)
1026   Объявляет — TSharedPtr<FCEFWebBrowserWindow> BrowserWindow = WindowInterfaces[Index].Pin();
1027   Если (BrowserWindow.IsValid() && BrowserWindow->URLRequestAllowsCredentials(URL))
1029     Возвращает true
1033 Возвращает false
```

<a id="sym-1602592"></a>

## FWebBrowserSingleton::GenerateWebCacheFolderName

Source/Runtime/WebBrowser/Private/WebBrowserSingleton.cpp, строка 1036 · function

```
FString FWebBrowserSingleton::GenerateWebCacheFolderName(const FString & InputPath)
```

AST · строки 1036–1089

```
1038 Если (InputPath.IsEmpty())
1039   Возвращает InputPath
1043 Объявляет — FString VersionedCachePath = InputPath + "_" + MAKE_STRING(CHROME_VERSION_BUILD);
1048 Цикл — for (uint32 CacheNumber = 0; CacheNumber < 32; ++CacheNumber)
1049   Объявляет — FString ConcurrentCachePath = VersionedCachePath;
1051   Если (CacheNumber)
1053     Вызывает ConcurrentCachePath.Append(FString::Format(TEXT("_{0}"), { CacheNumber }))
1055   Ветка препроцессора — #if PLATFORM_WINDOWS
1057     Если (!FPaths::FileExists(FPaths::ConvertRelativePathToFull(FPaths::Combine(ConcurrentCachePath, TEXT("lockfile")))))
1059       Возвращает ConcurrentCachePath
1061     Ветка препроцессора — #else
1062       Объявляет — const FString LockFile = FPaths::ConvertRelativePathToFull(FPaths::Combine(ConcurrentCachePath, TEXT("SingletonLock")));
1063       Если (IsCEFLockFileCreated(*LockFile))
1068         Если (!IsValidCEFLockFile(LockFile))
1070           Вызывает UE_LOGF(LogWebBrowser, Warning, "Found stale CEF lockfile at %ls, overwriting", *LockFile)
1071           Возвращает ConcurrentCachePath
1074       Иначе
1078         Вызывает FPlatformProcess::Sleep(0.01f/*10ms*/)
1079         Если (!IsCEFLockFileCreated(*LockFile))
1081           Возвращает ConcurrentCachePath
1088 Возвращает VersionedCachePath
```

<a id="sym-1602593"></a>

## FWebBrowserSingleton::ClearOldCacheFolders

Source/Runtime/WebBrowser/Private/WebBrowserSingleton.cpp, строка 1092 · function

```
void FWebBrowserSingleton::ClearOldCacheFolders(const FString & CachePathRoot,const FString & CachePrefix)
```

AST · строки 1092–1143

```
1094 Ветка препроцессора — #if WITH_CEF3
1096   Объявляет — TArray<FString> CacheFoldersToDelete;
1097   Вызывает IPlatformFile::GetPlatformPhysical().IterateDirectory(*CachePathRoot, [&CachePrefix, &CacheFoldersToDelete] (const TCHAR* FilenameOrDirectory, bool bIsDirectory) { if (bIsDirectory) { FString DirName(FilenameOrDirectory); if (FPaths::GetPathLeaf(DirName).StartsWith(CachePrefix)) { // Clear out cache dirs that contain unwanted folders and files automatically downloaded by Chromium's component updater but not used by UE // "Crowd Deny" is one such folder, it contains files with lists of inappropriate domains (only created by CEF 128 before the component updater was disabled) if (FPaths::DirectoryExists(FPaths::Combine(DirName, TEXT("Crowd Deny")))) { CacheFoldersToDelete.Add(DirName); } } } return true; } )
1119   Если (!FPaths::ShouldSaveToUserDir() && FPaths::ProjectSavedDir() != CachePathRoot)
1121     Вызывает IPlatformFile::GetPlatformPhysical().IterateDirectory(*FPaths::ProjectSavedDir(), [&CachePrefix, &CacheFoldersToDelete](const TCHAR* FilenameOrDirectory, bool bIsDirectory) { if (bIsDirectory) { FString DirName(FilenameOrDirectory); if (FPaths::GetPathLeaf(DirName).StartsWith(CachePrefix)) { CacheFoldersToDelete.Add(DirName); } } return true; } )
1137   Перебор — for (const FString& CacheFolder: CacheFoldersToDelete)
1139     Вызывает UE_LOGF(LogWebBrowser, Log, "Deleting outdated webcache folder %ls", *CacheFolder)
1140     Вызывает IPlatformFile::GetPlatformPhysical().DeleteDirectoryRecursively(*CacheFolder)
```

<a id="sym-1602594"></a>

## FWebBrowserSingleton::ClearOldCacheFolders::__anon52b3a6390202

Source/Runtime/WebBrowser/Private/WebBrowserSingleton.cpp, строка 1099 · function

```
FWebBrowserSingleton::ClearOldCacheFolders::__anon52b3a6390202(const TCHAR* FilenameOrDirectory, bool bIsDirectory)
```

Лямбда AST · строки 1099–1114

```
1098 Захват лямбды — [&CachePrefix, &CacheFoldersToDelete]
1100 Если (bIsDirectory)
1102   Объявляет — FString DirName(FilenameOrDirectory);
1103   Если (FPaths::GetPathLeaf(DirName).StartsWith(CachePrefix))
1107     Если (FPaths::DirectoryExists(FPaths::Combine(DirName, TEXT("Crowd Deny"))))
1109       Вызывает CacheFoldersToDelete.Add(DirName)
1113 Возвращает true
```

<a id="sym-1602595"></a>

## FWebBrowserSingleton::ClearOldCacheFolders::__anon52b3a6390302

Source/Runtime/WebBrowser/Private/WebBrowserSingleton.cpp, строка 1123 · function

```
FWebBrowserSingleton::ClearOldCacheFolders::__anon52b3a6390302(const TCHAR* FilenameOrDirectory, bool bIsDirectory)
```

Лямбда AST · строки 1123–1133

```
1122 Захват лямбды — [&CachePrefix, &CacheFoldersToDelete]
1124 Если (bIsDirectory)
1126   Объявляет — FString DirName(FilenameOrDirectory);
1127   Если (FPaths::GetPathLeaf(DirName).StartsWith(CachePrefix))
1129     Вызывает CacheFoldersToDelete.Add(DirName)
1132 Возвращает true
```

<a id="sym-1602596"></a>

## FWebBrowserSingleton::RegisterContext

Source/Runtime/WebBrowser/Private/WebBrowserSingleton.cpp, строка 1145 · function

```
bool FWebBrowserSingleton::RegisterContext(const FBrowserContextSettings & Settings)
```

AST · строки 1145–1176

```
1147 Ветка препроцессора — #if WITH_CEF3
1148   Если (bCEFInitialized)
1150     Объявляет — const CefRefPtr<CefRequestContext>* ExistingContext = RequestContexts.Find(Settings.Id);
1152     Если (ExistingContext != nullptr)
1156       Возвращает false
1159     Объявляет — CefRequestContextSettings RequestContextSettings;
1160     Записывает в CefString(&RequestContextSettings.accept_language_list) значение Settings.AcceptLanguageList.IsEmpty() ? TCHAR_TO_WCHAR(*GetCurrentLocaleCode()) : TCHAR_TO_WCHAR(*Settings.AcceptLanguageList)
1161     Записывает в CefString(&RequestContextSettings.cache_path) значение TCHAR_TO_WCHAR(*GenerateWebCacheFolderName(Settings.CookieStorageLocation))
1162     Записывает в RequestContextSettings.persist_session_cookies значение Settings.bPersistSessionCookies
1165     Объявляет — CefRefPtr<FCEFResourceContextHandler> ResourceContextHandler = new FCEFResourceContextHandler(this);
1166     Записывает в ResourceContextHandler->OnBeforeLoad() значение Settings.OnBeforeContextResourceLoad
1167     Вызывает RequestResourceHandlers.Add(Settings.Id, ResourceContextHandler)
1168     Объявляет — CefRefPtr<CefRequestContext> RequestContext = CefRequestContext::CreateContext(RequestContextSettings, ResourceContextHandler);
1169     Вызывает RequestContexts.Add(Settings.Id, RequestContext)
1170     Вызывает SchemeHandlerFactories.RegisterFactoriesWith(RequestContext)
1171     Вызывает UE_LOGF(LogWebBrowser, Log, "Registering ContextId=%ls.", *Settings.Id)
1172     Возвращает true
1175 Возвращает false
```

<a id="sym-1602597"></a>

## FWebBrowserSingleton::UnregisterContext

Source/Runtime/WebBrowser/Private/WebBrowserSingleton.cpp, строка 1178 · function

```
bool FWebBrowserSingleton::UnregisterContext(const FString & ContextId)
```

AST · строки 1178–1205

```
1180 Ветка препроцессора — #if WITH_CEF3
1181   Объявляет — bool bFoundContext = false;
1182   Если (bCEFInitialized)
1184     Вызывает UE_LOGF(LogWebBrowser, Log, "Unregistering ContextId=%ls.", *ContextId)
1186     Вызывает WaitForTaskQueueFlush()
1188     Объявляет — CefRefPtr<CefRequestContext> Context;
1189     Если (RequestContexts.RemoveAndCopyValue(ContextId, Context))
1191       Записывает в bFoundContext значение true
1192       Вызывает Context->ClearSchemeHandlerFactories()
1195     Объявляет — CefRefPtr<FCEFResourceContextHandler> ResourceHandler;
1196     Если (RequestResourceHandlers.RemoveAndCopyValue(ContextId, ResourceHandler))
1198       Вызывает ResourceHandler->OnBeforeLoad().Unbind()
1201   Возвращает bFoundContext
1202   Ветка препроцессора — #else
1203     Возвращает false
```

<a id="sym-1602598"></a>

## FWebBrowserSingleton::RegisterSchemeHandlerFactory

Source/Runtime/WebBrowser/Private/WebBrowserSingleton.cpp, строка 1207 · function

```
bool FWebBrowserSingleton::RegisterSchemeHandlerFactory(FString Scheme,FString Domain,IWebBrowserSchemeHandlerFactory * WebBrowserSchemeHandlerFactory)
```

AST · строки 1207–1217

```
1209 Ветка препроцессора — #if WITH_CEF3
1210   Если (bCEFInitialized)
1212     Вызывает SchemeHandlerFactories.AddSchemeHandlerFactory(MoveTemp(Scheme), MoveTemp(Domain), WebBrowserSchemeHandlerFactory)
1213     Возвращает true
1216 Возвращает false
```

<a id="sym-1602599"></a>

## FWebBrowserSingleton::UnregisterSchemeHandlerFactory

Source/Runtime/WebBrowser/Private/WebBrowserSingleton.cpp, строка 1219 · function

```
bool FWebBrowserSingleton::UnregisterSchemeHandlerFactory(IWebBrowserSchemeHandlerFactory * WebBrowserSchemeHandlerFactory)
```

AST · строки 1219–1229

```
1221 Ветка препроцессора — #if WITH_CEF3
1222   Если (bCEFInitialized)
1224     Вызывает SchemeHandlerFactories.RemoveSchemeHandlerFactory(WebBrowserSchemeHandlerFactory)
1225     Возвращает true
1228 Возвращает false
```

<a id="sym-1602600"></a>

## FWebBrowserSingleton::FWebBrowserSingleton

Source/Runtime/WebBrowser/Private/WebBrowserSingleton.h, строка 60 · prototype

```
FWebBrowserSingleton::FWebBrowserSingleton(const FWebBrowserInitSettings & WebBrowserInitSettings)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602579)

Комментарий исходника

```
Constructor.
```

<a id="sym-1602601"></a>

## FWebBrowserSingleton::~FWebBrowserSingleton

Source/Runtime/WebBrowser/Private/WebBrowserSingleton.h, строка 63 · prototype

```
FWebBrowserSingleton::~FWebBrowserSingleton()
```

[Разбор связанной реализации](symbols-1603.md#sym-1602582)

Комментарий исходника

```
Virtual destructor.
```

<a id="sym-1602602"></a>

## FWebBrowserSingleton::GetCurrentLocaleCode

Source/Runtime/WebBrowser/Private/WebBrowserSingleton.h, строка 70 · prototype

```
FString FWebBrowserSingleton::GetCurrentLocaleCode()
```

[Разбор связанной реализации](symbols-1603.md#sym-1602589)

Комментарий исходника

```
Gets the Current Locale Code in the format CEF expects

@return Locale code as either "xx" or "xx-YY"
```

<a id="sym-1602603"></a>

## FWebBrowserSingleton::IsShuttingDown

Source/Runtime/WebBrowser/Private/WebBrowserSingleton.h, строка 77 · prototype

```
bool FWebBrowserSingleton::IsShuttingDown() const
```

[Разбор связанной реализации](symbols-1603.md#sym-1602583)

<a id="sym-1602604"></a>

## FWebBrowserSingleton::ApplicationCacheDir

Source/Runtime/WebBrowser/Private/WebBrowserSingleton.h, строка 79 · prototype

```
FString FWebBrowserSingleton::ApplicationCacheDir() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1602605"></a>

## FWebBrowserSingleton::GetWebBrowserWindowFactory

Source/Runtime/WebBrowser/Private/WebBrowserSingleton.h, строка 81 · prototype

```
TSharedRef<IWebBrowserWindowFactory> FWebBrowserSingleton::GetWebBrowserWindowFactory() const
```

[Разбор связанной реализации](symbols-1603.md#sym-1602584)

<a id="sym-1602606"></a>

## FWebBrowserSingleton::CreateBrowserWindow

Source/Runtime/WebBrowser/Private/WebBrowserSingleton.h, строка 83 · prototype

```
TSharedPtr<IWebBrowserWindow> FWebBrowserSingleton::CreateBrowserWindow(TSharedPtr<FCEFWebBrowserWindow> & BrowserWindowParent,TSharedPtr<FWebBrowserWindowInfo> & BrowserWindowInfo)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602585)

<a id="sym-1602607"></a>

## FWebBrowserSingleton::CreateBrowserWindow

Source/Runtime/WebBrowser/Private/WebBrowserSingleton.h, строка 87 · prototype

```
TSharedPtr<IWebBrowserWindow> FWebBrowserSingleton::CreateBrowserWindow(const FCreateBrowserWindowSettings & Settings)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602586)

<a id="sym-1602608"></a>

## FWebBrowserSingleton::CreateNativeBrowserProxy

Source/Runtime/WebBrowser/Private/WebBrowserSingleton.h, строка 90 · prototype

```
TSharedPtr<IWebBrowserWindow> FWebBrowserSingleton::CreateNativeBrowserProxy()
```

[Разбор связанной реализации](symbols-1603.md#sym-1602587)

<a id="sym-1602609"></a>

## FWebBrowserSingleton::GetCookieManager

Source/Runtime/WebBrowser/Private/WebBrowserSingleton.h, строка 93 · function

```
TSharedPtr<IWebBrowserCookieManager> FWebBrowserSingleton::GetCookieManager() const
```

AST · строки 93–96

```
95 Возвращает DefaultCookieManager
```

<a id="sym-1602610"></a>

## FWebBrowserSingleton::GetCookieManager

Source/Runtime/WebBrowser/Private/WebBrowserSingleton.h, строка 98 · prototype

```
TSharedPtr<IWebBrowserCookieManager> FWebBrowserSingleton::GetCookieManager(TOptional<FString> ContextId) const
```

[Разбор связанной реализации](symbols-1603.md#sym-1602590)

<a id="sym-1602611"></a>

## FWebBrowserSingleton::RegisterContext

Source/Runtime/WebBrowser/Private/WebBrowserSingleton.h, строка 100 · prototype

```
bool FWebBrowserSingleton::RegisterContext(const FBrowserContextSettings & Settings)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602596)

<a id="sym-1602612"></a>

## FWebBrowserSingleton::UnregisterContext

Source/Runtime/WebBrowser/Private/WebBrowserSingleton.h, строка 102 · prototype

```
bool FWebBrowserSingleton::UnregisterContext(const FString & ContextId)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602597)

<a id="sym-1602613"></a>

## FWebBrowserSingleton::RegisterSchemeHandlerFactory

Source/Runtime/WebBrowser/Private/WebBrowserSingleton.h, строка 104 · prototype

```
bool FWebBrowserSingleton::RegisterSchemeHandlerFactory(FString Scheme,FString Domain,IWebBrowserSchemeHandlerFactory * WebBrowserSchemeHandlerFactory)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602598)

<a id="sym-1602614"></a>

## FWebBrowserSingleton::UnregisterSchemeHandlerFactory

Source/Runtime/WebBrowser/Private/WebBrowserSingleton.h, строка 106 · prototype

```
bool FWebBrowserSingleton::UnregisterSchemeHandlerFactory(IWebBrowserSchemeHandlerFactory * WebBrowserSchemeHandlerFactory)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602599)

<a id="sym-1602615"></a>

## FWebBrowserSingleton::IsDevToolsShortcutEnabled

Source/Runtime/WebBrowser/Private/WebBrowserSingleton.h, строка 108 · function

```
bool FWebBrowserSingleton::IsDevToolsShortcutEnabled()
```

AST · строки 108–111

```
110 Возвращает bDevToolsShortcutEnabled
```

<a id="sym-1602616"></a>

## FWebBrowserSingleton::SetDevToolsShortcutEnabled

Source/Runtime/WebBrowser/Private/WebBrowserSingleton.h, строка 113 · function

```
void FWebBrowserSingleton::SetDevToolsShortcutEnabled(bool Value)
```

Выполняет присваивание bDevToolsShortcutEnabled из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 113–116

```
115 Записывает в bDevToolsShortcutEnabled значение Value
```

<a id="sym-1602617"></a>

## FWebBrowserSingleton::SetJSBindingToLoweringEnabled

Source/Runtime/WebBrowser/Private/WebBrowserSingleton.h, строка 118 · function

```
void FWebBrowserSingleton::SetJSBindingToLoweringEnabled(bool bEnabled)
```

Выполняет присваивание bJSBindingsToLoweringEnabled из bEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 118–121

```
120 Записывает в bJSBindingsToLoweringEnabled значение bEnabled
```

<a id="sym-1602618"></a>

## FWebBrowserSingleton::ClearOldCacheFolders

Source/Runtime/WebBrowser/Private/WebBrowserSingleton.h, строка 123 · prototype

```
void FWebBrowserSingleton::ClearOldCacheFolders(const FString & CachePathRoot,const FString & CachePrefix)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602593)

<a id="sym-1602619"></a>

## FWebBrowserSingleton::SetDefaultMaterial

Source/Runtime/WebBrowser/Private/WebBrowserSingleton.h, строка 126 · function

```
void FWebBrowserSingleton::SetDefaultMaterial(UMaterialInterface * InDefaultMaterial)
```

AST · строки 126–131

```
128 Ветка препроцессора — #if WITH_ENGINE
129   Записывает в DefaultMaterial значение InDefaultMaterial
```

<a id="sym-1602620"></a>

## FWebBrowserSingleton::SetDefaultTranslucentMaterial

Source/Runtime/WebBrowser/Private/WebBrowserSingleton.h, строка 134 · function

```
void FWebBrowserSingleton::SetDefaultTranslucentMaterial(UMaterialInterface * InDefaultMaterial)
```

AST · строки 134–139

```
136 Ветка препроцессора — #if WITH_ENGINE
137   Записывает в DefaultTranslucentMaterial значение InDefaultMaterial
```

<a id="sym-1602621"></a>

## FWebBrowserSingleton::GetDefaultMaterial

Source/Runtime/WebBrowser/Private/WebBrowserSingleton.h, строка 142 · function

```
UMaterialInterface * FWebBrowserSingleton::GetDefaultMaterial()
```

AST · строки 142–149

```
144 Ветка препроцессора — #if WITH_ENGINE
145   Возвращает DefaultMaterial.Get()
146   Ветка препроцессора — #else
147     Возвращает nullptr
```

<a id="sym-1602622"></a>

## FWebBrowserSingleton::GetDefaultTranslucentMaterial

Source/Runtime/WebBrowser/Private/WebBrowserSingleton.h, строка 152 · function

```
UMaterialInterface * FWebBrowserSingleton::GetDefaultTranslucentMaterial()
```

AST · строки 152–159

```
154 Ветка препроцессора — #if WITH_ENGINE
155   Возвращает DefaultTranslucentMaterial.Get()
156   Ветка препроцессора — #else
157     Возвращает nullptr
```

<a id="sym-1602623"></a>

## FWebBrowserSingleton::Tick

Source/Runtime/WebBrowser/Private/WebBrowserSingleton.h, строка 164 · prototype

```
bool FWebBrowserSingleton::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602588)

<a id="sym-1602624"></a>

## FWebBrowserSingleton::URLRequestAllowsCredentials

Source/Runtime/WebBrowser/Private/WebBrowserSingleton.h, строка 168 · prototype

```
bool FWebBrowserSingleton::URLRequestAllowsCredentials(const FString & URL)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602591)

Комментарий исходника

```
Return true if this URL will support adding an Authorization header to it
```

<a id="sym-1602625"></a>

## FWebBrowserSingleton::GenerateWebCacheFolderName

Source/Runtime/WebBrowser/Private/WebBrowserSingleton.h, строка 181 · prototype

```
FString FWebBrowserSingleton::GenerateWebCacheFolderName(const FString & InputPath)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602592)

Комментарий исходника

```
Helper function to generate the CEF build unique name for the cache_path
```

<a id="sym-1602626"></a>

## FWebBrowserSingleton::WaitForTaskQueueFlush

Source/Runtime/WebBrowser/Private/WebBrowserSingleton.h, строка 183 · prototype

```
void FWebBrowserSingleton::WaitForTaskQueueFlush()
```

[Разбор связанной реализации](symbols-1603.md#sym-1602580)

Комментарий исходника

```
Helper function that blocks until the CEF task queue has processed a posted task, flushing the queue
```

<a id="sym-1602627"></a>

## FCefWebBrowserCookieManagerFactory::Create

Source/Runtime/WebBrowser/Private/WebBrowserSingleton.h, строка 229 · prototype

```
TSharedRef<IWebBrowserCookieManager> FCefWebBrowserCookieManagerFactory::Create(const CefRefPtr<CefCookieManager> & CookieManager)
```

[Разбор связанной реализации](symbols-1602.md#sym-1601684)

<a id="sym-1602628"></a>

## FWebBrowserViewport::GetSize

Source/Runtime/WebBrowser/Private/WebBrowserViewport.cpp, строка 13 · function

```
FIntPoint FWebBrowserViewport::GetSize() const
```

AST · строки 13–18

```
15 Возвращает (WebBrowserWindow->GetTexture(bIsPopup) != nullptr) ? FIntPoint(WebBrowserWindow->GetTexture(bIsPopup)->GetWidth(), WebBrowserWindow->GetTexture(bIsPopup)->GetHeight()) : FIntPoint()
```

<a id="sym-1602629"></a>

## FWebBrowserViewport::GetViewportRenderTargetTexture

Source/Runtime/WebBrowser/Private/WebBrowserViewport.cpp, строка 20 · function

```
FSlateShaderResource * FWebBrowserViewport::GetViewportRenderTargetTexture() const
```

Возвращает результат WebBrowserWindow->GetTexture с аргументами bIsPopup. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает WebBrowserWindow->GetTexture(bIsPopup)
```

<a id="sym-1602630"></a>

## FWebBrowserViewport::Tick

Source/Runtime/WebBrowser/Private/WebBrowserViewport.cpp, строка 25 · function

```
void FWebBrowserViewport::Tick(const FGeometry & AllottedGeometry,double InCurrentTime,float DeltaTime)
```

AST · строки 25–40

```
27 Если (!bIsPopup)
29   Объявляет — const float DPI = (WebBrowserWindow->GetParentWindow().IsValid() ? WebBrowserWindow->GetParentWindow()->GetNativeWindow()->GetDPIScaleFactor() : 1.0f);
30   Объявляет — const float DPIScale = AllottedGeometry.Scale / DPI;
31   Объявляет — FVector2D AbsoluteSize = AllottedGeometry.GetLocalSize() * DPIScale;
32   Вызывает WebBrowserWindow->SetViewportSize(AbsoluteSize.IntPoint(), AllottedGeometry.GetAbsolutePosition().IntPoint())
34   Ветка препроцессора — #if WITH_CEF3
36     Объявляет — TSharedPtr<FCEFWebBrowserWindow> CefWebBrowserWindow = StaticCastSharedPtr<FCEFWebBrowserWindow>(WebBrowserWindow);
37     Вызывает CefWebBrowserWindow->UpdateCachedGeometry(AllottedGeometry)
```

<a id="sym-1602631"></a>

## FWebBrowserViewport::RequiresVsync

Source/Runtime/WebBrowser/Private/WebBrowserViewport.cpp, строка 42 · function

```
bool FWebBrowserViewport::RequiresVsync() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 42–45

```
44 Возвращает false
```

<a id="sym-1602632"></a>

## FWebBrowserViewport::OnCursorQuery

Source/Runtime/WebBrowser/Private/WebBrowserViewport.cpp, строка 47 · function

```
FCursorReply FWebBrowserViewport::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent)
```

Возвращает результат WebBrowserWindow->OnCursorQuery с аргументами MyGeometry, CursorEvent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает WebBrowserWindow->OnCursorQuery(MyGeometry, CursorEvent)
```

<a id="sym-1602633"></a>

## FWebBrowserViewport::OnMouseButtonDown

Source/Runtime/WebBrowser/Private/WebBrowserViewport.cpp, строка 52 · function

```
FReply FWebBrowserViewport::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 52–67

```
55 Объявляет — FReply Reply = WebBrowserWindow->OnMouseButtonDown(MyGeometry, MouseEvent, bIsPopup);
56 Если (MouseEvent.GetPressedButtons().Num() == 1 && (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton || MouseEvent.GetEffectingButton() == EKeys::MiddleMouseButton || MouseEvent.GetEffectingButton() == EKeys::RightMouseButton))
59   Объявляет — const FWidgetPath* Path = MouseEvent.GetEventPath();
60   Если (Path->IsValid())
62     Объявляет — TSharedRef<SWidget> TopWidget = Path->Widgets.Last().Widget;
63     Возвращает Reply.CaptureMouse(TopWidget)
66 Возвращает Reply
```

<a id="sym-1602634"></a>

## FWebBrowserViewport::OnMouseButtonUp

Source/Runtime/WebBrowser/Private/WebBrowserViewport.cpp, строка 69 · function

```
FReply FWebBrowserViewport::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 69–78

```
72 Объявляет — FReply Reply = WebBrowserWindow->OnMouseButtonUp(MyGeometry, MouseEvent, bIsPopup);
73 Если (MouseEvent.GetPressedButtons().IsEmpty())
75   Возвращает Reply.ReleaseMouseCapture()
77 Возвращает Reply
```

<a id="sym-1602635"></a>

## FWebBrowserViewport::OnMouseEnter

Source/Runtime/WebBrowser/Private/WebBrowserViewport.cpp, строка 80 · function

```
void FWebBrowserViewport::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 80–82

```
81 Пустое тело функции.
```

<a id="sym-1602636"></a>

## FWebBrowserViewport::OnMouseLeave

Source/Runtime/WebBrowser/Private/WebBrowserViewport.cpp, строка 84 · function

```
void FWebBrowserViewport::OnMouseLeave(const FPointerEvent & MouseEvent)
```

Передаёт управление WebBrowserWindow->OnMouseLeave с аргументами MouseEvent. Сам вызов записан как отдельная инструкция.

AST · строки 84–87

```
86 Вызывает WebBrowserWindow->OnMouseLeave(MouseEvent)
```

<a id="sym-1602637"></a>

## FWebBrowserViewport::OnMouseMove

Source/Runtime/WebBrowser/Private/WebBrowserViewport.cpp, строка 89 · function

```
FReply FWebBrowserViewport::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат WebBrowserWindow->OnMouseMove с аргументами MyGeometry, MouseEvent, bIsPopup. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 89–92

```
91 Возвращает WebBrowserWindow->OnMouseMove(MyGeometry, MouseEvent, bIsPopup)
```

<a id="sym-1602638"></a>

## FWebBrowserViewport::OnMouseWheel

Source/Runtime/WebBrowser/Private/WebBrowserViewport.cpp, строка 94 · function

```
FReply FWebBrowserViewport::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат WebBrowserWindow->OnMouseWheel с аргументами MyGeometry, MouseEvent, bIsPopup. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–97

```
96 Возвращает WebBrowserWindow->OnMouseWheel(MyGeometry, MouseEvent, bIsPopup)
```

<a id="sym-1602639"></a>

## FWebBrowserViewport::OnTouchGesture

Source/Runtime/WebBrowser/Private/WebBrowserViewport.cpp, строка 99 · function

```
FReply FWebBrowserViewport::OnTouchGesture(const FGeometry & MyGeometry,const FPointerEvent & GestureEvent)
```

Возвращает результат WebBrowserWindow->OnTouchGesture с аргументами MyGeometry, GestureEvent, bIsPopup. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–102

```
101 Возвращает WebBrowserWindow->OnTouchGesture(MyGeometry, GestureEvent, bIsPopup)
```

<a id="sym-1602640"></a>

## FWebBrowserViewport::OnMouseButtonDoubleClick

Source/Runtime/WebBrowser/Private/WebBrowserViewport.cpp, строка 104 · function

```
FReply FWebBrowserViewport::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 104–108

```
106 Объявляет — FReply Reply = WebBrowserWindow->OnMouseButtonDoubleClick(InMyGeometry, InMouseEvent, bIsPopup);
107 Возвращает Reply
```

<a id="sym-1602641"></a>

## FWebBrowserViewport::OnKeyDown

Source/Runtime/WebBrowser/Private/WebBrowserViewport.cpp, строка 110 · function

```
FReply FWebBrowserViewport::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 110–113

```
112 Возвращает WebBrowserWindow->OnKeyDown(InKeyEvent) ? FReply::Handled() : FReply::Unhandled()
```

<a id="sym-1602642"></a>

## FWebBrowserViewport::OnKeyUp

Source/Runtime/WebBrowser/Private/WebBrowserViewport.cpp, строка 115 · function

```
FReply FWebBrowserViewport::OnKeyUp(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 115–118

```
117 Возвращает WebBrowserWindow->OnKeyUp(InKeyEvent) ? FReply::Handled() : FReply::Unhandled()
```

<a id="sym-1602643"></a>

## FWebBrowserViewport::OnKeyChar

Source/Runtime/WebBrowser/Private/WebBrowserViewport.cpp, строка 120 · function

```
FReply FWebBrowserViewport::OnKeyChar(const FGeometry & MyGeometry,const FCharacterEvent & InCharacterEvent)
```

AST · строки 120–123

```
122 Возвращает WebBrowserWindow->OnKeyChar(InCharacterEvent) ? FReply::Handled() : FReply::Unhandled()
```

<a id="sym-1602644"></a>

## FWebBrowserViewport::OnFocusReceived

Source/Runtime/WebBrowser/Private/WebBrowserViewport.cpp, строка 125 · function

```
FReply FWebBrowserViewport::OnFocusReceived(const FFocusEvent & InFocusEvent)
```

AST · строки 125–129

```
127 Вызывает WebBrowserWindow->OnFocus(true, bIsPopup)
128 Возвращает FReply::Handled()
```

<a id="sym-1602645"></a>

## FWebBrowserViewport::OnFocusLost

Source/Runtime/WebBrowser/Private/WebBrowserViewport.cpp, строка 131 · function

```
void FWebBrowserViewport::OnFocusLost(const FFocusEvent & InFocusEvent)
```

Передаёт управление WebBrowserWindow->OnFocus с аргументами false, bIsPopup. Сам вызов записан как отдельная инструкция.

AST · строки 131–134

```
133 Вызывает WebBrowserWindow->OnFocus(false, bIsPopup)
```

<a id="sym-1602646"></a>

## FWebJSParam::~FWebJSParam

Source/Runtime/WebBrowser/Private/WebJSFunction.cpp, строка 31 · function

```
THIRD_PARTY_INCLUDES_START PRAGMA_DISABLE_DEPRECATION_WARNINGS PRAGMA_ENABLE_DEPRECATION_WARNINGS THIRD_PARTY_INCLUDES_END FWebJSParam::~FWebJSParam()
```

AST · строки 31–51

```
34 Выбор ветви — switch (Tag)
36   Ветка PTYPE_STRING
37     Операция — delete StringValue
38     Выходит из ближайшего цикла или switch — break;
39   Ветка PTYPE_STRUCT
40     Операция — delete StructValue
41     Выходит из ближайшего цикла или switch — break;
42   Ветка PTYPE_ARRAY
43     Операция — delete ArrayValue
44     Выходит из ближайшего цикла или switch — break;
45   Ветка PTYPE_MAP
46     Операция — delete MapValue
47     Выходит из ближайшего цикла или switch — break;
48   Ветка default
49     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1602647"></a>

## FWebJSParam::FWebJSParam

Source/Runtime/WebBrowser/Private/WebJSFunction.cpp, строка 53 · function

```
FWebJSParam::FWebJSParam(const FWebJSParam & Other)
```

AST · строки 53–85

```
54 Инициализирует — : Tag(Other.Tag)
56 Выбор ветви — switch (Other.Tag)
58   Ветка PTYPE_BOOL
59     Записывает в BoolValue значение Other.BoolValue
60     Выходит из ближайшего цикла или switch — break;
61   Ветка PTYPE_DOUBLE
62     Записывает в DoubleValue значение Other.DoubleValue
63     Выходит из ближайшего цикла или switch — break;
64   Ветка PTYPE_INT
65     Записывает в IntValue значение Other.IntValue
66     Выходит из ближайшего цикла или switch — break;
67   Ветка PTYPE_STRING
68     Записывает в StringValue значение new FString(*Other.StringValue)
69     Выходит из ближайшего цикла или switch — break;
70   Ветка PTYPE_NULL
71     Выходит из ближайшего цикла или switch — break;
72   Ветка PTYPE_OBJECT
73     Записывает в ObjectValue значение Other.ObjectValue
74     Выходит из ближайшего цикла или switch — break;
75   Ветка PTYPE_STRUCT
76     Записывает в StructValue значение Other.StructValue->Clone()
77     Выходит из ближайшего цикла или switch — break;
78   Ветка PTYPE_ARRAY
79     Записывает в ArrayValue значение new TArray<FWebJSParam>(*Other.ArrayValue)
80     Выходит из ближайшего цикла или switch — break;
81   Ветка PTYPE_MAP
82     Записывает в MapValue значение new TMap<FString, FWebJSParam>(*Other.MapValue)
83     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1602648"></a>

## FWebJSParam::FWebJSParam

Source/Runtime/WebBrowser/Private/WebJSFunction.cpp, строка 87 · function

```
FWebJSParam::FWebJSParam(FWebJSParam && Other)
```

AST · строки 87–126

```
88 Инициализирует — : Tag(Other.Tag)
90 Выбор ветви — switch (Other.Tag)
92   Ветка PTYPE_BOOL
93     Записывает в BoolValue значение Other.BoolValue
94     Выходит из ближайшего цикла или switch — break;
95   Ветка PTYPE_DOUBLE
96     Записывает в DoubleValue значение Other.DoubleValue
97     Выходит из ближайшего цикла или switch — break;
98   Ветка PTYPE_INT
99     Записывает в IntValue значение Other.IntValue
100     Выходит из ближайшего цикла или switch — break;
101   Ветка PTYPE_STRING
102     Записывает в StringValue значение Other.StringValue
103     Записывает в Other.StringValue значение nullptr
104     Выходит из ближайшего цикла или switch — break;
105   Ветка PTYPE_NULL
106     Выходит из ближайшего цикла или switch — break;
107   Ветка PTYPE_OBJECT
108     Записывает в ObjectValue значение Other.ObjectValue
109     Записывает в Other.ObjectValue значение nullptr
110     Выходит из ближайшего цикла или switch — break;
111   Ветка PTYPE_STRUCT
112     Записывает в StructValue значение Other.StructValue
113     Записывает в Other.StructValue значение nullptr
114     Выходит из ближайшего цикла или switch — break;
115   Ветка PTYPE_ARRAY
116     Записывает в ArrayValue значение Other.ArrayValue
117     Записывает в Other.ArrayValue значение nullptr
118     Выходит из ближайшего цикла или switch — break;
119   Ветка PTYPE_MAP
120     Записывает в MapValue значение Other.MapValue
121     Записывает в Other.MapValue значение nullptr
122     Выходит из ближайшего цикла или switch — break;
125 Записывает в Other.Tag значение PTYPE_NULL
```

<a id="sym-1602649"></a>

## FWebJSCallbackBase::Invoke

Source/Runtime/WebBrowser/Private/WebJSFunction.cpp, строка 128 · function

```
void FWebJSCallbackBase::Invoke(int32 ArgCount,FWebJSParam Arguments[],bool bIsError) const
```

AST · строки 128–135

```
130 Объявляет — TSharedPtr<FWebJSScripting> Scripting = ScriptingPtr.Pin();
131 Если (Scripting.IsValid())
133   Вызывает Scripting->InvokeJSFunction(CallbackId, ArgCount, Arguments, bIsError)
```

<a id="sym-1602650"></a>

## FWebJSScripting::FWebJSScripting

Source/Runtime/WebBrowser/Private/WebJSScripting.h, строка 19 · function

```
FWebJSScripting::FWebJSScripting(bool bInJSBindingToLoweringEnabled)
```

AST · строки 19–22

```
20 Инициализирует — : BaseGuid(FGuid::NewGuid()) , bJSBindingToLoweringEnabled(bInJSBindingToLoweringEnabled)
22 Пустое тело функции.
```

<a id="sym-1602651"></a>

## FWebJSScripting::BindUObject

Source/Runtime/WebBrowser/Private/WebJSScripting.h, строка 24 · prototype

```
void FWebJSScripting::BindUObject(const FString & Name,UObject * Object,bool bIsPermanent=true)
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602652"></a>

## FWebJSScripting::UnbindUObject

Source/Runtime/WebBrowser/Private/WebJSScripting.h, строка 25 · prototype

```
void FWebJSScripting::UnbindUObject(const FString & Name,UObject * Object=nullptr,bool bIsPermanent=true)
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602653"></a>

## FWebJSScripting::InvokeJSFunction

Source/Runtime/WebBrowser/Private/WebJSScripting.h, строка 28 · prototype

```
void FWebJSScripting::InvokeJSFunction(FGuid FunctionId,int32 ArgCount,FWebJSParam Arguments[],bool bIsError=false)
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602654"></a>

## FWebJSScripting::InvokeJSErrorResult

Source/Runtime/WebBrowser/Private/WebJSScripting.h, строка 29 · prototype

```
void FWebJSScripting::InvokeJSErrorResult(FGuid FunctionId,const FString & Error)
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602655"></a>

## FWebJSScripting::GetBindingName

Source/Runtime/WebBrowser/Private/WebJSScripting.h, строка 31 · function

```
FString FWebJSScripting::GetBindingName(const FString & Name,UObject * Object) const
```

AST · строки 31–34

```
33 Возвращает bJSBindingToLoweringEnabled ? Name.ToLower() : Name
```

<a id="sym-1602656"></a>

## FWebJSScripting::GetBindingName

Source/Runtime/WebBrowser/Private/WebJSScripting.h, строка 36 · function

```
FString FWebJSScripting::GetBindingName(const FFieldVariant & Property) const
```

AST · строки 36–39

```
38 Возвращает bJSBindingToLoweringEnabled ? Property.GetName().ToLower() : Property.GetName()
```

<a id="sym-1602657"></a>

## FWebJSScripting::AddReferencedObjects

Source/Runtime/WebBrowser/Private/WebJSScripting.h, строка 44 · function

```
void FWebJSScripting::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 44–51

```
47 Перебор — for (auto& Binding : BoundObjects)
49   Вызывает Collector.AddReferencedObject(Binding.Key)
```

<a id="sym-1602658"></a>

## FWebJSScripting::GetReferencerName

Source/Runtime/WebBrowser/Private/WebJSScripting.h, строка 52 · function

```
FString FWebJSScripting::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FWebJSScripting". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–55

```
54 Возвращает TEXT("FWebJSScripting")
```

<a id="sym-1602659"></a>

## FWebJSScripting::PtrToGuid

Source/Runtime/WebBrowser/Private/WebJSScripting.h, строка 61 · function

```
FGuid FWebJSScripting::PtrToGuid(UObject * Ptr)
```

AST · строки 61–78

```
63 Объявляет — FGuid Guid = BaseGuid;
64 Если (Ptr == nullptr)
66   Вызывает Guid.Invalidate()
68 Иначе
70   Объявляет — UPTRINT IntPtr = reinterpret_cast<UPTRINT>(Ptr);
71   Если (sizeof(UPTRINT) > 4)
73     Обновляет Guid[0] операцией ^= с (static_cast<uint64>(IntPtr) >> 32)
75   Обновляет Guid[1] операцией ^= с IntPtr & 0xFFFFFFFF
77 Возвращает Guid
```

<a id="sym-1602660"></a>

## FWebJSScripting::GuidToPtr

Source/Runtime/WebBrowser/Private/WebJSScripting.h, строка 81 · function

```
UObject * FWebJSScripting::GuidToPtr(const FGuid & Guid)
```

AST · строки 81–99

```
83 Объявляет — UPTRINT IntPtr = 0;
84 Если (sizeof(UPTRINT) > 4)
86   Записывает в IntPtr значение static_cast<UPTRINT>(static_cast<uint64>(Guid[0] ^ BaseGuid[0]) << 32)
88 Обновляет IntPtr операцией |= с (Guid[1] ^ BaseGuid[1]) & 0xFFFFFFFF
90 Объявляет — UObject* Result = reinterpret_cast<UObject*>(IntPtr);
91 Если (BoundObjects.Contains(Result))
93   Возвращает Result
95 Иначе
97   Возвращает nullptr
```

<a id="sym-1602661"></a>

## FWebJSScripting::RetainBinding

Source/Runtime/WebBrowser/Private/WebJSScripting.h, строка 101 · function

```
void FWebJSScripting::RetainBinding(UObject * Object)
```

AST · строки 101–114

```
103 Если (BoundObjects.Contains(Object))
105   Если (!BoundObjects[Object].bIsPermanent)
107     Операция — BoundObjects[Object].Refcount++
110 Иначе
112   Вызывает BoundObjects.Add(Object, {false, 1})
```

<a id="sym-1602662"></a>

## FWebJSScripting::ReleaseBinding

Source/Runtime/WebBrowser/Private/WebJSScripting.h, строка 116 · function

```
void FWebJSScripting::ReleaseBinding(UObject * Object)
```

AST · строки 116–130

```
118 Если (BoundObjects.Contains(Object))
120   Объявляет — ObjectBinding& Binding = BoundObjects[Object];
121   Если (!Binding.bIsPermanent)
123     Операция — Binding.Refcount--
124     Если (Binding.Refcount <= 0)
126       Вызывает BoundObjects.Remove(Object)
```

<a id="sym-1602663"></a>

## IWebBrowserAdapter::GetName

Source/Runtime/WebBrowser/Public/IWebBrowserAdapter.h, строка 11 · prototype

```
FString IWebBrowserAdapter::GetName() const
```

Явное объявление · строки 11–11

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602664"></a>

## IWebBrowserAdapter::IsPermanent

Source/Runtime/WebBrowser/Public/IWebBrowserAdapter.h, строка 13 · prototype

```
bool IWebBrowserAdapter::IsPermanent() const
```

Явное объявление · строки 13–13

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602665"></a>

## IWebBrowserAdapter::ConnectTo

Source/Runtime/WebBrowser/Public/IWebBrowserAdapter.h, строка 15 · prototype

```
void IWebBrowserAdapter::ConnectTo(const TSharedRef<IWebBrowserWindow> & BrowserWindow)
```

Явное объявление · строки 15–15

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602666"></a>

## IWebBrowserAdapter::DisconnectFrom

Source/Runtime/WebBrowser/Public/IWebBrowserAdapter.h, строка 17 · prototype

```
void IWebBrowserAdapter::DisconnectFrom(const TSharedRef<IWebBrowserWindow> & BrowserWindow)
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602667"></a>

## FWebBrowserAdapterFactory::Create

Source/Runtime/WebBrowser/Public/IWebBrowserAdapter.h, строка 25 · prototype

```
TSharedRef<IWebBrowserAdapter> FWebBrowserAdapterFactory::Create(const FString & Name,UObject * JSBridge,bool IsPermanent)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602550)

<a id="sym-1602668"></a>

## FWebBrowserAdapterFactory::Create

Source/Runtime/WebBrowser/Public/IWebBrowserAdapter.h, строка 27 · prototype

```
TSharedRef<IWebBrowserAdapter> FWebBrowserAdapterFactory::Create(const FString & Name,UObject * JSBridge,bool IsPermanent,const FString & ConnectScriptText,const FString & DisconnectScriptText)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602551)

<a id="sym-1602669"></a>

## IWebBrowserCookieManager::SetCookie

Source/Runtime/WebBrowser/Public/IWebBrowserCookieManager.h, строка 55 · prototype

```
void IWebBrowserCookieManager::SetCookie(const FString & URL,const FCookie & Cookie,TFunction<void (bool)> Completed=nullptr)
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602670"></a>

## IWebBrowserCookieManager::DeleteCookies

Source/Runtime/WebBrowser/Public/IWebBrowserCookieManager.h, строка 67 · prototype

```
void IWebBrowserCookieManager::DeleteCookies(const FString & URL=TEXT (""),const FString & CookieName=TEXT (""),TFunction<void (int)> Completed=nullptr)
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602671"></a>

## IWebBrowserDialog::~IWebBrowserDialog

Source/Runtime/WebBrowser/Public/IWebBrowserDialog.h, строка 45 · prototype

```
IWebBrowserDialog::~IWebBrowserDialog()
```

Явное объявление · строки 45–45

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1602672"></a>

## IWebBrowserDialog::GetType

Source/Runtime/WebBrowser/Public/IWebBrowserDialog.h, строка 51 · prototype

```
EWebBrowserDialogType IWebBrowserDialog::GetType()
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602673"></a>

## IWebBrowserDialog::Continue

Source/Runtime/WebBrowser/Public/IWebBrowserDialog.h, строка 60 · prototype

```
void IWebBrowserDialog::Continue(bool Success=true,const FText & UserResponse=FText::GetEmpty ())
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602674"></a>

## IWebBrowserDialog::GetMessageText

Source/Runtime/WebBrowser/Public/IWebBrowserDialog.h, строка 66 · prototype

```
const FText & IWebBrowserDialog::GetMessageText()
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602675"></a>

## IWebBrowserDialog::GetDefaultPrompt

Source/Runtime/WebBrowser/Public/IWebBrowserDialog.h, строка 72 · prototype

```
const FText & IWebBrowserDialog::GetDefaultPrompt()
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602676"></a>

## IWebBrowserDialog::IsReload

Source/Runtime/WebBrowser/Public/IWebBrowserDialog.h, строка 78 · prototype

```
bool IWebBrowserDialog::IsReload()
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602677"></a>

## IWebBrowserPopupFeatures::~IWebBrowserPopupFeatures

Source/Runtime/WebBrowser/Public/IWebBrowserPopupFeatures.h, строка 10 · prototype

```
IWebBrowserPopupFeatures::~IWebBrowserPopupFeatures()
```

Явное объявление · строки 10–10

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1602678"></a>

## IWebBrowserPopupFeatures::GetX

Source/Runtime/WebBrowser/Public/IWebBrowserPopupFeatures.h, строка 12 · prototype

```
int IWebBrowserPopupFeatures::GetX() const
```

Явное объявление · строки 12–12

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602679"></a>

## IWebBrowserPopupFeatures::IsXSet

Source/Runtime/WebBrowser/Public/IWebBrowserPopupFeatures.h, строка 13 · prototype

```
bool IWebBrowserPopupFeatures::IsXSet() const
```

Явное объявление · строки 13–13

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602680"></a>

## IWebBrowserPopupFeatures::GetY

Source/Runtime/WebBrowser/Public/IWebBrowserPopupFeatures.h, строка 14 · prototype

```
int IWebBrowserPopupFeatures::GetY() const
```

Явное объявление · строки 14–14

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602681"></a>

## IWebBrowserPopupFeatures::IsYSet

Source/Runtime/WebBrowser/Public/IWebBrowserPopupFeatures.h, строка 15 · prototype

```
bool IWebBrowserPopupFeatures::IsYSet() const
```

Явное объявление · строки 15–15

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602682"></a>

## IWebBrowserPopupFeatures::GetWidth

Source/Runtime/WebBrowser/Public/IWebBrowserPopupFeatures.h, строка 16 · prototype

```
int IWebBrowserPopupFeatures::GetWidth() const
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602683"></a>

## IWebBrowserPopupFeatures::IsWidthSet

Source/Runtime/WebBrowser/Public/IWebBrowserPopupFeatures.h, строка 17 · prototype

```
bool IWebBrowserPopupFeatures::IsWidthSet() const
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602684"></a>

## IWebBrowserPopupFeatures::GetHeight

Source/Runtime/WebBrowser/Public/IWebBrowserPopupFeatures.h, строка 18 · prototype

```
int IWebBrowserPopupFeatures::GetHeight() const
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602685"></a>

## IWebBrowserPopupFeatures::IsHeightSet

Source/Runtime/WebBrowser/Public/IWebBrowserPopupFeatures.h, строка 19 · prototype

```
bool IWebBrowserPopupFeatures::IsHeightSet() const
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602686"></a>

## IWebBrowserPopupFeatures::IsMenuBarVisible

Source/Runtime/WebBrowser/Public/IWebBrowserPopupFeatures.h, строка 20 · prototype

```
bool IWebBrowserPopupFeatures::IsMenuBarVisible() const
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602687"></a>

## IWebBrowserPopupFeatures::IsStatusBarVisible

Source/Runtime/WebBrowser/Public/IWebBrowserPopupFeatures.h, строка 21 · prototype

```
bool IWebBrowserPopupFeatures::IsStatusBarVisible() const
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602688"></a>

## IWebBrowserPopupFeatures::IsToolBarVisible

Source/Runtime/WebBrowser/Public/IWebBrowserPopupFeatures.h, строка 22 · prototype

```
bool IWebBrowserPopupFeatures::IsToolBarVisible() const
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602689"></a>

## IWebBrowserPopupFeatures::IsLocationBarVisible

Source/Runtime/WebBrowser/Public/IWebBrowserPopupFeatures.h, строка 23 · prototype

```
bool IWebBrowserPopupFeatures::IsLocationBarVisible() const
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602690"></a>

## IWebBrowserPopupFeatures::IsScrollbarsVisible

Source/Runtime/WebBrowser/Public/IWebBrowserPopupFeatures.h, строка 24 · prototype

```
bool IWebBrowserPopupFeatures::IsScrollbarsVisible() const
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602691"></a>

## IWebBrowserPopupFeatures::IsResizable

Source/Runtime/WebBrowser/Public/IWebBrowserPopupFeatures.h, строка 25 · prototype

```
bool IWebBrowserPopupFeatures::IsResizable() const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602692"></a>

## IWebBrowserPopupFeatures::IsFullscreen

Source/Runtime/WebBrowser/Public/IWebBrowserPopupFeatures.h, строка 26 · prototype

```
bool IWebBrowserPopupFeatures::IsFullscreen() const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602693"></a>

## IWebBrowserPopupFeatures::IsDialog

Source/Runtime/WebBrowser/Public/IWebBrowserPopupFeatures.h, строка 27 · prototype

```
bool IWebBrowserPopupFeatures::IsDialog() const
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602694"></a>

## IWebBrowserPopupFeatures::GetAdditionalFeatures

Source/Runtime/WebBrowser/Public/IWebBrowserPopupFeatures.h, строка 28 · prototype

```
TArray<FString> IWebBrowserPopupFeatures::GetAdditionalFeatures() const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602695"></a>

## DECLARE_DELEGATE_FourParams

Source/Runtime/WebBrowser/Public/IWebBrowserResourceLoader.h, строка 8 · prototype

```
DECLARE_DELEGATE_FourParams(FOnBeforeContextResourceLoadDelegate,FString,FString,FContextRequestHeaders &,const bool)
```

Явное объявление · строки 8–8

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnBeforeContextResourceLoadDelegate,FString,FString,FContextRequestHeaders &,const bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:75  UE_PRIVATE_DECLARE_DELEGATE( DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-1602696"></a>

## IWebBrowserSchemeHandler::IHeaders::SetMimeType

Source/Runtime/WebBrowser/Public/IWebBrowserSchemeHandler.h, строка 23 · prototype

```
void IWebBrowserSchemeHandler::IHeaders::SetMimeType(const TCHAR * MimeType)
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602697"></a>

## IWebBrowserSchemeHandler::IHeaders::SetStatusCode

Source/Runtime/WebBrowser/Public/IWebBrowserSchemeHandler.h, строка 29 · prototype

```
void IWebBrowserSchemeHandler::IHeaders::SetStatusCode(int32 StatusCode)
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602698"></a>

## IWebBrowserSchemeHandler::IHeaders::SetContentLength

Source/Runtime/WebBrowser/Public/IWebBrowserSchemeHandler.h, строка 35 · prototype

```
void IWebBrowserSchemeHandler::IHeaders::SetContentLength(int32 ContentLength)
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602699"></a>

## IWebBrowserSchemeHandler::IHeaders::SetRedirect

Source/Runtime/WebBrowser/Public/IWebBrowserSchemeHandler.h, строка 41 · prototype

```
void IWebBrowserSchemeHandler::IHeaders::SetRedirect(const TCHAR * Url)
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602700"></a>

## IWebBrowserSchemeHandler::IHeaders::SetHeader

Source/Runtime/WebBrowser/Public/IWebBrowserSchemeHandler.h, строка 48 · prototype

```
void IWebBrowserSchemeHandler::IHeaders::SetHeader(const TCHAR * Key,const TCHAR * Value)
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602701"></a>

## IWebBrowserSchemeHandler::~IWebBrowserSchemeHandler

Source/Runtime/WebBrowser/Public/IWebBrowserSchemeHandler.h, строка 52 · prototype

```
IWebBrowserSchemeHandler::~IWebBrowserSchemeHandler()
```

Явное объявление · строки 52–52

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1602702"></a>

## IWebBrowserSchemeHandler::ProcessRequest

Source/Runtime/WebBrowser/Public/IWebBrowserSchemeHandler.h, строка 62 · prototype

```
bool IWebBrowserSchemeHandler::ProcessRequest(const FString & Verb,const FString & Url,const FSimpleDelegate & OnHeadersReady)
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602703"></a>

## IWebBrowserSchemeHandler::GetResponseHeaders

Source/Runtime/WebBrowser/Public/IWebBrowserSchemeHandler.h, строка 68 · prototype

```
void IWebBrowserSchemeHandler::GetResponseHeaders(IHeaders & OutHeaders)
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602704"></a>

## IWebBrowserSchemeHandler::ReadResponse

Source/Runtime/WebBrowser/Public/IWebBrowserSchemeHandler.h, строка 80 · prototype

```
bool IWebBrowserSchemeHandler::ReadResponse(uint8 * OutBytes,int32 BytesToRead,int32 & BytesRead,const FSimpleDelegate & OnMoreDataReady)
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602705"></a>

## IWebBrowserSchemeHandler::Cancel

Source/Runtime/WebBrowser/Public/IWebBrowserSchemeHandler.h, строка 85 · prototype

```
void IWebBrowserSchemeHandler::Cancel()
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602706"></a>

## IWebBrowserSchemeHandlerFactory::~IWebBrowserSchemeHandlerFactory

Source/Runtime/WebBrowser/Public/IWebBrowserSchemeHandler.h, строка 94 · prototype

```
IWebBrowserSchemeHandlerFactory::~IWebBrowserSchemeHandlerFactory()
```

Явное объявление · строки 94–94

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1602707"></a>

## IWebBrowserSchemeHandlerFactory::Create

Source/Runtime/WebBrowser/Public/IWebBrowserSchemeHandler.h, строка 101 · prototype

```
TUniquePtr<IWebBrowserSchemeHandler> IWebBrowserSchemeHandlerFactory::Create(FString Verb,FString Url)
```

Явное объявление · строки 101–101

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602708"></a>

## IWebBrowserWindowFactory::Create

Source/Runtime/WebBrowser/Public/IWebBrowserSingleton.h, строка 19 · prototype

```
TSharedPtr<IWebBrowserWindow> IWebBrowserWindowFactory::Create(TSharedPtr<FCEFWebBrowserWindow> & BrowserWindowParent,TSharedPtr<FWebBrowserWindowInfo> & BrowserWindowInfo)
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602709"></a>

## IWebBrowserWindowFactory::Create

Source/Runtime/WebBrowser/Public/IWebBrowserSingleton.h, строка 23 · prototype

```
TSharedPtr<IWebBrowserWindow> IWebBrowserWindowFactory::Create(void * OSWindowHandle,FString InitialURL,bool bUseTransparency,bool bThumbMouseButtonNavigation,bool InterceptLoadRequests=true,TOptional<FString> ContentsToLoad=TOptional<FString> (),TOptional<FString> UserAgentApplication=TOptional<FString> (),bool ShowErrorMessage=true,FColor BackgroundColor=FColor (255,255,255,255),bool bMobileJSReturnInDict=true)
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602710"></a>

## FBrowserContextSettings::FBrowserContextSettings

Source/Runtime/WebBrowser/Public/IWebBrowserSingleton.h, строка 38 · function

```
FBrowserContextSettings::FBrowserContextSettings(const FString & InId)
```

AST · строки 38–45

```
39 Инициализирует — : Id(InId) , AcceptLanguageList() , CookieStorageLocation() , bPersistSessionCookies(false) , bIgnoreCertificateErrors(false) , bEnableNetSecurityExpiration(true)
45 Пустое тело функции.
```

<a id="sym-1602711"></a>

## IWebBrowserSingleton::~IWebBrowserSingleton

Source/Runtime/WebBrowser/Public/IWebBrowserSingleton.h, строка 85 · prototype

```
IWebBrowserSingleton::~IWebBrowserSingleton()
```

Явное объявление · строки 85–85

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1602712"></a>

## IWebBrowserSingleton::IsShuttingDown

Source/Runtime/WebBrowser/Public/IWebBrowserSingleton.h, строка 88 · prototype

```
bool IWebBrowserSingleton::IsShuttingDown() const
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602713"></a>

## IWebBrowserSingleton::GetWebBrowserWindowFactory

Source/Runtime/WebBrowser/Public/IWebBrowserSingleton.h, строка 91 · prototype

```
TSharedRef<IWebBrowserWindowFactory> IWebBrowserSingleton::GetWebBrowserWindowFactory() const
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602714"></a>

## IWebBrowserSingleton::CreateBrowserWindow

Source/Runtime/WebBrowser/Public/IWebBrowserSingleton.h, строка 101 · prototype

```
TSharedPtr<IWebBrowserWindow> IWebBrowserSingleton::CreateBrowserWindow(TSharedPtr<FCEFWebBrowserWindow> & BrowserWindowParent,TSharedPtr<FWebBrowserWindowInfo> & BrowserWindowInfo)
```

Явное объявление · строки 101–101

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602715"></a>

## IWebBrowserSingleton::CreateBrowserWindow

Source/Runtime/WebBrowser/Public/IWebBrowserSingleton.h, строка 112 · prototype

```
TSharedPtr<IWebBrowserWindow> IWebBrowserSingleton::CreateBrowserWindow(const FCreateBrowserWindowSettings & Settings)
```

Явное объявление · строки 112–112

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602716"></a>

## IWebBrowserSingleton::CreateNativeBrowserProxy

Source/Runtime/WebBrowser/Public/IWebBrowserSingleton.h, строка 115 · prototype

```
TSharedPtr<IWebBrowserWindow> IWebBrowserSingleton::CreateNativeBrowserProxy()
```

Явное объявление · строки 115–115

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602717"></a>

## IWebBrowserSingleton::GetCookieManager

Source/Runtime/WebBrowser/Public/IWebBrowserSingleton.h, строка 118 · prototype

```
TSharedPtr<class IWebBrowserCookieManager> IWebBrowserSingleton::GetCookieManager() const
```

Явное объявление · строки 118–118

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602718"></a>

## IWebBrowserSingleton::GetCookieManager

Source/Runtime/WebBrowser/Public/IWebBrowserSingleton.h, строка 120 · prototype

```
TSharedPtr<class IWebBrowserCookieManager> IWebBrowserSingleton::GetCookieManager(TOptional<FString> ContextId) const
```

Явное объявление · строки 120–120

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602719"></a>

## IWebBrowserSingleton::RegisterContext

Source/Runtime/WebBrowser/Public/IWebBrowserSingleton.h, строка 122 · prototype

```
bool IWebBrowserSingleton::RegisterContext(const FBrowserContextSettings & Settings)
```

Явное объявление · строки 122–122

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602720"></a>

## IWebBrowserSingleton::UnregisterContext

Source/Runtime/WebBrowser/Public/IWebBrowserSingleton.h, строка 124 · prototype

```
bool IWebBrowserSingleton::UnregisterContext(const FString & ContextId)
```

Явное объявление · строки 124–124

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602721"></a>

## IWebBrowserSingleton::ApplicationCacheDir

Source/Runtime/WebBrowser/Public/IWebBrowserSingleton.h, строка 127 · prototype

```
FString IWebBrowserSingleton::ApplicationCacheDir() const
```

Явное объявление · строки 127–127

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602722"></a>

## IWebBrowserSingleton::RegisterSchemeHandlerFactory

Source/Runtime/WebBrowser/Public/IWebBrowserSingleton.h, строка 135 · prototype

```
bool IWebBrowserSingleton::RegisterSchemeHandlerFactory(FString Scheme,FString Domain,IWebBrowserSchemeHandlerFactory * WebBrowserSchemeHandlerFactory)
```

Явное объявление · строки 135–135

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602723"></a>

## IWebBrowserSingleton::UnregisterSchemeHandlerFactory

Source/Runtime/WebBrowser/Public/IWebBrowserSingleton.h, строка 141 · prototype

```
bool IWebBrowserSingleton::UnregisterSchemeHandlerFactory(IWebBrowserSchemeHandlerFactory * WebBrowserSchemeHandlerFactory)
```

Явное объявление · строки 141–141

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602724"></a>

## IWebBrowserSingleton::SetDevToolsShortcutEnabled

Source/Runtime/WebBrowser/Public/IWebBrowserSingleton.h, строка 151 · prototype

```
void IWebBrowserSingleton::SetDevToolsShortcutEnabled(bool Value)
```

Явное объявление · строки 151–151

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602725"></a>

## IWebBrowserSingleton::IsDevToolsShortcutEnabled

Source/Runtime/WebBrowser/Public/IWebBrowserSingleton.h, строка 161 · prototype

```
bool IWebBrowserSingleton::IsDevToolsShortcutEnabled()
```

Явное объявление · строки 161–161

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602726"></a>

## IWebBrowserSingleton::SetJSBindingToLoweringEnabled

Source/Runtime/WebBrowser/Public/IWebBrowserSingleton.h, строка 175 · prototype

```
void IWebBrowserSingleton::SetJSBindingToLoweringEnabled(bool bEnabled)
```

Явное объявление · строки 175–175

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602727"></a>

## IWebBrowserSingleton::ClearOldCacheFolders

Source/Runtime/WebBrowser/Public/IWebBrowserSingleton.h, строка 185 · prototype

```
void IWebBrowserSingleton::ClearOldCacheFolders(const FString & CachePathRoot,const FString & CachePrefix)
```

Явное объявление · строки 185–185

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602728"></a>

## IWebBrowserSingleton::SetDefaultMaterial

Source/Runtime/WebBrowser/Public/IWebBrowserSingleton.h, строка 189 · prototype

```
void IWebBrowserSingleton::SetDefaultMaterial(UMaterialInterface * InDefaultMaterial)
```

Явное объявление · строки 189–189

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602729"></a>

## IWebBrowserSingleton::SetDefaultTranslucentMaterial

Source/Runtime/WebBrowser/Public/IWebBrowserSingleton.h, строка 191 · prototype

```
void IWebBrowserSingleton::SetDefaultTranslucentMaterial(UMaterialInterface * InDefaultMaterial)
```

Явное объявление · строки 191–191

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602730"></a>

## IWebBrowserSingleton::GetDefaultMaterial

Source/Runtime/WebBrowser/Public/IWebBrowserSingleton.h, строка 194 · prototype

```
UMaterialInterface * IWebBrowserSingleton::GetDefaultMaterial()
```

Явное объявление · строки 194–194

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602731"></a>

## IWebBrowserSingleton::GetDefaultTranslucentMaterial

Source/Runtime/WebBrowser/Public/IWebBrowserSingleton.h, строка 196 · prototype

```
UMaterialInterface * IWebBrowserSingleton::GetDefaultTranslucentMaterial()
```

Явное объявление · строки 196–196

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602732"></a>

## IWebBrowserWindow::LoadURL

Source/Runtime/WebBrowser/Public/IWebBrowserWindow.h, строка 94 · prototype

```
void IWebBrowserWindow::LoadURL(FString NewURL)
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602733"></a>

## IWebBrowserWindow::LoadString

Source/Runtime/WebBrowser/Public/IWebBrowserWindow.h, строка 102 · prototype

```
void IWebBrowserWindow::LoadString(FString Contents,FString DummyURL)
```

Явное объявление · строки 102–102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602734"></a>

## IWebBrowserWindow::SetViewportSize

Source/Runtime/WebBrowser/Public/IWebBrowserWindow.h, строка 109 · prototype

```
void IWebBrowserWindow::SetViewportSize(FIntPoint WindowSize,FIntPoint WindowPos=FIntPoint::NoneValue)
```

Явное объявление · строки 109–109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602735"></a>

## IWebBrowserWindow::GetViewportSize

Source/Runtime/WebBrowser/Public/IWebBrowserWindow.h, строка 116 · prototype

```
FIntPoint IWebBrowserWindow::GetViewportSize() const
```

Явное объявление · строки 116–116

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602736"></a>

## IWebBrowserWindow::GetTexture

Source/Runtime/WebBrowser/Public/IWebBrowserWindow.h, строка 124 · prototype

```
FSlateShaderResource * IWebBrowserWindow::GetTexture(bool bIsPopup=false)
```

Явное объявление · строки 124–124

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602737"></a>

## IWebBrowserWindow::IsValid

Source/Runtime/WebBrowser/Public/IWebBrowserWindow.h, строка 129 · prototype

```
bool IWebBrowserWindow::IsValid() const
```

Явное объявление · строки 129–129

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602738"></a>

## IWebBrowserWindow::IsInitialized

Source/Runtime/WebBrowser/Public/IWebBrowserWindow.h, строка 134 · prototype

```
bool IWebBrowserWindow::IsInitialized() const
```

Явное объявление · строки 134–134

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602739"></a>

## IWebBrowserWindow::IsClosing

Source/Runtime/WebBrowser/Public/IWebBrowserWindow.h, строка 139 · prototype

```
bool IWebBrowserWindow::IsClosing() const
```

Явное объявление · строки 139–139

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602740"></a>

## IWebBrowserWindow::GetDocumentLoadingState

Source/Runtime/WebBrowser/Public/IWebBrowserWindow.h, строка 142 · prototype

```
EWebBrowserDocumentState IWebBrowserWindow::GetDocumentLoadingState() const
```

Явное объявление · строки 142–142

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602741"></a>

## IWebBrowserWindow::GetTitle

Source/Runtime/WebBrowser/Public/IWebBrowserWindow.h, строка 147 · prototype

```
FString IWebBrowserWindow::GetTitle() const
```

Явное объявление · строки 147–147

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602742"></a>

## IWebBrowserWindow::GetUrl

Source/Runtime/WebBrowser/Public/IWebBrowserWindow.h, строка 154 · prototype

```
FString IWebBrowserWindow::GetUrl() const
```

Явное объявление · строки 154–154

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602743"></a>

## IWebBrowserWindow::GetSource

Source/Runtime/WebBrowser/Public/IWebBrowserWindow.h, строка 163 · prototype

```
void IWebBrowserWindow::GetSource(TFunction<void (const FString &)> Callback) const
```

Явное объявление · строки 163–163

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602744"></a>

## IWebBrowserWindow::OnKeyDown

Source/Runtime/WebBrowser/Public/IWebBrowserWindow.h, строка 170 · prototype

```
bool IWebBrowserWindow::OnKeyDown(const FKeyEvent & InKeyEvent)
```

Явное объявление · строки 170–170

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602745"></a>

## IWebBrowserWindow::OnKeyUp

Source/Runtime/WebBrowser/Public/IWebBrowserWindow.h, строка 177 · prototype

```
bool IWebBrowserWindow::OnKeyUp(const FKeyEvent & InKeyEvent)
```

Явное объявление · строки 177–177

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602746"></a>

## IWebBrowserWindow::OnKeyChar

Source/Runtime/WebBrowser/Public/IWebBrowserWindow.h, строка 184 · prototype

```
bool IWebBrowserWindow::OnKeyChar(const FCharacterEvent & InCharacterEvent)
```

Явное объявление · строки 184–184

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602747"></a>

## IWebBrowserWindow::OnMouseButtonDown

Source/Runtime/WebBrowser/Public/IWebBrowserWindow.h, строка 195 · prototype

```
FReply IWebBrowserWindow::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent,bool bIsPopup)
```

Явное объявление · строки 195–195

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602748"></a>

## IWebBrowserWindow::OnMouseButtonUp

Source/Runtime/WebBrowser/Public/IWebBrowserWindow.h, строка 206 · prototype

```
FReply IWebBrowserWindow::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent,bool bIsPopup)
```

Явное объявление · строки 206–206

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602749"></a>

## IWebBrowserWindow::OnMouseButtonDoubleClick

Source/Runtime/WebBrowser/Public/IWebBrowserWindow.h, строка 217 · prototype

```
FReply IWebBrowserWindow::OnMouseButtonDoubleClick(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent,bool bIsPopup)
```

Явное объявление · строки 217–217

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602750"></a>

## IWebBrowserWindow::OnMouseMove

Source/Runtime/WebBrowser/Public/IWebBrowserWindow.h, строка 228 · prototype

```
FReply IWebBrowserWindow::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent,bool bIsPopup)
```

Явное объявление · строки 228–228

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602751"></a>

## IWebBrowserWindow::OnMouseLeave

Source/Runtime/WebBrowser/Public/IWebBrowserWindow.h, строка 235 · prototype

```
void IWebBrowserWindow::OnMouseLeave(const FPointerEvent & MouseEvent)
```

Явное объявление · строки 235–235

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602752"></a>

## IWebBrowserWindow::SetSupportsMouseWheel

Source/Runtime/WebBrowser/Public/IWebBrowserWindow.h, строка 240 · prototype

```
void IWebBrowserWindow::SetSupportsMouseWheel(bool bValue)
```

Явное объявление · строки 240–240

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602753"></a>

## IWebBrowserWindow::GetSupportsMouseWheel

Source/Runtime/WebBrowser/Public/IWebBrowserWindow.h, строка 245 · prototype

```
bool IWebBrowserWindow::GetSupportsMouseWheel() const
```

Явное объявление · строки 245–245

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602754"></a>

## IWebBrowserWindow::OnMouseWheel

Source/Runtime/WebBrowser/Public/IWebBrowserWindow.h, строка 256 · prototype

```
FReply IWebBrowserWindow::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent,bool bIsPopup)
```

Явное объявление · строки 256–256

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602755"></a>

## IWebBrowserWindow::OnTouchGesture

Source/Runtime/WebBrowser/Public/IWebBrowserWindow.h, строка 267 · prototype

```
FReply IWebBrowserWindow::OnTouchGesture(const FGeometry & MyGeometry,const FPointerEvent & GestureEvent,bool bIsPopup)
```

Явное объявление · строки 267–267

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602756"></a>

## IWebBrowserWindow::OnCursorQuery

Source/Runtime/WebBrowser/Public/IWebBrowserWindow.h, строка 274 · prototype

```
FCursorReply IWebBrowserWindow::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent)
```

Явное объявление · строки 274–274

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602757"></a>

## IWebBrowserWindow::OnFocus

Source/Runtime/WebBrowser/Public/IWebBrowserWindow.h, строка 281 · prototype

```
void IWebBrowserWindow::OnFocus(bool SetFocus,bool bIsPopup)
```

Явное объявление · строки 281–281

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602758"></a>

## IWebBrowserWindow::OnCaptureLost

Source/Runtime/WebBrowser/Public/IWebBrowserWindow.h, строка 284 · prototype

```
void IWebBrowserWindow::OnCaptureLost()
```

Явное объявление · строки 284–284

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602759"></a>

## IWebBrowserWindow::OnDragEnter

Source/Runtime/WebBrowser/Public/IWebBrowserWindow.h, строка 292 · prototype

```
void IWebBrowserWindow::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

Явное объявление · строки 292–292

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602760"></a>

## IWebBrowserWindow::OnDragOver

Source/Runtime/WebBrowser/Public/IWebBrowserWindow.h, строка 301 · prototype

```
FReply IWebBrowserWindow::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

Явное объявление · строки 301–301

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602761"></a>

## IWebBrowserWindow::OnDragLeave

Source/Runtime/WebBrowser/Public/IWebBrowserWindow.h, строка 308 · prototype

```
void IWebBrowserWindow::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

Явное объявление · строки 308–308

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602762"></a>

## IWebBrowserWindow::OnDrop

Source/Runtime/WebBrowser/Public/IWebBrowserWindow.h, строка 317 · prototype

```
FReply IWebBrowserWindow::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

Явное объявление · строки 317–317

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602763"></a>

## IWebBrowserWindow::CanGoBack

Source/Runtime/WebBrowser/Public/IWebBrowserWindow.h, строка 322 · prototype

```
bool IWebBrowserWindow::CanGoBack() const
```

Явное объявление · строки 322–322

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602764"></a>

## IWebBrowserWindow::GoBack

Source/Runtime/WebBrowser/Public/IWebBrowserWindow.h, строка 325 · prototype

```
void IWebBrowserWindow::GoBack()
```

Явное объявление · строки 325–325

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602765"></a>

## IWebBrowserWindow::CanGoForward

Source/Runtime/WebBrowser/Public/IWebBrowserWindow.h, строка 330 · prototype

```
bool IWebBrowserWindow::CanGoForward() const
```

Явное объявление · строки 330–330

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602766"></a>

## IWebBrowserWindow::GoForward

Source/Runtime/WebBrowser/Public/IWebBrowserWindow.h, строка 333 · prototype

```
void IWebBrowserWindow::GoForward()
```

Явное объявление · строки 333–333

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602767"></a>

## IWebBrowserWindow::IsLoading

Source/Runtime/WebBrowser/Public/IWebBrowserWindow.h, строка 338 · prototype

```
bool IWebBrowserWindow::IsLoading() const
```

Явное объявление · строки 338–338

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602768"></a>

## IWebBrowserWindow::Reload

Source/Runtime/WebBrowser/Public/IWebBrowserWindow.h, строка 341 · prototype

```
void IWebBrowserWindow::Reload()
```

Явное объявление · строки 341–341

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602769"></a>

## IWebBrowserWindow::StopLoad

Source/Runtime/WebBrowser/Public/IWebBrowserWindow.h, строка 344 · prototype

```
void IWebBrowserWindow::StopLoad()
```

Явное объявление · строки 344–344

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602770"></a>

## IWebBrowserWindow::ExecuteJavascript

Source/Runtime/WebBrowser/Public/IWebBrowserWindow.h, строка 347 · prototype

```
void IWebBrowserWindow::ExecuteJavascript(const FString & Script)
```

Явное объявление · строки 347–347

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602771"></a>

## IWebBrowserWindow::CloseBrowser

Source/Runtime/WebBrowser/Public/IWebBrowserWindow.h, строка 355 · prototype

```
void IWebBrowserWindow::CloseBrowser(bool bForce,bool bBlockTillClosed=false)
```

Явное объявление · строки 355–355

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602772"></a>

## IWebBrowserWindow::BindUObject

Source/Runtime/WebBrowser/Public/IWebBrowserWindow.h, строка 366 · prototype

```
void IWebBrowserWindow::BindUObject(const FString & Name,UObject * Object,bool bIsPermanent=true)
```

Явное объявление · строки 366–366

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602773"></a>

## IWebBrowserWindow::UnbindUObject

Source/Runtime/WebBrowser/Public/IWebBrowserWindow.h, строка 375 · prototype

```
void IWebBrowserWindow::UnbindUObject(const FString & Name,UObject * Object,bool bIsPermanent=true)
```

Явное объявление · строки 375–375

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602774"></a>

## IWebBrowserWindow::BindInputMethodSystem

Source/Runtime/WebBrowser/Public/IWebBrowserWindow.h, строка 377 · function

```
void IWebBrowserWindow::BindInputMethodSystem(ITextInputMethodSystem * TextInputMethodSystem)
```

AST · строки 377–377

```
377 Пустое тело функции.
```

<a id="sym-1602775"></a>

## IWebBrowserWindow::UnbindInputMethodSystem

Source/Runtime/WebBrowser/Public/IWebBrowserWindow.h, строка 379 · function

```
void IWebBrowserWindow::UnbindInputMethodSystem()
```

AST · строки 379–379

```
379 Пустое тело функции.
```

<a id="sym-1602776"></a>

## IWebBrowserWindow::GetLoadError

Source/Runtime/WebBrowser/Public/IWebBrowserWindow.h, строка 386 · prototype

```
int IWebBrowserWindow::GetLoadError()
```

Явное объявление · строки 386–386

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602777"></a>

## IWebBrowserWindow::SetIsDisabled

Source/Runtime/WebBrowser/Public/IWebBrowserWindow.h, строка 393 · prototype

```
void IWebBrowserWindow::SetIsDisabled(bool bValue)
```

Явное объявление · строки 393–393

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602778"></a>

## IWebBrowserWindow::GetParentWindow

Source/Runtime/WebBrowser/Public/IWebBrowserWindow.h, строка 398 · prototype

```
TSharedPtr<class SWindow> IWebBrowserWindow::GetParentWindow() const
```

Явное объявление · строки 398–398

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602779"></a>

## IWebBrowserWindow::SetParentWindow

Source/Runtime/WebBrowser/Public/IWebBrowserWindow.h, строка 403 · prototype

```
void IWebBrowserWindow::SetParentWindow(TSharedPtr<class SWindow> Window)
```

Явное объявление · строки 403–403

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602780"></a>

## IWebBrowserWindow::ShowFloatingCloseButton

Source/Runtime/WebBrowser/Public/IWebBrowserWindow.h, строка 408 · prototype

```
void IWebBrowserWindow::ShowFloatingCloseButton(bool bShow,bool bDraggable)
```

Явное объявление · строки 408–408

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602781"></a>

## IWebBrowserWindow::CheckTickActivity

Source/Runtime/WebBrowser/Public/IWebBrowserWindow.h, строка 410 · function

```
void IWebBrowserWindow::CheckTickActivity()
```

Границы Ctags · строки 410–410

```
410 Пустое тело функции.
```

<a id="sym-1602782"></a>

## IWebBrowserWindow::DECLARE_EVENT_OneParam

Source/Runtime/WebBrowser/Public/IWebBrowserWindow.h, строка 415 · prototype

```
IWebBrowserWindow::DECLARE_EVENT_OneParam(IWebBrowserWindow,FOnDocumentStateChanged,EWebBrowserDocumentState)
```

Явное объявление · строки 415–415

```
Объявляет событие. Аргументы объявления — (IWebBrowserWindow,FOnDocumentStateChanged,EWebBrowserDocumentState). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1602783"></a>

## IWebBrowserWindow::OnDocumentStateChanged

Source/Runtime/WebBrowser/Public/IWebBrowserWindow.h, строка 416 · prototype

```
FOnDocumentStateChanged & IWebBrowserWindow::OnDocumentStateChanged()
```

Явное объявление · строки 416–416

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602784"></a>

## IWebBrowserWindow::DECLARE_EVENT_OneParam

Source/Runtime/WebBrowser/Public/IWebBrowserWindow.h, строка 419 · prototype

```
IWebBrowserWindow::DECLARE_EVENT_OneParam(IWebBrowserWindow,FOnTitleChanged,FString)
```

Явное объявление · строки 419–419

```
Объявляет событие. Аргументы объявления — (IWebBrowserWindow,FOnTitleChanged,FString). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1602785"></a>

## IWebBrowserWindow::OnTitleChanged

Source/Runtime/WebBrowser/Public/IWebBrowserWindow.h, строка 420 · prototype

```
FOnTitleChanged & IWebBrowserWindow::OnTitleChanged()
```

Явное объявление · строки 420–420

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602786"></a>

## IWebBrowserWindow::DECLARE_EVENT_OneParam

Source/Runtime/WebBrowser/Public/IWebBrowserWindow.h, строка 423 · prototype

```
IWebBrowserWindow::DECLARE_EVENT_OneParam(IWebBrowserWindow,FOnUrlChanged,FString)
```

Явное объявление · строки 423–423

```
Объявляет событие. Аргументы объявления — (IWebBrowserWindow,FOnUrlChanged,FString). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1602787"></a>

## IWebBrowserWindow::OnUrlChanged

Source/Runtime/WebBrowser/Public/IWebBrowserWindow.h, строка 424 · prototype

```
FOnUrlChanged & IWebBrowserWindow::OnUrlChanged()
```

Явное объявление · строки 424–424

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602788"></a>

## IWebBrowserWindow::DECLARE_EVENT_OneParam

Source/Runtime/WebBrowser/Public/IWebBrowserWindow.h, строка 427 · prototype

```
IWebBrowserWindow::DECLARE_EVENT_OneParam(IWebBrowserWindow,FOnToolTip,FString)
```

Явное объявление · строки 427–427

```
Объявляет событие. Аргументы объявления — (IWebBrowserWindow,FOnToolTip,FString). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1602789"></a>

## IWebBrowserWindow::OnToolTip

Source/Runtime/WebBrowser/Public/IWebBrowserWindow.h, строка 428 · prototype

```
FOnToolTip & IWebBrowserWindow::OnToolTip()
```

Явное объявление · строки 428–428

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602790"></a>

## IWebBrowserWindow::DECLARE_EVENT

Source/Runtime/WebBrowser/Public/IWebBrowserWindow.h, строка 431 · prototype

```
IWebBrowserWindow::DECLARE_EVENT(IWebBrowserWindow,FOnNeedsRedraw)
```

Явное объявление · строки 431–431

```
Объявляет событие. Аргументы объявления — (IWebBrowserWindow,FOnNeedsRedraw). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-1602791"></a>

## IWebBrowserWindow::DECLARE_DELEGATE_RetVal_TwoParams

Source/Runtime/WebBrowser/Public/IWebBrowserWindow.h, строка 435 · prototype

```
IWebBrowserWindow::DECLARE_DELEGATE_RetVal_TwoParams(bool,FOnBeforeBrowse,const FString &,const FWebNavigationRequest &)
```

Явное объявление · строки 435–435

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnBeforeBrowse,const FString &,const FWebNavigationRequest &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-1602792"></a>

## IWebBrowserWindow::DECLARE_DELEGATE_RetVal_ThreeParams

Source/Runtime/WebBrowser/Public/IWebBrowserWindow.h, строка 439 · prototype

```
IWebBrowserWindow::DECLARE_DELEGATE_RetVal_ThreeParams(bool,FOnLoadUrl,const FString &,const FString &,FString &)
```

Явное объявление · строки 439–439

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnLoadUrl,const FString &,const FString &,FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:72  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1602793"></a>

## IWebBrowserWindow::DECLARE_DELEGATE_RetVal_TwoParams

Source/Runtime/WebBrowser/Public/IWebBrowserWindow.h, строка 443 · prototype

```
IWebBrowserWindow::DECLARE_DELEGATE_RetVal_TwoParams(bool,FOnBeforePopupDelegate,FString,FString)
```

Явное объявление · строки 443–443

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnBeforePopupDelegate,FString,FString). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-1602794"></a>

## IWebBrowserWindow::OnBeforePopup

Source/Runtime/WebBrowser/Public/IWebBrowserWindow.h, строка 444 · prototype

```
FOnBeforePopupDelegate & IWebBrowserWindow::OnBeforePopup()
```

Явное объявление · строки 444–444

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602795"></a>

## IWebBrowserWindow::DECLARE_DELEGATE_FourParams

Source/Runtime/WebBrowser/Public/IWebBrowserWindow.h, строка 448 · prototype

```
IWebBrowserWindow::DECLARE_DELEGATE_FourParams(FOnBeforeResourceLoadDelegate,FString,FString,FRequestHeaders &,const bool)
```

Явное объявление · строки 448–448

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnBeforeResourceLoadDelegate,FString,FString,FRequestHeaders &,const bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:75  UE_PRIVATE_DECLARE_DELEGATE( DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-1602796"></a>

## IWebBrowserWindow::OnBeforeResourceLoad

Source/Runtime/WebBrowser/Public/IWebBrowserWindow.h, строка 449 · prototype

```
FOnBeforeResourceLoadDelegate & IWebBrowserWindow::OnBeforeResourceLoad()
```

Явное объявление · строки 449–449

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602797"></a>

## IWebBrowserWindow::DECLARE_DELEGATE_FourParams

Source/Runtime/WebBrowser/Public/IWebBrowserWindow.h, строка 452 · prototype

```
IWebBrowserWindow::DECLARE_DELEGATE_FourParams(FOnResourceLoadCompleteDelegate,FString,FString,FString,int64)
```

Явное объявление · строки 452–452

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnResourceLoadCompleteDelegate,FString,FString,FString,int64). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:75  UE_PRIVATE_DECLARE_DELEGATE( DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-1602798"></a>

## IWebBrowserWindow::OnResourceLoadComplete

Source/Runtime/WebBrowser/Public/IWebBrowserWindow.h, строка 453 · prototype

```
FOnResourceLoadCompleteDelegate & IWebBrowserWindow::OnResourceLoadComplete()
```

Явное объявление · строки 453–453

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602799"></a>

## IWebBrowserWindow::DECLARE_DELEGATE_FourParams

Source/Runtime/WebBrowser/Public/IWebBrowserWindow.h, строка 456 · prototype

```
IWebBrowserWindow::DECLARE_DELEGATE_FourParams(FOnConsoleMessageDelegate,const FString &,const FString &,int32,EWebBrowserConsoleLogSeverity)
```

Явное объявление · строки 456–456

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnConsoleMessageDelegate,const FString &,const FString &,int32,EWebBrowserConsoleLogSeverity). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:75  UE_PRIVATE_DECLARE_DELEGATE( DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-1602800"></a>

## IWebBrowserWindow::OnConsoleMessage

Source/Runtime/WebBrowser/Public/IWebBrowserWindow.h, строка 457 · prototype

```
FOnConsoleMessageDelegate & IWebBrowserWindow::OnConsoleMessage()
```

Явное объявление · строки 457–457

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602801"></a>

## IWebBrowserWindow::DECLARE_DELEGATE_RetVal_TwoParams

Source/Runtime/WebBrowser/Public/IWebBrowserWindow.h, строка 460 · prototype

```
IWebBrowserWindow::DECLARE_DELEGATE_RetVal_TwoParams(bool,FOnCreateWindow,const TWeakPtr<IWebBrowserWindow> &,const TWeakPtr<IWebBrowserPopupFeatures> &)
```

Явное объявление · строки 460–460

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnCreateWindow,const TWeakPtr<IWebBrowserWindow> &,const TWeakPtr<IWebBrowserPopupFeatures> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-1602802"></a>

## IWebBrowserWindow::DECLARE_DELEGATE_RetVal_OneParam

Source/Runtime/WebBrowser/Public/IWebBrowserWindow.h, строка 464 · prototype

```
IWebBrowserWindow::DECLARE_DELEGATE_RetVal_OneParam(bool,FOnCloseWindow,const TWeakPtr<IWebBrowserWindow> &)
```

Явное объявление · строки 464–464

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnCloseWindow,const TWeakPtr<IWebBrowserWindow> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1602803"></a>

## IWebBrowserWindow::DECLARE_DELEGATE

Source/Runtime/WebBrowser/Public/IWebBrowserWindow.h, строка 468 · prototype

```
IWebBrowserWindow::DECLARE_DELEGATE(FOnFloatingCloseButtonPressed)
```

Явное объявление · строки 468–468

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnFloatingCloseButtonPressed). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-1602804"></a>

## IWebBrowserWindow::DECLARE_EVENT_OneParam

Source/Runtime/WebBrowser/Public/IWebBrowserWindow.h, строка 472 · prototype

```
IWebBrowserWindow::DECLARE_EVENT_OneParam(IWebBrowserWindow,FOnShowPopup,const FIntRect &)
```

Явное объявление · строки 472–472

```
Объявляет событие. Аргументы объявления — (IWebBrowserWindow,FOnShowPopup,const FIntRect &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1602805"></a>

## IWebBrowserWindow::DECLARE_EVENT

Source/Runtime/WebBrowser/Public/IWebBrowserWindow.h, строка 476 · prototype

```
IWebBrowserWindow::DECLARE_EVENT(IWebBrowserWindow,FOnDismissPopup)
```

Явное объявление · строки 476–476

```
Объявляет событие. Аргументы объявления — (IWebBrowserWindow,FOnDismissPopup). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-1602806"></a>

## IWebBrowserWindow::DECLARE_DELEGATE_RetVal_OneParam

Source/Runtime/WebBrowser/Public/IWebBrowserWindow.h, строка 480 · prototype

```
IWebBrowserWindow::DECLARE_DELEGATE_RetVal_OneParam(EWebBrowserDialogEventResponse,FOnShowDialog,const TWeakPtr<IWebBrowserDialog> &)
```

Явное объявление · строки 480–480

```
Объявляет одноадресный делегат. Аргументы объявления — (EWebBrowserDialogEventResponse,FOnShowDialog,const TWeakPtr<IWebBrowserDialog> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1602807"></a>

## IWebBrowserWindow::DECLARE_DELEGATE

Source/Runtime/WebBrowser/Public/IWebBrowserWindow.h, строка 484 · prototype

```
IWebBrowserWindow::DECLARE_DELEGATE(FOnDismissAllDialogs)
```

Явное объявление · строки 484–484

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnDismissAllDialogs). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-1602808"></a>

## IWebBrowserWindow::DECLARE_DELEGATE_RetVal

Source/Runtime/WebBrowser/Public/IWebBrowserWindow.h, строка 488 · prototype

```
IWebBrowserWindow::DECLARE_DELEGATE_RetVal(bool,FOnSuppressContextMenu)
```

Явное объявление · строки 488–488

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnSuppressContextMenu). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1602809"></a>

## IWebBrowserWindow::OnSuppressContextMenu

Source/Runtime/WebBrowser/Public/IWebBrowserWindow.h, строка 489 · prototype

```
FOnSuppressContextMenu & IWebBrowserWindow::OnSuppressContextMenu()
```

Явное объявление · строки 489–489

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602810"></a>

## IWebBrowserWindow::DECLARE_DELEGATE_RetVal_OneParam

Source/Runtime/WebBrowser/Public/IWebBrowserWindow.h, строка 492 · prototype

```
IWebBrowserWindow::DECLARE_DELEGATE_RetVal_OneParam(bool,FOnUnhandledKeyDown,const FKeyEvent &)
```

Явное объявление · строки 492–492

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnUnhandledKeyDown,const FKeyEvent &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1602811"></a>

## IWebBrowserWindow::OnUnhandledKeyDown

Source/Runtime/WebBrowser/Public/IWebBrowserWindow.h, строка 493 · prototype

```
FOnUnhandledKeyDown & IWebBrowserWindow::OnUnhandledKeyDown()
```

Явное объявление · строки 493–493

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602812"></a>

## IWebBrowserWindow::DECLARE_DELEGATE_RetVal_OneParam

Source/Runtime/WebBrowser/Public/IWebBrowserWindow.h, строка 496 · prototype

```
IWebBrowserWindow::DECLARE_DELEGATE_RetVal_OneParam(bool,FOnUnhandledKeyUp,const FKeyEvent &)
```

Явное объявление · строки 496–496

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnUnhandledKeyUp,const FKeyEvent &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1602813"></a>

## IWebBrowserWindow::OnUnhandledKeyUp

Source/Runtime/WebBrowser/Public/IWebBrowserWindow.h, строка 497 · prototype

```
FOnUnhandledKeyUp & IWebBrowserWindow::OnUnhandledKeyUp()
```

Явное объявление · строки 497–497

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602814"></a>

## IWebBrowserWindow::DECLARE_DELEGATE_RetVal_OneParam

Source/Runtime/WebBrowser/Public/IWebBrowserWindow.h, строка 500 · prototype

```
IWebBrowserWindow::DECLARE_DELEGATE_RetVal_OneParam(bool,FOnUnhandledKeyChar,const FCharacterEvent &)
```

Явное объявление · строки 500–500

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnUnhandledKeyChar,const FCharacterEvent &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1602815"></a>

## IWebBrowserWindow::OnUnhandledKeyChar

Source/Runtime/WebBrowser/Public/IWebBrowserWindow.h, строка 501 · prototype

```
FOnUnhandledKeyChar & IWebBrowserWindow::OnUnhandledKeyChar()
```

Явное объявление · строки 501–501

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602816"></a>

## IWebBrowserWindow::DECLARE_DELEGATE_RetVal_OneParam

Source/Runtime/WebBrowser/Public/IWebBrowserWindow.h, строка 503 · prototype

```
IWebBrowserWindow::DECLARE_DELEGATE_RetVal_OneParam(bool,FOnDragWindow,const FPointerEvent &)
```

Явное объявление · строки 503–503

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnDragWindow,const FPointerEvent &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1602817"></a>

## IWebBrowserWindow::DECLARE_DELEGATE_RetVal

Source/Runtime/WebBrowser/Public/IWebBrowserWindow.h, строка 507 · prototype

```
IWebBrowserWindow::DECLARE_DELEGATE_RetVal(bool,FOnCheckVisibility)
```

Явное объявление · строки 507–507

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnCheckVisibility). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1602818"></a>

## IWebBrowserWindow::OnCheckVisibility

Source/Runtime/WebBrowser/Public/IWebBrowserWindow.h, строка 508 · function

```
FOnCheckVisibility & IWebBrowserWindow::OnCheckVisibility()
```

Границы Ctags · строки 508–511

```
510 Возвращает OnCheckVisibilityDelegate
```

<a id="sym-1602819"></a>

## IWebBrowserWindow::CheckVisibility

Source/Runtime/WebBrowser/Public/IWebBrowserWindow.h, строка 513 · function

```
bool IWebBrowserWindow::CheckVisibility()
```

AST · строки 513–516

```
515 Возвращает !OnCheckVisibilityDelegate.IsBound() || OnCheckVisibilityDelegate.Execute()
```

<a id="sym-1602820"></a>

## IWebBrowserWindow::~IWebBrowserWindow

Source/Runtime/WebBrowser/Public/IWebBrowserWindow.h, строка 521 · prototype

```
IWebBrowserWindow::~IWebBrowserWindow()
```

Явное объявление · строки 521–521

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1602821"></a>

## DECLARE_DELEGATE_RetVal

Source/Runtime/WebBrowser/Public/SWebBrowser.h, строка 19 · prototype

```
DECLARE_DELEGATE_RetVal(bool,FOnSuppressContextMenu)
```

Явное объявление · строки 19–19

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnSuppressContextMenu). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1602822"></a>

## SWebBrowser::DECLARE_DELEGATE_RetVal_TwoParams

Source/Runtime/WebBrowser/Public/SWebBrowser.h, строка 25 · prototype

```
SWebBrowser::DECLARE_DELEGATE_RetVal_TwoParams(bool,FOnBeforeBrowse,const FString &,const FWebNavigationRequest &)
```

Явное объявление · строки 25–25

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnBeforeBrowse,const FString &,const FWebNavigationRequest &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-1602823"></a>

## SWebBrowser::DECLARE_DELEGATE_RetVal_OneParam

Source/Runtime/WebBrowser/Public/SWebBrowser.h, строка 28 · prototype

```
SWebBrowser::DECLARE_DELEGATE_RetVal_OneParam(bool,FOnDragWindow,const FPointerEvent &)
```

Явное объявление · строки 28–28

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnDragWindow,const FPointerEvent &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1602824"></a>

## SWebBrowser::SLATE_BEGIN_ARGS

Source/Runtime/WebBrowser/Public/SWebBrowser.h, строка 30 · function

```
SWebBrowser::SLATE_BEGIN_ARGS(SWebBrowser)
```

AST · строки 30–43

```
31 Инициализирует — : _InitialURL(TEXT("https://www.google.com")) , _ShowControls(true) , _ShowAddressBar(false) , _ShowErrorMessage(true) , _SupportsTransparency(false) , _SupportsThumbMouseButtonNavigation(true) , _ShowInitialThrobber(true) , _BackgroundColor(255,255,255,255) , _BrowserFrameRate(24) , _PopupMenuMethod(TOptional<EPopupMethod>()) , _UseSmoothResizing(true) , _ViewportSize(FVector2D::ZeroVector)
43 Пустое тело функции.
```

<a id="sym-1602825"></a>

## SWebBrowser::SLATE_ARGUMENT

Source/Runtime/WebBrowser/Public/SWebBrowser.h, строка 46 · prototype

```
SWebBrowser::SLATE_ARGUMENT(TSharedPtr<SWindow>,ParentWindow)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
A reference to the parent window.
```

<a id="sym-1602826"></a>

## SWebBrowser::SLATE_ATTRIBUTE

Source/Runtime/WebBrowser/Public/SWebBrowser.h, строка 88 · prototype

```
SWebBrowser::SLATE_ATTRIBUTE(FVector2D,ViewportSize)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
Desired size of the web browser viewport.
```

<a id="sym-1602827"></a>

## SWebBrowser::SLATE_EVENT

Source/Runtime/WebBrowser/Public/SWebBrowser.h, строка 91 · prototype

```
SWebBrowser::SLATE_EVENT(FSimpleDelegate,OnLoadCompleted)
```

[Одноимённые определения макроса](macros.md#macro-1810)

Комментарий исходника

```
Called when document loading completed.
```

<a id="sym-1602828"></a>

## SWebBrowser::SLATE_EVENT

Source/Runtime/WebBrowser/Public/SWebBrowser.h, строка 129 · prototype

```
SWebBrowser::SLATE_EVENT(FOnDragWindow,OnDragWindow)
```

[Одноимённые определения макроса](macros.md#macro-1810)

Комментарий исходника

```
Called when drag is detected in a web page area tagged as a drag region.
```

<a id="sym-1602829"></a>

## SWebBrowser::SLATE_EVENT

Source/Runtime/WebBrowser/Public/SWebBrowser.h, строка 132 · prototype

```
SWebBrowser::SLATE_EVENT(FOnConsoleMessageDelegate,OnConsoleMessage)
```

[Одноимённые определения макроса](macros.md#macro-1810)

Комментарий исходника

```
Called for each console message
```

<a id="sym-1602830"></a>

## SWebBrowser::SWebBrowser

Source/Runtime/WebBrowser/Public/SWebBrowser.h, строка 138 · prototype

```
SLATE_END_ARGS () SWebBrowser::SWebBrowser()
```

Комментарий исходника

```
Default constructor.
```

<a id="sym-1602831"></a>

## SWebBrowser::~SWebBrowser

Source/Runtime/WebBrowser/Public/SWebBrowser.h, строка 140 · prototype

```
SWebBrowser::~SWebBrowser()
```

[Разбор связанной реализации](symbols-1603.md#sym-1602445)

<a id="sym-1602832"></a>

## SWebBrowser::SupportsKeyboardFocus

Source/Runtime/WebBrowser/Public/SWebBrowser.h, строка 142 · function

```
bool SWebBrowser::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 142–142

```
142 Возвращает true
```

<a id="sym-1602833"></a>

## SWebBrowser::OnFocusReceived

Source/Runtime/WebBrowser/Public/SWebBrowser.h, строка 143 · prototype

```
FReply SWebBrowser::OnFocusReceived(const FGeometry & MyGeometry,const FFocusEvent & InFocusEvent)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602479)

<a id="sym-1602834"></a>

## SWebBrowser::Tick

Source/Runtime/WebBrowser/Public/SWebBrowser.h, строка 145 · prototype

```
void SWebBrowser::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602446)

<a id="sym-1602835"></a>

## SWebBrowser::Construct

Source/Runtime/WebBrowser/Public/SWebBrowser.h, строка 152 · prototype

```
void SWebBrowser::Construct(const FArguments & InArgs,const TSharedPtr<IWebBrowserWindow> & InWebBrowserWindow=nullptr)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602447)

Комментарий исходника

```
Construct the widget.

@param InArgs  Declaration from which to construct the widget.
```

<a id="sym-1602836"></a>

## SWebBrowser::LoadURL

Source/Runtime/WebBrowser/Public/SWebBrowser.h, строка 159 · prototype

```
void SWebBrowser::LoadURL(FString NewURL)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602448)

Комментарий исходника

```
Load the specified URL.

@param NewURL New URL to load.
```

<a id="sym-1602837"></a>

## SWebBrowser::LoadString

Source/Runtime/WebBrowser/Public/SWebBrowser.h, строка 167 · prototype

```
void SWebBrowser::LoadString(FString Contents,FString DummyURL)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602449)

Комментарий исходника

```
Load a string as data to create a web page.

@param Contents String to load.
@param DummyURL Dummy URL for the page.
```

<a id="sym-1602838"></a>

## SWebBrowser::Reload

Source/Runtime/WebBrowser/Public/SWebBrowser.h, строка 170 · prototype

```
void SWebBrowser::Reload()
```

[Разбор связанной реализации](symbols-1603.md#sym-1602450)

Комментарий исходника

```
Reload the current page.
```

<a id="sym-1602839"></a>

## SWebBrowser::StopLoad

Source/Runtime/WebBrowser/Public/SWebBrowser.h, строка 173 · prototype

```
void SWebBrowser::StopLoad()
```

[Разбор связанной реализации](symbols-1603.md#sym-1602451)

Комментарий исходника

```
Stop loading the page.
```

<a id="sym-1602840"></a>

## SWebBrowser::GetTitleText

Source/Runtime/WebBrowser/Public/SWebBrowser.h, строка 176 · prototype

```
FText SWebBrowser::GetTitleText() const
```

[Разбор связанной реализации](symbols-1603.md#sym-1602452)

Комментарий исходника

```
Get the current title of the web page.
```

<a id="sym-1602841"></a>

## SWebBrowser::GetUrl

Source/Runtime/WebBrowser/Public/SWebBrowser.h, строка 183 · prototype

```
FString SWebBrowser::GetUrl() const
```

[Разбор связанной реализации](symbols-1603.md#sym-1602453)

Комментарий исходника

```
Gets the currently loaded URL.

@return The URL, or empty string if no document is loaded.
```

<a id="sym-1602842"></a>

## SWebBrowser::GetAddressBarUrlText

Source/Runtime/WebBrowser/Public/SWebBrowser.h, строка 190 · prototype

```
FText SWebBrowser::GetAddressBarUrlText() const
```

[Разбор связанной реализации](symbols-1603.md#sym-1602454)

Комментарий исходника

```
Gets the URL that appears in the address bar, this may not be the URL that is currently loaded in the frame.

@return The address bar URL.
```

<a id="sym-1602843"></a>

## SWebBrowser::IsLoaded

Source/Runtime/WebBrowser/Public/SWebBrowser.h, строка 193 · prototype

```
bool SWebBrowser::IsLoaded() const
```

[Разбор связанной реализации](symbols-1603.md#sym-1602455)

Комментарий исходника

```
Whether the document finished loading.
```

<a id="sym-1602844"></a>

## SWebBrowser::IsLoading

Source/Runtime/WebBrowser/Public/SWebBrowser.h, строка 196 · prototype

```
bool SWebBrowser::IsLoading() const
```

[Разбор связанной реализации](symbols-1603.md#sym-1602456)

Комментарий исходника

```
Whether the document is currently being loaded.
```

<a id="sym-1602845"></a>

## SWebBrowser::ExecuteJavascript

Source/Runtime/WebBrowser/Public/SWebBrowser.h, строка 199 · prototype

```
void SWebBrowser::ExecuteJavascript(const FString & ScriptText)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602468)

Комментарий исходника

```
Execute javascript on the current window
```

<a id="sym-1602846"></a>

## SWebBrowser::GetSource

Source/Runtime/WebBrowser/Public/SWebBrowser.h, строка 208 · prototype

```
void SWebBrowser::GetSource(TFunction<void (const FString &)> Callback) const
```

[Разбор связанной реализации](symbols-1603.md#sym-1602469)

Комментарий исходника

```
Gets the source of the main frame as raw HTML.

This method has to be called asynchronously by passing a callback function, which will be called at a later point when the
result is ready.
@param	Callback	A callable that takes a single string reference for handling the result.
```

<a id="sym-1602847"></a>

## SWebBrowser::BindUObject

Source/Runtime/WebBrowser/Public/SWebBrowser.h, строка 219 · prototype

```
void SWebBrowser::BindUObject(const FString & Name,UObject * Object,bool bIsPermanent=true)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602470)

Комментарий исходника

```
Expose a UObject instance to the browser runtime.
Properties and Functions will be accessible from JavaScript side.
As all communication with the rendering procesis asynchronous, return values (both for properties and function results) are wrapped into JS Future objects.

@param Name The name of the object. The object will show up as window.ue.{Name} on the javascript side. Note: All object names, function names, and property names will be converted to lower case when bound on the javascript side.  If there is an existing object of the same name, this object will replace it. If bIsPermanent is false and there is an existing permanent binding, the permanent binding will be restored when the temporary one is removed.
@param Object The object instance.
@param bIsPermanent If true, the object will be visible to all pages loaded through this browser widget, otherwise, it will be deleted when navigating away from the current page. Non-permanent bindings should be registered from inside an OnLoadStarted event handler in order to be available before JS code starts loading.
```

<a id="sym-1602848"></a>

## SWebBrowser::UnbindUObject

Source/Runtime/WebBrowser/Public/SWebBrowser.h, строка 228 · prototype

```
void SWebBrowser::UnbindUObject(const FString & Name,UObject * Object,bool bIsPermanent=true)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602471)

Комментарий исходника

```
Remove an existing script binding registered by BindUObject.

@param Name The name of the object to remove.
@param Object The object will only be removed if it is the same object as the one passed in.
@param bIsPermanent Must match the bIsPermanent argument passed to BindUObject.
```

<a id="sym-1602849"></a>

## SWebBrowser::BindAdapter

Source/Runtime/WebBrowser/Public/SWebBrowser.h, строка 230 · prototype

```
void SWebBrowser::BindAdapter(const TSharedRef<IWebBrowserAdapter> & Adapter)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602472)

<a id="sym-1602850"></a>

## SWebBrowser::UnbindAdapter

Source/Runtime/WebBrowser/Public/SWebBrowser.h, строка 232 · prototype

```
void SWebBrowser::UnbindAdapter(const TSharedRef<IWebBrowserAdapter> & Adapter)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602473)

<a id="sym-1602851"></a>

## SWebBrowser::BindInputMethodSystem

Source/Runtime/WebBrowser/Public/SWebBrowser.h, строка 234 · prototype

```
void SWebBrowser::BindInputMethodSystem(ITextInputMethodSystem * TextInputMethodSystem)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602474)

<a id="sym-1602852"></a>

## SWebBrowser::UnbindInputMethodSystem

Source/Runtime/WebBrowser/Public/SWebBrowser.h, строка 236 · prototype

```
void SWebBrowser::UnbindInputMethodSystem()
```

[Разбор связанной реализации](symbols-1603.md#sym-1602475)

<a id="sym-1602853"></a>

## SWebBrowser::CanGoBack

Source/Runtime/WebBrowser/Public/SWebBrowser.h, строка 239 · prototype

```
bool SWebBrowser::CanGoBack() const
```

[Разбор связанной реализации](symbols-1603.md#sym-1602457)

Комментарий исходника

```
Returns true if the browser can navigate backwards.
```

<a id="sym-1602854"></a>

## SWebBrowser::GoBack

Source/Runtime/WebBrowser/Public/SWebBrowser.h, строка 242 · prototype

```
void SWebBrowser::GoBack()
```

[Разбор связанной реализации](symbols-1603.md#sym-1602458)

Комментарий исходника

```
Navigate backwards.
```

<a id="sym-1602855"></a>

## SWebBrowser::CanGoForward

Source/Runtime/WebBrowser/Public/SWebBrowser.h, строка 245 · prototype

```
bool SWebBrowser::CanGoForward() const
```

[Разбор связанной реализации](symbols-1603.md#sym-1602460)

Комментарий исходника

```
Returns true if the browser can navigate forwards.
```

<a id="sym-1602856"></a>

## SWebBrowser::GoForward

Source/Runtime/WebBrowser/Public/SWebBrowser.h, строка 248 · prototype

```
void SWebBrowser::GoForward()
```

[Разбор связанной реализации](symbols-1603.md#sym-1602461)

Комментарий исходника

```
Navigate forwards.
```

<a id="sym-1602857"></a>

## SWebBrowser::SetParentWindow

Source/Runtime/WebBrowser/Public/SWebBrowser.h, строка 251 · prototype

```
void SWebBrowser::SetParentWindow(TSharedPtr<SWindow> Window)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602476)

Комментарий исходника

```
Set parent SWindow for this browser.
```

<a id="sym-1602858"></a>

## SWebBrowser::ShowThrobber

Source/Runtime/WebBrowser/Public/SWebBrowser.h, строка 254 · prototype

```
void SWebBrowser::ShowThrobber()
```

[Разбор связанной реализации](symbols-1603.md#sym-1602477)

Комментарий исходника

```
Show the throbber and hide the web browser content.
```

<a id="sym-1602859"></a>

## SWebBrowser::HideThrobber

Source/Runtime/WebBrowser/Public/SWebBrowser.h, строка 257 · prototype

```
void SWebBrowser::HideThrobber()
```

[Разбор связанной реализации](symbols-1603.md#sym-1602478)

Комментарий исходника

```
Hide the throbber and show the web browser content.
```

<a id="sym-1602860"></a>

## SWebBrowser::OnBackClicked

Source/Runtime/WebBrowser/Public/SWebBrowser.h, строка 262 · prototype

```
FReply SWebBrowser::OnBackClicked()
```

[Разбор связанной реализации](symbols-1603.md#sym-1602459)

Комментарий исходника

```
Navigate backwards.
```

<a id="sym-1602861"></a>

## SWebBrowser::OnForwardClicked

Source/Runtime/WebBrowser/Public/SWebBrowser.h, строка 265 · prototype

```
FReply SWebBrowser::OnForwardClicked()
```

[Разбор связанной реализации](symbols-1603.md#sym-1602462)

Комментарий исходника

```
Navigate forwards.
```

<a id="sym-1602862"></a>

## SWebBrowser::GetReloadButtonText

Source/Runtime/WebBrowser/Public/SWebBrowser.h, строка 268 · prototype

```
FText SWebBrowser::GetReloadButtonText() const
```

[Разбор связанной реализации](symbols-1603.md#sym-1602463)

Комментарий исходника

```
Get text for reload button depending on status
```

<a id="sym-1602863"></a>

## SWebBrowser::OnReloadClicked

Source/Runtime/WebBrowser/Public/SWebBrowser.h, строка 271 · prototype

```
FReply SWebBrowser::OnReloadClicked()
```

[Разбор связанной реализации](symbols-1603.md#sym-1602464)

Комментарий исходника

```
Reload or stop loading
```

<a id="sym-1602864"></a>

## SWebBrowser::OnUrlTextCommitted

Source/Runtime/WebBrowser/Public/SWebBrowser.h, строка 274 · prototype

```
void SWebBrowser::OnUrlTextCommitted(const FText & NewText,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602465)

Комментарий исходника

```
Invoked whenever text is committed in the address bar.
```

<a id="sym-1602865"></a>

## SWebBrowser::GetViewportVisibility

Source/Runtime/WebBrowser/Public/SWebBrowser.h, строка 277 · prototype

```
EVisibility SWebBrowser::GetViewportVisibility() const
```

[Разбор связанной реализации](symbols-1603.md#sym-1602466)

Комментарий исходника

```
Get whether the page viewport should be visible
```

<a id="sym-1602866"></a>

## SWebBrowser::GetLoadingThrobberVisibility

Source/Runtime/WebBrowser/Public/SWebBrowser.h, строка 280 · prototype

```
EVisibility SWebBrowser::GetLoadingThrobberVisibility() const
```

[Разбор связанной реализации](symbols-1603.md#sym-1602467)

Комментарий исходника

```
Get whether loading throbber should be visible
```

<a id="sym-1602867"></a>

## DECLARE_DELEGATE_RetVal_TwoParams

Source/Runtime/WebBrowser/Public/SWebBrowserView.h, строка 25 · prototype

```
DECLARE_DELEGATE_RetVal_TwoParams(bool,FOnBeforePopupDelegate,FString,FString)
```

Явное объявление · строки 25–25

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnBeforePopupDelegate,FString,FString). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-1602868"></a>

## DECLARE_DELEGATE_RetVal_TwoParams

Source/Runtime/WebBrowser/Public/SWebBrowserView.h, строка 26 · prototype

```
DECLARE_DELEGATE_RetVal_TwoParams(bool,FOnCreateWindowDelegate,const TWeakPtr<IWebBrowserWindow> &,const TWeakPtr<IWebBrowserPopupFeatures> &)
```

Явное объявление · строки 26–26

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnCreateWindowDelegate,const TWeakPtr<IWebBrowserWindow> &,const TWeakPtr<IWebBrowserPopupFeatures> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-1602869"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Runtime/WebBrowser/Public/SWebBrowserView.h, строка 27 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(bool,FOnCloseWindowDelegate,const TWeakPtr<IWebBrowserWindow> &)
```

Явное объявление · строки 27–27

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnCloseWindowDelegate,const TWeakPtr<IWebBrowserWindow> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1602870"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Runtime/WebBrowser/Public/SWebBrowserView.h, строка 28 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(TSharedPtr<IToolTip>,FOnCreateToolTip,const FText &)
```

Явное объявление · строки 28–28

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedPtr<IToolTip>,FOnCreateToolTip,const FText &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1602871"></a>

## DECLARE_DELEGATE_FourParams

Source/Runtime/WebBrowser/Public/SWebBrowserView.h, строка 29 · prototype

```
DECLARE_DELEGATE_FourParams(FOnConsoleMessageDelegate,const FString &,const FString &,int32,EWebBrowserConsoleLogSeverity)
```

Явное объявление · строки 29–29

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnConsoleMessageDelegate,const FString &,const FString &,int32,EWebBrowserConsoleLogSeverity). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:75  UE_PRIVATE_DECLARE_DELEGATE( DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-1602872"></a>

## DECLARE_DELEGATE

Source/Runtime/WebBrowser/Public/SWebBrowserView.h, строка 30 · prototype

```
DECLARE_DELEGATE(FOnFloatingCloseButtonPressedDelegate)
```

Явное объявление · строки 30–30

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnFloatingCloseButtonPressedDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-1602873"></a>

## SWebBrowserView::DECLARE_DELEGATE_RetVal_TwoParams

Source/Runtime/WebBrowser/Public/SWebBrowserView.h, строка 42 · prototype

```
SWebBrowserView::DECLARE_DELEGATE_RetVal_TwoParams(bool,FOnBeforeBrowse,const FString &,const FWebNavigationRequest &)
```

Явное объявление · строки 42–42

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnBeforeBrowse,const FString &,const FWebNavigationRequest &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-1602874"></a>

## SWebBrowserView::DECLARE_DELEGATE_RetVal

Source/Runtime/WebBrowser/Public/SWebBrowserView.h, строка 45 · prototype

```
SWebBrowserView::DECLARE_DELEGATE_RetVal(bool,FOnSuppressContextMenu)
```

Явное объявление · строки 45–45

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnSuppressContextMenu). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-1602875"></a>

## SWebBrowserView::DECLARE_DELEGATE_RetVal_OneParam

Source/Runtime/WebBrowser/Public/SWebBrowserView.h, строка 46 · prototype

```
SWebBrowserView::DECLARE_DELEGATE_RetVal_OneParam(bool,FOnDragWindow,const FPointerEvent &)
```

Явное объявление · строки 46–46

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnDragWindow,const FPointerEvent &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1602876"></a>

## SWebBrowserView::DECLARE_DELEGATE_RetVal_OneParam

Source/Runtime/WebBrowser/Public/SWebBrowserView.h, строка 47 · prototype

```
SWebBrowserView::DECLARE_DELEGATE_RetVal_OneParam(bool,FOnUnhandledKeyDown,const FKeyEvent &)
```

Явное объявление · строки 47–47

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnUnhandledKeyDown,const FKeyEvent &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1602877"></a>

## SWebBrowserView::DECLARE_DELEGATE_RetVal_OneParam

Source/Runtime/WebBrowser/Public/SWebBrowserView.h, строка 48 · prototype

```
SWebBrowserView::DECLARE_DELEGATE_RetVal_OneParam(bool,FOnUnhandledKeyUp,const FKeyEvent &)
```

Явное объявление · строки 48–48

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnUnhandledKeyUp,const FKeyEvent &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1602878"></a>

## SWebBrowserView::DECLARE_DELEGATE_RetVal_OneParam

Source/Runtime/WebBrowser/Public/SWebBrowserView.h, строка 49 · prototype

```
SWebBrowserView::DECLARE_DELEGATE_RetVal_OneParam(bool,FOnUnhandledKeyChar,const FCharacterEvent &)
```

Явное объявление · строки 49–49

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnUnhandledKeyChar,const FCharacterEvent &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1602879"></a>

## SWebBrowserView::SLATE_BEGIN_ARGS

Source/Runtime/WebBrowser/Public/SWebBrowserView.h, строка 52 · function

```
SWebBrowserView::SLATE_BEGIN_ARGS(SWebBrowserView)
```

AST · строки 52–65

```
53 Инициализирует — : _InitialURL(TEXT("https://www.google.com")) , _ShowErrorMessage(true) , _SupportsTransparency(false) , _InterceptLoadRequests(true) , _SupportsThumbMouseButtonNavigation(true) , _BackgroundColor(255,255,255,255) , _BrowserFrameRate(24) , _PopupMenuMethod(TOptional<EPopupMethod>()) , _ContextSettings() , _AltRetryDomains(TArray<FString>()) , _EnablePaymentRequest(false) , _ViewportSize(FVector2D::ZeroVector)
65 Пустое тело функции.
```

<a id="sym-1602880"></a>

## SWebBrowserView::SLATE_ARGUMENT

Source/Runtime/WebBrowser/Public/SWebBrowserView.h, строка 68 · prototype

```
SWebBrowserView::SLATE_ARGUMENT(TSharedPtr<SWindow>,ParentWindow)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
A reference to the parent window.
```

<a id="sym-1602881"></a>

## SWebBrowserView::SLATE_EVENT

Source/Runtime/WebBrowser/Public/SWebBrowserView.h, строка 113 · prototype

```
SWebBrowserView::SLATE_EVENT(FSimpleDelegate,OnLoadCompleted)
```

[Одноимённые определения макроса](macros.md#macro-1810)

Комментарий исходника

```
Called when document loading completed.
```

<a id="sym-1602882"></a>

## SWebBrowserView::SLATE_EVENT

Source/Runtime/WebBrowser/Public/SWebBrowserView.h, строка 155 · prototype

```
SWebBrowserView::SLATE_EVENT(FOnCreateToolTip,OnCreateToolTip)
```

[Одноимённые определения макроса](macros.md#macro-1810)

Комментарий исходника

```
Called to allow overriding of ToolTip widget construction.
```

<a id="sym-1602883"></a>

## SWebBrowserView::~SWebBrowserView

Source/Runtime/WebBrowser/Public/SWebBrowserView.h, строка 178 · prototype

```
SWebBrowserView::~SWebBrowserView()
```

[Разбор связанной реализации](symbols-1603.md#sym-1602481)

<a id="sym-1602884"></a>

## SWebBrowserView::SupportsKeyboardFocus

Source/Runtime/WebBrowser/Public/SWebBrowserView.h, строка 180 · function

```
bool SWebBrowserView::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 180–180

```
180 Возвращает true
```

<a id="sym-1602885"></a>

## SWebBrowserView::OnFocusReceived

Source/Runtime/WebBrowser/Public/SWebBrowserView.h, строка 182 · prototype

```
FReply SWebBrowserView::OnFocusReceived(const FGeometry & MyGeometry,const FFocusEvent & InFocusEvent)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602485)

<a id="sym-1602886"></a>

## SWebBrowserView::OnDragEnter

Source/Runtime/WebBrowser/Public/SWebBrowserView.h, строка 184 · prototype

```
void SWebBrowserView::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602486)

<a id="sym-1602887"></a>

## SWebBrowserView::OnDragOver

Source/Runtime/WebBrowser/Public/SWebBrowserView.h, строка 185 · prototype

```
FReply SWebBrowserView::OnDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602487)

<a id="sym-1602888"></a>

## SWebBrowserView::OnDragLeave

Source/Runtime/WebBrowser/Public/SWebBrowserView.h, строка 186 · prototype

```
void SWebBrowserView::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602488)

<a id="sym-1602889"></a>

## SWebBrowserView::OnDrop

Source/Runtime/WebBrowser/Public/SWebBrowserView.h, строка 187 · prototype

```
FReply SWebBrowserView::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602489)

<a id="sym-1602890"></a>

## SWebBrowserView::Construct

Source/Runtime/WebBrowser/Public/SWebBrowserView.h, строка 194 · prototype

```
void SWebBrowserView::Construct(const FArguments & InArgs,const TSharedPtr<IWebBrowserWindow> & InWebBrowserWindow=nullptr)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602482)

Комментарий исходника

```
Construct the widget.

@param InArgs  Declaration from which to construct the widget.
```

<a id="sym-1602891"></a>

## SWebBrowserView::OnPaint

Source/Runtime/WebBrowser/Public/SWebBrowserView.h, строка 196 · prototype

```
int32 SWebBrowserView::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1603.md#sym-1602483)

<a id="sym-1602892"></a>

## SWebBrowserView::LoadURL

Source/Runtime/WebBrowser/Public/SWebBrowserView.h, строка 203 · prototype

```
void SWebBrowserView::LoadURL(FString NewURL)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602491)

Комментарий исходника

```
Load the specified URL.

@param NewURL New URL to load.
```

<a id="sym-1602893"></a>

## SWebBrowserView::LoadString

Source/Runtime/WebBrowser/Public/SWebBrowserView.h, строка 211 · prototype

```
void SWebBrowserView::LoadString(FString Contents,FString DummyURL)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602492)

Комментарий исходника

```
Load a string as data to create a web page.

@param Contents String to load.
@param DummyURL Dummy URL for the page.
```

<a id="sym-1602894"></a>

## SWebBrowserView::Reload

Source/Runtime/WebBrowser/Public/SWebBrowserView.h, строка 214 · prototype

```
void SWebBrowserView::Reload()
```

[Разбор связанной реализации](symbols-1603.md#sym-1602493)

Комментарий исходника

```
Reload the current page.
```

<a id="sym-1602895"></a>

## SWebBrowserView::StopLoad

Source/Runtime/WebBrowser/Public/SWebBrowserView.h, строка 217 · prototype

```
void SWebBrowserView::StopLoad()
```

[Разбор связанной реализации](symbols-1603.md#sym-1602494)

Комментарий исходника

```
Stop loading the page.
```

<a id="sym-1602896"></a>

## SWebBrowserView::GetTitleText

Source/Runtime/WebBrowser/Public/SWebBrowserView.h, строка 220 · prototype

```
FText SWebBrowserView::GetTitleText() const
```

[Разбор связанной реализации](symbols-1603.md#sym-1602495)

Комментарий исходника

```
Get the current title of the web page.
```

<a id="sym-1602897"></a>

## SWebBrowserView::GetUrl

Source/Runtime/WebBrowser/Public/SWebBrowserView.h, строка 227 · prototype

```
FString SWebBrowserView::GetUrl() const
```

[Разбор связанной реализации](symbols-1603.md#sym-1602496)

Комментарий исходника

```
Gets the currently loaded URL.

@return The URL, or empty string if no document is loaded.
```

<a id="sym-1602898"></a>

## SWebBrowserView::GetAddressBarUrlText

Source/Runtime/WebBrowser/Public/SWebBrowserView.h, строка 234 · prototype

```
FText SWebBrowserView::GetAddressBarUrlText() const
```

[Разбор связанной реализации](symbols-1603.md#sym-1602497)

Комментарий исходника

```
Gets the URL that appears in the address bar, this may not be the URL that is currently loaded in the frame.

@return The address bar URL.
```

<a id="sym-1602899"></a>

## SWebBrowserView::IsLoaded

Source/Runtime/WebBrowser/Public/SWebBrowserView.h, строка 237 · prototype

```
bool SWebBrowserView::IsLoaded() const
```

[Разбор связанной реализации](symbols-1603.md#sym-1602498)

Комментарий исходника

```
Whether the document finished loading.
```

<a id="sym-1602900"></a>

## SWebBrowserView::IsLoading

Source/Runtime/WebBrowser/Public/SWebBrowserView.h, строка 240 · prototype

```
bool SWebBrowserView::IsLoading() const
```

[Разбор связанной реализации](symbols-1603.md#sym-1602499)

Комментарий исходника

```
Whether the document is currently being loaded.
```

<a id="sym-1602901"></a>

## SWebBrowserView::IsInitialized

Source/Runtime/WebBrowser/Public/SWebBrowserView.h, строка 243 · prototype

```
bool SWebBrowserView::IsInitialized() const
```

[Разбор связанной реализации](symbols-1603.md#sym-1602504)

Комментарий исходника

```
Whether the browser widget is done initializing.
```

<a id="sym-1602902"></a>

## SWebBrowserView::ExecuteJavascript

Source/Runtime/WebBrowser/Public/SWebBrowserView.h, строка 246 · prototype

```
void SWebBrowserView::ExecuteJavascript(const FString & ScriptText)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602521)

Комментарий исходника

```
Execute javascript on the current window
```

<a id="sym-1602903"></a>

## SWebBrowserView::GetSource

Source/Runtime/WebBrowser/Public/SWebBrowserView.h, строка 255 · prototype

```
void SWebBrowserView::GetSource(TFunction<void (const FString &)> Callback) const
```

[Разбор связанной реализации](symbols-1603.md#sym-1602522)

Комментарий исходника

```
Gets the source of the main frame as raw HTML.

This method has to be called asynchronously by passing a callback function, which will be called at a later point when the
result is ready.
@param	Callback	A callable that takes a single string reference for handling the result.
```

<a id="sym-1602904"></a>

## SWebBrowserView::BindUObject

Source/Runtime/WebBrowser/Public/SWebBrowserView.h, строка 266 · prototype

```
void SWebBrowserView::BindUObject(const FString & Name,UObject * Object,bool bIsPermanent=true)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602526)

Комментарий исходника

```
Expose a UObject instance to the browser runtime.
Properties and Functions will be accessible from JavaScript side.
As all communication with the rendering procesis asynchronous, return values (both for properties and function results) are wrapped into JS Future objects.

@param Name The name of the object. The object will show up as window.ue.{Name} on the javascript side. If there is an existing object of the same name, this object will replace it. If bIsPermanent is false and there is an existing permanent binding, the permanent binding will be restored when the temporary one is removed.
@param Object The object instance.
@param bIsPermanent If true, the object will be visible to all pages loaded through this browser widget, otherwise, it will be deleted when navigating away from the current page. Non-permanent bindings should be registered from inside an OnLoadStarted event handler in order to be available before JS code starts loading.
```

<a id="sym-1602905"></a>

## SWebBrowserView::UnbindUObject

Source/Runtime/WebBrowser/Public/SWebBrowserView.h, строка 275 · prototype

```
void SWebBrowserView::UnbindUObject(const FString & Name,UObject * Object,bool bIsPermanent=true)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602527)

Комментарий исходника

```
Remove an existing script binding registered by BindUObject.

@param Name The name of the object to remove.
@param Object The object will only be removed if it is the same object as the one passed in.
@param bIsPermanent Must match the bIsPermanent argument passed to BindUObject.
```

<a id="sym-1602906"></a>

## SWebBrowserView::BindAdapter

Source/Runtime/WebBrowser/Public/SWebBrowserView.h, строка 277 · prototype

```
void SWebBrowserView::BindAdapter(const TSharedRef<IWebBrowserAdapter> & Adapter)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602528)

<a id="sym-1602907"></a>

## SWebBrowserView::UnbindAdapter

Source/Runtime/WebBrowser/Public/SWebBrowserView.h, строка 279 · prototype

```
void SWebBrowserView::UnbindAdapter(const TSharedRef<IWebBrowserAdapter> & Adapter)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602529)

<a id="sym-1602908"></a>

## SWebBrowserView::BindInputMethodSystem

Source/Runtime/WebBrowser/Public/SWebBrowserView.h, строка 281 · prototype

```
void SWebBrowserView::BindInputMethodSystem(ITextInputMethodSystem * TextInputMethodSystem)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602530)

<a id="sym-1602909"></a>

## SWebBrowserView::UnbindInputMethodSystem

Source/Runtime/WebBrowser/Public/SWebBrowserView.h, строка 283 · prototype

```
void SWebBrowserView::UnbindInputMethodSystem()
```

[Разбор связанной реализации](symbols-1603.md#sym-1602531)

<a id="sym-1602910"></a>

## SWebBrowserView::CanGoBack

Source/Runtime/WebBrowser/Public/SWebBrowserView.h, строка 286 · prototype

```
bool SWebBrowserView::CanGoBack() const
```

[Разбор связанной реализации](symbols-1603.md#sym-1602500)

Комментарий исходника

```
Returns true if the browser can navigate backwards.
```

<a id="sym-1602911"></a>

## SWebBrowserView::GoBack

Source/Runtime/WebBrowser/Public/SWebBrowserView.h, строка 289 · prototype

```
void SWebBrowserView::GoBack()
```

[Разбор связанной реализации](symbols-1603.md#sym-1602501)

Комментарий исходника

```
Navigate backwards.
```

<a id="sym-1602912"></a>

## SWebBrowserView::CanGoForward

Source/Runtime/WebBrowser/Public/SWebBrowserView.h, строка 292 · prototype

```
bool SWebBrowserView::CanGoForward() const
```

[Разбор связанной реализации](symbols-1603.md#sym-1602502)

Комментарий исходника

```
Returns true if the browser can navigate forwards.
```

<a id="sym-1602913"></a>

## SWebBrowserView::GoForward

Source/Runtime/WebBrowser/Public/SWebBrowserView.h, строка 295 · prototype

```
void SWebBrowserView::GoForward()
```

[Разбор связанной реализации](symbols-1603.md#sym-1602503)

Комментарий исходника

```
Navigate forwards.
```

<a id="sym-1602914"></a>

## SWebBrowserView::SetParentWindow

Source/Runtime/WebBrowser/Public/SWebBrowserView.h, строка 298 · prototype

```
void SWebBrowserView::SetParentWindow(TSharedPtr<SWindow> Window)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602540)

Комментарий исходника

```
Set parent SWindow for this browser.
```

<a id="sym-1602915"></a>

## SWebBrowserView::SetBrowserKeyboardFocus

Source/Runtime/WebBrowser/Public/SWebBrowserView.h, строка 302 · prototype

```
void SWebBrowserView::SetBrowserKeyboardFocus()
```

[Разбор связанной реализации](symbols-1603.md#sym-1602541)

Комментарий исходника

```
Update the underlying browser widget to match the KB focus in slate.
This is used to work around a CEF bug that loses focus state on navigations
```

<a id="sym-1602916"></a>

## SWebBrowserView::CloseBrowser

Source/Runtime/WebBrowser/Public/SWebBrowserView.h, строка 307 · prototype

```
void SWebBrowserView::CloseBrowser()
```

[Разбор связанной реализации](symbols-1603.md#sym-1602512)

Комментарий исходника

```
Close the underlying browser object before we destruct this view.
This will block until that object is fully destroyed.
Calling this is optional, CEF has object lifetime requirements that mean on shutdown you must destroy browsers before exit.
```

<a id="sym-1602917"></a>

## SWebBrowserView::ShowFloatingCloseButton

Source/Runtime/WebBrowser/Public/SWebBrowserView.h, строка 310 · prototype

```
void SWebBrowserView::ShowFloatingCloseButton(bool bShow,bool bDraggable)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602513)

Комментарий исходника

```
Shows floating close button.
```

<a id="sym-1602918"></a>

## SWebBrowserView::GetBrowserWindow

Source/Runtime/WebBrowser/Public/SWebBrowserView.h, строка 313 · prototype

```
TSharedPtr<IWebBrowserWindow> SWebBrowserView::GetBrowserWindow() const
```

[Разбор связанной реализации](symbols-1603.md#sym-1602514)

Комментарий исходника

```
Gets the internal web browser window
```

<a id="sym-1602919"></a>

## SWebBrowserView::SetupParentWindowHandlers

Source/Runtime/WebBrowser/Public/SWebBrowserView.h, строка 317 · prototype

```
void SWebBrowserView::SetupParentWindowHandlers()
```

[Разбор связанной реализации](symbols-1603.md#sym-1602505)

<a id="sym-1602920"></a>

## SWebBrowserView::HandleBrowserWindowDocumentStateChanged

Source/Runtime/WebBrowser/Public/SWebBrowserView.h, строка 320 · prototype

```
void SWebBrowserView::HandleBrowserWindowDocumentStateChanged(EWebBrowserDocumentState NewState)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602506)

Комментарий исходника

```
Callback for document loading state changes.
```

<a id="sym-1602921"></a>

## SWebBrowserView::HandleBrowserWindowNeedsRedraw

Source/Runtime/WebBrowser/Public/SWebBrowserView.h, строка 323 · prototype

```
void SWebBrowserView::HandleBrowserWindowNeedsRedraw()
```

[Разбор связанной реализации](symbols-1603.md#sym-1602507)

Комментарий исходника

```
Callback to tell slate we want to update the contents of the web view based on changes inside the view.
```

<a id="sym-1602922"></a>

## SWebBrowserView::HandleTitleChanged

Source/Runtime/WebBrowser/Public/SWebBrowserView.h, строка 326 · prototype

```
void SWebBrowserView::HandleTitleChanged(FString NewTitle)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602509)

Комментарий исходника

```
Callback for document title changes.
```

<a id="sym-1602923"></a>

## SWebBrowserView::HandleUrlChanged

Source/Runtime/WebBrowser/Public/SWebBrowserView.h, строка 329 · prototype

```
void SWebBrowserView::HandleUrlChanged(FString NewUrl)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602510)

Комментарий исходника

```
Callback for loaded url changes.
```

<a id="sym-1602924"></a>

## SWebBrowserView::HandleToolTip

Source/Runtime/WebBrowser/Public/SWebBrowserView.h, строка 332 · prototype

```
void SWebBrowserView::HandleToolTip(FString ToolTipText)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602515)

Комментарий исходника

```
Callback for showing browser tool tips.
```

<a id="sym-1602925"></a>

## SWebBrowserView::HandleBeforeNavigation

Source/Runtime/WebBrowser/Public/SWebBrowserView.h, строка 339 · prototype

```
bool SWebBrowserView::HandleBeforeNavigation(const FString & Url,const FWebNavigationRequest & Request)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602516)

Комментарий исходника

```
A delegate that is executed prior to browser navigation.

@return true if the navigation was handled an no further action should be taken by the browser, false if the browser should handle.
```

<a id="sym-1602926"></a>

## SWebBrowserView::HandleLoadUrl

Source/Runtime/WebBrowser/Public/SWebBrowserView.h, строка 341 · prototype

```
bool SWebBrowserView::HandleLoadUrl(const FString & Method,const FString & Url,FString & OutResponse)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602517)

<a id="sym-1602927"></a>

## SWebBrowserView::HandleCreateWindow

Source/Runtime/WebBrowser/Public/SWebBrowserView.h, строка 348 · prototype

```
bool SWebBrowserView::HandleCreateWindow(const TWeakPtr<IWebBrowserWindow> & NewBrowserWindow,const TWeakPtr<IWebBrowserPopupFeatures> & PopupFeatures)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602523)

Комментарий исходника

```
A delegate that is executed when the browser requests window creation.

@return true if if the window request was handled, false if the browser requesting the new window should be closed.
```

<a id="sym-1602928"></a>

## SWebBrowserView::HandleCloseWindow

Source/Runtime/WebBrowser/Public/SWebBrowserView.h, строка 355 · prototype

```
bool SWebBrowserView::HandleCloseWindow(const TWeakPtr<IWebBrowserWindow> & BrowserWindow)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602524)

Комментарий исходника

```
A delegate that is executed when closing the browser window.

@return true if if the window close was handled, false otherwise.
```

<a id="sym-1602929"></a>

## SWebBrowserView::HandleFloatingCloseButtonPressed

Source/Runtime/WebBrowser/Public/SWebBrowserView.h, строка 358 · prototype

```
void SWebBrowserView::HandleFloatingCloseButtonPressed()
```

[Разбор связанной реализации](symbols-1603.md#sym-1602525)

Комментарий исходника

```
Callback for handling requests from floating close button
```

<a id="sym-1602930"></a>

## SWebBrowserView::HandleShowDialog

Source/Runtime/WebBrowser/Public/SWebBrowserView.h, строка 361 · prototype

```
EWebBrowserDialogEventResponse SWebBrowserView::HandleShowDialog(const TWeakPtr<IWebBrowserDialog> & DialogParams)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602518)

Комментарий исходника

```
Callback for showing dialogs to the user
```

<a id="sym-1602931"></a>

## SWebBrowserView::HandleDismissAllDialogs

Source/Runtime/WebBrowser/Public/SWebBrowserView.h, строка 364 · prototype

```
void SWebBrowserView::HandleDismissAllDialogs()
```

[Разбор связанной реализации](symbols-1603.md#sym-1602519)

Комментарий исходника

```
Callback for dismissing any dialogs previously shown
```

<a id="sym-1602932"></a>

## SWebBrowserView::HandleBeforePopup

Source/Runtime/WebBrowser/Public/SWebBrowserView.h, строка 367 · prototype

```
bool SWebBrowserView::HandleBeforePopup(FString URL,FString Target)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602520)

Комментарий исходника

```
Callback for popup window permission
```

<a id="sym-1602933"></a>

## SWebBrowserView::HandleShowPopup

Source/Runtime/WebBrowser/Public/SWebBrowserView.h, строка 370 · prototype

```
void SWebBrowserView::HandleShowPopup(const FIntRect & PopupSize)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602532)

Комментарий исходника

```
Callback for showing a popup menu
```

<a id="sym-1602934"></a>

## SWebBrowserView::HandleDismissPopup

Source/Runtime/WebBrowser/Public/SWebBrowserView.h, строка 373 · prototype

```
void SWebBrowserView::HandleDismissPopup()
```

[Разбор связанной реализации](symbols-1603.md#sym-1602534)

Комментарий исходника

```
Callback for hiding the popup menu
```

<a id="sym-1602935"></a>

## SWebBrowserView::HandleMenuDismissed

Source/Runtime/WebBrowser/Public/SWebBrowserView.h, строка 376 · prototype

```
void SWebBrowserView::HandleMenuDismissed(TSharedRef<IMenu>)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602533)

Комментарий исходника

```
Callback from the popup menu notifiying it has been dismissed
```

<a id="sym-1602936"></a>

## SWebBrowserView::OnQueryPopupMethod

Source/Runtime/WebBrowser/Public/SWebBrowserView.h, строка 378 · function

```
FPopupMethodReply SWebBrowserView::OnQueryPopupMethod() const
```

AST · строки 378–383

```
380 Возвращает PopupMenuMethod.IsSet() ? FPopupMethodReply::UseMethod(PopupMenuMethod.GetValue()) : FPopupMethodReply::Unhandled()
```

<a id="sym-1602937"></a>

## SWebBrowserView::HandleWindowDeactivated

Source/Runtime/WebBrowser/Public/SWebBrowserView.h, строка 385 · prototype

```
void SWebBrowserView::HandleWindowDeactivated()
```

[Разбор связанной реализации](symbols-1603.md#sym-1602484)

<a id="sym-1602938"></a>

## SWebBrowserView::HandleWindowActivated

Source/Runtime/WebBrowser/Public/SWebBrowserView.h, строка 386 · prototype

```
void SWebBrowserView::HandleWindowActivated()
```

[Разбор связанной реализации](symbols-1603.md#sym-1602490)

<a id="sym-1602939"></a>

## SWebBrowserView::UnhandledKeyDown

Source/Runtime/WebBrowser/Public/SWebBrowserView.h, строка 387 · prototype

```
bool SWebBrowserView::UnhandledKeyDown(const FKeyEvent & KeyEvent)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602537)

<a id="sym-1602940"></a>

## SWebBrowserView::UnhandledKeyUp

Source/Runtime/WebBrowser/Public/SWebBrowserView.h, строка 388 · prototype

```
bool SWebBrowserView::UnhandledKeyUp(const FKeyEvent & KeyEvent)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602538)

<a id="sym-1602941"></a>

## SWebBrowserView::UnhandledKeyChar

Source/Runtime/WebBrowser/Public/SWebBrowserView.h, строка 389 · prototype

```
bool SWebBrowserView::UnhandledKeyChar(const FCharacterEvent & CharacterEvent)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602539)

<a id="sym-1602942"></a>

## SWebBrowserView::HandleDrag

Source/Runtime/WebBrowser/Public/SWebBrowserView.h, строка 391 · prototype

```
bool SWebBrowserView::HandleDrag(const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602536)

<a id="sym-1602943"></a>

## SWebBrowserView::HandleConsoleMessage

Source/Runtime/WebBrowser/Public/SWebBrowserView.h, строка 392 · prototype

```
void SWebBrowserView::HandleConsoleMessage(const FString & Message,const FString & Source,int32 Line,EWebBrowserConsoleLogSeverity Serverity)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602542)

<a id="sym-1602944"></a>

## SWebBrowserView::HandleSuppressContextMenu

Source/Runtime/WebBrowser/Public/SWebBrowserView.h, строка 481 · prototype

```
bool SWebBrowserView::HandleSuppressContextMenu()
```

[Разбор связанной реализации](symbols-1603.md#sym-1602535)

<a id="sym-1602945"></a>

## FWebBrowserInitSettings::FWebBrowserInitSettings

Source/Runtime/WebBrowser/Public/WebBrowserModule.h, строка 20 · prototype

```
FWebBrowserInitSettings::FWebBrowserInitSettings()
```

[Разбор связанной реализации](symbols-1603.md#sym-1602555)

Комментарий исходника

```
Default constructor. Initializes all members with default behavior values.
```

<a id="sym-1602946"></a>

## IWebBrowserModule::Get

Source/Runtime/WebBrowser/Public/WebBrowserModule.h, строка 37 · function

```
IWebBrowserModule & IWebBrowserModule::Get()
```

Границы Ctags · строки 37–40

```
39 Возвращает FModuleManager::LoadModuleChecked< IWebBrowserModule >("WebBrowser")
```

<a id="sym-1602947"></a>

## IWebBrowserModule::IsAvailable

Source/Runtime/WebBrowser/Public/WebBrowserModule.h, строка 47 · function

```
bool IWebBrowserModule::IsAvailable()
```

AST · строки 47–50

```
49 Возвращает FModuleManager::Get().IsModuleLoaded("WebBrowser")
```

<a id="sym-1602948"></a>

## IWebBrowserModule::MakeUserAgentApplication

Source/Runtime/WebBrowser/Public/WebBrowserModule.h, строка 60 · prototype

```
FString IWebBrowserModule::MakeUserAgentApplication(const FString & ApplicationName,const FString & ApplicationVersion=FString ())
```

[Разбор связанной реализации](symbols-1603.md#sym-1602554)

Комментарий исходника

```
Returns a string suitable for use as the application (or product) part of a browser's user agent string.
Includes the formatted application/product name and version, followed by the engine name and version.

@param ApplicationName the application/product name
@param ApplicationVersion the application/product version, will default to 1.0 if empty
@return The user agent application string
```

<a id="sym-1602949"></a>

## IWebBrowserModule::CustomInitialize

Source/Runtime/WebBrowser/Public/WebBrowserModule.h, строка 68 · prototype

```
bool IWebBrowserModule::CustomInitialize(const FWebBrowserInitSettings & WebBrowserInitSettings)
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602950"></a>

## IWebBrowserModule::GetSingleton

Source/Runtime/WebBrowser/Public/WebBrowserModule.h, строка 75 · prototype

```
IWebBrowserSingleton * IWebBrowserModule::GetSingleton()
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602951"></a>

## IWebBrowserModule::IsWebModuleAvailable

Source/Runtime/WebBrowser/Public/WebBrowserModule.h, строка 83 · prototype

```
bool IWebBrowserModule::IsWebModuleAvailable() const
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602952"></a>

## FWebBrowserViewport::FWebBrowserViewport

Source/Runtime/WebBrowser/Public/WebBrowserViewport.h, строка 26 · function

```
FWebBrowserViewport::FWebBrowserViewport(TSharedPtr<IWebBrowserWindow> InWebBrowserWindow,bool InIsPopup=false)
```

AST · строки 26–29

```
27 Инициализирует — : WebBrowserWindow(InWebBrowserWindow) , bIsPopup(InIsPopup)
29 Пустое тело функции.
```

<a id="sym-1602953"></a>

## FWebBrowserViewport::~FWebBrowserViewport

Source/Runtime/WebBrowser/Public/WebBrowserViewport.h, строка 34 · prototype

```
FWebBrowserViewport::~FWebBrowserViewport()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1602954"></a>

## FWebBrowserViewport::GetSize

Source/Runtime/WebBrowser/Public/WebBrowserViewport.h, строка 37 · prototype

```
FIntPoint FWebBrowserViewport::GetSize() const
```

[Разбор связанной реализации](symbols-1603.md#sym-1602628)

Комментарий исходника

```
ISlateViewport interface
```

<a id="sym-1602955"></a>

## FWebBrowserViewport::GetViewportRenderTargetTexture

Source/Runtime/WebBrowser/Public/WebBrowserViewport.h, строка 38 · prototype

```
FSlateShaderResource * FWebBrowserViewport::GetViewportRenderTargetTexture() const
```

[Разбор связанной реализации](symbols-1603.md#sym-1602629)

<a id="sym-1602956"></a>

## FWebBrowserViewport::Tick

Source/Runtime/WebBrowser/Public/WebBrowserViewport.h, строка 39 · prototype

```
void FWebBrowserViewport::Tick(const FGeometry & AllottedGeometry,double InCurrentTime,float DeltaTime)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602630)

<a id="sym-1602957"></a>

## FWebBrowserViewport::RequiresVsync

Source/Runtime/WebBrowser/Public/WebBrowserViewport.h, строка 40 · prototype

```
bool FWebBrowserViewport::RequiresVsync() const
```

[Разбор связанной реализации](symbols-1603.md#sym-1602631)

<a id="sym-1602958"></a>

## FWebBrowserViewport::OnCursorQuery

Source/Runtime/WebBrowser/Public/WebBrowserViewport.h, строка 41 · prototype

```
FCursorReply FWebBrowserViewport::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602632)

<a id="sym-1602959"></a>

## FWebBrowserViewport::OnMouseButtonDown

Source/Runtime/WebBrowser/Public/WebBrowserViewport.h, строка 42 · prototype

```
FReply FWebBrowserViewport::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602633)

<a id="sym-1602960"></a>

## FWebBrowserViewport::OnMouseButtonUp

Source/Runtime/WebBrowser/Public/WebBrowserViewport.h, строка 43 · prototype

```
FReply FWebBrowserViewport::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602634)

<a id="sym-1602961"></a>

## FWebBrowserViewport::OnMouseEnter

Source/Runtime/WebBrowser/Public/WebBrowserViewport.h, строка 44 · prototype

```
void FWebBrowserViewport::OnMouseEnter(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602635)

<a id="sym-1602962"></a>

## FWebBrowserViewport::OnMouseLeave

Source/Runtime/WebBrowser/Public/WebBrowserViewport.h, строка 45 · prototype

```
void FWebBrowserViewport::OnMouseLeave(const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602636)

<a id="sym-1602963"></a>

## FWebBrowserViewport::OnMouseMove

Source/Runtime/WebBrowser/Public/WebBrowserViewport.h, строка 46 · prototype

```
FReply FWebBrowserViewport::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602637)

<a id="sym-1602964"></a>

## FWebBrowserViewport::OnMouseWheel

Source/Runtime/WebBrowser/Public/WebBrowserViewport.h, строка 47 · prototype

```
FReply FWebBrowserViewport::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602638)

<a id="sym-1602965"></a>

## FWebBrowserViewport::OnTouchGesture

Source/Runtime/WebBrowser/Public/WebBrowserViewport.h, строка 48 · prototype

```
FReply FWebBrowserViewport::OnTouchGesture(const FGeometry & MyGeometry,const FPointerEvent & GestureEvent)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602639)

<a id="sym-1602966"></a>

## FWebBrowserViewport::OnMouseButtonDoubleClick

Source/Runtime/WebBrowser/Public/WebBrowserViewport.h, строка 49 · prototype

```
FReply FWebBrowserViewport::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602640)

<a id="sym-1602967"></a>

## FWebBrowserViewport::OnKeyDown

Source/Runtime/WebBrowser/Public/WebBrowserViewport.h, строка 50 · prototype

```
FReply FWebBrowserViewport::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602641)

<a id="sym-1602968"></a>

## FWebBrowserViewport::OnKeyUp

Source/Runtime/WebBrowser/Public/WebBrowserViewport.h, строка 51 · prototype

```
FReply FWebBrowserViewport::OnKeyUp(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602642)

<a id="sym-1602969"></a>

## FWebBrowserViewport::OnKeyChar

Source/Runtime/WebBrowser/Public/WebBrowserViewport.h, строка 52 · prototype

```
FReply FWebBrowserViewport::OnKeyChar(const FGeometry & MyGeometry,const FCharacterEvent & InCharacterEvent)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602643)

<a id="sym-1602970"></a>

## FWebBrowserViewport::OnFocusReceived

Source/Runtime/WebBrowser/Public/WebBrowserViewport.h, строка 53 · prototype

```
FReply FWebBrowserViewport::OnFocusReceived(const FFocusEvent & InFocusEvent)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602644)

<a id="sym-1602971"></a>

## FWebBrowserViewport::OnFocusLost

Source/Runtime/WebBrowser/Public/WebBrowserViewport.h, строка 54 · prototype

```
void FWebBrowserViewport::OnFocusLost(const FFocusEvent & InFocusEvent)
```

[Разбор связанной реализации](symbols-1603.md#sym-1602645)

<a id="sym-1602972"></a>

## FWebJSParam::IStructWrapper::~IStructWrapper

Source/Runtime/WebBrowser/Public/WebJSFunction.h, строка 30 · prototype

```
FWebJSParam::IStructWrapper::~IStructWrapper()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1602973"></a>

## FWebJSParam::IStructWrapper::GetTypeInfo

Source/Runtime/WebBrowser/Public/WebJSFunction.h, строка 31 · prototype

```
UStruct * FWebJSParam::IStructWrapper::GetTypeInfo()
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602974"></a>

## FWebJSParam::IStructWrapper::GetData

Source/Runtime/WebBrowser/Public/WebJSFunction.h, строка 32 · prototype

```
const void * FWebJSParam::IStructWrapper::GetData()
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602975"></a>

## FWebJSParam::IStructWrapper::Clone

Source/Runtime/WebBrowser/Public/WebJSFunction.h, строка 33 · prototype

```
IStructWrapper * FWebJSParam::IStructWrapper::Clone()
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1602976"></a>

## FWebJSParam::FStructWrapper::FStructWrapper

Source/Runtime/WebBrowser/Public/WebJSFunction.h, строка 40 · function

```
FWebJSParam::FStructWrapper::FStructWrapper(const T & InValue)
```

AST · строки 40–42

```
41 Инициализирует — : StructValue(InValue)
42 Пустое тело функции.
```

<a id="sym-1602977"></a>

## FWebJSParam::FStructWrapper::~FStructWrapper

Source/Runtime/WebBrowser/Public/WebJSFunction.h, строка 43 · prototype

```
FWebJSParam::FStructWrapper::~FStructWrapper()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1602978"></a>

## FWebJSParam::FStructWrapper::GetTypeInfo

Source/Runtime/WebBrowser/Public/WebJSFunction.h, строка 44 · function

```
UStruct * FWebJSParam::FStructWrapper::GetTypeInfo()
```

Возвращает результат T::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–47

```
46 Возвращает T::StaticStruct()
```

<a id="sym-1602979"></a>

## FWebJSParam::FStructWrapper::GetData

Source/Runtime/WebBrowser/Public/WebJSFunction.h, строка 48 · function

```
const void * FWebJSParam::FStructWrapper::GetData()
```

Применяет унарный оператор & к StructValue и возвращает результат.

AST · строки 48–51

```
50 Возвращает &StructValue
```

<a id="sym-1602980"></a>

## FWebJSParam::FStructWrapper::Clone

Source/Runtime/WebBrowser/Public/WebJSFunction.h, строка 52 · function

```
IStructWrapper * FWebJSParam::FStructWrapper::Clone()
```

AST · строки 52–55

```
54 Возвращает new FStructWrapper<T>(StructValue)
```

<a id="sym-1602981"></a>

## FWebJSParam::FWebJSParam

Source/Runtime/WebBrowser/Public/WebJSFunction.h, строка 58 · function

```
FWebJSParam::FWebJSParam()
```

AST · строки 58–58

```
58 Инициализирует — : Tag(PTYPE_NULL)
58 Пустое тело функции.
```

<a id="sym-1602982"></a>

## FWebJSParam::FWebJSParam

Source/Runtime/WebBrowser/Public/WebJSFunction.h, строка 59 · function

```
FWebJSParam::FWebJSParam(bool Value)
```

AST · строки 59–59

```
59 Инициализирует — : Tag(PTYPE_BOOL), BoolValue(Value)
59 Пустое тело функции.
```

<a id="sym-1602983"></a>

## FWebJSParam::FWebJSParam

Source/Runtime/WebBrowser/Public/WebJSFunction.h, строка 60 · function

```
FWebJSParam::FWebJSParam(int8 Value)
```

AST · строки 60–60

```
60 Инициализирует — : Tag(PTYPE_INT), IntValue(Value)
60 Пустое тело функции.
```

<a id="sym-1602984"></a>

## FWebJSParam::FWebJSParam

Source/Runtime/WebBrowser/Public/WebJSFunction.h, строка 61 · function

```
FWebJSParam::FWebJSParam(int16 Value)
```

AST · строки 61–61

```
61 Инициализирует — : Tag(PTYPE_INT), IntValue(Value)
61 Пустое тело функции.
```

<a id="sym-1602985"></a>

## FWebJSParam::FWebJSParam

Source/Runtime/WebBrowser/Public/WebJSFunction.h, строка 62 · function

```
FWebJSParam::FWebJSParam(int32 Value)
```

AST · строки 62–62

```
62 Инициализирует — : Tag(PTYPE_INT), IntValue(Value)
62 Пустое тело функции.
```

<a id="sym-1602986"></a>

## FWebJSParam::FWebJSParam

Source/Runtime/WebBrowser/Public/WebJSFunction.h, строка 63 · function

```
FWebJSParam::FWebJSParam(uint8 Value)
```

AST · строки 63–63

```
63 Инициализирует — : Tag(PTYPE_INT), IntValue(Value)
63 Пустое тело функции.
```

<a id="sym-1602987"></a>

## FWebJSParam::FWebJSParam

Source/Runtime/WebBrowser/Public/WebJSFunction.h, строка 64 · function

```
FWebJSParam::FWebJSParam(uint16 Value)
```

AST · строки 64–64

```
64 Инициализирует — : Tag(PTYPE_INT), IntValue(Value)
64 Пустое тело функции.
```

<a id="sym-1602988"></a>

## FWebJSParam::FWebJSParam

Source/Runtime/WebBrowser/Public/WebJSFunction.h, строка 65 · function

```
FWebJSParam::FWebJSParam(uint32 Value)
```

AST · строки 65–65

```
65 Инициализирует — : Tag(PTYPE_DOUBLE), DoubleValue(Value)
65 Пустое тело функции.
```

<a id="sym-1602989"></a>

## FWebJSParam::FWebJSParam

Source/Runtime/WebBrowser/Public/WebJSFunction.h, строка 66 · function

```
FWebJSParam::FWebJSParam(int64 Value)
```

AST · строки 66–66

```
66 Инициализирует — : Tag(PTYPE_DOUBLE), DoubleValue(Value)
66 Пустое тело функции.
```

<a id="sym-1602990"></a>

## FWebJSParam::FWebJSParam

Source/Runtime/WebBrowser/Public/WebJSFunction.h, строка 67 · function

```
FWebJSParam::FWebJSParam(uint64 Value)
```

AST · строки 67–67

```
67 Инициализирует — : Tag(PTYPE_DOUBLE), DoubleValue(Value)
67 Пустое тело функции.
```

<a id="sym-1602991"></a>

## FWebJSParam::FWebJSParam

Source/Runtime/WebBrowser/Public/WebJSFunction.h, строка 68 · function

```
FWebJSParam::FWebJSParam(double Value)
```

AST · строки 68–68

```
68 Инициализирует — : Tag(PTYPE_DOUBLE), DoubleValue(Value)
68 Пустое тело функции.
```

<a id="sym-1602992"></a>

## FWebJSParam::FWebJSParam

Source/Runtime/WebBrowser/Public/WebJSFunction.h, строка 69 · function

```
FWebJSParam::FWebJSParam(float Value)
```

AST · строки 69–69

```
69 Инициализирует — : Tag(PTYPE_DOUBLE), DoubleValue(Value)
69 Пустое тело функции.
```

<a id="sym-1602993"></a>

## FWebJSParam::FWebJSParam

Source/Runtime/WebBrowser/Public/WebJSFunction.h, строка 70 · function

```
FWebJSParam::FWebJSParam(const FString & Value)
```

AST · строки 70–70

```
70 Инициализирует — : Tag(PTYPE_STRING), StringValue(new FString(Value))
70 Пустое тело функции.
```

<a id="sym-1602994"></a>

## FWebJSParam::FWebJSParam

Source/Runtime/WebBrowser/Public/WebJSFunction.h, строка 71 · function

```
FWebJSParam::FWebJSParam(const FText & Value)
```

AST · строки 71–71

```
71 Инициализирует — : Tag(PTYPE_STRING), StringValue(new FString(Value.ToString()))
71 Пустое тело функции.
```

<a id="sym-1602995"></a>

## FWebJSParam::FWebJSParam

Source/Runtime/WebBrowser/Public/WebJSFunction.h, строка 72 · function

```
FWebJSParam::FWebJSParam(const FName & Value)
```

AST · строки 72–72

```
72 Инициализирует — : Tag(PTYPE_STRING), StringValue(new FString(Value.ToString()))
72 Пустое тело функции.
```

<a id="sym-1602996"></a>

## FWebJSParam::FWebJSParam

Source/Runtime/WebBrowser/Public/WebJSFunction.h, строка 73 · function

```
FWebJSParam::FWebJSParam(const TCHAR * Value)
```

AST · строки 73–73

```
73 Инициализирует — : Tag(PTYPE_STRING), StringValue(new FString(Value))
73 Пустое тело функции.
```

<a id="sym-1602997"></a>

## FWebJSParam::FWebJSParam

Source/Runtime/WebBrowser/Public/WebJSFunction.h, строка 74 · function

```
FWebJSParam::FWebJSParam(UObject * Value)
```

AST · строки 74–74

```
74 Инициализирует — : Tag(PTYPE_OBJECT), ObjectValue(Value)
74 Пустое тело функции.
```

<a id="sym-1602998"></a>

## FWebJSParam::FWebJSParam

Source/Runtime/WebBrowser/Public/WebJSFunction.h, строка 75 · function

```
FWebJSParam::FWebJSParam(const T & Value,typename TEnableIf<!TIsPointer<T>::Value,UStruct>::Type * InTypeInfo=T::StaticStruct ())
```

AST · строки 75–79

```
77 Инициализирует — : Tag(PTYPE_STRUCT) , StructValue(new FStructWrapper<T>(Value))
79 Пустое тело функции.
```

<a id="sym-1602999"></a>

## FWebJSParam::FWebJSParam

Source/Runtime/WebBrowser/Public/WebJSFunction.h, строка 80 · function

```
FWebJSParam::FWebJSParam(const TArray<T> & Value)
```

AST · строки 80–89

```
81 Инициализирует — : Tag(PTYPE_ARRAY)
83 Записывает в ArrayValue значение new TArray<FWebJSParam>()
84 Вызывает ArrayValue->Reserve(Value.Num())
85 Перебор — for(T Item : Value)
87   Вызывает ArrayValue->Add(FWebJSParam(Item))
```

<a id="sym-1603000"></a>

## FWebJSParam::FWebJSParam

Source/Runtime/WebBrowser/Public/WebJSFunction.h, строка 90 · function

```
FWebJSParam::FWebJSParam(const TMap<FString,T> & Value)
```

AST · строки 90–99

```
91 Инициализирует — : Tag(PTYPE_MAP)
93 Записывает в MapValue значение new TMap<FString, FWebJSParam>()
94 Вызывает MapValue->Reserve(Value.Num())
95 Перебор — for(const auto& Pair : Value)
97   Вызывает MapValue->Add(Pair.Key, FWebJSParam(Pair.Value))
```

