# Записи 1549001–1550000

[По модулям](README.md) · [Предыдущий том](symbols-1549.md) · [Следующий том](symbols-1551.md)

<a id="sym-1549001"></a>

## CreateMobileSceneTextureUniformBuffer

Source/Runtime/Renderer/Public/SceneRenderTargetParameters.h, строка 116 · prototype

```
TRDGUniformBufferRef<FMobileSceneTextureUniformParameters> CreateMobileSceneTextureUniformBuffer(FRDGBuilder & GraphBuilder,const FSceneView & View,EMobileSceneTextureSetupMode SetupMode=EMobileSceneTextureSetupMode::All)
```

[Разбор связанной реализации](symbols-1543.md#sym-1542725)

Комментарий исходника

```
Creates the RDG mobile scene texture uniform buffer.
```

<a id="sym-1549002"></a>

## CreateSceneTextureShaderParameters

Source/Runtime/Renderer/Public/SceneRenderTargetParameters.h, строка 122 · prototype

```
FSceneTextureShaderParameters CreateSceneTextureShaderParameters(FRDGBuilder & GraphBuilder,const FSceneTextures * SceneTextures,ERHIFeatureLevel::Type FeatureLevel,ESceneTextureSetupMode SetupMode=ESceneTextureSetupMode::All)
```

[Разбор связанной реализации](symbols-1543.md#sym-1542726)

Комментарий исходника

```
Returns scene texture shader parameters containing the RDG uniform buffer for either mobile or deferred shading.
```

<a id="sym-1549003"></a>

## CreateSceneTextureShaderParameters

Source/Runtime/Renderer/Public/SceneRenderTargetParameters.h, строка 129 · prototype

```
FSceneTextureShaderParameters CreateSceneTextureShaderParameters(FRDGBuilder & GraphBuilder,const FSceneView & View,ESceneTextureSetupMode SetupMode=ESceneTextureSetupMode::All)
```

[Разбор связанной реализации](symbols-1543.md#sym-1542727)

Комментарий исходника

```
Returns scene texture shader parameters containing the RDG uniform buffer for either mobile or deferred shading.
```

<a id="sym-1549004"></a>

## GetSceneTextureShaderParameters

Source/Runtime/Renderer/Public/SceneRenderTargetParameters.h, строка 134 · prototype

```
FSceneTextureShaderParameters GetSceneTextureShaderParameters(const FSceneView & View)
```

[Разбор связанной реализации](symbols-1543.md#sym-1542728)

<a id="sym-1549005"></a>

## FSceneTextureExtracts::GetUniformBuffer

Source/Runtime/Renderer/Public/SceneRenderTargetParameters.h, строка 148 · function

```
FRHIUniformBuffer * FSceneTextureExtracts::GetUniformBuffer() const
```

AST · строки 148–151

```
150 Возвращает UniformBuffer.IsValid() ? UniformBuffer.GetReference() : MobileUniformBuffer.GetReference()
```

<a id="sym-1549006"></a>

## FSceneTextureExtracts::GetUniformBufferRef

Source/Runtime/Renderer/Public/SceneRenderTargetParameters.h, строка 153 · function

```
TUniformBufferRef<FSceneTextureUniformParameters> FSceneTextureExtracts::GetUniformBufferRef() const
```

AST · строки 153–156

```
155 Возвращает UniformBuffer
```

<a id="sym-1549007"></a>

## FSceneTextureExtracts::GetMobileUniformBufferRef

Source/Runtime/Renderer/Public/SceneRenderTargetParameters.h, строка 158 · function

```
TUniformBufferRef<FMobileSceneTextureUniformParameters> FSceneTextureExtracts::GetMobileUniformBufferRef() const
```

AST · строки 158–161

```
160 Возвращает MobileUniformBuffer
```

<a id="sym-1549008"></a>

## FSceneTextureExtracts::GetShaderParameters

Source/Runtime/Renderer/Public/SceneRenderTargetParameters.h, строка 163 · function

```
FSceneTextureExtractsParameters FSceneTextureExtracts::GetShaderParameters() const
```

AST · строки 163–169

```
165 Объявляет — FSceneTextureExtractsParameters Parameters;
166 Записывает в Parameters.SceneTextures значение UniformBuffer
167 Записывает в Parameters.MobileSceneTextures значение MobileUniformBuffer
168 Возвращает Parameters
```

<a id="sym-1549009"></a>

## FSceneTextureExtracts::GetDepthTexture

Source/Runtime/Renderer/Public/SceneRenderTargetParameters.h, строка 171 · prototype

```
FRHITexture * FSceneTextureExtracts::GetDepthTexture() const
```

[Разбор связанной реализации](symbols-1543.md#sym-1542711)

<a id="sym-1549010"></a>

## FSceneTextureExtracts::QueueExtractions

Source/Runtime/Renderer/Public/SceneRenderTargetParameters.h, строка 173 · prototype

```
void FSceneTextureExtracts::QueueExtractions(FRDGBuilder & GraphBuilder,const FSceneTextures & SceneTextures)
```

[Разбор связанной реализации](symbols-1543.md#sym-1542712)

<a id="sym-1549011"></a>

## FSceneTextureExtracts::Release

Source/Runtime/Renderer/Public/SceneRenderTargetParameters.h, строка 176 · prototype

```
void FSceneTextureExtracts::Release()
```

[Разбор связанной реализации](symbols-1543.md#sym-1542715)

<a id="sym-1549012"></a>

## FSceneTextureExtracts::ReleaseRHI

Source/Runtime/Renderer/Public/SceneRenderTargetParameters.h, строка 177 · function

```
void FSceneTextureExtracts::ReleaseRHI()
```

Передаёт управление Release без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 177–177

```
177 Вызывает Release()
```

<a id="sym-1549013"></a>

## GetSceneTextureExtracts

Source/Runtime/Renderer/Public/SceneRenderTargetParameters.h, строка 194 · prototype

```
const FSceneTextureExtracts & GetSceneTextureExtracts()
```

[Разбор связанной реализации](symbols-1543.md#sym-1542716)

Комментарий исходника

```
Returns the global scene texture extracts struct.
```

<a id="sym-1549014"></a>

## GetSceneTextureExtentFromView

Source/Runtime/Renderer/Public/SceneRenderTargetParameters.h, строка 197 · prototype

```
FIntPoint GetSceneTextureExtentFromView(const FViewInfo & View)
```

[Разбор связанной реализации](symbols-1543.md#sym-1542732)

Комментарий исходника

```
Pass through to View.GetSceneTexturesConfig().Extent, useful in headers where the FViewInfo structure isn't exposed.
```

<a id="sym-1549015"></a>

## ResetSceneTextureExtentHistory

Source/Runtime/Renderer/Public/SceneRenderTargetParameters.h, строка 202 · prototype

```
void ResetSceneTextureExtentHistory()
```

[Разбор связанной реализации](symbols-1543.md#sym-1542692)

Комментарий исходника

```
Resets the scene texture extent history. Call this method after rendering with very large render
 targets. The next scene render will create them at the requested size.
```

<a id="sym-1549016"></a>

## CreateSystemTextures

Source/Runtime/Renderer/Public/SceneRenderTargetParameters.h, строка 205 · prototype

```
void CreateSystemTextures(FRDGBuilder & GraphBuilder)
```

[Разбор связанной реализации](symbols-1543.md#sym-1542734)

Комментарий исходника

```
Registers system textures into RDG.
```

<a id="sym-1549017"></a>

## IsSceneTexturesValid

Source/Runtime/Renderer/Public/SceneRenderTargetParameters.h, строка 210 · prototype

```
bool IsSceneTexturesValid()
```

[Разбор связанной реализации](symbols-1543.md#sym-1542730)

Комментарий исходника

```
Returns whether scene textures have been initialized.
```

<a id="sym-1549018"></a>

## GetSceneTextureExtent

Source/Runtime/Renderer/Public/SceneRenderTargetParameters.h, строка 214 · prototype

```
FIntPoint GetSceneTextureExtent()
```

[Разбор связанной реализации](symbols-1543.md#sym-1542731)

Комментарий исходника

```
Returns the full-resolution scene texture extent.
```

<a id="sym-1549019"></a>

## GetSceneTextureFeatureLevel

Source/Runtime/Renderer/Public/SceneRenderTargetParameters.h, строка 218 · prototype

```
ERHIFeatureLevel::Type GetSceneTextureFeatureLevel()
```

[Разбор связанной реализации](symbols-1543.md#sym-1542733)

Комментарий исходника

```
Returns the feature level being used by the renderer.
```

<a id="sym-1549020"></a>

## UE::Renderer::Private::IShadowInvalidatingInstances::~IShadowInvalidatingInstances

Source/Runtime/Renderer/Public/SceneRendererInterface.h, строка 31 · prototype

```
UE::Renderer::Private::IShadowInvalidatingInstances::~IShadowInvalidatingInstances()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1549021"></a>

## UE::Renderer::Private::IShadowInvalidatingInstances::AddPrimitive

Source/Runtime/Renderer/Public/SceneRendererInterface.h, строка 37 · prototype

```
void UE::Renderer::Private::IShadowInvalidatingInstances::AddPrimitive(const FPrimitiveSceneInfo * PrimitiveSceneInfo)
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1549022"></a>

## UE::Renderer::Private::IShadowInvalidatingInstances::AddInstanceRange

Source/Runtime/Renderer/Public/SceneRendererInterface.h, строка 43 · prototype

```
void UE::Renderer::Private::IShadowInvalidatingInstances::AddInstanceRange(FPersistentPrimitiveIndex PersistentPrimitiveIndex,uint32 InstanceSceneDataOffset,uint32 NumInstanceSceneDataEntries)
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1549023"></a>

## ISceneRenderer::~ISceneRenderer

Source/Runtime/Renderer/Public/SceneRendererInterface.h, строка 54 · prototype

```
ISceneRenderer::~ISceneRenderer()
```

Явное объявление · строки 54–54

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1549024"></a>

## ISceneRenderer::GetScene

Source/Runtime/Renderer/Public/SceneRendererInterface.h, строка 56 · prototype

```
FScene * ISceneRenderer::GetScene()
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1549025"></a>

## ISceneRenderer::GetSceneUniforms

Source/Runtime/Renderer/Public/SceneRendererInterface.h, строка 57 · prototype

```
const FSceneUniformBuffer & ISceneRenderer::GetSceneUniforms() const
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1549026"></a>

## ISceneRenderer::GetSceneUniforms

Source/Runtime/Renderer/Public/SceneRendererInterface.h, строка 58 · prototype

```
FSceneUniformBuffer & ISceneRenderer::GetSceneUniforms()
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1549027"></a>

## ISceneRenderer::GetSceneUniformBufferRef

Source/Runtime/Renderer/Public/SceneRendererInterface.h, строка 60 · prototype

```
TRDGUniformBufferRef<FSceneUniformParameters> ISceneRenderer::GetSceneUniformBufferRef(FRDGBuilder & GraphBuilder)
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1549028"></a>

## ISceneRenderer::GetShadowInvalidatingInstancesInterface

Source/Runtime/Renderer/Public/SceneRendererInterface.h, строка 67 · function

```
UE::Renderer::Private::IShadowInvalidatingInstances * ISceneRenderer::GetShadowInvalidatingInstancesInterface(const FSceneView * SceneView)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 67–67

```
67 Возвращает nullptr
```

<a id="sym-1549029"></a>

## GetSceneUniformBufferRef

Source/Runtime/Renderer/Public/SceneRendererInterface.h, строка 70 · prototype

```
TRDGUniformBufferRef<FSceneUniformParameters> GetSceneUniformBufferRef(FRDGBuilder & GraphBuilder,const FSceneView & View)
```

[Разбор связанной реализации](symbols-1543.md#sym-1542141)

<a id="sym-1549030"></a>

## IsHMDHiddenAreaMaskActive

Source/Runtime/Renderer/Public/ScreenPass.h, строка 23 · prototype

```
bool IsHMDHiddenAreaMaskActive()
```

Комментарий исходника

```
Returns whether a HMD hidden area mask is being used for VR.
```

<a id="sym-1549031"></a>

## GetMiniFontTexture

Source/Runtime/Renderer/Public/ScreenPass.h, строка 26 · prototype

```
FRHITexture * GetMiniFontTexture()
```

[Разбор связанной реализации](symbols-1544.md#sym-1543261)

Комментарий исходника

```
Returns the global engine mini font texture.
```

<a id="sym-1549032"></a>

## TryCreateViewFamilyTexture

Source/Runtime/Renderer/Public/ScreenPass.h, строка 29 · prototype

```
FRDGTextureRef TryCreateViewFamilyTexture(FRDGBuilder & GraphBuilder,const FSceneViewFamily & ViewFamily)
```

[Разбор связанной реализации](symbols-1544.md#sym-1543262)

Комментарий исходника

```
Creates and returns an RDG texture for the view family output. Returns null if no RHI texture exists.
```

<a id="sym-1549033"></a>

## TryCreateViewFamilyDepthTexture

Source/Runtime/Renderer/Public/ScreenPass.h, строка 30 · prototype

```
FRDGTextureRef TryCreateViewFamilyDepthTexture(FRDGBuilder & GraphBuilder,const FSceneViewFamily & ViewFamily)
```

[Разбор связанной реализации](symbols-1544.md#sym-1543263)

<a id="sym-1549034"></a>

## FScreenPassVS::FScreenPassVS

Source/Runtime/Renderer/Public/ScreenPass.h, строка 38 · prototype

```
FScreenPassVS::FScreenPassVS()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1549035"></a>

## FScreenPassVS::FScreenPassVS

Source/Runtime/Renderer/Public/ScreenPass.h, строка 39 · function

```
FScreenPassVS::FScreenPassVS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

AST · строки 39–41

```
40 Инициализирует — : FGlobalShader(Initializer)
41 Пустое тело функции.
```

<a id="sym-1549036"></a>

## FScreenPassTexture::FScreenPassTexture

Source/Runtime/Renderer/Public/ScreenPass.h, строка 47 · function

```
FScreenPassTexture::FScreenPassTexture()
```

AST · строки 47–47

```
47 Пустое тело функции.
```

<a id="sym-1549037"></a>

## FScreenPassTexture::FScreenPassTexture

Source/Runtime/Renderer/Public/ScreenPass.h, строка 49 · prototype

```
FScreenPassTexture::FScreenPassTexture(FRDGTextureRef InTexture)
```

[Разбор связанной реализации](symbols-1550.md#sym-1549139)

<a id="sym-1549038"></a>

## FScreenPassTexture::FScreenPassTexture

Source/Runtime/Renderer/Public/ScreenPass.h, строка 50 · prototype

```
FScreenPassTexture::FScreenPassTexture(const FScreenPassTextureSlice & ScreenTexture)
```

[Разбор связанной реализации](symbols-1550.md#sym-1549142)

<a id="sym-1549039"></a>

## FScreenPassTexture::FScreenPassTexture

Source/Runtime/Renderer/Public/ScreenPass.h, строка 52 · prototype

```
FScreenPassTexture::FScreenPassTexture(FRDGTextureRef InTexture,FIntRect InViewRect)
```

[Разбор связанной реализации](symbols-1550.md#sym-1549141)

<a id="sym-1549040"></a>

## FScreenPassTexture::CopyFromSlice

Source/Runtime/Renderer/Public/ScreenPass.h, строка 56 · prototype

```
FScreenPassTexture FScreenPassTexture::CopyFromSlice(FRDGBuilder & GraphBuilder,const FScreenPassTextureSlice & ScreenTextureSlice,FScreenPassTexture OverrideOutput=FScreenPassTexture (),uint32 MultiViewCount=0)
```

[Разбор связанной реализации](symbols-1544.md#sym-1543264)

Комментарий исходника

```
Returns a 2D texture from the input slice. A copy is used if the input is a slice of a 2D texture array, or the override output is active.
If a MultiViewCount is set, that number of slices will be copied. This mode of use is incompatible with TSR, which outputs a Texture2DArray to represent SceneColor history rather than multi-view slices.
```

<a id="sym-1549041"></a>

## FScreenPassTexture::IsValid

Source/Runtime/Renderer/Public/ScreenPass.h, строка 58 · prototype

```
bool FScreenPassTexture::IsValid() const
```

[Разбор связанной реализации](symbols-1550.md#sym-1549143)

<a id="sym-1549042"></a>

## FScreenPassTexture::operator ==

Source/Runtime/Renderer/Public/ScreenPass.h, строка 60 · prototype

```
bool FScreenPassTexture::operator ==(FScreenPassTexture Other) const
```

[Разбор связанной реализации](symbols-1550.md#sym-1549144)

<a id="sym-1549043"></a>

## FScreenPassTexture::operator !=

Source/Runtime/Renderer/Public/ScreenPass.h, строка 61 · prototype

```
bool FScreenPassTexture::operator !=(FScreenPassTexture Other) const
```

[Разбор связанной реализации](symbols-1550.md#sym-1549145)

<a id="sym-1549044"></a>

## FScreenPassTexture::UpdateVisualizeTextureExtent

Source/Runtime/Renderer/Public/ScreenPass.h, строка 63 · prototype

```
void FScreenPassTexture::UpdateVisualizeTextureExtent()
```

[Разбор связанной реализации](symbols-1550.md#sym-1549140)

<a id="sym-1549045"></a>

## FScreenPassTextureSlice::FScreenPassTextureSlice

Source/Runtime/Renderer/Public/ScreenPass.h, строка 72 · prototype

```
FScreenPassTextureSlice::FScreenPassTextureSlice()
```

Явное объявление · строки 72–72

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1549046"></a>

## FScreenPassTextureSlice::FScreenPassTextureSlice

Source/Runtime/Renderer/Public/ScreenPass.h, строка 74 · prototype

```
FScreenPassTextureSlice::FScreenPassTextureSlice(FRDGTextureSRVRef InTextureSRV,FIntRect InViewRect)
```

[Разбор связанной реализации](symbols-1550.md#sym-1549146)

<a id="sym-1549047"></a>

## FScreenPassTextureSlice::CreateFromScreenPassTexture

Source/Runtime/Renderer/Public/ScreenPass.h, строка 76 · prototype

```
FScreenPassTextureSlice FScreenPassTextureSlice::CreateFromScreenPassTexture(FRDGBuilder & GraphBuilder,const FScreenPassTexture & ScreenTexture)
```

[Разбор связанной реализации](symbols-1544.md#sym-1543265)

<a id="sym-1549048"></a>

## FScreenPassTextureSlice::IsValid

Source/Runtime/Renderer/Public/ScreenPass.h, строка 78 · prototype

```
bool FScreenPassTextureSlice::IsValid() const
```

[Разбор связанной реализации](symbols-1550.md#sym-1549147)

<a id="sym-1549049"></a>

## FScreenPassTextureSlice::operator ==

Source/Runtime/Renderer/Public/ScreenPass.h, строка 80 · prototype

```
bool FScreenPassTextureSlice::operator ==(FScreenPassTextureSlice Other) const
```

[Разбор связанной реализации](symbols-1550.md#sym-1549148)

<a id="sym-1549050"></a>

## FScreenPassTextureSlice::operator !=

Source/Runtime/Renderer/Public/ScreenPass.h, строка 81 · prototype

```
bool FScreenPassTextureSlice::operator !=(FScreenPassTextureSlice Other) const
```

[Разбор связанной реализации](symbols-1550.md#sym-1549149)

<a id="sym-1549051"></a>

## FScreenPassRenderTarget::CreateFromInput

Source/Runtime/Renderer/Public/ScreenPass.h, строка 90 · prototype

```
FScreenPassRenderTarget FScreenPassRenderTarget::CreateFromInput(FRDGBuilder & GraphBuilder,FScreenPassTexture Input,ERenderTargetLoadAction OutputLoadAction,const TCHAR * OutputName)
```

[Разбор связанной реализации](symbols-1544.md#sym-1543266)

<a id="sym-1549052"></a>

## FScreenPassRenderTarget::CreateFromInput

Source/Runtime/Renderer/Public/ScreenPass.h, строка 96 · prototype

```
FScreenPassRenderTarget FScreenPassRenderTarget::CreateFromInput(FRDGBuilder & GraphBuilder,FRDGTexture * InputTexture,FIntPoint Extent,ERenderTargetLoadAction OutputLoadAction,const TCHAR * OutputName)
```

[Разбор связанной реализации](symbols-1544.md#sym-1543267)

<a id="sym-1549053"></a>

## FScreenPassRenderTarget::CreateViewFamilyOutput

Source/Runtime/Renderer/Public/ScreenPass.h, строка 103 · prototype

```
FScreenPassRenderTarget FScreenPassRenderTarget::CreateViewFamilyOutput(FRDGTextureRef ViewFamilyTexture,const FViewInfo & View)
```

[Разбор связанной реализации](symbols-1544.md#sym-1543268)

<a id="sym-1549054"></a>

## FScreenPassRenderTarget::FScreenPassRenderTarget

Source/Runtime/Renderer/Public/ScreenPass.h, строка 105 · prototype

```
FScreenPassRenderTarget::FScreenPassRenderTarget()
```

Явное объявление · строки 105–105

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1549055"></a>

## FScreenPassRenderTarget::FScreenPassRenderTarget

Source/Runtime/Renderer/Public/ScreenPass.h, строка 107 · function

```
FScreenPassRenderTarget::FScreenPassRenderTarget(FScreenPassTexture InTexture)
```

AST · строки 107–115

```
108 Инициализирует — : FScreenPassTexture(InTexture)
111 Если (ViewRect.Min != FIntPoint::ZeroValue || (Texture && Texture->Desc.Extent != ViewRect.Max))
113   Записывает в LoadAction значение ERenderTargetLoadAction::ELoad
```

<a id="sym-1549056"></a>

## FScreenPassRenderTarget::FScreenPassRenderTarget

Source/Runtime/Renderer/Public/ScreenPass.h, строка 117 · function

```
FScreenPassRenderTarget::FScreenPassRenderTarget(FScreenPassTexture InTexture,ERenderTargetLoadAction InLoadAction)
```

AST · строки 117–120

```
118 Инициализирует — : FScreenPassTexture(InTexture) , LoadAction(InLoadAction)
120 Пустое тело функции.
```

<a id="sym-1549057"></a>

## FScreenPassRenderTarget::FScreenPassRenderTarget

Source/Runtime/Renderer/Public/ScreenPass.h, строка 122 · function

```
FScreenPassRenderTarget::FScreenPassRenderTarget(FRDGTextureRef InTexture,ERenderTargetLoadAction InLoadAction)
```

AST · строки 122–125

```
123 Инициализирует — : FScreenPassTexture(InTexture) , LoadAction(InLoadAction)
125 Пустое тело функции.
```

<a id="sym-1549058"></a>

## FScreenPassRenderTarget::FScreenPassRenderTarget

Source/Runtime/Renderer/Public/ScreenPass.h, строка 127 · function

```
FScreenPassRenderTarget::FScreenPassRenderTarget(FRDGTextureRef InTexture,FIntRect InViewRect,ERenderTargetLoadAction InLoadAction)
```

AST · строки 127–130

```
128 Инициализирует — : FScreenPassTexture(InTexture, InViewRect) , LoadAction(InLoadAction)
130 Пустое тело функции.
```

<a id="sym-1549059"></a>

## FScreenPassRenderTarget::operator ==

Source/Runtime/Renderer/Public/ScreenPass.h, строка 132 · prototype

```
bool FScreenPassRenderTarget::operator ==(FScreenPassRenderTarget Other) const
```

[Разбор связанной реализации](symbols-1550.md#sym-1549150)

<a id="sym-1549060"></a>

## FScreenPassRenderTarget::operator !=

Source/Runtime/Renderer/Public/ScreenPass.h, строка 133 · prototype

```
bool FScreenPassRenderTarget::operator !=(FScreenPassRenderTarget Other) const
```

[Разбор связанной реализации](symbols-1550.md#sym-1549151)

<a id="sym-1549061"></a>

## FScreenPassRenderTarget::GetRenderTargetBinding

Source/Runtime/Renderer/Public/ScreenPass.h, строка 135 · prototype

```
FRenderTargetBinding FScreenPassRenderTarget::GetRenderTargetBinding() const
```

[Разбор связанной реализации](symbols-1550.md#sym-1549152)

<a id="sym-1549062"></a>

## FScreenPassTextureViewport::FScreenPassTextureViewport

Source/Runtime/Renderer/Public/ScreenPass.h, строка 144 · prototype

```
FScreenPassTextureViewport::FScreenPassTextureViewport()
```

Явное объявление · строки 144–144

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1549063"></a>

## FScreenPassTextureViewport::FScreenPassTextureViewport

Source/Runtime/Renderer/Public/ScreenPass.h, строка 146 · function

```
FScreenPassTextureViewport::FScreenPassTextureViewport(FIntRect InRect)
```

AST · строки 146–149

```
147 Инициализирует — : Extent(InRect.Max) , Rect(InRect)
149 Пустое тело функции.
```

<a id="sym-1549064"></a>

## FScreenPassTextureViewport::FScreenPassTextureViewport

Source/Runtime/Renderer/Public/ScreenPass.h, строка 151 · prototype

```
FScreenPassTextureViewport::FScreenPassTextureViewport(FScreenPassTexture InTexture)
```

[Разбор связанной реализации](symbols-1550.md#sym-1549153)

<a id="sym-1549065"></a>

## FScreenPassTextureViewport::FScreenPassTextureViewport

Source/Runtime/Renderer/Public/ScreenPass.h, строка 152 · prototype

```
FScreenPassTextureViewport::FScreenPassTextureViewport(FScreenPassTextureSlice InTexture)
```

[Разбор связанной реализации](symbols-1550.md#sym-1549154)

<a id="sym-1549066"></a>

## FScreenPassTextureViewport::FScreenPassTextureViewport

Source/Runtime/Renderer/Public/ScreenPass.h, строка 154 · function

```
FScreenPassTextureViewport::FScreenPassTextureViewport(FRDGTextureRef InTexture)
```

AST · строки 154–156

```
155 Инициализирует — : FScreenPassTextureViewport(FScreenPassTexture(InTexture))
156 Пустое тело функции.
```

<a id="sym-1549067"></a>

## FScreenPassTextureViewport::FScreenPassTextureViewport

Source/Runtime/Renderer/Public/ScreenPass.h, строка 158 · function

```
FScreenPassTextureViewport::FScreenPassTextureViewport(FIntPoint InExtent)
```

AST · строки 158–161

```
159 Инициализирует — : Extent(InExtent) , Rect(FIntPoint::ZeroValue, InExtent)
161 Пустое тело функции.
```

<a id="sym-1549068"></a>

## FScreenPassTextureViewport::FScreenPassTextureViewport

Source/Runtime/Renderer/Public/ScreenPass.h, строка 163 · function

```
FScreenPassTextureViewport::FScreenPassTextureViewport(FIntPoint InExtent,FIntRect InRect)
```

AST · строки 163–166

```
164 Инициализирует — : Extent(InExtent) , Rect(InRect)
166 Пустое тело функции.
```

<a id="sym-1549069"></a>

## FScreenPassTextureViewport::FScreenPassTextureViewport

Source/Runtime/Renderer/Public/ScreenPass.h, строка 168 · function

```
FScreenPassTextureViewport::FScreenPassTextureViewport(FRDGTextureRef InTexture,FIntRect InRect)
```

AST · строки 168–170

```
169 Инициализирует — : FScreenPassTextureViewport(FScreenPassTexture(InTexture, InRect))
170 Пустое тело функции.
```

<a id="sym-1549070"></a>

## FScreenPassTextureViewport::operator ==

Source/Runtime/Renderer/Public/ScreenPass.h, строка 172 · prototype

```
bool FScreenPassTextureViewport::operator ==(const FScreenPassTextureViewport & Other) const
```

[Разбор связанной реализации](symbols-1550.md#sym-1549155)

<a id="sym-1549071"></a>

## FScreenPassTextureViewport::operator !=

Source/Runtime/Renderer/Public/ScreenPass.h, строка 173 · prototype

```
bool FScreenPassTextureViewport::operator !=(const FScreenPassTextureViewport & Other) const
```

[Разбор связанной реализации](symbols-1550.md#sym-1549156)

<a id="sym-1549072"></a>

## FScreenPassTextureViewport::IsEmpty

Source/Runtime/Renderer/Public/ScreenPass.h, строка 176 · prototype

```
bool FScreenPassTextureViewport::IsEmpty() const
```

[Разбор связанной реализации](symbols-1550.md#sym-1549157)

Комментарий исходника

```
Returns whether the viewport contains an empty viewport or extent.
```

<a id="sym-1549073"></a>

## FScreenPassTextureViewport::IsFullscreen

Source/Runtime/Renderer/Public/ScreenPass.h, строка 179 · prototype

```
bool FScreenPassTextureViewport::IsFullscreen() const
```

[Разбор связанной реализации](symbols-1550.md#sym-1549158)

Комментарий исходника

```
Returns whether the viewport covers the full extent of the texture.
```

<a id="sym-1549074"></a>

## FScreenPassTextureViewport::GetRectToExtentRatio

Source/Runtime/Renderer/Public/ScreenPass.h, строка 182 · prototype

```
FVector2D FScreenPassTextureViewport::GetRectToExtentRatio() const
```

[Разбор связанной реализации](symbols-1550.md#sym-1549159)

Комментарий исходника

```
Returns the ratio of rect size to extent along each axis.
```

<a id="sym-1549075"></a>

## GetDownscaledExtent

Source/Runtime/Renderer/Public/ScreenPass.h, строка 192 · prototype

```
FIntPoint GetDownscaledExtent(FIntPoint Extent,FIntPoint Divisor)
```

Комментарий исходника

```
Returns an extent downscaled by a multiple of the integer divisor (and clamped to 1).
```

<a id="sym-1549076"></a>

## GetScaledExtent

Source/Runtime/Renderer/Public/ScreenPass.h, строка 195 · prototype

```
FIntPoint GetScaledExtent(FIntPoint Extent,FVector2D Multiplier)
```

Комментарий исходника

```
Returns an extent scaled by the floating point scale factor.
```

<a id="sym-1549077"></a>

## GetScaledExtent

Source/Runtime/Renderer/Public/ScreenPass.h, строка 196 · prototype

```
FIntPoint GetScaledExtent(FIntPoint Extent,float Multiplier)
```

Реализация для этой записи пока не установлена.

<a id="sym-1549078"></a>

## GetDownscaledRect

Source/Runtime/Renderer/Public/ScreenPass.h, строка 199 · prototype

```
FIntRect GetDownscaledRect(FIntRect Rect,FIntPoint Divisor)
```

Комментарий исходника

```
Returns a rect downscaled by a multiple of the integer divisor.
```

<a id="sym-1549079"></a>

## GetScaledRect

Source/Runtime/Renderer/Public/ScreenPass.h, строка 202 · prototype

```
FIntRect GetScaledRect(FIntRect Rect,FVector2D Multiplier)
```

Комментарий исходника

```
Returns a rect scaled by the floating point scale factor.
```

<a id="sym-1549080"></a>

## GetScaledRect

Source/Runtime/Renderer/Public/ScreenPass.h, строка 203 · prototype

```
FIntRect GetScaledRect(FIntRect Rect,float Multiplier)
```

Реализация для этой записи пока не установлена.

<a id="sym-1549081"></a>

## GetDownscaledViewport

Source/Runtime/Renderer/Public/ScreenPass.h, строка 206 · prototype

```
FScreenPassTextureViewport GetDownscaledViewport(FScreenPassTextureViewport Viewport,FIntPoint Divisor)
```

Комментарий исходника

```
Returns the texture viewport downscaled by an integer divisor.
```

<a id="sym-1549082"></a>

## GetScaledViewport

Source/Runtime/Renderer/Public/ScreenPass.h, строка 209 · prototype

```
FScreenPassTextureViewport GetScaledViewport(FScreenPassTextureViewport Viewport,FVector2D Multiplier)
```

Комментарий исходника

```
Returns the texture viewport scaled by a float multiplier.
```

<a id="sym-1549083"></a>

## GetRectFromExtent

Source/Runtime/Renderer/Public/ScreenPass.h, строка 212 · prototype

```
FIntRect GetRectFromExtent(FIntPoint Extent)
```

Комментарий исходника

```
Returns a rect with the min point at the origin and the max point at Extent.
```

<a id="sym-1549084"></a>

## SHADER_PARAMETER

Source/Runtime/Renderer/Public/ScreenPass.h, строка 217 · prototype

```
FScreenPassTextureViewportParameters, SHADER_PARAMETER(FVector2f,Extent)
```

[Одноимённые определения макроса](macros.md#macro-1779)

Комментарий исходника

```
Texture extent in pixels.
```

<a id="sym-1549085"></a>

## FScreenTransform::FScreenTransform

Source/Runtime/Renderer/Public/ScreenPass.h, строка 291 · function

```
FScreenTransform::FScreenTransform()
```

AST · строки 291–292

```
292 Пустое тело функции.
```

<a id="sym-1549086"></a>

## FScreenTransform::FScreenTransform

Source/Runtime/Renderer/Public/ScreenPass.h, строка 294 · function

```
FScreenTransform::FScreenTransform(const FVector2f & InScale,const FVector2f & InBias)
```

AST · строки 294–297

```
295 Инициализирует — : Scale(InScale) , Bias(InBias)
297 Пустое тело функции.
```

<a id="sym-1549087"></a>

## FScreenTransform::Invert

Source/Runtime/Renderer/Public/ScreenPass.h, строка 309 · prototype

```
FScreenTransform FScreenTransform::Invert(const FScreenTransform & AToB)
```

[Разбор связанной реализации](symbols-1550.md#sym-1549160)

Комментарий исходника

```
Invert a transformation AToB to BToA.
```

<a id="sym-1549088"></a>

## FScreenTransform::ChangeRectFromTo

Source/Runtime/Renderer/Public/ScreenPass.h, строка 312 · prototype

```
FScreenTransform FScreenTransform::ChangeRectFromTo(FVector2f SourceOffset,FVector2f SourceExtent,FVector2f DestinationOffset,FVector2f DestinationExtent)
```

[Разбор связанной реализации](symbols-1550.md#sym-1549177)

Комментарий исходника

```
Change of coordinate to map from a rectangle to another.
```

<a id="sym-1549089"></a>

## FScreenTransform::ChangeRectFromTo

Source/Runtime/Renderer/Public/ScreenPass.h, строка 315 · prototype

```
FScreenTransform FScreenTransform::ChangeRectFromTo(const FIntRect & SrcViewport,const FIntRect & DestViewport)
```

[Разбор связанной реализации](symbols-1550.md#sym-1549178)

<a id="sym-1549090"></a>

## FScreenTransform::ChangeTextureBasisFromTo

Source/Runtime/Renderer/Public/ScreenPass.h, строка 336 · prototype

```
FScreenTransform FScreenTransform::ChangeTextureBasisFromTo(const FIntPoint & TextureExtent,const FIntRect & TextureViewport,ETextureBasis SrcBasis,ETextureBasis DestBasis)
```

Комментарий исходника

```
Change of basis for texture coordinate.
```

<a id="sym-1549091"></a>

## FScreenTransform::ChangeTextureBasisFromTo

Source/Runtime/Renderer/Public/ScreenPass.h, строка 340 · function

```
FScreenTransform FScreenTransform::ChangeTextureBasisFromTo(const FScreenPassTextureViewport & TextureViewport,ETextureBasis SrcBasis,ETextureBasis DestBasis)
```

Возвращает результат ChangeTextureBasisFromTo с аргументами TextureViewport.Extent, TextureViewport.Rect, SrcBasis, DestBasis. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 340–345

```
344 Возвращает ChangeTextureBasisFromTo(TextureViewport.Extent, TextureViewport.Rect, SrcBasis, DestBasis)
```

<a id="sym-1549092"></a>

## FScreenTransform::ChangeTextureBasisFromTo

Source/Runtime/Renderer/Public/ScreenPass.h, строка 347 · function

```
FScreenTransform FScreenTransform::ChangeTextureBasisFromTo(const FScreenPassTexture & Texture,ETextureBasis SrcBasis,ETextureBasis DestBasis)
```

AST · строки 347–352

```
351 Возвращает ChangeTextureBasisFromTo(FScreenPassTextureViewport(Texture.Texture, Texture.ViewRect), SrcBasis, DestBasis)
```

<a id="sym-1549093"></a>

## FScreenTransform::ChangeTextureUVCoordinateFromTo

Source/Runtime/Renderer/Public/ScreenPass.h, строка 355 · prototype

```
FScreenTransform FScreenTransform::ChangeTextureUVCoordinateFromTo(const FScreenPassTextureViewport & SrcViewport,const FScreenPassTextureViewport & DestViewport)
```

[Разбор связанной реализации](symbols-1544.md#sym-1543270)

Комментарий исходника

```
Change TextureUV coordinate from one texture to another, taking into account change in texture extent too.
```

<a id="sym-1549094"></a>

## FScreenTransform::SvPositionToViewportUV

Source/Runtime/Renderer/Public/ScreenPass.h, строка 359 · prototype

```
FScreenTransform FScreenTransform::SvPositionToViewportUV(const FIntRect & SrcViewport)
```

[Разбор связанной реализации](symbols-1544.md#sym-1543271)

<a id="sym-1549095"></a>

## FScreenTransform::DispatchThreadIdToViewportUV

Source/Runtime/Renderer/Public/ScreenPass.h, строка 360 · prototype

```
FScreenTransform FScreenTransform::DispatchThreadIdToViewportUV(const FIntRect & SrcViewport)
```

[Разбор связанной реализации](symbols-1544.md#sym-1543272)

<a id="sym-1549096"></a>

## SHADER_PARAMETER_STRUCT_INCLUDE

Source/Runtime/Renderer/Public/ScreenPass.h, строка 365 · prototype

```
FScreenPassTextureInput, SHADER_PARAMETER_STRUCT_INCLUDE(FScreenPassTextureViewportParameters,Viewport)
```

[Одноимённые определения макроса](macros.md#macro-1789)

<a id="sym-1549097"></a>

## GetScreenPassTextureInput

Source/Runtime/Renderer/Public/ScreenPass.h, строка 377 · prototype

```
FScreenPassTextureSliceInput GetScreenPassTextureInput(FScreenPassTextureSlice Input,FRHISamplerState * Sampler)
```

Реализация для этой записи пока не установлена.

<a id="sym-1549098"></a>

## FScreenPassPipelineState::FScreenPassPipelineState

Source/Runtime/Renderer/Public/ScreenPass.h, строка 387 · prototype

```
FScreenPassPipelineState::FScreenPassPipelineState()
```

Явное объявление · строки 387–387

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1549099"></a>

## FScreenPassPipelineState::FScreenPassPipelineState

Source/Runtime/Renderer/Public/ScreenPass.h, строка 389 · function

```
FScreenPassPipelineState::FScreenPassPipelineState(const TShaderRef<FShader> & InVertexShader,const TShaderRef<FShader> & InPixelShader,FRHIBlendState * InBlendState=FDefaultBlendState::GetRHI (),FRHIDepthStencilState * InDepthStencilState=FDefaultDepthStencilState::GetRHI (),uint8 InStencilRef=0,FRHIVertexDeclaration * InVertexDeclaration=GFilterVertexDeclaration.VertexDeclarationRHI)
```

AST · строки 389–402

```
396 Инициализирует — : VertexShader(InVertexShader) , PixelShader(InPixelShader) , BlendState(InBlendState) , DepthStencilState(InDepthStencilState) , VertexDeclaration(InVertexDeclaration) , StencilRef(InStencilRef)
402 Пустое тело функции.
```

<a id="sym-1549100"></a>

## FScreenPassPipelineState::Validate

Source/Runtime/Renderer/Public/ScreenPass.h, строка 404 · function

```
void FScreenPassPipelineState::Validate() const
```

AST · строки 404–411

```
406 Вызывает check(VertexShader.IsValid())
407 Вызывает check(PixelShader.IsValid())
408 Вызывает check(BlendState)
409 Вызывает check(DepthStencilState)
410 Вызывает check(VertexDeclaration)
```

<a id="sym-1549101"></a>

## SetScreenPassPipelineState

Source/Runtime/Renderer/Public/ScreenPass.h, строка 422 · prototype

```
void SetScreenPassPipelineState(FRHICommandList & RHICmdList,const FScreenPassPipelineState & ScreenPassDraw)
```

[Разбор связанной реализации](symbols-1544.md#sym-1543273)

Комментарий исходника

```
Helper function which sets the pipeline state object on the command list prior to invoking a screen pass.
```

<a id="sym-1549102"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Renderer/Public/ScreenPass.h, строка 431 · prototype

```
ENUM_CLASS_FLAGS(EScreenPassDrawFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1549103"></a>

## FScreenPassViewInfo::FScreenPassViewInfo

Source/Runtime/Renderer/Public/ScreenPass.h, строка 441 · function

```
FScreenPassViewInfo::FScreenPassViewInfo()
```

AST · строки 441–444

```
442 Инициализирует — : FScreenPassViewInfo(GMaxRHIFeatureLevel)
443 Пустое тело функции.
```

<a id="sym-1549104"></a>

## FScreenPassViewInfo::FScreenPassViewInfo

Source/Runtime/Renderer/Public/ScreenPass.h, строка 446 · function

```
FScreenPassViewInfo::FScreenPassViewInfo(ERHIFeatureLevel::Type InFeatureLevel)
```

AST · строки 446–452

```
447 Инициализирует — : FeatureLevel(InFeatureLevel) , StereoViewIndex(INDEX_NONE) , InstanceCount(1) , bHMDHiddenAreaMaskActive(IsHMDHiddenAreaMaskActive())
451 Пустое тело функции.
```

<a id="sym-1549105"></a>

## FScreenPassViewInfo::FScreenPassViewInfo

Source/Runtime/Renderer/Public/ScreenPass.h, строка 454 · prototype

```
FScreenPassViewInfo::FScreenPassViewInfo(const FSceneView & View)
```

[Разбор связанной реализации](symbols-1544.md#sym-1543274)

<a id="sym-1549106"></a>

## FScreenPassViewInfo::FScreenPassViewInfo

Source/Runtime/Renderer/Public/ScreenPass.h, строка 456 · prototype

```
FScreenPassViewInfo::FScreenPassViewInfo(const FSceneView & View,const uint32 OverrideInstanceCount)
```

[Разбор связанной реализации](symbols-1544.md#sym-1543275)

<a id="sym-1549107"></a>

## DrawScreenPass_PostSetup

Source/Runtime/Renderer/Public/ScreenPass.h, строка 459 · prototype

```
void DrawScreenPass_PostSetup(FRHICommandList & RHICmdList,const FScreenPassViewInfo & ViewInfo,const FScreenPassTextureViewport & OutputViewport,const FScreenPassTextureViewport & InputViewport,const FScreenPassPipelineState & PipelineState,EScreenPassDrawFlags Flags)
```

[Разбор связанной реализации](symbols-1544.md#sym-1543276)

<a id="sym-1549108"></a>

## DrawScreenPass

Source/Runtime/Renderer/Public/ScreenPass.h, строка 473 · function

```
void DrawScreenPass(FRHICommandList & RHICmdList,FScreenPassViewInfo ViewInfo,const FScreenPassTextureViewport & OutputViewport,const FScreenPassTextureViewport & InputViewport,const FScreenPassPipelineState & PipelineState,EScreenPassDrawFlags Flags,TSetupFunction SetupFunction)
```

AST · строки 473–493

```
482 Вызывает PipelineState.Validate()
484 Объявляет — const FIntRect OutputRect = OutputViewport.Rect;
486 Вызывает RHICmdList.SetViewport(OutputRect.Min.X, OutputRect.Min.Y, 0.0f, OutputRect.Max.X, OutputRect.Max.Y, 1.0f)
488 Вызывает SetScreenPassPipelineState(RHICmdList, PipelineState)
490 Вызывает SetupFunction(RHICmdList)
492 Вызывает DrawScreenPass_PostSetup(RHICmdList, ViewInfo, OutputViewport, InputViewport, PipelineState, Flags)
```

<a id="sym-1549109"></a>

## AddDrawScreenPass

Source/Runtime/Renderer/Public/ScreenPass.h, строка 499 · function

```
void AddDrawScreenPass(FRDGBuilder & GraphBuilder,FRDGEventName && PassName,FScreenPassViewInfo ViewInfo,const FScreenPassTextureViewport & OutputViewport,const FScreenPassTextureViewport & InputViewport,const TShaderRef<FShader> & VertexShader,const TShaderRef<PixelShaderType> & PixelShader,FRHIBlendState * BlendState,FRHIDepthStencilState * DepthStencilState,typename PixelShaderType::FParameters * PixelShaderParameters,EScreenPassDrawFlags Flags=EScreenPassDrawFlags::None)
```

AST · строки 499–531

```
512 Вызывает check(VertexShader.IsValid())
513 Вызывает check(PixelShader.IsValid())
514 Вызывает check(PixelShaderParameters)
516 Вызывает ClearUnusedGraphResources(PixelShader, PixelShaderParameters)
518 Объявляет — const FScreenPassPipelineState PipelineState(VertexShader, PixelShader, BlendState, DepthStencilState);
520 Вызывает GraphBuilder.AddPass( Forward<FRDGEventName&&>(PassName), PixelShaderParameters, ERDGPassFlags::Raster, [ViewInfo, OutputViewport, InputViewport, PipelineState, PixelShader, PixelShaderParameters, Flags](FRDGAsyncTask, FRHICommandList& RHICmdList) { DrawScreenPass(RHICmdList, ViewInfo, OutputViewport, InputViewport, PipelineState, Flags, [&](FRHICommandList&) { SetShaderParameters(RHICmdList, PixelShader, PixelShader.GetPixelShader(), *PixelShaderParameters); }); })
```

<a id="sym-1549110"></a>

## AddDrawScreenPass::__anon50b52d190102

Source/Runtime/Renderer/Public/ScreenPass.h, строка 525 · function

```
AddDrawScreenPass::__anon50b52d190102(FRDGAsyncTask, FRHICommandList& RHICmdList)
```

Лямбда AST · строки 525–530

```
524 Захват лямбды — [ViewInfo, OutputViewport, InputViewport, PipelineState, PixelShader, PixelShaderParameters, Flags]
526 Вызывает DrawScreenPass(RHICmdList, ViewInfo, OutputViewport, InputViewport, PipelineState, Flags, [&](FRHICommandList&) { SetShaderParameters(RHICmdList, PixelShader, PixelShader.GetPixelShader(), *PixelShaderParameters); })
```

<a id="sym-1549111"></a>

## AddDrawScreenPass::__anon50b52d190102::__anon50b52d190202

Source/Runtime/Renderer/Public/ScreenPass.h, строка 527 · function

```
AddDrawScreenPass::__anon50b52d190102::__anon50b52d190202(FRHICommandList&)
```

Лямбда AST · строки 527–529

```
526 Захват лямбды — [&]
528 Вызывает SetShaderParameters(RHICmdList, PixelShader, PixelShader.GetPixelShader(), *PixelShaderParameters)
```

<a id="sym-1549112"></a>

## AddDrawScreenPass

Source/Runtime/Renderer/Public/ScreenPass.h, строка 534 · function

```
void AddDrawScreenPass(FRDGBuilder & GraphBuilder,FRDGEventName && PassName,FScreenPassViewInfo ViewInfo,const FScreenPassTextureViewport & OutputViewport,const FScreenPassTextureViewport & InputViewport,const TShaderRef<FShader> & VertexShader,const TShaderRef<PixelShaderType> & PixelShader,typename PixelShaderType::FParameters * PixelShaderParameters,EScreenPassDrawFlags Flags=EScreenPassDrawFlags::None)
```

AST · строки 534–548

```
545 Объявляет — FRHIBlendState* BlendState = FScreenPassPipelineState::FDefaultBlendState::GetRHI();
546 Объявляет — FRHIDepthStencilState* DepthStencilState = FScreenPassPipelineState::FDefaultDepthStencilState::GetRHI();
547 Вызывает AddDrawScreenPass(GraphBuilder, Forward<FRDGEventName&&>(PassName), ViewInfo, OutputViewport, InputViewport, VertexShader, PixelShader, BlendState, DepthStencilState, PixelShaderParameters, Flags)
```

<a id="sym-1549113"></a>

## AddDrawScreenPass

Source/Runtime/Renderer/Public/ScreenPass.h, строка 551 · function

```
void AddDrawScreenPass(FRDGBuilder & GraphBuilder,FRDGEventName && PassName,FScreenPassViewInfo ViewInfo,const FScreenPassTextureViewport & OutputViewport,const FScreenPassTextureViewport & InputViewport,const TShaderRef<FShader> & VertexShader,const TShaderRef<PixelShaderType> & PixelShader,FRHIBlendState * BlendState,typename PixelShaderType::FParameters * PixelShaderParameters,EScreenPassDrawFlags Flags=EScreenPassDrawFlags::None)
```

AST · строки 551–565

```
563 Объявляет — FRHIDepthStencilState* DepthStencilState = FScreenPassPipelineState::FDefaultDepthStencilState::GetRHI();
564 Вызывает AddDrawScreenPass(GraphBuilder, Forward<FRDGEventName&&>(PassName), ViewInfo, OutputViewport, InputViewport, VertexShader, PixelShader, BlendState, DepthStencilState, PixelShaderParameters, Flags)
```

<a id="sym-1549114"></a>

## AddDrawScreenPass

Source/Runtime/Renderer/Public/ScreenPass.h, строка 568 · function

```
void AddDrawScreenPass(FRDGBuilder & GraphBuilder,FRDGEventName && PassName,FScreenPassViewInfo ViewInfo,const FScreenPassTextureViewport & OutputViewport,const FScreenPassTextureViewport & InputViewport,const TShaderRef<FShader> & VertexShader,const TShaderRef<PixelShaderType> & PixelShader,FRHIDepthStencilState * DepthStencilState,typename PixelShaderType::FParameters * PixelShaderParameters,EScreenPassDrawFlags Flags=EScreenPassDrawFlags::None)
```

AST · строки 568–582

```
580 Объявляет — FRHIBlendState* BlendState = FScreenPassPipelineState::FDefaultBlendState::GetRHI();
581 Вызывает AddDrawScreenPass(GraphBuilder, Forward<FRDGEventName&&>(PassName), ViewInfo, OutputViewport, InputViewport, VertexShader, PixelShader, BlendState, DepthStencilState, PixelShaderParameters, Flags)
```

<a id="sym-1549115"></a>

## AddDrawScreenPass

Source/Runtime/Renderer/Public/ScreenPass.h, строка 585 · function

```
void AddDrawScreenPass(FRDGBuilder & GraphBuilder,FRDGEventName && PassName,FScreenPassViewInfo ViewInfo,const FScreenPassTextureViewport & OutputViewport,const FScreenPassTextureViewport & InputViewport,const TShaderRef<PixelShaderType> & PixelShader,typename PixelShaderType::FParameters * PixelShaderParameters,EScreenPassDrawFlags Flags=EScreenPassDrawFlags::None)
```

AST · строки 585–600

```
595 Объявляет — FGlobalShaderMap* ShaderMap = GetGlobalShaderMap(ViewInfo.FeatureLevel);
596 Объявляет — TShaderMapRef<FScreenPassVS> VertexShader(ShaderMap);
597 Объявляет — FRHIBlendState* BlendState = FScreenPassPipelineState::FDefaultBlendState::GetRHI();
598 Объявляет — FRHIDepthStencilState* DepthStencilState = FScreenPassPipelineState::FDefaultDepthStencilState::GetRHI();
599 Вызывает AddDrawScreenPass(GraphBuilder, Forward<FRDGEventName&&>(PassName), ViewInfo, OutputViewport, InputViewport, VertexShader, PixelShader, BlendState, DepthStencilState, PixelShaderParameters, Flags)
```

<a id="sym-1549116"></a>

## AddDrawScreenPass

Source/Runtime/Renderer/Public/ScreenPass.h, строка 606 · function

```
void AddDrawScreenPass(FRDGBuilder & GraphBuilder,FRDGEventName && PassName,FScreenPassViewInfo ViewInfo,const FScreenPassTextureViewport & OutputViewport,const FScreenPassTextureViewport & InputViewport,const FScreenPassPipelineState & PipelineState,TPassParameterStruct * PassParameterStruct,EScreenPassDrawFlags Flags,TSetupFunction SetupFunction)
```

AST · строки 606–628

```
617 Вызывает PipelineState.Validate()
618 Вызывает check(PassParameterStruct)
620 Вызывает GraphBuilder.AddPass( Forward<FRDGEventName&&>(PassName), PassParameterStruct, ERDGPassFlags::Raster, [ViewInfo, OutputViewport, InputViewport, PipelineState, SetupFunction, Flags] (FRDGAsyncTask, FRHICommandList& RHICmdList) { DrawScreenPass(RHICmdList, ViewInfo, OutputViewport, InputViewport, PipelineState, Flags, SetupFunction); })
```

<a id="sym-1549117"></a>

## AddDrawScreenPass::__anon50b52d190302

Source/Runtime/Renderer/Public/ScreenPass.h, строка 625 · function

```
AddDrawScreenPass::__anon50b52d190302(FRDGAsyncTask, FRHICommandList& RHICmdList)
```

Лямбда AST · строки 625–627

```
624 Захват лямбды — [ViewInfo, OutputViewport, InputViewport, PipelineState, SetupFunction, Flags]
626 Вызывает DrawScreenPass(RHICmdList, ViewInfo, OutputViewport, InputViewport, PipelineState, Flags, SetupFunction)
```

<a id="sym-1549118"></a>

## AddDrawScreenPass

Source/Runtime/Renderer/Public/ScreenPass.h, строка 631 · function

```
void AddDrawScreenPass(FRDGBuilder & GraphBuilder,FRDGEventName && PassName,FScreenPassViewInfo ViewInfo,const FScreenPassTextureViewport & OutputViewport,const FScreenPassTextureViewport & InputViewport,const FScreenPassPipelineState & PipelineState,TPassParameterStruct * PassParameterStruct,TSetupFunction SetupFunction)
```

AST · строки 631–642

```
641 Вызывает AddDrawScreenPass(GraphBuilder, Forward<FRDGEventName&&>(PassName), ViewInfo, OutputViewport, InputViewport, PipelineState, PassParameterStruct, EScreenPassDrawFlags::None, SetupFunction)
```

<a id="sym-1549119"></a>

## AddDrawTexturePass

Source/Runtime/Renderer/Public/ScreenPass.h, строка 649 · prototype

```
void AddDrawTexturePass(FRDGBuilder & GraphBuilder,FScreenPassViewInfo ViewInfo,FRDGTextureRef InputTexture,FRDGTextureRef OutputTexture,FIntPoint InputPosition=FIntPoint::ZeroValue,FIntPoint OutputPosition=FIntPoint::ZeroValue,FIntPoint Size=FIntPoint::ZeroValue,FRHISamplerState * Sampler=nullptr)
```

[Разбор связанной реализации](symbols-1544.md#sym-1543278)

Комментарий исходника

```
Helper function which copies a region of an input texture to a region of the output texture,
 with support for format conversion. If formats match, the method falls back to a simple DMA
 (CopyTexture); otherwise, it rasterizes using a pixel shader. Use this method if the two
 textures may have different formats.
```

<a id="sym-1549120"></a>

## AddDrawTexturePass

Source/Runtime/Renderer/Public/ScreenPass.h, строка 659 · prototype

```
void AddDrawTexturePass(FRDGBuilder & GraphBuilder,FScreenPassViewInfo ViewInfo,FRDGTextureRef InputTexture,FRDGTextureRef OutputTexture,FIntPoint InputPosition,FIntPoint InputSize,FIntPoint OutputPosition,FIntPoint OutputSize,FRHISamplerState * Sampler=nullptr)
```

[Разбор связанной реализации](symbols-1544.md#sym-1543277)

<a id="sym-1549121"></a>

## AddDrawTexturePass

Source/Runtime/Renderer/Public/ScreenPass.h, строка 671 · function

```
void AddDrawTexturePass(FRDGBuilder & GraphBuilder,FScreenPassViewInfo ViewInfo,FRDGTextureRef InputTexture,FRDGTextureRef OutputTexture,FIntRect ViewportRect)
```

AST · строки 671–679

```
678 Вызывает AddDrawTexturePass(GraphBuilder, ViewInfo, InputTexture, OutputTexture, ViewportRect.Min, ViewportRect.Min, ViewportRect.Size())
```

<a id="sym-1549122"></a>

## AddDrawTexturePass

Source/Runtime/Renderer/Public/ScreenPass.h, строка 681 · prototype

```
void AddDrawTexturePass(FRDGBuilder & GraphBuilder,FScreenPassViewInfo ViewInfo,FScreenPassTexture Input,FScreenPassRenderTarget Output,uint32 RTMultiviewCount=1)
```

[Разбор связанной реализации](symbols-1544.md#sym-1543279)

<a id="sym-1549123"></a>

## AddDrawTexturePass

Source/Runtime/Renderer/Public/ScreenPass.h, строка 688 · function

```
void AddDrawTexturePass(FRDGBuilder & GraphBuilder,FScreenPassViewInfo ViewInfo,FScreenPassTexture Input,FScreenPassTexture Output)
```

AST · строки 688–700

```
694 Объявляет — ERenderTargetLoadAction LoadAction = ERenderTargetLoadAction::ELoad;
695 Если (Input.Texture->Desc.Extent == Output.Texture->Desc.Extent && Input.ViewRect == Output.ViewRect)
697   Записывает в LoadAction значение ERenderTargetLoadAction::ENoAction
699 Вызывает AddDrawTexturePass(GraphBuilder, ViewInfo, Input, FScreenPassRenderTarget(Output, LoadAction))
```

<a id="sym-1549124"></a>

## AddDrawTexturePass

Source/Runtime/Renderer/Public/ScreenPass.h, строка 703 · prototype

```
void AddDrawTexturePass(FRDGBuilder & GraphBuilder,FScreenPassViewInfo ViewInfo,FScreenPassTextureSlice Input,FScreenPassRenderTarget Output)
```

[Разбор связанной реализации](symbols-1544.md#sym-1543280)

Комментарий исходника

```
Variation of above that accepts a slice, which contains a texture SRV instead of a texture
```

<a id="sym-1549125"></a>

## AddRenderTargetPass

Source/Runtime/Renderer/Public/ScreenPass.h, строка 710 · function

```
void AddRenderTargetPass(FRDGBuilder & GraphBuilder,FRDGEventName && PassName,FScreenPassRenderTarget Output,TFunction && Function)
```

AST · строки 710–719

```
716 Объявляет — FRenderTargetParameters* PassParameters = GraphBuilder.AllocParameters<FRenderTargetParameters>();
717 Записывает в PassParameters->RenderTargets[0] значение Output.GetRenderTargetBinding()
718 Вызывает GraphBuilder.AddPass(MoveTemp(PassName), PassParameters, ERDGPassFlags::Raster, MoveTemp(Function))
```

<a id="sym-1549126"></a>

## CreateCanvasForRenderTarget

Source/Runtime/Renderer/Public/ScreenPass.h, строка 721 · prototype

```
FCanvas & CreateCanvasForRenderTarget(FRDGBuilder & GraphBuilder,const FSceneView & View,const FScreenPassRenderTarget & RenderTarget)
```

[Разбор связанной реализации](symbols-1544.md#sym-1543285)

<a id="sym-1549127"></a>

## AddDrawCanvasPass

Source/Runtime/Renderer/Public/ScreenPass.h, строка 724 · function

```
void AddDrawCanvasPass(FRDGBuilder & GraphBuilder,FRDGEventName && PassName,const FSceneView & View,FScreenPassRenderTarget Output,TFunction Function)
```

AST · строки 724–739

```
731 Вызывает check(Output.IsValid())
733 Объявляет — FCanvas& Canvas = CreateCanvasForRenderTarget(GraphBuilder, View, Output);
735 Вызывает Function(Canvas)
737 Объявляет — const bool bFlush = false;
738 Вызывает Canvas.Flush_RenderThread(GraphBuilder, bFlush)
```

<a id="sym-1549128"></a>

## AddDownsampleDepthPass

Source/Runtime/Renderer/Public/ScreenPass.h, строка 759 · prototype

```
void AddDownsampleDepthPass(FRDGBuilder & GraphBuilder,const FViewInfo & View,FScreenPassTexture Input,FScreenPassRenderTarget Output,EDownsampleDepthFilter DownsampleDepthFilter)
```

[Разбор связанной реализации](symbols-1544.md#sym-1543284)

<a id="sym-1549129"></a>

## GetDownscaledExtent

Source/Runtime/Renderer/Public/ScreenPass.inl, строка 5 · function

```
FIntPoint GetDownscaledExtent(FIntPoint Extent,FIntPoint Divisor)
```

AST · строки 5–11

```
7 Записывает в Extent значение FIntPoint::DivideAndRoundUp(Extent, Divisor)
8 Записывает в Extent.X значение FMath::Max(1, Extent.X)
9 Записывает в Extent.Y значение FMath::Max(1, Extent.Y)
10 Возвращает Extent
```

<a id="sym-1549130"></a>

## GetScaledExtent

Source/Runtime/Renderer/Public/ScreenPass.inl, строка 13 · function

```
FIntPoint GetScaledExtent(FIntPoint Extent,FVector2D Multiplier)
```

AST · строки 13–20

```
15 Обновляет Extent.X операцией *= с Multiplier.X
16 Обновляет Extent.Y операцией *= с Multiplier.Y
17 Записывает в Extent.X значение FMath::Max(1, Extent.X)
18 Записывает в Extent.Y значение FMath::Max(1, Extent.Y)
19 Возвращает Extent
```

<a id="sym-1549131"></a>

## GetScaledExtent

Source/Runtime/Renderer/Public/ScreenPass.inl, строка 22 · function

```
FIntPoint GetScaledExtent(FIntPoint Extent,float Multiplier)
```

AST · строки 22–25

```
24 Возвращает GetScaledExtent(Extent, FVector2D(Multiplier))
```

<a id="sym-1549132"></a>

## GetDownscaledRect

Source/Runtime/Renderer/Public/ScreenPass.inl, строка 27 · function

```
FIntRect GetDownscaledRect(FIntRect Rect,FIntPoint Divisor)
```

AST · строки 27–32

```
29 Обновляет Rect.Min операцией /= с Divisor
30 Записывает в Rect.Max значение GetDownscaledExtent(Rect.Max, Divisor)
31 Возвращает Rect
```

<a id="sym-1549133"></a>

## GetDownscaledViewRect

Source/Runtime/Renderer/Public/ScreenPass.inl, строка 36 · function

```
FIntRect GetDownscaledViewRect(FIntRect Rect,FIntPoint ViewExtent,FIntPoint Divisor)
```

AST · строки 36–43

```
38 Обновляет Rect.Min операцией /= с Divisor
39 Записывает в Rect.Max.X значение (Rect.Max.X == ViewExtent.X) ? FMath::DivideAndRoundUp(ViewExtent.X, Divisor.X) : Rect.Max.X / Divisor.X
40 Записывает в Rect.Max.Y значение (Rect.Max.Y == ViewExtent.Y) ? FMath::DivideAndRoundUp(ViewExtent.Y, Divisor.Y) : Rect.Max.Y / Divisor.Y
41 Записывает в Rect.Max значение Rect.Max.ComponentMax(Rect.Min + FIntPoint(1, 1))
42 Возвращает Rect
```

<a id="sym-1549134"></a>

## GetScaledRect

Source/Runtime/Renderer/Public/ScreenPass.inl, строка 45 · function

```
FIntRect GetScaledRect(FIntRect Rect,FVector2D Multiplier)
```

AST · строки 45–51

```
47 Обновляет Rect.Min.X операцией *= с Multiplier.X
48 Обновляет Rect.Min.Y операцией *= с Multiplier.Y
49 Записывает в Rect.Max значение GetScaledExtent(Rect.Max, Multiplier)
50 Возвращает Rect
```

<a id="sym-1549135"></a>

## GetScaledRect

Source/Runtime/Renderer/Public/ScreenPass.inl, строка 53 · function

```
FIntRect GetScaledRect(FIntRect Rect,float Multiplier)
```

AST · строки 53–56

```
55 Возвращает GetScaledRect(Rect, FVector2D(Multiplier))
```

<a id="sym-1549136"></a>

## GetDownscaledViewport

Source/Runtime/Renderer/Public/ScreenPass.inl, строка 58 · function

```
FScreenPassTextureViewport GetDownscaledViewport(FScreenPassTextureViewport Viewport,FIntPoint Divisor)
```

AST · строки 58–63

```
60 Записывает в Viewport.Rect значение GetDownscaledRect(Viewport.Rect, Divisor)
61 Записывает в Viewport.Extent значение GetDownscaledExtent(Viewport.Extent, Divisor)
62 Возвращает Viewport
```

<a id="sym-1549137"></a>

## GetScaledViewport

Source/Runtime/Renderer/Public/ScreenPass.inl, строка 65 · function

```
FScreenPassTextureViewport GetScaledViewport(FScreenPassTextureViewport Viewport,FVector2D Multiplier)
```

AST · строки 65–70

```
67 Записывает в Viewport.Rect значение GetScaledRect(Viewport.Rect, Multiplier)
68 Записывает в Viewport.Extent значение GetScaledExtent(Viewport.Extent, Multiplier)
69 Возвращает Viewport
```

<a id="sym-1549138"></a>

## GetRectFromExtent

Source/Runtime/Renderer/Public/ScreenPass.inl, строка 72 · function

```
FIntRect GetRectFromExtent(FIntPoint Extent)
```

Возвращает результат FIntRect с аргументами FIntPoint::ZeroValue, Extent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–75

```
74 Возвращает FIntRect(FIntPoint::ZeroValue, Extent)
```

<a id="sym-1549139"></a>

## FScreenPassTexture::FScreenPassTexture

Source/Runtime/Renderer/Public/ScreenPass.inl, строка 77 · function

```
FScreenPassTexture::FScreenPassTexture(FRDGTextureRef InTexture)
```

AST · строки 77–84

```
78 Инициализирует — : Texture(InTexture)
80 Если (InTexture)
82   Записывает в ViewRect.Max значение InTexture->Desc.Extent
```

<a id="sym-1549140"></a>

## FScreenPassTexture::UpdateVisualizeTextureExtent

Source/Runtime/Renderer/Public/ScreenPass.inl, строка 86 · function

```
void FScreenPassTexture::UpdateVisualizeTextureExtent()
```

AST · строки 86–92

```
88 Если (Texture)
90   Вызывает Texture->EncloseVisualizeExtent(ViewRect.Max)
```

<a id="sym-1549141"></a>

## FScreenPassTexture::FScreenPassTexture

Source/Runtime/Renderer/Public/ScreenPass.inl, строка 94 · function

```
FScreenPassTexture::FScreenPassTexture(FRDGTextureRef InTexture,FIntRect InViewRect)
```

AST · строки 94–99

```
95 Инициализирует — : Texture(InTexture) , ViewRect(InViewRect)
98 Вызывает UpdateVisualizeTextureExtent()
```

<a id="sym-1549142"></a>

## FScreenPassTexture::FScreenPassTexture

Source/Runtime/Renderer/Public/ScreenPass.inl, строка 101 · function

```
FScreenPassTexture::FScreenPassTexture(const FScreenPassTextureSlice & ScreenTexture)
```

AST · строки 101–112

```
102 Инициализирует — : Texture(ScreenTexture.TextureSRV ? ScreenTexture.TextureSRV->Desc.Texture : nullptr) , ViewRect(ScreenTexture.ViewRect)
105 Если (Texture && Texture->Desc.IsTextureArray())
107   Вызывает check(ScreenTexture.TextureSRV->Desc.FirstArraySlice == 0)
108   Вызывает check(ScreenTexture.TextureSRV->Desc.NumArraySlices == 1)
111 Вызывает UpdateVisualizeTextureExtent()
```

<a id="sym-1549143"></a>

## FScreenPassTexture::IsValid

Source/Runtime/Renderer/Public/ScreenPass.inl, строка 114 · function

```
bool FScreenPassTexture::IsValid() const
```

AST · строки 114–117

```
116 Возвращает Texture != nullptr && !ViewRect.IsEmpty()
```

<a id="sym-1549144"></a>

## FScreenPassTexture::operator ==

Source/Runtime/Renderer/Public/ScreenPass.inl, строка 119 · function

```
bool FScreenPassTexture::operator ==(FScreenPassTexture Other) const
```

AST · строки 119–122

```
121 Возвращает Texture == Other.Texture && ViewRect == Other.ViewRect
```

<a id="sym-1549145"></a>

## FScreenPassTexture::operator !=

Source/Runtime/Renderer/Public/ScreenPass.inl, строка 124 · function

```
bool FScreenPassTexture::operator !=(FScreenPassTexture Other) const
```

AST · строки 124–127

```
126 Возвращает !(*this == Other)
```

<a id="sym-1549146"></a>

## FScreenPassTextureSlice::FScreenPassTextureSlice

Source/Runtime/Renderer/Public/ScreenPass.inl, строка 129 · function

```
FScreenPassTextureSlice::FScreenPassTextureSlice(FRDGTextureSRVRef InTextureSRV,FIntRect InViewRect)
```

AST · строки 129–137

```
130 Инициализирует — : TextureSRV(InTextureSRV) , ViewRect(InViewRect)
133 Если (TextureSRV && TextureSRV->Desc.Texture->Desc.IsTextureArray())
135   Вызывает check(TextureSRV->Desc.NumArraySlices > 0)
```

<a id="sym-1549147"></a>

## FScreenPassTextureSlice::IsValid

Source/Runtime/Renderer/Public/ScreenPass.inl, строка 139 · function

```
bool FScreenPassTextureSlice::IsValid() const
```

AST · строки 139–142

```
141 Возвращает TextureSRV != nullptr && !ViewRect.IsEmpty()
```

<a id="sym-1549148"></a>

## FScreenPassTextureSlice::operator ==

Source/Runtime/Renderer/Public/ScreenPass.inl, строка 144 · function

```
bool FScreenPassTextureSlice::operator ==(FScreenPassTextureSlice Other) const
```

AST · строки 144–147

```
146 Возвращает TextureSRV == Other.TextureSRV && ViewRect == Other.ViewRect
```

<a id="sym-1549149"></a>

## FScreenPassTextureSlice::operator !=

Source/Runtime/Renderer/Public/ScreenPass.inl, строка 149 · function

```
bool FScreenPassTextureSlice::operator !=(FScreenPassTextureSlice Other) const
```

AST · строки 149–152

```
151 Возвращает !(*this == Other)
```

<a id="sym-1549150"></a>

## FScreenPassRenderTarget::operator ==

Source/Runtime/Renderer/Public/ScreenPass.inl, строка 154 · function

```
bool FScreenPassRenderTarget::operator ==(FScreenPassRenderTarget Other) const
```

AST · строки 154–157

```
156 Возвращает FScreenPassTexture::operator==(Other) && LoadAction == Other.LoadAction
```

<a id="sym-1549151"></a>

## FScreenPassRenderTarget::operator !=

Source/Runtime/Renderer/Public/ScreenPass.inl, строка 159 · function

```
bool FScreenPassRenderTarget::operator !=(FScreenPassRenderTarget Other) const
```

AST · строки 159–162

```
161 Возвращает !(*this == Other)
```

<a id="sym-1549152"></a>

## FScreenPassRenderTarget::GetRenderTargetBinding

Source/Runtime/Renderer/Public/ScreenPass.inl, строка 164 · function

```
FRenderTargetBinding FScreenPassRenderTarget::GetRenderTargetBinding() const
```

Возвращает результат FRenderTargetBinding с аргументами Texture, LoadAction. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 164–167

```
166 Возвращает FRenderTargetBinding(Texture, LoadAction)
```

<a id="sym-1549153"></a>

## FScreenPassTextureViewport::FScreenPassTextureViewport

Source/Runtime/Renderer/Public/ScreenPass.inl, строка 169 · function

```
FScreenPassTextureViewport::FScreenPassTextureViewport(FScreenPassTexture InTexture)
```

AST · строки 169–174

```
171 Вызывает check(InTexture.IsValid())
172 Записывает в Extent значение InTexture.Texture->Desc.Extent
173 Записывает в Rect значение InTexture.ViewRect
```

<a id="sym-1549154"></a>

## FScreenPassTextureViewport::FScreenPassTextureViewport

Source/Runtime/Renderer/Public/ScreenPass.inl, строка 176 · function

```
FScreenPassTextureViewport::FScreenPassTextureViewport(FScreenPassTextureSlice InTexture)
```

AST · строки 176–181

```
178 Вызывает check(InTexture.IsValid())
179 Записывает в Extent значение InTexture.TextureSRV->Desc.Texture->Desc.Extent
180 Записывает в Rect значение InTexture.ViewRect
```

<a id="sym-1549155"></a>

## FScreenPassTextureViewport::operator ==

Source/Runtime/Renderer/Public/ScreenPass.inl, строка 183 · function

```
bool FScreenPassTextureViewport::operator ==(const FScreenPassTextureViewport & Other) const
```

AST · строки 183–186

```
185 Возвращает Extent == Other.Extent && Rect == Other.Rect
```

<a id="sym-1549156"></a>

## FScreenPassTextureViewport::operator !=

Source/Runtime/Renderer/Public/ScreenPass.inl, строка 188 · function

```
bool FScreenPassTextureViewport::operator !=(const FScreenPassTextureViewport & Other) const
```

AST · строки 188–191

```
190 Возвращает Extent != Other.Extent || Rect != Other.Rect
```

<a id="sym-1549157"></a>

## FScreenPassTextureViewport::IsEmpty

Source/Runtime/Renderer/Public/ScreenPass.inl, строка 193 · function

```
bool FScreenPassTextureViewport::IsEmpty() const
```

AST · строки 193–196

```
195 Возвращает Extent == FIntPoint::ZeroValue || Rect.IsEmpty()
```

<a id="sym-1549158"></a>

## FScreenPassTextureViewport::IsFullscreen

Source/Runtime/Renderer/Public/ScreenPass.inl, строка 198 · function

```
bool FScreenPassTextureViewport::IsFullscreen() const
```

AST · строки 198–201

```
200 Возвращает Rect.Min == FIntPoint::ZeroValue && Rect.Max == Extent
```

<a id="sym-1549159"></a>

## FScreenPassTextureViewport::GetRectToExtentRatio

Source/Runtime/Renderer/Public/ScreenPass.inl, строка 203 · function

```
FVector2D FScreenPassTextureViewport::GetRectToExtentRatio() const
```

AST · строки 203–206

```
205 Возвращает FVector2D((float)Rect.Width() / Extent.X, (float)Rect.Height() / Extent.Y)
```

<a id="sym-1549160"></a>

## FScreenTransform::Invert

Source/Runtime/Renderer/Public/ScreenPass.inl, строка 208 · function

```
FScreenTransform FScreenTransform::Invert(const FScreenTransform & AToB)
```

AST · строки 208–219

```
210 Вызывает ensure(!FMath::IsNearlyZero(AToB.Scale.X))
211 Вызывает ensure(!FMath::IsNearlyZero(AToB.Scale.Y))
213 Объявляет — float InvX = 1.0f / AToB.Scale.X;
214 Объявляет — float InvY = 1.0f / AToB.Scale.Y;
216 Возвращает FScreenTransform( FVector2f(InvX, InvY), FVector2f(-InvX * AToB.Bias.X, -InvY * AToB.Bias.Y))
```

<a id="sym-1549161"></a>

## operator *

Source/Runtime/Renderer/Public/ScreenPass.inl, строка 222 · function

```
FVector2f operator *(const FVector2f & PInA,const FScreenTransform & AToB)
```

AST · строки 222–225

```
224 Возвращает PInA * AToB.Scale + AToB.Bias
```

<a id="sym-1549162"></a>

## operator *

Source/Runtime/Renderer/Public/ScreenPass.inl, строка 227 · function

```
FScreenTransform operator *(const FScreenTransform & AToB,const FVector2f & Scale)
```

Возвращает результат FScreenTransform с аргументами AToB.Scale * Scale, AToB.Bias * Scale. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 227–230

```
229 Возвращает FScreenTransform(AToB.Scale * Scale, AToB.Bias * Scale)
```

<a id="sym-1549163"></a>

## operator *

Source/Runtime/Renderer/Public/ScreenPass.inl, строка 232 · function

```
FScreenTransform operator *(const FScreenTransform & AToB,const float & Scale)
```

Возвращает результат FScreenTransform с аргументами AToB.Scale * Scale, AToB.Bias * Scale. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 232–235

```
234 Возвращает FScreenTransform(AToB.Scale * Scale, AToB.Bias * Scale)
```

<a id="sym-1549164"></a>

## operator *

Source/Runtime/Renderer/Public/ScreenPass.inl, строка 237 · function

```
FScreenTransform operator *(const FScreenTransform & AToB,const FIntPoint & Scale)
```

AST · строки 237–240

```
239 Возвращает AToB * FVector2f(Scale.X, Scale.Y)
```

<a id="sym-1549165"></a>

## operator *

Source/Runtime/Renderer/Public/ScreenPass.inl, строка 242 · function

```
FScreenTransform operator *(const FScreenTransform & AToB,const FScreenTransform & BToC)
```

Возвращает результат FScreenTransform с аргументами AToB.Scale * BToC.Scale, AToB.Bias * BToC.Scale + BToC.Bias. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 242–245

```
244 Возвращает FScreenTransform(AToB.Scale * BToC.Scale, AToB.Bias * BToC.Scale + BToC.Bias)
```

<a id="sym-1549166"></a>

## operator +

Source/Runtime/Renderer/Public/ScreenPass.inl, строка 248 · function

```
FScreenTransform operator +(const FScreenTransform & AToB,const FVector2f & Bias)
```

Возвращает результат FScreenTransform с аргументами AToB.Scale, AToB.Bias + Bias. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 248–251

```
250 Возвращает FScreenTransform(AToB.Scale, AToB.Bias + Bias)
```

<a id="sym-1549167"></a>

## operator +

Source/Runtime/Renderer/Public/ScreenPass.inl, строка 253 · function

```
FScreenTransform operator +(const FScreenTransform & AToB,const float & Bias)
```

AST · строки 253–256

```
255 Возвращает AToB + FVector2f(Bias, Bias)
```

<a id="sym-1549168"></a>

## operator +

Source/Runtime/Renderer/Public/ScreenPass.inl, строка 258 · function

```
FScreenTransform operator +(const FScreenTransform & AToB,const FIntPoint & Bias)
```

AST · строки 258–261

```
260 Возвращает AToB + FVector2f(Bias.X, Bias.Y)
```

<a id="sym-1549169"></a>

## operator -

Source/Runtime/Renderer/Public/ScreenPass.inl, строка 264 · function

```
FScreenTransform operator -(const FScreenTransform & AToB,const FVector2f & Bias)
```

Возвращает результат FScreenTransform с аргументами AToB.Scale, AToB.Bias - Bias. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 264–267

```
266 Возвращает FScreenTransform(AToB.Scale, AToB.Bias - Bias)
```

<a id="sym-1549170"></a>

## operator -

Source/Runtime/Renderer/Public/ScreenPass.inl, строка 269 · function

```
FScreenTransform operator -(const FScreenTransform & AToB,const float & Bias)
```

AST · строки 269–272

```
271 Возвращает AToB - FVector2f(Bias, Bias)
```

<a id="sym-1549171"></a>

## operator -

Source/Runtime/Renderer/Public/ScreenPass.inl, строка 274 · function

```
FScreenTransform operator -(const FScreenTransform & AToB,const FIntPoint & Bias)
```

AST · строки 274–277

```
276 Возвращает AToB - FVector2f(Bias.X, Bias.Y)
```

<a id="sym-1549172"></a>

## operator /

Source/Runtime/Renderer/Public/ScreenPass.inl, строка 280 · function

```
FScreenTransform operator /(const FScreenTransform & AToB,const FVector2f & InvertedScale)
```

AST · строки 280–285

```
282 Вызывает ensure(!FMath::IsNearlyZero(InvertedScale.X))
283 Вызывает ensure(!FMath::IsNearlyZero(InvertedScale.Y))
284 Возвращает AToB * FVector2f(1.0f / InvertedScale.X, 1.0f / InvertedScale.Y)
```

<a id="sym-1549173"></a>

## operator /

Source/Runtime/Renderer/Public/ScreenPass.inl, строка 287 · function

```
FScreenTransform operator /(const FScreenTransform & AToB,const float & InvertedScale)
```

AST · строки 287–290

```
289 Возвращает AToB / FVector2f(InvertedScale, InvertedScale)
```

<a id="sym-1549174"></a>

## operator /

Source/Runtime/Renderer/Public/ScreenPass.inl, строка 292 · function

```
FScreenTransform operator /(const FScreenTransform & AToB,const FIntPoint & InvertedScale)
```

AST · строки 292–295

```
294 Возвращает AToB / FVector2f(InvertedScale.X, InvertedScale.Y)
```

<a id="sym-1549175"></a>

## operator /

Source/Runtime/Renderer/Public/ScreenPass.inl, строка 297 · function

```
FScreenTransform operator /(const FScreenTransform & AToB,const FScreenTransform & CToB)
```

AST · строки 297–301

```
299 Объявляет — FScreenTransform BToC = FScreenTransform::Invert(CToB);
300 Возвращает AToB * BToC
```

<a id="sym-1549176"></a>

## FScreenTransform::ChangeTextureBasisFromTo

Source/Runtime/Renderer/Public/ScreenPass.inl, строка 304 · function

```
FScreenTransform FScreenTransform::ChangeTextureBasisFromTo(const FIntPoint & TextureExtent,const FIntRect & TextureViewport,FScreenTransform::ETextureBasis SrcBasis,FScreenTransform::ETextureBasis DestBasis)
```

AST · строки 304–373

```
310 Если (int32(SrcBasis) < int32(DestBasis))
312   Если (int32(SrcBasis) + 1 != int32(DestBasis))
314     Объявляет — ETextureBasis IntermediaryBasis = ETextureBasis((int32(SrcBasis) + int32(DestBasis)) / 2);
316     Возвращает ( FScreenTransform::ChangeTextureBasisFromTo(TextureExtent, TextureViewport, SrcBasis, IntermediaryBasis) * FScreenTransform::ChangeTextureBasisFromTo(TextureExtent, TextureViewport, IntermediaryBasis, DestBasis))
320   Иначе
320     Если (DestBasis == ETextureBasis::ViewportUV)
322       Возвращает FScreenTransform::ScreenPosToViewportUV
324     Иначе
324       Если (DestBasis == ETextureBasis::TexelPosition)
326         Возвращает FScreenTransform( FVector2f(TextureViewport.Width(), TextureViewport.Height()), FVector2f(TextureViewport.Min.X, TextureViewport.Min.Y))
330       Иначе
330         Если (DestBasis == ETextureBasis::TextureUV)
332           Возвращает FScreenTransform(FVector2f(1.0f / float(TextureExtent.X), 1.0f / float(TextureExtent.Y)), FVector2f(0.0f, 0.0f))
334         Иначе
336           Вызывает check(0)
339 Иначе
339   Если (int32(SrcBasis) > int32(DestBasis))
341     Если (int32(SrcBasis) != int32(DestBasis) + 1)
343       Объявляет — ETextureBasis IntermediaryBasis = ETextureBasis((int32(SrcBasis) + int32(DestBasis)) / 2);
345       Возвращает ( FScreenTransform::ChangeTextureBasisFromTo(TextureExtent, TextureViewport, SrcBasis, IntermediaryBasis) * FScreenTransform::ChangeTextureBasisFromTo(TextureExtent, TextureViewport, IntermediaryBasis, DestBasis))
349     Иначе
349       Если (DestBasis == ETextureBasis::ScreenPosition)
351         Возвращает FScreenTransform::ViewportUVToScreenPos
353       Иначе
353         Если (DestBasis == ETextureBasis::ViewportUV)
355           Объявляет — float InvWidth = 1.0f / float(TextureViewport.Width());
356           Объявляет — float InvHeight = 1.0f / float(TextureViewport.Height());
358           Возвращает FScreenTransform( FVector2f(InvWidth, InvHeight), FVector2f(-InvWidth * TextureViewport.Min.X, -InvHeight * TextureViewport.Min.Y))
362         Иначе
362           Если (DestBasis == ETextureBasis::TexelPosition)
364             Возвращает FScreenTransform(FVector2f(TextureExtent.X, TextureExtent.Y), FVector2f(0.0f, 0.0f))
366           Иначе
368             Вызывает check(0)
372 Возвращает FScreenTransform::Identity
```

<a id="sym-1549177"></a>

## FScreenTransform::ChangeRectFromTo

Source/Runtime/Renderer/Public/ScreenPass.inl, строка 375 · function

```
FScreenTransform FScreenTransform::ChangeRectFromTo(FVector2f SourceOffset,FVector2f SourceExtent,FVector2f DestinationOffset,FVector2f DestinationExtent)
```

AST · строки 375–385

```
381 Объявляет — FScreenTransform Transform;
382 Записывает в Transform.Scale значение DestinationExtent / SourceExtent
383 Записывает в Transform.Bias значение DestinationOffset - Transform.Scale * SourceOffset
384 Возвращает Transform
```

<a id="sym-1549178"></a>

## FScreenTransform::ChangeRectFromTo

Source/Runtime/Renderer/Public/ScreenPass.inl, строка 387 · function

```
FScreenTransform FScreenTransform::ChangeRectFromTo(const FIntRect & SrcViewport,const FIntRect & DestViewport)
```

AST · строки 387–392

```
389 Возвращает FScreenTransform::ChangeRectFromTo( FVector2f(SrcViewport.Min), FVector2f(SrcViewport.Size()), FVector2f(DestViewport.Min), FVector2f(DestViewport.Size()))
```

<a id="sym-1549179"></a>

## TShaderParameterTypeInfo::GetStructMetadata

Source/Runtime/Renderer/Public/ScreenPass.inl, строка 406 · function

```
const FShaderParametersMetadata * TShaderParameterTypeInfo::GetStructMetadata()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 406–406

```
406 Возвращает nullptr
```

<a id="sym-1549180"></a>

## GetScreenPassTextureInput

Source/Runtime/Renderer/Public/ScreenPass.inl, строка 409 · function

```
FScreenPassTextureInput GetScreenPassTextureInput(FScreenPassTexture TexturePair,FRHISamplerState * Sampler)
```

AST · строки 409–416

```
411 Объявляет — FScreenPassTextureInput Input;
412 Записывает в Input.Viewport значение GetScreenPassTextureViewportParameters(FScreenPassTextureViewport(TexturePair))
413 Записывает в Input.Texture значение TexturePair.Texture
414 Записывает в Input.Sampler значение Sampler
415 Возвращает Input
```

<a id="sym-1549181"></a>

## GetScreenPassTextureInput

Source/Runtime/Renderer/Public/ScreenPass.inl, строка 418 · function

```
FScreenPassTextureSliceInput GetScreenPassTextureInput(FScreenPassTextureSlice TexturePair,FRHISamplerState * Sampler)
```

AST · строки 418–425

```
420 Объявляет — FScreenPassTextureSliceInput Input;
421 Записывает в Input.Viewport значение GetScreenPassTextureViewportParameters(FScreenPassTextureViewport(TexturePair))
422 Записывает в Input.Texture значение TexturePair.TextureSRV
423 Записывает в Input.Sampler значение Sampler
424 Возвращает Input
```

<a id="sym-1549182"></a>

## ShaderPrint::SHADER_PARAMETER

Source/Runtime/Renderer/Public/ShaderPrintParameters.h, строка 31 · prototype

```
FShaderPrintCommonParameters, ShaderPrint::SHADER_PARAMETER(FIntPoint,Resolution)
```

[Одноимённые определения макроса](macros.md#macro-1779)

<a id="sym-1549183"></a>

## ShaderPrint::ModifyCompilationEnvironment

Source/Runtime/Renderer/Public/ShaderPrintParameters.h, строка 56 · prototype

```
void ShaderPrint::ModifyCompilationEnvironment(const EShaderPlatform Platform,FShaderCompilerEnvironment & OutEnvironment)
```

[Разбор связанной реализации](symbols-1544.md#sym-1543513)

Комментарий исходника

```
Set any flags or defines needed when using ShaderPrint
```

<a id="sym-1549184"></a>

## ShaderPrint::ModifyCompilationEnvironment

Source/Runtime/Renderer/Public/ShaderPrintParameters.h, строка 57 · prototype

```
void ShaderPrint::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

[Разбор связанной реализации](symbols-1544.md#sym-1543514)

<a id="sym-1549185"></a>

## ShaderPrint::IsEnabled

Source/Runtime/Renderer/Public/ShaderPrintParameters.h, строка 61 · prototype

```
bool ShaderPrint::IsEnabled()
```

[Разбор связанной реализации](symbols-1544.md#sym-1543515)

Комментарий исходника

```
Have we enabled the ShaderPrint system?
Note that even when the ShaderPrint system is enabled, it may be disabled on any view due to platform support or view flags.
```

<a id="sym-1549186"></a>

## ShaderPrint::SetEnabled

Source/Runtime/Renderer/Public/ShaderPrintParameters.h, строка 64 · prototype

```
void ShaderPrint::SetEnabled(bool bInEnabled)
```

[Разбор связанной реализации](symbols-1544.md#sym-1543516)

Комментарий исходника

```
Force enable/disable the ShaderPrint system.
```

<a id="sym-1549187"></a>

## ShaderPrint::IsValid

Source/Runtime/Renderer/Public/ShaderPrintParameters.h, строка 68 · prototype

```
bool ShaderPrint::IsValid(FShaderPrintData const & InShaderPrintData)
```

[Разбор связанной реализации](symbols-1544.md#sym-1543517)

Комментарий исходника

```
Returns true if the shader print data is valid for binding.
This should be checked before using with any ShaderPrint shader permutation.
```

<a id="sym-1549188"></a>

## ShaderPrint::IsEnabled

Source/Runtime/Renderer/Public/ShaderPrintParameters.h, строка 73 · prototype

```
bool ShaderPrint::IsEnabled(FShaderPrintData const & InShaderPrintData)
```

[Разбор связанной реализации](symbols-1544.md#sym-1543518)

Комментарий исходника

```
Returns true if the shader print data is enabled.
When the shader print data is valid but disabled then it can be used with any ShaderPrint shader permutation, but no data will be captured.
This can be checked to early out on any work that is only generating ShaderPrint data.
```

<a id="sym-1549189"></a>

## ShaderPrint::IsDefaultViewValid

Source/Runtime/Renderer/Public/ShaderPrintParameters.h, строка 77 · prototype

```
bool ShaderPrint::IsDefaultViewValid()
```

[Разбор связанной реализации](symbols-1544.md#sym-1543519)

Комментарий исходника

```
Returns true if the default view exists and has valid shader print data.
This should be checked before using with any ShaderPrint shader permutation.
```

<a id="sym-1549190"></a>

## ShaderPrint::IsDefaultViewEnabled

Source/Runtime/Renderer/Public/ShaderPrintParameters.h, строка 82 · prototype

```
bool ShaderPrint::IsDefaultViewEnabled()
```

[Разбор связанной реализации](symbols-1544.md#sym-1543520)

Комментарий исходника

```
Returns true if the default view exists and shader print data that is enabled.
When the shader print data is valid but disabled then it can be used with any ShaderPrint shader permutation, but no data will be captured.
This can be checked to early out on any work that is only generating ShaderPrint data.
```

<a id="sym-1549191"></a>

## ShaderPrint::RequestSpaceForCharacters

Source/Runtime/Renderer/Public/ShaderPrintParameters.h, строка 90 · prototype

```
void ShaderPrint::RequestSpaceForCharacters(uint32 MaxElementCount)
```

[Разбор связанной реализации](symbols-1544.md#sym-1543521)

Комментарий исходника

```
Call to ensure enough space for some number of characters, is added cumulatively each frame, to make 
it possible for several systems to request a certain number independently.
Is used to grow the max element count for subsequent frames (as the allocation happens early in the frame).
@param The number of characters requested.
```

<a id="sym-1549192"></a>

## ShaderPrint::RequestSpaceForLines

Source/Runtime/Renderer/Public/ShaderPrintParameters.h, строка 98 · prototype

```
void ShaderPrint::RequestSpaceForLines(uint32 MaxElementCount)
```

[Разбор связанной реализации](symbols-1544.md#sym-1543522)

Комментарий исходника

```
Call to ensure enough space for some number of lines segments, is added cumulatively each frame, to make 
it possible for several systems to request a certain number independently.
Is used to grow the max element count for subsequent frames (as the allocation happens early in the frame).
@param The number of line segments requested.
```

<a id="sym-1549193"></a>

## ShaderPrint::RequestSpaceForTriangles

Source/Runtime/Renderer/Public/ShaderPrintParameters.h, строка 106 · prototype

```
void ShaderPrint::RequestSpaceForTriangles(uint32 MaxElementCount)
```

[Разбор связанной реализации](symbols-1544.md#sym-1543523)

Комментарий исходника

```
Call to ensure enough space for some number of solid triangles, is added cumulatively each frame, to make 
it possible for several systems to request a certain number independently.
Is used to grow the max element count for subsequent frames (as the allocation happens early in the frame).
@param The number of triangles requested.
```

<a id="sym-1549194"></a>

## ShaderPrint::FShaderPrintSetup::FShaderPrintSetup

Source/Runtime/Renderer/Public/ShaderPrintParameters.h, строка 112 · prototype

```
ShaderPrint::FShaderPrintSetup::FShaderPrintSetup()
```

Явное объявление · строки 112–112

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1549195"></a>

## ShaderPrint::FShaderPrintSetup::FShaderPrintSetup

Source/Runtime/Renderer/Public/ShaderPrintParameters.h, строка 114 · prototype

```
ShaderPrint::FShaderPrintSetup::FShaderPrintSetup(FSceneView const & InView)
```

[Разбор связанной реализации](symbols-1544.md#sym-1543572)

Комментарий исходника

```
Construct with view and system defaults.
```

<a id="sym-1549196"></a>

## ShaderPrint::FShaderPrintSetup::FShaderPrintSetup

Source/Runtime/Renderer/Public/ShaderPrintParameters.h, строка 116 · prototype

```
ShaderPrint::FShaderPrintSetup::FShaderPrintSetup(FIntRect InViewRect)
```

[Разбор связанной реализации](symbols-1544.md#sym-1543571)

Комментарий исходника

```
Construct with view rectangle and system defaults.
```

<a id="sym-1549197"></a>

## ShaderPrint::GetParameters

Source/Runtime/Renderer/Public/ShaderPrintParameters.h, строка 145 · prototype

```
void ShaderPrint::GetParameters(FShaderPrintSetup const & InSetup,FShaderPrintCommonParameters & OutParameters)
```

[Разбор связанной реализации](symbols-1544.md#sym-1543508)

Комментарий исходника

```
Fill the ShaderPrintCommonParameters uniform buffer structure for our setup.
```

<a id="sym-1549198"></a>

## ShaderPrint::CreateShaderPrintData

Source/Runtime/Renderer/Public/ShaderPrintParameters.h, строка 148 · prototype

```
FShaderPrintData ShaderPrint::CreateShaderPrintData(FRDGBuilder & GraphBuilder,FShaderPrintSetup const & InSetup)
```

[Разбор связанной реализации](symbols-1544.md#sym-1543576)

Комментарий исходника

```
Create the shader print render data. This allocates and clears the render buffers.
```

<a id="sym-1549199"></a>

## ShaderPrint::FreezeShaderPrintData

Source/Runtime/Renderer/Public/ShaderPrintParameters.h, строка 151 · prototype

```
FFrozenShaderPrintData ShaderPrint::FreezeShaderPrintData(FRDGBuilder & GraphBuilder,FShaderPrintData & ShaderPrintData)
```

[Разбор связанной реализации](symbols-1544.md#sym-1543577)

Комментарий исходника

```
Make the buffers in a FShaderPrintData object external to an RDG builder. Do this for later reuse, or when submiting for later rendering.
```

<a id="sym-1549200"></a>

## ShaderPrint::UnFreezeShaderPrintData

Source/Runtime/Renderer/Public/ShaderPrintParameters.h, строка 153 · prototype

```
FShaderPrintData ShaderPrint::UnFreezeShaderPrintData(FRDGBuilder & GraphBuilder,FFrozenShaderPrintData & FrozenShaderPrintData)
```

[Разбор связанной реализации](symbols-1544.md#sym-1543578)

Комментарий исходника

```
Import the shader print buffers into an RDG builder and recreate the FShaderPrintData object.
```

<a id="sym-1549201"></a>

## ShaderPrint::SubmitShaderPrintData

Source/Runtime/Renderer/Public/ShaderPrintParameters.h, строка 156 · prototype

```
void ShaderPrint::SubmitShaderPrintData(FFrozenShaderPrintData & InData,FSceneInterface const * InScene)
```

[Разбор связанной реализации](symbols-1544.md#sym-1543524)

Комментарий исходника

```
Submit shader print data for display in the next rendered frame. The data is displayed in views from the scene, or all views if InScene==nullptr.
```

<a id="sym-1549202"></a>

## ShaderPrint::SetParameters

Source/Runtime/Renderer/Public/ShaderPrintParameters.h, строка 159 · prototype

```
void ShaderPrint::SetParameters(FRDGBuilder & GraphBuilder,FShaderPrintData const & InData,FShaderParameters & OutParameters)
```

Комментарий исходника

```
Fill the FShaderParameters with an explicit FShaderPrintData managed by the calling code.
```

<a id="sym-1549203"></a>

## ShaderPrint::SetParameters

Source/Runtime/Renderer/Public/ShaderPrintParameters.h, строка 161 · prototype

```
void ShaderPrint::SetParameters(FRDGBuilder & GraphBuilder,FShaderParameters & OutParameters)
```

[Разбор связанной реализации](symbols-1544.md#sym-1543511)

Комментарий исходника

```
Fill the FShaderParameters with the opaque FShaderPrintData from the current default view.
```

<a id="sym-1549204"></a>

## ShaderPrint::FStrings::SHADER_PARAMETER

Source/Runtime/Renderer/Public/ShaderPrintParameters.h, строка 181 · prototype

```
FShaderParameters, ShaderPrint::FStrings::SHADER_PARAMETER(uint32,InfoCount)
```

[Одноимённые определения макроса](macros.md#macro-1779)

<a id="sym-1549205"></a>

## ShaderPrint::FStrings::Add

Source/Runtime/Renderer/Public/ShaderPrintParameters.h, строка 188 · prototype

```
void ShaderPrint::FStrings::Add(const FString & In,uint32 EntryID)
```

[Разбор связанной реализации](symbols-1544.md#sym-1543595)

<a id="sym-1549206"></a>

## ShaderPrint::FStrings::Add

Source/Runtime/Renderer/Public/ShaderPrintParameters.h, строка 189 · prototype

```
void ShaderPrint::FStrings::Add(const FString & In)
```

[Разбор связанной реализации](symbols-1544.md#sym-1543596)

<a id="sym-1549207"></a>

## ShaderPrint::FStrings::GetParameters

Source/Runtime/Renderer/Public/ShaderPrintParameters.h, строка 190 · prototype

```
FShaderParameters ShaderPrint::FStrings::GetParameters(FRDGBuilder & GraphBuilder)
```

[Разбор связанной реализации](symbols-1544.md#sym-1543597)

<a id="sym-1549208"></a>

## FSimpleMeshDrawCommandPass::FSimpleMeshDrawCommandPass

Source/Runtime/Renderer/Public/SimpleMeshDrawCommandPass.h, строка 30 · prototype

```
FSimpleMeshDrawCommandPass::FSimpleMeshDrawCommandPass(const FSceneView & View,FInstanceCullingManager * InstanceCullingManager,bool bEnableStereo=false)
```

[Разбор связанной реализации](symbols-1545.md#sym-1544353)

Комментарий исходника

```
bEnableStereo - if true will extract the stereo information from the View and set up two ViewIds for the instance culling, as well as use InstanceFactor = 2 for legacy drawing.
```

<a id="sym-1549209"></a>

## FSimpleMeshDrawCommandPass::BuildRenderingCommands

Source/Runtime/Renderer/Public/SimpleMeshDrawCommandPass.h, строка 36 · prototype

```
void FSimpleMeshDrawCommandPass::BuildRenderingCommands(FRDGBuilder & GraphBuilder,const FSceneView & View,const FGPUScene & GPUScene,FInstanceCullingDrawParams & OutInstanceCullingDrawParams)
```

[Разбор связанной реализации](symbols-1545.md#sym-1544354)

Комментарий исходника

```
Run post-instance culling job to create the render commands and instance ID lists and optionally vertex instance data.
Needs to happen after DispatchPassSetup and before DispatchDraw, but not before global instance culling has been done.
```

<a id="sym-1549210"></a>

## FSimpleMeshDrawCommandPass::BuildRenderingCommands

Source/Runtime/Renderer/Public/SimpleMeshDrawCommandPass.h, строка 37 · prototype

```
void FSimpleMeshDrawCommandPass::BuildRenderingCommands(FRDGBuilder & GraphBuilder,const FSceneView & View,const FScene & Scene,FInstanceCullingDrawParams & OutInstanceCullingDrawParams)
```

[Разбор связанной реализации](symbols-1545.md#sym-1544355)

<a id="sym-1549211"></a>

## FSimpleMeshDrawCommandPass::SubmitDraw

Source/Runtime/Renderer/Public/SimpleMeshDrawCommandPass.h, строка 38 · prototype

```
void FSimpleMeshDrawCommandPass::SubmitDraw(FRHICommandList & RHICmdList,const FInstanceCullingDrawParams & InstanceCullingDrawParams) const
```

[Разбор связанной реализации](symbols-1545.md#sym-1544356)

<a id="sym-1549212"></a>

## FSimpleMeshDrawCommandPass::GetDynamicPassMeshDrawListContext

Source/Runtime/Renderer/Public/SimpleMeshDrawCommandPass.h, строка 40 · function

```
FDynamicPassMeshDrawListContext * FSimpleMeshDrawCommandPass::GetDynamicPassMeshDrawListContext()
```

Применяет унарный оператор & к DynamicPassMeshDrawListContext и возвращает результат.

AST · строки 40–40

```
40 Возвращает &DynamicPassMeshDrawListContext
```

<a id="sym-1549213"></a>

## FSimpleMeshDrawCommandPass::GetInstanceCullingMode

Source/Runtime/Renderer/Public/SimpleMeshDrawCommandPass.h, строка 42 · function

```
EInstanceCullingMode FSimpleMeshDrawCommandPass::GetInstanceCullingMode() const
```

Возвращает результат InstanceCullingContext.GetInstanceCullingMode без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–42

```
42 Возвращает InstanceCullingContext.GetInstanceCullingMode()
```

<a id="sym-1549214"></a>

## FSimpleMeshDrawCommandPass::FSimpleMeshDrawCommandPass

Source/Runtime/Renderer/Public/SimpleMeshDrawCommandPass.h, строка 45 · prototype

```
FSimpleMeshDrawCommandPass::FSimpleMeshDrawCommandPass()
```

Явное объявление · строки 45–45

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1549215"></a>

## FSimpleMeshDrawCommandPass::FSimpleMeshDrawCommandPass

Source/Runtime/Renderer/Public/SimpleMeshDrawCommandPass.h, строка 46 · prototype

```
FSimpleMeshDrawCommandPass::FSimpleMeshDrawCommandPass(const FSimpleMeshDrawCommandPass &)
```

Явное объявление · строки 46–46

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1549216"></a>

## AddSimpleMeshPass

Source/Runtime/Renderer/Public/SimpleMeshDrawCommandPass.h, строка 69 · function

```
void AddSimpleMeshPass(FRDGBuilder & GraphBuilder,PassParametersType * PassParametersIn,const FScene * Scene,const FSceneView & View,FInstanceCullingManager * InstanceCullingManager,FRDGEventName && PassName,const ERDGPassFlags & PassFlags,AddMeshBatchesCallbackLambdaType AddMeshBatchesCallback,PassPrologueLambdaType PassPrologueCallback,bool bAllowIndirectArgsOverride=true)
```

AST · строки 69–109

```
75 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(AddSimpleMeshPass)
78 Объявляет — PassParametersType* PassParameters = GraphBuilder.AllocParameters<PassParametersType>();
81 Записывает в *PassParameters значение *PassParametersIn
83 Объявляет — FSimpleMeshDrawCommandPass* SimpleMeshDrawCommandPass = GraphBuilder.AllocObject<FSimpleMeshDrawCommandPass>(View, InstanceCullingManager);
85 Вызывает AddMeshBatchesCallback(SimpleMeshDrawCommandPass->GetDynamicPassMeshDrawListContext())
88 Если (Scene != nullptr)
90   Вызывает SimpleMeshDrawCommandPass->BuildRenderingCommands(GraphBuilder, View, *Scene, PassParameters->InstanceCullingDrawParams)
93 Если (!bAllowIndirectArgsOverride)
95   Записывает в PassParameters->InstanceCullingDrawParams.DrawIndirectArgsBuffer значение nullptr
98 Вызывает GraphBuilder.AddPass( MoveTemp(PassName), PassParameters, PassFlags, [SimpleMeshDrawCommandPass, PassParameters, PassPrologueCallback](FRDGAsyncTask, FRHICommandList& RHICmdList) { PassPrologueCallback(RHICmdList); SimpleMeshDrawCommandPass->SubmitDraw(RHICmdList, PassParameters->InstanceCullingDrawParams); } )
```

<a id="sym-1549217"></a>

## AddSimpleMeshPass::__anon343731bd0102

Source/Runtime/Renderer/Public/SimpleMeshDrawCommandPass.h, строка 103 · function

```
AddSimpleMeshPass::__anon343731bd0102(FRDGAsyncTask, FRHICommandList& RHICmdList)
```

Лямбда AST · строки 103–107

```
102 Захват лямбды — [SimpleMeshDrawCommandPass, PassParameters, PassPrologueCallback]
104 Вызывает PassPrologueCallback(RHICmdList)
106 Вызывает SimpleMeshDrawCommandPass->SubmitDraw(RHICmdList, PassParameters->InstanceCullingDrawParams)
```

<a id="sym-1549218"></a>

## AddSimpleMeshPass

Source/Runtime/Renderer/Public/SimpleMeshDrawCommandPass.h, строка 113 · function

```
void AddSimpleMeshPass(FRDGBuilder & GraphBuilder,PassParametersType * PassParameters,const FScene * Scene,const FSceneView & View,FInstanceCullingManager * InstanceCullingManager,FRDGEventName && PassName,const FIntRect & ViewPortRect,AddMeshBatchesCallbackLambdaType AddMeshBatchesCallback)
```

AST · строки 113–123

```
116 Вызывает AddSimpleMeshPass(GraphBuilder, PassParameters, Scene, View, InstanceCullingManager, MoveTemp(PassName), ERDGPassFlags::Raster, AddMeshBatchesCallback, [ViewPortRect](FRHICommandList& RHICmdList) { RHICmdList.SetViewport(static_cast<float>(ViewPortRect.Min.X), static_cast<float>(ViewPortRect.Min.Y), 0.0f, static_cast<float>(ViewPortRect.Max.X), static_cast<float>(ViewPortRect.Max.Y), 1.0f); } )
```

<a id="sym-1549219"></a>

## AddSimpleMeshPass::__anon343731bd0202

Source/Runtime/Renderer/Public/SimpleMeshDrawCommandPass.h, строка 118 · function

```
AddSimpleMeshPass::__anon343731bd0202(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 118–121

```
117 Захват лямбды — [ViewPortRect]
119 Вызывает RHICmdList.SetViewport(static_cast<float>(ViewPortRect.Min.X), static_cast<float>(ViewPortRect.Min.Y), 0.0f, static_cast<float>(ViewPortRect.Max.X), static_cast<float>(ViewPortRect.Max.Y), 1.0f)
```

<a id="sym-1549220"></a>

## AddSimpleMeshPass

Source/Runtime/Renderer/Public/SimpleMeshDrawCommandPass.h, строка 126 · function

```
void AddSimpleMeshPass(FRDGBuilder & GraphBuilder,PassParametersType * PassParameters,const FScene * Scene,const FSceneView & View,FInstanceCullingManager * InstanceCullingManager,FRDGEventName && PassName,const FIntRect & ViewPortRect,bool bAllowIndirectArgsOverride,AddMeshBatchesCallbackLambdaType AddMeshBatchesCallback)
```

AST · строки 126–137

```
129 Вызывает AddSimpleMeshPass(GraphBuilder, PassParameters, Scene, View, InstanceCullingManager, MoveTemp(PassName), ERDGPassFlags::Raster, AddMeshBatchesCallback, [ViewPortRect](FRHICommandList& RHICmdList) { RHICmdList.SetViewport(static_cast<float>(ViewPortRect.Min.X), static_cast<float>(ViewPortRect.Min.Y), 0.0f, static_cast<float>(ViewPortRect.Max.X), static_cast<float>(ViewPortRect.Max.Y), 1.0f); }, bAllowIndirectArgsOverride )
```

<a id="sym-1549221"></a>

## AddSimpleMeshPass::__anon343731bd0302

Source/Runtime/Renderer/Public/SimpleMeshDrawCommandPass.h, строка 131 · function

```
AddSimpleMeshPass::__anon343731bd0302(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 131–134

```
130 Захват лямбды — [ViewPortRect]
132 Вызывает RHICmdList.SetViewport(static_cast<float>(ViewPortRect.Min.X), static_cast<float>(ViewPortRect.Min.Y), 0.0f, static_cast<float>(ViewPortRect.Max.X), static_cast<float>(ViewPortRect.Max.Y), 1.0f)
```

<a id="sym-1549222"></a>

## AddSimpleMeshPass

Source/Runtime/Renderer/Public/SimpleMeshDrawCommandPass.h, строка 141 · function

```
void AddSimpleMeshPass(FRDGBuilder & GraphBuilder,PassParametersType * PassParameters,const FScene * Scene,const FSceneView & View,FInstanceCullingManager * InstanceCullingManager,FRDGEventName && PassName,const FIntRect & ViewPortRect,const ERDGPassFlags & PassFlags,AddMeshBatchesCallbackLambdaType AddMeshBatchesCallback)
```

AST · строки 141–152

```
146 Вызывает AddSimpleMeshPass(GraphBuilder, PassParameters, Scene, View, InstanceCullingManager, MoveTemp(PassName), PassFlags, AddMeshBatchesCallback, [ViewPortRect](FRHICommandList& RHICmdList) { RHICmdList.SetViewport(ViewPortRect.Min.X, ViewPortRect.Min.Y, 0.0f, ViewPortRect.Max.X, ViewPortRect.Max.Y, 1.0f); } )
```

<a id="sym-1549223"></a>

## AddSimpleMeshPass::__anon343731bd0402

Source/Runtime/Renderer/Public/SimpleMeshDrawCommandPass.h, строка 148 · function

```
AddSimpleMeshPass::__anon343731bd0402(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 148–150

```
147 Захват лямбды — [ViewPortRect]
149 Вызывает RHICmdList.SetViewport(ViewPortRect.Min.X, ViewPortRect.Min.Y, 0.0f, ViewPortRect.Max.X, ViewPortRect.Max.Y, 1.0f)
```

<a id="sym-1549224"></a>

## AddSimpleMeshPass

Source/Runtime/Renderer/Public/SimpleMeshDrawCommandPass.h, строка 156 · function

```
void AddSimpleMeshPass(FRDGBuilder & GraphBuilder,PassParametersType * PassParametersIn,const FGPUScene & GPUScene,const FSceneView & View,FInstanceCullingManager * InstanceCullingManager,FRDGEventName && PassName,const ERDGPassFlags & PassFlags,AddMeshBatchesCallbackLambdaType AddMeshBatchesCallback,PassPrologueLambdaType PassPrologueCallback)
```

AST · строки 156–184

```
162 Объявляет — PassParametersType* PassParameters = GraphBuilder.AllocParameters<PassParametersType>();
165 Записывает в *PassParameters значение *PassParametersIn
167 Объявляет — FSimpleMeshDrawCommandPass* SimpleMeshDrawCommandPass = GraphBuilder.AllocObject<FSimpleMeshDrawCommandPass>(View, InstanceCullingManager);
169 Вызывает AddMeshBatchesCallback(SimpleMeshDrawCommandPass->GetDynamicPassMeshDrawListContext())
171 Вызывает SimpleMeshDrawCommandPass->BuildRenderingCommands(GraphBuilder, View, GPUScene, PassParameters->InstanceCullingDrawParams)
173 Вызывает GraphBuilder.AddPass( MoveTemp(PassName), PassParameters, PassFlags, [SimpleMeshDrawCommandPass, PassParameters, PassPrologueCallback](FRDGAsyncTask, FRHICommandList& RHICmdList) { PassPrologueCallback(RHICmdList); SimpleMeshDrawCommandPass->SubmitDraw(RHICmdList, PassParameters->InstanceCullingDrawParams); } )
```

<a id="sym-1549225"></a>

## AddSimpleMeshPass::__anon343731bd0502

Source/Runtime/Renderer/Public/SimpleMeshDrawCommandPass.h, строка 178 · function

```
AddSimpleMeshPass::__anon343731bd0502(FRDGAsyncTask, FRHICommandList& RHICmdList)
```

Лямбда AST · строки 178–182

```
177 Захват лямбды — [SimpleMeshDrawCommandPass, PassParameters, PassPrologueCallback]
179 Вызывает PassPrologueCallback(RHICmdList)
181 Вызывает SimpleMeshDrawCommandPass->SubmitDraw(RHICmdList, PassParameters->InstanceCullingDrawParams)
```

<a id="sym-1549226"></a>

## AddSimpleMeshPass

Source/Runtime/Renderer/Public/SimpleMeshDrawCommandPass.h, строка 188 · function

```
void AddSimpleMeshPass(FRDGBuilder & GraphBuilder,PassParametersType * PassParameters,const FGPUScene & GPUScene,const FSceneView & View,FInstanceCullingManager * InstanceCullingManager,FRDGEventName && PassName,const FIntRect & ViewPortRect,AddMeshBatchesCallbackLambdaType AddMeshBatchesCallback)
```

AST · строки 188–197

```
191 Вызывает AddSimpleMeshPass(GraphBuilder, PassParameters, GPUScene, View, InstanceCullingManager, MoveTemp(PassName), ERDGPassFlags::Raster, AddMeshBatchesCallback, [ViewPortRect](FRHICommandList& RHICmdList) { RHICmdList.SetViewport(ViewPortRect.Min.X, ViewPortRect.Min.Y, 0.0f, ViewPortRect.Max.X, ViewPortRect.Max.Y, 1.0f); } )
```

<a id="sym-1549227"></a>

## AddSimpleMeshPass::__anon343731bd0602

Source/Runtime/Renderer/Public/SimpleMeshDrawCommandPass.h, строка 193 · function

```
AddSimpleMeshPass::__anon343731bd0602(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 193–195

```
192 Захват лямбды — [ViewPortRect]
194 Вызывает RHICmdList.SetViewport(ViewPortRect.Min.X, ViewPortRect.Min.Y, 0.0f, ViewPortRect.Max.X, ViewPortRect.Max.Y, 1.0f)
```

<a id="sym-1549228"></a>

## AddSimpleMeshPass

Source/Runtime/Renderer/Public/SimpleMeshDrawCommandPass.h, строка 201 · function

```
void AddSimpleMeshPass(FRDGBuilder & GraphBuilder,PassParametersType * PassParameters,const FGPUScene & GPUScene,const FSceneView & View,FInstanceCullingManager * InstanceCullingManager,FRDGEventName && PassName,const FIntRect & ViewPortRect,const ERDGPassFlags & PassFlags,AddMeshBatchesCallbackLambdaType AddMeshBatchesCallback)
```

AST · строки 201–212

```
206 Вызывает AddSimpleMeshPass(GraphBuilder, PassParameters, GPUScene, View, InstanceCullingManager, MoveTemp(PassName), PassFlags, AddMeshBatchesCallback, [ViewPortRect](FRHICommandList& RHICmdList) { RHICmdList.SetViewport(ViewPortRect.Min.X, ViewPortRect.Min.Y, 0.0f, ViewPortRect.Max.X, ViewPortRect.Max.Y, 1.0f); } )
```

<a id="sym-1549229"></a>

## AddSimpleMeshPass::__anon343731bd0702

Source/Runtime/Renderer/Public/SimpleMeshDrawCommandPass.h, строка 208 · function

```
AddSimpleMeshPass::__anon343731bd0702(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 208–210

```
207 Захват лямбды — [ViewPortRect]
209 Вызывает RHICmdList.SetViewport(ViewPortRect.Min.X, ViewPortRect.Min.Y, 0.0f, ViewPortRect.Max.X, ViewPortRect.Max.Y, 1.0f)
```

<a id="sym-1549230"></a>

## FStaticMeshBatch::FStaticMeshBatch

Source/Runtime/Renderer/Public/StaticMeshBatch.h, строка 26 · prototype

```
FStaticMeshBatch::FStaticMeshBatch(FPrimitiveSceneInfo * InPrimitiveSceneInfo,const FMeshBatch & InMesh,FHitProxyId InHitProxyId)
```

[Разбор связанной реализации](symbols-1546.md#sym-1545232)

Комментарий исходника

```
Constructor/destructor.
```

<a id="sym-1549231"></a>

## FStaticMeshBatch::~FStaticMeshBatch

Source/Runtime/Renderer/Public/StaticMeshBatch.h, строка 27 · prototype

```
FStaticMeshBatch::~FStaticMeshBatch()
```

[Разбор связанной реализации](symbols-1546.md#sym-1545234)

<a id="sym-1549232"></a>

## FStaticMeshBatch::FStaticMeshBatch

Source/Runtime/Renderer/Public/StaticMeshBatch.h, строка 31 · prototype

```
FStaticMeshBatch::FStaticMeshBatch(const FStaticMeshBatch & InStaticMesh)
```

[Разбор связанной реализации](symbols-1546.md#sym-1545233)

Комментарий исходника

```
Private copy constructor.
```

<a id="sym-1549233"></a>

## FStaticMeshBatchRelevance::FStaticMeshBatchRelevance

Source/Runtime/Renderer/Public/StaticMeshBatch.h, строка 43 · prototype

```
FStaticMeshBatchRelevance::FStaticMeshBatchRelevance(const FStaticMeshBatch & StaticMesh,float InScreenSize,bool InbSupportsCachingMeshDrawCommands,bool InbUseSkyMaterial,bool bInUseSingleLayerWaterMaterial,bool bInUseAnisotropy,bool bInSupportsNaniteRendering,bool bInSupportsGPUScene,bool bInUseForWaterInfoTextureDepth,bool bInUseForLumenSceneCapture,uint8 InDecalRenderTargetModeMask,ERHIFeatureLevel::Type FeatureLevel)
```

[Разбор связанной реализации](symbols-1546.md#sym-1545235)

<a id="sym-1549234"></a>

## FStaticMeshBatchRelevance::GetLODIndex

Source/Runtime/Renderer/Public/StaticMeshBatch.h, строка 57 · function

```
int8 FStaticMeshBatchRelevance::GetLODIndex() const
```

AST · строки 57–57

```
57 Возвращает bInvalidLODIndex ? -1 : int8(UnsignedLODIndex)
```

<a id="sym-1549235"></a>

## FStaticMeshBatchRelevance::GetStaticMeshCommandInfoIndex

Source/Runtime/Renderer/Public/StaticMeshBatch.h, строка 128 · prototype

```
int32 FStaticMeshBatchRelevance::GetStaticMeshCommandInfoIndex(EMeshPass::Type MeshPass) const
```

[Разбор связанной реализации](symbols-1546.md#sym-1545236)

Комментарий исходника

```
Computes index of cached mesh draw command in FPrimitiveSceneInfo::CachedMeshDrawCommandInfos, for a given mesh pass.
```

<a id="sym-1549236"></a>

## FRDGSystemTextures::Create

Source/Runtime/Renderer/Public/SystemTextures.h, строка 15 · prototype

```
const FRDGSystemTextures & FRDGSystemTextures::Create(FRDGBuilder & GraphBuilder)
```

[Разбор связанной реализации](symbols-1546.md#sym-1545590)

Комментарий исходника

```
Call to initialize for the requested builder instance.
```

<a id="sym-1549237"></a>

## FRDGSystemTextures::Get

Source/Runtime/Renderer/Public/SystemTextures.h, строка 18 · prototype

```
const FRDGSystemTextures & FRDGSystemTextures::Get(FRDGBuilder & GraphBuilder)
```

[Разбор связанной реализации](symbols-1546.md#sym-1545592)

Комментарий исходника

```
Returns the instance for the builder. Must be called after Create.
```

<a id="sym-1549238"></a>

## FRDGSystemTextures::IsValid

Source/Runtime/Renderer/Public/SystemTextures.h, строка 21 · prototype

```
bool FRDGSystemTextures::IsValid(FRDGBuilder & GraphBuilder)
```

[Разбор связанной реализации](symbols-1546.md#sym-1545593)

Комментарий исходника

```
Returns whether the system textures have been created.
```

<a id="sym-1549239"></a>

## FSystemTextures::FSystemTextures

Source/Runtime/Renderer/Public/SystemTextures.h, строка 84 · function

```
FSystemTextures::FSystemTextures()
```

AST · строки 84–87

```
85 Инициализирует — : FRenderResource() , FeatureLevelInitializedTo(ERHIFeatureLevel::Num)
87 Пустое тело функции.
```

<a id="sym-1549240"></a>

## FSystemTextures::InitializeTextures

Source/Runtime/Renderer/Public/SystemTextures.h, строка 92 · prototype

```
void FSystemTextures::InitializeTextures(FRHICommandListImmediate & RHICmdList,const ERHIFeatureLevel::Type InFeatureLevel)
```

[Разбор связанной реализации](symbols-1546.md#sym-1545594)

Комментарий исходника

```
Initialize/allocate textures if not already.
```

<a id="sym-1549241"></a>

## FSystemTextures::ReleaseRHI

Source/Runtime/Renderer/Public/SystemTextures.h, строка 98 · prototype

```
void FSystemTextures::ReleaseRHI()
```

[Разбор связанной реализации](symbols-1546.md#sym-1545601)

Комментарий исходника

```
Release textures when device is lost/destroyed.
```

<a id="sym-1549242"></a>

## FSystemTextures::GetWhiteDummy

Source/Runtime/Renderer/Public/SystemTextures.h, строка 178 · prototype

```
FRDGTextureRef FSystemTextures::GetWhiteDummy(FRDGBuilder & GraphBuilder) const
```

[Разбор связанной реализации](symbols-1546.md#sym-1545605)

Комментарий исходника

```
Create simple default texture
```

<a id="sym-1549243"></a>

## FSystemTextures::GetBlackDummy

Source/Runtime/Renderer/Public/SystemTextures.h, строка 179 · prototype

```
FRDGTextureRef FSystemTextures::GetBlackDummy(FRDGBuilder & GraphBuilder) const
```

[Разбор связанной реализации](symbols-1546.md#sym-1545602)

<a id="sym-1549244"></a>

## FSystemTextures::GetBlackArrayDummy

Source/Runtime/Renderer/Public/SystemTextures.h, строка 180 · prototype

```
FRDGTextureRef FSystemTextures::GetBlackArrayDummy(FRDGBuilder & GraphBuilder) const
```

[Разбор связанной реализации](symbols-1546.md#sym-1545604)

<a id="sym-1549245"></a>

## FSystemTextures::GetZeroUIntDummy

Source/Runtime/Renderer/Public/SystemTextures.h, строка 181 · prototype

```
FRDGTextureRef FSystemTextures::GetZeroUIntDummy(FRDGBuilder & GraphBuilder) const
```

[Разбор связанной реализации](symbols-1546.md#sym-1545616)

<a id="sym-1549246"></a>

## FSystemTextures::GetZeroUIntArrayDummy

Source/Runtime/Renderer/Public/SystemTextures.h, строка 182 · prototype

```
FRDGTextureRef FSystemTextures::GetZeroUIntArrayDummy(FRDGBuilder & GraphBuilder) const
```

[Разбор связанной реализации](symbols-1546.md#sym-1545617)

<a id="sym-1549247"></a>

## FSystemTextures::GetZeroUIntArrayAtomicCompatDummy

Source/Runtime/Renderer/Public/SystemTextures.h, строка 183 · prototype

```
FRDGTextureRef FSystemTextures::GetZeroUIntArrayAtomicCompatDummy(FRDGBuilder & GraphBuilder) const
```

[Разбор связанной реализации](symbols-1546.md#sym-1545618)

<a id="sym-1549248"></a>

## FSystemTextures::GetZeroUShort4Dummy

Source/Runtime/Renderer/Public/SystemTextures.h, строка 184 · prototype

```
FRDGTextureRef FSystemTextures::GetZeroUShort4Dummy(FRDGBuilder & GraphBuilder) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1549249"></a>

## FSystemTextures::GetBlackAlphaOneDummy

Source/Runtime/Renderer/Public/SystemTextures.h, строка 185 · prototype

```
FRDGTextureRef FSystemTextures::GetBlackAlphaOneDummy(FRDGBuilder & GraphBuilder) const
```

[Разбор связанной реализации](symbols-1546.md#sym-1545603)

<a id="sym-1549250"></a>

## FSystemTextures::GetMaxFP16Depth

Source/Runtime/Renderer/Public/SystemTextures.h, строка 186 · prototype

```
FRDGTextureRef FSystemTextures::GetMaxFP16Depth(FRDGBuilder & GraphBuilder) const
```

[Разбор связанной реализации](symbols-1546.md#sym-1545606)

<a id="sym-1549251"></a>

## FSystemTextures::GetDepthDummy

Source/Runtime/Renderer/Public/SystemTextures.h, строка 187 · prototype

```
FRDGTextureRef FSystemTextures::GetDepthDummy(FRDGBuilder & GraphBuilder) const
```

[Разбор связанной реализации](symbols-1546.md#sym-1545607)

<a id="sym-1549252"></a>

## FSystemTextures::GetStencilDummy

Source/Runtime/Renderer/Public/SystemTextures.h, строка 188 · prototype

```
FRDGTextureRef FSystemTextures::GetStencilDummy(FRDGBuilder & GraphBuilder) const
```

[Разбор связанной реализации](symbols-1546.md#sym-1545608)

<a id="sym-1549253"></a>

## FSystemTextures::GetGreenDummy

Source/Runtime/Renderer/Public/SystemTextures.h, строка 189 · prototype

```
FRDGTextureRef FSystemTextures::GetGreenDummy(FRDGBuilder & GraphBuilder) const
```

[Разбор связанной реализации](symbols-1546.md#sym-1545609)

<a id="sym-1549254"></a>

## FSystemTextures::GetDefaultNormal8Bit

Source/Runtime/Renderer/Public/SystemTextures.h, строка 190 · prototype

```
FRDGTextureRef FSystemTextures::GetDefaultNormal8Bit(FRDGBuilder & GraphBuilder) const
```

[Разбор связанной реализации](symbols-1546.md#sym-1545610)

<a id="sym-1549255"></a>

## FSystemTextures::GetMidGreyDummy

Source/Runtime/Renderer/Public/SystemTextures.h, строка 191 · prototype

```
FRDGTextureRef FSystemTextures::GetMidGreyDummy(FRDGBuilder & GraphBuilder) const
```

[Разбор связанной реализации](symbols-1546.md#sym-1545611)

<a id="sym-1549256"></a>

## FSystemTextures::GetVolumetricBlackDummy

Source/Runtime/Renderer/Public/SystemTextures.h, строка 192 · prototype

```
FRDGTextureRef FSystemTextures::GetVolumetricBlackDummy(FRDGBuilder & GraphBuilder) const
```

[Разбор связанной реализации](symbols-1546.md#sym-1545612)

<a id="sym-1549257"></a>

## FSystemTextures::GetVolumetricBlackUintDummy

Source/Runtime/Renderer/Public/SystemTextures.h, строка 193 · prototype

```
FRDGTextureRef FSystemTextures::GetVolumetricBlackUintDummy(FRDGBuilder & GraphBuilder) const
```

[Разбор связанной реализации](symbols-1546.md#sym-1545613)

<a id="sym-1549258"></a>

## FSystemTextures::GetCubeBlackDummy

Source/Runtime/Renderer/Public/SystemTextures.h, строка 194 · prototype

```
FRDGTextureRef FSystemTextures::GetCubeBlackDummy(FRDGBuilder & GraphBuilder) const
```

[Разбор связанной реализации](symbols-1546.md#sym-1545614)

<a id="sym-1549259"></a>

## FSystemTextures::GetCubeArrayBlackDummy

Source/Runtime/Renderer/Public/SystemTextures.h, строка 195 · prototype

```
FRDGTextureRef FSystemTextures::GetCubeArrayBlackDummy(FRDGBuilder & GraphBuilder) const
```

[Разбор связанной реализации](symbols-1546.md#sym-1545615)

<a id="sym-1549260"></a>

## FSystemTextures::GetSpaceFillingCurveTexture

Source/Runtime/Renderer/Public/SystemTextures.h, строка 196 · prototype

```
FRDGTextureRef FSystemTextures::GetSpaceFillingCurveTexture(FRDGBuilder & GraphBuilder)
```

[Разбор связанной реализации](symbols-1546.md#sym-1545619)

<a id="sym-1549261"></a>

## FSystemTextures::GetDefaultTexture2D

Source/Runtime/Renderer/Public/SystemTextures.h, строка 199 · prototype

```
FRDGTextureRef FSystemTextures::GetDefaultTexture2D(FRDGBuilder & GraphBuilder,EPixelFormat Format,float Value)
```

[Разбор связанной реализации](symbols-1546.md#sym-1545664)

Комментарий исходника

```
Create default 2D texture (1x1) with specific format and initialize value
```

<a id="sym-1549262"></a>

## FSystemTextures::GetDefaultTexture2D

Source/Runtime/Renderer/Public/SystemTextures.h, строка 200 · prototype

```
FRDGTextureRef FSystemTextures::GetDefaultTexture2D(FRDGBuilder & GraphBuilder,EPixelFormat Format,uint32 Value)
```

[Разбор связанной реализации](symbols-1546.md#sym-1545665)

<a id="sym-1549263"></a>

## FSystemTextures::GetDefaultTexture2D

Source/Runtime/Renderer/Public/SystemTextures.h, строка 201 · prototype

```
FRDGTextureRef FSystemTextures::GetDefaultTexture2D(FRDGBuilder & GraphBuilder,EPixelFormat Format,const FVector3f & Value)
```

[Разбор связанной реализации](symbols-1546.md#sym-1545666)

<a id="sym-1549264"></a>

## FSystemTextures::GetDefaultTexture2D

Source/Runtime/Renderer/Public/SystemTextures.h, строка 202 · prototype

```
FRDGTextureRef FSystemTextures::GetDefaultTexture2D(FRDGBuilder & GraphBuilder,EPixelFormat Format,const FVector4f & Value)
```

[Разбор связанной реализации](symbols-1546.md#sym-1545667)

<a id="sym-1549265"></a>

## FSystemTextures::GetDefaultTexture2D

Source/Runtime/Renderer/Public/SystemTextures.h, строка 203 · prototype

```
FRDGTextureRef FSystemTextures::GetDefaultTexture2D(FRDGBuilder & GraphBuilder,EPixelFormat Format,const FUintVector4 & Value)
```

[Разбор связанной реализации](symbols-1546.md#sym-1545668)

<a id="sym-1549266"></a>

## FSystemTextures::GetDefaultTexture2D

Source/Runtime/Renderer/Public/SystemTextures.h, строка 204 · prototype

```
FRDGTextureRef FSystemTextures::GetDefaultTexture2D(FRDGBuilder & GraphBuilder,EPixelFormat Format,const FClearValueBinding & Value)
```

[Разбор связанной реализации](symbols-1546.md#sym-1545669)

<a id="sym-1549267"></a>

## FSystemTextures::GetDefaultTexture

Source/Runtime/Renderer/Public/SystemTextures.h, строка 207 · prototype

```
FRDGTextureRef FSystemTextures::GetDefaultTexture(FRDGBuilder & GraphBuilder,ETextureDimension Dimension,EPixelFormat Format,float Value)
```

[Разбор связанной реализации](symbols-1546.md#sym-1545670)

Комментарий исходника

```
Create default 2D/3D/Cube/Array texture (1x1) with specific format and initialize value
```

<a id="sym-1549268"></a>

## FSystemTextures::GetDefaultTexture

Source/Runtime/Renderer/Public/SystemTextures.h, строка 208 · prototype

```
FRDGTextureRef FSystemTextures::GetDefaultTexture(FRDGBuilder & GraphBuilder,ETextureDimension Dimension,EPixelFormat Format,uint32 Value)
```

[Разбор связанной реализации](symbols-1546.md#sym-1545671)

<a id="sym-1549269"></a>

## FSystemTextures::GetDefaultTexture

Source/Runtime/Renderer/Public/SystemTextures.h, строка 209 · prototype

```
FRDGTextureRef FSystemTextures::GetDefaultTexture(FRDGBuilder & GraphBuilder,ETextureDimension Dimension,EPixelFormat Format,const FVector2D & Value)
```

[Разбор связанной реализации](symbols-1546.md#sym-1545672)

<a id="sym-1549270"></a>

## FSystemTextures::GetDefaultTexture

Source/Runtime/Renderer/Public/SystemTextures.h, строка 210 · prototype

```
FRDGTextureRef FSystemTextures::GetDefaultTexture(FRDGBuilder & GraphBuilder,ETextureDimension Dimension,EPixelFormat Format,const FIntPoint & Value)
```

[Разбор связанной реализации](symbols-1546.md#sym-1545673)

<a id="sym-1549271"></a>

## FSystemTextures::GetDefaultTexture

Source/Runtime/Renderer/Public/SystemTextures.h, строка 211 · prototype

```
FRDGTextureRef FSystemTextures::GetDefaultTexture(FRDGBuilder & GraphBuilder,ETextureDimension Dimension,EPixelFormat Format,const FVector3f & Value)
```

[Разбор связанной реализации](symbols-1546.md#sym-1545674)

<a id="sym-1549272"></a>

## FSystemTextures::GetDefaultTexture

Source/Runtime/Renderer/Public/SystemTextures.h, строка 212 · prototype

```
FRDGTextureRef FSystemTextures::GetDefaultTexture(FRDGBuilder & GraphBuilder,ETextureDimension Dimension,EPixelFormat Format,const FVector4f & Value)
```

[Разбор связанной реализации](symbols-1546.md#sym-1545675)

<a id="sym-1549273"></a>

## FSystemTextures::GetDefaultTexture

Source/Runtime/Renderer/Public/SystemTextures.h, строка 213 · prototype

```
FRDGTextureRef FSystemTextures::GetDefaultTexture(FRDGBuilder & GraphBuilder,ETextureDimension Dimension,EPixelFormat Format,const FUintVector4 & Value)
```

[Разбор связанной реализации](symbols-1546.md#sym-1545676)

<a id="sym-1549274"></a>

## FSystemTextures::GetDefaultTexture

Source/Runtime/Renderer/Public/SystemTextures.h, строка 214 · prototype

```
FRDGTextureRef FSystemTextures::GetDefaultTexture(FRDGBuilder & GraphBuilder,ETextureDimension Dimension,EPixelFormat Format,const FClearValueBinding & Value)
```

[Разбор связанной реализации](symbols-1546.md#sym-1545677)

<a id="sym-1549275"></a>

## FSystemTextures::GetDefaultBuffer

Source/Runtime/Renderer/Public/SystemTextures.h, строка 217 · prototype

```
FRDGBufferRef FSystemTextures::GetDefaultBuffer(FRDGBuilder & GraphBuilder,uint32 NumBytePerElement)
```

[Разбор связанной реализации](symbols-1546.md#sym-1545678)

Комментарий исходника

```
Create default buffer initialize to zero.
```

<a id="sym-1549276"></a>

## FSystemTextures::GetDefaultStructuredBuffer

Source/Runtime/Renderer/Public/SystemTextures.h, строка 218 · prototype

```
FRDGBufferRef FSystemTextures::GetDefaultStructuredBuffer(FRDGBuilder & GraphBuilder,uint32 NumBytePerElement)
```

[Разбор связанной реализации](symbols-1546.md#sym-1545679)

<a id="sym-1549277"></a>

## FSystemTextures::GetDefaultByteAddressBuffer

Source/Runtime/Renderer/Public/SystemTextures.h, строка 219 · prototype

```
FRDGBufferRef FSystemTextures::GetDefaultByteAddressBuffer(FRDGBuilder & GraphBuilder,uint32 NumBytePerElement)
```

[Разбор связанной реализации](symbols-1546.md#sym-1545680)

<a id="sym-1549278"></a>

## FSystemTextures::GetDefaultBuffer

Source/Runtime/Renderer/Public/SystemTextures.h, строка 222 · function

```
FRDGBufferRef FSystemTextures::GetDefaultBuffer(FRDGBuilder & GraphBuilder)
```

AST · строки 222–225

```
224 Возвращает GetDefaultBuffer(GraphBuilder, sizeof(T))
```

<a id="sym-1549279"></a>

## FSystemTextures::GetDefaultStructuredBuffer

Source/Runtime/Renderer/Public/SystemTextures.h, строка 228 · function

```
FRDGBufferRef FSystemTextures::GetDefaultStructuredBuffer(FRDGBuilder & GraphBuilder)
```

AST · строки 228–231

```
230 Возвращает GetDefaultStructuredBuffer(GraphBuilder, sizeof(T))
```

<a id="sym-1549280"></a>

## FSystemTextures::GetDefaultBuffer

Source/Runtime/Renderer/Public/SystemTextures.h, строка 234 · prototype

```
FRDGBufferRef FSystemTextures::GetDefaultBuffer(FRDGBuilder & GraphBuilder,uint32 NumBytePerElement,float Value)
```

[Разбор связанной реализации](symbols-1546.md#sym-1545681)

Комментарий исходника

```
Create a default buffer initialized with a reference element.
```

<a id="sym-1549281"></a>

## FSystemTextures::GetDefaultBuffer

Source/Runtime/Renderer/Public/SystemTextures.h, строка 235 · prototype

```
FRDGBufferRef FSystemTextures::GetDefaultBuffer(FRDGBuilder & GraphBuilder,uint32 NumBytePerElement,uint32 Value)
```

[Разбор связанной реализации](symbols-1546.md#sym-1545682)

<a id="sym-1549282"></a>

## FSystemTextures::GetDefaultBuffer

Source/Runtime/Renderer/Public/SystemTextures.h, строка 236 · prototype

```
FRDGBufferRef FSystemTextures::GetDefaultBuffer(FRDGBuilder & GraphBuilder,uint32 NumBytePerElement,const FVector3f & Value)
```

[Разбор связанной реализации](symbols-1546.md#sym-1545683)

<a id="sym-1549283"></a>

## FSystemTextures::GetDefaultBuffer

Source/Runtime/Renderer/Public/SystemTextures.h, строка 237 · prototype

```
FRDGBufferRef FSystemTextures::GetDefaultBuffer(FRDGBuilder & GraphBuilder,uint32 NumBytePerElement,const FVector4f & Value)
```

[Разбор связанной реализации](symbols-1546.md#sym-1545684)

<a id="sym-1549284"></a>

## FSystemTextures::GetDefaultBuffer

Source/Runtime/Renderer/Public/SystemTextures.h, строка 238 · prototype

```
FRDGBufferRef FSystemTextures::GetDefaultBuffer(FRDGBuilder & GraphBuilder,uint32 NumBytePerElement,const FUintVector4 & Value)
```

[Разбор связанной реализации](symbols-1546.md#sym-1545685)

<a id="sym-1549285"></a>

## FSystemTextures::GetDefaultStructuredBuffer

Source/Runtime/Renderer/Public/SystemTextures.h, строка 239 · prototype

```
FRDGBufferRef FSystemTextures::GetDefaultStructuredBuffer(FRDGBuilder & GraphBuilder,uint32 NumBytePerElement,float Value)
```

[Разбор связанной реализации](symbols-1546.md#sym-1545686)

<a id="sym-1549286"></a>

## FSystemTextures::GetDefaultStructuredBuffer

Source/Runtime/Renderer/Public/SystemTextures.h, строка 240 · prototype

```
FRDGBufferRef FSystemTextures::GetDefaultStructuredBuffer(FRDGBuilder & GraphBuilder,uint32 NumBytePerElement,uint32 Value)
```

[Разбор связанной реализации](symbols-1546.md#sym-1545687)

<a id="sym-1549287"></a>

## FSystemTextures::GetDefaultStructuredBuffer

Source/Runtime/Renderer/Public/SystemTextures.h, строка 241 · prototype

```
FRDGBufferRef FSystemTextures::GetDefaultStructuredBuffer(FRDGBuilder & GraphBuilder,uint32 NumBytePerElement,const FVector3f & Value)
```

[Разбор связанной реализации](symbols-1546.md#sym-1545688)

<a id="sym-1549288"></a>

## FSystemTextures::GetDefaultStructuredBuffer

Source/Runtime/Renderer/Public/SystemTextures.h, строка 242 · prototype

```
FRDGBufferRef FSystemTextures::GetDefaultStructuredBuffer(FRDGBuilder & GraphBuilder,uint32 NumBytePerElement,const FVector4f & Value)
```

[Разбор связанной реализации](symbols-1546.md#sym-1545689)

<a id="sym-1549289"></a>

## FSystemTextures::GetDefaultStructuredBuffer

Source/Runtime/Renderer/Public/SystemTextures.h, строка 243 · prototype

```
FRDGBufferRef FSystemTextures::GetDefaultStructuredBuffer(FRDGBuilder & GraphBuilder,uint32 NumBytePerElement,const FUintVector4 & Value)
```

[Разбор связанной реализации](symbols-1546.md#sym-1545690)

<a id="sym-1549290"></a>

## FSystemTextures::SetDefaultIfNull

Source/Runtime/Renderer/Public/SystemTextures.h, строка 247 · prototype

```
void FSystemTextures::SetDefaultIfNull(FRDGBuilder & GraphBuilder,FRDGTextureRef & Out)
```

[Разбор связанной реализации](symbols-1546.md#sym-1545691)

Комментарий исходника

```
Experimental functions (non-public)
```

<a id="sym-1549291"></a>

## FSystemTextures::SetDefaultIfNull

Source/Runtime/Renderer/Public/SystemTextures.h, строка 248 · prototype

```
void FSystemTextures::SetDefaultIfNull(FRDGBuilder & GraphBuilder,FRDGTextureUAVRef & Out)
```

[Разбор связанной реализации](symbols-1546.md#sym-1545692)

<a id="sym-1549292"></a>

## FSystemTextures::SetDefaultIfNull

Source/Runtime/Renderer/Public/SystemTextures.h, строка 249 · prototype

```
void FSystemTextures::SetDefaultIfNull(FRDGBuilder & GraphBuilder,TRDGBufferAccess<ERHIAccess::IndirectArgs> & Out)
```

[Разбор связанной реализации](symbols-1546.md#sym-1545693)

<a id="sym-1549293"></a>

## FSystemTextures::SetDefaultIfNull

Source/Runtime/Renderer/Public/SystemTextures.h, строка 250 · prototype

```
void FSystemTextures::SetDefaultIfNull(FRDGBuilder & GraphBuilder,FRDGBufferRef & Out)
```

[Разбор связанной реализации](symbols-1546.md#sym-1545694)

<a id="sym-1549294"></a>

## FSystemTextures::SetDefaultIfNull

Source/Runtime/Renderer/Public/SystemTextures.h, строка 251 · prototype

```
void FSystemTextures::SetDefaultIfNull(FRDGBuilder & GraphBuilder,FRDGBufferSRVRef & Out)
```

[Разбор связанной реализации](symbols-1546.md#sym-1545695)

<a id="sym-1549295"></a>

## FSystemTextures::SetDefaultIfNull

Source/Runtime/Renderer/Public/SystemTextures.h, строка 252 · prototype

```
void FSystemTextures::SetDefaultIfNull(FRDGBuilder & GraphBuilder,FRDGBufferUAVRef & Out)
```

[Разбор связанной реализации](symbols-1546.md#sym-1545696)

<a id="sym-1549296"></a>

## FSystemTextures::InitializeCommonTextures

Source/Runtime/Renderer/Public/SystemTextures.h, строка 265 · prototype

```
void FSystemTextures::InitializeCommonTextures(FRHICommandListImmediate & RHICmdList)
```

[Разбор связанной реализации](symbols-1546.md#sym-1545598)

<a id="sym-1549297"></a>

## FSystemTextures::InitializeFeatureLevelDependentTextures

Source/Runtime/Renderer/Public/SystemTextures.h, строка 266 · prototype

```
void FSystemTextures::InitializeFeatureLevelDependentTextures(FRHICommandListImmediate & RHICmdList,const ERHIFeatureLevel::Type InFeatureLevel)
```

[Разбор связанной реализации](symbols-1546.md#sym-1545599)

<a id="sym-1549298"></a>

## FSystemTextures::InitializeEngineDependentTextures

Source/Runtime/Renderer/Public/SystemTextures.h, строка 267 · prototype

```
void FSystemTextures::InitializeEngineDependentTextures(FRHICommandListImmediate & RHICmdList)
```

[Разбор связанной реализации](symbols-1546.md#sym-1545600)

<a id="sym-1549299"></a>

## UE::Renderer::Private::ITemporalUpscaler::IHistory::~IHistory

Source/Runtime/Renderer/Public/TemporalUpscaler.h, строка 20 · prototype

```
UE::Renderer::Private::ITemporalUpscaler::IHistory::~IHistory()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1549300"></a>

## UE::Renderer::Private::ITemporalUpscaler::IHistory::GetDebugName

Source/Runtime/Renderer/Public/TemporalUpscaler.h, строка 25 · prototype

```
const TCHAR * UE::Renderer::Private::ITemporalUpscaler::IHistory::GetDebugName() const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1549301"></a>

## UE::Renderer::Private::ITemporalUpscaler::IHistory::GetGPUSizeBytes

Source/Runtime/Renderer/Public/TemporalUpscaler.h, строка 28 · prototype

```
uint64 UE::Renderer::Private::ITemporalUpscaler::IHistory::GetGPUSizeBytes() const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1549302"></a>

## UE::Renderer::Private::ITemporalUpscaler::~ITemporalUpscaler

Source/Runtime/Renderer/Public/TemporalUpscaler.h, строка 69 · prototype

```
UE::Renderer::Private::ITemporalUpscaler::~ITemporalUpscaler()
```

Явное объявление · строки 69–69

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1549303"></a>

## UE::Renderer::Private::ITemporalUpscaler::GetDebugName

Source/Runtime/Renderer/Public/TemporalUpscaler.h, строка 72 · prototype

```
const TCHAR * UE::Renderer::Private::ITemporalUpscaler::GetDebugName() const
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1549304"></a>

## UE::Renderer::Private::ITemporalUpscaler::AddPasses

Source/Runtime/Renderer/Public/TemporalUpscaler.h, строка 75 · prototype

```
FOutputs UE::Renderer::Private::ITemporalUpscaler::AddPasses(FRDGBuilder & GraphBuilder,const FSceneView & View,const FInputs & Inputs) const
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1549305"></a>

## UE::Renderer::Private::ITemporalUpscaler::GetMinUpsampleResolutionFraction

Source/Runtime/Renderer/Public/TemporalUpscaler.h, строка 81 · prototype

```
float UE::Renderer::Private::ITemporalUpscaler::GetMinUpsampleResolutionFraction() const
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1549306"></a>

## UE::Renderer::Private::ITemporalUpscaler::GetMaxUpsampleResolutionFraction

Source/Runtime/Renderer/Public/TemporalUpscaler.h, строка 82 · prototype

```
float UE::Renderer::Private::ITemporalUpscaler::GetMaxUpsampleResolutionFraction() const
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1549307"></a>

## UE::Renderer::Private::ITemporalUpscaler::Fork_GameThread

Source/Runtime/Renderer/Public/TemporalUpscaler.h, строка 84 · prototype

```
ITemporalUpscaler * UE::Renderer::Private::ITemporalUpscaler::Fork_GameThread(const class FSceneViewFamily & ViewFamily) const
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1549308"></a>

## Nanite::FTessellationTable::FTessellationTable

Source/Runtime/Renderer/Public/TessellationTable.h, строка 21 · prototype

```
Nanite::FTessellationTable::FTessellationTable()
```

[Разбор связанной реализации](symbols-1538.md#sym-1537142)

<a id="sym-1549309"></a>

## Nanite::FTessellationTable::GetPattern

Source/Runtime/Renderer/Public/TessellationTable.h, строка 22 · prototype

```
int32 Nanite::FTessellationTable::GetPattern(FIntVector TessFactors) const
```

[Разбор связанной реализации](symbols-1538.md#sym-1537143)

<a id="sym-1549310"></a>

## Nanite::FTessellationTable::GetNumVerts

Source/Runtime/Renderer/Public/TessellationTable.h, строка 24 · prototype

```
uint32 Nanite::FTessellationTable::GetNumVerts(int32 Pattern) const
```

[Разбор связанной реализации](symbols-1550.md#sym-1549319)

<a id="sym-1549311"></a>

## Nanite::FTessellationTable::GetNumTris

Source/Runtime/Renderer/Public/TessellationTable.h, строка 25 · prototype

```
uint32 Nanite::FTessellationTable::GetNumTris(int32 Pattern) const
```

[Разбор связанной реализации](symbols-1550.md#sym-1549320)

<a id="sym-1549312"></a>

## Nanite::FTessellationTable::GetBarycentrics

Source/Runtime/Renderer/Public/TessellationTable.h, строка 28 · prototype

```
FIntVector Nanite::FTessellationTable::GetBarycentrics(uint32 Vert) const
```

[Разбор связанной реализации](symbols-1538.md#sym-1537144)

<a id="sym-1549313"></a>

## Nanite::FTessellationTable::SnapAtEdges

Source/Runtime/Renderer/Public/TessellationTable.h, строка 29 · prototype

```
void Nanite::FTessellationTable::SnapAtEdges(FIntVector & Barycentrics,const FIntVector & TessFactors) const
```

[Разбор связанной реализации](symbols-1538.md#sym-1537146)

<a id="sym-1549314"></a>

## Nanite::FTessellationTable::AddPatch

Source/Runtime/Renderer/Public/TessellationTable.h, строка 31 · prototype

```
void Nanite::FTessellationTable::AddPatch(const FIntVector & TessFactors)
```

[Разбор связанной реализации](symbols-1538.md#sym-1537155)

<a id="sym-1549315"></a>

## Nanite::FTessellationTable::AddToVertsAndIndices

Source/Runtime/Renderer/Public/TessellationTable.h, строка 32 · prototype

```
void Nanite::FTessellationTable::AddToVertsAndIndices(bool bImmediate,const FIntVector & TessFactors)
```

[Разбор связанной реализации](symbols-1538.md#sym-1537159)

<a id="sym-1549316"></a>

## Nanite::FTessellationTable::ConstrainToCacheWindow

Source/Runtime/Renderer/Public/TessellationTable.h, строка 34 · prototype

```
void Nanite::FTessellationTable::ConstrainToCacheWindow()
```

[Разбор связанной реализации](symbols-1538.md#sym-1537156)

<a id="sym-1549317"></a>

## Nanite::FTessellationTable::ConstrainForImmediateTessellation

Source/Runtime/Renderer/Public/TessellationTable.h, строка 35 · prototype

```
void Nanite::FTessellationTable::ConstrainForImmediateTessellation()
```

[Разбор связанной реализации](symbols-1538.md#sym-1537158)

<a id="sym-1549318"></a>

## Nanite::FTessellationTable::WriteSVG

Source/Runtime/Renderer/Public/TessellationTable.h, строка 37 · prototype

```
void Nanite::FTessellationTable::WriteSVG(const FIntVector & TessFactors)
```

[Разбор связанной реализации](symbols-1538.md#sym-1537160)

<a id="sym-1549319"></a>

## Nanite::FTessellationTable::GetNumVerts

Source/Runtime/Renderer/Public/TessellationTable.h, строка 43 · function

```
uint32 Nanite::FTessellationTable::GetNumVerts(int32 Pattern) const
```

AST · строки 43–47

```
45 Возвращает OffsetTable[ Pattern + 1 ].X - OffsetTable[ Pattern ].X
```

<a id="sym-1549320"></a>

## Nanite::FTessellationTable::GetNumTris

Source/Runtime/Renderer/Public/TessellationTable.h, строка 49 · function

```
uint32 Nanite::FTessellationTable::GetNumTris(int32 Pattern) const
```

AST · строки 49–53

```
51 Возвращает OffsetTable[ Pattern + 1 ].Y - OffsetTable[ Pattern ].Y
```

<a id="sym-1549321"></a>

## OrWhite2DIfNull

Source/Runtime/Renderer/Public/TextureFallbacks.h, строка 7 · function

```
FRHITexture * OrWhite2DIfNull(FRHITexture * Tex)
```

AST · строки 7–12

```
9 Объявляет — FRHITexture* Result = Tex ? Tex : GWhiteTexture->TextureRHI.GetReference();
10 Вызывает check(Result)
11 Возвращает Result
```

<a id="sym-1549322"></a>

## OrBlack2DIfNull

Source/Runtime/Renderer/Public/TextureFallbacks.h, строка 14 · function

```
FRHITexture * OrBlack2DIfNull(FRHITexture * Tex)
```

AST · строки 14–19

```
16 Объявляет — FRHITexture* Result = Tex ? Tex : GBlackTexture->TextureRHI.GetReference();
17 Вызывает check(Result)
18 Возвращает Result
```

<a id="sym-1549323"></a>

## OrBlack2DArrayIfNull

Source/Runtime/Renderer/Public/TextureFallbacks.h, строка 21 · function

```
FRHITexture * OrBlack2DArrayIfNull(FRHITexture * Tex)
```

AST · строки 21–26

```
23 Объявляет — FRHITexture* Result = Tex ? Tex : GBlackArrayTexture->TextureRHI.GetReference();
24 Вызывает check(Result)
25 Возвращает Result
```

<a id="sym-1549324"></a>

## OrBlack3DIfNull

Source/Runtime/Renderer/Public/TextureFallbacks.h, строка 28 · function

```
FRHITexture * OrBlack3DIfNull(FRHITexture * Tex)
```

AST · строки 28–32

```
31 Возвращает OrBlack2DIfNull(Tex ? Tex : GBlackVolumeTexture->TextureRHI.GetReference())
```

<a id="sym-1549325"></a>

## OrBlack3DAlpha1IfNull

Source/Runtime/Renderer/Public/TextureFallbacks.h, строка 34 · function

```
FRHITexture * OrBlack3DAlpha1IfNull(FRHITexture * Tex)
```

AST · строки 34–38

```
37 Возвращает OrBlack2DIfNull(Tex ? Tex : GBlackAlpha1VolumeTexture->TextureRHI.GetReference())
```

<a id="sym-1549326"></a>

## OrBlack3DUintIfNull

Source/Runtime/Renderer/Public/TextureFallbacks.h, строка 40 · function

```
FRHITexture * OrBlack3DUintIfNull(FRHITexture * Tex)
```

AST · строки 40–44

```
43 Возвращает OrBlack2DIfNull(Tex ? Tex : GBlackUintVolumeTexture->TextureRHI.GetReference())
```

<a id="sym-1549327"></a>

## SetBlack2DIfNull

Source/Runtime/Renderer/Public/TextureFallbacks.h, строка 46 · function

```
void SetBlack2DIfNull(FRHITexture * & Tex)
```

AST · строки 46–53

```
48 Если (!Tex)
50   Записывает в Tex значение GBlackTexture->TextureRHI.GetReference()
51   Вызывает check(Tex)
```

<a id="sym-1549328"></a>

## SetBlack3DIfNull

Source/Runtime/Renderer/Public/TextureFallbacks.h, строка 55 · function

```
void SetBlack3DIfNull(FRHITexture * & Tex)
```

AST · строки 55–63

```
57 Если (!Tex)
59   Записывает в Tex значение GBlackVolumeTexture->TextureRHI.GetReference()
61   Вызывает SetBlack2DIfNull(Tex)
```

<a id="sym-1549329"></a>

## SetBlackAlpha13DIfNull

Source/Runtime/Renderer/Public/TextureFallbacks.h, строка 65 · function

```
void SetBlackAlpha13DIfNull(FRHITexture * & Tex)
```

AST · строки 65–73

```
67 Если (!Tex)
69   Записывает в Tex значение GBlackAlpha1VolumeTexture->TextureRHI.GetReference()
71   Вызывает SetBlack2DIfNull(Tex)
```

<a id="sym-1549330"></a>

## OrWhite2DIfNull

Source/Runtime/Renderer/Public/TextureFallbacksRDG.h, строка 7 · function

```
FRDGTextureRef OrWhite2DIfNull(FRDGBuilder & GraphBuilder,FRDGTextureRef Texture)
```

AST · строки 7–10

```
9 Возвращает Texture ? Texture : GSystemTextures.GetWhiteDummy(GraphBuilder)
```

<a id="sym-1549331"></a>

## OrBlack2DIfNull

Source/Runtime/Renderer/Public/TextureFallbacksRDG.h, строка 12 · function

```
FRDGTextureRef OrBlack2DIfNull(FRDGBuilder & GraphBuilder,FRDGTextureRef Texture)
```

AST · строки 12–15

```
14 Возвращает Texture ? Texture : GSystemTextures.GetBlackDummy(GraphBuilder)
```

<a id="sym-1549332"></a>

## OrBlack2DArrayIfNull

Source/Runtime/Renderer/Public/TextureFallbacksRDG.h, строка 17 · function

```
FRDGTextureRef OrBlack2DArrayIfNull(FRDGBuilder & GraphBuilder,FRDGTextureRef Texture)
```

AST · строки 17–20

```
19 Возвращает Texture ? Texture : GSystemTextures.GetBlackArrayDummy(GraphBuilder)
```

<a id="sym-1549333"></a>

## OrBlack3DIfNull

Source/Runtime/Renderer/Public/TextureFallbacksRDG.h, строка 22 · function

```
FRDGTextureRef OrBlack3DIfNull(FRDGBuilder & GraphBuilder,FRDGTextureRef Texture)
```

AST · строки 22–25

```
24 Возвращает Texture ? Texture : GSystemTextures.GetVolumetricBlackDummy(GraphBuilder)
```

<a id="sym-1549334"></a>

## OrBlack3DUintIfNull

Source/Runtime/Renderer/Public/TextureFallbacksRDG.h, строка 27 · function

```
FRDGTextureRef OrBlack3DUintIfNull(FRDGBuilder & GraphBuilder,FRDGTextureRef Texture)
```

AST · строки 27–30

```
29 Возвращает Texture ? Texture : GSystemTextures.GetVolumetricBlackUintDummy(GraphBuilder)
```

<a id="sym-1549335"></a>

## SetBlack2DIfNull

Source/Runtime/Renderer/Public/TextureFallbacksRDG.h, строка 32 · function

```
void SetBlack2DIfNull(FRDGBuilder & GraphBuilder,FRDGTextureRef & Texture)
```

AST · строки 32–38

```
34 Если (!Texture)
36   Записывает в Texture значение GSystemTextures.GetBlackDummy(GraphBuilder)
```

<a id="sym-1549336"></a>

## SetBlack3DIfNull

Source/Runtime/Renderer/Public/TextureFallbacksRDG.h, строка 40 · function

```
void SetBlack3DIfNull(FRDGBuilder & GraphBuilder,FRDGTextureRef & Texture)
```

AST · строки 40–46

```
42 Если (!Texture)
44   Записывает в Texture значение GSystemTextures.GetVolumetricBlackDummy(GraphBuilder)
```

<a id="sym-1549337"></a>

## RuntimeVirtualTexture::FRenderPageTarget::operator =

Source/Runtime/Renderer/Public/VT/RuntimeVirtualTextureRender.h, строка 37 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FRenderPageTarget & RuntimeVirtualTexture::FRenderPageTarget::operator =(FRenderPageTarget const & RHS)
```

Явное объявление · строки 37–37

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1549338"></a>

## RuntimeVirtualTexture::FRenderPageDesc::operator =

Source/Runtime/Renderer/Public/VT/RuntimeVirtualTextureRender.h, строка 55 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FRenderPageDesc & RuntimeVirtualTexture::FRenderPageDesc::operator =(FRenderPageDesc const & RHS)
```

Явное объявление · строки 55–55

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1549339"></a>

## RuntimeVirtualTexture::FRenderPageBatchDesc::operator =

Source/Runtime/Renderer/Public/VT/RuntimeVirtualTextureRender.h, строка 97 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FRenderPageBatchDesc & RuntimeVirtualTexture::FRenderPageBatchDesc::operator =(FRenderPageBatchDesc const & RHS)
```

Явное объявление · строки 97–97

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1549340"></a>

## RuntimeVirtualTexture::IsSceneReadyToRender

Source/Runtime/Renderer/Public/VT/RuntimeVirtualTextureRender.h, строка 105 · prototype

```
bool RuntimeVirtualTexture::IsSceneReadyToRender(FSceneInterface * Scene)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546188)

Комментарий исходника

```
Returns true if the scene is initialized for rendering to runtime virtual textures. Always check this before calling RenderPages().
```

<a id="sym-1549341"></a>

## RuntimeVirtualTexture::RenderPages

Source/Runtime/Renderer/Public/VT/RuntimeVirtualTextureRender.h, строка 108 · prototype

```
void RuntimeVirtualTexture::RenderPages(FRDGBuilder & GraphBuilder,FRenderPageBatchDesc const & InDesc)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546192)

Комментарий исходника

```
Render a batch of pages for a runtime virtual texture.
```

<a id="sym-1549342"></a>

## RuntimeVirtualTexture::InitPageBatch

Source/Runtime/Renderer/Public/VT/RuntimeVirtualTextureRender.h, строка 111 · prototype

```
FBatchRenderContext const * RuntimeVirtualTexture::InitPageBatch(FRDGBuilder & GraphBuilder,FRenderPageBatchDesc const & InDesc)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546189)

Комментарий исходника

```
Get a context for rendering a batch of pages.
```

<a id="sym-1549343"></a>

## RuntimeVirtualTexture::RenderPageBatch

Source/Runtime/Renderer/Public/VT/RuntimeVirtualTextureRender.h, строка 113 · prototype

```
void RuntimeVirtualTexture::RenderPageBatch(FRDGBuilder & GraphBuilder,FBatchRenderContext const & InBatch)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546190)

Комментарий исходника

```
Do rendering for all pages in a context.
```

<a id="sym-1549344"></a>

## RuntimeVirtualTexture::FinalizePageBatch

Source/Runtime/Renderer/Public/VT/RuntimeVirtualTextureRender.h, строка 115 · prototype

```
void RuntimeVirtualTexture::FinalizePageBatch(FRDGBuilder & GraphBuilder,FBatchRenderContext const & InBatch)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546191)

Комментарий исходника

```
Finalize all pages in a context to their final physical location.
```

<a id="sym-1549345"></a>

## RuntimeVirtualTexture::RenderPagesStandAlone

Source/Runtime/Renderer/Public/VT/RuntimeVirtualTextureRender.h, строка 118 · function

```
void RuntimeVirtualTexture::RenderPagesStandAlone(FRDGBuilder & GraphBuilder,FRenderPageBatchDesc const & InDesc)
```

Передаёт управление RenderPages с аргументами GraphBuilder, InDesc. Сам вызов записан как отдельная инструкция.

AST · строки 118–121

```
120 Вызывает RenderPages(GraphBuilder, InDesc)
```

<a id="sym-1549346"></a>

## RuntimeVirtualTexture::GetRuntimeVirtualTextureSceneIndex_GameThread

Source/Runtime/Renderer/Public/VT/RuntimeVirtualTextureRender.h, строка 125 · prototype

```
uint32 RuntimeVirtualTexture::GetRuntimeVirtualTextureSceneIndex_GameThread(URuntimeVirtualTextureComponent * InComponent)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546193)

<a id="sym-1549347"></a>

## FVirtualTextureFeedbackBufferDesc::Init

Source/Runtime/Renderer/Public/VT/VirtualTextureFeedbackBuffer.h, строка 18 · prototype

```
void FVirtualTextureFeedbackBufferDesc::Init(int32 InBufferSize)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546502)

<a id="sym-1549348"></a>

## FVirtualTextureFeedbackBufferDesc::Init2D

Source/Runtime/Renderer/Public/VT/VirtualTextureFeedbackBuffer.h, строка 20 · prototype

```
void FVirtualTextureFeedbackBufferDesc::Init2D(FIntPoint InBufferSize)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546503)

<a id="sym-1549349"></a>

## FVirtualTextureFeedbackBufferDesc::Init2D

Source/Runtime/Renderer/Public/VT/VirtualTextureFeedbackBuffer.h, строка 22 · prototype

```
void FVirtualTextureFeedbackBufferDesc::Init2D(FIntPoint InUnscaledBufferSize,TArrayView<FIntRect> const & InUnscaledViewRects,int32 InBufferScale)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546504)

<a id="sym-1549350"></a>

## SubmitVirtualTextureFeedbackBuffer

Source/Runtime/Renderer/Public/VT/VirtualTextureFeedbackBuffer.h, строка 39 · prototype

```
void SubmitVirtualTextureFeedbackBuffer(FRHICommandList & RHICmdList,FBufferRHIRef const & InBuffer,FVirtualTextureFeedbackBufferDesc const & InDesc)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546505)

Комментарий исходника

```
Submit an RHIBuffer containing virtual texture feedback data to the virtual texture system.
The buffer is internally copied to the CPU and parsed to determine which virtual texture pages need to be mapped.
RHIBuffers that are passed in are expected to have been transitioned to a state for reading.
Multiple buffers can be transferred per frame using this function.
The function can be called from the render thread only.
```

<a id="sym-1549351"></a>

## SubmitVirtualTextureFeedbackBuffer

Source/Runtime/Renderer/Public/VT/VirtualTextureFeedbackBuffer.h, строка 40 · prototype

```
void SubmitVirtualTextureFeedbackBuffer(FRDGBuilder & GraphBuilder,FRDGBuffer * InBuffer,FVirtualTextureFeedbackBufferDesc const & InDesc)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546506)

<a id="sym-1549352"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Renderer/Public/VariableRateShadingImageManager.h, строка 28 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogVRS,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1549353"></a>

## FVariableRateShadingImageManager::FVariableRateShadingImageManager

Source/Runtime/Renderer/Public/VariableRateShadingImageManager.h, строка 86 · prototype

```
FVariableRateShadingImageManager::FVariableRateShadingImageManager()
```

[Разбор связанной реализации](symbols-1547.md#sym-1546972)

<a id="sym-1549354"></a>

## FVariableRateShadingImageManager::~FVariableRateShadingImageManager

Source/Runtime/Renderer/Public/VariableRateShadingImageManager.h, строка 87 · prototype

```
FVariableRateShadingImageManager::~FVariableRateShadingImageManager()
```

[Разбор связанной реализации](symbols-1547.md#sym-1546973)

<a id="sym-1549355"></a>

## FVariableRateShadingImageManager::InitRHI

Source/Runtime/Renderer/Public/VariableRateShadingImageManager.h, строка 89 · prototype

```
void FVariableRateShadingImageManager::InitRHI(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546974)

<a id="sym-1549356"></a>

## FVariableRateShadingImageManager::ReleaseRHI

Source/Runtime/Renderer/Public/VariableRateShadingImageManager.h, строка 90 · prototype

```
void FVariableRateShadingImageManager::ReleaseRHI()
```

[Разбор связанной реализации](symbols-1547.md#sym-1546977)

<a id="sym-1549357"></a>

## FVariableRateShadingImageManager::GetVariableRateShadingImage

Source/Runtime/Renderer/Public/VariableRateShadingImageManager.h, строка 96 · prototype

```
FRDGTextureRef FVariableRateShadingImageManager::GetVariableRateShadingImage(FRDGBuilder & GraphBuilder,const FViewInfo & ViewInfo,EVRSPassType PassType,bool bRequestSoftwareImage=false)
```

Комментарий исходника

```
Get the combined VRS image for the specified view setup, target size/configuration, and application flags.
May be run multiple times from different passes.
```

<a id="sym-1549358"></a>

## FVariableRateShadingImageManager::PrepareImageBasedVRS

Source/Runtime/Renderer/Public/VariableRateShadingImageManager.h, строка 102 · prototype

```
void FVariableRateShadingImageManager::PrepareImageBasedVRS(FRDGBuilder & GraphBuilder,const FSceneViewFamily & ViewFamily,const FMinimalSceneTextures & SceneTextures)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546991)

Комментарий исходника

```
Prepare VRS images and store them for later access.
Should be run exactly once in Render(), before attempting to get any VRS images for that frame.
```

<a id="sym-1549359"></a>

## FVariableRateShadingImageManager::IsTypeEnabledForView

Source/Runtime/Renderer/Public/VariableRateShadingImageManager.h, строка 107 · prototype

```
bool FVariableRateShadingImageManager::IsTypeEnabledForView(const FSceneView & View,EVRSSourceType Type)
```

Комментарий исходника

```
Returns true if any generator among the given types is enabled, false otherwise.
```

<a id="sym-1549360"></a>

## FVariableRateShadingImageManager::RegisterExternalImageGenerator

Source/Runtime/Renderer/Public/VariableRateShadingImageManager.h, строка 109 · prototype

```
void FVariableRateShadingImageManager::RegisterExternalImageGenerator(IVariableRateShadingImageGenerator * ExternalGenerator)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546995)

<a id="sym-1549361"></a>

## FVariableRateShadingImageManager::UnregisterExternalImageGenerator

Source/Runtime/Renderer/Public/VariableRateShadingImageManager.h, строка 110 · prototype

```
void FVariableRateShadingImageManager::UnregisterExternalImageGenerator(IVariableRateShadingImageGenerator * ExternalGenerator)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546996)

<a id="sym-1549362"></a>

## FVariableRateShadingImageManager::IsHardwareVRSSupported

Source/Runtime/Renderer/Public/VariableRateShadingImageManager.h, строка 112 · prototype

```
bool FVariableRateShadingImageManager::IsHardwareVRSSupported()
```

[Разбор связанной реализации](symbols-1547.md#sym-1546975)

<a id="sym-1549363"></a>

## FVariableRateShadingImageManager::IsSoftwareVRSSupported

Source/Runtime/Renderer/Public/VariableRateShadingImageManager.h, строка 113 · prototype

```
bool FVariableRateShadingImageManager::IsSoftwareVRSSupported()
```

[Разбор связанной реализации](symbols-1547.md#sym-1546976)

<a id="sym-1549364"></a>

## FVariableRateShadingImageManager::IsPipelineVRSEnabled

Source/Runtime/Renderer/Public/VariableRateShadingImageManager.h, строка 115 · prototype

```
bool FVariableRateShadingImageManager::IsPipelineVRSEnabled() const
```

[Разбор связанной реализации](symbols-1547.md#sym-1546978)

<a id="sym-1549365"></a>

## FVariableRateShadingImageManager::IsAttachmentVRSEnabled

Source/Runtime/Renderer/Public/VariableRateShadingImageManager.h, строка 116 · prototype

```
bool FVariableRateShadingImageManager::IsAttachmentVRSEnabled() const
```

[Разбор связанной реализации](symbols-1547.md#sym-1546979)

<a id="sym-1549366"></a>

## FVariableRateShadingImageManager::IsVRSEnabledForFrame

Source/Runtime/Renderer/Public/VariableRateShadingImageManager.h, строка 118 · prototype

```
bool FVariableRateShadingImageManager::IsVRSEnabledForFrame() const
```

[Разбор связанной реализации](symbols-1547.md#sym-1546980)

<a id="sym-1549367"></a>

## FVariableRateShadingImageManager::IsHardwareVRSEnabledForFrame

Source/Runtime/Renderer/Public/VariableRateShadingImageManager.h, строка 119 · prototype

```
bool FVariableRateShadingImageManager::IsHardwareVRSEnabledForFrame() const
```

[Разбор связанной реализации](symbols-1547.md#sym-1546981)

<a id="sym-1549368"></a>

## FVariableRateShadingImageManager::IsSoftwareVRSEnabledForFrame

Source/Runtime/Renderer/Public/VariableRateShadingImageManager.h, строка 120 · prototype

```
bool FVariableRateShadingImageManager::IsSoftwareVRSEnabledForFrame() const
```

[Разбор связанной реализации](symbols-1547.md#sym-1546982)

<a id="sym-1549369"></a>

## FVariableRateShadingImageManager::IsHardwareVRSEnabled

Source/Runtime/Renderer/Public/VariableRateShadingImageManager.h, строка 123 · function

```
bool FVariableRateShadingImageManager::IsHardwareVRSEnabled()
```

Возвращает результат IsHardwareVRSEnabledForFrame без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–123

```
123 Возвращает IsHardwareVRSEnabledForFrame()
```

<a id="sym-1549370"></a>

## FVariableRateShadingImageManager::IsSoftwareVRSEnabled

Source/Runtime/Renderer/Public/VariableRateShadingImageManager.h, строка 126 · function

```
bool FVariableRateShadingImageManager::IsSoftwareVRSEnabled()
```

Возвращает результат IsSoftwareVRSEnabledForFrame без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–126

```
126 Возвращает IsSoftwareVRSEnabledForFrame()
```

<a id="sym-1549371"></a>

## FVariableRateShadingImageManager::GetNeedStaticMeshUpdate

Source/Runtime/Renderer/Public/VariableRateShadingImageManager.h, строка 128 · prototype

```
bool FVariableRateShadingImageManager::GetNeedStaticMeshUpdate() const
```

[Разбор связанной реализации](symbols-1547.md#sym-1546983)

<a id="sym-1549372"></a>

## FVariableRateShadingImageManager::SetNeedStaticMeshUpdate

Source/Runtime/Renderer/Public/VariableRateShadingImageManager.h, строка 129 · prototype

```
void FVariableRateShadingImageManager::SetNeedStaticMeshUpdate(bool bInNeedStaticMeshUpdate)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546984)

<a id="sym-1549373"></a>

## FVariableRateShadingImageManager::IsVRSCompatibleWithView

Source/Runtime/Renderer/Public/VariableRateShadingImageManager.h, строка 131 · prototype

```
bool FVariableRateShadingImageManager::IsVRSCompatibleWithView(const FViewInfo & View)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546986)

<a id="sym-1549374"></a>

## FVariableRateShadingImageManager::IsVRSCompatibleWithOutputType

Source/Runtime/Renderer/Public/VariableRateShadingImageManager.h, строка 132 · prototype

```
bool FVariableRateShadingImageManager::IsVRSCompatibleWithOutputType(const EDisplayOutputFormat & DisplayOutputFormat)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546985)

<a id="sym-1549375"></a>

## FVariableRateShadingImageManager::GetSRITileSize

Source/Runtime/Renderer/Public/VariableRateShadingImageManager.h, строка 134 · prototype

```
FIntPoint FVariableRateShadingImageManager::GetSRITileSize(bool bSoftwareSize=false)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546987)

<a id="sym-1549376"></a>

## FVariableRateShadingImageManager::GetSRIDesc

Source/Runtime/Renderer/Public/VariableRateShadingImageManager.h, строка 135 · prototype

```
FRDGTextureDesc FVariableRateShadingImageManager::GetSRIDesc(const FSceneViewFamily & ViewFamily,bool bSoftwareSize=false)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546988)

<a id="sym-1549377"></a>

## FVariableRateShadingImageManager::GetNumberOfSupportedRates

Source/Runtime/Renderer/Public/VariableRateShadingImageManager.h, строка 136 · prototype

```
int32 FVariableRateShadingImageManager::GetNumberOfSupportedRates()
```

[Разбор связанной реализации](symbols-1547.md#sym-1546989)

<a id="sym-1549378"></a>

## FVariableRateShadingImageManager::DrawDebugPreview

Source/Runtime/Renderer/Public/VariableRateShadingImageManager.h, строка 138 · prototype

```
void FVariableRateShadingImageManager::DrawDebugPreview(FRDGBuilder & GraphBuilder,const FSceneViewFamily & ViewFamily,FRDGTextureRef OutputSceneColor)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546994)

<a id="sym-1549379"></a>

## FVariableRateShadingImageManager::CombineShadingRateImages

Source/Runtime/Renderer/Public/VariableRateShadingImageManager.h, строка 151 · prototype

```
FRDGTextureRef FVariableRateShadingImageManager::CombineShadingRateImages(FRDGBuilder & GraphBuilder,const FSceneViewFamily & ViewFamily,TArray<FRDGTextureRef> Sources)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546997)

<a id="sym-1549380"></a>

## FVariableRateShadingImageManager::GetForceRateImage

Source/Runtime/Renderer/Public/VariableRateShadingImageManager.h, строка 152 · prototype

```
FRDGTextureRef FVariableRateShadingImageManager::GetForceRateImage(FRDGBuilder & GraphBuilder,const FSceneViewFamily & ViewFamily,int RateIndex=0,bool bGetSoftwareImage=false)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546998)

<a id="sym-1549381"></a>

## FVariableRateShadingImageManager::GetForceRateImage

Source/Runtime/Renderer/Public/VariableRateShadingImageManager.h, строка 155 · function

```
FRDGTextureRef FVariableRateShadingImageManager::GetForceRateImage(FRDGBuilder & GraphBuilder,const FSceneViewFamily & ViewFamily,int RateIndex=0,EVRSImageType ImageType=EVRSImageType::Full,bool bGetSoftwareImage=false)
```

Возвращает результат GetForceRateImage с аргументами GraphBuilder, ViewFamily, RateIndex, bGetSoftwareImage. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 155–156

```
156 Возвращает GetForceRateImage(GraphBuilder, ViewFamily, RateIndex, bGetSoftwareImage)
```

<a id="sym-1549382"></a>

## FVariableRateShadingImageManager::GetImageTypeFromPassType

Source/Runtime/Renderer/Public/VariableRateShadingImageManager.h, строка 158 · prototype

```
EVRSImageType FVariableRateShadingImageManager::GetImageTypeFromPassType(EVRSPassType PassType)
```

[Разбор связанной реализации](symbols-1547.md#sym-1546999)

<a id="sym-1549383"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Renderer/Public/VariableRateShadingImageManager.h, строка 167 · prototype

```
ENUM_CLASS_FLAGS(FVariableRateShadingImageManager::EVRSSourceType)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1549384"></a>

## IVariableRateShadingImageGenerator::~IVariableRateShadingImageGenerator

Source/Runtime/Renderer/Public/VariableRateShadingImageManager.h, строка 174 · prototype

```
IVariableRateShadingImageGenerator::~IVariableRateShadingImageGenerator()
```

Явное объявление · строки 174–174

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1549385"></a>

## IVariableRateShadingImageGenerator::GetImage

Source/Runtime/Renderer/Public/VariableRateShadingImageManager.h, строка 177 · prototype

```
FRDGTextureRef IVariableRateShadingImageGenerator::GetImage(FRDGBuilder & GraphBuilder,const FViewInfo & ViewInfo,FVariableRateShadingImageManager::EVRSImageType ImageType,bool bGetSoftwareImage=false)
```

Явное объявление · строки 177–177

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1549386"></a>

## IVariableRateShadingImageGenerator::PrepareImages

Source/Runtime/Renderer/Public/VariableRateShadingImageManager.h, строка 180 · prototype

```
void IVariableRateShadingImageGenerator::PrepareImages(FRDGBuilder & GraphBuilder,const FSceneViewFamily & ViewFamily,const FMinimalSceneTextures & SceneTextures,bool bPrepareHardwareImages,bool bPrepareSoftwareImages)
```

Явное объявление · строки 180–180

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1549387"></a>

## IVariableRateShadingImageGenerator::IsEnabled

Source/Runtime/Renderer/Public/VariableRateShadingImageManager.h, строка 183 · function

```
bool IVariableRateShadingImageGenerator::IsEnabled() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 183–183

```
183 Возвращает false
```

<a id="sym-1549388"></a>

## IVariableRateShadingImageGenerator::IsSupportedByView

Source/Runtime/Renderer/Public/VariableRateShadingImageManager.h, строка 186 · function

```
bool IVariableRateShadingImageGenerator::IsSupportedByView(const FSceneView & View) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 186–186

```
186 Возвращает false
```

<a id="sym-1549389"></a>

## IVariableRateShadingImageGenerator::GetType

Source/Runtime/Renderer/Public/VariableRateShadingImageManager.h, строка 189 · function

```
FVariableRateShadingImageManager::EVRSSourceType IVariableRateShadingImageGenerator::GetType() const
```

AST · строки 189–189

```
189 Возвращает FVariableRateShadingImageManager::EVRSSourceType::None
```

<a id="sym-1549390"></a>

## IVariableRateShadingImageGenerator::GetDebugImage

Source/Runtime/Renderer/Public/VariableRateShadingImageManager.h, строка 192 · prototype

```
FRDGTextureRef IVariableRateShadingImageGenerator::GetDebugImage(FRDGBuilder & GraphBuilder,const FViewInfo & ViewInfo,FVariableRateShadingImageManager::EVRSImageType ImageType,bool bGetSoftwareImage=false)
```

Явное объявление · строки 192–192

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1549391"></a>

## DECLARE_MULTICAST_DELEGATE

Source/Runtime/Renderer/Public/ViewDebug.h, строка 19 · prototype

```
DECLARE_MULTICAST_DELEGATE(FOnUpdateViewDebugInfo)
```

Явное объявление · строки 19–19

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnUpdateViewDebugInfo). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-1549392"></a>

## FViewDebugInfo::FViewDebugInfo

Source/Runtime/Renderer/Public/ViewDebug.h, строка 32 · prototype

```
FViewDebugInfo::FViewDebugInfo()
```

[Разбор связанной реализации](symbols-1548.md#sym-1547132)

<a id="sym-1549393"></a>

## FViewDebugInfo::Get

Source/Runtime/Renderer/Public/ViewDebug.h, строка 40 · function

```
FViewDebugInfo & FViewDebugInfo::Get()
```

Границы Ctags · строки 40–43

```
42 Возвращает Instance
```

<a id="sym-1549394"></a>

## FViewDebugInfo::FPrimitiveInfo::operator <

Source/Runtime/Renderer/Public/ViewDebug.h, строка 61 · function

```
bool FViewDebugInfo::FPrimitiveInfo::operator <(const FPrimitiveInfo & Other) const
```

AST · строки 61–71

```
64 Объявляет — const int32 NameCompare = Name.Compare(Other.Name);
65 Если (NameCompare != 0)
67   Возвращает NameCompare < 0
70 Возвращает PrimitiveSceneInfo < Other.PrimitiveSceneInfo
```

<a id="sym-1549395"></a>

## FViewDebugInfo::FPrimitiveInfo::IsPrimitiveValid

Source/Runtime/Renderer/Public/ViewDebug.h, строка 73 · function

```
bool FViewDebugInfo::FPrimitiveInfo::IsPrimitiveValid() const
```

AST · строки 73–87

```
75 Объявляет — bool bValid = true;
76 Обновляет bValid операцией &= с Owner.IsValid()
77 Обновляет bValid операцией &= с ComponentInterface != nullptr
78 Если (bValid)
80   Обновляет bValid операцией &= с ComponentUObject.IsValid()
81   Если (bValid)
83     Обновляет bValid операцией &= с !ComponentInterface->IsUnreachable()
86 Возвращает bValid
```

<a id="sym-1549396"></a>

## FViewDebugInfo::FPrimitiveInfo::HasLODs

Source/Runtime/Renderer/Public/ViewDebug.h, строка 89 · function

```
bool FViewDebugInfo::FPrimitiveInfo::HasLODs() const
```

AST · строки 89–92

```
91 Возвращает !Stats.LODStats.IsEmpty()
```

<a id="sym-1549397"></a>

## FViewDebugInfo::FPrimitiveInfo::IsLODIndexValid

Source/Runtime/Renderer/Public/ViewDebug.h, строка 94 · function

```
bool FViewDebugInfo::FPrimitiveInfo::IsLODIndexValid(int32 LOD) const
```

AST · строки 94–97

```
96 Возвращает LOD >= 0 && LOD < Stats.LODStats.Num()
```

<a id="sym-1549398"></a>

## FViewDebugInfo::FPrimitiveInfo::ComputeCurrentLODIndex

Source/Runtime/Renderer/Public/ViewDebug.h, строка 99 · prototype

```
int32 FViewDebugInfo::FPrimitiveInfo::ComputeCurrentLODIndex(int32 PlayerIndex=0,int32 ViewIndex=0) const
```

[Разбор связанной реализации](symbols-1548.md#sym-1547133)

<a id="sym-1549399"></a>

## FViewDebugInfo::FPrimitiveInfo::GetCurrentLOD

Source/Runtime/Renderer/Public/ViewDebug.h, строка 101 · function

```
FPrimitiveLODStats * FViewDebugInfo::FPrimitiveInfo::GetCurrentLOD(int32 PlayerIndex=0,int32 ViewIndex=0)
```

AST · строки 101–106

```
103 Объявляет — int32 LOD = ComputeCurrentLODIndex(PlayerIndex, ViewIndex);
104 Если (!IsLODIndexValid(LOD))
104   Записывает в LOD значение LODAtLastCapture
105 Возвращает IsLODIndexValid(LOD) ? &Stats.LODStats[LOD] : nullptr
```

<a id="sym-1549400"></a>

## FViewDebugInfo::FPrimitiveInfo::GetCurrentLOD

Source/Runtime/Renderer/Public/ViewDebug.h, строка 108 · function

```
const FPrimitiveLODStats * FViewDebugInfo::FPrimitiveInfo::GetCurrentLOD(int32 PlayerIndex=0,int32 ViewIndex=0) const
```

AST · строки 108–113

```
110 Объявляет — int32 LOD = ComputeCurrentLODIndex(PlayerIndex, ViewIndex);
111 Если (!IsLODIndexValid(LOD))
111   Записывает в LOD значение LODAtLastCapture
112 Возвращает IsLODIndexValid(LOD) ? &Stats.LODStats[LOD] : nullptr
```

<a id="sym-1549401"></a>

## FViewDebugInfo::FPrimitiveInfo::GetLOD

Source/Runtime/Renderer/Public/ViewDebug.h, строка 115 · function

```
FPrimitiveLODStats * FViewDebugInfo::FPrimitiveInfo::GetLOD(int32 LOD)
```

AST · строки 115–118

```
117 Возвращает IsLODIndexValid(LOD) ? &Stats.LODStats[LOD] : nullptr
```

<a id="sym-1549402"></a>

## FViewDebugInfo::FPrimitiveInfo::GetLOD

Source/Runtime/Renderer/Public/ViewDebug.h, строка 120 · function

```
const FPrimitiveLODStats * FViewDebugInfo::FPrimitiveInfo::GetLOD(int32 LOD) const
```

AST · строки 120–123

```
122 Возвращает IsLODIndexValid(LOD) ? &Stats.LODStats[LOD] : nullptr
```

<a id="sym-1549403"></a>

## FViewDebugInfo::FPrimitiveInfo::GetMaterial

Source/Runtime/Renderer/Public/ViewDebug.h, строка 125 · function

```
UMaterialInterface * FViewDebugInfo::FPrimitiveInfo::GetMaterial(uint16 Index) const
```

AST · строки 125–128

```
127 Возвращает Index < Materials.Num() ? Materials[Index].Get() : nullptr
```

<a id="sym-1549404"></a>

## FViewDebugInfo::FPrimitiveInfo::GetNumLODs

Source/Runtime/Renderer/Public/ViewDebug.h, строка 130 · function

```
int32 FViewDebugInfo::FPrimitiveInfo::GetNumLODs() const
```

Возвращает результат Stats.LODStats.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 130–133

```
132 Возвращает Stats.LODStats.Num()
```

<a id="sym-1549405"></a>

## FViewDebugInfo::FPrimitiveInfo::GetOwnerName

Source/Runtime/Renderer/Public/ViewDebug.h, строка 135 · function

```
FString FViewDebugInfo::FPrimitiveInfo::GetOwnerName() const
```

AST · строки 135–142

```
137 Если (const AActor* Actor = Cast<AActor>(Owner))
139   Возвращает Actor->GetHumanReadableName()
141 Возвращает ComponentInterface->GetOwnerName()
```

<a id="sym-1549406"></a>

## FViewDebugInfo::FPrimitiveInfo::GetPrimitiveLocation

Source/Runtime/Renderer/Public/ViewDebug.h, строка 144 · function

```
FVector FViewDebugInfo::FPrimitiveInfo::GetPrimitiveLocation() const
```

AST · строки 144–147

```
146 Возвращает ComponentInterface->GetTransform().GetLocation()
```

<a id="sym-1549407"></a>

## FViewDebugInfo::ProcessPrimitive

Source/Runtime/Renderer/Public/ViewDebug.h, строка 164 · prototype

```
void FViewDebugInfo::ProcessPrimitive(FPrimitiveSceneInfo * PrimitiveSceneInfo,const FViewInfo & View,FScene * Scene,IPrimitiveComponent * DebugComponent)
```

[Разбор связанной реализации](symbols-1548.md#sym-1547134)

<a id="sym-1549408"></a>

## FViewDebugInfo::CaptureNextFrame

Source/Runtime/Renderer/Public/ViewDebug.h, строка 166 · prototype

```
void FViewDebugInfo::CaptureNextFrame()
```

[Разбор связанной реализации](symbols-1548.md#sym-1547136)

<a id="sym-1549409"></a>

## FViewDebugInfo::EnableLiveCapture

Source/Runtime/Renderer/Public/ViewDebug.h, строка 168 · prototype

```
void FViewDebugInfo::EnableLiveCapture()
```

[Разбор связанной реализации](symbols-1548.md#sym-1547138)

<a id="sym-1549410"></a>

## FViewDebugInfo::DisableLiveCapture

Source/Runtime/Renderer/Public/ViewDebug.h, строка 170 · prototype

```
void FViewDebugInfo::DisableLiveCapture()
```

[Разбор связанной реализации](symbols-1548.md#sym-1547140)

<a id="sym-1549411"></a>

## FViewDebugInfo::ClearCaptureData

Source/Runtime/Renderer/Public/ViewDebug.h, строка 172 · prototype

```
void FViewDebugInfo::ClearCaptureData()
```

[Разбор связанной реализации](symbols-1548.md#sym-1547142)

<a id="sym-1549412"></a>

## FViewDebugInfo::ProcessPrimitives

Source/Runtime/Renderer/Public/ViewDebug.h, строка 175 · prototype

```
void FViewDebugInfo::ProcessPrimitives(FScene * Scene,const FViewInfo & View,const FViewCommands & ViewCommands)
```

[Разбор связанной реализации](symbols-1548.md#sym-1547146)

<a id="sym-1549413"></a>

## FViewDebugInfo::DumpDrawCallsToCSV

Source/Runtime/Renderer/Public/ViewDebug.h, строка 181 · prototype

```
void FViewDebugInfo::DumpDrawCallsToCSV()
```

[Разбор связанной реализации](symbols-1548.md#sym-1547148)

Комментарий исходника

```
Writes the draw call count of all currently tracked primitives to a csv file.
The file will be stored in /Saved/Profiling/Primitives/...
```

<a id="sym-1549414"></a>

## FViewDebugInfo::DumpToCSV

Source/Runtime/Renderer/Public/ViewDebug.h, строка 187 · prototype

```
void FViewDebugInfo::DumpToCSV() const
```

[Разбор связанной реализации](symbols-1548.md#sym-1547135)

Комментарий исходника

```
Writes detailed information about all currently tracked primitives to a csv file.
The file will be stored in /Saved/Profiling/Primitives/...
```

<a id="sym-1549415"></a>

## FViewDebugInfo::ForEachPrimitive

Source/Runtime/Renderer/Public/ViewDebug.h, строка 194 · function

```
void FViewDebugInfo::ForEachPrimitive(CallableT Action) const
```

AST · строки 194–206

```
196 Объявляет — const FPrimitiveSceneInfo* LastPrimitiveSceneInfo = nullptr;
197 Объявляет — FRWScopeLock ScopeLock(Lock, SLT_ReadOnly);
198 Перебор — for (const auto& [PrimitiveId, Primitive] : Primitives)
200   Если (Primitive.PrimitiveSceneInfo != LastPrimitiveSceneInfo)
202     Вызывает Invoke(Action, Primitive)
203     Записывает в LastPrimitiveSceneInfo значение Primitive.PrimitiveSceneInfo
```

<a id="sym-1549416"></a>

## FViewDebugInfo::HasEverUpdated

Source/Runtime/Renderer/Public/ViewDebug.h, строка 212 · prototype

```
bool FViewDebugInfo::HasEverUpdated() const
```

[Разбор связанной реализации](symbols-1548.md#sym-1547144)

Комментарий исходника

```
Checks if this debug information has ever been updated.
@returns True if the information has been updated at least once.
```

<a id="sym-1549417"></a>

## FViewDebugInfo::IsOutOfDate

Source/Runtime/Renderer/Public/ViewDebug.h, строка 218 · prototype

```
bool FViewDebugInfo::IsOutOfDate() const
```

[Разбор связанной реализации](symbols-1548.md#sym-1547145)

Комментарий исходника

```
Checks if current information is from an older frame.
@returns True if the data in this object is outdated.
```

<a id="sym-1549418"></a>

## FViewDebugInfo::AddUpdateHandler

Source/Runtime/Renderer/Public/ViewDebug.h, строка 221 · function

```
FDelegateHandle FViewDebugInfo::AddUpdateHandler(UserClass * UserObject,void (UserClass::* Func)())
```

Возвращает результат OnUpdate.AddRaw с аргументами UserObject, Func. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 221–224

```
223 Возвращает OnUpdate.AddRaw(UserObject, Func)
```

<a id="sym-1549419"></a>

## FViewDebugInfo::AddUpdateHandler

Source/Runtime/Renderer/Public/ViewDebug.h, строка 226 · function

```
FDelegateHandle FViewDebugInfo::AddUpdateHandler(void (* Func)())
```

Возвращает результат OnUpdate.AddStatic с аргументами Func. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 226–229

```
228 Возвращает OnUpdate.AddStatic(Func)
```

<a id="sym-1549420"></a>

## FViewDebugInfo::RemoveUpdateHandler

Source/Runtime/Renderer/Public/ViewDebug.h, строка 231 · function

```
void FViewDebugInfo::RemoveUpdateHandler(const FDelegateHandle & Handle)
```

Передаёт управление OnUpdate.Remove с аргументами Handle. Сам вызов записан как отдельная инструкция.

AST · строки 231–234

```
233 Вызывает OnUpdate.Remove(Handle)
```

<a id="sym-1549421"></a>

## FVolumeBounds::FVolumeBounds

Source/Runtime/Renderer/Public/VolumeRendering.h, строка 22 · function

```
FVolumeBounds::FVolumeBounds()
```

AST · строки 22–29

```
22 Инициализирует — : MinX(0), MinY(0), MinZ(0), MaxX(0), MaxY(0), MaxZ(0)
29 Пустое тело функции.
```

<a id="sym-1549422"></a>

## FVolumeBounds::FVolumeBounds

Source/Runtime/Renderer/Public/VolumeRendering.h, строка 31 · function

```
FVolumeBounds::FVolumeBounds(int32 Max)
```

AST · строки 31–38

```
31 Инициализирует — : MinX(0), MinY(0), MinZ(0), MaxX(Max), MaxY(Max), MaxZ(Max)
38 Пустое тело функции.
```

<a id="sym-1549423"></a>

## FVolumeBounds::IsValid

Source/Runtime/Renderer/Public/VolumeRendering.h, строка 40 · function

```
bool FVolumeBounds::IsValid() const
```

AST · строки 40–43

```
42 Возвращает MaxX > MinX && MaxY > MinY && MaxZ > MinZ
```

<a id="sym-1549424"></a>

## FWriteToSliceVS::FWriteToSliceVS

Source/Runtime/Renderer/Public/VolumeRendering.h, строка 51 · prototype

```
FWriteToSliceVS::FWriteToSliceVS()
```

Реализация для этой записи пока не установлена.

<a id="sym-1549425"></a>

## FWriteToSliceVS::FWriteToSliceVS

Source/Runtime/Renderer/Public/VolumeRendering.h, строка 52 · prototype

```
FWriteToSliceVS::FWriteToSliceVS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1549426"></a>

## FWriteToSliceVS::ShouldCompilePermutation

Source/Runtime/Renderer/Public/VolumeRendering.h, строка 54 · prototype

```
bool FWriteToSliceVS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Реализация для этой записи пока не установлена.

<a id="sym-1549427"></a>

## FWriteToSliceVS::ModifyCompilationEnvironment

Source/Runtime/Renderer/Public/VolumeRendering.h, строка 55 · prototype

```
void FWriteToSliceVS::ModifyCompilationEnvironment(const FGlobalShaderPermutationParameters & Parameters,FShaderCompilerEnvironment & OutEnvironment)
```

Реализация для этой записи пока не установлена.

<a id="sym-1549428"></a>

## FWriteToSliceVS::SetParameters

Source/Runtime/Renderer/Public/VolumeRendering.h, строка 57 · function

```
void FWriteToSliceVS::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,const FVolumeBounds & VolumeBounds,const FIntVector & VolumeResolution)
```

AST · строки 57–67

```
59 Объявляет — const float InvVolumeResolutionX = 1.0f / VolumeResolution.X;
60 Объявляет — const float InvVolumeResolutionY = 1.0f / VolumeResolution.Y;
61 Вызывает SetShaderValue(BatchedParameters, UVScaleBias, FVector4f( (VolumeBounds.MaxX - VolumeBounds.MinX) * InvVolumeResolutionX, (VolumeBounds.MaxY - VolumeBounds.MinY) * InvVolumeResolutionY, VolumeBounds.MinX * InvVolumeResolutionX, VolumeBounds.MinY * InvVolumeResolutionY))
66 Вызывает SetShaderValue(BatchedParameters, MinZ, VolumeBounds.MinZ)
```

<a id="sym-1549429"></a>

## FWriteToSliceVS::LAYOUT_FIELD

Source/Runtime/Renderer/Public/VolumeRendering.h, строка 70 · prototype

```
FWriteToSliceVS::LAYOUT_FIELD(FShaderParameter,UVScaleBias)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1549430"></a>

## FWriteToSliceVS::LAYOUT_FIELD

Source/Runtime/Renderer/Public/VolumeRendering.h, строка 71 · prototype

```
FWriteToSliceVS::LAYOUT_FIELD(FShaderParameter,MinZ)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1549431"></a>

## FWriteToSliceGS::FWriteToSliceGS

Source/Runtime/Renderer/Public/VolumeRendering.h, строка 79 · prototype

```
FWriteToSliceGS::FWriteToSliceGS()
```

Реализация для этой записи пока не установлена.

<a id="sym-1549432"></a>

## FWriteToSliceGS::FWriteToSliceGS

Source/Runtime/Renderer/Public/VolumeRendering.h, строка 80 · prototype

```
FWriteToSliceGS::FWriteToSliceGS(const ShaderMetaType::CompiledShaderInitializerType & Initializer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1549433"></a>

## FWriteToSliceGS::ShouldCompilePermutation

Source/Runtime/Renderer/Public/VolumeRendering.h, строка 82 · prototype

```
bool FWriteToSliceGS::ShouldCompilePermutation(const FGlobalShaderPermutationParameters & Parameters)
```

Реализация для этой записи пока не установлена.

<a id="sym-1549434"></a>

## FWriteToSliceGS::SetParameters

Source/Runtime/Renderer/Public/VolumeRendering.h, строка 84 · function

```
void FWriteToSliceGS::SetParameters(FRHIBatchedShaderParameters & BatchedParameters,int32 MinZValue)
```

Передаёт управление SetShaderValue с аргументами BatchedParameters, MinZ, MinZValue. Сам вызов записан как отдельная инструкция.

AST · строки 84–87

```
86 Вызывает SetShaderValue(BatchedParameters, MinZ, MinZValue)
```

<a id="sym-1549435"></a>

## FWriteToSliceGS::LAYOUT_FIELD

Source/Runtime/Renderer/Public/VolumeRendering.h, строка 90 · prototype

```
FWriteToSliceGS::LAYOUT_FIELD(FShaderParameter,MinZ)
```

[Одноимённые определения макроса](macros.md#macro-1508)

<a id="sym-1549436"></a>

## RasterizeToVolumeTexture

Source/Runtime/Renderer/Public/VolumeRendering.h, строка 94 · prototype

```
void RasterizeToVolumeTexture(FRHICommandList & RHICmdList,FVolumeBounds VolumeBounds)
```

Комментарий исходника

```
This function assumes the PSO had a PrimitiveType of PT_TriangleStrip
```

<a id="sym-1549437"></a>

## FVolumeRasterizeVertexBuffer::InitRHI

Source/Runtime/Renderer/Public/VolumeRendering.h, строка 100 · prototype

```
void FVolumeRasterizeVertexBuffer::InitRHI(FRHICommandListBase & RHICmdList)
```

Реализация для этой записи пока не установлена.

<a id="sym-1549438"></a>

## RewindDebugger::IterateExtensions

Source/Runtime/RewindDebuggerRuntimeInterface/Private/IRewindDebuggerRuntimeExtension.cpp, строка 11 · function

```
void RewindDebugger::IterateExtensions(TFunctionRef<void (IRewindDebuggerRuntimeExtension * Extension)> IteratorFunction)
```

AST · строки 11–22

```
14 Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
16 Объявляет — const int32 NumExtensions = ModularFeatures.GetModularFeatureImplementationCount(IRewindDebuggerRuntimeExtension::ModularFeatureName);
17 Цикл — for (int32 ExtensionIndex = 0; ExtensionIndex < NumExtensions; ++ExtensionIndex)
19   Объявляет — IRewindDebuggerRuntimeExtension* Extension = static_cast<IRewindDebuggerRuntimeExtension*>(ModularFeatures.GetModularFeatureImplementation(IRewindDebuggerRuntimeExtension::ModularFeatureName, ExtensionIndex));
20   Вызывает IteratorFunction(Extension)
```

<a id="sym-1549439"></a>

## RewindDebugger::IterateExtensions

Source/Runtime/RewindDebuggerRuntimeInterface/Public/RewindDebuggerRuntimeInterface/IRewindDebuggerRuntimeExtension.h, строка 26 · prototype

```
UE_API void RewindDebugger::IterateExtensions(TFunctionRef<void (IRewindDebuggerRuntimeExtension * Extension)> IteratorFunction)
```

[Разбор связанной реализации](symbols-1550.md#sym-1549438)

<a id="sym-1549440"></a>

## IRewindDebuggerRuntimeExtension::~IRewindDebuggerRuntimeExtension

Source/Runtime/RewindDebuggerRuntimeInterface/Public/RewindDebuggerRuntimeInterface/IRewindDebuggerRuntimeExtension.h, строка 41 · prototype

```
IRewindDebuggerRuntimeExtension::~IRewindDebuggerRuntimeExtension()
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1549441"></a>

## IRewindDebuggerRuntimeExtension::RecordingStarted

Source/Runtime/RewindDebuggerRuntimeInterface/Public/RewindDebuggerRuntimeInterface/IRewindDebuggerRuntimeExtension.h, строка 50 · function

```
void IRewindDebuggerRuntimeExtension::RecordingStarted()
```

AST · строки 50–52

```
51 Пустое тело функции.
```

<a id="sym-1549442"></a>

## IRewindDebuggerRuntimeExtension::RecordingStopped

Source/Runtime/RewindDebuggerRuntimeInterface/Public/RewindDebuggerRuntimeInterface/IRewindDebuggerRuntimeExtension.h, строка 55 · function

```
void IRewindDebuggerRuntimeExtension::RecordingStopped()
```

AST · строки 55–57

```
56 Пустое тело функции.
```

<a id="sym-1549443"></a>

## IRewindDebuggerRuntimeExtension::Clear

Source/Runtime/RewindDebuggerRuntimeInterface/Public/RewindDebuggerRuntimeInterface/IRewindDebuggerRuntimeExtension.h, строка 60 · function

```
void IRewindDebuggerRuntimeExtension::Clear()
```

AST · строки 60–62

```
61 Пустое тело функции.
```

<a id="sym-1549444"></a>

## IRewindDebuggerRuntimeExtension::RegisterMessageHandlers

Source/Runtime/RewindDebuggerRuntimeInterface/Public/RewindDebuggerRuntimeInterface/IRewindDebuggerRuntimeExtension.h, строка 70 · function

```
void IRewindDebuggerRuntimeExtension::RegisterMessageHandlers(const TSharedPtr<UE::TraceBasedDebuggers::FRemoteSessionsManager> & InRemoteSessionsManager,FMessageEndpointBuilder & InMessageEndpointBuilder)
```

AST · строки 70–72

```
71 Пустое тело функции.
```

<a id="sym-1549445"></a>

## IRewindDebuggerRuntimeExtension::RegisterMessageTypes

Source/Runtime/RewindDebuggerRuntimeInterface/Public/RewindDebuggerRuntimeInterface/IRewindDebuggerRuntimeExtension.h, строка 79 · function

```
void IRewindDebuggerRuntimeExtension::RegisterMessageTypes(const TSharedPtr<UE::TraceBasedDebuggers::FRemoteSessionsManager> & InRemoteSessionsManager,FMessageEndpoint & InMessageEndpoint)
```

AST · строки 79–81

```
80 Пустое тело функции.
```

<a id="sym-1549446"></a>

## DEFINE_STAT

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCache.cpp, строка 12 · prototype

```
DEFINE_STAT(STAT_RAC_ASyncWaitTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1549447"></a>

## FRuntimeAssetCache::FRuntimeAssetCache

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCache.cpp, строка 14 · function

```
FRuntimeAssetCache::FRuntimeAssetCache()
```

AST · строки 14–32

```
16 Объявляет — FString BucketName;
17 Объявляет — int32 BucketSize;
19 Объявляет — TArray<FString> BucketNames;
20 Вызывает GConfig->GetArray(TEXT("RuntimeAssetCache"), TEXT("BucketConfigs"), BucketNames, GEngineIni)
22 Перебор — for (FString& Bucket : BucketNames)
24   Если (FParse::Value(*Bucket, TEXT("Name="), BucketName))
26     Записывает в BucketSize значение FRuntimeAssetCacheBucket::DefaultBucketSize
27     Вызывает FParse::Value(*Bucket, TEXT("Size="), BucketSize)
28     Объявляет — FRuntimeAssetCacheBucket* BucketDesc = FRuntimeAssetCacheBackend::Get().PreLoadBucket(FName(*BucketName), BucketSize);
29     Вызывает Buckets.Add(FName(*BucketName), BucketDesc)
```

<a id="sym-1549448"></a>

## FRuntimeAssetCache::~FRuntimeAssetCache

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCache.cpp, строка 34 · function

```
FRuntimeAssetCache::~FRuntimeAssetCache()
```

AST · строки 34–42

```
36 Перебор — for (auto& Bucket : Buckets)
38   Операция — delete Bucket.Value
41 Вызывает Buckets.Empty()
```

<a id="sym-1549449"></a>

## FRuntimeAssetCache::GetCacheSize

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCache.cpp, строка 44 · function

```
int32 FRuntimeAssetCache::GetCacheSize(FName Bucket) const
```

AST · строки 44–47

```
46 Возвращает ensureAsRuntimeWarning(Buckets.Contains(Bucket)) ? Buckets[Bucket]->GetSize() : 0
```

<a id="sym-1549450"></a>

## FRuntimeAssetCache::GetAsynchronous

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCache.cpp, строка 49 · function

```
int32 FRuntimeAssetCache::GetAsynchronous(IRuntimeAssetCacheBuilder * CacheBuilder,const FOnRuntimeAssetCacheAsyncComplete & OnComplete)
```

AST · строки 49–80

```
51 Если (ensureAsRuntimeWarning(CacheBuilder != nullptr))
53   Объявляет — int32 Handle = GetNextHandle();
56   Вызывает check(Handle != 0)
59   Вызывает check(!PendingTasks.Contains(Handle))
61   Вызывает checkf(CacheBuilder->IsBuildThreadSafe(), TEXT("CacheBuilder %s Build function is not thread safe, but builder was used in asynchronous code. Use GetSynchronous instead."), CacheBuilder->GetBuilderName())
63   Объявляет — FAsyncTask<FRuntimeAssetCacheAsyncWorker>* AsyncTask = new FAsyncTask<FRuntimeAssetCacheAsyncWorker>(CacheBuilder, &Buckets, Handle, OnComplete);
66   Объявляет — FScopeLock ScopeLock(&SynchronizationObject);
67   Вызывает PendingTasks.Add(Handle, AsyncTask)
69   Вызывает AddToAsyncCompletionCounter(1)
71   Вызывает AsyncTask->StartBackgroundTask()
73   Возвращает Handle
75 Иначе
78   Возвращает 0
```

<a id="sym-1549451"></a>

## FRuntimeAssetCache::GetAsynchronous

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCache.cpp, строка 82 · function

```
int32 FRuntimeAssetCache::GetAsynchronous(IRuntimeAssetCacheBuilder * CacheBuilder)
```

AST · строки 82–85

```
84 Возвращает GetAsynchronous(CacheBuilder, FOnRuntimeAssetCacheAsyncComplete())
```

<a id="sym-1549452"></a>

## FRuntimeAssetCache::GetSynchronous

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCache.cpp, строка 87 · function

```
FVoidPtrParam FRuntimeAssetCache::GetSynchronous(IRuntimeAssetCacheBuilder * CacheBuilder)
```

AST · строки 87–100

```
89 Если (ensureAsRuntimeWarning(CacheBuilder))
91   Если (ensureMsgf(!CacheBuilder->ShouldBuildAsynchronously(), TEXT("CacheBuilder %s can be only called asynchronously."), CacheBuilder->GetBuilderName()))
93     Объявляет — FAsyncTask<FRuntimeAssetCacheAsyncWorker>* AsyncTask = new FAsyncTask<FRuntimeAssetCacheAsyncWorker>(CacheBuilder, &Buckets, -1, FOnRuntimeAssetCacheAsyncComplete());
94     Вызывает AddToAsyncCompletionCounter(1)
95     Вызывает AsyncTask->StartSynchronousTask()
96     Возвращает AsyncTask->GetTask().GetDataAndSize()
99 Возвращает FVoidPtrParam::NullPtr()
```

<a id="sym-1549453"></a>

## FRuntimeAssetCache::ClearCache

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCache.cpp, строка 102 · function

```
bool FRuntimeAssetCache::ClearCache()
```

AST · строки 102–119

```
105 Объявляет — bool bResult = FRuntimeAssetCacheBackend::Get().ClearCache();
107 Если (!bResult)
109   Возвращает bResult
113 Перебор — for (auto& Bucket : Buckets)
115   Вызывает Bucket.Value->Reset()
118 Возвращает bResult
```

<a id="sym-1549454"></a>

## FRuntimeAssetCache::ClearCache

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCache.cpp, строка 121 · function

```
bool FRuntimeAssetCache::ClearCache(FName BucketName)
```

AST · строки 121–138

```
124 Объявляет — bool bResult = FRuntimeAssetCacheBackend::Get().ClearCache(BucketName);
126 Если (!bResult)
128   Возвращает bResult
132 Перебор — for (auto& Bucket : Buckets)
134   Вызывает Bucket.Value->Reset()
137 Возвращает bResult
```

<a id="sym-1549455"></a>

## FRuntimeAssetCache::AddToAsyncCompletionCounter

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCache.cpp, строка 140 · function

```
void FRuntimeAssetCache::AddToAsyncCompletionCounter(int32 Value)
```

AST · строки 140–144

```
142 Вызывает PendingTasksCounter.Add(Value)
143 Вызывает check(PendingTasksCounter.GetValue() >= 0)
```

<a id="sym-1549456"></a>

## FRuntimeAssetCache::WaitAsynchronousCompletion

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCache.cpp, строка 146 · function

```
void FRuntimeAssetCache::WaitAsynchronousCompletion(int32 Handle)
```

AST с фрагментами · строки 146–163

```
148 Вложенное определение — STAT(double ThisTime = 0);
162 Вызывает INC_FLOAT_STAT_BY(STAT_RAC_ASyncWaitTime, (float)ThisTime)
```

<a id="sym-1549457"></a>

## FRuntimeAssetCache::GetAsynchronousResults

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCache.cpp, строка 165 · function

```
FVoidPtrParam FRuntimeAssetCache::GetAsynchronousResults(int32 Handle)
```

AST · строки 165–187

```
167 Объявляет — FAsyncTask<FRuntimeAssetCacheAsyncWorker>* AsyncTask = nullptr;
169 Объявляет — FScopeLock ScopeLock(&SynchronizationObject);
170 Вызывает PendingTasks.RemoveAndCopyValue(Handle, AsyncTask)
171 Если (ensureAsRuntimeWarning(AsyncTask))
173   Вызывает AsyncTask->GetTask().FireCompletionDelegate()
177 Если (ensureAsRuntimeWarning(AsyncTask))
179   Объявляет — FVoidPtrParam Data = AsyncTask->GetTask().GetDataAndSize();
180   Операция — delete AsyncTask
181   Возвращает Data
183 Иначе
185   Возвращает FVoidPtrParam::NullPtr()
```

<a id="sym-1549458"></a>

## FRuntimeAssetCache::PollAsynchronousCompletion

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCache.cpp, строка 189 · function

```
bool FRuntimeAssetCache::PollAsynchronousCompletion(int32 Handle)
```

AST · строки 189–198

```
191 Объявляет — FAsyncTask<FRuntimeAssetCacheAsyncWorker>* AsyncTask = nullptr;
193 Объявляет — FScopeLock ScopeLock(&SynchronizationObject);
194 Записывает в AsyncTask значение PendingTasks.FindRef(Handle)
196 Вызывает ensureAsRuntimeWarning(AsyncTask)
197 Возвращает AsyncTask ? AsyncTask->IsDone() : true
```

<a id="sym-1549459"></a>

## FRuntimeAssetCache::Tick

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCache.cpp, строка 200 · function

```
void FRuntimeAssetCache::Tick()
```

AST · строки 200–210

```
202 Объявляет — FScopeLock ScopeLock(&SynchronizationObject);
203 Перебор — for (auto Kvp : PendingTasks)
205   Если (Kvp.Value->IsDone())
207     Вызывает Kvp.Value->GetTask().FireCompletionDelegate()
```

<a id="sym-1549460"></a>

## FRuntimeAssetCache::GetSynchronous

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCache.h, строка 31 · prototype

```
FVoidPtrParam FRuntimeAssetCache::GetSynchronous(IRuntimeAssetCacheBuilder * CacheBuilder)
```

[Разбор связанной реализации](symbols-1550.md#sym-1549452)

<a id="sym-1549461"></a>

## FRuntimeAssetCache::GetAsynchronous

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCache.h, строка 32 · prototype

```
int32 FRuntimeAssetCache::GetAsynchronous(IRuntimeAssetCacheBuilder * CacheBuilder,const FOnRuntimeAssetCacheAsyncComplete & OnCompletionDelegate)
```

[Разбор связанной реализации](symbols-1550.md#sym-1549450)

<a id="sym-1549462"></a>

## FRuntimeAssetCache::GetAsynchronous

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCache.h, строка 33 · prototype

```
int32 FRuntimeAssetCache::GetAsynchronous(IRuntimeAssetCacheBuilder * CacheBuilder)
```

[Разбор связанной реализации](symbols-1550.md#sym-1549451)

<a id="sym-1549463"></a>

## FRuntimeAssetCache::GetCacheSize

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCache.h, строка 34 · prototype

```
int32 FRuntimeAssetCache::GetCacheSize(FName Bucket) const
```

[Разбор связанной реализации](symbols-1550.md#sym-1549449)

<a id="sym-1549464"></a>

## FRuntimeAssetCache::ClearCache

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCache.h, строка 35 · prototype

```
bool FRuntimeAssetCache::ClearCache()
```

[Разбор связанной реализации](symbols-1550.md#sym-1549453)

<a id="sym-1549465"></a>

## FRuntimeAssetCache::ClearCache

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCache.h, строка 36 · prototype

```
bool FRuntimeAssetCache::ClearCache(FName Bucket)
```

[Разбор связанной реализации](symbols-1550.md#sym-1549454)

<a id="sym-1549466"></a>

## FRuntimeAssetCache::WaitAsynchronousCompletion

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCache.h, строка 37 · prototype

```
void FRuntimeAssetCache::WaitAsynchronousCompletion(int32 Handle)
```

[Разбор связанной реализации](symbols-1550.md#sym-1549456)

<a id="sym-1549467"></a>

## FRuntimeAssetCache::GetAsynchronousResults

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCache.h, строка 38 · prototype

```
FVoidPtrParam FRuntimeAssetCache::GetAsynchronousResults(int32 Handle)
```

[Разбор связанной реализации](symbols-1550.md#sym-1549457)

<a id="sym-1549468"></a>

## FRuntimeAssetCache::PollAsynchronousCompletion

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCache.h, строка 39 · prototype

```
bool FRuntimeAssetCache::PollAsynchronousCompletion(int32 Handle)
```

[Разбор связанной реализации](symbols-1550.md#sym-1549458)

<a id="sym-1549469"></a>

## FRuntimeAssetCache::AddToAsyncCompletionCounter

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCache.h, строка 40 · prototype

```
void FRuntimeAssetCache::AddToAsyncCompletionCounter(int32 Addend)
```

[Разбор связанной реализации](symbols-1550.md#sym-1549455)

<a id="sym-1549470"></a>

## FRuntimeAssetCache::Tick

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCache.h, строка 41 · prototype

```
void FRuntimeAssetCache::Tick()
```

[Разбор связанной реализации](symbols-1550.md#sym-1549459)

<a id="sym-1549471"></a>

## FRuntimeAssetCache::FRuntimeAssetCache

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCache.h, строка 46 · prototype

```
FRuntimeAssetCache::FRuntimeAssetCache()
```

[Разбор связанной реализации](symbols-1550.md#sym-1549447)

Комментарий исходника

```
Constructor
```

<a id="sym-1549472"></a>

## FRuntimeAssetCache::~FRuntimeAssetCache

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCache.h, строка 49 · prototype

```
FRuntimeAssetCache::~FRuntimeAssetCache()
```

[Разбор связанной реализации](symbols-1550.md#sym-1549448)

Комментарий исходника

```
Destructor
```

<a id="sym-1549473"></a>

## FRuntimeAssetCache::GetNextHandle

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCache.h, строка 57 · function

```
int32 FRuntimeAssetCache::GetNextHandle()
```

Возвращает результат CurrentAsyncTaskHandle.Increment без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–60

```
59 Возвращает CurrentAsyncTaskHandle.Increment()
```

<a id="sym-1549474"></a>

## DEFINE_STAT

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCacheAsyncWorker.cpp, строка 12 · prototype

```
DEFINE_STAT(STAT_RAC_NumBuilds)
```

[Одноимённые определения макроса](macros.md#macro-451)

Комментарий исходника

```
Stats
```

<a id="sym-1549475"></a>

## DEFINE_STAT

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCacheAsyncWorker.cpp, строка 13 · prototype

```
DEFINE_STAT(STAT_RAC_NumCacheHits)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1549476"></a>

## DEFINE_STAT

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCacheAsyncWorker.cpp, строка 14 · prototype

```
DEFINE_STAT(STAT_RAC_NumFails)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1549477"></a>

## DEFINE_STAT

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCacheAsyncWorker.cpp, строка 15 · prototype

```
DEFINE_STAT(STAT_RAC_NumGets)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1549478"></a>

## DEFINE_STAT

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCacheAsyncWorker.cpp, строка 16 · prototype

```
DEFINE_STAT(STAT_RAC_NumPuts)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1549479"></a>

## FRuntimeAssetCacheAsyncWorker::FRuntimeAssetCacheAsyncWorker

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCacheAsyncWorker.cpp, строка 18 · function

```
FRuntimeAssetCacheAsyncWorker::FRuntimeAssetCacheAsyncWorker(IRuntimeAssetCacheBuilder * InCacheBuilder,TMap<FName,FRuntimeAssetCacheBucket * > * InBuckets,int32 InHandle,const FOnRuntimeAssetCacheAsyncComplete & InCompletionCallback)
```

AST · строки 18–27

```
22 Инициализирует — : CacheBuilder(InCacheBuilder) , Buckets(InBuckets) , CompletionCallback(InCompletionCallback) , Handle(InHandle) , bFiredCompletionDelegate(false)
27 Пустое тело функции.
```

<a id="sym-1549480"></a>

## FRuntimeAssetCacheAsyncWorker::DoWork

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCacheAsyncWorker.cpp, строка 29 · function

```
void FRuntimeAssetCacheAsyncWorker::DoWork()
```

AST с фрагментами · строки 29–157

```
31 Операция — ON_SCOPE_EXIT { /** Make sure completed work counter works properly regardless of where function is exited. */ GetRuntimeAssetCache().AddToAsyncCompletionCounter(-1); }
37 Объявляет — const TCHAR* Bucket = CacheBuilder->GetBucketConfigName();
38 Объявляет — FName BucketName = FName(Bucket);
39 Объявляет — FString CacheKey = BuildCacheKey(CacheBuilder);
40 Объявляет — FName CacheKeyName = FName(*CacheKey);
41 Записывает в DataSize значение 0
42 Записывает в bEntryRetrieved значение false
43 Если (!Buckets->Contains(BucketName))
45   Вызывает UE_LOGF(RuntimeAssetCache, Warning, "Caching asset %ls to unknown bucket %ls. Asset won't be cached.", *CacheBuilder->GetAssetUniqueName(), Bucket)
46   Записывает в Data значение nullptr
47   Завершает вызов без значения
49 Объявляет — FRuntimeAssetCacheBucket* CurrentBucket = (*Buckets)[BucketName];
50 Вызывает INC_DWORD_STAT(STAT_RAC_NumGets)
52 Объявляет — FCacheEntryMetadata* Metadata = nullptr;
54 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("RAC async get time"), STAT_RAC_AsyncGetTime, STATGROUP_RAC)
55 Записывает в Metadata значение CurrentBucket->GetMetadata(CacheKey)
58 Если (Metadata == nullptr)
60   Объявляет — FRuntimeAssetCacheBucketScopeLock Guard(*CurrentBucket);
61   Вызывает CurrentBucket->AddMetadataEntry(CacheKey, new FCacheEntryMetadata(FDateTime::MaxValue(), 0, 0, CacheKeyName), false)
63 Иначе
65   Если (Metadata->IsBuilding())
68     Записывает в Data значение nullptr
69     Завершает вызов без значения
72   Записывает в Metadata значение FRuntimeAssetCacheBackend::Get().GetCachedData(BucketName, *CacheKey, Data, DataSize)
76 Если (Metadata /* But was saved with older builder version. */ && !CacheBuilder->CachedAssetVersionIsUpToDate(Metadata->GetCachedAssetVersion()))
81   Объявляет — FRuntimeAssetCacheBucketScopeLock Guard(*CurrentBucket);
82   Вызывает FRuntimeAssetCacheBackend::Get().RemoveCacheEntry(BucketName, *CacheKey)
83   Вызывает CurrentBucket->AddToCurrentSize(-Metadata->GetCachedAssetSize())
84   Вызывает CurrentBucket->RemoveMetadataEntry(CacheKey)
85   Операция — delete Metadata
86   Записывает в Metadata значение nullptr
89 Если (Metadata)
91   Вызывает INC_DWORD_STAT(STAT_RAC_NumCacheHits)
92   Объявляет — FRuntimeAssetCacheBucketScopeLock Guard(*CurrentBucket);
93   Вызывает Metadata->SetLastAccessTime(FDateTime::Now())
94   Записывает в bEntryRetrieved значение true
95   Завершает вызов без значения
99 Вызывает INC_DWORD_STAT(STAT_RAC_NumBuilds)
100 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("RAC async build time"), STAT_RAC_AsyncBuildTime, STATGROUP_RAC)
101 Объявляет — FVoidPtrParam Results = CacheBuilder->Build();
102 Записывает в Data значение Results.Data
103 Записывает в DataSize значение Results.DataSize
106 Если (!Data)
109   Вызывает INC_DWORD_STAT(STAT_RAC_NumFails)
110   Записывает в DataSize значение 0
111   Записывает в bEntryRetrieved значение false
112   Вызывает CurrentBucket->RemoveMetadataEntry(CacheKey, true)
113   Завершает вызов без значения
116 Вызывает checkf(DataSize, TEXT("Size of asset to cache cannot be null. Asset cache key: %s"), *CacheKey)
117 Вызывает checkf(DataSize < CurrentBucket->GetSize(), TEXT("Cached asset is bigger than cache size. Increase cache size (%d) or reduce asset size(%lld). Asset cache key: %s"), CurrentBucket->GetSize(), DataSize, *CacheKey)
119 Объявляет — FRuntimeAssetCacheBucketScopeLock Lock(*CurrentBucket);
122 Объявляет — int32 SizeOfSpaceToFree = CurrentBucket->GetCurrentSize() + DataSize - CurrentBucket->GetSize();
123 Если (SizeOfSpaceToFree > 0)
126   Вызывает FreeCacheSpace(BucketName, SizeOfSpaceToFree)
130 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("RAC async put time"), STAT_RAC_PutTime, STATGROUP_RAC)
131 Объявляет — FDateTime Now = FDateTime::Now();
132 Записывает в Metadata значение CurrentBucket->GetMetadata(*CacheKey)
133 Если (Metadata)
135   Вызывает Metadata->SetLastAccessTime(Now)
136   Если (Metadata->GetCachedAssetSize() == 0)
138     Вызывает CurrentBucket->AddToCurrentSize(DataSize)
140   Вызывает Metadata->SetCachedAssetSize(DataSize)
141   Вызывает Metadata->SetCachedAssetVersion(CacheBuilder->GetAssetVersion())
142   Вызывает CurrentBucket->AddMetadataEntry(CacheKey, Metadata, false)
144 Иначе
146   Записывает в Metadata значение new FCacheEntryMetadata(Now, DataSize, CacheBuilder->GetAssetVersion(), CacheKeyName)
147   Вызывает CurrentBucket->AddMetadataEntry(CacheKey, Metadata, true)
149 Вызывает FRuntimeAssetCacheBackend::Get().PutCachedData(BucketName, *CacheKey, Data, DataSize, Metadata)
153 Вызывает Metadata->FinishBuilding()
156 Записывает в bEntryRetrieved значение true
```

<a id="sym-1549481"></a>

## FRuntimeAssetCacheAsyncWorker::GetStatId

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCacheAsyncWorker.cpp, строка 159 · function

```
TStatId FRuntimeAssetCacheAsyncWorker::GetStatId() const
```

Возвращает результат TStatId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 159–162

```
161 Возвращает TStatId()
```

<a id="sym-1549482"></a>

## FRuntimeAssetCacheAsyncWorker::FireCompletionDelegate

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCacheAsyncWorker.cpp, строка 164 · function

```
void FRuntimeAssetCacheAsyncWorker::FireCompletionDelegate()
```

AST · строки 164–172

```
166 Вызывает check(IsInGameThread())
167 Если (!FiredCompletionDelegate())
169   Записывает в bFiredCompletionDelegate значение true
170   Вызывает CompletionCallback.ExecuteIfBound(Handle, FVoidPtrParam(Data, DataSize))
```

<a id="sym-1549483"></a>

## FRuntimeAssetCacheAsyncWorker::SanitizeCacheKey

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCacheAsyncWorker.cpp, строка 174 · function

```
FString FRuntimeAssetCacheAsyncWorker::SanitizeCacheKey(const TCHAR * CacheKey)
```

AST · строки 174–213

```
176 Объявляет — FString Output;
177 Объявляет — FString Input(CacheKey);
178 Объявляет — int32 StartValid = 0;
179 Объявляет — int32 NumValid = 0;
181 Цикл — for (int32 i = 0; i < Input.Len(); i++)
183   Если (FChar::IsAlnum(Input[i]) || FChar::IsUnderscore(Input[i]))
185     Операция — NumValid++
187   Иначе
190     Обновляет Output операцией += с Input.Mid(StartValid, NumValid)
193     Записывает в StartValid значение i + 1
194     Записывает в NumValid значение 0
197     Обновляет Output операцией += с FString::Printf(TEXT("$%x"), uint32(Input[i]))
202 Если (StartValid == 0 && NumValid == Input.Len())
204   Возвращает Input
206 Иначе
206   Если (NumValid > 0)
209     Обновляет Output операцией += с Input.Mid(StartValid, NumValid)
212 Возвращает Output
```

<a id="sym-1549484"></a>

## FRuntimeAssetCacheAsyncWorker::BuildCacheKey

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCacheAsyncWorker.cpp, строка 215 · function

```
FString FRuntimeAssetCacheAsyncWorker::BuildCacheKey(const TCHAR * VersionString,const TCHAR * PluginSpecificCacheKeySuffix)
```

AST · строки 215–220

```
217 Объявляет — FString UnsanitizedCacheKey = FString(VersionString);
218 Вызывает UnsanitizedCacheKey.AppendChars(PluginSpecificCacheKeySuffix, FCString::Strlen(PluginSpecificCacheKeySuffix))
219 Возвращает SanitizeCacheKey(*UnsanitizedCacheKey)
```

<a id="sym-1549485"></a>

## FRuntimeAssetCacheAsyncWorker::BuildCacheKey

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCacheAsyncWorker.cpp, строка 222 · function

```
FString FRuntimeAssetCacheAsyncWorker::BuildCacheKey(IRuntimeAssetCacheBuilder * CacheBuilder)
```

AST · строки 222–225

```
224 Возвращает BuildCacheKey(CacheBuilder->GetBuilderName(), *CacheBuilder->GetAssetUniqueName())
```

<a id="sym-1549486"></a>

## FRuntimeAssetCacheAsyncWorker::FreeCacheSpace

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCacheAsyncWorker.cpp, строка 227 · function

```
void FRuntimeAssetCacheAsyncWorker::FreeCacheSpace(FName Bucket,int32 NumberOfBytesToFree)
```

AST · строки 227–240

```
229 Объявляет — int32 AccumulatedSize = 0;
230 Объявляет — FRuntimeAssetCacheBucket* CurrentBucket = (*Buckets)[Bucket];
231 Цикл с условием — while (AccumulatedSize <= NumberOfBytesToFree)
233   Объявляет — FCacheEntryMetadata* OldestEntry = CurrentBucket->GetOldestEntry();
234   Вызывает checkf(!OldestEntry->IsBuilding(), TEXT("Cache is trying to remove asset before it finished building. Increase cache size. Asset name: %s, cache size: %d"), *OldestEntry->GetName().ToString(), CurrentBucket->GetSize())
235   Обновляет AccumulatedSize операцией += с OldestEntry->GetCachedAssetSize()
236   Вызывает FRuntimeAssetCacheBackend::Get().RemoveCacheEntry(Bucket, *OldestEntry->GetName().ToString())
237   Вызывает (*Buckets)[Bucket]->AddToCurrentSize(-OldestEntry->GetCachedAssetSize())
238   Вызывает CurrentBucket->RemoveMetadataEntry(OldestEntry->GetName().ToString())
```

<a id="sym-1549487"></a>

## operator <<

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCacheAsyncWorker.cpp, строка 242 · function

```
FArchive & operator <<(FArchive & Ar,FCacheEntryMetadata & Metadata)
```

Границы Ctags · строки 242–259

```
244 Операция — Ar << Metadata.CachedAssetSize
245 Операция — Ar << Metadata.CachedAssetVersion
246 Объявляет — FString String;
247 Если (Ar.IsLoading())
249   Операция — Ar << String
250   Записывает в Metadata.Name значение FName(*String)
252 Иначе
252   Если (Ar.IsSaving())
254     Вызывает Metadata.Name.ToString(String)
255     Операция — Ar << String
258 Возвращает Ar
```

<a id="sym-1549488"></a>

## FRuntimeAssetCacheAsyncWorker::FRuntimeAssetCacheAsyncWorker

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCacheAsyncWorker.h, строка 35 · prototype

```
FRuntimeAssetCacheAsyncWorker::FRuntimeAssetCacheAsyncWorker(IRuntimeAssetCacheBuilder * InCacheBuilder,TMap<FName,FRuntimeAssetCacheBucket * > * InBuckets,int32 InHandle,const FOnRuntimeAssetCacheAsyncComplete & InCompletionCallback)
```

[Разбор связанной реализации](symbols-1550.md#sym-1549479)

Комментарий исходника

```
Constructor
```

<a id="sym-1549489"></a>

## FRuntimeAssetCacheAsyncWorker::DoWork

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCacheAsyncWorker.h, строка 38 · prototype

```
void FRuntimeAssetCacheAsyncWorker::DoWork()
```

[Разбор связанной реализации](symbols-1550.md#sym-1549480)

Комментарий исходника

```
Async task interface implementation.
```

<a id="sym-1549490"></a>

## FRuntimeAssetCacheAsyncWorker::GetStatId

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCacheAsyncWorker.h, строка 39 · prototype

```
TStatId FRuntimeAssetCacheAsyncWorker::GetStatId() const
```

[Разбор связанной реализации](symbols-1550.md#sym-1549481)

<a id="sym-1549491"></a>

## FRuntimeAssetCacheAsyncWorker::GetData

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCacheAsyncWorker.h, строка 43 · function

```
void * FRuntimeAssetCacheAsyncWorker::GetData()
```

AST · строки 43–46

```
45 Возвращает Data
```

<a id="sym-1549492"></a>

## FRuntimeAssetCacheAsyncWorker::GetDataSize

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCacheAsyncWorker.h, строка 49 · function

```
int64 FRuntimeAssetCacheAsyncWorker::GetDataSize()
```

AST · строки 49–52

```
51 Возвращает DataSize
```

<a id="sym-1549493"></a>

## FRuntimeAssetCacheAsyncWorker::GetDataAndSize

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCacheAsyncWorker.h, строка 55 · function

```
FVoidPtrParam FRuntimeAssetCacheAsyncWorker::GetDataAndSize()
```

Возвращает результат FVoidPtrParam с аргументами Data, DataSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает FVoidPtrParam(Data, DataSize)
```

<a id="sym-1549494"></a>

## FRuntimeAssetCacheAsyncWorker::FireCompletionDelegate

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCacheAsyncWorker.h, строка 63 · prototype

```
void FRuntimeAssetCacheAsyncWorker::FireCompletionDelegate()
```

[Разбор связанной реализации](symbols-1550.md#sym-1549482)

Комментарий исходника

```
Fires completion delegate only if it wasn't fired earlier.
```

<a id="sym-1549495"></a>

## FRuntimeAssetCacheAsyncWorker::FiredCompletionDelegate

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCacheAsyncWorker.h, строка 70 · function

```
bool FRuntimeAssetCacheAsyncWorker::FiredCompletionDelegate() const
```

AST · строки 70–73

```
72 Возвращает bFiredCompletionDelegate
```

<a id="sym-1549496"></a>

## FRuntimeAssetCacheAsyncWorker::SanitizeCacheKey

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCacheAsyncWorker.h, строка 80 · prototype

```
FString FRuntimeAssetCacheAsyncWorker::SanitizeCacheKey(const TCHAR * CacheKey)
```

[Разбор связанной реализации](symbols-1550.md#sym-1549483)

Комментарий исходника

```
Static function to make sure a cache key contains only legal characters by using an escape.
@param CacheKey Cache key to sanitize
@return Sanitized cache key
```

<a id="sym-1549497"></a>

## FRuntimeAssetCacheAsyncWorker::BuildCacheKey

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCacheAsyncWorker.h, строка 89 · prototype

```
FString FRuntimeAssetCacheAsyncWorker::BuildCacheKey(const TCHAR * VersionString,const TCHAR * PluginSpecificCacheKeySuffix)
```

[Разбор связанной реализации](symbols-1550.md#sym-1549484)

Комментарий исходника

```
Static function to build a cache key out of the plugin name, versions and plugin specific info
@param PluginName Name of the runtime asset data type
@param VersionString Version string of the runtime asset data
@param PluginSpecificCacheKeySuffix Whatever is needed to uniquely identify the specific cache entry.
@return Assembled cache key
```

<a id="sym-1549498"></a>

## FRuntimeAssetCacheAsyncWorker::BuildCacheKey

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCacheAsyncWorker.h, строка 96 · prototype

```
FString FRuntimeAssetCacheAsyncWorker::BuildCacheKey(IRuntimeAssetCacheBuilder * CacheBuilder)
```

[Разбор связанной реализации](symbols-1550.md#sym-1549485)

Комментарий исходника

```
Static function to build a cache key out of the CacheBuilder.
@param CacheBuilder Builder to create key from.
@return Assembled cache key
```

<a id="sym-1549499"></a>

## FRuntimeAssetCacheAsyncWorker::FreeCacheSpace

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCacheAsyncWorker.h, строка 103 · prototype

```
void FRuntimeAssetCacheAsyncWorker::FreeCacheSpace(FName Bucket,int32 SizeOfSpaceToFreeInBytes)
```

[Разбор связанной реализации](symbols-1550.md#sym-1549486)

Комментарий исходника

```
Removes entries from cache until given number of bytes are freed (or more).
@param Bucket Bucket to clean up.
@param SizeOfSpaceToFreeInBytes Number of bytes to free (or more).
```

<a id="sym-1549500"></a>

## URuntimeAssetCacheBPHooks::GetSynchronous

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCacheBPHooks.cpp, строка 7 · function

```
FVoidPtrParam URuntimeAssetCacheBPHooks::GetSynchronous(TScriptInterface<IRuntimeAssetCacheBuilder> CacheBuilder)
```

AST · строки 7–10

```
9 Возвращает GetRuntimeAssetCache().GetSynchronous(static_cast<IRuntimeAssetCacheBuilder*>(CacheBuilder.GetInterface()))
```

<a id="sym-1549501"></a>

## URuntimeAssetCacheBPHooks::GetAsynchronous

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCacheBPHooks.cpp, строка 12 · function

```
int32 URuntimeAssetCacheBPHooks::GetAsynchronous(TScriptInterface<IRuntimeAssetCacheBuilder> CacheBuilder,const FOnRuntimeAssetCacheAsyncComplete & CompletionDelegate)
```

AST · строки 12–15

```
14 Возвращает GetRuntimeAssetCache().GetAsynchronous(static_cast<IRuntimeAssetCacheBuilder*>(CacheBuilder.GetInterface()), CompletionDelegate)
```

<a id="sym-1549502"></a>

## URuntimeAssetCacheBPHooks::GetCacheSize

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCacheBPHooks.cpp, строка 17 · function

```
int32 URuntimeAssetCacheBPHooks::GetCacheSize(FName Bucket)
```

AST · строки 17–20

```
19 Возвращает GetRuntimeAssetCache().GetCacheSize(Bucket)
```

<a id="sym-1549503"></a>

## URuntimeAssetCacheBPHooks::ClearCache

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCacheBPHooks.cpp, строка 22 · function

```
bool URuntimeAssetCacheBPHooks::ClearCache(FName Bucket)
```

AST · строки 22–25

```
24 Возвращает GetRuntimeAssetCache().ClearCache(Bucket)
```

<a id="sym-1549504"></a>

## URuntimeAssetCacheBPHooks::WaitAsynchronousCompletion

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCacheBPHooks.cpp, строка 27 · function

```
void URuntimeAssetCacheBPHooks::WaitAsynchronousCompletion(int32 Handle)
```

AST · строки 27–30

```
29 Вызывает GetRuntimeAssetCache().WaitAsynchronousCompletion(Handle)
```

<a id="sym-1549505"></a>

## URuntimeAssetCacheBPHooks::GetAsynchronousResults

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCacheBPHooks.cpp, строка 32 · function

```
FVoidPtrParam URuntimeAssetCacheBPHooks::GetAsynchronousResults(int32 Handle)
```

AST · строки 32–35

```
34 Возвращает GetRuntimeAssetCache().GetAsynchronousResults(Handle)
```

<a id="sym-1549506"></a>

## URuntimeAssetCacheBPHooks::PollAsynchronousCompletion

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCacheBPHooks.cpp, строка 37 · function

```
bool URuntimeAssetCacheBPHooks::PollAsynchronousCompletion(int32 Handle)
```

AST · строки 37–40

```
39 Возвращает GetRuntimeAssetCache().PollAsynchronousCompletion(Handle)
```

<a id="sym-1549507"></a>

## FRuntimeAssetCacheBackend::GetCachedData

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCacheBackend.cpp, строка 8 · function

```
FCacheEntryMetadata * FRuntimeAssetCacheBackend::GetCachedData(const FName Bucket,const TCHAR * CacheKey,void * & OutData,int64 & OutDataSize)
```

AST · строки 8–27

```
10 Объявляет — FCacheEntryMetadata* Result = nullptr;
11 Объявляет — FArchive* Ar = CreateReadArchive(Bucket, CacheKey);
12 Если (!Ar)
14   Возвращает Result
17 Записывает в Result значение PreloadMetadata(Ar)
19 Объявляет — int64 TotalSize = Ar->TotalSize();
20 Объявляет — int64 CurrentPosition = Ar->Tell();
21 Записывает в OutDataSize значение TotalSize - CurrentPosition
22 Записывает в OutData значение new uint8[OutDataSize]
23 Вызывает Ar->Serialize(OutData, OutDataSize)
24 Вызывает Ar->Close()
25 Операция — delete Ar
26 Возвращает Result
```

<a id="sym-1549508"></a>

## FRuntimeAssetCacheBackend::PutCachedData

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCacheBackend.cpp, строка 29 · function

```
bool FRuntimeAssetCacheBackend::PutCachedData(const FName Bucket,const TCHAR * CacheKey,void * InData,int64 InDataSize,FCacheEntryMetadata * Metadata)
```

AST · строки 29–43

```
31 Объявляет — bool bResult = false;
32 Объявляет — FArchive* Ar = CreateWriteArchive(Bucket, CacheKey);
33 Если (!Ar)
35   Возвращает bResult
38 Операция — *Ar << *Metadata
39 Вызывает Ar->Serialize(InData, InDataSize)
40 Записывает в bResult значение Ar->Close()
41 Операция — delete Ar
42 Возвращает bResult
```

<a id="sym-1549509"></a>

## FRuntimeAssetCacheBackend::CreateBackend

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCacheBackend.cpp, строка 45 · function

```
FRuntimeAssetCacheBackend * FRuntimeAssetCacheBackend::CreateBackend()
```

AST · строки 45–48

```
47 Возвращает new FRuntimeAssetCacheFilesystemBackend()
```

<a id="sym-1549510"></a>

## FRuntimeAssetCacheBackend::PreloadMetadata

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCacheBackend.cpp, строка 50 · function

```
FCacheEntryMetadata * FRuntimeAssetCacheBackend::PreloadMetadata(FArchive * Ar)
```

AST · строки 50–55

```
52 Объявляет — FCacheEntryMetadata* Result = new FCacheEntryMetadata();
53 Операция — *Ar << *Result
54 Возвращает Result
```

<a id="sym-1549511"></a>

## FRuntimeAssetCacheBackend::Get

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCacheBackend.h, строка 27 · function

```
FRuntimeAssetCacheBackend & FRuntimeAssetCacheBackend::Get()
```

Границы Ctags · строки 27–31

```
29 Объявляет — static FRuntimeAssetCacheBackend& Backend = *CreateBackend();
30 Возвращает Backend
```

<a id="sym-1549512"></a>

## FRuntimeAssetCacheBackend::GetCachedData

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCacheBackend.h, строка 40 · prototype

```
FCacheEntryMetadata * FRuntimeAssetCacheBackend::GetCachedData(FName Bucket,const TCHAR * CacheKey,void * & OutData,int64 & OutDataSize)
```

[Разбор связанной реализации](symbols-1550.md#sym-1549507)

Комментарий исходника

```
Retrieves cached entry.
@param Bucket Bucket to query.
@param CacheKey Key of cache entry to retrieve.
@param OutData Serialized cache entry. Emptied if entry not found.
@return Metadata descriptor of cache entry on cache hit, nullptr otherwise.
```

<a id="sym-1549513"></a>

## FRuntimeAssetCacheBackend::PutCachedData

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCacheBackend.h, строка 50 · prototype

```
bool FRuntimeAssetCacheBackend::PutCachedData(FName Bucket,const TCHAR * CacheKey,void * InData,int64 InDataSize,FCacheEntryMetadata * Metadata)
```

[Разбор связанной реализации](symbols-1550.md#sym-1549508)

Комментарий исходника

```
Puts entry to cache.
@param Bucket Bucket to put entry to.
@param CacheKey Key of cache entry to retrieve.
@param InData Serialized cache entry.
@param Metadata descriptor of cache entry.
@return True if successfully put entry into cache.
```

<a id="sym-1549514"></a>

## FRuntimeAssetCacheBackend::RemoveCacheEntry

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCacheBackend.h, строка 58 · prototype

```
bool FRuntimeAssetCacheBackend::RemoveCacheEntry(FName Bucket,const TCHAR * CacheKey)
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1549515"></a>

## FRuntimeAssetCacheBackend::ClearCache

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCacheBackend.h, строка 64 · prototype

```
bool FRuntimeAssetCacheBackend::ClearCache()
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1549516"></a>

## FRuntimeAssetCacheBackend::ClearCache

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCacheBackend.h, строка 71 · prototype

```
bool FRuntimeAssetCacheBackend::ClearCache(FName Bucket)
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1549517"></a>

## FRuntimeAssetCacheBackend::PreLoadBucket

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCacheBackend.h, строка 79 · prototype

```
FRuntimeAssetCacheBucket * FRuntimeAssetCacheBackend::PreLoadBucket(FName BucketName,int32 BucketSize)
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1549518"></a>

## FRuntimeAssetCacheBackend::~FRuntimeAssetCacheBackend

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCacheBackend.h, строка 85 · function

```
FRuntimeAssetCacheBackend::~FRuntimeAssetCacheBackend()
```

AST · строки 85–85

```
85 Пустое тело функции.
```

<a id="sym-1549519"></a>

## FRuntimeAssetCacheBackend::CreateReadArchive

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCacheBackend.h, строка 93 · prototype

```
FArchive * FRuntimeAssetCacheBackend::CreateReadArchive(FName Bucket,const TCHAR * CacheKey)
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1549520"></a>

## FRuntimeAssetCacheBackend::CreateWriteArchive

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCacheBackend.h, строка 101 · prototype

```
FArchive * FRuntimeAssetCacheBackend::CreateWriteArchive(FName Bucket,const TCHAR * CacheKey)
```

Явное объявление · строки 101–101

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1549521"></a>

## FRuntimeAssetCacheBackend::PreloadMetadata

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCacheBackend.h, строка 108 · prototype

```
FCacheEntryMetadata * FRuntimeAssetCacheBackend::PreloadMetadata(FArchive * Ar)
```

[Разбор связанной реализации](symbols-1550.md#sym-1549510)

Комментарий исходника

```
Preloads metadata from archive.
@param Ar Archive to load metadata from
@return Metadata.
```

<a id="sym-1549522"></a>

## FRuntimeAssetCacheBackend::CreateBackend

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCacheBackend.h, строка 115 · prototype

```
FRuntimeAssetCacheBackend * FRuntimeAssetCacheBackend::CreateBackend()
```

[Разбор связанной реализации](symbols-1550.md#sym-1549509)

Комментарий исходника

```
Factory method to create actual backend implementation.
@return Cache backend.
```

<a id="sym-1549523"></a>

## FRuntimeAssetCacheBucket::~FRuntimeAssetCacheBucket

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCacheBucket.cpp, строка 9 · function

```
FRuntimeAssetCacheBucket::~FRuntimeAssetCacheBucket()
```

AST · строки 9–15

```
11 Перебор — for (auto& Entry : CacheMetadata)
13   Операция — delete Entry.Value
```

<a id="sym-1549524"></a>

## FRuntimeAssetCacheBucket::Reset

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCacheBucket.cpp, строка 17 · function

```
void FRuntimeAssetCacheBucket::Reset()
```

AST · строки 17–27

```
19 Объявляет — FScopeLock Lock(&MetadataCriticalSection);
20 Перебор — for (auto& Kvp : CacheMetadata)
22   Операция — delete Kvp.Value
23   Записывает в Kvp.Value значение nullptr
25 Вызывает CacheMetadata.Empty()
26 Записывает в CurrentSize значение 0
```

<a id="sym-1549525"></a>

## FRuntimeAssetCacheBucket::GetMetadata

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCacheBucket.cpp, строка 29 · function

```
FCacheEntryMetadata * FRuntimeAssetCacheBucket::GetMetadata(const FString & Key)
```

AST · строки 29–33

```
31 Объявляет — FScopeLock Lock(&MetadataCriticalSection);
32 Возвращает CacheMetadata.FindOrAdd(Key)
```

<a id="sym-1549526"></a>

## FRuntimeAssetCacheBucket::RemoveMetadataEntry

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCacheBucket.cpp, строка 35 · function

```
void FRuntimeAssetCacheBucket::RemoveMetadataEntry(const FString & Key,bool bBuildFailed)
```

AST · строки 35–46

```
37 Объявляет — FScopeLock Lock(&MetadataCriticalSection);
38 Ветка препроцессора — #if UE_BUILD_DEBUG
39   Объявляет — FCacheEntryMetadata* Entry = CacheMetadata.FindOrAdd(Key);
40   Если (Entry && !bBuildFailed)
42     Вызывает check(!Entry->IsBuilding())
45 Вызывает CacheMetadata.Remove(Key)
```

<a id="sym-1549527"></a>

## FRuntimeAssetCacheBucket::AddMetadataEntry

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCacheBucket.cpp, строка 48 · function

```
void FRuntimeAssetCacheBucket::AddMetadataEntry(const FString & Key,FCacheEntryMetadata * Value,bool bUpdateSize)
```

AST · строки 48–64

```
50 Вызывает check(Value)
51 Объявляет — FScopeLock LockMetadata(&MetadataCriticalSection);
52 Объявляет — FCacheEntryMetadata*& OldValue = CacheMetadata.FindOrAdd(Key);
53 Если (bUpdateSize)
55   Объявляет — FScopeLock LockCurrentSize(&CurrentSizeCriticalSection);
56   Если (OldValue)
59     Вызывает AddToCurrentSize(-OldValue->GetCachedAssetSize())
61   Вызывает AddToCurrentSize(Value->GetCachedAssetSize())
63 Записывает в OldValue значение Value
```

<a id="sym-1549528"></a>

## FRuntimeAssetCacheBucket::GetOldestEntry

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCacheBucket.cpp, строка 66 · function

```
FCacheEntryMetadata * FRuntimeAssetCacheBucket::GetOldestEntry()
```

AST · строки 66–81

```
68 Объявляет — FScopeLock Lock(&MetadataCriticalSection);
69 Объявляет — FDateTime OldestValue = FDateTime::MaxValue();
70 Объявляет — FCacheEntryMetadata* Result = nullptr;
71 Перебор — for (auto& Kvp : CacheMetadata)
73   Если (Kvp.Value && Kvp.Value->GetLastAccessTime() < OldestValue)
75     Записывает в OldestValue значение Kvp.Value->GetLastAccessTime()
76     Записывает в Result значение Kvp.Value
80 Возвращает Result
```

<a id="sym-1549529"></a>

## FRuntimeAssetCacheBucket::FRuntimeAssetCacheBucket

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCacheBucket.h, строка 23 · function

```
FRuntimeAssetCacheBucket::FRuntimeAssetCacheBucket()
```

AST · строки 23–26

```
24 Инициализирует — : Size(DefaultBucketSize) , CurrentSize(0)
26 Пустое тело функции.
```

<a id="sym-1549530"></a>

## FRuntimeAssetCacheBucket::FRuntimeAssetCacheBucket

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCacheBucket.h, строка 32 · function

```
FRuntimeAssetCacheBucket::FRuntimeAssetCacheBucket(int32 InSize)
```

AST · строки 32–35

```
33 Инициализирует — : Size(InSize) , CurrentSize(0)
35 Пустое тело функции.
```

<a id="sym-1549531"></a>

## FRuntimeAssetCacheBucket::~FRuntimeAssetCacheBucket

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCacheBucket.h, строка 38 · prototype

```
FRuntimeAssetCacheBucket::~FRuntimeAssetCacheBucket()
```

[Разбор связанной реализации](symbols-1550.md#sym-1549523)

Комментарий исходника

```
Destructor.
```

<a id="sym-1549532"></a>

## FRuntimeAssetCacheBucket::GetSize

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCacheBucket.h, строка 41 · function

```
int32 FRuntimeAssetCacheBucket::GetSize() const
```

AST · строки 41–44

```
43 Возвращает Size
```

<a id="sym-1549533"></a>

## FRuntimeAssetCacheBucket::Reset

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCacheBucket.h, строка 49 · prototype

```
void FRuntimeAssetCacheBucket::Reset()
```

[Разбор связанной реализации](symbols-1550.md#sym-1549524)

Комментарий исходника

```
Cleans up all metadata entries.
```

<a id="sym-1549534"></a>

## FRuntimeAssetCacheBucket::GetMetadata

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCacheBucket.h, строка 56 · prototype

```
FCacheEntryMetadata * FRuntimeAssetCacheBucket::GetMetadata(const FString & Key)
```

[Разбор связанной реализации](symbols-1550.md#sym-1549525)

Комментарий исходника

```
Gets metadata entry for given key.
@param Key Key to get metadata for.
@return Metadata for given key. Default value if Key is not found.
```

<a id="sym-1549535"></a>

## FRuntimeAssetCacheBucket::RemoveMetadataEntry

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCacheBucket.h, строка 63 · prototype

```
void FRuntimeAssetCacheBucket::RemoveMetadataEntry(const FString & Key,bool bBuildFailed=false)
```

[Разбор связанной реализации](symbols-1550.md#sym-1549526)

Комментарий исходника

```
Removes metadata entry for given key.
@param Key Key to remove metadata for.
@param bBuildFailed Indicates that building cache entry failed and some checks should be skipped.
```

<a id="sym-1549536"></a>

## FRuntimeAssetCacheBucket::AddMetadataEntry

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCacheBucket.h, строка 71 · prototype

```
void FRuntimeAssetCacheBucket::AddMetadataEntry(const FString & Key,FCacheEntryMetadata * Value,bool bUpdateSize)
```

[Разбор связанной реализации](symbols-1550.md#sym-1549527)

Комментарий исходника

```
Adds metadata entry for given key.
@param Key Key to add metadata for.
@param Value Metadata to add. If there is an entry for given key, it gets overwritten.
@param bUpdateSize If true, function will update current size of bucket. Otherwise, it's up to caller.
```

<a id="sym-1549537"></a>

## FRuntimeAssetCacheBucket::GetCurrentSize

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCacheBucket.h, строка 76 · function

```
int32 FRuntimeAssetCacheBucket::GetCurrentSize()
```

AST · строки 76–80

```
78 Объявляет — FScopeLock Lock(&CurrentSizeCriticalSection);
79 Возвращает CurrentSize
```

<a id="sym-1549538"></a>

## FRuntimeAssetCacheBucket::AddToCurrentSize

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCacheBucket.h, строка 86 · function

```
void FRuntimeAssetCacheBucket::AddToCurrentSize(int32 Value)
```

AST · строки 86–91

```
88 Объявляет — FScopeLock Lock(&CurrentSizeCriticalSection);
89 Обновляет CurrentSize операцией += с Value
90 Вызывает check(CurrentSize <= Size)
```

<a id="sym-1549539"></a>

## FRuntimeAssetCacheBucket::GetOldestEntry

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCacheBucket.h, строка 97 · prototype

```
FCacheEntryMetadata * FRuntimeAssetCacheBucket::GetOldestEntry()
```

[Разбор связанной реализации](symbols-1550.md#sym-1549528)

Комментарий исходника

```
Gets oldest metadata entry in cache.
@return Oldest metadata entry.
```

<a id="sym-1549540"></a>

## FRuntimeAssetCacheBucketScopeLock::FRuntimeAssetCacheBucketScopeLock

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCacheBucketScopeLock.h, строка 14 · function

```
FRuntimeAssetCacheBucketScopeLock::FRuntimeAssetCacheBucketScopeLock(FRuntimeAssetCacheBucket & InBucket)
```

AST · строки 14–18

```
15 Инициализирует — : Bucket(InBucket)
17 Вызывает Bucket.MetadataCriticalSection.Lock()
```

<a id="sym-1549541"></a>

## FRuntimeAssetCacheBucketScopeLock::~FRuntimeAssetCacheBucketScopeLock

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCacheBucketScopeLock.h, строка 20 · function

```
FRuntimeAssetCacheBucketScopeLock::~FRuntimeAssetCacheBucketScopeLock()
```

Передаёт управление Bucket.MetadataCriticalSection.Unlock без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 20–23

```
22 Вызывает Bucket.MetadataCriticalSection.Unlock()
```

<a id="sym-1549542"></a>

## URuntimeAssetCacheBuilder_ObjectBase::SaveNewAssetToCache

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCacheBuilders.cpp, строка 10 · function

```
void URuntimeAssetCacheBuilder_ObjectBase::SaveNewAssetToCache(UObject * NewAsset)
```

AST · строки 10–14

```
12 Вызывает SetAsset(NewAsset)
13 Вызывает GetFromCacheAsync(OnAssetCacheComplete)
```

<a id="sym-1549543"></a>

## URuntimeAssetCacheBuilder_ObjectBase::SetAsset

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCacheBuilders.cpp, строка 16 · function

```
void URuntimeAssetCacheBuilder_ObjectBase::SetAsset(UObject * NewAsset)
```

AST · строки 16–20

```
18 Записывает в Asset значение NewAsset
19 Вызывает OnSetAsset(Asset)
```

<a id="sym-1549544"></a>

## URuntimeAssetCacheBuilder_ObjectBase::Build

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCacheBuilders.cpp, строка 22 · function

```
FVoidPtrParam URuntimeAssetCacheBuilder_ObjectBase::Build()
```

AST · строки 22–39

```
27 Если (Asset)
29   Объявляет — FLargeMemoryWriter Ar(GetSerializedDataSizeEstimate(), /*bIsPersistent*/ true);
30   Вызывает SerializeAsset(Ar)
32   Объявляет — FVoidPtrParam Result(Ar.GetData(), Ar.TotalSize());
33   Вызывает Ar.ReleaseOwnership()
34   Возвращает Result
38 Возвращает FVoidPtrParam::NullPtr()
```

<a id="sym-1549545"></a>

## URuntimeAssetCacheBuilder_ObjectBase::GetFromCacheAsync

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCacheBuilders.cpp, строка 41 · function

```
void URuntimeAssetCacheBuilder_ObjectBase::GetFromCacheAsync(const FOnAssetCacheComplete & OnComplete)
```

AST · строки 41–46

```
43 Записывает в OnAssetCacheComplete значение OnComplete
44 Вызывает GetFromCacheAsyncCompleteDelegate.BindDynamic(this, &URuntimeAssetCacheBuilder_ObjectBase::GetFromCacheAsyncComplete)
45 Записывает в CacheHandle значение GetRuntimeAssetCache().GetAsynchronous(this, GetFromCacheAsyncCompleteDelegate)
```

<a id="sym-1549546"></a>

## URuntimeAssetCacheBuilder_ObjectBase::GetFromCacheAsyncComplete

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCacheBuilders.cpp, строка 48 · function

```
void URuntimeAssetCacheBuilder_ObjectBase::GetFromCacheAsyncComplete(int32 Handle,FVoidPtrParam DataPtr)
```

AST · строки 48–102

```
50 Если (Handle != CacheHandle)
53   Если (DataPtr.Data != nullptr)
55     Вызывает FMemory::Free(DataPtr.Data)
57   Завершает вызов без значения
60 Если (DataPtr.Data != nullptr)
64   Если (Asset == nullptr)
69     Вызывает OnAssetPreLoad()
71     Объявляет — FBufferReader Ar(DataPtr.Data, DataPtr.DataSize, false);
72     Вызывает SerializeAsset(Ar)
75     Вызывает OnAssetPostLoad()
81   Вызывает FMemory::Free(DataPtr.Data)
82   Записывает в CacheHandle значение 0
85   Вызывает OnAssetCacheComplete.ExecuteIfBound(this, true)
87 Иначе
91   Если (!bProcessedCacheMiss)
93     Записывает в bProcessedCacheMiss значение -1
94     Вызывает OnAssetCacheMiss()
96   Иначе
99     Вызывает OnAssetCacheComplete.ExecuteIfBound(this, false)
```

<a id="sym-1549547"></a>

## UExampleTextureCacheBuilder::OnSetAsset

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCacheBuilders.cpp, строка 104 · function

```
void UExampleTextureCacheBuilder::OnSetAsset(UObject * NewAsset)
```

AST · строки 104–107

```
106 Записывает в Texture значение Cast<UTexture2D>(NewAsset)
```

<a id="sym-1549548"></a>

## UExampleTextureCacheBuilder::OnAssetCacheMiss_Implementation

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCacheBuilders.cpp, строка 109 · function

```
void UExampleTextureCacheBuilder::OnAssetCacheMiss_Implementation()
```

AST · строки 109–117

```
113 Объявляет — UTexture2D* NewTexture = LoadObject<UTexture2D>(nullptr, *AssetName);
116 Вызывает SaveNewAssetToCache(NewTexture)
```

<a id="sym-1549549"></a>

## UExampleTextureCacheBuilder::SerializeAsset

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCacheBuilders.cpp, строка 119 · function

```
void UExampleTextureCacheBuilder::SerializeAsset(FArchive & Ar)
```

AST · строки 119–226

```
121 Если (Texture && Texture->GetPlatformData())
123   Объявляет — FTexturePlatformData* PlatformData = Texture->GetPlatformData();
124   Объявляет — UEnum* PixelFormatEnum = UTexture::GetPixelFormatEnum();
126   Операция — Ar << PlatformData->SizeX
127   Операция — Ar << PlatformData->SizeY
128   Операция — Ar << PlatformData->PackedData
129   Если (Ar.IsLoading())
131     Объявляет — FString PixelFormatString;
132     Операция — Ar << PixelFormatString
133     Записывает в PlatformData->PixelFormat значение (EPixelFormat)PixelFormatEnum->GetValueByName(*PixelFormatString)
135   Иначе
135     Если (Ar.IsSaving())
137       Объявляет — FString PixelFormatString = PixelFormatEnum->GetNameByValue(PlatformData->PixelFormat).GetPlainNameString();
138       Операция — Ar << PixelFormatString
141   Если (PlatformData->GetHasOptData())
143     Операция — Ar << PlatformData->OptData
146   Объявляет — int32 NumMips = PlatformData->Mips.Num();
147   Объявляет — int32 FirstMip = 0;
148   Объявляет — int32 LastMip = NumMips;
150   Объявляет — TArray<uint32> SavedFlags;
151   Если (Ar.IsSaving())
154     Вызывает SavedFlags.Empty(NumMips)
155     Цикл — for (int32 MipIndex = 0; MipIndex < NumMips; ++MipIndex)
157       Вызывает SavedFlags.Add(PlatformData->Mips[MipIndex].BulkData.GetBulkDataFlags())
158       Вызывает PlatformData->Mips[MipIndex].BulkData.SetBulkDataFlags(BULKDATA_ForceInlinePayload | BULKDATA_SingleUse)
162     Цикл с условием — while (FirstMip < NumMips && PlatformData->Mips[FirstMip].BulkData.GetBulkDataSize() <= 0)
164       Операция — FirstMip++
166     Цикл — for (int32 MipIndex = FirstMip + 1; MipIndex < NumMips; ++MipIndex)
168       Если (PlatformData->Mips[FirstMip].BulkData.GetBulkDataSize() <= 0)
172         Записывает в LastMip значение MipIndex
173         Выходит из ближайшего цикла или switch — break;
176     Объявляет — int32 NumMipsSaved = LastMip - FirstMip;
177     Операция — Ar << NumMipsSaved
180   Если (Ar.IsLoading())
182     Операция — Ar << NumMips
183     Записывает в LastMip значение NumMips
184     Вызывает PlatformData->Mips.Empty(NumMips)
185     Цикл — for (int32 MipIndex = 0; MipIndex < NumMips; ++MipIndex)
187       Вызывает PlatformData->Mips.Add(new FTexture2DMipMap(0, 0))
191   Объявляет — EBulkDataLockFlags LockFlags = Ar.IsSaving() ? LOCK_READ_ONLY : LOCK_READ_WRITE;
192   Цикл — for (int32 MipIndex = FirstMip; MipIndex < LastMip; ++MipIndex)
194     Объявляет — FTexture2DMipMap& Mip = PlatformData->Mips[MipIndex];
195     Объявляет — int32 SizeX = Mip.SizeX;
196     Объявляет — int32 SizeY = Mip.SizeY;
197     Операция — Ar << SizeX
198     Операция — Ar << SizeY
199     Записывает в Mip.SizeX значение SizeX
200     Записывает в Mip.SizeY значение SizeY
202     Объявляет — int32 BulkDataSizeInBytes = Mip.BulkData.GetBulkDataSize();
203     Операция — Ar << BulkDataSizeInBytes
204     Если (BulkDataSizeInBytes > 0)
206       Объявляет — void* BulkMipData = Mip.BulkData.Lock(LockFlags);
207       Если (Ar.IsLoading())
209         Объявляет — int32 ElementCount = BulkDataSizeInBytes / Mip.BulkData.GetElementSize();
210         Записывает в BulkMipData значение Mip.BulkData.Realloc(ElementCount)
212       Вызывает Ar.Serialize(BulkMipData, BulkDataSizeInBytes)
213       Вызывает Mip.BulkData.Unlock()
218   Если (Ar.IsSaving())
220     Цикл — for (int32 MipIndex = 0; MipIndex < NumMips; ++MipIndex)
222       Вызывает PlatformData->Mips[MipIndex].BulkData.SetBulkDataFlags(SavedFlags[MipIndex])
```

<a id="sym-1549550"></a>

## UExampleTextureCacheBuilder::OnAssetPreLoad

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCacheBuilders.cpp, строка 228 · function

```
void UExampleTextureCacheBuilder::OnAssetPreLoad()
```

AST · строки 228–236

```
231 Объявляет — UTexture2D* NewTexture = NewObject<UTexture2D>();
232 Вызывает NewTexture->SetPlatformData(new FTexturePlatformData())
233 Записывает в NewTexture->NeverStream значение true
235 Вызывает SetAsset(NewTexture)
```

<a id="sym-1549551"></a>

## UExampleTextureCacheBuilder::OnAssetPostLoad

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCacheBuilders.cpp, строка 238 · function

```
void UExampleTextureCacheBuilder::OnAssetPostLoad()
```

Передаёт управление Texture->UpdateResource без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 238–241

```
240 Вызывает Texture->UpdateResource()
```

<a id="sym-1549552"></a>

## UExampleTextureCacheBuilder::GetSerializedDataSizeEstimate

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCacheBuilders.cpp, строка 243 · function

```
int64 UExampleTextureCacheBuilder::GetSerializedDataSizeEstimate()
```

AST · строки 243–250

```
245 Объявляет — int64 DataSize = sizeof(FTexturePlatformData);
246 Обновляет DataSize операцией += с sizeof(FString) + (sizeof(TCHAR) * 12)
247 Обновляет DataSize операцией += с Texture->GetResourceSizeBytes(EResourceSizeMode::EstimatedTotal)
248 Обновляет DataSize операцией += с (sizeof(int32) * 3) * Texture->GetNumMips()
249 Возвращает DataSize
```

<a id="sym-1549553"></a>

## FCacheEntryMetadata::FCacheEntryMetadata

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCacheEntryMetadata.h, строка 18 · function

```
FCacheEntryMetadata::FCacheEntryMetadata(const FDateTime & InLastAccessTime,int32 InCachedAssetSize,int32 InCachedAssetVersion,FName InName)
```

AST · строки 18–27

```
22 Инициализирует — : LastAccessTime(InLastAccessTime) , CachedAssetSize(InCachedAssetSize) , CachedAssetVersion(InCachedAssetVersion) , Name(InName) , bIsBuilding(true)
27 Пустое тело функции.
```

<a id="sym-1549554"></a>

## FCacheEntryMetadata::FCacheEntryMetadata

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCacheEntryMetadata.h, строка 29 · function

```
FCacheEntryMetadata::FCacheEntryMetadata()
```

AST · строки 29–35

```
30 Инициализирует — : LastAccessTime(FDateTime::Now()) , CachedAssetSize(0) , CachedAssetVersion(0) , Name(NAME_None) , bIsBuilding(false)
35 Пустое тело функции.
```

<a id="sym-1549555"></a>

## FCacheEntryMetadata::GetCachedAssetVersion

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCacheEntryMetadata.h, строка 37 · function

```
int32 FCacheEntryMetadata::GetCachedAssetVersion() const
```

AST · строки 37–40

```
39 Возвращает CachedAssetVersion
```

<a id="sym-1549556"></a>

## FCacheEntryMetadata::SetCachedAssetVersion

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCacheEntryMetadata.h, строка 42 · function

```
void FCacheEntryMetadata::SetCachedAssetVersion(int32 Version)
```

Выполняет присваивание CachedAssetVersion из Version. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 42–45

```
44 Записывает в CachedAssetVersion значение Version
```

<a id="sym-1549557"></a>

## FCacheEntryMetadata::GetCachedAssetSize

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCacheEntryMetadata.h, строка 47 · function

```
int32 FCacheEntryMetadata::GetCachedAssetSize() const
```

AST · строки 47–50

```
49 Возвращает CachedAssetSize
```

<a id="sym-1549558"></a>

## FCacheEntryMetadata::SetCachedAssetSize

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCacheEntryMetadata.h, строка 52 · function

```
void FCacheEntryMetadata::SetCachedAssetSize(int64 Value)
```

Выполняет присваивание CachedAssetSize из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 52–55

```
54 Записывает в CachedAssetSize значение Value
```

<a id="sym-1549559"></a>

## FCacheEntryMetadata::SetLastAccessTime

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCacheEntryMetadata.h, строка 57 · function

```
void FCacheEntryMetadata::SetLastAccessTime(FDateTime Value)
```

Выполняет присваивание LastAccessTime из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 57–60

```
59 Записывает в LastAccessTime значение Value
```

<a id="sym-1549560"></a>

## FCacheEntryMetadata::GetLastAccessTime

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCacheEntryMetadata.h, строка 62 · function

```
FDateTime FCacheEntryMetadata::GetLastAccessTime() const
```

AST · строки 62–65

```
64 Возвращает LastAccessTime
```

<a id="sym-1549561"></a>

## FCacheEntryMetadata::GetName

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCacheEntryMetadata.h, строка 67 · function

```
FName FCacheEntryMetadata::GetName() const
```

AST · строки 67–70

```
69 Возвращает Name
```

<a id="sym-1549562"></a>

## FCacheEntryMetadata::IsBuilding

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCacheEntryMetadata.h, строка 72 · function

```
bool FCacheEntryMetadata::IsBuilding() const
```

AST · строки 72–75

```
74 Возвращает bIsBuilding
```

<a id="sym-1549563"></a>

## FCacheEntryMetadata::FinishBuilding

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCacheEntryMetadata.h, строка 77 · function

```
void FCacheEntryMetadata::FinishBuilding()
```

Выполняет присваивание bIsBuilding из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 77–80

```
79 Записывает в bIsBuilding значение false
```

<a id="sym-1549564"></a>

## operator <<

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCacheEntryMetadata.h, строка 92 · prototype

```
FArchive & operator <<(FArchive & Ar,FCacheEntryMetadata & Metadata)
```

[Разбор связанной реализации](symbols-1550.md#sym-1549487)

<a id="sym-1549565"></a>

## FRuntimeAssetCacheFilesystemBackend::CreateReadArchive

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCacheFilesystemBackend.cpp, строка 11 · function

```
FArchive * FRuntimeAssetCacheFilesystemBackend::CreateReadArchive(FName Bucket,const TCHAR * CacheKey)
```

AST · строки 11–15

```
13 Объявляет — FString Path = FPaths::Combine(*PathToRAC, *Bucket.ToString(), CacheKey);
14 Возвращает IFileManager::Get().CreateFileReader(*Path)
```

<a id="sym-1549566"></a>

## FRuntimeAssetCacheFilesystemBackend::CreateWriteArchive

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCacheFilesystemBackend.cpp, строка 17 · function

```
FArchive * FRuntimeAssetCacheFilesystemBackend::CreateWriteArchive(FName Bucket,const TCHAR * CacheKey)
```

AST · строки 17–21

```
19 Объявляет — FString Path = FPaths::Combine(*PathToRAC, *Bucket.ToString(), CacheKey);
20 Возвращает IFileManager::Get().CreateFileWriter(*Path)
```

<a id="sym-1549567"></a>

## FRuntimeAssetCacheFilesystemBackend::FRuntimeAssetCacheFilesystemBackend

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCacheFilesystemBackend.cpp, строка 23 · function

```
FRuntimeAssetCacheFilesystemBackend::FRuntimeAssetCacheFilesystemBackend()
```

AST · строки 23–27

```
25 Вызывает GConfig->GetString(TEXT("RuntimeAssetCache"), TEXT("PathToRAC"), PathToRAC, GEngineIni)
26 Записывает в PathToRAC значение FPaths::ProjectSavedDir() / PathToRAC
```

<a id="sym-1549568"></a>

## FRuntimeAssetCacheFilesystemBackend::RemoveCacheEntry

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCacheFilesystemBackend.cpp, строка 29 · function

```
bool FRuntimeAssetCacheFilesystemBackend::RemoveCacheEntry(const FName Bucket,const TCHAR * CacheKey)
```

AST · строки 29–33

```
31 Объявляет — FString Path = FPaths::Combine(*PathToRAC, *Bucket.ToString(), CacheKey);
32 Возвращает IFileManager::Get().Delete(*Path)
```

<a id="sym-1549569"></a>

## FRuntimeAssetCacheFilesystemBackend::ClearCache

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCacheFilesystemBackend.cpp, строка 35 · function

```
bool FRuntimeAssetCacheFilesystemBackend::ClearCache()
```

AST · строки 35–38

```
37 Возвращает IFileManager::Get().DeleteDirectory(*PathToRAC, false, true)
```

<a id="sym-1549570"></a>

## FRuntimeAssetCacheFilesystemBackend::ClearCache

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCacheFilesystemBackend.cpp, строка 40 · function

```
bool FRuntimeAssetCacheFilesystemBackend::ClearCache(FName Bucket)
```

AST · строки 40–48

```
42 Если (Bucket != NAME_None)
44   Возвращает IFileManager::Get().DeleteDirectory(*FPaths::Combine(*PathToRAC, *Bucket.ToString()), false, true)
47 Возвращает false
```

<a id="sym-1549571"></a>

## FRuntimeAssetCacheFilesystemBackend::PreLoadBucket

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCacheFilesystemBackend.cpp, строка 50 · function

```
FRuntimeAssetCacheBucket * FRuntimeAssetCacheFilesystemBackend::PreLoadBucket(FName BucketName,int32 BucketSize)
```

AST · строки 50–120

```
52 Объявляет — FString Path = FPaths::Combine(*PathToRAC, *BucketName.ToString());
53 Объявляет — FRuntimeAssetCacheBucket* Result = new FRuntimeAssetCacheBucket(BucketSize);
55 Объявляет — class FRuntimeAssetCacheFilesystemBackendDirectoryVisitor : public IPlatformFile::FDirectoryVisitor { public: FRuntimeAssetCacheFilesystemBackendDirectoryVisitor(FRuntimeAssetCacheBucket* InBucket, FName InBucketName, FRuntimeAssetCacheFilesystemBackend* InBackend) : Bucket(InBucket) , BucketName(InBucketName) , Backend(InBackend) { } virtual bool Visit(const TCHAR* FilenameOrDirectory, bool bIsDirectory) { if (bIsDirectory) { return true; } FString CacheKey = FPaths::GetBaseFilename(FilenameOrDirectory); FArchive* Ar = Backend->CreateReadArchive(BucketName, *CacheKey); FCacheEntryMetadata* Metadata = Backend->PreloadMetadata(Ar); Files.Add(TFilenameMetadataPair(*FPaths::GetBaseFilename(FilenameOrDirectory), Metadata)); delete Ar; return true; } void Finalize() { Files.Sort([](const TFilenameMetadataPair& A, const TFilenameMetadataPair& B) { return A.Get<1>()->GetLastAccessTime() > B.Get<1>()->GetLastAccessTime(); }); int32 CurrentFileIndex = 0; for (; CurrentFileIndex < Files.Num(); ++CurrentFileIndex) { FName Name = Files[CurrentFileIndex].Get<0>(); FCacheEntryMetadata* Metadata = Files[CurrentFileIndex].Get<1>(); if ((Bucket->GetCurrentSize() + Metadata->GetCachedAssetSize()) <= Bucket->GetSize()) { Bucket->AddMetadataEntry(Name.ToString(), Metadata, true); } else { // No space left. Stop adding entries to the bucket, and all the rest of the older files break; } } for (; CurrentFileIndex < Files.Num(); ++CurrentFileIndex) { FName Name = Files[CurrentFileIndex].Get<0>(); FCacheEntryMetadata* Metadata = Files[CurrentFileIndex].Get<1>(); Backend->RemoveCacheEntry(BucketName, *Name.ToString()); delete Metadata; } } private: FRuntimeAssetCacheBucket* Bucket; FName BucketName; FRuntimeAssetCacheFilesystemBackend* Backend; typedef TTuple<FName, FCacheEntryMetadata*> TFilenameMetadataPair; TArray<TFilenameMetadataPair> Files; } Visitor(Result, BucketName, this);
116 Вызывает IFileManager::Get().IterateDirectory(*Path, Visitor)
117 Вызывает Visitor.Finalize()
119 Возвращает Result
```

<a id="sym-1549572"></a>

## FRuntimeAssetCacheFilesystemBackend::PreLoadBucket::FRuntimeAssetCacheFilesystemBackendDirectoryVisitor::FRuntimeAssetCacheFilesystemBackendDirectoryVisitor

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCacheFilesystemBackend.cpp, строка 58 · function

```
FRuntimeAssetCacheFilesystemBackend::PreLoadBucket::FRuntimeAssetCacheFilesystemBackendDirectoryVisitor::FRuntimeAssetCacheFilesystemBackendDirectoryVisitor(FRuntimeAssetCacheBucket * InBucket,FName InBucketName,FRuntimeAssetCacheFilesystemBackend * InBackend)
```

AST · строки 58–62

```
59 Инициализирует — : Bucket(InBucket) , BucketName(InBucketName) , Backend(InBackend)
62 Пустое тело функции.
```

<a id="sym-1549573"></a>

## FRuntimeAssetCacheFilesystemBackend::PreLoadBucket::FRuntimeAssetCacheFilesystemBackendDirectoryVisitor::Visit

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCacheFilesystemBackend.cpp, строка 64 · function

```
bool FRuntimeAssetCacheFilesystemBackend::PreLoadBucket::FRuntimeAssetCacheFilesystemBackendDirectoryVisitor::Visit(const TCHAR * FilenameOrDirectory,bool bIsDirectory)
```

AST · строки 64–76

```
66 Если (bIsDirectory)
68   Возвращает true
70 Объявляет — FString CacheKey = FPaths::GetBaseFilename(FilenameOrDirectory);
71 Объявляет — FArchive* Ar = Backend->CreateReadArchive(BucketName, *CacheKey);
72 Объявляет — FCacheEntryMetadata* Metadata = Backend->PreloadMetadata(Ar);
73 Вызывает Files.Add(TFilenameMetadataPair(*FPaths::GetBaseFilename(FilenameOrDirectory), Metadata))
74 Операция — delete Ar
75 Возвращает true
```

<a id="sym-1549574"></a>

## FRuntimeAssetCacheFilesystemBackend::PreLoadBucket::FRuntimeAssetCacheFilesystemBackendDirectoryVisitor::Finalize

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCacheFilesystemBackend.cpp, строка 78 · function

```
void FRuntimeAssetCacheFilesystemBackend::PreLoadBucket::FRuntimeAssetCacheFilesystemBackendDirectoryVisitor::Finalize()
```

AST · строки 78–106

```
80 Вызывает Files.Sort([](const TFilenameMetadataPair& A, const TFilenameMetadataPair& B) { return A.Get<1>()->GetLastAccessTime() > B.Get<1>()->GetLastAccessTime(); })
82 Объявляет — int32 CurrentFileIndex = 0;
83 Цикл — for (; CurrentFileIndex < Files.Num(); ++CurrentFileIndex)
85   Объявляет — FName Name = Files[CurrentFileIndex].Get<0>();
86   Объявляет — FCacheEntryMetadata* Metadata = Files[CurrentFileIndex].Get<1>();
88   Если ((Bucket->GetCurrentSize() + Metadata->GetCachedAssetSize()) <= Bucket->GetSize())
90     Вызывает Bucket->AddMetadataEntry(Name.ToString(), Metadata, true)
92   Иначе
95     Выходит из ближайшего цикла или switch — break;
99 Цикл — for (; CurrentFileIndex < Files.Num(); ++CurrentFileIndex)
101   Объявляет — FName Name = Files[CurrentFileIndex].Get<0>();
102   Объявляет — FCacheEntryMetadata* Metadata = Files[CurrentFileIndex].Get<1>();
103   Вызывает Backend->RemoveCacheEntry(BucketName, *Name.ToString())
104   Операция — delete Metadata
```

<a id="sym-1549575"></a>

## FRuntimeAssetCacheFilesystemBackend::PreLoadBucket::FRuntimeAssetCacheFilesystemBackendDirectoryVisitor::Finalize::__anonb77bb29f0102

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCacheFilesystemBackend.cpp, строка 80 · function

```
FRuntimeAssetCacheFilesystemBackend::PreLoadBucket::FRuntimeAssetCacheFilesystemBackendDirectoryVisitor::Finalize::__anonb77bb29f0102(const TFilenameMetadataPair& A, const TFilenameMetadataPair& B)
```

Лямбда AST · строки 80–80

```
80 Захват лямбды — []
80 Возвращает A.Get<1>()->GetLastAccessTime() > B.Get<1>()->GetLastAccessTime()
```

<a id="sym-1549576"></a>

## FRuntimeAssetCacheFilesystemBackend::FRuntimeAssetCacheFilesystemBackend

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCacheFilesystemBackend.h, строка 19 · prototype

```
FRuntimeAssetCacheFilesystemBackend::FRuntimeAssetCacheFilesystemBackend()
```

[Разбор связанной реализации](symbols-1550.md#sym-1549567)

<a id="sym-1549577"></a>

## FRuntimeAssetCacheFilesystemBackend::RemoveCacheEntry

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCacheFilesystemBackend.h, строка 22 · prototype

```
bool FRuntimeAssetCacheFilesystemBackend::RemoveCacheEntry(FName Bucket,const TCHAR * CacheKey)
```

[Разбор связанной реализации](symbols-1550.md#sym-1549568)

Комментарий исходника

```
FRuntimeAssetCacheBackend interface implementation.
```

<a id="sym-1549578"></a>

## FRuntimeAssetCacheFilesystemBackend::ClearCache

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCacheFilesystemBackend.h, строка 23 · prototype

```
bool FRuntimeAssetCacheFilesystemBackend::ClearCache()
```

[Разбор связанной реализации](symbols-1550.md#sym-1549569)

<a id="sym-1549579"></a>

## FRuntimeAssetCacheFilesystemBackend::ClearCache

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCacheFilesystemBackend.h, строка 24 · prototype

```
bool FRuntimeAssetCacheFilesystemBackend::ClearCache(FName Bucket)
```

[Разбор связанной реализации](symbols-1550.md#sym-1549570)

<a id="sym-1549580"></a>

## FRuntimeAssetCacheFilesystemBackend::PreLoadBucket

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCacheFilesystemBackend.h, строка 25 · prototype

```
FRuntimeAssetCacheBucket * FRuntimeAssetCacheFilesystemBackend::PreLoadBucket(FName BucketName,int32 BucketSize)
```

[Разбор связанной реализации](symbols-1550.md#sym-1549571)

<a id="sym-1549581"></a>

## FRuntimeAssetCacheFilesystemBackend::CreateReadArchive

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCacheFilesystemBackend.h, строка 27 · prototype

```
FArchive * FRuntimeAssetCacheFilesystemBackend::CreateReadArchive(FName Bucket,const TCHAR * CacheKey)
```

[Разбор связанной реализации](symbols-1550.md#sym-1549565)

<a id="sym-1549582"></a>

## FRuntimeAssetCacheFilesystemBackend::CreateWriteArchive

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCacheFilesystemBackend.h, строка 28 · prototype

```
FArchive * FRuntimeAssetCacheFilesystemBackend::CreateWriteArchive(FName Bucket,const TCHAR * CacheKey)
```

[Разбор связанной реализации](symbols-1550.md#sym-1549566)

<a id="sym-1549583"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCacheModule.cpp, строка 9 · function

```
DEFINE_LOG_CATEGORY(RuntimeAssetCache)
```

Границы Ctags · строки 9–16

```
13 Объявляет — static FRuntimeAssetCacheModuleInterface& Module = FModuleManager::LoadModuleChecked<FRuntimeAssetCacheModuleInterface>("RuntimeAssetCache");
14 Объявляет — static FRuntimeAssetCacheInterface& Interface = Module.GetRuntimeAssetCache();
15 Возвращает Interface
```

<a id="sym-1549584"></a>

## FRuntimeAssetCacheModule::GetRuntimeAssetCache

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCacheModule.cpp, строка 29 · function

```
FRuntimeAssetCacheInterface & FRuntimeAssetCacheModule::GetRuntimeAssetCache()
```

Границы Ctags · строки 29–33

```
31 Объявляет — static FRuntimeAssetCache StaticRuntimeAssetCache;
32 Возвращает StaticRuntimeAssetCache
```

<a id="sym-1549585"></a>

## FRuntimeAssetCacheModule::StartupModule

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCacheModule.cpp, строка 35 · function

```
void FRuntimeAssetCacheModule::StartupModule()
```

Передаёт управление FWorldDelegates::OnWorldTickStart.AddStatic с аргументами &FRuntimeAssetCacheModule::TickRuntimeAssetCache. Сам вызов записан как отдельная инструкция.

AST · строки 35–38

```
37 Вызывает FWorldDelegates::OnWorldTickStart.AddStatic(&FRuntimeAssetCacheModule::TickRuntimeAssetCache)
```

<a id="sym-1549586"></a>

## FRuntimeAssetCacheModule::TickRuntimeAssetCache

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCacheModule.cpp, строка 40 · function

```
void FRuntimeAssetCacheModule::TickRuntimeAssetCache(UWorld * World,ELevelTick TickType,float DeltaSeconds)
```

AST · строки 40–45

```
42 Объявляет — static FRuntimeAssetCacheModuleInterface& Module = FModuleManager::LoadModuleChecked<FRuntimeAssetCacheModuleInterface>("RuntimeAssetCache");
43 Объявляет — static FRuntimeAssetCacheInterface& Interface = Module.GetRuntimeAssetCache();
44 Вызывает Interface.Tick()
```

<a id="sym-1549587"></a>

## IMPLEMENT_MODULE

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCacheModule.cpp, строка 48 · prototype

```
IMPLEMENT_MODULE(FRuntimeAssetCacheModule,RuntimeAssetCache)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1549588"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/RuntimeAssetCache/Private/RuntimeAssetCachePrivate.h, строка 13 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(RuntimeAssetCache,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

Комментарий исходника

```
Logs
```

<a id="sym-1549589"></a>

## URuntimeAssetCacheBPHooks::GetSynchronous

Source/Runtime/RuntimeAssetCache/Public/RuntimeAssetCacheBPHooks.h, строка 29 · prototype

```
FVoidPtrParam URuntimeAssetCacheBPHooks::GetSynchronous(TScriptInterface<IRuntimeAssetCacheBuilder> CacheBuilder)
```

[Разбор связанной реализации](symbols-1550.md#sym-1549500)

<a id="sym-1549590"></a>

## URuntimeAssetCacheBPHooks::GetAsynchronous

Source/Runtime/RuntimeAssetCache/Public/RuntimeAssetCacheBPHooks.h, строка 32 · prototype

```
int32 URuntimeAssetCacheBPHooks::GetAsynchronous(TScriptInterface<IRuntimeAssetCacheBuilder> CacheBuilder,const FOnRuntimeAssetCacheAsyncComplete & CompletionDelegate)
```

[Разбор связанной реализации](symbols-1550.md#sym-1549501)

<a id="sym-1549591"></a>

## URuntimeAssetCacheBPHooks::GetCacheSize

Source/Runtime/RuntimeAssetCache/Public/RuntimeAssetCacheBPHooks.h, строка 35 · prototype

```
int32 URuntimeAssetCacheBPHooks::GetCacheSize(FName Bucket)
```

[Разбор связанной реализации](symbols-1550.md#sym-1549502)

<a id="sym-1549592"></a>

## URuntimeAssetCacheBPHooks::ClearCache

Source/Runtime/RuntimeAssetCache/Public/RuntimeAssetCacheBPHooks.h, строка 38 · prototype

```
bool URuntimeAssetCacheBPHooks::ClearCache(FName Bucket)
```

[Разбор связанной реализации](symbols-1550.md#sym-1549503)

<a id="sym-1549593"></a>

## URuntimeAssetCacheBPHooks::WaitAsynchronousCompletion

Source/Runtime/RuntimeAssetCache/Public/RuntimeAssetCacheBPHooks.h, строка 41 · prototype

```
void URuntimeAssetCacheBPHooks::WaitAsynchronousCompletion(int32 Handle)
```

[Разбор связанной реализации](symbols-1550.md#sym-1549504)

<a id="sym-1549594"></a>

## URuntimeAssetCacheBPHooks::GetAsynchronousResults

Source/Runtime/RuntimeAssetCache/Public/RuntimeAssetCacheBPHooks.h, строка 44 · prototype

```
FVoidPtrParam URuntimeAssetCacheBPHooks::GetAsynchronousResults(int32 Handle)
```

[Разбор связанной реализации](symbols-1550.md#sym-1549505)

<a id="sym-1549595"></a>

## URuntimeAssetCacheBPHooks::PollAsynchronousCompletion

Source/Runtime/RuntimeAssetCache/Public/RuntimeAssetCacheBPHooks.h, строка 47 · prototype

```
bool URuntimeAssetCacheBPHooks::PollAsynchronousCompletion(int32 Handle)
```

[Разбор связанной реализации](symbols-1550.md#sym-1549506)

<a id="sym-1549596"></a>

## DECLARE_DYNAMIC_DELEGATE_TwoParams

Source/Runtime/RuntimeAssetCache/Public/RuntimeAssetCacheBuilders.h, строка 19 · prototype

```
DECLARE_DYNAMIC_DELEGATE_TwoParams(FOnAssetCacheComplete,URuntimeAssetCacheBuilder_ObjectBase *,CachedAssetBuilder,bool,Success)
```

Явное объявление · строки 19–19

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnAssetCacheComplete,URuntimeAssetCacheBuilder_ObjectBase *,CachedAssetBuilder,bool,Success). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:61  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-1549597"></a>

## URuntimeAssetCacheBuilder_ObjectBase::PostInitProperties

Source/Runtime/RuntimeAssetCache/Public/RuntimeAssetCacheBuilders.h, строка 28 · function

```
void URuntimeAssetCacheBuilder_ObjectBase::PostInitProperties()
```

AST · строки 28–33

```
30 Вызывает Super::PostInitProperties()
31 Записывает в CacheHandle значение 0
32 Записывает в bProcessedCacheMiss значение false
```

<a id="sym-1549598"></a>

## URuntimeAssetCacheBuilder_ObjectBase::GetBucketConfigName

Source/Runtime/RuntimeAssetCache/Public/RuntimeAssetCacheBuilders.h, строка 35 · function

```
const TCHAR * URuntimeAssetCacheBuilder_ObjectBase::GetBucketConfigName() const
```

Возвращает результат TEXT с аргументами "DefaultBucket". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает TEXT("DefaultBucket")
```

<a id="sym-1549599"></a>

## URuntimeAssetCacheBuilder_ObjectBase::GetBuilderName

Source/Runtime/RuntimeAssetCache/Public/RuntimeAssetCacheBuilders.h, строка 40 · function

```
const TCHAR * URuntimeAssetCacheBuilder_ObjectBase::GetBuilderName() const
```

Возвращает результат TEXT с аргументами "UObject". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает TEXT("UObject")
```

<a id="sym-1549600"></a>

## URuntimeAssetCacheBuilder_ObjectBase::GetAssetUniqueName

Source/Runtime/RuntimeAssetCache/Public/RuntimeAssetCacheBuilders.h, строка 45 · function

```
FString URuntimeAssetCacheBuilder_ObjectBase::GetAssetUniqueName() const
```

AST · строки 45–48

```
47 Возвращает AssetName
```

<a id="sym-1549601"></a>

## URuntimeAssetCacheBuilder_ObjectBase::IsBuildThreadSafe

Source/Runtime/RuntimeAssetCache/Public/RuntimeAssetCacheBuilders.h, строка 50 · function

```
bool URuntimeAssetCacheBuilder_ObjectBase::IsBuildThreadSafe() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 50–53

```
52 Возвращает true
```

<a id="sym-1549602"></a>

## URuntimeAssetCacheBuilder_ObjectBase::ShouldBuildAsynchronously

Source/Runtime/RuntimeAssetCache/Public/RuntimeAssetCacheBuilders.h, строка 55 · function

```
bool URuntimeAssetCacheBuilder_ObjectBase::ShouldBuildAsynchronously() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 55–58

```
57 Возвращает true
```

<a id="sym-1549603"></a>

## URuntimeAssetCacheBuilder_ObjectBase::GetAssetVersion

Source/Runtime/RuntimeAssetCache/Public/RuntimeAssetCacheBuilders.h, строка 60 · function

```
int32 URuntimeAssetCacheBuilder_ObjectBase::GetAssetVersion()
```

AST · строки 60–63

```
62 Возвращает AssetVersion
```

<a id="sym-1549604"></a>

## URuntimeAssetCacheBuilder_ObjectBase::SerializeAsset

Source/Runtime/RuntimeAssetCache/Public/RuntimeAssetCacheBuilders.h, строка 68 · function

```
void URuntimeAssetCacheBuilder_ObjectBase::SerializeAsset(FArchive & Ar)
```

AST · строки 68–70

```
69 Пустое тело функции.
```

<a id="sym-1549605"></a>

## URuntimeAssetCacheBuilder_ObjectBase::GetSerializedDataSizeEstimate

Source/Runtime/RuntimeAssetCache/Public/RuntimeAssetCacheBuilders.h, строка 76 · function

```
int64 URuntimeAssetCacheBuilder_ObjectBase::GetSerializedDataSizeEstimate()
```

AST · строки 76–79

```
78 Возвращает 1024
```

<a id="sym-1549606"></a>

## URuntimeAssetCacheBuilder_ObjectBase::Build

Source/Runtime/RuntimeAssetCache/Public/RuntimeAssetCacheBuilders.h, строка 81 · prototype

```
FVoidPtrParam URuntimeAssetCacheBuilder_ObjectBase::Build()
```

[Разбор связанной реализации](symbols-1550.md#sym-1549544)

<a id="sym-1549607"></a>

## URuntimeAssetCacheBuilder_ObjectBase::GetFromCacheAsync

Source/Runtime/RuntimeAssetCache/Public/RuntimeAssetCacheBuilders.h, строка 89 · prototype

```
void URuntimeAssetCacheBuilder_ObjectBase::GetFromCacheAsync(const FOnAssetCacheComplete & OnComplete)
```

[Разбор связанной реализации](symbols-1550.md#sym-1549545)

Комментарий исходника

```
Call this to get the asset named AssetName from the runtime asset cache.
If the asset does not exist on disk, then OnAssetCacheMiss will be called.
Implement OnAssetCacheMiss in order to create the asset that you want cached.
```

<a id="sym-1549608"></a>

## URuntimeAssetCacheBuilder_ObjectBase::GetFromCacheAsyncComplete

Source/Runtime/RuntimeAssetCache/Public/RuntimeAssetCacheBuilders.h, строка 92 · prototype

```
void URuntimeAssetCacheBuilder_ObjectBase::GetFromCacheAsyncComplete(int32 Handle,FVoidPtrParam DataPtr)
```

[Разбор связанной реализации](symbols-1550.md#sym-1549546)

<a id="sym-1549609"></a>

## URuntimeAssetCacheBuilder_ObjectBase::OnAssetPreLoad

Source/Runtime/RuntimeAssetCache/Public/RuntimeAssetCacheBuilders.h, строка 97 · function

```
void URuntimeAssetCacheBuilder_ObjectBase::OnAssetPreLoad()
```

AST · строки 97–97

```
97 Пустое тело функции.
```

<a id="sym-1549610"></a>

## URuntimeAssetCacheBuilder_ObjectBase::OnAssetPostLoad

Source/Runtime/RuntimeAssetCache/Public/RuntimeAssetCacheBuilders.h, строка 102 · function

```
void URuntimeAssetCacheBuilder_ObjectBase::OnAssetPostLoad()
```

AST · строки 102–102

```
102 Пустое тело функции.
```

<a id="sym-1549611"></a>

## URuntimeAssetCacheBuilder_ObjectBase::OnAssetCacheMiss

Source/Runtime/RuntimeAssetCache/Public/RuntimeAssetCacheBuilders.h, строка 110 · prototype

```
void URuntimeAssetCacheBuilder_ObjectBase::OnAssetCacheMiss()
```

Явное объявление · строки 110–110

```
110 Событие URuntimeAssetCacheBuilder_ObjectBase::OnAssetCacheMiss допускает переопределение в Blueprint. Нативная точка реализации — OnAssetCacheMiss_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-1550.md#sym-1549612)

<a id="sym-1549612"></a>

## URuntimeAssetCacheBuilder_ObjectBase::OnAssetCacheMiss_Implementation

Source/Runtime/RuntimeAssetCache/Public/RuntimeAssetCacheBuilders.h, строка 111 · function

```
void URuntimeAssetCacheBuilder_ObjectBase::OnAssetCacheMiss_Implementation()
```

Передаёт управление SaveNewAssetToCache с аргументами Asset. Сам вызов записан как отдельная инструкция.

AST · строки 111–119

```
118 Вызывает SaveNewAssetToCache(Asset)
```

<a id="sym-1549613"></a>

## URuntimeAssetCacheBuilder_ObjectBase::SaveNewAssetToCache

Source/Runtime/RuntimeAssetCache/Public/RuntimeAssetCacheBuilders.h, строка 126 · prototype

```
void URuntimeAssetCacheBuilder_ObjectBase::SaveNewAssetToCache(UObject * NewAsset)
```

[Разбор связанной реализации](symbols-1550.md#sym-1549542)

Комментарий исходника

```
Call SaveNewAssetToCache to save an asset back into the cache for next time.
This will then trigger OnAssetCacheComplete like normal, so you don't need additional code to handle it.
```

<a id="sym-1549614"></a>

## URuntimeAssetCacheBuilder_ObjectBase::SetAsset

Source/Runtime/RuntimeAssetCache/Public/RuntimeAssetCacheBuilders.h, строка 131 · prototype

```
void URuntimeAssetCacheBuilder_ObjectBase::SetAsset(UObject * NewAsset)
```

[Разбор связанной реализации](symbols-1550.md#sym-1549543)

Комментарий исходника

```
This merely sets Asset and calls OnSetAsset. Use SaveNewAssetToCache to actually cache a new asset.
```

<a id="sym-1549615"></a>

## URuntimeAssetCacheBuilder_ObjectBase::OnSetAsset

Source/Runtime/RuntimeAssetCache/Public/RuntimeAssetCacheBuilders.h, строка 139 · function

```
void URuntimeAssetCacheBuilder_ObjectBase::OnSetAsset(UObject * NewAsset)
```

AST · строки 139–143

```
140 Пустое тело функции.
```

<a id="sym-1549616"></a>

## URuntimeAssetCacheBuilder_ObjectBase::Cleanup

Source/Runtime/RuntimeAssetCache/Public/RuntimeAssetCacheBuilders.h, строка 145 · function

```
void URuntimeAssetCacheBuilder_ObjectBase::Cleanup()
```

AST · строки 145–150

```
147 Записывает в CacheHandle значение 0
148 Записывает в bProcessedCacheMiss значение false
149 Записывает в Asset значение nullptr
```

<a id="sym-1549617"></a>

## UExampleTextureCacheBuilder::OnSetAsset

Source/Runtime/RuntimeAssetCache/Public/RuntimeAssetCacheBuilders.h, строка 176 · prototype

```
void UExampleTextureCacheBuilder::OnSetAsset(UObject * NewAsset)
```

[Разбор связанной реализации](symbols-1550.md#sym-1549547)

<a id="sym-1549618"></a>

## UExampleTextureCacheBuilder::OnAssetCacheMiss_Implementation

Source/Runtime/RuntimeAssetCache/Public/RuntimeAssetCacheBuilders.h, строка 178 · prototype

```
void UExampleTextureCacheBuilder::OnAssetCacheMiss_Implementation()
```

[Разбор связанной реализации](symbols-1550.md#sym-1549548)

<a id="sym-1549619"></a>

## UExampleTextureCacheBuilder::SerializeAsset

Source/Runtime/RuntimeAssetCache/Public/RuntimeAssetCacheBuilders.h, строка 180 · prototype

```
void UExampleTextureCacheBuilder::SerializeAsset(FArchive & Ar)
```

[Разбор связанной реализации](symbols-1550.md#sym-1549549)

<a id="sym-1549620"></a>

## UExampleTextureCacheBuilder::OnAssetPreLoad

Source/Runtime/RuntimeAssetCache/Public/RuntimeAssetCacheBuilders.h, строка 182 · prototype

```
void UExampleTextureCacheBuilder::OnAssetPreLoad()
```

[Разбор связанной реализации](symbols-1550.md#sym-1549550)

<a id="sym-1549621"></a>

## UExampleTextureCacheBuilder::OnAssetPostLoad

Source/Runtime/RuntimeAssetCache/Public/RuntimeAssetCacheBuilders.h, строка 184 · prototype

```
void UExampleTextureCacheBuilder::OnAssetPostLoad()
```

[Разбор связанной реализации](symbols-1550.md#sym-1549551)

<a id="sym-1549622"></a>

## UExampleTextureCacheBuilder::GetSerializedDataSizeEstimate

Source/Runtime/RuntimeAssetCache/Public/RuntimeAssetCacheBuilders.h, строка 186 · prototype

```
int64 UExampleTextureCacheBuilder::GetSerializedDataSizeEstimate()
```

[Разбор связанной реализации](symbols-1550.md#sym-1549552)

<a id="sym-1549623"></a>

## FVoidPtrParam::FVoidPtrParam

Source/Runtime/RuntimeAssetCache/Public/RuntimeAssetCacheInterface.h, строка 26 · function

```
FVoidPtrParam::FVoidPtrParam(void * InData,int64 InDataSize)
```

AST · строки 26–29

```
27 Инициализирует — : Data(InData) , DataSize(InDataSize)
29 Пустое тело функции.
```

<a id="sym-1549624"></a>

## FVoidPtrParam::FVoidPtrParam

Source/Runtime/RuntimeAssetCache/Public/RuntimeAssetCacheInterface.h, строка 31 · function

```
FVoidPtrParam::FVoidPtrParam()
```

AST · строки 31–34

```
32 Инициализирует — : Data(nullptr) , DataSize(0)
34 Пустое тело функции.
```

<a id="sym-1549625"></a>

## FVoidPtrParam::NullPtr

Source/Runtime/RuntimeAssetCache/Public/RuntimeAssetCacheInterface.h, строка 36 · function

```
FVoidPtrParam FVoidPtrParam::NullPtr()
```

Возвращает результат FVoidPtrParam без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–39

```
38 Возвращает FVoidPtrParam()
```

<a id="sym-1549626"></a>

## FVoidPtrParam::operator !

Source/Runtime/RuntimeAssetCache/Public/RuntimeAssetCacheInterface.h, строка 41 · function

```
bool FVoidPtrParam::operator !() const
```

AST · строки 41–44

```
43 Возвращает (!Data || DataSize <= 0)
```

<a id="sym-1549627"></a>

## FVoidPtrParam::operator bool

Source/Runtime/RuntimeAssetCache/Public/RuntimeAssetCacheInterface.h, строка 46 · function

```
FVoidPtrParam::operator bool() const
```

Границы Ctags · строки 46–49

```
48 Возвращает (Data && DataSize > 0)
```

<a id="sym-1549628"></a>

## DECLARE_DYNAMIC_DELEGATE_TwoParams

Source/Runtime/RuntimeAssetCache/Public/RuntimeAssetCacheInterface.h, строка 57 · prototype

```
DECLARE_DYNAMIC_DELEGATE_TwoParams(FOnRuntimeAssetCacheAsyncComplete,int32,Handle,FVoidPtrParam,Data)
```

Явное объявление · строки 57–57

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnRuntimeAssetCacheAsyncComplete,int32,Handle,FVoidPtrParam,Data). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:61  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-1549629"></a>

## FRuntimeAssetCacheInterface::~FRuntimeAssetCacheInterface

Source/Runtime/RuntimeAssetCache/Public/RuntimeAssetCacheInterface.h, строка 69 · function

```
FRuntimeAssetCacheInterface::~FRuntimeAssetCacheInterface()
```

AST · строки 69–69

```
69 Пустое тело функции.
```

<a id="sym-1549630"></a>

## FRuntimeAssetCacheInterface::GetSynchronous

Source/Runtime/RuntimeAssetCache/Public/RuntimeAssetCacheInterface.h, строка 78 · prototype

```
FVoidPtrParam FRuntimeAssetCacheInterface::GetSynchronous(IRuntimeAssetCacheBuilder * CacheBuilder)
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1549631"></a>

## FRuntimeAssetCacheInterface::GetAsynchronous

Source/Runtime/RuntimeAssetCache/Public/RuntimeAssetCacheInterface.h, строка 86 · prototype

```
int32 FRuntimeAssetCacheInterface::GetAsynchronous(IRuntimeAssetCacheBuilder * CacheBuilder,const FOnRuntimeAssetCacheAsyncComplete & OnCompletionDelegate)
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1549632"></a>

## FRuntimeAssetCacheInterface::GetAsynchronous

Source/Runtime/RuntimeAssetCache/Public/RuntimeAssetCacheInterface.h, строка 93 · prototype

```
int32 FRuntimeAssetCacheInterface::GetAsynchronous(IRuntimeAssetCacheBuilder * CacheBuilder)
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1549633"></a>

## FRuntimeAssetCacheInterface::GetCacheSize

Source/Runtime/RuntimeAssetCache/Public/RuntimeAssetCacheInterface.h, строка 100 · prototype

```
int32 FRuntimeAssetCacheInterface::GetCacheSize(FName Bucket) const
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1549634"></a>

## FRuntimeAssetCacheInterface::ClearCache

Source/Runtime/RuntimeAssetCache/Public/RuntimeAssetCacheInterface.h, строка 106 · prototype

```
bool FRuntimeAssetCacheInterface::ClearCache()
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1549635"></a>

## FRuntimeAssetCacheInterface::ClearCache

Source/Runtime/RuntimeAssetCache/Public/RuntimeAssetCacheInterface.h, строка 113 · prototype

```
bool FRuntimeAssetCacheInterface::ClearCache(FName Bucket)
```

Явное объявление · строки 113–113

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1549636"></a>

## FRuntimeAssetCacheInterface::WaitAsynchronousCompletion

Source/Runtime/RuntimeAssetCache/Public/RuntimeAssetCacheInterface.h, строка 119 · prototype

```
void FRuntimeAssetCacheInterface::WaitAsynchronousCompletion(int32 Handle)
```

Явное объявление · строки 119–119

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1549637"></a>

## FRuntimeAssetCacheInterface::GetAsynchronousResults

Source/Runtime/RuntimeAssetCache/Public/RuntimeAssetCacheInterface.h, строка 128 · prototype

```
FVoidPtrParam FRuntimeAssetCacheInterface::GetAsynchronousResults(int32 Handle)
```

Явное объявление · строки 128–128

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1549638"></a>

## FRuntimeAssetCacheInterface::PollAsynchronousCompletion

Source/Runtime/RuntimeAssetCache/Public/RuntimeAssetCacheInterface.h, строка 135 · prototype

```
bool FRuntimeAssetCacheInterface::PollAsynchronousCompletion(int32 Handle)
```

Явное объявление · строки 135–135

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1549639"></a>

## FRuntimeAssetCacheInterface::AddToAsyncCompletionCounter

Source/Runtime/RuntimeAssetCache/Public/RuntimeAssetCacheInterface.h, строка 141 · prototype

```
void FRuntimeAssetCacheInterface::AddToAsyncCompletionCounter(int32 Addend)
```

Явное объявление · строки 141–141

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1549640"></a>

## FRuntimeAssetCacheInterface::Tick

Source/Runtime/RuntimeAssetCache/Public/RuntimeAssetCacheInterface.h, строка 146 · prototype

```
void FRuntimeAssetCacheInterface::Tick()
```

Явное объявление · строки 146–146

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1549641"></a>

## GetRuntimeAssetCache

Source/Runtime/RuntimeAssetCache/Public/RuntimeAssetCacheModule.h, строка 13 · prototype

```
FRuntimeAssetCacheInterface & GetRuntimeAssetCache()
```

Реализация для этой записи пока не установлена.

<a id="sym-1549642"></a>

## FRuntimeAssetCacheModuleInterface::GetRuntimeAssetCache

Source/Runtime/RuntimeAssetCache/Public/RuntimeAssetCacheModule.h, строка 25 · prototype

```
FRuntimeAssetCacheInterface & FRuntimeAssetCacheModuleInterface::GetRuntimeAssetCache()
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1549643"></a>

## IRuntimeAssetCacheBuilder::GetBucketConfigName

Source/Runtime/RuntimeAssetCache/Public/RuntimeAssetCachePluginInterface.h, строка 34 · prototype

```
const TCHAR * IRuntimeAssetCacheBuilder::GetBucketConfigName() const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1549644"></a>

## IRuntimeAssetCacheBuilder::GetBuilderName

Source/Runtime/RuntimeAssetCache/Public/RuntimeAssetCachePluginInterface.h, строка 40 · prototype

```
const TCHAR * IRuntimeAssetCacheBuilder::GetBuilderName() const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1549645"></a>

## IRuntimeAssetCacheBuilder::GetAssetUniqueName

Source/Runtime/RuntimeAssetCache/Public/RuntimeAssetCachePluginInterface.h, строка 46 · prototype

```
FString IRuntimeAssetCacheBuilder::GetAssetUniqueName() const
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1549646"></a>

## IRuntimeAssetCacheBuilder::Build

Source/Runtime/RuntimeAssetCache/Public/RuntimeAssetCachePluginInterface.h, строка 52 · prototype

```
FVoidPtrParam IRuntimeAssetCacheBuilder::Build()
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1549647"></a>

## IRuntimeAssetCacheBuilder::SerializeData

Source/Runtime/RuntimeAssetCache/Public/RuntimeAssetCachePluginInterface.h, строка 59 · function

```
void IRuntimeAssetCacheBuilder::SerializeData(FArchive & Ar,FVoidPtrParam InData)
```

Передаёт управление Ar.Serialize с аргументами InData.Data, InData.DataSize. Сам вызов записан как отдельная инструкция.

AST · строки 59–62

```
61 Вызывает Ar.Serialize(InData.Data, InData.DataSize)
```

<a id="sym-1549648"></a>

## IRuntimeAssetCacheBuilder::GetAssetVersion

Source/Runtime/RuntimeAssetCache/Public/RuntimeAssetCachePluginInterface.h, строка 68 · prototype

```
int32 IRuntimeAssetCacheBuilder::GetAssetVersion()
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1549649"></a>

## IRuntimeAssetCacheBuilder::CachedAssetVersionIsUpToDate

Source/Runtime/RuntimeAssetCache/Public/RuntimeAssetCachePluginInterface.h, строка 74 · function

```
bool IRuntimeAssetCacheBuilder::CachedAssetVersionIsUpToDate(int32 CachedAssetVersion)
```

AST · строки 74–77

```
76 Возвращает CachedAssetVersion >= GetAssetVersion()
```

<a id="sym-1549650"></a>

## IRuntimeAssetCacheBuilder::ShouldBuildAsynchronously

Source/Runtime/RuntimeAssetCache/Public/RuntimeAssetCachePluginInterface.h, строка 83 · function

```
bool IRuntimeAssetCacheBuilder::ShouldBuildAsynchronously() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 83–86

```
85 Возвращает false
```

<a id="sym-1549651"></a>

## IRuntimeAssetCacheBuilder::IsBuildThreadSafe

Source/Runtime/RuntimeAssetCache/Public/RuntimeAssetCachePluginInterface.h, строка 92 · prototype

```
bool IRuntimeAssetCacheBuilder::IsBuildThreadSafe() const
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1549652"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/SandboxFile/Private/IPlatformFileSandboxWrapper.cpp, строка 14 · prototype

```
DEFINE_LOG_CATEGORY(SandboxFile)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1549653"></a>

## GetCookedSandboxDir

Source/Runtime/SandboxFile/Private/IPlatformFileSandboxWrapper.cpp, строка 21 · function

```
FString GetCookedSandboxDir()
```

AST · строки 21–29

```
23 Объявляет — TStringBuilder<512> Dir;
24 Операция — Dir << *FPaths::ProjectDir()
25 Операция — Dir << "Saved/Cooked/"
26 Операция — Dir << FPlatformProperties::PlatformName()
27 Операция — Dir << "/"
28 Возвращает Dir.ToString()
```

<a id="sym-1549654"></a>

## FSandboxPlatformFile::Create

Source/Runtime/SandboxFile/Private/IPlatformFileSandboxWrapper.cpp, строка 34 · function

```
TUniquePtr<FSandboxPlatformFile> FSandboxPlatformFile::Create(bool bInEntireEngineWillUseThisSandbox)
```

AST · строки 34–37

```
36 Возвращает TUniquePtr<FSandboxPlatformFile>(new FSandboxPlatformFile(bInEntireEngineWillUseThisSandbox))
```

<a id="sym-1549655"></a>

## FSandboxPlatformFile::FSandboxPlatformFile

Source/Runtime/SandboxFile/Private/IPlatformFileSandboxWrapper.cpp, строка 39 · function

```
FSandboxPlatformFile::FSandboxPlatformFile(bool bInEntireEngineWillUseThisSandbox)
```

AST · строки 39–45

```
40 Инициализирует — : LowerLevel(nullptr) , bEntireEngineWillUseThisSandbox(bInEntireEngineWillUseThisSandbox) , bSandboxEnabled(true) , bSandboxOnly(false)
44 Пустое тело функции.
```

<a id="sym-1549656"></a>

## FSandboxPlatformFile::~FSandboxPlatformFile

Source/Runtime/SandboxFile/Private/IPlatformFileSandboxWrapper.cpp, строка 47 · function

```
FSandboxPlatformFile::~FSandboxPlatformFile()
```

AST · строки 47–49

```
48 Пустое тело функции.
```

<a id="sym-1549657"></a>

## FSandboxPlatformFile::ShouldBeUsed

Source/Runtime/SandboxFile/Private/IPlatformFileSandboxWrapper.cpp, строка 51 · function

```
bool FSandboxPlatformFile::ShouldBeUsed(IPlatformFile * Inner,const TCHAR * CmdLine) const
```

AST · строки 51–67

```
53 Объявляет — FString SandboxDir;
54 Если (FParse::Value(CmdLine, TEXT("-InjectionSandbox="), SandboxDir))
56   Возвращает true
58 Объявляет — bool bResult = FParse::Value( CmdLine, TEXT("-Sandbox="), SandboxDir );
59 Ветка препроцессора — #if PLATFORM_SUPPORTS_DEFAULT_SANDBOX && (UE_GAME || UE_SERVER)
60   Если (FPlatformProperties::RequiresCookedData() && SandboxDir.IsEmpty() && Inner == &FPlatformFileManager::Get().GetPlatformFile() && bEntireEngineWillUseThisSandbox)
62     Записывает в SandboxDir значение GetCookedSandboxDir()
63     Записывает в bResult значение FPlatformFileManager::Get().GetPlatformFile().DirectoryExists(*SandboxDir)
66 Возвращает bResult
```

<a id="sym-1549658"></a>

## FSandboxPlatformFile::Initialize

Source/Runtime/SandboxFile/Private/IPlatformFileSandboxWrapper.cpp, строка 69 · function

```
bool FSandboxPlatformFile::Initialize(IPlatformFile * Inner,const TCHAR * CmdLine)
```

AST · строки 69–193

```
71 Объявляет — FString CommandLineDirectory;
73 Если (FParse::Value(CmdLine, TEXT("-InjectionSandbox="), CommandLineDirectory))
75   Объявляет — int32 DividerLoc = CommandLineDirectory.Find(TEXT(";"));
76   Вызывает checkf(DividerLoc > 0, TEXT("The format is -InjectionSandbox=<RelativeEngineDir>;<AdditionalDir>"))
78   Записывает в InjectedSourceDirectory значение CommandLineDirectory.Mid(0, DividerLoc)
79   Записывает в InjectedTargetDirectory значение CommandLineDirectory.Mid(DividerLoc + 1)
80   Записывает в InjectedSourceDirectoryParent значение FPaths::GetPath(InjectedSourceDirectory)
81   Записывает в InjectedTargetDirectoryParent значение FPaths::GetPath(InjectedTargetDirectory)
84   Записывает в CommandLineDirectory значение InjectedTargetDirectory
86 Иначе
88   Вызывает FParse::Value( CmdLine, TEXT("-Sandbox="), CommandLineDirectory)
90 Ветка препроцессора — #if PLATFORM_SUPPORTS_DEFAULT_SANDBOX && (UE_GAME || UE_SERVER)
91   Если (CommandLineDirectory.IsEmpty() && bEntireEngineWillUseThisSandbox)
93     Записывает в CommandLineDirectory значение GetCookedSandboxDir()
94     Вызывает UE_LOGF(LogInit, Display, "No sandbox specified, assuming %ls", *CommandLineDirectory)
97     Вызывает FileExclusionWildcards.AddUnique(TEXT("*.uasset"))
98     Вызывает FileExclusionWildcards.AddUnique(TEXT("*.umap"))
102 Записывает в LowerLevel значение Inner
103 Если (LowerLevel != NULL && !CommandLineDirectory.IsEmpty())
106   Записывает в RelativeRootDirectory значение FPaths::GetRelativePathToRoot()
107   Записывает в AbsoluteRootDirectory значение FPaths::ConvertRelativePathToFull(RelativeRootDirectory)
110   Объявляет — bool bWipeSandbox = false;
111   Вызывает FPaths::NormalizeFilename(CommandLineDirectory)
112   Объявляет — int32 CommandIndex = CommandLineDirectory.Find(TEXT(":"), ESearchCase::CaseSensitive);
113   Если ( CommandIndex != INDEX_NONE )
116     Объявляет — FString DriveCheck( CommandLineDirectory.Mid(0, CommandIndex + 1) );
117     Если ( FPaths::IsDrive(DriveCheck) == false )
119       Объявляет — FString Command( CommandLineDirectory.Mid( CommandIndex + 1 ) );
120       Вызывает CommandLineDirectory.LeftInline( CommandIndex, EAllowShrinking::No)
122       Если ( Command == TEXT("wipe") )
124         Записывает в bWipeSandbox значение true
130   Объявляет — bool bSandboxIsAbsolute = false;
131   Если ( CommandLineDirectory == TEXT("User") )
134     Записывает в SandboxDirectory значение FPlatformProcess::UserDir()
135     Обновляет SandboxDirectory операцией += с TEXT("My Games/")
136     Обновляет SandboxDirectory операцией += с TEXT( "UE/" )
137     Записывает в bSandboxIsAbsolute значение true
139   Иначе
139     Если ( CommandLineDirectory == TEXT("Unique") )
141       Объявляет — const FString Path = FPaths::GetRelativePathToRoot() / TEXT("");
142       Записывает в SandboxDirectory значение FPaths::ConvertToSandboxPath( Path, *FGuid::NewGuid().ToString() )
144     Иначе
144       Если (CommandLineDirectory.StartsWith(TEXT("..")))
147         Записывает в SandboxDirectory значение CommandLineDirectory
149       Иначе
149         Если ( FPaths::IsDrive( CommandLineDirectory.Mid( 0, CommandLineDirectory.Find(TEXT("/"), ESearchCase::CaseSensitive) ) ) == false )
151           Объявляет — const FString Path = FPaths::GetRelativePathToRoot() / TEXT("");
152           Записывает в SandboxDirectory значение FPaths::ConvertToSandboxPath( Path, *CommandLineDirectory )
154         Иначе
156           Записывает в SandboxDirectory значение CommandLineDirectory
157           Записывает в bSandboxIsAbsolute значение true
160   Если ( !bSandboxIsAbsolute )
163     Вызывает FPaths::MakeStandardFilename(SandboxDirectory)
166     Записывает в SandboxDirectory значение FPaths::ConvertRelativePathToFull(SandboxDirectory)
169   Если ( bWipeSandbox )
171     Вызывает WipeSandboxFolder( *SandboxDirectory )
174   Если (SandboxDirectory.EndsWith(TEXT("/")) == false)
176     Обновляет SandboxDirectory операцией += с TEXT("/")
179   Если (bEntireEngineWillUseThisSandbox)
181     Если (InjectedTargetDirectory.Len())
183       Вызывает FCommandLine::AddToSubprocessCommandLine(*FString::Printf(TEXT("-InjectedSandbox=%s;%s"), *InjectedSourceDirectory, *InjectedTargetDirectory), ECommandLineArgumentFlags::AllContexts)
185     Иначе
187       Вызывает FCommandLine::AddToSubprocessCommandLine(*FString::Printf(TEXT("-Sandbox=%s"), *SandboxDirectory), ECommandLineArgumentFlags::AllContexts)
192 Возвращает !!LowerLevel
```

<a id="sym-1549659"></a>

## FSandboxPlatformFile::GetSandboxDirectory

Source/Runtime/SandboxFile/Private/IPlatformFileSandboxWrapper.cpp, строка 195 · function

```
const FString & FSandboxPlatformFile::GetSandboxDirectory() const
```

Границы Ctags · строки 195–198

```
197 Возвращает SandboxDirectory
```

<a id="sym-1549660"></a>

## FSandboxPlatformFile::GetAbsoluteRootDirectory

Source/Runtime/SandboxFile/Private/IPlatformFileSandboxWrapper.cpp, строка 200 · function

```
const FString & FSandboxPlatformFile::GetAbsoluteRootDirectory() const
```

Границы Ctags · строки 200–203

```
202 Возвращает AbsoluteRootDirectory
```

<a id="sym-1549661"></a>

## FSandboxPlatformFile::GetGameSandboxDirectoryName

Source/Runtime/SandboxFile/Private/IPlatformFileSandboxWrapper.cpp, строка 205 · function

```
const FString & FSandboxPlatformFile::GetGameSandboxDirectoryName()
```

Границы Ctags · строки 205–212

```
207 Если (GameSandboxDirectoryName.IsEmpty())
209   Записывает в GameSandboxDirectoryName значение FString::Printf(TEXT("%s/"), FApp::GetProjectName())
211 Возвращает GameSandboxDirectoryName
```

<a id="sym-1549662"></a>

## FSandboxPlatformFile::ConvertToSandboxPath

Source/Runtime/SandboxFile/Private/IPlatformFileSandboxWrapper.cpp, строка 214 · function

```
FString FSandboxPlatformFile::ConvertToSandboxPath(const TCHAR * Filename) const
```

AST с фрагментами · строки 214–299

```
217 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("FSandboxPlatformFile::ConvertToSandboxPath"), STAT_SandboxPlatformFile_ConvertToSandboxPath, STATGROUP_LoadTimeVerbose)
220 Объявляет — FString SandboxPath = Filename;
221 Вызывает FPaths::MakeStandardFilename(SandboxPath)
223 Если ((bSandboxEnabled == true) && (SandboxDirectory.Len() > 0))
225   Если (InjectedTargetDirectory.Len())
228     Если (SandboxPath.StartsWith(InjectedSourceDirectory))
231       Объявляет — FString NewPath = InjectedTargetDirectory + SandboxPath.Mid(InjectedSourceDirectory.Len());
232       Вызывает UE_LOGF(LogInit, Verbose, "Injected %ls -->  %ls", *SandboxPath, *NewPath)
236       Возвращает NewPath
240     Возвращает Filename
245   Объявляет — FString FullSandboxPath = FPaths::ConvertRelativePathToFull(SandboxPath);
246   Объявляет — FString FullGameDir, FullSandboxedGameDir;
247   Ветка препроцессора — #if IS_PROGRAM
248     Если (FPaths::IsProjectFilePathSet())
250       Записывает в FullGameDir значение FPaths::ConvertRelativePathToFull(FPaths::GetPath(FPaths::GetProjectFilePath()) + TEXT("/"))
251       Записывает в FullSandboxedGameDir значение FPaths::Combine(*SandboxDirectory, *FPaths::GetBaseFilename(FPaths::GetProjectFilePath()))
253     Фрагмент с неоднозначным синтаксисом — else
256   Записывает в FullGameDir значение FPaths::ConvertRelativePathToFull(FPaths::ProjectDir())
257   Записывает в FullSandboxedGameDir значение FPaths::Combine(*SandboxDirectory, FApp::GetProjectName())
259   Если (FullSandboxPath.StartsWith(FullSandboxedGameDir))
261     Возвращает SandboxPath
263   Иначе
263     Если (FullSandboxPath.StartsWith(FullGameDir))
265       Ветка препроцессора — #if IS_PROGRAM
266         Записывает в SandboxPath значение FPaths::Combine(*SandboxDirectory, *FPaths::GetBaseFilename(FPaths::GetProjectFilePath()), *FullSandboxPath + FullGameDir.Len())
267         Ветка препроцессора — #else
268           Записывает в SandboxPath значение FPaths::Combine(*SandboxDirectory, FApp::GetProjectName(), *FullSandboxPath + FullGameDir.Len())
271     Иначе
271       Если (FullSandboxPath.StartsWith(*AbsoluteRootDirectory))
273         Записывает в SandboxPath значение FPaths::Combine(*SandboxDirectory, *FullSandboxPath + AbsoluteRootDirectory.Len())
275       Иначе
277         Объявляет — int32 SeparatorIndex = SandboxPath.Find(TEXT("/"), ESearchCase::CaseSensitive);
278         Объявляет — int32 SeparatorIndex2 = SandboxPath.Find(TEXT("\\"), ESearchCase::CaseSensitive);
279         Если (SeparatorIndex < 0 || (SeparatorIndex2 >= 0 && SeparatorIndex2 < SeparatorIndex))
281           Записывает в SeparatorIndex значение SeparatorIndex2
283         Объявляет — FString DrivePath = SandboxPath;
284         Если (SeparatorIndex != INDEX_NONE)
286           Записывает в DrivePath значение SandboxPath.Mid( 0, SeparatorIndex )
288         Если ( FPaths::IsDrive( DrivePath ) == false )
290           Объявляет — FString Dir = FPlatformProcess::BaseDir();
291           Вызывает FPaths::MakeStandardFilename(Dir)
292           Записывает в SandboxPath значение Dir / SandboxPath
293           Записывает в SandboxPath значение SandboxPath.Replace( *RelativeRootDirectory, *SandboxDirectory, ESearchCase::IgnoreCase )
298 Возвращает SandboxPath
```

<a id="sym-1549663"></a>

## FSandboxPlatformFile::ConvertFromSandboxPath

Source/Runtime/SandboxFile/Private/IPlatformFileSandboxWrapper.cpp, строка 301 · function

```
FString FSandboxPlatformFile::ConvertFromSandboxPath(const TCHAR * Filename) const
```

AST · строки 301–324

```
303 Объявляет — FString FullSandboxPath = FPaths::ConvertRelativePathToFull(Filename);
305 Объявляет — FString SandboxGameDirectory = FPaths::Combine(*SandboxDirectory, FApp::GetProjectName());
306 Объявляет — FString SandboxRootDirectory = SandboxDirectory;
308 Объявляет — FString OriginalPath;
310 Если (FullSandboxPath.StartsWith(SandboxGameDirectory))
312   Записывает в OriginalPath значение FullSandboxPath.Replace(*SandboxGameDirectory, *FPaths::ProjectDir())
314 Иначе
314   Если (FullSandboxPath.StartsWith(SandboxRootDirectory))
316     Записывает в OriginalPath значение FullSandboxPath.Replace(*SandboxRootDirectory, *FPaths::RootDir())
319 Вызывает OriginalPath.ReplaceInline(TEXT("//"), TEXT("/"))
321 Объявляет — FString FullOriginalPath = FPaths::ConvertRelativePathToFull(OriginalPath);
323 Возвращает FullOriginalPath
```

<a id="sym-1549664"></a>

## FSandboxPlatformFile::WipeSandboxFolder

Source/Runtime/SandboxFile/Private/IPlatformFileSandboxWrapper.cpp, строка 326 · function

```
bool FSandboxPlatformFile::WipeSandboxFolder(const TCHAR * AbsolutePath)
```

Возвращает результат DeleteDirectory с аргументами  AbsolutePath, true . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 326–329

```
328 Возвращает DeleteDirectory( AbsolutePath, true )
```

<a id="sym-1549665"></a>

## FSandboxPlatformFile::DeleteDirectory

Source/Runtime/SandboxFile/Private/IPlatformFileSandboxWrapper.cpp, строка 331 · function

```
bool FSandboxPlatformFile::DeleteDirectory(const TCHAR * Path,bool Tree)
```

AST · строки 331–375

```
333 Если ( Tree )
336   Объявляет — bool Result = true;
338   Объявляет — FString Spec = FString( Path ) / TEXT( "*" );
339   Объявляет — TArray<FString> List;
340   Вызывает FindFiles( List, *Spec, true, false )
341   Цикл — for( int32 FileIndex = 0; FileIndex < List.Num(); FileIndex++ )
343     Объявляет — FString Filename( FString( Path ) / List[ FileIndex ] );
345     Если ( LowerLevel->FileExists( *Filename ) )
347       Вызывает LowerLevel->SetReadOnly( *Filename, false )
348       Если ( !LowerLevel->DeleteFile( *Filename ) )
350         Записывает в Result значение false
353     Иначе
355       Записывает в Result значение false
359   Вызывает List.Empty()
360   Вызывает FindFiles( List, *Spec, false, true )
361   Цикл — for( int32 DirectoryIndex = 0; DirectoryIndex < List.Num(); DirectoryIndex++ )
363     Если ( !DeleteDirectory( *( FString( Path ) / List[ DirectoryIndex ] ), true ) )
365       Записывает в Result значение false
369   Возвращает DeleteDirectory( Path, false ) && Result
371 Иначе
373   Возвращает LowerLevel->DeleteDirectory( Path ) || ( !LowerLevel->DirectoryExists( Path ) )
```

<a id="sym-1549666"></a>

## FSandboxPlatformFile::FindFiles

Source/Runtime/SandboxFile/Private/IPlatformFileSandboxWrapper.cpp, строка 377 · function

```
void FSandboxPlatformFile::FindFiles(TArray<FString> & Result,const TCHAR * InFilename,bool Files,bool Directories)
```

AST · строки 377–406

```
379 Операция — class FFileMatch : public IPlatformFile::FDirectoryVisitor { public: TArray<FString>& Result; FString WildCard; bool bFiles; bool bDirectories; FFileMatch( TArray<FString>& InResult, const FString& InWildCard, bool bInFiles, bool bInDirectories ) : Result( InResult ) , WildCard( InWildCard ) , bFiles( bInFiles ) , bDirectories( bInDirectories ) { } virtual bool Visit( const TCHAR* FilenameOrDirectory, bool bIsDirectory ) { if( ( bIsDirectory && bDirectories ) || ( !bIsDirectory && bFiles && FString( FilenameOrDirectory ).MatchesWildcard( WildCard ) ) ) { Result.Add( FPaths::GetCleanFilename( FilenameOrDirectory ) ); } return true; } }
404 Объявляет — FFileMatch FileMatch( Result, FPaths::GetCleanFilename(InFilename), Files, Directories );
405 Вызывает LowerLevel->IterateDirectory( *FPaths::GetPath(InFilename), FileMatch )
```

<a id="sym-1549667"></a>

## FSandboxPlatformFile::FindFiles::FFileMatch::FFileMatch

Source/Runtime/SandboxFile/Private/IPlatformFileSandboxWrapper.cpp, строка 386 · function

```
FSandboxPlatformFile::FindFiles::FFileMatch::FFileMatch(TArray<FString> & InResult,const FString & InWildCard,bool bInFiles,bool bInDirectories)
```

AST · строки 386–392

```
387 Инициализирует — : Result( InResult ) , WildCard( InWildCard ) , bFiles( bInFiles ) , bDirectories( bInDirectories )
391 Пустое тело функции.
```

<a id="sym-1549668"></a>

## FSandboxPlatformFile::FindFiles::FFileMatch::Visit

Source/Runtime/SandboxFile/Private/IPlatformFileSandboxWrapper.cpp, строка 393 · function

```
bool FSandboxPlatformFile::FindFiles::FFileMatch::Visit(const TCHAR * FilenameOrDirectory,bool bIsDirectory)
```

AST · строки 393–401

```
395 Если ( ( bIsDirectory && bDirectories ) || ( !bIsDirectory && bFiles && FString( FilenameOrDirectory ).MatchesWildcard( WildCard ) ) )
398   Вызывает Result.Add( FPaths::GetCleanFilename( FilenameOrDirectory ) )
400 Возвращает true
```

<a id="sym-1549669"></a>

## FSandboxPlatformFile::ConvertToAbsolutePathForExternalAppForRead

Source/Runtime/SandboxFile/Private/IPlatformFileSandboxWrapper.cpp, строка 408 · function

```
FString FSandboxPlatformFile::ConvertToAbsolutePathForExternalAppForRead(const TCHAR * Filename)
```

AST · строки 408–419

```
410 Объявляет — FString SandboxPath( *ConvertToSandboxPath( Filename ) );
411 Если ( LowerLevel->FileExists( *SandboxPath ) || !OkForInnerAccess(Filename))
413   Возвращает SandboxPath
415 Иначе
417   Возвращает FPaths::ConvertRelativePathToFull(Filename)
```

<a id="sym-1549670"></a>

## FSandboxPlatformFile::ConvertToAbsolutePathForExternalAppForWrite

Source/Runtime/SandboxFile/Private/IPlatformFileSandboxWrapper.cpp, строка 421 · function

```
FString FSandboxPlatformFile::ConvertToAbsolutePathForExternalAppForWrite(const TCHAR * Filename)
```

AST · строки 421–424

```
423 Возвращает FPaths::ConvertRelativePathToFull(ConvertToSandboxPath(Filename))
```

<a id="sym-1549671"></a>

## FSandboxPlatformFile::GetAbsolutePathToGameDirectory

Source/Runtime/SandboxFile/Private/IPlatformFileSandboxWrapper.cpp, строка 426 · function

```
const FString & FSandboxPlatformFile::GetAbsolutePathToGameDirectory()
```

Границы Ctags · строки 426–434

```
428 Если (AbsolutePathToGameDirectory.IsEmpty())
431   Записывает в AbsolutePathToGameDirectory значение FPaths::GetPath(GetAbsoluteGameDirectory())
433 Возвращает AbsolutePathToGameDirectory
```

<a id="sym-1549672"></a>

## FSandboxPlatformFile::GetAbsoluteGameDirectory

Source/Runtime/SandboxFile/Private/IPlatformFileSandboxWrapper.cpp, строка 436 · function

```
const FString & FSandboxPlatformFile::GetAbsoluteGameDirectory()
```

Границы Ctags · строки 436–447

```
438 Если (AbsoluteGameDirectory.IsEmpty())
440   Записывает в AbsoluteGameDirectory значение FPaths::ProjectDir()
441   Вызывает UE_CLOGF(AbsoluteGameDirectory.IsEmpty(), SandboxFile, Fatal, "SandboxFileWrapper tried to access project path before it was set.")
442   Записывает в AbsoluteGameDirectory значение FPaths::ConvertRelativePathToFull(AbsoluteGameDirectory)
444   Записывает в AbsoluteGameDirectory значение FPaths::GetPath(AbsoluteGameDirectory)
446 Возвращает AbsoluteGameDirectory
```

<a id="sym-1549673"></a>

## FSandboxPlatformFile::OkForInnerAccess

Source/Runtime/SandboxFile/Private/IPlatformFileSandboxWrapper.cpp, строка 450 · function

```
bool FSandboxPlatformFile::OkForInnerAccess(const TCHAR * InFilenameOrDirectoryName,bool bIsDirectory) const
```

AST · строки 450–478

```
452 Если (DirectoryExclusionWildcards.Num() || FileExclusionWildcards.Num())
454   Объявляет — FString FilenameOrDirectoryName(InFilenameOrDirectoryName);
455   Вызывает FPaths::MakeStandardFilename(FilenameOrDirectoryName)
456   Если (bIsDirectory)
458     Цикл — for (int32 Index = 0; Index < DirectoryExclusionWildcards.Num(); Index++)
460       Если (FilenameOrDirectoryName.MatchesWildcard(DirectoryExclusionWildcards[Index]))
462         Возвращает false
466   Иначе
468     Цикл — for (int32 Index = 0; Index < FileExclusionWildcards.Num(); Index++)
470       Если (FilenameOrDirectoryName.MatchesWildcard(FileExclusionWildcards[Index]))
472         Возвращает false
477 Возвращает !bSandboxOnly
```

<a id="sym-1549674"></a>

## FSandboxPlatformFile::SetSandboxEnabled

Source/Runtime/SandboxFile/Private/IPlatformFileSandboxWrapper.cpp, строка 480 · function

```
void FSandboxPlatformFile::SetSandboxEnabled(bool bInEnabled)
```

Выполняет присваивание bSandboxEnabled из bInEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 480–483

```
482 Записывает в bSandboxEnabled значение bInEnabled
```

<a id="sym-1549675"></a>

## FSandboxPlatformFile::IsSandboxEnabled

Source/Runtime/SandboxFile/Private/IPlatformFileSandboxWrapper.cpp, строка 485 · function

```
bool FSandboxPlatformFile::IsSandboxEnabled() const
```

AST · строки 485–488

```
487 Возвращает bSandboxEnabled
```

<a id="sym-1549676"></a>

## FSandboxPlatformFile::GetLowerLevel

Source/Runtime/SandboxFile/Private/IPlatformFileSandboxWrapper.cpp, строка 490 · function

```
IPlatformFile * FSandboxPlatformFile::GetLowerLevel()
```

AST · строки 490–493

```
492 Возвращает LowerLevel
```

<a id="sym-1549677"></a>

## FSandboxPlatformFile::SetLowerLevel

Source/Runtime/SandboxFile/Private/IPlatformFileSandboxWrapper.cpp, строка 495 · function

```
void FSandboxPlatformFile::SetLowerLevel(IPlatformFile * NewLowerLevel)
```

Выполняет присваивание LowerLevel из NewLowerLevel. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 495–498

```
497 Записывает в LowerLevel значение NewLowerLevel
```

<a id="sym-1549678"></a>

## FSandboxPlatformFile::GetName

Source/Runtime/SandboxFile/Private/IPlatformFileSandboxWrapper.cpp, строка 500 · function

```
const TCHAR * FSandboxPlatformFile::GetName() const
```

Возвращает результат FSandboxPlatformFile::GetTypeName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 500–503

```
502 Возвращает FSandboxPlatformFile::GetTypeName()
```

<a id="sym-1549679"></a>

## FSandboxPlatformFile::AddExclusion

Source/Runtime/SandboxFile/Private/IPlatformFileSandboxWrapper.cpp, строка 505 · function

```
void FSandboxPlatformFile::AddExclusion(const TCHAR * Wildcard,bool bIsDirectory)
```

AST · строки 505–515

```
507 Если (bIsDirectory)
509   Вызывает DirectoryExclusionWildcards.AddUnique(FString(Wildcard))
511 Иначе
513   Вызывает FileExclusionWildcards.AddUnique(FString(Wildcard))
```

<a id="sym-1549680"></a>

## FSandboxPlatformFile::RemoveExclusion

Source/Runtime/SandboxFile/Private/IPlatformFileSandboxWrapper.cpp, строка 517 · function

```
void FSandboxPlatformFile::RemoveExclusion(const TCHAR * Wildcard,bool bIsDirectory)
```

AST · строки 517–527

```
519 Если (bIsDirectory)
521   Вызывает DirectoryExclusionWildcards.Remove(FString(Wildcard))
523 Иначе
525   Вызывает FileExclusionWildcards.Remove(FString(Wildcard))
```

<a id="sym-1549681"></a>

## FSandboxPlatformFile::SetSandboxOnly

Source/Runtime/SandboxFile/Private/IPlatformFileSandboxWrapper.cpp, строка 529 · function

```
void FSandboxPlatformFile::SetSandboxOnly(bool bInSandboxOnly)
```

Выполняет присваивание bSandboxOnly из bInSandboxOnly. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 529–532

```
531 Записывает в bSandboxOnly значение bInSandboxOnly
```

<a id="sym-1549682"></a>

## FSandboxPlatformFile::FileExists

Source/Runtime/SandboxFile/Private/IPlatformFileSandboxWrapper.cpp, строка 536 · function

```
bool FSandboxPlatformFile::FileExists(const TCHAR * Filename)
```

AST · строки 536–545

```
539 Объявляет — bool Result = LowerLevel->FileExists(*ConvertToSandboxPath(Filename));
540 Если (Result == false && OkForInnerAccess(Filename))
542   Записывает в Result значение LowerLevel->FileExists(Filename)
544 Возвращает Result
```

<a id="sym-1549683"></a>

## FSandboxPlatformFile::FileSize

Source/Runtime/SandboxFile/Private/IPlatformFileSandboxWrapper.cpp, строка 547 · function

```
int64 FSandboxPlatformFile::FileSize(const TCHAR * Filename)
```

AST · строки 547–556

```
550 Объявляет — int64 Result = LowerLevel->FileSize(*ConvertToSandboxPath(Filename));
551 Если (Result < 0 && OkForInnerAccess(Filename))
553   Записывает в Result значение LowerLevel->FileSize(Filename)
555 Возвращает Result
```

<a id="sym-1549684"></a>

## FSandboxPlatformFile::DeleteFile

Source/Runtime/SandboxFile/Private/IPlatformFileSandboxWrapper.cpp, строка 558 · function

```
bool FSandboxPlatformFile::DeleteFile(const TCHAR * Filename)
```

AST · строки 558–569

```
562 Объявляет — bool Result = true;
563 Объявляет — FString SandboxFilename(*ConvertToSandboxPath(Filename));
564 Если (LowerLevel->FileExists(*SandboxFilename))
566   Записывает в Result значение LowerLevel->DeleteFile(*ConvertToSandboxPath(Filename))
568 Возвращает Result
```

<a id="sym-1549685"></a>

## FSandboxPlatformFile::IsReadOnly

Source/Runtime/SandboxFile/Private/IPlatformFileSandboxWrapper.cpp, строка 571 · function

```
bool FSandboxPlatformFile::IsReadOnly(const TCHAR * Filename)
```

AST · строки 571–588

```
575 Объявляет — bool Result = false;
576 Объявляет — FString SandboxFilename(*ConvertToSandboxPath(Filename));
577 Если (LowerLevel->FileExists(*SandboxFilename))
580   Записывает в Result значение LowerLevel->IsReadOnly(*SandboxFilename)
587 Возвращает Result
```

<a id="sym-1549686"></a>

## FSandboxPlatformFile::MoveFile

Source/Runtime/SandboxFile/Private/IPlatformFileSandboxWrapper.cpp, строка 590 · function

```
bool FSandboxPlatformFile::MoveFile(const TCHAR * To,const TCHAR * From)
```

AST · строки 590–600

```
593 Объявляет — bool Result = false;
594 Объявляет — FString SandboxFilename(*ConvertToSandboxPath(From));
595 Если (LowerLevel->FileExists(*SandboxFilename) || LowerLevel->DirectoryExists(*SandboxFilename))
597   Записывает в Result значение LowerLevel->MoveFile(*ConvertToSandboxPath(To), *SandboxFilename)
599 Возвращает Result
```

<a id="sym-1549687"></a>

## FSandboxPlatformFile::SetReadOnly

Source/Runtime/SandboxFile/Private/IPlatformFileSandboxWrapper.cpp, строка 602 · function

```
bool FSandboxPlatformFile::SetReadOnly(const TCHAR * Filename,bool bNewReadOnlyValue)
```

AST · строки 602–611

```
604 Объявляет — bool Result = false;
605 Объявляет — FString UserFilename(*ConvertToSandboxPath(Filename));
606 Если (LowerLevel->FileExists(*UserFilename))
608   Записывает в Result значение LowerLevel->SetReadOnly(*UserFilename, bNewReadOnlyValue)
610 Возвращает Result
```

<a id="sym-1549688"></a>

## FSandboxPlatformFile::GetTimeStamp

Source/Runtime/SandboxFile/Private/IPlatformFileSandboxWrapper.cpp, строка 613 · function

```
FDateTime FSandboxPlatformFile::GetTimeStamp(const TCHAR * Filename)
```

AST · строки 613–623

```
615 Объявляет — FDateTime Result = FDateTime::MinValue();
616 Объявляет — FString UserFilename(*ConvertToSandboxPath(Filename));
617 Записывает в Result значение LowerLevel->GetTimeStamp(*UserFilename)
618 Если ((Result == FDateTime::MinValue()) && OkForInnerAccess(Filename))
620   Записывает в Result значение LowerLevel->GetTimeStamp(Filename)
622 Возвращает Result
```

<a id="sym-1549689"></a>

## FSandboxPlatformFile::SetTimeStamp

Source/Runtime/SandboxFile/Private/IPlatformFileSandboxWrapper.cpp, строка 625 · function

```
void FSandboxPlatformFile::SetTimeStamp(const TCHAR * Filename,FDateTime DateTime)
```

AST · строки 625–636

```
627 Объявляет — FString UserFilename(*ConvertToSandboxPath(Filename));
628 Если (LowerLevel->FileExists(*UserFilename))
630   Вызывает LowerLevel->SetTimeStamp(*UserFilename, DateTime)
632 Иначе
632   Если (OkForInnerAccess(Filename))
634     Вызывает LowerLevel->SetTimeStamp(Filename, DateTime)
```

<a id="sym-1549690"></a>

## FSandboxPlatformFile::GetAccessTimeStamp

Source/Runtime/SandboxFile/Private/IPlatformFileSandboxWrapper.cpp, строка 638 · function

```
FDateTime FSandboxPlatformFile::GetAccessTimeStamp(const TCHAR * Filename)
```

AST · строки 638–651

```
640 Объявляет — FDateTime Result = FDateTime::MinValue();
641 Объявляет — FString UserFilename(*ConvertToSandboxPath(Filename));
642 Если (LowerLevel->FileExists(*UserFilename))
644   Записывает в Result значение LowerLevel->GetAccessTimeStamp(*UserFilename)
646 Иначе
646   Если (OkForInnerAccess(Filename))
648     Записывает в Result значение LowerLevel->GetAccessTimeStamp(Filename)
650 Возвращает Result
```

<a id="sym-1549691"></a>

## FSandboxPlatformFile::GetFilenameOnDisk

Source/Runtime/SandboxFile/Private/IPlatformFileSandboxWrapper.cpp, строка 653 · function

```
FString FSandboxPlatformFile::GetFilenameOnDisk(const TCHAR * Filename)
```

AST · строки 653–666

```
655 Объявляет — FString Result;
656 Объявляет — FString UserFilename(*ConvertToSandboxPath(Filename));
657 Если (LowerLevel->FileExists(*UserFilename))
659   Записывает в Result значение LowerLevel->GetFilenameOnDisk(*UserFilename)
661 Иначе
661   Если (OkForInnerAccess(Filename))
663     Записывает в Result значение LowerLevel->GetFilenameOnDisk(Filename)
665 Возвращает Result
```

<a id="sym-1549692"></a>

## FSandboxPlatformFile::OpenRead

Source/Runtime/SandboxFile/Private/IPlatformFileSandboxWrapper.cpp, строка 668 · function

```
IFileHandle * FSandboxPlatformFile::OpenRead(const TCHAR * Filename,bool bAllowWrite)
```

AST · строки 668–676

```
670 Объявляет — IFileHandle* Result = LowerLevel->OpenRead(*ConvertToSandboxPath(Filename), bAllowWrite);
671 Если (!Result && OkForInnerAccess(Filename))
673   Записывает в Result значение LowerLevel->OpenRead(Filename)
675 Возвращает Result
```

<a id="sym-1549693"></a>

## FSandboxPlatformFile::OpenWrite

Source/Runtime/SandboxFile/Private/IPlatformFileSandboxWrapper.cpp, строка 678 · function

```
IFileHandle * FSandboxPlatformFile::OpenWrite(const TCHAR * Filename,bool bAppend,bool bAllowRead)
```

AST · строки 678–682

```
681 Возвращает LowerLevel->OpenWrite(*ConvertToSandboxPath(Filename), bAppend, bAllowRead)
```

<a id="sym-1549694"></a>

## FSandboxPlatformFile::DirectoryExists

Source/Runtime/SandboxFile/Private/IPlatformFileSandboxWrapper.cpp, строка 684 · function

```
bool FSandboxPlatformFile::DirectoryExists(const TCHAR * Directory)
```

AST · строки 684–692

```
686 Объявляет — bool Result = LowerLevel->DirectoryExists(*ConvertToSandboxPath(Directory));
687 Если (Result == false && OkForInnerAccess(Directory, true))
689   Записывает в Result значение LowerLevel->DirectoryExists(Directory)
691 Возвращает Result
```

<a id="sym-1549695"></a>

## FSandboxPlatformFile::CreateDirectory

Source/Runtime/SandboxFile/Private/IPlatformFileSandboxWrapper.cpp, строка 694 · function

```
bool FSandboxPlatformFile::CreateDirectory(const TCHAR * Directory)
```

AST · строки 694–698

```
697 Возвращает LowerLevel->CreateDirectory(*ConvertToSandboxPath(Directory))
```

<a id="sym-1549696"></a>

## FSandboxPlatformFile::DeleteDirectory

Source/Runtime/SandboxFile/Private/IPlatformFileSandboxWrapper.cpp, строка 700 · function

```
bool FSandboxPlatformFile::DeleteDirectory(const TCHAR * Directory)
```

AST · строки 700–704

```
703 Возвращает LowerLevel->DeleteDirectory(*ConvertToSandboxPath(Directory))
```

<a id="sym-1549697"></a>

## FSandboxPlatformFile::GetStatData

Source/Runtime/SandboxFile/Private/IPlatformFileSandboxWrapper.cpp, строка 706 · function

```
FFileStatData FSandboxPlatformFile::GetStatData(const TCHAR * FilenameOrDirectory)
```

AST · строки 706–714

```
708 Объявляет — FFileStatData Result = LowerLevel->GetStatData(*ConvertToSandboxPath(FilenameOrDirectory));
709 Если (!Result.bIsValid && (OkForInnerAccess(FilenameOrDirectory, false) && OkForInnerAccess(FilenameOrDirectory, true)))
711   Записывает в Result значение LowerLevel->GetStatData(FilenameOrDirectory)
713 Возвращает Result
```

<a id="sym-1549698"></a>

## FSandboxVisitor::FSandboxVisitor

Source/Runtime/SandboxFile/Private/IPlatformFileSandboxWrapper.cpp, строка 725 · function

```
FSandboxVisitor::FSandboxVisitor(FDirectoryVisitor & InVisitor,FSandboxPlatformFile & InSandboxFile,bool bInIsRecursive)
```

AST · строки 725–730

```
726 Инициализирует — : Visitor(InVisitor) , SandboxFile(InSandboxFile) , bIsRecursive(bInIsRecursive)
729 Пустое тело функции.
```

<a id="sym-1549699"></a>

## FSandboxVisitor::Visit

Source/Runtime/SandboxFile/Private/IPlatformFileSandboxWrapper.cpp, строка 731 · function

```
bool FSandboxVisitor::Visit(const TCHAR * FilenameOrDirectory,bool bIsDirectory)
```

AST · строки 731–812

```
733 Объявляет — bool CanVisit = true;
734 Объявляет — FString LocalFilename(FilenameOrDirectory);
736 Объявляет — bool bHasTranslated = false;
737 Если (SandboxFile.InjectedTargetDirectory.Len())
743   Объявляет — FString NormalizedFilename(LocalFilename);
744   Вызывает FPaths::MakeStandardFilename(NormalizedFilename)
746   Если (NormalizedFilename == SandboxFile.InjectedSourceDirectoryParent)
749     Записывает в bKeepIterating значение bKeepIterating && Visitor.CallShouldVisitAndVisit(*SandboxFile.InjectedSourceDirectory, true)
750     Если (!bKeepIterating)
752       Возвращает false
756     Если (bIsRecursive)
758       Вызывает SandboxFile.LowerLevel->IterateDirectoryRecursively(*SandboxFile.InjectedTargetDirectory, *this)
759       Если (!bKeepIterating)
761         Возвращает false
766   Если (LocalFilename.StartsWith(SandboxFile.InjectedTargetDirectory))
768     Записывает в LocalFilename значение SandboxFile.InjectedSourceDirectory + LocalFilename.Mid(SandboxFile.InjectedTargetDirectory.Len())
769     Записывает в bHasTranslated значение true
774 Если (!bHasTranslated)
776   Если (FCString::Strnicmp(*LocalFilename, *SandboxFile.GetSandboxDirectory(), SandboxFile.GetSandboxDirectory().Len()) == 0)
780     Вызывает VisitedSandboxFiles.Add(*LocalFilename)
783     Вызывает LocalFilename.MidInline(SandboxFile.GetSandboxDirectory().Len(), MAX_int32, EAllowShrinking::No)
784     Если (LocalFilename.StartsWith(TEXT("Engine/")) || (FCString::Stricmp(*LocalFilename, TEXT("Engine")) == 0))
786       Записывает в LocalFilename значение SandboxFile.GetAbsoluteRootDirectory() / LocalFilename
788     Иначе
790       Вызывает LocalFilename.MidInline(SandboxFile.GetGameSandboxDirectoryName().Len(), MAX_int32, EAllowShrinking::No)
791       Записывает в LocalFilename значение SandboxFile.GetAbsoluteGameDirectory() / LocalFilename
794   Иначе
797     Записывает в CanVisit значение !VisitedSandboxFiles.Contains(SandboxFile.ConvertToSandboxPath(*LocalFilename)) && SandboxFile.OkForInnerAccess(*LocalFilename, bIsDirectory)
802 Если (CanVisit)
804   Записывает в bKeepIterating значение bKeepIterating && Visitor.CallShouldVisitAndVisit(*LocalFilename, bIsDirectory)
805   Если (!bKeepIterating)
807     Возвращает false
811 Возвращает true
```

<a id="sym-1549700"></a>

## FSandboxPlatformFile::IterateDirectory

Source/Runtime/SandboxFile/Private/IPlatformFileSandboxWrapper.cpp, строка 815 · function

```
bool FSandboxPlatformFile::IterateDirectory(const TCHAR * Directory,IPlatformFile::FDirectoryVisitor & Visitor)
```

AST · строки 815–826

```
817 Объявляет — FSandboxVisitor SandboxVisitor(Visitor, *this, false);
818 Объявляет — FString SandboxDir = ConvertToSandboxPath(Directory);
819 Объявляет — bool Result = LowerLevel->IterateDirectory(*SandboxDir, SandboxVisitor);
821 Если (SandboxVisitor.bKeepIterating && (SandboxDir != Directory))
823   Записывает в Result значение LowerLevel->IterateDirectory(Directory, SandboxVisitor) || Result
825 Возвращает Result && SandboxVisitor.bKeepIterating
```

<a id="sym-1549701"></a>

## FSandboxPlatformFile::IterateDirectoryRecursively

Source/Runtime/SandboxFile/Private/IPlatformFileSandboxWrapper.cpp, строка 828 · function

```
bool FSandboxPlatformFile::IterateDirectoryRecursively(const TCHAR * Directory,IPlatformFile::FDirectoryVisitor & Visitor)
```

AST · строки 828–839

```
830 Объявляет — FSandboxVisitor SandboxVisitor(Visitor, *this, true);
831 Объявляет — FString SandboxDir = ConvertToSandboxPath(Directory);
832 Объявляет — bool Result = LowerLevel->IterateDirectoryRecursively(*SandboxDir, SandboxVisitor);
834 Если (SandboxVisitor.bKeepIterating && (SandboxDir != Directory))
836   Записывает в Result значение LowerLevel->IterateDirectoryRecursively(Directory, SandboxVisitor) || Result
838 Возвращает Result && SandboxVisitor.bKeepIterating
```

<a id="sym-1549702"></a>

## FSandboxStatVisitor::FSandboxStatVisitor

Source/Runtime/SandboxFile/Private/IPlatformFileSandboxWrapper.cpp, строка 850 · function

```
FSandboxStatVisitor::FSandboxStatVisitor(FDirectoryStatVisitor & InVisitor,FSandboxPlatformFile & InSandboxFile,bool bInIsRecursive)
```

AST · строки 850–855

```
851 Инициализирует — : Visitor(InVisitor) , SandboxFile(InSandboxFile) , bIsRecursive(bInIsRecursive)
854 Пустое тело функции.
```

<a id="sym-1549703"></a>

## FSandboxStatVisitor::Visit

Source/Runtime/SandboxFile/Private/IPlatformFileSandboxWrapper.cpp, строка 856 · function

```
bool FSandboxStatVisitor::Visit(const TCHAR * FilenameOrDirectory,const FFileStatData & StatData)
```

AST · строки 856–936

```
858 Объявляет — bool CanVisit = true;
859 Объявляет — FString LocalFilename(FilenameOrDirectory);
861 Объявляет — bool bHasTranslated = false;
862 Если (SandboxFile.InjectedTargetDirectory.Len())
868   Объявляет — FString NormalizedFilename(LocalFilename);
869   Вызывает FPaths::MakeStandardFilename(NormalizedFilename)
871   Если (NormalizedFilename == SandboxFile.InjectedSourceDirectoryParent)
874     Объявляет — FFileStatData InjectedStat = SandboxFile.LowerLevel->GetStatData(*SandboxFile.InjectedSourceDirectory);
875     Записывает в bKeepIterating значение bKeepIterating && Visitor.CallShouldVisitAndVisit(*SandboxFile.InjectedSourceDirectory, InjectedStat)
876     Если (!bKeepIterating)
878       Возвращает false
882     Если (bIsRecursive)
884       Вызывает SandboxFile.LowerLevel->IterateDirectoryStatRecursively(*SandboxFile.InjectedTargetDirectory, *this)
885       Если (!bKeepIterating)
887         Возвращает false
892   Если (LocalFilename.StartsWith(SandboxFile.InjectedTargetDirectory))
894     Записывает в LocalFilename значение SandboxFile.InjectedSourceDirectory + LocalFilename.Mid(SandboxFile.InjectedTargetDirectory.Len())
895     Записывает в bHasTranslated значение true
899 Если (!bHasTranslated)
901   Если (FCString::Strnicmp(*LocalFilename, *SandboxFile.GetSandboxDirectory(), SandboxFile.GetSandboxDirectory().Len()) == 0)
905     Вызывает VisitedSandboxFiles.Add(*LocalFilename)
908     Вызывает LocalFilename.MidInline(SandboxFile.GetSandboxDirectory().Len(), MAX_int32, EAllowShrinking::No)
909     Если (LocalFilename.StartsWith(TEXT("Engine/")))
911       Записывает в LocalFilename значение SandboxFile.GetAbsoluteRootDirectory() / LocalFilename
913     Иначе
915       Записывает в LocalFilename значение SandboxFile.GetAbsolutePathToGameDirectory() / LocalFilename
918   Иначе
921     Записывает в CanVisit значение !VisitedSandboxFiles.Contains(SandboxFile.ConvertToSandboxPath(*LocalFilename)) && SandboxFile.OkForInnerAccess(*LocalFilename, StatData.bIsDirectory)
926 Если (CanVisit)
928   Записывает в bKeepIterating значение bKeepIterating && Visitor.CallShouldVisitAndVisit(*LocalFilename, StatData)
929   Если (!bKeepIterating)
931     Возвращает false
935 Возвращает true
```

<a id="sym-1549704"></a>

## FSandboxPlatformFile::IterateDirectoryStat

Source/Runtime/SandboxFile/Private/IPlatformFileSandboxWrapper.cpp, строка 939 · function

```
bool FSandboxPlatformFile::IterateDirectoryStat(const TCHAR * Directory,IPlatformFile::FDirectoryStatVisitor & Visitor)
```

AST · строки 939–950

```
941 Объявляет — FSandboxStatVisitor SandboxVisitor(Visitor, *this, false);
942 Объявляет — FString SandboxDir = ConvertToSandboxPath(Directory);
943 Объявляет — bool Result = LowerLevel->IterateDirectoryStat(*SandboxDir, SandboxVisitor);
945 Если (SandboxVisitor.bKeepIterating && (SandboxDir != Directory))
947   Записывает в Result значение LowerLevel->IterateDirectoryStat(Directory, SandboxVisitor) || Result
949 Возвращает Result && SandboxVisitor.bKeepIterating
```

<a id="sym-1549705"></a>

## FSandboxPlatformFile::IterateDirectoryStatRecursively

Source/Runtime/SandboxFile/Private/IPlatformFileSandboxWrapper.cpp, строка 952 · function

```
bool FSandboxPlatformFile::IterateDirectoryStatRecursively(const TCHAR * Directory,IPlatformFile::FDirectoryStatVisitor & Visitor)
```

AST · строки 952–963

```
954 Объявляет — FSandboxStatVisitor SandboxVisitor(Visitor, *this, true);
955 Объявляет — FString SandboxDir = ConvertToSandboxPath(Directory);
956 Объявляет — bool Result = LowerLevel->IterateDirectoryStatRecursively(*ConvertToSandboxPath(Directory), SandboxVisitor);
958 Если (SandboxVisitor.bKeepIterating && (SandboxDir != Directory))
960   Записывает в Result значение LowerLevel->IterateDirectoryStatRecursively(Directory, SandboxVisitor) || Result
962 Возвращает Result && SandboxVisitor.bKeepIterating
```

<a id="sym-1549706"></a>

## FSandboxPlatformFile::DeleteDirectoryRecursively

Source/Runtime/SandboxFile/Private/IPlatformFileSandboxWrapper.cpp, строка 965 · function

```
bool FSandboxPlatformFile::DeleteDirectoryRecursively(const TCHAR * Directory)
```

AST · строки 965–969

```
968 Возвращает LowerLevel->DeleteDirectoryRecursively(*ConvertToSandboxPath(Directory))
```

<a id="sym-1549707"></a>

## FSandboxPlatformFile::CreateDirectoryTree

Source/Runtime/SandboxFile/Private/IPlatformFileSandboxWrapper.cpp, строка 971 · function

```
bool FSandboxPlatformFile::CreateDirectoryTree(const TCHAR * Directory)
```

AST · строки 971–975

```
974 Возвращает LowerLevel->CreateDirectoryTree(*ConvertToSandboxPath(Directory))
```

<a id="sym-1549708"></a>

## FSandboxPlatformFile::CopyFile

Source/Runtime/SandboxFile/Private/IPlatformFileSandboxWrapper.cpp, строка 977 · function

```
bool FSandboxPlatformFile::CopyFile(const TCHAR * To,const TCHAR * From,EPlatformFileRead ReadFlags,EPlatformFileWrite WriteFlags)
```

AST · строки 977–990

```
980 Объявляет — bool Result = false;
981 Если (LowerLevel->FileExists(*ConvertToSandboxPath(From)))
983   Записывает в Result значение LowerLevel->CopyFile(*ConvertToSandboxPath(To), *ConvertToSandboxPath(From), ReadFlags, WriteFlags)
985 Иначе
987   Записывает в Result значение LowerLevel->CopyFile(*ConvertToSandboxPath(To), From, ReadFlags, WriteFlags)
989 Возвращает Result
```

<a id="sym-1549709"></a>

## FSandboxPlatformFile::OpenAsyncRead

Source/Runtime/SandboxFile/Private/IPlatformFileSandboxWrapper.cpp, строка 992 · function

```
IAsyncReadFileHandle * FSandboxPlatformFile::OpenAsyncRead(const TCHAR * Filename,bool bAllowWrite)
```

AST · строки 992–1000

```
994 Объявляет — FString UserFilename(*ConvertToSandboxPath(Filename));
995 Если (!OkForInnerAccess(Filename) || LowerLevel->FileExists(*UserFilename))
997   Возвращает LowerLevel->OpenAsyncRead(*UserFilename, bAllowWrite)
999 Возвращает LowerLevel->OpenAsyncRead(Filename, bAllowWrite)
```

<a id="sym-1549710"></a>

## FSandboxPlatformFile::SetAsyncMinimumPriority

Source/Runtime/SandboxFile/Private/IPlatformFileSandboxWrapper.cpp, строка 1002 · function

```
void FSandboxPlatformFile::SetAsyncMinimumPriority(EAsyncIOPriorityAndFlags Priority)
```

Передаёт управление LowerLevel->SetAsyncMinimumPriority с аргументами Priority. Сам вызов записан как отдельная инструкция.

AST · строки 1002–1005

```
1004 Вызывает LowerLevel->SetAsyncMinimumPriority(Priority)
```

<a id="sym-1549711"></a>

## FSandboxPlatformFile::OpenMappedEx

Source/Runtime/SandboxFile/Private/IPlatformFileSandboxWrapper.cpp, строка 1007 · function

```
FOpenMappedResult FSandboxPlatformFile::OpenMappedEx(const TCHAR * Filename,EOpenReadFlags OpenOptions,int64 MaximumSize)
```

AST · строки 1007–1015

```
1009 Объявляет — FString UserFilename(*ConvertToSandboxPath(Filename));
1010 Если (!OkForInnerAccess(Filename) || LowerLevel->FileExists(*UserFilename))
1012   Возвращает LowerLevel->OpenMappedEx(*UserFilename, OpenOptions, MaximumSize)
1014 Возвращает LowerLevel->OpenMappedEx(Filename, OpenOptions, MaximumSize)
```

<a id="sym-1549712"></a>

## FSandboxPlatformFile::OpenMappedEx2

Source/Runtime/SandboxFile/Private/IPlatformFileSandboxWrapper.cpp, строка 1017 · function

```
FOpenMappedResult FSandboxPlatformFile::OpenMappedEx2(const TCHAR * Filename,EOpenMappedFlags OpenOptions,int64 MaximumSize)
```

AST · строки 1017–1025

```
1019 Объявляет — FString UserFilename(*ConvertToSandboxPath(Filename));
1020 Если (!OkForInnerAccess(Filename) || LowerLevel->FileExists(*UserFilename))
1022   Возвращает LowerLevel->OpenMappedEx2(*UserFilename, OpenOptions, MaximumSize)
1024 Возвращает LowerLevel->OpenMappedEx2(Filename, OpenOptions, MaximumSize)
```

<a id="sym-1549713"></a>

## FSandboxFileModule::GetPlatformFile

Source/Runtime/SandboxFile/Private/IPlatformFileSandboxWrapper.cpp, строка 1033 · function

```
IPlatformFile * FSandboxFileModule::GetPlatformFile()
```

AST · строки 1033–1037

```
1035 Объявляет — static TUniquePtr<IPlatformFile> AutoDestroySingleton = FSandboxPlatformFile::Create(/* bInEntireEngineWillUseThisSandbox */ true);
1036 Возвращает AutoDestroySingleton.Get()
```

<a id="sym-1549714"></a>

## IMPLEMENT_MODULE

Source/Runtime/SandboxFile/Private/IPlatformFileSandboxWrapper.cpp, строка 1039 · prototype

```
IMPLEMENT_MODULE(FSandboxFileModule,SandboxFile)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1549715"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/SandboxFile/Public/IPlatformFileSandboxWrapper.h, строка 22 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(SandboxFile,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

Комментарий исходника

```
Wrapper to log the low level file system
```

<a id="sym-1549716"></a>

## FSandboxPlatformFile::WipeSandboxFolder

Source/Runtime/SandboxFile/Public/IPlatformFileSandboxWrapper.h, строка 75 · prototype

```
bool FSandboxPlatformFile::WipeSandboxFolder(const TCHAR * AbsolutePath)
```

[Разбор связанной реализации](symbols-1550.md#sym-1549664)

Комментарий исходника

```
Clears the contents of the specified folder

@param AbsolutePath Absolute path to the folder to wipe
@return true if the folder's contents could be deleted, false otherwise
```

<a id="sym-1549717"></a>

## FSandboxPlatformFile::FindFiles

Source/Runtime/SandboxFile/Public/IPlatformFileSandboxWrapper.h, строка 87 · prototype

```
void FSandboxPlatformFile::FindFiles(TArray<FString> & Result,const TCHAR * InFilename,bool Files,bool Directories)
```

[Разбор связанной реализации](symbols-1550.md#sym-1549666)

Комментарий исходника

```
Finds all files or folders in the given directory.
This is partially copied from file manager but since IPlatformFile is lower level
it's better to have local version which doesn't use the wrapped IPlatformFile.

@param Result List of found files or folders.
@param InFilename Path to the folder to look in.
@param Files true to include files in the Result
@param Files true to include directories in the Result
```

<a id="sym-1549718"></a>

## FSandboxPlatformFile::DeleteDirectory

Source/Runtime/SandboxFile/Public/IPlatformFileSandboxWrapper.h, строка 101 · prototype

```
bool FSandboxPlatformFile::DeleteDirectory(const TCHAR * Path,bool Tree)
```

[Разбор связанной реализации](symbols-1550.md#sym-1549665)

Комментарий исходника

```
Deletes a directory
This is partially copied from file manager but since IPlatformFile is lower level
it's better to have local version which doesn't use the wrapped IPlatformFile.

@param Path Path to the directory to delete.
@param Tree true to recursively delete the directory and its contents
@return true if the operaton was successful.
```

<a id="sym-1549719"></a>

## FSandboxPlatformFile::OkForInnerAccess

Source/Runtime/SandboxFile/Public/IPlatformFileSandboxWrapper.h, строка 110 · prototype

```
bool FSandboxPlatformFile::OkForInnerAccess(const TCHAR * InFilenameOrDirectoryName,bool bIsDirectory=false) const
```

[Разбор связанной реализации](symbols-1550.md#sym-1549673)

Комментарий исходника

```
Check if a file or directory has been filtered, and hence is unavailable to the outside world

@param FilenameOrDirectoryName 
@param bIsDirectory if true, this is a directory
@return true if it is ok to access the non-sandboxed files here
```

<a id="sym-1549720"></a>

## FSandboxPlatformFile::GetTypeName

Source/Runtime/SandboxFile/Public/IPlatformFileSandboxWrapper.h, строка 112 · function

```
const TCHAR * FSandboxPlatformFile::GetTypeName()
```

Возвращает результат TEXT с аргументами "SandboxFile". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–115

```
114 Возвращает TEXT("SandboxFile")
```

<a id="sym-1549721"></a>

## FSandboxPlatformFile::FSandboxPlatformFile

Source/Runtime/SandboxFile/Public/IPlatformFileSandboxWrapper.h, строка 121 · prototype

```
FSandboxPlatformFile::FSandboxPlatformFile(bool bInEntireEngineWillUseThisSandbox)
```

[Разбор связанной реализации](symbols-1550.md#sym-1549655)

Комментарий исходника

```
Converts passed in filename to use a sandbox path.
@param	bEntireEngineWillUseThisSandbox		If true, the we set up the engine so that subprocesses also use this subdirectory
```

<a id="sym-1549722"></a>

## FSandboxPlatformFile::Create

Source/Runtime/SandboxFile/Public/IPlatformFileSandboxWrapper.h, строка 124 · prototype

```
TUniquePtr<FSandboxPlatformFile> FSandboxPlatformFile::Create(bool bInEntireEngineWillUseThisSandbox)
```

[Разбор связанной реализации](symbols-1550.md#sym-1549654)

<a id="sym-1549723"></a>

## FSandboxPlatformFile::~FSandboxPlatformFile

Source/Runtime/SandboxFile/Public/IPlatformFileSandboxWrapper.h, строка 126 · prototype

```
FSandboxPlatformFile::~FSandboxPlatformFile()
```

[Разбор связанной реализации](symbols-1550.md#sym-1549656)

<a id="sym-1549724"></a>

## FSandboxPlatformFile::SetSandboxEnabled

Source/Runtime/SandboxFile/Public/IPlatformFileSandboxWrapper.h, строка 139 · prototype

```
void FSandboxPlatformFile::SetSandboxEnabled(bool bInEnabled)
```

[Разбор связанной реализации](symbols-1550.md#sym-1549674)

Комментарий исходника

```
Set whether the sandbox is enabled or not

@param	bInEnabled		true to enable the sandbox, false to disable it
```

<a id="sym-1549725"></a>

## FSandboxPlatformFile::IsSandboxEnabled

Source/Runtime/SandboxFile/Public/IPlatformFileSandboxWrapper.h, строка 146 · prototype

```
bool FSandboxPlatformFile::IsSandboxEnabled() const
```

[Разбор связанной реализации](symbols-1550.md#sym-1549675)

Комментарий исходника

```
Returns whether the sandbox is enabled or not

@return	bool			true if enabled, false if not
```

<a id="sym-1549726"></a>

## FSandboxPlatformFile::ShouldBeUsed

Source/Runtime/SandboxFile/Public/IPlatformFileSandboxWrapper.h, строка 148 · prototype

```
bool FSandboxPlatformFile::ShouldBeUsed(IPlatformFile * Inner,const TCHAR * CmdLine) const
```

[Разбор связанной реализации](symbols-1550.md#sym-1549657)

<a id="sym-1549727"></a>

## FSandboxPlatformFile::Initialize

Source/Runtime/SandboxFile/Public/IPlatformFileSandboxWrapper.h, строка 149 · prototype

```
bool FSandboxPlatformFile::Initialize(IPlatformFile * Inner,const TCHAR * CmdLine)
```

[Разбор связанной реализации](symbols-1550.md#sym-1549658)

<a id="sym-1549728"></a>

## FSandboxPlatformFile::GetLowerLevel

Source/Runtime/SandboxFile/Public/IPlatformFileSandboxWrapper.h, строка 151 · prototype

```
IPlatformFile * FSandboxPlatformFile::GetLowerLevel()
```

[Разбор связанной реализации](symbols-1550.md#sym-1549676)

<a id="sym-1549729"></a>

## FSandboxPlatformFile::SetLowerLevel

Source/Runtime/SandboxFile/Public/IPlatformFileSandboxWrapper.h, строка 152 · prototype

```
void FSandboxPlatformFile::SetLowerLevel(IPlatformFile * NewLowerLevel)
```

[Разбор связанной реализации](symbols-1550.md#sym-1549677)

<a id="sym-1549730"></a>

## FSandboxPlatformFile::GetName

Source/Runtime/SandboxFile/Public/IPlatformFileSandboxWrapper.h, строка 153 · prototype

```
const TCHAR * FSandboxPlatformFile::GetName() const
```

[Разбор связанной реализации](symbols-1550.md#sym-1549678)

<a id="sym-1549731"></a>

## FSandboxPlatformFile::ConvertToSandboxPath

Source/Runtime/SandboxFile/Public/IPlatformFileSandboxWrapper.h, строка 162 · prototype

```
FString FSandboxPlatformFile::ConvertToSandboxPath(const TCHAR * Filename) const
```

[Разбор связанной реализации](symbols-1550.md#sym-1549662)

Комментарий исходника

```
Converts passed in filename to use a sandbox path.

@param	Filename	filename (under game directory) to convert to use a sandbox path. Can be relative or absolute.

@return	filename using sandbox path
```

<a id="sym-1549732"></a>

## FSandboxPlatformFile::ConvertFromSandboxPath

Source/Runtime/SandboxFile/Public/IPlatformFileSandboxWrapper.h, строка 163 · prototype

```
FString FSandboxPlatformFile::ConvertFromSandboxPath(const TCHAR * Filename) const
```

[Разбор связанной реализации](symbols-1550.md#sym-1549663)

<a id="sym-1549733"></a>

## FSandboxPlatformFile::GetSandboxDirectory

Source/Runtime/SandboxFile/Public/IPlatformFileSandboxWrapper.h, строка 166 · prototype

```
const FString & FSandboxPlatformFile::GetSandboxDirectory() const
```

[Разбор связанной реализации](symbols-1550.md#sym-1549659)

Комментарий исходника

```
Returns sandbox directory
```

<a id="sym-1549734"></a>

## FSandboxPlatformFile::GetGameSandboxDirectoryName

Source/Runtime/SandboxFile/Public/IPlatformFileSandboxWrapper.h, строка 169 · prototype

```
const FString & FSandboxPlatformFile::GetGameSandboxDirectoryName()
```

[Разбор связанной реализации](symbols-1550.md#sym-1549661)

Комментарий исходника

```
Returns the name of the sandbox directory for the game's content
```

<a id="sym-1549735"></a>

## FSandboxPlatformFile::GetAbsoluteRootDirectory

Source/Runtime/SandboxFile/Public/IPlatformFileSandboxWrapper.h, строка 172 · prototype

```
const FString & FSandboxPlatformFile::GetAbsoluteRootDirectory() const
```

[Разбор связанной реализации](symbols-1550.md#sym-1549660)

Комментарий исходника

```
Returns absolute root directory
```

<a id="sym-1549736"></a>

## FSandboxPlatformFile::GetAbsoluteGameDirectory

Source/Runtime/SandboxFile/Public/IPlatformFileSandboxWrapper.h, строка 175 · prototype

```
const FString & FSandboxPlatformFile::GetAbsoluteGameDirectory()
```

[Разбор связанной реализации](symbols-1550.md#sym-1549672)

Комментарий исходника

```
Returns absolute game directory
```

<a id="sym-1549737"></a>

## FSandboxPlatformFile::GetAbsolutePathToGameDirectory

Source/Runtime/SandboxFile/Public/IPlatformFileSandboxWrapper.h, строка 178 · prototype

```
const FString & FSandboxPlatformFile::GetAbsolutePathToGameDirectory()
```

[Разбор связанной реализации](symbols-1550.md#sym-1549671)

Комментарий исходника

```
Returns absolute path to game directory (without the game directory itself)
```

<a id="sym-1549738"></a>

## FSandboxPlatformFile::AddExclusion

Source/Runtime/SandboxFile/Public/IPlatformFileSandboxWrapper.h, строка 186 · prototype

```
void FSandboxPlatformFile::AddExclusion(const TCHAR * Wildcard,bool bIsDirectory=false)
```

[Разбор связанной реализации](symbols-1550.md#sym-1549679)

Комментарий исходника

```
Add exclusion. These files and / or directories pretend not to exist so that they cannot be accessed at all (except in the sandbox) 
@param Wildcard FString::MatchesWildcard-type wild card to test for exclusion
@param bIsDirectory if true, this is a directory
@Caution, these have a performance cost
```

<a id="sym-1549739"></a>

## FSandboxPlatformFile::RemoveExclusion

Source/Runtime/SandboxFile/Public/IPlatformFileSandboxWrapper.h, строка 187 · prototype

```
void FSandboxPlatformFile::RemoveExclusion(const TCHAR * Wildcard,bool bIsDirectory=false)
```

[Разбор связанной реализации](symbols-1550.md#sym-1549680)

<a id="sym-1549740"></a>

## FSandboxPlatformFile::SetSandboxOnly

Source/Runtime/SandboxFile/Public/IPlatformFileSandboxWrapper.h, строка 190 · prototype

```
void FSandboxPlatformFile::SetSandboxOnly(bool bInSandboxOnly)
```

[Разбор связанной реализации](symbols-1550.md#sym-1549681)

Комментарий исходника

```
Whether access is restricted the the sandbox or not.
```

<a id="sym-1549741"></a>

## FSandboxPlatformFile::FileExists

Source/Runtime/SandboxFile/Public/IPlatformFileSandboxWrapper.h, строка 194 · prototype

```
bool FSandboxPlatformFile::FileExists(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-1550.md#sym-1549682)

<a id="sym-1549742"></a>

## FSandboxPlatformFile::FileSize

Source/Runtime/SandboxFile/Public/IPlatformFileSandboxWrapper.h, строка 195 · prototype

```
int64 FSandboxPlatformFile::FileSize(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-1550.md#sym-1549683)

<a id="sym-1549743"></a>

## FSandboxPlatformFile::DeleteFile

Source/Runtime/SandboxFile/Public/IPlatformFileSandboxWrapper.h, строка 196 · prototype

```
bool FSandboxPlatformFile::DeleteFile(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-1550.md#sym-1549684)

<a id="sym-1549744"></a>

## FSandboxPlatformFile::IsReadOnly

Source/Runtime/SandboxFile/Public/IPlatformFileSandboxWrapper.h, строка 197 · prototype

```
bool FSandboxPlatformFile::IsReadOnly(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-1550.md#sym-1549685)

<a id="sym-1549745"></a>

## FSandboxPlatformFile::MoveFile

Source/Runtime/SandboxFile/Public/IPlatformFileSandboxWrapper.h, строка 198 · prototype

```
bool FSandboxPlatformFile::MoveFile(const TCHAR * To,const TCHAR * From)
```

[Разбор связанной реализации](symbols-1550.md#sym-1549686)

<a id="sym-1549746"></a>

## FSandboxPlatformFile::SetReadOnly

Source/Runtime/SandboxFile/Public/IPlatformFileSandboxWrapper.h, строка 199 · prototype

```
bool FSandboxPlatformFile::SetReadOnly(const TCHAR * Filename,bool bNewReadOnlyValue)
```

[Разбор связанной реализации](symbols-1550.md#sym-1549687)

<a id="sym-1549747"></a>

## FSandboxPlatformFile::GetTimeStamp

Source/Runtime/SandboxFile/Public/IPlatformFileSandboxWrapper.h, строка 200 · prototype

```
FDateTime FSandboxPlatformFile::GetTimeStamp(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-1550.md#sym-1549688)

<a id="sym-1549748"></a>

## FSandboxPlatformFile::SetTimeStamp

Source/Runtime/SandboxFile/Public/IPlatformFileSandboxWrapper.h, строка 201 · prototype

```
void FSandboxPlatformFile::SetTimeStamp(const TCHAR * Filename,FDateTime DateTime)
```

[Разбор связанной реализации](symbols-1550.md#sym-1549689)

<a id="sym-1549749"></a>

## FSandboxPlatformFile::GetAccessTimeStamp

Source/Runtime/SandboxFile/Public/IPlatformFileSandboxWrapper.h, строка 202 · prototype

```
FDateTime FSandboxPlatformFile::GetAccessTimeStamp(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-1550.md#sym-1549690)

<a id="sym-1549750"></a>

## FSandboxPlatformFile::GetFilenameOnDisk

Source/Runtime/SandboxFile/Public/IPlatformFileSandboxWrapper.h, строка 203 · prototype

```
FString FSandboxPlatformFile::GetFilenameOnDisk(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-1550.md#sym-1549691)

<a id="sym-1549751"></a>

## FSandboxPlatformFile::OpenRead

Source/Runtime/SandboxFile/Public/IPlatformFileSandboxWrapper.h, строка 204 · prototype

```
IFileHandle * FSandboxPlatformFile::OpenRead(const TCHAR * Filename,bool bAllowWrite=false)
```

[Разбор связанной реализации](symbols-1550.md#sym-1549692)

<a id="sym-1549752"></a>

## FSandboxPlatformFile::OpenWrite

Source/Runtime/SandboxFile/Public/IPlatformFileSandboxWrapper.h, строка 205 · prototype

```
IFileHandle * FSandboxPlatformFile::OpenWrite(const TCHAR * Filename,bool bAppend=false,bool bAllowRead=false)
```

[Разбор связанной реализации](symbols-1550.md#sym-1549693)

<a id="sym-1549753"></a>

## FSandboxPlatformFile::DirectoryExists

Source/Runtime/SandboxFile/Public/IPlatformFileSandboxWrapper.h, строка 206 · prototype

```
bool FSandboxPlatformFile::DirectoryExists(const TCHAR * Directory)
```

[Разбор связанной реализации](symbols-1550.md#sym-1549694)

<a id="sym-1549754"></a>

## FSandboxPlatformFile::CreateDirectory

Source/Runtime/SandboxFile/Public/IPlatformFileSandboxWrapper.h, строка 207 · prototype

```
bool FSandboxPlatformFile::CreateDirectory(const TCHAR * Directory)
```

[Разбор связанной реализации](symbols-1550.md#sym-1549695)

<a id="sym-1549755"></a>

## FSandboxPlatformFile::DeleteDirectory

Source/Runtime/SandboxFile/Public/IPlatformFileSandboxWrapper.h, строка 208 · prototype

```
bool FSandboxPlatformFile::DeleteDirectory(const TCHAR * Directory)
```

[Разбор связанной реализации](symbols-1550.md#sym-1549696)

<a id="sym-1549756"></a>

## FSandboxPlatformFile::GetStatData

Source/Runtime/SandboxFile/Public/IPlatformFileSandboxWrapper.h, строка 209 · prototype

```
FFileStatData FSandboxPlatformFile::GetStatData(const TCHAR * FilenameOrDirectory)
```

[Разбор связанной реализации](symbols-1550.md#sym-1549697)

<a id="sym-1549757"></a>

## FSandboxPlatformFile::IterateDirectory

Source/Runtime/SandboxFile/Public/IPlatformFileSandboxWrapper.h, строка 211 · prototype

```
bool FSandboxPlatformFile::IterateDirectory(const TCHAR * Directory,IPlatformFile::FDirectoryVisitor & Visitor)
```

[Разбор связанной реализации](symbols-1550.md#sym-1549700)

<a id="sym-1549758"></a>

## FSandboxPlatformFile::IterateDirectoryRecursively

Source/Runtime/SandboxFile/Public/IPlatformFileSandboxWrapper.h, строка 212 · prototype

```
bool FSandboxPlatformFile::IterateDirectoryRecursively(const TCHAR * Directory,IPlatformFile::FDirectoryVisitor & Visitor)
```

[Разбор связанной реализации](symbols-1550.md#sym-1549701)

<a id="sym-1549759"></a>

## FSandboxPlatformFile::IterateDirectoryStat

Source/Runtime/SandboxFile/Public/IPlatformFileSandboxWrapper.h, строка 214 · prototype

```
bool FSandboxPlatformFile::IterateDirectoryStat(const TCHAR * Directory,IPlatformFile::FDirectoryStatVisitor & Visitor)
```

[Разбор связанной реализации](symbols-1550.md#sym-1549704)

<a id="sym-1549760"></a>

## FSandboxPlatformFile::IterateDirectoryStatRecursively

Source/Runtime/SandboxFile/Public/IPlatformFileSandboxWrapper.h, строка 215 · prototype

```
bool FSandboxPlatformFile::IterateDirectoryStatRecursively(const TCHAR * Directory,IPlatformFile::FDirectoryStatVisitor & Visitor)
```

[Разбор связанной реализации](symbols-1550.md#sym-1549705)

<a id="sym-1549761"></a>

## FSandboxPlatformFile::DeleteDirectoryRecursively

Source/Runtime/SandboxFile/Public/IPlatformFileSandboxWrapper.h, строка 217 · prototype

```
bool FSandboxPlatformFile::DeleteDirectoryRecursively(const TCHAR * Directory)
```

[Разбор связанной реализации](symbols-1550.md#sym-1549706)

<a id="sym-1549762"></a>

## FSandboxPlatformFile::CreateDirectoryTree

Source/Runtime/SandboxFile/Public/IPlatformFileSandboxWrapper.h, строка 218 · prototype

```
bool FSandboxPlatformFile::CreateDirectoryTree(const TCHAR * Directory)
```

[Разбор связанной реализации](symbols-1550.md#sym-1549707)

<a id="sym-1549763"></a>

## FSandboxPlatformFile::CopyFile

Source/Runtime/SandboxFile/Public/IPlatformFileSandboxWrapper.h, строка 220 · prototype

```
bool FSandboxPlatformFile::CopyFile(const TCHAR * To,const TCHAR * From,EPlatformFileRead ReadFlags=EPlatformFileRead::None,EPlatformFileWrite WriteFlags=EPlatformFileWrite::None)
```

[Разбор связанной реализации](symbols-1550.md#sym-1549708)

<a id="sym-1549764"></a>

## FSandboxPlatformFile::ConvertToAbsolutePathForExternalAppForRead

Source/Runtime/SandboxFile/Public/IPlatformFileSandboxWrapper.h, строка 221 · prototype

```
FString FSandboxPlatformFile::ConvertToAbsolutePathForExternalAppForRead(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-1550.md#sym-1549669)

<a id="sym-1549765"></a>

## FSandboxPlatformFile::ConvertToAbsolutePathForExternalAppForWrite

Source/Runtime/SandboxFile/Public/IPlatformFileSandboxWrapper.h, строка 222 · prototype

```
FString FSandboxPlatformFile::ConvertToAbsolutePathForExternalAppForWrite(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-1550.md#sym-1549670)

<a id="sym-1549766"></a>

## FSandboxPlatformFile::OpenAsyncRead

Source/Runtime/SandboxFile/Public/IPlatformFileSandboxWrapper.h, строка 224 · prototype

```
IAsyncReadFileHandle * FSandboxPlatformFile::OpenAsyncRead(const TCHAR * Filename,bool bAllowWrite=false)
```

[Разбор связанной реализации](symbols-1550.md#sym-1549709)

<a id="sym-1549767"></a>

## FSandboxPlatformFile::SetAsyncMinimumPriority

Source/Runtime/SandboxFile/Public/IPlatformFileSandboxWrapper.h, строка 225 · prototype

```
void FSandboxPlatformFile::SetAsyncMinimumPriority(EAsyncIOPriorityAndFlags Priority)
```

[Разбор связанной реализации](symbols-1550.md#sym-1549710)

<a id="sym-1549768"></a>

## FSandboxPlatformFile::OpenMappedEx

Source/Runtime/SandboxFile/Public/IPlatformFileSandboxWrapper.h, строка 227 · prototype

```
FOpenMappedResult FSandboxPlatformFile::OpenMappedEx(const TCHAR * Filename,EOpenReadFlags OpenOptions=EOpenReadFlags::None,int64 MaximumSize=0)
```

[Разбор связанной реализации](symbols-1550.md#sym-1549711)

<a id="sym-1549769"></a>

## FSandboxPlatformFile::OpenMappedEx2

Source/Runtime/SandboxFile/Public/IPlatformFileSandboxWrapper.h, строка 228 · prototype

```
FOpenMappedResult FSandboxPlatformFile::OpenMappedEx2(const TCHAR * Filename,EOpenMappedFlags OpenOptions=EOpenMappedFlags::None,int64 MaximumSize=0)
```

[Разбор связанной реализации](symbols-1550.md#sym-1549712)

<a id="sym-1549770"></a>

## UE::AnimationRecording::IAnimRecorderInstance::~IAnimRecorderInstance

Source/Runtime/SequenceRuntimeRecorder/Public/IAnimRecorderInstance.h, строка 23 · prototype

```
UE::AnimationRecording::IAnimRecorderInstance::~IAnimRecorderInstance()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1549771"></a>

## UE::AnimationRecording::IAnimRecorderInstance::Init

Source/Runtime/SequenceRuntimeRecorder/Public/IAnimRecorderInstance.h, строка 26 · prototype

```
void UE::AnimationRecording::IAnimRecorderInstance::Init(USkeletalMeshComponent * InComponent,UAnimSequence * InSequence,FAnimationSerializer * InAnimationSerializer,const FAnimationRecordingSettings & InSettings)
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1549772"></a>

## UE::AnimationRecording::IAnimRecorderInstance::BeginRecording

Source/Runtime/SequenceRuntimeRecorder/Public/IAnimRecorderInstance.h, строка 29 · prototype

```
bool UE::AnimationRecording::IAnimRecorderInstance::BeginRecording()
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1549773"></a>

## UE::AnimationRecording::IAnimRecorderInstance::Update

Source/Runtime/SequenceRuntimeRecorder/Public/IAnimRecorderInstance.h, строка 32 · prototype

```
void UE::AnimationRecording::IAnimRecorderInstance::Update(float DeltaTime)
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1549774"></a>

## UE::AnimationRecording::IAnimRecorderInstance::FinishRecording

Source/Runtime/SequenceRuntimeRecorder/Public/IAnimRecorderInstance.h, строка 35 · prototype

```
void UE::AnimationRecording::IAnimRecorderInstance::FinishRecording(bool bShowMessage=true)
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1549775"></a>

## UE::AnimationRecording::IAnimRecorderInstance::ProcessRecordedTimes

Source/Runtime/SequenceRuntimeRecorder/Public/IAnimRecorderInstance.h, строка 38 · prototype

```
void UE::AnimationRecording::IAnimRecorderInstance::ProcessRecordedTimes(UAnimSequence * AnimSequence,USkeletalMeshComponent * SkeletalMeshComponent,const FTimecodeBoneMethod & TimecodeBoneMethod,const FProcessRecordedTimeParams & TimecodeInfo)
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1549776"></a>

## UE::AnimationRecording::IAnimRecorderInstance::GetRecorder

Source/Runtime/SequenceRuntimeRecorder/Public/IAnimRecorderInstance.h, строка 42 · prototype

```
TSharedPtr<UE::AnimationRecording::IAnimationRecorder> UE::AnimationRecording::IAnimRecorderInstance::GetRecorder() const
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1549777"></a>

## UE::AnimationRecording::IAnimationRecorder::~IAnimationRecorder

Source/Runtime/SequenceRuntimeRecorder/Public/IAnimationRecorder.h, строка 47 · prototype

```
UE::AnimationRecording::IAnimationRecorder::~IAnimationRecorder()
```

Явное объявление · строки 47–47

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1549778"></a>

## UE::AnimationRecording::IAnimationRecorder::StartRecord

Source/Runtime/SequenceRuntimeRecorder/Public/IAnimationRecorder.h, строка 50 · prototype

```
void UE::AnimationRecording::IAnimationRecorder::StartRecord(USkeletalMeshComponent * Component,UAnimSequence * InAnimationObject)
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1549779"></a>

## UE::AnimationRecording::IAnimationRecorder::StopRecord

Source/Runtime/SequenceRuntimeRecorder/Public/IAnimationRecorder.h, строка 53 · prototype

```
UAnimSequence * UE::AnimationRecording::IAnimationRecorder::StopRecord(bool bShowMessage)
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1549780"></a>

## UE::AnimationRecording::IAnimationRecorder::UpdateRecord

Source/Runtime/SequenceRuntimeRecorder/Public/IAnimationRecorder.h, строка 56 · prototype

```
void UE::AnimationRecording::IAnimationRecorder::UpdateRecord(USkeletalMeshComponent * Component,float DeltaTime)
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1549781"></a>

## UE::AnimationRecording::IAnimationRecorder::InRecording

Source/Runtime/SequenceRuntimeRecorder/Public/IAnimationRecorder.h, строка 59 · prototype

```
bool UE::AnimationRecording::IAnimationRecorder::InRecording() const
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1549782"></a>

## UE::AnimationRecording::IAnimationRecorder::SetCurrentFrameTimeGetter

Source/Runtime/SequenceRuntimeRecorder/Public/IAnimationRecorder.h, строка 62 · prototype

```
void UE::AnimationRecording::IAnimationRecorder::SetCurrentFrameTimeGetter(TFunction<TOptional<FQualifiedFrameTime> ()> InGetCurrentTimeFunction)
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1549783"></a>

## UE::AnimationRecording::IAnimationRecorder::GetInitialRootTransform

Source/Runtime/SequenceRuntimeRecorder/Public/IAnimationRecorder.h, строка 65 · prototype

```
const FTransform & UE::AnimationRecording::IAnimationRecorder::GetInitialRootTransform() const
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1549784"></a>

## UE::AnimationRecording::IAnimationRecorder::ProcessRecordedTimes

Source/Runtime/SequenceRuntimeRecorder/Public/IAnimationRecorder.h, строка 68 · prototype

```
void UE::AnimationRecording::IAnimationRecorder::ProcessRecordedTimes(UAnimSequence * AnimSequence,USkeletalMeshComponent * SkeletalMeshComponent,const FTimecodeBoneMethod & TimecodeBoneMethod,const FProcessRecordedTimeParams & TimecodeInfo)
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1549785"></a>

## FTimecodeBoneMethod::FTimecodeBoneMethod

Source/Runtime/SequenceRuntimeRecorder/Public/TimecodeBoneMethod.h, строка 25 · function

```
GENERATED_USTRUCT_BODY () FTimecodeBoneMethod::FTimecodeBoneMethod()
```

AST · строки 25–25

```
25 Инициализирует — : BoneMode(ETimecodeBoneMode::Root)
25 Пустое тело функции.
```

<a id="sym-1549786"></a>

## FCborStructDeserializerBackend::FCborStructDeserializerBackend

Source/Runtime/Serialization/Private/Backends/CborStructDeserializerBackend.cpp, строка 15 · function

```
FCborStructDeserializerBackend::FCborStructDeserializerBackend(FArchive & Archive,ECborEndianness CborDataEndianness,bool bInIsLWCCompatibilityMode)
```

AST · строки 15–18

```
16 Инициализирует — : CborReader(&Archive, CborDataEndianness) , bIsLWCCompatibilityMode(bInIsLWCCompatibilityMode)
18 Пустое тело функции.
```

<a id="sym-1549787"></a>

## FCborStructDeserializerBackend::~FCborStructDeserializerBackend

Source/Runtime/Serialization/Private/Backends/CborStructDeserializerBackend.cpp, строка 20 · prototype

```
FCborStructDeserializerBackend::~FCborStructDeserializerBackend()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1549788"></a>

## FCborStructDeserializerBackend::GetCurrentPropertyName

Source/Runtime/Serialization/Private/Backends/CborStructDeserializerBackend.cpp, строка 22 · function

```
const FString & FCborStructDeserializerBackend::GetCurrentPropertyName() const
```

Границы Ctags · строки 22–25

```
24 Возвращает LastMapKey
```

<a id="sym-1549789"></a>

## FCborStructDeserializerBackend::GetDebugString

Source/Runtime/Serialization/Private/Backends/CborStructDeserializerBackend.cpp, строка 27 · function

```
FString FCborStructDeserializerBackend::GetDebugString() const
```

AST с фрагментами · строки 27–31

```
29 Объявляет — FArchive* Ar = const_cast<FArchive*>(CborReader.GetArchive());
30 Возвращает FString::Printf(TEXT("Offset: %" UINT64_FMT), Ar ? Ar->Tell() : 0)
```

<a id="sym-1549790"></a>

## FCborStructDeserializerBackend::GetLastErrorMessage

Source/Runtime/Serialization/Private/Backends/CborStructDeserializerBackend.cpp, строка 33 · function

```
const FString & FCborStructDeserializerBackend::GetLastErrorMessage() const
```

Границы Ctags · строки 33–38

```
36 Объявляет — static FString Dummy;
37 Возвращает Dummy
```

<a id="sym-1549791"></a>

## UE::CborStructDeserializerBackend::Private::ConvertCborTypeToString

Source/Runtime/Serialization/Private/Backends/CborStructDeserializerBackend.cpp, строка 43 · function

```
FString UE::CborStructDeserializerBackend::Private::ConvertCborTypeToString(ECborCode CborCode)
```

AST · строки 43–66

```
45 Выбор ветви — switch (CborCode)
47   Ветка ECborCode::Uint
48     Возвращает TEXT("Uint")
49   Ветка ECborCode::Int
50     Возвращает TEXT("Int")
51   Ветка ECborCode::ByteString
52     Возвращает TEXT("ByteString")
53   Ветка ECborCode::TextString
54     Возвращает TEXT("TextString")
55   Ветка ECborCode::Array
56     Возвращает TEXT("Array")
57   Ветка ECborCode::Map
58     Возвращает TEXT("Map")
59   Ветка ECborCode::Tag
60     Возвращает TEXT("Tag")
61   Ветка ECborCode::Prim
62     Возвращает TEXT("Prim")
64 Операция — ;
65 Возвращает TEXT("InvalidType")
```

<a id="sym-1549792"></a>

## FCborStructDeserializerBackend::GetNextToken

Source/Runtime/Serialization/Private/Backends/CborStructDeserializerBackend.cpp, строка 70 · function

```
bool FCborStructDeserializerBackend::GetNextToken(EStructDeserializerBackendTokens & OutToken)
```

AST · строки 70–159

```
72 Вызывает LastMapKey.Reset()
74 Если (bDeserializingByteArray)
76   Если (DeserializingByteArrayIndex < LastContext.AsByteArray().Num())
78     Записывает в OutToken значение EStructDeserializerBackendTokens::Property
80   Иначе
82     Записывает в bDeserializingByteArray значение false
83     Записывает в OutToken значение EStructDeserializerBackendTokens::ArrayEnd
86   Возвращает true
89 Если (!CborReader.ReadNext(LastContext))
91   Записывает в OutToken значение LastContext.IsError() ? EStructDeserializerBackendTokens::Error : EStructDeserializerBackendTokens::None
92   Возвращает false
95 Если (LastContext.IsBreak())
97   Объявляет — ECborCode ContainerEndType = LastContext.AsBreak();
99   Вызывает check(ContainerEndType == ECborCode::Array || ContainerEndType == ECborCode::Map)
100   Записывает в OutToken значение ContainerEndType == ECborCode::Array ? EStructDeserializerBackendTokens::ArrayEnd : EStructDeserializerBackendTokens::StructureEnd
101   Возвращает true
105 Если (CborReader.GetContext().MajorType() == ECborCode::Map && (CborReader.GetContext().AsLength() & 1))
110   Если (LastContext.MajorType() == ECborCode::TextString)
112     Записывает в LastMapKey значение LastContext.AsString()
115     Если (!CborReader.ReadNext(LastContext))
117       Записывает в OutToken значение LastContext.IsError() ? EStructDeserializerBackendTokens::Error : EStructDeserializerBackendTokens::None
118       Возвращает false
121   Иначе
123     Записывает в OutToken значение EStructDeserializerBackendTokens::Error
124     Объявляет — FString CborMajorTypeAsString = UE::CborStructDeserializerBackend::Private::ConvertCborTypeToString(LastContext.MajorType());
125     Объявляет — uint8 CborMajorTypeAsInt = static_cast<uint8>(LastContext.MajorType());
126     Вызывает UE_LOGF(LogSerialization, Error, "Encountered invalided context while parsing CBOR map. Expected a string type but got code %d (%ls)", CborMajorTypeAsInt, *CborMajorTypeAsString)
127     Возвращает false
131 Выбор ветви — switch (LastContext.MajorType())
133   Ветка ECborCode::Array
134     Записывает в OutToken значение EStructDeserializerBackendTokens::ArrayStart
135     Выходит из ближайшего цикла или switch — break;
136   Ветка ECborCode::Map
137     Записывает в OutToken значение EStructDeserializerBackendTokens::StructureStart
138     Выходит из ближайшего цикла или switch — break;
139   Ветка ECborCode::ByteString
140     Записывает в OutToken значение EStructDeserializerBackendTokens::ArrayStart
141     Записывает в DeserializingByteArrayIndex значение 0
142     Записывает в bDeserializingByteArray значение true
143     Выходит из ближайшего цикла или switch — break;
144   Ветка ECborCode::Int
146   Ветка ECborCode::Uint
148   Ветка ECborCode::TextString
150   Ветка ECborCode::Prim
151     Записывает в OutToken значение EStructDeserializerBackendTokens::Property
152     Выходит из ближайшего цикла или switch — break;
153   Ветка default
155     Вызывает check(false)
158 Возвращает true
```

<a id="sym-1549793"></a>

## FCborStructDeserializerBackend::ReadProperty

Source/Runtime/Serialization/Private/Backends/CborStructDeserializerBackend.cpp, строка 161 · function

```
bool FCborStructDeserializerBackend::ReadProperty(FProperty * Property,FProperty * Outer,void * Data,int32 ArrayIndex)
```

AST с фрагментами · строки 161–395

```
163 Выбор ветви — switch (LastContext.MajorType())
166   Ветка ECborCode::Uint
168     Если (FByteProperty* ByteProperty = CastField<FByteProperty>(Property))
170       Возвращает StructDeserializerBackendUtilities::SetPropertyValue(ByteProperty, Outer, Data, ArrayIndex, (uint8)LastContext.AsUInt())
173     Если (FUInt16Property* FInt16Property = CastField<FUInt16Property>(Property))
175       Возвращает StructDeserializerBackendUtilities::SetPropertyValue(FInt16Property, Outer, Data, ArrayIndex, (uint16)LastContext.AsUInt())
178     Если (FUInt32Property* UInt32Property = CastField<FUInt32Property>(Property))
180       Возвращает StructDeserializerBackendUtilities::SetPropertyValue(UInt32Property, Outer, Data, ArrayIndex, (uint32)LastContext.AsUInt())
183     Если (FUInt64Property* FInt64Property = CastField<FUInt64Property>(Property))
185       Возвращает StructDeserializerBackendUtilities::SetPropertyValue(FInt64Property, Outer, Data, ArrayIndex, (uint64)LastContext.AsUInt())
190   Ветка ECborCode::Int
192     Если (FInt8Property* Int8Property = CastField<FInt8Property>(Property))
194       Возвращает StructDeserializerBackendUtilities::SetPropertyValue(Int8Property, Outer, Data, ArrayIndex, (int8)LastContext.AsInt())
197     Если (FInt16Property* Int16Property = CastField<FInt16Property>(Property))
199       Возвращает StructDeserializerBackendUtilities::SetPropertyValue(Int16Property, Outer, Data, ArrayIndex, (int16)LastContext.AsInt())
202     Если (FIntProperty* IntProperty = CastField<FIntProperty>(Property))
204       Возвращает StructDeserializerBackendUtilities::SetPropertyValue(IntProperty, Outer, Data, ArrayIndex, (int32)LastContext.AsInt())
207     Если (FInt64Property* Int64Property = CastField<FInt64Property>(Property))
209       Возвращает StructDeserializerBackendUtilities::SetPropertyValue(Int64Property, Outer, Data, ArrayIndex, (int64)LastContext.AsInt())
212     Вызывает UE_LOG(LogSerialization, Verbose, TEXT("Integer field %s with value '%" UINT64_FMT "' is not supported in FProperty type %s (%s)"), *Property->GetFName().ToString(), LastContext.AsUInt(), *Property->GetClass()->GetName(), *GetDebugString())
214     Возвращает false
218   Ветка ECborCode::TextString
220     Если (FAnsiStrProperty* AnsiStrProperty = CastField<FAnsiStrProperty>(Property))
222       Возвращает StructDeserializerBackendUtilities::SetPropertyValue(AnsiStrProperty, Outer, Data, ArrayIndex, LastContext.AsAnsiString())
225     Если (FUtf8StrProperty* Utf8StrProperty = CastField<FUtf8StrProperty>(Property))
227       Возвращает StructDeserializerBackendUtilities::SetPropertyValue(Utf8StrProperty, Outer, Data, ArrayIndex, LastContext.AsUtf8String())
230     Объявляет — FString StringValue = LastContext.AsString();
232     Если (FStrProperty* StrProperty = CastField<FStrProperty>(Property))
234       Возвращает StructDeserializerBackendUtilities::SetPropertyValue(StrProperty, Outer, Data, ArrayIndex, StringValue)
237     Если (FNameProperty* NameProperty = CastField<FNameProperty>(Property))
239       Возвращает StructDeserializerBackendUtilities::SetPropertyValue(NameProperty, Outer, Data, ArrayIndex, FName(*StringValue))
242     Если (FTextProperty* TextProperty = CastField<FTextProperty>(Property))
244       Объявляет — FText TextValue;
245       Если (!FTextStringHelper::ReadFromBuffer(*StringValue, TextValue))
247         Записывает в TextValue значение FText::FromString(StringValue)
249       Возвращает StructDeserializerBackendUtilities::SetPropertyValue(TextProperty, Outer, Data, ArrayIndex, TextValue)
252     Если (FByteProperty* ByteProperty = CastField<FByteProperty>(Property))
254       Если (!ByteProperty->Enum)
256         Возвращает false
259       Объявляет — int64 Value = ByteProperty->Enum->GetValueByName(*StringValue);
260       Если (Value == INDEX_NONE)
262         Возвращает false
265       Возвращает StructDeserializerBackendUtilities::SetPropertyValue(ByteProperty, Outer, Data, ArrayIndex, (uint8)Value)
268     Если (FEnumProperty* EnumProperty = CastField<FEnumProperty>(Property))
270       Объявляет — int64 Value = EnumProperty->GetEnum()->GetValueByName(*StringValue);
271       Если (Value == INDEX_NONE)
273         Возвращает false
276       Если (void* ElementPtr = StructDeserializerBackendUtilities::GetPropertyValuePtr(EnumProperty, Outer, Data, ArrayIndex))
278         Вызывает EnumProperty->GetUnderlyingProperty()->SetIntPropertyValue(ElementPtr, Value)
279         Возвращает true
282       Возвращает false
285     Если (FClassProperty* ClassProperty = CastField<FClassProperty>(Property))
287       Возвращает StructDeserializerBackendUtilities::SetPropertyValue(ClassProperty, Outer, Data, ArrayIndex, LoadObject<UClass>(NULL, *StringValue, NULL, LOAD_NoWarn))
290     Если (FSoftClassProperty* SoftClassProperty = CastField<FSoftClassProperty>(Property))
292       Возвращает StructDeserializerBackendUtilities::SetPropertyValue(SoftClassProperty, Outer, Data, ArrayIndex, FSoftObjectPtr(FSoftObjectPath(StringValue)))
295     Если (FObjectProperty* ObjectProperty = CastField<FObjectProperty>(Property))
297       Возвращает StructDeserializerBackendUtilities::SetPropertyValue(ObjectProperty, Outer, Data, ArrayIndex, StaticFindObject(ObjectProperty->PropertyClass, nullptr, *StringValue))
300     Если (FWeakObjectProperty* WeakObjectProperty = CastField<FWeakObjectProperty>(Property))
302       Возвращает StructDeserializerBackendUtilities::SetPropertyValue(WeakObjectProperty, Outer, Data, ArrayIndex, FWeakObjectPtr(StaticFindObject(WeakObjectProperty->PropertyClass, nullptr, *StringValue)))
305     Если (FSoftObjectProperty* SoftObjectProperty = CastField<FSoftObjectProperty>(Property))
307       Возвращает StructDeserializerBackendUtilities::SetPropertyValue(SoftObjectProperty, Outer, Data, ArrayIndex, FSoftObjectPtr(FSoftObjectPath(StringValue)))
310     Вызывает UE_LOGF(LogSerialization, Verbose, "String field %ls with value '%ls' is not supported in FProperty type %ls (%ls)", *Property->GetFName().ToString(), *StringValue, *Property->GetClass()->GetName(), *GetDebugString())
312     Возвращает false
316   Ветка ECborCode::ByteString
318     Вызывает check(bDeserializingByteArray)
321     Объявляет — TArrayView<const uint8> DeserializedByteArray = LastContext.AsByteArray();
322     Вызывает check(DeserializingByteArrayIndex < DeserializedByteArray.Num())
323     Объявляет — uint8 ByteValue = DeserializedByteArray[DeserializingByteArrayIndex++];
325     Если (FByteProperty* ByteProperty = CastField<FByteProperty>(Property))
327       Возвращает StructDeserializerBackendUtilities::SetPropertyValue(ByteProperty, Outer, Data, ArrayIndex, ByteValue)
329     Иначе
329       Если (FInt8Property* Int8Property = CastField<FInt8Property>(Property))
331         Возвращает StructDeserializerBackendUtilities::SetPropertyValue(Int8Property, Outer, Data, ArrayIndex, (int8)ByteValue)
334     Вызывает UE_LOGF(LogSerialization, Verbose, "Error while deserializing field %ls. Unexpected UProperty type %ls. Expected a UByteProperty/UInt8Property to deserialize a TArray<uint8>/TArray<int8>", *Property->GetFName().ToString(), *Property->GetClass()->GetName())
335     Возвращает false
339   Ветка ECborCode::Prim
341     Выбор ветви — switch (LastContext.AdditionalValue())
344       Ветка ECborCode::True
346       Ветка ECborCode::False
348         Объявляет — const FCoreTexts& CoreTexts = FCoreTexts::Get();
350         Если (FBoolProperty* BoolProperty = CastField<FBoolProperty>(Property))
352           Возвращает StructDeserializerBackendUtilities::SetPropertyValue(BoolProperty, Outer, Data, ArrayIndex, LastContext.AsBool())
354         Вызывает UE_LOGF(LogSerialization, Verbose, "Boolean field %ls with value '%ls' is not supported in FProperty type %ls (%ls)", *Property->GetFName().ToString(), LastContext.AsBool() ? *(CoreTexts.True.ToString()) : *(CoreTexts.False.ToString()), *Property->GetClass()->GetName(), *GetDebugString())
355         Возвращает false
358       Ветка ECborCode::Null
359         Возвращает StructDeserializerBackendUtilities::ClearPropertyValue(Property, Outer, Data, ArrayIndex)
361       Ветка ECborCode::Value_4Bytes
363         Если (bIsLWCCompatibilityMode == true && StructSerializationUtilities::IsLWCType(Property->GetOwnerStruct()))
365           Объявляет — FDoubleProperty* DoubleProperty = CastField<FDoubleProperty>(Property);
366           Если (ensureMsgf(DoubleProperty, TEXT("Float field %s with value '%f' from LWC struct type '%s' was expected to be a DoubleProperty but was of type %s (%s)"), *Property->GetFName().ToString(), LastContext.AsFloat(), *Property->GetOwnerStruct()->GetName(), * Property->GetClass()->GetName(), *GetDebugString()))
368             Объявляет — const double DoubleValue = LastContext.AsFloat();
369             Возвращает StructDeserializerBackendUtilities::SetPropertyValue(DoubleProperty, Outer, Data, ArrayIndex, DoubleValue)
372         Иначе
372           Если (FFloatProperty* FloatProperty = CastField<FFloatProperty>(Property))
374             Возвращает StructDeserializerBackendUtilities::SetPropertyValue(FloatProperty, Outer, Data, ArrayIndex, LastContext.AsFloat())
377         Вызывает UE_LOGF(LogSerialization, Verbose, "Float field %ls with value '%f' is not supported in FProperty type %ls (%ls)", *Property->GetFName().ToString(), LastContext.AsFloat(), *Property->GetClass()->GetName(), *GetDebugString())
378         Возвращает false
380       Ветка ECborCode::Value_8Bytes
381         Если (FDoubleProperty* DoubleProperty = CastField<FDoubleProperty>(Property))
383           Возвращает StructDeserializerBackendUtilities::SetPropertyValue(DoubleProperty, Outer, Data, ArrayIndex, LastContext.AsDouble())
385         Вызывает UE_LOGF(LogSerialization, Verbose, "Double field %ls with value '%f' is not supported in FProperty type %ls (%ls)", *Property->GetFName().ToString(), LastContext.AsDouble(), *Property->GetClass()->GetName(), *GetDebugString())
386         Возвращает false
387       Ветка default
388         Вызывает UE_LOGF(LogSerialization, Verbose, "Unsupported primitive type for %ls with value '%f' in FProperty type %ls (%ls)", *Property->GetFName().ToString(), LastContext.AsDouble(), *Property->GetClass()->GetName(), *GetDebugString())
389         Возвращает false
394 Возвращает true
```

<a id="sym-1549794"></a>

## FCborStructDeserializerBackend::ReadPODArray

Source/Runtime/Serialization/Private/Backends/CborStructDeserializerBackend.cpp, строка 397 · function

```
bool FCborStructDeserializerBackend::ReadPODArray(FArrayProperty * ArrayProperty,void * Data)
```

AST · строки 397–415

```
400 Если (bDeserializingByteArray && (CastField<FByteProperty>(ArrayProperty->Inner) || CastField<FInt8Property>(ArrayProperty->Inner)))
403   Объявляет — FScriptArrayHelper ArrayHelper(ArrayProperty, ArrayProperty->template ContainerPtrToValuePtr<void>(Data));
404   Объявляет — TArrayView<const uint8> DeserializedByteArray = LastContext.AsByteArray();
405   Если (DeserializedByteArray.Num())
407     Вызывает ArrayHelper.AddUninitializedValues(DeserializedByteArray.Num())
408     Объявляет — void* ArrayStart = ArrayHelper.GetRawPtr();
409     Вызывает FMemory::Memcpy(ArrayStart, DeserializedByteArray.GetData(), DeserializedByteArray.Num())
411   Записывает в bDeserializingByteArray значение false
412   Возвращает true
414 Возвращает false
```

<a id="sym-1549795"></a>

## FCborStructDeserializerBackend::SkipArray

Source/Runtime/Serialization/Private/Backends/CborStructDeserializerBackend.cpp, строка 417 · function

```
void FCborStructDeserializerBackend::SkipArray()
```

AST · строки 417–428

```
419 Если (bDeserializingByteArray)
421   Вызывает check(DeserializingByteArrayIndex == 0)
422   Записывает в bDeserializingByteArray значение false
424 Иначе
426   Вызывает CborReader.SkipContainer(ECborCode::Array)
```

<a id="sym-1549796"></a>

## FCborStructDeserializerBackend::SkipStructure

Source/Runtime/Serialization/Private/Backends/CborStructDeserializerBackend.cpp, строка 430 · function

```
void FCborStructDeserializerBackend::SkipStructure()
```

Передаёт управление CborReader.SkipContainer с аргументами ECborCode::Map. Сам вызов записан как отдельная инструкция.

AST · строки 430–433

```
432 Вызывает CborReader.SkipContainer(ECborCode::Map)
```

<a id="sym-1549797"></a>

## FCborStructSerializerBackend::FCborStructSerializerBackend

Source/Runtime/Serialization/Private/Backends/CborStructSerializerBackend.cpp, строка 14 · function

```
FCborStructSerializerBackend::FCborStructSerializerBackend(FArchive & InArchive,const EStructSerializerBackendFlags InFlags)
```

AST · строки 14–17

```
15 Инициализирует — : CborWriter(&InArchive, EnumHasAnyFlags(InFlags, EStructSerializerBackendFlags::WriteCborStandardEndianness) ? ECborEndianness::StandardCompliant : ECborEndianness::Platform) , Flags(InFlags)
17 Пустое тело функции.
```

<a id="sym-1549798"></a>

## FCborStructSerializerBackend::~FCborStructSerializerBackend

Source/Runtime/Serialization/Private/Backends/CborStructSerializerBackend.cpp, строка 19 · prototype

```
FCborStructSerializerBackend::~FCborStructSerializerBackend()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1549799"></a>

## FCborStructSerializerBackend::BeginArray

Source/Runtime/Serialization/Private/Backends/CborStructSerializerBackend.cpp, строка 21 · function

```
void FCborStructSerializerBackend::BeginArray(const FStructSerializerState & State)
```

AST · строки 21–63

```
24 Если (EnumHasAnyFlags(Flags, EStructSerializerBackendFlags::WriteByteArrayAsByteStream))
26   Если (FArrayProperty* ArrayProperty = CastField<FArrayProperty>(State.ValueProperty))
28     Если (CastField<FByteProperty>(ArrayProperty->Inner) || CastField<FInt8Property>(ArrayProperty->Inner))
30       Вызывает check(!bSerializingByteArray)
36       Записывает в bSerializingByteArray значение true
42 Если (State.ValueProperty->GetOwner<FArrayProperty>() || State.ValueProperty->GetOwner<FSetProperty>())
47 Иначе
47   Если (State.KeyProperty != nullptr)
49     Объявляет — FString KeyString;
50     Вызывает State.KeyProperty->ExportTextItem_Direct(KeyString, State.KeyData, nullptr, nullptr, PPF_None)
51     Вызывает CborWriter.WriteValue(KeyString)
54   Иначе
56     Вызывает CborWriter.WriteValue(State.ValueProperty->GetName())
59 Если (!bSerializingByteArray)
61   Вызывает CborWriter.WriteContainerStart(ECborCode::Array, -1/*Indefinite*/)
```

<a id="sym-1549800"></a>

## FCborStructSerializerBackend::BeginStructure

Source/Runtime/Serialization/Private/Backends/CborStructSerializerBackend.cpp, строка 65 · function

```
void FCborStructSerializerBackend::BeginStructure(const FStructSerializerState & State)
```

AST · строки 65–97

```
67 Если (State.ValueProperty != nullptr)
70   Если ((State.ValueProperty->ArrayDim > 1 || State.ValueProperty->GetOwner<FArrayProperty>() || State.ValueProperty->GetOwner<FSetProperty>() || (State.ValueProperty->GetOwner<FMapProperty>() && State.KeyProperty == nullptr)) && !EnumHasAnyFlags(State.StateFlags, EStructSerializerStateFlags::WritingContainerElement))
75     Вызывает CborWriter.WriteContainerStart(ECborCode::Map, -1/*Indefinite*/)
78   Иначе
78     Если (State.KeyProperty != nullptr)
80       Объявляет — FString KeyString;
81       Вызывает State.KeyProperty->ExportTextItem_Direct(KeyString, State.KeyData, nullptr, nullptr, PPF_None)
82       Вызывает CborWriter.WriteValue(KeyString)
83       Вызывает CborWriter.WriteContainerStart(ECborCode::Map, -1/*Indefinite*/)
86     Иначе
88       Вызывает CborWriter.WriteValue(State.ValueProperty->GetName())
89       Вызывает CborWriter.WriteContainerStart(ECborCode::Map, -1/*Indefinite*/)
93 Иначе
95   Вызывает CborWriter.WriteContainerStart(ECborCode::Map, -1/*Indefinite*/)
```

<a id="sym-1549801"></a>

## FCborStructSerializerBackend::EndArray

Source/Runtime/Serialization/Private/Backends/CborStructSerializerBackend.cpp, строка 99 · function

```
void FCborStructSerializerBackend::EndArray(const FStructSerializerState & State)
```

AST · строки 99–111

```
101 Если (bSerializingByteArray)
104   Вызывает CborWriter.WriteValue(AccumulatedBytes.GetData(), AccumulatedBytes.Num())
105   Записывает в bSerializingByteArray значение false
107 Иначе
109   Вызывает CborWriter.WriteContainerEnd()
```

<a id="sym-1549802"></a>

## FCborStructSerializerBackend::EndStructure

Source/Runtime/Serialization/Private/Backends/CborStructSerializerBackend.cpp, строка 113 · function

```
void FCborStructSerializerBackend::EndStructure(const FStructSerializerState & State)
```

Передаёт управление CborWriter.WriteContainerEnd без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 113–116

```
115 Вызывает CborWriter.WriteContainerEnd()
```

<a id="sym-1549803"></a>

## FCborStructSerializerBackend::WriteComment

Source/Runtime/Serialization/Private/Backends/CborStructSerializerBackend.cpp, строка 118 · function

```
void FCborStructSerializerBackend::WriteComment(const FString & Comment)
```

AST · строки 118–121

```
119 Пустое тело функции.
```

<a id="sym-1549804"></a>

## CborStructSerializerBackend::WritePropertyValue

Source/Runtime/Serialization/Private/Backends/CborStructSerializerBackend.cpp, строка 127 · function

```
void CborStructSerializerBackend::WritePropertyValue(FCborWriter & CborWriter,const FStructSerializerState & State,const ValueType & Value)
```

AST · строки 127–152

```
130 Если ((State.ValueProperty == nullptr) || ((State.ValueProperty->ArrayDim > 1 || State.ValueProperty->GetOwner<FArrayProperty>() || State.ValueProperty->GetOwner<FSetProperty>() || (State.ValueProperty->GetOwner<FMapProperty>() && State.KeyProperty == nullptr)) && !EnumHasAnyFlags(State.StateFlags, EStructSerializerStateFlags::WritingContainerElement)))
136   Вызывает CborWriter.WriteValue(Value)
139 Иначе
139   Если (State.KeyProperty != nullptr)
141     Объявляет — FString KeyString;
142     Вызывает State.KeyProperty->ExportTextItem_Direct(KeyString, State.KeyData, nullptr, nullptr, PPF_None)
143     Вызывает CborWriter.WriteValue(KeyString)
144     Вызывает CborWriter.WriteValue(Value)
147   Иначе
149     Вызывает CborWriter.WriteValue(State.ValueProperty->GetName())
150     Вызывает CborWriter.WriteValue(Value)
```

<a id="sym-1549805"></a>

## CborStructSerializerBackend::WriteNull

Source/Runtime/Serialization/Private/Backends/CborStructSerializerBackend.cpp, строка 155 · function

```
void CborStructSerializerBackend::WriteNull(FCborWriter & CborWriter,const FStructSerializerState & State)
```

AST · строки 155–177

```
157 Если ((State.ValueProperty == nullptr) || ((State.ValueProperty->ArrayDim > 1 || State.ValueProperty->GetOwner<FArrayProperty>() || State.ValueProperty->GetOwner<FSetProperty>() || (State.ValueProperty->GetOwner<FMapProperty>() && State.KeyProperty == nullptr)) && !EnumHasAnyFlags(State.StateFlags, EStructSerializerStateFlags::WritingContainerElement)))
163   Вызывает CborWriter.WriteNull()
165 Иначе
165   Если (State.KeyProperty != nullptr)
167     Объявляет — FString KeyString;
168     Вызывает State.KeyProperty->ExportTextItem_Direct(KeyString, State.KeyData, nullptr, nullptr, PPF_None)
169     Вызывает CborWriter.WriteValue(KeyString)
170     Вызывает CborWriter.WriteNull()
172   Иначе
174     Вызывает CborWriter.WriteValue(State.ValueProperty->GetName())
175     Вызывает CborWriter.WriteNull()
```

<a id="sym-1549806"></a>

## FCborStructSerializerBackend::WriteProperty

Source/Runtime/Serialization/Private/Backends/CborStructSerializerBackend.cpp, строка 180 · function

```
void FCborStructSerializerBackend::WriteProperty(const FStructSerializerState & State,int32 ArrayIndex)
```

AST · строки 180–336

```
182 Объявляет — using namespace CborStructSerializerBackend;
185 Если (State.FieldType == FBoolProperty::StaticClass())
187   Вызывает WritePropertyValue(CborWriter, State, CastFieldChecked<FBoolProperty>(State.ValueProperty)->GetPropertyValue_InContainer(State.ValueData, ArrayIndex))
191 Иначе
191   Если (State.FieldType == FEnumProperty::StaticClass())
193     Объявляет — FEnumProperty* EnumProperty = CastFieldChecked<FEnumProperty>(State.ValueProperty);
195     Вызывает WritePropertyValue(CborWriter, State, EnumProperty->GetEnum()->GetNameStringByValue(EnumProperty->GetUnderlyingProperty()->GetSignedIntPropertyValue(EnumProperty->ContainerPtrToValuePtr<void>(State.ValueData, ArrayIndex))))
197   Иначе
197     Если (State.FieldType == FByteProperty::StaticClass())
199       Объявляет — FByteProperty* ByteProperty = CastFieldChecked<FByteProperty>(State.ValueProperty);
201       Если (ByteProperty->IsEnum())
203         Вызывает WritePropertyValue(CborWriter, State, ByteProperty->Enum->GetNameStringByValue(ByteProperty->GetPropertyValue_InContainer(State.ValueData, ArrayIndex)))
205       Иначе
205         Если (bSerializingByteArray)
207           Вызывает AccumulatedBytes.Add(ByteProperty->GetPropertyValue_InContainer(State.ValueData, ArrayIndex))
209         Иначе
211           Вызывает WritePropertyValue(CborWriter, State, (int64)ByteProperty->GetPropertyValue_InContainer(State.ValueData, ArrayIndex))
216     Иначе
216       Если (State.FieldType == FDoubleProperty::StaticClass())
218         Если (EnumHasAnyFlags(Flags, EStructSerializerBackendFlags::WriteLWCTypesAsFloats) && StructSerializationUtilities::IsLWCType(State.ValueProperty->GetOwnerStruct()))
220           Объявляет — const double Value = CastFieldChecked<FDoubleProperty>(State.ValueProperty)->GetPropertyValue_InContainer(State.ValueData, ArrayIndex);
221           Вызывает WritePropertyValue(CborWriter, State, static_cast<float>(Value))
223         Иначе
225           Вызывает WritePropertyValue(CborWriter, State, CastFieldChecked<FDoubleProperty>(State.ValueProperty)->GetPropertyValue_InContainer(State.ValueData, ArrayIndex))
228       Иначе
228         Если (State.FieldType == FFloatProperty::StaticClass())
230           Вызывает WritePropertyValue(CborWriter, State, CastFieldChecked<FFloatProperty>(State.ValueProperty)->GetPropertyValue_InContainer(State.ValueData, ArrayIndex))
234         Иначе
234           Если (State.FieldType == FIntProperty::StaticClass())
236             Вызывает WritePropertyValue(CborWriter, State, (int64)CastFieldChecked<FIntProperty>(State.ValueProperty)->GetPropertyValue_InContainer(State.ValueData, ArrayIndex))
238           Иначе
238             Если (State.FieldType == FInt8Property::StaticClass())
240               Объявляет — int8 Value = CastFieldChecked<FInt8Property>(State.ValueProperty)->GetPropertyValue_InContainer(State.ValueData, ArrayIndex);
241               Если (bSerializingByteArray)
243                 Вызывает AccumulatedBytes.Add(Value)
245               Иначе
247                 Вызывает WritePropertyValue(CborWriter, State, (int64)Value)
250             Иначе
250               Если (State.FieldType == FInt16Property::StaticClass())
252                 Вызывает WritePropertyValue(CborWriter, State, (int64)CastFieldChecked<FInt16Property>(State.ValueProperty)->GetPropertyValue_InContainer(State.ValueData, ArrayIndex))
254               Иначе
254                 Если (State.FieldType == FInt64Property::StaticClass())
256                   Вызывает WritePropertyValue(CborWriter, State, (int64)CastFieldChecked<FInt64Property>(State.ValueProperty)->GetPropertyValue_InContainer(State.ValueData, ArrayIndex))
260                 Иначе
260                   Если (State.FieldType == FUInt16Property::StaticClass())
262                     Вызывает WritePropertyValue(CborWriter, State, (int64)CastFieldChecked<FUInt16Property>(State.ValueProperty)->GetPropertyValue_InContainer(State.ValueData, ArrayIndex))
264                   Иначе
264                     Если (State.FieldType == FUInt32Property::StaticClass())
266                       Вызывает WritePropertyValue(CborWriter, State, (int64)CastFieldChecked<FUInt32Property>(State.ValueProperty)->GetPropertyValue_InContainer(State.ValueData, ArrayIndex))
268                     Иначе
268                       Если (State.FieldType == FUInt64Property::StaticClass())
270                         Вызывает WritePropertyValue(CborWriter, State, (int64)CastFieldChecked<FUInt64Property>(State.ValueProperty)->GetPropertyValue_InContainer(State.ValueData, ArrayIndex))
274                       Иначе
274                         Если (State.FieldType == FNameProperty::StaticClass())
276                           Вызывает WritePropertyValue(CborWriter, State, CastFieldChecked<FNameProperty>(State.ValueProperty)->GetPropertyValue_InContainer(State.ValueData, ArrayIndex).ToString())
278                         Иначе
278                           Если (State.FieldType == FStrProperty::StaticClass())
280                             Вызывает WritePropertyValue(CborWriter, State, CastFieldChecked<FStrProperty>(State.ValueProperty)->GetPropertyValue_InContainer(State.ValueData, ArrayIndex))
282                           Иначе
282                             Если (State.FieldType == FAnsiStrProperty::StaticClass())
284                               Вызывает WritePropertyValue(CborWriter, State, CastFieldChecked<FAnsiStrProperty>(State.ValueProperty)->GetPropertyValue_InContainer(State.ValueData, ArrayIndex))
286                             Иначе
286                               Если (State.FieldType == FUtf8StrProperty::StaticClass())
288                                 Вызывает WritePropertyValue(CborWriter, State, CastFieldChecked<FUtf8StrProperty>(State.ValueProperty)->GetPropertyValue_InContainer(State.ValueData, ArrayIndex))
290                               Иначе
290                                 Если (State.FieldType == FTextProperty::StaticClass())
292                                   Объявляет — const FText& TextValue = CastFieldChecked<FTextProperty>(State.ValueProperty)->GetPropertyValue_InContainer(State.ValueData, ArrayIndex);
293                                   Если (EnumHasAnyFlags(Flags, EStructSerializerBackendFlags::WriteTextAsComplexString))
295                                     Объявляет — FString TextValueString;
296                                     Вызывает FTextStringHelper::WriteToBuffer(TextValueString, TextValue)
297                                     Вызывает WritePropertyValue(CborWriter, State, TextValueString)
299                                   Иначе
301                                     Вызывает WritePropertyValue(CborWriter, State, TextValue.ToString())
306                                 Иначе
306                                   Если (State.FieldType == FSoftClassProperty::StaticClass())
308                                     Объявляет — FSoftObjectPtr const& Value = CastFieldChecked<FSoftClassProperty>(State.ValueProperty)->GetPropertyValue_InContainer(State.ValueData, ArrayIndex);
309                                     Вызывает WritePropertyValue(CborWriter, State, Value.ToString())
311                                   Иначе
311                                     Если (State.FieldType == FWeakObjectProperty::StaticClass())
313                                       Объявляет — FWeakObjectPtr const& Value = CastFieldChecked<FWeakObjectProperty>(State.ValueProperty)->GetPropertyValue_InContainer(State.ValueData, ArrayIndex);
314                                       Вызывает WritePropertyValue(CborWriter, State, Value.IsValid() ? Value.Get()->GetPathName() : FString())
316                                     Иначе
316                                       Если (State.FieldType == FSoftObjectProperty::StaticClass())
318                                         Объявляет — FSoftObjectPtr const& Value = CastFieldChecked<FSoftObjectProperty>(State.ValueProperty)->GetPropertyValue_InContainer(State.ValueData, ArrayIndex);
319                                         Вызывает WritePropertyValue(CborWriter, State, Value.ToString())
321                                       Иначе
321                                         Если (FObjectProperty* ObjectProperty = CastField<FObjectProperty>(State.ValueProperty))
326                                           Объявляет — UObject* const Value = ObjectProperty->GetObjectPropertyValue_InContainer(State.ValueData, ArrayIndex);
327                                           Вызывает WritePropertyValue(CborWriter, State, Value ? Value->GetPathName() : FString())
331                                         Иначе
333                                           Вызывает UE_LOGF(LogSerialization, Verbose, "FCborStructSerializerBackend: Property %ls cannot be serialized, because its type (%ls) is not supported", *State.ValueProperty->GetFName().ToString(), *State.ValueType->GetFName().ToString())
```

<a id="sym-1549807"></a>

## FCborStructSerializerBackend::WritePODArray

Source/Runtime/Serialization/Private/Backends/CborStructSerializerBackend.cpp, строка 338 · function

```
bool FCborStructSerializerBackend::WritePODArray(const FStructSerializerState & State)
```

AST · строки 338–352

```
340 Объявляет — FArrayProperty* ArrayProperty = CastField<FArrayProperty>(State.ValueProperty);
341 Если (bSerializingByteArray && ArrayProperty && (CastField<FByteProperty>(ArrayProperty->Inner) || CastField<FInt8Property>(ArrayProperty->Inner)))
345   Объявляет — FScriptArrayHelper ArrayHelper(ArrayProperty, ArrayProperty->ContainerPtrToValuePtr<void>(State.ValueData));
347   Вызывает CborWriter.WriteValue(ArrayHelper.GetRawPtr(), ArrayHelper.Num())
348   Записывает в bSerializingByteArray значение false
349   Возвращает true
351 Возвращает false
```

<a id="sym-1549808"></a>

## FJsonStructDeserializerBackend::GetCurrentPropertyName

Source/Runtime/Serialization/Private/Backends/JsonStructDeserializerBackend.cpp, строка 13 · function

```
const FString & FJsonStructDeserializerBackend::GetCurrentPropertyName() const
```

Возвращает результат JsonReader->GetIdentifier без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 13–16

```
15 Возвращает JsonReader->GetIdentifier()
```

<a id="sym-1549809"></a>

## FJsonStructDeserializerBackend::GetDebugString

Source/Runtime/Serialization/Private/Backends/JsonStructDeserializerBackend.cpp, строка 19 · function

```
FString FJsonStructDeserializerBackend::GetDebugString() const
```

AST · строки 19–22

```
21 Возвращает FString::Printf(TEXT("Line: %u, Ch: %u"), JsonReader->GetLineNumber(), JsonReader->GetCharacterNumber())
```

<a id="sym-1549810"></a>

## FJsonStructDeserializerBackend::GetLastErrorMessage

Source/Runtime/Serialization/Private/Backends/JsonStructDeserializerBackend.cpp, строка 25 · function

```
const FString & FJsonStructDeserializerBackend::GetLastErrorMessage() const
```

Возвращает результат JsonReader->GetErrorMessage без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 25–28

```
27 Возвращает JsonReader->GetErrorMessage()
```

<a id="sym-1549811"></a>

## FJsonStructDeserializerBackend::GetNextToken

Source/Runtime/Serialization/Private/Backends/JsonStructDeserializerBackend.cpp, строка 31 · function

```
bool FJsonStructDeserializerBackend::GetNextToken(EStructDeserializerBackendTokens & OutToken)
```

AST · строки 31–74

```
33 Если (!JsonReader->ReadNext(LastNotation))
35   Возвращает false
38 Выбор ветви — switch (LastNotation)
40   Ветка EJsonNotation::ArrayEnd
41     Записывает в OutToken значение EStructDeserializerBackendTokens::ArrayEnd
42     Выходит из ближайшего цикла или switch — break;
44   Ветка EJsonNotation::ArrayStart
45     Записывает в OutToken значение EStructDeserializerBackendTokens::ArrayStart
46     Выходит из ближайшего цикла или switch — break;
48   Ветка EJsonNotation::Boolean
49   Ветка EJsonNotation::Null
50   Ветка EJsonNotation::Number
51   Ветка EJsonNotation::String
53     Записывает в OutToken значение EStructDeserializerBackendTokens::Property
55     Выходит из ближайшего цикла или switch — break;
57   Ветка EJsonNotation::Error
58     Записывает в OutToken значение EStructDeserializerBackendTokens::Error
59     Выходит из ближайшего цикла или switch — break;
61   Ветка EJsonNotation::ObjectEnd
62     Записывает в OutToken значение EStructDeserializerBackendTokens::StructureEnd
63     Выходит из ближайшего цикла или switch — break;
65   Ветка EJsonNotation::ObjectStart
66     Записывает в OutToken значение EStructDeserializerBackendTokens::StructureStart
67     Выходит из ближайшего цикла или switch — break;
69   Ветка default
70     Записывает в OutToken значение EStructDeserializerBackendTokens::None
73 Возвращает true
```

<a id="sym-1549812"></a>

## FJsonStructDeserializerBackend::ReadProperty

Source/Runtime/Serialization/Private/Backends/JsonStructDeserializerBackend.cpp, строка 77 · function

```
bool FJsonStructDeserializerBackend::ReadProperty(FProperty * Property,FProperty * Outer,void * Data,int32 ArrayIndex)
```

AST · строки 77–292

```
79 Выбор ветви — switch (LastNotation)
82   Ветка EJsonNotation::Boolean
84     Объявляет — bool BoolValue = JsonReader->GetValueAsBoolean();
86     Если (FBoolProperty* BoolProperty = CastField<FBoolProperty>(Property))
88       Возвращает StructDeserializerBackendUtilities::SetPropertyValue(BoolProperty, Outer, Data, ArrayIndex, BoolValue)
91     Объявляет — const FCoreTexts& CoreTexts = FCoreTexts::Get();
93     Вызывает UE_LOGF(LogSerialization, Verbose, "Boolean field %ls with value '%ls' is not supported in FProperty type %ls (%ls)", *Property->GetFName().ToString(), BoolValue ? *(CoreTexts.True.ToString()) : *(CoreTexts.False.ToString()), *Property->GetClass()->GetName(), *GetDebugString())
95     Возвращает false
99   Ветка EJsonNotation::Number
101     Объявляет — const FString& NumericValueString = JsonReader->GetValueAsNumberString();
103     Если (FByteProperty* ByteProperty = CastField<FByteProperty>(Property))
105       Объявляет — int8 NumericValue = 0;
106       Если (LexTryParseString(NumericValue, *NumericValueString))
108         Возвращает StructDeserializerBackendUtilities::SetPropertyValue(ByteProperty, Outer, Data, ArrayIndex, NumericValue)
112     Если (FDoubleProperty* DoubleProperty = CastField<FDoubleProperty>(Property))
114       Объявляет — double NumericValue = 0;
115       Если (LexTryParseString(NumericValue, *NumericValueString))
117         Возвращает StructDeserializerBackendUtilities::SetPropertyValue(DoubleProperty, Outer, Data, ArrayIndex, NumericValue)
121     Если (FFloatProperty* FloatProperty = CastField<FFloatProperty>(Property))
123       Объявляет — float NumericValue = 0;
124       Если (LexTryParseString(NumericValue, *NumericValueString))
126         Возвращает StructDeserializerBackendUtilities::SetPropertyValue(FloatProperty, Outer, Data, ArrayIndex, NumericValue)
130     Если (FIntProperty* IntProperty = CastField<FIntProperty>(Property))
132       Объявляет — int32 NumericValue = 0;
133       Если (LexTryParseString(NumericValue, *NumericValueString))
135         Возвращает StructDeserializerBackendUtilities::SetPropertyValue(IntProperty, Outer, Data, ArrayIndex, NumericValue)
139     Если (FUInt32Property* UInt32Property = CastField<FUInt32Property>(Property))
141       Объявляет — uint32 NumericValue = 0;
142       Если (LexTryParseString(NumericValue, *NumericValueString))
144         Возвращает StructDeserializerBackendUtilities::SetPropertyValue(UInt32Property, Outer, Data, ArrayIndex, NumericValue)
148     Если (FInt16Property* Int16Property = CastField<FInt16Property>(Property))
150       Объявляет — int16 NumericValue = 0;
151       Если (LexTryParseString(NumericValue, *NumericValueString))
153         Возвращает StructDeserializerBackendUtilities::SetPropertyValue(Int16Property, Outer, Data, ArrayIndex, NumericValue)
157     Если (FUInt16Property* FInt16Property = CastField<FUInt16Property>(Property))
159       Объявляет — uint16 NumericValue = 0;
160       Если (LexTryParseString(NumericValue, *NumericValueString))
162         Возвращает StructDeserializerBackendUtilities::SetPropertyValue(FInt16Property, Outer, Data, ArrayIndex, NumericValue)
166     Если (FInt64Property* Int64Property = CastField<FInt64Property>(Property))
168       Объявляет — int64 NumericValue = 0;
169       Если (LexTryParseString(NumericValue, *NumericValueString))
171         Возвращает StructDeserializerBackendUtilities::SetPropertyValue(Int64Property, Outer, Data, ArrayIndex, NumericValue)
175     Если (FUInt64Property* FInt64Property = CastField<FUInt64Property>(Property))
177       Объявляет — uint64 NumericValue = 0;
178       Если (LexTryParseString(NumericValue, *NumericValueString))
180         Возвращает StructDeserializerBackendUtilities::SetPropertyValue(FInt64Property, Outer, Data, ArrayIndex, NumericValue)
184     Если (FInt8Property* Int8Property = CastField<FInt8Property>(Property))
186       Объявляет — int8 NumericValue = 0;
187       Если (LexTryParseString(NumericValue, *NumericValueString))
189         Возвращает StructDeserializerBackendUtilities::SetPropertyValue(Int8Property, Outer, Data, ArrayIndex, NumericValue)
193     Вызывает UE_LOGF(LogSerialization, Verbose, "Numeric field %ls with value '%ls' is not supported in FProperty type %ls (%ls)", *Property->GetFName().ToString(), *NumericValueString, *Property->GetClass()->GetName(), *GetDebugString())
195     Возвращает false
199   Ветка EJsonNotation::Null
200     Возвращает StructDeserializerBackendUtilities::ClearPropertyValue(Property, Outer, Data, ArrayIndex)
203   Ветка EJsonNotation::String
205     Объявляет — const FString& StringValue = JsonReader->GetValueAsString();
207     Если (FStrProperty* StrProperty = CastField<FStrProperty>(Property))
209       Возвращает StructDeserializerBackendUtilities::SetPropertyValue(StrProperty, Outer, Data, ArrayIndex, StringValue)
212     Если (FNameProperty* NameProperty = CastField<FNameProperty>(Property))
214       Возвращает StructDeserializerBackendUtilities::SetPropertyValue(NameProperty, Outer, Data, ArrayIndex, FName(*StringValue))
217     Если (FTextProperty* TextProperty = CastField<FTextProperty>(Property))
219       Объявляет — FText TextValue;
220       Если (!FTextStringHelper::ReadFromBuffer(*StringValue, TextValue))
222         Записывает в TextValue значение FText::FromString(StringValue)
224       Возвращает StructDeserializerBackendUtilities::SetPropertyValue(TextProperty, Outer, Data, ArrayIndex, TextValue)
227     Если (FByteProperty* ByteProperty = CastField<FByteProperty>(Property))
229       Если (!ByteProperty->Enum)
231         Возвращает false
234       Объявляет — int64 Value = ByteProperty->Enum->GetValueByName(*StringValue);
235       Если (Value == INDEX_NONE)
237         Возвращает false
240       Возвращает StructDeserializerBackendUtilities::SetPropertyValue(ByteProperty, Outer, Data, ArrayIndex, (uint8)Value)
243     Если (FEnumProperty* EnumProperty = CastField<FEnumProperty>(Property))
245       Объявляет — int64 Value = EnumProperty->GetEnum()->GetValueByName(*StringValue);
246       Если (Value == INDEX_NONE)
248         Возвращает false
251       Если (void* ElementPtr = StructDeserializerBackendUtilities::GetPropertyValuePtr(EnumProperty, Outer, Data, ArrayIndex))
253         Вызывает EnumProperty->GetUnderlyingProperty()->SetIntPropertyValue(ElementPtr, Value)
254         Возвращает true
257       Возвращает false
260     Если (FClassProperty* ClassProperty = CastField<FClassProperty>(Property))
262       Возвращает StructDeserializerBackendUtilities::SetPropertyValue(ClassProperty, Outer, Data, ArrayIndex, LoadObject<UClass>(nullptr, *StringValue, nullptr, LOAD_NoWarn))
265     Если (FSoftClassProperty* SoftClassProperty = CastField<FSoftClassProperty>(Property))
267       Возвращает StructDeserializerBackendUtilities::SetPropertyValue(SoftClassProperty, Outer, Data, ArrayIndex, FSoftObjectPtr(LoadObject<UClass>(nullptr, *StringValue, nullptr, LOAD_NoWarn)))
270     Если (FObjectProperty* ObjectProperty = CastField<FObjectProperty>(Property))
272       Возвращает StructDeserializerBackendUtilities::SetPropertyValue(ObjectProperty, Outer, Data, ArrayIndex, StaticFindObject(ObjectProperty->PropertyClass, nullptr, *StringValue))
275     Если (FWeakObjectProperty* WeakObjectProperty = CastField<FWeakObjectProperty>(Property))
277       Возвращает StructDeserializerBackendUtilities::SetPropertyValue(WeakObjectProperty, Outer, Data, ArrayIndex, FWeakObjectPtr(StaticFindObject(WeakObjectProperty->PropertyClass, nullptr, *StringValue)))
280     Если (FSoftObjectProperty* SoftObjectProperty = CastField<FSoftObjectProperty>(Property))
282       Возвращает StructDeserializerBackendUtilities::SetPropertyValue(SoftObjectProperty, Outer, Data, ArrayIndex, FSoftObjectPtr(FSoftObjectPath(StringValue)))
285     Вызывает UE_LOGF(LogSerialization, Verbose, "String field %ls with value '%ls' is not supported in FProperty type %ls (%ls)", *Property->GetFName().ToString(), *StringValue, *Property->GetClass()->GetName(), *GetDebugString())
287     Возвращает false
291 Возвращает true
```

<a id="sym-1549813"></a>

## FJsonStructDeserializerBackend::SkipArray

Source/Runtime/Serialization/Private/Backends/JsonStructDeserializerBackend.cpp, строка 295 · function

```
void FJsonStructDeserializerBackend::SkipArray()
```

Передаёт управление JsonReader->SkipArray без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 295–298

```
297 Вызывает JsonReader->SkipArray()
```

<a id="sym-1549814"></a>

## FJsonStructDeserializerBackend::SkipStructure

Source/Runtime/Serialization/Private/Backends/JsonStructDeserializerBackend.cpp, строка 301 · function

```
void FJsonStructDeserializerBackend::SkipStructure()
```

Передаёт управление JsonReader->SkipObject без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 301–304

```
303 Вызывает JsonReader->SkipObject()
```

<a id="sym-1549815"></a>

## FJsonStructSerializerBackend::BeginArray

Source/Runtime/Serialization/Private/Backends/JsonStructSerializerBackend.cpp, строка 14 · function

```
void FJsonStructSerializerBackend::BeginArray(const FStructSerializerState & State)
```

AST · строки 14–30

```
16 Если (State.ValueProperty->GetOwner<FArrayProperty>())
18   Вызывает JsonWriter->WriteArrayStart()
20 Иначе
20   Если (State.KeyProperty != nullptr)
22     Объявляет — FString KeyString;
23     Вызывает State.KeyProperty->ExportTextItem_Direct(KeyString, State.KeyData, nullptr, nullptr, PPF_None)
24     Вызывает JsonWriter->WriteArrayStart(KeyString)
26   Иначе
28     Вызывает JsonWriter->WriteArrayStart(State.ValueProperty->GetName())
```

<a id="sym-1549816"></a>

## FJsonStructSerializerBackend::BeginStructure

Source/Runtime/Serialization/Private/Backends/JsonStructSerializerBackend.cpp, строка 33 · function

```
void FJsonStructSerializerBackend::BeginStructure(const FStructSerializerState & State)
```

AST · строки 33–60

```
35 Если (State.ValueProperty != nullptr)
38   Если ((State.ValueProperty->ArrayDim > 1 || State.ValueProperty->GetOwner<FArrayProperty>() || State.ValueProperty->GetOwner<FSetProperty>() || (State.ValueProperty->GetOwner<FMapProperty>() && State.KeyProperty == nullptr)) && !EnumHasAnyFlags(State.StateFlags, EStructSerializerStateFlags::WritingContainerElement))
43     Вызывает JsonWriter->WriteObjectStart()
45   Иначе
45     Если (State.KeyProperty != nullptr)
47       Объявляет — FString KeyString;
48       Вызывает State.KeyProperty->ExportTextItem_Direct(KeyString, State.KeyData, nullptr, nullptr, PPF_None)
49       Вызывает JsonWriter->WriteObjectStart(KeyString)
51     Иначе
53       Вызывает JsonWriter->WriteObjectStart(State.ValueProperty->GetName())
56 Иначе
58   Вызывает JsonWriter->WriteObjectStart()
```

<a id="sym-1549817"></a>

## FJsonStructSerializerBackend::EndArray

Source/Runtime/Serialization/Private/Backends/JsonStructSerializerBackend.cpp, строка 63 · function

```
void FJsonStructSerializerBackend::EndArray(const FStructSerializerState &)
```

Передаёт управление JsonWriter->WriteArrayEnd без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 63–66

```
65 Вызывает JsonWriter->WriteArrayEnd()
```

<a id="sym-1549818"></a>

## FJsonStructSerializerBackend::EndStructure

Source/Runtime/Serialization/Private/Backends/JsonStructSerializerBackend.cpp, строка 69 · function

```
void FJsonStructSerializerBackend::EndStructure(const FStructSerializerState &)
```

Передаёт управление JsonWriter->WriteObjectEnd без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 69–72

```
71 Вызывает JsonWriter->WriteObjectEnd()
```

<a id="sym-1549819"></a>

## FJsonStructSerializerBackend::WriteComment

Source/Runtime/Serialization/Private/Backends/JsonStructSerializerBackend.cpp, строка 75 · function

```
void FJsonStructSerializerBackend::WriteComment(const FString & Comment)
```

AST · строки 75–78

```
76 Пустое тело функции.
```

<a id="sym-1549820"></a>

## FJsonStructSerializerBackend::WriteProperty

Source/Runtime/Serialization/Private/Backends/JsonStructSerializerBackend.cpp, строка 81 · function

```
void FJsonStructSerializerBackend::WriteProperty(const FStructSerializerState & State,int32 ArrayIndex)
```

AST · строки 81–206

```
84 Если (State.FieldType == FBoolProperty::StaticClass())
86   Вызывает WritePropertyValue(State, CastFieldChecked<FBoolProperty>(State.ValueProperty)->GetPropertyValue_InContainer(State.ValueData, ArrayIndex))
90 Иначе
90   Если (State.FieldType == FEnumProperty::StaticClass())
92     Объявляет — FEnumProperty* EnumProperty = CastFieldChecked<FEnumProperty>(State.ValueProperty);
94     Вызывает WritePropertyValue(State, EnumProperty->GetEnum()->GetNameStringByValue(EnumProperty->GetUnderlyingProperty()->GetSignedIntPropertyValue(EnumProperty->ContainerPtrToValuePtr<void>(State.ValueData, ArrayIndex))))
96   Иначе
96     Если (State.FieldType == FByteProperty::StaticClass())
98       Объявляет — FByteProperty* ByteProperty = CastFieldChecked<FByteProperty>(State.ValueProperty);
100       Если (ByteProperty->IsEnum())
102         Вызывает WritePropertyValue(State, ByteProperty->Enum->GetNameStringByValue(ByteProperty->GetPropertyValue_InContainer(State.ValueData, ArrayIndex)))
104       Иначе
106         Вызывает WritePropertyValue(State, ByteProperty->GetPropertyValue_InContainer(State.ValueData, ArrayIndex))
111     Иначе
111       Если (State.FieldType == FDoubleProperty::StaticClass())
113         Вызывает WritePropertyValue(State, CastFieldChecked<FDoubleProperty>(State.ValueProperty)->GetPropertyValue_InContainer(State.ValueData, ArrayIndex))
115       Иначе
115         Если (State.FieldType == FFloatProperty::StaticClass())
117           Вызывает WritePropertyValue(State, CastFieldChecked<FFloatProperty>(State.ValueProperty)->GetPropertyValue_InContainer(State.ValueData, ArrayIndex))
121         Иначе
121           Если (State.FieldType == FIntProperty::StaticClass())
123             Вызывает WritePropertyValue(State, CastFieldChecked<FIntProperty>(State.ValueProperty)->GetPropertyValue_InContainer(State.ValueData, ArrayIndex))
125           Иначе
125             Если (State.FieldType == FInt8Property::StaticClass())
127               Вызывает WritePropertyValue(State, CastFieldChecked<FInt8Property>(State.ValueProperty)->GetPropertyValue_InContainer(State.ValueData, ArrayIndex))
129             Иначе
129               Если (State.FieldType == FInt16Property::StaticClass())
131                 Вызывает WritePropertyValue(State, CastFieldChecked<FInt16Property>(State.ValueProperty)->GetPropertyValue_InContainer(State.ValueData, ArrayIndex))
133               Иначе
133                 Если (State.FieldType == FInt64Property::StaticClass())
135                   Вызывает WritePropertyValue(State, CastFieldChecked<FInt64Property>(State.ValueProperty)->GetPropertyValue_InContainer(State.ValueData, ArrayIndex))
139                 Иначе
139                   Если (State.FieldType == FUInt16Property::StaticClass())
141                     Вызывает WritePropertyValue(State, CastFieldChecked<FUInt16Property>(State.ValueProperty)->GetPropertyValue_InContainer(State.ValueData, ArrayIndex))
143                   Иначе
143                     Если (State.FieldType == FUInt32Property::StaticClass())
145                       Вызывает WritePropertyValue(State, CastFieldChecked<FUInt32Property>(State.ValueProperty)->GetPropertyValue_InContainer(State.ValueData, ArrayIndex))
147                     Иначе
147                       Если (State.FieldType == FUInt64Property::StaticClass())
149                         Вызывает WritePropertyValue(State, CastFieldChecked<FUInt64Property>(State.ValueProperty)->GetPropertyValue_InContainer(State.ValueData, ArrayIndex))
153                       Иначе
153                         Если (State.FieldType == FNameProperty::StaticClass())
155                           Вызывает WritePropertyValue(State, CastFieldChecked<FNameProperty>(State.ValueProperty)->GetPropertyValue_InContainer(State.ValueData, ArrayIndex).ToString())
157                         Иначе
157                           Если (State.FieldType == FStrProperty::StaticClass())
159                             Вызывает WritePropertyValue(State, CastFieldChecked<FStrProperty>(State.ValueProperty)->GetPropertyValue_InContainer(State.ValueData, ArrayIndex))
161                           Иначе
161                             Если (State.FieldType == FTextProperty::StaticClass())
163                               Объявляет — const FText& TextValue = CastFieldChecked<FTextProperty>(State.ValueProperty)->GetPropertyValue_InContainer(State.ValueData, ArrayIndex);
164                               Если (EnumHasAnyFlags(Flags, EStructSerializerBackendFlags::WriteTextAsComplexString))
166                                 Объявляет — FString TextValueString;
167                                 Вызывает FTextStringHelper::WriteToBuffer(TextValueString, TextValue)
168                                 Вызывает WritePropertyValue(State, TextValueString)
170                               Иначе
172                                 Вызывает WritePropertyValue(State, TextValue.ToString())
177                             Иначе
177                               Если (State.FieldType == FSoftClassProperty::StaticClass())
179                                 Объявляет — FSoftObjectPtr const& Value = CastFieldChecked<FSoftClassProperty>(State.ValueProperty)->GetPropertyValue_InContainer(State.ValueData, ArrayIndex);
180                                 Вызывает WritePropertyValue(State, Value.IsValid() ? Value->GetPathName() : FString())
182                               Иначе
182                                 Если (State.FieldType == FWeakObjectProperty::StaticClass())
184                                   Объявляет — FWeakObjectPtr const& Value = CastFieldChecked<FWeakObjectProperty>(State.ValueProperty)->GetPropertyValue_InContainer(State.ValueData, ArrayIndex);
185                                   Вызывает WritePropertyValue(State, Value.IsValid() ? Value.Get()->GetPathName() : FString())
187                                 Иначе
187                                   Если (State.FieldType == FSoftObjectProperty::StaticClass())
189                                     Объявляет — FSoftObjectPtr const& Value = CastFieldChecked<FSoftObjectProperty>(State.ValueProperty)->GetPropertyValue_InContainer(State.ValueData, ArrayIndex);
190                                     Вызывает WritePropertyValue(State, Value.ToString())
192                                   Иначе
192                                     Если (FObjectProperty* ObjectProperty = CastField<FObjectProperty>(State.ValueProperty))
197                                       Объявляет — UObject* const Value = ObjectProperty->GetObjectPropertyValue_InContainer(State.ValueData, ArrayIndex);
198                                       Вызывает WritePropertyValue(State, Value ? Value->GetPathName() : FString())
202                                     Иначе
204                                       Вызывает UE_LOGF(LogSerialization, Verbose, "FJsonStructSerializerBackend: Property %ls cannot be serialized, because its type (%ls) is not supported", *State.ValueProperty->GetFName().ToString(), *State.ValueType->GetFName().ToString())
```

<a id="sym-1549821"></a>

## FJsonStructSerializerBackend::WritePODArray

Source/Runtime/Serialization/Private/Backends/JsonStructSerializerBackend.cpp, строка 208 · function

```
bool FJsonStructSerializerBackend::WritePODArray(const FStructSerializerState & State)
```

AST · строки 208–243

```
210 Если (State.ElementIndex != INDEX_NONE)
212   Возвращает false
218 Объявляет — FArrayProperty* ArrayProperty = CastField<FArrayProperty>(State.ValueProperty);
219 Если (ArrayProperty && (CastField<FByteProperty>(ArrayProperty->Inner) || CastField<FInt8Property>(ArrayProperty->Inner)))
221   Объявляет — FScriptArrayHelper ArrayHelper(ArrayProperty, ArrayProperty->ContainerPtrToValuePtr<void>(State.ValueData));
223   Объявляет — FStructSerializerState InnerState(nullptr, ArrayProperty->Inner, EStructSerializerStateFlags::None);
225   Цикл — for (int32 Index = 0; Index < ArrayHelper.Num(); ++Index)
227     Если (ArrayHelper.IsValidIndex(Index))
229       Записывает в InnerState.ValueData значение ArrayHelper.GetRawPtr(Index)
231       Вызывает WriteProperty(InnerState)
237   Вызывает EndArray(State)
239   Возвращает true
242 Возвращает false
```

<a id="sym-1549822"></a>

## StructDeserializerBackendUtilities::ClearPropertyValue

Source/Runtime/Serialization/Private/Backends/StructDeserializerBackendUtilities.h, строка 25 · function

```
bool StructDeserializerBackendUtilities::ClearPropertyValue(FProperty * Property,FProperty * Outer,void * Data,int32 ArrayIndex)
```

AST · строки 25–43

```
27 Объявляет — FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Outer);
29 Если (ArrayProperty != nullptr)
31   Если (ArrayProperty->Inner != Property)
33     Возвращает false
36   Объявляет — FScriptArrayHelper ArrayHelper(ArrayProperty, ArrayProperty->template ContainerPtrToValuePtr<void>(Data));
37   Записывает в ArrayIndex значение ArrayHelper.AddValue()
40 Вызывает Property->ClearValue_InContainer(Data, ArrayIndex)
42 Возвращает true
```

<a id="sym-1549823"></a>

## StructDeserializerBackendUtilities::GetPropertyValuePtr

Source/Runtime/Serialization/Private/Backends/StructDeserializerBackendUtilities.h, строка 56 · function

```
void * StructDeserializerBackendUtilities::GetPropertyValuePtr(FProperty * Property,FProperty * Outer,void * Data,int32 ArrayIndex)
```

AST · строки 56–79

```
58 Вызывает check(Property)
60 Если (FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Outer))
62   Если (ArrayProperty->Inner != Property)
64     Возвращает nullptr
67   Объявляет — FScriptArrayHelper ArrayHelper(ArrayProperty, ArrayProperty->template ContainerPtrToValuePtr<void>(Data));
68   Объявляет — int32 Index = ArrayHelper.AddValue();
70   Возвращает ArrayHelper.GetRawPtr(Index)
73 Если (ArrayIndex >= Property->ArrayDim)
75   Возвращает nullptr
78 Возвращает Property->template ContainerPtrToValuePtr<void>(Data, ArrayIndex)
```

<a id="sym-1549824"></a>

## StructDeserializerBackendUtilities::SetPropertyValue

Source/Runtime/Serialization/Private/Backends/StructDeserializerBackendUtilities.h, строка 92 · function

```
bool StructDeserializerBackendUtilities::SetPropertyValue(PropertyType * Property,FProperty * Outer,void * Data,int32 ArrayIndex,const ValueType & Value)
```

AST · строки 92–101

```
94 Если (void* Ptr = GetPropertyValuePtr(Property, Outer, Data, ArrayIndex))
96   Вызывает Property->SetPropertyValue(Ptr, Value)
97   Возвращает true
100 Возвращает false
```

<a id="sym-1549825"></a>

## FSerializationModule::StartupModule

Source/Runtime/Serialization/Private/SerializationModule.cpp, строка 20 · function

```
void FSerializationModule::StartupModule()
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-1549826"></a>

## FSerializationModule::ShutdownModule

Source/Runtime/Serialization/Private/SerializationModule.cpp, строка 21 · function

```
void FSerializationModule::ShutdownModule()
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-1549827"></a>

## FSerializationModule::SupportsDynamicReloading

Source/Runtime/Serialization/Private/SerializationModule.cpp, строка 23 · function

```
bool FSerializationModule::SupportsDynamicReloading()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 23–26

```
25 Возвращает true
```

<a id="sym-1549828"></a>

## IMPLEMENT_MODULE

Source/Runtime/Serialization/Private/SerializationModule.cpp, строка 30 · prototype

```
IMPLEMENT_MODULE(FSerializationModule,Serialization)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1549829"></a>

## StructDeserializer::FindClass

Source/Runtime/Serialization/Private/StructDeserializer.cpp, строка 40 · function

```
UStruct * StructDeserializer::FindClass(const FReadState & State)
```

AST · строки 40–72

```
42 Объявляет — UStruct* Class = nullptr;
44 Если (State.Property != nullptr)
46   Объявляет — FProperty* ParentProperty = State.Property;
48   Если (FArrayProperty* ArrayProperty = CastField<FArrayProperty>(ParentProperty))
50     Записывает в ParentProperty значение ArrayProperty->Inner
53   Объявляет — FStructProperty* StructProperty = CastField<FStructProperty>(ParentProperty);
54   Объявляет — FObjectPropertyBase* ObjectProperty = CastField<FObjectPropertyBase>(ParentProperty);
56   Если (StructProperty != nullptr)
58     Записывает в Class значение StructProperty->Struct
60   Иначе
60     Если (ObjectProperty != nullptr)
62       Записывает в Class значение ObjectProperty->PropertyClass
65 Иначе
67   Объявляет — UObject* RootObject = static_cast<UObject*>(State.Data);
68   Записывает в Class значение RootObject->GetClass()
71 Возвращает Class
```

<a id="sym-1549830"></a>

## StructDeserializer::ExpandForIndex

Source/Runtime/Serialization/Private/StructDeserializer.cpp, строка 76 · function

```
int32 StructDeserializer::ExpandForIndex(ScriptContainerHelperType & ScriptContainerHelper,int32 LogicalIndex)
```

AST · строки 76–96

```
78 Объявляет — int32 InternalIndex = ScriptContainerHelper.FindInternalIndex(LogicalIndex);
79 Если (InternalIndex != INDEX_NONE)
81   Возвращает InternalIndex
85 Объявляет — const int32 ItemsToAddCount = LogicalIndex - ScriptContainerHelper.Num() + 1;
88 Цикл — for (int32 ItemsAddedCount = 0; ItemsAddedCount < ItemsToAddCount; ++ItemsAddedCount)
90   Вызывает ScriptContainerHelper.AddDefaultValue_Invalid_NeedsRehash()
93 Записывает в InternalIndex значение ScriptContainerHelper.FindInternalIndex(LogicalIndex)
94 Вызывает check(InternalIndex != INDEX_NONE)
95 Возвращает InternalIndex
```

<a id="sym-1549831"></a>

## FStructDeserializer::Deserialize

Source/Runtime/Serialization/Private/StructDeserializer.cpp, строка 103 · function

```
bool FStructDeserializer::Deserialize(void * OutStruct,UStruct & TypeInfo,IStructDeserializerBackend & Backend,const FStructDeserializerPolicies & Policies)
```

AST · строки 103–488

```
105 Объявляет — using namespace StructDeserializer;
107 Вызывает check(OutStruct != nullptr)
110 Объявляет — FReadState CurrentState;
112 Записывает в CurrentState.ArrayIndex значение 0
113 Записывает в CurrentState.Data значение OutStruct
114 Записывает в CurrentState.Property значение nullptr
115 Записывает в CurrentState.TypeInfo значение &TypeInfo
118 Объявляет — TArray<FReadState> StateStack;
119 Объявляет — EStructDeserializerBackendTokens Token;
122 Цикл с условием — while (Backend.GetNextToken(Token))
124   Объявляет — FString PropertyName = Backend.GetCurrentPropertyName();
126   Выбор ветви — switch (Token)
128     Ветка EStructDeserializerBackendTokens::ArrayEnd
131       Если (FSetProperty* SetProperty = CastField<FSetProperty>(CurrentState.Property))
133         Объявляет — FScriptSetHelper SetHelper(SetProperty, CurrentState.Data);
134         Вызывает SetHelper.Rehash()
137       Если (StateStack.Num() == 0)
139         Вызывает UE_LOGF(LogSerialization, Verbose, "Malformed input: Found ArrayEnd without matching ArrayStart")
141         Возвращает false
144       Записывает в CurrentState значение StateStack.Pop(EAllowShrinking::No)
146       Выходит из ближайшего цикла или switch — break;
148     Ветка EStructDeserializerBackendTokens::ArrayStart
150       Объявляет — FReadState NewState;
152       Записывает в NewState.Property значение FindFProperty<FProperty>(CurrentState.TypeInfo, *PropertyName)
154       Если (NewState.Property != nullptr)
156         Если (Policies.PropertyFilter && !Policies.PropertyFilter(NewState.Property, CurrentState.Property))
158           Вызывает Backend.SkipArray()
159           Переходит к следующей итерации — continue;
163         Если (FSetProperty* SetProperty = CastField<FSetProperty>(NewState.Property))
165           Записывает в NewState.Data значение SetProperty->ContainerPtrToValuePtr<void>(CurrentState.Data, CurrentState.ArrayIndex)
166           Объявляет — FScriptSetHelper SetHelper(SetProperty, NewState.Data);
167           Вызывает SetHelper.EmptyElements()
170         Иначе
170           Если (FArrayProperty* ArrayProperty = CastField<FArrayProperty>(NewState.Property))
173             Если (Backend.ReadPODArray(ArrayProperty, CurrentState.Data))
176               Переходит к следующей итерации — continue;
179             Иначе
181               Записывает в NewState.Data значение CurrentState.Data
185           Иначе
187             Записывает в NewState.Data значение CurrentState.Data
190         Записывает в NewState.TypeInfo значение FindClass(NewState)
191         Вызывает StateStack.Push(CurrentState)
192         Записывает в CurrentState значение NewState
194       Иначе
197         Если (Policies.MissingFields != EStructDeserializerErrorPolicies::Ignore)
199           Вызывает UE_LOGF(LogSerialization, Verbose, "The array property '%ls' does not exist", *PropertyName)
202         Если (Policies.MissingFields == EStructDeserializerErrorPolicies::Error)
204           Возвращает false
207         Вызывает Backend.SkipArray()
210       Выходит из ближайшего цикла или switch — break;
212     Ветка EStructDeserializerBackendTokens::Error
214       Возвращает false
217     Ветка EStructDeserializerBackendTokens::Property
220       Если (PropertyName.IsEmpty() && (CurrentState.Property != nullptr) && (CurrentState.Property->GetClass() == FSetProperty::StaticClass()))
223         Объявляет — FSetProperty* SetProperty = CastField<FSetProperty>(CurrentState.Property);
224         Объявляет — FScriptSetHelper SetHelper(SetProperty, CurrentState.Data);
225         Объявляет — FProperty* Property = SetProperty->ElementProp;
227         Объявляет — const int32 ElementIndex = SetHelper.AddDefaultValue_Invalid_NeedsRehash();
228         Объявляет — uint8* ElementPtr = SetHelper.GetElementPtr(ElementIndex);
230         Если (!Backend.ReadProperty(Property, CurrentState.Property, ElementPtr, CurrentState.ArrayIndex))
232           Вызывает UE_LOGF(LogSerialization, Verbose, "An item in Set '%ls' could not be read (%ls)", *PropertyName, *Backend.GetDebugString())
236       Иначе
236         Если (PropertyName.IsEmpty())
239           Объявляет — FArrayProperty* ArrayProperty = CastField<FArrayProperty>(CurrentState.Property);
240           Объявляет — FProperty* Property = nullptr;
242           Если (ArrayProperty != nullptr)
245             Записывает в Property значение ArrayProperty->Inner
247           Иначе
250             Записывает в Property значение CurrentState.Property
253           Если (Property == nullptr)
256             Если (Policies.MissingFields != EStructDeserializerErrorPolicies::Ignore)
258               Вызывает UE_LOGF(LogSerialization, Verbose, "Failed to serialize array element %i", CurrentState.ArrayIndex)
261             Возвращает false
263           Иначе
263             Если (!Backend.ReadProperty(Property, CurrentState.Property, CurrentState.Data, CurrentState.ArrayIndex))
265               Вызывает UE_LOGF(LogSerialization, Verbose, "The array element '%ls[%i]' could not be read (%ls)", *PropertyName, CurrentState.ArrayIndex, *Backend.GetDebugString())
268           Операция — ++CurrentState.ArrayIndex
270         Иначе
270           Если ((CurrentState.Property != nullptr) && (CurrentState.Property->GetClass() == FMapProperty::StaticClass()))
273             Объявляет — FMapProperty* MapProperty = CastField<FMapProperty>(CurrentState.Property);
274             Объявляет — FScriptMapHelper MapHelper(MapProperty, CurrentState.Data);
275             Объявляет — FProperty* Property = MapProperty->ValueProp;
277             Объявляет — int32 PairIndex = MapHelper.AddDefaultValue_Invalid_NeedsRehash();
278             Объявляет — uint8* PairPtr = MapHelper.GetPairPtr(PairIndex);
280             Вызывает MapProperty->KeyProp->ImportText_Direct(*PropertyName, PairPtr, nullptr, PPF_None)
282             Если (!Backend.ReadProperty(Property, CurrentState.Property, PairPtr, CurrentState.ArrayIndex))
284               Вызывает UE_LOGF(LogSerialization, Verbose, "An item in map '%ls' could not be read (%ls)", *PropertyName, *Backend.GetDebugString())
287           Иначе
287             Если ((CurrentState.Property != nullptr) && (CurrentState.Property->GetClass() == FOptionalProperty::StaticClass()))
289               Объявляет — FOptionalProperty* OptionalProperty = CastField<FOptionalProperty>(CurrentState.Property);
290               Объявляет — FProperty* Property = OptionalProperty->GetValueProperty();
291               Объявляет — void* ValueData = OptionalProperty->MarkSetAndGetInitializedValuePointerToReplace(CurrentState.Data);
293               Если (!Backend.ReadProperty(Property, CurrentState.Property, ValueData, CurrentState.ArrayIndex))
295                 Вызывает UE_LOGF(LogSerialization, Verbose, "An item in optional '%ls' could not be read (%ls)", *PropertyName, *Backend.GetDebugString())
298             Иначе
301               Объявляет — FProperty* Property = FindFProperty<FProperty>(CurrentState.TypeInfo, *PropertyName);
303               Если (Property != nullptr)
305                 Если (Policies.PropertyFilter && !Policies.PropertyFilter(Property, CurrentState.Property))
307                   Переходит к следующей итерации — continue;
310                 Если (!Backend.ReadProperty(Property, CurrentState.Property, CurrentState.Data, CurrentState.ArrayIndex))
312                   Вызывает UE_LOGF(LogSerialization, Verbose, "The property '%ls' could not be read (%ls)", *PropertyName, *Backend.GetDebugString())
315               Иначе
318                 Если (Policies.MissingFields != EStructDeserializerErrorPolicies::Ignore)
320                   Вызывает UE_LOGF(LogSerialization, Verbose, "The property '%ls' does not exist", *PropertyName)
323                 Если (Policies.MissingFields == EStructDeserializerErrorPolicies::Error)
325                   Возвращает false
330       Выходит из ближайшего цикла или switch — break;
332     Ветка EStructDeserializerBackendTokens::StructureEnd
335       Объявляет — FMapProperty* MapProperty = CastField<FMapProperty>(CurrentState.Property);
336       Если (MapProperty != nullptr)
338         Объявляет — FScriptMapHelper MapHelper(MapProperty, CurrentState.Data);
339         Вызывает MapHelper.Rehash()
343       Если (StateStack.Num() == 0)
345         Возвращает true
348       Записывает в CurrentState значение StateStack.Pop(EAllowShrinking::No)
350       Выходит из ближайшего цикла или switch — break;
352     Ветка EStructDeserializerBackendTokens::StructureStart
354       Объявляет — FReadState NewState;
356       Если (PropertyName.IsEmpty())
359         Если (CurrentState.Property == nullptr)
361           Вызывает check(StateStack.Num() == 0)
362           Переходит к следующей итерации — continue;
366         Если (FSetProperty* SetProperty = CastField<FSetProperty>(CurrentState.Property))
368           Объявляет — FScriptSetHelper SetHelper(SetProperty, CurrentState.Data);
369           Объявляет — const int32 ElementIndex = SetHelper.AddDefaultValue_Invalid_NeedsRehash();
370           Объявляет — uint8* ElementPtr = SetHelper.GetElementPtr(ElementIndex);
372           Записывает в NewState.Data значение ElementPtr
373           Записывает в NewState.Property значение SetProperty->ElementProp
376         Иначе
376           Если (FArrayProperty* ArrayProperty = CastField<FArrayProperty>(CurrentState.Property))
378             Объявляет — FScriptArrayHelper ArrayHelper(ArrayProperty, ArrayProperty->ContainerPtrToValuePtr<void>(CurrentState.Data));
379             Объявляет — const int32 ArrayIndex = ArrayHelper.AddValue();
381             Записывает в NewState.Property значение ArrayProperty->Inner
382             Записывает в NewState.Data значение ArrayHelper.GetRawPtr(ArrayIndex)
384           Иначе
386             Вызывает UE_LOGF(LogSerialization, Verbose, "Found unnamed value outside of array or set.")
387             Возвращает false
391       Иначе
391         Если ((CurrentState.Property != nullptr) && (CurrentState.Property->GetClass() == FMapProperty::StaticClass()))
393           Объявляет — FMapProperty* MapProperty = CastField<FMapProperty>(CurrentState.Property);
394           Объявляет — FScriptMapHelper MapHelper(MapProperty, CurrentState.Data);
395           Объявляет — int32 PairIndex = MapHelper.AddDefaultValue_Invalid_NeedsRehash();
396           Объявляет — uint8* PairPtr = MapHelper.GetPairPtr(PairIndex);
398           Записывает в NewState.Data значение PairPtr + MapHelper.MapLayout.ValueOffset
399           Записывает в NewState.Property значение MapProperty->ValueProp
401           Вызывает MapProperty->KeyProp->ImportText_Direct(*PropertyName, PairPtr, nullptr, PPF_None)
404         Иначе
404           Если ((CurrentState.Property != nullptr) && (CurrentState.Property->GetClass() == FOptionalProperty::StaticClass()))
406             Объявляет — FOptionalProperty* OptionalProperty = CastFieldChecked<FOptionalProperty>(CurrentState.Property);
407             Записывает в NewState.Property значение OptionalProperty->GetValueProperty()
408             Записывает в NewState.Data значение OptionalProperty->MarkSetAndGetInitializedValuePointerToReplace(CurrentState.Data)
410           Иначе
412             Записывает в NewState.Property значение FindFProperty<FProperty>(CurrentState.TypeInfo, *PropertyName)
415             Если (NewState.Property == nullptr)
418               Если (Policies.MissingFields != EStructDeserializerErrorPolicies::Ignore)
420                 Вызывает UE_LOGF(LogSerialization, Verbose, "Map, Set, or struct property '%ls' not found", *PropertyName)
423               Если (Policies.MissingFields == EStructDeserializerErrorPolicies::Error)
425                 Возвращает false
429             Иначе
429               Если (FMapProperty* MapProperty = CastField<FMapProperty>(NewState.Property))
431                 Записывает в NewState.Data значение MapProperty->ContainerPtrToValuePtr<void>(CurrentState.Data, CurrentState.ArrayIndex)
432                 Объявляет — FScriptMapHelper MapHelper(MapProperty, NewState.Data);
433                 Вызывает MapHelper.EmptyValues()
436               Иначе
436                 Если (FOptionalProperty* OptionalProperty = CastField<FOptionalProperty>(NewState.Property))
438                   Записывает в NewState.Data значение OptionalProperty->ContainerPtrToValuePtr<void>(CurrentState.Data, CurrentState.ArrayIndex)
439                   Вызывает OptionalProperty->MarkUnset(NewState.Data)
442                 Иначе
444                   Записывает в NewState.Data значение NewState.Property->ContainerPtrToValuePtr<void>(CurrentState.Data)
448       Если (NewState.Property != nullptr)
451         Если (Policies.PropertyFilter && !Policies.PropertyFilter(NewState.Property, CurrentState.Property))
453           Вызывает Backend.SkipStructure()
454           Переходит к следующей итерации — continue;
457         Записывает в NewState.ArrayIndex значение 0
458         Записывает в NewState.TypeInfo значение FindClass(NewState)
460         Вызывает StateStack.Push(CurrentState)
461         Записывает в CurrentState значение NewState
463       Иначе
466         Вызывает Backend.SkipStructure()
468         Если (Policies.MissingFields != EStructDeserializerErrorPolicies::Ignore)
470           Вызывает UE_LOGF(LogSerialization, Verbose, "Structured property '%ls' not found", *PropertyName)
473         Если (Policies.MissingFields == EStructDeserializerErrorPolicies::Error)
475           Возвращает false
480     Ветка default
482       Переходит к следующей итерации — continue;
487 Возвращает false
```

<a id="sym-1549832"></a>

## FStructDeserializer::DeserializeElement

Source/Runtime/Serialization/Private/StructDeserializer.cpp, строка 489 · function

```
bool FStructDeserializer::DeserializeElement(void * OutAddress,UStruct & OwnerInfo,int32 InElementIndex,IStructDeserializerBackend & Backend,const FStructDeserializerPolicies & Policies)
```

AST · строки 489–1073

```
491 Объявляет — using namespace StructDeserializer;
493 Вызывает check(OutAddress != nullptr)
496 Объявляет — FReadState CurrentState;
498 Записывает в CurrentState.ArrayIndex значение InElementIndex == INDEX_NONE ? 0 : InElementIndex
499 Записывает в CurrentState.Data значение OutAddress
500 Записывает в CurrentState.TypeInfo значение &OwnerInfo
503 Объявляет — TArray<FReadState> StateStack;
504 Объявляет — EStructDeserializerBackendTokens Token;
507 Цикл с условием — while (Backend.GetNextToken(Token))
509   Объявляет — const FString PropertyName = Backend.GetCurrentPropertyName();
511   Выбор ветви — switch (Token)
513     Ветка EStructDeserializerBackendTokens::ArrayEnd
516       Вызывает check(CurrentState.Property)
517       Если (FSetProperty* SetProperty = CastField<FSetProperty>(CurrentState.Property))
519         Объявляет — FScriptSetHelper SetHelper(SetProperty, CurrentState.Data);
520         Вызывает SetHelper.Rehash()
522       Иначе
522         Если (FMapProperty* MapProperty = CastField<FMapProperty>(CurrentState.Property))
524           Объявляет — FScriptMapHelper MapHelper(MapProperty, CurrentState.Data);
525           Вызывает MapHelper.Rehash()
527         Иначе
527           Если (CurrentState.Property->ArrayDim > 1 && CurrentState.ArrayIndex < CurrentState.Property->ArrayDim)
530             Если (Policies.MissingFields != EStructDeserializerErrorPolicies::Ignore)
532               Вызывает UE_LOGF(LogSerialization, Verbose, "The static array '%ls' of size %d only had %d entries", *CurrentState.Property->GetFName().ToString(), CurrentState.Property->ArrayDim, CurrentState.ArrayIndex)
535             Если (Policies.MissingFields == EStructDeserializerErrorPolicies::Error)
537               Возвращает false
541       Если (StateStack.Num() == 0)
543         Вызывает UE_LOGF(LogSerialization, Verbose, "Malformed input: Found ArrayEnd without matching ArrayStart")
545         Возвращает false
548       Записывает в CurrentState значение StateStack.Pop(EAllowShrinking::No)
550       Выходит из ближайшего цикла или switch — break;
552     Ветка EStructDeserializerBackendTokens::ArrayStart
554       Объявляет — FReadState NewState;
555       Записывает в NewState.Property значение FindFProperty<FProperty>(CurrentState.TypeInfo, *PropertyName)
557       Если (NewState.Property != nullptr)
559         Если (Policies.PropertyFilter && !Policies.PropertyFilter(NewState.Property, CurrentState.Property))
561           Вызывает Backend.SkipArray()
562           Переходит к следующей итерации — continue;
565         Если (FSetProperty* SetProperty = CastField<FSetProperty>(NewState.Property))
567           Записывает в NewState.Data значение SetProperty->ContainerPtrToValuePtr<void>(CurrentState.Data)
568           Записывает в NewState.ArrayIndex значение 0
570         Иначе
570           Если (FArrayProperty* ArrayProperty = CastField<FArrayProperty>(NewState.Property))
572             Записывает в NewState.Data значение CurrentState.Data
573             Записывает в NewState.ArrayIndex значение 0
575           Иначе
575             Если (FMapProperty* MapProperty = CastField<FMapProperty>(NewState.Property))
577               Записывает в NewState.Data значение MapProperty->ContainerPtrToValuePtr<void>(CurrentState.Data)
578               Записывает в NewState.ArrayIndex значение 0
581             Иначе
581               Если (NewState.Property != nullptr)
583                 Записывает в NewState.Data значение CurrentState.Data
584                 Записывает в NewState.ArrayIndex значение 0
587         Записывает в NewState.TypeInfo значение FindClass(NewState)
588         Вызывает StateStack.Push(CurrentState)
589         Записывает в CurrentState значение NewState
591       Иначе
594         Если (Policies.MissingFields != EStructDeserializerErrorPolicies::Ignore)
596           Вызывает UE_LOGF(LogSerialization, Verbose, "The property '%ls' does not exist", *PropertyName)
599         Если (Policies.MissingFields == EStructDeserializerErrorPolicies::Error)
601           Возвращает false
604         Вызывает Backend.SkipArray()
607       Выходит из ближайшего цикла или switch — break;
609     Ветка EStructDeserializerBackendTokens::Error
611       Возвращает false
614     Ветка EStructDeserializerBackendTokens::Property
617       Если (PropertyName.IsEmpty() && (CurrentState.Property != nullptr) && (CurrentState.Property->GetClass() == FSetProperty::StaticClass()))
620         Объявляет — FSetProperty* SetProperty = CastField<FSetProperty>(CurrentState.Property);
621         Объявляет — FScriptSetHelper SetHelper(SetProperty, CurrentState.Data);
623         Объявляет — const int32 InternalIndex = ExpandForIndex(SetHelper, CurrentState.ArrayIndex);
625         Объявляет — uint8* ElementPtr = SetHelper.GetElementPtr(InternalIndex);
626         Объявляет — FProperty* Property = SetProperty->ElementProp;
627         Объявляет — constexpr int32 ReadIndex = 0;
628         Если (!Backend.ReadProperty(Property, CurrentState.Property, ElementPtr, ReadIndex))
630           Вызывает UE_LOGF(LogSerialization, Verbose, "An item in Set '%ls' could not be read (%ls)", *PropertyName, *Backend.GetDebugString())
632         Операция — ++CurrentState.ArrayIndex
635       Если (PropertyName.IsEmpty() && (CurrentState.Property != nullptr) && (CurrentState.Property->GetClass() == FMapProperty::StaticClass()))
638         Объявляет — FMapProperty* MapProperty = CastField<FMapProperty>(CurrentState.Property);
639         Объявляет — FScriptMapHelper MapHelper(MapProperty, CurrentState.Data);
642         Объявляет — const int32 InternalIndex = ExpandForIndex(MapHelper, CurrentState.ArrayIndex);
644         Объявляет — uint8* PairPtr = MapHelper.GetPairPtr(InternalIndex);
645         Объявляет — FProperty* Property = MapProperty->ValueProp;
646         Объявляет — constexpr int32 ReadIndex = 0;
647         Если (!Backend.ReadProperty(Property, CurrentState.Property, PairPtr, ReadIndex))
649           Вызывает UE_LOGF(LogSerialization, Verbose, "An item in Set '%ls' could not be read (%ls)", *PropertyName, *Backend.GetDebugString())
652         Операция — ++CurrentState.ArrayIndex
654       Иначе
654         Если ((CurrentState.Property != nullptr) && (CurrentState.Property->GetClass() == FOptionalProperty::StaticClass()))
656           Объявляет — FOptionalProperty* OptionalProperty = CastField<FOptionalProperty>(CurrentState.Property);
657           Объявляет — FProperty* Property = OptionalProperty->GetValueProperty();
658           Объявляет — void* ValueData = OptionalProperty->MarkSetAndGetInitializedValuePointerToReplace(CurrentState.Data);
660           Если (!Backend.ReadProperty(Property, CurrentState.Property, ValueData, CurrentState.ArrayIndex))
662             Вызывает UE_LOGF(LogSerialization, Verbose, "An item in optional '%ls' could not be read (%ls)", *PropertyName, *Backend.GetDebugString())
666         Иначе
666           Если (PropertyName.IsEmpty())
669             Объявляет — FArrayProperty* ArrayProperty = CastField<FArrayProperty>(CurrentState.Property);
670             Объявляет — FProperty* Property = nullptr;
671             Объявляет — void* DataAddress = CurrentState.Data;
672             Объявляет — int32 CurrentArrayIndex = CurrentState.ArrayIndex;
674             Если (ArrayProperty != nullptr)
677               Объявляет — FScriptArrayHelper ArrayHelper(ArrayProperty, ArrayProperty->ContainerPtrToValuePtr<void>(CurrentState.Data));
678               Вызывает ArrayHelper.ExpandForIndex(CurrentState.ArrayIndex)
680               Записывает в Property значение ArrayProperty->Inner
681               Записывает в DataAddress значение ArrayHelper.GetRawPtr(CurrentState.ArrayIndex)
684               Записывает в CurrentArrayIndex значение 0
686             Иначе
688               Вызывает checkSlow(CurrentState.Property)
690               Если (CurrentState.ArrayIndex >= 0 && CurrentState.ArrayIndex < CurrentState.Property->ArrayDim)
692                 Записывает в Property значение CurrentState.Property
694               Иначе
697                 Вызывает UE_LOGF(LogSerialization, Verbose, "Static array %ls has dimension of %d and trying to read element %d", *CurrentState.Property->GetFName().ToString(), CurrentState.Property->ArrayDim, CurrentState.ArrayIndex)
698                 Переходит к следующей итерации — continue;
702             Если (Property == nullptr)
705               Если (Policies.MissingFields != EStructDeserializerErrorPolicies::Ignore)
707                 Вызывает UE_LOGF(LogSerialization, Verbose, "Failed to serialize array element %i", CurrentState.ArrayIndex)
710               Возвращает false
712             Иначе
712               Если (!Backend.ReadProperty(Property, nullptr, DataAddress, CurrentArrayIndex))
714                 Вызывает UE_LOGF(LogSerialization, Verbose, "The array element '%ls[%i]' could not be read (%ls)", *PropertyName, CurrentState.ArrayIndex, *Backend.GetDebugString())
717             Операция — ++CurrentState.ArrayIndex
719           Иначе
723             Объявляет — FProperty* Property = FindFProperty<FProperty>(CurrentState.TypeInfo, *PropertyName);
725             Если (Property != nullptr)
727               Если (Policies.PropertyFilter && !Policies.PropertyFilter(Property, CurrentState.Property))
729                 Переходит к следующей итерации — continue;
733               Если (FSetProperty* SetProperty = CastField<FSetProperty>(Property))
735                 Объявляет — FScriptSetHelper SetHelper(SetProperty, SetProperty->ContainerPtrToValuePtr<void>(CurrentState.Data));
737                 Объявляет — const int32 InternalIndex = ExpandForIndex(SetHelper, CurrentState.ArrayIndex);
739                 Записывает в Property значение SetProperty->ElementProp
742                 Записывает в CurrentState.Data значение SetHelper.GetElementPtr(InternalIndex)
743                 Записывает в CurrentState.ArrayIndex значение 0
745                 Если (!Backend.ReadProperty(Property, nullptr, CurrentState.Data, CurrentState.ArrayIndex))
747                   Вызывает UE_LOGF(LogSerialization, Verbose, "The property '%ls' could not be read (%ls)", *PropertyName, *Backend.GetDebugString())
751                 Вызывает SetHelper.Rehash()
752                 Переходит к следующей итерации — continue;
754               Иначе
754                 Если (FMapProperty* MapProperty = CastField<FMapProperty>(Property))
756                   Объявляет — FScriptMapHelper MapHelper(MapProperty, MapProperty->ContainerPtrToValuePtr<void>(CurrentState.Data));
758                   Объявляет — const int32 InternalIndex = ExpandForIndex(MapHelper, CurrentState.ArrayIndex);
760                   Записывает в Property значение MapProperty->ValueProp
763                   Записывает в CurrentState.Data значение MapHelper.GetPairPtr(InternalIndex)
764                   Записывает в CurrentState.ArrayIndex значение 0
766                   Если (!Backend.ReadProperty(Property, nullptr, CurrentState.Data, CurrentState.ArrayIndex))
768                     Вызывает UE_LOGF(LogSerialization, Verbose, "The property '%ls' could not be read (%ls)", *PropertyName, *Backend.GetDebugString())
772                   Вызывает MapHelper.Rehash()
773                   Переходит к следующей итерации — continue;
775                 Иначе
775                   Если (FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Property))
777                     Объявляет — FScriptArrayHelper ArrayHelper(ArrayProperty, ArrayProperty->ContainerPtrToValuePtr<void>(CurrentState.Data));
778                     Вызывает ArrayHelper.ExpandForIndex(CurrentState.ArrayIndex)
780                     Записывает в Property значение ArrayProperty->Inner
783                     Записывает в CurrentState.Data значение ArrayHelper.GetRawPtr(CurrentState.ArrayIndex)
784                     Записывает в CurrentState.ArrayIndex значение 0
786                   Иначе
786                     Если (FOptionalProperty* OptionalProperty = CastField<FOptionalProperty>(Property))
788                       Объявляет — void* Data = OptionalProperty->ContainerPtrToValuePtr<void>(CurrentState.Data);
790                       Если (void* ValueData = OptionalProperty->GetValuePointerForReadOrReplaceIfSet(Data))
792                         Записывает в Property значение OptionalProperty->GetValueProperty()
795                         Записывает в CurrentState.Data значение ValueData
796                         Записывает в CurrentState.ArrayIndex значение 0
798                       Иначе
801                         Вызывает UE_LOGF(LogSerialization, Verbose, "TOptional %ls is not set and is trying to be read", *OptionalProperty->GetFName().ToString())
802                         Вызывает Backend.SkipStructure()
803                         Переходит к следующей итерации — continue;
807               Если (!Backend.ReadProperty(Property, nullptr, CurrentState.Data, CurrentState.ArrayIndex))
809                 Вызывает UE_LOGF(LogSerialization, Verbose, "The property '%ls' could not be read (%ls)", *PropertyName, *Backend.GetDebugString())
812             Иначе
815               Если (Policies.MissingFields != EStructDeserializerErrorPolicies::Ignore)
817                 Вызывает UE_LOGF(LogSerialization, Verbose, "The property '%ls' does not exist", *PropertyName)
820               Если (Policies.MissingFields == EStructDeserializerErrorPolicies::Error)
822                 Возвращает false
827       Выходит из ближайшего цикла или switch — break;
829     Ветка EStructDeserializerBackendTokens::StructureEnd
832       Если (FMapProperty* MapProperty = CastField<FMapProperty>(CurrentState.Property))
834         Объявляет — FScriptMapHelper MapHelper(MapProperty, CurrentState.Data);
835         Вызывает MapHelper.Rehash()
837       Иначе
837         Если (FSetProperty* SetProperty = CastField<FSetProperty>(CurrentState.Property))
839           Объявляет — FScriptSetHelper SetHelper(SetProperty, CurrentState.Data);
840           Вызывает SetHelper.Rehash()
844       Если (StateStack.Num() == 0)
846         Возвращает true
849       Записывает в CurrentState значение StateStack.Pop(EAllowShrinking::No)
851       Выходит из ближайшего цикла или switch — break;
853     Ветка EStructDeserializerBackendTokens::StructureStart
855       Объявляет — FReadState NewState;
857       Если (PropertyName.IsEmpty())
860         Если (CurrentState.Property == nullptr)
862           Вызывает check(StateStack.Num() == 0)
863           Переходит к следующей итерации — continue;
867         Если (FSetProperty* SetProperty = CastField<FSetProperty>(CurrentState.Property))
869           Объявляет — FScriptSetHelper SetHelper(SetProperty, CurrentState.Data);
871           Объявляет — const int32 InternalIndex = ExpandForIndex(SetHelper, CurrentState.ArrayIndex);
873           Записывает в NewState.Property значение SetProperty->ElementProp
874           Записывает в NewState.Data значение SetHelper.GetElementPtr(InternalIndex)
875           Записывает в NewState.ArrayIndex значение 0
876           Операция — ++CurrentState.ArrayIndex
878         Иначе
878           Если (FMapProperty* MapProperty = CastField<FMapProperty>(CurrentState.Property))
880             Объявляет — FScriptMapHelper MapHelper(MapProperty, CurrentState.Data);
882             Объявляет — const int32 InternalIndex = ExpandForIndex(MapHelper, CurrentState.ArrayIndex);
884             Записывает в NewState.Property значение MapProperty->ValueProp
885             Записывает в NewState.Data значение MapHelper.GetValuePtr(InternalIndex)
886             Записывает в NewState.ArrayIndex значение 0
887             Операция — ++CurrentState.ArrayIndex
890           Иначе
890             Если (FArrayProperty* ArrayProperty = CastField<FArrayProperty>(CurrentState.Property))
892               Объявляет — FScriptArrayHelper ArrayHelper(ArrayProperty, ArrayProperty->ContainerPtrToValuePtr<void>(CurrentState.Data));
894               Вызывает ArrayHelper.ExpandForIndex(CurrentState.ArrayIndex)
896               Записывает в NewState.Property значение ArrayProperty->Inner
897               Записывает в NewState.Data значение ArrayHelper.GetRawPtr(CurrentState.ArrayIndex)
898               Записывает в NewState.ArrayIndex значение 0
899               Операция — ++CurrentState.ArrayIndex
902             Иначе
902               Если (FOptionalProperty* OptionalProperty = CastField<FOptionalProperty>(CurrentState.Property))
904                 Объявляет — void* Data = OptionalProperty->ContainerPtrToValuePtr<void>(CurrentState.Data);
906                 Записывает в NewState.Property значение OptionalProperty->GetValueProperty()
907                 Записывает в NewState.Data значение OptionalProperty->MarkSetAndGetInitializedValuePointerToReplace(Data)
908                 Записывает в NewState.ArrayIndex значение 0
910               Иначе
913                 Если (CurrentState.ArrayIndex >= 0 && CurrentState.ArrayIndex < CurrentState.Property->ArrayDim)
915                   Записывает в NewState.Property значение CurrentState.Property
916                   Записывает в NewState.Data значение NewState.Property->ContainerPtrToValuePtr<void>(CurrentState.Data, CurrentState.ArrayIndex)
917                   Записывает в NewState.ArrayIndex значение 0
918                   Операция — ++CurrentState.ArrayIndex
920                 Иначе
923                   Вызывает UE_LOGF(LogSerialization, Verbose, "Static array %ls has dimension of %d and trying to read element %d", *CurrentState.Property->GetFName().ToString(), CurrentState.Property->ArrayDim, CurrentState.ArrayIndex)
924                   Вызывает Backend.SkipStructure()
925                   Переходит к следующей итерации — continue;
930       Иначе
930         Если ((CurrentState.Property != nullptr) && (CurrentState.Property->GetClass() == FOptionalProperty::StaticClass()))
932           Объявляет — FOptionalProperty* OptionalProperty = CastFieldChecked<FOptionalProperty>(CurrentState.Property);
933           Записывает в NewState.Property значение OptionalProperty->GetValueProperty()
934           Записывает в NewState.Data значение OptionalProperty->MarkSetAndGetInitializedValuePointerToReplace(CurrentState.Data)
936         Иначе
938           Записывает в NewState.Property значение FindFProperty<FProperty>(CurrentState.TypeInfo, *PropertyName)
941           Если (NewState.Property == nullptr)
944             Если (Policies.MissingFields != EStructDeserializerErrorPolicies::Ignore)
946               Вызывает UE_LOGF(LogSerialization, Verbose, "Map, Set, or struct property '%ls' not found", *PropertyName)
949             Если (Policies.MissingFields == EStructDeserializerErrorPolicies::Error)
951               Возвращает false
955           Иначе
955             Если (FMapProperty* MapProperty = CastField<FMapProperty>(NewState.Property))
957               Если (FStructProperty* SetStructProperty = CastField<FStructProperty>(MapProperty->ValueProp))
959                 Объявляет — FScriptMapHelper MapHelper(MapProperty, MapProperty->ContainerPtrToValuePtr<void>(CurrentState.Data));
961                 Объявляет — const int32 InternalIndex = ExpandForIndex(MapHelper, CurrentState.ArrayIndex);
964                 Записывает в CurrentState.Property значение MapProperty
965                 Записывает в CurrentState.Data значение MapProperty->ContainerPtrToValuePtr<void>(CurrentState.Data)
967                 Записывает в NewState.Property значение SetStructProperty
968                 Записывает в NewState.Data значение MapHelper.GetValuePtr(InternalIndex)
969                 Записывает в NewState.ArrayIndex значение 0
973             Иначе
973               Если (FSetProperty* SetProperty = CastField<FSetProperty>(NewState.Property))
975                 Если (FStructProperty* SetStructProperty = CastField<FStructProperty>(SetProperty->ElementProp))
977                   Объявляет — FScriptSetHelper SetHelper(SetProperty, SetProperty->ContainerPtrToValuePtr<void>(CurrentState.Data));
979                   Объявляет — const int32 InternalIndex = ExpandForIndex(SetHelper, CurrentState.ArrayIndex);
982                   Записывает в CurrentState.Property значение SetProperty
983                   Записывает в CurrentState.Data значение SetProperty->ContainerPtrToValuePtr<void>(CurrentState.Data)
985                   Записывает в NewState.Property значение SetProperty->ElementProp
986                   Записывает в NewState.Data значение SetHelper.GetElementPtr(InternalIndex)
987                   Записывает в NewState.ArrayIndex значение 0
991               Иначе
991                 Если (FArrayProperty* ArrayProperty = CastField<FArrayProperty>(NewState.Property))
993                   Если (FStructProperty* ArrayStructProperty = CastField<FStructProperty>(ArrayProperty->Inner))
995                     Объявляет — FScriptArrayHelper ArrayHelper(ArrayProperty, ArrayProperty->ContainerPtrToValuePtr<void>(CurrentState.Data));
997                     Вызывает ArrayHelper.ExpandForIndex(CurrentState.ArrayIndex)
1001                     Записывает в CurrentState.Property значение ArrayProperty
1002                     Записывает в CurrentState.Data значение ArrayProperty->ContainerPtrToValuePtr<void>(CurrentState.Data)
1004                     Записывает в NewState.Property значение ArrayProperty->Inner
1005                     Записывает в NewState.Data значение ArrayHelper.GetRawPtr(CurrentState.ArrayIndex)
1006                     Записывает в NewState.ArrayIndex значение 0
1010                 Иначе
1010                   Если (FOptionalProperty* OptionalProperty = CastField<FOptionalProperty>(NewState.Property))
1012                     Записывает в NewState.Data значение OptionalProperty->ContainerPtrToValuePtr<void>(CurrentState.Data, CurrentState.ArrayIndex)
1013                     Вызывает OptionalProperty->MarkUnset(NewState.Data)
1016                   Иначе
1018                     Если (CurrentState.ArrayIndex >= 0 && CurrentState.ArrayIndex < NewState.Property->ArrayDim)
1020                       Записывает в NewState.Data значение NewState.Property->ContainerPtrToValuePtr<void>(CurrentState.Data, CurrentState.ArrayIndex)
1021                       Записывает в NewState.ArrayIndex значение 0
1023                     Иначе
1026                       Вызывает UE_LOGF(LogSerialization, Verbose, "Static array %ls has dimension of %d and trying to read element %d", *NewState.Property->GetFName().ToString(), NewState.Property->ArrayDim, CurrentState.ArrayIndex)
1027                       Вызывает Backend.SkipStructure()
1028                       Переходит к следующей итерации — continue;
1034       Если (NewState.Property != nullptr)
1037         Если (Policies.PropertyFilter && !Policies.PropertyFilter(NewState.Property, CurrentState.Property))
1039           Вызывает Backend.SkipStructure()
1040           Переходит к следующей итерации — continue;
1043         Записывает в NewState.TypeInfo значение FindClass(NewState)
1045         Вызывает StateStack.Push(CurrentState)
1046         Записывает в CurrentState значение NewState
1048       Иначе
1051         Вызывает Backend.SkipStructure()
1053         Если (Policies.MissingFields != EStructDeserializerErrorPolicies::Ignore)
1055           Вызывает UE_LOGF(LogSerialization, Verbose, "Structured property '%ls' not found", *PropertyName)
1058         Если (Policies.MissingFields == EStructDeserializerErrorPolicies::Error)
1060           Возвращает false
1065     Ветка default
1067       Переходит к следующей итерации — continue;
1072 Возвращает false
```

<a id="sym-1549833"></a>

## StructSerializationUtilities::IsLWCType

Source/Runtime/Serialization/Private/StructSerializationUtilities.h, строка 9 · function

```
bool StructSerializationUtilities::IsLWCType(const UStruct * Type)
```

AST · строки 9–30

```
11 Объявляет — static TSet<FName> LWCTypes = { NAME_Vector , NAME_Vector2D , NAME_Vector4 , NAME_Matrix , NAME_Plane , NAME_Quat , NAME_Rotator , NAME_Transform , NAME_Box , NAME_Box2D , NAME_BoxSphereBounds , FName("OrientedBox")};
23 Если (Type)
25   Объявляет — const FName StructName = Type->GetFName();
26   Возвращает LWCTypes.Contains(StructName)
29 Возвращает false
```

<a id="sym-1549834"></a>

## StructSerializer::CreateItemState

Source/Runtime/Serialization/Private/StructSerializer.cpp, строка 26 · function

```
FStructSerializerState StructSerializer::CreateItemState(FScriptArrayHelper & InHelper,FArrayProperty * InArrayProperty,int32 InValidatedInternalElementIndex,const FStructSerializerPolicies & Policies,EStructSerializerStateFlags InFlags)
```

AST · строки 26–29

```
28 Возвращает FStructSerializerState(InHelper.GetRawPtr(InValidatedInternalElementIndex), InArrayProperty->Inner, InFlags)
```

<a id="sym-1549835"></a>

## StructSerializer::CreateItemState

Source/Runtime/Serialization/Private/StructSerializer.cpp, строка 31 · function

```
FStructSerializerState StructSerializer::CreateItemState(FScriptMapHelper & InHelper,FMapProperty * InMapProperty,int32 InValidatedInternalElementIndex,const FStructSerializerPolicies & Policies,EStructSerializerStateFlags InFlags)
```

AST · строки 31–43

```
33 Объявляет — FStructSerializerState State = FStructSerializerState(InHelper.GetPairPtr(InValidatedInternalElementIndex), InMapProperty->ValueProp, InFlags);
35 Если (Policies.MapSerialization == EStructSerializerMapPolicies::KeyValuePair)
37   Записывает в State.KeyData значение InHelper.GetPairPtr(InValidatedInternalElementIndex)
38   Записывает в State.ValueData значение State.KeyData
39   Записывает в State.KeyProperty значение InMapProperty->KeyProp
42 Возвращает State
```

<a id="sym-1549836"></a>

## StructSerializer::CreateItemState

Source/Runtime/Serialization/Private/StructSerializer.cpp, строка 45 · function

```
FStructSerializerState StructSerializer::CreateItemState(FScriptSetHelper & InHelper,FSetProperty * InSetProperty,int32 InValidatedInternalElementIndex,const FStructSerializerPolicies & Policies,EStructSerializerStateFlags InFlags)
```

AST · строки 45–48

```
47 Возвращает FStructSerializerState(InHelper.GetElementPtr(InValidatedInternalElementIndex), InSetProperty->ElementProp, InFlags)
```

<a id="sym-1549837"></a>

## StructSerializer::IsArrayLike

Source/Runtime/Serialization/Private/StructSerializer.cpp, строка 50 · function

```
bool StructSerializer::IsArrayLike(FProperty * Property,const FStructSerializerPolicies & Policies)
```

AST · строки 50–55

```
52 Возвращает Property->IsA<FArrayProperty>() || Property->IsA<FSetProperty>() || (Property->IsA<FMapProperty>() && Policies.MapSerialization == EStructSerializerMapPolicies::Array)
```

<a id="sym-1549838"></a>

## StructSerializer::BeginIteratable

Source/Runtime/Serialization/Private/StructSerializer.cpp, строка 57 · function

```
void StructSerializer::BeginIteratable(IStructSerializerBackend & Backend,FStructSerializerState & CurrentState,const FStructSerializerPolicies & Policies)
```

AST · строки 57–67

```
59 Если (IsArrayLike(CurrentState.ValueProperty, Policies))
61   Вызывает Backend.BeginArray(CurrentState)
63 Иначе
65   Вызывает Backend.BeginStructure(CurrentState)
```

<a id="sym-1549839"></a>

## StructSerializer::EndIteratable

Source/Runtime/Serialization/Private/StructSerializer.cpp, строка 69 · function

```
void StructSerializer::EndIteratable(IStructSerializerBackend & Backend,FStructSerializerState & CurrentState,const FStructSerializerPolicies & Policies)
```

AST · строки 69–79

```
71 Если (IsArrayLike(CurrentState.ValueProperty, Policies))
73   Вызывает Backend.EndArray(CurrentState)
75 Иначе
77   Вызывает Backend.EndStructure(CurrentState)
```

<a id="sym-1549840"></a>

## StructSerializer::GenerateStatesForIteratable

Source/Runtime/Serialization/Private/StructSerializer.cpp, строка 82 · function

```
TArray<FStructSerializerState> StructSerializer::GenerateStatesForIteratable(FStructSerializerState & CurrentState,const FStructSerializerPolicies & Policies)
```

AST · строки 82–114

```
84 Операция — using TScriptHelperType = typename TScriptHelper_InContainer<IteratablePropertyType>::Type;
85 Объявляет — TArray<FStructSerializerState> OutStates;
87 Объявляет — IteratablePropertyType* IteratableProperty = CastFieldChecked<IteratablePropertyType>(CurrentState.ValueProperty);
88 Объявляет — TScriptHelperType ScriptHelper(IteratableProperty, CurrentState.ValueData);
90 Объявляет — const int32 NumOutStates = CurrentState.ElementIndex != INDEX_NONE ? ScriptHelper.Num() : 1;
91 Вызывает OutStates.Reserve(NumOutStates)
94 Если (CurrentState.ElementIndex != INDEX_NONE)
96   Если (ScriptHelper.IsValidIndex(CurrentState.ElementIndex))
98     Вызывает OutStates.Add(CreateItemState(ScriptHelper, IteratableProperty, CurrentState.ElementIndex, Policies, EStructSerializerStateFlags::WritingContainerElement))
101 Иначе
104   Цикл — for (int32 Index = ScriptHelper.Num() - 1; Index >= 0; --Index)
106     Если (ScriptHelper.IsValidIndex(Index))
108       Вызывает OutStates.Push(CreateItemState(ScriptHelper, IteratableProperty, Index, Policies, EStructSerializerStateFlags::None))
113 Возвращает OutStates
```

<a id="sym-1549841"></a>

## StructSerializer::SerializeIterable

Source/Runtime/Serialization/Private/StructSerializer.cpp, строка 117 · function

```
void StructSerializer::SerializeIterable(FStructSerializerState & CurrentState,TArray<FStructSerializerState> & StateStack,IStructSerializerBackend & Backend,const FStructSerializerPolicies & Policies)
```

AST · строки 117–145

```
119 Если (!CurrentState.HasBeenProcessed)
122   Если (!EnumHasAnyFlags(CurrentState.StateFlags, EStructSerializerStateFlags::WritingContainerElement))
124     Вызывает BeginIteratable(Backend, CurrentState, Policies)
127   Если (!(CurrentState.ValueProperty->IsA<FArrayProperty>() && Backend.WritePODArray(CurrentState)))
129     Записывает в CurrentState.HasBeenProcessed значение true
130     Вызывает StateStack.Push(CurrentState)
133     Перебор — for (FStructSerializerState& State : GenerateStatesForIteratable<IteratablePropertyType>(CurrentState, Policies))
135       Вызывает StateStack.Push(MoveTemp(State))
140 Иначе
140   Если (!EnumHasAnyFlags(CurrentState.StateFlags, EStructSerializerStateFlags::WritingContainerElement))
143     Вызывает EndIteratable(Backend, CurrentState, Policies)
```

<a id="sym-1549842"></a>

## StructSerializer::SerializeOptional

Source/Runtime/Serialization/Private/StructSerializer.cpp, строка 147 · function

```
void StructSerializer::SerializeOptional(FStructSerializerState & CurrentState,TArray<FStructSerializerState> & StateStack,IStructSerializerBackend & Backend)
```

AST · строки 147–172

```
149 Если (!CurrentState.HasBeenProcessed)
151   Вызывает Backend.BeginStructure(CurrentState)
153   Записывает в CurrentState.HasBeenProcessed значение true
154   Вызывает StateStack.Push(CurrentState)
156   Объявляет — const FOptionalProperty* OptionalProperty = CastFieldChecked<FOptionalProperty>(CurrentState.ValueProperty);
157   Объявляет — FProperty* InnerProperty = OptionalProperty->GetValueProperty();
158   Объявляет — const void* ValueData = CurrentState.ValueProperty->ContainerPtrToValuePtr<void>(CurrentState.ValueData);
159   Если (const void* InnerValue = OptionalProperty->GetValuePointerForReadIfSet(ValueData))
161     Объявляет — FStructSerializerState NewState;
162     Записывает в NewState.ValueData значение InnerValue
163     Записывает в NewState.ValueProperty значение InnerProperty
164     Записывает в NewState.FieldType значение InnerProperty->GetClass()
165     Вызывает StateStack.Add(NewState)
168 Иначе
170   Вызывает Backend.EndStructure(CurrentState)
```

<a id="sym-1549843"></a>

## StructSerializer::SerializeStaticArray

Source/Runtime/Serialization/Private/StructSerializer.cpp, строка 174 · function

```
void StructSerializer::SerializeStaticArray(FStructSerializerState & CurrentState,IStructSerializerBackend & Backend)
```

AST · строки 174–192

```
176 Если (CurrentState.ElementIndex != INDEX_NONE)
178   Если (CurrentState.ElementIndex < CurrentState.ValueProperty->ArrayDim)
180     Вызывает Backend.WriteProperty(CurrentState, CurrentState.ElementIndex)
183 Иначе
185   Вызывает Backend.BeginArray(CurrentState)
186   Цикл — for (int32 ArrayIndex = 0; ArrayIndex < CurrentState.ValueProperty->ArrayDim; ++ArrayIndex)
188     Вызывает Backend.WriteProperty(CurrentState, ArrayIndex)
190   Вызывает Backend.EndArray(CurrentState)
```

<a id="sym-1549844"></a>

## StructSerializer::GenerateStructureStates

Source/Runtime/Serialization/Private/StructSerializer.cpp, строка 194 · function

```
TArray<FStructSerializerState> StructSerializer::GenerateStructureStates(FStructSerializerState & CurrentState,const FStructSerializerPolicies & Policies)
```

AST · строки 194–232

```
196 Объявляет — TArray<FStructSerializerState> NewStates;
198 Объявляет — const void* ValueData = CurrentState.ValueData;
200 Если (CurrentState.ValueType)
202   Если (CurrentState.ValueProperty)
204     Объявляет — FFieldVariant Outer = CurrentState.ValueProperty->GetOwnerVariant();
205     Если ((Outer.ToField() == nullptr) || (Outer.ToField()->GetClass() != FArrayProperty::StaticClass()))
207       Объявляет — const int32 ContainerAddressIndex = CurrentState.ElementIndex != INDEX_NONE ? CurrentState.ElementIndex : 0;
208       Записывает в ValueData значение CurrentState.ValueProperty->ContainerPtrToValuePtr<void>(CurrentState.ValueData, ContainerAddressIndex)
212   Цикл — for (TFieldIterator<FProperty> It(CurrentState.ValueType, EFieldIteratorFlags::IncludeSuper); It; ++It)
215     Если (Policies.PropertyFilter && !Policies.PropertyFilter(*It, CurrentState.ValueProperty))
217       Переходит к следующей итерации — continue;
220     Объявляет — FStructSerializerState NewState;
222     Записывает в NewState.ValueData значение ValueData
223     Записывает в NewState.ValueProperty значение *It
224     Записывает в NewState.FieldType значение It->GetClass()
227     Вызывает NewStates.Add(MoveTemp(NewState))
231 Возвращает NewStates
```

<a id="sym-1549845"></a>

## StructSerializer::GenerateStructureArrayStates

Source/Runtime/Serialization/Private/StructSerializer.cpp, строка 234 · function

```
TArray<FStructSerializerState> StructSerializer::GenerateStructureArrayStates(FStructSerializerState & CurrentState,const FStructSerializerPolicies & Policies)
```

AST · строки 234–252

```
236 Объявляет — TArray<FStructSerializerState> NewStates;
239 Цикл — for (int32 Index = CurrentState.ValueProperty->ArrayDim - 1; Index >= 0; --Index)
241   Объявляет — FStructSerializerState NewState;
243   Записывает в NewState.ValueData значение CurrentState.ValueData
244   Записывает в NewState.ValueProperty значение CurrentState.ValueProperty
245   Записывает в NewState.ElementIndex значение Index
248   Вызывает NewStates.Add(MoveTemp(NewState))
251 Возвращает NewStates
```

<a id="sym-1549846"></a>

## StructSerializer::GetValueType

Source/Runtime/Serialization/Private/StructSerializer.cpp, строка 254 · function

```
UStruct * StructSerializer::GetValueType(const FStructSerializerState & State)
```

AST · строки 254–272

```
256 Объявляет — UStruct* ValueType = nullptr;
258 Если (State.ValueProperty != nullptr)
261   Если (FStructProperty* StructProperty = CastField<FStructProperty>(State.ValueProperty))
263     Записывает в ValueType значение StructProperty->Struct
265   Иначе
265     Если (FObjectPropertyBase* ObjectProperty = CastField<FObjectPropertyBase>(State.ValueProperty))
267       Записывает в ValueType значение ObjectProperty->PropertyClass
271 Возвращает ValueType
```

<a id="sym-1549847"></a>

## StructSerializer::SerializeStructInStaticArray

Source/Runtime/Serialization/Private/StructSerializer.cpp, строка 274 · function

```
void StructSerializer::SerializeStructInStaticArray(FStructSerializerState & CurrentState,TArray<FStructSerializerState> & StateStack,IStructSerializerBackend & Backend,const FStructSerializerPolicies & Policies)
```

AST · строки 274–293

```
276 Если (!CurrentState.HasBeenProcessed)
279   Записывает в CurrentState.HasBeenProcessed значение true
280   Вызывает StateStack.Push(CurrentState)
282   Вызывает Backend.BeginArray(CurrentState)
284   Перебор — for (FStructSerializerState& NewState : GenerateStructureArrayStates(CurrentState, Policies))
286     Вызывает StateStack.Push(MoveTemp(NewState))
289 Иначе
291   Вызывает Backend.EndArray(CurrentState)
```

<a id="sym-1549848"></a>

## StructSerializer::SerializeStruct

Source/Runtime/Serialization/Private/StructSerializer.cpp, строка 295 · function

```
void StructSerializer::SerializeStruct(FStructSerializerState & CurrentState,TArray<FStructSerializerState> & StateStack,IStructSerializerBackend & Backend,const FStructSerializerPolicies & Policies)
```

AST · строки 295–334

```
297 Если (CurrentState.ValueProperty && CurrentState.ValueProperty->ArrayDim > 1 && CurrentState.ElementIndex == INDEX_NONE)
299   Вызывает SerializeStructInStaticArray(CurrentState, StateStack, Backend, Policies)
301 Иначе
303   Если (!CurrentState.HasBeenProcessed)
305     Если (UStruct* ValueType = GetValueType(CurrentState))
307       Записывает в CurrentState.ValueType значение ValueType
310     Если (CurrentState.ValueProperty)
312       Вызывает Backend.BeginStructure(CurrentState)
315     Записывает в CurrentState.HasBeenProcessed значение true
316     Вызывает StateStack.Push(CurrentState)
318     Объявляет — TArray<FStructSerializerState> NewStates = GenerateStructureStates(CurrentState, Policies);
321     Цикл — for (int32 Index = NewStates.Num() - 1; Index >= 0; --Index)
323       Вызывает StateStack.Push(MoveTemp(NewStates[Index]))
326   Иначе
328     Если (CurrentState.ValueProperty)
330       Вызывает Backend.EndStructure(CurrentState)
```

<a id="sym-1549849"></a>

## StructSerializer::Serialize

Source/Runtime/Serialization/Private/StructSerializer.cpp, строка 336 · function

```
void StructSerializer::Serialize(FStructSerializerState InitialState,IStructSerializerBackend & Backend,const FStructSerializerPolicies & Policies)
```

AST · строки 336–394

```
338 Объявляет — TArray<FStructSerializerState> StateStack;
339 Вызывает StateStack.Push(MoveTemp(InitialState))
342 Вызывает Backend.BeginStructure(FStructSerializerState())
346 Цикл с условием — while (StateStack.Num() > 0)
348   Объявляет — FStructSerializerState CurrentState = StateStack.Pop(EAllowShrinking::No);
351   Если (!CurrentState.ValueProperty || CastField<FStructProperty>(CurrentState.ValueProperty))
353     Вызывает SerializeStruct(CurrentState, StateStack, Backend, Policies)
357   Иначе
357     Если (CastField<FArrayProperty>(CurrentState.ValueProperty))
359       Вызывает SerializeIterable<FArrayProperty>(CurrentState, StateStack, Backend, Policies)
363     Иначе
363       Если (CastField<FMapProperty>(CurrentState.ValueProperty))
365         Вызывает SerializeIterable<FMapProperty>(CurrentState, StateStack, Backend, Policies)
369       Иначе
369         Если (CastField<FSetProperty>(CurrentState.ValueProperty))
371           Вызывает SerializeIterable<FSetProperty>(CurrentState, StateStack, Backend, Policies)
375         Иначе
375           Если (CastField<FOptionalProperty>(CurrentState.ValueProperty))
377             Вызывает SerializeOptional(CurrentState, StateStack, Backend)
381           Иначе
381             Если (CurrentState.ValueProperty->ArrayDim > 1)
383               Вызывает SerializeStaticArray(CurrentState, Backend)
387             Иначе
389               Вызывает Backend.WriteProperty(CurrentState)
393 Вызывает Backend.EndStructure(FStructSerializerState())
```

<a id="sym-1549850"></a>

## FStructSerializer::Serialize

Source/Runtime/Serialization/Private/StructSerializer.cpp, строка 400 · function

```
void FStructSerializer::Serialize(const void * Struct,UStruct & TypeInfo,IStructSerializerBackend & Backend,const FStructSerializerPolicies & Policies)
```

AST · строки 400–411

```
402 Вызывает check(Struct != nullptr)
404 Объявляет — FStructSerializerState NewState;
406 Записывает в NewState.ValueData значение Struct
407 Записывает в NewState.ValueType значение &TypeInfo
410 Вызывает StructSerializer::Serialize(MoveTemp(NewState), Backend, Policies)
```

<a id="sym-1549851"></a>

## FStructSerializer::SerializeElement

Source/Runtime/Serialization/Private/StructSerializer.cpp, строка 413 · function

```
void FStructSerializer::SerializeElement(const void * Address,FProperty * Property,int32 ElementIndex,IStructSerializerBackend & Backend,const FStructSerializerPolicies & Policies)
```

AST · строки 413–435

```
415 Вызывает check(Address != nullptr)
416 Вызывает check(Property != nullptr)
419 Объявляет — FStructSerializerState NewState;
421 Записывает в NewState.ValueData значение Address
422 Записывает в NewState.ElementIndex значение ElementIndex
423 Записывает в NewState.StateFlags значение ElementIndex != INDEX_NONE ? EStructSerializerStateFlags::WritingContainerElement : EStructSerializerStateFlags::None
424 Записывает в NewState.ValueProperty значение Property
425 Записывает в NewState.FieldType значение Property->GetClass()
428 Если (Policies.MapSerialization == EStructSerializerMapPolicies::KeyValuePair && ElementIndex != INDEX_NONE)
430   Вызывает UE_LOGF(LogSerialization, Warning, "SerializeElement skipped map property %ls. Only supports maps as array.", *Property->GetFName().ToString())
431   Завершает вызов без значения
434 Вызывает StructSerializer::Serialize(MoveTemp(NewState), Backend, Policies)
```

<a id="sym-1549852"></a>

## StructSerializerTest::CopyKeys

Source/Runtime/Serialization/Private/Tests/StructSerializerTest.cpp, строка 32 · function

```
void StructSerializerTest::CopyKeys(TMap<KeyType,ValueType> & OutMap,const TMap<KeyType,ValueType> & SourceMap)
```

AST · строки 32–39

```
34 Вызывает OutMap.Empty(SourceMap.Num())
35 Вызывает Algo::ForEach(SourceMap, [&OutMap](const TPair<KeyType, ValueType>& Other) { OutMap.Add(Other.Key); })
```

<a id="sym-1549853"></a>

## StructSerializerTest::CopyKeys::__anon071378410102

Source/Runtime/Serialization/Private/Tests/StructSerializerTest.cpp, строка 36 · function

```
StructSerializerTest::CopyKeys::__anon071378410102(const TPair<KeyType, ValueType>& Other)
```

Лямбда AST · строки 36–38

```
35 Захват лямбды — [&OutMap]
37 Вызывает OutMap.Add(Other.Key)
```

<a id="sym-1549854"></a>

## StructSerializerTest::CopyKeys

Source/Runtime/Serialization/Private/Tests/StructSerializerTest.cpp, строка 42 · function

```
void StructSerializerTest::CopyKeys(TMap<FString,FVector> & OutMap,const TMap<FString,FVector> & SourceMap)
```

AST · строки 42–49

```
44 Вызывает OutMap.Empty(SourceMap.Num())
45 Вызывает Algo::ForEach(SourceMap, [&OutMap](const TPair<FString, FVector>& Other) { OutMap.Add(Other.Key, FVector(76.7f)); })
```

<a id="sym-1549855"></a>

## StructSerializerTest::CopyKeys::__anon071378410202

Source/Runtime/Serialization/Private/Tests/StructSerializerTest.cpp, строка 46 · function

```
StructSerializerTest::CopyKeys::__anon071378410202(const TPair<FString, FVector>& Other)
```

Лямбда AST · строки 46–48

```
45 Захват лямбды — [&OutMap]
47 Вызывает OutMap.Add(Other.Key, FVector(76.7f))
```

<a id="sym-1549856"></a>

## StructSerializerTest::CopyKeys

Source/Runtime/Serialization/Private/Tests/StructSerializerTest.cpp, строка 52 · function

```
void StructSerializerTest::CopyKeys(TMap<FString,FStructSerializerBuiltinTestStruct> & OutMap,const TMap<FString,FStructSerializerBuiltinTestStruct> & SourceMap)
```

AST · строки 52–59

```
54 Вызывает OutMap.Empty(SourceMap.Num())
55 Вызывает Algo::ForEach(SourceMap, [&OutMap](const TPair<FString, FStructSerializerBuiltinTestStruct>& Other) { OutMap.Add(Other.Key, { NoInit }); })
```

<a id="sym-1549857"></a>

## StructSerializerTest::CopyKeys::__anon071378410302

Source/Runtime/Serialization/Private/Tests/StructSerializerTest.cpp, строка 56 · function

```
StructSerializerTest::CopyKeys::__anon071378410302(const TPair<FString, FStructSerializerBuiltinTestStruct>& Other)
```

Лямбда AST · строки 56–58

```
55 Захват лямбды — [&OutMap]
57 Вызывает OutMap.Add(Other.Key, { NoInit })
```

<a id="sym-1549858"></a>

## StructSerializerTest::ValidateNumerics

Source/Runtime/Serialization/Private/Tests/StructSerializerTest.cpp, строка 63 · function

```
void StructSerializerTest::ValidateNumerics(const FStructSerializerNumericTestStruct & Struct1,const FStructSerializerNumericTestStruct & Struct2)
```

AST · строки 63–75

```
65 Вызывает CHECK_EQUALS(TEXT("Numerics.Int8 value must be the same before and after de-/serialization"), Struct1.Int8, Struct2.Int8)
66 Вызывает CHECK_EQUALS(TEXT("Numerics.Int16 value must be the same before and after de-/serialization"), Struct1.Int16, Struct2.Int16)
67 Вызывает CHECK_EQUALS(TEXT("Numerics.Int32 value must be the same before and after de-/serialization"), Struct1.Int32, Struct2.Int32)
68 Вызывает CHECK_EQUALS(TEXT("Numerics.Int64 value must be the same before and after de-/serialization"), Struct1.Int64, Struct2.Int64)
69 Вызывает CHECK_EQUALS(TEXT("Numerics.UInt8 value must be the same before and after de-/serialization"), Struct1.UInt8, Struct2.UInt8)
70 Вызывает CHECK_EQUALS(TEXT("Numerics.UInt16 value must be the same before and after de-/serialization"), Struct1.UInt16, Struct2.UInt16)
71 Вызывает CHECK_EQUALS(TEXT("Numerics.UInt32 value must be the same before and after de-/serialization"), Struct1.UInt32, Struct2.UInt32)
72 Вызывает CHECK_EQUALS(TEXT("Numerics.UInt64 value must be the same before and after de-/serialization"), Struct1.UInt64, Struct2.UInt64)
73 Вызывает CHECK_EQUALS(TEXT("Numerics.Float value must be the same before and after de-/serialization"), Struct1.Float, Struct2.Float)
74 Вызывает CHECK_EQUALS(TEXT("Numerics.Double value must be the same before and after de-/serialization"), Struct1.Double, Struct2.Double)
```

<a id="sym-1549859"></a>

## StructSerializerTest::ValidateBooleans

Source/Runtime/Serialization/Private/Tests/StructSerializerTest.cpp, строка 77 · function

```
void StructSerializerTest::ValidateBooleans(const FStructSerializerBooleanTestStruct & Struct1,const FStructSerializerBooleanTestStruct & Struct2)
```

AST · строки 77–89

```
79 Вызывает CHECK_EQUALS(TEXT("Booleans.BoolFalse must be the same before and after de-/serialization"), Struct1.BoolFalse, Struct2.BoolFalse)
80 Вызывает CHECK_EQUALS(TEXT("Booleans.BoolTrue must be the same before and after de-/serialization"), Struct1.BoolTrue, Struct2.BoolTrue)
81 Вызывает CHECK_EQUALS(TEXT("Booleans.Bitfield0 must be the same before and after de-/serialization"), Struct1.Bitfield0, Struct2.Bitfield0)
82 Вызывает CHECK_EQUALS(TEXT("Booleans.Bitfield1 must be the same before and after de-/serialization"), Struct1.Bitfield1, Struct2.Bitfield1)
83 Вызывает CHECK_EQUALS(TEXT("Booleans.Bitfield2Set must be the same before and after de-/serialization"), Struct1.Bitfield2Set, Struct2.Bitfield2Set)
84 Вызывает CHECK_EQUALS(TEXT("Booleans.Bitfield3 must be the same before and after de-/serialization"), Struct1.Bitfield3, Struct2.Bitfield3)
85 Вызывает CHECK_EQUALS(TEXT("Booleans.Bitfield4Set must be the same before and after de-/serialization"), Struct1.Bitfield4Set, Struct2.Bitfield4Set)
86 Вызывает CHECK_EQUALS(TEXT("Booleans.Bitfield5Set must be the same before and after de-/serialization"), Struct1.Bitfield5Set, Struct2.Bitfield5Set)
87 Вызывает CHECK_EQUALS(TEXT("Booleans.Bitfield6 must be the same before and after de-/serialization"), Struct1.Bitfield6, Struct2.Bitfield6)
88 Вызывает CHECK_EQUALS(TEXT("Booleans.Bitfield7 must be the same before and after de-/serialization"), Struct1.Bitfield7Set, Struct2.Bitfield7Set)
```

<a id="sym-1549860"></a>

## StructSerializerTest::ValidateObjects

Source/Runtime/Serialization/Private/Tests/StructSerializerTest.cpp, строка 91 · function

```
void StructSerializerTest::ValidateObjects(const FStructSerializerObjectTestStruct & Struct1,const FStructSerializerObjectTestStruct & Struct2)
```

AST · строки 91–103

```
93 Вызывает CHECK_EQUALS(TEXT("Objects.RawClass must be the same before and after de-/serialization"), Struct1.RawClass, Struct2.RawClass)
94 Вызывает CHECK_EQUALS(TEXT("Objects.WrappedClass must be the same before and after de-/serialization"), Struct1.WrappedClass, Struct2.WrappedClass)
95 Вызывает CHECK_EQUALS(TEXT("Objects.SubClass must be the same before and after de-/serialization"), Struct1.SubClass, Struct2.SubClass)
96 Вызывает CHECK_EQUALS(TEXT("Objects.SoftClass must be the same before and after de-/serialization"), Struct1.SoftClass, Struct2.SoftClass)
97 Вызывает CHECK_EQUALS(TEXT("Objects.RawObject must be the same before and after de-/serialization"), Struct1.RawObject, Struct2.RawObject)
98 Вызывает CHECK_EQUALS(TEXT("Objects.WrappedObject must be the same before and after de-/serialization"), Struct1.WrappedObject, Struct2.WrappedObject)
99 Вызывает CHECK_EQUALS(TEXT("Objects.WeakObject must be the same before and after de-/serialization"), Struct1.WeakObject, Struct2.WeakObject)
100 Вызывает CHECK_EQUALS(TEXT("Objects.SoftObject must be the same before and after de-/serialization"), Struct1.SoftObject, Struct2.SoftObject)
101 Вызывает CHECK_EQUALS(TEXT("Objects.ClassPath must be the same before and after de-/serialization"), Struct1.ClassPath, Struct2.ClassPath)
102 Вызывает CHECK_EQUALS(TEXT("Objects.ObjectPath must be the same before and after de-/serialization"), Struct1.ObjectPath, Struct2.ObjectPath)
```

<a id="sym-1549861"></a>

## StructSerializerTest::ValidateBuiltIns

Source/Runtime/Serialization/Private/Tests/StructSerializerTest.cpp, строка 105 · function

```
void StructSerializerTest::ValidateBuiltIns(const FStructSerializerBuiltinTestStruct & Struct1,const FStructSerializerBuiltinTestStruct & Struct2)
```

AST · строки 105–118

```
107 Вызывает CHECK_EQUALS(TEXT("Builtins.Guid must be the same before and after de-/serialization"), Struct1.Guid, Struct2.Guid)
108 Вызывает CHECK_EQUALS(TEXT("Builtins.Name must be the same before and after de-/serialization"), Struct1.Name, Struct2.Name)
109 Вызывает CHECK_EQUALS(TEXT("Builtins.String must be the same before and after de-/serialization"), Struct1.String, Struct2.String)
110 Вызывает CHECK_EQUALS(TEXT("Builtins.Text must be the same before and after de-/serialization"), Struct1.Text.ToString(), Struct2.Text.ToString())
111 Вызывает CHECK_EQUALS(TEXT("Builtins.Datetime must be the same before and after de-/serialization"), Struct1.Datetime, Struct2.Datetime)
112 Вызывает CHECK_EQUALS(TEXT("Builtins.Timespan must be the same before and after de-/serialization"), Struct1.Timespan, Struct2.Timespan)
113 Вызывает CHECK_EQUALS(TEXT("Builtins.Vector must be the same before and after de-/serialization"), Struct1.Vector, Struct2.Vector)
114 Вызывает CHECK_EQUALS(TEXT("Builtins.Vector4 must be the same before and after de-/serialization"), Struct1.Vector4, Struct2.Vector4)
115 Вызывает CHECK_EQUALS(TEXT("Builtins.Rotator must be the same before and after de-/serialization"), Struct1.Rotator, Struct2.Rotator)
116 Вызывает CHECK_EQUALS(TEXT("Builtins.Quat must be the same before and after de-/serialization"), Struct1.Quat, Struct2.Quat)
117 Вызывает CHECK_EQUALS(TEXT("Builtins.Color must be the same before and after de-/serialization"), Struct1.Color, Struct2.Color)
```

<a id="sym-1549862"></a>

## StructSerializerTest::ValidateArrays

Source/Runtime/Serialization/Private/Tests/StructSerializerTest.cpp, строка 120 · function

```
void StructSerializerTest::ValidateArrays(const FStructSerializerArrayTestStruct & Struct1,const FStructSerializerArrayTestStruct & Struct2)
```

AST · строки 120–132

```
122 Вызывает CHECK_EQUALS(TEXT("Arrays.Int32Array must be the same before and after de-/serialization"), Struct1.Int32Array, Struct2.Int32Array)
123 Вызывает CHECK_EQUALS(TEXT("Arrays.ByteArray must be the same before and after de-/serialization"), Struct1.ByteArray, Struct2.ByteArray)
124 Вызывает CHECK_EQUALS(TEXT("Arrays.StaticSingleElement[0] must be the same before and after de-/serialization"), Struct1.StaticSingleElement[0], Struct2.StaticSingleElement[0])
125 Вызывает CHECK_EQUALS(TEXT("Arrays.StaticInt32Array[0] must be the same before and after de-/serialization"), Struct1.StaticInt32Array[0], Struct2.StaticInt32Array[0])
126 Вызывает CHECK_EQUALS(TEXT("Arrays.StaticInt32Array[1] must be the same before and after de-/serialization"), Struct1.StaticInt32Array[1], Struct2.StaticInt32Array[1])
127 Вызывает CHECK_EQUALS(TEXT("Arrays.StaticInt32Array[2] must be the same before and after de-/serialization"), Struct1.StaticInt32Array[2], Struct2.StaticInt32Array[2])
128 Вызывает CHECK_EQUALS(TEXT("Arrays.StaticFloatArray[0] must be the same before and after de-/serialization"), Struct1.StaticFloatArray[0], Struct2.StaticFloatArray[0])
129 Вызывает CHECK_EQUALS(TEXT("Arrays.StaticFloatArray[1] must be the same before and after de-/serialization"), Struct1.StaticFloatArray[1], Struct2.StaticFloatArray[1])
130 Вызывает CHECK_EQUALS(TEXT("Arrays.StaticFloatArray[2] must be the same before and after de-/serialization"), Struct1.StaticFloatArray[2], Struct2.StaticFloatArray[2])
131 Вызывает CHECK_EQUALS(TEXT("Arrays.VectorArray must be the same before and after de-/serialization"), Struct1.VectorArray, Struct2.VectorArray)
```

<a id="sym-1549863"></a>

## StructSerializerTest::ValidateMaps

Source/Runtime/Serialization/Private/Tests/StructSerializerTest.cpp, строка 134 · function

```
void StructSerializerTest::ValidateMaps(const FStructSerializerMapTestStruct & Struct1,const FStructSerializerMapTestStruct & Struct2)
```

AST · строки 134–139

```
136 Вызывает CHECK_MESSAGE(TEXT("Maps.IntToStr must be the same before and after de-/serialization"), Struct1.IntToStr.OrderIndependentCompareEqual(Struct2.IntToStr))
137 Вызывает CHECK_MESSAGE(TEXT("Maps.StrToStr must be the same before and after de-/serialization"), Struct1.StrToStr.OrderIndependentCompareEqual(Struct2.StrToStr))
138 Вызывает CHECK_MESSAGE(TEXT("Maps.StrToVec must be the same before and after de-/serialization"), Struct1.StrToVec.OrderIndependentCompareEqual(Struct2.StrToVec))
```

<a id="sym-1549864"></a>

## StructSerializerTest::ValidateSets

Source/Runtime/Serialization/Private/Tests/StructSerializerTest.cpp, строка 141 · function

```
void StructSerializerTest::ValidateSets(const FStructSerializerSetTestStruct & Struct1,const FStructSerializerSetTestStruct & Struct2)
```

AST · строки 141–147

```
143 Вызывает CHECK_MESSAGE(TEXT("Sets.IntSet must be the same before and after de-/serialization"), Struct1.IntSet.Num() == Struct2.IntSet.Num() && Struct1.IntSet.Difference(Struct2.IntSet).Num() == 0)
144 Вызывает CHECK_MESSAGE(TEXT("Sets.StrSet must be the same before and after de-/serialization"), Struct1.StrSet.Num() == Struct2.StrSet.Num() && Struct1.StrSet.Difference(Struct2.StrSet).Num() == 0)
145 Вызывает CHECK_MESSAGE(TEXT("Sets.NameSet must be the same before and after de-/serialization"), Struct1.NameSet.Num() == Struct2.NameSet.Num() && Struct1.NameSet.Difference(Struct2.NameSet).Num() == 0)
146 Вызывает CHECK_MESSAGE(TEXT("Sets.StructSet must be the same before and after de-/serialization"), Struct1.StructSet.Num() == Struct2.StructSet.Num() && Struct1.StructSet.Difference(Struct2.StructSet).Num() == 0)
```

<a id="sym-1549865"></a>

## StructSerializerTest::ValidateOptionals

Source/Runtime/Serialization/Private/Tests/StructSerializerTest.cpp, строка 149 · function

```
void StructSerializerTest::ValidateOptionals(const FStructSerializerOptionalTestStruct & Struct1,const FStructSerializerOptionalTestStruct & Struct2)
```

AST · строки 149–159

```
151 Вызывает CHECK_EQUALS(TEXT("Optionals.StrOptional must be the same before and after de-/serialization"), Struct1.StrOptional, Struct2.StrOptional)
152 Вызывает CHECK_EQUALS(TEXT("Optionals.StrOptionalUnset must be the same before and after de-/serialization"), Struct1.StrOptionalUnset, Struct2.StrOptionalUnset)
153 Вызывает CHECK_EQUALS(TEXT("Optionals.IntOptional must be the same before and after de-/serialization"), Struct1.IntOptional, Struct2.IntOptional)
154 Вызывает CHECK_EQUALS(TEXT("Optionals.IntOptionalUnset must be the same before and after de-/serialization"), Struct1.IntOptionalUnset, Struct2.IntOptionalUnset)
155 Вызывает CHECK_EQUALS(TEXT("Optionals.NameOptional must be the same before and after de-/serialization"), Struct1.NameOptional, Struct2.NameOptional)
156 Вызывает CHECK_EQUALS(TEXT("Optionals.NameOptionalUnset must be the same before and after de-/serialization"), Struct1.NameOptionalUnset, Struct2.NameOptionalUnset)
157 Вызывает CHECK_EQUALS(TEXT("Optionals.StructOptional must be the same before and after de-/serialization"), Struct1.StructOptional, Struct2.StructOptional)
158 Вызывает CHECK_EQUALS(TEXT("Optionals.StructOptionalUnset must be the same before and after de-/serialization"), Struct1.StructOptionalUnset, Struct2.StructOptionalUnset)
```

<a id="sym-1549866"></a>

## StructSerializerTest::ValidateLWCSerializationBackwardCompatibility

Source/Runtime/Serialization/Private/Tests/StructSerializerTest.cpp, строка 161 · function

```
void StructSerializerTest::ValidateLWCSerializationBackwardCompatibility(const FStructSerializerLWCTypesTest & Struct1,const FStructSerializerNonLWCTypesTest & Struct2)
```

AST · строки 161–229

```
164 Вызывает CHECK_EQUALS(TEXT("LWC Vector must be deserialized to a Non-LWC Vector"), (FVector3f)Struct1.Vector, Struct2.Vector)
165 Вызывает CHECK_EQUALS(TEXT("LWC Vector2D must be deserialized to a Non-LWC Vector2D"), (FVector2f)Struct1.Vector2D, Struct2.Vector2D)
166 Вызывает CHECK_EQUALS(TEXT("LWC Vector4 must be deserialized to a Non-LWC Vector4"), (FVector4f)Struct1.Vector4, Struct2.Vector4)
167 Вызывает CHECK_EQUALS(TEXT("LWC Matrix must be deserialized to a Non-LWC Matrix"), (FMatrix44f)Struct1.Matrix, Struct2.Matrix)
168 Вызывает CHECK_EQUALS(TEXT("LWC Plane must be deserialized to a Non-LWC Plane"), (FPlane4f)Struct1.Plane, Struct2.Plane)
169 Вызывает CHECK_EQUALS(TEXT("LWC Quat must be deserialized to a Non-LWC Quat"), (FQuat4f)Struct1.Quat, Struct2.Quat)
170 Вызывает CHECK_EQUALS(TEXT("LWC Rotator must be deserialized to a Non-LWC Rotator"), (FRotator3f)Struct1.Rotator, Struct2.Rotator)
171 Вызывает CHECK_MESSAGE(TEXT("LWC Transform must be deserialized to a Non-LWC Transform"), Struct2.Transform.Equals((FTransform3f)Struct1.Transform))
172 Вызывает CHECK_EQUALS(TEXT("LWC Box must be deserialized to a Non-LWC Box"), (FBox3f)Struct1.Box, Struct2.Box)
173 Вызывает CHECK_EQUALS(TEXT("LWC Box2D must be deserialized to a Non-LWC Box2D"), (FBox2f)Struct1.Box2D, Struct2.Box2D)
174 Вызывает CHECK_EQUALS(TEXT("LWC BoxSphereBounds must be deserialized to a Non-LWC BoxSphereBounds"), (FBoxSphereBounds3f)Struct1.BoxSphereBounds, Struct2.BoxSphereBounds)
175 Вызывает CHECK_EQUALS(TEXT("LWC struct float must be the same when deserialized to a non-LWC struct float"), Struct1.Float, Struct2.Float)
176 Вызывает CHECK_EQUALS(TEXT("LWC struct double must be the same when deserialized to a non-LWC struct double"), Struct1.Double, Struct2.Double)
178 Объявляет — const bool bIsOrientedBoxEqual = Struct1.OrientedBox.AxisX == FVector(Struct2.OrientedBox.AxisX) && Struct1.OrientedBox.AxisY == FVector(Struct2.OrientedBox.AxisY) && Struct1.OrientedBox.AxisZ == FVector(Struct2.OrientedBox.AxisZ) && Struct1.OrientedBox.Center == FVector(Struct2.OrientedBox.Center) && Struct1.OrientedBox.ExtentX == Struct2.OrientedBox.ExtentX && Struct1.OrientedBox.ExtentY == Struct2.OrientedBox.ExtentY && Struct1.OrientedBox.ExtentZ == Struct2.OrientedBox.ExtentZ;
185 Вызывает CHECK_MESSAGE(TEXT("LWC OrientedBox must be deserialized to a Non-LWC OrientedBox"), bIsOrientedBoxEqual)
188 Объявляет — bool bAreArrayEqual = Struct1.VectorArray.Num() == Struct2.VectorArray.Num();
189 Цикл — for (int32 Index = 0; Index < Struct1.VectorArray.Num() && bAreArrayEqual; ++Index)
191   Если ((FVector3f)Struct1.VectorArray[Index] != Struct2.VectorArray[Index])
193     Записывает в bAreArrayEqual значение false
196 Вызывает CHECK_MESSAGE(TEXT("Array of LWC Vectors must be deserialized to an Array of Non-LWC Vectors"), bAreArrayEqual)
198 Объявляет — bool bAreMapsEqual = Struct1.StrToVec.Num() == Struct2.StrToVec.Num();
199 Перебор — for (const TPair<FString, FVector>& Struct1Pair : Struct1.StrToVec)
201   Объявляет — const FVector3f* Struct2Value = Struct2.StrToVec.Find(Struct1Pair.Key);
202   Если (Struct2Value == nullptr)
204     Записывает в bAreMapsEqual значение false
205     Выходит из ближайшего цикла или switch — break;
208   Объявляет — const FVector3f Value = *Struct2Value;
209   Если (Value != (FVector3f)Struct1Pair.Value)
211     Записывает в bAreMapsEqual значение false
212     Выходит из ближайшего цикла или switch — break;
215 Вызывает CHECK_MESSAGE(TEXT("Map of LWC Vectors must be deserialized to a Map of Non-LWC Vectors"), bAreMapsEqual)
217 Объявляет — bool bAreSetsEqual = Struct1.VectorSet.Num() == Struct2.VectorSet.Num();
218 Перебор — for (const FVector& Vector : Struct1.VectorSet)
221   Объявляет — const FVector3f FloatVector = (FVector3f)Vector;
222   Если (Struct2.VectorSet.Contains(FloatVector) == false)
224     Записывает в bAreSetsEqual значение false
225     Выходит из ближайшего цикла или switch — break;
228 Вызывает CHECK_MESSAGE(TEXT("Set of LWC Vectors must be deserialized to a Set of Non-LWC Vectors"), bAreSetsEqual)
```

<a id="sym-1549867"></a>

## StructSerializerTest::ValidateLWCDeserializationBackwardCompatibility

Source/Runtime/Serialization/Private/Tests/StructSerializerTest.cpp, строка 231 · function

```
void StructSerializerTest::ValidateLWCDeserializationBackwardCompatibility(const FStructSerializerNonLWCTypesTest & Struct1,const FStructSerializerLWCTypesTest & Struct2)
```

AST · строки 231–300

```
234 Вызывает CHECK_EQUALS(TEXT("Non-LWC Vector must be deserialized to a LWC Vector"), (FVector)Struct1.Vector, Struct2.Vector)
235 Вызывает CHECK_EQUALS(TEXT("Non-LWC Vector2D must be deserialized to a LWC Vector2D"), (FVector2D)Struct1.Vector2D, Struct2.Vector2D)
236 Вызывает CHECK_EQUALS(TEXT("Non-LWC Vector4 must be deserialized toa LWC Vector4"), (FVector4)Struct1.Vector4, Struct2.Vector4)
237 Вызывает CHECK_EQUALS(TEXT("Non-LWC Matrix must be deserialized to a LWC Matrix"), (FMatrix)Struct1.Matrix, Struct2.Matrix)
238 Вызывает CHECK_EQUALS(TEXT("Non-LWC Plane must be deserialized to a LWC Plane"), (FPlane)Struct1.Plane, Struct2.Plane)
239 Вызывает CHECK_EQUALS(TEXT("Non-LWC Quat must be deserialized to a LWC Quat"), (FQuat)Struct1.Quat, Struct2.Quat)
240 Вызывает CHECK_EQUALS(TEXT("Non-LWC Rotator must be deserialized to a LWC Rotator"), (FRotator)Struct1.Rotator, Struct2.Rotator)
241 Вызывает CHECK_MESSAGE(TEXT("Non-LWC Transform must be deserialized to a LWC Transform"), Struct2.Transform.Equals((FTransform)Struct1.Transform))
242 Вызывает CHECK_EQUALS(TEXT("Non-LWC Box must be deserialized to a LWC Box"), (FBox)Struct1.Box, Struct2.Box)
244 Вызывает CHECK_EQUALS(TEXT("Non-LWC Box2D must be deserialized to a LWC Box2D"), (FBox2D)Struct1.Box2D, Struct2.Box2D)
245 Вызывает CHECK_EQUALS(TEXT("Non-LWC BoxSphereBounds must be deserialized to a LWC BoxSphereBounds"), (FBoxSphereBounds)Struct1.BoxSphereBounds, Struct2.BoxSphereBounds)
246 Вызывает CHECK_EQUALS(TEXT("Non-LWC struct float must be the same when deserialized to a LWC struct float"), Struct1.Float, Struct2.Float)
247 Вызывает CHECK_EQUALS(TEXT("Non-LWC struct double must be the same when deserialized to a LWC struct double"), Struct1.Double, Struct2.Double)
249 Объявляет — const bool bIsOrientedBoxEqual = FVector(Struct1.OrientedBox.AxisX) == Struct2.OrientedBox.AxisX && FVector(Struct1.OrientedBox.AxisY) == Struct2.OrientedBox.AxisY && FVector(Struct1.OrientedBox.AxisZ) == Struct2.OrientedBox.AxisZ && FVector(Struct1.OrientedBox.Center) == Struct2.OrientedBox.Center && Struct1.OrientedBox.ExtentX == Struct2.OrientedBox.ExtentX && Struct1.OrientedBox.ExtentY == Struct2.OrientedBox.ExtentY && Struct1.OrientedBox.ExtentZ == Struct2.OrientedBox.ExtentZ;
256 Вызывает CHECK_MESSAGE(TEXT("Non-LWC OrientedBox must be deserialized to a LWC OrientedBox"), bIsOrientedBoxEqual)
259 Объявляет — bool bAreArrayEqual = Struct1.VectorArray.Num() == Struct2.VectorArray.Num();
260 Цикл — for (int32 Index = 0; Index < Struct1.VectorArray.Num() && bAreArrayEqual; ++Index)
262   Если ((FVector)Struct1.VectorArray[Index] != Struct2.VectorArray[Index])
264     Записывает в bAreArrayEqual значение false
267 Вызывает CHECK_MESSAGE(TEXT("Array of Non-LWC Vectors must be deserialized to an Array of LWC Vectors"), bAreArrayEqual)
269 Объявляет — bool bAreMapsEqual = Struct1.StrToVec.Num() == Struct2.StrToVec.Num();
270 Перебор — for (const TPair<FString, FVector3f>& Struct1Pair : Struct1.StrToVec)
272   Объявляет — const FVector* Struct2Value = Struct2.StrToVec.Find(Struct1Pair.Key);
273   Если (Struct2Value == nullptr)
275     Записывает в bAreMapsEqual значение false
276     Выходит из ближайшего цикла или switch — break;
279   Объявляет — const FVector Value = *Struct2Value;
280   Если (Value != (FVector)Struct1Pair.Value)
282     Записывает в bAreMapsEqual значение false
283     Выходит из ближайшего цикла или switch — break;
286 Вызывает CHECK_MESSAGE(TEXT("Map of Non-LWC Vectors must be deserialized to a Map of LWC Vectors"), bAreMapsEqual)
288 Объявляет — bool bAreSetsEqual = Struct1.VectorSet.Num() == Struct2.VectorSet.Num();
289 Перебор — for (const FVector3f& Vector : Struct1.VectorSet)
292   Объявляет — const FVector FloatVector = (FVector)Vector;
293   Если (Struct2.VectorSet.Contains(FloatVector) == false)
295     Записывает в bAreSetsEqual значение false
296     Выходит из ближайшего цикла или switch — break;
299 Вызывает CHECK_MESSAGE(TEXT("Set of Non-LWC Vectors must be deserialized to a Set of LWC Vectors"), bAreSetsEqual)
```

<a id="sym-1549868"></a>

## StructSerializerTest::ValidateLWCTypes

Source/Runtime/Serialization/Private/Tests/StructSerializerTest.cpp, строка 302 · function

```
void StructSerializerTest::ValidateLWCTypes(const FStructSerializerLWCTypesTest & Struct1,const FStructSerializerLWCTypesTest & Struct2)
```

AST · строки 302–331

```
304 Вызывает CHECK_EQUALS(TEXT("LWC Vector must be the same before and after de-serialization"), Struct1.Vector, Struct2.Vector)
305 Вызывает CHECK_EQUALS(TEXT("LWC Vector2D must be the same before and after de-serialization"), Struct1.Vector2D, Struct2.Vector2D)
306 Вызывает CHECK_EQUALS(TEXT("LWC Vector4 must be the same before and after de-serialization"), Struct1.Vector4, Struct2.Vector4)
307 Вызывает CHECK_EQUALS(TEXT("LWC Matrix must be the same before and after de-serialization"), Struct1.Matrix, Struct2.Matrix)
308 Вызывает CHECK_EQUALS(TEXT("LWC Plane must be the same before and after de-serialization"), Struct1.Plane, Struct2.Plane)
309 Вызывает CHECK_EQUALS(TEXT("LWC Quat must be the same before and after de-serialization"), Struct1.Quat, Struct2.Quat)
310 Вызывает CHECK_EQUALS(TEXT("LWC Rotator must be the same before and after de-serialization"), Struct1.Rotator, Struct2.Rotator)
311 Вызывает CHECK_MESSAGE(TEXT("LWC Transform must be the same before and after de-serialization"), Struct2.Transform.Equals(Struct1.Transform))
312 Вызывает CHECK_EQUALS(TEXT("LWC Box must be the same before and after de-serialization"), Struct1.Box, Struct2.Box)
314 Вызывает CHECK_EQUALS(TEXT("LWC Box2D must be the same before and after de-serialization"), Struct1.Box2D, Struct2.Box2D)
315 Вызывает CHECK_EQUALS(TEXT("LWC BoxSphereBounds must be the same before and after de-serialization"), Struct1.BoxSphereBounds, Struct2.BoxSphereBounds)
316 Вызывает CHECK_EQUALS(TEXT("LWC struct float must be the same before and after de-serialization"), Struct1.Float, Struct2.Float)
317 Вызывает CHECK_EQUALS(TEXT("LWC struct double must be the same before and after de-serialization"), Struct1.Double, Struct2.Double)
319 Объявляет — const bool bIsOrientedBoxEqual = Struct1.OrientedBox.AxisX == Struct2.OrientedBox.AxisX && Struct1.OrientedBox.AxisY == Struct2.OrientedBox.AxisY && Struct1.OrientedBox.AxisZ == Struct2.OrientedBox.AxisZ && Struct1.OrientedBox.Center == Struct2.OrientedBox.Center && Struct1.OrientedBox.ExtentX == Struct2.OrientedBox.ExtentX && Struct1.OrientedBox.ExtentY == Struct2.OrientedBox.ExtentY && Struct1.OrientedBox.ExtentZ == Struct2.OrientedBox.ExtentZ;
326 Вызывает CHECK_MESSAGE(TEXT("LWC OrientedBox must be the same before and after de-serialization"), bIsOrientedBoxEqual)
328 Вызывает CHECK_EQUALS(TEXT("LWC test - Arrays.VectorArray must be the same before and after de-/serialization"), Struct1.VectorArray, Struct2.VectorArray)
329 Вызывает CHECK_MESSAGE(TEXT("LWC test - Maps.StrToVec must be the same before and after de-/serialization"), Struct1.StrToVec.OrderIndependentCompareEqual(Struct2.StrToVec))
330 Вызывает CHECK_MESSAGE(TEXT("LWC test - Sets.VectorSet must be the same before and after de-/serialization"), Struct1.VectorSet.Num() == Struct2.VectorSet.Num() && Struct1.VectorSet.Difference(Struct2.VectorSet).Num() == 0)
```

<a id="sym-1549869"></a>

## StructSerializerTest::TestElementSerialization

Source/Runtime/Serialization/Private/Tests/StructSerializerTest.cpp, строка 334 · function

```
void StructSerializerTest::TestElementSerialization()
```

AST · строки 334–721

```
338 Объявляет — FStructSerializerTestStruct OriginalStruct;
339 Объявляет — UClass* ObjectTestClass = UObjectTest::StaticClass();
340 Объявляет — UObjectTest* ObjectTestObject = NewObject<UObjectTest>();
342 Записывает в OriginalStruct.Objects.RawClass значение ObjectTestClass
343 Записывает в OriginalStruct.Objects.WrappedClass значение ObjectTestClass
344 Записывает в OriginalStruct.Objects.SubClass значение ObjectTestClass
345 Записывает в OriginalStruct.Objects.SoftClass значение ObjectTestClass
346 Записывает в OriginalStruct.Objects.RawObject значение ObjectTestObject
347 Записывает в OriginalStruct.Objects.WrappedObject значение ObjectTestObject
348 Записывает в OriginalStruct.Objects.WeakObject значение ObjectTestObject
349 Записывает в OriginalStruct.Objects.SoftObject значение ObjectTestObject
350 Записывает в OriginalStruct.Objects.ClassPath значение ObjectTestClass
351 Записывает в OriginalStruct.Objects.ObjectPath значение ObjectTestObject
354 Объявляет — FStructSerializerPolicies Policies;
355 Записывает в Policies.MapSerialization значение EStructSerializerMapPolicies::Array
357 Объявляет — FStructDeserializerPolicies DeserializerPolicies;
358 Записывает в DeserializerPolicies.MissingFields значение EStructDeserializerErrorPolicies::Warning
359 Записывает в DeserializerPolicies.MapPolicies значение EStructDeserializerMapPolicies::Array
363 Объявляет — FStructSerializerTestStruct TestStruct = OriginalStruct;
365 Объявляет — TArray<uint8> Buffer;
366 Объявляет — FMemoryReader Reader(Buffer);
367 Объявляет — FMemoryWriter Writer(Buffer);
369 Объявляет — TSerializerBackend SerializerBackend(Writer, EStructSerializerBackendFlags::Default);
370 Объявляет — TDeserializerBackend DeserializerBackend(Reader);
372 Объявляет — const FName Member = GET_MEMBER_NAME_CHECKED(FStructSerializerTestStruct, Numerics);
373 Объявляет — FProperty* Property = FindFProperty<FProperty>(FStructSerializerTestStruct::StaticStruct(), Member);
374 Вызывает FStructSerializer::SerializeElement(&TestStruct, Property, INDEX_NONE, SerializerBackend, Policies)
376 Объявляет — FStructSerializerTestStruct TestStruct2(NoInit);
377 Вызывает CHECK_MESSAGE(TEXT("Deserialization must succeed"), FStructDeserializer::DeserializeElement(&TestStruct2, *FStructSerializerTestStruct::StaticStruct(), INDEX_NONE, DeserializerBackend, DeserializerPolicies))
379 Вызывает ValidateNumerics(TestStruct.Numerics, TestStruct2.Numerics)
384 Объявляет — TArray<uint8> Buffer;
385 Объявляет — FMemoryReader Reader(Buffer);
386 Объявляет — FMemoryWriter Writer(Buffer);
388 Объявляет — TSerializerBackend SerializerBackend(Writer, EStructSerializerBackendFlags::Default);
389 Объявляет — TDeserializerBackend DeserializerBackend(Reader);
391 Объявляет — FStructSerializerTestStruct TestStruct = OriginalStruct;
392 Объявляет — const FName Member = GET_MEMBER_NAME_CHECKED(FStructSerializerTestStruct, Booleans);
393 Объявляет — FProperty* Property = FindFProperty<FProperty>(FStructSerializerTestStruct::StaticStruct(), Member);
394 Вызывает FStructSerializer::SerializeElement(&TestStruct, Property, INDEX_NONE, SerializerBackend, Policies)
396 Объявляет — FStructSerializerTestStruct TestStruct2(NoInit);
397 Вызывает CHECK_MESSAGE(TEXT("Deserialization must succeed"), FStructDeserializer::DeserializeElement(&TestStruct2, *FStructSerializerTestStruct::StaticStruct(), INDEX_NONE, DeserializerBackend, DeserializerPolicies))
399 Вызывает ValidateBooleans(TestStruct.Booleans, TestStruct2.Booleans)
404 Объявляет — TArray<uint8> Buffer;
405 Объявляет — FMemoryReader Reader(Buffer);
406 Объявляет — FMemoryWriter Writer(Buffer);
408 Объявляет — TSerializerBackend SerializerBackend(Writer, EStructSerializerBackendFlags::Default);
409 Объявляет — TDeserializerBackend DeserializerBackend(Reader);
411 Объявляет — FStructSerializerTestStruct TestStruct = OriginalStruct;
412 Объявляет — const FName Member = GET_MEMBER_NAME_CHECKED(FStructSerializerTestStruct, Objects);
413 Объявляет — FProperty* Property = FindFProperty<FProperty>(FStructSerializerTestStruct::StaticStruct(), Member);
414 Вызывает FStructSerializer::SerializeElement(&TestStruct, Property, INDEX_NONE, SerializerBackend, Policies)
416 Объявляет — FStructSerializerTestStruct TestStruct2(NoInit);
417 Вызывает CHECK_MESSAGE(TEXT("Deserialization must succeed"), FStructDeserializer::DeserializeElement(&TestStruct2, *FStructSerializerTestStruct::StaticStruct(), INDEX_NONE, DeserializerBackend, DeserializerPolicies))
419 Вызывает ValidateObjects(TestStruct.Objects, TestStruct2.Objects)
424 Объявляет — TArray<uint8> Buffer;
425 Объявляет — FMemoryReader Reader(Buffer);
426 Объявляет — FMemoryWriter Writer(Buffer);
428 Объявляет — TSerializerBackend SerializerBackend(Writer, EStructSerializerBackendFlags::Default);
429 Объявляет — TDeserializerBackend DeserializerBackend(Reader);
431 Объявляет — FStructSerializerTestStruct TestStruct = OriginalStruct;
432 Объявляет — const FName Member = GET_MEMBER_NAME_CHECKED(FStructSerializerTestStruct, Builtins);
433 Объявляет — FProperty* Property = FindFProperty<FProperty>(FStructSerializerTestStruct::StaticStruct(), Member);
434 Вызывает FStructSerializer::SerializeElement(&TestStruct, Property, INDEX_NONE, SerializerBackend, Policies)
436 Объявляет — FStructSerializerTestStruct TestStruct2(NoInit);
437 Вызывает CHECK_MESSAGE(TEXT("Deserialization must succeed"), FStructDeserializer::DeserializeElement(&TestStruct2, *FStructSerializerTestStruct::StaticStruct(), INDEX_NONE, DeserializerBackend, DeserializerPolicies))
439 Вызывает ValidateBuiltIns(TestStruct.Builtins, TestStruct2.Builtins)
444 Объявляет — TArray<uint8> Buffer;
445 Объявляет — FMemoryReader Reader(Buffer);
446 Объявляет — FMemoryWriter Writer(Buffer);
448 Объявляет — TSerializerBackend SerializerBackend(Writer, EStructSerializerBackendFlags::Default);
449 Объявляет — TDeserializerBackend DeserializerBackend(Reader);
451 Объявляет — FStructSerializerTestStruct TestStruct = OriginalStruct;
452 Объявляет — const FName Member = GET_MEMBER_NAME_CHECKED(FStructSerializerTestStruct, Arrays);
453 Объявляет — FProperty* Property = FindFProperty<FProperty>(FStructSerializerTestStruct::StaticStruct(), Member);
454 Вызывает FStructSerializer::SerializeElement(&TestStruct, Property, INDEX_NONE, SerializerBackend, Policies)
456 Объявляет — FStructSerializerTestStruct TestStruct2(NoInit);
457 Вызывает CHECK_MESSAGE(TEXT("Deserialization must succeed"), FStructDeserializer::DeserializeElement(&TestStruct2, *FStructSerializerTestStruct::StaticStruct(), INDEX_NONE, DeserializerBackend, DeserializerPolicies))
459 Вызывает ValidateArrays(TestStruct.Arrays, TestStruct2.Arrays)
464 Объявляет — TArray<uint8> Buffer;
465 Объявляет — FMemoryReader Reader(Buffer);
466 Объявляет — FMemoryWriter Writer(Buffer);
468 Объявляет — TSerializerBackend SerializerBackend(Writer, EStructSerializerBackendFlags::Default);
469 Объявляет — TDeserializerBackend DeserializerBackend(Reader);
471 Объявляет — FStructSerializerTestStruct TestStruct = OriginalStruct;
472 Объявляет — const FName Member = GET_MEMBER_NAME_CHECKED(FStructSerializerTestStruct, Maps);
473 Объявляет — FProperty* Property = FindFProperty<FProperty>(FStructSerializerTestStruct::StaticStruct(), Member);
474 Вызывает FStructSerializer::SerializeElement(&TestStruct, Property, INDEX_NONE, SerializerBackend, Policies)
476 Объявляет — FStructSerializerTestStruct TestStruct2(NoInit);
479 Вызывает CopyKeys(TestStruct2.Maps.IntToStr, TestStruct.Maps.IntToStr)
480 Вызывает CopyKeys(TestStruct2.Maps.StrToStr, TestStruct.Maps.StrToStr)
481 Вызывает CopyKeys(TestStruct2.Maps.StrToStruct, TestStruct.Maps.StrToStruct)
482 Вызывает CopyKeys(TestStruct2.Maps.StrToVec, TestStruct.Maps.StrToVec)
484 Вызывает CHECK_MESSAGE(TEXT("Deserialization must succeed"), FStructDeserializer::DeserializeElement(&TestStruct2, *FStructSerializerTestStruct::StaticStruct(), INDEX_NONE, DeserializerBackend, DeserializerPolicies))
486 Вызывает ValidateMaps(TestStruct.Maps, TestStruct2.Maps)
491 Объявляет — TArray<uint8> Buffer;
492 Объявляет — FMemoryReader Reader(Buffer);
493 Объявляет — FMemoryWriter Writer(Buffer);
495 Объявляет — TSerializerBackend SerializerBackend(Writer, EStructSerializerBackendFlags::Default);
496 Объявляет — TDeserializerBackend DeserializerBackend(Reader);
498 Объявляет — FStructSerializerTestStruct TestStruct = OriginalStruct;
499 Объявляет — const FName Member = GET_MEMBER_NAME_CHECKED(FStructSerializerTestStruct, Sets);
500 Объявляет — FProperty* Property = FindFProperty<FProperty>(FStructSerializerTestStruct::StaticStruct(), Member);
501 Вызывает FStructSerializer::SerializeElement(&TestStruct, Property, INDEX_NONE, SerializerBackend, Policies)
503 Объявляет — FStructSerializerTestStruct TestStruct2(NoInit);
504 Вызывает CHECK_MESSAGE(TEXT("Deserialization must succeed"), FStructDeserializer::DeserializeElement(&TestStruct2, *FStructSerializerTestStruct::StaticStruct(), INDEX_NONE, DeserializerBackend, DeserializerPolicies))
506 Вызывает ValidateSets(TestStruct.Sets, TestStruct2.Sets)
511 Объявляет — TArray<uint8> Buffer;
512 Объявляет — FMemoryReader Reader(Buffer);
513 Объявляет — FMemoryWriter Writer(Buffer);
515 Объявляет — TSerializerBackend SerializerBackend(Writer, EStructSerializerBackendFlags::Default);
516 Объявляет — TDeserializerBackend DeserializerBackend(Reader);
518 Объявляет — FStructSerializerTestStruct TestStruct = OriginalStruct;
519 Объявляет — const FName Member = GET_MEMBER_NAME_CHECKED(FStructSerializerTestStruct, Optionals);
520 Объявляет — FProperty* Property = FindFProperty<FProperty>(FStructSerializerTestStruct::StaticStruct(), Member);
521 Вызывает FStructSerializer::SerializeElement(&TestStruct, Property, INDEX_NONE, SerializerBackend, Policies)
531 Объявляет — FStructSerializerTestStruct TestStruct2(NoInit);
532 Записывает в TestStruct2.Optionals.StrOptionalUnset значение TestStruct.Optionals.StrOptional
533 Записывает в TestStruct2.Optionals.IntOptionalUnset значение TestStruct.Optionals.IntOptional
534 Записывает в TestStruct2.Optionals.NameOptionalUnset значение TestStruct.Optionals.NameOptional
535 Записывает в TestStruct2.Optionals.StructOptionalUnset значение TestStruct.Optionals.StructOptional
537 Вызывает CHECK_MESSAGE(TEXT("Deserialization must succeed"), FStructDeserializer::DeserializeElement(&TestStruct2, *FStructSerializerTestStruct::StaticStruct(), INDEX_NONE, DeserializerBackend, DeserializerPolicies))
539 Вызывает ValidateOptionals(TestStruct.Optionals, TestStruct2.Optionals)
544 Объявляет — TArray<uint8> Buffer;
545 Объявляет — FMemoryReader Reader(Buffer);
546 Объявляет — FMemoryWriter Writer(Buffer);
548 Объявляет — TSerializerBackend SerializerBackend(Writer, EStructSerializerBackendFlags::Default);
549 Объявляет — TDeserializerBackend DeserializerBackend(Reader);
551 Объявляет — FStructSerializerArrayTestStruct TestStruct = OriginalStruct.Arrays;
552 Объявляет — FStructSerializerArrayTestStruct TestStruct2(NoInit);
553 Вызывает TestStruct2.ByteArray.SetNumUninitialized(TestStruct.ByteArray.Num())
554 Записывает в TestStruct2.ByteArray[0] значение 89
555 Записывает в TestStruct2.ByteArray[1] значение 91
556 Записывает в TestStruct2.ByteArray[2] значение 93
558 Объявляет — const FName Member = GET_MEMBER_NAME_CHECKED(FStructSerializerArrayTestStruct, ByteArray);
559 Объявляет — FProperty* Property = FindFProperty<FProperty>(FStructSerializerArrayTestStruct::StaticStruct(), Member);
561 Объявляет — constexpr int32 TestIndex = 1;
562 Вызывает FStructSerializer::SerializeElement(&TestStruct, Property, TestIndex, SerializerBackend, Policies)
563 Вызывает CHECK_MESSAGE(TEXT("Deserialization must succeed"), FStructDeserializer::DeserializeElement(&TestStruct2, *FStructSerializerArrayTestStruct::StaticStruct(), TestIndex, DeserializerBackend, DeserializerPolicies))
564 Вызывает CHECK_NOT_EQUALS(TEXT("Arrays.ByteArray[0] must not be the same before and after de-/serialization of element 1"), TestStruct.ByteArray[0], TestStruct2.ByteArray[0])
565 Вызывает CHECK_EQUALS(TEXT("Arrays.ByteArray[1] must be the same before and after de-/serialization of element 1"), TestStruct.ByteArray[TestIndex], TestStruct2.ByteArray[TestIndex])
566 Вызывает CHECK_NOT_EQUALS(TEXT("Arrays.ByteArray[2] must not be the same before and after de-/serialization of element 1"), TestStruct.ByteArray[2], TestStruct2.ByteArray[2])
571 Объявляет — TArray<uint8> Buffer;
572 Объявляет — FMemoryReader Reader(Buffer);
573 Объявляет — FMemoryWriter Writer(Buffer);
575 Объявляет — TSerializerBackend SerializerBackend(Writer, EStructSerializerBackendFlags::Default);
576 Объявляет — TDeserializerBackend DeserializerBackend(Reader);
578 Объявляет — FStructSerializerArrayTestStruct TestStruct = OriginalStruct.Arrays;
579 Объявляет — FStructSerializerArrayTestStruct TestStruct2(NoInit);
580 Вызывает TestStruct2.StructArray.SetNumZeroed(TestStruct.StructArray.Num())
582 Объявляет — const FName Member = GET_MEMBER_NAME_CHECKED(FStructSerializerArrayTestStruct, StructArray);
583 Объявляет — FProperty* Property = FindFProperty<FProperty>(FStructSerializerArrayTestStruct::StaticStruct(), Member);
585 Объявляет — constexpr int32 TestIndex = 1;
586 Вызывает FStructSerializer::SerializeElement(&TestStruct, Property, TestIndex, SerializerBackend, Policies)
587 Вызывает CHECK_MESSAGE(TEXT("Deserialization must succeed"), FStructDeserializer::DeserializeElement(&TestStruct2, *FStructSerializerArrayTestStruct::StaticStruct(), TestIndex, DeserializerBackend, DeserializerPolicies))
588 Вызывает CHECK_FALSE_MESSAGE(TEXT("Arrays.StructArray[0] must not be the same before and after de-/serialization of element 1"), TestStruct.StructArray[0] == TestStruct2.StructArray[0])
589 Вызывает ValidateBuiltIns(TestStruct.StructArray[TestIndex], TestStruct2.StructArray[TestIndex])
594 Объявляет — TArray<uint8> Buffer;
595 Объявляет — FMemoryReader Reader(Buffer);
596 Объявляет — FMemoryWriter Writer(Buffer);
598 Объявляет — TSerializerBackend SerializerBackend(Writer, EStructSerializerBackendFlags::Default);
599 Объявляет — TDeserializerBackend DeserializerBackend(Reader);
601 Объявляет — FStructSerializerArrayTestStruct TestStruct = OriginalStruct.Arrays;
602 Объявляет — FStructSerializerArrayTestStruct TestStruct2(NoInit);
603 Записывает в TestStruct2.StaticSingleElement[0] значение 998
605 Объявляет — const FName Member = GET_MEMBER_NAME_CHECKED(FStructSerializerArrayTestStruct, StaticSingleElement);
606 Объявляет — FProperty* Property = FindFProperty<FProperty>(FStructSerializerArrayTestStruct::StaticStruct(), Member);
608 Объявляет — constexpr int32 TestIndex = 0;
609 Вызывает FStructSerializer::SerializeElement(&TestStruct, Property, TestIndex, SerializerBackend, Policies)
610 Вызывает CHECK_MESSAGE(TEXT("Deserialization must succeed"), FStructDeserializer::DeserializeElement(&TestStruct2, *FStructSerializerArrayTestStruct::StaticStruct(), TestIndex, DeserializerBackend, DeserializerPolicies))
611 Вызывает CHECK_EQUALS(TEXT("Arrays.StaticSingleElement[0] must be the same before and after de-/serialization"), TestStruct.StaticSingleElement[TestIndex], TestStruct2.StaticSingleElement[TestIndex])
616 Объявляет — TArray<uint8> Buffer;
617 Объявляет — FMemoryReader Reader(Buffer);
618 Объявляет — FMemoryWriter Writer(Buffer);
620 Объявляет — TSerializerBackend SerializerBackend(Writer, EStructSerializerBackendFlags::Default);
621 Объявляет — TDeserializerBackend DeserializerBackend(Reader);
623 Объявляет — FStructSerializerArrayTestStruct TestStruct = OriginalStruct.Arrays;
624 Объявляет — FStructSerializerArrayTestStruct TestStruct2(NoInit);
625 Вызывает FMemory::Memset(&TestStruct2.StaticFloatArray, 99, sizeof(TestStruct2.StaticFloatArray))
627 Объявляет — const FName Member = GET_MEMBER_NAME_CHECKED(FStructSerializerArrayTestStruct, StaticFloatArray);
628 Объявляет — FProperty* Property = FindFProperty<FProperty>(FStructSerializerArrayTestStruct::StaticStruct(), Member);
630 Объявляет — constexpr int32 TestIndex = 1;
631 Вызывает FStructSerializer::SerializeElement(&TestStruct, Property, TestIndex, SerializerBackend, Policies)
632 Вызывает CHECK_MESSAGE(TEXT("Deserialization must succeed"), FStructDeserializer::DeserializeElement(&TestStruct2, *FStructSerializerArrayTestStruct::StaticStruct(), TestIndex, DeserializerBackend, DeserializerPolicies))
633 Вызывает CHECK_NOT_EQUALS(TEXT("Arrays.StaticFloatArray[0] must not be the same before and after de-/serialization of element 1"), TestStruct.StaticFloatArray[0], TestStruct2.StaticFloatArray[0])
634 Вызывает CHECK_EQUALS(TEXT("Arrays.StaticFloatArray[1] must be the same before and after de-/serialization"), TestStruct.StaticFloatArray[TestIndex], TestStruct2.StaticFloatArray[TestIndex])
635 Вызывает CHECK_NOT_EQUALS(TEXT("Arrays.StaticFloatArray[2] must not be the same before and after de-/serialization of element 1"), TestStruct.StaticFloatArray[2], TestStruct2.StaticFloatArray[2])
640 Объявляет — TArray<uint8> Buffer;
641 Объявляет — FMemoryReader Reader(Buffer);
642 Объявляет — FMemoryWriter Writer(Buffer);
644 Объявляет — TSerializerBackend SerializerBackend(Writer, EStructSerializerBackendFlags::Default);
645 Объявляет — TDeserializerBackend DeserializerBackend(Reader);
647 Объявляет — FStructSerializerMapTestStruct TestStruct = OriginalStruct.Maps;
648 Объявляет — FStructSerializerMapTestStruct TestStruct2(NoInit);
649 Вызывает CopyKeys(TestStruct2.IntToStr, TestStruct.IntToStr)
651 Объявляет — const FName Member = GET_MEMBER_NAME_CHECKED(FStructSerializerMapTestStruct, IntToStr);
652 Объявляет — FProperty* Property = FindFProperty<FProperty>(FStructSerializerMapTestStruct::StaticStruct(), Member);
654 Объявляет — constexpr int32 TestIndex = 1;
655 Вызывает FStructSerializer::SerializeElement(&TestStruct, Property, TestIndex, SerializerBackend, Policies)
656 Вызывает CHECK_MESSAGE(TEXT("Deserialization must succeed"), FStructDeserializer::DeserializeElement(&TestStruct2, *FStructSerializerMapTestStruct::StaticStruct(), TestIndex, DeserializerBackend, DeserializerPolicies))
658 Объявляет — TArray<int32> Keys;
659 Вызывает Keys.Reserve(TestStruct.IntToStr.Num())
660 Вызывает TestStruct.IntToStr.GenerateKeyArray(Keys)
661 Вызывает CHECK_NOT_EQUALS(TEXT("Maps.IntToStr[0] must not be the same before and after de-/serialization of element 1"), TestStruct.IntToStr[Keys[0]], TestStruct2.IntToStr[Keys[0]])
662 Вызывает CHECK_EQUALS(TEXT("Maps.IntToStr[1] must be the same before and after de-/serialization of element 1"), TestStruct.IntToStr[Keys[TestIndex]], TestStruct2.IntToStr[Keys[TestIndex]])
663 Вызывает CHECK_NOT_EQUALS(TEXT("Maps.IntToStr[2] must not be the same before and after de-/serialization of element 1"), TestStruct.IntToStr[Keys[2]], TestStruct2.IntToStr[Keys[2]])
668 Объявляет — TArray<uint8> Buffer;
669 Объявляет — FMemoryReader Reader(Buffer);
670 Объявляет — FMemoryWriter Writer(Buffer);
672 Объявляет — TSerializerBackend SerializerBackend(Writer, EStructSerializerBackendFlags::Default);
673 Объявляет — TDeserializerBackend DeserializerBackend(Reader);
675 Объявляет — FStructSerializerMapTestStruct TestStruct = OriginalStruct.Maps;
676 Объявляет — FStructSerializerMapTestStruct TestStruct2(NoInit);
677 Вызывает CopyKeys(TestStruct2.StrToVec, TestStruct.StrToVec)
679 Объявляет — const FName Member = GET_MEMBER_NAME_CHECKED(FStructSerializerMapTestStruct, StrToVec);
680 Объявляет — FProperty* Property = FindFProperty<FProperty>(FStructSerializerMapTestStruct::StaticStruct(), Member);
682 Объявляет — constexpr int32 TestIndex = 1;
683 Вызывает FStructSerializer::SerializeElement(&TestStruct, Property, TestIndex, SerializerBackend, Policies)
684 Вызывает CHECK_MESSAGE(TEXT("Deserialization must succeed"), FStructDeserializer::DeserializeElement(&TestStruct2, *FStructSerializerMapTestStruct::StaticStruct(), TestIndex, DeserializerBackend, DeserializerPolicies))
686 Объявляет — TArray<FString> Keys;
687 Вызывает Keys.Reserve(TestStruct.IntToStr.Num())
688 Вызывает TestStruct.StrToVec.GenerateKeyArray(Keys)
689 Вызывает CHECK_NOT_EQUALS(TEXT("Maps.StrToVec[0] must not be the same before and after de-/serialization of element 1"), TestStruct.StrToVec[Keys[0]], TestStruct2.StrToVec[Keys[0]])
690 Вызывает CHECK_EQUALS(TEXT("Maps.StrToVec[1] must be the same before and after de-/serialization of element 1"), TestStruct.StrToVec[Keys[TestIndex]], TestStruct2.StrToVec[Keys[TestIndex]])
691 Вызывает CHECK_NOT_EQUALS(TEXT("Maps.StrToVec[2] must not be the same before and after de-/serialization of element 1"), TestStruct.StrToVec[Keys[2]], TestStruct2.StrToVec[Keys[2]])
696 Объявляет — TArray<uint8> Buffer;
697 Объявляет — FMemoryReader Reader(Buffer);
698 Объявляет — FMemoryWriter Writer(Buffer);
700 Объявляет — TSerializerBackend SerializerBackend(Writer, EStructSerializerBackendFlags::Default);
701 Объявляет — TDeserializerBackend DeserializerBackend(Reader);
703 Объявляет — FStructSerializerSetTestStruct TestStruct = OriginalStruct.Sets;
704 Объявляет — FStructSerializerSetTestStruct TestStruct2(NoInit);
705 Записывает в TestStruct2.NameSet значение { TEXT("Pre1"), TEXT("Pre2") , TEXT("Pre3") }
707 Объявляет — const FName Member = GET_MEMBER_NAME_CHECKED(FStructSerializerSetTestStruct, NameSet);
708 Объявляет — FProperty* Property = FindFProperty<FProperty>(FStructSerializerSetTestStruct::StaticStruct(), Member);
710 Объявляет — constexpr int32 TestIndex = 1;
711 Вызывает FStructSerializer::SerializeElement(&TestStruct, Property, TestIndex, SerializerBackend, Policies)
712 Вызывает CHECK_MESSAGE(TEXT("Deserialization must succeed"), FStructDeserializer::DeserializeElement(&TestStruct2, *FStructSerializerSetTestStruct::StaticStruct(), TestIndex, DeserializerBackend, DeserializerPolicies))
714 Объявляет — TArray<FName> SetArray1 = TestStruct.NameSet.Array();
715 Объявляет — TArray<FName> SetArray2 = TestStruct2.NameSet.Array();
716 Вызывает CHECK_NOT_EQUALS(TEXT("Sets.NameSet[0] must not be the same before and after de-/serialization of element 1"), SetArray1[0], SetArray2[0])
717 Вызывает CHECK_EQUALS(TEXT("Sets.NameSet[1] must be the same before and after de-/serialization of element 1"), SetArray1[TestIndex], SetArray2[TestIndex])
718 Вызывает CHECK_NOT_EQUALS(TEXT("Sets.NameSet[2] must not be the same before and after de-/serialization of element 1"), SetArray1[2], SetArray2[2])
```

<a id="sym-1549870"></a>

## StructSerializerTest::TestSerialization

Source/Runtime/Serialization/Private/Tests/StructSerializerTest.cpp, строка 723 · function

```
void StructSerializerTest::TestSerialization(IStructSerializerBackend & SerializerBackend,IStructDeserializerBackend & DeserializerBackend)
```

AST · строки 723–781

```
726 Объявляет — FStructSerializerTestStruct TestStruct;
728 Объявляет — UClass* ObjectTestClass = UObjectTest::StaticClass();
729 Объявляет — UObjectTest* ObjectTestObject = NewObject<UObjectTest>();
731 Записывает в TestStruct.Objects.RawClass значение ObjectTestClass
732 Записывает в TestStruct.Objects.WrappedClass значение ObjectTestClass
733 Записывает в TestStruct.Objects.SubClass значение ObjectTestClass
734 Записывает в TestStruct.Objects.SoftClass значение ObjectTestClass
735 Записывает в TestStruct.Objects.RawObject значение ObjectTestObject
736 Записывает в TestStruct.Objects.WrappedObject значение ObjectTestObject
737 Записывает в TestStruct.Objects.WeakObject значение ObjectTestObject
738 Записывает в TestStruct.Objects.SoftObject значение ObjectTestObject
739 Записывает в TestStruct.Objects.ClassPath значение ObjectTestClass
740 Записывает в TestStruct.Objects.ObjectPath значение ObjectTestObject
743 Вызывает FStructSerializer::Serialize(TestStruct, SerializerBackend)
747 Объявляет — FStructSerializerTestStruct TestStruct2(NoInit);
749 Объявляет — FStructDeserializerPolicies Policies;
750 Записывает в Policies.MissingFields значение EStructDeserializerErrorPolicies::Warning
752 Вызывает CHECK_MESSAGE(TEXT("Deserialization must succeed"), FStructDeserializer::Deserialize(TestStruct2, DeserializerBackend, Policies))
756 Вызывает ValidateNumerics(TestStruct.Numerics, TestStruct2.Numerics)
759 Вызывает ValidateBooleans(TestStruct.Booleans, TestStruct2.Booleans)
762 Вызывает ValidateObjects(TestStruct.Objects, TestStruct2.Objects)
765 Вызывает ValidateBuiltIns(TestStruct.Builtins, TestStruct2.Builtins)
768 Вызывает ValidateArrays(TestStruct.Arrays, TestStruct2.Arrays)
771 Вызывает ValidateMaps(TestStruct.Maps, TestStruct2.Maps)
774 Вызывает ValidateSets(TestStruct.Sets, TestStruct2.Sets)
777 Вызывает ValidateOptionals(TestStruct.Optionals, TestStruct2.Optionals)
780 Вызывает ValidateLWCTypes(TestStruct.LWCTypes, TestStruct2.LWCTypes)
```

<a id="sym-1549871"></a>

## StructSerializerTest::TestLWCSerialization

Source/Runtime/Serialization/Private/Tests/StructSerializerTest.cpp, строка 783 · function

```
void StructSerializerTest::TestLWCSerialization(IStructSerializerBackend & SerializerBackend,IStructDeserializerBackend & DeserializerBackend)
```

AST · строки 783–801

```
786 Объявляет — FStructSerializerLWCTypesTest TestLWCStruct;
788 Вызывает FStructSerializer::Serialize(TestLWCStruct, SerializerBackend)
792 Объявляет — FStructSerializerNonLWCTypesTest TestNonLWCStruct(NoInit);
794 Объявляет — FStructDeserializerPolicies Policies;
795 Записывает в Policies.MissingFields значение EStructDeserializerErrorPolicies::Warning
797 Вызывает CHECK_MESSAGE(TEXT("Deserialization must succeed"), FStructDeserializer::Deserialize(TestNonLWCStruct, DeserializerBackend, Policies))
800 Вызывает ValidateLWCSerializationBackwardCompatibility(TestLWCStruct, TestNonLWCStruct)
```

<a id="sym-1549872"></a>

## StructSerializerTest::TestLWCDeserialization

Source/Runtime/Serialization/Private/Tests/StructSerializerTest.cpp, строка 803 · function

```
void StructSerializerTest::TestLWCDeserialization(IStructSerializerBackend & SerializerBackend,IStructDeserializerBackend & DeserializerBackend)
```

AST · строки 803–821

```
806 Объявляет — FStructSerializerNonLWCTypesTest TestNonLWCStruct;
808 Вызывает FStructSerializer::Serialize(TestNonLWCStruct, SerializerBackend)
812 Объявляет — FStructSerializerLWCTypesTest TestLWCStruct(NoInit);
814 Объявляет — FStructDeserializerPolicies Policies;
815 Записывает в Policies.MissingFields значение EStructDeserializerErrorPolicies::Warning
817 Вызывает CHECK_MESSAGE(TEXT("Deserialization must succeed"), FStructDeserializer::Deserialize(TestLWCStruct, DeserializerBackend, Policies))
820 Вызывает ValidateLWCDeserializationBackwardCompatibility(TestNonLWCStruct, TestLWCStruct)
```

<a id="sym-1549873"></a>

## Reader

Source/Runtime/Serialization/Private/Tests/StructSerializerTest.cpp, строка 835 · prototype

```
FMemoryReader Reader(Buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1549874"></a>

## Writer

Source/Runtime/Serialization/Private/Tests/StructSerializerTest.cpp, строка 836 · prototype

```
FMemoryWriter Writer(Buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1549875"></a>

## SerializerBackend

Source/Runtime/Serialization/Private/Tests/StructSerializerTest.cpp, строка 838 · prototype

```
FJsonStructSerializerBackend SerializerBackend(Writer,BackendFlags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1549876"></a>

## DeserializerBackend

Source/Runtime/Serialization/Private/Tests/StructSerializerTest.cpp, строка 839 · prototype

```
FJsonStructDeserializerBackend DeserializerBackend(Reader)
```

Реализация для этой записи пока не установлена.

<a id="sym-1549877"></a>

## StructSerializerTest::TestSerialization

Source/Runtime/Serialization/Private/Tests/StructSerializerTest.cpp, строка 841 · prototype

```
StructSerializerTest::TestSerialization(SerializerBackend,DeserializerBackend)
```

Реализация для этой записи пока не установлена.

<a id="sym-1549878"></a>

## Reader

Source/Runtime/Serialization/Private/Tests/StructSerializerTest.cpp, строка 849 · prototype

```
FMemoryReader Reader(Buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1549879"></a>

## Writer

Source/Runtime/Serialization/Private/Tests/StructSerializerTest.cpp, строка 850 · prototype

```
FMemoryWriter Writer(Buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1549880"></a>

## SerializerBackend

Source/Runtime/Serialization/Private/Tests/StructSerializerTest.cpp, строка 852 · prototype

```
FCborStructSerializerBackend SerializerBackend(Writer,BackendFlags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1549881"></a>

## DeserializerBackend

Source/Runtime/Serialization/Private/Tests/StructSerializerTest.cpp, строка 853 · prototype

```
FCborStructDeserializerBackend DeserializerBackend(Reader)
```

Реализация для этой записи пока не установлена.

<a id="sym-1549882"></a>

## StructSerializerTest::TestSerialization

Source/Runtime/Serialization/Private/Tests/StructSerializerTest.cpp, строка 855 · prototype

```
StructSerializerTest::TestSerialization(SerializerBackend,DeserializerBackend)
```

Реализация для этой записи пока не установлена.

<a id="sym-1549883"></a>

## Reader

Source/Runtime/Serialization/Private/Tests/StructSerializerTest.cpp, строка 860 · prototype

```
FMemoryReader Reader(Buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1549884"></a>

## Writer

Source/Runtime/Serialization/Private/Tests/StructSerializerTest.cpp, строка 861 · prototype

```
FMemoryWriter Writer(Buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1549885"></a>

## DeserializerBackend

Source/Runtime/Serialization/Private/Tests/StructSerializerTest.cpp, строка 864 · prototype

```
FCborStructDeserializerBackend DeserializerBackend(Reader,ECborEndianness::StandardCompliant)
```

Реализация для этой записи пока не установлена.

<a id="sym-1549886"></a>

## StructSerializerTest::TestSerialization

Source/Runtime/Serialization/Private/Tests/StructSerializerTest.cpp, строка 866 · prototype

```
StructSerializerTest::TestSerialization(SerializerBackend,DeserializerBackend)
```

Реализация для этой записи пока не установлена.

<a id="sym-1549887"></a>

## Reader

Source/Runtime/Serialization/Private/Tests/StructSerializerTest.cpp, строка 871 · prototype

```
FMemoryReader Reader(Buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1549888"></a>

## Writer

Source/Runtime/Serialization/Private/Tests/StructSerializerTest.cpp, строка 872 · prototype

```
FMemoryWriter Writer(Buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1549889"></a>

## DeserializerBackend

Source/Runtime/Serialization/Private/Tests/StructSerializerTest.cpp, строка 877 · prototype

```
FCborStructDeserializerBackend DeserializerBackend(Reader,ECborEndianness::StandardCompliant,bIsLWCCompatibilityMode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1549890"></a>

## StructSerializerTest::TestLWCSerialization

Source/Runtime/Serialization/Private/Tests/StructSerializerTest.cpp, строка 879 · prototype

```
StructSerializerTest::TestLWCSerialization(SerializerBackend,DeserializerBackend)
```

Реализация для этой записи пока не установлена.

<a id="sym-1549891"></a>

## Reader

Source/Runtime/Serialization/Private/Tests/StructSerializerTest.cpp, строка 884 · prototype

```
FMemoryReader Reader(Buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1549892"></a>

## Writer

Source/Runtime/Serialization/Private/Tests/StructSerializerTest.cpp, строка 885 · prototype

```
FMemoryWriter Writer(Buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1549893"></a>

## DeserializerBackend

Source/Runtime/Serialization/Private/Tests/StructSerializerTest.cpp, строка 890 · prototype

```
FCborStructDeserializerBackend DeserializerBackend(Reader,ECborEndianness::StandardCompliant,bIsLWCCompatibilityMode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1549894"></a>

## StructSerializerTest::TestLWCDeserialization

Source/Runtime/Serialization/Private/Tests/StructSerializerTest.cpp, строка 892 · prototype

```
StructSerializerTest::TestLWCDeserialization(SerializerBackend,DeserializerBackend)
```

Реализация для этой записи пока не установлена.

<a id="sym-1549895"></a>

## Writer

Source/Runtime/Serialization/Private/Tests/StructSerializerTest.cpp, строка 913 · prototype

```
FMemoryWriter Writer(Buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1549896"></a>

## SerializerBackend

Source/Runtime/Serialization/Private/Tests/StructSerializerTest.cpp, строка 914 · prototype

```
FCborStructSerializerBackend SerializerBackend(Writer,EStructSerializerBackendFlags::Default)
```

Реализация для этой записи пока не установлена.

<a id="sym-1549897"></a>

## FStructSerializer::Serialize

Source/Runtime/Serialization/Private/Tests/StructSerializerTest.cpp, строка 916 · prototype

```
FStructSerializer::Serialize(WrittenStruct,SerializerBackend)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 743](symbols-1550.md#sym-1549870) · [строка 788](symbols-1550.md#sym-1549871) · [строка 808](symbols-1550.md#sym-1549872)

<a id="sym-1549898"></a>

## Reader

Source/Runtime/Serialization/Private/Tests/StructSerializerTest.cpp, строка 921 · prototype

```
FMemoryReader Reader(Buffer)
```

Комментарий исходника

```
Deserialization
```

<a id="sym-1549899"></a>

## DeserializerBackend

Source/Runtime/Serialization/Private/Tests/StructSerializerTest.cpp, строка 922 · prototype

```
FCborStructDeserializerBackend DeserializerBackend(Reader)
```

Реализация для этой записи пока не установлена.

<a id="sym-1549900"></a>

## ReadStruct

Source/Runtime/Serialization/Private/Tests/StructSerializerTest.cpp, строка 925 · prototype

```
FStructSerializerByteArray ReadStruct(NoInit)
```

Реализация для этой записи пока не установлена.

<a id="sym-1549901"></a>

## FStructDeserializer::Deserialize

Source/Runtime/Serialization/Private/Tests/StructSerializerTest.cpp, строка 926 · prototype

```
FStructDeserializer::Deserialize(ReadStruct,DeserializerBackend,Policies)
```

Реализация для этой записи пока не установлена.

<a id="sym-1549902"></a>

## Writer

Source/Runtime/Serialization/Private/Tests/StructSerializerTest.cpp, строка 939 · prototype

```
FMemoryWriter Writer(Buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1549903"></a>

## SerializerBackend

Source/Runtime/Serialization/Private/Tests/StructSerializerTest.cpp, строка 940 · prototype

```
FCborStructSerializerBackend SerializerBackend(Writer,EStructSerializerBackendFlags::Default)
```

Реализация для этой записи пока не установлена.

<a id="sym-1549904"></a>

## FStructSerializer::Serialize

Source/Runtime/Serialization/Private/Tests/StructSerializerTest.cpp, строка 942 · prototype

```
FStructSerializer::Serialize(WrittenStruct,SerializerBackend)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 743](symbols-1550.md#sym-1549870) · [строка 788](symbols-1550.md#sym-1549871) · [строка 808](symbols-1550.md#sym-1549872)

<a id="sym-1549905"></a>

## Reader

Source/Runtime/Serialization/Private/Tests/StructSerializerTest.cpp, строка 945 · prototype

```
FMemoryReader Reader(Buffer)
```

Комментарий исходника

```
Deserialization
```

<a id="sym-1549906"></a>

## DeserializerBackend

Source/Runtime/Serialization/Private/Tests/StructSerializerTest.cpp, строка 946 · prototype

```
FCborStructDeserializerBackend DeserializerBackend(Reader)
```

Реализация для этой записи пока не установлена.

<a id="sym-1549907"></a>

## __anon071378410402

Source/Runtime/Serialization/Private/Tests/StructSerializerTest.cpp, строка 951 · function

```
__anon071378410402(const FProperty* CurrentProp, const FProperty* ParentProp)
```

Лямбда AST · строки 951–954

```
950 Захват лямбды — []
952 Объявляет — const bool bFilteredOut = (CurrentProp->GetFName() == FName("ByteArray") || CurrentProp->GetFName() == FName("Int8Array"));
953 Возвращает !bFilteredOut
```

<a id="sym-1549908"></a>

## ReadStruct

Source/Runtime/Serialization/Private/Tests/StructSerializerTest.cpp, строка 957 · prototype

```
FStructSerializerByteArray ReadStruct(NoInit)
```

Реализация для этой записи пока не установлена.

<a id="sym-1549909"></a>

## FStructDeserializer::Deserialize

Source/Runtime/Serialization/Private/Tests/StructSerializerTest.cpp, строка 958 · prototype

```
FStructDeserializer::Deserialize(ReadStruct,DeserializerBackend,Policies)
```

Реализация для этой записи пока не установлена.

<a id="sym-1549910"></a>

## Writer

Source/Runtime/Serialization/Private/Tests/StructSerializerTest.cpp, строка 971 · prototype

```
FMemoryWriter Writer(Buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1549911"></a>

## SerializerBackend

Source/Runtime/Serialization/Private/Tests/StructSerializerTest.cpp, строка 972 · prototype

```
FCborStructSerializerBackend SerializerBackend(Writer,EStructSerializerBackendFlags::Default)
```

Реализация для этой записи пока не установлена.

<a id="sym-1549912"></a>

## WrittenStruct

Source/Runtime/Serialization/Private/Tests/StructSerializerTest.cpp, строка 973 · prototype

```
FStructSerializerByteArray WrittenStruct(NoInit)
```

Реализация для этой записи пока не установлена.

<a id="sym-1549913"></a>

## FStructSerializer::Serialize

Source/Runtime/Serialization/Private/Tests/StructSerializerTest.cpp, строка 977 · prototype

```
FStructSerializer::Serialize(WrittenStruct,SerializerBackend)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 743](symbols-1550.md#sym-1549870) · [строка 788](symbols-1550.md#sym-1549871) · [строка 808](symbols-1550.md#sym-1549872)

<a id="sym-1549914"></a>

## Reader

Source/Runtime/Serialization/Private/Tests/StructSerializerTest.cpp, строка 982 · prototype

```
FMemoryReader Reader(Buffer)
```

Комментарий исходника

```
Deserialization
```

<a id="sym-1549915"></a>

## DeserializerBackend

Source/Runtime/Serialization/Private/Tests/StructSerializerTest.cpp, строка 983 · prototype

```
FCborStructDeserializerBackend DeserializerBackend(Reader)
```

Реализация для этой записи пока не установлена.

<a id="sym-1549916"></a>

## ReadStruct

Source/Runtime/Serialization/Private/Tests/StructSerializerTest.cpp, строка 986 · prototype

```
FStructSerializerByteArray ReadStruct(NoInit)
```

Реализация для этой записи пока не установлена.

<a id="sym-1549917"></a>

## FStructDeserializer::Deserialize

Source/Runtime/Serialization/Private/Tests/StructSerializerTest.cpp, строка 987 · prototype

```
FStructDeserializer::Deserialize(ReadStruct,DeserializerBackend,Policies)
```

Реализация для этой записи пока не установлена.

<a id="sym-1549918"></a>

## Writer

Source/Runtime/Serialization/Private/Tests/StructSerializerTest.cpp, строка 1000 · prototype

```
FMemoryWriter Writer(Buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1549919"></a>

## SerializerBackend

Source/Runtime/Serialization/Private/Tests/StructSerializerTest.cpp, строка 1001 · prototype

```
FCborStructSerializerBackend SerializerBackend(Writer,EStructSerializerBackendFlags::None)
```

Реализация для этой записи пока не установлена.

<a id="sym-1549920"></a>

## FStructSerializer::Serialize

Source/Runtime/Serialization/Private/Tests/StructSerializerTest.cpp, строка 1003 · prototype

```
FStructSerializer::Serialize(WrittenStruct,SerializerBackend)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 743](symbols-1550.md#sym-1549870) · [строка 788](symbols-1550.md#sym-1549871) · [строка 808](symbols-1550.md#sym-1549872)

<a id="sym-1549921"></a>

## Reader

Source/Runtime/Serialization/Private/Tests/StructSerializerTest.cpp, строка 1008 · prototype

```
FMemoryReader Reader(Buffer)
```

Комментарий исходника

```
Deserialize TArray<uint8>/TArray<int8> as they were prior 4.25.
```

<a id="sym-1549922"></a>

## DeserializerBackend

Source/Runtime/Serialization/Private/Tests/StructSerializerTest.cpp, строка 1009 · prototype

```
FCborStructDeserializerBackend DeserializerBackend(Reader)
```

Реализация для этой записи пока не установлена.

<a id="sym-1549923"></a>

## ReadStruct

Source/Runtime/Serialization/Private/Tests/StructSerializerTest.cpp, строка 1012 · prototype

```
FStructSerializerByteArray ReadStruct(NoInit)
```

Реализация для этой записи пока не установлена.

<a id="sym-1549924"></a>

## FStructDeserializer::Deserialize

Source/Runtime/Serialization/Private/Tests/StructSerializerTest.cpp, строка 1013 · prototype

```
FStructDeserializer::Deserialize(ReadStruct,DeserializerBackend,Policies)
```

Реализация для этой записи пока не установлена.

<a id="sym-1549925"></a>

## FStructSerializerNumericTestStruct::FStructSerializerNumericTestStruct

Source/Runtime/Serialization/Private/Tests/StructSerializerTestTypes.h, строка 59 · function

```
FStructSerializerNumericTestStruct::FStructSerializerNumericTestStruct()
```

AST · строки 59–70

```
60 Инициализирует — : Int8(-127) , Int16(-32767) , Int32(-2147483647) , Int64(-92233720368547/*75807*/) , UInt8(255) , UInt16(65535) , UInt32(4294967295) , UInt64(18446744073709/*551615*/) , Float(4.125) , Double(1.03125)
70 Пустое тело функции.
```

<a id="sym-1549926"></a>

## FStructSerializerNumericTestStruct::FStructSerializerNumericTestStruct

Source/Runtime/Serialization/Private/Tests/StructSerializerTestTypes.h, строка 73 · function

```
FStructSerializerNumericTestStruct::FStructSerializerNumericTestStruct(ENoInit)
```

AST · строки 73–73

```
73 Пустое тело функции.
```

<a id="sym-1549927"></a>

## FStructSerializerBooleanTestStruct::FStructSerializerBooleanTestStruct

Source/Runtime/Serialization/Private/Tests/StructSerializerTestTypes.h, строка 116 · function

```
FStructSerializerBooleanTestStruct::FStructSerializerBooleanTestStruct()
```

AST · строки 116–127

```
117 Инициализирует — : BoolFalse(false) , BoolTrue(true) , Bitfield0(0) , Bitfield1(0) , Bitfield2Set(1) , Bitfield3(0) , Bitfield4Set(1) , Bitfield5Set(1) , Bitfield6(0) , Bitfield7Set(1)
127 Пустое тело функции.
```

<a id="sym-1549928"></a>

## FStructSerializerBooleanTestStruct::FStructSerializerBooleanTestStruct

Source/Runtime/Serialization/Private/Tests/StructSerializerTestTypes.h, строка 130 · function

```
FStructSerializerBooleanTestStruct::FStructSerializerBooleanTestStruct(ENoInit)
```

AST · строки 130–130

```
130 Пустое тело функции.
```

<a id="sym-1549929"></a>

## FStructSerializerObjectTestStruct::FStructSerializerObjectTestStruct

Source/Runtime/Serialization/Private/Tests/StructSerializerTestTypes.h, строка 173 · function

```
FStructSerializerObjectTestStruct::FStructSerializerObjectTestStruct()
```

AST · строки 173–184

```
174 Инициализирует — : RawClass(nullptr) , WrappedClass(nullptr) , SubClass(nullptr) , SoftClass(nullptr) , RawObject(nullptr) , WrappedObject(nullptr) , WeakObject(nullptr) , SoftObject(nullptr) , ClassPath((UClass*)nullptr) , ObjectPath(nullptr)
184 Пустое тело функции.
```

<a id="sym-1549930"></a>

## FStructSerializerObjectTestStruct::FStructSerializerObjectTestStruct

Source/Runtime/Serialization/Private/Tests/StructSerializerTestTypes.h, строка 187 · function

```
FStructSerializerObjectTestStruct::FStructSerializerObjectTestStruct(ENoInit)
```

AST · строки 187–187

```
187 Пустое тело функции.
```

<a id="sym-1549931"></a>

## FStructSerializerBuiltinTestStruct::FStructSerializerBuiltinTestStruct

Source/Runtime/Serialization/Private/Tests/StructSerializerTestTypes.h, строка 234 · function

```
FStructSerializerBuiltinTestStruct::FStructSerializerBuiltinTestStruct()
```

AST · строки 234–246

```
235 Инициализирует — : Guid(FGuid::NewGuid()) , Name(TEXT("Test FName")) , String("Test String") , Text(FText::FromString("Test Text")) , Datetime(2048, 2, 4, 8, 16, 32, 64) , Timespan(1, 2, 3, 4, 5) , Vector(1.0f, 2.0f, 3.0f) , Vector4(4.0f, 5.0f, 6.0f, 7.0f) , Rotator(4096, 8192, 16384) , Quat(1.0f, 2.0f, 3.0f, 0.46f) , Color(3, 255, 60, 255)
246 Пустое тело функции.
```

<a id="sym-1549932"></a>

## FStructSerializerBuiltinTestStruct::FStructSerializerBuiltinTestStruct

Source/Runtime/Serialization/Private/Tests/StructSerializerTestTypes.h, строка 249 · function

```
FStructSerializerBuiltinTestStruct::FStructSerializerBuiltinTestStruct(ENoInit)
```

AST · строки 249–249

```
249 Пустое тело функции.
```

<a id="sym-1549933"></a>

## FStructSerializerBuiltinTestStruct::operator ==

Source/Runtime/Serialization/Private/Tests/StructSerializerTestTypes.h, строка 251 · function

```
bool FStructSerializerBuiltinTestStruct::operator ==(const FStructSerializerBuiltinTestStruct & Rhs) const
```

AST · строки 251–254

```
253 Возвращает Guid == Rhs.Guid && Name == Rhs.Name && String == Rhs.String && Text.EqualTo(Rhs.Text) && Datetime == Rhs.Datetime && Timespan == Rhs.Timespan && Vector == Rhs.Vector && Vector4 == Rhs.Vector4 && Rotator == Rhs.Rotator && Quat == Rhs.Quat && Color == Rhs.Color
```

<a id="sym-1549934"></a>

## FStructSerializerLWCTypesTest::FStructSerializerLWCTypesTest

Source/Runtime/Serialization/Private/Tests/StructSerializerTestTypes.h, строка 318 · function

```
FStructSerializerLWCTypesTest::FStructSerializerLWCTypesTest()
```

AST · строки 318–349

```
319 Инициализирует — : Vector(1.25, 2.5, 3.75) , Vector2D(2.25, 3.5) , Vector4(0.5, 1.25, 2.5, 3.75) , Matrix(FVector(1.25, 2.25, 3.25), FVector(4.25, 5.5, 6.5), FVector(7.25, 8.25, 9.25), FVector(1, 2, 3)) , Plane(0.25, 1.25, 2.25, 3.25) , Quat(0.25, 0.5, 0.75, 1.) , Rotator(2.25) , Transform(FQuat(1, 2, 3, 4)) , Box(FVector4(1.0, 2.0, 3.0, 4.0), FVector4(5.0, 6.0, 7.0, 8.0)) , Box2D(FVector2D(10.0, 20.0), FVector2D(30.0, 40.0)) , BoxSphereBounds(FVector(1.0, 2.0, 3.0), FVector(10.0, 10.0, 10.0), 20.0) , Float(5.25f) , Double(1.114)
333 Записывает в OrientedBox.AxisX значение FVector(1.0, 1.0, 1.0)
334 Записывает в OrientedBox.AxisY значение FVector(2.0, 2.0, 2.0)
335 Записывает в OrientedBox.AxisZ значение FVector(3.0, 3.0, 3.0)
336 Записывает в OrientedBox.Center значение FVector(5.0, 5.0, 5.0)
337 Записывает в OrientedBox.ExtentX значение 10.0
338 Записывает в OrientedBox.ExtentY значение 20.0
339 Записывает в OrientedBox.ExtentZ значение 30.0
341 Вызывает VectorArray.Add(FVector(1.0, 2.0, 3.0))
342 Вызывает VectorArray.Add(FVector(-1.0, -2.0, -3.0))
344 Вызывает StrToVec.Add(TEXT("V000"), FVector(0.0, 0.0, 0.0))
345 Вызывает StrToVec.Add(TEXT("V123"), FVector(1.0, 2.0, 3.0))
346 Вызывает StrToVec.Add(TEXT("V666"), FVector(6.0, 6.0, 6.0))
348 Вызывает VectorSet.Add(FVector(10.0, 11.0, 12.0))
```

<a id="sym-1549935"></a>

## FStructSerializerLWCTypesTest::FStructSerializerLWCTypesTest

Source/Runtime/Serialization/Private/Tests/StructSerializerTestTypes.h, строка 352 · function

```
FStructSerializerLWCTypesTest::FStructSerializerLWCTypesTest(ENoInit)
```

AST · строки 352–355

```
353 Пустое тело функции.
```

<a id="sym-1549936"></a>

## FOrientedBoxFloat::FOrientedBoxFloat

Source/Runtime/Serialization/Private/Tests/StructSerializerTestTypes.h, строка 364 · function

```
FOrientedBoxFloat::FOrientedBoxFloat()
```

AST · строки 364–373

```
365 Инициализирует — : Center(0.0f) , AxisX(1.0f, 0.0f, 0.0f) , AxisY(0.0f, 1.0f, 0.0f) , AxisZ(0.0f, 0.0f, 1.0f) , ExtentX(1.0f) , ExtentY(1.0f) , ExtentZ(1.0f)
372 Пустое тело функции.
```

<a id="sym-1549937"></a>

## FStructSerializerNonLWCTypesTest::FStructSerializerNonLWCTypesTest

Source/Runtime/Serialization/Private/Tests/StructSerializerTestTypes.h, строка 465 · function

```
FStructSerializerNonLWCTypesTest::FStructSerializerNonLWCTypesTest()
```

AST · строки 465–496

```
466 Инициализирует — : Vector(1.25f, 2.5f, 3.75f) , Vector2D(2.25f, 3.5f) , Vector4(0.5f, 1.25f, 2.5f, 3.75f) , Matrix(FVector3f(1.25f, 2.25f, 3.25f), FVector3f(4.25f, 5.5f, 6.5f), FVector3f(7.25f, 8.25f, 9.25f), FVector3f(1.f, 2.f, 3.f)) , Plane(0.25f, 1.25f, 2.25f, 3.25f) , Quat(0.25f, 0.5f, 0.75f, 1.f) , Rotator(2.25f) , Transform(FQuat4f(1.f, 2.f, 3.f, 4.f)) , Box(FVector4f(1.0f, 2.0f, 3.0f, 4.0f), FVector4f(5.0f, 6.0f, 7.0f, 8.0f)) , Box2D(FVector2f(10.0f, 20.0f), FVector2f(30.0f, 40.0f)) , BoxSphereBounds(FVector3f(1.0f, 2.0f, 3.0f), FVector3f(10.0f, 10.0f, 10.0f), 20.0f) , Float(5.25f) , Double(1.114)
480 Записывает в OrientedBox.AxisX значение FVector3f(1.0f, 1.0f, 1.0f)
481 Записывает в OrientedBox.AxisY значение FVector3f(2.0f, 2.0f, 2.0f)
482 Записывает в OrientedBox.AxisZ значение FVector3f(3.0f, 3.0f, 3.0f)
483 Записывает в OrientedBox.Center значение FVector3f(5.0f, 5.0f, 5.0f)
484 Записывает в OrientedBox.ExtentX значение 10.0f
485 Записывает в OrientedBox.ExtentY значение 20.0f
486 Записывает в OrientedBox.ExtentZ значение 30.0f
488 Вызывает VectorArray.Add(FVector3f(1.0f, 2.0f, 3.0f))
489 Вызывает VectorArray.Add(FVector3f(-1.0f, -2.0f, -3.0f))
491 Вызывает StrToVec.Add(TEXT("V000"), FVector3f(0.0f, 0.0f, 0.0f))
492 Вызывает StrToVec.Add(TEXT("V123"), FVector3f(1.0f, 2.0f, 3.0f))
493 Вызывает StrToVec.Add(TEXT("V666"), FVector3f(6.0f, 6.0f, 6.0f))
495 Вызывает VectorSet.Add(FVector3f(10.0f, 11.0f, 12.0f))
```

<a id="sym-1549938"></a>

## FStructSerializerNonLWCTypesTest::FStructSerializerNonLWCTypesTest

Source/Runtime/Serialization/Private/Tests/StructSerializerTestTypes.h, строка 499 · function

```
FStructSerializerNonLWCTypesTest::FStructSerializerNonLWCTypesTest(ENoInit)
```

AST · строки 499–502

```
500 Пустое тело функции.
```

<a id="sym-1549939"></a>

## GetTypeHash

Source/Runtime/Serialization/Private/Tests/StructSerializerTestTypes.h, строка 506 · function

```
uint32 GetTypeHash(const FStructSerializerBuiltinTestStruct & S)
```

Возвращает результат GetTypeHash с аргументами S.String. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 506–509

```
508 Возвращает GetTypeHash(S.String)
```

<a id="sym-1549940"></a>

## FStructSerializerByteArray::FStructSerializerByteArray

Source/Runtime/Serialization/Private/Tests/StructSerializerTestTypes.h, строка 534 · function

```
FStructSerializerByteArray::FStructSerializerByteArray()
```

AST · строки 534–547

```
536 Записывает в Dummy1 значение 1
537 Записывает в Dummy2 значение 2
538 Записывает в Dummy3 значение 3
540 Вызывает ByteArray.Add(0)
541 Вызывает ByteArray.Add(127)
542 Вызывает ByteArray.Add(255)
544 Вызывает Int8Array.Add(-128)
545 Вызывает Int8Array.Add(0)
546 Вызывает Int8Array.Add(127)
```

<a id="sym-1549941"></a>

## FStructSerializerByteArray::FStructSerializerByteArray

Source/Runtime/Serialization/Private/Tests/StructSerializerTestTypes.h, строка 549 · function

```
FStructSerializerByteArray::FStructSerializerByteArray(ENoInit)
```

AST · строки 549–549

```
549 Пустое тело функции.
```

<a id="sym-1549942"></a>

## FStructSerializerArrayTestStruct::FStructSerializerArrayTestStruct

Source/Runtime/Serialization/Private/Tests/StructSerializerTestTypes.h, строка 583 · function

```
FStructSerializerArrayTestStruct::FStructSerializerArrayTestStruct()
```

AST · строки 583–607

```
585 Вызывает Int32Array.Add(-1)
586 Вызывает Int32Array.Add(0)
587 Вызывает Int32Array.Add(1)
589 Вызывает ByteArray.Add(0)
590 Вызывает ByteArray.Add(127)
591 Вызывает ByteArray.Add(255)
593 Записывает в StaticSingleElement[0] значение 42
595 Записывает в StaticInt32Array[0] значение -1
596 Записывает в StaticInt32Array[1] значение 0
597 Записывает в StaticInt32Array[2] значение 1
599 Записывает в StaticFloatArray[0] значение -1.0f
600 Записывает в StaticFloatArray[1] значение 0.0f
601 Записывает в StaticFloatArray[2] значение 1.0f
603 Вызывает VectorArray.Add(FVector(1.0f, 2.0f, 3.0f))
604 Вызывает VectorArray.Add(FVector(-1.0f, -2.0f, -3.0f))
606 Вызывает StructArray.AddDefaulted(2)
```

<a id="sym-1549943"></a>

## FStructSerializerArrayTestStruct::FStructSerializerArrayTestStruct

Source/Runtime/Serialization/Private/Tests/StructSerializerTestTypes.h, строка 610 · function

```
FStructSerializerArrayTestStruct::FStructSerializerArrayTestStruct(ENoInit)
```

AST · строки 610–610

```
610 Пустое тело функции.
```

<a id="sym-1549944"></a>

## FStructSerializerMapTestStruct::FStructSerializerMapTestStruct

Source/Runtime/Serialization/Private/Tests/StructSerializerTestTypes.h, строка 635 · function

```
FStructSerializerMapTestStruct::FStructSerializerMapTestStruct()
```

AST · строки 635–651

```
637 Вызывает IntToStr.Add(1, TEXT("One"))
638 Вызывает IntToStr.Add(2, TEXT("Two"))
639 Вызывает IntToStr.Add(3, TEXT("Three"))
641 Вызывает StrToStr.Add(TEXT("StrAll"), TEXT("All"))
642 Вызывает StrToStr.Add(TEXT("StrYour"), TEXT("Your"))
643 Вызывает StrToStr.Add(TEXT("StrBase"), TEXT("Base"))
645 Вызывает StrToVec.Add(TEXT("V000"), FVector(0.0f, 0.0f, 0.0f))
646 Вызывает StrToVec.Add(TEXT("V123"), FVector(1.0f, 2.0f, 3.0f))
647 Вызывает StrToVec.Add(TEXT("V666"), FVector(6.0f, 6.0f, 6.0f))
649 Вызывает StrToStruct.Add(TEXT("StructOne"), FStructSerializerBuiltinTestStruct())
650 Вызывает StrToStruct.Add(TEXT("StructTwo"), FStructSerializerBuiltinTestStruct())
```

<a id="sym-1549945"></a>

## FStructSerializerMapTestStruct::FStructSerializerMapTestStruct

Source/Runtime/Serialization/Private/Tests/StructSerializerTestTypes.h, строка 654 · function

```
FStructSerializerMapTestStruct::FStructSerializerMapTestStruct(ENoInit)
```

AST · строки 654–654

```
654 Пустое тело функции.
```

<a id="sym-1549946"></a>

## FStructSerializerSetTestStruct::FStructSerializerSetTestStruct

Source/Runtime/Serialization/Private/Tests/StructSerializerTestTypes.h, строка 678 · function

```
FStructSerializerSetTestStruct::FStructSerializerSetTestStruct()
```

AST · строки 678–694

```
680 Вызывает IntSet.Add(1)
681 Вызывает IntSet.Add(2)
682 Вызывает IntSet.Add(3)
684 Вызывает StrSet.Add(TEXT("Are"))
685 Вызывает StrSet.Add(TEXT("Belong"))
686 Вызывает StrSet.Add(TEXT("To"))
687 Вызывает StrSet.Add(TEXT("Us"))
689 Вызывает NameSet.Add(TEXT("Make"))
690 Вызывает NameSet.Add(TEXT("Your"))
691 Вызывает NameSet.Add(TEXT("Time"))
693 Вызывает StructSet.Add(FStructSerializerBuiltinTestStruct())
```

<a id="sym-1549947"></a>

## FStructSerializerSetTestStruct::FStructSerializerSetTestStruct

Source/Runtime/Serialization/Private/Tests/StructSerializerTestTypes.h, строка 697 · function

```
FStructSerializerSetTestStruct::FStructSerializerSetTestStruct(ENoInit)
```

AST · строки 697–697

```
697 Пустое тело функции.
```

<a id="sym-1549948"></a>

## FStructSerializerOptionalTestStruct::FStructSerializerOptionalTestStruct

Source/Runtime/Serialization/Private/Tests/StructSerializerTestTypes.h, строка 747 · function

```
FStructSerializerOptionalTestStruct::FStructSerializerOptionalTestStruct()
```

AST · строки 747–753

```
748 Инициализирует — : StrOptional(TEXT("Test String")) , IntOptional(1234) , NameOptional(TEXT("Test Name")) , StructOptional(FStructSerializerBuiltinTestStruct())
752 Пустое тело функции.
```

<a id="sym-1549949"></a>

## FStructSerializerOptionalTestStruct::FStructSerializerOptionalTestStruct

Source/Runtime/Serialization/Private/Tests/StructSerializerTestTypes.h, строка 756 · function

```
FStructSerializerOptionalTestStruct::FStructSerializerOptionalTestStruct(ENoInit)
```

AST · строки 756–756

```
756 Пустое тело функции.
```

<a id="sym-1549950"></a>

## FStructSerializerTestStruct::FStructSerializerTestStruct

Source/Runtime/Serialization/Private/Tests/StructSerializerTestTypes.h, строка 795 · prototype

```
FStructSerializerTestStruct::FStructSerializerTestStruct()
```

Явное объявление · строки 795–795

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1549951"></a>

## FStructSerializerTestStruct::FStructSerializerTestStruct

Source/Runtime/Serialization/Private/Tests/StructSerializerTestTypes.h, строка 798 · function

```
FStructSerializerTestStruct::FStructSerializerTestStruct(ENoInit)
```

AST · строки 798–808

```
799 Инициализирует — : Numerics(NoInit) , Booleans(NoInit) , Objects(NoInit) , Builtins(NoInit) , Arrays(NoInit) , Maps(NoInit) , Sets(NoInit) , Optionals(NoInit) , LWCTypes(NoInit)
808 Пустое тело функции.
```

<a id="sym-1549952"></a>

## FCborStructDeserializerBackend::FCborStructDeserializerBackend

Source/Runtime/Serialization/Public/Backends/CborStructDeserializerBackend.h, строка 30 · prototype

```
FCborStructDeserializerBackend::FCborStructDeserializerBackend(FArchive & Archive,ECborEndianness CborDataEndianness=ECborEndianness::Platform,bool bInIsLWCCompatibilityMode=false)
```

[Разбор связанной реализации](symbols-1550.md#sym-1549786)

Комментарий исходника

```
Creates and initializes a new instance.
@param Archive The archive to deserialize from.
@param CborDataEndianness The CBOR data endianness stored in the archive.
@note For backward compatibility and performance, the implementation default to the the platform endianness rather than the CBOR standard one (big endian).
```

<a id="sym-1549953"></a>

## FCborStructDeserializerBackend::~FCborStructDeserializerBackend

Source/Runtime/Serialization/Public/Backends/CborStructDeserializerBackend.h, строка 31 · prototype

```
FCborStructDeserializerBackend::~FCborStructDeserializerBackend()
```

[Разбор связанной реализации](symbols-1550.md#sym-1549787)

<a id="sym-1549954"></a>

## FCborStructDeserializerBackend::GetCurrentPropertyName

Source/Runtime/Serialization/Public/Backends/CborStructDeserializerBackend.h, строка 36 · prototype

```
const FString & FCborStructDeserializerBackend::GetCurrentPropertyName() const
```

[Разбор связанной реализации](symbols-1550.md#sym-1549788)

Комментарий исходника

```
IStructDeserializerBackend interface
```

<a id="sym-1549955"></a>

## FCborStructDeserializerBackend::GetDebugString

Source/Runtime/Serialization/Public/Backends/CborStructDeserializerBackend.h, строка 37 · prototype

```
FString FCborStructDeserializerBackend::GetDebugString() const
```

[Разбор связанной реализации](symbols-1550.md#sym-1549789)

<a id="sym-1549956"></a>

## FCborStructDeserializerBackend::GetLastErrorMessage

Source/Runtime/Serialization/Public/Backends/CborStructDeserializerBackend.h, строка 38 · prototype

```
const FString & FCborStructDeserializerBackend::GetLastErrorMessage() const
```

[Разбор связанной реализации](symbols-1550.md#sym-1549790)

<a id="sym-1549957"></a>

## FCborStructDeserializerBackend::GetNextToken

Source/Runtime/Serialization/Public/Backends/CborStructDeserializerBackend.h, строка 39 · prototype

```
bool FCborStructDeserializerBackend::GetNextToken(EStructDeserializerBackendTokens & OutToken)
```

[Разбор связанной реализации](symbols-1550.md#sym-1549792)

<a id="sym-1549958"></a>

## FCborStructDeserializerBackend::ReadProperty

Source/Runtime/Serialization/Public/Backends/CborStructDeserializerBackend.h, строка 40 · prototype

```
bool FCborStructDeserializerBackend::ReadProperty(FProperty * Property,FProperty * Outer,void * Data,int32 ArrayIndex)
```

[Разбор связанной реализации](symbols-1550.md#sym-1549793)

<a id="sym-1549959"></a>

## FCborStructDeserializerBackend::ReadPODArray

Source/Runtime/Serialization/Public/Backends/CborStructDeserializerBackend.h, строка 41 · prototype

```
bool FCborStructDeserializerBackend::ReadPODArray(FArrayProperty * ArrayProperty,void * Data)
```

[Разбор связанной реализации](symbols-1550.md#sym-1549794)

<a id="sym-1549960"></a>

## FCborStructDeserializerBackend::SkipArray

Source/Runtime/Serialization/Public/Backends/CborStructDeserializerBackend.h, строка 42 · prototype

```
void FCborStructDeserializerBackend::SkipArray()
```

[Разбор связанной реализации](symbols-1550.md#sym-1549795)

<a id="sym-1549961"></a>

## FCborStructDeserializerBackend::SkipStructure

Source/Runtime/Serialization/Public/Backends/CborStructDeserializerBackend.h, строка 43 · prototype

```
void FCborStructDeserializerBackend::SkipStructure()
```

[Разбор связанной реализации](symbols-1550.md#sym-1549796)

<a id="sym-1549962"></a>

## FCborStructSerializerBackend::FCborStructSerializerBackend

Source/Runtime/Serialization/Public/Backends/CborStructSerializerBackend.h, строка 28 · prototype

```
FCborStructSerializerBackend::FCborStructSerializerBackend(FArchive & InArchive,const EStructSerializerBackendFlags InFlags)
```

[Разбор связанной реализации](symbols-1550.md#sym-1549797)

Комментарий исходника

```
Creates and initializes a new instance with the given flags.

@param InArchive The archive to serialize into.
@param InFlags The flags that control the serialization behavior (typically EStructSerializerBackendFlags::Default).
```

<a id="sym-1549963"></a>

## FCborStructSerializerBackend::~FCborStructSerializerBackend

Source/Runtime/Serialization/Public/Backends/CborStructSerializerBackend.h, строка 30 · prototype

```
FCborStructSerializerBackend::~FCborStructSerializerBackend()
```

[Разбор связанной реализации](symbols-1550.md#sym-1549798)

<a id="sym-1549964"></a>

## FCborStructSerializerBackend::BeginArray

Source/Runtime/Serialization/Public/Backends/CborStructSerializerBackend.h, строка 35 · prototype

```
void FCborStructSerializerBackend::BeginArray(const FStructSerializerState & State)
```

[Разбор связанной реализации](symbols-1550.md#sym-1549799)

Комментарий исходника

```
IStructSerializerBackend interface
```

<a id="sym-1549965"></a>

## FCborStructSerializerBackend::BeginStructure

Source/Runtime/Serialization/Public/Backends/CborStructSerializerBackend.h, строка 36 · prototype

```
void FCborStructSerializerBackend::BeginStructure(const FStructSerializerState & State)
```

[Разбор связанной реализации](symbols-1550.md#sym-1549800)

<a id="sym-1549966"></a>

## FCborStructSerializerBackend::EndArray

Source/Runtime/Serialization/Public/Backends/CborStructSerializerBackend.h, строка 37 · prototype

```
void FCborStructSerializerBackend::EndArray(const FStructSerializerState & State)
```

[Разбор связанной реализации](symbols-1550.md#sym-1549801)

<a id="sym-1549967"></a>

## FCborStructSerializerBackend::EndStructure

Source/Runtime/Serialization/Public/Backends/CborStructSerializerBackend.h, строка 38 · prototype

```
void FCborStructSerializerBackend::EndStructure(const FStructSerializerState & State)
```

[Разбор связанной реализации](symbols-1550.md#sym-1549802)

<a id="sym-1549968"></a>

## FCborStructSerializerBackend::WriteComment

Source/Runtime/Serialization/Public/Backends/CborStructSerializerBackend.h, строка 39 · prototype

```
void FCborStructSerializerBackend::WriteComment(const FString & Comment)
```

[Разбор связанной реализации](symbols-1550.md#sym-1549803)

<a id="sym-1549969"></a>

## FCborStructSerializerBackend::WriteProperty

Source/Runtime/Serialization/Public/Backends/CborStructSerializerBackend.h, строка 40 · prototype

```
void FCborStructSerializerBackend::WriteProperty(const FStructSerializerState & State,int32 ArrayIndex=0)
```

[Разбор связанной реализации](symbols-1550.md#sym-1549806)

<a id="sym-1549970"></a>

## FCborStructSerializerBackend::WritePODArray

Source/Runtime/Serialization/Public/Backends/CborStructSerializerBackend.h, строка 41 · prototype

```
bool FCborStructSerializerBackend::WritePODArray(const FStructSerializerState & State)
```

[Разбор связанной реализации](symbols-1550.md#sym-1549807)

<a id="sym-1549971"></a>

## FJsonStructDeserializerBackend::FJsonStructDeserializerBackend

Source/Runtime/Serialization/Public/Backends/JsonStructDeserializerBackend.h, строка 34 · function

```
FJsonStructDeserializerBackend::FJsonStructDeserializerBackend(FArchive & Archive)
```

AST · строки 34–36

```
35 Инициализирует — : JsonReader(TJsonReader<WIDECHAR>::Create(&Archive))
36 Пустое тело функции.
```

<a id="sym-1549972"></a>

## FJsonStructDeserializerBackend::GetCurrentPropertyName

Source/Runtime/Serialization/Public/Backends/JsonStructDeserializerBackend.h, строка 42 · prototype

```
const FString & FJsonStructDeserializerBackend::GetCurrentPropertyName() const
```

[Разбор связанной реализации](symbols-1550.md#sym-1549808)

<a id="sym-1549973"></a>

## FJsonStructDeserializerBackend::GetDebugString

Source/Runtime/Serialization/Public/Backends/JsonStructDeserializerBackend.h, строка 43 · prototype

```
FString FJsonStructDeserializerBackend::GetDebugString() const
```

[Разбор связанной реализации](symbols-1550.md#sym-1549809)

<a id="sym-1549974"></a>

## FJsonStructDeserializerBackend::GetLastErrorMessage

Source/Runtime/Serialization/Public/Backends/JsonStructDeserializerBackend.h, строка 44 · prototype

```
const FString & FJsonStructDeserializerBackend::GetLastErrorMessage() const
```

[Разбор связанной реализации](symbols-1550.md#sym-1549810)

<a id="sym-1549975"></a>

## FJsonStructDeserializerBackend::GetNextToken

Source/Runtime/Serialization/Public/Backends/JsonStructDeserializerBackend.h, строка 45 · prototype

```
bool FJsonStructDeserializerBackend::GetNextToken(EStructDeserializerBackendTokens & OutToken)
```

[Разбор связанной реализации](symbols-1550.md#sym-1549811)

<a id="sym-1549976"></a>

## FJsonStructDeserializerBackend::ReadProperty

Source/Runtime/Serialization/Public/Backends/JsonStructDeserializerBackend.h, строка 46 · prototype

```
bool FJsonStructDeserializerBackend::ReadProperty(FProperty * Property,FProperty * Outer,void * Data,int32 ArrayIndex)
```

[Разбор связанной реализации](symbols-1550.md#sym-1549812)

<a id="sym-1549977"></a>

## FJsonStructDeserializerBackend::SkipArray

Source/Runtime/Serialization/Public/Backends/JsonStructDeserializerBackend.h, строка 47 · prototype

```
void FJsonStructDeserializerBackend::SkipArray()
```

[Разбор связанной реализации](symbols-1550.md#sym-1549813)

<a id="sym-1549978"></a>

## FJsonStructDeserializerBackend::SkipStructure

Source/Runtime/Serialization/Public/Backends/JsonStructDeserializerBackend.h, строка 48 · prototype

```
void FJsonStructDeserializerBackend::SkipStructure()
```

[Разбор связанной реализации](symbols-1550.md#sym-1549814)

<a id="sym-1549979"></a>

## FJsonStructDeserializerBackend::GetLastIdentifier

Source/Runtime/Serialization/Public/Backends/JsonStructDeserializerBackend.h, строка 51 · function

```
FString & FJsonStructDeserializerBackend::GetLastIdentifier()
```

Границы Ctags · строки 51–54

```
53 Возвращает LastIdentifier
```

<a id="sym-1549980"></a>

## FJsonStructDeserializerBackend::GetLastNotation

Source/Runtime/Serialization/Public/Backends/JsonStructDeserializerBackend.h, строка 56 · function

```
EJsonNotation FJsonStructDeserializerBackend::GetLastNotation()
```

AST · строки 56–59

```
58 Возвращает LastNotation
```

<a id="sym-1549981"></a>

## FJsonStructDeserializerBackend::GetReader

Source/Runtime/Serialization/Public/Backends/JsonStructDeserializerBackend.h, строка 61 · function

```
TSharedRef<TJsonReader<WIDECHAR>> & FJsonStructDeserializerBackend::GetReader()
```

Границы Ctags · строки 61–64

```
63 Возвращает JsonReader
```

<a id="sym-1549982"></a>

## FJsonStructSerializerBackend::FJsonStructSerializerBackend

Source/Runtime/Serialization/Public/Backends/JsonStructSerializerBackend.h, строка 36 · function

```
FJsonStructSerializerBackend::FJsonStructSerializerBackend(FArchive & InArchive,const EStructSerializerBackendFlags InFlags)
```

AST · строки 36–39

```
37 Инициализирует — : JsonWriter(TJsonWriter<UCS2CHAR>::Create(&InArchive)) , Flags(InFlags)
39 Пустое тело функции.
```

<a id="sym-1549983"></a>

## FJsonStructSerializerBackend::BeginArray

Source/Runtime/Serialization/Public/Backends/JsonStructSerializerBackend.h, строка 45 · prototype

```
void FJsonStructSerializerBackend::BeginArray(const FStructSerializerState & State)
```

[Разбор связанной реализации](symbols-1550.md#sym-1549815)

<a id="sym-1549984"></a>

## FJsonStructSerializerBackend::BeginStructure

Source/Runtime/Serialization/Public/Backends/JsonStructSerializerBackend.h, строка 46 · prototype

```
void FJsonStructSerializerBackend::BeginStructure(const FStructSerializerState & State)
```

[Разбор связанной реализации](symbols-1550.md#sym-1549816)

<a id="sym-1549985"></a>

## FJsonStructSerializerBackend::EndArray

Source/Runtime/Serialization/Public/Backends/JsonStructSerializerBackend.h, строка 47 · prototype

```
void FJsonStructSerializerBackend::EndArray(const FStructSerializerState & State)
```

[Разбор связанной реализации](symbols-1550.md#sym-1549817)

<a id="sym-1549986"></a>

## FJsonStructSerializerBackend::EndStructure

Source/Runtime/Serialization/Public/Backends/JsonStructSerializerBackend.h, строка 48 · prototype

```
void FJsonStructSerializerBackend::EndStructure(const FStructSerializerState & State)
```

[Разбор связанной реализации](symbols-1550.md#sym-1549818)

<a id="sym-1549987"></a>

## FJsonStructSerializerBackend::WriteComment

Source/Runtime/Serialization/Public/Backends/JsonStructSerializerBackend.h, строка 49 · prototype

```
void FJsonStructSerializerBackend::WriteComment(const FString & Comment)
```

[Разбор связанной реализации](symbols-1550.md#sym-1549819)

<a id="sym-1549988"></a>

## FJsonStructSerializerBackend::WriteProperty

Source/Runtime/Serialization/Public/Backends/JsonStructSerializerBackend.h, строка 50 · prototype

```
void FJsonStructSerializerBackend::WriteProperty(const FStructSerializerState & State,int32 ArrayIndex=0)
```

[Разбор связанной реализации](symbols-1550.md#sym-1549820)

<a id="sym-1549989"></a>

## FJsonStructSerializerBackend::WritePODArray

Source/Runtime/Serialization/Public/Backends/JsonStructSerializerBackend.h, строка 51 · prototype

```
bool FJsonStructSerializerBackend::WritePODArray(const FStructSerializerState & State)
```

[Разбор связанной реализации](symbols-1550.md#sym-1549821)

<a id="sym-1549990"></a>

## FJsonStructSerializerBackend::GetWriter

Source/Runtime/Serialization/Public/Backends/JsonStructSerializerBackend.h, строка 56 · function

```
TSharedRef<TJsonWriter<UCS2CHAR>> & FJsonStructSerializerBackend::GetWriter()
```

Границы Ctags · строки 56–59

```
58 Возвращает JsonWriter
```

<a id="sym-1549991"></a>

## FJsonStructSerializerBackend::WritePropertyValue

Source/Runtime/Serialization/Public/Backends/JsonStructSerializerBackend.h, строка 63 · function

```
void FJsonStructSerializerBackend::WritePropertyValue(const FStructSerializerState & State,const ValueType & Value)
```

AST · строки 63–86

```
66 Если ((State.ValueProperty == nullptr) || ((State.ValueProperty->ArrayDim > 1 || State.ValueProperty->GetOwner<FArrayProperty>() || State.ValueProperty->GetOwner<FSetProperty>() || (State.ValueProperty->GetOwner<FMapProperty>() && State.KeyProperty == nullptr)) && !EnumHasAnyFlags(State.StateFlags, EStructSerializerStateFlags::WritingContainerElement)))
72   Вызывает JsonWriter->WriteValue(Value)
75 Иначе
75   Если (State.KeyProperty != nullptr)
77     Объявляет — FString KeyString;
78     Вызывает State.KeyProperty->ExportTextItem_Direct(KeyString, State.KeyData, nullptr, nullptr, PPF_None)
79     Вызывает JsonWriter->WriteValue(KeyString, Value)
82   Иначе
84     Вызывает JsonWriter->WriteValue(State.ValueProperty->GetName(), Value)
```

<a id="sym-1549992"></a>

## FJsonStructSerializerBackend::WriteNull

Source/Runtime/Serialization/Public/Backends/JsonStructSerializerBackend.h, строка 89 · function

```
void FJsonStructSerializerBackend::WriteNull(const FStructSerializerState & State)
```

AST · строки 89–109

```
91 Если ((State.ValueProperty == nullptr) || ((State.ValueProperty->ArrayDim > 1 || State.ValueProperty->GetOwner<FArrayProperty>() || State.ValueProperty->GetOwner<FSetProperty>() || (State.ValueProperty->GetOwner<FMapProperty>() && State.KeyProperty == nullptr)) && !EnumHasAnyFlags(State.StateFlags, EStructSerializerStateFlags::WritingContainerElement)))
97   Вызывает JsonWriter->WriteNull()
99 Иначе
99   Если (State.KeyProperty != nullptr)
101     Объявляет — FString KeyString;
102     Вызывает State.KeyProperty->ExportTextItem_Direct(KeyString, State.KeyData, nullptr, nullptr, PPF_None)
103     Вызывает JsonWriter->WriteNull(KeyString)
105   Иначе
107     Вызывает JsonWriter->WriteNull(State.ValueProperty->GetName())
```

<a id="sym-1549993"></a>

## IStructDeserializerBackend::GetCurrentPropertyName

Source/Runtime/Serialization/Public/IStructDeserializerBackend.h, строка 52 · prototype

```
const FString & IStructDeserializerBackend::GetCurrentPropertyName() const
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1549994"></a>

## IStructDeserializerBackend::GetDebugString

Source/Runtime/Serialization/Public/IStructDeserializerBackend.h, строка 63 · prototype

```
FString IStructDeserializerBackend::GetDebugString() const
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1549995"></a>

## IStructDeserializerBackend::GetLastErrorMessage

Source/Runtime/Serialization/Public/IStructDeserializerBackend.h, строка 70 · prototype

```
const FString & IStructDeserializerBackend::GetLastErrorMessage() const
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1549996"></a>

## IStructDeserializerBackend::GetNextToken

Source/Runtime/Serialization/Public/IStructDeserializerBackend.h, строка 78 · prototype

```
bool IStructDeserializerBackend::GetNextToken(EStructDeserializerBackendTokens & OutToken)
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1549997"></a>

## IStructDeserializerBackend::ReadProperty

Source/Runtime/Serialization/Public/IStructDeserializerBackend.h, строка 89 · prototype

```
bool IStructDeserializerBackend::ReadProperty(FProperty * Property,FProperty * Outer,void * Data,int32 ArrayIndex)
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1549998"></a>

## IStructDeserializerBackend::ReadPODArray

Source/Runtime/Serialization/Public/IStructDeserializerBackend.h, строка 99 · function

```
bool IStructDeserializerBackend::ReadPODArray(FArrayProperty * ArrayProperty,void * Data)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 99–99

```
99 Возвращает false
```

<a id="sym-1549999"></a>

## IStructDeserializerBackend::SkipArray

Source/Runtime/Serialization/Public/IStructDeserializerBackend.h, строка 102 · prototype

```
void IStructDeserializerBackend::SkipArray()
```

Явное объявление · строки 102–102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1550000"></a>

## IStructDeserializerBackend::SkipStructure

Source/Runtime/Serialization/Public/IStructDeserializerBackend.h, строка 105 · prototype

```
void IStructDeserializerBackend::SkipStructure()
```

Явное объявление · строки 105–105

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

