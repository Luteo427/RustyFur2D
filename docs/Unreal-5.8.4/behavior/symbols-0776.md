# Записи 775001–776000

[По модулям](README.md) · [Предыдущий том](symbols-0775.md) · [Следующий том](symbols-0777.md)

<a id="sym-775001"></a>

## HdxBoundingBoxTask::~HdxBoundingBoxTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/boundingBoxTask.h, строка 71 · prototype

```
HDX_API HdxBoundingBoxTask::~HdxBoundingBoxTask()
```

Реализация для этой записи пока не установлена.

<a id="sym-775002"></a>

## HdxBoundingBoxTask::Prepare

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/boundingBoxTask.h, строка 75 · prototype

```
HDX_API void HdxBoundingBoxTask::Prepare(HdTaskContext * ctx,HdRenderIndex * renderIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-775003"></a>

## HdxBoundingBoxTask::Execute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/boundingBoxTask.h, строка 80 · prototype

```
HDX_API void HdxBoundingBoxTask::Execute(HdTaskContext * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-775004"></a>

## HdxBoundingBoxTask::_Sync

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/boundingBoxTask.h, строка 85 · prototype

```
HDX_API void HdxBoundingBoxTask::_Sync(HdSceneDelegate * delegate,HdTaskContext * ctx,HdDirtyBits * dirtyBits)
```

Реализация для этой записи пока не установлена.

<a id="sym-775005"></a>

## HdxBoundingBoxTask::HdxBoundingBoxTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/boundingBoxTask.h, строка 90 · prototype

```
HdxBoundingBoxTask::HdxBoundingBoxTask()
```

Явное объявление · строки 90–90

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-775006"></a>

## HdxBoundingBoxTask::HdxBoundingBoxTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/boundingBoxTask.h, строка 91 · prototype

```
HdxBoundingBoxTask::HdxBoundingBoxTask(const HdxBoundingBoxTask &)
```

Явное объявление · строки 91–91

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-775007"></a>

## HdxBoundingBoxTask::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/boundingBoxTask.h, строка 92 · prototype

```
HdxBoundingBoxTask & HdxBoundingBoxTask::operator =(const HdxBoundingBoxTask &)
```

Явное объявление · строки 92–92

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-775008"></a>

## HdxBoundingBoxTask::_CreateShaderResources

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/boundingBoxTask.h, строка 95 · prototype

```
bool HdxBoundingBoxTask::_CreateShaderResources()
```

Комментарий исходника

```
Utility function to create the shader for drawing dashed lines.
```

<a id="sym-775009"></a>

## HdxBoundingBoxTask::_CreateBufferResources

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/boundingBoxTask.h, строка 98 · prototype

```
bool HdxBoundingBoxTask::_CreateBufferResources()
```

Комментарий исходника

```
Utility function to create buffer resources.
```

<a id="sym-775010"></a>

## HdxBoundingBoxTask::_CreateResourceBindings

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/boundingBoxTask.h, строка 101 · prototype

```
bool HdxBoundingBoxTask::_CreateResourceBindings()
```

Комментарий исходника

```
Utility to create resource bindings
```

<a id="sym-775011"></a>

## HdxBoundingBoxTask::_CreatePipeline

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/boundingBoxTask.h, строка 104 · prototype

```
bool HdxBoundingBoxTask::_CreatePipeline(const HgiTextureHandle & colorTexture,const HgiTextureHandle & depthTexture)
```

Комментарий исходника

```
Utility to create a pipeline.
```

<a id="sym-775012"></a>

## HdxBoundingBoxTask::_ComputeViewProjectionMatrix

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/boundingBoxTask.h, строка 109 · prototype

```
GfMatrix4d HdxBoundingBoxTask::_ComputeViewProjectionMatrix(const HdStRenderPassState & hdStRenderPassState) const
```

Комментарий исходника

```
Utility to get the view and projection matrix from the camera.
```

<a id="sym-775013"></a>

## HdxBoundingBoxTask::_UpdateShaderConstants

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/boundingBoxTask.h, строка 113 · prototype

```
void HdxBoundingBoxTask::_UpdateShaderConstants(HgiGraphicsCmds * gfxCmds,const GfVec4i & gfxViewport,const HdStRenderPassState & hdStRenderPassState)
```

Комментарий исходника

```
Utility to set the shader constants for drawing.
```

<a id="sym-775014"></a>

## HdxBoundingBoxTask::_DrawBBoxes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/boundingBoxTask.h, строка 119 · prototype

```
void HdxBoundingBoxTask::_DrawBBoxes(const HgiTextureHandle & colorTexture,const HgiTextureHandle & depthTexture,const HdStRenderPassState & hdStRenderPassState)
```

Комментарий исходника

```
Create and submit the draw commands.
```

<a id="sym-775015"></a>

## HdxBoundingBoxTask::_DestroyShaderProgram

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/boundingBoxTask.h, строка 125 · prototype

```
void HdxBoundingBoxTask::_DestroyShaderProgram()
```

Комментарий исходника

```
Destroy shader program and the shader functions it holds.
```

<a id="sym-775016"></a>

## HdxBoundingBoxTask::_PrintCompileErrors

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/boundingBoxTask.h, строка 128 · prototype

```
void HdxBoundingBoxTask::_PrintCompileErrors()
```

Комментарий исходника

```
Print shader compile errors.
```

<a id="sym-775017"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/boundingBoxTask.h, строка 145 · prototype

```
HDX_API std::ostream & operator <<(std::ostream & out,const HdxBoundingBoxTaskParams & pv)
```

Реализация для этой записи пока не установлена.

<a id="sym-775018"></a>

## operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/boundingBoxTask.h, строка 147 · prototype

```
HDX_API bool operator ==(const HdxBoundingBoxTaskParams & lhs,const HdxBoundingBoxTaskParams & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-775019"></a>

## operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/boundingBoxTask.h, строка 150 · prototype

```
HDX_API bool operator !=(const HdxBoundingBoxTaskParams & lhs,const HdxBoundingBoxTaskParams & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-775020"></a>

## HdxColorChannelTask::HdxColorChannelTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/colorChannelTask.h, строка 31 · prototype

```
HDX_API HdxColorChannelTask::HdxColorChannelTask(HdSceneDelegate * delegate,SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-775021"></a>

## HdxColorChannelTask::~HdxColorChannelTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/colorChannelTask.h, строка 34 · prototype

```
HDX_API HdxColorChannelTask::~HdxColorChannelTask()
```

Реализация для этой записи пока не установлена.

<a id="sym-775022"></a>

## HdxColorChannelTask::Prepare

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/colorChannelTask.h, строка 38 · prototype

```
HDX_API void HdxColorChannelTask::Prepare(HdTaskContext * ctx,HdRenderIndex * renderIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-775023"></a>

## HdxColorChannelTask::Execute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/colorChannelTask.h, строка 43 · prototype

```
HDX_API void HdxColorChannelTask::Execute(HdTaskContext * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-775024"></a>

## HdxColorChannelTask::_Sync

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/colorChannelTask.h, строка 48 · prototype

```
HDX_API void HdxColorChannelTask::_Sync(HdSceneDelegate * delegate,HdTaskContext * ctx,HdDirtyBits * dirtyBits)
```

Реализация для этой записи пока не установлена.

<a id="sym-775025"></a>

## HdxColorChannelTask::HdxColorChannelTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/colorChannelTask.h, строка 53 · prototype

```
HdxColorChannelTask::HdxColorChannelTask()
```

Явное объявление · строки 53–53

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-775026"></a>

## HdxColorChannelTask::HdxColorChannelTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/colorChannelTask.h, строка 54 · prototype

```
HdxColorChannelTask::HdxColorChannelTask(const HdxColorChannelTask &)
```

Явное объявление · строки 54–54

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-775027"></a>

## HdxColorChannelTask::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/colorChannelTask.h, строка 55 · prototype

```
HdxColorChannelTask & HdxColorChannelTask::operator =(const HdxColorChannelTask &)
```

Явное объявление · строки 55–55

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-775028"></a>

## HdxColorChannelTask::_UpdateParameterBuffer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/colorChannelTask.h, строка 59 · prototype

```
bool HdxColorChannelTask::_UpdateParameterBuffer(float screenSizeX,float screenSizeY)
```

Комментарий исходника

```
Utility function to update the shader uniform parameters.
Returns true if the values were updated. False if unchanged.
```

<a id="sym-775029"></a>

## HdxColorChannelTask::_ParameterBuffer::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/colorChannelTask.h, строка 67 · function

```
bool HdxColorChannelTask::_ParameterBuffer::operator ==(const _ParameterBuffer & other) const
```

AST · строки 67–71

```
68 Возвращает channel == other.channel && screenSize[0] == other.screenSize[0] && screenSize[1] == other.screenSize[1]
```

<a id="sym-775030"></a>

## HdxColorChannelTaskParams::HdxColorChannelTaskParams

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/colorChannelTask.h, строка 89 · function

```
HdxColorChannelTaskParams::HdxColorChannelTaskParams()
```

AST · строки 89–89

```
89 Пустое тело функции.
```

<a id="sym-775031"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/colorChannelTask.h, строка 98 · prototype

```
HDX_API std::ostream & operator <<(std::ostream & out,const HdxColorChannelTaskParams & pv)
```

Реализация для этой записи пока не установлена.

<a id="sym-775032"></a>

## operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/colorChannelTask.h, строка 100 · prototype

```
HDX_API bool operator ==(const HdxColorChannelTaskParams & lhs,const HdxColorChannelTaskParams & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-775033"></a>

## operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/colorChannelTask.h, строка 103 · prototype

```
HDX_API bool operator !=(const HdxColorChannelTaskParams & lhs,const HdxColorChannelTaskParams & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-775034"></a>

## HdxColorCorrectionTaskParams::HdxColorCorrectionTaskParams

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/colorCorrectionTask.h, строка 37 · prototype

```
HDX_API HdxColorCorrectionTaskParams::HdxColorCorrectionTaskParams()
```

Реализация для этой записи пока не установлена.

<a id="sym-775035"></a>

## HdxColorCorrectionTask::HdxColorCorrectionTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/colorCorrectionTask.h, строка 77 · prototype

```
HDX_API HdxColorCorrectionTask::HdxColorCorrectionTask(HdSceneDelegate * delegate,SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-775036"></a>

## HdxColorCorrectionTask::~HdxColorCorrectionTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/colorCorrectionTask.h, строка 80 · prototype

```
HDX_API HdxColorCorrectionTask::~HdxColorCorrectionTask()
```

Реализация для этой записи пока не установлена.

<a id="sym-775037"></a>

## HdxColorCorrectionTask::Prepare

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/colorCorrectionTask.h, строка 84 · prototype

```
HDX_API void HdxColorCorrectionTask::Prepare(HdTaskContext * ctx,HdRenderIndex * renderIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-775038"></a>

## HdxColorCorrectionTask::Execute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/colorCorrectionTask.h, строка 89 · prototype

```
HDX_API void HdxColorCorrectionTask::Execute(HdTaskContext * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-775039"></a>

## HdxColorCorrectionTask::_Sync

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/colorCorrectionTask.h, строка 94 · prototype

```
HDX_API void HdxColorCorrectionTask::_Sync(HdSceneDelegate * delegate,HdTaskContext * ctx,HdDirtyBits * dirtyBits)
```

Реализация для этой записи пока не установлена.

<a id="sym-775040"></a>

## HdxColorCorrectionTask::HdxColorCorrectionTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/colorCorrectionTask.h, строка 99 · prototype

```
HdxColorCorrectionTask::HdxColorCorrectionTask()
```

Явное объявление · строки 99–99

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-775041"></a>

## HdxColorCorrectionTask::HdxColorCorrectionTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/colorCorrectionTask.h, строка 100 · prototype

```
HdxColorCorrectionTask::HdxColorCorrectionTask(const HdxColorCorrectionTask &)
```

Явное объявление · строки 100–100

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-775042"></a>

## HdxColorCorrectionTask::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/colorCorrectionTask.h, строка 101 · prototype

```
HdxColorCorrectionTask & HdxColorCorrectionTask::operator =(const HdxColorCorrectionTask &)
```

Явное объявление · строки 101–101

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-775043"></a>

## HdxColorCorrectionTask::_CreateOpenColorIOResources

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/colorCorrectionTask.h, строка 130 · prototype

```
void HdxColorCorrectionTask::_CreateOpenColorIOResources(Hgi * hgi,HdxColorCorrectionTaskParams const & params,_OCIOResources * result)
```

Реализация для этой записи пока не установлена.

<a id="sym-775044"></a>

## HdxColorCorrectionTask::_CreateOpenColorIOResourcesImpl

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/colorCorrectionTask.h, строка 135 · prototype

```
void HdxColorCorrectionTask::_CreateOpenColorIOResourcesImpl(Hgi * hgi,HdxColorCorrectionTaskParams const & params,_OCIOResources * result)
```

Реализация для этой записи пока не установлена.

<a id="sym-775045"></a>

## HdxColorCorrectionTask::_GetUseOcio

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/colorCorrectionTask.h, строка 141 · prototype

```
bool HdxColorCorrectionTask::_GetUseOcio() const
```

Комментарий исходника

```
Utility to check if OCIO should be used
```

<a id="sym-775046"></a>

## HdxColorCorrectionTask::_CreateShaderResources

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/colorCorrectionTask.h, строка 144 · prototype

```
bool HdxColorCorrectionTask::_CreateShaderResources()
```

Комментарий исходника

```
Utility function to create the GL program for color correction
```

<a id="sym-775047"></a>

## HdxColorCorrectionTask::_CreateOpenColorIOShaderCode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/colorCorrectionTask.h, строка 147 · prototype

```
std::string HdxColorCorrectionTask::_CreateOpenColorIOShaderCode(std::string & ocioGpuShaderText,HgiShaderFunctionDesc & fragDesc)
```

Комментарий исходника

```
OCIO version-specific code for shader code generation.
```

<a id="sym-775048"></a>

## HdxColorCorrectionTask::_CreateBufferResources

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/colorCorrectionTask.h, строка 151 · prototype

```
bool HdxColorCorrectionTask::_CreateBufferResources()
```

Комментарий исходника

```
Utility function to create buffer resources.
```

<a id="sym-775049"></a>

## HdxColorCorrectionTask::_CreateResourceBindings

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/colorCorrectionTask.h, строка 154 · prototype

```
bool HdxColorCorrectionTask::_CreateResourceBindings(HgiTextureHandle const & aovTexture)
```

Комментарий исходника

```
Utility to create resource bindings
```

<a id="sym-775050"></a>

## HdxColorCorrectionTask::_CreateOpenColorIOLUTBindings

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/colorCorrectionTask.h, строка 157 · prototype

```
void HdxColorCorrectionTask::_CreateOpenColorIOLUTBindings(HgiResourceBindingsDesc & resourceDesc)
```

Комментарий исходника

```
OCIO version-specific code for setting LUT bindings.
```

<a id="sym-775051"></a>

## HdxColorCorrectionTask::_CreatePipeline

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/colorCorrectionTask.h, строка 160 · prototype

```
bool HdxColorCorrectionTask::_CreatePipeline(HgiTextureHandle const & aovTexture)
```

Комментарий исходника

```
Utility to create a pipeline
```

<a id="sym-775052"></a>

## HdxColorCorrectionTask::_CreateAovSampler

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/colorCorrectionTask.h, строка 163 · prototype

```
bool HdxColorCorrectionTask::_CreateAovSampler()
```

Комментарий исходника

```
Utility to create an AOV sampler
```

<a id="sym-775053"></a>

## HdxColorCorrectionTask::_ApplyColorCorrection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/colorCorrectionTask.h, строка 166 · prototype

```
void HdxColorCorrectionTask::_ApplyColorCorrection(HgiTextureHandle const & aovTexture)
```

Комментарий исходника

```
Apply color correction to the currently bound framebuffer.
```

<a id="sym-775054"></a>

## HdxColorCorrectionTask::_SetConstants

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/colorCorrectionTask.h, строка 169 · prototype

```
void HdxColorCorrectionTask::_SetConstants(HgiGraphicsCmds * gfxCmds)
```

Комментарий исходника

```
OCIO version-specific code for setting constants.
```

<a id="sym-775055"></a>

## HdxColorCorrectionTask::_DestroyShaderProgram

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/colorCorrectionTask.h, строка 172 · prototype

```
void HdxColorCorrectionTask::_DestroyShaderProgram()
```

Комментарий исходника

```
Destroy shader program and the shader functions it holds.
```

<a id="sym-775056"></a>

## HdxColorCorrectionTask::_PrintCompileErrors

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/colorCorrectionTask.h, строка 175 · prototype

```
void HdxColorCorrectionTask::_PrintCompileErrors()
```

Комментарий исходника

```
Print shader compile errors.
```

<a id="sym-775057"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/colorCorrectionTask.h, строка 216 · prototype

```
HDX_API std::ostream & operator <<(std::ostream & out,const HdxColorCorrectionTaskParams & pv)
```

Реализация для этой записи пока не установлена.

<a id="sym-775058"></a>

## operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/colorCorrectionTask.h, строка 218 · prototype

```
HDX_API bool operator ==(const HdxColorCorrectionTaskParams & lhs,const HdxColorCorrectionTaskParams & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-775059"></a>

## operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/colorCorrectionTask.h, строка 221 · prototype

```
HDX_API bool operator !=(const HdxColorCorrectionTaskParams & lhs,const HdxColorCorrectionTaskParams & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-775060"></a>

## HdxColorizeSelectionTaskParams::HdxColorizeSelectionTaskParams

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/colorizeSelectionTask.h, строка 25 · function

```
HdxColorizeSelectionTaskParams::HdxColorizeSelectionTaskParams()
```

AST · строки 25–35

```
26 Инициализирует — : enableSelectionHighlight(false) , enableLocateHighlight(false) , selectionColor(0) , locateColor(0) , enableOutline(false) , outlineRadius(5) , primIdBufferPath() , instanceIdBufferPath() , elementIdBufferPath()
35 Пустое тело функции.
```

<a id="sym-775061"></a>

## HdxColorizeSelectionTask::HdxColorizeSelectionTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/colorizeSelectionTask.h, строка 63 · prototype

```
HDX_API HdxColorizeSelectionTask::HdxColorizeSelectionTask(HdSceneDelegate * delegate,SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-775062"></a>

## HdxColorizeSelectionTask::~HdxColorizeSelectionTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/colorizeSelectionTask.h, строка 66 · prototype

```
HDX_API HdxColorizeSelectionTask::~HdxColorizeSelectionTask()
```

Реализация для этой записи пока не установлена.

<a id="sym-775063"></a>

## HdxColorizeSelectionTask::IsConverged

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/colorizeSelectionTask.h, строка 69 · prototype

```
bool HdxColorizeSelectionTask::IsConverged() const
```

Комментарий исходника

```
Hooks for progressive rendering.
```

<a id="sym-775064"></a>

## HdxColorizeSelectionTask::Prepare

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/colorizeSelectionTask.h, строка 73 · prototype

```
HDX_API void HdxColorizeSelectionTask::Prepare(HdTaskContext * ctx,HdRenderIndex * renderIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-775065"></a>

## HdxColorizeSelectionTask::Execute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/colorizeSelectionTask.h, строка 78 · prototype

```
HDX_API void HdxColorizeSelectionTask::Execute(HdTaskContext * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-775066"></a>

## HdxColorizeSelectionTask::_Sync

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/colorizeSelectionTask.h, строка 83 · prototype

```
HDX_API void HdxColorizeSelectionTask::_Sync(HdSceneDelegate * delegate,HdTaskContext * ctx,HdDirtyBits * dirtyBits)
```

Реализация для этой записи пока не установлена.

<a id="sym-775067"></a>

## HdxColorizeSelectionTask::_ColorizeSelection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/colorizeSelectionTask.h, строка 90 · prototype

```
void HdxColorizeSelectionTask::_ColorizeSelection()
```

Комментарий исходника

```
The core colorizing logic of this task: given the ID buffers and the
selection buffer, produce a color output at each pixel.
```

<a id="sym-775068"></a>

## HdxColorizeSelectionTask::_GetColorForMode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/colorizeSelectionTask.h, строка 92 · prototype

```
GfVec4f HdxColorizeSelectionTask::_GetColorForMode(int mode) const
```

Реализация для этой записи пока не установлена.

<a id="sym-775069"></a>

## HdxColorizeSelectionTask::_UpdateParameterBuffer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/colorizeSelectionTask.h, строка 96 · prototype

```
bool HdxColorizeSelectionTask::_UpdateParameterBuffer()
```

Комментарий исходника

```
Utility function to update the shader uniform parameters.
Returns true if the values were updated. False if unchanged.
```

<a id="sym-775070"></a>

## HdxColorizeSelectionTask::_CreateTexture

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/colorizeSelectionTask.h, строка 100 · prototype

```
void HdxColorizeSelectionTask::_CreateTexture(int width,int height,HdFormat format,void * data)
```

Комментарий исходника

```
Create a new GPU texture for the provided format and pixel data.
If an old texture exists it will be destroyed first.
```

<a id="sym-775071"></a>

## HdxColorizeSelectionTask::_ParameterBuffer::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/colorizeSelectionTask.h, строка 117 · function

```
bool HdxColorizeSelectionTask::_ParameterBuffer::operator ==(const _ParameterBuffer & other) const
```

AST · строки 117–121

```
118 Возвращает texelSize == other.texelSize && enableOutline == other.enableOutline && radius == other.radius
```

<a id="sym-775072"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/colorizeSelectionTask.h, строка 148 · prototype

```
HDX_API std::ostream & operator <<(std::ostream & out,const HdxColorizeSelectionTaskParams & pv)
```

Реализация для этой записи пока не установлена.

<a id="sym-775073"></a>

## operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/colorizeSelectionTask.h, строка 151 · prototype

```
HDX_API bool operator ==(const HdxColorizeSelectionTaskParams & lhs,const HdxColorizeSelectionTaskParams & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-775074"></a>

## operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/colorizeSelectionTask.h, строка 154 · prototype

```
HDX_API bool operator !=(const HdxColorizeSelectionTaskParams & lhs,const HdxColorizeSelectionTaskParams & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-775075"></a>

## TF_DECLARE_REF_PTRS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/drawTargetTask.h, строка 28 · prototype

```
TF_DECLARE_REF_PTRS(GlfSimpleLightingContext)
```

[Одноимённые определения макроса](macros.md#macro-1865)

<a id="sym-775076"></a>

## HdxDrawTargetTask::HdxDrawTargetTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/drawTargetTask.h, строка 39 · prototype

```
HDX_API HdxDrawTargetTask::HdxDrawTargetTask(HdSceneDelegate * delegate,SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-775077"></a>

## HdxDrawTargetTask::~HdxDrawTargetTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/drawTargetTask.h, строка 42 · prototype

```
HDX_API HdxDrawTargetTask::~HdxDrawTargetTask()
```

Реализация для этой записи пока не установлена.

<a id="sym-775078"></a>

## HdxDrawTargetTask::Sync

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/drawTargetTask.h, строка 46 · prototype

```
HDX_API void HdxDrawTargetTask::Sync(HdSceneDelegate * delegate,HdTaskContext * ctx,HdDirtyBits * dirtyBits)
```

Реализация для этой записи пока не установлена.

<a id="sym-775079"></a>

## HdxDrawTargetTask::Prepare

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/drawTargetTask.h, строка 52 · prototype

```
HDX_API void HdxDrawTargetTask::Prepare(HdTaskContext * ctx,HdRenderIndex * renderIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-775080"></a>

## HdxDrawTargetTask::Execute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/drawTargetTask.h, строка 57 · prototype

```
HDX_API void HdxDrawTargetTask::Execute(HdTaskContext * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-775081"></a>

## HdxDrawTargetTask::GetRenderTags

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/drawTargetTask.h, строка 61 · prototype

```
HDX_API const TfTokenVector & HdxDrawTargetTask::GetRenderTags() const
```

Реализация для этой записи пока не установлена.

<a id="sym-775082"></a>

## HdxDrawTargetTask::_ComputeRenderPassInfos

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/drawTargetTask.h, строка 68 · prototype

```
_RenderPassInfoVector HdxDrawTargetTask::_ComputeRenderPassInfos(HdRenderIndex * renderIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-775083"></a>

## HdxDrawTargetTask::_ComputeCameraInfo

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/drawTargetTask.h, строка 71 · prototype

```
_CameraInfo HdxDrawTargetTask::_ComputeCameraInfo(const HdRenderIndex & renderIndex,const HdStDrawTarget * drawTarget)
```

Реализация для этой записи пока не установлена.

<a id="sym-775084"></a>

## HdxDrawTargetTask::_UpdateLightingContext

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/drawTargetTask.h, строка 74 · prototype

```
void HdxDrawTargetTask::_UpdateLightingContext(const _CameraInfo & cameraInfo,GlfSimpleLightingContextConstRefPtr const & srcContext,GlfSimpleLightingContextRefPtr const & ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-775085"></a>

## HdxDrawTargetTask::_UpdateRenderPassState

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/drawTargetTask.h, строка 78 · prototype

```
void HdxDrawTargetTask::_UpdateRenderPassState(const HdRenderIndex & renderIndex,const _CameraInfo & cameraInfo,HdStSimpleLightingShaderSharedPtr const & lightingShader,const HdStDrawTargetRenderPassState * srcState,HdStRenderPassStateSharedPtr const & state) const
```

Реализация для этой записи пока не установлена.

<a id="sym-775086"></a>

## HdxDrawTargetTask::_UpdateRenderPass

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/drawTargetTask.h, строка 84 · prototype

```
void HdxDrawTargetTask::_UpdateRenderPass(_RenderPassInfo * info)
```

Реализация для этой записи пока не установлена.

<a id="sym-775087"></a>

## HdxDrawTargetTask::HdxDrawTargetTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/drawTargetTask.h, строка 115 · prototype

```
HdxDrawTargetTask::HdxDrawTargetTask()
```

Явное объявление · строки 115–115

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-775088"></a>

## HdxDrawTargetTask::HdxDrawTargetTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/drawTargetTask.h, строка 116 · prototype

```
HdxDrawTargetTask::HdxDrawTargetTask(const HdxDrawTargetTask &)
```

Явное объявление · строки 116–116

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-775089"></a>

## HdxDrawTargetTask::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/drawTargetTask.h, строка 117 · prototype

```
HdxDrawTargetTask & HdxDrawTargetTask::operator =(const HdxDrawTargetTask &)
```

Явное объявление · строки 117–117

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-775090"></a>

## HdxDrawTargetTaskParams::HdxDrawTargetTaskParams

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/drawTargetTask.h, строка 122 · function

```
HdxDrawTargetTaskParams::HdxDrawTargetTaskParams()
```

AST · строки 122–136

```
123 Инициализирует — : overrideColor(0.0) , wireframeColor(0.0) , enableLighting(false) , alphaThreshold(0.0) , depthBiasUseDefault(true) , depthBiasEnable(false) , depthBiasConstantFactor(0.0f) , depthBiasSlopeFactor(1.0f) , depthFunc(HdCmpFuncLEqual) // XXX: When rendering draw targets we need alpha to coverage // at least until we support a transparency pass , enableAlphaToCoverage(true) , cullStyle(HdCullStyleBackUnlessDoubleSided)
136 Пустое тело функции.
```

<a id="sym-775091"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/drawTargetTask.h, строка 165 · prototype

```
HDX_API std::ostream & operator <<(std::ostream & out,const HdxDrawTargetTaskParams & pv)
```

Реализация для этой записи пока не установлена.

<a id="sym-775092"></a>

## operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/drawTargetTask.h, строка 167 · prototype

```
HDX_API bool operator ==(const HdxDrawTargetTaskParams & lhs,const HdxDrawTargetTaskParams & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-775093"></a>

## operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/drawTargetTask.h, строка 171 · prototype

```
HDX_API bool operator !=(const HdxDrawTargetTaskParams & lhs,const HdxDrawTargetTaskParams & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-775094"></a>

## HdxEffectsShader::~HdxEffectsShader

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/effectsShader.h, строка 48 · prototype

```
HDX_API HdxEffectsShader::~HdxEffectsShader()
```

Реализация для этой записи пока не установлена.

<a id="sym-775095"></a>

## HdxEffectsShader::PrintCompileErrors

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/effectsShader.h, строка 51 · prototype

```
void HdxEffectsShader::PrintCompileErrors(const HgiShaderFunctionHandle & shaderFn)
```

Комментарий исходника

```
Print shader compile errors for the shader function.
```

<a id="sym-775096"></a>

## HdxEffectsShader::PrintCompileErrors

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/effectsShader.h, строка 56 · prototype

```
void HdxEffectsShader::PrintCompileErrors(const HgiShaderProgramHandle & shaderProgram)
```

Комментарий исходника

```
Print shader compile errors for the shader program and any functions
it references.
```

<a id="sym-775097"></a>

## HdxEffectsShader::HdxEffectsShader

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/effectsShader.h, строка 60 · prototype

```
HdxEffectsShader::HdxEffectsShader()
```

Явное объявление · строки 60–60

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-775098"></a>

## HdxEffectsShader::HdxEffectsShader

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/effectsShader.h, строка 61 · prototype

```
HdxEffectsShader::HdxEffectsShader(const HdxEffectsShader &)
```

Явное объявление · строки 61–61

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-775099"></a>

## HdxEffectsShader::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/effectsShader.h, строка 62 · prototype

```
HdxEffectsShader & HdxEffectsShader::operator =(const HdxEffectsShader &)
```

Явное объявление · строки 62–62

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-775100"></a>

## HdxEffectsShader::HdxEffectsShader

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/effectsShader.h, строка 68 · prototype

```
HDX_API HdxEffectsShader::HdxEffectsShader(Hgi * hgi,const std::string & debugName)
```

Реализация для этой записи пока не установлена.

<a id="sym-775101"></a>

## HdxEffectsShader::_SetColorAttachments

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/effectsShader.h, строка 73 · prototype

```
HDX_API void HdxEffectsShader::_SetColorAttachments(const HgiAttachmentDescVector & colorAttachmentDescs)
```

Реализация для этой записи пока не установлена.

<a id="sym-775102"></a>

## HdxEffectsShader::_SetDepthAttachment

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/effectsShader.h, строка 77 · prototype

```
HDX_API void HdxEffectsShader::_SetDepthAttachment(const HgiAttachmentDesc & depthAttachmentDesc)
```

Реализация для этой записи пока не установлена.

<a id="sym-775103"></a>

## HdxEffectsShader::_SetPrimitiveType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/effectsShader.h, строка 81 · prototype

```
HDX_API void HdxEffectsShader::_SetPrimitiveType(HgiPrimitiveType primitiveType)
```

Реализация для этой записи пока не установлена.

<a id="sym-775104"></a>

## HdxEffectsShader::_SetShaderProgram

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/effectsShader.h, строка 85 · prototype

```
HDX_API void HdxEffectsShader::_SetShaderProgram(const HgiShaderProgramHandle & shaderProgram)
```

Реализация для этой записи пока не установлена.

<a id="sym-775105"></a>

## HdxEffectsShader::_SetVertexBufferDescs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/effectsShader.h, строка 89 · prototype

```
HDX_API void HdxEffectsShader::_SetVertexBufferDescs(const HgiVertexBufferDescVector & vertexBufferDescs)
```

Реализация для этой записи пока не установлена.

<a id="sym-775106"></a>

## HdxEffectsShader::_SetDepthStencilState

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/effectsShader.h, строка 93 · prototype

```
HDX_API void HdxEffectsShader::_SetDepthStencilState(const HgiDepthStencilState & depthStencilState)
```

Реализация для этой записи пока не установлена.

<a id="sym-775107"></a>

## HdxEffectsShader::_SetMultiSampleState

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/effectsShader.h, строка 97 · prototype

```
HDX_API void HdxEffectsShader::_SetMultiSampleState(const HgiMultiSampleState & multiSampleState)
```

Реализация для этой записи пока не установлена.

<a id="sym-775108"></a>

## HdxEffectsShader::_SetRasterizationState

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/effectsShader.h, строка 101 · prototype

```
HDX_API void HdxEffectsShader::_SetRasterizationState(const HgiRasterizationState & rasterizationState)
```

Реализация для этой записи пока не установлена.

<a id="sym-775109"></a>

## HdxEffectsShader::_SetShaderConstants

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/effectsShader.h, строка 105 · prototype

```
HDX_API void HdxEffectsShader::_SetShaderConstants(uint32_t byteSize,const void * data,HgiShaderStage stageUsage)
```

Реализация для этой записи пока не установлена.

<a id="sym-775110"></a>

## HdxEffectsShader::_SetTextureBindings

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/effectsShader.h, строка 111 · prototype

```
HDX_API void HdxEffectsShader::_SetTextureBindings(const HgiTextureBindDescVector & textures)
```

Реализация для этой записи пока не установлена.

<a id="sym-775111"></a>

## HdxEffectsShader::_SetBufferBindings

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/effectsShader.h, строка 115 · prototype

```
HDX_API void HdxEffectsShader::_SetBufferBindings(const HgiBufferBindDescVector & buffers)
```

Реализация для этой записи пока не установлена.

<a id="sym-775112"></a>

## HdxEffectsShader::_CreateAndSubmitGraphicsCmds

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/effectsShader.h, строка 121 · prototype

```
HDX_API void HdxEffectsShader::_CreateAndSubmitGraphicsCmds(const HgiTextureHandleVector & colorTextures,const HgiTextureHandleVector & colorResolveTextures,const HgiTextureHandle & depthTexture,const HgiTextureHandle & depthResolveTexture,const GfVec4i & viewport)
```

Реализация для этой записи пока не установлена.

<a id="sym-775113"></a>

## HdxEffectsShader::_RecordDrawCmds

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/effectsShader.h, строка 131 · prototype

```
HDX_API void HdxEffectsShader::_RecordDrawCmds()
```

Явное объявление · строки 131–131

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-775114"></a>

## HdxEffectsShader::_DrawNonIndexed

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/effectsShader.h, строка 135 · prototype

```
HDX_API void HdxEffectsShader::_DrawNonIndexed(const HgiBufferHandle & vertexBuffer,uint32_t vertexCount,uint32_t baseVertex,uint32_t instanceCount,uint32_t baseInstance)
```

Реализация для этой записи пока не установлена.

<a id="sym-775115"></a>

## HdxEffectsShader::_DrawIndexed

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/effectsShader.h, строка 145 · prototype

```
HDX_API void HdxEffectsShader::_DrawIndexed(const HgiBufferHandle & vertexBuffer,const HgiBufferHandle & indexBuffer,uint32_t indexCount,uint32_t indexBufferByteOffset,uint32_t baseVertex,uint32_t instanceCount,uint32_t baseInstance)
```

Реализация для этой записи пока не установлена.

<a id="sym-775116"></a>

## HdxEffectsShader::_GetHgi

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/effectsShader.h, строка 155 · prototype

```
HDX_API Hgi * HdxEffectsShader::_GetHgi() const
```

Реализация для этой записи пока не установлена.

<a id="sym-775117"></a>

## HdxEffectsShader::_DestroyShaderProgram

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/effectsShader.h, строка 158 · prototype

```
HDX_API void HdxEffectsShader::_DestroyShaderProgram(HgiShaderProgramHandle * shaderProgram)
```

Реализация для этой записи пока не установлена.

<a id="sym-775118"></a>

## HdxEffectsShader::_GetDebugName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/effectsShader.h, строка 161 · prototype

```
HDX_API const std::string & HdxEffectsShader::_GetDebugName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-775119"></a>

## HdxEffectsShader::_CreatePipeline

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/effectsShader.h, строка 164 · prototype

```
void HdxEffectsShader::_CreatePipeline(const HgiTextureHandleVector & colorTextures,const HgiTextureHandleVector & colorResolveTextures,const HgiTextureHandle & depthTexture,const HgiTextureHandle & depthResolveTexture)
```

Реализация для этой записи пока не установлена.

<a id="sym-775120"></a>

## HdxEffectsShader::_DestroyPipeline

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/effectsShader.h, строка 169 · prototype

```
void HdxEffectsShader::_DestroyPipeline()
```

Реализация для этой записи пока не установлена.

<a id="sym-775121"></a>

## HdxEffectsShader::_CreateResourceBindings

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/effectsShader.h, строка 171 · prototype

```
void HdxEffectsShader::_CreateResourceBindings()
```

Реализация для этой записи пока не установлена.

<a id="sym-775122"></a>

## HdxEffectsShader::_DestroyResourceBindings

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/effectsShader.h, строка 172 · prototype

```
void HdxEffectsShader::_DestroyResourceBindings()
```

Реализация для этой записи пока не установлена.

<a id="sym-775123"></a>

## HdxFreeCameraPrimDataSource::HD_DECLARE_DATASOURCE

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/freeCameraPrimDataSource.h, строка 34 · prototype

```
HdxFreeCameraPrimDataSource::HD_DECLARE_DATASOURCE(HdxFreeCameraPrimDataSource)
```

[Одноимённые определения макроса](macros.md#macro-618)

<a id="sym-775124"></a>

## HdxFreeCameraPrimDataSource::~HdxFreeCameraPrimDataSource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/freeCameraPrimDataSource.h, строка 37 · prototype

```
HDX_API HdxFreeCameraPrimDataSource::~HdxFreeCameraPrimDataSource()
```

Реализация для этой записи пока не установлена.

<a id="sym-775125"></a>

## HdxFreeCameraPrimDataSource::SetCamera

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/freeCameraPrimDataSource.h, строка 40 · prototype

```
HDX_API void HdxFreeCameraPrimDataSource::SetCamera(const GfCamera & camera,HdDataSourceLocatorSet * dirtyLocators=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-775126"></a>

## HdxFreeCameraPrimDataSource::SetWindowPolicy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/freeCameraPrimDataSource.h, строка 45 · prototype

```
HDX_API void HdxFreeCameraPrimDataSource::SetWindowPolicy(CameraUtilConformWindowPolicy policy,HdDataSourceLocatorSet * dirtyLocators=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-775127"></a>

## HdxFreeCameraPrimDataSource::SetViewAndProjectionMatrix

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/freeCameraPrimDataSource.h, строка 50 · prototype

```
HDX_API void HdxFreeCameraPrimDataSource::SetViewAndProjectionMatrix(const GfMatrix4d & viewMatrix,const GfMatrix4d & projectionMatrix,HdDataSourceLocatorSet * dirtyLocators=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-775128"></a>

## HdxFreeCameraPrimDataSource::SetClippingPlanes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/freeCameraPrimDataSource.h, строка 56 · prototype

```
HDX_API void HdxFreeCameraPrimDataSource::SetClippingPlanes(const std::vector<GfVec4f> & clippingPlanes,HdDataSourceLocatorSet * dirtyLocators=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-775129"></a>

## HdxFreeCameraPrimDataSource::Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/freeCameraPrimDataSource.h, строка 61 · prototype

```
HDX_API HdDataSourceBaseHandle HdxFreeCameraPrimDataSource::Get(const TfToken & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-775130"></a>

## HdxFreeCameraPrimDataSource::GetNames

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/freeCameraPrimDataSource.h, строка 64 · prototype

```
HDX_API TfTokenVector HdxFreeCameraPrimDataSource::GetNames()
```

Реализация для этой записи пока не установлена.

<a id="sym-775131"></a>

## HdxFreeCameraPrimDataSource::HdxFreeCameraPrimDataSource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/freeCameraPrimDataSource.h, строка 68 · prototype

```
HDX_API HdxFreeCameraPrimDataSource::HdxFreeCameraPrimDataSource(const GfCamera & camera=GfCamera (),CameraUtilConformWindowPolicy policy=CameraUtilFit)
```

Реализация для этой записи пока не установлена.

<a id="sym-775132"></a>

## HdxFreeCameraPrimDataSource::HdxFreeCameraPrimDataSource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/freeCameraPrimDataSource.h, строка 73 · prototype

```
HDX_API HdxFreeCameraPrimDataSource::HdxFreeCameraPrimDataSource(const GfMatrix4d & viewMatrix,const GfMatrix4d & projectionMatrix,CameraUtilConformWindowPolicy policy=CameraUtilFit)
```

Реализация для этой записи пока не установлена.

<a id="sym-775133"></a>

## HdxFreeCameraSceneDelegate::HdxFreeCameraSceneDelegate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/freeCameraSceneDelegate.h, строка 31 · prototype

```
HDX_API HdxFreeCameraSceneDelegate::HdxFreeCameraSceneDelegate(HdRenderIndex * renderIndex,SdfPath const & delegateId)
```

Реализация для этой записи пока не установлена.

<a id="sym-775134"></a>

## HdxFreeCameraSceneDelegate::~HdxFreeCameraSceneDelegate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/freeCameraSceneDelegate.h, строка 35 · prototype

```
HDX_API HdxFreeCameraSceneDelegate::~HdxFreeCameraSceneDelegate()
```

Реализация для этой записи пока не установлена.

<a id="sym-775135"></a>

## HdxFreeCameraSceneDelegate::GetCameraId

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/freeCameraSceneDelegate.h, строка 39 · function

```
const SdfPath & HdxFreeCameraSceneDelegate::GetCameraId() const
```

Границы Ctags · строки 39–41

```
40 Возвращает _cameraId
```

<a id="sym-775136"></a>

## HdxFreeCameraSceneDelegate::SetCamera

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/freeCameraSceneDelegate.h, строка 45 · prototype

```
HDX_API void HdxFreeCameraSceneDelegate::SetCamera(const GfCamera & camera)
```

Реализация для этой записи пока не установлена.

<a id="sym-775137"></a>

## HdxFreeCameraSceneDelegate::SetWindowPolicy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/freeCameraSceneDelegate.h, строка 48 · prototype

```
HDX_API void HdxFreeCameraSceneDelegate::SetWindowPolicy(CameraUtilConformWindowPolicy policy)
```

Реализация для этой записи пока не установлена.

<a id="sym-775138"></a>

## HdxFreeCameraSceneDelegate::SetMatrices

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/freeCameraSceneDelegate.h, строка 53 · prototype

```
HDX_API void HdxFreeCameraSceneDelegate::SetMatrices(GfMatrix4d const & viewMatrix,GfMatrix4d const & projMatrix)
```

Реализация для этой записи пока не установлена.

<a id="sym-775139"></a>

## HdxFreeCameraSceneDelegate::SetClipPlanes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/freeCameraSceneDelegate.h, строка 58 · prototype

```
HDX_API void HdxFreeCameraSceneDelegate::SetClipPlanes(std::vector<GfVec4f> const & clipPlanes)
```

Реализация для этой записи пока не установлена.

<a id="sym-775140"></a>

## HdxFreeCameraSceneDelegate::GetTransform

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/freeCameraSceneDelegate.h, строка 62 · prototype

```
HDX_API GfMatrix4d HdxFreeCameraSceneDelegate::GetTransform(SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-775141"></a>

## HdxFreeCameraSceneDelegate::GetCameraParamValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/freeCameraSceneDelegate.h, строка 64 · prototype

```
HDX_API VtValue HdxFreeCameraSceneDelegate::GetCameraParamValue(SdfPath const & id,TfToken const & key)
```

Реализация для этой записи пока не установлена.

<a id="sym-775142"></a>

## HdxFreeCameraSceneDelegate::_MarkDirty

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/freeCameraSceneDelegate.h, строка 69 · prototype

```
void HdxFreeCameraSceneDelegate::_MarkDirty(HdDirtyBits bits)
```

Комментарий исходника

```
Mark camera dirty in render index.
```

<a id="sym-775143"></a>

## HdxFullscreenShader::HdxFullscreenShader

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/fullscreenShader.h, строка 45 · prototype

```
HDX_API HdxFullscreenShader::HdxFullscreenShader(Hgi * hgi,const std::string & debugName)
```

Реализация для этой записи пока не установлена.

<a id="sym-775144"></a>

## HdxFullscreenShader::~HdxFullscreenShader

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/fullscreenShader.h, строка 49 · prototype

```
HDX_API HdxFullscreenShader::~HdxFullscreenShader()
```

Реализация для этой записи пока не установлена.

<a id="sym-775145"></a>

## HdxFullscreenShader::SetProgram

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/fullscreenShader.h, строка 63 · prototype

```
HDX_API void HdxFullscreenShader::SetProgram(const TfToken & glslfxPath,const TfToken & shaderName,HgiShaderFunctionDesc & fragDesc)
```

Реализация для этой записи пока не установлена.

<a id="sym-775146"></a>

## HdxFullscreenShader::SetProgram

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/fullscreenShader.h, строка 72 · prototype

```
HDX_API void HdxFullscreenShader::SetProgram(const HgiShaderFunctionDesc & fragDesc)
```

Реализация для этой записи пока не установлена.

<a id="sym-775147"></a>

## HdxFullscreenShader::BindBuffers

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/fullscreenShader.h, строка 83 · prototype

```
HDX_API void HdxFullscreenShader::BindBuffers(HgiBufferHandleVector const & buffers)
```

Реализация для этой записи пока не установлена.

<a id="sym-775148"></a>

## HdxFullscreenShader::BindTextures

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/fullscreenShader.h, строка 95 · prototype

```
HDX_API void HdxFullscreenShader::BindTextures(HgiTextureHandleVector const & textures,HgiSamplerHandleVector const & samplers=HgiSamplerHandleVector ())
```

Реализация для этой записи пока не установлена.

<a id="sym-775149"></a>

## HdxFullscreenShader::SetDepthState

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/fullscreenShader.h, строка 105 · prototype

```
HDX_API void HdxFullscreenShader::SetDepthState(HgiDepthStencilState const & state)
```

Реализация для этой записи пока не установлена.

<a id="sym-775150"></a>

## HdxFullscreenShader::SetBlendState

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/fullscreenShader.h, строка 111 · prototype

```
HDX_API void HdxFullscreenShader::SetBlendState(bool enableBlending,HgiBlendFactor srcColorBlendFactor,HgiBlendFactor dstColorBlendFactor,HgiBlendOp colorBlendOp,HgiBlendFactor srcAlphaBlendFactor,HgiBlendFactor dstAlphaBlendFactor,HgiBlendOp alphaBlendOp)
```

Реализация для этой записи пока не установлена.

<a id="sym-775151"></a>

## HdxFullscreenShader::SetClearState

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/fullscreenShader.h, строка 125 · prototype

```
HDX_API void HdxFullscreenShader::SetClearState(GfVec4f clearColor,GfVec4f clearDepth)
```

Реализация для этой записи пока не установлена.

<a id="sym-775152"></a>

## HdxFullscreenShader::SetShaderConstants

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/fullscreenShader.h, строка 133 · prototype

```
HDX_API void HdxFullscreenShader::SetShaderConstants(uint32_t byteSize,const void * data)
```

Реализация для этой записи пока не установлена.

<a id="sym-775153"></a>

## HdxFullscreenShader::Draw

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/fullscreenShader.h, строка 140 · prototype

```
HDX_API void HdxFullscreenShader::Draw(HgiTextureHandle const & colorDst,HgiTextureHandle const & depthDst)
```

Реализация для этой записи пока не установлена.

<a id="sym-775154"></a>

## HdxFullscreenShader::Draw

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/fullscreenShader.h, строка 144 · prototype

```
HDX_API void HdxFullscreenShader::Draw(HgiTextureHandle const & colorDst,HgiTextureHandle const & colorResolveDst,HgiTextureHandle const & depthDst,HgiTextureHandle const & depthResolveDst,GfVec4i const & viewport)
```

Реализация для этой записи пока не установлена.

<a id="sym-775155"></a>

## HdxFullscreenShader::HdxFullscreenShader

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/fullscreenShader.h, строка 151 · prototype

```
HdxFullscreenShader::HdxFullscreenShader()
```

Явное объявление · строки 151–151

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-775156"></a>

## HdxFullscreenShader::HdxFullscreenShader

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/fullscreenShader.h, строка 152 · prototype

```
HdxFullscreenShader::HdxFullscreenShader(const HdxFullscreenShader &)
```

Явное объявление · строки 152–152

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-775157"></a>

## HdxFullscreenShader::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/fullscreenShader.h, строка 153 · prototype

```
HdxFullscreenShader & HdxFullscreenShader::operator =(const HdxFullscreenShader &)
```

Явное объявление · строки 153–153

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-775158"></a>

## HdxFullscreenShader::_CreateBufferResources

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/fullscreenShader.h, строка 156 · prototype

```
void HdxFullscreenShader::_CreateBufferResources()
```

Комментарий исходника

```
Utility function to create buffer resources.
```

<a id="sym-775159"></a>

## HdxFullscreenShader::_SetResourceBindings

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/fullscreenShader.h, строка 159 · prototype

```
void HdxFullscreenShader::_SetResourceBindings()
```

Комментарий исходника

```
Utility to set resource bindings.
```

<a id="sym-775160"></a>

## HdxFullscreenShader::_SetVertexBufferDescriptor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/fullscreenShader.h, строка 162 · prototype

```
void HdxFullscreenShader::_SetVertexBufferDescriptor()
```

Комментарий исходника

```
Utility to create default vertex buffer descriptor.
```

<a id="sym-775161"></a>

## HdxFullscreenShader::_GetDefaultSampler

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/fullscreenShader.h, строка 165 · prototype

```
HgiSamplerHandle HdxFullscreenShader::_GetDefaultSampler()
```

Комментарий исходника

```
Utility to create and get the default texture sampler.
```

<a id="sym-775162"></a>

## HdxFullscreenShader::_SetDefaultProgram

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/fullscreenShader.h, строка 168 · prototype

```
void HdxFullscreenShader::_SetDefaultProgram(bool writeDepth)
```

Комментарий исходника

```
Utility to set the default program.
```

<a id="sym-775163"></a>

## HdxFullscreenShader::_Draw

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/fullscreenShader.h, строка 171 · prototype

```
void HdxFullscreenShader::_Draw(HgiTextureHandle const & colorDst,HgiTextureHandle const & colorResolveDst,HgiTextureHandle const & depthDst,HgiTextureHandle const & depthResolveDst,GfVec4i const & viewport)
```

Комментарий исходника

```
Internal draw method
```

<a id="sym-775164"></a>

## HdxFullscreenShader::_RecordDrawCmds

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/fullscreenShader.h, строка 178 · prototype

```
void HdxFullscreenShader::_RecordDrawCmds()
```

Реализация для этой записи пока не установлена.

<a id="sym-775165"></a>

## HdxFullscreenShader::_PrintCompileErrors

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/fullscreenShader.h, строка 181 · prototype

```
void HdxFullscreenShader::_PrintCompileErrors()
```

Комментарий исходника

```
Print shader compile errors.
```

<a id="sym-775166"></a>

## HdxHgiConversions::GetHgiFormat

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/hgiConversions.h, строка 26 · prototype

```
HDX_API HgiFormat HdxHgiConversions::GetHgiFormat(HdFormat hdFormat)
```

Реализация для этой записи пока не установлена.

<a id="sym-775167"></a>

## HdxHgiConversions::GetHdFormat

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/hgiConversions.h, строка 29 · prototype

```
HDX_API HdFormat HdxHgiConversions::GetHdFormat(HgiFormat hgiFormat)
```

Реализация для этой записи пока не установлена.

<a id="sym-775168"></a>

## HdxOitBufferAccessor::IsOitEnabled

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/oitBufferAccessor.h, строка 31 · prototype

```
bool HdxOitBufferAccessor::IsOitEnabled()
```

Реализация для этой записи пока не установлена.

<a id="sym-775169"></a>

## HdxOitBufferAccessor::HdxOitBufferAccessor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/oitBufferAccessor.h, строка 34 · prototype

```
HDX_API HdxOitBufferAccessor::HdxOitBufferAccessor(HdTaskContext * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-775170"></a>

## HdxOitBufferAccessor::RequestOitBuffers

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/oitBufferAccessor.h, строка 38 · prototype

```
HDX_API void HdxOitBufferAccessor::RequestOitBuffers()
```

Реализация для этой записи пока не установлена.

<a id="sym-775171"></a>

## HdxOitBufferAccessor::InitializeOitBuffersIfNecessary

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/oitBufferAccessor.h, строка 42 · prototype

```
HDX_API void HdxOitBufferAccessor::InitializeOitBuffersIfNecessary(Hgi * hgi)
```

Реализация для этой записи пока не установлена.

<a id="sym-775172"></a>

## HdxOitBufferAccessor::AddOitBufferBindings

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/oitBufferAccessor.h, строка 48 · prototype

```
HDX_API bool HdxOitBufferAccessor::AddOitBufferBindings(const HdStRenderPassShaderSharedPtr &)
```

Реализация для этой записи пока не установлена.

<a id="sym-775173"></a>

## HdxOitBufferAccessor::_GetBar

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/oitBufferAccessor.h, строка 51 · prototype

```
HdBufferArrayRangeSharedPtr const & HdxOitBufferAccessor::_GetBar(const TfToken &)
```

Реализация для этой записи пока не установлена.

<a id="sym-775174"></a>

## HdxOitRenderTask::HdxOitRenderTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/oitRenderTask.h, строка 30 · prototype

```
HDX_API HdxOitRenderTask::HdxOitRenderTask(HdSceneDelegate * delegate,SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-775175"></a>

## HdxOitRenderTask::~HdxOitRenderTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/oitRenderTask.h, строка 33 · prototype

```
HDX_API HdxOitRenderTask::~HdxOitRenderTask()
```

Реализация для этой записи пока не установлена.

<a id="sym-775176"></a>

## HdxOitRenderTask::Prepare

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/oitRenderTask.h, строка 37 · prototype

```
HDX_API void HdxOitRenderTask::Prepare(HdTaskContext * ctx,HdRenderIndex * renderIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-775177"></a>

## HdxOitRenderTask::Execute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/oitRenderTask.h, строка 42 · prototype

```
HDX_API void HdxOitRenderTask::Execute(HdTaskContext * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-775178"></a>

## HdxOitRenderTask::_Sync

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/oitRenderTask.h, строка 47 · prototype

```
HDX_API void HdxOitRenderTask::_Sync(HdSceneDelegate * delegate,HdTaskContext * ctx,HdDirtyBits * dirtyBits)
```

Реализация для этой записи пока не установлена.

<a id="sym-775179"></a>

## HdxOitRenderTask::HdxOitRenderTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/oitRenderTask.h, строка 52 · prototype

```
HdxOitRenderTask::HdxOitRenderTask()
```

Явное объявление · строки 52–52

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-775180"></a>

## HdxOitRenderTask::HdxOitRenderTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/oitRenderTask.h, строка 53 · prototype

```
HdxOitRenderTask::HdxOitRenderTask(const HdxOitRenderTask &)
```

Явное объявление · строки 53–53

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-775181"></a>

## HdxOitRenderTask::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/oitRenderTask.h, строка 54 · prototype

```
HdxOitRenderTask & HdxOitRenderTask::operator =(const HdxOitRenderTask &)
```

Явное объявление · строки 54–54

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-775182"></a>

## HdxOitResolveTaskParams::HdxOitResolveTaskParams

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/oitResolveTask.h, строка 33 · function

```
HdxOitResolveTaskParams::HdxOitResolveTaskParams()
```

AST · строки 33–36

```
34 Инициализирует — : useAovMultiSample(true) , resolveAovMultiSample(true)
36 Пустое тело функции.
```

<a id="sym-775183"></a>

## HdxOitResolveTask::IsOitEnabled

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/oitResolveTask.h, строка 57 · prototype

```
HDX_API bool HdxOitResolveTask::IsOitEnabled()
```

Реализация для этой записи пока не установлена.

<a id="sym-775184"></a>

## HdxOitResolveTask::HdxOitResolveTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/oitResolveTask.h, строка 60 · prototype

```
HDX_API HdxOitResolveTask::HdxOitResolveTask(HdSceneDelegate * delegate,SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-775185"></a>

## HdxOitResolveTask::~HdxOitResolveTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/oitResolveTask.h, строка 63 · prototype

```
HDX_API HdxOitResolveTask::~HdxOitResolveTask()
```

Реализация для этой записи пока не установлена.

<a id="sym-775186"></a>

## HdxOitResolveTask::Sync

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/oitResolveTask.h, строка 67 · prototype

```
HDX_API void HdxOitResolveTask::Sync(HdSceneDelegate * delegate,HdTaskContext * ctx,HdDirtyBits * dirtyBits)
```

Реализация для этой записи пока не установлена.

<a id="sym-775187"></a>

## HdxOitResolveTask::Prepare

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/oitResolveTask.h, строка 75 · prototype

```
HDX_API void HdxOitResolveTask::Prepare(HdTaskContext * ctx,HdRenderIndex * renderIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-775188"></a>

## HdxOitResolveTask::Execute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/oitResolveTask.h, строка 82 · prototype

```
HDX_API void HdxOitResolveTask::Execute(HdTaskContext * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-775189"></a>

## HdxOitResolveTask::HdxOitResolveTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/oitResolveTask.h, строка 85 · prototype

```
HdxOitResolveTask::HdxOitResolveTask()
```

Явное объявление · строки 85–85

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-775190"></a>

## HdxOitResolveTask::HdxOitResolveTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/oitResolveTask.h, строка 86 · prototype

```
HdxOitResolveTask::HdxOitResolveTask(const HdxOitResolveTask &)
```

Явное объявление · строки 86–86

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-775191"></a>

## HdxOitResolveTask::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/oitResolveTask.h, строка 87 · prototype

```
HdxOitResolveTask & HdxOitResolveTask::operator =(const HdxOitResolveTask &)
```

Явное объявление · строки 87–87

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-775192"></a>

## HdxOitResolveTask::_PrepareOitBuffers

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/oitResolveTask.h, строка 89 · prototype

```
void HdxOitResolveTask::_PrepareOitBuffers(HdTaskContext * ctx,HdRenderIndex * renderIndex,GfVec2i const & screenSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-775193"></a>

## HdxOitResolveTask::_ComputeScreenSize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/oitResolveTask.h, строка 94 · prototype

```
GfVec2i HdxOitResolveTask::_ComputeScreenSize(HdTaskContext * ctx,HdRenderIndex * renderIndex) const
```

Реализация для этой записи пока не установлена.

<a id="sym-775194"></a>

## HdxOitResolveTask::_GetAovBindings

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/oitResolveTask.h, строка 98 · prototype

```
const HdRenderPassAovBindingVector & HdxOitResolveTask::_GetAovBindings(HdTaskContext * ctx) const
```

Реализация для этой записи пока не установлена.

<a id="sym-775195"></a>

## HdxOitResolveTask::_UpdateCameraFraming

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/oitResolveTask.h, строка 101 · prototype

```
void HdxOitResolveTask::_UpdateCameraFraming(HdTaskContext * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-775196"></a>

## HdxOitResolveTask::_GetContextRenderPassState

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/oitResolveTask.h, строка 104 · prototype

```
HdRenderPassStateSharedPtr HdxOitResolveTask::_GetContextRenderPassState(HdTaskContext * ctx) const
```

Реализация для этой записи пока не установлена.

<a id="sym-775197"></a>

## operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/oitResolveTask.h, строка 120 · prototype

```
HDX_API bool operator ==(const HdxOitResolveTaskParams & lhs,const HdxOitResolveTaskParams & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-775198"></a>

## operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/oitResolveTask.h, строка 123 · prototype

```
HDX_API bool operator !=(const HdxOitResolveTaskParams & lhs,const HdxOitResolveTaskParams & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-775199"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/oitResolveTask.h, строка 126 · prototype

```
HDX_API std::ostream & operator <<(std::ostream & out,const HdxOitResolveTaskParams & pv)
```

Реализация для этой записи пока не установлена.

<a id="sym-775200"></a>

## HdxOitVolumeRenderTask::HdxOitVolumeRenderTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/oitVolumeRenderTask.h, строка 28 · prototype

```
HDX_API HdxOitVolumeRenderTask::HdxOitVolumeRenderTask(HdSceneDelegate * delegate,SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-775201"></a>

## HdxOitVolumeRenderTask::~HdxOitVolumeRenderTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/oitVolumeRenderTask.h, строка 31 · prototype

```
HDX_API HdxOitVolumeRenderTask::~HdxOitVolumeRenderTask()
```

Реализация для этой записи пока не установлена.

<a id="sym-775202"></a>

## HdxOitVolumeRenderTask::Prepare

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/oitVolumeRenderTask.h, строка 35 · prototype

```
HDX_API void HdxOitVolumeRenderTask::Prepare(HdTaskContext * ctx,HdRenderIndex * renderIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-775203"></a>

## HdxOitVolumeRenderTask::Execute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/oitVolumeRenderTask.h, строка 40 · prototype

```
HDX_API void HdxOitVolumeRenderTask::Execute(HdTaskContext * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-775204"></a>

## HdxOitVolumeRenderTask::_Sync

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/oitVolumeRenderTask.h, строка 45 · prototype

```
HDX_API void HdxOitVolumeRenderTask::_Sync(HdSceneDelegate * delegate,HdTaskContext * ctx,HdDirtyBits * dirtyBits)
```

Реализация для этой записи пока не установлена.

<a id="sym-775205"></a>

## HdxOitVolumeRenderTask::HdxOitVolumeRenderTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/oitVolumeRenderTask.h, строка 50 · prototype

```
HdxOitVolumeRenderTask::HdxOitVolumeRenderTask()
```

Явное объявление · строки 50–50

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-775206"></a>

## HdxOitVolumeRenderTask::HdxOitVolumeRenderTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/oitVolumeRenderTask.h, строка 51 · prototype

```
HdxOitVolumeRenderTask::HdxOitVolumeRenderTask(const HdxOitVolumeRenderTask &)
```

Явное объявление · строки 51–51

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-775207"></a>

## HdxOitVolumeRenderTask::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/oitVolumeRenderTask.h, строка 52 · prototype

```
HdxOitVolumeRenderTask & HdxOitVolumeRenderTask::operator =(const HdxOitVolumeRenderTask &)
```

Явное объявление · строки 52–52

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-775208"></a>

## HdxPackageFullscreenShader

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/package.h, строка 17 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TfToken HdxPackageFullscreenShader()
```

Реализация для этой записи пока не установлена.

<a id="sym-775209"></a>

## HdxPackageRenderPassColorShader

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/package.h, строка 18 · prototype

```
TfToken HdxPackageRenderPassColorShader()
```

Реализация для этой записи пока не установлена.

<a id="sym-775210"></a>

## HdxPackageRenderPassColorAndSelectionShader

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/package.h, строка 19 · prototype

```
TfToken HdxPackageRenderPassColorAndSelectionShader()
```

Реализация для этой записи пока не установлена.

<a id="sym-775211"></a>

## HdxPackageRenderPassColorWithOccludedSelectionShader

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/package.h, строка 20 · prototype

```
TfToken HdxPackageRenderPassColorWithOccludedSelectionShader()
```

Реализация для этой записи пока не установлена.

<a id="sym-775212"></a>

## HdxPackageRenderPassPickingShader

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/package.h, строка 21 · prototype

```
TfToken HdxPackageRenderPassPickingShader()
```

Реализация для этой записи пока не установлена.

<a id="sym-775213"></a>

## HdxPackageRenderPassShadowShader

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/package.h, строка 22 · prototype

```
TfToken HdxPackageRenderPassShadowShader()
```

Реализация для этой записи пока не установлена.

<a id="sym-775214"></a>

## HdxPackageColorChannelShader

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/package.h, строка 23 · prototype

```
TfToken HdxPackageColorChannelShader()
```

Реализация для этой записи пока не установлена.

<a id="sym-775215"></a>

## HdxPackageColorCorrectionShader

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/package.h, строка 24 · prototype

```
TfToken HdxPackageColorCorrectionShader()
```

Реализация для этой записи пока не установлена.

<a id="sym-775216"></a>

## HdxPackageVisualizeAovShader

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/package.h, строка 25 · prototype

```
TfToken HdxPackageVisualizeAovShader()
```

Реализация для этой записи пока не установлена.

<a id="sym-775217"></a>

## HdxPackageRenderPassOitShader

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/package.h, строка 26 · prototype

```
TfToken HdxPackageRenderPassOitShader()
```

Реализация для этой записи пока не установлена.

<a id="sym-775218"></a>

## HdxPackageRenderPassOitOpaqueShader

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/package.h, строка 27 · prototype

```
TfToken HdxPackageRenderPassOitOpaqueShader()
```

Реализация для этой записи пока не установлена.

<a id="sym-775219"></a>

## HdxPackageRenderPassOitVolumeShader

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/package.h, строка 28 · prototype

```
TfToken HdxPackageRenderPassOitVolumeShader()
```

Реализация для этой записи пока не установлена.

<a id="sym-775220"></a>

## HdxPackageOitResolveImageShader

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/package.h, строка 29 · prototype

```
TfToken HdxPackageOitResolveImageShader()
```

Реализация для этой записи пока не установлена.

<a id="sym-775221"></a>

## HdxPackageOutlineShader

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/package.h, строка 30 · prototype

```
TfToken HdxPackageOutlineShader()
```

Реализация для этой записи пока не установлена.

<a id="sym-775222"></a>

## HdxPackageSkydomeShader

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/package.h, строка 31 · prototype

```
TfToken HdxPackageSkydomeShader()
```

Реализация для этой записи пока не установлена.

<a id="sym-775223"></a>

## HdxPackageBoundingBoxShader

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/package.h, строка 32 · prototype

```
TfToken HdxPackageBoundingBoxShader()
```

Реализация для этой записи пока не установлена.

<a id="sym-775224"></a>

## HdxPackageDefaultDomeLightTexture

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/package.h, строка 34 · prototype

```
TfToken HdxPackageDefaultDomeLightTexture()
```

Реализация для этой записи пока не установлена.

<a id="sym-775225"></a>

## HdxPickFromRenderBufferTaskParams::HdxPickFromRenderBufferTaskParams

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/pickFromRenderBufferTask.h, строка 24 · function

```
HdxPickFromRenderBufferTaskParams::HdxPickFromRenderBufferTaskParams()
```

AST · строки 24–32

```
25 Инициализирует — : primIdBufferPath() , instanceIdBufferPath() , elementIdBufferPath() , normalBufferPath() , depthBufferPath() , cameraId() , viewport()
32 Пустое тело функции.
```

<a id="sym-775226"></a>

## HdxPickFromRenderBufferTask::HdxPickFromRenderBufferTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/pickFromRenderBufferTask.h, строка 67 · prototype

```
HDX_API HdxPickFromRenderBufferTask::HdxPickFromRenderBufferTask(HdSceneDelegate * delegate,SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-775227"></a>

## HdxPickFromRenderBufferTask::~HdxPickFromRenderBufferTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/pickFromRenderBufferTask.h, строка 70 · prototype

```
HDX_API HdxPickFromRenderBufferTask::~HdxPickFromRenderBufferTask()
```

Реализация для этой записи пока не установлена.

<a id="sym-775228"></a>

## HdxPickFromRenderBufferTask::IsConverged

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/pickFromRenderBufferTask.h, строка 73 · prototype

```
bool HdxPickFromRenderBufferTask::IsConverged() const
```

Комментарий исходника

```
Hooks for progressive rendering.
```

<a id="sym-775229"></a>

## HdxPickFromRenderBufferTask::Prepare

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/pickFromRenderBufferTask.h, строка 77 · prototype

```
HDX_API void HdxPickFromRenderBufferTask::Prepare(HdTaskContext * ctx,HdRenderIndex * renderIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-775230"></a>

## HdxPickFromRenderBufferTask::Execute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/pickFromRenderBufferTask.h, строка 82 · prototype

```
HDX_API void HdxPickFromRenderBufferTask::Execute(HdTaskContext * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-775231"></a>

## HdxPickFromRenderBufferTask::_Sync

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/pickFromRenderBufferTask.h, строка 87 · prototype

```
HDX_API void HdxPickFromRenderBufferTask::_Sync(HdSceneDelegate * delegate,HdTaskContext * ctx,HdDirtyBits * dirtyBits)
```

Реализация для этой записи пока не установлена.

<a id="sym-775232"></a>

## HdxPickFromRenderBufferTask::_ComputeProjectionMatrix

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/pickFromRenderBufferTask.h, строка 92 · prototype

```
GfMatrix4d HdxPickFromRenderBufferTask::_ComputeProjectionMatrix() const
```

Реализация для этой записи пока не установлена.

<a id="sym-775233"></a>

## HdxPickFromRenderBufferTask::HdxPickFromRenderBufferTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/pickFromRenderBufferTask.h, строка 109 · prototype

```
HdxPickFromRenderBufferTask::HdxPickFromRenderBufferTask()
```

Явное объявление · строки 109–109

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-775234"></a>

## HdxPickFromRenderBufferTask::HdxPickFromRenderBufferTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/pickFromRenderBufferTask.h, строка 110 · prototype

```
HdxPickFromRenderBufferTask::HdxPickFromRenderBufferTask(const HdxPickFromRenderBufferTask &)
```

Явное объявление · строки 110–110

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-775235"></a>

## HdxPickFromRenderBufferTask::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/pickFromRenderBufferTask.h, строка 111 · prototype

```
HdxPickFromRenderBufferTask & HdxPickFromRenderBufferTask::operator =(const HdxPickFromRenderBufferTask &)
```

Явное объявление · строки 111–111

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-775236"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/pickFromRenderBufferTask.h, строка 117 · prototype

```
HDX_API std::ostream & operator <<(std::ostream & out,const HdxPickFromRenderBufferTaskParams & pv)
```

Реализация для этой записи пока не установлена.

<a id="sym-775237"></a>

## operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/pickFromRenderBufferTask.h, строка 119 · prototype

```
HDX_API bool operator ==(const HdxPickFromRenderBufferTaskParams & lhs,const HdxPickFromRenderBufferTaskParams & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-775238"></a>

## operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/pickFromRenderBufferTask.h, строка 122 · prototype

```
HDX_API bool operator !=(const HdxPickFromRenderBufferTaskParams & lhs,const HdxPickFromRenderBufferTaskParams & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-775239"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/pickTask.h, строка 54 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_PUBLIC_TOKENS(HdxPickTokens,HDX_API,HDX_PICK_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-775240"></a>

## HdxPickTaskParams::HdxPickTaskParams

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/pickTask.h, строка 67 · function

```
HdxPickTaskParams::HdxPickTaskParams()
```

AST · строки 67–69

```
68 Инициализирует — : cullStyle(HdCullStyleNothing)
69 Пустое тело функции.
```

<a id="sym-775241"></a>

## HdxPickHit::IsValid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/pickTask.h, строка 103 · function

```
bool HdxPickHit::IsValid() const
```

AST · строки 103–105

```
104 Возвращает !objectId.IsEmpty()
```

<a id="sym-775242"></a>

## HdxPickHit::GetHash

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/pickTask.h, строка 108 · prototype

```
HDX_API size_t HdxPickHit::GetHash() const
```

Реализация для этой записи пока не установлена.

<a id="sym-775243"></a>

## HdxPrimOriginInfo::FromPickHit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/pickTask.h, строка 170 · prototype

```
HDX_API HdxPrimOriginInfo HdxPrimOriginInfo::FromPickHit(HdSceneIndexBaseRefPtr const & terminalSceneIndex,const HdxPickHit & hit)
```

Реализация для этой записи пока не установлена.

<a id="sym-775244"></a>

## HdxPrimOriginInfo::FromPickHit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/pickTask.h, строка 179 · prototype

```
HDX_API HdxPrimOriginInfo HdxPrimOriginInfo::FromPickHit(HdRenderIndex * renderIndex,const HdxPickHit & hit)
```

Реализация для этой записи пока не установлена.

<a id="sym-775245"></a>

## HdxPrimOriginInfo::FromPickHits

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/pickTask.h, строка 187 · prototype

```
HDX_API std::vector<HdxPrimOriginInfo> HdxPrimOriginInfo::FromPickHits(HdSceneIndexBaseRefPtr const & terminalSceneIndex,const std::vector<HdxPickHit> & hits)
```

Реализация для этой записи пока не установлена.

<a id="sym-775246"></a>

## HdxPrimOriginInfo::FromPickHits

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/pickTask.h, строка 198 · prototype

```
HDX_API std::vector<HdxPrimOriginInfo> HdxPrimOriginInfo::FromPickHits(HdRenderIndex * renderIndex,const std::vector<HdxPickHit> & hits)
```

Реализация для этой записи пока не установлена.

<a id="sym-775247"></a>

## HdxPrimOriginInfo::GetFullPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/pickTask.h, строка 208 · prototype

```
HDX_API SdfPath HdxPrimOriginInfo::GetFullPath(const TfToken & nameInPrimOrigin=HdPrimOriginSchemaTokens->scenePath) const
```

Реализация для этой записи пока не установлена.

<a id="sym-775248"></a>

## HdxPrimOriginInfo::ComputeInstancerContext

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/pickTask.h, строка 219 · prototype

```
HDX_API HdInstancerContext HdxPrimOriginInfo::ComputeInstancerContext(const TfToken & nameInPrimOrigin=HdPrimOriginSchemaTokens->scenePath) const
```

Реализация для этой записи пока не установлена.

<a id="sym-775249"></a>

## HdxPickTaskContextParams::HdxPickTaskContextParams

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/pickTask.h, строка 267 · function

```
HdxPickTaskContextParams::HdxPickTaskContextParams()
```

AST · строки 267–280

```
268 Инициализирует — : resolution(128, 128) , maxNumDeepEntries(32000) , pickTarget(HdxPickTokens->pickPrimsAndInstances) , resolveMode(HdxPickTokens->resolveNearestToCamera) , doUnpickablesOcclude(false) , viewMatrix(1) , projectionMatrix(1) , clipPlanes() , depthMaskCallback(nullptr) , collection() , alphaThreshold(0.0001f) , outHits(nullptr)
280 Пустое тело функции.
```

<a id="sym-775250"></a>

## HdxPickTask::HdxPickTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/pickTask.h, строка 314 · prototype

```
HDX_API HdxPickTask::HdxPickTask(HdSceneDelegate * delegate,SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-775251"></a>

## HdxPickTask::~HdxPickTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/pickTask.h, строка 317 · prototype

```
HDX_API HdxPickTask::~HdxPickTask()
```

Реализация для этой записи пока не установлена.

<a id="sym-775252"></a>

## HdxPickTask::Sync

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/pickTask.h, строка 321 · prototype

```
HDX_API void HdxPickTask::Sync(HdSceneDelegate * delegate,HdTaskContext * ctx,HdDirtyBits * dirtyBits)
```

Реализация для этой записи пока не установлена.

<a id="sym-775253"></a>

## HdxPickTask::Prepare

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/pickTask.h, строка 327 · prototype

```
HDX_API void HdxPickTask::Prepare(HdTaskContext * ctx,HdRenderIndex * renderIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-775254"></a>

## HdxPickTask::Execute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/pickTask.h, строка 332 · prototype

```
HDX_API void HdxPickTask::Execute(HdTaskContext * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-775255"></a>

## HdxPickTask::GetRenderTags

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/pickTask.h, строка 335 · prototype

```
HDX_API const TfTokenVector & HdxPickTask::GetRenderTags() const
```

Реализация для этой записи пока не установлена.

<a id="sym-775256"></a>

## HdxPickTask::DecodeIDRenderColor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/pickTask.h, строка 338 · function

```
int HdxPickTask::DecodeIDRenderColor(unsigned char const idColor[4])
```

AST · строки 338–343

```
339 Возвращает (int32_t(idColor[0] & 0xff) << 0) | (int32_t(idColor[1] & 0xff) << 8) | (int32_t(idColor[2] & 0xff) << 16) | (int32_t(idColor[3] & 0xff) << 24)
```

<a id="sym-775257"></a>

## HdxPickTask::_InitIfNeeded

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/pickTask.h, строка 355 · prototype

```
void HdxPickTask::_InitIfNeeded()
```

Реализация для этой записи пока не установлена.

<a id="sym-775258"></a>

## HdxPickTask::_CreateAovBindings

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/pickTask.h, строка 356 · prototype

```
void HdxPickTask::_CreateAovBindings()
```

Реализация для этой записи пока не установлена.

<a id="sym-775259"></a>

## HdxPickTask::_CleanupAovBindings

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/pickTask.h, строка 357 · prototype

```
void HdxPickTask::_CleanupAovBindings()
```

Реализация для этой записи пока не установлена.

<a id="sym-775260"></a>

## HdxPickTask::_ResizeOrCreateBufferForAOV

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/pickTask.h, строка 358 · prototype

```
void HdxPickTask::_ResizeOrCreateBufferForAOV(const HdRenderPassAovBinding & aovBinding)
```

Реализация для этой записи пока не установлена.

<a id="sym-775261"></a>

## HdxPickTask::_ConditionStencilWithGLCallback

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/pickTask.h, строка 361 · prototype

```
void HdxPickTask::_ConditionStencilWithGLCallback(HdxPickTaskContextParams::DepthMaskCallback maskCallback,HdRenderBuffer const * depthStencilBuffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-775262"></a>

## HdxPickTask::_UseOcclusionPass

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/pickTask.h, строка 365 · prototype

```
bool HdxPickTask::_UseOcclusionPass() const
```

Реализация для этой записи пока не установлена.

<a id="sym-775263"></a>

## HdxPickTask::_UseOverlayPass

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/pickTask.h, строка 366 · prototype

```
bool HdxPickTask::_UseOverlayPass() const
```

Реализация для этой записи пока не установлена.

<a id="sym-775264"></a>

## HdxPickTask::_UpdateUseOverlayPass

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/pickTask.h, строка 367 · prototype

```
void HdxPickTask::_UpdateUseOverlayPass()
```

Реализация для этой записи пока не установлена.

<a id="sym-775265"></a>

## HdxPickTask::_ClearPickBuffer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/pickTask.h, строка 369 · prototype

```
void HdxPickTask::_ClearPickBuffer()
```

Реализация для этой записи пока не установлена.

<a id="sym-775266"></a>

## HdxPickTask::_ResolveDeep

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/pickTask.h, строка 370 · prototype

```
void HdxPickTask::_ResolveDeep()
```

Реализация для этой записи пока не установлена.

<a id="sym-775267"></a>

## HdxPickTask::_ReadAovBuffer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/pickTask.h, строка 374 · prototype

```
HdStTextureUtils::AlignedBuffer<T> HdxPickTask::_ReadAovBuffer(TfToken const & aovName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-775268"></a>

## HdxPickTask::_FindAovBuffer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/pickTask.h, строка 376 · prototype

```
HdRenderBuffer const * HdxPickTask::_FindAovBuffer(TfToken const & aovName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-775269"></a>

## HdxPickTask::HdxPickTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/pickTask.h, строка 403 · prototype

```
HdxPickTask::HdxPickTask()
```

Явное объявление · строки 403–403

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-775270"></a>

## HdxPickTask::HdxPickTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/pickTask.h, строка 404 · prototype

```
HdxPickTask::HdxPickTask(const HdxPickTask &)
```

Явное объявление · строки 404–404

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-775271"></a>

## HdxPickTask::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/pickTask.h, строка 405 · prototype

```
HdxPickTask & HdxPickTask::operator =(const HdxPickTask &)
```

Явное объявление · строки 405–405

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-775272"></a>

## HdxPickResult::HdxPickResult

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/pickTask.h, строка 430 · prototype

```
HDX_API HdxPickResult::HdxPickResult(int const * primIds,int const * instanceIds,int const * elementIds,int const * edgeIds,int const * pointIds,int const * neyes,float const * depths,HdRenderIndex const * index,TfToken const & pickTarget,GfMatrix4d const & viewMatrix,GfMatrix4d const & projectionMatrix,GfVec2f const & depthRange,GfVec2i const & bufferSize,GfVec4i const & subRect)
```

Реализация для этой записи пока не установлена.

<a id="sym-775273"></a>

## HdxPickResult::~HdxPickResult

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/pickTask.h, строка 446 · prototype

```
HDX_API HdxPickResult::~HdxPickResult()
```

Реализация для этой записи пока не установлена.

<a id="sym-775274"></a>

## HdxPickResult::HdxPickResult

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/pickTask.h, строка 449 · prototype

```
HDX_API HdxPickResult::HdxPickResult(HdxPickResult &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-775275"></a>

## HdxPickResult::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/pickTask.h, строка 451 · prototype

```
HDX_API HdxPickResult & HdxPickResult::operator =(HdxPickResult &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-775276"></a>

## HdxPickResult::IsValid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/pickTask.h, строка 455 · prototype

```
HDX_API bool HdxPickResult::IsValid() const
```

Реализация для этой записи пока не установлена.

<a id="sym-775277"></a>

## HdxPickResult::ResolveNearestToCamera

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/pickTask.h, строка 461 · prototype

```
HDX_API void HdxPickResult::ResolveNearestToCamera(HdxPickHitVector * allHits) const
```

Реализация для этой записи пока не установлена.

<a id="sym-775278"></a>

## HdxPickResult::ResolveNearestToCenter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/pickTask.h, строка 467 · prototype

```
HDX_API void HdxPickResult::ResolveNearestToCenter(HdxPickHitVector * allHits) const
```

Реализация для этой записи пока не установлена.

<a id="sym-775279"></a>

## HdxPickResult::ResolveAll

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/pickTask.h, строка 472 · prototype

```
HDX_API void HdxPickResult::ResolveAll(HdxPickHitVector * allHits) const
```

Реализация для этой записи пока не установлена.

<a id="sym-775280"></a>

## HdxPickResult::ResolveUnique

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/pickTask.h, строка 477 · prototype

```
HDX_API void HdxPickResult::ResolveUnique(HdxPickHitVector * allHits) const
```

Реализация для этой записи пока не установлена.

<a id="sym-775281"></a>

## HdxPickResult::_ResolveHit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/pickTask.h, строка 480 · prototype

```
bool HdxPickResult::_ResolveHit(int index,int x,int y,float z,HdxPickHit * hit) const
```

Реализация для этой записи пока не установлена.

<a id="sym-775282"></a>

## HdxPickResult::_GetHash

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/pickTask.h, строка 482 · prototype

```
size_t HdxPickResult::_GetHash(int index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-775283"></a>

## HdxPickResult::_IsValidHit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/pickTask.h, строка 483 · prototype

```
bool HdxPickResult::_IsValidHit(int index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-775284"></a>

## HdxPickResult::_GetPrimId

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/pickTask.h, строка 487 · function

```
int HdxPickResult::_GetPrimId(int index) const
```

AST · строки 487–489

```
488 Возвращает _primIds ? _primIds[index] : -1
```

<a id="sym-775285"></a>

## HdxPickResult::_GetInstanceId

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/pickTask.h, строка 490 · function

```
int HdxPickResult::_GetInstanceId(int index) const
```

AST · строки 490–492

```
491 Возвращает _instanceIds ? _instanceIds[index] : -1
```

<a id="sym-775286"></a>

## HdxPickResult::_GetElementId

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/pickTask.h, строка 493 · function

```
int HdxPickResult::_GetElementId(int index) const
```

AST · строки 493–495

```
494 Возвращает _elementIds ? _elementIds[index] : -1
```

<a id="sym-775287"></a>

## HdxPickResult::_GetEdgeId

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/pickTask.h, строка 496 · function

```
int HdxPickResult::_GetEdgeId(int index) const
```

AST · строки 496–498

```
497 Возвращает _edgeIds ? _edgeIds[index] : -1
```

<a id="sym-775288"></a>

## HdxPickResult::_GetPointId

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/pickTask.h, строка 499 · function

```
int HdxPickResult::_GetPointId(int index) const
```

AST · строки 499–501

```
500 Возвращает _pointIds ? _pointIds[index] : -1
```

<a id="sym-775289"></a>

## HdxPickResult::_GetNormal

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/pickTask.h, строка 506 · prototype

```
GfVec3f HdxPickResult::_GetNormal(int index) const
```

Комментарий исходника

```
Provide an accessor for the normal buffer.  If the normal buffer is
provided, this function will unpack the normal.  The fallback is
GfVec3f(0.0f).
```

<a id="sym-775290"></a>

## operator <

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/pickTask.h, строка 526 · prototype

```
HDX_API bool operator <(HdxPickHit const & lhs,HdxPickHit const & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-775291"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/pickTask.h, строка 530 · prototype

```
HDX_API std::ostream & operator <<(std::ostream & out,const HdxPickHit & h)
```

Реализация для этой записи пока не установлена.

<a id="sym-775292"></a>

## operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/pickTask.h, строка 532 · prototype

```
HDX_API bool operator ==(const HdxPickHit & lhs,const HdxPickHit & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-775293"></a>

## operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/pickTask.h, строка 535 · prototype

```
HDX_API bool operator !=(const HdxPickHit & lhs,const HdxPickHit & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-775294"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/pickTask.h, строка 539 · prototype

```
HDX_API std::ostream & operator <<(std::ostream & out,const HdxPickTaskParams & pv)
```

Реализация для этой записи пока не установлена.

<a id="sym-775295"></a>

## operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/pickTask.h, строка 541 · prototype

```
HDX_API bool operator ==(const HdxPickTaskParams & lhs,const HdxPickTaskParams & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-775296"></a>

## operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/pickTask.h, строка 544 · prototype

```
HDX_API bool operator !=(const HdxPickTaskParams & lhs,const HdxPickTaskParams & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-775297"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/pickTask.h, строка 548 · prototype

```
HDX_API std::ostream & operator <<(std::ostream & out,const HdxPickTaskContextParams & pv)
```

Реализация для этой записи пока не установлена.

<a id="sym-775298"></a>

## operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/pickTask.h, строка 550 · prototype

```
HDX_API bool operator ==(const HdxPickTaskContextParams & lhs,const HdxPickTaskContextParams & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-775299"></a>

## operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/pickTask.h, строка 553 · prototype

```
HDX_API bool operator !=(const HdxPickTaskContextParams & lhs,const HdxPickTaskContextParams & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-775300"></a>

## HdxPresentTaskParams::HdxPresentTaskParams

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/presentTask.h, строка 25 · function

```
HdxPresentTaskParams::HdxPresentTaskParams()
```

AST · строки 25–29

```
26 Инициализирует — : dstApi(HgiTokens->OpenGL) , dstRegion(0) , enabled(true)
29 Пустое тело функции.
```

<a id="sym-775301"></a>

## HdxPresentTask::IsFormatSupported

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/presentTask.h, строка 70 · prototype

```
HDX_API bool HdxPresentTask::IsFormatSupported(HgiFormat aovFormat)
```

Реализация для этой записи пока не установлена.

<a id="sym-775302"></a>

## HdxPresentTask::HdxPresentTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/presentTask.h, строка 73 · prototype

```
HDX_API HdxPresentTask::HdxPresentTask(HdSceneDelegate * delegate,SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-775303"></a>

## HdxPresentTask::~HdxPresentTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/presentTask.h, строка 76 · prototype

```
HDX_API HdxPresentTask::~HdxPresentTask()
```

Реализация для этой записи пока не установлена.

<a id="sym-775304"></a>

## HdxPresentTask::Prepare

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/presentTask.h, строка 79 · prototype

```
HDX_API void HdxPresentTask::Prepare(HdTaskContext * ctx,HdRenderIndex * renderIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-775305"></a>

## HdxPresentTask::Execute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/presentTask.h, строка 83 · prototype

```
HDX_API void HdxPresentTask::Execute(HdTaskContext * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-775306"></a>

## HdxPresentTask::_Sync

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/presentTask.h, строка 87 · prototype

```
HDX_API void HdxPresentTask::_Sync(HdSceneDelegate * delegate,HdTaskContext * ctx,HdDirtyBits * dirtyBits)
```

Реализация для этой записи пока не установлена.

<a id="sym-775307"></a>

## HdxPresentTask::HdxPresentTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/presentTask.h, строка 95 · prototype

```
HdxPresentTask::HdxPresentTask()
```

Явное объявление · строки 95–95

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-775308"></a>

## HdxPresentTask::HdxPresentTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/presentTask.h, строка 96 · prototype

```
HdxPresentTask::HdxPresentTask(const HdxPresentTask &)
```

Явное объявление · строки 96–96

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-775309"></a>

## HdxPresentTask::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/presentTask.h, строка 97 · prototype

```
HdxPresentTask & HdxPresentTask::operator =(const HdxPresentTask &)
```

Явное объявление · строки 97–97

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-775310"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/presentTask.h, строка 104 · prototype

```
HDX_API std::ostream & operator <<(std::ostream & out,const HdxPresentTaskParams & pv)
```

Реализация для этой записи пока не установлена.

<a id="sym-775311"></a>

## operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/presentTask.h, строка 106 · prototype

```
HDX_API bool operator ==(const HdxPresentTaskParams & lhs,const HdxPresentTaskParams & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-775312"></a>

## operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/presentTask.h, строка 109 · prototype

```
HDX_API bool operator !=(const HdxPresentTaskParams & lhs,const HdxPresentTaskParams & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-775313"></a>

## HdxRenderSetupTask::HdxRenderSetupTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/renderSetupTask.h, строка 58 · prototype

```
HDX_API HdxRenderSetupTask::HdxRenderSetupTask(HdSceneDelegate * delegate,SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-775314"></a>

## HdxRenderSetupTask::~HdxRenderSetupTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/renderSetupTask.h, строка 61 · prototype

```
HDX_API HdxRenderSetupTask::~HdxRenderSetupTask()
```

Реализация для этой записи пока не установлена.

<a id="sym-775315"></a>

## HdxRenderSetupTask::SyncParams

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/renderSetupTask.h, строка 66 · prototype

```
HDX_API void HdxRenderSetupTask::SyncParams(HdSceneDelegate * delegate,HdxRenderTaskParams const & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-775316"></a>

## HdxRenderSetupTask::PrepareCamera

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/renderSetupTask.h, строка 69 · prototype

```
HDX_API void HdxRenderSetupTask::PrepareCamera(HdRenderIndex * renderIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-775317"></a>

## HdxRenderSetupTask::GetRenderPassState

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/renderSetupTask.h, строка 71 · function

```
HdRenderPassStateSharedPtr const & HdxRenderSetupTask::GetRenderPassState() const
```

Границы Ctags · строки 71–73

```
72 Возвращает _renderPassState
```

<a id="sym-775318"></a>

## HdxRenderSetupTask::Sync

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/renderSetupTask.h, строка 77 · prototype

```
HDX_API void HdxRenderSetupTask::Sync(HdSceneDelegate * delegate,HdTaskContext * ctx,HdDirtyBits * dirtyBits)
```

Реализация для этой записи пока не установлена.

<a id="sym-775319"></a>

## HdxRenderSetupTask::Prepare

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/renderSetupTask.h, строка 83 · prototype

```
HDX_API void HdxRenderSetupTask::Prepare(HdTaskContext * ctx,HdRenderIndex * renderIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-775320"></a>

## HdxRenderSetupTask::Execute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/renderSetupTask.h, строка 88 · prototype

```
HDX_API void HdxRenderSetupTask::Execute(HdTaskContext * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-775321"></a>

## HdxRenderSetupTask::_SetRenderpassShadersForStorm

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/renderSetupTask.h, строка 102 · prototype

```
void HdxRenderSetupTask::_SetRenderpassShadersForStorm(HdStRenderPassState * renderPassState,HdResourceRegistrySharedPtr const & resourceRegistry)
```

Реализация для этой записи пока не установлена.

<a id="sym-775322"></a>

## HdxRenderSetupTask::_GetRenderPassState

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/renderSetupTask.h, строка 106 · prototype

```
HdRenderPassStateSharedPtr & HdxRenderSetupTask::_GetRenderPassState(HdRenderIndex * renderIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-775323"></a>

## HdxRenderSetupTask::_PrepareAovBindings

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/renderSetupTask.h, строка 108 · prototype

```
void HdxRenderSetupTask::_PrepareAovBindings(HdTaskContext * ctx,HdRenderIndex * renderIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-775324"></a>

## HdxRenderSetupTask::HdxRenderSetupTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/renderSetupTask.h, строка 111 · prototype

```
HdxRenderSetupTask::HdxRenderSetupTask()
```

Явное объявление · строки 111–111

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-775325"></a>

## HdxRenderSetupTask::HdxRenderSetupTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/renderSetupTask.h, строка 112 · prototype

```
HdxRenderSetupTask::HdxRenderSetupTask(const HdxRenderSetupTask &)
```

Явное объявление · строки 112–112

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-775326"></a>

## HdxRenderSetupTask::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/renderSetupTask.h, строка 113 · prototype

```
HdxRenderSetupTask & HdxRenderSetupTask::operator =(const HdxRenderSetupTask &)
```

Явное объявление · строки 113–113

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-775327"></a>

## HdxRenderTaskParams::HdxRenderTaskParams

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/renderSetupTask.h, строка 122 · function

```
HdxRenderTaskParams::HdxRenderTaskParams()
```

AST · строки 122–164

```
124 Инициализирует — : overrideColor(0.0) , wireframeColor(0.0) , pointColor(GfVec4f(0,0,0,1)) , pointSize(3.0) , enableLighting(false) , alphaThreshold(0.0) , enableSceneLights(true) , enableClipping(true) // Selection/Masking params , maskColor(1.0f, 0.0f, 0.0f, 1.0f) , indicatorColor(0.0f, 1.0f, 0.0f, 1.0f) , pointSelectedSize(3.0) // Storm render pipeline state , depthBiasUseDefault(true) , depthBiasEnable(false) , depthBiasConstantFactor(0.0f) , depthBiasSlopeFactor(1.0f) , depthFunc(HdCmpFuncLEqual) , depthMaskEnable(true) , stencilFunc(HdCmpFuncAlways) , stencilRef(0) , stencilMask(~0) , stencilFailOp(HdStencilOpKeep) , stencilZFailOp(HdStencilOpKeep) , stencilZPassOp(HdStencilOpKeep) , stencilEnable(false) , blendColorOp(HdBlendOpAdd) , blendColorSrcFactor(HdBlendFactorOne) , blendColorDstFactor(HdBlendFactorZero) , blendAlphaOp(HdBlendOpAdd) , blendAlphaSrcFactor(HdBlendFactorOne) , blendAlphaDstFactor(HdBlendFactorZero) , blendConstantColor(0.0f, 0.0f, 0.0f, 0.0f) , blendEnable(false) , enableAlphaToCoverage(true) , useAovMultiSample(true) , resolveAovMultiSample(true) // Camera framing and viewer state , viewport(0.0) , cullStyle(HdCullStyleBackUnlessDoubleSided)
164 Пустое тело функции.
```

<a id="sym-775328"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/renderSetupTask.h, строка 247 · prototype

```
HDX_API std::ostream & operator <<(std::ostream & out,const HdxRenderTaskParams & pv)
```

Реализация для этой записи пока не установлена.

<a id="sym-775329"></a>

## operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/renderSetupTask.h, строка 249 · prototype

```
HDX_API bool operator ==(const HdxRenderTaskParams & lhs,const HdxRenderTaskParams & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-775330"></a>

## operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/renderSetupTask.h, строка 251 · prototype

```
HDX_API bool operator !=(const HdxRenderTaskParams & lhs,const HdxRenderTaskParams & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-775331"></a>

## HdxRenderTask::HdxRenderTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/renderTask.h, строка 54 · prototype

```
HDX_API HdxRenderTask::HdxRenderTask(HdSceneDelegate * delegate,SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-775332"></a>

## HdxRenderTask::~HdxRenderTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/renderTask.h, строка 57 · prototype

```
HDX_API HdxRenderTask::~HdxRenderTask()
```

Реализация для этой записи пока не установлена.

<a id="sym-775333"></a>

## HdxRenderTask::IsConverged

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/renderTask.h, строка 61 · prototype

```
HDX_API bool HdxRenderTask::IsConverged() const
```

Реализация для этой записи пока не установлена.

<a id="sym-775334"></a>

## HdxRenderTask::Prepare

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/renderTask.h, строка 65 · prototype

```
HDX_API void HdxRenderTask::Prepare(HdTaskContext * ctx,HdRenderIndex * renderIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-775335"></a>

## HdxRenderTask::Execute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/renderTask.h, строка 70 · prototype

```
HDX_API void HdxRenderTask::Execute(HdTaskContext * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-775336"></a>

## HdxRenderTask::GetRenderTags

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/renderTask.h, строка 74 · prototype

```
HDX_API const TfTokenVector & HdxRenderTask::GetRenderTags() const
```

Реализация для этой записи пока не установлена.

<a id="sym-775337"></a>

## HdxRenderTask::_Sync

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/renderTask.h, строка 79 · prototype

```
HDX_API void HdxRenderTask::_Sync(HdSceneDelegate * delegate,HdTaskContext * ctx,HdDirtyBits * dirtyBits)
```

Реализация для этой записи пока не установлена.

<a id="sym-775338"></a>

## HdxRenderTask::_GetRenderPassState

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/renderTask.h, строка 84 · prototype

```
HDX_API HdRenderPassStateSharedPtr HdxRenderTask::_GetRenderPassState(HdTaskContext * ctx) const
```

Реализация для этой записи пока не установлена.

<a id="sym-775339"></a>

## HdxRenderTask::_HasDrawItems

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/renderTask.h, строка 96 · prototype

```
HDX_API bool HdxRenderTask::_HasDrawItems() const
```

Реализация для этой записи пока не установлена.

<a id="sym-775340"></a>

## HdxRenderTask::_SetHdStRenderPassState

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/renderTask.h, строка 107 · prototype

```
void HdxRenderTask::_SetHdStRenderPassState(HdTaskContext * ctx,HdStRenderPassState * renderPassState)
```

Комментарий исходника

```
XXX: Storm specific API
Setup additional state that HdStRenderPassState requires.
```

<a id="sym-775341"></a>

## HdxRenderTask::_NeedToClearAovs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/renderTask.h, строка 111 · prototype

```
bool HdxRenderTask::_NeedToClearAovs(HdRenderPassStateSharedPtr const & renderPassState) const
```

Комментарий исходника

```
Inspect the AOV bindings to determine if any of them need to be cleared.
```

<a id="sym-775342"></a>

## HdxRenderTask::HdxRenderTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/renderTask.h, строка 114 · prototype

```
HdxRenderTask::HdxRenderTask()
```

Явное объявление · строки 114–114

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-775343"></a>

## HdxRenderTask::HdxRenderTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/renderTask.h, строка 115 · prototype

```
HdxRenderTask::HdxRenderTask(const HdxRenderTask &)
```

Явное объявление · строки 115–115

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-775344"></a>

## HdxRenderTask::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/renderTask.h, строка 116 · prototype

```
HdxRenderTask & HdxRenderTask::operator =(const HdxRenderTask &)
```

Явное объявление · строки 116–116

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-775345"></a>

## HdxSelectionSceneIndexObserver::HdxSelectionSceneIndexObserver

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/selectionSceneIndexObserver.h, строка 26 · prototype

```
HDX_API HdxSelectionSceneIndexObserver::HdxSelectionSceneIndexObserver()
```

Реализация для этой записи пока не установлена.

<a id="sym-775346"></a>

## HdxSelectionSceneIndexObserver::SetSceneIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/selectionSceneIndexObserver.h, строка 30 · prototype

```
HDX_API void HdxSelectionSceneIndexObserver::SetSceneIndex(HdSceneIndexBaseRefPtr const & sceneIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-775347"></a>

## HdxSelectionSceneIndexObserver::GetVersion

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/selectionSceneIndexObserver.h, строка 35 · prototype

```
HDX_API int HdxSelectionSceneIndexObserver::GetVersion() const
```

Реализация для этой записи пока не установлена.

<a id="sym-775348"></a>

## HdxSelectionSceneIndexObserver::GetSelection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/selectionSceneIndexObserver.h, строка 40 · prototype

```
HDX_API HdSelectionSharedPtr HdxSelectionSceneIndexObserver::GetSelection()
```

Реализация для этой записи пока не установлена.

<a id="sym-775349"></a>

## HdxSelectionSceneIndexObserver::PrimsAdded

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/selectionSceneIndexObserver.h, строка 43 · prototype

```
HDX_API void HdxSelectionSceneIndexObserver::PrimsAdded(const HdSceneIndexBase & sender,const AddedPrimEntries & entries)
```

Реализация для этой записи пока не установлена.

<a id="sym-775350"></a>

## HdxSelectionSceneIndexObserver::PrimsDirtied

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/selectionSceneIndexObserver.h, строка 47 · prototype

```
HDX_API void HdxSelectionSceneIndexObserver::PrimsDirtied(const HdSceneIndexBase & sender,const DirtiedPrimEntries & entries)
```

Реализация для этой записи пока не установлена.

<a id="sym-775351"></a>

## HdxSelectionSceneIndexObserver::PrimsRemoved

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/selectionSceneIndexObserver.h, строка 51 · prototype

```
HDX_API void HdxSelectionSceneIndexObserver::PrimsRemoved(const HdSceneIndexBase & sender,const RemovedPrimEntries & entries)
```

Реализация для этой записи пока не установлена.

<a id="sym-775352"></a>

## HdxSelectionSceneIndexObserver::PrimsRenamed

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/selectionSceneIndexObserver.h, строка 56 · prototype

```
HDX_API void HdxSelectionSceneIndexObserver::PrimsRenamed(const HdSceneIndexBase & sender,const RenamedPrimEntries & entries)
```

Реализация для этой записи пока не установлена.

<a id="sym-775353"></a>

## HdxSelectionSceneIndexObserver::_ComputeSelection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/selectionSceneIndexObserver.h, строка 61 · prototype

```
HdSelectionSharedPtr HdxSelectionSceneIndexObserver::_ComputeSelection()
```

Реализация для этой записи пока не установлена.

<a id="sym-775354"></a>

## HdxSelectionTask::HdxSelectionTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/selectionTask.h, строка 51 · prototype

```
HDX_API HdxSelectionTask::HdxSelectionTask(HdSceneDelegate * delegate,SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-775355"></a>

## HdxSelectionTask::~HdxSelectionTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/selectionTask.h, строка 54 · prototype

```
HDX_API HdxSelectionTask::~HdxSelectionTask()
```

Реализация для этой записи пока не установлена.

<a id="sym-775356"></a>

## HdxSelectionTask::Sync

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/selectionTask.h, строка 58 · prototype

```
HDX_API void HdxSelectionTask::Sync(HdSceneDelegate * delegate,HdTaskContext * ctx,HdDirtyBits * dirtyBits)
```

Реализация для этой записи пока не установлена.

<a id="sym-775357"></a>

## HdxSelectionTask::Prepare

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/selectionTask.h, строка 65 · prototype

```
HDX_API void HdxSelectionTask::Prepare(HdTaskContext * ctx,HdRenderIndex * renderIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-775358"></a>

## HdxSelectionTask::Execute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/selectionTask.h, строка 70 · prototype

```
HDX_API void HdxSelectionTask::Execute(HdTaskContext * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-775359"></a>

## HdxSelectionTask::HdxSelectionTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/selectionTask.h, строка 81 · prototype

```
HdxSelectionTask::HdxSelectionTask()
```

Явное объявление · строки 81–81

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-775360"></a>

## HdxSelectionTask::HdxSelectionTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/selectionTask.h, строка 82 · prototype

```
HdxSelectionTask::HdxSelectionTask(const HdxSelectionTask &)
```

Явное объявление · строки 82–82

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-775361"></a>

## HdxSelectionTask::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/selectionTask.h, строка 83 · prototype

```
HdxSelectionTask & HdxSelectionTask::operator =(const HdxSelectionTask &)
```

Явное объявление · строки 83–83

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-775362"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/selectionTask.h, строка 88 · prototype

```
HDX_API std::ostream & operator <<(std::ostream & out,const HdxSelectionTaskParams & pv)
```

Реализация для этой записи пока не установлена.

<a id="sym-775363"></a>

## operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/selectionTask.h, строка 91 · prototype

```
HDX_API bool operator ==(const HdxSelectionTaskParams & lhs,const HdxSelectionTaskParams & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-775364"></a>

## operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/selectionTask.h, строка 94 · prototype

```
HDX_API bool operator !=(const HdxSelectionTaskParams & lhs,const HdxSelectionTaskParams & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-775365"></a>

## HdxSelectionTracker::HdxSelectionTracker

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/selectionTracker.h, строка 96 · prototype

```
HDX_API HdxSelectionTracker::HdxSelectionTracker()
```

Реализация для этой записи пока не установлена.

<a id="sym-775366"></a>

## HdxSelectionTracker::~HdxSelectionTracker

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/selectionTracker.h, строка 99 · prototype

```
HDX_API HdxSelectionTracker::~HdxSelectionTracker()
```

Реализация для этой записи пока не установлена.

<a id="sym-775367"></a>

## HdxSelectionTracker::UpdateSelection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/selectionTracker.h, строка 105 · prototype

```
HDX_API void HdxSelectionTracker::UpdateSelection(HdRenderIndex * index)
```

Реализация для этой записи пока не установлена.

<a id="sym-775368"></a>

## HdxSelectionTracker::GetSelectionOffsetBuffer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/selectionTracker.h, строка 116 · prototype

```
HDX_API bool HdxSelectionTracker::GetSelectionOffsetBuffer(const HdRenderIndex * index,bool enableSelectionHighlight,bool enableLocateHighlight,VtIntArray * offsets) const
```

Реализация для этой записи пока не установлена.

<a id="sym-775369"></a>

## HdxSelectionTracker::GetSelectedPointColors

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/selectionTracker.h, строка 122 · prototype

```
HDX_API VtVec4fArray HdxSelectionTracker::GetSelectedPointColors(const HdRenderIndex * index)
```

Реализация для этой записи пока не установлена.

<a id="sym-775370"></a>

## HdxSelectionTracker::GetVersion

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/selectionTracker.h, строка 129 · prototype

```
HDX_API int HdxSelectionTracker::GetVersion() const
```

Реализация для этой записи пока не установлена.

<a id="sym-775371"></a>

## HdxSelectionTracker::SetSelection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/selectionTracker.h, строка 136 · prototype

```
HDX_API void HdxSelectionTracker::SetSelection(HdSelectionSharedPtr const & selection)
```

Реализация для этой записи пока не установлена.

<a id="sym-775372"></a>

## HdxSelectionTracker::GetSelectionMap

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/selectionTracker.h, строка 142 · prototype

```
HDX_API HdSelectionSharedPtr const & HdxSelectionTracker::GetSelectionMap() const
```

Реализация для этой записи пока не установлена.

<a id="sym-775373"></a>

## HdxSelectionTracker::_IncrementVersion

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/selectionTracker.h, строка 148 · prototype

```
HDX_API void HdxSelectionTracker::_IncrementVersion()
```

Реализация для этой записи пока не установлена.

<a id="sym-775374"></a>

## HdxSelectionTracker::_GetSelectionOffsets

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/selectionTracker.h, строка 151 · prototype

```
bool HdxSelectionTracker::_GetSelectionOffsets(HdSelectionSharedPtr const & selection,HdSelection::HighlightMode mode,const HdRenderIndex * index,size_t modeOffset,std::vector<int> * offsets) const
```

Реализация для этой записи пока не установлена.

<a id="sym-775375"></a>

## HdxShadowMatrixComputation::Compute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/shadowMatrixComputation.h, строка 26 · prototype

```
std::vector<GfMatrix4d> HdxShadowMatrixComputation::Compute(const GfVec4f & viewport,CameraUtilConformWindowPolicy policy)
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-775376"></a>

## HdxShadowMatrixComputation::Compute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/shadowMatrixComputation.h, строка 29 · prototype

```
std::vector<GfMatrix4d> HdxShadowMatrixComputation::Compute(const CameraUtilFraming & framing,CameraUtilConformWindowPolicy policy)
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-775377"></a>

## HdxShadowMatrixComputation::HdxShadowMatrixComputation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/shadowMatrixComputation.h, строка 32 · prototype

```
HdxShadowMatrixComputation::HdxShadowMatrixComputation()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-775378"></a>

## HdxShadowMatrixComputation::~HdxShadowMatrixComputation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/shadowMatrixComputation.h, строка 33 · prototype

```
HdxShadowMatrixComputation::~HdxShadowMatrixComputation()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-775379"></a>

## HdxShadowMatrixComputation::HdxShadowMatrixComputation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/shadowMatrixComputation.h, строка 36 · prototype

```
HdxShadowMatrixComputation::HdxShadowMatrixComputation(const HdxShadowMatrixComputation &)
```

Явное объявление · строки 36–36

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-775380"></a>

## HdxShadowMatrixComputation::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/shadowMatrixComputation.h, строка 37 · prototype

```
HdxShadowMatrixComputation & HdxShadowMatrixComputation::operator =(const HdxShadowMatrixComputation &)
```

Явное объявление · строки 37–37

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-775381"></a>

## TF_DECLARE_WEAK_AND_REF_PTRS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/shadowTask.h, строка 40 · prototype

```
TF_DECLARE_WEAK_AND_REF_PTRS(GlfSimpleShadowArray)
```

[Одноимённые определения макроса](macros.md#macro-1866)

<a id="sym-775382"></a>

## HdxShadowTaskParams::HdxShadowTaskParams

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/shadowTask.h, строка 44 · function

```
HdxShadowTaskParams::HdxShadowTaskParams()
```

AST · строки 44–54

```
45 Инициализирует — : overrideColor(0.0) , wireframeColor(0.0) , enableLighting(false) , alphaThreshold(0.0) , depthBiasEnable(false) , depthBiasConstantFactor(0.0f) , depthBiasSlopeFactor(1.0f) , depthFunc(HdCmpFuncLEqual) , cullStyle(HdCullStyleBackUnlessDoubleSided)
54 Пустое тело функции.
```

<a id="sym-775383"></a>

## HdxShadowTask::HdxShadowTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/shadowTask.h, строка 78 · prototype

```
HDX_API HdxShadowTask::HdxShadowTask(HdSceneDelegate * delegate,SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-775384"></a>

## HdxShadowTask::~HdxShadowTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/shadowTask.h, строка 81 · prototype

```
HDX_API HdxShadowTask::~HdxShadowTask()
```

Реализация для этой записи пока не установлена.

<a id="sym-775385"></a>

## HdxShadowTask::Sync

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/shadowTask.h, строка 85 · prototype

```
HDX_API void HdxShadowTask::Sync(HdSceneDelegate * delegate,HdTaskContext * ctx,HdDirtyBits * dirtyBits)
```

Реализация для этой записи пока не установлена.

<a id="sym-775386"></a>

## HdxShadowTask::Prepare

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/shadowTask.h, строка 91 · prototype

```
HDX_API void HdxShadowTask::Prepare(HdTaskContext * ctx,HdRenderIndex * renderIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-775387"></a>

## HdxShadowTask::Execute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/shadowTask.h, строка 96 · prototype

```
HDX_API void HdxShadowTask::Execute(HdTaskContext * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-775388"></a>

## HdxShadowTask::GetRenderTags

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/shadowTask.h, строка 100 · prototype

```
HDX_API const TfTokenVector & HdxShadowTask::GetRenderTags() const
```

Реализация для этой записи пока не установлена.

<a id="sym-775389"></a>

## HdxShadowTask::_UpdateDirtyParams

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/shadowTask.h, строка 104 · prototype

```
void HdxShadowTask::_UpdateDirtyParams(HdStRenderPassStateSharedPtr & renderPassState,HdxShadowTaskParams const & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-775390"></a>

## HdxShadowTask::HdxShadowTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/shadowTask.h, строка 113 · prototype

```
HdxShadowTask::HdxShadowTask()
```

Явное объявление · строки 113–113

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-775391"></a>

## HdxShadowTask::HdxShadowTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/shadowTask.h, строка 114 · prototype

```
HdxShadowTask::HdxShadowTask(const HdxShadowTask &)
```

Явное объявление · строки 114–114

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-775392"></a>

## HdxShadowTask::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/shadowTask.h, строка 115 · prototype

```
HdxShadowTask & HdxShadowTask::operator =(const HdxShadowTask &)
```

Явное объявление · строки 115–115

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-775393"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/shadowTask.h, строка 120 · prototype

```
HDX_API std::ostream & operator <<(std::ostream & out,const HdxShadowTaskParams & pv)
```

Реализация для этой записи пока не установлена.

<a id="sym-775394"></a>

## operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/shadowTask.h, строка 122 · prototype

```
HDX_API bool operator ==(const HdxShadowTaskParams & lhs,const HdxShadowTaskParams & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-775395"></a>

## operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/shadowTask.h, строка 124 · prototype

```
HDX_API bool operator !=(const HdxShadowTaskParams & lhs,const HdxShadowTaskParams & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-775396"></a>

## TF_DECLARE_REF_PTRS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/simpleLightTask.h, строка 39 · prototype

```
TF_DECLARE_REF_PTRS(GlfSimpleShadowArray)
```

[Одноимённые определения макроса](macros.md#macro-1865)

<a id="sym-775397"></a>

## HdxSimpleLightTask::HdxSimpleLightTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/simpleLightTask.h, строка 48 · prototype

```
HDX_API HdxSimpleLightTask::HdxSimpleLightTask(HdSceneDelegate * delegate,SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-775398"></a>

## HdxSimpleLightTask::~HdxSimpleLightTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/simpleLightTask.h, строка 51 · prototype

```
HDX_API HdxSimpleLightTask::~HdxSimpleLightTask()
```

Реализация для этой записи пока не установлена.

<a id="sym-775399"></a>

## HdxSimpleLightTask::Sync

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/simpleLightTask.h, строка 55 · prototype

```
HDX_API void HdxSimpleLightTask::Sync(HdSceneDelegate * delegate,HdTaskContext * ctx,HdDirtyBits * dirtyBits)
```

Реализация для этой записи пока не установлена.

<a id="sym-775400"></a>

## HdxSimpleLightTask::Prepare

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/simpleLightTask.h, строка 61 · prototype

```
HDX_API void HdxSimpleLightTask::Prepare(HdTaskContext * ctx,HdRenderIndex * renderIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-775401"></a>

## HdxSimpleLightTask::Execute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/simpleLightTask.h, строка 66 · prototype

```
HDX_API void HdxSimpleLightTask::Execute(HdTaskContext * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-775402"></a>

## HdxSimpleLightTask::_ComputeShadowMatrices

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/simpleLightTask.h, строка 69 · prototype

```
std::vector<GfMatrix4d> HdxSimpleLightTask::_ComputeShadowMatrices(const HdCamera * camera,HdxShadowMatrixComputationSharedPtr const & computation) const
```

Реализация для этой записи пока не установлена.

<a id="sym-775403"></a>

## HdxSimpleLightTask::_AppendLightsOfType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/simpleLightTask.h, строка 107 · prototype

```
size_t HdxSimpleLightTask::_AppendLightsOfType(HdRenderIndex & renderIndex,TfTokenVector const & lightTypes,SdfPathVector const & lightIncludePaths,SdfPathVector const & lightExcludePaths,std::map<TfToken,SdfPathVector> * lights)
```

Реализация для этой записи пока не установлена.

<a id="sym-775404"></a>

## HdxSimpleLightTask::HdxSimpleLightTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/simpleLightTask.h, строка 113 · prototype

```
HdxSimpleLightTask::HdxSimpleLightTask()
```

Явное объявление · строки 113–113

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-775405"></a>

## HdxSimpleLightTask::HdxSimpleLightTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/simpleLightTask.h, строка 114 · prototype

```
HdxSimpleLightTask::HdxSimpleLightTask(const HdxSimpleLightTask &)
```

Явное объявление · строки 114–114

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-775406"></a>

## HdxSimpleLightTask::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/simpleLightTask.h, строка 115 · prototype

```
HdxSimpleLightTask & HdxSimpleLightTask::operator =(const HdxSimpleLightTask &)
```

Явное объявление · строки 115–115

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-775407"></a>

## HdxSimpleLightTaskParams::HdxSimpleLightTaskParams

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/simpleLightTask.h, строка 120 · function

```
HdxSimpleLightTaskParams::HdxSimpleLightTaskParams()
```

AST · строки 120–129

```
121 Инициализирует — : cameraPath() , lightIncludePaths(1, SdfPath::AbsoluteRootPath()) , lightExcludePaths() , enableShadows(false) , viewport(0.0f) , overrideWindowPolicy{false, CameraUtilFit} , material() , sceneAmbient(0)
129 Пустое тело функции.
```

<a id="sym-775408"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/simpleLightTask.h, строка 147 · prototype

```
HDX_API std::ostream & operator <<(std::ostream & out,const HdxSimpleLightTaskParams & pv)
```

Реализация для этой записи пока не установлена.

<a id="sym-775409"></a>

## operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/simpleLightTask.h, строка 149 · prototype

```
HDX_API bool operator ==(const HdxSimpleLightTaskParams & lhs,const HdxSimpleLightTaskParams & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-775410"></a>

## operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/simpleLightTask.h, строка 153 · prototype

```
HDX_API bool operator !=(const HdxSimpleLightTaskParams & lhs,const HdxSimpleLightTaskParams & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-775411"></a>

## HdxShadowParams::HdxShadowParams

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/simpleLightTask.h, строка 158 · function

```
HdxShadowParams::HdxShadowParams()
```

AST · строки 158–164

```
159 Инициализирует — : shadowMatrix() , bias(0.0) , blur(0.0) , resolution(0) , enabled(false)
164 Пустое тело функции.
```

<a id="sym-775412"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/simpleLightTask.h, строка 175 · prototype

```
HDX_API std::ostream & operator <<(std::ostream & out,const HdxShadowParams & pv)
```

Реализация для этой записи пока не установлена.

<a id="sym-775413"></a>

## operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/simpleLightTask.h, строка 177 · prototype

```
HDX_API bool operator ==(const HdxShadowParams & lhs,const HdxShadowParams & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-775414"></a>

## operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/simpleLightTask.h, строка 179 · prototype

```
HDX_API bool operator !=(const HdxShadowParams & lhs,const HdxShadowParams & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-775415"></a>

## HdxSkydomeTask::HdxSkydomeTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/skydomeTask.h, строка 40 · prototype

```
HDX_API HdxSkydomeTask::HdxSkydomeTask(HdSceneDelegate * delegate,SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-775416"></a>

## HdxSkydomeTask::~HdxSkydomeTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/skydomeTask.h, строка 43 · prototype

```
HDX_API HdxSkydomeTask::~HdxSkydomeTask()
```

Реализация для этой записи пока не установлена.

<a id="sym-775417"></a>

## HdxSkydomeTask::Prepare

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/skydomeTask.h, строка 47 · prototype

```
HDX_API void HdxSkydomeTask::Prepare(HdTaskContext * ctx,HdRenderIndex * renderIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-775418"></a>

## HdxSkydomeTask::Execute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/skydomeTask.h, строка 52 · prototype

```
HDX_API void HdxSkydomeTask::Execute(HdTaskContext * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-775419"></a>

## HdxSkydomeTask::_Sync

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/skydomeTask.h, строка 57 · prototype

```
HDX_API void HdxSkydomeTask::_Sync(HdSceneDelegate * delegate,HdTaskContext * ctx,HdDirtyBits * dirtyBits)
```

Реализация для этой записи пока не установлена.

<a id="sym-775420"></a>

## HdxSkydomeTask::HdxSkydomeTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/skydomeTask.h, строка 71 · prototype

```
HdxSkydomeTask::HdxSkydomeTask()
```

Явное объявление · строки 71–71

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-775421"></a>

## HdxSkydomeTask::HdxSkydomeTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/skydomeTask.h, строка 72 · prototype

```
HdxSkydomeTask::HdxSkydomeTask(const HdxSkydomeTask &)
```

Явное объявление · строки 72–72

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-775422"></a>

## HdxSkydomeTask::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/skydomeTask.h, строка 73 · prototype

```
HdxSkydomeTask & HdxSkydomeTask::operator =(const HdxSkydomeTask &)
```

Явное объявление · строки 73–73

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-775423"></a>

## HdxSkydomeTask::_GetRenderPassState

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/skydomeTask.h, строка 75 · prototype

```
HdRenderPassStateSharedPtr HdxSkydomeTask::_GetRenderPassState(HdTaskContext * ctx) const
```

Реализация для этой записи пока не установлена.

<a id="sym-775424"></a>

## HdxSkydomeTask::_GetSkydomeTexture

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/skydomeTask.h, строка 76 · prototype

```
bool HdxSkydomeTask::_GetSkydomeTexture(HdTaskContext * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-775425"></a>

## HdxSkydomeTask::_SetFragmentShader

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/skydomeTask.h, строка 77 · prototype

```
void HdxSkydomeTask::_SetFragmentShader()
```

Реализация для этой записи пока не установлена.

<a id="sym-775426"></a>

## HdxSkydomeTask::_UpdateParameterBuffer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/skydomeTask.h, строка 81 · prototype

```
bool HdxSkydomeTask::_UpdateParameterBuffer(const GfMatrix4f & invProjMatrix,const GfMatrix4f & viewToWorldMatrix,const GfMatrix4f & lightTransform)
```

Комментарий исходника

```
Utility function to update the shader uniform parameters.
Returns true if the values were updated. False if unchanged.
```

<a id="sym-775427"></a>

## HdxIsStorm

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/stormCheck.h, строка 24 · prototype

```
HDX_API bool HdxIsStorm(const HdRenderDelegate * delegate)
```

Реализация для этой записи пока не установлена.

<a id="sym-775428"></a>

## HdxTask::HdxTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/task.h, строка 31 · prototype

```
HDX_API HdxTask::HdxTask(SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-775429"></a>

## HdxTask::~HdxTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/task.h, строка 34 · prototype

```
HDX_API HdxTask::~HdxTask()
```

Реализация для этой записи пока не установлена.

<a id="sym-775430"></a>

## HdxTask::AreTasksConverged

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/task.h, строка 39 · prototype

```
HDX_API bool HdxTask::AreTasksConverged(HdRenderIndex * const renderIndex,const SdfPathVector & taskPaths)
```

Реализация для этой записи пока не установлена.

<a id="sym-775431"></a>

## HdxTask::Sync

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/task.h, строка 47 · prototype

```
HDX_API void HdxTask::Sync(HdSceneDelegate * delegate,HdTaskContext * ctx,HdDirtyBits * dirtyBits)
```

Реализация для этой записи пока не установлена.

<a id="sym-775432"></a>

## HdxTask::_Sync

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/task.h, строка 55 · prototype

```
void HdxTask::_Sync(HdSceneDelegate * delegate,HdTaskContext * ctx,HdDirtyBits * dirtyBits)
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-775433"></a>

## HdxTask::_ToggleRenderTarget

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/task.h, строка 64 · prototype

```
HDX_API void HdxTask::_ToggleRenderTarget(HdTaskContext * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-775434"></a>

## HdxTask::_ToggleDepthTarget

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/task.h, строка 70 · prototype

```
HDX_API void HdxTask::_ToggleDepthTarget(HdTaskContext * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-775435"></a>

## HdxTask::_SwapTextures

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/task.h, строка 74 · prototype

```
HDX_API void HdxTask::_SwapTextures(HdTaskContext * ctx,const TfToken & textureToken,const TfToken & textureIntermediateToken)
```

Реализация для этой записи пока не установлена.

<a id="sym-775436"></a>

## HdxTask::_GetHgi

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/task.h, строка 81 · prototype

```
HDX_API Hgi * HdxTask::_GetHgi() const
```

Реализация для этой записи пока не установлена.

<a id="sym-775437"></a>

## HdxTaskController::HdxTaskController

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskController.h, строка 42 · prototype

```
HDX_API HdxTaskController::HdxTaskController(HdRenderIndex * renderIndex,SdfPath const & controllerId,bool gpuEnabled=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-775438"></a>

## HdxTaskController::~HdxTaskController

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskController.h, строка 46 · prototype

```
HDX_API HdxTaskController::~HdxTaskController()
```

Реализация для этой записи пока не установлена.

<a id="sym-775439"></a>

## HdxTaskController::GetRenderIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskController.h, строка 49 · function

```
HdRenderIndex * HdxTaskController::GetRenderIndex()
```

AST · строки 49–49

```
49 Возвращает _index
```

<a id="sym-775440"></a>

## HdxTaskController::GetRenderIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskController.h, строка 50 · function

```
HdRenderIndex const * HdxTaskController::GetRenderIndex() const
```

AST · строки 50–50

```
50 Возвращает _index
```

<a id="sym-775441"></a>

## HdxTaskController::GetControllerId

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskController.h, строка 54 · function

```
SdfPath const & HdxTaskController::GetControllerId() const
```

Границы Ctags · строки 54–54

```
54 Возвращает _controllerId
```

<a id="sym-775442"></a>

## HdxTaskController::GetRenderingTaskPaths

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskController.h, строка 63 · prototype

```
HDX_API SdfPathVector HdxTaskController::GetRenderingTaskPaths() const
```

Реализация для этой записи пока не установлена.

<a id="sym-775443"></a>

## HdxTaskController::GetPickingTaskPaths

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskController.h, строка 68 · prototype

```
HDX_API SdfPathVector HdxTaskController::GetPickingTaskPaths() const
```

Реализация для этой записи пока не установлена.

<a id="sym-775444"></a>

## HdxTaskController::GetRenderingTasks

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskController.h, строка 76 · prototype

```
HDX_API HdTaskSharedPtrVector HdxTaskController::GetRenderingTasks() const
```

Реализация для этой записи пока не установлена.

<a id="sym-775445"></a>

## HdxTaskController::GetPickingTasks

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskController.h, строка 84 · prototype

```
HDX_API HdTaskSharedPtrVector HdxTaskController::GetPickingTasks() const
```

Реализация для этой записи пока не установлена.

<a id="sym-775446"></a>

## HdxTaskController::SetCollection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskController.h, строка 91 · prototype

```
HDX_API void HdxTaskController::SetCollection(HdRprimCollection const & collection)
```

Реализация для этой записи пока не установлена.

<a id="sym-775447"></a>

## HdxTaskController::SetRenderParams

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskController.h, строка 98 · prototype

```
HDX_API void HdxTaskController::SetRenderParams(HdxRenderTaskParams const & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-775448"></a>

## HdxTaskController::SetRenderTags

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskController.h, строка 105 · prototype

```
HDX_API void HdxTaskController::SetRenderTags(TfTokenVector const & renderTags)
```

Реализация для этой записи пока не установлена.

<a id="sym-775449"></a>

## HdxTaskController::SetRenderOutputs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskController.h, строка 114 · prototype

```
HDX_API void HdxTaskController::SetRenderOutputs(TfTokenVector const & names)
```

Реализация для этой записи пока не установлена.

<a id="sym-775450"></a>

## HdxTaskController::SetViewportRenderOutput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskController.h, строка 119 · prototype

```
HDX_API void HdxTaskController::SetViewportRenderOutput(TfToken const & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-775451"></a>

## HdxTaskController::GetRenderOutput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskController.h, строка 125 · prototype

```
HDX_API HdRenderBuffer * HdxTaskController::GetRenderOutput(TfToken const & name)
```

Реализация для этой записи пока не установлена.

<a id="sym-775452"></a>

## HdxTaskController::SetRenderOutputSettings

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskController.h, строка 129 · prototype

```
HDX_API void HdxTaskController::SetRenderOutputSettings(TfToken const & name,HdAovDescriptor const & desc)
```

Реализация для этой записи пока не установлена.

<a id="sym-775453"></a>

## HdxTaskController::GetRenderOutputSettings

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskController.h, строка 134 · prototype

```
HDX_API HdAovDescriptor HdxTaskController::GetRenderOutputSettings(TfToken const & name) const
```

Реализация для этой записи пока не установлена.

<a id="sym-775454"></a>

## HdxTaskController::SetPresentationOutput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskController.h, строка 142 · prototype

```
HDX_API void HdxTaskController::SetPresentationOutput(TfToken const & api,VtValue const & framebuffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-775455"></a>

## HdxTaskController::SetLightingState

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskController.h, строка 151 · prototype

```
HDX_API void HdxTaskController::SetLightingState(GlfSimpleLightingContextPtr const & src)
```

Реализация для этой записи пока не установлена.

<a id="sym-775456"></a>

## HdxTaskController::SetRenderBufferSize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskController.h, строка 160 · prototype

```
HDX_API void HdxTaskController::SetRenderBufferSize(const GfVec2i & size)
```

Реализация для этой записи пока не установлена.

<a id="sym-775457"></a>

## HdxTaskController::SetFraming

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskController.h, строка 166 · prototype

```
HDX_API void HdxTaskController::SetFraming(const CameraUtilFraming & framing)
```

Реализация для этой записи пока не установлена.

<a id="sym-775458"></a>

## HdxTaskController::SetOverrideWindowPolicy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskController.h, строка 172 · prototype

```
HDX_API void HdxTaskController::SetOverrideWindowPolicy(const std::optional<CameraUtilConformWindowPolicy> & policy)
```

Реализация для этой записи пока не установлена.

<a id="sym-775459"></a>

## HdxTaskController::SetCameraPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskController.h, строка 178 · prototype

```
HDX_API void HdxTaskController::SetCameraPath(SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-775460"></a>

## HdxTaskController::SetRenderViewport

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskController.h, строка 184 · prototype

```
HDX_API void HdxTaskController::SetRenderViewport(GfVec4d const & viewport)
```

Реализация для этой записи пока не установлена.

<a id="sym-775461"></a>

## HdxTaskController::SetFreeCameraMatrices

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskController.h, строка 190 · prototype

```
HDX_API void HdxTaskController::SetFreeCameraMatrices(GfMatrix4d const & viewMatrix,GfMatrix4d const & projectionMatrix)
```

Реализация для этой записи пока не установлена.

<a id="sym-775462"></a>

## HdxTaskController::SetFreeCameraClipPlanes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskController.h, строка 195 · prototype

```
HDX_API void HdxTaskController::SetFreeCameraClipPlanes(std::vector<GfVec4d> const & clipPlanes)
```

Реализация для этой записи пока не установлена.

<a id="sym-775463"></a>

## HdxTaskController::SetEnableSelection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskController.h, строка 202 · prototype

```
HDX_API void HdxTaskController::SetEnableSelection(bool enable)
```

Реализация для этой записи пока не установлена.

<a id="sym-775464"></a>

## HdxTaskController::SetSelectionColor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskController.h, строка 206 · prototype

```
HDX_API void HdxTaskController::SetSelectionColor(GfVec4f const & color)
```

Реализация для этой записи пока не установлена.

<a id="sym-775465"></a>

## HdxTaskController::SetSelectionLocateColor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskController.h, строка 210 · prototype

```
HDX_API void HdxTaskController::SetSelectionLocateColor(GfVec4f const & color)
```

Реализация для этой записи пока не установлена.

<a id="sym-775466"></a>

## HdxTaskController::SetSelectionEnableOutline

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskController.h, строка 215 · prototype

```
HDX_API void HdxTaskController::SetSelectionEnableOutline(bool enableOutline)
```

Реализация для этой записи пока не установлена.

<a id="sym-775467"></a>

## HdxTaskController::SetSelectionOutlineRadius

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskController.h, строка 221 · prototype

```
HDX_API void HdxTaskController::SetSelectionOutlineRadius(unsigned int radius)
```

Реализация для этой записи пока не установлена.

<a id="sym-775468"></a>

## HdxTaskController::SetEnableShadows

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskController.h, строка 228 · prototype

```
HDX_API void HdxTaskController::SetEnableShadows(bool enable)
```

Реализация для этой записи пока не установлена.

<a id="sym-775469"></a>

## HdxTaskController::SetShadowParams

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskController.h, строка 233 · prototype

```
HDX_API void HdxTaskController::SetShadowParams(HdxShadowTaskParams const & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-775470"></a>

## HdxTaskController::IsConverged

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskController.h, строка 249 · prototype

```
HDX_API bool HdxTaskController::IsConverged() const
```

Реализация для этой записи пока не установлена.

<a id="sym-775471"></a>

## HdxTaskController::SetColorCorrectionParams

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskController.h, строка 256 · prototype

```
HDX_API void HdxTaskController::SetColorCorrectionParams(HdxColorCorrectionTaskParams const & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-775472"></a>

## HdxTaskController::SetBBoxParams

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskController.h, строка 263 · prototype

```
HDX_API void HdxTaskController::SetBBoxParams(const HdxBoundingBoxTaskParams & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-775473"></a>

## HdxTaskController::SetEnablePresentation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskController.h, строка 272 · prototype

```
HDX_API void HdxTaskController::SetEnablePresentation(bool enabled)
```

Реализация для этой записи пока не установлена.

<a id="sym-775474"></a>

## HdxTaskController::HdxTaskController

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskController.h, строка 278 · prototype

```
HdxTaskController::HdxTaskController(HdxTaskController const &)
```

Явное объявление · строки 278–278

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-775475"></a>

## HdxTaskController::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskController.h, строка 279 · prototype

```
HdxTaskController & HdxTaskController::operator =(HdxTaskController const &)
```

Явное объявление · строки 279–279

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-775476"></a>

## HdxTaskController::_CreateRenderGraph

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskController.h, строка 287 · prototype

```
void HdxTaskController::_CreateRenderGraph()
```

Комментарий исходника

```
Create taskController objects. Since the camera is a parameter
to the tasks, _CreateCamera() should be called first.
```

<a id="sym-775477"></a>

## HdxTaskController::_CreateLightingTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskController.h, строка 289 · prototype

```
void HdxTaskController::_CreateLightingTask()
```

Реализация для этой записи пока не установлена.

<a id="sym-775478"></a>

## HdxTaskController::_CreateShadowTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskController.h, строка 290 · prototype

```
void HdxTaskController::_CreateShadowTask()
```

Реализация для этой записи пока не установлена.

<a id="sym-775479"></a>

## HdxTaskController::_CreateSkydomeTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskController.h, строка 291 · prototype

```
SdfPath HdxTaskController::_CreateSkydomeTask()
```

Реализация для этой записи пока не установлена.

<a id="sym-775480"></a>

## HdxTaskController::_CreateRenderTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskController.h, строка 292 · prototype

```
SdfPath HdxTaskController::_CreateRenderTask(TfToken const & materialTag)
```

Реализация для этой записи пока не установлена.

<a id="sym-775481"></a>

## HdxTaskController::_CreateOitResolveTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskController.h, строка 293 · prototype

```
void HdxTaskController::_CreateOitResolveTask()
```

Реализация для этой записи пока не установлена.

<a id="sym-775482"></a>

## HdxTaskController::_CreateSelectionTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskController.h, строка 294 · prototype

```
void HdxTaskController::_CreateSelectionTask()
```

Реализация для этой записи пока не установлена.

<a id="sym-775483"></a>

## HdxTaskController::_CreateColorizeSelectionTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskController.h, строка 295 · prototype

```
void HdxTaskController::_CreateColorizeSelectionTask()
```

Реализация для этой записи пока не установлена.

<a id="sym-775484"></a>

## HdxTaskController::_CreateColorCorrectionTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskController.h, строка 296 · prototype

```
void HdxTaskController::_CreateColorCorrectionTask()
```

Реализация для этой записи пока не установлена.

<a id="sym-775485"></a>

## HdxTaskController::_CreateVisualizeAovTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskController.h, строка 297 · prototype

```
void HdxTaskController::_CreateVisualizeAovTask()
```

Реализация для этой записи пока не установлена.

<a id="sym-775486"></a>

## HdxTaskController::_CreatePickTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskController.h, строка 298 · prototype

```
void HdxTaskController::_CreatePickTask()
```

Реализация для этой записи пока не установлена.

<a id="sym-775487"></a>

## HdxTaskController::_CreatePickFromRenderBufferTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskController.h, строка 299 · prototype

```
void HdxTaskController::_CreatePickFromRenderBufferTask()
```

Реализация для этой записи пока не установлена.

<a id="sym-775488"></a>

## HdxTaskController::_CreateBoundingBoxTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskController.h, строка 300 · prototype

```
void HdxTaskController::_CreateBoundingBoxTask()
```

Реализация для этой записи пока не установлена.

<a id="sym-775489"></a>

## HdxTaskController::_CreateAovInputTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskController.h, строка 301 · prototype

```
void HdxTaskController::_CreateAovInputTask()
```

Реализация для этой записи пока не установлена.

<a id="sym-775490"></a>

## HdxTaskController::_CreatePresentTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskController.h, строка 302 · prototype

```
void HdxTaskController::_CreatePresentTask()
```

Реализация для этой записи пока не установлена.

<a id="sym-775491"></a>

## HdxTaskController::_SetCameraParamForTasks

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskController.h, строка 304 · prototype

```
void HdxTaskController::_SetCameraParamForTasks(SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-775492"></a>

## HdxTaskController::_SetCameraFramingForTasks

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskController.h, строка 305 · prototype

```
void HdxTaskController::_SetCameraFramingForTasks()
```

Реализация для этой записи пока не установлена.

<a id="sym-775493"></a>

## HdxTaskController::_UpdateAovDimensions

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskController.h, строка 306 · prototype

```
void HdxTaskController::_UpdateAovDimensions(GfVec2i const & dimensions)
```

Реализация для этой записи пока не установлена.

<a id="sym-775494"></a>

## HdxTaskController::_SetBlendStateForMaterialTag

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskController.h, строка 308 · prototype

```
void HdxTaskController::_SetBlendStateForMaterialTag(TfToken const & materialTag,HdxRenderTaskParams * renderParams) const
```

Реализация для этой записи пока не установлена.

<a id="sym-775495"></a>

## HdxTaskController::_ShadowsEnabled

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskController.h, строка 312 · prototype

```
bool HdxTaskController::_ShadowsEnabled() const
```

Комментарий исходника

```
Render graph topology control.
```

<a id="sym-775496"></a>

## HdxTaskController::_SelectionEnabled

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskController.h, строка 313 · prototype

```
bool HdxTaskController::_SelectionEnabled() const
```

Реализация для этой записи пока не установлена.

<a id="sym-775497"></a>

## HdxTaskController::_ColorizeSelectionEnabled

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskController.h, строка 314 · prototype

```
bool HdxTaskController::_ColorizeSelectionEnabled() const
```

Реализация для этой записи пока не установлена.

<a id="sym-775498"></a>

## HdxTaskController::_ColorCorrectionEnabled

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskController.h, строка 315 · prototype

```
bool HdxTaskController::_ColorCorrectionEnabled() const
```

Реализация для этой записи пока не установлена.

<a id="sym-775499"></a>

## HdxTaskController::_VisualizeAovEnabled

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskController.h, строка 316 · prototype

```
bool HdxTaskController::_VisualizeAovEnabled() const
```

Реализация для этой записи пока не установлена.

<a id="sym-775500"></a>

## HdxTaskController::_ColorizeQuantizationEnabled

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskController.h, строка 317 · prototype

```
bool HdxTaskController::_ColorizeQuantizationEnabled() const
```

Реализация для этой записи пока не установлена.

<a id="sym-775501"></a>

## HdxTaskController::_AovsSupported

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskController.h, строка 318 · prototype

```
bool HdxTaskController::_AovsSupported() const
```

Реализация для этой записи пока не установлена.

<a id="sym-775502"></a>

## HdxTaskController::_UsingAovs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskController.h, строка 319 · prototype

```
bool HdxTaskController::_UsingAovs() const
```

Реализация для этой записи пока не установлена.

<a id="sym-775503"></a>

## HdxTaskController::_GetRenderTaskPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskController.h, строка 322 · prototype

```
SdfPath HdxTaskController::_GetRenderTaskPath(TfToken const & materialTag) const
```

Комментарий исходника

```
Helper function for renderbuffer management.
```

<a id="sym-775504"></a>

## HdxTaskController::_GetAovPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskController.h, строка 323 · prototype

```
SdfPath HdxTaskController::_GetAovPath(TfToken const & aov) const
```

Реализация для этой записи пока не установлена.

<a id="sym-775505"></a>

## HdxTaskController::_GetAovEnabledTasks

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskController.h, строка 324 · prototype

```
SdfPathVector HdxTaskController::_GetAovEnabledTasks() const
```

Реализация для этой записи пока не установлена.

<a id="sym-775506"></a>

## HdxTaskController::_SupportBuiltInLightTypes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskController.h, строка 327 · prototype

```
bool HdxTaskController::_SupportBuiltInLightTypes()
```

Комментарий исходника

```
Helper functions to set up the lighting state for the built-in lights
```

<a id="sym-775507"></a>

## HdxTaskController::_SetBuiltInLightingState

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskController.h, строка 328 · prototype

```
void HdxTaskController::_SetBuiltInLightingState(GlfSimpleLightingContextPtr const & src)
```

Реализация для этой записи пока не установлена.

<a id="sym-775508"></a>

## HdxTaskController::_GetCameraLightType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskController.h, строка 332 · prototype

```
TfToken HdxTaskController::_GetCameraLightType()
```

Комментарий исходника

```
Helper function to get the built-in Camera light type SimpleLight for
Storm, and DistantLight otherwise
```

<a id="sym-775509"></a>

## HdxTaskController::_GetDomeLightTexture

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskController.h, строка 336 · prototype

```
VtValue HdxTaskController::_GetDomeLightTexture(GlfSimpleLight const & light)
```

Комментарий исходника

```
Helper functions to set the parameters of a light, get a particular light
in the scene, replace and remove Sprims from the scene
```

<a id="sym-775510"></a>

## HdxTaskController::_SetParameters

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskController.h, строка 337 · prototype

```
void HdxTaskController::_SetParameters(SdfPath const & pathName,GlfSimpleLight const & light)
```

Реализация для этой записи пока не установлена.

<a id="sym-775511"></a>

## HdxTaskController::_SetMaterialNetwork

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskController.h, строка 338 · prototype

```
void HdxTaskController::_SetMaterialNetwork(SdfPath const & pathName,GlfSimpleLight const & light)
```

Реализация для этой записи пока не установлена.

<a id="sym-775512"></a>

## HdxTaskController::_GetLightAtId

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskController.h, строка 340 · prototype

```
GlfSimpleLight HdxTaskController::_GetLightAtId(size_t const & pathIdx)
```

Реализация для этой записи пока не установлена.

<a id="sym-775513"></a>

## HdxTaskController::_RemoveLightSprim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskController.h, строка 341 · prototype

```
void HdxTaskController::_RemoveLightSprim(size_t const & pathIdx)
```

Реализация для этой записи пока не установлена.

<a id="sym-775514"></a>

## HdxTaskController::_ReplaceLightSprim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskController.h, строка 342 · prototype

```
void HdxTaskController::_ReplaceLightSprim(size_t const & pathIdx,GlfSimpleLight const & light,SdfPath const & pathName)
```

Реализация для этой записи пока не установлена.

<a id="sym-775515"></a>

## HdxTaskController::_Delegate::_Delegate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskController.h, строка 351 · function

```
HdxTaskController::_Delegate::_Delegate(HdRenderIndex * parentIndex,SdfPath const & delegateID)
```

AST · строки 351–354

```
353 Инициализирует — : HdSceneDelegate(parentIndex, delegateID)
354 Пустое тело функции.
```

<a id="sym-775516"></a>

## HdxTaskController::_Delegate::~_Delegate

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskController.h, строка 355 · prototype

```
HdxTaskController::_Delegate::~_Delegate()
```

Явное объявление · строки 355–355

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-775517"></a>

## HdxTaskController::_Delegate::SetParameter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskController.h, строка 359 · function

```
void HdxTaskController::_Delegate::SetParameter(SdfPath const & id,TfToken const & key,T const & value)
```

AST · строки 359–362

```
361 Записывает в _valueCacheMap[id][key] значение value
```

<a id="sym-775518"></a>

## HdxTaskController::_Delegate::GetParameter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskController.h, строка 364 · function

```
T HdxTaskController::_Delegate::GetParameter(SdfPath const & id,TfToken const & key) const
```

AST · строки 364–372

```
365 Объявляет — VtValue vParams;
366 Объявляет — _ValueCache vCache;
367 Вызывает TF_VERIFY( TfMapLookup(_valueCacheMap, id, &vCache) && TfMapLookup(vCache, key, &vParams) && vParams.IsHolding<T>())
371 Возвращает vParams.Get<T>()
```

<a id="sym-775519"></a>

## HdxTaskController::_Delegate::HasParameter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskController.h, строка 373 · function

```
bool HdxTaskController::_Delegate::HasParameter(SdfPath const & id,TfToken const & key) const
```

AST · строки 373–380

```
374 Объявляет — _ValueCache vCache;
375 Если (TfMapLookup(_valueCacheMap, id, &vCache) && vCache.count(key) > 0)
377   Возвращает true
379 Возвращает false
```

<a id="sym-775520"></a>

## HdxTaskController::_Delegate::Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskController.h, строка 383 · prototype

```
VtValue HdxTaskController::_Delegate::Get(SdfPath const & id,TfToken const & key)
```

Комментарий исходника

```
HdSceneDelegate interface
```

<a id="sym-775521"></a>

## HdxTaskController::_Delegate::GetTransform

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskController.h, строка 384 · prototype

```
GfMatrix4d HdxTaskController::_Delegate::GetTransform(SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-775522"></a>

## HdxTaskController::_Delegate::GetLightParamValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskController.h, строка 385 · prototype

```
VtValue HdxTaskController::_Delegate::GetLightParamValue(SdfPath const & id,TfToken const & paramName)
```

Реализация для этой записи пока не установлена.

<a id="sym-775523"></a>

## HdxTaskController::_Delegate::GetMaterialResource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskController.h, строка 387 · prototype

```
VtValue HdxTaskController::_Delegate::GetMaterialResource(SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-775524"></a>

## HdxTaskController::_Delegate::IsEnabled

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskController.h, строка 388 · prototype

```
bool HdxTaskController::_Delegate::IsEnabled(TfToken const & option) const
```

Реализация для этой записи пока не установлена.

<a id="sym-775525"></a>

## HdxTaskController::_Delegate::GetRenderBufferDescriptor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskController.h, строка 390 · prototype

```
HdRenderBufferDescriptor HdxTaskController::_Delegate::GetRenderBufferDescriptor(SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-775526"></a>

## HdxTaskController::_Delegate::GetTaskRenderTags

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskController.h, строка 391 · prototype

```
TfTokenVector HdxTaskController::_Delegate::GetTaskRenderTags(SdfPath const & taskId)
```

Реализация для этой записи пока не установлена.

<a id="sym-775527"></a>

## TF_DECLARE_REF_PTRS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskControllerSceneIndex.h, строка 33 · prototype

```
TF_DECLARE_REF_PTRS(HdRetainedSceneIndex)
```

[Одноимённые определения макроса](macros.md#macro-1865)

<a id="sym-775528"></a>

## TF_DECLARE_REF_PTRS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskControllerSceneIndex.h, строка 34 · prototype

```
TF_DECLARE_REF_PTRS(HdxTaskControllerSceneIndex)
```

[Одноимённые определения макроса](macros.md#macro-1865)

<a id="sym-775529"></a>

## HdxTaskControllerSceneIndex::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskControllerSceneIndex.h, строка 75 · prototype

```
HDX_API HdxTaskControllerSceneIndexRefPtr HdxTaskControllerSceneIndex::New(const Parameters & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-775530"></a>

## HdxTaskControllerSceneIndex::~HdxTaskControllerSceneIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskControllerSceneIndex.h, строка 78 · prototype

```
HDX_API HdxTaskControllerSceneIndex::~HdxTaskControllerSceneIndex()
```

Реализация для этой записи пока не установлена.

<a id="sym-775531"></a>

## HdxTaskControllerSceneIndex::GetPrim

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskControllerSceneIndex.h, строка 81 · prototype

```
HDX_API HdSceneIndexPrim HdxTaskControllerSceneIndex::GetPrim(const SdfPath & primPath) const
```

Реализация для этой записи пока не установлена.

<a id="sym-775532"></a>

## HdxTaskControllerSceneIndex::GetChildPrimPaths

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskControllerSceneIndex.h, строка 84 · prototype

```
HDX_API SdfPathVector HdxTaskControllerSceneIndex::GetChildPrimPaths(const SdfPath & primPath) const
```

Реализация для этой записи пока не установлена.

<a id="sym-775533"></a>

## HdxTaskControllerSceneIndex::GetRenderingTaskPaths

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskControllerSceneIndex.h, строка 93 · prototype

```
HDX_API SdfPathVector HdxTaskControllerSceneIndex::GetRenderingTaskPaths() const
```

Реализация для этой записи пока не установлена.

<a id="sym-775534"></a>

## HdxTaskControllerSceneIndex::GetPickingTaskPaths

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskControllerSceneIndex.h, строка 98 · prototype

```
HDX_API SdfPathVector HdxTaskControllerSceneIndex::GetPickingTaskPaths() const
```

Реализация для этой записи пока не установлена.

<a id="sym-775535"></a>

## HdxTaskControllerSceneIndex::GetRenderBufferPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskControllerSceneIndex.h, строка 104 · prototype

```
HDX_API SdfPath HdxTaskControllerSceneIndex::GetRenderBufferPath(const TfToken & aovName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-775536"></a>

## HdxTaskControllerSceneIndex::SetCollection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskControllerSceneIndex.h, строка 111 · prototype

```
HDX_API void HdxTaskControllerSceneIndex::SetCollection(const HdRprimCollection & collection)
```

Реализация для этой записи пока не установлена.

<a id="sym-775537"></a>

## HdxTaskControllerSceneIndex::SetRenderParams

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskControllerSceneIndex.h, строка 118 · prototype

```
HDX_API void HdxTaskControllerSceneIndex::SetRenderParams(const HdxRenderTaskParams & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-775538"></a>

## HdxTaskControllerSceneIndex::SetRenderTags

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskControllerSceneIndex.h, строка 125 · prototype

```
HDX_API void HdxTaskControllerSceneIndex::SetRenderTags(const TfTokenVector & renderTags)
```

Реализация для этой записи пока не установлена.

<a id="sym-775539"></a>

## HdxTaskControllerSceneIndex::SetRenderOutputs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskControllerSceneIndex.h, строка 134 · prototype

```
HDX_API void HdxTaskControllerSceneIndex::SetRenderOutputs(const TfTokenVector & aovNames)
```

Реализация для этой записи пока не установлена.

<a id="sym-775540"></a>

## HdxTaskControllerSceneIndex::SetViewportRenderOutput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskControllerSceneIndex.h, строка 139 · prototype

```
HDX_API void HdxTaskControllerSceneIndex::SetViewportRenderOutput(TfToken const & aovName)
```

Реализация для этой записи пока не установлена.

<a id="sym-775541"></a>

## HdxTaskControllerSceneIndex::SetRenderOutputSettings

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskControllerSceneIndex.h, строка 143 · prototype

```
HDX_API void HdxTaskControllerSceneIndex::SetRenderOutputSettings(TfToken const & aovName,const HdAovDescriptor & desc)
```

Реализация для этой записи пока не установлена.

<a id="sym-775542"></a>

## HdxTaskControllerSceneIndex::GetRenderOutputSettings

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskControllerSceneIndex.h, строка 148 · prototype

```
HDX_API HdAovDescriptor HdxTaskControllerSceneIndex::GetRenderOutputSettings(const TfToken & aovName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-775543"></a>

## HdxTaskControllerSceneIndex::SetPresentationOutput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskControllerSceneIndex.h, строка 156 · prototype

```
HDX_API void HdxTaskControllerSceneIndex::SetPresentationOutput(const TfToken & api,const VtValue & framebuffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-775544"></a>

## HdxTaskControllerSceneIndex::SetLightingState

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskControllerSceneIndex.h, строка 165 · prototype

```
HDX_API void HdxTaskControllerSceneIndex::SetLightingState(GlfSimpleLightingContextPtr const & src)
```

Реализация для этой записи пока не установлена.

<a id="sym-775545"></a>

## HdxTaskControllerSceneIndex::SetRenderBufferSize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskControllerSceneIndex.h, строка 174 · prototype

```
HDX_API void HdxTaskControllerSceneIndex::SetRenderBufferSize(const GfVec2i & size)
```

Реализация для этой записи пока не установлена.

<a id="sym-775546"></a>

## HdxTaskControllerSceneIndex::SetFraming

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskControllerSceneIndex.h, строка 180 · prototype

```
HDX_API void HdxTaskControllerSceneIndex::SetFraming(const CameraUtilFraming & framing)
```

Реализация для этой записи пока не установлена.

<a id="sym-775547"></a>

## HdxTaskControllerSceneIndex::SetOverrideWindowPolicy

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskControllerSceneIndex.h, строка 186 · prototype

```
HDX_API void HdxTaskControllerSceneIndex::SetOverrideWindowPolicy(const std::optional<CameraUtilConformWindowPolicy> & policy)
```

Реализация для этой записи пока не установлена.

<a id="sym-775548"></a>

## HdxTaskControllerSceneIndex::SetCameraPath

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskControllerSceneIndex.h, строка 192 · prototype

```
HDX_API void HdxTaskControllerSceneIndex::SetCameraPath(const SdfPath & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-775549"></a>

## HdxTaskControllerSceneIndex::SetRenderViewport

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskControllerSceneIndex.h, строка 198 · prototype

```
HDX_API void HdxTaskControllerSceneIndex::SetRenderViewport(const GfVec4d & viewport)
```

Реализация для этой записи пока не установлена.

<a id="sym-775550"></a>

## HdxTaskControllerSceneIndex::SetFreeCameraMatrices

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskControllerSceneIndex.h, строка 204 · prototype

```
HDX_API void HdxTaskControllerSceneIndex::SetFreeCameraMatrices(const GfMatrix4d & viewMatrix,const GfMatrix4d & projectionMatrix)
```

Реализация для этой записи пока не установлена.

<a id="sym-775551"></a>

## HdxTaskControllerSceneIndex::SetFreeCameraClipPlanes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskControllerSceneIndex.h, строка 209 · prototype

```
HDX_API void HdxTaskControllerSceneIndex::SetFreeCameraClipPlanes(const std::vector<GfVec4d> & clipPlanes)
```

Реализация для этой записи пока не установлена.

<a id="sym-775552"></a>

## HdxTaskControllerSceneIndex::SetEnableSelection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskControllerSceneIndex.h, строка 216 · prototype

```
HDX_API void HdxTaskControllerSceneIndex::SetEnableSelection(bool enable)
```

Реализация для этой записи пока не установлена.

<a id="sym-775553"></a>

## HdxTaskControllerSceneIndex::SetSelectionColor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskControllerSceneIndex.h, строка 220 · prototype

```
HDX_API void HdxTaskControllerSceneIndex::SetSelectionColor(const GfVec4f & color)
```

Реализация для этой записи пока не установлена.

<a id="sym-775554"></a>

## HdxTaskControllerSceneIndex::SetSelectionLocateColor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskControllerSceneIndex.h, строка 224 · prototype

```
HDX_API void HdxTaskControllerSceneIndex::SetSelectionLocateColor(const GfVec4f & color)
```

Реализация для этой записи пока не установлена.

<a id="sym-775555"></a>

## HdxTaskControllerSceneIndex::SetSelectionEnableOutline

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskControllerSceneIndex.h, строка 229 · prototype

```
HDX_API void HdxTaskControllerSceneIndex::SetSelectionEnableOutline(bool enableOutline)
```

Реализация для этой записи пока не установлена.

<a id="sym-775556"></a>

## HdxTaskControllerSceneIndex::SetSelectionOutlineRadius

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskControllerSceneIndex.h, строка 235 · prototype

```
HDX_API void HdxTaskControllerSceneIndex::SetSelectionOutlineRadius(unsigned int radius)
```

Реализация для этой записи пока не установлена.

<a id="sym-775557"></a>

## HdxTaskControllerSceneIndex::SetEnableShadows

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskControllerSceneIndex.h, строка 242 · prototype

```
HDX_API void HdxTaskControllerSceneIndex::SetEnableShadows(bool enable)
```

Реализация для этой записи пока не установлена.

<a id="sym-775558"></a>

## HdxTaskControllerSceneIndex::SetShadowParams

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskControllerSceneIndex.h, строка 247 · prototype

```
HDX_API void HdxTaskControllerSceneIndex::SetShadowParams(const HdxShadowTaskParams & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-775559"></a>

## HdxTaskControllerSceneIndex::SetColorCorrectionParams

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskControllerSceneIndex.h, строка 254 · prototype

```
HDX_API void HdxTaskControllerSceneIndex::SetColorCorrectionParams(const HdxColorCorrectionTaskParams & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-775560"></a>

## HdxTaskControllerSceneIndex::SetBBoxParams

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskControllerSceneIndex.h, строка 261 · prototype

```
HDX_API void HdxTaskControllerSceneIndex::SetBBoxParams(const HdxBoundingBoxTaskParams & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-775561"></a>

## HdxTaskControllerSceneIndex::SetEnablePresentation

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskControllerSceneIndex.h, строка 270 · prototype

```
HDX_API void HdxTaskControllerSceneIndex::SetEnablePresentation(bool enabled)
```

Реализация для этой записи пока не установлена.

<a id="sym-775562"></a>

## HdxTaskControllerSceneIndex::HdxTaskControllerSceneIndex

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskControllerSceneIndex.h, строка 273 · prototype

```
HdxTaskControllerSceneIndex::HdxTaskControllerSceneIndex(const Parameters & params)
```

Реализация для этой записи пока не установлена.

<a id="sym-775563"></a>

## HdxTaskControllerSceneIndex::_IsForStorm

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskControllerSceneIndex.h, строка 275 · prototype

```
bool HdxTaskControllerSceneIndex::_IsForStorm() const
```

Реализация для этой записи пока не установлена.

<a id="sym-775564"></a>

## HdxTaskControllerSceneIndex::_RunGpuAovTasks

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskControllerSceneIndex.h, строка 276 · prototype

```
bool HdxTaskControllerSceneIndex::_RunGpuAovTasks() const
```

Реализация для этой записи пока не установлена.

<a id="sym-775565"></a>

## HdxTaskControllerSceneIndex::_CreateStormTasks

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskControllerSceneIndex.h, строка 278 · prototype

```
void HdxTaskControllerSceneIndex::_CreateStormTasks()
```

Реализация для этой записи пока не установлена.

<a id="sym-775566"></a>

## HdxTaskControllerSceneIndex::_CreateGenericTasks

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskControllerSceneIndex.h, строка 279 · prototype

```
void HdxTaskControllerSceneIndex::_CreateGenericTasks()
```

Реализация для этой записи пока не установлена.

<a id="sym-775567"></a>

## HdxTaskControllerSceneIndex::_GetRenderingTaskPathsForStorm

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskControllerSceneIndex.h, строка 281 · prototype

```
SdfPathVector HdxTaskControllerSceneIndex::_GetRenderingTaskPathsForStorm() const
```

Реализация для этой записи пока не установлена.

<a id="sym-775568"></a>

## HdxTaskControllerSceneIndex::_GetRenderingTaskPathsForGenericRenderer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskControllerSceneIndex.h, строка 282 · prototype

```
SdfPathVector HdxTaskControllerSceneIndex::_GetRenderingTaskPathsForGenericRenderer() const
```

Реализация для этой записи пока не установлена.

<a id="sym-775569"></a>

## HdxTaskControllerSceneIndex::_RenderBufferDimensions

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskControllerSceneIndex.h, строка 284 · prototype

```
GfVec3i HdxTaskControllerSceneIndex::_RenderBufferDimensions() const
```

Реализация для этой записи пока не установлена.

<a id="sym-775570"></a>

## HdxTaskControllerSceneIndex::_SetRenderOutputs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskControllerSceneIndex.h, строка 286 · prototype

```
void HdxTaskControllerSceneIndex::_SetRenderOutputs(const TfTokenVector & aovNames)
```

Реализация для этой записи пока не установлена.

<a id="sym-775571"></a>

## HdxTaskControllerSceneIndex::_SetCameraFramingForTasks

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskControllerSceneIndex.h, строка 287 · prototype

```
void HdxTaskControllerSceneIndex::_SetCameraFramingForTasks()
```

Реализация для этой записи пока не установлена.

<a id="sym-775572"></a>

## HdxTaskControllerSceneIndex::_SetRenderBufferSize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskControllerSceneIndex.h, строка 288 · prototype

```
void HdxTaskControllerSceneIndex::_SetRenderBufferSize()
```

Реализация для этой записи пока не установлена.

<a id="sym-775573"></a>

## HdxTaskControllerSceneIndex::_SetSimpleLightTaskParams

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskControllerSceneIndex.h, строка 289 · prototype

```
void HdxTaskControllerSceneIndex::_SetSimpleLightTaskParams(GlfSimpleLightingContextPtr const & src)
```

Реализация для этой записи пока не установлена.

<a id="sym-775574"></a>

## HdxTaskControllerSceneIndex::_SetLights

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskControllerSceneIndex.h, строка 290 · prototype

```
void HdxTaskControllerSceneIndex::_SetLights(const GlfSimpleLightVector & lights)
```

Реализация для этой записи пока не установлена.

<a id="sym-775575"></a>

## HdxTaskControllerSceneIndex::_Observer::_Observer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskControllerSceneIndex.h, строка 314 · function

```
HdxTaskControllerSceneIndex::_Observer::_Observer(HdxTaskControllerSceneIndex * const owner)
```

AST · строки 314–315

```
315 Инициализирует — : _owner(owner)
315 Пустое тело функции.
```

<a id="sym-775576"></a>

## HdxTaskControllerSceneIndex::_Observer::PrimsAdded

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskControllerSceneIndex.h, строка 318 · prototype

```
HDX_API void HdxTaskControllerSceneIndex::_Observer::PrimsAdded(const HdSceneIndexBase & sender,const AddedPrimEntries & entries)
```

Реализация для этой записи пока не установлена.

<a id="sym-775577"></a>

## HdxTaskControllerSceneIndex::_Observer::PrimsRemoved

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskControllerSceneIndex.h, строка 323 · prototype

```
HDX_API void HdxTaskControllerSceneIndex::_Observer::PrimsRemoved(const HdSceneIndexBase & sender,const RemovedPrimEntries & entries)
```

Реализация для этой записи пока не установлена.

<a id="sym-775578"></a>

## HdxTaskControllerSceneIndex::_Observer::PrimsDirtied

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskControllerSceneIndex.h, строка 328 · prototype

```
HDX_API void HdxTaskControllerSceneIndex::_Observer::PrimsDirtied(const HdSceneIndexBase & sender,const DirtiedPrimEntries & entries)
```

Реализация для этой записи пока не установлена.

<a id="sym-775579"></a>

## HdxTaskControllerSceneIndex::_Observer::PrimsRenamed

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/taskControllerSceneIndex.h, строка 333 · prototype

```
HDX_API void HdxTaskControllerSceneIndex::_Observer::PrimsRenamed(const HdSceneIndexBase & sender,const RenamedPrimEntries & entries)
```

Реализация для этой записи пока не установлена.

<a id="sym-775580"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/tokens.h, строка 52 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_PUBLIC_TOKENS(HdxTokens,HDX_API,HDX_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-775581"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/tokens.h, строка 76 · prototype

```
TF_DECLARE_PUBLIC_TOKENS(HdxPrimitiveTokens,HDX_API,HDX_PRIMITIVE_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-775582"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/tokens.h, строка 90 · prototype

```
TF_DECLARE_PUBLIC_TOKENS(HdxRenderTagTokens,HDX_API,HDX_RENDERTAG_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-775583"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/tokens.h, строка 97 · prototype

```
TF_DECLARE_PUBLIC_TOKENS(HdxColorCorrectionTokens,HDX_API,HDX_COLOR_CORRECTION_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-775584"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/tokens.h, строка 109 · prototype

```
TF_DECLARE_PUBLIC_TOKENS(HdxColorChannelTokens,HDX_API,HDX_COLOR_CHANNEL_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-775585"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/tokens.h, строка 123 · prototype

```
TF_DECLARE_PUBLIC_TOKENS(HdxAovTokens,HDX_API,HDX_AOV_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-775586"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/tokens.h, строка 156 · prototype

```
TF_DECLARE_PUBLIC_TOKENS(HdxSimpleLightTaskTokens,HDX_API,HDX_SIMPLELIGHTTASK_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-775587"></a>

## operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/types.h, строка 31 · prototype

```
HDX_API bool operator ==(const HdxShaderInputs & lhs,const HdxShaderInputs & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-775588"></a>

## operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/types.h, строка 33 · prototype

```
HDX_API bool operator !=(const HdxShaderInputs & lhs,const HdxShaderInputs & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-775589"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/types.h, строка 35 · prototype

```
HDX_API std::ostream & operator <<(std::ostream & out,const HdxShaderInputs & pv)
```

Реализация для этой записи пока не установлена.

<a id="sym-775590"></a>

## HdxGetHioFormat

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/types.h, строка 39 · prototype

```
HDX_API HioFormat HdxGetHioFormat(HgiFormat hgiFormat)
```

Реализация для этой записи пока не установлена.

<a id="sym-775591"></a>

## HdxVisualizeAovTask::HdxVisualizeAovTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/visualizeAovTask.h, строка 51 · prototype

```
HDX_API HdxVisualizeAovTask::HdxVisualizeAovTask(HdSceneDelegate * delegate,SdfPath const & id)
```

Реализация для этой записи пока не установлена.

<a id="sym-775592"></a>

## HdxVisualizeAovTask::~HdxVisualizeAovTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/visualizeAovTask.h, строка 54 · prototype

```
HDX_API HdxVisualizeAovTask::~HdxVisualizeAovTask()
```

Реализация для этой записи пока не установлена.

<a id="sym-775593"></a>

## HdxVisualizeAovTask::Prepare

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/visualizeAovTask.h, строка 57 · prototype

```
HDX_API void HdxVisualizeAovTask::Prepare(HdTaskContext * ctx,HdRenderIndex * renderIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-775594"></a>

## HdxVisualizeAovTask::Execute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/visualizeAovTask.h, строка 61 · prototype

```
HDX_API void HdxVisualizeAovTask::Execute(HdTaskContext * ctx)
```

Реализация для этой записи пока не установлена.

<a id="sym-775595"></a>

## HdxVisualizeAovTask::_Sync

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/visualizeAovTask.h, строка 65 · prototype

```
HDX_API void HdxVisualizeAovTask::_Sync(HdSceneDelegate * delegate,HdTaskContext * ctx,HdDirtyBits * dirtyBits)
```

Реализация для этой записи пока не установлена.

<a id="sym-775596"></a>

## HdxVisualizeAovTask::HdxVisualizeAovTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/visualizeAovTask.h, строка 79 · prototype

```
HdxVisualizeAovTask::HdxVisualizeAovTask()
```

Явное объявление · строки 79–79

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-775597"></a>

## HdxVisualizeAovTask::HdxVisualizeAovTask

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/visualizeAovTask.h, строка 80 · prototype

```
HdxVisualizeAovTask::HdxVisualizeAovTask(const HdxVisualizeAovTask &)
```

Явное объявление · строки 80–80

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-775598"></a>

## HdxVisualizeAovTask::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/visualizeAovTask.h, строка 81 · prototype

```
HdxVisualizeAovTask & HdxVisualizeAovTask::operator =(const HdxVisualizeAovTask &)
```

Явное объявление · строки 81–81

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-775599"></a>

## HdxVisualizeAovTask::_UpdateVizKernel

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/visualizeAovTask.h, строка 85 · prototype

```
bool HdxVisualizeAovTask::_UpdateVizKernel(TfToken const & aovName)
```

Комментарий исходника

```
Returns true if the enum member was updated, indicating that the kernel
to be used has changed.
```

<a id="sym-775600"></a>

## HdxVisualizeAovTask::_GetTextureIdentifierForShader

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/visualizeAovTask.h, строка 88 · prototype

```
TfToken const & HdxVisualizeAovTask::_GetTextureIdentifierForShader() const
```

Комментарий исходника

```
Returns a token used in sampling the texture based on the kernel used.
```

<a id="sym-775601"></a>

## HdxVisualizeAovTask::_GetFragmentMixin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/visualizeAovTask.h, строка 91 · prototype

```
TfToken const & HdxVisualizeAovTask::_GetFragmentMixin() const
```

Комментарий исходника

```
Returns the fragment shader mixin based on the kernel used.
```

<a id="sym-775602"></a>

## HdxVisualizeAovTask::_CreateShaderResources

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/visualizeAovTask.h, строка 95 · prototype

```
bool HdxVisualizeAovTask::_CreateShaderResources(HgiTextureDesc const & inputAovTextureDesc)
```

Комментарий исходника

```
------------- Hgi resource creation/deletion utilities ------------------
Utility function to create the GL program for color correction
```

<a id="sym-775603"></a>

## HdxVisualizeAovTask::_CreateBufferResources

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/visualizeAovTask.h, строка 98 · prototype

```
bool HdxVisualizeAovTask::_CreateBufferResources()
```

Комментарий исходника

```
Utility function to create buffer resources.
```

<a id="sym-775604"></a>

## HdxVisualizeAovTask::_CreateResourceBindings

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/visualizeAovTask.h, строка 101 · prototype

```
bool HdxVisualizeAovTask::_CreateResourceBindings(HgiTextureHandle const & inputAovTexture)
```

Комментарий исходника

```
Utility to create resource bindings
```

<a id="sym-775605"></a>

## HdxVisualizeAovTask::_CreatePipeline

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/visualizeAovTask.h, строка 104 · prototype

```
bool HdxVisualizeAovTask::_CreatePipeline(HgiTextureDesc const & outputTextureDesc)
```

Комментарий исходника

```
Utility to create a pipeline
```

<a id="sym-775606"></a>

## HdxVisualizeAovTask::_CreateSampler

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/visualizeAovTask.h, строка 107 · prototype

```
bool HdxVisualizeAovTask::_CreateSampler(HgiTextureDesc const & inputAovTextureDesc)
```

Комментарий исходника

```
Utility to create a texture sampler
```

<a id="sym-775607"></a>

## HdxVisualizeAovTask::_CreateOutputTexture

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/visualizeAovTask.h, строка 110 · prototype

```
bool HdxVisualizeAovTask::_CreateOutputTexture(GfVec3i const & dimensions)
```

Комментарий исходника

```
Create texture to write the colorized results into.
```

<a id="sym-775608"></a>

## HdxVisualizeAovTask::_DestroyShaderProgram

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/visualizeAovTask.h, строка 113 · prototype

```
void HdxVisualizeAovTask::_DestroyShaderProgram()
```

Комментарий исходника

```
Destroy shader program and the shader functions it holds.
```

<a id="sym-775609"></a>

## HdxVisualizeAovTask::_PrintCompileErrors

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/visualizeAovTask.h, строка 116 · prototype

```
void HdxVisualizeAovTask::_PrintCompileErrors()
```

Комментарий исходника

```
Print shader compile errors.
```

<a id="sym-775610"></a>

## HdxVisualizeAovTask::_UpdateMinMaxDepth

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/visualizeAovTask.h, строка 120 · prototype

```
void HdxVisualizeAovTask::_UpdateMinMaxDepth(HgiTextureHandle const & inputAovTexture)
```

Комментарий исходника

```
Readback the depth AOV on the CPU to update min, max values.
```

<a id="sym-775611"></a>

## HdxVisualizeAovTask::_ApplyVisualizationKernel

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/visualizeAovTask.h, строка 123 · prototype

```
void HdxVisualizeAovTask::_ApplyVisualizationKernel(HgiTextureHandle const & outputTexture)
```

Комментарий исходника

```
Execute the appropriate kernel and update the task context 'color' entry.
```

<a id="sym-775612"></a>

## HdxVisualizeAovTaskParams::HdxVisualizeAovTaskParams

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/visualizeAovTask.h, строка 156 · prototype

```
HDX_API HdxVisualizeAovTaskParams::HdxVisualizeAovTaskParams()
```

Реализация для этой записи пока не установлена.

<a id="sym-775613"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/visualizeAovTask.h, строка 163 · prototype

```
HDX_API std::ostream & operator <<(std::ostream & out,const HdxVisualizeAovTaskParams & pv)
```

Реализация для этой записи пока не установлена.

<a id="sym-775614"></a>

## operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/visualizeAovTask.h, строка 165 · prototype

```
HDX_API bool operator ==(const HdxVisualizeAovTaskParams & lhs,const HdxVisualizeAovTaskParams & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-775615"></a>

## operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hdx/visualizeAovTask.h, строка 168 · prototype

```
HDX_API bool operator !=(const HdxVisualizeAovTaskParams & lhs,const HdxVisualizeAovTaskParams & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-775616"></a>

## HfPluginBase::~HfPluginBase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hf/pluginBase.h, строка 26 · prototype

```
HF_API HfPluginBase::~HfPluginBase()
```

Реализация для этой записи пока не установлена.

<a id="sym-775617"></a>

## HfPluginBase::HfPluginBase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hf/pluginBase.h, строка 31 · prototype

```
HF_API HfPluginBase::HfPluginBase()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-775618"></a>

## HfPluginBase::HfPluginBase

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hf/pluginBase.h, строка 37 · prototype

```
HfPluginBase::HfPluginBase(const HfPluginBase &)
```

Явное объявление · строки 37–37

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-775619"></a>

## HfPluginBase::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hf/pluginBase.h, строка 38 · prototype

```
HfPluginBase & HfPluginBase::operator =(const HfPluginBase &)
```

Явное объявление · строки 38–38

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-775620"></a>

## HfPluginRegistry::GetPluginDescs

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hf/pluginRegistry.h, строка 63 · prototype

```
HF_API void HfPluginRegistry::GetPluginDescs(HfPluginDescVector * plugins)
```

Реализация для этой записи пока не установлена.

<a id="sym-775621"></a>

## HfPluginRegistry::GetPluginDesc

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hf/pluginRegistry.h, строка 70 · prototype

```
HF_API bool HfPluginRegistry::GetPluginDesc(const TfToken & pluginId,HfPluginDesc * desc)
```

Реализация для этой записи пока не установлена.

<a id="sym-775622"></a>

## HfPluginRegistry::AddPluginReference

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hf/pluginRegistry.h, строка 76 · prototype

```
HF_API void HfPluginRegistry::AddPluginReference(HfPluginBase * plugin)
```

Реализация для этой записи пока не установлена.

<a id="sym-775623"></a>

## HfPluginRegistry::ReleasePlugin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hf/pluginRegistry.h, строка 83 · prototype

```
HF_API void HfPluginRegistry::ReleasePlugin(HfPluginBase * plugin)
```

Реализация для этой записи пока не установлена.

<a id="sym-775624"></a>

## HfPluginRegistry::IsRegisteredPlugin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hf/pluginRegistry.h, строка 90 · prototype

```
HF_API bool HfPluginRegistry::IsRegisteredPlugin(const TfToken & pluginId)
```

Реализация для этой записи пока не установлена.

<a id="sym-775625"></a>

## HfPluginRegistry::GetPluginId

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hf/pluginRegistry.h, строка 93 · prototype

```
HF_API TfToken HfPluginRegistry::GetPluginId(const HfPluginBase * plugin) const
```

Реализация для этой записи пока не установлена.

<a id="sym-775626"></a>

## HfPluginRegistry::HfPluginRegistry

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hf/pluginRegistry.h, строка 104 · prototype

```
HF_API HfPluginRegistry::HfPluginRegistry(const TfType & pluginBaseType)
```

Реализация для этой записи пока не установлена.

<a id="sym-775627"></a>

## HfPluginRegistry::~HfPluginRegistry

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hf/pluginRegistry.h, строка 106 · prototype

```
HF_API HfPluginRegistry::~HfPluginRegistry()
```

Реализация для этой записи пока не установлена.

<a id="sym-775628"></a>

## HfPluginRegistry::GetPlugin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hf/pluginRegistry.h, строка 113 · prototype

```
HF_API HfPluginBase * HfPluginRegistry::GetPlugin(const TfToken & pluginId)
```

Реализация для этой записи пока не установлена.

<a id="sym-775629"></a>

## HfPluginRegistry::Define

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hf/pluginRegistry.h, строка 125 · prototype

```
void HfPluginRegistry::Define()
```

[Разбор связанной реализации](symbols-0776.md#sym-775639)

Комментарий исходника

```

Entry point for registering a types implementation.
T is the plugin being registered.
PluginBaseType is the HfPluginBase derived class
that specifies the API (the same one the TfType is for in
the constructor).

Bases optionally specifies other classes that T is derived from.
```

<a id="sym-775630"></a>

## HfPluginRegistry::_CollectAdditionalMetadata

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hf/pluginRegistry.h, строка 130 · prototype

```
HF_API void HfPluginRegistry::_CollectAdditionalMetadata(const PlugRegistry & plugRegistry,const TfType & pluginType)
```

Реализация для этой записи пока не установлена.

<a id="sym-775631"></a>

## HfPluginRegistry::_CreatePlugin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hf/pluginRegistry.h, строка 145 · prototype

```
HfPluginBase * HfPluginRegistry::_CreatePlugin()
```

[Разбор связанной реализации](symbols-0776.md#sym-775638)

<a id="sym-775632"></a>

## HfPluginRegistry::_SetFactory

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hf/pluginRegistry.h, строка 148 · prototype

```
HF_API void HfPluginRegistry::_SetFactory(TfType & type,_FactoryFn & func)
```

Реализация для этой записи пока не установлена.

<a id="sym-775633"></a>

## HfPluginRegistry::_DiscoverPlugins

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hf/pluginRegistry.h, строка 163 · prototype

```
void HfPluginRegistry::_DiscoverPlugins()
```

Комментарий исходника

```
Use the Plug system to discover plugins from the meta data.
```

<a id="sym-775634"></a>

## HfPluginRegistry::_GetEntryForPlugin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hf/pluginRegistry.h, строка 166 · prototype

```
Hf_PluginEntry * HfPluginRegistry::_GetEntryForPlugin(HfPluginBase * plugin)
```

Комментарий исходника

```
Find the plugin entry for the given plugin object.
```

<a id="sym-775635"></a>

## HfPluginRegistry::HfPluginRegistry

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hf/pluginRegistry.h, строка 171 · prototype

```
HfPluginRegistry::HfPluginRegistry()
```

Явное объявление · строки 171–171

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-775636"></a>

## HfPluginRegistry::HfPluginRegistry

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hf/pluginRegistry.h, строка 172 · prototype

```
HfPluginRegistry::HfPluginRegistry(const HfPluginRegistry &)
```

Явное объявление · строки 172–172

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-775637"></a>

## HfPluginRegistry::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hf/pluginRegistry.h, строка 173 · prototype

```
HfPluginRegistry & HfPluginRegistry::operator =(const HfPluginRegistry &)
```

Явное объявление · строки 173–173

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-775638"></a>

## HfPluginRegistry::_CreatePlugin

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hf/pluginRegistry.h, строка 178 · function

```
HfPluginBase * HfPluginRegistry::_CreatePlugin()
```

AST · строки 178–182

```
180 Вызывает HF_MALLOC_TAG_FUNCTION()
181 Возвращает new T
```

<a id="sym-775639"></a>

## HfPluginRegistry::Define

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hf/pluginRegistry.h, строка 187 · function

```
void HfPluginRegistry::Define()
```

AST · строки 187–194

```
189 Объявляет — TfType type = TfType::Define<T, TfType::Bases<PluginBaseType, Bases...> >();
192 Объявляет — _FactoryFn func = &_CreatePlugin<T>;
193 Вызывает _SetFactory(type, func)
```

<a id="sym-775640"></a>

## HgiAttachmentDesc::HgiAttachmentDesc

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/attachmentDesc.h, строка 50 · function

```
HgiAttachmentDesc::HgiAttachmentDesc()
```

AST · строки 50–66

```
51 Инициализирует — : format(HgiFormatInvalid) , usage(0) , loadOp(HgiAttachmentLoadOpLoad) , storeOp(HgiAttachmentStoreOpStore) , clearValue(0) , colorMask(HgiColorMaskRed | HgiColorMaskGreen | HgiColorMaskBlue | HgiColorMaskAlpha) , blendEnabled(false) , srcColorBlendFactor(HgiBlendFactorZero) , dstColorBlendFactor(HgiBlendFactorZero) , colorBlendOp(HgiBlendOpAdd) , srcAlphaBlendFactor(HgiBlendFactorZero) , dstAlphaBlendFactor(HgiBlendFactorZero) , alphaBlendOp(HgiBlendOpAdd) , blendConstantColor(0.0f, 0.0f, 0.0f, 0.0f)
66 Пустое тело функции.
```

<a id="sym-775641"></a>

## operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/attachmentDesc.h, строка 87 · prototype

```
HGI_API bool operator ==(const HgiAttachmentDesc & lhs,const HgiAttachmentDesc & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-775642"></a>

## operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/attachmentDesc.h, строка 92 · prototype

```
HGI_API bool operator !=(const HgiAttachmentDesc & lhs,const HgiAttachmentDesc & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-775643"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/attachmentDesc.h, строка 97 · prototype

```
HGI_API std::ostream & operator <<(std::ostream & out,const HgiAttachmentDesc & attachment)
```

Реализация для этой записи пока не установлена.

<a id="sym-775644"></a>

## HgiBlitCmds::~HgiBlitCmds

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/blitCmds.h, строка 41 · prototype

```
HGI_API HgiBlitCmds::~HgiBlitCmds()
```

Реализация для этой записи пока не установлена.

<a id="sym-775645"></a>

## HgiBlitCmds::PushDebugGroup

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/blitCmds.h, строка 45 · prototype

```
HGI_API void HgiBlitCmds::PushDebugGroup(const char * label,const GfVec4f & color=s_blitDebugColor)
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-775646"></a>

## HgiBlitCmds::PopDebugGroup

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/blitCmds.h, строка 50 · prototype

```
HGI_API void HgiBlitCmds::PopDebugGroup()
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-775647"></a>

## HgiBlitCmds::InsertDebugMarker

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/blitCmds.h, строка 54 · prototype

```
HGI_API void HgiBlitCmds::InsertDebugMarker(const char * label,const GfVec4f & color=s_markerDebugColor)
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-775648"></a>

## HgiBlitCmds::CopyTextureGpuToCpu

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/blitCmds.h, строка 62 · prototype

```
HGI_API void HgiBlitCmds::CopyTextureGpuToCpu(HgiTextureGpuToCpuOp const & copyOp)
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-775649"></a>

## HgiBlitCmds::CopyTextureCpuToGpu

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/blitCmds.h, строка 66 · prototype

```
HGI_API void HgiBlitCmds::CopyTextureCpuToGpu(HgiTextureCpuToGpuOp const & copyOp)
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-775650"></a>

## HgiBlitCmds::CopyBufferGpuToGpu

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/blitCmds.h, строка 70 · prototype

```
HGI_API void HgiBlitCmds::CopyBufferGpuToGpu(HgiBufferGpuToGpuOp const & copyOp)
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-775651"></a>

## HgiBlitCmds::CopyBufferCpuToGpu

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/blitCmds.h, строка 75 · prototype

```
HGI_API void HgiBlitCmds::CopyBufferCpuToGpu(HgiBufferCpuToGpuOp const & copyOp)
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-775652"></a>

## HgiBlitCmds::CopyBufferGpuToCpu

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/blitCmds.h, строка 81 · prototype

```
HGI_API void HgiBlitCmds::CopyBufferGpuToCpu(HgiBufferGpuToCpuOp const & copyOp)
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-775653"></a>

## HgiBlitCmds::CopyTextureToBuffer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/blitCmds.h, строка 85 · prototype

```
HGI_API void HgiBlitCmds::CopyTextureToBuffer(HgiTextureToBufferOp const & copyOp)
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-775654"></a>

## HgiBlitCmds::CopyBufferToTexture

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/blitCmds.h, строка 89 · prototype

```
HGI_API void HgiBlitCmds::CopyBufferToTexture(HgiBufferToTextureOp const & copyOp)
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-775655"></a>

## HgiBlitCmds::GenerateMipMaps

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/blitCmds.h, строка 93 · prototype

```
HGI_API void HgiBlitCmds::GenerateMipMaps(HgiTextureHandle const & texture)
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-775656"></a>

## HgiBlitCmds::FillBuffer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/blitCmds.h, строка 97 · prototype

```
HGI_API void HgiBlitCmds::FillBuffer(HgiBufferHandle const & buffer,uint8_t value)
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-775657"></a>

## HgiBlitCmds::InsertMemoryBarrier

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/blitCmds.h, строка 102 · prototype

```
HGI_API void HgiBlitCmds::InsertMemoryBarrier(HgiMemoryBarrier barrier)
```

Явное объявление · строки 102–102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-775658"></a>

## HgiBlitCmds::HgiBlitCmds

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/blitCmds.h, строка 106 · prototype

```
HGI_API HgiBlitCmds::HgiBlitCmds()
```

Реализация для этой записи пока не установлена.

<a id="sym-775659"></a>

## HgiBlitCmds::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/blitCmds.h, строка 109 · prototype

```
HgiBlitCmds & HgiBlitCmds::operator =(const HgiBlitCmds &)
```

Явное объявление · строки 109–109

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-775660"></a>

## HgiBlitCmds::HgiBlitCmds

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/blitCmds.h, строка 110 · prototype

```
HgiBlitCmds::HgiBlitCmds(const HgiBlitCmds &)
```

Явное объявление · строки 110–110

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-775661"></a>

## HgiTextureGpuToCpuOp::HgiTextureGpuToCpuOp

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/blitCmdsOps.h, строка 52 · function

```
HgiTextureGpuToCpuOp::HgiTextureGpuToCpuOp()
```

AST · строки 52–59

```
53 Инициализирует — : gpuSourceTexture() , sourceTexelOffset(GfVec3i(0)) , mipLevel(0) , cpuDestinationBuffer(nullptr) , destinationByteOffset(0) , destinationBufferByteSize(0)
59 Пустое тело функции.
```

<a id="sym-775662"></a>

## HgiTextureCpuToGpuOp::HgiTextureCpuToGpuOp

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/blitCmdsOps.h, строка 95 · function

```
HgiTextureCpuToGpuOp::HgiTextureCpuToGpuOp()
```

AST · строки 95–101

```
96 Инициализирует — : cpuSourceBuffer(nullptr) , bufferByteSize(0) , destinationTexelOffset(GfVec3i(0)) , mipLevel(0) , gpuDestinationTexture()
101 Пустое тело функции.
```

<a id="sym-775663"></a>

## HgiBufferGpuToGpuOp::HgiBufferGpuToGpuOp

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/blitCmdsOps.h, строка 135 · function

```
HgiBufferGpuToGpuOp::HgiBufferGpuToGpuOp()
```

AST · строки 135–141

```
136 Инициализирует — : gpuSourceBuffer() , sourceByteOffset(0) , byteSize(0) , gpuDestinationBuffer() , destinationByteOffset(0)
141 Пустое тело функции.
```

<a id="sym-775664"></a>

## HgiBufferCpuToGpuOp::HgiBufferCpuToGpuOp

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/blitCmdsOps.h, строка 175 · function

```
HgiBufferCpuToGpuOp::HgiBufferCpuToGpuOp()
```

AST · строки 175–181

```
176 Инициализирует — : cpuSourceBuffer(nullptr) , sourceByteOffset(0) , gpuDestinationBuffer() , destinationByteOffset(0) , byteSize(0)
181 Пустое тело функции.
```

<a id="sym-775665"></a>

## HgiBufferGpuToCpuOp::HgiBufferGpuToCpuOp

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/blitCmdsOps.h, строка 215 · function

```
HgiBufferGpuToCpuOp::HgiBufferGpuToCpuOp()
```

AST · строки 215–221

```
216 Инициализирует — : gpuSourceBuffer() , sourceByteOffset(0) , byteSize(0) , cpuDestinationBuffer() , destinationByteOffset(0)
221 Пустое тело функции.
```

<a id="sym-775666"></a>

## HgiTextureToBufferOp::HgiTextureToBufferOp

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/blitCmdsOps.h, строка 255 · function

```
HgiTextureToBufferOp::HgiTextureToBufferOp()
```

AST · строки 255–262

```
256 Инициализирует — : gpuSourceTexture() , sourceTexelOffset(GfVec3i(0)) , mipLevel(0) , gpuDestinationBuffer() , destinationByteOffset(0) , byteSize(0)
262 Пустое тело функции.
```

<a id="sym-775667"></a>

## HgiBufferToTextureOp::HgiBufferToTextureOp

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/blitCmdsOps.h, строка 299 · function

```
HgiBufferToTextureOp::HgiBufferToTextureOp()
```

AST · строки 299–306

```
300 Инициализирует — : gpuSourceBuffer() , sourceByteOffset(0) , gpuDestinationTexture() , destinationTexelOffset(GfVec3i(0)) , mipLevel(0) , byteSize(0)
306 Пустое тело функции.
```

<a id="sym-775668"></a>

## HgiBufferDesc::HgiBufferDesc

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/buffer.h, строка 48 · function

```
HGI_API HgiBufferDesc::HgiBufferDesc()
```

AST · строки 48–53

```
49 Инициализирует — : usage(HgiBufferUsageUniform) , byteSize(0) , vertexStride(0) , initialData(nullptr)
53 Пустое тело функции.
```

<a id="sym-775669"></a>

## operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/buffer.h, строка 63 · prototype

```
HGI_API bool operator ==(const HgiBufferDesc & lhs,const HgiBufferDesc & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-775670"></a>

## operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/buffer.h, строка 68 · prototype

```
HGI_API bool operator !=(const HgiBufferDesc & lhs,const HgiBufferDesc & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-775671"></a>

## HgiBuffer::~HgiBuffer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/buffer.h, строка 85 · prototype

```
HGI_API HgiBuffer::~HgiBuffer()
```

Реализация для этой записи пока не установлена.

<a id="sym-775672"></a>

## HgiBuffer::GetDescriptor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/buffer.h, строка 89 · prototype

```
HGI_API HgiBufferDesc const & HgiBuffer::GetDescriptor() const
```

Реализация для этой записи пока не установлена.

<a id="sym-775673"></a>

## HgiBuffer::GetByteSizeOfResource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/buffer.h, строка 94 · prototype

```
HGI_API size_t HgiBuffer::GetByteSizeOfResource() const
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-775674"></a>

## HgiBuffer::GetRawResource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/buffer.h, строка 108 · prototype

```
HGI_API uint64_t HgiBuffer::GetRawResource() const
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-775675"></a>

## HgiBuffer::GetCPUStagingAddress

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/buffer.h, строка 120 · prototype

```
HGI_API void * HgiBuffer::GetCPUStagingAddress()
```

Явное объявление · строки 120–120

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-775676"></a>

## HgiBuffer::HgiBuffer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/buffer.h, строка 124 · prototype

```
HGI_API HgiBuffer::HgiBuffer(HgiBufferDesc const & desc)
```

Реализация для этой записи пока не установлена.

<a id="sym-775677"></a>

## HgiBuffer::HgiBuffer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/buffer.h, строка 129 · prototype

```
HgiBuffer::HgiBuffer()
```

Явное объявление · строки 129–129

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-775678"></a>

## HgiBuffer::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/buffer.h, строка 130 · prototype

```
HgiBuffer & HgiBuffer::operator =(const HgiBuffer &)
```

Явное объявление · строки 130–130

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-775679"></a>

## HgiBuffer::HgiBuffer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/buffer.h, строка 131 · prototype

```
HgiBuffer::HgiBuffer(const HgiBuffer &)
```

Явное объявление · строки 131–131

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-775680"></a>

## HgiCapabilities::~HgiCapabilities

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/capabilities.h, строка 26 · prototype

```
HGI_API HgiCapabilities::~HgiCapabilities()
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-775681"></a>

## HgiCapabilities::IsSet

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/capabilities.h, строка 28 · function

```
bool HgiCapabilities::IsSet(HgiDeviceCapabilities mask) const
```

AST · строки 28–30

```
29 Возвращает (_flags & mask) != 0
```

<a id="sym-775682"></a>

## HgiCapabilities::GetAPIVersion

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/capabilities.h, строка 33 · prototype

```
HGI_API int HgiCapabilities::GetAPIVersion() const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-775683"></a>

## HgiCapabilities::GetShaderVersion

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/capabilities.h, строка 36 · prototype

```
HGI_API int HgiCapabilities::GetShaderVersion() const
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-775684"></a>

## HgiCapabilities::GetMaxUniformBlockSize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/capabilities.h, строка 39 · function

```
HGI_API size_t HgiCapabilities::GetMaxUniformBlockSize() const
```

AST · строки 39–41

```
40 Возвращает _maxUniformBlockSize
```

<a id="sym-775685"></a>

## HgiCapabilities::GetMaxShaderStorageBlockSize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/capabilities.h, строка 44 · function

```
HGI_API size_t HgiCapabilities::GetMaxShaderStorageBlockSize() const
```

AST · строки 44–46

```
45 Возвращает _maxShaderStorageBlockSize
```

<a id="sym-775686"></a>

## HgiCapabilities::GetUniformBufferOffsetAlignment

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/capabilities.h, строка 49 · function

```
HGI_API size_t HgiCapabilities::GetUniformBufferOffsetAlignment() const
```

AST · строки 49–51

```
50 Возвращает _uniformBufferOffsetAlignment
```

<a id="sym-775687"></a>

## HgiCapabilities::GetMaxClipDistances

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/capabilities.h, строка 54 · function

```
HGI_API size_t HgiCapabilities::GetMaxClipDistances() const
```

AST · строки 54–56

```
55 Возвращает _maxClipDistances
```

<a id="sym-775688"></a>

## HgiCapabilities::GetPageSizeAlignment

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/capabilities.h, строка 59 · function

```
HGI_API size_t HgiCapabilities::GetPageSizeAlignment() const
```

AST · строки 59–61

```
60 Возвращает _pageSizeAlignment
```

<a id="sym-775689"></a>

## HgiCapabilities::HgiCapabilities

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/capabilities.h, строка 64 · function

```
HgiCapabilities::HgiCapabilities()
```

AST · строки 64–71

```
65 Инициализирует — : _maxUniformBlockSize(0) , _maxShaderStorageBlockSize(0) , _uniformBufferOffsetAlignment(0) , _maxClipDistances(0) , _pageSizeAlignment(1) , _flags(0)
71 Пустое тело функции.
```

<a id="sym-775690"></a>

## HgiCapabilities::_SetFlag

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/capabilities.h, строка 73 · function

```
void HgiCapabilities::_SetFlag(HgiDeviceCapabilities mask,bool value)
```

AST · строки 73–79

```
74 Если (value)
75   Обновляет _flags операцией |= с mask
76 Иначе
77   Обновляет _flags операцией &= с ~mask
```

<a id="sym-775691"></a>

## HgiCapabilities::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/capabilities.h, строка 88 · prototype

```
HgiCapabilities & HgiCapabilities::operator =(const HgiCapabilities &)
```

Явное объявление · строки 88–88

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-775692"></a>

## HgiCapabilities::HgiCapabilities

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/capabilities.h, строка 89 · prototype

```
HgiCapabilities::HgiCapabilities(const HgiCapabilities &)
```

Явное объявление · строки 89–89

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-775693"></a>

## HgiCmds::~HgiCmds

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/cmds.h, строка 32 · prototype

```
HGI_API HgiCmds::~HgiCmds()
```

Реализация для этой записи пока не установлена.

<a id="sym-775694"></a>

## HgiCmds::IsSubmitted

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/cmds.h, строка 36 · prototype

```
HGI_API bool HgiCmds::IsSubmitted() const
```

Реализация для этой записи пока не установлена.

<a id="sym-775695"></a>

## HgiCmds::HgiCmds

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/cmds.h, строка 42 · prototype

```
HGI_API HgiCmds::HgiCmds()
```

Реализация для этой записи пока не установлена.

<a id="sym-775696"></a>

## HgiCmds::_Submit

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/cmds.h, строка 48 · prototype

```
HGI_API bool HgiCmds::_Submit(Hgi * hgi,HgiSubmitWaitType wait)
```

Реализация для этой записи пока не установлена.

<a id="sym-775697"></a>

## HgiCmds::_SetSubmitted

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/cmds.h, строка 52 · prototype

```
HGI_API void HgiCmds::_SetSubmitted()
```

Реализация для этой записи пока не установлена.

<a id="sym-775698"></a>

## HgiCmds::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/cmds.h, строка 63 · prototype

```
HgiCmds & HgiCmds::operator =(const HgiCmds &)
```

Явное объявление · строки 63–63

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-775699"></a>

## HgiCmds::HgiCmds

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/cmds.h, строка 64 · prototype

```
HgiCmds::HgiCmds(const HgiCmds &)
```

Явное объявление · строки 64–64

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-775700"></a>

## HgiComputeCmds::~HgiComputeCmds

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/computeCmds.h, строка 32 · prototype

```
HGI_API HgiComputeCmds::~HgiComputeCmds()
```

Реализация для этой записи пока не установлена.

<a id="sym-775701"></a>

## HgiComputeCmds::PushDebugGroup

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/computeCmds.h, строка 36 · prototype

```
HGI_API void HgiComputeCmds::PushDebugGroup(const char * label,const GfVec4f & color=s_computeDebugColor)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-775702"></a>

## HgiComputeCmds::PopDebugGroup

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/computeCmds.h, строка 41 · prototype

```
HGI_API void HgiComputeCmds::PopDebugGroup()
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-775703"></a>

## HgiComputeCmds::InsertDebugMarker

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/computeCmds.h, строка 45 · prototype

```
HGI_API void HgiComputeCmds::InsertDebugMarker(const char * label,const GfVec4f & color=s_markerDebugColor)
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-775704"></a>

## HgiComputeCmds::BindPipeline

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/computeCmds.h, строка 54 · prototype

```
HGI_API void HgiComputeCmds::BindPipeline(HgiComputePipelineHandle pipeline)
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-775705"></a>

## HgiComputeCmds::BindResources

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/computeCmds.h, строка 60 · prototype

```
HGI_API void HgiComputeCmds::BindResources(HgiResourceBindingsHandle resources)
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-775706"></a>

## HgiComputeCmds::SetConstantValues

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/computeCmds.h, строка 71 · prototype

```
HGI_API void HgiComputeCmds::SetConstantValues(HgiComputePipelineHandle pipeline,uint32_t bindIndex,uint32_t byteSize,const void * data)
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-775707"></a>

## HgiComputeCmds::Dispatch

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/computeCmds.h, строка 80 · prototype

```
HGI_API void HgiComputeCmds::Dispatch(int dimX,int dimY)
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-775708"></a>

## HgiComputeCmds::InsertMemoryBarrier

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/computeCmds.h, строка 85 · prototype

```
HGI_API void HgiComputeCmds::InsertMemoryBarrier(HgiMemoryBarrier barrier)
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-775709"></a>

## HgiComputeCmds::GetDispatchMethod

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/computeCmds.h, строка 89 · prototype

```
HGI_API HgiComputeDispatch HgiComputeCmds::GetDispatchMethod() const
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-775710"></a>

## HgiComputeCmds::HgiComputeCmds

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/computeCmds.h, строка 93 · prototype

```
HGI_API HgiComputeCmds::HgiComputeCmds()
```

Реализация для этой записи пока не установлена.

<a id="sym-775711"></a>

## HgiComputeCmds::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/computeCmds.h, строка 96 · prototype

```
HgiComputeCmds & HgiComputeCmds::operator =(const HgiComputeCmds &)
```

Явное объявление · строки 96–96

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-775712"></a>

## HgiComputeCmds::HgiComputeCmds

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/computeCmds.h, строка 97 · prototype

```
HgiComputeCmds::HgiComputeCmds(const HgiComputeCmds &)
```

Явное объявление · строки 97–97

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-775713"></a>

## HgiComputeCmdsDesc::HgiComputeCmdsDesc

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/computeCmdsDesc.h, строка 29 · prototype

```
HGI_API HgiComputeCmdsDesc::HgiComputeCmdsDesc()
```

Реализация для этой записи пока не установлена.

<a id="sym-775714"></a>

## operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/computeCmdsDesc.h, строка 35 · prototype

```
HGI_API bool operator ==(const HgiComputeCmdsDesc & lhs,const HgiComputeCmdsDesc & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-775715"></a>

## operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/computeCmdsDesc.h, строка 40 · prototype

```
HGI_API bool operator !=(const HgiComputeCmdsDesc & lhs,const HgiComputeCmdsDesc & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-775716"></a>

## HgiComputeShaderConstantsDesc::HgiComputeShaderConstantsDesc

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/computePipeline.h, строка 36 · prototype

```
HGI_API HgiComputeShaderConstantsDesc::HgiComputeShaderConstantsDesc()
```

Реализация для этой записи пока не установлена.

<a id="sym-775717"></a>

## operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/computePipeline.h, строка 42 · prototype

```
HGI_API bool operator ==(const HgiComputeShaderConstantsDesc & lhs,const HgiComputeShaderConstantsDesc & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-775718"></a>

## operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/computePipeline.h, строка 47 · prototype

```
HGI_API bool operator !=(const HgiComputeShaderConstantsDesc & lhs,const HgiComputeShaderConstantsDesc & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-775719"></a>

## HgiComputePipelineDesc::HgiComputePipelineDesc

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/computePipeline.h, строка 65 · prototype

```
HGI_API HgiComputePipelineDesc::HgiComputePipelineDesc()
```

Реализация для этой записи пока не установлена.

<a id="sym-775720"></a>

## operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/computePipeline.h, строка 73 · prototype

```
HGI_API bool operator ==(const HgiComputePipelineDesc & lhs,const HgiComputePipelineDesc & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-775721"></a>

## operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/computePipeline.h, строка 78 · prototype

```
HGI_API bool operator !=(const HgiComputePipelineDesc & lhs,const HgiComputePipelineDesc & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-775722"></a>

## HgiComputePipeline::~HgiComputePipeline

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/computePipeline.h, строка 96 · prototype

```
HGI_API HgiComputePipeline::~HgiComputePipeline()
```

Реализация для этой записи пока не установлена.

<a id="sym-775723"></a>

## HgiComputePipeline::GetDescriptor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/computePipeline.h, строка 100 · prototype

```
HGI_API HgiComputePipelineDesc const & HgiComputePipeline::GetDescriptor() const
```

Реализация для этой записи пока не установлена.

<a id="sym-775724"></a>

## HgiComputePipeline::HgiComputePipeline

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/computePipeline.h, строка 104 · prototype

```
HGI_API HgiComputePipeline::HgiComputePipeline(HgiComputePipelineDesc const & desc)
```

Реализация для этой записи пока не установлена.

<a id="sym-775725"></a>

## HgiComputePipeline::HgiComputePipeline

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/computePipeline.h, строка 109 · prototype

```
HgiComputePipeline::HgiComputePipeline()
```

Явное объявление · строки 109–109

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-775726"></a>

## HgiComputePipeline::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/computePipeline.h, строка 110 · prototype

```
HgiComputePipeline & HgiComputePipeline::operator =(const HgiComputePipeline &)
```

Явное объявление · строки 110–110

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-775727"></a>

## HgiComputePipeline::HgiComputePipeline

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/computePipeline.h, строка 111 · prototype

```
HgiComputePipeline::HgiComputePipeline(const HgiComputePipeline &)
```

Явное объявление · строки 111–111

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-775728"></a>

## TF_DEBUG_CODES

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/debugCodes.h, строка 18 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DEBUG_CODES(HGI_DEBUG_DEVICE_CAPABILITIES,HGI_DEBUG_INSTANCE_CREATION,HGI_DEBUG_IS_SUPPORTED)
```

[Одноимённые определения макроса](macros.md#macro-1863)

<a id="sym-775729"></a>

## HgiGraphicsCmds::~HgiGraphicsCmds

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/graphicsCmds.h, строка 34 · prototype

```
HGI_API HgiGraphicsCmds::~HgiGraphicsCmds()
```

Реализация для этой записи пока не установлена.

<a id="sym-775730"></a>

## HgiGraphicsCmds::PushDebugGroup

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/graphicsCmds.h, строка 38 · prototype

```
HGI_API void HgiGraphicsCmds::PushDebugGroup(const char * label,const GfVec4f & color=s_graphicsDebugColor)
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-775731"></a>

## HgiGraphicsCmds::PopDebugGroup

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/graphicsCmds.h, строка 43 · prototype

```
HGI_API void HgiGraphicsCmds::PopDebugGroup()
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-775732"></a>

## HgiGraphicsCmds::InsertDebugMarker

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/graphicsCmds.h, строка 47 · prototype

```
HGI_API void HgiGraphicsCmds::InsertDebugMarker(const char * label,const GfVec4f & color=s_markerDebugColor)
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-775733"></a>

## HgiGraphicsCmds::SetViewport

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/graphicsCmds.h, строка 53 · prototype

```
HGI_API void HgiGraphicsCmds::SetViewport(GfVec4i const & vp)
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-775734"></a>

## HgiGraphicsCmds::SetScissor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/graphicsCmds.h, строка 58 · prototype

```
HGI_API void HgiGraphicsCmds::SetScissor(GfVec4i const & sc)
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-775735"></a>

## HgiGraphicsCmds::BindPipeline

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/graphicsCmds.h, строка 65 · prototype

```
HGI_API void HgiGraphicsCmds::BindPipeline(HgiGraphicsPipelineHandle pipeline)
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-775736"></a>

## HgiGraphicsCmds::BindResources

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/graphicsCmds.h, строка 71 · prototype

```
HGI_API void HgiGraphicsCmds::BindResources(HgiResourceBindingsHandle resources)
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-775737"></a>

## HgiGraphicsCmds::SetConstantValues

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/graphicsCmds.h, строка 84 · prototype

```
HGI_API void HgiGraphicsCmds::SetConstantValues(HgiGraphicsPipelineHandle pipeline,HgiShaderStage stages,uint32_t bindIndex,uint32_t byteSize,const void * data)
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-775738"></a>

## HgiGraphicsCmds::BindVertexBuffers

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/graphicsCmds.h, строка 93 · prototype

```
HGI_API void HgiGraphicsCmds::BindVertexBuffers(HgiVertexBufferBindingVector const & bindings)
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-775739"></a>

## HgiGraphicsCmds::Draw

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/graphicsCmds.h, строка 105 · prototype

```
HGI_API void HgiGraphicsCmds::Draw(uint32_t vertexCount,uint32_t baseVertex,uint32_t instanceCount,uint32_t baseInstance)
```

Явное объявление · строки 105–105

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-775740"></a>

## HgiGraphicsCmds::DrawIndirect

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/graphicsCmds.h, строка 126 · prototype

```
HGI_API void HgiGraphicsCmds::DrawIndirect(HgiBufferHandle const & drawParameterBuffer,uint32_t drawBufferByteOffset,uint32_t drawCount,uint32_t stride)
```

Явное объявление · строки 126–126

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-775741"></a>

## HgiGraphicsCmds::DrawIndexed

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/graphicsCmds.h, строка 144 · prototype

```
HGI_API void HgiGraphicsCmds::DrawIndexed(HgiBufferHandle const & indexBuffer,uint32_t indexCount,uint32_t indexBufferByteOffset,uint32_t baseVertex,uint32_t instanceCount,uint32_t baseInstance)
```

Явное объявление · строки 144–144

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-775742"></a>

## HgiGraphicsCmds::DrawIndexedIndirect

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/graphicsCmds.h, строка 182 · prototype

```
HGI_API void HgiGraphicsCmds::DrawIndexedIndirect(HgiBufferHandle const & indexBuffer,HgiBufferHandle const & drawParameterBuffer,uint32_t drawBufferByteOffset,uint32_t drawCount,uint32_t stride,std::vector<uint32_t> const & drawParameterBufferUInt32,uint32_t patchBaseVertexByteOffset)
```

Явное объявление · строки 182–182

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-775743"></a>

## HgiGraphicsCmds::InsertMemoryBarrier

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/graphicsCmds.h, строка 194 · prototype

```
HGI_API void HgiGraphicsCmds::InsertMemoryBarrier(HgiMemoryBarrier barrier)
```

Явное объявление · строки 194–194

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-775744"></a>

## HgiGraphicsCmds::HgiGraphicsCmds

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/graphicsCmds.h, строка 198 · prototype

```
HGI_API HgiGraphicsCmds::HgiGraphicsCmds()
```

Реализация для этой записи пока не установлена.

<a id="sym-775745"></a>

## HgiGraphicsCmds::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/graphicsCmds.h, строка 201 · prototype

```
HgiGraphicsCmds & HgiGraphicsCmds::operator =(const HgiGraphicsCmds &)
```

Явное объявление · строки 201–201

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-775746"></a>

## HgiGraphicsCmds::HgiGraphicsCmds

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/graphicsCmds.h, строка 202 · prototype

```
HgiGraphicsCmds::HgiGraphicsCmds(const HgiGraphicsCmds &)
```

Явное объявление · строки 202–202

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-775747"></a>

## HgiGraphicsCmdsDesc::HgiGraphicsCmdsDesc

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/graphicsCmdsDesc.h, строка 46 · function

```
HgiGraphicsCmdsDesc::HgiGraphicsCmdsDesc()
```

AST · строки 46–53

```
47 Инициализирует — : colorAttachmentDescs() , depthAttachmentDesc() , colorTextures() , colorResolveTextures() , depthTexture() , depthResolveTexture()
53 Пустое тело функции.
```

<a id="sym-775748"></a>

## HgiGraphicsCmdsDesc::HasAttachments

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/graphicsCmdsDesc.h, строка 55 · function

```
bool HgiGraphicsCmdsDesc::HasAttachments() const
```

AST · строки 55–57

```
56 Возвращает !colorAttachmentDescs.empty() || depthTexture
```

<a id="sym-775749"></a>

## operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/graphicsCmdsDesc.h, строка 70 · prototype

```
HGI_API bool operator ==(const HgiGraphicsCmdsDesc & lhs,const HgiGraphicsCmdsDesc & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-775750"></a>

## operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/graphicsCmdsDesc.h, строка 75 · prototype

```
HGI_API bool operator !=(const HgiGraphicsCmdsDesc & lhs,const HgiGraphicsCmdsDesc & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-775751"></a>

## operator <<

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/graphicsCmdsDesc.h, строка 80 · prototype

```
HGI_API std::ostream & operator <<(std::ostream & out,const HgiGraphicsCmdsDesc & desc)
```

Реализация для этой записи пока не установлена.

<a id="sym-775752"></a>

## HgiVertexAttributeDesc::HgiVertexAttributeDesc

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/graphicsPipeline.h, строка 43 · prototype

```
HGI_API HgiVertexAttributeDesc::HgiVertexAttributeDesc()
```

Реализация для этой записи пока не установлена.

<a id="sym-775753"></a>

## operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/graphicsPipeline.h, строка 52 · prototype

```
HGI_API bool operator ==(const HgiVertexAttributeDesc & lhs,const HgiVertexAttributeDesc & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-775754"></a>

## operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/graphicsPipeline.h, строка 57 · prototype

```
HGI_API bool operator !=(const HgiVertexAttributeDesc & lhs,const HgiVertexAttributeDesc & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-775755"></a>

## HgiVertexBufferDesc::HgiVertexBufferDesc

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/graphicsPipeline.h, строка 80 · prototype

```
HGI_API HgiVertexBufferDesc::HgiVertexBufferDesc()
```

Реализация для этой записи пока не установлена.

<a id="sym-775756"></a>

## operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/graphicsPipeline.h, строка 90 · prototype

```
HGI_API bool operator ==(const HgiVertexBufferDesc & lhs,const HgiVertexBufferDesc & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-775757"></a>

## operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/graphicsPipeline.h, строка 95 · prototype

```
HGI_API bool operator !=(const HgiVertexBufferDesc & lhs,const HgiVertexBufferDesc & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-775758"></a>

## HgiMultiSampleState::HgiMultiSampleState

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/graphicsPipeline.h, строка 121 · prototype

```
HGI_API HgiMultiSampleState::HgiMultiSampleState()
```

Реализация для этой записи пока не установлена.

<a id="sym-775759"></a>

## operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/graphicsPipeline.h, строка 130 · prototype

```
HGI_API bool operator ==(const HgiMultiSampleState & lhs,const HgiMultiSampleState & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-775760"></a>

## operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/graphicsPipeline.h, строка 135 · prototype

```
HGI_API bool operator !=(const HgiMultiSampleState & lhs,const HgiMultiSampleState & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-775761"></a>

## HgiRasterizationState::HgiRasterizationState

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/graphicsPipeline.h, строка 170 · prototype

```
HGI_API HgiRasterizationState::HgiRasterizationState()
```

Реализация для этой записи пока не установлена.

<a id="sym-775762"></a>

## operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/graphicsPipeline.h, строка 184 · prototype

```
HGI_API bool operator ==(const HgiRasterizationState & lhs,const HgiRasterizationState & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-775763"></a>

## operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/graphicsPipeline.h, строка 189 · prototype

```
HGI_API bool operator !=(const HgiRasterizationState & lhs,const HgiRasterizationState & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-775764"></a>

## HgiStencilState::HgiStencilState

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/graphicsPipeline.h, строка 219 · prototype

```
HGI_API HgiStencilState::HgiStencilState()
```

Реализация для этой записи пока не установлена.

<a id="sym-775765"></a>

## operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/graphicsPipeline.h, строка 231 · prototype

```
HGI_API bool operator ==(const HgiStencilState & lhs,const HgiStencilState & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-775766"></a>

## operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/graphicsPipeline.h, строка 236 · prototype

```
HGI_API bool operator !=(const HgiStencilState & lhs,const HgiStencilState & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-775767"></a>

## HgiDepthStencilState::HgiDepthStencilState

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/graphicsPipeline.h, строка 272 · prototype

```
HGI_API HgiDepthStencilState::HgiDepthStencilState()
```

Реализация для этой записи пока не установлена.

<a id="sym-775768"></a>

## operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/graphicsPipeline.h, строка 288 · prototype

```
HGI_API bool operator ==(const HgiDepthStencilState & lhs,const HgiDepthStencilState & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-775769"></a>

## operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/graphicsPipeline.h, строка 293 · prototype

```
HGI_API bool operator !=(const HgiDepthStencilState & lhs,const HgiDepthStencilState & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-775770"></a>

## HgiGraphicsShaderConstantsDesc::HgiGraphicsShaderConstantsDesc

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/graphicsPipeline.h, строка 310 · prototype

```
HGI_API HgiGraphicsShaderConstantsDesc::HgiGraphicsShaderConstantsDesc()
```

Реализация для этой записи пока не установлена.

<a id="sym-775771"></a>

## operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/graphicsPipeline.h, строка 317 · prototype

```
HGI_API bool operator ==(const HgiGraphicsShaderConstantsDesc & lhs,const HgiGraphicsShaderConstantsDesc & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-775772"></a>

## operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/graphicsPipeline.h, строка 322 · prototype

```
HGI_API bool operator !=(const HgiGraphicsShaderConstantsDesc & lhs,const HgiGraphicsShaderConstantsDesc & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-775773"></a>

## HgiTessellationLevel::HgiTessellationLevel

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/graphicsPipeline.h, строка 329 · prototype

```
HGI_API HgiTessellationLevel::HgiTessellationLevel()
```

Реализация для этой записи пока не установлена.

<a id="sym-775774"></a>

## HgiTessellationState::HgiTessellationState

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/graphicsPipeline.h, строка 363 · prototype

```
HGI_API HgiTessellationState::HgiTessellationState()
```

Реализация для этой записи пока не установлена.

<a id="sym-775775"></a>

## HgiGraphicsPipelineDesc::HgiGraphicsPipelineDesc

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/graphicsPipeline.h, строка 405 · prototype

```
HGI_API HgiGraphicsPipelineDesc::HgiGraphicsPipelineDesc()
```

Реализация для этой записи пока не установлена.

<a id="sym-775776"></a>

## operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/graphicsPipeline.h, строка 422 · prototype

```
HGI_API bool operator ==(const HgiGraphicsPipelineDesc & lhs,const HgiGraphicsPipelineDesc & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-775777"></a>

## operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/graphicsPipeline.h, строка 427 · prototype

```
HGI_API bool operator !=(const HgiGraphicsPipelineDesc & lhs,const HgiGraphicsPipelineDesc & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-775778"></a>

## HgiGraphicsPipeline::~HgiGraphicsPipeline

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/graphicsPipeline.h, строка 446 · prototype

```
HGI_API HgiGraphicsPipeline::~HgiGraphicsPipeline()
```

Реализация для этой записи пока не установлена.

<a id="sym-775779"></a>

## HgiGraphicsPipeline::GetDescriptor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/graphicsPipeline.h, строка 450 · prototype

```
HGI_API HgiGraphicsPipelineDesc const & HgiGraphicsPipeline::GetDescriptor() const
```

Реализация для этой записи пока не установлена.

<a id="sym-775780"></a>

## HgiGraphicsPipeline::HgiGraphicsPipeline

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/graphicsPipeline.h, строка 454 · prototype

```
HGI_API HgiGraphicsPipeline::HgiGraphicsPipeline(HgiGraphicsPipelineDesc const & desc)
```

Реализация для этой записи пока не установлена.

<a id="sym-775781"></a>

## HgiGraphicsPipeline::HgiGraphicsPipeline

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/graphicsPipeline.h, строка 459 · prototype

```
HgiGraphicsPipeline::HgiGraphicsPipeline()
```

Явное объявление · строки 459–459

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-775782"></a>

## HgiGraphicsPipeline::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/graphicsPipeline.h, строка 460 · prototype

```
HgiGraphicsPipeline & HgiGraphicsPipeline::operator =(const HgiGraphicsPipeline &)
```

Явное объявление · строки 460–460

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-775783"></a>

## HgiGraphicsPipeline::HgiGraphicsPipeline

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/graphicsPipeline.h, строка 461 · prototype

```
HgiGraphicsPipeline::HgiGraphicsPipeline(const HgiGraphicsPipeline &)
```

Явное объявление · строки 461–461

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-775784"></a>

## HgiHandle::HgiHandle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/handle.h, строка 35 · function

```
HgiHandle::HgiHandle()
```

AST · строки 35–35

```
35 Инициализирует — : _ptr(nullptr), _id(0)
35 Пустое тело функции.
```

<a id="sym-775785"></a>

## HgiHandle::HgiHandle

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/handle.h, строка 36 · function

```
HgiHandle::HgiHandle(T * obj,uint64_t id)
```

AST · строки 36–36

```
36 Инициализирует — : _ptr(obj), _id(id)
36 Пустое тело функции.
```

<a id="sym-775786"></a>

## HgiHandle::Get

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/handle.h, строка 39 · function

```
T * HgiHandle::Get() const
```

AST · строки 39–41

```
40 Возвращает _ptr
```

<a id="sym-775787"></a>

## HgiHandle::GetId

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/handle.h, строка 43 · function

```
uint64_t HgiHandle::GetId() const
```

AST · строки 43–45

```
44 Возвращает _id
```

<a id="sym-775788"></a>

## HgiHandle::operator bool

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/handle.h, строка 48 · function

```
HgiHandle::operator bool() const
```

Результат определяет оператор != для левого операнда _ptr и правого операнда nullptr.

Границы Ctags · строки 48–48

```
48 Возвращает _ptr!=nullptr
```

<a id="sym-775789"></a>

## HgiHandle::operator ->

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/handle.h, строка 51 · function

```
T * HgiHandle::operator ->() const
```

AST · строки 51–51

```
51 Возвращает _ptr
```

<a id="sym-775790"></a>

## HgiHandle::operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/handle.h, строка 53 · function

```
bool HgiHandle::operator ==(const HgiHandle & other) const
```

Результат определяет оператор == для левого операнда _id и правого операнда other._id.

AST · строки 53–55

```
54 Возвращает _id == other._id
```

<a id="sym-775791"></a>

## HgiHandle::operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/handle.h, строка 57 · function

```
bool HgiHandle::operator !=(const HgiHandle & other) const
```

AST · строки 57–59

```
58 Возвращает !(*this == other)
```

<a id="sym-775792"></a>

## Hgi::Hgi

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/hgi.h, строка 98 · prototype

```
HGI_API Hgi::Hgi()
```

Реализация для этой записи пока не установлена.

<a id="sym-775793"></a>

## Hgi::~Hgi

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/hgi.h, строка 101 · prototype

```
HGI_API Hgi::~Hgi()
```

Реализация для этой записи пока не установлена.

<a id="sym-775794"></a>

## Hgi::SubmitCmds

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/hgi.h, строка 112 · prototype

```
HGI_API void Hgi::SubmitCmds(HgiCmds * cmds,HgiSubmitWaitType wait=HgiSubmitWaitTypeNoWait)
```

Реализация для этой записи пока не установлена.

<a id="sym-775795"></a>

## Hgi::GetPlatformDefaultHgi

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/hgi.h, строка 118 · prototype

```
HGI_API Hgi * Hgi::GetPlatformDefaultHgi()
```

Реализация для этой записи пока не установлена.

<a id="sym-775796"></a>

## Hgi::CreatePlatformDefaultHgi

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/hgi.h, строка 126 · prototype

```
HGI_API HgiUniquePtr Hgi::CreatePlatformDefaultHgi()
```

Реализация для этой записи пока не установлена.

<a id="sym-775797"></a>

## Hgi::CreateNamedHgi

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/hgi.h, строка 142 · prototype

```
HGI_API HgiUniquePtr Hgi::CreateNamedHgi(const TfToken & hgiToken)
```

Реализация для этой записи пока не установлена.

<a id="sym-775798"></a>

## Hgi::IsBackendSupported

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/hgi.h, строка 147 · prototype

```
HGI_API bool Hgi::IsBackendSupported() const
```

Явное объявление · строки 147–147

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-775799"></a>

## Hgi::IsSupported

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/hgi.h, строка 159 · prototype

```
HGI_API bool Hgi::IsSupported(const TfToken & hgiToken=TfToken ())
```

Реализация для этой записи пока не установлена.

<a id="sym-775800"></a>

## Hgi::CreateGraphicsCmds

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/hgi.h, строка 168 · prototype

```
HGI_API HgiGraphicsCmdsUniquePtr Hgi::CreateGraphicsCmds(HgiGraphicsCmdsDesc const & desc)
```

Явное объявление · строки 168–168

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-775801"></a>

## Hgi::CreateBlitCmds

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/hgi.h, строка 178 · prototype

```
HGI_API HgiBlitCmdsUniquePtr Hgi::CreateBlitCmds()
```

Явное объявление · строки 178–178

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-775802"></a>

## Hgi::CreateComputeCmds

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/hgi.h, строка 187 · prototype

```
HGI_API HgiComputeCmdsUniquePtr Hgi::CreateComputeCmds(HgiComputeCmdsDesc const & desc)
```

Явное объявление · строки 187–187

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-775803"></a>

## Hgi::CreateTexture

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/hgi.h, строка 193 · prototype

```
HGI_API HgiTextureHandle Hgi::CreateTexture(HgiTextureDesc const & desc)
```

Явное объявление · строки 193–193

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-775804"></a>

## Hgi::DestroyTexture

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/hgi.h, строка 198 · prototype

```
HGI_API void Hgi::DestroyTexture(HgiTextureHandle * texHandle)
```

Явное объявление · строки 198–198

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-775805"></a>

## Hgi::CreateTextureView

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/hgi.h, строка 206 · prototype

```
HGI_API HgiTextureViewHandle Hgi::CreateTextureView(HgiTextureViewDesc const & desc)
```

Явное объявление · строки 206–206

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-775806"></a>

## Hgi::DestroyTextureView

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/hgi.h, строка 214 · prototype

```
HGI_API void Hgi::DestroyTextureView(HgiTextureViewHandle * viewHandle)
```

Явное объявление · строки 214–214

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-775807"></a>

## Hgi::CreateSampler

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/hgi.h, строка 219 · prototype

```
HGI_API HgiSamplerHandle Hgi::CreateSampler(HgiSamplerDesc const & desc)
```

Явное объявление · строки 219–219

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-775808"></a>

## Hgi::DestroySampler

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/hgi.h, строка 224 · prototype

```
HGI_API void Hgi::DestroySampler(HgiSamplerHandle * smpHandle)
```

Явное объявление · строки 224–224

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-775809"></a>

## Hgi::CreateBuffer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/hgi.h, строка 229 · prototype

```
HGI_API HgiBufferHandle Hgi::CreateBuffer(HgiBufferDesc const & desc)
```

Явное объявление · строки 229–229

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-775810"></a>

## Hgi::DestroyBuffer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/hgi.h, строка 234 · prototype

```
HGI_API void Hgi::DestroyBuffer(HgiBufferHandle * bufHandle)
```

Явное объявление · строки 234–234

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-775811"></a>

## Hgi::CreateShaderFunction

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/hgi.h, строка 239 · prototype

```
HGI_API HgiShaderFunctionHandle Hgi::CreateShaderFunction(HgiShaderFunctionDesc const & desc)
```

Явное объявление · строки 239–239

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-775812"></a>

## Hgi::DestroyShaderFunction

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/hgi.h, строка 245 · prototype

```
HGI_API void Hgi::DestroyShaderFunction(HgiShaderFunctionHandle * shaderFunctionHandle)
```

Явное объявление · строки 245–245

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-775813"></a>

## Hgi::CreateShaderProgram

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/hgi.h, строка 251 · prototype

```
HGI_API HgiShaderProgramHandle Hgi::CreateShaderProgram(HgiShaderProgramDesc const & desc)
```

Явное объявление · строки 251–251

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-775814"></a>

## Hgi::DestroyShaderProgram

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/hgi.h, строка 259 · prototype

```
HGI_API void Hgi::DestroyShaderProgram(HgiShaderProgramHandle * shaderProgramHandle)
```

Явное объявление · строки 259–259

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-775815"></a>

## Hgi::CreateResourceBindings

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/hgi.h, строка 265 · prototype

```
HGI_API HgiResourceBindingsHandle Hgi::CreateResourceBindings(HgiResourceBindingsDesc const & desc)
```

Явное объявление · строки 265–265

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-775816"></a>

## Hgi::DestroyResourceBindings

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/hgi.h, строка 271 · prototype

```
HGI_API void Hgi::DestroyResourceBindings(HgiResourceBindingsHandle * resHandle)
```

Явное объявление · строки 271–271

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-775817"></a>

## Hgi::CreateGraphicsPipeline

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/hgi.h, строка 277 · prototype

```
HGI_API HgiGraphicsPipelineHandle Hgi::CreateGraphicsPipeline(HgiGraphicsPipelineDesc const & pipeDesc)
```

Явное объявление · строки 277–277

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-775818"></a>

## Hgi::DestroyGraphicsPipeline

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/hgi.h, строка 283 · prototype

```
HGI_API void Hgi::DestroyGraphicsPipeline(HgiGraphicsPipelineHandle * pipeHandle)
```

Явное объявление · строки 283–283

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-775819"></a>

## Hgi::CreateComputePipeline

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/hgi.h, строка 289 · prototype

```
HGI_API HgiComputePipelineHandle Hgi::CreateComputePipeline(HgiComputePipelineDesc const & pipeDesc)
```

Явное объявление · строки 289–289

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-775820"></a>

## Hgi::DestroyComputePipeline

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/hgi.h, строка 295 · prototype

```
HGI_API void Hgi::DestroyComputePipeline(HgiComputePipelineHandle * pipeHandle)
```

Явное объявление · строки 295–295

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-775821"></a>

## Hgi::GetAPIName

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/hgi.h, строка 300 · prototype

```
HGI_API TfToken const & Hgi::GetAPIName() const
```

Явное объявление · строки 300–300

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-775822"></a>

## Hgi::GetCapabilities

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/hgi.h, строка 305 · prototype

```
HGI_API HgiCapabilities const * Hgi::GetCapabilities() const
```

Явное объявление · строки 305–305

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-775823"></a>

## Hgi::GetIndirectCommandEncoder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/hgi.h, строка 311 · prototype

```
HGI_API HgiIndirectCommandEncoder * Hgi::GetIndirectCommandEncoder() const
```

Явное объявление · строки 311–311

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-775824"></a>

## Hgi::StartFrame

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/hgi.h, строка 320 · prototype

```
HGI_API void Hgi::StartFrame()
```

Явное объявление · строки 320–320

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-775825"></a>

## Hgi::EndFrame

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/hgi.h, строка 326 · prototype

```
HGI_API void Hgi::EndFrame()
```

Явное объявление · строки 326–326

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-775826"></a>

## Hgi::GarbageCollect

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/hgi.h, строка 334 · prototype

```
HGI_API void Hgi::GarbageCollect()
```

Явное объявление · строки 334–334

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-775827"></a>

## Hgi::GetUniqueId

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/hgi.h, строка 340 · prototype

```
HGI_API uint64_t Hgi::GetUniqueId()
```

Реализация для этой записи пока не установлена.

<a id="sym-775828"></a>

## Hgi::_SubmitCmds

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/hgi.h, строка 346 · prototype

```
HGI_API bool Hgi::_SubmitCmds(HgiCmds * cmds,HgiSubmitWaitType wait)
```

Реализация для этой записи пока не установлена.

<a id="sym-775829"></a>

## Hgi::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/hgi.h, строка 350 · prototype

```
Hgi & Hgi::operator =(const Hgi &)
```

Явное объявление · строки 350–350

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-775830"></a>

## Hgi::Hgi

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/hgi.h, строка 351 · prototype

```
Hgi::Hgi(const Hgi &)
```

Явное объявление · строки 351–351

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-775831"></a>

## HgiFactoryBase::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/hgi.h, строка 362 · prototype

```
Hgi * HgiFactoryBase::New() const
```

Явное объявление · строки 362–362

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-775832"></a>

## HgiFactory::New

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/hgi.h, строка 368 · function

```
Hgi * HgiFactory::New() const
```

AST · строки 368–370

```
369 Возвращает new T
```

<a id="sym-775833"></a>

## HgiIndirectCommands::HgiIndirectCommands

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/indirectCommandEncoder.h, строка 27 · function

```
HgiIndirectCommands::HgiIndirectCommands(uint32_t drawCount,HgiGraphicsPipelineHandle const & graphicsPipeline,HgiResourceBindingsHandle const & resourceBindings)
```

AST · строки 27–34

```
30 Инициализирует — : drawCount(drawCount) , graphicsPipeline(graphicsPipeline) , resourceBindings(resourceBindings)
33 Пустое тело функции.
```

<a id="sym-775834"></a>

## HgiIndirectCommands::~HgiIndirectCommands

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/indirectCommandEncoder.h, строка 36 · prototype

```
HgiIndirectCommands::~HgiIndirectCommands()
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-775835"></a>

## HgiIndirectCommandEncoder::~HgiIndirectCommandEncoder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/indirectCommandEncoder.h, строка 60 · prototype

```
HGI_API HgiIndirectCommandEncoder::~HgiIndirectCommandEncoder()
```

Реализация для этой записи пока не установлена.

<a id="sym-775836"></a>

## HgiIndirectCommandEncoder::EncodeDraw

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/indirectCommandEncoder.h, строка 66 · prototype

```
HGI_API HgiIndirectCommandsUniquePtr HgiIndirectCommandEncoder::EncodeDraw(HgiComputeCmds * computeCmds,HgiGraphicsPipelineHandle const & pipeline,HgiResourceBindingsHandle const & resourceBindings,HgiVertexBufferBindingVector const & vertexBindings,HgiBufferHandle const & drawParameterBuffer,uint32_t drawBufferByteOffset,uint32_t drawCount,uint32_t stride)
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-775837"></a>

## HgiIndirectCommandEncoder::EncodeDrawIndexed

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/indirectCommandEncoder.h, строка 80 · prototype

```
HGI_API HgiIndirectCommandsUniquePtr HgiIndirectCommandEncoder::EncodeDrawIndexed(HgiComputeCmds * computeCmds,HgiGraphicsPipelineHandle const & pipeline,HgiResourceBindingsHandle const & resourceBindings,HgiVertexBufferBindingVector const & vertexBindings,HgiBufferHandle const & indexBuffer,HgiBufferHandle const & drawParameterBuffer,uint32_t drawBufferByteOffset,uint32_t drawCount,uint32_t stride,uint32_t patchBaseVertexByteOffset)
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-775838"></a>

## HgiIndirectCommandEncoder::ExecuteDraw

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/indirectCommandEncoder.h, строка 95 · prototype

```
HGI_API void HgiIndirectCommandEncoder::ExecuteDraw(HgiGraphicsCmds * gfxCmds,HgiIndirectCommands const * commands)
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-775839"></a>

## HgiIndirectCommandEncoder::HgiIndirectCommandEncoder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/indirectCommandEncoder.h, строка 101 · prototype

```
HGI_API HgiIndirectCommandEncoder::HgiIndirectCommandEncoder()
```

Реализация для этой записи пока не установлена.

<a id="sym-775840"></a>

## HgiIndirectCommandEncoder::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/indirectCommandEncoder.h, строка 104 · prototype

```
HgiIndirectCommandEncoder & HgiIndirectCommandEncoder::operator =(const HgiIndirectCommandEncoder &)
```

Явное объявление · строки 104–104

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-775841"></a>

## HgiIndirectCommandEncoder::HgiIndirectCommandEncoder

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/indirectCommandEncoder.h, строка 105 · prototype

```
HgiIndirectCommandEncoder::HgiIndirectCommandEncoder(const HgiIndirectCommandEncoder &)
```

Явное объявление · строки 105–105

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-775842"></a>

## HgiBufferBindDesc::HgiBufferBindDesc

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/resourceBindings.h, строка 65 · prototype

```
HGI_API HgiBufferBindDesc::HgiBufferBindDesc()
```

Реализация для этой записи пока не установлена.

<a id="sym-775843"></a>

## operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/resourceBindings.h, строка 78 · prototype

```
HGI_API bool operator ==(const HgiBufferBindDesc & lhs,const HgiBufferBindDesc & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-775844"></a>

## operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/resourceBindings.h, строка 83 · prototype

```
HGI_API bool operator !=(const HgiBufferBindDesc & lhs,const HgiBufferBindDesc & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-775845"></a>

## HgiTextureBindDesc::HgiTextureBindDesc

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/resourceBindings.h, строка 114 · prototype

```
HGI_API HgiTextureBindDesc::HgiTextureBindDesc()
```

Реализация для этой записи пока не установлена.

<a id="sym-775846"></a>

## operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/resourceBindings.h, строка 126 · prototype

```
HGI_API bool operator ==(const HgiTextureBindDesc & lhs,const HgiTextureBindDesc & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-775847"></a>

## operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/resourceBindings.h, строка 131 · prototype

```
HGI_API bool operator !=(const HgiTextureBindDesc & lhs,const HgiTextureBindDesc & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-775848"></a>

## HgiResourceBindingsDesc::HgiResourceBindingsDesc

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/resourceBindings.h, строка 149 · prototype

```
HGI_API HgiResourceBindingsDesc::HgiResourceBindingsDesc()
```

Реализация для этой записи пока не установлена.

<a id="sym-775849"></a>

## operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/resourceBindings.h, строка 157 · prototype

```
HGI_API bool operator ==(const HgiResourceBindingsDesc & lhs,const HgiResourceBindingsDesc & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-775850"></a>

## operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/resourceBindings.h, строка 162 · prototype

```
HGI_API bool operator !=(const HgiResourceBindingsDesc & lhs,const HgiResourceBindingsDesc & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-775851"></a>

## HgiResourceBindings::~HgiResourceBindings

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/resourceBindings.h, строка 177 · prototype

```
HGI_API HgiResourceBindings::~HgiResourceBindings()
```

Реализация для этой записи пока не установлена.

<a id="sym-775852"></a>

## HgiResourceBindings::GetDescriptor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/resourceBindings.h, строка 181 · prototype

```
HGI_API HgiResourceBindingsDesc const & HgiResourceBindings::GetDescriptor() const
```

Реализация для этой записи пока не установлена.

<a id="sym-775853"></a>

## HgiResourceBindings::HgiResourceBindings

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/resourceBindings.h, строка 185 · prototype

```
HGI_API HgiResourceBindings::HgiResourceBindings(HgiResourceBindingsDesc const & desc)
```

Реализация для этой записи пока не установлена.

<a id="sym-775854"></a>

## HgiResourceBindings::HgiResourceBindings

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/resourceBindings.h, строка 190 · prototype

```
HgiResourceBindings::HgiResourceBindings()
```

Явное объявление · строки 190–190

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-775855"></a>

## HgiResourceBindings::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/resourceBindings.h, строка 191 · prototype

```
HgiResourceBindings & HgiResourceBindings::operator =(const HgiResourceBindings &)
```

Явное объявление · строки 191–191

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-775856"></a>

## HgiResourceBindings::HgiResourceBindings

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/resourceBindings.h, строка 192 · prototype

```
HgiResourceBindings::HgiResourceBindings(const HgiResourceBindings &)
```

Явное объявление · строки 192–192

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-775857"></a>

## HgiVertexBufferBinding::HgiVertexBufferBinding

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/resourceBindings.h, строка 214 · function

```
HGI_API HgiVertexBufferBinding::HgiVertexBufferBinding(HgiBufferHandle const & buffer,uint32_t byteOffset,uint32_t index)
```

AST · строки 214–221

```
217 Инициализирует — : buffer(buffer) , byteOffset(byteOffset) , index(index)
220 Пустое тело функции.
```

<a id="sym-775858"></a>

## HgiSamplerDesc::HgiSamplerDesc

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/sampler.h, строка 63 · function

```
HgiSamplerDesc::HgiSamplerDesc()
```

AST · строки 63–74

```
64 Инициализирует — : magFilter(HgiSamplerFilterNearest) , minFilter(HgiSamplerFilterNearest) , mipFilter(HgiMipFilterNotMipmapped) , addressModeU(HgiSamplerAddressModeClampToEdge) , addressModeV(HgiSamplerAddressModeClampToEdge) , addressModeW(HgiSamplerAddressModeClampToEdge) , borderColor(HgiBorderColorTransparentBlack) , enableCompare(false) , compareFunction(HgiCompareFunctionNever) , maxAnisotropy(16)
74 Пустое тело функции.
```

<a id="sym-775859"></a>

## operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/sampler.h, строка 90 · prototype

```
HGI_API bool operator ==(const HgiSamplerDesc & lhs,const HgiSamplerDesc & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-775860"></a>

## operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/sampler.h, строка 95 · prototype

```
HGI_API bool operator !=(const HgiSamplerDesc & lhs,const HgiSamplerDesc & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-775861"></a>

## HgiSampler::~HgiSampler

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/sampler.h, строка 111 · prototype

```
HGI_API HgiSampler::~HgiSampler()
```

Реализация для этой записи пока не установлена.

<a id="sym-775862"></a>

## HgiSampler::GetDescriptor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/sampler.h, строка 115 · prototype

```
HGI_API HgiSamplerDesc const & HgiSampler::GetDescriptor() const
```

Реализация для этой записи пока не установлена.

<a id="sym-775863"></a>

## HgiSampler::GetRawResource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/sampler.h, строка 128 · prototype

```
HGI_API uint64_t HgiSampler::GetRawResource() const
```

Явное объявление · строки 128–128

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-775864"></a>

## HgiSampler::HgiSampler

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/sampler.h, строка 132 · prototype

```
HGI_API HgiSampler::HgiSampler(HgiSamplerDesc const & desc)
```

Реализация для этой записи пока не установлена.

<a id="sym-775865"></a>

## HgiSampler::HgiSampler

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/sampler.h, строка 137 · prototype

```
HgiSampler::HgiSampler()
```

Явное объявление · строки 137–137

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-775866"></a>

## HgiSampler::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/sampler.h, строка 138 · prototype

```
HgiSampler & HgiSampler::operator =(const HgiSampler &)
```

Явное объявление · строки 138–138

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-775867"></a>

## HgiSampler::HgiSampler

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/sampler.h, строка 139 · prototype

```
HgiSampler::HgiSampler(const HgiSampler &)
```

Явное объявление · строки 139–139

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-775868"></a>

## HgiShaderFunction::~HgiShaderFunction

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/shaderFunction.h, строка 34 · prototype

```
HGI_API HgiShaderFunction::~HgiShaderFunction()
```

Реализация для этой записи пока не установлена.

<a id="sym-775869"></a>

## HgiShaderFunction::GetDescriptor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/shaderFunction.h, строка 38 · prototype

```
HGI_API HgiShaderFunctionDesc const & HgiShaderFunction::GetDescriptor() const
```

Реализация для этой записи пока не установлена.

<a id="sym-775870"></a>

## HgiShaderFunction::IsValid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/shaderFunction.h, строка 42 · prototype

```
HGI_API bool HgiShaderFunction::IsValid() const
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-775871"></a>

## HgiShaderFunction::GetCompileErrors

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/shaderFunction.h, строка 46 · prototype

```
HGI_API std::string const & HgiShaderFunction::GetCompileErrors()
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-775872"></a>

## HgiShaderFunction::GetByteSizeOfResource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/shaderFunction.h, строка 51 · prototype

```
HGI_API size_t HgiShaderFunction::GetByteSizeOfResource() const
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-775873"></a>

## HgiShaderFunction::GetRawResource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/shaderFunction.h, строка 65 · prototype

```
HGI_API uint64_t HgiShaderFunction::GetRawResource() const
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-775874"></a>

## HgiShaderFunction::HgiShaderFunction

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/shaderFunction.h, строка 69 · prototype

```
HGI_API HgiShaderFunction::HgiShaderFunction(HgiShaderFunctionDesc const & desc)
```

Реализация для этой записи пока не установлена.

<a id="sym-775875"></a>

## HgiShaderFunction::HgiShaderFunction

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/shaderFunction.h, строка 74 · prototype

```
HgiShaderFunction::HgiShaderFunction()
```

Явное объявление · строки 74–74

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-775876"></a>

## HgiShaderFunction::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/shaderFunction.h, строка 75 · prototype

```
HgiShaderFunction & HgiShaderFunction::operator =(const HgiShaderFunction &)
```

Явное объявление · строки 75–75

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-775877"></a>

## HgiShaderFunction::HgiShaderFunction

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/shaderFunction.h, строка 76 · prototype

```
HgiShaderFunction::HgiShaderFunction(const HgiShaderFunction &)
```

Явное объявление · строки 76–76

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-775878"></a>

## HgiShaderFunctionTextureDesc::HgiShaderFunctionTextureDesc

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/shaderFunctionDesc.h, строка 51 · prototype

```
HGI_API HgiShaderFunctionTextureDesc::HgiShaderFunctionTextureDesc()
```

Реализация для этой записи пока не установлена.

<a id="sym-775879"></a>

## operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/shaderFunctionDesc.h, строка 66 · prototype

```
HGI_API bool operator ==(const HgiShaderFunctionTextureDesc & lhs,const HgiShaderFunctionTextureDesc & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-775880"></a>

## operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/shaderFunctionDesc.h, строка 71 · prototype

```
HGI_API bool operator !=(const HgiShaderFunctionTextureDesc & lhs,const HgiShaderFunctionTextureDesc & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-775881"></a>

## HgiShaderFunctionBufferDesc::HgiShaderFunctionBufferDesc

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/shaderFunctionDesc.h, строка 97 · prototype

```
HGI_API HgiShaderFunctionBufferDesc::HgiShaderFunctionBufferDesc()
```

Реализация для этой записи пока не установлена.

<a id="sym-775882"></a>

## operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/shaderFunctionDesc.h, строка 111 · prototype

```
HGI_API bool operator ==(const HgiShaderFunctionBufferDesc & lhs,const HgiShaderFunctionBufferDesc & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-775883"></a>

## operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/shaderFunctionDesc.h, строка 116 · prototype

```
HGI_API bool operator !=(const HgiShaderFunctionBufferDesc & lhs,const HgiShaderFunctionBufferDesc & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-775884"></a>

## HgiShaderFunctionParamDesc::HgiShaderFunctionParamDesc

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/shaderFunctionDesc.h, строка 149 · prototype

```
HGI_API HgiShaderFunctionParamDesc::HgiShaderFunctionParamDesc()
```

Реализация для этой записи пока не установлена.

<a id="sym-775885"></a>

## operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/shaderFunctionDesc.h, строка 166 · prototype

```
HGI_API bool operator ==(const HgiShaderFunctionParamDesc & lhs,const HgiShaderFunctionParamDesc & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-775886"></a>

## operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/shaderFunctionDesc.h, строка 171 · prototype

```
HGI_API bool operator !=(const HgiShaderFunctionParamDesc & lhs,const HgiShaderFunctionParamDesc & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-775887"></a>

## HgiShaderFunctionParamBlockDesc::HgiShaderFunctionParamBlockDesc

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/shaderFunctionDesc.h, строка 196 · prototype

```
HGI_API HgiShaderFunctionParamBlockDesc::HgiShaderFunctionParamBlockDesc()
```

Реализация для этой записи пока не установлена.

<a id="sym-775888"></a>

## operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/shaderFunctionDesc.h, строка 217 · prototype

```
HGI_API bool operator ==(const HgiShaderFunctionParamBlockDesc & lhs,const HgiShaderFunctionParamBlockDesc & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-775889"></a>

## operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/shaderFunctionDesc.h, строка 222 · prototype

```
HGI_API bool operator !=(const HgiShaderFunctionParamBlockDesc & lhs,const HgiShaderFunctionParamBlockDesc & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-775890"></a>

## operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/shaderFunctionDesc.h, строка 227 · prototype

```
HGI_API bool operator ==(const HgiShaderFunctionParamBlockDesc::Member & lhs,const HgiShaderFunctionParamBlockDesc::Member & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-775891"></a>

## operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/shaderFunctionDesc.h, строка 232 · prototype

```
HGI_API bool operator !=(const HgiShaderFunctionParamBlockDesc::Member & lhs,const HgiShaderFunctionParamBlockDesc::Member & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-775892"></a>

## HgiShaderFunctionComputeDesc::HgiShaderFunctionComputeDesc

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/shaderFunctionDesc.h, строка 255 · prototype

```
HGI_API HgiShaderFunctionComputeDesc::HgiShaderFunctionComputeDesc()
```

Реализация для этой записи пока не установлена.

<a id="sym-775893"></a>

## operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/shaderFunctionDesc.h, строка 261 · prototype

```
HGI_API bool operator ==(const HgiShaderFunctionComputeDesc & lhs,const HgiShaderFunctionComputeDesc & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-775894"></a>

## operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/shaderFunctionDesc.h, строка 266 · prototype

```
HGI_API bool operator !=(const HgiShaderFunctionComputeDesc & lhs,const HgiShaderFunctionComputeDesc & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-775895"></a>

## HgiShaderFunctionTessellationDesc::HgiShaderFunctionTessellationDesc

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/shaderFunctionDesc.h, строка 293 · prototype

```
HGI_API HgiShaderFunctionTessellationDesc::HgiShaderFunctionTessellationDesc()
```

Реализация для этой записи пока не установлена.

<a id="sym-775896"></a>

## operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/shaderFunctionDesc.h, строка 303 · prototype

```
HGI_API bool operator ==(const HgiShaderFunctionTessellationDesc & lhs,const HgiShaderFunctionTessellationDesc & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-775897"></a>

## operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/shaderFunctionDesc.h, строка 308 · prototype

```
HGI_API bool operator !=(const HgiShaderFunctionTessellationDesc & lhs,const HgiShaderFunctionTessellationDesc & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-775898"></a>

## HgiShaderFunctionGeometryDesc::HgiShaderFunctionGeometryDesc

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/shaderFunctionDesc.h, строка 334 · prototype

```
HGI_API HgiShaderFunctionGeometryDesc::HgiShaderFunctionGeometryDesc()
```

Реализация для этой записи пока не установлена.

<a id="sym-775899"></a>

## operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/shaderFunctionDesc.h, строка 342 · prototype

```
HGI_API bool operator ==(const HgiShaderFunctionGeometryDesc & lhs,const HgiShaderFunctionGeometryDesc & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-775900"></a>

## operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/shaderFunctionDesc.h, строка 347 · prototype

```
HGI_API bool operator !=(const HgiShaderFunctionGeometryDesc & lhs,const HgiShaderFunctionGeometryDesc & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-775901"></a>

## HgiShaderFunctionFragmentDesc::HgiShaderFunctionFragmentDesc

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/shaderFunctionDesc.h, строка 363 · prototype

```
HGI_API HgiShaderFunctionFragmentDesc::HgiShaderFunctionFragmentDesc()
```

Реализация для этой записи пока не установлена.

<a id="sym-775902"></a>

## operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/shaderFunctionDesc.h, строка 370 · prototype

```
HGI_API bool operator ==(const HgiShaderFunctionFragmentDesc & lhs,const HgiShaderFunctionFragmentDesc & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-775903"></a>

## operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/shaderFunctionDesc.h, строка 375 · prototype

```
HGI_API bool operator !=(const HgiShaderFunctionFragmentDesc & lhs,const HgiShaderFunctionFragmentDesc & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-775904"></a>

## HgiShaderFunctionDesc::HgiShaderFunctionDesc

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/shaderFunctionDesc.h, строка 425 · prototype

```
HGI_API HgiShaderFunctionDesc::HgiShaderFunctionDesc()
```

Реализация для этой записи пока не установлена.

<a id="sym-775905"></a>

## operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/shaderFunctionDesc.h, строка 449 · prototype

```
HGI_API bool operator ==(const HgiShaderFunctionDesc & lhs,const HgiShaderFunctionDesc & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-775906"></a>

## operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/shaderFunctionDesc.h, строка 454 · prototype

```
HGI_API bool operator !=(const HgiShaderFunctionDesc & lhs,const HgiShaderFunctionDesc & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-775907"></a>

## HgiShaderFunctionAddTexture

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/shaderFunctionDesc.h, строка 461 · prototype

```
HGI_API void HgiShaderFunctionAddTexture(HgiShaderFunctionDesc * desc,const std::string & nameInShader,const uint32_t bindIndex=0,uint32_t dimensions=2,const HgiFormat & format=HgiFormatFloat32Vec4,const HgiShaderTextureType textureType=HgiShaderTextureTypeTexture)
```

Реализация для этой записи пока не установлена.

<a id="sym-775908"></a>

## HgiShaderFunctionAddArrayOfTextures

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/shaderFunctionDesc.h, строка 472 · prototype

```
HGI_API void HgiShaderFunctionAddArrayOfTextures(HgiShaderFunctionDesc * desc,const std::string & nameInShader,const uint32_t arraySize,const uint32_t bindIndex=0,const uint32_t dimensions=2,const HgiFormat & format=HgiFormatFloat32Vec4,const HgiShaderTextureType textureType=HgiShaderTextureTypeTexture)
```

Реализация для этой записи пока не установлена.

<a id="sym-775909"></a>

## HgiShaderFunctionAddWritableTexture

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/shaderFunctionDesc.h, строка 484 · prototype

```
HGI_API void HgiShaderFunctionAddWritableTexture(HgiShaderFunctionDesc * desc,const std::string & nameInShader,const uint32_t bindIndex=0,const uint32_t dimensions=2,const HgiFormat & format=HgiFormatFloat32Vec4,const HgiShaderTextureType textureType=HgiShaderTextureTypeTexture)
```

Реализация для этой записи пока не установлена.

<a id="sym-775910"></a>

## HgiShaderFunctionAddBuffer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/shaderFunctionDesc.h, строка 495 · prototype

```
HGI_API void HgiShaderFunctionAddBuffer(HgiShaderFunctionDesc * desc,const std::string & nameInShader,const std::string & type,const uint32_t bindIndex,HgiBindingType binding,const uint32_t arraySize=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-775911"></a>

## HgiShaderFunctionAddWritableBuffer

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/shaderFunctionDesc.h, строка 506 · prototype

```
HGI_API void HgiShaderFunctionAddWritableBuffer(HgiShaderFunctionDesc * desc,const std::string & nameInShader,const std::string & type,const uint32_t bindIndex)
```

Реализация для этой записи пока не установлена.

<a id="sym-775912"></a>

## HgiShaderFunctionAddConstantParam

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/shaderFunctionDesc.h, строка 516 · prototype

```
HGI_API void HgiShaderFunctionAddConstantParam(HgiShaderFunctionDesc * desc,const std::string & nameInShader,const std::string & type,const std::string & role=std::string ())
```

Реализация для этой записи пока не установлена.

<a id="sym-775913"></a>

## HgiShaderFunctionAddStageInput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/shaderFunctionDesc.h, строка 527 · prototype

```
HGI_API void HgiShaderFunctionAddStageInput(HgiShaderFunctionDesc * desc,const std::string & nameInShader,const std::string & type,const std::string & role=std::string ())
```

Реализация для этой записи пока не установлена.

<a id="sym-775914"></a>

## HgiShaderFunctionAddStageInput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/shaderFunctionDesc.h, строка 537 · prototype

```
HGI_API void HgiShaderFunctionAddStageInput(HgiShaderFunctionDesc * functionDesc,HgiShaderFunctionParamDesc const & paramDesc)
```

Реализация для этой записи пока не установлена.

<a id="sym-775915"></a>

## HgiShaderFunctionAddGlobalVariable

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/shaderFunctionDesc.h, строка 544 · prototype

```
HGI_API void HgiShaderFunctionAddGlobalVariable(HgiShaderFunctionDesc * desc,const std::string & nameInShader,const std::string & type,const std::string & arraySize)
```

Реализация для этой записи пока не установлена.

<a id="sym-775916"></a>

## HgiShaderFunctionAddStageOutput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/shaderFunctionDesc.h, строка 554 · prototype

```
HGI_API void HgiShaderFunctionAddStageOutput(HgiShaderFunctionDesc * desc,const std::string & nameInShader,const std::string & type,const std::string & role=std::string (),const std::string & arraySize=std::string ())
```

Реализация для этой записи пока не установлена.

<a id="sym-775917"></a>

## HgiShaderFunctionAddStageOutput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/shaderFunctionDesc.h, строка 565 · prototype

```
HGI_API void HgiShaderFunctionAddStageOutput(HgiShaderFunctionDesc * desc,const std::string & nameInShader,const std::string & type,const uint32_t location)
```

Реализация для этой записи пока не установлена.

<a id="sym-775918"></a>

## HgiShaderFunctionAddStageOutput

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/shaderFunctionDesc.h, строка 575 · prototype

```
HGI_API void HgiShaderFunctionAddStageOutput(HgiShaderFunctionDesc * functionDesc,HgiShaderFunctionParamDesc const & paramDesc)
```

Реализация для этой записи пока не установлена.

<a id="sym-775919"></a>

## HgiShaderGenerator::~HgiShaderGenerator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/shaderGenerator.h, строка 34 · prototype

```
HGI_API HgiShaderGenerator::~HgiShaderGenerator()
```

Реализация для этой записи пока не установлена.

<a id="sym-775920"></a>

## HgiShaderGenerator::Execute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/shaderGenerator.h, строка 38 · prototype

```
HGI_API void HgiShaderGenerator::Execute()
```

Реализация для этой записи пока не установлена.

<a id="sym-775921"></a>

## HgiShaderGenerator::GetGeneratedShaderCode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/shaderGenerator.h, строка 42 · prototype

```
HGI_API const char * HgiShaderGenerator::GetGeneratedShaderCode() const
```

Реализация для этой записи пока не установлена.

<a id="sym-775922"></a>

## HgiShaderGenerator::HgiShaderGenerator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/shaderGenerator.h, строка 46 · prototype

```
HGI_API HgiShaderGenerator::HgiShaderGenerator(const HgiShaderFunctionDesc & descriptor)
```

Реализация для этой записи пока не установлена.

<a id="sym-775923"></a>

## HgiShaderGenerator::_Execute

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/shaderGenerator.h, строка 49 · prototype

```
HGI_API void HgiShaderGenerator::_Execute(std::ostream & ss)
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-775924"></a>

## HgiShaderGenerator::_GetShaderCodeDeclarations

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/shaderGenerator.h, строка 52 · prototype

```
HGI_API const char * HgiShaderGenerator::_GetShaderCodeDeclarations() const
```

Реализация для этой записи пока не установлена.

<a id="sym-775925"></a>

## HgiShaderGenerator::_GetShaderCode

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/shaderGenerator.h, строка 55 · prototype

```
HGI_API const char * HgiShaderGenerator::_GetShaderCode() const
```

Реализация для этой записи пока не установлена.

<a id="sym-775926"></a>

## HgiShaderGenerator::_GetShaderStage

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/shaderGenerator.h, строка 58 · prototype

```
HGI_API HgiShaderStage HgiShaderGenerator::_GetShaderStage() const
```

Реализация для этой записи пока не установлена.

<a id="sym-775927"></a>

## HgiShaderGenerator::HgiShaderGenerator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/shaderGenerator.h, строка 67 · prototype

```
HgiShaderGenerator::HgiShaderGenerator()
```

Явное объявление · строки 67–67

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-775928"></a>

## HgiShaderGenerator::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/shaderGenerator.h, строка 68 · prototype

```
HgiShaderGenerator & HgiShaderGenerator::operator =(const HgiShaderGenerator &)
```

Явное объявление · строки 68–68

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-775929"></a>

## HgiShaderGenerator::HgiShaderGenerator

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/shaderGenerator.h, строка 69 · prototype

```
HgiShaderGenerator::HgiShaderGenerator(const HgiShaderGenerator &)
```

Явное объявление · строки 69–69

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-775930"></a>

## HgiShaderProgramDesc::HgiShaderProgramDesc

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/shaderProgram.h, строка 37 · prototype

```
HGI_API HgiShaderProgramDesc::HgiShaderProgramDesc()
```

Реализация для этой записи пока не установлена.

<a id="sym-775931"></a>

## operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/shaderProgram.h, строка 44 · prototype

```
HGI_API bool operator ==(const HgiShaderProgramDesc & lhs,const HgiShaderProgramDesc & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-775932"></a>

## operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/shaderProgram.h, строка 49 · prototype

```
HGI_API bool operator !=(const HgiShaderProgramDesc & lhs,const HgiShaderProgramDesc & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-775933"></a>

## HgiShaderProgram::~HgiShaderProgram

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/shaderProgram.h, строка 67 · prototype

```
HGI_API HgiShaderProgram::~HgiShaderProgram()
```

Реализация для этой записи пока не установлена.

<a id="sym-775934"></a>

## HgiShaderProgram::GetDescriptor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/shaderProgram.h, строка 71 · prototype

```
HGI_API HgiShaderProgramDesc const & HgiShaderProgram::GetDescriptor() const
```

Реализация для этой записи пока не установлена.

<a id="sym-775935"></a>

## HgiShaderProgram::IsValid

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/shaderProgram.h, строка 75 · prototype

```
HGI_API bool HgiShaderProgram::IsValid() const
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-775936"></a>

## HgiShaderProgram::GetCompileErrors

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/shaderProgram.h, строка 79 · prototype

```
HGI_API std::string const & HgiShaderProgram::GetCompileErrors()
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-775937"></a>

## HgiShaderProgram::GetShaderFunctions

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/shaderProgram.h, строка 83 · prototype

```
HGI_API HgiShaderFunctionHandleVector const & HgiShaderProgram::GetShaderFunctions() const
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-775938"></a>

## HgiShaderProgram::GetByteSizeOfResource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/shaderProgram.h, строка 90 · prototype

```
HGI_API size_t HgiShaderProgram::GetByteSizeOfResource() const
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-775939"></a>

## HgiShaderProgram::GetRawResource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/shaderProgram.h, строка 102 · prototype

```
HGI_API uint64_t HgiShaderProgram::GetRawResource() const
```

Явное объявление · строки 102–102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-775940"></a>

## HgiShaderProgram::HgiShaderProgram

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/shaderProgram.h, строка 106 · prototype

```
HGI_API HgiShaderProgram::HgiShaderProgram(HgiShaderProgramDesc const & desc)
```

Реализация для этой записи пока не установлена.

<a id="sym-775941"></a>

## HgiShaderProgram::HgiShaderProgram

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/shaderProgram.h, строка 111 · prototype

```
HgiShaderProgram::HgiShaderProgram()
```

Явное объявление · строки 111–111

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-775942"></a>

## HgiShaderProgram::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/shaderProgram.h, строка 112 · prototype

```
HgiShaderProgram & HgiShaderProgram::operator =(const HgiShaderProgram &)
```

Явное объявление · строки 112–112

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-775943"></a>

## HgiShaderProgram::HgiShaderProgram

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/shaderProgram.h, строка 113 · prototype

```
HgiShaderProgram::HgiShaderProgram(const HgiShaderProgram &)
```

Явное объявление · строки 113–113

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-775944"></a>

## HgiShaderSection::~HgiShaderSection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/shaderSection.h, строка 42 · prototype

```
HGI_API HgiShaderSection::~HgiShaderSection()
```

Реализация для этой записи пока не установлена.

<a id="sym-775945"></a>

## HgiShaderSection::WriteType

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/shaderSection.h, строка 48 · prototype

```
HGI_API void HgiShaderSection::WriteType(std::ostream & ss) const
```

Реализация для этой записи пока не установлена.

<a id="sym-775946"></a>

## HgiShaderSection::WriteIdentifier

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/shaderSection.h, строка 52 · prototype

```
HGI_API void HgiShaderSection::WriteIdentifier(std::ostream & ss) const
```

Реализация для этой записи пока не установлена.

<a id="sym-775947"></a>

## HgiShaderSection::WriteDeclaration

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/shaderSection.h, строка 56 · prototype

```
HGI_API void HgiShaderSection::WriteDeclaration(std::ostream & ss) const
```

Реализация для этой записи пока не установлена.

<a id="sym-775948"></a>

## HgiShaderSection::WriteParameter

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/shaderSection.h, строка 60 · prototype

```
HGI_API void HgiShaderSection::WriteParameter(std::ostream & ss) const
```

Реализация для этой записи пока не установлена.

<a id="sym-775949"></a>

## HgiShaderSection::WriteArraySize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/shaderSection.h, строка 64 · prototype

```
HGI_API void HgiShaderSection::WriteArraySize(std::ostream & ss) const
```

Реализация для этой записи пока не установлена.

<a id="sym-775950"></a>

## HgiShaderSection::WriteBlockInstanceIdentifier

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/shaderSection.h, строка 68 · prototype

```
HGI_API void HgiShaderSection::WriteBlockInstanceIdentifier(std::ostream & ss) const
```

Реализация для этой записи пока не установлена.

<a id="sym-775951"></a>

## HgiShaderSection::GetIdentifier

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/shaderSection.h, строка 71 · function

```
const std::string & HgiShaderSection::GetIdentifier() const
```

Границы Ctags · строки 71–73

```
72 Возвращает _identifierVar
```

<a id="sym-775952"></a>

## HgiShaderSection::GetAttributes

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/shaderSection.h, строка 77 · prototype

```
HGI_API const HgiShaderSectionAttributeVector & HgiShaderSection::GetAttributes() const
```

Реализация для этой записи пока не установлена.

<a id="sym-775953"></a>

## HgiShaderSection::GetArraySize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/shaderSection.h, строка 80 · function

```
const std::string & HgiShaderSection::GetArraySize() const
```

Границы Ctags · строки 80–82

```
81 Возвращает _arraySize
```

<a id="sym-775954"></a>

## HgiShaderSection::HasBlockInstanceIdentifier

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/shaderSection.h, строка 85 · function

```
bool HgiShaderSection::HasBlockInstanceIdentifier() const
```

AST · строки 85–87

```
86 Возвращает !_blockInstanceIdentifier.empty()
```

<a id="sym-775955"></a>

## HgiShaderSection::HgiShaderSection

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/shaderSection.h, строка 91 · prototype

```
HGI_API HgiShaderSection::HgiShaderSection(const std::string & identifier,const HgiShaderSectionAttributeVector & attributes={},const std::string & defaultValue=std::string (),const std::string & arraySize=std::string (),const std::string & blockInstanceIdentifier=std::string ())
```

Реализация для этой записи пока не установлена.

<a id="sym-775956"></a>

## HgiShaderSection::_GetDefaultValue

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/shaderSection.h, строка 99 · prototype

```
HGI_API const std::string & HgiShaderSection::_GetDefaultValue() const
```

Реализация для этой записи пока не установлена.

<a id="sym-775957"></a>

## operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/texture.h, строка 46 · prototype

```
HGI_API bool operator ==(const HgiComponentMapping & lhs,const HgiComponentMapping & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-775958"></a>

## operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/texture.h, строка 51 · prototype

```
HGI_API bool operator !=(const HgiComponentMapping & lhs,const HgiComponentMapping & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-775959"></a>

## HgiTextureDesc::HgiTextureDesc

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/texture.h, строка 92 · function

```
HgiTextureDesc::HgiTextureDesc()
```

AST · строки 92–107

```
93 Инициализирует — : usage(0) , format(HgiFormatInvalid) , componentMapping{ HgiComponentSwizzleR, HgiComponentSwizzleG, HgiComponentSwizzleB, HgiComponentSwizzleA} , type(HgiTextureType2D) , dimensions(0) , layerCount(1) , mipLevels(1) , sampleCount(HgiSampleCount1) , pixelsByteSize(0) , initialData(nullptr)
107 Пустое тело функции.
```

<a id="sym-775960"></a>

## operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/texture.h, строка 123 · prototype

```
HGI_API bool operator ==(const HgiTextureDesc & lhs,const HgiTextureDesc & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-775961"></a>

## operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/texture.h, строка 128 · prototype

```
HGI_API bool operator !=(const HgiTextureDesc & lhs,const HgiTextureDesc & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-775962"></a>

## HgiTexture::~HgiTexture

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/texture.h, строка 147 · prototype

```
HGI_API HgiTexture::~HgiTexture()
```

Реализация для этой записи пока не установлена.

<a id="sym-775963"></a>

## HgiTexture::GetDescriptor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/texture.h, строка 151 · prototype

```
HGI_API HgiTextureDesc const & HgiTexture::GetDescriptor() const
```

Реализация для этой записи пока не установлена.

<a id="sym-775964"></a>

## HgiTexture::GetByteSizeOfResource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/texture.h, строка 156 · prototype

```
HGI_API size_t HgiTexture::GetByteSizeOfResource() const
```

Явное объявление · строки 156–156

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-775965"></a>

## HgiTexture::GetRawResource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/texture.h, строка 170 · prototype

```
HGI_API uint64_t HgiTexture::GetRawResource() const
```

Явное объявление · строки 170–170

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-775966"></a>

## HgiTexture::SubmitLayoutChange

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/texture.h, строка 177 · prototype

```
HGI_API HgiTextureUsage HgiTexture::SubmitLayoutChange(HgiTextureUsage newLayout)
```

Явное объявление · строки 177–177

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-775967"></a>

## HgiTexture::_GetByteSizeOfResource

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/texture.h, строка 182 · prototype

```
HGI_API size_t HgiTexture::_GetByteSizeOfResource(const HgiTextureDesc & descriptor)
```

Реализация для этой записи пока не установлена.

<a id="sym-775968"></a>

## HgiTexture::HgiTexture

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/texture.h, строка 185 · prototype

```
HGI_API HgiTexture::HgiTexture(HgiTextureDesc const & desc)
```

Реализация для этой записи пока не установлена.

<a id="sym-775969"></a>

## HgiTexture::HgiTexture

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/texture.h, строка 190 · prototype

```
HgiTexture::HgiTexture()
```

Явное объявление · строки 190–190

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-775970"></a>

## HgiTexture::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/texture.h, строка 191 · prototype

```
HgiTexture & HgiTexture::operator =(const HgiTexture &)
```

Явное объявление · строки 191–191

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-775971"></a>

## HgiTexture::HgiTexture

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/texture.h, строка 192 · prototype

```
HgiTexture::HgiTexture(const HgiTexture &)
```

Явное объявление · строки 192–192

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-775972"></a>

## HgiTextureViewDesc::HgiTextureViewDesc

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/texture.h, строка 230 · function

```
HgiTextureViewDesc::HgiTextureViewDesc()
```

AST · строки 230–237

```
231 Инициализирует — : format(HgiFormatInvalid) , layerCount(1) , mipLevels(1) , sourceTexture() , sourceFirstLayer(0) , sourceFirstMip(0)
237 Пустое тело функции.
```

<a id="sym-775973"></a>

## operator ==

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/texture.h, строка 249 · prototype

```
HGI_API bool operator ==(const HgiTextureViewDesc & lhs,const HgiTextureViewDesc & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-775974"></a>

## operator !=

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/texture.h, строка 254 · prototype

```
HGI_API bool operator !=(const HgiTextureViewDesc & lhs,const HgiTextureViewDesc & rhs)
```

Реализация для этой записи пока не установлена.

<a id="sym-775975"></a>

## HgiTextureView::HgiTextureView

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/texture.h, строка 280 · prototype

```
HGI_API HgiTextureView::HgiTextureView(HgiTextureViewDesc const & desc)
```

Реализация для этой записи пока не установлена.

<a id="sym-775976"></a>

## HgiTextureView::~HgiTextureView

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/texture.h, строка 283 · prototype

```
HGI_API HgiTextureView::~HgiTextureView()
```

Реализация для этой записи пока не установлена.

<a id="sym-775977"></a>

## HgiTextureView::SetViewTexture

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/texture.h, строка 287 · prototype

```
HGI_API void HgiTextureView::SetViewTexture(HgiTextureHandle const & handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-775978"></a>

## HgiTextureView::GetViewTexture

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/texture.h, строка 291 · prototype

```
HGI_API HgiTextureHandle const & HgiTextureView::GetViewTexture() const
```

Реализация для этой записи пока не установлена.

<a id="sym-775979"></a>

## HgiTextureView::HgiTextureView

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/texture.h, строка 297 · prototype

```
HgiTextureView::HgiTextureView()
```

Явное объявление · строки 297–297

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-775980"></a>

## HgiTextureView::operator =

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/texture.h, строка 298 · prototype

```
HgiTextureView & HgiTextureView::operator =(const HgiTextureView &)
```

Явное объявление · строки 298–298

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-775981"></a>

## HgiTextureView::HgiTextureView

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/texture.h, строка 299 · prototype

```
HgiTextureView::HgiTextureView(const HgiTextureView &)
```

Явное объявление · строки 299–299

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-775982"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/tokens.h, строка 24 · prototype

```
PXR_NAMESPACE_OPEN_SCOPE TF_DECLARE_PUBLIC_TOKENS(HgiTokens,HGI_API,HGI_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-775983"></a>

## TF_DECLARE_PUBLIC_TOKENS

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/tokens.h, строка 49 · prototype

```
TF_DECLARE_PUBLIC_TOKENS(HgiShaderKeywordTokens,HGI_API,HGI_SHADER_KEYWORD_TOKENS)
```

[Одноимённые определения макроса](macros.md#macro-1864)

<a id="sym-775984"></a>

## HgiGetComponentCount

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/types.h, строка 131 · prototype

```
HGI_API size_t HgiGetComponentCount(HgiFormat f)
```

Реализация для этой записи пока не установлена.

<a id="sym-775985"></a>

## HgiGetDataSizeOfFormat

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/types.h, строка 142 · prototype

```
HGI_API size_t HgiGetDataSizeOfFormat(HgiFormat f,size_t * blockWidth=nullptr,size_t * blockHeight=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-775986"></a>

## HgiIsCompressed

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/types.h, строка 149 · prototype

```
HGI_API bool HgiIsCompressed(HgiFormat f)
```

Реализация для этой записи пока не установлена.

<a id="sym-775987"></a>

## HgiGetDataSize

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/types.h, строка 155 · prototype

```
HGI_API size_t HgiGetDataSize(HgiFormat f,const GfVec3i & dimensions)
```

Реализация для этой записи пока не установлена.

<a id="sym-775988"></a>

## HgiGetComponentBaseFormat

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/types.h, строка 162 · prototype

```
HGI_API HgiFormat HgiGetComponentBaseFormat(HgiFormat f)
```

Реализация для этой записи пока не установлена.

<a id="sym-775989"></a>

## HgiIsFloatFormat

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/types.h, строка 167 · prototype

```
HGI_API bool HgiIsFloatFormat(HgiFormat f)
```

Реализация для этой записи пока не установлена.

<a id="sym-775990"></a>

## HgiGetMipInfos

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/types.h, строка 185 · prototype

```
HGI_API std::vector<HgiMipInfo> HgiGetMipInfos(HgiFormat format,const GfVec3i & dimensions,size_t layerCount,size_t dataByteSize=std::numeric_limits<size_t>::max ())
```

Реализация для этой записи пока не установлена.

<a id="sym-775991"></a>

## HgiInitializationTestDriver::HgiInitializationTestDriver

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/unitTestHelper.h, строка 22 · prototype

```
HGI_API HgiInitializationTestDriver::HgiInitializationTestDriver()
```

Реализация для этой записи пока не установлена.

<a id="sym-775992"></a>

## HgiInitializationTestDriver::~HgiInitializationTestDriver

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/unitTestHelper.h, строка 25 · prototype

```
HGI_API HgiInitializationTestDriver::~HgiInitializationTestDriver()
```

Реализация для этой записи пока не установлена.

<a id="sym-775993"></a>

## HgiInitializationTestDriver::GetHgi

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/unitTestHelper.h, строка 28 · function

```
HGI_API Hgi * HgiInitializationTestDriver::GetHgi()
```

Возвращает результат _hgi.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–28

```
28 Возвращает _hgi.get()
```

<a id="sym-775994"></a>

## HgiPipelineCreationTestDriver::HgiPipelineCreationTestDriver

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/unitTestHelper.h, строка 38 · prototype

```
HGI_API HgiPipelineCreationTestDriver::HgiPipelineCreationTestDriver()
```

Реализация для этой записи пока не установлена.

<a id="sym-775995"></a>

## HgiPipelineCreationTestDriver::~HgiPipelineCreationTestDriver

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/unitTestHelper.h, строка 41 · prototype

```
HGI_API HgiPipelineCreationTestDriver::~HgiPipelineCreationTestDriver()
```

Реализация для этой записи пока не установлена.

<a id="sym-775996"></a>

## HgiPipelineCreationTestDriver::CreateTestPipeline

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/unitTestHelper.h, строка 44 · prototype

```
HGI_API bool HgiPipelineCreationTestDriver::CreateTestPipeline()
```

Реализация для этой записи пока не установлена.

<a id="sym-775997"></a>

## HgiPipelineCreationTestDriver::GetHgi

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/unitTestHelper.h, строка 47 · function

```
HGI_API Hgi * HgiPipelineCreationTestDriver::GetHgi()
```

Возвращает результат _hgi.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–47

```
47 Возвращает _hgi.get()
```

<a id="sym-775998"></a>

## HgiPipelineCreationTestDriver::_CreateShaderProgram

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/unitTestHelper.h, строка 50 · prototype

```
bool HgiPipelineCreationTestDriver::_CreateShaderProgram()
```

Реализация для этой записи пока не установлена.

<a id="sym-775999"></a>

## HgiPipelineCreationTestDriver::_DestroyShaderProgram

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/unitTestHelper.h, строка 51 · prototype

```
void HgiPipelineCreationTestDriver::_DestroyShaderProgram()
```

Реализация для этой записи пока не установлена.

<a id="sym-776000"></a>

## HgiPipelineCreationTestDriver::_CreateVertexBufferDescriptor

Plugins/Runtime/USDCore/Source/ThirdParty/USD/include/pxr/imaging/hgi/unitTestHelper.h, строка 52 · prototype

```
void HgiPipelineCreationTestDriver::_CreateVertexBufferDescriptor()
```

Реализация для этой записи пока не установлена.

