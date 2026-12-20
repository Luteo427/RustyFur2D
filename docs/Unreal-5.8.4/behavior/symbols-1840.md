# Записи 1839001–1840000

[По модулям](README.md) · [Предыдущий том](symbols-1839.md) · [Следующий том](symbols-1841.md)

<a id="sym-1839001"></a>

## TextureBakerGlsl::create

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/TextureBaker.h, строка 32 · function

```
TextureBakerPtr TextureBakerGlsl::create(unsigned int width=1024,unsigned int height=1024,Image::BaseType baseType=Image::BaseType::UINT8)
```

AST · строки 32–35

```
34 Возвращает TextureBakerPtr(new TextureBakerGlsl(width, height, baseType))
```

<a id="sym-1839002"></a>

## TextureBakerGlsl::TextureBakerGlsl

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderGlsl/TextureBaker.h, строка 37 · prototype

```
TextureBakerGlsl::TextureBakerGlsl(unsigned int width,unsigned int height,Image::BaseType baseType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839003"></a>

## SimpleWindow::create

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderHw/SimpleWindow.h, строка 27 · function

```
SimpleWindowPtr SimpleWindow::create()
```

Возвращает результат SimpleWindowPtr с аргументами new SimpleWindow. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–27

```
27 Возвращает SimpleWindowPtr(new SimpleWindow)
```

<a id="sym-1839004"></a>

## SimpleWindow::~SimpleWindow

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderHw/SimpleWindow.h, строка 30 · prototype

```
SimpleWindow::~SimpleWindow()
```

Комментарий исходника

```
Default destructor
```

<a id="sym-1839005"></a>

## SimpleWindow::initialize

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderHw/SimpleWindow.h, строка 33 · prototype

```
bool SimpleWindow::initialize(const char * title,unsigned int width,unsigned int height,void * applicationShell)
```

Комментарий исходника

```
Window initialization
```

<a id="sym-1839006"></a>

## SimpleWindow::getWindowWrapper

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderHw/SimpleWindow.h, строка 36 · function

```
WindowWrapperPtr SimpleWindow::getWindowWrapper()
```

AST · строки 36–39

```
38 Возвращает _windowWrapper
```

<a id="sym-1839007"></a>

## SimpleWindow::width

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderHw/SimpleWindow.h, строка 42 · function

```
unsigned int SimpleWindow::width() const
```

AST · строки 42–45

```
44 Возвращает _width
```

<a id="sym-1839008"></a>

## SimpleWindow::height

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderHw/SimpleWindow.h, строка 48 · function

```
unsigned int SimpleWindow::height() const
```

AST · строки 48–51

```
50 Возвращает _height
```

<a id="sym-1839009"></a>

## SimpleWindow::isValid

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderHw/SimpleWindow.h, строка 54 · function

```
bool SimpleWindow::isValid() const
```

AST · строки 54–57

```
56 Возвращает _windowWrapper && _windowWrapper->isValid()
```

<a id="sym-1839010"></a>

## SimpleWindow::SimpleWindow

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderHw/SimpleWindow.h, строка 61 · prototype

```
SimpleWindow::SimpleWindow()
```

Комментарий исходника

```
Default constructor
```

<a id="sym-1839011"></a>

## NSUtilGetView

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderHw/WindowCocoaWrappers.h, строка 16 · prototype

```
void * NSUtilGetView(void * pWindow)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839012"></a>

## NSUtilCreateWindow

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderHw/WindowCocoaWrappers.h, строка 17 · prototype

```
void * NSUtilCreateWindow(unsigned int width,unsigned int height,const char * title,bool batchMode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839013"></a>

## NSUtilShowWindow

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderHw/WindowCocoaWrappers.h, строка 18 · prototype

```
void NSUtilShowWindow(void * pWindow)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839014"></a>

## NSUtilHideWindow

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderHw/WindowCocoaWrappers.h, строка 19 · prototype

```
void NSUtilHideWindow(void * pWindow)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839015"></a>

## NSUtilSetFocus

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderHw/WindowCocoaWrappers.h, строка 20 · prototype

```
void NSUtilSetFocus(void * pWindow)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839016"></a>

## NSUtilDisposeWindow

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderHw/WindowCocoaWrappers.h, строка 21 · prototype

```
void NSUtilDisposeWindow(void * pWindow)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839017"></a>

## WindowWrapper::create

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderHw/WindowWrapper.h, строка 65 · prototype

```
WindowWrapperPtr WindowWrapper::create(ExternalWindowHandle externalHandle={},InternalWindowHandle internalHandle={},DisplayHandle display={})
```

Комментарий исходника

```
Create a new WindowWrapper
```

<a id="sym-1839018"></a>

## WindowWrapper::~WindowWrapper

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderHw/WindowWrapper.h, строка 70 · prototype

```
WindowWrapper::~WindowWrapper()
```

Комментарий исходника

```
Default destructor
```

<a id="sym-1839019"></a>

## WindowWrapper::externalHandle

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderHw/WindowWrapper.h, строка 73 · function

```
ExternalWindowHandle WindowWrapper::externalHandle() const
```

AST · строки 73–76

```
75 Возвращает _externalHandle
```

<a id="sym-1839020"></a>

## WindowWrapper::internalHandle

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderHw/WindowWrapper.h, строка 79 · function

```
InternalWindowHandle WindowWrapper::internalHandle() const
```

AST · строки 79–82

```
81 Возвращает _internalHandle
```

<a id="sym-1839021"></a>

## WindowWrapper::isValid

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderHw/WindowWrapper.h, строка 86 · function

```
bool WindowWrapper::isValid() const
```

Результат определяет оператор != для левого операнда _internalHandle и правого операнда 0.

AST · строки 86–89

```
88 Возвращает _internalHandle != 0
```

<a id="sym-1839022"></a>

## WindowWrapper::release

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderHw/WindowWrapper.h, строка 92 · prototype

```
void WindowWrapper::release()
```

Комментарий исходника

```
Release resources stored in wrapper
```

<a id="sym-1839023"></a>

## WindowWrapper::getXDisplay

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderHw/WindowWrapper.h, строка 96 · function

```
Display * WindowWrapper::getXDisplay() const
```

AST · строки 96–99

```
98 Возвращает _xDisplay
```

<a id="sym-1839024"></a>

## WindowWrapper::WindowWrapper

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderHw/WindowWrapper.h, строка 103 · prototype

```
WindowWrapper::WindowWrapper(ExternalWindowHandle externalHandle,InternalWindowHandle internalHandle,DisplayHandle display)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839025"></a>

## MetalFramebuffer::create

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MetalFramebuffer.h, строка 31 · prototype

```
MetalFramebufferPtr MetalFramebuffer::create(id<MTLDevice> device,unsigned int width,unsigned int height,unsigned int channelCount,Image::BaseType baseType,id<MTLTexture> colorTexture=nil,bool encodeSrgb=false,MTLPixelFormat pixelFormat=MTLPixelFormatInvalid)
```

Комментарий исходника

```
Create a new framebuffer
```

<a id="sym-1839026"></a>

## MetalFramebuffer::~MetalFramebuffer

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MetalFramebuffer.h, строка 40 · prototype

```
MetalFramebuffer::~MetalFramebuffer()
```

Комментарий исходника

```
Destructor
```

<a id="sym-1839027"></a>

## MetalFramebuffer::resize

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MetalFramebuffer.h, строка 43 · prototype

```
void MetalFramebuffer::resize(unsigned int width,unsigned int height,bool forceRecreate=false,MTLPixelFormat pixelFormat=MTLPixelFormatInvalid,id<MTLTexture> extColorTexture=nil)
```

Комментарий исходника

```
Resize the framebuffer
```

<a id="sym-1839028"></a>

## MetalFramebuffer::setEncodeSrgb

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MetalFramebuffer.h, строка 49 · function

```
void MetalFramebuffer::setEncodeSrgb(bool encode)
```

AST · строки 49–56

```
51 Если (encode != _encodeSrgb)
53   Записывает в _encodeSrgb значение encode
54   Вызывает resize(_width, _height, true)
```

<a id="sym-1839029"></a>

## MetalFramebuffer::getEncodeSrgb

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MetalFramebuffer.h, строка 59 · function

```
bool MetalFramebuffer::getEncodeSrgb()
```

AST · строки 59–62

```
61 Возвращает _encodeSrgb
```

<a id="sym-1839030"></a>

## MetalFramebuffer::getWidth

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MetalFramebuffer.h, строка 65 · function

```
unsigned int MetalFramebuffer::getWidth() const
```

AST · строки 65–65

```
65 Возвращает _width
```

<a id="sym-1839031"></a>

## MetalFramebuffer::getHeight

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MetalFramebuffer.h, строка 68 · function

```
unsigned int MetalFramebuffer::getHeight() const
```

AST · строки 68–68

```
68 Возвращает _height
```

<a id="sym-1839032"></a>

## MetalFramebuffer::bind

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MetalFramebuffer.h, строка 71 · prototype

```
void MetalFramebuffer::bind(MTLRenderPassDescriptor * renderpassDesc)
```

Комментарий исходника

```
Bind the framebuffer for rendering.
```

<a id="sym-1839033"></a>

## MetalFramebuffer::unbind

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MetalFramebuffer.h, строка 74 · prototype

```
void MetalFramebuffer::unbind()
```

Комментарий исходника

```
Unbind the frame buffer after rendering.
```

<a id="sym-1839034"></a>

## MetalFramebuffer::getColorTexture

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MetalFramebuffer.h, строка 77 · function

```
id<MTLTexture> MetalFramebuffer::getColorTexture() const
```

AST · строки 77–80

```
79 Возвращает _colorTexture
```

<a id="sym-1839035"></a>

## MetalFramebuffer::setColorTexture

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MetalFramebuffer.h, строка 82 · function

```
void MetalFramebuffer::setColorTexture(id<MTLTexture> newColorTexture)
```

AST с фрагментами · строки 82–96

```
84 Объявляет — auto sameDim = [](id<MTLTexture> tex0, id<MTLTexture> tex1) -> bool { return [tex0 width] == [tex1 width] && [tex0 height] == [tex1 height]; };
89 Если ((!_colorTextureOwned || sameDim(_colorTexture, newColorTexture)) && sameDim(newColorTexture, _depthTexture))
92   Если (_colorTextureOwned)
93     Операция — ;
94   Записывает в _colorTexture значение newColorTexture
```

<a id="sym-1839036"></a>

## MetalFramebuffer::setColorTexture::__anone8a505840102

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MetalFramebuffer.h, строка 85 · function

```
bool MetalFramebuffer::setColorTexture::__anone8a505840102(id<MTLTexture> tex0, id<MTLTexture> tex1)
```

Лямбда AST с фрагментами · строки 85–88

```
84 Захват лямбды — []
86 Возвращает [tex0 width] == [tex1 width] && [tex0 height] == [tex1 height]
```

<a id="sym-1839037"></a>

## MetalFramebuffer::getDepthTexture

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MetalFramebuffer.h, строка 99 · function

```
id<MTLTexture> MetalFramebuffer::getDepthTexture() const
```

AST · строки 99–102

```
101 Возвращает _depthTexture
```

<a id="sym-1839038"></a>

## MetalFramebuffer::getColorImage

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MetalFramebuffer.h, строка 107 · prototype

```
ImagePtr MetalFramebuffer::getColorImage(id<MTLCommandQueue> cmdQueue=nil,ImagePtr image=nullptr)
```

Комментарий исходника

```
Return the color data of this framebuffer as an image.
If an input image is provided, it will be used to store the color data;
otherwise a new image of the required format will be created.
```

<a id="sym-1839039"></a>

## MetalFramebuffer::MetalFramebuffer

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MetalFramebuffer.h, строка 110 · prototype

```
MetalFramebuffer::MetalFramebuffer(id<MTLDevice> device,unsigned int width,unsigned int height,unsigned int channelCount,Image::BaseType baseType,id<MTLTexture> colorTexture=nil,bool encodeSrgb=false,MTLPixelFormat pixelFormat=MTLPixelFormatInvalid)
```

Вхождение вызова · строки 110–116

```
110 В теле другой функции вызывается MetalFramebuffer(id<MTLDevice> device, unsigned int width, unsigned int height, unsigned int channelCount, Image::BaseType baseType, id<MTLTexture> colorTexture = nil, bool encodeSrgb = false, MTLPixelFormat pixelFormat = MTLPixelFormatInvalid). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1839040"></a>

## MetalState::getSingleton

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MetalState.h, строка 26 · function

```
MetalState * MetalState::getSingleton()
```

AST · строки 26–33

```
28 Если (!singleton)
30   Записывает в singleton значение std::unique_ptr<MetalState>(new MetalState())
32 Возвращает singleton.get()
```

<a id="sym-1839041"></a>

## MetalState::MetalState

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MetalState.h, строка 35 · prototype

```
MetalState::MetalState()
```

Вхождение вызова · строки 35–35

```
35 В теле другой функции вызывается MetalState(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1839042"></a>

## MetalState::initialize

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MetalState.h, строка 37 · prototype

```
void MetalState::initialize(id<MTLDevice> mtlDevice,id<MTLCommandQueue> mtlCmdQueue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839043"></a>

## MetalState::initLinearToSRGBKernel

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MetalState.h, строка 38 · prototype

```
void MetalState::initLinearToSRGBKernel()
```

Реализация для этой записи пока не установлена.

<a id="sym-1839044"></a>

## MetalState::triggerProgrammaticCapture

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MetalState.h, строка 39 · prototype

```
void MetalState::triggerProgrammaticCapture()
```

Реализация для этой записи пока не установлена.

<a id="sym-1839045"></a>

## MetalState::stopProgrammaticCapture

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MetalState.h, строка 40 · prototype

```
void MetalState::stopProgrammaticCapture()
```

Реализация для этой записи пока не установлена.

<a id="sym-1839046"></a>

## MetalState::beginCommandBuffer

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MetalState.h, строка 41 · prototype

```
void MetalState::beginCommandBuffer()
```

Реализация для этой записи пока не установлена.

<a id="sym-1839047"></a>

## MetalState::beginEncoder

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MetalState.h, строка 42 · prototype

```
void MetalState::beginEncoder(MTLRenderPassDescriptor * renderpassDesc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839048"></a>

## MetalState::endEncoder

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MetalState.h, строка 43 · prototype

```
void MetalState::endEncoder()
```

Реализация для этой записи пока не установлена.

<a id="sym-1839049"></a>

## MetalState::endCommandBuffer

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MetalState.h, строка 44 · prototype

```
void MetalState::endCommandBuffer()
```

Реализация для этой записи пока не установлена.

<a id="sym-1839050"></a>

## MetalState::waitForCompletion

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MetalState.h, строка 46 · prototype

```
void MetalState::waitForCompletion()
```

Реализация для этой записи пока не установлена.

<a id="sym-1839051"></a>

## MetalState::currentFramebuffer

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MetalState.h, строка 48 · prototype

```
MaterialX::MetalFramebufferPtr MetalState::currentFramebuffer()
```

Реализация для этой записи пока не установлена.

<a id="sym-1839052"></a>

## MetalTextureHandler::create

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MetalTextureHandler.h, строка 33 · function

```
MetalTextureHandlerPtr MetalTextureHandler::create(id<MTLDevice> device,ImageLoaderPtr imageLoader)
```

AST · строки 33–36

```
35 Возвращает MetalTextureHandlerPtr(new MetalTextureHandler(device, imageLoader))
```

<a id="sym-1839053"></a>

## MetalTextureHandler::bindImage

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MetalTextureHandler.h, строка 41 · prototype

```
bool MetalTextureHandler::bindImage(ImagePtr image,const ImageSamplingProperties & samplingProperties)
```

Комментарий исходника

```
This method binds image and its corresponding sampling properties.
It also creates the underlying resource if needed.
Actual binding of texture and sampler to command encoder happens autoamt
```

<a id="sym-1839054"></a>

## MetalTextureHandler::bindImage

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MetalTextureHandler.h, строка 47 · prototype

```
bool MetalTextureHandler::bindImage(id<MTLRenderCommandEncoder> renderCmdEncoder,int textureUnit,ImagePtr image)
```

Комментарий исходника

```
Bind an image. This method will bind the texture to an active texture
unit as defined by the corresponding image description. The method
will fail if there are not enough available image units to bind to.
```

<a id="sym-1839055"></a>

## MetalTextureHandler::getSamplerState

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MetalTextureHandler.h, строка 52 · prototype

```
id<MTLSamplerState> MetalTextureHandler::getSamplerState(const ImageSamplingProperties & samplingProperties)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839056"></a>

## MetalTextureHandler::unbindImage

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MetalTextureHandler.h, строка 55 · prototype

```
bool MetalTextureHandler::unbindImage(ImagePtr image)
```

Комментарий исходника

```
Unbind an image.
```

<a id="sym-1839057"></a>

## MetalTextureHandler::getMTLTextureForImage

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MetalTextureHandler.h, строка 57 · prototype

```
id<MTLTexture> MetalTextureHandler::getMTLTextureForImage(unsigned int index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839058"></a>

## MetalTextureHandler::getMTLSamplerStateForImage

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MetalTextureHandler.h, строка 58 · prototype

```
id<MTLSamplerState> MetalTextureHandler::getMTLSamplerStateForImage(unsigned int index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839059"></a>

## MetalTextureHandler::createRenderResources

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MetalTextureHandler.h, строка 61 · prototype

```
bool MetalTextureHandler::createRenderResources(ImagePtr image,bool generateMipMaps,bool useAsRenderTarget=false)
```

Комментарий исходника

```
Create rendering resources for the given image.
```

<a id="sym-1839060"></a>

## MetalTextureHandler::releaseRenderResources

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MetalTextureHandler.h, строка 65 · prototype

```
void MetalTextureHandler::releaseRenderResources(ImagePtr image=nullptr)
```

Комментарий исходника

```
Release rendering resources for the given image, or for all cached images
if no image pointer is specified.
```

<a id="sym-1839061"></a>

## MetalTextureHandler::getBoundTextureLocation

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MetalTextureHandler.h, строка 68 · prototype

```
int MetalTextureHandler::getBoundTextureLocation(unsigned int resourceId)
```

Комментарий исходника

```
Return the bound texture location for a given resource
```

<a id="sym-1839062"></a>

## MetalTextureHandler::mapAddressModeToMetal

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MetalTextureHandler.h, строка 71 · prototype

```
MTLSamplerAddressMode MetalTextureHandler::mapAddressModeToMetal(ImageSamplingProperties::AddressMode addressModeEnum)
```

Комментарий исходника

```
Utility to map an address mode enumeration to an Metal address mode
```

<a id="sym-1839063"></a>

## MetalTextureHandler::mapFilterTypeToMetal

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MetalTextureHandler.h, строка 74 · prototype

```
void MetalTextureHandler::mapFilterTypeToMetal(ImageSamplingProperties::FilterType filterTypeEnum,bool enableMipmaps,MTLSamplerMinMagFilter & minMagFilter,MTLSamplerMipFilter & mipFilter)
```

Комментарий исходника

```
Utility to map a filter type enumeration to an Metal filter type
```

<a id="sym-1839064"></a>

## MetalTextureHandler::mapTextureFormatToMetal

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MetalTextureHandler.h, строка 77 · prototype

```
void MetalTextureHandler::mapTextureFormatToMetal(Image::BaseType baseType,unsigned int channelCount,bool srgb,MTLDataType & dataType,MTLPixelFormat & pixelFormat)
```

Комментарий исходника

```
Utility to map generic texture properties to Metal texture formats.
```

<a id="sym-1839065"></a>

## MetalTextureHandler::getTextureBaseTypeSize

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MetalTextureHandler.h, строка 80 · prototype

```
size_t MetalTextureHandler::getTextureBaseTypeSize(Image::BaseType baseType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839066"></a>

## MetalTextureHandler::getAssociatedMetalTexture

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MetalTextureHandler.h, строка 82 · prototype

```
id<MTLTexture> MetalTextureHandler::getAssociatedMetalTexture(ImagePtr image)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839067"></a>

## MetalTextureHandler::MetalTextureHandler

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MetalTextureHandler.h, строка 86 · prototype

```
MetalTextureHandler::MetalTextureHandler(id<MTLDevice> device,ImageLoaderPtr imageLoader)
```

Комментарий исходника

```
Protected constructor
```

<a id="sym-1839068"></a>

## MslMaterial::MslMaterial

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MslMaterial.h, строка 29 · function

```
MslMaterial::MslMaterial()
```

AST · строки 29–32

```
29 Инициализирует — : ShaderMaterial()
31 Пустое тело функции.
```

<a id="sym-1839069"></a>

## MslMaterial::~MslMaterial

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MslMaterial.h, строка 33 · function

```
MslMaterial::~MslMaterial()
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-1839070"></a>

## MslMaterial::create

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MslMaterial.h, строка 35 · function

```
MslMaterialPtr MslMaterial::create()
```

AST · строки 35–38

```
37 Возвращает std::make_shared<MslMaterial>()
```

<a id="sym-1839071"></a>

## MslMaterial::loadSource

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MslMaterial.h, строка 41 · prototype

```
bool MslMaterial::loadSource(const FilePath & vertexShaderFile,const FilePath & pixelShaderFile,bool hasTransparency)
```

Комментарий исходника

```
Load shader source from file.
```

<a id="sym-1839072"></a>

## MslMaterial::generateShader

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MslMaterial.h, строка 47 · prototype

```
bool MslMaterial::generateShader(GenContext & context)
```

Комментарий исходника

```
Generate a shader from our currently stored element and
the given generator context.
```

<a id="sym-1839073"></a>

## MslMaterial::generateShader

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MslMaterial.h, строка 50 · prototype

```
bool MslMaterial::generateShader(ShaderPtr hwShader)
```

Комментарий исходника

```
Generate a shader from the given hardware shader.
```

<a id="sym-1839074"></a>

## MslMaterial::copyShader

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MslMaterial.h, строка 53 · function

```
void MslMaterial::copyShader(MaterialPtr material)
```

AST · строки 53–57

```
55 Записывает в _hwShader значение std::static_pointer_cast<MslMaterial>(material)->_hwShader
56 Записывает в _glProgram значение std::static_pointer_cast<MslMaterial>(material)->_glProgram
```

<a id="sym-1839075"></a>

## MslMaterial::getProgram

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MslMaterial.h, строка 60 · function

```
MslProgramPtr MslMaterial::getProgram() const
```

AST · строки 60–63

```
62 Возвращает _glProgram
```

<a id="sym-1839076"></a>

## MslMaterial::bindShader

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MslMaterial.h, строка 66 · prototype

```
bool MslMaterial::bindShader() const
```

Комментарий исходника

```
Bind shader
```

<a id="sym-1839077"></a>

## MslMaterial::bindViewInformation

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MslMaterial.h, строка 69 · prototype

```
void MslMaterial::bindViewInformation(CameraPtr camera)
```

Комментарий исходника

```
Bind viewing information for this material.
```

<a id="sym-1839078"></a>

## MslMaterial::bindImages

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MslMaterial.h, строка 72 · prototype

```
void MslMaterial::bindImages(ImageHandlerPtr imageHandler,const FileSearchPath & searchPath,bool enableMipmaps=true)
```

Комментарий исходника

```
Bind all images for this material.
```

<a id="sym-1839079"></a>

## MslMaterial::unbindImages

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MslMaterial.h, строка 77 · prototype

```
void MslMaterial::unbindImages(ImageHandlerPtr imageHandler)
```

Комментарий исходника

```
Unbbind all images for this material.
```

<a id="sym-1839080"></a>

## MslMaterial::bindImage

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MslMaterial.h, строка 80 · prototype

```
ImagePtr MslMaterial::bindImage(const FilePath & filePath,const std::string & uniformName,ImageHandlerPtr imageHandler,const ImageSamplingProperties & samplingProperties)
```

Комментарий исходника

```
Bind a single image.
```

<a id="sym-1839081"></a>

## MslMaterial::bindLighting

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MslMaterial.h, строка 86 · prototype

```
void MslMaterial::bindLighting(LightHandlerPtr lightHandler,ImageHandlerPtr imageHandler,const ShadowState & shadowState)
```

Комментарий исходника

```
Bind lights to shader.
```

<a id="sym-1839082"></a>

## MslMaterial::bindMesh

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MslMaterial.h, строка 91 · prototype

```
void MslMaterial::bindMesh(MeshPtr mesh)
```

Комментарий исходника

```
Bind the given mesh to this material.
```

<a id="sym-1839083"></a>

## MslMaterial::bindPartition

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MslMaterial.h, строка 94 · prototype

```
bool MslMaterial::bindPartition(MeshPartitionPtr part) const
```

Комментарий исходника

```
Bind a mesh partition to this material.
```

<a id="sym-1839084"></a>

## MslMaterial::drawPartition

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MslMaterial.h, строка 97 · prototype

```
void MslMaterial::drawPartition(MeshPartitionPtr part) const
```

Комментарий исходника

```
Draw the given mesh partition.
```

<a id="sym-1839085"></a>

## MslMaterial::unbindGeometry

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MslMaterial.h, строка 100 · prototype

```
void MslMaterial::unbindGeometry()
```

Комментарий исходника

```
Unbind all geometry from this material.
```

<a id="sym-1839086"></a>

## MslMaterial::getPublicUniforms

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MslMaterial.h, строка 103 · prototype

```
VariableBlock * MslMaterial::getPublicUniforms() const
```

Комментарий исходника

```
Return the block of public uniforms for this material.
```

<a id="sym-1839087"></a>

## MslMaterial::findUniform

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MslMaterial.h, строка 106 · prototype

```
ShaderPort * MslMaterial::findUniform(const std::string & path) const
```

Комментарий исходника

```
Find a public uniform from its MaterialX path.
```

<a id="sym-1839088"></a>

## MslMaterial::modifyUniform

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MslMaterial.h, строка 109 · prototype

```
void MslMaterial::modifyUniform(const std::string & path,ConstValuePtr value,std::string valueString=EMPTY_STRING)
```

Комментарий исходника

```
Modify the value of the uniform with the given path.
```

<a id="sym-1839089"></a>

## MslMaterial::prepareUsedResources

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MslMaterial.h, строка 113 · prototype

```
void MslMaterial::prepareUsedResources(CameraPtr cam,GeometryHandlerPtr geometryHandler,ImageHandlerPtr imageHandler,LightHandlerPtr lightHandler)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839090"></a>

## MslMaterial::clearShader

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MslMaterial.h, строка 119 · prototype

```
void MslMaterial::clearShader()
```

Реализация для этой записи пока не установлена.

<a id="sym-1839091"></a>

## MslProgram::create

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MslPipelineStateObject.h, строка 38 · function

```
MslProgramPtr MslProgram::create()
```

AST · строки 38–41

```
40 Возвращает MslProgramPtr(new MslProgram())
```

<a id="sym-1839092"></a>

## MslProgram::~MslProgram

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MslPipelineStateObject.h, строка 44 · prototype

```
MslProgram::~MslProgram()
```

Комментарий исходника

```
Destructor
```

<a id="sym-1839093"></a>

## MslProgram::setStages

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MslPipelineStateObject.h, строка 51 · prototype

```
void MslProgram::setStages(ShaderPtr shader)
```

Комментарий исходника

```
Set up code stages to validate based on an input hardware shader.
@param shader Hardware shader to use
```

<a id="sym-1839094"></a>

## MslProgram::addStage

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MslPipelineStateObject.h, строка 57 · prototype

```
void MslProgram::addStage(const string & stage,const string & sourceCode)
```

Комментарий исходника

```
Set the code stages based on a list of stage strings.
Refer to the ordering of stages as defined by a HwShader.
@param stage Name of the shader stage.
@param sourceCode Source code of the shader stage.
```

<a id="sym-1839095"></a>

## MslProgram::getStageSourceCode

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MslPipelineStateObject.h, строка 61 · prototype

```
const string & MslProgram::getStageSourceCode(const string & stage) const
```

Комментарий исходника

```
Get source code string for a given stage.
@return Shader stage string. String is empty if not found.
```

<a id="sym-1839096"></a>

## MslProgram::clearStages

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MslPipelineStateObject.h, строка 64 · prototype

```
void MslProgram::clearStages()
```

Комментарий исходника

```
Clear out any existing stages
```

<a id="sym-1839097"></a>

## MslProgram::getShader

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MslPipelineStateObject.h, строка 67 · function

```
ShaderPtr MslProgram::getShader() const
```

AST · строки 67–70

```
69 Возвращает _shader
```

<a id="sym-1839098"></a>

## MslProgram::build

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MslPipelineStateObject.h, строка 82 · prototype

```
id<MTLRenderPipelineState> MslProgram::build(id<MTLDevice> device,MetalFramebufferPtr frameBuffer)
```

Комментарий исходника

```
Create the pipeline state object from stages specified
@param device MetalDevice that  pipeline state object is being created on.
@param framebuffer specifies information about output frame buffer.
An exception is thrown if the program cannot be created.
The exception will contain a list of program creation errors.
@return Pipeline State Object identifier.
```

<a id="sym-1839099"></a>

## MslProgram::Input::Input

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MslPipelineStateObject.h, строка 113 · function

```
MslProgram::Input::Input(int inputLocation,MTLDataType inputType,int inputSize,const string & inputPath)
```

AST · строки 113–120

```
113 Инициализирует — : location(inputLocation), resourceType(inputType), size(inputSize), isConstant(false), path(inputPath)
119 Пустое тело функции.
```

<a id="sym-1839100"></a>

## MslProgram::getUniformsList

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MslPipelineStateObject.h, строка 131 · prototype

```
const InputMap & MslProgram::getUniformsList()
```

Комментарий исходника

```
Get list of program input uniforms.
The program must have been created successfully first.
An exception is thrown if the parsing of the program for uniforms cannot be performed.
@return Program uniforms list.
```

<a id="sym-1839101"></a>

## MslProgram::getAttributesList

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MslPipelineStateObject.h, строка 137 · prototype

```
const InputMap & MslProgram::getAttributesList()
```

Комментарий исходника

```
Get list of program input attributes.
The program must have been created successfully first.
An exception is thrown if the parsing of the program for attribute cannot be performed.
@return Program attributes list.
```

<a id="sym-1839102"></a>

## MslProgram::findInputs

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MslPipelineStateObject.h, строка 144 · prototype

```
void MslProgram::findInputs(const string & variable,const InputMap & variableList,InputMap & foundList,bool exactMatch)
```

Комментарий исходника

```
Find the locations in the program which starts with a given variable name
@param variable Variable to search for
@param variableList List of program inputs to search
@param foundList Returned list of found program inputs. Empty if none found.
@param exactMatch Search for exact variable name match.
```

<a id="sym-1839103"></a>

## MslProgram::bind

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MslPipelineStateObject.h, строка 156 · prototype

```
bool MslProgram::bind(id<MTLRenderCommandEncoder> renderCmdEncoder)
```

Комментарий исходника

```
Bind the pipeline state object to the command encoder.
@param renderCmdEncoder encoder that binds the pipeline state object.
@return False if failed
```

<a id="sym-1839104"></a>

## MslProgram::prepareUsedResources

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MslPipelineStateObject.h, строка 165 · prototype

```
void MslProgram::prepareUsedResources(id<MTLRenderCommandEncoder> renderCmdEncoder,CameraPtr cam,GeometryHandlerPtr geometryHandler,ImageHandlerPtr imageHandler,LightHandlerPtr lightHandler)
```

Комментарий исходника

```
Bind inputs
@param renderCmdEncoder encoder that inputs will be bound to.
@param cam Camera object use to view the object
@param geometryHandler
@param imageHandler
@param lightHandler
@return void - No return value
```

<a id="sym-1839105"></a>

## MslProgram::hasUniform

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MslPipelineStateObject.h, строка 172 · prototype

```
bool MslProgram::hasUniform(const string & name)
```

Комментарий исходника

```
Return true if a uniform with the given name is present.
```

<a id="sym-1839106"></a>

## MslProgram::bindUniform

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MslPipelineStateObject.h, строка 175 · prototype

```
void MslProgram::bindUniform(const string & name,ConstValuePtr value,bool errorIfMissing=true)
```

Комментарий исходника

```
Bind a value to the uniform with the given name.
```

<a id="sym-1839107"></a>

## MslProgram::bindAttribute

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MslPipelineStateObject.h, строка 183 · prototype

```
void MslProgram::bindAttribute(id<MTLRenderCommandEncoder> renderCmdEncoder,const MslProgram::InputMap & inputs,MeshPtr mesh)
```

Комментарий исходника

```
Bind attribute buffers to attribute inputs.
A hardware buffer of the given attribute type is created and bound to the program locations
for the input attribute.
@param renderCmdEncoder Metal Render Command Encoder that the attribute being bind to
@param inputs Attribute inputs to bind to
@param mesh Mesh containing streams to bind
```

<a id="sym-1839108"></a>

## MslProgram::bindPartition

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MslPipelineStateObject.h, строка 188 · prototype

```
void MslProgram::bindPartition(MeshPartitionPtr partition)
```

Комментарий исходника

```
Bind input geometry partition (indexing)
```

<a id="sym-1839109"></a>

## MslProgram::bindMesh

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MslPipelineStateObject.h, строка 191 · prototype

```
void MslProgram::bindMesh(id<MTLRenderCommandEncoder> renderCmdEncoder,MeshPtr mesh)
```

Комментарий исходника

```
Bind input geometry streams
```

<a id="sym-1839110"></a>

## MslProgram::getIndexBuffer

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MslPipelineStateObject.h, строка 194 · function

```
id<MTLBuffer> MslProgram::getIndexBuffer(MeshPartitionPtr mesh)
```

AST · строки 194–199

```
196 Если (_indexBufferIds.find(mesh) != _indexBufferIds.end())
197   Возвращает _indexBufferIds[mesh]
198 Возвращает nil
```

<a id="sym-1839111"></a>

## MslProgram::unbindGeometry

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MslPipelineStateObject.h, строка 202 · prototype

```
void MslProgram::unbindGeometry()
```

Комментарий исходника

```
Unbind any bound geometry
```

<a id="sym-1839112"></a>

## MslProgram::bindTextures

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MslPipelineStateObject.h, строка 205 · prototype

```
void MslProgram::bindTextures(id<MTLRenderCommandEncoder> renderCmdEncoder,LightHandlerPtr lightHandler,ImageHandlerPtr imageHandler)
```

Комментарий исходника

```
Bind any input textures
```

<a id="sym-1839113"></a>

## MslProgram::bindTexture

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MslPipelineStateObject.h, строка 209 · prototype

```
void MslProgram::bindTexture(ImageHandlerPtr imageHandler,string shaderTextureName,ImagePtr imagePtr,ImageSamplingProperties samplingProperties)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839114"></a>

## MslProgram::bindLighting

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MslPipelineStateObject.h, строка 215 · prototype

```
void MslProgram::bindLighting(LightHandlerPtr lightHandler,ImageHandlerPtr imageHandler)
```

Комментарий исходника

```
Bind lighting
```

<a id="sym-1839115"></a>

## MslProgram::bindViewInformation

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MslPipelineStateObject.h, строка 218 · prototype

```
void MslProgram::bindViewInformation(CameraPtr camera)
```

Комментарий исходника

```
Bind view information
```

<a id="sym-1839116"></a>

## MslProgram::bindTimeAndFrame

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MslPipelineStateObject.h, строка 221 · prototype

```
void MslProgram::bindTimeAndFrame(float time=0.0f,float frame=1.0f)
```

Комментарий исходника

```
Bind time and frame
```

<a id="sym-1839117"></a>

## MslProgram::isTransparent

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MslPipelineStateObject.h, строка 228 · function

```
bool MslProgram::isTransparent() const
```

AST · строки 228–228

```
228 Возвращает _alphaBlendingEnabled
```

<a id="sym-1839118"></a>

## MslProgram::setEnableMipMaps

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MslPipelineStateObject.h, строка 231 · function

```
void MslProgram::setEnableMipMaps(bool enableMipMapping)
```

Выполняет присваивание _enableMipMapping из enableMipMapping. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 231–231

```
231 Записывает в _enableMipMapping значение enableMipMapping
```

<a id="sym-1839119"></a>

## MslProgram::printUniforms

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MslPipelineStateObject.h, строка 234 · prototype

```
void MslProgram::printUniforms(std::ostream & outputStream)
```

Комментарий исходника

```
Print all uniforms to the given stream.
```

<a id="sym-1839120"></a>

## MslProgram::printAttributes

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MslPipelineStateObject.h, строка 237 · prototype

```
void MslProgram::printAttributes(std::ostream & outputStream)
```

Комментарий исходника

```
Print all attributes to the given stream.
```

<a id="sym-1839121"></a>

## MslProgram::MslProgram

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MslPipelineStateObject.h, строка 246 · prototype

```
MslProgram::MslProgram()
```

Реализация для этой записи пока не установлена.

<a id="sym-1839122"></a>

## MslProgram::updateUniformsList

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MslPipelineStateObject.h, строка 249 · prototype

```
const InputMap & MslProgram::updateUniformsList()
```

Комментарий исходника

```
Update a list of program input uniforms
```

<a id="sym-1839123"></a>

## MslProgram::updateAttributesList

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MslPipelineStateObject.h, строка 252 · prototype

```
const InputMap & MslProgram::updateAttributesList()
```

Комментарий исходника

```
Update a list of program input attributes
```

<a id="sym-1839124"></a>

## MslProgram::clearInputLists

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MslPipelineStateObject.h, строка 255 · prototype

```
void MslProgram::clearInputLists()
```

Комментарий исходника

```
Clear out any cached input lists
```

<a id="sym-1839125"></a>

## MslProgram::findUniformValue

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MslPipelineStateObject.h, строка 259 · prototype

```
ConstValuePtr MslProgram::findUniformValue(const string & uniformName,const InputMap & uniformList)
```

Комментарий исходника

```
Utility to find a uniform value in an uniform list.
If uniform cannot be found a null pointer will be return.
```

<a id="sym-1839126"></a>

## MslProgram::bindTexture

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MslPipelineStateObject.h, строка 262 · prototype

```
ImagePtr MslProgram::bindTexture(id<MTLRenderCommandEncoder> renderCmdEncoder,unsigned int uniformLocation,const FilePath & filePath,ImageSamplingProperties samplingProperties,ImageHandlerPtr imageHandler)
```

Комментарий исходника

```
Bind an individual texture to a program uniform location
```

<a id="sym-1839127"></a>

## MslProgram::bindTexture

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MslPipelineStateObject.h, строка 269 · prototype

```
ImagePtr MslProgram::bindTexture(id<MTLRenderCommandEncoder> renderCmdEncoder,unsigned int uniformLocation,ImagePtr imagePtr,ImageHandlerPtr imageHandler)
```

Комментарий исходника

```
Bind an individual texture to a program uniform location
```

<a id="sym-1839128"></a>

## MslProgram::bindUniformBuffers

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MslPipelineStateObject.h, строка 274 · prototype

```
void MslProgram::bindUniformBuffers(id<MTLRenderCommandEncoder> renderCmdEncoder,LightHandlerPtr lightHandler,CameraPtr camera)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839129"></a>

## MslProgram::reset

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MslPipelineStateObject.h, строка 279 · prototype

```
void MslProgram::reset()
```

Комментарий исходника

```
Delete any currently created pso
```

<a id="sym-1839130"></a>

## MslProgram::mapTypeToMetalType

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MslPipelineStateObject.h, строка 282 · prototype

```
MTLDataType MslProgram::mapTypeToMetalType(TypeDesc type)
```

Комментарий исходника

```
Utility to map a MaterialX type to an METAL type
```

<a id="sym-1839131"></a>

## MslRenderer::create

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MslRenderer.h, строка 47 · prototype

```
MslRendererPtr MslRenderer::create(unsigned int width=512,unsigned int height=512,Image::BaseType baseType=Image::BaseType::UINT8)
```

Комментарий исходника

```
Create a MSL renderer instance
```

<a id="sym-1839132"></a>

## MslRenderer::createImageHandler

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MslRenderer.h, строка 50 · function

```
ImageHandlerPtr MslRenderer::createImageHandler(ImageLoaderPtr imageLoader)
```

Возвращает результат MetalTextureHandler::create с аргументами _device, imageLoader. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–53

```
52 Возвращает MetalTextureHandler::create(_device, imageLoader)
```

<a id="sym-1839133"></a>

## MslRenderer::getMetalDevice

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MslRenderer.h, строка 56 · prototype

```
id<MTLDevice> MslRenderer::getMetalDevice() const
```

Комментарий исходника

```
Returns Metal Device used for rendering
```

<a id="sym-1839134"></a>

## MslRenderer::~MslRenderer

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MslRenderer.h, строка 59 · function

```
MslRenderer::~MslRenderer()
```

AST · строки 59–59

```
59 Пустое тело функции.
```

<a id="sym-1839135"></a>

## MslRenderer::initialize

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MslRenderer.h, строка 68 · prototype

```
void MslRenderer::initialize(RenderContextHandle renderContextHandle=nullptr)
```

Комментарий исходника

```
Internal initialization of stages and OpenGL constructs
required for program validation and rendering.
An exception is thrown on failure.
The exception will contain a list of initialization errors.
```

<a id="sym-1839136"></a>

## MslRenderer::createProgram

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MslRenderer.h, строка 76 · prototype

```
void MslRenderer::createProgram(ShaderPtr shader)
```

Комментарий исходника

```
Create MSL program based on an input shader
@param shader Input HwShader
```

<a id="sym-1839137"></a>

## MslRenderer::createProgram

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MslRenderer.h, строка 80 · prototype

```
void MslRenderer::createProgram(const StageMap & stages)
```

Комментарий исходника

```
Create MSL program based on shader stage source code.
@param stages Map of name and source code for the shader stages.
```

<a id="sym-1839138"></a>

## MslRenderer::validateInputs

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MslRenderer.h, строка 83 · prototype

```
void MslRenderer::validateInputs()
```

Комментарий исходника

```
Validate inputs for the program
```

<a id="sym-1839139"></a>

## MslRenderer::updateUniform

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MslRenderer.h, строка 86 · prototype

```
void MslRenderer::updateUniform(const string & name,ConstValuePtr value)
```

Комментарий исходника

```
Update the program with value of the uniform.
```

<a id="sym-1839140"></a>

## MslRenderer::setSize

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MslRenderer.h, строка 89 · prototype

```
void MslRenderer::setSize(unsigned int width,unsigned int height)
```

Комментарий исходника

```
Set the size of the rendered image
```

<a id="sym-1839141"></a>

## MslRenderer::render

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MslRenderer.h, строка 92 · prototype

```
void MslRenderer::render()
```

Комментарий исходника

```
Render the current program to an offscreen buffer.
```

<a id="sym-1839142"></a>

## MslRenderer::renderTextureSpace

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MslRenderer.h, строка 95 · prototype

```
void MslRenderer::renderTextureSpace(const Vector2 & uvMin,const Vector2 & uvMax)
```

Комментарий исходника

```
Render the current program in texture space to an off-screen buffer.
```

<a id="sym-1839143"></a>

## MslRenderer::captureImage

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MslRenderer.h, строка 102 · prototype

```
ImagePtr MslRenderer::captureImage(ImagePtr image=nullptr)
```

Комментарий исходника

```
Capture the current contents of the off-screen hardware buffer as an image.
```

<a id="sym-1839144"></a>

## MslRenderer::getFramebuffer

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MslRenderer.h, строка 105 · function

```
MetalFramebufferPtr MslRenderer::getFramebuffer() const
```

AST · строки 105–108

```
107 Возвращает _framebuffer
```

<a id="sym-1839145"></a>

## MslRenderer::getProgram

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MslRenderer.h, строка 111 · function

```
MslProgramPtr MslRenderer::getProgram()
```

AST · строки 111–114

```
113 Возвращает _program
```

<a id="sym-1839146"></a>

## MslRenderer::setScreenColor

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MslRenderer.h, строка 117 · function

```
void MslRenderer::setScreenColor(const Color3 & screenColor)
```

Выполняет присваивание _screenColor из screenColor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 117–120

```
119 Записывает в _screenColor значение screenColor
```

<a id="sym-1839147"></a>

## MslRenderer::getScreenColor

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MslRenderer.h, строка 123 · function

```
Color3 MslRenderer::getScreenColor() const
```

AST · строки 123–126

```
125 Возвращает _screenColor
```

<a id="sym-1839148"></a>

## MslRenderer::MslRenderer

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MslRenderer.h, строка 131 · prototype

```
MslRenderer::MslRenderer(unsigned int width,unsigned int height,Image::BaseType baseType)
```

Вхождение вызова · строки 131–131

```
131 В теле другой функции вызывается MslRenderer(unsigned int width, unsigned int height, Image::BaseType baseType). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1839149"></a>

## MslRenderer::triggerProgrammaticCapture

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MslRenderer.h, строка 133 · prototype

```
void MslRenderer::triggerProgrammaticCapture()
```

Реализация для этой записи пока не установлена.

<a id="sym-1839150"></a>

## MslRenderer::stopProgrammaticCapture

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MslRenderer.h, строка 134 · prototype

```
void MslRenderer::stopProgrammaticCapture()
```

Реализация для этой записи пока не установлена.

<a id="sym-1839151"></a>

## MslRenderer::createFrameBuffer

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/MslRenderer.h, строка 136 · prototype

```
void MslRenderer::createFrameBuffer(bool encodeSrgb)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839152"></a>

## TextureBakerMsl::create

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/TextureBaker.h, строка 34 · function

```
TextureBakerPtr TextureBakerMsl::create(unsigned int width=1024,unsigned int height=1024,Image::BaseType baseType=Image::BaseType::UINT8)
```

AST · строки 34–37

```
36 Возвращает TextureBakerPtr(new TextureBakerMsl(width, height, baseType))
```

<a id="sym-1839153"></a>

## TextureBakerMsl::TextureBakerMsl

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderMsl/TextureBaker.h, строка 40 · prototype

```
TextureBakerMsl::TextureBakerMsl(unsigned int width,unsigned int height,Image::BaseType baseType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839154"></a>

## OslRenderer::create

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderOsl/OslRenderer.h, строка 36 · prototype

```
OslRendererPtr OslRenderer::create(unsigned int width=512,unsigned int height=512,Image::BaseType baseType=Image::BaseType::UINT8)
```

Комментарий исходника

```
Create an OSL renderer instance
```

<a id="sym-1839155"></a>

## OslRenderer::~OslRenderer

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderOsl/OslRenderer.h, строка 39 · prototype

```
OslRenderer::~OslRenderer()
```

Комментарий исходника

```
Destructor
```

<a id="sym-1839156"></a>

## OslRenderer::initialize

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderOsl/OslRenderer.h, строка 50 · prototype

```
void OslRenderer::initialize(RenderContextHandle renderContextHandle=nullptr)
```

Комментарий исходника

```
Internal initialization required for program validation and rendering.
An exception is thrown on failure.
The exception will contain a list of initialization errors.
```

<a id="sym-1839157"></a>

## OslRenderer::createProgram

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderOsl/OslRenderer.h, строка 67 · prototype

```
void OslRenderer::createProgram(ShaderPtr shader)
```

Комментарий исходника

```
Create OSL program based on an input shader

A valid executable and include path must be specified before calling this method.
setOslCompilerExecutable(), and setOslIncludePath().

Additionally setOslOutputFilePath() should be set to allow for output of .osl and .oso
files to the appropriate path location to be used as input for render validation.

If render validation is not required, then the same temporary name will be used for
all shaders validated using this method.
@param shader Input shader
```

<a id="sym-1839158"></a>

## OslRenderer::createProgram

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderOsl/OslRenderer.h, строка 71 · prototype

```
void OslRenderer::createProgram(const StageMap & stages)
```

Комментарий исходника

```
Create OSL program based on shader stage source code.
@param stages Map of name and source code for the shader stages.
```

<a id="sym-1839159"></a>

## OslRenderer::validateInputs

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderOsl/OslRenderer.h, строка 75 · prototype

```
void OslRenderer::validateInputs()
```

Комментарий исходника

```
Validate inputs for the compiled OSL program.
Note: Currently no validation has been implemented.
```

<a id="sym-1839160"></a>

## OslRenderer::setSize

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderOsl/OslRenderer.h, строка 78 · prototype

```
void OslRenderer::setSize(unsigned int width,unsigned int height)
```

Комментарий исходника

```
Set the size for rendered image
```

<a id="sym-1839161"></a>

## OslRenderer::render

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderOsl/OslRenderer.h, строка 87 · prototype

```
void OslRenderer::render()
```

Комментарий исходника

```
Render OSL program to disk.
This is done by using either "testshade" or "testrender".
Currently only "testshade" is supported.

Usage of both executables requires compiled source (.oso) files as input.
A shader output must be set before running this test via the setOslOutputName() method to
ensure that the appropriate .oso files can be located.
```

<a id="sym-1839162"></a>

## OslRenderer::captureImage

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderOsl/OslRenderer.h, строка 94 · prototype

```
ImagePtr OslRenderer::captureImage(ImagePtr image=nullptr)
```

Комментарий исходника

```
Capture the current rendered output as an image.
```

<a id="sym-1839163"></a>

## OslRenderer::setOslCompilerExecutable

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderOsl/OslRenderer.h, строка 103 · function

```
void OslRenderer::setOslCompilerExecutable(const FilePath & executableFilePath)
```

Выполняет присваивание _oslCompilerExecutable из executableFilePath. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 103–106

```
105 Записывает в _oslCompilerExecutable значение executableFilePath
```

<a id="sym-1839164"></a>

## OslRenderer::setOslIncludePath

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderOsl/OslRenderer.h, строка 111 · function

```
void OslRenderer::setOslIncludePath(const FileSearchPath & dirPath)
```

Выполняет присваивание _oslIncludePath из dirPath. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 111–114

```
113 Записывает в _oslIncludePath значение dirPath
```

<a id="sym-1839165"></a>

## OslRenderer::setOslOutputFilePath

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderOsl/OslRenderer.h, строка 118 · function

```
void OslRenderer::setOslOutputFilePath(const FilePath & dirPath)
```

Выполняет присваивание _oslOutputFilePath из dirPath. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 118–121

```
120 Записывает в _oslOutputFilePath значение dirPath
```

<a id="sym-1839166"></a>

## OslRenderer::setShaderParameterOverrides

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderOsl/OslRenderer.h, строка 125 · function

```
void OslRenderer::setShaderParameterOverrides(const StringVec & parameterOverrides)
```

Выполняет присваивание _oslShaderParameterOverrides из parameterOverrides. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 125–128

```
127 Записывает в _oslShaderParameterOverrides значение parameterOverrides
```

<a id="sym-1839167"></a>

## OslRenderer::setEnvShaderParameterOverrides

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderOsl/OslRenderer.h, строка 132 · function

```
void OslRenderer::setEnvShaderParameterOverrides(const StringVec & parameterOverrides)
```

Выполняет присваивание _envOslShaderParameterOverrides из parameterOverrides. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 132–135

```
134 Записывает в _envOslShaderParameterOverrides значение parameterOverrides
```

<a id="sym-1839168"></a>

## OslRenderer::setOslShaderOutput

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderOsl/OslRenderer.h, строка 143 · function

```
void OslRenderer::setOslShaderOutput(const string & outputName,const string & outputType)
```

AST · строки 143–147

```
145 Записывает в _oslShaderOutputName значение outputName
146 Записывает в _oslShaderOutputType значение outputType
```

<a id="sym-1839169"></a>

## OslRenderer::setOslTestShadeExecutable

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderOsl/OslRenderer.h, строка 152 · function

```
void OslRenderer::setOslTestShadeExecutable(const FilePath & executableFilePath)
```

Выполняет присваивание _oslTestShadeExecutable из executableFilePath. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 152–155

```
154 Записывает в _oslTestShadeExecutable значение executableFilePath
```

<a id="sym-1839170"></a>

## OslRenderer::setOslTestRenderExecutable

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderOsl/OslRenderer.h, строка 160 · function

```
void OslRenderer::setOslTestRenderExecutable(const FilePath & executableFilePath)
```

Выполняет присваивание _oslTestRenderExecutable из executableFilePath. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 160–163

```
162 Записывает в _oslTestRenderExecutable значение executableFilePath
```

<a id="sym-1839171"></a>

## OslRenderer::setOslTestRenderSceneTemplateFile

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderOsl/OslRenderer.h, строка 170 · function

```
void OslRenderer::setOslTestRenderSceneTemplateFile(const FilePath & templateFilePath)
```

Выполняет присваивание _oslTestRenderSceneTemplateFile из templateFilePath. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 170–173

```
172 Записывает в _oslTestRenderSceneTemplateFile значение templateFilePath
```

<a id="sym-1839172"></a>

## OslRenderer::setOslShaderName

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderOsl/OslRenderer.h, строка 178 · function

```
void OslRenderer::setOslShaderName(const string & shaderName)
```

Выполняет присваивание _oslShaderName из shaderName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 178–181

```
180 Записывает в _oslShaderName значение shaderName
```

<a id="sym-1839173"></a>

## OslRenderer::setOslUtilityOSOPath

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderOsl/OslRenderer.h, строка 186 · function

```
void OslRenderer::setOslUtilityOSOPath(const FilePath & dirPath)
```

Выполняет присваивание _oslUtilityOSOPath из dirPath. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 186–189

```
188 Записывает в _oslUtilityOSOPath значение dirPath
```

<a id="sym-1839174"></a>

## OslRenderer::useTestRender

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderOsl/OslRenderer.h, строка 194 · function

```
void OslRenderer::useTestRender(bool useTestRender)
```

Выполняет присваивание _useTestRender из useTestRender. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 194–197

```
196 Записывает в _useTestRender значение useTestRender
```

<a id="sym-1839175"></a>

## OslRenderer::setRaysPerPixelLit

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderOsl/OslRenderer.h, строка 200 · function

```
void OslRenderer::setRaysPerPixelLit(int rays)
```

Выполняет присваивание _raysPerPixelLit из rays. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 200–203

```
202 Записывает в _raysPerPixelLit значение rays
```

<a id="sym-1839176"></a>

## OslRenderer::setRaysPerPixelUnlit

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderOsl/OslRenderer.h, строка 206 · function

```
void OslRenderer::setRaysPerPixelUnlit(int rays)
```

Выполняет присваивание _raysPerPixelUnlit из rays. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 206–209

```
208 Записывает в _raysPerPixelUnlit значение rays
```

<a id="sym-1839177"></a>

## OslRenderer::compileOSL

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderOsl/OslRenderer.h, строка 214 · prototype

```
void OslRenderer::compileOSL(const FilePath & oslFilePath)
```

Комментарий исходника

```

Compile OSL code stored in a file. Will throw an exception if an error occurs.
@param oslFilePath OSL file path.
```

<a id="sym-1839178"></a>

## OslRenderer::shadeOSL

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderOsl/OslRenderer.h, строка 224 · prototype

```
void OslRenderer::shadeOSL(const FilePath & dirPath,const string & shaderName,const string & outputName)
```

Комментарий исходника

```

Shade using OSO input file. Will throw an exception if an error occurs.
@param dirPath Path to location containing input .oso file.
@param shaderName Name of OSL shader. A corresponding .oso file is assumed to exist in the output path folder.
@param outputName Name of OSL shader output to use.
```

<a id="sym-1839179"></a>

## OslRenderer::renderOSL

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderOsl/OslRenderer.h, строка 231 · prototype

```
void OslRenderer::renderOSL(const FilePath & dirPath,const string & shaderName,const string & outputName)
```

Комментарий исходника

```

Render using OSO input file. Will throw an exception if an error occurs.
@param dirPath Path to location containing input .oso file.
@param shaderName Name of OSL shader. A corresponding .oso file is assumed to exist in the output path folder.
@param outputName Name of OSL shader output to use.
```

<a id="sym-1839180"></a>

## OslRenderer::OslRenderer

Source/ThirdParty/MaterialX/Deploy/MaterialX-1.39.4/include/MaterialXRenderOsl/OslRenderer.h, строка 234 · prototype

```
OslRenderer::OslRenderer(unsigned int width,unsigned int height,Image::BaseType baseType)
```

Комментарий исходника

```
Constructor
```

<a id="sym-1839181"></a>

## NS::Array::array

Source/ThirdParty/MetalCPP/Foundation/NSArray.hpp, строка 36 · prototype

```
Array * NS::Array::array()
```

[Разбор связанной реализации](symbols-1840.md#sym-1839191)

<a id="sym-1839182"></a>

## NS::Array::array

Source/ThirdParty/MetalCPP/Foundation/NSArray.hpp, строка 37 · prototype

```
Array * NS::Array::array(const Object * pObject)
```

[Разбор связанной реализации](symbols-1840.md#sym-1839192)

<a id="sym-1839183"></a>

## NS::Array::array

Source/ThirdParty/MetalCPP/Foundation/NSArray.hpp, строка 38 · prototype

```
Array * NS::Array::array(const Object * const * pObjects,UInteger count)
```

[Разбор связанной реализации](symbols-1840.md#sym-1839193)

<a id="sym-1839184"></a>

## NS::Array::alloc

Source/ThirdParty/MetalCPP/Foundation/NSArray.hpp, строка 40 · prototype

```
Array * NS::Array::alloc()
```

[Разбор связанной реализации](symbols-1840.md#sym-1839194)

<a id="sym-1839185"></a>

## NS::Array::init

Source/ThirdParty/MetalCPP/Foundation/NSArray.hpp, строка 42 · prototype

```
Array * NS::Array::init()
```

[Разбор связанной реализации](symbols-1840.md#sym-1839195)

<a id="sym-1839186"></a>

## NS::Array::init

Source/ThirdParty/MetalCPP/Foundation/NSArray.hpp, строка 43 · prototype

```
Array * NS::Array::init(const Object * const * pObjects,UInteger count)
```

[Разбор связанной реализации](symbols-1840.md#sym-1839196)

<a id="sym-1839187"></a>

## NS::Array::init

Source/ThirdParty/MetalCPP/Foundation/NSArray.hpp, строка 44 · prototype

```
Array * NS::Array::init(const class Coder * pCoder)
```

[Разбор связанной реализации](symbols-1840.md#sym-1839197)

<a id="sym-1839188"></a>

## NS::Array::object

Source/ThirdParty/MetalCPP/Foundation/NSArray.hpp, строка 47 · prototype

```
_Object * NS::Array::object(UInteger index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839189"></a>

## NS::Array::count

Source/ThirdParty/MetalCPP/Foundation/NSArray.hpp, строка 48 · prototype

```
UInteger NS::Array::count() const
```

[Разбор связанной реализации](symbols-1840.md#sym-1839198)

<a id="sym-1839190"></a>

## NS::Array::objectEnumerator

Source/ThirdParty/MetalCPP/Foundation/NSArray.hpp, строка 49 · prototype

```
Enumerator<Object> * NS::Array::objectEnumerator() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839191"></a>

## NS::Array::array

Source/ThirdParty/MetalCPP/Foundation/NSArray.hpp, строка 55 · function

```
_NS_INLINE NS::Array * NS::Array::array()
```

Границы Ctags · строки 55–58

```
57 Возвращает Object::sendMessage<Array*>(_NS_PRIVATE_CLS(NSArray), _NS_PRIVATE_SEL(array))
```

<a id="sym-1839192"></a>

## NS::Array::array

Source/ThirdParty/MetalCPP/Foundation/NSArray.hpp, строка 62 · function

```
_NS_INLINE NS::Array * NS::Array::array(const Object * pObject)
```

Границы Ctags · строки 62–65

```
64 Возвращает Object::sendMessage<Array*>(_NS_PRIVATE_CLS(NSArray), _NS_PRIVATE_SEL(arrayWithObject_), pObject)
```

<a id="sym-1839193"></a>

## NS::Array::array

Source/ThirdParty/MetalCPP/Foundation/NSArray.hpp, строка 69 · function

```
_NS_INLINE NS::Array * NS::Array::array(const Object * const * pObjects,UInteger count)
```

Границы Ctags · строки 69–72

```
71 Возвращает Object::sendMessage<Array*>(_NS_PRIVATE_CLS(NSArray), _NS_PRIVATE_SEL(arrayWithObjects_count_), pObjects, count)
```

<a id="sym-1839194"></a>

## NS::Array::alloc

Source/ThirdParty/MetalCPP/Foundation/NSArray.hpp, строка 76 · function

```
_NS_INLINE NS::Array * NS::Array::alloc()
```

Границы Ctags · строки 76–79

```
78 Возвращает NS::Object::alloc<Array>(_NS_PRIVATE_CLS(NSArray))
```

<a id="sym-1839195"></a>

## NS::Array::init

Source/ThirdParty/MetalCPP/Foundation/NSArray.hpp, строка 83 · function

```
_NS_INLINE NS::Array * NS::Array::init()
```

Границы Ctags · строки 83–86

```
85 Возвращает NS::Object::init<Array>()
```

<a id="sym-1839196"></a>

## NS::Array::init

Source/ThirdParty/MetalCPP/Foundation/NSArray.hpp, строка 90 · function

```
_NS_INLINE NS::Array * NS::Array::init(const Object * const * pObjects,UInteger count)
```

Границы Ctags · строки 90–93

```
92 Возвращает Object::sendMessage<Array*>(this, _NS_PRIVATE_SEL(initWithObjects_count_), pObjects, count)
```

<a id="sym-1839197"></a>

## NS::Array::init

Source/ThirdParty/MetalCPP/Foundation/NSArray.hpp, строка 97 · function

```
_NS_INLINE NS::Array * NS::Array::init(const class Coder * pCoder)
```

Границы Ctags · строки 97–100

```
99 Возвращает Object::sendMessage<Array*>(this, _NS_PRIVATE_SEL(initWithCoder_), pCoder)
```

<a id="sym-1839198"></a>

## NS::Array::count

Source/ThirdParty/MetalCPP/Foundation/NSArray.hpp, строка 104 · function

```
_NS_INLINE NS::UInteger NS::Array::count() const
```

Границы Ctags · строки 104–107

```
106 Возвращает Object::sendMessage<UInteger>(this, _NS_PRIVATE_SEL(count))
```

<a id="sym-1839199"></a>

## NS::Array::object

Source/ThirdParty/MetalCPP/Foundation/NSArray.hpp, строка 112 · function

```
_NS_INLINE _Object * NS::Array::object(UInteger index) const
```

Границы Ctags · строки 112–115

```
114 Возвращает Object::sendMessage<_Object*>(this, _NS_PRIVATE_SEL(objectAtIndex_), index)
```

<a id="sym-1839200"></a>

## NS::Array::objectEnumerator

Source/ThirdParty/MetalCPP/Foundation/NSArray.hpp, строка 119 · function

```
_NS_INLINE NS::Enumerator<NS::Object> * NS::Array::objectEnumerator() const
```

Границы Ctags · строки 119–122

```
121 Возвращает NS::Object::sendMessage<Enumerator<NS::Object>*>(this, _NS_PRIVATE_SEL(objectEnumerator))
```

<a id="sym-1839201"></a>

## NS::AutoreleasePool::alloc

Source/ThirdParty/MetalCPP/Foundation/NSAutoreleasePool.hpp, строка 37 · prototype

```
AutoreleasePool * NS::AutoreleasePool::alloc()
```

[Разбор связанной реализации](symbols-1840.md#sym-1839206)

<a id="sym-1839202"></a>

## NS::AutoreleasePool::init

Source/ThirdParty/MetalCPP/Foundation/NSAutoreleasePool.hpp, строка 38 · prototype

```
AutoreleasePool * NS::AutoreleasePool::init()
```

[Разбор связанной реализации](symbols-1840.md#sym-1839207)

<a id="sym-1839203"></a>

## NS::AutoreleasePool::drain

Source/ThirdParty/MetalCPP/Foundation/NSAutoreleasePool.hpp, строка 40 · prototype

```
void NS::AutoreleasePool::drain()
```

Реализация для этой записи пока не установлена.

<a id="sym-1839204"></a>

## NS::AutoreleasePool::addObject

Source/ThirdParty/MetalCPP/Foundation/NSAutoreleasePool.hpp, строка 42 · prototype

```
void NS::AutoreleasePool::addObject(Object * pObject)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839205"></a>

## NS::AutoreleasePool::showPools

Source/ThirdParty/MetalCPP/Foundation/NSAutoreleasePool.hpp, строка 44 · prototype

```
void NS::AutoreleasePool::showPools()
```

Реализация для этой записи пока не установлена.

<a id="sym-1839206"></a>

## NS::AutoreleasePool::alloc

Source/ThirdParty/MetalCPP/Foundation/NSAutoreleasePool.hpp, строка 50 · function

```
_NS_INLINE NS::AutoreleasePool * NS::AutoreleasePool::alloc()
```

Границы Ctags · строки 50–53

```
52 Возвращает NS::Object::alloc<AutoreleasePool>(_NS_PRIVATE_CLS(NSAutoreleasePool))
```

<a id="sym-1839207"></a>

## NS::AutoreleasePool::init

Source/ThirdParty/MetalCPP/Foundation/NSAutoreleasePool.hpp, строка 57 · function

```
_NS_INLINE NS::AutoreleasePool * NS::AutoreleasePool::init()
```

Границы Ctags · строки 57–60

```
59 Возвращает NS::Object::init<AutoreleasePool>()
```

<a id="sym-1839208"></a>

## NS::AutoreleasePool::drain

Source/ThirdParty/MetalCPP/Foundation/NSAutoreleasePool.hpp, строка 64 · function

```
_NS_INLINE void NS::AutoreleasePool::drain()
```

Границы Ctags · строки 64–67

```
66 Вызывает Object::sendMessage<void>(this, _NS_PRIVATE_SEL(drain))
```

<a id="sym-1839209"></a>

## NS::AutoreleasePool::addObject

Source/ThirdParty/MetalCPP/Foundation/NSAutoreleasePool.hpp, строка 71 · function

```
_NS_INLINE void NS::AutoreleasePool::addObject(Object * pObject)
```

Границы Ctags · строки 71–74

```
73 Вызывает Object::sendMessage<void>(this, _NS_PRIVATE_SEL(addObject_), pObject)
```

<a id="sym-1839210"></a>

## NS::AutoreleasePool::showPools

Source/ThirdParty/MetalCPP/Foundation/NSAutoreleasePool.hpp, строка 78 · function

```
_NS_INLINE void NS::AutoreleasePool::showPools()
```

Границы Ctags · строки 78–81

```
80 Вызывает Object::sendMessage<void>(_NS_PRIVATE_CLS(NSAutoreleasePool), _NS_PRIVATE_SEL(showPools))
```

<a id="sym-1839211"></a>

## NS::_NS_CONST

Source/ThirdParty/MetalCPP/Foundation/NSBundle.hpp, строка 34 · prototype

```
NS::_NS_CONST(NotificationName,BundleDidLoadNotification)
```

[Одноимённые определения макроса](macros.md#macro-2077)

<a id="sym-1839212"></a>

## NS::_NS_CONST

Source/ThirdParty/MetalCPP/Foundation/NSBundle.hpp, строка 35 · prototype

```
NS::_NS_CONST(NotificationName,BundleResourceRequestLowDiskSpaceNotification)
```

[Одноимённые определения макроса](macros.md#macro-2077)

<a id="sym-1839213"></a>

## NS::LocalizedString

Source/ThirdParty/MetalCPP/Foundation/NSBundle.hpp, строка 37 · prototype

```
class:String * NS::LocalizedString(const String * pKey,const String *)
```

[Разбор связанной реализации](symbols-1840.md#sym-1839254)

<a id="sym-1839214"></a>

## NS::LocalizedStringFromTable

Source/ThirdParty/MetalCPP/Foundation/NSBundle.hpp, строка 38 · prototype

```
class:String * NS::LocalizedStringFromTable(const String * pKey,const String * pTbl,const String *)
```

[Разбор связанной реализации](symbols-1840.md#sym-1839255)

<a id="sym-1839215"></a>

## NS::LocalizedStringFromTableInBundle

Source/ThirdParty/MetalCPP/Foundation/NSBundle.hpp, строка 39 · prototype

```
class:String * NS::LocalizedStringFromTableInBundle(const String * pKey,const String * pTbl,const class Bundle * pBdle,const String *)
```

[Разбор связанной реализации](symbols-1840.md#sym-1839256)

<a id="sym-1839216"></a>

## NS::LocalizedStringWithDefaultValue

Source/ThirdParty/MetalCPP/Foundation/NSBundle.hpp, строка 40 · prototype

```
class:String * NS::LocalizedStringWithDefaultValue(const String * pKey,const String * pTbl,const class Bundle * pBdle,const String * pVal,const String *)
```

[Разбор связанной реализации](symbols-1840.md#sym-1839257)

<a id="sym-1839217"></a>

## NS::Bundle::mainBundle

Source/ThirdParty/MetalCPP/Foundation/NSBundle.hpp, строка 45 · prototype

```
Bundle * NS::Bundle::mainBundle()
```

[Разбор связанной реализации](symbols-1840.md#sym-1839258)

<a id="sym-1839218"></a>

## NS::Bundle::bundle

Source/ThirdParty/MetalCPP/Foundation/NSBundle.hpp, строка 47 · prototype

```
Bundle * NS::Bundle::bundle(const class String * pPath)
```

[Разбор связанной реализации](symbols-1840.md#sym-1839259)

<a id="sym-1839219"></a>

## NS::Bundle::bundle

Source/ThirdParty/MetalCPP/Foundation/NSBundle.hpp, строка 48 · prototype

```
Bundle * NS::Bundle::bundle(const class URL * pURL)
```

[Разбор связанной реализации](symbols-1840.md#sym-1839260)

<a id="sym-1839220"></a>

## NS::Bundle::allBundles

Source/ThirdParty/MetalCPP/Foundation/NSBundle.hpp, строка 50 · prototype

```
class:Array * NS::Bundle::allBundles()
```

[Разбор связанной реализации](symbols-1840.md#sym-1839261)

<a id="sym-1839221"></a>

## NS::Bundle::allFrameworks

Source/ThirdParty/MetalCPP/Foundation/NSBundle.hpp, строка 51 · prototype

```
class:Array * NS::Bundle::allFrameworks()
```

[Разбор связанной реализации](symbols-1840.md#sym-1839262)

<a id="sym-1839222"></a>

## NS::Bundle::alloc

Source/ThirdParty/MetalCPP/Foundation/NSBundle.hpp, строка 53 · prototype

```
Bundle * NS::Bundle::alloc()
```

[Разбор связанной реализации](symbols-1840.md#sym-1839263)

<a id="sym-1839223"></a>

## NS::Bundle::init

Source/ThirdParty/MetalCPP/Foundation/NSBundle.hpp, строка 55 · prototype

```
Bundle * NS::Bundle::init(const class String * pPath)
```

[Разбор связанной реализации](symbols-1840.md#sym-1839264)

<a id="sym-1839224"></a>

## NS::Bundle::init

Source/ThirdParty/MetalCPP/Foundation/NSBundle.hpp, строка 56 · prototype

```
Bundle * NS::Bundle::init(const class URL * pURL)
```

[Разбор связанной реализации](symbols-1840.md#sym-1839265)

<a id="sym-1839225"></a>

## NS::Bundle::load

Source/ThirdParty/MetalCPP/Foundation/NSBundle.hpp, строка 58 · prototype

```
bool NS::Bundle::load()
```

Реализация для этой записи пока не установлена.

<a id="sym-1839226"></a>

## NS::Bundle::unload

Source/ThirdParty/MetalCPP/Foundation/NSBundle.hpp, строка 59 · prototype

```
bool NS::Bundle::unload()
```

Реализация для этой записи пока не установлена.

<a id="sym-1839227"></a>

## NS::Bundle::isLoaded

Source/ThirdParty/MetalCPP/Foundation/NSBundle.hpp, строка 61 · prototype

```
bool NS::Bundle::isLoaded() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839228"></a>

## NS::Bundle::preflightAndReturnError

Source/ThirdParty/MetalCPP/Foundation/NSBundle.hpp, строка 63 · prototype

```
bool NS::Bundle::preflightAndReturnError(class Error ** pError) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839229"></a>

## NS::Bundle::loadAndReturnError

Source/ThirdParty/MetalCPP/Foundation/NSBundle.hpp, строка 64 · prototype

```
bool NS::Bundle::loadAndReturnError(class Error ** pError)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839230"></a>

## NS::Bundle::bundleURL

Source/ThirdParty/MetalCPP/Foundation/NSBundle.hpp, строка 66 · prototype

```
class:URL * NS::Bundle::bundleURL() const
```

[Разбор связанной реализации](symbols-1840.md#sym-1839271)

<a id="sym-1839231"></a>

## NS::Bundle::resourceURL

Source/ThirdParty/MetalCPP/Foundation/NSBundle.hpp, строка 67 · prototype

```
class:URL * NS::Bundle::resourceURL() const
```

[Разбор связанной реализации](symbols-1840.md#sym-1839272)

<a id="sym-1839232"></a>

## NS::Bundle::executableURL

Source/ThirdParty/MetalCPP/Foundation/NSBundle.hpp, строка 68 · prototype

```
class:URL * NS::Bundle::executableURL() const
```

[Разбор связанной реализации](symbols-1840.md#sym-1839273)

<a id="sym-1839233"></a>

## NS::Bundle::URLForAuxiliaryExecutable

Source/ThirdParty/MetalCPP/Foundation/NSBundle.hpp, строка 69 · prototype

```
class:URL * NS::Bundle::URLForAuxiliaryExecutable(const class String * pExecutableName) const
```

[Разбор связанной реализации](symbols-1840.md#sym-1839274)

<a id="sym-1839234"></a>

## NS::Bundle::privateFrameworksURL

Source/ThirdParty/MetalCPP/Foundation/NSBundle.hpp, строка 71 · prototype

```
class:URL * NS::Bundle::privateFrameworksURL() const
```

[Разбор связанной реализации](symbols-1840.md#sym-1839275)

<a id="sym-1839235"></a>

## NS::Bundle::sharedFrameworksURL

Source/ThirdParty/MetalCPP/Foundation/NSBundle.hpp, строка 72 · prototype

```
class:URL * NS::Bundle::sharedFrameworksURL() const
```

[Разбор связанной реализации](symbols-1840.md#sym-1839276)

<a id="sym-1839236"></a>

## NS::Bundle::sharedSupportURL

Source/ThirdParty/MetalCPP/Foundation/NSBundle.hpp, строка 73 · prototype

```
class:URL * NS::Bundle::sharedSupportURL() const
```

[Разбор связанной реализации](symbols-1840.md#sym-1839277)

<a id="sym-1839237"></a>

## NS::Bundle::builtInPlugInsURL

Source/ThirdParty/MetalCPP/Foundation/NSBundle.hpp, строка 74 · prototype

```
class:URL * NS::Bundle::builtInPlugInsURL() const
```

[Разбор связанной реализации](symbols-1840.md#sym-1839278)

<a id="sym-1839238"></a>

## NS::Bundle::appStoreReceiptURL

Source/ThirdParty/MetalCPP/Foundation/NSBundle.hpp, строка 75 · prototype

```
class:URL * NS::Bundle::appStoreReceiptURL() const
```

[Разбор связанной реализации](symbols-1840.md#sym-1839279)

<a id="sym-1839239"></a>

## NS::Bundle::bundlePath

Source/ThirdParty/MetalCPP/Foundation/NSBundle.hpp, строка 77 · prototype

```
class:String * NS::Bundle::bundlePath() const
```

[Разбор связанной реализации](symbols-1840.md#sym-1839280)

<a id="sym-1839240"></a>

## NS::Bundle::resourcePath

Source/ThirdParty/MetalCPP/Foundation/NSBundle.hpp, строка 78 · prototype

```
class:String * NS::Bundle::resourcePath() const
```

[Разбор связанной реализации](symbols-1840.md#sym-1839281)

<a id="sym-1839241"></a>

## NS::Bundle::executablePath

Source/ThirdParty/MetalCPP/Foundation/NSBundle.hpp, строка 79 · prototype

```
class:String * NS::Bundle::executablePath() const
```

[Разбор связанной реализации](symbols-1840.md#sym-1839282)

<a id="sym-1839242"></a>

## NS::Bundle::pathForAuxiliaryExecutable

Source/ThirdParty/MetalCPP/Foundation/NSBundle.hpp, строка 80 · prototype

```
class:String * NS::Bundle::pathForAuxiliaryExecutable(const class String * pExecutableName) const
```

[Разбор связанной реализации](symbols-1840.md#sym-1839283)

<a id="sym-1839243"></a>

## NS::Bundle::privateFrameworksPath

Source/ThirdParty/MetalCPP/Foundation/NSBundle.hpp, строка 82 · prototype

```
class:String * NS::Bundle::privateFrameworksPath() const
```

[Разбор связанной реализации](symbols-1840.md#sym-1839284)

<a id="sym-1839244"></a>

## NS::Bundle::sharedFrameworksPath

Source/ThirdParty/MetalCPP/Foundation/NSBundle.hpp, строка 83 · prototype

```
class:String * NS::Bundle::sharedFrameworksPath() const
```

[Разбор связанной реализации](symbols-1840.md#sym-1839285)

<a id="sym-1839245"></a>

## NS::Bundle::sharedSupportPath

Source/ThirdParty/MetalCPP/Foundation/NSBundle.hpp, строка 84 · prototype

```
class:String * NS::Bundle::sharedSupportPath() const
```

[Разбор связанной реализации](symbols-1840.md#sym-1839286)

<a id="sym-1839246"></a>

## NS::Bundle::builtInPlugInsPath

Source/ThirdParty/MetalCPP/Foundation/NSBundle.hpp, строка 85 · prototype

```
class:String * NS::Bundle::builtInPlugInsPath() const
```

[Разбор связанной реализации](symbols-1840.md#sym-1839287)

<a id="sym-1839247"></a>

## NS::Bundle::bundleIdentifier

Source/ThirdParty/MetalCPP/Foundation/NSBundle.hpp, строка 87 · prototype

```
class:String * NS::Bundle::bundleIdentifier() const
```

[Разбор связанной реализации](symbols-1840.md#sym-1839288)

<a id="sym-1839248"></a>

## NS::Bundle::infoDictionary

Source/ThirdParty/MetalCPP/Foundation/NSBundle.hpp, строка 88 · prototype

```
class:Dictionary * NS::Bundle::infoDictionary() const
```

[Разбор связанной реализации](symbols-1840.md#sym-1839289)

<a id="sym-1839249"></a>

## NS::Bundle::localizedInfoDictionary

Source/ThirdParty/MetalCPP/Foundation/NSBundle.hpp, строка 89 · prototype

```
class:Dictionary * NS::Bundle::localizedInfoDictionary() const
```

[Разбор связанной реализации](symbols-1840.md#sym-1839290)

<a id="sym-1839250"></a>

## NS::Bundle::objectForInfoDictionaryKey

Source/ThirdParty/MetalCPP/Foundation/NSBundle.hpp, строка 90 · prototype

```
class:Object * NS::Bundle::objectForInfoDictionaryKey(const class String * pKey)
```

[Разбор связанной реализации](symbols-1840.md#sym-1839291)

<a id="sym-1839251"></a>

## NS::Bundle::localizedString

Source/ThirdParty/MetalCPP/Foundation/NSBundle.hpp, строка 92 · prototype

```
class:String * NS::Bundle::localizedString(const class String * pKey,const class String * pValue=nullptr,const class String * pTableName=nullptr) const
```

[Разбор связанной реализации](symbols-1840.md#sym-1839292)

<a id="sym-1839252"></a>

## _NS_PRIVATE_DEF_CONST

Source/ThirdParty/MetalCPP/Foundation/NSBundle.hpp, строка 98 · prototype

```
_NS_PRIVATE_DEF_CONST(NS::NotificationName,BundleDidLoadNotification)
```

[Одноимённые определения макроса](macros.md#macro-2079)

<a id="sym-1839253"></a>

## _NS_PRIVATE_DEF_CONST

Source/ThirdParty/MetalCPP/Foundation/NSBundle.hpp, строка 99 · prototype

```
_NS_PRIVATE_DEF_CONST(NS::NotificationName,BundleResourceRequestLowDiskSpaceNotification)
```

[Одноимённые определения макроса](macros.md#macro-2079)

<a id="sym-1839254"></a>

## NS::LocalizedString

Source/ThirdParty/MetalCPP/Foundation/NSBundle.hpp, строка 103 · function

```
_NS_INLINE NS::String * NS::LocalizedString(const String * pKey,const String *)
```

AST · строки 103–106

```
105 Возвращает Bundle::mainBundle()->localizedString(pKey, nullptr, nullptr)
```

<a id="sym-1839255"></a>

## NS::LocalizedStringFromTable

Source/ThirdParty/MetalCPP/Foundation/NSBundle.hpp, строка 110 · function

```
_NS_INLINE NS::String * NS::LocalizedStringFromTable(const String * pKey,const String * pTbl,const String *)
```

AST · строки 110–113

```
112 Возвращает Bundle::mainBundle()->localizedString(pKey, nullptr, pTbl)
```

<a id="sym-1839256"></a>

## NS::LocalizedStringFromTableInBundle

Source/ThirdParty/MetalCPP/Foundation/NSBundle.hpp, строка 117 · function

```
_NS_INLINE NS::String * NS::LocalizedStringFromTableInBundle(const String * pKey,const String * pTbl,const Bundle * pBdl,const String *)
```

Возвращает результат pBdl->localizedString с аргументами pKey, nullptr, pTbl. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–120

```
119 Возвращает pBdl->localizedString(pKey, nullptr, pTbl)
```

<a id="sym-1839257"></a>

## NS::LocalizedStringWithDefaultValue

Source/ThirdParty/MetalCPP/Foundation/NSBundle.hpp, строка 124 · function

```
_NS_INLINE NS::String * NS::LocalizedStringWithDefaultValue(const String * pKey,const String * pTbl,const Bundle * pBdl,const String * pVal,const String *)
```

Возвращает результат pBdl->localizedString с аргументами pKey, pVal, pTbl. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 124–127

```
126 Возвращает pBdl->localizedString(pKey, pVal, pTbl)
```

<a id="sym-1839258"></a>

## NS::Bundle::mainBundle

Source/ThirdParty/MetalCPP/Foundation/NSBundle.hpp, строка 131 · function

```
_NS_INLINE NS::Bundle * NS::Bundle::mainBundle()
```

Границы Ctags · строки 131–134

```
133 Возвращает Object::sendMessage<Bundle*>(_NS_PRIVATE_CLS(NSBundle), _NS_PRIVATE_SEL(mainBundle))
```

<a id="sym-1839259"></a>

## NS::Bundle::bundle

Source/ThirdParty/MetalCPP/Foundation/NSBundle.hpp, строка 138 · function

```
_NS_INLINE NS::Bundle * NS::Bundle::bundle(const class String * pPath)
```

Границы Ctags · строки 138–141

```
140 Возвращает Object::sendMessage<Bundle*>(_NS_PRIVATE_CLS(NSBundle), _NS_PRIVATE_SEL(bundleWithPath_), pPath)
```

<a id="sym-1839260"></a>

## NS::Bundle::bundle

Source/ThirdParty/MetalCPP/Foundation/NSBundle.hpp, строка 145 · function

```
_NS_INLINE NS::Bundle * NS::Bundle::bundle(const class URL * pURL)
```

Границы Ctags · строки 145–148

```
147 Возвращает Object::sendMessage<Bundle*>(_NS_PRIVATE_CLS(NSBundle), _NS_PRIVATE_SEL(bundleWithURL_), pURL)
```

<a id="sym-1839261"></a>

## NS::Bundle::allBundles

Source/ThirdParty/MetalCPP/Foundation/NSBundle.hpp, строка 152 · function

```
_NS_INLINE NS::Array * NS::Bundle::allBundles()
```

Границы Ctags · строки 152–155

```
154 Возвращает Object::sendMessage<Array*>(_NS_PRIVATE_CLS(NSBundle), _NS_PRIVATE_SEL(allBundles))
```

<a id="sym-1839262"></a>

## NS::Bundle::allFrameworks

Source/ThirdParty/MetalCPP/Foundation/NSBundle.hpp, строка 159 · function

```
_NS_INLINE NS::Array * NS::Bundle::allFrameworks()
```

Границы Ctags · строки 159–162

```
161 Возвращает Object::sendMessage<Array*>(_NS_PRIVATE_CLS(NSBundle), _NS_PRIVATE_SEL(allFrameworks))
```

<a id="sym-1839263"></a>

## NS::Bundle::alloc

Source/ThirdParty/MetalCPP/Foundation/NSBundle.hpp, строка 166 · function

```
_NS_INLINE NS::Bundle * NS::Bundle::alloc()
```

Границы Ctags · строки 166–169

```
168 Возвращает Object::sendMessage<Bundle*>(_NS_PRIVATE_CLS(NSBundle), _NS_PRIVATE_SEL(alloc))
```

<a id="sym-1839264"></a>

## NS::Bundle::init

Source/ThirdParty/MetalCPP/Foundation/NSBundle.hpp, строка 173 · function

```
_NS_INLINE NS::Bundle * NS::Bundle::init(const String * pPath)
```

Границы Ctags · строки 173–176

```
175 Возвращает Object::sendMessage<Bundle*>(this, _NS_PRIVATE_SEL(initWithPath_), pPath)
```

<a id="sym-1839265"></a>

## NS::Bundle::init

Source/ThirdParty/MetalCPP/Foundation/NSBundle.hpp, строка 180 · function

```
_NS_INLINE NS::Bundle * NS::Bundle::init(const URL * pURL)
```

Границы Ctags · строки 180–183

```
182 Возвращает Object::sendMessage<Bundle*>(this, _NS_PRIVATE_SEL(initWithURL_), pURL)
```

<a id="sym-1839266"></a>

## NS::Bundle::load

Source/ThirdParty/MetalCPP/Foundation/NSBundle.hpp, строка 187 · function

```
_NS_INLINE bool NS::Bundle::load()
```

Границы Ctags · строки 187–190

```
189 Возвращает Object::sendMessage<bool>(this, _NS_PRIVATE_SEL(load))
```

<a id="sym-1839267"></a>

## NS::Bundle::unload

Source/ThirdParty/MetalCPP/Foundation/NSBundle.hpp, строка 194 · function

```
_NS_INLINE bool NS::Bundle::unload()
```

Границы Ctags · строки 194–197

```
196 Возвращает Object::sendMessage<bool>(this, _NS_PRIVATE_SEL(unload))
```

<a id="sym-1839268"></a>

## NS::Bundle::isLoaded

Source/ThirdParty/MetalCPP/Foundation/NSBundle.hpp, строка 201 · function

```
_NS_INLINE bool NS::Bundle::isLoaded() const
```

Границы Ctags · строки 201–204

```
203 Возвращает Object::sendMessage<bool>(this, _NS_PRIVATE_SEL(isLoaded))
```

<a id="sym-1839269"></a>

## NS::Bundle::preflightAndReturnError

Source/ThirdParty/MetalCPP/Foundation/NSBundle.hpp, строка 208 · function

```
_NS_INLINE bool NS::Bundle::preflightAndReturnError(Error ** pError) const
```

Границы Ctags · строки 208–211

```
210 Возвращает Object::sendMessage<bool>(this, _NS_PRIVATE_SEL(preflightAndReturnError_), pError)
```

<a id="sym-1839270"></a>

## NS::Bundle::loadAndReturnError

Source/ThirdParty/MetalCPP/Foundation/NSBundle.hpp, строка 215 · function

```
_NS_INLINE bool NS::Bundle::loadAndReturnError(Error ** pError)
```

Границы Ctags · строки 215–218

```
217 Возвращает Object::sendMessage<bool>(this, _NS_PRIVATE_SEL(loadAndReturnError_), pError)
```

<a id="sym-1839271"></a>

## NS::Bundle::bundleURL

Source/ThirdParty/MetalCPP/Foundation/NSBundle.hpp, строка 222 · function

```
_NS_INLINE NS::URL * NS::Bundle::bundleURL() const
```

Границы Ctags · строки 222–225

```
224 Возвращает Object::sendMessage<URL*>(this, _NS_PRIVATE_SEL(bundleURL))
```

<a id="sym-1839272"></a>

## NS::Bundle::resourceURL

Source/ThirdParty/MetalCPP/Foundation/NSBundle.hpp, строка 229 · function

```
_NS_INLINE NS::URL * NS::Bundle::resourceURL() const
```

Границы Ctags · строки 229–232

```
231 Возвращает Object::sendMessage<URL*>(this, _NS_PRIVATE_SEL(resourceURL))
```

<a id="sym-1839273"></a>

## NS::Bundle::executableURL

Source/ThirdParty/MetalCPP/Foundation/NSBundle.hpp, строка 236 · function

```
_NS_INLINE NS::URL * NS::Bundle::executableURL() const
```

Границы Ctags · строки 236–239

```
238 Возвращает Object::sendMessage<URL*>(this, _NS_PRIVATE_SEL(executableURL))
```

<a id="sym-1839274"></a>

## NS::Bundle::URLForAuxiliaryExecutable

Source/ThirdParty/MetalCPP/Foundation/NSBundle.hpp, строка 243 · function

```
_NS_INLINE NS::URL * NS::Bundle::URLForAuxiliaryExecutable(const String * pExecutableName) const
```

Границы Ctags · строки 243–246

```
245 Возвращает Object::sendMessage<URL*>(this, _NS_PRIVATE_SEL(URLForAuxiliaryExecutable_), pExecutableName)
```

<a id="sym-1839275"></a>

## NS::Bundle::privateFrameworksURL

Source/ThirdParty/MetalCPP/Foundation/NSBundle.hpp, строка 250 · function

```
_NS_INLINE NS::URL * NS::Bundle::privateFrameworksURL() const
```

Границы Ctags · строки 250–253

```
252 Возвращает Object::sendMessage<URL*>(this, _NS_PRIVATE_SEL(privateFrameworksURL))
```

<a id="sym-1839276"></a>

## NS::Bundle::sharedFrameworksURL

Source/ThirdParty/MetalCPP/Foundation/NSBundle.hpp, строка 257 · function

```
_NS_INLINE NS::URL * NS::Bundle::sharedFrameworksURL() const
```

Границы Ctags · строки 257–260

```
259 Возвращает Object::sendMessage<URL*>(this, _NS_PRIVATE_SEL(sharedFrameworksURL))
```

<a id="sym-1839277"></a>

## NS::Bundle::sharedSupportURL

Source/ThirdParty/MetalCPP/Foundation/NSBundle.hpp, строка 264 · function

```
_NS_INLINE NS::URL * NS::Bundle::sharedSupportURL() const
```

Границы Ctags · строки 264–267

```
266 Возвращает Object::sendMessage<URL*>(this, _NS_PRIVATE_SEL(sharedSupportURL))
```

<a id="sym-1839278"></a>

## NS::Bundle::builtInPlugInsURL

Source/ThirdParty/MetalCPP/Foundation/NSBundle.hpp, строка 271 · function

```
_NS_INLINE NS::URL * NS::Bundle::builtInPlugInsURL() const
```

Границы Ctags · строки 271–274

```
273 Возвращает Object::sendMessage<URL*>(this, _NS_PRIVATE_SEL(builtInPlugInsURL))
```

<a id="sym-1839279"></a>

## NS::Bundle::appStoreReceiptURL

Source/ThirdParty/MetalCPP/Foundation/NSBundle.hpp, строка 278 · function

```
_NS_INLINE NS::URL * NS::Bundle::appStoreReceiptURL() const
```

Границы Ctags · строки 278–281

```
280 Возвращает Object::sendMessage<URL*>(this, _NS_PRIVATE_SEL(appStoreReceiptURL))
```

<a id="sym-1839280"></a>

## NS::Bundle::bundlePath

Source/ThirdParty/MetalCPP/Foundation/NSBundle.hpp, строка 285 · function

```
_NS_INLINE NS::String * NS::Bundle::bundlePath() const
```

Границы Ctags · строки 285–288

```
287 Возвращает Object::sendMessage<String*>(this, _NS_PRIVATE_SEL(bundlePath))
```

<a id="sym-1839281"></a>

## NS::Bundle::resourcePath

Source/ThirdParty/MetalCPP/Foundation/NSBundle.hpp, строка 292 · function

```
_NS_INLINE NS::String * NS::Bundle::resourcePath() const
```

Границы Ctags · строки 292–295

```
294 Возвращает Object::sendMessage<String*>(this, _NS_PRIVATE_SEL(resourcePath))
```

<a id="sym-1839282"></a>

## NS::Bundle::executablePath

Source/ThirdParty/MetalCPP/Foundation/NSBundle.hpp, строка 299 · function

```
_NS_INLINE NS::String * NS::Bundle::executablePath() const
```

Границы Ctags · строки 299–302

```
301 Возвращает Object::sendMessage<String*>(this, _NS_PRIVATE_SEL(executablePath))
```

<a id="sym-1839283"></a>

## NS::Bundle::pathForAuxiliaryExecutable

Source/ThirdParty/MetalCPP/Foundation/NSBundle.hpp, строка 306 · function

```
_NS_INLINE NS::String * NS::Bundle::pathForAuxiliaryExecutable(const String * pExecutableName) const
```

Границы Ctags · строки 306–309

```
308 Возвращает Object::sendMessage<String*>(this, _NS_PRIVATE_SEL(pathForAuxiliaryExecutable_), pExecutableName)
```

<a id="sym-1839284"></a>

## NS::Bundle::privateFrameworksPath

Source/ThirdParty/MetalCPP/Foundation/NSBundle.hpp, строка 313 · function

```
_NS_INLINE NS::String * NS::Bundle::privateFrameworksPath() const
```

Границы Ctags · строки 313–316

```
315 Возвращает Object::sendMessage<String*>(this, _NS_PRIVATE_SEL(privateFrameworksPath))
```

<a id="sym-1839285"></a>

## NS::Bundle::sharedFrameworksPath

Source/ThirdParty/MetalCPP/Foundation/NSBundle.hpp, строка 320 · function

```
_NS_INLINE NS::String * NS::Bundle::sharedFrameworksPath() const
```

Границы Ctags · строки 320–323

```
322 Возвращает Object::sendMessage<String*>(this, _NS_PRIVATE_SEL(sharedFrameworksPath))
```

<a id="sym-1839286"></a>

## NS::Bundle::sharedSupportPath

Source/ThirdParty/MetalCPP/Foundation/NSBundle.hpp, строка 327 · function

```
_NS_INLINE NS::String * NS::Bundle::sharedSupportPath() const
```

Границы Ctags · строки 327–330

```
329 Возвращает Object::sendMessage<String*>(this, _NS_PRIVATE_SEL(sharedSupportPath))
```

<a id="sym-1839287"></a>

## NS::Bundle::builtInPlugInsPath

Source/ThirdParty/MetalCPP/Foundation/NSBundle.hpp, строка 334 · function

```
_NS_INLINE NS::String * NS::Bundle::builtInPlugInsPath() const
```

Границы Ctags · строки 334–337

```
336 Возвращает Object::sendMessage<String*>(this, _NS_PRIVATE_SEL(builtInPlugInsPath))
```

<a id="sym-1839288"></a>

## NS::Bundle::bundleIdentifier

Source/ThirdParty/MetalCPP/Foundation/NSBundle.hpp, строка 341 · function

```
_NS_INLINE NS::String * NS::Bundle::bundleIdentifier() const
```

Границы Ctags · строки 341–344

```
343 Возвращает Object::sendMessage<String*>(this, _NS_PRIVATE_SEL(bundleIdentifier))
```

<a id="sym-1839289"></a>

## NS::Bundle::infoDictionary

Source/ThirdParty/MetalCPP/Foundation/NSBundle.hpp, строка 348 · function

```
_NS_INLINE NS::Dictionary * NS::Bundle::infoDictionary() const
```

Границы Ctags · строки 348–351

```
350 Возвращает Object::sendMessage<Dictionary*>(this, _NS_PRIVATE_SEL(infoDictionary))
```

<a id="sym-1839290"></a>

## NS::Bundle::localizedInfoDictionary

Source/ThirdParty/MetalCPP/Foundation/NSBundle.hpp, строка 355 · function

```
_NS_INLINE NS::Dictionary * NS::Bundle::localizedInfoDictionary() const
```

Границы Ctags · строки 355–358

```
357 Возвращает Object::sendMessage<Dictionary*>(this, _NS_PRIVATE_SEL(localizedInfoDictionary))
```

<a id="sym-1839291"></a>

## NS::Bundle::objectForInfoDictionaryKey

Source/ThirdParty/MetalCPP/Foundation/NSBundle.hpp, строка 362 · function

```
_NS_INLINE NS::Object * NS::Bundle::objectForInfoDictionaryKey(const String * pKey)
```

Границы Ctags · строки 362–365

```
364 Возвращает Object::sendMessage<Object*>(this, _NS_PRIVATE_SEL(objectForInfoDictionaryKey_), pKey)
```

<a id="sym-1839292"></a>

## NS::Bundle::localizedString

Source/ThirdParty/MetalCPP/Foundation/NSBundle.hpp, строка 369 · function

```
_NS_INLINE NS::String * NS::Bundle::localizedString(const String * pKey,const String * pValue,const String * pTableName) const
```

Границы Ctags · строки 369–372

```
371 Возвращает Object::sendMessage<String*>(this, _NS_PRIVATE_SEL(localizedStringForKey_value_table_), pKey, pValue, pTableName)
```

<a id="sym-1839293"></a>

## NS::Data::mutableBytes

Source/ThirdParty/MetalCPP/Foundation/NSData.hpp, строка 35 · prototype

```
void * NS::Data::mutableBytes() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839294"></a>

## NS::Data::length

Source/ThirdParty/MetalCPP/Foundation/NSData.hpp, строка 36 · prototype

```
UInteger NS::Data::length() const
```

[Разбор связанной реализации](symbols-1840.md#sym-1839296)

<a id="sym-1839295"></a>

## NS::Data::mutableBytes

Source/ThirdParty/MetalCPP/Foundation/NSData.hpp, строка 42 · function

```
_NS_INLINE void * NS::Data::mutableBytes() const
```

Границы Ctags · строки 42–45

```
44 Возвращает Object::sendMessage<void*>(this, _NS_PRIVATE_SEL(mutableBytes))
```

<a id="sym-1839296"></a>

## NS::Data::length

Source/ThirdParty/MetalCPP/Foundation/NSData.hpp, строка 49 · function

```
_NS_INLINE NS::UInteger NS::Data::length() const
```

Границы Ctags · строки 49–52

```
51 Возвращает Object::sendMessage<UInteger>(this, _NS_PRIVATE_SEL(length))
```

<a id="sym-1839297"></a>

## NS::Date::dateWithTimeIntervalSinceNow

Source/ThirdParty/MetalCPP/Foundation/NSDate.hpp, строка 41 · prototype

```
Date * NS::Date::dateWithTimeIntervalSinceNow(TimeInterval secs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839298"></a>

## NS::Date::dateWithTimeIntervalSinceNow

Source/ThirdParty/MetalCPP/Foundation/NSDate.hpp, строка 48 · function

```
_NS_INLINE NS::Date * NS::Date::dateWithTimeIntervalSinceNow(NS::TimeInterval secs)
```

Границы Ctags · строки 48–51

```
50 Возвращает NS::Object::sendMessage<NS::Date*>(_NS_PRIVATE_CLS(NSDate), _NS_PRIVATE_SEL(dateWithTimeIntervalSinceNow_), secs)
```

<a id="sym-1839299"></a>

## NS::Dictionary::dictionary

Source/ThirdParty/MetalCPP/Foundation/NSDictionary.hpp, строка 36 · prototype

```
Dictionary * NS::Dictionary::dictionary()
```

[Разбор связанной реализации](symbols-1840.md#sym-1839309)

<a id="sym-1839300"></a>

## NS::Dictionary::dictionary

Source/ThirdParty/MetalCPP/Foundation/NSDictionary.hpp, строка 37 · prototype

```
Dictionary * NS::Dictionary::dictionary(const Object * pObject,const Object * pKey)
```

[Разбор связанной реализации](symbols-1840.md#sym-1839310)

<a id="sym-1839301"></a>

## NS::Dictionary::dictionary

Source/ThirdParty/MetalCPP/Foundation/NSDictionary.hpp, строка 38 · prototype

```
Dictionary * NS::Dictionary::dictionary(const Object * const * pObjects,const Object * const * pKeys,UInteger count)
```

[Разбор связанной реализации](symbols-1840.md#sym-1839311)

<a id="sym-1839302"></a>

## NS::Dictionary::alloc

Source/ThirdParty/MetalCPP/Foundation/NSDictionary.hpp, строка 40 · prototype

```
Dictionary * NS::Dictionary::alloc()
```

[Разбор связанной реализации](symbols-1840.md#sym-1839312)

<a id="sym-1839303"></a>

## NS::Dictionary::init

Source/ThirdParty/MetalCPP/Foundation/NSDictionary.hpp, строка 42 · prototype

```
Dictionary * NS::Dictionary::init()
```

[Разбор связанной реализации](symbols-1840.md#sym-1839313)

<a id="sym-1839304"></a>

## NS::Dictionary::init

Source/ThirdParty/MetalCPP/Foundation/NSDictionary.hpp, строка 43 · prototype

```
Dictionary * NS::Dictionary::init(const Object * const * pObjects,const Object * const * pKeys,UInteger count)
```

[Разбор связанной реализации](symbols-1840.md#sym-1839314)

<a id="sym-1839305"></a>

## NS::Dictionary::init

Source/ThirdParty/MetalCPP/Foundation/NSDictionary.hpp, строка 44 · prototype

```
Dictionary * NS::Dictionary::init(const class Coder * pCoder)
```

[Разбор связанной реализации](symbols-1840.md#sym-1839315)

<a id="sym-1839306"></a>

## NS::Dictionary::keyEnumerator

Source/ThirdParty/MetalCPP/Foundation/NSDictionary.hpp, строка 47 · prototype

```
Enumerator<_KeyType> * NS::Dictionary::keyEnumerator() const
```

[Разбор связанной реализации](symbols-1840.md#sym-1839316)

<a id="sym-1839307"></a>

## NS::Dictionary::object

Source/ThirdParty/MetalCPP/Foundation/NSDictionary.hpp, строка 50 · prototype

```
_Object * NS::Dictionary::object(const Object * pKey) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839308"></a>

## NS::Dictionary::count

Source/ThirdParty/MetalCPP/Foundation/NSDictionary.hpp, строка 51 · prototype

```
UInteger NS::Dictionary::count() const
```

[Разбор связанной реализации](symbols-1840.md#sym-1839318)

<a id="sym-1839309"></a>

## NS::Dictionary::dictionary

Source/ThirdParty/MetalCPP/Foundation/NSDictionary.hpp, строка 57 · function

```
_NS_INLINE NS::Dictionary * NS::Dictionary::dictionary()
```

Границы Ctags · строки 57–60

```
59 Возвращает Object::sendMessage<Dictionary*>(_NS_PRIVATE_CLS(NSDictionary), _NS_PRIVATE_SEL(dictionary))
```

<a id="sym-1839310"></a>

## NS::Dictionary::dictionary

Source/ThirdParty/MetalCPP/Foundation/NSDictionary.hpp, строка 64 · function

```
_NS_INLINE NS::Dictionary * NS::Dictionary::dictionary(const Object * pObject,const Object * pKey)
```

Границы Ctags · строки 64–67

```
66 Возвращает Object::sendMessage<Dictionary*>(_NS_PRIVATE_CLS(NSDictionary), _NS_PRIVATE_SEL(dictionaryWithObject_forKey_), pObject, pKey)
```

<a id="sym-1839311"></a>

## NS::Dictionary::dictionary

Source/ThirdParty/MetalCPP/Foundation/NSDictionary.hpp, строка 71 · function

```
_NS_INLINE NS::Dictionary * NS::Dictionary::dictionary(const Object * const * pObjects,const Object * const * pKeys,UInteger count)
```

Границы Ctags · строки 71–75

```
73 Возвращает Object::sendMessage<Dictionary*>(_NS_PRIVATE_CLS(NSDictionary), _NS_PRIVATE_SEL(dictionaryWithObjects_forKeys_count_), pObjects, pKeys, count)
```

<a id="sym-1839312"></a>

## NS::Dictionary::alloc

Source/ThirdParty/MetalCPP/Foundation/NSDictionary.hpp, строка 79 · function

```
_NS_INLINE NS::Dictionary * NS::Dictionary::alloc()
```

Границы Ctags · строки 79–82

```
81 Возвращает NS::Object::alloc<Dictionary>(_NS_PRIVATE_CLS(NSDictionary))
```

<a id="sym-1839313"></a>

## NS::Dictionary::init

Source/ThirdParty/MetalCPP/Foundation/NSDictionary.hpp, строка 86 · function

```
_NS_INLINE NS::Dictionary * NS::Dictionary::init()
```

Границы Ctags · строки 86–89

```
88 Возвращает NS::Object::init<Dictionary>()
```

<a id="sym-1839314"></a>

## NS::Dictionary::init

Source/ThirdParty/MetalCPP/Foundation/NSDictionary.hpp, строка 93 · function

```
_NS_INLINE NS::Dictionary * NS::Dictionary::init(const Object * const * pObjects,const Object * const * pKeys,UInteger count)
```

Границы Ctags · строки 93–96

```
95 Возвращает Object::sendMessage<Dictionary*>(this, _NS_PRIVATE_SEL(initWithObjects_forKeys_count_), pObjects, pKeys, count)
```

<a id="sym-1839315"></a>

## NS::Dictionary::init

Source/ThirdParty/MetalCPP/Foundation/NSDictionary.hpp, строка 100 · function

```
_NS_INLINE NS::Dictionary * NS::Dictionary::init(const class Coder * pCoder)
```

Границы Ctags · строки 100–103

```
102 Возвращает Object::sendMessage<Dictionary*>(this, _NS_PRIVATE_SEL(initWithCoder_), pCoder)
```

<a id="sym-1839316"></a>

## NS::Dictionary::keyEnumerator

Source/ThirdParty/MetalCPP/Foundation/NSDictionary.hpp, строка 108 · function

```
_NS_INLINE NS::Enumerator<_KeyType> * NS::Dictionary::keyEnumerator() const
```

Границы Ctags · строки 108–111

```
110 Возвращает Object::sendMessage<Enumerator<_KeyType>*>(this, _NS_PRIVATE_SEL(keyEnumerator))
```

<a id="sym-1839317"></a>

## NS::Dictionary::object

Source/ThirdParty/MetalCPP/Foundation/NSDictionary.hpp, строка 116 · function

```
_NS_INLINE _Object * NS::Dictionary::object(const Object * pKey) const
```

Границы Ctags · строки 116–119

```
118 Возвращает Object::sendMessage<_Object*>(this, _NS_PRIVATE_SEL(objectForKey_), pKey)
```

<a id="sym-1839318"></a>

## NS::Dictionary::count

Source/ThirdParty/MetalCPP/Foundation/NSDictionary.hpp, строка 123 · function

```
_NS_INLINE NS::UInteger NS::Dictionary::count() const
```

Границы Ctags · строки 123–126

```
125 Возвращает Object::sendMessage<UInteger>(this, _NS_PRIVATE_SEL(count))
```

<a id="sym-1839319"></a>

## NS::FastEnumeration::countByEnumerating

Source/ThirdParty/MetalCPP/Foundation/NSEnumerator.hpp, строка 43 · prototype

```
NS::UInteger NS::FastEnumeration::countByEnumerating(FastEnumerationState * pState,Object ** pBuffer,NS::UInteger len)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839320"></a>

## NS::Enumerator::nextObject

Source/ThirdParty/MetalCPP/Foundation/NSEnumerator.hpp, строка 50 · prototype

```
_ObjectType * NS::Enumerator::nextObject()
```

Реализация для этой записи пока не установлена.

<a id="sym-1839321"></a>

## NS::Enumerator::allObjects

Source/ThirdParty/MetalCPP/Foundation/NSEnumerator.hpp, строка 51 · prototype

```
class:Array * NS::Enumerator::allObjects()
```

[Разбор связанной реализации](symbols-1840.md#sym-1839324)

<a id="sym-1839322"></a>

## NS::FastEnumeration::countByEnumerating

Source/ThirdParty/MetalCPP/Foundation/NSEnumerator.hpp, строка 57 · function

```
_NS_INLINE NS::UInteger NS::FastEnumeration::countByEnumerating(FastEnumerationState * pState,Object ** pBuffer,NS::UInteger len)
```

Границы Ctags · строки 57–60

```
59 Возвращает Object::sendMessage<UInteger>(this, _NS_PRIVATE_SEL(countByEnumeratingWithState_objects_count_), pState, pBuffer, len)
```

<a id="sym-1839323"></a>

## NS::Enumerator::nextObject

Source/ThirdParty/MetalCPP/Foundation/NSEnumerator.hpp, строка 65 · function

```
_NS_INLINE _ObjectType * NS::Enumerator::nextObject()
```

Границы Ctags · строки 65–68

```
67 Возвращает Object::sendMessage<_ObjectType*>(this, _NS_PRIVATE_SEL(nextObject))
```

<a id="sym-1839324"></a>

## NS::Enumerator::allObjects

Source/ThirdParty/MetalCPP/Foundation/NSEnumerator.hpp, строка 73 · function

```
_NS_INLINE NS::Array * NS::Enumerator::allObjects()
```

Границы Ctags · строки 73–76

```
75 Возвращает Object::sendMessage<Array*>(this, _NS_PRIVATE_SEL(allObjects))
```

<a id="sym-1839325"></a>

## NS::_NS_CONST

Source/ThirdParty/MetalCPP/Foundation/NSError.hpp, строка 36 · prototype

```
NS::_NS_CONST(ErrorDomain,CocoaErrorDomain)
```

[Одноимённые определения макроса](macros.md#macro-2077)

<a id="sym-1839326"></a>

## NS::_NS_CONST

Source/ThirdParty/MetalCPP/Foundation/NSError.hpp, строка 37 · prototype

```
NS::_NS_CONST(ErrorDomain,POSIXErrorDomain)
```

[Одноимённые определения макроса](macros.md#macro-2077)

<a id="sym-1839327"></a>

## NS::_NS_CONST

Source/ThirdParty/MetalCPP/Foundation/NSError.hpp, строка 38 · prototype

```
NS::_NS_CONST(ErrorDomain,OSStatusErrorDomain)
```

[Одноимённые определения макроса](macros.md#macro-2077)

<a id="sym-1839328"></a>

## NS::_NS_CONST

Source/ThirdParty/MetalCPP/Foundation/NSError.hpp, строка 39 · prototype

```
NS::_NS_CONST(ErrorDomain,MachErrorDomain)
```

[Одноимённые определения макроса](macros.md#macro-2077)

<a id="sym-1839329"></a>

## NS::_NS_CONST

Source/ThirdParty/MetalCPP/Foundation/NSError.hpp, строка 43 · prototype

```
NS::_NS_CONST(ErrorUserInfoKey,UnderlyingErrorKey)
```

[Одноимённые определения макроса](macros.md#macro-2077)

<a id="sym-1839330"></a>

## NS::_NS_CONST

Source/ThirdParty/MetalCPP/Foundation/NSError.hpp, строка 44 · prototype

```
NS::_NS_CONST(ErrorUserInfoKey,LocalizedDescriptionKey)
```

[Одноимённые определения макроса](macros.md#macro-2077)

<a id="sym-1839331"></a>

## NS::_NS_CONST

Source/ThirdParty/MetalCPP/Foundation/NSError.hpp, строка 45 · prototype

```
NS::_NS_CONST(ErrorUserInfoKey,LocalizedFailureReasonErrorKey)
```

[Одноимённые определения макроса](macros.md#macro-2077)

<a id="sym-1839332"></a>

## NS::_NS_CONST

Source/ThirdParty/MetalCPP/Foundation/NSError.hpp, строка 46 · prototype

```
NS::_NS_CONST(ErrorUserInfoKey,LocalizedRecoverySuggestionErrorKey)
```

[Одноимённые определения макроса](macros.md#macro-2077)

<a id="sym-1839333"></a>

## NS::_NS_CONST

Source/ThirdParty/MetalCPP/Foundation/NSError.hpp, строка 47 · prototype

```
NS::_NS_CONST(ErrorUserInfoKey,LocalizedRecoveryOptionsErrorKey)
```

[Одноимённые определения макроса](macros.md#macro-2077)

<a id="sym-1839334"></a>

## NS::_NS_CONST

Source/ThirdParty/MetalCPP/Foundation/NSError.hpp, строка 48 · prototype

```
NS::_NS_CONST(ErrorUserInfoKey,RecoveryAttempterErrorKey)
```

[Одноимённые определения макроса](macros.md#macro-2077)

<a id="sym-1839335"></a>

## NS::_NS_CONST

Source/ThirdParty/MetalCPP/Foundation/NSError.hpp, строка 49 · prototype

```
NS::_NS_CONST(ErrorUserInfoKey,HelpAnchorErrorKey)
```

[Одноимённые определения макроса](macros.md#macro-2077)

<a id="sym-1839336"></a>

## NS::_NS_CONST

Source/ThirdParty/MetalCPP/Foundation/NSError.hpp, строка 50 · prototype

```
NS::_NS_CONST(ErrorUserInfoKey,DebugDescriptionErrorKey)
```

[Одноимённые определения макроса](macros.md#macro-2077)

<a id="sym-1839337"></a>

## NS::_NS_CONST

Source/ThirdParty/MetalCPP/Foundation/NSError.hpp, строка 51 · prototype

```
NS::_NS_CONST(ErrorUserInfoKey,LocalizedFailureErrorKey)
```

[Одноимённые определения макроса](macros.md#macro-2077)

<a id="sym-1839338"></a>

## NS::_NS_CONST

Source/ThirdParty/MetalCPP/Foundation/NSError.hpp, строка 52 · prototype

```
NS::_NS_CONST(ErrorUserInfoKey,StringEncodingErrorKey)
```

[Одноимённые определения макроса](macros.md#macro-2077)

<a id="sym-1839339"></a>

## NS::_NS_CONST

Source/ThirdParty/MetalCPP/Foundation/NSError.hpp, строка 53 · prototype

```
NS::_NS_CONST(ErrorUserInfoKey,URLErrorKey)
```

[Одноимённые определения макроса](macros.md#macro-2077)

<a id="sym-1839340"></a>

## NS::_NS_CONST

Source/ThirdParty/MetalCPP/Foundation/NSError.hpp, строка 54 · prototype

```
NS::_NS_CONST(ErrorUserInfoKey,FilePathErrorKey)
```

[Одноимённые определения макроса](macros.md#macro-2077)

<a id="sym-1839341"></a>

## NS::Error::error

Source/ThirdParty/MetalCPP/Foundation/NSError.hpp, строка 59 · prototype

```
Error * NS::Error::error(ErrorDomain domain,Integer code,class Dictionary * pDictionary)
```

[Разбор связанной реализации](symbols-1840.md#sym-1839368)

<a id="sym-1839342"></a>

## NS::Error::alloc

Source/ThirdParty/MetalCPP/Foundation/NSError.hpp, строка 61 · prototype

```
Error * NS::Error::alloc()
```

[Разбор связанной реализации](symbols-1840.md#sym-1839369)

<a id="sym-1839343"></a>

## NS::Error::init

Source/ThirdParty/MetalCPP/Foundation/NSError.hpp, строка 62 · prototype

```
Error * NS::Error::init()
```

[Разбор связанной реализации](symbols-1840.md#sym-1839370)

<a id="sym-1839344"></a>

## NS::Error::init

Source/ThirdParty/MetalCPP/Foundation/NSError.hpp, строка 63 · prototype

```
Error * NS::Error::init(ErrorDomain domain,Integer code,class Dictionary * pDictionary)
```

[Разбор связанной реализации](symbols-1840.md#sym-1839371)

<a id="sym-1839345"></a>

## NS::Error::code

Source/ThirdParty/MetalCPP/Foundation/NSError.hpp, строка 65 · prototype

```
Integer NS::Error::code() const
```

[Разбор связанной реализации](symbols-1840.md#sym-1839372)

<a id="sym-1839346"></a>

## NS::Error::domain

Source/ThirdParty/MetalCPP/Foundation/NSError.hpp, строка 66 · prototype

```
ErrorDomain NS::Error::domain() const
```

[Разбор связанной реализации](symbols-1840.md#sym-1839373)

<a id="sym-1839347"></a>

## NS::Error::userInfo

Source/ThirdParty/MetalCPP/Foundation/NSError.hpp, строка 67 · prototype

```
class:Dictionary * NS::Error::userInfo() const
```

[Разбор связанной реализации](symbols-1840.md#sym-1839374)

<a id="sym-1839348"></a>

## NS::Error::localizedDescription

Source/ThirdParty/MetalCPP/Foundation/NSError.hpp, строка 69 · prototype

```
class:String * NS::Error::localizedDescription() const
```

[Разбор связанной реализации](symbols-1840.md#sym-1839375)

<a id="sym-1839349"></a>

## NS::Error::localizedRecoveryOptions

Source/ThirdParty/MetalCPP/Foundation/NSError.hpp, строка 70 · prototype

```
class:Array * NS::Error::localizedRecoveryOptions() const
```

[Разбор связанной реализации](symbols-1840.md#sym-1839376)

<a id="sym-1839350"></a>

## NS::Error::localizedRecoverySuggestion

Source/ThirdParty/MetalCPP/Foundation/NSError.hpp, строка 71 · prototype

```
class:String * NS::Error::localizedRecoverySuggestion() const
```

[Разбор связанной реализации](symbols-1840.md#sym-1839377)

<a id="sym-1839351"></a>

## NS::Error::localizedFailureReason

Source/ThirdParty/MetalCPP/Foundation/NSError.hpp, строка 72 · prototype

```
class:String * NS::Error::localizedFailureReason() const
```

[Разбор связанной реализации](symbols-1840.md#sym-1839378)

<a id="sym-1839352"></a>

## _NS_PRIVATE_DEF_CONST

Source/ThirdParty/MetalCPP/Foundation/NSError.hpp, строка 78 · prototype

```
_NS_PRIVATE_DEF_CONST(NS::ErrorDomain,CocoaErrorDomain)
```

[Одноимённые определения макроса](macros.md#macro-2079)

<a id="sym-1839353"></a>

## _NS_PRIVATE_DEF_CONST

Source/ThirdParty/MetalCPP/Foundation/NSError.hpp, строка 79 · prototype

```
_NS_PRIVATE_DEF_CONST(NS::ErrorDomain,POSIXErrorDomain)
```

[Одноимённые определения макроса](macros.md#macro-2079)

<a id="sym-1839354"></a>

## _NS_PRIVATE_DEF_CONST

Source/ThirdParty/MetalCPP/Foundation/NSError.hpp, строка 80 · prototype

```
_NS_PRIVATE_DEF_CONST(NS::ErrorDomain,OSStatusErrorDomain)
```

[Одноимённые определения макроса](macros.md#macro-2079)

<a id="sym-1839355"></a>

## _NS_PRIVATE_DEF_CONST

Source/ThirdParty/MetalCPP/Foundation/NSError.hpp, строка 81 · prototype

```
_NS_PRIVATE_DEF_CONST(NS::ErrorDomain,MachErrorDomain)
```

[Одноимённые определения макроса](macros.md#macro-2079)

<a id="sym-1839356"></a>

## _NS_PRIVATE_DEF_CONST

Source/ThirdParty/MetalCPP/Foundation/NSError.hpp, строка 83 · prototype

```
_NS_PRIVATE_DEF_CONST(NS::ErrorUserInfoKey,UnderlyingErrorKey)
```

[Одноимённые определения макроса](macros.md#macro-2079)

<a id="sym-1839357"></a>

## _NS_PRIVATE_DEF_CONST

Source/ThirdParty/MetalCPP/Foundation/NSError.hpp, строка 84 · prototype

```
_NS_PRIVATE_DEF_CONST(NS::ErrorUserInfoKey,LocalizedDescriptionKey)
```

[Одноимённые определения макроса](macros.md#macro-2079)

<a id="sym-1839358"></a>

## _NS_PRIVATE_DEF_CONST

Source/ThirdParty/MetalCPP/Foundation/NSError.hpp, строка 85 · prototype

```
_NS_PRIVATE_DEF_CONST(NS::ErrorUserInfoKey,LocalizedFailureReasonErrorKey)
```

[Одноимённые определения макроса](macros.md#macro-2079)

<a id="sym-1839359"></a>

## _NS_PRIVATE_DEF_CONST

Source/ThirdParty/MetalCPP/Foundation/NSError.hpp, строка 86 · prototype

```
_NS_PRIVATE_DEF_CONST(NS::ErrorUserInfoKey,LocalizedRecoverySuggestionErrorKey)
```

[Одноимённые определения макроса](macros.md#macro-2079)

<a id="sym-1839360"></a>

## _NS_PRIVATE_DEF_CONST

Source/ThirdParty/MetalCPP/Foundation/NSError.hpp, строка 87 · prototype

```
_NS_PRIVATE_DEF_CONST(NS::ErrorUserInfoKey,LocalizedRecoveryOptionsErrorKey)
```

[Одноимённые определения макроса](macros.md#macro-2079)

<a id="sym-1839361"></a>

## _NS_PRIVATE_DEF_CONST

Source/ThirdParty/MetalCPP/Foundation/NSError.hpp, строка 88 · prototype

```
_NS_PRIVATE_DEF_CONST(NS::ErrorUserInfoKey,RecoveryAttempterErrorKey)
```

[Одноимённые определения макроса](macros.md#macro-2079)

<a id="sym-1839362"></a>

## _NS_PRIVATE_DEF_CONST

Source/ThirdParty/MetalCPP/Foundation/NSError.hpp, строка 89 · prototype

```
_NS_PRIVATE_DEF_CONST(NS::ErrorUserInfoKey,HelpAnchorErrorKey)
```

[Одноимённые определения макроса](macros.md#macro-2079)

<a id="sym-1839363"></a>

## _NS_PRIVATE_DEF_CONST

Source/ThirdParty/MetalCPP/Foundation/NSError.hpp, строка 90 · prototype

```
_NS_PRIVATE_DEF_CONST(NS::ErrorUserInfoKey,DebugDescriptionErrorKey)
```

[Одноимённые определения макроса](macros.md#macro-2079)

<a id="sym-1839364"></a>

## _NS_PRIVATE_DEF_CONST

Source/ThirdParty/MetalCPP/Foundation/NSError.hpp, строка 91 · prototype

```
_NS_PRIVATE_DEF_CONST(NS::ErrorUserInfoKey,LocalizedFailureErrorKey)
```

[Одноимённые определения макроса](macros.md#macro-2079)

<a id="sym-1839365"></a>

## _NS_PRIVATE_DEF_CONST

Source/ThirdParty/MetalCPP/Foundation/NSError.hpp, строка 92 · prototype

```
_NS_PRIVATE_DEF_CONST(NS::ErrorUserInfoKey,StringEncodingErrorKey)
```

[Одноимённые определения макроса](macros.md#macro-2079)

<a id="sym-1839366"></a>

## _NS_PRIVATE_DEF_CONST

Source/ThirdParty/MetalCPP/Foundation/NSError.hpp, строка 93 · prototype

```
_NS_PRIVATE_DEF_CONST(NS::ErrorUserInfoKey,URLErrorKey)
```

[Одноимённые определения макроса](macros.md#macro-2079)

<a id="sym-1839367"></a>

## _NS_PRIVATE_DEF_CONST

Source/ThirdParty/MetalCPP/Foundation/NSError.hpp, строка 94 · prototype

```
_NS_PRIVATE_DEF_CONST(NS::ErrorUserInfoKey,FilePathErrorKey)
```

[Одноимённые определения макроса](macros.md#macro-2079)

<a id="sym-1839368"></a>

## NS::Error::error

Source/ThirdParty/MetalCPP/Foundation/NSError.hpp, строка 98 · function

```
_NS_INLINE NS::Error * NS::Error::error(ErrorDomain domain,Integer code,class Dictionary * pDictionary)
```

Границы Ctags · строки 98–101

```
100 Возвращает Object::sendMessage<Error*>(_NS_PRIVATE_CLS(NSError), _NS_PRIVATE_SEL(errorWithDomain_code_userInfo_), domain, code, pDictionary)
```

<a id="sym-1839369"></a>

## NS::Error::alloc

Source/ThirdParty/MetalCPP/Foundation/NSError.hpp, строка 105 · function

```
_NS_INLINE NS::Error * NS::Error::alloc()
```

Границы Ctags · строки 105–108

```
107 Возвращает Object::alloc<Error>(_NS_PRIVATE_CLS(NSError))
```

<a id="sym-1839370"></a>

## NS::Error::init

Source/ThirdParty/MetalCPP/Foundation/NSError.hpp, строка 112 · function

```
_NS_INLINE NS::Error * NS::Error::init()
```

Границы Ctags · строки 112–115

```
114 Возвращает Object::init<Error>()
```

<a id="sym-1839371"></a>

## NS::Error::init

Source/ThirdParty/MetalCPP/Foundation/NSError.hpp, строка 119 · function

```
_NS_INLINE NS::Error * NS::Error::init(ErrorDomain domain,Integer code,class Dictionary * pDictionary)
```

Границы Ctags · строки 119–122

```
121 Возвращает Object::sendMessage<Error*>(this, _NS_PRIVATE_SEL(initWithDomain_code_userInfo_), domain, code, pDictionary)
```

<a id="sym-1839372"></a>

## NS::Error::code

Source/ThirdParty/MetalCPP/Foundation/NSError.hpp, строка 126 · function

```
_NS_INLINE NS::Integer NS::Error::code() const
```

Границы Ctags · строки 126–129

```
128 Возвращает Object::sendMessage<Integer>(this, _NS_PRIVATE_SEL(code))
```

<a id="sym-1839373"></a>

## NS::Error::domain

Source/ThirdParty/MetalCPP/Foundation/NSError.hpp, строка 133 · function

```
_NS_INLINE NS::ErrorDomain NS::Error::domain() const
```

Границы Ctags · строки 133–136

```
135 Возвращает Object::sendMessage<ErrorDomain>(this, _NS_PRIVATE_SEL(domain))
```

<a id="sym-1839374"></a>

## NS::Error::userInfo

Source/ThirdParty/MetalCPP/Foundation/NSError.hpp, строка 140 · function

```
_NS_INLINE NS::Dictionary * NS::Error::userInfo() const
```

Границы Ctags · строки 140–143

```
142 Возвращает Object::sendMessage<Dictionary*>(this, _NS_PRIVATE_SEL(userInfo))
```

<a id="sym-1839375"></a>

## NS::Error::localizedDescription

Source/ThirdParty/MetalCPP/Foundation/NSError.hpp, строка 147 · function

```
_NS_INLINE NS::String * NS::Error::localizedDescription() const
```

Границы Ctags · строки 147–150

```
149 Возвращает Object::sendMessage<String*>(this, _NS_PRIVATE_SEL(localizedDescription))
```

<a id="sym-1839376"></a>

## NS::Error::localizedRecoveryOptions

Source/ThirdParty/MetalCPP/Foundation/NSError.hpp, строка 154 · function

```
_NS_INLINE NS::Array * NS::Error::localizedRecoveryOptions() const
```

Границы Ctags · строки 154–157

```
156 Возвращает Object::sendMessage<Array*>(this, _NS_PRIVATE_SEL(localizedRecoveryOptions))
```

<a id="sym-1839377"></a>

## NS::Error::localizedRecoverySuggestion

Source/ThirdParty/MetalCPP/Foundation/NSError.hpp, строка 161 · function

```
_NS_INLINE NS::String * NS::Error::localizedRecoverySuggestion() const
```

Границы Ctags · строки 161–164

```
163 Возвращает Object::sendMessage<String*>(this, _NS_PRIVATE_SEL(localizedRecoverySuggestion))
```

<a id="sym-1839378"></a>

## NS::Error::localizedFailureReason

Source/ThirdParty/MetalCPP/Foundation/NSError.hpp, строка 168 · function

```
_NS_INLINE NS::String * NS::Error::localizedFailureReason() const
```

Границы Ctags · строки 168–171

```
170 Возвращает Object::sendMessage<String*>(this, _NS_PRIVATE_SEL(localizedFailureReason))
```

<a id="sym-1839379"></a>

## NS::Locking::lock

Source/ThirdParty/MetalCPP/Foundation/NSLock.hpp, строка 41 · prototype

```
void NS::Locking::lock()
```

Реализация для этой записи пока не установлена.

<a id="sym-1839380"></a>

## NS::Locking::unlock

Source/ThirdParty/MetalCPP/Foundation/NSLock.hpp, строка 42 · prototype

```
void NS::Locking::unlock()
```

Реализация для этой записи пока не установлена.

<a id="sym-1839381"></a>

## NS::Condition::alloc

Source/ThirdParty/MetalCPP/Foundation/NSLock.hpp, строка 48 · prototype

```
Condition * NS::Condition::alloc()
```

[Разбор связанной реализации](symbols-1840.md#sym-1839389)

<a id="sym-1839382"></a>

## NS::Condition::init

Source/ThirdParty/MetalCPP/Foundation/NSLock.hpp, строка 50 · prototype

```
Condition * NS::Condition::init()
```

[Разбор связанной реализации](symbols-1840.md#sym-1839390)

<a id="sym-1839383"></a>

## NS::Condition::wait

Source/ThirdParty/MetalCPP/Foundation/NSLock.hpp, строка 52 · prototype

```
void NS::Condition::wait()
```

Реализация для этой записи пока не установлена.

<a id="sym-1839384"></a>

## NS::Condition::waitUntilDate

Source/ThirdParty/MetalCPP/Foundation/NSLock.hpp, строка 53 · prototype

```
bool NS::Condition::waitUntilDate(Date * pLimit)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839385"></a>

## NS::Condition::signal

Source/ThirdParty/MetalCPP/Foundation/NSLock.hpp, строка 54 · prototype

```
void NS::Condition::signal()
```

Реализация для этой записи пока не установлена.

<a id="sym-1839386"></a>

## NS::Condition::broadcast

Source/ThirdParty/MetalCPP/Foundation/NSLock.hpp, строка 55 · prototype

```
void NS::Condition::broadcast()
```

Реализация для этой записи пока не установлена.

<a id="sym-1839387"></a>

## NS::Locking::lock

Source/ThirdParty/MetalCPP/Foundation/NSLock.hpp, строка 63 · function

```
_NS_INLINE void NS::Locking::lock()
```

Границы Ctags · строки 63–66

```
65 Вызывает NS::Object::sendMessage<void>(this, _NS_PRIVATE_SEL(lock))
```

<a id="sym-1839388"></a>

## NS::Locking::unlock

Source/ThirdParty/MetalCPP/Foundation/NSLock.hpp, строка 71 · function

```
_NS_INLINE void NS::Locking::unlock()
```

Границы Ctags · строки 71–74

```
73 Вызывает NS::Object::sendMessage<void>(this, _NS_PRIVATE_SEL(unlock))
```

<a id="sym-1839389"></a>

## NS::Condition::alloc

Source/ThirdParty/MetalCPP/Foundation/NSLock.hpp, строка 78 · function

```
_NS_INLINE NS::Condition * NS::Condition::alloc()
```

Границы Ctags · строки 78–81

```
80 Возвращает NS::Object::alloc<NS::Condition>(_NS_PRIVATE_CLS(NSCondition))
```

<a id="sym-1839390"></a>

## NS::Condition::init

Source/ThirdParty/MetalCPP/Foundation/NSLock.hpp, строка 85 · function

```
_NS_INLINE NS::Condition * NS::Condition::init()
```

Границы Ctags · строки 85–88

```
87 Возвращает NS::Object::init<NS::Condition>()
```

<a id="sym-1839391"></a>

## NS::Condition::wait

Source/ThirdParty/MetalCPP/Foundation/NSLock.hpp, строка 92 · function

```
_NS_INLINE void NS::Condition::wait()
```

Границы Ctags · строки 92–95

```
94 Вызывает NS::Object::sendMessage<void>(this, _NS_PRIVATE_SEL(wait))
```

<a id="sym-1839392"></a>

## NS::Condition::waitUntilDate

Source/ThirdParty/MetalCPP/Foundation/NSLock.hpp, строка 99 · function

```
_NS_INLINE bool NS::Condition::waitUntilDate(NS::Date * pLimit)
```

Границы Ctags · строки 99–102

```
101 Возвращает NS::Object::sendMessage<bool>(this, _NS_PRIVATE_SEL(waitUntilDate_), pLimit)
```

<a id="sym-1839393"></a>

## NS::Condition::signal

Source/ThirdParty/MetalCPP/Foundation/NSLock.hpp, строка 106 · function

```
_NS_INLINE void NS::Condition::signal()
```

Границы Ctags · строки 106–109

```
108 Вызывает NS::Object::sendMessage<void>(this, _NS_PRIVATE_SEL(signal))
```

<a id="sym-1839394"></a>

## NS::Condition::broadcast

Source/ThirdParty/MetalCPP/Foundation/NSLock.hpp, строка 113 · function

```
_NS_INLINE void NS::Condition::broadcast()
```

Границы Ctags · строки 113–116

```
115 Вызывает NS::Object::sendMessage<void>(this, _NS_PRIVATE_SEL(broadcast))
```

<a id="sym-1839395"></a>

## NS::Notification::name

Source/ThirdParty/MetalCPP/Foundation/NSNotification.hpp, строка 41 · prototype

```
NS::String * NS::Notification::name() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839396"></a>

## NS::Notification::object

Source/ThirdParty/MetalCPP/Foundation/NSNotification.hpp, строка 42 · prototype

```
NS::Object * NS::Notification::object() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839397"></a>

## NS::Notification::userInfo

Source/ThirdParty/MetalCPP/Foundation/NSNotification.hpp, строка 43 · prototype

```
NS::Dictionary * NS::Notification::userInfo() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839398"></a>

## NS::NotificationCenter::defaultCenter

Source/ThirdParty/MetalCPP/Foundation/NSNotification.hpp, строка 52 · prototype

```
class:NotificationCenter * NS::NotificationCenter::defaultCenter()
```

[Разбор связанной реализации](symbols-1840.md#sym-1839405)

<a id="sym-1839399"></a>

## NS::NotificationCenter::addObserver

Source/ThirdParty/MetalCPP/Foundation/NSNotification.hpp, строка 53 · prototype

```
Object * NS::NotificationCenter::addObserver(NotificationName name,Object * pObj,void * pQueue,ObserverBlock block)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839400"></a>

## NS::NotificationCenter::addObserver

Source/ThirdParty/MetalCPP/Foundation/NSNotification.hpp, строка 54 · prototype

```
Object * NS::NotificationCenter::addObserver(NotificationName name,Object * pObj,void * pQueue,ObserverFunction & handler)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839401"></a>

## NS::NotificationCenter::removeObserver

Source/ThirdParty/MetalCPP/Foundation/NSNotification.hpp, строка 55 · prototype

```
void NS::NotificationCenter::removeObserver(Object * pObserver)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839402"></a>

## NS::Notification::name

Source/ThirdParty/MetalCPP/Foundation/NSNotification.hpp, строка 62 · function

```
_NS_INLINE NS::String * NS::Notification::name() const
```

Границы Ctags · строки 62–65

```
64 Возвращает Object::sendMessage<NS::String*>(this, _NS_PRIVATE_SEL(name))
```

<a id="sym-1839403"></a>

## NS::Notification::object

Source/ThirdParty/MetalCPP/Foundation/NSNotification.hpp, строка 69 · function

```
_NS_INLINE NS::Object * NS::Notification::object() const
```

Границы Ctags · строки 69–72

```
71 Возвращает Object::sendMessage<NS::Object*>(this, _NS_PRIVATE_SEL(object))
```

<a id="sym-1839404"></a>

## NS::Notification::userInfo

Source/ThirdParty/MetalCPP/Foundation/NSNotification.hpp, строка 76 · function

```
_NS_INLINE NS::Dictionary * NS::Notification::userInfo() const
```

Границы Ctags · строки 76–79

```
78 Возвращает Object::sendMessage<NS::Dictionary*>(this, _NS_PRIVATE_SEL(userInfo))
```

<a id="sym-1839405"></a>

## NS::NotificationCenter::defaultCenter

Source/ThirdParty/MetalCPP/Foundation/NSNotification.hpp, строка 83 · function

```
_NS_INLINE NS::NotificationCenter * NS::NotificationCenter::defaultCenter()
```

Границы Ctags · строки 83–86

```
85 Возвращает NS::Object::sendMessage<NS::NotificationCenter*>(_NS_PRIVATE_CLS(NSNotificationCenter), _NS_PRIVATE_SEL(defaultCenter))
```

<a id="sym-1839406"></a>

## NS::NotificationCenter::addObserver

Source/ThirdParty/MetalCPP/Foundation/NSNotification.hpp, строка 90 · function

```
_NS_INLINE NS::Object * NS::NotificationCenter::addObserver(NS::NotificationName name,Object * pObj,void * pQueue,NS::ObserverBlock block)
```

Границы Ctags · строки 90–93

```
92 Возвращает NS::Object::sendMessage<Object*>(this, _NS_PRIVATE_SEL(addObserverName_object_queue_block_), name, pObj, pQueue, block)
```

<a id="sym-1839407"></a>

## NS::NotificationCenter::addObserver

Source/ThirdParty/MetalCPP/Foundation/NSNotification.hpp, строка 97 · function

```
_NS_INLINE NS::Object * NS::NotificationCenter::addObserver(NS::NotificationName name,Object * pObj,void * pQueue,NS::ObserverFunction & handler)
```

Границы Ctags с фрагментами · строки 97–102

```
99 Объявляет — __block ObserverFunction blockFunction = handler;
101 Возвращает addObserver(name, pObj, pQueue, ^(NS::Notification* pNotif) {blockFunction(pNotif);})
```

<a id="sym-1839408"></a>

## NS::NotificationCenter::removeObserver

Source/ThirdParty/MetalCPP/Foundation/NSNotification.hpp, строка 106 · function

```
_NS_INLINE void NS::NotificationCenter::removeObserver(Object * pObserver)
```

Границы Ctags · строки 106–109

```
108 Возвращает NS::Object::sendMessage<void>(this, _NS_PRIVATE_SEL(removeObserver_), pObserver)
```

<a id="sym-1839409"></a>

## NS::Value::value

Source/ThirdParty/MetalCPP/Foundation/NSNumber.hpp, строка 36 · prototype

```
Value * NS::Value::value(const void * pValue,const char * pType)
```

[Разбор связанной реализации](symbols-1840.md#sym-1839465)

<a id="sym-1839410"></a>

## NS::Value::value

Source/ThirdParty/MetalCPP/Foundation/NSNumber.hpp, строка 37 · prototype

```
Value * NS::Value::value(const void * pPointer)
```

[Разбор связанной реализации](symbols-1840.md#sym-1839466)

<a id="sym-1839411"></a>

## NS::Value::alloc

Source/ThirdParty/MetalCPP/Foundation/NSNumber.hpp, строка 39 · prototype

```
Value * NS::Value::alloc()
```

[Разбор связанной реализации](symbols-1840.md#sym-1839467)

<a id="sym-1839412"></a>

## NS::Value::init

Source/ThirdParty/MetalCPP/Foundation/NSNumber.hpp, строка 41 · prototype

```
Value * NS::Value::init(const void * pValue,const char * pType)
```

[Разбор связанной реализации](symbols-1840.md#sym-1839468)

<a id="sym-1839413"></a>

## NS::Value::init

Source/ThirdParty/MetalCPP/Foundation/NSNumber.hpp, строка 42 · prototype

```
Value * NS::Value::init(const class Coder * pCoder)
```

[Разбор связанной реализации](symbols-1840.md#sym-1839469)

<a id="sym-1839414"></a>

## NS::Value::getValue

Source/ThirdParty/MetalCPP/Foundation/NSNumber.hpp, строка 44 · prototype

```
void NS::Value::getValue(void * pValue,UInteger size) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839415"></a>

## NS::Value::objCType

Source/ThirdParty/MetalCPP/Foundation/NSNumber.hpp, строка 45 · prototype

```
const char * NS::Value::objCType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839416"></a>

## NS::Value::isEqualToValue

Source/ThirdParty/MetalCPP/Foundation/NSNumber.hpp, строка 47 · prototype

```
bool NS::Value::isEqualToValue(Value * pValue) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839417"></a>

## NS::Value::pointerValue

Source/ThirdParty/MetalCPP/Foundation/NSNumber.hpp, строка 48 · prototype

```
void * NS::Value::pointerValue() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839418"></a>

## NS::Number::number

Source/ThirdParty/MetalCPP/Foundation/NSNumber.hpp, строка 54 · prototype

```
Number * NS::Number::number(char value)
```

[Разбор связанной реализации](symbols-1840.md#sym-1839474)

<a id="sym-1839419"></a>

## NS::Number::number

Source/ThirdParty/MetalCPP/Foundation/NSNumber.hpp, строка 55 · prototype

```
Number * NS::Number::number(unsigned char value)
```

[Разбор связанной реализации](symbols-1840.md#sym-1839475)

<a id="sym-1839420"></a>

## NS::Number::number

Source/ThirdParty/MetalCPP/Foundation/NSNumber.hpp, строка 56 · prototype

```
Number * NS::Number::number(short value)
```

[Разбор связанной реализации](symbols-1840.md#sym-1839476)

<a id="sym-1839421"></a>

## NS::Number::number

Source/ThirdParty/MetalCPP/Foundation/NSNumber.hpp, строка 57 · prototype

```
Number * NS::Number::number(unsigned short value)
```

[Разбор связанной реализации](symbols-1840.md#sym-1839477)

<a id="sym-1839422"></a>

## NS::Number::number

Source/ThirdParty/MetalCPP/Foundation/NSNumber.hpp, строка 58 · prototype

```
Number * NS::Number::number(int value)
```

[Разбор связанной реализации](symbols-1840.md#sym-1839478)

<a id="sym-1839423"></a>

## NS::Number::number

Source/ThirdParty/MetalCPP/Foundation/NSNumber.hpp, строка 59 · prototype

```
Number * NS::Number::number(unsigned int value)
```

[Разбор связанной реализации](symbols-1840.md#sym-1839479)

<a id="sym-1839424"></a>

## NS::Number::number

Source/ThirdParty/MetalCPP/Foundation/NSNumber.hpp, строка 60 · prototype

```
Number * NS::Number::number(long value)
```

[Разбор связанной реализации](symbols-1840.md#sym-1839480)

<a id="sym-1839425"></a>

## NS::Number::number

Source/ThirdParty/MetalCPP/Foundation/NSNumber.hpp, строка 61 · prototype

```
Number * NS::Number::number(unsigned long value)
```

[Разбор связанной реализации](symbols-1840.md#sym-1839481)

<a id="sym-1839426"></a>

## NS::Number::number

Source/ThirdParty/MetalCPP/Foundation/NSNumber.hpp, строка 62 · prototype

```
Number * NS::Number::number(long long value)
```

[Разбор связанной реализации](symbols-1840.md#sym-1839482)

<a id="sym-1839427"></a>

## NS::Number::number

Source/ThirdParty/MetalCPP/Foundation/NSNumber.hpp, строка 63 · prototype

```
Number * NS::Number::number(unsigned long long value)
```

[Разбор связанной реализации](symbols-1840.md#sym-1839483)

<a id="sym-1839428"></a>

## NS::Number::number

Source/ThirdParty/MetalCPP/Foundation/NSNumber.hpp, строка 64 · prototype

```
Number * NS::Number::number(float value)
```

[Разбор связанной реализации](symbols-1840.md#sym-1839484)

<a id="sym-1839429"></a>

## NS::Number::number

Source/ThirdParty/MetalCPP/Foundation/NSNumber.hpp, строка 65 · prototype

```
Number * NS::Number::number(double value)
```

[Разбор связанной реализации](symbols-1840.md#sym-1839485)

<a id="sym-1839430"></a>

## NS::Number::number

Source/ThirdParty/MetalCPP/Foundation/NSNumber.hpp, строка 66 · prototype

```
Number * NS::Number::number(bool value)
```

[Разбор связанной реализации](symbols-1840.md#sym-1839486)

<a id="sym-1839431"></a>

## NS::Number::alloc

Source/ThirdParty/MetalCPP/Foundation/NSNumber.hpp, строка 68 · prototype

```
Number * NS::Number::alloc()
```

[Разбор связанной реализации](symbols-1840.md#sym-1839487)

<a id="sym-1839432"></a>

## NS::Number::init

Source/ThirdParty/MetalCPP/Foundation/NSNumber.hpp, строка 70 · prototype

```
Number * NS::Number::init(const class Coder * pCoder)
```

[Разбор связанной реализации](symbols-1840.md#sym-1839488)

<a id="sym-1839433"></a>

## NS::Number::init

Source/ThirdParty/MetalCPP/Foundation/NSNumber.hpp, строка 71 · prototype

```
Number * NS::Number::init(char value)
```

[Разбор связанной реализации](symbols-1840.md#sym-1839489)

<a id="sym-1839434"></a>

## NS::Number::init

Source/ThirdParty/MetalCPP/Foundation/NSNumber.hpp, строка 72 · prototype

```
Number * NS::Number::init(unsigned char value)
```

[Разбор связанной реализации](symbols-1840.md#sym-1839490)

<a id="sym-1839435"></a>

## NS::Number::init

Source/ThirdParty/MetalCPP/Foundation/NSNumber.hpp, строка 73 · prototype

```
Number * NS::Number::init(short value)
```

[Разбор связанной реализации](symbols-1840.md#sym-1839491)

<a id="sym-1839436"></a>

## NS::Number::init

Source/ThirdParty/MetalCPP/Foundation/NSNumber.hpp, строка 74 · prototype

```
Number * NS::Number::init(unsigned short value)
```

[Разбор связанной реализации](symbols-1840.md#sym-1839492)

<a id="sym-1839437"></a>

## NS::Number::init

Source/ThirdParty/MetalCPP/Foundation/NSNumber.hpp, строка 75 · prototype

```
Number * NS::Number::init(int value)
```

[Разбор связанной реализации](symbols-1840.md#sym-1839493)

<a id="sym-1839438"></a>

## NS::Number::init

Source/ThirdParty/MetalCPP/Foundation/NSNumber.hpp, строка 76 · prototype

```
Number * NS::Number::init(unsigned int value)
```

[Разбор связанной реализации](symbols-1840.md#sym-1839494)

<a id="sym-1839439"></a>

## NS::Number::init

Source/ThirdParty/MetalCPP/Foundation/NSNumber.hpp, строка 77 · prototype

```
Number * NS::Number::init(long value)
```

[Разбор связанной реализации](symbols-1840.md#sym-1839495)

<a id="sym-1839440"></a>

## NS::Number::init

Source/ThirdParty/MetalCPP/Foundation/NSNumber.hpp, строка 78 · prototype

```
Number * NS::Number::init(unsigned long value)
```

[Разбор связанной реализации](symbols-1840.md#sym-1839496)

<a id="sym-1839441"></a>

## NS::Number::init

Source/ThirdParty/MetalCPP/Foundation/NSNumber.hpp, строка 79 · prototype

```
Number * NS::Number::init(long long value)
```

[Разбор связанной реализации](symbols-1840.md#sym-1839497)

<a id="sym-1839442"></a>

## NS::Number::init

Source/ThirdParty/MetalCPP/Foundation/NSNumber.hpp, строка 80 · prototype

```
Number * NS::Number::init(unsigned long long value)
```

[Разбор связанной реализации](symbols-1840.md#sym-1839498)

<a id="sym-1839443"></a>

## NS::Number::init

Source/ThirdParty/MetalCPP/Foundation/NSNumber.hpp, строка 81 · prototype

```
Number * NS::Number::init(float value)
```

[Разбор связанной реализации](symbols-1840.md#sym-1839499)

<a id="sym-1839444"></a>

## NS::Number::init

Source/ThirdParty/MetalCPP/Foundation/NSNumber.hpp, строка 82 · prototype

```
Number * NS::Number::init(double value)
```

[Разбор связанной реализации](symbols-1840.md#sym-1839500)

<a id="sym-1839445"></a>

## NS::Number::init

Source/ThirdParty/MetalCPP/Foundation/NSNumber.hpp, строка 83 · prototype

```
Number * NS::Number::init(bool value)
```

[Разбор связанной реализации](symbols-1840.md#sym-1839501)

<a id="sym-1839446"></a>

## NS::Number::charValue

Source/ThirdParty/MetalCPP/Foundation/NSNumber.hpp, строка 85 · prototype

```
char NS::Number::charValue() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839447"></a>

## NS::Number::unsignedCharValue

Source/ThirdParty/MetalCPP/Foundation/NSNumber.hpp, строка 86 · prototype

```
unsigned char NS::Number::unsignedCharValue() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839448"></a>

## NS::Number::shortValue

Source/ThirdParty/MetalCPP/Foundation/NSNumber.hpp, строка 87 · prototype

```
short NS::Number::shortValue() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839449"></a>

## NS::Number::unsignedShortValue

Source/ThirdParty/MetalCPP/Foundation/NSNumber.hpp, строка 88 · prototype

```
unsigned short NS::Number::unsignedShortValue() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839450"></a>

## NS::Number::intValue

Source/ThirdParty/MetalCPP/Foundation/NSNumber.hpp, строка 89 · prototype

```
int NS::Number::intValue() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839451"></a>

## NS::Number::unsignedIntValue

Source/ThirdParty/MetalCPP/Foundation/NSNumber.hpp, строка 90 · prototype

```
unsigned int NS::Number::unsignedIntValue() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839452"></a>

## NS::Number::longValue

Source/ThirdParty/MetalCPP/Foundation/NSNumber.hpp, строка 91 · prototype

```
long NS::Number::longValue() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839453"></a>

## NS::Number::unsignedLongValue

Source/ThirdParty/MetalCPP/Foundation/NSNumber.hpp, строка 92 · prototype

```
unsigned long NS::Number::unsignedLongValue() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839454"></a>

## NS::Number::longLongValue

Source/ThirdParty/MetalCPP/Foundation/NSNumber.hpp, строка 93 · prototype

```
long long NS::Number::longLongValue() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839455"></a>

## NS::Number::unsignedLongLongValue

Source/ThirdParty/MetalCPP/Foundation/NSNumber.hpp, строка 94 · prototype

```
unsigned long long NS::Number::unsignedLongLongValue() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839456"></a>

## NS::Number::floatValue

Source/ThirdParty/MetalCPP/Foundation/NSNumber.hpp, строка 95 · prototype

```
float NS::Number::floatValue() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839457"></a>

## NS::Number::doubleValue

Source/ThirdParty/MetalCPP/Foundation/NSNumber.hpp, строка 96 · prototype

```
double NS::Number::doubleValue() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839458"></a>

## NS::Number::boolValue

Source/ThirdParty/MetalCPP/Foundation/NSNumber.hpp, строка 97 · prototype

```
bool NS::Number::boolValue() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839459"></a>

## NS::Number::integerValue

Source/ThirdParty/MetalCPP/Foundation/NSNumber.hpp, строка 98 · prototype

```
Integer NS::Number::integerValue() const
```

[Разбор связанной реализации](symbols-1840.md#sym-1839515)

<a id="sym-1839460"></a>

## NS::Number::unsignedIntegerValue

Source/ThirdParty/MetalCPP/Foundation/NSNumber.hpp, строка 99 · prototype

```
UInteger NS::Number::unsignedIntegerValue() const
```

[Разбор связанной реализации](symbols-1840.md#sym-1839516)

<a id="sym-1839461"></a>

## NS::Number::stringValue

Source/ThirdParty/MetalCPP/Foundation/NSNumber.hpp, строка 100 · prototype

```
class:String * NS::Number::stringValue() const
```

[Разбор связанной реализации](symbols-1840.md#sym-1839517)

<a id="sym-1839462"></a>

## NS::Number::compare

Source/ThirdParty/MetalCPP/Foundation/NSNumber.hpp, строка 102 · prototype

```
ComparisonResult NS::Number::compare(const Number * pOtherNumber) const
```

[Разбор связанной реализации](symbols-1840.md#sym-1839518)

<a id="sym-1839463"></a>

## NS::Number::isEqualToNumber

Source/ThirdParty/MetalCPP/Foundation/NSNumber.hpp, строка 103 · prototype

```
bool NS::Number::isEqualToNumber(const Number * pNumber) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839464"></a>

## NS::Number::descriptionWithLocale

Source/ThirdParty/MetalCPP/Foundation/NSNumber.hpp, строка 105 · prototype

```
class:String * NS::Number::descriptionWithLocale(const Object * pLocale) const
```

[Разбор связанной реализации](symbols-1840.md#sym-1839520)

<a id="sym-1839465"></a>

## NS::Value::value

Source/ThirdParty/MetalCPP/Foundation/NSNumber.hpp, строка 111 · function

```
_NS_INLINE NS::Value * NS::Value::value(const void * pValue,const char * pType)
```

Границы Ctags · строки 111–114

```
113 Возвращает Object::sendMessage<Value*>(_NS_PRIVATE_CLS(NSValue), _NS_PRIVATE_SEL(valueWithBytes_objCType_), pValue, pType)
```

<a id="sym-1839466"></a>

## NS::Value::value

Source/ThirdParty/MetalCPP/Foundation/NSNumber.hpp, строка 118 · function

```
_NS_INLINE NS::Value * NS::Value::value(const void * pPointer)
```

Границы Ctags · строки 118–121

```
120 Возвращает Object::sendMessage<Value*>(_NS_PRIVATE_CLS(NSValue), _NS_PRIVATE_SEL(valueWithPointer_), pPointer)
```

<a id="sym-1839467"></a>

## NS::Value::alloc

Source/ThirdParty/MetalCPP/Foundation/NSNumber.hpp, строка 125 · function

```
_NS_INLINE NS::Value * NS::Value::alloc()
```

Границы Ctags · строки 125–128

```
127 Возвращает NS::Object::alloc<Value>(_NS_PRIVATE_CLS(NSValue))
```

<a id="sym-1839468"></a>

## NS::Value::init

Source/ThirdParty/MetalCPP/Foundation/NSNumber.hpp, строка 132 · function

```
_NS_INLINE NS::Value * NS::Value::init(const void * pValue,const char * pType)
```

Границы Ctags · строки 132–135

```
134 Возвращает Object::sendMessage<Value*>(this, _NS_PRIVATE_SEL(initWithBytes_objCType_), pValue, pType)
```

<a id="sym-1839469"></a>

## NS::Value::init

Source/ThirdParty/MetalCPP/Foundation/NSNumber.hpp, строка 139 · function

```
_NS_INLINE NS::Value * NS::Value::init(const class Coder * pCoder)
```

Границы Ctags · строки 139–142

```
141 Возвращает Object::sendMessage<Value*>(this, _NS_PRIVATE_SEL(initWithCoder_), pCoder)
```

<a id="sym-1839470"></a>

## NS::Value::getValue

Source/ThirdParty/MetalCPP/Foundation/NSNumber.hpp, строка 146 · function

```
_NS_INLINE void NS::Value::getValue(void * pValue,UInteger size) const
```

Границы Ctags · строки 146–149

```
148 Вызывает Object::sendMessage<void>(this, _NS_PRIVATE_SEL(getValue_size_), pValue, size)
```

<a id="sym-1839471"></a>

## NS::Value::objCType

Source/ThirdParty/MetalCPP/Foundation/NSNumber.hpp, строка 153 · function

```
_NS_INLINE const char * NS::Value::objCType() const
```

Границы Ctags · строки 153–156

```
155 Возвращает Object::sendMessage<const char*>(this, _NS_PRIVATE_SEL(objCType))
```

<a id="sym-1839472"></a>

## NS::Value::isEqualToValue

Source/ThirdParty/MetalCPP/Foundation/NSNumber.hpp, строка 160 · function

```
_NS_INLINE bool NS::Value::isEqualToValue(Value * pValue) const
```

Границы Ctags · строки 160–163

```
162 Возвращает Object::sendMessage<bool>(this, _NS_PRIVATE_SEL(isEqualToValue_), pValue)
```

<a id="sym-1839473"></a>

## NS::Value::pointerValue

Source/ThirdParty/MetalCPP/Foundation/NSNumber.hpp, строка 167 · function

```
_NS_INLINE void * NS::Value::pointerValue() const
```

Границы Ctags · строки 167–170

```
169 Возвращает Object::sendMessage<void*>(this, _NS_PRIVATE_SEL(pointerValue))
```

<a id="sym-1839474"></a>

## NS::Number::number

Source/ThirdParty/MetalCPP/Foundation/NSNumber.hpp, строка 174 · function

```
_NS_INLINE NS::Number * NS::Number::number(char value)
```

Границы Ctags · строки 174–177

```
176 Возвращает Object::sendMessage<Number*>(_NS_PRIVATE_CLS(NSNumber), _NS_PRIVATE_SEL(numberWithChar_), value)
```

<a id="sym-1839475"></a>

## NS::Number::number

Source/ThirdParty/MetalCPP/Foundation/NSNumber.hpp, строка 181 · function

```
_NS_INLINE NS::Number * NS::Number::number(unsigned char value)
```

Границы Ctags · строки 181–184

```
183 Возвращает Object::sendMessage<Number*>(_NS_PRIVATE_CLS(NSNumber), _NS_PRIVATE_SEL(numberWithUnsignedChar_), value)
```

<a id="sym-1839476"></a>

## NS::Number::number

Source/ThirdParty/MetalCPP/Foundation/NSNumber.hpp, строка 188 · function

```
_NS_INLINE NS::Number * NS::Number::number(short value)
```

Границы Ctags · строки 188–191

```
190 Возвращает Object::sendMessage<Number*>(_NS_PRIVATE_CLS(NSNumber), _NS_PRIVATE_SEL(numberWithShort_), value)
```

<a id="sym-1839477"></a>

## NS::Number::number

Source/ThirdParty/MetalCPP/Foundation/NSNumber.hpp, строка 195 · function

```
_NS_INLINE NS::Number * NS::Number::number(unsigned short value)
```

Границы Ctags · строки 195–198

```
197 Возвращает Object::sendMessage<Number*>(_NS_PRIVATE_CLS(NSNumber), _NS_PRIVATE_SEL(numberWithUnsignedShort_), value)
```

<a id="sym-1839478"></a>

## NS::Number::number

Source/ThirdParty/MetalCPP/Foundation/NSNumber.hpp, строка 202 · function

```
_NS_INLINE NS::Number * NS::Number::number(int value)
```

Границы Ctags · строки 202–205

```
204 Возвращает Object::sendMessage<Number*>(_NS_PRIVATE_CLS(NSNumber), _NS_PRIVATE_SEL(numberWithInt_), value)
```

<a id="sym-1839479"></a>

## NS::Number::number

Source/ThirdParty/MetalCPP/Foundation/NSNumber.hpp, строка 209 · function

```
_NS_INLINE NS::Number * NS::Number::number(unsigned int value)
```

Границы Ctags · строки 209–212

```
211 Возвращает Object::sendMessage<Number*>(_NS_PRIVATE_CLS(NSNumber), _NS_PRIVATE_SEL(numberWithUnsignedInt_), value)
```

<a id="sym-1839480"></a>

## NS::Number::number

Source/ThirdParty/MetalCPP/Foundation/NSNumber.hpp, строка 216 · function

```
_NS_INLINE NS::Number * NS::Number::number(long value)
```

Границы Ctags · строки 216–219

```
218 Возвращает Object::sendMessage<Number*>(_NS_PRIVATE_CLS(NSNumber), _NS_PRIVATE_SEL(numberWithLong_), value)
```

<a id="sym-1839481"></a>

## NS::Number::number

Source/ThirdParty/MetalCPP/Foundation/NSNumber.hpp, строка 223 · function

```
_NS_INLINE NS::Number * NS::Number::number(unsigned long value)
```

Границы Ctags · строки 223–226

```
225 Возвращает Object::sendMessage<Number*>(_NS_PRIVATE_CLS(NSNumber), _NS_PRIVATE_SEL(numberWithUnsignedLong_), value)
```

<a id="sym-1839482"></a>

## NS::Number::number

Source/ThirdParty/MetalCPP/Foundation/NSNumber.hpp, строка 230 · function

```
_NS_INLINE NS::Number * NS::Number::number(long long value)
```

Границы Ctags · строки 230–233

```
232 Возвращает Object::sendMessage<Number*>(_NS_PRIVATE_CLS(NSNumber), _NS_PRIVATE_SEL(numberWithLongLong_), value)
```

<a id="sym-1839483"></a>

## NS::Number::number

Source/ThirdParty/MetalCPP/Foundation/NSNumber.hpp, строка 237 · function

```
_NS_INLINE NS::Number * NS::Number::number(unsigned long long value)
```

Границы Ctags · строки 237–240

```
239 Возвращает Object::sendMessage<Number*>(_NS_PRIVATE_CLS(NSNumber), _NS_PRIVATE_SEL(numberWithUnsignedLongLong_), value)
```

<a id="sym-1839484"></a>

## NS::Number::number

Source/ThirdParty/MetalCPP/Foundation/NSNumber.hpp, строка 244 · function

```
_NS_INLINE NS::Number * NS::Number::number(float value)
```

Границы Ctags · строки 244–247

```
246 Возвращает Object::sendMessage<Number*>(_NS_PRIVATE_CLS(NSNumber), _NS_PRIVATE_SEL(numberWithFloat_), value)
```

<a id="sym-1839485"></a>

## NS::Number::number

Source/ThirdParty/MetalCPP/Foundation/NSNumber.hpp, строка 251 · function

```
_NS_INLINE NS::Number * NS::Number::number(double value)
```

Границы Ctags · строки 251–254

```
253 Возвращает Object::sendMessage<Number*>(_NS_PRIVATE_CLS(NSNumber), _NS_PRIVATE_SEL(numberWithDouble_), value)
```

<a id="sym-1839486"></a>

## NS::Number::number

Source/ThirdParty/MetalCPP/Foundation/NSNumber.hpp, строка 258 · function

```
_NS_INLINE NS::Number * NS::Number::number(bool value)
```

Границы Ctags · строки 258–261

```
260 Возвращает Object::sendMessage<Number*>(_NS_PRIVATE_CLS(NSNumber), _NS_PRIVATE_SEL(numberWithBool_), value)
```

<a id="sym-1839487"></a>

## NS::Number::alloc

Source/ThirdParty/MetalCPP/Foundation/NSNumber.hpp, строка 265 · function

```
_NS_INLINE NS::Number * NS::Number::alloc()
```

Границы Ctags · строки 265–268

```
267 Возвращает NS::Object::alloc<Number>(_NS_PRIVATE_CLS(NSNumber))
```

<a id="sym-1839488"></a>

## NS::Number::init

Source/ThirdParty/MetalCPP/Foundation/NSNumber.hpp, строка 272 · function

```
_NS_INLINE NS::Number * NS::Number::init(const Coder * pCoder)
```

Границы Ctags · строки 272–275

```
274 Возвращает Object::sendMessage<Number*>(this, _NS_PRIVATE_SEL(initWithCoder_), pCoder)
```

<a id="sym-1839489"></a>

## NS::Number::init

Source/ThirdParty/MetalCPP/Foundation/NSNumber.hpp, строка 279 · function

```
_NS_INLINE NS::Number * NS::Number::init(char value)
```

Границы Ctags · строки 279–282

```
281 Возвращает Object::sendMessage<Number*>(this, _NS_PRIVATE_SEL(initWithChar_), value)
```

<a id="sym-1839490"></a>

## NS::Number::init

Source/ThirdParty/MetalCPP/Foundation/NSNumber.hpp, строка 286 · function

```
_NS_INLINE NS::Number * NS::Number::init(unsigned char value)
```

Границы Ctags · строки 286–289

```
288 Возвращает Object::sendMessage<Number*>(this, _NS_PRIVATE_SEL(initWithUnsignedChar_), value)
```

<a id="sym-1839491"></a>

## NS::Number::init

Source/ThirdParty/MetalCPP/Foundation/NSNumber.hpp, строка 293 · function

```
_NS_INLINE NS::Number * NS::Number::init(short value)
```

Границы Ctags · строки 293–296

```
295 Возвращает Object::sendMessage<Number*>(this, _NS_PRIVATE_SEL(initWithShort_), value)
```

<a id="sym-1839492"></a>

## NS::Number::init

Source/ThirdParty/MetalCPP/Foundation/NSNumber.hpp, строка 300 · function

```
_NS_INLINE NS::Number * NS::Number::init(unsigned short value)
```

Границы Ctags · строки 300–303

```
302 Возвращает Object::sendMessage<Number*>(this, _NS_PRIVATE_SEL(initWithUnsignedShort_), value)
```

<a id="sym-1839493"></a>

## NS::Number::init

Source/ThirdParty/MetalCPP/Foundation/NSNumber.hpp, строка 307 · function

```
_NS_INLINE NS::Number * NS::Number::init(int value)
```

Границы Ctags · строки 307–310

```
309 Возвращает Object::sendMessage<Number*>(this, _NS_PRIVATE_SEL(initWithInt_), value)
```

<a id="sym-1839494"></a>

## NS::Number::init

Source/ThirdParty/MetalCPP/Foundation/NSNumber.hpp, строка 314 · function

```
_NS_INLINE NS::Number * NS::Number::init(unsigned int value)
```

Границы Ctags · строки 314–317

```
316 Возвращает Object::sendMessage<Number*>(this, _NS_PRIVATE_SEL(initWithUnsignedInt_), value)
```

<a id="sym-1839495"></a>

## NS::Number::init

Source/ThirdParty/MetalCPP/Foundation/NSNumber.hpp, строка 321 · function

```
_NS_INLINE NS::Number * NS::Number::init(long value)
```

Границы Ctags · строки 321–324

```
323 Возвращает Object::sendMessage<Number*>(this, _NS_PRIVATE_SEL(initWithLong_), value)
```

<a id="sym-1839496"></a>

## NS::Number::init

Source/ThirdParty/MetalCPP/Foundation/NSNumber.hpp, строка 328 · function

```
_NS_INLINE NS::Number * NS::Number::init(unsigned long value)
```

Границы Ctags · строки 328–331

```
330 Возвращает Object::sendMessage<Number*>(this, _NS_PRIVATE_SEL(initWithUnsignedLong_), value)
```

<a id="sym-1839497"></a>

## NS::Number::init

Source/ThirdParty/MetalCPP/Foundation/NSNumber.hpp, строка 335 · function

```
_NS_INLINE NS::Number * NS::Number::init(long long value)
```

Границы Ctags · строки 335–338

```
337 Возвращает Object::sendMessage<Number*>(this, _NS_PRIVATE_SEL(initWithLongLong_), value)
```

<a id="sym-1839498"></a>

## NS::Number::init

Source/ThirdParty/MetalCPP/Foundation/NSNumber.hpp, строка 342 · function

```
_NS_INLINE NS::Number * NS::Number::init(unsigned long long value)
```

Границы Ctags · строки 342–345

```
344 Возвращает Object::sendMessage<Number*>(this, _NS_PRIVATE_SEL(initWithUnsignedLongLong_), value)
```

<a id="sym-1839499"></a>

## NS::Number::init

Source/ThirdParty/MetalCPP/Foundation/NSNumber.hpp, строка 349 · function

```
_NS_INLINE NS::Number * NS::Number::init(float value)
```

Границы Ctags · строки 349–352

```
351 Возвращает Object::sendMessage<Number*>(this, _NS_PRIVATE_SEL(initWithFloat_), value)
```

<a id="sym-1839500"></a>

## NS::Number::init

Source/ThirdParty/MetalCPP/Foundation/NSNumber.hpp, строка 356 · function

```
_NS_INLINE NS::Number * NS::Number::init(double value)
```

Границы Ctags · строки 356–359

```
358 Возвращает Object::sendMessage<Number*>(this, _NS_PRIVATE_SEL(initWithDouble_), value)
```

<a id="sym-1839501"></a>

## NS::Number::init

Source/ThirdParty/MetalCPP/Foundation/NSNumber.hpp, строка 363 · function

```
_NS_INLINE NS::Number * NS::Number::init(bool value)
```

Границы Ctags · строки 363–366

```
365 Возвращает Object::sendMessage<Number*>(this, _NS_PRIVATE_SEL(initWithBool_), value)
```

<a id="sym-1839502"></a>

## NS::Number::charValue

Source/ThirdParty/MetalCPP/Foundation/NSNumber.hpp, строка 370 · function

```
_NS_INLINE char NS::Number::charValue() const
```

Границы Ctags · строки 370–373

```
372 Возвращает Object::sendMessage<char>(this, _NS_PRIVATE_SEL(charValue))
```

<a id="sym-1839503"></a>

## NS::Number::unsignedCharValue

Source/ThirdParty/MetalCPP/Foundation/NSNumber.hpp, строка 377 · function

```
_NS_INLINE unsigned char NS::Number::unsignedCharValue() const
```

Границы Ctags · строки 377–380

```
379 Возвращает Object::sendMessage<unsigned char>(this, _NS_PRIVATE_SEL(unsignedCharValue))
```

<a id="sym-1839504"></a>

## NS::Number::shortValue

Source/ThirdParty/MetalCPP/Foundation/NSNumber.hpp, строка 384 · function

```
_NS_INLINE short NS::Number::shortValue() const
```

Границы Ctags · строки 384–387

```
386 Возвращает Object::sendMessage<short>(this, _NS_PRIVATE_SEL(shortValue))
```

<a id="sym-1839505"></a>

## NS::Number::unsignedShortValue

Source/ThirdParty/MetalCPP/Foundation/NSNumber.hpp, строка 391 · function

```
_NS_INLINE unsigned short NS::Number::unsignedShortValue() const
```

Границы Ctags · строки 391–394

```
393 Возвращает Object::sendMessage<unsigned short>(this, _NS_PRIVATE_SEL(unsignedShortValue))
```

<a id="sym-1839506"></a>

## NS::Number::intValue

Source/ThirdParty/MetalCPP/Foundation/NSNumber.hpp, строка 398 · function

```
_NS_INLINE int NS::Number::intValue() const
```

Границы Ctags · строки 398–401

```
400 Возвращает Object::sendMessage<int>(this, _NS_PRIVATE_SEL(intValue))
```

<a id="sym-1839507"></a>

## NS::Number::unsignedIntValue

Source/ThirdParty/MetalCPP/Foundation/NSNumber.hpp, строка 405 · function

```
_NS_INLINE unsigned int NS::Number::unsignedIntValue() const
```

Границы Ctags · строки 405–408

```
407 Возвращает Object::sendMessage<unsigned int>(this, _NS_PRIVATE_SEL(unsignedIntValue))
```

<a id="sym-1839508"></a>

## NS::Number::longValue

Source/ThirdParty/MetalCPP/Foundation/NSNumber.hpp, строка 412 · function

```
_NS_INLINE long NS::Number::longValue() const
```

Границы Ctags · строки 412–415

```
414 Возвращает Object::sendMessage<long>(this, _NS_PRIVATE_SEL(longValue))
```

<a id="sym-1839509"></a>

## NS::Number::unsignedLongValue

Source/ThirdParty/MetalCPP/Foundation/NSNumber.hpp, строка 419 · function

```
_NS_INLINE unsigned long NS::Number::unsignedLongValue() const
```

Границы Ctags · строки 419–422

```
421 Возвращает Object::sendMessage<unsigned long>(this, _NS_PRIVATE_SEL(unsignedLongValue))
```

<a id="sym-1839510"></a>

## NS::Number::longLongValue

Source/ThirdParty/MetalCPP/Foundation/NSNumber.hpp, строка 426 · function

```
_NS_INLINE long long NS::Number::longLongValue() const
```

Границы Ctags · строки 426–429

```
428 Возвращает Object::sendMessage<long long>(this, _NS_PRIVATE_SEL(longLongValue))
```

<a id="sym-1839511"></a>

## NS::Number::unsignedLongLongValue

Source/ThirdParty/MetalCPP/Foundation/NSNumber.hpp, строка 433 · function

```
_NS_INLINE unsigned long long NS::Number::unsignedLongLongValue() const
```

Границы Ctags · строки 433–436

```
435 Возвращает Object::sendMessage<unsigned long long>(this, _NS_PRIVATE_SEL(unsignedLongLongValue))
```

<a id="sym-1839512"></a>

## NS::Number::floatValue

Source/ThirdParty/MetalCPP/Foundation/NSNumber.hpp, строка 440 · function

```
_NS_INLINE float NS::Number::floatValue() const
```

Границы Ctags · строки 440–443

```
442 Возвращает Object::sendMessage<float>(this, _NS_PRIVATE_SEL(floatValue))
```

<a id="sym-1839513"></a>

## NS::Number::doubleValue

Source/ThirdParty/MetalCPP/Foundation/NSNumber.hpp, строка 447 · function

```
_NS_INLINE double NS::Number::doubleValue() const
```

Границы Ctags · строки 447–450

```
449 Возвращает Object::sendMessage<double>(this, _NS_PRIVATE_SEL(doubleValue))
```

<a id="sym-1839514"></a>

## NS::Number::boolValue

Source/ThirdParty/MetalCPP/Foundation/NSNumber.hpp, строка 454 · function

```
_NS_INLINE bool NS::Number::boolValue() const
```

Границы Ctags · строки 454–457

```
456 Возвращает Object::sendMessage<bool>(this, _NS_PRIVATE_SEL(boolValue))
```

<a id="sym-1839515"></a>

## NS::Number::integerValue

Source/ThirdParty/MetalCPP/Foundation/NSNumber.hpp, строка 461 · function

```
_NS_INLINE NS::Integer NS::Number::integerValue() const
```

Границы Ctags · строки 461–464

```
463 Возвращает Object::sendMessage<Integer>(this, _NS_PRIVATE_SEL(integerValue))
```

<a id="sym-1839516"></a>

## NS::Number::unsignedIntegerValue

Source/ThirdParty/MetalCPP/Foundation/NSNumber.hpp, строка 468 · function

```
_NS_INLINE NS::UInteger NS::Number::unsignedIntegerValue() const
```

Границы Ctags · строки 468–471

```
470 Возвращает Object::sendMessage<UInteger>(this, _NS_PRIVATE_SEL(unsignedIntegerValue))
```

<a id="sym-1839517"></a>

## NS::Number::stringValue

Source/ThirdParty/MetalCPP/Foundation/NSNumber.hpp, строка 475 · function

```
_NS_INLINE NS::String * NS::Number::stringValue() const
```

Границы Ctags · строки 475–478

```
477 Возвращает Object::sendMessage<String*>(this, _NS_PRIVATE_SEL(stringValue))
```

<a id="sym-1839518"></a>

## NS::Number::compare

Source/ThirdParty/MetalCPP/Foundation/NSNumber.hpp, строка 482 · function

```
_NS_INLINE NS::ComparisonResult NS::Number::compare(const Number * pOtherNumber) const
```

Границы Ctags · строки 482–485

```
484 Возвращает Object::sendMessage<ComparisonResult>(this, _NS_PRIVATE_SEL(compare_), pOtherNumber)
```

<a id="sym-1839519"></a>

## NS::Number::isEqualToNumber

Source/ThirdParty/MetalCPP/Foundation/NSNumber.hpp, строка 489 · function

```
_NS_INLINE bool NS::Number::isEqualToNumber(const Number * pNumber) const
```

Границы Ctags · строки 489–492

```
491 Возвращает Object::sendMessage<bool>(this, _NS_PRIVATE_SEL(isEqualToNumber_), pNumber)
```

<a id="sym-1839520"></a>

## NS::Number::descriptionWithLocale

Source/ThirdParty/MetalCPP/Foundation/NSNumber.hpp, строка 496 · function

```
_NS_INLINE NS::String * NS::Number::descriptionWithLocale(const Object * pLocale) const
```

Границы Ctags · строки 496–499

```
498 Возвращает Object::sendMessage<String*>(this, _NS_PRIVATE_SEL(descriptionWithLocale_), pLocale)
```

<a id="sym-1839521"></a>

## NS::_NS_ENUM

Source/ThirdParty/MetalCPP/Foundation/NSObjCRuntime.hpp, строка 33 · function

```
NS::_NS_ENUM(Integer,ComparisonResult)
```

AST с фрагментами · строки 33–37

```
34 Операция — OrderedAscending = -1L, OrderedSame, OrderedDescending
```

<a id="sym-1839522"></a>

## NS::Referencing::retain

Source/ThirdParty/MetalCPP/Foundation/NSObject.hpp, строка 42 · prototype

```
_Class * NS::Referencing::retain()
```

Реализация для этой записи пока не установлена.

<a id="sym-1839523"></a>

## NS::Referencing::release

Source/ThirdParty/MetalCPP/Foundation/NSObject.hpp, строка 43 · prototype

```
void NS::Referencing::release()
```

Реализация для этой записи пока не установлена.

<a id="sym-1839524"></a>

## NS::Referencing::autorelease

Source/ThirdParty/MetalCPP/Foundation/NSObject.hpp, строка 45 · prototype

```
_Class * NS::Referencing::autorelease()
```

Реализация для этой записи пока не установлена.

<a id="sym-1839525"></a>

## NS::Referencing::retainCount

Source/ThirdParty/MetalCPP/Foundation/NSObject.hpp, строка 47 · prototype

```
UInteger NS::Referencing::retainCount() const
```

[Разбор связанной реализации](symbols-1840.md#sym-1839547)

<a id="sym-1839526"></a>

## NS::Copying::copy

Source/ThirdParty/MetalCPP/Foundation/NSObject.hpp, строка 54 · prototype

```
_Class * NS::Copying::copy() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839527"></a>

## NS::Object::hash

Source/ThirdParty/MetalCPP/Foundation/NSObject.hpp, строка 65 · prototype

```
UInteger NS::Object::hash() const
```

[Разбор связанной реализации](symbols-1840.md#sym-1839559)

<a id="sym-1839528"></a>

## NS::Object::isEqual

Source/ThirdParty/MetalCPP/Foundation/NSObject.hpp, строка 66 · prototype

```
bool NS::Object::isEqual(const Object * pObject) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839529"></a>

## NS::Object::description

Source/ThirdParty/MetalCPP/Foundation/NSObject.hpp, строка 68 · prototype

```
class:String * NS::Object::description() const
```

[Разбор связанной реализации](symbols-1840.md#sym-1839561)

<a id="sym-1839530"></a>

## NS::Object::debugDescription

Source/ThirdParty/MetalCPP/Foundation/NSObject.hpp, строка 69 · prototype

```
class:String * NS::Object::debugDescription() const
```

[Разбор связанной реализации](symbols-1840.md#sym-1839562)

<a id="sym-1839531"></a>

## NS::Object::alloc

Source/ThirdParty/MetalCPP/Foundation/NSObject.hpp, строка 75 · prototype

```
_Class * NS::Object::alloc(const char * pClassName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839532"></a>

## NS::Object::alloc

Source/ThirdParty/MetalCPP/Foundation/NSObject.hpp, строка 77 · prototype

```
_Class * NS::Object::alloc(const void * pClass)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839533"></a>

## NS::Object::init

Source/ThirdParty/MetalCPP/Foundation/NSObject.hpp, строка 79 · prototype

```
_Class * NS::Object::init()
```

Реализация для этой записи пока не установлена.

<a id="sym-1839534"></a>

## NS::Object::bridgingCast

Source/ThirdParty/MetalCPP/Foundation/NSObject.hpp, строка 82 · prototype

```
_Dst NS::Object::bridgingCast(const void * pObj)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839535"></a>

## NS::Object::methodSignatureForSelector

Source/ThirdParty/MetalCPP/Foundation/NSObject.hpp, строка 83 · prototype

```
class:MethodSignature * NS::Object::methodSignatureForSelector(const void * pObj,SEL selector)
```

[Разбор связанной реализации](symbols-1840.md#sym-1839553)

<a id="sym-1839536"></a>

## NS::Object::respondsToSelector

Source/ThirdParty/MetalCPP/Foundation/NSObject.hpp, строка 84 · prototype

```
bool NS::Object::respondsToSelector(const void * pObj,SEL selector)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839537"></a>

## NS::Object::doesRequireMsgSendStret

Source/ThirdParty/MetalCPP/Foundation/NSObject.hpp, строка 86 · prototype

```
bool NS::Object::doesRequireMsgSendStret()
```

Реализация для этой записи пока не установлена.

<a id="sym-1839538"></a>

## NS::Object::sendMessage

Source/ThirdParty/MetalCPP/Foundation/NSObject.hpp, строка 88 · prototype

```
_Ret NS::Object::sendMessage(const void * pObj,SEL selector,_Args...args)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839539"></a>

## NS::Object::sendMessageSafe

Source/ThirdParty/MetalCPP/Foundation/NSObject.hpp, строка 90 · prototype

```
_Ret NS::Object::sendMessageSafe(const void * pObj,SEL selector,_Args...args)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839540"></a>

## NS::Object::Object

Source/ThirdParty/MetalCPP/Foundation/NSObject.hpp, строка 93 · prototype

```
NS::Object::Object()
```

Явное объявление · строки 93–93

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1839541"></a>

## NS::Object::Object

Source/ThirdParty/MetalCPP/Foundation/NSObject.hpp, строка 94 · prototype

```
NS::Object::Object(const Object &)
```

Явное объявление · строки 94–94

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1839542"></a>

## NS::Object::~Object

Source/ThirdParty/MetalCPP/Foundation/NSObject.hpp, строка 95 · prototype

```
NS::Object::~Object()
```

Явное объявление · строки 95–95

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1839543"></a>

## NS::Object::operator =

Source/ThirdParty/MetalCPP/Foundation/NSObject.hpp, строка 97 · prototype

```
Object & NS::Object::operator =(const Object &)
```

Явное объявление · строки 97–97

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1839544"></a>

## NS::Referencing::retain

Source/ThirdParty/MetalCPP/Foundation/NSObject.hpp, строка 104 · function

```
_NS_INLINE _Class * NS::Referencing::retain()
```

Границы Ctags · строки 104–107

```
106 Возвращает Object::sendMessage<_Class*>(this, _NS_PRIVATE_SEL(retain))
```

<a id="sym-1839545"></a>

## NS::Referencing::release

Source/ThirdParty/MetalCPP/Foundation/NSObject.hpp, строка 112 · function

```
_NS_INLINE void NS::Referencing::release()
```

Границы Ctags · строки 112–115

```
114 Вызывает Object::sendMessage<void>(this, _NS_PRIVATE_SEL(release))
```

<a id="sym-1839546"></a>

## NS::Referencing::autorelease

Source/ThirdParty/MetalCPP/Foundation/NSObject.hpp, строка 120 · function

```
_NS_INLINE _Class * NS::Referencing::autorelease()
```

Границы Ctags · строки 120–123

```
122 Возвращает Object::sendMessage<_Class*>(this, _NS_PRIVATE_SEL(autorelease))
```

<a id="sym-1839547"></a>

## NS::Referencing::retainCount

Source/ThirdParty/MetalCPP/Foundation/NSObject.hpp, строка 128 · function

```
_NS_INLINE NS::UInteger NS::Referencing::retainCount() const
```

Границы Ctags · строки 128–131

```
130 Возвращает Object::sendMessage<UInteger>(this, _NS_PRIVATE_SEL(retainCount))
```

<a id="sym-1839548"></a>

## NS::Copying::copy

Source/ThirdParty/MetalCPP/Foundation/NSObject.hpp, строка 136 · function

```
_NS_INLINE _Class * NS::Copying::copy() const
```

Границы Ctags · строки 136–139

```
138 Возвращает Object::sendMessage<_Class*>(this, _NS_PRIVATE_SEL(copy))
```

<a id="sym-1839549"></a>

## NS::Object::bridgingCast

Source/ThirdParty/MetalCPP/Foundation/NSObject.hpp, строка 144 · function

```
_NS_INLINE _Dst NS::Object::bridgingCast(const void * pObj)
```

Границы Ctags с фрагментами · строки 144–151

```
146 Ветка препроцессора — #ifdef __OBJC__
147   Возвращает (__bridge _Dst)pObj
148   Ветка препроцессора — #else
149     Возвращает (_Dst)pObj
```

<a id="sym-1839550"></a>

## NS::Object::doesRequireMsgSendStret

Source/ThirdParty/MetalCPP/Foundation/NSObject.hpp, строка 156 · function

```
_NS_INLINE bool NS::Object::doesRequireMsgSendStret()
```

Границы Ctags · строки 156–171

```
158 Ветка препроцессора — #if (defined(__i386__) || defined(__x86_64__))
159   Объявляет — constexpr size_t kStructLimit = (sizeof(std::uintptr_t) << 1);
161   Возвращает sizeof(_Type) > kStructLimit
162   Ветка препроцессора — #elif defined(__arm64__)
163     Возвращает false
164     Ветка препроцессора — #elif defined(__arm__)
165       Объявляет — constexpr size_t kStructLimit = sizeof(std::uintptr_t);
167       Возвращает std::is_class_v<_Type> && (sizeof(_Type) > kStructLimit)
168       Ветка препроцессора — #else
169         Операция — #error "Unsupported architecture!"
```

<a id="sym-1839551"></a>

## NS::Object::doesRequireMsgSendStret

Source/ThirdParty/MetalCPP/Foundation/NSObject.hpp, строка 176 · function

```
_NS_INLINE bool NS::Object::doesRequireMsgSendStret()
```

Каждый обычный вызов этой реализации возвращает false.

Границы Ctags · строки 176–179

```
178 Возвращает false
```

<a id="sym-1839552"></a>

## NS::Object::sendMessage

Source/ThirdParty/MetalCPP/Foundation/NSObject.hpp, строка 184 · function

```
_NS_INLINE _Ret NS::Object::sendMessage(const void * pObj,SEL selector,_Args...args)
```

Границы Ctags с фрагментами · строки 184–218

```
186 Ветка препроцессора — #if (defined(__i386__) || defined(__x86_64__))
187   Если (std::is_floating_point<_Ret>())
189     Операция — using SendMessageProcFpret = _Ret (*)(const void*, SEL, _Args...);
191     Объявляет — const SendMessageProcFpret pProc = reinterpret_cast<SendMessageProcFpret>(&objc_msgSend_fpret);
193     Возвращает (*pProc)(pObj, selector, args...)
195   Фрагмент с неоднозначным синтаксисом — else
197 Ветка препроцессора — #if !defined(__arm64__)
198   Если (doesRequireMsgSendStret<_Ret>())
200     Операция — using SendMessageProcStret = void (*)(_Ret*, const void*, SEL, _Args...);
202     Объявляет — const SendMessageProcStret pProc = reinterpret_cast<SendMessageProcStret>(&objc_msgSend_stret);
203     Объявляет — _Ret ret;
205     Вызывает (*pProc)(&ret, pObj, selector, args...)
207     Возвращает ret
209   Фрагмент с неоднозначным синтаксисом — else
212 Операция — using SendMessageProc = _Ret (*)(const void*, SEL, _Args...);
214 Объявляет — const SendMessageProc pProc = reinterpret_cast<SendMessageProc>(&objc_msgSend);
216 Возвращает (*pProc)(pObj, selector, args...)
```

<a id="sym-1839553"></a>

## NS::Object::methodSignatureForSelector

Source/ThirdParty/MetalCPP/Foundation/NSObject.hpp, строка 222 · function

```
_NS_INLINE NS::MethodSignature * NS::Object::methodSignatureForSelector(const void * pObj,SEL selector)
```

Границы Ctags · строки 222–225

```
224 Возвращает sendMessage<MethodSignature*>(pObj, _NS_PRIVATE_SEL(methodSignatureForSelector_), selector)
```

<a id="sym-1839554"></a>

## NS::Object::respondsToSelector

Source/ThirdParty/MetalCPP/Foundation/NSObject.hpp, строка 229 · function

```
_NS_INLINE bool NS::Object::respondsToSelector(const void * pObj,SEL selector)
```

Границы Ctags · строки 229–232

```
231 Возвращает sendMessage<bool>(pObj, _NS_PRIVATE_SEL(respondsToSelector_), selector)
```

<a id="sym-1839555"></a>

## NS::Object::sendMessageSafe

Source/ThirdParty/MetalCPP/Foundation/NSObject.hpp, строка 237 · function

```
_NS_INLINE _Ret NS::Object::sendMessageSafe(const void * pObj,SEL selector,_Args...args)
```

Границы Ctags · строки 237–248

```
239 Если ((respondsToSelector(pObj, selector)) || (nullptr != methodSignatureForSelector(pObj, selector)))
241   Возвращает sendMessage<_Ret>(pObj, selector, args...)
244 Если (!std::is_void<_Ret>::value)
246   Возвращает _Ret(0)
```

<a id="sym-1839556"></a>

## NS::Object::alloc

Source/ThirdParty/MetalCPP/Foundation/NSObject.hpp, строка 253 · function

```
_NS_INLINE _Class * NS::Object::alloc(const char * pClassName)
```

Границы Ctags · строки 253–256

```
255 Возвращает sendMessage<_Class*>(objc_lookUpClass(pClassName), _NS_PRIVATE_SEL(alloc))
```

<a id="sym-1839557"></a>

## NS::Object::alloc

Source/ThirdParty/MetalCPP/Foundation/NSObject.hpp, строка 261 · function

```
_NS_INLINE _Class * NS::Object::alloc(const void * pClass)
```

Границы Ctags · строки 261–264

```
263 Возвращает sendMessage<_Class*>(pClass, _NS_PRIVATE_SEL(alloc))
```

<a id="sym-1839558"></a>

## NS::Object::init

Source/ThirdParty/MetalCPP/Foundation/NSObject.hpp, строка 269 · function

```
_NS_INLINE _Class * NS::Object::init()
```

Границы Ctags · строки 269–272

```
271 Возвращает sendMessage<_Class*>(this, _NS_PRIVATE_SEL(init))
```

<a id="sym-1839559"></a>

## NS::Object::hash

Source/ThirdParty/MetalCPP/Foundation/NSObject.hpp, строка 276 · function

```
_NS_INLINE NS::UInteger NS::Object::hash() const
```

Границы Ctags · строки 276–279

```
278 Возвращает sendMessage<UInteger>(this, _NS_PRIVATE_SEL(hash))
```

<a id="sym-1839560"></a>

## NS::Object::isEqual

Source/ThirdParty/MetalCPP/Foundation/NSObject.hpp, строка 283 · function

```
_NS_INLINE bool NS::Object::isEqual(const Object * pObject) const
```

Границы Ctags · строки 283–286

```
285 Возвращает sendMessage<bool>(this, _NS_PRIVATE_SEL(isEqual_), pObject)
```

<a id="sym-1839561"></a>

## NS::Object::description

Source/ThirdParty/MetalCPP/Foundation/NSObject.hpp, строка 290 · function

```
_NS_INLINE NS::String * NS::Object::description() const
```

Границы Ctags · строки 290–293

```
292 Возвращает sendMessage<String*>(this, _NS_PRIVATE_SEL(description))
```

<a id="sym-1839562"></a>

## NS::Object::debugDescription

Source/ThirdParty/MetalCPP/Foundation/NSObject.hpp, строка 297 · function

```
_NS_INLINE NS::String * NS::Object::debugDescription() const
```

Границы Ctags · строки 297–300

```
299 Возвращает sendMessageSafe<String*>(this, _NS_PRIVATE_SEL(debugDescription))
```

<a id="sym-1839563"></a>

## NS::Private::LoadSymbol

Source/ThirdParty/MetalCPP/Foundation/NSPrivate.hpp, строка 41 · function

```
_Type const NS::Private::LoadSymbol(const char * pSymbol)
```

AST · строки 41–46

```
43 Объявляет — const _Type* pAddress = static_cast<_Type*>(dlsym(RTLD_DEFAULT, pSymbol));
45 Возвращает pAddress ? *pAddress : _Type()
```

<a id="sym-1839564"></a>

## NS::Private::Class::_NS_PRIVATE_DEF_CLS

Source/ThirdParty/MetalCPP/Foundation/NSPrivate.hpp, строка 102 · prototype

```
NS::Private::Class::_NS_PRIVATE_DEF_CLS(NSArray)
```

[Одноимённые определения макроса](macros.md#macro-2078)

<a id="sym-1839565"></a>

## NS::Private::Class::_NS_PRIVATE_DEF_CLS

Source/ThirdParty/MetalCPP/Foundation/NSPrivate.hpp, строка 103 · prototype

```
NS::Private::Class::_NS_PRIVATE_DEF_CLS(NSAutoreleasePool)
```

[Одноимённые определения макроса](macros.md#macro-2078)

<a id="sym-1839566"></a>

## NS::Private::Class::_NS_PRIVATE_DEF_CLS

Source/ThirdParty/MetalCPP/Foundation/NSPrivate.hpp, строка 104 · prototype

```
NS::Private::Class::_NS_PRIVATE_DEF_CLS(NSBundle)
```

[Одноимённые определения макроса](macros.md#macro-2078)

<a id="sym-1839567"></a>

## NS::Private::Class::_NS_PRIVATE_DEF_CLS

Source/ThirdParty/MetalCPP/Foundation/NSPrivate.hpp, строка 105 · prototype

```
NS::Private::Class::_NS_PRIVATE_DEF_CLS(NSCondition)
```

[Одноимённые определения макроса](macros.md#macro-2078)

<a id="sym-1839568"></a>

## NS::Private::Class::_NS_PRIVATE_DEF_CLS

Source/ThirdParty/MetalCPP/Foundation/NSPrivate.hpp, строка 106 · prototype

```
NS::Private::Class::_NS_PRIVATE_DEF_CLS(NSDate)
```

[Одноимённые определения макроса](macros.md#macro-2078)

<a id="sym-1839569"></a>

## NS::Private::Class::_NS_PRIVATE_DEF_CLS

Source/ThirdParty/MetalCPP/Foundation/NSPrivate.hpp, строка 107 · prototype

```
NS::Private::Class::_NS_PRIVATE_DEF_CLS(NSDictionary)
```

[Одноимённые определения макроса](macros.md#macro-2078)

<a id="sym-1839570"></a>

## NS::Private::Class::_NS_PRIVATE_DEF_CLS

Source/ThirdParty/MetalCPP/Foundation/NSPrivate.hpp, строка 108 · prototype

```
NS::Private::Class::_NS_PRIVATE_DEF_CLS(NSError)
```

[Одноимённые определения макроса](macros.md#macro-2078)

<a id="sym-1839571"></a>

## NS::Private::Class::_NS_PRIVATE_DEF_CLS

Source/ThirdParty/MetalCPP/Foundation/NSPrivate.hpp, строка 109 · prototype

```
NS::Private::Class::_NS_PRIVATE_DEF_CLS(NSNotificationCenter)
```

[Одноимённые определения макроса](macros.md#macro-2078)

<a id="sym-1839572"></a>

## NS::Private::Class::_NS_PRIVATE_DEF_CLS

Source/ThirdParty/MetalCPP/Foundation/NSPrivate.hpp, строка 110 · prototype

```
NS::Private::Class::_NS_PRIVATE_DEF_CLS(NSNumber)
```

[Одноимённые определения макроса](macros.md#macro-2078)

<a id="sym-1839573"></a>

## NS::Private::Class::_NS_PRIVATE_DEF_CLS

Source/ThirdParty/MetalCPP/Foundation/NSPrivate.hpp, строка 111 · prototype

```
NS::Private::Class::_NS_PRIVATE_DEF_CLS(NSObject)
```

[Одноимённые определения макроса](macros.md#macro-2078)

<a id="sym-1839574"></a>

## NS::Private::Class::_NS_PRIVATE_DEF_CLS

Source/ThirdParty/MetalCPP/Foundation/NSPrivate.hpp, строка 112 · prototype

```
NS::Private::Class::_NS_PRIVATE_DEF_CLS(NSProcessInfo)
```

[Одноимённые определения макроса](macros.md#macro-2078)

<a id="sym-1839575"></a>

## NS::Private::Class::_NS_PRIVATE_DEF_CLS

Source/ThirdParty/MetalCPP/Foundation/NSPrivate.hpp, строка 113 · prototype

```
NS::Private::Class::_NS_PRIVATE_DEF_CLS(NSSet)
```

[Одноимённые определения макроса](macros.md#macro-2078)

<a id="sym-1839576"></a>

## NS::Private::Class::_NS_PRIVATE_DEF_CLS

Source/ThirdParty/MetalCPP/Foundation/NSPrivate.hpp, строка 114 · prototype

```
NS::Private::Class::_NS_PRIVATE_DEF_CLS(NSString)
```

[Одноимённые определения макроса](macros.md#macro-2078)

<a id="sym-1839577"></a>

## NS::Private::Class::_NS_PRIVATE_DEF_CLS

Source/ThirdParty/MetalCPP/Foundation/NSPrivate.hpp, строка 115 · prototype

```
NS::Private::Class::_NS_PRIVATE_DEF_CLS(NSURL)
```

[Одноимённые определения макроса](macros.md#macro-2078)

<a id="sym-1839578"></a>

## NS::Private::Class::_NS_PRIVATE_DEF_CLS

Source/ThirdParty/MetalCPP/Foundation/NSPrivate.hpp, строка 116 · prototype

```
NS::Private::Class::_NS_PRIVATE_DEF_CLS(NSValue)
```

[Одноимённые определения макроса](macros.md#macro-2078)

<a id="sym-1839579"></a>

## NS::_NS_CONST

Source/ThirdParty/MetalCPP/Foundation/NSProcessInfo.hpp, строка 37 · prototype

```
NS::_NS_CONST(NotificationName,ProcessInfoThermalStateDidChangeNotification)
```

[Одноимённые определения макроса](macros.md#macro-2077)

<a id="sym-1839580"></a>

## NS::_NS_CONST

Source/ThirdParty/MetalCPP/Foundation/NSProcessInfo.hpp, строка 38 · prototype

```
NS::_NS_CONST(NotificationName,ProcessInfoPowerStateDidChangeNotification)
```

[Одноимённые определения макроса](macros.md#macro-2077)

<a id="sym-1839581"></a>

## NS::_NS_CONST

Source/ThirdParty/MetalCPP/Foundation/NSProcessInfo.hpp, строка 39 · prototype

```
NS::_NS_CONST(NotificationName,ProcessInfoPerformanceProfileDidChangeNotification)
```

[Одноимённые определения макроса](macros.md#macro-2077)

<a id="sym-1839582"></a>

## NS::_NS_ENUM

Source/ThirdParty/MetalCPP/Foundation/NSProcessInfo.hpp, строка 41 · function

```
NS::_NS_ENUM(NS::Integer,ProcessInfoThermalState)
```

AST с фрагментами · строки 41–46

```
42 Операция — ProcessInfoThermalStateNominal = 0, ProcessInfoThermalStateFair = 1, ProcessInfoThermalStateSerious = 2, ProcessInfoThermalStateCritical = 3
```

<a id="sym-1839583"></a>

## NS::_NS_OPTIONS

Source/ThirdParty/MetalCPP/Foundation/NSProcessInfo.hpp, строка 48 · function

```
NS::_NS_OPTIONS(std::uint64_t,ActivityOptions)
```

AST с фрагментами · строки 48–57

```
49 Операция — ActivityIdleDisplaySleepDisabled = (1ULL << 40), ActivityIdleSystemSleepDisabled = (1ULL << 20), ActivitySuddenTerminationDisabled = (1ULL << 14), ActivityAutomaticTerminationDisabled = (1ULL << 15), ActivityUserInitiated = (0x00FFFFFFULL | ActivityIdleSystemSleepDisabled), ActivityUserInitiatedAllowingIdleSystemSleep = (ActivityUserInitiated & ~ActivityIdleSystemSleepDisabled), ActivityBackground = 0x000000FFULL, ActivityLatencyCritical = 0xFF00000000ULL
```

<a id="sym-1839584"></a>

## NS::_NS_CONST

Source/ThirdParty/MetalCPP/Foundation/NSProcessInfo.hpp, строка 60 · prototype

```
NS::_NS_CONST(DeviceCertification,DeviceCertificationiPhonePerformanceGaming)
```

[Одноимённые определения макроса](macros.md#macro-2077)

<a id="sym-1839585"></a>

## NS::_NS_CONST

Source/ThirdParty/MetalCPP/Foundation/NSProcessInfo.hpp, строка 63 · prototype

```
NS::_NS_CONST(ProcessPerformanceProfile,ProcessPerformanceProfileDefault)
```

[Одноимённые определения макроса](macros.md#macro-2077)

<a id="sym-1839586"></a>

## NS::_NS_CONST

Source/ThirdParty/MetalCPP/Foundation/NSProcessInfo.hpp, строка 64 · prototype

```
NS::_NS_CONST(ProcessPerformanceProfile,ProcessPerformanceProfileSustained)
```

[Одноимённые определения макроса](macros.md#macro-2077)

<a id="sym-1839587"></a>

## NS::ProcessInfo::processInfo

Source/ThirdParty/MetalCPP/Foundation/NSProcessInfo.hpp, строка 69 · prototype

```
ProcessInfo * NS::ProcessInfo::processInfo()
```

[Разбор связанной реализации](symbols-1840.md#sym-1839627)

<a id="sym-1839588"></a>

## NS::ProcessInfo::arguments

Source/ThirdParty/MetalCPP/Foundation/NSProcessInfo.hpp, строка 71 · prototype

```
class:Array * NS::ProcessInfo::arguments() const
```

[Разбор связанной реализации](symbols-1840.md#sym-1839628)

<a id="sym-1839589"></a>

## NS::ProcessInfo::environment

Source/ThirdParty/MetalCPP/Foundation/NSProcessInfo.hpp, строка 72 · prototype

```
class:Dictionary * NS::ProcessInfo::environment() const
```

[Разбор связанной реализации](symbols-1840.md#sym-1839629)

<a id="sym-1839590"></a>

## NS::ProcessInfo::hostName

Source/ThirdParty/MetalCPP/Foundation/NSProcessInfo.hpp, строка 73 · prototype

```
class:String * NS::ProcessInfo::hostName() const
```

[Разбор связанной реализации](symbols-1840.md#sym-1839630)

<a id="sym-1839591"></a>

## NS::ProcessInfo::processName

Source/ThirdParty/MetalCPP/Foundation/NSProcessInfo.hpp, строка 74 · prototype

```
class:String * NS::ProcessInfo::processName() const
```

[Разбор связанной реализации](symbols-1840.md#sym-1839631)

<a id="sym-1839592"></a>

## NS::ProcessInfo::setProcessName

Source/ThirdParty/MetalCPP/Foundation/NSProcessInfo.hpp, строка 75 · prototype

```
void NS::ProcessInfo::setProcessName(const String * pString)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839593"></a>

## NS::ProcessInfo::processIdentifier

Source/ThirdParty/MetalCPP/Foundation/NSProcessInfo.hpp, строка 76 · prototype

```
int NS::ProcessInfo::processIdentifier() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839594"></a>

## NS::ProcessInfo::globallyUniqueString

Source/ThirdParty/MetalCPP/Foundation/NSProcessInfo.hpp, строка 77 · prototype

```
class:String * NS::ProcessInfo::globallyUniqueString() const
```

[Разбор связанной реализации](symbols-1840.md#sym-1839634)

<a id="sym-1839595"></a>

## NS::ProcessInfo::userName

Source/ThirdParty/MetalCPP/Foundation/NSProcessInfo.hpp, строка 79 · prototype

```
class:String * NS::ProcessInfo::userName() const
```

[Разбор связанной реализации](symbols-1840.md#sym-1839635)

<a id="sym-1839596"></a>

## NS::ProcessInfo::fullUserName

Source/ThirdParty/MetalCPP/Foundation/NSProcessInfo.hpp, строка 80 · prototype

```
class:String * NS::ProcessInfo::fullUserName() const
```

[Разбор связанной реализации](symbols-1840.md#sym-1839636)

<a id="sym-1839597"></a>

## NS::ProcessInfo::operatingSystem

Source/ThirdParty/MetalCPP/Foundation/NSProcessInfo.hpp, строка 82 · prototype

```
UInteger NS::ProcessInfo::operatingSystem() const
```

[Разбор связанной реализации](symbols-1840.md#sym-1839637)

<a id="sym-1839598"></a>

## NS::ProcessInfo::operatingSystemVersion

Source/ThirdParty/MetalCPP/Foundation/NSProcessInfo.hpp, строка 83 · prototype

```
OperatingSystemVersion NS::ProcessInfo::operatingSystemVersion() const
```

[Разбор связанной реализации](symbols-1840.md#sym-1839638)

<a id="sym-1839599"></a>

## NS::ProcessInfo::operatingSystemVersionString

Source/ThirdParty/MetalCPP/Foundation/NSProcessInfo.hpp, строка 84 · prototype

```
class:String * NS::ProcessInfo::operatingSystemVersionString() const
```

[Разбор связанной реализации](symbols-1840.md#sym-1839639)

<a id="sym-1839600"></a>

## NS::ProcessInfo::isOperatingSystemAtLeastVersion

Source/ThirdParty/MetalCPP/Foundation/NSProcessInfo.hpp, строка 85 · prototype

```
bool NS::ProcessInfo::isOperatingSystemAtLeastVersion(OperatingSystemVersion version) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839601"></a>

## NS::ProcessInfo::processorCount

Source/ThirdParty/MetalCPP/Foundation/NSProcessInfo.hpp, строка 87 · prototype

```
UInteger NS::ProcessInfo::processorCount() const
```

[Разбор связанной реализации](symbols-1840.md#sym-1839641)

<a id="sym-1839602"></a>

## NS::ProcessInfo::activeProcessorCount

Source/ThirdParty/MetalCPP/Foundation/NSProcessInfo.hpp, строка 88 · prototype

```
UInteger NS::ProcessInfo::activeProcessorCount() const
```

[Разбор связанной реализации](symbols-1840.md#sym-1839642)

<a id="sym-1839603"></a>

## NS::ProcessInfo::physicalMemory

Source/ThirdParty/MetalCPP/Foundation/NSProcessInfo.hpp, строка 89 · prototype

```
unsigned long long NS::ProcessInfo::physicalMemory() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839604"></a>

## NS::ProcessInfo::systemUptime

Source/ThirdParty/MetalCPP/Foundation/NSProcessInfo.hpp, строка 90 · prototype

```
TimeInterval NS::ProcessInfo::systemUptime() const
```

[Разбор связанной реализации](symbols-1840.md#sym-1839644)

<a id="sym-1839605"></a>

## NS::ProcessInfo::disableSuddenTermination

Source/ThirdParty/MetalCPP/Foundation/NSProcessInfo.hpp, строка 92 · prototype

```
void NS::ProcessInfo::disableSuddenTermination()
```

Реализация для этой записи пока не установлена.

<a id="sym-1839606"></a>

## NS::ProcessInfo::enableSuddenTermination

Source/ThirdParty/MetalCPP/Foundation/NSProcessInfo.hpp, строка 93 · prototype

```
void NS::ProcessInfo::enableSuddenTermination()
```

Реализация для этой записи пока не установлена.

<a id="sym-1839607"></a>

## NS::ProcessInfo::disableAutomaticTermination

Source/ThirdParty/MetalCPP/Foundation/NSProcessInfo.hpp, строка 95 · prototype

```
void NS::ProcessInfo::disableAutomaticTermination(const class String * pReason)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839608"></a>

## NS::ProcessInfo::enableAutomaticTermination

Source/ThirdParty/MetalCPP/Foundation/NSProcessInfo.hpp, строка 96 · prototype

```
void NS::ProcessInfo::enableAutomaticTermination(const class String * pReason)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839609"></a>

## NS::ProcessInfo::automaticTerminationSupportEnabled

Source/ThirdParty/MetalCPP/Foundation/NSProcessInfo.hpp, строка 97 · prototype

```
bool NS::ProcessInfo::automaticTerminationSupportEnabled() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839610"></a>

## NS::ProcessInfo::setAutomaticTerminationSupportEnabled

Source/ThirdParty/MetalCPP/Foundation/NSProcessInfo.hpp, строка 98 · prototype

```
void NS::ProcessInfo::setAutomaticTerminationSupportEnabled(bool enabled)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839611"></a>

## NS::ProcessInfo::beginActivity

Source/ThirdParty/MetalCPP/Foundation/NSProcessInfo.hpp, строка 100 · prototype

```
class:Object * NS::ProcessInfo::beginActivity(ActivityOptions options,const class String * pReason)
```

[Разбор связанной реализации](symbols-1840.md#sym-1839651)

<a id="sym-1839612"></a>

## NS::ProcessInfo::endActivity

Source/ThirdParty/MetalCPP/Foundation/NSProcessInfo.hpp, строка 101 · prototype

```
void NS::ProcessInfo::endActivity(class Object * pActivity)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839613"></a>

## NS::ProcessInfo::performActivity

Source/ThirdParty/MetalCPP/Foundation/NSProcessInfo.hpp, строка 103 · prototype

```
void NS::ProcessInfo::performActivity(ActivityOptions options,const class String * pReason,const std::function<void ()> & func)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839614"></a>

## NS::ProcessInfo::performExpiringActivity

Source/ThirdParty/MetalCPP/Foundation/NSProcessInfo.hpp, строка 105 · prototype

```
void NS::ProcessInfo::performExpiringActivity(const class String * pReason,const std::function<void (bool expired)> & func)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839615"></a>

## NS::ProcessInfo::thermalState

Source/ThirdParty/MetalCPP/Foundation/NSProcessInfo.hpp, строка 107 · prototype

```
ProcessInfoThermalState NS::ProcessInfo::thermalState() const
```

[Разбор связанной реализации](symbols-1840.md#sym-1839657)

<a id="sym-1839616"></a>

## NS::ProcessInfo::isLowPowerModeEnabled

Source/ThirdParty/MetalCPP/Foundation/NSProcessInfo.hpp, строка 108 · prototype

```
bool NS::ProcessInfo::isLowPowerModeEnabled() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839617"></a>

## NS::ProcessInfo::isiOSAppOnMac

Source/ThirdParty/MetalCPP/Foundation/NSProcessInfo.hpp, строка 110 · prototype

```
bool NS::ProcessInfo::isiOSAppOnMac() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839618"></a>

## NS::ProcessInfo::isMacCatalystApp

Source/ThirdParty/MetalCPP/Foundation/NSProcessInfo.hpp, строка 111 · prototype

```
bool NS::ProcessInfo::isMacCatalystApp() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839619"></a>

## NS::ProcessInfo::isDeviceCertified

Source/ThirdParty/MetalCPP/Foundation/NSProcessInfo.hpp, строка 113 · prototype

```
bool NS::ProcessInfo::isDeviceCertified(DeviceCertification performanceTier) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839620"></a>

## NS::ProcessInfo::hasPerformanceProfile

Source/ThirdParty/MetalCPP/Foundation/NSProcessInfo.hpp, строка 114 · prototype

```
bool NS::ProcessInfo::hasPerformanceProfile(ProcessPerformanceProfile performanceProfile) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839621"></a>

## _NS_PRIVATE_DEF_CONST

Source/ThirdParty/MetalCPP/Foundation/NSProcessInfo.hpp, строка 121 · prototype

```
_NS_PRIVATE_DEF_CONST(NS::NotificationName,ProcessInfoThermalStateDidChangeNotification)
```

[Одноимённые определения макроса](macros.md#macro-2079)

<a id="sym-1839622"></a>

## _NS_PRIVATE_DEF_CONST

Source/ThirdParty/MetalCPP/Foundation/NSProcessInfo.hpp, строка 122 · prototype

```
_NS_PRIVATE_DEF_CONST(NS::NotificationName,ProcessInfoPowerStateDidChangeNotification)
```

[Одноимённые определения макроса](macros.md#macro-2079)

<a id="sym-1839623"></a>

## _NS_PRIVATE_DEF_CONST

Source/ThirdParty/MetalCPP/Foundation/NSProcessInfo.hpp, строка 125 · prototype

```
_NS_PRIVATE_DEF_CONST(NS::NotificationName,ProcessInfoPerformanceProfileDidChangeNotification)
```

[Одноимённые определения макроса](macros.md#macro-2079)

Комментарий исходника

```
The linker searches for these symbols in the Metal framework, be sure to link it in as well:
```

<a id="sym-1839624"></a>

## _NS_PRIVATE_DEF_CONST

Source/ThirdParty/MetalCPP/Foundation/NSProcessInfo.hpp, строка 126 · prototype

```
_NS_PRIVATE_DEF_CONST(NS::DeviceCertification,DeviceCertificationiPhonePerformanceGaming)
```

[Одноимённые определения макроса](macros.md#macro-2079)

<a id="sym-1839625"></a>

## _NS_PRIVATE_DEF_CONST

Source/ThirdParty/MetalCPP/Foundation/NSProcessInfo.hpp, строка 127 · prototype

```
_NS_PRIVATE_DEF_CONST(NS::ProcessPerformanceProfile,ProcessPerformanceProfileDefault)
```

[Одноимённые определения макроса](macros.md#macro-2079)

<a id="sym-1839626"></a>

## _NS_PRIVATE_DEF_CONST

Source/ThirdParty/MetalCPP/Foundation/NSProcessInfo.hpp, строка 128 · prototype

```
_NS_PRIVATE_DEF_CONST(NS::ProcessPerformanceProfile,ProcessPerformanceProfileSustained)
```

[Одноимённые определения макроса](macros.md#macro-2079)

<a id="sym-1839627"></a>

## NS::ProcessInfo::processInfo

Source/ThirdParty/MetalCPP/Foundation/NSProcessInfo.hpp, строка 132 · function

```
_NS_INLINE NS::ProcessInfo * NS::ProcessInfo::processInfo()
```

Границы Ctags · строки 132–135

```
134 Возвращает Object::sendMessage<ProcessInfo*>(_NS_PRIVATE_CLS(NSProcessInfo), _NS_PRIVATE_SEL(processInfo))
```

<a id="sym-1839628"></a>

## NS::ProcessInfo::arguments

Source/ThirdParty/MetalCPP/Foundation/NSProcessInfo.hpp, строка 139 · function

```
_NS_INLINE NS::Array * NS::ProcessInfo::arguments() const
```

Границы Ctags · строки 139–142

```
141 Возвращает Object::sendMessage<Array*>(this, _NS_PRIVATE_SEL(arguments))
```

<a id="sym-1839629"></a>

## NS::ProcessInfo::environment

Source/ThirdParty/MetalCPP/Foundation/NSProcessInfo.hpp, строка 146 · function

```
_NS_INLINE NS::Dictionary * NS::ProcessInfo::environment() const
```

Границы Ctags · строки 146–149

```
148 Возвращает Object::sendMessage<Dictionary*>(this, _NS_PRIVATE_SEL(environment))
```

<a id="sym-1839630"></a>

## NS::ProcessInfo::hostName

Source/ThirdParty/MetalCPP/Foundation/NSProcessInfo.hpp, строка 153 · function

```
_NS_INLINE NS::String * NS::ProcessInfo::hostName() const
```

Границы Ctags · строки 153–156

```
155 Возвращает Object::sendMessage<String*>(this, _NS_PRIVATE_SEL(hostName))
```

<a id="sym-1839631"></a>

## NS::ProcessInfo::processName

Source/ThirdParty/MetalCPP/Foundation/NSProcessInfo.hpp, строка 160 · function

```
_NS_INLINE NS::String * NS::ProcessInfo::processName() const
```

Границы Ctags · строки 160–163

```
162 Возвращает Object::sendMessage<String*>(this, _NS_PRIVATE_SEL(processName))
```

<a id="sym-1839632"></a>

## NS::ProcessInfo::setProcessName

Source/ThirdParty/MetalCPP/Foundation/NSProcessInfo.hpp, строка 167 · function

```
_NS_INLINE void NS::ProcessInfo::setProcessName(const String * pString)
```

Границы Ctags · строки 167–170

```
169 Вызывает Object::sendMessage<void>(this, _NS_PRIVATE_SEL(setProcessName_), pString)
```

<a id="sym-1839633"></a>

## NS::ProcessInfo::processIdentifier

Source/ThirdParty/MetalCPP/Foundation/NSProcessInfo.hpp, строка 174 · function

```
_NS_INLINE int NS::ProcessInfo::processIdentifier() const
```

Границы Ctags · строки 174–177

```
176 Возвращает Object::sendMessage<int>(this, _NS_PRIVATE_SEL(processIdentifier))
```

<a id="sym-1839634"></a>

## NS::ProcessInfo::globallyUniqueString

Source/ThirdParty/MetalCPP/Foundation/NSProcessInfo.hpp, строка 181 · function

```
_NS_INLINE NS::String * NS::ProcessInfo::globallyUniqueString() const
```

Границы Ctags · строки 181–184

```
183 Возвращает Object::sendMessage<String*>(this, _NS_PRIVATE_SEL(globallyUniqueString))
```

<a id="sym-1839635"></a>

## NS::ProcessInfo::userName

Source/ThirdParty/MetalCPP/Foundation/NSProcessInfo.hpp, строка 188 · function

```
_NS_INLINE NS::String * NS::ProcessInfo::userName() const
```

Границы Ctags · строки 188–191

```
190 Возвращает Object::sendMessageSafe<String*>(this, _NS_PRIVATE_SEL(userName))
```

<a id="sym-1839636"></a>

## NS::ProcessInfo::fullUserName

Source/ThirdParty/MetalCPP/Foundation/NSProcessInfo.hpp, строка 195 · function

```
_NS_INLINE NS::String * NS::ProcessInfo::fullUserName() const
```

Границы Ctags · строки 195–198

```
197 Возвращает Object::sendMessageSafe<String*>(this, _NS_PRIVATE_SEL(fullUserName))
```

<a id="sym-1839637"></a>

## NS::ProcessInfo::operatingSystem

Source/ThirdParty/MetalCPP/Foundation/NSProcessInfo.hpp, строка 202 · function

```
_NS_INLINE NS::UInteger NS::ProcessInfo::operatingSystem() const
```

Границы Ctags · строки 202–205

```
204 Возвращает Object::sendMessage<UInteger>(this, _NS_PRIVATE_SEL(operatingSystem))
```

<a id="sym-1839638"></a>

## NS::ProcessInfo::operatingSystemVersion

Source/ThirdParty/MetalCPP/Foundation/NSProcessInfo.hpp, строка 209 · function

```
_NS_INLINE NS::OperatingSystemVersion NS::ProcessInfo::operatingSystemVersion() const
```

Границы Ctags · строки 209–212

```
211 Возвращает Object::sendMessage<OperatingSystemVersion>(this, _NS_PRIVATE_SEL(operatingSystemVersion))
```

<a id="sym-1839639"></a>

## NS::ProcessInfo::operatingSystemVersionString

Source/ThirdParty/MetalCPP/Foundation/NSProcessInfo.hpp, строка 216 · function

```
_NS_INLINE NS::String * NS::ProcessInfo::operatingSystemVersionString() const
```

Границы Ctags · строки 216–219

```
218 Возвращает Object::sendMessage<String*>(this, _NS_PRIVATE_SEL(operatingSystemVersionString))
```

<a id="sym-1839640"></a>

## NS::ProcessInfo::isOperatingSystemAtLeastVersion

Source/ThirdParty/MetalCPP/Foundation/NSProcessInfo.hpp, строка 223 · function

```
_NS_INLINE bool NS::ProcessInfo::isOperatingSystemAtLeastVersion(OperatingSystemVersion version) const
```

Границы Ctags · строки 223–226

```
225 Возвращает Object::sendMessage<bool>(this, _NS_PRIVATE_SEL(isOperatingSystemAtLeastVersion_), version)
```

<a id="sym-1839641"></a>

## NS::ProcessInfo::processorCount

Source/ThirdParty/MetalCPP/Foundation/NSProcessInfo.hpp, строка 230 · function

```
_NS_INLINE NS::UInteger NS::ProcessInfo::processorCount() const
```

Границы Ctags · строки 230–233

```
232 Возвращает Object::sendMessage<UInteger>(this, _NS_PRIVATE_SEL(processorCount))
```

<a id="sym-1839642"></a>

## NS::ProcessInfo::activeProcessorCount

Source/ThirdParty/MetalCPP/Foundation/NSProcessInfo.hpp, строка 237 · function

```
_NS_INLINE NS::UInteger NS::ProcessInfo::activeProcessorCount() const
```

Границы Ctags · строки 237–240

```
239 Возвращает Object::sendMessage<UInteger>(this, _NS_PRIVATE_SEL(activeProcessorCount))
```

<a id="sym-1839643"></a>

## NS::ProcessInfo::physicalMemory

Source/ThirdParty/MetalCPP/Foundation/NSProcessInfo.hpp, строка 244 · function

```
_NS_INLINE unsigned long long NS::ProcessInfo::physicalMemory() const
```

Границы Ctags · строки 244–247

```
246 Возвращает Object::sendMessage<unsigned long long>(this, _NS_PRIVATE_SEL(physicalMemory))
```

<a id="sym-1839644"></a>

## NS::ProcessInfo::systemUptime

Source/ThirdParty/MetalCPP/Foundation/NSProcessInfo.hpp, строка 251 · function

```
_NS_INLINE NS::TimeInterval NS::ProcessInfo::systemUptime() const
```

Границы Ctags · строки 251–254

```
253 Возвращает Object::sendMessage<TimeInterval>(this, _NS_PRIVATE_SEL(systemUptime))
```

<a id="sym-1839645"></a>

## NS::ProcessInfo::disableSuddenTermination

Source/ThirdParty/MetalCPP/Foundation/NSProcessInfo.hpp, строка 258 · function

```
_NS_INLINE void NS::ProcessInfo::disableSuddenTermination()
```

Границы Ctags · строки 258–261

```
260 Вызывает Object::sendMessageSafe<void>(this, _NS_PRIVATE_SEL(disableSuddenTermination))
```

<a id="sym-1839646"></a>

## NS::ProcessInfo::enableSuddenTermination

Source/ThirdParty/MetalCPP/Foundation/NSProcessInfo.hpp, строка 265 · function

```
_NS_INLINE void NS::ProcessInfo::enableSuddenTermination()
```

Границы Ctags · строки 265–268

```
267 Вызывает Object::sendMessageSafe<void>(this, _NS_PRIVATE_SEL(enableSuddenTermination))
```

<a id="sym-1839647"></a>

## NS::ProcessInfo::disableAutomaticTermination

Source/ThirdParty/MetalCPP/Foundation/NSProcessInfo.hpp, строка 272 · function

```
_NS_INLINE void NS::ProcessInfo::disableAutomaticTermination(const String * pReason)
```

Границы Ctags · строки 272–275

```
274 Вызывает Object::sendMessageSafe<void>(this, _NS_PRIVATE_SEL(disableAutomaticTermination_), pReason)
```

<a id="sym-1839648"></a>

## NS::ProcessInfo::enableAutomaticTermination

Source/ThirdParty/MetalCPP/Foundation/NSProcessInfo.hpp, строка 279 · function

```
_NS_INLINE void NS::ProcessInfo::enableAutomaticTermination(const String * pReason)
```

Границы Ctags · строки 279–282

```
281 Вызывает Object::sendMessageSafe<void>(this, _NS_PRIVATE_SEL(enableAutomaticTermination_), pReason)
```

<a id="sym-1839649"></a>

## NS::ProcessInfo::automaticTerminationSupportEnabled

Source/ThirdParty/MetalCPP/Foundation/NSProcessInfo.hpp, строка 286 · function

```
_NS_INLINE bool NS::ProcessInfo::automaticTerminationSupportEnabled() const
```

Границы Ctags · строки 286–289

```
288 Возвращает Object::sendMessageSafe<bool>(this, _NS_PRIVATE_SEL(automaticTerminationSupportEnabled))
```

<a id="sym-1839650"></a>

## NS::ProcessInfo::setAutomaticTerminationSupportEnabled

Source/ThirdParty/MetalCPP/Foundation/NSProcessInfo.hpp, строка 293 · function

```
_NS_INLINE void NS::ProcessInfo::setAutomaticTerminationSupportEnabled(bool enabled)
```

Границы Ctags · строки 293–296

```
295 Вызывает Object::sendMessageSafe<void>(this, _NS_PRIVATE_SEL(setAutomaticTerminationSupportEnabled_), enabled)
```

<a id="sym-1839651"></a>

## NS::ProcessInfo::beginActivity

Source/ThirdParty/MetalCPP/Foundation/NSProcessInfo.hpp, строка 300 · function

```
_NS_INLINE NS::Object * NS::ProcessInfo::beginActivity(ActivityOptions options,const String * pReason)
```

Границы Ctags · строки 300–303

```
302 Возвращает Object::sendMessage<Object*>(this, _NS_PRIVATE_SEL(beginActivityWithOptions_reason_), options, pReason)
```

<a id="sym-1839652"></a>

## NS::ProcessInfo::endActivity

Source/ThirdParty/MetalCPP/Foundation/NSProcessInfo.hpp, строка 307 · function

```
_NS_INLINE void NS::ProcessInfo::endActivity(Object * pActivity)
```

Границы Ctags · строки 307–310

```
309 Вызывает Object::sendMessage<void>(this, _NS_PRIVATE_SEL(endActivity_), pActivity)
```

<a id="sym-1839653"></a>

## _NS_PRIVATE_SEL

Source/ThirdParty/MetalCPP/Foundation/NSProcessInfo.hpp, строка 316 · prototype

```
Object::sendMessage<void> (this,,options,pReason,block) _NS_PRIVATE_SEL(performActivityWithOptions_reason_usingBlock_)
```

[Одноимённые определения макроса](macros.md#macro-2080)

<a id="sym-1839654"></a>

## NS::ProcessInfo::performActivity

Source/ThirdParty/MetalCPP/Foundation/NSProcessInfo.hpp, строка 321 · function

```
_NS_INLINE void NS::ProcessInfo::performActivity(ActivityOptions options,const String * pReason,const std::function<void ()> & function)
```

Границы Ctags с фрагментами · строки 321–326

```
323 Объявляет — __block std::function<void()> blockFunction = function;
325 Вызывает performActivity(options, pReason, ^() { blockFunction(); })
```

<a id="sym-1839655"></a>

## _NS_PRIVATE_SEL

Source/ThirdParty/MetalCPP/Foundation/NSProcessInfo.hpp, строка 332 · prototype

```
Object::sendMessageSafe<void> (this,,pReason,block) _NS_PRIVATE_SEL(performExpiringActivityWithReason_usingBlock_)
```

[Одноимённые определения макроса](macros.md#macro-2080)

<a id="sym-1839656"></a>

## NS::ProcessInfo::performExpiringActivity

Source/ThirdParty/MetalCPP/Foundation/NSProcessInfo.hpp, строка 337 · function

```
_NS_INLINE void NS::ProcessInfo::performExpiringActivity(const String * pReason,const std::function<void (bool expired)> & function)
```

Границы Ctags с фрагментами · строки 337–342

```
339 Объявляет — __block std::function<void(bool expired)> blockFunction = function;
341 Вызывает performExpiringActivity(pReason, ^(bool expired) { blockFunction(expired); })
```

<a id="sym-1839657"></a>

## NS::ProcessInfo::thermalState

Source/ThirdParty/MetalCPP/Foundation/NSProcessInfo.hpp, строка 346 · function

```
_NS_INLINE NS::ProcessInfoThermalState NS::ProcessInfo::thermalState() const
```

Границы Ctags · строки 346–349

```
348 Возвращает Object::sendMessage<ProcessInfoThermalState>(this, _NS_PRIVATE_SEL(thermalState))
```

<a id="sym-1839658"></a>

## NS::ProcessInfo::isLowPowerModeEnabled

Source/ThirdParty/MetalCPP/Foundation/NSProcessInfo.hpp, строка 353 · function

```
_NS_INLINE bool NS::ProcessInfo::isLowPowerModeEnabled() const
```

Границы Ctags · строки 353–356

```
355 Возвращает Object::sendMessageSafe<bool>(this, _NS_PRIVATE_SEL(isLowPowerModeEnabled))
```

<a id="sym-1839659"></a>

## NS::ProcessInfo::isiOSAppOnMac

Source/ThirdParty/MetalCPP/Foundation/NSProcessInfo.hpp, строка 360 · function

```
_NS_INLINE bool NS::ProcessInfo::isiOSAppOnMac() const
```

Границы Ctags · строки 360–363

```
362 Возвращает Object::sendMessageSafe<bool>(this, _NS_PRIVATE_SEL(isiOSAppOnMac))
```

<a id="sym-1839660"></a>

## NS::ProcessInfo::isMacCatalystApp

Source/ThirdParty/MetalCPP/Foundation/NSProcessInfo.hpp, строка 367 · function

```
_NS_INLINE bool NS::ProcessInfo::isMacCatalystApp() const
```

Границы Ctags · строки 367–370

```
369 Возвращает Object::sendMessageSafe<bool>(this, _NS_PRIVATE_SEL(isMacCatalystApp))
```

<a id="sym-1839661"></a>

## NS::ProcessInfo::isDeviceCertified

Source/ThirdParty/MetalCPP/Foundation/NSProcessInfo.hpp, строка 374 · function

```
_NS_INLINE bool NS::ProcessInfo::isDeviceCertified(DeviceCertification performanceTier) const
```

Границы Ctags · строки 374–377

```
376 Возвращает Object::sendMessageSafe<bool>(this, _NS_PRIVATE_SEL(isDeviceCertified_), performanceTier)
```

<a id="sym-1839662"></a>

## NS::ProcessInfo::hasPerformanceProfile

Source/ThirdParty/MetalCPP/Foundation/NSProcessInfo.hpp, строка 381 · function

```
_NS_INLINE bool NS::ProcessInfo::hasPerformanceProfile(ProcessPerformanceProfile performanceProfile) const
```

Границы Ctags · строки 381–384

```
383 Возвращает Object::sendMessageSafe<bool>(this, _NS_PRIVATE_SEL(hasPerformanceProfile_), performanceProfile)
```

<a id="sym-1839663"></a>

## NS::Range::Make

Source/ThirdParty/MetalCPP/Foundation/NSRange.hpp, строка 34 · prototype

```
Range NS::Range::Make(UInteger loc,UInteger len)
```

[Разбор связанной реализации](symbols-1840.md#sym-1839669)

<a id="sym-1839664"></a>

## NS::Range::Range

Source/ThirdParty/MetalCPP/Foundation/NSRange.hpp, строка 36 · prototype

```
NS::Range::Range(UInteger loc,UInteger len)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 59](symbols-1840.md#sym-1839669)

<a id="sym-1839665"></a>

## NS::Range::Equal

Source/ThirdParty/MetalCPP/Foundation/NSRange.hpp, строка 38 · prototype

```
bool NS::Range::Equal(const Range & range) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839666"></a>

## NS::Range::LocationInRange

Source/ThirdParty/MetalCPP/Foundation/NSRange.hpp, строка 39 · prototype

```
bool NS::Range::LocationInRange(UInteger loc) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839667"></a>

## NS::Range::Max

Source/ThirdParty/MetalCPP/Foundation/NSRange.hpp, строка 40 · prototype

```
UInteger NS::Range::Max() const
```

[Разбор связанной реализации](symbols-1840.md#sym-1839672)

<a id="sym-1839668"></a>

## NS::Range::Range

Source/ThirdParty/MetalCPP/Foundation/NSRange.hpp, строка 49 · function

```
_NS_INLINE NS::Range::Range(UInteger loc,UInteger len)
```

Границы Ctags · строки 49–53

```
52 Пустое тело функции.
```

<a id="sym-1839669"></a>

## NS::Range::Make

Source/ThirdParty/MetalCPP/Foundation/NSRange.hpp, строка 57 · function

```
_NS_INLINE NS::Range NS::Range::Make(UInteger loc,UInteger len)
```

Возвращает результат Range с аргументами loc, len. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 57–60

```
59 Возвращает Range(loc, len)
```

<a id="sym-1839670"></a>

## NS::Range::Equal

Source/ThirdParty/MetalCPP/Foundation/NSRange.hpp, строка 64 · function

```
_NS_INLINE bool NS::Range::Equal(const Range & range) const
```

Границы Ctags · строки 64–67

```
66 Возвращает (location == range.location) && (length == range.length)
```

<a id="sym-1839671"></a>

## NS::Range::LocationInRange

Source/ThirdParty/MetalCPP/Foundation/NSRange.hpp, строка 71 · function

```
_NS_INLINE bool NS::Range::LocationInRange(UInteger loc) const
```

Границы Ctags · строки 71–74

```
73 Возвращает (!(loc < location)) && ((loc - location) < length)
```

<a id="sym-1839672"></a>

## NS::Range::Max

Source/ThirdParty/MetalCPP/Foundation/NSRange.hpp, строка 78 · function

```
_NS_INLINE NS::UInteger NS::Range::Max() const
```

Границы Ctags · строки 78–81

```
80 Возвращает location + length
```

<a id="sym-1839673"></a>

## NS::Set::count

Source/ThirdParty/MetalCPP/Foundation/NSSet.hpp, строка 35 · prototype

```
UInteger NS::Set::count() const
```

[Разбор связанной реализации](symbols-1840.md#sym-1839679)

<a id="sym-1839674"></a>

## NS::Set::objectEnumerator

Source/ThirdParty/MetalCPP/Foundation/NSSet.hpp, строка 36 · prototype

```
Enumerator<Object> * NS::Set::objectEnumerator() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839675"></a>

## NS::Set::alloc

Source/ThirdParty/MetalCPP/Foundation/NSSet.hpp, строка 38 · prototype

```
Set * NS::Set::alloc()
```

[Разбор связанной реализации](symbols-1840.md#sym-1839681)

<a id="sym-1839676"></a>

## NS::Set::init

Source/ThirdParty/MetalCPP/Foundation/NSSet.hpp, строка 40 · prototype

```
Set * NS::Set::init()
```

[Разбор связанной реализации](symbols-1840.md#sym-1839682)

<a id="sym-1839677"></a>

## NS::Set::init

Source/ThirdParty/MetalCPP/Foundation/NSSet.hpp, строка 41 · prototype

```
Set * NS::Set::init(const Object * const * pObjects,UInteger count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839678"></a>

## NS::Set::init

Source/ThirdParty/MetalCPP/Foundation/NSSet.hpp, строка 42 · prototype

```
Set * NS::Set::init(const class Coder * pCoder)
```

[Разбор связанной реализации](symbols-1840.md#sym-1839684)

<a id="sym-1839679"></a>

## NS::Set::count

Source/ThirdParty/MetalCPP/Foundation/NSSet.hpp, строка 49 · function

```
_NS_INLINE NS::UInteger NS::Set::count() const
```

Границы Ctags · строки 49–52

```
51 Возвращает NS::Object::sendMessage<NS::UInteger>(this, _NS_PRIVATE_SEL(count))
```

<a id="sym-1839680"></a>

## NS::Set::objectEnumerator

Source/ThirdParty/MetalCPP/Foundation/NSSet.hpp, строка 56 · function

```
_NS_INLINE NS::Enumerator<NS::Object> * NS::Set::objectEnumerator() const
```

Границы Ctags · строки 56–59

```
58 Возвращает NS::Object::sendMessage<Enumerator<NS::Object>*>(this, _NS_PRIVATE_SEL(objectEnumerator))
```

<a id="sym-1839681"></a>

## NS::Set::alloc

Source/ThirdParty/MetalCPP/Foundation/NSSet.hpp, строка 63 · function

```
_NS_INLINE NS::Set * NS::Set::alloc()
```

Границы Ctags · строки 63–66

```
65 Возвращает NS::Object::alloc<Set>(_NS_PRIVATE_CLS(NSSet))
```

<a id="sym-1839682"></a>

## NS::Set::init

Source/ThirdParty/MetalCPP/Foundation/NSSet.hpp, строка 70 · function

```
_NS_INLINE NS::Set * NS::Set::init()
```

Границы Ctags · строки 70–73

```
72 Возвращает NS::Object::init<Set>()
```

<a id="sym-1839683"></a>

## NS::Set::init

Source/ThirdParty/MetalCPP/Foundation/NSSet.hpp, строка 77 · function

```
_NS_INLINE NS::Set * NS::Set::init(const Object * const * pObjects,NS::UInteger count)
```

Границы Ctags · строки 77–80

```
79 Возвращает NS::Object::sendMessage<Set*>(this, _NS_PRIVATE_SEL(initWithObjects_count_), pObjects, count)
```

<a id="sym-1839684"></a>

## NS::Set::init

Source/ThirdParty/MetalCPP/Foundation/NSSet.hpp, строка 84 · function

```
_NS_INLINE NS::Set * NS::Set::init(const class Coder * pCoder)
```

Границы Ctags · строки 84–87

```
86 Возвращает Object::sendMessage<Set*>(this, _NS_PRIVATE_SEL(initWithCoder_), pCoder)
```

<a id="sym-1839685"></a>

## NS::SharedPtr::SharedPtr

Source/ThirdParty/MetalCPP/Foundation/NSSharedPtr.hpp, строка 35 · prototype

```
NS::SharedPtr::SharedPtr()
```

Комментарий исходника

```
Create a new null pointer.
```

<a id="sym-1839686"></a>

## NS::SharedPtr::~SharedPtr

Source/ThirdParty/MetalCPP/Foundation/NSSharedPtr.hpp, строка 40 · prototype

```
NS::SharedPtr::~SharedPtr()
```

Комментарий исходника

```
Destroy this SharedPtr, decreasing the reference count.
```

<a id="sym-1839687"></a>

## NS::SharedPtr::SharedPtr

Source/ThirdParty/MetalCPP/Foundation/NSSharedPtr.hpp, строка 45 · prototype

```
NS::SharedPtr::SharedPtr(std::nullptr_t)
```

Комментарий исходника

```
Create a new null pointer.
```

<a id="sym-1839688"></a>

## NS::SharedPtr::SharedPtr

Source/ThirdParty/MetalCPP/Foundation/NSSharedPtr.hpp, строка 50 · prototype

```
NS::SharedPtr::SharedPtr(const SharedPtr<_Class> & other)
```

Комментарий исходника

```
SharedPtr copy constructor.
```

<a id="sym-1839689"></a>

## NS::SharedPtr::SharedPtr

Source/ThirdParty/MetalCPP/Foundation/NSSharedPtr.hpp, строка 56 · prototype

```
NS::SharedPtr::SharedPtr(const SharedPtr<_OtherClass> & other,typename std::enable_if_t<std::is_convertible_v<_OtherClass *,_Class * >> * =nullptr)
```

Комментарий исходника

```
Construction from another pointee type.
```

<a id="sym-1839690"></a>

## NS::SharedPtr::SharedPtr

Source/ThirdParty/MetalCPP/Foundation/NSSharedPtr.hpp, строка 61 · prototype

```
NS::SharedPtr::SharedPtr(SharedPtr<_Class> && other)
```

Комментарий исходника

```
SharedPtr move constructor.
```

<a id="sym-1839691"></a>

## NS::SharedPtr::SharedPtr

Source/ThirdParty/MetalCPP/Foundation/NSSharedPtr.hpp, строка 67 · prototype

```
NS::SharedPtr::SharedPtr(SharedPtr<_OtherClass> && other,typename std::enable_if_t<std::is_convertible_v<_OtherClass *,_Class * >> * =nullptr)
```

Комментарий исходника

```
Move from another pointee type.
```

<a id="sym-1839692"></a>

## NS::SharedPtr::operator =

Source/ThirdParty/MetalCPP/Foundation/NSSharedPtr.hpp, строка 73 · prototype

```
SharedPtr & NS::SharedPtr::operator =(const SharedPtr<_Class> & other)
```

Комментарий исходника

```
Copy assignment operator.
Copying increases reference count. Only releases previous pointee if objects are different.
```

<a id="sym-1839693"></a>

## NS::SharedPtr::operator =

Source/ThirdParty/MetalCPP/Foundation/NSSharedPtr.hpp, строка 81 · prototype

```
std::enable_if_t<std::is_convertible_v<_OtherClass *,_Class * >,SharedPtr &> NS::SharedPtr::operator =(const SharedPtr<_OtherClass> & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839694"></a>

## NS::SharedPtr::operator =

Source/ThirdParty/MetalCPP/Foundation/NSSharedPtr.hpp, строка 87 · prototype

```
SharedPtr & NS::SharedPtr::operator =(SharedPtr<_Class> && other)
```

Комментарий исходника

```
Move assignment operator.
Move without affecting reference counts, unless pointees are equal. Moved-from object is reset to nullptr.
```

<a id="sym-1839695"></a>

## NS::SharedPtr::operator =

Source/ThirdParty/MetalCPP/Foundation/NSSharedPtr.hpp, строка 95 · prototype

```
std::enable_if_t<std::is_convertible_v<_OtherClass *,_Class * >,SharedPtr &> NS::SharedPtr::operator =(SharedPtr<_OtherClass> && other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839696"></a>

## NS::SharedPtr::get

Source/ThirdParty/MetalCPP/Foundation/NSSharedPtr.hpp, строка 101 · prototype

```
_Class * NS::SharedPtr::get() const
```

Комментарий исходника

```
Access raw pointee.
@warning Avoid wrapping the returned value again, as it may lead double frees unless this object becomes detached.
```

<a id="sym-1839697"></a>

## NS::SharedPtr::operator ->

Source/ThirdParty/MetalCPP/Foundation/NSSharedPtr.hpp, строка 106 · prototype

```
_Class * NS::SharedPtr::operator ->() const
```

Комментарий исходника

```
Call operations directly on the pointee.
```

<a id="sym-1839698"></a>

## NS::SharedPtr::operator bool

Source/ThirdParty/MetalCPP/Foundation/NSSharedPtr.hpp, строка 111 · prototype

```
NS::SharedPtr::operator bool() const
```

Комментарий исходника

```
Implicit cast to bool.
```

<a id="sym-1839699"></a>

## NS::SharedPtr::reset

Source/ThirdParty/MetalCPP/Foundation/NSSharedPtr.hpp, строка 116 · prototype

```
void NS::SharedPtr::reset()
```

Комментарий исходника

```
Reset this SharedPtr to null, decreasing the reference count.
```

<a id="sym-1839700"></a>

## NS::SharedPtr::detach

Source/ThirdParty/MetalCPP/Foundation/NSSharedPtr.hpp, строка 121 · prototype

```
void NS::SharedPtr::detach()
```

Комментарий исходника

```
Detach the SharedPtr from the pointee, without decreasing the reference count.
```

<a id="sym-1839701"></a>

## NS::RetainPtr

Source/ThirdParty/MetalCPP/Foundation/NSSharedPtr.hpp, строка 139 · function

```
_NS_INLINE NS::SharedPtr<_Class> NS::RetainPtr(_Class * pObject)
```

Границы Ctags · строки 139–144

```
141 Объявляет — NS::SharedPtr<_Class> ret;
142 Записывает в ret.m_pObject значение pObject->retain()
143 Возвращает ret
```

<a id="sym-1839702"></a>

## NS::TransferPtr

Source/ThirdParty/MetalCPP/Foundation/NSSharedPtr.hpp, строка 152 · function

```
_NS_INLINE NS::SharedPtr<_Class> NS::TransferPtr(_Class * pObject)
```

Границы Ctags · строки 152–157

```
154 Объявляет — NS::SharedPtr<_Class> ret;
155 Записывает в ret.m_pObject значение pObject
156 Возвращает ret
```

<a id="sym-1839703"></a>

## NS::SharedPtr::SharedPtr

Source/ThirdParty/MetalCPP/Foundation/NSSharedPtr.hpp, строка 162 · function

```
_NS_INLINE NS::SharedPtr::SharedPtr()
```

Границы Ctags · строки 162–165

```
164 Пустое тело функции.
```

<a id="sym-1839704"></a>

## NS::SharedPtr::~SharedPtr

Source/ThirdParty/MetalCPP/Foundation/NSSharedPtr.hpp, строка 168 · function

```
_NS_INLINE NS::SharedPtr::~SharedPtr()
```

Передаёт управление m_pObject->release без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 168–171

```
170 Вызывает m_pObject->release()
```

<a id="sym-1839705"></a>

## NS::SharedPtr::SharedPtr

Source/ThirdParty/MetalCPP/Foundation/NSSharedPtr.hpp, строка 174 · function

```
_NS_INLINE NS::SharedPtr::SharedPtr(std::nullptr_t)
```

Границы Ctags · строки 174–177

```
176 Пустое тело функции.
```

<a id="sym-1839706"></a>

## NS::SharedPtr::SharedPtr

Source/ThirdParty/MetalCPP/Foundation/NSSharedPtr.hpp, строка 180 · function

```
_NS_INLINE NS::SharedPtr::SharedPtr(const SharedPtr<_Class> & other)
```

Границы Ctags · строки 180–183

```
182 Пустое тело функции.
```

<a id="sym-1839707"></a>

## NS::SharedPtr::SharedPtr

Source/ThirdParty/MetalCPP/Foundation/NSSharedPtr.hpp, строка 187 · function

```
_NS_INLINE NS::SharedPtr::SharedPtr(const SharedPtr<_OtherClass> & other,typename std::enable_if_t<std::is_convertible_v<_OtherClass *,_Class * >> *)
```

Границы Ctags · строки 187–190

```
189 Пустое тело функции.
```

<a id="sym-1839708"></a>

## NS::SharedPtr::SharedPtr

Source/ThirdParty/MetalCPP/Foundation/NSSharedPtr.hpp, строка 193 · function

```
_NS_INLINE NS::SharedPtr::SharedPtr(SharedPtr<_Class> && other)
```

Выполняет присваивание other.m_pObject из nullptr. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 193–197

```
196 Записывает в other.m_pObject значение nullptr
```

<a id="sym-1839709"></a>

## NS::SharedPtr::SharedPtr

Source/ThirdParty/MetalCPP/Foundation/NSSharedPtr.hpp, строка 201 · function

```
_NS_INLINE NS::SharedPtr::SharedPtr(SharedPtr<_OtherClass> && other,typename std::enable_if_t<std::is_convertible_v<_OtherClass *,_Class * >> *)
```

Передаёт управление other.detach без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 201–205

```
204 Вызывает other.detach()
```

<a id="sym-1839710"></a>

## NS::SharedPtr::get

Source/ThirdParty/MetalCPP/Foundation/NSSharedPtr.hpp, строка 208 · function

```
_NS_INLINE _Class * NS::SharedPtr::get() const
```

Границы Ctags · строки 208–211

```
210 Возвращает m_pObject
```

<a id="sym-1839711"></a>

## NS::SharedPtr::operator ->

Source/ThirdParty/MetalCPP/Foundation/NSSharedPtr.hpp, строка 214 · function

```
_NS_INLINE _Class * NS::SharedPtr::operator ->() const
```

Границы Ctags · строки 214–217

```
216 Возвращает m_pObject
```

<a id="sym-1839712"></a>

## NS::SharedPtr::operator bool

Source/ThirdParty/MetalCPP/Foundation/NSSharedPtr.hpp, строка 220 · function

```
_NS_INLINE NS::SharedPtr::operator bool() const
```

Результат определяет оператор != для левого операнда nullptr и правого операнда m_pObject.

Границы Ctags · строки 220–223

```
222 Возвращает nullptr != m_pObject
```

<a id="sym-1839713"></a>

## NS::SharedPtr::reset

Source/ThirdParty/MetalCPP/Foundation/NSSharedPtr.hpp, строка 226 · function

```
_NS_INLINE void NS::SharedPtr::reset()
```

Границы Ctags · строки 226–230

```
228 Вызывает m_pObject->release()
229 Записывает в m_pObject значение nullptr
```

<a id="sym-1839714"></a>

## NS::SharedPtr::detach

Source/ThirdParty/MetalCPP/Foundation/NSSharedPtr.hpp, строка 233 · function

```
_NS_INLINE void NS::SharedPtr::detach()
```

Выполняет присваивание m_pObject из nullptr. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 233–236

```
235 Записывает в m_pObject значение nullptr
```

<a id="sym-1839715"></a>

## NS::SharedPtr::operator =

Source/ThirdParty/MetalCPP/Foundation/NSSharedPtr.hpp, строка 239 · function

```
_NS_INLINE NS::SharedPtr<_Class> & NS::SharedPtr::operator =(const SharedPtr<_Class> & other)
```

Границы Ctags · строки 239–248

```
241 Объявляет — _Class* pOldObject = m_pObject;
243 Записывает в m_pObject значение other.m_pObject->retain()
245 Вызывает pOldObject->release()
247 Возвращает *this
```

<a id="sym-1839716"></a>

## NS::SharedPtr::operator =

Source/ThirdParty/MetalCPP/Foundation/NSSharedPtr.hpp, строка 253 · function

```
std::enable_if_t<std::is_convertible_v<_OtherClass *,_Class * >,NS::SharedPtr<_Class> &> _NS_INLINE NS::SharedPtr::operator =(const SharedPtr<_OtherClass> & other)
```

Границы Ctags · строки 253–262

```
255 Объявляет — _Class* pOldObject = m_pObject;
257 Записывает в m_pObject значение reinterpret_cast<_Class*>(other.get()->retain())
259 Вызывает pOldObject->release()
261 Возвращает *this
```

<a id="sym-1839717"></a>

## NS::SharedPtr::operator =

Source/ThirdParty/MetalCPP/Foundation/NSSharedPtr.hpp, строка 265 · function

```
_NS_INLINE NS::SharedPtr<_Class> & NS::SharedPtr::operator =(SharedPtr<_Class> && other)
```

Границы Ctags · строки 265–279

```
267 Если (m_pObject != other.m_pObject)
269   Вызывает m_pObject->release()
270   Записывает в m_pObject значение other.m_pObject
272 Иначе
274   Записывает в m_pObject значение other.m_pObject
275   Вызывает other.m_pObject->release()
277 Записывает в other.m_pObject значение nullptr
278 Возвращает *this
```

<a id="sym-1839718"></a>

## NS::SharedPtr::operator =

Source/ThirdParty/MetalCPP/Foundation/NSSharedPtr.hpp, строка 284 · function

```
std::enable_if_t<std::is_convertible_v<_OtherClass *,_Class * >,NS::SharedPtr<_Class> &> _NS_INLINE NS::SharedPtr::operator =(SharedPtr<_OtherClass> && other)
```

Границы Ctags · строки 284–298

```
286 Если (m_pObject != other.get())
288   Вызывает m_pObject->release()
289   Записывает в m_pObject значение reinterpret_cast<_Class*>(other.get())
290   Вызывает other.detach()
292 Иначе
294   Записывает в m_pObject значение other.get()
295   Вызывает other.reset()
297 Возвращает *this
```

<a id="sym-1839719"></a>

## operator ==

Source/ThirdParty/MetalCPP/Foundation/NSSharedPtr.hpp, строка 301 · function

```
_NS_INLINE bool operator ==(const NS::SharedPtr<_ClassLhs> & lhs,const NS::SharedPtr<_ClassRhs> & rhs)
```

AST · строки 301–304

```
303 Возвращает lhs.get() == rhs.get()
```

<a id="sym-1839720"></a>

## operator !=

Source/ThirdParty/MetalCPP/Foundation/NSSharedPtr.hpp, строка 307 · function

```
_NS_INLINE bool operator !=(const NS::SharedPtr<_ClassLhs> & lhs,const NS::SharedPtr<_ClassRhs> & rhs)
```

AST · строки 307–310

```
309 Возвращает lhs.get() != rhs.get()
```

<a id="sym-1839721"></a>

## NS::_NS_ENUM

Source/ThirdParty/MetalCPP/Foundation/NSString.hpp, строка 36 · function

```
NS::_NS_ENUM(NS::UInteger,StringEncoding)
```

AST с фрагментами · строки 36–63

```
37 Операция — ASCIIStringEncoding = 1, NEXTSTEPStringEncoding = 2, JapaneseEUCStringEncoding = 3, UTF8StringEncoding = 4, ISOLatin1StringEncoding = 5, SymbolStringEncoding = 6, NonLossyASCIIStringEncoding = 7, ShiftJISStringEncoding = 8, ISOLatin2StringEncoding = 9, UnicodeStringEncoding = 10, WindowsCP1251StringEncoding = 11, WindowsCP1252StringEncoding = 12, WindowsCP1253StringEncoding = 13, WindowsCP1254StringEncoding = 14, WindowsCP1250StringEncoding = 15, ISO2022JPStringEncoding = 21, MacOSRomanStringEncoding = 30, UTF16StringEncoding = UnicodeStringEncoding, UTF16BigEndianStringEncoding = 0x90000100, UTF16LittleEndianStringEncoding = 0x94000100, UTF32StringEncoding = 0x8c000100, UTF32BigEndianStringEncoding = 0x98000100, UTF32LittleEndianStringEncoding = 0x9c000100
```

<a id="sym-1839722"></a>

## NS::_NS_OPTIONS

Source/ThirdParty/MetalCPP/Foundation/NSString.hpp, строка 65 · function

```
NS::_NS_OPTIONS(NS::UInteger,StringCompareOptions)
```

AST с фрагментами · строки 65–75

```
66 Операция — CaseInsensitiveSearch = 1, LiteralSearch = 2, BackwardsSearch = 4, AnchoredSearch = 8, NumericSearch = 64, DiacriticInsensitiveSearch = 128, WidthInsensitiveSearch = 256, ForcedOrderingSearch = 512, RegularExpressionSearch = 1024
```

<a id="sym-1839723"></a>

## NS::String::string

Source/ThirdParty/MetalCPP/Foundation/NSString.hpp, строка 82 · prototype

```
String * NS::String::string()
```

[Разбор связанной реализации](symbols-1840.md#sym-1839743)

<a id="sym-1839724"></a>

## NS::String::string

Source/ThirdParty/MetalCPP/Foundation/NSString.hpp, строка 83 · prototype

```
String * NS::String::string(const String * pString)
```

[Разбор связанной реализации](symbols-1840.md#sym-1839744)

<a id="sym-1839725"></a>

## NS::String::string

Source/ThirdParty/MetalCPP/Foundation/NSString.hpp, строка 84 · prototype

```
String * NS::String::string(const char * pString,StringEncoding encoding)
```

[Разбор связанной реализации](symbols-1840.md#sym-1839745)

<a id="sym-1839726"></a>

## NS::String::alloc

Source/ThirdParty/MetalCPP/Foundation/NSString.hpp, строка 86 · prototype

```
String * NS::String::alloc()
```

[Разбор связанной реализации](symbols-1840.md#sym-1839746)

<a id="sym-1839727"></a>

## NS::String::init

Source/ThirdParty/MetalCPP/Foundation/NSString.hpp, строка 87 · prototype

```
String * NS::String::init()
```

[Разбор связанной реализации](symbols-1840.md#sym-1839747)

<a id="sym-1839728"></a>

## NS::String::init

Source/ThirdParty/MetalCPP/Foundation/NSString.hpp, строка 88 · prototype

```
String * NS::String::init(const String * pString)
```

[Разбор связанной реализации](symbols-1840.md#sym-1839748)

<a id="sym-1839729"></a>

## NS::String::init

Source/ThirdParty/MetalCPP/Foundation/NSString.hpp, строка 89 · prototype

```
String * NS::String::init(const char * pString,StringEncoding encoding)
```

[Разбор связанной реализации](symbols-1840.md#sym-1839749)

<a id="sym-1839730"></a>

## NS::String::init

Source/ThirdParty/MetalCPP/Foundation/NSString.hpp, строка 90 · prototype

```
String * NS::String::init(void * pBytes,UInteger len,StringEncoding encoding,bool freeBuffer)
```

[Разбор связанной реализации](symbols-1840.md#sym-1839750)

<a id="sym-1839731"></a>

## NS::String::character

Source/ThirdParty/MetalCPP/Foundation/NSString.hpp, строка 92 · prototype

```
unichar NS::String::character(UInteger index) const
```

[Разбор связанной реализации](symbols-1840.md#sym-1839751)

<a id="sym-1839732"></a>

## NS::String::length

Source/ThirdParty/MetalCPP/Foundation/NSString.hpp, строка 93 · prototype

```
UInteger NS::String::length() const
```

[Разбор связанной реализации](symbols-1840.md#sym-1839752)

<a id="sym-1839733"></a>

## NS::String::cString

Source/ThirdParty/MetalCPP/Foundation/NSString.hpp, строка 95 · prototype

```
const char * NS::String::cString(StringEncoding encoding) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839734"></a>

## NS::String::utf8String

Source/ThirdParty/MetalCPP/Foundation/NSString.hpp, строка 96 · prototype

```
const char * NS::String::utf8String() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839735"></a>

## NS::String::maximumLengthOfBytes

Source/ThirdParty/MetalCPP/Foundation/NSString.hpp, строка 97 · prototype

```
UInteger NS::String::maximumLengthOfBytes(StringEncoding encoding) const
```

[Разбор связанной реализации](symbols-1840.md#sym-1839755)

<a id="sym-1839736"></a>

## NS::String::lengthOfBytes

Source/ThirdParty/MetalCPP/Foundation/NSString.hpp, строка 98 · prototype

```
UInteger NS::String::lengthOfBytes(StringEncoding encoding) const
```

[Разбор связанной реализации](symbols-1840.md#sym-1839756)

<a id="sym-1839737"></a>

## NS::String::isEqualToString

Source/ThirdParty/MetalCPP/Foundation/NSString.hpp, строка 100 · prototype

```
bool NS::String::isEqualToString(const String * pString) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839738"></a>

## NS::String::rangeOfString

Source/ThirdParty/MetalCPP/Foundation/NSString.hpp, строка 101 · prototype

```
Range NS::String::rangeOfString(const String * pString,StringCompareOptions options) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839739"></a>

## NS::String::fileSystemRepresentation

Source/ThirdParty/MetalCPP/Foundation/NSString.hpp, строка 103 · prototype

```
const char * NS::String::fileSystemRepresentation() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839740"></a>

## NS::String::stringByAppendingString

Source/ThirdParty/MetalCPP/Foundation/NSString.hpp, строка 105 · prototype

```
String * NS::String::stringByAppendingString(const String * pString) const
```

[Разбор связанной реализации](symbols-1840.md#sym-1839760)

<a id="sym-1839741"></a>

## NS::String::caseInsensitiveCompare

Source/ThirdParty/MetalCPP/Foundation/NSString.hpp, строка 106 · prototype

```
ComparisonResult NS::String::caseInsensitiveCompare(const String * pString) const
```

[Разбор связанной реализации](symbols-1840.md#sym-1839761)

<a id="sym-1839742"></a>

## NS::MakeConstantString

Source/ThirdParty/MetalCPP/Foundation/NSString.hpp, строка 113 · function

```
const String * NS::MakeConstantString(const char (& str)[_StringLen])
```

AST · строки 113–116

```
115 Возвращает reinterpret_cast<const String*>(__CFStringMakeConstantString(str))
```

<a id="sym-1839743"></a>

## NS::String::string

Source/ThirdParty/MetalCPP/Foundation/NSString.hpp, строка 122 · function

```
_NS_INLINE NS::String * NS::String::string()
```

Границы Ctags · строки 122–125

```
124 Возвращает Object::sendMessage<String*>(_NS_PRIVATE_CLS(NSString), _NS_PRIVATE_SEL(string))
```

<a id="sym-1839744"></a>

## NS::String::string

Source/ThirdParty/MetalCPP/Foundation/NSString.hpp, строка 129 · function

```
_NS_INLINE NS::String * NS::String::string(const String * pString)
```

Границы Ctags · строки 129–132

```
131 Возвращает Object::sendMessage<String*>(_NS_PRIVATE_CLS(NSString), _NS_PRIVATE_SEL(stringWithString_), pString)
```

<a id="sym-1839745"></a>

## NS::String::string

Source/ThirdParty/MetalCPP/Foundation/NSString.hpp, строка 136 · function

```
_NS_INLINE NS::String * NS::String::string(const char * pString,StringEncoding encoding)
```

Границы Ctags · строки 136–139

```
138 Возвращает Object::sendMessage<String*>(_NS_PRIVATE_CLS(NSString), _NS_PRIVATE_SEL(stringWithCString_encoding_), pString, encoding)
```

<a id="sym-1839746"></a>

## NS::String::alloc

Source/ThirdParty/MetalCPP/Foundation/NSString.hpp, строка 143 · function

```
_NS_INLINE NS::String * NS::String::alloc()
```

Границы Ctags · строки 143–146

```
145 Возвращает Object::alloc<String>(_NS_PRIVATE_CLS(NSString))
```

<a id="sym-1839747"></a>

## NS::String::init

Source/ThirdParty/MetalCPP/Foundation/NSString.hpp, строка 150 · function

```
_NS_INLINE NS::String * NS::String::init()
```

Границы Ctags · строки 150–153

```
152 Возвращает Object::init<String>()
```

<a id="sym-1839748"></a>

## NS::String::init

Source/ThirdParty/MetalCPP/Foundation/NSString.hpp, строка 157 · function

```
_NS_INLINE NS::String * NS::String::init(const String * pString)
```

Границы Ctags · строки 157–160

```
159 Возвращает Object::sendMessage<String*>(this, _NS_PRIVATE_SEL(initWithString_), pString)
```

<a id="sym-1839749"></a>

## NS::String::init

Source/ThirdParty/MetalCPP/Foundation/NSString.hpp, строка 164 · function

```
_NS_INLINE NS::String * NS::String::init(const char * pString,StringEncoding encoding)
```

Границы Ctags · строки 164–167

```
166 Возвращает Object::sendMessage<String*>(this, _NS_PRIVATE_SEL(initWithCString_encoding_), pString, encoding)
```

<a id="sym-1839750"></a>

## NS::String::init

Source/ThirdParty/MetalCPP/Foundation/NSString.hpp, строка 171 · function

```
_NS_INLINE NS::String * NS::String::init(void * pBytes,UInteger len,StringEncoding encoding,bool freeBuffer)
```

Границы Ctags · строки 171–174

```
173 Возвращает Object::sendMessage<String*>(this, _NS_PRIVATE_SEL(initWithBytesNoCopy_length_encoding_freeWhenDone_), pBytes, len, encoding, freeBuffer)
```

<a id="sym-1839751"></a>

## NS::String::character

Source/ThirdParty/MetalCPP/Foundation/NSString.hpp, строка 178 · function

```
_NS_INLINE NS::unichar NS::String::character(UInteger index) const
```

Границы Ctags · строки 178–181

```
180 Возвращает Object::sendMessage<unichar>(this, _NS_PRIVATE_SEL(characterAtIndex_), index)
```

<a id="sym-1839752"></a>

## NS::String::length

Source/ThirdParty/MetalCPP/Foundation/NSString.hpp, строка 185 · function

```
_NS_INLINE NS::UInteger NS::String::length() const
```

Границы Ctags · строки 185–188

```
187 Возвращает Object::sendMessage<UInteger>(this, _NS_PRIVATE_SEL(length))
```

<a id="sym-1839753"></a>

## NS::String::cString

Source/ThirdParty/MetalCPP/Foundation/NSString.hpp, строка 192 · function

```
_NS_INLINE const char * NS::String::cString(StringEncoding encoding) const
```

Границы Ctags · строки 192–195

```
194 Возвращает Object::sendMessage<const char*>(this, _NS_PRIVATE_SEL(cStringUsingEncoding_), encoding)
```

<a id="sym-1839754"></a>

## NS::String::utf8String

Source/ThirdParty/MetalCPP/Foundation/NSString.hpp, строка 199 · function

```
_NS_INLINE const char * NS::String::utf8String() const
```

Границы Ctags · строки 199–202

```
201 Возвращает Object::sendMessage<const char*>(this, _NS_PRIVATE_SEL(UTF8String))
```

<a id="sym-1839755"></a>

## NS::String::maximumLengthOfBytes

Source/ThirdParty/MetalCPP/Foundation/NSString.hpp, строка 206 · function

```
_NS_INLINE NS::UInteger NS::String::maximumLengthOfBytes(StringEncoding encoding) const
```

Границы Ctags · строки 206–209

```
208 Возвращает Object::sendMessage<UInteger>(this, _NS_PRIVATE_SEL(maximumLengthOfBytesUsingEncoding_), encoding)
```

<a id="sym-1839756"></a>

## NS::String::lengthOfBytes

Source/ThirdParty/MetalCPP/Foundation/NSString.hpp, строка 213 · function

```
_NS_INLINE NS::UInteger NS::String::lengthOfBytes(StringEncoding encoding) const
```

Границы Ctags · строки 213–216

```
215 Возвращает Object::sendMessage<UInteger>(this, _NS_PRIVATE_SEL(lengthOfBytesUsingEncoding_), encoding)
```

<a id="sym-1839757"></a>

## NS::String::isEqualToString

Source/ThirdParty/MetalCPP/Foundation/NSString.hpp, строка 220 · function

```
_NS_INLINE bool NS::String::isEqualToString(const NS::String * pString) const
```

Границы Ctags · строки 220–223

```
222 Возвращает Object::sendMessage<bool>(this, _NS_PRIVATE_SEL(isEqualToString_), pString)
```

<a id="sym-1839758"></a>

## NS::String::rangeOfString

Source/ThirdParty/MetalCPP/Foundation/NSString.hpp, строка 227 · function

```
_NS_INLINE NS::Range NS::String::rangeOfString(const NS::String * pString,NS::StringCompareOptions options) const
```

Границы Ctags · строки 227–230

```
229 Возвращает Object::sendMessage<Range>(this, _NS_PRIVATE_SEL(rangeOfString_options_), pString, options)
```

<a id="sym-1839759"></a>

## NS::String::fileSystemRepresentation

Source/ThirdParty/MetalCPP/Foundation/NSString.hpp, строка 236 · function

```
_NS_INLINE const char * NS::String::fileSystemRepresentation() const
```

Границы Ctags · строки 236–239

```
238 Возвращает Object::sendMessage<const char*>(this, _NS_PRIVATE_SEL(fileSystemRepresentation))
```

<a id="sym-1839760"></a>

## NS::String::stringByAppendingString

Source/ThirdParty/MetalCPP/Foundation/NSString.hpp, строка 243 · function

```
_NS_INLINE NS::String * NS::String::stringByAppendingString(const String * pString) const
```

Границы Ctags · строки 243–246

```
245 Возвращает Object::sendMessage<NS::String*>(this, _NS_PRIVATE_SEL(stringByAppendingString_), pString)
```

<a id="sym-1839761"></a>

## NS::String::caseInsensitiveCompare

Source/ThirdParty/MetalCPP/Foundation/NSString.hpp, строка 250 · function

```
_NS_INLINE NS::ComparisonResult NS::String::caseInsensitiveCompare(const String * pString) const
```

Границы Ctags · строки 250–253

```
252 Возвращает Object::sendMessage<NS::ComparisonResult>(this, _NS_PRIVATE_SEL(caseInsensitiveCompare_), pString)
```

<a id="sym-1839762"></a>

## NS::URL::fileURLWithPath

Source/ThirdParty/MetalCPP/Foundation/NSURL.hpp, строка 37 · prototype

```
URL * NS::URL::fileURLWithPath(const class String * pPath)
```

[Разбор связанной реализации](symbols-1840.md#sym-1839768)

<a id="sym-1839763"></a>

## NS::URL::alloc

Source/ThirdParty/MetalCPP/Foundation/NSURL.hpp, строка 39 · prototype

```
URL * NS::URL::alloc()
```

[Разбор связанной реализации](symbols-1840.md#sym-1839769)

<a id="sym-1839764"></a>

## NS::URL::init

Source/ThirdParty/MetalCPP/Foundation/NSURL.hpp, строка 40 · prototype

```
URL * NS::URL::init()
```

[Разбор связанной реализации](symbols-1840.md#sym-1839770)

<a id="sym-1839765"></a>

## NS::URL::init

Source/ThirdParty/MetalCPP/Foundation/NSURL.hpp, строка 41 · prototype

```
URL * NS::URL::init(const class String * pString)
```

[Разбор связанной реализации](symbols-1840.md#sym-1839771)

<a id="sym-1839766"></a>

## NS::URL::initFileURLWithPath

Source/ThirdParty/MetalCPP/Foundation/NSURL.hpp, строка 42 · prototype

```
URL * NS::URL::initFileURLWithPath(const class String * pPath)
```

[Разбор связанной реализации](symbols-1840.md#sym-1839772)

<a id="sym-1839767"></a>

## NS::URL::fileSystemRepresentation

Source/ThirdParty/MetalCPP/Foundation/NSURL.hpp, строка 44 · prototype

```
const char * NS::URL::fileSystemRepresentation() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839768"></a>

## NS::URL::fileURLWithPath

Source/ThirdParty/MetalCPP/Foundation/NSURL.hpp, строка 50 · function

```
_NS_INLINE NS::URL * NS::URL::fileURLWithPath(const String * pPath)
```

Границы Ctags · строки 50–53

```
52 Возвращает Object::sendMessage<URL*>(_NS_PRIVATE_CLS(NSURL), _NS_PRIVATE_SEL(fileURLWithPath_), pPath)
```

<a id="sym-1839769"></a>

## NS::URL::alloc

Source/ThirdParty/MetalCPP/Foundation/NSURL.hpp, строка 57 · function

```
_NS_INLINE NS::URL * NS::URL::alloc()
```

Границы Ctags · строки 57–60

```
59 Возвращает Object::alloc<URL>(_NS_PRIVATE_CLS(NSURL))
```

<a id="sym-1839770"></a>

## NS::URL::init

Source/ThirdParty/MetalCPP/Foundation/NSURL.hpp, строка 64 · function

```
_NS_INLINE NS::URL * NS::URL::init()
```

Границы Ctags · строки 64–67

```
66 Возвращает Object::init<URL>()
```

<a id="sym-1839771"></a>

## NS::URL::init

Source/ThirdParty/MetalCPP/Foundation/NSURL.hpp, строка 71 · function

```
_NS_INLINE NS::URL * NS::URL::init(const String * pString)
```

Границы Ctags · строки 71–74

```
73 Возвращает Object::sendMessage<URL*>(this, _NS_PRIVATE_SEL(initWithString_), pString)
```

<a id="sym-1839772"></a>

## NS::URL::initFileURLWithPath

Source/ThirdParty/MetalCPP/Foundation/NSURL.hpp, строка 78 · function

```
_NS_INLINE NS::URL * NS::URL::initFileURLWithPath(const String * pPath)
```

Границы Ctags · строки 78–81

```
80 Возвращает Object::sendMessage<URL*>(this, _NS_PRIVATE_SEL(initFileURLWithPath_), pPath)
```

<a id="sym-1839773"></a>

## NS::URL::fileSystemRepresentation

Source/ThirdParty/MetalCPP/Foundation/NSURL.hpp, строка 85 · function

```
_NS_INLINE const char * NS::URL::fileSystemRepresentation() const
```

Границы Ctags · строки 85–88

```
87 Возвращает Object::sendMessage<const char*>(this, _NS_PRIVATE_SEL(fileSystemRepresentation))
```

<a id="sym-1839774"></a>

## MTL::_MTL_OPTIONS

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 37 · function

```
MTL::_MTL_OPTIONS(NS::UInteger,AccelerationStructureUsage)
```

AST с фрагментами · строки 37–42

```
38 Операция — AccelerationStructureUsageNone = 0, AccelerationStructureUsageRefit = 1, AccelerationStructureUsagePreferFastBuild = 2, AccelerationStructureUsageExtendedLimits = 4
```

<a id="sym-1839775"></a>

## MTL::_MTL_OPTIONS

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 44 · function

```
MTL::_MTL_OPTIONS(uint32_t,AccelerationStructureInstanceOptions)
```

AST с фрагментами · строки 44–50

```
45 Операция — AccelerationStructureInstanceOptionNone = 0, AccelerationStructureInstanceOptionDisableTriangleCulling = 1, AccelerationStructureInstanceOptionTriangleFrontFacingWindingCounterClockwise = 2, AccelerationStructureInstanceOptionOpaque = 4, AccelerationStructureInstanceOptionNonOpaque = 8
```

<a id="sym-1839776"></a>

## MTL::_MTL_ENUM

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 52 · function

```
MTL::_MTL_ENUM(NS::Integer,MatrixLayout)
```

AST с фрагментами · строки 52–55

```
53 Фрагмент с неоднозначным синтаксисом — MatrixLayoutColumnMajor = 0, MatrixLayoutRowMajor = 1,
```

<a id="sym-1839777"></a>

## MTL::AccelerationStructureDescriptor::alloc

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 60 · prototype

```
class:AccelerationStructureDescriptor * MTL::AccelerationStructureDescriptor::alloc()
```

[Разбор связанной реализации](symbols-1841.md#sym-1840027)

<a id="sym-1839778"></a>

## MTL::AccelerationStructureDescriptor::init

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 62 · prototype

```
class:AccelerationStructureDescriptor * MTL::AccelerationStructureDescriptor::init()
```

[Разбор связанной реализации](symbols-1841.md#sym-1840028)

<a id="sym-1839779"></a>

## MTL::AccelerationStructureDescriptor::usage

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 64 · prototype

```
MTL::AccelerationStructureUsage MTL::AccelerationStructureDescriptor::usage() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839780"></a>

## MTL::AccelerationStructureDescriptor::setUsage

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 65 · prototype

```
void MTL::AccelerationStructureDescriptor::setUsage(MTL::AccelerationStructureUsage usage)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839781"></a>

## MTL::AccelerationStructureGeometryDescriptor::alloc

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 71 · prototype

```
class:AccelerationStructureGeometryDescriptor * MTL::AccelerationStructureGeometryDescriptor::alloc()
```

[Разбор связанной реализации](symbols-1841.md#sym-1840031)

<a id="sym-1839782"></a>

## MTL::AccelerationStructureGeometryDescriptor::init

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 73 · prototype

```
class:AccelerationStructureGeometryDescriptor * MTL::AccelerationStructureGeometryDescriptor::init()
```

[Разбор связанной реализации](symbols-1841.md#sym-1840032)

<a id="sym-1839783"></a>

## MTL::AccelerationStructureGeometryDescriptor::intersectionFunctionTableOffset

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 75 · prototype

```
NS::UInteger MTL::AccelerationStructureGeometryDescriptor::intersectionFunctionTableOffset() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839784"></a>

## MTL::AccelerationStructureGeometryDescriptor::setIntersectionFunctionTableOffset

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 76 · prototype

```
void MTL::AccelerationStructureGeometryDescriptor::setIntersectionFunctionTableOffset(NS::UInteger intersectionFunctionTableOffset)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839785"></a>

## MTL::AccelerationStructureGeometryDescriptor::opaque

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 78 · prototype

```
bool MTL::AccelerationStructureGeometryDescriptor::opaque() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839786"></a>

## MTL::AccelerationStructureGeometryDescriptor::setOpaque

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 79 · prototype

```
void MTL::AccelerationStructureGeometryDescriptor::setOpaque(bool opaque)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839787"></a>

## MTL::AccelerationStructureGeometryDescriptor::allowDuplicateIntersectionFunctionInvocation

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 81 · prototype

```
bool MTL::AccelerationStructureGeometryDescriptor::allowDuplicateIntersectionFunctionInvocation() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839788"></a>

## MTL::AccelerationStructureGeometryDescriptor::setAllowDuplicateIntersectionFunctionInvocation

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 82 · prototype

```
void MTL::AccelerationStructureGeometryDescriptor::setAllowDuplicateIntersectionFunctionInvocation(bool allowDuplicateIntersectionFunctionInvocation)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839789"></a>

## MTL::AccelerationStructureGeometryDescriptor::label

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 84 · prototype

```
NS::String * MTL::AccelerationStructureGeometryDescriptor::label() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839790"></a>

## MTL::AccelerationStructureGeometryDescriptor::setLabel

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 85 · prototype

```
void MTL::AccelerationStructureGeometryDescriptor::setLabel(const NS::String * label)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839791"></a>

## MTL::AccelerationStructureGeometryDescriptor::primitiveDataBuffer

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 87 · prototype

```
class:Buffer * MTL::AccelerationStructureGeometryDescriptor::primitiveDataBuffer() const
```

[Разбор связанной реализации](symbols-1841.md#sym-1840041)

<a id="sym-1839792"></a>

## MTL::AccelerationStructureGeometryDescriptor::setPrimitiveDataBuffer

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 88 · prototype

```
void MTL::AccelerationStructureGeometryDescriptor::setPrimitiveDataBuffer(const class Buffer * primitiveDataBuffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839793"></a>

## MTL::AccelerationStructureGeometryDescriptor::primitiveDataBufferOffset

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 90 · prototype

```
NS::UInteger MTL::AccelerationStructureGeometryDescriptor::primitiveDataBufferOffset() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839794"></a>

## MTL::AccelerationStructureGeometryDescriptor::setPrimitiveDataBufferOffset

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 91 · prototype

```
void MTL::AccelerationStructureGeometryDescriptor::setPrimitiveDataBufferOffset(NS::UInteger primitiveDataBufferOffset)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839795"></a>

## MTL::AccelerationStructureGeometryDescriptor::primitiveDataStride

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 93 · prototype

```
NS::UInteger MTL::AccelerationStructureGeometryDescriptor::primitiveDataStride() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839796"></a>

## MTL::AccelerationStructureGeometryDescriptor::setPrimitiveDataStride

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 94 · prototype

```
void MTL::AccelerationStructureGeometryDescriptor::setPrimitiveDataStride(NS::UInteger primitiveDataStride)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839797"></a>

## MTL::AccelerationStructureGeometryDescriptor::primitiveDataElementSize

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 96 · prototype

```
NS::UInteger MTL::AccelerationStructureGeometryDescriptor::primitiveDataElementSize() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839798"></a>

## MTL::AccelerationStructureGeometryDescriptor::setPrimitiveDataElementSize

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 97 · prototype

```
void MTL::AccelerationStructureGeometryDescriptor::setPrimitiveDataElementSize(NS::UInteger primitiveDataElementSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839799"></a>

## MTL::_MTL_ENUM

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 100 · function

```
MTL::_MTL_ENUM(uint32_t,MotionBorderMode)
```

AST с фрагментами · строки 100–103

```
101 Фрагмент с неоднозначным синтаксисом — MotionBorderModeClamp = 0, MotionBorderModeVanish = 1,
```

<a id="sym-1839800"></a>

## MTL::PrimitiveAccelerationStructureDescriptor::alloc

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 108 · prototype

```
class:PrimitiveAccelerationStructureDescriptor * MTL::PrimitiveAccelerationStructureDescriptor::alloc()
```

[Разбор связанной реализации](symbols-1841.md#sym-1840049)

<a id="sym-1839801"></a>

## MTL::PrimitiveAccelerationStructureDescriptor::init

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 110 · prototype

```
class:PrimitiveAccelerationStructureDescriptor * MTL::PrimitiveAccelerationStructureDescriptor::init()
```

[Разбор связанной реализации](symbols-1841.md#sym-1840050)

<a id="sym-1839802"></a>

## MTL::PrimitiveAccelerationStructureDescriptor::geometryDescriptors

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 112 · prototype

```
NS::Array * MTL::PrimitiveAccelerationStructureDescriptor::geometryDescriptors() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839803"></a>

## MTL::PrimitiveAccelerationStructureDescriptor::setGeometryDescriptors

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 113 · prototype

```
void MTL::PrimitiveAccelerationStructureDescriptor::setGeometryDescriptors(const NS::Array * geometryDescriptors)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839804"></a>

## MTL::PrimitiveAccelerationStructureDescriptor::motionStartBorderMode

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 115 · prototype

```
MTL::MotionBorderMode MTL::PrimitiveAccelerationStructureDescriptor::motionStartBorderMode() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839805"></a>

## MTL::PrimitiveAccelerationStructureDescriptor::setMotionStartBorderMode

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 116 · prototype

```
void MTL::PrimitiveAccelerationStructureDescriptor::setMotionStartBorderMode(MTL::MotionBorderMode motionStartBorderMode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839806"></a>

## MTL::PrimitiveAccelerationStructureDescriptor::motionEndBorderMode

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 118 · prototype

```
MTL::MotionBorderMode MTL::PrimitiveAccelerationStructureDescriptor::motionEndBorderMode() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839807"></a>

## MTL::PrimitiveAccelerationStructureDescriptor::setMotionEndBorderMode

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 119 · prototype

```
void MTL::PrimitiveAccelerationStructureDescriptor::setMotionEndBorderMode(MTL::MotionBorderMode motionEndBorderMode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839808"></a>

## MTL::PrimitiveAccelerationStructureDescriptor::motionStartTime

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 121 · prototype

```
float MTL::PrimitiveAccelerationStructureDescriptor::motionStartTime() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839809"></a>

## MTL::PrimitiveAccelerationStructureDescriptor::setMotionStartTime

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 122 · prototype

```
void MTL::PrimitiveAccelerationStructureDescriptor::setMotionStartTime(float motionStartTime)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839810"></a>

## MTL::PrimitiveAccelerationStructureDescriptor::motionEndTime

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 124 · prototype

```
float MTL::PrimitiveAccelerationStructureDescriptor::motionEndTime() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839811"></a>

## MTL::PrimitiveAccelerationStructureDescriptor::setMotionEndTime

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 125 · prototype

```
void MTL::PrimitiveAccelerationStructureDescriptor::setMotionEndTime(float motionEndTime)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839812"></a>

## MTL::PrimitiveAccelerationStructureDescriptor::motionKeyframeCount

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 127 · prototype

```
NS::UInteger MTL::PrimitiveAccelerationStructureDescriptor::motionKeyframeCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839813"></a>

## MTL::PrimitiveAccelerationStructureDescriptor::setMotionKeyframeCount

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 128 · prototype

```
void MTL::PrimitiveAccelerationStructureDescriptor::setMotionKeyframeCount(NS::UInteger motionKeyframeCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839814"></a>

## MTL::PrimitiveAccelerationStructureDescriptor::descriptor

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 130 · prototype

```
MTL::PrimitiveAccelerationStructureDescriptor * MTL::PrimitiveAccelerationStructureDescriptor::descriptor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1839815"></a>

## MTL::AccelerationStructureTriangleGeometryDescriptor::alloc

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 136 · prototype

```
class:AccelerationStructureTriangleGeometryDescriptor * MTL::AccelerationStructureTriangleGeometryDescriptor::alloc()
```

[Разбор связанной реализации](symbols-1841.md#sym-1840064)

<a id="sym-1839816"></a>

## MTL::AccelerationStructureTriangleGeometryDescriptor::init

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 138 · prototype

```
class:AccelerationStructureTriangleGeometryDescriptor * MTL::AccelerationStructureTriangleGeometryDescriptor::init()
```

[Разбор связанной реализации](symbols-1841.md#sym-1840065)

<a id="sym-1839817"></a>

## MTL::AccelerationStructureTriangleGeometryDescriptor::vertexBuffer

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 140 · prototype

```
class:Buffer * MTL::AccelerationStructureTriangleGeometryDescriptor::vertexBuffer() const
```

[Разбор связанной реализации](symbols-1841.md#sym-1840066)

<a id="sym-1839818"></a>

## MTL::AccelerationStructureTriangleGeometryDescriptor::setVertexBuffer

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 141 · prototype

```
void MTL::AccelerationStructureTriangleGeometryDescriptor::setVertexBuffer(const class Buffer * vertexBuffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839819"></a>

## MTL::AccelerationStructureTriangleGeometryDescriptor::vertexBufferOffset

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 143 · prototype

```
NS::UInteger MTL::AccelerationStructureTriangleGeometryDescriptor::vertexBufferOffset() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839820"></a>

## MTL::AccelerationStructureTriangleGeometryDescriptor::setVertexBufferOffset

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 144 · prototype

```
void MTL::AccelerationStructureTriangleGeometryDescriptor::setVertexBufferOffset(NS::UInteger vertexBufferOffset)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839821"></a>

## MTL::AccelerationStructureTriangleGeometryDescriptor::vertexFormat

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 146 · prototype

```
MTL::AttributeFormat MTL::AccelerationStructureTriangleGeometryDescriptor::vertexFormat() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839822"></a>

## MTL::AccelerationStructureTriangleGeometryDescriptor::setVertexFormat

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 147 · prototype

```
void MTL::AccelerationStructureTriangleGeometryDescriptor::setVertexFormat(MTL::AttributeFormat vertexFormat)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839823"></a>

## MTL::AccelerationStructureTriangleGeometryDescriptor::vertexStride

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 149 · prototype

```
NS::UInteger MTL::AccelerationStructureTriangleGeometryDescriptor::vertexStride() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839824"></a>

## MTL::AccelerationStructureTriangleGeometryDescriptor::setVertexStride

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 150 · prototype

```
void MTL::AccelerationStructureTriangleGeometryDescriptor::setVertexStride(NS::UInteger vertexStride)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839825"></a>

## MTL::AccelerationStructureTriangleGeometryDescriptor::indexBuffer

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 152 · prototype

```
class:Buffer * MTL::AccelerationStructureTriangleGeometryDescriptor::indexBuffer() const
```

[Разбор связанной реализации](symbols-1841.md#sym-1840074)

<a id="sym-1839826"></a>

## MTL::AccelerationStructureTriangleGeometryDescriptor::setIndexBuffer

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 153 · prototype

```
void MTL::AccelerationStructureTriangleGeometryDescriptor::setIndexBuffer(const class Buffer * indexBuffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839827"></a>

## MTL::AccelerationStructureTriangleGeometryDescriptor::indexBufferOffset

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 155 · prototype

```
NS::UInteger MTL::AccelerationStructureTriangleGeometryDescriptor::indexBufferOffset() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839828"></a>

## MTL::AccelerationStructureTriangleGeometryDescriptor::setIndexBufferOffset

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 156 · prototype

```
void MTL::AccelerationStructureTriangleGeometryDescriptor::setIndexBufferOffset(NS::UInteger indexBufferOffset)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839829"></a>

## MTL::AccelerationStructureTriangleGeometryDescriptor::indexType

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 158 · prototype

```
MTL::IndexType MTL::AccelerationStructureTriangleGeometryDescriptor::indexType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839830"></a>

## MTL::AccelerationStructureTriangleGeometryDescriptor::setIndexType

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 159 · prototype

```
void MTL::AccelerationStructureTriangleGeometryDescriptor::setIndexType(MTL::IndexType indexType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839831"></a>

## MTL::AccelerationStructureTriangleGeometryDescriptor::triangleCount

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 161 · prototype

```
NS::UInteger MTL::AccelerationStructureTriangleGeometryDescriptor::triangleCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839832"></a>

## MTL::AccelerationStructureTriangleGeometryDescriptor::setTriangleCount

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 162 · prototype

```
void MTL::AccelerationStructureTriangleGeometryDescriptor::setTriangleCount(NS::UInteger triangleCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839833"></a>

## MTL::AccelerationStructureTriangleGeometryDescriptor::transformationMatrixBuffer

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 164 · prototype

```
class:Buffer * MTL::AccelerationStructureTriangleGeometryDescriptor::transformationMatrixBuffer() const
```

[Разбор связанной реализации](symbols-1841.md#sym-1840082)

<a id="sym-1839834"></a>

## MTL::AccelerationStructureTriangleGeometryDescriptor::setTransformationMatrixBuffer

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 165 · prototype

```
void MTL::AccelerationStructureTriangleGeometryDescriptor::setTransformationMatrixBuffer(const class Buffer * transformationMatrixBuffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839835"></a>

## MTL::AccelerationStructureTriangleGeometryDescriptor::transformationMatrixBufferOffset

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 167 · prototype

```
NS::UInteger MTL::AccelerationStructureTriangleGeometryDescriptor::transformationMatrixBufferOffset() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839836"></a>

## MTL::AccelerationStructureTriangleGeometryDescriptor::setTransformationMatrixBufferOffset

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 168 · prototype

```
void MTL::AccelerationStructureTriangleGeometryDescriptor::setTransformationMatrixBufferOffset(NS::UInteger transformationMatrixBufferOffset)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839837"></a>

## MTL::AccelerationStructureTriangleGeometryDescriptor::transformationMatrixLayout

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 170 · prototype

```
MTL::MatrixLayout MTL::AccelerationStructureTriangleGeometryDescriptor::transformationMatrixLayout() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839838"></a>

## MTL::AccelerationStructureTriangleGeometryDescriptor::setTransformationMatrixLayout

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 171 · prototype

```
void MTL::AccelerationStructureTriangleGeometryDescriptor::setTransformationMatrixLayout(MTL::MatrixLayout transformationMatrixLayout)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839839"></a>

## MTL::AccelerationStructureTriangleGeometryDescriptor::descriptor

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 173 · prototype

```
MTL::AccelerationStructureTriangleGeometryDescriptor * MTL::AccelerationStructureTriangleGeometryDescriptor::descriptor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1839840"></a>

## MTL::AccelerationStructureBoundingBoxGeometryDescriptor::alloc

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 179 · prototype

```
class:AccelerationStructureBoundingBoxGeometryDescriptor * MTL::AccelerationStructureBoundingBoxGeometryDescriptor::alloc()
```

[Разбор связанной реализации](symbols-1841.md#sym-1840089)

<a id="sym-1839841"></a>

## MTL::AccelerationStructureBoundingBoxGeometryDescriptor::init

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 181 · prototype

```
class:AccelerationStructureBoundingBoxGeometryDescriptor * MTL::AccelerationStructureBoundingBoxGeometryDescriptor::init()
```

[Разбор связанной реализации](symbols-1841.md#sym-1840090)

<a id="sym-1839842"></a>

## MTL::AccelerationStructureBoundingBoxGeometryDescriptor::boundingBoxBuffer

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 183 · prototype

```
class:Buffer * MTL::AccelerationStructureBoundingBoxGeometryDescriptor::boundingBoxBuffer() const
```

[Разбор связанной реализации](symbols-1841.md#sym-1840091)

<a id="sym-1839843"></a>

## MTL::AccelerationStructureBoundingBoxGeometryDescriptor::setBoundingBoxBuffer

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 184 · prototype

```
void MTL::AccelerationStructureBoundingBoxGeometryDescriptor::setBoundingBoxBuffer(const class Buffer * boundingBoxBuffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839844"></a>

## MTL::AccelerationStructureBoundingBoxGeometryDescriptor::boundingBoxBufferOffset

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 186 · prototype

```
NS::UInteger MTL::AccelerationStructureBoundingBoxGeometryDescriptor::boundingBoxBufferOffset() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839845"></a>

## MTL::AccelerationStructureBoundingBoxGeometryDescriptor::setBoundingBoxBufferOffset

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 187 · prototype

```
void MTL::AccelerationStructureBoundingBoxGeometryDescriptor::setBoundingBoxBufferOffset(NS::UInteger boundingBoxBufferOffset)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839846"></a>

## MTL::AccelerationStructureBoundingBoxGeometryDescriptor::boundingBoxStride

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 189 · prototype

```
NS::UInteger MTL::AccelerationStructureBoundingBoxGeometryDescriptor::boundingBoxStride() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839847"></a>

## MTL::AccelerationStructureBoundingBoxGeometryDescriptor::setBoundingBoxStride

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 190 · prototype

```
void MTL::AccelerationStructureBoundingBoxGeometryDescriptor::setBoundingBoxStride(NS::UInteger boundingBoxStride)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839848"></a>

## MTL::AccelerationStructureBoundingBoxGeometryDescriptor::boundingBoxCount

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 192 · prototype

```
NS::UInteger MTL::AccelerationStructureBoundingBoxGeometryDescriptor::boundingBoxCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839849"></a>

## MTL::AccelerationStructureBoundingBoxGeometryDescriptor::setBoundingBoxCount

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 193 · prototype

```
void MTL::AccelerationStructureBoundingBoxGeometryDescriptor::setBoundingBoxCount(NS::UInteger boundingBoxCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839850"></a>

## MTL::AccelerationStructureBoundingBoxGeometryDescriptor::descriptor

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 195 · prototype

```
MTL::AccelerationStructureBoundingBoxGeometryDescriptor * MTL::AccelerationStructureBoundingBoxGeometryDescriptor::descriptor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1839851"></a>

## MTL::MotionKeyframeData::alloc

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 201 · prototype

```
class:MotionKeyframeData * MTL::MotionKeyframeData::alloc()
```

[Разбор связанной реализации](symbols-1841.md#sym-1840100)

<a id="sym-1839852"></a>

## MTL::MotionKeyframeData::init

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 203 · prototype

```
class:MotionKeyframeData * MTL::MotionKeyframeData::init()
```

[Разбор связанной реализации](symbols-1841.md#sym-1840101)

<a id="sym-1839853"></a>

## MTL::MotionKeyframeData::buffer

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 205 · prototype

```
class:Buffer * MTL::MotionKeyframeData::buffer() const
```

[Разбор связанной реализации](symbols-1841.md#sym-1840102)

<a id="sym-1839854"></a>

## MTL::MotionKeyframeData::setBuffer

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 206 · prototype

```
void MTL::MotionKeyframeData::setBuffer(const class Buffer * buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839855"></a>

## MTL::MotionKeyframeData::offset

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 208 · prototype

```
NS::UInteger MTL::MotionKeyframeData::offset() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839856"></a>

## MTL::MotionKeyframeData::setOffset

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 209 · prototype

```
void MTL::MotionKeyframeData::setOffset(NS::UInteger offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839857"></a>

## MTL::MotionKeyframeData::data

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 211 · prototype

```
MTL::MotionKeyframeData * MTL::MotionKeyframeData::data()
```

Реализация для этой записи пока не установлена.

<a id="sym-1839858"></a>

## MTL::AccelerationStructureMotionTriangleGeometryDescriptor::alloc

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 217 · prototype

```
class:AccelerationStructureMotionTriangleGeometryDescriptor * MTL::AccelerationStructureMotionTriangleGeometryDescriptor::alloc()
```

[Разбор связанной реализации](symbols-1841.md#sym-1840107)

<a id="sym-1839859"></a>

## MTL::AccelerationStructureMotionTriangleGeometryDescriptor::init

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 219 · prototype

```
class:AccelerationStructureMotionTriangleGeometryDescriptor * MTL::AccelerationStructureMotionTriangleGeometryDescriptor::init()
```

[Разбор связанной реализации](symbols-1841.md#sym-1840108)

<a id="sym-1839860"></a>

## MTL::AccelerationStructureMotionTriangleGeometryDescriptor::vertexBuffers

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 221 · prototype

```
NS::Array * MTL::AccelerationStructureMotionTriangleGeometryDescriptor::vertexBuffers() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839861"></a>

## MTL::AccelerationStructureMotionTriangleGeometryDescriptor::setVertexBuffers

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 222 · prototype

```
void MTL::AccelerationStructureMotionTriangleGeometryDescriptor::setVertexBuffers(const NS::Array * vertexBuffers)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839862"></a>

## MTL::AccelerationStructureMotionTriangleGeometryDescriptor::vertexFormat

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 224 · prototype

```
MTL::AttributeFormat MTL::AccelerationStructureMotionTriangleGeometryDescriptor::vertexFormat() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839863"></a>

## MTL::AccelerationStructureMotionTriangleGeometryDescriptor::setVertexFormat

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 225 · prototype

```
void MTL::AccelerationStructureMotionTriangleGeometryDescriptor::setVertexFormat(MTL::AttributeFormat vertexFormat)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839864"></a>

## MTL::AccelerationStructureMotionTriangleGeometryDescriptor::vertexStride

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 227 · prototype

```
NS::UInteger MTL::AccelerationStructureMotionTriangleGeometryDescriptor::vertexStride() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839865"></a>

## MTL::AccelerationStructureMotionTriangleGeometryDescriptor::setVertexStride

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 228 · prototype

```
void MTL::AccelerationStructureMotionTriangleGeometryDescriptor::setVertexStride(NS::UInteger vertexStride)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839866"></a>

## MTL::AccelerationStructureMotionTriangleGeometryDescriptor::indexBuffer

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 230 · prototype

```
class:Buffer * MTL::AccelerationStructureMotionTriangleGeometryDescriptor::indexBuffer() const
```

[Разбор связанной реализации](symbols-1841.md#sym-1840115)

<a id="sym-1839867"></a>

## MTL::AccelerationStructureMotionTriangleGeometryDescriptor::setIndexBuffer

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 231 · prototype

```
void MTL::AccelerationStructureMotionTriangleGeometryDescriptor::setIndexBuffer(const class Buffer * indexBuffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839868"></a>

## MTL::AccelerationStructureMotionTriangleGeometryDescriptor::indexBufferOffset

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 233 · prototype

```
NS::UInteger MTL::AccelerationStructureMotionTriangleGeometryDescriptor::indexBufferOffset() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839869"></a>

## MTL::AccelerationStructureMotionTriangleGeometryDescriptor::setIndexBufferOffset

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 234 · prototype

```
void MTL::AccelerationStructureMotionTriangleGeometryDescriptor::setIndexBufferOffset(NS::UInteger indexBufferOffset)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839870"></a>

## MTL::AccelerationStructureMotionTriangleGeometryDescriptor::indexType

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 236 · prototype

```
MTL::IndexType MTL::AccelerationStructureMotionTriangleGeometryDescriptor::indexType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839871"></a>

## MTL::AccelerationStructureMotionTriangleGeometryDescriptor::setIndexType

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 237 · prototype

```
void MTL::AccelerationStructureMotionTriangleGeometryDescriptor::setIndexType(MTL::IndexType indexType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839872"></a>

## MTL::AccelerationStructureMotionTriangleGeometryDescriptor::triangleCount

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 239 · prototype

```
NS::UInteger MTL::AccelerationStructureMotionTriangleGeometryDescriptor::triangleCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839873"></a>

## MTL::AccelerationStructureMotionTriangleGeometryDescriptor::setTriangleCount

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 240 · prototype

```
void MTL::AccelerationStructureMotionTriangleGeometryDescriptor::setTriangleCount(NS::UInteger triangleCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839874"></a>

## MTL::AccelerationStructureMotionTriangleGeometryDescriptor::transformationMatrixBuffer

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 242 · prototype

```
class:Buffer * MTL::AccelerationStructureMotionTriangleGeometryDescriptor::transformationMatrixBuffer() const
```

[Разбор связанной реализации](symbols-1841.md#sym-1840123)

<a id="sym-1839875"></a>

## MTL::AccelerationStructureMotionTriangleGeometryDescriptor::setTransformationMatrixBuffer

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 243 · prototype

```
void MTL::AccelerationStructureMotionTriangleGeometryDescriptor::setTransformationMatrixBuffer(const class Buffer * transformationMatrixBuffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839876"></a>

## MTL::AccelerationStructureMotionTriangleGeometryDescriptor::transformationMatrixBufferOffset

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 245 · prototype

```
NS::UInteger MTL::AccelerationStructureMotionTriangleGeometryDescriptor::transformationMatrixBufferOffset() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839877"></a>

## MTL::AccelerationStructureMotionTriangleGeometryDescriptor::setTransformationMatrixBufferOffset

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 246 · prototype

```
void MTL::AccelerationStructureMotionTriangleGeometryDescriptor::setTransformationMatrixBufferOffset(NS::UInteger transformationMatrixBufferOffset)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839878"></a>

## MTL::AccelerationStructureMotionTriangleGeometryDescriptor::transformationMatrixLayout

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 248 · prototype

```
MTL::MatrixLayout MTL::AccelerationStructureMotionTriangleGeometryDescriptor::transformationMatrixLayout() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839879"></a>

## MTL::AccelerationStructureMotionTriangleGeometryDescriptor::setTransformationMatrixLayout

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 249 · prototype

```
void MTL::AccelerationStructureMotionTriangleGeometryDescriptor::setTransformationMatrixLayout(MTL::MatrixLayout transformationMatrixLayout)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839880"></a>

## MTL::AccelerationStructureMotionTriangleGeometryDescriptor::descriptor

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 251 · prototype

```
MTL::AccelerationStructureMotionTriangleGeometryDescriptor * MTL::AccelerationStructureMotionTriangleGeometryDescriptor::descriptor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1839881"></a>

## MTL::AccelerationStructureMotionBoundingBoxGeometryDescriptor::alloc

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 257 · prototype

```
class:AccelerationStructureMotionBoundingBoxGeometryDescriptor * MTL::AccelerationStructureMotionBoundingBoxGeometryDescriptor::alloc()
```

[Разбор связанной реализации](symbols-1841.md#sym-1840130)

<a id="sym-1839882"></a>

## MTL::AccelerationStructureMotionBoundingBoxGeometryDescriptor::init

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 259 · prototype

```
class:AccelerationStructureMotionBoundingBoxGeometryDescriptor * MTL::AccelerationStructureMotionBoundingBoxGeometryDescriptor::init()
```

[Разбор связанной реализации](symbols-1841.md#sym-1840131)

<a id="sym-1839883"></a>

## MTL::AccelerationStructureMotionBoundingBoxGeometryDescriptor::boundingBoxBuffers

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 261 · prototype

```
NS::Array * MTL::AccelerationStructureMotionBoundingBoxGeometryDescriptor::boundingBoxBuffers() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839884"></a>

## MTL::AccelerationStructureMotionBoundingBoxGeometryDescriptor::setBoundingBoxBuffers

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 262 · prototype

```
void MTL::AccelerationStructureMotionBoundingBoxGeometryDescriptor::setBoundingBoxBuffers(const NS::Array * boundingBoxBuffers)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839885"></a>

## MTL::AccelerationStructureMotionBoundingBoxGeometryDescriptor::boundingBoxStride

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 264 · prototype

```
NS::UInteger MTL::AccelerationStructureMotionBoundingBoxGeometryDescriptor::boundingBoxStride() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839886"></a>

## MTL::AccelerationStructureMotionBoundingBoxGeometryDescriptor::setBoundingBoxStride

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 265 · prototype

```
void MTL::AccelerationStructureMotionBoundingBoxGeometryDescriptor::setBoundingBoxStride(NS::UInteger boundingBoxStride)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839887"></a>

## MTL::AccelerationStructureMotionBoundingBoxGeometryDescriptor::boundingBoxCount

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 267 · prototype

```
NS::UInteger MTL::AccelerationStructureMotionBoundingBoxGeometryDescriptor::boundingBoxCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839888"></a>

## MTL::AccelerationStructureMotionBoundingBoxGeometryDescriptor::setBoundingBoxCount

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 268 · prototype

```
void MTL::AccelerationStructureMotionBoundingBoxGeometryDescriptor::setBoundingBoxCount(NS::UInteger boundingBoxCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839889"></a>

## MTL::AccelerationStructureMotionBoundingBoxGeometryDescriptor::descriptor

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 270 · prototype

```
MTL::AccelerationStructureMotionBoundingBoxGeometryDescriptor * MTL::AccelerationStructureMotionBoundingBoxGeometryDescriptor::descriptor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1839890"></a>

## MTL::_MTL_ENUM

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 273 · function

```
MTL::_MTL_ENUM(NS::Integer,CurveType)
```

AST с фрагментами · строки 273–276

```
274 Фрагмент с неоднозначным синтаксисом — CurveTypeRound = 0, CurveTypeFlat = 1,
```

<a id="sym-1839891"></a>

## MTL::_MTL_ENUM

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 278 · function

```
MTL::_MTL_ENUM(NS::Integer,CurveBasis)
```

AST с фрагментами · строки 278–283

```
279 Операция — CurveBasisBSpline = 0, CurveBasisCatmullRom = 1, CurveBasisLinear = 2, CurveBasisBezier = 3
```

<a id="sym-1839892"></a>

## MTL::_MTL_ENUM

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 285 · function

```
MTL::_MTL_ENUM(NS::Integer,CurveEndCaps)
```

AST с фрагментами · строки 285–289

```
286 Операция — CurveEndCapsNone = 0, CurveEndCapsDisk = 1, CurveEndCapsSphere = 2
```

<a id="sym-1839893"></a>

## MTL::AccelerationStructureCurveGeometryDescriptor::alloc

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 294 · prototype

```
class:AccelerationStructureCurveGeometryDescriptor * MTL::AccelerationStructureCurveGeometryDescriptor::alloc()
```

[Разбор связанной реализации](symbols-1841.md#sym-1840139)

<a id="sym-1839894"></a>

## MTL::AccelerationStructureCurveGeometryDescriptor::init

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 296 · prototype

```
class:AccelerationStructureCurveGeometryDescriptor * MTL::AccelerationStructureCurveGeometryDescriptor::init()
```

[Разбор связанной реализации](symbols-1841.md#sym-1840140)

<a id="sym-1839895"></a>

## MTL::AccelerationStructureCurveGeometryDescriptor::controlPointBuffer

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 298 · prototype

```
class:Buffer * MTL::AccelerationStructureCurveGeometryDescriptor::controlPointBuffer() const
```

[Разбор связанной реализации](symbols-1841.md#sym-1840141)

<a id="sym-1839896"></a>

## MTL::AccelerationStructureCurveGeometryDescriptor::setControlPointBuffer

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 299 · prototype

```
void MTL::AccelerationStructureCurveGeometryDescriptor::setControlPointBuffer(const class Buffer * controlPointBuffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839897"></a>

## MTL::AccelerationStructureCurveGeometryDescriptor::controlPointBufferOffset

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 301 · prototype

```
NS::UInteger MTL::AccelerationStructureCurveGeometryDescriptor::controlPointBufferOffset() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839898"></a>

## MTL::AccelerationStructureCurveGeometryDescriptor::setControlPointBufferOffset

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 302 · prototype

```
void MTL::AccelerationStructureCurveGeometryDescriptor::setControlPointBufferOffset(NS::UInteger controlPointBufferOffset)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839899"></a>

## MTL::AccelerationStructureCurveGeometryDescriptor::controlPointCount

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 304 · prototype

```
NS::UInteger MTL::AccelerationStructureCurveGeometryDescriptor::controlPointCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839900"></a>

## MTL::AccelerationStructureCurveGeometryDescriptor::setControlPointCount

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 305 · prototype

```
void MTL::AccelerationStructureCurveGeometryDescriptor::setControlPointCount(NS::UInteger controlPointCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839901"></a>

## MTL::AccelerationStructureCurveGeometryDescriptor::controlPointStride

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 307 · prototype

```
NS::UInteger MTL::AccelerationStructureCurveGeometryDescriptor::controlPointStride() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839902"></a>

## MTL::AccelerationStructureCurveGeometryDescriptor::setControlPointStride

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 308 · prototype

```
void MTL::AccelerationStructureCurveGeometryDescriptor::setControlPointStride(NS::UInteger controlPointStride)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839903"></a>

## MTL::AccelerationStructureCurveGeometryDescriptor::controlPointFormat

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 310 · prototype

```
MTL::AttributeFormat MTL::AccelerationStructureCurveGeometryDescriptor::controlPointFormat() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839904"></a>

## MTL::AccelerationStructureCurveGeometryDescriptor::setControlPointFormat

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 311 · prototype

```
void MTL::AccelerationStructureCurveGeometryDescriptor::setControlPointFormat(MTL::AttributeFormat controlPointFormat)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839905"></a>

## MTL::AccelerationStructureCurveGeometryDescriptor::radiusBuffer

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 313 · prototype

```
class:Buffer * MTL::AccelerationStructureCurveGeometryDescriptor::radiusBuffer() const
```

[Разбор связанной реализации](symbols-1841.md#sym-1840151)

<a id="sym-1839906"></a>

## MTL::AccelerationStructureCurveGeometryDescriptor::setRadiusBuffer

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 314 · prototype

```
void MTL::AccelerationStructureCurveGeometryDescriptor::setRadiusBuffer(const class Buffer * radiusBuffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839907"></a>

## MTL::AccelerationStructureCurveGeometryDescriptor::radiusBufferOffset

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 316 · prototype

```
NS::UInteger MTL::AccelerationStructureCurveGeometryDescriptor::radiusBufferOffset() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839908"></a>

## MTL::AccelerationStructureCurveGeometryDescriptor::setRadiusBufferOffset

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 317 · prototype

```
void MTL::AccelerationStructureCurveGeometryDescriptor::setRadiusBufferOffset(NS::UInteger radiusBufferOffset)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839909"></a>

## MTL::AccelerationStructureCurveGeometryDescriptor::radiusFormat

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 319 · prototype

```
MTL::AttributeFormat MTL::AccelerationStructureCurveGeometryDescriptor::radiusFormat() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839910"></a>

## MTL::AccelerationStructureCurveGeometryDescriptor::setRadiusFormat

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 320 · prototype

```
void MTL::AccelerationStructureCurveGeometryDescriptor::setRadiusFormat(MTL::AttributeFormat radiusFormat)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839911"></a>

## MTL::AccelerationStructureCurveGeometryDescriptor::radiusStride

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 322 · prototype

```
NS::UInteger MTL::AccelerationStructureCurveGeometryDescriptor::radiusStride() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839912"></a>

## MTL::AccelerationStructureCurveGeometryDescriptor::setRadiusStride

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 323 · prototype

```
void MTL::AccelerationStructureCurveGeometryDescriptor::setRadiusStride(NS::UInteger radiusStride)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839913"></a>

## MTL::AccelerationStructureCurveGeometryDescriptor::indexBuffer

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 325 · prototype

```
class:Buffer * MTL::AccelerationStructureCurveGeometryDescriptor::indexBuffer() const
```

[Разбор связанной реализации](symbols-1841.md#sym-1840159)

<a id="sym-1839914"></a>

## MTL::AccelerationStructureCurveGeometryDescriptor::setIndexBuffer

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 326 · prototype

```
void MTL::AccelerationStructureCurveGeometryDescriptor::setIndexBuffer(const class Buffer * indexBuffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839915"></a>

## MTL::AccelerationStructureCurveGeometryDescriptor::indexBufferOffset

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 328 · prototype

```
NS::UInteger MTL::AccelerationStructureCurveGeometryDescriptor::indexBufferOffset() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839916"></a>

## MTL::AccelerationStructureCurveGeometryDescriptor::setIndexBufferOffset

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 329 · prototype

```
void MTL::AccelerationStructureCurveGeometryDescriptor::setIndexBufferOffset(NS::UInteger indexBufferOffset)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839917"></a>

## MTL::AccelerationStructureCurveGeometryDescriptor::indexType

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 331 · prototype

```
MTL::IndexType MTL::AccelerationStructureCurveGeometryDescriptor::indexType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839918"></a>

## MTL::AccelerationStructureCurveGeometryDescriptor::setIndexType

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 332 · prototype

```
void MTL::AccelerationStructureCurveGeometryDescriptor::setIndexType(MTL::IndexType indexType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839919"></a>

## MTL::AccelerationStructureCurveGeometryDescriptor::segmentCount

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 334 · prototype

```
NS::UInteger MTL::AccelerationStructureCurveGeometryDescriptor::segmentCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839920"></a>

## MTL::AccelerationStructureCurveGeometryDescriptor::setSegmentCount

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 335 · prototype

```
void MTL::AccelerationStructureCurveGeometryDescriptor::setSegmentCount(NS::UInteger segmentCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839921"></a>

## MTL::AccelerationStructureCurveGeometryDescriptor::segmentControlPointCount

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 337 · prototype

```
NS::UInteger MTL::AccelerationStructureCurveGeometryDescriptor::segmentControlPointCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839922"></a>

## MTL::AccelerationStructureCurveGeometryDescriptor::setSegmentControlPointCount

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 338 · prototype

```
void MTL::AccelerationStructureCurveGeometryDescriptor::setSegmentControlPointCount(NS::UInteger segmentControlPointCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839923"></a>

## MTL::AccelerationStructureCurveGeometryDescriptor::curveType

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 340 · prototype

```
MTL::CurveType MTL::AccelerationStructureCurveGeometryDescriptor::curveType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839924"></a>

## MTL::AccelerationStructureCurveGeometryDescriptor::setCurveType

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 341 · prototype

```
void MTL::AccelerationStructureCurveGeometryDescriptor::setCurveType(MTL::CurveType curveType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839925"></a>

## MTL::AccelerationStructureCurveGeometryDescriptor::curveBasis

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 343 · prototype

```
MTL::CurveBasis MTL::AccelerationStructureCurveGeometryDescriptor::curveBasis() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839926"></a>

## MTL::AccelerationStructureCurveGeometryDescriptor::setCurveBasis

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 344 · prototype

```
void MTL::AccelerationStructureCurveGeometryDescriptor::setCurveBasis(MTL::CurveBasis curveBasis)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839927"></a>

## MTL::AccelerationStructureCurveGeometryDescriptor::curveEndCaps

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 346 · prototype

```
MTL::CurveEndCaps MTL::AccelerationStructureCurveGeometryDescriptor::curveEndCaps() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839928"></a>

## MTL::AccelerationStructureCurveGeometryDescriptor::setCurveEndCaps

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 347 · prototype

```
void MTL::AccelerationStructureCurveGeometryDescriptor::setCurveEndCaps(MTL::CurveEndCaps curveEndCaps)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839929"></a>

## MTL::AccelerationStructureCurveGeometryDescriptor::descriptor

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 349 · prototype

```
MTL::AccelerationStructureCurveGeometryDescriptor * MTL::AccelerationStructureCurveGeometryDescriptor::descriptor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1839930"></a>

## MTL::AccelerationStructureMotionCurveGeometryDescriptor::alloc

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 355 · prototype

```
class:AccelerationStructureMotionCurveGeometryDescriptor * MTL::AccelerationStructureMotionCurveGeometryDescriptor::alloc()
```

[Разбор связанной реализации](symbols-1841.md#sym-1840176)

<a id="sym-1839931"></a>

## MTL::AccelerationStructureMotionCurveGeometryDescriptor::init

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 357 · prototype

```
class:AccelerationStructureMotionCurveGeometryDescriptor * MTL::AccelerationStructureMotionCurveGeometryDescriptor::init()
```

[Разбор связанной реализации](symbols-1841.md#sym-1840177)

<a id="sym-1839932"></a>

## MTL::AccelerationStructureMotionCurveGeometryDescriptor::controlPointBuffers

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 359 · prototype

```
NS::Array * MTL::AccelerationStructureMotionCurveGeometryDescriptor::controlPointBuffers() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839933"></a>

## MTL::AccelerationStructureMotionCurveGeometryDescriptor::setControlPointBuffers

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 360 · prototype

```
void MTL::AccelerationStructureMotionCurveGeometryDescriptor::setControlPointBuffers(const NS::Array * controlPointBuffers)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839934"></a>

## MTL::AccelerationStructureMotionCurveGeometryDescriptor::controlPointCount

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 362 · prototype

```
NS::UInteger MTL::AccelerationStructureMotionCurveGeometryDescriptor::controlPointCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839935"></a>

## MTL::AccelerationStructureMotionCurveGeometryDescriptor::setControlPointCount

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 363 · prototype

```
void MTL::AccelerationStructureMotionCurveGeometryDescriptor::setControlPointCount(NS::UInteger controlPointCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839936"></a>

## MTL::AccelerationStructureMotionCurveGeometryDescriptor::controlPointStride

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 365 · prototype

```
NS::UInteger MTL::AccelerationStructureMotionCurveGeometryDescriptor::controlPointStride() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839937"></a>

## MTL::AccelerationStructureMotionCurveGeometryDescriptor::setControlPointStride

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 366 · prototype

```
void MTL::AccelerationStructureMotionCurveGeometryDescriptor::setControlPointStride(NS::UInteger controlPointStride)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839938"></a>

## MTL::AccelerationStructureMotionCurveGeometryDescriptor::controlPointFormat

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 368 · prototype

```
MTL::AttributeFormat MTL::AccelerationStructureMotionCurveGeometryDescriptor::controlPointFormat() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839939"></a>

## MTL::AccelerationStructureMotionCurveGeometryDescriptor::setControlPointFormat

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 369 · prototype

```
void MTL::AccelerationStructureMotionCurveGeometryDescriptor::setControlPointFormat(MTL::AttributeFormat controlPointFormat)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839940"></a>

## MTL::AccelerationStructureMotionCurveGeometryDescriptor::radiusBuffers

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 371 · prototype

```
NS::Array * MTL::AccelerationStructureMotionCurveGeometryDescriptor::radiusBuffers() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839941"></a>

## MTL::AccelerationStructureMotionCurveGeometryDescriptor::setRadiusBuffers

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 372 · prototype

```
void MTL::AccelerationStructureMotionCurveGeometryDescriptor::setRadiusBuffers(const NS::Array * radiusBuffers)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839942"></a>

## MTL::AccelerationStructureMotionCurveGeometryDescriptor::radiusFormat

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 374 · prototype

```
MTL::AttributeFormat MTL::AccelerationStructureMotionCurveGeometryDescriptor::radiusFormat() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839943"></a>

## MTL::AccelerationStructureMotionCurveGeometryDescriptor::setRadiusFormat

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 375 · prototype

```
void MTL::AccelerationStructureMotionCurveGeometryDescriptor::setRadiusFormat(MTL::AttributeFormat radiusFormat)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839944"></a>

## MTL::AccelerationStructureMotionCurveGeometryDescriptor::radiusStride

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 377 · prototype

```
NS::UInteger MTL::AccelerationStructureMotionCurveGeometryDescriptor::radiusStride() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839945"></a>

## MTL::AccelerationStructureMotionCurveGeometryDescriptor::setRadiusStride

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 378 · prototype

```
void MTL::AccelerationStructureMotionCurveGeometryDescriptor::setRadiusStride(NS::UInteger radiusStride)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839946"></a>

## MTL::AccelerationStructureMotionCurveGeometryDescriptor::indexBuffer

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 380 · prototype

```
class:Buffer * MTL::AccelerationStructureMotionCurveGeometryDescriptor::indexBuffer() const
```

[Разбор связанной реализации](symbols-1841.md#sym-1840192)

<a id="sym-1839947"></a>

## MTL::AccelerationStructureMotionCurveGeometryDescriptor::setIndexBuffer

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 381 · prototype

```
void MTL::AccelerationStructureMotionCurveGeometryDescriptor::setIndexBuffer(const class Buffer * indexBuffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839948"></a>

## MTL::AccelerationStructureMotionCurveGeometryDescriptor::indexBufferOffset

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 383 · prototype

```
NS::UInteger MTL::AccelerationStructureMotionCurveGeometryDescriptor::indexBufferOffset() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839949"></a>

## MTL::AccelerationStructureMotionCurveGeometryDescriptor::setIndexBufferOffset

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 384 · prototype

```
void MTL::AccelerationStructureMotionCurveGeometryDescriptor::setIndexBufferOffset(NS::UInteger indexBufferOffset)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839950"></a>

## MTL::AccelerationStructureMotionCurveGeometryDescriptor::indexType

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 386 · prototype

```
MTL::IndexType MTL::AccelerationStructureMotionCurveGeometryDescriptor::indexType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839951"></a>

## MTL::AccelerationStructureMotionCurveGeometryDescriptor::setIndexType

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 387 · prototype

```
void MTL::AccelerationStructureMotionCurveGeometryDescriptor::setIndexType(MTL::IndexType indexType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839952"></a>

## MTL::AccelerationStructureMotionCurveGeometryDescriptor::segmentCount

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 389 · prototype

```
NS::UInteger MTL::AccelerationStructureMotionCurveGeometryDescriptor::segmentCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839953"></a>

## MTL::AccelerationStructureMotionCurveGeometryDescriptor::setSegmentCount

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 390 · prototype

```
void MTL::AccelerationStructureMotionCurveGeometryDescriptor::setSegmentCount(NS::UInteger segmentCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839954"></a>

## MTL::AccelerationStructureMotionCurveGeometryDescriptor::segmentControlPointCount

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 392 · prototype

```
NS::UInteger MTL::AccelerationStructureMotionCurveGeometryDescriptor::segmentControlPointCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839955"></a>

## MTL::AccelerationStructureMotionCurveGeometryDescriptor::setSegmentControlPointCount

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 393 · prototype

```
void MTL::AccelerationStructureMotionCurveGeometryDescriptor::setSegmentControlPointCount(NS::UInteger segmentControlPointCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839956"></a>

## MTL::AccelerationStructureMotionCurveGeometryDescriptor::curveType

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 395 · prototype

```
MTL::CurveType MTL::AccelerationStructureMotionCurveGeometryDescriptor::curveType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839957"></a>

## MTL::AccelerationStructureMotionCurveGeometryDescriptor::setCurveType

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 396 · prototype

```
void MTL::AccelerationStructureMotionCurveGeometryDescriptor::setCurveType(MTL::CurveType curveType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839958"></a>

## MTL::AccelerationStructureMotionCurveGeometryDescriptor::curveBasis

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 398 · prototype

```
MTL::CurveBasis MTL::AccelerationStructureMotionCurveGeometryDescriptor::curveBasis() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839959"></a>

## MTL::AccelerationStructureMotionCurveGeometryDescriptor::setCurveBasis

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 399 · prototype

```
void MTL::AccelerationStructureMotionCurveGeometryDescriptor::setCurveBasis(MTL::CurveBasis curveBasis)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839960"></a>

## MTL::AccelerationStructureMotionCurveGeometryDescriptor::curveEndCaps

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 401 · prototype

```
MTL::CurveEndCaps MTL::AccelerationStructureMotionCurveGeometryDescriptor::curveEndCaps() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839961"></a>

## MTL::AccelerationStructureMotionCurveGeometryDescriptor::setCurveEndCaps

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 402 · prototype

```
void MTL::AccelerationStructureMotionCurveGeometryDescriptor::setCurveEndCaps(MTL::CurveEndCaps curveEndCaps)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839962"></a>

## MTL::AccelerationStructureMotionCurveGeometryDescriptor::descriptor

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 404 · prototype

```
MTL::AccelerationStructureMotionCurveGeometryDescriptor * MTL::AccelerationStructureMotionCurveGeometryDescriptor::descriptor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1839963"></a>

## MTL::_MTL_ENUM

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 426 · function

```
MTL::_MTL_ENUM(NS::UInteger,AccelerationStructureInstanceDescriptorType)
```

AST с фрагментами · строки 426–432

```
427 Операция — AccelerationStructureInstanceDescriptorTypeDefault = 0, AccelerationStructureInstanceDescriptorTypeUserID = 1, AccelerationStructureInstanceDescriptorTypeMotion = 2, AccelerationStructureInstanceDescriptorTypeIndirect = 3, AccelerationStructureInstanceDescriptorTypeIndirectMotion = 4
```

<a id="sym-1839964"></a>

## MTL::_MTL_ENUM

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 474 · function

```
MTL::_MTL_ENUM(NS::Integer,TransformType)
```

AST с фрагментами · строки 474–477

```
475 Фрагмент с неоднозначным синтаксисом — TransformTypePackedFloat4x3 = 0, TransformTypeComponent = 1,
```

<a id="sym-1839965"></a>

## MTL::InstanceAccelerationStructureDescriptor::alloc

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 482 · prototype

```
class:InstanceAccelerationStructureDescriptor * MTL::InstanceAccelerationStructureDescriptor::alloc()
```

[Разбор связанной реализации](symbols-1841.md#sym-1840209)

<a id="sym-1839966"></a>

## MTL::InstanceAccelerationStructureDescriptor::init

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 484 · prototype

```
class:InstanceAccelerationStructureDescriptor * MTL::InstanceAccelerationStructureDescriptor::init()
```

[Разбор связанной реализации](symbols-1841.md#sym-1840210)

<a id="sym-1839967"></a>

## MTL::InstanceAccelerationStructureDescriptor::instanceDescriptorBuffer

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 486 · prototype

```
class:Buffer * MTL::InstanceAccelerationStructureDescriptor::instanceDescriptorBuffer() const
```

[Разбор связанной реализации](symbols-1841.md#sym-1840211)

<a id="sym-1839968"></a>

## MTL::InstanceAccelerationStructureDescriptor::setInstanceDescriptorBuffer

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 487 · prototype

```
void MTL::InstanceAccelerationStructureDescriptor::setInstanceDescriptorBuffer(const class Buffer * instanceDescriptorBuffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839969"></a>

## MTL::InstanceAccelerationStructureDescriptor::instanceDescriptorBufferOffset

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 489 · prototype

```
NS::UInteger MTL::InstanceAccelerationStructureDescriptor::instanceDescriptorBufferOffset() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839970"></a>

## MTL::InstanceAccelerationStructureDescriptor::setInstanceDescriptorBufferOffset

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 490 · prototype

```
void MTL::InstanceAccelerationStructureDescriptor::setInstanceDescriptorBufferOffset(NS::UInteger instanceDescriptorBufferOffset)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839971"></a>

## MTL::InstanceAccelerationStructureDescriptor::instanceDescriptorStride

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 492 · prototype

```
NS::UInteger MTL::InstanceAccelerationStructureDescriptor::instanceDescriptorStride() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839972"></a>

## MTL::InstanceAccelerationStructureDescriptor::setInstanceDescriptorStride

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 493 · prototype

```
void MTL::InstanceAccelerationStructureDescriptor::setInstanceDescriptorStride(NS::UInteger instanceDescriptorStride)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839973"></a>

## MTL::InstanceAccelerationStructureDescriptor::instanceCount

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 495 · prototype

```
NS::UInteger MTL::InstanceAccelerationStructureDescriptor::instanceCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839974"></a>

## MTL::InstanceAccelerationStructureDescriptor::setInstanceCount

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 496 · prototype

```
void MTL::InstanceAccelerationStructureDescriptor::setInstanceCount(NS::UInteger instanceCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839975"></a>

## MTL::InstanceAccelerationStructureDescriptor::instancedAccelerationStructures

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 498 · prototype

```
NS::Array * MTL::InstanceAccelerationStructureDescriptor::instancedAccelerationStructures() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839976"></a>

## MTL::InstanceAccelerationStructureDescriptor::setInstancedAccelerationStructures

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 499 · prototype

```
void MTL::InstanceAccelerationStructureDescriptor::setInstancedAccelerationStructures(const NS::Array * instancedAccelerationStructures)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839977"></a>

## MTL::InstanceAccelerationStructureDescriptor::instanceDescriptorType

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 501 · prototype

```
MTL::AccelerationStructureInstanceDescriptorType MTL::InstanceAccelerationStructureDescriptor::instanceDescriptorType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839978"></a>

## MTL::InstanceAccelerationStructureDescriptor::setInstanceDescriptorType

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 502 · prototype

```
void MTL::InstanceAccelerationStructureDescriptor::setInstanceDescriptorType(MTL::AccelerationStructureInstanceDescriptorType instanceDescriptorType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839979"></a>

## MTL::InstanceAccelerationStructureDescriptor::motionTransformBuffer

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 504 · prototype

```
class:Buffer * MTL::InstanceAccelerationStructureDescriptor::motionTransformBuffer() const
```

[Разбор связанной реализации](symbols-1841.md#sym-1840223)

<a id="sym-1839980"></a>

## MTL::InstanceAccelerationStructureDescriptor::setMotionTransformBuffer

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 505 · prototype

```
void MTL::InstanceAccelerationStructureDescriptor::setMotionTransformBuffer(const class Buffer * motionTransformBuffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839981"></a>

## MTL::InstanceAccelerationStructureDescriptor::motionTransformBufferOffset

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 507 · prototype

```
NS::UInteger MTL::InstanceAccelerationStructureDescriptor::motionTransformBufferOffset() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839982"></a>

## MTL::InstanceAccelerationStructureDescriptor::setMotionTransformBufferOffset

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 508 · prototype

```
void MTL::InstanceAccelerationStructureDescriptor::setMotionTransformBufferOffset(NS::UInteger motionTransformBufferOffset)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839983"></a>

## MTL::InstanceAccelerationStructureDescriptor::motionTransformCount

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 510 · prototype

```
NS::UInteger MTL::InstanceAccelerationStructureDescriptor::motionTransformCount() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839984"></a>

## MTL::InstanceAccelerationStructureDescriptor::setMotionTransformCount

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 511 · prototype

```
void MTL::InstanceAccelerationStructureDescriptor::setMotionTransformCount(NS::UInteger motionTransformCount)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839985"></a>

## MTL::InstanceAccelerationStructureDescriptor::instanceTransformationMatrixLayout

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 513 · prototype

```
MTL::MatrixLayout MTL::InstanceAccelerationStructureDescriptor::instanceTransformationMatrixLayout() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839986"></a>

## MTL::InstanceAccelerationStructureDescriptor::setInstanceTransformationMatrixLayout

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 514 · prototype

```
void MTL::InstanceAccelerationStructureDescriptor::setInstanceTransformationMatrixLayout(MTL::MatrixLayout instanceTransformationMatrixLayout)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839987"></a>

## MTL::InstanceAccelerationStructureDescriptor::motionTransformType

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 516 · prototype

```
MTL::TransformType MTL::InstanceAccelerationStructureDescriptor::motionTransformType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839988"></a>

## MTL::InstanceAccelerationStructureDescriptor::setMotionTransformType

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 517 · prototype

```
void MTL::InstanceAccelerationStructureDescriptor::setMotionTransformType(MTL::TransformType motionTransformType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839989"></a>

## MTL::InstanceAccelerationStructureDescriptor::motionTransformStride

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 519 · prototype

```
NS::UInteger MTL::InstanceAccelerationStructureDescriptor::motionTransformStride() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839990"></a>

## MTL::InstanceAccelerationStructureDescriptor::setMotionTransformStride

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 520 · prototype

```
void MTL::InstanceAccelerationStructureDescriptor::setMotionTransformStride(NS::UInteger motionTransformStride)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839991"></a>

## MTL::InstanceAccelerationStructureDescriptor::descriptor

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 522 · prototype

```
MTL::InstanceAccelerationStructureDescriptor * MTL::InstanceAccelerationStructureDescriptor::descriptor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1839992"></a>

## MTL::IndirectInstanceAccelerationStructureDescriptor::alloc

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 528 · prototype

```
class:IndirectInstanceAccelerationStructureDescriptor * MTL::IndirectInstanceAccelerationStructureDescriptor::alloc()
```

[Разбор связанной реализации](symbols-1841.md#sym-1840236)

<a id="sym-1839993"></a>

## MTL::IndirectInstanceAccelerationStructureDescriptor::init

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 530 · prototype

```
class:IndirectInstanceAccelerationStructureDescriptor * MTL::IndirectInstanceAccelerationStructureDescriptor::init()
```

[Разбор связанной реализации](symbols-1841.md#sym-1840237)

<a id="sym-1839994"></a>

## MTL::IndirectInstanceAccelerationStructureDescriptor::instanceDescriptorBuffer

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 532 · prototype

```
class:Buffer * MTL::IndirectInstanceAccelerationStructureDescriptor::instanceDescriptorBuffer() const
```

[Разбор связанной реализации](symbols-1841.md#sym-1840238)

<a id="sym-1839995"></a>

## MTL::IndirectInstanceAccelerationStructureDescriptor::setInstanceDescriptorBuffer

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 533 · prototype

```
void MTL::IndirectInstanceAccelerationStructureDescriptor::setInstanceDescriptorBuffer(const class Buffer * instanceDescriptorBuffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839996"></a>

## MTL::IndirectInstanceAccelerationStructureDescriptor::instanceDescriptorBufferOffset

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 535 · prototype

```
NS::UInteger MTL::IndirectInstanceAccelerationStructureDescriptor::instanceDescriptorBufferOffset() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839997"></a>

## MTL::IndirectInstanceAccelerationStructureDescriptor::setInstanceDescriptorBufferOffset

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 536 · prototype

```
void MTL::IndirectInstanceAccelerationStructureDescriptor::setInstanceDescriptorBufferOffset(NS::UInteger instanceDescriptorBufferOffset)
```

Реализация для этой записи пока не установлена.

<a id="sym-1839998"></a>

## MTL::IndirectInstanceAccelerationStructureDescriptor::instanceDescriptorStride

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 538 · prototype

```
NS::UInteger MTL::IndirectInstanceAccelerationStructureDescriptor::instanceDescriptorStride() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1839999"></a>

## MTL::IndirectInstanceAccelerationStructureDescriptor::setInstanceDescriptorStride

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 539 · prototype

```
void MTL::IndirectInstanceAccelerationStructureDescriptor::setInstanceDescriptorStride(NS::UInteger instanceDescriptorStride)
```

Реализация для этой записи пока не установлена.

<a id="sym-1840000"></a>

## MTL::IndirectInstanceAccelerationStructureDescriptor::maxInstanceCount

Source/ThirdParty/MetalCPP/Metal/MTLAccelerationStructure.hpp, строка 541 · prototype

```
NS::UInteger MTL::IndirectInstanceAccelerationStructureDescriptor::maxInstanceCount() const
```

Реализация для этой записи пока не установлена.

