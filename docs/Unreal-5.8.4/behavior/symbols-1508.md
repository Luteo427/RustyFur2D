# Записи 1507001–1508000

[По модулям](README.md) · [Предыдущий том](symbols-1507.md) · [Следующий том](symbols-1509.md)

<a id="sym-1507001"></a>

## AndroidEGL::GetCurrentSurface

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.h, строка 213 · prototype

```
EGLSurface AndroidEGL::GetCurrentSurface(EGLint readdraw)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506931)

<a id="sym-1507002"></a>

## AndroidEGL::SetCurrentRenderingContext

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.h, строка 216 · prototype

```
void AndroidEGL::SetCurrentRenderingContext(FPlatformOpenGLSurfaceContext * InSurface)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506940)

<a id="sym-1507003"></a>

## AndroidEGL::ThreadHasRenderingContext

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.h, строка 217 · prototype

```
bool AndroidEGL::ThreadHasRenderingContext()
```

[Разбор связанной реализации](symbols-1507.md#sym-1506943)

<a id="sym-1507004"></a>

## AndroidEGL::GetRenderingContext

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.h, строка 218 · prototype

```
FPlatformOpenGLContext * AndroidEGL::GetRenderingContext()
```

[Разбор связанной реализации](symbols-1507.md#sym-1506944)

<a id="sym-1507005"></a>

## AndroidEGL::GetSupportsNoErrorContext

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.h, строка 220 · prototype

```
bool AndroidEGL::GetSupportsNoErrorContext()
```

[Разбор связанной реализации](symbols-1507.md#sym-1506945)

<a id="sym-1507006"></a>

## AndroidEGL::SetRenderContextWindowSurface

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.h, строка 223 · prototype

```
void AndroidEGL::SetRenderContextWindowSurface(const TOptional<FAndroidWindow::FNativeAccessor> & WindowHandle)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506917)

Комментарий исходника

```
recreate the EGL surface for the current hardware window.
```

<a id="sym-1507007"></a>

## AndroidEGL::RefreshWindowSize

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.h, строка 226 · prototype

```
void AndroidEGL::RefreshWindowSize(const TOptional<FAndroidWindow::FNativeAccessor> & WindowContainer)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506949)

Комментарий исходника

```
Called from game thread when a window is reinited.
```

<a id="sym-1507008"></a>

## AndroidEGL::IsUsingWindowedSurface

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.h, строка 229 · prototype

```
bool AndroidEGL::IsUsingWindowedSurface() const
```

[Разбор связанной реализации](symbols-1507.md#sym-1506935)

Комментарий исходника

```
true if the current surface is associated with a window.
```

<a id="sym-1507009"></a>

## AndroidEGL::CreateSurfaceContextFromWindow

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.h, строка 231 · prototype

```
FPlatformOpenGLSurfaceContext * AndroidEGL::CreateSurfaceContextFromWindow(FAndroidWindow * InWindow)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506905)

<a id="sym-1507010"></a>

## AndroidEGL::FindSurfaceContextFromWindow

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.h, строка 232 · prototype

```
FPlatformOpenGLSurfaceContext * AndroidEGL::FindSurfaceContextFromWindow(FAndroidWindow * InWindow)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506904)

<a id="sym-1507011"></a>

## AndroidEGL::DestroySurfaceContext

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.h, строка 233 · prototype

```
void AndroidEGL::DestroySurfaceContext(FPlatformOpenGLSurfaceContext * SurfaceContext)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506906)

<a id="sym-1507012"></a>

## AndroidEGL::AndroidEGL

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.h, строка 236 · prototype

```
AndroidEGL::AndroidEGL()
```

[Разбор связанной реализации](symbols-1507.md#sym-1506908)

<a id="sym-1507013"></a>

## AndroidEGL::InitEGL

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.h, строка 240 · prototype

```
void AndroidEGL::InitEGL(APIVariant API)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506915)

<a id="sym-1507014"></a>

## AndroidEGL::TerminateEGL

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.h, строка 241 · prototype

```
void AndroidEGL::TerminateEGL()
```

[Разбор связанной реализации](symbols-1507.md#sym-1506911)

<a id="sym-1507015"></a>

## AndroidEGL::CreateEGLRenderSurface

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.h, строка 243 · prototype

```
void AndroidEGL::CreateEGLRenderSurface(FPlatformOpenGLSurfaceContext * Surface,bool bCreateWndSurface)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506914)

<a id="sym-1507016"></a>

## AndroidEGL::DestroyRenderSurface

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.h, строка 244 · prototype

```
void AndroidEGL::DestroyRenderSurface(FPlatformOpenGLSurfaceContext * Surface)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506910)

<a id="sym-1507017"></a>

## AndroidEGL::InitContexts

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.h, строка 246 · prototype

```
bool AndroidEGL::InitContexts()
```

[Разбор связанной реализации](symbols-1507.md#sym-1506938)

<a id="sym-1507018"></a>

## AndroidEGL::DestroyContext

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.h, строка 247 · prototype

```
void AndroidEGL::DestroyContext(EGLContext InContext)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506926)

<a id="sym-1507019"></a>

## AndroidEGL::ResetDisplay

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.h, строка 249 · prototype

```
void AndroidEGL::ResetDisplay()
```

[Разбор связанной реализации](symbols-1507.md#sym-1506909)

<a id="sym-1507020"></a>

## AndroidEGL::ResetInternal

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.h, строка 253 · prototype

```
void AndroidEGL::ResetInternal()
```

[Разбор связанной реализации](symbols-1507.md#sym-1506913)

<a id="sym-1507021"></a>

## AndroidEGL::LogConfigInfo

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.h, строка 254 · prototype

```
void AndroidEGL::LogConfigInfo(EGLConfig EGLConfigInfo)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506953)

<a id="sym-1507022"></a>

## AndroidEGL::ResizeRenderContextSurface

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.h, строка 257 · prototype

```
void AndroidEGL::ResizeRenderContextSurface(FPlatformOpenGLSurfaceContext * Surface)
```

[Разбор связанной реализации](symbols-1507.md#sym-1506918)

Комментарий исходника

```
Actual Update to the egl surface to match the GT's requested size.
```

<a id="sym-1507023"></a>

## VerifyEGLResult

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.h, строка 280 · function

```
void VerifyEGLResult(EGLint ErrorCode,const TCHAR * Msg1,const TCHAR * Msg2,const TCHAR * Filename,uint32 Line)
```

AST · строки 280–308

```
282 Если (ErrorCode != EGL_SUCCESS)
284   Объявляет — static const TCHAR* EGLErrorStrings[] = { TEXT("EGL_NOT_INITIALIZED"), TEXT("EGL_BAD_ACCESS"), TEXT("EGL_BAD_ALLOC"), TEXT("EGL_BAD_ATTRIBUTE"), TEXT("EGL_BAD_CONFIG"), TEXT("EGL_BAD_CONTEXT"), TEXT("EGL_BAD_CURRENT_SURFACE"), TEXT("EGL_BAD_DISPLAY"), TEXT("EGL_BAD_MATCH"), TEXT("EGL_BAD_NATIVE_PIXMAP"), TEXT("EGL_BAD_NATIVE_WINDOW"), TEXT("EGL_BAD_PARAMETER"), TEXT("EGL_BAD_SURFACE"), TEXT("EGL_CONTEXT_LOST"), TEXT("UNKNOWN EGL ERROR") };
303   Объявляет — uint32 ErrorIndex = FMath::Min<uint32>(ErrorCode - EGL_SUCCESS, UE_ARRAY_COUNT(EGLErrorStrings) - 1);
304   Вызывает UE_LOGF(LogRHI, Warning, "%ls(%u): %ls%ls failed with error %ls (0x%x)", Filename, Line, Msg1, Msg2, EGLErrorStrings[ErrorIndex], ErrorCode)
306   Вызывает check(0)
```

<a id="sym-1507024"></a>

## FEGLErrorScope::FEGLErrorScope

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.h, строка 313 · function

```
FEGLErrorScope::FEGLErrorScope(const TCHAR * InFunctionName,const TCHAR * InFilename,const uint32 InLine)
```

AST · строки 313–325

```
317 Инициализирует — : FunctionName(InFunctionName) , Filename(InFilename) , Line(InLine)
321 Ветка препроцессора — #if ENABLE_VERIFY_EGL_TRACE
322   Вызывает UE_LOGF(LogRHI, Log, "EGL log before %ls(%d): %ls", InFilename, InLine, InFunctionName)
324 Вызывает CheckForErrors(TEXT("Before "))
```

<a id="sym-1507025"></a>

## FEGLErrorScope::~FEGLErrorScope

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.h, строка 327 · function

```
FEGLErrorScope::~FEGLErrorScope()
```

AST · строки 327–333

```
329 Ветка препроцессора — #if ENABLE_VERIFY_EGL_TRACE
330   Вызывает UE_LOGF(LogRHI, Log, "EGL log after  %ls(%d): %ls", Filename, Line, FunctionName)
332 Вызывает CheckForErrors(TEXT("After "))
```

<a id="sym-1507026"></a>

## FEGLErrorScope::CheckForErrors

Source/Runtime/OpenGLDrv/Private/Android/AndroidEGL.h, строка 340 · function

```
void FEGLErrorScope::CheckForErrors(const TCHAR * PrefixString)
```

AST · строки 340–343

```
342 Вызывает VerifyEGLResult(eglGetError(), PrefixString, FunctionName, Filename, Line)
```

<a id="sym-1507027"></a>

## UE::Jni::FBitmapRendererLegacy::nativeClearCachedAttributeState

Source/Runtime/OpenGLDrv/Private/Android/AndroidJniBitmapRendererLegacy.h, строка 15 · prototype

```
void JNICALL UE::Jni::FBitmapRendererLegacy::nativeClearCachedAttributeState(JNIEnv * jenv,jobject thiz,jint PositionAttrib,jint TexCoordsAttrib)
```

[Разбор связанной реализации](symbols-1508.md#sym-1507575)

<a id="sym-1507028"></a>

## FPlatformOpenGLDevice::SetCurrentRenderingContext

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGL.cpp, строка 49 · prototype

```
void FPlatformOpenGLDevice::SetCurrentRenderingContext()
```

[Разбор связанной реализации](symbols-1508.md#sym-1507071)

<a id="sym-1507029"></a>

## FPlatformOpenGLDevice::FPlatformOpenGLDevice

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGL.cpp, строка 51 · prototype

```
FPlatformOpenGLDevice::FPlatformOpenGLDevice()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1508.md#sym-1507034) · [вариант 2](symbols-1508.md#sym-1507172) · [вариант 3](symbols-1509.md#sym-1508834)

<a id="sym-1507030"></a>

## FPlatformOpenGLDevice::~FPlatformOpenGLDevice

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGL.cpp, строка 52 · prototype

```
FPlatformOpenGLDevice::~FPlatformOpenGLDevice()
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1508.md#sym-1507033) · [вариант 2](symbols-1508.md#sym-1507173) · [вариант 3](symbols-1509.md#sym-1508835)

<a id="sym-1507031"></a>

## FPlatformOpenGLDevice::Init

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGL.cpp, строка 53 · prototype

```
void FPlatformOpenGLDevice::Init()
```

[Разбор связанной реализации](symbols-1508.md#sym-1507039)

<a id="sym-1507032"></a>

## FPlatformOpenGLDevice::LoadEXT

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGL.cpp, строка 54 · prototype

```
void FPlatformOpenGLDevice::LoadEXT()
```

[Разбор связанной реализации](symbols-1508.md#sym-1507058)

<a id="sym-1507033"></a>

## FPlatformOpenGLDevice::~FPlatformOpenGLDevice

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGL.cpp, строка 58 · function

```
FPlatformOpenGLDevice::~FPlatformOpenGLDevice()
```

Внешние ветви препроцессора по исходному тексту

```
#if USE_ANDROID_OPENGL
```

AST · строки 58–63

```
60 Вызывает FPlatformRHIFramePacer::Destroy()
62 Вызывает FAndroidAppEntry::ReleaseEGL()
```

<a id="sym-1507034"></a>

## FPlatformOpenGLDevice::FPlatformOpenGLDevice

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGL.cpp, строка 65 · function

```
FPlatformOpenGLDevice::FPlatformOpenGLDevice()
```

Внешние ветви препроцессора по исходному тексту

```
#if USE_ANDROID_OPENGL
```

AST · строки 65–67

```
66 Пустое тело функции.
```

<a id="sym-1507035"></a>

## AndroidThunkCpp_IsXRImmersiveHMDApplication

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGL.cpp, строка 70 · prototype

```
bool AndroidThunkCpp_IsXRImmersiveHMDApplication()
```

Комментарий исходника

```
call out to JNI to see if the application was packaged for Oculus Mobile
```

<a id="sym-1507036"></a>

## IsInAndroidEventThread

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGL.cpp, строка 77 · prototype

```
bool IsInAndroidEventThread()
```

Реализация для этой записи пока не установлена.

<a id="sym-1507037"></a>

## FOpenGLRemoteGLProgramCompileJNI::Init

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGL.cpp, строка 102 · function

```
void FOpenGLRemoteGLProgramCompileJNI::Init(JNIEnv * Env)
```

AST · строки 102–144

```
113 Вызывает check(OGLServiceAccessor == 0)
114 Записывает в OGLServiceAccessor значение AndroidJavaEnv::FindJavaClassGlobalRef("com/epicgames/unreal/psoservices/PSOProgramServiceAccessor")
115 Вызывает CHECK_JNI_EXCEPTIONS(Env)
116 Если (OGLServiceAccessor)
118   Записывает в DispatchProgramLink значение FJavaWrapper::FindStaticMethod(Env, OGLServiceAccessor, "AndroidThunkJava_OGLRemoteProgramLink", "([BJLjava/lang/String;Ljava/lang/String;Ljava/lang/String;Z)Lcom/epicgames/unreal/psoservices/PSOProgramServiceAccessor$JNIProgramLinkResponse;", false)
119   Вызывает CHECK_JNI_EXCEPTIONS(Env)
120   Записывает в StartRemoteProgramLink значение FJavaWrapper::FindStaticMethod(Env, OGLServiceAccessor, "AndroidThunkJava_StartRemoteProgramLink", "(IZZ)Z", false)
121   Вызывает CHECK_JNI_EXCEPTIONS(Env)
122   Записывает в StopRemoteProgramLink значение FJavaWrapper::FindStaticMethod(Env, OGLServiceAccessor, "AndroidThunkJava_StopRemoteProgramLink", "()V", false)
123   Вызывает CHECK_JNI_EXCEPTIONS(Env)
124   Записывает в AreProgramServicesReady значение FJavaWrapper::FindStaticMethod(Env, OGLServiceAccessor, "AndroidThunkJava_AreProgramServicesReady", "()Z", false)
125   Вызывает CHECK_JNI_EXCEPTIONS(Env)
126   Записывает в HaveServicesFailed значение FJavaWrapper::FindStaticMethod(Env, OGLServiceAccessor, "AndroidThunkJava_HaveServicesFailed", "()Z", false)
127   Вызывает CHECK_JNI_EXCEPTIONS(Env)
128   Записывает в ProgramResponseClass значение AndroidJavaEnv::FindJavaClassGlobalRef("com/epicgames/unreal/psoservices/PSOProgramServiceAccessor$JNIProgramLinkResponse")
129   Вызывает CHECK_JNI_EXCEPTIONS(Env)
130   Записывает в ProgramResponse_SuccessField значение FJavaWrapper::FindField(Env, ProgramResponseClass, "bCompileSuccess", "Z", true)
131   Вызывает CHECK_JNI_EXCEPTIONS(Env)
132   Записывает в ProgramResponse_CompiledBinaryField значение FJavaWrapper::FindField(Env, ProgramResponseClass, "CompiledProgram", "[B", true)
133   Вызывает CHECK_JNI_EXCEPTIONS(Env)
134   Записывает в ProgramResponse_ErrorField значение FJavaWrapper::FindField(Env, ProgramResponseClass, "ErrorMessage", "Ljava/lang/String;", true)
135   Вызывает CHECK_JNI_EXCEPTIONS(Env)
136   Записывает в ProgramResponse_SHMOutputHandleField значение FJavaWrapper::FindField(Env, ProgramResponseClass, "SHMOutputHandle", "I", true)
137   Вызывает CHECK_JNI_EXCEPTIONS(Env)
138   Записывает в ProgramResponse_CompilationDurationField значение FJavaWrapper::FindField(Env, ProgramResponseClass, "CompilationDuration", "F", true)
139   Вызывает CHECK_JNI_EXCEPTIONS(Env)
142 Записывает в bAllFound значение OGLServiceAccessor && DispatchProgramLink && StartRemoteProgramLink && StopRemoteProgramLink && AreProgramServicesReady && HaveServicesFailed && ProgramResponseClass && ProgramResponse_SuccessField && ProgramResponse_CompiledBinaryField && ProgramResponse_ErrorField && ProgramResponse_SHMOutputHandleField && ProgramResponse_CompilationDurationField
143 Вызывает UE_CLOGF(!bAllFound, LogRHI, Fatal, "Failed to find JNI GL remote program compiler.")
```

<a id="sym-1507038"></a>

## AreAndroidOpenGLRemoteCompileServicesAvailable

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGL.cpp, строка 147 · function

```
bool AreAndroidOpenGLRemoteCompileServicesAvailable()
```

AST · строки 147–162

```
149 Объявляет — static int RemoteCompileService = -1;
150 Если (RemoteCompileService == -1)
152   Объявляет — const FString* ConfigRulesDisableProgramCompileServices = FAndroidMisc::GetConfigRulesVariable(TEXT("DisableProgramCompileServices"));
153   Объявляет — bool bConfigRulesDisableProgramCompileServices = ConfigRulesDisableProgramCompileServices && ConfigRulesDisableProgramCompileServices->Equals("true", ESearchCase::IgnoreCase);
154   Объявляет — static const auto CVarBinaryProgramCache = IConsoleManager::Get().FindConsoleVariable(TEXT("r.ProgramBinaryCache.Enable"));
155   Объявляет — static const auto CVarNumRemoteProgramCompileServices = IConsoleManager::Get().FindConsoleVariable(TEXT("Android.OpenGL.NumRemoteProgramCompileServices"));
157   Записывает в RemoteCompileService значение !bConfigRulesDisableProgramCompileServices && OpenGLRemoteGLProgramCompileJNI.bAllFound && (CVarBinaryProgramCache->GetInt() != 0) && (CVarNumRemoteProgramCompileServices->GetInt() > 0)
158   Вызывает FGenericCrashContext::SetEngineData(TEXT("Android.PSOService"), RemoteCompileService == 0? TEXT("disabled") : TEXT("enabled"))
159   Вызывает UE_CLOGF(!RemoteCompileService, LogRHI, Log, "Remote PSO services disabled: (%d, %d, %d, %d)", bConfigRulesDisableProgramCompileServices, OpenGLRemoteGLProgramCompileJNI.bAllFound, CVarBinaryProgramCache->GetInt(), CVarNumRemoteProgramCompileServices->GetInt())
161 Возвращает RemoteCompileService
```

<a id="sym-1507039"></a>

## FPlatformOpenGLDevice::Init

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGL.cpp, строка 164 · function

```
void FPlatformOpenGLDevice::Init()
```

AST · строки 164–316

```
167 Вызывает FPlatformRHIFramePacer::Init(new FAndroidOpenGLFramePacer())
169 Объявляет — extern void InitDebugContext();
171 Записывает в bRunningUnderRenderDoc значение glIsEnabled(GL_DEBUG_TOOL_EXT) != GL_FALSE
173 Вызывает FPlatformMisc::LowLevelOutputDebugString(TEXT("FPlatformOpenGLDevice:Init"))
174 Объявляет — bool bCreateSurface = !AndroidThunkCpp_IsXRImmersiveHMDApplication();
176 Вызывает LoadEXT()
177 Вызывает PlatformRenderingContextSetup(this)
178 Вызывает InitDebugContext()
180 Вызывает VERIFY_GL_SCOPE()
182 Объявляет — GLuint* DefaultVao = &AndroidEGL::GetInstance()->GetRenderingContext()->DefaultVertexArrayObject;
184 Если (*DefaultVao == 0)
186   Вызывает glGenVertexArrays(1, DefaultVao)
187   Вызывает glBindVertexArray(*DefaultVao)
190 Вызывает InitDefaultGLContextState()
193 Объявляет — FPlatformOpenGLSurfaceContext* GLSurfaceContext = AndroidEGL::GetInstance()->FindSurfaceContextFromWindow(nullptr);
194 Вызывает AndroidEGL::GetInstance()->InitBackBuffer(GLSurfaceContext)
195 Если (!FAndroidMisc::UseNewWindowBehavior())
198   Вызывает check(GLSurfaceContext)
199   Записывает в GLSurfaceContext->Window значение (ANativeWindow*)FAndroidWindow::GetHardwareWindow_EventThread()
200   Вызывает AndroidEGL::GetInstance()->InitRenderSurface(false, true, GLSurfaceContext)
202 Иначе
205   Вызывает AndroidEGL::GetInstance()->InitRenderSurface(false, false, GLSurfaceContext)
208 Вызывает OpenGLRemoteGLProgramCompileJNI.Init(FAndroidApplication::GetJavaEnv())
212 Записывает в GRHISupportsAsyncPipelinePrecompile значение AreAndroidOpenGLRemoteCompileServicesAvailable()
214 Ветка препроцессора — #if USE_ANDROID_OPENGL_SWAPPY
215   Объявляет — bool bIsSwappyEnabled = FAndroidPlatformRHIFramePacer::CVarUseSwappyForFramePacing.GetValueOnAnyThread() == 1;
218   Если (bIsSwappyEnabled)
220     Объявляет — IConsoleVariable* CVarAndroidSupportsTimestampQueries = IConsoleManager::Get().FindConsoleVariable(TEXT("r.Android.SupportsTimestampQueries"));
221     Объявляет — IConsoleVariable* CVarAndroidSupportsDynamicResolution = IConsoleManager::Get().FindConsoleVariable(TEXT("r.Android.SupportsDynamicResolution"));
223     Объявляет — bool bSupportsTimestampQueries = CVarAndroidSupportsTimestampQueries != nullptr && CVarAndroidSupportsTimestampQueries->GetBool();
224     Объявляет — bool bSupportsDynamicResolution = CVarAndroidSupportsDynamicResolution != nullptr && CVarAndroidSupportsDynamicResolution->GetBool();
226     Записывает в GRHISupportsDynamicResolution значение bSupportsDynamicResolution
227     Записывает в GSupportsTimestampRenderQueries значение bSupportsTimestampQueries
228     Записывает в GRHISupportsGPUTimestampBubblesRemoval значение true
233 Если (FPlatformMisc::UseNewWindowBehavior())
235   Вызывает UE::FAndroidPlatformDynamicRHI::SetRHIOnReleaseWindowCallback( [](const TOptional<FAndroidWindow::FNativeAccessor>& WindowContainer) { check(IsInAndroidEventThread()); UE_LOGF(LogRHI, Log, "OnReleaseWindowCallback event thread"); FGraphEventRef OnComplete = FGraphEvent::CreateGraphEvent(); ENQUEUE_RENDER_COMMAND(OnAndroidLostWindow)([&WindowContainer, OnComplete](FRHICommandListImmediate& RHICmdList) mutable { UE_LOGF(LogRHI, Log, "OnReleaseWindowCallback: RT"); RHICmdList.EnqueueLambda([&WindowContainer, OnComplete](FRHICommandListImmediate& ExecutingCmdList) mutable { // find the viewport using this window. UE_LOGF(LogRHI, Log, "GLES OnReleaseWindowCallback: RHI, set egl surface to offscreen (window %p)", WindowContainer->GetANativeWindow()); int ViewportsAffected = 0; FOpenGLDynamicRHI::FGLViewportContainer Viewports = FOpenGLDynamicRHI::Get().GetViewportContainer(); for (FOpenGLViewport* Viewport : Viewports.Get()) { if (Viewport->GetWindowHandle() == WindowContainer->Get()) { ViewportsAffected++; FPlatformOpenGLSurfaceContext* Surface = Viewport->GetGLSurfaceContext(); AndroidEGL::GetInstance()->OnLostNativeWindow(Surface); } } UE_LOGF(LogRHI, Log, "GLES OnReleaseWindowCallback: RHI, swap surface done. (%d viewports)", ViewportsAffected); }); RHICmdList.RHIThreadFence(true); RHICmdList.ImmediateFlush(EImmediateFlushType::FlushRHIThread); OnComplete->DispatchSubsequents(); UE_LOGF(LogRHI, Log, "OnReleaseWindowCallback: RT done"); }); UE_LOGF(LogRHI, Log, "OnLostWindow: waiting for RT"); OnComplete->Wait(); UE_LOGF(LogRHI, Log, "OnLostWindow: done"); })
272   Вызывает UE::FAndroidPlatformDynamicRHI::SetRHIOnReInitWindowCallback( [](const TOptional<FAndroidWindow::FNativeAccessor>& WindowContainer) { check(IsInAndroidEventThread()); UE_LOGF(LogRHI, Log, "OnReInitWindowCallback event thread, blocking rendering until WINDOW_CREATED is processed"); // Block rendering until APP_EVENT_STATE_WINDOW_CREATED is processed AndroidEGL::GetInstance()->SetWaitingForWindowCreated(true); FGraphEventRef OnComplete = FGraphEvent::CreateGraphEvent(); ENQUEUE_RENDER_COMMAND(OnAndroidFoundWindow)([&WindowContainer, OnComplete](FRHICommandListImmediate& RHICmdList) mutable { UE_LOGF(LogRHI, Log, "OnReInitWindowCallback: RT"); RHICmdList.EnqueueLambda([&WindowContainer](FRHICommandListImmediate& ExecutingCmdList) mutable { // TODO: we should be searching for the affected viewport here. UE_LOGF(LogRHI, Log, "GLES OnReInitWindowCallback: RHI, set egl surface to %p", WindowContainer->GetANativeWindow()); AndroidEGL::GetInstance()->SetRenderContextWindowSurface(WindowContainer); // gles can swap out the display surface immediately. UE_LOGF(LogRHI, Log, "SWP: GLES OnReInitWindowCallback: RHI, done"); }); RHICmdList.RHIThreadFence(true); RHICmdList.ImmediateFlush(EImmediateFlushType::FlushRHIThread); OnComplete->DispatchSubsequents(); UE_LOGF(LogRHI, Log, "OnReInitWindowCallback: RT done"); }); UE_LOGF(LogRHI, Log, "OnReInitWindowCallback: waiting for RT"); OnComplete->Wait(); UE_LOGF(LogRHI, Log, "OnReInitWindowCallback: done"); })
305   Вызывает FPlatformDynamicRHI::SetRHIOnWindowCreatedCallback( []() { // Unblock rendering now that viewport has been resized to match the new surface if (AndroidEGL* EGL = AndroidEGL::GetInstance()) { EGL->SetWaitingForWindowCreated(false); UE_LOGF(LogRHI, Display, "OnWindowCreatedProcessed: rendering unblocked"); } })
```

<a id="sym-1507040"></a>

## FPlatformOpenGLDevice::Init::__anon511c9ca90102

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGL.cpp, строка 237 · function

```
FPlatformOpenGLDevice::Init::__anon511c9ca90102(const TOptional<FAndroidWindow::FNativeAccessor>& WindowContainer)
```

Лямбда AST · строки 237–270

```
236 Захват лямбды — []
238 Вызывает check(IsInAndroidEventThread())
239 Вызывает UE_LOGF(LogRHI, Log, "OnReleaseWindowCallback event thread")
240 Объявляет — FGraphEventRef OnComplete = FGraphEvent::CreateGraphEvent();
242 Вызывает ENQUEUE_RENDER_COMMAND(OnAndroidLostWindow)([&WindowContainer, OnComplete](FRHICommandListImmediate& RHICmdList) mutable { UE_LOGF(LogRHI, Log, "OnReleaseWindowCallback: RT"); RHICmdList.EnqueueLambda([&WindowContainer, OnComplete](FRHICommandListImmediate& ExecutingCmdList) mutable { // find the viewport using this window. UE_LOGF(LogRHI, Log, "GLES OnReleaseWindowCallback: RHI, set egl surface to offscreen (window %p)", WindowContainer->GetANativeWindow()); int ViewportsAffected = 0; FOpenGLDynamicRHI::FGLViewportContainer Viewports = FOpenGLDynamicRHI::Get().GetViewportContainer(); for (FOpenGLViewport* Viewport : Viewports.Get()) { if (Viewport->GetWindowHandle() == WindowContainer->Get()) { ViewportsAffected++; FPlatformOpenGLSurfaceContext* Surface = Viewport->GetGLSurfaceContext(); AndroidEGL::GetInstance()->OnLostNativeWindow(Surface); } } UE_LOGF(LogRHI, Log, "GLES OnReleaseWindowCallback: RHI, swap surface done. (%d viewports)", ViewportsAffected); }); RHICmdList.RHIThreadFence(true); RHICmdList.ImmediateFlush(EImmediateFlushType::FlushRHIThread); OnComplete->DispatchSubsequents(); UE_LOGF(LogRHI, Log, "OnReleaseWindowCallback: RT done"); })
267 Вызывает UE_LOGF(LogRHI, Log, "OnLostWindow: waiting for RT")
268 Вызывает OnComplete->Wait()
269 Вызывает UE_LOGF(LogRHI, Log, "OnLostWindow: done")
```

<a id="sym-1507041"></a>

## FPlatformOpenGLDevice::Init::__anon511c9ca90102::__anon511c9ca90202

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGL.cpp, строка 243 · function

```
FPlatformOpenGLDevice::Init::__anon511c9ca90102::__anon511c9ca90202(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 243–266

```
242 Захват лямбды — [&WindowContainer, OnComplete]
244 Вызывает UE_LOGF(LogRHI, Log, "OnReleaseWindowCallback: RT")
245 Вызывает RHICmdList.EnqueueLambda([&WindowContainer, OnComplete](FRHICommandListImmediate& ExecutingCmdList) mutable { // find the viewport using this window. UE_LOGF(LogRHI, Log, "GLES OnReleaseWindowCallback: RHI, set egl surface to offscreen (window %p)", WindowContainer->GetANativeWindow()); int ViewportsAffected = 0; FOpenGLDynamicRHI::FGLViewportContainer Viewports = FOpenGLDynamicRHI::Get().GetViewportContainer(); for (FOpenGLViewport* Viewport : Viewports.Get()) { if (Viewport->GetWindowHandle() == WindowContainer->Get()) { ViewportsAffected++; FPlatformOpenGLSurfaceContext* Surface = Viewport->GetGLSurfaceContext(); AndroidEGL::GetInstance()->OnLostNativeWindow(Surface); } } UE_LOGF(LogRHI, Log, "GLES OnReleaseWindowCallback: RHI, swap surface done. (%d viewports)", ViewportsAffected); })
262 Вызывает RHICmdList.RHIThreadFence(true)
263 Вызывает RHICmdList.ImmediateFlush(EImmediateFlushType::FlushRHIThread)
264 Вызывает OnComplete->DispatchSubsequents()
265 Вызывает UE_LOGF(LogRHI, Log, "OnReleaseWindowCallback: RT done")
```

<a id="sym-1507042"></a>

## FPlatformOpenGLDevice::Init::__anon511c9ca90102::__anon511c9ca90202::__anon511c9ca90302

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGL.cpp, строка 246 · function

```
FPlatformOpenGLDevice::Init::__anon511c9ca90102::__anon511c9ca90202::__anon511c9ca90302(FRHICommandListImmediate& ExecutingCmdList)
```

Лямбда AST · строки 246–261

```
245 Захват лямбды — [&WindowContainer, OnComplete]
248 Вызывает UE_LOGF(LogRHI, Log, "GLES OnReleaseWindowCallback: RHI, set egl surface to offscreen (window %p)", WindowContainer->GetANativeWindow())
249 Объявляет — int ViewportsAffected = 0;
250 Объявляет — FOpenGLDynamicRHI::FGLViewportContainer Viewports = FOpenGLDynamicRHI::Get().GetViewportContainer();
251 Перебор — for (FOpenGLViewport* Viewport : Viewports.Get())
253   Если (Viewport->GetWindowHandle() == WindowContainer->Get())
255     Операция — ViewportsAffected++
256     Объявляет — FPlatformOpenGLSurfaceContext* Surface = Viewport->GetGLSurfaceContext();
257     Вызывает AndroidEGL::GetInstance()->OnLostNativeWindow(Surface)
260 Вызывает UE_LOGF(LogRHI, Log, "GLES OnReleaseWindowCallback: RHI, swap surface done. (%d viewports)", ViewportsAffected)
```

<a id="sym-1507043"></a>

## FPlatformOpenGLDevice::Init::__anon511c9ca90402

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGL.cpp, строка 274 · function

```
FPlatformOpenGLDevice::Init::__anon511c9ca90402(const TOptional<FAndroidWindow::FNativeAccessor>& WindowContainer)
```

Лямбда AST · строки 274–303

```
273 Захват лямбды — []
275 Вызывает check(IsInAndroidEventThread())
277 Вызывает UE_LOGF(LogRHI, Log, "OnReInitWindowCallback event thread, blocking rendering until WINDOW_CREATED is processed")
280 Вызывает AndroidEGL::GetInstance()->SetWaitingForWindowCreated(true)
282 Объявляет — FGraphEventRef OnComplete = FGraphEvent::CreateGraphEvent();
284 Вызывает ENQUEUE_RENDER_COMMAND(OnAndroidFoundWindow)([&WindowContainer, OnComplete](FRHICommandListImmediate& RHICmdList) mutable { UE_LOGF(LogRHI, Log, "OnReInitWindowCallback: RT"); RHICmdList.EnqueueLambda([&WindowContainer](FRHICommandListImmediate& ExecutingCmdList) mutable { // TODO: we should be searching for the affected viewport here. UE_LOGF(LogRHI, Log, "GLES OnReInitWindowCallback: RHI, set egl surface to %p", WindowContainer->GetANativeWindow()); AndroidEGL::GetInstance()->SetRenderContextWindowSurface(WindowContainer); // gles can swap out the display surface immediately. UE_LOGF(LogRHI, Log, "SWP: GLES OnReInitWindowCallback: RHI, done"); }); RHICmdList.RHIThreadFence(true); RHICmdList.ImmediateFlush(EImmediateFlushType::FlushRHIThread); OnComplete->DispatchSubsequents(); UE_LOGF(LogRHI, Log, "OnReInitWindowCallback: RT done"); })
300 Вызывает UE_LOGF(LogRHI, Log, "OnReInitWindowCallback: waiting for RT")
301 Вызывает OnComplete->Wait()
302 Вызывает UE_LOGF(LogRHI, Log, "OnReInitWindowCallback: done")
```

<a id="sym-1507044"></a>

## FPlatformOpenGLDevice::Init::__anon511c9ca90402::__anon511c9ca90502

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGL.cpp, строка 285 · function

```
FPlatformOpenGLDevice::Init::__anon511c9ca90402::__anon511c9ca90502(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 285–299

```
284 Захват лямбды — [&WindowContainer, OnComplete]
286 Вызывает UE_LOGF(LogRHI, Log, "OnReInitWindowCallback: RT")
287 Вызывает RHICmdList.EnqueueLambda([&WindowContainer](FRHICommandListImmediate& ExecutingCmdList) mutable { // TODO: we should be searching for the affected viewport here. UE_LOGF(LogRHI, Log, "GLES OnReInitWindowCallback: RHI, set egl surface to %p", WindowContainer->GetANativeWindow()); AndroidEGL::GetInstance()->SetRenderContextWindowSurface(WindowContainer); // gles can swap out the display surface immediately. UE_LOGF(LogRHI, Log, "SWP: GLES OnReInitWindowCallback: RHI, done"); })
295 Вызывает RHICmdList.RHIThreadFence(true)
296 Вызывает RHICmdList.ImmediateFlush(EImmediateFlushType::FlushRHIThread)
297 Вызывает OnComplete->DispatchSubsequents()
298 Вызывает UE_LOGF(LogRHI, Log, "OnReInitWindowCallback: RT done")
```

<a id="sym-1507045"></a>

## FPlatformOpenGLDevice::Init::__anon511c9ca90402::__anon511c9ca90502::__anon511c9ca90602

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGL.cpp, строка 288 · function

```
FPlatformOpenGLDevice::Init::__anon511c9ca90402::__anon511c9ca90502::__anon511c9ca90602(FRHICommandListImmediate& ExecutingCmdList)
```

Лямбда AST · строки 288–294

```
287 Захват лямбды — [&WindowContainer]
290 Вызывает UE_LOGF(LogRHI, Log, "GLES OnReInitWindowCallback: RHI, set egl surface to %p", WindowContainer->GetANativeWindow())
291 Вызывает AndroidEGL::GetInstance()->SetRenderContextWindowSurface(WindowContainer)
293 Вызывает UE_LOGF(LogRHI, Log, "SWP: GLES OnReInitWindowCallback: RHI, done")
```

<a id="sym-1507046"></a>

## FPlatformOpenGLDevice::Init::__anon511c9ca90702

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGL.cpp, строка 307 · function

```
FPlatformOpenGLDevice::Init::__anon511c9ca90702()
```

Лямбда AST · строки 307–314

```
306 Захват лямбды — []
309 Если (AndroidEGL* EGL = AndroidEGL::GetInstance())
311   Вызывает EGL->SetWaitingForWindowCreated(false)
312   Вызывает UE_LOGF(LogRHI, Display, "OnWindowCreatedProcessed: rendering unblocked")
```

<a id="sym-1507047"></a>

## PlatformCreateOpenGLDevice

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGL.cpp, строка 318 · function

```
FPlatformOpenGLDevice * PlatformCreateOpenGLDevice()
```

AST · строки 318–323

```
320 Объявляет — FPlatformOpenGLDevice* Device = new FPlatformOpenGLDevice();
321 Вызывает Device->Init()
322 Возвращает Device
```

<a id="sym-1507048"></a>

## PlatformCanEnableGPUCapture

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGL.cpp, строка 325 · function

```
bool PlatformCanEnableGPUCapture()
```

AST · строки 325–328

```
327 Возвращает bRunningUnderRenderDoc
```

<a id="sym-1507049"></a>

## PlatformReleaseOpenGLContext

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGL.cpp, строка 330 · function

```
void PlatformReleaseOpenGLContext(FPlatformOpenGLDevice * Device,FPlatformOpenGLContext * Context)
```

AST · строки 330–332

```
331 Пустое тело функции.
```

<a id="sym-1507050"></a>

## PlatformGetWindow

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGL.cpp, строка 334 · function

```
void * PlatformGetWindow(FPlatformOpenGLContext * Context,void ** AddParam)
```

AST · строки 334–339

```
336 Вызывает check(Context)
338 Возвращает (void*)&Context->eglContext
```

<a id="sym-1507051"></a>

## PlatformBlitToViewport

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGL.cpp, строка 341 · function

```
bool PlatformBlitToViewport(IRHICommandContext & RHICmdContext,FPlatformOpenGLDevice * Device,FOpenGLViewport & Viewport,uint32 BackbufferSizeX,uint32 BackbufferSizeY,bool bPresent,bool bLockToVsync)
```

AST с фрагментами · строки 341–415

```
343 Вызывает SCOPED_NAMED_EVENT(STAT_PlatformBlitToViewportTime, FColor::Red)
345 Если (FAndroidMisc::UseNewWindowBehavior())
347   Если (AndroidEGL::GetInstance()->IsWaitingForWindowCreated())
349     Вызывает UE_LOGF(LogRHI, Log, "PlatformBlitToViewport: skipping frame, waiting for WINDOW_CREATED")
350     Возвращает false
354 Объявляет — FPlatformOpenGLContext* const Context = Viewport.GetGLContext();
356 Объявляет — FPlatformOpenGLSurfaceContext* Surface = Viewport.GetGLSurfaceContext();
359 Если (AndroidEGL::GetInstance()->SetCurrentContext(Context->eglContext, Surface) != EGL_TRUE)
361   Вызывает UE_LOGF(LogRHI, Error, "PlatformBlitToViewport: can't set current context")
362   Возвращает false
366 Если (bPresent && AndroidEGL::GetInstance()->IsOfflineSurfaceRequired())
368   Вызывает check(Surface->ViewportFramebuffer)
369   Если (Surface->TargetDirty)
371     Вызывает VERIFY_GL_SCOPE()
372     Вызывает glBindFramebuffer(GL_FRAMEBUFFER, Surface->ViewportFramebuffer)
373     Вызывает glFramebufferTexture2D(GL_FRAMEBUFFER, GL_COLOR_ATTACHMENT0, Surface->BackBufferTarget, Surface->BackBufferResource, 0)
375     Записывает в Surface->TargetDirty значение false
379   Вызывает VERIFY_GL_SCOPE()
380   Вызывает glDisable(GL_FRAMEBUFFER_SRGB)
381   Вызывает glBindFramebuffer(GL_DRAW_FRAMEBUFFER, 0)
382   Вызывает FOpenGL::DrawBuffer(GL_BACK)
383   Вызывает glBindFramebuffer(GL_READ_FRAMEBUFFER, Surface->ViewportFramebuffer)
384   Вызывает FOpenGL::ReadBuffer(GL_COLOR_ATTACHMENT0)
386   Вызывает FOpenGL::BlitFramebuffer( 0, 0, BackbufferSizeX, BackbufferSizeY, 0, BackbufferSizeY, BackbufferSizeX, 0, GL_COLOR_BUFFER_BIT, GL_NEAREST )
393   Вызывает glEnable(GL_FRAMEBUFFER_SRGB)
396   Вызывает glBindFramebuffer(GL_FRAMEBUFFER, Surface->ViewportFramebuffer)
400 Если (bPresent && Viewport.GetCustomPresent())
402   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FAndroidOpenGL_PlatformBlitToViewport_CustomPresent)
403   Объявляет — int32 SyncInterval = FAndroidPlatformRHIFramePacer::GetLegacySyncInterval();
404   Записывает в bPresent значение Viewport.GetCustomPresent()->Present(&Viewport, RHICmdContext, SyncInterval)
406 Если (bPresent)
408   Вызывает AndroidEGL::GetInstance()->UpdateBuffersTransform()
409   Вызывает FAndroidPlatformRHIFramePacer::SwapBuffers(Surface, bLockToVsync)
411 Объявляет — static IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("a.UseFrameTimeStampsForPacing"));
412 Объявляет — const bool bForceGPUFence = CVar ? CVar->GetInt() != 0 : false;
414 Возвращает bPresent && ShouldUseGPUFencesToLimitLatency()
```

<a id="sym-1507052"></a>

## PlatformRenderingContextSetup

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGL.cpp, строка 417 · function

```
void PlatformRenderingContextSetup(FPlatformOpenGLDevice * Device)
```

Передаёт управление Device->SetCurrentRenderingContext без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 417–420

```
419 Вызывает Device->SetCurrentRenderingContext()
```

<a id="sym-1507053"></a>

## PlatformFlushIfNeeded

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGL.cpp, строка 422 · function

```
void PlatformFlushIfNeeded()
```

AST · строки 422–424

```
423 Пустое тело функции.
```

<a id="sym-1507054"></a>

## PlatformNULLContextSetup

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGL.cpp, строка 426 · function

```
void PlatformNULLContextSetup()
```

AST · строки 426–429

```
428 Вызывает AndroidEGL::GetInstance()->ReleaseContextOwnership()
```

<a id="sym-1507055"></a>

## PlatformOpenGLThreadHasRenderingContext

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGL.cpp, строка 431 · function

```
bool PlatformOpenGLThreadHasRenderingContext()
```

AST · строки 431–434

```
433 Возвращает AndroidEGL::GetInstance()->ThreadHasRenderingContext()
```

<a id="sym-1507056"></a>

## PlatformRestoreDesktopDisplayMode

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGL.cpp, строка 436 · function

```
void PlatformRestoreDesktopDisplayMode()
```

AST · строки 436–438

```
437 Пустое тело функции.
```

<a id="sym-1507057"></a>

## PlatformInitOpenGL

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGL.cpp, строка 440 · function

```
bool PlatformInitOpenGL()
```

AST · строки 440–504

```
442 Вызывает check(!FAndroidMisc::ShouldUseVulkan())
446 Объявляет — FString FullVersionString, VersionString, SubVersionString;
447 Вызывает FAndroidGPUInfo::Get().GLVersion.Split(TEXT("OpenGL ES "), nullptr, &FullVersionString)
448 Вызывает FullVersionString.Split(TEXT(" "), &FullVersionString, nullptr)
449 Вызывает FullVersionString.Split(TEXT("."), &VersionString, &SubVersionString)
450 Записывает в FAndroidOpenGL::GLMajorVerion значение FCString::Atoi(*VersionString)
451 Записывает в FAndroidOpenGL::GLMinorVersion значение FCString::Atoi(*SubVersionString)
453 Объявляет — bool bES32Supported = FAndroidOpenGL::GLMajorVerion == 3 && FAndroidOpenGL::GLMinorVersion >= 2;
454 Объявляет — static const auto CVarDisableES31 = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.Android.DisableOpenGLES31Support"));
456 Объявляет — bool bBuildForES31 = false;
457 Вызывает GConfig->GetBool(TEXT("/Script/AndroidRuntimeSettings.AndroidRuntimeSettings"), TEXT("bBuildForES31"), bBuildForES31, GEngineIni)
459 Объявляет — const bool bSupportsFloatingPointRTs = FAndroidMisc::SupportsFloatingPointRenderTargets();
461 Если (bBuildForES31 && bES32Supported)
463   Записывает в FOpenGLES::CurrentFeatureLevelSupport значение FAndroidOpenGL::GLMinorVersion >= 2 ? FOpenGLES::EFeatureLevelSupport::ES32 : FOpenGLES::EFeatureLevelSupport::ES31
464   Вызывает UE_LOGF(LogRHI, Log, "App is packaged for OpenGL ES 3.1 and an ES %d.%d-capable device was detected.", FAndroidOpenGL::GLMajorVerion, FAndroidOpenGL::GLMinorVersion)
466 Иначе
468   Объявляет — FString Message;
470   Если (bES32Supported)
472     Вызывает Message.Append(TEXT("This device does not support Vulkan but the app was not packaged with ES 3.1 support."))
473     Если (FAndroidMisc::GetAndroidBuildVersion() < 26)
475       Вызывает Message.Append(TEXT(" Updating to a newer Android version may resolve this issue."))
477     Вызывает FPlatformMisc::LowLevelOutputDebugString(*Message)
478     Вызывает FAndroidMisc::MessageBoxExt(EAppMsgType::Ok, *Message, TEXT("Unable to run on this device!"))
480   Иначе
482     Вызывает Message.Append(TEXT("This device only supports OpenGL ES 2/3/3.1 which is not supported, only supports ES 3.2+ "))
483     Вызывает FPlatformMisc::LowLevelOutputDebugString(*Message)
484     Вызывает FAndroidMisc::MessageBoxExt(EAppMsgType::Ok, *Message, TEXT("Unable to run on this device!"))
489 Объявляет — FString& VendorName = FAndroidGPUInfo::Get().VendorName;
490 Если (VendorName.Contains(TEXT("ImgTec")) || VendorName.Contains(TEXT("Imagination")))
492   Записывает в GRHIVendorId значение 0x1010
494 Иначе
494   Если (VendorName.Contains(TEXT("ARM")))
496     Записывает в GRHIVendorId значение 0x13B5
498   Иначе
498     Если (VendorName.Contains(TEXT("Qualcomm")))
500       Записывает в GRHIVendorId значение 0x5143
503 Возвращает true
```

<a id="sym-1507058"></a>

## FPlatformOpenGLDevice::LoadEXT

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGL.cpp, строка 508 · function

```
void FPlatformOpenGLDevice::LoadEXT()
```

AST · строки 508–563

```
510 Записывает в eglGetSystemTimeNV_p значение (PFNEGLGETSYSTEMTIMENVPROC)((void*)eglGetProcAddress("eglGetSystemTimeNV"))
511 Записывает в eglCreateSyncKHR_p значение (PFNEGLCREATESYNCKHRPROC)((void*)eglGetProcAddress("eglCreateSyncKHR"))
512 Записывает в eglDestroySyncKHR_p значение (PFNEGLDESTROYSYNCKHRPROC)((void*)eglGetProcAddress("eglDestroySyncKHR"))
513 Записывает в eglClientWaitSyncKHR_p значение (PFNEGLCLIENTWAITSYNCKHRPROC)((void*)eglGetProcAddress("eglClientWaitSyncKHR"))
514 Записывает в eglGetSyncAttribKHR_p значение (PFNEGLGETSYNCATTRIBKHRPROC)((void*)eglGetProcAddress("eglGetSyncAttribKHR"))
516 Записывает в eglPresentationTimeANDROID_p значение (PFNeglPresentationTimeANDROID)((void*)eglGetProcAddress("eglPresentationTimeANDROID"))
517 Записывает в eglGetNextFrameIdANDROID_p значение (PFNeglGetNextFrameIdANDROID)((void*)eglGetProcAddress("eglGetNextFrameIdANDROID"))
518 Записывает в eglGetCompositorTimingANDROID_p значение (PFNeglGetCompositorTimingANDROID)((void*)eglGetProcAddress("eglGetCompositorTimingANDROID"))
519 Записывает в eglGetFrameTimestampsANDROID_p значение (PFNeglGetFrameTimestampsANDROID)((void*)eglGetProcAddress("eglGetFrameTimestampsANDROID"))
520 Записывает в eglQueryTimestampSupportedANDROID_p значение (PFNeglQueryTimestampSupportedANDROID)((void*)eglGetProcAddress("eglQueryTimestampSupportedANDROID"))
521 Записывает в eglGetCompositorTimingSupportedANDROID_p значение (PFNeglQueryTimestampSupportedANDROID)((void*)eglGetProcAddress("eglGetCompositorTimingSupportedANDROID"))
522 Записывает в eglGetFrameTimestampsSupportedANDROID_p значение (PFNeglQueryTimestampSupportedANDROID)((void*)eglGetProcAddress("eglGetFrameTimestampsSupportedANDROID"))
524 Записывает в eglGetNativeClientBufferANDROID_p значение (PFNEGLGETNATIVECLIENTBUFFERANDROIDPROC)((void*)eglGetProcAddress("eglGetNativeClientBufferANDROID"))
525 Записывает в eglCreateImageKHR_p значение (PFNEGLCREATEIMAGEKHRPROC)((void*)eglGetProcAddress("eglCreateImageKHR"))
526 Записывает в eglDestroyImageKHR_p значение (PFNEGLDESTROYIMAGEKHRPROC)((void*)eglGetProcAddress("eglDestroyImageKHR"))
527 Записывает в glEGLImageTargetTexture2DOES_p значение (PFNGLEGLIMAGETARGETTEXTURE2DOESPROC)((void*)eglGetProcAddress("glEGLImageTargetTexture2DOES"))
529 Объявляет — const TCHAR* NotAvailable = TEXT("NOT Available");
530 Объявляет — const TCHAR* Present = TEXT("Present");
532 Вызывает UE_LOGF(LogRHI, Log, "Extension %ls %ls", TEXT("eglPresentationTimeANDROID"), eglPresentationTimeANDROID_p ? Present : NotAvailable)
533 Вызывает UE_LOGF(LogRHI, Log, "Extension %ls %ls", TEXT("eglGetNextFrameIdANDROID"), eglGetNextFrameIdANDROID_p ? Present : NotAvailable)
534 Вызывает UE_LOGF(LogRHI, Log, "Extension %ls %ls", TEXT("eglGetCompositorTimingANDROID"), eglGetCompositorTimingANDROID_p ? Present : NotAvailable)
535 Вызывает UE_LOGF(LogRHI, Log, "Extension %ls %ls", TEXT("eglGetFrameTimestampsANDROID"), eglGetFrameTimestampsANDROID_p ? Present : NotAvailable)
536 Вызывает UE_LOGF(LogRHI, Log, "Extension %ls %ls", TEXT("eglQueryTimestampSupportedANDROID"), eglQueryTimestampSupportedANDROID_p ? Present : NotAvailable)
537 Вызывает UE_LOGF(LogRHI, Log, "Extension %ls %ls", TEXT("eglGetCompositorTimingSupportedANDROID"), eglGetCompositorTimingSupportedANDROID_p ? Present : NotAvailable)
538 Вызывает UE_LOGF(LogRHI, Log, "Extension %ls %ls", TEXT("eglGetFrameTimestampsSupportedANDROID"), eglGetFrameTimestampsSupportedANDROID_p ? Present : NotAvailable)
540 Вызывает UE_LOGF(LogRHI, Log, "Extension %ls %ls", TEXT("eglGetNativeClientBufferANDROID"), eglGetNativeClientBufferANDROID_p ? Present : NotAvailable)
541 Вызывает UE_LOG(LogRHI, Log, TEXT("Extension %s %s"), TEXT("eglCreateImageKHR"), eglCreateImageKHR_p ? Present : NotAvailable)
542 Вызывает UE_LOG(LogRHI, Log, TEXT("Extension %s %s"), TEXT("eglCreateImageKHR"), eglCreateImageKHR_p ? Present : NotAvailable)
543 Вызывает UE_LOGF(LogRHI, Log, "Extension %ls %ls", TEXT("glEGLImageTargetTexture2DOES"), glEGLImageTargetTexture2DOES_p ? Present : NotAvailable)
545 Записывает в glDebugMessageControlKHR значение (PFNGLDEBUGMESSAGECONTROLKHRPROC)((void*)eglGetProcAddress("glDebugMessageControlKHR"))
548 Если (glDebugMessageControlKHR != NULL && FAndroidMisc::GetGPUFamily().Contains(TEXT("PowerVR")))
550   Записывает в glDebugMessageControlKHR значение NULL
553 Записывает в glDebugMessageInsertKHR значение (PFNGLDEBUGMESSAGEINSERTKHRPROC)((void*)eglGetProcAddress("glDebugMessageInsertKHR"))
554 Записывает в glDebugMessageCallbackKHR значение (PFNGLDEBUGMESSAGECALLBACKKHRPROC)((void*)eglGetProcAddress("glDebugMessageCallbackKHR"))
555 Записывает в glDebugMessageLogKHR значение (PFNGLGETDEBUGMESSAGELOGKHRPROC)((void*)eglGetProcAddress("glDebugMessageLogKHR"))
556 Записывает в glGetPointervKHR значение (PFNGLGETPOINTERVKHRPROC)((void*)eglGetProcAddress("glGetPointervKHR"))
557 Записывает в glPushDebugGroupKHR значение (PFNGLPUSHDEBUGGROUPKHRPROC)((void*)eglGetProcAddress("glPushDebugGroupKHR"))
558 Записывает в glPopDebugGroupKHR значение (PFNGLPOPDEBUGGROUPKHRPROC)((void*)eglGetProcAddress("glPopDebugGroupKHR"))
559 Записывает в glObjectLabelKHR значение (PFNGLOBJECTLABELKHRPROC)((void*)eglGetProcAddress("glObjectLabelKHR"))
560 Записывает в glGetObjectLabelKHR значение (PFNGLGETOBJECTLABELKHRPROC)((void*)eglGetProcAddress("glGetObjectLabelKHR"))
561 Записывает в glObjectPtrLabelKHR значение (PFNGLOBJECTPTRLABELKHRPROC)((void*)eglGetProcAddress("glObjectPtrLabelKHR"))
562 Записывает в glGetObjectPtrLabelKHR значение (PFNGLGETOBJECTPTRLABELKHRPROC)((void*)eglGetProcAddress("glGetObjectPtrLabelKHR"))
```

<a id="sym-1507059"></a>

## PlatformCreateOpenGLContext

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGL.cpp, строка 565 · function

```
FPlatformOpenGLContext * PlatformCreateOpenGLContext(FPlatformOpenGLDevice * Device,void * InWindowHandle)
```

AST · строки 565–569

```
567 Объявляет — AndroidEGL* AnEGL = AndroidEGL::GetInstance();
568 Возвращает AnEGL->GetRenderingContext()
```

<a id="sym-1507060"></a>

## PlatformDestroyOpenGLContext

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGL.cpp, строка 571 · function

```
void PlatformDestroyOpenGLContext(FPlatformOpenGLDevice * Device,FPlatformOpenGLContext * Context)
```

AST · строки 571–573

```
572 Пустое тело функции.
```

<a id="sym-1507061"></a>

## PlatformCreateOpenGLSurfaceContext

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGL.cpp, строка 575 · function

```
FPlatformOpenGLSurfaceContext * PlatformCreateOpenGLSurfaceContext(FPlatformOpenGLContext * SourceContext,void * InWindowHandle)
```

AST · строки 575–598

```
577 Вызывает check(IsInGameThread())
579 Объявляет — AndroidEGL* AnEGL = AndroidEGL::GetInstance();
580 Объявляет — FAndroidWindow* AndroidWindow = (FAndroidWindow*)InWindowHandle;
582 Объявляет — FPlatformOpenGLSurfaceContext* Surface = AnEGL->CreateSurfaceContextFromWindow(AndroidWindow);
583 Вызывает ENQUEUE_RENDER_COMMAND(CreateOpenGLSurfaceContext)([Surface](FRHICommandListImmediate& RHICmdList) { RHICmdList.EnqueueLambda([Surface](FRHICommandListImmediate&) { AndroidEGL* AnEGL = AndroidEGL::GetInstance(); AnEGL->InitBackBuffer(Surface); AnEGL->InitRenderSurface(false, true, Surface); }); })
595 Вызывает FlushRenderingCommands()
597 Возвращает Surface
```

<a id="sym-1507062"></a>

## PlatformCreateOpenGLSurfaceContext::__anon511c9ca90802

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGL.cpp, строка 584 · function

```
PlatformCreateOpenGLSurfaceContext::__anon511c9ca90802(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 584–592

```
583 Захват лямбды — [Surface]
585 Вызывает RHICmdList.EnqueueLambda([Surface](FRHICommandListImmediate&) { AndroidEGL* AnEGL = AndroidEGL::GetInstance(); AnEGL->InitBackBuffer(Surface); AnEGL->InitRenderSurface(false, true, Surface); })
```

<a id="sym-1507063"></a>

## PlatformCreateOpenGLSurfaceContext::__anon511c9ca90802::__anon511c9ca90902

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGL.cpp, строка 586 · function

```
PlatformCreateOpenGLSurfaceContext::__anon511c9ca90802::__anon511c9ca90902(FRHICommandListImmediate&)
```

Лямбда AST · строки 586–590

```
585 Захват лямбды — [Surface]
587 Объявляет — AndroidEGL* AnEGL = AndroidEGL::GetInstance();
588 Вызывает AnEGL->InitBackBuffer(Surface)
589 Вызывает AnEGL->InitRenderSurface(false, true, Surface)
```

<a id="sym-1507064"></a>

## PlatformDestroyOpenGLSurfaceContext

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGL.cpp, строка 600 · function

```
void PlatformDestroyOpenGLSurfaceContext(FPlatformOpenGLDevice * Device,FPlatformOpenGLContext * Context,FPlatformOpenGLSurfaceContext * SurfaceContext)
```

AST · строки 600–606

```
602 Вызывает VERIFY_GL_SCOPE()
604 Объявляет — AndroidEGL* AnEGL = AndroidEGL::GetInstance();
605 Вызывает AnEGL->DestroySurfaceContext(SurfaceContext)
```

<a id="sym-1507065"></a>

## PlatformCreateBuiltinBackBuffer

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGL.cpp, строка 609 · function

```
FOpenGLTexture * PlatformCreateBuiltinBackBuffer(FOpenGLDynamicRHI * OpenGLRHI,FPlatformOpenGLSurfaceContext * SurfaceContext,uint32 SizeX,uint32 SizeY)
```

AST · строки 609–630

```
611 Вызывает check(IsInRenderingThread())
614 Если (!AndroidEGL::GetInstance()->IsOfflineSurfaceRequired())
616   Объявляет — const FOpenGLTextureCreateDesc CreateDesc = FRHITextureCreateDesc::Create2D(TEXT("PlatformCreateBuiltinBackBuffer"), SizeX, SizeY, PF_B8G8R8A8) .SetFlags(ETextureCreateFlags::RenderTargetable | ETextureCreateFlags::Presentable | ETextureCreateFlags::ResolveTargetable) .DetermineInititialState();
621   Объявляет — FOpenGLTexture* Texture = new FOpenGLTexture(CreateDesc);
622   Вызывает Texture->Initialize(FRHICommandListImmediate::Get())
624   Возвращает Texture
626 Иначе
628   Возвращает nullptr
```

<a id="sym-1507066"></a>

## PlatformResizeGLContext

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGL.cpp, строка 632 · function

```
void PlatformResizeGLContext(FPlatformOpenGLDevice * Device,FPlatformOpenGLContext * Context,FPlatformOpenGLSurfaceContext * SurfaceContext,uint32 SizeX,uint32 SizeY,bool bFullscreen,bool bWasFullscreen,GLenum BackBufferTarget,GLuint BackBufferResource)
```

AST с фрагментами · строки 632–655

```
634 Вызывает check(Context)
635 Вызывает VERIFY_GL_SCOPE()
637 Записывает в SurfaceContext->BackBufferResource значение BackBufferResource
638 Записывает в SurfaceContext->BackBufferTarget значение BackBufferTarget
640 Если (AndroidEGL::GetInstance()->IsOfflineSurfaceRequired())
642   Записывает в SurfaceContext->TargetDirty значение true
643   Вызывает check(SurfaceContext->ViewportFramebuffer)
644   Вызывает glBindFramebuffer(GL_FRAMEBUFFER, SurfaceContext->ViewportFramebuffer)
645   Вызывает glFramebufferTexture2D(GL_FRAMEBUFFER, GL_COLOR_ATTACHMENT0, SurfaceContext->BackBufferTarget, SurfaceContext->BackBufferResource, 0)
648 Ветка препроцессора — #if USE_ANDROID_STANDALONE
649   Если (!FAndroidMisc::UseNewWindowBehavior())
649     Операция — 
652 Вызывает glViewport(0, 0, SizeX, SizeY)
653 Вызывает VERIFY_GL(glViewport)
```

<a id="sym-1507067"></a>

## PlatformGetSupportedResolution

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGL.cpp, строка 657 · function

```
void PlatformGetSupportedResolution(uint32 & Width,uint32 & Height)
```

AST · строки 657–659

```
658 Пустое тело функции.
```

<a id="sym-1507068"></a>

## PlatformGetAvailableResolutions

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGL.cpp, строка 661 · function

```
bool PlatformGetAvailableResolutions(FScreenResolutionArray & Resolutions,bool bIgnoreRefreshRate)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 661–664

```
663 Возвращает true
```

<a id="sym-1507069"></a>

## PlatformGlGetError

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGL.cpp, строка 666 · function

```
int32 PlatformGlGetError()
```

Возвращает результат glGetError без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 666–669

```
668 Возвращает glGetError()
```

<a id="sym-1507070"></a>

## PlatformDestroyOpenGLDevice

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGL.cpp, строка 673 · function

```
void PlatformDestroyOpenGLDevice(FPlatformOpenGLDevice * Device)
```

AST · строки 673–676

```
675 Операция — delete Device
```

<a id="sym-1507071"></a>

## FPlatformOpenGLDevice::SetCurrentRenderingContext

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGL.cpp, строка 678 · function

```
void FPlatformOpenGLDevice::SetCurrentRenderingContext()
```

AST · строки 678–681

```
680 Вызывает AndroidEGL::GetInstance()->AcquireCurrentRenderingContext()
```

<a id="sym-1507072"></a>

## FAndroidOpenGL::SupportsFramebufferSRGBEnable

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGL.cpp, строка 685 · function

```
bool FAndroidOpenGL::SupportsFramebufferSRGBEnable()
```

AST · строки 685–690

```
687 Объявляет — static auto* MobileUseHWsRGBEncodingCVAR = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.Mobile.UseHWsRGBEncoding"));
688 Объявляет — const bool bMobileUseHWsRGBEncoding = (MobileUseHWsRGBEncodingCVAR && MobileUseHWsRGBEncodingCVAR->GetValueOnAnyThread() == 1);
689 Возвращает bMobileUseHWsRGBEncoding
```

<a id="sym-1507073"></a>

## AndroidThunkCpp_GetMetaDataBoolean

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGL.cpp, строка 694 · prototype

```
bool AndroidThunkCpp_GetMetaDataBoolean(const FString & Key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1507074"></a>

## AndroidThunkCpp_GetMetaDataString

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGL.cpp, строка 695 · prototype

```
FString AndroidThunkCpp_GetMetaDataString(const FString & Key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1507075"></a>

## FAndroidOpenGL::SetupDefaultGLContextState

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGL.cpp, строка 697 · function

```
void FAndroidOpenGL::SetupDefaultGLContextState(const FString & ExtensionsString)
```

AST · строки 697–707

```
700 Если (CVarDisableFBFNonCoherent.GetValueOnAnyThread() == 0 && ExtensionsString.Contains(TEXT("GL_QCOM_shader_framebuffer_fetch_noncoherent")) && ExtensionsString.Contains(TEXT("GL_EXT_shader_framebuffer_fetch")))
704   Записывает в bDefaultStateNonCoherentFramebufferFetchEnabled значение true
705   Вызывает glEnable(GL_FRAMEBUFFER_FETCH_NONCOHERENT_QCOM)
```

<a id="sym-1507076"></a>

## FAndroidOpenGL::RequiresAdrenoTilingModeHint

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGL.cpp, строка 709 · function

```
bool FAndroidOpenGL::RequiresAdrenoTilingModeHint()
```

AST · строки 709–712

```
711 Возвращает bRequiresAdrenoTilingHint
```

<a id="sym-1507077"></a>

## FAndroidOpenGL::EnableAdrenoTilingModeHint

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGL.cpp, строка 714 · function

```
void FAndroidOpenGL::EnableAdrenoTilingModeHint(bool bEnable)
```

AST · строки 714–725

```
716 Если (bEnable && CVarEnableAdrenoTilingHint.GetValueOnAnyThread() != 0)
718   Вызывает glEnable(GL_BINNING_CONTROL_HINT_QCOM)
719   Вызывает glHint(GL_BINNING_CONTROL_HINT_QCOM, GL_GPU_OPTIMIZED_QCOM)
721 Иначе
723   Вызывает glDisable(GL_BINNING_CONTROL_HINT_QCOM)
```

<a id="sym-1507078"></a>

## FAndroidOpenGL::ResetNonCoherentFramebufferFetch

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGL.cpp, строка 727 · function

```
bool FAndroidOpenGL::ResetNonCoherentFramebufferFetch()
```

AST · строки 727–735

```
729 Если (bDefaultStateNonCoherentFramebufferFetchEnabled)
731   Вызывает glEnable(GL_FRAMEBUFFER_FETCH_NONCOHERENT_QCOM)
732   Возвращает true
734 Возвращает false
```

<a id="sym-1507079"></a>

## FAndroidOpenGL::DisableNonCoherentFramebufferFetch

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGL.cpp, строка 737 · function

```
void FAndroidOpenGL::DisableNonCoherentFramebufferFetch()
```

AST · строки 737–743

```
739 Если (bDefaultStateNonCoherentFramebufferFetchEnabled)
741   Вызывает glDisable(GL_FRAMEBUFFER_FETCH_NONCOHERENT_QCOM)
```

<a id="sym-1507080"></a>

## FAndroidOpenGL::ProcessExtensions

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGL.cpp, строка 747 · function

```
void FAndroidOpenGL::ProcessExtensions(const FString & ExtensionsString)
```

AST · строки 747–977

```
749 Объявляет — FString VersionString = FString(ANSI_TO_TCHAR((const ANSICHAR*)glGetString(GL_VERSION)));
750 Объявляет — FString SubVersionString;
752 Вызывает FOpenGLES::ProcessExtensions(ExtensionsString)
754 Объявляет — FString RendererString = FString(ANSI_TO_TCHAR((const ANSICHAR*)glGetString(GL_RENDERER)));
757 Объявляет — const bool bIsNvidiaBased = RendererString.Contains(TEXT("NVIDIA"));
758 Объявляет — const bool bIsPoverVRBased = RendererString.Contains(TEXT("PowerVR"));
759 Объявляет — const bool bIsAdrenoBased = RendererString.Contains(TEXT("Adreno"));
760 Объявляет — const bool bIsMaliBased = RendererString.Contains(TEXT("Mali"));
761 Объявляет — const bool bIsSamsungBased = RendererString.Contains(TEXT("Xclipse"));
763 Если (bIsPoverVRBased)
765   Записывает в bHasHardwareHiddenSurfaceRemoval значение true
766   Вызывает UE_LOG(LogRHI, Log, TEXT("Enabling support for Hidden Surface Removal on PowerVR"))
769 Если (bIsAdrenoBased)
771   Объявляет — uint32 AdrenoDriverMajorVersion = 0;
772   Объявляет — FStringView VersionStringView = MakeStringView(VersionString);
773   Объявляет — FStringView AdrenoDriverVersionPrefix = TEXT("V@");
774   Объявляет — int32 VersionStart = UE::String::FindFirst(VersionStringView, AdrenoDriverVersionPrefix, ESearchCase::CaseSensitive);
775   Если (VersionStart != INDEX_NONE)
777     Обновляет VersionStart операцией += с AdrenoDriverVersionPrefix.Len()
778     Объявляет — const int32 VersionCharCount = UE::String::FindFirst(VersionStringView.Mid(VersionStart), TEXT("."), ESearchCase::CaseSensitive);
779     Если (VersionCharCount != INDEX_NONE)
781       Вызывает LexFromString(AdrenoDriverMajorVersion, VersionStringView.SubStr(VersionStart, VersionCharCount))
785   Записывает в GRHIMaximumInFlightQueries значение 510
788   Записывает в bRequiresARMShaderFramebufferFetchDepthStencilUndef значение !bSupportsShaderDepthStencilFetch
790   Если (AdrenoDriverMajorVersion > 0 && AdrenoDriverMajorVersion < 331)
794     Записывает в bSupportsShaderFramebufferFetchProgrammableBlending значение false
798   Записывает в bRequiresAdrenoTilingHint значение FAndroidMisc::GetAndroidBuildVersion() < 28 || CVarEnableAdrenoTilingHint.GetValueOnAnyThread() == 2
799   Вызывает UE_CLOGF(bRequiresAdrenoTilingHint, LogRHI, Log, "Enabling Adreno tiling hint.")
802 Если (bIsMaliBased)
805   Записывает в bRequiresReadOnlyBuffersWorkaround значение true
808 Если (bIsSamsungBased)
810   Объявляет — FString AndroidVersion = FAndroidMisc::GetAndroidVersion();
811   Если (AndroidVersion.Contains(TEXT("14")))
813     Записывает в bRequiresPreciseQualifierWorkaround значение true
814     Вызывает UE_LOGF(LogRHI, Log, "Disable \'precise\' qualifier for [Android: %ls, GPU: %ls]", *AndroidVersion, *RendererString)
819 Объявляет — static const auto CVarDisableASTC = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.Android.DisableASTCSupport"));
820 Если (bSupportsASTC && CVarDisableASTC->GetValueOnAnyThread())
822   Записывает в bSupportsASTC значение false
823   Записывает в bSupportsASTCHDR значение false
824   Вызывает FAndroidGPUInfo::Get().RemoveTargetPlatform(TEXT("Android_ASTC"))
825   Вызывает UE_LOGF(LogRHI, Log, "ASTC was disabled via r.OpenGL.DisableASTCSupport")
829 Записывает в ImageExternalType значение EImageExternalType::None
831 Объявляет — static const auto CVarOverrideExternalTextureSupport = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.Android.OverrideExternalTextureSupport"));
832 Объявляет — const int32 OverrideExternalTextureSupport = CVarOverrideExternalTextureSupport->GetValueOnAnyThread();
833 Выбор ветви — switch (OverrideExternalTextureSupport)
835   Ветка 1
836     Записывает в ImageExternalType значение EImageExternalType::None
837     Выходит из ближайшего цикла или switch — break;
839   Ветка 2
840     Записывает в ImageExternalType значение EImageExternalType::ImageExternal100
841     Выходит из ближайшего цикла или switch — break;
843   Ветка 3
844     Записывает в ImageExternalType значение EImageExternalType::ImageExternal300
845     Выходит из ближайшего цикла или switch — break;
847   Ветка 4
848     Записывает в ImageExternalType значение EImageExternalType::ImageExternalESSL300
849     Выходит из ближайшего цикла или switch — break;
851   Ветка 0
852   Ветка default
854     Объявляет — bool bHasImageExternal = ExtensionsString.Contains(TEXT("GL_OES_EGL_image_external ")) || ExtensionsString.EndsWith(TEXT("GL_OES_EGL_image_external"));
855     Объявляет — bool bHasImageExternalESSL3 = ExtensionsString.Contains(TEXT("OES_EGL_image_external_essl3"));
856     Если (bHasImageExternal || bHasImageExternalESSL3)
858       Записывает в ImageExternalType значение EImageExternalType::ImageExternal100
859       Если (bHasImageExternalESSL3)
861         Записывает в ImageExternalType значение EImageExternalType::ImageExternalESSL300
863       Иначе
866         Если (bIsAdrenoBased && RendererString.Contains(TEXT("(TM) 5")))
868           Записывает в ImageExternalType значение EImageExternalType::ImageExternalESSL300
872       Если (bIsNvidiaBased)
875         Записывает в ImageExternalType значение EImageExternalType::ImageExternal100
878     Выходит из ближайшего цикла или switch — break;
880 Выбор ветви — switch (ImageExternalType)
882   Ветка EImageExternalType::None
883     Вызывает UE_LOGF(LogRHI, Log, "Image external disabled")
884     Выходит из ближайшего цикла или switch — break;
886   Ветка EImageExternalType::ImageExternal100
887     Вызывает UE_LOGF(LogRHI, Log, "Image external enabled: ImageExternal100")
888     Выходит из ближайшего цикла или switch — break;
890   Ветка EImageExternalType::ImageExternal300
891     Вызывает UE_LOGF(LogRHI, Log, "Image external enabled: ImageExternal300")
892     Выходит из ближайшего цикла или switch — break;
894   Ветка EImageExternalType::ImageExternalESSL300
895     Вызывает UE_LOGF(LogRHI, Log, "Image external enabled: ImageExternalESSL300")
896     Выходит из ближайшего цикла или switch — break;
898   Ветка default
899     Записывает в ImageExternalType значение EImageExternalType::None
900     Вызывает UE_LOGF(LogRHI, Log, "Image external disabled; unknown type")
902 Записывает в bSupportsImageExternal значение ImageExternalType != EImageExternalType::None
905 Объявляет — bool bCookOnTheFly = false;
906 Ветка препроцессора — #if !UE_BUILD_SHIPPING
907   Объявляет — FString FileHostIP;
908   Записывает в bCookOnTheFly значение FParse::Value(FCommandLine::Get(), TEXT("filehostip"), FileHostIP)
910 Если (!bCookOnTheFly && AndroidThunkCpp_GetMetaDataBoolean(TEXT("com.epicgames.unreal.GameActivity.bValidateTextureFormats")))
912   Объявляет — FString CookedFlavorsString = AndroidThunkCpp_GetMetaDataString(TEXT("com.epicgames.unreal.GameActivity.CookedFlavors"));
913   Если (!CookedFlavorsString.IsEmpty())
915     Объявляет — TArray<FString> CookedFlavors;
916     Вызывает CookedFlavorsString.ParseIntoArray(CookedFlavors, TEXT(","), true)
919     Объявляет — bool bFoundSupported = false;
920     Перебор — for (FString Flavor : CookedFlavors)
922       Если (Flavor.Equals(TEXT("ETC2")))
924         Если (FOpenGL::SupportsETC2())
926           Записывает в bFoundSupported значение true
927           Выходит из ближайшего цикла или switch — break;
930       Если (Flavor.Equals(TEXT("DXT")))
932         Если (FOpenGL::SupportsDXT())
934           Записывает в bFoundSupported значение true
935           Выходит из ближайшего цикла или switch — break;
938       Если (Flavor.Equals(TEXT("ASTC")))
940         Если (FOpenGL::SupportsASTC())
942           Записывает в bFoundSupported значение true
943           Выходит из ближайшего цикла или switch — break;
948     Если (!bFoundSupported)
950       Объявляет — FString Message = TEXT("Cooked Flavors: ") + CookedFlavorsString + TEXT("\n\nSupported: ETC2") + (FOpenGL::SupportsDXT() ? TEXT(",DXT") : TEXT("")) + (FOpenGL::SupportsASTC() ? TEXT(",ASTC") : TEXT(""));
954       Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Error: Unsupported Texture Format\n%s"), *Message)
955       Вызывает FAndroidMisc::MessageBoxExt(EAppMsgType::Ok, *Message, TEXT("Unsupported Texture Format"))
961 Если (CVarDisableFBFNonCoherent.GetValueOnAnyThread() == 0 && ExtensionsString.Contains(TEXT("GL_QCOM_shader_framebuffer_fetch_noncoherent")) && ExtensionsString.Contains(TEXT("GL_EXT_shader_framebuffer_fetch")))
965   Записывает в glFramebufferFetchBarrierQCOM значение (PFNGLFRAMEBUFFERFETCHBARRIERQCOMPROC)((void*)eglGetProcAddress("glFramebufferFetchBarrierQCOM"))
966   Если (glFramebufferFetchBarrierQCOM != nullptr)
968     Вызывает UE_LOGF(LogRHI, Log, "Using QCOM_shader_framebuffer_fetch_noncoherent")
972 Если (CVarDisableEarlyFragmentTests.GetValueOnAnyThread() != 0)
974   Записывает в bRequiresDisabledEarlyFragmentTests значение true
975   Вызывает UE_LOGF(LogRHI, Log, "Disabling early_fragment_tests")
```

<a id="sym-1507081"></a>

## AreAndroidOpenGLRemoteCompileServicesAvailable

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGL.cpp, строка 986 · prototype

```
bool AreAndroidOpenGLRemoteCompileServicesAvailable()
```

[Разбор связанной реализации](symbols-1508.md#sym-1507038)

<a id="sym-1507082"></a>

## FAndroidOpenGL::AreRemoteCompileServicesActive

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGL.cpp, строка 988 · function

```
bool FAndroidOpenGL::AreRemoteCompileServicesActive()
```

AST · строки 988–1015

```
993 Если (AndroidOGLService::GRemoteCompileServicesStarted && AreAndroidOpenGLRemoteCompileServicesAvailable())
995   Если (!AndroidOGLService::GRemoteCompileServicesActive)
997     Объявляет — JNIEnv* Env = FAndroidApplication::GetJavaEnv();
998     Записывает в AndroidOGLService::GRemoteCompileServicesActive значение (bool)Env->CallStaticBooleanMethod(OpenGLRemoteGLProgramCompileJNI.OGLServiceAccessor, OpenGLRemoteGLProgramCompileJNI.AreProgramServicesReady)
999     Если (!AndroidOGLService::GRemoteCompileServicesActive)
1001       Если ((bool)Env->CallStaticBooleanMethod(OpenGLRemoteGLProgramCompileJNI.OGLServiceAccessor, OpenGLRemoteGLProgramCompileJNI.HaveServicesFailed))
1003         Вызывает UE_LOGF(LogRHI, Error, "Remote compile services failed to start.")
1004         Вызывает StopRemoteCompileServices()
1007     Иначе
1009       Вызывает UE_LOGF(LogRHI, Log, "Remote compile services are active.")
1012   Возвращает AndroidOGLService::GRemoteCompileServicesActive
1014 Возвращает false
```

<a id="sym-1507083"></a>

## FAndroidOpenGL::StartRemoteCompileServices

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGL.cpp, строка 1017 · function

```
bool FAndroidOpenGL::StartRemoteCompileServices(int NumServices)
```

AST · строки 1017–1028

```
1019 Объявляет — JNIEnv* Env = FAndroidApplication::GetJavaEnv();
1021 Если (Env && AreAndroidOpenGLRemoteCompileServicesAvailable() && !AndroidOGLService::GRemoteCompileServicesStarted)
1023   Объявляет — bool bUseRobustContexts = AndroidEGL::GetInstance()->IsUsingRobustContext();
1024   Записывает в AndroidOGLService::GRemoteCompileServicesStarted значение (bool)Env->CallStaticBooleanMethod(OpenGLRemoteGLProgramCompileJNI.OGLServiceAccessor, OpenGLRemoteGLProgramCompileJNI.StartRemoteProgramLink, (jint)NumServices, (jboolean)bUseRobustContexts, /*bUseVulkan*/(jboolean)false)
1027 Возвращает AndroidOGLService::GRemoteCompileServicesStarted
```

<a id="sym-1507084"></a>

## FAndroidOpenGL::StopRemoteCompileServices

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGL.cpp, строка 1030 · function

```
void FAndroidOpenGL::StopRemoteCompileServices()
```

AST · строки 1030–1044

```
1032 Объявляет — bool bExpected = true;
1033 Если (AndroidOGLService::GRemoteCompileServicesStarted.compare_exchange_strong(bExpected, false))
1035   Вызывает UE_LOGF(LogRHI, Log, "Stopping Remote Compile Services")
1036   Записывает в AndroidOGLService::GRemoteCompileServicesActive значение false
1037   Объявляет — JNIEnv* Env = FAndroidApplication::GetJavaEnv();
1039   Если (Env && ensure(AreAndroidOpenGLRemoteCompileServicesAvailable()))
1041     Вызывает Env->CallStaticVoidMethod(OpenGLRemoteGLProgramCompileJNI.OGLServiceAccessor, OpenGLRemoteGLProgramCompileJNI.StopRemoteProgramLink)
```

<a id="sym-1507085"></a>

## FAndroidOpenGL::DispatchAndWaitForRemoteGLProgramCompile

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGL.cpp, строка 1046 · function

```
TArray<uint8> FAndroidOpenGL::DispatchAndWaitForRemoteGLProgramCompile(FGraphicsPipelineStateInitializer::EPSOPrecacheCompileType PSOCompileType,const TArrayView<uint8> ContextData,const TArray<ANSICHAR> & VertexGlslCode,const TArray<ANSICHAR> & PixelGlslCode,const TArray<ANSICHAR> & ComputeGlslCode,FString & FailureMessageOUT)
```

AST · строки 1046–1110

```
1048 Объявляет — bool bResult = false;
1049 Объявляет — JNIEnv* Env = FAndroidApplication::GetJavaEnv();
1050 Объявляет — TArray<uint8> CompiledProgramBinary;
1051 Объявляет — FString ErrorMessage;
1053 Если (Env && ensure(AndroidOGLService::GRemoteCompileServicesActive) && ensure(AreAndroidOpenGLRemoteCompileServicesAvailable()))
1056   Объявляет — auto jVS = NewScopedJavaObject(Env, Env->NewStringUTF(TCHAR_TO_UTF8(ANSI_TO_TCHAR(VertexGlslCode.IsEmpty() ? "" : VertexGlslCode.GetData()))));
1057   Объявляет — auto jPS = NewScopedJavaObject(Env, Env->NewStringUTF(TCHAR_TO_UTF8(ANSI_TO_TCHAR(PixelGlslCode.IsEmpty() ? "" : PixelGlslCode.GetData()))));
1058   Объявляет — auto jCS = NewScopedJavaObject(Env, Env->NewStringUTF(TCHAR_TO_UTF8(ANSI_TO_TCHAR(ComputeGlslCode.IsEmpty() ? "" : ComputeGlslCode.GetData()))));
1059   Объявляет — auto ProgramKeyBuffer = NewScopedJavaObject(Env, Env->NewByteArray(ContextData.Num()));
1060   Вызывает Env->SetByteArrayRegion(*ProgramKeyBuffer, 0, ContextData.Num(), reinterpret_cast<const jbyte*>(ContextData.GetData()))
1062   Объявляет — bool bEnableTimeOuts = !FPlatformMisc::IsDebuggerPresent();
1063   Объявляет — FPlatformDynamicRHI::FPSOServicePriInfo PriorityInfo(PSOCompileType);
1064   Объявляет — auto ProgramResponseObj = NewScopedJavaObject(Env, Env->CallStaticObjectMethod(OpenGLRemoteGLProgramCompileJNI.OGLServiceAccessor, OpenGLRemoteGLProgramCompileJNI.DispatchProgramLink, *ProgramKeyBuffer, PriorityInfo.GetPriorityInfo(), *jVS, *jPS, *jCS, bEnableTimeOuts));
1065   Вызывает CHECK_JNI_EXCEPTIONS(Env)
1067   Если (*ProgramResponseObj)
1069     Объявляет — bool bSucceeded = (bool)Env->GetBooleanField(*ProgramResponseObj, OpenGLRemoteGLProgramCompileJNI.ProgramResponse_SuccessField);
1070     Если (bSucceeded)
1072       Объявляет — auto ProgramResult = NewScopedJavaObject(Env, (jbyteArray)Env->GetObjectField(*ProgramResponseObj, OpenGLRemoteGLProgramCompileJNI.ProgramResponse_CompiledBinaryField));
1073       Объявляет — int len = Env->GetArrayLength(*ProgramResult);
1074       Вызывает CompiledProgramBinary.SetNumUninitialized(len)
1075       Вызывает Env->GetByteArrayRegion(*ProgramResult, 0, len, reinterpret_cast<jbyte*>(CompiledProgramBinary.GetData()))
1076       Объявляет — float CompilationDuration = (float)Env->GetFloatField(*ProgramResponseObj, OpenGLRemoteGLProgramCompileJNI.ProgramResponse_CompilationDurationField);
1077       Вызывает AccumulatePSOMetrics(CompilationDuration)
1079     Иначе
1081       Если (AndroidOGLService::bOneTimeErrorEncountered.exchange(true) == false)
1083         Вызывает FGenericCrashContext::SetEngineData(TEXT("Android.PSOService"), TEXT("ec"))
1086       Записывает в FailureMessageOUT значение FJavaHelper::FStringFromLocalRef(Env, (jstring)Env->GetObjectField(*ProgramResponseObj, OpenGLRemoteGLProgramCompileJNI.ProgramResponse_ErrorField))
1087       Вызывает check(!FailureMessageOUT.IsEmpty())
1090   Иначе
1092     Если (AndroidOGLService::bOneTimeErrorEncountered.exchange(true) == false)
1094       Вызывает FGenericCrashContext::SetEngineData(TEXT("Android.PSOService"), TEXT("es"))
1096     Записывает в FailureMessageOUT значение TEXT("Remote compiler failed.")
1099   Если (CompiledProgramBinary.IsEmpty())
1101     Вызывает check(!FailureMessageOUT.IsEmpty())
1102     Если ((AndroidOGLService::TotalErrors++) == FPlatformDynamicRHI::GetPSOServiceFailureThreshold())
1104       Вызывает StopRemoteCompileServices()
1105       Записывает в FailureMessageOUT значение TEXT("Remote compiler passed failure threshold, disabling further remote compiles.")
1109 Возвращает CompiledProgramBinary
```

<a id="sym-1507086"></a>

## FAndroidOpenGL::HasHardwareHiddenSurfaceRemoval

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGL.h, строка 16 · function

```
bool FAndroidOpenGL::HasHardwareHiddenSurfaceRemoval()
```

AST · строки 16–16

```
16 Возвращает bHasHardwareHiddenSurfaceRemoval
```

<a id="sym-1507087"></a>

## FAndroidOpenGL::SupportsFramebufferSRGBEnable

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGL.h, строка 18 · prototype

```
bool FAndroidOpenGL::SupportsFramebufferSRGBEnable()
```

[Разбор связанной реализации](symbols-1508.md#sym-1507072)

<a id="sym-1507088"></a>

## FAndroidOpenGL::DeleteSync

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGL.h, строка 20 · function

```
void FAndroidOpenGL::DeleteSync(UGLsync Sync)
```

AST · строки 20–26

```
22 Если (GUseThreadedRendering)
24   Вызывает glDeleteSync( Sync )
```

<a id="sym-1507089"></a>

## FAndroidOpenGL::FenceSync

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGL.h, строка 28 · function

```
UGLsync FAndroidOpenGL::FenceSync(GLenum Condition,GLbitfield Flags)
```

AST · строки 28–31

```
30 Возвращает GUseThreadedRendering ? glFenceSync( Condition, Flags ) : 0
```

<a id="sym-1507090"></a>

## FAndroidOpenGL::IsSync

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGL.h, строка 33 · function

```
bool FAndroidOpenGL::IsSync(UGLsync Sync)
```

AST · строки 33–40

```
35 Если (GUseThreadedRendering)
37   Возвращает (glIsSync( Sync ) == GL_TRUE) ? true : false
39 Возвращает true
```

<a id="sym-1507091"></a>

## FAndroidOpenGL::ClientWaitSync

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGL.h, строка 42 · function

```
EFenceResult FAndroidOpenGL::ClientWaitSync(UGLsync Sync,GLbitfield Flags,GLuint64 Timeout)
```

AST · строки 42–56

```
44 Если (GUseThreadedRendering)
46   Объявляет — GLenum Result = glClientWaitSync( Sync, Flags, Timeout );
47   Выбор ветви — switch (Result)
49     Ветка GL_ALREADY_SIGNALED
49       Возвращает FR_AlreadySignaled
50     Ветка GL_TIMEOUT_EXPIRED
50       Возвращает FR_TimeoutExpired
51     Ветка GL_CONDITION_SATISFIED
51       Возвращает FR_ConditionSatisfied
53   Возвращает FR_WaitFailed
55 Возвращает FR_ConditionSatisfied
```

<a id="sym-1507092"></a>

## FAndroidOpenGL::SupportsTimestampQueries

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGL.h, строка 60 · function

```
bool FAndroidOpenGL::SupportsTimestampQueries()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 60–60

```
60 Возвращает false
```

<a id="sym-1507093"></a>

## FAndroidOpenGL::SupportsDisjointTimeQueries

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGL.h, строка 61 · function

```
bool FAndroidOpenGL::SupportsDisjointTimeQueries()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 61–61

```
61 Возвращает false
```

<a id="sym-1507094"></a>

## FAndroidOpenGL::SupportsImageExternal

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGL.h, строка 71 · function

```
bool FAndroidOpenGL::SupportsImageExternal()
```

AST · строки 71–71

```
71 Возвращает bSupportsImageExternal
```

<a id="sym-1507095"></a>

## FAndroidOpenGL::GetImageExternalType

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGL.h, строка 73 · function

```
EImageExternalType FAndroidOpenGL::GetImageExternalType()
```

AST · строки 73–73

```
73 Возвращает ImageExternalType
```

<a id="sym-1507096"></a>

## FAndroidOpenGL::GetMaxComputeUniformComponents

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGL.h, строка 75 · function

```
GLint FAndroidOpenGL::GetMaxComputeUniformComponents()
```

AST · строки 75–75

```
75 Вызывает check(MaxComputeUniformComponents != -1)
75 Возвращает MaxComputeUniformComponents
```

<a id="sym-1507097"></a>

## FAndroidOpenGL::GetFirstComputeUAVUnit

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGL.h, строка 76 · function

```
GLint FAndroidOpenGL::GetFirstComputeUAVUnit()
```

AST · строки 76–76

```
76 Возвращает 0
```

<a id="sym-1507098"></a>

## FAndroidOpenGL::GetMaxComputeUAVUnits

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGL.h, строка 77 · function

```
GLint FAndroidOpenGL::GetMaxComputeUAVUnits()
```

AST · строки 77–77

```
77 Вызывает check(MaxComputeUAVUnits != -1)
77 Возвращает MaxComputeUAVUnits
```

<a id="sym-1507099"></a>

## FAndroidOpenGL::GetFirstVertexUAVUnit

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGL.h, строка 78 · function

```
GLint FAndroidOpenGL::GetFirstVertexUAVUnit()
```

AST · строки 78–78

```
78 Возвращает 0
```

<a id="sym-1507100"></a>

## FAndroidOpenGL::GetFirstPixelUAVUnit

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGL.h, строка 79 · function

```
GLint FAndroidOpenGL::GetFirstPixelUAVUnit()
```

AST · строки 79–79

```
79 Возвращает 0
```

<a id="sym-1507101"></a>

## FAndroidOpenGL::GetMaxPixelUAVUnits

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGL.h, строка 80 · function

```
GLint FAndroidOpenGL::GetMaxPixelUAVUnits()
```

AST · строки 80–80

```
80 Вызывает check(MaxPixelUAVUnits != -1)
80 Возвращает MaxPixelUAVUnits
```

<a id="sym-1507102"></a>

## FAndroidOpenGL::GetMaxCombinedUAVUnits

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGL.h, строка 81 · function

```
GLint FAndroidOpenGL::GetMaxCombinedUAVUnits()
```

AST · строки 81–81

```
81 Возвращает MaxCombinedUAVUnits
```

<a id="sym-1507103"></a>

## FAndroidOpenGL::FrameBufferFetchBarrier

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGL.h, строка 83 · function

```
void FAndroidOpenGL::FrameBufferFetchBarrier()
```

AST · строки 83–89

```
85 Если (glFramebufferFetchBarrierQCOM)
87   Вызывает glFramebufferFetchBarrierQCOM()
```

<a id="sym-1507104"></a>

## FAndroidOpenGL::ProcessExtensions

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGL.h, строка 91 · prototype

```
void FAndroidOpenGL::ProcessExtensions(const FString & ExtensionsString)
```

[Разбор связанной реализации](symbols-1508.md#sym-1507080)

<a id="sym-1507105"></a>

## FAndroidOpenGL::SetupDefaultGLContextState

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGL.h, строка 92 · prototype

```
void FAndroidOpenGL::SetupDefaultGLContextState(const FString & ExtensionsString)
```

[Разбор связанной реализации](symbols-1508.md#sym-1507075)

<a id="sym-1507106"></a>

## FAndroidOpenGL::RequiresAdrenoTilingModeHint

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGL.h, строка 94 · prototype

```
bool FAndroidOpenGL::RequiresAdrenoTilingModeHint()
```

[Разбор связанной реализации](symbols-1508.md#sym-1507076)

<a id="sym-1507107"></a>

## FAndroidOpenGL::EnableAdrenoTilingModeHint

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGL.h, строка 95 · prototype

```
void FAndroidOpenGL::EnableAdrenoTilingModeHint(bool bEnable)
```

[Разбор связанной реализации](symbols-1508.md#sym-1507077)

<a id="sym-1507108"></a>

## FAndroidOpenGL::ResetNonCoherentFramebufferFetch

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGL.h, строка 98 · prototype

```
bool FAndroidOpenGL::ResetNonCoherentFramebufferFetch()
```

[Разбор связанной реализации](symbols-1508.md#sym-1507078)

<a id="sym-1507109"></a>

## FAndroidOpenGL::DisableNonCoherentFramebufferFetch

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGL.h, строка 99 · prototype

```
void FAndroidOpenGL::DisableNonCoherentFramebufferFetch()
```

[Разбор связанной реализации](symbols-1508.md#sym-1507079)

<a id="sym-1507110"></a>

## FAndroidOpenGL::GetMajorVersion

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGL.h, строка 106 · function

```
GLuint FAndroidOpenGL::GetMajorVersion()
```

AST · строки 106–109

```
108 Возвращает GLMajorVerion
```

<a id="sym-1507111"></a>

## FAndroidOpenGL::GetMinorVersion

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGL.h, строка 111 · function

```
GLuint FAndroidOpenGL::GetMinorVersion()
```

AST · строки 111–114

```
113 Возвращает GLMinorVersion
```

<a id="sym-1507112"></a>

## FAndroidOpenGL::DispatchAndWaitForRemoteGLProgramCompile

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGL.h, строка 123 · prototype

```
TArray<uint8> FAndroidOpenGL::DispatchAndWaitForRemoteGLProgramCompile(FGraphicsPipelineStateInitializer::EPSOPrecacheCompileType PSOCompileType,const TArrayView<uint8> ContextData,const TArray<ANSICHAR> & VertexGlslCode,const TArray<ANSICHAR> & PixelGlslCode,const TArray<ANSICHAR> & ComputeGlslCode,FString & FailureMessageOUT)
```

[Разбор связанной реализации](symbols-1508.md#sym-1507085)

Комментарий исходника

```
interface to remote GLES program compiler
```

<a id="sym-1507113"></a>

## FAndroidOpenGL::AreRemoteCompileServicesActive

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGL.h, строка 124 · prototype

```
bool FAndroidOpenGL::AreRemoteCompileServicesActive()
```

[Разбор связанной реализации](symbols-1508.md#sym-1507082)

<a id="sym-1507114"></a>

## FAndroidOpenGL::StartRemoteCompileServices

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGL.h, строка 125 · prototype

```
bool FAndroidOpenGL::StartRemoteCompileServices(int NumServices)
```

[Разбор связанной реализации](symbols-1508.md#sym-1507083)

<a id="sym-1507115"></a>

## FAndroidOpenGL::StopRemoteCompileServices

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGL.h, строка 126 · prototype

```
void FAndroidOpenGL::StopRemoteCompileServices()
```

[Разбор связанной реализации](symbols-1508.md#sym-1507084)

<a id="sym-1507116"></a>

## FSwappyThreadManager::FSwappyThreadManager

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGLFramePacer.cpp, строка 27 · function

```
FSwappyThreadManager::FSwappyThreadManager()
```

AST · строки 27–59

```
29 Записывает в start значение [](SwappyThreadId* thread_id, void* (*thread_func)(void*), void* user_data) { FRWScopeLock Lock(SwappyThreadManagerMutex, SLT_Write); static int ThreadCount = 0; TUniquePtr<FThread> NewThread = MakeUnique<FThread>(*FString::Printf(TEXT("SwappyThread%d"), ThreadCount++), [thread_func, user_data]() {thread_func(user_data); }); if (NewThread->GetThreadId()) { *thread_id = NewThread->GetThreadId(); Threads.Add(*thread_id, MoveTemp(NewThread)); return 0; } return -1; }
44 Записывает в join значение [](SwappyThreadId thread_id) { FRWScopeLock Lock(SwappyThreadManagerMutex, SLT_Write); TUniquePtr<FThread> ThreadPtr; if(ensure(Threads.RemoveAndCopyValue(thread_id, ThreadPtr))) { ThreadPtr->Join(); } }
54 Записывает в joinable значение [](SwappyThreadId thread_id) { FRWScopeLock Lock(SwappyThreadManagerMutex, SLT_ReadOnly); return Threads[thread_id]->IsJoinable(); }
```

<a id="sym-1507117"></a>

## FSwappyThreadManager::FSwappyThreadManager::__anonef8a39bf0102

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGLFramePacer.cpp, строка 31 · function

```
FSwappyThreadManager::FSwappyThreadManager::__anonef8a39bf0102(SwappyThreadId* thread_id, void* (*thread_func)(void*), void* user_data)
```

Лямбда AST · строки 31–42

```
29 Захват лямбды — []
32 Объявляет — FRWScopeLock Lock(SwappyThreadManagerMutex, SLT_Write);
33 Объявляет — static int ThreadCount = 0;
34 Объявляет — TUniquePtr<FThread> NewThread = MakeUnique<FThread>(*FString::Printf(TEXT("SwappyThread%d"), ThreadCount++), [thread_func, user_data]() {thread_func(user_data); });
35 Если (NewThread->GetThreadId())
37   Записывает в *thread_id значение NewThread->GetThreadId()
38   Вызывает Threads.Add(*thread_id, MoveTemp(NewThread))
39   Возвращает 0
41 Возвращает -1
```

<a id="sym-1507118"></a>

## FSwappyThreadManager::FSwappyThreadManager::__anonef8a39bf0102::__anonef8a39bf0202

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGLFramePacer.cpp, строка 34 · function

```
FSwappyThreadManager::FSwappyThreadManager::__anonef8a39bf0102::__anonef8a39bf0202()
```

Лямбда AST · строки 34–34

```
34 Захват лямбды — [thread_func, user_data]
34 Вызывает thread_func(user_data)
```

<a id="sym-1507119"></a>

## FSwappyThreadManager::FSwappyThreadManager::__anonef8a39bf0302

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGLFramePacer.cpp, строка 45 · function

```
FSwappyThreadManager::FSwappyThreadManager::__anonef8a39bf0302(SwappyThreadId thread_id)
```

Лямбда AST · строки 45–52

```
44 Захват лямбды — []
46 Объявляет — FRWScopeLock Lock(SwappyThreadManagerMutex, SLT_Write);
47 Объявляет — TUniquePtr<FThread> ThreadPtr;
48 Если (ensure(Threads.RemoveAndCopyValue(thread_id, ThreadPtr)))
50   Вызывает ThreadPtr->Join()
```

<a id="sym-1507120"></a>

## FSwappyThreadManager::FSwappyThreadManager::__anonef8a39bf0402

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGLFramePacer.cpp, строка 55 · function

```
FSwappyThreadManager::FSwappyThreadManager::__anonef8a39bf0402(SwappyThreadId thread_id)
```

Лямбда AST · строки 55–58

```
54 Захват лямбды — []
56 Объявляет — FRWScopeLock Lock(SwappyThreadManagerMutex, SLT_ReadOnly);
57 Возвращает Threads[thread_id]->IsJoinable()
```

<a id="sym-1507121"></a>

## FAndroidOpenGLFramePacer::Init

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGLFramePacer.cpp, строка 69 · function

```
void FAndroidOpenGLFramePacer::Init()
```

AST · строки 69–90

```
71 Записывает в bSwappyInit значение false
72 Ветка препроцессора — #if USE_ANDROID_OPENGL_SWAPPY
73   Если (FAndroidPlatformRHIFramePacer::CVarUseSwappyForFramePacing.GetValueOnAnyThread() == 1)
76     Вызывает InitSwappy()
78   Иначе
81     Вызывает FAndroidPlatformRHIFramePacer::CVarUseSwappyForFramePacing.AsVariable()->SetOnChangedCallback(FConsoleVariableDelegate::CreateLambda([this](IConsoleVariable* Variable) { if (Variable->GetInt() == 1) { InitSwappy(); } }))
```

<a id="sym-1507122"></a>

## FAndroidOpenGLFramePacer::Init::__anonef8a39bf0502

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGLFramePacer.cpp, строка 82 · function

```
FAndroidOpenGLFramePacer::Init::__anonef8a39bf0502(IConsoleVariable* Variable)
```

Лямбда AST · строки 82–87

```
81 Захват лямбды — [this]
83 Если (Variable->GetInt() == 1)
85   Вызывает InitSwappy()
```

<a id="sym-1507123"></a>

## AndroidGL::SwappyPostWaitCallback

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGLFramePacer.cpp, строка 96 · function

```
void AndroidGL::SwappyPostWaitCallback(void *,int64_t cpu_time_ns,int64_t gpu_time_ns)
```

AST · строки 96–103

```
98 Объявляет — const double GPUTimeInSeconds = (double)gpu_time_ns / 1000000000.0;
100 Объявляет — uint64 Cycles = GPUTimeInSeconds / FPlatformTime::GetSecondsPerCycle64();
102 Вызывает GetDynamicRHI<FOpenGLDynamicRHI>()->RHISetExternalGPUTime(Cycles)
```

<a id="sym-1507124"></a>

## AndroidGL::SetSwappyPostWaitCallback

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGLFramePacer.cpp, строка 105 · function

```
void AndroidGL::SetSwappyPostWaitCallback()
```

AST · строки 105–114

```
107 Объявляет — SwappyTracer Tracer = { 0 };
108 Записывает в Tracer.postWait значение AndroidGL::SwappyPostWaitCallback
109 Вызывает SwappyGL_injectTracer(&Tracer)
111 Объявляет — int32 FrameTimeFenceInMillis = FAndroidPlatformRHIFramePacer::CVarSwappyGPUFrameTimeFence.GetValueOnAnyThread();
113 Вызывает SwappyGL_setFenceTimeoutNS(FrameTimeFenceInMillis * 1000000)
```

<a id="sym-1507125"></a>

## FAndroidOpenGLFramePacer::InitSwappy

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGLFramePacer.cpp, строка 117 · function

```
void FAndroidOpenGLFramePacer::InitSwappy()
```

AST · строки 117–140

```
120 Если (!bSwappyInit)
122   Объявляет — extern void LoadSwappy();
123   Вызывает LoadSwappy()
125   Если ( !FParse::Param(FCommandLine::Get(), TEXT("UseSwappyThreads")) )
127     Вызывает Swappy_setThreadFunctions(&SwappyThreads)
130   Объявляет — JNIEnv* Env = FAndroidApplication::GetJavaEnv();
131   Если (ensure(Env))
133     Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Init Swappy: version %d"), Swappy_version())
134     Вызывает SwappyGL_init(Env, FJavaWrapper::GameActivityThis)
136     Вызывает AndroidGL::SetSwappyPostWaitCallback()
138   Записывает в bSwappyInit значение true
```

<a id="sym-1507126"></a>

## FAndroidOpenGLFramePacer::~FAndroidOpenGLFramePacer

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGLFramePacer.cpp, строка 143 · function

```
FAndroidOpenGLFramePacer::~FAndroidOpenGLFramePacer()
```

AST · строки 143–154

```
145 Ветка препроцессора — #if USE_ANDROID_OPENGL_SWAPPY
146   Вызывает FAndroidPlatformRHIFramePacer::CVarUseSwappyForFramePacing.AsVariable()->SetOnChangedCallback(FConsoleVariableDelegate())
147   Если (bSwappyInit)
149     Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT("Shutdown Swappy"))
150     Вызывает SwappyGL_destroy()
151     Записывает в bSwappyInit значение false
```

<a id="sym-1507127"></a>

## CanUseGetFrameTimestamps

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGLFramePacer.cpp, строка 159 · function

```
bool CanUseGetFrameTimestamps()
```

AST · строки 159–166

```
161 Возвращает FAndroidPlatformRHIFramePacer::CVarUseGetFrameTimestamps.GetValueOnAnyThread() && eglGetFrameTimestampsANDROID_p && eglGetNextFrameIdANDROID_p && eglPresentationTimeANDROID_p && (GGetTimeStampsRetryCount < FAndroidPlatformRHIFramePacer::CVarTimeStampErrorRetryCount.GetValueOnAnyThread())
```

<a id="sym-1507128"></a>

## CanUseGetFrameTimestampsForThisFrame

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGLFramePacer.cpp, строка 167 · function

```
bool CanUseGetFrameTimestampsForThisFrame()
```

AST · строки 167–170

```
169 Возвращает CanUseGetFrameTimestamps() && GGetTimeStampsSucceededThisFrame
```

<a id="sym-1507129"></a>

## ShouldUseGPUFencesToLimitLatency

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGLFramePacer.cpp, строка 172 · function

```
bool ShouldUseGPUFencesToLimitLatency()
```

AST · строки 172–179

```
174 Если (CanUseGetFrameTimestampsForThisFrame())
176   Возвращает true
178 Возвращает FAndroidPlatformRHIFramePacer::CVarDisableOpenGLGPUSync.GetValueOnAnyThread() == 0
```

<a id="sym-1507130"></a>

## AndroidThunkCpp_GetMetaDataFloat

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGLFramePacer.cpp, строка 188 · prototype

```
float AndroidThunkCpp_GetMetaDataFloat(const FString & Key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1507131"></a>

## FAndroidOpenGLFramePacer::SupportsFramePaceInternal

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGLFramePacer.cpp, строка 190 · function

```
bool FAndroidOpenGLFramePacer::SupportsFramePaceInternal(int32 QueryFramePace,int32 & OutRefreshRate,int32 & OutSyncInterval)
```

AST · строки 190–234

```
192 Ветка препроцессора — #if USE_ANDROID_OPENGL_SWAPPY
193   Если (FAndroidPlatformRHIFramePacer::CVarUseSwappyForFramePacing.GetValueOnAnyThread() == 1)
195     Объявляет — TArray<int32> RefreshRates = FAndroidMisc::GetSupportedNativeDisplayRefreshRates();
196     Вызывает RefreshRates.Sort()
197     Объявляет — FString RefreshRatesString;
198     Перебор — for (int32 Rate : RefreshRates)
200       Обновляет RefreshRatesString операцией += с FString::Printf(TEXT(" %d"), Rate)
202     Вызывает UE_LOGF(LogRHI, Log, "FAndroidOpenGLFramePacer -> Supported Refresh Rates:%ls", *RefreshRatesString)
204     Перебор — for (int32 Rate : RefreshRates)
206       Если ((Rate % QueryFramePace) == 0)
208         Вызывает UE_LOGF(LogRHI, Log, "Supports %d using refresh rate %d and sync interval %d", QueryFramePace, Rate, Rate / QueryFramePace)
209         Записывает в OutRefreshRate значение Rate
210         Записывает в OutSyncInterval значение Rate / QueryFramePace
211         Возвращает true
216     Если (FAndroidPlatformRHIFramePacer::CVarSupportNonVSyncMultipleFrameRates.GetValueOnAnyThread() == 1)
218       Перебор — for (int32 Rate : RefreshRates)
220         Если (Rate > QueryFramePace)
222           Вызывает UE_LOGF(LogRHI, Log, "Supports %d using refresh rate %d with naive frame pacing", QueryFramePace, Rate)
223           Записывает в OutRefreshRate значение Rate
224           Записывает в OutSyncInterval значение 0
225           Возвращает true
231 Записывает в OutRefreshRate значение QueryFramePace
232 Записывает в OutSyncInterval значение 0
233 Возвращает FGenericPlatformRHIFramePacer::SupportsFramePace(QueryFramePace)
```

<a id="sym-1507132"></a>

## FAndroidOpenGLFramePacer::SupportsFramePace

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGLFramePacer.cpp, строка 236 · function

```
bool FAndroidOpenGLFramePacer::SupportsFramePace(int32 QueryFramePace)
```

AST · строки 236–240

```
238 Объявляет — int32 TempRefreshRate, TempSyncInterval;
239 Возвращает SupportsFramePaceInternal(QueryFramePace, TempRefreshRate, TempSyncInterval)
```

<a id="sym-1507133"></a>

## AndroidThunkCpp_IsXRImmersiveHMDApplication

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGLFramePacer.cpp, строка 242 · prototype

```
bool AndroidThunkCpp_IsXRImmersiveHMDApplication()
```

Реализация для этой записи пока не установлена.

<a id="sym-1507134"></a>

## AndroidThunkCpp_IsStandaloneApplication

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGLFramePacer.cpp, строка 243 · prototype

```
bool AndroidThunkCpp_IsStandaloneApplication()
```

Реализация для этой записи пока не установлена.

<a id="sym-1507135"></a>

## FAndroidOpenGLFramePacer::SwapBuffers

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGLFramePacer.cpp, строка 245 · function

```
bool FAndroidOpenGLFramePacer::SwapBuffers(FPlatformOpenGLSurfaceContext * SurfaceContext,bool bLockToVsync)
```

AST с фрагментами · строки 245–633

```
247 Вызывает SCOPED_NAMED_EVENT(STAT_OpenGLSwapBuffersTime, FColor::Red)
249 Ветка препроцессора — #if !UE_BUILD_SHIPPING
250   Если (FAndroidPlatformRHIFramePacer::CVarStallSwap.GetValueOnAnyThread() > 0.0f)
252     Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_Swap_Intentional_Stall)
253     Вызывает FPlatformProcess::Sleep(FAndroidPlatformRHIFramePacer::CVarStallSwap.GetValueOnRenderThread() / 1000.0f)
257 Вызывает VERIFY_EGL_SCOPE()
259 Объявляет — AndroidEGL* AnEGL = AndroidEGL::GetInstance();
260 Объявляет — EGLDisplay eglDisplay = AnEGL->GetDisplay();
261 Объявляет — EGLSurface eglSurface = SurfaceContext->eglSurface;
262 Объявляет — int32 SyncInterval = FAndroidPlatformRHIFramePacer::GetLegacySyncInterval();
264 Если (SurfaceContext->IsUsingWindowedSurface() == false && !AndroidThunkCpp_IsXRImmersiveHMDApplication() && !AndroidThunkCpp_IsStandaloneApplication())
267   Вызывает FPlatformProcess::Sleep(0.1)
268   Возвращает true
271 Объявляет — bool bPrintMethod = false;
273 Ветка препроцессора — #if USE_ANDROID_OPENGL_SWAPPY
274   Объявляет — int32 CurrentFramePace = 0;
275   Если (FAndroidPlatformRHIFramePacer::CVarUseSwappyForFramePacing.GetValueOnRenderThread() != 0 && (CurrentFramePace = FAndroidPlatformRHIFramePacer::GetFramePace()) != 0 && ensure(bSwappyInit))
277     Объявляет — ANativeWindow* CurrentNativeWindow = SurfaceContext->Window;
278     Если (CurrentNativeWindow != CachedNativeWindow)
280       Записывает в CachedNativeWindow значение CurrentNativeWindow
281       Вызывает UE_LOGF(LogRHI, Verbose, "Swappy - setting native window %p", CachedNativeWindow)
282       Вызывает SwappyGL_setWindow(CurrentNativeWindow)
286     Если (CurrentFramePace != CachedFramePace)
288       Записывает в CachedFramePace значение CurrentFramePace
289       Вызывает SupportsFramePaceInternal(CurrentFramePace, CachedRefreshRate, CachedSyncInterval)
290       Вызывает SwappyGL_resetFramePacing()
293     Вызывает SwappyGL_setAutoSwapInterval(false)
294     Если (CachedSyncInterval != 0)
297       Вызывает UE_LOG(LogRHI, Verbose, TEXT("Setting swappy to interval of %" PRId64 " (%d fps)"), (int64)(1000000000L) / (int64)CurrentFramePace, CurrentFramePace)
298       Вызывает SwappyGL_setSwapIntervalNS((1000000000L) / (int64)CurrentFramePace)
300     Иначе
303       Вызывает SwappyGL_setSwapIntervalNS((1000000000L) / (int64)CachedRefreshRate)
306       Объявляет — float MinTimeBetweenFrames = (1.f / CurrentFramePace);
307       Объявляет — float ThisTime = FPlatformTime::Seconds() - LastTimeEmulatedSync;
308       Если (ThisTime > 0 && ThisTime < MinTimeBetweenFrames)
310         Вызывает FPlatformProcess::Sleep(MinTimeBetweenFrames - ThisTime)
314     Вызывает SwappyGL_swap(eglDisplay, eglSurface)
315     Записывает в LastTimeEmulatedSync значение FPlatformTime::Seconds()
317   Фрагмент с неоднозначным синтаксисом — else
320 Если (DesiredSyncIntervalRelativeTo60Hz != SyncInterval)
322   Записывает в GGetTimeStampsRetryCount значение 0
324   Записывает в bPrintMethod значение true
325   Записывает в DesiredSyncIntervalRelativeTo60Hz значение SyncInterval
326   Записывает в DriverRefreshRate значение 60.0f
327   Записывает в DriverRefreshNanos значение 16666666
330   Объявляет — EGLnsecsANDROID EGL_COMPOSITE_DEADLINE_ANDROID_Value = -1;
331   Объявляет — EGLnsecsANDROID EGL_COMPOSITE_INTERVAL_ANDROID_Value = -1;
332   Объявляет — EGLnsecsANDROID EGL_COMPOSITE_TO_PRESENT_LATENCY_ANDROID_Value = -1;
334   Если (eglGetCompositorTimingANDROID_p)
337     Объявляет — EGLint Item = EGL_COMPOSITE_DEADLINE_ANDROID;
338     Если (!eglGetCompositorTimingANDROID_p(eglDisplay, eglSurface, 1, &Item, &EGL_COMPOSITE_DEADLINE_ANDROID_Value))
340       Записывает в EGL_COMPOSITE_DEADLINE_ANDROID_Value значение -1
344     Объявляет — EGLint Item = EGL_COMPOSITE_INTERVAL_ANDROID;
345     Если (!eglGetCompositorTimingANDROID_p(eglDisplay, eglSurface, 1, &Item, &EGL_COMPOSITE_INTERVAL_ANDROID_Value))
347       Записывает в EGL_COMPOSITE_INTERVAL_ANDROID_Value значение -1
351     Объявляет — EGLint Item = EGL_COMPOSITE_TO_PRESENT_LATENCY_ANDROID;
352     Если (!eglGetCompositorTimingANDROID_p(eglDisplay, eglSurface, 1, &Item, &EGL_COMPOSITE_TO_PRESENT_LATENCY_ANDROID_Value))
354       Записывает в EGL_COMPOSITE_TO_PRESENT_LATENCY_ANDROID_Value значение -1
357     Вызывает UE_LOGF(LogRHI, Log, "AndroidEGL:SwapBuffers eglGetCompositorTimingANDROID EGL_COMPOSITE_DEADLINE_ANDROID=%lld, EGL_COMPOSITE_INTERVAL_ANDROID=%lld, EGL_COMPOSITE_TO_PRESENT_LATENCY_ANDROID=%lld", EGL_COMPOSITE_DEADLINE_ANDROID_Value, EGL_COMPOSITE_INTERVAL_ANDROID_Value, EGL_COMPOSITE_TO_PRESENT_LATENCY_ANDROID_Value )
364   Объявляет — float RefreshRate = AndroidThunkCpp_GetMetaDataFloat(TEXT("unreal.display.getRefreshRate"));
366   Вызывает UE_LOGF(LogRHI, Log, "JNI Display getRefreshRate=%f", RefreshRate )
370   Если (EGL_COMPOSITE_INTERVAL_ANDROID_Value >= 4000000 && EGL_COMPOSITE_INTERVAL_ANDROID_Value <= 41666666)
372     Записывает в DriverRefreshRate значение float(1000000000.0 / double(EGL_COMPOSITE_INTERVAL_ANDROID_Value))
373     Записывает в DriverRefreshNanos значение EGL_COMPOSITE_INTERVAL_ANDROID_Value
375   Иначе
375     Если (RefreshRate >= 24.0f && RefreshRate <= 250.0f)
377       Записывает в DriverRefreshRate значение RefreshRate
378       Записывает в DriverRefreshNanos значение int64(0.5 + 1000000000.0 / double(RefreshRate))
381   Вызывает UE_LOGF(LogRHI, Log, "Final display timing metrics: DriverRefreshRate=%7.4f  DriverRefreshNanos=%lld", DriverRefreshRate, DriverRefreshNanos )
387   Объявляет — EGLint MinSwapInterval, MaxSwapInterval;
388   Вызывает AnEGL->GetSwapIntervalRange(MinSwapInterval, MaxSwapInterval)
390   Объявляет — int64 SyncIntervalNanos = (30 + 1000000000l * int64(SyncInterval)) / 60;
392   Объявляет — int32 UnderDriverInterval = int32(SyncIntervalNanos / DriverRefreshNanos);
393   Объявляет — int32 OverDriverInterval = UnderDriverInterval + 1;
395   Объявляет — int64 UnderNanos = int64(UnderDriverInterval) * DriverRefreshNanos;
396   Объявляет — int64 OverNanos = int64(OverDriverInterval) * DriverRefreshNanos;
398   Записывает в DesiredSyncIntervalRelativeToDevice значение (FMath::Abs(SyncIntervalNanos - UnderNanos) < FMath::Abs(SyncIntervalNanos - OverNanos)) ? UnderDriverInterval : OverDriverInterval
401   Объявляет — int32 DesiredDriverSyncInterval = FMath::Clamp<int32>(DesiredSyncIntervalRelativeToDevice, MinSwapInterval, MaxSwapInterval);
403   Вызывает UE_LOGF(LogRHI, Log, "AndroidEGL:SwapBuffers Min=%d, Max=%d, Request=%d, ClosestDriver=%d, SetDriver=%d", MinSwapInterval, MaxSwapInterval, DesiredSyncIntervalRelativeTo60Hz, DesiredSyncIntervalRelativeToDevice, DesiredDriverSyncInterval)
405   Если (DesiredDriverSyncInterval != DriverSyncIntervalRelativeToDevice)
407     Записывает в DriverSyncIntervalRelativeToDevice значение DesiredDriverSyncInterval
408     Вызывает UE_LOGF(LogRHI, Log, "Called eglSwapInterval %d", DesiredDriverSyncInterval)
409     Вызывает eglSwapInterval(eglDisplay, DriverSyncIntervalRelativeToDevice)
413 Если (DesiredSyncIntervalRelativeToDevice > DriverSyncIntervalRelativeToDevice)
416   Вызывает UE_CLOGF(bPrintMethod, LogRHI, Display, "Using niave method for frame pacing (possible with timestamps method)")
417   Если (LastTimeEmulatedSync > 0.0)
419     Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_StallForEmulatedSyncInterval)
420     Объявляет — float MinTimeBetweenFrames = (float(DesiredSyncIntervalRelativeToDevice) / DriverRefreshRate);
422     Цикл — for (;;)
424       Объявляет — float ThisTime = FPlatformTime::Seconds() - LastTimeEmulatedSync;
427       Если (ThisTime > 0.001f && ThisTime < MinTimeBetweenFrames)
430         Объявляет — float SleepDuration = FMath::Min(MinTimeBetweenFrames - ThisTime, 0.003f);
431         Вызывает FPlatformProcess::Sleep(SleepDuration)
433       Иначе
435         Выходит из ближайшего цикла или switch — break;
441 Если (CanUseGetFrameTimestamps())
443   Вызывает UE_CLOGF(bPrintMethod, LogRHI, Display, "Using eglGetFrameTimestampsANDROID method for frame pacing")
446   Если (FrameIDs[(int32(NextFrameIDSlot) - 1) % NUM_FRAMES_TO_MONITOR])
450     Объявляет — EGLint TimestampList = EGL_FIRST_COMPOSITION_START_TIME_ANDROID;
454     Объявляет — EGLnsecsANDROID Result = 0;
455     Объявляет — int32 DeltaFrameIndex = 1;
456     Цикл — for (int32 Index = int32(NextFrameIDSlot) - 1; Index >= int32(NextFrameIDSlot) - NUM_FRAMES_TO_MONITOR && Index >= 0; Index--)
458       Записывает в Result значение 0
459       Если (FrameIDs[Index % NUM_FRAMES_TO_MONITOR])
461         Вызывает eglGetFrameTimestampsANDROID_p(eglDisplay, eglSurface, FrameIDs[Index % NUM_FRAMES_TO_MONITOR], 1, &TimestampList, &Result)
463       Если (Result > 0)
465         Выходит из ближайшего цикла или switch — break;
467       Операция — DeltaFrameIndex++
470     Записывает в GGetTimeStampsSucceededThisFrame значение Result > 0
471     Если (GGetTimeStampsSucceededThisFrame)
473       Объявляет — EGLnsecsANDROID FudgeFactor = 0;
474       Объявляет — EGLnsecsANDROID DeltaNanos = EGLnsecsANDROID(DesiredSyncIntervalRelativeToDevice) * EGLnsecsANDROID(DeltaFrameIndex) * DriverRefreshNanos;
475       Объявляет — EGLnsecsANDROID PresentationTime = Result + DeltaNanos + FudgeFactor;
476       Вызывает eglPresentationTimeANDROID_p(eglDisplay, eglSurface, PresentationTime)
477       Записывает в GGetTimeStampsRetryCount значение 0
479     Иначе
481       Операция — GGetTimeStampsRetryCount++
482       Если (GGetTimeStampsRetryCount == FAndroidPlatformRHIFramePacer::CVarTimeStampErrorRetryCount.GetValueOnAnyThread())
484         Вызывает UE_LOGF(LogRHI, Log, "eglGetFrameTimestampsANDROID_p failed for %d consecutive frames, reverting to naive frame pacer.", GGetTimeStampsRetryCount)
488   Иначе
495 Записывает в LastTimeEmulatedSync значение FPlatformTime::Seconds()
498 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_eglSwapBuffers)
500 Записывает в FrameIDs[(NextFrameIDSlot) % NUM_FRAMES_TO_MONITOR] значение 0
501 Если (eglGetNextFrameIdANDROID_p && (CanUseGetFrameTimestamps() || FAndroidPlatformRHIFramePacer::CVarSpewGetFrameTimestamps.GetValueOnAnyThread()))
503   Вызывает eglGetNextFrameIdANDROID_p(eglDisplay, eglSurface, &FrameIDs[(NextFrameIDSlot) % NUM_FRAMES_TO_MONITOR])
505 Операция — NextFrameIDSlot++
507 Если (eglSurface == NULL || !eglSwapBuffers(eglDisplay, eglSurface))
510   Если (SwapBufferFailureCount > 10)
514   Операция — SwapBufferFailureCount++
517   Если (eglSurface == NULL)
519     Возвращает false
521   Иначе
523     Если (eglGetError() == EGL_CONTEXT_LOST)
530   Возвращает false
534 Если (DesiredSyncIntervalRelativeToDevice > 0 && eglGetFrameTimestampsANDROID_p && FAndroidPlatformRHIFramePacer::CVarSpewGetFrameTimestamps.GetValueOnAnyThread())
536   Объявляет — static EGLint TimestampList[9] = { EGL_REQUESTED_PRESENT_TIME_ANDROID, EGL_RENDERING_COMPLETE_TIME_ANDROID, EGL_COMPOSITION_LATCH_TIME_ANDROID, EGL_FIRST_COMPOSITION_START_TIME_ANDROID, EGL_LAST_COMPOSITION_START_TIME_ANDROID, EGL_FIRST_COMPOSITION_GPU_FINISHED_TIME_ANDROID, EGL_DISPLAY_PRESENT_TIME_ANDROID, EGL_DEQUEUE_READY_TIME_ANDROID, EGL_READS_DONE_TIME_ANDROID };
549   Объявляет — static const TCHAR* TimestampStrings[9] = { TEXT("EGL_REQUESTED_PRESENT_TIME_ANDROID"), TEXT("EGL_RENDERING_COMPLETE_TIME_ANDROID"), TEXT("EGL_COMPOSITION_LATCH_TIME_ANDROID"), TEXT("EGL_FIRST_COMPOSITION_START_TIME_ANDROID"), TEXT("EGL_LAST_COMPOSITION_START_TIME_ANDROID"), TEXT("EGL_FIRST_COMPOSITION_GPU_FINISHED_TIME_ANDROID"), TEXT("EGL_DISPLAY_PRESENT_TIME_ANDROID"), TEXT("EGL_DEQUEUE_READY_TIME_ANDROID"), TEXT("EGL_READS_DONE_TIME_ANDROID") };
563   Объявляет — EGLnsecsANDROID Results[NUM_FRAMES_TO_MONITOR][9] = { {0} };
564   Объявляет — EGLnsecsANDROID FirstRealValue = 0;
565   Цикл — for (int32 Index = int32(NextFrameIDSlot) - NUM_FRAMES_TO_MONITOR; Index < int32(NextFrameIDSlot); Index++)
567     Вызывает eglGetFrameTimestampsANDROID_p(eglDisplay, eglSurface, FrameIDs[Index % NUM_FRAMES_TO_MONITOR], 9, TimestampList, Results[Index % NUM_FRAMES_TO_MONITOR])
568     Цикл — for (int32 IndexInner = 0; IndexInner < 9; IndexInner++)
570       Если (!FirstRealValue || (Results[Index % NUM_FRAMES_TO_MONITOR][IndexInner] > 1 && Results[Index % NUM_FRAMES_TO_MONITOR][IndexInner] < FirstRealValue))
572         Записывает в FirstRealValue значение Results[Index % NUM_FRAMES_TO_MONITOR][IndexInner]
576   Вызывает UE_CLOGF(FAndroidPlatformRHIFramePacer::CVarSpewGetFrameTimestamps.GetValueOnAnyThread() > 1, LogRHI, Log, "************************************  frame %d   base time is %lld", NextFrameIDSlot - 1, FirstRealValue)
578   Цикл — for (int32 Index = int32(NextFrameIDSlot) - NUM_FRAMES_TO_MONITOR; Index < int32(NextFrameIDSlot); Index++)
581     Вызывает UE_CLOGF(FAndroidPlatformRHIFramePacer::CVarSpewGetFrameTimestamps.GetValueOnAnyThread() > 1, LogRHI, Log, "eglGetFrameTimestampsANDROID_p  frame %d", Index)
582     Цикл — for (int32 IndexInner = 0; IndexInner < 9; IndexInner++)
584       Объявляет — int32 MsVal = (Results[Index % NUM_FRAMES_TO_MONITOR][IndexInner] > 1) ? int32((Results[Index % NUM_FRAMES_TO_MONITOR][IndexInner] - FirstRealValue) / 1000000) : int32(Results[Index % NUM_FRAMES_TO_MONITOR][IndexInner]);
586       Вызывает UE_CLOGF(FAndroidPlatformRHIFramePacer::CVarSpewGetFrameTimestamps.GetValueOnAnyThread() > 1, LogRHI, Log, "     %8d    %ls", MsVal, TimestampStrings[IndexInner])
590   Объявляет — int32 IndexLast = int32(NextFrameIDSlot) - NUM_FRAMES_TO_MONITOR;
591   Объявляет — int32 IndexLastNext = IndexLast + 1;
593   Если (Results[IndexLast % NUM_FRAMES_TO_MONITOR][3] > 1 && Results[IndexLastNext % NUM_FRAMES_TO_MONITOR][3] > 1)
595     Объявляет — int32 MsVal = int32((Results[IndexLastNext % NUM_FRAMES_TO_MONITOR][3] - Results[IndexLast % NUM_FRAMES_TO_MONITOR][3]) / 1000000);
597     Записывает в RecordedFrameInterval[NumRecordedFrameInterval++] значение MsVal
598     Если (NumRecordedFrameInterval == 100)
600       Объявляет — FString All;
601       Объявляет — int32 NumOnTarget = 0;
602       Объявляет — int32 NumBelowTarget = 0;
603       Объявляет — int32 NumAboveTarget = 0;
604       Цикл — for (int32 Index = 0; Index < 100; Index++)
606         Если (Index)
608           Обновляет All операцией += с TCHAR(' ')
610         Обновляет All операцией += с FString::Printf(TEXT("%d"), RecordedFrameInterval[Index])
612         Если (RecordedFrameInterval[Index] > DesiredSyncIntervalRelativeTo60Hz * 16 - 8 && RecordedFrameInterval[Index] < DesiredSyncIntervalRelativeTo60Hz * 16 + 8)
614           Операция — NumOnTarget++
616         Иначе
616           Если (RecordedFrameInterval[Index] < DesiredSyncIntervalRelativeTo60Hz * 16)
618             Операция — NumBelowTarget++
620           Иначе
622             Операция — NumAboveTarget++
625       Вызывает UE_LOGF(LogRHI, Log, "%3d fast  %3d ok  %3d slow   %ls", NumBelowTarget, NumOnTarget, NumAboveTarget, *All)
626       Записывает в NumRecordedFrameInterval значение 0
632 Возвращает true
```

<a id="sym-1507136"></a>

## FAndroidMisc::GetGPUFamily

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGLPlatform.cpp, строка 10 · function

```
FString FAndroidMisc::GetGPUFamily()
```

AST · строки 10–13

```
12 Возвращает FAndroidGPUInfo::Get().GetGPUFamily()
```

<a id="sym-1507137"></a>

## FAndroidMisc::GetGLVersion

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGLPlatform.cpp, строка 15 · function

```
FString FAndroidMisc::GetGLVersion()
```

AST · строки 15–18

```
17 Возвращает FAndroidGPUInfo::Get().GLVersion
```

<a id="sym-1507138"></a>

## FAndroidMisc::SupportsFloatingPointRenderTargets

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGLPlatform.cpp, строка 20 · function

```
bool FAndroidMisc::SupportsFloatingPointRenderTargets()
```

AST · строки 20–23

```
22 Возвращает FAndroidGPUInfo::Get().bSupportsFloatingPointRenderTargets
```

<a id="sym-1507139"></a>

## FAndroidMisc::SupportsShaderFramebufferFetch

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGLPlatform.cpp, строка 25 · function

```
bool FAndroidMisc::SupportsShaderFramebufferFetch()
```

AST · строки 25–28

```
27 Возвращает FAndroidGPUInfo::Get().bSupportsFrameBufferFetch
```

<a id="sym-1507140"></a>

## FAndroidMisc::SupportsES30

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGLPlatform.cpp, строка 30 · function

```
bool FAndroidMisc::SupportsES30()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 30–33

```
32 Возвращает true
```

<a id="sym-1507141"></a>

## FAndroidMisc::GetValidTargetPlatforms

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGLPlatform.cpp, строка 35 · function

```
void FAndroidMisc::GetValidTargetPlatforms(TArray<FString> & TargetPlatformNames)
```

AST · строки 35–38

```
37 Записывает в TargetPlatformNames значение FAndroidGPUInfo::Get().TargetPlatformNames
```

<a id="sym-1507142"></a>

## FAndroidAppEntry::PlatformInit

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGLPlatform.cpp, строка 40 · function

```
void FAndroidAppEntry::PlatformInit()
```

AST · строки 40–44

```
43 Вызывает AndroidEGL::GetInstance()->Init(AndroidEGL::AV_OpenGLES, 3, 2)
```

<a id="sym-1507143"></a>

## FAndroidAppEntry::ReleaseEGL

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGLPlatform.cpp, строка 46 · function

```
void FAndroidAppEntry::ReleaseEGL()
```

AST · строки 46–53

```
48 Объявляет — AndroidEGL* EGL = AndroidEGL::GetInstance();
49 Если (EGL->IsInitialized())
51   Вызывает EGL->Terminate()
```

<a id="sym-1507144"></a>

## FAndroidGPUInfo::Get

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGLPrivate.cpp, строка 7 · function

```
FAndroidGPUInfo & FAndroidGPUInfo::Get()
```

Границы Ctags · строки 7–11

```
9 Объявляет — static FAndroidGPUInfo This;
10 Возвращает This
```

<a id="sym-1507145"></a>

## FAndroidGPUInfo::FAndroidGPUInfo

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGLPrivate.cpp, строка 13 · function

```
FAndroidGPUInfo::FAndroidGPUInfo()
```

AST с фрагментами · строки 13–64

```
16 Объявляет — check(IsInGameThread()) // make sure GL is started so we can get the supported formats
19 Объявляет — AndroidEGL* EGL = AndroidEGL::GetInstance();
21 Если (!EGL->IsInitialized())
23   Вызывает FAndroidAppEntry::PlatformInit()
26 Вызывает FPlatformMisc::LowLevelOutputDebugString(TEXT("FAndroidGPUInfo"))
28 Вызывает EGL->SetCurrentRenderingContext(nullptr)
33 Объявляет — const ANSICHAR* GlGetStringOutput = (const ANSICHAR*)glGetString(GL_EXTENSIONS);
34 Объявляет — FString ExtensionsString = GlGetStringOutput;
36 Записывает в GLVersion значение (const ANSICHAR*)glGetString(GL_VERSION)
39 Если (ExtensionsString.Contains(TEXT("GL_KHR_texture_compression_astc_ldr")))
41   Вызывает TargetPlatformNames.Add(TEXT("Android_ASTC"))
43 Если (ExtensionsString.Contains(TEXT("GL_NV_texture_compression_s3tc")) || ExtensionsString.Contains(TEXT("GL_EXT_texture_compression_s3tc")))
45   Вызывает TargetPlatformNames.Add(TEXT("Android_DXT"))
48 Вызывает TargetPlatformNames.Add(TEXT("Android_ETC2"))
51 Вызывает TargetPlatformNames.Add(TEXT("Android"))
53 Записывает в bSupportsFloatingPointRenderTargets значение ExtensionsString.Contains(TEXT("GL_EXT_color_buffer_half_float")) // According to https://www.khronos.org/registry/gles/extensions/EXT/EXT_color_buffer_float.txt || (ExtensionsString.Contains(TEXT("GL_EXT_color_buffer_float")))
58 Записывает в bSupportsFrameBufferFetch значение ExtensionsString.Contains(TEXT("GL_EXT_shader_framebuffer_fetch")) || ExtensionsString.Contains(TEXT("GL_NV_shader_framebuffer_fetch")) || ExtensionsString.Contains(TEXT("GL_ARM_shader_framebuffer_fetch "))
61 Записывает в GAndroidGPUInfoReady значение true
63 Записывает в VendorName значение FString(ANSI_TO_TCHAR((const ANSICHAR*)glGetString(GL_VENDOR)))
```

<a id="sym-1507146"></a>

## FAndroidGPUInfo::ReadGPUFamily

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGLPrivate.cpp, строка 66 · function

```
void FAndroidGPUInfo::ReadGPUFamily()
```

AST · строки 66–105

```
68 Записывает в GPUFamily значение (const ANSICHAR*)glGetString(GL_RENDERER)
69 Вызывает check(!GPUFamily.IsEmpty())
72 Если (GPUFamily.StartsWith(TEXT("ANGLE")) && FAndroidMisc::HasVulkanDriverSupport())
74   Вызывает UE_LOGF(LogAndroid, Log, "FAndroidGPUInfo ANGLE detected with GL_RENDERER string %ls", *GPUFamily)
75   Записывает в GPUFamily значение FAndroidMisc::GetVulkanDeviceNameString()
76   Вызывает UE_LOGF(LogAndroid, Log, "FAndroidGPUInfo Using Vulkan deviceName string %ls", *GPUFamily)
80 Объявляет — std::unique_ptr<libgpuinfo::instance> ArmGPUInfoInstance = libgpuinfo::instance::create();
82 Если (ArmGPUInfoInstance)
84   Объявляет — const libgpuinfo::gpuinfo& ArmGPUInfo = ArmGPUInfoInstance->get_info();
88   Объявляет — const FRegexPattern RegexPattern(TEXT("^Mali(?:.+[MC|MP]([0-9]+))?"));
89   Объявляет — FRegexMatcher RegexMatcher(RegexPattern, *GPUFamily);
90   Если (RegexMatcher.FindNext() && ArmGPUInfo.num_shader_cores > 0)
92     Объявляет — FString Capture = RegexMatcher.GetCaptureGroup(1);
93     Если (Capture.IsEmpty())
95       Объявляет — FString ARMLibName = FString::Format(TEXT("{0} MP{1}"), { *GPUFamily, ArmGPUInfo.num_shader_cores });
96       Вызывает UE_LOGF(LogAndroid, Log, "FAndroidGPUInfo renaming GPUFamily: %ls -> %ls", *GPUFamily, *ARMLibName)
97       Записывает в GPUFamily значение ARMLibName
99     Иначе
99       Если ((uint32)FCString::Atoi64(*Capture) != ArmGPUInfo.num_shader_cores)
101         Вызывает UE_LOGF(LogAndroid, Warning, "FAndroidGPUInfo GPUFamily core count mismatch: %ls, expected MP%d", *GPUFamily, ArmGPUInfo.num_shader_cores)
```

<a id="sym-1507147"></a>

## AndroidThunkCpp_IsXRImmersiveHMDApplication

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGLPrivate.h, строка 17 · prototype

```
bool AndroidThunkCpp_IsXRImmersiveHMDApplication()
```

Комментарий исходника

```
call out to JNI to see if the application was packaged for XRImmersiveHMD
```

<a id="sym-1507148"></a>

## ShouldUseGPUFencesToLimitLatency

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGLPrivate.h, строка 18 · prototype

```
bool ShouldUseGPUFencesToLimitLatency()
```

Реализация для этой записи пока не установлена.

<a id="sym-1507149"></a>

## FAndroidGPUInfo::Get

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGLPrivate.h, строка 23 · prototype

```
FAndroidGPUInfo & FAndroidGPUInfo::Get()
```

[Разбор связанной реализации](symbols-1508.md#sym-1507144)

<a id="sym-1507150"></a>

## FAndroidGPUInfo::RemoveTargetPlatform

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGLPrivate.h, строка 31 · function

```
void FAndroidGPUInfo::RemoveTargetPlatform(FString PlatformName)
```

Передаёт управление TargetPlatformNames.Remove с аргументами PlatformName. Сам вызов записан как отдельная инструкция.

AST · строки 31–34

```
33 Вызывает TargetPlatformNames.Remove(PlatformName)
```

<a id="sym-1507151"></a>

## FAndroidGPUInfo::GetGPUFamily

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGLPrivate.h, строка 37 · function

```
FString & FAndroidGPUInfo::GetGPUFamily()
```

Границы Ctags · строки 37–42

```
39 Если (GPUFamily.IsEmpty())
40   Вызывает ReadGPUFamily()
41 Возвращает GPUFamily
```

<a id="sym-1507152"></a>

## FAndroidGPUInfo::FAndroidGPUInfo

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGLPrivate.h, строка 47 · prototype

```
FAndroidGPUInfo::FAndroidGPUInfo()
```

[Разбор связанной реализации](symbols-1508.md#sym-1507145)

<a id="sym-1507153"></a>

## FAndroidGPUInfo::ReadGPUFamily

Source/Runtime/OpenGLDrv/Private/Android/AndroidOpenGLPrivate.h, строка 48 · prototype

```
void FAndroidGPUInfo::ReadGPUFamily()
```

[Разбор связанной реализации](symbols-1508.md#sym-1507146)

<a id="sym-1507154"></a>

## FLinuxOpenGL::InitDebugContext

Source/Runtime/OpenGLDrv/Private/Linux/LinuxOpenGL.h, строка 12 · function

```
void FLinuxOpenGL::InitDebugContext()
```

AST · строки 12–15

```
14 Записывает в bDebugContext значение glIsEnabled(GL_DEBUG_OUTPUT) != GL_FALSE
```

<a id="sym-1507155"></a>

## FLinuxOpenGL::LabelObject

Source/Runtime/OpenGLDrv/Private/Linux/LinuxOpenGL.h, строка 17 · function

```
void FLinuxOpenGL::LabelObject(GLenum Type,GLuint Object,const ANSICHAR * Name)
```

AST · строки 17–23

```
19 Если (glObjectLabel && bDebugContext)
21   Вызывает glObjectLabel(Type, Object, FCStringAnsi::Strlen(Name), Name)
```

<a id="sym-1507156"></a>

## FLinuxOpenGL::PushGroupMarker

Source/Runtime/OpenGLDrv/Private/Linux/LinuxOpenGL.h, строка 25 · function

```
void FLinuxOpenGL::PushGroupMarker(const ANSICHAR * Name)
```

AST · строки 25–31

```
27 Если (glPushDebugGroup && bDebugContext)
29   Вызывает glPushDebugGroup(GL_DEBUG_SOURCE_APPLICATION, 1, FCStringAnsi::Strlen(Name), Name)
```

<a id="sym-1507157"></a>

## FLinuxOpenGL::PopGroupMarker

Source/Runtime/OpenGLDrv/Private/Linux/LinuxOpenGL.h, строка 33 · function

```
void FLinuxOpenGL::PopGroupMarker()
```

AST · строки 33–39

```
35 Если (glPopDebugGroup && bDebugContext)
37   Вызывает glPopDebugGroup()
```

<a id="sym-1507158"></a>

## FLinuxOpenGL::TexStorage2D

Source/Runtime/OpenGLDrv/Private/Linux/LinuxOpenGL.h, строка 41 · function

```
bool FLinuxOpenGL::TexStorage2D(GLenum Target,GLint Levels,GLint InternalFormat,GLsizei Width,GLsizei Height,GLenum Format,GLenum Type,ETextureCreateFlags Flags)
```

AST · строки 41–50

```
43 Если (glTexStorage2D != NULL)
45   Вызывает glTexStorage2D(Target, Levels, InternalFormat, Width, Height)
46   Возвращает true
49 Возвращает false
```

<a id="sym-1507159"></a>

## FLinuxOpenGL::TexStorage3D

Source/Runtime/OpenGLDrv/Private/Linux/LinuxOpenGL.h, строка 52 · function

```
void FLinuxOpenGL::TexStorage3D(GLenum Target,GLint Levels,GLint InternalFormat,GLsizei Width,GLsizei Height,GLsizei Depth,GLenum Format,GLenum Type)
```

AST · строки 52–78

```
54 Если (glTexStorage3D)
56   Вызывает glTexStorage3D(Target, Levels, InternalFormat, Width, Height, Depth)
58 Иначе
60   Объявляет — const bool bArrayTexture = Target == GL_TEXTURE_2D_ARRAY || Target == GL_TEXTURE_CUBE_MAP_ARRAY;
62   Цикл — for (uint32 MipIndex = 0; MipIndex < uint32(Levels); MipIndex++)
64     Вызывает glTexImage3D( Target, MipIndex, InternalFormat, FMath::Max<uint32>(1, (Width >> MipIndex)), FMath::Max<uint32>(1, (Height >> MipIndex)), (bArrayTexture) ? Depth : FMath::Max<uint32>(1, (Depth >> MipIndex)), 0, Format, Type, NULL )
```

<a id="sym-1507160"></a>

## FLinuxOpenGL::CopyImageSubData

Source/Runtime/OpenGLDrv/Private/Linux/LinuxOpenGL.h, строка 80 · function

```
void FLinuxOpenGL::CopyImageSubData(GLuint SrcName,GLenum SrcTarget,GLint SrcLevel,GLint SrcX,GLint SrcY,GLint SrcZ,GLuint DstName,GLenum DstTarget,GLint DstLevel,GLint DstX,GLint DstY,GLint DstZ,GLsizei Width,GLsizei Height,GLsizei Depth)
```

Передаёт управление glCopyImageSubData с аргументами SrcName, SrcTarget, SrcLevel, SrcX, SrcY, SrcZ, DstName, DstTarget, DstLevel, DstX, DstY, DstZ, Width, Height, Depth. Сам вызов записан как отдельная инструкция.

AST · строки 80–83

```
82 Вызывает glCopyImageSubData(SrcName, SrcTarget, SrcLevel, SrcX, SrcY, SrcZ, DstName, DstTarget, DstLevel, DstX, DstY, DstZ, Width, Height, Depth)
```

<a id="sym-1507161"></a>

## FLinuxOpenGL::ProcessExtensions

Source/Runtime/OpenGLDrv/Private/Linux/LinuxOpenGL.h, строка 85 · function

```
void FLinuxOpenGL::ProcessExtensions(const FString & ExtensionsString)
```

AST · строки 85–99

```
87 Вызывает FOpenGL4::ProcessExtensions(ExtensionsString)
89 Объявляет — FString VendorName(ANSI_TO_TCHAR((const ANSICHAR*)glGetString(GL_VENDOR)));
91 Если (VendorName.Contains(TEXT("ATI ")))
95   Записывает в glTexStorage1D значение nullptr
96   Записывает в glTexStorage2D значение nullptr
97   Записывает в glTexStorage3D значение nullptr
```

<a id="sym-1507162"></a>

## GLFuncPointers::ENUM_GL_ENTRYPOINTS_ALL

Source/Runtime/OpenGLDrv/Private/Linux/LinuxOpenGLFunctions.cpp, строка 11 · prototype

```
GLFuncPointers::ENUM_GL_ENTRYPOINTS_ALL(DEFINE_GL_ENTRYPOINTS)
```

[Одноимённые определения макроса](macros.md#macro-510)

<a id="sym-1507163"></a>

## GLFuncPointers::ENUM_GL_ENTRYPOINTS_ALL

Source/Runtime/OpenGLDrv/Private/Linux/LinuxOpenGLFunctions.h, строка 360 · prototype

```
GLFuncPointers::ENUM_GL_ENTRYPOINTS_ALL(DECLARE_GL_ENTRYPOINTS)
```

[Одноимённые определения макроса](macros.md#macro-510)

<a id="sym-1507164"></a>

## Linux_ContextMakeCurrent

Source/Runtime/OpenGLDrv/Private/Linux/LinuxOpenGLPlatform.cpp, строка 20 · function

```
void Linux_ContextMakeCurrent(SDL_HWindow hWnd,SDL_HGLContext hGLDC)
```

AST · строки 20–30

```
22 Объявляет — GLint Result = SDL_GL_MakeCurrent(hWnd, hGLDC);
23 Если (Result != 0)
27   Объявляет — FString SdlError(UTF8_TO_TCHAR(SDL_GetError()));
28   Вызывает UE_LOGF(LogLinux, Warning, "SDL_GL_MakeCurrent() failed, SDL error: '%ls'", *SdlError)
```

<a id="sym-1507165"></a>

## Linux_GetCurrentContext

Source/Runtime/OpenGLDrv/Private/Linux/LinuxOpenGLPlatform.cpp, строка 32 · function

```
SDL_HGLContext Linux_GetCurrentContext()
```

Возвращает результат SDL_GL_GetCurrentContext без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает SDL_GL_GetCurrentContext()
```

<a id="sym-1507166"></a>

## FScopeContext::FScopeContext

Source/Runtime/OpenGLDrv/Private/Linux/LinuxOpenGLPlatform.cpp, строка 56 · function

```
FScopeContext::FScopeContext(FPlatformOpenGLContext * Context)
```

AST · строки 56–74

```
58 Вызывает check(Context)
59 Записывает в hPreWnd значение SDL_GL_GetCurrentWindow()
60 Записывает в hPreGLContext значение SDL_GL_GetCurrentContext()
62 Записывает в bSameDCAndContext значение (hPreGLContext == Context->hGLContext)
64 Если (!bSameDCAndContext)
66   Если (hPreGLContext)
68     Вызывает glFlush()
72   Вызывает Linux_ContextMakeCurrent(Context->hWnd, Context->hGLContext)
```

<a id="sym-1507167"></a>

## FScopeContext::~FScopeContext

Source/Runtime/OpenGLDrv/Private/Linux/LinuxOpenGLPlatform.cpp, строка 76 · function

```
FScopeContext::~FScopeContext(void)
```

AST · строки 76–91

```
78 Если (!bSameDCAndContext)
80   Вызывает glFlush()
81   Если (hPreGLContext)
83     Вызывает Linux_ContextMakeCurrent(hPreWnd, hPreGLContext)
85   Иначе
87     Вызывает Linux_ContextMakeCurrent(NULL, NULL)
```

<a id="sym-1507168"></a>

## Linux_PlatformCreateDummyGLWindow

Source/Runtime/OpenGLDrv/Private/Linux/LinuxOpenGLPlatform.cpp, строка 102 · function

```
void Linux_PlatformCreateDummyGLWindow(FPlatformOpenGLContext * OutContext)
```

AST · строки 102–129

```
104 Объявляет — static bool bInitializedWindowClass = false;
107 Объявляет — SDL_HWindow DummyWindow = SDL_CreateWindow(NULL, 1, 1, SDL_WINDOW_OPENGL | SDL_WINDOW_BORDERLESS | SDL_WINDOW_HIDDEN | SDL_WINDOW_UTILITY );
110 Если (DummyWindow == nullptr)
112   Объявляет — FString SdlError(UTF8_TO_TCHAR(SDL_GetError()));
114   Объявляет — FText ErrorMessage = FText::Format(NSLOCTEXT("Renderer", "LinuxCannotCreatePlatformWindow", "Cannot create OpenGL-enabled SDL window. SDL error: '{0}'."), FText::FromString(SdlError));
115   Вызывает FPlatformMisc::MessageBoxExt(EAppMsgType::Ok, *ErrorMessage.ToString(), *(NSLOCTEXT("Renderer", "LinuxCannotCreatePlatformWindowTitle", "Cannot create SDL window.").ToString()))
118   Вызывает FPlatformMisc::RequestExit(true, TEXT("Linux_PlatformCreateDummyGLWindow"))
120   Завершает вызов без значения
122 Иначе
124   Вызывает SDL_SetWindowTitle(DummyWindow, "UnrealEditor Dummy GL window")
127 Записывает в OutContext->hWnd значение DummyWindow
128 Записывает в OutContext->bReleaseWindowOnDestroy значение true
```

<a id="sym-1507169"></a>

## Linux_PlatformOpenGLDebugCtx

Source/Runtime/OpenGLDrv/Private/Linux/LinuxOpenGLPlatform.cpp, строка 134 · function

```
bool Linux_PlatformOpenGLDebugCtx()
```

Возвращает результат IsOGLDebugOutputEnabled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–137

```
136 Возвращает IsOGLDebugOutputEnabled()
```

<a id="sym-1507170"></a>

## Linux_PlatformCreateOpenGLContextCore

Source/Runtime/OpenGLDrv/Private/Linux/LinuxOpenGLPlatform.cpp, строка 142 · function

```
void Linux_PlatformCreateOpenGLContextCore(FPlatformOpenGLContext * OutContext)
```

AST · строки 142–172

```
144 Вызывает check(OutContext)
146 Объявляет — SDL_HWindow prevWindow = SDL_GL_GetCurrentWindow();
147 Объявляет — SDL_HGLContext prevContext = SDL_GL_GetCurrentContext();
149 Записывает в OutContext->SyncInterval значение -1
150 Записывает в OutContext->ViewportFramebuffer значение 0
152 Записывает в OutContext->hGLContext значение SDL_GL_CreateContext(OutContext->hWnd)
153 Если (OutContext->hGLContext == nullptr)
155   Объявляет — FString SdlError(UTF8_TO_TCHAR(SDL_GetError()));
158   Объявляет — int OpenGLMajorVersion = -1;
159   Объявляет — int OpenGLMinorVersion = -1;
160   Вызывает SDL_GL_GetAttribute(SDL_GL_CONTEXT_MAJOR_VERSION, &OpenGLMajorVersion)
161   Вызывает SDL_GL_GetAttribute(SDL_GL_CONTEXT_MINOR_VERSION, &OpenGLMinorVersion)
163   Вызывает UE_LOGF(LogInit, Error, "Linux_PlatformCreateOpenGLContextCore - Could not create OpenGL %d.%d context, SDL error: '%ls'", OpenGLMajorVersion, OpenGLMinorVersion, *SdlError )
168   Завершает вызов без значения
171 Вызывает SDL_GL_MakeCurrent(prevWindow, prevContext)
```

<a id="sym-1507171"></a>

## PlatformReleaseOpenGLContext

Source/Runtime/OpenGLDrv/Private/Linux/LinuxOpenGLPlatform.cpp, строка 174 · prototype

```
void PlatformReleaseOpenGLContext(FPlatformOpenGLDevice * Device,FPlatformOpenGLContext * Context)
```

[Разбор связанной реализации](symbols-1508.md#sym-1507180)

<a id="sym-1507172"></a>

## FPlatformOpenGLDevice::FPlatformOpenGLDevice

Source/Runtime/OpenGLDrv/Private/Linux/LinuxOpenGLPlatform.cpp, строка 186 · function

```
FPlatformOpenGLDevice::FPlatformOpenGLDevice()
```

AST · строки 186–218

```
188 Вызывает check(!Singleton)
189 Записывает в Singleton значение this
191 Объявляет — extern void InitDebugContext();
193 Записывает в ContextUsageGuard значение new FCriticalSection
195 Вызывает verifyf(SDL_GL_SetAttribute(SDL_GL_SHARE_WITH_CURRENT_CONTEXT, 0) == 0, TEXT("SDL_GL_SetAttribute(SDL_GL_SHARE_WITH_CURRENT_CONTEXT, 0) failed: %s\n."), UTF8_TO_TCHAR(SDL_GetError()))
197 Вызывает Linux_PlatformCreateDummyGLWindow(&RenderingContext)
198 Вызывает Linux_PlatformCreateOpenGLContextCore(&RenderingContext)
200 Если (RenderingContext.hGLContext == nullptr)
202   Вызывает FPlatformMisc::MessageBoxExt(EAppMsgType::Ok, *(NSLOCTEXT("Renderer", "LinuxInsufficientDriversText", "Cannot create OpenGL context. Check that the drivers and hardware support at least OpenGL 4.3 (or re-run with -opengl3)").ToString()), *(NSLOCTEXT("Renderer", "LinuxInsufficientDriversTitle", "Insufficient drivers or hardware").ToString()))
205   Вызывает FPlatformMisc::RequestExit(true, TEXT("FPlatformOpenGLDevice()"))
207   Завершает вызов без значения
210 Вызывает Linux_ContextMakeCurrent(RenderingContext.hWnd, RenderingContext.hGLContext)
212 Вызывает InitDebugContext()
213 Вызывает glGenVertexArrays(1, &RenderingContext.VertexArrayObject)
214 Вызывает glBindVertexArray(RenderingContext.VertexArrayObject)
215 Вызывает InitDefaultGLContextState()
217 Вызывает verifyf(SDL_GL_SetAttribute(SDL_GL_SHARE_WITH_CURRENT_CONTEXT, 1) == 0, TEXT("SDL_GL_SetAttribute(SDL_GL_SHARE_WITH_CURRENT_CONTEXT, 1) failed: %s\n."), UTF8_TO_TCHAR(SDL_GetError()))
```

<a id="sym-1507173"></a>

## FPlatformOpenGLDevice::~FPlatformOpenGLDevice

Source/Runtime/OpenGLDrv/Private/Linux/LinuxOpenGLPlatform.cpp, строка 220 · function

```
FPlatformOpenGLDevice::~FPlatformOpenGLDevice()
```

AST · строки 220–230

```
222 Вызывает Linux_ContextMakeCurrent(NULL, NULL)
224 Вызывает PlatformReleaseOpenGLContext(this, &RenderingContext)
226 Операция — delete ContextUsageGuard
228 Вызывает check(Singleton == this)
229 Записывает в Singleton значение nullptr
```

<a id="sym-1507174"></a>

## PlatformCreateOpenGLDevice

Source/Runtime/OpenGLDrv/Private/Linux/LinuxOpenGLPlatform.cpp, строка 235 · function

```
FPlatformOpenGLDevice * PlatformCreateOpenGLDevice()
```

AST · строки 235–238

```
237 Возвращает new FPlatformOpenGLDevice
```

<a id="sym-1507175"></a>

## PlatformCanEnableGPUCapture

Source/Runtime/OpenGLDrv/Private/Linux/LinuxOpenGLPlatform.cpp, строка 240 · function

```
bool PlatformCanEnableGPUCapture()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 240–243

```
242 Возвращает false
```

<a id="sym-1507176"></a>

## PlatformDestroyOpenGLDevice

Source/Runtime/OpenGLDrv/Private/Linux/LinuxOpenGLPlatform.cpp, строка 245 · function

```
void PlatformDestroyOpenGLDevice(FPlatformOpenGLDevice * Device)
```

AST · строки 245–248

```
247 Операция — delete Device
```

<a id="sym-1507177"></a>

## PlatformCreateOpenGLContext

Source/Runtime/OpenGLDrv/Private/Linux/LinuxOpenGLPlatform.cpp, строка 253 · function

```
FPlatformOpenGLContext * PlatformCreateOpenGLContext(FPlatformOpenGLDevice * Device,void * InWindowHandle)
```

AST · строки 253–276

```
255 Вызывает check(InWindowHandle)
256 Объявляет — FPlatformOpenGLContext* Context = new FPlatformOpenGLContext;
258 Записывает в Context->hWnd значение (SDL_HWindow)InWindowHandle
259 Записывает в Context->bReleaseWindowOnDestroy значение false
261 Вызывает check(Device->RenderingContext.hGLContext)
264 Объявляет — FScopeContext Scope(&Device->RenderingContext);
265 Вызывает verifyf(SDL_GL_SetAttribute(SDL_GL_SHARE_WITH_CURRENT_CONTEXT, 1) == 0, TEXT("SDL_GL_SetAttribute(SDL_GL_SHARE_WITH_CURRENT_CONTEXT, 1) failed: %s\n."), UTF8_TO_TCHAR(SDL_GetError()))
266 Вызывает Linux_PlatformCreateOpenGLContextCore(Context)
269 Вызывает check(Context->hGLContext)
271 Объявляет — FScopeContext Scope(Context);
272 Вызывает InitDefaultGLContextState()
275 Возвращает Context
```

<a id="sym-1507178"></a>

## PlatformCreateOpenGLSurfaceContext

Source/Runtime/OpenGLDrv/Private/Linux/LinuxOpenGLPlatform.cpp, строка 278 · function

```
struct:FPlatformOpenGLSurfaceContext * PlatformCreateOpenGLSurfaceContext(FPlatformOpenGLContext * SourceContext,void * InWindowHandle)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 278–281

```
280 Возвращает nullptr
```

<a id="sym-1507179"></a>

## PlatformDestroyOpenGLSurfaceContext

Source/Runtime/OpenGLDrv/Private/Linux/LinuxOpenGLPlatform.cpp, строка 283 · function

```
void PlatformDestroyOpenGLSurfaceContext(FPlatformOpenGLDevice * Device,FPlatformOpenGLContext * Context,FPlatformOpenGLSurfaceContext * SurfaceContext)
```

AST · строки 283–285

```
284 Пустое тело функции.
```

<a id="sym-1507180"></a>

## PlatformReleaseOpenGLContext

Source/Runtime/OpenGLDrv/Private/Linux/LinuxOpenGLPlatform.cpp, строка 290 · function

```
void PlatformReleaseOpenGLContext(FPlatformOpenGLDevice * Device,FPlatformOpenGLContext * Context)
```

AST · строки 290–321

```
292 Вызывает check(Context && Context->hGLContext)
295 Объявляет — FScopeLock ScopeLock(Device->ContextUsageGuard);
297 Объявляет — FScopeContext ScopeContext(Context);
299 Вызывает glBindVertexArray(0)
300 Вызывает glDeleteVertexArrays(1, &Context->VertexArrayObject)
302 Если (Context->ViewportFramebuffer)
304   Вызывает glDeleteFramebuffers(1, &Context->ViewportFramebuffer)
305   Записывает в Context->ViewportFramebuffer значение 0
309 Вызывает SDL_GL_DestroyContext(Context->hGLContext)
310 Записывает в Context->hGLContext значение NULL
313 Вызывает check(Context->hWnd)
315 Если (Context->bReleaseWindowOnDestroy)
317   Вызывает SDL_DestroyWindow(Context->hWnd)
320 Записывает в Context->hWnd значение NULL
```

<a id="sym-1507181"></a>

## PlatformDestroyOpenGLContext

Source/Runtime/OpenGLDrv/Private/Linux/LinuxOpenGLPlatform.cpp, строка 326 · function

```
void PlatformDestroyOpenGLContext(FPlatformOpenGLDevice * Device,FPlatformOpenGLContext * Context)
```

AST · строки 326–330

```
328 Вызывает PlatformReleaseOpenGLContext(Device, Context)
329 Операция — delete Context
```

<a id="sym-1507182"></a>

## PlatformGetWindow

Source/Runtime/OpenGLDrv/Private/Linux/LinuxOpenGLPlatform.cpp, строка 332 · function

```
void * PlatformGetWindow(FPlatformOpenGLContext * Context,void ** AddParam)
```

AST · строки 332–342

```
334 Вызывает check(Context && Context->hWnd)
336 Если (AddParam)
338   Записывает в *AddParam значение &Context->hGLContext
341 Возвращает (void*)&Context->hWnd
```

<a id="sym-1507183"></a>

## PlatformDescribeSyncInterval

Source/Runtime/OpenGLDrv/Private/Linux/LinuxOpenGLPlatform.cpp, строка 344 · function

```
const TCHAR * PlatformDescribeSyncInterval(int32 SyncInterval)
```

AST · строки 344–357

```
346 Выбор ветви — switch (SyncInterval)
348   Ветка -1
349     Возвращает TEXT("Late swap")
350   Ветка 0
351     Возвращает TEXT("Immediate")
352   Ветка 1
353     Возвращает TEXT("Synchronized with retrace")
354   Ветка default
354     Выходит из ближайшего цикла или switch — break;
356 Возвращает TEXT("Unknown")
```

<a id="sym-1507184"></a>

## PlatformBlitToViewport

Source/Runtime/OpenGLDrv/Private/Linux/LinuxOpenGLPlatform.cpp, строка 363 · function

```
bool PlatformBlitToViewport(IRHICommandContext & RHICmdContext,FPlatformOpenGLDevice * Device,FOpenGLViewport & Viewport,uint32 BackbufferSizeX,uint32 BackbufferSizeY,bool bPresent,bool bLockToVsync)
```

AST · строки 363–517

```
371 Объявляет — FPlatformOpenGLContext* const Context = Viewport.GetGLContext();
373 Вызывает check(Context && Context->hWnd)
375 Объявляет — FScopeLock ScopeLock(Device->ContextUsageGuard);
377 Объявляет — int32 SyncInterval = (int32)RHIGetSyncInterval();
380 Объявляет — FScopeContext ScopeContext(Context);
382 Если (Viewport.GetCustomPresent())
384   Вызывает glDisable(GL_FRAMEBUFFER_SRGB)
385   Объявляет — bool bShouldPresent = Viewport.GetCustomPresent()->Present(&Viewport, RHICmdContext, SyncInterval);
386   Вызывает glEnable(GL_FRAMEBUFFER_SRGB)
387   Если (!bShouldPresent)
389     Возвращает false
393 Вызывает glBindFramebuffer(GL_DRAW_FRAMEBUFFER, 0)
394 Вызывает glDrawBuffer(GL_BACK)
395 Вызывает glBindFramebuffer(GL_READ_FRAMEBUFFER, Context->ViewportFramebuffer)
396 Вызывает glReadBuffer(GL_COLOR_ATTACHMENT0)
397 Вызывает glDisable(GL_FRAMEBUFFER_SRGB)
399 Объявляет — int WinW = 0;
400 Объявляет — int WinH = 0;
401 Вызывает SDL_GetWindowSizeInPixels(Context->hWnd, &WinW, &WinH)
402 Объявляет — GLenum BlitFilter;
403 Объявляет — GLint DestX0, DestY0, DestX1, DestY1;
405 Если (WinH == 0 || WinW == 0)
408   Возвращает false
411 Если ((WinW == BackbufferSizeX) && (WinH == BackbufferSizeY))
416   Записывает в BlitFilter значение GL_NEAREST
417   Записывает в DestX0 значение 0
418   Записывает в DestY0 значение BackbufferSizeY
419   Записывает в DestX1 значение BackbufferSizeX
420   Записывает в DestY1 значение 0
422 Иначе
426   Записывает в BlitFilter значение GL_LINEAR
428   Объявляет — const uint32 w = BackbufferSizeX;
429   Объявляет — const uint32 h = BackbufferSizeY;
430   Объявляет — const float WantedAspect = (w > h) ? (((float)w) / ((float)h)) : (((float)h) / ((float)w));
431   Объявляет — const float PhysicalAspect = (((float)WinW) / ((float)WinH));
433   Объявляет — bool bMustClear;
434   Если (PhysicalAspect == WantedAspect)
436     Записывает в bMustClear значение false
437     Записывает в DestX0 значение 0
438     Записывает в DestY0 значение WinH
439     Записывает в DestX1 значение WinW
440     Записывает в DestY1 значение 0
442   Иначе
442     Если (PhysicalAspect > WantedAspect)
444       Записывает в bMustClear значение true
445       Объявляет — const float ScaledW = WinH * WantedAspect;
446       Объявляет — const float ScaledX = (((float)WinW) - ScaledW) / 2.0f;
447       Записывает в DestX0 значение ScaledX
448       Записывает в DestY0 значение WinH
449       Записывает в DestX1 значение ScaledX + ScaledW
450       Записывает в DestY1 значение 0
452     Иначе
454       Записывает в bMustClear значение true
455       Объявляет — const float ScaledH = WinW / WantedAspect;
456       Объявляет — const float ScaledY = (((float)WinH) - ScaledH) / 2.0f;
457       Записывает в DestX0 значение 0
458       Записывает в DestY0 значение ScaledY + ScaledH
459       Записывает в DestX1 значение WinW
460       Записывает в DestY1 значение ScaledY
465   Если (bMustClear)
467     Вызывает glClearColor(0.0f, 0.0f, 0.0f, 1.0f)
468     Вызывает glClear(GL_COLOR_BUFFER_BIT)
473 Вызывает glBlitFramebuffer(0, 0, BackbufferSizeX, BackbufferSizeY, DestX0, DestY0, DestX1, DestY1, GL_COLOR_BUFFER_BIT, BlitFilter)
478 Если (bPresent)
480   Объявляет — int32 RealSyncInterval = bLockToVsync ? SyncInterval : 0;
482   Если (Context->SyncInterval != RealSyncInterval)
488     Вызывает UE_LOGF(LogLinux, Log, "Setting swap interval to '%ls'", PlatformDescribeSyncInterval(RealSyncInterval))
489     Объявляет — int SetSwapResult = SDL_GL_SetSwapInterval(RealSyncInterval);
491     Если (SetSwapResult == -1)
493       Если (RealSyncInterval == -1)
496         Объявляет — int FallbackInterval = 1;
497         Вызывает UE_LOGF(LogLinux, Log, "Unable to set desired swap interval, falling back to '%ls'", PlatformDescribeSyncInterval(FallbackInterval))
498         Записывает в SetSwapResult значение SDL_GL_SetSwapInterval(FallbackInterval)
502     Если (SetSwapResult == -1)
504       Вызывает UE_LOGF(LogLinux, Warning, "Unable to set desired swap interval '%ls'", PlatformDescribeSyncInterval(RealSyncInterval))
508     Записывает в Context->SyncInterval значение RealSyncInterval
511   Вызывает SDL_GL_SwapWindow(Context->hWnd)
513   Вызывает glEnable(GL_FRAMEBUFFER_SRGB)
516 Возвращает true
```

<a id="sym-1507185"></a>

## PlatformRenderingContextSetup

Source/Runtime/OpenGLDrv/Private/Linux/LinuxOpenGLPlatform.cpp, строка 519 · function

```
void PlatformRenderingContextSetup(FPlatformOpenGLDevice * Device)
```

AST · строки 519–529

```
521 Вызывает check(Device && Device->RenderingContext.hWnd && Device->RenderingContext.hGLContext)
523 Если (Linux_GetCurrentContext())
525   Вызывает glFlush()
528 Вызывает Linux_ContextMakeCurrent(Device->RenderingContext.hWnd, Device->RenderingContext.hGLContext)
```

<a id="sym-1507186"></a>

## PlatformNULLContextSetup

Source/Runtime/OpenGLDrv/Private/Linux/LinuxOpenGLPlatform.cpp, строка 531 · function

```
void PlatformNULLContextSetup()
```

AST · строки 531–539

```
533 Если (Linux_GetCurrentContext())
535   Вызывает glFlush()
538 Вызывает Linux_ContextMakeCurrent(NULL, NULL)
```

<a id="sym-1507187"></a>

## PlatformResizeGLContext

Source/Runtime/OpenGLDrv/Private/Linux/LinuxOpenGLPlatform.cpp, строка 544 · function

```
void PlatformResizeGLContext(FPlatformOpenGLDevice * Device,FPlatformOpenGLContext * Context,struct FPlatformOpenGLSurfaceContext * SurfaceContext,uint32 SizeX,uint32 SizeY,bool bFullscreen,bool bWasFullscreen,GLenum BackBufferTarget,GLuint BackBufferResource)
```

AST · строки 544–583

```
553 Объявляет — FScopeLock ScopeLock(Device->ContextUsageGuard);
555 Объявляет — FScopeContext ScopeContext(Context);
557 Если (Context->ViewportFramebuffer == 0)
559   Вызывает glGenFramebuffers(1, &Context->ViewportFramebuffer)
561 Вызывает glBindFramebuffer(GL_FRAMEBUFFER, Context->ViewportFramebuffer)
562 Вызывает glFramebufferTexture2D(GL_FRAMEBUFFER, GL_COLOR_ATTACHMENT0, BackBufferTarget, BackBufferResource, 0)
563 Вызывает FOpenGL::CheckFrameBuffer()
565 Вызывает glViewport(0, 0, SizeX, SizeY)
567 Объявляет — static GLfloat ZeroColor[4] = { 0.0f, 0.0f, 0.0f, 0.0f };
568 Вызывает glClearBufferfv(GL_COLOR, 0, ZeroColor)
572 Если (bFullscreen)
577   Объявляет — FGlobalComponentReregisterContext RecreateComponents;
579 Иначе
579   Если (bWasFullscreen)
581     Объявляет — FGlobalComponentReregisterContext RecreateComponents;
```

<a id="sym-1507188"></a>

## PlatformGetSupportedResolution

Source/Runtime/OpenGLDrv/Private/Linux/LinuxOpenGLPlatform.cpp, строка 585 · function

```
void PlatformGetSupportedResolution(uint32 & Width,uint32 & Height)
```

AST · строки 585–616

```
587 Объявляет — uint32 InitializedMode = false;
588 Объявляет — uint32 BestWidth = 0;
589 Объявляет — uint32 BestHeight = 0;
590 Объявляет — uint32 ModeIndex = 0;
592 Объявляет — SDL_DisplayID DisplayID = SDL_GetPrimaryDisplay();
593 Объявляет — int NumModes = 0;
594 Объявляет — SDL_DisplayMode** Modes = SDL_GetFullscreenDisplayModes(DisplayID, &NumModes);
595 Если (Modes)
597   Цикл — for (int i=0; i < NumModes; ++i)
599     Объявляет — SDL_DisplayMode* Mode = Modes[i];
600     Объявляет — bool IsEqualOrBetterWidth = FMath::Abs((int32)Mode->w - (int32)Width) <= FMath::Abs((int32)BestWidth - (int32)Width);
601     Объявляет — bool IsEqualOrBetterHeight = FMath::Abs((int32)Mode->h - (int32)Height) <= FMath::Abs((int32)BestHeight - (int32)Height);
602     Если (!InitializedMode || (IsEqualOrBetterWidth && IsEqualOrBetterHeight))
604       Записывает в BestWidth значение Mode->w
605       Записывает в BestHeight значение Mode->h
606       Записывает в InitializedMode значение true
611   Вызывает SDL_free(Modes)
613 Вызывает check(InitializedMode)
614 Записывает в Width значение BestWidth
615 Записывает в Height значение BestHeight
```

<a id="sym-1507189"></a>

## PlatformGetAvailableResolutions

Source/Runtime/OpenGLDrv/Private/Linux/LinuxOpenGLPlatform.cpp, строка 619 · function

```
bool PlatformGetAvailableResolutions(FScreenResolutionArray & Resolutions,bool bIgnoreRefreshRate)
```

AST · строки 619–697

```
621 Объявляет — int32 MinAllowableResolutionX = 0;
622 Объявляет — int32 MinAllowableResolutionY = 0;
623 Объявляет — int32 MaxAllowableResolutionX = 10480;
624 Объявляет — int32 MaxAllowableResolutionY = 10480;
625 Объявляет — int32 MinAllowableRefreshRate = 0;
626 Объявляет — int32 MaxAllowableRefreshRate = 10480;
628 Если (MaxAllowableResolutionX == 0)
630   Записывает в MaxAllowableResolutionX значение 10480
632 Если (MaxAllowableResolutionY == 0)
634   Записывает в MaxAllowableResolutionY значение 10480
636 Если (MaxAllowableRefreshRate == 0)
638   Записывает в MaxAllowableRefreshRate значение 10480
642 Объявляет — SDL_DisplayID Display = SDL_GetPrimaryDisplay();
643 Объявляет — int NumModes = 0;
644 Объявляет — SDL_DisplayMode** Modes = SDL_GetFullscreenDisplayModes(Display, &NumModes);
645 Если (Modes)
647   Цикл — for (int32 i = 0; i < NumModes; i++)
649     Объявляет — SDL_DisplayMode* Mode = Modes[i];
650     Если (((int32)Mode->w >= MinAllowableResolutionX) && ((int32)Mode->w <= MaxAllowableResolutionX) && ((int32)Mode->h >= MinAllowableResolutionY) && ((int32)Mode->h <= MaxAllowableResolutionY) )
656       Объявляет — bool bAddIt = true;
657       Если (bIgnoreRefreshRate == false)
659         Если (((int32)Mode->refresh_rate < MinAllowableRefreshRate) || ((int32)Mode->refresh_rate > MaxAllowableRefreshRate))
662           Переходит к следующей итерации — continue;
665       Иначе
668         Цикл — for (int32 CheckIndex = 0; CheckIndex < Resolutions.Num(); CheckIndex++)
670           Объявляет — FScreenResolutionRHI& CheckResolution = Resolutions[CheckIndex];
671           Если ((CheckResolution.Width == Mode->w) && (CheckResolution.Height == Mode->h))
676             Выходит из ближайшего цикла или switch — break;
681       Если (bAddIt)
684         Объявляет — int32 Temp2Index = Resolutions.AddZeroed();
685         Объявляет — FScreenResolutionRHI& ScreenResolution = Resolutions[Temp2Index];
687         Записывает в ScreenResolution.Width значение Mode->w
688         Записывает в ScreenResolution.Height значение Mode->h
689         Записывает в ScreenResolution.RefreshRate значение Mode->refresh_rate
693   Вызывает SDL_free(Modes)
696 Возвращает true
```

<a id="sym-1507190"></a>

## PlatformRestoreDesktopDisplayMode

Source/Runtime/OpenGLDrv/Private/Linux/LinuxOpenGLPlatform.cpp, строка 699 · function

```
void PlatformRestoreDesktopDisplayMode()
```

AST · строки 699–701

```
700 Пустое тело функции.
```

<a id="sym-1507191"></a>

## PlatformInitOpenGL

Source/Runtime/OpenGLDrv/Private/Linux/LinuxOpenGLPlatform.cpp, строка 704 · function

```
bool PlatformInitOpenGL()
```

AST · строки 704–815

```
706 Объявляет — static bool bInitialized = false;
707 Объявляет — static bool bOpenGLSupported = false;
709 Если (!FLinuxPlatformApplicationMisc::InitSDL())
711   Вызывает UE_LOGF(LogInit, Error, "PlatformInitOpenGL() : InitSDL() failed, cannot initialize OpenGL.")
713   Возвращает false
716 Ветка препроцессора — #if DO_CHECK
717   Объявляет — uint32 InitializedSubsystems = SDL_WasInit(SDL_INIT_VIDEO);
718   Вызывает check(InitializedSubsystems & SDL_INIT_VIDEO)
721 Если (!bInitialized)
723   Если (SDL_GL_LoadLibrary(NULL))
725     Вызывает FPlatformMisc::MessageBoxExt(EAppMsgType::Ok, *FString::Printf(TEXT("%s. SDL error: \"%s\""), *(NSLOCTEXT("Renderer", "LinuxCannotLoadLibGLText", "Unable to dynamically load libGL").ToString()), UTF8_TO_TCHAR(SDL_GetError())), *(NSLOCTEXT("Renderer", "LinuxInsufficientDriversTitle", "Insufficient drivers or hardware").ToString()))
728     Вызывает FPlatformMisc::RequestExit(true, TEXT("PlatformInitOpenGL"))
730     Возвращает false
733   Объявляет — const int MajorVersion = 4;
734   Объявляет — const int MinorVersion = 3;
736   Объявляет — int DebugFlag = 0;
738   Если (Linux_PlatformOpenGLDebugCtx())
740     Записывает в DebugFlag значение SDL_GL_CONTEXT_DEBUG_FLAG
743   Если (SDL_GL_SetAttribute(SDL_GL_CONTEXT_MAJOR_VERSION, MajorVersion) != 0)
745     Вызывает UE_LOGF(LogLinux, Fatal, "SDL_GL_SetAttribute(SDL_GL_CONTEXT_MAJOR_VERSION, %d) failed: %ls", MajorVersion, UTF8_TO_TCHAR(SDL_GetError()))
748   Если (SDL_GL_SetAttribute(SDL_GL_CONTEXT_MINOR_VERSION, MinorVersion) != 0)
750     Вызывает UE_LOGF(LogLinux, Fatal, "SDL_GL_SetAttribute(SDL_GL_CONTEXT_MINOR_VERSION, %d) failed: %ls", MinorVersion, UTF8_TO_TCHAR(SDL_GetError()))
753   Если (SDL_GL_SetAttribute(SDL_GL_CONTEXT_FLAGS, DebugFlag) != 0)
755     Вызывает UE_LOGF(LogLinux, Fatal, "SDL_GL_SetAttribute(SDL_GL_CONTEXT_FLAGS, %d) failed: %ls", DebugFlag, UTF8_TO_TCHAR(SDL_GetError()))
758   Если (SDL_GL_SetAttribute(SDL_GL_CONTEXT_PROFILE_MASK, SDL_GL_CONTEXT_PROFILE_CORE) != 0)
760     Вызывает UE_LOGF(LogLinux, Fatal, "SDL_GL_SetAttribute(SDL_GL_CONTEXT_PROFILE_MASK, SDL_GL_CONTEXT_PROFILE_CORE) failed: %ls", UTF8_TO_TCHAR(SDL_GetError()))
763   Если (FParse::Param(FCommandLine::Get(), TEXT("quad_buffer_stereo")))
765     Если (SDL_GL_SetAttribute(SDL_GL_STEREO, 1) != 0)
767       Вызывает UE_LOGF(LogLinux, Fatal, "SDL_GL_SetAttribute(SDL_GL_STEREO, 1) failed: %ls", UTF8_TO_TCHAR(SDL_GetError()))
772   Объявляет — FPlatformOpenGLContext DummyContext;
773   Вызывает Linux_PlatformCreateDummyGLWindow(&DummyContext)
774   Вызывает Linux_PlatformCreateOpenGLContextCore(&DummyContext)
776   Если (DummyContext.hGLContext)
778     Записывает в bOpenGLSupported значение true
779     Вызывает Linux_ContextMakeCurrent(DummyContext.hWnd, DummyContext.hGLContext)
781   Иначе
783     Вызывает UE_LOGF(LogRHI, Error, "OpenGL %d.%d not supported by driver", MajorVersion, MinorVersion)
786   Если (bOpenGLSupported)
789     Операция — #define GET_GL_ENTRYPOINTS(Type,Func) GLFuncPointers::Func = reinterpret_cast<Type>(SDL_GL_GetProcAddress(#Func));
790     Вызывает ENUM_GL_ENTRYPOINTS(GET_GL_ENTRYPOINTS)
791     Вызывает ENUM_GL_ENTRYPOINTS_OPTIONAL(GET_GL_ENTRYPOINTS)
792     Операция — #undef GET_GL_ENTRYPOINTS
795     Объявляет — bool bFoundAllEntryPoints = true;
796     Операция — #define CHECK_GL_ENTRYPOINTS(Type,Func) if (Func == NULL) { bFoundAllEntryPoints = false; UE_LOGF(LogRHI, Fatal, "Failed to find entry point for %ls", TEXT(#Func)); }
797     Вызывает ENUM_GL_ENTRYPOINTS(CHECK_GL_ENTRYPOINTS)
798     Операция — #undef CHECK_GL_ENTRYPOINTS
799     Вызывает checkf(bFoundAllEntryPoints, TEXT("Failed to find all OpenGL entry points."))
803   Если (DummyContext.hGLContext)
805     Вызывает Linux_ContextMakeCurrent(NULL, NULL)
806     Вызывает SDL_GL_DestroyContext(DummyContext.hGLContext)
808   Вызывает check(DummyContext.bReleaseWindowOnDestroy)
809   Вызывает SDL_DestroyWindow(DummyContext.hWnd)
811   Записывает в bInitialized значение true
814 Возвращает bOpenGLSupported
```

<a id="sym-1507192"></a>

## PlatformGlGetError

Source/Runtime/OpenGLDrv/Private/Linux/LinuxOpenGLPlatform.cpp, строка 817 · function

```
int32 PlatformGlGetError()
```

Возвращает результат glGetError без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 817–820

```
819 Возвращает glGetError()
```

<a id="sym-1507193"></a>

## PlatformOpenGLThreadHasRenderingContext

Source/Runtime/OpenGLDrv/Private/Linux/LinuxOpenGLPlatform.cpp, строка 822 · function

```
bool PlatformOpenGLThreadHasRenderingContext()
```

AST · строки 822–825

```
824 Возвращает Linux_GetCurrentContext() == FPlatformOpenGLDevice::Singleton->RenderingContext.hGLContext
```

<a id="sym-1507194"></a>

## PlatformCreateBuiltinBackBuffer

Source/Runtime/OpenGLDrv/Private/Linux/LinuxOpenGLPlatform.cpp, строка 829 · function

```
FOpenGLTexture * PlatformCreateBuiltinBackBuffer(FOpenGLDynamicRHI * OpenGLRHI,FPlatformOpenGLSurfaceContext * SurfaceContext,uint32 SizeX,uint32 SizeY)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 829–832

```
831 Возвращает nullptr
```

<a id="sym-1507195"></a>

## FOpenGL3::ProcessQueryGLInt

Source/Runtime/OpenGLDrv/Private/OpenGL3.cpp, строка 25 · function

```
void FOpenGL3::ProcessQueryGLInt()
```

AST с фрагментами · строки 25–42

```
27 Вызывает GET_GL_INT(GL_MAX_VERTEX_UNIFORM_COMPONENTS, 0, MaxVertexUniformComponents)
28 Вызывает GET_GL_INT(GL_MAX_FRAGMENT_UNIFORM_COMPONENTS, 0, MaxPixelUniformComponents)
29 Вызывает GET_GL_INT(GL_MAX_GEOMETRY_UNIFORM_COMPONENTS, 0, MaxGeometryUniformComponents)
31 Вызывает GET_GL_INT(GL_MAX_GEOMETRY_TEXTURE_IMAGE_UNITS, 0, MaxGeometryTextureImageUnits)
32 Вызывает GET_GL_INT(GL_MAX_VARYING_VECTORS, 0, MaxVaryingVectors)
34 Ветка препроцессора — #if !defined(__GNUC__) && !defined(__clang__)
35   Фрагмент с неоднозначным синтаксисом — #define LOG_AND_GET_GL_QUERY_INT(IntEnum, Default, Dest) do { if (IntEnum) {glGetQueryiv(IntEnum, GL_QUERY_COUNTER_BITS, &Dest);} else {Dest = Default;} /*FPlatformMisc::LowLevelOutputDebugStringf(TEXT(" GL_QUERY_COUNTER_BITS: ") ## TEXT(#IntEnum) ## TEXT(": %d"), Dest);*/ } while(0)
36   Ветка препроцессора — #else
37   Фрагмент с неоднозначным синтаксисом — #define LOG_AND_GET_GL_QUERY_INT(IntEnum, Default, Dest) do { if (IntEnum) {glGetQueryiv(IntEnum, GL_QUERY_COUNTER_BITS, &Dest);} else {Dest = Default;} /*FPlatformMisc::LowLevelOutputDebugStringf(TEXT(" GL_QUERY_COUNTER_BITS: " #IntEnum ": %d"), Dest);*/ } while(0)
39 Вызывает LOG_AND_GET_GL_QUERY_INT(GL_TIMESTAMP, 0, TimestampQueryBits)
41 Операция — #undef LOG_AND_GET_GL_QUERY_INT
```

<a id="sym-1507196"></a>

## FOpenGL3::ProcessExtensions

Source/Runtime/OpenGLDrv/Private/OpenGL3.cpp, строка 44 · function

```
void FOpenGL3::ProcessExtensions(const FString & ExtensionsString)
```

AST · строки 44–80

```
46 Объявляет — int32 MajorVersion = 0;
47 Объявляет — int32 MinorVersion = 0;
49 Объявляет — FString Version = ANSI_TO_TCHAR((const ANSICHAR*)glGetString(GL_VERSION));
50 Объявляет — FString MajorString, MinorString;
51 Если (Version.Split(TEXT("."), &MajorString, &MinorString))
53   Записывает в MajorVersion значение FCString::Atoi(*MajorString)
54   Записывает в MinorVersion значение FCString::Atoi(*MinorString)
56 Вызывает check(MajorVersion!=0)
58 Вызывает ProcessQueryGLInt()
59 Вызывает FOpenGLBase::ProcessExtensions(ExtensionsString)
64 Объявляет — GLuint FrameBuffer;
65 Вызывает glGenFramebuffers(1, &FrameBuffer)
66 Вызывает glBindFramebuffer(GL_DRAW_FRAMEBUFFER, FrameBuffer)
67 Объявляет — GLuint VolumeTexture;
68 Вызывает glGenTextures(1, &VolumeTexture)
69 Вызывает glBindTexture(GL_TEXTURE_3D, VolumeTexture)
70 Вызывает glTexImage3D(GL_TEXTURE_3D, 0, GL_RGBA8, 256, 256, 256, 0, GL_RGBA, GL_UNSIGNED_BYTE, NULL)
71 Вызывает glFramebufferTexture(GL_DRAW_FRAMEBUFFER, GL_COLOR_ATTACHMENT0, VolumeTexture, 0)
73 Записывает в bSupportsVolumeTextureRendering значение (glCheckFramebufferStatus(GL_DRAW_FRAMEBUFFER) == GL_FRAMEBUFFER_COMPLETE)
75 Вызывает glDeleteTextures(1, &VolumeTexture)
76 Вызывает glDeleteFramebuffers(1, &FrameBuffer)
79 Записывает в bAndroidGLESCompatibilityMode значение GetFeatureLevel() == ERHIFeatureLevel::ES3_1 && ExtensionsString.Contains(TEXT("GL_ARB_ES3_1_compatibility")) && FParse::Param(FCommandLine::Get(), TEXT("GLESCompat"))
```

<a id="sym-1507197"></a>

## FOpenGL3::IsDebugContent

Source/Runtime/OpenGLDrv/Private/OpenGL3.h, строка 25 · function

```
bool FOpenGL3::IsDebugContent()
```

AST · строки 25–25

```
25 Возвращает bDebugContext
```

<a id="sym-1507198"></a>

## FOpenGL3::SupportsTimestampQueries

Source/Runtime/OpenGLDrv/Private/OpenGL3.h, строка 27 · function

```
bool FOpenGL3::SupportsTimestampQueries()
```

Результат определяет оператор > для левого операнда TimestampQueryBits и правого операнда 0.

AST · строки 27–27

```
27 Возвращает TimestampQueryBits > 0
```

<a id="sym-1507199"></a>

## FOpenGL3::SupportsSeamlessCubeMap

Source/Runtime/OpenGLDrv/Private/OpenGL3.h, строка 28 · function

```
bool FOpenGL3::SupportsSeamlessCubeMap()
```

AST · строки 28–28

```
28 Возвращает bSupportsSeamlessCubemap
```

<a id="sym-1507200"></a>

## FOpenGL3::SupportsVolumeTextureRendering

Source/Runtime/OpenGLDrv/Private/OpenGL3.h, строка 29 · function

```
bool FOpenGL3::SupportsVolumeTextureRendering()
```

AST · строки 29–29

```
29 Возвращает bSupportsVolumeTextureRendering
```

<a id="sym-1507201"></a>

## FOpenGL3::AmdWorkaround

Source/Runtime/OpenGLDrv/Private/OpenGL3.h, строка 30 · function

```
bool FOpenGL3::AmdWorkaround()
```

AST · строки 30–30

```
30 Возвращает bAmdWorkaround
```

<a id="sym-1507202"></a>

## FOpenGL3::SupportsBufferStorage

Source/Runtime/OpenGLDrv/Private/OpenGL3.h, строка 31 · function

```
bool FOpenGL3::SupportsBufferStorage()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 31–31

```
31 Возвращает true
```

<a id="sym-1507203"></a>

## FOpenGL3::QueryTimestampCounter

Source/Runtime/OpenGLDrv/Private/OpenGL3.h, строка 34 · function

```
void FOpenGL3::QueryTimestampCounter(GLuint QueryID)
```

Передаёт управление glQueryCounter с аргументами QueryID, GL_TIMESTAMP. Сам вызов записан как отдельная инструкция.

AST · строки 34–37

```
36 Вызывает glQueryCounter(QueryID, GL_TIMESTAMP)
```

<a id="sym-1507204"></a>

## FOpenGL3::BeginQuery

Source/Runtime/OpenGLDrv/Private/OpenGL3.h, строка 39 · function

```
void FOpenGL3::BeginQuery(GLenum QueryType,GLuint QueryId)
```

Передаёт управление glBeginQuery с аргументами  QueryType, QueryId . Сам вызов записан как отдельная инструкция.

AST · строки 39–42

```
41 Вызывает glBeginQuery( QueryType, QueryId )
```

<a id="sym-1507205"></a>

## FOpenGL3::EndQuery

Source/Runtime/OpenGLDrv/Private/OpenGL3.h, строка 44 · function

```
void FOpenGL3::EndQuery(GLenum QueryType)
```

Передаёт управление glEndQuery с аргументами  QueryType . Сам вызов записан как отдельная инструкция.

AST · строки 44–47

```
46 Вызывает glEndQuery( QueryType )
```

<a id="sym-1507206"></a>

## FOpenGL3::GetQueryObject

Source/Runtime/OpenGLDrv/Private/OpenGL3.h, строка 49 · function

```
void FOpenGL3::GetQueryObject(GLuint QueryId,EQueryMode QueryMode,GLuint64 * OutResult)
```

AST · строки 49–55

```
51 Объявляет — GLenum QueryName = (QueryMode == QM_Result) ? GL_QUERY_RESULT : GL_QUERY_RESULT_AVAILABLE;
52 Объявляет — GLuint64 Result = 0;
53 Вызывает glGetQueryObjectui64v(QueryId, QueryName, &Result)
54 Записывает в *OutResult значение Result
```

<a id="sym-1507207"></a>

## FOpenGL3::ReadBuffer

Source/Runtime/OpenGLDrv/Private/OpenGL3.h, строка 57 · function

```
void FOpenGL3::ReadBuffer(GLenum Mode)
```

Передаёт управление glReadBuffer с аргументами  Mode . Сам вызов записан как отдельная инструкция.

AST · строки 57–60

```
59 Вызывает glReadBuffer( Mode )
```

<a id="sym-1507208"></a>

## FOpenGL3::DrawBuffer

Source/Runtime/OpenGLDrv/Private/OpenGL3.h, строка 62 · function

```
void FOpenGL3::DrawBuffer(GLenum Mode)
```

Передаёт управление glDrawBuffer с аргументами  Mode . Сам вызов записан как отдельная инструкция.

AST · строки 62–65

```
64 Вызывает glDrawBuffer( Mode )
```

<a id="sym-1507209"></a>

## FOpenGL3::DeleteSync

Source/Runtime/OpenGLDrv/Private/OpenGL3.h, строка 67 · function

```
void FOpenGL3::DeleteSync(UGLsync Sync)
```

Передаёт управление glDeleteSync с аргументами  Sync . Сам вызов записан как отдельная инструкция.

AST · строки 67–70

```
69 Вызывает glDeleteSync( Sync )
```

<a id="sym-1507210"></a>

## FOpenGL3::FenceSync

Source/Runtime/OpenGLDrv/Private/OpenGL3.h, строка 72 · function

```
UGLsync FOpenGL3::FenceSync(GLenum Condition,GLbitfield Flags)
```

Возвращает результат glFenceSync с аргументами  Condition, Flags . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–75

```
74 Возвращает glFenceSync( Condition, Flags )
```

<a id="sym-1507211"></a>

## FOpenGL3::IsSync

Source/Runtime/OpenGLDrv/Private/OpenGL3.h, строка 77 · function

```
bool FOpenGL3::IsSync(UGLsync Sync)
```

AST · строки 77–80

```
79 Возвращает (glIsSync( Sync ) == GL_TRUE) ? true : false
```

<a id="sym-1507212"></a>

## FOpenGL3::ClientWaitSync

Source/Runtime/OpenGLDrv/Private/OpenGL3.h, строка 82 · function

```
EFenceResult FOpenGL3::ClientWaitSync(UGLsync Sync,GLbitfield Flags,GLuint64 Timeout)
```

AST · строки 82–92

```
84 Объявляет — GLenum Result = glClientWaitSync( Sync, Flags, Timeout );
85 Выбор ветви — switch (Result)
87   Ветка GL_ALREADY_SIGNALED
87     Возвращает FR_AlreadySignaled
88   Ветка GL_TIMEOUT_EXPIRED
88     Возвращает FR_TimeoutExpired
89   Ветка GL_CONDITION_SATISFIED
89     Возвращает FR_ConditionSatisfied
91 Возвращает FR_WaitFailed
```

<a id="sym-1507213"></a>

## FOpenGL3::GenSamplers

Source/Runtime/OpenGLDrv/Private/OpenGL3.h, строка 94 · function

```
void FOpenGL3::GenSamplers(GLsizei Count,GLuint * Samplers)
```

Передаёт управление glGenSamplers с аргументами Count, Samplers. Сам вызов записан как отдельная инструкция.

AST · строки 94–97

```
96 Вызывает glGenSamplers(Count, Samplers)
```

<a id="sym-1507214"></a>

## FOpenGL3::DeleteSamplers

Source/Runtime/OpenGLDrv/Private/OpenGL3.h, строка 99 · function

```
void FOpenGL3::DeleteSamplers(GLsizei Count,GLuint * Samplers)
```

Передаёт управление glDeleteSamplers с аргументами Count, Samplers. Сам вызов записан как отдельная инструкция.

AST · строки 99–102

```
101 Вызывает glDeleteSamplers(Count, Samplers)
```

<a id="sym-1507215"></a>

## FOpenGL3::SetSamplerParameter

Source/Runtime/OpenGLDrv/Private/OpenGL3.h, строка 104 · function

```
void FOpenGL3::SetSamplerParameter(GLuint Sampler,GLenum Parameter,GLint Value)
```

Передаёт управление glSamplerParameteri с аргументами Sampler, Parameter, Value. Сам вызов записан как отдельная инструкция.

AST · строки 104–107

```
106 Вызывает glSamplerParameteri(Sampler, Parameter, Value)
```

<a id="sym-1507216"></a>

## FOpenGL3::BindSampler

Source/Runtime/OpenGLDrv/Private/OpenGL3.h, строка 109 · function

```
void FOpenGL3::BindSampler(GLuint Unit,GLuint Sampler)
```

Передаёт управление glBindSampler с аргументами Unit, Sampler. Сам вызов записан как отдельная инструкция.

AST · строки 109–112

```
111 Вызывает glBindSampler(Unit, Sampler)
```

<a id="sym-1507217"></a>

## FOpenGL3::PolygonMode

Source/Runtime/OpenGLDrv/Private/OpenGL3.h, строка 114 · function

```
void FOpenGL3::PolygonMode(GLenum Face,GLenum Mode)
```

Передаёт управление glPolygonMode с аргументами Face, Mode. Сам вызов записан как отдельная инструкция.

AST · строки 114–117

```
116 Вызывает glPolygonMode(Face, Mode)
```

<a id="sym-1507218"></a>

## FOpenGL3::VertexAttribDivisor

Source/Runtime/OpenGLDrv/Private/OpenGL3.h, строка 119 · function

```
void FOpenGL3::VertexAttribDivisor(GLuint Index,GLuint Divisor)
```

Передаёт управление glVertexAttribDivisor с аргументами Index, Divisor. Сам вызов записан как отдельная инструкция.

AST · строки 119–122

```
121 Вызывает glVertexAttribDivisor(Index, Divisor)
```

<a id="sym-1507219"></a>

## FOpenGL3::MapBufferRange

Source/Runtime/OpenGLDrv/Private/OpenGL3.h, строка 125 · function

```
void * FOpenGL3::MapBufferRange(GLenum Type,uint32 InOffset,uint32 InSize,EResourceLockMode LockMode)
```

AST · строки 125–154

```
127 Объявляет — GLenum Access;
128 Выбор ветви — switch ( LockMode )
130   Ветка EResourceLockMode::RLM_ReadOnly
131     Записывает в Access значение GL_MAP_READ_BIT
132     Выходит из ближайшего цикла или switch — break;
133   Ветка EResourceLockMode::RLM_ReadOnlyPersistent
134     Записывает в Access значение (GL_MAP_READ_BIT | GL_MAP_PERSISTENT_BIT | GL_MAP_COHERENT_BIT)
135     Выходит из ближайшего цикла или switch — break;
136   Ветка EResourceLockMode::RLM_WriteOnly
137     Записывает в Access значение (GL_MAP_INVALIDATE_BUFFER_BIT | GL_MAP_WRITE_BIT)
138   Ветка препроцессора — #if 1
140     Обновляет Access операцией |= с GL_MAP_UNSYNCHRONIZED_BIT
142   Выходит из ближайшего цикла или switch — break;
143   Ветка EResourceLockMode::RLM_WriteOnlyUnsynchronized
144     Записывает в Access значение (GL_MAP_WRITE_BIT | GL_MAP_UNSYNCHRONIZED_BIT)
145     Выходит из ближайшего цикла или switch — break;
146   Ветка EResourceLockMode::RLM_WriteOnlyPersistent
147     Записывает в Access значение (GL_MAP_WRITE_BIT | GL_MAP_PERSISTENT_BIT | GL_MAP_COHERENT_BIT)
148     Выходит из ближайшего цикла или switch — break;
149   Ветка EResourceLockMode::RLM_ReadWrite
150   Ветка default
151     Записывает в Access значение (GL_MAP_READ_BIT | GL_MAP_WRITE_BIT)
153 Возвращает glMapBufferRange(Type, InOffset, InSize, Access)
```

<a id="sym-1507220"></a>

## FOpenGL3::UnmapBuffer

Source/Runtime/OpenGLDrv/Private/OpenGL3.h, строка 156 · function

```
void FOpenGL3::UnmapBuffer(GLenum Type)
```

Передаёт управление glUnmapBuffer с аргументами Type. Сам вызов записан как отдельная инструкция.

AST · строки 156–159

```
158 Вызывает glUnmapBuffer(Type)
```

<a id="sym-1507221"></a>

## FOpenGL3::UnmapBufferRange

Source/Runtime/OpenGLDrv/Private/OpenGL3.h, строка 161 · function

```
void FOpenGL3::UnmapBufferRange(GLenum Type,uint32 InOffset,uint32 InSize)
```

Передаёт управление UnmapBuffer с аргументами Type. Сам вызов записан как отдельная инструкция.

AST · строки 161–164

```
163 Вызывает UnmapBuffer(Type)
```

<a id="sym-1507222"></a>

## FOpenGL3::GenQueries

Source/Runtime/OpenGLDrv/Private/OpenGL3.h, строка 166 · function

```
void FOpenGL3::GenQueries(GLsizei NumQueries,GLuint * QueryIDs)
```

Передаёт управление glGenQueries с аргументами NumQueries, QueryIDs. Сам вызов записан как отдельная инструкция.

AST · строки 166–169

```
168 Вызывает glGenQueries(NumQueries, QueryIDs)
```

<a id="sym-1507223"></a>

## FOpenGL3::DeleteQueries

Source/Runtime/OpenGLDrv/Private/OpenGL3.h, строка 171 · function

```
void FOpenGL3::DeleteQueries(GLsizei NumQueries,const GLuint * QueryIDs)
```

Передаёт управление glDeleteQueries с аргументами  NumQueries, QueryIDs . Сам вызов записан как отдельная инструкция.

AST · строки 171–174

```
173 Вызывает glDeleteQueries( NumQueries, QueryIDs )
```

<a id="sym-1507224"></a>

## FOpenGL3::GetQueryObject

Source/Runtime/OpenGLDrv/Private/OpenGL3.h, строка 176 · function

```
void FOpenGL3::GetQueryObject(GLuint QueryId,EQueryMode QueryMode,GLuint * OutResult)
```

AST · строки 176–180

```
178 Объявляет — GLenum QueryName = (QueryMode == QM_Result) ? GL_QUERY_RESULT : GL_QUERY_RESULT_AVAILABLE;
179 Вызывает glGetQueryObjectuiv(QueryId, QueryName, OutResult)
```

<a id="sym-1507225"></a>

## FOpenGL3::BindBufferBase

Source/Runtime/OpenGLDrv/Private/OpenGL3.h, строка 182 · function

```
void FOpenGL3::BindBufferBase(GLenum Target,GLuint Index,GLuint Buffer)
```

Передаёт управление glBindBufferBase с аргументами Target, Index, Buffer. Сам вызов записан как отдельная инструкция.

AST · строки 182–185

```
184 Вызывает glBindBufferBase(Target, Index, Buffer)
```

<a id="sym-1507226"></a>

## FOpenGL3::BindBufferRange

Source/Runtime/OpenGLDrv/Private/OpenGL3.h, строка 187 · function

```
void FOpenGL3::BindBufferRange(GLenum Target,GLuint Index,GLuint Buffer,GLintptr Offset,GLsizeiptr Size)
```

Передаёт управление glBindBufferRange с аргументами Target, Index, Buffer, Offset, Size. Сам вызов записан как отдельная инструкция.

AST · строки 187–190

```
189 Вызывает glBindBufferRange(Target, Index, Buffer, Offset, Size)
```

<a id="sym-1507227"></a>

## FOpenGL3::GetUniformBlockIndex

Source/Runtime/OpenGLDrv/Private/OpenGL3.h, строка 192 · function

```
GLuint FOpenGL3::GetUniformBlockIndex(GLuint Program,const GLchar * UniformBlockName)
```

Возвращает результат glGetUniformBlockIndex с аргументами Program, UniformBlockName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 192–195

```
194 Возвращает glGetUniformBlockIndex(Program, UniformBlockName)
```

<a id="sym-1507228"></a>

## FOpenGL3::UniformBlockBinding

Source/Runtime/OpenGLDrv/Private/OpenGL3.h, строка 197 · function

```
void FOpenGL3::UniformBlockBinding(GLuint Program,GLuint UniformBlockIndex,GLuint UniformBlockBinding)
```

Передаёт управление glUniformBlockBinding с аргументами Program, UniformBlockIndex, UniformBlockBinding. Сам вызов записан как отдельная инструкция.

AST · строки 197–200

```
199 Вызывает glUniformBlockBinding(Program, UniformBlockIndex, UniformBlockBinding)
```

<a id="sym-1507229"></a>

## FOpenGL3::BindFragDataLocation

Source/Runtime/OpenGLDrv/Private/OpenGL3.h, строка 202 · function

```
void FOpenGL3::BindFragDataLocation(GLuint Program,GLuint Color,const GLchar * Name)
```

Передаёт управление glBindFragDataLocation с аргументами Program, Color, Name. Сам вызов записан как отдельная инструкция.

AST · строки 202–205

```
204 Вызывает glBindFragDataLocation(Program, Color, Name)
```

<a id="sym-1507230"></a>

## FOpenGL3::TexParameter

Source/Runtime/OpenGLDrv/Private/OpenGL3.h, строка 207 · function

```
void FOpenGL3::TexParameter(GLenum Target,GLenum Parameter,GLint Value)
```

Передаёт управление glTexParameteri с аргументами Target, Parameter, Value. Сам вызов записан как отдельная инструкция.

AST · строки 207–210

```
209 Вызывает glTexParameteri(Target, Parameter, Value)
```

<a id="sym-1507231"></a>

## FOpenGL3::FramebufferTexture

Source/Runtime/OpenGLDrv/Private/OpenGL3.h, строка 212 · function

```
void FOpenGL3::FramebufferTexture(GLenum Target,GLenum Attachment,GLuint Texture,GLint Level)
```

Передаёт управление glFramebufferTexture с аргументами Target, Attachment, Texture, Level. Сам вызов записан как отдельная инструкция.

AST · строки 212–215

```
214 Вызывает glFramebufferTexture(Target, Attachment, Texture, Level)
```

<a id="sym-1507232"></a>

## FOpenGL3::FramebufferTexture3D

Source/Runtime/OpenGLDrv/Private/OpenGL3.h, строка 217 · function

```
void FOpenGL3::FramebufferTexture3D(GLenum Target,GLenum Attachment,GLenum TexTarget,GLuint Texture,GLint Level,GLint ZOffset)
```

Передаёт управление glFramebufferTexture3D с аргументами Target, Attachment, TexTarget, Texture, Level, ZOffset. Сам вызов записан как отдельная инструкция.

AST · строки 217–220

```
219 Вызывает glFramebufferTexture3D(Target, Attachment, TexTarget, Texture, Level, ZOffset)
```

<a id="sym-1507233"></a>

## FOpenGL3::FramebufferTextureLayer

Source/Runtime/OpenGLDrv/Private/OpenGL3.h, строка 222 · function

```
void FOpenGL3::FramebufferTextureLayer(GLenum Target,GLenum Attachment,GLuint Texture,GLint Level,GLint Layer)
```

Передаёт управление glFramebufferTextureLayer с аргументами Target, Attachment, Texture, Level, Layer. Сам вызов записан как отдельная инструкция.

AST · строки 222–225

```
224 Вызывает glFramebufferTextureLayer(Target, Attachment, Texture, Level, Layer)
```

<a id="sym-1507234"></a>

## FOpenGL3::Uniform4uiv

Source/Runtime/OpenGLDrv/Private/OpenGL3.h, строка 227 · function

```
void FOpenGL3::Uniform4uiv(GLint Location,GLsizei Count,const GLuint * Value)
```

Передаёт управление glUniform4uiv с аргументами Location, Count, Value. Сам вызов записан как отдельная инструкция.

AST · строки 227–230

```
229 Вызывает glUniform4uiv(Location, Count, Value)
```

<a id="sym-1507235"></a>

## FOpenGL3::BlitFramebuffer

Source/Runtime/OpenGLDrv/Private/OpenGL3.h, строка 232 · function

```
void FOpenGL3::BlitFramebuffer(GLint SrcX0,GLint SrcY0,GLint SrcX1,GLint SrcY1,GLint DstX0,GLint DstY0,GLint DstX1,GLint DstY1,GLbitfield Mask,GLenum Filter)
```

Передаёт управление glBlitFramebuffer с аргументами SrcX0, SrcY0, SrcX1, SrcY1, DstX0, DstY0, DstX1, DstY1, Mask, Filter. Сам вызов записан как отдельная инструкция.

AST · строки 232–235

```
234 Вызывает glBlitFramebuffer(SrcX0, SrcY0, SrcX1, SrcY1, DstX0, DstY0, DstX1, DstY1, Mask, Filter)
```

<a id="sym-1507236"></a>

## FOpenGL3::DrawBuffers

Source/Runtime/OpenGLDrv/Private/OpenGL3.h, строка 237 · function

```
void FOpenGL3::DrawBuffers(GLsizei NumBuffers,const GLenum * Buffers)
```

Передаёт управление glDrawBuffers с аргументами NumBuffers, Buffers. Сам вызов записан как отдельная инструкция.

AST · строки 237–240

```
239 Вызывает glDrawBuffers(NumBuffers, Buffers)
```

<a id="sym-1507237"></a>

## FOpenGL3::DepthRange

Source/Runtime/OpenGLDrv/Private/OpenGL3.h, строка 242 · function

```
void FOpenGL3::DepthRange(GLdouble Near,GLdouble Far)
```

Передаёт управление glDepthRange с аргументами Near, Far. Сам вызов записан как отдельная инструкция.

AST · строки 242–245

```
244 Вызывает glDepthRange(Near, Far)
```

<a id="sym-1507238"></a>

## FOpenGL3::EnableIndexed

Source/Runtime/OpenGLDrv/Private/OpenGL3.h, строка 247 · function

```
void FOpenGL3::EnableIndexed(GLenum Parameter,GLuint Index)
```

Передаёт управление glEnablei с аргументами Parameter, Index. Сам вызов записан как отдельная инструкция.

AST · строки 247–250

```
249 Вызывает glEnablei(Parameter, Index)
```

<a id="sym-1507239"></a>

## FOpenGL3::DisableIndexed

Source/Runtime/OpenGLDrv/Private/OpenGL3.h, строка 252 · function

```
void FOpenGL3::DisableIndexed(GLenum Parameter,GLuint Index)
```

Передаёт управление glDisablei с аргументами Parameter, Index. Сам вызов записан как отдельная инструкция.

AST · строки 252–255

```
254 Вызывает glDisablei(Parameter, Index)
```

<a id="sym-1507240"></a>

## FOpenGL3::ColorMaskIndexed

Source/Runtime/OpenGLDrv/Private/OpenGL3.h, строка 257 · function

```
void FOpenGL3::ColorMaskIndexed(GLuint Index,GLboolean Red,GLboolean Green,GLboolean Blue,GLboolean Alpha)
```

Передаёт управление glColorMaski с аргументами Index, Red, Green, Blue, Alpha. Сам вызов записан как отдельная инструкция.

AST · строки 257–260

```
259 Вызывает glColorMaski(Index, Red, Green, Blue, Alpha)
```

<a id="sym-1507241"></a>

## FOpenGL3::VertexAttribPointer

Source/Runtime/OpenGLDrv/Private/OpenGL3.h, строка 262 · function

```
void FOpenGL3::VertexAttribPointer(GLuint Index,GLint Size,GLenum Type,GLboolean Normalized,GLsizei Stride,const GLvoid * Pointer)
```

Передаёт управление glVertexAttribPointer с аргументами Index, Size, Type, Normalized, Stride, Pointer. Сам вызов записан как отдельная инструкция.

AST · строки 262–265

```
264 Вызывает glVertexAttribPointer(Index, Size, Type, Normalized, Stride, Pointer)
```

<a id="sym-1507242"></a>

## FOpenGL3::VertexAttribIPointer

Source/Runtime/OpenGLDrv/Private/OpenGL3.h, строка 267 · function

```
void FOpenGL3::VertexAttribIPointer(GLuint Index,GLint Size,GLenum Type,GLsizei Stride,const GLvoid * Pointer)
```

Передаёт управление glVertexAttribIPointer с аргументами Index, Size, Type, Stride, Pointer. Сам вызов записан как отдельная инструкция.

AST · строки 267–270

```
269 Вызывает glVertexAttribIPointer(Index, Size, Type, Stride, Pointer)
```

<a id="sym-1507243"></a>

## FOpenGL3::VertexAttrib4Nsv

Source/Runtime/OpenGLDrv/Private/OpenGL3.h, строка 272 · function

```
void FOpenGL3::VertexAttrib4Nsv(GLuint AttributeIndex,const GLshort * Values)
```

Передаёт управление glVertexAttrib4Nsv с аргументами AttributeIndex, Values. Сам вызов записан как отдельная инструкция.

AST · строки 272–275

```
274 Вызывает glVertexAttrib4Nsv(AttributeIndex, Values)
```

<a id="sym-1507244"></a>

## FOpenGL3::VertexAttrib4sv

Source/Runtime/OpenGLDrv/Private/OpenGL3.h, строка 277 · function

```
void FOpenGL3::VertexAttrib4sv(GLuint AttributeIndex,const GLshort * Values)
```

Передаёт управление glVertexAttrib4sv с аргументами AttributeIndex, Values. Сам вызов записан как отдельная инструкция.

AST · строки 277–280

```
279 Вызывает glVertexAttrib4sv(AttributeIndex, Values)
```

<a id="sym-1507245"></a>

## FOpenGL3::VertexAttribI4sv

Source/Runtime/OpenGLDrv/Private/OpenGL3.h, строка 282 · function

```
void FOpenGL3::VertexAttribI4sv(GLuint AttributeIndex,const GLshort * Values)
```

Передаёт управление glVertexAttribI4sv с аргументами AttributeIndex, Values. Сам вызов записан как отдельная инструкция.

AST · строки 282–285

```
284 Вызывает glVertexAttribI4sv(AttributeIndex, Values)
```

<a id="sym-1507246"></a>

## FOpenGL3::VertexAttribI4usv

Source/Runtime/OpenGLDrv/Private/OpenGL3.h, строка 287 · function

```
void FOpenGL3::VertexAttribI4usv(GLuint AttributeIndex,const GLushort * Values)
```

Передаёт управление glVertexAttribI4usv с аргументами AttributeIndex, Values. Сам вызов записан как отдельная инструкция.

AST · строки 287–290

```
289 Вызывает glVertexAttribI4usv(AttributeIndex, Values)
```

<a id="sym-1507247"></a>

## FOpenGL3::VertexAttrib4Nubv

Source/Runtime/OpenGLDrv/Private/OpenGL3.h, строка 292 · function

```
void FOpenGL3::VertexAttrib4Nubv(GLuint AttributeIndex,const GLubyte * Values)
```

Передаёт управление glVertexAttrib4Nubv с аргументами AttributeIndex, Values. Сам вызов записан как отдельная инструкция.

AST · строки 292–295

```
294 Вызывает glVertexAttrib4Nubv(AttributeIndex, Values)
```

<a id="sym-1507248"></a>

## FOpenGL3::VertexAttrib4ubv

Source/Runtime/OpenGLDrv/Private/OpenGL3.h, строка 297 · function

```
void FOpenGL3::VertexAttrib4ubv(GLuint AttributeIndex,const GLubyte * Values)
```

Передаёт управление glVertexAttrib4ubv с аргументами AttributeIndex, Values. Сам вызов записан как отдельная инструкция.

AST · строки 297–300

```
299 Вызывает glVertexAttrib4ubv(AttributeIndex, Values)
```

<a id="sym-1507249"></a>

## FOpenGL3::VertexAttribI4ubv

Source/Runtime/OpenGLDrv/Private/OpenGL3.h, строка 302 · function

```
void FOpenGL3::VertexAttribI4ubv(GLuint AttributeIndex,const GLubyte * Values)
```

Передаёт управление glVertexAttribI4ubv с аргументами AttributeIndex, Values. Сам вызов записан как отдельная инструкция.

AST · строки 302–305

```
304 Вызывает glVertexAttribI4ubv(AttributeIndex, Values)
```

<a id="sym-1507250"></a>

## FOpenGL3::VertexAttrib4Nbv

Source/Runtime/OpenGLDrv/Private/OpenGL3.h, строка 307 · function

```
void FOpenGL3::VertexAttrib4Nbv(GLuint AttributeIndex,const GLbyte * Values)
```

Передаёт управление glVertexAttrib4Nbv с аргументами AttributeIndex, Values. Сам вызов записан как отдельная инструкция.

AST · строки 307–310

```
309 Вызывает glVertexAttrib4Nbv(AttributeIndex, Values)
```

<a id="sym-1507251"></a>

## FOpenGL3::VertexAttrib4bv

Source/Runtime/OpenGLDrv/Private/OpenGL3.h, строка 312 · function

```
void FOpenGL3::VertexAttrib4bv(GLuint AttributeIndex,const GLbyte * Values)
```

Передаёт управление glVertexAttrib4bv с аргументами AttributeIndex, Values. Сам вызов записан как отдельная инструкция.

AST · строки 312–315

```
314 Вызывает glVertexAttrib4bv(AttributeIndex, Values)
```

<a id="sym-1507252"></a>

## FOpenGL3::VertexAttribI4bv

Source/Runtime/OpenGLDrv/Private/OpenGL3.h, строка 317 · function

```
void FOpenGL3::VertexAttribI4bv(GLuint AttributeIndex,const GLbyte * Values)
```

Передаёт управление glVertexAttribI4bv с аргументами AttributeIndex, Values. Сам вызов записан как отдельная инструкция.

AST · строки 317–320

```
319 Вызывает glVertexAttribI4bv(AttributeIndex, Values)
```

<a id="sym-1507253"></a>

## FOpenGL3::VertexAttrib4dv

Source/Runtime/OpenGLDrv/Private/OpenGL3.h, строка 322 · function

```
void FOpenGL3::VertexAttrib4dv(GLuint AttributeIndex,const GLdouble * Values)
```

Передаёт управление glVertexAttrib4dv с аргументами AttributeIndex, Values. Сам вызов записан как отдельная инструкция.

AST · строки 322–325

```
324 Вызывает glVertexAttrib4dv(AttributeIndex, Values)
```

<a id="sym-1507254"></a>

## FOpenGL3::VertexAttribI4iv

Source/Runtime/OpenGLDrv/Private/OpenGL3.h, строка 327 · function

```
void FOpenGL3::VertexAttribI4iv(GLuint AttributeIndex,const GLint * Values)
```

Передаёт управление glVertexAttribI4iv с аргументами AttributeIndex, Values. Сам вызов записан как отдельная инструкция.

AST · строки 327–330

```
329 Вызывает glVertexAttribI4iv(AttributeIndex, Values)
```

<a id="sym-1507255"></a>

## FOpenGL3::VertexAttribI4uiv

Source/Runtime/OpenGLDrv/Private/OpenGL3.h, строка 332 · function

```
void FOpenGL3::VertexAttribI4uiv(GLuint AttributeIndex,const GLuint * Values)
```

Передаёт управление glVertexAttribI4uiv с аргументами AttributeIndex, Values. Сам вызов записан как отдельная инструкция.

AST · строки 332–335

```
334 Вызывает glVertexAttribI4uiv(AttributeIndex, Values)
```

<a id="sym-1507256"></a>

## FOpenGL3::DrawArraysInstanced

Source/Runtime/OpenGLDrv/Private/OpenGL3.h, строка 337 · function

```
void FOpenGL3::DrawArraysInstanced(GLenum Mode,GLint First,GLsizei Count,GLsizei InstanceCount)
```

Передаёт управление glDrawArraysInstanced с аргументами Mode, First, Count, InstanceCount. Сам вызов записан как отдельная инструкция.

AST · строки 337–340

```
339 Вызывает glDrawArraysInstanced(Mode, First, Count, InstanceCount)
```

<a id="sym-1507257"></a>

## FOpenGL3::DrawElementsInstanced

Source/Runtime/OpenGLDrv/Private/OpenGL3.h, строка 342 · function

```
void FOpenGL3::DrawElementsInstanced(GLenum Mode,GLsizei Count,GLenum Type,const GLvoid * Indices,GLsizei InstanceCount)
```

Передаёт управление glDrawElementsInstanced с аргументами Mode, Count, Type, Indices, InstanceCount. Сам вызов записан как отдельная инструкция.

AST · строки 342–345

```
344 Вызывает glDrawElementsInstanced(Mode, Count, Type, Indices, InstanceCount)
```

<a id="sym-1507258"></a>

## FOpenGL3::DrawRangeElements

Source/Runtime/OpenGLDrv/Private/OpenGL3.h, строка 347 · function

```
void FOpenGL3::DrawRangeElements(GLenum Mode,GLuint Start,GLuint End,GLsizei Count,GLenum Type,const GLvoid * Indices)
```

Передаёт управление glDrawRangeElements с аргументами Mode, Start, End, Count, Type, Indices. Сам вызов записан как отдельная инструкция.

AST · строки 347–350

```
349 Вызывает glDrawRangeElements(Mode, Start, End, Count, Type, Indices)
```

<a id="sym-1507259"></a>

## FOpenGL3::ClearBufferfv

Source/Runtime/OpenGLDrv/Private/OpenGL3.h, строка 352 · function

```
void FOpenGL3::ClearBufferfv(GLenum Buffer,GLint DrawBufferIndex,const GLfloat * Value)
```

Передаёт управление glClearBufferfv с аргументами Buffer, DrawBufferIndex, Value. Сам вызов записан как отдельная инструкция.

AST · строки 352–355

```
354 Вызывает glClearBufferfv(Buffer, DrawBufferIndex, Value)
```

<a id="sym-1507260"></a>

## FOpenGL3::ClearBufferfi

Source/Runtime/OpenGLDrv/Private/OpenGL3.h, строка 357 · function

```
void FOpenGL3::ClearBufferfi(GLenum Buffer,GLint DrawBufferIndex,GLfloat Depth,GLint Stencil)
```

Передаёт управление glClearBufferfi с аргументами Buffer, DrawBufferIndex, Depth, Stencil. Сам вызов записан как отдельная инструкция.

AST · строки 357–360

```
359 Вызывает glClearBufferfi(Buffer, DrawBufferIndex, Depth, Stencil)
```

<a id="sym-1507261"></a>

## FOpenGL3::ClearBufferiv

Source/Runtime/OpenGLDrv/Private/OpenGL3.h, строка 362 · function

```
void FOpenGL3::ClearBufferiv(GLenum Buffer,GLint DrawBufferIndex,const GLint * Value)
```

Передаёт управление glClearBufferiv с аргументами Buffer, DrawBufferIndex, Value. Сам вызов записан как отдельная инструкция.

AST · строки 362–365

```
364 Вызывает glClearBufferiv(Buffer, DrawBufferIndex, Value)
```

<a id="sym-1507262"></a>

## FOpenGL3::ClearDepth

Source/Runtime/OpenGLDrv/Private/OpenGL3.h, строка 367 · function

```
void FOpenGL3::ClearDepth(GLdouble Depth)
```

Передаёт управление glClearDepth с аргументами Depth. Сам вызов записан как отдельная инструкция.

AST · строки 367–370

```
369 Вызывает glClearDepth(Depth)
```

<a id="sym-1507263"></a>

## FOpenGL3::TexImage3D

Source/Runtime/OpenGLDrv/Private/OpenGL3.h, строка 372 · function

```
void FOpenGL3::TexImage3D(GLenum Target,GLint Level,GLint InternalFormat,GLsizei Width,GLsizei Height,GLsizei Depth,GLint Border,GLenum Format,GLenum Type,const GLvoid * PixelData)
```

Передаёт управление glTexImage3D с аргументами Target, Level, InternalFormat, Width, Height, Depth, Border, Format, Type, PixelData. Сам вызов записан как отдельная инструкция.

AST · строки 372–375

```
374 Вызывает glTexImage3D(Target, Level, InternalFormat, Width, Height, Depth, Border, Format, Type, PixelData)
```

<a id="sym-1507264"></a>

## FOpenGL3::CompressedTexImage3D

Source/Runtime/OpenGLDrv/Private/OpenGL3.h, строка 377 · function

```
void FOpenGL3::CompressedTexImage3D(GLenum Target,GLint Level,GLenum InternalFormat,GLsizei Width,GLsizei Height,GLsizei Depth,GLint Border,GLsizei ImageSize,const GLvoid * PixelData)
```

Передаёт управление glCompressedTexImage3D с аргументами Target, Level, InternalFormat, Width, Height, Depth, Border, ImageSize, PixelData. Сам вызов записан как отдельная инструкция.

AST · строки 377–380

```
379 Вызывает glCompressedTexImage3D(Target, Level, InternalFormat, Width, Height, Depth, Border, ImageSize, PixelData)
```

<a id="sym-1507265"></a>

## FOpenGL3::CompressedTexSubImage2D

Source/Runtime/OpenGLDrv/Private/OpenGL3.h, строка 382 · function

```
void FOpenGL3::CompressedTexSubImage2D(GLenum Target,GLint Level,GLsizei Width,GLsizei Height,GLenum Format,GLsizei ImageSize,const GLvoid * PixelData)
```

Передаёт управление glCompressedTexSubImage2D с аргументами Target, Level, 0, 0, Width, Height, Format, ImageSize, PixelData. Сам вызов записан как отдельная инструкция.

AST · строки 382–385

```
384 Вызывает glCompressedTexSubImage2D(Target, Level, 0, 0, Width, Height, Format, ImageSize, PixelData)
```

<a id="sym-1507266"></a>

## FOpenGL3::TexImage2DMultisample

Source/Runtime/OpenGLDrv/Private/OpenGL3.h, строка 387 · function

```
void FOpenGL3::TexImage2DMultisample(GLenum Target,GLsizei Samples,GLint InternalFormat,GLsizei Width,GLsizei Height,GLboolean FixedSampleLocations)
```

Передаёт управление glTexImage2DMultisample с аргументами Target, Samples, InternalFormat, Width, Height, FixedSampleLocations. Сам вызов записан как отдельная инструкция.

AST · строки 387–390

```
389 Вызывает glTexImage2DMultisample(Target, Samples, InternalFormat, Width, Height, FixedSampleLocations)
```

<a id="sym-1507267"></a>

## FOpenGL3::TexBuffer

Source/Runtime/OpenGLDrv/Private/OpenGL3.h, строка 392 · function

```
void FOpenGL3::TexBuffer(GLenum Target,GLenum InternalFormat,GLuint Buffer)
```

Передаёт управление glTexBuffer с аргументами Target, InternalFormat, Buffer. Сам вызов записан как отдельная инструкция.

AST · строки 392–395

```
394 Вызывает glTexBuffer(Target, InternalFormat, Buffer)
```

<a id="sym-1507268"></a>

## FOpenGL3::TexSubImage3D

Source/Runtime/OpenGLDrv/Private/OpenGL3.h, строка 397 · function

```
void FOpenGL3::TexSubImage3D(GLenum Target,GLint Level,GLint XOffset,GLint YOffset,GLint ZOffset,GLsizei Width,GLsizei Height,GLsizei Depth,GLenum Format,GLenum Type,const GLvoid * PixelData)
```

Передаёт управление glTexSubImage3D с аргументами Target, Level, XOffset, YOffset, ZOffset, Width, Height, Depth, Format, Type, PixelData. Сам вызов записан как отдельная инструкция.

AST · строки 397–400

```
399 Вызывает glTexSubImage3D(Target, Level, XOffset, YOffset, ZOffset, Width, Height, Depth, Format, Type, PixelData)
```

<a id="sym-1507269"></a>

## FOpenGL3::CopyTexSubImage1D

Source/Runtime/OpenGLDrv/Private/OpenGL3.h, строка 402 · function

```
void FOpenGL3::CopyTexSubImage1D(GLenum Target,GLint Level,GLint XOffset,GLint X,GLint Y,GLsizei Width)
```

Передаёт управление glCopyTexSubImage1D с аргументами Target, Level, XOffset, X, Y, Width. Сам вызов записан как отдельная инструкция.

AST · строки 402–405

```
404 Вызывает glCopyTexSubImage1D(Target, Level, XOffset, X, Y, Width)
```

<a id="sym-1507270"></a>

## FOpenGL3::CopyTexSubImage2D

Source/Runtime/OpenGLDrv/Private/OpenGL3.h, строка 407 · function

```
void FOpenGL3::CopyTexSubImage2D(GLenum Target,GLint Level,GLint XOffset,GLint YOffset,GLint X,GLint Y,GLsizei Width,GLsizei Height)
```

Передаёт управление glCopyTexSubImage2D с аргументами Target, Level, XOffset, YOffset, X, Y, Width, Height. Сам вызов записан как отдельная инструкция.

AST · строки 407–410

```
409 Вызывает glCopyTexSubImage2D(Target, Level, XOffset, YOffset, X, Y, Width, Height)
```

<a id="sym-1507271"></a>

## FOpenGL3::CopyTexSubImage3D

Source/Runtime/OpenGLDrv/Private/OpenGL3.h, строка 412 · function

```
void FOpenGL3::CopyTexSubImage3D(GLenum Target,GLint Level,GLint XOffset,GLint YOffset,GLint ZOffset,GLint X,GLint Y,GLsizei Width,GLsizei Height)
```

Передаёт управление glCopyTexSubImage3D с аргументами Target, Level, XOffset, YOffset, ZOffset, X, Y, Width, Height. Сам вызов записан как отдельная инструкция.

AST · строки 412–415

```
414 Вызывает glCopyTexSubImage3D(Target, Level, XOffset, YOffset, ZOffset, X, Y, Width, Height)
```

<a id="sym-1507272"></a>

## FOpenGL3::GetCompressedTexImage

Source/Runtime/OpenGLDrv/Private/OpenGL3.h, строка 417 · function

```
void FOpenGL3::GetCompressedTexImage(GLenum Target,GLint Level,GLvoid * OutImageData)
```

Передаёт управление glGetCompressedTexImage с аргументами Target, Level, OutImageData. Сам вызов записан как отдельная инструкция.

AST · строки 417–420

```
419 Вызывает glGetCompressedTexImage(Target, Level, OutImageData)
```

<a id="sym-1507273"></a>

## FOpenGL3::GetTexImage

Source/Runtime/OpenGLDrv/Private/OpenGL3.h, строка 422 · function

```
void FOpenGL3::GetTexImage(GLenum Target,GLint Level,GLenum Format,GLenum Type,GLvoid * OutPixelData)
```

Передаёт управление glGetTexImage с аргументами Target, Level, Format, Type, OutPixelData. Сам вызов записан как отдельная инструкция.

AST · строки 422–425

```
424 Вызывает glGetTexImage(Target, Level, Format, Type, OutPixelData)
```

<a id="sym-1507274"></a>

## FOpenGL3::CopyBufferSubData

Source/Runtime/OpenGLDrv/Private/OpenGL3.h, строка 427 · function

```
void FOpenGL3::CopyBufferSubData(GLenum ReadTarget,GLenum WriteTarget,GLintptr ReadOffset,GLintptr WriteOffset,GLsizeiptr Size)
```

Передаёт управление glCopyBufferSubData с аргументами ReadTarget, WriteTarget, ReadOffset, WriteOffset, Size. Сам вызов записан как отдельная инструкция.

AST · строки 427–430

```
429 Вызывает glCopyBufferSubData(ReadTarget, WriteTarget, ReadOffset, WriteOffset, Size)
```

<a id="sym-1507275"></a>

## FOpenGL3::CreateShader

Source/Runtime/OpenGLDrv/Private/OpenGL3.h, строка 432 · function

```
GLuint FOpenGL3::CreateShader(GLenum Type)
```

AST · строки 432–449

```
434 Ветка препроцессора — #if USE_OPENGL_NAME_CACHE
435   Объявляет — static TMap<GLenum, TArray<GLuint>> ShaderNames;
436   Объявляет — TArray<GLuint>& Shaders = ShaderNames.FindOrAdd(Type);
437   Если (!Shaders.Num())
439     Цикл с условием — while(Shaders.Num() < OPENGL_NAME_CACHE_SIZE)
441       Объявляет — GLuint Resource = glCreateShader(Type);
442       Вызывает Shaders.Add(Resource)
445   Возвращает Shaders.Pop()
446   Ветка препроцессора — #else
447     Возвращает glCreateShader(Type)
```

<a id="sym-1507276"></a>

## FOpenGL3::CreateProgram

Source/Runtime/OpenGLDrv/Private/OpenGL3.h, строка 451 · function

```
GLuint FOpenGL3::CreateProgram()
```

AST · строки 451–467

```
453 Ветка препроцессора — #if USE_OPENGL_NAME_CACHE
454   Объявляет — static TArray<GLuint> ProgramNames;
455   Если (!ProgramNames.Num())
457     Цикл с условием — while(ProgramNames.Num() < OPENGL_NAME_CACHE_SIZE)
459       Объявляет — GLuint Resource = glCreateProgram();
460       Вызывает ProgramNames.Add(Resource)
463   Возвращает ProgramNames.Pop()
464   Ветка препроцессора — #else
465     Возвращает glCreateProgram()
```

<a id="sym-1507277"></a>

## FOpenGL3::GenBuffers

Source/Runtime/OpenGLDrv/Private/OpenGL3.h, строка 469 · function

```
void FOpenGL3::GenBuffers(GLsizei n,GLuint * buffers)
```

AST · строки 469–501

```
471 Ветка препроцессора — #if USE_OPENGL_NAME_CACHE
472   Если ( n < OPENGL_NAME_CACHE_SIZE - NextBufferName)
474     Вызывает FMemory::Memcpy( buffers, &BufferNamesCache[NextBufferName], sizeof(GLuint)*n)
475     Обновляет NextBufferName операцией += с n
477   Иначе
479     Если ( n >= OPENGL_NAME_CACHE_SIZE)
481       Вызывает glGenBuffers( n, buffers)
483     Иначе
485       Объявляет — GLsizei Leftover = OPENGL_NAME_CACHE_SIZE - NextBufferName;
487       Вызывает FMemory::Memcpy( buffers, &BufferNamesCache[NextBufferName], sizeof(GLuint)*Leftover)
489       Вызывает glGenBuffers( OPENGL_NAME_CACHE_SIZE, BufferNamesCache)
491       Обновляет n операцией -= с Leftover
492       Обновляет buffers операцией += с Leftover
494       Вызывает FMemory::Memcpy( buffers, BufferNamesCache, sizeof(GLuint)*n)
495       Записывает в NextBufferName значение n
498   Ветка препроцессора — #else
499     Вызывает glGenBuffers( n, buffers)
```

<a id="sym-1507278"></a>

## FOpenGL3::GenTextures

Source/Runtime/OpenGLDrv/Private/OpenGL3.h, строка 503 · function

```
void FOpenGL3::GenTextures(GLsizei n,GLuint * textures)
```

AST · строки 503–535

```
505 Ветка препроцессора — #if USE_OPENGL_NAME_CACHE
506   Если ( n < OPENGL_NAME_CACHE_SIZE - NextTextureName)
508     Вызывает FMemory::Memcpy( textures, &TextureNamesCache[NextTextureName], sizeof(GLuint)*n)
509     Обновляет NextTextureName операцией += с n
511   Иначе
513     Если ( n >= OPENGL_NAME_CACHE_SIZE)
515       Вызывает glGenTextures( n, textures)
517     Иначе
519       Объявляет — GLsizei Leftover = OPENGL_NAME_CACHE_SIZE - NextTextureName;
521       Вызывает FMemory::Memcpy( textures, &TextureNamesCache[NextTextureName], sizeof(GLuint)*Leftover)
523       Вызывает glGenTextures( OPENGL_NAME_CACHE_SIZE, TextureNamesCache)
525       Обновляет n операцией -= с Leftover
526       Обновляет textures операцией += с Leftover
528       Вызывает FMemory::Memcpy( textures, TextureNamesCache, sizeof(GLuint)*n)
529       Записывает в NextTextureName значение n
532   Ветка препроцессора — #else
533     Вызывает glGenTextures( n, textures)
```

<a id="sym-1507279"></a>

## FOpenGL3::CompressedTexSubImage3D

Source/Runtime/OpenGLDrv/Private/OpenGL3.h, строка 537 · function

```
void FOpenGL3::CompressedTexSubImage3D(GLenum Target,GLint Level,GLint XOffset,GLint YOffset,GLint ZOffset,GLsizei Width,GLsizei Height,GLsizei Depth,GLenum Format,GLsizei ImageSize,const GLvoid * PixelData)
```

Передаёт управление glCompressedTexSubImage3D с аргументами  Target, Level, XOffset, YOffset, ZOffset, Width, Height, Depth, Format, ImageSize, PixelData. Сам вызов записан как отдельная инструкция.

AST · строки 537–540

```
539 Вызывает glCompressedTexSubImage3D( Target, Level, XOffset, YOffset, ZOffset, Width, Height, Depth, Format, ImageSize, PixelData)
```

<a id="sym-1507280"></a>

## FOpenGL3::GenerateMipmap

Source/Runtime/OpenGLDrv/Private/OpenGL3.h, строка 542 · function

```
void FOpenGL3::GenerateMipmap(GLenum Target)
```

Передаёт управление glGenerateMipmap с аргументами  Target. Сам вызов записан как отдельная инструкция.

AST · строки 542–545

```
544 Вызывает glGenerateMipmap( Target)
```

<a id="sym-1507281"></a>

## FOpenGL3::GetStringIndexed

Source/Runtime/OpenGLDrv/Private/OpenGL3.h, строка 547 · function

```
const ANSICHAR * FOpenGL3::GetStringIndexed(GLenum Name,GLuint Index)
```

AST · строки 547–550

```
549 Возвращает (const ANSICHAR*)glGetStringi(Name, Index)
```

<a id="sym-1507282"></a>

## FOpenGL3::GetMajorVersion

Source/Runtime/OpenGLDrv/Private/OpenGL3.h, строка 552 · function

```
GLuint FOpenGL3::GetMajorVersion()
```

AST · строки 552–557

```
554 Объявляет — GLint MajorVersion = 0;
555 Вызывает glGetIntegerv(GL_MAJOR_VERSION, &MajorVersion)
556 Возвращает MajorVersion
```

<a id="sym-1507283"></a>

## FOpenGL3::GetMinorVersion

Source/Runtime/OpenGLDrv/Private/OpenGL3.h, строка 559 · function

```
GLuint FOpenGL3::GetMinorVersion()
```

AST · строки 559–564

```
561 Объявляет — GLint MinorVersion = 0;
562 Вызывает glGetIntegerv(GL_MINOR_VERSION, &MinorVersion)
563 Возвращает MinorVersion
```

<a id="sym-1507284"></a>

## FOpenGL3::ProgramParameter

Source/Runtime/OpenGLDrv/Private/OpenGL3.h, строка 565 · function

```
void FOpenGL3::ProgramParameter(GLuint Program,GLenum PName,GLint Value)
```

AST · строки 565–569

```
567 Вызывает check(PName != GL_PROGRAM_SEPARABLE)
568 Вызывает glProgramParameteri(Program, PName, Value)
```

<a id="sym-1507285"></a>

## FOpenGL3::ProgramUniform1i

Source/Runtime/OpenGLDrv/Private/OpenGL3.h, строка 570 · function

```
void FOpenGL3::ProgramUniform1i(GLuint Program,GLint Location,GLint V0)
```

Передаёт управление glUniform1i с аргументами Location, V0. Сам вызов записан как отдельная инструкция.

AST · строки 570–573

```
572 Вызывает glUniform1i(Location, V0)
```

<a id="sym-1507286"></a>

## FOpenGL3::ProgramUniform4iv

Source/Runtime/OpenGLDrv/Private/OpenGL3.h, строка 574 · function

```
void FOpenGL3::ProgramUniform4iv(GLuint Program,GLint Location,GLsizei Count,const GLint * Value)
```

Передаёт управление glUniform4iv с аргументами Location, Count, Value. Сам вызов записан как отдельная инструкция.

AST · строки 574–577

```
576 Вызывает glUniform4iv(Location, Count, Value)
```

<a id="sym-1507287"></a>

## FOpenGL3::ProgramUniform4fv

Source/Runtime/OpenGLDrv/Private/OpenGL3.h, строка 578 · function

```
void FOpenGL3::ProgramUniform4fv(GLuint Program,GLint Location,GLsizei Count,const GLfloat * Value)
```

Передаёт управление glUniform4fv с аргументами Location, Count, Value. Сам вызов записан как отдельная инструкция.

AST · строки 578–581

```
580 Вызывает glUniform4fv(Location, Count, Value)
```

<a id="sym-1507288"></a>

## FOpenGL3::ProgramUniform4uiv

Source/Runtime/OpenGLDrv/Private/OpenGL3.h, строка 582 · function

```
void FOpenGL3::ProgramUniform4uiv(GLuint Program,GLint Location,GLsizei Count,const GLuint * Value)
```

Передаёт управление glUniform4uiv с аргументами Location, Count, Value. Сам вызов записан как отдельная инструкция.

AST · строки 582–585

```
584 Вызывает glUniform4uiv(Location, Count, Value)
```

<a id="sym-1507289"></a>

## FOpenGL3::GetProgramPipelineiv

Source/Runtime/OpenGLDrv/Private/OpenGL3.h, строка 586 · function

```
void FOpenGL3::GetProgramPipelineiv(GLuint Pipeline,GLenum Pname,GLint * Params)
```

Передаёт управление glGetProgramPipelineiv с аргументами Pipeline, Pname, Params. Сам вызов записан как отдельная инструкция.

AST · строки 586–589

```
588 Вызывает glGetProgramPipelineiv(Pipeline, Pname, Params)
```

<a id="sym-1507290"></a>

## FOpenGL3::ValidateProgramPipeline

Source/Runtime/OpenGLDrv/Private/OpenGL3.h, строка 590 · function

```
void FOpenGL3::ValidateProgramPipeline(GLuint Pipeline)
```

Передаёт управление glValidateProgramPipeline с аргументами Pipeline. Сам вызов записан как отдельная инструкция.

AST · строки 590–593

```
592 Вызывает glValidateProgramPipeline(Pipeline)
```

<a id="sym-1507291"></a>

## FOpenGL3::GetProgramPipelineInfoLog

Source/Runtime/OpenGLDrv/Private/OpenGL3.h, строка 594 · function

```
void FOpenGL3::GetProgramPipelineInfoLog(GLuint Pipeline,GLsizei BufSize,GLsizei * Length,GLchar * InfoLog)
```

Передаёт управление glGetProgramPipelineInfoLog с аргументами Pipeline, BufSize, Length, InfoLog. Сам вызов записан как отдельная инструкция.

AST · строки 594–597

```
596 Вызывает glGetProgramPipelineInfoLog(Pipeline, BufSize, Length, InfoLog)
```

<a id="sym-1507292"></a>

## FOpenGL3::IsProgramPipeline

Source/Runtime/OpenGLDrv/Private/OpenGL3.h, строка 598 · function

```
bool FOpenGL3::IsProgramPipeline(GLuint Pipeline)
```

AST · строки 598–601

```
600 Возвращает (glIsProgramPipeline(Pipeline) == GL_TRUE)
```

<a id="sym-1507293"></a>

## FOpenGL3::GetFeatureLevel

Source/Runtime/OpenGLDrv/Private/OpenGL3.h, строка 603 · function

```
ERHIFeatureLevel::Type FOpenGL3::GetFeatureLevel()
```

Границы Ctags · строки 603–606

```
605 Возвращает ERHIFeatureLevel::ES3_1
```

<a id="sym-1507294"></a>

## FOpenGL3::GetShaderPlatform

Source/Runtime/OpenGLDrv/Private/OpenGL3.h, строка 608 · function

```
EShaderPlatform FOpenGL3::GetShaderPlatform()
```

Выбирает возвращаемое выражение по условию bAndroidGLESCompatibilityMode. При истинном условии вычисляется SP_OPENGL_ES3_1_ANDROID, при ложном — SP_OPENGL_PCES3_1.

AST · строки 608–611

```
610 Возвращает bAndroidGLESCompatibilityMode ? SP_OPENGL_ES3_1_ANDROID : SP_OPENGL_PCES3_1
```

<a id="sym-1507295"></a>

## FOpenGL3::GetAdapterName

Source/Runtime/OpenGLDrv/Private/OpenGL3.h, строка 613 · function

```
FString FOpenGL3::GetAdapterName()
```

AST · строки 613–616

```
615 Возвращает ANSI_TO_TCHAR((const ANSICHAR*)glGetString(GL_RENDERER))
```

<a id="sym-1507296"></a>

## FOpenGL3::CreateDevice

Source/Runtime/OpenGLDrv/Private/OpenGL3.h, строка 618 · prototype

```
FPlatformOpenGLDevice * FOpenGL3::CreateDevice()
```

Реализация для этой записи пока не установлена.

<a id="sym-1507297"></a>

## FOpenGL3::ProcessExtensions

Source/Runtime/OpenGLDrv/Private/OpenGL3.h, строка 622 · prototype

```
void FOpenGL3::ProcessExtensions(const FString & ExtensionsString)
```

[Разбор связанной реализации](symbols-1508.md#sym-1507196)

<a id="sym-1507298"></a>

## FOpenGL3::GetReadHalfFloatPixelsEnum

Source/Runtime/OpenGLDrv/Private/OpenGL3.h, строка 624 · function

```
int32 FOpenGL3::GetReadHalfFloatPixelsEnum()
```

AST · строки 624–624

```
624 Возвращает GL_HALF_FLOAT
```

<a id="sym-1507299"></a>

## FOpenGL3::IsAndroidGLESCompatibilityModeEnabled

Source/Runtime/OpenGLDrv/Private/OpenGL3.h, строка 626 · function

```
bool FOpenGL3::IsAndroidGLESCompatibilityModeEnabled()
```

AST · строки 626–626

```
626 Возвращает bAndroidGLESCompatibilityMode
```

<a id="sym-1507300"></a>

## FOpenGL3::GetPlatfrom5551Format

Source/Runtime/OpenGLDrv/Private/OpenGL3.h, строка 628 · function

```
GLenum FOpenGL3::GetPlatfrom5551Format()
```

AST · строки 628–628

```
628 Возвращает GL_UNSIGNED_SHORT_1_5_5_5_REV
```

<a id="sym-1507301"></a>

## FOpenGL4::ProcessQueryGLInt

Source/Runtime/OpenGLDrv/Private/OpenGL4.cpp, строка 20 · function

```
void FOpenGL4::ProcessQueryGLInt()
```

AST · строки 20–39

```
22 Вызывает GET_GL_INT(GL_MAX_COMBINED_IMAGE_UNIFORMS, 0, MaxCombinedUAVUnits)
23 Вызывает GET_GL_INT(GL_MAX_FRAGMENT_IMAGE_UNIFORMS, 0, MaxPixelUAVUnits)
24 Вызывает GET_GL_INT(GL_TEXTURE_BUFFER_OFFSET_ALIGNMENT, 0, TextureBufferAlignment)
26 Вызывает GET_GL_INT(GL_MAX_COMPUTE_UNIFORM_COMPONENTS, 0, MaxComputeUniformComponents)
27 Вызывает GET_GL_INT(GL_MAX_COMPUTE_IMAGE_UNIFORMS, 0, MaxComputeUAVUnits)
29 Объявляет — GLint MaxCombinedSSBOUnits = 0;
30 Вызывает GET_GL_INT(GL_MAX_COMBINED_SHADER_STORAGE_BLOCKS, 0, MaxCombinedSSBOUnits)
32 Записывает в MaxCombinedUAVUnits значение FMath::Max(MaxCombinedUAVUnits, MaxCombinedSSBOUnits)
35 Записывает в MaxCombinedUAVUnits значение FMath::Min(MaxCombinedUAVUnits, 16)
36 Записывает в MaxComputeUAVUnits значение FMath::Min(MaxComputeUAVUnits, 16)
38 Записывает в MaxPixelUAVUnits значение FMath::Min(MaxPixelUAVUnits, 4)
```

<a id="sym-1507302"></a>

## FOpenGL4::ProcessExtensions

Source/Runtime/OpenGLDrv/Private/OpenGL4.cpp, строка 41 · function

```
void FOpenGL4::ProcessExtensions(const FString & ExtensionsString)
```

AST · строки 41–62

```
43 Объявляет — int32 MajorVersion =0;
44 Объявляет — int32 MinorVersion =0;
46 Объявляет — FString Version = ANSI_TO_TCHAR((const ANSICHAR*)glGetString(GL_VERSION));
47 Объявляет — FString MajorString, MinorString;
48 Если (Version.Split(TEXT("."), &MajorString, &MinorString))
50   Записывает в MajorVersion значение FCString::Atoi(*MajorString)
51   Записывает в MinorVersion значение FCString::Atoi(*MinorString)
53 Вызывает check(MajorVersion!=0)
56 Записывает в bSupportsGPUMemoryInfo значение ExtensionsString.Contains(TEXT("GL_NVX_gpu_memory_info"))
59 Вызывает ProcessQueryGLInt()
61 Вызывает FOpenGL3::ProcessExtensions(ExtensionsString)
```

<a id="sym-1507303"></a>

## FOpenGL4::GetVideoMemorySize

Source/Runtime/OpenGLDrv/Private/OpenGL4.cpp, строка 73 · function

```
uint64 FOpenGL4::GetVideoMemorySize()
```

AST · строки 73–87

```
75 Объявляет — uint64 VideoMemorySize = 0;
77 Если (bSupportsGPUMemoryInfo)
79   Объявляет — GLint VMSizeKB = 0;
81   Вызывает glGetIntegerv( GL_GPU_MEMORY_INFO_DEDICATED_VIDMEM_NVX, &VMSizeKB)
83   Записывает в VideoMemorySize значение VMSizeKB * 1024ll
86 Возвращает VideoMemorySize
```

<a id="sym-1507304"></a>

## BindVertexBuffer

Source/Runtime/OpenGLDrv/Private/OpenGL4.cpp, строка 89 · function

```
void BindVertexBuffer(GLuint BindingIndex,GLuint Buffer,GLintptr Offset,GLsizei Stride)
```

Передаёт управление glBindVertexBuffer с аргументами BindingIndex, Buffer, Offset, Stride. Сам вызов записан как отдельная инструкция.

AST · строки 89–92

```
91 Вызывает glBindVertexBuffer(BindingIndex, Buffer, Offset, Stride)
```

<a id="sym-1507305"></a>

## VertexAttribFormat

Source/Runtime/OpenGLDrv/Private/OpenGL4.cpp, строка 94 · function

```
void VertexAttribFormat(GLuint AttribIndex,GLint Size,GLenum Type,GLboolean Normalized,GLuint RelativeOffset)
```

Передаёт управление glVertexAttribFormat с аргументами AttribIndex, Size, Type, Normalized, RelativeOffset. Сам вызов записан как отдельная инструкция.

AST · строки 94–97

```
96 Вызывает glVertexAttribFormat(AttribIndex, Size, Type, Normalized, RelativeOffset)
```

<a id="sym-1507306"></a>

## VertexAttribIFormat

Source/Runtime/OpenGLDrv/Private/OpenGL4.cpp, строка 99 · function

```
void VertexAttribIFormat(GLuint AttribIndex,GLint Size,GLenum Type,GLuint RelativeOffset)
```

Передаёт управление glVertexAttribIFormat с аргументами AttribIndex, Size, Type, RelativeOffset. Сам вызов записан как отдельная инструкция.

AST · строки 99–102

```
101 Вызывает glVertexAttribIFormat(AttribIndex, Size, Type, RelativeOffset)
```

<a id="sym-1507307"></a>

## VertexAttribBinding

Source/Runtime/OpenGLDrv/Private/OpenGL4.cpp, строка 104 · function

```
void VertexAttribBinding(GLuint AttribIndex,GLuint BindingIndex)
```

Передаёт управление glVertexAttribBinding с аргументами AttribIndex, BindingIndex. Сам вызов записан как отдельная инструкция.

AST · строки 104–107

```
106 Вызывает glVertexAttribBinding(AttribIndex, BindingIndex)
```

<a id="sym-1507308"></a>

## VertexBindingDivisor

Source/Runtime/OpenGLDrv/Private/OpenGL4.cpp, строка 109 · function

```
void VertexBindingDivisor(GLuint BindingIndex,GLuint Divisor)
```

Передаёт управление glVertexBindingDivisor с аргументами BindingIndex, Divisor. Сам вызов записан как отдельная инструкция.

AST · строки 109–112

```
111 Вызывает glVertexBindingDivisor(BindingIndex, Divisor)
```

<a id="sym-1507309"></a>

## FOpenGL4::SupportsDrawIndirect

Source/Runtime/OpenGLDrv/Private/OpenGL4.h, строка 19 · function

```
bool FOpenGL4::SupportsDrawIndirect()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 19–19

```
19 Возвращает true
```

<a id="sym-1507310"></a>

## FOpenGL4::BlendFuncSeparatei

Source/Runtime/OpenGLDrv/Private/OpenGL4.h, строка 24 · function

```
void FOpenGL4::BlendFuncSeparatei(GLuint Buf,GLenum SrcRGB,GLenum DstRGB,GLenum SrcAlpha,GLenum DstAlpha)
```

Передаёт управление glBlendFuncSeparatei с аргументами Buf, SrcRGB, DstRGB, SrcAlpha, DstAlpha. Сам вызов записан как отдельная инструкция.

AST · строки 24–27

```
26 Вызывает glBlendFuncSeparatei(Buf, SrcRGB, DstRGB, SrcAlpha, DstAlpha)
```

<a id="sym-1507311"></a>

## FOpenGL4::BlendEquationSeparatei

Source/Runtime/OpenGLDrv/Private/OpenGL4.h, строка 28 · function

```
void FOpenGL4::BlendEquationSeparatei(GLuint Buf,GLenum ModeRGB,GLenum ModeAlpha)
```

Передаёт управление glBlendEquationSeparatei с аргументами Buf, ModeRGB, ModeAlpha. Сам вызов записан как отдельная инструкция.

AST · строки 28–31

```
30 Вызывает glBlendEquationSeparatei(Buf, ModeRGB, ModeAlpha)
```

<a id="sym-1507312"></a>

## FOpenGL4::BlendFunci

Source/Runtime/OpenGLDrv/Private/OpenGL4.h, строка 32 · function

```
void FOpenGL4::BlendFunci(GLuint Buf,GLenum Src,GLenum Dst)
```

Передаёт управление glBlendFunci с аргументами Buf, Src, Dst. Сам вызов записан как отдельная инструкция.

AST · строки 32–35

```
34 Вызывает glBlendFunci(Buf, Src, Dst)
```

<a id="sym-1507313"></a>

## FOpenGL4::BlendEquationi

Source/Runtime/OpenGLDrv/Private/OpenGL4.h, строка 36 · function

```
void FOpenGL4::BlendEquationi(GLuint Buf,GLenum Mode)
```

Передаёт управление glBlendEquationi с аргументами Buf, Mode. Сам вызов записан как отдельная инструкция.

AST · строки 36–39

```
38 Вызывает glBlendEquationi(Buf, Mode)
```

<a id="sym-1507314"></a>

## FOpenGL4::PatchParameteri

Source/Runtime/OpenGLDrv/Private/OpenGL4.h, строка 40 · function

```
void FOpenGL4::PatchParameteri(GLenum Pname,GLint Value)
```

Передаёт управление glPatchParameteri с аргументами Pname, Value. Сам вызов записан как отдельная инструкция.

AST · строки 40–43

```
42 Вызывает glPatchParameteri(Pname, Value)
```

<a id="sym-1507315"></a>

## FOpenGL4::BindImageTexture

Source/Runtime/OpenGLDrv/Private/OpenGL4.h, строка 44 · function

```
void FOpenGL4::BindImageTexture(GLuint Unit,GLuint Texture,GLint Level,GLboolean Layered,GLint Layer,GLenum Access,GLenum Format)
```

Передаёт управление glBindImageTexture с аргументами Unit, Texture, Level, Layered, Layer, Access, Format. Сам вызов записан как отдельная инструкция.

AST · строки 44–47

```
46 Вызывает glBindImageTexture(Unit, Texture, Level, Layered, Layer, Access, Format)
```

<a id="sym-1507316"></a>

## FOpenGL4::DispatchCompute

Source/Runtime/OpenGLDrv/Private/OpenGL4.h, строка 48 · function

```
void FOpenGL4::DispatchCompute(GLuint NumGroupsX,GLuint NumGroupsY,GLuint NumGroupsZ)
```

Передаёт управление glDispatchCompute с аргументами NumGroupsX, NumGroupsY, NumGroupsZ. Сам вызов записан как отдельная инструкция.

AST · строки 48–51

```
50 Вызывает glDispatchCompute(NumGroupsX, NumGroupsY, NumGroupsZ)
```

<a id="sym-1507317"></a>

## FOpenGL4::DispatchComputeIndirect

Source/Runtime/OpenGLDrv/Private/OpenGL4.h, строка 52 · function

```
void FOpenGL4::DispatchComputeIndirect(GLintptr Offset)
```

Передаёт управление glDispatchComputeIndirect с аргументами Offset. Сам вызов записан как отдельная инструкция.

AST · строки 52–55

```
54 Вызывает glDispatchComputeIndirect(Offset)
```

<a id="sym-1507318"></a>

## FOpenGL4::MemoryBarrier

Source/Runtime/OpenGLDrv/Private/OpenGL4.h, строка 56 · function

```
void FOpenGL4::MemoryBarrier(GLbitfield Barriers)
```

Передаёт управление glMemoryBarrier с аргументами Barriers. Сам вызов записан как отдельная инструкция.

AST · строки 56–59

```
58 Вызывает glMemoryBarrier(Barriers)
```

<a id="sym-1507319"></a>

## FOpenGL4::DrawArraysIndirect

Source/Runtime/OpenGLDrv/Private/OpenGL4.h, строка 60 · function

```
void FOpenGL4::DrawArraysIndirect(GLenum Mode,const void * Offset)
```

Передаёт управление glDrawArraysIndirect с аргументами  Mode, Offset. Сам вызов записан как отдельная инструкция.

AST · строки 60–63

```
62 Вызывает glDrawArraysIndirect( Mode, Offset)
```

<a id="sym-1507320"></a>

## FOpenGL4::DrawElementsIndirect

Source/Runtime/OpenGLDrv/Private/OpenGL4.h, строка 64 · function

```
void FOpenGL4::DrawElementsIndirect(GLenum Mode,GLenum Type,const void * Offset)
```

Передаёт управление glDrawElementsIndirect с аргументами  Mode, Type, Offset. Сам вызов записан как отдельная инструкция.

AST · строки 64–67

```
66 Вызывает glDrawElementsIndirect( Mode, Type, Offset)
```

<a id="sym-1507321"></a>

## FOpenGL4::BindVertexBuffer

Source/Runtime/OpenGLDrv/Private/OpenGL4.h, строка 68 · function

```
void FOpenGL4::BindVertexBuffer(GLuint BindingIndex,GLuint Buffer,GLintptr Offset,GLsizei Stride)
```

Передаёт управление glBindVertexBuffer с аргументами BindingIndex, Buffer, Offset, Stride. Сам вызов записан как отдельная инструкция.

AST · строки 68–71

```
70 Вызывает glBindVertexBuffer(BindingIndex, Buffer, Offset, Stride)
```

<a id="sym-1507322"></a>

## FOpenGL4::VertexAttribFormat

Source/Runtime/OpenGLDrv/Private/OpenGL4.h, строка 72 · function

```
void FOpenGL4::VertexAttribFormat(GLuint AttribIndex,GLint Size,GLenum Type,GLboolean Normalized,GLuint RelativeOffset)
```

Передаёт управление glVertexAttribFormat с аргументами AttribIndex, Size, Type, Normalized, RelativeOffset. Сам вызов записан как отдельная инструкция.

AST · строки 72–75

```
74 Вызывает glVertexAttribFormat(AttribIndex, Size, Type, Normalized, RelativeOffset)
```

<a id="sym-1507323"></a>

## FOpenGL4::VertexAttribIFormat

Source/Runtime/OpenGLDrv/Private/OpenGL4.h, строка 76 · function

```
void FOpenGL4::VertexAttribIFormat(GLuint AttribIndex,GLint Size,GLenum Type,GLuint RelativeOffset)
```

Передаёт управление glVertexAttribIFormat с аргументами AttribIndex, Size, Type, RelativeOffset. Сам вызов записан как отдельная инструкция.

AST · строки 76–79

```
78 Вызывает glVertexAttribIFormat(AttribIndex, Size, Type, RelativeOffset)
```

<a id="sym-1507324"></a>

## FOpenGL4::VertexAttribBinding

Source/Runtime/OpenGLDrv/Private/OpenGL4.h, строка 80 · function

```
void FOpenGL4::VertexAttribBinding(GLuint AttribIndex,GLuint BindingIndex)
```

Передаёт управление glVertexAttribBinding с аргументами AttribIndex, BindingIndex. Сам вызов записан как отдельная инструкция.

AST · строки 80–83

```
82 Вызывает glVertexAttribBinding(AttribIndex, BindingIndex)
```

<a id="sym-1507325"></a>

## FOpenGL4::VertexBindingDivisor

Source/Runtime/OpenGLDrv/Private/OpenGL4.h, строка 84 · function

```
void FOpenGL4::VertexBindingDivisor(GLuint BindingIndex,GLuint Divisor)
```

Передаёт управление glVertexBindingDivisor с аргументами BindingIndex, Divisor. Сам вызов записан как отдельная инструкция.

AST · строки 84–87

```
86 Вызывает glVertexBindingDivisor(BindingIndex, Divisor)
```

<a id="sym-1507326"></a>

## FOpenGL4::TexBufferRange

Source/Runtime/OpenGLDrv/Private/OpenGL4.h, строка 88 · function

```
void FOpenGL4::TexBufferRange(GLenum Target,GLenum InternalFormat,GLuint Buffer,GLintptr Offset,GLsizeiptr Size)
```

Передаёт управление glTexBufferRange с аргументами Target, InternalFormat, Buffer, Offset, Size. Сам вызов записан как отдельная инструкция.

AST · строки 88–91

```
90 Вызывает glTexBufferRange(Target, InternalFormat, Buffer, Offset, Size)
```

<a id="sym-1507327"></a>

## FOpenGL4::TextureView

Source/Runtime/OpenGLDrv/Private/OpenGL4.h, строка 92 · function

```
void FOpenGL4::TextureView(GLuint ViewName,GLenum ViewTarget,GLuint SrcName,GLenum InternalFormat,GLuint MinLevel,GLuint NumLevels,GLuint MinLayer,GLuint NumLayers)
```

Передаёт управление glTextureView с аргументами ViewName, ViewTarget, SrcName, InternalFormat, MinLevel, NumLevels, MinLayer, NumLayers. Сам вызов записан как отдельная инструкция.

AST · строки 92–95

```
94 Вызывает glTextureView(ViewName, ViewTarget, SrcName, InternalFormat, MinLevel, NumLevels, MinLayer, NumLayers)
```

<a id="sym-1507328"></a>

## FOpenGL4::ClearBufferData

Source/Runtime/OpenGLDrv/Private/OpenGL4.h, строка 96 · function

```
void FOpenGL4::ClearBufferData(GLenum Target,GLenum InternalFormat,GLenum Format,GLenum Type,const uint32 * Data)
```

Передаёт управление glClearBufferData с аргументами Target, InternalFormat, Format, Type, Data. Сам вызов записан как отдельная инструкция.

AST · строки 96–99

```
98 Вызывает glClearBufferData(Target, InternalFormat, Format, Type, Data)
```

<a id="sym-1507329"></a>

## FOpenGL4::ProcessQueryGLInt

Source/Runtime/OpenGLDrv/Private/OpenGL4.h, строка 101 · prototype

```
void FOpenGL4::ProcessQueryGLInt()
```

[Разбор связанной реализации](symbols-1508.md#sym-1507301)

<a id="sym-1507330"></a>

## FOpenGL4::ProcessExtensions

Source/Runtime/OpenGLDrv/Private/OpenGL4.h, строка 102 · prototype

```
void FOpenGL4::ProcessExtensions(const FString & ExtensionsString)
```

[Разбор связанной реализации](symbols-1508.md#sym-1507302)

<a id="sym-1507331"></a>

## FOpenGL4::GetMaxComputeUniformComponents

Source/Runtime/OpenGLDrv/Private/OpenGL4.h, строка 104 · function

```
GLint FOpenGL4::GetMaxComputeUniformComponents()
```

AST · строки 104–104

```
104 Вызывает check(MaxComputeUniformComponents != -1)
104 Возвращает MaxComputeUniformComponents
```

<a id="sym-1507332"></a>

## FOpenGL4::GetFirstComputeUAVUnit

Source/Runtime/OpenGLDrv/Private/OpenGL4.h, строка 106 · function

```
GLint FOpenGL4::GetFirstComputeUAVUnit()
```

AST · строки 106–106

```
106 Возвращает 0
```

<a id="sym-1507333"></a>

## FOpenGL4::GetMaxComputeUAVUnits

Source/Runtime/OpenGLDrv/Private/OpenGL4.h, строка 107 · function

```
GLint FOpenGL4::GetMaxComputeUAVUnits()
```

AST · строки 107–107

```
107 Вызывает check(MaxComputeUAVUnits != -1)
107 Возвращает MaxComputeUAVUnits
```

<a id="sym-1507334"></a>

## FOpenGL4::GetFirstVertexUAVUnit

Source/Runtime/OpenGLDrv/Private/OpenGL4.h, строка 108 · function

```
GLint FOpenGL4::GetFirstVertexUAVUnit()
```

AST · строки 108–108

```
108 Возвращает 0
```

<a id="sym-1507335"></a>

## FOpenGL4::GetFirstPixelUAVUnit

Source/Runtime/OpenGLDrv/Private/OpenGL4.h, строка 109 · function

```
GLint FOpenGL4::GetFirstPixelUAVUnit()
```

AST · строки 109–109

```
109 Возвращает 0
```

<a id="sym-1507336"></a>

## FOpenGL4::GetMaxPixelUAVUnits

Source/Runtime/OpenGLDrv/Private/OpenGL4.h, строка 110 · function

```
GLint FOpenGL4::GetMaxPixelUAVUnits()
```

AST · строки 110–110

```
110 Вызывает check(MaxPixelUAVUnits != -1)
110 Возвращает MaxPixelUAVUnits
```

<a id="sym-1507337"></a>

## FOpenGL4::GetMaxCombinedUAVUnits

Source/Runtime/OpenGLDrv/Private/OpenGL4.h, строка 111 · function

```
GLint FOpenGL4::GetMaxCombinedUAVUnits()
```

AST · строки 111–111

```
111 Возвращает MaxCombinedUAVUnits
```

<a id="sym-1507338"></a>

## FOpenGL4::GetVideoMemorySize

Source/Runtime/OpenGLDrv/Private/OpenGL4.h, строка 113 · prototype

```
uint64 FOpenGL4::GetVideoMemorySize()
```

[Разбор связанной реализации](symbols-1508.md#sym-1507303)

<a id="sym-1507339"></a>

## FOpenGL4::GetReadHalfFloatPixelsEnum

Source/Runtime/OpenGLDrv/Private/OpenGL4.h, строка 115 · function

```
int32 FOpenGL4::GetReadHalfFloatPixelsEnum()
```

AST · строки 115–115

```
115 Возвращает GL_HALF_FLOAT
```

<a id="sym-1507340"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/OpenGLDrv/Private/OpenGLBase.h, строка 17 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogOpenGL,Log,VeryVerbose)
```

[Одноимённые определения макроса](macros.md#macro-328)

Комментарий исходника

```
OpenGL Logging.
```

<a id="sym-1507341"></a>

## FOpenGLBase::ProcessQueryGLInt

Source/Runtime/OpenGLDrv/Private/OpenGLBase.h, строка 64 · prototype

```
void FOpenGLBase::ProcessQueryGLInt()
```

[Разбор связанной реализации](symbols-1508.md#sym-1507636)

<a id="sym-1507342"></a>

## FOpenGLBase::ProcessExtensions

Source/Runtime/OpenGLDrv/Private/OpenGLBase.h, строка 65 · prototype

```
void FOpenGLBase::ProcessExtensions(const FString & ExtensionsString)
```

[Разбор связанной реализации](symbols-1508.md#sym-1507637)

<a id="sym-1507343"></a>

## FOpenGLBase::SetupDefaultGLContextState

Source/Runtime/OpenGLDrv/Private/OpenGLBase.h, строка 66 · function

```
void FOpenGLBase::SetupDefaultGLContextState(const FString & ExtensionsString)
```

Границы Ctags · строки 66–66

```
66 Пустое тело функции.
```

<a id="sym-1507344"></a>

## FOpenGLBase::SupportsUniformBuffers

Source/Runtime/OpenGLDrv/Private/OpenGLBase.h, строка 68 · function

```
bool FOpenGLBase::SupportsUniformBuffers()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 68–68

```
68 Возвращает true
```

<a id="sym-1507345"></a>

## FOpenGLBase::SupportsStructuredBuffers

Source/Runtime/OpenGLDrv/Private/OpenGLBase.h, строка 69 · function

```
bool FOpenGLBase::SupportsStructuredBuffers()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 69–69

```
69 Возвращает true
```

<a id="sym-1507346"></a>

## FOpenGLBase::SupportsTimestampQueries

Source/Runtime/OpenGLDrv/Private/OpenGLBase.h, строка 70 · function

```
bool FOpenGLBase::SupportsTimestampQueries()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 70–70

```
70 Возвращает true
```

<a id="sym-1507347"></a>

## FOpenGLBase::SupportsDisjointTimeQueries

Source/Runtime/OpenGLDrv/Private/OpenGLBase.h, строка 71 · function

```
bool FOpenGLBase::SupportsDisjointTimeQueries()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 71–71

```
71 Возвращает true
```

<a id="sym-1507348"></a>

## FOpenGLBase::SupportsExactOcclusionQueries

Source/Runtime/OpenGLDrv/Private/OpenGLBase.h, строка 72 · function

```
bool FOpenGLBase::SupportsExactOcclusionQueries()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 72–72

```
72 Возвращает true
```

<a id="sym-1507349"></a>

## FOpenGLBase::SupportsDepthStencilReadSurface

Source/Runtime/OpenGLDrv/Private/OpenGLBase.h, строка 73 · function

```
bool FOpenGLBase::SupportsDepthStencilReadSurface()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 73–73

```
73 Возвращает true
```

<a id="sym-1507350"></a>

## FOpenGLBase::SupportsFloatReadSurface

Source/Runtime/OpenGLDrv/Private/OpenGLBase.h, строка 74 · function

```
bool FOpenGLBase::SupportsFloatReadSurface()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 74–74

```
74 Возвращает true
```

<a id="sym-1507351"></a>

## FOpenGLBase::SupportsWideMRT

Source/Runtime/OpenGLDrv/Private/OpenGLBase.h, строка 75 · function

```
bool FOpenGLBase::SupportsWideMRT()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 75–75

```
75 Возвращает true
```

<a id="sym-1507352"></a>

## FOpenGLBase::SupportsPolygonMode

Source/Runtime/OpenGLDrv/Private/OpenGLBase.h, строка 76 · function

```
bool FOpenGLBase::SupportsPolygonMode()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 76–76

```
76 Возвращает true
```

<a id="sym-1507353"></a>

## FOpenGLBase::SupportsTexture3D

Source/Runtime/OpenGLDrv/Private/OpenGLBase.h, строка 77 · function

```
bool FOpenGLBase::SupportsTexture3D()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 77–77

```
77 Возвращает true
```

<a id="sym-1507354"></a>

## FOpenGLBase::SupportsMobileMultiView

Source/Runtime/OpenGLDrv/Private/OpenGLBase.h, строка 78 · function

```
bool FOpenGLBase::SupportsMobileMultiView()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 78–78

```
78 Возвращает false
```

<a id="sym-1507355"></a>

## FOpenGLBase::SupportsImageExternal

Source/Runtime/OpenGLDrv/Private/OpenGLBase.h, строка 79 · function

```
bool FOpenGLBase::SupportsImageExternal()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 79–79

```
79 Возвращает false
```

<a id="sym-1507356"></a>

## FOpenGLBase::SupportsTextureLODBias

Source/Runtime/OpenGLDrv/Private/OpenGLBase.h, строка 80 · function

```
bool FOpenGLBase::SupportsTextureLODBias()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 80–80

```
80 Возвращает true
```

<a id="sym-1507357"></a>

## FOpenGLBase::SupportsTextureCompare

Source/Runtime/OpenGLDrv/Private/OpenGLBase.h, строка 81 · function

```
bool FOpenGLBase::SupportsTextureCompare()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 81–81

```
81 Возвращает true
```

<a id="sym-1507358"></a>

## FOpenGLBase::SupportsDrawIndexOffset

Source/Runtime/OpenGLDrv/Private/OpenGLBase.h, строка 82 · function

```
bool FOpenGLBase::SupportsDrawIndexOffset()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 82–82

```
82 Возвращает true
```

<a id="sym-1507359"></a>

## FOpenGLBase::SupportsDiscardFrameBuffer

Source/Runtime/OpenGLDrv/Private/OpenGLBase.h, строка 83 · function

```
bool FOpenGLBase::SupportsDiscardFrameBuffer()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 83–83

```
83 Возвращает false
```

<a id="sym-1507360"></a>

## FOpenGLBase::SupportsIndexedExtensions

Source/Runtime/OpenGLDrv/Private/OpenGLBase.h, строка 84 · function

```
bool FOpenGLBase::SupportsIndexedExtensions()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 84–84

```
84 Возвращает true
```

<a id="sym-1507361"></a>

## FOpenGLBase::SupportsColorBufferFloat

Source/Runtime/OpenGLDrv/Private/OpenGLBase.h, строка 85 · function

```
bool FOpenGLBase::SupportsColorBufferFloat()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 85–85

```
85 Возвращает true
```

<a id="sym-1507362"></a>

## FOpenGLBase::SupportsColorBufferHalfFloat

Source/Runtime/OpenGLDrv/Private/OpenGLBase.h, строка 86 · function

```
bool FOpenGLBase::SupportsColorBufferHalfFloat()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 86–86

```
86 Возвращает true
```

<a id="sym-1507363"></a>

## FOpenGLBase::SupportsVolumeTextureRendering

Source/Runtime/OpenGLDrv/Private/OpenGLBase.h, строка 87 · function

```
bool FOpenGLBase::SupportsVolumeTextureRendering()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 87–87

```
87 Возвращает false
```

<a id="sym-1507364"></a>

## FOpenGLBase::SupportsShaderFramebufferFetch

Source/Runtime/OpenGLDrv/Private/OpenGLBase.h, строка 88 · function

```
bool FOpenGLBase::SupportsShaderFramebufferFetch()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 88–88

```
88 Возвращает false
```

<a id="sym-1507365"></a>

## FOpenGLBase::SupportsShaderFramebufferFetchProgrammableBlending

Source/Runtime/OpenGLDrv/Private/OpenGLBase.h, строка 89 · function

```
bool FOpenGLBase::SupportsShaderFramebufferFetchProgrammableBlending()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 89–89

```
89 Возвращает false
```

<a id="sym-1507366"></a>

## FOpenGLBase::SupportsShaderMRTFramebufferFetch

Source/Runtime/OpenGLDrv/Private/OpenGLBase.h, строка 90 · function

```
bool FOpenGLBase::SupportsShaderMRTFramebufferFetch()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 90–90

```
90 Возвращает false
```

<a id="sym-1507367"></a>

## FOpenGLBase::SupportsShaderDepthStencilFetch

Source/Runtime/OpenGLDrv/Private/OpenGLBase.h, строка 91 · function

```
bool FOpenGLBase::SupportsShaderDepthStencilFetch()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 91–91

```
91 Возвращает false
```

<a id="sym-1507368"></a>

## FOpenGLBase::SupportsPixelLocalStorage

Source/Runtime/OpenGLDrv/Private/OpenGLBase.h, строка 92 · function

```
bool FOpenGLBase::SupportsPixelLocalStorage()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 92–92

```
92 Возвращает false
```

<a id="sym-1507369"></a>

## FOpenGLBase::SupportsVertexArrayBGRA

Source/Runtime/OpenGLDrv/Private/OpenGLBase.h, строка 93 · function

```
bool FOpenGLBase::SupportsVertexArrayBGRA()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 93–93

```
93 Возвращает true
```

<a id="sym-1507370"></a>

## FOpenGLBase::SupportsBGRA8888

Source/Runtime/OpenGLDrv/Private/OpenGLBase.h, строка 94 · function

```
bool FOpenGLBase::SupportsBGRA8888()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 94–94

```
94 Возвращает true
```

<a id="sym-1507371"></a>

## FOpenGLBase::SupportsDXT

Source/Runtime/OpenGLDrv/Private/OpenGLBase.h, строка 95 · function

```
bool FOpenGLBase::SupportsDXT()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 95–95

```
95 Возвращает true
```

<a id="sym-1507372"></a>

## FOpenGLBase::SupportsASTC

Source/Runtime/OpenGLDrv/Private/OpenGLBase.h, строка 96 · function

```
bool FOpenGLBase::SupportsASTC()
```

AST · строки 96–96

```
96 Возвращает bSupportsASTC
```

<a id="sym-1507373"></a>

## FOpenGLBase::SupportsASTCHDR

Source/Runtime/OpenGLDrv/Private/OpenGLBase.h, строка 97 · function

```
bool FOpenGLBase::SupportsASTCHDR()
```

AST · строки 97–97

```
97 Возвращает bSupportsASTCHDR
```

<a id="sym-1507374"></a>

## FOpenGLBase::SupportsETC2

Source/Runtime/OpenGLDrv/Private/OpenGLBase.h, строка 98 · function

```
bool FOpenGLBase::SupportsETC2()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 98–98

```
98 Возвращает false
```

<a id="sym-1507375"></a>

## FOpenGLBase::SupportsFramebufferSRGBEnable

Source/Runtime/OpenGLDrv/Private/OpenGLBase.h, строка 99 · function

```
bool FOpenGLBase::SupportsFramebufferSRGBEnable()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 99–99

```
99 Возвращает true
```

<a id="sym-1507376"></a>

## FOpenGLBase::SupportsFastBufferData

Source/Runtime/OpenGLDrv/Private/OpenGLBase.h, строка 100 · function

```
bool FOpenGLBase::SupportsFastBufferData()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 100–100

```
100 Возвращает true
```

<a id="sym-1507377"></a>

## FOpenGLBase::SupportsTextureFilterAnisotropic

Source/Runtime/OpenGLDrv/Private/OpenGLBase.h, строка 101 · function

```
bool FOpenGLBase::SupportsTextureFilterAnisotropic()
```

AST · строки 101–101

```
101 Возвращает bSupportsTextureFilterAnisotropic
```

<a id="sym-1507378"></a>

## FOpenGLBase::SupportsSeparateAlphaBlend

Source/Runtime/OpenGLDrv/Private/OpenGLBase.h, строка 102 · function

```
bool FOpenGLBase::SupportsSeparateAlphaBlend()
```

AST · строки 102–102

```
102 Возвращает bSupportsDrawBuffersBlend
```

<a id="sym-1507379"></a>

## FOpenGLBase::EnableSupportsClipControl

Source/Runtime/OpenGLDrv/Private/OpenGLBase.h, строка 103 · function

```
void FOpenGLBase::EnableSupportsClipControl()
```

Выполняет присваивание bSupportsClipControl из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 103–103

```
103 Записывает в bSupportsClipControl значение true
```

<a id="sym-1507380"></a>

## FOpenGLBase::SupportsClipControl

Source/Runtime/OpenGLDrv/Private/OpenGLBase.h, строка 104 · function

```
bool FOpenGLBase::SupportsClipControl()
```

AST · строки 104–104

```
104 Возвращает bSupportsClipControl
```

<a id="sym-1507381"></a>

## FOpenGLBase::SupportsSeamlessCubeMap

Source/Runtime/OpenGLDrv/Private/OpenGLBase.h, строка 105 · function

```
bool FOpenGLBase::SupportsSeamlessCubeMap()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 105–105

```
105 Возвращает false
```

<a id="sym-1507382"></a>

## FOpenGLBase::SupportsDrawIndirect

Source/Runtime/OpenGLDrv/Private/OpenGLBase.h, строка 106 · function

```
bool FOpenGLBase::SupportsDrawIndirect()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 106–106

```
106 Возвращает false
```

<a id="sym-1507383"></a>

## FOpenGLBase::SupportsBufferStorage

Source/Runtime/OpenGLDrv/Private/OpenGLBase.h, строка 107 · function

```
bool FOpenGLBase::SupportsBufferStorage()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 107–107

```
107 Возвращает false
```

<a id="sym-1507384"></a>

## FOpenGLBase::SupportsDepthBoundsTest

Source/Runtime/OpenGLDrv/Private/OpenGLBase.h, строка 108 · function

```
bool FOpenGLBase::SupportsDepthBoundsTest()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 108–108

```
108 Возвращает false
```

<a id="sym-1507385"></a>

## FOpenGLBase::SupportsTextureRange

Source/Runtime/OpenGLDrv/Private/OpenGLBase.h, строка 109 · function

```
bool FOpenGLBase::SupportsTextureRange()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 109–109

```
109 Возвращает false
```

<a id="sym-1507386"></a>

## FOpenGLBase::HasHardwareHiddenSurfaceRemoval

Source/Runtime/OpenGLDrv/Private/OpenGLBase.h, строка 110 · function

```
bool FOpenGLBase::HasHardwareHiddenSurfaceRemoval()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 110–110

```
110 Возвращает false
```

<a id="sym-1507387"></a>

## FOpenGLBase::AmdWorkaround

Source/Runtime/OpenGLDrv/Private/OpenGLBase.h, строка 111 · function

```
bool FOpenGLBase::AmdWorkaround()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 111–111

```
111 Возвращает false
```

<a id="sym-1507388"></a>

## FOpenGLBase::SupportsProgramBinary

Source/Runtime/OpenGLDrv/Private/OpenGLBase.h, строка 112 · function

```
bool FOpenGLBase::SupportsProgramBinary()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 112–112

```
112 Возвращает false
```

<a id="sym-1507389"></a>

## FOpenGLBase::SupportsDepthClamp

Source/Runtime/OpenGLDrv/Private/OpenGLBase.h, строка 113 · function

```
bool FOpenGLBase::SupportsDepthClamp()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 113–113

```
113 Возвращает true
```

<a id="sym-1507390"></a>

## FOpenGLBase::SupportsASTCDecodeMode

Source/Runtime/OpenGLDrv/Private/OpenGLBase.h, строка 115 · function

```
bool FOpenGLBase::SupportsASTCDecodeMode()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 115–115

```
115 Возвращает false
```

<a id="sym-1507391"></a>

## FOpenGLBase::GetDepthFormat

Source/Runtime/OpenGLDrv/Private/OpenGLBase.h, строка 117 · function

```
GLenum FOpenGLBase::GetDepthFormat()
```

AST · строки 117–117

```
117 Возвращает GL_DEPTH_COMPONENT16
```

<a id="sym-1507392"></a>

## FOpenGLBase::GetShadowDepthFormat

Source/Runtime/OpenGLDrv/Private/OpenGLBase.h, строка 118 · function

```
GLenum FOpenGLBase::GetShadowDepthFormat()
```

AST · строки 118–118

```
118 Возвращает GL_DEPTH_COMPONENT16
```

<a id="sym-1507393"></a>

## FOpenGLBase::GetMaxTextureImageUnits

Source/Runtime/OpenGLDrv/Private/OpenGLBase.h, строка 120 · function

```
GLint FOpenGLBase::GetMaxTextureImageUnits()
```

AST · строки 120–120

```
120 Вызывает check(MaxTextureImageUnits != -1)
120 Возвращает MaxTextureImageUnits
```

<a id="sym-1507394"></a>

## FOpenGLBase::GetMaxVertexTextureImageUnits

Source/Runtime/OpenGLDrv/Private/OpenGLBase.h, строка 121 · function

```
GLint FOpenGLBase::GetMaxVertexTextureImageUnits()
```

AST · строки 121–121

```
121 Вызывает check(MaxVertexTextureImageUnits != -1)
121 Возвращает MaxVertexTextureImageUnits
```

<a id="sym-1507395"></a>

## FOpenGLBase::GetMaxGeometryTextureImageUnits

Source/Runtime/OpenGLDrv/Private/OpenGLBase.h, строка 122 · function

```
GLint FOpenGLBase::GetMaxGeometryTextureImageUnits()
```

AST · строки 122–122

```
122 Вызывает check(MaxGeometryTextureImageUnits != -1)
122 Возвращает MaxGeometryTextureImageUnits
```

<a id="sym-1507396"></a>

## FOpenGLBase::GetMaxComputeTextureImageUnits

Source/Runtime/OpenGLDrv/Private/OpenGLBase.h, строка 123 · function

```
GLint FOpenGLBase::GetMaxComputeTextureImageUnits()
```

AST · строки 123–123

```
123 Вызывает check(MaxComputeTextureImageUnits != -1)
123 Возвращает MaxComputeTextureImageUnits
```

<a id="sym-1507397"></a>

## FOpenGLBase::GetMaxCombinedTextureImageUnits

Source/Runtime/OpenGLDrv/Private/OpenGLBase.h, строка 124 · function

```
GLint FOpenGLBase::GetMaxCombinedTextureImageUnits()
```

AST · строки 124–124

```
124 Вызывает check(MaxCombinedTextureImageUnits != -1)
124 Возвращает MaxCombinedTextureImageUnits
```

<a id="sym-1507398"></a>

## FOpenGLBase::GetTextureBufferAlignment

Source/Runtime/OpenGLDrv/Private/OpenGLBase.h, строка 125 · function

```
GLint FOpenGLBase::GetTextureBufferAlignment()
```

AST · строки 125–125

```
125 Возвращает TextureBufferAlignment
```

<a id="sym-1507399"></a>

## FOpenGLBase::GetFirstPixelTextureUnit

Source/Runtime/OpenGLDrv/Private/OpenGLBase.h, строка 129 · function

```
GLint FOpenGLBase::GetFirstPixelTextureUnit()
```

AST · строки 129–129

```
129 Возвращает 0
```

<a id="sym-1507400"></a>

## FOpenGLBase::GetFirstVertexTextureUnit

Source/Runtime/OpenGLDrv/Private/OpenGLBase.h, строка 130 · function

```
GLint FOpenGLBase::GetFirstVertexTextureUnit()
```

AST · строки 130–130

```
130 Возвращает GetFirstPixelTextureUnit() + GetMaxTextureImageUnits()
```

<a id="sym-1507401"></a>

## FOpenGLBase::GetFirstGeometryTextureUnit

Source/Runtime/OpenGLDrv/Private/OpenGLBase.h, строка 131 · function

```
GLint FOpenGLBase::GetFirstGeometryTextureUnit()
```

AST · строки 131–131

```
131 Возвращает GetFirstVertexTextureUnit() + GetMaxVertexTextureImageUnits()
```

<a id="sym-1507402"></a>

## FOpenGLBase::GetFirstComputeTextureUnit

Source/Runtime/OpenGLDrv/Private/OpenGLBase.h, строка 133 · function

```
GLint FOpenGLBase::GetFirstComputeTextureUnit()
```

AST · строки 133–133

```
133 Возвращает 0
```

<a id="sym-1507403"></a>

## FOpenGLBase::GetFirstComputeUAVUnit

Source/Runtime/OpenGLDrv/Private/OpenGLBase.h, строка 136 · function

```
GLint FOpenGLBase::GetFirstComputeUAVUnit()
```

AST · строки 136–136

```
136 Возвращает 0
```

<a id="sym-1507404"></a>

## FOpenGLBase::GetMaxComputeUAVUnits

Source/Runtime/OpenGLDrv/Private/OpenGLBase.h, строка 137 · function

```
GLint FOpenGLBase::GetMaxComputeUAVUnits()
```

AST · строки 137–137

```
137 Возвращает 0
```

<a id="sym-1507405"></a>

## FOpenGLBase::GetFirstVertexUAVUnit

Source/Runtime/OpenGLDrv/Private/OpenGLBase.h, строка 138 · function

```
GLint FOpenGLBase::GetFirstVertexUAVUnit()
```

AST · строки 138–138

```
138 Возвращает 0
```

<a id="sym-1507406"></a>

## FOpenGLBase::GetFirstPixelUAVUnit

Source/Runtime/OpenGLDrv/Private/OpenGLBase.h, строка 139 · function

```
GLint FOpenGLBase::GetFirstPixelUAVUnit()
```

AST · строки 139–139

```
139 Возвращает 0
```

<a id="sym-1507407"></a>

## FOpenGLBase::GetMaxPixelUAVUnits

Source/Runtime/OpenGLDrv/Private/OpenGLBase.h, строка 140 · function

```
GLint FOpenGLBase::GetMaxPixelUAVUnits()
```

AST · строки 140–140

```
140 Возвращает 0
```

<a id="sym-1507408"></a>

## FOpenGLBase::GetMaxCombinedUAVUnits

Source/Runtime/OpenGLDrv/Private/OpenGLBase.h, строка 141 · function

```
GLint FOpenGLBase::GetMaxCombinedUAVUnits()
```

AST · строки 141–141

```
141 Возвращает 0
```

<a id="sym-1507409"></a>

## FOpenGLBase::GetMaxVaryingVectors

Source/Runtime/OpenGLDrv/Private/OpenGLBase.h, строка 143 · function

```
GLint FOpenGLBase::GetMaxVaryingVectors()
```

AST · строки 143–143

```
143 Вызывает check(MaxVaryingVectors != -1)
143 Возвращает MaxVaryingVectors
```

<a id="sym-1507410"></a>

## FOpenGLBase::GetMaxPixelUniformComponents

Source/Runtime/OpenGLDrv/Private/OpenGLBase.h, строка 144 · function

```
GLint FOpenGLBase::GetMaxPixelUniformComponents()
```

AST · строки 144–144

```
144 Вызывает check(MaxPixelUniformComponents != -1)
144 Возвращает MaxPixelUniformComponents
```

<a id="sym-1507411"></a>

## FOpenGLBase::GetMaxVertexUniformComponents

Source/Runtime/OpenGLDrv/Private/OpenGLBase.h, строка 145 · function

```
GLint FOpenGLBase::GetMaxVertexUniformComponents()
```

AST · строки 145–145

```
145 Вызывает check(MaxVertexUniformComponents != -1)
145 Возвращает MaxVertexUniformComponents
```

<a id="sym-1507412"></a>

## FOpenGLBase::GetMaxGeometryUniformComponents

Source/Runtime/OpenGLDrv/Private/OpenGLBase.h, строка 146 · function

```
GLint FOpenGLBase::GetMaxGeometryUniformComponents()
```

AST · строки 146–146

```
146 Вызывает check(MaxGeometryUniformComponents != -1)
146 Возвращает MaxGeometryUniformComponents
```

<a id="sym-1507413"></a>

## FOpenGLBase::GetMaxComputeUniformComponents

Source/Runtime/OpenGLDrv/Private/OpenGLBase.h, строка 147 · function

```
GLint FOpenGLBase::GetMaxComputeUniformComponents()
```

AST · строки 147–147

```
147 Возвращает 0
```

<a id="sym-1507414"></a>

## FOpenGLBase::GetVideoMemorySize

Source/Runtime/OpenGLDrv/Private/OpenGLBase.h, строка 149 · function

```
uint64 FOpenGLBase::GetVideoMemorySize()
```

AST · строки 149–149

```
149 Возвращает 0
```

<a id="sym-1507415"></a>

## FOpenGLBase::IsDebugContent

Source/Runtime/OpenGLDrv/Private/OpenGLBase.h, строка 151 · function

```
bool FOpenGLBase::IsDebugContent()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 151–151

```
151 Возвращает false
```

<a id="sym-1507416"></a>

## FOpenGLBase::InitDebugContext

Source/Runtime/OpenGLDrv/Private/OpenGLBase.h, строка 152 · function

```
void FOpenGLBase::InitDebugContext()
```

AST · строки 152–152

```
152 Пустое тело функции.
```

<a id="sym-1507417"></a>

## FOpenGLBase::GetReadHalfFloatPixelsEnum

Source/Runtime/OpenGLDrv/Private/OpenGLBase.h, строка 154 · function

```
int32 FOpenGLBase::GetReadHalfFloatPixelsEnum()
```

Границы Ctags · строки 154–156

```
156 Возвращает 0
```

<a id="sym-1507418"></a>

## FOpenGLBase::QueryTimestampCounter

Source/Runtime/OpenGLDrv/Private/OpenGLBase.h, строка 159 · function

```
void FOpenGLBase::QueryTimestampCounter(GLuint QueryID)
```

Передаёт управление glFramebufferTexture2D с аргументами Target, Attachment, TexTarget, Texture, Level. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 159–199

```
198 Вызывает glFramebufferTexture2D(Target, Attachment, TexTarget, Texture, Level)
```

<a id="sym-1507419"></a>

## FOpenGLBase::FramebufferTexture2DMultisample

Source/Runtime/OpenGLDrv/Private/OpenGLBase.h, строка 200 · function

```
void FOpenGLBase::FramebufferTexture2DMultisample(GLenum Target,GLenum Attachment,GLenum TexTarget,GLuint Texture,GLint Level,GLint NumSamples)
```

Передаёт управление glFramebufferRenderbuffer с аргументами Target, Attachment, RenderBufferTarget, RenderBuffer. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 200–206

```
205 Вызывает glFramebufferRenderbuffer(Target, Attachment, RenderBufferTarget, RenderBuffer)
```

<a id="sym-1507420"></a>

## FOpenGLBase::FramebufferTextureMultiviewOVR

Source/Runtime/OpenGLDrv/Private/OpenGLBase.h, строка 207 · function

```
void FOpenGLBase::FramebufferTextureMultiviewOVR(GLenum Target,GLenum Attachment,GLuint Texture,GLint Level,GLint BaseViewIndex,GLsizei NumViews)
```

Передаёт управление glAttachShader с аргументами Pipeline, Program. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 207–283

```
283 Вызывает glAttachShader(Pipeline, Program)
```

<a id="sym-1507421"></a>

## FOpenGLBase::BindProgramPipeline

Source/Runtime/OpenGLDrv/Private/OpenGLBase.h, строка 284 · function

```
void FOpenGLBase::BindProgramPipeline(GLuint Pipeline)
```

Передаёт управление glUseProgram с аргументами Pipeline. Сам вызов записан как отдельная инструкция.

AST · строки 284–284

```
284 Вызывает glUseProgram(Pipeline)
```

<a id="sym-1507422"></a>

## FOpenGLBase::DeleteShader

Source/Runtime/OpenGLDrv/Private/OpenGLBase.h, строка 285 · function

```
void FOpenGLBase::DeleteShader(GLuint Program)
```

Передаёт управление glDeleteShader с аргументами Program. Сам вызов записан как отдельная инструкция.

AST · строки 285–285

```
285 Вызывает glDeleteShader(Program)
```

<a id="sym-1507423"></a>

## FOpenGLBase::DeleteProgramPipelines

Source/Runtime/OpenGLDrv/Private/OpenGLBase.h, строка 286 · function

```
void FOpenGLBase::DeleteProgramPipelines(GLsizei Number,const GLuint * Pipelines)
```

AST · строки 286–286

```
286 Цикл — for(GLsizei i = 0; i < Number; i++)
286   Вызывает glDeleteProgram(Pipelines[i])
```

<a id="sym-1507424"></a>

## FOpenGLBase::GenProgramPipelines

Source/Runtime/OpenGLDrv/Private/OpenGLBase.h, строка 287 · function

```
void FOpenGLBase::GenProgramPipelines(GLsizei Number,GLuint * Pipelines)
```

AST · строки 287–287

```
287 Вызывает check(Pipelines)
287 Цикл — for(GLsizei i = 0; i < Number; i++)
287   Записывает в Pipelines[i] значение glCreateProgram()
```

<a id="sym-1507425"></a>

## FOpenGLBase::ProgramUniform1i

Source/Runtime/OpenGLDrv/Private/OpenGLBase.h, строка 288 · function

```
void FOpenGLBase::ProgramUniform1i(GLuint Program,GLint Location,GLint V0)
```

Передаёт управление glUniform1i с аргументами  Location, V0 . Сам вызов записан как отдельная инструкция.

AST · строки 288–288

```
288 Вызывает glUniform1i( Location, V0 )
```

<a id="sym-1507426"></a>

## FOpenGLBase::ProgramUniform4iv

Source/Runtime/OpenGLDrv/Private/OpenGLBase.h, строка 289 · function

```
void FOpenGLBase::ProgramUniform4iv(GLuint Program,GLint Location,GLsizei Count,const GLint * Value)
```

Передаёт управление glUniform4iv с аргументами Location, Count, Value. Сам вызов записан как отдельная инструкция.

AST · строки 289–289

```
289 Вызывает glUniform4iv(Location, Count, Value)
```

<a id="sym-1507427"></a>

## FOpenGLBase::ProgramUniform4fv

Source/Runtime/OpenGLDrv/Private/OpenGLBase.h, строка 290 · function

```
void FOpenGLBase::ProgramUniform4fv(GLuint Program,GLint Location,GLsizei Count,const GLfloat * Value)
```

Передаёт управление glUniform4fv с аргументами Location, Count, Value. Сам вызов записан как отдельная инструкция.

AST · строки 290–290

```
290 Вызывает glUniform4fv(Location, Count, Value)
```

<a id="sym-1507428"></a>

## FOpenGLBase::ProgramUniform4uiv

Source/Runtime/OpenGLDrv/Private/OpenGLBase.h, строка 291 · function

```
void FOpenGLBase::ProgramUniform4uiv(GLuint Program,GLint Location,GLsizei Count,const GLuint * Value)
```

Границы Ctags · строки 291–320

```
313 Ветка препроцессора — #if UE_BUILD_DEBUG || UE_BUILD_DEVELOPMENT
314   Объявляет — GLenum CompleteResult = glCheckFramebufferStatus(GL_FRAMEBUFFER);
315   Если (CompleteResult != GL_FRAMEBUFFER_COMPLETE)
317     Вызывает UE_LOGF(LogOpenGL, Fatal,"Framebuffer not complete. Status = 0x%x", CompleteResult)
```

<a id="sym-1507429"></a>

## FOpenGLBase::BufferSubData

Source/Runtime/OpenGLDrv/Private/OpenGLBase.h, строка 322 · function

```
void FOpenGLBase::BufferSubData(GLenum Target,GLintptr Offset,GLsizeiptr Size,const GLvoid * Data)
```

Передаёт управление glBufferSubData с аргументами Target, Offset, Size, Data. Сам вызов записан как отдельная инструкция.

AST · строки 322–322

```
322 Вызывает glBufferSubData(Target, Offset, Size, Data)
```

<a id="sym-1507430"></a>

## FOpenGLBase::DeleteBuffers

Source/Runtime/OpenGLDrv/Private/OpenGLBase.h, строка 323 · function

```
void FOpenGLBase::DeleteBuffers(GLsizei Number,const GLuint * Buffers)
```

Передаёт управление glDeleteBuffers с аргументами Number, Buffers. Сам вызов записан как отдельная инструкция.

AST · строки 323–323

```
323 Вызывает glDeleteBuffers(Number, Buffers)
```

<a id="sym-1507431"></a>

## FOpenGLBase::DeleteTextures

Source/Runtime/OpenGLDrv/Private/OpenGLBase.h, строка 324 · function

```
void FOpenGLBase::DeleteTextures(GLsizei Number,const GLuint * Textures)
```

Передаёт управление glDeleteTextures с аргументами Number, Textures. Сам вызов записан как отдельная инструкция.

AST · строки 324–324

```
324 Вызывает glDeleteTextures(Number, Textures)
```

<a id="sym-1507432"></a>

## FOpenGLBase::Flush

Source/Runtime/OpenGLDrv/Private/OpenGLBase.h, строка 325 · function

```
void FOpenGLBase::Flush()
```

Передаёт управление glFlush без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 325–325

```
325 Вызывает glFlush()
```

<a id="sym-1507433"></a>

## FOpenGLBase::CreateShader

Source/Runtime/OpenGLDrv/Private/OpenGLBase.h, строка 326 · function

```
GLuint FOpenGLBase::CreateShader(GLenum Type)
```

Возвращает результат glCreateShader с аргументами Type. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 326–326

```
326 Возвращает glCreateShader(Type)
```

<a id="sym-1507434"></a>

## FOpenGLBase::CreateProgram

Source/Runtime/OpenGLDrv/Private/OpenGLBase.h, строка 327 · function

```
GLuint FOpenGLBase::CreateProgram()
```

Возвращает результат glCreateProgram без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 327–327

```
327 Возвращает glCreateProgram()
```

<a id="sym-1507435"></a>

## FOpenGLBase::TimerQueryDisjoint

Source/Runtime/OpenGLDrv/Private/OpenGLBase.h, строка 328 · function

```
bool FOpenGLBase::TimerQueryDisjoint()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 328–328

```
328 Возвращает false
```

<a id="sym-1507436"></a>

## FOpenGLBase::DiscardFrameBufferToResize

Source/Runtime/OpenGLDrv/Private/OpenGLBase.h, строка 333 · function

```
bool FOpenGLBase::DiscardFrameBufferToResize()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 333–333

```
333 Возвращает true
```

<a id="sym-1507437"></a>

## FOpenGLBase::PE_GetCurrentOpenGLShaderDeviceCapabilities

Source/Runtime/OpenGLDrv/Private/OpenGLBase.h, строка 336 · prototype

```
void FOpenGLBase::PE_GetCurrentOpenGLShaderDeviceCapabilities(FOpenGLShaderDeviceCapabilities & Capabilities)
```

[Разбор связанной реализации](symbols-1508.md#sym-1507639)

Комментарий исходника

```
for platform extensions
```

<a id="sym-1507438"></a>

## UE::OpenGL::IsStoringCompressedBinaryPrograms

Source/Runtime/OpenGLDrv/Private/OpenGLBinaryProgramUtils.cpp, строка 21 · function

```
bool UE::OpenGL::IsStoringCompressedBinaryPrograms()
```

AST · строки 21–24

```
23 Возвращает CVarStoreCompressedBinaries.GetValueOnAnyThread() != 0
```

<a id="sym-1507439"></a>

## UE::OpenGL::UncompressCompressedBinaryProgram

Source/Runtime/OpenGLDrv/Private/OpenGLBinaryProgramUtils.cpp, строка 26 · function

```
bool UE::OpenGL::UncompressCompressedBinaryProgram(const TArrayView<const uint8> & CompressedProgramBinary,TArray<uint8> & UncompressedProgramBinaryOUT)
```

AST · строки 26–51

```
28 Если (ensure(CompressedProgramBinary.Num() > sizeof(FCompressedProgramBinaryHeader)))
30   Объявляет — FCompressedProgramBinaryHeader* Header = (FCompressedProgramBinaryHeader*)CompressedProgramBinary.GetData();
32   Если (Header->UncompressedSize == FCompressedProgramBinaryHeader::NotCompressed)
34     Объявляет — const uint32 ProgramSize = CompressedProgramBinary.Num() - sizeof(FCompressedProgramBinaryHeader);
35     Вызывает UncompressedProgramBinaryOUT.SetNumUninitialized(ProgramSize)
36     Вызывает FMemory::Memcpy(UncompressedProgramBinaryOUT.GetData(), CompressedProgramBinary.GetData() + sizeof(FCompressedProgramBinaryHeader), ProgramSize)
37     Возвращает true
39   Иначе
41     Вызывает UncompressedProgramBinaryOUT.AddUninitialized(Header->UncompressedSize)
43     Если (Header->UncompressedSize > 0 && FCompression::UncompressMemory(NAME_Zlib, UncompressedProgramBinaryOUT.GetData(), UncompressedProgramBinaryOUT.Num(), CompressedProgramBinary.GetData() + sizeof(FCompressedProgramBinaryHeader), CompressedProgramBinary.Num() - sizeof(FCompressedProgramBinaryHeader)))
46       Возвращает true
50 Возвращает false
```

<a id="sym-1507440"></a>

## UE::OpenGL::GetUncompressedProgramBinaryFromGLProgram

Source/Runtime/OpenGLDrv/Private/OpenGLBinaryProgramUtils.cpp, строка 53 · function

```
bool UE::OpenGL::GetUncompressedProgramBinaryFromGLProgram(GLuint Program,TArray<uint8> & ProgramBinaryOUT)
```

AST · строки 53–69

```
55 Вызывает VERIFY_GL_SCOPE()
56 Вызывает check(ProgramBinaryOUT.IsEmpty())
58 Объявляет — GLint BinaryLength = -1;
59 Вызывает glGetProgramiv(Program, GL_PROGRAM_BINARY_LENGTH, &BinaryLength)
60 Если (BinaryLength > 0)
62   Вызывает ProgramBinaryOUT.SetNumUninitialized(BinaryLength + sizeof(GLenum))
63   Объявляет — uint8* ProgramBinaryPtr = ProgramBinaryOUT.GetData();
65   Вызывает FOpenGL::GetProgramBinary(Program, BinaryLength, &BinaryLength, (GLenum*)ProgramBinaryPtr, ProgramBinaryPtr + sizeof(GLenum))
66   Возвращает true
68 Возвращает false
```

<a id="sym-1507441"></a>

## UE::OpenGL::CompressProgramBinary

Source/Runtime/OpenGLDrv/Private/OpenGLBinaryProgramUtils.cpp, строка 71 · function

```
void UE::OpenGL::CompressProgramBinary(const TArrayView<const uint8> & UncompressedProgramBinary,TArray<uint8> & ProgramBinaryOUT)
```

AST · строки 71–96

```
73 Вызывает check(IsStoringCompressedBinaryPrograms())
74 Вызывает check(ProgramBinaryOUT.IsEmpty())
76 Объявляет — int32 CompressedSize = FCompression::CompressMemoryBound(NAME_Zlib, UncompressedProgramBinary.Num());
77 Объявляет — uint32 CompressedHeaderSize = sizeof(FCompressedProgramBinaryHeader);
78 Вызывает ProgramBinaryOUT.AddUninitialized(CompressedSize + CompressedHeaderSize)
79 Объявляет — bool bSuccess = FCompression::CompressMemory(NAME_Zlib, ProgramBinaryOUT.GetData() + CompressedHeaderSize, CompressedSize, UncompressedProgramBinary.GetData(), UncompressedProgramBinary.Num());
80 Если (bSuccess)
82   Вызывает ProgramBinaryOUT.SetNum(CompressedSize + CompressedHeaderSize)
83   Вызывает ProgramBinaryOUT.Shrink()
84   Объявляет — FCompressedProgramBinaryHeader* Header = (FCompressedProgramBinaryHeader*)ProgramBinaryOUT.GetData();
85   Записывает в Header->UncompressedSize значение UncompressedProgramBinary.Num()
87 Иначе
90   Вызывает UE_LOGF(LogRHI, Log, "Storing binary program uncompressed (%d, %d, %d)", UncompressedProgramBinary.Num(), ProgramBinaryOUT.Num(), CompressedSize)
91   Вызывает ProgramBinaryOUT.SetNumUninitialized(UncompressedProgramBinary.Num() + CompressedHeaderSize)
92   Объявляет — FCompressedProgramBinaryHeader* Header = (FCompressedProgramBinaryHeader*)ProgramBinaryOUT.GetData();
93   Записывает в Header->UncompressedSize значение FCompressedProgramBinaryHeader::NotCompressed
94   Вызывает FMemory::Memcpy(ProgramBinaryOUT.GetData() + sizeof(FCompressedProgramBinaryHeader), UncompressedProgramBinary.GetData(), UncompressedProgramBinary.Num())
```

<a id="sym-1507442"></a>

## UE::OpenGL::GetCompressedProgramBinaryFromGLProgram

Source/Runtime/OpenGLDrv/Private/OpenGLBinaryProgramUtils.cpp, строка 98 · function

```
bool UE::OpenGL::GetCompressedProgramBinaryFromGLProgram(GLuint Program,TArray<uint8> & ProgramBinaryOUT)
```

AST · строки 98–108

```
101 Объявляет — TArray<uint8> UncompressedProgramBinary;
102 Если (GetUncompressedProgramBinaryFromGLProgram(Program, UncompressedProgramBinary))
104   Вызывает CompressProgramBinary(UncompressedProgramBinary, ProgramBinaryOUT)
105   Возвращает true
107 Возвращает false
```

<a id="sym-1507443"></a>

## UE::OpenGL::GetProgramBinaryFromGLProgram

Source/Runtime/OpenGLDrv/Private/OpenGLBinaryProgramUtils.cpp, строка 110 · function

```
FOpenGLProgramBinary UE::OpenGL::GetProgramBinaryFromGLProgram(GLuint Program)
```

AST · строки 110–122

```
112 Объявляет — TArray<uint8> ProgramBinaryData;
113 Если (IsStoringCompressedBinaryPrograms())
115   Вызывает GetCompressedProgramBinaryFromGLProgram(Program, ProgramBinaryData)
117 Иначе
119   Вызывает GetUncompressedProgramBinaryFromGLProgram(Program, ProgramBinaryData)
121 Возвращает FOpenGLProgramBinary(MoveTemp(ProgramBinaryData))
```

<a id="sym-1507444"></a>

## FOpenGLProgramBinary::FOpenGLProgramBinary

Source/Runtime/OpenGLDrv/Private/OpenGLBinaryProgramUtils.h, строка 13 · function

```
FOpenGLProgramBinary::FOpenGLProgramBinary()
```

AST · строки 13–13

```
13 Пустое тело функции.
```

<a id="sym-1507445"></a>

## FOpenGLProgramBinary::FOpenGLProgramBinary

Source/Runtime/OpenGLDrv/Private/OpenGLBinaryProgramUtils.h, строка 14 · function

```
FOpenGLProgramBinary::FOpenGLProgramBinary(TArray<uint8> && ProgramMemory)
```

AST · строки 14–19

```
14 Инициализирует — : OwnedData(MoveTemp(ProgramMemory)), DataView(OwnedData)
16 Вызывает INC_MEMORY_STAT_BY(STAT_OpenGLShaderLRUProgramMemory, DataView.Num())
17 Вызывает check(IsOwned())
18 Вызывает check(IsValid())
```

<a id="sym-1507446"></a>

## FOpenGLProgramBinary::FOpenGLProgramBinary

Source/Runtime/OpenGLDrv/Private/OpenGLBinaryProgramUtils.h, строка 22 · function

```
FOpenGLProgramBinary::FOpenGLProgramBinary(TArrayView<const uint8> ProgramMemory)
```

AST · строки 22–27

```
22 Инициализирует — : DataView(ProgramMemory)
24 Вызывает INC_MEMORY_STAT_BY(STAT_OpenGLShaderLRUProgramMemoryMapped, DataView.Num())
25 Вызывает check(!IsOwned())
26 Вызывает check(IsValid())
```

<a id="sym-1507447"></a>

## FOpenGLProgramBinary::operator =

Source/Runtime/OpenGLDrv/Private/OpenGLBinaryProgramUtils.h, строка 29 · prototype

```
FOpenGLProgramBinary & FOpenGLProgramBinary::operator =(FOpenGLProgramBinary && rhs)
```

Явное объявление · строки 29–29

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1507448"></a>

## FOpenGLProgramBinary::FOpenGLProgramBinary

Source/Runtime/OpenGLDrv/Private/OpenGLBinaryProgramUtils.h, строка 31 · prototype

```
FOpenGLProgramBinary::FOpenGLProgramBinary(FOpenGLProgramBinary && Src)
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1507449"></a>

## FOpenGLProgramBinary::~FOpenGLProgramBinary

Source/Runtime/OpenGLDrv/Private/OpenGLBinaryProgramUtils.h, строка 33 · function

```
FOpenGLProgramBinary::~FOpenGLProgramBinary()
```

AST · строки 33–44

```
35 Если (IsOwned())
37   Вызывает DEC_MEMORY_STAT_BY(STAT_OpenGLShaderLRUProgramMemory, DataView.Num())
39 Иначе
42   Вызывает DEC_MEMORY_STAT_BY(STAT_OpenGLShaderLRUProgramMemoryMapped, DataView.Num())
```

<a id="sym-1507450"></a>

## FOpenGLProgramBinary::IsValid

Source/Runtime/OpenGLDrv/Private/OpenGLBinaryProgramUtils.h, строка 46 · function

```
bool FOpenGLProgramBinary::IsValid() const
```

AST · строки 46–46

```
46 Возвращает DataView.Num() > 0
```

<a id="sym-1507451"></a>

## FOpenGLProgramBinary::IsOwned

Source/Runtime/OpenGLDrv/Private/OpenGLBinaryProgramUtils.h, строка 47 · function

```
bool FOpenGLProgramBinary::IsOwned() const
```

AST · строки 47–47

```
47 Возвращает OwnedData.Num() > 0
```

<a id="sym-1507452"></a>

## FOpenGLProgramBinary::GetDataView

Source/Runtime/OpenGLDrv/Private/OpenGLBinaryProgramUtils.h, строка 48 · function

```
const TArrayView<const uint8> FOpenGLProgramBinary::GetDataView() const
```

AST · строки 48–48

```
48 Возвращает DataView
```

<a id="sym-1507453"></a>

## UE::OpenGL::IsStoringCompressedBinaryPrograms

Source/Runtime/OpenGLDrv/Private/OpenGLBinaryProgramUtils.h, строка 62 · prototype

```
bool UE::OpenGL::IsStoringCompressedBinaryPrograms()
```

[Разбор связанной реализации](symbols-1508.md#sym-1507438)

<a id="sym-1507454"></a>

## UE::OpenGL::GetProgramBinaryFromGLProgram

Source/Runtime/OpenGLDrv/Private/OpenGLBinaryProgramUtils.h, строка 70 · prototype

```
FOpenGLProgramBinary UE::OpenGL::GetProgramBinaryFromGLProgram(GLuint Program)
```

[Разбор связанной реализации](symbols-1508.md#sym-1507443)

<a id="sym-1507455"></a>

## UE::OpenGL::GetUncompressedProgramBinaryFromGLProgram

Source/Runtime/OpenGLDrv/Private/OpenGLBinaryProgramUtils.h, строка 71 · prototype

```
bool UE::OpenGL::GetUncompressedProgramBinaryFromGLProgram(GLuint Program,TArray<uint8> & ProgramBinaryOUT)
```

[Разбор связанной реализации](symbols-1508.md#sym-1507440)

<a id="sym-1507456"></a>

## UE::OpenGL::GetCompressedProgramBinaryFromGLProgram

Source/Runtime/OpenGLDrv/Private/OpenGLBinaryProgramUtils.h, строка 72 · prototype

```
bool UE::OpenGL::GetCompressedProgramBinaryFromGLProgram(GLuint Program,TArray<uint8> & ProgramBinaryOUT)
```

[Разбор связанной реализации](symbols-1508.md#sym-1507442)

<a id="sym-1507457"></a>

## UE::OpenGL::CompressProgramBinary

Source/Runtime/OpenGLDrv/Private/OpenGLBinaryProgramUtils.h, строка 73 · prototype

```
void UE::OpenGL::CompressProgramBinary(const TArrayView<const uint8> & UncompressedProgramBinary,TArray<uint8> & ProgramBinaryOUT)
```

[Разбор связанной реализации](symbols-1508.md#sym-1507441)

<a id="sym-1507458"></a>

## UE::OpenGL::UncompressCompressedBinaryProgram

Source/Runtime/OpenGLDrv/Private/OpenGLBinaryProgramUtils.h, строка 74 · prototype

```
bool UE::OpenGL::UncompressCompressedBinaryProgram(const TArrayView<const uint8> & CompressedProgramBinary,TArray<uint8> & UncompressedProgramBinaryOUT)
```

[Разбор связанной реализации](symbols-1508.md#sym-1507439)

<a id="sym-1507459"></a>

## GetAllocation

Source/Runtime/OpenGLDrv/Private/OpenGLBuffer.cpp, строка 57 · function

```
void * GetAllocation(void * Target,uint32 Size,uint32 Offset,uint32 Alignment=16)
```

AST · строки 57–133

```
59 Вызывает check(Alignment < MaxAlignment)
60 Вызывает check(Offset < MaxOffset)
61 Вызывает check(FMath::IsPowerOfTwo(Alignment))
63 Объявляет — uintptr_t AlignmentSubOne = Alignment - 1;
65 Если (FOpenGL::SupportsBufferStorage() && OpenGLConsoleVariables::bUseStagingBuffer)
67   Если (PoolVB == 0)
69     Вызывает FOpenGL::GenBuffers(1, &PoolVB)
70     Вызывает glBindBuffer(GL_COPY_READ_BUFFER, PoolVB)
71     Вызывает FOpenGL::BufferStorage(GL_COPY_READ_BUFFER, PerFrameMax * 4, NULL, GL_MAP_WRITE_BIT | GL_MAP_PERSISTENT_BIT | GL_MAP_COHERENT_BIT)
72     Записывает в PoolPointer значение (uint8*)FOpenGL::MapBufferRange(GL_COPY_READ_BUFFER, 0, PerFrameMax * 4, FOpenGL::EResourceLockMode::RLM_WriteOnlyPersistent)
74     Записывает в FreeSpace значение PerFrameMax * 4
76     Вызывает check(PoolPointer)
78   Вызывает check (PoolVB)
80   Объявляет — uintptr_t AllocHeadPtr = *reinterpret_cast<const uintptr_t*>(&PoolPointer) + OffsetVB;
81   Объявляет — uint32 AlignmentPadBytes = ((AllocHeadPtr + AlignmentSubOne) & (~AlignmentSubOne)) - AllocHeadPtr;
82   Объявляет — uint32 SizeWithAlignmentPad = Size + AlignmentPadBytes;
84   Если (SizeWithAlignmentPad > PerFrameMax - FrameBytes || SizeWithAlignmentPad > FreeSpace)
86     Возвращает nullptr
89   Если (SizeWithAlignmentPad > (PerFrameMax*4 - OffsetVB))
92     Объявляет — uint32 Leftover = PerFrameMax*4 - OffsetVB;
93     Объявляет — PoolAllocation* Alloc = new PoolAllocation;
94     Записывает в Alloc->BasePointer значение 0
95     Записывает в Alloc->Offset значение 0
96     Записывает в Alloc->AlignmentPadding значение 0
97     Записывает в Alloc->SizeWithoutPadding значение Leftover
98     Записывает в Alloc->FrameRetired значение GFrameNumberRenderThread
100     Вызывает AllocationList.Add(Alloc)
101     Записывает в OffsetVB значение 0
102     Обновляет FreeSpace операцией -= с Leftover
104     Записывает в AllocHeadPtr значение *reinterpret_cast<const uintptr_t*>(&PoolPointer) + OffsetVB
105     Записывает в AlignmentPadBytes значение ((AllocHeadPtr + AlignmentSubOne) & (~AlignmentSubOne)) - AllocHeadPtr
106     Записывает в SizeWithAlignmentPad значение Size + AlignmentPadBytes
110   Если (SizeWithAlignmentPad > FreeSpace)
112     Возвращает nullptr
115   Объявляет — PoolAllocation* Alloc = new PoolAllocation;
116   Записывает в Alloc->BasePointer значение PoolPointer + OffsetVB
117   Записывает в Alloc->Offset значение Offset
118   Записывает в Alloc->AlignmentPadding значение AlignmentPadBytes
119   Записывает в Alloc->SizeWithoutPadding значение Size
120   Записывает в Alloc->FrameRetired значение -1
122   Вызывает AllocationList.Add(Alloc)
123   Вызывает AllocationMap.Add(Target, Alloc)
124   Обновляет OffsetVB операцией += с SizeWithAlignmentPad
125   Обновляет FreeSpace операцией -= с SizeWithAlignmentPad
126   Обновляет FrameBytes операцией += с SizeWithAlignmentPad
128   Возвращает Alloc->BasePointer + Alloc->AlignmentPadding
132 Возвращает nullptr
```

<a id="sym-1507460"></a>

## RetireAllocation

Source/Runtime/OpenGLDrv/Private/OpenGLBuffer.cpp, строка 135 · function

```
bool RetireAllocation(FOpenGLBuffer * Target)
```

AST · строки 135–154

```
137 Если (FOpenGL::SupportsBufferStorage() && OpenGLConsoleVariables::bUseStagingBuffer)
139   Объявляет — PoolAllocation *Alloc = 0;
141   Если ( AllocationMap.RemoveAndCopyValue(Target, Alloc))
143     Вызывает check(Alloc)
144     Вызывает Target->Bind()
146     Вызывает FOpenGL::CopyBufferSubData(GL_COPY_READ_BUFFER, GL_ARRAY_BUFFER, (Alloc->BasePointer + Alloc->AlignmentPadding) - PoolPointer, Alloc->Offset, Alloc->SizeWithoutPadding)
148     Записывает в Alloc->FrameRetired значение GFrameNumberRenderThread
150     Возвращает true
153 Возвращает false
```

<a id="sym-1507461"></a>

## BeginFrame_VertexBufferCleanup

Source/Runtime/OpenGLDrv/Private/OpenGLBuffer.cpp, строка 156 · function

```
void BeginFrame_VertexBufferCleanup()
```

AST · строки 156–180

```
158 Если (GFrameNumberRenderThread < 3)
160   Завершает вызов без значения
163 Объявляет — int32 NumToRetire = 0;
164 Объявляет — int32 FrameToRecover = GFrameNumberRenderThread - 3;
166 Цикл с условием — while (NumToRetire < AllocationList.Num())
168   Объявляет — PoolAllocation *Alloc = AllocationList[NumToRetire];
169   Если (Alloc->FrameRetired < 0 || Alloc->FrameRetired > FrameToRecover)
171     Выходит из ближайшего цикла или switch — break;
173   Обновляет FreeSpace операцией += с (Alloc->SizeWithoutPadding + Alloc->AlignmentPadding)
174   Операция — delete Alloc
175   Операция — NumToRetire++
178 Вызывает AllocationList.RemoveAt(0,NumToRetire)
179 Записывает в FrameBytes значение 0
```

<a id="sym-1507462"></a>

## FOpenGLBufferBase::Bind

Source/Runtime/OpenGLDrv/Private/OpenGLBuffer.cpp, строка 182 · function

```
void FOpenGLBufferBase::Bind()
```

AST · строки 182–186

```
184 Вызывает VERIFY_GL_SCOPE()
185 Вызывает FOpenGLDynamicRHI::Get().CachedBindBuffer(Type, Resource)
```

<a id="sym-1507463"></a>

## FOpenGLBufferBase::OnBufferDeletion

Source/Runtime/OpenGLDrv/Private/OpenGLBuffer.cpp, строка 188 · function

```
void FOpenGLBufferBase::OnBufferDeletion()
```

AST · строки 188–191

```
190 Вызывает FOpenGLDynamicRHI::Get().OnBufferDeletion(Type, Resource)
```

<a id="sym-1507464"></a>

## GetNewBufferType

Source/Runtime/OpenGLDrv/Private/OpenGLBuffer.cpp, строка 193 · function

```
GLenum GetNewBufferType(const FRHIBufferCreateDesc & CreateDesc)
```

AST · строки 193–211

```
195 Объявляет — GLenum BufferType = 0;
197 Если (!CreateDesc.IsNull())
199   Записывает в BufferType значение GL_ARRAY_BUFFER
200   Если (EnumHasAnyFlags(CreateDesc.Usage, BUF_StructuredBuffer))
202     Записывает в BufferType значение GL_SHADER_STORAGE_BUFFER
204   Иначе
204     Если (EnumHasAnyFlags(CreateDesc.Usage, BUF_IndexBuffer))
206       Записывает в BufferType значение GL_ELEMENT_ARRAY_BUFFER
210 Возвращает BufferType
```

<a id="sym-1507465"></a>

## FOpenGLDynamicRHI::RHICreateBufferInitializer

Source/Runtime/OpenGLDrv/Private/OpenGLBuffer.cpp, строка 213 · function

```
FRHIBufferInitializer FOpenGLDynamicRHI::RHICreateBufferInitializer(FRHICommandListBase & RHICmdList,const FRHIBufferCreateDesc & CreateDesc)
```

AST · строки 213–263

```
215 Вызывает LLM_SCOPE_DYNAMIC_STAT_OBJECTPATH_FNAME(CreateDesc.OwnerName, ELLMTagSet::Assets)
216 Вызывает LLM_SCOPE_DYNAMIC_STAT_OBJECTPATH_FNAME(CreateDesc.GetTraceClassName(), ELLMTagSet::AssetClasses)
217 Вызывает UE_TRACE_METADATA_SCOPE_ASSET_FNAME(CreateDesc.DebugName, CreateDesc.GetTraceClassName(), CreateDesc.OwnerName)
219 Объявляет — const GLenum BufferType = GetNewBufferType(CreateDesc);
221 Если (CreateDesc.IsNull())
223   Объявляет — FOpenGLBuffer* Buffer = new FOpenGLBuffer(&RHICmdList, BufferType, CreateDesc, nullptr);
224   Возвращает UE::RHICore::FDefaultBufferInitializer(RHICmdList, Buffer)
227 Объявляет — const void* InitialData = nullptr;
228 Если (CreateDesc.InitAction == ERHIBufferInitAction::ResourceArray)
231   Записывает в InitialData значение CreateDesc.InitialData->GetResourceData()
234 Объявляет — FOpenGLBuffer* Buffer = new FOpenGLBuffer(&RHICmdList, BufferType, CreateDesc, InitialData);
236 Если (CreateDesc.InitialData)
239   Вызывает CreateDesc.InitialData->Discard()
242 Если (CreateDesc.InitAction == ERHIBufferInitAction::ResourceArray || CreateDesc.InitAction == ERHIBufferInitAction::Default)
244   Возвращает UE::RHICore::FDefaultBufferInitializer(RHICmdList, Buffer)
247 Если (CreateDesc.InitAction == ERHIBufferInitAction::Zeroed)
249   Объявляет — void* WritableData = RHICmdList.LockBuffer(Buffer, 0, CreateDesc.Size, RLM_WriteOnly);
250   Вызывает FMemory::Memzero(WritableData, CreateDesc.Size)
251   Вызывает RHICmdList.UnlockBuffer(Buffer)
253   Возвращает UE::RHICore::FDefaultBufferInitializer(RHICmdList, Buffer)
256 Если (CreateDesc.InitAction == ERHIBufferInitAction::Initializer)
259   Возвращает UE::RHICore::FLockBufferInitializer(RHICmdList, Buffer)
262 Возвращает UE::RHICore::HandleUnknownBufferInitializerInitAction(RHICmdList, CreateDesc)
```

<a id="sym-1507466"></a>

## FOpenGLDynamicRHI::LockBuffer_BottomOfPipe

Source/Runtime/OpenGLDrv/Private/OpenGLBuffer.cpp, строка 265 · function

```
void * FOpenGLDynamicRHI::LockBuffer_BottomOfPipe(FRHICommandListBase & RHICmdList,FRHIBuffer * BufferRHI,uint32 Offset,uint32 Size,EResourceLockMode LockMode)
```

AST · строки 265–283

```
267 Вызывает check(Size > 0)
269 Вызывает VERIFY_GL_SCOPE()
270 Объявляет — FOpenGLBuffer* Buffer = ResourceCast(BufferRHI);
271 Если (Buffer->IsDynamic() && LockMode == EResourceLockMode::RLM_WriteOnly)
273   Объявляет — void *Staging = GetAllocation(Buffer, Size, Offset);
274   Если (Staging)
276     Возвращает Staging
280 Объявляет — const bool bReadOnly = (LockMode == EResourceLockMode::RLM_ReadOnly);
281 Объявляет — const bool bDiscard = !bReadOnly;
282 Возвращает (void*)Buffer->Lock(Offset, Size, bReadOnly, bDiscard)
```

<a id="sym-1507467"></a>

## FOpenGLDynamicRHI::UnlockBuffer_BottomOfPipe

Source/Runtime/OpenGLDrv/Private/OpenGLBuffer.cpp, строка 285 · function

```
void FOpenGLDynamicRHI::UnlockBuffer_BottomOfPipe(FRHICommandListBase & RHICmdList,FRHIBuffer * BufferRHI)
```

AST · строки 285–293

```
287 Вызывает VERIFY_GL_SCOPE()
288 Объявляет — FOpenGLBuffer* Buffer = ResourceCast(BufferRHI);
289 Если (!RetireAllocation(Buffer))
291   Вызывает Buffer->Unlock()
```

<a id="sym-1507468"></a>

## FOpenGLDynamicRHI::RHICopyBufferRegion

Source/Runtime/OpenGLDrv/Private/OpenGLBuffer.cpp, строка 295 · function

```
void FOpenGLDynamicRHI::RHICopyBufferRegion(FRHIBuffer * DestBufferRHI,uint64 DstOffset,FRHIBuffer * SourceBufferRHI,uint64 SrcOffset,uint64 NumBytes)
```

AST · строки 295–306

```
297 Вызывает VERIFY_GL_SCOPE()
298 Объявляет — FOpenGLBuffer* SourceBuffer = ResourceCast(SourceBufferRHI);
299 Объявляет — FOpenGLBuffer* DestBuffer = ResourceCast(DestBufferRHI);
301 Вызывает glBindBuffer(GL_COPY_READ_BUFFER, SourceBuffer->Resource)
302 Вызывает glBindBuffer(GL_COPY_WRITE_BUFFER, DestBuffer->Resource)
303 Вызывает FOpenGL::CopyBufferSubData(GL_COPY_READ_BUFFER, GL_COPY_WRITE_BUFFER, SrcOffset, DstOffset, NumBytes)
304 Вызывает glBindBuffer(GL_COPY_READ_BUFFER, 0)
305 Вызывает glBindBuffer(GL_COPY_WRITE_BUFFER, 0)
```

<a id="sym-1507469"></a>

## FOpenGLDynamicRHI::RHICreateStagingBuffer

Source/Runtime/OpenGLDrv/Private/OpenGLBuffer.cpp, строка 308 · function

```
FStagingBufferRHIRef FOpenGLDynamicRHI::RHICreateStagingBuffer()
```

AST · строки 308–311

```
310 Возвращает new FOpenGLStagingBuffer()
```

<a id="sym-1507470"></a>

## FOpenGLStagingBuffer::Initialize

Source/Runtime/OpenGLDrv/Private/OpenGLBuffer.cpp, строка 313 · function

```
void FOpenGLStagingBuffer::Initialize()
```

AST · строки 313–326

```
315 Записывает в ShadowBuffer значение 0
316 Записывает в ShadowSize значение 0
317 Записывает в Mapping значение nullptr
318 Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListImmediate::Get();
319 Вызывает RHICmdList.EnqueueLambda([this](FRHICommandListImmediate&) { VERIFY_GL_SCOPE(); glGenBuffers(1, &ShadowBuffer); })
324 Операция — RHITHREAD_GLTRACE_BLOCKING
325 Вызывает RHICmdList.ImmediateFlush(EImmediateFlushType::FlushRHIThread)
```

<a id="sym-1507471"></a>

## FOpenGLStagingBuffer::Initialize::__anonc6edaa520102

Source/Runtime/OpenGLDrv/Private/OpenGLBuffer.cpp, строка 320 · function

```
FOpenGLStagingBuffer::Initialize::__anonc6edaa520102(FRHICommandListImmediate&)
```

Лямбда AST · строки 320–323

```
319 Захват лямбды — [this]
321 Вызывает VERIFY_GL_SCOPE()
322 Вызывает glGenBuffers(1, &ShadowBuffer)
```

<a id="sym-1507472"></a>

## FOpenGLStagingBuffer::~FOpenGLStagingBuffer

Source/Runtime/OpenGLDrv/Private/OpenGLBuffer.cpp, строка 328 · function

```
FOpenGLStagingBuffer::~FOpenGLStagingBuffer()
```

AST · строки 328–332

```
330 Вызывает VERIFY_GL_SCOPE()
331 Вызывает glDeleteBuffers(1, &ShadowBuffer)
```

<a id="sym-1507473"></a>

## FOpenGLStagingBuffer::Lock

Source/Runtime/OpenGLDrv/Private/OpenGLBuffer.cpp, строка 336 · function

```
void * FOpenGLStagingBuffer::Lock(uint32 Offset,uint32 NumBytes)
```

AST · строки 336–359

```
338 Если (!FOpenGL::SupportsBufferStorage() || !OpenGLConsoleVariables::bUsePersistentMappingStagingBuffer)
340   Объявляет — void* ReturnValue = nullptr;
341   Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListImmediate::Get();
342   Вызывает RHICmdList.EnqueueLambda([this, Offset, NumBytes, &ReturnValue](FRHICommandListImmediate&) { VERIFY_GL_SCOPE(); check(ShadowBuffer != 0); glBindBuffer(GL_COPY_WRITE_BUFFER, ShadowBuffer); void* LocalMapping = FOpenGL::MapBufferRange(GL_COPY_WRITE_BUFFER, 0, NumBytes, FOpenGL::EResourceLockMode::RLM_ReadOnly); check(LocalMapping); ReturnValue = reinterpret_cast<uint8*>(LocalMapping) + Offset; })
350   Операция — RHITHREAD_GLTRACE_BLOCKING
351   Вызывает RHICmdList.ImmediateFlush(EImmediateFlushType::FlushRHIThread)
352   Возвращает ReturnValue
354 Иначе
356   Вызывает check(Mapping != nullptr)
357   Возвращает reinterpret_cast<uint8*>(Mapping) + Offset
```

<a id="sym-1507474"></a>

## FOpenGLStagingBuffer::Lock::__anonc6edaa520202

Source/Runtime/OpenGLDrv/Private/OpenGLBuffer.cpp, строка 342 · function

```
FOpenGLStagingBuffer::Lock::__anonc6edaa520202(FRHICommandListImmediate&)
```

Лямбда AST · строки 342–349

```
342 Захват лямбды — [this, Offset, NumBytes, &ReturnValue]
343 Вызывает VERIFY_GL_SCOPE()
344 Вызывает check(ShadowBuffer != 0)
345 Вызывает glBindBuffer(GL_COPY_WRITE_BUFFER, ShadowBuffer)
346 Объявляет — void* LocalMapping = FOpenGL::MapBufferRange(GL_COPY_WRITE_BUFFER, 0, NumBytes, FOpenGL::EResourceLockMode::RLM_ReadOnly);
347 Вызывает check(LocalMapping)
348 Записывает в ReturnValue значение reinterpret_cast<uint8*>(LocalMapping) + Offset
```

<a id="sym-1507475"></a>

## FOpenGLStagingBuffer::Unlock

Source/Runtime/OpenGLDrv/Private/OpenGLBuffer.cpp, строка 363 · function

```
void FOpenGLStagingBuffer::Unlock()
```

AST · строки 363–374

```
365 Если (!FOpenGL::SupportsBufferStorage() || !OpenGLConsoleVariables::bUsePersistentMappingStagingBuffer)
367   Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListImmediate::Get();
368   Вызывает RHICmdList.EnqueueLambda([this](FRHICommandListImmediate&) { FOpenGL::UnmapBuffer(GL_COPY_WRITE_BUFFER); Mapping = nullptr; glBindBuffer(GL_COPY_WRITE_BUFFER, 0); })
```

<a id="sym-1507476"></a>

## FOpenGLStagingBuffer::Unlock::__anonc6edaa520302

Source/Runtime/OpenGLDrv/Private/OpenGLBuffer.cpp, строка 368 · function

```
FOpenGLStagingBuffer::Unlock::__anonc6edaa520302(FRHICommandListImmediate&)
```

Лямбда AST · строки 368–372

```
368 Захват лямбды — [this]
369 Вызывает FOpenGL::UnmapBuffer(GL_COPY_WRITE_BUFFER)
370 Записывает в Mapping значение nullptr
371 Вызывает glBindBuffer(GL_COPY_WRITE_BUFFER, 0)
```

<a id="sym-1507477"></a>

## FOpenGLDynamicRHI::RHILockStagingBuffer

Source/Runtime/OpenGLDrv/Private/OpenGLBuffer.cpp, строка 376 · function

```
void * FOpenGLDynamicRHI::RHILockStagingBuffer(FRHIStagingBuffer * StagingBuffer,FRHIGPUFence * Fence,uint32 Offset,uint32 SizeRHI)
```

AST · строки 376–380

```
378 Объявляет — FOpenGLStagingBuffer* Buffer = ResourceCast(StagingBuffer);
379 Возвращает Buffer->Lock(Offset, SizeRHI)
```

<a id="sym-1507478"></a>

## FOpenGLDynamicRHI::RHIUnlockStagingBuffer

Source/Runtime/OpenGLDrv/Private/OpenGLBuffer.cpp, строка 382 · function

```
void FOpenGLDynamicRHI::RHIUnlockStagingBuffer(FRHIStagingBuffer * StagingBuffer)
```

AST · строки 382–386

```
384 Объявляет — FOpenGLStagingBuffer* Buffer = ResourceCast(StagingBuffer);
385 Вызывает Buffer->Unlock()
```

<a id="sym-1507479"></a>

## FOpenGLDynamicRHI::LockStagingBuffer_RenderThread

Source/Runtime/OpenGLDrv/Private/OpenGLBuffer.cpp, строка 388 · function

```
void * FOpenGLDynamicRHI::LockStagingBuffer_RenderThread(class FRHICommandListImmediate & RHICmdList,FRHIStagingBuffer * StagingBuffer,FRHIGPUFence * Fence,uint32 Offset,uint32 SizeRHI)
```

AST · строки 388–400

```
390 Вызывает check(IsInRenderingThread())
391 Если (!Fence || !Fence->Poll() || Fence->NumPendingWriteCommands.GetValue() != 0)
393   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FDynamicRHI_LockStagingBuffer_Flush)
394   Вызывает RHICmdList.ImmediateFlush(EImmediateFlushType::FlushRHIThread)
397 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FDynamicRHI_LockStagingBuffer_RenderThread)
398 Возвращает GDynamicRHI->RHILockStagingBuffer(StagingBuffer, Fence, Offset, SizeRHI)
```

<a id="sym-1507480"></a>

## FOpenGLDynamicRHI::UnlockStagingBuffer_RenderThread

Source/Runtime/OpenGLDrv/Private/OpenGLBuffer.cpp, строка 402 · function

```
void FOpenGLDynamicRHI::UnlockStagingBuffer_RenderThread(class FRHICommandListImmediate & RHICmdList,FRHIStagingBuffer * StagingBuffer)
```

AST · строки 402–407

```
404 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FDynamicRHI_UnlockStagingBuffer_RenderThread)
405 Вызывает check(IsInRenderingThread())
406 Вызывает GDynamicRHI->RHIUnlockStagingBuffer(StagingBuffer)
```

<a id="sym-1507481"></a>

## FOpenGLDynamicRHI::RHIUpdateAllocationTags

Source/Runtime/OpenGLDrv/Private/OpenGLBuffer.cpp, строка 411 · function

```
void FOpenGLDynamicRHI::RHIUpdateAllocationTags(FRHICommandListBase & RHICmdList,FRHIBuffer * Buffer)
```

AST · строки 411–413

```
412 Пустое тело функции.
```

<a id="sym-1507482"></a>

## ModifyFilterByMips

Source/Runtime/OpenGLDrv/Private/OpenGLCommands.cpp, строка 140 · function

```
GLint ModifyFilterByMips(GLint Filter,bool bHasMips)
```

AST · строки 140–160

```
142 Если (!bHasMips)
144   Выбор ветви — switch (Filter)
146     Ветка GL_LINEAR_MIPMAP_NEAREST
147     Ветка GL_LINEAR_MIPMAP_LINEAR
148       Возвращает GL_LINEAR
150     Ветка GL_NEAREST_MIPMAP_NEAREST
151     Ветка GL_NEAREST_MIPMAP_LINEAR
152       Возвращает GL_NEAREST
154     Ветка default
155       Выходит из ближайшего цикла или switch — break;
159 Возвращает Filter
```

<a id="sym-1507483"></a>

## ValidateShader

Source/Runtime/OpenGLDrv/Private/OpenGLCommands.cpp, строка 162 · function

```
bool ValidateShader(FRHIComputeShader * ShaderRHI)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 162–165

```
164 Возвращает true
```

<a id="sym-1507484"></a>

## ValidateShader

Source/Runtime/OpenGLDrv/Private/OpenGLCommands.cpp, строка 167 · function

```
bool ValidateShader(FRHIGraphicsShader * ShaderRHI)
```

AST · строки 167–186

```
169 Выбор ветви — switch (ShaderRHI->GetFrequency())
171   Ветка SF_Vertex
172     Вызывает VALIDATE_BOUND_SHADER(ShaderRHI, Vertex)
173     Возвращает true
174   Ветка препроцессора — #if PLATFORM_SUPPORTS_GEOMETRY_SHADERS
175     Ветка SF_Geometry
176       Вызывает VALIDATE_BOUND_SHADER(ShaderRHI, Geometry)
177       Возвращает true
179   Ветка SF_Pixel
180     Вызывает VALIDATE_BOUND_SHADER(ShaderRHI, Pixel)
181     Возвращает true
182   Ветка default
183     Вызывает checkf(0, TEXT("Undefined FRHIShader Type %d!"), (int32)ShaderRHI->GetFrequency())
184     Возвращает false
```

<a id="sym-1507485"></a>

## FOpenGLDynamicRHI::RHISetStreamSource

Source/Runtime/OpenGLDrv/Private/OpenGLCommands.cpp, строка 189 · function

```
void FOpenGLDynamicRHI::RHISetStreamSource(uint32 StreamIndex,FRHIBuffer * VertexBufferRHI,uint32 Offset)
```

AST · строки 189–196

```
191 Вызывает VERIFY_GL_SCOPE()
192 Объявляет — FOpenGLBuffer* VertexBuffer = ResourceCast(VertexBufferRHI);
193 Записывает в PendingState.Streams[StreamIndex].VertexBufferResource значение VertexBuffer ? VertexBuffer->Resource : 0
194 Записывает в PendingState.Streams[StreamIndex].Stride значение PendingState.BoundShaderState ? PendingState.BoundShaderState->StreamStrides[StreamIndex] : 0
195 Записывает в PendingState.Streams[StreamIndex].Offset значение Offset
```

<a id="sym-1507486"></a>

## FOpenGLDynamicRHI::RHISetRasterizerState

Source/Runtime/OpenGLDrv/Private/OpenGLCommands.cpp, строка 199 · function

```
void FOpenGLDynamicRHI::RHISetRasterizerState(FRHIRasterizerState * NewStateRHI)
```

AST · строки 199–204

```
201 Вызывает VERIFY_GL_SCOPE()
202 Объявляет — FOpenGLRasterizerState* NewState = ResourceCast(NewStateRHI);
203 Записывает в PendingState.RasterizerState значение NewState->Data
```

<a id="sym-1507487"></a>

## FOpenGLDynamicRHI::UpdateRasterizerStateInOpenGLContext

Source/Runtime/OpenGLDrv/Private/OpenGLCommands.cpp, строка 206 · function

```
void FOpenGLDynamicRHI::UpdateRasterizerStateInOpenGLContext()
```

AST · строки 206–279

```
208 Вызывает VERIFY_GL_SCOPE()
209 Если (FOpenGL::SupportsPolygonMode() && ContextState.RasterizerState.FillMode != PendingState.RasterizerState.FillMode)
211   Вызывает FOpenGL::PolygonMode(GL_FRONT_AND_BACK, PendingState.RasterizerState.FillMode)
212   Записывает в ContextState.RasterizerState.FillMode значение PendingState.RasterizerState.FillMode
215 Если (ContextState.RasterizerState.CullMode != PendingState.RasterizerState.CullMode)
217   Если (PendingState.RasterizerState.CullMode != GL_NONE)
220     Если (ContextState.RasterizerState.CullMode == GL_NONE)
222       Вызывает glEnable(GL_CULL_FACE)
224     Вызывает glCullFace(PendingState.RasterizerState.CullMode)
226   Иначе
228     Вызывает glDisable(GL_CULL_FACE)
230   Записывает в ContextState.RasterizerState.CullMode значение PendingState.RasterizerState.CullMode
233 Если (FOpenGL::SupportsDepthClamp() && ContextState.RasterizerState.DepthClipMode != PendingState.RasterizerState.DepthClipMode)
235   Если (PendingState.RasterizerState.DepthClipMode == ERasterizerDepthClipMode::DepthClamp)
237     Вызывает glEnable(GL_DEPTH_CLAMP)
239   Иначе
241     Вызывает glDisable(GL_DEPTH_CLAMP)
243   Записывает в ContextState.RasterizerState.DepthClipMode значение PendingState.RasterizerState.DepthClipMode
247 Объявляет — const float BiasScale = float((1<<24)-1);
248 Объявляет — float DepthBias = PendingState.RasterizerState.DepthBias * BiasScale;
249 Если (ContextState.RasterizerState.DepthBias != PendingState.RasterizerState.DepthBias || ContextState.RasterizerState.SlopeScaleDepthBias != PendingState.RasterizerState.SlopeScaleDepthBias)
252   Если ((DepthBias == 0.0f) && (PendingState.RasterizerState.SlopeScaleDepthBias == 0.0f))
255     Вызывает glDisable(GL_POLYGON_OFFSET_FILL)
256     Если ( FOpenGL::SupportsPolygonMode() )
258       Вызывает glDisable(GL_POLYGON_OFFSET_LINE)
259       Вызывает glDisable(GL_POLYGON_OFFSET_POINT)
262   Иначе
264     Если (ContextState.RasterizerState.DepthBias == 0.0f && ContextState.RasterizerState.SlopeScaleDepthBias == 0.0f)
266       Вызывает glEnable(GL_POLYGON_OFFSET_FILL)
267       Если ( FOpenGL::SupportsPolygonMode() )
269         Вызывает glEnable(GL_POLYGON_OFFSET_LINE)
270         Вызывает glEnable(GL_POLYGON_OFFSET_POINT)
273     Вызывает glPolygonOffset(PendingState.RasterizerState.SlopeScaleDepthBias, DepthBias)
276   Записывает в ContextState.RasterizerState.DepthBias значение PendingState.RasterizerState.DepthBias
277   Записывает в ContextState.RasterizerState.SlopeScaleDepthBias значение PendingState.RasterizerState.SlopeScaleDepthBias
```

<a id="sym-1507488"></a>

## FOpenGLDynamicRHI::UpdateViewportInOpenGLContext

Source/Runtime/OpenGLDrv/Private/OpenGLCommands.cpp, строка 281 · function

```
void FOpenGLDynamicRHI::UpdateViewportInOpenGLContext()
```

AST · строки 281–303

```
283 Вызывает VERIFY_GL_SCOPE()
284 Если (ContextState.Viewport != PendingState.Viewport)
288   Вызывает glViewport( PendingState.Viewport.Min.X, PendingState.Viewport.Min.Y, PendingState.Viewport.Max.X - PendingState.Viewport.Min.X, PendingState.Viewport.Max.Y - PendingState.Viewport.Min.Y)
294   Записывает в ContextState.Viewport значение PendingState.Viewport
297 Если (ContextState.DepthMinZ != PendingState.DepthMinZ || ContextState.DepthMaxZ != PendingState.DepthMaxZ)
299   Вызывает FOpenGL::DepthRange(PendingState.DepthMinZ, PendingState.DepthMaxZ)
300   Записывает в ContextState.DepthMinZ значение PendingState.DepthMinZ
301   Записывает в ContextState.DepthMaxZ значение PendingState.DepthMaxZ
```

<a id="sym-1507489"></a>

## FOpenGLDynamicRHI::RHISetViewport

Source/Runtime/OpenGLDrv/Private/OpenGLCommands.cpp, строка 305 · function

```
void FOpenGLDynamicRHI::RHISetViewport(float MinX,float MinY,float MinZ,float MaxX,float MaxY,float MaxZ)
```

AST · строки 305–316

```
307 Вызывает VERIFY_GL_SCOPE()
308 Записывает в PendingState.Viewport.Min.X значение (uint32)MinX
309 Записывает в PendingState.Viewport.Min.Y значение (uint32)MinY
310 Записывает в PendingState.Viewport.Max.X значение (uint32)MaxX
311 Записывает в PendingState.Viewport.Max.Y значение (uint32)MaxY
312 Записывает в PendingState.DepthMinZ значение MinZ
313 Записывает в PendingState.DepthMaxZ значение MaxZ
315 Вызывает RHISetScissorRect(false, 0, 0, 0, 0)
```

<a id="sym-1507490"></a>

## FOpenGLDynamicRHI::RHISetScissorRect

Source/Runtime/OpenGLDrv/Private/OpenGLCommands.cpp, строка 318 · function

```
void FOpenGLDynamicRHI::RHISetScissorRect(bool bEnable,uint32 MinX,uint32 MinY,uint32 MaxX,uint32 MaxY)
```

AST · строки 318–326

```
320 Вызывает VERIFY_GL_SCOPE()
321 Записывает в PendingState.bScissorEnabled значение bEnable
322 Записывает в PendingState.Scissor.Min.X значение MinX
323 Записывает в PendingState.Scissor.Min.Y значение MinY
324 Записывает в PendingState.Scissor.Max.X значение MaxX
325 Записывает в PendingState.Scissor.Max.Y значение MaxY
```

<a id="sym-1507491"></a>

## FOpenGLDynamicRHI::UpdateScissorRectInOpenGLContext

Source/Runtime/OpenGLDrv/Private/OpenGLCommands.cpp, строка 328 · function

```
void FOpenGLDynamicRHI::UpdateScissorRectInOpenGLContext()
```

AST · строки 328–351

```
330 Вызывает VERIFY_GL_SCOPE()
331 Если (ContextState.bScissorEnabled != PendingState.bScissorEnabled)
333   Если (PendingState.bScissorEnabled)
335     Вызывает glEnable(GL_SCISSOR_TEST)
337   Иначе
339     Вызывает glDisable(GL_SCISSOR_TEST)
341   Записывает в ContextState.bScissorEnabled значение PendingState.bScissorEnabled
344 Если (PendingState.bScissorEnabled && ContextState.Scissor != PendingState.Scissor)
346   Вызывает check(PendingState.Scissor.Min.X <= PendingState.Scissor.Max.X)
347   Вызывает check(PendingState.Scissor.Min.Y <= PendingState.Scissor.Max.Y)
348   Вызывает glScissor(PendingState.Scissor.Min.X, PendingState.Scissor.Min.Y, PendingState.Scissor.Max.X - PendingState.Scissor.Min.X, PendingState.Scissor.Max.Y - PendingState.Scissor.Min.Y)
349   Записывает в ContextState.Scissor значение PendingState.Scissor
```

<a id="sym-1507492"></a>

## FOpenGLDynamicRHI::RHISetBoundShaderState

Source/Runtime/OpenGLDrv/Private/OpenGLCommands.cpp, строка 357 · function

```
void FOpenGLDynamicRHI::RHISetBoundShaderState(FRHIBoundShaderState * BoundShaderStateRHI)
```

AST · строки 357–366

```
359 Вызывает VERIFY_GL_SCOPE()
360 Объявляет — FOpenGLBoundShaderState* BoundShaderState = ResourceCast(BoundShaderStateRHI);
361 Записывает в PendingState.BoundShaderState значение BoundShaderState
365 Вызывает BoundShaderStateHistory.Add(BoundShaderState)
```

<a id="sym-1507493"></a>

## FOpenGLDynamicRHI::InternalSetShaderTexture

Source/Runtime/OpenGLDrv/Private/OpenGLCommands.cpp, строка 368 · function

```
void FOpenGLDynamicRHI::InternalSetShaderTexture(FOpenGLTexture * Texture,FOpenGLShaderResourceView * SRV,GLint TextureIndex,GLenum Target,GLuint Resource,int NumMips,int LimitMip)
```

AST · строки 368–378

```
370 Объявляет — auto& PendingTextureState = PendingState.Textures[TextureIndex];
371 Записывает в PendingTextureState.Texture значение Texture
372 Записывает в PendingTextureState.SRV значение SRV
373 Записывает в PendingTextureState.Target значение Target
374 Записывает в PendingTextureState.Resource значение Resource
375 Записывает в PendingTextureState.LimitMip значение LimitMip
376 Записывает в PendingTextureState.bHasMips значение (NumMips == 0 || NumMips > 1)
377 Записывает в PendingTextureState.NumMips значение NumMips
```

<a id="sym-1507494"></a>

## FOpenGLDynamicRHI::InternalSetSamplerStates

Source/Runtime/OpenGLDrv/Private/OpenGLCommands.cpp, строка 380 · function

```
void FOpenGLDynamicRHI::InternalSetSamplerStates(GLint TextureIndex,FOpenGLSamplerState * SamplerState)
```

AST · строки 380–383

```
382 Записывает в PendingState.SamplerStates[TextureIndex] значение SamplerState
```

<a id="sym-1507495"></a>

## FOpenGLDynamicRHI::CachedSetupTextureStageInner

Source/Runtime/OpenGLDrv/Private/OpenGLCommands.cpp, строка 385 · function

```
void FOpenGLDynamicRHI::CachedSetupTextureStageInner(GLint TextureIndex,GLenum Target,GLuint Resource,GLint LimitMip,GLint NumMips)
```

AST · строки 385–488

```
387 Вызывает DETAILED_QUICK_SCOPE_CYCLE_COUNTER(STAT_CachedSetupTextureStage)
388 Вызывает VERIFY_GL_SCOPE()
389 Объявляет — FTextureStage& TextureState = ContextState.Textures[TextureIndex];
392 Если (ContextState.ActiveTexture != TextureIndex)
394   Вызывает glActiveTexture( GL_TEXTURE0 + TextureIndex )
395   Записывает в ContextState.ActiveTexture значение TextureIndex
398 Если (TextureState.Target == Target)
400   Вызывает glBindTexture(Target, Resource)
402 Иначе
404   Если (TextureState.Target != GL_NONE)
407     Вызывает glBindTexture(TextureState.Target, 0)
410   Если (Target != GL_NONE)
412     Вызывает glBindTexture(Target, Resource)
418 Если (Target != GL_NONE && Target != GL_TEXTURE_BUFFER && Target != GL_TEXTURE_EXTERNAL_OES)
420   Объявляет — TPair<GLenum, GLenum>* MipLimits;
423   Вызывает DETAILED_QUICK_SCOPE_CYCLE_COUNTER(STAT_CachedSetupTextureStage_Find)
424   Записывает в MipLimits значение TextureMipLimits.Find(Resource)
427   Объявляет — GLint BaseMip = LimitMip == -1 ? 0 : LimitMip;
428   Объявляет — GLint MaxMip = LimitMip == -1 ? NumMips - 1 : LimitMip;
430   Объявляет — const bool bSameLimitMip = MipLimits && MipLimits->Key == BaseMip;
431   Объявляет — const bool bSameNumMips = MipLimits && MipLimits->Value == MaxMip;
433   Если (!bSameLimitMip || !bSameNumMips)
435     Вызывает DETAILED_QUICK_SCOPE_CYCLE_COUNTER(STAT_CachedSetupTextureStage_TexParameter)
437     Объявляет — bool bBoundAsRenderTarget = false;
438     Цикл — for (uint32 RenderTargetIndex = 0; RenderTargetIndex < MaxSimultaneousRenderTargets; ++RenderTargetIndex)
440       Если (PendingState.RenderTargets[RenderTargetIndex] == 0)
442         Выходит из ближайшего цикла или switch — break;
444       Иначе
446         Если (PendingState.RenderTargets[RenderTargetIndex]->GetResource() == Resource)
448           Записывает в bBoundAsRenderTarget значение true
449           Выходит из ближайшего цикла или switch — break;
455     Если (!bBoundAsRenderTarget)
457       Если (!bSameLimitMip)
459         Вызывает FOpenGL::TexParameter(Target, GL_TEXTURE_BASE_LEVEL, BaseMip)
461       Если (MipLimits)
463         Записывает в MipLimits->Key значение BaseMip
464         Записывает в MipLimits->Value значение MaxMip
466       Иначе
468         Вызывает TextureMipLimits.Add(Resource, TPair<GLenum, GLenum>(BaseMip, MaxMip))
471     Иначе
473       Записывает в LimitMip значение 0
474       Записывает в NumMips значение 0
478 Иначе
480   Записывает в LimitMip значение 0
481   Записывает в NumMips значение 0
484 Записывает в TextureState.LimitMip значение LimitMip
485 Записывает в TextureState.NumMips значение NumMips
486 Записывает в TextureState.Target значение Target
487 Записывает в TextureState.Resource значение Resource
```

<a id="sym-1507496"></a>

## FOpenGLDynamicRHI::ApplyTextureStage

Source/Runtime/OpenGLDrv/Private/OpenGLCommands.cpp, строка 490 · function

```
void FOpenGLDynamicRHI::ApplyTextureStage(GLint TextureIndex,const FTextureStage & TextureStage,FOpenGLSamplerState * SamplerState)
```

AST · строки 490–546

```
492 Объявляет — GLenum Target = TextureStage.Target;
493 Вызывает VERIFY_GL_SCOPE()
494 Объявляет — const bool bHasTexture = (TextureStage.Texture != NULL);
495 Если (!bHasTexture || TextureStage.Texture->SamplerState != SamplerState)
498   Если (ContextState.ActiveTexture != TextureIndex)
500     Вызывает glActiveTexture(GL_TEXTURE0 + TextureIndex)
501     Записывает в ContextState.ActiveTexture значение TextureIndex
504   Объявляет — GLint WrapS = SamplerState->Data.WrapS;
505   Объявляет — GLint WrapT = SamplerState->Data.WrapT;
508   Вызывает FOpenGL::TexParameter(Target, GL_TEXTURE_WRAP_S, WrapS)
509   Вызывает FOpenGL::TexParameter(Target, GL_TEXTURE_WRAP_T, WrapT)
510   Если ( FOpenGL::SupportsTexture3D() )
512     Вызывает FOpenGL::TexParameter(Target, GL_TEXTURE_WRAP_R, SamplerState->Data.WrapR)
515   Если ( FOpenGL::SupportsTextureLODBias() )
517     Вызывает FOpenGL::TexParameter(Target, GL_TEXTURE_LOD_BIAS, SamplerState->Data.LODBias)
520   Объявляет — GLint MinFilter = ModifyFilterByMips(SamplerState->Data.MinFilter, TextureStage.bHasMips);
521   Если (OpenGLConsoleVariables::GOpenGLForceBilinear && MinFilter == GL_LINEAR_MIPMAP_LINEAR)
523     Записывает в MinFilter значение GL_LINEAR_MIPMAP_NEAREST
526   Вызывает FOpenGL::TexParameter(Target, GL_TEXTURE_MIN_FILTER, MinFilter)
527   Вызывает FOpenGL::TexParameter(Target, GL_TEXTURE_MAG_FILTER, SamplerState->Data.MagFilter)
528   Если ( FOpenGL::SupportsTextureFilterAnisotropic() )
531     Объявляет — GLint MaxAnisotropy = FMath::Max(1, SamplerState->Data.MaxAnisotropy);
532     Вызывает FOpenGL::TexParameter(Target, GL_TEXTURE_MAX_ANISOTROPY_EXT, MaxAnisotropy)
535   Если ( FOpenGL::SupportsTextureCompare() )
537     Вызывает FOpenGL::TexParameter(Target, GL_TEXTURE_COMPARE_MODE, SamplerState->Data.CompareMode)
538     Вызывает FOpenGL::TexParameter(Target, GL_TEXTURE_COMPARE_FUNC, SamplerState->Data.CompareFunc)
541   Если (bHasTexture)
543     Записывает в TextureStage.Texture->SamplerState значение SamplerState
```

<a id="sym-1507497"></a>

## FOpenGLDynamicRHI::SetupTexturesForDraw

Source/Runtime/OpenGLDrv/Private/OpenGLCommands.cpp, строка 549 · function

```
void FOpenGLDynamicRHI::SetupTexturesForDraw(const StateType & ShaderState,int32 MaxTexturesNeeded)
```

AST · строки 549–641

```
551 Вызывает VERIFY_GL_SCOPE()
552 Вызывает SCOPE_CYCLE_COUNTER_DETAILED(STAT_OpenGLTextureBindTime)
554 Объявляет — int32 MaxProgramTexture = 0;
555 Объявляет — const TBitArray<>& NeededBits = ShaderState->GetTextureNeeds(MaxProgramTexture);
557 Цикл — for( int32 TextureStageIndex = 0; TextureStageIndex <= MaxProgramTexture; ++TextureStageIndex )
559   Если (!NeededBits[TextureStageIndex])
565     Вызывает CachedSetupTextureStage(TextureStageIndex, GL_NONE, 0, -1, 1 )
567   Иначе
569     Объявляет — const FTextureStage& TextureStage = PendingState.Textures[TextureStageIndex];
571     Ветка препроцессора — #if UE_BUILD_DEBUG
578       Если (TextureStage.LimitMip != -1)
580         Цикл — for( int32 TexIndex = 0; TexIndex <= MaxProgramTexture; ++TexIndex )
582           Если (TexIndex != TextureStageIndex && ShaderState->NeedsTextureStage(TexIndex))
584             Объявляет — const FTextureStage& OtherStage = PendingState.Textures[TexIndex];
585             Объявляет — const bool bSameResource = OtherStage.Resource == TextureStage.Resource;
586             Объявляет — const bool bSameTarget = OtherStage.Target == TextureStage.Target;
587             Объявляет — const GLint TextureStageBaseMip = TextureStage.LimitMip == -1 ? 0 : TextureStage.LimitMip;
588             Объявляет — const GLint OtherStageBaseMip = OtherStage.LimitMip == -1 ? 0 : OtherStage.LimitMip;
589             Объявляет — const bool bSameLimitMip = TextureStageBaseMip == OtherStageBaseMip;
590             Объявляет — const GLint TextureStageMaxMip = TextureStage.LimitMip == -1 ? TextureStage.NumMips - 1 : TextureStage.LimitMip;
591             Объявляет — const GLint OtherStageMaxMip = OtherStage.LimitMip == -1 ? OtherStage.NumMips - 1 : OtherStage.LimitMip;
592             Объявляет — const bool bSameMaxMip = TextureStageMaxMip == OtherStageMaxMip;
593             Если ( bSameTarget && bSameResource && !bSameLimitMip && !bSameMaxMip )
595               Вызывает UE_LOGF(LogRHI, Warning, "Texture SRV fallback requires that each texture SRV be bound with the same mip-range restrictions. Expect rendering errors.")
602     Вызывает CachedSetupTextureStage(TextureStageIndex, TextureStage.Target, TextureStage.Resource, TextureStage.LimitMip, TextureStage.NumMips )
604     Объявляет — bool bExternalTexture = (TextureStage.Target == GL_TEXTURE_EXTERNAL_OES);
605     Если (!bExternalTexture)
607       Объявляет — FOpenGLSamplerState* PendingSampler = PendingState.SamplerStates[TextureStageIndex];
609       Если (ContextState.SamplerStates[TextureStageIndex] != PendingSampler)
611         Вызывает FOpenGL::BindSampler(TextureStageIndex, PendingSampler ? PendingSampler->Resource : 0)
612         Записывает в ContextState.SamplerStates[TextureStageIndex] значение PendingSampler
615       Если (TextureStage.Texture && TextureStage.Texture->bInStencilTextureMode)
618         Вызывает glTexParameteri(TextureStage.Target, GL_DEPTH_STENCIL_TEXTURE_MODE, GL_DEPTH_COMPONENT)
619         Вызывает glTexParameteri(TextureStage.Target, GL_TEXTURE_SWIZZLE_R, GL_RED)
620         Вызывает glTexParameteri(TextureStage.Target, GL_TEXTURE_SWIZZLE_G, GL_ZERO)
621         Вызывает glTexParameteri(TextureStage.Target, GL_TEXTURE_SWIZZLE_B, GL_ZERO)
622         Вызывает glTexParameteri(TextureStage.Target, GL_TEXTURE_SWIZZLE_A, GL_ZERO)
624         Записывает в TextureStage.Texture->bInStencilTextureMode значение false
627     Иначе
627       Если (TextureStage.Target != GL_TEXTURE_BUFFER)
629         Вызывает FOpenGL::BindSampler(TextureStageIndex, 0)
630         Записывает в ContextState.SamplerStates[TextureStageIndex] значение nullptr
631         Вызывает ApplyTextureStage(TextureStageIndex, TextureStage, PendingState.SamplerStates[TextureStageIndex] )
637 Цикл — for (int32 TextureStageIndex = MaxProgramTexture + 1; TextureStageIndex < MaxTexturesNeeded; ++TextureStageIndex)
639   Вызывает CachedSetupTextureStage(TextureStageIndex, GL_NONE, 0, -1, 1 )
```

<a id="sym-1507498"></a>

## FOpenGLDynamicRHI::SetupTexturesForDraw

Source/Runtime/OpenGLDrv/Private/OpenGLCommands.cpp, строка 643 · function

```
void FOpenGLDynamicRHI::SetupTexturesForDraw()
```

AST · строки 643–646

```
645 Вызывает SetupTexturesForDraw(PendingState.BoundShaderState, FOpenGL::GetMaxCombinedTextureImageUnits())
```

<a id="sym-1507499"></a>

## FOpenGLDynamicRHI::InternalSetShaderImageUAV

Source/Runtime/OpenGLDrv/Private/OpenGLCommands.cpp, строка 648 · function

```
void FOpenGLDynamicRHI::InternalSetShaderImageUAV(GLint UAVIndex,GLenum Format,GLuint Resource,bool bLayered,GLint Layer,GLenum Access,GLint Level)
```

AST · строки 648–657

```
650 Вызывает VERIFY_GL_SCOPE()
651 Записывает в PendingState.UAVs[UAVIndex].Format значение Format
652 Записывает в PendingState.UAVs[UAVIndex].Resource значение Resource
653 Записывает в PendingState.UAVs[UAVIndex].Access значение Access
654 Записывает в PendingState.UAVs[UAVIndex].Layer значение Layer
655 Записывает в PendingState.UAVs[UAVIndex].bLayered значение bLayered
656 Записывает в PendingState.UAVs[UAVIndex].Level значение Level
```

<a id="sym-1507500"></a>

## FOpenGLDynamicRHI::InternalSetShaderBufferUAV

Source/Runtime/OpenGLDrv/Private/OpenGLCommands.cpp, строка 659 · function

```
void FOpenGLDynamicRHI::InternalSetShaderBufferUAV(GLint UAVIndex,GLuint Resource)
```

AST · строки 659–667

```
661 Вызывает VERIFY_GL_SCOPE()
662 Записывает в PendingState.UAVs[UAVIndex].Format значение 0
663 Записывает в PendingState.UAVs[UAVIndex].Resource значение Resource
664 Записывает в PendingState.UAVs[UAVIndex].Access значение GL_READ_WRITE
665 Записывает в PendingState.UAVs[UAVIndex].Layer значение 0
666 Записывает в PendingState.UAVs[UAVIndex].bLayered значение false
```

<a id="sym-1507501"></a>

## FOpenGLDynamicRHI::SetupUAVsForDraw

Source/Runtime/OpenGLDrv/Private/OpenGLCommands.cpp, строка 669 · function

```
void FOpenGLDynamicRHI::SetupUAVsForDraw()
```

AST · строки 669–674

```
671 Объявляет — int32 MaxUAVUnitUsed = 0;
672 Объявляет — const TBitArray<>& NeededBits = PendingState.BoundShaderState->GetUAVNeeds(MaxUAVUnitUsed);
673 Вызывает SetupUAVsForProgram(NeededBits, MaxUAVUnitUsed)
```

<a id="sym-1507502"></a>

## FOpenGLDynamicRHI::SetupUAVsForCompute

Source/Runtime/OpenGLDrv/Private/OpenGLCommands.cpp, строка 676 · function

```
void FOpenGLDynamicRHI::SetupUAVsForCompute(const FOpenGLComputeShader * ComputeShader)
```

AST · строки 676–681

```
678 Объявляет — int32 MaxUAVUnitUsed = 0;
679 Объявляет — const TBitArray<>& NeededBits = ComputeShader->GetUAVNeeds(MaxUAVUnitUsed);
680 Вызывает SetupUAVsForProgram(NeededBits, MaxUAVUnitUsed)
```

<a id="sym-1507503"></a>

## FOpenGLDynamicRHI::SetupUAVsForProgram

Source/Runtime/OpenGLDrv/Private/OpenGLCommands.cpp, строка 683 · function

```
void FOpenGLDynamicRHI::SetupUAVsForProgram(const TBitArray<> & NeededBits,int32 MaxUAVUnitUsed)
```

AST · строки 683–714

```
685 Если (MaxUAVUnitUsed < 0 && ContextState.ActiveUAVMask == 0)
688   Завершает вызов без значения
691 Цикл — for (int32 UAVStageIndex = 0; UAVStageIndex <= MaxUAVUnitUsed; ++UAVStageIndex)
693   Если (!NeededBits[UAVStageIndex])
695     Вызывает CachedSetupUAVStage(UAVStageIndex, 0, 0, false, 0, GL_READ_WRITE, 0)
697   Иначе
699     Объявляет — const FUAVStage& UAVStage = PendingState.UAVs[UAVStageIndex];
700     Вызывает CachedSetupUAVStage(UAVStageIndex, UAVStage.Format, UAVStage.Resource, UAVStage.bLayered, UAVStage.Layer, UAVStage.Access, UAVStage.Level)
705 Объявляет — int32 UAVStageIndex = (MaxUAVUnitUsed + 1);
706 Если ((ContextState.ActiveUAVMask >> UAVStageIndex) != 0)
708   Объявляет — const int32 NumUAVs = ContextState.UAVs.Num();
709   Цикл — for (; UAVStageIndex < NumUAVs; ++UAVStageIndex)
711     Вызывает CachedSetupUAVStage(UAVStageIndex, 0, 0, false, 0, GL_READ_WRITE, 0)
```

<a id="sym-1507504"></a>

## IsImageTextureFormatSupported

Source/Runtime/OpenGLDrv/Private/OpenGLCommands.cpp, строка 716 · function

```
bool IsImageTextureFormatSupported(GLenum Format)
```

AST · строки 716–744

```
718 Ветка препроцессора — #if PLATFORM_ANDROID
719   Если (GMaxRHIFeatureLevel == ERHIFeatureLevel::ES3_1)
722     Выбор ветви — switch (Format)
724       Ветка GL_RGBA32F
725       Ветка GL_RGBA16F
726       Ветка GL_R32F
727       Ветка GL_RGBA32UI
728       Ветка GL_RGBA16UI
729       Ветка GL_RGBA8UI
730       Ветка GL_R32UI
731       Ветка GL_RGBA32I
732       Ветка GL_RGBA16I
733       Ветка GL_RGBA8I
734       Ветка GL_R32I
735       Ветка GL_RGBA8
736       Ветка GL_RGBA8_SNORM
737         Возвращает true
738       Ветка default
739         Возвращает false
743 Возвращает true
```

<a id="sym-1507505"></a>

## FOpenGLDynamicRHI::CachedSetupUAVStage

Source/Runtime/OpenGLDrv/Private/OpenGLCommands.cpp, строка 746 · function

```
void FOpenGLDynamicRHI::CachedSetupUAVStage(GLint UAVIndex,GLenum Format,GLuint Resource,bool bLayered,GLint Layer,GLenum Access,GLint Level)
```

AST · строки 746–839

```
748 Вызывает VERIFY_GL_SCOPE()
750 Объявляет — FUAVStage& UAVStage = ContextState.UAVs[UAVIndex];
752 Если (UAVStage.Format == Format && UAVStage.Resource == Resource && UAVStage.Access == Access && UAVStage.Layer == Layer && UAVStage.bLayered == bLayered && UAVStage.Level == Level)
760   Завершает вызов без значения
764 Если (Resource == 0)
766   Если (UAVStage.Resource != 0)
769     Если (UAVStage.Format == 0)
771       Вызывает FOpenGL::BindBufferBase(GL_SHADER_STORAGE_BUFFER, UAVIndex, 0)
772       Записывает в ContextState.StorageBufferBound значение 0
774     Иначе
776       Вызывает FOpenGL::BindImageTexture(UAVIndex, 0, 0, GL_FALSE, 0, GL_READ_WRITE, GL_R32F)
779     Записывает в UAVStage.Format значение 0
780     Записывает в UAVStage.Resource значение 0
781     Записывает в UAVStage.Access значение GL_READ_WRITE
782     Записывает в UAVStage.Layer значение 0
783     Записывает в UAVStage.bLayered значение false
784     Записывает в UAVStage.Level значение 0
787 Иначе
790   Если (Format == 0)
793     Если (UAVStage.Resource != 0 && UAVStage.Format != 0)
795       Вызывает FOpenGL::BindImageTexture(UAVIndex, 0, 0, GL_FALSE, 0, GL_READ_WRITE, GL_R32F)
798     Вызывает FOpenGL::BindBufferBase(GL_SHADER_STORAGE_BUFFER, UAVIndex, Resource)
800     Записывает в UAVStage.Format значение 0
801     Записывает в UAVStage.Resource значение Resource
802     Записывает в UAVStage.Access значение GL_READ_WRITE
803     Записывает в UAVStage.Layer значение 0
804     Записывает в UAVStage.bLayered значение false
805     Записывает в UAVStage.Level значение 0
806     Записывает в ContextState.StorageBufferBound значение Resource
808   Иначе
811     Если (UAVStage.Resource != 0 && UAVStage.Format == 0)
813       Вызывает FOpenGL::BindBufferBase(GL_SHADER_STORAGE_BUFFER, UAVIndex, 0)
814       Записывает в ContextState.StorageBufferBound значение 0
817     Вызывает check(IsImageTextureFormatSupported(Format))
819     Вызывает FOpenGL::BindImageTexture(UAVIndex, Resource, Level, bLayered ? GL_TRUE : GL_FALSE, Layer, Access, Format)
821     Записывает в UAVStage.Format значение Format
822     Записывает в UAVStage.Resource значение Resource
823     Записывает в UAVStage.Access значение Access
824     Записывает в UAVStage.Layer значение Layer
825     Записывает в UAVStage.bLayered значение bLayered
826     Записывает в UAVStage.Level значение Level
830 Объявляет — uint32 UAVBit = 1 << UAVIndex;
831 Если (Resource != 0)
833   Обновляет ContextState.ActiveUAVMask операцией |= с UAVBit
835 Иначе
837   Обновляет ContextState.ActiveUAVMask операцией &= с ~UAVBit
```

<a id="sym-1507506"></a>

## FOpenGLDynamicRHI::UpdateSRV

Source/Runtime/OpenGLDrv/Private/OpenGLCommands.cpp, строка 841 · function

```
void FOpenGLDynamicRHI::UpdateSRV(FOpenGLShaderResourceView * SRV)
```

AST · строки 841–894

```
843 Вызывает check(SRV)
845 Ветка препроцессора — #if PLATFORM_DESKTOP
846   Если (FOpenGL::GetFeatureLevel() >= ERHIFeatureLevel::SM5 && SRV->IsTexture())
848     Объявляет — FOpenGLTexture* Texture = ResourceCast(SRV->GetTexture());
850     Объявляет — uint32 ArrayIndices = 0;
851     Объявляет — uint32 MipmapLevels = 0;
853     Объявляет — GLuint SourceFBO = GetOpenGLFramebuffer(0, nullptr, &ArrayIndices, &MipmapLevels, Texture);
855     Вызывает glBindFramebuffer(GL_FRAMEBUFFER, SourceFBO)
857     Объявляет — uint32 SizeX = Texture->GetSizeX();
858     Объявляет — uint32 SizeY = Texture->GetSizeY();
860     Объявляет — uint32 MipBytes = SizeX * SizeY;
862     Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::Create(TEXT("PixelBuffer"), MipBytes, 0, EBufferUsageFlags::Dynamic);
865     Объявляет — TRefCountPtr<FOpenGLPixelBuffer> PixelBuffer = new FOpenGLPixelBuffer(nullptr, GL_PIXEL_UNPACK_BUFFER, CreateDesc, nullptr);
867     Вызывает glBindBuffer( GL_PIXEL_PACK_BUFFER, 0 )
868     Вызывает glBindBuffer( GL_PIXEL_PACK_BUFFER, PixelBuffer->Resource )
869     Вызывает glPixelStorei(GL_PACK_ALIGNMENT, 1)
870     Вызывает glReadPixels(0, 0, SizeX, SizeY, GL_STENCIL_INDEX, GL_UNSIGNED_BYTE, nullptr )
871     Вызывает glPixelStorei(GL_PACK_ALIGNMENT, 4)
872     Вызывает glBindBuffer( GL_PIXEL_PACK_BUFFER, 0 )
874     Объявляет — GLenum Target = SRV->Target;
876     Вызывает CachedSetupTextureStage(FOpenGL::GetMaxCombinedTextureImageUnits() - 1, Target, SRV->Resource, -1, 1)
878     Вызывает CachedBindBuffer(GL_PIXEL_UNPACK_BUFFER, PixelBuffer->Resource)
880     Вызывает glPixelStorei(GL_UNPACK_ROW_LENGTH, SizeX)
882     Вызывает glPixelStorei(GL_UNPACK_ALIGNMENT, 1)
883     Вызывает glTexSubImage2D(Target, 0, 0, 0, SizeX, SizeY, GL_RED_INTEGER, GL_UNSIGNED_BYTE, nullptr)
884     Вызывает glPixelStorei(GL_UNPACK_ALIGNMENT, 4)
886     Вызывает glPixelStorei(GL_UNPACK_ROW_LENGTH, 0)
888     Вызывает CachedBindBuffer(GL_PIXEL_UNPACK_BUFFER, 0)
890     Вызывает glBindFramebuffer(GL_FRAMEBUFFER, ContextState.Framebuffer)
891     Записывает в ContextState.Framebuffer значение -1
```

<a id="sym-1507507"></a>

## FOpenGLDynamicRHI::RHISetStaticUniformBuffers

Source/Runtime/OpenGLDrv/Private/OpenGLCommands.cpp, строка 896 · function

```
void FOpenGLDynamicRHI::RHISetStaticUniformBuffers(const FUniformBufferStaticBindings & InUniformBuffers)
```

AST · строки 896–904

```
898 Вызывает FMemory::Memzero(GlobalUniformBuffers.GetData(), GlobalUniformBuffers.Num() * sizeof(FRHIUniformBuffer*))
900 Цикл — for (int32 Index = 0; Index < InUniformBuffers.GetUniformBufferCount(); ++Index)
902   Записывает в GlobalUniformBuffers[InUniformBuffers.GetSlot(Index)] значение InUniformBuffers.GetUniformBuffer(Index)
```

<a id="sym-1507508"></a>

## FOpenGLDynamicRHI::RHISetStaticUniformBuffer

Source/Runtime/OpenGLDrv/Private/OpenGLCommands.cpp, строка 906 · function

```
void FOpenGLDynamicRHI::RHISetStaticUniformBuffer(FUniformBufferStaticSlot InSlot,FRHIUniformBuffer * InBuffer)
```

AST · строки 906–909

```
908 Записывает в GlobalUniformBuffers[InSlot] значение InBuffer
```

<a id="sym-1507509"></a>

## FOpenGLDynamicRHI::RHISetUniformBufferDynamicOffset

Source/Runtime/OpenGLDrv/Private/OpenGLCommands.cpp, строка 911 · function

```
void FOpenGLDynamicRHI::RHISetUniformBufferDynamicOffset(FUniformBufferStaticSlot InSlot,uint32 InOffset)
```

AST · строки 911–956

```
913 Вызывает VERIFY_GL_SCOPE()
916 Вызывает check(IsAligned(InOffset, 256u))
918 Объявляет — static const EShaderFrequency ShaderStages[2] = { SF_Vertex, SF_Pixel };
924 Объявляет — FRHIShader* Shaders[2] = { PendingState.BoundShaderState->GetVertexShader(), PendingState.BoundShaderState->GetPixelShader() };
930 Цикл — for (int32 ShaderIdx = 0; ShaderIdx < UE_ARRAY_COUNT(ShaderStages); ++ShaderIdx)
932   Объявляет — EShaderFrequency Stage = ShaderStages[ShaderIdx];
933   Объявляет — FRHIShader* Shader = Shaders[ShaderIdx];
934   Если (Shader == nullptr)
936     Переходит к следующей итерации — continue;
939   Объявляет — TArray<FUniformBufferStaticSlot> const& StaticSlots = Shader->GetStaticSlots();
941   Цикл — for (int32 BufferIndex = 0; BufferIndex < StaticSlots.Num(); ++BufferIndex)
943     Объявляет — FUniformBufferStaticSlot const& Slot = StaticSlots[BufferIndex];
944     Если (InSlot == Slot)
946       Объявляет — FRHIUniformBuffer* Buffer = PendingState.BoundUniformBuffers[Stage][BufferIndex];
947       Если (Buffer)
949         Записывает в PendingState.BoundUniformBuffersDynamicOffset[Stage][BufferIndex] значение InOffset
950         Записывает в PendingState.bAnyDirtyRealUniformBuffers[Stage] значение true
952       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1507510"></a>

## FOpenGLDynamicRHI::BindUniformBuffer

Source/Runtime/OpenGLDrv/Private/OpenGLCommands.cpp, строка 958 · function

```
void FOpenGLDynamicRHI::BindUniformBuffer(EShaderFrequency ShaderFrequency,uint32 BufferIndex,FRHIUniformBuffer * BufferRHI)
```

AST · строки 958–969

```
960 Записывает в PendingState.BoundUniformBuffers[ShaderFrequency][BufferIndex] значение BufferRHI
961 Записывает в PendingState.BoundUniformBuffersDynamicOffset[ShaderFrequency][BufferIndex] значение 0u
962 Обновляет PendingState.DirtyUniformBuffers[ShaderFrequency] операцией |= с 1 << BufferIndex
963 Записывает в PendingState.bAnyDirtyGraphicsUniformBuffers значение true
965 Если (!GUseEmulatedUniformBuffers || !((FOpenGLUniformBuffer*)BufferRHI)->bIsEmulatedUniformBuffer)
967   Записывает в PendingState.bAnyDirtyRealUniformBuffers[ShaderFrequency] значение true
```

<a id="sym-1507511"></a>

## FOpenGLResourceBinder::FOpenGLResourceBinder

Source/Runtime/OpenGLDrv/Private/OpenGLCommands.cpp, строка 982 · prototype

```
FOpenGLResourceBinder::FOpenGLResourceBinder()
```

Явное объявление · строки 982–982

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1507512"></a>

## FOpenGLResourceBinder::FOpenGLResourceBinder

Source/Runtime/OpenGLDrv/Private/OpenGLCommands.cpp, строка 983 · function

```
FOpenGLResourceBinder::FOpenGLResourceBinder(FOpenGLDynamicRHI & InRHI,EShaderFrequency InShaderFrequency,bool bInClearTextureSamplers=false)
```

AST · строки 983–989

```
984 Инициализирует — : RHI(InRHI) , ShaderFrequency(InShaderFrequency) , bClearTextureSamplers(bInClearTextureSamplers)
988 Вызывает Init()
```

<a id="sym-1507513"></a>

## FOpenGLResourceBinder::Init

Source/Runtime/OpenGLDrv/Private/OpenGLCommands.cpp, строка 991 · function

```
void FOpenGLResourceBinder::Init()
```

AST · строки 991–1029

```
993 Выбор ветви — switch (ShaderFrequency)
995   Ветка SF_Vertex
996     Записывает в ShaderStage значение CrossCompiler::SHADER_STAGE_VERTEX
997     Записывает в FirstTextureUnit значение FOpenGL::GetFirstVertexTextureUnit()
998     Записывает в MaxTextureImageUnits значение FOpenGL::GetMaxVertexTextureImageUnits()
999     Записывает в FirstUAVUnit значение FOpenGL::GetFirstVertexUAVUnit()
1000     Записывает в MaxUAVUnits значение FOpenGL::GetMaxPixelUAVUnits()
1001     Выходит из ближайшего цикла или switch — break;
1002   Ветка препроцессора — #if PLATFORM_SUPPORTS_GEOMETRY_SHADERS
1003     Ветка SF_Geometry
1004       Записывает в ShaderStage значение CrossCompiler::SHADER_STAGE_GEOMETRY
1005       Записывает в FirstTextureUnit значение FOpenGL::GetFirstGeometryTextureUnit()
1006       Записывает в MaxTextureImageUnits значение FOpenGL::GetMaxGeometryTextureImageUnits()
1007       Записывает в FirstUAVUnit значение 0
1008       Записывает в MaxUAVUnits значение 0
1009       Выходит из ближайшего цикла или switch — break;
1011   Ветка SF_Pixel
1012     Записывает в ShaderStage значение CrossCompiler::SHADER_STAGE_PIXEL
1013     Записывает в FirstTextureUnit значение FOpenGL::GetFirstPixelTextureUnit()
1014     Записывает в MaxTextureImageUnits значение FOpenGL::GetMaxTextureImageUnits()
1015     Записывает в FirstUAVUnit значение FOpenGL::GetFirstPixelUAVUnit()
1016     Записывает в MaxUAVUnits значение FOpenGL::GetMaxPixelUAVUnits()
1017     Выходит из ближайшего цикла или switch — break;
1018   Ветка SF_Compute
1019     Записывает в ShaderStage значение CrossCompiler::SHADER_STAGE_COMPUTE
1020     Записывает в FirstTextureUnit значение FOpenGL::GetFirstComputeTextureUnit()
1021     Записывает в MaxTextureImageUnits значение FOpenGL::GetMaxComputeTextureImageUnits()
1022     Записывает в FirstUAVUnit значение FOpenGL::GetFirstComputeUAVUnit()
1023     Записывает в MaxUAVUnits значение FOpenGL::GetMaxComputeUAVUnits()
1024     Выходит из ближайшего цикла или switch — break;
1025   Ветка default
1026     Вызывает checkf(0, TEXT("Undefined FRHIShader Type %d!"), (int32)ShaderFrequency)
1027     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1507514"></a>

## FOpenGLResourceBinder::SetUAV

Source/Runtime/OpenGLDrv/Private/OpenGLCommands.cpp, строка 1031 · function

```
void FOpenGLResourceBinder::SetUAV(FRHIUnorderedAccessView * RHIUAV,uint8 Index)
```

AST · строки 1031–1058

```
1033 Вызывает ensureMsgf(Index < MaxUAVUnits , TEXT("Using more %s image units (%d) than allowed (%d) on a shader unit!") , GetShaderFrequencyString(ShaderFrequency, false) , Index , MaxUAVUnits )
1040 Объявляет — const GLint UAVIndex = FirstUAVUnit + Index;
1042 Если (FOpenGLUnorderedAccessView* UAV = FOpenGLDynamicRHI::ResourceCast(RHIUAV))
1044   Если (UAV->Resource)
1046     Объявляет — const GLenum Access = (ShaderFrequency == SF_Compute) ? GL_READ_WRITE : GL_WRITE_ONLY;
1047     Вызывает RHI.InternalSetShaderImageUAV(UAVIndex, UAV->Format, UAV->Resource, UAV->IsLayered(), UAV->GetLayer(), Access, UAV->Level)
1049   Иначе
1051     Вызывает RHI.InternalSetShaderBufferUAV(UAVIndex, UAV->BufferResource)
1054 Иначе
1056   Вызывает RHI.InternalSetShaderBufferUAV(UAVIndex, 0)
```

<a id="sym-1507515"></a>

## FOpenGLResourceBinder::SetSRV

Source/Runtime/OpenGLDrv/Private/OpenGLCommands.cpp, строка 1060 · function

```
void FOpenGLResourceBinder::SetSRV(FRHIShaderResourceView * RHISRV,uint8 Index)
```

AST · строки 1060–1086

```
1062 Вызывает ensureMsgf(Index < MaxTextureImageUnits , TEXT("Using more %s texture units (%d) than allowed (%d) on a shader unit!") , GetShaderFrequencyString(ShaderFrequency, false) , Index , MaxTextureImageUnits )
1069 Если (FOpenGLShaderResourceView* SRV = FOpenGLDynamicRHI::ResourceCast(RHISRV))
1071   Если (SRV->Target == GL_SHADER_STORAGE_BUFFER)
1073     Вызывает RHI.InternalSetShaderBufferUAV(FirstUAVUnit + Index, SRV->Resource)
1075   Иначе
1077     Вызывает RHI.InternalSetShaderTexture(nullptr, SRV, FirstTextureUnit + Index, SRV->Target, SRV->Resource, 1, SRV->LimitMip)
1078     Вызывает SetSampler(RHI.GetPointSamplerState(), Index)
1081 Иначе
1083   Вызывает RHI.InternalSetShaderTexture(nullptr, nullptr, FirstTextureUnit + Index, GL_TEXTURE_BUFFER, 0, 0, -1)
1084   Вызывает SetSampler(RHI.GetPointSamplerState(), Index)
```

<a id="sym-1507516"></a>

## FOpenGLResourceBinder::SetTexture

Source/Runtime/OpenGLDrv/Private/OpenGLCommands.cpp, строка 1088 · function

```
void FOpenGLResourceBinder::SetTexture(FRHITexture * TextureRHI,uint8 Index)
```

AST · строки 1088–1111

```
1090 Вызывает ensureMsgf(Index < MaxTextureImageUnits , TEXT("Using more %s texture units (%d) than allowed (%d) on a shader unit!") , GetShaderFrequencyString(ShaderFrequency, false) , Index , MaxTextureImageUnits )
1097 Если (FOpenGLTexture* Texture = FOpenGLDynamicRHI::ResourceCast(TextureRHI))
1099   Вызывает RHI.InternalSetShaderTexture(Texture, nullptr, FirstTextureUnit + Index, Texture->Target, Texture->GetResource(), Texture->GetNumMips(), -1)
1101 Иначе
1103   Вызывает RHI.InternalSetShaderTexture(nullptr, nullptr, FirstTextureUnit + Index, 0, 0, 0, -1)
1106 Если (bClearTextureSamplers)
1109   Вызывает RHI.InternalSetSamplerStates(FirstTextureUnit + Index, nullptr)
```

<a id="sym-1507517"></a>

## FOpenGLResourceBinder::SetSampler

Source/Runtime/OpenGLDrv/Private/OpenGLCommands.cpp, строка 1113 · function

```
void FOpenGLResourceBinder::SetSampler(FRHISamplerState * Sampler,uint8 Index)
```

AST · строки 1113–1116

```
1115 Вызывает RHI.InternalSetSamplerStates(FirstTextureUnit + Index, FOpenGLDynamicRHI::ResourceCast(Sampler))
```

<a id="sym-1507518"></a>

## FOpenGLResourceBinder::SetResourceCollection

Source/Runtime/OpenGLDrv/Private/OpenGLCommands.cpp, строка 1119 · function

```
void FOpenGLResourceBinder::SetResourceCollection(FRHIResourceCollection * ResourceCollection,uint32 Index)
```

Передаёт управление checkNoEntry без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1119–1122

```
1121 Вызывает checkNoEntry()
```

<a id="sym-1507519"></a>

## FOpenGLDynamicRHI::SetShaderParametersCommon

Source/Runtime/OpenGLDrv/Private/OpenGLCommands.cpp, строка 1126 · function

```
void FOpenGLDynamicRHI::SetShaderParametersCommon(EShaderFrequency ShaderFrequency,TConstArrayView<uint8> InParametersData,TConstArrayView<FRHIShaderParameter> InParameters,TConstArrayView<FRHIShaderParameterResource> InResourceParameters)
```

AST · строки 1126–1170

```
1128 Объявляет — FOpenGLResourceBinder Binder(*this, ShaderFrequency);
1130 Если (InParameters.Num())
1132   Перебор — for (const FRHIShaderParameter& Parameter : InParameters)
1134     Вызывает PendingState.ShaderParameters[Binder.ShaderStage].Set(Parameter.BufferIndex, Parameter.BaseIndex, Parameter.ByteSize, &InParametersData[Parameter.ByteOffset])
1135     Записывает в PendingState.LinkedProgramAndDirtyFlag значение nullptr
1139 Перебор — for (const FRHIShaderParameterResource& Parameter : InResourceParameters)
1141   Если (Parameter.Type == FRHIShaderParameterResource::EType::UnorderedAccessView)
1143     Вызывает Binder.SetUAV(static_cast<FRHIUnorderedAccessView*>(Parameter.Resource), Parameter.Index)
1147 Перебор — for (const FRHIShaderParameterResource& Parameter : InResourceParameters)
1149   Выбор ветви — switch (Parameter.Type)
1151     Ветка FRHIShaderParameterResource::EType::Texture
1152       Вызывает Binder.SetTexture(static_cast<FRHITexture*>(Parameter.Resource), Parameter.Index)
1153       Выходит из ближайшего цикла или switch — break;
1154     Ветка FRHIShaderParameterResource::EType::ResourceView
1155       Вызывает Binder.SetSRV(static_cast<FRHIShaderResourceView*>(Parameter.Resource), Parameter.Index)
1156       Выходит из ближайшего цикла или switch — break;
1157     Ветка FRHIShaderParameterResource::EType::UnorderedAccessView
1158       Выходит из ближайшего цикла или switch — break;
1159     Ветка FRHIShaderParameterResource::EType::Sampler
1160       Вызывает Binder.SetSampler(static_cast<FRHISamplerState*>(Parameter.Resource), Parameter.Index)
1161       Выходит из ближайшего цикла или switch — break;
1162     Ветка FRHIShaderParameterResource::EType::UniformBuffer
1163       Вызывает BindUniformBuffer(Binder.ShaderFrequency, Parameter.Index, static_cast<FRHIUniformBuffer*>(Parameter.Resource))
1164       Выходит из ближайшего цикла или switch — break;
1165     Ветка default
1166       Вызывает checkf(false, TEXT("Unhandled resource type?"))
1167       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1507520"></a>

## FOpenGLDynamicRHI::RHISetShaderParameters

Source/Runtime/OpenGLDrv/Private/OpenGLCommands.cpp, строка 1172 · function

```
void FOpenGLDynamicRHI::RHISetShaderParameters(FRHIGraphicsShader * Shader,TConstArrayView<uint8> InParametersData,TConstArrayView<FRHIShaderParameter> InParameters,TConstArrayView<FRHIShaderParameterResource> InResourceParameters,TConstArrayView<FRHIShaderParameterResource> InBindlessParameters)
```

AST · строки 1172–1184

```
1174 Вызывает VERIFY_GL_SCOPE()
1175 Если (ValidateShader(Shader))
1177   Вызывает SetShaderParametersCommon( Shader->GetFrequency() , InParametersData , InParameters , InResourceParameters )
```

<a id="sym-1507521"></a>

## FOpenGLDynamicRHI::RHISetShaderParameters

Source/Runtime/OpenGLDrv/Private/OpenGLCommands.cpp, строка 1186 · function

```
void FOpenGLDynamicRHI::RHISetShaderParameters(FRHIComputeShader * Shader,TConstArrayView<uint8> InParametersData,TConstArrayView<FRHIShaderParameter> InParameters,TConstArrayView<FRHIShaderParameterResource> InResourceParameters,TConstArrayView<FRHIShaderParameterResource> InBindlessParameters)
```

AST · строки 1186–1198

```
1188 Вызывает VERIFY_GL_SCOPE()
1189 Если (ValidateShader(Shader))
1191   Вызывает SetShaderParametersCommon( SF_Compute , InParametersData , InParameters , InResourceParameters )
```

<a id="sym-1507522"></a>

## FOpenGLDynamicRHI::SetShaderUnbindsCommon

Source/Runtime/OpenGLDrv/Private/OpenGLCommands.cpp, строка 1200 · function

```
void FOpenGLDynamicRHI::SetShaderUnbindsCommon(EShaderFrequency ShaderFrequency,TConstArrayView<FRHIShaderParameterUnbind> InUnbinds)
```

AST · строки 1200–1219

```
1202 Объявляет — FOpenGLResourceBinder Binder(*this, ShaderFrequency);
1204 Перебор — for (const FRHIShaderParameterUnbind& Unbind : InUnbinds)
1206   Выбор ветви — switch (Unbind.Type)
1208     Ветка FRHIShaderParameterUnbind::EType::ResourceView
1209       Вызывает Binder.SetSRV(nullptr, Unbind.Index)
1210       Выходит из ближайшего цикла или switch — break;
1211     Ветка FRHIShaderParameterUnbind::EType::UnorderedAccessView
1212       Вызывает Binder.SetUAV(nullptr, Unbind.Index)
1213       Выходит из ближайшего цикла или switch — break;
1214     Ветка default
1215       Вызывает checkf(false, TEXT("Unhandled unbind resource type?"))
1216       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1507523"></a>

## FOpenGLDynamicRHI::RHISetShaderUnbinds

Source/Runtime/OpenGLDrv/Private/OpenGLCommands.cpp, строка 1221 · function

```
void FOpenGLDynamicRHI::RHISetShaderUnbinds(FRHIComputeShader * Shader,TConstArrayView<FRHIShaderParameterUnbind> InUnbinds)
```

AST · строки 1221–1228

```
1223 Вызывает VERIFY_GL_SCOPE()
1224 Если (ValidateShader(Shader))
1226   Вызывает SetShaderUnbindsCommon(SF_Compute, InUnbinds)
```

<a id="sym-1507524"></a>

## FOpenGLDynamicRHI::RHISetShaderUnbinds

Source/Runtime/OpenGLDrv/Private/OpenGLCommands.cpp, строка 1230 · function

```
void FOpenGLDynamicRHI::RHISetShaderUnbinds(FRHIGraphicsShader * Shader,TConstArrayView<FRHIShaderParameterUnbind> InUnbinds)
```

AST · строки 1230–1237

```
1232 Вызывает VERIFY_GL_SCOPE()
1233 Если (ValidateShader(Shader))
1235   Вызывает SetShaderUnbindsCommon(Shader->GetFrequency(), InUnbinds)
```

<a id="sym-1507525"></a>

## FOpenGLDynamicRHI::RHISetDepthStencilState

Source/Runtime/OpenGLDrv/Private/OpenGLCommands.cpp, строка 1239 · function

```
void FOpenGLDynamicRHI::RHISetDepthStencilState(FRHIDepthStencilState * NewStateRHI,uint32 StencilRef)
```

AST · строки 1239–1245

```
1241 Вызывает VERIFY_GL_SCOPE()
1242 Объявляет — FOpenGLDepthStencilState* NewState = ResourceCast(NewStateRHI);
1243 Записывает в PendingState.DepthStencilState значение NewState->Data
1244 Записывает в PendingState.StencilRef значение StencilRef
```

<a id="sym-1507526"></a>

## FOpenGLDynamicRHI::RHISetStencilRef

Source/Runtime/OpenGLDrv/Private/OpenGLCommands.cpp, строка 1247 · function

```
void FOpenGLDynamicRHI::RHISetStencilRef(uint32 StencilRef)
```

AST · строки 1247–1251

```
1249 Вызывает VERIFY_GL_SCOPE()
1250 Записывает в PendingState.StencilRef значение StencilRef
```

<a id="sym-1507527"></a>

## FOpenGLDynamicRHI::UpdateDepthStencilStateInOpenGLContext

Source/Runtime/OpenGLDrv/Private/OpenGLCommands.cpp, строка 1253 · function

```
void FOpenGLDynamicRHI::UpdateDepthStencilStateInOpenGLContext()
```

AST · строки 1253–1388

```
1255 Вызывает VERIFY_GL_SCOPE()
1256 Если (ContextState.DepthStencilState.bZEnable != PendingState.DepthStencilState.bZEnable)
1258   Если (PendingState.DepthStencilState.bZEnable)
1260     Вызывает glEnable(GL_DEPTH_TEST)
1262   Иначе
1264     Вызывает glDisable(GL_DEPTH_TEST)
1266   Записывает в ContextState.DepthStencilState.bZEnable значение PendingState.DepthStencilState.bZEnable
1269 Если (ContextState.DepthStencilState.bZWriteEnable != PendingState.DepthStencilState.bZWriteEnable)
1271   Вызывает glDepthMask(PendingState.DepthStencilState.bZWriteEnable)
1272   Записывает в ContextState.DepthStencilState.bZWriteEnable значение PendingState.DepthStencilState.bZWriteEnable
1275 Если (PendingState.DepthStencilState.bZEnable)
1277   Если (ContextState.DepthStencilState.ZFunc != PendingState.DepthStencilState.ZFunc)
1279     Вызывает glDepthFunc(PendingState.DepthStencilState.ZFunc)
1280     Записывает в ContextState.DepthStencilState.ZFunc значение PendingState.DepthStencilState.ZFunc
1284 Если (ContextState.DepthStencilState.bStencilEnable != PendingState.DepthStencilState.bStencilEnable)
1286   Если (PendingState.DepthStencilState.bStencilEnable)
1288     Вызывает glEnable(GL_STENCIL_TEST)
1290   Иначе
1292     Вызывает glDisable(GL_STENCIL_TEST)
1294   Записывает в ContextState.DepthStencilState.bStencilEnable значение PendingState.DepthStencilState.bStencilEnable
1299 Если (ContextState.DepthStencilState.bTwoSidedStencilMode != PendingState.DepthStencilState.bTwoSidedStencilMode)
1303   Записывает в ContextState.DepthStencilState.StencilFunc значение 0xFFFF
1304   Записывает в ContextState.DepthStencilState.StencilFail значение 0xFFFF
1305   Записывает в ContextState.DepthStencilState.StencilZFail значение 0xFFFF
1306   Записывает в ContextState.DepthStencilState.StencilPass значение 0xFFFF
1307   Записывает в ContextState.DepthStencilState.CCWStencilFunc значение 0xFFFF
1308   Записывает в ContextState.DepthStencilState.CCWStencilFail значение 0xFFFF
1309   Записывает в ContextState.DepthStencilState.CCWStencilZFail значение 0xFFFF
1310   Записывает в ContextState.DepthStencilState.CCWStencilPass значение 0xFFFF
1311   Записывает в ContextState.DepthStencilState.StencilReadMask значение 0xFFFF
1313   Записывает в ContextState.DepthStencilState.bTwoSidedStencilMode значение PendingState.DepthStencilState.bTwoSidedStencilMode
1316 Если (PendingState.DepthStencilState.bStencilEnable)
1318   Если (PendingState.DepthStencilState.bTwoSidedStencilMode)
1320     Если (ContextState.DepthStencilState.StencilFunc != PendingState.DepthStencilState.StencilFunc || ContextState.StencilRef != PendingState.StencilRef || ContextState.DepthStencilState.StencilReadMask != PendingState.DepthStencilState.StencilReadMask)
1324       Вызывает glStencilFuncSeparate(GL_BACK, PendingState.DepthStencilState.StencilFunc, PendingState.StencilRef, PendingState.DepthStencilState.StencilReadMask)
1325       Записывает в ContextState.DepthStencilState.StencilFunc значение PendingState.DepthStencilState.StencilFunc
1328     Если (ContextState.DepthStencilState.StencilFail != PendingState.DepthStencilState.StencilFail || ContextState.DepthStencilState.StencilZFail != PendingState.DepthStencilState.StencilZFail || ContextState.DepthStencilState.StencilPass != PendingState.DepthStencilState.StencilPass)
1332       Вызывает glStencilOpSeparate(GL_BACK, PendingState.DepthStencilState.StencilFail, PendingState.DepthStencilState.StencilZFail, PendingState.DepthStencilState.StencilPass)
1333       Записывает в ContextState.DepthStencilState.StencilFail значение PendingState.DepthStencilState.StencilFail
1334       Записывает в ContextState.DepthStencilState.StencilZFail значение PendingState.DepthStencilState.StencilZFail
1335       Записывает в ContextState.DepthStencilState.StencilPass значение PendingState.DepthStencilState.StencilPass
1338     Если (ContextState.DepthStencilState.CCWStencilFunc != PendingState.DepthStencilState.CCWStencilFunc || ContextState.StencilRef != PendingState.StencilRef || ContextState.DepthStencilState.StencilReadMask != PendingState.DepthStencilState.StencilReadMask)
1342       Вызывает glStencilFuncSeparate(GL_FRONT, PendingState.DepthStencilState.CCWStencilFunc, PendingState.StencilRef, PendingState.DepthStencilState.StencilReadMask)
1343       Записывает в ContextState.DepthStencilState.CCWStencilFunc значение PendingState.DepthStencilState.CCWStencilFunc
1346     Если (ContextState.DepthStencilState.CCWStencilFail != PendingState.DepthStencilState.CCWStencilFail || ContextState.DepthStencilState.CCWStencilZFail != PendingState.DepthStencilState.CCWStencilZFail || ContextState.DepthStencilState.CCWStencilPass != PendingState.DepthStencilState.CCWStencilPass)
1350       Вызывает glStencilOpSeparate(GL_FRONT, PendingState.DepthStencilState.CCWStencilFail, PendingState.DepthStencilState.CCWStencilZFail, PendingState.DepthStencilState.CCWStencilPass)
1351       Записывает в ContextState.DepthStencilState.CCWStencilFail значение PendingState.DepthStencilState.CCWStencilFail
1352       Записывает в ContextState.DepthStencilState.CCWStencilZFail значение PendingState.DepthStencilState.CCWStencilZFail
1353       Записывает в ContextState.DepthStencilState.CCWStencilPass значение PendingState.DepthStencilState.CCWStencilPass
1356     Записывает в ContextState.DepthStencilState.StencilReadMask значение PendingState.DepthStencilState.StencilReadMask
1357     Записывает в ContextState.StencilRef значение PendingState.StencilRef
1359   Иначе
1361     Если (ContextState.DepthStencilState.StencilFunc != PendingState.DepthStencilState.StencilFunc || ContextState.StencilRef != PendingState.StencilRef || ContextState.DepthStencilState.StencilReadMask != PendingState.DepthStencilState.StencilReadMask)
1365       Вызывает glStencilFunc(PendingState.DepthStencilState.StencilFunc, PendingState.StencilRef, PendingState.DepthStencilState.StencilReadMask)
1366       Записывает в ContextState.DepthStencilState.StencilFunc значение PendingState.DepthStencilState.StencilFunc
1367       Записывает в ContextState.DepthStencilState.StencilReadMask значение PendingState.DepthStencilState.StencilReadMask
1368       Записывает в ContextState.StencilRef значение PendingState.StencilRef
1371     Если (ContextState.DepthStencilState.StencilFail != PendingState.DepthStencilState.StencilFail || ContextState.DepthStencilState.StencilZFail != PendingState.DepthStencilState.StencilZFail || ContextState.DepthStencilState.StencilPass != PendingState.DepthStencilState.StencilPass)
1375       Вызывает glStencilOp(PendingState.DepthStencilState.StencilFail, PendingState.DepthStencilState.StencilZFail, PendingState.DepthStencilState.StencilPass)
1376       Записывает в ContextState.DepthStencilState.StencilFail значение PendingState.DepthStencilState.StencilFail
1377       Записывает в ContextState.DepthStencilState.StencilZFail значение PendingState.DepthStencilState.StencilZFail
1378       Записывает в ContextState.DepthStencilState.StencilPass значение PendingState.DepthStencilState.StencilPass
1382   Если (ContextState.DepthStencilState.StencilWriteMask != PendingState.DepthStencilState.StencilWriteMask)
1384     Вызывает glStencilMask(PendingState.DepthStencilState.StencilWriteMask)
1385     Записывает в ContextState.DepthStencilState.StencilWriteMask значение PendingState.DepthStencilState.StencilWriteMask
```

<a id="sym-1507528"></a>

## FOpenGLDynamicRHI::SetPendingBlendStateForActiveRenderTargets

Source/Runtime/OpenGLDrv/Private/OpenGLCommands.cpp, строка 1390 · function

```
void FOpenGLDynamicRHI::SetPendingBlendStateForActiveRenderTargets()
```

AST · строки 1390–1613

```
1392 Вызывает VERIFY_GL_SCOPE()
1394 Объявляет — bool bABlendWasSet = false;
1395 Объявляет — bool bMSAAEnabled = false;
1400 Цикл — for (uint32 RenderTargetIndex = 0;RenderTargetIndex < MaxSimultaneousRenderTargets; ++RenderTargetIndex)
1402   Если (PendingState.RenderTargets[RenderTargetIndex] == 0)
1405     Переходит к следующей итерации — continue;
1407   Иначе
1407     Если (RenderTargetIndex == 0)
1409       Объявляет — FOpenGLTexture* RenderTarget2D = PendingState.RenderTargets[RenderTargetIndex];
1410       Записывает в bMSAAEnabled значение PendingState.NumRenderingSamples > 1 || RenderTarget2D->IsMultisampled()
1413   Объявляет — const FOpenGLBlendStateData::FRenderTarget& RenderTargetBlendState = PendingState.BlendState.RenderTargets[RenderTargetIndex];
1414   Объявляет — FOpenGLBlendStateData::FRenderTarget& CachedRenderTargetBlendState = ContextState.BlendState.RenderTargets[RenderTargetIndex];
1416   Если (CachedRenderTargetBlendState.bAlphaBlendEnable != RenderTargetBlendState.bAlphaBlendEnable)
1418     Если (RenderTargetBlendState.bAlphaBlendEnable)
1420       Вызывает FOpenGL::EnableIndexed(GL_BLEND,RenderTargetIndex)
1422     Иначе
1424       Вызывает FOpenGL::DisableIndexed(GL_BLEND,RenderTargetIndex)
1426     Записывает в CachedRenderTargetBlendState.bAlphaBlendEnable значение RenderTargetBlendState.bAlphaBlendEnable
1429   Если (RenderTargetBlendState.bAlphaBlendEnable)
1431     Если ( FOpenGL::SupportsSeparateAlphaBlend() )
1434       Если (RenderTargetBlendState.bSeparateAlphaBlendEnable)
1436         Если (CachedRenderTargetBlendState.ColorSourceBlendFactor != RenderTargetBlendState.ColorSourceBlendFactor || CachedRenderTargetBlendState.ColorDestBlendFactor != RenderTargetBlendState.ColorDestBlendFactor || CachedRenderTargetBlendState.AlphaSourceBlendFactor != RenderTargetBlendState.AlphaSourceBlendFactor || CachedRenderTargetBlendState.AlphaDestBlendFactor != RenderTargetBlendState.AlphaDestBlendFactor)
1441           Вызывает FOpenGL::BlendFuncSeparatei( RenderTargetIndex, RenderTargetBlendState.ColorSourceBlendFactor, RenderTargetBlendState.ColorDestBlendFactor, RenderTargetBlendState.AlphaSourceBlendFactor, RenderTargetBlendState.AlphaDestBlendFactor )
1448         Если (CachedRenderTargetBlendState.ColorBlendOperation != RenderTargetBlendState.ColorBlendOperation || CachedRenderTargetBlendState.AlphaBlendOperation != RenderTargetBlendState.AlphaBlendOperation)
1451           Вызывает FOpenGL::BlendEquationSeparatei( RenderTargetIndex, RenderTargetBlendState.ColorBlendOperation, RenderTargetBlendState.AlphaBlendOperation )
1458       Иначе
1460         Если (CachedRenderTargetBlendState.ColorSourceBlendFactor != RenderTargetBlendState.ColorSourceBlendFactor || CachedRenderTargetBlendState.ColorDestBlendFactor != RenderTargetBlendState.ColorDestBlendFactor || CachedRenderTargetBlendState.AlphaSourceBlendFactor != RenderTargetBlendState.AlphaSourceBlendFactor || CachedRenderTargetBlendState.AlphaDestBlendFactor != RenderTargetBlendState.AlphaDestBlendFactor)
1465           Вызывает FOpenGL::BlendFunci(RenderTargetIndex, RenderTargetBlendState.ColorSourceBlendFactor, RenderTargetBlendState.ColorDestBlendFactor)
1468         Если (CachedRenderTargetBlendState.ColorBlendOperation != RenderTargetBlendState.ColorBlendOperation)
1470           Вызывает FOpenGL::BlendEquationi(RenderTargetIndex, RenderTargetBlendState.ColorBlendOperation)
1474       Записывает в CachedRenderTargetBlendState.bSeparateAlphaBlendEnable значение RenderTargetBlendState.bSeparateAlphaBlendEnable
1475       Записывает в CachedRenderTargetBlendState.ColorBlendOperation значение RenderTargetBlendState.ColorBlendOperation
1476       Записывает в CachedRenderTargetBlendState.ColorSourceBlendFactor значение RenderTargetBlendState.ColorSourceBlendFactor
1477       Записывает в CachedRenderTargetBlendState.ColorDestBlendFactor значение RenderTargetBlendState.ColorDestBlendFactor
1478       Если ( RenderTargetBlendState.bSeparateAlphaBlendEnable )
1480         Записывает в CachedRenderTargetBlendState.AlphaSourceBlendFactor значение RenderTargetBlendState.AlphaSourceBlendFactor
1481         Записывает в CachedRenderTargetBlendState.AlphaDestBlendFactor значение RenderTargetBlendState.AlphaDestBlendFactor
1483       Иначе
1485         Записывает в CachedRenderTargetBlendState.AlphaSourceBlendFactor значение RenderTargetBlendState.ColorSourceBlendFactor
1486         Записывает в CachedRenderTargetBlendState.AlphaDestBlendFactor значение RenderTargetBlendState.ColorDestBlendFactor
1489     Иначе
1491       Если ( bABlendWasSet )
1494         Если ( CachedRenderTargetBlendState.bSeparateAlphaBlendEnable != RenderTargetBlendState.bSeparateAlphaBlendEnable || CachedRenderTargetBlendState.ColorBlendOperation != RenderTargetBlendState.ColorBlendOperation || CachedRenderTargetBlendState.ColorSourceBlendFactor != RenderTargetBlendState.ColorSourceBlendFactor || CachedRenderTargetBlendState.ColorDestBlendFactor != RenderTargetBlendState.ColorDestBlendFactor || ( RenderTargetBlendState.bSeparateAlphaBlendEnable && ( CachedRenderTargetBlendState.AlphaSourceBlendFactor != RenderTargetBlendState.AlphaSourceBlendFactor || CachedRenderTargetBlendState.AlphaDestBlendFactor != RenderTargetBlendState.AlphaDestBlendFactor ) ) )
1504           Вызывает UE_LOGF(LogRHI, Fatal, "OpenGL state on draw requires setting different blend operation or factors to different render targets. This is not supported on Mac OS X!")
1506       Иначе
1509         Если (RenderTargetBlendState.bSeparateAlphaBlendEnable)
1511           Если (CachedRenderTargetBlendState.ColorSourceBlendFactor != RenderTargetBlendState.ColorSourceBlendFactor || CachedRenderTargetBlendState.ColorDestBlendFactor != RenderTargetBlendState.ColorDestBlendFactor || CachedRenderTargetBlendState.AlphaSourceBlendFactor != RenderTargetBlendState.AlphaSourceBlendFactor || CachedRenderTargetBlendState.AlphaDestBlendFactor != RenderTargetBlendState.AlphaDestBlendFactor)
1516             Вызывает glBlendFuncSeparate( RenderTargetBlendState.ColorSourceBlendFactor, RenderTargetBlendState.ColorDestBlendFactor, RenderTargetBlendState.AlphaSourceBlendFactor, RenderTargetBlendState.AlphaDestBlendFactor )
1522           Если (CachedRenderTargetBlendState.ColorBlendOperation != RenderTargetBlendState.ColorBlendOperation || CachedRenderTargetBlendState.AlphaBlendOperation != RenderTargetBlendState.AlphaBlendOperation)
1525             Вызывает glBlendEquationSeparate( RenderTargetBlendState.ColorBlendOperation, RenderTargetBlendState.AlphaBlendOperation )
1531         Иначе
1533           Если (CachedRenderTargetBlendState.ColorSourceBlendFactor != RenderTargetBlendState.ColorSourceBlendFactor || CachedRenderTargetBlendState.ColorDestBlendFactor != RenderTargetBlendState.ColorDestBlendFactor || CachedRenderTargetBlendState.AlphaSourceBlendFactor != RenderTargetBlendState.AlphaSourceBlendFactor || CachedRenderTargetBlendState.AlphaDestBlendFactor != RenderTargetBlendState.AlphaDestBlendFactor)
1538             Вызывает glBlendFunc(RenderTargetBlendState.ColorSourceBlendFactor, RenderTargetBlendState.ColorDestBlendFactor)
1541           Если (CachedRenderTargetBlendState.ColorBlendOperation != RenderTargetBlendState.ColorBlendOperation || CachedRenderTargetBlendState.AlphaBlendOperation != RenderTargetBlendState.ColorBlendOperation)
1544             Вызывает glBlendEquation(RenderTargetBlendState.ColorBlendOperation)
1549         Цикл — for(uint32 RenderTargetIndex2 = 0; RenderTargetIndex2 < MaxSimultaneousRenderTargets; ++RenderTargetIndex2 )
1551           Объявляет — FOpenGLBlendStateData::FRenderTarget& CachedRenderTargetBlendState2 = ContextState.BlendState.RenderTargets[RenderTargetIndex2];
1552           Записывает в CachedRenderTargetBlendState2.bSeparateAlphaBlendEnable значение RenderTargetBlendState.bSeparateAlphaBlendEnable
1553           Записывает в CachedRenderTargetBlendState2.ColorBlendOperation значение RenderTargetBlendState.ColorBlendOperation
1554           Записывает в CachedRenderTargetBlendState2.ColorSourceBlendFactor значение RenderTargetBlendState.ColorSourceBlendFactor
1555           Записывает в CachedRenderTargetBlendState2.ColorDestBlendFactor значение RenderTargetBlendState.ColorDestBlendFactor
1556           Если ( RenderTargetBlendState.bSeparateAlphaBlendEnable )
1558             Записывает в CachedRenderTargetBlendState2.AlphaBlendOperation значение RenderTargetBlendState.AlphaBlendOperation
1559             Записывает в CachedRenderTargetBlendState2.AlphaSourceBlendFactor значение RenderTargetBlendState.AlphaSourceBlendFactor
1560             Записывает в CachedRenderTargetBlendState2.AlphaDestBlendFactor значение RenderTargetBlendState.AlphaDestBlendFactor
1561             Записывает в CachedRenderTargetBlendState2.AlphaBlendOperation значение RenderTargetBlendState.AlphaBlendOperation
1563           Иначе
1565             Записывает в CachedRenderTargetBlendState2.AlphaBlendOperation значение RenderTargetBlendState.ColorBlendOperation
1566             Записывает в CachedRenderTargetBlendState2.AlphaSourceBlendFactor значение RenderTargetBlendState.ColorSourceBlendFactor
1567             Записывает в CachedRenderTargetBlendState2.AlphaDestBlendFactor значение RenderTargetBlendState.ColorDestBlendFactor
1568             Записывает в CachedRenderTargetBlendState2.AlphaBlendOperation значение RenderTargetBlendState.ColorBlendOperation
1572         Записывает в bABlendWasSet значение true
1577   Записывает в CachedRenderTargetBlendState.bSeparateAlphaBlendEnable значение RenderTargetBlendState.bSeparateAlphaBlendEnable
1579   Если (CachedRenderTargetBlendState.ColorWriteMaskR != RenderTargetBlendState.ColorWriteMaskR || CachedRenderTargetBlendState.ColorWriteMaskG != RenderTargetBlendState.ColorWriteMaskG || CachedRenderTargetBlendState.ColorWriteMaskB != RenderTargetBlendState.ColorWriteMaskB || CachedRenderTargetBlendState.ColorWriteMaskA != RenderTargetBlendState.ColorWriteMaskA)
1584     Вызывает FOpenGL::ColorMaskIndexed( RenderTargetIndex, RenderTargetBlendState.ColorWriteMaskR, RenderTargetBlendState.ColorWriteMaskG, RenderTargetBlendState.ColorWriteMaskB, RenderTargetBlendState.ColorWriteMaskA )
1592     Записывает в CachedRenderTargetBlendState.ColorWriteMaskR значение RenderTargetBlendState.ColorWriteMaskR
1593     Записывает в CachedRenderTargetBlendState.ColorWriteMaskG значение RenderTargetBlendState.ColorWriteMaskG
1594     Записывает в CachedRenderTargetBlendState.ColorWriteMaskB значение RenderTargetBlendState.ColorWriteMaskB
1595     Записывает в CachedRenderTargetBlendState.ColorWriteMaskA значение RenderTargetBlendState.ColorWriteMaskA
1599 Записывает в PendingState.bAlphaToCoverageEnabled значение bMSAAEnabled && PendingState.BlendState.bUseAlphaToCoverage
1600 Если (PendingState.bAlphaToCoverageEnabled != ContextState.bAlphaToCoverageEnabled)
1602   Если (PendingState.bAlphaToCoverageEnabled)
1604     Вызывает glEnable(GL_SAMPLE_ALPHA_TO_COVERAGE)
1606   Иначе
1608     Вызывает glDisable(GL_SAMPLE_ALPHA_TO_COVERAGE)
1611   Записывает в ContextState.bAlphaToCoverageEnabled значение PendingState.bAlphaToCoverageEnabled
```

<a id="sym-1507529"></a>

## FOpenGLDynamicRHI::RHISetBlendState

Source/Runtime/OpenGLDrv/Private/OpenGLCommands.cpp, строка 1615 · function

```
void FOpenGLDynamicRHI::RHISetBlendState(FRHIBlendState * NewStateRHI,const FLinearColor & BlendFactor)
```

AST · строки 1615–1620

```
1617 Вызывает VERIFY_GL_SCOPE()
1618 Объявляет — FOpenGLBlendState* NewState = ResourceCast(NewStateRHI);
1619 Вызывает FMemory::Memcpy(&PendingState.BlendState,&(NewState->Data),sizeof(FOpenGLBlendStateData))
```

<a id="sym-1507530"></a>

## FOpenGLDynamicRHI::SetRenderTargets

Source/Runtime/OpenGLDrv/Private/OpenGLCommands.cpp, строка 1622 · function

```
void FOpenGLDynamicRHI::SetRenderTargets(uint32 NumSimultaneousRenderTargets,const FRHIRenderTargetView * NewRenderTargetsRHI,const FRHIDepthRenderTargetView * NewDepthStencilTargetRHI)
```

AST · строки 1622–1690

```
1627 Вызывает VERIFY_GL_SCOPE()
1628 Вызывает check(NumSimultaneousRenderTargets <= MaxSimultaneousRenderTargets)
1630 Вызывает FMemory::Memset(PendingState.RenderTargets,0,sizeof(PendingState.RenderTargets))
1631 Вызывает FMemory::Memset(PendingState.RenderTargetMipmapLevels,0,sizeof(PendingState.RenderTargetMipmapLevels))
1632 Вызывает FMemory::Memset(PendingState.RenderTargetArrayIndex,0,sizeof(PendingState.RenderTargetArrayIndex))
1633 Записывает в PendingState.FirstNonzeroRenderTarget значение -1
1635 Цикл — for( int32 RenderTargetIndex = NumSimultaneousRenderTargets - 1; RenderTargetIndex >= 0; --RenderTargetIndex )
1637   Записывает в PendingState.RenderTargets[RenderTargetIndex] значение ResourceCast(NewRenderTargetsRHI[RenderTargetIndex].Texture)
1638   Записывает в PendingState.RenderTargetMipmapLevels[RenderTargetIndex] значение NewRenderTargetsRHI[RenderTargetIndex].MipIndex
1639   Записывает в PendingState.RenderTargetArrayIndex[RenderTargetIndex] значение NewRenderTargetsRHI[RenderTargetIndex].ArraySliceIndex
1641   Если ( PendingState.RenderTargets[RenderTargetIndex] )
1643     Записывает в PendingState.FirstNonzeroRenderTarget значение (int32)RenderTargetIndex
1647 Объявляет — FOpenGLTexture* NewDepthStencilRT = ResourceCast(NewDepthStencilTargetRHI ? NewDepthStencilTargetRHI->Texture : nullptr);
1648 Объявляет — FExclusiveDepthStencil NewDepthStencilAccess = NewDepthStencilTargetRHI ? NewDepthStencilTargetRHI->GetDepthStencilAccess() : FExclusiveDepthStencil();
1650 Записывает в PendingState.DepthStencil значение NewDepthStencilRT
1651 Записывает в PendingState.StencilStoreAction значение NewDepthStencilTargetRHI ? NewDepthStencilTargetRHI->GetStencilStoreAction() : ERenderTargetStoreAction::ENoAction
1652 Записывает в PendingState.DepthTargetWidth значение NewDepthStencilRT ? NewDepthStencilRT->GetDesc().Extent.X : 0u
1653 Записывает в PendingState.DepthTargetHeight значение NewDepthStencilRT ? NewDepthStencilRT->GetDesc().Extent.Y : 0u
1655 Если (PendingState.FirstNonzeroRenderTarget == -1 && !PendingState.DepthStencil)
1659   Записывает в PendingState.Framebuffer значение 0
1660   Записывает в PendingState.bFramebufferSetupInvalid значение true
1661   Завершает вызов без значения
1664 Записывает в PendingState.Framebuffer значение GetOpenGLFramebuffer(NumSimultaneousRenderTargets, PendingState.RenderTargets, PendingState.RenderTargetArrayIndex, PendingState.RenderTargetMipmapLevels, PendingState.DepthStencil, NewDepthStencilAccess, PendingState.NumRenderingSamples)
1665 Записывает в PendingState.bFramebufferSetupInvalid значение false
1667 Если (PendingState.FirstNonzeroRenderTarget != -1)
1670   Записывает в PendingState.Viewport.Min.X значение 0
1671   Записывает в PendingState.Viewport.Min.Y значение 0
1673   Объявляет — const FRHITextureDesc& Desc = NewRenderTargetsRHI[PendingState.FirstNonzeroRenderTarget].Texture->GetDesc();
1675   Объявляет — uint32 MipIndex = NewRenderTargetsRHI[PendingState.FirstNonzeroRenderTarget].MipIndex;
1676   Объявляет — uint32 Width = FMath::Max<uint32>(1, Desc.Extent.X >> MipIndex);
1677   Объявляет — uint32 Height = FMath::Max<uint32>(1, Desc.Extent.Y >> MipIndex);
1679   Записывает в PendingState.Viewport.Max.X значение PendingState.RenderTargetWidth = Width
1680   Записывает в PendingState.Viewport.Max.Y значение PendingState.RenderTargetHeight = Height
1682 Иначе
1682   Если (NewDepthStencilTargetRHI)
1685     Записывает в PendingState.Viewport.Min.X значение 0
1686     Записывает в PendingState.Viewport.Min.Y значение 0
1687     Записывает в PendingState.Viewport.Max.X значение NewDepthStencilTargetRHI->Texture->GetDesc().Extent.X
1688     Записывает в PendingState.Viewport.Max.Y значение NewDepthStencilTargetRHI->Texture->GetDesc().Extent.Y
```

<a id="sym-1507531"></a>

## FOpenGLDynamicRHI::DiscardRenderTargets

Source/Runtime/OpenGLDrv/Private/OpenGLCommands.cpp, строка 1692 · function

```
void FOpenGLDynamicRHI::DiscardRenderTargets(bool Depth,bool Stencil,uint32 ColorBitMaskIn)
```

AST · строки 1692–1740

```
1694 Если (FOpenGL::SupportsDiscardFrameBuffer())
1696   Вызывает VERIFY_GL_SCOPE()
1697   Объявляет — const bool bDefaultFramebuffer = (PendingState.Framebuffer == 0);
1698   Объявляет — uint32 ColorBitMask = ColorBitMaskIn;
1700   Объявляет — GLenum Attachments[MaxSimultaneousRenderTargets + 2];
1701   Объявляет — uint32 I = 0;
1702   Если (Depth)
1704     Записывает в Attachments[I] значение bDefaultFramebuffer ? GL_DEPTH : GL_DEPTH_ATTACHMENT
1705     Операция — I++
1707   Если (Stencil)
1709     Записывает в Attachments[I] значение bDefaultFramebuffer ? GL_STENCIL : GL_STENCIL_ATTACHMENT
1710     Операция — I++
1713   Если (bDefaultFramebuffer)
1715     Если (ColorBitMask)
1717       Записывает в Attachments[I] значение GL_COLOR
1718       Операция — I++
1721   Иначе
1723     Обновляет ColorBitMask операцией &= с (1 << MaxSimultaneousRenderTargets) - 1
1724     Объявляет — uint32 J = 0;
1725     Цикл с условием — while (ColorBitMask)
1727       Если (ColorBitMask & 1)
1729         Записывает в Attachments[I] значение GL_COLOR_ATTACHMENT0 + J
1730         Операция — I++
1733       Обновляет ColorBitMask операцией >>= с 1
1734       Операция — ++J
1738   Вызывает FOpenGL::InvalidateFramebuffer(GL_FRAMEBUFFER, I, Attachments)
```

<a id="sym-1507532"></a>

## FOpenGLDynamicRHI::SetRenderTargetsAndClear

Source/Runtime/OpenGLDrv/Private/OpenGLCommands.cpp, строка 1742 · function

```
void FOpenGLDynamicRHI::SetRenderTargetsAndClear(const FRHISetRenderTargetsInfo & RenderTargetsInfo)
```

AST · строки 1742–1817

```
1744 Вызывает VERIFY_GL_SCOPE()
1745 Вызывает this->SetRenderTargets(RenderTargetsInfo.NumColorRenderTargets, RenderTargetsInfo.ColorRenderTarget, &RenderTargetsInfo.DepthStencilRenderTarget)
1753 Объявляет — bool bIsTiledGPU = RHIHasTiledGPU(GetFeatureLevelShaderPlatform(FOpenGL::GetFeatureLevel()));
1755 Объявляет — bool bClearColor = RenderTargetsInfo.bClearColor;
1756 Объявляет — bool bClearStencil = RenderTargetsInfo.bClearStencil;
1757 Объявляет — bool bClearDepth = RenderTargetsInfo.bClearDepth;
1759 Объявляет — FLinearColor ClearColors[MaxSimultaneousRenderTargets];
1760 Объявляет — bool bClearColorArray[MaxSimultaneousRenderTargets];
1761 Объявляет — float DepthClear = 0.0;
1762 Объявляет — uint32 StencilClear = 0;
1764 Цикл — for (int32 i = 0; i < RenderTargetsInfo.NumColorRenderTargets; ++i)
1766   Записывает в bClearColorArray[i] значение RenderTargetsInfo.ColorRenderTarget[i].LoadAction == ERenderTargetLoadAction::EClear
1768   Если (RenderTargetsInfo.ColorRenderTarget[i].Texture != nullptr)
1770     Объявляет — const FClearValueBinding& ClearValue = RenderTargetsInfo.ColorRenderTarget[i].Texture->GetClearBinding();
1772     Если (bIsTiledGPU)
1774       Объявляет — const bool bNoAction = RenderTargetsInfo.ColorRenderTarget[i].LoadAction == ERenderTargetLoadAction::ENoAction;
1776       Обновляет bClearColor операцией |= с bNoAction
1777       Обновляет bClearColorArray[i] операцией |= с bNoAction
1779       Записывает в ClearColors[i] значение ClearValue.ColorBinding == EClearBinding::EColorBound ? ClearValue.GetClearColor() : FLinearColor::Black
1781     Иначе
1781       Если (bClearColorArray[i])
1783         Вызывает checkf(ClearValue.ColorBinding == EClearBinding::EColorBound, TEXT("Texture: %s does not have a color bound for fast clears"), *RenderTargetsInfo.ColorRenderTarget[i].Texture->GetName().GetPlainNameString())
1785         Записывает в ClearColors[i] значение ClearValue.GetClearColor()
1790 Если (RenderTargetsInfo.DepthStencilRenderTarget.Texture != nullptr)
1792   Объявляет — const FClearValueBinding& ClearValue = RenderTargetsInfo.DepthStencilRenderTarget.Texture->GetClearBinding();
1794   Если (bIsTiledGPU)
1796     Обновляет bClearStencil операцией |= с RenderTargetsInfo.DepthStencilRenderTarget.StencilLoadAction == ERenderTargetLoadAction::ENoAction
1798     Обновляет bClearDepth операцией |= с RenderTargetsInfo.DepthStencilRenderTarget.DepthLoadAction == ERenderTargetLoadAction::ENoAction
1800     Если (ClearValue.ColorBinding == EClearBinding::EDepthStencilBound)
1802       Вызывает ClearValue.GetDepthStencil(DepthClear, StencilClear)
1805   Иначе
1805     Если (bClearDepth || bClearStencil)
1807       Вызывает checkf(ClearValue.ColorBinding == EClearBinding::EDepthStencilBound, TEXT("Texture: %s does not have a DS value bound for fast clears"), *RenderTargetsInfo.DepthStencilRenderTarget.Texture->GetName().GetPlainNameString())
1809       Вызывает ClearValue.GetDepthStencil(DepthClear, StencilClear)
1813 Если (bClearColor || bClearStencil || bClearDepth)
1815   Вызывает this->RHIClearMRT(bClearColor ? bClearColorArray : nullptr, RenderTargetsInfo.NumColorRenderTargets, ClearColors, bClearDepth, DepthClear, bClearStencil, StencilClear)
```

<a id="sym-1507533"></a>

## FOpenGLDynamicRHI::SetupVertexArrays

Source/Runtime/OpenGLDrv/Private/OpenGLCommands.cpp, строка 1821 · function

```
void FOpenGLDynamicRHI::SetupVertexArrays(uint32 BaseVertexIndex,FOpenGLStream * Streams,uint32 NumStreams,uint32 MaxVertices)
```

AST · строки 1821–1995

```
1823 Вызывает VERIFY_GL_SCOPE()
1824 Объявляет — bool KnowsDivisor[NUM_OPENGL_VERTEX_STREAMS] = { 0 };
1825 Объявляет — uint32 Divisor[NUM_OPENGL_VERTEX_STREAMS] = { 0 };
1826 Объявляет — bool UpdateDivisors = false;
1827 Объявляет — uint32 StreamMask = ContextState.ActiveStreamMask;
1829 Вызывает check(IsValidRef(PendingState.BoundShaderState))
1830 Объявляет — FOpenGLVertexDeclaration* VertexDeclaration = PendingState.BoundShaderState->VertexDeclaration;
1831 Объявляет — const CrossCompiler::FShaderBindingInOutMask& AttributeMask = PendingState.BoundShaderState->GetVertexShader()->Bindings.InOutMask;
1833 Если (ContextState.VertexDecl != VertexDeclaration || AttributeMask.Bitmask != ContextState.VertexAttrs_EnabledBits)
1835   Записывает в StreamMask значение 0
1836   Записывает в UpdateDivisors значение true
1838   Вызывает check(VertexDeclaration->VertexElements.Num() <= 32)
1840   Цикл — for (int32 ElementIndex = 0; ElementIndex < VertexDeclaration->VertexElements.Num(); ElementIndex++)
1842     Объявляет — FOpenGLVertexElement& VertexElement = VertexDeclaration->VertexElements[ElementIndex];
1843     Объявляет — uint32 AttributeIndex = VertexElement.AttributeIndex;
1844     Объявляет — const uint32 StreamIndex = VertexElement.StreamIndex;
1847     Объявляет — FOpenGLCachedAttr& Attr = ContextState.VertexAttrs[AttributeIndex];
1848     Если (AttributeMask.IsFieldEnabled(AttributeIndex))
1850       Если (VertexElement.StreamIndex < NumStreams)
1853         Обновляет StreamMask операцией |= с 0x1 << VertexElement.StreamIndex
1856         Вызывает check(!KnowsDivisor[StreamIndex] || Divisor[StreamIndex] == VertexElement.Divisor)
1857         Записывает в KnowsDivisor[StreamIndex] значение true
1858         Записывает в Divisor[StreamIndex] значение VertexElement.Divisor
1860         Если ((Attr.StreamOffset != VertexElement.Offset) || //-V1013 (Attr.Size != VertexElement.Size) || (Attr.Type != VertexElement.Type) || (Attr.bNormalized != VertexElement.bNormalized) || (Attr.bShouldConvertToFloat != VertexElement.bShouldConvertToFloat))
1866           Если (!VertexElement.bShouldConvertToFloat)
1868             Вызывает FOpenGL::VertexAttribIFormat(AttributeIndex, VertexElement.Size, VertexElement.Type, VertexElement.Offset)
1870           Иначе
1872             Вызывает FOpenGL::VertexAttribFormat(AttributeIndex, VertexElement.Size, VertexElement.Type, VertexElement.bNormalized, VertexElement.Offset)
1875           Записывает в Attr.StreamOffset значение VertexElement.Offset
1876           Записывает в Attr.Size значение VertexElement.Size
1877           Записывает в Attr.Type значение VertexElement.Type
1878           Записывает в Attr.bNormalized значение VertexElement.bNormalized
1879           Записывает в Attr.bShouldConvertToFloat значение VertexElement.bShouldConvertToFloat
1882         Если (Attr.StreamIndex != StreamIndex)
1884           Вызывает FOpenGL::VertexAttribBinding(AttributeIndex, VertexElement.StreamIndex)
1885           Записывает в Attr.StreamIndex значение StreamIndex
1888         Если (!ContextState.GetVertexAttrEnabled(AttributeIndex))
1890           Вызывает ContextState.SetVertexAttrEnabled(AttributeIndex, true)
1891           Вызывает glEnableVertexAttribArray(AttributeIndex)
1894       Иначе
1897         Вызывает VERIFY_GL_SCOPE()
1899         Если (ContextState.GetVertexAttrEnabled(AttributeIndex))
1901           Вызывает ContextState.SetVertexAttrEnabled(AttributeIndex, false)
1902           Вызывает glDisableVertexAttribArray(AttributeIndex)
1904         Объявляет — static float data[4] = { 0.0f };
1905         Вызывает glVertexAttrib4fv(AttributeIndex, data)
1908     Иначе
1910       Если (Attr.StreamIndex != StreamIndex)
1912         Вызывает FOpenGL::VertexAttribBinding(AttributeIndex, VertexElement.StreamIndex)
1913         Записывает в Attr.StreamIndex значение StreamIndex
1917   Записывает в ContextState.VertexDecl значение VertexDeclaration
1921 Объявляет — uint32 NotUsedButEnabledAttrMask = (ContextState.VertexAttrs_EnabledBits & ~(AttributeMask.Bitmask));
1922 Цикл — for (GLuint AttribIndex = 0; AttribIndex < NUM_OPENGL_VERTEX_STREAMS && NotUsedButEnabledAttrMask; AttribIndex++)
1924   Если (NotUsedButEnabledAttrMask & 1)
1926     Вызывает glDisableVertexAttribArray(AttribIndex)
1927     Вызывает ContextState.SetVertexAttrEnabled(AttribIndex, false)
1929   Обновляет NotUsedButEnabledAttrMask операцией >>= с 1
1933 Объявляет — uint32 NotUsedButActiveStreamMask = (ContextState.ActiveStreamMask & ~(StreamMask));
1936 Записывает в ContextState.ActiveStreamMask значение StreamMask
1939 Цикл — for (uint32 StreamIndex = 0; StreamIndex < NumStreams && StreamMask; StreamIndex++)
1941   Если (StreamMask & 0x1)
1943     Объявляет — FOpenGLStream &CachedStream = ContextState.VertexStreams[StreamIndex];
1944     Объявляет — FOpenGLStream &Stream = Streams[StreamIndex];
1945     Если (Stream.VertexBufferResource)
1947       Объявляет — uint32 Offset = BaseVertexIndex * Stream.Stride + Stream.Offset;
1948       Объявляет — bool bAnyDifferent = //bitwise ors to get rid of the branches (CachedStream.VertexBufferResource != Stream.VertexBufferResource) || (CachedStream.Stride != Stream.Stride)|| (CachedStream.Offset != Offset);
1953       Если (bAnyDifferent)
1955         Вызывает check(Stream.VertexBufferResource != 0)
1956         Вызывает FOpenGL::BindVertexBuffer(StreamIndex, Stream.VertexBufferResource, Offset, Stream.Stride)
1957         Записывает в CachedStream.VertexBufferResource значение Stream.VertexBufferResource
1958         Записывает в CachedStream.Offset значение Offset
1959         Записывает в CachedStream.Stride значение Stream.Stride
1961       Если (UpdateDivisors && CachedStream.Divisor != Divisor[StreamIndex])
1963         Вызывает FOpenGL::VertexBindingDivisor(StreamIndex, Divisor[StreamIndex])
1964         Записывает в CachedStream.Divisor значение Divisor[StreamIndex]
1967     Иначе
1969       Вызывает UE_LOGF(LogRHI, Error, "Stream %d marked as in use, but vertex buffer provided is NULL (Mask = %x)", StreamIndex, StreamMask)
1971       Вызывает FOpenGL::BindVertexBuffer(StreamIndex, 0, 0, 0)
1972       Записывает в CachedStream.VertexBufferResource значение 0
1973       Записывает в CachedStream.Offset значение 0
1974       Записывает в CachedStream.Stride значение 0
1977   Обновляет StreamMask операцией >>= с 1
1980 Вызывает check(StreamMask == 0)
1983 Цикл — for (uint32 StreamIndex = 0; StreamIndex < NUM_OPENGL_VERTEX_STREAMS && NotUsedButActiveStreamMask; StreamIndex++)
1985   Если (NotUsedButActiveStreamMask & 0x1)
1987     Вызывает FOpenGL::BindVertexBuffer(StreamIndex, 0, 0, 0)
1988     Записывает в ContextState.VertexStreams[StreamIndex].VertexBufferResource значение 0
1989     Записывает в ContextState.VertexStreams[StreamIndex].Offset значение 0
1990     Записывает в ContextState.VertexStreams[StreamIndex].Stride значение 0
1992   Обновляет NotUsedButActiveStreamMask операцией >>= с 1
1994 Вызывает check(NotUsedButActiveStreamMask == 0)
```

<a id="sym-1507534"></a>

## FOpenGLDynamicRHI::OnProgramDeletion

Source/Runtime/OpenGLDrv/Private/OpenGLCommands.cpp, строка 1997 · function

```
void FOpenGLDynamicRHI::OnProgramDeletion(GLint ProgramResource)
```

AST · строки 1997–2004

```
1999 Вызывает VERIFY_GL_SCOPE()
2000 Если (ContextState.Program == ProgramResource)
2002   Записывает в ContextState.Program значение -1
```

<a id="sym-1507535"></a>

## FOpenGLDynamicRHI::OnBufferDeletion

Source/Runtime/OpenGLDrv/Private/OpenGLCommands.cpp, строка 2006 · function

```
void FOpenGLDynamicRHI::OnBufferDeletion(GLenum Type,GLuint BufferResource)
```

AST · строки 2006–2061

```
2008 Вызывает VERIFY_GL_SCOPE()
2009 Если (Type == GL_PIXEL_UNPACK_BUFFER)
2011   Если (ContextState.PixelUnpackBufferBound == BufferResource)
2013     Записывает в ContextState.PixelUnpackBufferBound значение -1
2016 Иначе
2018   Если (ContextState.ArrayBufferBound == BufferResource)
2020     Записывает в ContextState.ArrayBufferBound значение -1
2023   Если (ContextState.StorageBufferBound == BufferResource)
2025     Записывает в ContextState.StorageBufferBound значение -1
2029   Объявляет — uint32 ActiveStreamMask = ContextState.ActiveStreamMask;
2030   Цикл — for (GLuint StreamIndex = 0; StreamIndex < NUM_OPENGL_VERTEX_STREAMS && ActiveStreamMask; StreamIndex++)
2032     Объявляет — FOpenGLStream& CachedStream = ContextState.VertexStreams[StreamIndex];
2033     Если ((ActiveStreamMask & 0x1) && CachedStream.VertexBufferResource == BufferResource)
2036       Вызывает FOpenGL::BindVertexBuffer(StreamIndex, 0, 0, 0)
2037       Записывает в CachedStream.VertexBufferResource значение 0
2038       Записывает в CachedStream.Offset значение 0
2039       Записывает в CachedStream.Stride значение 0
2041     Обновляет ActiveStreamMask операцией >>= с 1
2046   Объявляет — int32 NumStorageBuffers = PendingState.UAVs.Num();
2047   Цикл — for (int32 StorageBufferIndex = 0; StorageBufferIndex < NumStorageBuffers; StorageBufferIndex++)
2049     Если (PendingState.UAVs[StorageBufferIndex].Format == 0 && PendingState.UAVs[StorageBufferIndex].Resource == BufferResource)
2051       Записывает в PendingState.UAVs[StorageBufferIndex].Resource значение 0
2056   Если (ContextState.ElementArrayBufferBound == BufferResource)
2058     Записывает в ContextState.ElementArrayBufferBound значение -1
```

<a id="sym-1507536"></a>

## FOpenGLDynamicRHI::CommitNonComputeShaderConstants

Source/Runtime/OpenGLDrv/Private/OpenGLCommands.cpp, строка 2063 · function

```
void FOpenGLDynamicRHI::CommitNonComputeShaderConstants()
```

AST · строки 2063–2092

```
2065 Вызывает VERIFY_GL_SCOPE()
2067 Объявляет — FOpenGLLinkedProgram* LinkedProgram = PendingState.BoundShaderState->LinkedProgram;
2068 Если (GUseEmulatedUniformBuffers)
2070   Вызывает PendingState.ShaderParameters[CrossCompiler::SHADER_STAGE_VERTEX].CommitPackedUniformBuffers(LinkedProgram, CrossCompiler::SHADER_STAGE_VERTEX, PendingState.BoundUniformBuffers[SF_Vertex], PendingState.BoundShaderState->GetVertexShader()->UniformBuffersCopyInfo)
2071   Вызывает PendingState.ShaderParameters[CrossCompiler::SHADER_STAGE_PIXEL].CommitPackedUniformBuffers(LinkedProgram, CrossCompiler::SHADER_STAGE_PIXEL, PendingState.BoundUniformBuffers[SF_Pixel], PendingState.BoundShaderState->GetPixelShader()->UniformBuffersCopyInfo)
2072   Если (PendingState.BoundShaderState->GetGeometryShader())
2074     Вызывает PendingState.ShaderParameters[CrossCompiler::SHADER_STAGE_GEOMETRY].CommitPackedUniformBuffers(LinkedProgram, CrossCompiler::SHADER_STAGE_GEOMETRY, PendingState.BoundUniformBuffers[SF_Geometry], PendingState.BoundShaderState->GetGeometryShader()->UniformBuffersCopyInfo)
2078 Если (LinkedProgram == PendingState.LinkedProgramAndDirtyFlag)
2080   Завершает вызов без значения
2084 Вызывает PendingState.ShaderParameters[CrossCompiler::SHADER_STAGE_VERTEX].CommitPackedGlobals(LinkedProgram, CrossCompiler::SHADER_STAGE_VERTEX)
2085 Вызывает PendingState.ShaderParameters[CrossCompiler::SHADER_STAGE_PIXEL].CommitPackedGlobals(LinkedProgram, CrossCompiler::SHADER_STAGE_PIXEL)
2086 Если (PendingState.BoundShaderState->GetGeometryShader())
2088   Вызывает PendingState.ShaderParameters[CrossCompiler::SHADER_STAGE_GEOMETRY].CommitPackedGlobals(LinkedProgram, CrossCompiler::SHADER_STAGE_GEOMETRY)
2091 Записывает в PendingState.LinkedProgramAndDirtyFlag значение LinkedProgram
```

<a id="sym-1507537"></a>

## FOpenGLDynamicRHI::CommitComputeShaderConstants

Source/Runtime/OpenGLDrv/Private/OpenGLCommands.cpp, строка 2094 · function

```
void FOpenGLDynamicRHI::CommitComputeShaderConstants(FOpenGLComputeShader * ComputeShader)
```

AST · строки 2094–2104

```
2096 Вызывает VERIFY_GL_SCOPE()
2098 Объявляет — const CrossCompiler::EShaderStage Stage = CrossCompiler::SHADER_STAGE_COMPUTE;
2099 Объявляет — FOpenGLShaderParameterCache& StageShaderParameters = PendingState.ShaderParameters[Stage];
2101 Вызывает StageShaderParameters.CommitPackedUniformBuffers(ComputeShader->LinkedProgram, Stage, PendingState.BoundUniformBuffers[Stage], ComputeShader->UniformBuffersCopyInfo)
2102 Вызывает StageShaderParameters.CommitPackedGlobals(ComputeShader->LinkedProgram, Stage)
2103 Записывает в PendingState.LinkedProgramAndDirtyFlag значение nullptr
```

<a id="sym-1507538"></a>

## FOpenGLDynamicRHI::SetResourcesFromTables

Source/Runtime/OpenGLDrv/Private/OpenGLCommands.cpp, строка 2107 · function

```
void FOpenGLDynamicRHI::SetResourcesFromTables(ShaderType * Shader)
```

AST с фрагментами · строки 2107–2123

```
2109 Вызывает checkSlow(Shader)
2110 Вызывает VERIFY_GL_SCOPE()
2112 Объявляет — static constexpr EShaderFrequency Frequency = ShaderType::Frequency;
2114 Вызывает UE::RHI::Private::SetUniformBufferResourcesFromTables( FOpenGLResourceBinder(*this, Frequency, true) , *Shader , PendingState.DirtyUniformBuffers[Frequency] , PendingState.BoundUniformBuffers[Frequency] #if ENABLE_RHI_VALIDATION , Tracker #endif )
```

<a id="sym-1507539"></a>

## FOpenGLDynamicRHI::CommitGraphicsResourceTablesInner

Source/Runtime/OpenGLDrv/Private/OpenGLCommands.cpp, строка 2126 · function

```
void FOpenGLDynamicRHI::CommitGraphicsResourceTablesInner()
```

AST · строки 2126–2156

```
2128 Вызывает VERIFY_GL_SCOPE()
2130 Если (PendingState.DirtyUniformBuffers[SF_Vertex])
2132   Если (auto* Shader = PendingState.BoundShaderState->GetVertexShader())
2134     Вызывает SetResourcesFromTables(Shader)
2137 Если (PendingState.DirtyUniformBuffers[SF_Pixel])
2139   Если (auto* Shader = PendingState.BoundShaderState->GetPixelShader())
2141     Вызывает SetResourcesFromTables(Shader)
2144 Если (PendingState.DirtyUniformBuffers[SF_Geometry])
2146   Если (auto* Shader = PendingState.BoundShaderState->GetGeometryShader())
2148     Вызывает SetResourcesFromTables(Shader)
2152 Записывает в PendingState.bAnyDirtyGraphicsUniformBuffers значение false
2153 Записывает в PendingState.DirtyUniformBuffers[SF_Vertex] значение 0
2154 Записывает в PendingState.DirtyUniformBuffers[SF_Pixel] значение 0
2155 Записывает в PendingState.DirtyUniformBuffers[SF_Geometry] значение 0
```

<a id="sym-1507540"></a>

## FOpenGLDynamicRHI::CommitComputeResourceTables

Source/Runtime/OpenGLDrv/Private/OpenGLCommands.cpp, строка 2159 · function

```
void FOpenGLDynamicRHI::CommitComputeResourceTables(FOpenGLComputeShader * ComputeShader)
```

AST · строки 2159–2166

```
2161 Вызывает VERIFY_GL_SCOPE()
2163 Вызывает check(ComputeShader)
2164 Вызывает SetResourcesFromTables(ComputeShader)
2165 Записывает в PendingState.DirtyUniformBuffers[SF_Compute] значение 0
```

<a id="sym-1507541"></a>

## FOpenGLDynamicRHI::FOpenGLFenceKick::~FOpenGLFenceKick

Source/Runtime/OpenGLDrv/Private/OpenGLCommands.cpp, строка 2168 · function

```
FOpenGLDynamicRHI::FOpenGLFenceKick::~FOpenGLFenceKick()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 2168–2171

```
2170 Вызывает Reset()
```

<a id="sym-1507542"></a>

## FOpenGLDynamicRHI::FOpenGLFenceKick::OnDrawCall

Source/Runtime/OpenGLDrv/Private/OpenGLCommands.cpp, строка 2173 · function

```
void FOpenGLDynamicRHI::FOpenGLFenceKick::OnDrawCall()
```

Границы Ctags · строки 2173–2190

```
2175 Если (OpenGLConsoleVariables::GOpenGLFenceKickPerDrawCount)
2179   Если (RHI.ContextState.Framebuffer != LastSeenFramebuffer)
2181     Записывает в LastSeenFramebuffer значение RHI.ContextState.Framebuffer
2182     Записывает в DrawCounter значение 0
2184   Иначе
2184     Если (++DrawCounter >= OpenGLConsoleVariables::GOpenGLFenceKickPerDrawCount)
2186       Вызывает InsertKick()
2187       Записывает в DrawCounter значение 0
```

<a id="sym-1507543"></a>

## FOpenGLDynamicRHI::FOpenGLFenceKick::Reset

Source/Runtime/OpenGLDrv/Private/OpenGLCommands.cpp, строка 2192 · function

```
void FOpenGLDynamicRHI::FOpenGLFenceKick::Reset()
```

Границы Ctags · строки 2192–2201

```
2194 Перебор — for (UGLsync Sync : Syncs)
2196   Вызывает FOpenGL::DeleteSync(Sync)
2198 Вызывает Syncs.Reset()
2199 Записывает в DrawCounter значение 0
2200 Записывает в LastSeenFramebuffer значение 0
```

<a id="sym-1507544"></a>

## FOpenGLDynamicRHI::FOpenGLFenceKick::InsertKick

Source/Runtime/OpenGLDrv/Private/OpenGLCommands.cpp, строка 2203 · function

```
void FOpenGLDynamicRHI::FOpenGLFenceKick::InsertKick()
```

Границы Ctags · строки 2203–2209

```
2206 Объявляет — UGLsync Sync = FOpenGL::FenceSync(GL_SYNC_GPU_COMMANDS_COMPLETE, 0);
2207 Вызывает Syncs.Add(Sync)
2208 Вызывает check(Syncs.Num() < 10000)
```

<a id="sym-1507545"></a>

## FOpenGLDynamicRHI::RHIDrawPrimitive

Source/Runtime/OpenGLDrv/Private/OpenGLCommands.cpp, строка 2211 · function

```
void FOpenGLDynamicRHI::RHIDrawPrimitive(uint32 BaseVertexIndex,uint32 NumPrimitives,uint32 NumInstances)
```

AST · строки 2211–2242

```
2213 Вызывает VERIFY_GL_SCOPE()
2214 Вызывает SCOPE_CYCLE_COUNTER_DETAILED(STAT_OpenGLDrawPrimitiveTime)
2216 Объявляет — uint32 VertexCount = GetVertexCountForPrimitiveCount(NumPrimitives, PrimitiveType);
2218 Вызывает RHI_DRAW_CALL_STATS(PrimitiveType, VertexCount, NumPrimitives, NumInstances)
2220 Вызывает SetupDraw(nullptr, BaseVertexIndex, VertexCount)
2222 Объявляет — GLenum DrawMode = GL_TRIANGLES;
2223 Объявляет — GLsizei NumElements = 0;
2224 Вызывает FindPrimitiveType(PrimitiveType, NumPrimitives, DrawMode, NumElements)
2226 Если (NumInstances == 1)
2228   Вызывает SCOPE_CYCLE_COUNTER_DETAILED(STAT_OpenGLDrawPrimitiveDriverTime)
2229   Вызывает CONDITIONAL_SCOPE_CYCLE_COUNTER(STAT_OpenGLShaderFirstDrawTime, PendingState.BoundShaderState->RequiresDriverInstantiation())
2231   Вызывает glDrawArrays(DrawMode, 0, NumElements)
2233 Иначе
2235   Вызывает SCOPE_CYCLE_COUNTER_DETAILED(STAT_OpenGLDrawPrimitiveDriverTime)
2236   Вызывает CONDITIONAL_SCOPE_CYCLE_COUNTER(STAT_OpenGLShaderFirstDrawTime, PendingState.BoundShaderState->RequiresDriverInstantiation())
2238   Вызывает FOpenGL::DrawArraysInstanced(DrawMode, 0, NumElements, NumInstances)
2241 Вызывает KickHint.OnDrawCall()
```

<a id="sym-1507546"></a>

## FOpenGLDynamicRHI::RHIDrawPrimitiveIndirect

Source/Runtime/OpenGLDrv/Private/OpenGLCommands.cpp, строка 2244 · function

```
void FOpenGLDynamicRHI::RHIDrawPrimitiveIndirect(FRHIBuffer * ArgumentBufferRHI,uint32 ArgumentOffset)
```

AST · строки 2244–2274

```
2246 Если (!FOpenGL::SupportsDrawIndirect())
2248   Вызывает UE_LOGF(LogRHI, Fatal, "OpenGL RHI does not yet support indirect draw calls.")
2249   Завершает вызов без значения
2252 Вызывает VERIFY_GL_SCOPE()
2254 Вызывает check(ArgumentBufferRHI)
2257 Вызывает SetupDraw(nullptr, 0, 1)
2259 Объявляет — GLenum DrawMode = GL_TRIANGLES;
2260 Объявляет — GLsizei NumElements = 0;
2261 Вызывает FindPrimitiveType(PrimitiveType, 0, DrawMode, NumElements)
2263 Объявляет — FOpenGLBuffer* ArgumentBuffer = ResourceCast(ArgumentBufferRHI);
2264 Вызывает glBindBuffer( GL_DRAW_INDIRECT_BUFFER, ArgumentBuffer->Resource)
2267 Вызывает CONDITIONAL_SCOPE_CYCLE_COUNTER(STAT_OpenGLShaderFirstDrawTime, PendingState.BoundShaderState->RequiresDriverInstantiation())
2268 Вызывает FOpenGL::DrawArraysIndirect( DrawMode, INDEX_TO_VOID(ArgumentOffset))
2271 Вызывает glBindBuffer(GL_DRAW_INDIRECT_BUFFER, 0)
2273 Вызывает KickHint.OnDrawCall()
```

<a id="sym-1507547"></a>

## FOpenGLDynamicRHI::RHIDrawIndexedPrimitive

Source/Runtime/OpenGLDrv/Private/OpenGLCommands.cpp, строка 2276 · function

```
void FOpenGLDynamicRHI::RHIDrawIndexedPrimitive(FRHIBuffer * IndexBufferRHI,int32 BaseVertexIndex,uint32 FirstInstance,uint32 NumVertices,uint32 StartIndex,uint32 NumPrimitives,uint32 NumInstances)
```

AST · строки 2276–2315

```
2278 Вызывает SCOPE_CYCLE_COUNTER_DETAILED(STAT_OpenGLDrawPrimitiveTime)
2279 Вызывает VERIFY_GL_SCOPE()
2281 Объявляет — FOpenGLBuffer* IndexBuffer = ResourceCast(IndexBufferRHI);
2283 Вызывает RHI_DRAW_CALL_STATS(PrimitiveType, NumVertices, NumPrimitives, NumInstances)
2285 Вызывает SetupDraw(IndexBuffer, BaseVertexIndex, NumVertices + StartIndex)
2287 Объявляет — GLenum DrawMode = GL_TRIANGLES;
2288 Объявляет — GLsizei NumElements = 0;
2289 Вызывает FindPrimitiveType(PrimitiveType, NumPrimitives, DrawMode, NumElements)
2291 Объявляет — GLenum IndexType = IndexBuffer->GetStride() == sizeof(uint32) ? GL_UNSIGNED_INT : GL_UNSIGNED_SHORT;
2292 Обновляет StartIndex операцией *= с IndexBuffer->GetStride() == sizeof(uint32) ? sizeof(uint32) : sizeof(uint16)
2294 Если (NumInstances > 1)
2296   Вызывает SCOPE_CYCLE_COUNTER_DETAILED(STAT_OpenGLDrawPrimitiveDriverTime)
2297   Вызывает CONDITIONAL_SCOPE_CYCLE_COUNTER(STAT_OpenGLShaderFirstDrawTime, PendingState.BoundShaderState->RequiresDriverInstantiation())
2298   Вызывает checkf(FirstInstance == 0, TEXT("FirstInstance is currently unsupported on this RHI"))
2299   Вызывает FOpenGL::DrawElementsInstanced(DrawMode, NumElements, IndexType, INDEX_TO_VOID(StartIndex), NumInstances)
2301 Иначе
2303   Вызывает SCOPE_CYCLE_COUNTER_DETAILED(STAT_OpenGLDrawPrimitiveDriverTime)
2304   Вызывает CONDITIONAL_SCOPE_CYCLE_COUNTER(STAT_OpenGLShaderFirstDrawTime, PendingState.BoundShaderState->RequiresDriverInstantiation())
2305   Если (FOpenGL::SupportsDrawIndexOffset())
2307     Вызывает FOpenGL::DrawRangeElements(DrawMode, 0, NumVertices, NumElements, IndexType, INDEX_TO_VOID(StartIndex))
2309   Иначе
2311     Вызывает glDrawElements(DrawMode, NumElements, IndexType, INDEX_TO_VOID(StartIndex))
2314 Вызывает KickHint.OnDrawCall()
```

<a id="sym-1507548"></a>

## FOpenGLDynamicRHI::RHIDrawIndexedPrimitiveIndirect

Source/Runtime/OpenGLDrv/Private/OpenGLCommands.cpp, строка 2317 · function

```
void FOpenGLDynamicRHI::RHIDrawIndexedPrimitiveIndirect(FRHIBuffer * IndexBufferRHI,FRHIBuffer * ArgumentBufferRHI,uint32 ArgumentOffset)
```

AST · строки 2317–2355

```
2319 Если (!FOpenGL::SupportsDrawIndirect())
2321   Вызывает UE_LOGF(LogRHI, Fatal, "OpenGL RHI does not yet support indirect draw calls.")
2322   Завершает вызов без значения
2325 Вызывает VERIFY_GL_SCOPE()
2327 Объявляет — FOpenGLBuffer* IndexBuffer = ResourceCast(IndexBufferRHI);
2329 Вызывает check(ArgumentBufferRHI)
2332 Вызывает SetupDraw(IndexBuffer, 0, 1)
2334 Объявляет — GLenum DrawMode = GL_TRIANGLES;
2335 Объявляет — GLsizei NumElements = 0;
2336 Вызывает FindPrimitiveType(PrimitiveType, 0, DrawMode, NumElements)
2338 Объявляет — GLenum IndexType = IndexBuffer->GetStride() == sizeof(uint32) ? GL_UNSIGNED_INT : GL_UNSIGNED_SHORT;
2342 Объявляет — FOpenGLBuffer* ArgumentBuffer = ResourceCast(ArgumentBufferRHI);
2343 Вызывает glBindBuffer(GL_DRAW_INDIRECT_BUFFER, ArgumentBuffer->Resource)
2346 Вызывает CONDITIONAL_SCOPE_CYCLE_COUNTER(STAT_OpenGLShaderFirstDrawTime, PendingState.BoundShaderState->RequiresDriverInstantiation())
2349 Вызывает FOpenGL::DrawElementsIndirect( DrawMode, IndexType, INDEX_TO_VOID(ArgumentOffset))
2352 Вызывает glBindBuffer(GL_DRAW_INDIRECT_BUFFER, 0)
2354 Вызывает KickHint.OnDrawCall()
```

<a id="sym-1507549"></a>

## FOpenGLDynamicRHI::SetupDraw

Source/Runtime/OpenGLDrv/Private/OpenGLCommands.cpp, строка 2357 · function

```
void FOpenGLDynamicRHI::SetupDraw(FOpenGLBuffer * IndexBuffer,uint32 BaseVertexIndex,uint32 MaxVertices)
```

AST · строки 2357–2411

```
2360 Вызывает DETAILED_QUICK_SCOPE_CYCLE_COUNTER(STAT_BindPendingFramebuffer)
2361 Вызывает BindPendingFramebuffer()
2364 Вызывает DETAILED_QUICK_SCOPE_CYCLE_COUNTER(STAT_SetPendingBlendStateForActiveRenderTargets)
2365 Вызывает SetPendingBlendStateForActiveRenderTargets()
2368 Вызывает DETAILED_QUICK_SCOPE_CYCLE_COUNTER(STAT_UpdateViewportInOpenGLContext)
2369 Вызывает UpdateViewportInOpenGLContext()
2372 Вызывает DETAILED_QUICK_SCOPE_CYCLE_COUNTER(STAT_UpdateScissorRectInOpenGLContext)
2373 Вызывает UpdateScissorRectInOpenGLContext()
2376 Вызывает DETAILED_QUICK_SCOPE_CYCLE_COUNTER(STAT_UpdateRasterizerStateInOpenGLContext)
2377 Вызывает UpdateRasterizerStateInOpenGLContext()
2380 Вызывает DETAILED_QUICK_SCOPE_CYCLE_COUNTER(STAT_UpdateDepthStencilStateInOpenGLContext)
2381 Вызывает UpdateDepthStencilStateInOpenGLContext()
2384 Вызывает DETAILED_QUICK_SCOPE_CYCLE_COUNTER(STAT_BindPendingShaderState)
2385 Вызывает BindPendingShaderState()
2388 Вызывает DETAILED_QUICK_SCOPE_CYCLE_COUNTER(STAT_CommitGraphicsResourceTables)
2389 Вызывает CommitGraphicsResourceTables()
2392 Вызывает DETAILED_QUICK_SCOPE_CYCLE_COUNTER(STAT_SetupTexturesForDraw)
2393 Вызывает SetupTexturesForDraw()
2396 Вызывает DETAILED_QUICK_SCOPE_CYCLE_COUNTER(STAT_SetupUAVsForDraw)
2397 Вызывает SetupUAVsForDraw()
2400 Вызывает DETAILED_QUICK_SCOPE_CYCLE_COUNTER(STAT_CommitNonComputeShaderConstants)
2401 Вызывает CommitNonComputeShaderConstants()
2404 Вызывает DETAILED_QUICK_SCOPE_CYCLE_COUNTER(STAT_CachedBindBuffer)
2405 Вызывает CachedBindBuffer(GL_ELEMENT_ARRAY_BUFFER, IndexBuffer ? IndexBuffer->Resource : 0)
2408 Вызывает DETAILED_QUICK_SCOPE_CYCLE_COUNTER(STAT_SetupVertexArrays)
2409 Вызывает SetupVertexArrays(BaseVertexIndex, PendingState.Streams, NUM_OPENGL_VERTEX_STREAMS, MaxVertices)
```

<a id="sym-1507550"></a>

## ClearCurrentDepthStencilWithCurrentScissor

Source/Runtime/OpenGLDrv/Private/OpenGLCommands.cpp, строка 2414 · function

```
void ClearCurrentDepthStencilWithCurrentScissor(int8 ClearType,float Depth,uint32 Stencil)
```

AST · строки 2414–2433

```
2416 Выбор ветви — switch (ClearType)
2418   Ветка CT_DepthStencil
2419     Вызывает FOpenGL::ClearBufferfi(GL_DEPTH_STENCIL, 0, Depth, Stencil)
2420     Выходит из ближайшего цикла или switch — break;
2422   Ветка CT_Stencil
2423     Вызывает FOpenGL::ClearBufferiv(GL_STENCIL, 0, (const GLint*)&Stencil)
2424     Выходит из ближайшего цикла или switch — break;
2426   Ветка CT_Depth
2427     Вызывает FOpenGL::ClearBufferfv(GL_DEPTH, 0, &Depth)
2428     Выходит из ближайшего цикла или switch — break;
2430   Ветка default
2431     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1507551"></a>

## FOpenGLDynamicRHI::ClearCurrentFramebufferWithCurrentScissor

Source/Runtime/OpenGLDrv/Private/OpenGLCommands.cpp, строка 2435 · function

```
void FOpenGLDynamicRHI::ClearCurrentFramebufferWithCurrentScissor(int8 ClearType,int32 NumClearColors,const bool * bClearColorArray,const FLinearColor * ClearColorArray,float Depth,uint32 Stencil)
```

AST · строки 2435–2455

```
2437 Вызывает VERIFY_GL_SCOPE()
2440 Если (ClearType & CT_Color && bClearColorArray)
2442   Цикл — for(int32 ColorIndex = 0; ColorIndex < NumClearColors; ++ColorIndex)
2444     Если (bClearColorArray[ColorIndex])
2446       Вызывает FOpenGL::ClearBufferfv( GL_COLOR, ColorIndex, (const GLfloat*)&ClearColorArray[ColorIndex] )
2451 Если (ClearType & CT_DepthStencil)
2453   Вызывает ClearCurrentDepthStencilWithCurrentScissor(ClearType & CT_DepthStencil, Depth, Stencil)
```

<a id="sym-1507552"></a>

## FOpenGLDynamicRHI::RHIClearMRT

Source/Runtime/OpenGLDrv/Private/OpenGLCommands.cpp, строка 2457 · function

```
void FOpenGLDynamicRHI::RHIClearMRT(const bool * bClearColorArray,int32 NumClearColors,const FLinearColor * ClearColorArray,bool bClearDepth,float Depth,bool bClearStencil,uint32 Stencil)
```

AST · строки 2457–2559

```
2459 Объявляет — FIntRect ExcludeRect;
2460 Вызывает VERIFY_GL_SCOPE()
2462 Вызывает check((GMaxRHIFeatureLevel >= ERHIFeatureLevel::SM5) || !PendingState.bFramebufferSetupInvalid)
2464 Если (bClearColorArray)
2467   Объявляет — int32 NumActiveRenderTargets = 0;
2468   Цикл — for (int32 TargetIndex = 0; TargetIndex < MaxSimultaneousRenderTargets; TargetIndex++)
2470     Если (PendingState.RenderTargets[TargetIndex] != 0)
2472       Операция — NumActiveRenderTargets++
2474     Иначе
2476       Выходит из ближайшего цикла или switch — break;
2481   Вызывает check(NumClearColors >= NumActiveRenderTargets)
2485 Объявляет — FIntRect PrevScissor = PendingState.Scissor;
2486 Объявляет — bool bPrevScissorEnabled = PendingState.bScissorEnabled;
2488 Объявляет — bool bScissorChanged = false;
2490 Вызывает BindPendingFramebuffer()
2492 Если (bPrevScissorEnabled || PendingState.Viewport.Min.X != 0 || PendingState.Viewport.Min.Y != 0 || PendingState.Viewport.Max.X != PendingState.RenderTargetWidth || PendingState.Viewport.Max.Y != PendingState.RenderTargetHeight)
2494   Вызывает RHISetScissorRect(false, 0, 0, 0, 0)
2495   Записывает в bScissorChanged значение true
2499 Вызывает UpdateScissorRectInOpenGLContext()
2501 Объявляет — int8 ClearType = CT_None;
2504 Если (bClearColorArray)
2506   Обновляет ClearType операцией |= с CT_Color
2508   Цикл — for(int32 ColorIndex = 0; ColorIndex < NumClearColors; ++ColorIndex)
2510     Если (bClearColorArray[ColorIndex])
2512       Если (!ContextState.BlendState.RenderTargets[ColorIndex].ColorWriteMaskR || !ContextState.BlendState.RenderTargets[ColorIndex].ColorWriteMaskG || !ContextState.BlendState.RenderTargets[ColorIndex].ColorWriteMaskB || !ContextState.BlendState.RenderTargets[ColorIndex].ColorWriteMaskA)
2517         Вызывает FOpenGL::ColorMaskIndexed(ColorIndex, GL_TRUE, GL_TRUE, GL_TRUE, GL_TRUE)
2518         Записывает в ContextState.BlendState.RenderTargets[ColorIndex].ColorWriteMaskR значение 1
2519         Записывает в ContextState.BlendState.RenderTargets[ColorIndex].ColorWriteMaskG значение 1
2520         Записывает в ContextState.BlendState.RenderTargets[ColorIndex].ColorWriteMaskB значение 1
2521         Записывает в ContextState.BlendState.RenderTargets[ColorIndex].ColorWriteMaskA значение 1
2528 Если (bClearDepth && PendingState.DepthStencil)
2530   Обновляет ClearType операцией |= с CT_Depth
2532   Если (!ContextState.DepthStencilState.bZWriteEnable)
2534     Вызывает glDepthMask(GL_TRUE)
2535     Записывает в ContextState.DepthStencilState.bZWriteEnable значение true
2540 Если (bClearStencil && PendingState.DepthStencil)
2542   Обновляет ClearType операцией |= с CT_Stencil
2544   Если (ContextState.DepthStencilState.StencilWriteMask != 0xFFFFFFFF)
2546     Вызывает glStencilMask(0xFFFFFFFF)
2547     Записывает в ContextState.DepthStencilState.StencilWriteMask значение 0xFFFFFFFF
2552 Вызывает ClearCurrentFramebufferWithCurrentScissor(ClearType, NumClearColors, bClearColorArray, ClearColorArray, Depth, Stencil)
2554 Если (bScissorChanged)
2557   Вызывает RHISetScissorRect(bPrevScissorEnabled,PrevScissor.Min.X, PrevScissor.Min.Y, PrevScissor.Max.X, PrevScissor.Max.Y)
```

<a id="sym-1507553"></a>

## FOpenGLDynamicRHI::RHIBlockUntilGPUIdle

Source/Runtime/OpenGLDrv/Private/OpenGLCommands.cpp, строка 2562 · function

```
void FOpenGLDynamicRHI::RHIBlockUntilGPUIdle()
```

AST · строки 2562–2571

```
2564 Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListImmediate::Get();
2565 Вызывает RHICmdList.EnqueueLambda([](FRHICommandListImmediate&) { FOpenGL::Flush(); })
```

<a id="sym-1507554"></a>

## FOpenGLDynamicRHI::RHIBlockUntilGPUIdle::__anon2f7d2daa0102

Source/Runtime/OpenGLDrv/Private/OpenGLCommands.cpp, строка 2566 · function

```
FOpenGLDynamicRHI::RHIBlockUntilGPUIdle::__anon2f7d2daa0102(FRHICommandListImmediate&)
```

Лямбда AST · строки 2566–2568

```
2565 Захват лямбды — []
2567 Вызывает FOpenGL::Flush()
```

<a id="sym-1507555"></a>

## FOpenGLDynamicRHI::ApplyStaticUniformBuffers

Source/Runtime/OpenGLDrv/Private/OpenGLCommands.cpp, строка 2574 · function

```
void FOpenGLDynamicRHI::ApplyStaticUniformBuffers(TRHIShader * Shader)
```

AST · строки 2574–2589

```
2576 Если (Shader)
2578   Объявляет — const EShaderFrequency ShaderFrequency = Shader->GetFrequency();
2580   Объявляет — auto* ProxyShader = ResourceCast(Shader);
2581   Вызывает check(ProxyShader)
2583   Вызывает UE::RHICore::ApplyStaticUniformBuffers(Shader, GlobalUniformBuffers, [this, ShaderFrequency](int32 BufferIndex, FRHIUniformBuffer* Buffer) { BindUniformBuffer(ShaderFrequency, BufferIndex, Buffer); })
```

<a id="sym-1507556"></a>

## FOpenGLDynamicRHI::ApplyStaticUniformBuffers::__anon2f7d2daa0202

Source/Runtime/OpenGLDrv/Private/OpenGLCommands.cpp, строка 2585 · function

```
FOpenGLDynamicRHI::ApplyStaticUniformBuffers::__anon2f7d2daa0202(int32 BufferIndex, FRHIUniformBuffer* Buffer)
```

Лямбда AST · строки 2585–2587

```
2584 Захват лямбды — [this, ShaderFrequency]
2586 Вызывает BindUniformBuffer(ShaderFrequency, BufferIndex, Buffer)
```

<a id="sym-1507557"></a>

## FOpenGLDynamicRHI::RHISetGraphicsPipelineState

Source/Runtime/OpenGLDrv/Private/OpenGLCommands.cpp, строка 2591 · function

```
void FOpenGLDynamicRHI::RHISetGraphicsPipelineState(FRHIGraphicsPipelineState * GraphicsState,uint32 StencilRef,bool bApplyAdditionalState)
```

AST · строки 2591–2631

```
2593 Объявляет — FRHIGraphicsPipelineStateFallBack* FallbackGraphicsState = static_cast<FRHIGraphicsPipelineStateFallBack*>(GraphicsState);
2595 Объявляет — auto& PsoInit = FallbackGraphicsState->Initializer;
2597 Если (PsoInit.bFromPSOFileCache)
2599   Вызывает checkNoEntry()
2601   Завершает вызов без значения
2604 Вызывает RHISetBoundShaderState( RHICreateBoundShaderState_Internal( PsoInit.BoundShaderState.VertexDeclarationRHI, PsoInit.BoundShaderState.VertexShaderRHI, PsoInit.BoundShaderState.PixelShaderRHI, PsoInit.BoundShaderState.GetGeometryShader(), PsoInit.bFromPSOFileCache ).GetReference() )
2614 Вызывает RHISetDepthStencilState(FallbackGraphicsState->Initializer.DepthStencilState, StencilRef)
2615 Вызывает RHISetRasterizerState(FallbackGraphicsState->Initializer.RasterizerState)
2616 Вызывает RHISetBlendState(FallbackGraphicsState->Initializer.BlendState, FLinearColor(1.0f, 1.0f, 1.0f))
2617 Если (GSupportsDepthBoundsTest)
2619   Вызывает RHIEnableDepthBoundsTest(FallbackGraphicsState->Initializer.bDepthBounds)
2622 Если (bApplyAdditionalState)
2624   Вызывает ApplyStaticUniformBuffers(PsoInit.BoundShaderState.VertexShaderRHI)
2625   Вызывает ApplyStaticUniformBuffers(PsoInit.BoundShaderState.GetGeometryShader())
2626   Вызывает ApplyStaticUniformBuffers(PsoInit.BoundShaderState.PixelShaderRHI)
2630 Записывает в PrimitiveType значение PsoInit.PrimitiveType
```

<a id="sym-1507558"></a>

## FOpenGLDynamicRHI::RHISetComputeShader

Source/Runtime/OpenGLDrv/Private/OpenGLCommands.cpp, строка 2633 · function

```
void FOpenGLDynamicRHI::RHISetComputeShader(FRHIComputeShader * ComputeShaderRHI)
```

AST · строки 2633–2643

```
2635 Если (OpenGLConsoleVariables::bSkipCompute)
2637   Завершает вызов без значения
2640 Записывает в PendingState.CurrentComputeShader значение ResourceCast(ComputeShaderRHI)
2642 Вызывает ApplyStaticUniformBuffers(ComputeShaderRHI)
```

<a id="sym-1507559"></a>

## FOpenGLDynamicRHI::SetupDispatch

Source/Runtime/OpenGLDrv/Private/OpenGLCommands.cpp, строка 2645 · function

```
void FOpenGLDynamicRHI::SetupDispatch()
```

AST · строки 2645–2656

```
2647 Объявляет — FOpenGLComputeShader* ComputeShader = PendingState.CurrentComputeShader;
2648 Вызывает check(ComputeShader)
2649 Вызывает LinkComputeProgram(ComputeShader)
2651 Вызывает BindPendingComputeShaderState(ComputeShader)
2652 Вызывает CommitComputeResourceTables(ComputeShader)
2653 Вызывает SetupTexturesForDraw(ComputeShader, FOpenGL::GetMaxComputeTextureImageUnits())
2654 Вызывает SetupUAVsForCompute(ComputeShader)
2655 Вызывает CommitComputeShaderConstants(ComputeShader)
```

<a id="sym-1507560"></a>

## FOpenGLDynamicRHI::RHIDispatchComputeShader

Source/Runtime/OpenGLDrv/Private/OpenGLCommands.cpp, строка 2658 · function

```
void FOpenGLDynamicRHI::RHIDispatchComputeShader(uint32 ThreadGroupCountX,uint32 ThreadGroupCountY,uint32 ThreadGroupCountZ)
```

AST · строки 2658–2674

```
2660 Если (OpenGLConsoleVariables::bSkipCompute)
2662   Завершает вызов без значения
2665 Вызывает RHI_DISPATCH_CALL_INC()
2667 Вызывает VERIFY_GL_SCOPE()
2669 Вызывает SetupDispatch()
2671 Вызывает FOpenGL::MemoryBarrier(GL_ALL_BARRIER_BITS)
2672 Вызывает FOpenGL::DispatchCompute(ThreadGroupCountX, ThreadGroupCountY, ThreadGroupCountZ)
2673 Вызывает FOpenGL::MemoryBarrier(GL_ALL_BARRIER_BITS)
```

<a id="sym-1507561"></a>

## FOpenGLDynamicRHI::RHIDispatchIndirectComputeShader

Source/Runtime/OpenGLDrv/Private/OpenGLCommands.cpp, строка 2676 · function

```
void FOpenGLDynamicRHI::RHIDispatchIndirectComputeShader(FRHIBuffer * ArgumentBufferRHI,uint32 ArgumentOffset)
```

AST · строки 2676–2692

```
2678 Вызывает RHI_DISPATCH_CALL_INC()
2680 Вызывает VERIFY_GL_SCOPE()
2682 Вызывает SetupDispatch()
2684 Объявляет — FOpenGLBuffer* ArgumentBuffer = ResourceCast(ArgumentBufferRHI);
2685 Вызывает glBindBuffer( GL_DISPATCH_INDIRECT_BUFFER, ArgumentBuffer->Resource)
2687 Вызывает FOpenGL::MemoryBarrier(GL_ALL_BARRIER_BITS)
2688 Вызывает FOpenGL::DispatchComputeIndirect(ArgumentOffset)
2689 Вызывает FOpenGL::MemoryBarrier(GL_ALL_BARRIER_BITS)
2691 Вызывает glBindBuffer( GL_DISPATCH_INDIRECT_BUFFER, 0)
```

<a id="sym-1507562"></a>

## FOpenGLDynamicRHI::RHISetMultipleViewports

Source/Runtime/OpenGLDrv/Private/OpenGLCommands.cpp, строка 2694 · function

```
void FOpenGLDynamicRHI::RHISetMultipleViewports(uint32 Count,const FViewportBounds * Data)
```

Передаёт управление UE_LOGF с аргументами LogRHI, Fatal, "OpenGL Render path does not support multiple Viewports!". Сам вызов записан как отдельная инструкция.

AST · строки 2694–2697

```
2696 Вызывает UE_LOGF(LogRHI, Fatal, "OpenGL Render path does not support multiple Viewports!")
```

<a id="sym-1507563"></a>

## FOpenGLDynamicRHI::RHIEnableDepthBoundsTest

Source/Runtime/OpenGLDrv/Private/OpenGLCommands.cpp, строка 2699 · function

```
void FOpenGLDynamicRHI::RHIEnableDepthBoundsTest(bool bEnable)
```

AST · строки 2699–2712

```
2701 Если (FOpenGL::SupportsDepthBoundsTest())
2703   Если (bEnable)
2705     Вызывает glEnable(GL_DEPTH_BOUNDS_TEST_EXT)
2707   Иначе
2709     Вызывает glDisable(GL_DEPTH_BOUNDS_TEST_EXT)
```

<a id="sym-1507564"></a>

## FOpenGLDynamicRHI::RHISetDepthBounds

Source/Runtime/OpenGLDrv/Private/OpenGLCommands.cpp, строка 2714 · function

```
void FOpenGLDynamicRHI::RHISetDepthBounds(float MinDepth,float MaxDepth)
```

AST · строки 2714–2720

```
2716 Если (FOpenGL::SupportsDepthBoundsTest())
2718   Вызывает FOpenGL::DepthBounds(MinDepth, MaxDepth)
```

<a id="sym-1507565"></a>

## FOpenGLDynamicRHI::RHIGetDefaultContext

Source/Runtime/OpenGLDrv/Private/OpenGLCommands.cpp, строка 2722 · function

```
IRHICommandContext * FOpenGLDynamicRHI::RHIGetDefaultContext()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 2722–2725

```
2724 Возвращает this
```

<a id="sym-1507566"></a>

## FOpenGLDynamicRHI::RHIGetCommandContext

Source/Runtime/OpenGLDrv/Private/OpenGLCommands.cpp, строка 2727 · function

```
IRHIComputeContext * FOpenGLDynamicRHI::RHIGetCommandContext(ERHIPipeline Pipeline)
```

AST · строки 2727–2731

```
2729 Вызывает UE_LOGF(LogRHI, Fatal, "FOpenGLDynamicRHI::RHIGetCommandContext should never be called. OpenGL RHI does not implement parallel command list execution.")
2730 Возвращает nullptr
```

<a id="sym-1507567"></a>

## FOpenGLDynamicRHI::RHIFinalizeContexts

Source/Runtime/OpenGLDrv/Private/OpenGLCommands.cpp, строка 2733 · function

```
FDynamicRHI::FRHIFinalizeContextsResult FOpenGLDynamicRHI::RHIFinalizeContexts(FRHIFinalizeContextsArgs && Args)
```

AST · строки 2733–2755

```
2735 Вызывает checkf(Args.UploadContext == nullptr, TEXT("OpenGL RHI does not implement upload contexts."))
2737 Вызывает FlushProfilerStats()
2739 Ветка препроцессора — #if DO_CHECK
2740   Перебор — for (ERHIPipeline Pipeline : MakeFlagsRange(ERHIPipeline::All))
2742     Если (IRHIComputeContext* Context = Args.Contexts[Pipeline])
2745       Вызывает check(Pipeline == ERHIPipeline::Graphics && Context == this)
2751 Вызывает FMemory::Memset(PendingState.BoundUniformBuffers, 0, sizeof(PendingState.BoundUniformBuffers))
2752 Вызывает FMemory::Memset(PendingState.BoundUniformBuffersDynamicOffset, 0u, sizeof(PendingState.BoundUniformBuffersDynamicOffset))
2754 Возвращает {}
```

<a id="sym-1507568"></a>

## FOpenGLDynamicRHI::RHISubmitCommandLists

Source/Runtime/OpenGLDrv/Private/OpenGLCommands.cpp, строка 2757 · function

```
void FOpenGLDynamicRHI::RHISubmitCommandLists(FRHISubmitCommandListsArgs && Args)
```

AST · строки 2757–2762

```
2760 Вызывает FOpenGLRenderQuery::PollQueryResults()
2761 Вызывает FOpenGLGPUFence::PollFences()
```

<a id="sym-1507569"></a>

## FOpenGLDynamicRHI::RHICopyToStagingBuffer

Source/Runtime/OpenGLDrv/Private/OpenGLCommands.cpp, строка 2764 · function

```
void FOpenGLDynamicRHI::RHICopyToStagingBuffer(FRHIBuffer * SourceBufferRHI,FRHIStagingBuffer * DestinationStagingBufferRHI,uint32 InOffset,uint32 InNumBytes)
```

AST · строки 2764–2799

```
2766 Вызывает VERIFY_GL_SCOPE()
2767 Объявляет — FOpenGLBuffer* SourceBuffer = ResourceCast(SourceBufferRHI);
2768 Объявляет — FOpenGLStagingBuffer* DestinationBuffer = ResourceCast(DestinationStagingBufferRHI);
2770 Вызывает check(DestinationBuffer->ShadowBuffer != 0)
2771 Вызывает glBindBuffer(GL_COPY_WRITE_BUFFER, DestinationBuffer->ShadowBuffer)
2772 Если (DestinationBuffer->ShadowSize < InNumBytes)
2774   Если (FOpenGL::SupportsBufferStorage() && OpenGLConsoleVariables::bUsePersistentMappingStagingBuffer)
2776     Если (DestinationBuffer->Mapping != nullptr)
2778       Вызывает FOpenGL::UnmapBuffer(GL_COPY_WRITE_BUFFER)
2779       Вызывает glDeleteBuffers(1, &DestinationBuffer->ShadowBuffer)
2780       Вызывает glGenBuffers(1, &DestinationBuffer->ShadowBuffer)
2781       Вызывает glBindBuffer(GL_COPY_WRITE_BUFFER, DestinationBuffer->ShadowBuffer)
2784     Вызывает FOpenGL::BufferStorage(GL_COPY_WRITE_BUFFER, InNumBytes, NULL, GL_MAP_READ_BIT | GL_MAP_PERSISTENT_BIT | GL_MAP_COHERENT_BIT)
2786     Записывает в DestinationBuffer->Mapping значение FOpenGL::MapBufferRange(GL_COPY_WRITE_BUFFER, 0, InNumBytes, FOpenGL::EResourceLockMode::RLM_ReadOnlyPersistent)
2788   Иначе
2790     Вызывает glBufferData(GL_COPY_WRITE_BUFFER, InNumBytes, NULL, GL_STREAM_READ)
2792   Записывает в DestinationBuffer->ShadowSize значение InNumBytes
2795 Вызывает glBindBuffer(GL_COPY_READ_BUFFER, SourceBuffer->Resource)
2796 Вызывает FOpenGL::CopyBufferSubData(GL_COPY_READ_BUFFER, GL_COPY_WRITE_BUFFER, InOffset, 0, InNumBytes)
2797 Вызывает glBindBuffer(GL_COPY_READ_BUFFER, 0)
2798 Вызывает glBindBuffer(GL_COPY_WRITE_BUFFER, 0)
```

<a id="sym-1507570"></a>

## FOpenGLDynamicRHI::RHIPostExternalCommandsReset

Source/Runtime/OpenGLDrv/Private/OpenGLCommands.cpp, строка 2801 · function

```
void FOpenGLDynamicRHI::RHIPostExternalCommandsReset()
```

AST · строки 2801–2895

```
2803 Если ((int)ContextState.Program >= 0)
2805   Вызывает FOpenGL::BindProgramPipeline(ContextState.Program)
2808 Вызывает glViewport( ContextState.Viewport.Min.X, ContextState.Viewport.Min.Y, ContextState.Viewport.Max.X - ContextState.Viewport.Min.X, ContextState.Viewport.Max.Y - ContextState.Viewport.Min.Y )
2815 Вызывает FOpenGL::DepthRange(ContextState.DepthMinZ, ContextState.DepthMaxZ)
2817 Если (ContextState.bScissorEnabled)
2819   Вызывает glEnable(GL_SCISSOR_TEST)
2821 Иначе
2823   Вызывает glDisable(GL_SCISSOR_TEST)
2826 Вызывает glScissor( ContextState.Scissor.Min.X, ContextState.Scissor.Min.Y, ContextState.Scissor.Max.X - ContextState.Scissor.Min.X, ContextState.Scissor.Max.Y - ContextState.Scissor.Min.Y )
2833 Если ((int)ContextState.Framebuffer >= 0)
2835   Вызывает glBindFramebuffer(GL_FRAMEBUFFER, ContextState.Framebuffer)
2837 Если ((int)ContextState.ArrayBufferBound >= 0)
2839   Вызывает glBindBuffer(GL_ARRAY_BUFFER, ContextState.ArrayBufferBound)
2841 Если ((int)ContextState.ElementArrayBufferBound >= 0)
2843   Вызывает glBindBuffer(GL_ELEMENT_ARRAY_BUFFER, ContextState.ElementArrayBufferBound)
2846 Вызывает glBindBuffer(GL_PIXEL_UNPACK_BUFFER, ContextState.PixelUnpackBufferBound)
2847 Вызывает glBindBuffer(GL_UNIFORM_BUFFER, ContextState.UniformBufferBound)
2849 Записывает в ContextState.BlendState значение {}
2851 Вызывает glActiveTexture(GL_TEXTURE0)
2852 Записывает в ContextState.ActiveTexture значение 0
2853 Записывает в ContextState.RasterizerState значение {}
2855 Вызывает UpdateRasterizerStateInOpenGLContext()
2856 Записывает в ContextState.ActiveStreamMask значение 0
2858 Цикл — for (GLuint UniformBufferIndex = 0; UniformBufferIndex < CrossCompiler::NUM_SHADER_STAGES * OGL_MAX_UNIFORM_BUFFER_BINDINGS; UniformBufferIndex++)
2860   Записывает в ContextState.UniformBuffers[UniformBufferIndex] значение FOpenGLCachedUniformBuffer_Invalid
2863 Цикл — for (uint32 Index = 0; Index < NUM_OPENGL_VERTEX_STREAMS; Index++)
2865   Если (ContextState.VertexStreams[Index].VertexBufferResource > 0)
2867     Вызывает FOpenGL::BindVertexBuffer(Index, ContextState.VertexStreams[Index].VertexBufferResource, ContextState.VertexStreams[Index].Offset, ContextState.VertexStreams[Index].Stride)
2869   Иначе
2871     Вызывает FOpenGL::BindVertexBuffer(Index, 0, 0, 0)
2875 Цикл — for (uint32 Index = 0; Index < NUM_OPENGL_VERTEX_STREAMS; Index++)
2877   Если (ContextState.GetVertexAttrEnabled(Index))
2879     Объявляет — FOpenGLCachedAttr& Attr = ContextState.VertexAttrs[Index];
2880     Если (Attr.StreamIndex < NUM_OPENGL_VERTEX_STREAMS && ContextState.VertexStreams[Attr.StreamIndex].VertexBufferResource > 0)
2882       Если (!Attr.bShouldConvertToFloat)
2884         Вызывает FOpenGL::VertexAttribIFormat(Index, Attr.Size, Attr.Type, Attr.StreamOffset)
2886       Иначе
2888         Вызывает FOpenGL::VertexAttribFormat(Index, Attr.Size, Attr.Type, Attr.bNormalized, Attr.StreamOffset)
2890       Вызывает FOpenGL::VertexAttribBinding(Index, Attr.StreamIndex)
2891       Вызывает glEnableVertexAttribArray(Index)
```

<a id="sym-1507571"></a>

## AndroidThunkCpp_IsXRImmersiveHMDApplication

Source/Runtime/OpenGLDrv/Private/OpenGLDevice.cpp, строка 36 · prototype

```
bool AndroidThunkCpp_IsXRImmersiveHMDApplication()
```

Реализация для этой записи пока не установлена.

<a id="sym-1507572"></a>

## BeginFrame_UniformBufferPoolCleanup

Source/Runtime/OpenGLDrv/Private/OpenGLDevice.cpp, строка 94 · prototype

```
void BeginFrame_UniformBufferPoolCleanup()
```

Реализация для этой записи пока не установлена.

<a id="sym-1507573"></a>

## BeginFrame_VertexBufferCleanup

Source/Runtime/OpenGLDrv/Private/OpenGLDevice.cpp, строка 95 · prototype

```
void BeginFrame_VertexBufferCleanup()
```

Реализация для этой записи пока не установлена.

<a id="sym-1507574"></a>

## FOpenGLDynamicRHI::RHIEndFrame

Source/Runtime/OpenGLDrv/Private/OpenGLDevice.cpp, строка 97 · function

```
void FOpenGLDynamicRHI::RHIEndFrame(const FRHIEndFrameArgs & Args)
```

AST · строки 97–108

```
99 Вызывает Profiler.EndFrame(Args)
100 Вызывает KickHint.Reset()
102 Ветка препроцессора — #if PLATFORM_ANDROID //adding #if since not sure if this is required for any other platform.
103   Записывает в PendingState.DepthStencil значение 0
106 Вызывает BeginFrame_UniformBufferPoolCleanup()
107 Вызывает BeginFrame_VertexBufferCleanup()
```

<a id="sym-1507575"></a>

## UE::Jni::FBitmapRendererLegacy::nativeClearCachedAttributeState

Source/Runtime/OpenGLDrv/Private/OpenGLDevice.cpp, строка 112 · function

```
void JNICALL UE::Jni::FBitmapRendererLegacy::nativeClearCachedAttributeState(JNIEnv * jenv,jobject thiz,jint PositionAttrib,jint TexCoordsAttrib)
```

Границы Ctags · строки 112–115

```
114 Вызывает FOpenGLDynamicRHI::Get().ClearCachedAttributeState(PositionAttrib, TexCoordsAttrib)
```

<a id="sym-1507576"></a>

## FOpenGLDynamicRHI::ClearCachedAttributeState

Source/Runtime/OpenGLDrv/Private/OpenGLDevice.cpp, строка 119 · function

```
void FOpenGLDynamicRHI::ClearCachedAttributeState(int32 PositionAttrib,int32 TexCoordsAttrib)
```

AST · строки 119–135

```
122 Вызывает ContextState.SetVertexAttrEnabled(PositionAttrib, false)
123 Записывает в ContextState.VertexAttrs[PositionAttrib].Size значение -1
125 Вызывает ContextState.SetVertexAttrEnabled(TexCoordsAttrib, false)
126 Записывает в ContextState.VertexAttrs[TexCoordsAttrib].Size значение -1
129 Записывает в ContextState.ActiveTexture значение 0
130 Записывает в ContextState.Textures[0].Texture значение nullptr
131 Записывает в ContextState.Textures[0].Target значение 0
134 Вызывает FOpenGL::BindProgramPipeline(ContextState.Program)
```

<a id="sym-1507577"></a>

## GetOpenGLDebugSourceStringARB

Source/Runtime/OpenGLDrv/Private/OpenGLDevice.cpp, строка 144 · function

```
const TCHAR * GetOpenGLDebugSourceStringARB(GLenum Source)
```

AST · строки 144–161

```
146 Объявляет — static const TCHAR* SourceStrings[] = { TEXT("API"), TEXT("System"), TEXT("ShaderCompiler"), TEXT("ThirdParty"), TEXT("Application"), TEXT("Other") };
156 Если (Source >= GL_DEBUG_SOURCE_API_ARB && Source <= GL_DEBUG_SOURCE_OTHER_ARB)
158   Возвращает SourceStrings[Source - GL_DEBUG_SOURCE_API_ARB]
160 Возвращает TEXT("Unknown")
```

<a id="sym-1507578"></a>

## GetOpenGLDebugTypeStringARB

Source/Runtime/OpenGLDrv/Private/OpenGLDevice.cpp, строка 166 · function

```
const TCHAR * GetOpenGLDebugTypeStringARB(GLenum Type)
```

AST · строки 166–198

```
168 Объявляет — static const TCHAR* TypeStrings[] = { TEXT("Error"), TEXT("Deprecated"), TEXT("UndefinedBehavior"), TEXT("Portability"), TEXT("Performance"), TEXT("Other") };
178 Если (Type >= GL_DEBUG_TYPE_ERROR_ARB && Type <= GL_DEBUG_TYPE_OTHER_ARB)
180   Возвращает TypeStrings[Type - GL_DEBUG_TYPE_ERROR_ARB]
182 Ветка препроцессора — #ifdef GL_KHR_debug
184   Объявляет — static const TCHAR* DebugTypeStrings[] = { TEXT("Marker"), TEXT("PushGroup"), TEXT("PopGroup"), };
191   Если (Type >= GL_DEBUG_TYPE_MARKER && Type <= GL_DEBUG_TYPE_POP_GROUP)
193     Возвращает DebugTypeStrings[Type - GL_DEBUG_TYPE_MARKER]
197 Возвращает TEXT("Unknown")
```

<a id="sym-1507579"></a>

## GetOpenGLDebugSeverityStringARB

Source/Runtime/OpenGLDrv/Private/OpenGLDevice.cpp, строка 203 · function

```
const TCHAR * GetOpenGLDebugSeverityStringARB(GLenum Severity)
```

AST · строки 203–221

```
205 Объявляет — static const TCHAR* SeverityStrings[] = { TEXT("High"), TEXT("Medium"), TEXT("Low") };
212 Если (Severity >= GL_DEBUG_SEVERITY_HIGH_ARB && Severity <= GL_DEBUG_SEVERITY_LOW_ARB)
214   Возвращает SeverityStrings[Severity - GL_DEBUG_SEVERITY_HIGH_ARB]
216 Ветка препроцессора — #ifdef GL_KHR_debug
217   Если (Severity == GL_DEBUG_SEVERITY_NOTIFICATION)
218     Возвращает TEXT("Notification")
220 Возвращает TEXT("Unknown")
```

<a id="sym-1507580"></a>

## OpenGLDebugMessageCallbackARB

Source/Runtime/OpenGLDrv/Private/OpenGLDevice.cpp, строка 233 · function

```
void GL_APIENTRY OpenGLDebugMessageCallbackARB(GLenum Source,GLenum Type,GLuint Id,GLenum Severity,GLsizei Length,const GLchar * Message,GLvoid * UserParam)
```

AST · строки 233–279

```
245 Если (GDisableOpenGLDebugOutput)
246   Завершает вызов без значения
247 Ветка препроцессора — #if !NO_LOGGING
248   Объявляет — const TCHAR* SourceStr = GetOpenGLDebugSourceStringARB(Source);
249   Объявляет — const TCHAR* TypeStr = GetOpenGLDebugTypeStringARB(Type);
250   Объявляет — const TCHAR* SeverityStr = GetOpenGLDebugSeverityStringARB(Severity);
252   Объявляет — ELogVerbosity::Type Verbosity = ELogVerbosity::Warning;
253   Если (Type == GL_DEBUG_TYPE_ERROR_ARB && Severity == GL_DEBUG_SEVERITY_HIGH_ARB)
255     Записывает в Verbosity значение ELogVerbosity::Error
258   Если ((Verbosity & ELogVerbosity::VerbosityMask) <= FLogCategoryLogRHI::CompileTimeVerbosity)
260     Если (!LogRHI.IsSuppressed(Verbosity))
262       Вызывает FMsg::Logf(__FILE__, __LINE__, LogRHI.GetCategoryName(), Verbosity, TEXT("GL_DBG: [%s][%s][%s][%u] %s"), SourceStr, TypeStr, SeverityStr, Id, ANSI_TO_TCHAR(Message) )
273     Если (Id == 131186)
275       Объявляет — int A = 5;
```

<a id="sym-1507581"></a>

## GetOpenGLDebugCategoryStringAMD

Source/Runtime/OpenGLDrv/Private/OpenGLDevice.cpp, строка 288 · function

```
const TCHAR * GetOpenGLDebugCategoryStringAMD(GLenum Category)
```

AST · строки 288–307

```
290 Объявляет — static const TCHAR* CategoryStrings[] = { TEXT("API"), TEXT("System"), TEXT("Deprecation"), TEXT("UndefinedBehavior"), TEXT("Performance"), TEXT("ShaderCompiler"), TEXT("Application"), TEXT("Other") };
302 Если (Category >= GL_DEBUG_CATEGORY_API_ERROR_AMD && Category <= GL_DEBUG_CATEGORY_OTHER_AMD)
304   Возвращает CategoryStrings[Category - GL_DEBUG_CATEGORY_API_ERROR_AMD]
306 Возвращает TEXT("Unknown")
```

<a id="sym-1507582"></a>

## GetOpenGLDebugSeverityStringAMD

Source/Runtime/OpenGLDrv/Private/OpenGLDevice.cpp, строка 312 · function

```
const TCHAR * GetOpenGLDebugSeverityStringAMD(GLenum Severity)
```

AST · строки 312–326

```
314 Объявляет — static const TCHAR* SeverityStrings[] = { TEXT("High"), TEXT("Medium"), TEXT("Low") };
321 Если (Severity >= GL_DEBUG_SEVERITY_HIGH_AMD && Severity <= GL_DEBUG_SEVERITY_LOW_AMD)
323   Возвращает SeverityStrings[Severity - GL_DEBUG_SEVERITY_HIGH_AMD]
325 Возвращает TEXT("Unknown")
```

<a id="sym-1507583"></a>

## OpenGLDebugMessageCallbackAMD

Source/Runtime/OpenGLDrv/Private/OpenGLDevice.cpp, строка 331 · function

```
void APIENTRY OpenGLDebugMessageCallbackAMD(GLuint Id,GLenum Category,GLenum Severity,GLsizei Length,const GLchar * Message,GLvoid * UserParam)
```

AST · строки 331–363

```
339 Ветка препроцессора — #if !NO_LOGGING
340   Объявляет — const TCHAR* CategoryStr = GetOpenGLDebugCategoryStringAMD(Category);
341   Объявляет — const TCHAR* SeverityStr = GetOpenGLDebugSeverityStringAMD(Severity);
343   Объявляет — ELogVerbosity::Type Verbosity = ELogVerbosity::Warning;
344   Если (Severity == GL_DEBUG_SEVERITY_HIGH_AMD)
346     Записывает в Verbosity значение ELogVerbosity::Fatal
349   Если ((Verbosity & ELogVerbosity::VerbosityMask) <= FLogCategoryLogRHI::CompileTimeVerbosity)
351     Если (!LogRHI.IsSuppressed(Verbosity))
353       Вызывает FMsg::Logf(__FILE__, __LINE__, LogRHI.GetCategoryName(), Verbosity, TEXT("[%s][%s][%u] %s"), CategoryStr, SeverityStr, Id, ANSI_TO_TCHAR(Message) )
```

<a id="sym-1507584"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/OpenGLDrv/Private/OpenGLDevice.cpp, строка 382 · prototype

```
ENUM_CLASS_FLAGS(EOpenGLFormatCapabilities)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1507585"></a>

## GetOpenGLFormatCapabilities

Source/Runtime/OpenGLDrv/Private/OpenGLDevice.cpp, строка 384 · function

```
EOpenGLFormatCapabilities GetOpenGLFormatCapabilities(const FOpenGLTextureFormat & GLFormat)
```

AST · строки 384–500

```
386 Объявляет — EOpenGLFormatCapabilities Capabilities = EOpenGLFormatCapabilities::None;
388 Выбор ветви — switch (GLFormat.InternalFormat[0])
390   Ветка default
390     Вызывает checkNoEntry()
391   Ветка GL_NONE
392     Выходит из ближайшего цикла или switch — break;
394   Ветка GL_R8
395   Ветка GL_RG8
396   Ветка GL_RGB8
397   Ветка GL_RGBA4
398   Ветка GL_RGB10_A2
399   Ветка GL_SRGB8_ALPHA8
400   Ветка GL_R16F
401   Ветка GL_RG16F
402   Ветка GL_RGBA16
403   Ветка GL_RGB565
404   Ветка GL_RGB5_A1
405   Ветка GL_R11F_G11F_B10F
406     Обновляет Capabilities операцией |= с EOpenGLFormatCapabilities::Texture | EOpenGLFormatCapabilities::Render | EOpenGLFormatCapabilities::Filterable
407     Выходит из ближайшего цикла или switch — break;
409   Ветка GL_RGBA8
410   Ветка GL_RGBA16F
411     Обновляет Capabilities операцией |= с EOpenGLFormatCapabilities::Texture | EOpenGLFormatCapabilities::Render | EOpenGLFormatCapabilities::Filterable | EOpenGLFormatCapabilities::Image
412     Выходит из ближайшего цикла или switch — break;
414   Ветка GL_R16
415   Ветка GL_RGB10_A2UI
416   Ветка GL_RG32F
417   Ветка GL_R8I
418   Ветка GL_R8UI
419   Ветка GL_R16I
420   Ветка GL_R16UI
421   Ветка GL_RG8I
422   Ветка GL_RG8UI
423   Ветка GL_RG16I
424   Ветка GL_RG16UI
425   Ветка GL_RG32I
426   Ветка GL_RG32UI
427     Обновляет Capabilities операцией |= с EOpenGLFormatCapabilities::Texture | EOpenGLFormatCapabilities::Render
428     Выходит из ближайшего цикла или switch — break;
430   Ветка GL_R32I
431   Ветка GL_R32F
432   Ветка GL_R32UI
433   Ветка GL_RGBA8I
434   Ветка GL_RGBA8UI
435   Ветка GL_RGBA16I
436   Ветка GL_RGBA16UI
437   Ветка GL_RGBA32I
438   Ветка GL_RGBA32F
439   Ветка GL_RGBA32UI
440     Обновляет Capabilities операцией |= с EOpenGLFormatCapabilities::Texture | EOpenGLFormatCapabilities::Render | EOpenGLFormatCapabilities::Image
441     Выходит из ближайшего цикла или switch — break;
443   Ветка GL_RGB32F
444   Ветка GL_RGB8I
445   Ветка GL_RGB8UI
446   Ветка GL_RGB16I
447   Ветка GL_RGB16UI
448   Ветка GL_RGB32I
449   Ветка GL_RGB32UI
450     Обновляет Capabilities операцией |= с EOpenGLFormatCapabilities::Texture
451     Выходит из ближайшего цикла или switch — break;
453   Ветка GL_DEPTH24_STENCIL8
454   Ветка GL_DEPTH32F_STENCIL8
455   Ветка GL_DEPTH_COMPONENT16
456   Ветка GL_DEPTH_COMPONENT24
457     Обновляет Capabilities операцией |= с EOpenGLFormatCapabilities::Texture | EOpenGLFormatCapabilities::Render | EOpenGLFormatCapabilities::Filterable | EOpenGLFormatCapabilities::DepthStencil
458     Выходит из ближайшего цикла или switch — break;
460   Ветка препроцессора — #if PLATFORM_ANDROID
461     Ветка GL_COMPRESSED_RGB8_ETC2
462     Ветка GL_COMPRESSED_RGBA8_ETC2_EAC
463     Ветка GL_COMPRESSED_R11_EAC
464     Ветка GL_COMPRESSED_RG11_EAC
467   Ветка препроцессора — #if PLATFORM_DESKTOP
468     Ветка GL_COMPRESSED_RG_RGTC2
469     Ветка GL_COMPRESSED_RED_RGTC1
470     Ветка GL_RG16
471     Ветка GL_RG16_SNORM
472     Ветка GL_COMPRESSED_RGBA_BPTC_UNORM
473     Ветка GL_COMPRESSED_RGB_BPTC_UNSIGNED_FLOAT
476   Ветка GL_COMPRESSED_RGBA_S3TC_DXT1_EXT
477   Ветка GL_COMPRESSED_RGBA_S3TC_DXT3_EXT
478   Ветка GL_COMPRESSED_RGBA_S3TC_DXT5_EXT
480   Ветка GL_COMPRESSED_RGBA_ASTC_4x4_KHR
481   Ветка GL_COMPRESSED_RGBA_ASTC_6x6_KHR
482   Ветка GL_COMPRESSED_RGBA_ASTC_8x8_KHR
483   Ветка GL_COMPRESSED_RGBA_ASTC_10x10_KHR
484   Ветка GL_COMPRESSED_RGBA_ASTC_12x12_KHR
486   Ветка GL_R8_SNORM
487   Ветка GL_RG8_SNORM
488   Ветка GL_RGB8_SNORM
489   Ветка GL_RGB9_E5
490   Ветка GL_RGB16F
491     Обновляет Capabilities операцией |= с EOpenGLFormatCapabilities::Texture | EOpenGLFormatCapabilities::Filterable
492     Выходит из ближайшего цикла или switch — break;
494   Ветка GL_RGBA8_SNORM
495     Обновляет Capabilities операцией |= с EOpenGLFormatCapabilities::Texture | EOpenGLFormatCapabilities::Filterable | EOpenGLFormatCapabilities::Image
496     Выходит из ближайшего цикла или switch — break;
499 Возвращает Capabilities
```

<a id="sym-1507586"></a>

## SetupTextureFormat

Source/Runtime/OpenGLDrv/Private/OpenGLDevice.cpp, строка 502 · function

```
void SetupTextureFormat(EPixelFormat Format,const FOpenGLTextureFormat & GLFormat)
```

AST · строки 502–559

```
504 Записывает в GOpenGLTextureFormats[Format] значение GLFormat
505 Записывает в GPixelFormats[Format].Supported значение (GLFormat.Format != GL_NONE && (GLFormat.InternalFormat[0] != GL_NONE || GLFormat.InternalFormat[1] != GL_NONE))
506 Записывает в GPixelFormats[Format].PlatformFormat значение GLFormat.InternalFormat[0]
508 Если (GPixelFormats[Format].Supported)
510   Объявляет — EPixelFormatCapabilities& Capabilities = GPixelFormats[Format].Capabilities;
511   Объявляет — EOpenGLFormatCapabilities OpenGLCapabilities = GetOpenGLFormatCapabilities(GLFormat);
513   Если (EnumHasAllFlags(OpenGLCapabilities, EOpenGLFormatCapabilities::Texture))
515     Вызывает EnumAddFlags(Capabilities, EPixelFormatCapabilities::Texture1D)
516     Вызывает EnumAddFlags(Capabilities, EPixelFormatCapabilities::Texture2D)
517     Вызывает EnumAddFlags(Capabilities, EPixelFormatCapabilities::Texture3D)
518     Вызывает EnumAddFlags(Capabilities, EPixelFormatCapabilities::TextureCube)
520     Вызывает EnumAddFlags(Capabilities, EPixelFormatCapabilities::TextureMipmaps)
521     Вызывает EnumAddFlags(Capabilities, EPixelFormatCapabilities::TextureLoad)
522     Вызывает EnumAddFlags(Capabilities, EPixelFormatCapabilities::TextureSample)
523     Вызывает EnumAddFlags(Capabilities, EPixelFormatCapabilities::TextureGather)
526   Если (EnumHasAllFlags(OpenGLCapabilities, EOpenGLFormatCapabilities::Filterable))
528     Вызывает EnumAddFlags(Capabilities, EPixelFormatCapabilities::TextureFilterable)
531   Если (EnumHasAllFlags(OpenGLCapabilities, EOpenGLFormatCapabilities::Render))
533     Вызывает EnumAddFlags(Capabilities, EPixelFormatCapabilities::RenderTarget)
534     Вызывает EnumAddFlags(Capabilities, EPixelFormatCapabilities::TextureBlendable)
537   Если (EnumHasAllFlags(OpenGLCapabilities, EOpenGLFormatCapabilities::DepthStencil))
539     Вызывает EnumAddFlags(Capabilities, EPixelFormatCapabilities::DepthStencil)
542   Если (EnumHasAllFlags(OpenGLCapabilities, EOpenGLFormatCapabilities::Image))
544     Вызывает EnumAddFlags(Capabilities, EPixelFormatCapabilities::TextureAtomics)
545     Вызывает EnumAddFlags(Capabilities, EPixelFormatCapabilities::TextureStore)
547     Вызывает EnumAddFlags(Capabilities, EPixelFormatCapabilities::Buffer)
548     Вызывает EnumAddFlags(Capabilities, EPixelFormatCapabilities::VertexBuffer)
549     Вызывает EnumAddFlags(Capabilities, EPixelFormatCapabilities::IndexBuffer)
550     Вызывает EnumAddFlags(Capabilities, EPixelFormatCapabilities::BufferLoad)
551     Вызывает EnumAddFlags(Capabilities, EPixelFormatCapabilities::BufferStore)
552     Вызывает EnumAddFlags(Capabilities, EPixelFormatCapabilities::BufferAtomics)
554     Вызывает EnumAddFlags(Capabilities, EPixelFormatCapabilities::UAV)
555     Вызывает EnumAddFlags(Capabilities, EPixelFormatCapabilities::TypedUAVLoad)
556     Вызывает EnumAddFlags(Capabilities, EPixelFormatCapabilities::TypedUAVStore)
```

<a id="sym-1507587"></a>

## InitDebugContext

Source/Runtime/OpenGLDrv/Private/OpenGLDevice.cpp, строка 562 · function

```
void InitDebugContext()
```

AST · строки 562–648

```
565 Вызывает VERIFY_GL(__FUNCTION__)
566 Объявляет — bool bDebugOutputInitialized = false;
567 Если (!IsOGLDebugOutputEnabled())
569   Завершает вызов без значения
572 Ветка препроцессора — #if ENABLE_DEBUG_OUTPUT
573   Ветка препроцессора — #if defined(GL_ARB_debug_output)
574     Если (glDebugMessageCallbackARB)
577       Вызывает glEnable(GL_DEBUG_OUTPUT_SYNCHRONOUS)
578       Вызывает glDebugMessageCallbackARB(GLDEBUGPROCARB(OpenGLDebugMessageCallbackARB), /*UserParam=*/ NULL)
579       Записывает в bDebugOutputInitialized значение (glGetError() == GL_NO_ERROR)
581     Ветка препроцессора — #elif defined(GL_KHR_debug)
583       Если (glDebugMessageCallbackKHR)
585         Вызывает glDebugMessageCallbackKHR(GLDEBUGPROCKHR(OpenGLDebugMessageCallbackARB), /*UserParam=*/ NULL)
586         Записывает в bDebugOutputInitialized значение (glGetError() == GL_NO_ERROR)
589   Ветка препроцессора — #if defined(GL_AMD_debug_output)
590     Если (glDebugMessageCallbackAMD && !bDebugOutputInitialized)
592       Вызывает glDebugMessageCallbackAMD(OpenGLDebugMessageCallbackAMD, /*UserParam=*/ NULL)
593       Записывает в bDebugOutputInitialized значение (glGetError() == GL_NO_ERROR)
598 Если (!bDebugOutputInitialized)
600   Вызывает UE_LOGF(LogRHI,Warning,"OpenGL debug output extension not supported!")
602 Иначе
604   Вызывает UE_LOGF(LogRHI, Log, "OpenGL debug output extension enabled!")
608 Ветка препроцессора — #if ENABLE_OPENGL_DEBUG_GROUPS && defined(GL_ARB_debug_output) && GL_ARB_debug_output && GL_KHR_debug
609   Если (glDebugMessageControlARB && bDebugOutputInitialized)
611     Вызывает glDebugMessageControlARB(GL_DEBUG_SOURCE_APPLICATION_ARB, GL_DEBUG_TYPE_MARKER, GL_DONT_CARE, 0, NULL, GL_FALSE)
612     Вызывает glDebugMessageControlARB(GL_DEBUG_SOURCE_APPLICATION_ARB, GL_DEBUG_TYPE_PUSH_GROUP, GL_DONT_CARE, 0, NULL, GL_FALSE)
613     Вызывает glDebugMessageControlARB(GL_DEBUG_SOURCE_APPLICATION_ARB, GL_DEBUG_TYPE_POP_GROUP, GL_DONT_CARE, 0, NULL, GL_FALSE)
614     Ветка препроцессора — #ifdef GL_KHR_debug
615       Вызывает glDebugMessageControlARB(GL_DEBUG_SOURCE_API_ARB, GL_DEBUG_TYPE_OTHER_ARB, GL_DEBUG_SEVERITY_NOTIFICATION, 0, NULL, GL_FALSE)
617     Вызывает UE_LOGF(LogRHI,Verbose,"disabling reporting back of debug groups and markers to the OpenGL debug output callback")
619   Ветка препроцессора — #elif ENABLE_OPENGL_DEBUG_GROUPS && !defined(GL_ARB_debug_output) && defined(GL_KHR_debug) && GL_KHR_debug
620     Если (glDebugMessageControlKHR)
622       Вызывает glDebugMessageControlKHR(GL_DEBUG_SOURCE_APPLICATION_KHR, GL_DEBUG_TYPE_MARKER_KHR, GL_DONT_CARE, 0, NULL, GL_FALSE)
623       Вызывает glDebugMessageControlKHR(GL_DEBUG_SOURCE_APPLICATION_KHR, GL_DEBUG_TYPE_PUSH_GROUP_KHR, GL_DONT_CARE, 0, NULL, GL_FALSE)
624       Вызывает glDebugMessageControlKHR(GL_DEBUG_SOURCE_APPLICATION_KHR, GL_DEBUG_TYPE_POP_GROUP_KHR, GL_DONT_CARE, 0, NULL, GL_FALSE)
625       Вызывает glDebugMessageControlKHR(GL_DEBUG_SOURCE_API_KHR, GL_DEBUG_TYPE_OTHER_KHR, GL_DEBUG_SEVERITY_NOTIFICATION, 0, NULL, GL_FALSE)
627       Объявляет — GLenum Severity;
628       Объявляет — const bool bAllowPerformanceMessages = GetOGLDebugOutputLevel() >= 5;
629       Выбор ветви — switch (GetOGLDebugOutputLevel())
631         Ветка 5
631           Записывает в Severity значение GL_DONT_CARE
631           Выходит из ближайшего цикла или switch — break;
632         Ветка 4
632           Записывает в Severity значение GL_DEBUG_SEVERITY_NOTIFICATION
632           Выходит из ближайшего цикла или switch — break;
633         Ветка 3
633           Записывает в Severity значение GL_DEBUG_SEVERITY_LOW_ARB
633           Выходит из ближайшего цикла или switch — break;
634         Ветка 2
634           Записывает в Severity значение GL_DEBUG_SEVERITY_MEDIUM_ARB
634           Выходит из ближайшего цикла или switch — break;
635         Ветка 1
636           Операция — [[fallthrough]];
637         Ветка default
637           Записывает в Severity значение GL_DEBUG_SEVERITY_HIGH_ARB
637           Выходит из ближайшего цикла или switch — break;
639       Вызывает glDebugMessageControlKHR(GL_DONT_CARE, GL_DONT_CARE, Severity, 0, NULL, GL_TRUE)
640       Если ( !bAllowPerformanceMessages)
642         Вызывает glDebugMessageControlKHR(GL_DONT_CARE, GL_DEBUG_TYPE_PERFORMANCE_KHR, GL_DONT_CARE, 0, NULL, GL_FALSE)
645       Вызывает UE_LOGF(LogRHI,Verbose,"disabling reporting back of debug groups and markers to the OpenGL debug output callback")
```

<a id="sym-1507588"></a>

## ApplyExtensionsOverrides

Source/Runtime/OpenGLDrv/Private/OpenGLDevice.cpp, строка 662 · function

```
void ApplyExtensionsOverrides(FString & ExtensionsString)
```

AST · строки 662–697

```
666 Объявляет — TArray<FString> ExtList;
667 Объявляет — FString ExtString = CVarOpenGLStripExtensions.GetValueOnAnyThread();
668 Вызывает ExtString.ParseIntoArray(ExtList, TEXT(","), /*InCullEmpty=*/true)
670 Перебор — for (FString& ExtName : ExtList)
672   Вызывает ExtName.TrimStartAndEndInline()
673   Если (ExtensionsString.ReplaceInline(*ExtName, TEXT("")) > 0)
675     Вызывает UE_LOGF(LogRHI, Log, "Stripped extension: %ls", *ExtName)
682 Объявляет — TArray<FString> ExtList;
683 Объявляет — FString ExtString = CVarOpenGLAddExtensions.GetValueOnAnyThread();
684 Вызывает ExtString.ParseIntoArray(ExtList, TEXT(","), /*InCullEmpty=*/true)
686 Перебор — for (FString& ExtName : ExtList)
688   Вызывает ExtName.TrimStartAndEndInline()
689   Если (!ExtensionsString.Contains(ExtName))
691     Вызывает ExtensionsString.Append(TEXT(" "))
692     Вызывает ExtensionsString.Append(ExtName)
693     Вызывает UE_LOGF(LogRHI, Log, "Added extension: %ls", *ExtName)
```

<a id="sym-1507589"></a>

## InitRHICapabilitiesForGL

Source/Runtime/OpenGLDrv/Private/OpenGLDevice.cpp, строка 703 · function

```
void InitRHICapabilitiesForGL()
```

AST с фрагментами · строки 703–1146

```
705 Вызывает VERIFY_GL_SCOPE()
707 Записывает в GTexturePoolSize значение 0
708 Записывает в GPoolSizeVRAMPercentage значение 0
709 Ветка препроцессора — #if PLATFORM_WINDOWS || PLATFORM_LINUX
710   Вызывает GConfig->GetInt( TEXT( "TextureStreaming" ), TEXT( "PoolSizeVRAMPercentage" ), GPoolSizeVRAMPercentage, GEngineIni )
714 Ветка препроцессора — #if !defined(__GNUC__) && !defined(__clang__) && !defined(__INTEL_COMPILER) && !(defined(_MSC_VER) && _MSC_VER >= 1900)
715   Операция — #define LOG_GL_STRING(StringEnum) UE_LOG(LogRHI, Log, TEXT("  ") ## TEXT(#StringEnum) ## TEXT(": %s"), ANSI_TO_TCHAR((const ANSICHAR*)glGetString(StringEnum)))
716   Ветка препроцессора — #else
717     Операция — #define LOG_GL_STRING(StringEnum) UE_LOG(LogRHI, Log, TEXT("  " #StringEnum ": %s"), ANSI_TO_TCHAR((const ANSICHAR*)glGetString(StringEnum)))
719 Вызывает UE_LOGF(LogRHI, Log, "Initializing OpenGL RHI")
720 Вызывает LOG_GL_STRING(GL_VENDOR)
721 Вызывает LOG_GL_STRING(GL_RENDERER)
722 Вызывает LOG_GL_STRING(GL_VERSION)
723 Вызывает LOG_GL_STRING(GL_SHADING_LANGUAGE_VERSION)
724 Операция — #undef LOG_GL_STRING
726 Записывает в GRHIAdapterName значение FOpenGL::GetAdapterName()
727 Записывает в GRHIAdapterInternalDriverVersion значение ANSI_TO_TCHAR((const ANSICHAR*)glGetString(GL_VERSION))
730 Записывает в GMaxRHIFeatureLevel значение ERHIFeatureLevel::ES3_1
731 Записывает в GMaxRHIShaderPlatform значение FOpenGL::GetShaderPlatform()
733 Записывает в GRHIMaximumInFlightQueries значение 4000
736 Ветка препроцессора — #if PLATFORM_WINDOWS
737   Объявляет — bool bWindowsSwapControlExtensionPresent = false;
740 Объявляет — extern void GetExtensionsString( FString& ExtensionsString);
741 Объявляет — FString ExtensionsString;
743 Вызывает GetExtensionsString(ExtensionsString)
745 Ветка препроцессора — #if PLATFORM_WINDOWS
746   Если (ExtensionsString.Contains(TEXT("WGL_EXT_swap_control")))
748     Записывает в bWindowsSwapControlExtensionPresent значение true
753 Вызывает UE_LOGF(LogRHI, Log, "OpenGL Extensions:")
754 Объявляет — TArray<FString> GLExtensionArray;
755 Вызывает ExtensionsString.ParseIntoArray(GLExtensionArray, TEXT(" "), true)
756 Цикл — for (int ExtIndex = 0; ExtIndex < GLExtensionArray.Num(); ExtIndex++)
758   Вызывает UE_LOGF(LogRHI, Log, "  %ls", *GLExtensionArray[ExtIndex])
761 Вызывает ApplyExtensionsOverrides(ExtensionsString)
763 Вызывает FOpenGL::ProcessExtensions(ExtensionsString)
766 Ветка препроцессора — #if PLATFORM_WINDOWS
767   Объявляет — PRAGMA_DISABLE_CAST_FUNCTION_TYPE_MISMATCH_WARNINGS if (!bWindowsSwapControlExtensionPresent)
771   Объявляет — PFNWGLGETEXTENSIONSSTRINGEXTPROC wglGetExtensionsStringEXT_ProcAddress = (PFNWGLGETEXTENSIONSSTRINGEXTPROC) wglGetProcAddress("wglGetExtensionsStringEXT");
774   Если (strstr(wglGetExtensionsStringEXT_ProcAddress(), "WGL_EXT_swap_control") != NULL)
776     Записывает в bWindowsSwapControlExtensionPresent значение true
780   Если (bWindowsSwapControlExtensionPresent)
782     Записывает в wglSwapIntervalEXT_ProcAddress значение (PFNWGLSWAPINTERVALEXTPROC) wglGetProcAddress("wglSwapIntervalEXT")
784   Объявляет — PRAGMA_ENABLE_CAST_FUNCTION_TYPE_MISMATCH_WARNINGS #endif // Set debug flag if context was setup with debugging FOpenGL::InitDebugContext();
791   Ветка препроцессора — #if !defined(__GNUC__) && !defined(__clang__) && !defined(__INTEL_COMPILER) && !(defined(_MSC_VER) && _MSC_VER >= 1900)
792     Операция — #define LOG_AND_GET_GL_INT_TEMP(IntEnum,Default) GLint Value_##IntEnum = Default; if (IntEnum) {glGetIntegerv(IntEnum, &Value_##IntEnum); glGetError();} else {Value_##IntEnum = Default;} UE_LOG(LogRHI, Log, TEXT("  ") ## TEXT(#IntEnum) ## TEXT(": %d"), Value_##IntEnum)
793     Ветка препроцессора — #else
794       Операция — #define LOG_AND_GET_GL_INT_TEMP(IntEnum,Default) GLint Value_##IntEnum = Default; if (IntEnum) {glGetIntegerv(IntEnum, &Value_##IntEnum); glGetError();} else {Value_##IntEnum = Default;} UE_LOG(LogRHI, Log, TEXT("  " #IntEnum ": %d"), Value_##IntEnum)
796   Вызывает LOG_AND_GET_GL_INT_TEMP(GL_MAX_TEXTURE_SIZE, 0)
797   Ветка препроцессора — #if defined(GL_MAX_TEXTURE_BUFFER_SIZE)
798     Вызывает LOG_AND_GET_GL_INT_TEMP(GL_MAX_TEXTURE_BUFFER_SIZE, 0)
800   Вызывает LOG_AND_GET_GL_INT_TEMP(GL_MAX_CUBE_MAP_TEXTURE_SIZE, 0)
801   Ветка препроцессора — #if defined(GL_MAX_ARRAY_TEXTURE_LAYERS) && GL_MAX_ARRAY_TEXTURE_LAYERS
802     Вызывает LOG_AND_GET_GL_INT_TEMP(GL_MAX_ARRAY_TEXTURE_LAYERS, 0)
804   Ветка препроцессора — #if GL_MAX_3D_TEXTURE_SIZE
805     Вызывает LOG_AND_GET_GL_INT_TEMP(GL_MAX_3D_TEXTURE_SIZE, 0)
807   Вызывает LOG_AND_GET_GL_INT_TEMP(GL_MAX_RENDERBUFFER_SIZE, 0)
808   Вызывает LOG_AND_GET_GL_INT_TEMP(GL_MAX_TEXTURE_IMAGE_UNITS, 0)
810   Вызывает LOG_AND_GET_GL_INT_TEMP(GL_MAX_DRAW_BUFFERS, 1)
811   Записывает в GMaxOpenGLDrawBuffers значение FMath::Min(Value_GL_MAX_DRAW_BUFFERS, (GLint)MaxSimultaneousRenderTargets)
813   Вызывает LOG_AND_GET_GL_INT_TEMP(GL_MAX_COLOR_ATTACHMENTS, 1)
814   Вызывает LOG_AND_GET_GL_INT_TEMP(GL_MAX_SAMPLES, 1)
815   Вызывает LOG_AND_GET_GL_INT_TEMP(GL_MAX_COLOR_TEXTURE_SAMPLES, 1)
816   Вызывает LOG_AND_GET_GL_INT_TEMP(GL_MAX_DEPTH_TEXTURE_SAMPLES, 1)
817   Вызывает LOG_AND_GET_GL_INT_TEMP(GL_MAX_INTEGER_SAMPLES, 1)
818   Вызывает LOG_AND_GET_GL_INT_TEMP(GL_MAX_COMBINED_TEXTURE_IMAGE_UNITS, 0)
819   Вызывает LOG_AND_GET_GL_INT_TEMP(GL_MAX_VERTEX_ATTRIBS, 0)
821   Вызывает LOG_AND_GET_GL_INT_TEMP(GL_MAX_COMPUTE_WORK_GROUP_INVOCATIONS, 0)
822   Вызывает LOG_AND_GET_GL_INT_TEMP(GL_MAX_COMPUTE_SHARED_MEMORY_SIZE, 0)
825   Если (FParse::Param(FCommandLine::Get(), TEXT("quad_buffer_stereo")))
827     Объявляет — GLboolean Result = GL_FALSE;
828     Вызывает glGetBooleanv(GL_STEREO, &Result)
830     Вызывает glGetError()
831     Записывает в GSupportsQuadBufferStereo значение (Result == GL_TRUE)
834   Если (FOpenGL::SupportsTextureFilterAnisotropic())
836     Вызывает LOG_AND_GET_GL_INT_TEMP(GL_MAX_TEXTURE_MAX_ANISOTROPY_EXT, 0)
837     Записывает в GMaxOpenGLTextureFilterAnisotropic значение Value_GL_MAX_TEXTURE_MAX_ANISOTROPY_EXT
840   Если (FOpenGL::SupportsPixelLocalStorage())
842     Вызывает LOG_AND_GET_GL_INT_TEMP(GL_MAX_SHADER_PIXEL_LOCAL_STORAGE_SIZE_EXT, 0)
844   Операция — #undef LOG_AND_GET_GL_INT_TEMP
846   Записывает в GMaxOpenGLColorSamples значение Value_GL_MAX_COLOR_TEXTURE_SAMPLES
847   Записывает в GMaxOpenGLDepthSamples значение Value_GL_MAX_DEPTH_TEXTURE_SAMPLES
848   Записывает в GMaxOpenGLIntegerSamples значение Value_GL_MAX_INTEGER_SAMPLES
852   Ветка препроцессора — #if !PLATFORM_ANDROID
853     Вызывает check(Value_GL_MAX_COLOR_ATTACHMENTS >= MaxSimultaneousRenderTargets)
860   Ветка препроцессора — #if 0
862     Объявляет — bool bSupportsCompressedTextures = true;
864     Объявляет — FString CompressedFormatsString = "  GL_COMPRESSED_TEXTURE_FORMATS:";
865     Объявляет — TArray<GLint> CompressedFormats;
866     Объявляет — GLint NumCompressedFormats = 0;
867     Вызывает glGetIntegerv(GL_NUM_COMPRESSED_TEXTURE_FORMATS, &NumCompressedFormats)
868     Вызывает CompressedFormats.Empty(NumCompressedFormats)
869     Вызывает CompressedFormats.AddZeroed(NumCompressedFormats)
870     Вызывает glGetIntegerv(GL_COMPRESSED_TEXTURE_FORMATS, CompressedFormats.GetTypedData())
872     Операция — #define CHECK_COMPRESSED_FORMAT(GLName) if (CompressedFormats.Contains(GLName)) { CompressedFormatsString += TEXT(" ") TEXT(#GLName); } else { bSupportsCompressedTextures = false; }
873     Вызывает CHECK_COMPRESSED_FORMAT(GL_COMPRESSED_RGB_S3TC_DXT1_EXT)
874     Вызывает CHECK_COMPRESSED_FORMAT(GL_COMPRESSED_SRGB_S3TC_DXT1_EXT)
875     Вызывает CHECK_COMPRESSED_FORMAT(GL_COMPRESSED_RGBA_S3TC_DXT3_EXT)
876     Вызывает CHECK_COMPRESSED_FORMAT(GL_COMPRESSED_SRGB_ALPHA_S3TC_DXT3_EXT)
877     Вызывает CHECK_COMPRESSED_FORMAT(GL_COMPRESSED_RGBA_S3TC_DXT5_EXT)
878     Вызывает CHECK_COMPRESSED_FORMAT(GL_COMPRESSED_SRGB_ALPHA_S3TC_DXT5_EXT)
880     Операция — #undef CHECK_COMPRESSED_FORMAT
884     Обновляет CompressedFormatsString операцией += с TEXT(" GL_COMPRESSED_RG_RGTC2")
886     Вызывает UE_LOG(LogRHI, Log, *CompressedFormatsString)
888     Вызывает check(bSupportsCompressedTextures)
892   Объявляет — const GLint MajorVersion = FOpenGL::GetMajorVersion();
893   Объявляет — const GLint MinorVersion = FOpenGL::GetMinorVersion();
896   Записывает в GRHISupportsRHIThread значение (GMaxRHIFeatureLevel <= ERHIFeatureLevel::ES3_1 && CVarAllowRGLHIThread.GetValueOnAnyThread())
898   Записывает в GRHISupportsMultithreadedResources значение GRHISupportsRHIThread
901   Записывает в GRHISupportsTextureViews значение false
904   Записывает в GUseEmulatedUniformBuffers значение IsUsingEmulatedUniformBuffers(GMaxRHIShaderPlatform)
906   Объявляет — FString FeatureLevelName;
907   Вызывает GetFeatureLevelName(GMaxRHIFeatureLevel, FeatureLevelName)
908   Объявляет — FString ShaderPlatformName = LegacyShaderPlatformToShaderFormat(GMaxRHIShaderPlatform).ToString();
910   Вызывает UE_LOGF(LogRHI, Log, "OpenGL MajorVersion = %d, MinorVersion = %d, ShaderPlatform = %ls, FeatureLevel = %ls", MajorVersion, MinorVersion, *ShaderPlatformName, *FeatureLevelName)
911   Ветка препроцессора — #if PLATFORM_ANDROID
912     Вызывает UE_LOGF(LogRHI, Log, "PLATFORM_ANDROID")
915   Записывает в GMaxTextureSamplers значение Value_GL_MAX_TEXTURE_IMAGE_UNITS
916   Записывает в GMaxTextureMipCount значение FMath::CeilLogTwo(Value_GL_MAX_TEXTURE_SIZE) + 1
917   Записывает в GMaxTextureMipCount значение FMath::Min<int32>(MAX_TEXTURE_MIP_COUNT, GMaxTextureMipCount)
918   Записывает в GMaxTextureDimensions значение Value_GL_MAX_TEXTURE_SIZE
920   Записывает в GRHIGlobals.MaxViewSizeBytesForNonTypedBuffer значение 1 << 27
921   Ветка препроцессора — #if defined(GL_MAX_TEXTURE_BUFFER_SIZE)
922     Записывает в GRHIGlobals.MaxViewDimensionForTypedBuffer значение Value_GL_MAX_TEXTURE_BUFFER_SIZE
923     Ветка препроцессора — #else
924       Записывает в GRHIGlobals.MaxViewDimensionForTypedBuffer значение 1 << 27
927   Записывает в GMaxCubeTextureDimensions значение Value_GL_MAX_CUBE_MAP_TEXTURE_SIZE
928   Ветка препроцессора — #if defined(GL_MAX_ARRAY_TEXTURE_LAYERS) && GL_MAX_ARRAY_TEXTURE_LAYERS
929     Записывает в GMaxTextureArrayLayers значение Value_GL_MAX_ARRAY_TEXTURE_LAYERS
932   Ветка препроцессора — #if defined(GL_MAX_COMPUTE_SHARED_MEMORY_SIZE)
933     Записывает в GMaxComputeSharedMemory значение Value_GL_MAX_COMPUTE_SHARED_MEMORY_SIZE
936   Записывает в GMaxWorkGroupInvocations значение Value_GL_MAX_COMPUTE_WORK_GROUP_INVOCATIONS
938   Записывает в GSupportsParallelRenderingTasksWithSeparateRHIThread значение false
939   Записывает в GRHIThreadNeedsKicking значение true
940   Записывает в GRHISupportsExactOcclusionQueries значение FOpenGL::SupportsExactOcclusionQueries()
942   Записывает в GSupportsVolumeTextureRendering значение FOpenGL::SupportsVolumeTextureRendering()
943   Записывает в GSupportsRenderDepthTargetableShaderResources значение true
944   Записывает в GSupportsRenderTargetFormat_PF_G8 значение true
945   Записывает в GSupportsSeparateRenderTargetBlendState значение FOpenGL::SupportsSeparateAlphaBlend()
946   Записывает в GSupportsDepthBoundsTest значение FOpenGL::SupportsDepthBoundsTest()
948   Записывает в GSupportsRenderTargetFormat_PF_FloatRGBA значение FOpenGL::SupportsColorBufferHalfFloat()
950   Записывает в GSupportsWideMRT значение FOpenGL::SupportsWideMRT()
951   Записывает в GSupportsTexture3D значение FOpenGL::SupportsTexture3D()
952   Записывает в GSupportsMobileMultiView значение FOpenGL::SupportsMobileMultiView()
953   Записывает в GSupportsImageExternal значение FOpenGL::SupportsImageExternal()
955   Записывает в GSupportsShaderFramebufferFetch значение FOpenGL::SupportsShaderFramebufferFetch()
956   Записывает в GSupportsShaderMRTFramebufferFetch значение FOpenGL::SupportsShaderMRTFramebufferFetch()
957   Записывает в GSupportsShaderDepthStencilFetch значение FOpenGL::SupportsShaderDepthStencilFetch()
958   Записывает в GSupportsPixelLocalStorage значение FOpenGL::SupportsPixelLocalStorage()
959   Записывает в GSupportsShaderFramebufferFetchProgrammableBlending значение FOpenGL::SupportsShaderFramebufferFetchProgrammableBlending()
961   Записывает в GMaxShadowDepthBufferSizeX значение FMath::Min<int32>(Value_GL_MAX_RENDERBUFFER_SIZE, 4096)
962   Записывает в GMaxShadowDepthBufferSizeY значение FMath::Min<int32>(Value_GL_MAX_RENDERBUFFER_SIZE, 4096)
963   Записывает в GHardwareHiddenSurfaceRemoval значение FOpenGL::HasHardwareHiddenSurfaceRemoval()
964   Записывает в GSupportsTimestampRenderQueries значение FOpenGL::SupportsTimestampQueries()
966   Записывает в GRHIMaxDispatchThreadGroupsPerDimension.X значение MAX_uint16
967   Записывает в GRHIMaxDispatchThreadGroupsPerDimension.Y значение MAX_uint16
968   Записывает в GRHIMaxDispatchThreadGroupsPerDimension.Z значение MAX_uint16
971   Записывает в GRHISupportsBackBufferWithCustomDepthStencil значение false
973   Записывает в GRHISupportsLazyShaderCodeLoading значение true
975   Записывает в GShaderPlatformForFeatureLevel[ERHIFeatureLevel::ES2_REMOVED] значение SP_NumPlatforms
976   Записывает в GShaderPlatformForFeatureLevel[ERHIFeatureLevel::ES3_1] значение (GMaxRHIFeatureLevel == ERHIFeatureLevel::ES3_1) ? GMaxRHIShaderPlatform : SP_OPENGL_PCES3_1
977   Записывает в GShaderPlatformForFeatureLevel[ERHIFeatureLevel::SM4_REMOVED] значение SP_NumPlatforms
978   Записывает в GShaderPlatformForFeatureLevel[ERHIFeatureLevel::SM5] значение SP_NumPlatforms
981   Записывает в GSupportsDualSrcBlending значение false
983   Записывает в GRHISupportsTextureStreaming значение true
986   Объявляет — static const auto CVarDisableOpenGLTextureStreamingSupport = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.OpenGL.DisableTextureStreamingSupport"));
987   Если (CVarDisableOpenGLTextureStreamingSupport->GetValueOnAnyThread())
989     Записывает в GRHISupportsTextureStreaming значение false
992   Цикл — for (int32 PF = 0; PF < PF_MAX; ++PF)
994     Вызывает SetupTextureFormat(EPixelFormat(PF), FOpenGLTextureFormat())
997   Объявляет — GLenum DepthFormat = FOpenGL::GetDepthFormat();
998   Объявляет — GLenum ShadowDepthFormat = FOpenGL::GetShadowDepthFormat();
1001   Вызывает SetupTextureFormat( PF_Unknown, FOpenGLTextureFormat( ))
1002   Вызывает SetupTextureFormat( PF_A32B32G32R32F, FOpenGLTextureFormat( GL_RGBA32F, GL_RGBA32F, GL_RGBA, GL_FLOAT, false, false))
1003   Вызывает SetupTextureFormat( PF_UYVY, FOpenGLTextureFormat( ))
1004   Если (CVarGLDepth24Bit.GetValueOnAnyThread() != 0)
1006     Вызывает SetupTextureFormat(PF_DepthStencil, FOpenGLTextureFormat(GL_DEPTH24_STENCIL8, GL_NONE, GL_DEPTH_STENCIL, GL_UNSIGNED_INT_24_8, false, false))
1007     Записывает в GPixelFormats[PF_DepthStencil].BlockBytes значение 4
1008     Записывает в GPixelFormats[PF_DepthStencil].bIs24BitUnormDepthStencil значение true
1010   Иначе
1012     Вызывает SetupTextureFormat(PF_DepthStencil, FOpenGLTextureFormat(GL_DEPTH32F_STENCIL8, GL_NONE, GL_DEPTH_STENCIL, GL_FLOAT_32_UNSIGNED_INT_24_8_REV, false, false))
1013     Записывает в GPixelFormats[PF_DepthStencil].BlockBytes значение 8
1014     Записывает в GPixelFormats[PF_DepthStencil].bIs24BitUnormDepthStencil значение false
1016   Записывает в GPixelFormats[PF_X24_G8].Supported значение true
1017   Вызывает SetupTextureFormat( PF_ShadowDepth, FOpenGLTextureFormat( ShadowDepthFormat, ShadowDepthFormat, GL_DEPTH_COMPONENT, GL_UNSIGNED_INT, false, false))
1018   Вызывает SetupTextureFormat( PF_D24, FOpenGLTextureFormat( DepthFormat, DepthFormat, GL_DEPTH_COMPONENT, GL_UNSIGNED_INT, false, false))
1019   Вызывает SetupTextureFormat( PF_A16B16G16R16, FOpenGLTextureFormat( GL_RGBA16F, GL_RGBA16F, GL_RGBA, GL_HALF_FLOAT, false, false))
1020   Вызывает SetupTextureFormat( PF_A1, FOpenGLTextureFormat( ))
1021   Вызывает SetupTextureFormat( PF_R16G16B16A16_UINT, FOpenGLTextureFormat( GL_RGBA16UI, GL_RGBA16UI, GL_RGBA_INTEGER, GL_UNSIGNED_SHORT, false, false))
1022   Вызывает SetupTextureFormat( PF_R16G16B16A16_SINT, FOpenGLTextureFormat( GL_RGBA16I, GL_RGBA16I, GL_RGBA_INTEGER, GL_SHORT, false, false))
1023   Вызывает SetupTextureFormat( PF_R32G32B32A32_UINT, FOpenGLTextureFormat( GL_RGBA32UI, GL_RGBA32UI, GL_RGBA_INTEGER, GL_UNSIGNED_INT, false, false))
1024   Вызывает SetupTextureFormat( PF_R16G16B16A16_UNORM, FOpenGLTextureFormat( GL_RGBA16, GL_RGBA16, GL_RGBA, GL_UNSIGNED_SHORT, false, false))
1025   Вызывает SetupTextureFormat( PF_R16G16B16A16_SNORM, FOpenGLTextureFormat( GL_RGBA16, GL_RGBA16, GL_RGBA, GL_SHORT, false, false))
1027   Вызывает SetupTextureFormat( PF_R16G16_UINT, FOpenGLTextureFormat( GL_RG16UI, GL_RG16UI, GL_RG_INTEGER, GL_UNSIGNED_SHORT, false, false))
1028   Вызывает SetupTextureFormat( PF_R16G16_SINT, FOpenGLTextureFormat( GL_RG16I, GL_RG16I, GL_RG_INTEGER, GL_SHORT, false, false))
1029   Вызывает SetupTextureFormat( PF_R8, FOpenGLTextureFormat( GL_R8, GL_R8, GL_RED, GL_UNSIGNED_BYTE, false, false))
1031   Вызывает SetupTextureFormat( PF_R5G6B5_UNORM, FOpenGLTextureFormat( GL_RGB565, GL_RGB565, GL_RGB, GL_UNSIGNED_SHORT_5_6_5, false, false))
1034   Объявляет — GLenum GL5551Format = FOpenGL::GetPlatfrom5551Format();
1036   Объявляет — bool bNeedsToSwizzleRedBlue = GL5551Format != GL_UNSIGNED_SHORT_5_5_5_1;
1037   Вызывает SetupTextureFormat( PF_B5G5R5A1_UNORM, FOpenGLTextureFormat( GL_RGB5_A1, GL_RGB5_A1, GL_RGBA, GL5551Format, false, bNeedsToSwizzleRedBlue))
1039   Ветка препроцессора — #if PLATFORM_ANDROID
1041     Вызывает SetupTextureFormat( PF_G16, FOpenGLTextureFormat( GL_R16F, GL_R16F, GL_RED, GL_HALF_FLOAT, false, false))
1042     Ветка препроцессора — #else
1043       Вызывает SetupTextureFormat( PF_G16, FOpenGLTextureFormat( GL_R16, GL_R16, GL_RED, GL_UNSIGNED_SHORT, false, false))
1045   Вызывает SetupTextureFormat( PF_R32_FLOAT, FOpenGLTextureFormat( GL_R32F, GL_R32F, GL_RED, GL_FLOAT, false, false))
1046   Вызывает SetupTextureFormat( PF_G16R16F, FOpenGLTextureFormat( GL_RG16F, GL_RG16F, GL_RG, GL_HALF_FLOAT, false, false))
1047   Вызывает SetupTextureFormat( PF_G16R16F_FILTER, FOpenGLTextureFormat( GL_RG16F, GL_RG16F, GL_RG, GL_HALF_FLOAT, false, false))
1048   Вызывает SetupTextureFormat( PF_G32R32F, FOpenGLTextureFormat( GL_RG32F, GL_RG32F, GL_RG, GL_FLOAT, false, false))
1049   Вызывает SetupTextureFormat( PF_A2B10G10R10, FOpenGLTextureFormat( GL_RGB10_A2, GL_RGB10_A2, GL_RGBA, GL_UNSIGNED_INT_2_10_10_10_REV, false, false))
1050   Вызывает SetupTextureFormat( PF_R16F, FOpenGLTextureFormat( GL_R16F, GL_R16F, GL_RED, GL_HALF_FLOAT, false, false))
1051   Вызывает SetupTextureFormat( PF_R16F_FILTER, FOpenGLTextureFormat( GL_R16F, GL_R16F, GL_RED, GL_HALF_FLOAT, false, false))
1052   Вызывает SetupTextureFormat( PF_A8, FOpenGLTextureFormat( GL_R8, GL_R8, GL_RED, GL_UNSIGNED_BYTE, false, false))
1053   Вызывает SetupTextureFormat( PF_R32_UINT, FOpenGLTextureFormat( GL_R32UI, GL_R32UI, GL_RED_INTEGER, GL_UNSIGNED_INT, false, false))
1054   Вызывает SetupTextureFormat( PF_R32_SINT, FOpenGLTextureFormat( GL_R32I, GL_R32I, GL_RED_INTEGER, GL_INT, false, false))
1055   Вызывает SetupTextureFormat( PF_R16_UINT, FOpenGLTextureFormat( GL_R16UI, GL_R16UI, GL_RED_INTEGER, GL_UNSIGNED_SHORT, false, false))
1056   Вызывает SetupTextureFormat( PF_R16_SINT, FOpenGLTextureFormat( GL_R16I, GL_R16I, GL_RED_INTEGER, GL_SHORT, false, false))
1057   Вызывает SetupTextureFormat( PF_R8_UINT, FOpenGLTextureFormat( GL_R8UI, GL_R8UI, GL_RED_INTEGER, GL_UNSIGNED_BYTE, false, false))
1058   Вызывает SetupTextureFormat( PF_R8G8, FOpenGLTextureFormat( GL_RG8, GL_RG8, GL_RG, GL_UNSIGNED_BYTE, false, false))
1059   Вызывает SetupTextureFormat( PF_R32G32_UINT, FOpenGLTextureFormat( GL_RG32UI, GL_RG32UI, GL_RG_INTEGER, GL_UNSIGNED_INT, false, false))
1061   Вызывает SetupTextureFormat( PF_R8G8B8A8_SNORM, FOpenGLTextureFormat( GL_RGBA8, GL_RGBA8, GL_RGBA, GL_UNSIGNED_BYTE, false, false))
1063   Вызывает SetupTextureFormat( PF_FloatRGB, FOpenGLTextureFormat( GL_R11F_G11F_B10F, GL_R11F_G11F_B10F, GL_RGB, GL_UNSIGNED_INT_10F_11F_11F_REV, false, false))
1064   Вызывает SetupTextureFormat( PF_FloatR11G11B10, FOpenGLTextureFormat( GL_R11F_G11F_B10F, GL_R11F_G11F_B10F, GL_RGB, GL_UNSIGNED_INT_10F_11F_11F_REV, false, false))
1065   Вызывает SetupTextureFormat( PF_FloatRGBA, FOpenGLTextureFormat( GL_RGBA16F, GL_RGBA16F, GL_RGBA, GL_HALF_FLOAT, false, false))
1067   Вызывает SetupTextureFormat( PF_R8G8_UINT, FOpenGLTextureFormat( GL_RG8UI, GL_RG8UI, GL_RG_INTEGER, GL_UNSIGNED_BYTE, false, false))
1068   Вызывает SetupTextureFormat( PF_R32G32B32_UINT, FOpenGLTextureFormat( GL_RGB32UI, GL_RGB32UI, GL_RGB_INTEGER, GL_UNSIGNED_INT, false, false))
1069   Вызывает SetupTextureFormat( PF_R32G32B32_SINT, FOpenGLTextureFormat( GL_RGB32I, GL_RGB32I, GL_RGB_INTEGER, GL_INT, false, false))
1070   Вызывает SetupTextureFormat( PF_R32G32B32F, FOpenGLTextureFormat( GL_RGB32F, GL_RGB32F, GL_RGB, GL_FLOAT, false, false))
1071   Вызывает SetupTextureFormat( PF_R8_SINT, FOpenGLTextureFormat( GL_R8I, GL_R8I, GL_RED_INTEGER, GL_BYTE, false, false))
1073   Вызывает SetupTextureFormat( PF_B8G8R8A8, FOpenGLTextureFormat( GL_RGBA8, GL_SRGB8_ALPHA8, GL_RGBA, GL_UNSIGNED_BYTE, false, true))
1074   Вызывает SetupTextureFormat( PF_R8G8B8A8, FOpenGLTextureFormat( GL_RGBA8, GL_SRGB8_ALPHA8, GL_RGBA, GL_UNSIGNED_BYTE, false, false))
1075   Вызывает SetupTextureFormat( PF_R8G8B8A8_UINT, FOpenGLTextureFormat( GL_RGBA8UI, GL_RGBA8UI, GL_RGBA_INTEGER, GL_UNSIGNED_BYTE, false, false))
1076   Вызывает SetupTextureFormat( PF_G8, FOpenGLTextureFormat( GL_R8, GL_R8, GL_RED, GL_UNSIGNED_BYTE, false, false))
1077   Вызывает SetupTextureFormat( PF_R8G8B8, FOpenGLTextureFormat( GL_RGB8, GL_SRGB8, GL_RGB, GL_UNSIGNED_BYTE, false, false))
1078   Ветка препроцессора — #if PLATFORM_DESKTOP
1079     Вызывает CA_SUPPRESS(6286)
1080     Если (PLATFORM_DESKTOP)
1082       Вызывает SetupTextureFormat( PF_V8U8, FOpenGLTextureFormat( GL_RG8_SNORM, GL_NONE, GL_RG, GL_BYTE, false, false))
1083       Вызывает SetupTextureFormat( PF_BC5, FOpenGLTextureFormat( GL_COMPRESSED_RG_RGTC2, GL_COMPRESSED_RG_RGTC2, GL_RG, GL_UNSIGNED_BYTE, true, false))
1084       Вызывает SetupTextureFormat( PF_BC4, FOpenGLTextureFormat( GL_COMPRESSED_RED_RGTC1, GL_COMPRESSED_RED_RGTC1,GL_RED, GL_UNSIGNED_BYTE, true, false))
1086       Вызывает SetupTextureFormat( PF_BC7, FOpenGLTextureFormat( GL_COMPRESSED_RGBA_BPTC_UNORM, GL_COMPRESSED_SRGB_ALPHA_BPTC_UNORM, GL_RGBA, GL_UNSIGNED_BYTE, true, false))
1087       Вызывает SetupTextureFormat( PF_BC6H, FOpenGLTextureFormat( GL_COMPRESSED_RGB_BPTC_UNSIGNED_FLOAT, GL_COMPRESSED_RGB_BPTC_UNSIGNED_FLOAT, GL_RGB, GL_HALF_FLOAT, true, false))
1089       Вызывает SetupTextureFormat( PF_G16R16, FOpenGLTextureFormat(GL_RG16, GL_RG16, GL_RG, GL_UNSIGNED_SHORT, false, false))
1090       Вызывает SetupTextureFormat( PF_G16R16_SNORM, FOpenGLTextureFormat(GL_RG16_SNORM, GL_RG16_SNORM, GL_RG, GL_SHORT, false, false))
1092     Фрагмент с неоднозначным синтаксисом — else
1095   Ветка препроцессора — #if !PLATFORM_DESKTOP
1096     Вызывает FOpenGL::PE_SetupTextureFormat(&SetupTextureFormat)
1100   Если (FOpenGL::SupportsDXT())
1102     Вызывает SetupTextureFormat( PF_DXT1, FOpenGLTextureFormat(GL_COMPRESSED_RGBA_S3TC_DXT1_EXT, GL_COMPRESSED_SRGB_ALPHA_S3TC_DXT1_EXT, GL_RGBA, GL_UNSIGNED_BYTE, true, false))
1103     Вызывает SetupTextureFormat( PF_DXT3, FOpenGLTextureFormat(GL_COMPRESSED_RGBA_S3TC_DXT3_EXT, GL_COMPRESSED_SRGB_ALPHA_S3TC_DXT3_EXT, GL_RGBA, GL_UNSIGNED_BYTE, true, false))
1104     Вызывает SetupTextureFormat( PF_DXT5, FOpenGLTextureFormat(GL_COMPRESSED_RGBA_S3TC_DXT5_EXT, GL_COMPRESSED_SRGB_ALPHA_S3TC_DXT5_EXT, GL_RGBA, GL_UNSIGNED_BYTE, true, false))
1106   Ветка препроцессора — #if PLATFORM_ANDROID
1107     Если ( FOpenGL::SupportsETC2() )
1109       Вызывает SetupTextureFormat( PF_ETC2_RGB, FOpenGLTextureFormat(GL_COMPRESSED_RGB8_ETC2, GL_COMPRESSED_SRGB8_ETC2, GL_RGBA, GL_UNSIGNED_BYTE, true, false))
1110       Вызывает SetupTextureFormat( PF_ETC2_RGBA, FOpenGLTextureFormat(GL_COMPRESSED_RGBA8_ETC2_EAC, GL_COMPRESSED_SRGB8_ALPHA8_ETC2_EAC, GL_RGBA, GL_UNSIGNED_BYTE, true, false))
1111       Вызывает SetupTextureFormat( PF_ETC2_R11_EAC, FOpenGLTextureFormat(GL_COMPRESSED_R11_EAC, GL_COMPRESSED_R11_EAC, GL_RED, GL_UNSIGNED_BYTE, true, false))
1112       Вызывает SetupTextureFormat( PF_ETC2_RG11_EAC, FOpenGLTextureFormat(GL_COMPRESSED_RG11_EAC, GL_COMPRESSED_RG11_EAC, GL_RG, GL_UNSIGNED_BYTE, true, false))
1115   Если (FOpenGL::SupportsASTC())
1117     Вызывает SetupTextureFormat( PF_ASTC_4x4, FOpenGLTextureFormat(GL_COMPRESSED_RGBA_ASTC_4x4_KHR, GL_COMPRESSED_SRGB8_ALPHA8_ASTC_4x4_KHR, GL_RGBA, GL_UNSIGNED_BYTE, true, false) )
1118     Вызывает SetupTextureFormat( PF_ASTC_6x6, FOpenGLTextureFormat(GL_COMPRESSED_RGBA_ASTC_6x6_KHR, GL_COMPRESSED_SRGB8_ALPHA8_ASTC_6x6_KHR, GL_RGBA, GL_UNSIGNED_BYTE, true, false) )
1119     Вызывает SetupTextureFormat( PF_ASTC_8x8, FOpenGLTextureFormat(GL_COMPRESSED_RGBA_ASTC_8x8_KHR, GL_COMPRESSED_SRGB8_ALPHA8_ASTC_8x8_KHR, GL_RGBA, GL_UNSIGNED_BYTE, true, false) )
1120     Вызывает SetupTextureFormat( PF_ASTC_10x10, FOpenGLTextureFormat(GL_COMPRESSED_RGBA_ASTC_10x10_KHR, GL_COMPRESSED_SRGB8_ALPHA8_ASTC_10x10_KHR, GL_RGBA, GL_UNSIGNED_BYTE, true, false) )
1121     Вызывает SetupTextureFormat( PF_ASTC_12x12, FOpenGLTextureFormat(GL_COMPRESSED_RGBA_ASTC_12x12_KHR, GL_COMPRESSED_SRGB8_ALPHA8_ASTC_12x12_KHR, GL_RGBA, GL_UNSIGNED_BYTE, true, false) )
1123   Если (FOpenGL::SupportsASTCHDR())
1125     Вызывает SetupTextureFormat(PF_ASTC_4x4_HDR, FOpenGLTextureFormat(GL_COMPRESSED_RGBA_ASTC_4x4_KHR, GL_COMPRESSED_SRGB8_ALPHA8_ASTC_4x4_KHR, GL_RGBA, GL_HALF_FLOAT, true, false))
1126     Вызывает SetupTextureFormat(PF_ASTC_6x6_HDR, FOpenGLTextureFormat(GL_COMPRESSED_RGBA_ASTC_6x6_KHR, GL_COMPRESSED_SRGB8_ALPHA8_ASTC_6x6_KHR, GL_RGBA, GL_HALF_FLOAT, true, false))
1127     Вызывает SetupTextureFormat(PF_ASTC_8x8_HDR, FOpenGLTextureFormat(GL_COMPRESSED_RGBA_ASTC_8x8_KHR, GL_COMPRESSED_SRGB8_ALPHA8_ASTC_8x8_KHR, GL_RGBA, GL_HALF_FLOAT, true, false))
1128     Вызывает SetupTextureFormat(PF_ASTC_10x10_HDR, FOpenGLTextureFormat(GL_COMPRESSED_RGBA_ASTC_10x10_KHR, GL_COMPRESSED_SRGB8_ALPHA8_ASTC_10x10_KHR, GL_RGBA, GL_HALF_FLOAT, true, false))
1129     Вызывает SetupTextureFormat(PF_ASTC_12x12_HDR, FOpenGLTextureFormat(GL_COMPRESSED_RGBA_ASTC_12x12_KHR, GL_COMPRESSED_SRGB8_ALPHA8_ASTC_12x12_KHR, GL_RGBA, GL_HALF_FLOAT, true, false))
1132   Записывает в GPixelFormats[ PF_FloatRGB ].BlockBytes значение 4
1133   Записывает в GPixelFormats[ PF_FloatRGBA ].BlockBytes значение 8
1137   Записывает в GRHINeedsUnatlasedCSMDepthsWorkaround значение true
1139   Записывает в GRHISupportsPSOPrecaching значение CVarAllowPSOPrecaching.GetValueOnAnyThread()
1140   Записывает в GRHISupportsPipelineFileCache значение !GRHISupportsPSOPrecaching || CVarEnablePSOFileCacheWhenPrecachingActive.GetValueOnAnyThread()
1142   Записывает в GRHIGlobals.NeedsShaderUnbinds значение true
1145   Записывает в GRHIGlobals.PreferredPreviewShaderCodeFormat значение TEXT("GLSL")
```

<a id="sym-1507590"></a>

## FOpenGLDynamicRHIModule::CreateRHI

Source/Runtime/OpenGLDrv/Private/OpenGLDevice.cpp, строка 1148 · function

```
FDynamicRHI * FOpenGLDynamicRHIModule::CreateRHI(ERHIFeatureLevel::Type InRequestedFeatureLevel)
```

AST · строки 1148–1152

```
1150 Записывает в GRequestedFeatureLevel значение InRequestedFeatureLevel
1151 Возвращает new FOpenGLDynamicRHI()
```

<a id="sym-1507591"></a>

## FOpenGLDynamicRHI::FOpenGLDynamicRHI

Source/Runtime/OpenGLDrv/Private/OpenGLDevice.cpp, строка 1155 · function

```
FOpenGLDynamicRHI::FOpenGLDynamicRHI()
```

AST с фрагментами · строки 1155–1249

```
1157 Вызывает check(Singleton == nullptr)
1158 Записывает в Singleton значение this
1161 Вызывает check( IsInGameThread() )
1162 Вызывает check( !GIsThreadedRendering )
1164 Ветка препроцессора — #if PLATFORM_ANDROID
1165   Записывает в GRHINeedsExtraDeletionLatency значение CVarGLExtraDeletionLatency.GetValueOnAnyThread() == 1
1171 Записывает в GRHISupportsAsyncPipelinePrecompile значение false
1173 Вызывает PlatformInitOpenGL()
1174 Записывает в PlatformDevice значение PlatformCreateOpenGLDevice()
1175 Вызывает VERIFY_GL_SCOPE()
1176 Вызывает InitRHICapabilitiesForGL()
1178 Если (PlatformCanEnableGPUCapture())
1180   Вызывает EnableIdealGPUCaptureOptions(true)
1184   Объявляет — auto* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("OpenGL.UBODirectWrite"));
1185   Если (CVar)
1187     Вызывает CVar->Set(false)
1191   Объявляет — auto* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("OpenGL.UseStagingBuffer"));
1192   Если (CVar)
1194     Вызывает CVar->Set(false)
1201 Объявляет — auto* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("FX.AllowGPUSorting"));
1202 Если (CVar)
1204   Ветка препроцессора — #if PLATFORM_ANDROID
1205     Если (!AndroidThunkCpp_IsXRImmersiveHMDApplication())
1205       Операция — 
1208   Вызывает CVar->Set(false)
1213 Ветка препроцессора — #if PLATFORM_ANDROID
1215   Если (GRHIVendorId == 0x5143)
1217     Объявляет — auto* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("fx.NiagaraAllowGPUParticles"));
1218     Если (CVar)
1220       Объявляет — int32 DriverVersion = INT32_MAX;
1221       Объявляет — FString SubVersionString, DriverVersionString;
1222       Объявляет — FString VersionString = FString(ANSI_TO_TCHAR((const ANSICHAR*)glGetString(GL_VERSION)));
1224       Если (VersionString.Split(TEXT("V@"), nullptr, &SubVersionString) && SubVersionString.Split(TEXT(" "), &DriverVersionString, nullptr))
1226         Записывает в DriverVersion значение FCString::Atoi(*DriverVersionString)
1229       Если (DriverVersion < 415)
1231         Вызывает CVar->Set(false)
1232         Вызывает UE_LOGF(LogRHI, Log, "GPU particles are disabled on this device because the driver version %d is less than 415", DriverVersion)
1240 Объявляет — auto* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.Occlusion.SingleRHIThreadStall"));
1241 Если (CVar)
1243   Вызывает CVar->Set(0)
1247 Записывает в PrivateOpenGLDevicePtr значение this
1248 Вызывает GlobalUniformBuffers.AddZeroed(FUniformBufferStaticSlotRegistry::Get().GetSlotCount())
```

<a id="sym-1507592"></a>

## DestroyShadersAndPrograms

Source/Runtime/OpenGLDrv/Private/OpenGLDevice.cpp, строка 1251 · prototype

```
void DestroyShadersAndPrograms()
```

Реализация для этой записи пока не установлена.

<a id="sym-1507593"></a>

## VerifyCompiledShader

Source/Runtime/OpenGLDrv/Private/OpenGLDevice.cpp, строка 1257 · function

```
bool VerifyCompiledShader(GLuint Shader,const ANSICHAR * GlslCode,bool IsFatal)
```

AST · строки 1257–1286

```
1259 Вызывает SCOPE_CYCLE_COUNTER(STAT_OpenGLShaderCompileVerifyTime)
1261 Если (!GOpenGLShaderHackLastCompileSuccess)
1263   Ветка препроцессора — #if DEBUG_GL_SHADERS
1264     Если (GlslCode)
1266       Вызывает UE_LOGF(LogRHI, Warning, "Shader:\n%ls", ANSI_TO_TCHAR(GlslCode))
1268       Объявляет — const ANSICHAR *Temp = GlslCode;
1270       Цикл — for (int i = 0; i < 30 && (*Temp != '\0'); ++i)
1272         Объявляет — FString Converted = ANSI_TO_TCHAR(Temp);
1273         Записывает в Converted значение Converted.LeftChop(256)
1275         Вызывает UE_LOGF(LogRHI, Display, "%ls", *Converted)
1276         Обновляет Temp операцией += с Converted.Len()
1280   Вызывает UE_LOGF(LogRHI, Warning, "Failed to compile shader.")
1282   Возвращает false
1284 Возвращает true
```

<a id="sym-1507594"></a>

## FOpenGLDynamicRHI::Init

Source/Runtime/OpenGLDrv/Private/OpenGLDevice.cpp, строка 1289 · function

```
void FOpenGLDynamicRHI::Init()
```

AST · строки 1289–1347

```
1291 Вызывает check(!GIsRHIInitialized)
1292 Вызывает VERIFY_GL_SCOPE()
1294 Вызывает FOpenGLProgramBinaryCache::Initialize()
1296 Вызывает InitializeStateResources()
1299 Объявляет — FSamplerStateInitializerRHI PointSamplerStateParams(SF_Point,AM_Clamp,AM_Clamp,AM_Clamp);
1300 Записывает в PointSamplerState значение this->RHICreateSamplerState(PointSamplerStateParams)
1302 Ветка препроцессора — #if PLATFORM_WINDOWS || PLATFORM_LINUX
1304   Объявляет — extern int64 GOpenGLDedicatedVideoMemory;
1305   Объявляет — extern int64 GOpenGLTotalGraphicsMemory;
1307   Записывает в GOpenGLDedicatedVideoMemory значение FOpenGL::GetVideoMemorySize()
1309   Если ( GOpenGLDedicatedVideoMemory != 0)
1311     Записывает в GOpenGLTotalGraphicsMemory значение GOpenGLDedicatedVideoMemory
1313     Если ( GPoolSizeVRAMPercentage > 0 )
1315       Объявляет — float PoolSize = float(GPoolSizeVRAMPercentage) * 0.01f * float(GOpenGLTotalGraphicsMemory);
1318       Записывает в GTexturePoolSize значение int64(FGenericPlatformMath::TruncToInt(PoolSize / 1024.0f / 1024.0f)) * 1024 * 1024
1320       Вызывает UE_LOGF(LogRHI, Log, "Texture pool is %llu MB (%d%% of %llu MB)", GTexturePoolSize / 1024 / 1024, GPoolSizeVRAMPercentage, GOpenGLTotalGraphicsMemory / 1024 / 1024)
1327   Ветка препроцессора — #else
1329     Объявляет — static const auto CVarStreamingTexturePoolSize = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.Streaming.PoolSize"));
1330     Записывает в GTexturePoolSize значение (int64)CVarStreamingTexturePoolSize->GetValueOnAnyThread() * 1024 * 1024
1332     Вызывает UE_LOGF(LogRHI,Log,"Texture pool is %llu MB (of %llu MB total graphics mem)", GTexturePoolSize / 1024 / 1024, FOpenGL::GetVideoMemorySize())
1339 Вызывает FOpenGL::Flush()
1341 Вызывает Profiler.Setup()
1343 Вызывает FHardwareInfo::RegisterHardwareInfo( NAME_RHI, TEXT( "OpenGL" ) )
1345 Вызывает FRenderResource::InitPreRHIResources()
1346 Записывает в GIsRHIInitialized значение true
```

<a id="sym-1507595"></a>

## FOpenGLDynamicRHI::Shutdown

Source/Runtime/OpenGLDrv/Private/OpenGLDevice.cpp, строка 1349 · function

```
void FOpenGLDynamicRHI::Shutdown()
```

AST · строки 1349–1362

```
1351 Вызывает check(IsInGameThread() && IsInRenderingThread())
1353 Вызывает Profiler.Shutdown()
1354 Вызывает Cleanup()
1356 Вызывает FOpenGLRenderQuery::Cleanup()
1358 Вызывает DestroyShadersAndPrograms()
1359 Вызывает PlatformDestroyOpenGLDevice(PlatformDevice)
1361 Записывает в PrivateOpenGLDevicePtr значение NULL
```

<a id="sym-1507596"></a>

## FOpenGLDynamicRHI::Cleanup

Source/Runtime/OpenGLDrv/Private/OpenGLDevice.cpp, строка 1364 · function

```
void FOpenGLDynamicRHI::Cleanup()
```

AST · строки 1364–1398

```
1366 Если (GIsRHIInitialized)
1368   Вызывает FOpenGLProgramBinaryCache::Shutdown()
1371   Записывает в GIsRHIInitialized значение false
1374   Вызывает FRenderResource::ReleaseRHIForAllResources()
1378 Вызывает PointSamplerState.SafeRelease()
1380 Объявляет — extern void EmptyGLSamplerStateCache();
1381 Вызывает EmptyGLSamplerStateCache()
1384 Если (PendingState.ZeroFilledDummyUniformBuffer)
1386   Вызывает FOpenGL::DeleteBuffers(1, &PendingState.ZeroFilledDummyUniformBuffer)
1387   Записывает в PendingState.ZeroFilledDummyUniformBuffer значение 0
1388   Вызывает OpenGLBufferStats::UpdateUniformBufferStats(ZERO_FILLED_DUMMY_UNIFORM_BUFFER_SIZE, false)
1392 Вызывает PendingState.BoundShaderState.SafeRelease()
1393 Вызывает check(!IsValidRef(PendingState.BoundShaderState))
1395 Вызывает VERIFY_GL_SCOPE()
1396 Вызывает PendingState.CleanupResources()
1397 Вызывает ContextState.CleanupResources()
```

<a id="sym-1507597"></a>

## FOpenGLDynamicRHI::RHIAcquireThreadOwnership

Source/Runtime/OpenGLDrv/Private/OpenGLDevice.cpp, строка 1400 · function

```
void FOpenGLDynamicRHI::RHIAcquireThreadOwnership()
```

AST · строки 1400–1404

```
1402 Вызывает PlatformRenderingContextSetup(PlatformDevice)
1403 Вызывает VERIFY_GL(RHIAcquireThreadOwnership)
```

<a id="sym-1507598"></a>

## FOpenGLDynamicRHI::RHIReleaseThreadOwnership

Source/Runtime/OpenGLDrv/Private/OpenGLDevice.cpp, строка 1406 · function

```
void FOpenGLDynamicRHI::RHIReleaseThreadOwnership()
```

AST · строки 1406–1410

```
1408 Вызывает VERIFY_GL(RHIReleaseThreadOwnership)
1409 Вызывает PlatformNULLContextSetup()
```

<a id="sym-1507599"></a>

## FOpenGLDynamicRHI::RHIGetNativeDevice

Source/Runtime/OpenGLDrv/Private/OpenGLDevice.cpp, строка 1412 · function

```
void * FOpenGLDynamicRHI::RHIGetNativeDevice()
```

AST · строки 1412–1415

```
1414 Возвращает PlatformDevice
```

<a id="sym-1507600"></a>

## FOpenGLDynamicRHI::SetCustomPresent

Source/Runtime/OpenGLDrv/Private/OpenGLDevice.cpp, строка 1417 · function

```
void FOpenGLDynamicRHI::SetCustomPresent(FRHICustomPresent * InCustomPresent)
```

AST · строки 1417–1421

```
1419 Объявляет — FScopeLock lock(&CustomPresentSection);
1420 Записывает в CustomPresent значение InCustomPresent
```

<a id="sym-1507601"></a>

## FOpenGLDynamicRHI::RHIGetMinimumAlignmentForBufferBackedSRV

Source/Runtime/OpenGLDrv/Private/OpenGLDevice.cpp, строка 1423 · function

```
uint64 FOpenGLDynamicRHI::RHIGetMinimumAlignmentForBufferBackedSRV(EPixelFormat Format)
```

AST · строки 1423–1427

```
1425 Вызывает check(FOpenGL::GetTextureBufferAlignment()>=0)
1426 Возвращает FOpenGL::GetTextureBufferAlignment()
```

<a id="sym-1507602"></a>

## FOpenGLDynamicRHIModule::IsSupported

Source/Runtime/OpenGLDrv/Private/OpenGLDevice.cpp, строка 1429 · function

```
bool FOpenGLDynamicRHIModule::IsSupported()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1429–1432

```
1431 Возвращает true
```

<a id="sym-1507603"></a>

## FOpenGLProfiler::GetQuery

Source/Runtime/OpenGLDrv/Private/OpenGLDevice.cpp, строка 1434 · function

```
FOpenGLRenderQuery * FOpenGLProfiler::GetQuery()
```

AST · строки 1434–1444

```
1436 Если (QueryPool.IsEmpty())
1438   Возвращает new FOpenGLRenderQuery(FOpenGLRenderQuery::EType::Profiler)
1440 Иначе
1442   Возвращает QueryPool.Pop()
```

<a id="sym-1507604"></a>

## FOpenGLProfiler::InsertQuery

Source/Runtime/OpenGLDrv/Private/OpenGLDevice.cpp, строка 1446 · function

```
FOpenGLRenderQuery * FOpenGLProfiler::InsertQuery(uint64 * Target)
```

AST · строки 1446–1457

```
1448 Вызывает check(bEnabled)
1452 Записывает в *Target значение reinterpret_cast<uint64>(Current.Get())
1454 Объявляет — FOpenGLRenderQuery* Query = GetQuery();
1455 Вызывает Query->End(Target)
1456 Возвращает Query
```

<a id="sym-1507605"></a>

## FOpenGLProfiler::FFrame::FFrame

Source/Runtime/OpenGLDrv/Private/OpenGLDevice.cpp, строка 1459 · function

```
FOpenGLProfiler::FFrame::FFrame(FOpenGLProfiler & Profiler)
```

Границы Ctags · строки 1459–1468

```
1462 Если (Profiler.bEnabled)
1464   Вызывает glGetInteger64v(GL_TIMESTAMP_EXT, (GLint64*)&Calibration.GLTimestamp)
1465   Записывает в Calibration.CPUTimestamp значение FPlatformTime::Cycles64()
1466   Записывает в Calibration.CPUFrequency значение uint64(1.0 / FPlatformTime::GetSecondsPerCycle64())
```

<a id="sym-1507606"></a>

## FOpenGLProfiler::Setup

Source/Runtime/OpenGLDrv/Private/OpenGLDevice.cpp, строка 1470 · function

```
void FOpenGLProfiler::Setup()
```

AST · строки 1470–1539

```
1472 Записывает в bEnabled значение false
1474 Если (!FOpenGL::SupportsDisjointTimeQueries())
1476   Вызывает UE_LOGF(LogOpenGL, Warning, "OpenGL RHI profiler not supported.")
1478 Иначе
1483   Объявляет — GLuint Query;
1484   Вызывает FOpenGL::GenQueries(1, &Query)
1486   Объявляет — GLuint64 GPU = 0;
1487   Объявляет — GLint64 CPU = 0;
1489   Цикл — for (int32 Attempts = 0; Attempts < 10; ++Attempts)
1491     Записывает в GPU значение 0
1492     Записывает в CPU значение 0
1495     Вызывает FOpenGL::QueryTimestampCounter(Query)
1496     Вызывает FOpenGL::GetQueryObject(Query, FOpenGL::QM_Result, &GPU)
1497     Вызывает glGetInteger64v(GL_TIMESTAMP_EXT, &CPU)
1499     Объявляет — GLint64 Delta = FMath::Abs(GLint64(GPU) - CPU);
1503     Объявляет — const GLint64 Threshold = 100 * 1000 * 1000;
1504     Если (!FOpenGL::TimerQueryDisjoint() && GPU != 0 && CPU != 0 && Delta < Threshold)
1506       Записывает в bEnabled значение true
1507       Выходит из ближайшего цикла или switch — break;
1511   Вызывает FOpenGL::DeleteQueries(1, &Query)
1513   Если (bEnabled)
1515     Вызывает UE_LOGF(LogOpenGL, Display, "OpenGL RHI profiler detected reliable timestamps. GPU profiler is enabled. GPU clock: 0x%llx, CPU Clock: 0x%llx", GPU, CPU)
1517   Иначе
1519     Вызывает UE_LOGF(LogOpenGL, Warning, "OpenGL RHI profiler detected unreliable timestamps. GPU profiler is disabled. GPU clock: 0x%llx, CPU Clock: 0x%llx", GPU, CPU)
1524 Объявляет — UE::RHI::GPUProfiler::FQueue Queue(UE::RHI::GPUProfiler::FQueue::EType::Graphics, 0, 0);
1525 Вызывает UE::RHI::GPUProfiler::InitializeQueues(MakeConstArrayView(&Queue, 1))
1527 Записывает в Current значение MakeUnique<FFrame>(*this)
1529 Если (bEnabled)
1536   Объявляет — auto& Event = EmplaceEvent<UE::RHI::GPUProfiler::FEvent::FBeginWork>(Current->Calibration.CPUTimestamp);
1537   Вызывает InsertQuery(&Event.GPUTimestampTOP)
```

<a id="sym-1507607"></a>

## FOpenGLProfiler::Shutdown

Source/Runtime/OpenGLDrv/Private/OpenGLDevice.cpp, строка 1541 · function

```
void FOpenGLProfiler::Shutdown()
```

Передаёт управление FOpenGLRenderQuery::PollQueryResults без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1541–1545

```
1544 Вызывает FOpenGLRenderQuery::PollQueryResults()
```

<a id="sym-1507608"></a>

## FOpenGLProfiler::EndFrame

Source/Runtime/OpenGLDrv/Private/OpenGLDevice.cpp, строка 1547 · function

```
void FOpenGLProfiler::EndFrame(FRHIEndFrameArgs const & Args)
```

AST · строки 1547–1613

```
1549 Если (bEnabled)
1551   Объявляет — auto& EventWork = EmplaceEvent<UE::RHI::GPUProfiler::FEvent::FEndWork>();
1552   Записывает в Current->EndWorkQuery значение InsertQuery(&EventWork.GPUTimestampBOP)
1555 Если (ExternalGPUTime)
1557   Вызывает EmplaceEvent<UE::RHI::GPUProfiler::FEvent::FFrameTime>(*ExternalGPUTime)
1561 Вызывает FOpenGL::Flush()
1564 Объявляет — TUniquePtr<FFrame> NewFrame = MakeUnique<FFrame>(*this);
1567 Записывает в Current->FrameBoundaryEvent значение &EmplaceEvent<UE::RHI::GPUProfiler::FEvent::FFrameBoundary>( ERHIPipeline::Graphics, Args, NewFrame->Calibration.CPUTimestamp )
1573 Вызывает Pending.Enqueue(MoveTemp(Current))
1574 Записывает в Current значение MoveTemp(NewFrame)
1577 Цикл с условием — while (TUniquePtr<FFrame>* PreviousFramePtr = Pending.Peek())
1579   Объявляет — TUniquePtr<FFrame>& PreviousFrame = *PreviousFramePtr;
1582   Если (PreviousFrame->EndWorkQuery && !FOpenGLRenderQuery::PollQueryResults(PreviousFrame->EndWorkQuery))
1585     Выходит из ближайшего цикла или switch — break;
1590   Если (PreviousFrame->bDisjoint)
1593     Объявляет — UE::RHI::GPUProfiler::FEventStream Stream(PreviousFrame->EventStream.Queue);
1594     Вызывает Stream.Emplace<UE::RHI::GPUProfiler::FEvent::FFrameBoundary>(*PreviousFrame->FrameBoundaryEvent)
1596     Вызывает UE::RHI::GPUProfiler::ProcessEvents(MakeArrayView(&Stream, 1))
1598   Иначе
1601     Вызывает UE::RHI::GPUProfiler::ProcessEvents(MakeArrayView(&PreviousFrame->EventStream, 1))
1604   Вызывает Pending.Pop()
1607 Если (bEnabled)
1610   Объявляет — auto& BeginWork = EmplaceEvent<UE::RHI::GPUProfiler::FEvent::FBeginWork>(Current->Calibration.CPUTimestamp);
1611   Вызывает InsertQuery(&BeginWork.GPUTimestampTOP)
```

<a id="sym-1507609"></a>

## FOpenGLProfiler::ResolveQuery

Source/Runtime/OpenGLDrv/Private/OpenGLDevice.cpp, строка 1615 · function

```
uint64 FOpenGLProfiler::ResolveQuery(uint64 Value,uint64 * Target,bool bDisjoint)
```

AST · строки 1615–1635

```
1617 Вызывает check(bEnabled)
1620 Объявляет — FFrame* Frame = reinterpret_cast<FFrame*>(*Target);
1622 Обновляет Frame->bDisjoint операцией |= с bDisjoint
1623 Если (Frame->bDisjoint)
1625   Возвращает 0
1627 Иначе
1630   Объявляет — int64 GLDelta = Value - Frame->Calibration.GLTimestamp;
1631   Объявляет — int64 CPUDelta = (GLDelta * Frame->Calibration.CPUFrequency) / Frame->Calibration.GLFrequency;
1633   Возвращает CPUDelta + Frame->Calibration.CPUTimestamp
```

<a id="sym-1507610"></a>

## IMPLEMENT_MODULE

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.cpp, строка 19 · prototype

```
IMPLEMENT_MODULE(FOpenGLDynamicRHIModule,OpenGLDrv)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1507611"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.cpp, строка 26 · prototype

```
DEFINE_LOG_CATEGORY(LogOpenGL)
```

[Одноимённые определения макроса](macros.md#macro-422)

Комментарий исходника

```
OpenGL Logging.
```

<a id="sym-1507612"></a>

## FOpenGLDynamicRHI::RHIGetGLMajorVersion

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.cpp, строка 33 · function

```
int32 FOpenGLDynamicRHI::RHIGetGLMajorVersion() const
```

Возвращает результат FOpenGL::GetMajorVersion без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает FOpenGL::GetMajorVersion()
```

<a id="sym-1507613"></a>

## FOpenGLDynamicRHI::RHIGetGLMinorVersion

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.cpp, строка 38 · function

```
int32 FOpenGLDynamicRHI::RHIGetGLMinorVersion() const
```

Возвращает результат FOpenGL::GetMinorVersion без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает FOpenGL::GetMinorVersion()
```

<a id="sym-1507614"></a>

## FOpenGLDynamicRHI::RHISupportsFramebufferSRGBEnable

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.cpp, строка 43 · function

```
bool FOpenGLDynamicRHI::RHISupportsFramebufferSRGBEnable() const
```

Возвращает результат FOpenGL::SupportsFramebufferSRGBEnable без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает FOpenGL::SupportsFramebufferSRGBEnable()
```

<a id="sym-1507615"></a>

## FOpenGLDynamicRHI::RHIGetResource

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.cpp, строка 48 · function

```
GLuint FOpenGLDynamicRHI::RHIGetResource(FRHITexture * InTexture) const
```

AST · строки 48–52

```
50 Объявляет — FOpenGLTexture* GLTexture = ResourceCast(InTexture);
51 Возвращает GLTexture->GetResource()
```

<a id="sym-1507616"></a>

## FOpenGLDynamicRHI::RHIIsValidTexture

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.cpp, строка 54 · function

```
bool FOpenGLDynamicRHI::RHIIsValidTexture(GLuint InTexture) const
```

AST · строки 54–57

```
56 Возвращает glIsTexture(InTexture) == GL_TRUE
```

<a id="sym-1507617"></a>

## FOpenGLDynamicRHI::RHISetExternalGPUTime

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.cpp, строка 59 · function

```
void FOpenGLDynamicRHI::RHISetExternalGPUTime(uint64 InExternalGPUTime)
```

Выполняет присваивание Profiler.ExternalGPUTime из InExternalGPUTime. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 59–62

```
61 Записывает в Profiler.ExternalGPUTime значение InExternalGPUTime
```

<a id="sym-1507618"></a>

## FOpenGLDynamicRHI::RHIGetEGLDisplay

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.cpp, строка 66 · function

```
EGLDisplay FOpenGLDynamicRHI::RHIGetEGLDisplay() const
```

AST · строки 66–69

```
68 Возвращает AndroidEGL::GetInstance()->GetDisplay()
```

<a id="sym-1507619"></a>

## FOpenGLDynamicRHI::RHIGetEGLSurface

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.cpp, строка 71 · function

```
EGLSurface FOpenGLDynamicRHI::RHIGetEGLSurface() const
```

AST · строки 71–74

```
73 Возвращает AndroidEGL::GetInstance()->GetSurface()
```

<a id="sym-1507620"></a>

## FOpenGLDynamicRHI::RHIGetEGLConfig

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.cpp, строка 76 · function

```
EGLConfig FOpenGLDynamicRHI::RHIGetEGLConfig() const
```

AST · строки 76–79

```
78 Возвращает AndroidEGL::GetInstance()->GetConfig()
```

<a id="sym-1507621"></a>

## FOpenGLDynamicRHI::RHIGetEGLContext

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.cpp, строка 81 · function

```
EGLContext FOpenGLDynamicRHI::RHIGetEGLContext() const
```

AST · строки 81–84

```
83 Возвращает AndroidEGL::GetInstance()->GetRenderingContext()->eglContext
```

<a id="sym-1507622"></a>

## FOpenGLDynamicRHI::RHIGetEGLNativeWindow

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.cpp, строка 86 · function

```
ANativeWindow * FOpenGLDynamicRHI::RHIGetEGLNativeWindow() const
```

AST · строки 86–89

```
88 Возвращает AndroidEGL::GetInstance()->GetNativeWindow()
```

<a id="sym-1507623"></a>

## FOpenGLDynamicRHI::RHIEGLSupportsNoErrorContext

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.cpp, строка 91 · function

```
bool FOpenGLDynamicRHI::RHIEGLSupportsNoErrorContext() const
```

AST · строки 91–94

```
93 Возвращает AndroidEGL::GetInstance()->GetSupportsNoErrorContext()
```

<a id="sym-1507624"></a>

## FOpenGLDynamicRHI::RHIInitEGLInstanceGLES2

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.cpp, строка 96 · function

```
void FOpenGLDynamicRHI::RHIInitEGLInstanceGLES2()
```

AST · строки 96–100

```
98 Вызывает AndroidEGL::GetInstance()->Init(AndroidEGL::AV_OpenGLES, 2, 0)
99 Вызывает AndroidEGL::GetInstance()->InitRenderSurface(false, false, nullptr)
```

<a id="sym-1507625"></a>

## FOpenGLDynamicRHI::RHIInitEGLBackBuffer

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.cpp, строка 102 · function

```
void FOpenGLDynamicRHI::RHIInitEGLBackBuffer()
```

AST · строки 102–105

```
104 Вызывает AndroidEGL::GetInstance()->InitBackBuffer(nullptr)
```

<a id="sym-1507626"></a>

## FOpenGLDynamicRHI::RHIEGLSetCurrentRenderingContext

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.cpp, строка 107 · function

```
void FOpenGLDynamicRHI::RHIEGLSetCurrentRenderingContext()
```

AST · строки 107–110

```
109 Вызывает AndroidEGL::GetInstance()->SetCurrentRenderingContext(nullptr)
```

<a id="sym-1507627"></a>

## FOpenGLDynamicRHI::RHIEGLTerminateContext

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.cpp, строка 112 · function

```
void FOpenGLDynamicRHI::RHIEGLTerminateContext()
```

AST · строки 112–115

```
114 Вызывает AndroidEGL::GetInstance()->Terminate()
```

<a id="sym-1507628"></a>

## FOpenGLDynamicRHI::RHIBeginBreadcrumbGPU

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.cpp, строка 119 · function

```
void FOpenGLDynamicRHI::RHIBeginBreadcrumbGPU(FRHIBreadcrumbNode * Breadcrumb)
```

AST · строки 119–148

```
121 Объявляет — const TCHAR* NameStr = nullptr;
122 Объявляет — FRHIBreadcrumb::FBuffer Buffer;
123 Объявляет — auto GetNameStr = [&]() { if (!NameStr) { NameStr = Breadcrumb->GetTCHAR(Buffer); } return NameStr; };
132 Если (ShouldEmitBreadcrumbs())
134   Ветка препроцессора — #if ENABLE_OPENGL_DEBUG_GROUPS
137     Вызывает FOpenGL::PushGroupMarker(TCHAR_TO_ANSI(GetNameStr()))
141 Вызывает FlushProfilerStats()
143 Если (Profiler.bEnabled)
145   Объявляет — auto& Event = Profiler.EmplaceEvent<UE::RHI::GPUProfiler::FEvent::FBeginBreadcrumb>(Breadcrumb);
146   Вызывает Profiler.InsertQuery(&Event.GPUTimestampTOP)
```

<a id="sym-1507629"></a>

## FOpenGLDynamicRHI::RHIBeginBreadcrumbGPU::__anon0603caa40102

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.cpp, строка 124 · function

```
FOpenGLDynamicRHI::RHIBeginBreadcrumbGPU::__anon0603caa40102()
```

Лямбда AST · строки 124–130

```
123 Захват лямбды — [&]
125 Если (!NameStr)
127   Записывает в NameStr значение Breadcrumb->GetTCHAR(Buffer)
129 Возвращает NameStr
```

<a id="sym-1507630"></a>

## FOpenGLDynamicRHI::RHIEndBreadcrumbGPU

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.cpp, строка 150 · function

```
void FOpenGLDynamicRHI::RHIEndBreadcrumbGPU(FRHIBreadcrumbNode * Breadcrumb)
```

AST · строки 150–166

```
152 Вызывает FlushProfilerStats()
154 Если (Profiler.bEnabled)
156   Объявляет — auto& Event = Profiler.EmplaceEvent<UE::RHI::GPUProfiler::FEvent::FEndBreadcrumb>(Breadcrumb);
157   Вызывает Profiler.InsertQuery(&Event.GPUTimestampBOP)
160 Если (ShouldEmitBreadcrumbs())
162   Ветка препроцессора — #if ENABLE_OPENGL_DEBUG_GROUPS
163     Вызывает FOpenGL::PopGroupMarker()
```

<a id="sym-1507631"></a>

## FOpenGLDynamicRHI::RHIComputeStatePrecachePSOHash

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.cpp, строка 170 · function

```
uint64 FOpenGLDynamicRHI::RHIComputeStatePrecachePSOHash(const FGraphicsPipelineStateInitializer & Initializer)
```

AST · строки 170–197

```
172 Объявляет — struct FHashKey { FShaderHash VertexShader; FShaderHash PixelShader; #if PLATFORM_SUPPORTS_GEOMETRY_SHADERS FShaderHash GeometryShader; #endif // PLATFORM_SUPPORTS_GEOMETRY_SHADERS #if PLATFORM_SUPPORTS_MESH_SHADERS FShaderHash MeshShader; #endif // PLATFORM_SUPPORTS_MESH_SHADERS } HashKey;
184 Вызывает FMemory::Memzero(&HashKey, sizeof(FHashKey))
186 Записывает в HashKey.VertexShader значение Initializer.BoundShaderState.GetVertexShader() ? Initializer.BoundShaderState.GetVertexShader()->GetHash() : FShaderHash()
187 Записывает в HashKey.PixelShader значение Initializer.BoundShaderState.GetPixelShader() ? Initializer.BoundShaderState.GetPixelShader()->GetHash() : FShaderHash()
188 Ветка препроцессора — #if PLATFORM_SUPPORTS_GEOMETRY_SHADERS
189   Записывает в HashKey.GeometryShader значение Initializer.BoundShaderState.GetGeometryShader() ? Initializer.BoundShaderState.GetGeometryShader()->GetHash() : FShaderHash()
191 Ветка препроцессора — #if PLATFORM_SUPPORTS_MESH_SHADERS
192   Записывает в HashKey.MeshShader значение Initializer.BoundShaderState.GetMeshShader() ? Initializer.BoundShaderState.GetMeshShader()->GetHash() : FShaderHash()
195 Объявляет — uint64 PrecachePSOHash = CityHash64((const char*)&HashKey, sizeof(FHashKey));
196 Возвращает PrecachePSOHash
```

<a id="sym-1507632"></a>

## FOpenGLDynamicRHI::RHIComputePrecachePSOHash

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.cpp, строка 199 · function

```
uint64 FOpenGLDynamicRHI::RHIComputePrecachePSOHash(const FGraphicsPipelineStateInitializer & Initializer)
```

AST · строки 199–208

```
201 Объявляет — uint64 StatePrecachePSOHash = Initializer.StatePrecachePSOHash;
202 Если (StatePrecachePSOHash == 0)
204   Записывает в StatePrecachePSOHash значение RHIComputeStatePrecachePSOHash(Initializer)
207 Возвращает StatePrecachePSOHash
```

<a id="sym-1507633"></a>

## FOpenGLDynamicRHI::RHIMatchPrecachePSOInitializers

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.cpp, строка 210 · function

```
bool FOpenGLDynamicRHI::RHIMatchPrecachePSOInitializers(const FGraphicsPipelineStateInitializer & LHS,const FGraphicsPipelineStateInitializer & RHS)
```

AST · строки 210–223

```
213 Если (LHS.BoundShaderState.VertexShaderRHI != RHS.BoundShaderState.VertexShaderRHI || LHS.BoundShaderState.PixelShaderRHI != RHS.BoundShaderState.PixelShaderRHI || LHS.BoundShaderState.GetMeshShader() != RHS.BoundShaderState.GetMeshShader() || LHS.BoundShaderState.GetAmplificationShader() != RHS.BoundShaderState.GetAmplificationShader() || LHS.BoundShaderState.GetGeometryShader() != RHS.BoundShaderState.GetGeometryShader())
219   Возвращает false
222 Возвращает true
```

<a id="sym-1507634"></a>

## FOpenGLDynamicRHI::GetViewportContainer

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.cpp, строка 225 · function

```
FOpenGLDynamicRHI::FGLViewportContainer FOpenGLDynamicRHI::GetViewportContainer()
```

Возвращает результат FGLViewportContainer с аргументами Viewports. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 225–228

```
227 Возвращает FGLViewportContainer(Viewports)
```

<a id="sym-1507635"></a>

## FOpenGLDynamicRHI::InitializeStateResources

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.cpp, строка 230 · function

```
void FOpenGLDynamicRHI::InitializeStateResources()
```

AST · строки 230–235

```
232 Вызывает VERIFY_GL_SCOPE()
233 Вызывает ContextState.InitializeResources(FOpenGL::GetMaxCombinedTextureImageUnits(), FOpenGL::GetMaxCombinedUAVUnits())
234 Вызывает PendingState.InitializeResources(FOpenGL::GetMaxCombinedTextureImageUnits(), FOpenGL::GetMaxCombinedUAVUnits())
```

<a id="sym-1507636"></a>

## FOpenGLBase::ProcessQueryGLInt

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.cpp, строка 256 · function

```
void FOpenGLBase::ProcessQueryGLInt()
```

AST · строки 256–262

```
258 Вызывает LOG_AND_GET_GL_INT(GL_MAX_TEXTURE_IMAGE_UNITS, 0, MaxTextureImageUnits)
259 Вызывает LOG_AND_GET_GL_INT(GL_MAX_VERTEX_TEXTURE_IMAGE_UNITS, 0, MaxVertexTextureImageUnits)
260 Вызывает LOG_AND_GET_GL_INT(GL_MAX_COMPUTE_TEXTURE_IMAGE_UNITS, 0, MaxComputeTextureImageUnits)
261 Вызывает GET_GL_INT(GL_MAX_COMBINED_TEXTURE_IMAGE_UNITS, 0, MaxCombinedTextureImageUnits)
```

<a id="sym-1507637"></a>

## FOpenGLBase::ProcessExtensions

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.cpp, строка 264 · function

```
void FOpenGLBase::ProcessExtensions(const FString & ExtensionsString)
```

AST с фрагментами · строки 264–399

```
266 Вызывает ProcessQueryGLInt()
268 Объявляет — auto CheckAndSetImageUnits = [](GLint& StageImageUnitsINOUT, GLint Limit, const TCHAR* Msg) { const bool bUnsupported = StageImageUnitsINOUT < Limit; UE_CLOGF(bUnsupported, LogRHI, Error, "GL RHI requires a minimum %ls texture unit count of %d, this device reports %d.", Msg, Limit, StageImageUnitsINOUT); check(!bUnsupported); StageImageUnitsINOUT = Limit; };
276 Объявляет — static const GLint GLESMaxImageUnitsPerStage = 16;
277 Объявляет — static const GLint MaxCombinedImageUnits = 48;
279 Если (IsMobilePlatform(GMaxRHIShaderPlatform))
282   Вызывает CheckAndSetImageUnits(MaxTextureImageUnits, GLESMaxImageUnitsPerStage, TEXT("pixel stage"))
283   Вызывает CheckAndSetImageUnits(MaxVertexTextureImageUnits, GLESMaxImageUnitsPerStage, TEXT("vertex stage"))
284   Вызывает CheckAndSetImageUnits(MaxGeometryTextureImageUnits, 0, TEXT("geometry stage"))
285   Вызывает CheckAndSetImageUnits(MaxComputeTextureImageUnits, GLESMaxImageUnitsPerStage, TEXT("compute stage"))
286   Вызывает CheckAndSetImageUnits(MaxCombinedTextureImageUnits, MaxCombinedImageUnits, TEXT("combined"))
288 Иначе
290   Вызывает UE_CLOG(MaxCombinedTextureImageUnits<MaxCombinedImageUnits, LogRHI, Fatal, TEXT("GL RHI requires a minimum combined texture unit count of %d, this device reports %d."), MaxCombinedImageUnits, MaxCombinedTextureImageUnits)
294 Записывает в bSupportsASTC значение ExtensionsString.Contains(TEXT("GL_KHR_texture_compression_astc_ldr"))
296 Записывает в bSupportsASTCHDR значение bSupportsASTC && ExtensionsString.Contains(TEXT("GL_KHR_texture_compression_astc_hdr"))
298 Записывает в bSupportsSeamlessCubemap значение ExtensionsString.Contains(TEXT("GL_ARB_seamless_cube_map"))
300 Записывает в bSupportsTextureFilterAnisotropic значение ExtensionsString.Contains(TEXT("GL_EXT_texture_filter_anisotropic"))
302 Записывает в bSupportsDrawBuffersBlend значение ExtensionsString.Contains(TEXT("GL_ARB_draw_buffers_blend"))
304 Ветка препроцессора — #if PLATFORM_IOS
305   Записывает в GRHIVendorId значение 0x1010
306   Ветка препроцессора — #else
307     Объявляет — FString VendorName( ANSI_TO_TCHAR((const ANSICHAR*)glGetString(GL_VENDOR) ) );
308     Если (VendorName.Contains(TEXT("ATI ")))
310       Записывает в GRHIVendorId значение 0x1002
311       Ветка препроцессора — #if PLATFORM_WINDOWS || PLATFORM_LINUX
312         Записывает в bAmdWorkaround значение true
315     Ветка препроцессора — #if PLATFORM_LINUX
316       Объявляет — else if (VendorName.Contains(TEXT("X.Org")))
318       Записывает в GRHIVendorId значение 0x1002
319       Записывает в bAmdWorkaround значение true
322     Объявляет — else if (VendorName.Contains(TEXT("Intel ")) || VendorName == TEXT("Intel"))
324     Записывает в GRHIVendorId значение 0x8086
325     Ветка препроцессора — #if PLATFORM_WINDOWS || PLATFORM_LINUX
326       Записывает в bAmdWorkaround значение true
329     Объявляет — else if (VendorName.Contains(TEXT("NVIDIA ")))
331     Записывает в GRHIVendorId значение 0x10DE
333     Объявляет — else if (VendorName.Contains(TEXT("ImgTec")) || VendorName.Contains(TEXT("Imagination")))
335     Записывает в GRHIVendorId значение 0x1010
337     Объявляет — else if (VendorName.Contains(TEXT("ARM")))
339     Записывает в GRHIVendorId значение 0x13B5
341     Объявляет — else if (VendorName.Contains(TEXT("Qualcomm")))
343     Записывает в GRHIVendorId значение 0x5143
346     Ветка препроцессора — #if PLATFORM_LINUX
347       Если (GRHIVendorId == 0x0)
350         Объявляет — const ANSICHAR* AnsiVersion = (const ANSICHAR*)glGetString(GL_VERSION);
351         Объявляет — const ANSICHAR* AnsiRenderer = (const ANSICHAR*)glGetString(GL_RENDERER);
352         Если (AnsiVersion && AnsiRenderer)
354           Если (FCStringAnsi::Strstr(AnsiVersion, "Mesa"))
356             Если (FCStringAnsi::Strstr(AnsiRenderer, "AMD") || FCStringAnsi::Strstr(AnsiRenderer, "ATI"))
359               Записывает в GRHIVendorId значение 0x1002
360               Записывает в bAmdWorkaround значение true
362             Иначе
362               Если (FCStringAnsi::Strstr(AnsiRenderer, "Intel"))
364                 Записывает в GRHIVendorId значение 0x8086
365                 Записывает в bAmdWorkaround значение true
372         Если (GRHIVendorId == 0x0)
374           Если (WITH_EDITOR != 0 && !IsRunningCommandlet() && !FApp::IsUnattended())
376             Объявляет — FString GlRenderer(ANSI_TO_TCHAR(AnsiRenderer));
377             Объявляет — FText ErrorMessage = FText::Format(LOCTEXT("CannotDetermineGraphicsDriversVendor", "Unknown graphics drivers '{0}' by '{1}' are installed on this system. You may experience visual artifacts and other problems."), FText::FromString(GlRenderer), FText::FromString(VendorName));
379             Вызывает FPlatformMisc::MessageBoxExt(EAppMsgType::Ok, *ErrorMessage.ToString(), *LOCTEXT("CannotDetermineGraphicsDriversVendorTitle", "Cannot determine driver vendor.").ToString())
383           Записывает в GRHIVendorId значение 0xFFFF
384           Записывает в bAmdWorkaround значение true
389     Ветка препроцессора — #if PLATFORM_WINDOWS
390       Объявляет — auto* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("OpenGL.UseStagingBuffer"));
391       Если (CVar)
393         Вызывает CVar->Set(false)
```

<a id="sym-1507638"></a>

## FOpenGLBase::ProcessExtensions::__anon0603caa40202

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.cpp, строка 269 · function

```
FOpenGLBase::ProcessExtensions::__anon0603caa40202(GLint& StageImageUnitsINOUT, GLint Limit, const TCHAR* Msg)
```

Лямбда AST · строки 269–274

```
268 Захват лямбды — []
270 Объявляет — const bool bUnsupported = StageImageUnitsINOUT < Limit;
271 Вызывает UE_CLOGF(bUnsupported, LogRHI, Error, "GL RHI requires a minimum %ls texture unit count of %d, this device reports %d.", Msg, Limit, StageImageUnitsINOUT)
272 Вызывает check(!bUnsupported)
273 Записывает в StageImageUnitsINOUT значение Limit
```

<a id="sym-1507639"></a>

## FOpenGLBase::PE_GetCurrentOpenGLShaderDeviceCapabilities

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.cpp, строка 401 · function

```
void FOpenGLBase::PE_GetCurrentOpenGLShaderDeviceCapabilities(FOpenGLShaderDeviceCapabilities & Capabilities)
```

Выполняет присваивание Capabilities.TargetPlatform из EOpenGLShaderTargetPlatform::OGLSTP_Unknown. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 401–404

```
403 Записывает в Capabilities.TargetPlatform значение EOpenGLShaderTargetPlatform::OGLSTP_Unknown
```

<a id="sym-1507640"></a>

## GetExtensionsString

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.cpp, строка 406 · function

```
void GetExtensionsString(FString & ExtensionsString)
```

AST · строки 406–430

```
408 Объявляет — GLint ExtensionCount = 0;
409 Записывает в ExtensionsString значение TEXT("")
410 Если ( FOpenGL::SupportsIndexedExtensions() )
412   Вызывает glGetIntegerv(GL_NUM_EXTENSIONS, &ExtensionCount)
413   Цикл — for (int32 ExtensionIndex = 0; ExtensionIndex < ExtensionCount; ++ExtensionIndex)
415     Объявляет — const ANSICHAR* ExtensionString = FOpenGL::GetStringIndexed(GL_EXTENSIONS, ExtensionIndex);
417     Обновляет ExtensionsString операцией += с TEXT(" ")
418     Обновляет ExtensionsString операцией += с ANSI_TO_TCHAR(ExtensionString)
421 Иначе
423   Объявляет — const ANSICHAR* GlGetStringOutput = (const ANSICHAR*) glGetString( GL_EXTENSIONS );
424   Если (GlGetStringOutput)
426     Обновляет ExtensionsString операцией += с GlGetStringOutput
427     Обновляет ExtensionsString операцией += с TEXT(" ")
```

<a id="sym-1507641"></a>

## InitDefaultGLContextState

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.cpp, строка 447 · function

```
void InitDefaultGLContextState(void)
```

AST · строки 447–479

```
450 Объявляет — FString ExtensionsString;
451 Вызывает GetExtensionsString(ExtensionsString)
455 Вызывает glDisable(GL_DITHER)
457 Если (FOpenGL::SupportsFramebufferSRGBEnable())
460   Вызывает glEnable(GL_FRAMEBUFFER_SRGB)
464 Если (ExtensionsString.Contains(TEXT("GL_ARB_seamless_cube_map")))
466   Вызывает glEnable(GL_TEXTURE_CUBE_MAP_SEAMLESS)
469 Ветка препроцессора — #if PLATFORM_WINDOWS || PLATFORM_LINUX
470   Если (OpenGLConsoleVariables::bUseGlClipControlIfAvailable && ExtensionsString.Contains(TEXT("GL_ARB_clip_control")) && !FOpenGL::IsAndroidGLESCompatibilityModeEnabled())
472     Вызывает FOpenGL::EnableSupportsClipControl()
473     Вызывает glClipControl(GL_UPPER_LEFT, GL_ZERO_TO_ONE)
478 Вызывает FOpenGL::SetupDefaultGLContextState(ExtensionsString)
```

<a id="sym-1507642"></a>

## FOpenGLDynamicRHI::RHIReplaceResources

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.cpp, строка 481 · function

```
void FOpenGLDynamicRHI::RHIReplaceResources(FRHICommandListBase & RHICmdList,TArray<FRHIResourceReplaceInfo> && ReplaceInfos)
```

AST · строки 481–520

```
483 Вызывает RHICmdList.EnqueueLambda(TEXT("FOpenGLDynamicRHI::RHIReplaceResources"), [ReplaceInfos = MoveTemp(ReplaceInfos)](FRHICommandListBase&) { for (FRHIResourceReplaceInfo const& Info : ReplaceInfos) { switch (Info.GetType()) { default: checkNoEntry(); break; case FRHIResourceReplaceInfo::EType::Buffer: { FOpenGLBuffer* Dst = ResourceCast(Info.GetBuffer().Dst); FOpenGLBuffer* Src = ResourceCast(Info.GetBuffer().Src); if (Src) { // The source buffer should not have any associated views. check(!Src->HasLinkedViews()); Dst->TakeOwnership(*Src); } else { Dst->ReleaseOwnership(); } Dst->UpdateLinkedViews(); } break; } } } )
519 Вызывает RHICmdList.RHIThreadFence(true)
```

<a id="sym-1507643"></a>

## FOpenGLDynamicRHI::RHIReplaceResources::__anon0603caa40302

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.cpp, строка 485 · function

```
FOpenGLDynamicRHI::RHIReplaceResources::__anon0603caa40302(FRHICommandListBase&)
```

Лямбда AST · строки 485–516

```
484 Захват лямбды — [ReplaceInfos = MoveTemp(ReplaceInfos)]
486 Перебор — for (FRHIResourceReplaceInfo const& Info : ReplaceInfos)
488   Выбор ветви — switch (Info.GetType())
490     Ветка default
491       Вызывает checkNoEntry()
492       Выходит из ближайшего цикла или switch — break;
494     Ветка FRHIResourceReplaceInfo::EType::Buffer
496       Объявляет — FOpenGLBuffer* Dst = ResourceCast(Info.GetBuffer().Dst);
497       Объявляет — FOpenGLBuffer* Src = ResourceCast(Info.GetBuffer().Src);
499       Если (Src)
502         Вызывает check(!Src->HasLinkedViews())
504         Вызывает Dst->TakeOwnership(*Src)
506       Иначе
508         Вызывает Dst->ReleaseOwnership()
511       Вызывает Dst->UpdateLinkedViews()
513       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1507644"></a>

## FOpenGLDynamicRHI::Get

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 45 · function

```
FOpenGLDynamicRHI & FOpenGLDynamicRHI::Get()
```

Границы Ctags · строки 45–45

```
45 Возвращает *Singleton
```

<a id="sym-1507645"></a>

## FOpenGLDynamicRHI::FOpenGLDynamicRHI

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 50 · prototype

```
UE_API FOpenGLDynamicRHI::FOpenGLDynamicRHI()
```

[Разбор связанной реализации](symbols-1508.md#sym-1507591)

Комментарий исходника

```
Initialization constructor.
```

<a id="sym-1507646"></a>

## FOpenGLDynamicRHI::~FOpenGLDynamicRHI

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 53 · prototype

```
FOpenGLDynamicRHI::~FOpenGLDynamicRHI()
```

Явное объявление · строки 53–53

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1507647"></a>

## FOpenGLDynamicRHI::RHIGetGLMajorVersion

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 56 · prototype

```
UE_API int32 FOpenGLDynamicRHI::RHIGetGLMajorVersion() const
```

[Разбор связанной реализации](symbols-1508.md#sym-1507612)

Комментарий исходника

```
IOpenGLDynamicRHI interface.
```

<a id="sym-1507648"></a>

## FOpenGLDynamicRHI::RHIGetGLMinorVersion

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 57 · prototype

```
UE_API int32 FOpenGLDynamicRHI::RHIGetGLMinorVersion() const
```

[Разбор связанной реализации](symbols-1508.md#sym-1507613)

<a id="sym-1507649"></a>

## FOpenGLDynamicRHI::RHISupportsFramebufferSRGBEnable

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 58 · prototype

```
UE_API bool FOpenGLDynamicRHI::RHISupportsFramebufferSRGBEnable() const
```

[Разбор связанной реализации](symbols-1508.md#sym-1507614)

<a id="sym-1507650"></a>

## FOpenGLDynamicRHI::RHICreateTexture2DFromResource

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 59 · prototype

```
UE_API FTextureRHIRef FOpenGLDynamicRHI::RHICreateTexture2DFromResource(EPixelFormat Format,uint32 SizeX,uint32 SizeY,uint32 NumMips,uint32 NumSamples,uint32 NumSamplesTileMem,const FClearValueBinding & ClearValueBinding,GLuint Resource,ETextureCreateFlags Flags)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508646)

<a id="sym-1507651"></a>

## FOpenGLDynamicRHI::RHICreateTexture2DFromAndroidHardwareBuffer

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 61 · prototype

```
UE_API FTextureRHIRef FOpenGLDynamicRHI::RHICreateTexture2DFromAndroidHardwareBuffer(FRHICommandListBase & RHICmdList,AHardwareBuffer * HardwareBuffer)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508647)

<a id="sym-1507652"></a>

## FOpenGLDynamicRHI::RHICreateTexture2DArrayFromResource

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 64 · prototype

```
UE_API FTextureRHIRef FOpenGLDynamicRHI::RHICreateTexture2DArrayFromResource(EPixelFormat Format,uint32 SizeX,uint32 SizeY,uint32 ArraySize,uint32 NumMips,uint32 NumSamples,uint32 NumSamplesTileMem,const FClearValueBinding & ClearValueBinding,GLuint Resource,ETextureCreateFlags Flags)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508648)

<a id="sym-1507653"></a>

## FOpenGLDynamicRHI::RHICreateTextureCubeFromResource

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 65 · prototype

```
UE_API FTextureRHIRef FOpenGLDynamicRHI::RHICreateTextureCubeFromResource(EPixelFormat Format,uint32 Size,bool bArray,uint32 ArraySize,uint32 NumMips,uint32 NumSamples,uint32 NumSamplesTileMem,const FClearValueBinding & ClearValueBinding,GLuint Resource,ETextureCreateFlags Flags)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508649)

<a id="sym-1507654"></a>

## FOpenGLDynamicRHI::RHIGetResource

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 66 · prototype

```
UE_API GLuint FOpenGLDynamicRHI::RHIGetResource(FRHITexture * InTexture) const
```

[Разбор связанной реализации](symbols-1508.md#sym-1507615)

<a id="sym-1507655"></a>

## FOpenGLDynamicRHI::RHIIsValidTexture

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 67 · prototype

```
UE_API bool FOpenGLDynamicRHI::RHIIsValidTexture(GLuint InTexture) const
```

[Разбор связанной реализации](symbols-1508.md#sym-1507616)

<a id="sym-1507656"></a>

## FOpenGLDynamicRHI::RHISetExternalGPUTime

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 68 · prototype

```
UE_API void FOpenGLDynamicRHI::RHISetExternalGPUTime(uint64 InExternalGPUTime)
```

[Разбор связанной реализации](symbols-1508.md#sym-1507617)

<a id="sym-1507657"></a>

## FOpenGLDynamicRHI::RHIGetEGLDisplay

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 71 · prototype

```
UE_API EGLDisplay FOpenGLDynamicRHI::RHIGetEGLDisplay() const
```

[Разбор связанной реализации](symbols-1508.md#sym-1507618)

<a id="sym-1507658"></a>

## FOpenGLDynamicRHI::RHIGetEGLSurface

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 72 · prototype

```
UE_API EGLSurface FOpenGLDynamicRHI::RHIGetEGLSurface() const
```

[Разбор связанной реализации](symbols-1508.md#sym-1507619)

<a id="sym-1507659"></a>

## FOpenGLDynamicRHI::RHIGetEGLConfig

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 73 · prototype

```
UE_API EGLConfig FOpenGLDynamicRHI::RHIGetEGLConfig() const
```

[Разбор связанной реализации](symbols-1508.md#sym-1507620)

<a id="sym-1507660"></a>

## FOpenGLDynamicRHI::RHIGetEGLContext

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 74 · prototype

```
UE_API EGLContext FOpenGLDynamicRHI::RHIGetEGLContext() const
```

[Разбор связанной реализации](symbols-1508.md#sym-1507621)

<a id="sym-1507661"></a>

## FOpenGLDynamicRHI::RHIGetEGLNativeWindow

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 75 · prototype

```
UE_API ANativeWindow * FOpenGLDynamicRHI::RHIGetEGLNativeWindow() const
```

[Разбор связанной реализации](symbols-1508.md#sym-1507622)

<a id="sym-1507662"></a>

## FOpenGLDynamicRHI::RHIEGLSupportsNoErrorContext

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 76 · prototype

```
UE_API bool FOpenGLDynamicRHI::RHIEGLSupportsNoErrorContext() const
```

[Разбор связанной реализации](symbols-1508.md#sym-1507623)

<a id="sym-1507663"></a>

## FOpenGLDynamicRHI::RHIInitEGLInstanceGLES2

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 77 · prototype

```
UE_API void FOpenGLDynamicRHI::RHIInitEGLInstanceGLES2()
```

[Разбор связанной реализации](symbols-1508.md#sym-1507624)

<a id="sym-1507664"></a>

## FOpenGLDynamicRHI::RHIInitEGLBackBuffer

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 78 · prototype

```
UE_API void FOpenGLDynamicRHI::RHIInitEGLBackBuffer()
```

[Разбор связанной реализации](symbols-1508.md#sym-1507625)

<a id="sym-1507665"></a>

## FOpenGLDynamicRHI::RHIEGLSetCurrentRenderingContext

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 79 · prototype

```
UE_API void FOpenGLDynamicRHI::RHIEGLSetCurrentRenderingContext()
```

[Разбор связанной реализации](symbols-1508.md#sym-1507626)

<a id="sym-1507666"></a>

## FOpenGLDynamicRHI::RHIEGLTerminateContext

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 80 · prototype

```
UE_API void FOpenGLDynamicRHI::RHIEGLTerminateContext()
```

[Разбор связанной реализации](symbols-1508.md#sym-1507627)

<a id="sym-1507667"></a>

## FOpenGLDynamicRHI::Init

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 84 · prototype

```
UE_API void FOpenGLDynamicRHI::Init()
```

[Разбор связанной реализации](symbols-1508.md#sym-1507594)

Комментарий исходника

```
FDynamicRHI interface.
```

<a id="sym-1507668"></a>

## FOpenGLDynamicRHI::Shutdown

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 86 · prototype

```
UE_API void FOpenGLDynamicRHI::Shutdown()
```

[Разбор связанной реализации](symbols-1508.md#sym-1507595)

<a id="sym-1507669"></a>

## FOpenGLDynamicRHI::GetName

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 87 · function

```
const TCHAR * FOpenGLDynamicRHI::GetName()
```

Возвращает результат TEXT с аргументами "OpenGL". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–87

```
87 Возвращает TEXT("OpenGL")
```

<a id="sym-1507670"></a>

## FOpenGLDynamicRHI::ResourceCast

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 90 · function

```
auto * FOpenGLDynamicRHI::ResourceCast(TRHIType * Resource)
```

AST · строки 90–93

```
92 Возвращает static_cast<typename TOpenGLResourceTraits<TRHIType>::TConcreteType*>(Resource)
```

<a id="sym-1507671"></a>

## FOpenGLDynamicRHI::ResourceCast

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 95 · function

```
FOpenGLTexture * FOpenGLDynamicRHI::ResourceCast(FRHITexture * TextureRHI)
```

AST · строки 95–105

```
97 Если (!TextureRHI)
99   Возвращает nullptr
101 Иначе
103   Возвращает static_cast<FOpenGLTexture*>(TextureRHI->GetTextureBaseRHI())
```

<a id="sym-1507672"></a>

## FOpenGLDynamicRHI::BindUniformBuffer

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 107 · prototype

```
UE_API void FOpenGLDynamicRHI::BindUniformBuffer(EShaderFrequency ShaderFrequency,uint32 BufferIndex,FRHIUniformBuffer * BufferRHI)
```

[Разбор связанной реализации](symbols-1508.md#sym-1507510)

<a id="sym-1507673"></a>

## FOpenGLDynamicRHI::SetShaderParametersCommon

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 109 · prototype

```
UE_API void FOpenGLDynamicRHI::SetShaderParametersCommon(EShaderFrequency ShaderFrequency,TConstArrayView<uint8> InParametersData,TConstArrayView<FRHIShaderParameter> InParameters,TConstArrayView<FRHIShaderParameterResource> InResourceParameters)
```

[Разбор связанной реализации](symbols-1508.md#sym-1507519)

<a id="sym-1507674"></a>

## FOpenGLDynamicRHI::SetShaderUnbindsCommon

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 110 · prototype

```
UE_API void FOpenGLDynamicRHI::SetShaderUnbindsCommon(EShaderFrequency ShaderFrequency,TConstArrayView<FRHIShaderParameterUnbind> InUnbinds)
```

[Разбор связанной реализации](symbols-1508.md#sym-1507522)

<a id="sym-1507675"></a>

## FOpenGLDynamicRHI::RHICreateRasterizerState

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 112 · prototype

```
UE_API FRasterizerStateRHIRef FOpenGLDynamicRHI::RHICreateRasterizerState(const FRasterizerStateInitializerRHI & Initializer)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508560)

<a id="sym-1507676"></a>

## FOpenGLDynamicRHI::RHICreateDepthStencilState

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 113 · prototype

```
UE_API FDepthStencilStateRHIRef FOpenGLDynamicRHI::RHICreateDepthStencilState(const FDepthStencilStateInitializerRHI & Initializer)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508562)

<a id="sym-1507677"></a>

## FOpenGLDynamicRHI::RHICreateBlendState

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 114 · prototype

```
UE_API FBlendStateRHIRef FOpenGLDynamicRHI::RHICreateBlendState(const FBlendStateInitializerRHI & Initializer)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508564)

<a id="sym-1507678"></a>

## FOpenGLDynamicRHI::RHICreateVertexDeclaration

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 115 · prototype

```
UE_API FVertexDeclarationRHIRef FOpenGLDynamicRHI::RHICreateVertexDeclaration(const FVertexDeclarationElementList & Elements)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508769)

<a id="sym-1507679"></a>

## FOpenGLDynamicRHI::RHICreatePixelShader

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 117 · prototype

```
UE_API FPixelShaderRHIRef FOpenGLDynamicRHI::RHICreatePixelShader(const FRHICreateShaderDesc & CreateShaderDesc)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508430)

<a id="sym-1507680"></a>

## FOpenGLDynamicRHI::RHICreateVertexShader

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 118 · prototype

```
UE_API FVertexShaderRHIRef FOpenGLDynamicRHI::RHICreateVertexShader(const FRHICreateShaderDesc & CreateShaderDesc)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508429)

<a id="sym-1507681"></a>

## FOpenGLDynamicRHI::RHICreateGeometryShader

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 119 · prototype

```
UE_API FGeometryShaderRHIRef FOpenGLDynamicRHI::RHICreateGeometryShader(const FRHICreateShaderDesc & CreateShaderDesc)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508431)

<a id="sym-1507682"></a>

## FOpenGLDynamicRHI::RHICreateComputeShader

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 120 · prototype

```
UE_API FComputeShaderRHIRef FOpenGLDynamicRHI::RHICreateComputeShader(const FRHICreateShaderDesc & CreateShaderDesc)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508503)

<a id="sym-1507683"></a>

## FOpenGLDynamicRHI::RHICreateShaderResourceView

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 123 · prototype

```
UE_API FShaderResourceViewRHIRef FOpenGLDynamicRHI::RHICreateShaderResourceView(class FRHICommandListBase & RHICmdList,FRHIViewableResource * Resource,FRHIViewDesc const & ViewDesc)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508684)

Комментарий исходника

```
SRV / UAV creation functions
```

<a id="sym-1507684"></a>

## FOpenGLDynamicRHI::RHICreateUnorderedAccessView

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 124 · prototype

```
UE_API FUnorderedAccessViewRHIRef FOpenGLDynamicRHI::RHICreateUnorderedAccessView(class FRHICommandListBase & RHICmdList,FRHIViewableResource * Resource,FRHIViewDesc const & ViewDesc)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508685)

<a id="sym-1507685"></a>

## FOpenGLDynamicRHI::RHICreateUniformBuffer

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 126 · prototype

```
UE_API FUniformBufferRHIRef FOpenGLDynamicRHI::RHICreateUniformBuffer(const void * Contents,const FRHIUniformBufferLayout * Layout,EUniformBufferUsage Usage,EUniformBufferValidation Validation)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508710)

<a id="sym-1507686"></a>

## FOpenGLDynamicRHI::RHIUpdateUniformBuffer

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 127 · prototype

```
UE_API void FOpenGLDynamicRHI::RHIUpdateUniformBuffer(FRHICommandListBase & RHICmdList,FRHIUniformBuffer * UniformBufferRHI,const void * Contents)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508713)

<a id="sym-1507687"></a>

## FOpenGLDynamicRHI::RHICreateBufferInitializer

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 129 · prototype

```
UE_API FRHIBufferInitializer FOpenGLDynamicRHI::RHICreateBufferInitializer(FRHICommandListBase & RHICmdList,const FRHIBufferCreateDesc & CreateDesc)
```

[Разбор связанной реализации](symbols-1508.md#sym-1507465)

<a id="sym-1507688"></a>

## FOpenGLDynamicRHI::RHIReplaceResources

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 131 · prototype

```
UE_API void FOpenGLDynamicRHI::RHIReplaceResources(FRHICommandListBase & RHICmdList,TArray<FRHIResourceReplaceInfo> && ReplaceInfos)
```

[Разбор связанной реализации](symbols-1508.md#sym-1507642)

<a id="sym-1507689"></a>

## FOpenGLDynamicRHI::LockBuffer_BottomOfPipe

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 132 · prototype

```
UE_API void * FOpenGLDynamicRHI::LockBuffer_BottomOfPipe(FRHICommandListBase & RHICmdList,FRHIBuffer * Buffer,uint32 Offset,uint32 Size,EResourceLockMode LockMode)
```

[Разбор связанной реализации](symbols-1508.md#sym-1507466)

<a id="sym-1507690"></a>

## FOpenGLDynamicRHI::UnlockBuffer_BottomOfPipe

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 133 · prototype

```
UE_API void FOpenGLDynamicRHI::UnlockBuffer_BottomOfPipe(FRHICommandListBase & RHICmdList,FRHIBuffer * Buffer)
```

[Разбор связанной реализации](symbols-1508.md#sym-1507467)

<a id="sym-1507691"></a>

## FOpenGLDynamicRHI::RHIUpdateAllocationTags

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 135 · prototype

```
UE_API void FOpenGLDynamicRHI::RHIUpdateAllocationTags(FRHICommandListBase & RHICmdList,FRHIBuffer * Buffer)
```

[Разбор связанной реализации](symbols-1508.md#sym-1507481)

<a id="sym-1507692"></a>

## FOpenGLDynamicRHI::RHICalcTexturePlatformSize

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 137 · prototype

```
UE_API FRHICalcTextureSizeResult FOpenGLDynamicRHI::RHICalcTexturePlatformSize(FRHITextureDesc const & Desc,uint32 FirstMipIndex)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508594)

<a id="sym-1507693"></a>

## FOpenGLDynamicRHI::RHIGetTextureMemoryStats

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 138 · prototype

```
UE_API void FOpenGLDynamicRHI::RHIGetTextureMemoryStats(FTextureMemoryStats & OutStats)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508595)

<a id="sym-1507694"></a>

## FOpenGLDynamicRHI::RHIGetTextureMemoryVisualizeData

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 139 · prototype

```
UE_API bool FOpenGLDynamicRHI::RHIGetTextureMemoryVisualizeData(FColor * TextureData,int32 SizeX,int32 SizeY,int32 Pitch,int32 PixelSize)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508596)

<a id="sym-1507695"></a>

## FOpenGLDynamicRHI::RHICreateTextureInitializer

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 140 · prototype

```
UE_API FRHITextureInitializer FOpenGLDynamicRHI::RHICreateTextureInitializer(FRHICommandListBase & RHICmdList,const FRHITextureCreateDesc & CreateDesc)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508630)

<a id="sym-1507696"></a>

## FOpenGLDynamicRHI::RHIAsyncCreateTexture2D

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 141 · prototype

```
UE_API FTextureRHIRef FOpenGLDynamicRHI::RHIAsyncCreateTexture2D(uint32 SizeX,uint32 SizeY,uint8 Format,uint32 NumMips,ETextureCreateFlags Flags,ERHIAccess InResourceState,void ** InitialMipData,uint32 NumInitialMips,const TCHAR * DebugName,FGraphEventRef & OutCompletionEvent)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508632)

<a id="sym-1507697"></a>

## FOpenGLDynamicRHI::RHIGenerateMips

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 142 · prototype

```
UE_API void FOpenGLDynamicRHI::RHIGenerateMips(FRHITexture * Texture)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508633)

<a id="sym-1507698"></a>

## FOpenGLDynamicRHI::RHIComputeMemorySize

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 143 · prototype

```
UE_API uint32 FOpenGLDynamicRHI::RHIComputeMemorySize(FRHITexture * TextureRHI)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508634)

<a id="sym-1507699"></a>

## FOpenGLDynamicRHI::RHILockTexture

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 145 · prototype

```
UE_API FRHILockTextureResult FOpenGLDynamicRHI::RHILockTexture(FRHICommandListImmediate & RHICmdList,const FRHILockTextureArgs & Arguments)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508652)

<a id="sym-1507700"></a>

## FOpenGLDynamicRHI::RHIUnlockTexture

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 146 · prototype

```
UE_API void FOpenGLDynamicRHI::RHIUnlockTexture(FRHICommandListImmediate & RHICmdList,const FRHILockTextureArgs & Arguments)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508654)

<a id="sym-1507701"></a>

## FOpenGLDynamicRHI::RHIUpdateTexture2D

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 148 · prototype

```
UE_API void FOpenGLDynamicRHI::RHIUpdateTexture2D(FRHICommandListBase & RHICmdList,FRHITexture * Texture,uint32 MipIndex,const struct FUpdateTextureRegion2D & UpdateRegion,uint32 SourcePitch,const uint8 * SourceData)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508635)

<a id="sym-1507702"></a>

## FOpenGLDynamicRHI::RHIUpdateTexture3D

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 149 · prototype

```
UE_API void FOpenGLDynamicRHI::RHIUpdateTexture3D(FRHICommandListBase & RHICmdList,FRHITexture * Texture,uint32 MipIndex,const struct FUpdateTextureRegion3D & UpdateRegion,uint32 SourceRowPitch,uint32 SourceDepthPitch,const uint8 * SourceData)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508637)

<a id="sym-1507703"></a>

## FOpenGLDynamicRHI::RHIBindDebugLabelName

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 150 · prototype

```
UE_API void FOpenGLDynamicRHI::RHIBindDebugLabelName(FRHICommandListBase & RHICmdList,FRHITexture * Texture,const TCHAR * Name)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508642)

<a id="sym-1507704"></a>

## FOpenGLDynamicRHI::RHIReadSurfaceData

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 151 · prototype

```
UE_API void FOpenGLDynamicRHI::RHIReadSurfaceData(FRHITexture * Texture,FIntRect Rect,TArray<FColor> & OutData,FReadSurfaceDataFlags InFlags)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508166)

<a id="sym-1507705"></a>

## FOpenGLDynamicRHI::RHIReadSurfaceData

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 152 · prototype

```
UE_API void FOpenGLDynamicRHI::RHIReadSurfaceData(FRHITexture * Texture,FIntRect Rect,TArray<FLinearColor> & OutData,FReadSurfaceDataFlags InFlags)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508168)

<a id="sym-1507706"></a>

## FOpenGLDynamicRHI::RHIMapStagingSurface

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 153 · prototype

```
UE_API void FOpenGLDynamicRHI::RHIMapStagingSurface(FRHITexture * Texture,FRHIGPUFence * Fence,void * & OutData,int32 & OutWidth,int32 & OutHeight,uint32 GPUIndex=0)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508174)

<a id="sym-1507707"></a>

## FOpenGLDynamicRHI::RHIUnmapStagingSurface

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 154 · prototype

```
UE_API void FOpenGLDynamicRHI::RHIUnmapStagingSurface(FRHITexture * Texture,uint32 GPUIndex=0)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508175)

<a id="sym-1507708"></a>

## FOpenGLDynamicRHI::RHIReadSurfaceFloatData

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 155 · prototype

```
UE_API void FOpenGLDynamicRHI::RHIReadSurfaceFloatData(FRHITexture * Texture,FIntRect Rect,TArray<FFloat16Color> & OutData,ECubeFace CubeFace,int32 ArrayIndex,int32 MipIndex)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508176)

<a id="sym-1507709"></a>

## FOpenGLDynamicRHI::RHIRead3DSurfaceFloatData

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 156 · prototype

```
UE_API void FOpenGLDynamicRHI::RHIRead3DSurfaceFloatData(FRHITexture * Texture,FIntRect Rect,FIntPoint ZMinMax,TArray<FFloat16Color> & OutData)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508178)

<a id="sym-1507710"></a>

## FOpenGLDynamicRHI::RHICreateRenderQuery

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 157 · prototype

```
UE_API FRenderQueryRHIRef FOpenGLDynamicRHI::RHICreateRenderQuery(ERenderQueryType QueryType)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508132)

<a id="sym-1507711"></a>

## FOpenGLDynamicRHI::RHIGetRenderQueryResult

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 158 · prototype

```
UE_API bool FOpenGLDynamicRHI::RHIGetRenderQueryResult(FRHIRenderQuery * RenderQuery,uint64 & OutResult,bool bWait,uint32 GPUIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508137)

<a id="sym-1507712"></a>

## FOpenGLDynamicRHI::RHIGetViewportBackBuffer

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 159 · prototype

```
UE_API FTextureRHIRef FOpenGLDynamicRHI::RHIGetViewportBackBuffer(FRHIViewport * Viewport)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508780)

<a id="sym-1507713"></a>

## FOpenGLDynamicRHI::RHIAliasTextureResources

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 160 · prototype

```
UE_API void FOpenGLDynamicRHI::RHIAliasTextureResources(FTextureRHIRef & DestTextureRHI,FTextureRHIRef & SrcTextureRHI)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508650)

<a id="sym-1507714"></a>

## FOpenGLDynamicRHI::RHICreateAliasedTexture

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 161 · prototype

```
UE_API FTextureRHIRef FOpenGLDynamicRHI::RHICreateAliasedTexture(FTextureRHIRef & SourceTexture)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508651)

<a id="sym-1507715"></a>

## FOpenGLDynamicRHI::RHIAcquireThreadOwnership

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 162 · prototype

```
UE_API void FOpenGLDynamicRHI::RHIAcquireThreadOwnership()
```

[Разбор связанной реализации](symbols-1508.md#sym-1507597)

<a id="sym-1507716"></a>

## FOpenGLDynamicRHI::RHIReleaseThreadOwnership

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 163 · prototype

```
UE_API void FOpenGLDynamicRHI::RHIReleaseThreadOwnership()
```

[Разбор связанной реализации](symbols-1508.md#sym-1507598)

<a id="sym-1507717"></a>

## FOpenGLDynamicRHI::RHICreateViewport

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 164 · prototype

```
UE_API FViewportRHIRef FOpenGLDynamicRHI::RHICreateViewport(void * WindowHandle,uint32 SizeX,uint32 SizeY,bool bIsFullscreen,EPixelFormat PixelFormat)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508775)

<a id="sym-1507718"></a>

## FOpenGLDynamicRHI::RHIResizeViewport

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 165 · prototype

```
UE_API void FOpenGLDynamicRHI::RHIResizeViewport(FRHIViewport * Viewport,uint32 SizeX,uint32 SizeY,bool bIsFullscreen,EPixelFormat PixelFormat)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508776)

<a id="sym-1507719"></a>

## FOpenGLDynamicRHI::RHITick

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 166 · prototype

```
UE_API void FOpenGLDynamicRHI::RHITick(float DeltaTime)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508777)

<a id="sym-1507720"></a>

## FOpenGLDynamicRHI::RHIBlockUntilGPUIdle

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 167 · prototype

```
UE_API void FOpenGLDynamicRHI::RHIBlockUntilGPUIdle()
```

[Разбор связанной реализации](symbols-1508.md#sym-1507553)

<a id="sym-1507721"></a>

## FOpenGLDynamicRHI::RHIGetAvailableResolutions

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 168 · prototype

```
UE_API bool FOpenGLDynamicRHI::RHIGetAvailableResolutions(FScreenResolutionArray & Resolutions,bool bIgnoreRefreshRate)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508773)

<a id="sym-1507722"></a>

## FOpenGLDynamicRHI::RHIGetSupportedResolution

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 169 · prototype

```
UE_API void FOpenGLDynamicRHI::RHIGetSupportedResolution(uint32 & Width,uint32 & Height)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508772)

<a id="sym-1507723"></a>

## FOpenGLDynamicRHI::RHIGetNativeDevice

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 170 · prototype

```
UE_API void * FOpenGLDynamicRHI::RHIGetNativeDevice()
```

[Разбор связанной реализации](symbols-1508.md#sym-1507599)

<a id="sym-1507724"></a>

## FOpenGLDynamicRHI::RHIGetDefaultContext

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 171 · prototype

```
UE_API class IRHICommandContext * FOpenGLDynamicRHI::RHIGetDefaultContext()
```

[Разбор связанной реализации](symbols-1508.md#sym-1507565)

<a id="sym-1507725"></a>

## FOpenGLDynamicRHI::RHIGetCommandContext

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 172 · prototype

```
UE_API IRHIComputeContext * FOpenGLDynamicRHI::RHIGetCommandContext(ERHIPipeline Pipeline)
```

[Разбор связанной реализации](symbols-1508.md#sym-1507566)

<a id="sym-1507726"></a>

## FOpenGLDynamicRHI::RHIFinalizeContexts

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 173 · prototype

```
UE_API FRHIFinalizeContextsResult FOpenGLDynamicRHI::RHIFinalizeContexts(FRHIFinalizeContextsArgs && Args)
```

[Разбор связанной реализации](symbols-1508.md#sym-1507567)

<a id="sym-1507727"></a>

## FOpenGLDynamicRHI::RHISubmitCommandLists

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 174 · prototype

```
UE_API void FOpenGLDynamicRHI::RHISubmitCommandLists(FRHISubmitCommandListsArgs && Args)
```

[Разбор связанной реализации](symbols-1508.md#sym-1507568)

<a id="sym-1507728"></a>

## FOpenGLDynamicRHI::RHIBeginRenderPass

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 176 · prototype

```
UE_API void FOpenGLDynamicRHI::RHIBeginRenderPass(const FRHIRenderPassInfo & InInfo,const TCHAR * InName)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508182)

<a id="sym-1507729"></a>

## FOpenGLDynamicRHI::RHIEndRenderPass

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 177 · prototype

```
UE_API void FOpenGLDynamicRHI::RHIEndRenderPass()
```

[Разбор связанной реализации](symbols-1509.md#sym-1508183)

<a id="sym-1507730"></a>

## FOpenGLDynamicRHI::RHINextSubpass

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 178 · prototype

```
UE_API void FOpenGLDynamicRHI::RHINextSubpass()
```

[Разбор связанной реализации](symbols-1509.md#sym-1508184)

<a id="sym-1507731"></a>

## FOpenGLDynamicRHI::RHIBeginTransitions

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 180 · prototype

```
UE_API void FOpenGLDynamicRHI::RHIBeginTransitions(TArrayView<const FRHITransition * > Transitions)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508185)

<a id="sym-1507732"></a>

## FOpenGLDynamicRHI::RHIEndTransitions

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 181 · prototype

```
UE_API void FOpenGLDynamicRHI::RHIEndTransitions(TArrayView<const FRHITransition * > Transitions)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508186)

<a id="sym-1507733"></a>

## FOpenGLDynamicRHI::RHISetComputeShader

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 183 · prototype

```
UE_API void FOpenGLDynamicRHI::RHISetComputeShader(FRHIComputeShader * ComputeShader)
```

[Разбор связанной реализации](symbols-1508.md#sym-1507558)

<a id="sym-1507734"></a>

## FOpenGLDynamicRHI::RHIDispatchComputeShader

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 184 · prototype

```
UE_API void FOpenGLDynamicRHI::RHIDispatchComputeShader(uint32 ThreadGroupCountX,uint32 ThreadGroupCountY,uint32 ThreadGroupCountZ)
```

[Разбор связанной реализации](symbols-1508.md#sym-1507560)

<a id="sym-1507735"></a>

## FOpenGLDynamicRHI::RHIDispatchIndirectComputeShader

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 185 · prototype

```
UE_API void FOpenGLDynamicRHI::RHIDispatchIndirectComputeShader(FRHIBuffer * ArgumentBuffer,uint32 ArgumentOffset)
```

[Разбор связанной реализации](symbols-1508.md#sym-1507561)

<a id="sym-1507736"></a>

## FOpenGLDynamicRHI::RHISetMultipleViewports

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 186 · prototype

```
UE_API void FOpenGLDynamicRHI::RHISetMultipleViewports(uint32 Count,const FViewportBounds * Data)
```

[Разбор связанной реализации](symbols-1508.md#sym-1507562)

<a id="sym-1507737"></a>

## FOpenGLDynamicRHI::RHIClearUAVFloat

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 187 · prototype

```
UE_API void FOpenGLDynamicRHI::RHIClearUAVFloat(FRHIUnorderedAccessView * UnorderedAccessViewRHI,const FVector4f & Values)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508682)

<a id="sym-1507738"></a>

## FOpenGLDynamicRHI::RHIClearUAVUint

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 188 · prototype

```
UE_API void FOpenGLDynamicRHI::RHIClearUAVUint(FRHIUnorderedAccessView * UnorderedAccessViewRHI,const FUintVector4 & Values)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508683)

<a id="sym-1507739"></a>

## FOpenGLDynamicRHI::RHIBeginRenderQuery_TopOfPipe

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 190 · prototype

```
UE_API void FOpenGLDynamicRHI::RHIBeginRenderQuery_TopOfPipe(FRHICommandListBase & RHICmdList,FRHIRenderQuery * RenderQuery)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508133)

<a id="sym-1507740"></a>

## FOpenGLDynamicRHI::RHIEndRenderQuery_TopOfPipe

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 191 · prototype

```
UE_API void FOpenGLDynamicRHI::RHIEndRenderQuery_TopOfPipe(FRHICommandListBase & RHICmdList,FRHIRenderQuery * RenderQuery)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508134)

<a id="sym-1507741"></a>

## FOpenGLDynamicRHI::RHIBeginRenderQuery

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 192 · prototype

```
UE_API void FOpenGLDynamicRHI::RHIBeginRenderQuery(FRHIRenderQuery * RenderQuery)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508135)

<a id="sym-1507742"></a>

## FOpenGLDynamicRHI::RHIEndRenderQuery

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 193 · prototype

```
UE_API void FOpenGLDynamicRHI::RHIEndRenderQuery(FRHIRenderQuery * RenderQuery)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508136)

<a id="sym-1507743"></a>

## FOpenGLDynamicRHI::RHIEndDrawingViewport

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 195 · prototype

```
UE_API void FOpenGLDynamicRHI::RHIEndDrawingViewport(FRHICommandListImmediate & RHICmdList,FRHIViewport * Viewport,const FRHIPresentArgs & PresentArgs)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508778)

<a id="sym-1507744"></a>

## FOpenGLDynamicRHI::RHIEndFrame

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 196 · prototype

```
UE_API void FOpenGLDynamicRHI::RHIEndFrame(const FRHIEndFrameArgs & Args)
```

[Разбор связанной реализации](symbols-1508.md#sym-1507574)

<a id="sym-1507745"></a>

## FOpenGLDynamicRHI::RHISetStreamSource

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 197 · prototype

```
UE_API void FOpenGLDynamicRHI::RHISetStreamSource(uint32 StreamIndex,FRHIBuffer * VertexBuffer,uint32 Offset)
```

[Разбор связанной реализации](symbols-1508.md#sym-1507485)

<a id="sym-1507746"></a>

## FOpenGLDynamicRHI::RHISetRasterizerState

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 198 · prototype

```
UE_API void FOpenGLDynamicRHI::RHISetRasterizerState(FRHIRasterizerState * NewState)
```

[Разбор связанной реализации](symbols-1508.md#sym-1507486)

<a id="sym-1507747"></a>

## FOpenGLDynamicRHI::RHISetViewport

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 199 · prototype

```
UE_API void FOpenGLDynamicRHI::RHISetViewport(float MinX,float MinY,float MinZ,float MaxX,float MaxY,float MaxZ)
```

[Разбор связанной реализации](symbols-1508.md#sym-1507489)

<a id="sym-1507748"></a>

## FOpenGLDynamicRHI::RHISetScissorRect

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 200 · prototype

```
UE_API void FOpenGLDynamicRHI::RHISetScissorRect(bool bEnable,uint32 MinX,uint32 MinY,uint32 MaxX,uint32 MaxY)
```

[Разбор связанной реализации](symbols-1508.md#sym-1507490)

<a id="sym-1507749"></a>

## FOpenGLDynamicRHI::RHISetBoundShaderState

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 201 · prototype

```
UE_API void FOpenGLDynamicRHI::RHISetBoundShaderState(FRHIBoundShaderState * BoundShaderState)
```

[Разбор связанной реализации](symbols-1508.md#sym-1507492)

<a id="sym-1507750"></a>

## FOpenGLDynamicRHI::RHISetStaticUniformBuffers

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 202 · prototype

```
UE_API void FOpenGLDynamicRHI::RHISetStaticUniformBuffers(const FUniformBufferStaticBindings & InUniformBuffers)
```

[Разбор связанной реализации](symbols-1508.md#sym-1507507)

<a id="sym-1507751"></a>

## FOpenGLDynamicRHI::RHISetStaticUniformBuffer

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 203 · prototype

```
UE_API void FOpenGLDynamicRHI::RHISetStaticUniformBuffer(FUniformBufferStaticSlot Slot,FRHIUniformBuffer * Buffer)
```

[Разбор связанной реализации](symbols-1508.md#sym-1507508)

<a id="sym-1507752"></a>

## FOpenGLDynamicRHI::RHISetUniformBufferDynamicOffset

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 204 · prototype

```
UE_API void FOpenGLDynamicRHI::RHISetUniformBufferDynamicOffset(FUniformBufferStaticSlot Slot,uint32 Offset)
```

[Разбор связанной реализации](symbols-1508.md#sym-1507509)

<a id="sym-1507753"></a>

## FOpenGLDynamicRHI::RHISetShaderParameters

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 205 · prototype

```
UE_API void FOpenGLDynamicRHI::RHISetShaderParameters(FRHIGraphicsShader * Shader,TConstArrayView<uint8> InParametersData,TConstArrayView<FRHIShaderParameter> InParameters,TConstArrayView<FRHIShaderParameterResource> InResourceParameters,TConstArrayView<FRHIShaderParameterResource> InBindlessParameters)
```

[Разбор связанной реализации](symbols-1508.md#sym-1507520)

<a id="sym-1507754"></a>

## FOpenGLDynamicRHI::RHISetShaderParameters

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 206 · prototype

```
UE_API void FOpenGLDynamicRHI::RHISetShaderParameters(FRHIComputeShader * Shader,TConstArrayView<uint8> InParametersData,TConstArrayView<FRHIShaderParameter> InParameters,TConstArrayView<FRHIShaderParameterResource> InResourceParameters,TConstArrayView<FRHIShaderParameterResource> InBindlessParameters)
```

[Разбор связанной реализации](symbols-1508.md#sym-1507521)

<a id="sym-1507755"></a>

## FOpenGLDynamicRHI::RHISetShaderUnbinds

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 207 · prototype

```
UE_API void FOpenGLDynamicRHI::RHISetShaderUnbinds(FRHIComputeShader * Shader,TConstArrayView<FRHIShaderParameterUnbind> InUnbinds)
```

[Разбор связанной реализации](symbols-1508.md#sym-1507523)

<a id="sym-1507756"></a>

## FOpenGLDynamicRHI::RHISetShaderUnbinds

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 208 · prototype

```
UE_API void FOpenGLDynamicRHI::RHISetShaderUnbinds(FRHIGraphicsShader * Shader,TConstArrayView<FRHIShaderParameterUnbind> InUnbinds)
```

[Разбор связанной реализации](symbols-1508.md#sym-1507524)

<a id="sym-1507757"></a>

## FOpenGLDynamicRHI::RHISetDepthStencilState

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 209 · prototype

```
UE_API void FOpenGLDynamicRHI::RHISetDepthStencilState(FRHIDepthStencilState * NewState,uint32 StencilRef)
```

[Разбор связанной реализации](symbols-1508.md#sym-1507525)

<a id="sym-1507758"></a>

## FOpenGLDynamicRHI::RHISetStencilRef

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 210 · prototype

```
UE_API void FOpenGLDynamicRHI::RHISetStencilRef(uint32 StencilRef)
```

[Разбор связанной реализации](symbols-1508.md#sym-1507526)

<a id="sym-1507759"></a>

## FOpenGLDynamicRHI::RHISetBlendState

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 211 · prototype

```
UE_API void FOpenGLDynamicRHI::RHISetBlendState(FRHIBlendState * NewState,const FLinearColor & BlendFactor)
```

[Разбор связанной реализации](symbols-1508.md#sym-1507529)

<a id="sym-1507760"></a>

## FOpenGLDynamicRHI::RHISetBlendFactor

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 212 · function

```
void FOpenGLDynamicRHI::RHISetBlendFactor(const FLinearColor & BlendFactor)
```

AST · строки 212–215

```
213 Пустое тело функции.
```

<a id="sym-1507761"></a>

## FOpenGLDynamicRHI::SetRenderTargets

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 217 · prototype

```
UE_API void FOpenGLDynamicRHI::SetRenderTargets(uint32 NumSimultaneousRenderTargets,const FRHIRenderTargetView * NewRenderTargets,const FRHIDepthRenderTargetView * NewDepthStencilTarget)
```

[Разбор связанной реализации](symbols-1508.md#sym-1507530)

<a id="sym-1507762"></a>

## FOpenGLDynamicRHI::SetRenderTargetsAndClear

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 218 · prototype

```
UE_API void FOpenGLDynamicRHI::SetRenderTargetsAndClear(const FRHISetRenderTargetsInfo & RenderTargetsInfo)
```

[Разбор связанной реализации](symbols-1508.md#sym-1507532)

<a id="sym-1507763"></a>

## FOpenGLDynamicRHI::RHIDrawPrimitive

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 220 · prototype

```
UE_API void FOpenGLDynamicRHI::RHIDrawPrimitive(uint32 BaseVertexIndex,uint32 NumPrimitives,uint32 NumInstances)
```

[Разбор связанной реализации](symbols-1508.md#sym-1507545)

<a id="sym-1507764"></a>

## FOpenGLDynamicRHI::RHIDrawPrimitiveIndirect

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 221 · prototype

```
UE_API void FOpenGLDynamicRHI::RHIDrawPrimitiveIndirect(FRHIBuffer * ArgumentBuffer,uint32 ArgumentOffset)
```

[Разбор связанной реализации](symbols-1508.md#sym-1507546)

<a id="sym-1507765"></a>

## FOpenGLDynamicRHI::RHIDrawIndexedPrimitive

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 222 · prototype

```
UE_API void FOpenGLDynamicRHI::RHIDrawIndexedPrimitive(FRHIBuffer * IndexBuffer,int32 BaseVertexIndex,uint32 FirstInstance,uint32 NumVertices,uint32 StartIndex,uint32 NumPrimitives,uint32 NumInstances)
```

[Разбор связанной реализации](symbols-1508.md#sym-1507547)

<a id="sym-1507766"></a>

## FOpenGLDynamicRHI::RHIDrawIndexedPrimitiveIndirect

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 223 · prototype

```
UE_API void FOpenGLDynamicRHI::RHIDrawIndexedPrimitiveIndirect(FRHIBuffer * IndexBuffer,FRHIBuffer * ArgumentBuffer,uint32 ArgumentOffset)
```

[Разбор связанной реализации](symbols-1508.md#sym-1507548)

<a id="sym-1507767"></a>

## FOpenGLDynamicRHI::RHIEnableDepthBoundsTest

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 224 · prototype

```
UE_API void FOpenGLDynamicRHI::RHIEnableDepthBoundsTest(bool bEnable)
```

[Разбор связанной реализации](symbols-1508.md#sym-1507563)

<a id="sym-1507768"></a>

## FOpenGLDynamicRHI::RHISetDepthBounds

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 225 · prototype

```
UE_API void FOpenGLDynamicRHI::RHISetDepthBounds(float MinDepth,float MaxDepth)
```

[Разбор связанной реализации](symbols-1508.md#sym-1507564)

<a id="sym-1507769"></a>

## FOpenGLDynamicRHI::RHIBeginBreadcrumbGPU

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 227 · prototype

```
UE_API void FOpenGLDynamicRHI::RHIBeginBreadcrumbGPU(FRHIBreadcrumbNode * Breadcrumb)
```

[Разбор связанной реализации](symbols-1508.md#sym-1507628)

<a id="sym-1507770"></a>

## FOpenGLDynamicRHI::RHIEndBreadcrumbGPU

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 228 · prototype

```
UE_API void FOpenGLDynamicRHI::RHIEndBreadcrumbGPU(FRHIBreadcrumbNode * Breadcrumb)
```

[Разбор связанной реализации](symbols-1508.md#sym-1507630)

<a id="sym-1507771"></a>

## FOpenGLDynamicRHI::DiscardRenderTargets

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 230 · prototype

```
void FOpenGLDynamicRHI::DiscardRenderTargets(bool Depth,bool Stencil,uint32 ColorBitMask)
```

[Разбор связанной реализации](symbols-1508.md#sym-1507531)

<a id="sym-1507772"></a>

## FOpenGLDynamicRHI::RHICopyTexture

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 233 · prototype

```
UE_API void FOpenGLDynamicRHI::RHICopyTexture(FRHITexture * SourceTexture,FRHITexture * DestTexture,const FRHICopyTextureInfo & CopyInfo)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508644)

Комментарий исходника

```
FIXME: Broken on Android for cubemaps
```

<a id="sym-1507773"></a>

## FOpenGLDynamicRHI::RHICopyBufferRegion

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 235 · prototype

```
UE_API void FOpenGLDynamicRHI::RHICopyBufferRegion(FRHIBuffer * DestBuffer,uint64 DstOffset,FRHIBuffer * SourceBuffer,uint64 SrcOffset,uint64 NumBytes)
```

[Разбор связанной реализации](symbols-1508.md#sym-1507468)

<a id="sym-1507774"></a>

## FOpenGLDynamicRHI::RHICopyToStagingBuffer

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 238 · prototype

```
UE_API void FOpenGLDynamicRHI::RHICopyToStagingBuffer(FRHIBuffer * SourceBufferRHI,FRHIStagingBuffer * DestinationStagingBufferRHI,uint32 InOffset,uint32 InNumBytes)
```

[Разбор связанной реализации](symbols-1508.md#sym-1507569)

Комментарий исходника

```
Inline copy
```

<a id="sym-1507775"></a>

## FOpenGLDynamicRHI::RHIWriteGPUFence_TopOfPipe

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 239 · prototype

```
UE_API void FOpenGLDynamicRHI::RHIWriteGPUFence_TopOfPipe(FRHICommandListBase & RHICmdList,FRHIGPUFence * FenceRHI)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508150)

<a id="sym-1507776"></a>

## FOpenGLDynamicRHI::RHIWriteGPUFence

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 240 · prototype

```
UE_API void FOpenGLDynamicRHI::RHIWriteGPUFence(FRHIGPUFence * FenceRHI)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508151)

<a id="sym-1507777"></a>

## FOpenGLDynamicRHI::RHILockStagingBuffer

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 241 · prototype

```
UE_API void * FOpenGLDynamicRHI::RHILockStagingBuffer(FRHIStagingBuffer * StagingBuffer,FRHIGPUFence * Fence,uint32 Offset,uint32 SizeRHI)
```

[Разбор связанной реализации](symbols-1508.md#sym-1507477)

<a id="sym-1507778"></a>

## FOpenGLDynamicRHI::RHIUnlockStagingBuffer

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 242 · prototype

```
UE_API void FOpenGLDynamicRHI::RHIUnlockStagingBuffer(FRHIStagingBuffer * StagingBuffer)
```

[Разбор связанной реализации](symbols-1508.md#sym-1507478)

<a id="sym-1507779"></a>

## FOpenGLDynamicRHI::LockStagingBuffer_RenderThread

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 243 · prototype

```
UE_API void * FOpenGLDynamicRHI::LockStagingBuffer_RenderThread(class FRHICommandListImmediate & RHICmdList,FRHIStagingBuffer * StagingBuffer,FRHIGPUFence * Fence,uint32 Offset,uint32 SizeRHI)
```

[Разбор связанной реализации](symbols-1508.md#sym-1507479)

<a id="sym-1507780"></a>

## FOpenGLDynamicRHI::UnlockStagingBuffer_RenderThread

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 244 · prototype

```
UE_API void FOpenGLDynamicRHI::UnlockStagingBuffer_RenderThread(class FRHICommandListImmediate & RHICmdList,FRHIStagingBuffer * StagingBuffer)
```

[Разбор связанной реализации](symbols-1508.md#sym-1507480)

<a id="sym-1507781"></a>

## FOpenGLDynamicRHI::RHIMapStagingSurface_RenderThread

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 245 · prototype

```
UE_API void FOpenGLDynamicRHI::RHIMapStagingSurface_RenderThread(class FRHICommandListImmediate & RHICmdList,FRHITexture * Texture,uint32 GPUIndex,FRHIGPUFence * Fence,void * & OutData,int32 & OutWidth,int32 & OutHeight)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508170)

<a id="sym-1507782"></a>

## FOpenGLDynamicRHI::RHIUnmapStagingSurface_RenderThread

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 246 · prototype

```
UE_API void FOpenGLDynamicRHI::RHIUnmapStagingSurface_RenderThread(class FRHICommandListImmediate & RHICmdList,FRHITexture * Texture,uint32 GPUIndex)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508172)

<a id="sym-1507783"></a>

## FOpenGLDynamicRHI::RHICreateStagingBuffer

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 248 · prototype

```
UE_API FStagingBufferRHIRef FOpenGLDynamicRHI::RHICreateStagingBuffer()
```

[Разбор связанной реализации](symbols-1508.md#sym-1507469)

<a id="sym-1507784"></a>

## FOpenGLDynamicRHI::RHICreateGPUFence

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 249 · prototype

```
UE_API FGPUFenceRHIRef FOpenGLDynamicRHI::RHICreateGPUFence(const FName & Name)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508152)

<a id="sym-1507785"></a>

## FOpenGLDynamicRHI::RHIGetMinimumAlignmentForBufferBackedSRV

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 251 · prototype

```
UE_API uint64 FOpenGLDynamicRHI::RHIGetMinimumAlignmentForBufferBackedSRV(EPixelFormat Format)
```

[Разбор связанной реализации](symbols-1508.md#sym-1507601)

<a id="sym-1507786"></a>

## FOpenGLDynamicRHI::RHIComputeStatePrecachePSOHash

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 254 · prototype

```
UE_API uint64 FOpenGLDynamicRHI::RHIComputeStatePrecachePSOHash(const FGraphicsPipelineStateInitializer & Initializer)
```

[Разбор связанной реализации](symbols-1508.md#sym-1507631)

Комментарий исходника

```
Compute the hash of the state components of the PSO initializer for PSO Precaching (only hash data relevant for the RHI specific PSO)
```

<a id="sym-1507787"></a>

## FOpenGLDynamicRHI::RHIComputePrecachePSOHash

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 257 · prototype

```
UE_API uint64 FOpenGLDynamicRHI::RHIComputePrecachePSOHash(const FGraphicsPipelineStateInitializer & Initializer)
```

[Разбор связанной реализации](symbols-1508.md#sym-1507632)

Комментарий исходника

```
Compute the hash of the PSO initializer for PSO Precaching (only hash data relevant for the RHI specific PSO)
```

<a id="sym-1507788"></a>

## FOpenGLDynamicRHI::RHIMatchPrecachePSOInitializers

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 260 · prototype

```
UE_API bool FOpenGLDynamicRHI::RHIMatchPrecachePSOInitializers(const FGraphicsPipelineStateInitializer & LHS,const FGraphicsPipelineStateInitializer & RHS)
```

[Разбор связанной реализации](symbols-1508.md#sym-1507633)

Комментарий исходника

```
Check if PSO Initializers are the same used during PSO Precaching (only compare data relevant for the RHI specific PSO)
```

<a id="sym-1507789"></a>

## FOpenGLDynamicRHI::Cleanup

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 262 · prototype

```
UE_API void FOpenGLDynamicRHI::Cleanup()
```

[Разбор связанной реализации](symbols-1508.md#sym-1507596)

<a id="sym-1507790"></a>

## FOpenGLDynamicRHI::PurgeFramebufferFromCaches

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 264 · prototype

```
UE_API void FOpenGLDynamicRHI::PurgeFramebufferFromCaches(GLuint Framebuffer)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508164)

<a id="sym-1507791"></a>

## FOpenGLDynamicRHI::OnBufferDeletion

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 265 · prototype

```
UE_API void FOpenGLDynamicRHI::OnBufferDeletion(GLenum Type,GLuint BufferResource)
```

[Разбор связанной реализации](symbols-1508.md#sym-1507535)

<a id="sym-1507792"></a>

## FOpenGLDynamicRHI::OnProgramDeletion

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 266 · prototype

```
UE_API void FOpenGLDynamicRHI::OnProgramDeletion(GLint ProgramResource)
```

[Разбор связанной реализации](symbols-1508.md#sym-1507534)

<a id="sym-1507793"></a>

## FOpenGLDynamicRHI::InvalidateTextureResourceInCache

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 267 · prototype

```
UE_API void FOpenGLDynamicRHI::InvalidateTextureResourceInCache(GLuint Resource)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508639)

<a id="sym-1507794"></a>

## FOpenGLDynamicRHI::InvalidateUAVResourceInCache

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 268 · prototype

```
UE_API void FOpenGLDynamicRHI::InvalidateUAVResourceInCache(GLuint Resource)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508641)

<a id="sym-1507795"></a>

## FOpenGLDynamicRHI::CachedSetupTextureStage

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 271 · function

```
void FOpenGLDynamicRHI::CachedSetupTextureStage(GLint TextureIndex,GLenum Target,GLuint Resource,GLint BaseMip,GLint NumMips)
```

AST · строки 271–286

```
273 Объявляет — FTextureStage& TextureState = ContextState.Textures[TextureIndex];
274 Объявляет — const bool bSameTarget = (TextureState.Target == Target);
275 Объявляет — const bool bSameResource = (TextureState.Resource == Resource);
276 Объявляет — const bool bSameMipLimits = TextureState.LimitMip == BaseMip && TextureState.NumMips == NumMips;
279 Если (bSameTarget && bSameResource && (Target == GL_NONE || bSameMipLimits))
282   Завершает вызов без значения
285 Вызывает CachedSetupTextureStageInner(TextureIndex, Target, Resource, BaseMip, NumMips)
```

<a id="sym-1507796"></a>

## FOpenGLDynamicRHI::CachedSetupTextureStageInner

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 288 · prototype

```
UE_API void FOpenGLDynamicRHI::CachedSetupTextureStageInner(GLint TextureIndex,GLenum Target,GLuint Resource,GLint BaseMip,GLint NumMips)
```

[Разбор связанной реализации](symbols-1508.md#sym-1507495)

<a id="sym-1507797"></a>

## FOpenGLDynamicRHI::CachedSetupUAVStage

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 289 · prototype

```
UE_API void FOpenGLDynamicRHI::CachedSetupUAVStage(GLint UAVIndex,GLenum Format,GLuint Resource,bool bLayered,GLint Layer,GLenum Access,GLint Level)
```

[Разбор связанной реализации](symbols-1508.md#sym-1507505)

<a id="sym-1507798"></a>

## FOpenGLDynamicRHI::UpdateSRV

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 290 · prototype

```
UE_API void FOpenGLDynamicRHI::UpdateSRV(FOpenGLShaderResourceView * SRV)
```

[Разбор связанной реализации](symbols-1508.md#sym-1507506)

<a id="sym-1507799"></a>

## FOpenGLDynamicRHI::CachedBindUniformBuffer

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 292 · function

```
void FOpenGLDynamicRHI::CachedBindUniformBuffer(GLuint Buffer)
```

AST · строки 292–302

```
294 Вызывает check(FOpenGL::SupportsUniformBuffers())
296 Вызывает VERIFY_GL_SCOPE()
297 Если (ContextState.UniformBufferBound != Buffer)
299   Вызывает glBindBuffer(GL_UNIFORM_BUFFER, Buffer)
300   Записывает в ContextState.UniformBufferBound значение Buffer
```

<a id="sym-1507800"></a>

## FOpenGLDynamicRHI::CachedBindBuffer

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 304 · function

```
void FOpenGLDynamicRHI::CachedBindBuffer(GLenum Type,GLuint Buffer)
```

AST · строки 304–345

```
306 Вызывает VERIFY_GL_SCOPE()
307 Выбор ветви — switch (Type)
309   Ветка GL_ARRAY_BUFFER
310     Если (ContextState.ArrayBufferBound != Buffer)
312       Вызывает glBindBuffer(GL_ARRAY_BUFFER, Buffer)
313       Записывает в ContextState.ArrayBufferBound значение Buffer
315     Выходит из ближайшего цикла или switch — break;
317   Ветка GL_ELEMENT_ARRAY_BUFFER
318     Если (ContextState.ElementArrayBufferBound != Buffer)
320       Вызывает glBindBuffer(GL_ELEMENT_ARRAY_BUFFER, Buffer)
321       Записывает в ContextState.ElementArrayBufferBound значение Buffer
323     Выходит из ближайшего цикла или switch — break;
325   Ветка GL_SHADER_STORAGE_BUFFER
326     Если (ContextState.StorageBufferBound != Buffer)
328       Вызывает glBindBuffer(GL_SHADER_STORAGE_BUFFER, Buffer)
329       Записывает в ContextState.StorageBufferBound значение Buffer
331     Выходит из ближайшего цикла или switch — break;
333   Ветка GL_PIXEL_UNPACK_BUFFER
334     Если (ContextState.PixelUnpackBufferBound != Buffer)
336       Вызывает glBindBuffer(GL_PIXEL_UNPACK_BUFFER, Buffer)
337       Записывает в ContextState.PixelUnpackBufferBound значение Buffer
339     Выходит из ближайшего цикла или switch — break;
341   Ветка default
342     Вызывает checkNoEntry()
343     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1507801"></a>

## FOpenGLDynamicRHI::GetPointSamplerState

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 347 · function

```
FOpenGLSamplerState * FOpenGLDynamicRHI::GetPointSamplerState() const
```

AST · строки 347–347

```
347 Возвращает (FOpenGLSamplerState*)PointSamplerState.GetReference()
```

<a id="sym-1507802"></a>

## FOpenGLDynamicRHI::InitializeGLTexture

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 349 · prototype

```
UE_API void FOpenGLDynamicRHI::InitializeGLTexture(FOpenGLTexture * Texture,const void * BulkDataPtr,uint64 BulkDataSize)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508610)

<a id="sym-1507803"></a>

## FOpenGLDynamicRHI::SetCustomPresent

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 351 · prototype

```
UE_API void FOpenGLDynamicRHI::SetCustomPresent(class FRHICustomPresent * InCustomPresent)
```

[Разбор связанной реализации](symbols-1508.md#sym-1507600)

<a id="sym-1507804"></a>

## FOpenGLDynamicRHI::FTextureLockTracker::FLockParams::FLockParams

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 374 · function

```
FOpenGLDynamicRHI::FTextureLockTracker::FLockParams::FLockParams(void * InRHIBuffer,void * InBuffer,uint32 InArrayIndex,uint32 InMipIndex,uint32 InStride,uint32 InBufferSize,EResourceLockMode InLockMode)
```

Границы Ctags · строки 374–383

```
382 Пустое тело функции.
```

<a id="sym-1507805"></a>

## FOpenGLDynamicRHI::FTextureLockTracker::FTextureLockTracker

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 387 · function

```
FOpenGLDynamicRHI::FTextureLockTracker::FTextureLockTracker()
```

AST · строки 387–388

```
388 Пустое тело функции.
```

<a id="sym-1507806"></a>

## FOpenGLDynamicRHI::FTextureLockTracker::Lock

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 390 · function

```
void FOpenGLDynamicRHI::FTextureLockTracker::Lock(void * RHIBuffer,void * Buffer,uint32 ArrayIndex,uint32 MipIndex,uint32 Stride,uint32 SizeRHI,EResourceLockMode LockMode)
```

AST · строки 390–399

```
393 Перебор — for (auto& Parms : OutstandingLocks)
395   Вызывает check(Parms.RHIBuffer != RHIBuffer || Parms.MipIndex != MipIndex || Parms.ArrayIndex != ArrayIndex)
398 Вызывает OutstandingLocks.Add(FLockParams(RHIBuffer, Buffer, ArrayIndex, MipIndex, Stride, SizeRHI, LockMode))
```

<a id="sym-1507807"></a>

## FOpenGLDynamicRHI::FTextureLockTracker::Unlock

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 401 · function

```
FLockParams FOpenGLDynamicRHI::FTextureLockTracker::Unlock(void * RHIBuffer,uint32 ArrayIndex,uint32 MipIndex)
```

AST · строки 401–415

```
403 Цикл — for (int32 Index = 0; Index < OutstandingLocks.Num(); Index++)
405   Объявляет — FLockParams& CurrentLock = OutstandingLocks[Index];
406   Если (CurrentLock.RHIBuffer == RHIBuffer && CurrentLock.MipIndex == MipIndex && CurrentLock.ArrayIndex == ArrayIndex)
408     Объявляет — FLockParams Result = OutstandingLocks[Index];
409     Вызывает OutstandingLocks.RemoveAtSwap(Index, EAllowShrinking::No)
410     Возвращает Result
413 Вызывает check(!"Mismatched RHI buffer locks.")
414 Возвращает FLockParams(nullptr, nullptr, 0, 0, 0, 0, RLM_WriteOnly)
```

<a id="sym-1507808"></a>

## FOpenGLDynamicRHI::RHICreateSamplerState

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 418 · prototype

```
UE_API FSamplerStateRHIRef FOpenGLDynamicRHI::RHICreateSamplerState(const FSamplerStateInitializerRHI & Initializer)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508558)

<a id="sym-1507809"></a>

## FOpenGLDynamicRHI::RHICreateGraphicsPipelineState

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 420 · function

```
FGraphicsPipelineStateRHIRef FOpenGLDynamicRHI::RHICreateGraphicsPipelineState(const FGraphicsPipelineStateInitializer & Initializer)
```

AST · строки 420–425

```
422 Вызывает PrepareGFXBoundShaderState(Initializer)
424 Возвращает new FRHIGraphicsPipelineStateFallBack(Initializer)
```

<a id="sym-1507810"></a>

## FOpenGLDynamicRHI::RHISetGraphicsPipelineState

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 427 · prototype

```
UE_API void FOpenGLDynamicRHI::RHISetGraphicsPipelineState(FRHIGraphicsPipelineState * GraphicsState,uint32 StencilRef,bool bApplyAdditionalState)
```

[Разбор связанной реализации](symbols-1508.md#sym-1507557)

<a id="sym-1507811"></a>

## FOpenGLDynamicRHI::RHICreateBoundShaderState

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 429 · function

```
FBoundShaderStateRHIRef FOpenGLDynamicRHI::RHICreateBoundShaderState(FRHIVertexDeclaration * VertexDeclarationRHI,FRHIVertexShader * VertexShaderRHI,FRHIPixelShader * PixelShaderRHI,FRHIGeometryShader * GeometryShaderRHI)
```

AST · строки 429–438

```
436 Вызывает checkNoEntry()
437 Возвращает nullptr
```

<a id="sym-1507812"></a>

## FOpenGLDynamicRHI::LinkComputeProgram

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 440 · prototype

```
UE_API void FOpenGLDynamicRHI::LinkComputeProgram(FRHIComputeShader * ComputeShaderRHI)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508502)

<a id="sym-1507813"></a>

## FOpenGLDynamicRHI::RHIPostExternalCommandsReset

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 443 · prototype

```
UE_API void FOpenGLDynamicRHI::RHIPostExternalCommandsReset()
```

[Разбор связанной реализации](symbols-1508.md#sym-1507570)

<a id="sym-1507814"></a>

## FOpenGLDynamicRHI::GetOpenGLFramebuffer

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 445 · prototype

```
UE_API GLuint FOpenGLDynamicRHI::GetOpenGLFramebuffer(uint32 NumSimultaneousRenderTargets,FOpenGLTexture ** RenderTargets,const uint32 * ArrayIndices,const uint32 * MipmapLevels,FOpenGLTexture * DepthStencilTarget)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508161)

<a id="sym-1507815"></a>

## FOpenGLDynamicRHI::GetOpenGLFramebuffer

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 446 · prototype

```
UE_API GLuint FOpenGLDynamicRHI::GetOpenGLFramebuffer(uint32 NumSimultaneousRenderTargets,FOpenGLTexture ** RenderTargets,const uint32 * ArrayIndices,const uint32 * MipmapLevels,FOpenGLTexture * DepthStencilTarget,FExclusiveDepthStencil DepthStencilAccess,int32 NumRenderingSamples)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508162)

<a id="sym-1507816"></a>

## FOpenGLDynamicRHI::ResolveTexture

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 448 · prototype

```
UE_API void FOpenGLDynamicRHI::ResolveTexture(FOpenGLTexture * Texture,uint32 MipIndex,uint32 ArrayIndex)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508615)

<a id="sym-1507817"></a>

## FOpenGLDynamicRHI::GetViewportContainer

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 451 · prototype

```
FGLViewportContainer FOpenGLDynamicRHI::GetViewportContainer()
```

[Разбор связанной реализации](symbols-1508.md#sym-1507634)

<a id="sym-1507818"></a>

## FOpenGLDynamicRHI::FGLViewportContainer::FGLViewportContainer

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 461 · function

```
FOpenGLDynamicRHI::FGLViewportContainer::FGLViewportContainer(TArray<FOpenGLViewport * > & ViewportsIn)
```

AST · строки 461–463

```
461 Инициализирует — : ScopeLock(ViewportMutex), Viewports(ViewportsIn)
462 Пустое тело функции.
```

<a id="sym-1507819"></a>

## FOpenGLDynamicRHI::FGLViewportContainer::~FGLViewportContainer

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 466 · function

```
FOpenGLDynamicRHI::FGLViewportContainer::~FGLViewportContainer()
```

AST · строки 466–468

```
467 Пустое тело функции.
```

<a id="sym-1507820"></a>

## FOpenGLDynamicRHI::FGLViewportContainer::Get

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 470 · function

```
TArray<FOpenGLViewport * > & FOpenGLDynamicRHI::FGLViewportContainer::Get()
```

Границы Ctags · строки 470–473

```
472 Возвращает Viewports
```

<a id="sym-1507821"></a>

## FOpenGLDynamicRHI::RHICreateBoundShaderState_Internal

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 477 · prototype

```
UE_API FBoundShaderStateRHIRef FOpenGLDynamicRHI::RHICreateBoundShaderState_Internal(FRHIVertexDeclaration * VertexDeclaration,FRHIVertexShader * VertexShader,FRHIPixelShader * PixelShader,FRHIGeometryShader * GeometryShader,bool FromPSOFileCache)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508510)

<a id="sym-1507822"></a>

## FOpenGLDynamicRHI::PrepareGFXBoundShaderState

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 479 · prototype

```
UE_API void FOpenGLDynamicRHI::PrepareGFXBoundShaderState(const FGraphicsPipelineStateInitializer & Initializer)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508509)

<a id="sym-1507823"></a>

## FOpenGLDynamicRHI::EndFrameTick

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 482 · prototype

```
UE_API void FOpenGLDynamicRHI::EndFrameTick()
```

[Разбор связанной реализации](symbols-1509.md#sym-1508538)

Комментарий исходника

```
called once per frame, used for resource processing
```

<a id="sym-1507824"></a>

## FOpenGLDynamicRHI::ApplyStaticUniformBuffers

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 500 · prototype

```
void FOpenGLDynamicRHI::ApplyStaticUniformBuffers(TRHIShader * Shader)
```

[Разбор связанной реализации](symbols-1508.md#sym-1507555)

<a id="sym-1507825"></a>

## FOpenGLDynamicRHI::FlushProfilerStats

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 514 · function

```
void FOpenGLDynamicRHI::FlushProfilerStats()
```

AST · строки 514–522

```
517 Если (Profiler.bEnabled && StatEvent)
519   Записывает в Profiler.EmplaceEvent<UE::RHI::GPUProfiler::FEvent::FStats>() значение StatEvent
520   Записывает в StatEvent значение {}
```

<a id="sym-1507826"></a>

## FOpenGLDynamicRHI::InitializeStateResources

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 527 · prototype

```
UE_API void FOpenGLDynamicRHI::InitializeStateResources()
```

[Разбор связанной реализации](symbols-1508.md#sym-1507635)

<a id="sym-1507827"></a>

## FOpenGLDynamicRHI::SetupVertexArrays

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 529 · prototype

```
UE_API void FOpenGLDynamicRHI::SetupVertexArrays(uint32 BaseVertexIndex,FOpenGLStream * Streams,uint32 NumStreams,uint32 MaxVertices)
```

[Разбор связанной реализации](symbols-1508.md#sym-1507533)

<a id="sym-1507828"></a>

## FOpenGLDynamicRHI::SetupDraw

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 531 · prototype

```
UE_API void FOpenGLDynamicRHI::SetupDraw(FOpenGLBuffer * IndexBuffer,uint32 BaseVertexIndex,uint32 MaxVertices)
```

[Разбор связанной реализации](symbols-1508.md#sym-1507549)

<a id="sym-1507829"></a>

## FOpenGLDynamicRHI::SetupDispatch

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 532 · prototype

```
UE_API void FOpenGLDynamicRHI::SetupDispatch()
```

[Разбор связанной реализации](symbols-1508.md#sym-1507559)

<a id="sym-1507830"></a>

## FOpenGLDynamicRHI::BindPendingFramebuffer

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 535 · prototype

```
UE_API void FOpenGLDynamicRHI::BindPendingFramebuffer()
```

[Разбор связанной реализации](symbols-1509.md#sym-1508180)

Комментарий исходника

```
needs to be called before each draw call
```

<a id="sym-1507831"></a>

## FOpenGLDynamicRHI::BindPendingShaderState

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 536 · prototype

```
UE_API void FOpenGLDynamicRHI::BindPendingShaderState()
```

[Разбор связанной реализации](symbols-1509.md#sym-1508512)

<a id="sym-1507832"></a>

## FOpenGLDynamicRHI::BindPendingComputeShaderState

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 537 · prototype

```
UE_API void FOpenGLDynamicRHI::BindPendingComputeShaderState(FOpenGLComputeShader * ComputeShader)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508527)

<a id="sym-1507833"></a>

## FOpenGLDynamicRHI::UpdateRasterizerStateInOpenGLContext

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 538 · prototype

```
UE_API void FOpenGLDynamicRHI::UpdateRasterizerStateInOpenGLContext()
```

[Разбор связанной реализации](symbols-1508.md#sym-1507487)

<a id="sym-1507834"></a>

## FOpenGLDynamicRHI::UpdateDepthStencilStateInOpenGLContext

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 539 · prototype

```
UE_API void FOpenGLDynamicRHI::UpdateDepthStencilStateInOpenGLContext()
```

[Разбор связанной реализации](symbols-1508.md#sym-1507527)

<a id="sym-1507835"></a>

## FOpenGLDynamicRHI::UpdateScissorRectInOpenGLContext

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 540 · prototype

```
UE_API void FOpenGLDynamicRHI::UpdateScissorRectInOpenGLContext()
```

[Разбор связанной реализации](symbols-1508.md#sym-1507491)

<a id="sym-1507836"></a>

## FOpenGLDynamicRHI::UpdateViewportInOpenGLContext

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 541 · prototype

```
UE_API void FOpenGLDynamicRHI::UpdateViewportInOpenGLContext()
```

[Разбор связанной реализации](symbols-1508.md#sym-1507488)

<a id="sym-1507837"></a>

## FOpenGLDynamicRHI::SetResourcesFromTables

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 543 · prototype

```
void FOpenGLDynamicRHI::SetResourcesFromTables(ShaderType * Shader)
```

[Разбор связанной реализации](symbols-1508.md#sym-1507538)

<a id="sym-1507838"></a>

## FOpenGLDynamicRHI::CommitGraphicsResourceTables

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 544 · function

```
void FOpenGLDynamicRHI::CommitGraphicsResourceTables()
```

AST · строки 544–550

```
546 Если (PendingState.bAnyDirtyGraphicsUniformBuffers)
548   Вызывает CommitGraphicsResourceTablesInner()
```

<a id="sym-1507839"></a>

## FOpenGLDynamicRHI::CommitGraphicsResourceTablesInner

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 551 · prototype

```
UE_API void FOpenGLDynamicRHI::CommitGraphicsResourceTablesInner()
```

[Разбор связанной реализации](symbols-1508.md#sym-1507539)

<a id="sym-1507840"></a>

## FOpenGLDynamicRHI::CommitComputeResourceTables

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 552 · prototype

```
UE_API void FOpenGLDynamicRHI::CommitComputeResourceTables(FOpenGLComputeShader * ComputeShader)
```

[Разбор связанной реализации](symbols-1508.md#sym-1507540)

<a id="sym-1507841"></a>

## FOpenGLDynamicRHI::CommitNonComputeShaderConstants

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 553 · prototype

```
UE_API void FOpenGLDynamicRHI::CommitNonComputeShaderConstants()
```

[Разбор связанной реализации](symbols-1508.md#sym-1507536)

<a id="sym-1507842"></a>

## FOpenGLDynamicRHI::CommitComputeShaderConstants

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 554 · prototype

```
UE_API void FOpenGLDynamicRHI::CommitComputeShaderConstants(FOpenGLComputeShader * ComputeShader)
```

[Разбор связанной реализации](symbols-1508.md#sym-1507537)

<a id="sym-1507843"></a>

## FOpenGLDynamicRHI::SetPendingBlendStateForActiveRenderTargets

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 555 · prototype

```
UE_API void FOpenGLDynamicRHI::SetPendingBlendStateForActiveRenderTargets()
```

[Разбор связанной реализации](symbols-1508.md#sym-1507528)

<a id="sym-1507844"></a>

## FOpenGLDynamicRHI::SetupTexturesForDraw

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 558 · prototype

```
void FOpenGLDynamicRHI::SetupTexturesForDraw(const StateType & ShaderState,int32 MaxTexturesNeeded)
```

[Разбор связанной реализации](symbols-1508.md#sym-1507497)

<a id="sym-1507845"></a>

## FOpenGLDynamicRHI::SetupTexturesForDraw

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 559 · prototype

```
UE_API void FOpenGLDynamicRHI::SetupTexturesForDraw()
```

[Разбор связанной реализации](symbols-1508.md#sym-1507498)

<a id="sym-1507846"></a>

## FOpenGLDynamicRHI::SetupUAVsForDraw

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 561 · prototype

```
UE_API void FOpenGLDynamicRHI::SetupUAVsForDraw()
```

[Разбор связанной реализации](symbols-1508.md#sym-1507501)

<a id="sym-1507847"></a>

## FOpenGLDynamicRHI::SetupUAVsForCompute

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 562 · prototype

```
UE_API void FOpenGLDynamicRHI::SetupUAVsForCompute(const FOpenGLComputeShader * ComputeShader)
```

[Разбор связанной реализации](symbols-1508.md#sym-1507502)

<a id="sym-1507848"></a>

## FOpenGLDynamicRHI::SetupUAVsForProgram

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 563 · prototype

```
UE_API void FOpenGLDynamicRHI::SetupUAVsForProgram(const TBitArray<> & NeededBits,int32 MaxUAVUnitUsed)
```

[Разбор связанной реализации](symbols-1508.md#sym-1507503)

<a id="sym-1507849"></a>

## FOpenGLDynamicRHI::RHIClearMRT

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 565 · prototype

```
UE_API void FOpenGLDynamicRHI::RHIClearMRT(const bool * bClearColorArray,int32 NumClearColors,const FLinearColor * ColorArray,bool bClearDepth,float Depth,bool bClearStencil,uint32 Stencil)
```

[Разбор связанной реализации](symbols-1508.md#sym-1507552)

<a id="sym-1507850"></a>

## FOpenGLDynamicRHI::InternalSetShaderTexture

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 569 · prototype

```
UE_API void FOpenGLDynamicRHI::InternalSetShaderTexture(FOpenGLTexture * Texture,FOpenGLShaderResourceView * SRV,GLint TextureIndex,GLenum Target,GLuint Resource,int NumMips,int LimitMip)
```

[Разбор связанной реализации](symbols-1508.md#sym-1507493)

Комментарий исходника

```
Remember what RHI user wants set on a specific OpenGL texture stage, translating from Stage and TextureIndex for stage pair.
```

<a id="sym-1507851"></a>

## FOpenGLDynamicRHI::InternalSetShaderImageUAV

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 570 · prototype

```
UE_API void FOpenGLDynamicRHI::InternalSetShaderImageUAV(GLint UAVIndex,GLenum Format,GLuint Resource,bool bLayered,GLint Layer,GLenum Access,GLint Level)
```

[Разбор связанной реализации](symbols-1508.md#sym-1507499)

<a id="sym-1507852"></a>

## FOpenGLDynamicRHI::InternalSetShaderBufferUAV

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 571 · prototype

```
UE_API void FOpenGLDynamicRHI::InternalSetShaderBufferUAV(GLint UAVIndex,GLuint Resource)
```

[Разбор связанной реализации](symbols-1508.md#sym-1507500)

<a id="sym-1507853"></a>

## FOpenGLDynamicRHI::InternalSetSamplerStates

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 572 · prototype

```
UE_API void FOpenGLDynamicRHI::InternalSetSamplerStates(GLint TextureIndex,FOpenGLSamplerState * SamplerState)
```

[Разбор связанной реализации](symbols-1508.md#sym-1507494)

<a id="sym-1507854"></a>

## FOpenGLDynamicRHI::InitializeGLTextureInternal

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 573 · prototype

```
UE_API void FOpenGLDynamicRHI::InitializeGLTextureInternal(FOpenGLTexture * Texture,void const * BulkDataPtr,uint64 BulkDataSize)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508611)

<a id="sym-1507855"></a>

## FOpenGLDynamicRHI::ClearCachedAttributeState

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 575 · prototype

```
UE_API void FOpenGLDynamicRHI::ClearCachedAttributeState(int32 PositionAttrib,int32 TexCoordsAttrib)
```

[Разбор связанной реализации](symbols-1508.md#sym-1507576)

<a id="sym-1507856"></a>

## FOpenGLDynamicRHI::ApplyTextureStage

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 579 · prototype

```
UE_API void FOpenGLDynamicRHI::ApplyTextureStage(GLint TextureIndex,const FTextureStage & TextureStage,FOpenGLSamplerState * SamplerState)
```

[Разбор связанной реализации](symbols-1508.md#sym-1507496)

<a id="sym-1507857"></a>

## FOpenGLDynamicRHI::ReadSurfaceDataRaw

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 581 · prototype

```
UE_API void FOpenGLDynamicRHI::ReadSurfaceDataRaw(FRHITexture * TextureRHI,FIntRect Rect,TArray<uint8> & OutData,FReadSurfaceDataFlags InFlags)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508165)

<a id="sym-1507858"></a>

## FOpenGLDynamicRHI::BindUniformBufferBase

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 583 · prototype

```
UE_API void FOpenGLDynamicRHI::BindUniformBufferBase(int32 NumUniformBuffers,FRHIUniformBuffer ** BoundUniformBuffers,uint32 * DynamicOffsets,uint32 FirstUniformBuffer,bool ForceUpdate)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508433)

<a id="sym-1507859"></a>

## FOpenGLDynamicRHI::ClearCurrentFramebufferWithCurrentScissor

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 585 · prototype

```
UE_API void FOpenGLDynamicRHI::ClearCurrentFramebufferWithCurrentScissor(int8 ClearType,int32 NumClearColors,const bool * bClearColorArray,const FLinearColor * ClearColorArray,float Depth,uint32 Stencil)
```

[Разбор связанной реализации](symbols-1508.md#sym-1507551)

<a id="sym-1507860"></a>

## FOpenGLDynamicRHI::FOpenGLFenceKick::FOpenGLFenceKick

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 592 · function

```
FOpenGLDynamicRHI::FOpenGLFenceKick::FOpenGLFenceKick(FOpenGLDynamicRHI * RHI)
```

AST · строки 592–594

```
593 Инициализирует — : RHI(*RHI)
594 Пустое тело функции.
```

<a id="sym-1507861"></a>

## FOpenGLDynamicRHI::FOpenGLFenceKick::~FOpenGLFenceKick

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 595 · prototype

```
FOpenGLDynamicRHI::FOpenGLFenceKick::~FOpenGLFenceKick()
```

[Разбор связанной реализации](symbols-1508.md#sym-1507541)

<a id="sym-1507862"></a>

## FOpenGLDynamicRHI::FOpenGLFenceKick::OnDrawCall

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 597 · prototype

```
void FOpenGLDynamicRHI::FOpenGLFenceKick::OnDrawCall()
```

[Разбор связанной реализации](symbols-1508.md#sym-1507542)

<a id="sym-1507863"></a>

## FOpenGLDynamicRHI::FOpenGLFenceKick::Reset

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 598 · prototype

```
void FOpenGLDynamicRHI::FOpenGLFenceKick::Reset()
```

[Разбор связанной реализации](symbols-1508.md#sym-1507543)

<a id="sym-1507864"></a>

## FOpenGLDynamicRHI::FOpenGLFenceKick::InsertKick

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 601 · prototype

```
void FOpenGLDynamicRHI::FOpenGLFenceKick::InsertKick()
```

[Разбор связанной реализации](symbols-1508.md#sym-1507544)

<a id="sym-1507865"></a>

## FOpenGLDynamicRHIModule::SupportsDynamicReloading

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 619 · function

```
bool FOpenGLDynamicRHIModule::SupportsDynamicReloading()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 619–619

```
619 Возвращает false
```

<a id="sym-1507866"></a>

## FOpenGLDynamicRHIModule::IsSupported

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 622 · prototype

```
bool FOpenGLDynamicRHIModule::IsSupported()
```

[Разбор связанной реализации](symbols-1508.md#sym-1507602)

Комментарий исходника

```
IDynamicRHIModule
```

<a id="sym-1507867"></a>

## FOpenGLDynamicRHIModule::CreateRHI

Source/Runtime/OpenGLDrv/Private/OpenGLDrv.h, строка 624 · prototype

```
FDynamicRHI * FOpenGLDynamicRHIModule::CreateRHI(ERHIFeatureLevel::Type RequestedFeatureLevel=ERHIFeatureLevel::Num)
```

[Разбор связанной реализации](symbols-1508.md#sym-1507590)

<a id="sym-1507868"></a>

## PlatformInitOpenGL

Source/Runtime/OpenGLDrv/Private/OpenGLDrvPrivate.h, строка 130 · prototype

```
bool PlatformInitOpenGL()
```

Комментарий исходника

```
Initialize OpenGL on this platform. This must be called once before device
contexts can be created.
@returns true if initialization was successful.
```

<a id="sym-1507869"></a>

## PlatformGlGetError

Source/Runtime/OpenGLDrv/Private/OpenGLDrvPrivate.h, строка 136 · prototype

```
int32 PlatformGlGetError()
```

Комментарий исходника

```
Just a glGetError() call. Added to make it possible to compile GL_VERIFY macros in
other projects than OpenGLDrv.
```

<a id="sym-1507870"></a>

## PlatformOpenGLThreadHasRenderingContext

Source/Runtime/OpenGLDrv/Private/OpenGLDrvPrivate.h, строка 141 · prototype

```
bool PlatformOpenGLThreadHasRenderingContext()
```

Комментарий исходника

```
Returns true when the calling thread owns the OpenGL rendering context.
```

<a id="sym-1507871"></a>

## PlatformCreateOpenGLDevice

Source/Runtime/OpenGLDrv/Private/OpenGLDrvPrivate.h, строка 151 · prototype

```
FPlatformOpenGLDevice * PlatformCreateOpenGLDevice()
```

Комментарий исходника

```
Create the OpenGL device, encompassing all data needed to handle set of OpenGL contexts
for a single OpenGL RHI. This contains shared context (to be used for resource loading),
rendering context (to be used for rendering), and viewport contexts (to be used for
blitting for various platform-specific viewports). On different platforms implementation
details differ, by a lot.
This should be called when creating the OpenGL RHI.
```

<a id="sym-1507872"></a>

## PlatformCanEnableGPUCapture

Source/Runtime/OpenGLDrv/Private/OpenGLDrvPrivate.h, строка 156 · prototype

```
bool PlatformCanEnableGPUCapture()
```

Комментарий исходника

```
Returns true if the platform supports a GPU capture tool (eg RenderDoc)
```

<a id="sym-1507873"></a>

## PlatformDestroyOpenGLDevice

Source/Runtime/OpenGLDrv/Private/OpenGLDrvPrivate.h, строка 161 · prototype

```
void PlatformDestroyOpenGLDevice(FPlatformOpenGLDevice * Device)
```

Комментарий исходника

```
Destroy the OpenGL device for single OpenGL RHI. This should happen when destroying the RHI.
```

<a id="sym-1507874"></a>

## PlatformCreateOpenGLContext

Source/Runtime/OpenGLDrv/Private/OpenGLDrvPrivate.h, строка 167 · prototype

```
FPlatformOpenGLContext * PlatformCreateOpenGLContext(FPlatformOpenGLDevice * Device,void * InWindowHandle)
```

Комментарий исходника

```
Create an OpenGL context connected to some window, or fullscreen. This will be used to
transfer the rendering results to screen by rendering thread, inside RHIEndDrawingViewport().
```

<a id="sym-1507875"></a>

## PlatformDestroyOpenGLContext

Source/Runtime/OpenGLDrv/Private/OpenGLDrvPrivate.h, строка 172 · prototype

```
void PlatformDestroyOpenGLContext(FPlatformOpenGLDevice * Device,FPlatformOpenGLContext * Context)
```

Комментарий исходника

```
Destroy a viewport OpenGL context.
```

<a id="sym-1507876"></a>

## PlatformCreateOpenGLSurfaceContext

Source/Runtime/OpenGLDrv/Private/OpenGLDrvPrivate.h, строка 178 · prototype

```
struct:FPlatformOpenGLSurfaceContext * PlatformCreateOpenGLSurfaceContext(FPlatformOpenGLContext * SourceContext,void * InWindowHandle)
```

Комментарий исходника

```
Create an FPlatformOpenGLSurfaceContext that contains properties required for an individual output surface
attached to the FPlatformOpenGLContext.
```

<a id="sym-1507877"></a>

## PlatformDestroyOpenGLSurfaceContext

Source/Runtime/OpenGLDrv/Private/OpenGLDrvPrivate.h, строка 183 · prototype

```
void PlatformDestroyOpenGLSurfaceContext(FPlatformOpenGLDevice * Device,FPlatformOpenGLContext * Context,FPlatformOpenGLSurfaceContext * SurfaceContext)
```

Комментарий исходника

```
destroy the FPlatformOpenGLSurfaceContext
```

<a id="sym-1507878"></a>

## PlatformRenderingContextSetup

Source/Runtime/OpenGLDrv/Private/OpenGLDrvPrivate.h, строка 189 · prototype

```
void PlatformRenderingContextSetup(FPlatformOpenGLDevice * Device)
```

Комментарий исходника

```
Set up rendering OpenGL context on current thread. This is the only context that can be used for rendering,
and not only loading resources and framebuffer blitting (due to limitations of Windows OpenGL).
```

<a id="sym-1507879"></a>

## PlatformNULLContextSetup

Source/Runtime/OpenGLDrv/Private/OpenGLDrvPrivate.h, строка 194 · prototype

```
void PlatformNULLContextSetup()
```

Комментарий исходника

```
This is used to detach an OpenGL context from current thread.
```

<a id="sym-1507880"></a>

## PlatformCreateBuiltinBackBuffer

Source/Runtime/OpenGLDrv/Private/OpenGLDrvPrivate.h, строка 197 · prototype

```
class:FOpenGLTexture * PlatformCreateBuiltinBackBuffer(FOpenGLDynamicRHI * OpenGLRHI,struct FPlatformOpenGLSurfaceContext * SurfaceContext,uint32 SizeX,uint32 SizeY)
```

Комментарий исходника

```
Creates a platform-specific back buffer
```

<a id="sym-1507881"></a>

## PlatformBlitToViewport

Source/Runtime/OpenGLDrv/Private/OpenGLDrvPrivate.h, строка 204 · prototype

```
bool PlatformBlitToViewport(IRHICommandContext & RHICmdContext,FPlatformOpenGLDevice * Device,FOpenGLViewport & Viewport,uint32 BackbufferSizeX,uint32 BackbufferSizeY,bool bPresent,bool bLockToVsync)
```

Комментарий исходника

```
Main function for transferring data to on-screen buffers.
On Windows it temporarily switches OpenGL context, on Mac only context's output view.
Should return true if frame was presented and it is necessary to finish frame rendering.
```

<a id="sym-1507882"></a>

## PlatformResizeGLContext

Source/Runtime/OpenGLDrv/Private/OpenGLDrvPrivate.h, строка 209 · prototype

```
void PlatformResizeGLContext(FPlatformOpenGLDevice * Device,FPlatformOpenGLContext * Context,struct FPlatformOpenGLSurfaceContext * SurfaceContext,uint32 SizeX,uint32 SizeY,bool bFullscreen,bool bWasFullscreen,GLenum BackBufferTarget,GLuint BackBufferResource)
```

Комментарий исходника

```
Resize the GL context for platform.
```

<a id="sym-1507883"></a>

## PlatformGetSupportedResolution

Source/Runtime/OpenGLDrv/Private/OpenGLDrvPrivate.h, строка 215 · prototype

```
void PlatformGetSupportedResolution(uint32 & Width,uint32 & Height)
```

Комментарий исходника

```
Returns a supported screen resolution that most closely matches input.
```

<a id="sym-1507884"></a>

## PlatformGetAvailableResolutions

Source/Runtime/OpenGLDrv/Private/OpenGLDrvPrivate.h, строка 220 · prototype

```
bool PlatformGetAvailableResolutions(FScreenResolutionArray & Resolutions,bool bIgnoreRefreshRate)
```

Комментарий исходника

```
Retrieve available screen resolutions.
```

<a id="sym-1507885"></a>

## PlatformRestoreDesktopDisplayMode

Source/Runtime/OpenGLDrv/Private/OpenGLDrvPrivate.h, строка 225 · prototype

```
void PlatformRestoreDesktopDisplayMode()
```

Комментарий исходника

```
Restore the original display mode
```

<a id="sym-1507886"></a>

## PlatformGetWindow

Source/Runtime/OpenGLDrv/Private/OpenGLDrvPrivate.h, строка 228 · prototype

```
void * PlatformGetWindow(FPlatformOpenGLContext * Context,void ** AddParam)
```

Комментарий исходника

```
Returns native window handle.
```

<a id="sym-1507887"></a>

## FOpenGLTextureFormat::FOpenGLTextureFormat

Source/Runtime/OpenGLDrv/Private/OpenGLDrvPrivate.h, строка 244 · prototype

```
FOpenGLTextureFormat::FOpenGLTextureFormat()
```

Явное объявление · строки 244–244

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1507888"></a>

## FOpenGLTextureFormat::FOpenGLTextureFormat

Source/Runtime/OpenGLDrv/Private/OpenGLDrvPrivate.h, строка 246 · function

```
FOpenGLTextureFormat::FOpenGLTextureFormat(GLenum InInternalFormat,GLenum InInternalFormatSRGB,GLenum InFormat,GLenum InType,bool bInCompressed,bool bInBGRA)
```

AST · строки 246–256

```
250 Записывает в InternalFormat[0] значение InInternalFormat
251 Записывает в InternalFormat[1] значение InInternalFormatSRGB
252 Записывает в Format значение InFormat
253 Записывает в Type значение InType
254 Записывает в bCompressed значение bInCompressed
255 Записывает в bBGRA значение bInBGRA
```

<a id="sym-1507889"></a>

## FindMaxMipmapLevel

Source/Runtime/OpenGLDrv/Private/OpenGLDrvPrivate.h, строка 261 · function

```
uint32 FindMaxMipmapLevel(uint32 Size)
```

AST · строки 261–269

```
263 Объявляет — uint32 MipCount = 1;
264 Цикл с условием — while( Size >>= 1 )
266   Операция — MipCount++
268 Возвращает MipCount
```

<a id="sym-1507890"></a>

## FindMaxMipmapLevel

Source/Runtime/OpenGLDrv/Private/OpenGLDrvPrivate.h, строка 271 · function

```
uint32 FindMaxMipmapLevel(uint32 Width,uint32 Height)
```

AST · строки 271–274

```
273 Возвращает FindMaxMipmapLevel((Width > Height) ? Width : Height)
```

<a id="sym-1507891"></a>

## FindMaxMipmapLevel

Source/Runtime/OpenGLDrv/Private/OpenGLDrvPrivate.h, строка 276 · function

```
uint32 FindMaxMipmapLevel(uint32 Width,uint32 Height,uint32 Depth)
```

AST · строки 276–279

```
278 Возвращает FindMaxMipmapLevel((Width > Height) ? Width : Height, Depth)
```

<a id="sym-1507892"></a>

## FindPrimitiveType

Source/Runtime/OpenGLDrv/Private/OpenGLDrvPrivate.h, строка 281 · function

```
void FindPrimitiveType(uint32 InPrimitiveType,uint32 InNumPrimitives,GLenum & DrawMode,GLsizei & NumElements)
```

AST · строки 281–308

```
283 Записывает в DrawMode значение GL_TRIANGLES
284 Записывает в NumElements значение InNumPrimitives
286 Выбор ветви — switch (InPrimitiveType)
288   Ветка PT_TriangleList
289     Записывает в DrawMode значение GL_TRIANGLES
290     Записывает в NumElements значение InNumPrimitives * 3
291     Выходит из ближайшего цикла или switch — break;
292   Ветка PT_TriangleStrip
293     Записывает в DrawMode значение GL_TRIANGLE_STRIP
294     Записывает в NumElements значение InNumPrimitives + 2
295     Выходит из ближайшего цикла или switch — break;
296   Ветка PT_LineList
297     Записывает в DrawMode значение GL_LINES
298     Записывает в NumElements значение InNumPrimitives * 2
299     Выходит из ближайшего цикла или switch — break;
300   Ветка PT_PointList
301     Записывает в DrawMode значение GL_POINTS
302     Записывает в NumElements значение InNumPrimitives
303     Выходит из ближайшего цикла или switch — break;
304   Ветка default
305     Вызывает UE_LOGF(LogRHI, Fatal,"Unsupported primitive type %u", InPrimitiveType)
306     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1507893"></a>

## FindUniformElementSize

Source/Runtime/OpenGLDrv/Private/OpenGLDrvPrivate.h, строка 310 · function

```
uint32 FindUniformElementSize(GLenum UniformType)
```

AST · строки 310–364

```
312 Выбор ветви — switch (UniformType)
314   Ветка GL_FLOAT
315     Возвращает sizeof(float)
316   Ветка GL_FLOAT_VEC2
317     Возвращает sizeof(float) * 2
318   Ветка GL_FLOAT_VEC3
319     Возвращает sizeof(float) * 3
320   Ветка GL_FLOAT_VEC4
321     Возвращает sizeof(float) * 4
323   Ветка GL_INT
324   Ветка GL_BOOL
325     Возвращает sizeof(uint32)
326   Ветка GL_INT_VEC2
327   Ветка GL_BOOL_VEC2
328     Возвращает sizeof(uint32) * 2
329   Ветка GL_INT_VEC3
330   Ветка GL_BOOL_VEC3
331     Возвращает sizeof(uint32) * 3
332   Ветка GL_INT_VEC4
333   Ветка GL_BOOL_VEC4
334     Возвращает sizeof(uint32) * 4
336   Ветка GL_FLOAT_MAT2
337     Возвращает sizeof(float) * 4
338   Ветка GL_FLOAT_MAT3
339     Возвращает sizeof(float) * 9
340   Ветка GL_FLOAT_MAT4
341     Возвращает sizeof(float) * 16
342   Ветка GL_FLOAT_MAT2x3
343     Возвращает sizeof(float) * 6
344   Ветка GL_FLOAT_MAT2x4
345     Возвращает sizeof(float) * 8
346   Ветка GL_FLOAT_MAT3x2
347     Возвращает sizeof(float) * 6
348   Ветка GL_FLOAT_MAT3x4
349     Возвращает sizeof(float) * 12
350   Ветка GL_FLOAT_MAT4x2
351     Возвращает sizeof(float) * 8
352   Ветка GL_FLOAT_MAT4x3
353     Возвращает sizeof(float) * 12
355   Ветка GL_SAMPLER_1D
356   Ветка GL_SAMPLER_2D
357   Ветка GL_SAMPLER_3D
358   Ветка GL_SAMPLER_CUBE
359   Ветка GL_SAMPLER_1D_SHADOW
360   Ветка GL_SAMPLER_2D_SHADOW
361   Ветка default
362     Возвращает sizeof(uint32)
```

<a id="sym-1507894"></a>

## CalcDynamicBufferSize

Source/Runtime/OpenGLDrv/Private/OpenGLDrvPrivate.h, строка 369 · function

```
uint32 CalcDynamicBufferSize(uint32 Size)
```

AST · строки 369–373

```
372 Возвращает Align(Size, (1 << 20))
```

<a id="sym-1507895"></a>

## InitDefaultGLContextState

Source/Runtime/OpenGLDrv/Private/OpenGLDrvPrivate.h, строка 378 · prototype

```
void InitDefaultGLContextState(void)
```

[Разбор связанной реализации](symbols-1508.md#sym-1507641)

Комментарий исходника

```
Call after creating a context to initialise default state values to correct values for UE.
```

<a id="sym-1507896"></a>

## FOpenGLES::SupportsDisjointTimeQueries

Source/Runtime/OpenGLDrv/Private/OpenGLES.cpp, строка 107 · function

```
bool FOpenGLES::SupportsDisjointTimeQueries()
```

AST · строки 107–112

```
109 Объявляет — bool bAllowDisjointTimerQueries = false;
110 Записывает в bAllowDisjointTimerQueries значение (CVarDisjointTimerQueries.GetValueOnRenderThread() == 1)
111 Возвращает bSupportsDisjointTimeQueries && bAllowDisjointTimerQueries
```

<a id="sym-1507897"></a>

## FOpenGLES::ProcessQueryGLInt

Source/Runtime/OpenGLDrv/Private/OpenGLES.cpp, строка 114 · function

```
void FOpenGLES::ProcessQueryGLInt()
```

AST · строки 114–164

```
116 Объявляет — GLint MaxVertexAttribs;
117 Вызывает LOG_AND_GET_GL_INT(GL_MAX_VERTEX_ATTRIBS, 0, MaxVertexAttribs)
118 Если (MaxVertexAttribs < 16)
120   Вызывает UE_LOGF(LogRHI, Error, "Device reports support for %d vertex attributes, UnrealEditor requires 16. Rendering artifacts may occur.", MaxVertexAttribs )
126 Вызывает LOG_AND_GET_GL_INT(GL_MAX_VARYING_VECTORS, 0, MaxVaryingVectors)
127 Вызывает LOG_AND_GET_GL_INT(GL_MAX_VERTEX_UNIFORM_VECTORS, 0, MaxVertexUniformComponents)
128 Вызывает LOG_AND_GET_GL_INT(GL_MAX_FRAGMENT_UNIFORM_VECTORS, 0, MaxPixelUniformComponents)
129 Вызывает LOG_AND_GET_GL_INT(GL_TEXTURE_BUFFER_OFFSET_ALIGNMENT, 0, TextureBufferAlignment)
131 Вызывает LOG_AND_GET_GL_INT(GL_MAX_COMPUTE_UNIFORM_COMPONENTS, 0, MaxComputeUniformComponents)
132 Вызывает LOG_AND_GET_GL_INT(GL_MAX_COMBINED_IMAGE_UNIFORMS, 0, MaxCombinedUAVUnits)
133 Вызывает LOG_AND_GET_GL_INT(GL_MAX_COMPUTE_IMAGE_UNIFORMS, 0, MaxComputeUAVUnits)
134 Вызывает LOG_AND_GET_GL_INT(GL_MAX_FRAGMENT_IMAGE_UNIFORMS, 0, MaxPixelUAVUnits)
136 Объявляет — GLint MaxCombinedSSBOUnits = 0;
137 Вызывает GET_GL_INT(GL_MAX_COMBINED_SHADER_STORAGE_BLOCKS, 0, MaxCombinedSSBOUnits)
139 Записывает в MaxCombinedUAVUnits значение FMath::Max(MaxCombinedUAVUnits, MaxCombinedSSBOUnits)
142 Записывает в MaxCombinedUAVUnits значение FMath::Min(MaxCombinedUAVUnits, 16)
143 Записывает в MaxComputeUAVUnits значение FMath::Min(MaxComputeUAVUnits, 16)
145 Записывает в MaxPixelUAVUnits значение FMath::Min(MaxPixelUAVUnits, 4)
147 Объявляет — const GLint RequiredMaxVertexUniformComponents = 256;
148 Если (MaxVertexUniformComponents < RequiredMaxVertexUniformComponents)
150   Вызывает UE_LOGF(LogRHI, Warning, "Device reports support for %d vertex uniform vectors, UnrealEditor requires %d. Rendering artifacts may occur, especially with skeletal meshes. Some drivers, e.g. iOS, report a smaller number than is actually supported.", MaxVertexUniformComponents, RequiredMaxVertexUniformComponents )
156 Записывает в MaxVertexUniformComponents значение FMath::Max<GLint>(MaxVertexUniformComponents, RequiredMaxVertexUniformComponents)
157 Записывает в MaxGeometryUniformComponents значение 0
158 Записывает в MaxGeometryTextureImageUnits значение 0
161 Записывает в MaxTextureImageUnits значение FMath::Min(MaxTextureImageUnits, 16)
162 Записывает в MaxVertexTextureImageUnits значение FMath::Min(MaxVertexTextureImageUnits, 16)
163 Записывает в MaxCombinedTextureImageUnits значение FMath::Min(MaxCombinedTextureImageUnits, 32)
```

<a id="sym-1507898"></a>

## FOpenGLES::ProcessExtensions

Source/Runtime/OpenGLDrv/Private/OpenGLES.cpp, строка 166 · function

```
void FOpenGLES::ProcessExtensions(const FString & ExtensionsString)
```

AST · строки 166–297

```
168 Вызывает ProcessQueryGLInt()
169 Вызывает FOpenGLBase::ProcessExtensions(ExtensionsString)
171 Записывает в bSupportsDisjointTimeQueries значение ExtensionsString.Contains(TEXT("GL_EXT_disjoint_timer_query"))
172 Если (bSupportsDisjointTimeQueries)
174   Записывает в glQueryCounterEXT значение (PFNGLQUERYCOUNTEREXTPROC)((void*)eglGetProcAddress("glQueryCounterEXT"))
174   Операция — ;
175   Записывает в glGetQueryObjectui64vEXT значение (PFNGLGETQUERYOBJECTUI64VEXTPROC)((void*)eglGetProcAddress("glGetQueryObjectui64vEXT"))
178 Записывает в bTimerQueryCanBeDisjoint значение !ExtensionsString.Contains(TEXT("GL_NV_timer_query"))
179 Записывает в bSupportsBGRA8888 значение ExtensionsString.Contains(TEXT("GL_APPLE_texture_format_BGRA8888")) || ExtensionsString.Contains(TEXT("GL_IMG_texture_format_BGRA8888")) || ExtensionsString.Contains(TEXT("GL_EXT_texture_format_BGRA8888"))
180 Записывает в bSupportsColorBufferFloat значение ExtensionsString.Contains(TEXT("GL_EXT_color_buffer_float"))
181 Записывает в bSupportsColorBufferHalfFloat значение ExtensionsString.Contains(TEXT("GL_EXT_color_buffer_half_float"))
182 Записывает в bSupportsMultisampledRenderToTexture значение ExtensionsString.Contains(TEXT("GL_EXT_multisampled_render_to_texture"))
183 Записывает в bSupportsNVFrameBufferBlit значение ExtensionsString.Contains(TEXT("GL_NV_framebuffer_blit"))
184 Записывает в bSupportsBufferStorage значение ExtensionsString.Contains(TEXT("GL_EXT_buffer_storage"))
185 Записывает в bSupportsDepthClamp значение ExtensionsString.Contains(TEXT("GL_EXT_depth_clamp"))
186 Записывает в bSupportsASTCDecodeMode значение ExtensionsString.Contains(TEXT("GL_EXT_texture_compression_astc_decode_mode"))
188 Записывает в bSupportsShaderFramebufferFetch значение ExtensionsString.Contains(TEXT("GL_EXT_shader_framebuffer_fetch")) || ExtensionsString.Contains(TEXT("GL_NV_shader_framebuffer_fetch")) || ExtensionsString.Contains(TEXT("GL_ARM_shader_framebuffer_fetch "))
189 Записывает в bSupportsShaderMRTFramebufferFetch значение ExtensionsString.Contains(TEXT("GL_EXT_shader_framebuffer_fetch")) || ExtensionsString.Contains(TEXT("GL_NV_shader_framebuffer_fetch"))
190 Записывает в bSupportsPixelLocalStorage значение ExtensionsString.Contains(TEXT("GL_EXT_shader_pixel_local_storage"))
191 Записывает в bSupportsShaderDepthStencilFetch значение ExtensionsString.Contains(TEXT("GL_ARM_shader_framebuffer_fetch_depth_stencil"))
192 Записывает в bSupportsShaderFramebufferFetchProgrammableBlending значение bSupportsShaderFramebufferFetch
195 Объявляет — int Range[2];
196 Вызывает glGetShaderPrecisionFormat(GL_FRAGMENT_SHADER, GL_LOW_FLOAT, Range, &ShaderLowPrecision)
197 Вызывает glGetShaderPrecisionFormat(GL_FRAGMENT_SHADER, GL_MEDIUM_FLOAT, Range, &ShaderMediumPrecision)
198 Вызывает glGetShaderPrecisionFormat(GL_FRAGMENT_SHADER, GL_HIGH_FLOAT, Range, &ShaderHighPrecision)
199 Вызывает UE_LOGF(LogRHI, Log, "Fragment shader lowp precision: %d", ShaderLowPrecision)
200 Вызывает UE_LOGF(LogRHI, Log, "Fragment shader mediump precision: %d", ShaderMediumPrecision)
201 Вызывает UE_LOGF(LogRHI, Log, "Fragment shader highp precision: %d", ShaderHighPrecision)
203 Если (FPlatformMisc::IsDebuggerPresent() && UE_BUILD_DEBUG)
206   Объявляет — extern int32 GEmitMeshDrawEvent;
207   Записывает в GEmitMeshDrawEvent значение 1
208   Вызывает SetEmitDrawEvents(true)
211 Записывает в glPushGroupMarkerEXT значение (PFNGLPUSHGROUPMARKEREXTPROC)((void*)eglGetProcAddress("glPushGroupMarkerEXT"))
212 Записывает в glPopGroupMarkerEXT значение (PFNGLPOPGROUPMARKEREXTPROC)((void*)eglGetProcAddress("glPopGroupMarkerEXT"))
214 Если (ExtensionsString.Contains(TEXT("GL_EXT_DEBUG_LABEL")))
216   Записывает в glLabelObjectEXT значение (PFNGLLABELOBJECTEXTPROC)((void*)eglGetProcAddress("glLabelObjectEXT"))
217   Записывает в glGetObjectLabelEXT значение (PFNGLGETOBJECTLABELEXTPROC)((void*)eglGetProcAddress("glGetObjectLabelEXT"))
220 Если (bSupportsBufferStorage)
222   Записывает в glBufferStorageEXT значение (PFNGLBUFFERSTORAGEEXTPROC)((void*)eglGetProcAddress("glBufferStorageEXT"))
225 Если (ExtensionsString.Contains(TEXT("GL_EXT_multisampled_render_to_texture2")))
227   Записывает в glFramebufferTexture2DMultisampleEXT значение (PFNGLFRAMEBUFFERTEXTURE2DMULTISAMPLEEXTPROC)((void*)eglGetProcAddress("glFramebufferTexture2DMultisampleEXT"))
228   Записывает в glRenderbufferStorageMultisampleEXT значение (PFNGLRENDERBUFFERSTORAGEMULTISAMPLEEXTPROC)((void*)eglGetProcAddress("glRenderbufferStorageMultisampleEXT"))
229   Вызывает glGetIntegerv(GL_MAX_SAMPLES_EXT, &MaxMSAASamplesTileMem)
230   Записывает в MaxMSAASamplesTileMem значение FMath::Max<GLint>(MaxMSAASamplesTileMem, 1)
231   Вызывает UE_LOGF(LogRHI, Log, "Support for %dx MSAA detected", MaxMSAASamplesTileMem)
233 Иначе
236   Записывает в MaxMSAASamplesTileMem значение 1
239 Записывает в bSupportsProgramBinary значение ExtensionsString.Contains(TEXT("GL_OES_get_program_binary"))
241 Записывает в bSupportsETC2 значение true
243 Записывает в bSupportsColorBufferHalfFloat значение (bSupportsColorBufferHalfFloat || bSupportsColorBufferFloat)
246 Объявляет — const bool bMultiViewSupport = ExtensionsString.Contains(TEXT("GL_OVR_multiview"));
247 Объявляет — const bool bMultiView2Support = ExtensionsString.Contains(TEXT("GL_OVR_multiview2"));
248 Объявляет — const bool bMultiViewMultiSampleSupport = ExtensionsString.Contains(TEXT("GL_OVR_multiview_multisampled_render_to_texture"));
249 Если (bMultiViewSupport && bMultiView2Support && bMultiViewMultiSampleSupport)
251   Записывает в glFramebufferTextureMultiviewOVR значение (PFNGLFRAMEBUFFERTEXTUREMULTIVIEWOVRPROC)((void*)eglGetProcAddress("glFramebufferTextureMultiviewOVR"))
252   Записывает в glFramebufferTextureMultisampleMultiviewOVR значение (PFNGLFRAMEBUFFERTEXTUREMULTISAMPLEMULTIVIEWOVRPROC)((void*)eglGetProcAddress("glFramebufferTextureMultisampleMultiviewOVR"))
254   Записывает в bSupportsMobileMultiView значение (glFramebufferTextureMultiviewOVR != NULL) && (glFramebufferTextureMultisampleMultiviewOVR != NULL)
257   Если (bSupportsMobileMultiView)
259     Вызывает UE_LOGF(LogRHI, Log, "Device supports mobile multi-view.")
263 Если (IsES32Usable())
265   Записывает в glTexBufferEXT значение (PFNGLTEXBUFFEREXTPROC)((void*)eglGetProcAddress("glTexBuffer"))
266   Записывает в glTexBufferRangeEXT значение (PFNGLTEXBUFFERRANGEEXTPROC)((void*)eglGetProcAddress("glTexBufferRange"))
267   Записывает в glCopyImageSubData значение (PFNGLCOPYIMAGESUBDATAEXTPROC)((void*)eglGetProcAddress("glCopyImageSubData"))
268   Записывает в glEnableiEXT значение (PFNGLENABLEIEXTPROC)((void*)eglGetProcAddress("glEnablei"))
269   Записывает в glDisableiEXT значение (PFNGLDISABLEIEXTPROC)((void*)eglGetProcAddress("glDisablei"))
270   Записывает в glBlendEquationiEXT значение (PFNGLBLENDEQUATIONIEXTPROC)((void*)eglGetProcAddress("glBlendEquationi"))
271   Записывает в glBlendEquationSeparateiEXT значение (PFNGLBLENDEQUATIONSEPARATEIEXTPROC)((void*)eglGetProcAddress("glBlendEquationSeparatei"))
272   Записывает в glBlendFunciEXT значение (PFNGLBLENDFUNCIEXTPROC)((void*)eglGetProcAddress("glBlendFunci"))
273   Записывает в glBlendFuncSeparateiEXT значение (PFNGLBLENDFUNCSEPARATEIEXTPROC)((void*)eglGetProcAddress("glBlendFuncSeparatei"))
274   Записывает в glColorMaskiEXT значение (PFNGLCOLORMASKIEXTPROC)((void*)eglGetProcAddress("glColorMaski"))
275   Записывает в glFramebufferTexture значение (PFNGLFRAMEBUFFERTEXTUREPROC)((void*)eglGetProcAddress("glFramebufferTexture"))
278 Если (!glEnableiEXT && ExtensionsString.Contains(TEXT("GL_EXT_draw_buffers_indexed")))
281   Записывает в glEnableiEXT значение (PFNGLENABLEIEXTPROC)((void*)eglGetProcAddress("glEnableiEXT"))
282   Записывает в glDisableiEXT значение (PFNGLDISABLEIEXTPROC)((void*)eglGetProcAddress("glDisableiEXT"))
283   Записывает в glBlendEquationiEXT значение (PFNGLBLENDEQUATIONIEXTPROC)((void*)eglGetProcAddress("glBlendEquationiEXT"))
284   Записывает в glBlendEquationSeparateiEXT значение (PFNGLBLENDEQUATIONSEPARATEIEXTPROC)((void*)eglGetProcAddress("glBlendEquationSeparateiEXT"))
285   Записывает в glBlendFunciEXT значение (PFNGLBLENDFUNCIEXTPROC)((void*)eglGetProcAddress("glBlendFunciEXT"))
286   Записывает в glBlendFuncSeparateiEXT значение (PFNGLBLENDFUNCSEPARATEIEXTPROC)((void*)eglGetProcAddress("glBlendFuncSeparateiEXT"))
287   Записывает в glColorMaskiEXT значение (PFNGLCOLORMASKIEXTPROC)((void*)eglGetProcAddress("glColorMaskiEXT"))
289 Записывает в bSupportsDrawBuffersBlend значение (glEnableiEXT != nullptr)
291 Если (!glTexBufferEXT && ExtensionsString.Contains(TEXT("GL_EXT_texture_buffer")))
294   Записывает в glTexBufferEXT значение (PFNGLTEXBUFFEREXTPROC)((void*)eglGetProcAddress("glTexBufferEXT"))
295   Записывает в glTexBufferRangeEXT значение (PFNGLTEXBUFFERRANGEEXTPROC)((void*)eglGetProcAddress("glTexBufferRangeEXT"))
```

<a id="sym-1507899"></a>

## FOpenGLES::IsES31Usable

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 23 · function

```
bool FOpenGLES::IsES31Usable()
```

AST · строки 23–27

```
25 Вызывает check(CurrentFeatureLevelSupport != EFeatureLevelSupport::Invalid)
26 Возвращает CurrentFeatureLevelSupport >= EFeatureLevelSupport::ES31
```

<a id="sym-1507900"></a>

## FOpenGLES::IsES32Usable

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 29 · function

```
bool FOpenGLES::IsES32Usable()
```

AST · строки 29–33

```
31 Вызывает check(CurrentFeatureLevelSupport != EFeatureLevelSupport::Invalid)
32 Возвращает CurrentFeatureLevelSupport == EFeatureLevelSupport::ES32
```

<a id="sym-1507901"></a>

## FOpenGLES::ProcessQueryGLInt

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 35 · prototype

```
void FOpenGLES::ProcessQueryGLInt()
```

[Разбор связанной реализации](symbols-1508.md#sym-1507897)

<a id="sym-1507902"></a>

## FOpenGLES::ProcessExtensions

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 36 · prototype

```
void FOpenGLES::ProcessExtensions(const FString & ExtensionsString)
```

[Разбор связанной реализации](symbols-1508.md#sym-1507898)

<a id="sym-1507903"></a>

## FOpenGLES::SupportsUniformBuffers

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 38 · function

```
bool FOpenGLES::SupportsUniformBuffers()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 38–38

```
38 Возвращает true
```

<a id="sym-1507904"></a>

## FOpenGLES::SupportsStructuredBuffers

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 39 · function

```
bool FOpenGLES::SupportsStructuredBuffers()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 39–39

```
39 Возвращает true
```

<a id="sym-1507905"></a>

## FOpenGLES::SupportsExactOcclusionQueries

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 40 · function

```
bool FOpenGLES::SupportsExactOcclusionQueries()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 40–40

```
40 Возвращает false
```

<a id="sym-1507906"></a>

## FOpenGLES::SupportsTimestampQueries

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 42 · function

```
bool FOpenGLES::SupportsTimestampQueries()
```

AST · строки 42–42

```
42 Возвращает bSupportsDisjointTimeQueries
```

<a id="sym-1507907"></a>

## FOpenGLES::SupportsDisjointTimeQueries

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 44 · prototype

```
bool FOpenGLES::SupportsDisjointTimeQueries()
```

[Разбор связанной реализации](symbols-1508.md#sym-1507896)

Комментарий исходника

```
MLCHANGES END
```

<a id="sym-1507908"></a>

## FOpenGLES::SupportsDepthStencilRead

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 45 · function

```
bool FOpenGLES::SupportsDepthStencilRead()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 45–45

```
45 Возвращает false
```

<a id="sym-1507909"></a>

## FOpenGLES::SupportsFloatReadSurface

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 46 · function

```
bool FOpenGLES::SupportsFloatReadSurface()
```

Возвращает результат SupportsColorBufferHalfFloat без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–46

```
46 Возвращает SupportsColorBufferHalfFloat()
```

<a id="sym-1507910"></a>

## FOpenGLES::SupportsWideMRT

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 47 · function

```
bool FOpenGLES::SupportsWideMRT()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 47–47

```
47 Возвращает true
```

<a id="sym-1507911"></a>

## FOpenGLES::SupportsPolygonMode

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 48 · function

```
bool FOpenGLES::SupportsPolygonMode()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 48–48

```
48 Возвращает false
```

<a id="sym-1507912"></a>

## FOpenGLES::SupportsTexture3D

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 49 · function

```
bool FOpenGLES::SupportsTexture3D()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 49–49

```
49 Возвращает true
```

<a id="sym-1507913"></a>

## FOpenGLES::SupportsMobileMultiView

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 50 · function

```
bool FOpenGLES::SupportsMobileMultiView()
```

AST · строки 50–50

```
50 Возвращает bSupportsMobileMultiView
```

<a id="sym-1507914"></a>

## FOpenGLES::SupportsImageExternal

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 51 · function

```
bool FOpenGLES::SupportsImageExternal()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 51–51

```
51 Возвращает false
```

<a id="sym-1507915"></a>

## FOpenGLES::SupportsTextureLODBias

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 52 · function

```
bool FOpenGLES::SupportsTextureLODBias()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 52–52

```
52 Возвращает false
```

<a id="sym-1507916"></a>

## FOpenGLES::SupportsTextureCompare

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 53 · function

```
bool FOpenGLES::SupportsTextureCompare()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 53–53

```
53 Возвращает false
```

<a id="sym-1507917"></a>

## FOpenGLES::SupportsDrawIndexOffset

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 54 · function

```
bool FOpenGLES::SupportsDrawIndexOffset()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 54–54

```
54 Возвращает false
```

<a id="sym-1507918"></a>

## FOpenGLES::SupportsDiscardFrameBuffer

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 55 · function

```
bool FOpenGLES::SupportsDiscardFrameBuffer()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 55–55

```
55 Возвращает true
```

<a id="sym-1507919"></a>

## FOpenGLES::SupportsIndexedExtensions

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 56 · function

```
bool FOpenGLES::SupportsIndexedExtensions()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 56–56

```
56 Возвращает false
```

<a id="sym-1507920"></a>

## FOpenGLES::SupportsColorBufferFloat

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 57 · function

```
bool FOpenGLES::SupportsColorBufferFloat()
```

AST · строки 57–57

```
57 Возвращает bSupportsColorBufferFloat
```

<a id="sym-1507921"></a>

## FOpenGLES::SupportsColorBufferHalfFloat

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 58 · function

```
bool FOpenGLES::SupportsColorBufferHalfFloat()
```

AST · строки 58–58

```
58 Возвращает bSupportsColorBufferHalfFloat
```

<a id="sym-1507922"></a>

## FOpenGLES::SupportsShaderFramebufferFetch

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 59 · function

```
bool FOpenGLES::SupportsShaderFramebufferFetch()
```

AST · строки 59–59

```
59 Возвращает bSupportsShaderFramebufferFetch
```

<a id="sym-1507923"></a>

## FOpenGLES::SupportsShaderMRTFramebufferFetch

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 60 · function

```
bool FOpenGLES::SupportsShaderMRTFramebufferFetch()
```

AST · строки 60–60

```
60 Возвращает bSupportsShaderMRTFramebufferFetch
```

<a id="sym-1507924"></a>

## FOpenGLES::SupportsShaderFramebufferFetchProgrammableBlending

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 61 · function

```
bool FOpenGLES::SupportsShaderFramebufferFetchProgrammableBlending()
```

AST · строки 61–61

```
61 Возвращает bSupportsShaderFramebufferFetchProgrammableBlending
```

<a id="sym-1507925"></a>

## FOpenGLES::SupportsShaderDepthStencilFetch

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 62 · function

```
bool FOpenGLES::SupportsShaderDepthStencilFetch()
```

AST · строки 62–62

```
62 Возвращает bSupportsShaderDepthStencilFetch
```

<a id="sym-1507926"></a>

## FOpenGLES::SupportsPixelLocalStorage

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 63 · function

```
bool FOpenGLES::SupportsPixelLocalStorage()
```

AST · строки 63–63

```
63 Возвращает bSupportsPixelLocalStorage
```

<a id="sym-1507927"></a>

## FOpenGLES::SupportsMultisampledRenderToTexture

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 64 · function

```
bool FOpenGLES::SupportsMultisampledRenderToTexture()
```

AST · строки 64–64

```
64 Возвращает bSupportsMultisampledRenderToTexture
```

<a id="sym-1507928"></a>

## FOpenGLES::SupportsVertexArrayBGRA

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 65 · function

```
bool FOpenGLES::SupportsVertexArrayBGRA()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 65–65

```
65 Возвращает false
```

<a id="sym-1507929"></a>

## FOpenGLES::SupportsBGRA8888

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 66 · function

```
bool FOpenGLES::SupportsBGRA8888()
```

AST · строки 66–66

```
66 Возвращает bSupportsBGRA8888
```

<a id="sym-1507930"></a>

## FOpenGLES::SupportsDXT

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 67 · function

```
bool FOpenGLES::SupportsDXT()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 67–67

```
67 Возвращает false
```

<a id="sym-1507931"></a>

## FOpenGLES::SupportsETC2

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 68 · function

```
bool FOpenGLES::SupportsETC2()
```

AST · строки 68–68

```
68 Возвращает bSupportsETC2
```

<a id="sym-1507932"></a>

## FOpenGLES::GetDepthFormat

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 69 · function

```
GLenum FOpenGLES::GetDepthFormat()
```

AST · строки 69–69

```
69 Возвращает GL_DEPTH_COMPONENT24
```

<a id="sym-1507933"></a>

## FOpenGLES::GetShadowDepthFormat

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 70 · function

```
GLenum FOpenGLES::GetShadowDepthFormat()
```

AST · строки 70–70

```
70 Возвращает GL_DEPTH_COMPONENT16
```

<a id="sym-1507934"></a>

## FOpenGLES::SupportsFramebufferSRGBEnable

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 71 · function

```
bool FOpenGLES::SupportsFramebufferSRGBEnable()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 71–71

```
71 Возвращает false
```

<a id="sym-1507935"></a>

## FOpenGLES::SupportsRGB10A2

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 72 · function

```
bool FOpenGLES::SupportsRGB10A2()
```

AST · строки 72–72

```
72 Возвращает bSupportsRGB10A2
```

<a id="sym-1507936"></a>

## FOpenGLES::SupportsDrawIndirect

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 73 · function

```
bool FOpenGLES::SupportsDrawIndirect()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 73–73

```
73 Возвращает true
```

<a id="sym-1507937"></a>

## FOpenGLES::SupportsBufferStorage

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 74 · function

```
bool FOpenGLES::SupportsBufferStorage()
```

AST · строки 74–74

```
74 Возвращает bSupportsBufferStorage
```

<a id="sym-1507938"></a>

## FOpenGLES::SupportsDepthClamp

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 75 · function

```
bool FOpenGLES::SupportsDepthClamp()
```

AST · строки 75–75

```
75 Возвращает bSupportsDepthClamp
```

<a id="sym-1507939"></a>

## FOpenGLES::HasBinaryProgramRetrievalFailed

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 78 · function

```
bool FOpenGLES::HasBinaryProgramRetrievalFailed()
```

AST · строки 78–78

```
78 Возвращает bBinaryProgramRetrievalFailed
```

<a id="sym-1507940"></a>

## FOpenGLES::RequiresDisabledEarlyFragmentTests

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 79 · function

```
bool FOpenGLES::RequiresDisabledEarlyFragmentTests()
```

AST · строки 79–79

```
79 Возвращает bRequiresDisabledEarlyFragmentTests
```

<a id="sym-1507941"></a>

## FOpenGLES::RequiresReadOnlyBuffersWorkaround

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 80 · function

```
bool FOpenGLES::RequiresReadOnlyBuffersWorkaround()
```

AST · строки 80–80

```
80 Возвращает bRequiresReadOnlyBuffersWorkaround
```

<a id="sym-1507942"></a>

## FOpenGLES::RequiresPreciseQualifierWorkaround

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 81 · function

```
bool FOpenGLES::RequiresPreciseQualifierWorkaround()
```

AST · строки 81–81

```
81 Возвращает bRequiresPreciseQualifierWorkaround
```

<a id="sym-1507943"></a>

## FOpenGLES::RequiresARMShaderFramebufferFetchDepthStencilUndef

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 82 · function

```
bool FOpenGLES::RequiresARMShaderFramebufferFetchDepthStencilUndef()
```

AST · строки 82–82

```
82 Возвращает bRequiresARMShaderFramebufferFetchDepthStencilUndef
```

<a id="sym-1507944"></a>

## FOpenGLES::GetReadHalfFloatPixelsEnum

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 85 · function

```
int32 FOpenGLES::GetReadHalfFloatPixelsEnum()
```

AST · строки 85–85

```
85 Возвращает GL_FLOAT
```

<a id="sym-1507945"></a>

## FOpenGLES::GetMaxMSAASamplesTileMem

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 86 · function

```
GLint FOpenGLES::GetMaxMSAASamplesTileMem()
```

AST · строки 86–86

```
86 Возвращает MaxMSAASamplesTileMem
```

<a id="sym-1507946"></a>

## FOpenGLES::SupportsFastBufferData

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 92 · function

```
bool FOpenGLES::SupportsFastBufferData()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 92–92

```
92 Возвращает false
```

<a id="sym-1507947"></a>

## FOpenGLES::SupportsASTCDecodeMode

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 94 · function

```
bool FOpenGLES::SupportsASTCDecodeMode()
```

AST · строки 94–94

```
94 Возвращает bSupportsASTCDecodeMode
```

<a id="sym-1507948"></a>

## FOpenGLES::BeginQuery

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 97 · function

```
void FOpenGLES::BeginQuery(GLenum QueryType,GLuint QueryId)
```

Передаёт управление glBeginQuery с аргументами QueryType, QueryId. Сам вызов записан как отдельная инструкция.

AST · строки 97–100

```
99 Вызывает glBeginQuery(QueryType, QueryId)
```

<a id="sym-1507949"></a>

## FOpenGLES::EndQuery

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 102 · function

```
void FOpenGLES::EndQuery(GLenum QueryType)
```

Передаёт управление glEndQuery с аргументами QueryType. Сам вызов записан как отдельная инструкция.

AST · строки 102–105

```
104 Вызывает glEndQuery(QueryType)
```

<a id="sym-1507950"></a>

## FOpenGLES::GenQueries

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 107 · function

```
void FOpenGLES::GenQueries(GLsizei NumQueries,GLuint * QueryIDs)
```

Передаёт управление glGenQueries с аргументами NumQueries, QueryIDs. Сам вызов записан как отдельная инструкция.

AST · строки 107–110

```
109 Вызывает glGenQueries(NumQueries, QueryIDs)
```

<a id="sym-1507951"></a>

## FOpenGLES::DeleteQueries

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 112 · function

```
void FOpenGLES::DeleteQueries(GLsizei NumQueries,const GLuint * QueryIDs)
```

Передаёт управление glDeleteQueries с аргументами NumQueries, QueryIDs. Сам вызов записан как отдельная инструкция.

AST · строки 112–115

```
114 Вызывает glDeleteQueries(NumQueries, QueryIDs)
```

<a id="sym-1507952"></a>

## FOpenGLES::QueryTimestampCounter

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 117 · function

```
void FOpenGLES::QueryTimestampCounter(GLuint QueryID)
```

Передаёт управление glQueryCounterEXT с аргументами QueryID, GL_TIMESTAMP_EXT. Сам вызов записан как отдельная инструкция.

AST · строки 117–120

```
119 Вызывает glQueryCounterEXT(QueryID, GL_TIMESTAMP_EXT)
```

<a id="sym-1507953"></a>

## FOpenGLES::GetQueryObject

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 124 · function

```
void FOpenGLES::GetQueryObject(GLuint QueryId,EQueryMode QueryMode,GLuint * OutResult)
```

AST · строки 124–128

```
126 Объявляет — GLenum QueryName = (QueryMode == QM_Result) ? GL_QUERY_RESULT : GL_QUERY_RESULT_AVAILABLE;
127 Вызывает glGetQueryObjectuiv(QueryId, QueryName, OutResult)
```

<a id="sym-1507954"></a>

## FOpenGLES::GetQueryObject

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 130 · function

```
void FOpenGLES::GetQueryObject(GLuint QueryId,EQueryMode QueryMode,GLuint64 * OutResult)
```

AST · строки 130–134

```
132 Объявляет — GLenum QueryName = (QueryMode == QM_Result) ? GL_QUERY_RESULT : GL_QUERY_RESULT_AVAILABLE;
133 Вызывает glGetQueryObjectui64vEXT(QueryId, QueryName, OutResult)
```

<a id="sym-1507955"></a>

## FOpenGLES::LabelObject

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 136 · function

```
void FOpenGLES::LabelObject(GLenum Type,GLuint Object,const ANSICHAR * Name)
```

AST · строки 136–142

```
138 Если (glLabelObjectEXT != nullptr)
140   Вызывает glLabelObjectEXT(Type, Object, 0, Name)
```

<a id="sym-1507956"></a>

## FOpenGLES::GetLabelObject

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 144 · function

```
GLsizei FOpenGLES::GetLabelObject(GLenum Type,GLuint Object,GLsizei BufferSize,ANSICHAR * OutName)
```

AST · строки 144–152

```
146 Объявляет — GLsizei Length = 0;
147 Если (glGetObjectLabelEXT != nullptr)
149   Вызывает glGetObjectLabelEXT(Type, Object, BufferSize, &Length, OutName)
151 Возвращает Length
```

<a id="sym-1507957"></a>

## FOpenGLES::PushGroupMarker

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 154 · function

```
void FOpenGLES::PushGroupMarker(const ANSICHAR * Name)
```

AST · строки 154–160

```
156 Если (glPushGroupMarkerEXT != nullptr)
158   Вызывает glPushGroupMarkerEXT(0, Name)
```

<a id="sym-1507958"></a>

## FOpenGLES::PopGroupMarker

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 162 · function

```
void FOpenGLES::PopGroupMarker()
```

AST · строки 162–168

```
164 Если (glPopGroupMarkerEXT != nullptr)
166   Вызывает glPopGroupMarkerEXT()
```

<a id="sym-1507959"></a>

## FOpenGLES::MapBufferRange

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 170 · function

```
void * FOpenGLES::MapBufferRange(GLenum Type,uint32 InOffset,uint32 InSize,EResourceLockMode LockMode)
```

AST · строки 170–195

```
172 Объявляет — GLenum Access;
173 Выбор ветви — switch (LockMode)
175   Ветка EResourceLockMode::RLM_ReadOnly
176     Записывает в Access значение GL_MAP_READ_BIT
177     Выходит из ближайшего цикла или switch — break;
178   Ветка EResourceLockMode::RLM_ReadOnlyPersistent
179     Записывает в Access значение (GL_MAP_READ_BIT | GL_MAP_PERSISTENT_BIT | GL_MAP_COHERENT_BIT)
180     Выходит из ближайшего цикла или switch — break;
181   Ветка EResourceLockMode::RLM_WriteOnly
182     Записывает в Access значение OpenGLConsoleVariables::bUseUnsynchronizedBufferMapping ? (GL_MAP_INVALIDATE_BUFFER_BIT | GL_MAP_WRITE_BIT | GL_MAP_UNSYNCHRONIZED_BIT) : (GL_MAP_INVALIDATE_BUFFER_BIT | GL_MAP_WRITE_BIT)
183     Выходит из ближайшего цикла или switch — break;
184   Ветка EResourceLockMode::RLM_WriteOnlyUnsynchronized
185     Записывает в Access значение (GL_MAP_WRITE_BIT | GL_MAP_UNSYNCHRONIZED_BIT)
186     Выходит из ближайшего цикла или switch — break;
187   Ветка EResourceLockMode::RLM_WriteOnlyPersistent
188     Записывает в Access значение (GL_MAP_WRITE_BIT | GL_MAP_PERSISTENT_BIT | GL_MAP_COHERENT_BIT)
189     Выходит из ближайшего цикла или switch — break;
190   Ветка EResourceLockMode::RLM_ReadWrite
191   Ветка default
192     Записывает в Access значение (GL_MAP_READ_BIT | GL_MAP_WRITE_BIT)
194 Возвращает glMapBufferRange(Type, InOffset, InSize, Access)
```

<a id="sym-1507960"></a>

## FOpenGLES::UnmapBuffer

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 197 · function

```
void FOpenGLES::UnmapBuffer(GLenum Type)
```

Передаёт управление glUnmapBuffer с аргументами Type. Сам вызов записан как отдельная инструкция.

AST · строки 197–200

```
199 Вызывает glUnmapBuffer(Type)
```

<a id="sym-1507961"></a>

## FOpenGLES::UnmapBufferRange

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 202 · function

```
void FOpenGLES::UnmapBufferRange(GLenum Type,uint32 InOffset,uint32 InSize)
```

Передаёт управление UnmapBuffer с аргументами Type. Сам вызов записан как отдельная инструкция.

AST · строки 202–205

```
204 Вызывает UnmapBuffer(Type)
```

<a id="sym-1507962"></a>

## FOpenGLES::TexImage3D

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 207 · function

```
void FOpenGLES::TexImage3D(GLenum Target,GLint Level,GLint InternalFormat,GLsizei Width,GLsizei Height,GLsizei Depth,GLint Border,GLenum Format,GLenum Type,const GLvoid * PixelData)
```

Передаёт управление glTexImage3D с аргументами Target, Level, InternalFormat, Width, Height, Depth, Border, Format, Type, PixelData. Сам вызов записан как отдельная инструкция.

AST · строки 207–210

```
209 Вызывает glTexImage3D(Target, Level, InternalFormat, Width, Height, Depth, Border, Format, Type, PixelData)
```

<a id="sym-1507963"></a>

## FOpenGLES::CompressedTexImage3D

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 212 · function

```
void FOpenGLES::CompressedTexImage3D(GLenum Target,GLint Level,GLenum InternalFormat,GLsizei Width,GLsizei Height,GLsizei Depth,GLint Border,GLsizei ImageSize,const GLvoid * PixelData)
```

Передаёт управление glCompressedTexImage3D с аргументами Target, Level, InternalFormat, Width, Height, Depth, Border, ImageSize, PixelData. Сам вызов записан как отдельная инструкция.

AST · строки 212–215

```
214 Вызывает glCompressedTexImage3D(Target, Level, InternalFormat, Width, Height, Depth, Border, ImageSize, PixelData)
```

<a id="sym-1507964"></a>

## FOpenGLES::CompressedTexSubImage3D

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 217 · function

```
void FOpenGLES::CompressedTexSubImage3D(GLenum Target,GLint Level,GLint XOffset,GLint YOffset,GLint ZOffset,GLsizei Width,GLsizei Height,GLsizei Depth,GLenum Format,GLsizei ImageSize,const GLvoid * PixelData)
```

Передаёт управление glCompressedTexSubImage3D с аргументами  Target, Level, XOffset, YOffset, ZOffset, Width, Height, Depth, Format, ImageSize, PixelData. Сам вызов записан как отдельная инструкция.

AST · строки 217–220

```
219 Вызывает glCompressedTexSubImage3D( Target, Level, XOffset, YOffset, ZOffset, Width, Height, Depth, Format, ImageSize, PixelData)
```

<a id="sym-1507965"></a>

## FOpenGLES::TexSubImage3D

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 222 · function

```
void FOpenGLES::TexSubImage3D(GLenum Target,GLint Level,GLint XOffset,GLint YOffset,GLint ZOffset,GLsizei Width,GLsizei Height,GLsizei Depth,GLenum Format,GLenum Type,const GLvoid * PixelData)
```

Передаёт управление glTexSubImage3D с аргументами Target, Level, XOffset, YOffset, ZOffset, Width, Height, Depth, Format, Type, PixelData. Сам вызов записан как отдельная инструкция.

AST · строки 222–225

```
224 Вызывает glTexSubImage3D(Target, Level, XOffset, YOffset, ZOffset, Width, Height, Depth, Format, Type, PixelData)
```

<a id="sym-1507966"></a>

## FOpenGLES::CopyTexSubImage1D

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 227 · function

```
void FOpenGLES::CopyTexSubImage1D(GLenum Target,GLint Level,GLint XOffset,GLint X,GLint Y,GLsizei Width)
```

AST · строки 227–229

```
228 Пустое тело функции.
```

<a id="sym-1507967"></a>

## FOpenGLES::CopyTexSubImage2D

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 231 · function

```
void FOpenGLES::CopyTexSubImage2D(GLenum Target,GLint Level,GLint XOffset,GLint YOffset,GLint X,GLint Y,GLsizei Width,GLsizei Height)
```

Передаёт управление glCopyTexSubImage2D с аргументами Target, Level, XOffset, YOffset, X, Y, Width, Height. Сам вызов записан как отдельная инструкция.

AST · строки 231–234

```
233 Вызывает glCopyTexSubImage2D(Target, Level, XOffset, YOffset, X, Y, Width, Height)
```

<a id="sym-1507968"></a>

## FOpenGLES::CopyTexSubImage3D

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 236 · function

```
void FOpenGLES::CopyTexSubImage3D(GLenum Target,GLint Level,GLint XOffset,GLint YOffset,GLint ZOffset,GLint X,GLint Y,GLsizei Width,GLsizei Height)
```

Передаёт управление glCopyTexSubImage3D с аргументами Target, Level, XOffset, YOffset, ZOffset, X, Y, Width, Height. Сам вызов записан как отдельная инструкция.

AST · строки 236–239

```
238 Вызывает glCopyTexSubImage3D(Target, Level, XOffset, YOffset, ZOffset, X, Y, Width, Height)
```

<a id="sym-1507969"></a>

## FOpenGLES::CopyImageSubData

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 241 · function

```
void FOpenGLES::CopyImageSubData(GLuint SrcName,GLenum SrcTarget,GLint SrcLevel,GLint SrcX,GLint SrcY,GLint SrcZ,GLuint DstName,GLenum DstTarget,GLint DstLevel,GLint DstX,GLint DstY,GLint DstZ,GLsizei Width,GLsizei Height,GLsizei Depth)
```

Передаёт управление glCopyImageSubData с аргументами SrcName, SrcTarget, SrcLevel, SrcX, SrcY, SrcZ, DstName, DstTarget, DstLevel, DstX, DstY, DstZ, Width, Height, Depth. Сам вызов записан как отдельная инструкция.

AST · строки 241–244

```
243 Вызывает glCopyImageSubData(SrcName, SrcTarget, SrcLevel, SrcX, SrcY, SrcZ, DstName, DstTarget, DstLevel, DstX, DstY, DstZ, Width, Height, Depth)
```

<a id="sym-1507970"></a>

## FOpenGLES::TexStorage2DMultisample

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 246 · function

```
bool FOpenGLES::TexStorage2DMultisample(GLenum Target,GLsizei Samples,GLint InternalFormat,GLsizei Width,GLsizei Height,GLboolean FixedSampleLocations)
```

AST · строки 246–250

```
248 Вызывает glTexStorage2DMultisample(Target, Samples, InternalFormat, Width, Height, FixedSampleLocations)
249 Возвращает true
```

<a id="sym-1507971"></a>

## FOpenGLES::RenderbufferStorageMultisample

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 252 · function

```
void FOpenGLES::RenderbufferStorageMultisample(GLenum Target,GLsizei Samples,GLint InternalFormat,GLsizei Width,GLsizei Height)
```

AST · строки 252–256

```
254 Вызывает check(glRenderbufferStorageMultisampleEXT)
255 Вызывает glRenderbufferStorageMultisampleEXT(Target, Samples, InternalFormat, Width, Height)
```

<a id="sym-1507972"></a>

## FOpenGLES::ClearBufferfv

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 258 · function

```
void FOpenGLES::ClearBufferfv(GLenum Buffer,GLint DrawBufferIndex,const GLfloat * Value)
```

Передаёт управление glClearBufferfv с аргументами Buffer, DrawBufferIndex, Value. Сам вызов записан как отдельная инструкция.

AST · строки 258–261

```
260 Вызывает glClearBufferfv(Buffer, DrawBufferIndex, Value)
```

<a id="sym-1507973"></a>

## FOpenGLES::ClearBufferfi

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 263 · function

```
void FOpenGLES::ClearBufferfi(GLenum Buffer,GLint DrawBufferIndex,GLfloat Depth,GLint Stencil)
```

Передаёт управление glClearBufferfi с аргументами Buffer, DrawBufferIndex, Depth, Stencil. Сам вызов записан как отдельная инструкция.

AST · строки 263–266

```
265 Вызывает glClearBufferfi(Buffer, DrawBufferIndex, Depth, Stencil)
```

<a id="sym-1507974"></a>

## FOpenGLES::ClearBufferiv

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 268 · function

```
void FOpenGLES::ClearBufferiv(GLenum Buffer,GLint DrawBufferIndex,const GLint * Value)
```

Передаёт управление glClearBufferiv с аргументами Buffer, DrawBufferIndex, Value. Сам вызов записан как отдельная инструкция.

AST · строки 268–271

```
270 Вызывает glClearBufferiv(Buffer, DrawBufferIndex, Value)
```

<a id="sym-1507975"></a>

## FOpenGLES::DrawBuffers

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 273 · function

```
void FOpenGLES::DrawBuffers(GLsizei NumBuffers,const GLenum * Buffers)
```

Передаёт управление glDrawBuffers с аргументами NumBuffers, Buffers. Сам вызов записан как отдельная инструкция.

AST · строки 273–276

```
275 Вызывает glDrawBuffers(NumBuffers, Buffers)
```

<a id="sym-1507976"></a>

## FOpenGLES::ReadBuffer

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 278 · function

```
void FOpenGLES::ReadBuffer(GLenum Mode)
```

Передаёт управление glReadBuffer с аргументами Mode. Сам вызов записан как отдельная инструкция.

AST · строки 278–281

```
280 Вызывает glReadBuffer(Mode)
```

<a id="sym-1507977"></a>

## FOpenGLES::DrawBuffer

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 283 · function

```
void FOpenGLES::DrawBuffer(GLenum Mode)
```

Передаёт управление DrawBuffers с аргументами 1, &Mode. Сам вызов записан как отдельная инструкция.

AST · строки 283–286

```
285 Вызывает DrawBuffers(1, &Mode)
```

<a id="sym-1507978"></a>

## FOpenGLES::EnableIndexed

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 288 · function

```
void FOpenGLES::EnableIndexed(GLenum Parameter,GLuint Index)
```

AST · строки 288–300

```
290 Если (bSupportsDrawBuffersBlend)
293   Вызывает glEnableiEXT(Parameter, Index)
295 Иначе
297   Вызывает check(Index == 0)
298   Вызывает glEnable(Parameter)
```

<a id="sym-1507979"></a>

## FOpenGLES::DisableIndexed

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 301 · function

```
void FOpenGLES::DisableIndexed(GLenum Parameter,GLuint Index)
```

AST · строки 301–313

```
303 Если (bSupportsDrawBuffersBlend)
306   Вызывает glDisableiEXT(Parameter, Index)
308 Иначе
310   Вызывает check(Index == 0)
311   Вызывает glDisable(Parameter)
```

<a id="sym-1507980"></a>

## FOpenGLES::ColorMaskIndexed

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 314 · function

```
void FOpenGLES::ColorMaskIndexed(GLuint Index,GLboolean Red,GLboolean Green,GLboolean Blue,GLboolean Alpha)
```

AST · строки 314–326

```
316 Если (bSupportsDrawBuffersBlend)
319   Вызывает glColorMaskiEXT(Index, Red, Green, Blue, Alpha)
321 Иначе
323   Вызывает check(Index == 0)
324   Вызывает glColorMask(Red, Green, Blue, Alpha)
```

<a id="sym-1507981"></a>

## FOpenGLES::BlendEquationi

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 327 · function

```
void FOpenGLES::BlendEquationi(GLuint Buf,GLenum Mode)
```

Передаёт управление glBlendEquationiEXT с аргументами Buf, Mode. Сам вызов записан как отдельная инструкция.

AST · строки 327–331

```
330 Вызывает glBlendEquationiEXT(Buf, Mode)
```

<a id="sym-1507982"></a>

## FOpenGLES::BlendEquationSeparatei

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 332 · function

```
void FOpenGLES::BlendEquationSeparatei(GLuint Buf,GLenum ModeRGB,GLenum ModeAlpha)
```

Передаёт управление glBlendEquationSeparateiEXT с аргументами Buf, ModeRGB, ModeAlpha. Сам вызов записан как отдельная инструкция.

AST · строки 332–336

```
335 Вызывает glBlendEquationSeparateiEXT(Buf, ModeRGB, ModeAlpha)
```

<a id="sym-1507983"></a>

## FOpenGLES::BlendFunci

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 337 · function

```
void FOpenGLES::BlendFunci(GLuint Buf,GLenum Src,GLenum Dst)
```

Передаёт управление glBlendFunciEXT с аргументами Buf, Src, Dst. Сам вызов записан как отдельная инструкция.

AST · строки 337–341

```
340 Вызывает glBlendFunciEXT(Buf, Src, Dst)
```

<a id="sym-1507984"></a>

## FOpenGLES::BlendFuncSeparatei

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 342 · function

```
void FOpenGLES::BlendFuncSeparatei(GLuint Buf,GLenum SrcRGB,GLenum DstRGB,GLenum SrcAlpha,GLenum DstAlpha)
```

Передаёт управление glBlendFuncSeparateiEXT с аргументами Buf, SrcRGB, DstRGB, SrcAlpha, DstAlpha. Сам вызов записан как отдельная инструкция.

AST · строки 342–346

```
345 Вызывает glBlendFuncSeparateiEXT(Buf, SrcRGB, DstRGB, SrcAlpha, DstAlpha)
```

<a id="sym-1507985"></a>

## FOpenGLES::TexBuffer

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 348 · function

```
void FOpenGLES::TexBuffer(GLenum Target,GLenum InternalFormat,GLuint Buffer)
```

Передаёт управление glTexBufferEXT с аргументами Target, InternalFormat, Buffer. Сам вызов записан как отдельная инструкция.

AST · строки 348–352

```
351 Вызывает glTexBufferEXT(Target, InternalFormat, Buffer)
```

<a id="sym-1507986"></a>

## FOpenGLES::TexBufferRange

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 354 · function

```
void FOpenGLES::TexBufferRange(GLenum Target,GLenum InternalFormat,GLuint Buffer,GLintptr Offset,GLsizeiptr Size)
```

Передаёт управление glTexBufferRangeEXT с аргументами Target, InternalFormat, Buffer, Offset, Size. Сам вызов записан как отдельная инструкция.

AST · строки 354–358

```
357 Вызывает glTexBufferRangeEXT(Target, InternalFormat, Buffer, Offset, Size)
```

<a id="sym-1507987"></a>

## FOpenGLES::ProgramUniform4uiv

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 360 · function

```
void FOpenGLES::ProgramUniform4uiv(GLuint Program,GLint Location,GLsizei Count,const GLuint * Value)
```

Передаёт управление glUniform4uiv с аргументами Location, Count, Value. Сам вызов записан как отдельная инструкция.

AST · строки 360–363

```
362 Вызывает glUniform4uiv(Location, Count, Value)
```

<a id="sym-1507988"></a>

## FOpenGLES::SupportsProgramBinary

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 365 · function

```
bool FOpenGLES::SupportsProgramBinary()
```

AST · строки 365–365

```
365 Возвращает bSupportsProgramBinary
```

<a id="sym-1507989"></a>

## FOpenGLES::GetProgramBinary

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 367 · function

```
void FOpenGLES::GetProgramBinary(GLuint Program,GLsizei BufSize,GLsizei * Length,GLenum * BinaryFormat,void * Binary)
```

Передаёт управление glGetProgramBinary с аргументами Program, BufSize, Length, BinaryFormat, Binary. Сам вызов записан как отдельная инструкция.

AST · строки 367–370

```
369 Вызывает glGetProgramBinary(Program, BufSize, Length, BinaryFormat, Binary)
```

<a id="sym-1507990"></a>

## FOpenGLES::ProgramBinary

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 372 · function

```
void FOpenGLES::ProgramBinary(GLuint Program,GLenum BinaryFormat,const void * Binary,GLsizei Length)
```

Передаёт управление glProgramBinary с аргументами Program, BinaryFormat, Binary, Length. Сам вызов записан как отдельная инструкция.

AST · строки 372–375

```
374 Вызывает glProgramBinary(Program, BinaryFormat, Binary, Length)
```

<a id="sym-1507991"></a>

## FOpenGLES::ProgramParameter

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 377 · function

```
void FOpenGLES::ProgramParameter(GLuint Program,GLenum PName,GLint Value)
```

Передаёт управление glProgramParameteri с аргументами Program, PName, Value. Сам вызов записан как отдельная инструкция.

AST · строки 377–380

```
379 Вызывает glProgramParameteri(Program, PName, Value)
```

<a id="sym-1507992"></a>

## FOpenGLES::BindBufferBase

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 382 · function

```
void FOpenGLES::BindBufferBase(GLenum Target,GLuint Index,GLuint Buffer)
```

Передаёт управление glBindBufferBase с аргументами Target, Index, Buffer. Сам вызов записан как отдельная инструкция.

AST · строки 382–385

```
384 Вызывает glBindBufferBase(Target, Index, Buffer)
```

<a id="sym-1507993"></a>

## FOpenGLES::BindBufferRange

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 387 · function

```
void FOpenGLES::BindBufferRange(GLenum Target,GLuint Index,GLuint Buffer,GLintptr Offset,GLsizeiptr Size)
```

Передаёт управление glBindBufferRange с аргументами Target, Index, Buffer, Offset, Size. Сам вызов записан как отдельная инструкция.

AST · строки 387–390

```
389 Вызывает glBindBufferRange(Target, Index, Buffer, Offset, Size)
```

<a id="sym-1507994"></a>

## FOpenGLES::GetUniformBlockIndex

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 392 · function

```
GLuint FOpenGLES::GetUniformBlockIndex(GLuint Program,const GLchar * UniformBlockName)
```

Возвращает результат glGetUniformBlockIndex с аргументами Program, UniformBlockName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 392–395

```
394 Возвращает glGetUniformBlockIndex(Program, UniformBlockName)
```

<a id="sym-1507995"></a>

## FOpenGLES::UniformBlockBinding

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 397 · function

```
void FOpenGLES::UniformBlockBinding(GLuint Program,GLuint UniformBlockIndex,GLuint UniformBlockBinding)
```

Передаёт управление glUniformBlockBinding с аргументами Program, UniformBlockIndex, UniformBlockBinding. Сам вызов записан как отдельная инструкция.

AST · строки 397–400

```
399 Вызывает glUniformBlockBinding(Program, UniformBlockIndex, UniformBlockBinding)
```

<a id="sym-1507996"></a>

## FOpenGLES::BufferSubData

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 402 · function

```
void FOpenGLES::BufferSubData(GLenum Target,GLintptr Offset,GLsizeiptr Size,const GLvoid * Data)
```

Передаёт управление glBufferSubData с аргументами Target, Offset, Size, Data. Сам вызов записан как отдельная инструкция.

AST · строки 402–405

```
404 Вызывает glBufferSubData(Target, Offset, Size, Data)
```

<a id="sym-1507997"></a>

## FOpenGLES::VertexAttribIPointer

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 407 · function

```
void FOpenGLES::VertexAttribIPointer(GLuint Index,GLint Size,GLenum Type,GLsizei Stride,const GLvoid * Pointer)
```

Передаёт управление glVertexAttribIPointer с аргументами Index, Size, Type, Stride, Pointer. Сам вызов записан как отдельная инструкция.

AST · строки 407–410

```
409 Вызывает glVertexAttribIPointer(Index, Size, Type, Stride, Pointer)
```

<a id="sym-1507998"></a>

## FOpenGLES::GenSamplers

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 412 · function

```
void FOpenGLES::GenSamplers(GLsizei Count,GLuint * Samplers)
```

Передаёт управление glGenSamplers с аргументами Count, Samplers. Сам вызов записан как отдельная инструкция.

AST · строки 412–415

```
414 Вызывает glGenSamplers(Count, Samplers)
```

<a id="sym-1507999"></a>

## FOpenGLES::DeleteSamplers

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 417 · function

```
void FOpenGLES::DeleteSamplers(GLsizei Count,GLuint * Samplers)
```

Передаёт управление glDeleteSamplers с аргументами Count, Samplers. Сам вызов записан как отдельная инструкция.

AST · строки 417–420

```
419 Вызывает glDeleteSamplers(Count, Samplers)
```

<a id="sym-1508000"></a>

## FOpenGLES::SetSamplerParameter

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 422 · function

```
void FOpenGLES::SetSamplerParameter(GLuint Sampler,GLenum Parameter,GLint Value)
```

Передаёт управление glSamplerParameteri с аргументами Sampler, Parameter, Value. Сам вызов записан как отдельная инструкция.

AST · строки 422–425

```
424 Вызывает glSamplerParameteri(Sampler, Parameter, Value)
```

