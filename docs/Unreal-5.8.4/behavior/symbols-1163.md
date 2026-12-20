# Записи 1162001–1163000

[По модулям](README.md) · [Предыдущий том](symbols-1162.md) · [Следующий том](symbols-1164.md)

<a id="sym-1162001"></a>

## AVEncoder::FVideoEncoder::DestroyLayer

Source/Runtime/AVEncoder/Public/VideoEncoder.h, строка 123 · function

```
void AVEncoder::FVideoEncoder::DestroyLayer(FLayer * layer)
```

Границы Ctags · строки 123–123

```
123 Пустое тело функции.
```

<a id="sym-1162002"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/AVEncoder/Public/VideoEncoderCommon.h, строка 11 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogVideoEncoder,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1162003"></a>

## AVEncoder::FVideoEncoderFactory::Get

Source/Runtime/AVEncoder/Public/VideoEncoderFactory.h, строка 24 · prototype

```
FVideoEncoderFactory & AVEncoder::FVideoEncoderFactory::Get()
```

[Разбор связанной реализации](symbols-1162.md#sym-1161775)

<a id="sym-1162004"></a>

## AVEncoder::FVideoEncoderFactory::Shutdown

Source/Runtime/AVEncoder/Public/VideoEncoderFactory.h, строка 25 · prototype

```
void AVEncoder::FVideoEncoderFactory::Shutdown()
```

[Разбор связанной реализации](symbols-1162.md#sym-1161776)

<a id="sym-1162005"></a>

## AVEncoder::FVideoEncoderFactory::Debug_SetDontRegisterDefaultCodecs

Source/Runtime/AVEncoder/Public/VideoEncoderFactory.h, строка 26 · prototype

```
void AVEncoder::FVideoEncoderFactory::Debug_SetDontRegisterDefaultCodecs()
```

[Разбор связанной реализации](symbols-1162.md#sym-1161777)

<a id="sym-1162006"></a>

## AVEncoder::FVideoEncoderFactory::IsSetup

Source/Runtime/AVEncoder/Public/VideoEncoderFactory.h, строка 28 · function

```
bool AVEncoder::FVideoEncoderFactory::IsSetup() const
```

AST · строки 28–28

```
28 Возвращает bWasSetup
```

<a id="sym-1162007"></a>

## AVEncoder::FVideoEncoderFactory::Register

Source/Runtime/AVEncoder/Public/VideoEncoderFactory.h, строка 37 · prototype

```
void AVEncoder::FVideoEncoderFactory::Register(const FVideoEncoderInfo & InInfo,const CreateEncoderCallback & InCreateEncoder)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161778)

Комментарий исходника

```
register an encoder so that it can be iterated and created
```

<a id="sym-1162008"></a>

## AVEncoder::FVideoEncoderFactory::GetAvailable

Source/Runtime/AVEncoder/Public/VideoEncoderFactory.h, строка 40 · function

```
const TArray<FVideoEncoderInfo> & AVEncoder::FVideoEncoderFactory::GetAvailable() const
```

Границы Ctags · строки 40–40

```
40 Возвращает AvailableEncoders
```

<a id="sym-1162009"></a>

## AVEncoder::FVideoEncoderFactory::GetInfo

Source/Runtime/AVEncoder/Public/VideoEncoderFactory.h, строка 41 · prototype

```
bool AVEncoder::FVideoEncoderFactory::GetInfo(uint32 InID,FVideoEncoderInfo & OutInfo) const
```

[Разбор связанной реализации](symbols-1162.md#sym-1161780)

<a id="sym-1162010"></a>

## AVEncoder::FVideoEncoderFactory::HasEncoderForCodec

Source/Runtime/AVEncoder/Public/VideoEncoderFactory.h, строка 42 · prototype

```
bool AVEncoder::FVideoEncoderFactory::HasEncoderForCodec(ECodecType CodecType) const
```

[Разбор связанной реализации](symbols-1162.md#sym-1161781)

<a id="sym-1162011"></a>

## AVEncoder::FVideoEncoderFactory::Create

Source/Runtime/AVEncoder/Public/VideoEncoderFactory.h, строка 46 · prototype

```
TUniquePtr<FVideoEncoder> AVEncoder::FVideoEncoderFactory::Create(uint32 InID,const FVideoEncoder::FLayerConfig & config)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161782)

<a id="sym-1162012"></a>

## AVEncoder::FVideoEncoderFactory::Create

Source/Runtime/AVEncoder/Public/VideoEncoderFactory.h, строка 47 · prototype

```
TUniquePtr<FVideoEncoder> AVEncoder::FVideoEncoderFactory::Create(uint32 InID,TSharedPtr<FVideoEncoderInput> InInput,const FVideoEncoder::FLayerConfig & config)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161783)

<a id="sym-1162013"></a>

## AVEncoder::FVideoEncoderFactory::FVideoEncoderFactory

Source/Runtime/AVEncoder/Public/VideoEncoderFactory.h, строка 50 · prototype

```
AVEncoder::FVideoEncoderFactory::FVideoEncoderFactory()
```

Явное объявление · строки 50–50

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1162014"></a>

## AVEncoder::FVideoEncoderFactory::~FVideoEncoderFactory

Source/Runtime/AVEncoder/Public/VideoEncoderFactory.h, строка 51 · prototype

```
AVEncoder::FVideoEncoderFactory::~FVideoEncoderFactory()
```

Явное объявление · строки 51–51

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1162015"></a>

## AVEncoder::FVideoEncoderFactory::FVideoEncoderFactory

Source/Runtime/AVEncoder/Public/VideoEncoderFactory.h, строка 52 · prototype

```
AVEncoder::FVideoEncoderFactory::FVideoEncoderFactory(const FVideoEncoderFactory &)
```

Явное объявление · строки 52–52

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1162016"></a>

## AVEncoder::FVideoEncoderFactory::operator =

Source/Runtime/AVEncoder/Public/VideoEncoderFactory.h, строка 53 · prototype

```
FVideoEncoderFactory & AVEncoder::FVideoEncoderFactory::operator =(const FVideoEncoderFactory &)
```

Явное объявление · строки 53–53

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1162017"></a>

## AVEncoder::FVideoEncoderFactory::RegisterDefaultCodecs

Source/Runtime/AVEncoder/Public/VideoEncoderFactory.h, строка 55 · prototype

```
void AVEncoder::FVideoEncoderFactory::RegisterDefaultCodecs()
```

[Разбор связанной реализации](symbols-1162.md#sym-1161779)

<a id="sym-1162018"></a>

## AVEncoder::FVideoEncoderInput::CreateDummy

Source/Runtime/AVEncoder/Public/VideoEncoderInput.h, строка 49 · prototype

```
TSharedPtr<FVideoEncoderInput> AVEncoder::FVideoEncoderInput::CreateDummy(bool isResizable=false)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161786)

Комментарий исходника

```
--- construct video encoder input based on expected input frame format
```

<a id="sym-1162019"></a>

## AVEncoder::FVideoEncoderInput::CreateForYUV420P

Source/Runtime/AVEncoder/Public/VideoEncoderInput.h, строка 50 · prototype

```
TSharedPtr<FVideoEncoderInput> AVEncoder::FVideoEncoderInput::CreateForYUV420P(uint32 InWidth,uint32 InHeight,bool isResizable=false)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161787)

<a id="sym-1162020"></a>

## AVEncoder::FVideoEncoderInput::CreateForD3D11

Source/Runtime/AVEncoder/Public/VideoEncoderInput.h, строка 53 · prototype

```
TSharedPtr<FVideoEncoderInput> AVEncoder::FVideoEncoderInput::CreateForD3D11(void * InApplicationD3D11Device,bool IsResizable=false,bool IsShared=false)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161788)

Комментарий исходника

```
create input for an encoder that encodes a D3D11 texture
```

<a id="sym-1162021"></a>

## AVEncoder::FVideoEncoderInput::CreateForD3D12

Source/Runtime/AVEncoder/Public/VideoEncoderInput.h, строка 56 · prototype

```
TSharedPtr<FVideoEncoderInput> AVEncoder::FVideoEncoderInput::CreateForD3D12(void * InApplicationD3D12Device,bool IsResizable=false,bool IsShared=false)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161789)

Комментарий исходника

```
create input for an encoder that encodes a D3D12 texture
```

<a id="sym-1162022"></a>

## AVEncoder::FVideoEncoderInput::CreateForCUDA

Source/Runtime/AVEncoder/Public/VideoEncoderInput.h, строка 59 · prototype

```
TSharedPtr<FVideoEncoderInput> AVEncoder::FVideoEncoderInput::CreateForCUDA(void * InApplicationCudaContext,bool IsResizable=false)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161790)

Комментарий исходника

```
create input for an encoder that encodes a CUarray
```

<a id="sym-1162023"></a>

## AVEncoder::FVideoEncoderInput::CreateForVulkan

Source/Runtime/AVEncoder/Public/VideoEncoderInput.h, строка 62 · prototype

```
TSharedPtr<FVideoEncoderInput> AVEncoder::FVideoEncoderInput::CreateForVulkan(void * InApplicationVulkanData,bool IsResizable=false)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161791)

Комментарий исходника

```
create input for an encoder that encodes a VkImage
```

<a id="sym-1162024"></a>

## AVEncoder::FVideoEncoderInput::SetMaxNumBuffers

Source/Runtime/AVEncoder/Public/VideoEncoderInput.h, строка 65 · prototype

```
void AVEncoder::FVideoEncoderInput::SetMaxNumBuffers(uint32 InMaxNumBuffers)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161792)

Комментарий исходника

```
--- properties
```

<a id="sym-1162025"></a>

## AVEncoder::FVideoEncoderInput::GetFrameFormat

Source/Runtime/AVEncoder/Public/VideoEncoderInput.h, строка 68 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS EVideoFrameFormat AVEncoder::FVideoEncoderInput::GetFrameFormat() const
```

AST · строки 68–68

```
68 Возвращает FrameFormat
```

<a id="sym-1162026"></a>

## AVEncoder::FVideoEncoderInput::GetAvailableEncoders

Source/Runtime/AVEncoder/Public/VideoEncoderInput.h, строка 75 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS PRAGMA_DISABLE_DEPRECATION_WARNINGS const TArray<FVideoEncoderInfo> & AVEncoder::FVideoEncoderInput::GetAvailableEncoders()
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1162027"></a>

## AVEncoder::FVideoEncoderInput::CreateBuffer

Source/Runtime/AVEncoder/Public/VideoEncoderInput.h, строка 86 · prototype

```
FVideoEncoderInputFrame * AVEncoder::FVideoEncoderInput::CreateBuffer(OnFrameReleasedCallback InOnFrameReleased)
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1162028"></a>

## AVEncoder::FVideoEncoderInput::DestroyBuffer

Source/Runtime/AVEncoder/Public/VideoEncoderInput.h, строка 89 · prototype

```
void AVEncoder::FVideoEncoderInput::DestroyBuffer(FVideoEncoderInputFrame * Buffer)
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1162029"></a>

## AVEncoder::FVideoEncoderInput::ObtainInputFrame

Source/Runtime/AVEncoder/Public/VideoEncoderInput.h, строка 94 · prototype

```
TSharedPtr<FVideoEncoderInputFrame> AVEncoder::FVideoEncoderInput::ObtainInputFrame()
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1162030"></a>

## AVEncoder::FVideoEncoderInput::ReleaseInputFrame

Source/Runtime/AVEncoder/Public/VideoEncoderInput.h, строка 97 · prototype

```
void AVEncoder::FVideoEncoderInput::ReleaseInputFrame(FVideoEncoderInputFrame * InFrame)
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1162031"></a>

## AVEncoder::FVideoEncoderInput::Flush

Source/Runtime/AVEncoder/Public/VideoEncoderInput.h, строка 100 · prototype

```
void AVEncoder::FVideoEncoderInput::Flush()
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1162032"></a>

## AVEncoder::FVideoEncoderInput::GetD3D11EncoderDevice

Source/Runtime/AVEncoder/Public/VideoEncoderInput.h, строка 103 · prototype

```
TRefCountPtr<ID3D11Device> AVEncoder::FVideoEncoderInput::GetD3D11EncoderDevice() const
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1162033"></a>

## AVEncoder::FVideoEncoderInput::GetD3D12EncoderDevice

Source/Runtime/AVEncoder/Public/VideoEncoderInput.h, строка 104 · prototype

```
TRefCountPtr<ID3D12Device> AVEncoder::FVideoEncoderInput::GetD3D12EncoderDevice() const
```

Явное объявление · строки 104–104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1162034"></a>

## AVEncoder::FVideoEncoderInput::GetCUDAEncoderContext

Source/Runtime/AVEncoder/Public/VideoEncoderInput.h, строка 107 · prototype

```
CUcontext AVEncoder::FVideoEncoderInput::GetCUDAEncoderContext() const
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1162035"></a>

## AVEncoder::FVideoEncoderInput::GetVulkanEncoderDevice

Source/Runtime/AVEncoder/Public/VideoEncoderInput.h, строка 110 · prototype

```
void * AVEncoder::FVideoEncoderInput::GetVulkanEncoderDevice() const
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1162036"></a>

## AVEncoder::FVideoEncoderInput::FVideoEncoderInput

Source/Runtime/AVEncoder/Public/VideoEncoderInput.h, строка 114 · prototype

```
AVEncoder::FVideoEncoderInput::FVideoEncoderInput()
```

Явное объявление · строки 114–114

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1162037"></a>

## AVEncoder::FVideoEncoderInput::~FVideoEncoderInput

Source/Runtime/AVEncoder/Public/VideoEncoderInput.h, строка 115 · prototype

```
AVEncoder::FVideoEncoderInput::~FVideoEncoderInput()
```

Явное объявление · строки 115–115

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1162038"></a>

## AVEncoder::FVideoEncoderInput::FVideoEncoderInput

Source/Runtime/AVEncoder/Public/VideoEncoderInput.h, строка 116 · prototype

```
AVEncoder::FVideoEncoderInput::FVideoEncoderInput(const FVideoEncoderInput &)
```

Явное объявление · строки 116–116

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1162039"></a>

## AVEncoder::FVideoEncoderInput::operator =

Source/Runtime/AVEncoder/Public/VideoEncoderInput.h, строка 117 · prototype

```
FVideoEncoderInput & AVEncoder::FVideoEncoderInput::operator =(const FVideoEncoderInput &)
```

Явное объявление · строки 117–117

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1162040"></a>

## AVEncoder::FVideoEncoderInputFrame::Obtain

Source/Runtime/AVEncoder/Public/VideoEncoderInput.h, строка 137 · function

```
const FVideoEncoderInputFrame * AVEncoder::FVideoEncoderInputFrame::Obtain() const
```

AST · строки 137–137

```
137 Вызывает NumReferences.Increment()
137 Возвращает this
```

<a id="sym-1162041"></a>

## AVEncoder::FVideoEncoderInputFrame::Release

Source/Runtime/AVEncoder/Public/VideoEncoderInput.h, строка 139 · prototype

```
void AVEncoder::FVideoEncoderInputFrame::Release() const
```

Явное объявление · строки 139–139

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1162042"></a>

## AVEncoder::FVideoEncoderInputFrame::Clone

Source/Runtime/AVEncoder/Public/VideoEncoderInput.h, строка 145 · prototype

```
const FVideoEncoderInputFrame * AVEncoder::FVideoEncoderInputFrame::Clone(FCloneDestroyedCallback InCloneDestroyedCallback) const
```

Явное объявление · строки 145–145

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1162043"></a>

## AVEncoder::FVideoEncoderInputFrame::SetFrameID

Source/Runtime/AVEncoder/Public/VideoEncoderInput.h, строка 147 · function

```
void AVEncoder::FVideoEncoderInputFrame::SetFrameID(uint32 id)
```

Выполняет присваивание FrameID из id. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 147–147

```
147 Записывает в FrameID значение id
```

<a id="sym-1162044"></a>

## AVEncoder::FVideoEncoderInputFrame::GetFrameID

Source/Runtime/AVEncoder/Public/VideoEncoderInput.h, строка 148 · function

```
uint32 AVEncoder::FVideoEncoderInputFrame::GetFrameID() const
```

AST · строки 148–148

```
148 Возвращает FrameID
```

<a id="sym-1162045"></a>

## AVEncoder::FVideoEncoderInputFrame::SetTimestampUs

Source/Runtime/AVEncoder/Public/VideoEncoderInput.h, строка 150 · function

```
void AVEncoder::FVideoEncoderInputFrame::SetTimestampUs(int64 timestampUs)
```

Выполняет присваивание TimestampUs из timestampUs. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 150–150

```
150 Записывает в TimestampUs значение timestampUs
```

<a id="sym-1162046"></a>

## AVEncoder::FVideoEncoderInputFrame::GetTimestampUs

Source/Runtime/AVEncoder/Public/VideoEncoderInput.h, строка 151 · function

```
int64 AVEncoder::FVideoEncoderInputFrame::GetTimestampUs() const
```

AST · строки 151–151

```
151 Возвращает TimestampUs
```

<a id="sym-1162047"></a>

## AVEncoder::FVideoEncoderInputFrame::SetTimestampRTP

Source/Runtime/AVEncoder/Public/VideoEncoderInput.h, строка 153 · function

```
void AVEncoder::FVideoEncoderInputFrame::SetTimestampRTP(int64 timestampRTP)
```

Выполняет присваивание TimestampRTP из timestampRTP. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 153–153

```
153 Записывает в TimestampRTP значение timestampRTP
```

<a id="sym-1162048"></a>

## AVEncoder::FVideoEncoderInputFrame::GetTimestampRTP

Source/Runtime/AVEncoder/Public/VideoEncoderInput.h, строка 154 · function

```
int64 AVEncoder::FVideoEncoderInputFrame::GetTimestampRTP() const
```

AST · строки 154–154

```
154 Возвращает TimestampRTP
```

<a id="sym-1162049"></a>

## AVEncoder::FVideoEncoderInputFrame::GetFormat

Source/Runtime/AVEncoder/Public/VideoEncoderInput.h, строка 158 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS EVideoFrameFormat AVEncoder::FVideoEncoderInputFrame::GetFormat() const
```

AST · строки 158–158

```
158 Возвращает Format
```

<a id="sym-1162050"></a>

## AVEncoder::FVideoEncoderInputFrame::SetWidth

Source/Runtime/AVEncoder/Public/VideoEncoderInput.h, строка 161 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void AVEncoder::FVideoEncoderInputFrame::SetWidth(uint32 InWidth)
```

Выполняет присваивание Width из InWidth. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 161–161

```
161 Записывает в Width значение InWidth
```

<a id="sym-1162051"></a>

## AVEncoder::FVideoEncoderInputFrame::GetWidth

Source/Runtime/AVEncoder/Public/VideoEncoderInput.h, строка 162 · function

```
uint32 AVEncoder::FVideoEncoderInputFrame::GetWidth() const
```

AST · строки 162–162

```
162 Возвращает Width
```

<a id="sym-1162052"></a>

## AVEncoder::FVideoEncoderInputFrame::SetHeight

Source/Runtime/AVEncoder/Public/VideoEncoderInput.h, строка 164 · function

```
void AVEncoder::FVideoEncoderInputFrame::SetHeight(uint32 InHeight)
```

Выполняет присваивание Height из InHeight. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 164–164

```
164 Записывает в Height значение InHeight
```

<a id="sym-1162053"></a>

## AVEncoder::FVideoEncoderInputFrame::GetHeight

Source/Runtime/AVEncoder/Public/VideoEncoderInput.h, строка 165 · function

```
uint32 AVEncoder::FVideoEncoderInputFrame::GetHeight() const
```

AST · строки 165–165

```
165 Возвращает Height
```

<a id="sym-1162054"></a>

## AVEncoder::FVideoEncoderInputFrame::AllocateYUV420P

Source/Runtime/AVEncoder/Public/VideoEncoderInput.h, строка 179 · prototype

```
void AVEncoder::FVideoEncoderInputFrame::AllocateYUV420P()
```

[Разбор связанной реализации](symbols-1162.md#sym-1161824)

<a id="sym-1162055"></a>

## AVEncoder::FVideoEncoderInputFrame::GetYUV420P

Source/Runtime/AVEncoder/Public/VideoEncoderInput.h, строка 180 · function

```
const FYUV420P & AVEncoder::FVideoEncoderInputFrame::GetYUV420P() const
```

Границы Ctags · строки 180–183

```
182 Возвращает YUV420P
```

<a id="sym-1162056"></a>

## AVEncoder::FVideoEncoderInputFrame::GetYUV420P

Source/Runtime/AVEncoder/Public/VideoEncoderInput.h, строка 185 · function

```
FYUV420P & AVEncoder::FVideoEncoderInputFrame::GetYUV420P()
```

Границы Ctags · строки 185–185

```
185 Возвращает YUV420P
```

<a id="sym-1162057"></a>

## AVEncoder::FVideoEncoderInputFrame::SetYUV420P

Source/Runtime/AVEncoder/Public/VideoEncoderInput.h, строка 187 · prototype

```
void AVEncoder::FVideoEncoderInputFrame::SetYUV420P(const uint8 * InDataY,const uint8 * InDataU,const uint8 * InDataV,uint32 InStrideY,uint32 InStrideU,uint32 InStrideV)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161825)

<a id="sym-1162058"></a>

## AVEncoder::FVideoEncoderInputFrame::GetD3D11

Source/Runtime/AVEncoder/Public/VideoEncoderInput.h, строка 200 · function

```
const FD3D11 & AVEncoder::FVideoEncoderInputFrame::GetD3D11() const
```

Границы Ctags · строки 200–200

```
200 Возвращает D3D11
```

<a id="sym-1162059"></a>

## AVEncoder::FVideoEncoderInputFrame::GetD3D11

Source/Runtime/AVEncoder/Public/VideoEncoderInput.h, строка 201 · function

```
FD3D11 & AVEncoder::FVideoEncoderInputFrame::GetD3D11()
```

Границы Ctags · строки 201–201

```
201 Возвращает D3D11
```

<a id="sym-1162060"></a>

## AVEncoder::FVideoEncoderInputFrame::SetTexture

Source/Runtime/AVEncoder/Public/VideoEncoderInput.h, строка 206 · prototype

```
void AVEncoder::FVideoEncoderInputFrame::SetTexture(ID3D11Texture2D * InTexture,FReleaseD3D11TextureCallback InOnReleaseD3D11Texture)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161826)

<a id="sym-1162061"></a>

## AVEncoder::FVideoEncoderInputFrame::GetD3D12

Source/Runtime/AVEncoder/Public/VideoEncoderInput.h, строка 217 · function

```
const FD3D12 & AVEncoder::FVideoEncoderInputFrame::GetD3D12() const
```

Границы Ctags · строки 217–217

```
217 Возвращает D3D12
```

<a id="sym-1162062"></a>

## AVEncoder::FVideoEncoderInputFrame::GetD3D12

Source/Runtime/AVEncoder/Public/VideoEncoderInput.h, строка 218 · function

```
FD3D12 & AVEncoder::FVideoEncoderInputFrame::GetD3D12()
```

Границы Ctags · строки 218–218

```
218 Возвращает D3D12
```

<a id="sym-1162063"></a>

## AVEncoder::FVideoEncoderInputFrame::SetTexture

Source/Runtime/AVEncoder/Public/VideoEncoderInput.h, строка 223 · prototype

```
void AVEncoder::FVideoEncoderInputFrame::SetTexture(ID3D12Resource * InTexture,FReleaseD3D12TextureCallback InOnReleaseD3D11Texture)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161827)

<a id="sym-1162064"></a>

## AVEncoder::FVideoEncoderInputFrame::GetCUDA

Source/Runtime/AVEncoder/Public/VideoEncoderInput.h, строка 247 · function

```
const FCUDA & AVEncoder::FVideoEncoderInputFrame::GetCUDA() const
```

Границы Ctags · строки 247–247

```
247 Возвращает CUDA
```

<a id="sym-1162065"></a>

## AVEncoder::FVideoEncoderInputFrame::GetCUDA

Source/Runtime/AVEncoder/Public/VideoEncoderInput.h, строка 248 · function

```
FCUDA & AVEncoder::FVideoEncoderInputFrame::GetCUDA()
```

Границы Ctags · строки 248–248

```
248 Возвращает CUDA
```

<a id="sym-1162066"></a>

## AVEncoder::FVideoEncoderInputFrame::SetTexture

Source/Runtime/AVEncoder/Public/VideoEncoderInput.h, строка 253 · prototype

```
void AVEncoder::FVideoEncoderInputFrame::SetTexture(CUarray InTexture,EUnderlyingRHI UnderlyingRHI,void * SharedHandle,FReleaseCUDATextureCallback InOnReleaseTexture)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161828)

<a id="sym-1162067"></a>

## AVEncoder::FVideoEncoderInputFrame::GetVulkan

Source/Runtime/AVEncoder/Public/VideoEncoderInput.h, строка 266 · function

```
const FVulkan & AVEncoder::FVideoEncoderInputFrame::GetVulkan() const
```

Границы Ctags · строки 266–266

```
266 Возвращает Vulkan
```

<a id="sym-1162068"></a>

## AVEncoder::FVideoEncoderInputFrame::GetVulkan

Source/Runtime/AVEncoder/Public/VideoEncoderInput.h, строка 267 · function

```
FVulkan & AVEncoder::FVideoEncoderInputFrame::GetVulkan()
```

Границы Ctags · строки 267–267

```
267 Возвращает Vulkan
```

<a id="sym-1162069"></a>

## AVEncoder::FVideoEncoderInputFrame::SetTexture

Source/Runtime/AVEncoder/Public/VideoEncoderInput.h, строка 274 · prototype

```
void AVEncoder::FVideoEncoderInputFrame::SetTexture(VkImage InTexture,FReleaseVulkanTextureCallback InOnReleaseTexture)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161829)

<a id="sym-1162070"></a>

## AVEncoder::FVideoEncoderInputFrame::SetTexture

Source/Runtime/AVEncoder/Public/VideoEncoderInput.h, строка 275 · prototype

```
void AVEncoder::FVideoEncoderInputFrame::SetTexture(VkImage InTexture,VkDeviceMemory InTextureDeviceMemory,uint64 InTextureSize,FReleaseVulkanTextureCallback InOnReleaseTexture)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161830)

<a id="sym-1162071"></a>

## AVEncoder::FVideoEncoderInputFrame::~FVideoEncoderInputFrame

Source/Runtime/AVEncoder/Public/VideoEncoderInput.h, строка 278 · prototype

```
AVEncoder::FVideoEncoderInputFrame::~FVideoEncoderInputFrame()
```

[Разбор связанной реализации](symbols-1162.md#sym-1161823)

<a id="sym-1162072"></a>

## AVEncoder::FVideoEncoderInputFrame::FVideoEncoderInputFrame

Source/Runtime/AVEncoder/Public/VideoEncoderInput.h, строка 280 · prototype

```
AVEncoder::FVideoEncoderInputFrame::FVideoEncoderInputFrame()
```

[Разбор связанной реализации](symbols-1162.md#sym-1161821)

<a id="sym-1162073"></a>

## AVEncoder::FVideoEncoderInputFrame::FVideoEncoderInputFrame

Source/Runtime/AVEncoder/Public/VideoEncoderInput.h, строка 281 · prototype

```
AVEncoder::FVideoEncoderInputFrame::FVideoEncoderInputFrame(const FVideoEncoderInputFrame & CloneFrom)
```

[Разбор связанной реализации](symbols-1162.md#sym-1161822)

<a id="sym-1162074"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/AVIWriter/Private/AVIWriter.cpp, строка 13 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogAVIWriter,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1162075"></a>

## IMPLEMENT_MODULE

Source/Runtime/AVIWriter/Private/AVIWriter.cpp, строка 19 · prototype

```
IMPLEMENT_MODULE(FAVIWriterModule,AVIWriter)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1162076"></a>

## GetPin

Source/Runtime/AVIWriter/Private/AVIWriter.cpp, строка 107 · function

```
IPin * GetPin(IBaseFilter * Filter,PIN_DIRECTION PinDir)
```

AST · строки 107–131

```
109 Объявляет — IEnumPins* pEnumDownFilterPins = nullptr;
110 Объявляет — IPin* Pin = nullptr;
112 Если (FAILED(Filter->EnumPins(&pEnumDownFilterPins)))
114   Возвращает nullptr
117 Цикл с условием — while(S_OK == pEnumDownFilterPins->Next(1, &Pin, nullptr) )
119   Объявляет — PIN_DIRECTION ThisPinDir;
120   Если (SUCCEEDED(Pin->QueryDirection(&ThisPinDir)) && PinDir == ThisPinDir)
122     Вызывает pEnumDownFilterPins->Release()
123     Возвращает Pin
126   Вызывает Pin->Release()
129 Вызывает pEnumDownFilterPins->Release()
130 Возвращает nullptr
```

<a id="sym-1162077"></a>

## FindEncodingFilter

Source/Runtime/AVIWriter/Private/AVIWriter.cpp, строка 133 · function

```
IBaseFilter * FindEncodingFilter(const FString & Name)
```

AST · строки 133–184

```
136 Объявляет — ICreateDevEnum* DeviceDenumerator = nullptr;
137 Если (FAILED(CoCreateInstance(CLSID_SystemDeviceEnum, NULL, CLSCTX_INPROC, IID_ICreateDevEnum, (void**)&DeviceDenumerator)))
139   Возвращает nullptr
142 Объявляет — IEnumMoniker* EnumIterator = nullptr;
143 Если (DeviceDenumerator->CreateClassEnumerator(CLSID_VideoCompressorCategory, &EnumIterator, 0) != S_OK)
145   Возвращает nullptr
148 Объявляет — IMoniker* Moniker = nullptr;
149 Цикл с условием — while (EnumIterator->Next(1, &Moniker, nullptr) == S_OK)
151   Объявляет — IPropertyBag* Properties = nullptr;
152   Вызывает CA_SUPPRESS(6387)
153   Если (FAILED(Moniker->BindToStorage(0, 0, IID_IPropertyBag, (void**)&Properties)))
155     Вызывает Moniker->Release()
156     Переходит к следующей итерации — continue;
159   Объявляет — bool bUseThisEncoder = false;
161   Объявляет — VARIANT varName;
162   Вызывает VariantInit(&varName)
163   Если (SUCCEEDED(Properties->Read(L"FriendlyName", &varName, 0)) && FCString::Stricmp(*Name, varName.bstrVal) == 0)
165     Записывает в bUseThisEncoder значение true
167   Вызывает VariantClear(&varName)
169   Вызывает Properties->Release()
171   Объявляет — IBaseFilter* Filter = nullptr;
172   Вызывает CA_SUPPRESS(6387)
173   Если (bUseThisEncoder && Moniker->BindToObject(nullptr, nullptr, IID_IBaseFilter, (void**)&Filter) == S_OK)
175     Вызывает Filter->AddRef()
176     Вызывает Moniker->Release()
177     Возвращает Filter
180   Вызывает Moniker->Release()
183 Возвращает nullptr
```

<a id="sym-1162078"></a>

## FAVIWriterWin::FAVIWriterWin

Source/Runtime/AVIWriter/Private/AVIWriter.cpp, строка 192 · function

```
FAVIWriterWin::FAVIWriterWin(const FAVIWriterOptions & InOptions)
```

AST · строки 192–200

```
193 Инициализирует — : FAVIWriter(InOptions) , Graph(nullptr) , Control(nullptr) , Capture(nullptr) , CaptureFilter(nullptr) , EncodingFilter(nullptr)
199 Пустое тело функции.
```

<a id="sym-1162079"></a>

## FAVIWriterWin::Initialize

Source/Runtime/AVIWriter/Private/AVIWriter.cpp, строка 204 · function

```
void FAVIWriterWin::Initialize()
```

AST · строки 204–390

```
207 Если (!FWindowsPlatformMisc::CoInitialize())
209   Вызывает UE_LOGF(LogAVIWriter, Error, "ERROR - Could not initialize COM library!")
210   Завершает вызов без значения
214 Объявляет — HRESULT hr = CoCreateInstance(CLSID_FilterGraph, NULL, CLSCTX_INPROC_SERVER, IID_IGraphBuilder, (void **)&Graph);
215 Если (FAILED(hr))
217   Вызывает UE_LOGF(LogAVIWriter, Error, "ERROR - Could not create the Filter Graph Manager!")
218   Вызывает FWindowsPlatformMisc::CoUninitialize()
219   Завершает вызов без значения
223 Записывает в hr значение CoCreateInstance(CLSID_CaptureGraphBuilder2 , NULL, CLSCTX_INPROC, IID_ICaptureGraphBuilder2, (void **) &Capture)
224 Если (FAILED(hr))
226   Вызывает UE_LOGF(LogAVIWriter, Error, "ERROR - Could not create the Capture Graph Manager!")
227   Вызывает FWindowsPlatformMisc::CoUninitialize()
228   Завершает вызов без значения
232 Записывает в hr значение Capture->SetFiltergraph(Graph)
233 Если (FAILED(hr))
235   Вызывает UE_LOGF(LogAVIWriter, Error, "ERROR - Failed to set capture filter graph!")
236   Вызывает FWindowsPlatformMisc::CoUninitialize()
237   Завершает вызов без значения
240 Записывает в CaptureFilter значение new FCaptureSource(*this)
241 Если (FAILED(hr))
243   Вызывает UE_LOGF(LogAVIWriter, Error, "ERROR - Could not create CaptureSource filter!")
244   Вызывает Graph->Release()
245   Вызывает FWindowsPlatformMisc::CoUninitialize()
246   Завершает вызов без значения
248 Вызывает CaptureFilter->AddRef()
250 Записывает в hr значение Graph->AddFilter(CaptureFilter, L"Capture")
251 Если (FAILED(hr))
253   Вызывает UE_LOGF(LogAVIWriter, Error, "ERROR - Could not add CaptureSource filter!")
254   Вызывает CaptureFilter->Release()
255   Вызывает Graph->Release()
256   Вызывает FWindowsPlatformMisc::CoUninitialize()
257   Завершает вызов без значения
260 Если (!Options.CodecName.IsEmpty())
262   Записывает в EncodingFilter значение FindEncodingFilter(Options.CodecName)
263   Если (EncodingFilter)
265     Вызывает EncodingFilter->AddRef()
266     Вызывает Graph->AddFilter( EncodingFilter, TEXT("Encoder") )
268   Иначе
270     Вызывает UE_LOGF(LogAVIWriter, Warning, "WARNING - Codec %ls not found", *Options.CodecName)
274 Если (Options.CompressionQuality.IsSet())
276   Если (!EncodingFilter)
279     Вызывает CA_SUPPRESS(6031)
280     Вызывает CoCreateInstance(CLSID_MJPGEnc, NULL, CLSCTX_INPROC, IID_IBaseFilter, (void**)&EncodingFilter)
281     Вызывает Graph->AddFilter( EncodingFilter, TEXT("Encoder") )
284   Объявляет — IAMVideoCompression* CompressionImpl = nullptr;
285   Если (EncodingFilter)
287     Объявляет — IEnumPins* pEnum = nullptr;
288     Объявляет — IPin* pPin = nullptr;
289     Вызывает EncodingFilter->EnumPins(&pEnum)
290     Цикл с условием — while (S_OK == pEnum->Next(1, &pPin, NULL))
292       Записывает в hr значение pPin->QueryInterface(IID_IAMVideoCompression, (void**)&CompressionImpl)
293       Вызывает pPin->Release()
294       Если (SUCCEEDED(hr))
296         Выходит из ближайшего цикла или switch — break;
299     Вызывает pEnum->Release()
302   Если (CompressionImpl)
304     Вызывает CompressionImpl->put_Quality(Options.CompressionQuality.GetValue())
305     Вызывает CompressionImpl->Release()
309 Объявляет — IBaseFilter *pMux;
310 Вызывает CA_SUPPRESS(6031)
311 Вызывает CoCreateInstance(CLSID_AviDest, NULL, CLSCTX_INPROC, IID_IBaseFilter, (void**)&pMux)
312 Записывает в hr значение Graph->AddFilter(pMux, TEXT("AVI Mux"))
313 Если (FAILED(hr))
315   Вызывает UE_LOGF(LogAVIWriter, Error, "ERROR - Failed to create AVI Mux!")
316   Вызывает Graph->Release()
317   Вызывает FWindowsPlatformMisc::CoUninitialize()
318   Завершает вызов без значения
321 Объявляет — IBaseFilter *FileWriter;
322 Вызывает CA_SUPPRESS(6031)
323 Вызывает CoCreateInstance(CLSID_FileWriter, NULL, CLSCTX_INPROC, IID_IBaseFilter, (void**)&FileWriter)
324 Записывает в hr значение Graph->AddFilter(FileWriter, TEXT("File Writer"))
325 Если (FAILED(hr))
327   Вызывает UE_LOGF(LogAVIWriter, Error, "ERROR - Failed to create file writer!")
328   Вызывает Graph->Release()
329   Вызывает FWindowsPlatformMisc::CoUninitialize()
330   Завершает вызов без значения
333 Объявляет — IFileSinkFilter* Sink = nullptr;
334 Если (SUCCEEDED(FileWriter->QueryInterface(IID_IFileSinkFilter, (void **)&Sink)))
336   Вызывает Sink->SetFileName(*Options.OutputFilename, nullptr)
340 Если (EncodingFilter)
342   Записывает в hr значение Graph->Connect(GetPin(CaptureFilter, PINDIR_OUTPUT), GetPin(EncodingFilter, PINDIR_INPUT))
343   Если (FAILED(hr))
345     Вызывает UE_LOGF(LogAVIWriter, Error, "ERROR - Failed to connect capture filter to encoding filter! (%d)", hr)
346     Вызывает Graph->Release()
347     Вызывает FWindowsPlatformMisc::CoUninitialize()
348     Завершает вызов без значения
351   Записывает в hr значение Graph->Connect(GetPin(EncodingFilter, PINDIR_OUTPUT), GetPin(pMux, PINDIR_INPUT))
352   Если (FAILED(hr))
354     Вызывает UE_LOGF(LogAVIWriter, Error, "ERROR - Failed to connect encoding filter to muxer! (%d)", hr)
355     Вызывает Graph->Release()
356     Вызывает FWindowsPlatformMisc::CoUninitialize()
357     Завершает вызов без значения
360 Иначе
362   Записывает в hr значение Graph->Connect(GetPin(CaptureFilter, PINDIR_OUTPUT), GetPin(pMux, PINDIR_INPUT))
363   Если (FAILED(hr))
365     Вызывает UE_LOGF(LogAVIWriter, Error, "ERROR - Failed to connect capture filter to muxer! (%d)", hr)
366     Вызывает Graph->Release()
367     Вызывает FWindowsPlatformMisc::CoUninitialize()
368     Завершает вызов без значения
372 Вызывает Graph->Connect(GetPin(pMux, PINDIR_OUTPUT), GetPin(FileWriter, PINDIR_INPUT))
374 Если (SUCCEEDED(Graph->QueryInterface(IID_IMediaControl, (void **)&Control)))
376   Объявляет — FString Directory = Options.OutputFilename;
377   Объявляет — FString Ext = FPaths::GetExtension(Directory, true);
379   Объявляет — int32 FPS = FMath::RoundToInt32(double(Options.CaptureFramerateNumerator) / Options.CaptureFramerateDenominator);
382   Вызывает CapturedFrames.Reset(new FCapturedFrames(Directory.LeftChop(Ext.Len()) + TEXT("_tmp"), FPS * 3))
384   Записывает в hr значение Control->Run()
386   Записывает в bCapturing значение true
389 Вызывает pMux->Release()
```

<a id="sym-1162080"></a>

## FAVIWriterWin::Finalize

Source/Runtime/AVIWriter/Private/AVIWriter.cpp, строка 392 · function

```
void FAVIWriterWin::Finalize()
```

AST · строки 392–412

```
394 Если (!bCapturing)
396   Завершает вызов без значения
400 Вызывает CaptureFilter->StopCapturing()
401 Вызывает Control->Stop()
403 Записывает в bCapturing значение false
404 Записывает в FrameNumber значение 0
406 Вызывает SAFE_RELEASE(EncodingFilter)
407 Вызывает SAFE_RELEASE(CaptureFilter)
408 Вызывает SAFE_RELEASE(Capture)
409 Вызывает SAFE_RELEASE(Control)
410 Вызывает SAFE_RELEASE(Graph)
411 Вызывает FWindowsPlatformMisc::CoUninitialize()
```

<a id="sym-1162081"></a>

## FAVIWriterWin::DropFrames

Source/Runtime/AVIWriter/Private/AVIWriter.cpp, строка 414 · function

```
void FAVIWriterWin::DropFrames(int32 NumFramesToDrop)
```

AST · строки 414–417

```
416 Обновляет FrameNumber операцией += с NumFramesToDrop
```

<a id="sym-1162082"></a>

## FAVIWriterMac::FAVIWriterMac

Source/Runtime/AVIWriter/Private/AVIWriter.cpp, строка 439 · function

```
FAVIWriterMac::FAVIWriterMac(const FAVIWriterOptions & InOptions)
```

AST · строки 439–446

```
440 Инициализирует — : FAVIWriter(InOptions) , AVFWriterRef(nil) , AVFWriterInputRef(nil) , AVFPixelBufferAdaptorRef(nil) , bShutdownRequested(false)
445 Пустое тело функции.
```

<a id="sym-1162083"></a>

## FAVIWriterMac::Initialize

Source/Runtime/AVIWriter/Private/AVIWriter.cpp, строка 450 · function

```
void FAVIWriterMac::Initialize()
```

AST с фрагментами · строки 450–523

```
452 Операция — SCOPED_AUTORELEASE_POOL
454 Если (!bCapturing)
457   Объявляет — TCHAR File[MAX_SPRINTF] = TEXT("");
458   Вызывает IFileManager::Get().MakeDirectory(*FPaths::GetPath(Options.OutputFilename), true)
459   Вызывает FCString::Sprintf( File, TEXT("%s"), *Options.OutputFilename )
461   Объявляет — NSError *Error = nil;
463   Объявляет — CFStringRef FilePath = FPlatformString::TCHARToCFString(File);
464   Объявляет — CFURLRef FileURL = CFURLCreateWithFileSystemPath(kCFAllocatorDefault, FilePath, kCFURLPOSIXPathStyle, false);
467   Операция — AVFWriterRef = [[AVAssetWriter alloc] initWithURL:(NSURL*)FileURL fileType:AVFileTypeQuickTimeMovie error:&Error];
469   Вызывает CFRelease(FilePath)
470   Вызывает CFRelease(FileURL)
471   Если (Error)
472     Вызывает UE_LOGF(LogMovieCapture, Error, " AVAssetWriter initWithURL failed ")
473     Завершает вызов без значения
476   Объявляет — NSDictionary* VideoSettings = nil;
477   Если (Options.CompressionQuality.IsSet())
479     Операция — VideoSettings = [NSDictionary dictionaryWithObjectsAndKeys: AVVideoCodecTypeJPEG, AVVideoCodecKey, [NSDictionary dictionaryWithObjectsAndKeys:[NSNumber numberWithFloat:Options.CompressionQuality.GetValue()], AVVideoQualityKey, nil], AVVideoCompressionPropertiesKey, [NSNumber numberWithInt:Options.Width], AVVideoWidthKey, [NSNumber numberWithInt:Options.Height], AVVideoHeightKey, nil];
486   Иначе
488     Операция — VideoSettings = [NSDictionary dictionaryWithObjectsAndKeys: AVVideoCodecTypeH264, AVVideoCodecKey, [NSNumber numberWithInt:Options.Width], AVVideoWidthKey, [NSNumber numberWithInt:Options.Height], AVVideoHeightKey, nil];
494   Операция — AVFWriterInputRef = [[AVAssetWriterInput assetWriterInputWithMediaType:AVMediaTypeVideo outputSettings:VideoSettings] retain]; NSDictionary* BufferAttributes = [NSDictionary dictionaryWithObjectsAndKeys: [NSNumber numberWithInt:kCVPixelFormatType_32BGRA], kCVPixelBufferPixelFormatTypeKey, nil
500   Обновляет AVFPixelBufferAdaptorRef операцией = [[AVAssetWriterInputPixelBufferAdaptor assetWriterInputPixelBufferAdaptorWithAssetWriterInput:AVFWriterInputRef sourcePixelBufferAttributes:BufferAttributes] retain]; с check(AVFWriterInputRef)
504   Вызывает check([AVFWriterRef canAddInput:AVFWriterInputRef])
505   Фрагмент с неоднозначным синтаксисом — [AVFWriterRef addInput:AVFWriterInputRef]; //Start a session: [AVFWriterInputRef setExpectsMediaDataInRealTime:YES]; [AVFWriterRef startWriting]; [AVFWriterRef startSessionAtSourceTime:kCMTimeZero]
510   Операция — ;
512   Объявляет — FString Directory = Options.OutputFilename;
513   Объявляет — FString Ext = FPaths::GetExtension(Directory, true);
515   Объявляет — int32 FPS = FMath::RoundToInt(double(Options.CaptureFramerateNumerator) / Options.CaptureFramerateDenominator);
518   Вызывает CapturedFrames.Reset(new FCapturedFrames(Directory.LeftChop(Ext.Len()) + TEXT("_tmp"), FPS * 3))
520   Записывает в bCapturing значение true
521   Записывает в ThreadTaskFuture значение Async(EAsyncExecution::Thread, [this]{ TaskThread(); })
```

<a id="sym-1162084"></a>

## FAVIWriterMac::Initialize::__anonb269d6fc0102

Source/Runtime/AVIWriter/Private/AVIWriter.cpp, строка 521 · function

```
FAVIWriterMac::Initialize::__anonb269d6fc0102
```

Лямбда AST · строки 521–521

```
521 Захват лямбды — [this]
521 Вызывает TaskThread()
```

<a id="sym-1162085"></a>

## FAVIWriterMac::Finalize

Source/Runtime/AVIWriter/Private/AVIWriter.cpp, строка 525 · function

```
void FAVIWriterMac::Finalize()
```

AST с фрагментами · строки 525–543

```
527 Если (bCapturing)
529   Операция — SCOPED_AUTORELEASE_POOL
531   Записывает в bShutdownRequested значение true
532   Вызывает ThreadTaskFuture.Get()
533   Фрагмент с неоднозначным синтаксисом — [AVFWriterInputRef release]; [AVFWriterRef release]; [AVFPixelBufferAdaptorRef release]
535   Операция — ;
536   Записывает в AVFWriterInputRef значение nil
537   Записывает в AVFWriterRef значение nil
538   Записывает в AVFPixelBufferAdaptorRef значение nil
540   Записывает в bCapturing значение false
541   Записывает в FrameNumber значение 0
```

<a id="sym-1162086"></a>

## FAVIWriterMac::TaskThread

Source/Runtime/AVIWriter/Private/AVIWriter.cpp, строка 545 · function

```
void FAVIWriterMac::TaskThread()
```

AST с фрагментами · строки 545–602

```
547 Операция — SCOPED_AUTORELEASE_POOL
549 Цикл — for(;;)
551   Объявляет — uint32 WaitTimeMs = 100;
552   Объявляет — TArray<FCapturedFrame> PendingFrames = GetFrameData(WaitTimeMs);
555   Перебор — for (auto& CurrentFrame : PendingFrames)
557     Цикл с условием — while(![AVFWriterInputRef isReadyForMoreMediaData]) { FPlatformProcess::Sleep(0.0001f); } CVPixelBufferRef PixelBuffer = NULL; CVPixelBufferPoolCreatePixelBuffer (NULL, AVFPixelBufferAdaptorRef.pixelBufferPool, &PixelBuffer)
563       Операция — ;
564     Если (!PixelBuffer)
566       Вызывает CVPixelBufferCreate(kCFAllocatorDefault, Options.Width, Options.Height, kCVPixelFormatType_32BGRA, NULL, &PixelBuffer)
568     Вызывает check(PixelBuffer)
570     Вызывает CVPixelBufferLockBaseAddress(PixelBuffer, 0)
571     Объявляет — void* Data = CVPixelBufferGetBaseAddress(PixelBuffer);
572     Вызывает FMemory::Memcpy(Data, CurrentFrame.FrameData.GetData(), CurrentFrame.FrameData.Num()*sizeof(FColor))
573     Вызывает CVPixelBufferUnlockBaseAddress(PixelBuffer, 0)
574     Объявляет — CMTime PresentTime = CurrentFrame.FrameIndex > 0 ? CMTimeMake(CurrentFrame.FrameIndex * Options.CaptureFramerateDenominator, Options.CaptureFramerateNumerator) : kCMTimeZero;
575     Объявляет — BOOL OK = [AVFPixelBufferAdaptorRef appendPixelBuffer:PixelBuffer withPresentationTime:PresentTime]; check(OK);
578     Вызывает CVPixelBufferRelease(PixelBuffer)
580     Если (CurrentFrame.FrameProcessedEvent)
582       Вызывает CurrentFrame.FrameProcessedEvent->Trigger()
586   Если (bShutdownRequested && GetNumOutstandingFrames() == 0)
588     Выходит из ближайшего цикла или switch — break;
592 Фрагмент с неоднозначным синтаксисом — [AVFWriterInputRef markAsFinished]
592 Операция — ;
595 Объявляет — FEvent* Event = FPlatformProcess::GetSynchEventFromPool(true);
596 Фрагмент с неоднозначным синтаксисом — [AVFWriterRef finishWritingWithCompletionHandler:^
597 Вызывает check(AVFWriterRef.status == AVAssetWriterStatusCompleted)
598 Вызывает Event->Trigger()
599 Фрагмент с неоднозначным синтаксисом — ]
599 Операция — ;
600 Вызывает Event->Wait(~0u)
601 Вызывает FPlatformProcess::ReturnSynchEventToPool(Event)
```

<a id="sym-1162087"></a>

## FAVIWriterMac::DropFrames

Source/Runtime/AVIWriter/Private/AVIWriter.cpp, строка 604 · function

```
void FAVIWriterMac::DropFrames(int32 NumFramesToDrop)
```

AST · строки 604–607

```
606 Обновляет FrameNumber операцией += с NumFramesToDrop
```

<a id="sym-1162088"></a>

## FCapturedFrame::FCapturedFrame

Source/Runtime/AVIWriter/Private/AVIWriter.cpp, строка 618 · function

```
FCapturedFrame::FCapturedFrame(double InStartTimeSeconds,double InEndTimeSeconds,uint32 InFrameIndex,TArray<FColor> InFrameData)
```

AST · строки 618–625

```
619 Инициализирует — : StartTimeSeconds(InStartTimeSeconds) , EndTimeSeconds(InEndTimeSeconds) , FrameIndex(InFrameIndex) , FrameData(MoveTemp(InFrameData)) , FrameProcessedEvent(nullptr)
624 Пустое тело функции.
```

<a id="sym-1162089"></a>

## FCapturedFrame::~FCapturedFrame

Source/Runtime/AVIWriter/Private/AVIWriter.cpp, строка 627 · function

```
FCapturedFrame::~FCapturedFrame()
```

AST · строки 627–629

```
628 Пустое тело функции.
```

<a id="sym-1162090"></a>

## FCapturedFrames::FCapturedFrames

Source/Runtime/AVIWriter/Private/AVIWriter.cpp, строка 631 · function

```
FCapturedFrames::FCapturedFrames(const FString & InArchiveDirectory,int32 InMaxInMemoryFrames)
```

AST · строки 631–643

```
632 Инициализирует — : ArchiveDirectory(InArchiveDirectory) , MaxInMemoryFrames(InMaxInMemoryFrames)
635 Записывает в FrameReady значение FPlatformProcess::GetSynchEventFromPool()
638 Объявляет — auto& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
639 Вызывает PlatformFile.DeleteDirectoryRecursively(*ArchiveDirectory)
641 Записывает в TotalArchivedFrames значение 0
642 Вызывает InMemoryFrames.Reserve(MaxInMemoryFrames)
```

<a id="sym-1162091"></a>

## FCapturedFrames::~FCapturedFrames

Source/Runtime/AVIWriter/Private/AVIWriter.cpp, строка 645 · function

```
FCapturedFrames::~FCapturedFrames()
```

AST · строки 645–649

```
647 Вызывает FPlatformProcess::ReturnSynchEventToPool(FrameReady)
648 Вызывает FPlatformFileManager::Get().GetPlatformFile().DeleteDirectoryRecursively(*ArchiveDirectory)
```

<a id="sym-1162092"></a>

## FCapturedFrames::Add

Source/Runtime/AVIWriter/Private/AVIWriter.cpp, строка 651 · function

```
void FCapturedFrames::Add(FCapturedFrame Frame)
```

AST · строки 651–680

```
653 Объявляет — bool bShouldArchive = false;
655 Объявляет — FScopeLock Lock(&ArchiveFrameMutex);
656 Записывает в bShouldArchive значение ArchivedFrames.Num() != 0
659 Если (!bShouldArchive)
661   Объявляет — FScopeLock Lock(&InMemoryFrameMutex);
662   Если (InMemoryFrames.Num() < MaxInMemoryFrames)
664     Вызывает InMemoryFrames.Add(MoveTemp(Frame))
666   Иначе
668     Записывает в bShouldArchive значение true
672 Если (bShouldArchive)
674   Вызывает ArchiveFrame(MoveTemp(Frame))
676 Иначе
678   Вызывает FrameReady->Trigger()
```

<a id="sym-1162093"></a>

## operator <<

Source/Runtime/AVIWriter/Private/AVIWriter.cpp, строка 682 · function

```
FArchive & operator <<(FArchive & Ar,FCapturedFrame & Frame)
```

Границы Ctags · строки 682–689

```
684 Операция — Ar << Frame.StartTimeSeconds
685 Операция — Ar << Frame.EndTimeSeconds
686 Операция — Ar << Frame.FrameIndex
687 Операция — Ar << Frame.FrameData
688 Возвращает Ar
```

<a id="sym-1162094"></a>

## FCapturedFrames::ArchiveFrame

Source/Runtime/AVIWriter/Private/AVIWriter.cpp, строка 691 · function

```
void FCapturedFrames::ArchiveFrame(FCapturedFrame Frame)
```

AST · строки 691–713

```
693 Объявляет — auto& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
694 Если (!PlatformFile.DirectoryExists(*ArchiveDirectory))
696   Вызывает PlatformFile.CreateDirectory(*ArchiveDirectory)
700 Объявляет — uint32 ArchivedFrameIndex = ++TotalArchivedFrames;
702 Объявляет — FString Filename = ArchiveDirectory / FString::Printf(TEXT("%d.frame"), ArchivedFrameIndex);
703 Объявляет — TUniquePtr<FArchive> Archive(IFileManager::Get().CreateFileWriter(*Filename));
704 Если (ensure(Archive.IsValid()))
706   Операция — *Archive << Frame
707   Вызывает Archive->Close()
710   Объявляет — FScopeLock Lock(&ArchiveFrameMutex);
711   Вызывает ArchivedFrames.Add(ArchivedFrameIndex)
```

<a id="sym-1162095"></a>

## FCapturedFrames::UnArchiveFrame

Source/Runtime/AVIWriter/Private/AVIWriter.cpp, строка 715 · function

```
TOptional<FCapturedFrame> FCapturedFrames::UnArchiveFrame(uint32 FrameIndex) const
```

AST · строки 715–730

```
717 Объявляет — FString Filename = ArchiveDirectory / FString::Printf(TEXT("%d.frame"), FrameIndex);
718 Объявляет — TUniquePtr<FArchive> Archive(IFileManager::Get().CreateFileReader(*Filename));
719 Если (ensure(Archive.IsValid()))
721   Объявляет — FCapturedFrame Frame;
722   Операция — *Archive << Frame
723   Вызывает Archive->Close()
725   Вызывает FPlatformFileManager::Get().GetPlatformFile().DeleteFile(*Filename)
726   Возвращает MoveTemp(Frame)
729 Возвращает TOptional<FCapturedFrame>()
```

<a id="sym-1162096"></a>

## FCapturedFrames::StartUnArchiving

Source/Runtime/AVIWriter/Private/AVIWriter.cpp, строка 732 · function

```
void FCapturedFrames::StartUnArchiving()
```

AST · строки 732–769

```
734 Если (UnarchiveTask.IsSet())
736   Завершает вызов без значения
739 Записывает в UnarchiveTask значение Async(EAsyncExecution::Thread, [this]{ // Attempt to unarchive any archived frames ArchiveFrameMutex.Lock(); TArray<uint32> ArchivedFramesToGet = ArchivedFrames; ArchiveFrameMutex.Unlock(); int32 MaxNumToProcess = FMath::Min(ArchivedFramesToGet.Num(), MaxInMemoryFrames); for (int32 Index = 0; Index < MaxNumToProcess; ++Index) { TOptional<FCapturedFrame> Frame = UnArchiveFrame(ArchivedFramesToGet[Index]); if (Frame.IsSet()) { FScopeLock Lock(&InMemoryFrameMutex); InMemoryFrames.Add(MoveTemp(Frame.GetValue())); } } if (MaxNumToProcess) { // Only remove the archived frame indices once we have fully processed them (so that FCapturedFrames::Add knows when to archive frames) { FScopeLock Lock(&ArchiveFrameMutex); ArchivedFrames.RemoveAt(0, MaxNumToProcess, EAllowShrinking::No); } FrameReady->Trigger(); } })
```

<a id="sym-1162097"></a>

## FCapturedFrames::StartUnArchiving::__anonb269d6fc0202

Source/Runtime/AVIWriter/Private/AVIWriter.cpp, строка 739 · function

```
FCapturedFrames::StartUnArchiving::__anonb269d6fc0202
```

Лямбда AST · строки 739–768

```
739 Захват лямбды — [this]
742 Вызывает ArchiveFrameMutex.Lock()
743 Объявляет — TArray<uint32> ArchivedFramesToGet = ArchivedFrames;
744 Вызывает ArchiveFrameMutex.Unlock()
746 Объявляет — int32 MaxNumToProcess = FMath::Min(ArchivedFramesToGet.Num(), MaxInMemoryFrames);
747 Цикл — for (int32 Index = 0; Index < MaxNumToProcess; ++Index)
749   Объявляет — TOptional<FCapturedFrame> Frame = UnArchiveFrame(ArchivedFramesToGet[Index]);
751   Если (Frame.IsSet())
753     Объявляет — FScopeLock Lock(&InMemoryFrameMutex);
754     Вызывает InMemoryFrames.Add(MoveTemp(Frame.GetValue()))
758 Если (MaxNumToProcess)
762   Объявляет — FScopeLock Lock(&ArchiveFrameMutex);
763   Вызывает ArchivedFrames.RemoveAt(0, MaxNumToProcess, EAllowShrinking::No)
766   Вызывает FrameReady->Trigger()
```

<a id="sym-1162098"></a>

## FCapturedFrames::ReadFrames

Source/Runtime/AVIWriter/Private/AVIWriter.cpp, строка 771 · function

```
TArray<FCapturedFrame> FCapturedFrames::ReadFrames(uint32 WaitTimeMs)
```

AST · строки 771–793

```
773 Если (!FrameReady->Wait(WaitTimeMs))
775   Вызывает StartUnArchiving()
776   Возвращает TArray<FCapturedFrame>()
779 Записывает в UnarchiveTask значение TOptional<TFuture<void>>()
781 Объявляет — TArray<FCapturedFrame> Frames;
782 Вызывает Frames.Reserve(MaxInMemoryFrames)
786 Объявляет — FScopeLock Lock(&InMemoryFrameMutex);
787 Вызывает Swap(Frames, InMemoryFrames)
790 Вызывает StartUnArchiving()
792 Возвращает Frames
```

<a id="sym-1162099"></a>

## FCapturedFrames::GetNumOutstandingFrames

Source/Runtime/AVIWriter/Private/AVIWriter.cpp, строка 795 · function

```
int32 FCapturedFrames::GetNumOutstandingFrames() const
```

AST · строки 795–809

```
797 Объявляет — int32 TotalNumFrames = 0;
799 Объявляет — FScopeLock Lock(&InMemoryFrameMutex);
800 Обновляет TotalNumFrames операцией += с InMemoryFrames.Num()
804 Объявляет — FScopeLock Lock(&ArchiveFrameMutex);
805 Обновляет TotalNumFrames операцией += с ArchivedFrames.Num()
808 Возвращает TotalNumFrames
```

<a id="sym-1162100"></a>

## FAVIWriter::~FAVIWriter

Source/Runtime/AVIWriter/Private/AVIWriter.cpp, строка 811 · function

```
FAVIWriter::~FAVIWriter()
```

AST · строки 811–813

```
812 Пустое тело функции.
```

<a id="sym-1162101"></a>

## FAVIWriter::Update

Source/Runtime/AVIWriter/Private/AVIWriter.cpp, строка 815 · function

```
void FAVIWriter::Update(double FrameTimeSeconds,TArray<FColor> FrameData)
```

AST · строки 815–840

```
817 Если (bCapturing && FrameData.Num())
819   Объявляет — double FrameLength = double(Options.CaptureFramerateDenominator) / Options.CaptureFramerateNumerator;
820   Объявляет — double FrameStart = FrameNumber * FrameLength;
821   Объявляет — FCapturedFrame Frame(FrameStart, FrameStart + FrameLength, FrameNumber, MoveTemp(FrameData));
823   Объявляет — FEvent* SyncEvent = nullptr;
824   Если (Options.bSynchronizeFrames)
826     Записывает в SyncEvent значение FPlatformProcess::GetSynchEventFromPool()
827     Записывает в Frame.FrameProcessedEvent значение SyncEvent
831   Вызывает CapturedFrames->Add(MoveTemp(Frame))
832   Операция — FrameNumber++
834   Если (SyncEvent)
836     Вызывает SyncEvent->Wait(MAX_uint32)
837     Вызывает FPlatformProcess::ReturnSynchEventToPool(SyncEvent)
```

<a id="sym-1162102"></a>

## FAVIWriter::CreateInstance

Source/Runtime/AVIWriter/Private/AVIWriter.cpp, строка 842 · function

```
FAVIWriter * FAVIWriter::CreateInstance(const FAVIWriterOptions & InOptions)
```

AST · строки 842–851

```
844 Ветка препроцессора — #if PLATFORM_WINDOWS && WITH_UNREAL_DEVELOPER_TOOLS
845   Возвращает new FAVIWriterWin(InOptions)
846   Ветка препроцессора — #elif PLATFORM_MAC && WITH_UNREAL_DEVELOPER_TOOLS
847     Возвращает new FAVIWriterMac(InOptions)
848     Ветка препроцессора — #else
849       Возвращает nullptr
```

<a id="sym-1162103"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/AVIWriter/Private/CapturePin.cpp, строка 8 · prototype

```
DEFINE_LOG_CATEGORY(LogMovieCapture)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1162104"></a>

## FCapturePin::FCapturePin

Source/Runtime/AVIWriter/Private/CapturePin.cpp, строка 13 · function

```
FCapturePin::FCapturePin(HRESULT * phr,CSource * pFilter,const FAVIWriter & InWriter)
```

AST · строки 13–20

```
14 Инициализирует — : CSourceStream(NAME("Push Source"), phr, pFilter, L"Capture") , FrameLength(FMath::TruncToInt64(UNITS / (InWriter.Options.CaptureFramerateNumerator / (double)InWriter.Options.CaptureFramerateDenominator))) , Writer(InWriter)
18 Записывает в ImageWidth значение Writer.GetWidth()
19 Записывает в ImageHeight значение Writer.GetHeight()
```

<a id="sym-1162105"></a>

## FCapturePin::~FCapturePin

Source/Runtime/AVIWriter/Private/CapturePin.cpp, строка 22 · function

```
FCapturePin::~FCapturePin()
```

AST · строки 22–24

```
23 Пустое тело функции.
```

<a id="sym-1162106"></a>

## FCapturePin::GetMediaType

Source/Runtime/AVIWriter/Private/CapturePin.cpp, строка 41 · function

```
HRESULT FCapturePin::GetMediaType(int32 iPosition,CMediaType * pmt)
```

AST · строки 41–97

```
43 Вызывает CheckPointer(pmt,E_POINTER)
44 Объявляет — CAutoLock cAutoLock(m_pFilter->pStateLock());
46 Если (iPosition < 0)
48   Возвращает E_INVALIDARG
52 Если (iPosition > 4)
54   Возвращает VFW_S_NO_MORE_ITEMS
57 Объявляет — VIDEOINFO *pvi = (VIDEOINFO *) pmt->AllocFormatBuffer(sizeof(VIDEOINFO));
58 Если (NULL == pvi)
60   Возвращает (E_OUTOFMEMORY)
64 Вызывает ZeroMemory(pvi, sizeof(VIDEOINFO))
71 Записывает в pvi->bmiHeader.biCompression значение BI_RGB
72 Записывает в pvi->bmiHeader.biBitCount значение 32
75 Записывает в pvi->bmiHeader.biSize значение sizeof(BITMAPINFOHEADER)
76 Записывает в pvi->bmiHeader.biWidth значение ImageWidth
77 Записывает в pvi->bmiHeader.biHeight значение ImageHeight
78 Записывает в pvi->bmiHeader.biPlanes значение 1
79 Записывает в pvi->bmiHeader.biSizeImage значение GetBitmapSize(&pvi->bmiHeader)
80 Записывает в pvi->bmiHeader.biClrImportant значение 0
81 Записывает в pvi->AvgTimePerFrame значение FrameLength
83 Вызывает SetRectEmpty(&(pvi->rcSource))
84 Вызывает SetRectEmpty(&(pvi->rcTarget))
86 Вызывает pmt->SetType(&MEDIATYPE_Video)
87 Вызывает pmt->SetFormatType(&FORMAT_VideoInfo)
88 Вызывает pmt->SetTemporalCompression(true)
92 Вызывает pmt->SetSubtype(&MEDIASUBTYPE_RGB32)
93 Вызывает pmt->SetSampleSize(pvi->bmiHeader.biSizeImage)
95 Возвращает NOERROR
```

<a id="sym-1162107"></a>

## FCapturePin::CheckMediaType

Source/Runtime/AVIWriter/Private/CapturePin.cpp, строка 107 · function

```
HRESULT FCapturePin::CheckMediaType(const CMediaType * pMediaType)
```

AST · строки 107–148

```
109 Вызывает CheckPointer(pMediaType,E_POINTER)
111 Если ((*(pMediaType->Type()) != MEDIATYPE_Video) || // we only output video !(pMediaType->IsFixedSize()))
114   Возвращает E_INVALIDARG
118 Объявляет — const GUID *SubType = pMediaType->Subtype();
119 Если (SubType == NULL)
121   Возвращает E_INVALIDARG
124 Если (*SubType != MEDIASUBTYPE_RGB32)
126   Возвращает E_INVALIDARG
130 Объявляет — VIDEOINFO *pvi = (VIDEOINFO *) pMediaType->Format();
132 Если (pvi == NULL)
134   Возвращает E_INVALIDARG
138 Если ( pvi->bmiHeader.biWidth != ImageWidth || abs(pvi->bmiHeader.biHeight) != ImageHeight)
143   Возвращает E_INVALIDARG
146 Возвращает S_OK
```

<a id="sym-1162108"></a>

## FCapturePin::DecideBufferSize

Source/Runtime/AVIWriter/Private/CapturePin.cpp, строка 158 · function

```
HRESULT FCapturePin::DecideBufferSize(IMemAllocator * pAlloc,ALLOCATOR_PROPERTIES * pProperties)
```

AST · строки 158–191

```
160 Вызывает CheckPointer(pAlloc,E_POINTER)
161 Вызывает CheckPointer(pProperties,E_POINTER)
163 Объявляет — CAutoLock cAutoLock(m_pFilter->pStateLock());
164 Объявляет — HRESULT hr = NOERROR;
166 Объявляет — VIDEOINFO *pvi = (VIDEOINFO *) m_mt.Format();
167 Записывает в pProperties->cBuffers значение 1
168 Записывает в pProperties->cbBuffer значение pvi->bmiHeader.biSizeImage
170 Вызывает check(pProperties->cbBuffer)
175 Объявляет — ALLOCATOR_PROPERTIES Actual;
176 Записывает в hr значение pAlloc->SetProperties(pProperties,&Actual)
177 Если (FAILED(hr))
179   Возвращает hr
183 Если (Actual.cbBuffer < pProperties->cbBuffer)
185   Возвращает E_FAIL
188 Вызывает check(Actual.cBuffers == 1)
189 Возвращает NOERROR
```

<a id="sym-1162109"></a>

## FCapturePin::SetMediaType

Source/Runtime/AVIWriter/Private/CapturePin.cpp, строка 199 · function

```
HRESULT FCapturePin::SetMediaType(const CMediaType * pMediaType)
```

AST · строки 199–224

```
201 Объявляет — CAutoLock cAutoLock(m_pFilter->pStateLock());
204 Объявляет — HRESULT hr = CSourceStream::SetMediaType(pMediaType);
206 Если (SUCCEEDED(hr))
208   Объявляет — VIDEOINFO * pvi = (VIDEOINFO *) m_mt.Format();
209   Если (pvi == NULL)
211     Возвращает E_UNEXPECTED
214   Если (pvi->bmiHeader.biBitCount == 32)
216     Возвращает S_OK
221 Вызывает check(false)
222 Возвращает E_INVALIDARG
```

<a id="sym-1162110"></a>

## FCapturePin::FillBuffer

Source/Runtime/AVIWriter/Private/CapturePin.cpp, строка 229 · function

```
HRESULT FCapturePin::FillBuffer(IMediaSample * pSample)
```

AST · строки 229–274

```
231 Объявляет — uint8 *pData;
232 Объявляет — long cbData;
234 Вызывает CheckPointer(pSample, E_POINTER)
236 Объявляет — CAutoLock cAutoLockShared(&SharedState);
239 Вызывает pSample->GetPointer(&pData)
240 Записывает в cbData значение pSample->GetSize()
243 Вызывает check(m_mt.formattype == FORMAT_VideoInfo)
245 Объявляет — VIDEOINFOHEADER *pVih = (VIDEOINFOHEADER*)m_mt.pbFormat;
247 Если (pData)
249   Объявляет — uint32 BytesPerRow = sizeof(FColor) * ImageWidth;
252   Цикл — for (int32 Row = ImageHeight - 1; Row >= 0; --Row, pData += BytesPerRow)
254     Объявляет — const FColor* Read = &CurrentFrame->FrameData.GetData()[ImageWidth * Row];
255     Вызывает FMemory::Memcpy(pData, Read, BytesPerRow)
263 Объявляет — REFERENCE_TIME StartTime = FMath::TruncToInt64(UNITS * CurrentFrame->StartTimeSeconds);
264 Объявляет — REFERENCE_TIME StopTime = FMath::TruncToInt64(UNITS * CurrentFrame->EndTimeSeconds);
265 Вызывает pSample->SetTime(&StartTime, &StopTime)
267 Объявляет — REFERENCE_TIME StartMediaTime = CurrentFrame->FrameIndex;
268 Объявляет — REFERENCE_TIME StopMediaTime = CurrentFrame->FrameIndex+1;
269 Вызывает pSample->SetMediaTime(&StartMediaTime, &StopMediaTime)
271 Вызывает pSample->SetSyncPoint(true)
273 Возвращает S_OK
```

<a id="sym-1162111"></a>

## FCapturePin::DoBufferProcessingLoop

Source/Runtime/AVIWriter/Private/CapturePin.cpp, строка 277 · function

```
HRESULT FCapturePin::DoBufferProcessingLoop(void)
```

AST с фрагментами · строки 277–328

```
279 Операция — ON_SCOPE_EXIT { static_cast<FCaptureSource*>(m_pFilter)->OnFinishedCapturing(); }
284 Вызывает OnThreadStartPlay()
286 Объявляет — bool bPaused = false, bShutdownRequested = false;
287 Цикл — for (;;)
289   Объявляет — Command com;
290   Если (CheckRequest(&com))
292     Выбор ветви — switch(com)
294       Ветка CMD_RUN
295       Ветка CMD_PAUSE
296         Записывает в bPaused значение com == CMD_PAUSE
297         Вызывает Reply(NOERROR)
298         Выходит из ближайшего цикла или switch — break;
300       Ветка CMD_STOP
301         Выходит из ближайшего цикла или switch — break;
303       Ветка default
304         Вызывает Reply((uint32) E_UNEXPECTED)
305         Выходит из ближайшего цикла или switch — break;
309   Записывает в bShutdownRequested значение bShutdownRequested || !static_cast<FCaptureSource*>(m_pFilter)->ShouldCapture()
311   Если (!bPaused)
313     Объявляет — TOptional<HRESULT> Result = ProcessFrames();
314     Если (Result.IsSet())
316       Возвращает Result.GetValue()
320   Если (bShutdownRequested && (bPaused || Writer.GetNumOutstandingFrames() == 0))
323     Выходит из ближайшего цикла или switch — break;
327 Возвращает S_FALSE
```

<a id="sym-1162112"></a>

## FCapturePin::ProcessFrames

Source/Runtime/AVIWriter/Private/CapturePin.cpp, строка 330 · function

```
TOptional<HRESULT> FCapturePin::ProcessFrames()
```

AST · строки 330–374

```
332 Объявляет — uint32 WaitTimeMs = 100;
333 Объявляет — TArray<FCapturedFrame> PendingFrames = Writer.GetFrameData(WaitTimeMs);
336 Цикл — for (int32 FrameIndex = 0; FrameIndex < PendingFrames.Num(); ++FrameIndex)
338   Записывает в CurrentFrame значение &PendingFrames[FrameIndex]
339   Объявляет — IMediaSample *pSample = nullptr;
341   Объявляет — HRESULT hr;
342   Записывает в hr значение GetDeliveryBuffer(&pSample,NULL,NULL,0)
343   Если (FAILED(hr))
345     Вызывает UE_LOGF(LogMovieCapture, Warning, "Failed to get delivery buffer: %08x; Stopping.", hr)
346     Возвращает S_OK
349   Записывает в hr значение FillBuffer(pSample)
350   Если (FAILED(hr))
352     Вызывает pSample->Release()
353     Вызывает UE_LOGF(LogMovieCapture, Warning, "Failed to fill sample buffer: %08x; Stopping.", hr)
354     Возвращает S_OK
357   Записывает в hr значение Deliver(pSample)
358   Вызывает pSample->Release()
361   Если (hr != S_OK)
363     Вызывает UE_LOGF(LogMovieCapture, Warning, "Deliver() returned %08x; Stopping.", hr)
364     Возвращает S_OK
367   Если (CurrentFrame->FrameProcessedEvent)
369     Вызывает CurrentFrame->FrameProcessedEvent->Trigger()
373 Возвращает TOptional<HRESULT>()
```

<a id="sym-1162113"></a>

## FCapturePin::ProcessFrames

Source/Runtime/AVIWriter/Private/CapturePin.h, строка 66 · prototype

```
TOptional<HRESULT> FCapturePin::ProcessFrames()
```

[Разбор связанной реализации](symbols-1163.md#sym-1162112)

<a id="sym-1162114"></a>

## FCapturePin::FCapturePin

Source/Runtime/AVIWriter/Private/CapturePin.h, строка 70 · prototype

```
FCapturePin::FCapturePin(HRESULT * phr,CSource * pFilter,const FAVIWriter & InWriter)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162104)

<a id="sym-1162115"></a>

## FCapturePin::~FCapturePin

Source/Runtime/AVIWriter/Private/CapturePin.h, строка 71 · prototype

```
FCapturePin::~FCapturePin()
```

[Разбор связанной реализации](symbols-1163.md#sym-1162105)

<a id="sym-1162116"></a>

## FCapturePin::DecideBufferSize

Source/Runtime/AVIWriter/Private/CapturePin.h, строка 74 · prototype

```
HRESULT FCapturePin::DecideBufferSize(IMemAllocator * pAlloc,ALLOCATOR_PROPERTIES * pRequest)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162108)

Комментарий исходника

```
Override the version that offers exactly one media type
```

<a id="sym-1162117"></a>

## FCapturePin::FillBuffer

Source/Runtime/AVIWriter/Private/CapturePin.h, строка 75 · prototype

```
HRESULT FCapturePin::FillBuffer(IMediaSample * pSample)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162110)

<a id="sym-1162118"></a>

## FCapturePin::DoBufferProcessingLoop

Source/Runtime/AVIWriter/Private/CapturePin.h, строка 78 · prototype

```
HRESULT FCapturePin::DoBufferProcessingLoop(void)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162111)

Комментарий исходника

```
the loop executed while running
```

<a id="sym-1162119"></a>

## FCapturePin::SetMediaType

Source/Runtime/AVIWriter/Private/CapturePin.h, строка 81 · prototype

```
HRESULT FCapturePin::SetMediaType(const CMediaType * pMediaType)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162109)

Комментарий исходника

```
Set the agreed media type and set up the necessary parameters
```

<a id="sym-1162120"></a>

## FCapturePin::CheckMediaType

Source/Runtime/AVIWriter/Private/CapturePin.h, строка 84 · prototype

```
HRESULT FCapturePin::CheckMediaType(const CMediaType * pMediaType)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162107)

Комментарий исходника

```
Support multiple display formats
```

<a id="sym-1162121"></a>

## FCapturePin::GetMediaType

Source/Runtime/AVIWriter/Private/CapturePin.h, строка 85 · prototype

```
HRESULT FCapturePin::GetMediaType(int32 iPosition,CMediaType * pmt)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162106)

<a id="sym-1162122"></a>

## FCapturePin::Notify

Source/Runtime/AVIWriter/Private/CapturePin.h, строка 91 · function

```
STDMETHODIMP FCapturePin::Notify(IBaseFilter * pSelf,Quality q)
```

AST · строки 91–94

```
93 Возвращает E_FAIL
```

<a id="sym-1162123"></a>

## FCaptureSource::FCaptureSource

Source/Runtime/AVIWriter/Private/CaptureSource.cpp, строка 14 · function

```
FCaptureSource::FCaptureSource(const FAVIWriter & Writer)
```

AST · строки 14–22

```
15 Инициализирует — : CSource(NAME("ViewportCaptureFilter"), nullptr, CLSID_ViewportCaptureSource)
17 Объявляет — HRESULT hr;
18 Операция — new FCapturePin(&hr, this, Writer)
20 Записывает в ShutdownEvent значение FPlatformProcess::GetSynchEventFromPool()
21 Записывает в bShutdownRequested значение false
```

<a id="sym-1162124"></a>

## FCaptureSource::~FCaptureSource

Source/Runtime/AVIWriter/Private/CaptureSource.cpp, строка 24 · function

```
FCaptureSource::~FCaptureSource()
```

Передаёт управление FPlatformProcess::ReturnSynchEventToPool с аргументами ShutdownEvent. Сам вызов записан как отдельная инструкция.

AST · строки 24–27

```
26 Вызывает FPlatformProcess::ReturnSynchEventToPool(ShutdownEvent)
```

<a id="sym-1162125"></a>

## FCaptureSource::StopCapturing

Source/Runtime/AVIWriter/Private/CaptureSource.cpp, строка 29 · function

```
void FCaptureSource::StopCapturing()
```

AST · строки 29–33

```
31 Записывает в bShutdownRequested значение true
32 Вызывает ShutdownEvent->Wait(~0)
```

<a id="sym-1162126"></a>

## FCaptureSource::OnFinishedCapturing

Source/Runtime/AVIWriter/Private/CaptureSource.cpp, строка 35 · function

```
void FCaptureSource::OnFinishedCapturing()
```

Передаёт управление ShutdownEvent->Trigger без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 35–38

```
37 Вызывает ShutdownEvent->Trigger()
```

<a id="sym-1162127"></a>

## FCaptureSource::FCaptureSource

Source/Runtime/AVIWriter/Private/CaptureSource.h, строка 43 · prototype

```
FCaptureSource::FCaptureSource(const FAVIWriter & Writer)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162123)

<a id="sym-1162128"></a>

## FCaptureSource::~FCaptureSource

Source/Runtime/AVIWriter/Private/CaptureSource.h, строка 44 · prototype

```
FCaptureSource::~FCaptureSource()
```

[Разбор связанной реализации](symbols-1163.md#sym-1162124)

<a id="sym-1162129"></a>

## FCaptureSource::StopCapturing

Source/Runtime/AVIWriter/Private/CaptureSource.h, строка 46 · prototype

```
void FCaptureSource::StopCapturing()
```

[Разбор связанной реализации](symbols-1163.md#sym-1162125)

<a id="sym-1162130"></a>

## FCaptureSource::OnFinishedCapturing

Source/Runtime/AVIWriter/Private/CaptureSource.h, строка 47 · prototype

```
void FCaptureSource::OnFinishedCapturing()
```

[Разбор связанной реализации](symbols-1163.md#sym-1162126)

<a id="sym-1162131"></a>

## FCaptureSource::ShouldCapture

Source/Runtime/AVIWriter/Private/CaptureSource.h, строка 48 · function

```
bool FCaptureSource::ShouldCapture() const
```

Возвращает результат применения оператора ! к bShutdownRequested.

AST · строки 48–48

```
48 Возвращает !bShutdownRequested
```

<a id="sym-1162132"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/AVIWriter/Public/AVIWriter.h, строка 28 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogMovieCapture,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1162133"></a>

## DECLARE_DELEGATE_RetVal_TwoParams

Source/Runtime/AVIWriter/Public/AVIWriter.h, строка 30 · prototype

```
DECLARE_DELEGATE_RetVal_TwoParams(FString,FResolveFileFormat,const FString &,const FString &)
```

Явное объявление · строки 30–30

```
Объявляет одноадресный делегат. Аргументы объявления — (FString,FResolveFileFormat,const FString &,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-1162134"></a>

## FAVIWriterOptions::FAVIWriterOptions

Source/Runtime/AVIWriter/Public/AVIWriter.h, строка 35 · function

```
FAVIWriterOptions::FAVIWriterOptions()
```

AST · строки 35–42

```
36 Инициализирует — : OutputFilename(FPaths::VideoCaptureDir() / TEXT("Capture.avi")) , CaptureFramerateNumerator(30) , CaptureFramerateDenominator(1) , bSynchronizeFrames(false) , Width(0) , Height(0)
42 Пустое тело функции.
```

<a id="sym-1162135"></a>

## FCapturedFrame::FCapturedFrame

Source/Runtime/AVIWriter/Public/AVIWriter.h, строка 70 · function

```
FCapturedFrame::FCapturedFrame()
```

AST · строки 70–73

```
71 Инициализирует — : StartTimeSeconds(), EndTimeSeconds(), FrameIndex(), FrameProcessedEvent(nullptr)
72 Пустое тело функции.
```

<a id="sym-1162136"></a>

## FCapturedFrame::FCapturedFrame

Source/Runtime/AVIWriter/Public/AVIWriter.h, строка 75 · prototype

```
FCapturedFrame::FCapturedFrame(double InStartTimeSeconds,double InEndTimeSeconds,uint32 InFrameIndex,TArray<FColor> InFrameData)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162088)

<a id="sym-1162137"></a>

## FCapturedFrame::~FCapturedFrame

Source/Runtime/AVIWriter/Public/AVIWriter.h, строка 76 · prototype

```
FCapturedFrame::~FCapturedFrame()
```

[Разбор связанной реализации](symbols-1163.md#sym-1162089)

<a id="sym-1162138"></a>

## FCapturedFrame::FCapturedFrame

Source/Runtime/AVIWriter/Public/AVIWriter.h, строка 78 · function

```
FCapturedFrame::FCapturedFrame(FCapturedFrame && In)
```

AST · строки 78–78

```
78 Инициализирует — : StartTimeSeconds(In.StartTimeSeconds), EndTimeSeconds(In.EndTimeSeconds), FrameIndex(In.FrameIndex), FrameData(MoveTemp(In.FrameData)), FrameProcessedEvent(In.FrameProcessedEvent)
78 Пустое тело функции.
```

<a id="sym-1162139"></a>

## FCapturedFrame::operator =

Source/Runtime/AVIWriter/Public/AVIWriter.h, строка 79 · function

```
FCapturedFrame & FCapturedFrame::operator =(FCapturedFrame && In)
```

Границы Ctags · строки 79–79

```
79 Записывает в StartTimeSeconds значение In.StartTimeSeconds
79 Записывает в EndTimeSeconds значение In.EndTimeSeconds
79 Записывает в FrameIndex значение In.FrameIndex
79 Записывает в FrameData значение MoveTemp(In.FrameData)
79 Записывает в FrameProcessedEvent значение In.FrameProcessedEvent
79 Возвращает *this
```

<a id="sym-1162140"></a>

## FCapturedFrames::FCapturedFrames

Source/Runtime/AVIWriter/Public/AVIWriter.h, строка 97 · prototype

```
FCapturedFrames::FCapturedFrames(const FString & InArchiveDirectory,int32 InMaxInMemoryFrames)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162090)

Комментарий исходника

```
Construct from a directory to place archives in, and a maximum number of frames we can hold in
```

<a id="sym-1162141"></a>

## FCapturedFrames::~FCapturedFrames

Source/Runtime/AVIWriter/Public/AVIWriter.h, строка 98 · prototype

```
FCapturedFrames::~FCapturedFrames()
```

[Разбор связанной реализации](symbols-1163.md#sym-1162091)

<a id="sym-1162142"></a>

## FCapturedFrames::Add

Source/Runtime/AVIWriter/Public/AVIWriter.h, строка 101 · prototype

```
void FCapturedFrames::Add(FCapturedFrame Frame)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162092)

Комментарий исходника

```
Add a captured frame to this container. Only to be called from the owner tasread.
```

<a id="sym-1162143"></a>

## FCapturedFrames::ReadFrames

Source/Runtime/AVIWriter/Public/AVIWriter.h, строка 104 · prototype

```
TArray<FCapturedFrame> FCapturedFrames::ReadFrames(uint32 WaitTimeMs)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162098)

Комментарий исходника

```
Read frames from this container (potentially from a thread)
```

<a id="sym-1162144"></a>

## FCapturedFrames::GetNumOutstandingFrames

Source/Runtime/AVIWriter/Public/AVIWriter.h, строка 107 · prototype

```
int32 FCapturedFrames::GetNumOutstandingFrames() const
```

[Разбор связанной реализации](symbols-1163.md#sym-1162099)

Комментарий исходника

```
Retrieve the number of oustanding frames we have not processed yet
```

<a id="sym-1162145"></a>

## FCapturedFrames::ArchiveFrame

Source/Runtime/AVIWriter/Public/AVIWriter.h, строка 112 · prototype

```
void FCapturedFrames::ArchiveFrame(FCapturedFrame Frame)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162094)

Комментарий исходника

```
Archive a frame
```

<a id="sym-1162146"></a>

## FCapturedFrames::UnArchiveFrame

Source/Runtime/AVIWriter/Public/AVIWriter.h, строка 115 · prototype

```
TOptional<FCapturedFrame> FCapturedFrames::UnArchiveFrame(uint32 FrameIndex) const
```

[Разбор связанной реализации](symbols-1163.md#sym-1162095)

Комментарий исходника

```
Unarchive a frame represented by the given unique index
```

<a id="sym-1162147"></a>

## FCapturedFrames::StartUnArchiving

Source/Runtime/AVIWriter/Public/AVIWriter.h, строка 118 · prototype

```
void FCapturedFrames::StartUnArchiving()
```

[Разбор связанной реализации](symbols-1163.md#sym-1162096)

Комментарий исходника

```
Start a task to unarchive some frames
```

<a id="sym-1162148"></a>

## FAVIWriter::FAVIWriter

Source/Runtime/AVIWriter/Public/AVIWriter.h, строка 151 · function

```
FAVIWriter::FAVIWriter(const FAVIWriterOptions & InOptions)
```

AST · строки 151–156

```
152 Инициализирует — : bCapturing(false) , FrameNumber(0) , Options(InOptions)
155 Пустое тело функции.
```

<a id="sym-1162149"></a>

## FAVIWriter::~FAVIWriter

Source/Runtime/AVIWriter/Public/AVIWriter.h, строка 170 · prototype

```
FAVIWriter::~FAVIWriter()
```

[Разбор связанной реализации](symbols-1163.md#sym-1162100)

Комментарий исходника

```
Public destruction
```

<a id="sym-1162150"></a>

## FAVIWriter::CreateInstance

Source/Runtime/AVIWriter/Public/AVIWriter.h, строка 176 · prototype

```
FAVIWriter * FAVIWriter::CreateInstance(const FAVIWriterOptions & InOptions)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162102)

Комментарий исходника

```
Create a new avi writer from the specified options
```

<a id="sym-1162151"></a>

## FAVIWriter::GetFrameData

Source/Runtime/AVIWriter/Public/AVIWriter.h, строка 179 · function

```
TArray<FCapturedFrame> FAVIWriter::GetFrameData(uint32 WaitTimeMs) const
```

AST · строки 179–182

```
181 Возвращает CapturedFrames.IsValid() ? CapturedFrames->ReadFrames(WaitTimeMs) : TArray<FCapturedFrame>()
```

<a id="sym-1162152"></a>

## FAVIWriter::GetNumOutstandingFrames

Source/Runtime/AVIWriter/Public/AVIWriter.h, строка 185 · function

```
int32 FAVIWriter::GetNumOutstandingFrames() const
```

AST · строки 185–188

```
187 Возвращает CapturedFrames.IsValid() ? CapturedFrames->GetNumOutstandingFrames() : 0
```

<a id="sym-1162153"></a>

## FAVIWriter::GetWidth

Source/Runtime/AVIWriter/Public/AVIWriter.h, строка 190 · function

```
uint32 FAVIWriter::GetWidth() const
```

AST · строки 190–193

```
192 Возвращает Options.Width
```

<a id="sym-1162154"></a>

## FAVIWriter::GetHeight

Source/Runtime/AVIWriter/Public/AVIWriter.h, строка 195 · function

```
uint32 FAVIWriter::GetHeight() const
```

AST · строки 195–198

```
197 Возвращает Options.Height
```

<a id="sym-1162155"></a>

## FAVIWriter::GetFrameNumber

Source/Runtime/AVIWriter/Public/AVIWriter.h, строка 200 · function

```
int32 FAVIWriter::GetFrameNumber() const
```

AST · строки 200–203

```
202 Возвращает FrameNumber
```

<a id="sym-1162156"></a>

## FAVIWriter::IsCapturing

Source/Runtime/AVIWriter/Public/AVIWriter.h, строка 205 · function

```
bool FAVIWriter::IsCapturing() const
```

AST · строки 205–208

```
207 Возвращает bCapturing
```

<a id="sym-1162157"></a>

## FAVIWriter::Update

Source/Runtime/AVIWriter/Public/AVIWriter.h, строка 210 · prototype

```
void FAVIWriter::Update(double FrameTimeSeconds,TArray<FColor> FrameData)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162101)

<a id="sym-1162158"></a>

## FAVIWriter::Initialize

Source/Runtime/AVIWriter/Public/AVIWriter.h, строка 212 · prototype

```
void FAVIWriter::Initialize()
```

Явное объявление · строки 212–212

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1162159"></a>

## FAVIWriter::Finalize

Source/Runtime/AVIWriter/Public/AVIWriter.h, строка 213 · prototype

```
void FAVIWriter::Finalize()
```

Явное объявление · строки 213–213

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1162160"></a>

## FAVIWriter::DropFrames

Source/Runtime/AVIWriter/Public/AVIWriter.h, строка 215 · prototype

```
void FAVIWriter::DropFrames(int32 NumFramesToDrop)
```

Явное объявление · строки 215–215

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1162161"></a>

## FADPCMAudioInfo::FADPCMAudioInfo

Source/Runtime/AdpcmAudioDecoder/Module/Private/ADPCMAudioInfo.cpp, строка 43 · function

```
FADPCMAudioInfo::FADPCMAudioInfo(void)
```

AST · строки 43–63

```
44 Инициализирует — : NumConsecutiveReadFailiures(0) , UncompressedBlockSize(0) , CompressedBlockSize(0) , BlockSize(0) , StreamBufferSize(0) , TotalDecodedSize(0) , NumChannels(0) , Format(0) , PreviouslyRequestedChunkIndex(0) , UncompressedBlockData(nullptr) , SamplesPerBlock(0) , FirstChunkSampleDataOffset(0) , FirstChunkSampleDataIndex(0) , bDecompressorReleased(false) , bNewSeekRequest(false) , bSeekPendingRead(false) , bSeekedFowardToNextChunk(false) , TargetSeekFrame(0)
62 Пустое тело функции.
```

<a id="sym-1162162"></a>

## FADPCMAudioInfo::~FADPCMAudioInfo

Source/Runtime/AdpcmAudioDecoder/Module/Private/ADPCMAudioInfo.cpp, строка 65 · function

```
FADPCMAudioInfo::~FADPCMAudioInfo(void)
```

AST · строки 65–72

```
67 Если (UncompressedBlockData != nullptr)
69   Вызывает FMemory::Free(UncompressedBlockData)
70   Записывает в UncompressedBlockData значение nullptr
```

<a id="sym-1162163"></a>

## FADPCMAudioInfo::SeekToTime

Source/Runtime/AdpcmAudioDecoder/Module/Private/ADPCMAudioInfo.cpp, строка 74 · function

```
void FADPCMAudioInfo::SeekToTime(const float InSeekTime)
```

AST · строки 74–84

```
76 Если (bDisableADPCMSeekingCVar)
78   Завершает вызов без значения
81 Объявляет — const uint32 SamplesPerSec = *WaveInfo.pSamplesPerSec;
82 Записывает в TargetSeekFrame значение static_cast<uint32>(InSeekTime * SamplesPerSec)
83 Записывает в bNewSeekRequest значение true
```

<a id="sym-1162164"></a>

## FADPCMAudioInfo::SeekToFrame

Source/Runtime/AdpcmAudioDecoder/Module/Private/ADPCMAudioInfo.cpp, строка 86 · function

```
void FADPCMAudioInfo::SeekToFrame(const uint32 InSeekFrame)
```

AST · строки 86–95

```
88 Если (bDisableADPCMSeekingCVar)
90   Завершает вызов без значения
93 Записывает в TargetSeekFrame значение InSeekFrame
94 Записывает в bNewSeekRequest значение true
```

<a id="sym-1162165"></a>

## FADPCMAudioInfo::SeekToFrameInternal

Source/Runtime/AdpcmAudioDecoder/Module/Private/ADPCMAudioInfo.cpp, строка 97 · function

```
void FADPCMAudioInfo::SeekToFrameInternal(const uint32 InSeekFrame)
```

AST · строки 97–234

```
100 Записывает в CurCompressedChunkData значение nullptr
103 Если (UncompressedBlockData)
105   Вызывает FMemory::Memzero(UncompressedBlockData, NumChannels * UncompressedBlockSize)
108 Объявляет — float SeekTimeSeconds = InSeekFrame / static_cast<float>(*WaveInfo.pSamplesPerSec);
109 Вызывает UE_LOGF(LogAudio, Verbose, "Seeking ADPCM source to %.3f sec", SeekTimeSeconds)
111 Если (InSeekFrame == 0)
113   Записывает в CurrentCompressedBlockIndex значение 0
115   Записывает в CurrentUncompressedBlockSampleIndex значение UncompressedBlockSize / sizeof(uint16)
115   Операция — ;
116   Записывает в CurrentChunkIndex значение FirstChunkSampleDataIndex
117   Записывает в CurrentChunkBufferOffset значение FirstChunkSampleDataOffset
118   Записывает в TotalSamplesStreamed значение 0
120   Вызывает ResetSeekState()
121   Завершает вызов без значения
125 Вызывает check(WaveInfo.pSamplesPerSec != nullptr)
126 Вызывает check(TotalSamplesPerChannel > 1)
128 Объявляет — uint32 SeekedSamples = InSeekFrame;
129 Записывает в TotalSamplesStreamed значение FMath::Min<uint32>(SeekedSamples, TotalSamplesPerChannel - 1)
131 Объявляет — const uint32 HeaderOffset = static_cast<uint32>(WaveInfo.SampleDataStart - SrcBufferData);
133 Если (!StreamingSoundWaveData)
136   Если (Format == WAVE_FORMAT_LPCM)
140     Записывает в TotalSamplesStreamed значение FMath::Clamp<uint32>(SeekedSamples, 0, TotalSamplesPerChannel - 1)
142   Иначе
145     Записывает в SeekedSamples значение FMath::Clamp<uint32>(SeekedSamples, 0, TotalSamplesPerChannel - 1)
148     Записывает в CurrentCompressedBlockIndex значение SeekedSamples / SamplesPerBlock
151     Записывает в TotalSamplesStreamed значение CurrentCompressedBlockIndex * SamplesPerBlock
154 Иначе
156   Если (StreamingSoundWaveData->GetNumChunks() == 0)
158     Вызывает UE_LOGF(LogAudio, Error, "Entered streaming seek path with a non-streaming sound!")
159     Завершает вызов без значения
162   Объявляет — const uint32 TotalStreamingChunks = StreamingSoundWaveData->GetNumChunks();
164   Если (Format == WAVE_FORMAT_ADPCM)
166     Записывает в CurrentCompressedBlockIndex значение TotalSamplesStreamed / SamplesPerBlock
167     Записывает в CurrentChunkIndex значение FirstChunkSampleDataIndex
168     Записывает в CurrentChunkBufferOffset значение FirstChunkSampleDataOffset
170     Объявляет — const int32 ChannelBlockSize = BlockSize * NumChannels;
171     Цикл — for (uint32 BlockIndex = 0; BlockIndex < CurrentCompressedBlockIndex; ++BlockIndex)
173       Объявляет — const uint32 SizeOfChunk = StreamingSoundWaveData->GetSizeOfChunk(CurrentChunkIndex);
174       Если (CurrentChunkBufferOffset + ChannelBlockSize >= SizeOfChunk)
176         Объявляет — const uint32 RemainderAfterEndOfChunk = CurrentChunkBufferOffset + ChannelBlockSize - SizeOfChunk;
177         Вызывает ensureMsgf(RemainderAfterEndOfChunk == 0, TEXT("Found partial ADPCM block of %u samples- Please check FADPCMAudioFormat::SplitDataForStreaming for errors."), RemainderAfterEndOfChunk)
178         Операция — ++CurrentChunkIndex
179         Записывает в CurrentChunkBufferOffset значение 0
181       Иначе
184         Обновляет CurrentChunkBufferOffset операцией += с ChannelBlockSize
187       Если (CurrentChunkIndex >= TotalStreamingChunks)
189         Записывает в CurrentChunkIndex значение FirstChunkSampleDataIndex
190         Записывает в CurrentChunkBufferOffset значение FirstChunkSampleDataOffset
191         Выходит из ближайшего цикла или switch — break;
195   Иначе
195     Если (Format == WAVE_FORMAT_LPCM)
197       Объявляет — const int32 ChannelBlockSize = sizeof(int16) * NumChannels;
198       Объявляет — const uint32 TotalByteSizeToSeek = TotalSamplesStreamed * ChannelBlockSize;
200       Объявляет — uint32 TargetChunkIndex = FirstChunkSampleDataIndex;
201       Объявляет — uint32 SizeOfTargetChunk = StreamingSoundWaveData->GetSizeOfChunk(TargetChunkIndex);
203       Объявляет — uint32 CurrentBytes = 0;
204       Цикл с условием — while (CurrentBytes + SizeOfTargetChunk < TotalByteSizeToSeek)
206         Объявляет — const bool TargetChunkInRange = TargetChunkIndex < TotalStreamingChunks;
207         Вызывает ensure(TargetChunkInRange)
209         Если (!TargetChunkInRange)
211           Выходит из ближайшего цикла или switch — break;
214         Операция — ++TargetChunkIndex
215         Обновляет CurrentBytes операцией += с SizeOfTargetChunk
216         Обновляет CurrentChunkBufferOffset операцией -= с SizeOfTargetChunk
217         Записывает в SizeOfTargetChunk значение StreamingSoundWaveData->GetSizeOfChunk(TargetChunkIndex)
220       Вызывает check(CurrentBytes <= TotalByteSizeToSeek)
222       Записывает в CurrentChunkIndex значение TargetChunkIndex
223       Записывает в CurrentChunkBufferOffset значение TotalByteSizeToSeek - CurrentBytes
224       Обновляет CurrentChunkBufferOffset операцией -= с CurrentChunkBufferOffset % ChannelBlockSize
226     Иначе
229       Вызывает checkNoEntry()
230       Завершает вызов без значения
233 Записывает в bSeekPendingRead значение true
```

<a id="sym-1162166"></a>

## FADPCMAudioInfo::ReadCompressedInfo

Source/Runtime/AdpcmAudioDecoder/Module/Private/ADPCMAudioInfo.cpp, строка 236 · function

```
bool FADPCMAudioInfo::ReadCompressedInfo(const uint8 * InSrcBufferData,uint32 InSrcBufferDataSize,struct FSoundQualityInfo * QualityInfo)
```

AST · строки 236–317

```
238 Если (!InSrcBufferData)
240   Объявляет — FString Name = QualityInfo ? QualityInfo->DebugName : TEXT("Unknown");
241   Вызывает UE_LOGF(LogAudio, Error, "FADPCMAudioInfo::ReadCompressedInfo: Failed to read compressed ADPCM audio from ('%ls') because there was no resource data.", *Name)
243   Возвращает false
246 Записывает в SrcBufferData значение InSrcBufferData
247 Записывает в SrcBufferDataSize значение InSrcBufferDataSize
249 Объявляет — void* FormatHeader;
251 Если (!WaveInfo.ReadWaveInfo((uint8*)SrcBufferData, SrcBufferDataSize, nullptr, false, &FormatHeader))
253   Вызывает UE_LOGF(LogAudio, Error, "FADPCMAudioInfo::ReadCompressedInfo: WaveInfo.ReadWaveInfo Failed")
254   Возвращает false
257 Записывает в Format значение *WaveInfo.pFormatTag
258 Записывает в NumChannels значение *WaveInfo.pChannels
260 Если (Format == WAVE_FORMAT_ADPCM)
262   Объявляет — ADPCM::ADPCMFormatHeader* ADPCMHeader = (ADPCM::ADPCMFormatHeader*)FormatHeader;
263   Записывает в TotalSamplesPerChannel значение ADPCMHeader->SamplesPerChannel
264   Записывает в SamplesPerBlock значение ADPCMHeader->wSamplesPerBlock
266   Объявляет — const uint32 PreambleSize = 7;
267   Записывает в BlockSize значение *WaveInfo.pBlockAlign
270   Записывает в UncompressedBlockSize значение (2 + (BlockSize - PreambleSize) * 2) * sizeof(int16)
271   Записывает в CompressedBlockSize значение BlockSize
273   Объявляет — const uint32 uncompressedBlockSamples = (2 + (BlockSize - PreambleSize) * 2);
274   Объявляет — const uint32 targetBlocks = MONO_PCM_BUFFER_SAMPLES / uncompressedBlockSamples;
275   Записывает в StreamBufferSize значение targetBlocks * UncompressedBlockSize
277   Записывает в TotalDecodedSize значение ((WaveInfo.SampleDataSize + CompressedBlockSize - 1) / CompressedBlockSize) * UncompressedBlockSize
279   Записывает в UncompressedBlockData значение (uint8*)FMemory::Realloc(UncompressedBlockData, NumChannels * UncompressedBlockSize)
280   Вызывает check(UncompressedBlockData != nullptr)
281   Записывает в TotalCompressedBlocksPerChannel значение (WaveInfo.SampleDataSize + CompressedBlockSize - 1) / CompressedBlockSize / NumChannels
283 Иначе
283   Если (Format == WAVE_FORMAT_LPCM)
286     Записывает в BlockSize значение 0
287     Записывает в UncompressedBlockSize значение 0
288     Записывает в CompressedBlockSize значение 0
289     Записывает в StreamBufferSize значение 0
290     Записывает в UncompressedBlockData значение nullptr
291     Записывает в TotalCompressedBlocksPerChannel значение 0
293     Записывает в TotalDecodedSize значение WaveInfo.SampleDataSize
295     Записывает в TotalSamplesPerChannel значение TotalDecodedSize / sizeof(uint16) / NumChannels
297   Иначе
299     Вызывает UE_LOGF(LogAudio, Error, "FADPCMAudioInfo::ReadCompressedInfo: Invalid format. Expected %d or %d. Got %d", WAVE_FORMAT_LPCM, WAVE_FORMAT_ADPCM, Format)
300     Возвращает false
303 Если (QualityInfo)
305   Записывает в QualityInfo->SampleRate значение *WaveInfo.pSamplesPerSec
306   Записывает в QualityInfo->NumChannels значение *WaveInfo.pChannels
307   Записывает в QualityInfo->SampleDataSize значение TotalDecodedSize
308   Записывает в QualityInfo->Duration значение (float)TotalSamplesPerChannel / QualityInfo->SampleRate
311 Записывает в CurrentCompressedBlockIndex значение 0
312 Записывает в TotalSamplesStreamed значение 0
314 Записывает в CurrentUncompressedBlockSampleIndex значение UncompressedBlockSize / sizeof(uint16)
316 Возвращает true
```

<a id="sym-1162167"></a>

## FADPCMAudioInfo::ReadCompressedData

Source/Runtime/AdpcmAudioDecoder/Module/Private/ADPCMAudioInfo.cpp, строка 319 · function

```
bool FADPCMAudioInfo::ReadCompressedData(uint8 * Destination,bool bLooping,uint32 BufferSize)
```

AST · строки 319–456

```
322 Объявляет — const uint32 ChannelSampleSize = sizeof(uint16) * NumChannels;
325 Вызывает check(Destination)
326 Вызывает check(BufferSize % ChannelSampleSize == 0)
328 Вызывает ProcessSeekRequest()
331 Если (TotalSamplesStreamed >= TotalSamplesPerChannel && !bLooping)
333   Вызывает FMemory::Memzero(Destination, BufferSize)
334   Возвращает true
337 Объявляет — int16* OutData = (int16*)Destination;
338 Объявляет — bool ReachedEndOfSamples = false;
339 Если (Format == WAVE_FORMAT_ADPCM)
342   Цикл с условием — while(BufferSize > 0)
344     Если (CurrentUncompressedBlockSampleIndex >= UncompressedBlockSize / sizeof(uint16))
349       Цикл — for(int32 ChannelItr = 0; ChannelItr < NumChannels; ++ChannelItr)
351         Объявляет — bool bSuccess = ADPCM::DecodeBlock( WaveInfo.SampleDataStart + (ChannelItr * TotalCompressedBlocksPerChannel + CurrentCompressedBlockIndex) * CompressedBlockSize, CompressedBlockSize, (int16*)(UncompressedBlockData + ChannelItr * UncompressedBlockSize));
356         Если (!bSuccess)
358           Вызывает FMemory::Memzero(Destination, BufferSize)
359           Записывает в bHasError значение true
360           Возвращает true
365       Записывает в CurrentUncompressedBlockSampleIndex значение 0
366       Операция — ++CurrentCompressedBlockIndex
370     Объявляет — uint32 DecompressedSamplesToCopy = FMath::Min<uint32>(UncompressedBlockSize / sizeof(uint16) - CurrentUncompressedBlockSampleIndex, BufferSize / (sizeof(uint16) * NumChannels));
371     Вызывает check(DecompressedSamplesToCopy > 0)
374     Если (DecompressedSamplesToCopy > TotalSamplesPerChannel - TotalSamplesStreamed)
376       Записывает в DecompressedSamplesToCopy значение TotalSamplesPerChannel - TotalSamplesStreamed
380     Цикл — for(uint32 SampleItr = 0; SampleItr < DecompressedSamplesToCopy; ++SampleItr)
382       Цикл — for(int32 ChannelItr = 0; ChannelItr < NumChannels; ++ChannelItr)
384         Объявляет — uint16 Value = *(int16*)(UncompressedBlockData + ChannelItr * UncompressedBlockSize + (CurrentUncompressedBlockSampleIndex + SampleItr) * sizeof(int16));
385         Записывает в *OutData++ значение Value
390     Обновляет CurrentUncompressedBlockSampleIndex операцией += с DecompressedSamplesToCopy
391     Обновляет BufferSize операцией -= с DecompressedSamplesToCopy * sizeof(uint16) * NumChannels
392     Обновляет TotalSamplesStreamed операцией += с DecompressedSamplesToCopy
395     Если (TotalSamplesStreamed >= TotalSamplesPerChannel)
397       Записывает в ReachedEndOfSamples значение true
398       Если (!bLooping)
401         Вызывает FMemory::Memzero(OutData, BufferSize)
403         Вызывает ResetSeekState()
405         Возвращает true
407       Иначе
410         Записывает в CurrentUncompressedBlockSampleIndex значение UncompressedBlockSize / sizeof(uint16)
411         Записывает в CurrentCompressedBlockIndex значение 0
412         Записывает в TotalSamplesStreamed значение 0
417 Иначе
419   Объявляет — uint32 OutDataOffset = 0;
420   Цикл с условием — while (BufferSize > 0)
422     Объявляет — uint32 DecompressedSamplesToCopy = BufferSize / ChannelSampleSize;
425     Если (DecompressedSamplesToCopy > TotalSamplesPerChannel - TotalSamplesStreamed)
427       Записывает в DecompressedSamplesToCopy значение TotalSamplesPerChannel - TotalSamplesStreamed
430     Вызывает FMemory::Memcpy(OutData + OutDataOffset, WaveInfo.SampleDataStart + (TotalSamplesStreamed * ChannelSampleSize), DecompressedSamplesToCopy * ChannelSampleSize)
431     Обновляет TotalSamplesStreamed операцией += с DecompressedSamplesToCopy
432     Обновляет BufferSize операцией -= с DecompressedSamplesToCopy * ChannelSampleSize
433     Обновляет OutDataOffset операцией += с DecompressedSamplesToCopy * NumChannels
436     Если (TotalSamplesStreamed >= TotalSamplesPerChannel)
438       Записывает в ReachedEndOfSamples значение true
439       Записывает в TotalSamplesStreamed значение 0
440       Если (!bLooping)
443         Вызывает FMemory::Memzero(OutData + OutDataOffset, BufferSize)
445         Вызывает ResetSeekState()
447         Возвращает true
453 Вызывает ResetSeekState()
455 Возвращает ReachedEndOfSamples
```

<a id="sym-1162168"></a>

## FADPCMAudioInfo::ExpandFile

Source/Runtime/AdpcmAudioDecoder/Module/Private/ADPCMAudioInfo.cpp, строка 458 · function

```
void FADPCMAudioInfo::ExpandFile(uint8 * DstBuffer,struct FSoundQualityInfo * QualityInfo)
```

AST · строки 458–463

```
460 Вызывает check(DstBuffer)
462 Вызывает ReadCompressedData(DstBuffer, false, TotalDecodedSize)
```

<a id="sym-1162169"></a>

## FADPCMAudioInfo::GetStreamBufferSize

Source/Runtime/AdpcmAudioDecoder/Module/Private/ADPCMAudioInfo.cpp, строка 465 · function

```
int FADPCMAudioInfo::GetStreamBufferSize() const
```

AST · строки 465–468

```
467 Возвращает StreamBufferSize
```

<a id="sym-1162170"></a>

## FADPCMAudioInfo::ProcessSeekRequest

Source/Runtime/AdpcmAudioDecoder/Module/Private/ADPCMAudioInfo.cpp, строка 470 · function

```
void FADPCMAudioInfo::ProcessSeekRequest()
```

AST · строки 470–476

```
472 Если (bNewSeekRequest)
474   Вызывает SeekToFrameInternal(TargetSeekFrame)
```

<a id="sym-1162171"></a>

## FADPCMAudioInfo::ResetSeekState

Source/Runtime/AdpcmAudioDecoder/Module/Private/ADPCMAudioInfo.cpp, строка 478 · function

```
void FADPCMAudioInfo::ResetSeekState()
```

AST · строки 478–482

```
480 Записывает в bSeekPendingRead значение false
481 Записывает в bNewSeekRequest значение false
```

<a id="sym-1162172"></a>

## FADPCMAudioInfo::StreamCompressedInfoInternal

Source/Runtime/AdpcmAudioDecoder/Module/Private/ADPCMAudioInfo.cpp, строка 484 · function

```
bool FADPCMAudioInfo::StreamCompressedInfoInternal(const TSharedRef<const FSoundWaveData> & InWaveData,struct FSoundQualityInfo * QualityInfo)
```

AST · строки 484–590

```
486 Объявляет — FScopeLock ScopeLock(&CurCompressedChunkHandleCriticalSection);
488 Вызывает check(QualityInfo)
489 Вызывает check(StreamingSoundWaveData == InWaveData)
491 Записывает в CurrentChunkIndex значение 0
494 Объявляет — uint8 const* ChunkData = GetLoadedChunk(*InWaveData, CurrentChunkIndex, CurrentChunkDataSize);
496 Если (ChunkData == nullptr)
498   Вызывает UE_LOGF(LogAudio, Warning, "FADPCMAudioInfo::StreamCompressedInfoInternal: Failed to get loaded chunk at index '%u'", CurrentChunkIndex)
499   Возвращает false
502 Записывает в SrcBufferData значение nullptr
503 Записывает в SrcBufferDataSize значение 0
505 Объявляет — void* FormatHeader = nullptr;
506 Объявляет — FString ErrorMsg;
507 Объявляет — constexpr bool bHeaderDataOnly = true;
508 Если (!WaveInfo.ReadWaveInfo(static_cast<const uint8*>(ChunkData), CurrentChunkDataSize, &ErrorMsg, bHeaderDataOnly, &FormatHeader))
510   Вызывает UE_LOGF(LogAudio, Warning, "FADPCMAudioInfo::StreamCompressedInfoInternal: Failed to read WaveInfo: %ls", *ErrorMsg)
511   Возвращает false
515 Объявляет — const int32 SampleDataOffset = UE_PTRDIFF_TO_INT32(WaveInfo.SampleDataStart - ChunkData);
516 Вызывает check(SampleDataOffset > 0)
517 Если (((uint32)SampleDataOffset) >= CurrentChunkDataSize)
519   Операция — ++CurrentChunkIndex
520   Записывает в ChunkData значение GetLoadedChunk(*InWaveData, CurrentChunkIndex, CurrentChunkDataSize)
521   Записывает в FirstChunkSampleDataIndex значение CurrentChunkIndex
522   Записывает в FirstChunkSampleDataOffset значение 0
524 Иначе
526   Записывает в FirstChunkSampleDataOffset значение UE_PTRDIFF_TO_INT32(WaveInfo.SampleDataStart - ChunkData)
527   Записывает в FirstChunkSampleDataIndex значение 0
530 Записывает в PreviouslyRequestedChunkIndex значение CurrentChunkIndex
532 Записывает в SrcBufferData значение ChunkData
533 Записывает в CurrentChunkBufferOffset значение 0
534 Записывает в CurCompressedChunkData значение nullptr
535 Записывает в bDecompressorReleased значение false
536 Записывает в CurrentUncompressedBlockSampleIndex значение 0
538 Записывает в TotalSamplesStreamed значение 0
539 Записывает в Format значение *WaveInfo.pFormatTag
540 Записывает в NumChannels значение *WaveInfo.pChannels
542 Если (Format == WAVE_FORMAT_ADPCM)
544   Вызывает check(FormatHeader)
545   Объявляет — ADPCM::ADPCMFormatHeader* ADPCMHeader = (ADPCM::ADPCMFormatHeader*)FormatHeader;
546   Записывает в TotalSamplesPerChannel значение ADPCMHeader->SamplesPerChannel
547   Записывает в SamplesPerBlock значение ADPCMHeader->wSamplesPerBlock
549   Объявляет — const uint32 PreambleSize = 7;
551   Записывает в BlockSize значение *WaveInfo.pBlockAlign
552   Записывает в UncompressedBlockSize значение (2 + (BlockSize - PreambleSize) * 2) * sizeof(int16)
553   Записывает в CompressedBlockSize значение BlockSize
556   Объявляет — const uint32 uncompressedBlockSamples = (2 + (BlockSize - PreambleSize) * 2);
557   Объявляет — const uint32 targetBlocks = MONO_PCM_BUFFER_SAMPLES / uncompressedBlockSamples;
558   Записывает в StreamBufferSize значение targetBlocks * UncompressedBlockSize
559   Записывает в TotalDecodedSize значение ((WaveInfo.SampleDataSize + CompressedBlockSize - 1) / CompressedBlockSize) * UncompressedBlockSize
561   Записывает в UncompressedBlockData значение (uint8*)FMemory::Realloc(UncompressedBlockData, NumChannels * UncompressedBlockSize)
562   Вызывает check(UncompressedBlockData != nullptr)
564 Иначе
564   Если (Format == WAVE_FORMAT_LPCM)
566     Записывает в BlockSize значение 0
567     Записывает в UncompressedBlockSize значение 0
568     Записывает в CompressedBlockSize значение 0
571     Записывает в TotalDecodedSize значение WaveInfo.SampleDataSize
572     Записывает в StreamBufferSize значение WaveInfo.SampleDataSize
573     Записывает в TotalSamplesPerChannel значение StreamBufferSize / sizeof(uint16) / NumChannels
575   Иначе
577     Вызывает UE_LOGF(LogAudio, Error, "FADPCMAudioInfo::StreamCompressedInfoInternal: Unsupported wave format (Neither ADPCM nor LPCM)")
578     Возвращает false
581 Если (QualityInfo)
583   Записывает в QualityInfo->SampleRate значение *WaveInfo.pSamplesPerSec
584   Записывает в QualityInfo->NumChannels значение *WaveInfo.pChannels
585   Записывает в QualityInfo->SampleDataSize значение TotalDecodedSize
586   Записывает в QualityInfo->Duration значение (float)TotalSamplesPerChannel / QualityInfo->SampleRate
589 Возвращает true
```

<a id="sym-1162173"></a>

## FADPCMAudioInfo::StreamCompressedData

Source/Runtime/AdpcmAudioDecoder/Module/Private/ADPCMAudioInfo.cpp, строка 592 · function

```
bool FADPCMAudioInfo::StreamCompressedData(uint8 * Destination,bool bLooping,uint32 BufferSize,int32 & OutNumBytesStreamed)
```

AST · строки 592–974

```
594 Объявляет — FScopeLock ScopeLock(&CurCompressedChunkHandleCriticalSection);
595 Объявляет — int32 OriginalBufferSize = (int32)BufferSize;
596 Записывает в OutNumBytesStreamed значение 0
599 Если (bDecompressorReleased)
601   Вызывает UE_LOGF(LogAudio, Error, "Stream Compressed Data called after release!")
602   Если (Destination != nullptr)
604     Вызывает FMemory::Memzero(Destination, BufferSize)
606   Возвращает true
609 Если (Destination == nullptr || BufferSize == 0)
611   Вызывает UE_LOGF(LogAudio, Error, "Stream Compressed Info not called!")
612   Возвращает false
615 Если (NumChannels == 0)
617   Вызывает UE_LOGF(LogAudio, Error, "Stream Compressed Info not called!")
618   Вызывает FMemory::Memzero(Destination, BufferSize)
619   Возвращает true
623 Объявляет — const int32 ChannelSampleSize = sizeof(uint16) * NumChannels;
626 Если (BufferSize % ChannelSampleSize != 0)
628   Вызывает UE_LOGF(LogAudio, Error, "Invalid buffer size %d requested for %d channels.", BufferSize, NumChannels)
629   Вызывает FMemory::Memzero(Destination, BufferSize)
630   Возвращает true
633 Вызывает ProcessSeekRequest()
635 Объявляет — int16* OutData = (int16*)Destination;
636 Объявляет — bool ReachedEndOfSamples = false;
637 Если (Format == WAVE_FORMAT_ADPCM)
640   Цикл с условием — while(BufferSize > 0)
642     Если (CurCompressedChunkData == nullptr || CurrentUncompressedBlockSampleIndex >= UncompressedBlockSize / sizeof(uint16))
646       Если (CurCompressedChunkData == nullptr || CurrentChunkBufferOffset >= CurrentChunkDataSize)
654         Если (CurCompressedChunkData != nullptr)
658           Если (!bSeekedFowardToNextChunk)
661             Вызывает check(bSeekPendingRead || CurrentChunkIndex == PreviouslyRequestedChunkIndex)
662             Операция — ++CurrentChunkIndex
665             Если (!bSeekPendingRead)
668               Вызывает check(CurrentChunkIndex != FirstChunkSampleDataIndex)
669               Записывает в CurrentChunkBufferOffset значение 0
674           Записывает в bSeekedFowardToNextChunk значение false
677         Если (CurrentChunkIndex >= StreamingSoundWaveData->GetNumChunks())
680           Записывает в ReachedEndOfSamples значение true
681           Записывает в CurrentUncompressedBlockSampleIndex значение 0
682           Записывает в CurrentChunkIndex значение FirstChunkSampleDataIndex
683           Записывает в CurrentChunkBufferOffset значение FirstChunkSampleDataOffset
684           Записывает в TotalSamplesStreamed значение 0
685           Записывает в CurCompressedChunkData значение nullptr
686           Если (!bLooping)
689             Вызывает FMemory::Memset(OutData, 0, BufferSize)
690             Возвращает true
695         Записывает в CurCompressedChunkData значение GetLoadedChunk(*StreamingSoundWaveData, CurrentChunkIndex, CurrentChunkDataSize)
697         Если (CurCompressedChunkData == nullptr)
700           Если (!bSeekPendingRead)
705             Вызывает UE_LOGF(LogAudio, Verbose, "Missed Deadline chunk %d", CurrentChunkIndex)
710           Объявляет — const bool bAlreadySeekedFowardOneChunk = ADPCMOnlySeekForwardOneChunkCVar && bSeekedFowardToNextChunk;
711           Объявляет — const bool bShouldSeekForwardOnMissedChunk = !ADPCMDisableSeekForwardOnChunkMissesCVar && !bAlreadySeekedFowardOneChunk && (bSeekPendingRead || CurrentChunkIndex > FirstChunkSampleDataIndex);
713           Если (bShouldSeekForwardOnMissedChunk)
715             Объявляет — const uint32 NumBlocksForCallback = BufferSize / (UncompressedBlockSize * NumChannels);
716             Объявляет — const uint32 NumCompressedBytesForCallback = NumBlocksForCallback * CompressedBlockSize * NumChannels;
718             Объявляет — uint32 NumDecompressedSamplesForCallback = BufferSize / (ChannelSampleSize);
720             Если (NumDecompressedSamplesForCallback > TotalSamplesPerChannel - TotalSamplesStreamed)
723               Записывает в ReachedEndOfSamples значение true
724               Записывает в CurrentUncompressedBlockSampleIndex значение 0
725               Записывает в CurrentChunkIndex значение FirstChunkSampleDataIndex
726               Записывает в CurrentChunkBufferOffset значение FirstChunkSampleDataOffset
727               Записывает в TotalSamplesStreamed значение 0
728               Записывает в CurCompressedChunkData значение nullptr
729               Если (!bLooping)
732                 Вызывает FMemory::Memset(OutData, 0, BufferSize)
733                 Возвращает true
738             Обновляет CurrentChunkBufferOffset операцией += с NumCompressedBytesForCallback
739             Обновляет TotalSamplesStreamed операцией += с NumDecompressedSamplesForCallback
741             Объявляет — const uint32 SizeOfCurrentChunk = StreamingSoundWaveData->GetSizeOfChunk(CurrentChunkIndex);
742             Если (CurrentChunkBufferOffset >= SizeOfCurrentChunk)
747               Вызывает ensureAlways(!bSeekedFowardToNextChunk)
750               Вызывает ensureAlwaysMsgf(bSeekPendingRead || CurrentChunkIndex == PreviouslyRequestedChunkIndex, TEXT("Failed to load a chunk of ADPCM audio for the entire duration that chunk of audio was supposed to be played."))
751               Операция — ++CurrentChunkIndex
752               Обновляет CurrentChunkBufferOffset операцией -= с SizeOfCurrentChunk
755               Вызывает ensureAlways(CurrentChunkBufferOffset < StreamingSoundWaveData->GetSizeOfChunk(CurrentChunkIndex))
757               Записывает в bSeekedFowardToNextChunk значение true
759               Если (!ensureMsgf(CurrentChunkBufferOffset % CompressedBlockSize == 0, TEXT("Error: seeked partway into an ADPCM block. Please check the above code, as well as FAudioFormatADPCM::SplitDataForStreaming for accuracy.")))
761                 Записывает в CurrentChunkBufferOffset значение AlignDown(CurrentChunkBufferOffset, CompressedBlockSize)
764               Если (CurrentChunkIndex >= StreamingSoundWaveData->GetNumChunks())
767                 Записывает в ReachedEndOfSamples значение true
768                 Записывает в CurrentUncompressedBlockSampleIndex значение 0
769                 Записывает в CurrentChunkIndex значение FirstChunkSampleDataIndex
770                 Записывает в CurrentChunkBufferOffset значение FirstChunkSampleDataOffset
771                 Записывает в TotalSamplesStreamed значение 0
772                 Записывает в CurCompressedChunkData значение nullptr
773                 Если (!bLooping)
776                   Вызывает FMemory::Memset(OutData, 0, BufferSize)
777                   Возвращает true
784           Вызывает FMemory::Memset(OutData, 0, BufferSize)
785           Возвращает false
789         Если (CurrentChunkIndex == FirstChunkSampleDataIndex && !bSeekPendingRead)
792           Записывает в CurrentChunkBufferOffset значение FirstChunkSampleDataOffset
795         Вызывает ResetSeekState()
799       Цикл — for(int32 ChannelItr = 0; ChannelItr < NumChannels; ++ChannelItr)
801         Объявляет — bool bSuccess = ADPCM::DecodeBlock( CurCompressedChunkData + CurrentChunkBufferOffset + ChannelItr * CompressedBlockSize, CompressedBlockSize, (int16*)(UncompressedBlockData + ChannelItr * UncompressedBlockSize));
806         Если (!bSuccess)
808           Вызывает FMemory::Memzero(Destination, BufferSize)
809           Записывает в bHasError значение true
810           Возвращает true
815       Записывает в CurrentUncompressedBlockSampleIndex значение 0
816       Обновляет CurrentChunkBufferOffset операцией += с NumChannels * CompressedBlockSize
820     Объявляет — uint32 DecompressedSamplesToCopy = FMath::Min<uint32>( (UncompressedBlockSize / sizeof(uint16)) - CurrentUncompressedBlockSampleIndex, BufferSize / (ChannelSampleSize));
823     Вызывает check(DecompressedSamplesToCopy > 0)
826     Если (DecompressedSamplesToCopy > TotalSamplesPerChannel - TotalSamplesStreamed)
828       Записывает в DecompressedSamplesToCopy значение TotalSamplesPerChannel - TotalSamplesStreamed
832     Цикл — for(uint32 SampleItr = 0; SampleItr < DecompressedSamplesToCopy; ++SampleItr)
834       Цикл — for(int32 ChannelItr = 0; ChannelItr < NumChannels; ++ChannelItr)
836         Объявляет — uint16 Value = *(int16*)(UncompressedBlockData + ChannelItr * UncompressedBlockSize + (CurrentUncompressedBlockSampleIndex + SampleItr) * sizeof(int16));
837         Записывает в *OutData++ значение Value
838         Обновляет OutNumBytesStreamed операцией += с sizeof(int16)
843     Обновляет CurrentUncompressedBlockSampleIndex операцией += с DecompressedSamplesToCopy
844     Обновляет BufferSize операцией -= с DecompressedSamplesToCopy * ChannelSampleSize
845     Обновляет TotalSamplesStreamed операцией += с DecompressedSamplesToCopy
848     Если (TotalSamplesStreamed >= TotalSamplesPerChannel)
850       Записывает в ReachedEndOfSamples значение true
851       Записывает в CurrentUncompressedBlockSampleIndex значение 0
852       Записывает в CurrentChunkIndex значение FirstChunkSampleDataIndex
853       Записывает в CurrentChunkBufferOffset значение 0
854       Записывает в TotalSamplesStreamed значение 0
855       Записывает в CurCompressedChunkData значение nullptr
856       Если (!bLooping)
859         Вызывает FMemory::Memset(OutData, 0, BufferSize)
860         Возвращает true
865 Иначе
867   Цикл с условием — while(BufferSize > 0)
869     Если (CurCompressedChunkData == nullptr || CurrentChunkBufferOffset >= CurrentChunkDataSize)
876       Если (CurCompressedChunkData != nullptr)
878         Операция — ++CurrentChunkIndex
882       Если (CurrentChunkIndex >= StreamingSoundWaveData->GetNumChunks())
884         Записывает в ReachedEndOfSamples значение true
885         Записывает в CurrentChunkIndex значение FirstChunkSampleDataIndex
886         Записывает в CurrentChunkBufferOffset значение FirstChunkSampleDataOffset
887         Записывает в TotalSamplesStreamed значение 0
888         Записывает в CurCompressedChunkData значение nullptr
889         Если (!bLooping)
892           Вызывает FMemory::Memset(OutData, 0, BufferSize)
893           Возвращает true
898       Записывает в CurCompressedChunkData значение GetLoadedChunk(*StreamingSoundWaveData, CurrentChunkIndex, CurrentChunkDataSize)
900       Если (CurCompressedChunkData == nullptr)
904         Если (!bSeekPendingRead)
909           Вызывает UE_LOGF(LogAudio, Verbose, "Missed streaming ADPCM deadline chunk %d", CurrentChunkIndex)
912         Вызывает FMemory::Memset(OutData, 0, BufferSize)
913         Операция — NumConsecutiveReadFailiures++
914         Объявляет — const bool bReadAttemptTimedOut = NumConsecutiveReadFailiures > ADPCMReadFailiureTimeoutCVar;
915         Вызывает UE_CLOGF(bReadAttemptTimedOut, LogAudio, Warning, "ADPCM Audio Decode timed out.")
916         Возвращает NumConsecutiveReadFailiures > ADPCMReadFailiureTimeoutCVar
919       Записывает в NumConsecutiveReadFailiures значение 0
922       Если (!bSeekPendingRead)
924         Записывает в CurrentChunkBufferOffset значение CurrentChunkIndex == FirstChunkSampleDataIndex ? FirstChunkSampleDataOffset : 0
927       Вызывает ResetSeekState()
930     Объявляет — uint32 DecompressedSamplesToCopy = FMath::Min<uint32>( (CurrentChunkDataSize - CurrentChunkBufferOffset) / ChannelSampleSize, BufferSize / ChannelSampleSize);
934     Если (DecompressedSamplesToCopy == 0)
936       Записывает в CurrentChunkBufferOffset значение CurrentChunkDataSize
937       Переходит к следующей итерации — continue;
941     Если (DecompressedSamplesToCopy > TotalSamplesPerChannel - TotalSamplesStreamed)
943       Записывает в DecompressedSamplesToCopy значение TotalSamplesPerChannel - TotalSamplesStreamed
946     Объявляет — const uint32 SampleSize = DecompressedSamplesToCopy * ChannelSampleSize;
947     Вызывает FMemory::Memcpy(OutData, CurCompressedChunkData + CurrentChunkBufferOffset, SampleSize)
948     Обновляет OutData операцией += с DecompressedSamplesToCopy * NumChannels
949     Обновляет OutNumBytesStreamed операцией += с DecompressedSamplesToCopy * NumChannels * sizeof(int16)
951     Обновляет CurrentChunkBufferOffset операцией += с SampleSize
952     Обновляет BufferSize операцией -= с SampleSize
953     Обновляет TotalSamplesStreamed операцией += с DecompressedSamplesToCopy
956     Если (TotalSamplesStreamed >= TotalSamplesPerChannel)
958       Записывает в ReachedEndOfSamples значение true
959       Записывает в CurrentChunkIndex значение FirstChunkSampleDataIndex
960       Записывает в CurrentChunkBufferOffset значение FirstChunkSampleDataOffset
961       Записывает в TotalSamplesStreamed значение 0
962       Записывает в CurCompressedChunkData значение nullptr
963       Если (!bLooping)
966         Вызывает FMemory::Memset(OutData, 0, BufferSize)
967         Возвращает true
973 Возвращает ReachedEndOfSamples
```

<a id="sym-1162174"></a>

## FADPCMAudioInfo::ReleaseStreamChunk

Source/Runtime/AdpcmAudioDecoder/Module/Private/ADPCMAudioInfo.cpp, строка 976 · function

```
bool FADPCMAudioInfo::ReleaseStreamChunk(bool bBlockUntilReleased)
```

AST · строки 976–1010

```
978 Вызывает ResetSeekState()
980 Если (bBlockUntilReleased)
983   Объявляет — FScopeLock ScopeLock(&CurCompressedChunkHandleCriticalSection);
984   Записывает в CurCompressedChunkHandle значение FAudioChunkHandle()
985   Записывает в CurrentChunkBufferOffset значение 0
986   Записывает в CurCompressedChunkData значение nullptr
987   Записывает в CurrentChunkDataSize значение 0
988   Записывает в bDecompressorReleased значение true
989   Возвращает true
991 Иначе
994   Если (CurCompressedChunkHandleCriticalSection.TryLock())
996     Записывает в CurCompressedChunkHandle значение FAudioChunkHandle()
997     Записывает в CurrentChunkBufferOffset значение 0
998     Записывает в CurCompressedChunkData значение nullptr
999     Записывает в CurrentChunkDataSize значение 0
1000     Записывает в bDecompressorReleased значение true
1001     Вызывает CurCompressedChunkHandleCriticalSection.Unlock()
1002     Возвращает true
1004   Иначе
1007     Возвращает false
```

<a id="sym-1162175"></a>

## FADPCMAudioInfo::GetLoadedChunk

Source/Runtime/AdpcmAudioDecoder/Module/Private/ADPCMAudioInfo.cpp, строка 1012 · function

```
const uint8 * FADPCMAudioInfo::GetLoadedChunk(const FSoundWaveData & InSoundWaveData,uint32 ChunkIndex,uint32 & OutChunkSize)
```

AST · строки 1012–1045

```
1014 Если (ChunkIndex != 0 && FMath::RandRange(0.0f, 1.0f) < ChanceForIntentionalChunkMissCVar)
1016   Вызывает UE_LOGF(LogAudio, Display, "Intentionally dropping a chunk here.")
1017   Записывает в OutChunkSize значение 0
1018   Возвращает nullptr
1021 Если (!ensure(ChunkIndex < InSoundWaveData.GetNumChunks()))
1023   Записывает в OutChunkSize значение 0
1024   Возвращает nullptr
1026 Иначе
1026   Если (ChunkIndex == 0)
1028     Объявляет — TArrayView<const uint8> ZerothChunk = InSoundWaveData.GetZerothChunk(true);
1029     Записывает в OutChunkSize значение ZerothChunk.Num()
1030     Записывает в PreviouslyRequestedChunkIndex значение ChunkIndex
1031     Возвращает ZerothChunk.GetData()
1033   Иначе
1035     Объявляет — const bool bIsSeekingOrLooping = bSeekPendingRead || ChunkIndex == FirstChunkSampleDataIndex;
1036     Вызывает ensureAlwaysMsgf(bIsSeekingOrLooping || ChunkIndex == PreviouslyRequestedChunkIndex || ChunkIndex == PreviouslyRequestedChunkIndex + 1, TEXT("ADPCM playback error! We skipped from the end of chunk %d to the beginning of chunk %d."), PreviouslyRequestedChunkIndex, ChunkIndex)
1038     Записывает в CurCompressedChunkHandle значение IStreamingManager::Get().GetAudioStreamingManager().GetLoadedChunk(InSoundWaveData.AsShared(), ChunkIndex, false, true)
1039     Записывает в OutChunkSize значение CurCompressedChunkHandle.Num()
1041     Записывает в PreviouslyRequestedChunkIndex значение ChunkIndex
1043     Возвращает CurCompressedChunkHandle.GetData()
```

<a id="sym-1162176"></a>

## FAdpcmAudioDecoderModule::MakeFactory

Source/Runtime/AdpcmAudioDecoder/Module/Private/ADPCMAudioInfoModule.cpp, строка 13 · function

```
TUniquePtr<IAudioInfoFactory> FAdpcmAudioDecoderModule::MakeFactory(const FName Name)
```

AST · строки 13–16

```
15 Возвращает MakeUnique<FSimpleAudioInfoFactory>([] { return new T(); }, Name)
```

<a id="sym-1162177"></a>

## FAdpcmAudioDecoderModule::MakeFactory::__anon6fc6af8d0102

Source/Runtime/AdpcmAudioDecoder/Module/Private/ADPCMAudioInfoModule.cpp, строка 15 · function

```
FAdpcmAudioDecoderModule::MakeFactory::__anon6fc6af8d0102
```

Лямбда AST · строки 15–15

```
15 Захват лямбды — []
15 Возвращает new T()
```

<a id="sym-1162178"></a>

## FAdpcmAudioDecoderModule::RegisterLegacy

Source/Runtime/AdpcmAudioDecoder/Module/Private/ADPCMAudioInfoModule.cpp, строка 17 · function

```
void FAdpcmAudioDecoderModule::RegisterLegacy()
```

AST · строки 17–21

```
19 Записывает в AdpcmFactory значение MakeFactory<FADPCMAudioInfo>(Audio::NAME_ADPCM)
20 Записывает в PcmFactory значение MakeFactory<FADPCMAudioInfo>(Audio::NAME_PCM)
```

<a id="sym-1162179"></a>

## FAdpcmAudioDecoderModule::RegisterHybrid

Source/Runtime/AdpcmAudioDecoder/Module/Private/ADPCMAudioInfoModule.cpp, строка 22 · function

```
void FAdpcmAudioDecoderModule::RegisterHybrid()
```

AST · строки 22–26

```
24 Записывает в AdpcmFactory значение MakeFactory<FPcmAudioInfoHybrid>(Audio::NAME_ADPCM)
25 Записывает в PcmFactory значение MakeFactory<FPcmAudioInfoHybrid>(Audio::NAME_PCM)
```

<a id="sym-1162180"></a>

## FAdpcmAudioDecoderModule::Register

Source/Runtime/AdpcmAudioDecoder/Module/Private/ADPCMAudioInfoModule.cpp, строка 27 · function

```
void FAdpcmAudioDecoderModule::Register(const bool bUseLegacy)
```

AST · строки 27–39

```
29 Вызывает AdpcmFactory.Reset()
30 Вызывает PcmFactory.Reset()
31 Если (bUseLegacy)
33   Вызывает RegisterLegacy()
35 Иначе
37   Вызывает RegisterHybrid()
```

<a id="sym-1162181"></a>

## FAdpcmAudioDecoderModule::StartupModule

Source/Runtime/AdpcmAudioDecoder/Module/Private/ADPCMAudioInfoModule.cpp, строка 40 · function

```
void FAdpcmAudioDecoderModule::StartupModule()
```

AST · строки 40–54

```
42 Объявляет — static int32 bUseLegacyDecoder = 0;
43 Объявляет — static FAutoConsoleVariableRef CVarUseLegacyDecoder( TEXT("au.adpcm.UseLegacyDecoder"), bUseLegacyDecoder, TEXT("0:Hybrid, 1:Legacy"), FConsoleVariableDelegate::CreateLambda([this](IConsoleVariable* Var) { Register(Var->GetBool()); }), ECVF_Default);
53 Вызывает Register(!!bUseLegacyDecoder)
```

<a id="sym-1162182"></a>

## FAdpcmAudioDecoderModule::StartupModule::__anon6fc6af8d0202

Source/Runtime/AdpcmAudioDecoder/Module/Private/ADPCMAudioInfoModule.cpp, строка 48 · function

```
FAdpcmAudioDecoderModule::StartupModule::__anon6fc6af8d0202(IConsoleVariable* Var)
```

Лямбда AST · строки 48–50

```
47 Захват лямбды — [this]
49 Вызывает Register(Var->GetBool())
```

<a id="sym-1162183"></a>

## FAdpcmAudioDecoderModule::ShutdownModule

Source/Runtime/AdpcmAudioDecoder/Module/Private/ADPCMAudioInfoModule.cpp, строка 56 · function

```
void FAdpcmAudioDecoderModule::ShutdownModule()
```

AST · строки 56–56

```
56 Пустое тело функции.
```

<a id="sym-1162184"></a>

## ADPCM::GetAdaptationTable

Source/Runtime/AdpcmAudioDecoder/Module/Private/Adpcm.cpp, строка 11 · function

```
void ADPCM::GetAdaptationTable(T (& OutAdaptationTable)[NUM_ADAPTATION_TABLE])
```

AST · строки 11–21

```
14 Объявляет — static T AdaptationTable[] = { 230, 230, 230, 230, 307, 409, 512, 614, 768, 614, 512, 409, 307, 230, 230, 230 };
20 Вызывает FMemory::Memcpy(&OutAdaptationTable, AdaptationTable, sizeof(AdaptationTable))
```

<a id="sym-1162185"></a>

## ADPCM::FAdaptationContext::FAdaptationContext

Source/Runtime/AdpcmAudioDecoder/Module/Private/Adpcm.cpp, строка 37 · function

```
ADPCM::FAdaptationContext::FAdaptationContext()
```

AST · строки 37–46

```
37 Инициализирует — : AdaptationDelta(0), Coefficient1(0), Coefficient2(0), Sample1(0), Sample2(0)
44 Вызывает GetAdaptationTable(AdaptationTable)
45 Вызывает GetAdaptationCoefficients(AdaptationCoefficient1, AdaptationCoefficient2)
```

<a id="sym-1162186"></a>

## ADPCM::DecodeNibble

Source/Runtime/AdpcmAudioDecoder/Module/Private/Adpcm.cpp, строка 49 · function

```
int16 ADPCM::DecodeNibble(FAdaptationContext & Context,uint8 EncodedNibble)
```

AST · строки 49–62

```
51 Объявляет — int32 PredictedSample = (Context.Sample1 * Context.Coefficient1 + Context.Sample2 * Context.Coefficient2) / 256;
52 Обновляет PredictedSample операцией += с SignExtend<int8, 4>(EncodedNibble) * Context.AdaptationDelta
53 Записывает в PredictedSample значение FMath::Clamp(PredictedSample, -32768, 32767)
56 Записывает в Context.Sample2 значение Context.Sample1
57 Записывает в Context.Sample1 значение static_cast<int16>(PredictedSample)
58 Записывает в Context.AdaptationDelta значение (Context.AdaptationDelta * Context.AdaptationTable[EncodedNibble]) / 256
59 Записывает в Context.AdaptationDelta значение FMath::Max(Context.AdaptationDelta, 16)
61 Возвращает Context.Sample1
```

<a id="sym-1162187"></a>

## ADPCM::DecodeBlock

Source/Runtime/AdpcmAudioDecoder/Module/Private/Adpcm.cpp, строка 64 · function

```
bool ADPCM::DecodeBlock(const uint8 * EncodedADPCMBlock,int32 BlockSize,int16 * DecodedPCMData)
```

AST · строки 64–105

```
66 Объявляет — FAdaptationContext Context;
67 Объявляет — int32 ReadIndex = 0;
68 Объявляет — int32 WriteIndex = 0;
70 Объявляет — uint8 CoefficientIndex = ReadFromByteStream<uint8>(EncodedADPCMBlock, ReadIndex);
71 Если (CoefficientIndex >= NUM_ADAPTATION_COEFF)
73   Вызывает UE_LOGF(LogAudio, Error, "Decoding ADPCM block resulted in bad CoefficientIndex (%d). BlockSize: %d, ReadIndex: %d", CoefficientIndex, BlockSize, ReadIndex)
74   Возвращает false
76 Иначе
78   Записывает в Context.AdaptationDelta значение ReadFromByteStream<int16>(EncodedADPCMBlock, ReadIndex)
79   Записывает в Context.Sample1 значение ReadFromByteStream<int16>(EncodedADPCMBlock, ReadIndex)
80   Записывает в Context.Sample2 значение ReadFromByteStream<int16>(EncodedADPCMBlock, ReadIndex)
82   Записывает в Context.Coefficient1 значение Context.AdaptationCoefficient1[CoefficientIndex]
83   Записывает в Context.Coefficient2 значение Context.AdaptationCoefficient2[CoefficientIndex]
87 Записывает в DecodedPCMData[WriteIndex++] значение Context.Sample2
88 Записывает в DecodedPCMData[WriteIndex++] значение Context.Sample1
90 Объявляет — uint8 EncodedNibblePair = 0;
91 Объявляет — uint8 EncodedNibble = 0;
92 Цикл с условием — while (ReadIndex < BlockSize)
95   Записывает в EncodedNibblePair значение ReadFromByteStream<uint8>(EncodedADPCMBlock, ReadIndex)
97   Записывает в EncodedNibble значение (EncodedNibblePair >> 4) & 0x0F
98   Записывает в DecodedPCMData[WriteIndex++] значение DecodeNibble(Context, EncodedNibble)
100   Записывает в EncodedNibble значение EncodedNibblePair & 0x0F
101   Записывает в DecodedPCMData[WriteIndex++] значение DecodeNibble(Context, EncodedNibble)
104 Возвращает true
```

<a id="sym-1162188"></a>

## ADPCM::DecodeBlock

Source/Runtime/AdpcmAudioDecoder/Module/Private/Adpcm.cpp, строка 107 · function

```
bool ADPCM::DecodeBlock(const uint8 * EncodedADPCMBlock,const int32 BlockSize,int16 * DecodedPCMData,const int32 DecodedPCMSizeSamples)
```

AST · строки 107–174

```
109 Объявляет — FAdaptationContext Context;
110 Объявляет — int32 ReadIndex = 0;
111 Объявляет — int32 WriteIndex = 0;
113 Если (DecodedPCMSizeSamples <= 0)
115   Вызывает UE_LOGF(LogAudio, Error, "Decoding ADPCM block has insufficient space to decode to: DecodedPCMSize=%d", DecodedPCMSizeSamples)
116   Возвращает false
119 Объявляет — const uint8 CoefficientIndex = ReadFromByteStream<uint8>(EncodedADPCMBlock, ReadIndex);
120 Если (CoefficientIndex >= NUM_ADAPTATION_COEFF)
122   Вызывает UE_LOGF(LogAudio, Error, "Decoding ADPCM block resulted in bad CoefficientIndex (%d). BlockSize: %d, ReadIndex: %d", CoefficientIndex, BlockSize, ReadIndex)
123   Возвращает false
126 Записывает в Context.AdaptationDelta значение ReadFromByteStream<int16>(EncodedADPCMBlock, ReadIndex)
127 Записывает в Context.Sample1 значение ReadFromByteStream<int16>(EncodedADPCMBlock, ReadIndex)
128 Записывает в Context.Sample2 значение ReadFromByteStream<int16>(EncodedADPCMBlock, ReadIndex)
130 Записывает в Context.Coefficient1 значение Context.AdaptationCoefficient1[CoefficientIndex]
131 Записывает в Context.Coefficient2 значение Context.AdaptationCoefficient2[CoefficientIndex]
134 Записывает в DecodedPCMData[WriteIndex++] значение Context.Sample2
137 Если (WriteIndex < DecodedPCMSizeSamples)
139   Записывает в DecodedPCMData[WriteIndex++] значение Context.Sample1
143 Объявляет — uint32 RemainingSamples = DecodedPCMSizeSamples - WriteIndex;
144 Объявляет — uint32 FullPairs = RemainingSamples / 2;
146 Цикл с условием — while (ReadIndex < BlockSize && FullPairs > 0)
149   Объявляет — const uint8 EncodedNibblePair = ReadFromByteStream<uint8>(EncodedADPCMBlock, ReadIndex);
151   Объявляет — uint8 EncodedNibble = (EncodedNibblePair >> 4) & 0x0F;
152   Записывает в DecodedPCMData[WriteIndex++] значение DecodeNibble(Context, EncodedNibble)
154   Записывает в EncodedNibble значение EncodedNibblePair & 0x0F
155   Записывает в DecodedPCMData[WriteIndex++] значение DecodeNibble(Context, EncodedNibble)
157   Операция — FullPairs--
158   Обновляет RemainingSamples операцией -= с 2
162 Если (RemainingSamples > 0)
164   Вызывает check(RemainingSamples == 1)
167   Объявляет — const uint8 EncodedNibblePair = ReadFromByteStream<uint8>(EncodedADPCMBlock, ReadIndex);
169   Объявляет — uint8 EncodedNibble = (EncodedNibblePair >> 4) & 0x0F;
170   Записывает в DecodedPCMData[WriteIndex++] значение DecodeNibble(Context, EncodedNibble)
173 Возвращает true
```

<a id="sym-1162189"></a>

## ADPCM::DecodeBlock

Source/Runtime/AdpcmAudioDecoder/Module/Private/Adpcm.h, строка 10 · prototype

```
bool ADPCM::DecodeBlock(const uint8 * EncodedADPCMBlock,const int32 BlockSize,int16 * DecodedPCMData,const int32 DecodedPCMSize)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162188)

Комментарий исходника

```
Returns true if successful, false if there was an error in decoding
```

<a id="sym-1162190"></a>

## ADPCM::DecodeBlock

Source/Runtime/AdpcmAudioDecoder/Module/Private/Adpcm.h, строка 11 · prototype

```
bool ADPCM::DecodeBlock(const uint8 * EncodedADPCMBlock,const int32 BlockSize,int16 * DecodedPCMData)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162187)

<a id="sym-1162191"></a>

## ADPCMPrivate::SignExtend

Source/Runtime/AdpcmAudioDecoder/Module/Private/Adpcm.h, строка 21 · function

```
T ADPCMPrivate::SignExtend(const T ValueToExtend)
```

AST · строки 21–25

```
23 Объявляет — struct { T ExtendedValue : B; } SignExtender;
24 Возвращает SignExtender.ExtendedValue = ValueToExtend
```

<a id="sym-1162192"></a>

## ADPCMPrivate::ReadFromByteStream

Source/Runtime/AdpcmAudioDecoder/Module/Private/Adpcm.h, строка 28 · function

```
T ADPCMPrivate::ReadFromByteStream(const uint8 * ByteStream,int32 & ReadIndex,bool bLittleEndian=true)
```

AST с фрагментами · строки 28–56

```
30 Объявляет — T ValueRaw = 0;
32 Если (bLittleEndian)
34   Ветка препроцессора — #if PLATFORM_LITTLE_ENDIAN
35     Цикл — for (int32 ByteIndex = 0; ByteIndex < sizeof(T); ++ByteIndex) #else
37       Цикл — for (int32 ByteIndex = sizeof(T) - 1; ByteIndex >= 0; --ByteIndex)
37         Операция — 
40   Обновляет ValueRaw операцией |= с ByteStream[ReadIndex++] << 8 * ByteIndex
43 Иначе
45   Ветка препроцессора — #if PLATFORM_LITTLE_ENDIAN
46     Цикл — for (int32 ByteIndex = sizeof(T) - 1; ByteIndex >= 0; --ByteIndex) #else
48       Цикл — for (int32 ByteIndex = 0; ByteIndex < sizeof(T); ++ByteIndex)
48         Операция — 
51   Обновляет ValueRaw операцией |= с ByteStream[ReadIndex++] << 8 * ByteIndex
55 Возвращает ValueRaw
```

<a id="sym-1162193"></a>

## ADPCMPrivate::WriteToByteStream

Source/Runtime/AdpcmAudioDecoder/Module/Private/Adpcm.h, строка 59 · function

```
void ADPCMPrivate::WriteToByteStream(T Value,uint8 * ByteStream,int32 & WriteIndex,bool bLittleEndian=true)
```

AST с фрагментами · строки 59–83

```
61 Если (bLittleEndian)
63   Ветка препроцессора — #if PLATFORM_LITTLE_ENDIAN
64     Цикл — for (int32 ByteIndex = 0; ByteIndex < sizeof(T); ++ByteIndex) #else
66       Цикл — for (int32 ByteIndex = sizeof(T) - 1; ByteIndex >= 0; --ByteIndex)
66         Операция — 
69   Записывает в ByteStream[WriteIndex++] значение (Value >> (8 * ByteIndex)) & 0xFF
72 Иначе
74   Ветка препроцессора — #if PLATFORM_LITTLE_ENDIAN
75     Цикл — for (int32 ByteIndex = sizeof(T) - 1; ByteIndex >= 0; --ByteIndex) #else
77       Цикл — for (int32 ByteIndex = 0; ByteIndex < sizeof(T); ++ByteIndex)
77         Операция — 
80   Записывает в ByteStream[WriteIndex++] значение (Value >> (8 * ByteIndex)) & 0xFF
```

<a id="sym-1162194"></a>

## ADPCMPrivate::ReadFromArray

Source/Runtime/AdpcmAudioDecoder/Module/Private/Adpcm.h, строка 86 · function

```
T ADPCMPrivate::ReadFromArray(const T * ElementArray,int32 & ReadIndex,int32 NumElements,int32 IndexStride=1)
```

AST · строки 86–97

```
88 Объявляет — T OutputValue = 0;
90 Если (ReadIndex >= 0 && ReadIndex < NumElements)
92   Записывает в OutputValue значение ElementArray[ReadIndex]
93   Обновляет ReadIndex операцией += с IndexStride
96 Возвращает OutputValue
```

<a id="sym-1162195"></a>

## AdpcmAudioInfoPrivate::FAdpcmImpl::ParseWaveHeader

Source/Runtime/AdpcmAudioDecoder/Module/Private/PcmAudioInfoHybrid.cpp, строка 15 · function

```
bool AdpcmAudioInfoPrivate::FAdpcmImpl::ParseWaveHeader(const FWaveModInfo & WaveInfo,const WaveFormatHeader * FormatHeader,const uint32 HeaderSize)
```

AST · строки 15–68

```
17 Если (!ensure(FormatHeader->wFormatTag == WAVE_FORMAT_ADPCM))
19   Возвращает false
21 Если (HeaderSize < sizeof(ADPCM::ADPCMFormatHeader))
23   Возвращает false
26 Объявляет — const ADPCM::ADPCMFormatHeader* ADPCMHeader = (const ADPCM::ADPCMFormatHeader*)FormatHeader;
27 Записывает в TotalSamplesPerChannel значение ADPCMHeader->SamplesPerChannel
30 Записывает в UncompressedBlockSamples значение ADPCMHeader->wSamplesPerBlock
31 Записывает в UncompressedBlockSize значение UncompressedBlockSamples * sizeof(int16)
32 Записывает в CompressedBlockSize значение *WaveInfo.pBlockAlign
35 Записывает в TotalBlocks значение ((WaveInfo.SampleDataSize + CompressedBlockSize - 1) / CompressedBlockSize)
36 Записывает в TotalBlocksPerChannel значение TotalBlocks / NumChannels
37 Записывает в TotalDecodedSize значение TotalBlocks * UncompressedBlockSize
39 Вызывает Reservoir.SetNum(NumChannels)
55 Если (Owner->IsStreaming())
57   Записывает в ChannelBlockStride значение CompressedBlockSize
58   Записывает в SrcAdvanceStride значение CompressedBlockSize * NumChannels
60 Иначе
62   Записывает в ChannelBlockStride значение CompressedBlockSize * TotalBlocksPerChannel
63   Записывает в SrcAdvanceStride значение CompressedBlockSize
67 Возвращает true
```

<a id="sym-1162196"></a>

## AdpcmAudioInfoPrivate::FAdpcmImpl::GetFrameSize

Source/Runtime/AdpcmAudioDecoder/Module/Private/PcmAudioInfoHybrid.cpp, строка 70 · function

```
int32 AdpcmAudioInfoPrivate::FAdpcmImpl::GetFrameSize()
```

AST · строки 70–73

```
72 Возвращает CompressedBlockSize * NumChannels
```

<a id="sym-1162197"></a>

## AdpcmAudioInfoPrivate::FAdpcmImpl::GetMaxFrameSizeSamples

Source/Runtime/AdpcmAudioDecoder/Module/Private/PcmAudioInfoHybrid.cpp, строка 75 · function

```
uint32 AdpcmAudioInfoPrivate::FAdpcmImpl::GetMaxFrameSizeSamples() const
```

AST · строки 75–78

```
77 Возвращает UncompressedBlockSamples
```

<a id="sym-1162198"></a>

## AdpcmAudioInfoPrivate::FAdpcmImpl::SeekToFrame

Source/Runtime/AdpcmAudioDecoder/Module/Private/PcmAudioInfoHybrid.cpp, строка 80 · function

```
void AdpcmAudioInfoPrivate::FAdpcmImpl::SeekToFrame(const uint32 InSeekFrame)
```

AST · строки 80–112

```
82 Объявляет — using namespace AdpcmAudioInfoPrivate;
83 Объявляет — const uint32 SeekFrameClamped = FMath::Clamp<uint32>(InSeekFrame, 0, TotalSamplesPerChannel - 1);
86 Объявляет — const uint32 SeekFrameBlockIndex = SeekFrameClamped / UncompressedBlockSamples;
87 Вызывает check(SeekFrameBlockIndex < TotalBlocksPerChannel)
90 Объявляет — const uint32 AbsBlockOffset = SrcAdvanceStride * SeekFrameBlockIndex;
93 Объявляет — const uint32 BlockFrameStart = SeekFrameBlockIndex * UncompressedBlockSamples;
94 Вызывает check(BlockFrameStart < TotalSamplesPerChannel)
97 Объявляет — const int32 FramesToSkip = SeekFrameClamped - BlockFrameStart;
98 Вызывает check(FramesToSkip >= 0)
99 Вызывает check(FramesToSkip < (int32)UncompressedBlockSamples)
102 Записывает в TotalFramesDecoded значение BlockFrameStart
103 Записывает в NumFramesToSkip значение FramesToSkip
104 Вызывает Owner->SeekToAbs(AbsBlockOffset, InSeekFrame)
107 Записывает в ReservoirStart значение 0
108 Цикл — for (int32 ChannelIndex = 0; ChannelIndex < NumChannels; ++ChannelIndex)
110   Вызывает Reservoir[ChannelIndex].SetNum(0, EAllowShrinking::No)
```

<a id="sym-1162199"></a>

## AdpcmAudioInfoPrivate::FAdpcmImpl::PrepareToLoop

Source/Runtime/AdpcmAudioDecoder/Module/Private/PcmAudioInfoHybrid.cpp, строка 114 · function

```
void AdpcmAudioInfoPrivate::FAdpcmImpl::PrepareToLoop()
```

Выполняет присваивание TotalFramesDecoded из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 114–119

```
118 Записывает в TotalFramesDecoded значение 0
```

<a id="sym-1162200"></a>

## AdpcmAudioInfoPrivate::FAdpcmImpl::Decode

Source/Runtime/AdpcmAudioDecoder/Module/Private/PcmAudioInfoHybrid.cpp, строка 121 · function

```
FDecodeResult AdpcmAudioInfoPrivate::FAdpcmImpl::Decode(const uint8 * CompressedData,const int32 CompressedDataSize,uint8 * OutPCMData,const int32 OutputPCMDataSize)
```

AST · строки 121–163

```
123 Объявляет — uint32 DstSizeFrames = OutputPCMDataSize / sizeof(int16) / NumChannels;
123 Операция — ;
124 Объявляет — int16* Dst = (int16*)OutPCMData;
125 Объявляет — uint8 const* Src = (uint8*)CompressedData;
126 Объявляет — uint32 SrcSize = CompressedDataSize;
128 Цикл с условием — while (true)
131   Если (!DrainReservoir(Dst, DstSizeFrames))
134     Выходит из ближайшего цикла или switch — break;
138   Объявляет — const int32 NumFramesToProduce = FMath::Min(UncompressedBlockSamples, TotalSamplesPerChannel - TotalFramesDecoded);
139   Если (NumFramesToProduce == 0)
141     Выходит из ближайшего цикла или switch — break;
145   Если (bool bHasError = false; !DecodeNextFrameBlock(Src, SrcSize, NumFramesToProduce, bHasError))
148     Если (bHasError)
150       Вызывает Owner->SetErrorFlag()
152     Выходит из ближайшего цикла или switch — break;
155   Обновляет TotalFramesDecoded операцией += с NumFramesToProduce
158 Объявляет — FDecodeResult Result;
159 Записывает в Result.NumPcmBytesProduced значение UE_PTRDIFF_TO_INT32((uint8*)Dst - OutPCMData)
160 Записывает в Result.NumAudioFramesProduced значение Result.NumPcmBytesProduced / NumChannels / sizeof(uint16)
161 Записывает в Result.NumCompressedBytesConsumed значение UE_PTRDIFF_TO_INT32((uint8*)Src - CompressedData)
162 Возвращает Result
```

<a id="sym-1162201"></a>

## AdpcmAudioInfoPrivate::FAdpcmImpl::DrainReservoir

Source/Runtime/AdpcmAudioDecoder/Module/Private/PcmAudioInfoHybrid.cpp, строка 165 · function

```
bool AdpcmAudioInfoPrivate::FAdpcmImpl::DrainReservoir(int16 * & OutDst,uint32 & OutDstSizeFrames)
```

AST · строки 165–231

```
167 Вызывает check(NumChannels > 0)
168 Вызывает check(NumChannels == Reservoir.Num())
171 Если (NumFramesToSkip > 0)
173   Объявляет — const int32 NumFramesBeforeSkip = Reservoir[0].Num() - ReservoirStart;
174   Вызывает check(NumFramesBeforeSkip >= 0)
175   Объявляет — const int32 NumFramesToSkipInBuffer = FMath::Min<int32>(NumFramesBeforeSkip, NumFramesToSkip);
176   Обновляет ReservoirStart операцией += с NumFramesToSkipInBuffer
177   Обновляет NumFramesToSkip операцией -= с NumFramesToSkipInBuffer
180 Объявляет — const int32 NumSrcFrames = Reservoir[0].Num() - ReservoirStart;
181 Вызывает check(NumSrcFrames >= 0)
182 Объявляет — const int32 NumDstFrames = OutDstSizeFrames;
183 Объявляет — const int32 NumFramesToCopy = FMath::Min(NumDstFrames, NumSrcFrames);
186 Если (NumFramesToCopy > 0)
188   Выбор ветви — switch (NumChannels)
190     Ветка 1
192       Вызывает FMemory::Memcpy(OutDst, Reservoir[0].GetData() + ReservoirStart, NumFramesToCopy * sizeof(int16))
193       Выходит из ближайшего цикла или switch — break;
195     Ветка default
198       Цикл — for (int32 Channel = 0; Channel < NumChannels; ++Channel)
200         Объявляет — TStridedView<int16> DstChannel = MakeStridedView(sizeof(int16) * NumChannels, OutDst + Channel, NumFramesToCopy);
201         Объявляет — const int16* Src = Reservoir[Channel].GetData() + ReservoirStart;
202         Цикл — for (int32 Frame = 0; Frame < NumFramesToCopy; ++Frame)
204           Записывает в DstChannel[Frame] значение *Src++
207       Выходит из ближайшего цикла или switch — break;
212   Обновляет ReservoirStart операцией += с NumFramesToCopy
212   Операция — ;
213   Если (ReservoirStart == Reservoir[0].Num())
215     Цикл — for (int32 Channel = 0; Channel < NumChannels; ++Channel)
217       Вызывает Reservoir[Channel].SetNum(0, EAllowShrinking::No)
219     Записывает в ReservoirStart значение 0
223   Обновляет OutDstSizeFrames операцией -= с NumFramesToCopy
226   Обновляет OutDst операцией += с NumFramesToCopy * NumChannels
230 Возвращает OutDstSizeFrames > 0
```

<a id="sym-1162202"></a>

## AdpcmAudioInfoPrivate::FAdpcmImpl::DecodeNextFrameBlock

Source/Runtime/AdpcmAudioDecoder/Module/Private/PcmAudioInfoHybrid.cpp, строка 233 · function

```
bool AdpcmAudioInfoPrivate::FAdpcmImpl::DecodeNextFrameBlock(const uint8 * & Src,uint32 & SrcSize,const int32 NumFramesToProduce,bool & bHasError)
```

AST · строки 233–267

```
237 Если ((int32)SrcSize < CompressedBlockSize * NumChannels)
240   Возвращает false
244 Цикл — for (int32 Channel = 0; Channel < NumChannels; ++Channel)
246   Объявляет — const uint8* SrcChannelBlock = Src + (ChannelBlockStride * Channel);
249   Объявляет — TArray<int16>& DstChannel = Reservoir[Channel];
250   Объявляет — const int32 NumBefore = DstChannel.Num() - ReservoirStart;
251   Вызывает check(NumBefore >= 0)
252   Вызывает DstChannel.SetNum(NumBefore + NumFramesToProduce, EAllowShrinking::No)
254   Если (!ADPCM::DecodeBlock(SrcChannelBlock, CompressedBlockSize, DstChannel.GetData() + NumBefore, NumFramesToProduce))
256     Записывает в bHasError значение true
257     Возвращает false
262 Обновляет SrcSize операцией -= с SrcAdvanceStride
263 Обновляет Src операцией += с SrcAdvanceStride
266 Возвращает true
```

<a id="sym-1162203"></a>

## AdpcmAudioInfoPrivate::FPcmImpl::ParseWaveHeader

Source/Runtime/AdpcmAudioDecoder/Module/Private/PcmAudioInfoHybrid.cpp, строка 286 · function

```
bool AdpcmAudioInfoPrivate::FPcmImpl::ParseWaveHeader(const FWaveModInfo & WaveInfo,const WaveFormatHeader * FormatHeader,const uint32 HeaderSize)
```

AST · строки 286–298

```
288 Если (!ensure(FormatHeader->wFormatTag == WAVE_FORMAT_LPCM))
290   Возвращает false
294 Записывает в TotalDecodedSize значение WaveInfo.SampleDataSize
295 Записывает в TotalSamplesPerChannel значение TotalDecodedSize / sizeof(uint16) / NumChannels
297 Возвращает true
```

<a id="sym-1162204"></a>

## AdpcmAudioInfoPrivate::FPcmImpl::Decode

Source/Runtime/AdpcmAudioDecoder/Module/Private/PcmAudioInfoHybrid.cpp, строка 300 · function

```
FDecodeResult AdpcmAudioInfoPrivate::FPcmImpl::Decode(const uint8 * CompressedData,const int32 CompressedDataSize,uint8 * OutPCMData,const int32 OutputPCMDataSize)
```

AST · строки 300–312

```
302 Объявляет — const int32 ConsumedBytes = FMath::Min(OutputPCMDataSize, CompressedDataSize);
305 Вызывает FMemory::Memcpy(OutPCMData, CompressedData, ConsumedBytes)
307 Объявляет — FDecodeResult Result;
308 Записывает в Result.NumAudioFramesProduced значение (ConsumedBytes / sizeof(int16)) / NumChannels
309 Записывает в Result.NumCompressedBytesConsumed значение ConsumedBytes
310 Записывает в Result.NumPcmBytesProduced значение ConsumedBytes
311 Возвращает Result
```

<a id="sym-1162205"></a>

## AdpcmAudioInfoPrivate::FPcmImpl::GetFrameSize

Source/Runtime/AdpcmAudioDecoder/Module/Private/PcmAudioInfoHybrid.cpp, строка 314 · function

```
int32 AdpcmAudioInfoPrivate::FPcmImpl::GetFrameSize()
```

AST · строки 314–323

```
317 Объявляет — const uint32 SrcBufferDataSize = Owner->GetSrcBufferDataSize();
318 Объявляет — const uint32 SrcBufferOffset = Owner->GetSrcBufferOffset();
319 Объявляет — const int32 RemainingInChunk = FMath::Max<int32>(SrcBufferDataSize - SrcBufferOffset, 0);
320 Объявляет — const int32 PcmStreamingFrame = FMath::Min<int32>(RemainingInChunk, MONO_PCM_BUFFER_SIZE);
322 Возвращает PcmStreamingFrame
```

<a id="sym-1162206"></a>

## AdpcmAudioInfoPrivate::FPcmImpl::GetMaxFrameSizeSamples

Source/Runtime/AdpcmAudioDecoder/Module/Private/PcmAudioInfoHybrid.cpp, строка 325 · function

```
uint32 AdpcmAudioInfoPrivate::FPcmImpl::GetMaxFrameSizeSamples() const
```

AST · строки 325–328

```
327 Возвращает MONO_PCM_BUFFER_SAMPLES
```

<a id="sym-1162207"></a>

## AdpcmAudioInfoPrivate::FPcmImpl::SeekToFrame

Source/Runtime/AdpcmAudioDecoder/Module/Private/PcmAudioInfoHybrid.cpp, строка 330 · function

```
void AdpcmAudioInfoPrivate::FPcmImpl::SeekToFrame(const uint32 InSeekFrame)
```

AST · строки 330–335

```
332 Объявляет — const uint32 SeekFrameClamped = FMath::Clamp<uint32>(InSeekFrame, 0, TotalSamplesPerChannel - 1);
333 Объявляет — const uint32 AbsOffset = sizeof(int16) * NumChannels * SeekFrameClamped;
334 Вызывает Owner->SeekToAbs(AbsOffset, SeekFrameClamped)
```

<a id="sym-1162208"></a>

## FPcmAudioInfoHybrid::AbsPositionToChunkIndexAndOffset

Source/Runtime/AdpcmAudioDecoder/Module/Private/PcmAudioInfoHybrid.cpp, строка 339 · function

```
bool FPcmAudioInfoHybrid::AbsPositionToChunkIndexAndOffset(const uint64 InAbsPosition,uint32 & OutChunkIndex,uint32 & OutChunkOffset) const
```

AST · строки 339–362

```
345 Если (const TSharedPtr<const FSoundWaveData>& Wave = GetStreamingSoundWaveData(); Wave.IsValid() && Wave->IsStreaming())
347   Объявляет — const int32 NumChunks = Wave->GetNumChunks();
348   Объявляет — uint64 AbsChunkOffset = AudioDataOffset;
349   Цикл — for (int32 ChunkIndex = AudioDataChunkIndex; ChunkIndex < NumChunks; ++ChunkIndex)
351     Объявляет — const FStreamedAudioChunk& Chunk = Wave->GetChunk(ChunkIndex);
352     Если (InAbsPosition >= AbsChunkOffset && InAbsPosition < AbsChunkOffset + Chunk.AudioDataSize)
354       Записывает в OutChunkIndex значение ChunkIndex
355       Записывает в OutChunkOffset значение IntCastChecked<uint32>(InAbsPosition - AbsChunkOffset)
356       Возвращает true
358     Обновляет AbsChunkOffset операцией += с Chunk.AudioDataSize
361 Возвращает false
```

<a id="sym-1162209"></a>

## FPcmAudioInfoHybrid::ParseHeader

Source/Runtime/AdpcmAudioDecoder/Module/Private/PcmAudioInfoHybrid.cpp, строка 364 · function

```
bool FPcmAudioInfoHybrid::ParseHeader(const uint8 * InSrcBufferData,uint32 InSrcBufferDataSize,FSoundQualityInfo * QualityInfo)
```

AST · строки 364–439

```
366 Записывает в SrcBufferData значение InSrcBufferData
367 Записывает в SrcBufferDataSize значение InSrcBufferDataSize
368 Записывает в SrcBufferOffset значение 0
369 Записывает в CurrentSampleCount значение 0
372 Объявляет — const bool bParseJustHeader = GetStreamingSoundWaveData().IsValid() && GetStreamingSoundWaveData()->IsStreaming();
374 Объявляет — void* FormatHeader = nullptr;
375 Объявляет — FWaveModInfo WaveInfo;
376 Если (!WaveInfo.ReadWaveInfo(InSrcBufferData, InSrcBufferDataSize, nullptr, bParseJustHeader, &FormatHeader))
378   Вызывает UE_LOGF(LogAudio, Error, "%s WaveInfo.ReadWaveInfo Failed", __func__)
379   Возвращает false
381 Если (!FormatHeader)
383   Вызывает UE_LOGF(LogAudio, Error, "%s WaveInfo.ReadInfo Failed to return a Header", __func__)
384   Возвращает false
388 Объявляет — const uint32 HeaderSize = UE_PTRDIFF_TO_UINT32(WaveInfo.SampleDataStart - InSrcBufferData);
389 Если (HeaderSize < sizeof(WaveFormatHeader))
391   Вызывает UE_LOGF(LogAudio, Error, "%s HeaderSize=%u", __func__, HeaderSize)
392   Возвращает false
396 Записывает в NumChannels значение *WaveInfo.pChannels
397 Если (NumChannels <= 0)
399   Вызывает UE_LOGF(LogAudio, Error, "%s NumChannels=%u", __func__, NumChannels)
400   Возвращает false
402 Объявляет — const uint32 SampleRate = *WaveInfo.pSamplesPerSec;
403 Если (SampleRate == 0)
405   Вызывает UE_LOGF(LogAudio, Error, "%s SampleRate=%u", __func__, SampleRate)
406   Возвращает false
410 Записывает в Impl значение CreateImpl(*WaveInfo.pFormatTag, NumChannels, SampleRate)
411 Если (!Impl.IsValid())
413   Вызывает UE_LOGF(LogAudio, Error, "%s, Failed to Create Impl for %u", __func__, *WaveInfo.pFormatTag)
414   Возвращает false
418 Если (!Impl->ParseWaveHeader(WaveInfo, static_cast<const WaveFormatHeader*>(FormatHeader), HeaderSize))
420   Возвращает false
424 Обновляет SrcBufferOffset операцией += с HeaderSize
425 Записывает в AudioDataOffset значение SrcBufferOffset
426 Записывает в AudioDataChunkIndex значение CurrentChunkIndex
429 Записывает в TrueSampleCount значение Impl->GetTotalSamplesPerChannel() * NumChannels
431 Если (QualityInfo)
433   Записывает в QualityInfo->SampleRate значение *WaveInfo.pSamplesPerSec
434   Записывает в QualityInfo->NumChannels значение *WaveInfo.pChannels
435   Записывает в QualityInfo->SampleDataSize значение Impl->GetTotalSamplesPerChannel() * NumChannels * sizeof(int16)
436   Записывает в QualityInfo->Duration значение (float)Impl->GetTotalSamplesPerChannel() / QualityInfo->SampleRate
438 Возвращает true
```

<a id="sym-1162210"></a>

## FPcmAudioInfoHybrid::CreateImpl

Source/Runtime/AdpcmAudioDecoder/Module/Private/PcmAudioInfoHybrid.cpp, строка 441 · function

```
TUniquePtr<FPcmAudioInfoHybrid::FHybridImpl> FPcmAudioInfoHybrid::CreateImpl(const uint8 InFormatId,const int32 InNumChannels,const uint32 InSampleRate)
```

AST · строки 441–454

```
443 Объявляет — using namespace AdpcmAudioInfoPrivate;
444 Выбор ветви — switch (InFormatId)
446   Ветка WAVE_FORMAT_LPCM
447     Возвращает MakeUnique<FPcmImpl>(this, InNumChannels, InSampleRate)
448   Ветка WAVE_FORMAT_ADPCM
449     Возвращает MakeUnique<FAdpcmImpl>(this, InNumChannels, InSampleRate )
450   Ветка default
451     Выходит из ближайшего цикла или switch — break;
453 Возвращает {}
```

<a id="sym-1162211"></a>

## FPcmAudioInfoHybrid::SeekToAbs

Source/Runtime/AdpcmAudioDecoder/Module/Private/PcmAudioInfoHybrid.cpp, строка 456 · function

```
void FPcmAudioInfoHybrid::SeekToAbs(const uint64 InAbsPosition,const uint64 InSeekFrame)
```

AST · строки 456–472

```
458 Если (IsStreaming())
460   Если (uint32 ChunkIndex, ChunkOffset; AbsPositionToChunkIndexAndOffset(InAbsPosition, ChunkIndex, ChunkOffset))
462     Вызывает SetSeekBlockIndex(ChunkIndex)
463     Вызывает SetSeekBlockOffset(ChunkOffset)
464     Вызывает SetCurrentSampleCount(InSeekFrame)
467 Иначе
469   Вызывает SetSrcBufferOffset(GetAudioDataOffset() + InAbsPosition)
470   Вызывает SetCurrentSampleCount(InSeekFrame)
```

<a id="sym-1162212"></a>

## FPcmAudioInfoHybrid::FHybridImpl::SeekToTime

Source/Runtime/AdpcmAudioDecoder/Module/Private/PcmAudioInfoHybrid.cpp, строка 474 · function

```
void FPcmAudioInfoHybrid::FHybridImpl::SeekToTime(const float InSeekTime)
```

Границы Ctags · строки 474–480

```
476 Вызывает check(TotalSamplesPerChannel > 0)
477 Объявляет — const uint32 SeekFrame = InSeekTime * SampleRate;
478 Объявляет — const uint32 SeekFrameClamped = FMath::Clamp<uint32>( SeekFrame, 0, TotalSamplesPerChannel - 1);
479 Вызывает SeekToFrame(SeekFrameClamped)
```

<a id="sym-1162213"></a>

## FPcmAudioInfoHybrid::FPcmAudioInfoHybrid

Source/Runtime/AdpcmAudioDecoder/Module/Private/PcmAudioInfoHybrid.h, строка 11 · prototype

```
FPcmAudioInfoHybrid::FPcmAudioInfoHybrid()
```

Явное объявление · строки 11–11

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1162214"></a>

## FPcmAudioInfoHybrid::~FPcmAudioInfoHybrid

Source/Runtime/AdpcmAudioDecoder/Module/Private/PcmAudioInfoHybrid.h, строка 12 · prototype

```
FPcmAudioInfoHybrid::~FPcmAudioInfoHybrid()
```

Явное объявление · строки 12–12

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1162215"></a>

## FPcmAudioInfoHybrid::FHybridImpl::FHybridImpl

Source/Runtime/AdpcmAudioDecoder/Module/Private/PcmAudioInfoHybrid.h, строка 19 · function

```
FHybridImpl FPcmAudioInfoHybrid::FHybridImpl::FHybridImpl(FPcmAudioInfoHybrid * InOwner,const int32 InNumChannels,const uint32 InSampleRate)
```

AST · строки 19–23

```
20 Инициализирует — : Owner(InOwner) , NumChannels(InNumChannels) , SampleRate(InSampleRate)
23 Пустое тело функции.
```

<a id="sym-1162216"></a>

## FPcmAudioInfoHybrid::FHybridImpl::~FHybridImpl

Source/Runtime/AdpcmAudioDecoder/Module/Private/PcmAudioInfoHybrid.h, строка 25 · prototype

```
FPcmAudioInfoHybrid::FHybridImpl::~FHybridImpl()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1162217"></a>

## FPcmAudioInfoHybrid::FHybridImpl::PrepareToLoop

Source/Runtime/AdpcmAudioDecoder/Module/Private/PcmAudioInfoHybrid.h, строка 26 · function

```
void FPcmAudioInfoHybrid::FHybridImpl::PrepareToLoop()
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-1162218"></a>

## FPcmAudioInfoHybrid::FHybridImpl::ParseWaveHeader

Source/Runtime/AdpcmAudioDecoder/Module/Private/PcmAudioInfoHybrid.h, строка 27 · prototype

```
bool FPcmAudioInfoHybrid::FHybridImpl::ParseWaveHeader(const FWaveModInfo & WaveInfo,const WaveFormatHeader * FormatHeader,const uint32 HeaderSize)
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1162219"></a>

## FPcmAudioInfoHybrid::FHybridImpl::GetFrameSize

Source/Runtime/AdpcmAudioDecoder/Module/Private/PcmAudioInfoHybrid.h, строка 28 · prototype

```
int32 FPcmAudioInfoHybrid::FHybridImpl::GetFrameSize()
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1162220"></a>

## FPcmAudioInfoHybrid::FHybridImpl::GetMaxFrameSizeSamples

Source/Runtime/AdpcmAudioDecoder/Module/Private/PcmAudioInfoHybrid.h, строка 29 · prototype

```
uint32 FPcmAudioInfoHybrid::FHybridImpl::GetMaxFrameSizeSamples() const
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1162221"></a>

## FPcmAudioInfoHybrid::FHybridImpl::SeekToFrame

Source/Runtime/AdpcmAudioDecoder/Module/Private/PcmAudioInfoHybrid.h, строка 30 · prototype

```
void FPcmAudioInfoHybrid::FHybridImpl::SeekToFrame(const uint32 InSeekFrame)
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1162222"></a>

## FPcmAudioInfoHybrid::FHybridImpl::SeekToTime

Source/Runtime/AdpcmAudioDecoder/Module/Private/PcmAudioInfoHybrid.h, строка 31 · prototype

```
void FPcmAudioInfoHybrid::FHybridImpl::SeekToTime(const float InSeekTime)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162212)

<a id="sym-1162223"></a>

## FPcmAudioInfoHybrid::FHybridImpl::Decode

Source/Runtime/AdpcmAudioDecoder/Module/Private/PcmAudioInfoHybrid.h, строка 32 · prototype

```
FDecodeResult FPcmAudioInfoHybrid::FHybridImpl::Decode(const uint8 * CompressedData,const int32 CompressedDataSize,uint8 * OutPCMData,const int32 OutputPCMDataSize)
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1162224"></a>

## FPcmAudioInfoHybrid::FHybridImpl::GetTotalDecodedSize

Source/Runtime/AdpcmAudioDecoder/Module/Private/PcmAudioInfoHybrid.h, строка 34 · function

```
uint32 FPcmAudioInfoHybrid::FHybridImpl::GetTotalDecodedSize() const
```

AST · строки 34–34

```
34 Возвращает TotalDecodedSize
```

<a id="sym-1162225"></a>

## FPcmAudioInfoHybrid::FHybridImpl::GetTotalSamplesPerChannel

Source/Runtime/AdpcmAudioDecoder/Module/Private/PcmAudioInfoHybrid.h, строка 35 · function

```
uint32 FPcmAudioInfoHybrid::FHybridImpl::GetTotalSamplesPerChannel() const
```

AST · строки 35–35

```
35 Возвращает TotalSamplesPerChannel
```

<a id="sym-1162226"></a>

## FPcmAudioInfoHybrid::ParseHeader

Source/Runtime/AdpcmAudioDecoder/Module/Private/PcmAudioInfoHybrid.h, строка 48 · prototype

```
bool FPcmAudioInfoHybrid::ParseHeader(const uint8 * InSrcBufferData,uint32 InSrcBufferDataSize,FSoundQualityInfo * QualityInfo)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162209)

Комментарий исходника

```
Parse the header information from the input source buffer data. This is dependent on compression format.
```

<a id="sym-1162227"></a>

## FPcmAudioInfoHybrid::CreateDecoder

Source/Runtime/AdpcmAudioDecoder/Module/Private/PcmAudioInfoHybrid.h, строка 51 · function

```
bool FPcmAudioInfoHybrid::CreateDecoder()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 51–51

```
51 Возвращает true
```

<a id="sym-1162228"></a>

## FPcmAudioInfoHybrid::PrepareToLoop

Source/Runtime/AdpcmAudioDecoder/Module/Private/PcmAudioInfoHybrid.h, строка 53 · function

```
void FPcmAudioInfoHybrid::PrepareToLoop()
```

Передаёт управление Impl->PrepareToLoop без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 53–56

```
55 Вызывает Impl->PrepareToLoop()
```

<a id="sym-1162229"></a>

## FPcmAudioInfoHybrid::GetFrameSize

Source/Runtime/AdpcmAudioDecoder/Module/Private/PcmAudioInfoHybrid.h, строка 57 · function

```
int32 FPcmAudioInfoHybrid::GetFrameSize()
```

Возвращает результат Impl->GetFrameSize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–60

```
59 Возвращает Impl->GetFrameSize()
```

<a id="sym-1162230"></a>

## FPcmAudioInfoHybrid::GetMaxFrameSizeSamples

Source/Runtime/AdpcmAudioDecoder/Module/Private/PcmAudioInfoHybrid.h, строка 61 · function

```
uint32 FPcmAudioInfoHybrid::GetMaxFrameSizeSamples() const
```

Возвращает результат Impl->GetMaxFrameSizeSamples без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–64

```
63 Возвращает Impl->GetMaxFrameSizeSamples()
```

<a id="sym-1162231"></a>

## FPcmAudioInfoHybrid::SeekToFrame

Source/Runtime/AdpcmAudioDecoder/Module/Private/PcmAudioInfoHybrid.h, строка 65 · function

```
void FPcmAudioInfoHybrid::SeekToFrame(const uint32 InSeekFrame)
```

Возвращает результат Impl->SeekToFrame с аргументами InSeekFrame. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 65–68

```
67 Возвращает Impl->SeekToFrame(InSeekFrame)
```

<a id="sym-1162232"></a>

## FPcmAudioInfoHybrid::SeekToTime

Source/Runtime/AdpcmAudioDecoder/Module/Private/PcmAudioInfoHybrid.h, строка 69 · function

```
void FPcmAudioInfoHybrid::SeekToTime(const float InSeekTime)
```

Возвращает результат Impl->SeekToTime с аргументами InSeekTime. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–72

```
71 Возвращает Impl->SeekToTime(InSeekTime)
```

<a id="sym-1162233"></a>

## FPcmAudioInfoHybrid::Decode

Source/Runtime/AdpcmAudioDecoder/Module/Private/PcmAudioInfoHybrid.h, строка 73 · function

```
FDecodeResult FPcmAudioInfoHybrid::Decode(const uint8 * CompressedData,const int32 CompressedDataSize,uint8 * OutPCMData,const int32 OutputPCMDataSize)
```

Возвращает результат Impl->Decode с аргументами CompressedData, CompressedDataSize, OutPCMData, OutputPCMDataSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–76

```
75 Возвращает Impl->Decode(CompressedData, CompressedDataSize, OutPCMData, OutputPCMDataSize)
```

<a id="sym-1162234"></a>

## FPcmAudioInfoHybrid::IsStreaming

Source/Runtime/AdpcmAudioDecoder/Module/Private/PcmAudioInfoHybrid.h, строка 79 · function

```
bool FPcmAudioInfoHybrid::IsStreaming() const
```

AST · строки 79–82

```
81 Возвращает GetStreamingSoundWaveData().IsValid() && GetStreamingSoundWaveData()->IsStreaming()
```

<a id="sym-1162235"></a>

## FPcmAudioInfoHybrid::SeekToAbs

Source/Runtime/AdpcmAudioDecoder/Module/Private/PcmAudioInfoHybrid.h, строка 83 · prototype

```
void FPcmAudioInfoHybrid::SeekToAbs(const uint64 InAbsPosition,const uint64 InSeekFrame)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162211)

<a id="sym-1162236"></a>

## FPcmAudioInfoHybrid::SetErrorFlag

Source/Runtime/AdpcmAudioDecoder/Module/Private/PcmAudioInfoHybrid.h, строка 84 · function

```
void FPcmAudioInfoHybrid::SetErrorFlag() const
```

Выполняет присваивание bHasError из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 84–84

```
84 Записывает в bHasError значение true
```

<a id="sym-1162237"></a>

## FPcmAudioInfoHybrid::GetAudioDataOffset

Source/Runtime/AdpcmAudioDecoder/Module/Private/PcmAudioInfoHybrid.h, строка 86 · function

```
uint32 FPcmAudioInfoHybrid::GetAudioDataOffset() const
```

AST · строки 86–86

```
86 Возвращает AudioDataOffset
```

<a id="sym-1162238"></a>

## FPcmAudioInfoHybrid::GetSrcBufferOffset

Source/Runtime/AdpcmAudioDecoder/Module/Private/PcmAudioInfoHybrid.h, строка 87 · function

```
uint32 FPcmAudioInfoHybrid::GetSrcBufferOffset() const
```

AST · строки 87–87

```
87 Возвращает SrcBufferOffset
```

<a id="sym-1162239"></a>

## FPcmAudioInfoHybrid::GetSrcBufferDataSize

Source/Runtime/AdpcmAudioDecoder/Module/Private/PcmAudioInfoHybrid.h, строка 88 · function

```
uint32 FPcmAudioInfoHybrid::GetSrcBufferDataSize() const
```

AST · строки 88–88

```
88 Возвращает SrcBufferDataSize
```

<a id="sym-1162240"></a>

## FPcmAudioInfoHybrid::CreateImpl

Source/Runtime/AdpcmAudioDecoder/Module/Private/PcmAudioInfoHybrid.h, строка 91 · prototype

```
TUniquePtr<FHybridImpl> FPcmAudioInfoHybrid::CreateImpl(const uint8 InFormatId,const int32 InNumChannels,const uint32 InSampleRate)
```

Реализация для этой записи пока не установлена.

<a id="sym-1162241"></a>

## FPcmAudioInfoHybrid::AbsPositionToChunkIndexAndOffset

Source/Runtime/AdpcmAudioDecoder/Module/Private/PcmAudioInfoHybrid.h, строка 92 · prototype

```
bool FPcmAudioInfoHybrid::AbsPositionToChunkIndexAndOffset(const uint64 AbsPosition,uint32 & ChunkIndex,uint32 & ChunkOffset) const
```

[Разбор связанной реализации](symbols-1163.md#sym-1162208)

<a id="sym-1162242"></a>

## FPcmAudioInfoHybrid::SetSeekBlockIndex

Source/Runtime/AdpcmAudioDecoder/Module/Private/PcmAudioInfoHybrid.h, строка 94 · function

```
void FPcmAudioInfoHybrid::SetSeekBlockIndex(const uint32 InStreamSeekBlockIndex)
```

AST · строки 94–101

```
96 Если (ensure(GetStreamingSoundWaveData().IsValid() && GetStreamingSoundWaveData()->IsStreaming() && InStreamSeekBlockIndex < GetStreamingSoundWaveData()->GetNumChunks()))
99   Записывает в StreamSeekBlockIndex значение InStreamSeekBlockIndex
```

<a id="sym-1162243"></a>

## FPcmAudioInfoHybrid::SetSeekBlockOffset

Source/Runtime/AdpcmAudioDecoder/Module/Private/PcmAudioInfoHybrid.h, строка 102 · function

```
void FPcmAudioInfoHybrid::SetSeekBlockOffset(const int32 InStreamSeekBlockOffset)
```

Выполняет присваивание StreamSeekBlockOffset из InStreamSeekBlockOffset. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 102–105

```
104 Записывает в StreamSeekBlockOffset значение InStreamSeekBlockOffset
```

<a id="sym-1162244"></a>

## FPcmAudioInfoHybrid::SetCurrentSampleCount

Source/Runtime/AdpcmAudioDecoder/Module/Private/PcmAudioInfoHybrid.h, строка 106 · function

```
void FPcmAudioInfoHybrid::SetCurrentSampleCount(const uint32 InSampleCount)
```

Выполняет присваивание CurrentSampleCount из InSampleCount. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 106–106

```
106 Записывает в CurrentSampleCount значение InSampleCount
```

<a id="sym-1162245"></a>

## FPcmAudioInfoHybrid::SetSrcBufferOffset

Source/Runtime/AdpcmAudioDecoder/Module/Private/PcmAudioInfoHybrid.h, строка 107 · function

```
void FPcmAudioInfoHybrid::SetSrcBufferOffset(const uint32 InSrcBufferOffset)
```

AST · строки 107–111

```
109 Вызывает ensure(InSrcBufferOffset < SrcBufferDataSize)
110 Записывает в SrcBufferOffset значение InSrcBufferOffset
```

<a id="sym-1162246"></a>

## ADPCM::GetAdaptationCoefficients

Source/Runtime/AdpcmAudioDecoder/Module/Public/Decoders/ADPCMAudioInfo.h, строка 44 · function

```
void ADPCM::GetAdaptationCoefficients(T (& OutAdaptationCoefficient1)[NUM_ADAPTATION_COEFF],T (& OutAdaptationCoefficient2)[NUM_ADAPTATION_COEFF])
```

AST · строки 44–58

```
47 Объявляет — static T AdaptationCoefficient1[] = { 256, 512, 0, 192, 240, 460, 392 };
51 Объявляет — static T AdaptationCoefficient2[] = { 0, -256, 0, 64, 0, -208, -232 };
56 Вызывает FMemory::Memcpy(&OutAdaptationCoefficient1, AdaptationCoefficient1, sizeof(AdaptationCoefficient1))
57 Вызывает FMemory::Memcpy(&OutAdaptationCoefficient2, AdaptationCoefficient2, sizeof(AdaptationCoefficient2))
```

<a id="sym-1162247"></a>

## ADPCM::ADPCMFormatHeader::ADPCMFormatHeader

Source/Runtime/AdpcmAudioDecoder/Module/Public/Decoders/ADPCMAudioInfo.h, строка 71 · function

```
ADPCM::ADPCMFormatHeader::ADPCMFormatHeader()
```

AST · строки 71–84

```
73 Вызывает FMemory::Memzero(this, sizeof(ADPCMFormatHeader))
74 Объявляет — int16 AdaptationCoefficient1[NUM_ADAPTATION_COEFF];
75 Объявляет — int16 AdaptationCoefficient2[NUM_ADAPTATION_COEFF];
76 Вызывает GetAdaptationCoefficients(AdaptationCoefficient1, AdaptationCoefficient2)
79 Цикл — for (int32 Coeff = 0, WriteIndex = 0; Coeff < NUM_ADAPTATION_COEFF; Coeff++)
81   Записывает в aCoef[WriteIndex++] значение AdaptationCoefficient1[Coeff]
82   Записывает в aCoef[WriteIndex++] значение AdaptationCoefficient2[Coeff]
```

<a id="sym-1162248"></a>

## FADPCMAudioInfo::FADPCMAudioInfo

Source/Runtime/AdpcmAudioDecoder/Module/Public/Decoders/ADPCMAudioInfo.h, строка 95 · prototype

```
FADPCMAudioInfo::FADPCMAudioInfo(void)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162161)

<a id="sym-1162249"></a>

## FADPCMAudioInfo::~FADPCMAudioInfo

Source/Runtime/AdpcmAudioDecoder/Module/Public/Decoders/ADPCMAudioInfo.h, строка 96 · prototype

```
FADPCMAudioInfo::~FADPCMAudioInfo(void)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162162)

<a id="sym-1162250"></a>

## FADPCMAudioInfo::ReadCompressedInfo

Source/Runtime/AdpcmAudioDecoder/Module/Public/Decoders/ADPCMAudioInfo.h, строка 98 · prototype

```
bool FADPCMAudioInfo::ReadCompressedInfo(const uint8 * InSrcBufferData,uint32 InSrcBufferDataSize,struct FSoundQualityInfo * QualityInfo)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162166)

Комментарий исходника

```
ICompressedAudioInfo Interface
```

<a id="sym-1162251"></a>

## FADPCMAudioInfo::ReadCompressedData

Source/Runtime/AdpcmAudioDecoder/Module/Public/Decoders/ADPCMAudioInfo.h, строка 99 · prototype

```
bool FADPCMAudioInfo::ReadCompressedData(uint8 * Destination,bool bLooping,uint32 BufferSize)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162167)

<a id="sym-1162252"></a>

## FADPCMAudioInfo::SeekToTime

Source/Runtime/AdpcmAudioDecoder/Module/Public/Decoders/ADPCMAudioInfo.h, строка 100 · prototype

```
void FADPCMAudioInfo::SeekToTime(const float SeekTime)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162163)

<a id="sym-1162253"></a>

## FADPCMAudioInfo::SeekToFrame

Source/Runtime/AdpcmAudioDecoder/Module/Public/Decoders/ADPCMAudioInfo.h, строка 101 · prototype

```
void FADPCMAudioInfo::SeekToFrame(const uint32 SeekFrame)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162164)

<a id="sym-1162254"></a>

## FADPCMAudioInfo::ExpandFile

Source/Runtime/AdpcmAudioDecoder/Module/Public/Decoders/ADPCMAudioInfo.h, строка 102 · prototype

```
void FADPCMAudioInfo::ExpandFile(uint8 * DstBuffer,struct FSoundQualityInfo * QualityInfo)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162168)

<a id="sym-1162255"></a>

## FADPCMAudioInfo::EnableHalfRate

Source/Runtime/AdpcmAudioDecoder/Module/Public/Decoders/ADPCMAudioInfo.h, строка 103 · function

```
void FADPCMAudioInfo::EnableHalfRate(bool HalfRate)
```

Границы Ctags · строки 103–103

```
103 Пустое тело функции.
```

<a id="sym-1162256"></a>

## FADPCMAudioInfo::GetSourceBufferSize

Source/Runtime/AdpcmAudioDecoder/Module/Public/Decoders/ADPCMAudioInfo.h, строка 104 · function

```
uint32 FADPCMAudioInfo::GetSourceBufferSize() const
```

AST · строки 104–104

```
104 Возвращает SrcBufferDataSize
```

<a id="sym-1162257"></a>

## FADPCMAudioInfo::UsesVorbisChannelOrdering

Source/Runtime/AdpcmAudioDecoder/Module/Public/Decoders/ADPCMAudioInfo.h, строка 105 · function

```
bool FADPCMAudioInfo::UsesVorbisChannelOrdering() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 105–105

```
105 Возвращает false
```

<a id="sym-1162258"></a>

## FADPCMAudioInfo::GetStreamBufferSize

Source/Runtime/AdpcmAudioDecoder/Module/Public/Decoders/ADPCMAudioInfo.h, строка 106 · prototype

```
int FADPCMAudioInfo::GetStreamBufferSize() const
```

[Разбор связанной реализации](symbols-1163.md#sym-1162169)

<a id="sym-1162259"></a>

## FADPCMAudioInfo::SupportsStreaming

Source/Runtime/AdpcmAudioDecoder/Module/Public/Decoders/ADPCMAudioInfo.h, строка 109 · function

```
bool FADPCMAudioInfo::SupportsStreaming() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 109–109

```
109 Возвращает true
```

<a id="sym-1162260"></a>

## FADPCMAudioInfo::StreamCompressedInfoInternal

Source/Runtime/AdpcmAudioDecoder/Module/Public/Decoders/ADPCMAudioInfo.h, строка 110 · prototype

```
bool FADPCMAudioInfo::StreamCompressedInfoInternal(const TSharedRef<const FSoundWaveData> & InWaveData,struct FSoundQualityInfo * QualityInfo)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162172)

<a id="sym-1162261"></a>

## FADPCMAudioInfo::StreamCompressedData

Source/Runtime/AdpcmAudioDecoder/Module/Public/Decoders/ADPCMAudioInfo.h, строка 111 · prototype

```
bool FADPCMAudioInfo::StreamCompressedData(uint8 * Destination,bool bLooping,uint32 BufferSize,int32 & OutNumBytesStreamed)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162173)

<a id="sym-1162262"></a>

## FADPCMAudioInfo::GetCurrentChunkIndex

Source/Runtime/AdpcmAudioDecoder/Module/Public/Decoders/ADPCMAudioInfo.h, строка 112 · function

```
int32 FADPCMAudioInfo::GetCurrentChunkIndex() const
```

AST · строки 112–115

```
114 Возвращает CurrentChunkIndex
```

<a id="sym-1162263"></a>

## FADPCMAudioInfo::GetCurrentChunkOffset

Source/Runtime/AdpcmAudioDecoder/Module/Public/Decoders/ADPCMAudioInfo.h, строка 116 · function

```
int32 FADPCMAudioInfo::GetCurrentChunkOffset() const
```

AST · строки 116–116

```
116 Возвращает CurrentChunkBufferOffset
```

<a id="sym-1162264"></a>

## FADPCMAudioInfo::ReleaseStreamChunk

Source/Runtime/AdpcmAudioDecoder/Module/Public/Decoders/ADPCMAudioInfo.h, строка 117 · prototype

```
bool FADPCMAudioInfo::ReleaseStreamChunk(bool bBlockUntilReleased)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162174)

<a id="sym-1162265"></a>

## FADPCMAudioInfo::GetFormatTag

Source/Runtime/AdpcmAudioDecoder/Module/Public/Decoders/ADPCMAudioInfo.h, строка 120 · function

```
uint16 FADPCMAudioInfo::GetFormatTag()
```

AST · строки 120–130

```
122 Если (WaveInfo.pFormatTag)
124   Возвращает *WaveInfo.pFormatTag
126 Иначе
128   Возвращает 0
```

<a id="sym-1162266"></a>

## FADPCMAudioInfo::GetNumChannels

Source/Runtime/AdpcmAudioDecoder/Module/Public/Decoders/ADPCMAudioInfo.h, строка 132 · function

```
int32 FADPCMAudioInfo::GetNumChannels()
```

AST · строки 132–135

```
134 Возвращает NumChannels
```

<a id="sym-1162267"></a>

## FADPCMAudioInfo::GetLoadedChunk

Source/Runtime/AdpcmAudioDecoder/Module/Public/Decoders/ADPCMAudioInfo.h, строка 142 · prototype

```
const uint8 * FADPCMAudioInfo::GetLoadedChunk(const FSoundWaveData & InSoundWaveData,uint32 ChunkIndex,uint32 & OutChunkSize)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162175)

Комментарий исходника

```
Wrapper function that returns a pointer to the currently used compressed data.
If a non-zero chunk is requested, this function also aquires a reference to that chunk
until we move on to a different chunk.
```

<a id="sym-1162268"></a>

## FADPCMAudioInfo::ProcessSeekRequest

Source/Runtime/AdpcmAudioDecoder/Module/Public/Decoders/ADPCMAudioInfo.h, строка 182 · prototype

```
void FADPCMAudioInfo::ProcessSeekRequest()
```

[Разбор связанной реализации](symbols-1163.md#sym-1162170)

<a id="sym-1162269"></a>

## FADPCMAudioInfo::SeekToFrameInternal

Source/Runtime/AdpcmAudioDecoder/Module/Public/Decoders/ADPCMAudioInfo.h, строка 183 · prototype

```
void FADPCMAudioInfo::SeekToFrameInternal(const uint32 InSeekFrame)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162165)

<a id="sym-1162270"></a>

## FADPCMAudioInfo::ResetSeekState

Source/Runtime/AdpcmAudioDecoder/Module/Public/Decoders/ADPCMAudioInfo.h, строка 184 · prototype

```
void FADPCMAudioInfo::ResetSeekState()
```

[Разбор связанной реализации](symbols-1163.md#sym-1162171)

<a id="sym-1162271"></a>

## IMPLEMENT_MODULE

Source/Runtime/AdvancedWidgets/Private/AdvancedWidgetsModule.cpp, строка 10 · prototype

```
IMPLEMENT_MODULE(FAdvancedWidgetsModule,AdvancedWidgets)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1162272"></a>

## FAdvancedWidgetsModule::GetModule

Source/Runtime/AdvancedWidgets/Private/AdvancedWidgetsModule.cpp, строка 17 · function

```
FAdvancedWidgetsModule & FAdvancedWidgetsModule::GetModule()
```

Границы Ctags · строки 17–20

```
19 Возвращает FModuleManager::LoadModuleChecked<FAdvancedWidgetsModule>(UE::AdvancedWidgets::Private::NAME_AdvancedWidgets)
```

<a id="sym-1162273"></a>

## FAdvancedWidgetsModule::GetModulePtr

Source/Runtime/AdvancedWidgets/Private/AdvancedWidgetsModule.cpp, строка 22 · function

```
FAdvancedWidgetsModule * FAdvancedWidgetsModule::GetModulePtr()
```

AST · строки 22–25

```
24 Возвращает FModuleManager::GetModulePtr<FAdvancedWidgetsModule>(UE::AdvancedWidgets::Private::NAME_AdvancedWidgets)
```

<a id="sym-1162274"></a>

## FAdvancedWidgetsModule::StartupModule

Source/Runtime/AdvancedWidgets/Private/AdvancedWidgetsModule.cpp, строка 27 · function

```
void FAdvancedWidgetsModule::StartupModule()
```

AST · строки 27–31

```
29 Вызывает UE::AdvancedWidgets::FAdvancedWidgetsStyle::Create()
30 Записывает в PropertyValueFactory значение MakeUnique<UE::PropertyViewer::FPropertyValueFactory>()
```

<a id="sym-1162275"></a>

## FAdvancedWidgetsModule::ShutdownModule

Source/Runtime/AdvancedWidgets/Private/AdvancedWidgetsModule.cpp, строка 33 · function

```
void FAdvancedWidgetsModule::ShutdownModule()
```

Передаёт управление UE::AdvancedWidgets::FAdvancedWidgetsStyle::Destroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 33–36

```
35 Вызывает UE::AdvancedWidgets::FAdvancedWidgetsStyle::Destroy()
```

<a id="sym-1162276"></a>

## FAdvancedWidgetsModule::GetPropertyValueFactory

Source/Runtime/AdvancedWidgets/Private/AdvancedWidgetsModule.cpp, строка 38 · function

```
UE::PropertyViewer::FPropertyValueFactory & FAdvancedWidgetsModule::GetPropertyValueFactory() const
```

Границы Ctags · строки 38–41

```
40 Возвращает *(PropertyValueFactory.Get())
```

<a id="sym-1162277"></a>

## URadialSlider::URadialSlider

Source/Runtime/AdvancedWidgets/Private/Components/RadialSlider.cpp, строка 16 · function

```
URadialSlider::URadialSlider(const FObjectInitializer & ObjectInitializer)
```

AST · строки 16–57

```
17 Инициализирует — : Super(ObjectInitializer)
19 Записывает в bUseCustomDefaultValue значение false
20 Записывает в CustomDefaultValue значение 0.0f
23 Вызывает SliderRange.GetRichCurve()->AddKey(0.0f, 0.0f)
24 Вызывает SliderRange.GetRichCurve()->AddKey(1.0f, 1.0f)
26 Записывает в SliderHandleStartAngle значение 60.0f
27 Записывает в SliderHandleEndAngle значение 300.0f
28 Записывает в AngularOffset значение 0.0f
29 Записывает в HandStartEndRatio значение FVector2D(0.0f, 1.0f)
30 Записывает в SliderBarColor значение FLinearColor::Gray
31 Записывает в SliderProgressColor значение FLinearColor::White
32 Записывает в SliderHandleColor значение FLinearColor::White
33 Записывает в CenterBackgroundColor значение FLinearColor::Transparent
34 Записывает в StepSize значение 0.01f
35 Записывает в IsFocusable значение true
36 Записывает в MouseUsesStep значение false
37 Записывает в RequiresControllerLock значение true
38 Записывает в UseVerticalDrag значение false
39 Записывает в ShowSliderHandle значение true
40 Записывает в ShowSliderHand значение false
42 Если (DefaultSliderStyle == nullptr)
45   Записывает в DefaultSliderStyle значение new FSliderStyle(FCoreStyle::Get().GetWidgetStyle<FSliderStyle>("Slider"))
48   Вызывает DefaultSliderStyle->UnlinkColors()
51 Записывает в WidgetStyle значение *DefaultSliderStyle
53 Ветка препроцессора — #if WITH_EDITORONLY_DATA
54   Записывает в AccessibleBehavior значение ESlateAccessibleBehavior::Summary
55   Записывает в bCanChildrenBeAccessible значение false
```

<a id="sym-1162278"></a>

## URadialSlider::RebuildWidget

Source/Runtime/AdvancedWidgets/Private/Components/RadialSlider.cpp, строка 59 · function

```
TSharedRef<SWidget> URadialSlider::RebuildWidget()
```

AST · строки 59–71

```
61 Записывает в MyRadialSlider значение SNew(SRadialSlider) .Style(&WidgetStyle) .IsFocusable(IsFocusable) .OnMouseCaptureBegin(BIND_UOBJECT_DELEGATE(FSimpleDelegate, HandleOnMouseCaptureBegin)) .OnMouseCaptureEnd(BIND_UOBJECT_DELEGATE(FSimpleDelegate, HandleOnMouseCaptureEnd)) .OnControllerCaptureBegin(BIND_UOBJECT_DELEGATE(FSimpleDelegate, HandleOnControllerCaptureBegin)) .OnControllerCaptureEnd(BIND_UOBJECT_DELEGATE(FSimpleDelegate, HandleOnControllerCaptureEnd)) .OnValueChanged(BIND_UOBJECT_DELEGATE(FOnFloatValueChanged, HandleOnValueChanged))
70 Возвращает MyRadialSlider.ToSharedRef()
```

<a id="sym-1162279"></a>

## URadialSlider::SynchronizeProperties

Source/Runtime/AdvancedWidgets/Private/Components/RadialSlider.cpp, строка 73 · function

```
void URadialSlider::SynchronizeProperties()
```

AST с фрагментами · строки 73–134

```
75 Вызывает Super::SynchronizeProperties()
77 Если (!MyRadialSlider.IsValid())
79   Завершает вызов без значения
82 Объявляет — FRichCurve* OurCurve = SliderRange.GetRichCurve();
83 Цикл — for (int32 i = 0; i < OurCurve->Keys.Num() - 1; i++)
85   Если (i > 0)
87     Объявляет — const float PreviousCurveKeyTime = OurCurve->Keys[i - 1].Time;
88     Если (OurCurve->Keys[i].Time < PreviousCurveKeyTime)
90       Записывает в OurCurve->Keys[i].Time значение PreviousCurveKeyTime
93     Объявляет — const float PreviousCurveKeyValue = OurCurve->Keys[i - 1].Value;
94     Если (OurCurve->Keys[i].Value < PreviousCurveKeyValue)
96       Записывает в OurCurve->Keys[i].Value значение PreviousCurveKeyValue
100   Объявляет — const float NextCurveKeyTime = OurCurve->Keys[i + 1].Time;
101   Если (OurCurve->Keys[i].Time > NextCurveKeyTime)
103     Записывает в OurCurve->Keys[i].Time значение NextCurveKeyTime
106   Объявляет — const float NextCurveKeyValue = OurCurve->Keys[i + 1].Value;
107   Если (OurCurve->Keys[i].Value > NextCurveKeyValue)
109     Записывает в OurCurve->Keys[i].Value значение NextCurveKeyValue
113 Объявляет — TAttribute<float> ValueBinding = PROPERTY_BINDING(float, Value);
115 Вызывает MyRadialSlider->SetMouseUsesStep(MouseUsesStep)
116 Вызывает MyRadialSlider->SetRequiresControllerLock(RequiresControllerLock)
117 Вызывает MyRadialSlider->SetSliderBarColor(SliderBarColor)
118 Вызывает MyRadialSlider->SetSliderProgressColor(SliderProgressColor)
119 Вызывает MyRadialSlider->SetSliderHandleColor(SliderHandleColor)
120 Вызывает MyRadialSlider->SetCenterBackgroundColor(CenterBackgroundColor)
121 Вызывает MyRadialSlider->SetValue(ValueBinding)
122 Вызывает MyRadialSlider->SetUseCustomDefaultValue(bUseCustomDefaultValue)
123 Вызывает MyRadialSlider->SetCustomDefaultValue(CustomDefaultValue)
124 Вызывает MyRadialSlider->SetSliderRange(SliderRange)
125 Вызывает MyRadialSlider->SetValueTags(ValueTags)
126 Вызывает MyRadialSlider->SetSliderHandleStartAngleAndSliderHandleEndAngle(SliderHandleStartAngle, SliderHandleEndAngle)
127 Вызывает MyRadialSlider->SetAngularOffset(AngularOffset)
128 Вызывает MyRadialSlider->SetHandStartEndRatio(HandStartEndRatio)
129 Вызывает MyRadialSlider->SetLocked(Locked)
130 Вызывает MyRadialSlider->SetStepSize(StepSize)
131 Вызывает MyRadialSlider->SetUseVerticalDrag(UseVerticalDrag)
132 Вызывает MyRadialSlider->SetShowSliderHandle(ShowSliderHandle)
133 Вызывает MyRadialSlider->SetShowSliderHand(ShowSliderHand)
```

<a id="sym-1162280"></a>

## URadialSlider::ReleaseSlateResources

Source/Runtime/AdvancedWidgets/Private/Components/RadialSlider.cpp, строка 136 · function

```
void URadialSlider::ReleaseSlateResources(bool bReleaseChildren)
```

AST · строки 136–141

```
138 Вызывает Super::ReleaseSlateResources(bReleaseChildren)
140 Вызывает MyRadialSlider.Reset()
```

<a id="sym-1162281"></a>

## URadialSlider::HandleOnValueChanged

Source/Runtime/AdvancedWidgets/Private/Components/RadialSlider.cpp, строка 143 · function

```
void URadialSlider::HandleOnValueChanged(float InValue)
```

Передаёт управление OnValueChanged.Broadcast с аргументами InValue. Сам вызов записан как отдельная инструкция.

AST · строки 143–146

```
145 Вызывает OnValueChanged.Broadcast(InValue)
```

<a id="sym-1162282"></a>

## URadialSlider::HandleOnMouseCaptureBegin

Source/Runtime/AdvancedWidgets/Private/Components/RadialSlider.cpp, строка 148 · function

```
void URadialSlider::HandleOnMouseCaptureBegin()
```

Передаёт управление OnMouseCaptureBegin.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 148–151

```
150 Вызывает OnMouseCaptureBegin.Broadcast()
```

<a id="sym-1162283"></a>

## URadialSlider::HandleOnMouseCaptureEnd

Source/Runtime/AdvancedWidgets/Private/Components/RadialSlider.cpp, строка 153 · function

```
void URadialSlider::HandleOnMouseCaptureEnd()
```

Передаёт управление OnMouseCaptureEnd.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 153–156

```
155 Вызывает OnMouseCaptureEnd.Broadcast()
```

<a id="sym-1162284"></a>

## URadialSlider::HandleOnControllerCaptureBegin

Source/Runtime/AdvancedWidgets/Private/Components/RadialSlider.cpp, строка 158 · function

```
void URadialSlider::HandleOnControllerCaptureBegin()
```

Передаёт управление OnControllerCaptureBegin.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 158–161

```
160 Вызывает OnControllerCaptureBegin.Broadcast()
```

<a id="sym-1162285"></a>

## URadialSlider::HandleOnControllerCaptureEnd

Source/Runtime/AdvancedWidgets/Private/Components/RadialSlider.cpp, строка 163 · function

```
void URadialSlider::HandleOnControllerCaptureEnd()
```

Передаёт управление OnControllerCaptureEnd.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 163–166

```
165 Вызывает OnControllerCaptureEnd.Broadcast()
```

<a id="sym-1162286"></a>

## URadialSlider::GetValue

Source/Runtime/AdvancedWidgets/Private/Components/RadialSlider.cpp, строка 168 · function

```
float URadialSlider::GetValue() const
```

AST · строки 168–176

```
170 Если (MyRadialSlider.IsValid() )
172   Возвращает MyRadialSlider->GetValue()
175 Возвращает Value
```

<a id="sym-1162287"></a>

## URadialSlider::GetCustomDefaultValue

Source/Runtime/AdvancedWidgets/Private/Components/RadialSlider.cpp, строка 178 · function

```
float URadialSlider::GetCustomDefaultValue() const
```

AST · строки 178–186

```
180 Если (MyRadialSlider.IsValid())
182   Возвращает MyRadialSlider->GetCustomDefaultValue()
185 Возвращает Value
```

<a id="sym-1162288"></a>

## URadialSlider::GetNormalizedSliderHandlePosition

Source/Runtime/AdvancedWidgets/Private/Components/RadialSlider.cpp, строка 188 · function

```
float URadialSlider::GetNormalizedSliderHandlePosition() const
```

AST · строки 188–196

```
190 Если (MyRadialSlider.IsValid())
192   Возвращает MyRadialSlider->GetNormalizedSliderHandlePosition()
195 Возвращает 0.0f
```

<a id="sym-1162289"></a>

## URadialSlider::SetValue

Source/Runtime/AdvancedWidgets/Private/Components/RadialSlider.cpp, строка 198 · function

```
void URadialSlider::SetValue(float InValue)
```

AST · строки 198–205

```
200 Записывает в Value значение InValue
201 Если (MyRadialSlider.IsValid() )
203   Вызывает MyRadialSlider->SetValue(InValue)
```

<a id="sym-1162290"></a>

## URadialSlider::SetCustomDefaultValue

Source/Runtime/AdvancedWidgets/Private/Components/RadialSlider.cpp, строка 207 · function

```
void URadialSlider::SetCustomDefaultValue(float InValue)
```

AST · строки 207–214

```
209 Записывает в CustomDefaultValue значение InValue
210 Если (MyRadialSlider.IsValid())
212   Вызывает MyRadialSlider->SetCustomDefaultValue(InValue)
```

<a id="sym-1162291"></a>

## URadialSlider::SetSliderRange

Source/Runtime/AdvancedWidgets/Private/Components/RadialSlider.cpp, строка 216 · function

```
void URadialSlider::SetSliderRange(const FRuntimeFloatCurve & InSliderRange)
```

AST · строки 216–223

```
218 Записывает в SliderRange значение InSliderRange
219 Если (MyRadialSlider.IsValid())
221   Вызывает MyRadialSlider->SetSliderRange(InSliderRange)
```

<a id="sym-1162292"></a>

## URadialSlider::SetSliderHandleStartAngle

Source/Runtime/AdvancedWidgets/Private/Components/RadialSlider.cpp, строка 225 · function

```
void URadialSlider::SetSliderHandleStartAngle(float InValue)
```

AST · строки 225–232

```
227 Записывает в SliderHandleStartAngle значение InValue
228 Если (MyRadialSlider.IsValid())
230   Вызывает MyRadialSlider->SetSliderHandleStartAngleAndSliderHandleEndAngle(SliderHandleStartAngle, SliderHandleEndAngle)
```

<a id="sym-1162293"></a>

## URadialSlider::SetSliderHandleEndAngle

Source/Runtime/AdvancedWidgets/Private/Components/RadialSlider.cpp, строка 234 · function

```
void URadialSlider::SetSliderHandleEndAngle(float InValue)
```

AST · строки 234–241

```
236 Записывает в SliderHandleEndAngle значение InValue
237 Если (MyRadialSlider.IsValid())
239   Вызывает MyRadialSlider->SetSliderHandleStartAngleAndSliderHandleEndAngle(SliderHandleStartAngle, SliderHandleEndAngle)
```

<a id="sym-1162294"></a>

## URadialSlider::SetAngularOffset

Source/Runtime/AdvancedWidgets/Private/Components/RadialSlider.cpp, строка 243 · function

```
void URadialSlider::SetAngularOffset(float InValue)
```

AST · строки 243–250

```
245 Записывает в AngularOffset значение InValue
246 Если (MyRadialSlider.IsValid())
248   Вызывает MyRadialSlider->SetAngularOffset(AngularOffset)
```

<a id="sym-1162295"></a>

## URadialSlider::SetHandStartEndRatio

Source/Runtime/AdvancedWidgets/Private/Components/RadialSlider.cpp, строка 252 · function

```
void URadialSlider::SetHandStartEndRatio(FVector2D InValue)
```

AST · строки 252–260

```
255 Записывает в HandStartEndRatio значение InValue
256 Если (MyRadialSlider.IsValid())
258   Вызывает MyRadialSlider->SetHandStartEndRatio(HandStartEndRatio)
```

<a id="sym-1162296"></a>

## URadialSlider::SetValueTags

Source/Runtime/AdvancedWidgets/Private/Components/RadialSlider.cpp, строка 262 · function

```
void URadialSlider::SetValueTags(const TArray<float> & InValueTags)
```

AST · строки 262–269

```
264 Записывает в ValueTags значение InValueTags
265 Если (MyRadialSlider.IsValid())
267   Вызывает MyRadialSlider->SetValueTags(ValueTags)
```

<a id="sym-1162297"></a>

## URadialSlider::SetLocked

Source/Runtime/AdvancedWidgets/Private/Components/RadialSlider.cpp, строка 271 · function

```
void URadialSlider::SetLocked(bool InLocked)
```

AST · строки 271–278

```
273 Записывает в Locked значение InLocked
274 Если (MyRadialSlider.IsValid() )
276   Вызывает MyRadialSlider->SetLocked(InLocked)
```

<a id="sym-1162298"></a>

## URadialSlider::SetStepSize

Source/Runtime/AdvancedWidgets/Private/Components/RadialSlider.cpp, строка 280 · function

```
void URadialSlider::SetStepSize(float InValue)
```

AST · строки 280–287

```
282 Записывает в StepSize значение InValue
283 Если (MyRadialSlider.IsValid())
285   Вызывает MyRadialSlider->SetStepSize(InValue)
```

<a id="sym-1162299"></a>

## URadialSlider::SetCenterBackgroundColor

Source/Runtime/AdvancedWidgets/Private/Components/RadialSlider.cpp, строка 289 · function

```
void URadialSlider::SetCenterBackgroundColor(FLinearColor InValue)
```

AST · строки 289–296

```
291 Записывает в CenterBackgroundColor значение InValue
292 Если (MyRadialSlider.IsValid())
294   Вызывает MyRadialSlider->SetCenterBackgroundColor(InValue)
```

<a id="sym-1162300"></a>

## URadialSlider::SetSliderBarColor

Source/Runtime/AdvancedWidgets/Private/Components/RadialSlider.cpp, строка 298 · function

```
void URadialSlider::SetSliderBarColor(FLinearColor InValue)
```

AST · строки 298–305

```
300 Записывает в SliderBarColor значение InValue
301 Если (MyRadialSlider.IsValid())
303   Вызывает MyRadialSlider->SetSliderBarColor(InValue)
```

<a id="sym-1162301"></a>

## URadialSlider::SetSliderProgressColor

Source/Runtime/AdvancedWidgets/Private/Components/RadialSlider.cpp, строка 307 · function

```
void URadialSlider::SetSliderProgressColor(FLinearColor InValue)
```

AST · строки 307–314

```
309 Записывает в SliderProgressColor значение InValue
310 Если (MyRadialSlider.IsValid())
312   Вызывает MyRadialSlider->SetSliderProgressColor(InValue)
```

<a id="sym-1162302"></a>

## URadialSlider::SetSliderHandleColor

Source/Runtime/AdvancedWidgets/Private/Components/RadialSlider.cpp, строка 316 · function

```
void URadialSlider::SetSliderHandleColor(FLinearColor InValue)
```

AST · строки 316–323

```
318 Записывает в SliderHandleColor значение InValue
319 Если (MyRadialSlider.IsValid())
321   Вызывает MyRadialSlider->SetSliderHandleColor(InValue)
```

<a id="sym-1162303"></a>

## URadialSlider::SetUseVerticalDrag

Source/Runtime/AdvancedWidgets/Private/Components/RadialSlider.cpp, строка 325 · function

```
void URadialSlider::SetUseVerticalDrag(bool InUseVerticalDrag)
```

AST · строки 325–332

```
327 Записывает в UseVerticalDrag значение InUseVerticalDrag
328 Если (MyRadialSlider.IsValid())
330   Вызывает MyRadialSlider->SetUseVerticalDrag(InUseVerticalDrag)
```

<a id="sym-1162304"></a>

## URadialSlider::SetShowSliderHandle

Source/Runtime/AdvancedWidgets/Private/Components/RadialSlider.cpp, строка 334 · function

```
void URadialSlider::SetShowSliderHandle(bool InShowSliderHandle)
```

AST · строки 334–341

```
336 Записывает в ShowSliderHandle значение InShowSliderHandle
337 Если (MyRadialSlider.IsValid())
339   Вызывает MyRadialSlider->SetShowSliderHandle(InShowSliderHandle)
```

<a id="sym-1162305"></a>

## URadialSlider::SetShowSliderHand

Source/Runtime/AdvancedWidgets/Private/Components/RadialSlider.cpp, строка 343 · function

```
void URadialSlider::SetShowSliderHand(bool InShowSliderHand)
```

AST · строки 343–350

```
345 Записывает в ShowSliderHand значение InShowSliderHand
346 Если (MyRadialSlider.IsValid())
348   Вызывает MyRadialSlider->SetShowSliderHand(InShowSliderHand)
```

<a id="sym-1162306"></a>

## URadialSlider::GetAccessibleWidget

Source/Runtime/AdvancedWidgets/Private/Components/RadialSlider.cpp, строка 353 · function

```
TSharedPtr<SWidget> URadialSlider::GetAccessibleWidget() const
```

AST · строки 353–356

```
355 Возвращает MyRadialSlider
```

<a id="sym-1162307"></a>

## URadialSlider::GetPaletteCategory

Source/Runtime/AdvancedWidgets/Private/Components/RadialSlider.cpp, строка 361 · function

```
const FText URadialSlider::GetPaletteCategory()
```

Возвращает результат LOCTEXT с аргументами "Common", "Common". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 361–364

```
363 Возвращает LOCTEXT("Common", "Common")
```

<a id="sym-1162308"></a>

## UE::PropertyViewer::Private::GetColor

Source/Runtime/AdvancedWidgets/Private/Framework/PropertyViewer/FieldIconFinder.cpp, строка 21 · function

```
FSlateColor UE::PropertyViewer::Private::GetColor(const FFieldColorSettings & Settings,const FProperty * Property)
```

AST · строки 21–83

```
23 Если (CastField<const FClassProperty>(Property))
25   Возвращает Settings.ClassTypeColor
27 Если (CastField<const FObjectPropertyBase>(Property))
29   Возвращает Settings.ObjectTypeColor
31 Если (CastField<const FInterfaceProperty>(Property))
33   Возвращает Settings.InterfaceTypeColor
35 Если (const FNumericProperty* NumericProperty = CastField<const FNumericProperty>(Property))
37   Если (NumericProperty->IsEnum())
39     Возвращает Settings.EnumTypeColor
41   Если (NumericProperty->IsFloatingPoint())
43     Возвращает Settings.FloatTypeColor
45   Если (NumericProperty->IsInteger())
47     Возвращает Settings.IntTypeColor
50 Если (CastField<const FBoolProperty>(Property))
52   Возвращает Settings.BooleanTypeColor
54 Если (CastField<const FEnumProperty>(Property))
56   Возвращает Settings.EnumTypeColor
58 Если (CastField<const FStrProperty>(Property))
60   Возвращает Settings.StringTypeColor
62 Если (CastField<const FTextProperty>(Property))
64   Возвращает Settings.StringTypeColor
66 Если (CastField<const FNameProperty>(Property))
68   Возвращает Settings.TextTypeColor
70 Если (CastField<const FMulticastDelegateProperty>(Property) || CastField<const FDelegateProperty>(Property))
72   Возвращает Settings.DelegateTypeColor
74 Если (const FStructProperty* StructProperty = CastField<const FStructProperty>(Property))
76   Если (const FLinearColor* FoundColor = Settings.StructColors.Find(StructProperty->Struct->GetStructPathName().ToString()))
78     Возвращает *FoundColor
80   Возвращает Settings.DefaultStructTypeColor
82 Возвращает Settings.DefaultTypeColor
```

<a id="sym-1162309"></a>

## UE::PropertyViewer::FFieldIconFinder::GetIcon

Source/Runtime/AdvancedWidgets/Private/Framework/PropertyViewer/FieldIconFinder.cpp, строка 88 · function

```
const FSlateBrush * UE::PropertyViewer::FFieldIconFinder::GetIcon(const UObject * Object)
```

AST · строки 88–103

```
90 Если (const UFunction* Function = Cast<const UFunction>(Object))
92   Объявляет — FFieldIconArray FunctionResult = GetFunctionIcon(Function);
93   Если (FunctionResult.Num() > 0)
95     Возвращает FunctionResult[0].Icon
98 Если (const UClass* Class = Cast<const UClass>(Object))
100   Возвращает FSlateIconFinder::FindIconBrushForClass(Class)
102 Возвращает FSlateIconFinder::FindIconBrushForClass(Object->GetClass())
```

<a id="sym-1162310"></a>

## UE::PropertyViewer::FFieldIconFinder::GetFunctionIcon

Source/Runtime/AdvancedWidgets/Private/Framework/PropertyViewer/FieldIconFinder.cpp, строка 106 · function

```
FFieldIconFinder::FFieldIconArray UE::PropertyViewer::FFieldIconFinder::GetFunctionIcon(const UFunction * Function)
```

AST · строки 106–109

```
108 Возвращает GetFunctionIcon(Function, ::UE::AdvancedWidgets::FAdvancedWidgetsStyle::GetColorSettings())
```

<a id="sym-1162311"></a>

## UE::PropertyViewer::FFieldIconFinder::GetFunctionIcon

Source/Runtime/AdvancedWidgets/Private/Framework/PropertyViewer/FieldIconFinder.cpp, строка 112 · function

```
FFieldIconFinder::FFieldIconArray UE::PropertyViewer::FFieldIconFinder::GetFunctionIcon(const UFunction * Function,const FFieldColorSettings & Settings)
```

AST · строки 112–141

```
114 Вызывает check(Function)
116 Объявляет — FFieldIcon Icon;
117 Если (UFunction* OverrideFunc = Function->GetSuperFunction())
119   Объявляет — const bool bIsPureFunction = OverrideFunc && OverrideFunc->HasAnyFunctionFlags(FUNC_BlueprintPure);
120   Записывает в Icon.Icon значение FAppStyle::GetBrush(bIsPureFunction ? TEXT("GraphEditor.OverridePureFunction_16x") : TEXT("GraphEditor.OverrideFunction_16x"))
122 Иначе
124   Объявляет — const bool bIsPureFunction = Function->HasAnyFunctionFlags(FUNC_BlueprintPure);
125   Записывает в Icon.Icon значение FAppStyle::GetBrush(bIsPureFunction ? TEXT("GraphEditor.PureFunction_16x") : TEXT("GraphEditor.Function_16x"))
128 Записывает в Icon.Color значение FLinearColor::White
129 Если (FProperty* ReturnProperty = Function->GetReturnProperty())
131   Объявляет — FFieldIconArray ReturnValueResult = GetPropertyIcon(ReturnProperty, Settings);
132   Если (ReturnValueResult.Num() > 0)
134     Записывает в Icon.Color значение ReturnValueResult[0].Color
138 Объявляет — FFieldIconArray Result;
139 Вызывает Result.Add(Icon)
140 Возвращает Result
```

<a id="sym-1162312"></a>

## UE::PropertyViewer::FFieldIconFinder::GetPropertyIcon

Source/Runtime/AdvancedWidgets/Private/Framework/PropertyViewer/FieldIconFinder.cpp, строка 144 · function

```
FFieldIconFinder::FFieldIconArray UE::PropertyViewer::FFieldIconFinder::GetPropertyIcon(const FProperty * Property)
```

AST · строки 144–147

```
146 Возвращает GetPropertyIcon(Property, ::UE::AdvancedWidgets::FAdvancedWidgetsStyle::GetColorSettings())
```

<a id="sym-1162313"></a>

## UE::PropertyViewer::FFieldIconFinder::GetPropertyIcon

Source/Runtime/AdvancedWidgets/Private/Framework/PropertyViewer/FieldIconFinder.cpp, строка 150 · function

```
FFieldIconFinder::FFieldIconArray UE::PropertyViewer::FFieldIconFinder::GetPropertyIcon(const FProperty * Property,const FFieldColorSettings & Settings)
```

AST · строки 150–197

```
152 Вызывает check(Property)
154 Объявляет — FFieldIconArray Result;
156 Если (const FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Property))
158   Объявляет — FFieldIcon Icon;
159   Записывает в Icon.Icon значение FAppStyle::GetBrush(TEXT("Kismet.VariableList.ArrayTypeIcon"))
160   Записывает в Icon.Color значение Private::GetColor(Settings, ArrayProperty->Inner)
161   Вызывает Result.Add(Icon)
163 Иначе
163   Если (const FMapProperty* MapProperty = CastField<FMapProperty>(Property))
165     Объявляет — FFieldIcon Icon;
166     Записывает в Icon.Icon значение FAppStyle::GetBrush(TEXT("Kismet.VariableList.MapKeyTypeIcon"))
167     Записывает в Icon.Color значение Private::GetColor(Settings, MapProperty->GetKeyProperty())
168     Вызывает Result.Add(Icon)
169     Записывает в Icon.Icon значение FAppStyle::GetBrush(TEXT("Kismet.VariableList.MapValueTypeIcon"))
170     Записывает в Icon.Color значение Private::GetColor(Settings, MapProperty->GetValueProperty())
171     Вызывает Result.Add(Icon)
173   Иначе
173     Если (const FSetProperty* SetProperty = CastField<FSetProperty>(Property))
175       Объявляет — FFieldIcon Icon;
176       Записывает в Icon.Icon значение FAppStyle::GetBrush(TEXT("Kismet.VariableList.SetTypeIcon"))
177       Записывает в Icon.Color значение Private::GetColor(Settings, SetProperty->ElementProp)
178       Вызывает Result.Add(Icon)
180     Иначе
180       Если (const FObjectPropertyBase* ObjectProperty = CastField<FObjectPropertyBase>(Property))
182         Объявляет — FFieldIcon Icon;
183         Записывает в Icon.Icon значение FSlateIconFinder::FindIconBrushForClass(ObjectProperty->PropertyClass)
184         Записывает в Icon.Color значение Private::GetColor(Settings, Property)
185         Вызывает Result.Add(Icon)
187       Иначе
189         Объявляет — FFieldIcon Icon;
190         Записывает в Icon.Icon значение FAppStyle::GetBrush(TEXT("Kismet.VariableList.TypeIcon"))
191         Записывает в Icon.Color значение Private::GetColor(Settings, Property)
192         Вызывает Result.Add(Icon)
196 Возвращает Result
```

<a id="sym-1162314"></a>

## UE::PropertyViewer::FFieldIterator_BlueprintVisible::GetFields

Source/Runtime/AdvancedWidgets/Private/Framework/PropertyViewer/IFieldIterator.cpp, строка 14 · function

```
TArray<FFieldVariant> UE::PropertyViewer::FFieldIterator_BlueprintVisible::GetFields(const UStruct * Struct,const FName FieldName,const UStruct * ContainerStruct) const
```

AST · строки 14–35

```
16 Объявляет — TArray<FFieldVariant> Result;
17 Цикл — for (TFieldIterator<FProperty> PropertyIt(Struct, EFieldIteratorFlags::IncludeSuper); PropertyIt; ++PropertyIt)
19   Объявляет — FProperty* Property = *PropertyIt;
20   Если (Property->HasAnyPropertyFlags(CPF_BlueprintVisible | CPF_BlueprintAssignable | CPF_Parm) && !Property->HasAnyPropertyFlags(CPF_Deprecated | CPF_EditorOnly))
23     Вызывает Result.Add(FFieldVariant(Property))
26 Цикл — for (TFieldIterator<UFunction> FunctionItt(Struct, EFieldIteratorFlags::IncludeSuper); FunctionItt; ++FunctionItt)
28   Объявляет — UFunction* Function = *FunctionItt;
29   Если (Function->HasAnyFunctionFlags(FUNC_BlueprintCallable))
31     Вызывает Result.Add(FFieldVariant(Function))
34 Возвращает Result
```

<a id="sym-1162315"></a>

## UE::PropertyViewer::FPropertyPath::FPropertyPath

Source/Runtime/AdvancedWidgets/Private/Framework/PropertyViewer/PropertyPath.cpp, строка 9 · function

```
UE::PropertyViewer::FPropertyPath::FPropertyPath(UObject * Object,const FProperty * Property)
```

AST · строки 9–13

```
10 Инициализирует — : TopLevelContainer_Object(Object)
12 Вызывает Properties.Add(Property)
```

<a id="sym-1162316"></a>

## UE::PropertyViewer::FPropertyPath::FPropertyPath

Source/Runtime/AdvancedWidgets/Private/Framework/PropertyViewer/PropertyPath.cpp, строка 16 · function

```
UE::PropertyViewer::FPropertyPath::FPropertyPath(UObject * Object,FPropertyArray InProperties)
```

AST · строки 16–19

```
17 Инициализирует — : TopLevelContainer_Object(Object) , Properties(MoveTemp(InProperties))
19 Пустое тело функции.
```

<a id="sym-1162317"></a>

## UE::PropertyViewer::FPropertyPath::FPropertyPath

Source/Runtime/AdvancedWidgets/Private/Framework/PropertyViewer/PropertyPath.cpp, строка 22 · function

```
UE::PropertyViewer::FPropertyPath::FPropertyPath(const UScriptStruct * ScriptStruct,void * Data,const FProperty * Property)
```

AST · строки 22–27

```
23 Инициализирует — : TopLevelContainer_ScriptStruct(ScriptStruct) , TopLevelContainer_ScriptStructData(Data)
26 Вызывает Properties.Add(Property)
```

<a id="sym-1162318"></a>

## UE::PropertyViewer::FPropertyPath::FPropertyPath

Source/Runtime/AdvancedWidgets/Private/Framework/PropertyViewer/PropertyPath.cpp, строка 30 · function

```
UE::PropertyViewer::FPropertyPath::FPropertyPath(const UScriptStruct * ScriptStruct,void * Data,FPropertyArray InProperties)
```

AST · строки 30–34

```
31 Инициализирует — : TopLevelContainer_ScriptStruct(ScriptStruct) , TopLevelContainer_ScriptStructData(Data) , Properties(MoveTemp(InProperties))
34 Пустое тело функции.
```

<a id="sym-1162319"></a>

## UE::PropertyViewer::FPropertyPath::GetContainerPtr

Source/Runtime/AdvancedWidgets/Private/Framework/PropertyViewer/PropertyPath.cpp, строка 37 · function

```
void * UE::PropertyViewer::FPropertyPath::GetContainerPtr()
```

AST · строки 37–82

```
39 Объявляет — void* Current = nullptr;
40 Если (UObject* ObjectInstance = TopLevelContainer_Object.Get())
42   Объявляет — bool bInvalidClass = ObjectInstance->GetClass()->HasAnyClassFlags(EClassFlags::CLASS_NewerVersionExists);
43   Если (!bInvalidClass)
45     Записывает в Current значение reinterpret_cast<void*>(ObjectInstance)
48 Иначе
48   Если (const UScriptStruct* StructInstance = TopLevelContainer_ScriptStruct.Get())
50     Объявляет — bool bInvalidClass = (StructInstance->StructFlags & (EStructFlags::STRUCT_Trashed)) != 0;
51     Если (!bInvalidClass)
53       Записывает в Current значение TopLevelContainer_ScriptStructData
57 Цикл — for (int32 Index = 0; Index < Properties.Num() - 1; ++Index)
59   Если (Current == nullptr)
61     Возвращает nullptr
64   Объявляет — const FProperty* CurrentProperty = Properties[Index];
65   Если (CurrentProperty == nullptr)
67     Возвращает nullptr
70   Если (const FObjectPropertyBase* ObjectProperty = CastField<const FObjectPropertyBase>(CurrentProperty))
72     Записывает в Current значение reinterpret_cast<void*>(ObjectProperty->GetObjectPropertyValue_InContainer(Current))
74   Иначе
77     Записывает в Current значение CurrentProperty->ContainerPtrToValuePtr<void>(Current)
81 Возвращает Current
```

<a id="sym-1162320"></a>

## UE::PropertyViewer::FPropertyPath::GetContainerPtr

Source/Runtime/AdvancedWidgets/Private/Framework/PropertyViewer/PropertyPath.cpp, строка 85 · function

```
const void * UE::PropertyViewer::FPropertyPath::GetContainerPtr() const
```

AST · строки 85–88

```
87 Возвращает const_cast<FPropertyPath*>(this)->GetContainerPtr()
```

<a id="sym-1162321"></a>

## UE::PropertyViewer::Private::GenerateNumericEditor

Source/Runtime/AdvancedWidgets/Private/Framework/PropertyViewer/PropertyValueFactory.cpp, строка 31 · function

```
TSharedPtr<SWidget> UE::PropertyViewer::Private::GenerateNumericEditor(FPropertyValueFactory::FGenerateArgs Args)
```

AST · строки 31–41

```
33 Если (const FProperty* Property = Args.Path.GetLastProperty())
35   Если (CastFieldChecked<const FNumericProperty>(Property)->IsEnum())
37     Возвращает SEnumPropertyValue::CreateInstance(Args)
40 Возвращает SNumericPropertyValue::CreateInstance(Args)
```

<a id="sym-1162322"></a>

## UE::PropertyViewer::FPropertyValueFactory::FPropertyValueFactory

Source/Runtime/AdvancedWidgets/Private/Framework/PropertyViewer/PropertyValueFactory.cpp, строка 63 · function

```
UE::PropertyViewer::FPropertyValueFactory::FPropertyValueFactory()
```

AST · строки 63–73

```
65 Записывает в Impl значение MakePimpl<Private::FPropertyValueFactoryImpl>()
66 Вызывает Register(FNumericProperty::StaticClass(), FPropertyValueFactory::FOnGenerate::CreateStatic(Private::GenerateNumericEditor))
67 Вызывает Register(FBoolProperty::StaticClass(), FPropertyValueFactory::FOnGenerate::CreateStatic(SBoolPropertyValue::CreateInstance))
68 Вызывает Register(FEnumProperty::StaticClass(), FPropertyValueFactory::FOnGenerate::CreateStatic(SEnumPropertyValue::CreateInstance))
69 Вызывает Register(FStrProperty::StaticClass(), FPropertyValueFactory::FOnGenerate::CreateStatic(SStringPropertyValue::CreateInstance))
70 Вызывает Register(FTextProperty::StaticClass(), FPropertyValueFactory::FOnGenerate::CreateStatic(SStringPropertyValue::CreateInstance))
71 Вызывает Register(FNameProperty::StaticClass(), FPropertyValueFactory::FOnGenerate::CreateStatic(SStringPropertyValue::CreateInstance))
72 Вызывает Register(UObject::StaticClass(), FPropertyValueFactory::FOnGenerate::CreateStatic(SObjectPropertyValue::CreateInstance))
```

<a id="sym-1162323"></a>

## UE::PropertyViewer::GetReturnProperty

Source/Runtime/AdvancedWidgets/Private/Framework/PropertyViewer/PropertyValueFactory.cpp, строка 75 · function

```
FProperty * UE::PropertyViewer::GetReturnProperty(UFunction * InFunction)
```

AST · строки 75–94

```
77 Если (FProperty* ReturnProperty = InFunction->GetReturnProperty())
79   Возвращает ReturnProperty
82 Если (InFunction->HasAllFunctionFlags(FUNC_HasOutParms))
84   Цикл — for (TFieldIterator<FProperty> It(InFunction); It && (It->PropertyFlags & CPF_Parm); ++It)
86     Если (It->HasAllPropertyFlags(CPF_OutParm) && !It->HasAnyPropertyFlags(CPF_Deprecated | CPF_EditorOnly | CPF_ConstParm | CPF_ReferenceParm))
88       Возвращает *It
93 Возвращает nullptr
```

<a id="sym-1162324"></a>

## UE::PropertyViewer::GetUObjectFromContainer

Source/Runtime/AdvancedWidgets/Private/Framework/PropertyViewer/PropertyValueFactory.cpp, строка 96 · function

```
UObject * UE::PropertyViewer::GetUObjectFromContainer(void * Container)
```

AST · строки 96–106

```
98 Объявляет — UObject* Object = static_cast<UObject*>(Container);
100 Если (IsValid(Object))
102   Возвращает Object
105 Возвращает nullptr
```

<a id="sym-1162325"></a>

## UE::PropertyViewer::GetDebugPropertyDisplayText

Source/Runtime/AdvancedWidgets/Private/Framework/PropertyViewer/PropertyValueFactory.cpp, строка 108 · function

```
FText UE::PropertyViewer::GetDebugPropertyDisplayText(const FProperty * InProperty,void * DataPtr)
```

AST · строки 108–159

```
110 Если (!InProperty)
112   Возвращает FText::GetEmpty()
115 Если (const FObjectPropertyBase* ObjectProperty = CastField<const FObjectPropertyBase>(InProperty))
117   Объявляет — UObject* Value = nullptr;
118   Вызывает ObjectProperty->GetValue_InContainer(DataPtr, &Value)
120   Если (Value)
122     Возвращает FText::FromString(Value->GetPathName())
125   Возвращает LOCTEXT("Nullptr", "None")
127 Иначе
127   Если (const FNameProperty* NameProperty = CastField<const FNameProperty>(InProperty))
129     Объявляет — FName Value = NAME_None;
130     Вызывает NameProperty->GetValue_InContainer(DataPtr, &Value)
132     Возвращает FText::FromName(Value)
134   Иначе
134     Если (const FStrProperty* StringProperty = CastField<const FStrProperty>(InProperty))
136       Объявляет — FString Value = TEXT("");
137       Вызывает StringProperty->GetValue_InContainer(DataPtr, &Value)
139       Возвращает FText::Format( LOCTEXT("QuotedString", "\"{0}\""), FText::FromString(Value) )
144     Иначе
144       Если (const FTextProperty* TextProperty = CastField<const FTextProperty>(InProperty))
146         Объявляет — FText Value = FText::GetEmpty();
147         Вызывает TextProperty->GetValue_InContainer(DataPtr, &Value)
149         Возвращает FText::Format( LOCTEXT("QuotedString", "\"{0}\""), Value )
155 Объявляет — FString Value;
156 Вызывает InProperty->ExportTextItem_InContainer(Value, DataPtr, DataPtr, nullptr, PPF_None, nullptr)
158 Возвращает FText::FromString(Value)
```

<a id="sym-1162326"></a>

## UE::PropertyViewer::HandleCallFunctionPressed

Source/Runtime/AdvancedWidgets/Private/Framework/PropertyViewer/PropertyValueFactory.cpp, строка 161 · function

```
FReply UE::PropertyViewer::HandleCallFunctionPressed(TWeakObjectPtr<UClass> ClassWeak,TWeakObjectPtr<UObject> ContainerWeak,TWeakObjectPtr<UFunction> FunctionWeak)
```

AST · строки 161–215

```
163 Объявляет — UClass* Class = ClassWeak.Get();
165 Если (!Class)
167   Возвращает FReply::Handled()
170 Объявляет — UObject* Container = ContainerWeak.Get();
172 Если (!Container)
174   Возвращает FReply::Handled()
177 Объявляет — UFunction* Function = FunctionWeak.Get();
179 Если (!Function)
181   Возвращает FReply::Handled()
184 Если (FProperty* ReturnProperty = GetReturnProperty(Function))
186   Объявляет — void* DataPtr = FMemory_Alloca_Aligned(Function->ParmsSize, Function->MinAlignment);
187   Объявляет — void* ReturnPropertyPtr = (uint8*)DataPtr + ReturnProperty->GetOffset_ForUFunction();
189   Вызывает ReturnProperty->InitializeValue(ReturnPropertyPtr)
191   Вызывает Container->ProcessEvent(Function, DataPtr)
193   Объявляет — const FText DisplayValue = GetDebugPropertyDisplayText(ReturnProperty, DataPtr);
195   Вызывает ReturnProperty->DestroyValue(ReturnPropertyPtr)
197   Ветка препроцессора — #if WITH_EDITOR
198     Вызывает FMessageDialog::Open( EAppMsgType::Ok, FText::Format( LOCTEXT("ReturnValueFormat", "{0} :: {1}\n\n{2}"), Class->GetDisplayNameText(), Function->GetDisplayNameText(), DisplayValue ) )
209 Иначе
211   Вызывает Container->ProcessEvent(Function, nullptr)
214 Возвращает FReply::Handled()
```

<a id="sym-1162327"></a>

## UE::PropertyViewer::FPropertyValueFactory::Generate

Source/Runtime/AdvancedWidgets/Private/Framework/PropertyViewer/PropertyValueFactory.cpp, строка 217 · function

```
TSharedPtr<SWidget> UE::PropertyViewer::FPropertyValueFactory::Generate(FGenerateArgs Args) const
```

AST · строки 217–328

```
219 Если (UFunction* BaseFunction = Args.Field ? Cast<UFunction>(Args.Field->ToUObject()) : nullptr)
222   Если (void* ContainerPtr = Args.Path.GetContainerPtr())
224     Если (UObject* Container = GetUObjectFromContainer(ContainerPtr))
226       Объявляет — UClass* ContainerClass = Container->GetClass();
228       Если (const FProperty* LastProperty = Args.Path.GetLastProperty())
230         Объявляет — UClass* PropertyOwnerClass = LastProperty->GetOwnerClass();
232         Если (ContainerClass != PropertyOwnerClass && !ContainerClass->IsChildOf(PropertyOwnerClass))
234           Возвращает SNew(STextBlock) .Text(LOCTEXT("InvalidClass", "Invalid Class")) .IsEnabled(false)
239         Если (const FObjectPropertyBase* ObjectProperty = CastField<const FObjectPropertyBase>(LastProperty))
241           Объявляет — UObject* NewContainer = nullptr;
242           Вызывает ObjectProperty->GetValue_InContainer(Container, &NewContainer)
243           Записывает в Container значение NewContainer
245         Иначе
247           Возвращает SNew(STextBlock) .Text(LOCTEXT("InvalidProperty", "Invalid Property")) .IsEnabled(false)
252         Если (!IsValid(Container))
254           Возвращает SNew(STextBlock) .Text(LOCTEXT("NoParentObject", "No Parent Object")) .IsEnabled(false)
261       Если (UFunction* Function = Container->FindFunction(BaseFunction->GetFName()))
263         Объявляет — FProperty* ReturnProperty = GetReturnProperty(Function);
265         Если ((Function->NumParms == 0 && !ReturnProperty) || (Function->NumParms == 1 && ReturnProperty))
267           Возвращает SNew(SButton) .Text(LOCTEXT("CallFunction", "Call Function")) .OnClicked_Static(&HandleCallFunctionPressed, TWeakObjectPtr<UClass>(ContainerClass), TWeakObjectPtr(Container), TWeakObjectPtr<UFunction>(Function))
275   Возвращает SNullWidget::NullWidget
278 Если (const FProperty* LastProperty = Args.Path.GetLastProperty())
280   Объявляет — const bool bIsVisible = LastProperty->HasAllPropertyFlags(CPF_BlueprintVisible);
281   Если (bIsVisible && LastProperty->ArrayDim == 1)
283     Если (LastProperty->HasAnyPropertyFlags(CPF_BlueprintReadOnly))
285       Записывает в Args.bCanEditValue значение false
288     Если (const FObjectPropertyBase* ObjectProperty = CastField<const FObjectPropertyBase>(LastProperty))
291       Цикл — for (const UClass* Class = ObjectProperty->PropertyClass; !!Class; Class = Class->GetSuperClass())
293         Если (Private::FPropertyViewerMapItem* FoundOnGenerate = Impl->RegisteredFieldEditor.Find(Class->GetStructPathName()))
295           Вызывает check(FoundOnGenerate->OnGenerate.IsBound())
296           Возвращает FoundOnGenerate->OnGenerate.Execute(Args)
300     Иначе
300       Если (const FStructProperty* StructProperty = CastField<const FStructProperty>(LastProperty))
302         Если (Private::FPropertyViewerMapItem* FoundOnGenerate = Impl->RegisteredFieldEditor.Find(StructProperty->Struct->GetStructPathName()))
304           Вызывает check(FoundOnGenerate->OnGenerate.IsBound())
305           Возвращает FoundOnGenerate->OnGenerate.Execute(Args)
308       Иначе
310         Если (Private::FPropertyViewerMapItem* FoundOnGenerate = Impl->RegisteredFieldClassEditor.Find(LastProperty->GetClass()))
312           Вызывает check(FoundOnGenerate->OnGenerate.IsBound())
313           Возвращает FoundOnGenerate->OnGenerate.Execute(Args)
315         Перебор — for (auto& ClassEditor : Impl->RegisteredFieldClassEditor)
317           Если (LastProperty->GetClass()->IsChildOf(ClassEditor.Key))
319             Вызывает check(ClassEditor.Value.OnGenerate.IsBound())
320             Возвращает ClassEditor.Value.OnGenerate.Execute(Args)
327 Возвращает TSharedPtr<SWidget>()
```

<a id="sym-1162328"></a>

## UE::PropertyViewer::FPropertyValueFactory::GenerateDefault

Source/Runtime/AdvancedWidgets/Private/Framework/PropertyViewer/PropertyValueFactory.cpp, строка 331 · function

```
TSharedPtr<SWidget> UE::PropertyViewer::FPropertyValueFactory::GenerateDefault(FGenerateArgs Args) const
```

AST · строки 331–347

```
333 Если (const FProperty* LastProperty = Args.Path.GetLastProperty())
335   Объявляет — const bool bIsVisible = LastProperty->HasAllPropertyFlags(CPF_BlueprintVisible);
336   Если (bIsVisible)
338     Если (LastProperty->HasAnyPropertyFlags(CPF_BlueprintReadOnly))
340       Записывает в Args.bCanEditValue значение false
343     Возвращает SDefaultPropertyValue::CreateInstance(Args)
346 Возвращает TSharedPtr<SWidget>()
```

<a id="sym-1162329"></a>

## UE::PropertyViewer::FPropertyValueFactory::HasCustomPropertyValue

Source/Runtime/AdvancedWidgets/Private/Framework/PropertyViewer/PropertyValueFactory.cpp, строка 350 · function

```
bool UE::PropertyViewer::FPropertyValueFactory::HasCustomPropertyValue(const FFieldClass * FieldClass) const
```

AST · строки 350–354

```
352 Вызывает check(FieldClass)
353 Возвращает Impl->RegisteredFieldClassEditor.Find(FieldClass) != nullptr
```

<a id="sym-1162330"></a>

## UE::PropertyViewer::FPropertyValueFactory::HasCustomPropertyValue

Source/Runtime/AdvancedWidgets/Private/Framework/PropertyViewer/PropertyValueFactory.cpp, строка 357 · function

```
bool UE::PropertyViewer::FPropertyValueFactory::HasCustomPropertyValue(const UStruct * Struct) const
```

AST · строки 357–376

```
359 Вызывает check(Struct)
362 Если (const UClass* Class = Cast<UClass>(Struct))
364   Цикл — for (const UClass* Check = Class; !!Check; Check = Check->GetSuperClass())
366     Если (Impl->RegisteredFieldEditor.Find(Check->GetStructPathName()) != nullptr)
368       Возвращает true
372   Возвращает false
375 Возвращает Impl->RegisteredFieldEditor.Find(Struct->GetStructPathName()) != nullptr
```

<a id="sym-1162331"></a>

## UE::PropertyViewer::FPropertyValueFactory::Register

Source/Runtime/AdvancedWidgets/Private/Framework/PropertyViewer/PropertyValueFactory.cpp, строка 379 · function

```
FPropertyValueFactory::FHandle UE::PropertyViewer::FPropertyValueFactory::Register(const FFieldClass * FieldClass,FOnGenerate OnGenerateFieldEditor)
```

AST · строки 379–394

```
381 Если (!FieldClass || !OnGenerateFieldEditor.IsBound())
383   Возвращает FHandle()
386 Объявляет — FPropertyValueFactory::FHandle Result = MakeHandle();
387 Объявляет — Private::FPropertyViewerMapItem Item;
388 Записывает в Item.OnGenerate значение MoveTemp(OnGenerateFieldEditor)
389 Записывает в Item.Handle значение Result
391 Записывает в Impl->RegisteredFieldClassEditor.FindOrAdd(FieldClass) значение MoveTemp(Item)
393 Возвращает Result
```

<a id="sym-1162332"></a>

## UE::PropertyViewer::FPropertyValueFactory::Register

Source/Runtime/AdvancedWidgets/Private/Framework/PropertyViewer/PropertyValueFactory.cpp, строка 397 · function

```
FPropertyValueFactory::FHandle UE::PropertyViewer::FPropertyValueFactory::Register(const UStruct * Struct,FOnGenerate OnGenerateFieldEditor)
```

AST · строки 397–411

```
399 Если (!Struct || !OnGenerateFieldEditor.IsBound())
401   Возвращает FHandle()
404 Объявляет — FPropertyValueFactory::FHandle Result = MakeHandle();
405 Объявляет — Private::FPropertyViewerMapItem Item;
406 Записывает в Item.OnGenerate значение MoveTemp(OnGenerateFieldEditor)
407 Записывает в Item.Handle значение Result
409 Записывает в Impl->RegisteredFieldEditor.FindOrAdd(Struct->GetStructPathName()) значение MoveTemp(Item)
410 Возвращает Result
```

<a id="sym-1162333"></a>

## UE::PropertyViewer::FPropertyValueFactory::Unregister

Source/Runtime/AdvancedWidgets/Private/Framework/PropertyViewer/PropertyValueFactory.cpp, строка 414 · function

```
void UE::PropertyViewer::FPropertyValueFactory::Unregister(FHandle Handle)
```

AST · строки 414–432

```
416 Цикл — for (auto It = Impl->RegisteredFieldEditor.CreateIterator(); It; ++It)
418   Если (It->Value.Handle == Handle)
420     Вызывает It.RemoveCurrent()
421     Завершает вызов без значения
424 Цикл — for (auto It = Impl->RegisteredFieldClassEditor.CreateIterator(); It; ++It)
426   Если (It->Value.Handle == Handle)
428     Вызывает It.RemoveCurrent()
429     Завершает вызов без значения
```

<a id="sym-1162334"></a>

## UE::PropertyViewer::FPropertyValueFactory::MakeHandle

Source/Runtime/AdvancedWidgets/Private/Framework/PropertyViewer/PropertyValueFactory.cpp, строка 435 · function

```
FPropertyValueFactory::FHandle UE::PropertyViewer::FPropertyValueFactory::MakeHandle()
```

AST · строки 435–442

```
437 Объявляет — static int32 Generator = 0;
438 Операция — ++Generator
439 Объявляет — FHandle Result;
440 Записывает в Result.Id значение Generator
441 Возвращает Result
```

<a id="sym-1162335"></a>

## SRadialSlider::SRadialSlider

Source/Runtime/AdvancedWidgets/Private/Slate/SRadialSlider.cpp, строка 15 · function

```
SRadialSlider::SRadialSlider()
```

AST · строки 15–21

```
17 Ветка препроцессора — #if WITH_ACCESSIBILITY
18   Записывает в AccessibleBehavior значение EAccessibleBehavior::Summary
19   Записывает в bCanChildrenBeAccessible значение false
```

<a id="sym-1162336"></a>

## SRadialSlider::~SRadialSlider

Source/Runtime/AdvancedWidgets/Private/Slate/SRadialSlider.cpp, строка 23 · prototype

```
SRadialSlider::~SRadialSlider()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1162337"></a>

## SRadialSlider::Construct

Source/Runtime/AdvancedWidgets/Private/Slate/SRadialSlider.cpp, строка 25 · function

```
void SRadialSlider::Construct(const SRadialSlider::FArguments & InDeclaration)
```

AST · строки 25–60

```
27 Вызывает check(InDeclaration._Style)
28 Записывает в Style значение InDeclaration._Style
30 Записывает в bMouseUsesStep значение InDeclaration._MouseUsesStep
31 Записывает в bRequiresControllerLock значение InDeclaration._RequiresControllerLock
32 Записывает в LockedAttribute значение InDeclaration._Locked
33 Записывает в StepSize значение InDeclaration._StepSize
34 Записывает в ValueAttribute значение InDeclaration._Value
35 Записывает в bUseCustomDefaultValue значение InDeclaration._bUseCustomDefaultValue
36 Записывает в CustomDefaultValue значение InDeclaration._CustomDefaultValue
37 Записывает в SliderRange значение InDeclaration._SliderRange
38 Записывает в SliderHandleStartAngle значение InDeclaration._SliderHandleStartAngle
39 Записывает в SliderHandleEndAngle значение InDeclaration._SliderHandleEndAngle
40 Записывает в AngularOffset значение InDeclaration._AngularOffset
41 Записывает в HandStartEndRatio значение InDeclaration._HandStartEndRatio
42 Записывает в SliderBarColor значение InDeclaration._SliderBarColor
43 Записывает в SliderProgressColor значение InDeclaration._SliderProgressColor
44 Записывает в SliderHandleColor значение InDeclaration._SliderHandleColor
45 Записывает в CenterBackgroundColor значение InDeclaration._CenterBackgroundColor
46 Записывает в CenterBackgroundBrush значение InDeclaration._CenterBackgroundBrush
47 Записывает в bIsFocusable значение InDeclaration._IsFocusable
48 Записывает в bUseVerticalDrag значение InDeclaration._UseVerticalDrag
49 Записывает в bShowSliderHandle значение InDeclaration._ShowSliderHandle
50 Записывает в bShowSliderHand значение InDeclaration._ShowSliderHand
51 Записывает в OnMouseCaptureBegin значение InDeclaration._OnMouseCaptureBegin
52 Записывает в OnMouseCaptureEnd значение InDeclaration._OnMouseCaptureEnd
53 Записывает в OnControllerCaptureBegin значение InDeclaration._OnControllerCaptureBegin
54 Записывает в OnControllerCaptureEnd значение InDeclaration._OnControllerCaptureEnd
55 Записывает в OnValueChanged значение InDeclaration._OnValueChanged
57 Записывает в bControllerInputCaptured значение false
58 Записывает в bIsUsingFineTune значение false
59 Записывает в FineTuneKey значение EKeys::LeftShift
```

<a id="sym-1162338"></a>

## SRadialSlider::OnPaint

Source/Runtime/AdvancedWidgets/Private/Slate/SRadialSlider.cpp, строка 62 · function

```
int32 SRadialSlider::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 62–300

```
64 Объявляет — const float AllottedWidth = AllottedGeometry.GetLocalSize().X;
65 Объявляет — const float AllottedHeight = AllottedGeometry.GetLocalSize().Y;
66 Объявляет — FGeometry SliderGeometry = AllottedGeometry;
68 Объявляет — const bool bEnabled = ShouldBeEnabled(bParentEnabled);
69 Объявляет — const ESlateDrawEffect DrawEffects = bEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect;
72 Объявляет — const FVector2D HandleSize = GetThumbImage()->ImageSize;
73 Объявляет — const FVector2D HalfHandleSize = 0.5f * HandleSize;
74 Объявляет — const float SliderRadius = FMath::Min(AllottedWidth, AllottedHeight) * 0.5f - HalfHandleSize.Y;
75 Объявляет — const FVector2D StartPoint(0.0f, SliderRadius);
77 Объявляет — const float MidPointAngle = FMath::Lerp(SliderHandleStartAngle, SliderHandleEndAngle, GetNormalizedSliderHandlePosition());
79 Объявляет — const FVector2D HandleLocation = StartPoint.GetRotated(MidPointAngle + AngularOffset);
81 Объявляет — TArray<FVector2D> SliderBarPoints;
82 Объявляет — TArray<FVector2D> ProgressBarPoints;
84 Объявляет — const float NormalizedCustomDefaultValue = bUseCustomDefaultValue.Get() ? GetNormalizedValue(CustomDefaultValue.Get()) : GetMinValue();
85 Объявляет — const bool bIsCCW = GetNormalizedSliderHandlePosition() < NormalizedCustomDefaultValue;
87 Объявляет — const float CustomDefaultValueAngle = FMath::Lerp(SliderHandleStartAngle, SliderHandleEndAngle, NormalizedCustomDefaultValue);
88 Объявляет — const FVector2D CustomDefaultValueLocation = StartPoint.GetRotated(CustomDefaultValueAngle + AngularOffset);
90 Вызывает ProgressBarPoints.Emplace(bIsCCW ? HandleLocation : CustomDefaultValueLocation)
92 Объявляет — static const int32 CircleResolution = 100;
93 Цикл — for (int32 i = 0; i <= CircleResolution; i++)
95   Объявляет — const float CircleAnglePercent = float(i) / float(CircleResolution);
96   Объявляет — const float CurrentPointAngle = FMath::Lerp(SliderHandleStartAngle, SliderHandleEndAngle, CircleAnglePercent);
98   Объявляет — const FVector2D NewCirclePoint = StartPoint.GetRotated(CurrentPointAngle + AngularOffset);
100   Объявляет — const bool bIsUniquePoint(i != CircleResolution);
101   Вызывает AddSliderPointToArray(SliderBarPoints, bIsUniquePoint, NewCirclePoint)
104   Объявляет — const bool bShouldDrawProgressbar = ( (bIsCCW && CircleAnglePercent >= GetNormalizedSliderHandlePosition() && CircleAnglePercent <= NormalizedCustomDefaultValue) || (!bIsCCW && CircleAnglePercent <= GetNormalizedSliderHandlePosition() && CircleAnglePercent >= NormalizedCustomDefaultValue) );
109   Если (bShouldDrawProgressbar)
111     Вызывает AddSliderPointToArray(ProgressBarPoints, bIsUniquePoint, NewCirclePoint)
115 Вызывает ProgressBarPoints.AddUnique(bIsCCW ? CustomDefaultValueLocation : HandleLocation)
117 Объявляет — const FVector2D SliderMidPoint(AllottedGeometry.GetLocalSize() * 0.5f);
118 Объявляет — const FVector2D SliderDiameter(SliderRadius * 2.0f);
121 Объявляет — FLinearColor SliderBarColorWithAlpha = SliderBarColor.Get().GetColor(InWidgetStyle);
122 Обновляет SliderBarColorWithAlpha.A операцией *= с GetRenderOpacity()
123 Объявляет — FLinearColor ProgressBarColorWithAlpha = SliderProgressColor.Get().GetColor(InWidgetStyle);
124 Обновляет ProgressBarColorWithAlpha.A операцией *= с GetRenderOpacity()
126 Объявляет — float BarThickness;
128 Если (Thickness.Get().IsSet())
132   Объявляет — float ScaleFactor = FMath::Min(AllottedWidth, AllottedHeight) / 100.0f;
133   Записывает в BarThickness значение Thickness.Get().GetValue() * ScaleFactor
135 Иначе
137   Записывает в BarThickness значение Style->BarThickness
141 Вызывает FSlateDrawElement::MakeLines ( OutDrawElements, LayerId, SliderGeometry.ToPaintGeometry(SliderDiameter, FSlateLayoutTransform(SliderMidPoint)), SliderBarPoints, DrawEffects, SliderBarColorWithAlpha, true, BarThickness )
154 Вызывает FSlateDrawElement::MakeLines ( OutDrawElements, LayerId, SliderGeometry.ToPaintGeometry(SliderDiameter, FSlateLayoutTransform(SliderMidPoint)), ProgressBarPoints, DrawEffects, ProgressBarColorWithAlpha, true, BarThickness )
167 Объявляет — FLinearColor CenterBackgroundColorWithAlpha = CenterBackgroundColor.Get().GetColor(InWidgetStyle);
168 Обновляет CenterBackgroundColorWithAlpha.A операцией *= с GetRenderOpacity()
170 Вызывает FSlateDrawElement::MakeBox ( OutDrawElements, LayerId, SliderGeometry.ToPaintGeometry(SliderDiameter, FSlateLayoutTransform(SliderMidPoint - SliderRadius)), &CenterBackgroundBrush, DrawEffects, CenterBackgroundColorWithAlpha )
179 Операция — ++LayerId
182 Если (bShowSliderHand)
184   Объявляет — const FVector2D HandStart(0.0f, SliderRadius * HandStartEndRatio.X);
185   Объявляет — const FVector2D HandEnd(0.0f, SliderRadius * HandStartEndRatio.Y);
187   Объявляет — const FVector2D HandStartRotated = HandStart.GetRotated(MidPointAngle + AngularOffset);
188   Объявляет — const FVector2D HandEndRotated = HandEnd.GetRotated(MidPointAngle + AngularOffset);
190   Вызывает FSlateDrawElement::MakeLines ( OutDrawElements, LayerId, SliderGeometry.ToPaintGeometry(SliderDiameter, FSlateLayoutTransform(SliderMidPoint)), TArray<FVector2D>{HandStartRotated, HandEndRotated}, DrawEffects, SliderBarColorWithAlpha, true, BarThickness )
201   Операция — ++LayerId
204 Объявляет — TArray<float> DrawnTagValues;
205 Цикл — for (int32 TagIndex = 0; TagIndex < ValueTags.Num(); TagIndex++)
207   Объявляет — const float CandidateValue = ValueTags[TagIndex];
209   Если (CandidateValue < GetMinValue() || CandidateValue > GetMaxValue())
212     Переходит к следующей итерации — continue;
214   Иначе
214     Если (DrawnTagValues.Find(CandidateValue) != INDEX_NONE)
216       Переходит к следующей итерации — continue;
218     Иначе
220       Вызывает DrawnTagValues.Emplace(CandidateValue)
223   Объявляет — const float NormalizedCandidateTagPosition = GetNormalizedValue(CandidateValue);
224   Объявляет — static const float TextSpacing(5.0f);
226   Объявляет — const float TagAngle = FMath::Lerp(SliderHandleStartAngle, SliderHandleEndAngle, NormalizedCandidateTagPosition);
228   Объявляет — FVector2D LineStartLocation(FVector2D(StartPoint.X, StartPoint.Y));
229   Объявляет — FVector2D LineEndLocation(FVector2D(StartPoint.X, StartPoint.Y + TextSpacing));
230   Записывает в LineStartLocation значение LineStartLocation.GetRotated(TagAngle + AngularOffset)
231   Записывает в LineEndLocation значение LineEndLocation.GetRotated(TagAngle + AngularOffset)
233   Объявляет — TArray<FVector2D> TagLinePoints;
234   Вызывает TagLinePoints.Emplace(LineStartLocation)
235   Вызывает TagLinePoints.Emplace(LineEndLocation)
237   Объявляет — const bool bIsTagLineInProgressBarRange = ( (bIsCCW && NormalizedCandidateTagPosition >= GetNormalizedSliderHandlePosition() && NormalizedCandidateTagPosition <= NormalizedCustomDefaultValue) || (!bIsCCW && NormalizedCandidateTagPosition <= GetNormalizedSliderHandlePosition() && NormalizedCandidateTagPosition >= NormalizedCustomDefaultValue) );
242   Объявляет — FLinearColor TagLineColor = bIsTagLineInProgressBarRange ? ProgressBarColorWithAlpha : SliderBarColorWithAlpha;
245   Вызывает FSlateDrawElement::MakeLines( OutDrawElements, LayerId, SliderGeometry.ToPaintGeometry(SliderDiameter, FSlateLayoutTransform(SliderMidPoint)), TagLinePoints, DrawEffects, TagLineColor, true, BarThickness )
256   Объявляет — const FText TextToWrite = FText::FromString(FString::SanitizeFloat(CandidateValue));
257   Объявляет — const TSharedRef<FSlateFontMeasure> FontMeasureService = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
258   Объявляет — FSlateFontInfo MyFont = FCoreStyle::GetDefaultFontStyle("Regular", 10);
259   Объявляет — const FVector2D TextDrawSize = FontMeasureService->Measure(TextToWrite, MyFont);
261   Объявляет — FVector2D TextLocation(FVector2D(StartPoint.X, StartPoint.Y + TextSpacing + 10.0f));
262   Записывает в TextLocation значение TextLocation.GetRotated(TagAngle + AngularOffset)
264   Объявляет — const FVector2D TextTopLeftPoint = TextLocation + (AllottedGeometry.GetLocalSize() * 0.5f) - TextDrawSize * 0.5f;
267   Вызывает FSlateDrawElement::MakeText( OutDrawElements, LayerId, SliderGeometry.ToPaintGeometry(GetThumbImage()->ImageSize, FSlateLayoutTransform(TextTopLeftPoint)), TextToWrite, MyFont, DrawEffects, FLinearColor::White )
279 Если (bShowSliderHandle)
281   Объявляет — const FVector2D HandleTopLeftPoint = HandleLocation + (AllottedGeometry.GetLocalSize() * 0.5f) - HalfHandleSize;
283   Объявляет — auto ThumbImage = GetThumbImage();
284   Вызывает FSlateDrawElement::MakeRotatedBox( OutDrawElements, LayerId, SliderGeometry.ToPaintGeometry(GetThumbImage()->ImageSize, FSlateLayoutTransform(HandleTopLeftPoint)), ThumbImage, DrawEffects, (180.0f + MidPointAngle + AngularOffset) * (PI / 180.0f), HalfHandleSize, FSlateDrawElement::RelativeToElement, ThumbImage->GetTint(InWidgetStyle) * SliderHandleColor.Get().GetColor(InWidgetStyle) * InWidgetStyle.GetColorAndOpacityTint() )
297 Операция — ++LayerId
299 Возвращает LayerId
```

<a id="sym-1162339"></a>

## SRadialSlider::AddSliderPointToArray

Source/Runtime/AdvancedWidgets/Private/Slate/SRadialSlider.cpp, строка 302 · function

```
void SRadialSlider::AddSliderPointToArray(TArray<FVector2D> & SliderPoints,const bool bIsUnique,const FVector2D & SliderPoint) const
```

AST · строки 302–312

```
304 Если (bIsUnique)
306   Вызывает SliderPoints.AddUnique(SliderPoint)
308 Иначе
310   Вызывает SliderPoints.Emplace(SliderPoint)
```

<a id="sym-1162340"></a>

## SRadialSlider::ComputeDesiredSize

Source/Runtime/AdvancedWidgets/Private/Slate/SRadialSlider.cpp, строка 314 · function

```
FVector2D SRadialSlider::ComputeDesiredSize(float) const
```

Возвращает результат FVector2D с аргументами 200.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 314–317

```
316 Возвращает FVector2D(200.0f)
```

<a id="sym-1162341"></a>

## SRadialSlider::IsLocked

Source/Runtime/AdvancedWidgets/Private/Slate/SRadialSlider.cpp, строка 319 · function

```
bool SRadialSlider::IsLocked() const
```

Возвращает результат LockedAttribute.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 319–322

```
321 Возвращает LockedAttribute.Get()
```

<a id="sym-1162342"></a>

## SRadialSlider::IsInteractable

Source/Runtime/AdvancedWidgets/Private/Slate/SRadialSlider.cpp, строка 324 · function

```
bool SRadialSlider::IsInteractable() const
```

AST · строки 324–327

```
326 Возвращает IsEnabled() && !IsLocked() && SupportsKeyboardFocus()
```

<a id="sym-1162343"></a>

## SRadialSlider::SupportsKeyboardFocus

Source/Runtime/AdvancedWidgets/Private/Slate/SRadialSlider.cpp, строка 329 · function

```
bool SRadialSlider::SupportsKeyboardFocus() const
```

AST · строки 329–332

```
331 Возвращает bIsFocusable
```

<a id="sym-1162344"></a>

## SRadialSlider::ResetControllerState

Source/Runtime/AdvancedWidgets/Private/Slate/SRadialSlider.cpp, строка 334 · function

```
void SRadialSlider::ResetControllerState()
```

AST · строки 334–341

```
336 Если (bControllerInputCaptured)
338   Вызывает OnControllerCaptureEnd.ExecuteIfBound()
339   Записывает в bControllerInputCaptured значение false
```

<a id="sym-1162345"></a>

## SRadialSlider::OnNavigation

Source/Runtime/AdvancedWidgets/Private/Slate/SRadialSlider.cpp, строка 343 · function

```
FNavigationReply SRadialSlider::OnNavigation(const FGeometry & MyGeometry,const FNavigationEvent & InNavigationEvent)
```

AST · строки 343–369

```
345 Если (bControllerInputCaptured || !bRequiresControllerLock)
347   Объявляет — FNavigationReply Reply = FNavigationReply::Escape();
349   Объявляет — float NewValue = ValueAttribute.Get();
350   Если (InNavigationEvent.GetNavigationType() == EUINavigation::Left)
352     Обновляет NewValue операцией -= с StepSize.Get()
353     Записывает в Reply значение FNavigationReply::Stop()
355   Иначе
355     Если (InNavigationEvent.GetNavigationType() == EUINavigation::Right)
357       Обновляет NewValue операцией += с StepSize.Get()
358       Записывает в Reply значение FNavigationReply::Stop()
361   Если (ValueAttribute.Get() != NewValue)
363     Вызывает CommitValue(FMath::Clamp(NewValue, GetMinValue(), GetMaxValue()))
364     Возвращает Reply
368 Возвращает SLeafWidget::OnNavigation(MyGeometry, InNavigationEvent)
```

<a id="sym-1162346"></a>

## SRadialSlider::OnKeyDown

Source/Runtime/AdvancedWidgets/Private/Slate/SRadialSlider.cpp, строка 371 · function

```
FReply SRadialSlider::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 371–411

```
373 Объявляет — FReply Reply = FReply::Unhandled();
375 Если (InKeyEvent.GetKey() == FineTuneKey)
377   Записывает в bIsUsingFineTune значение true
380 Если (IsInteractable())
385   Если (FSlateApplication::Get().GetNavigationActionFromKey(InKeyEvent) == EUINavigationAction::Accept && bRequiresControllerLock)
387     Если (bControllerInputCaptured == false)
390       Записывает в bControllerInputCaptured значение true
391       Вызывает OnControllerCaptureBegin.ExecuteIfBound()
392       Записывает в Reply значение FReply::Handled()
394     Иначе
396       Вызывает ResetControllerState()
397       Записывает в Reply значение FReply::Handled()
400   Иначе
402     Записывает в Reply значение SLeafWidget::OnKeyDown(MyGeometry, InKeyEvent)
405 Иначе
407   Записывает в Reply значение SLeafWidget::OnKeyDown(MyGeometry, InKeyEvent)
410 Возвращает Reply
```

<a id="sym-1162347"></a>

## SRadialSlider::OnKeyUp

Source/Runtime/AdvancedWidgets/Private/Slate/SRadialSlider.cpp, строка 413 · function

```
FReply SRadialSlider::OnKeyUp(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 413–424

```
415 Объявляет — FReply Reply = FReply::Unhandled();
417 Записывает в bIsUsingFineTune значение false
419 Если (bControllerInputCaptured)
421   Записывает в Reply значение FReply::Handled()
423 Возвращает Reply
```

<a id="sym-1162348"></a>

## SRadialSlider::OnFocusLost

Source/Runtime/AdvancedWidgets/Private/Slate/SRadialSlider.cpp, строка 426 · function

```
void SRadialSlider::OnFocusLost(const FFocusEvent & InFocusEvent)
```

AST · строки 426–434

```
428 Если (bControllerInputCaptured)
431   Вызывает CommitValue(ValueAttribute.Get())
432   Вызывает ResetControllerState()
```

<a id="sym-1162349"></a>

## SRadialSlider::OnInputStarted

Source/Runtime/AdvancedWidgets/Private/Slate/SRadialSlider.cpp, строка 436 · function

```
void SRadialSlider::OnInputStarted(const FGeometry & MyGeometry,const FVector2D & InputAbsolutePosition)
```

AST · строки 436–440

```
438 Записывает в AbsoluteInputAngle значение GetAngleFromPosition(MyGeometry, InputAbsolutePosition)
439 Записывает в PreviousAbsolutePosition значение InputAbsolutePosition
```

<a id="sym-1162350"></a>

## SRadialSlider::OnMouseButtonDown

Source/Runtime/AdvancedWidgets/Private/Slate/SRadialSlider.cpp, строка 442 · function

```
FReply SRadialSlider::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 442–459

```
444 Если ((MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton) && !IsLocked())
446   Записывает в CachedCursor значение GetCursor().Get(EMouseCursor::Default)
447   Вызывает OnInputStarted(MyGeometry, MouseEvent.GetLastScreenSpacePosition())
449   Вызывает OnMouseCaptureBegin.ExecuteIfBound()
450   Вызывает CommitValue(PositionToValue(MyGeometry, MouseEvent.GetLastScreenSpacePosition()))
453   Вызывает ResetControllerState()
455   Возвращает FReply::Handled().CaptureMouse(SharedThis(this))
458 Возвращает FReply::Unhandled()
```

<a id="sym-1162351"></a>

## SRadialSlider::OnMouseButtonUp

Source/Runtime/AdvancedWidgets/Private/Slate/SRadialSlider.cpp, строка 461 · function

```
FReply SRadialSlider::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 461–475

```
463 Если ((MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton) && HasMouseCaptureByUser(MouseEvent.GetUserIndex(), MouseEvent.GetPointerIndex()))
465   Вызывает SetCursor(CachedCursor)
466   Вызывает OnMouseCaptureEnd.ExecuteIfBound()
469   Вызывает ResetControllerState()
471   Возвращает FReply::Handled().ReleaseMouseCapture()
474 Возвращает FReply::Unhandled()
```

<a id="sym-1162352"></a>

## SRadialSlider::OnMouseMove

Source/Runtime/AdvancedWidgets/Private/Slate/SRadialSlider.cpp, строка 477 · function

```
FReply SRadialSlider::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 477–491

```
479 Если (HasMouseCaptureByUser(MouseEvent.GetUserIndex(), MouseEvent.GetPointerIndex()) && !IsLocked())
481   Вызывает SetCursor(EMouseCursor::GrabHandClosed)
482   Вызывает CommitValue(PositionToValue(MyGeometry, MouseEvent.GetLastScreenSpacePosition()))
485   Вызывает ResetControllerState()
487   Возвращает FReply::Handled()
490 Возвращает FReply::Unhandled()
```

<a id="sym-1162353"></a>

## SRadialSlider::OnTouchStarted

Source/Runtime/AdvancedWidgets/Private/Slate/SRadialSlider.cpp, строка 493 · function

```
FReply SRadialSlider::OnTouchStarted(const FGeometry & MyGeometry,const FPointerEvent & InTouchEvent)
```

AST · строки 493–507

```
495 Если (!IsLocked())
498   Вызывает ResetControllerState()
500   Записывает в PressedScreenSpaceTouchDownPosition значение InTouchEvent.GetScreenSpacePosition()
501   Вызывает OnInputStarted(MyGeometry, PressedScreenSpaceTouchDownPosition)
503   Возвращает FReply::Handled()
506 Возвращает FReply::Unhandled()
```

<a id="sym-1162354"></a>

## SRadialSlider::OnTouchMoved

Source/Runtime/AdvancedWidgets/Private/Slate/SRadialSlider.cpp, строка 509 · function

```
FReply SRadialSlider::OnTouchMoved(const FGeometry & MyGeometry,const FPointerEvent & InTouchEvent)
```

AST · строки 509–537

```
511 Если (HasMouseCaptureByUser(InTouchEvent.GetUserIndex(), InTouchEvent.GetPointerIndex()))
513   Вызывает CommitValue(PositionToValue(MyGeometry, InTouchEvent.GetScreenSpacePosition()))
516   Вызывает ResetControllerState()
518   Возвращает FReply::Handled()
520 Иначе
520   Если (!HasMouseCapture())
522     Если (FSlateApplication::Get().HasTraveledFarEnoughToTriggerDrag(InTouchEvent, PressedScreenSpaceTouchDownPosition, EOrientation::Orient_Horizontal))
524       Записывает в CachedCursor значение GetCursor().Get(EMouseCursor::Default)
525       Вызывает OnMouseCaptureBegin.ExecuteIfBound()
527       Вызывает CommitValue(PositionToValue(MyGeometry, InTouchEvent.GetScreenSpacePosition()))
530       Вызывает ResetControllerState()
532       Возвращает FReply::Handled().CaptureMouse(SharedThis(this))
536 Возвращает FReply::Unhandled()
```

<a id="sym-1162355"></a>

## SRadialSlider::OnTouchEnded

Source/Runtime/AdvancedWidgets/Private/Slate/SRadialSlider.cpp, строка 539 · function

```
FReply SRadialSlider::OnTouchEnded(const FGeometry & MyGeometry,const FPointerEvent & InTouchEvent)
```

AST · строки 539–555

```
541 Если (HasMouseCaptureByUser(InTouchEvent.GetUserIndex(), InTouchEvent.GetPointerIndex()))
543   Вызывает SetCursor(CachedCursor)
544   Вызывает OnMouseCaptureEnd.ExecuteIfBound()
546   Вызывает CommitValue(PositionToValue(MyGeometry, InTouchEvent.GetScreenSpacePosition()))
549   Вызывает ResetControllerState()
551   Возвращает FReply::Handled().ReleaseMouseCapture()
554 Возвращает FReply::Unhandled()
```

<a id="sym-1162356"></a>

## SRadialSlider::CommitValue

Source/Runtime/AdvancedWidgets/Private/Slate/SRadialSlider.cpp, строка 557 · function

```
void SRadialSlider::CommitValue(float NewValue)
```

AST · строки 557–562

```
559 Вызывает ValueAttribute.Set(NewValue)
560 Вызывает Invalidate(EInvalidateWidgetReason::Paint)
561 Вызывает OnValueChanged.ExecuteIfBound(FMath::Clamp(NewValue, GetMinValue(), GetMaxValue()))
```

<a id="sym-1162357"></a>

## SRadialSlider::GetAngleFromPosition

Source/Runtime/AdvancedWidgets/Private/Slate/SRadialSlider.cpp, строка 564 · function

```
float SRadialSlider::GetAngleFromPosition(const FGeometry & MyGeometry,const FVector2D & AbsolutePosition)
```

AST · строки 564–571

```
566 Объявляет — const FVector2D LocalPosition = MyGeometry.AbsoluteToLocal(AbsolutePosition) - MyGeometry.GetLocalSize() * 0.5f;
567 Объявляет — const FVector2D InputDirection = LocalPosition.GetSafeNormal().GetRotated(90.0f - AngularOffset);
568 Объявляет — const float Angle = 180.0f + (180.0f / PI * FMath::Atan2(InputDirection.Y, InputDirection.X));
570 Возвращает Angle
```

<a id="sym-1162358"></a>

## SRadialSlider::PositionToValue

Source/Runtime/AdvancedWidgets/Private/Slate/SRadialSlider.cpp, строка 573 · function

```
float SRadialSlider::PositionToValue(const FGeometry & MyGeometry,const FVector2D & AbsolutePosition)
```

AST · строки 573–613

```
575 Объявляет — float NewValue;
576 Объявляет — float CurveTime;
577 Объявляет — const FRichCurve* SliderRangeCurve = SliderRange.GetRichCurveConst();
578 Объявляет — float CurveMinTime;
579 Объявляет — float CurveMaxTime;
580 Вызывает SliderRangeCurve->GetTimeRange(CurveMinTime, CurveMaxTime)
582 Если (bUseVerticalDrag)
584   Объявляет — const float VerticalDragMouseSpeed = bIsUsingFineTune ? VerticalDragMouseSpeedFineTune : VerticalDragMouseSpeedNormal;
585   Объявляет — float ValueDelta = (float)(AbsolutePosition.Y - PreviousAbsolutePosition.Y) / VerticalDragPixelDelta * VerticalDragMouseSpeed;
586   Записывает в PreviousAbsolutePosition значение AbsolutePosition
587   Записывает в CurveTime значение FMath::Clamp(ValueAttribute.Get() - ValueDelta, 0.0f, 1.0f)
589 Иначе
591   Объявляет — const float OldAngle = GetAngleFromPosition(MyGeometry, PreviousAbsolutePosition);
592   Объявляет — const float NewAngle = GetAngleFromPosition(MyGeometry, AbsolutePosition);
594   Объявляет — float WrappedDelta = FMath::Abs(FMath::Fmod((NewAngle - OldAngle), 360.0f));
595   Объявляет — float AngularDelta = WrappedDelta > 180.0f ? 360.0f - WrappedDelta : WrappedDelta;
597   Объявляет — int32 Sign = (NewAngle - OldAngle >= 0.0f && NewAngle - OldAngle <= 180.0f) || (NewAngle - OldAngle <= -180 && NewAngle - OldAngle >= -360) ? 1 : -1;
598   Обновляет AngularDelta операцией *= с Sign
600   Записывает в PreviousAbsolutePosition значение AbsolutePosition
601   Обновляет AbsoluteInputAngle операцией += с AngularDelta
602   Записывает в CurveTime значение FMath::GetMappedRangeValueClamped(FVector2D(SliderHandleStartAngle, SliderHandleEndAngle), FVector2D(CurveMinTime, CurveMaxTime), AbsoluteInputAngle)
605 Записывает в NewValue значение SliderRangeCurve->Eval(CurveTime)
606 Если (bMouseUsesStep)
608   Объявляет — const float SteppedValue = FMath::RoundToInt(NewValue / StepSize.Get()) * StepSize.Get();
609   Записывает в NewValue значение SteppedValue
612 Возвращает NewValue
```

<a id="sym-1162359"></a>

## SRadialSlider::GetBarImage

Source/Runtime/AdvancedWidgets/Private/Slate/SRadialSlider.cpp, строка 615 · function

```
const FSlateBrush * SRadialSlider::GetBarImage() const
```

AST · строки 615–629

```
617 Если (!IsEnabled() || LockedAttribute.Get())
619   Возвращает &Style->DisabledBarImage
621 Иначе
621   Если (IsHovered())
623     Возвращает &Style->HoveredBarImage
625   Иначе
627     Возвращает &Style->NormalBarImage
```

<a id="sym-1162360"></a>

## SRadialSlider::GetThumbImage

Source/Runtime/AdvancedWidgets/Private/Slate/SRadialSlider.cpp, строка 631 · function

```
const FSlateBrush * SRadialSlider::GetThumbImage() const
```

AST · строки 631–645

```
633 Если (!IsEnabled() || LockedAttribute.Get())
635   Возвращает &Style->DisabledThumbImage
637 Иначе
637   Если (IsHovered())
639     Возвращает &Style->HoveredThumbImage
641   Иначе
643     Возвращает &Style->NormalThumbImage
```

<a id="sym-1162361"></a>

## SRadialSlider::GetMinValue

Source/Runtime/AdvancedWidgets/Private/Slate/SRadialSlider.cpp, строка 647 · function

```
float SRadialSlider::GetMinValue() const
```

AST · строки 647–659

```
649 Объявляет — float MinValue = 0.0f;
651 Объявляет — const FRichCurve* SliderRangeCurve = SliderRange.GetRichCurveConst();
653 Если (SliderRangeCurve->GetNumKeys() > 0)
655   Записывает в MinValue значение SliderRangeCurve->GetFirstKey().Value
658 Возвращает MinValue
```

<a id="sym-1162362"></a>

## SRadialSlider::GetMaxValue

Source/Runtime/AdvancedWidgets/Private/Slate/SRadialSlider.cpp, строка 661 · function

```
float SRadialSlider::GetMaxValue() const
```

AST · строки 661–673

```
663 Объявляет — float MaxValue = 0.0f;
665 Объявляет — const FRichCurve* SliderRangeCurve = SliderRange.GetRichCurveConst();
667 Если (SliderRangeCurve->GetNumKeys() > 0)
669   Записывает в MaxValue значение SliderRangeCurve->GetLastKey().Value
672 Возвращает MaxValue
```

<a id="sym-1162363"></a>

## SRadialSlider::GetValue

Source/Runtime/AdvancedWidgets/Private/Slate/SRadialSlider.cpp, строка 675 · function

```
float SRadialSlider::GetValue() const
```

Возвращает результат ValueAttribute.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 675–678

```
677 Возвращает ValueAttribute.Get()
```

<a id="sym-1162364"></a>

## SRadialSlider::GetUseCustomDefaultValue

Source/Runtime/AdvancedWidgets/Private/Slate/SRadialSlider.cpp, строка 680 · function

```
bool SRadialSlider::GetUseCustomDefaultValue() const
```

Возвращает результат bUseCustomDefaultValue.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 680–683

```
682 Возвращает bUseCustomDefaultValue.Get()
```

<a id="sym-1162365"></a>

## SRadialSlider::GetCustomDefaultValue

Source/Runtime/AdvancedWidgets/Private/Slate/SRadialSlider.cpp, строка 685 · function

```
float SRadialSlider::GetCustomDefaultValue() const
```

Возвращает результат CustomDefaultValue.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 685–688

```
687 Возвращает CustomDefaultValue.Get()
```

<a id="sym-1162366"></a>

## SRadialSlider::GetNormalizedValue

Source/Runtime/AdvancedWidgets/Private/Slate/SRadialSlider.cpp, строка 690 · function

```
float SRadialSlider::GetNormalizedValue(float RawValue) const
```

AST · строки 690–724

```
692 Объявляет — float NormalizedValue(0.0f);
694 Объявляет — const TArray<FRichCurveKey>& SliderRangeCurveKeys = SliderRange.GetRichCurveConst()->GetConstRefOfKeys();
696 Если (SliderRangeCurveKeys.Num() > 0)
698   Объявляет — float SliderPercentMin(0.0f);
699   Объявляет — float SliderPercentMax(1.0f);
701   Объявляет — float SampleValueMin(GetMinValue());
702   Объявляет — float SampleValueMax(GetMaxValue());
704   Объявляет — const float MinCurveTime = SliderRangeCurveKeys[0].Time;
705   Объявляет — const float MaxCurveTime = SliderRangeCurveKeys[SliderRangeCurveKeys.Num() -1].Time;
707   Цикл — for (int32 i = 0; i < SliderRangeCurveKeys.Num(); i++)
709     Если (RawValue < SliderRangeCurveKeys[i].Value)
711       Записывает в SliderPercentMax значение (SliderRangeCurveKeys[i].Time - MinCurveTime) / (MaxCurveTime - MinCurveTime)
712       Записывает в SampleValueMax значение SliderRangeCurveKeys[i].Value
713       Выходит из ближайшего цикла или switch — break;
716     Записывает в SliderPercentMin значение (SliderRangeCurveKeys[i].Time - MinCurveTime) / (MaxCurveTime - MinCurveTime)
717     Записывает в SampleValueMin значение SliderRangeCurveKeys[i].Value
720   Записывает в NormalizedValue значение FMath::GetMappedRangeValueClamped(FVector2f(SampleValueMin, SampleValueMax), FVector2f(SliderPercentMin, SliderPercentMax), RawValue)
723 Возвращает NormalizedValue
```

<a id="sym-1162367"></a>

## SRadialSlider::GetNormalizedSliderHandlePosition

Source/Runtime/AdvancedWidgets/Private/Slate/SRadialSlider.cpp, строка 726 · function

```
float SRadialSlider::GetNormalizedSliderHandlePosition() const
```

AST · строки 726–729

```
728 Возвращает GetNormalizedValue(ValueAttribute.Get())
```

<a id="sym-1162368"></a>

## SRadialSlider::SetValue

Source/Runtime/AdvancedWidgets/Private/Slate/SRadialSlider.cpp, строка 731 · function

```
void SRadialSlider::SetValue(const TAttribute<float> & InValueAttribute)
```

Передаёт управление SetAttribute с аргументами ValueAttribute, InValueAttribute, EInvalidateWidgetReason::Paint. Сам вызов записан как отдельная инструкция.

AST · строки 731–734

```
733 Вызывает SetAttribute(ValueAttribute, InValueAttribute, EInvalidateWidgetReason::Paint)
```

<a id="sym-1162369"></a>

## SRadialSlider::SetUseCustomDefaultValue

Source/Runtime/AdvancedWidgets/Private/Slate/SRadialSlider.cpp, строка 736 · function

```
void SRadialSlider::SetUseCustomDefaultValue(const TAttribute<bool> & InValueAttribute)
```

Передаёт управление SetAttribute с аргументами bUseCustomDefaultValue, InValueAttribute, EInvalidateWidgetReason::Paint. Сам вызов записан как отдельная инструкция.

AST · строки 736–739

```
738 Вызывает SetAttribute(bUseCustomDefaultValue, InValueAttribute, EInvalidateWidgetReason::Paint)
```

<a id="sym-1162370"></a>

## SRadialSlider::SetCustomDefaultValue

Source/Runtime/AdvancedWidgets/Private/Slate/SRadialSlider.cpp, строка 741 · function

```
void SRadialSlider::SetCustomDefaultValue(const TAttribute<float> & InValueAttribute)
```

Передаёт управление SetAttribute с аргументами CustomDefaultValue, InValueAttribute, EInvalidateWidgetReason::Paint. Сам вызов записан как отдельная инструкция.

AST · строки 741–744

```
743 Вызывает SetAttribute(CustomDefaultValue, InValueAttribute, EInvalidateWidgetReason::Paint)
```

<a id="sym-1162371"></a>

## SRadialSlider::SetSliderHandleStartAngleAndSliderHandleEndAngle

Source/Runtime/AdvancedWidgets/Private/Slate/SRadialSlider.cpp, строка 746 · function

```
void SRadialSlider::SetSliderHandleStartAngleAndSliderHandleEndAngle(float InSliderHandleStartAngle,float InSliderHandleEndAngle)
```

AST · строки 746–754

```
748 Записывает в SliderHandleStartAngle значение InSliderHandleStartAngle
749 Записывает в SliderHandleEndAngle значение InSliderHandleEndAngle
750 Если (SliderHandleStartAngle > SliderHandleEndAngle)
752   Записывает в SliderHandleEndAngle значение SliderHandleStartAngle
```

<a id="sym-1162372"></a>

## SRadialSlider::SetHandStartEndRatio

Source/Runtime/AdvancedWidgets/Private/Slate/SRadialSlider.cpp, строка 756 · function

```
void SRadialSlider::SetHandStartEndRatio(FVector2D InHandStartEndRatio)
```

AST · строки 756–767

```
758 Объявляет — const FVector2D ClampedRatio = InHandStartEndRatio.ClampAxes(0.0f, 1.0f);
759 Если (ClampedRatio.X > ClampedRatio.Y)
761   Записывает в HandStartEndRatio значение FVector2D(ClampedRatio.X)
763 Иначе
765   Записывает в HandStartEndRatio значение ClampedRatio
```

<a id="sym-1162373"></a>

## SRadialSlider::SetLocked

Source/Runtime/AdvancedWidgets/Private/Slate/SRadialSlider.cpp, строка 769 · function

```
void SRadialSlider::SetLocked(const TAttribute<bool> & InLocked)
```

Передаёт управление SetAttribute с аргументами LockedAttribute, InLocked, EInvalidateWidgetReason::Paint. Сам вызов записан как отдельная инструкция.

AST · строки 769–772

```
771 Вызывает SetAttribute(LockedAttribute, InLocked, EInvalidateWidgetReason::Paint)
```

<a id="sym-1162374"></a>

## SRadialSlider::SetSliderBarColor

Source/Runtime/AdvancedWidgets/Private/Slate/SRadialSlider.cpp, строка 774 · function

```
void SRadialSlider::SetSliderBarColor(FSlateColor InSliderBarColor)
```

AST · строки 774–777

```
776 Вызывает SetAttribute(SliderBarColor, TAttribute<FSlateColor>(InSliderBarColor), EInvalidateWidgetReason::Paint)
```

<a id="sym-1162375"></a>

## SRadialSlider::SetSliderProgressColor

Source/Runtime/AdvancedWidgets/Private/Slate/SRadialSlider.cpp, строка 779 · function

```
void SRadialSlider::SetSliderProgressColor(FSlateColor InSliderProgressColor)
```

AST · строки 779–782

```
781 Вызывает SetAttribute(SliderProgressColor, TAttribute<FSlateColor>(InSliderProgressColor), EInvalidateWidgetReason::Paint)
```

<a id="sym-1162376"></a>

## SRadialSlider::SetSliderHandleColor

Source/Runtime/AdvancedWidgets/Private/Slate/SRadialSlider.cpp, строка 784 · function

```
void SRadialSlider::SetSliderHandleColor(FSlateColor InSliderHandleColor)
```

AST · строки 784–787

```
786 Вызывает SetAttribute(SliderHandleColor, TAttribute<FSlateColor>(InSliderHandleColor), EInvalidateWidgetReason::Paint)
```

<a id="sym-1162377"></a>

## SRadialSlider::SetCenterBackgroundColor

Source/Runtime/AdvancedWidgets/Private/Slate/SRadialSlider.cpp, строка 789 · function

```
void SRadialSlider::SetCenterBackgroundColor(FSlateColor InCenterBackgroundColor)
```

AST · строки 789–792

```
791 Вызывает SetAttribute(CenterBackgroundColor, TAttribute<FSlateColor>(InCenterBackgroundColor), EInvalidateWidgetReason::Paint)
```

<a id="sym-1162378"></a>

## SRadialSlider::GetStepSize

Source/Runtime/AdvancedWidgets/Private/Slate/SRadialSlider.cpp, строка 794 · function

```
float SRadialSlider::GetStepSize() const
```

Возвращает результат StepSize.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 794–797

```
796 Возвращает StepSize.Get()
```

<a id="sym-1162379"></a>

## SRadialSlider::SetStepSize

Source/Runtime/AdvancedWidgets/Private/Slate/SRadialSlider.cpp, строка 799 · function

```
void SRadialSlider::SetStepSize(const TAttribute<float> & InStepSize)
```

Выполняет присваивание StepSize из InStepSize. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 799–802

```
801 Записывает в StepSize значение InStepSize
```

<a id="sym-1162380"></a>

## SRadialSlider::SetMouseUsesStep

Source/Runtime/AdvancedWidgets/Private/Slate/SRadialSlider.cpp, строка 804 · function

```
void SRadialSlider::SetMouseUsesStep(bool MouseUsesStep)
```

Выполняет присваивание bMouseUsesStep из MouseUsesStep. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 804–807

```
806 Записывает в bMouseUsesStep значение MouseUsesStep
```

<a id="sym-1162381"></a>

## SRadialSlider::SetRequiresControllerLock

Source/Runtime/AdvancedWidgets/Private/Slate/SRadialSlider.cpp, строка 809 · function

```
void SRadialSlider::SetRequiresControllerLock(bool RequiresControllerLock)
```

Выполняет присваивание bRequiresControllerLock из RequiresControllerLock. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 809–812

```
811 Записывает в bRequiresControllerLock значение RequiresControllerLock
```

<a id="sym-1162382"></a>

## SRadialSlider::SetUseVerticalDrag

Source/Runtime/AdvancedWidgets/Private/Slate/SRadialSlider.cpp, строка 814 · function

```
void SRadialSlider::SetUseVerticalDrag(bool UseVerticalDrag)
```

Выполняет присваивание bUseVerticalDrag из UseVerticalDrag. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 814–817

```
816 Записывает в bUseVerticalDrag значение UseVerticalDrag
```

<a id="sym-1162383"></a>

## SRadialSlider::SetShowSliderHandle

Source/Runtime/AdvancedWidgets/Private/Slate/SRadialSlider.cpp, строка 819 · function

```
void SRadialSlider::SetShowSliderHandle(bool ShowSliderHandle)
```

Выполняет присваивание bShowSliderHandle из ShowSliderHandle. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 819–822

```
821 Записывает в bShowSliderHandle значение ShowSliderHandle
```

<a id="sym-1162384"></a>

## SRadialSlider::SetShowSliderHand

Source/Runtime/AdvancedWidgets/Private/Slate/SRadialSlider.cpp, строка 824 · function

```
void SRadialSlider::SetShowSliderHand(bool ShowSliderHand)
```

Выполняет присваивание bShowSliderHand из ShowSliderHand. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 824–827

```
826 Записывает в bShowSliderHand значение ShowSliderHand
```

<a id="sym-1162385"></a>

## SRadialSlider::SetThickness

Source/Runtime/AdvancedWidgets/Private/Slate/SRadialSlider.cpp, строка 829 · function

```
void SRadialSlider::SetThickness(const float InThickness)
```

AST · строки 829–832

```
831 Вызывает SetAttribute(Thickness, TAttribute<TOptional<float>>(InThickness), EInvalidateWidgetReason::Paint)
```

<a id="sym-1162386"></a>

## SRadialSlider::CreateAccessibleWidget

Source/Runtime/AdvancedWidgets/Private/Slate/SRadialSlider.cpp, строка 835 · function

```
TSharedRef<FSlateAccessibleWidget> SRadialSlider::CreateAccessibleWidget()
```

AST · строки 835–838

```
837 Возвращает MakeShareable<FSlateAccessibleWidget>(new FSlateAccessibleSlider(SharedThis(this)))
```

<a id="sym-1162387"></a>

## UE::AdvancedWidgets::FAdvancedWidgetsStyle::Get

Source/Runtime/AdvancedWidgets/Private/Styling/AdvancedWidgetsStyle.cpp, строка 29 · function

```
const ISlateStyle & UE::AdvancedWidgets::FAdvancedWidgetsStyle::Get()
```

Границы Ctags · строки 29–32

```
31 Возвращает *(Instance.Get())
```

<a id="sym-1162388"></a>

## UE::AdvancedWidgets::FAdvancedWidgetsStyle::Create

Source/Runtime/AdvancedWidgets/Private/Styling/AdvancedWidgetsStyle.cpp, строка 34 · function

```
void UE::AdvancedWidgets::FAdvancedWidgetsStyle::Create()
```

AST · строки 34–106

```
36 Записывает в Instance значение MakeUnique<FSlateStyleSet>("AdvancedWidgets")
37 Вызывает Instance->SetContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
38 Вызывает Instance->SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
40 Вызывает Instance->Set("PropertyValue.SpinBox", FSpinBoxStyle(FAppStyle::GetWidgetStyle<FSpinBoxStyle>("SpinBox")) .SetTextPadding(FMargin(0.f)) .SetBackgroundBrush(BORDER_BRUSH("Old/HyperlinkDotted", FMargin(0.f, 0.f, 0.f, 3.f / 16.f), FSlateColor::UseSubduedForeground())) .SetHoveredBackgroundBrush(FSlateNoResource()) .SetInactiveFillBrush(FSlateNoResource()) .SetActiveFillBrush(FSlateNoResource()) .SetForegroundColor(FSlateColor::UseSubduedForeground()) .SetArrowsImage(FSlateNoResource()) )
50 Объявляет — FButtonStyle Button = FAppStyle::GetWidgetStyle<FButtonStyle>("Button");
51 Вызывает Instance->Set("PropertyValue.ComboButton", FComboButtonStyle(FAppStyle::GetWidgetStyle<FComboButtonStyle>("ComboButton")) .SetButtonStyle( Button.SetNormal(FSlateNoResource()) .SetNormalForeground(FSlateColor::UseSubduedForeground()) .SetDisabledForeground(FSlateColor::UseSubduedForeground()) .SetNormalPadding(FMargin(0.f)) .SetPressedPadding(FMargin(0.f)) ) .SetMenuBorderPadding(FMargin(0.0f)) .SetDownArrowPadding(FMargin(0.0f)) )
63 Вызывает Instance->Set("ColorGradingWheel.Cross", new IMAGE_BRUSH_SVG("Starship/Common/color-grading-cross", FVector2f(336.f, 336.f)))
64 Вызывает Instance->Set("ColorGradingWheel.Selector", new IMAGE_BRUSH_SVG("Starship/Common/color-grading-selector", FVector2f(16.f, 16.f)))
66 Объявляет — const FSlateBrush* NoBrush = FCoreStyle::Get().GetBrush("NoBrush");
67 Вызывает check(NoBrush)
70 Объявляет — FSpinBoxStyle NumericEntrySpinBoxStyle = FCoreStyle::Get().GetWidgetStyle<FSpinBoxStyle>("NumericEntrySpinBox");
71 Записывает в NumericEntrySpinBoxStyle.ActiveFillBrush значение *NoBrush
72 Записывает в NumericEntrySpinBoxStyle.HoveredFillBrush значение *NoBrush
73 Записывает в NumericEntrySpinBoxStyle.InactiveFillBrush значение *NoBrush
75 Вызывает Instance->Set("ColorGradingComponentViewer.NumericEntry", NumericEntrySpinBoxStyle)
76 Вызывает Instance->Set("ColorGradingComponentViewer.NumericEntry.TextBox", FCoreStyle::Get().GetWidgetStyle<FEditableTextBoxStyle>("NormalEditableTextBox"))
78 Вызывает Instance->Set("ColorGradingSlider.Border", new FSlateRoundedBoxBrush( FStyleColors::Input, CoreStyleConstants::InputFocusRadius, FStyleColors::Secondary, CoreStyleConstants::InputFocusThickness) )
85 Объявляет — FSpinBoxStyle DefaultSpinBox = FCoreStyle::Get().GetWidgetStyle<FSpinBoxStyle>("SpinBox");
87 Вызывает Instance->Set("ColorGradingSpinBox", FColorGradingSpinBoxStyle() .SetBorderBrush(FSlateRoundedBoxBrush(FStyleColors::Transparent, CoreStyleConstants::InputFocusRadius, FStyleColors::InputOutline, CoreStyleConstants::InputFocusThickness)) .SetActiveBorderBrush(FSlateRoundedBoxBrush(FStyleColors::Transparent, CoreStyleConstants::InputFocusRadius, FStyleColors::Primary, CoreStyleConstants::InputFocusThickness)) .SetHoveredBorderBrush(FSlateRoundedBoxBrush(FStyleColors::Transparent, CoreStyleConstants::InputFocusRadius, FStyleColors::Hover, CoreStyleConstants::InputFocusThickness)) .SetSelectorBrush(BOX_BRUSH("Starship/Common/color-grading-spinbox-selector", FMargin(1/3.f, 0.0f))) .SetSelectorWidth(3.f) )
96 Вызывает Instance->Set("ColorGradingPicker.NumericEntry.TextBox", FCoreStyle::Get().GetWidgetStyle<FEditableTextBoxStyle>("DarkEditableTextBox"))
97 Вызывает Instance->Set("ColorGrading.NormalFont", FAppStyle::GetFontStyle("PropertyWindow.NormalFont"))
99 Объявляет — FLinearColor& VectorColor = ColorSettings.StructColors.FindOrAdd(TBaseStructure<FVector>::Get()->GetStructPathName().ToString());
100 Записывает в VectorColor значение FColorList::Yellow
101 Объявляет — FLinearColor& RotatorColor = ColorSettings.StructColors.FindOrAdd(TBaseStructure<FRotator>::Get()->GetStructPathName().ToString());
102 Записывает в RotatorColor значение FColorList::DarkTurquoise
105 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*Instance.Get())
```

<a id="sym-1162389"></a>

## UE::AdvancedWidgets::FAdvancedWidgetsStyle::Destroy

Source/Runtime/AdvancedWidgets/Private/Styling/AdvancedWidgetsStyle.cpp, строка 108 · function

```
void UE::AdvancedWidgets::FAdvancedWidgetsStyle::Destroy()
```

AST · строки 108–114

```
110 Если (Instance)
112   Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*Instance.Get())
```

<a id="sym-1162390"></a>

## FColorGradingSpinBoxStyle::FColorGradingSpinBoxStyle

Source/Runtime/AdvancedWidgets/Private/Styling/ColorGradingSpinBoxStyle.cpp, строка 8 · function

```
FColorGradingSpinBoxStyle::FColorGradingSpinBoxStyle()
```

AST · строки 8–12

```
9 Инициализирует — : ActiveBorderBrush(FSlateOptionalBrush()) , SelectorWidth(1.f)
11 Пустое тело функции.
```

<a id="sym-1162391"></a>

## FColorGradingSpinBoxStyle::GetResources

Source/Runtime/AdvancedWidgets/Private/Styling/ColorGradingSpinBoxStyle.cpp, строка 14 · function

```
void FColorGradingSpinBoxStyle::GetResources(TArray<const FSlateBrush * > & OutBrushes) const
```

AST · строки 14–20

```
16 Вызывает OutBrushes.Add(&BorderBrush)
17 Вызывает OutBrushes.Add(&HoveredBorderBrush)
18 Вызывает OutBrushes.Add(&ActiveBorderBrush)
19 Вызывает OutBrushes.Add(&SelectorBrush)
```

<a id="sym-1162392"></a>

## FColorGradingSpinBoxStyle::GetDefault

Source/Runtime/AdvancedWidgets/Private/Styling/ColorGradingSpinBoxStyle.cpp, строка 24 · function

```
const FColorGradingSpinBoxStyle & FColorGradingSpinBoxStyle::GetDefault()
```

Границы Ctags · строки 24–28

```
26 Объявляет — static FColorGradingSpinBoxStyle Default;
27 Возвращает Default
```

<a id="sym-1162393"></a>

## UE::ColorGrading::GetColorGradingComponent

Source/Runtime/AdvancedWidgets/Private/Util/ColorGradingUtil.cpp, строка 9 · function

```
EColorGradingComponent UE::ColorGrading::GetColorGradingComponent(EColorGradingColorDisplayMode DisplayMode,int Index)
```

AST · строки 9–50

```
11 Вызывает ensureMsgf(Index >= 0 && Index <= 3, TEXT("Color grading component index %d is outside of expected range (0 to 3)"), Index)
13 Если (Index == 3)
15   Возвращает EColorGradingComponent::Luminance
18 Выбор ветви — switch (DisplayMode)
20   Ветка EColorGradingColorDisplayMode::RGB
21     Выбор ветви — switch (Index)
23       Ветка 0
24         Возвращает EColorGradingComponent::Red
26       Ветка 1
27         Возвращает EColorGradingComponent::Green
29       Ветка 2
30         Возвращает EColorGradingComponent::Blue
32     Выходит из ближайшего цикла или switch — break;
34   Ветка EColorGradingColorDisplayMode::HSV
35     Выбор ветви — switch (Index)
37       Ветка 0
38         Возвращает EColorGradingComponent::Hue
40       Ветка 1
41         Возвращает EColorGradingComponent::Saturation
43       Ветка 2
44         Возвращает EColorGradingComponent::Value
46     Выходит из ближайшего цикла или switch — break;
49 Возвращает EColorGradingComponent::Red
```

<a id="sym-1162394"></a>

## FTrackedVector4PropertyHandle::FTrackedVector4PropertyHandle

Source/Runtime/AdvancedWidgets/Private/Util/TrackedVector4PropertyHandle.cpp, строка 7 · function

```
FTrackedVector4PropertyHandle::FTrackedVector4PropertyHandle()
```

AST · строки 7–10

```
8 Инициализирует — : Handle(nullptr)
9 Пустое тело функции.
```

<a id="sym-1162395"></a>

## FTrackedVector4PropertyHandle::FTrackedVector4PropertyHandle

Source/Runtime/AdvancedWidgets/Private/Util/TrackedVector4PropertyHandle.cpp, строка 12 · function

```
FTrackedVector4PropertyHandle::FTrackedVector4PropertyHandle(TWeakPtr<IPropertyHandle> InHandle)
```

AST · строки 12–15

```
13 Инициализирует — : Handle(InHandle)
14 Пустое тело функции.
```

<a id="sym-1162396"></a>

## FTrackedVector4PropertyHandle::GetHandle

Source/Runtime/AdvancedWidgets/Private/Util/TrackedVector4PropertyHandle.cpp, строка 17 · function

```
TSharedPtr<IPropertyHandle> FTrackedVector4PropertyHandle::GetHandle() const
```

Возвращает результат Handle.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–20

```
19 Возвращает Handle.Pin()
```

<a id="sym-1162397"></a>

## FTrackedVector4PropertyHandle::SetValue

Source/Runtime/AdvancedWidgets/Private/Util/TrackedVector4PropertyHandle.cpp, строка 22 · function

```
FPropertyAccess::Result FTrackedVector4PropertyHandle::SetValue(const FVector4 & InValue,EPropertyValueSetFlags::Type Flags)
```

AST · строки 22–34

```
24 Объявляет — FPropertyAccess::Result Result = FPropertyAccess::Fail;
26 Если (TSharedPtr<IPropertyHandle> PinnedHandle = Handle.Pin())
28   Записывает в bIsSettingValue значение true
29   Записывает в Result значение PinnedHandle->SetValue(InValue, Flags)
30   Записывает в bIsSettingValue значение false
33 Возвращает Result
```

<a id="sym-1162398"></a>

## FTrackedVector4PropertyHandle::GetValue

Source/Runtime/AdvancedWidgets/Private/Util/TrackedVector4PropertyHandle.cpp, строка 36 · function

```
FPropertyAccess::Result FTrackedVector4PropertyHandle::GetValue(FVector4 & OutValue) const
```

AST · строки 36–44

```
38 Если (TSharedPtr<IPropertyHandle> PinnedHandle = Handle.Pin())
40   Возвращает PinnedHandle->GetValue(OutValue)
43 Возвращает FPropertyAccess::Fail
```

<a id="sym-1162399"></a>

## FTrackedVector4PropertyHandle::IsSettingValue

Source/Runtime/AdvancedWidgets/Private/Util/TrackedVector4PropertyHandle.cpp, строка 46 · function

```
bool FTrackedVector4PropertyHandle::IsSettingValue() const
```

AST · строки 46–49

```
48 Возвращает bIsSettingValue
```

<a id="sym-1162400"></a>

## FTrackedVector4PropertyHandle::IsValidHandle

Source/Runtime/AdvancedWidgets/Private/Util/TrackedVector4PropertyHandle.cpp, строка 51 · function

```
bool FTrackedVector4PropertyHandle::IsValidHandle() const
```

AST · строки 51–59

```
53 Если (TSharedPtr<IPropertyHandle> PinnedHandle = Handle.Pin())
55   Возвращает PinnedHandle->IsValidHandle()
58 Возвращает false
```

<a id="sym-1162401"></a>

## UE::ColorGrading::SColorGradingComponentSpinBox::~SColorGradingComponentSpinBox

Source/Runtime/AdvancedWidgets/Private/Widgets/ColorGrading/SColorGradingComponentSpinBox.cpp, строка 10 · function

```
UE::ColorGrading::SColorGradingComponentSpinBox::~SColorGradingComponentSpinBox()
```

AST · строки 10–16

```
12 Если (bDragging || PointerDraggingSliderIndex != INDEX_NONE)
14   Вызывает CancelMouseCapture()
```

<a id="sym-1162402"></a>

## UE::ColorGrading::SColorGradingComponentSpinBox::Construct

Source/Runtime/AdvancedWidgets/Private/Widgets/ColorGrading/SColorGradingComponentSpinBox.cpp, строка 18 · function

```
void UE::ColorGrading::SColorGradingComponentSpinBox::Construct(const FArguments & InArgs)
```

AST · строки 18–85

```
20 Вызывает check(InArgs._Style)
22 Записывает в Style значение InArgs._Style
23 Записывает в Component значение InArgs._Component
24 Записывает в ColorGradingMode значение InArgs._ColorGradingMode
25 Записывает в bAllowSpin значение InArgs._AllowSpin
27 Записывает в Interface значение InArgs._TypeInterface.IsValid() ? InArgs._TypeInterface : MakeShareable(new TDefaultNumericTypeInterface<float>)
29 Записывает в ValueAttribute значение InArgs._Value
30 Записывает в OnValueChanged значение InArgs._OnValueChanged
31 Записывает в OnBeginSliderMovement значение InArgs._OnBeginSliderMovement
32 Записывает в OnEndSliderMovement значение InArgs._OnEndSliderMovement
33 Записывает в OnQueryCurrentColor значение InArgs._OnQueryCurrentColor
35 Записывает в MinValue значение InArgs._MinValue
36 Записывает в MaxValue значение InArgs._MaxValue
37 Записывает в MinSliderValue значение (InArgs._MinSliderValue.Get().IsSet()) ? InArgs._MinSliderValue : MinValue
38 Записывает в MaxSliderValue значение (InArgs._MaxSliderValue.Get().IsSet()) ? InArgs._MaxSliderValue : MaxValue
40 Записывает в AlwaysUsesDeltaSnap значение InArgs._AlwaysUsesDeltaSnap
42 Записывает в SupportDynamicSliderMaxValue значение InArgs._SupportDynamicSliderMaxValue
43 Записывает в SupportDynamicSliderMinValue значение InArgs._SupportDynamicSliderMinValue
44 Записывает в OnDynamicSliderMaxValueChanged значение InArgs._OnDynamicSliderMaxValueChanged
45 Записывает в OnDynamicSliderMinValueChanged значение InArgs._OnDynamicSliderMinValueChanged
47 Записывает в CachedExternalValue значение ValueAttribute.Get()
49 Записывает в InternalValue значение (double)CachedExternalValue
51 Если (SupportDynamicSliderMaxValue.Get() && CachedExternalValue > GetMaxSliderValue())
53   Вызывает ApplySliderMaxValueChanged(float(CachedExternalValue - GetMaxSliderValue()), true)
55 Иначе
55   Если (SupportDynamicSliderMinValue.Get() && CachedExternalValue < GetMinSliderValue())
57     Вызывает ApplySliderMinValueChanged(float(CachedExternalValue - GetMinSliderValue()), true)
60 Вызывает UpdateIsSpinRangeUnlimited()
62 Записывает в SliderExponent значение InArgs._SliderExponent
64 Записывает в SliderExponentNeutralValue значение InArgs._SliderExponentNeutralValue
66 Записывает в DistanceDragged значение 0.0f
67 Записывает в PreDragValue значение float()
69 Записывает в Delta значение InArgs._Delta
70 Записывает в ShiftMultiplier значение InArgs._ShiftMultiplier
71 Записывает в CtrlMultiplier значение InArgs._CtrlMultiplier
72 Записывает в Sensitivity значение InArgs._Sensitivity
73 Записывает в LinearDeltaSensitivity значение InArgs._LinearDeltaSensitivity
75 Записывает в BorderHoveredBrush значение &InArgs._Style->HoveredBorderBrush
76 Записывает в BorderBrush значение &InArgs._Style->BorderBrush
77 Записывает в BorderActiveBrush значение InArgs._Style->ActiveBorderBrush.IsSet() ? &InArgs._Style->ActiveBorderBrush : BorderHoveredBrush
78 Записывает в SelectorBrush значение &InArgs._Style->SelectorBrush
79 Записывает в SelectorWidth значение &InArgs._Style->SelectorWidth
81 Записывает в bDragging значение false
82 Записывает в PointerDraggingSliderIndex значение INDEX_NONE
84 Записывает в bIsTextChanging значение false
```

<a id="sym-1162403"></a>

## UE::ColorGrading::SColorGradingComponentSpinBox::OnPaint

Source/Runtime/AdvancedWidgets/Private/Widgets/ColorGrading/SColorGradingComponentSpinBox.cpp, строка 87 · function

```
int32 UE::ColorGrading::SColorGradingComponentSpinBox::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 87–180

```
89 Объявляет — const bool bEnabled = ShouldBeEnabled(bParentEnabled);
90 Объявляет — const ESlateDrawEffect DrawEffects = (bEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect);
92 Объявляет — const bool bActiveFeedback = bDragging;
94 Объявляет — const FSlateBrush* BorderImage = bActiveFeedback ? BorderActiveBrush : (IsHovered() && bAllowSpin) ? BorderHoveredBrush : BorderBrush;
100 Объявляет — const TArray<FLinearColor> Colors = GetGradientColors();
101 Объявляет — int32 NumColors = Colors.Num();
103 Если (NumColors > 1)
105   Объявляет — TArray<FSlateGradientStop> GradientStops;
107   Цикл — for (int32 ColorIndex = 0; ColorIndex < NumColors; ++ColorIndex)
109     Вызывает GradientStops.Add(FSlateGradientStop(AllottedGeometry.GetLocalSize() * (float(ColorIndex) / (NumColors - 1)), Colors[ColorIndex]))
112   Вызывает FSlateDrawElement::MakeGradient( OutDrawElements, LayerId++, AllottedGeometry.ToPaintGeometry(), GradientStops, EOrientation::Orient_Vertical, DrawEffects | ESlateDrawEffect::NoGamma, // Gradient colors are in linear space, so disable gamma to let them blend properly FVector4f(BorderBrush->OutlineSettings.CornerRadii) )
125 Если (bAllowSpin)
127   Объявляет — const float SelectorLayer = LayerId++;
128   Объявляет — const float Value = ValueAttribute.Get();
130   Объявляет — float FractionFilled = Fraction((double)Value, (double)GetMinSliderValue(), (double)GetMaxSliderValue());
131   Объявляет — const float CachedSliderExponent = SliderExponent.Get();
132   Если (!FMath::IsNearlyEqual(CachedSliderExponent, 1.f))
134     Если (SliderExponentNeutralValue.IsSet() && SliderExponentNeutralValue.Get() > GetMinSliderValue() && SliderExponentNeutralValue.Get() < GetMaxSliderValue())
137       Объявляет — float StartFractionFilled = Fraction((double)SliderExponentNeutralValue.Get(), (double)GetMinSliderValue(), (double)GetMaxSliderValue());
138       Записывает в FractionFilled значение SpinBoxComputeExponentSliderFraction(FractionFilled, StartFractionFilled, CachedSliderExponent)
140     Иначе
142       Записывает в FractionFilled значение 1.0f - FMath::Pow(1.0f - FractionFilled, CachedSliderExponent)
146   Объявляет — const FVector2f AllottedGeometrySize = AllottedGeometry.GetLocalSize();
147   Объявляет — const FVector2f SelectorSize(*SelectorWidth, AllottedGeometrySize.Y - (BorderBrush->OutlineSettings.Width * 2));
148   Объявляет — const float SelectorRange = AllottedGeometrySize.X - SelectorSize.X;
150   Объявляет — const FVector2f SelectorOffset( SelectorRange * FractionFilled, 1.0f );
156   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, SelectorLayer, AllottedGeometry.ToPaintGeometry( SelectorSize, FSlateLayoutTransform(SelectorOffset) ), SelectorBrush, DrawEffects, SelectorBrush->GetTint(InWidgetStyle) * InWidgetStyle.GetColorAndOpacityTint() )
170 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId++, AllottedGeometry.ToPaintGeometry(), BorderImage, DrawEffects, BorderImage->GetTint(InWidgetStyle) * InWidgetStyle.GetColorAndOpacityTint() )
179 Возвращает LayerId
```

<a id="sym-1162404"></a>

## UE::ColorGrading::SColorGradingComponentSpinBox::CommitWithMultiplier

Source/Runtime/AdvancedWidgets/Private/Widgets/ColorGrading/SColorGradingComponentSpinBox.cpp, строка 182 · function

```
const bool UE::ColorGrading::SColorGradingComponentSpinBox::CommitWithMultiplier(const FPointerEvent & MouseEvent)
```

AST · строки 182–185

```
184 Возвращает MouseEvent.IsShiftDown() || MouseEvent.IsControlDown()
```

<a id="sym-1162405"></a>

## UE::ColorGrading::SColorGradingComponentSpinBox::OnMouseButtonDown

Source/Runtime/AdvancedWidgets/Private/Widgets/ColorGrading/SColorGradingComponentSpinBox.cpp, строка 187 · function

```
FReply UE::ColorGrading::SColorGradingComponentSpinBox::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 187–206

```
189 Если (bAllowSpin && MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton && PointerDraggingSliderIndex == INDEX_NONE)
191   Записывает в DistanceDragged значение 0.f
192   Записывает в PreDragValue значение ValueAttribute.Get()
193   Записывает в InternalValue значение (double)PreDragValue
194   Записывает в PointerDraggingSliderIndex значение MouseEvent.GetPointerIndex()
195   Записывает в CachedMousePosition значение MouseEvent.GetScreenSpacePosition().IntPoint()
197   Объявляет — FReply ReturnReply = FReply::Handled().CaptureMouse(SharedThis(this)).UseHighPrecisionMouseMovement(SharedThis(this)).SetUserFocus(SharedThis(this), EFocusCause::Mouse);
198   Если (bPreventThrottling)
200     Вызывает ReturnReply.PreventThrottling()
202   Возвращает ReturnReply
205 Возвращает FReply::Unhandled()
```

<a id="sym-1162406"></a>

## UE::ColorGrading::SColorGradingComponentSpinBox::OnMouseButtonUp

Source/Runtime/AdvancedWidgets/Private/Widgets/ColorGrading/SColorGradingComponentSpinBox.cpp, строка 208 · function

```
FReply UE::ColorGrading::SColorGradingComponentSpinBox::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 208–247

```
210 Если (bAllowSpin && MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton && PointerDraggingSliderIndex == MouseEvent.GetPointerIndex())
212   Если (!this->HasMouseCapture())
215     Записывает в bDragging значение false
216     Записывает в PointerDraggingSliderIndex значение INDEX_NONE
218     Возвращает FReply::Unhandled()
221   Если (bDragging)
223     Объявляет — float CurrentDelta = Delta.Get();
224     Если (CurrentDelta != float() && !CommitWithMultiplier(MouseEvent))
226       Записывает в InternalValue значение FMath::GridSnap(InternalValue, (double)CurrentDelta)
229     Объявляет — const float CurrentValue = RoundIfIntegerValue(InternalValue);
230     Вызывает NotifyValueCommitted(CurrentValue)
233   Записывает в bDragging значение false
234   Записывает в PointerDraggingSliderIndex значение INDEX_NONE
236   Объявляет — FReply Reply = FReply::Handled().ReleaseMouseCapture();
238   Если (!MouseEvent.IsTouchEvent())
240     Вызывает Reply.SetMousePos(CachedMousePosition)
243   Возвращает Reply
246 Возвращает FReply::Unhandled()
```

<a id="sym-1162407"></a>

## UE::ColorGrading::SColorGradingComponentSpinBox::ApplySliderMaxValueChanged

Source/Runtime/AdvancedWidgets/Private/Widgets/ColorGrading/SColorGradingComponentSpinBox.cpp, строка 249 · function

```
void UE::ColorGrading::SColorGradingComponentSpinBox::ApplySliderMaxValueChanged(float SliderDeltaToAdd,bool UpdateOnlyIfHigher)
```

AST · строки 249–274

```
251 Вызывает check(SupportDynamicSliderMaxValue.Get())
253 Объявляет — float NewMaxSliderValue = std::numeric_limits<float>::min();
255 Если (MaxSliderValue.IsSet() && MaxSliderValue.Get().IsSet())
257   Записывает в NewMaxSliderValue значение GetMaxSliderValue()
259   Если ((NewMaxSliderValue + (float)SliderDeltaToAdd > GetMaxSliderValue() && UpdateOnlyIfHigher) || !UpdateOnlyIfHigher)
261     Обновляет NewMaxSliderValue операцией += с (float)SliderDeltaToAdd
263     Если (!MaxSliderValue.IsBound())
265       Вызывает SetMaxSliderValue(NewMaxSliderValue)
270 Если (OnDynamicSliderMaxValueChanged.IsBound())
272   Вызывает OnDynamicSliderMaxValueChanged.Execute(NewMaxSliderValue, TWeakPtr<SWidget>(AsShared()), true, UpdateOnlyIfHigher)
```

<a id="sym-1162408"></a>

## UE::ColorGrading::SColorGradingComponentSpinBox::ApplySliderMinValueChanged

Source/Runtime/AdvancedWidgets/Private/Widgets/ColorGrading/SColorGradingComponentSpinBox.cpp, строка 276 · function

```
void UE::ColorGrading::SColorGradingComponentSpinBox::ApplySliderMinValueChanged(float SliderDeltaToAdd,bool UpdateOnlyIfLower)
```

AST · строки 276–301

```
278 Вызывает check(SupportDynamicSliderMaxValue.Get())
280 Объявляет — float NewMinSliderValue = std::numeric_limits<float>::min();
282 Если (MinSliderValue.IsSet() && MinSliderValue.Get().IsSet())
284   Записывает в NewMinSliderValue значение GetMinSliderValue()
286   Если ((NewMinSliderValue + (float)SliderDeltaToAdd < GetMinSliderValue() && UpdateOnlyIfLower) || !UpdateOnlyIfLower)
288     Обновляет NewMinSliderValue операцией += с (float)SliderDeltaToAdd
290     Если (!MinSliderValue.IsBound())
292       Вызывает SetMinSliderValue(NewMinSliderValue)
297 Если (OnDynamicSliderMinValueChanged.IsBound())
299   Вызывает OnDynamicSliderMinValueChanged.Execute(NewMinSliderValue, TWeakPtr<SWidget>(AsShared()), true, UpdateOnlyIfLower)
```

<a id="sym-1162409"></a>

## UE::ColorGrading::SColorGradingComponentSpinBox::OnMouseMove

Source/Runtime/AdvancedWidgets/Private/Widgets/ColorGrading/SColorGradingComponentSpinBox.cpp, строка 311 · function

```
FReply UE::ColorGrading::SColorGradingComponentSpinBox::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 311–454

```
313 Если (bAllowSpin && PointerDraggingSliderIndex == MouseEvent.GetPointerIndex())
315   Если (!this->HasMouseCapture())
318     Записывает в bDragging значение false
319     Записывает в PointerDraggingSliderIndex значение INDEX_NONE
321     Возвращает FReply::Unhandled()
324   Если (!bDragging)
326     Обновляет DistanceDragged операцией += с (float)FMath::Abs(MouseEvent.GetCursorDelta().X)
327     Если (DistanceDragged > FSlateApplication::Get().GetDragTriggerDistance())
329       Записывает в bDragging значение true
330       Вызывает OnBeginSliderMovement.ExecuteIfBound()
334     Записывает в CachedMousePosition значение MouseEvent.GetScreenSpacePosition().IntPoint()
336   Иначе
338     Объявляет — double NewValue = 0.0;
343     Объявляет — const float MinSliderWidth = 100.f;
344     Объявляет — float SliderWidthInSlateUnits = FMath::Max((float)MyGeometry.GetDrawSize().X, MinSliderWidth);
346     Если (MouseEvent.IsAltDown())
348       Объявляет — float DeltaToAdd = (float)MouseEvent.GetCursorDelta().X / SliderWidthInSlateUnits;
350       Если (SupportDynamicSliderMaxValue.Get() && (float)InternalValue == GetMaxSliderValue())
352         Вызывает ApplySliderMaxValueChanged(DeltaToAdd, false)
354       Иначе
354         Если (SupportDynamicSliderMinValue.Get() && (float)InternalValue == GetMinSliderValue())
356           Вызывает ApplySliderMinValueChanged(DeltaToAdd, false)
360     Объявляет — ECommitMethod CommitMethod = CommittedViaSpin;
362     Объявляет — double Step = 0.1;
364     Если (MouseEvent.IsControlDown())
366       Обновляет Step операцией *= с CtrlMultiplier.Get()
367       Записывает в CommitMethod значение CommittedViaSpinMultiplier
369     Иначе
369       Если (MouseEvent.IsShiftDown())
371         Обновляет Step операцией *= с ShiftMultiplier.Get()
372         Записывает в CommitMethod значение CommittedViaSpinMultiplier
375     Объявляет — const float MouseXMovement = MouseEvent.GetCursorDelta().X * Sensitivity.Get(1.f);
378     Если (!bUnlimitedSpinRange)
380       Объявляет — bool HasValidExponentNeutralValue = SliderExponentNeutralValue.IsSet() && SliderExponentNeutralValue.Get() > GetMinSliderValue() && SliderExponentNeutralValue.Get() < GetMaxSliderValue();
382       Объявляет — const float CachedSliderExponent = SliderExponent.Get();
384       Объявляет — float FractionFilled = Fraction(InternalValue, (double)GetMinSliderValue(), (double)GetMaxSliderValue());
386       Если (!FMath::IsNearlyEqual(CachedSliderExponent, 1.0f))
388         Если (HasValidExponentNeutralValue)
391           Объявляет — float StartFractionFilled = Fraction((double)SliderExponentNeutralValue.Get(), (double)GetMinSliderValue(), (double)GetMaxSliderValue());
392           Записывает в FractionFilled значение SpinBoxComputeExponentSliderFraction(FractionFilled, StartFractionFilled, CachedSliderExponent)
394         Иначе
396           Записывает в FractionFilled значение 1.0f - FMath::Pow(1.0f - FractionFilled, CachedSliderExponent)
399       Обновляет FractionFilled операцией *= с SliderWidthInSlateUnits
402       Обновляет FractionFilled операцией += с (float)(MouseXMovement * Step)
405       Записывает в FractionFilled значение FMath::Clamp(FractionFilled, 0.0f, SliderWidthInSlateUnits)
408       Объявляет — float Percent = FMath::Clamp(FractionFilled / SliderWidthInSlateUnits, 0.0f, 1.0f);
409       Если (!FMath::IsNearlyEqual(CachedSliderExponent, 1.0f))
412         Если (HasValidExponentNeutralValue)
415           Объявляет — float StartFractionFilled = Fraction(SliderExponentNeutralValue.Get(), GetMinSliderValue(), GetMaxSliderValue());
416           Записывает в Percent значение SpinBoxComputeExponentSliderFraction(Percent, StartFractionFilled, 1.0f / CachedSliderExponent)
418         Иначе
420           Записывает в Percent значение 1.0f - FMath::Pow(1.0f - Percent, 1.0f / CachedSliderExponent)
426       Записывает в NewValue значение FMath::LerpStable<double>((double)GetMinSliderValue(), (double)GetMaxSliderValue(), Percent)
428     Иначе
431       Объявляет — const double Sign = MouseXMovement ? 1.0 : -1.0;
433       Если (LinearDeltaSensitivity.IsSet() && LinearDeltaSensitivity.Get() != 0 && Delta.IsSet() && Delta.Get() > 0)
435         Объявляет — const double MouseDelta = FMath::Abs(MouseXMovement / (float)LinearDeltaSensitivity.Get());
436         Записывает в NewValue значение InternalValue + (Sign * MouseDelta * FMath::Pow((double)Delta.Get(), (double)SliderExponent.Get())) * Step
438       Иначе
440         Объявляет — const double MouseDelta = FMath::Abs(MouseXMovement / SliderWidthInSlateUnits);
441         Объявляет — const double CurrentValue = FMath::Clamp<double>(FMath::Abs(InternalValue), 1.0, (double)std::numeric_limits<float>::max());
442         Записывает в NewValue значение InternalValue + (Sign * MouseDelta * FMath::Pow((double)CurrentValue, (double)SliderExponent.Get())) * Step
446     Объявляет — float RoundedNewValue = RoundIfIntegerValue(NewValue);
447     Вызывает CommitValue(RoundedNewValue, NewValue, CommitMethod, ETextCommit::OnEnter)
450   Возвращает FReply::Handled()
453 Возвращает FReply::Unhandled()
```

<a id="sym-1162410"></a>

## UE::ColorGrading::SColorGradingComponentSpinBox::OnCursorQuery

Source/Runtime/AdvancedWidgets/Private/Widgets/ColorGrading/SColorGradingComponentSpinBox.cpp, строка 456 · function

```
FCursorReply UE::ColorGrading::SColorGradingComponentSpinBox::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

AST · строки 456–466

```
458 Если (!bAllowSpin)
460   Возвращает FCursorReply::Cursor(EMouseCursor::Default)
463 Возвращает bDragging ? FCursorReply::Cursor(EMouseCursor::None) : FCursorReply::Cursor(EMouseCursor::ResizeLeftRight)
```

<a id="sym-1162411"></a>

## UE::ColorGrading::SColorGradingComponentSpinBox::CommitValue

Source/Runtime/AdvancedWidgets/Private/Widgets/ColorGrading/SColorGradingComponentSpinBox.cpp, строка 468 · function

```
void UE::ColorGrading::SColorGradingComponentSpinBox::CommitValue(float NewValue,double NewSpinValue,ECommitMethod CommitMethod,ETextCommit::Type OriginalCommitInfo)
```

AST · строки 468–551

```
470 Если (!bAllowSpin)
472   Завершает вызов без значения
475 Если (CommitMethod == CommittedViaSpin)
477   Объявляет — const float LocalMinSliderValue = GetMinSliderValue();
478   Объявляет — const float LocalMaxSliderValue = GetMaxSliderValue();
479   Записывает в NewValue значение FMath::Clamp<float>(NewValue, LocalMinSliderValue, LocalMaxSliderValue)
480   Записывает в NewSpinValue значение FMath::Clamp<double>(NewSpinValue, (double)LocalMinSliderValue, (double)LocalMaxSliderValue)
484 Объявляет — const float LocalMinValue = GetMinValue();
485 Объявляет — const float LocalMaxValue = GetMaxValue();
486 Записывает в NewValue значение FMath::Clamp<float>(NewValue, LocalMinValue, LocalMaxValue)
487 Записывает в NewSpinValue значение FMath::Clamp<double>(NewSpinValue, (double)LocalMinValue, (double)LocalMaxValue)
490 Если (!ValueAttribute.IsBound())
492   Вызывает ValueAttribute.Set(NewValue)
496 Если (CommitMethod == CommittedViaSpin)
498   Объявляет — const float CurrentValue = ValueAttribute.Get();
500   Если (CurrentValue != CachedExternalValue)
502     Записывает в NewValue значение CurrentValue
503     Записывает в NewSpinValue значение (double)CurrentValue
508 Записывает в InternalValue значение NewSpinValue
510 Объявляет — const bool bAlwaysUsesDeltaSnap = GetAlwaysUsesDeltaSnap();
512 Если (CommitMethod == CommittedViaSpin || bAlwaysUsesDeltaSnap)
514   Объявляет — float CurrentDelta = Delta.Get();
515   Если (CurrentDelta != float())
517     Записывает в NewValue значение FMath::GridSnap<float>(NewValue, CurrentDelta)
522 Если (SupportDynamicSliderMaxValue.Get() && ValueAttribute.Get() > GetMaxSliderValue())
524   Вызывает ApplySliderMaxValueChanged(float(ValueAttribute.Get() - GetMaxSliderValue()), true)
526 Иначе
526   Если (SupportDynamicSliderMinValue.Get() && ValueAttribute.Get() < GetMinSliderValue())
528     Вызывает ApplySliderMinValueChanged(float(ValueAttribute.Get() - GetMinSliderValue()), true)
531 Вызывает OnValueChanged.ExecuteIfBound(NewValue)
533 Если (!ValueAttribute.IsBound())
535   Вызывает ValueAttribute.Set(NewValue)
539 Объявляет — const float CurrentValue = ValueAttribute.Get();
540 Если (CachedExternalValue != CurrentValue)
542   Записывает в CachedExternalValue значение ValueAttribute.Get()
546 Если (!this->HasMouseCapture())
548   Записывает в bDragging значение false
549   Записывает в PointerDraggingSliderIndex значение INDEX_NONE
```

<a id="sym-1162412"></a>

## UE::ColorGrading::SColorGradingComponentSpinBox::NotifyValueCommitted

Source/Runtime/AdvancedWidgets/Private/Widgets/ColorGrading/SColorGradingComponentSpinBox.cpp, строка 553 · function

```
void UE::ColorGrading::SColorGradingComponentSpinBox::NotifyValueCommitted(float CurrentValue) const
```

Передаёт управление OnEndSliderMovement.ExecuteIfBound с аргументами CurrentValue. Сам вызов записан как отдельная инструкция.

AST · строки 553–558

```
557 Вызывает OnEndSliderMovement.ExecuteIfBound(CurrentValue)
```

<a id="sym-1162413"></a>

## UE::ColorGrading::SColorGradingComponentSpinBox::Fraction

Source/Runtime/AdvancedWidgets/Private/Widgets/ColorGrading/SColorGradingComponentSpinBox.cpp, строка 560 · function

```
float UE::ColorGrading::SColorGradingComponentSpinBox::Fraction(double InValue,double InMinValue,double InMaxValue)
```

AST · строки 560–567

```
562 Объявляет — const double HalfMax = InMaxValue * 0.5;
563 Объявляет — const double HalfMin = InMinValue * 0.5;
564 Объявляет — const double HalfVal = InValue * 0.5;
566 Возвращает (float)FMath::Clamp((HalfVal - HalfMin) / (HalfMax - HalfMin), 0.0, 1.0)
```

<a id="sym-1162414"></a>

## UE::ColorGrading::SColorGradingComponentSpinBox::GetHueGradientColors

Source/Runtime/AdvancedWidgets/Private/Widgets/ColorGrading/SColorGradingComponentSpinBox.cpp, строка 569 · function

```
const TArray<FLinearColor> & UE::ColorGrading::SColorGradingComponentSpinBox::GetHueGradientColors()
```

Границы Ctags · строки 569–580

```
571 Если (HueGradientColors.IsEmpty())
573   Цикл — for (int32 i = 0; i < 7; ++i)
575     Вызывает HueGradientColors.Add(FLinearColor((i % 6) * 60.f, 1.f, 1.f).HSVToLinearRGB())
579 Возвращает HueGradientColors
```

<a id="sym-1162415"></a>

## UE::ColorGrading::SColorGradingComponentSpinBox::RoundIfIntegerValue

Source/Runtime/AdvancedWidgets/Private/Widgets/ColorGrading/SColorGradingComponentSpinBox.cpp, строка 582 · function

```
float UE::ColorGrading::SColorGradingComponentSpinBox::RoundIfIntegerValue(double ValueToRound) const
```

AST · строки 582–598

```
584 Объявляет — constexpr bool bIsIntegral = TIsIntegral<float>::Value;
585 Объявляет — constexpr bool bCanBeRepresentedInDouble = std::numeric_limits<double>::digits >= std::numeric_limits<float>::digits;
586 Если (bIsIntegral && !bCanBeRepresentedInDouble)
588   Возвращает (float)FMath::Clamp<double>(FMath::FloorToDouble(ValueToRound + 0.5), -1.0 * (double)(1ll << std::numeric_limits<double>::digits), (double)(1ll << std::numeric_limits<double>::digits))
590 Иначе
590   Если (bIsIntegral)
592     Возвращает (float)FMath::Clamp<double>(FMath::FloorToDouble(ValueToRound + 0.5), (double)std::numeric_limits<float>::lowest(), (double)std::numeric_limits<float>::max())
594   Иначе
596     Возвращает (float)FMath::Clamp<double>(ValueToRound, (double)std::numeric_limits<float>::lowest(), (double)std::numeric_limits<float>::max())
```

<a id="sym-1162416"></a>

## UE::ColorGrading::SColorGradingComponentSpinBox::CancelMouseCapture

Source/Runtime/AdvancedWidgets/Private/Widgets/ColorGrading/SColorGradingComponentSpinBox.cpp, строка 600 · function

```
void UE::ColorGrading::SColorGradingComponentSpinBox::CancelMouseCapture()
```

AST · строки 600–607

```
602 Записывает в bDragging значение false
603 Записывает в PointerDraggingSliderIndex значение INDEX_NONE
605 Записывает в InternalValue значение (double)PreDragValue
606 Вызывает NotifyValueCommitted(PreDragValue)
```

<a id="sym-1162417"></a>

## UE::ColorGrading::SColorGradingComponentSpinBox::GetGradientColors

Source/Runtime/AdvancedWidgets/Private/Widgets/ColorGrading/SColorGradingComponentSpinBox.cpp, строка 609 · function

```
TArray<FLinearColor> UE::ColorGrading::SColorGradingComponentSpinBox::GetGradientColors() const
```

AST · строки 609–705

```
611 Объявляет — const EColorGradingComponent DisplayedComponent = Component.Get();
612 Объявляет — const bool bIsOffset = ColorGradingMode.Get() == EColorGradingModes::Offset;
615 Выбор ветви — switch (DisplayedComponent)
617   Ветка EColorGradingComponent::Red
618     Если (bIsOffset)
620       Возвращает { FLinearColor(0, 1, 1, 1), FLinearColor::Black, FLinearColor::Red }
628     Возвращает { FLinearColor::Black, FLinearColor::Red }
634   Ветка EColorGradingComponent::Green
635     Если (bIsOffset)
637       Возвращает { FLinearColor(1, 0, 1, 1), FLinearColor::Black, FLinearColor::Green }
645     Возвращает { FLinearColor::Black, FLinearColor::Green }
651   Ветка EColorGradingComponent::Blue
652     Если (bIsOffset)
654       Возвращает { FLinearColor(1, 1, 0, 1), FLinearColor::Black, FLinearColor::Blue }
662     Возвращает { FLinearColor::Black, FLinearColor::Blue }
668   Ветка EColorGradingComponent::Luminance
670     Объявляет — const FLinearColor RGBColor = bIsOffset ? FLinearColor::White : GetCurrentRGBColor();
671     Возвращает { FLinearColor::Black, RGBColor }
678   Ветка EColorGradingComponent::Hue
679     Возвращает GetHueGradientColors()
681   Ветка EColorGradingComponent::Saturation
683     Объявляет — const FLinearColor HSVColor = GetCurrentHSVColor();
684     Возвращает { FLinearColor(HSVColor.R, 0.f, HSVColor.B).HSVToLinearRGB(), FLinearColor(HSVColor.R, 0.5f, HSVColor.B).HSVToLinearRGB(), FLinearColor(HSVColor.R, 1.f, HSVColor.B).HSVToLinearRGB() }
692   Ветка EColorGradingComponent::Value
694     Объявляет — const FLinearColor HSVColor = GetCurrentHSVColor();
695     Возвращает { FLinearColor(HSVColor.R, HSVColor.G, 0.f).HSVToLinearRGB(), FLinearColor(HSVColor.R, HSVColor.G, 1.f).HSVToLinearRGB(), FLinearColor(HSVColor.R, HSVColor.G, 2.f).HSVToLinearRGB() }
704 Возвращает TArray<FLinearColor>()
```

<a id="sym-1162418"></a>

## UE::ColorGrading::SColorGradingComponentSpinBox::GetCurrentRGBColor

Source/Runtime/AdvancedWidgets/Private/Widgets/ColorGrading/SColorGradingComponentSpinBox.cpp, строка 707 · function

```
FLinearColor UE::ColorGrading::SColorGradingComponentSpinBox::GetCurrentRGBColor() const
```

AST · строки 707–721

```
709 Если (OnQueryCurrentColor.IsBound())
711   Объявляет — FVector4 ColorComponents;
712   Вызывает OnQueryCurrentColor.Execute(ColorComponents)
715   Записывает в ColorComponents.W значение 1
717   Возвращает FLinearColor(ColorComponents)
720 Возвращает FLinearColor::White
```

<a id="sym-1162419"></a>

## UE::ColorGrading::SColorGradingComponentSpinBox::GetCurrentHSVColor

Source/Runtime/AdvancedWidgets/Private/Widgets/ColorGrading/SColorGradingComponentSpinBox.cpp, строка 723 · function

```
FLinearColor UE::ColorGrading::SColorGradingComponentSpinBox::GetCurrentHSVColor() const
```

AST · строки 723–726

```
725 Возвращает GetCurrentRGBColor().LinearRGBToHSV()
```

<a id="sym-1162420"></a>

## UE::ColorGrading::SColorGradingComponentSpinBox::DECLARE_DELEGATE_OneParam

Source/Runtime/AdvancedWidgets/Private/Widgets/ColorGrading/SColorGradingComponentSpinBox.h, строка 32 · prototype

```
UE::ColorGrading::SColorGradingComponentSpinBox::DECLARE_DELEGATE_OneParam(FOnValueChanged,float)
```

Явное объявление · строки 32–32

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnValueChanged,float). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1162421"></a>

## UE::ColorGrading::SColorGradingComponentSpinBox::DECLARE_DELEGATE_FourParams

Source/Runtime/AdvancedWidgets/Private/Widgets/ColorGrading/SColorGradingComponentSpinBox.h, строка 35 · prototype

```
UE::ColorGrading::SColorGradingComponentSpinBox::DECLARE_DELEGATE_FourParams(FOnDynamicSliderMinMaxValueChanged,float,TWeakPtr<SWidget>,bool,bool)
```

Явное объявление · строки 35–35

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnDynamicSliderMinMaxValueChanged,float,TWeakPtr<SWidget>,bool,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:75  UE_PRIVATE_DECLARE_DELEGATE( DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-1162422"></a>

## UE::ColorGrading::SColorGradingComponentSpinBox::SLATE_BEGIN_ARGS

Source/Runtime/AdvancedWidgets/Private/Widgets/ColorGrading/SColorGradingComponentSpinBox.h, строка 37 · function

```
UE::ColorGrading::SColorGradingComponentSpinBox::SLATE_BEGIN_ARGS(SColorGradingComponentSpinBox)
```

AST · строки 37–54

```
38 Инициализирует — : _Style(&UE::AdvancedWidgets::FAdvancedWidgetsStyle::Get().GetWidgetStyle<FColorGradingSpinBoxStyle>("ColorGradingSpinBox")) , _Value(0) , _Component(EColorGradingComponent::Red) , _ColorGradingMode(EColorGradingModes::Invalid) , _MinValue(0) , _MaxValue(2) , _Delta(0) , _ShiftMultiplier(10.f) , _CtrlMultiplier(0.1f) , _Sensitivity(1.0f) , _SupportDynamicSliderMaxValue(false) , _SupportDynamicSliderMinValue(false) , _SliderExponent(1.f) , _OnValueChanged() , _OnQueryCurrentColor() , _AllowSpin(true)
54 Пустое тело функции.
```

<a id="sym-1162423"></a>

## UE::ColorGrading::SColorGradingComponentSpinBox::SLATE_STYLE_ARGUMENT

Source/Runtime/AdvancedWidgets/Private/Widgets/ColorGrading/SColorGradingComponentSpinBox.h, строка 57 · prototype

```
UE::ColorGrading::SColorGradingComponentSpinBox::SLATE_STYLE_ARGUMENT(FColorGradingSpinBoxStyle,Style)
```

[Одноимённые определения макроса](macros.md#macro-1818)

Комментарий исходника

```
The style used to draw this spinbox
```

<a id="sym-1162424"></a>

## UE::ColorGrading::SColorGradingComponentSpinBox::~SColorGradingComponentSpinBox

Source/Runtime/AdvancedWidgets/Private/Widgets/ColorGrading/SColorGradingComponentSpinBox.h, строка 116 · prototype

```
UE::ColorGrading::SColorGradingComponentSpinBox::~SColorGradingComponentSpinBox()
```

[Разбор связанной реализации](symbols-1163.md#sym-1162401)

<a id="sym-1162425"></a>

## UE::ColorGrading::SColorGradingComponentSpinBox::Construct

Source/Runtime/AdvancedWidgets/Private/Widgets/ColorGrading/SColorGradingComponentSpinBox.h, строка 123 · prototype

```
void UE::ColorGrading::SColorGradingComponentSpinBox::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162402)

Комментарий исходника

```
Construct the widget

@param InArgs   A declaration from which to construct the widget
```

<a id="sym-1162426"></a>

## UE::ColorGrading::SColorGradingComponentSpinBox::OnPaint

Source/Runtime/AdvancedWidgets/Private/Widgets/ColorGrading/SColorGradingComponentSpinBox.h, строка 125 · prototype

```
int32 UE::ColorGrading::SColorGradingComponentSpinBox::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1163.md#sym-1162403)

<a id="sym-1162427"></a>

## UE::ColorGrading::SColorGradingComponentSpinBox::CommitWithMultiplier

Source/Runtime/AdvancedWidgets/Private/Widgets/ColorGrading/SColorGradingComponentSpinBox.h, строка 127 · prototype

```
const bool UE::ColorGrading::SColorGradingComponentSpinBox::CommitWithMultiplier(const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162404)

<a id="sym-1162428"></a>

## UE::ColorGrading::SColorGradingComponentSpinBox::OnMouseButtonDown

Source/Runtime/AdvancedWidgets/Private/Widgets/ColorGrading/SColorGradingComponentSpinBox.h, строка 136 · prototype

```
FReply UE::ColorGrading::SColorGradingComponentSpinBox::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162405)

Комментарий исходника

```
The system calls this method to notify the widget that a mouse button was pressed within it. This event is bubbled.

@param MyGeometry The Geometry of the widget receiving the event
@param MouseEvent Information about the input event
@return Whether the event was handled along with possible requests for the system to take action.
```

<a id="sym-1162429"></a>

## UE::ColorGrading::SColorGradingComponentSpinBox::OnMouseButtonUp

Source/Runtime/AdvancedWidgets/Private/Widgets/ColorGrading/SColorGradingComponentSpinBox.h, строка 145 · prototype

```
FReply UE::ColorGrading::SColorGradingComponentSpinBox::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162406)

Комментарий исходника

```
The system calls this method to notify the widget that a mouse button was release within it. This event is bubbled.

@param MyGeometry The Geometry of the widget receiving the event
@param MouseEvent Information about the input event
@return Whether the event was handled along with possible requests for the system to take action.
```

<a id="sym-1162430"></a>

## UE::ColorGrading::SColorGradingComponentSpinBox::ApplySliderMaxValueChanged

Source/Runtime/AdvancedWidgets/Private/Widgets/ColorGrading/SColorGradingComponentSpinBox.h, строка 147 · prototype

```
void UE::ColorGrading::SColorGradingComponentSpinBox::ApplySliderMaxValueChanged(float SliderDeltaToAdd,bool UpdateOnlyIfHigher)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162407)

<a id="sym-1162431"></a>

## UE::ColorGrading::SColorGradingComponentSpinBox::ApplySliderMinValueChanged

Source/Runtime/AdvancedWidgets/Private/Widgets/ColorGrading/SColorGradingComponentSpinBox.h, строка 149 · prototype

```
void UE::ColorGrading::SColorGradingComponentSpinBox::ApplySliderMinValueChanged(float SliderDeltaToAdd,bool UpdateOnlyIfLower)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162408)

<a id="sym-1162432"></a>

## UE::ColorGrading::SColorGradingComponentSpinBox::OnMouseMove

Source/Runtime/AdvancedWidgets/Private/Widgets/ColorGrading/SColorGradingComponentSpinBox.h, строка 158 · prototype

```
FReply UE::ColorGrading::SColorGradingComponentSpinBox::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162409)

Комментарий исходника

```
The system calls this method to notify the widget that a mouse moved within it. This event is bubbled.

@param MyGeometry The Geometry of the widget receiving the event
@param MouseEvent Information about the input event
@return Whether the event was handled along with possible requests for the system to take action.
```

<a id="sym-1162433"></a>

## UE::ColorGrading::SColorGradingComponentSpinBox::OnCursorQuery

Source/Runtime/AdvancedWidgets/Private/Widgets/ColorGrading/SColorGradingComponentSpinBox.h, строка 160 · prototype

```
FCursorReply UE::ColorGrading::SColorGradingComponentSpinBox::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

[Разбор связанной реализации](symbols-1163.md#sym-1162410)

<a id="sym-1162434"></a>

## UE::ColorGrading::SColorGradingComponentSpinBox::GetValueAttribute

Source/Runtime/AdvancedWidgets/Private/Widgets/ColorGrading/SColorGradingComponentSpinBox.h, строка 163 · function

```
TAttribute<float> UE::ColorGrading::SColorGradingComponentSpinBox::GetValueAttribute() const
```

AST · строки 163–163

```
163 Возвращает ValueAttribute
```

<a id="sym-1162435"></a>

## UE::ColorGrading::SColorGradingComponentSpinBox::GetValue

Source/Runtime/AdvancedWidgets/Private/Widgets/ColorGrading/SColorGradingComponentSpinBox.h, строка 166 · function

```
float UE::ColorGrading::SColorGradingComponentSpinBox::GetValue() const
```

Возвращает результат ValueAttribute.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 166–166

```
166 Возвращает ValueAttribute.Get()
```

<a id="sym-1162436"></a>

## UE::ColorGrading::SColorGradingComponentSpinBox::SetValue

Source/Runtime/AdvancedWidgets/Private/Widgets/ColorGrading/SColorGradingComponentSpinBox.h, строка 167 · function

```
void UE::ColorGrading::SColorGradingComponentSpinBox::SetValue(const TAttribute<float> & InValueAttribute)
```

AST · строки 167–172

```
169 Записывает в ValueAttribute значение InValueAttribute
170 Объявляет — const float LocalValueAttribute = ValueAttribute.Get();
171 Вызывает CommitValue(LocalValueAttribute, (double)LocalValueAttribute, ECommitMethod::CommittedViaCode, ETextCommit::Default)
```

<a id="sym-1162437"></a>

## UE::ColorGrading::SColorGradingComponentSpinBox::GetMinValue

Source/Runtime/AdvancedWidgets/Private/Widgets/ColorGrading/SColorGradingComponentSpinBox.h, строка 175 · function

```
float UE::ColorGrading::SColorGradingComponentSpinBox::GetMinValue() const
```

AST · строки 175–175

```
175 Возвращает MinValue.Get().Get(std::numeric_limits<float>::lowest())
```

<a id="sym-1162438"></a>

## UE::ColorGrading::SColorGradingComponentSpinBox::SetMinValue

Source/Runtime/AdvancedWidgets/Private/Widgets/ColorGrading/SColorGradingComponentSpinBox.h, строка 176 · function

```
void UE::ColorGrading::SColorGradingComponentSpinBox::SetMinValue(const TAttribute<TOptional<float>> & InMinValue)
```

AST · строки 176–180

```
178 Записывает в MinValue значение InMinValue
179 Вызывает UpdateIsSpinRangeUnlimited()
```

<a id="sym-1162439"></a>

## UE::ColorGrading::SColorGradingComponentSpinBox::GetMaxValue

Source/Runtime/AdvancedWidgets/Private/Widgets/ColorGrading/SColorGradingComponentSpinBox.h, строка 183 · function

```
float UE::ColorGrading::SColorGradingComponentSpinBox::GetMaxValue() const
```

AST · строки 183–183

```
183 Возвращает MaxValue.Get().Get(std::numeric_limits<float>::max())
```

<a id="sym-1162440"></a>

## UE::ColorGrading::SColorGradingComponentSpinBox::SetMaxValue

Source/Runtime/AdvancedWidgets/Private/Widgets/ColorGrading/SColorGradingComponentSpinBox.h, строка 184 · function

```
void UE::ColorGrading::SColorGradingComponentSpinBox::SetMaxValue(const TAttribute<TOptional<float>> & InMaxValue)
```

AST · строки 184–188

```
186 Записывает в MaxValue значение InMaxValue
187 Вызывает UpdateIsSpinRangeUnlimited()
```

<a id="sym-1162441"></a>

## UE::ColorGrading::SColorGradingComponentSpinBox::IsMinSliderValueBound

Source/Runtime/AdvancedWidgets/Private/Widgets/ColorGrading/SColorGradingComponentSpinBox.h, строка 191 · function

```
bool UE::ColorGrading::SColorGradingComponentSpinBox::IsMinSliderValueBound() const
```

Возвращает результат MinSliderValue.IsBound без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 191–191

```
191 Возвращает MinSliderValue.IsBound()
```

<a id="sym-1162442"></a>

## UE::ColorGrading::SColorGradingComponentSpinBox::GetMinSliderValue

Source/Runtime/AdvancedWidgets/Private/Widgets/ColorGrading/SColorGradingComponentSpinBox.h, строка 193 · function

```
float UE::ColorGrading::SColorGradingComponentSpinBox::GetMinSliderValue() const
```

AST · строки 193–193

```
193 Возвращает MinSliderValue.Get().Get(std::numeric_limits<float>::lowest())
```

<a id="sym-1162443"></a>

## UE::ColorGrading::SColorGradingComponentSpinBox::SetMinSliderValue

Source/Runtime/AdvancedWidgets/Private/Widgets/ColorGrading/SColorGradingComponentSpinBox.h, строка 194 · function

```
void UE::ColorGrading::SColorGradingComponentSpinBox::SetMinSliderValue(const TAttribute<TOptional<float>> & InMinSliderValue)
```

AST · строки 194–198

```
196 Записывает в MinSliderValue значение (InMinSliderValue.Get().IsSet()) ? InMinSliderValue : MinValue
197 Вызывает UpdateIsSpinRangeUnlimited()
```

<a id="sym-1162444"></a>

## UE::ColorGrading::SColorGradingComponentSpinBox::IsMaxSliderValueBound

Source/Runtime/AdvancedWidgets/Private/Widgets/ColorGrading/SColorGradingComponentSpinBox.h, строка 201 · function

```
bool UE::ColorGrading::SColorGradingComponentSpinBox::IsMaxSliderValueBound() const
```

Возвращает результат MaxSliderValue.IsBound без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 201–201

```
201 Возвращает MaxSliderValue.IsBound()
```

<a id="sym-1162445"></a>

## UE::ColorGrading::SColorGradingComponentSpinBox::GetMaxSliderValue

Source/Runtime/AdvancedWidgets/Private/Widgets/ColorGrading/SColorGradingComponentSpinBox.h, строка 203 · function

```
float UE::ColorGrading::SColorGradingComponentSpinBox::GetMaxSliderValue() const
```

AST · строки 203–203

```
203 Возвращает MaxSliderValue.Get().Get(std::numeric_limits<float>::max())
```

<a id="sym-1162446"></a>

## UE::ColorGrading::SColorGradingComponentSpinBox::SetMaxSliderValue

Source/Runtime/AdvancedWidgets/Private/Widgets/ColorGrading/SColorGradingComponentSpinBox.h, строка 204 · function

```
void UE::ColorGrading::SColorGradingComponentSpinBox::SetMaxSliderValue(const TAttribute<TOptional<float>> & InMaxSliderValue)
```

AST · строки 204–208

```
206 Записывает в MaxSliderValue значение (InMaxSliderValue.Get().IsSet()) ? InMaxSliderValue : MaxValue
206 Операция — ;
207 Вызывает UpdateIsSpinRangeUnlimited()
```

<a id="sym-1162447"></a>

## UE::ColorGrading::SColorGradingComponentSpinBox::GetAlwaysUsesDeltaSnap

Source/Runtime/AdvancedWidgets/Private/Widgets/ColorGrading/SColorGradingComponentSpinBox.h, строка 211 · function

```
bool UE::ColorGrading::SColorGradingComponentSpinBox::GetAlwaysUsesDeltaSnap() const
```

Возвращает результат AlwaysUsesDeltaSnap.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 211–211

```
211 Возвращает AlwaysUsesDeltaSnap.Get()
```

<a id="sym-1162448"></a>

## UE::ColorGrading::SColorGradingComponentSpinBox::SetAlwaysUsesDeltaSnap

Source/Runtime/AdvancedWidgets/Private/Widgets/ColorGrading/SColorGradingComponentSpinBox.h, строка 212 · function

```
void UE::ColorGrading::SColorGradingComponentSpinBox::SetAlwaysUsesDeltaSnap(bool bNewValue)
```

Передаёт управление AlwaysUsesDeltaSnap.Set с аргументами bNewValue. Сам вызов записан как отдельная инструкция.

AST · строки 212–212

```
212 Вызывает AlwaysUsesDeltaSnap.Set(bNewValue)
```

<a id="sym-1162449"></a>

## UE::ColorGrading::SColorGradingComponentSpinBox::GetDelta

Source/Runtime/AdvancedWidgets/Private/Widgets/ColorGrading/SColorGradingComponentSpinBox.h, строка 215 · function

```
float UE::ColorGrading::SColorGradingComponentSpinBox::GetDelta() const
```

Возвращает результат Delta.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 215–215

```
215 Возвращает Delta.Get()
```

<a id="sym-1162450"></a>

## UE::ColorGrading::SColorGradingComponentSpinBox::SetDelta

Source/Runtime/AdvancedWidgets/Private/Widgets/ColorGrading/SColorGradingComponentSpinBox.h, строка 216 · function

```
void UE::ColorGrading::SColorGradingComponentSpinBox::SetDelta(float InDelta)
```

Передаёт управление Delta.Set с аргументами InDelta. Сам вызов записан как отдельная инструкция.

AST · строки 216–216

```
216 Вызывает Delta.Set(InDelta)
```

<a id="sym-1162451"></a>

## UE::ColorGrading::SColorGradingComponentSpinBox::GetSliderExponent

Source/Runtime/AdvancedWidgets/Private/Widgets/ColorGrading/SColorGradingComponentSpinBox.h, строка 219 · function

```
float UE::ColorGrading::SColorGradingComponentSpinBox::GetSliderExponent() const
```

Возвращает результат SliderExponent.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 219–219

```
219 Возвращает SliderExponent.Get()
```

<a id="sym-1162452"></a>

## UE::ColorGrading::SColorGradingComponentSpinBox::SetSliderExponent

Source/Runtime/AdvancedWidgets/Private/Widgets/ColorGrading/SColorGradingComponentSpinBox.h, строка 220 · function

```
void UE::ColorGrading::SColorGradingComponentSpinBox::SetSliderExponent(const TAttribute<float> & InSliderExponent)
```

Выполняет присваивание SliderExponent из InSliderExponent. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 220–220

```
220 Записывает в SliderExponent значение InSliderExponent
```

<a id="sym-1162453"></a>

## UE::ColorGrading::SColorGradingComponentSpinBox::GetWidgetStyle

Source/Runtime/AdvancedWidgets/Private/Widgets/ColorGrading/SColorGradingComponentSpinBox.h, строка 222 · function

```
const FColorGradingSpinBoxStyle * UE::ColorGrading::SColorGradingComponentSpinBox::GetWidgetStyle() const
```

AST · строки 222–222

```
222 Возвращает Style
```

<a id="sym-1162454"></a>

## UE::ColorGrading::SColorGradingComponentSpinBox::SetWidgetStyle

Source/Runtime/AdvancedWidgets/Private/Widgets/ColorGrading/SColorGradingComponentSpinBox.h, строка 223 · function

```
void UE::ColorGrading::SColorGradingComponentSpinBox::SetWidgetStyle(const FColorGradingSpinBoxStyle * InStyle)
```

Выполняет присваивание Style из InStyle. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 223–223

```
223 Записывает в Style значение InStyle
```

<a id="sym-1162455"></a>

## UE::ColorGrading::SColorGradingComponentSpinBox::InvalidateStyle

Source/Runtime/AdvancedWidgets/Private/Widgets/ColorGrading/SColorGradingComponentSpinBox.h, строка 224 · function

```
void UE::ColorGrading::SColorGradingComponentSpinBox::InvalidateStyle()
```

Передаёт управление Invalidate с аргументами EInvalidateWidgetReason::Layout. Сам вызов записан как отдельная инструкция.

AST · строки 224–224

```
224 Вызывает Invalidate(EInvalidateWidgetReason::Layout)
```

<a id="sym-1162456"></a>

## UE::ColorGrading::SColorGradingComponentSpinBox::CommitValue

Source/Runtime/AdvancedWidgets/Private/Widgets/ColorGrading/SColorGradingComponentSpinBox.h, строка 242 · prototype

```
void UE::ColorGrading::SColorGradingComponentSpinBox::CommitValue(float NewValue,double NewSpinValue,ECommitMethod CommitMethod,ETextCommit::Type OriginalCommitInfo)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162411)

Комментарий исходника

```
Call this method when the user's interaction has changed the value

@param NewValue               Value resulting from the user's interaction
@param CommitMethod           Did the user type in the value or spin to it.
@param OriginalCommitInfo	 If the user typed in the value, information about the source of the commit
```

<a id="sym-1162457"></a>

## UE::ColorGrading::SColorGradingComponentSpinBox::NotifyValueCommitted

Source/Runtime/AdvancedWidgets/Private/Widgets/ColorGrading/SColorGradingComponentSpinBox.h, строка 244 · prototype

```
void UE::ColorGrading::SColorGradingComponentSpinBox::NotifyValueCommitted(float CurrentValue) const
```

[Разбор связанной реализации](symbols-1163.md#sym-1162412)

<a id="sym-1162458"></a>

## UE::ColorGrading::SColorGradingComponentSpinBox::Fraction

Source/Runtime/AdvancedWidgets/Private/Widgets/ColorGrading/SColorGradingComponentSpinBox.h, строка 247 · prototype

```
float UE::ColorGrading::SColorGradingComponentSpinBox::Fraction(double InValue,double InMinValue,double InMaxValue)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162413)

Комментарий исходника

```
Calculates range fraction. Possible to use on full numeric range
```

<a id="sym-1162459"></a>

## UE::ColorGrading::SColorGradingComponentSpinBox::GetHueGradientColors

Source/Runtime/AdvancedWidgets/Private/Widgets/ColorGrading/SColorGradingComponentSpinBox.h, строка 252 · prototype

```
const TArray<FLinearColor> & UE::ColorGrading::SColorGradingComponentSpinBox::GetHueGradientColors()
```

[Разбор связанной реализации](symbols-1163.md#sym-1162414)

Комментарий исходника

```
Get the gradient stops for a hue slider. These are lazily generated and cached for future calls.
```

<a id="sym-1162460"></a>

## UE::ColorGrading::SColorGradingComponentSpinBox::UpdateIsSpinRangeUnlimited

Source/Runtime/AdvancedWidgets/Private/Widgets/ColorGrading/SColorGradingComponentSpinBox.h, строка 266 · function

```
void UE::ColorGrading::SColorGradingComponentSpinBox::UpdateIsSpinRangeUnlimited()
```

AST · строки 266–269

```
268 Записывает в bUnlimitedSpinRange значение !((MinValue.Get().IsSet() && MaxValue.Get().IsSet()) || (MinSliderValue.Get().IsSet() && MaxSliderValue.Get().IsSet()))
```

<a id="sym-1162461"></a>

## UE::ColorGrading::SColorGradingComponentSpinBox::RoundIfIntegerValue

Source/Runtime/AdvancedWidgets/Private/Widgets/ColorGrading/SColorGradingComponentSpinBox.h, строка 305 · prototype

```
float UE::ColorGrading::SColorGradingComponentSpinBox::RoundIfIntegerValue(double ValueToRound) const
```

[Разбор связанной реализации](symbols-1163.md#sym-1162415)

Комментарий исходника

```
Rounds the submitted value to the correct value if it's an integer.
For int64, not all values can be represented by a double. We can only round until we reach that limit.
This function should only be used when we drag the value. We accept that we can't drag huge numbers.
```

<a id="sym-1162462"></a>

## UE::ColorGrading::SColorGradingComponentSpinBox::CancelMouseCapture

Source/Runtime/AdvancedWidgets/Private/Widgets/ColorGrading/SColorGradingComponentSpinBox.h, строка 307 · prototype

```
void UE::ColorGrading::SColorGradingComponentSpinBox::CancelMouseCapture()
```

[Разбор связанной реализации](symbols-1163.md#sym-1162416)

<a id="sym-1162463"></a>

## UE::ColorGrading::SColorGradingComponentSpinBox::GetGradientColors

Source/Runtime/AdvancedWidgets/Private/Widgets/ColorGrading/SColorGradingComponentSpinBox.h, строка 310 · prototype

```
TArray<FLinearColor> UE::ColorGrading::SColorGradingComponentSpinBox::GetGradientColors() const
```

[Разбор связанной реализации](symbols-1163.md#sym-1162417)

Комментарий исходника

```
Generate the gradient stops to display in the background based on the current color and viewed component.
```

<a id="sym-1162464"></a>

## UE::ColorGrading::SColorGradingComponentSpinBox::GetCurrentRGBColor

Source/Runtime/AdvancedWidgets/Private/Widgets/ColorGrading/SColorGradingComponentSpinBox.h, строка 313 · prototype

```
FLinearColor UE::ColorGrading::SColorGradingComponentSpinBox::GetCurrentRGBColor() const
```

[Разбор связанной реализации](symbols-1163.md#sym-1162418)

Комментарий исходника

```
Get the currently selected color in linear RGB space.
```

<a id="sym-1162465"></a>

## UE::ColorGrading::SColorGradingComponentSpinBox::GetCurrentHSVColor

Source/Runtime/AdvancedWidgets/Private/Widgets/ColorGrading/SColorGradingComponentSpinBox.h, строка 316 · prototype

```
FLinearColor UE::ColorGrading::SColorGradingComponentSpinBox::GetCurrentHSVColor() const
```

[Разбор связанной реализации](symbols-1163.md#sym-1162419)

Комментарий исходника

```
Get the currently selected color in HSV space.
```

<a id="sym-1162466"></a>

## UE::ColorGrading::SColorGradingComponentViewer::~SColorGradingComponentViewer

Source/Runtime/AdvancedWidgets/Private/Widgets/ColorGrading/SColorGradingComponentViewer.cpp, строка 15 · function

```
UE::ColorGrading::SColorGradingComponentViewer::~SColorGradingComponentViewer()
```

AST · строки 15–17

```
16 Пустое тело функции.
```

<a id="sym-1162467"></a>

## UE::ColorGrading::SColorGradingComponentViewer::Construct

Source/Runtime/AdvancedWidgets/Private/Widgets/ColorGrading/SColorGradingComponentViewer.cpp, строка 19 · function

```
void UE::ColorGrading::SColorGradingComponentViewer::Construct(const FArguments & InArgs)
```

AST · строки 19–152

```
21 Записывает в OptionalValue значение InArgs._Value
22 Записывает в Component значение InArgs._Component
23 Записывает в MinValue значение InArgs._MinValue
24 Записывает в MaxValue значение InArgs._MaxValue
25 Записывает в MinSliderValue значение InArgs._MinSliderValue
26 Записывает в MaxSliderValue значение InArgs._MaxSliderValue
28 Объявляет — const bool bUseCompactDisplay = InArgs._UseCompactDisplay;
29 Объявляет — const auto& AdvancedWidgetsStyle = UE::AdvancedWidgets::FAdvancedWidgetsStyle::Get();
31 Объявляет — TSharedPtr<SHorizontalBox> HorizontalBox;
33 Операция — this->ChildSlot [ SNew(SBox) .HeightOverride(20) .HAlign(HAlign_Fill) .ToolTipText(this, &SColorGradingComponentViewer::GetComponentToolTipText) [ SAssignNew(HorizontalBox, SHorizontalBox) ] ]
44 Операция — HorizontalBox->AddSlot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(SBox) .WidthOverride(8) [ SNew(STextBlock) .Text(this, &SColorGradingComponentViewer::GetComponentLabelText) ] ]
57 Если (!bUseCompactDisplay)
59   Операция — HorizontalBox->AddSlot() .FillWidth(1.0f) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .Padding(8.f, 0.f, 0.f, 0.f) [ SAssignNew(GradientSpinBox, SColorGradingComponentSpinBox) .Value(this, &SColorGradingComponentViewer::GetValue) .Component(InArgs._Component) .ColorGradingMode(InArgs._ColorGradingMode) .OnValueChanged(InArgs._OnValueChanged) .OnBeginSliderMovement(InArgs._OnBeginSliderMovement) .OnEndSliderMovement(InArgs._OnEndSliderMovement) .ShiftMultiplier(InArgs._ShiftMultiplier) .CtrlMultiplier(InArgs._CtrlMultiplier) .SupportDynamicSliderMinValue(InArgs._SupportDynamicSliderMinValue) .SupportDynamicSliderMaxValue(InArgs._SupportDynamicSliderMaxValue) .OnDynamicSliderMinValueChanged(InArgs._OnDynamicSliderMinValueChanged) .OnDynamicSliderMaxValueChanged(InArgs._OnDynamicSliderMaxValueChanged) .OnQueryCurrentColor(InArgs._OnQueryCurrentColor) .MinValue(InArgs._MinValue) .MaxValue(InArgs._MaxValue) .MinSliderValue(InArgs._MinSliderValue) .MaxSliderValue(InArgs._MaxSliderValue) .SliderExponent(InArgs._SliderExponent) .SliderExponentNeutralValue(InArgs._SliderExponentNeutralValue) .Delta(InArgs._Delta) .TypeInterface(InArgs._TypeInterface) .IsEnabled(this, &SWidget::IsEnabled) .AllowSpin(InArgs._AllowSpin) ]
92 Объявляет — TSharedPtr<SBox> NumericEntryContainer;
93 Операция — SAssignNew(NumericEntryContainer, SBox) [ SAssignNew(NumericEntryBox, SNumericEntryBox<float>) .SpinBoxStyle(&AdvancedWidgetsStyle.GetWidgetStyle<FSpinBoxStyle>("ColorGradingComponentViewer.NumericEntry")) .Font(AdvancedWidgetsStyle.GetFontStyle("ColorGrading.NormalFont")) .EditableTextBoxStyle(&AdvancedWidgetsStyle.GetWidgetStyle<FEditableTextBoxStyle>("ColorGradingComponentViewer.NumericEntry.TextBox")) .UndeterminedString(NSLOCTEXT("PropertyEditor", "MultipleValues", "Multiple Values")) .Value(InArgs._Value) .OnValueChanged(InArgs._OnValueChanged) .OnBeginSliderMovement(InArgs._OnBeginSliderMovement) .OnEndSliderMovement(InArgs._OnEndSliderMovement) .AllowSpin(true) .ShiftMultiplier(InArgs._ShiftMultiplier) .CtrlMultiplier(InArgs._CtrlMultiplier) .SupportDynamicSliderMinValue(InArgs._SupportDynamicSliderMinValue) .SupportDynamicSliderMaxValue(InArgs._SupportDynamicSliderMaxValue) .OnDynamicSliderMinValueChanged(InArgs._OnDynamicSliderMinValueChanged) .OnDynamicSliderMaxValueChanged(InArgs._OnDynamicSliderMaxValueChanged) .MinValue(InArgs._MinValue) .MaxValue(InArgs._MaxValue) .MinSliderValue(InArgs._MinSliderValue) .MaxSliderValue(InArgs._MaxSliderValue) .MinFractionalDigits(InArgs._MinFractionalDigits) .MaxFractionalDigits(InArgs._MaxFractionalDigits) .SliderExponent(InArgs._SliderExponent) .SliderExponentNeutralValue(InArgs._SliderExponentNeutralValue) .Delta(InArgs._Delta) .TypeInterface(InArgs._TypeInterface) .IsEnabled(this, &SWidget::IsEnabled) .AllowSpin(InArgs._AllowSpin) ]
126 Объявляет — const FMargin NumericEntryPadding(bUseCompactDisplay ? 4.f : 8.f, 0.f, 0.f, 0.f);
128 Если (bUseCompactDisplay)
130   Операция — HorizontalBox->AddSlot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .FillWidth(1.0f) .Padding(NumericEntryPadding) [ NumericEntryContainer.ToSharedRef() ]
139 Иначе
141   Операция — HorizontalBox->AddSlot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .AutoWidth() .Padding(NumericEntryPadding) [ NumericEntryContainer.ToSharedRef() ]
150   Вызывает NumericEntryContainer->SetWidthOverride(56)
```

<a id="sym-1162468"></a>

## UE::ColorGrading::SColorGradingComponentViewer::GetMaxSliderValue

Source/Runtime/AdvancedWidgets/Private/Widgets/ColorGrading/SColorGradingComponentViewer.cpp, строка 154 · function

```
float UE::ColorGrading::SColorGradingComponentViewer::GetMaxSliderValue() const
```

AST · строки 154–162

```
156 Если (MaxSliderValue.IsSet() && MaxSliderValue.Get().IsSet())
158   Возвращает MaxSliderValue.Get().GetValue()
161 Возвращает MaxValue.Get().Get(TNumericLimits<float>::Max())
```

<a id="sym-1162469"></a>

## UE::ColorGrading::SColorGradingComponentViewer::GetMinSliderValue

Source/Runtime/AdvancedWidgets/Private/Widgets/ColorGrading/SColorGradingComponentViewer.cpp, строка 164 · function

```
float UE::ColorGrading::SColorGradingComponentViewer::GetMinSliderValue() const
```

AST · строки 164–172

```
166 Если (MinSliderValue.IsSet() && MinSliderValue.Get().IsSet())
168   Возвращает MinSliderValue.Get().GetValue()
171 Возвращает MinValue.Get().Get(TNumericLimits<float>::Min())
```

<a id="sym-1162470"></a>

## UE::ColorGrading::SColorGradingComponentViewer::GetValue

Source/Runtime/AdvancedWidgets/Private/Widgets/ColorGrading/SColorGradingComponentViewer.cpp, строка 174 · function

```
float UE::ColorGrading::SColorGradingComponentViewer::GetValue() const
```

AST · строки 174–185

```
176 Если (OptionalValue.IsSet())
178   Если (const float* Value = OptionalValue.Get().GetPtrOrNull())
180     Возвращает *Value
184 Возвращает 0.0f
```

<a id="sym-1162471"></a>

## UE::ColorGrading::SColorGradingComponentViewer::GetComponentLabelText

Source/Runtime/AdvancedWidgets/Private/Widgets/ColorGrading/SColorGradingComponentViewer.cpp, строка 187 · function

```
FText UE::ColorGrading::SColorGradingComponentViewer::GetComponentLabelText() const
```

AST · строки 187–214

```
189 Выбор ветви — switch (Component.Get())
191   Ветка EColorGradingComponent::Red
192     Возвращает LOCTEXT("ColorWheel_RedComponentLabel", "R")
194   Ветка EColorGradingComponent::Green
195     Возвращает LOCTEXT("ColorWheel_GreenComponentLabel", "G")
197   Ветка EColorGradingComponent::Blue
198     Возвращает LOCTEXT("ColorWheel_BlueComponentLabel", "B")
200   Ветка EColorGradingComponent::Hue
201     Возвращает LOCTEXT("ColorWheel_HueComponentLabel", "H")
203   Ветка EColorGradingComponent::Saturation
204     Возвращает LOCTEXT("ColorWheel_SaturationComponentLabel", "S")
206   Ветка EColorGradingComponent::Value
207     Возвращает LOCTEXT("ColorWheel_ValueComponentLabel", "V")
209   Ветка EColorGradingComponent::Luminance
210     Возвращает LOCTEXT("ColorWheel_LuminanceComponentLabel", "Y")
213 Возвращает FText::GetEmpty()
```

<a id="sym-1162472"></a>

## UE::ColorGrading::SColorGradingComponentViewer::GetComponentToolTipText

Source/Runtime/AdvancedWidgets/Private/Widgets/ColorGrading/SColorGradingComponentViewer.cpp, строка 216 · function

```
FText UE::ColorGrading::SColorGradingComponentViewer::GetComponentToolTipText() const
```

AST · строки 216–243

```
218 Выбор ветви — switch (Component.Get())
220   Ветка EColorGradingComponent::Red
221     Возвращает LOCTEXT("ColorWheel_RedComponentToolTip", "Red")
223   Ветка EColorGradingComponent::Green
224     Возвращает LOCTEXT("ColorWheel_GreenComponentToolTip", "Green")
226   Ветка EColorGradingComponent::Blue
227     Возвращает LOCTEXT("ColorWheel_BlueComponentToolTip", "Blue")
229   Ветка EColorGradingComponent::Hue
230     Возвращает LOCTEXT("ColorWheel_HueComponentToolTip", "Hue")
232   Ветка EColorGradingComponent::Saturation
233     Возвращает LOCTEXT("ColorWheel_SaturationComponentToolTip", "Saturation")
235   Ветка EColorGradingComponent::Value
236     Возвращает LOCTEXT("ColorWheel_ValueComponentToolTip", "Value")
238   Ветка EColorGradingComponent::Luminance
239     Возвращает LOCTEXT("ColorWheel_LuminanceComponentToolTip", "Luminance")
242 Возвращает FText::GetEmpty()
```

<a id="sym-1162473"></a>

## UE::ColorGrading::SColorGradingPicker::~SColorGradingPicker

Source/Runtime/AdvancedWidgets/Private/Widgets/ColorGrading/SColorGradingPicker.cpp, строка 16 · function

```
UE::ColorGrading::SColorGradingPicker::~SColorGradingPicker()
```

AST · строки 16–18

```
17 Пустое тело функции.
```

<a id="sym-1162474"></a>

## UE::ColorGrading::SColorGradingPicker::Construct

Source/Runtime/AdvancedWidgets/Private/Widgets/ColorGrading/SColorGradingPicker.cpp, строка 20 · function

```
void UE::ColorGrading::SColorGradingPicker::Construct(const FArguments & InArgs)
```

AST · строки 20–118

```
22 Если (!InArgs._SliderValueMin.IsSet())
24   Записывает в SliderValueMin значение TNumericLimits<float>::Lowest()
26 Иначе
28   Записывает в SliderValueMin значение InArgs._SliderValueMin.GetValue()
31 Если (!InArgs._SliderValueMax.IsSet())
33   Записывает в SliderValueMax значение TNumericLimits<float>::Max()
35 Иначе
37   Записывает в SliderValueMax значение InArgs._SliderValueMax.GetValue()
40 Вызывает check(SliderValueMin < SliderValueMax)
42 Записывает в MainDelta значение InArgs._MainDelta
43 Записывает в MainShiftMultiplier значение InArgs._MainShiftMultiplier
44 Записывает в MainCtrlMultiplier значение InArgs._MainCtrlMultiplier
45 Записывает в ColorGradingModes значение InArgs._ColorGradingModes
46 Записывает в OnColorCommitted значение InArgs._OnColorCommitted
47 Записывает в OnQueryCurrentColor значение InArgs._OnQueryCurrentColor
49 Объявляет — float ColorGradingWheelExponent = 2.4f;
50 Если (ColorGradingModes == EColorGradingModes::Offset)
52   Записывает в ColorGradingWheelExponent значение 3.0f
55 Записывает в ExternalBeginSliderMovementDelegate значение InArgs._OnBeginSliderMovement
56 Записывает в ExternalEndSliderMovementDelegate значение InArgs._OnEndSliderMovement
57 Записывает в ExternalBeginMouseCaptureDelegate значение InArgs._OnBeginMouseCapture
58 Записывает в ExternalEndMouseCaptureDelegate значение InArgs._OnEndMouseCapture
60 Объявляет — const auto& AdvancedWidgetsStyle = UE::AdvancedWidgets::FAdvancedWidgetsStyle::Get();
62 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(1.0) .HAlign(HAlign_Fill) [ SNew(SBox) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .MinAspectRatio(1.0f) .MaxAspectRatio(1.0f) [ SNew(SColorGradingWheel) .DesiredWheelSize(InArgs._DesiredWheelSize) .SelectedColor(TAttribute<FLinearColor>::Create(TAttribute<FLinearColor>::FGetter::CreateSP(this, &SColorGradingPicker::GetCurrentLinearColor))) .ExponentDisplacement(ColorGradingWheelExponent) .OnValueChanged(this, &SColorGradingPicker::HandleCurrentColorValueChanged, false) .OnMouseCaptureBegin(this, &SColorGradingPicker::HandleColorWheelMouseCaptureBegin) .OnMouseCaptureEnd(this, &SColorGradingPicker::HandleColorWheelMouseCaptureEnd) ] ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Center) [ SNew(SBox) .HAlign(HAlign_Fill) .MaxDesiredWidth(400.f) .MinDesiredWidth(400.f) [ SAssignNew(NumericEntryBoxWidget, SNumericEntryBox<float>) .EditableTextBoxStyle(&AdvancedWidgetsStyle.GetWidgetStyle<FEditableTextBoxStyle>("ColorGradingPicker.NumericEntry.TextBox")) .Font(AdvancedWidgetsStyle.GetFontStyle("ColorGrading.NormalFont")) .Value(this, &SColorGradingPicker::OnGetMainValue) .OnValueCommitted(this, &SColorGradingPicker::OnMainValueCommitted) .OnValueChanged(this, &SColorGradingPicker::OnMainValueChanged, false) .AllowSpin(InArgs._AllowSpin.Get()) .SupportDynamicSliderMaxValue(InArgs._SupportDynamicSliderMaxValue) .SupportDynamicSliderMinValue(InArgs._SupportDynamicSliderMinValue) .OnDynamicSliderMaxValueChanged(this, &SColorGradingPicker::OnDynamicSliderMaxValueChanged) .OnDynamicSliderMinValueChanged(this, &SColorGradingPicker::OnDynamicSliderMinValueChanged) .MinValue(InArgs._ValueMin) .MaxValue(InArgs._ValueMax) .MinSliderValue(SliderValueMin) .MaxSliderValue(SliderValueMax) .Delta(MainDelta) .ShiftMultiplier(MainShiftMultiplier) .CtrlMultiplier(MainCtrlMultiplier) .OnBeginSliderMovement(this, &SColorGradingPicker::OnBeginSliderMovement) .OnEndSliderMovement(this, &SColorGradingPicker::OnEndSliderMovement) .UndeterminedString(NSLOCTEXT("PropertyEditor", "MultipleValues", "Multiple Values")) .IsEnabled(this, &SColorGradingPicker::IsEntryBoxEnabled) ] ] ]
```

<a id="sym-1162475"></a>

## UE::ColorGrading::SColorGradingPicker::IsEntryBoxEnabled

Source/Runtime/AdvancedWidgets/Private/Widgets/ColorGrading/SColorGradingPicker.cpp, строка 120 · function

```
bool UE::ColorGrading::SColorGradingPicker::IsEntryBoxEnabled() const
```

AST · строки 120–123

```
122 Возвращает OnGetMainValue() != TOptional<float>()
```

<a id="sym-1162476"></a>

## UE::ColorGrading::SColorGradingPicker::HandleColorWheelMouseCaptureBegin

Source/Runtime/AdvancedWidgets/Private/Widgets/ColorGrading/SColorGradingPicker.cpp, строка 125 · function

```
void UE::ColorGrading::SColorGradingPicker::HandleColorWheelMouseCaptureBegin(const FLinearColor & InValue)
```

AST · строки 125–129

```
127 Записывает в bIsMouseDragging значение true
128 Вызывает ExternalBeginMouseCaptureDelegate.ExecuteIfBound()
```

<a id="sym-1162477"></a>

## UE::ColorGrading::SColorGradingPicker::HandleColorWheelMouseCaptureEnd

Source/Runtime/AdvancedWidgets/Private/Widgets/ColorGrading/SColorGradingPicker.cpp, строка 131 · function

```
void UE::ColorGrading::SColorGradingPicker::HandleColorWheelMouseCaptureEnd(const FLinearColor & InValue)
```

AST · строки 131–136

```
133 Записывает в bIsMouseDragging значение false
134 Вызывает HandleCurrentColorValueChanged(InValue, false)
135 Вызывает ExternalEndMouseCaptureDelegate.ExecuteIfBound()
```

<a id="sym-1162478"></a>

## UE::ColorGrading::SColorGradingPicker::OnBeginSliderMovement

Source/Runtime/AdvancedWidgets/Private/Widgets/ColorGrading/SColorGradingPicker.cpp, строка 138 · function

```
void UE::ColorGrading::SColorGradingPicker::OnBeginSliderMovement()
```

AST · строки 138–160

```
140 Вызывает ExternalBeginSliderMovementDelegate.ExecuteIfBound()
141 Записывает в bIsMouseDragging значение true
144 Если (OnQueryCurrentColor.IsBound())
146   Если (OnQueryCurrentColor.Execute(StartDragRatio))
148     Вызывает TransformColorGradingRangeToLinearColorRange(StartDragRatio)
149     Объявляет — float MaxCurrentValue = FMath::Max3(StartDragRatio.X, StartDragRatio.Y, StartDragRatio.Z);
150     Объявляет — FVector4 RatioValue(1.0f, 1.0f, 1.0f, 1.0f);
151     Если (MaxCurrentValue > SMALL_NUMBER)
153       Записывает в RatioValue.X значение StartDragRatio.X / MaxCurrentValue
154       Записывает в RatioValue.Y значение StartDragRatio.Y / MaxCurrentValue
155       Записывает в RatioValue.Z значение StartDragRatio.Z / MaxCurrentValue
157     Записывает в StartDragRatio значение RatioValue
```

<a id="sym-1162479"></a>

## UE::ColorGrading::SColorGradingPicker::OnEndSliderMovement

Source/Runtime/AdvancedWidgets/Private/Widgets/ColorGrading/SColorGradingPicker.cpp, строка 162 · function

```
void UE::ColorGrading::SColorGradingPicker::OnEndSliderMovement(float NewValue)
```

AST · строки 162–172

```
164 Записывает в bIsMouseDragging значение false
165 Записывает в StartDragRatio.X значение 1.0f
166 Записывает в StartDragRatio.Y значение 1.0f
167 Записывает в StartDragRatio.Z значение 1.0f
169 Вызывает OnMainValueChanged(NewValue, false)
171 Вызывает ExternalEndSliderMovementDelegate.ExecuteIfBound()
```

<a id="sym-1162480"></a>

## UE::ColorGrading::SColorGradingPicker::AdjustRatioValue

Source/Runtime/AdvancedWidgets/Private/Widgets/ColorGrading/SColorGradingPicker.cpp, строка 174 · function

```
void UE::ColorGrading::SColorGradingPicker::AdjustRatioValue(FVector4 & NewValue)
```

AST · строки 174–187

```
176 Если (!bIsMouseDragging)
178   Завершает вызов без значения
180 Объявляет — float MaxCurrentValue = FMath::Max3(NewValue.X, NewValue.Y, NewValue.Z);
181 Если (MaxCurrentValue > SMALL_NUMBER)
183   Записывает в NewValue.X значение StartDragRatio.X * MaxCurrentValue
184   Записывает в NewValue.Y значение StartDragRatio.Y * MaxCurrentValue
185   Записывает в NewValue.Z значение StartDragRatio.Z * MaxCurrentValue
```

<a id="sym-1162481"></a>

## UE::ColorGrading::SColorGradingPicker::OnMainValueChanged

Source/Runtime/AdvancedWidgets/Private/Widgets/ColorGrading/SColorGradingPicker.cpp, строка 189 · function

```
void UE::ColorGrading::SColorGradingPicker::OnMainValueChanged(float InValue,bool ShouldCommitValueChanges)
```

AST · строки 189–221

```
191 Если (bIsMouseDragging || ShouldCommitValueChanges)
193   Вызывает TransformColorGradingRangeToLinearColorRange(InValue)
195   Объявляет — FVector4 CurrentValue(0.0f, 0.0f, 0.0f, 0.0f);
197   Если (OnQueryCurrentColor.IsBound())
199     Если (OnQueryCurrentColor.Execute(CurrentValue))
201       Вызывает TransformColorGradingRangeToLinearColorRange(CurrentValue)
204       Объявляет — float MaxCurrentValue = FMath::Max3(CurrentValue.X, CurrentValue.Y, CurrentValue.Z);
205       Если (MaxCurrentValue <= SMALL_NUMBER)
208         Записывает в CurrentValue значение FVector4(InValue, InValue, InValue, CurrentValue.W)
210       Иначе
212         Объявляет — float Ratio = InValue / MaxCurrentValue;
213         Обновляет CurrentValue операцией *= с FVector4(Ratio, Ratio, Ratio, 1.0f)
214         Вызывает AdjustRatioValue(CurrentValue)
216       Вызывает TransformLinearColorRangeToColorGradingRange(CurrentValue)
217       Вызывает OnColorCommitted.ExecuteIfBound(CurrentValue, ShouldCommitValueChanges)
```

<a id="sym-1162482"></a>

## UE::ColorGrading::SColorGradingPicker::OnMainValueCommitted

Source/Runtime/AdvancedWidgets/Private/Widgets/ColorGrading/SColorGradingPicker.cpp, строка 223 · function

```
void UE::ColorGrading::SColorGradingPicker::OnMainValueCommitted(float InValue,ETextCommit::Type CommitType)
```

Передаёт управление OnMainValueChanged с аргументами InValue, true. Сам вызов записан как отдельная инструкция.

AST · строки 223–226

```
225 Вызывает OnMainValueChanged(InValue, true)
```

<a id="sym-1162483"></a>

## UE::ColorGrading::SColorGradingPicker::OnGetMainValue

Source/Runtime/AdvancedWidgets/Private/Widgets/ColorGrading/SColorGradingPicker.cpp, строка 228 · function

```
TOptional<float> UE::ColorGrading::SColorGradingPicker::OnGetMainValue() const
```

AST · строки 228–243

```
230 Объявляет — FVector4 CurrentValue(0.0f, 0.0f, 0.0f, 0.0f);
232 Если (OnQueryCurrentColor.IsBound())
234   Если (OnQueryCurrentColor.Execute(CurrentValue))
237     Объявляет — TOptional<float> CurrentValueOption = FMath::Max3(CurrentValue.X, CurrentValue.Y, CurrentValue.Z);
238     Возвращает CurrentValueOption
242 Возвращает TOptional<float>()
```

<a id="sym-1162484"></a>

## UE::ColorGrading::SColorGradingPicker::TransformLinearColorRangeToColorGradingRange

Source/Runtime/AdvancedWidgets/Private/Widgets/ColorGrading/SColorGradingPicker.cpp, строка 245 · function

```
void UE::ColorGrading::SColorGradingPicker::TransformLinearColorRangeToColorGradingRange(FVector4 & VectorValue) const
```

AST · строки 245–250

```
247 Объявляет — float Ratio = (SliderValueMax - SliderValueMin);
248 Обновляет VectorValue операцией *= с Ratio
249 Обновляет VectorValue операцией += с FVector4(SliderValueMin, SliderValueMin, SliderValueMin, SliderValueMin)
```

<a id="sym-1162485"></a>

## UE::ColorGrading::SColorGradingPicker::TransformColorGradingRangeToLinearColorRange

Source/Runtime/AdvancedWidgets/Private/Widgets/ColorGrading/SColorGradingPicker.cpp, строка 252 · function

```
void UE::ColorGrading::SColorGradingPicker::TransformColorGradingRangeToLinearColorRange(FVector4 & VectorValue) const
```

AST · строки 252–257

```
254 Обновляет VectorValue операцией += с -FVector4(SliderValueMin, SliderValueMin, SliderValueMin, SliderValueMin)
255 Объявляет — float Ratio = 1.0f / (SliderValueMax - SliderValueMin);
256 Обновляет VectorValue операцией *= с Ratio
```

<a id="sym-1162486"></a>

## UE::ColorGrading::SColorGradingPicker::TransformColorGradingRangeToLinearColorRange

Source/Runtime/AdvancedWidgets/Private/Widgets/ColorGrading/SColorGradingPicker.cpp, строка 259 · function

```
void UE::ColorGrading::SColorGradingPicker::TransformColorGradingRangeToLinearColorRange(float & FloatValue)
```

AST · строки 259–264

```
261 Обновляет FloatValue операцией -= с SliderValueMin
262 Объявляет — float Ratio = 1.0f / (SliderValueMax - SliderValueMin);
263 Обновляет FloatValue операцией *= с Ratio
```

<a id="sym-1162487"></a>

## UE::ColorGrading::SColorGradingPicker::GetCurrentLinearColor

Source/Runtime/AdvancedWidgets/Private/Widgets/ColorGrading/SColorGradingPicker.cpp, строка 266 · function

```
FLinearColor UE::ColorGrading::SColorGradingPicker::GetCurrentLinearColor()
```

AST · строки 266–281

```
268 Объявляет — FLinearColor CurrentColor = FLinearColor::Black;
269 Объявляет — FVector4 CurrentValue;
271 Если (OnQueryCurrentColor.IsBound())
273   Если (OnQueryCurrentColor.Execute(CurrentValue))
275     Вызывает TransformColorGradingRangeToLinearColorRange(CurrentValue)
276     Записывает в CurrentColor значение FLinearColor(CurrentValue.X, CurrentValue.Y, CurrentValue.Z)
280 Возвращает CurrentColor.LinearRGBToHSV()
```

<a id="sym-1162488"></a>

## UE::ColorGrading::SColorGradingPicker::HandleCurrentColorValueChanged

Source/Runtime/AdvancedWidgets/Private/Widgets/ColorGrading/SColorGradingPicker.cpp, строка 283 · function

```
void UE::ColorGrading::SColorGradingPicker::HandleCurrentColorValueChanged(const FLinearColor & NewValue,bool ShouldCommitValueChanges)
```

AST · строки 283–299

```
286 Объявляет — FVector4 CurrentValue(0.0f, 0.0f, 0.0f, 0.0f);
287 Если (OnQueryCurrentColor.IsBound())
289   Если (OnQueryCurrentColor.Execute(CurrentValue))
291     Объявляет — FLinearColor NewValueRGB = NewValue.HSVToLinearRGB();
292     Объявляет — FVector4 NewValueVector(NewValueRGB.R, NewValueRGB.G, NewValueRGB.B);
293     Вызывает TransformLinearColorRangeToColorGradingRange(NewValueVector)
295     Записывает в NewValueVector.W значение CurrentValue.W
296     Вызывает OnColorCommitted.ExecuteIfBound(NewValueVector, ShouldCommitValueChanges)
```

<a id="sym-1162489"></a>

## UE::ColorGrading::SColorGradingPicker::OnDynamicSliderMaxValueChanged

Source/Runtime/AdvancedWidgets/Private/Widgets/ColorGrading/SColorGradingPicker.cpp, строка 301 · function

```
void UE::ColorGrading::SColorGradingPicker::OnDynamicSliderMaxValueChanged(float NewMaxSliderValue,TWeakPtr<SWidget> InValueChangedSourceWidget,bool IsOriginator,bool UpdateOnlyIfHigher)
```

AST · строки 301–321

```
303 Объявляет — TSharedPtr<SSpinBox<float>> SpinBox = StaticCastSharedPtr<SSpinBox<float>>(NumericEntryBoxWidget->GetSpinBox());
305 Если (SpinBox.IsValid())
307   Если (SpinBox != InValueChangedSourceWidget)
309     Если ((NewMaxSliderValue > SpinBox->GetMaxSliderValue() && UpdateOnlyIfHigher) || !UpdateOnlyIfHigher)
311       Вызывает SpinBox->SetMaxSliderValue(NewMaxSliderValue)
312       Записывает в SliderValueMax значение NewMaxSliderValue
317 Если (IsOriginator)
319   Вызывает OnNumericEntryBoxDynamicSliderMaxValueChanged.Broadcast(NewMaxSliderValue, InValueChangedSourceWidget, false, UpdateOnlyIfHigher)
```

<a id="sym-1162490"></a>

## UE::ColorGrading::SColorGradingPicker::OnDynamicSliderMinValueChanged

Source/Runtime/AdvancedWidgets/Private/Widgets/ColorGrading/SColorGradingPicker.cpp, строка 323 · function

```
void UE::ColorGrading::SColorGradingPicker::OnDynamicSliderMinValueChanged(float NewMinSliderValue,TWeakPtr<SWidget> InValueChangedSourceWidget,bool IsOriginator,bool UpdateOnlyIfLower)
```

AST · строки 323–343

```
325 Объявляет — TSharedPtr<SSpinBox<float>> SpinBox = StaticCastSharedPtr<SSpinBox<float>>(NumericEntryBoxWidget->GetSpinBox());
327 Если (SpinBox.IsValid())
329   Если (SpinBox != InValueChangedSourceWidget)
331     Если ((NewMinSliderValue < SpinBox->GetMinSliderValue() && UpdateOnlyIfLower) || !UpdateOnlyIfLower)
333       Вызывает SpinBox->SetMinSliderValue(NewMinSliderValue)
334       Записывает в SliderValueMin значение NewMinSliderValue
339 Если (IsOriginator)
341   Вызывает OnNumericEntryBoxDynamicSliderMinValueChanged.Broadcast(NewMinSliderValue, InValueChangedSourceWidget, false, UpdateOnlyIfLower)
```

<a id="sym-1162491"></a>

## UE::ColorGrading::SLATE_IMPLEMENT_WIDGET

Source/Runtime/AdvancedWidgets/Private/Widgets/ColorGrading/SColorGradingWheel.cpp, строка 14 · function

```
UE::ColorGrading::SLATE_IMPLEMENT_WIDGET(SColorGradingWheel)
```

Границы Ctags · строки 14–20

```
17 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION_WITH_NAME(AttributeInitializer, "SelectedColor", SelectedColorAttribute, EInvalidateWidgetReason::Paint)
18 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION_WITH_NAME(AttributeInitializer, "DesiredWheelSize", DesiredWheelSizeAttribute, EInvalidateWidgetReason::Layout)
19 Вызывает SLATE_ADD_MEMBER_ATTRIBUTE_DEFINITION_WITH_NAME(AttributeInitializer, "ExponentDisplacement", ExponentDisplacementAttribute, EInvalidateWidgetReason::Paint)
```

<a id="sym-1162492"></a>

## UE::ColorGrading::SColorGradingWheel::SColorGradingWheel

Source/Runtime/AdvancedWidgets/Private/Widgets/ColorGrading/SColorGradingWheel.cpp, строка 22 · function

```
UE::ColorGrading::SColorGradingWheel::SColorGradingWheel()
```

AST · строки 22–28

```
23 Инициализирует — : SelectedColorAttribute(*this, FLinearColor(ForceInit)) , DesiredWheelSizeAttribute(*this) , ExponentDisplacementAttribute(*this) , Union_IsAttributeSet(0)
27 Пустое тело функции.
```

<a id="sym-1162493"></a>

## UE::ColorGrading::SColorGradingWheel::Construct

Source/Runtime/AdvancedWidgets/Private/Widgets/ColorGrading/SColorGradingWheel.cpp, строка 33 · function

```
void UE::ColorGrading::SColorGradingWheel::Construct(const FArguments & InArgs)
```

AST · строки 33–48

```
36 Записывает в BackgroundMaterial значение LoadObject<UMaterial>(nullptr, TEXT("Material'/Engine/EngineMaterials/ColorGradingWheel.ColorGradingWheel'"))
37 Вызывает check(BackgroundMaterial)
38 Записывает в BackgroundImage значение MakeShared<FSlateMaterialBrush>(*BackgroundMaterial.Get(), FVector2f(400.f, 400.f))
40 Записывает в CrossImage значение UE::AdvancedWidgets::FAdvancedWidgetsStyle::Get().GetBrush("ColorGradingWheel.Cross")
41 Записывает в SelectorImage значение UE::AdvancedWidgets::FAdvancedWidgetsStyle::Get().GetBrush("ColorGradingWheel.Selector")
42 Вызывает SetSelectedColorAttribute(InArgs._SelectedColor)
43 Вызывает SetDesiredWheelSizeAttribute(InArgs._DesiredWheelSize)
44 Вызывает SetExponentDisplacementAttribute(InArgs._ExponentDisplacement)
45 Записывает в OnMouseCaptureBegin значение InArgs._OnMouseCaptureBegin
46 Записывает в OnMouseCaptureEnd значение InArgs._OnMouseCaptureEnd
47 Записывает в OnValueChanged значение InArgs._OnValueChanged
```

<a id="sym-1162494"></a>

## UE::ColorGrading::SColorGradingWheel::SetSelectedColorAttribute

Source/Runtime/AdvancedWidgets/Private/Widgets/ColorGrading/SColorGradingWheel.cpp, строка 50 · function

```
void UE::ColorGrading::SColorGradingWheel::SetSelectedColorAttribute(TAttribute<FLinearColor> InSelectedColor)
```

AST · строки 50–53

```
52 Вызывает SelectedColorAttribute.Assign(*this, MoveTemp(InSelectedColor))
```

<a id="sym-1162495"></a>

## UE::ColorGrading::SColorGradingWheel::SetDesiredWheelSizeAttribute

Source/Runtime/AdvancedWidgets/Private/Widgets/ColorGrading/SColorGradingWheel.cpp, строка 55 · function

```
void UE::ColorGrading::SColorGradingWheel::SetDesiredWheelSizeAttribute(TAttribute<int32> InDesiredWheelSize)
```

AST · строки 55–66

```
57 Объявляет — const bool bDesiredWheelSizeSetChanged = (bIsAttributeDesiredWheelSizeSet != InDesiredWheelSize.IsSet());
58 Записывает в bIsAttributeDesiredWheelSizeSet значение InDesiredWheelSize.IsSet()
59 Объявляет — const bool bAttributeWasAssgined = DesiredWheelSizeAttribute.Assign(*this, MoveTemp(InDesiredWheelSize));
62 Если (bDesiredWheelSizeSetChanged && !bAttributeWasAssgined)
64   Вызывает Invalidate(EInvalidateWidgetReason::Layout)
```

<a id="sym-1162496"></a>

## UE::ColorGrading::SColorGradingWheel::SetExponentDisplacementAttribute

Source/Runtime/AdvancedWidgets/Private/Widgets/ColorGrading/SColorGradingWheel.cpp, строка 68 · function

```
void UE::ColorGrading::SColorGradingWheel::SetExponentDisplacementAttribute(TAttribute<float> InExponentDisplacement)
```

AST · строки 68–79

```
70 Объявляет — const bool bExponentDisplacementSetChanged = (bIsAttributeExponentDisplacementSet != InExponentDisplacement.IsSet());
71 Записывает в bIsAttributeExponentDisplacementSet значение InExponentDisplacement.IsSet()
72 Объявляет — const bool bAttributeWasAssgined = ExponentDisplacementAttribute.Assign(*this, MoveTemp(InExponentDisplacement), 1.f);
75 Если (bExponentDisplacementSetChanged && !bAttributeWasAssgined)
77   Вызывает Invalidate(EInvalidateWidgetReason::Paint)
```

<a id="sym-1162497"></a>

## UE::ColorGrading::SColorGradingWheel::GetActualSize

Source/Runtime/AdvancedWidgets/Private/Widgets/ColorGrading/SColorGradingWheel.cpp, строка 81 · function

```
FVector2f UE::ColorGrading::SColorGradingWheel::GetActualSize(const FGeometry & MyGeometry) const
```

AST · строки 81–95

```
83 Объявляет — const FVector2f AllottedGeometrySize = MyGeometry.GetLocalSize();
85 Если (bIsAttributeDesiredWheelSizeSet)
88   Объявляет — int32 CachedDesiredWheelSize = DesiredWheelSizeAttribute.Get();
89   Объявляет — float ActualSize = FMath::Min(CachedDesiredWheelSize, AllottedGeometrySize.GetMin());
91   Возвращает FVector2f(ActualSize, ActualSize)
94 Возвращает AllottedGeometrySize
```

<a id="sym-1162498"></a>

## UE::ColorGrading::SColorGradingWheel::GetReferencerName

Source/Runtime/AdvancedWidgets/Private/Widgets/ColorGrading/SColorGradingWheel.cpp, строка 97 · function

```
FString UE::ColorGrading::SColorGradingWheel::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "SColorGradingWheel". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 97–100

```
99 Возвращает TEXT("SColorGradingWheel")
```

<a id="sym-1162499"></a>

## UE::ColorGrading::SColorGradingWheel::AddReferencedObjects

Source/Runtime/AdvancedWidgets/Private/Widgets/ColorGrading/SColorGradingWheel.cpp, строка 102 · function

```
void UE::ColorGrading::SColorGradingWheel::AddReferencedObjects(FReferenceCollector & InCollector)
```

Передаёт управление InCollector.AddReferencedObject с аргументами BackgroundMaterial. Сам вызов записан как отдельная инструкция.

AST · строки 102–105

```
104 Вызывает InCollector.AddReferencedObject(BackgroundMaterial)
```

<a id="sym-1162500"></a>

## UE::ColorGrading::SColorGradingWheel::ComputeDesiredSize

Source/Runtime/AdvancedWidgets/Private/Widgets/ColorGrading/SColorGradingWheel.cpp, строка 111 · function

```
FVector2D UE::ColorGrading::SColorGradingWheel::ComputeDesiredSize(float) const
```

AST · строки 111–119

```
113 Если (bIsAttributeDesiredWheelSizeSet)
115   Объявляет — int32 CachedDesiredWheelSize = DesiredWheelSizeAttribute.Get();
116   Возвращает FVector2D(CachedDesiredWheelSize, CachedDesiredWheelSize)
118 Возвращает FVector2D(BackgroundImage->ImageSize)
```

<a id="sym-1162501"></a>

## UE::ColorGrading::SColorGradingWheel::OnMouseButtonDoubleClick

Source/Runtime/AdvancedWidgets/Private/Widgets/ColorGrading/SColorGradingWheel.cpp, строка 122 · function

```
FReply UE::ColorGrading::SColorGradingWheel::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

Возвращает результат FReply::Handled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 122–125

```
124 Возвращает FReply::Handled()
```

<a id="sym-1162502"></a>

## UE::ColorGrading::SColorGradingWheel::OnMouseButtonDown

Source/Runtime/AdvancedWidgets/Private/Widgets/ColorGrading/SColorGradingWheel.cpp, строка 128 · function

```
FReply UE::ColorGrading::SColorGradingWheel::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 128–152

```
130 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
132   Если (OnMouseCaptureBegin.IsBound())
134     Вызывает SelectedColorAttribute.UpdateNow(*this)
135     Вызывает OnMouseCaptureBegin.Execute(SelectedColorAttribute.Get())
138   Если (!ProcessMouseAction(MyGeometry, MouseEvent, false))
140     Если (OnMouseCaptureEnd.IsBound())
142       Вызывает SelectedColorAttribute.UpdateNow(*this)
143       Вызывает OnMouseCaptureEnd.Execute(SelectedColorAttribute.Get())
145     Возвращает FReply::Unhandled()
148   Возвращает FReply::Handled().CaptureMouse(SharedThis(this))
151 Возвращает FReply::Unhandled()
```

<a id="sym-1162503"></a>

## UE::ColorGrading::SColorGradingWheel::OnMouseButtonUp

Source/Runtime/AdvancedWidgets/Private/Widgets/ColorGrading/SColorGradingWheel.cpp, строка 155 · function

```
FReply UE::ColorGrading::SColorGradingWheel::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 155–169

```
157 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton && HasMouseCapture())
159   Если (OnMouseCaptureEnd.IsBound())
161     Вызывает SelectedColorAttribute.UpdateNow(*this)
162     Вызывает OnMouseCaptureEnd.Execute(SelectedColorAttribute.Get())
165   Возвращает FReply::Handled().ReleaseMouseCapture()
168 Возвращает FReply::Unhandled()
```

<a id="sym-1162504"></a>

## UE::ColorGrading::SColorGradingWheel::OnMouseMove

Source/Runtime/AdvancedWidgets/Private/Widgets/ColorGrading/SColorGradingWheel.cpp, строка 172 · function

```
FReply UE::ColorGrading::SColorGradingWheel::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 172–182

```
174 Если (!HasMouseCapture())
176   Возвращает FReply::Unhandled()
179 Вызывает ProcessMouseAction(MyGeometry, MouseEvent, true)
181 Возвращает FReply::Handled()
```

<a id="sym-1162505"></a>

## UE::ColorGrading::SColorGradingWheel::OnPaint

Source/Runtime/AdvancedWidgets/Private/Widgets/ColorGrading/SColorGradingWheel.cpp, строка 185 · function

```
int32 UE::ColorGrading::SColorGradingWheel::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 185–223

```
187 Объявляет — const bool bIsEnabled = ShouldBeEnabled(bParentEnabled);
188 Объявляет — const ESlateDrawEffect DrawEffects = bIsEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect;
190 Объявляет — FVector2f GeometrySize = GetActualSize(AllottedGeometry);
192 Объявляет — const FVector2f SelectorSize = SelectorImage->ImageSize;
193 Объявляет — const FVector2f CircleSize = GeometrySize - SelectorSize;
195 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(CircleSize, FSlateLayoutTransform(0.5f * SelectorSize)), BackgroundImage.Get(), DrawEffects, InWidgetStyle.GetColorAndOpacityTint() * BackgroundImage->GetTint(InWidgetStyle) )
204 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId + 1, AllottedGeometry.ToPaintGeometry(CircleSize, FSlateLayoutTransform(0.5f * SelectorSize)), CrossImage, DrawEffects, InWidgetStyle.GetColorAndOpacityTint() * CrossImage->GetTint(InWidgetStyle) )
213 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId + 2, AllottedGeometry.ToPaintGeometry(SelectorSize, FSlateLayoutTransform(0.5f * (GeometrySize + CalcRelativePositionFromCenter() * CircleSize - SelectorSize))), SelectorImage, DrawEffects, InWidgetStyle.GetColorAndOpacityTint() * SelectorImage->GetTint(InWidgetStyle) )
222 Возвращает LayerId + 1
```

<a id="sym-1162506"></a>

## UE::ColorGrading::SColorGradingWheel::CalcRelativePositionFromCenter

Source/Runtime/AdvancedWidgets/Private/Widgets/ColorGrading/SColorGradingWheel.cpp, строка 229 · function

```
UE::Slate::FDeprecateVector2DResult UE::ColorGrading::SColorGradingWheel::CalcRelativePositionFromCenter() const
```

AST · строки 229–242

```
231 Объявляет — float Hue = SelectedColorAttribute.Get().R;
232 Объявляет — float Saturation = SelectedColorAttribute.Get().G;
233 Если (bIsAttributeExponentDisplacementSet && ExponentDisplacementAttribute.Get() != 1.0f && !FMath::IsNearlyEqual(ExponentDisplacementAttribute.Get(), 0.0f, 0.00001f))
236   Записывает в Saturation значение FMath::Pow(Saturation, 1.0f / ExponentDisplacementAttribute.Get())
238 Объявляет — float Angle = HueAngleOffset - (Hue / 180.0f * PI);
239 Объявляет — float Radius = Saturation;
241 Возвращает FVector2f(FMath::Cos(Angle), FMath::Sin(Angle)) * Radius
```

<a id="sym-1162507"></a>

## UE::ColorGrading::SColorGradingWheel::ProcessMouseAction

Source/Runtime/AdvancedWidgets/Private/Widgets/ColorGrading/SColorGradingWheel.cpp, строка 245 · function

```
bool UE::ColorGrading::SColorGradingWheel::ProcessMouseAction(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent,bool bProcessWhenOutsideColorWheel)
```

AST · строки 245–288

```
247 Если (bIsAttributeDesiredWheelSizeSet)
249   Вызывает DesiredWheelSizeAttribute.UpdateNow(*this)
252 Объявляет — const FVector2f GeometrySize = GetActualSize(MyGeometry);
254 Объявляет — const FVector2f LocalMouseCoordinate = MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition());
255 Объявляет — const FVector2f RelativePositionFromCenter = (2.0f * LocalMouseCoordinate - GeometrySize) / (GeometrySize - SelectorImage->ImageSize);
256 Объявляет — const float RelativeRadius = RelativePositionFromCenter.Size();
258 Если (RelativeRadius <= 1.0f || bProcessWhenOutsideColorWheel)
260   Объявляет — float Angle = FMath::Atan2(-RelativePositionFromCenter.Y, RelativePositionFromCenter.X) + HueAngleOffset;
262   Если (Angle < 0.0f)
264     Обновляет Angle операцией += с 2.0f * PI
267   Вызывает SelectedColorAttribute.UpdateNow(*this)
268   Объявляет — FLinearColor NewColor = SelectedColorAttribute.Get();
270   Записывает в NewColor.R значение Angle * 180.0f * INV_PI
271   Объявляет — float LinearRadius = FMath::Min(RelativeRadius, 1.0f);
272   Если (bIsAttributeExponentDisplacementSet && ExponentDisplacementAttribute.Get() != 1.0f)
275     Объявляет — float LogDistance = FMath::Pow(LinearRadius, ExponentDisplacementAttribute.Get());
276     Записывает в NewColor.G значение LogDistance
278   Иначе
280     Записывает в NewColor.G значение LinearRadius
284   Вызывает OnValueChanged.ExecuteIfBound(NewColor)
287 Возвращает (RelativeRadius <= 1.0f)
```

<a id="sym-1162508"></a>

## UE::PropertyViewer::SBoolPropertyValue::CreateInstance

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SBoolPropertyValue.cpp, строка 16 · function

```
TSharedPtr<SWidget> UE::PropertyViewer::SBoolPropertyValue::CreateInstance(const FPropertyValueFactory::FGenerateArgs Args)
```

AST · строки 16–22

```
18 Возвращает SNew(SBoolPropertyValue) .Path(Args.Path) .NotifyHook(Args.NotifyHook) .IsEnabled(Args.bCanEditValue)
```

<a id="sym-1162509"></a>

## UE::PropertyViewer::SBoolPropertyValue::Construct

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SBoolPropertyValue.cpp, строка 25 · function

```
void UE::PropertyViewer::SBoolPropertyValue::Construct(const FArguments & InArgs)
```

AST · строки 25–40

```
27 Записывает в Path значение InArgs._Path
28 Записывает в NotifyHook значение InArgs._NotifyHook
30 Объявляет — const FProperty* Property = Path.GetLastProperty();
31 Если (CastField<const FBoolProperty>(Property) && Property->ArrayDim == 1)
33   Операция — ChildSlot [ SNew(SCheckBox) .IsChecked(this, &SBoolPropertyValue::HandleIsChecked) .OnCheckStateChanged(this, &SBoolPropertyValue::HandleCheckStateChanged) ]
```

<a id="sym-1162510"></a>

## UE::PropertyViewer::SBoolPropertyValue::HandleIsChecked

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SBoolPropertyValue.cpp, строка 43 · function

```
ECheckBoxState UE::PropertyViewer::SBoolPropertyValue::HandleIsChecked() const
```

AST · строки 43–54

```
45 Если (const void* Container = Path.GetContainerPtr())
47   Если (const FBoolProperty* Property = CastField<const FBoolProperty>(Path.GetLastProperty()))
49     Объявляет — const bool bValue = Property->GetPropertyValue_InContainer(Container);
50     Возвращает bValue ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
53 Возвращает ECheckBoxState::Undetermined
```

<a id="sym-1162511"></a>

## UE::PropertyViewer::SBoolPropertyValue::HandleCheckStateChanged

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SBoolPropertyValue.cpp, строка 57 · function

```
void UE::PropertyViewer::SBoolPropertyValue::HandleCheckStateChanged(ECheckBoxState NewState)
```

AST · строки 57–75

```
59 Если (void* Container = Path.GetContainerPtr())
61   Если (const FBoolProperty* Property = CastField<const FBoolProperty>(Path.GetLastProperty()))
63     Если (NotifyHook)
65       Вызывает NotifyHook->OnPreValueChange(Path)
67     Объявляет — bool bValue = NewState == ECheckBoxState::Checked;
68     Вызывает Property->SetPropertyValue_InContainer(Container, bValue)
69     Если (NotifyHook)
71       Вызывает NotifyHook->OnPostValueChange(Path)
```

<a id="sym-1162512"></a>

## UE::PropertyViewer::SDefaultPropertyValue::CreateInstance

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SDefaultPropertyValue.cpp, строка 15 · function

```
TSharedPtr<SWidget> UE::PropertyViewer::SDefaultPropertyValue::CreateInstance(const FPropertyValueFactory::FGenerateArgs Args)
```

AST · строки 15–20

```
17 Возвращает SNew(SDefaultPropertyValue) .Path(Args.Path) .IsEnabled(Args.bCanEditValue)
```

<a id="sym-1162513"></a>

## UE::PropertyViewer::SDefaultPropertyValue::Construct

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SDefaultPropertyValue.cpp, строка 23 · function

```
void UE::PropertyViewer::SDefaultPropertyValue::Construct(const FArguments & InArgs)
```

AST · строки 23–33

```
25 Записывает в Path значение InArgs._Path
27 Объявляет — const FProperty* Property = Path.GetLastProperty();
28 Операция — ChildSlot [ SNew(STextBlock) .Text(this, &SDefaultPropertyValue::GetText) ]
```

<a id="sym-1162514"></a>

## UE::PropertyViewer::SDefaultPropertyValue::GetText

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SDefaultPropertyValue.cpp, строка 36 · function

```
FText UE::PropertyViewer::SDefaultPropertyValue::GetText() const
```

AST · строки 36–48

```
38 Если (const void* ContainerPtr = Path.GetContainerPtr())
40   Если (const FProperty* LastProperty = Path.GetLastProperty())
42     Объявляет — FString TextVersion;
43     Вызывает LastProperty->ExportTextItem_InContainer(TextVersion, ContainerPtr, nullptr, nullptr, PPF_SimpleObjectText)
44     Возвращает FText::FromString(TextVersion)
47 Возвращает FText::GetEmpty()
```

<a id="sym-1162515"></a>

## UE::PropertyViewer::SEnumPropertyValue::CreateInstance

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SEnumPropertyValue.cpp, строка 19 · function

```
TSharedPtr<SWidget> UE::PropertyViewer::SEnumPropertyValue::CreateInstance(const FPropertyValueFactory::FGenerateArgs Args)
```

AST · строки 19–25

```
21 Возвращает SNew(SEnumPropertyValue) .Path(Args.Path) .NotifyHook(Args.NotifyHook) .IsEnabled(Args.bCanEditValue)
```

<a id="sym-1162516"></a>

## UE::PropertyViewer::SEnumPropertyValue::Construct

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SEnumPropertyValue.cpp, строка 28 · function

```
void UE::PropertyViewer::SEnumPropertyValue::Construct(const FArguments & InArgs)
```

AST · строки 28–55

```
30 Записывает в Path значение InArgs._Path
31 Записывает в NotifyHook значение InArgs._NotifyHook
33 Объявляет — const FProperty* Property = Path.GetLastProperty();
34 Объявляет — const FEnumProperty* EnumProperty = CastField<const FEnumProperty>(Property);
35 Объявляет — const FNumericProperty* NumericProperty = CastField<const FNumericProperty>(Property);
36 Объявляет — const UEnum* Enum = EnumProperty ? EnumProperty->GetEnum() : NumericProperty ? NumericProperty->GetIntPropertyEnum() : nullptr;
37 Записывает в EnumType значение Enum
39 Если (Enum && Property->ArrayDim == 1)
41   Операция — ChildSlot [ SNew(SComboButton) .ComboButtonStyle(&::UE::AdvancedWidgets::FAdvancedWidgetsStyle::Get().GetWidgetStyle<FComboButtonStyle>("PropertyValue.ComboButton")) .ContentPadding(FMargin(0.f)) .HAlign(HAlign_Left) .OnGetMenuContent(this, &SEnumPropertyValue::OnGetMenuContent) .ButtonContent() [ SNew(STextBlock) .Text(this, &SEnumPropertyValue::GetText) ] ]
```

<a id="sym-1162517"></a>

## UE::PropertyViewer::SEnumPropertyValue::GetText

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SEnumPropertyValue.cpp, строка 58 · function

```
FText UE::PropertyViewer::SEnumPropertyValue::GetText() const
```

AST · строки 58–67

```
60 Если (const UEnum* EnumPtr = EnumType.Get())
62   Объявляет — int64 CurrentValue = GetCurrentValue();
63   Возвращает EnumPtr->GetDisplayNameTextByValue(CurrentValue)
66 Возвращает FText::GetEmpty()
```

<a id="sym-1162518"></a>

## UE::PropertyViewer::SEnumPropertyValue::GetCurrentValue

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SEnumPropertyValue.cpp, строка 70 · function

```
int32 UE::PropertyViewer::SEnumPropertyValue::GetCurrentValue() const
```

AST · строки 70–87

```
72 Если (const UEnum* EnumPtr = EnumType.Get())
74   Если (const void* Container = Path.GetContainerPtr())
76     Если (const FNumericProperty* NumericProperty = CastField<const FNumericProperty>(Path.GetLastProperty()))
78       Возвращает NumericProperty->GetSignedIntPropertyValue(NumericProperty->ContainerPtrToValuePtr<const void*>(Container))
80     Иначе
80       Если (const FEnumProperty* EnumProperty = CastField<const FEnumProperty>(Path.GetLastProperty()))
82         Возвращает EnumProperty->GetUnderlyingProperty()->GetSignedIntPropertyValue(EnumProperty->ContainerPtrToValuePtr<const void*>(Container))
86 Возвращает 0
```

<a id="sym-1162519"></a>

## UE::PropertyViewer::SEnumPropertyValue::OnGetMenuContent

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SEnumPropertyValue.cpp, строка 90 · function

```
TSharedRef<SWidget> UE::PropertyViewer::SEnumPropertyValue::OnGetMenuContent()
```

AST с фрагментами · строки 90–131

```
92 Объявляет — const bool bCloseAfterSelection = true;
93 Объявляет — FMenuBuilder MenuBuilder(bCloseAfterSelection, nullptr);
95 Если (const UEnum* EnumPtr = EnumType.Get())
98   Объявляет — const bool bHasMaxValue = EnumPtr->ContainsExistingMax();
99   Объявляет — const int32 NumEnums = bHasMaxValue ? EnumPtr->NumEnums() - 1 : EnumPtr->NumEnums();
101   Цикл — for (int32 Index = 0; Index < NumEnums; ++Index)
103     Ветка препроцессора — #if WITH_EDITORONLY_DATA
104       Если (!EnumPtr->HasMetaData(TEXT("Hidden"), Index))
104         Операция — 
107     Ветка препроцессора — #if WITH_EDITOR
108       Объявляет — FText Tooltip = EnumPtr->GetToolTipTextByIndex(Index);
109       Ветка препроцессора — #else
110         Объявляет — FText Tooltip = FText::GetEmpty();
113     Вызывает MenuBuilder.AddMenuEntry( EnumPtr->GetDisplayNameTextByIndex(Index), Tooltip, FSlateIcon(), FUIAction ( FExecuteAction::CreateSP(this, &SEnumPropertyValue::SetEnumEntry, Index), FCanExecuteAction(), //FIsActionChecked::CreateSP(this, &SEnumPropertyValue::IsEnumEntryChecked, Index) FIsActionChecked() ), NAME_None, EUserInterfaceActionType::None)
130 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-1162520"></a>

## UE::PropertyViewer::SEnumPropertyValue::SetEnumEntry

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SEnumPropertyValue.cpp, строка 134 · function

```
void UE::PropertyViewer::SEnumPropertyValue::SetEnumEntry(int32 Index)
```

AST · строки 134–167

```
136 Если (const UEnum* EnumPtr = EnumType.Get())
138   Если (void* Container = Path.GetContainerPtr())
140     Объявляет — int64 NewValue = EnumPtr->GetValueByIndex(Index);
141     Если (const FNumericProperty* NumericProperty = CastField<const FNumericProperty>(Path.GetLastProperty()))
143       Если (NotifyHook)
145         Вызывает NotifyHook->OnPreValueChange(Path)
147       Вызывает NumericProperty->SetIntPropertyValue(NumericProperty->ContainerPtrToValuePtr<const void*>(Container), NewValue)
148       Если (NotifyHook)
150         Вызывает NotifyHook->OnPostValueChange(Path)
153     Иначе
153       Если (const FEnumProperty* EnumProperty = CastField<const FEnumProperty>(Path.GetLastProperty()))
155         Если (NotifyHook)
157           Вызывает NotifyHook->OnPreValueChange(Path)
159         Вызывает EnumProperty->GetUnderlyingProperty()->SetIntPropertyValue(EnumProperty->ContainerPtrToValuePtr<const void*>(Container), NewValue)
160         Если (NotifyHook)
162           Вызывает NotifyHook->OnPostValueChange(Path)
```

<a id="sym-1162521"></a>

## UE::PropertyViewer::SFieldIcon::Construct

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SFieldIcon.cpp, строка 13 · function

```
void UE::PropertyViewer::SFieldIcon::Construct(const FArguments & InArgs,const UClass * Class)
```

AST · строки 13–22

```
15 Вызывает check(Class)
17 Операция — ChildSlot [ SNew(SImage) .Image(FFieldIconFinder::GetIcon(Class)) ]
```

<a id="sym-1162522"></a>

## UE::PropertyViewer::SFieldIcon::Construct

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SFieldIcon.cpp, строка 25 · function

```
void UE::PropertyViewer::SFieldIcon::Construct(const FArguments & InArgs,const UScriptStruct * Struct)
```

AST · строки 25–34

```
27 Вызывает check(Struct)
29 Операция — ChildSlot [ SNew(SImage) .Image(FFieldIconFinder::GetIcon(Struct)) ]
```

<a id="sym-1162523"></a>

## UE::PropertyViewer::SFieldIcon::Construct

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SFieldIcon.cpp, строка 37 · function

```
void UE::PropertyViewer::SFieldIcon::Construct(const FArguments & InArgs,const FProperty * Property)
```

AST · строки 37–65

```
39 Вызывает check(Property)
41 Объявляет — FFieldIconFinder::FFieldIconArray Icons = InArgs._OverrideColorSettings.IsSet() ? FFieldIconFinder::GetPropertyIcon(Property, InArgs._OverrideColorSettings.GetValue()) : FFieldIconFinder::GetPropertyIcon(Property);
42 Если (Icons.Num() == 1)
44   Операция — ChildSlot [ SNew(SImage) .Image(Icons[0].Icon) .ColorAndOpacity(Icons[0].Color) ]
51 Иначе
53   Объявляет — TArray<SLayeredImage::ImageLayer> Layers;
54   Вызывает Layers.Reserve(Icons.Num())
55   Перебор — for (const FFieldIconFinder::FFieldIcon& Icon : Icons)
57     Вызывает Layers.Emplace(Icon.Icon, Icon.Color)
60   Операция — ChildSlot [ SNew(SLayeredImage, MoveTemp(Layers)) ]
```

<a id="sym-1162524"></a>

## UE::PropertyViewer::SFieldIcon::Construct

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SFieldIcon.cpp, строка 68 · function

```
void UE::PropertyViewer::SFieldIcon::Construct(const FArguments & InArgs,const UFunction * Function)
```

AST · строки 68–82

```
70 Вызывает check(Function)
72 Объявляет — FFieldIconFinder::FFieldIconArray Icons = InArgs._OverrideColorSettings.IsSet() ? FFieldIconFinder::GetFunctionIcon(Function, InArgs._OverrideColorSettings.GetValue()) : FFieldIconFinder::GetFunctionIcon(Function);
73 Если (Icons.Num() >= 1)
75   Операция — ChildSlot [ SNew(SImage) .Image(Icons[0].Icon) .ColorAndOpacity(Icons[0].Color) ]
```

<a id="sym-1162525"></a>

## UE::PropertyViewer::SFieldName::Construct

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SFieldName.cpp, строка 18 · function

```
void UE::PropertyViewer::SFieldName::Construct(const FArguments & InArgs,const UClass * Class)
```

AST · строки 18–45

```
20 Вызывает check(Class)
22 Объявляет — TSharedPtr<SWidget> Icon;
23 Если (InArgs._bShowIcon)
25   Записывает в Icon значение SNew(SFieldIcon, Class) .OverrideColorSettings(InArgs._OverrideIconColorSettings)
29 Объявляет — FText DisplayName;
30 Если (InArgs._OverrideDisplayName.IsSet())
32   Записывает в DisplayName значение InArgs._OverrideDisplayName.GetValue()
34 Иначе
36   Ветка препроцессора — #if WITH_EDITORONLY_DATA
37     Записывает в DisplayName значение InArgs._bSanitizeName ? Class->GetDisplayNameText() : FText::FromName(Class->GetFName())
38     Ветка препроцессора — #else
39       Записывает в DisplayName значение FText::FromName(Class->GetFName())
43 Записывает в Field значение Class
44 Вызывает Construct(InArgs, DisplayName, Icon)
```

<a id="sym-1162526"></a>

## UE::PropertyViewer::SFieldName::Construct

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SFieldName.cpp, строка 48 · function

```
void UE::PropertyViewer::SFieldName::Construct(const FArguments & InArgs,const UScriptStruct * Struct)
```

AST · строки 48–75

```
50 Вызывает check(Struct)
52 Объявляет — TSharedPtr<SWidget> Icon;
53 Если (InArgs._bShowIcon)
55   Записывает в Icon значение SNew(SFieldIcon, Struct) .OverrideColorSettings(InArgs._OverrideIconColorSettings)
59 Объявляет — FText DisplayName;
60 Если (InArgs._OverrideDisplayName.IsSet())
62   Записывает в DisplayName значение InArgs._OverrideDisplayName.GetValue()
64 Иначе
66   Ветка препроцессора — #if WITH_EDITORONLY_DATA
67     Записывает в DisplayName значение InArgs._bSanitizeName ? Struct->GetDisplayNameText() : FText::FromName(Struct->GetFName())
68     Ветка препроцессора — #else
69       Записывает в DisplayName значение FText::FromName(Struct->GetFName())
73 Записывает в Field значение Struct
74 Вызывает Construct(InArgs, DisplayName, Icon)
```

<a id="sym-1162527"></a>

## UE::PropertyViewer::SFieldName::Construct

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SFieldName.cpp, строка 78 · function

```
void UE::PropertyViewer::SFieldName::Construct(const FArguments & InArgs,const FProperty * Property)
```

AST · строки 78–105

```
80 Вызывает check(Property)
82 Объявляет — TSharedPtr<SWidget> Icon;
83 Если (InArgs._bShowIcon)
85   Записывает в Icon значение SNew(SFieldIcon, Property) .OverrideColorSettings(InArgs._OverrideIconColorSettings)
89 Объявляет — FText DisplayName;
90 Если (InArgs._OverrideDisplayName.IsSet())
92   Записывает в DisplayName значение InArgs._OverrideDisplayName.GetValue()
94 Иначе
96   Ветка препроцессора — #if WITH_EDITORONLY_DATA
97     Записывает в DisplayName значение InArgs._bSanitizeName ? Property->GetDisplayNameText() : FText::FromName(Property->GetFName())
98     Ветка препроцессора — #else
99       Записывает в DisplayName значение FText::FromName(Property->GetFName())
103 Записывает в Field значение Property
104 Вызывает Construct(InArgs, DisplayName, Icon)
```

<a id="sym-1162528"></a>

## UE::PropertyViewer::SFieldName::Construct

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SFieldName.cpp, строка 108 · function

```
void UE::PropertyViewer::SFieldName::Construct(const FArguments & InArgs,const UFunction * Function)
```

AST · строки 108–135

```
110 Вызывает check(Function)
112 Объявляет — TSharedPtr<SWidget> Icon;
113 Если (InArgs._bShowIcon)
115   Записывает в Icon значение SNew(SFieldIcon, Function) .OverrideColorSettings(InArgs._OverrideIconColorSettings)
119 Объявляет — FText DisplayName;
120 Если (InArgs._OverrideDisplayName.IsSet())
122   Записывает в DisplayName значение InArgs._OverrideDisplayName.GetValue()
124 Иначе
126   Ветка препроцессора — #if WITH_EDITORONLY_DATA
127     Записывает в DisplayName значение InArgs._bSanitizeName ? Function->GetDisplayNameText() : FText::FromName(Function->GetFName())
128     Ветка препроцессора — #else
129       Записывает в DisplayName значение FText::FromName(Function->GetFName())
133 Записывает в Field значение Function
134 Вызывает Construct(InArgs, DisplayName, Icon)
```

<a id="sym-1162529"></a>

## UE::PropertyViewer::SFieldName::Construct

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SFieldName.cpp, строка 138 · function

```
void UE::PropertyViewer::SFieldName::Construct(const FArguments & InArgs,const FText & DisplayName,TSharedPtr<SWidget> Icon)
```

AST · строки 138–172

```
140 Если (Icon)
142   Операция — ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Center) [ Icon.ToSharedRef() ] + SHorizontalBox::Slot() .Padding(4.0f) [ SAssignNew(NameBlock, STextBlock) .Text(DisplayName) .HighlightText(InArgs._HighlightText) .ToolTipText(GetToolTipText()) ] ]
162 Иначе
164   Операция — ChildSlot [ SAssignNew(NameBlock, STextBlock) .Text(DisplayName) .HighlightText(InArgs._HighlightText) .ToolTipText(GetToolTipText()) ]
```

<a id="sym-1162530"></a>

## UE::PropertyViewer::SFieldName::SetHighlightText

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SFieldName.cpp, строка 175 · function

```
void UE::PropertyViewer::SFieldName::SetHighlightText(TAttribute<FText> InHighlightText)
```

AST · строки 175–181

```
177 Если (NameBlock)
179   Вызывает NameBlock->SetHighlightText(MoveTemp(InHighlightText))
```

<a id="sym-1162531"></a>

## UE::PropertyViewer::SFieldName::GetToolTipText

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SFieldName.cpp, строка 183 · function

```
FText UE::PropertyViewer::SFieldName::GetToolTipText() const
```

AST · строки 183–209

```
185 Ветка препроцессора — #if WITH_EDITORONLY_DATA
186   Если (FProperty* PropertyPtr = Field.Get<FProperty>())
188     Возвращает FText::FormatOrdered(LOCTEXT("PropertyTooltip", "{0}\nProperty: {1} {2}") , PropertyPtr->GetToolTipText() , FText::FromString(PropertyPtr->GetCPPType()) , FText::FromString(PropertyPtr->GetName()))
193   Если (UFunction* FunctionPtr = Field.Get<UFunction>())
195     Объявляет — const FProperty* ReturnType = FunctionPtr->GetReturnProperty();
196     Возвращает FText::FormatOrdered(LOCTEXT("FunctionTooltip", "{0}\nFunction: {1}\nReturns: {2}") , FunctionPtr->GetToolTipText() , FText::FromString(FunctionPtr->GetName()) , (ReturnType ? FText::FromString(ReturnType->GetCPPType()) : FText::GetEmpty()))
201   Если (UField* FieldPtr = Field.Get<UField>())
203     Возвращает FText::FormatOrdered(LOCTEXT("FieldTooltip", "{0}\nType: {1}") , FieldPtr->GetToolTipText() , FText::FromString(FieldPtr->GetName()))
208 Возвращает FText::GetEmpty()
```

<a id="sym-1162532"></a>

## UE::PropertyViewer::SNumericPropertyValue::CreateInstance

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SNumericPropertyValue.cpp, строка 17 · function

```
TSharedPtr<SWidget> UE::PropertyViewer::SNumericPropertyValue::CreateInstance(const FPropertyValueFactory::FGenerateArgs Args)
```

AST · строки 17–23

```
19 Возвращает SNew(SNumericPropertyValue) .Path(Args.Path) .NotifyHook(Args.NotifyHook) .IsEnabled(Args.bCanEditValue)
```

<a id="sym-1162533"></a>

## UE::PropertyViewer::SNumericPropertyValue::Construct

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SNumericPropertyValue.cpp, строка 25 · function

```
void UE::PropertyViewer::SNumericPropertyValue::Construct(const FArguments & InArgs)
```

AST · строки 25–76

```
27 Записывает в Path значение InArgs._Path
28 Записывает в NotifyHook значение InArgs._NotifyHook
30 Если (const FNumericProperty* Property = CastField<const FNumericProperty>(Path.GetLastProperty()))
32   Если (Property->ArrayDim == 1)
34     Объявляет — const FSpinBoxStyle& SpinBoxStyle = ::UE::AdvancedWidgets::FAdvancedWidgetsStyle::Get().GetWidgetStyle<FSpinBoxStyle>("PropertyValue.SpinBox");
36     Если (Property->CanHoldValue(-1) && Property->IsInteger())
38       Операция — ChildSlot [ SNew(SSpinBox<int64>) .Style(&SpinBoxStyle) .Value(this, &SNumericPropertyValue::GetCurrentValue_int64) .OnValueChanged(this, &SNumericPropertyValue::OnValueChanged_int64) .OnValueCommitted(this, &SNumericPropertyValue::OnValueCommitted_int64) .OnEndSliderMovement(this, &SNumericPropertyValue::OnEndSliderMovement_int64) ]
49     Иначе
49       Если (Property->IsInteger())
51         Операция — ChildSlot [ SNew(SSpinBox<uint64>) .Style(&SpinBoxStyle) .Value(this, &SNumericPropertyValue::GetCurrentValue_uint64) .OnValueChanged(this, &SNumericPropertyValue::OnValueChanged_uint64) .OnValueCommitted(this, &SNumericPropertyValue::OnValueCommitted_uint64) .OnEndSliderMovement(this, &SNumericPropertyValue::OnEndSliderMovement_uint64) ]
62       Иначе
64         Операция — ChildSlot [ SNew(SSpinBox<double>) .Style(&SpinBoxStyle) .Value(this, &SNumericPropertyValue::GetCurrentValue_double) .OnValueChanged(this, &SNumericPropertyValue::OnValueChanged_double) .OnValueCommitted(this, &SNumericPropertyValue::OnValueCommitted_double) .OnEndSliderMovement(this, &SNumericPropertyValue::OnEndSliderMovement_double) ]
```

<a id="sym-1162534"></a>

## UE::PropertyViewer::SNumericPropertyValue::OnEndSliderMovement_uint64

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SNumericPropertyValue.cpp, строка 78 · function

```
void UE::PropertyViewer::SNumericPropertyValue::OnEndSliderMovement_uint64(uint64 Value)
```

Передаёт управление OnValueChanged_uint64 с аргументами Value. Сам вызов записан как отдельная инструкция.

AST · строки 78–81

```
80 Вызывает OnValueChanged_uint64(Value)
```

<a id="sym-1162535"></a>

## UE::PropertyViewer::SNumericPropertyValue::OnEndSliderMovement_int64

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SNumericPropertyValue.cpp, строка 82 · function

```
void UE::PropertyViewer::SNumericPropertyValue::OnEndSliderMovement_int64(int64 Value)
```

Передаёт управление OnValueChanged_int64 с аргументами Value. Сам вызов записан как отдельная инструкция.

AST · строки 82–85

```
84 Вызывает OnValueChanged_int64(Value)
```

<a id="sym-1162536"></a>

## UE::PropertyViewer::SNumericPropertyValue::OnEndSliderMovement_double

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SNumericPropertyValue.cpp, строка 86 · function

```
void UE::PropertyViewer::SNumericPropertyValue::OnEndSliderMovement_double(double Value)
```

Передаёт управление OnValueChanged_double с аргументами Value. Сам вызов записан как отдельная инструкция.

AST · строки 86–89

```
88 Вызывает OnValueChanged_double(Value)
```

<a id="sym-1162537"></a>

## UE::PropertyViewer::Private::GetCurrentValue

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SNumericPropertyValue.cpp, строка 95 · function

```
TValue UE::PropertyViewer::Private::GetCurrentValue(const FPropertyPath & Path,TPred Pred)
```

AST · строки 95–105

```
97 Если (const void* Container = Path.GetContainerPtr())
99   Если (const FNumericProperty* Property = CastField<const FNumericProperty>(Path.GetLastProperty()))
101     Возвращает Pred(Property, Property->ContainerPtrToValuePtr<const void*>(Container))
104 Возвращает TValue()
```

<a id="sym-1162538"></a>

## UE::PropertyViewer::SNumericPropertyValue::GetCurrentValue_uint64

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SNumericPropertyValue.cpp, строка 109 · function

```
uint64 UE::PropertyViewer::SNumericPropertyValue::GetCurrentValue_uint64() const
```

AST · строки 109–112

```
111 Возвращает Private::GetCurrentValue<uint64>(Path, [](const FNumericProperty* Property, const void* DataPtr) { return Property->GetUnsignedIntPropertyValue(DataPtr); })
```

<a id="sym-1162539"></a>

## UE::PropertyViewer::SNumericPropertyValue::GetCurrentValue_uint64::__anon0a9fb6a30102

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SNumericPropertyValue.cpp, строка 111 · function

```
UE::PropertyViewer::SNumericPropertyValue::GetCurrentValue_uint64::__anon0a9fb6a30102(const FNumericProperty* Property, const void* DataPtr)
```

Лямбда AST · строки 111–111

```
111 Захват лямбды — []
111 Возвращает Property->GetUnsignedIntPropertyValue(DataPtr)
```

<a id="sym-1162540"></a>

## UE::PropertyViewer::SNumericPropertyValue::GetCurrentValue_int64

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SNumericPropertyValue.cpp, строка 113 · function

```
int64 UE::PropertyViewer::SNumericPropertyValue::GetCurrentValue_int64() const
```

AST · строки 113–116

```
115 Возвращает Private::GetCurrentValue<int64>(Path, [](const FNumericProperty* Property, const void* DataPtr) { return Property->GetSignedIntPropertyValue(DataPtr); })
```

<a id="sym-1162541"></a>

## UE::PropertyViewer::SNumericPropertyValue::GetCurrentValue_int64::__anon0a9fb6a30202

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SNumericPropertyValue.cpp, строка 115 · function

```
UE::PropertyViewer::SNumericPropertyValue::GetCurrentValue_int64::__anon0a9fb6a30202(const FNumericProperty* Property, const void* DataPtr)
```

Лямбда AST · строки 115–115

```
115 Захват лямбды — []
115 Возвращает Property->GetSignedIntPropertyValue(DataPtr)
```

<a id="sym-1162542"></a>

## UE::PropertyViewer::SNumericPropertyValue::GetCurrentValue_double

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SNumericPropertyValue.cpp, строка 117 · function

```
double UE::PropertyViewer::SNumericPropertyValue::GetCurrentValue_double() const
```

AST · строки 117–120

```
119 Возвращает Private::GetCurrentValue<double>(Path, [](const FNumericProperty* Property, const void* DataPtr) { return Property->GetFloatingPointPropertyValue(DataPtr); })
```

<a id="sym-1162543"></a>

## UE::PropertyViewer::SNumericPropertyValue::GetCurrentValue_double::__anon0a9fb6a30302

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SNumericPropertyValue.cpp, строка 119 · function

```
UE::PropertyViewer::SNumericPropertyValue::GetCurrentValue_double::__anon0a9fb6a30302(const FNumericProperty* Property, const void* DataPtr)
```

Лямбда AST · строки 119–119

```
119 Захват лямбды — []
119 Возвращает Property->GetFloatingPointPropertyValue(DataPtr)
```

<a id="sym-1162544"></a>

## UE::PropertyViewer::Private::OnValueChanged

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SNumericPropertyValue.cpp, строка 126 · function

```
void UE::PropertyViewer::Private::OnValueChanged(FPropertyPath & Path,INotifyHook * NotifyHook,TPred Pred)
```

AST · строки 126–143

```
128 Если (void* Container = Path.GetContainerPtr())
130   Если (const FNumericProperty* Property = CastField<const FNumericProperty>(Path.GetLastProperty()))
132     Если (NotifyHook)
134       Вызывает NotifyHook->OnPreValueChange(Path)
136     Вызывает Pred(Property, Property->ContainerPtrToValuePtr<void*>(Container))
137     Если (NotifyHook)
139       Вызывает NotifyHook->OnPostValueChange(Path)
```

<a id="sym-1162545"></a>

## UE::PropertyViewer::SNumericPropertyValue::OnValueChanged_uint64

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SNumericPropertyValue.cpp, строка 146 · function

```
void UE::PropertyViewer::SNumericPropertyValue::OnValueChanged_uint64(uint64 Value)
```

AST · строки 146–149

```
148 Вызывает Private::OnValueChanged(Path, NotifyHook, [Value](const FNumericProperty* Property, void* DataPtr) { Property->SetIntPropertyValue(DataPtr, Value); })
```

<a id="sym-1162546"></a>

## UE::PropertyViewer::SNumericPropertyValue::OnValueChanged_uint64::__anon0a9fb6a30402

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SNumericPropertyValue.cpp, строка 148 · function

```
UE::PropertyViewer::SNumericPropertyValue::OnValueChanged_uint64::__anon0a9fb6a30402(const FNumericProperty* Property, void* DataPtr)
```

Лямбда AST · строки 148–148

```
148 Захват лямбды — [Value]
148 Вызывает Property->SetIntPropertyValue(DataPtr, Value)
```

<a id="sym-1162547"></a>

## UE::PropertyViewer::SNumericPropertyValue::OnValueChanged_int64

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SNumericPropertyValue.cpp, строка 150 · function

```
void UE::PropertyViewer::SNumericPropertyValue::OnValueChanged_int64(int64 Value)
```

AST · строки 150–153

```
152 Вызывает Private::OnValueChanged(Path, NotifyHook, [Value](const FNumericProperty* Property, void* DataPtr) { Property->SetIntPropertyValue(DataPtr, Value); })
```

<a id="sym-1162548"></a>

## UE::PropertyViewer::SNumericPropertyValue::OnValueChanged_int64::__anon0a9fb6a30502

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SNumericPropertyValue.cpp, строка 152 · function

```
UE::PropertyViewer::SNumericPropertyValue::OnValueChanged_int64::__anon0a9fb6a30502(const FNumericProperty* Property, void* DataPtr)
```

Лямбда AST · строки 152–152

```
152 Захват лямбды — [Value]
152 Вызывает Property->SetIntPropertyValue(DataPtr, Value)
```

<a id="sym-1162549"></a>

## UE::PropertyViewer::SNumericPropertyValue::OnValueChanged_double

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SNumericPropertyValue.cpp, строка 154 · function

```
void UE::PropertyViewer::SNumericPropertyValue::OnValueChanged_double(double Value)
```

AST · строки 154–157

```
156 Вызывает Private::OnValueChanged(Path, NotifyHook, [Value](const FNumericProperty* Property, void* DataPtr) { Property->SetFloatingPointPropertyValue(DataPtr, Value); })
```

<a id="sym-1162550"></a>

## UE::PropertyViewer::SNumericPropertyValue::OnValueChanged_double::__anon0a9fb6a30602

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SNumericPropertyValue.cpp, строка 156 · function

```
UE::PropertyViewer::SNumericPropertyValue::OnValueChanged_double::__anon0a9fb6a30602(const FNumericProperty* Property, void* DataPtr)
```

Лямбда AST · строки 156–156

```
156 Захват лямбды — [Value]
156 Вызывает Property->SetFloatingPointPropertyValue(DataPtr, Value)
```

<a id="sym-1162551"></a>

## UE::PropertyViewer::SNumericPropertyValue::OnValueCommitted_uint64

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SNumericPropertyValue.cpp, строка 160 · function

```
void UE::PropertyViewer::SNumericPropertyValue::OnValueCommitted_uint64(uint64 Value,ETextCommit::Type CommitInfo)
```

AST · строки 160–166

```
162 Если (CommitInfo == ETextCommit::OnEnter || CommitInfo == ETextCommit::OnUserMovedFocus)
164   Вызывает OnValueChanged_uint64(Value)
```

<a id="sym-1162552"></a>

## UE::PropertyViewer::SNumericPropertyValue::OnValueCommitted_int64

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SNumericPropertyValue.cpp, строка 167 · function

```
void UE::PropertyViewer::SNumericPropertyValue::OnValueCommitted_int64(int64 Value,ETextCommit::Type CommitInfo)
```

AST · строки 167–173

```
169 Если (CommitInfo == ETextCommit::OnEnter || CommitInfo == ETextCommit::OnUserMovedFocus)
171   Вызывает OnValueChanged_int64(Value)
```

<a id="sym-1162553"></a>

## UE::PropertyViewer::SNumericPropertyValue::OnValueCommitted_double

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SNumericPropertyValue.cpp, строка 174 · function

```
void UE::PropertyViewer::SNumericPropertyValue::OnValueCommitted_double(double Value,ETextCommit::Type CommitInfo)
```

AST · строки 174–180

```
176 Если (CommitInfo == ETextCommit::OnEnter || CommitInfo == ETextCommit::OnUserMovedFocus)
178   Вызывает OnValueChanged_double(Value)
```

<a id="sym-1162554"></a>

## UE::PropertyViewer::SObjectPropertyValue::CreateInstance

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SObjectPropertyValue.cpp, строка 19 · function

```
TSharedPtr<SWidget> UE::PropertyViewer::SObjectPropertyValue::CreateInstance(const FPropertyValueFactory::FGenerateArgs Args)
```

AST · строки 19–25

```
21 Возвращает SNew(SObjectPropertyValue) .Path(Args.Path) .NotifyHook(Args.NotifyHook) .IsEnabled(Args.bCanEditValue)
```

<a id="sym-1162555"></a>

## UE::PropertyViewer::SObjectPropertyValue::Construct

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SObjectPropertyValue.cpp, строка 28 · function

```
void UE::PropertyViewer::SObjectPropertyValue::Construct(const FArguments & InArgs)
```

AST · строки 28–55

```
30 Записывает в Path значение InArgs._Path
31 Записывает в NotifyHook значение InArgs._NotifyHook
33 Ветка препроцессора — #if WITH_EDITOR
34   Если (const FProperty* Property = Path.GetLastProperty())
36     Если (const FObjectPropertyBase* ObjectProperty = CastField<const FObjectPropertyBase>(Property))
38       Если (Property->ArrayDim == 1)
40         Операция — ChildSlot [ SNew(SObjectPropertyEntryBox) .ObjectPath(this, &SObjectPropertyValue::GetObjectPath) .ThumbnailPool(UThumbnailManager::Get().GetSharedThumbnailPool()) .AllowedClass(ObjectProperty->PropertyClass) .AllowCreate(false) .DisplayCompactSize(true) .DisplayThumbnail(false) .OnObjectChanged(this, &SObjectPropertyValue::OnObjectSelect) ]
```

<a id="sym-1162556"></a>

## UE::PropertyViewer::SObjectPropertyValue::GetObjectPath

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SObjectPropertyValue.cpp, строка 58 · function

```
FString UE::PropertyViewer::SObjectPropertyValue::GetObjectPath() const
```

AST · строки 58–74

```
60 Если (const void* Container = Path.GetContainerPtr())
62   Если (const FProperty* Property = Path.GetLastProperty())
64     Если (const FObjectPropertyBase* ObjectProperty = CastField<const FObjectPropertyBase>(Property))
66       Объявляет — FString ObjPath;
67       Вызывает ObjectProperty->ExportText_InContainer(0, ObjPath, Container, nullptr, nullptr, PPF_ExportsNotFullyQualified)
68       Возвращает ObjPath
73 Возвращает ""
```

<a id="sym-1162557"></a>

## UE::PropertyViewer::SObjectPropertyValue::OnObjectSelect

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SObjectPropertyValue.cpp, строка 76 · function

```
void UE::PropertyViewer::SObjectPropertyValue::OnObjectSelect(const FAssetData & InAsset)
```

AST · строки 76–98

```
78 Если (void* Container = Path.GetContainerPtr())
80   Если (const FProperty* Property = Path.GetLastProperty())
82     Если (const FObjectPropertyBase* ObjectProperty = CastField<const FObjectPropertyBase>(Property))
84       Если (NotifyHook)
86         Вызывает NotifyHook->OnPreValueChange(Path)
89       Вызывает ObjectProperty->SetObjectPropertyValue_InContainer(Container, InAsset.GetAsset())
91       Если (NotifyHook)
93         Вызывает NotifyHook->OnPostValueChange(Path)
```

<a id="sym-1162558"></a>

## UE::PropertyViewer::SPropertyViewer::ConstructInternal

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewer.cpp, строка 11 · function

```
void UE::PropertyViewer::SPropertyViewer::ConstructInternal(const FArguments & InArgs)
```

AST · строки 11–17

```
13 Операция — ChildSlot [ Implementation->Construct(InArgs) ]
```

<a id="sym-1162559"></a>

## UE::PropertyViewer::SPropertyViewer::Construct

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewer.cpp, строка 19 · function

```
void UE::PropertyViewer::SPropertyViewer::Construct(const FArguments & InArgs)
```

AST · строки 19–23

```
21 Записывает в Implementation значение MakeShared<Private::FPropertyViewerImpl>(InArgs)
22 Вызывает ConstructInternal(InArgs)
```

<a id="sym-1162560"></a>

## UE::PropertyViewer::SPropertyViewer::Construct

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewer.cpp, строка 24 · function

```
void UE::PropertyViewer::SPropertyViewer::Construct(const FArguments & InArgs,const UScriptStruct * Struct)
```

AST · строки 24–29

```
26 Записывает в Implementation значение MakeShared<Private::FPropertyViewerImpl>(InArgs)
27 Вызывает Implementation->AddContainer(MakeContainerIdentifier(), TOptional<FText>(), Struct)
28 Вызывает ConstructInternal(InArgs)
```

<a id="sym-1162561"></a>

## UE::PropertyViewer::SPropertyViewer::Construct

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewer.cpp, строка 30 · function

```
void UE::PropertyViewer::SPropertyViewer::Construct(const FArguments & InArgs,const UScriptStruct * Struct,void * InData)
```

AST · строки 30–35

```
32 Записывает в Implementation значение MakeShared<Private::FPropertyViewerImpl>(InArgs)
33 Вызывает Implementation->AddContainerInstance(MakeContainerIdentifier(), TOptional<FText>(), Struct, InData)
34 Вызывает ConstructInternal(InArgs)
```

<a id="sym-1162562"></a>

## UE::PropertyViewer::SPropertyViewer::Construct

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewer.cpp, строка 36 · function

```
void UE::PropertyViewer::SPropertyViewer::Construct(const FArguments & InArgs,const UClass * Class)
```

AST · строки 36–41

```
38 Записывает в Implementation значение MakeShared<Private::FPropertyViewerImpl>(InArgs)
39 Вызывает Implementation->AddContainer(MakeContainerIdentifier(), TOptional<FText>(), Class)
40 Вызывает ConstructInternal(InArgs)
```

<a id="sym-1162563"></a>

## UE::PropertyViewer::SPropertyViewer::Construct

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewer.cpp, строка 42 · function

```
void UE::PropertyViewer::SPropertyViewer::Construct(const FArguments & InArgs,UObject * ObjectInstance)
```

AST · строки 42–47

```
44 Записывает в Implementation значение MakeShared<Private::FPropertyViewerImpl>(InArgs)
45 Вызывает Implementation->AddContainerInstance(MakeContainerIdentifier(), TOptional<FText>(), ObjectInstance)
46 Вызывает ConstructInternal(InArgs)
```

<a id="sym-1162564"></a>

## UE::PropertyViewer::SPropertyViewer::Construct

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewer.cpp, строка 48 · function

```
void UE::PropertyViewer::SPropertyViewer::Construct(const FArguments & InArgs,const UFunction * Function)
```

AST · строки 48–53

```
50 Записывает в Implementation значение MakeShared<Private::FPropertyViewerImpl>(InArgs)
51 Вызывает Implementation->AddContainer(MakeContainerIdentifier(), TOptional<FText>(), Function)
52 Вызывает ConstructInternal(InArgs)
```

<a id="sym-1162565"></a>

## UE::PropertyViewer::SPropertyViewer::Tick

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewer.cpp, строка 56 · function

```
void UE::PropertyViewer::SPropertyViewer::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 56–60

```
58 Вызывает Super::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
59 Вызывает Implementation->Tick()
```

<a id="sym-1162566"></a>

## UE::PropertyViewer::SPropertyViewer::AddContainer

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewer.cpp, строка 63 · function

```
SPropertyViewer::FHandle UE::PropertyViewer::SPropertyViewer::AddContainer(const UScriptStruct * Struct,TOptional<FText> DisplayName)
```

AST · строки 63–68

```
65 Объявляет — SPropertyViewer::FHandle Result = MakeContainerIdentifier();
66 Вызывает Implementation->AddContainer(Result, DisplayName, Struct)
67 Возвращает Result
```

<a id="sym-1162567"></a>

## UE::PropertyViewer::SPropertyViewer::AddContainer

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewer.cpp, строка 69 · function

```
SPropertyViewer::FHandle UE::PropertyViewer::SPropertyViewer::AddContainer(const UClass * Class,TOptional<FText> DisplayName)
```

AST · строки 69–74

```
71 Объявляет — SPropertyViewer::FHandle Result = MakeContainerIdentifier();
72 Вызывает Implementation->AddContainer(Result, DisplayName, Class)
73 Возвращает Result
```

<a id="sym-1162568"></a>

## UE::PropertyViewer::SPropertyViewer::AddContainer

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewer.cpp, строка 75 · function

```
SPropertyViewer::FHandle UE::PropertyViewer::SPropertyViewer::AddContainer(const UFunction * Function,TOptional<FText> DisplayName)
```

AST · строки 75–80

```
77 Объявляет — SPropertyViewer::FHandle Result = MakeContainerIdentifier();
78 Вызывает Implementation->AddContainer(Result, DisplayName, Function)
79 Возвращает Result
```

<a id="sym-1162569"></a>

## UE::PropertyViewer::SPropertyViewer::AddInstance

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewer.cpp, строка 83 · function

```
SPropertyViewer::FHandle UE::PropertyViewer::SPropertyViewer::AddInstance(const UScriptStruct * Struct,void * InData,TOptional<FText> DisplayName)
```

AST · строки 83–89

```
85 Вызывает check(InData)
86 Объявляет — SPropertyViewer::FHandle Result = MakeContainerIdentifier();
87 Вызывает Implementation->AddContainerInstance(Result, DisplayName, Struct, InData)
88 Возвращает Result
```

<a id="sym-1162570"></a>

## UE::PropertyViewer::SPropertyViewer::AddInstance

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewer.cpp, строка 90 · function

```
SPropertyViewer::FHandle UE::PropertyViewer::SPropertyViewer::AddInstance(UObject * ObjectInstance,TOptional<FText> DisplayName)
```

AST · строки 90–95

```
92 Объявляет — SPropertyViewer::FHandle Result = MakeContainerIdentifier();
93 Вызывает Implementation->AddContainerInstance(Result, DisplayName, ObjectInstance)
94 Возвращает Result
```

<a id="sym-1162571"></a>

## UE::PropertyViewer::SPropertyViewer::Remove

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewer.cpp, строка 98 · function

```
void UE::PropertyViewer::SPropertyViewer::Remove(FHandle Identifier)
```

Передаёт управление Implementation->Remove с аргументами Identifier. Сам вызов записан как отдельная инструкция.

AST · строки 98–101

```
100 Вызывает Implementation->Remove(Identifier)
```

<a id="sym-1162572"></a>

## UE::PropertyViewer::SPropertyViewer::RemoveAll

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewer.cpp, строка 104 · function

```
void UE::PropertyViewer::SPropertyViewer::RemoveAll()
```

Передаёт управление Implementation->RemoveAll без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 104–107

```
106 Вызывает Implementation->RemoveAll()
```

<a id="sym-1162573"></a>

## UE::PropertyViewer::SPropertyViewer::GetSelectedItems

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewer.cpp, строка 110 · function

```
TArray<SPropertyViewer::FSelectedItem> UE::PropertyViewer::SPropertyViewer::GetSelectedItems() const
```

Возвращает результат Implementation->GetSelectedItems без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–113

```
112 Возвращает Implementation->GetSelectedItems()
```

<a id="sym-1162574"></a>

## UE::PropertyViewer::SPropertyViewer::SetRawFilterText

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewer.cpp, строка 116 · function

```
void UE::PropertyViewer::SPropertyViewer::SetRawFilterText(const FText & InFilterText)
```

Передаёт управление Implementation->SetRawFilterText с аргументами InFilterText. Сам вызов записан как отдельная инструкция.

AST · строки 116–119

```
118 Вызывает Implementation->SetRawFilterText(InFilterText)
```

<a id="sym-1162575"></a>

## UE::PropertyViewer::SPropertyViewer::SetSelection

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewer.cpp, строка 121 · function

```
void UE::PropertyViewer::SPropertyViewer::SetSelection(FHandle Container,TArrayView<const FFieldVariant> FieldPath)
```

Передаёт управление Implementation->SetSelection с аргументами Container, FieldPath. Сам вызов записан как отдельная инструкция.

AST · строки 121–124

```
123 Вызывает Implementation->SetSelection(Container, FieldPath)
```

<a id="sym-1162576"></a>

## UE::PropertyViewer::SPropertyViewer::MakeContainerIdentifier

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewer.cpp, строка 126 · function

```
SPropertyViewer::FHandle UE::PropertyViewer::SPropertyViewer::MakeContainerIdentifier()
```

AST · строки 126–133

```
128 Объявляет — static int32 IdentifierGenerator = 0;
129 Объявляет — SPropertyViewer::FHandle Result;
130 Операция — ++IdentifierGenerator
131 Записывает в Result.Id значение IdentifierGenerator
132 Возвращает Result
```

<a id="sym-1162577"></a>

## UE::PropertyViewer::Private::FContainer::FContainer

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewerImpl.cpp, строка 50 · function

```
UE::PropertyViewer::Private::FContainer::FContainer(SPropertyViewer::FHandle InIdentifier,TOptional<FText> InDisplayName,const UStruct * ClassToDisplay)
```

AST · строки 50–55

```
51 Инициализирует — : Identifier(InIdentifier) , Container(ClassToDisplay) , DisplayName(InDisplayName)
54 Пустое тело функции.
```

<a id="sym-1162578"></a>

## UE::PropertyViewer::Private::FContainer::FContainer

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewerImpl.cpp, строка 58 · function

```
UE::PropertyViewer::Private::FContainer::FContainer(SPropertyViewer::FHandle InIdentifier,TOptional<FText> InDisplayName,UObject * InstanceToDisplay)
```

AST · строки 58–65

```
59 Инициализирует — : Identifier(InIdentifier) , Container(InstanceToDisplay->GetClass()) , ObjectInstance(InstanceToDisplay) , DisplayName(InDisplayName) , bIsObject(true)
64 Пустое тело функции.
```

<a id="sym-1162579"></a>

## UE::PropertyViewer::Private::FContainer::FContainer

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewerImpl.cpp, строка 68 · function

```
UE::PropertyViewer::Private::FContainer::FContainer(SPropertyViewer::FHandle InIdentifier,TOptional<FText> InDisplayName,const UScriptStruct * Struct,void * Data)
```

AST · строки 68–74

```
69 Инициализирует — : Identifier(InIdentifier) , Container(Struct) , StructInstance(Data) , DisplayName(InDisplayName)
73 Пустое тело функции.
```

<a id="sym-1162580"></a>

## UE::PropertyViewer::Private::InternalIsValid

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewerImpl.cpp, строка 77 · function

```
bool UE::PropertyViewer::Private::InternalIsValid(const UStruct * Container)
```

AST · строки 77–88

```
79 Если (const UClass* Class = Cast<UClass>(Container))
81   Возвращает !Class->HasAnyClassFlags(EClassFlags::CLASS_NewerVersionExists)
83 Иначе
83   Если (const UScriptStruct* ScriptStruct = Cast<UScriptStruct>(Container))
85     Возвращает (ScriptStruct->StructFlags & (EStructFlags::STRUCT_Trashed)) == 0
87 Возвращает false
```

<a id="sym-1162581"></a>

## UE::PropertyViewer::Private::FContainer::IsValid

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewerImpl.cpp, строка 90 · function

```
bool UE::PropertyViewer::Private::FContainer::IsValid() const
```

AST · строки 90–103

```
92 Объявляет — const UStruct * ContainerPtr = Container.Get();
93 Если (const UClass* Class = Cast<UClass>(ContainerPtr))
95   Возвращает !Class->HasAnyClassFlags(EClassFlags::CLASS_NewerVersionExists) && (!bIsObject || (ObjectInstance.Get() && ObjectInstance.Get()->GetClass() == Class))
98 Иначе
98   Если (const UScriptStruct* ScriptStruct = Cast<UScriptStruct>(ContainerPtr))
100     Возвращает (ScriptStruct->StructFlags & (EStructFlags::STRUCT_Trashed)) == 0
102 Возвращает false
```

<a id="sym-1162582"></a>

## UE::PropertyViewer::Private::FTreeNode::MakeContainer

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewerImpl.cpp, строка 109 · function

```
TSharedRef<FTreeNode> UE::PropertyViewer::Private::FTreeNode::MakeContainer(const TSharedPtr<FContainer> & InContainer,TOptional<FText> InDisplayName)
```

AST · строки 109–115

```
111 Объявляет — TSharedRef<FTreeNode> Result = MakeShared<FTreeNode>();
112 Записывает в Result->Container значение InContainer
113 Записывает в Result->OverrideDisplayName значение InDisplayName
114 Возвращает Result
```

<a id="sym-1162583"></a>

## UE::PropertyViewer::Private::FTreeNode::MakeField

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewerImpl.cpp, строка 118 · function

```
TSharedRef<FTreeNode> UE::PropertyViewer::Private::FTreeNode::MakeField(TSharedPtr<FTreeNode> InParent,const FProperty * Property,TOptional<FText> InDisplayName)
```

AST · строки 118–130

```
120 Вызывает check(Property)
121 Объявляет — TSharedRef<FTreeNode> Result = MakeShared<FTreeNode>();
122 Записывает в Result->FieldOwner значение Property->GetOwnerStruct()
123 Записывает в Result->PropertyName значение Property->GetFName()
124 Записывает в Result->bIsStructProperty значение CastField<const FStructProperty>(Property) != nullptr
125 Записывает в Result->bIsObjectProperty значение CastField<const FObjectPropertyBase>(Property) != nullptr
126 Записывает в Result->OverrideDisplayName значение InDisplayName
127 Записывает в Result->ParentNode значение InParent
128 Вызывает InParent->ChildNodes.Add(Result)
129 Возвращает Result
```

<a id="sym-1162584"></a>

## UE::PropertyViewer::Private::FTreeNode::MakeField

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewerImpl.cpp, строка 133 · function

```
TSharedRef<FTreeNode> UE::PropertyViewer::Private::FTreeNode::MakeField(TSharedPtr<FTreeNode> InParent,const UFunction * Function,TOptional<FText> InDisplayName)
```

AST · строки 133–143

```
135 Вызывает check(Function)
136 Объявляет — TSharedRef<FTreeNode> Result = MakeShared<FTreeNode>();
137 Записывает в Result->FieldOwner значение Function->GetOwnerClass()
138 Записывает в Result->FunctionName значение Function->GetFName()
139 Записывает в Result->OverrideDisplayName значение InDisplayName
140 Записывает в Result->ParentNode значение InParent
141 Вызывает InParent->ChildNodes.Add(Result)
142 Возвращает Result
```

<a id="sym-1162585"></a>

## UE::PropertyViewer::Private::FTreeNode::GetField

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewerImpl.cpp, строка 145 · function

```
FFieldVariant UE::PropertyViewer::Private::FTreeNode::GetField() const
```

AST · строки 145–159

```
147 Если (const UStruct* FieldOwnerPtr = FieldOwner.Get())
149   Если (!PropertyName.IsNone())
151     Возвращает FFieldVariant(FieldOwnerPtr->FindPropertyByName(PropertyName))
153   Иначе
153     Если (!FunctionName.IsNone())
155       Возвращает FFieldVariant(CastChecked<const UClass>(FieldOwnerPtr)->FindFunctionByName(FunctionName))
158 Возвращает FFieldVariant()
```

<a id="sym-1162586"></a>

## UE::PropertyViewer::Private::FTreeNode::GetPropertyPath

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewerImpl.cpp, строка 162 · function

```
FPropertyPath UE::PropertyViewer::Private::FTreeNode::GetPropertyPath() const
```

AST · строки 162–221

```
164 Объявляет — const FTreeNode* CurrentNode = this;
165 Объявляет — FPropertyPath::FPropertyArray Properties;
166 Цикл с условием — while (CurrentNode)
168   Объявляет — const UStruct* CurrentFieldOwner = CurrentNode->FieldOwner.Get();
169   Если (CurrentFieldOwner && !CurrentNode->PropertyName.IsNone())
171     Объявляет — FProperty* Property = CurrentFieldOwner->FindPropertyByName(CurrentNode->PropertyName);
172     Если (Property)
174       Вызывает Properties.Insert(Property, 0)
176     Иначе
178       Возвращает FPropertyPath()
182   Объявляет — TSharedPtr<FContainer> ContainerPin = CurrentNode->Container.Pin();
183   Если (ContainerPin)
185     Если (ContainerPin->IsObjectInstance())
187       Если (UObject* ObjectInstance = ContainerPin->GetObjectInstance())
189         Возвращает FPropertyPath(ObjectInstance, MoveTemp(Properties))
192     Иначе
192       Если (ContainerPin->IsScriptStructInstance())
194         Если (const UStruct* ContainerStruct = ContainerPin->GetStruct())
196           Возвращает FPropertyPath(CastChecked<const UScriptStruct>(ContainerStruct), ContainerPin->GetScriptStructInstance(), MoveTemp(Properties))
199       Иначе
199         Если (const UClass* ContainerClass = Cast<const UClass>(ContainerPin->GetStruct()))
201           Возвращает FPropertyPath(ContainerClass->GetDefaultObject(), MoveTemp(Properties))
203     Возвращает FPropertyPath()
206   Если (TSharedPtr<FTreeNode> ParentNodePin = CurrentNode->ParentNode.Pin())
209     Если (ParentNodePin->GetField().Get<UFunction>())
211       Возвращает FPropertyPath()
213     Записывает в CurrentNode значение ParentNodePin.Get()
215   Иначе
215     Если (ContainerPin == nullptr)
217       Возвращает FPropertyPath()
220 Возвращает FPropertyPath()
```

<a id="sym-1162587"></a>

## UE::PropertyViewer::Private::FTreeNode::GetFieldPath

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewerImpl.cpp, строка 223 · function

```
TArray<FFieldVariant> UE::PropertyViewer::Private::FTreeNode::GetFieldPath() const
```

AST · строки 223–238

```
225 Объявляет — TArray<FFieldVariant> Fields;
227 Объявляет — const FTreeNode* CurrentNode = this;
228 Цикл с условием — while (CurrentNode)
230   Если (FFieldVariant Field = CurrentNode->GetField())
232     Вызывает Fields.Insert(Field, 0)
235   Записывает в CurrentNode значение CurrentNode->ParentNode.Pin().Get()
237 Возвращает Fields
```

<a id="sym-1162588"></a>

## UE::PropertyViewer::Private::FTreeNode::GetOwnerContainer

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewerImpl.cpp, строка 240 · function

```
TSharedPtr<FContainer> UE::PropertyViewer::Private::FTreeNode::GetOwnerContainer() const
```

AST · строки 240–261

```
242 Объявляет — TSharedPtr<FContainer> Result;
243 Объявляет — const FTreeNode* CurrentNode = this;
244 Цикл с условием — while(CurrentNode)
246   Если (TSharedPtr<FContainer> ContainerPin = CurrentNode->Container.Pin())
248     Возвращает ContainerPin
250   Если (TSharedPtr<FTreeNode> ParentNodePin = CurrentNode->ParentNode.Pin())
252     Записывает в CurrentNode значение ParentNodePin.Get()
254   Иначе
256     Вызывает ensureMsgf(false, TEXT("The tree is not owned by a container"))
257     Выходит из ближайшего цикла или switch — break;
260 Возвращает TSharedPtr<FContainer>()
```

<a id="sym-1162589"></a>

## UE::PropertyViewer::Private::FTreeNode::GetFilterStrings

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewerImpl.cpp, строка 264 · function

```
void UE::PropertyViewer::Private::FTreeNode::GetFilterStrings(TArray<FString> & OutStrings) const
```

AST · строки 264–303

```
266 Объявляет — const UStruct* CurrentFieldOwner = FieldOwner.Get();
267 Если (CurrentFieldOwner && !PropertyName.IsNone())
269   Объявляет — FProperty* PropertyPtr = CurrentFieldOwner->FindPropertyByName(PropertyName);
270   Если (PropertyPtr)
272     Вызывает OutStrings.Add(PropertyPtr->GetName())
273     Ветка препроцессора — #if WITH_EDITORONLY_DATA
274       Вызывает OutStrings.Add(PropertyPtr->GetDisplayNameText().ToString())
278 Если (CurrentFieldOwner && !FunctionName.IsNone())
280   Объявляет — const UFunction* FunctionPtr = CastChecked<const UClass>(CurrentFieldOwner)->FindFunctionByName(FunctionName);
281   Если (FunctionPtr)
283     Вызывает OutStrings.Add(FunctionPtr->GetName())
284     Ветка препроцессора — #if WITH_EDITORONLY_DATA
285       Вызывает OutStrings.Add(FunctionPtr->GetDisplayNameText().ToString())
289 Если (const TSharedPtr<FContainer> ContainerPtr = Container.Pin())
291   Если (const UStruct* StructPtr = ContainerPtr->GetStruct())
293     Вызывает OutStrings.Add(StructPtr->GetName())
294     Ветка препроцессора — #if WITH_EDITORONLY_DATA
295       Вызывает OutStrings.Add(StructPtr->GetDisplayNameText().ToString())
299 Если (GetOverrideDisplayName().IsSet())
301   Вызывает OutStrings.Add(GetOverrideDisplayName().GetValue().ToString())
```

<a id="sym-1162590"></a>

## UE::PropertyViewer::Private::FTreeNode::BuildChildNodes

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewerImpl.cpp, строка 306 · function

```
TArray<FTreeNode::FNodeReference> UE::PropertyViewer::Private::FTreeNode::BuildChildNodes(IFieldIterator & FieldIterator,IFieldExpander & FieldExpander,bool bSortChildNode)
```

AST · строки 306–311

```
308 Объявляет — TArray<FNodeReference> TickReferences;
309 Вызывает BuildChildNodesRecursive(FieldIterator, FieldExpander, bSortChildNode, 2, TickReferences)
310 Возвращает TickReferences
```

<a id="sym-1162591"></a>

## UE::PropertyViewer::Private::FTreeNode::BuildChildNodesRecursive

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewerImpl.cpp, строка 314 · function

```
void UE::PropertyViewer::Private::FTreeNode::BuildChildNodesRecursive(IFieldIterator & FieldIterator,IFieldExpander & FieldExpander,bool bSortChildNode,int32 RecursiveCount,TArray<FNodeReference> & OutTickReference)
```

AST · строки 314–409

```
316 Если (RecursiveCount <= 0)
318   Завершает вызов без значения
320 Операция — --RecursiveCount
322 Вызывает ChildNodes.Reset()
324 Объявляет — const UStruct* ChildStructType = nullptr;
325 Объявляет — const UStruct* CurrentFieldOwner = nullptr;
326 Объявляет — FName CurrentFieldName = NAME_None;
327 Если (bIsStructProperty || bIsObjectProperty)
329   Вызывает check(!PropertyName.IsNone())
330   Записывает в CurrentFieldName значение PropertyName
331   Записывает в CurrentFieldOwner значение FieldOwner.Get()
332   Объявляет — FProperty* PropertyPtr = CurrentFieldOwner ? CurrentFieldOwner->FindPropertyByName(PropertyName) : nullptr;
333   Если (const FStructProperty* StructProperty = CastField<const FStructProperty>(PropertyPtr))
335     Если (FieldExpander.CanExpandScriptStruct(StructProperty))
337       Записывает в ChildStructType значение StructProperty->Struct
340   Иначе
340     Если (const FObjectPropertyBase* ObjectProperty = CastField<const FObjectPropertyBase>(PropertyPtr))
342       Объявляет — UObject* Instance = nullptr;
343       Если (TSharedPtr<FContainer> OwnerContainer = GetOwnerContainer())
345         Если (OwnerContainer->IsInstance())
347           Объявляет — const FPropertyPath PropertyPath = GetPropertyPath();
348           Если (const void* ContainerPtr = PropertyPath.GetContainerPtr())
350             Записывает в Instance значение ObjectProperty->GetObjectPropertyValue_InContainer(ContainerPtr)
355       Объявляет — TOptional<const UClass*> ClassToExpand = FieldExpander.CanExpandObject(ObjectProperty, Instance);
356       Если (ClassToExpand.IsSet())
358         Если (Instance)
360           Вызывает OutTickReference.Emplace(Instance, AsShared())
362         Записывает в ChildStructType значение ClassToExpand.GetValue()
366 Иначе
366   Если (!FunctionName.IsNone())
368     Записывает в CurrentFieldOwner значение FieldOwner.Get()
369     Записывает в CurrentFieldName значение FunctionName
370     Объявляет — UFunction* FunctionPtr = CurrentFieldOwner ? CastChecked<const UClass>(CurrentFieldOwner)->FindFunctionByName(FunctionName) : nullptr;
371     Если (FunctionPtr)
373       Объявляет — TOptional<const UStruct*> StructToExpand = FieldExpander.GetExpandedFunction(FunctionPtr);
374       Если (StructToExpand.IsSet())
376         Записывает в ChildStructType значение StructToExpand.GetValue()
380   Иначе
380     Если (const TSharedPtr<FContainer> ContainerPin = Container.Pin())
382       Записывает в ChildStructType значение ContainerPin->GetStruct()
383       Записывает в CurrentFieldName значение FName(ContainerPin->GetDisplayName().Get(FText::GetEmpty()).ToString())
386 Если (ChildStructType)
388   Перебор — for (const FFieldVariant& FieldIt : FieldIterator.GetFields(ChildStructType, CurrentFieldName, CurrentFieldOwner))
390     Если (const FProperty* PropertyIt = FieldIt.Get<FProperty>())
392       Объявляет — TSharedPtr<FTreeNode> Node = MakeField(AsShared(), PropertyIt, TOptional<FText>());
393       Вызывает Node->BuildChildNodesRecursive(FieldIterator, FieldExpander, bSortChildNode, RecursiveCount, OutTickReference)
395     Если (const UFunction* FunctionIt = FieldIt.Get<UFunction>())
397       Объявляет — TSharedPtr<FTreeNode> Node = MakeField(AsShared(), FunctionIt, TOptional<FText>());
398       Вызывает Node->BuildChildNodesRecursive(FieldIterator, FieldExpander, bSortChildNode, RecursiveCount, OutTickReference)
402   Если (bSortChildNode)
404     Вызывает ChildNodes.Sort(Sort)
408 Записывает в bChildGenerated значение true
```

<a id="sym-1162592"></a>

## UE::PropertyViewer::Private::FTreeNode::Sort

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewerImpl.cpp, строка 412 · function

```
bool UE::PropertyViewer::Private::FTreeNode::Sort(const TSharedPtr<FTreeNode> & NodeA,const TSharedPtr<FTreeNode> & NodeB)
```

AST · строки 412–450

```
414 Объявляет — bool bIsContainerA = NodeA->IsContainer();
415 Объявляет — bool bIsContainerB = NodeB->IsContainer();
416 Объявляет — bool bIsObjectPropertyA = NodeA->bIsObjectProperty;
417 Объявляет — bool bIsObjectPropertyB = NodeB->bIsObjectProperty;
418 Объявляет — bool bIsFunctionA = !NodeA->FunctionName.IsNone();
419 Объявляет — bool bIsFunctionB = !NodeB->FunctionName.IsNone();
420 Объявляет — const FName NodeStrA = bIsContainerA ? NodeA->GetContainer()->GetStruct()->GetFName() : NodeA->GetField().GetFName();
421 Объявляет — const FName NodeStrB = bIsContainerB ? NodeB->GetContainer()->GetStruct()->GetFName() : NodeB->GetField().GetFName();
423 Если (bIsFunctionA && bIsFunctionB)
425   Возвращает NodeStrA.LexicalLess(NodeStrB)
427 Если (bIsObjectPropertyA && bIsObjectPropertyB)
429   Возвращает NodeStrA.LexicalLess(NodeStrB)
432 Если (bIsFunctionA)
434   Возвращает true
436 Если (bIsFunctionB)
438   Возвращает false
440 Если (bIsObjectPropertyA)
442   Возвращает true
444 Если (bIsObjectPropertyB)
446   Возвращает false
449 Возвращает NodeStrA.LexicalLess(NodeStrB)
```

<a id="sym-1162593"></a>

## UE::PropertyViewer::Private::FPropertyViewerImpl::FPropertyViewerImpl

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewerImpl.cpp, строка 456 · function

```
UE::PropertyViewer::Private::FPropertyViewerImpl::FPropertyViewerImpl(const SPropertyViewer::FArguments & InArgs)
```

AST · строки 456–494

```
458 Записывает в FieldIterator значение InArgs._FieldIterator
459 Записывает в FieldExpander значение InArgs._FieldExpander
460 Если (FieldIterator == nullptr)
462   Записывает в FieldIterator значение new FFieldIterator_BlueprintVisible()
463   Записывает в bOwnFieldIterator значение true
465 Если (FieldExpander == nullptr)
467   Объявляет — FFieldExpander_Default* DefaultFieldExpander = new FFieldExpander_Default();
468   Вызывает DefaultFieldExpander->SetExpandObject(FFieldExpander_Default::EObjectExpandFlag::None)
469   Вызывает DefaultFieldExpander->SetExpandScriptStruct(true)
470   Записывает в FieldExpander значение DefaultFieldExpander
471   Записывает в bOwnFieldExpander значение true
474 Записывает в NotifyHook значение InArgs._NotifyHook
475 Записывает в OnGetPreSlot значение InArgs._OnGetPreSlot
476 Записывает в OnGetPostSlot значение InArgs._OnGetPostSlot
477 Записывает в OnContextMenuOpening значение InArgs._OnContextMenuOpening
478 Записывает в OnSelectionChanged значение InArgs._OnSelectionChanged
479 Записывает в OnDoubleClicked значение InArgs._OnDoubleClicked
480 Записывает в OnDragDetected значение InArgs._OnDragDetected
481 Записывает в OnGenerateContainer значение InArgs._OnGenerateContainer
482 Записывает в PropertyVisibility значение InArgs._PropertyVisibility
483 Записывает в bSanitizeName значение InArgs._bSanitizeName
484 Записывает в bShowFieldIcon значение InArgs._bShowFieldIcon
485 Записывает в bSortChildNode значение InArgs._bSortChildNode
487 Ветка препроцессора — #if WITH_EDITOR
488   Если (GEditor)
490     Вызывает GEditor->OnBlueprintCompiled().AddRaw(this, &FPropertyViewerImpl::HandleBlueprintCompiled)
491     Вызывает FCoreUObjectDelegates::OnObjectsReplaced.AddRaw(this, &FPropertyViewerImpl::HandleReplaceViewedObjects)
```

<a id="sym-1162594"></a>

## UE::PropertyViewer::Private::FPropertyViewerImpl::~FPropertyViewerImpl

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewerImpl.cpp, строка 497 · function

```
UE::PropertyViewer::Private::FPropertyViewerImpl::~FPropertyViewerImpl()
```

AST · строки 497–514

```
499 Если (bOwnFieldIterator)
501   Операция — delete FieldIterator
503 Если (bOwnFieldExpander)
505   Операция — delete FieldExpander
507 Ветка препроцессора — #if WITH_EDITOR
508   Если (GEditor)
510     Вызывает GEditor->OnBlueprintCompiled().RemoveAll(this)
511     Вызывает FCoreUObjectDelegates::OnObjectsReplaced.RemoveAll(this)
```

<a id="sym-1162595"></a>

## UE::PropertyViewer::Private::FPropertyViewerImpl::Construct

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewerImpl.cpp, строка 517 · function

```
TSharedRef<SWidget> UE::PropertyViewer::Private::FPropertyViewerImpl::Construct(const SPropertyViewer::FArguments & InArgs)
```

AST · строки 517–621

```
519 Записывает в SearchFilter значение MakeShared<FTextFilter>(FTextFilter::FItemToStringArray::CreateSP(this, &FPropertyViewerImpl::HandleGetFilterStrings))
521 Записывает в FilterHandler значение MakeShared<FTreeFilter>()
522 Вызывает FilterHandler->SetFilter(SearchFilter.Get())
523 Вызывает FilterHandler->SetRootItems(&TreeSource, &FilteredTreeSource)
524 Вызывает FilterHandler->SetGetChildrenDelegate(FTreeFilter::FOnGetChildren::CreateRaw(this, &FPropertyViewerImpl::HandleGetChildren))
526 Записывает в OverrideIconColorSettings значение InArgs._OverrideIconColorSettings
528 Объявляет — TSharedPtr<SHorizontalBox> SearchBox;
529 Если (InArgs._bShowSearchBox || InArgs._SearchBoxPreSlot.Widget != SNullWidget::NullWidget || InArgs._SearchBoxPostSlot.Widget != SNullWidget::NullWidget)
531   Записывает в SearchBox значение SNew(SHorizontalBox)
532   Если (InArgs._SearchBoxPreSlot.Widget != SNullWidget::NullWidget)
534     Операция — SearchBox->AddSlot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .Padding(0, 0, 4, 0) [ InArgs._SearchBoxPreSlot.Widget ]
544   Если (InArgs._bShowSearchBox)
546     Операция — SearchBox->AddSlot() .FillWidth(1.f) .VAlign(VAlign_Center) [ CreateSearch() ]
553     Если (InArgs._bFocusSearchBox)
555       Вызывает SearchBox->RegisterActiveTimer( 0.f, FWidgetActiveTimerDelegate::CreateSPLambda(this, [this](double InCurrentTime, float InDeltaTime) { if (SearchBoxWidget.IsValid()) { FWidgetPath WidgetToFocusPath; FSlateApplication::Get().GeneratePathToWidgetUnchecked(SearchBoxWidget.ToSharedRef(), WidgetToFocusPath); if(WidgetToFocusPath.IsValid()) { FSlateApplication::Get().SetKeyboardFocus(WidgetToFocusPath, EFocusCause::SetDirectly); WidgetToFocusPath.GetWindow()->SetWidgetToFocusOnActivate(SearchBoxWidget); } return EActiveTimerReturnType::Stop; } return EActiveTimerReturnType::Continue; }))
573   Иначе
575     Операция — SearchBox->AddSlot() .FillWidth(1.f) [ SNullWidget::NullWidget ]
582   Если (InArgs._SearchBoxPostSlot.Widget != SNullWidget::NullWidget)
584     Операция — SearchBox->AddSlot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(4, 0, 0, 0) [ InArgs._SearchBoxPostSlot.Widget ]
595 Объявляет — TSharedRef<SWidget> ConstructedTree = SNew(SBorder) .BorderImage(FAppStyle::Get().GetBrush("Brushes.Recessed")) .Padding(0) [ CreateTree(OnGetPreSlot.IsBound(), PropertyVisibility != SPropertyViewer::EPropertyVisibility::Hidden, OnGetPostSlot.IsBound(), InArgs._SelectionMode) ];
602 Если (SearchBox)
604   Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() .Padding(4) .AutoHeight() [ SearchBox.ToSharedRef() ] + SVerticalBox::Slot() .FillHeight(1.0f) [ ConstructedTree ]
617 Иначе
619   Возвращает ConstructedTree
```

<a id="sym-1162596"></a>

## UE::PropertyViewer::Private::FPropertyViewerImpl::Construct::__anond6a782570102

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewerImpl.cpp, строка 556 · function

```
UE::PropertyViewer::Private::FPropertyViewerImpl::Construct::__anond6a782570102(double InCurrentTime, float InDeltaTime)
```

Лямбда AST · строки 556–570

```
555 Захват лямбды — [this]
557 Если (SearchBoxWidget.IsValid())
559   Объявляет — FWidgetPath WidgetToFocusPath;
560   Вызывает FSlateApplication::Get().GeneratePathToWidgetUnchecked(SearchBoxWidget.ToSharedRef(), WidgetToFocusPath)
561   Если (WidgetToFocusPath.IsValid())
563     Вызывает FSlateApplication::Get().SetKeyboardFocus(WidgetToFocusPath, EFocusCause::SetDirectly)
564     Вызывает WidgetToFocusPath.GetWindow()->SetWidgetToFocusOnActivate(SearchBoxWidget)
566   Возвращает EActiveTimerReturnType::Stop
569 Возвращает EActiveTimerReturnType::Continue
```

<a id="sym-1162597"></a>

## UE::PropertyViewer::Private::FPropertyViewerImpl::Tick

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewerImpl.cpp, строка 624 · function

```
void UE::PropertyViewer::Private::FPropertyViewerImpl::Tick()
```

AST · строки 624–667

```
626 Объявляет — auto RemoveChild = [](const TSharedPtr<STreeView<TSharedPtr<FTreeNode>>>& InTreeWidget, const TSharedPtr<FTreeNode>& InNodePin) { if (TSharedPtr<FTreeNode> ParentNode = InNodePin->GetParentNode()) { ParentNode->RemoveChild(); } InTreeWidget->RequestListRefresh(); };
636 Цикл — for (int32 Index = NodeReferences.Num() - 1; Index >= 0; --Index)
638   Объявляет — UObject* PreviousPtr = NodeReferences[Index].Previous.Get();
639   Объявляет — TSharedPtr<FTreeNode> NodePin = NodeReferences[Index].Node.Pin();
640   Если (PreviousPtr && NodePin)
642     Объявляет — UObject* Instance = nullptr;
643     Если (FObjectPropertyBase* ObjectProperty = CastField<FObjectPropertyBase>(NodePin->GetField().Get<FProperty>()))
645       Объявляет — const FPropertyPath PropertyPath = NodePin->GetPropertyPath();
646       Если (const void* ContainerPtr = PropertyPath.GetContainerPtr())
648         Записывает в Instance значение ObjectProperty->GetObjectPropertyValue_InContainer(ContainerPtr)
652     Если (Instance != PreviousPtr)
654       Вызывает RemoveChild(TreeWidget, NodePin)
655       Вызывает NodeReferences.RemoveAtSwap(Index)
658   Иначе
660     Если (NodePin)
662       Вызывает RemoveChild(TreeWidget, NodePin)
664     Вызывает NodeReferences.RemoveAtSwap(Index)
```

<a id="sym-1162598"></a>

## UE::PropertyViewer::Private::FPropertyViewerImpl::Tick::__anond6a782570202

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewerImpl.cpp, строка 627 · function

```
UE::PropertyViewer::Private::FPropertyViewerImpl::Tick::__anond6a782570202(const TSharedPtr<STreeView<TSharedPtr<FTreeNode>>>& InTreeWidget, const TSharedPtr<FTreeNode>& InNodePin)
```

Лямбда AST · строки 627–633

```
626 Захват лямбды — []
628 Если (TSharedPtr<FTreeNode> ParentNode = InNodePin->GetParentNode())
630   Вызывает ParentNode->RemoveChild()
632 Вызывает InTreeWidget->RequestListRefresh()
```

<a id="sym-1162599"></a>

## UE::PropertyViewer::Private::FPropertyViewerImpl::AddContainer

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewerImpl.cpp, строка 670 · function

```
void UE::PropertyViewer::Private::FPropertyViewerImpl::AddContainer(SPropertyViewer::FHandle Identifier,TOptional<FText> DisplayName,const UStruct * Struct)
```

AST · строки 670–676

```
672 Объявляет — TSharedPtr<FContainer> NewContainer = MakeShared<FContainer>(Identifier, DisplayName, Struct);
673 Вызывает Containers.Add(NewContainer)
675 Вызывает AddContainerInternal(Identifier, NewContainer)
```

<a id="sym-1162600"></a>

## UE::PropertyViewer::Private::FPropertyViewerImpl::AddContainerInstance

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewerImpl.cpp, строка 679 · function

```
void UE::PropertyViewer::Private::FPropertyViewerImpl::AddContainerInstance(SPropertyViewer::FHandle Identifier,TOptional<FText> DisplayName,UObject * Object)
```

AST · строки 679–685

```
681 Объявляет — TSharedPtr<FContainer> NewContainer = MakeShared<FContainer>(Identifier, DisplayName, Object);
682 Вызывает Containers.Add(NewContainer)
684 Вызывает AddContainerInternal(Identifier, NewContainer)
```

<a id="sym-1162601"></a>

## UE::PropertyViewer::Private::FPropertyViewerImpl::AddContainerInstance

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewerImpl.cpp, строка 688 · function

```
void UE::PropertyViewer::Private::FPropertyViewerImpl::AddContainerInstance(SPropertyViewer::FHandle Identifier,TOptional<FText> DisplayName,const UScriptStruct * Struct,void * Data)
```

AST · строки 688–694

```
690 Объявляет — TSharedPtr<FContainer> NewContainer = MakeShared<FContainer>(Identifier, DisplayName, Struct, Data);
691 Вызывает Containers.Add(NewContainer)
693 Вызывает AddContainerInternal(Identifier, NewContainer)
```

<a id="sym-1162602"></a>

## UE::PropertyViewer::Private::FPropertyViewerImpl::AddContainerInternal

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewerImpl.cpp, строка 697 · function

```
void UE::PropertyViewer::Private::FPropertyViewerImpl::AddContainerInternal(SPropertyViewer::FHandle Identifier,TSharedPtr<FContainer> & NewContainer)
```

AST · строки 697–711

```
699 Объявляет — TSharedPtr<FTreeNode> NewNode = FTreeNode::MakeContainer(NewContainer, NewContainer->GetDisplayName());
700 Вызывает NodeReferences.Append(NewNode->BuildChildNodes(*FieldIterator, *FieldExpander, bSortChildNode))
701 Вызывает TreeSource.Add(NewNode)
703 Если (TreeWidget)
705   Вызывает TreeWidget->SetItemExpansion(NewNode, true)
707 Если (FilterHandler)
709   Вызывает FilterHandler->RefreshAndFilterTree()
```

<a id="sym-1162603"></a>

## UE::PropertyViewer::Private::FPropertyViewerImpl::Remove

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewerImpl.cpp, строка 714 · function

```
void UE::PropertyViewer::Private::FPropertyViewerImpl::Remove(SPropertyViewer::FHandle Identifier)
```

AST · строки 714–750

```
716 Объявляет — bool bRemoved = false;
717 Цикл — for (int32 Index = 0; Index < TreeSource.Num(); ++Index)
719   Если (TSharedPtr<FContainer> Container = TreeSource[Index]->GetContainer())
721     Если (Container->GetIdentifier() == Identifier)
723       Вызывает TreeSource.RemoveAt(Index)
724       Записывает в bRemoved значение true
725       Выходит из ближайшего цикла или switch — break;
730 Цикл — for (int32 Index = 0; Index < Containers.Num(); ++Index)
732   Если (Containers[Index]->GetIdentifier() == Identifier)
734     Вызывает Containers.RemoveAt(Index)
735     Выходит из ближайшего цикла или switch — break;
739 Если (bRemoved)
741   Если (FilterHandler)
743     Вызывает FilterHandler->RefreshAndFilterTree()
745   Иначе
747     Вызывает TreeWidget->RequestTreeRefresh()
```

<a id="sym-1162604"></a>

## UE::PropertyViewer::Private::FPropertyViewerImpl::RemoveAll

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewerImpl.cpp, строка 753 · function

```
void UE::PropertyViewer::Private::FPropertyViewerImpl::RemoveAll()
```

AST · строки 753–770

```
755 Объявляет — bool bRemoved = TreeSource.Num() > 0 || Containers.Num() > 0;
756 Вызывает TreeSource.Reset()
757 Вызывает Containers.Reset()
759 Если (bRemoved)
761   Если (FilterHandler)
763     Вызывает FilterHandler->RefreshAndFilterTree()
765   Иначе
767     Вызывает TreeWidget->RequestTreeRefresh()
```

<a id="sym-1162605"></a>

## UE::PropertyViewer::Private::FPropertyViewerImpl::CreateSearch

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewerImpl.cpp, строка 773 · function

```
TSharedRef<SWidget> UE::PropertyViewer::Private::FPropertyViewerImpl::CreateSearch()
```

AST · строки 773–778

```
775 Возвращает SAssignNew(SearchBoxWidget, SSearchBox) .HintText(LOCTEXT("SearchHintText", "Search")) .OnTextChanged(this, &FPropertyViewerImpl::HandleSearchChanged)
```

<a id="sym-1162606"></a>

## UE::PropertyViewer::Private::FPropertyViewerImpl::GetSelectedItems

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewerImpl.cpp, строка 781 · function

```
TArray<SPropertyViewer::FSelectedItem> UE::PropertyViewer::Private::FPropertyViewerImpl::GetSelectedItems() const
```

AST · строки 781–815

```
783 Объявляет — TArray<SPropertyViewer::FSelectedItem> Result;
785 Объявляет — TArray<TSharedPtr<FTreeNode>> SelectedItem = TreeWidget->GetSelectedItems();
786 Перебор — for (TSharedPtr<FTreeNode> Node : SelectedItem)
788   Если (TSharedPtr<FContainer> Container = Node->GetContainer())
790     Объявляет — int32 FoundIndex = Result.IndexOfByPredicate([Container](const SPropertyViewer::FSelectedItem& Other) { return Other.Handle == Container->GetIdentifier(); });
791     Если (FoundIndex == INDEX_NONE)
793       Объявляет — SPropertyViewer::FSelectedItem Item;
794       Записывает в Item.Handle значение Container->GetIdentifier()
795       Записывает в FoundIndex значение Result.Add(Item)
797     Записывает в Result[FoundIndex].bIsContainerSelected значение true
799   Иначе
801     Если (TSharedPtr<FContainer> OwnerContainer = Node->GetOwnerContainer())
803       Объявляет — int32 FoundIndex = Result.IndexOfByPredicate([OwnerContainer](const SPropertyViewer::FSelectedItem& Other){ return Other.Handle == OwnerContainer->GetIdentifier(); });
804       Если (FoundIndex == INDEX_NONE)
806         Объявляет — SPropertyViewer::FSelectedItem Item;
807         Записывает в Item.Handle значение OwnerContainer->GetIdentifier()
808         Записывает в FoundIndex значение Result.Add(Item)
810       Вызывает Result[FoundIndex].Fields.Add(Node->GetFieldPath())
814 Возвращает Result
```

<a id="sym-1162607"></a>

## UE::PropertyViewer::Private::FPropertyViewerImpl::GetSelectedItems::__anond6a782570302

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewerImpl.cpp, строка 790 · function

```
UE::PropertyViewer::Private::FPropertyViewerImpl::GetSelectedItems::__anond6a782570302(const SPropertyViewer::FSelectedItem& Other)
```

Лямбда AST · строки 790–790

```
790 Захват лямбды — [Container]
790 Возвращает Other.Handle == Container->GetIdentifier()
```

<a id="sym-1162608"></a>

## UE::PropertyViewer::Private::FPropertyViewerImpl::GetSelectedItems::__anond6a782570402

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewerImpl.cpp, строка 803 · function

```
UE::PropertyViewer::Private::FPropertyViewerImpl::GetSelectedItems::__anond6a782570402(const SPropertyViewer::FSelectedItem& Other)
```

Лямбда AST · строки 803–803

```
803 Захват лямбды — [OwnerContainer]
803 Возвращает Other.Handle == OwnerContainer->GetIdentifier()
```

<a id="sym-1162609"></a>

## UE::PropertyViewer::Private::FPropertyViewerImpl::SetRawFilterText

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewerImpl.cpp, строка 818 · function

```
void UE::PropertyViewer::Private::FPropertyViewerImpl::SetRawFilterText(const FText & InFilterText)
```

Передаёт управление SetRawFilterTextInternal с аргументами InFilterText. Сам вызов записан как отдельная инструкция.

AST · строки 818–821

```
820 Вызывает SetRawFilterTextInternal(InFilterText)
```

<a id="sym-1162610"></a>

## UE::PropertyViewer::Private::FPropertyViewerImpl::SetRawFilterTextInternal

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewerImpl.cpp, строка 824 · function

```
FText UE::PropertyViewer::Private::FPropertyViewerImpl::SetRawFilterTextInternal(const FText & InFilterText)
```

AST · строки 824–837

```
826 Объявляет — const bool bNewFilteringEnabled = !InFilterText.IsEmpty();
827 Вызывает FilterHandler->SetIsEnabled(bNewFilteringEnabled)
828 Вызывает SearchFilter->SetRawFilterText(InFilterText)
829 Вызывает FilterHandler->RefreshAndFilterTree()
831 Перебор — for (const TSharedPtr<FTreeNode>& Node : FilteredTreeSource)
833   Вызывает SetHighlightTextRecursive(Node, InFilterText)
836 Возвращает SearchFilter->GetFilterErrorText()
```

<a id="sym-1162611"></a>

## UE::PropertyViewer::Private::FPropertyViewerImpl::FindExistingChild

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewerImpl.cpp, строка 839 · function

```
TSharedPtr<FTreeNode> UE::PropertyViewer::Private::FPropertyViewerImpl::FindExistingChild(const TSharedPtr<FTreeNode> & Node,TArrayView<const FFieldVariant> FieldPath) const
```

AST · строки 839–862

```
841 Если (FieldPath.Num() == 0)
843   Возвращает TSharedPtr<FTreeNode>()
846 Перебор — for (const TSharedPtr<FTreeNode>& Child : Node->ChildNodes)
848   Если (Child->GetField() == FieldPath[0])
850     Если (FieldPath.Num() == 1)
852       Возвращает Child
854     Иначе
856       Возвращает FindExistingChild(Child, FieldPath.RightChop(1))
861 Возвращает TSharedPtr<FTreeNode>()
```

<a id="sym-1162612"></a>

## UE::PropertyViewer::Private::FPropertyViewerImpl::SetSelection

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewerImpl.cpp, строка 864 · function

```
void UE::PropertyViewer::Private::FPropertyViewerImpl::SetSelection(SPropertyViewer::FHandle Identifier,TArrayView<const FFieldVariant> FieldPath)
```

AST · строки 864–881

```
866 Вызывает TreeWidget->ClearSelection()
867 Перебор — for (const TSharedPtr<FTreeNode>& Node : TreeSource)
869   Если (TSharedPtr<FContainer> Container = Node->GetContainer())
871     Если (Container->GetIdentifier() == Identifier)
873       Если (TSharedPtr<FTreeNode> FoundNode = FindExistingChild(Node, FieldPath))
875         Вызывает TreeWidget->SetItemSelection(FoundNode, true)
876         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1162613"></a>

## UE::PropertyViewer::Private::FPropertyViewerImpl::CreateTree

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewerImpl.cpp, строка 884 · function

```
TSharedRef<SWidget> UE::PropertyViewer::Private::FPropertyViewerImpl::CreateTree(bool bHasPreWidget,bool bShowPropertyValue,bool bHasPostWidget,ESelectionMode::Type SelectionMode)
```

AST · строки 884–948

```
886 Объявляет — TSharedPtr<SHeaderRow> HeaderRowWidget;
887 Если (bShowPropertyValue || bHasPostWidget)
889   Записывает в bUseRows значение true
891   Записывает в HeaderRowWidget значение SNew(SHeaderRow) .Visibility(EVisibility::Collapsed)
894   Вызывает HeaderRowWidget->AddColumn( SHeaderRow::FColumn::FArguments() .ColumnId(ColumnName_Field) .DefaultLabel(LOCTEXT("FieldName", "Field Name")) .FillWidth(0.75f) )
901   Если (bShowPropertyValue)
903     Вызывает HeaderRowWidget->AddColumn( SHeaderRow::FColumn::FArguments() .ColumnId(ColumnName_PropertyValue) .MinSize(150.f) .DefaultLabel(LOCTEXT("PropertyValue", "Field Value")) .FillWidth(0.25f) )
911   Если (bHasPostWidget)
913     Вызывает HeaderRowWidget->AddColumn( SHeaderRow::FColumn::FArguments() .ColumnId(ColumnName_FieldPostWidget) .DefaultLabel(FText()) )
921 Если (FilterHandler)
923   Вызывает SAssignNew(TreeWidget, STreeView<TSharedPtr<FTreeNode>>) .TreeItemsSource(&FilteredTreeSource) .SelectionMode(SelectionMode) .OnGetChildren(FilterHandler.ToSharedRef(), &FTreeFilter::OnGetFilteredChildren) .OnGenerateRow(this, &FPropertyViewerImpl::HandleGenerateRow) .OnSelectionChanged(this, &FPropertyViewerImpl::HandleSelectionChanged) .OnContextMenuOpening(this, &FPropertyViewerImpl::HandleContextMenuOpening) .OnMouseButtonDoubleClick(this, &FPropertyViewerImpl::HandleDoubleClick) .HeaderRow(HeaderRowWidget)
932   Вызывает FilterHandler->SetTreeView(TreeWidget.Get())
934 Иначе
936   Вызывает SAssignNew(TreeWidget, STreeView<TSharedPtr<FTreeNode>>) .TreeItemsSource(&TreeSource) .SelectionMode(SelectionMode) .OnGetChildren(this, &FPropertyViewerImpl::HandleGetChildren) .OnGenerateRow(this, &FPropertyViewerImpl::HandleGenerateRow) .OnSelectionChanged(this, &FPropertyViewerImpl::HandleSelectionChanged) .OnContextMenuOpening(this, &FPropertyViewerImpl::HandleContextMenuOpening) .OnMouseButtonDoubleClick(this, &FPropertyViewerImpl::HandleDoubleClick) .HeaderRow(HeaderRowWidget)
947 Возвращает TreeWidget.ToSharedRef()
```

<a id="sym-1162614"></a>

## UE::PropertyViewer::Private::FPropertyViewerImpl::SetHighlightTextRecursive

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewerImpl.cpp, строка 951 · function

```
void UE::PropertyViewer::Private::FPropertyViewerImpl::SetHighlightTextRecursive(const TSharedPtr<FTreeNode> & OwnerNode,const FText & HighlightText)
```

AST · строки 951–965

```
953 Если (TSharedPtr<SFieldName> PropertyNameWidget = OwnerNode->PropertyWidget.Pin())
955   Вызывает PropertyNameWidget->SetHighlightText(HighlightText)
958 Если (OwnerNode->bChildGenerated)
960   Перебор — for (const TSharedPtr<FTreeNode>& Node : OwnerNode->ChildNodes)
962     Вызывает SetHighlightTextRecursive(Node, HighlightText)
```

<a id="sym-1162615"></a>

## UE::PropertyViewer::Private::FPropertyViewerImpl::HandleGetFilterStrings

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewerImpl.cpp, строка 968 · function

```
void UE::PropertyViewer::Private::FPropertyViewerImpl::HandleGetFilterStrings(TSharedPtr<FTreeNode> Item,TArray<FString> & OutStrings)
```

Передаёт управление Item->GetFilterStrings с аргументами OutStrings. Сам вызов записан как отдельная инструкция.

AST · строки 968–971

```
970 Вызывает Item->GetFilterStrings(OutStrings)
```

<a id="sym-1162616"></a>

## UE::PropertyViewer::Private::FPropertyViewerImpl::HandleGenerateRow

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewerImpl.cpp, строка 974 · function

```
TSharedRef<ITableRow> UE::PropertyViewer::Private::FPropertyViewerImpl::HandleGenerateRow(TSharedPtr<FTreeNode> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 974–1205

```
976 Объявляет — FText HighlightText = SearchFilter ? SearchFilter->GetRawFilterText() : FText::GetEmpty();
978 Объявляет — TSharedPtr<SWidget> PreWidget;
979 Если (OnGetPreSlot.IsBound())
981   Объявляет — TSharedPtr<FContainer> OwnerContainer = Item->GetOwnerContainer();
982   Записывает в PreWidget значение OnGetPreSlot.Execute(OwnerContainer.IsValid() ? OwnerContainer->GetIdentifier() : SPropertyViewer::FHandle(), Item->GetFieldPath())
985 Объявляет — TSharedPtr<SWidget> ItemWidget;
986 Если (TSharedPtr<FContainer> ContainerPin = Item->GetContainer())
988   Если (OnGenerateContainer.IsBound())
990     Записывает в ItemWidget значение OnGenerateContainer.Execute(ContainerPin->GetIdentifier(), Item->GetOverrideDisplayName())
992   Иначе
992     Если (ContainerPin->IsValid())
994       Если (const UClass* Class = Cast<const UClass>(ContainerPin->GetStruct()))
996         Записывает в ItemWidget значение SNew(SFieldName, Class) .bShowIcon(true) .bSanitizeName(bSanitizeName) .OverrideDisplayName(Item->GetOverrideDisplayName()) .OverrideIconColorSettings(OverrideIconColorSettings)
1002       Если (const UScriptStruct* Struct = Cast<const UScriptStruct>(ContainerPin->GetStruct()))
1004         Записывает в ItemWidget значение SNew(SFieldName, Struct) .bShowIcon(true) .bSanitizeName(bSanitizeName) .OverrideDisplayName(Item->GetOverrideDisplayName()) .OverrideIconColorSettings(OverrideIconColorSettings)
1012 Иначе
1012   Если (TSharedPtr<FContainer> OwnerContainerPin = Item->GetOwnerContainer())
1014     Если (OwnerContainerPin->IsValid())
1016       Если (FFieldVariant FieldVariant = Item->GetField())
1018         Если (FProperty* Property = FieldVariant.Get<FProperty>())
1020           Объявляет — TSharedPtr<SFieldName> FieldName = SNew(SFieldName, Property) .bShowIcon(bShowFieldIcon) .bSanitizeName(bSanitizeName) .OverrideDisplayName(Item->GetOverrideDisplayName()) .OverrideIconColorSettings(OverrideIconColorSettings) .HighlightText(HighlightText);
1026           Записывает в Item->PropertyWidget значение FieldName
1027           Записывает в ItemWidget значение FieldName
1029         Иначе
1029           Если (UFunction* Function = FieldVariant.Get<UFunction>())
1031             Объявляет — TSharedPtr<SFieldName> FieldName = SNew(SFieldName, Function) .bShowIcon(bShowFieldIcon) .bSanitizeName(bSanitizeName) .OverrideDisplayName(Item->GetOverrideDisplayName()) .OverrideIconColorSettings(OverrideIconColorSettings) .HighlightText(HighlightText);
1037             Записывает в Item->PropertyWidget значение FieldName
1038             Записывает в ItemWidget значение FieldName
1044 Операция — struct SMultiRowType : public SMultiColumnTableRow<TSharedPtr<FTreeNode>> { void Construct(const FArguments& Args, const TSharedRef<FPropertyViewerImpl> PropertyViewer, const TSharedRef<STableViewBase>& OwnerTableView, TSharedRef<FTreeNode> InItem, TSharedRef<SWidget> InFieldWidget) { PropertyViewOwner = PropertyViewer; Item = InItem; FieldWidget = InFieldWidget; SMultiColumnTableRow<TSharedPtr<FTreeNode>>::Construct(Args, OwnerTableView); } virtual TSharedRef<SWidget> GenerateWidgetForColumn(const FName& ColumnName) override { if (ColumnName == ColumnName_Field) { TSharedRef<SHorizontalBox> Stack = SNew(SHorizontalBox); TSharedPtr<FPropertyViewerImpl> PropertyViewOwnerPin = PropertyViewOwner.Pin(); TSharedPtr<SWidget> PreWidget; if (PropertyViewOwnerPin && PropertyViewOwnerPin->OnGetPreSlot.IsBound()) { if (TSharedPtr<FTreeNode> ItemPin = Item.Pin()) { TSharedPtr<FContainer> OwnerContainer = ItemPin->GetOwnerContainer(); PreWidget = PropertyViewOwnerPin->OnGetPreSlot.Execute(OwnerContainer.IsValid() ? OwnerContainer->GetIdentifier() : SPropertyViewer::FHandle(), ItemPin->GetFieldPath()); } } Stack->AddSlot() .AutoWidth() [ SNew(SExpanderArrow, SharedThis(this)) .IndentAmount(16) .ShouldDrawWires(true) ]; if (PreWidget) { Stack->AddSlot() .AutoWidth() [ PreWidget.ToSharedRef() ]; } Stack->AddSlot() .AutoWidth() .Padding(2.0f, 0.0f) .VAlign(VAlign_Center) [ FieldWidget.ToSharedRef() ]; return Stack; } if (ColumnName == ColumnName_PropertyValue) { TSharedPtr<FTreeNode> ItemPin = Item.Pin(); TSharedPtr<FPropertyViewerImpl> PropertyViewOwnerPin = PropertyViewOwner.Pin(); if (ItemPin && PropertyViewOwnerPin) { if (ItemPin->IsField()) { FFieldVariant Field = ItemPin->GetField(); bool bCanEditContainer = false; if (const TSharedPtr<FContainer> OwnerContainer = ItemPin->GetOwnerContainer()) { bCanEditContainer = OwnerContainer->CanEdit(); } FPropertyValueFactory::FGenerateArgs Args; Args.Path = ItemPin->GetPropertyPath(); Args.Field = &Field; Args.NotifyHook = PropertyViewOwnerPin->NotifyHook; Args.bCanEditValue = bCanEditContainer && PropertyViewOwnerPin->PropertyVisibility == SPropertyViewer::EPropertyVisibility::Editable && Args.Path.GetLastProperty() != nullptr && !Args.Path.GetLastProperty()->HasAllPropertyFlags(CPF_BlueprintReadOnly); FAdvancedWidgetsModule& Module = FAdvancedWidgetsModule::GetModule(); TSharedPtr<SWidget> ValueWidget = Module.GetPropertyValueFactory().Generate(Args); if (!ValueWidget) { ValueWidget = Module.GetPropertyValueFactory().GenerateDefault(Args); } if (ValueWidget) { return SNew(SBox) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ ValueWidget.ToSharedRef() ]; } } } } if (ColumnName == ColumnName_FieldPostWidget) { TSharedPtr<FTreeNode> ItemPin = Item.Pin(); TSharedPtr<FPropertyViewerImpl> PropertyViewOwnerPin = PropertyViewOwner.Pin(); if (ItemPin && PropertyViewOwnerPin) { TSharedPtr<FContainer> OwnerContainer = ItemPin->GetOwnerContainer(); TSharedPtr<SWidget> PostWidget = PropertyViewOwnerPin->OnGetPostSlot.Execute(OwnerContainer.IsValid() ? OwnerContainer->GetIdentifier() : SPropertyViewer::FHandle(), ItemPin->GetFieldPath()); if (PostWidget) { return PostWidget.ToSharedRef(); } } } return SNullWidget::NullWidget; } private: TWeakPtr<FTreeNode> Item; TSharedPtr<SWidget> FieldWidget; TWeakPtr<FPropertyViewerImpl> PropertyViewOwner; }
1169 Объявляет — TSharedRef<SWidget> FieldWidget = ItemWidget ? ItemWidget.ToSharedRef() : SNullWidget::NullWidget;
1170 Если (bUseRows)
1172   Возвращает SNew(SMultiRowType, AsShared(), OwnerTable, Item.ToSharedRef(), FieldWidget) .OnDragDetected(this, &FPropertyViewerImpl::HandleDragDetected, Item) .Padding(0.0f)
1177 Операция — using SSimpleRowType = STableRow<TSharedPtr<FTreeNode>>;
1179 Если (PreWidget)
1181   Возвращает SNew(SSimpleRowType, OwnerTable) .Padding(0.0f) .Content() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ PreWidget.ToSharedRef() ] + SHorizontalBox::Slot() .FillWidth(1.f) [ FieldWidget ] ]
1199 Возвращает SNew(SSimpleRowType, OwnerTable) .Padding(0.0f) .Content() [ FieldWidget ]
```

<a id="sym-1162617"></a>

## UE::PropertyViewer::Private::FPropertyViewerImpl::HandleGenerateRow::SMultiRowType::Construct

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewerImpl.cpp, строка 1046 · function

```
void UE::PropertyViewer::Private::FPropertyViewerImpl::HandleGenerateRow::SMultiRowType::Construct(const FArguments & Args,const TSharedRef<FPropertyViewerImpl> PropertyViewer,const TSharedRef<STableViewBase> & OwnerTableView,TSharedRef<FTreeNode> InItem,TSharedRef<SWidget> InFieldWidget)
```

AST · строки 1046–1052

```
1048 Записывает в PropertyViewOwner значение PropertyViewer
1049 Записывает в Item значение InItem
1050 Записывает в FieldWidget значение InFieldWidget
1051 Вызывает SMultiColumnTableRow<TSharedPtr<FTreeNode>>::Construct(Args, OwnerTableView)
```

<a id="sym-1162618"></a>

## UE::PropertyViewer::Private::FPropertyViewerImpl::HandleGenerateRow::SMultiRowType::GenerateWidgetForColumn

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewerImpl.cpp, строка 1054 · function

```
TSharedRef<SWidget> UE::PropertyViewer::Private::FPropertyViewerImpl::HandleGenerateRow::SMultiRowType::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 1054–1160

```
1056 Если (ColumnName == ColumnName_Field)
1058   Объявляет — TSharedRef<SHorizontalBox> Stack = SNew(SHorizontalBox);
1060   Объявляет — TSharedPtr<FPropertyViewerImpl> PropertyViewOwnerPin = PropertyViewOwner.Pin();
1061   Объявляет — TSharedPtr<SWidget> PreWidget;
1062   Если (PropertyViewOwnerPin && PropertyViewOwnerPin->OnGetPreSlot.IsBound())
1064     Если (TSharedPtr<FTreeNode> ItemPin = Item.Pin())
1066       Объявляет — TSharedPtr<FContainer> OwnerContainer = ItemPin->GetOwnerContainer();
1067       Записывает в PreWidget значение PropertyViewOwnerPin->OnGetPreSlot.Execute(OwnerContainer.IsValid() ? OwnerContainer->GetIdentifier() : SPropertyViewer::FHandle(), ItemPin->GetFieldPath())
1071   Операция — Stack->AddSlot() .AutoWidth() [ SNew(SExpanderArrow, SharedThis(this)) .IndentAmount(16) .ShouldDrawWires(true) ]
1079   Если (PreWidget)
1081     Операция — Stack->AddSlot() .AutoWidth() [ PreWidget.ToSharedRef() ]
1088   Операция — Stack->AddSlot() .AutoWidth() .Padding(2.0f, 0.0f) .VAlign(VAlign_Center) [ FieldWidget.ToSharedRef() ]
1096   Возвращает Stack
1099 Если (ColumnName == ColumnName_PropertyValue)
1101   Объявляет — TSharedPtr<FTreeNode> ItemPin = Item.Pin();
1102   Объявляет — TSharedPtr<FPropertyViewerImpl> PropertyViewOwnerPin = PropertyViewOwner.Pin();
1103   Если (ItemPin && PropertyViewOwnerPin)
1105     Если (ItemPin->IsField())
1107       Объявляет — FFieldVariant Field = ItemPin->GetField();
1109       Объявляет — bool bCanEditContainer = false;
1110       Если (const TSharedPtr<FContainer> OwnerContainer = ItemPin->GetOwnerContainer())
1112         Записывает в bCanEditContainer значение OwnerContainer->CanEdit()
1115       Объявляет — FPropertyValueFactory::FGenerateArgs Args;
1116       Записывает в Args.Path значение ItemPin->GetPropertyPath()
1117       Записывает в Args.Field значение &Field
1118       Записывает в Args.NotifyHook значение PropertyViewOwnerPin->NotifyHook
1119       Записывает в Args.bCanEditValue значение bCanEditContainer && PropertyViewOwnerPin->PropertyVisibility == SPropertyViewer::EPropertyVisibility::Editable && Args.Path.GetLastProperty() != nullptr && !Args.Path.GetLastProperty()->HasAllPropertyFlags(CPF_BlueprintReadOnly)
1124       Объявляет — FAdvancedWidgetsModule& Module = FAdvancedWidgetsModule::GetModule();
1125       Объявляет — TSharedPtr<SWidget> ValueWidget = Module.GetPropertyValueFactory().Generate(Args);
1126       Если (!ValueWidget)
1128         Записывает в ValueWidget значение Module.GetPropertyValueFactory().GenerateDefault(Args)
1131       Если (ValueWidget)
1133         Возвращает SNew(SBox) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ ValueWidget.ToSharedRef() ]
1144 Если (ColumnName == ColumnName_FieldPostWidget)
1146   Объявляет — TSharedPtr<FTreeNode> ItemPin = Item.Pin();
1147   Объявляет — TSharedPtr<FPropertyViewerImpl> PropertyViewOwnerPin = PropertyViewOwner.Pin();
1148   Если (ItemPin && PropertyViewOwnerPin)
1150     Объявляет — TSharedPtr<FContainer> OwnerContainer = ItemPin->GetOwnerContainer();
1151     Объявляет — TSharedPtr<SWidget> PostWidget = PropertyViewOwnerPin->OnGetPostSlot.Execute(OwnerContainer.IsValid() ? OwnerContainer->GetIdentifier() : SPropertyViewer::FHandle(), ItemPin->GetFieldPath());
1152     Если (PostWidget)
1154       Возвращает PostWidget.ToSharedRef()
1159 Возвращает SNullWidget::NullWidget
```

<a id="sym-1162619"></a>

## UE::PropertyViewer::Private::FPropertyViewerImpl::HandleGetChildren

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewerImpl.cpp, строка 1208 · function

```
void UE::PropertyViewer::Private::FPropertyViewerImpl::HandleGetChildren(TSharedPtr<FTreeNode> InParent,TArray<TSharedPtr<FTreeNode>> & OutChildren)
```

AST · строки 1208–1219

```
1210 Если (!InParent->bChildGenerated)
1213   Если (FilterHandler == nullptr || !FilterHandler->GetIsEnabled())
1215     Вызывает NodeReferences.Append(InParent->BuildChildNodes(*FieldIterator, *FieldExpander, bSortChildNode))
1218 Записывает в OutChildren значение InParent->ChildNodes
```

<a id="sym-1162620"></a>

## UE::PropertyViewer::Private::FPropertyViewerImpl::HandleContextMenuOpening

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewerImpl.cpp, строка 1222 · function

```
TSharedPtr<SWidget> UE::PropertyViewer::Private::FPropertyViewerImpl::HandleContextMenuOpening()
```

AST · строки 1222–1234

```
1224 Если (OnContextMenuOpening.IsBound())
1226   Объявляет — TArray<TSharedPtr<FTreeNode>> Items = TreeWidget->GetSelectedItems();
1227   Если (Items.Num() == 1 && Items[0].IsValid())
1229     Объявляет — TSharedPtr<FContainer> OwnerContainer = Items[0]->GetOwnerContainer();
1230     Возвращает OnContextMenuOpening.Execute(OwnerContainer.IsValid() ? OwnerContainer->GetIdentifier() : SPropertyViewer::FHandle(), Items[0]->GetFieldPath())
1233 Возвращает TSharedPtr<SWidget>()
```

<a id="sym-1162621"></a>

## UE::PropertyViewer::Private::FPropertyViewerImpl::HandleSelectionChanged

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewerImpl.cpp, строка 1237 · function

```
void UE::PropertyViewer::Private::FPropertyViewerImpl::HandleSelectionChanged(TSharedPtr<FTreeNode> Item,ESelectInfo::Type SelectionType)
```

AST · строки 1237–1251

```
1239 Если (OnSelectionChanged.IsBound())
1241   Если (Item.IsValid())
1243     Объявляет — TSharedPtr<FContainer> OwnerContainer = Item->GetOwnerContainer();
1244     Вызывает OnSelectionChanged.Execute(OwnerContainer.IsValid() ? OwnerContainer->GetIdentifier() : SPropertyViewer::FHandle(), Item->GetFieldPath(), SelectionType)
1246   Иначе
1248     Вызывает OnSelectionChanged.Execute(SPropertyViewer::FHandle(), TArray<FFieldVariant>(), SelectionType)
```

<a id="sym-1162622"></a>

## UE::PropertyViewer::Private::FPropertyViewerImpl::HandleDoubleClick

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewerImpl.cpp, строка 1253 · function

```
void UE::PropertyViewer::Private::FPropertyViewerImpl::HandleDoubleClick(TSharedPtr<FTreeNode> Item)
```

AST · строки 1253–1267

```
1255 Если (OnDoubleClicked.IsBound())
1257   Если (Item.IsValid())
1259     Объявляет — TSharedPtr<FContainer> OwnerContainer = Item->GetOwnerContainer();
1260     Вызывает OnDoubleClicked.Execute(OwnerContainer.IsValid() ? OwnerContainer->GetIdentifier() : SPropertyViewer::FHandle(), Item->GetFieldPath())
1262   Иначе
1264     Вызывает OnDoubleClicked.Execute(SPropertyViewer::FHandle(), TArray<FFieldVariant>())
```

<a id="sym-1162623"></a>

## UE::PropertyViewer::Private::FPropertyViewerImpl::HandleDragDetected

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewerImpl.cpp, строка 1270 · function

```
FReply UE::PropertyViewer::Private::FPropertyViewerImpl::HandleDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent,const TSharedPtr<FTreeNode> Item)
```

AST · строки 1270–1285

```
1272 Если (OnDragDetected.IsBound())
1274   Если (Item.IsValid())
1276     Объявляет — TSharedPtr<FContainer> OwnerContainer = Item->GetOwnerContainer();
1277     Возвращает OnDragDetected.Execute(MyGeometry, MouseEvent, OwnerContainer.IsValid() ? OwnerContainer->GetIdentifier() : SPropertyViewer::FHandle(), Item->GetFieldPath())
1279   Иначе
1281     Возвращает OnDragDetected.Execute(MyGeometry, MouseEvent, SPropertyViewer::FHandle(), TArray<FFieldVariant>())
1284 Возвращает FReply::Unhandled()
```

<a id="sym-1162624"></a>

## UE::PropertyViewer::Private::FPropertyViewerImpl::HandleSearchChanged

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewerImpl.cpp, строка 1287 · function

```
void UE::PropertyViewer::Private::FPropertyViewerImpl::HandleSearchChanged(const FText & InFilterText)
```

AST · строки 1287–1293

```
1289 Если (SearchBoxWidget)
1291   Вызывает SearchBoxWidget->SetError(SetRawFilterTextInternal(InFilterText))
```

<a id="sym-1162625"></a>

## UE::PropertyViewer::Private::FPropertyViewerImpl::HandleBlueprintCompiled

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewerImpl.cpp, строка 1297 · function

```
void UE::PropertyViewer::Private::FPropertyViewerImpl::HandleBlueprintCompiled()
```

AST · строки 1297–1328

```
1299 Объявляет — bool bRemoved = false;
1300 Цикл — for (int32 Index = TreeSource.Num()-1; Index >= 0 ; --Index)
1302   Если (TSharedPtr<FContainer> Container = TreeSource[Index]->GetContainer())
1304     Если (!Container->IsValid())
1306       Вызывает TreeSource.RemoveAt(Index)
1307       Записывает в bRemoved значение true
1312 Цикл — for (int32 Index = Containers.Num()-1; Index >= 0; --Index)
1314   Если (!Containers[Index]->IsValid())
1316     Вызывает Containers.RemoveAt(Index)
1320 Если (bRemoved)
1322   Вызывает TreeWidget->RebuildList()
1323   Если (FilterHandler)
1325     Вызывает FilterHandler->RefreshAndFilterTree()
```

<a id="sym-1162626"></a>

## UE::PropertyViewer::Private::FPropertyViewerImpl::HandleReplaceViewedObjects

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewerImpl.cpp, строка 1330 · function

```
void UE::PropertyViewer::Private::FPropertyViewerImpl::HandleReplaceViewedObjects(const TMap<UObject *,UObject * > & OldToNewObjectMap)
```

AST · строки 1330–1354

```
1332 Объявляет — TArray<UObject*> KeyArray;
1333 Вызывает OldToNewObjectMap.GenerateKeyArray(KeyArray)
1335 Объявляет — TArray<TSharedPtr<FContainer>> ItemsToReplace;
1337 Перебор — for (TSharedPtr<FContainer> Container : Containers)
1339   Если (Container->GetStruct())
1341     Если (KeyArray.Contains(Container->GetStruct()))
1343       Вызывает ItemsToReplace.Add(Container)
1348 Перебор — for (TSharedPtr<FContainer> Container : ItemsToReplace)
1350   Вызывает Remove(Container->GetIdentifier())
1351   Вызывает Containers.Add(Container)
1352   Вызывает AddContainerInternal(Container->GetIdentifier(), Container)
```

<a id="sym-1162627"></a>

## UE::PropertyViewer::Private::FContainer::FContainer

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewerImpl.h, строка 38 · prototype

```
UE::PropertyViewer::Private::FContainer::FContainer(SPropertyViewer::FHandle InIdentifier,TOptional<FText> DisplayName,const UStruct * ClassToDisplay)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162577)

<a id="sym-1162628"></a>

## UE::PropertyViewer::Private::FContainer::FContainer

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewerImpl.h, строка 39 · prototype

```
UE::PropertyViewer::Private::FContainer::FContainer(SPropertyViewer::FHandle InIdentifier,TOptional<FText> DisplayName,UObject * InstanceToDisplay)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162578)

<a id="sym-1162629"></a>

## UE::PropertyViewer::Private::FContainer::FContainer

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewerImpl.h, строка 40 · prototype

```
UE::PropertyViewer::Private::FContainer::FContainer(SPropertyViewer::FHandle InIdentifier,TOptional<FText> DisplayName,const UScriptStruct * Struct,void * Data)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162579)

<a id="sym-1162630"></a>

## UE::PropertyViewer::Private::FContainer::GetIdentifier

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewerImpl.h, строка 43 · function

```
SPropertyViewer::FHandle UE::PropertyViewer::Private::FContainer::GetIdentifier() const
```

AST · строки 43–46

```
45 Возвращает Identifier
```

<a id="sym-1162631"></a>

## UE::PropertyViewer::Private::FContainer::GetBuffer

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewerImpl.h, строка 48 · function

```
void * UE::PropertyViewer::Private::FContainer::GetBuffer() const
```

AST · строки 48–52

```
50 Объявляет — UObject* PinObjectInstance = ObjectInstance.Get();
51 Возвращает bIsObject ? reinterpret_cast<void*>(PinObjectInstance) : StructInstance
```

<a id="sym-1162632"></a>

## UE::PropertyViewer::Private::FContainer::GetStruct

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewerImpl.h, строка 54 · function

```
const UStruct * UE::PropertyViewer::Private::FContainer::GetStruct()
```

Возвращает результат Container.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–57

```
56 Возвращает Container.Get()
```

<a id="sym-1162633"></a>

## UE::PropertyViewer::Private::FContainer::CanEdit

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewerImpl.h, строка 59 · function

```
bool UE::PropertyViewer::Private::FContainer::CanEdit() const
```

AST · строки 59–62

```
61 Возвращает GetBuffer() != nullptr
```

<a id="sym-1162634"></a>

## UE::PropertyViewer::Private::FContainer::IsInstance

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewerImpl.h, строка 64 · function

```
bool UE::PropertyViewer::Private::FContainer::IsInstance() const
```

AST · строки 64–67

```
66 Возвращает GetBuffer() != nullptr
```

<a id="sym-1162635"></a>

## UE::PropertyViewer::Private::FContainer::IsObjectInstance

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewerImpl.h, строка 69 · function

```
bool UE::PropertyViewer::Private::FContainer::IsObjectInstance() const
```

AST · строки 69–72

```
71 Возвращает bIsObject
```

<a id="sym-1162636"></a>

## UE::PropertyViewer::Private::FContainer::GetObjectInstance

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewerImpl.h, строка 74 · function

```
UObject * UE::PropertyViewer::Private::FContainer::GetObjectInstance() const
```

Возвращает результат ObjectInstance.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–77

```
76 Возвращает ObjectInstance.Get()
```

<a id="sym-1162637"></a>

## UE::PropertyViewer::Private::FContainer::IsScriptStructInstance

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewerImpl.h, строка 79 · function

```
bool UE::PropertyViewer::Private::FContainer::IsScriptStructInstance() const
```

Результат определяет оператор != для левого операнда StructInstance и правого операнда nullptr.

AST · строки 79–82

```
81 Возвращает StructInstance != nullptr
```

<a id="sym-1162638"></a>

## UE::PropertyViewer::Private::FContainer::GetScriptStructInstance

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewerImpl.h, строка 84 · function

```
void * UE::PropertyViewer::Private::FContainer::GetScriptStructInstance() const
```

AST · строки 84–87

```
86 Возвращает StructInstance
```

<a id="sym-1162639"></a>

## UE::PropertyViewer::Private::FContainer::GetDisplayName

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewerImpl.h, строка 89 · function

```
TOptional<FText> UE::PropertyViewer::Private::FContainer::GetDisplayName() const
```

AST · строки 89–92

```
91 Возвращает DisplayName
```

<a id="sym-1162640"></a>

## UE::PropertyViewer::Private::FContainer::IsValid

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewerImpl.h, строка 94 · prototype

```
bool UE::PropertyViewer::Private::FContainer::IsValid() const
```

[Разбор связанной реализации](symbols-1163.md#sym-1162581)

<a id="sym-1162641"></a>

## UE::PropertyViewer::Private::FTreeNode::MakeContainer

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewerImpl.h, строка 112 · prototype

```
TSharedRef<FTreeNode> UE::PropertyViewer::Private::FTreeNode::MakeContainer(const TSharedPtr<FContainer> & InContainer,TOptional<FText> InDisplayName)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162582)

<a id="sym-1162642"></a>

## UE::PropertyViewer::Private::FTreeNode::MakeField

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewerImpl.h, строка 113 · prototype

```
TSharedRef<FTreeNode> UE::PropertyViewer::Private::FTreeNode::MakeField(TSharedPtr<FTreeNode> InParent,const FProperty * Property,TOptional<FText> InDisplayName)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162583)

<a id="sym-1162643"></a>

## UE::PropertyViewer::Private::FTreeNode::MakeField

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewerImpl.h, строка 114 · prototype

```
TSharedRef<FTreeNode> UE::PropertyViewer::Private::FTreeNode::MakeField(TSharedPtr<FTreeNode> InParent,const UFunction * Function,TOptional<FText> InDisplayName)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162584)

<a id="sym-1162644"></a>

## UE::PropertyViewer::Private::FTreeNode::IsContainer

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewerImpl.h, строка 135 · function

```
bool UE::PropertyViewer::Private::FTreeNode::IsContainer() const
```

Возвращает результат Container.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–138

```
137 Возвращает Container.IsValid()
```

<a id="sym-1162645"></a>

## UE::PropertyViewer::Private::FTreeNode::GetContainer

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewerImpl.h, строка 140 · function

```
TSharedPtr<FContainer> UE::PropertyViewer::Private::FTreeNode::GetContainer() const
```

Возвращает результат Container.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 140–143

```
142 Возвращает Container.Pin()
```

<a id="sym-1162646"></a>

## UE::PropertyViewer::Private::FTreeNode::IsField

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewerImpl.h, строка 145 · function

```
bool UE::PropertyViewer::Private::FTreeNode::IsField() const
```

AST · строки 145–148

```
147 Возвращает !PropertyName.IsNone() || !FunctionName.IsNone()
```

<a id="sym-1162647"></a>

## UE::PropertyViewer::Private::FTreeNode::GetField

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewerImpl.h, строка 150 · prototype

```
FFieldVariant UE::PropertyViewer::Private::FTreeNode::GetField() const
```

[Разбор связанной реализации](symbols-1163.md#sym-1162585)

<a id="sym-1162648"></a>

## UE::PropertyViewer::Private::FTreeNode::GetParentNode

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewerImpl.h, строка 152 · function

```
TSharedPtr<FTreeNode> UE::PropertyViewer::Private::FTreeNode::GetParentNode() const
```

Возвращает результат ParentNode.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–155

```
154 Возвращает ParentNode.Pin()
```

<a id="sym-1162649"></a>

## UE::PropertyViewer::Private::FTreeNode::GetPropertyPath

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewerImpl.h, строка 157 · prototype

```
FPropertyPath UE::PropertyViewer::Private::FTreeNode::GetPropertyPath() const
```

[Разбор связанной реализации](symbols-1163.md#sym-1162586)

<a id="sym-1162650"></a>

## UE::PropertyViewer::Private::FTreeNode::GetFieldPath

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewerImpl.h, строка 158 · prototype

```
TArray<FFieldVariant> UE::PropertyViewer::Private::FTreeNode::GetFieldPath() const
```

[Разбор связанной реализации](symbols-1163.md#sym-1162587)

<a id="sym-1162651"></a>

## UE::PropertyViewer::Private::FTreeNode::GetOwnerContainer

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewerImpl.h, строка 160 · prototype

```
TSharedPtr<FContainer> UE::PropertyViewer::Private::FTreeNode::GetOwnerContainer() const
```

[Разбор связанной реализации](symbols-1163.md#sym-1162588)

<a id="sym-1162652"></a>

## UE::PropertyViewer::Private::FTreeNode::GetOverrideDisplayName

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewerImpl.h, строка 162 · function

```
TOptional<FText> UE::PropertyViewer::Private::FTreeNode::GetOverrideDisplayName() const
```

AST · строки 162–165

```
164 Возвращает OverrideDisplayName
```

<a id="sym-1162653"></a>

## UE::PropertyViewer::Private::FTreeNode::GetFilterStrings

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewerImpl.h, строка 167 · prototype

```
void UE::PropertyViewer::Private::FTreeNode::GetFilterStrings(TArray<FString> & OutStrings) const
```

[Разбор связанной реализации](symbols-1163.md#sym-1162589)

<a id="sym-1162654"></a>

## UE::PropertyViewer::Private::FTreeNode::FNodeReference::FNodeReference

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewerImpl.h, строка 174 · function

```
UE::PropertyViewer::Private::FTreeNode::FNodeReference::FNodeReference(UObject * InPrevious,const TWeakPtr<FTreeNode> & InNode)
```

AST · строки 174–177

```
175 Инициализирует — : Previous(InPrevious) , Node(InNode)
177 Пустое тело функции.
```

<a id="sym-1162655"></a>

## UE::PropertyViewer::Private::FTreeNode::BuildChildNodes

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewerImpl.h, строка 181 · prototype

```
TArray<FNodeReference> UE::PropertyViewer::Private::FTreeNode::BuildChildNodes(IFieldIterator & FieldIterator,IFieldExpander & FieldExpander,bool bSortChildNode)
```

Комментарий исходника

```
Returns the object node that was build
```

<a id="sym-1162656"></a>

## UE::PropertyViewer::Private::FTreeNode::RemoveChild

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewerImpl.h, строка 182 · function

```
void UE::PropertyViewer::Private::FTreeNode::RemoveChild()
```

AST · строки 182–186

```
184 Вызывает ChildNodes.Reset()
185 Записывает в bChildGenerated значение false
```

<a id="sym-1162657"></a>

## UE::PropertyViewer::Private::FTreeNode::BuildChildNodesRecursive

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewerImpl.h, строка 189 · prototype

```
void UE::PropertyViewer::Private::FTreeNode::BuildChildNodesRecursive(IFieldIterator & FieldIterator,IFieldExpander & FieldExpander,bool bSortChildNode,int32 RecursiveCount,TArray<FNodeReference> & OutTickReference)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162591)

<a id="sym-1162658"></a>

## UE::PropertyViewer::Private::FTreeNode::Sort

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewerImpl.h, строка 191 · prototype

```
bool UE::PropertyViewer::Private::FTreeNode::Sort(const TSharedPtr<FTreeNode> & NodeA,const TSharedPtr<FTreeNode> & NodeB)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162592)

<a id="sym-1162659"></a>

## UE::PropertyViewer::Private::FPropertyViewerImpl::FPropertyViewerImpl

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewerImpl.h, строка 201 · prototype

```
UE::PropertyViewer::Private::FPropertyViewerImpl::FPropertyViewerImpl(const SPropertyViewer::FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162593)

<a id="sym-1162660"></a>

## UE::PropertyViewer::Private::FPropertyViewerImpl::FPropertyViewerImpl

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewerImpl.h, строка 202 · prototype

```
UE::PropertyViewer::Private::FPropertyViewerImpl::FPropertyViewerImpl(const FPropertyViewerImpl &)
```

Явное объявление · строки 202–202

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1162661"></a>

## UE::PropertyViewer::Private::FPropertyViewerImpl::operator =

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewerImpl.h, строка 203 · prototype

```
FPropertyViewerImpl & UE::PropertyViewer::Private::FPropertyViewerImpl::operator =(const FPropertyViewerImpl &)
```

Явное объявление · строки 203–203

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1162662"></a>

## UE::PropertyViewer::Private::FPropertyViewerImpl::~FPropertyViewerImpl

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewerImpl.h, строка 204 · prototype

```
UE::PropertyViewer::Private::FPropertyViewerImpl::~FPropertyViewerImpl()
```

[Разбор связанной реализации](symbols-1163.md#sym-1162594)

<a id="sym-1162663"></a>

## UE::PropertyViewer::Private::FPropertyViewerImpl::Construct

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewerImpl.h, строка 241 · prototype

```
TSharedRef<SWidget> UE::PropertyViewer::Private::FPropertyViewerImpl::Construct(const SPropertyViewer::FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162595)

<a id="sym-1162664"></a>

## UE::PropertyViewer::Private::FPropertyViewerImpl::Tick

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewerImpl.h, строка 242 · prototype

```
void UE::PropertyViewer::Private::FPropertyViewerImpl::Tick()
```

[Разбор связанной реализации](symbols-1163.md#sym-1162597)

<a id="sym-1162665"></a>

## UE::PropertyViewer::Private::FPropertyViewerImpl::AddContainer

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewerImpl.h, строка 244 · prototype

```
void UE::PropertyViewer::Private::FPropertyViewerImpl::AddContainer(SPropertyViewer::FHandle Identifier,TOptional<FText> DisplayName,const UStruct * Struct)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162599)

<a id="sym-1162666"></a>

## UE::PropertyViewer::Private::FPropertyViewerImpl::AddContainerInstance

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewerImpl.h, строка 245 · prototype

```
void UE::PropertyViewer::Private::FPropertyViewerImpl::AddContainerInstance(SPropertyViewer::FHandle Identifier,TOptional<FText> DisplayName,UObject * Object)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162600)

<a id="sym-1162667"></a>

## UE::PropertyViewer::Private::FPropertyViewerImpl::AddContainerInstance

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewerImpl.h, строка 246 · prototype

```
void UE::PropertyViewer::Private::FPropertyViewerImpl::AddContainerInstance(SPropertyViewer::FHandle Identifier,TOptional<FText> DisplayName,const UScriptStruct * Struct,void * Data)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162601)

<a id="sym-1162668"></a>

## UE::PropertyViewer::Private::FPropertyViewerImpl::Remove

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewerImpl.h, строка 247 · prototype

```
void UE::PropertyViewer::Private::FPropertyViewerImpl::Remove(SPropertyViewer::FHandle Identifier)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162603)

<a id="sym-1162669"></a>

## UE::PropertyViewer::Private::FPropertyViewerImpl::RemoveAll

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewerImpl.h, строка 248 · prototype

```
void UE::PropertyViewer::Private::FPropertyViewerImpl::RemoveAll()
```

[Разбор связанной реализации](symbols-1163.md#sym-1162604)

<a id="sym-1162670"></a>

## UE::PropertyViewer::Private::FPropertyViewerImpl::GetSelectedItems

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewerImpl.h, строка 249 · prototype

```
TArray<SPropertyViewer::FSelectedItem> UE::PropertyViewer::Private::FPropertyViewerImpl::GetSelectedItems() const
```

[Разбор связанной реализации](symbols-1163.md#sym-1162606)

<a id="sym-1162671"></a>

## UE::PropertyViewer::Private::FPropertyViewerImpl::SetRawFilterText

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewerImpl.h, строка 250 · prototype

```
void UE::PropertyViewer::Private::FPropertyViewerImpl::SetRawFilterText(const FText & InFilterText)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162609)

<a id="sym-1162672"></a>

## UE::PropertyViewer::Private::FPropertyViewerImpl::SetSelection

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewerImpl.h, строка 251 · prototype

```
void UE::PropertyViewer::Private::FPropertyViewerImpl::SetSelection(SPropertyViewer::FHandle Identifier,TArrayView<const FFieldVariant> FieldPath)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162612)

<a id="sym-1162673"></a>

## UE::PropertyViewer::Private::FPropertyViewerImpl::AddContainerInternal

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewerImpl.h, строка 254 · prototype

```
void UE::PropertyViewer::Private::FPropertyViewerImpl::AddContainerInternal(SPropertyViewer::FHandle Identifier,TSharedPtr<FContainer> & NewContainer)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162602)

<a id="sym-1162674"></a>

## UE::PropertyViewer::Private::FPropertyViewerImpl::CreateSearch

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewerImpl.h, строка 256 · prototype

```
TSharedRef<SWidget> UE::PropertyViewer::Private::FPropertyViewerImpl::CreateSearch()
```

[Разбор связанной реализации](symbols-1163.md#sym-1162605)

<a id="sym-1162675"></a>

## UE::PropertyViewer::Private::FPropertyViewerImpl::CreateTree

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewerImpl.h, строка 257 · prototype

```
TSharedRef<SWidget> UE::PropertyViewer::Private::FPropertyViewerImpl::CreateTree(bool bHasPreWidget,bool bShowPropertyValue,bool bHasPostWidget,ESelectionMode::Type SelectionMode)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162613)

<a id="sym-1162676"></a>

## UE::PropertyViewer::Private::FPropertyViewerImpl::HandleSearchChanged

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewerImpl.h, строка 259 · prototype

```
void UE::PropertyViewer::Private::FPropertyViewerImpl::HandleSearchChanged(const FText & InFilterText)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162624)

<a id="sym-1162677"></a>

## UE::PropertyViewer::Private::FPropertyViewerImpl::SetRawFilterTextInternal

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewerImpl.h, строка 260 · prototype

```
FText UE::PropertyViewer::Private::FPropertyViewerImpl::SetRawFilterTextInternal(const FText & InFilterText)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162610)

<a id="sym-1162678"></a>

## UE::PropertyViewer::Private::FPropertyViewerImpl::SetHighlightTextRecursive

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewerImpl.h, строка 261 · prototype

```
void UE::PropertyViewer::Private::FPropertyViewerImpl::SetHighlightTextRecursive(const TSharedPtr<FTreeNode> & OwnerNode,const FText & HighlightText)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162614)

<a id="sym-1162679"></a>

## UE::PropertyViewer::Private::FPropertyViewerImpl::HandleGetFilterStrings

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewerImpl.h, строка 262 · prototype

```
void UE::PropertyViewer::Private::FPropertyViewerImpl::HandleGetFilterStrings(TSharedPtr<FTreeNode> Item,TArray<FString> & OutStrings)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162615)

<a id="sym-1162680"></a>

## UE::PropertyViewer::Private::FPropertyViewerImpl::HandleGenerateRow

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewerImpl.h, строка 264 · prototype

```
TSharedRef<ITableRow> UE::PropertyViewer::Private::FPropertyViewerImpl::HandleGenerateRow(TSharedPtr<FTreeNode> Item,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162616)

<a id="sym-1162681"></a>

## UE::PropertyViewer::Private::FPropertyViewerImpl::HandleGetChildren

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewerImpl.h, строка 265 · prototype

```
void UE::PropertyViewer::Private::FPropertyViewerImpl::HandleGetChildren(TSharedPtr<FTreeNode> InParent,TArray<TSharedPtr<FTreeNode>> & OutChildren)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162619)

<a id="sym-1162682"></a>

## UE::PropertyViewer::Private::FPropertyViewerImpl::HandleContextMenuOpening

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewerImpl.h, строка 267 · prototype

```
TSharedPtr<SWidget> UE::PropertyViewer::Private::FPropertyViewerImpl::HandleContextMenuOpening()
```

[Разбор связанной реализации](symbols-1163.md#sym-1162620)

<a id="sym-1162683"></a>

## UE::PropertyViewer::Private::FPropertyViewerImpl::HandleSelectionChanged

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewerImpl.h, строка 268 · prototype

```
void UE::PropertyViewer::Private::FPropertyViewerImpl::HandleSelectionChanged(TSharedPtr<FTreeNode> Item,ESelectInfo::Type SelectionType)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162621)

<a id="sym-1162684"></a>

## UE::PropertyViewer::Private::FPropertyViewerImpl::HandleDoubleClick

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewerImpl.h, строка 269 · prototype

```
void UE::PropertyViewer::Private::FPropertyViewerImpl::HandleDoubleClick(TSharedPtr<FTreeNode> Item)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162622)

<a id="sym-1162685"></a>

## UE::PropertyViewer::Private::FPropertyViewerImpl::HandleDragDetected

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewerImpl.h, строка 270 · prototype

```
FReply UE::PropertyViewer::Private::FPropertyViewerImpl::HandleDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent,const TSharedPtr<FTreeNode> Item)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162623)

<a id="sym-1162686"></a>

## UE::PropertyViewer::Private::FPropertyViewerImpl::FindExistingChild

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewerImpl.h, строка 272 · prototype

```
TSharedPtr<FTreeNode> UE::PropertyViewer::Private::FPropertyViewerImpl::FindExistingChild(const TSharedPtr<FTreeNode> & ContainerNode,TArrayView<const FFieldVariant> FieldPath) const
```

[Разбор связанной реализации](symbols-1163.md#sym-1162611)

<a id="sym-1162687"></a>

## UE::PropertyViewer::Private::FPropertyViewerImpl::HandleBlueprintCompiled

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewerImpl.h, строка 275 · prototype

```
void UE::PropertyViewer::Private::FPropertyViewerImpl::HandleBlueprintCompiled()
```

[Разбор связанной реализации](symbols-1163.md#sym-1162625)

<a id="sym-1162688"></a>

## UE::PropertyViewer::Private::FPropertyViewerImpl::HandleReplaceViewedObjects

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SPropertyViewerImpl.h, строка 276 · prototype

```
void UE::PropertyViewer::Private::FPropertyViewerImpl::HandleReplaceViewedObjects(const TMap<UObject *,UObject * > & OldToNewObjectMap)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162626)

<a id="sym-1162689"></a>

## UE::PropertyViewer::SStringPropertyValue::CreateInstance

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SStringPropertyValue.cpp, строка 17 · function

```
TSharedPtr<SWidget> UE::PropertyViewer::SStringPropertyValue::CreateInstance(const FPropertyValueFactory::FGenerateArgs Args)
```

AST · строки 17–29

```
19 Возвращает SNew(SBox) .HAlign(HAlign_Fill) .VAlign(VAlign_Center) .MinDesiredWidth(100.f) [ SNew(SStringPropertyValue) .Path(Args.Path) .NotifyHook(Args.NotifyHook) .IsEnabled(Args.bCanEditValue) ]
```

<a id="sym-1162690"></a>

## UE::PropertyViewer::SStringPropertyValue::Construct

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SStringPropertyValue.cpp, строка 32 · function

```
void UE::PropertyViewer::SStringPropertyValue::Construct(const FArguments & InArgs)
```

AST · строки 32–51

```
34 Записывает в Path значение InArgs._Path
35 Записывает в NotifyHook значение InArgs._NotifyHook
37 Объявляет — const FProperty* Property = Path.GetLastProperty();
38 Если (CastField<const FStrProperty>(Property) || CastField<const FTextProperty>(Property) || CastField<const FNameProperty>(Property))
40   Если (Property->ArrayDim == 1)
42     Операция — ChildSlot [ SNew(SEditableTextBox) .SelectAllTextWhenFocused(true) .Text(this, &SStringPropertyValue::GetText) .OnTextCommitted(this, &SStringPropertyValue::OnTextCommitted) ]
```

<a id="sym-1162691"></a>

## UE::PropertyViewer::SStringPropertyValue::GetText

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SStringPropertyValue.cpp, строка 54 · function

```
FText UE::PropertyViewer::SStringPropertyValue::GetText() const
```

AST · строки 54–78

```
56 Если (const void* Container = Path.GetContainerPtr())
58   Если (const FStrProperty* StrProperty = CastField<const FStrProperty>(Path.GetLastProperty()))
60     Объявляет — FString OutString;
61     Вызывает StrProperty->GetValue_InContainer(Container, &OutString)
62     Возвращает FText::FromString(OutString)
64   Иначе
64     Если (const FTextProperty* TextProperty = CastField<const FTextProperty>(Path.GetLastProperty()))
66       Объявляет — FText OutText;
67       Вызывает TextProperty->GetValue_InContainer(Container, &OutText)
68       Возвращает OutText
70     Иначе
70       Если (const FNameProperty* NameProperty = CastField<const FNameProperty>(Path.GetLastProperty()))
72         Объявляет — FName OutText;
73         Вызывает NameProperty->GetValue_InContainer(Container, &OutText)
74         Возвращает FText::FromName(OutText)
77 Возвращает FText::GetEmpty()
```

<a id="sym-1162692"></a>

## UE::PropertyViewer::SStringPropertyValue::OnTextCommitted

Source/Runtime/AdvancedWidgets/Private/Widgets/PropertyViewer/SStringPropertyValue.cpp, строка 81 · function

```
void UE::PropertyViewer::SStringPropertyValue::OnTextCommitted(const FText & InText,ETextCommit::Type InCommitType)
```

AST · строки 81–124

```
83 Если (void* Container = Path.GetContainerPtr())
85   Если (const FStrProperty* StrProperty = CastField<const FStrProperty>(Path.GetLastProperty()))
87     Объявляет — FString ToSet = InText.ToString();
88     Если (NotifyHook)
90       Вызывает NotifyHook->OnPreValueChange(Path)
92     Вызывает StrProperty->SetValue_InContainer(Container, ToSet)
93     Если (NotifyHook)
95       Вызывает NotifyHook->OnPostValueChange(Path)
98   Иначе
98     Если (const FTextProperty* TextProperty = CastField<const FTextProperty>(Path.GetLastProperty()))
100       Если (NotifyHook)
102         Вызывает NotifyHook->OnPreValueChange(Path)
104       Вызывает TextProperty->SetValue_InContainer(Container, InText)
105       Если (NotifyHook)
107         Вызывает NotifyHook->OnPostValueChange(Path)
110     Иначе
110       Если (const FNameProperty* NameProperty = CastField<const FNameProperty>(Path.GetLastProperty()))
112         Объявляет — FName ToSet = *(InText.ToString());
113         Если (NotifyHook)
115           Вызывает NotifyHook->OnPreValueChange(Path)
117         Вызывает NameProperty->SetValue_InContainer(Container, ToSet)
118         Если (NotifyHook)
120           Вызывает NotifyHook->OnPostValueChange(Path)
```

<a id="sym-1162693"></a>

## FAdvancedWidgetsModule::GetModule

Source/Runtime/AdvancedWidgets/Public/AdvancedWidgetsModule.h, строка 21 · prototype

```
FAdvancedWidgetsModule & FAdvancedWidgetsModule::GetModule()
```

[Разбор связанной реализации](symbols-1163.md#sym-1162272)

<a id="sym-1162694"></a>

## FAdvancedWidgetsModule::GetModulePtr

Source/Runtime/AdvancedWidgets/Public/AdvancedWidgetsModule.h, строка 22 · prototype

```
FAdvancedWidgetsModule * FAdvancedWidgetsModule::GetModulePtr()
```

[Разбор связанной реализации](symbols-1163.md#sym-1162273)

<a id="sym-1162695"></a>

## FAdvancedWidgetsModule::StartupModule

Source/Runtime/AdvancedWidgets/Public/AdvancedWidgetsModule.h, строка 27 · prototype

```
void FAdvancedWidgetsModule::StartupModule()
```

[Разбор связанной реализации](symbols-1163.md#sym-1162274)

Комментарий исходника

```
Called right after the plugin DLL has been loaded and the plugin object has been created
```

<a id="sym-1162696"></a>

## FAdvancedWidgetsModule::ShutdownModule

Source/Runtime/AdvancedWidgets/Public/AdvancedWidgetsModule.h, строка 32 · prototype

```
void FAdvancedWidgetsModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-1163.md#sym-1162275)

Комментарий исходника

```
Called before the plugin is unloaded, right before the plugin object is destroyed.
```

<a id="sym-1162697"></a>

## FAdvancedWidgetsModule::GetPropertyValueFactory

Source/Runtime/AdvancedWidgets/Public/AdvancedWidgetsModule.h, строка 35 · prototype

```
UE::PropertyViewer::FPropertyValueFactory & FAdvancedWidgetsModule::GetPropertyValueFactory() const
```

[Разбор связанной реализации](symbols-1163.md#sym-1162276)

<a id="sym-1162698"></a>

## URadialSlider::GetValue

Source/Runtime/AdvancedWidgets/Public/Components/RadialSlider.h, строка 146 · prototype

```
float URadialSlider::GetValue() const
```

[Разбор связанной реализации](symbols-1163.md#sym-1162286)

Комментарий исходника

```
Gets the current value of the slider.
```

<a id="sym-1162699"></a>

## URadialSlider::GetCustomDefaultValue

Source/Runtime/AdvancedWidgets/Public/Components/RadialSlider.h, строка 150 · prototype

```
float URadialSlider::GetCustomDefaultValue() const
```

[Разбор связанной реализации](symbols-1163.md#sym-1162287)

Комментарий исходника

```
Gets the current custom default value of the slider.
```

<a id="sym-1162700"></a>

## URadialSlider::GetNormalizedSliderHandlePosition

Source/Runtime/AdvancedWidgets/Public/Components/RadialSlider.h, строка 154 · prototype

```
float URadialSlider::GetNormalizedSliderHandlePosition() const
```

[Разбор связанной реализации](symbols-1163.md#sym-1162288)

Комментарий исходника

```
Get the current raw slider alpha from 0 to 1
```

<a id="sym-1162701"></a>

## URadialSlider::SetValue

Source/Runtime/AdvancedWidgets/Public/Components/RadialSlider.h, строка 158 · prototype

```
void URadialSlider::SetValue(float InValue)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162289)

Комментарий исходника

```
Sets the current value of the slider.
```

<a id="sym-1162702"></a>

## URadialSlider::SetCustomDefaultValue

Source/Runtime/AdvancedWidgets/Public/Components/RadialSlider.h, строка 162 · prototype

```
void URadialSlider::SetCustomDefaultValue(float InValue)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162290)

Комментарий исходника

```
Sets the current custom default value of the slider.
```

<a id="sym-1162703"></a>

## URadialSlider::SetSliderRange

Source/Runtime/AdvancedWidgets/Public/Components/RadialSlider.h, строка 166 · prototype

```
void URadialSlider::SetSliderRange(const FRuntimeFloatCurve & InSliderRange)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162291)

Комментарий исходника

```
Sets the curve for the slider range
```

<a id="sym-1162704"></a>

## URadialSlider::SetValueTags

Source/Runtime/AdvancedWidgets/Public/Components/RadialSlider.h, строка 170 · prototype

```
void URadialSlider::SetValueTags(const TArray<float> & InValueTags)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162296)

Комментарий исходника

```
Adds value tags to the slider.
```

<a id="sym-1162705"></a>

## URadialSlider::SetSliderHandleStartAngle

Source/Runtime/AdvancedWidgets/Public/Components/RadialSlider.h, строка 174 · prototype

```
void URadialSlider::SetSliderHandleStartAngle(float InValue)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162292)

Комментарий исходника

```
Sets the minimum angle of the slider.
```

<a id="sym-1162706"></a>

## URadialSlider::SetSliderHandleEndAngle

Source/Runtime/AdvancedWidgets/Public/Components/RadialSlider.h, строка 178 · prototype

```
void URadialSlider::SetSliderHandleEndAngle(float InValue)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162293)

Комментарий исходника

```
Sets the maximum angle of the slider.
```

<a id="sym-1162707"></a>

## URadialSlider::SetAngularOffset

Source/Runtime/AdvancedWidgets/Public/Components/RadialSlider.h, строка 182 · prototype

```
void URadialSlider::SetAngularOffset(float InValue)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162294)

Комментарий исходника

```
Sets the Angular Offset for the slider.
```

<a id="sym-1162708"></a>

## URadialSlider::SetHandStartEndRatio

Source/Runtime/AdvancedWidgets/Public/Components/RadialSlider.h, строка 186 · prototype

```
void URadialSlider::SetHandStartEndRatio(FVector2D InValue)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162295)

Комментарий исходника

```
Sets the start and end of the hand as a ratio to the slider radius (so 0.0 to 1.0 is from the slider center to the handle).
```

<a id="sym-1162709"></a>

## URadialSlider::SetLocked

Source/Runtime/AdvancedWidgets/Public/Components/RadialSlider.h, строка 190 · prototype

```
void URadialSlider::SetLocked(bool InValue)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162297)

Комментарий исходника

```
Sets the handle to be interactive or fixed
```

<a id="sym-1162710"></a>

## URadialSlider::SetStepSize

Source/Runtime/AdvancedWidgets/Public/Components/RadialSlider.h, строка 194 · prototype

```
void URadialSlider::SetStepSize(float InValue)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162298)

Комментарий исходника

```
Sets the amount to adjust the value by, when using a controller or keyboard
```

<a id="sym-1162711"></a>

## URadialSlider::SetSliderBarColor

Source/Runtime/AdvancedWidgets/Public/Components/RadialSlider.h, строка 198 · prototype

```
void URadialSlider::SetSliderBarColor(FLinearColor InValue)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162300)

Комментарий исходника

```
Sets the color of the slider bar
```

<a id="sym-1162712"></a>

## URadialSlider::SetSliderProgressColor

Source/Runtime/AdvancedWidgets/Public/Components/RadialSlider.h, строка 202 · prototype

```
void URadialSlider::SetSliderProgressColor(FLinearColor InValue)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162301)

Комментарий исходника

```
Sets the progress color of the slider bar
```

<a id="sym-1162713"></a>

## URadialSlider::SetSliderHandleColor

Source/Runtime/AdvancedWidgets/Public/Components/RadialSlider.h, строка 206 · prototype

```
void URadialSlider::SetSliderHandleColor(FLinearColor InValue)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162302)

Комментарий исходника

```
Sets the color of the handle bar
```

<a id="sym-1162714"></a>

## URadialSlider::SetCenterBackgroundColor

Source/Runtime/AdvancedWidgets/Public/Components/RadialSlider.h, строка 210 · prototype

```
void URadialSlider::SetCenterBackgroundColor(FLinearColor InValue)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162299)

Комментарий исходника

```
Sets the color of the slider bar
```

<a id="sym-1162715"></a>

## URadialSlider::SetUseVerticalDrag

Source/Runtime/AdvancedWidgets/Public/Components/RadialSlider.h, строка 214 · prototype

```
void URadialSlider::SetUseVerticalDrag(bool InUseVerticalDrag)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162303)

Комментарий исходника

```
Set whether the value is changed when dragging vertically as opposed to along the radial curve.
```

<a id="sym-1162716"></a>

## URadialSlider::SetShowSliderHandle

Source/Runtime/AdvancedWidgets/Public/Components/RadialSlider.h, строка 218 · prototype

```
void URadialSlider::SetShowSliderHandle(bool InShowSliderHandle)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162304)

Комментарий исходника

```
Whether to show the slider handle (thumb).
```

<a id="sym-1162717"></a>

## URadialSlider::SetShowSliderHand

Source/Runtime/AdvancedWidgets/Public/Components/RadialSlider.h, строка 222 · prototype

```
void URadialSlider::SetShowSliderHand(bool InShowSliderHand)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162305)

Комментарий исходника

```
Whether to show the slider hand.
```

<a id="sym-1162718"></a>

## URadialSlider::SynchronizeProperties

Source/Runtime/AdvancedWidgets/Public/Components/RadialSlider.h, строка 225 · prototype

```
void URadialSlider::SynchronizeProperties()
```

[Разбор связанной реализации](symbols-1163.md#sym-1162279)

Комментарий исходника

```
UWidget interface
```

<a id="sym-1162719"></a>

## URadialSlider::ReleaseSlateResources

Source/Runtime/AdvancedWidgets/Public/Components/RadialSlider.h, строка 229 · prototype

```
void URadialSlider::ReleaseSlateResources(bool bReleaseChildren)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162280)

Комментарий исходника

```
UVisual interface
```

<a id="sym-1162720"></a>

## URadialSlider::GetPaletteCategory

Source/Runtime/AdvancedWidgets/Public/Components/RadialSlider.h, строка 233 · prototype

```
const FText URadialSlider::GetPaletteCategory()
```

[Разбор связанной реализации](symbols-1163.md#sym-1162307)

<a id="sym-1162721"></a>

## URadialSlider::RebuildWidget

Source/Runtime/AdvancedWidgets/Public/Components/RadialSlider.h, строка 241 · prototype

```
TSharedRef<SWidget> URadialSlider::RebuildWidget()
```

[Разбор связанной реализации](symbols-1163.md#sym-1162278)

Комментарий исходника

```
UWidget interface
```

<a id="sym-1162722"></a>

## URadialSlider::HandleOnValueChanged

Source/Runtime/AdvancedWidgets/Public/Components/RadialSlider.h, строка 244 · prototype

```
void URadialSlider::HandleOnValueChanged(float InValue)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162281)

<a id="sym-1162723"></a>

## URadialSlider::HandleOnMouseCaptureBegin

Source/Runtime/AdvancedWidgets/Public/Components/RadialSlider.h, строка 245 · prototype

```
void URadialSlider::HandleOnMouseCaptureBegin()
```

[Разбор связанной реализации](symbols-1163.md#sym-1162282)

<a id="sym-1162724"></a>

## URadialSlider::HandleOnMouseCaptureEnd

Source/Runtime/AdvancedWidgets/Public/Components/RadialSlider.h, строка 246 · prototype

```
void URadialSlider::HandleOnMouseCaptureEnd()
```

[Разбор связанной реализации](symbols-1163.md#sym-1162283)

<a id="sym-1162725"></a>

## URadialSlider::HandleOnControllerCaptureBegin

Source/Runtime/AdvancedWidgets/Public/Components/RadialSlider.h, строка 247 · prototype

```
void URadialSlider::HandleOnControllerCaptureBegin()
```

[Разбор связанной реализации](symbols-1163.md#sym-1162284)

<a id="sym-1162726"></a>

## URadialSlider::HandleOnControllerCaptureEnd

Source/Runtime/AdvancedWidgets/Public/Components/RadialSlider.h, строка 248 · prototype

```
void URadialSlider::HandleOnControllerCaptureEnd()
```

[Разбор связанной реализации](symbols-1163.md#sym-1162285)

<a id="sym-1162727"></a>

## URadialSlider::GetAccessibleWidget

Source/Runtime/AdvancedWidgets/Public/Components/RadialSlider.h, строка 251 · prototype

```
TSharedPtr<SWidget> URadialSlider::GetAccessibleWidget() const
```

[Разбор связанной реализации](symbols-1163.md#sym-1162306)

<a id="sym-1162728"></a>

## URadialSlider::PROPERTY_BINDING_IMPLEMENTATION

Source/Runtime/AdvancedWidgets/Public/Components/RadialSlider.h, строка 254 · prototype

```
URadialSlider::PROPERTY_BINDING_IMPLEMENTATION(float,Value)
```

[Одноимённые определения макроса](macros.md#macro-1660)

<a id="sym-1162729"></a>

## UE::ColorGrading::DECLARE_DELEGATE_RetVal_OneParam

Source/Runtime/AdvancedWidgets/Public/Framework/ColorGrading/ColorGradingCommon.h, строка 12 · prototype

```
UE::ColorGrading::DECLARE_DELEGATE_RetVal_OneParam(bool,FOnGetCurrentVector4Value,FVector4 &)
```

Явное объявление · строки 12–12

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnGetCurrentVector4Value,FVector4 &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1162730"></a>

## UE::PropertyViewer::FFieldIconFinder::GetIcon

Source/Runtime/AdvancedWidgets/Public/Framework/PropertyViewer/FieldIconFinder.h, строка 78 · prototype

```
const FSlateBrush * UE::PropertyViewer::FFieldIconFinder::GetIcon(const UObject * Object)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162309)

<a id="sym-1162731"></a>

## UE::PropertyViewer::FFieldIconFinder::GetFunctionIcon

Source/Runtime/AdvancedWidgets/Public/Framework/PropertyViewer/FieldIconFinder.h, строка 81 · prototype

```
FFieldIconArray UE::PropertyViewer::FFieldIconFinder::GetFunctionIcon(const UFunction * Function)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162310)

<a id="sym-1162732"></a>

## UE::PropertyViewer::FFieldIconFinder::GetFunctionIcon

Source/Runtime/AdvancedWidgets/Public/Framework/PropertyViewer/FieldIconFinder.h, строка 82 · prototype

```
FFieldIconArray UE::PropertyViewer::FFieldIconFinder::GetFunctionIcon(const UFunction * Function,const FFieldColorSettings & Settings)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162311)

<a id="sym-1162733"></a>

## UE::PropertyViewer::FFieldIconFinder::GetPropertyIcon

Source/Runtime/AdvancedWidgets/Public/Framework/PropertyViewer/FieldIconFinder.h, строка 85 · prototype

```
FFieldIconArray UE::PropertyViewer::FFieldIconFinder::GetPropertyIcon(const FProperty * Property)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162312)

<a id="sym-1162734"></a>

## UE::PropertyViewer::FFieldIconFinder::GetPropertyIcon

Source/Runtime/AdvancedWidgets/Public/Framework/PropertyViewer/FieldIconFinder.h, строка 86 · prototype

```
FFieldIconArray UE::PropertyViewer::FFieldIconFinder::GetPropertyIcon(const FProperty * Property,const FFieldColorSettings & Settings)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162313)

<a id="sym-1162735"></a>

## UE::PropertyViewer::IFieldExpander::CanExpandObject

Source/Runtime/AdvancedWidgets/Public/Framework/PropertyViewer/IFieldExpander.h, строка 24 · prototype

```
TOptional<const UClass * > UE::PropertyViewer::IFieldExpander::CanExpandObject(const FObjectPropertyBase * Property,const UObject * Instance) const
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1162736"></a>

## UE::PropertyViewer::IFieldExpander::CanExpandScriptStruct

Source/Runtime/AdvancedWidgets/Public/Framework/PropertyViewer/IFieldExpander.h, строка 26 · prototype

```
bool UE::PropertyViewer::IFieldExpander::CanExpandScriptStruct(const FStructProperty * StructProperty) const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1162737"></a>

## UE::PropertyViewer::IFieldExpander::GetExpandedFunction

Source/Runtime/AdvancedWidgets/Public/Framework/PropertyViewer/IFieldExpander.h, строка 28 · prototype

```
TOptional<const UStruct * > UE::PropertyViewer::IFieldExpander::GetExpandedFunction(const UFunction * Function) const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1162738"></a>

## UE::PropertyViewer::IFieldExpander::~IFieldExpander

Source/Runtime/AdvancedWidgets/Public/Framework/PropertyViewer/IFieldExpander.h, строка 29 · prototype

```
UE::PropertyViewer::IFieldExpander::~IFieldExpander()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1162739"></a>

## UE::PropertyViewer::IFieldExpander::CanExpandFunction

Source/Runtime/AdvancedWidgets/Public/Framework/PropertyViewer/IFieldExpander.h, строка 32 · function

```
bool UE::PropertyViewer::IFieldExpander::CanExpandFunction(const UFunction * Function) const
```

AST · строки 32–35

```
34 Возвращает GetExpandedFunction(Function).IsSet()
```

<a id="sym-1162740"></a>

## UE::PropertyViewer::FFieldExpander_Default::FFieldExpander_Default

Source/Runtime/AdvancedWidgets/Public/Framework/PropertyViewer/IFieldExpander.h, строка 41 · prototype

```
UE::PropertyViewer::FFieldExpander_Default::FFieldExpander_Default()
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1162741"></a>

## UE::PropertyViewer::FFieldExpander_Default::CanExpandObject

Source/Runtime/AdvancedWidgets/Public/Framework/PropertyViewer/IFieldExpander.h, строка 58 · function

```
TOptional<const UClass * > UE::PropertyViewer::FFieldExpander_Default::CanExpandObject(const FObjectPropertyBase * Property,const UObject * Instance) const
```

AST · строки 58–71

```
60 Объявляет — const bool bUseInstanceClass = EnumHasAllFlags(ExpandObject, EObjectExpandFlag::UseInstanceClass);
61 Объявляет — const bool bOnlyIfInstanceValid = EnumHasAllFlags(ExpandObject, EObjectExpandFlag::RequireValidInstance);
62 Если (bOnlyIfInstanceValid && !Instance)
64   Возвращает TOptional<const UClass*>()
66 Если (bUseInstanceClass && Instance)
68   Возвращает Instance->GetClass()
70 Возвращает Property->PropertyClass.Get()
```

<a id="sym-1162742"></a>

## UE::PropertyViewer::FFieldExpander_Default::CanExpandScriptStruct

Source/Runtime/AdvancedWidgets/Public/Framework/PropertyViewer/IFieldExpander.h, строка 73 · function

```
bool UE::PropertyViewer::FFieldExpander_Default::CanExpandScriptStruct(const FStructProperty *) const
```

AST · строки 73–76

```
75 Возвращает bExpandScriptStruct
```

<a id="sym-1162743"></a>

## UE::PropertyViewer::FFieldExpander_Default::GetExpandedFunction

Source/Runtime/AdvancedWidgets/Public/Framework/PropertyViewer/IFieldExpander.h, строка 78 · function

```
TOptional<const UStruct * > UE::PropertyViewer::FFieldExpander_Default::GetExpandedFunction(const UFunction * Function) const
```

AST · строки 78–92

```
80 Если (Function && ExpandFunction == EFunctionExpand::FunctionProperties)
82   Возвращает Function
84 Иначе
84   Если (Function && ExpandFunction == EFunctionExpand::FunctionReturnProperty)
86     Если (const FObjectPropertyBase* ObjectProperty = CastField<const FObjectPropertyBase>(Function->GetReturnProperty()))
88       Возвращает ObjectProperty->PropertyClass.Get()
91 Возвращает TOptional<const UStruct*>()
```

<a id="sym-1162744"></a>

## UE::PropertyViewer::FFieldExpander_Default::SetExpandObject

Source/Runtime/AdvancedWidgets/Public/Framework/PropertyViewer/IFieldExpander.h, строка 94 · function

```
void UE::PropertyViewer::FFieldExpander_Default::SetExpandObject(EObjectExpandFlag InExpandObject)
```

Выполняет присваивание ExpandObject из InExpandObject. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 94–97

```
96 Записывает в ExpandObject значение InExpandObject
```

<a id="sym-1162745"></a>

## UE::PropertyViewer::FFieldExpander_Default::SetExpandScriptStruct

Source/Runtime/AdvancedWidgets/Public/Framework/PropertyViewer/IFieldExpander.h, строка 99 · function

```
void UE::PropertyViewer::FFieldExpander_Default::SetExpandScriptStruct(bool bInExpandScriptStruct)
```

Выполняет присваивание bExpandScriptStruct из bInExpandScriptStruct. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 99–102

```
101 Записывает в bExpandScriptStruct значение bInExpandScriptStruct
```

<a id="sym-1162746"></a>

## UE::PropertyViewer::FFieldExpander_Default::SetExpandFunction

Source/Runtime/AdvancedWidgets/Public/Framework/PropertyViewer/IFieldExpander.h, строка 105 · function

```
void UE::PropertyViewer::FFieldExpander_Default::SetExpandFunction(bool bInExpandFunction)
```

AST · строки 105–108

```
107 Записывает в ExpandFunction значение bInExpandFunction ? EFunctionExpand::FunctionProperties : EFunctionExpand::None
```

<a id="sym-1162747"></a>

## UE::PropertyViewer::FFieldExpander_Default::SetExpandFunction

Source/Runtime/AdvancedWidgets/Public/Framework/PropertyViewer/IFieldExpander.h, строка 110 · function

```
void UE::PropertyViewer::FFieldExpander_Default::SetExpandFunction(EFunctionExpand InExpandFunction)
```

Выполняет присваивание ExpandFunction из InExpandFunction. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 110–113

```
112 Записывает в ExpandFunction значение InExpandFunction
```

<a id="sym-1162748"></a>

## UE::PropertyViewer::ENUM_CLASS_FLAGS

Source/Runtime/AdvancedWidgets/Public/Framework/PropertyViewer/IFieldExpander.h, строка 120 · prototype

```
UE::PropertyViewer::ENUM_CLASS_FLAGS(FFieldExpander_Default::EObjectExpandFlag)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1162749"></a>

## UE::PropertyViewer::IFieldIterator::GetFields

Source/Runtime/AdvancedWidgets/Public/Framework/PropertyViewer/IFieldIterator.h, строка 22 · function

```
TArray<FFieldVariant> UE::PropertyViewer::IFieldIterator::GetFields(const UStruct *) const
```

AST · строки 22–25

```
24 Возвращает TArray<FFieldVariant>()
```

<a id="sym-1162750"></a>

## UE::PropertyViewer::IFieldIterator::GetFields

Source/Runtime/AdvancedWidgets/Public/Framework/PropertyViewer/IFieldIterator.h, строка 28 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS TArray<FFieldVariant> UE::PropertyViewer::IFieldIterator::GetFields(const UStruct * Struct,const FName FieldName,const UStruct * ContainerStruct) const
```

Возвращает результат GetFields с аргументами Struct. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает GetFields(Struct)
```

<a id="sym-1162751"></a>

## UE::PropertyViewer::IFieldIterator::~IFieldIterator

Source/Runtime/AdvancedWidgets/Public/Framework/PropertyViewer/IFieldIterator.h, строка 34 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS UE::PropertyViewer::IFieldIterator::~IFieldIterator()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1162752"></a>

## UE::PropertyViewer::FFieldIterator_BlueprintVisible::GetFields

Source/Runtime/AdvancedWidgets/Public/Framework/PropertyViewer/IFieldIterator.h, строка 39 · prototype

```
TArray<FFieldVariant> UE::PropertyViewer::FFieldIterator_BlueprintVisible::GetFields(const UStruct * Struct,const FName FieldName,const UStruct * ContainerStruct) const
```

[Разбор связанной реализации](symbols-1163.md#sym-1162314)

<a id="sym-1162753"></a>

## UE::PropertyViewer::INotifyHook::OnPreValueChange

Source/Runtime/AdvancedWidgets/Public/Framework/PropertyViewer/INotifyHook.h, строка 15 · prototype

```
void UE::PropertyViewer::INotifyHook::OnPreValueChange(const FPropertyPath & Path)
```

Явное объявление · строки 15–15

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1162754"></a>

## UE::PropertyViewer::INotifyHook::OnPostValueChange

Source/Runtime/AdvancedWidgets/Public/Framework/PropertyViewer/INotifyHook.h, строка 16 · prototype

```
void UE::PropertyViewer::INotifyHook::OnPostValueChange(const FPropertyPath & Path)
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1162755"></a>

## UE::PropertyViewer::FPropertyPath::FPropertyPath

Source/Runtime/AdvancedWidgets/Public/Framework/PropertyViewer/PropertyPath.h, строка 31 · prototype

```
UE::PropertyViewer::FPropertyPath::FPropertyPath()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1162756"></a>

## UE::PropertyViewer::FPropertyPath::FPropertyPath

Source/Runtime/AdvancedWidgets/Public/Framework/PropertyViewer/PropertyPath.h, строка 32 · prototype

```
UE::PropertyViewer::FPropertyPath::FPropertyPath(UObject * Object,const FProperty * Property)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162315)

<a id="sym-1162757"></a>

## UE::PropertyViewer::FPropertyPath::FPropertyPath

Source/Runtime/AdvancedWidgets/Public/Framework/PropertyViewer/PropertyPath.h, строка 33 · prototype

```
UE::PropertyViewer::FPropertyPath::FPropertyPath(UObject * Object,FPropertyArray Properties)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162316)

<a id="sym-1162758"></a>

## UE::PropertyViewer::FPropertyPath::FPropertyPath

Source/Runtime/AdvancedWidgets/Public/Framework/PropertyViewer/PropertyPath.h, строка 34 · prototype

```
UE::PropertyViewer::FPropertyPath::FPropertyPath(const UScriptStruct * ScriptStruct,void * Data,const FProperty * Property)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162317)

<a id="sym-1162759"></a>

## UE::PropertyViewer::FPropertyPath::FPropertyPath

Source/Runtime/AdvancedWidgets/Public/Framework/PropertyViewer/PropertyPath.h, строка 35 · prototype

```
UE::PropertyViewer::FPropertyPath::FPropertyPath(const UScriptStruct * ScriptStruct,void * Data,FPropertyArray Properties)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162318)

<a id="sym-1162760"></a>

## UE::PropertyViewer::FPropertyPath::HasProperty

Source/Runtime/AdvancedWidgets/Public/Framework/PropertyViewer/PropertyPath.h, строка 38 · function

```
bool UE::PropertyViewer::FPropertyPath::HasProperty() const
```

AST · строки 38–41

```
40 Возвращает Properties.Num() != 0
```

<a id="sym-1162761"></a>

## UE::PropertyViewer::FPropertyPath::GetLastProperty

Source/Runtime/AdvancedWidgets/Public/Framework/PropertyViewer/PropertyPath.h, строка 43 · function

```
const FProperty * UE::PropertyViewer::FPropertyPath::GetLastProperty() const
```

AST · строки 43–46

```
45 Возвращает HasProperty() ? Properties.Last() : nullptr
```

<a id="sym-1162762"></a>

## UE::PropertyViewer::FPropertyPath::GetProperties

Source/Runtime/AdvancedWidgets/Public/Framework/PropertyViewer/PropertyPath.h, строка 48 · function

```
TArrayView<const FProperty * const> UE::PropertyViewer::FPropertyPath::GetProperties() const
```

Возвращает результат MakeArrayView с аргументами Properties. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает MakeArrayView(Properties)
```

<a id="sym-1162763"></a>

## UE::PropertyViewer::FPropertyPath::GetContainerPtr

Source/Runtime/AdvancedWidgets/Public/Framework/PropertyViewer/PropertyPath.h, строка 53 · prototype

```
void * UE::PropertyViewer::FPropertyPath::GetContainerPtr()
```

[Разбор связанной реализации](symbols-1163.md#sym-1162319)

<a id="sym-1162764"></a>

## UE::PropertyViewer::FPropertyPath::GetContainerPtr

Source/Runtime/AdvancedWidgets/Public/Framework/PropertyViewer/PropertyPath.h, строка 54 · prototype

```
const void * UE::PropertyViewer::FPropertyPath::GetContainerPtr() const
```

[Разбор связанной реализации](symbols-1163.md#sym-1162320)

<a id="sym-1162765"></a>

## UE::PropertyViewer::FPropertyValueFactory::FHandle::operator ==

Source/Runtime/AdvancedWidgets/Public/Framework/PropertyViewer/PropertyValueFactory.h, строка 36 · function

```
bool UE::PropertyViewer::FPropertyValueFactory::FHandle::operator ==(FHandle Other) const
```

Результат определяет оператор == для левого операнда Id и правого операнда Other.Id.

AST · строки 36–39

```
38 Возвращает Id == Other.Id
```

<a id="sym-1162766"></a>

## UE::PropertyViewer::FPropertyValueFactory::FHandle::operator !=

Source/Runtime/AdvancedWidgets/Public/Framework/PropertyViewer/PropertyValueFactory.h, строка 40 · function

```
bool UE::PropertyViewer::FPropertyValueFactory::FHandle::operator !=(FHandle Other) const
```

Результат определяет оператор != для левого операнда Id и правого операнда Other.Id.

AST · строки 40–43

```
42 Возвращает Id != Other.Id
```

<a id="sym-1162767"></a>

## UE::PropertyViewer::FPropertyValueFactory::FHandle::IsValid

Source/Runtime/AdvancedWidgets/Public/Framework/PropertyViewer/PropertyValueFactory.h, строка 44 · function

```
bool UE::PropertyViewer::FPropertyValueFactory::FHandle::IsValid() const
```

Результат определяет оператор != для левого операнда Id и правого операнда 0.

AST · строки 44–47

```
46 Возвращает Id != 0
```

<a id="sym-1162768"></a>

## UE::PropertyViewer::FPropertyValueFactory::DECLARE_DELEGATE_RetVal_OneParam

Source/Runtime/AdvancedWidgets/Public/Framework/PropertyViewer/PropertyValueFactory.h, строка 59 · prototype

```
UE::PropertyViewer::FPropertyValueFactory::DECLARE_DELEGATE_RetVal_OneParam(TSharedPtr<SWidget>,FOnGenerate,FGenerateArgs)
```

Явное объявление · строки 59–59

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedPtr<SWidget>,FOnGenerate,FGenerateArgs). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-1162769"></a>

## UE::PropertyViewer::FPropertyValueFactory::FPropertyValueFactory

Source/Runtime/AdvancedWidgets/Public/Framework/PropertyViewer/PropertyValueFactory.h, строка 62 · prototype

```
UE::PropertyViewer::FPropertyValueFactory::FPropertyValueFactory()
```

[Разбор связанной реализации](symbols-1163.md#sym-1162322)

<a id="sym-1162770"></a>

## UE::PropertyViewer::FPropertyValueFactory::FPropertyValueFactory

Source/Runtime/AdvancedWidgets/Public/Framework/PropertyViewer/PropertyValueFactory.h, строка 63 · prototype

```
UE::PropertyViewer::FPropertyValueFactory::FPropertyValueFactory(const FPropertyValueFactory &)
```

Явное объявление · строки 63–63

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1162771"></a>

## UE::PropertyViewer::FPropertyValueFactory::operator =

Source/Runtime/AdvancedWidgets/Public/Framework/PropertyViewer/PropertyValueFactory.h, строка 64 · prototype

```
FPropertyValueFactory & UE::PropertyViewer::FPropertyValueFactory::operator =(const FPropertyValueFactory &)
```

Явное объявление · строки 64–64

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1162772"></a>

## UE::PropertyViewer::FPropertyValueFactory::Generate

Source/Runtime/AdvancedWidgets/Public/Framework/PropertyViewer/PropertyValueFactory.h, строка 66 · prototype

```
TSharedPtr<SWidget> UE::PropertyViewer::FPropertyValueFactory::Generate(FGenerateArgs Args) const
```

[Разбор связанной реализации](symbols-1163.md#sym-1162327)

<a id="sym-1162773"></a>

## UE::PropertyViewer::FPropertyValueFactory::GenerateDefault

Source/Runtime/AdvancedWidgets/Public/Framework/PropertyViewer/PropertyValueFactory.h, строка 67 · prototype

```
TSharedPtr<SWidget> UE::PropertyViewer::FPropertyValueFactory::GenerateDefault(FGenerateArgs Args) const
```

[Разбор связанной реализации](symbols-1163.md#sym-1162328)

<a id="sym-1162774"></a>

## UE::PropertyViewer::FPropertyValueFactory::HasCustomPropertyValue

Source/Runtime/AdvancedWidgets/Public/Framework/PropertyViewer/PropertyValueFactory.h, строка 69 · prototype

```
bool UE::PropertyViewer::FPropertyValueFactory::HasCustomPropertyValue(const FFieldClass * Property) const
```

[Разбор связанной реализации](symbols-1163.md#sym-1162329)

<a id="sym-1162775"></a>

## UE::PropertyViewer::FPropertyValueFactory::HasCustomPropertyValue

Source/Runtime/AdvancedWidgets/Public/Framework/PropertyViewer/PropertyValueFactory.h, строка 70 · prototype

```
bool UE::PropertyViewer::FPropertyValueFactory::HasCustomPropertyValue(const UStruct * Struct) const
```

[Разбор связанной реализации](symbols-1163.md#sym-1162330)

<a id="sym-1162776"></a>

## UE::PropertyViewer::FPropertyValueFactory::Register

Source/Runtime/AdvancedWidgets/Public/Framework/PropertyViewer/PropertyValueFactory.h, строка 72 · prototype

```
FHandle UE::PropertyViewer::FPropertyValueFactory::Register(const FFieldClass * Field,FOnGenerate OnGenerate)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162331)

<a id="sym-1162777"></a>

## UE::PropertyViewer::FPropertyValueFactory::Register

Source/Runtime/AdvancedWidgets/Public/Framework/PropertyViewer/PropertyValueFactory.h, строка 73 · prototype

```
FHandle UE::PropertyViewer::FPropertyValueFactory::Register(const UStruct * Struct,FOnGenerate OnGenerate)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162332)

<a id="sym-1162778"></a>

## UE::PropertyViewer::FPropertyValueFactory::Unregister

Source/Runtime/AdvancedWidgets/Public/Framework/PropertyViewer/PropertyValueFactory.h, строка 74 · prototype

```
void UE::PropertyViewer::FPropertyValueFactory::Unregister(FHandle Handle)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162333)

<a id="sym-1162779"></a>

## UE::PropertyViewer::FPropertyValueFactory::MakeHandle

Source/Runtime/AdvancedWidgets/Public/Framework/PropertyViewer/PropertyValueFactory.h, строка 77 · prototype

```
FHandle UE::PropertyViewer::FPropertyValueFactory::MakeHandle()
```

[Разбор связанной реализации](symbols-1163.md#sym-1162334)

<a id="sym-1162780"></a>

## SRadialSliderHeaderDeprecatedWarning

Source/Runtime/AdvancedWidgets/Public/Slate/SRadialSlider.h, строка 9 · function

```
void SRadialSliderHeaderDeprecatedWarning()
```

AST · строки 9–11

```
10 Пустое тело функции.
```

<a id="sym-1162781"></a>

## TriggerSRadialSliderHeaderDeprecatedWarning

Source/Runtime/AdvancedWidgets/Public/Slate/SRadialSlider.h, строка 13 · function

```
void TriggerSRadialSliderHeaderDeprecatedWarning()
```

Передаёт управление SRadialSliderHeaderDeprecatedWarning без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 13–16

```
15 Вызывает SRadialSliderHeaderDeprecatedWarning()
```

<a id="sym-1162782"></a>

## UE::AdvancedWidgets::FAdvancedWidgetsStyle::Create

Source/Runtime/AdvancedWidgets/Public/Styling/AdvancedWidgetsStyle.h, строка 19 · prototype

```
void UE::AdvancedWidgets::FAdvancedWidgetsStyle::Create()
```

[Разбор связанной реализации](symbols-1163.md#sym-1162388)

<a id="sym-1162783"></a>

## UE::AdvancedWidgets::FAdvancedWidgetsStyle::Destroy

Source/Runtime/AdvancedWidgets/Public/Styling/AdvancedWidgetsStyle.h, строка 20 · prototype

```
void UE::AdvancedWidgets::FAdvancedWidgetsStyle::Destroy()
```

[Разбор связанной реализации](symbols-1163.md#sym-1162389)

<a id="sym-1162784"></a>

## UE::AdvancedWidgets::FAdvancedWidgetsStyle::Get

Source/Runtime/AdvancedWidgets/Public/Styling/AdvancedWidgetsStyle.h, строка 21 · prototype

```
const ISlateStyle & UE::AdvancedWidgets::FAdvancedWidgetsStyle::Get()
```

[Разбор связанной реализации](symbols-1163.md#sym-1162387)

<a id="sym-1162785"></a>

## UE::AdvancedWidgets::FAdvancedWidgetsStyle::GetColorSettings

Source/Runtime/AdvancedWidgets/Public/Styling/AdvancedWidgetsStyle.h, строка 23 · function

```
const::UE::PropertyViewer::FFieldColorSettings & UE::AdvancedWidgets::FAdvancedWidgetsStyle::GetColorSettings()
```

Границы Ctags · строки 23–26

```
25 Возвращает ColorSettings
```

<a id="sym-1162786"></a>

## FColorGradingSpinBoxStyle::FColorGradingSpinBoxStyle

Source/Runtime/AdvancedWidgets/Public/Styling/ColorGradingSpinBoxStyle.h, строка 19 · prototype

```
GENERATED_USTRUCT_BODY () FColorGradingSpinBoxStyle::FColorGradingSpinBoxStyle()
```

Реализация для этой записи пока не установлена.

<a id="sym-1162787"></a>

## FColorGradingSpinBoxStyle::~FColorGradingSpinBoxStyle

Source/Runtime/AdvancedWidgets/Public/Styling/ColorGradingSpinBoxStyle.h, строка 21 · prototype

```
FColorGradingSpinBoxStyle::~FColorGradingSpinBoxStyle()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1162788"></a>

## FColorGradingSpinBoxStyle::GetResources

Source/Runtime/AdvancedWidgets/Public/Styling/ColorGradingSpinBoxStyle.h, строка 23 · prototype

```
void FColorGradingSpinBoxStyle::GetResources(TArray<const FSlateBrush * > & OutBrushes) const
```

[Разбор связанной реализации](symbols-1163.md#sym-1162391)

<a id="sym-1162789"></a>

## FColorGradingSpinBoxStyle::GetTypeName

Source/Runtime/AdvancedWidgets/Public/Styling/ColorGradingSpinBoxStyle.h, строка 26 · function

```
const FName FColorGradingSpinBoxStyle::GetTypeName() const
```

AST · строки 26–26

```
26 Возвращает TypeName
```

<a id="sym-1162790"></a>

## FColorGradingSpinBoxStyle::GetDefault

Source/Runtime/AdvancedWidgets/Public/Styling/ColorGradingSpinBoxStyle.h, строка 28 · prototype

```
const FColorGradingSpinBoxStyle & FColorGradingSpinBoxStyle::GetDefault()
```

[Разбор связанной реализации](symbols-1163.md#sym-1162392)

<a id="sym-1162791"></a>

## FColorGradingSpinBoxStyle::SetBorderBrush

Source/Runtime/AdvancedWidgets/Public/Styling/ColorGradingSpinBoxStyle.h, строка 33 · function

```
FColorGradingSpinBoxStyle & FColorGradingSpinBoxStyle::SetBorderBrush(const FSlateBrush & InBorderBrush)
```

Границы Ctags · строки 33–33

```
33 Записывает в BorderBrush значение InBorderBrush
33 Возвращает *this
```

<a id="sym-1162792"></a>

## FColorGradingSpinBoxStyle::SetActiveBorderBrush

Source/Runtime/AdvancedWidgets/Public/Styling/ColorGradingSpinBoxStyle.h, строка 38 · function

```
FColorGradingSpinBoxStyle & FColorGradingSpinBoxStyle::SetActiveBorderBrush(const FSlateBrush & InActiveBorderBrush)
```

Границы Ctags · строки 38–38

```
38 Записывает в ActiveBorderBrush значение InActiveBorderBrush
38 Возвращает *this
```

<a id="sym-1162793"></a>

## FColorGradingSpinBoxStyle::SetHoveredBorderBrush

Source/Runtime/AdvancedWidgets/Public/Styling/ColorGradingSpinBoxStyle.h, строка 43 · function

```
FColorGradingSpinBoxStyle & FColorGradingSpinBoxStyle::SetHoveredBorderBrush(const FSlateBrush & InHoveredBorderBrush)
```

Границы Ctags · строки 43–43

```
43 Записывает в HoveredBorderBrush значение InHoveredBorderBrush
43 Возвращает *this
```

<a id="sym-1162794"></a>

## FColorGradingSpinBoxStyle::SetSelectorBrush

Source/Runtime/AdvancedWidgets/Public/Styling/ColorGradingSpinBoxStyle.h, строка 48 · function

```
FColorGradingSpinBoxStyle & FColorGradingSpinBoxStyle::SetSelectorBrush(const FSlateBrush & InSelectorBrush)
```

Границы Ctags · строки 48–48

```
48 Записывает в SelectorBrush значение InSelectorBrush
48 Возвращает *this
```

<a id="sym-1162795"></a>

## FColorGradingSpinBoxStyle::SetSelectorWidth

Source/Runtime/AdvancedWidgets/Public/Styling/ColorGradingSpinBoxStyle.h, строка 53 · function

```
FColorGradingSpinBoxStyle & FColorGradingSpinBoxStyle::SetSelectorWidth(float InSelectorWidth)
```

Границы Ctags · строки 53–53

```
53 Записывает в SelectorWidth значение InSelectorWidth
53 Возвращает *this
```

<a id="sym-1162796"></a>

## FColorGradingSpinBoxStyle::UnlinkColors

Source/Runtime/AdvancedWidgets/Public/Styling/ColorGradingSpinBoxStyle.h, строка 59 · function

```
void FColorGradingSpinBoxStyle::UnlinkColors()
```

AST · строки 59–65

```
61 Вызывает BorderBrush.UnlinkColors()
62 Вызывает HoveredBorderBrush.UnlinkColors()
63 Вызывает ActiveBorderBrush.UnlinkColors()
64 Вызывает SelectorBrush.UnlinkColors()
```

<a id="sym-1162797"></a>

## UE::ColorGrading::GetColorGradingComponent

Source/Runtime/AdvancedWidgets/Public/Util/ColorGradingUtil.h, строка 11 · prototype

```
EColorGradingComponent UE::ColorGrading::GetColorGradingComponent(EColorGradingColorDisplayMode DisplayMode,int Index)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162393)

Комментарий исходника

```
Get the color grading component typically associated with the given display mode and component index.
```

<a id="sym-1162798"></a>

## FTrackedVector4PropertyHandle::FTrackedVector4PropertyHandle

Source/Runtime/AdvancedWidgets/Public/Util/TrackedVector4PropertyHandle.h, строка 13 · prototype

```
FTrackedVector4PropertyHandle::FTrackedVector4PropertyHandle()
```

[Разбор связанной реализации](symbols-1163.md#sym-1162394)

<a id="sym-1162799"></a>

## FTrackedVector4PropertyHandle::FTrackedVector4PropertyHandle

Source/Runtime/AdvancedWidgets/Public/Util/TrackedVector4PropertyHandle.h, строка 14 · prototype

```
FTrackedVector4PropertyHandle::FTrackedVector4PropertyHandle(TWeakPtr<IPropertyHandle> InHandle)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162395)

<a id="sym-1162800"></a>

## FTrackedVector4PropertyHandle::GetHandle

Source/Runtime/AdvancedWidgets/Public/Util/TrackedVector4PropertyHandle.h, строка 17 · prototype

```
TSharedPtr<IPropertyHandle> FTrackedVector4PropertyHandle::GetHandle() const
```

[Разбор связанной реализации](symbols-1163.md#sym-1162396)

Комментарий исходника

```
Get the underlying property handle.
```

<a id="sym-1162801"></a>

## FTrackedVector4PropertyHandle::SetValue

Source/Runtime/AdvancedWidgets/Public/Util/TrackedVector4PropertyHandle.h, строка 20 · prototype

```
FPropertyAccess::Result FTrackedVector4PropertyHandle::SetValue(const FVector4 & InValue,EPropertyValueSetFlags::Type Flags=EPropertyValueSetFlags::DefaultFlags)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162397)

Комментарий исходника

```
Set the property's vector value
```

<a id="sym-1162802"></a>

## FTrackedVector4PropertyHandle::GetValue

Source/Runtime/AdvancedWidgets/Public/Util/TrackedVector4PropertyHandle.h, строка 23 · prototype

```
FPropertyAccess::Result FTrackedVector4PropertyHandle::GetValue(FVector4 & OutValue) const
```

[Разбор связанной реализации](symbols-1163.md#sym-1162398)

Комментарий исходника

```
Get the property's vector value
```

<a id="sym-1162803"></a>

## FTrackedVector4PropertyHandle::IsSettingValue

Source/Runtime/AdvancedWidgets/Public/Util/TrackedVector4PropertyHandle.h, строка 28 · prototype

```
bool FTrackedVector4PropertyHandle::IsSettingValue() const
```

[Разбор связанной реализации](symbols-1163.md#sym-1162399)

Комментарий исходника

```
@return Whether we're currently inside a call to SetValue
```

<a id="sym-1162804"></a>

## FTrackedVector4PropertyHandle::IsValidHandle

Source/Runtime/AdvancedWidgets/Public/Util/TrackedVector4PropertyHandle.h, строка 33 · prototype

```
bool FTrackedVector4PropertyHandle::IsValidHandle() const
```

[Разбор связанной реализации](symbols-1163.md#sym-1162400)

Комментарий исходника

```
@return Whether or not the handle points to a valid property node. This can be true but GetProperty may still return null
```

<a id="sym-1162805"></a>

## UE::ColorGrading::SColorGradingComponentViewer::DECLARE_DELEGATE_OneParam

Source/Runtime/AdvancedWidgets/Public/Widgets/ColorGrading/SColorGradingComponentViewer.h, строка 30 · prototype

```
UE::ColorGrading::SColorGradingComponentViewer::DECLARE_DELEGATE_OneParam(FOnValueChanged,float)
```

Явное объявление · строки 30–30

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnValueChanged,float). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1162806"></a>

## UE::ColorGrading::SColorGradingComponentViewer::DECLARE_DELEGATE_FourParams

Source/Runtime/AdvancedWidgets/Public/Widgets/ColorGrading/SColorGradingComponentViewer.h, строка 33 · prototype

```
UE::ColorGrading::SColorGradingComponentViewer::DECLARE_DELEGATE_FourParams(FOnDynamicSliderMinMaxValueChanged,float,TWeakPtr<SWidget>,bool,bool)
```

Явное объявление · строки 33–33

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnDynamicSliderMinMaxValueChanged,float,TWeakPtr<SWidget>,bool,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:75  UE_PRIVATE_DECLARE_DELEGATE( DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-1162807"></a>

## UE::ColorGrading::SColorGradingComponentViewer::SLATE_BEGIN_ARGS

Source/Runtime/AdvancedWidgets/Public/Widgets/ColorGrading/SColorGradingComponentViewer.h, строка 35 · function

```
UE::ColorGrading::SColorGradingComponentViewer::SLATE_BEGIN_ARGS(SColorGradingComponentViewer)
```

AST · строки 35–51

```
36 Инициализирует — : _Value(0.f) , _MinValue(0.f) , _MaxValue(2.f) , _MinFractionalDigits(DefaultMinFractionalDigits) , _MaxFractionalDigits(DefaultMaxFractionalDigits) , _Delta(0.f) , _ShiftMultiplier(10.f) , _CtrlMultiplier(0.1f) , _SupportDynamicSliderMaxValue(false) , _SupportDynamicSliderMinValue(false) , _SliderExponent(1.f) , _OnValueChanged() , _OnQueryCurrentColor() , _UseCompactDisplay(false) , _AllowSpin(true)
51 Пустое тело функции.
```

<a id="sym-1162808"></a>

## UE::ColorGrading::SColorGradingComponentViewer::SLATE_ATTRIBUTE

Source/Runtime/AdvancedWidgets/Public/Widgets/ColorGrading/SColorGradingComponentViewer.h, строка 54 · prototype

```
UE::ColorGrading::SColorGradingComponentViewer::SLATE_ATTRIBUTE(TOptional<float>,Value)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
The value to display
```

<a id="sym-1162809"></a>

## UE::ColorGrading::SColorGradingComponentViewer::~SColorGradingComponentViewer

Source/Runtime/AdvancedWidgets/Public/Widgets/ColorGrading/SColorGradingComponentViewer.h, строка 112 · prototype

```
UE_API UE::ColorGrading::SColorGradingComponentViewer::~SColorGradingComponentViewer()
```

[Разбор связанной реализации](symbols-1163.md#sym-1162466)

<a id="sym-1162810"></a>

## UE::ColorGrading::SColorGradingComponentViewer::Construct

Source/Runtime/AdvancedWidgets/Public/Widgets/ColorGrading/SColorGradingComponentViewer.h, строка 119 · prototype

```
UE_API void UE::ColorGrading::SColorGradingComponentViewer::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162467)

Комментарий исходника

```
Construct the widget

@param InArgs   A declaration from which to construct the widget
```

<a id="sym-1162811"></a>

## UE::ColorGrading::SColorGradingComponentViewer::GetMaxSliderValue

Source/Runtime/AdvancedWidgets/Public/Widgets/ColorGrading/SColorGradingComponentViewer.h, строка 122 · prototype

```
UE_API float UE::ColorGrading::SColorGradingComponentViewer::GetMaxSliderValue() const
```

[Разбор связанной реализации](symbols-1163.md#sym-1162468)

Комментарий исходника

```
Get the maximum slider value
```

<a id="sym-1162812"></a>

## UE::ColorGrading::SColorGradingComponentViewer::GetMinSliderValue

Source/Runtime/AdvancedWidgets/Public/Widgets/ColorGrading/SColorGradingComponentViewer.h, строка 125 · prototype

```
UE_API float UE::ColorGrading::SColorGradingComponentViewer::GetMinSliderValue() const
```

[Разбор связанной реализации](symbols-1163.md#sym-1162469)

Комментарий исходника

```
Get the minimum slider value
```

<a id="sym-1162813"></a>

## UE::ColorGrading::SColorGradingComponentViewer::GetValue

Source/Runtime/AdvancedWidgets/Public/Widgets/ColorGrading/SColorGradingComponentViewer.h, строка 130 · prototype

```
UE_API float UE::ColorGrading::SColorGradingComponentViewer::GetValue() const
```

[Разбор связанной реализации](symbols-1163.md#sym-1162470)

Комментарий исходника

```
Get the value as a non-optional float
```

<a id="sym-1162814"></a>

## UE::ColorGrading::SColorGradingComponentViewer::GetComponentLabelText

Source/Runtime/AdvancedWidgets/Public/Widgets/ColorGrading/SColorGradingComponentViewer.h, строка 133 · prototype

```
UE_API FText UE::ColorGrading::SColorGradingComponentViewer::GetComponentLabelText() const
```

[Разбор связанной реализации](symbols-1163.md#sym-1162471)

Комментарий исходника

```
Get the component's name as shown on a short label
```

<a id="sym-1162815"></a>

## UE::ColorGrading::SColorGradingComponentViewer::GetComponentToolTipText

Source/Runtime/AdvancedWidgets/Public/Widgets/ColorGrading/SColorGradingComponentViewer.h, строка 136 · prototype

```
UE_API FText UE::ColorGrading::SColorGradingComponentViewer::GetComponentToolTipText() const
```

[Разбор связанной реализации](symbols-1163.md#sym-1162472)

Комментарий исходника

```
Get the component's name as shown in a tooltip
```

<a id="sym-1162816"></a>

## UE::ColorGrading::SColorGradingPicker::DECLARE_MULTICAST_DELEGATE_FourParams

Source/Runtime/AdvancedWidgets/Public/Widgets/ColorGrading/SColorGradingPicker.h, строка 28 · prototype

```
UE::ColorGrading::SColorGradingPicker::DECLARE_MULTICAST_DELEGATE_FourParams(FOnNumericEntryBoxDynamicSliderMinMaxValueChanged,float,TWeakPtr<SWidget>,bool,bool)
```

Явное объявление · строки 28–28

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnNumericEntryBoxDynamicSliderMinMaxValueChanged,float,TWeakPtr<SWidget>,bool,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:76  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-1162817"></a>

## UE::ColorGrading::SColorGradingPicker::DECLARE_DELEGATE_TwoParams

Source/Runtime/AdvancedWidgets/Public/Widgets/ColorGrading/SColorGradingPicker.h, строка 31 · prototype

```
UE::ColorGrading::SColorGradingPicker::DECLARE_DELEGATE_TwoParams(FOnColorGradingPickerValueChanged,FVector4 &,bool)
```

Явное объявление · строки 31–31

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnColorGradingPickerValueChanged,FVector4 &,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1162818"></a>

## UE::ColorGrading::SColorGradingPicker::SLATE_BEGIN_ARGS

Source/Runtime/AdvancedWidgets/Public/Widgets/ColorGrading/SColorGradingPicker.h, строка 34 · function

```
UE::ColorGrading::SColorGradingPicker::SLATE_BEGIN_ARGS(SColorGradingPicker)
```

AST · строки 34–45

```
35 Инициализирует — : _AllowSpin(true) , _SupportDynamicSliderMaxValue(false) , _SupportDynamicSliderMinValue(false) , _DesiredWheelSize() , _MainDelta(0.01f) , _MainShiftMultiplier(10.f) , _MainCtrlMultiplier(0.1f) , _ColorGradingModes(EColorGradingModes::Saturation) , _OnColorCommitted() , _OnQueryCurrentColor()
45 Пустое тело функции.
```

<a id="sym-1162819"></a>

## UE::ColorGrading::SColorGradingPicker::SLATE_ARGUMENT

Source/Runtime/AdvancedWidgets/Public/Widgets/ColorGrading/SColorGradingPicker.h, строка 47 · prototype

```
UE::ColorGrading::SColorGradingPicker::SLATE_ARGUMENT(TOptional<float>,ValueMin)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1162820"></a>

## UE::ColorGrading::SColorGradingPicker::Construct

Source/Runtime/AdvancedWidgets/Public/Widgets/ColorGrading/SColorGradingPicker.h, строка 101 · prototype

```
void UE::ColorGrading::SColorGradingPicker::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162474)

Комментарий исходника

```
Construct the widget

@param InArgs Declaration from which to construct the widget.
```

<a id="sym-1162821"></a>

## UE::ColorGrading::SColorGradingPicker::GetOnNumericEntryBoxDynamicSliderMaxValueChangedDelegate

Source/Runtime/AdvancedWidgets/Public/Widgets/ColorGrading/SColorGradingPicker.h, строка 103 · function

```
FOnNumericEntryBoxDynamicSliderMinMaxValueChanged & UE::ColorGrading::SColorGradingPicker::GetOnNumericEntryBoxDynamicSliderMaxValueChangedDelegate()
```

Границы Ctags · строки 103–103

```
103 Возвращает OnNumericEntryBoxDynamicSliderMaxValueChanged
```

<a id="sym-1162822"></a>

## UE::ColorGrading::SColorGradingPicker::GetOnNumericEntryBoxDynamicSliderMinValueChangedDelegate

Source/Runtime/AdvancedWidgets/Public/Widgets/ColorGrading/SColorGradingPicker.h, строка 104 · function

```
FOnNumericEntryBoxDynamicSliderMinMaxValueChanged & UE::ColorGrading::SColorGradingPicker::GetOnNumericEntryBoxDynamicSliderMinValueChangedDelegate()
```

Границы Ctags · строки 104–104

```
104 Возвращает OnNumericEntryBoxDynamicSliderMinValueChanged
```

<a id="sym-1162823"></a>

## UE::ColorGrading::SColorGradingPicker::OnDynamicSliderMaxValueChanged

Source/Runtime/AdvancedWidgets/Public/Widgets/ColorGrading/SColorGradingPicker.h, строка 107 · prototype

```
void UE::ColorGrading::SColorGradingPicker::OnDynamicSliderMaxValueChanged(float NewMaxSliderValue,TWeakPtr<SWidget> InValueChangedSourceWidget,bool IsOriginator,bool UpdateOnlyIfHigher)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162489)

Комментарий исходника

```
Callback when the max/min spinner value are changed (only apply if SupportDynamicSliderMaxValue or SupportDynamicSliderMinValue are true)
```

<a id="sym-1162824"></a>

## UE::ColorGrading::SColorGradingPicker::OnDynamicSliderMinValueChanged

Source/Runtime/AdvancedWidgets/Public/Widgets/ColorGrading/SColorGradingPicker.h, строка 108 · prototype

```
void UE::ColorGrading::SColorGradingPicker::OnDynamicSliderMinValueChanged(float NewMinSliderValue,TWeakPtr<SWidget> InValueChangedSourceWidget,bool IsOriginator,bool UpdateOnlyIfLower)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162490)

<a id="sym-1162825"></a>

## UE::ColorGrading::SColorGradingPicker::TransformLinearColorRangeToColorGradingRange

Source/Runtime/AdvancedWidgets/Public/Widgets/ColorGrading/SColorGradingPicker.h, строка 112 · prototype

```
void UE::ColorGrading::SColorGradingPicker::TransformLinearColorRangeToColorGradingRange(FVector4 & VectorValue) const
```

[Разбор связанной реализации](symbols-1163.md#sym-1162484)

<a id="sym-1162826"></a>

## UE::ColorGrading::SColorGradingPicker::TransformColorGradingRangeToLinearColorRange

Source/Runtime/AdvancedWidgets/Public/Widgets/ColorGrading/SColorGradingPicker.h, строка 113 · prototype

```
void UE::ColorGrading::SColorGradingPicker::TransformColorGradingRangeToLinearColorRange(FVector4 & VectorValue) const
```

[Разбор связанной реализации](symbols-1163.md#sym-1162485)

<a id="sym-1162827"></a>

## UE::ColorGrading::SColorGradingPicker::TransformColorGradingRangeToLinearColorRange

Source/Runtime/AdvancedWidgets/Public/Widgets/ColorGrading/SColorGradingPicker.h, строка 114 · prototype

```
void UE::ColorGrading::SColorGradingPicker::TransformColorGradingRangeToLinearColorRange(float & FloatValue)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162486)

<a id="sym-1162828"></a>

## UE::ColorGrading::SColorGradingPicker::OnGetMainValue

Source/Runtime/AdvancedWidgets/Public/Widgets/ColorGrading/SColorGradingPicker.h, строка 116 · prototype

```
TOptional<float> UE::ColorGrading::SColorGradingPicker::OnGetMainValue() const
```

[Разбор связанной реализации](symbols-1163.md#sym-1162483)

<a id="sym-1162829"></a>

## UE::ColorGrading::SColorGradingPicker::OnMainValueChanged

Source/Runtime/AdvancedWidgets/Public/Widgets/ColorGrading/SColorGradingPicker.h, строка 117 · prototype

```
void UE::ColorGrading::SColorGradingPicker::OnMainValueChanged(float InValue,bool ShouldCommitValueChanges)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162481)

<a id="sym-1162830"></a>

## UE::ColorGrading::SColorGradingPicker::OnMainValueCommitted

Source/Runtime/AdvancedWidgets/Public/Widgets/ColorGrading/SColorGradingPicker.h, строка 118 · prototype

```
void UE::ColorGrading::SColorGradingPicker::OnMainValueCommitted(float InValue,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162482)

<a id="sym-1162831"></a>

## UE::ColorGrading::SColorGradingPicker::GetCurrentLinearColor

Source/Runtime/AdvancedWidgets/Public/Widgets/ColorGrading/SColorGradingPicker.h, строка 120 · prototype

```
FLinearColor UE::ColorGrading::SColorGradingPicker::GetCurrentLinearColor()
```

[Разбор связанной реализации](symbols-1163.md#sym-1162487)

<a id="sym-1162832"></a>

## UE::ColorGrading::SColorGradingPicker::IsEntryBoxEnabled

Source/Runtime/AdvancedWidgets/Public/Widgets/ColorGrading/SColorGradingPicker.h, строка 122 · prototype

```
bool UE::ColorGrading::SColorGradingPicker::IsEntryBoxEnabled() const
```

[Разбор связанной реализации](symbols-1163.md#sym-1162475)

<a id="sym-1162833"></a>

## UE::ColorGrading::SColorGradingPicker::HandleCurrentColorValueChanged

Source/Runtime/AdvancedWidgets/Public/Widgets/ColorGrading/SColorGradingPicker.h, строка 125 · prototype

```
void UE::ColorGrading::SColorGradingPicker::HandleCurrentColorValueChanged(const FLinearColor & NewValue,bool ShouldCommitValueChanges)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162488)

Комментарий исходника

```
Callback for value changes in the color spectrum picker.
```

<a id="sym-1162834"></a>

## UE::ColorGrading::SColorGradingPicker::HandleColorWheelMouseCaptureBegin

Source/Runtime/AdvancedWidgets/Public/Widgets/ColorGrading/SColorGradingPicker.h, строка 127 · prototype

```
void UE::ColorGrading::SColorGradingPicker::HandleColorWheelMouseCaptureBegin(const FLinearColor & InValue)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162476)

<a id="sym-1162835"></a>

## UE::ColorGrading::SColorGradingPicker::HandleColorWheelMouseCaptureEnd

Source/Runtime/AdvancedWidgets/Public/Widgets/ColorGrading/SColorGradingPicker.h, строка 128 · prototype

```
void UE::ColorGrading::SColorGradingPicker::HandleColorWheelMouseCaptureEnd(const FLinearColor & InValue)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162477)

<a id="sym-1162836"></a>

## UE::ColorGrading::SColorGradingPicker::OnBeginSliderMovement

Source/Runtime/AdvancedWidgets/Public/Widgets/ColorGrading/SColorGradingPicker.h, строка 130 · prototype

```
void UE::ColorGrading::SColorGradingPicker::OnBeginSliderMovement()
```

[Разбор связанной реализации](symbols-1163.md#sym-1162478)

<a id="sym-1162837"></a>

## UE::ColorGrading::SColorGradingPicker::OnEndSliderMovement

Source/Runtime/AdvancedWidgets/Public/Widgets/ColorGrading/SColorGradingPicker.h, строка 131 · prototype

```
void UE::ColorGrading::SColorGradingPicker::OnEndSliderMovement(float NewValue)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162479)

<a id="sym-1162838"></a>

## UE::ColorGrading::SColorGradingPicker::AdjustRatioValue

Source/Runtime/AdvancedWidgets/Public/Widgets/ColorGrading/SColorGradingPicker.h, строка 132 · prototype

```
void UE::ColorGrading::SColorGradingPicker::AdjustRatioValue(FVector4 & NewValue)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162480)

<a id="sym-1162839"></a>

## UE::ColorGrading::SColorGradingWheel::DECLARE_DELEGATE_OneParam

Source/Runtime/AdvancedWidgets/Public/Widgets/ColorGrading/SColorGradingWheel.h, строка 27 · prototype

```
UE::ColorGrading::SColorGradingWheel::DECLARE_DELEGATE_OneParam(FOnColorGradingWheelMouseCapture,const FLinearColor &)
```

Явное объявление · строки 27–27

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnColorGradingWheelMouseCapture,const FLinearColor &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1162840"></a>

## UE::ColorGrading::SColorGradingWheel::DECLARE_DELEGATE_OneParam

Source/Runtime/AdvancedWidgets/Public/Widgets/ColorGrading/SColorGradingWheel.h, строка 28 · prototype

```
UE::ColorGrading::SColorGradingWheel::DECLARE_DELEGATE_OneParam(FOnColorGradingWheelValueChanged,const FLinearColor &)
```

Явное объявление · строки 28–28

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnColorGradingWheelValueChanged,const FLinearColor &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1162841"></a>

## UE::ColorGrading::SColorGradingWheel::SLATE_BEGIN_ARGS

Source/Runtime/AdvancedWidgets/Public/Widgets/ColorGrading/SColorGradingWheel.h, строка 30 · function

```
UE::ColorGrading::SColorGradingWheel::SLATE_BEGIN_ARGS(SColorGradingWheel)
```

AST · строки 30–37

```
31 Инициализирует — : _SelectedColor() , _DesiredWheelSize() , _ExponentDisplacement() , _OnMouseCaptureBegin() , _OnMouseCaptureEnd() , _OnValueChanged()
37 Пустое тело функции.
```

<a id="sym-1162842"></a>

## UE::ColorGrading::SColorGradingWheel::SColorGradingWheel

Source/Runtime/AdvancedWidgets/Public/Widgets/ColorGrading/SColorGradingWheel.h, строка 58 · prototype

```
UE::ColorGrading::SColorGradingWheel::SColorGradingWheel()
```

[Разбор связанной реализации](symbols-1163.md#sym-1162492)

<a id="sym-1162843"></a>

## UE::ColorGrading::SColorGradingWheel::Construct

Source/Runtime/AdvancedWidgets/Public/Widgets/ColorGrading/SColorGradingWheel.h, строка 65 · prototype

```
void UE::ColorGrading::SColorGradingWheel::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162493)

Комментарий исходника

```
Construct this widget.

@param InArgs The declaration data for this widget.
```

<a id="sym-1162844"></a>

## UE::ColorGrading::SColorGradingWheel::ComputeDesiredSize

Source/Runtime/AdvancedWidgets/Public/Widgets/ColorGrading/SColorGradingWheel.h, строка 71 · prototype

```
FVector2D UE::ColorGrading::SColorGradingWheel::ComputeDesiredSize(float) const
```

[Разбор связанной реализации](symbols-1163.md#sym-1162500)

<a id="sym-1162845"></a>

## UE::ColorGrading::SColorGradingWheel::OnMouseButtonDoubleClick

Source/Runtime/AdvancedWidgets/Public/Widgets/ColorGrading/SColorGradingWheel.h, строка 72 · prototype

```
FReply UE::ColorGrading::SColorGradingWheel::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162501)

<a id="sym-1162846"></a>

## UE::ColorGrading::SColorGradingWheel::OnMouseButtonDown

Source/Runtime/AdvancedWidgets/Public/Widgets/ColorGrading/SColorGradingWheel.h, строка 73 · prototype

```
FReply UE::ColorGrading::SColorGradingWheel::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162502)

<a id="sym-1162847"></a>

## UE::ColorGrading::SColorGradingWheel::OnMouseButtonUp

Source/Runtime/AdvancedWidgets/Public/Widgets/ColorGrading/SColorGradingWheel.h, строка 74 · prototype

```
FReply UE::ColorGrading::SColorGradingWheel::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162503)

<a id="sym-1162848"></a>

## UE::ColorGrading::SColorGradingWheel::OnMouseMove

Source/Runtime/AdvancedWidgets/Public/Widgets/ColorGrading/SColorGradingWheel.h, строка 75 · prototype

```
FReply UE::ColorGrading::SColorGradingWheel::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162504)

<a id="sym-1162849"></a>

## UE::ColorGrading::SColorGradingWheel::OnPaint

Source/Runtime/AdvancedWidgets/Public/Widgets/ColorGrading/SColorGradingWheel.h, строка 76 · prototype

```
int32 UE::ColorGrading::SColorGradingWheel::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-1163.md#sym-1162505)

<a id="sym-1162850"></a>

## UE::ColorGrading::SColorGradingWheel::CalcRelativePositionFromCenter

Source/Runtime/AdvancedWidgets/Public/Widgets/ColorGrading/SColorGradingWheel.h, строка 85 · prototype

```
UE::Slate::FDeprecateVector2DResult UE::ColorGrading::SColorGradingWheel::CalcRelativePositionFromCenter() const
```

[Разбор связанной реализации](symbols-1163.md#sym-1162506)

Комментарий исходника

```
Calculates the position of the color selection indicator.

@return The position relative to the widget.
```

<a id="sym-1162851"></a>

## UE::ColorGrading::SColorGradingWheel::ProcessMouseAction

Source/Runtime/AdvancedWidgets/Public/Widgets/ColorGrading/SColorGradingWheel.h, строка 92 · prototype

```
bool UE::ColorGrading::SColorGradingWheel::ProcessMouseAction(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent,bool bProcessWhenOutsideColorWheel)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162507)

Комментарий исходника

```
Performs actions according to mouse click / move

@return	True if the mouse action occurred within the color wheel radius
```

<a id="sym-1162852"></a>

## UE::ColorGrading::SColorGradingWheel::SetSelectedColorAttribute

Source/Runtime/AdvancedWidgets/Public/Widgets/ColorGrading/SColorGradingWheel.h, строка 95 · prototype

```
void UE::ColorGrading::SColorGradingWheel::SetSelectedColorAttribute(TAttribute<FLinearColor> InSelectedColor)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162494)

<a id="sym-1162853"></a>

## UE::ColorGrading::SColorGradingWheel::SetDesiredWheelSizeAttribute

Source/Runtime/AdvancedWidgets/Public/Widgets/ColorGrading/SColorGradingWheel.h, строка 98 · prototype

```
void UE::ColorGrading::SColorGradingWheel::SetDesiredWheelSizeAttribute(TAttribute<int32> InDesiredWheelSize)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162495)

<a id="sym-1162854"></a>

## UE::ColorGrading::SColorGradingWheel::SetExponentDisplacementAttribute

Source/Runtime/AdvancedWidgets/Public/Widgets/ColorGrading/SColorGradingWheel.h, строка 101 · prototype

```
void UE::ColorGrading::SColorGradingWheel::SetExponentDisplacementAttribute(TAttribute<float> InExponentDisplacement)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162496)

<a id="sym-1162855"></a>

## UE::ColorGrading::SColorGradingWheel::GetActualSize

Source/Runtime/AdvancedWidgets/Public/Widgets/ColorGrading/SColorGradingWheel.h, строка 104 · prototype

```
FVector2f UE::ColorGrading::SColorGradingWheel::GetActualSize(const FGeometry & MyGeometry) const
```

[Разбор связанной реализации](symbols-1163.md#sym-1162497)

Комментарий исходника

```
Get the actual size of the wheel, taking into account the available space
```

<a id="sym-1162856"></a>

## UE::ColorGrading::SColorGradingWheel::GetSelectedColorAttribute

Source/Runtime/AdvancedWidgets/Public/Widgets/ColorGrading/SColorGradingWheel.h, строка 107 · function

```
TSlateAttributeRef<FLinearColor> UE::ColorGrading::SColorGradingWheel::GetSelectedColorAttribute() const
```

AST · строки 107–107

```
107 Возвращает TSlateAttributeRef<FLinearColor>(SharedThis(this), SelectedColorAttribute)
```

<a id="sym-1162857"></a>

## UE::ColorGrading::SColorGradingWheel::GetDesiredWheelSizeAttribute

Source/Runtime/AdvancedWidgets/Public/Widgets/ColorGrading/SColorGradingWheel.h, строка 110 · function

```
TSlateAttributeRef<int32> UE::ColorGrading::SColorGradingWheel::GetDesiredWheelSizeAttribute() const
```

AST · строки 110–110

```
110 Возвращает TSlateAttributeRef<int32>(SharedThis(this), DesiredWheelSizeAttribute)
```

<a id="sym-1162858"></a>

## UE::ColorGrading::SColorGradingWheel::GetExponentDisplacementAttribute

Source/Runtime/AdvancedWidgets/Public/Widgets/ColorGrading/SColorGradingWheel.h, строка 113 · function

```
TSlateAttributeRef<float> UE::ColorGrading::SColorGradingWheel::GetExponentDisplacementAttribute() const
```

AST · строки 113–113

```
113 Возвращает TSlateAttributeRef<float>(SharedThis(this), ExponentDisplacementAttribute)
```

<a id="sym-1162859"></a>

## UE::ColorGrading::SColorGradingWheel::GetReferencerName

Source/Runtime/AdvancedWidgets/Public/Widgets/ColorGrading/SColorGradingWheel.h, строка 139 · prototype

```
FString UE::ColorGrading::SColorGradingWheel::GetReferencerName() const
```

[Разбор связанной реализации](symbols-1163.md#sym-1162498)

Комментарий исходника

```
~ Begin FGCObject
```

<a id="sym-1162860"></a>

## UE::ColorGrading::SColorGradingWheel::AddReferencedObjects

Source/Runtime/AdvancedWidgets/Public/Widgets/ColorGrading/SColorGradingWheel.h, строка 140 · prototype

```
void UE::ColorGrading::SColorGradingWheel::AddReferencedObjects(FReferenceCollector & InCollector)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162499)

<a id="sym-1162861"></a>

## UE::PropertyViewer::SBoolPropertyValue::CreateInstance

Source/Runtime/AdvancedWidgets/Public/Widgets/PropertyViewer/SBoolPropertyValue.h, строка 20 · prototype

```
TSharedPtr<SWidget> UE::PropertyViewer::SBoolPropertyValue::CreateInstance(const FPropertyValueFactory::FGenerateArgs Args)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162508)

<a id="sym-1162862"></a>

## UE::PropertyViewer::SBoolPropertyValue::SLATE_BEGIN_ARGS

Source/Runtime/AdvancedWidgets/Public/Widgets/PropertyViewer/SBoolPropertyValue.h, строка 23 · function

```
UE::PropertyViewer::SBoolPropertyValue::SLATE_BEGIN_ARGS(SBoolPropertyValue)
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-1162863"></a>

## UE::PropertyViewer::SBoolPropertyValue::SLATE_ARGUMENT

Source/Runtime/AdvancedWidgets/Public/Widgets/PropertyViewer/SBoolPropertyValue.h, строка 24 · prototype

```
UE::PropertyViewer::SBoolPropertyValue::SLATE_ARGUMENT(FPropertyPath,Path)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1162864"></a>

## UE::PropertyViewer::SBoolPropertyValue::SLATE_ARGUMENT

Source/Runtime/AdvancedWidgets/Public/Widgets/PropertyViewer/SBoolPropertyValue.h, строка 25 · prototype

```
UE::PropertyViewer::SBoolPropertyValue::SLATE_ARGUMENT(INotifyHook *,NotifyHook)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1162865"></a>

## UE::PropertyViewer::SBoolPropertyValue::SLATE_END_ARGS

Source/Runtime/AdvancedWidgets/Public/Widgets/PropertyViewer/SBoolPropertyValue.h, строка 26 · prototype

```
UE::PropertyViewer::SBoolPropertyValue::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1162866"></a>

## UE::PropertyViewer::SBoolPropertyValue::HandleIsChecked

Source/Runtime/AdvancedWidgets/Public/Widgets/PropertyViewer/SBoolPropertyValue.h, строка 31 · prototype

```
ECheckBoxState UE::PropertyViewer::SBoolPropertyValue::HandleIsChecked() const
```

[Разбор связанной реализации](symbols-1163.md#sym-1162510)

<a id="sym-1162867"></a>

## UE::PropertyViewer::SBoolPropertyValue::HandleCheckStateChanged

Source/Runtime/AdvancedWidgets/Public/Widgets/PropertyViewer/SBoolPropertyValue.h, строка 32 · prototype

```
void UE::PropertyViewer::SBoolPropertyValue::HandleCheckStateChanged(ECheckBoxState NewState)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162511)

<a id="sym-1162868"></a>

## UE::PropertyViewer::SDefaultPropertyValue::CreateInstance

Source/Runtime/AdvancedWidgets/Public/Widgets/PropertyViewer/SDefaultPropertyValue.h, строка 17 · prototype

```
TSharedPtr<SWidget> UE::PropertyViewer::SDefaultPropertyValue::CreateInstance(const FPropertyValueFactory::FGenerateArgs Args)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162512)

<a id="sym-1162869"></a>

## UE::PropertyViewer::SDefaultPropertyValue::SLATE_BEGIN_ARGS

Source/Runtime/AdvancedWidgets/Public/Widgets/PropertyViewer/SDefaultPropertyValue.h, строка 20 · function

```
UE::PropertyViewer::SDefaultPropertyValue::SLATE_BEGIN_ARGS(SDefaultPropertyValue)
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-1162870"></a>

## UE::PropertyViewer::SDefaultPropertyValue::SLATE_ARGUMENT

Source/Runtime/AdvancedWidgets/Public/Widgets/PropertyViewer/SDefaultPropertyValue.h, строка 21 · prototype

```
UE::PropertyViewer::SDefaultPropertyValue::SLATE_ARGUMENT(FPropertyPath,Path)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1162871"></a>

## UE::PropertyViewer::SDefaultPropertyValue::SLATE_END_ARGS

Source/Runtime/AdvancedWidgets/Public/Widgets/PropertyViewer/SDefaultPropertyValue.h, строка 22 · prototype

```
UE::PropertyViewer::SDefaultPropertyValue::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1162872"></a>

## UE::PropertyViewer::SDefaultPropertyValue::GetText

Source/Runtime/AdvancedWidgets/Public/Widgets/PropertyViewer/SDefaultPropertyValue.h, строка 27 · prototype

```
FText UE::PropertyViewer::SDefaultPropertyValue::GetText() const
```

[Разбор связанной реализации](symbols-1163.md#sym-1162514)

<a id="sym-1162873"></a>

## UE::PropertyViewer::SEnumPropertyValue::CreateInstance

Source/Runtime/AdvancedWidgets/Public/Widgets/PropertyViewer/SEnumPropertyValue.h, строка 19 · prototype

```
TSharedPtr<SWidget> UE::PropertyViewer::SEnumPropertyValue::CreateInstance(const FPropertyValueFactory::FGenerateArgs Args)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162515)

<a id="sym-1162874"></a>

## UE::PropertyViewer::SEnumPropertyValue::SLATE_BEGIN_ARGS

Source/Runtime/AdvancedWidgets/Public/Widgets/PropertyViewer/SEnumPropertyValue.h, строка 22 · function

```
UE::PropertyViewer::SEnumPropertyValue::SLATE_BEGIN_ARGS(SEnumPropertyValue)
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-1162875"></a>

## UE::PropertyViewer::SEnumPropertyValue::SLATE_ARGUMENT

Source/Runtime/AdvancedWidgets/Public/Widgets/PropertyViewer/SEnumPropertyValue.h, строка 23 · prototype

```
UE::PropertyViewer::SEnumPropertyValue::SLATE_ARGUMENT(FPropertyPath,Path)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1162876"></a>

## UE::PropertyViewer::SEnumPropertyValue::SLATE_ARGUMENT

Source/Runtime/AdvancedWidgets/Public/Widgets/PropertyViewer/SEnumPropertyValue.h, строка 24 · prototype

```
UE::PropertyViewer::SEnumPropertyValue::SLATE_ARGUMENT(INotifyHook *,NotifyHook)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1162877"></a>

## UE::PropertyViewer::SEnumPropertyValue::SLATE_END_ARGS

Source/Runtime/AdvancedWidgets/Public/Widgets/PropertyViewer/SEnumPropertyValue.h, строка 25 · prototype

```
UE::PropertyViewer::SEnumPropertyValue::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1162878"></a>

## UE::PropertyViewer::SEnumPropertyValue::GetText

Source/Runtime/AdvancedWidgets/Public/Widgets/PropertyViewer/SEnumPropertyValue.h, строка 30 · prototype

```
FText UE::PropertyViewer::SEnumPropertyValue::GetText() const
```

[Разбор связанной реализации](symbols-1163.md#sym-1162517)

<a id="sym-1162879"></a>

## UE::PropertyViewer::SEnumPropertyValue::OnGetMenuContent

Source/Runtime/AdvancedWidgets/Public/Widgets/PropertyViewer/SEnumPropertyValue.h, строка 31 · prototype

```
TSharedRef<SWidget> UE::PropertyViewer::SEnumPropertyValue::OnGetMenuContent()
```

[Разбор связанной реализации](symbols-1163.md#sym-1162519)

<a id="sym-1162880"></a>

## UE::PropertyViewer::SEnumPropertyValue::SetEnumEntry

Source/Runtime/AdvancedWidgets/Public/Widgets/PropertyViewer/SEnumPropertyValue.h, строка 33 · prototype

```
void UE::PropertyViewer::SEnumPropertyValue::SetEnumEntry(int32 Index)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162520)

Комментарий исходника

```
bool IsEnumEntryChecked(int32 Index) const;
```

<a id="sym-1162881"></a>

## UE::PropertyViewer::SEnumPropertyValue::GetCurrentValue

Source/Runtime/AdvancedWidgets/Public/Widgets/PropertyViewer/SEnumPropertyValue.h, строка 34 · prototype

```
int32 UE::PropertyViewer::SEnumPropertyValue::GetCurrentValue() const
```

[Разбор связанной реализации](symbols-1163.md#sym-1162518)

<a id="sym-1162882"></a>

## UE::PropertyViewer::SFieldIcon::SLATE_BEGIN_ARGS

Source/Runtime/AdvancedWidgets/Public/Widgets/PropertyViewer/SFieldIcon.h, строка 16 · function

```
UE::PropertyViewer::SFieldIcon::SLATE_BEGIN_ARGS(SFieldIcon)
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-1162883"></a>

## UE::PropertyViewer::SFieldIcon::SLATE_ARGUMENT

Source/Runtime/AdvancedWidgets/Public/Widgets/PropertyViewer/SFieldIcon.h, строка 17 · prototype

```
UE::PropertyViewer::SFieldIcon::SLATE_ARGUMENT(TOptional<const FFieldColorSettings>,OverrideColorSettings)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1162884"></a>

## UE::PropertyViewer::SFieldIcon::SLATE_END_ARGS

Source/Runtime/AdvancedWidgets/Public/Widgets/PropertyViewer/SFieldIcon.h, строка 18 · prototype

```
UE::PropertyViewer::SFieldIcon::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1162885"></a>

## UE::PropertyViewer::SFieldIcon::Construct

Source/Runtime/AdvancedWidgets/Public/Widgets/PropertyViewer/SFieldIcon.h, строка 21 · prototype

```
void UE::PropertyViewer::SFieldIcon::Construct(const FArguments & InArgs,const UScriptStruct * Struct)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162522)

<a id="sym-1162886"></a>

## UE::PropertyViewer::SFieldIcon::Construct

Source/Runtime/AdvancedWidgets/Public/Widgets/PropertyViewer/SFieldIcon.h, строка 22 · prototype

```
void UE::PropertyViewer::SFieldIcon::Construct(const FArguments & InArgs,const FProperty * Property)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162523)

<a id="sym-1162887"></a>

## UE::PropertyViewer::SFieldIcon::Construct

Source/Runtime/AdvancedWidgets/Public/Widgets/PropertyViewer/SFieldIcon.h, строка 23 · prototype

```
void UE::PropertyViewer::SFieldIcon::Construct(const FArguments & InArgs,const UFunction * FunctionToDisplay)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162524)

<a id="sym-1162888"></a>

## UE::PropertyViewer::SFieldName::SLATE_BEGIN_ARGS

Source/Runtime/AdvancedWidgets/Public/Widgets/PropertyViewer/SFieldName.h, строка 19 · function

```
UE::PropertyViewer::SFieldName::SLATE_BEGIN_ARGS(SFieldName)
```

AST · строки 19–20

```
20 Пустое тело функции.
```

<a id="sym-1162889"></a>

## UE::PropertyViewer::SFieldName::SLATE_ARGUMENT_DEFAULT

Source/Runtime/AdvancedWidgets/Public/Widgets/PropertyViewer/SFieldName.h, строка 22 · prototype

```
UE::PropertyViewer::SFieldName::SLATE_ARGUMENT_DEFAULT(bool,bShowIcon)
```

[Одноимённые определения макроса](macros.md#macro-1804)

Комментарий исходника

```
Show the class icon or the color that correspond to the property type.
```

<a id="sym-1162890"></a>

## UE::PropertyViewer::SFieldName::SLATE_ARGUMENT_DEFAULT

Source/Runtime/AdvancedWidgets/Public/Widgets/PropertyViewer/SFieldName.h, строка 24 · prototype

```
UE::PropertyViewer::SFieldName::SLATE_ARGUMENT_DEFAULT(bool,bSanitizeName)
```

[Одноимённые определения макроса](macros.md#macro-1804)

Комментарий исходника

```
Sanitize the property name.
```

<a id="sym-1162891"></a>

## UE::PropertyViewer::SFieldName::SLATE_ARGUMENT

Source/Runtime/AdvancedWidgets/Public/Widgets/PropertyViewer/SFieldName.h, строка 26 · prototype

```
UE::PropertyViewer::SFieldName::SLATE_ARGUMENT(TOptional<FText>,OverrideDisplayName)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
Override the DisplayName of the container name.
```

<a id="sym-1162892"></a>

## UE::PropertyViewer::SFieldName::SLATE_ARGUMENT

Source/Runtime/AdvancedWidgets/Public/Widgets/PropertyViewer/SFieldName.h, строка 28 · prototype

```
UE::PropertyViewer::SFieldName::SLATE_ARGUMENT(TOptional<const FFieldColorSettings>,OverrideIconColorSettings)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
Override the color settings of the icon.
```

<a id="sym-1162893"></a>

## UE::PropertyViewer::SFieldName::SLATE_ATTRIBUTE

Source/Runtime/AdvancedWidgets/Public/Widgets/PropertyViewer/SFieldName.h, строка 30 · prototype

```
UE::PropertyViewer::SFieldName::SLATE_ATTRIBUTE(FText,HighlightText)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
The current highlighted text.
```

<a id="sym-1162894"></a>

## UE::PropertyViewer::SFieldName::Construct

Source/Runtime/AdvancedWidgets/Public/Widgets/PropertyViewer/SFieldName.h, строка 34 · prototype

```
void UE::PropertyViewer::SFieldName::Construct(const FArguments & InArgs,const UScriptStruct * Struct)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162526)

<a id="sym-1162895"></a>

## UE::PropertyViewer::SFieldName::Construct

Source/Runtime/AdvancedWidgets/Public/Widgets/PropertyViewer/SFieldName.h, строка 35 · prototype

```
void UE::PropertyViewer::SFieldName::Construct(const FArguments & InArgs,const FProperty * Property)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162527)

<a id="sym-1162896"></a>

## UE::PropertyViewer::SFieldName::Construct

Source/Runtime/AdvancedWidgets/Public/Widgets/PropertyViewer/SFieldName.h, строка 36 · prototype

```
void UE::PropertyViewer::SFieldName::Construct(const FArguments & InArgs,const UFunction * FunctionToDisplay)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162528)

<a id="sym-1162897"></a>

## UE::PropertyViewer::SFieldName::SetHighlightText

Source/Runtime/AdvancedWidgets/Public/Widgets/PropertyViewer/SFieldName.h, строка 38 · prototype

```
void UE::PropertyViewer::SFieldName::SetHighlightText(TAttribute<FText> InHighlightText)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162530)

<a id="sym-1162898"></a>

## UE::PropertyViewer::SFieldName::GetToolTipText

Source/Runtime/AdvancedWidgets/Public/Widgets/PropertyViewer/SFieldName.h, строка 41 · prototype

```
FText UE::PropertyViewer::SFieldName::GetToolTipText() const
```

[Разбор связанной реализации](symbols-1163.md#sym-1162531)

<a id="sym-1162899"></a>

## UE::PropertyViewer::SFieldName::Construct

Source/Runtime/AdvancedWidgets/Public/Widgets/PropertyViewer/SFieldName.h, строка 42 · prototype

```
void UE::PropertyViewer::SFieldName::Construct(const FArguments & InArgs,const FText & DisplayName,TSharedPtr<SWidget> Icon)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162529)

<a id="sym-1162900"></a>

## UE::PropertyViewer::SNumericPropertyValue::CreateInstance

Source/Runtime/AdvancedWidgets/Public/Widgets/PropertyViewer/SNumericPropertyValue.h, строка 19 · prototype

```
TSharedPtr<SWidget> UE::PropertyViewer::SNumericPropertyValue::CreateInstance(const FPropertyValueFactory::FGenerateArgs Args)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162532)

<a id="sym-1162901"></a>

## UE::PropertyViewer::SNumericPropertyValue::SLATE_BEGIN_ARGS

Source/Runtime/AdvancedWidgets/Public/Widgets/PropertyViewer/SNumericPropertyValue.h, строка 22 · function

```
UE::PropertyViewer::SNumericPropertyValue::SLATE_BEGIN_ARGS(SNumericPropertyValue)
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-1162902"></a>

## UE::PropertyViewer::SNumericPropertyValue::SLATE_ARGUMENT

Source/Runtime/AdvancedWidgets/Public/Widgets/PropertyViewer/SNumericPropertyValue.h, строка 23 · prototype

```
UE::PropertyViewer::SNumericPropertyValue::SLATE_ARGUMENT(FPropertyPath,Path)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1162903"></a>

## UE::PropertyViewer::SNumericPropertyValue::SLATE_ARGUMENT

Source/Runtime/AdvancedWidgets/Public/Widgets/PropertyViewer/SNumericPropertyValue.h, строка 24 · prototype

```
UE::PropertyViewer::SNumericPropertyValue::SLATE_ARGUMENT(INotifyHook *,NotifyHook)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1162904"></a>

## UE::PropertyViewer::SNumericPropertyValue::SLATE_END_ARGS

Source/Runtime/AdvancedWidgets/Public/Widgets/PropertyViewer/SNumericPropertyValue.h, строка 25 · prototype

```
UE::PropertyViewer::SNumericPropertyValue::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1162905"></a>

## UE::PropertyViewer::SNumericPropertyValue::OnEndSliderMovement_uint64

Source/Runtime/AdvancedWidgets/Public/Widgets/PropertyViewer/SNumericPropertyValue.h, строка 30 · prototype

```
void UE::PropertyViewer::SNumericPropertyValue::OnEndSliderMovement_uint64(uint64 Value)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162534)

<a id="sym-1162906"></a>

## UE::PropertyViewer::SNumericPropertyValue::OnEndSliderMovement_int64

Source/Runtime/AdvancedWidgets/Public/Widgets/PropertyViewer/SNumericPropertyValue.h, строка 31 · prototype

```
void UE::PropertyViewer::SNumericPropertyValue::OnEndSliderMovement_int64(int64 Value)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162535)

<a id="sym-1162907"></a>

## UE::PropertyViewer::SNumericPropertyValue::OnEndSliderMovement_double

Source/Runtime/AdvancedWidgets/Public/Widgets/PropertyViewer/SNumericPropertyValue.h, строка 32 · prototype

```
void UE::PropertyViewer::SNumericPropertyValue::OnEndSliderMovement_double(double Value)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162536)

<a id="sym-1162908"></a>

## UE::PropertyViewer::SNumericPropertyValue::GetCurrentValue_uint64

Source/Runtime/AdvancedWidgets/Public/Widgets/PropertyViewer/SNumericPropertyValue.h, строка 33 · prototype

```
uint64 UE::PropertyViewer::SNumericPropertyValue::GetCurrentValue_uint64() const
```

[Разбор связанной реализации](symbols-1163.md#sym-1162538)

<a id="sym-1162909"></a>

## UE::PropertyViewer::SNumericPropertyValue::GetCurrentValue_int64

Source/Runtime/AdvancedWidgets/Public/Widgets/PropertyViewer/SNumericPropertyValue.h, строка 34 · prototype

```
int64 UE::PropertyViewer::SNumericPropertyValue::GetCurrentValue_int64() const
```

[Разбор связанной реализации](symbols-1163.md#sym-1162540)

<a id="sym-1162910"></a>

## UE::PropertyViewer::SNumericPropertyValue::GetCurrentValue_double

Source/Runtime/AdvancedWidgets/Public/Widgets/PropertyViewer/SNumericPropertyValue.h, строка 35 · prototype

```
double UE::PropertyViewer::SNumericPropertyValue::GetCurrentValue_double() const
```

[Разбор связанной реализации](symbols-1163.md#sym-1162542)

<a id="sym-1162911"></a>

## UE::PropertyViewer::SNumericPropertyValue::OnValueChanged_uint64

Source/Runtime/AdvancedWidgets/Public/Widgets/PropertyViewer/SNumericPropertyValue.h, строка 36 · prototype

```
void UE::PropertyViewer::SNumericPropertyValue::OnValueChanged_uint64(uint64 Value)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162545)

<a id="sym-1162912"></a>

## UE::PropertyViewer::SNumericPropertyValue::OnValueChanged_int64

Source/Runtime/AdvancedWidgets/Public/Widgets/PropertyViewer/SNumericPropertyValue.h, строка 37 · prototype

```
void UE::PropertyViewer::SNumericPropertyValue::OnValueChanged_int64(int64 Value)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162547)

<a id="sym-1162913"></a>

## UE::PropertyViewer::SNumericPropertyValue::OnValueChanged_double

Source/Runtime/AdvancedWidgets/Public/Widgets/PropertyViewer/SNumericPropertyValue.h, строка 38 · prototype

```
void UE::PropertyViewer::SNumericPropertyValue::OnValueChanged_double(double Value)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162549)

<a id="sym-1162914"></a>

## UE::PropertyViewer::SNumericPropertyValue::OnValueCommitted_uint64

Source/Runtime/AdvancedWidgets/Public/Widgets/PropertyViewer/SNumericPropertyValue.h, строка 39 · prototype

```
void UE::PropertyViewer::SNumericPropertyValue::OnValueCommitted_uint64(uint64 Value,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162551)

<a id="sym-1162915"></a>

## UE::PropertyViewer::SNumericPropertyValue::OnValueCommitted_int64

Source/Runtime/AdvancedWidgets/Public/Widgets/PropertyViewer/SNumericPropertyValue.h, строка 40 · prototype

```
void UE::PropertyViewer::SNumericPropertyValue::OnValueCommitted_int64(int64 Value,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162552)

<a id="sym-1162916"></a>

## UE::PropertyViewer::SNumericPropertyValue::OnValueCommitted_double

Source/Runtime/AdvancedWidgets/Public/Widgets/PropertyViewer/SNumericPropertyValue.h, строка 41 · prototype

```
void UE::PropertyViewer::SNumericPropertyValue::OnValueCommitted_double(double Value,ETextCommit::Type CommitInfo)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162553)

<a id="sym-1162917"></a>

## UE::PropertyViewer::SObjectPropertyValue::CreateInstance

Source/Runtime/AdvancedWidgets/Public/Widgets/PropertyViewer/SObjectPropertyValue.h, строка 18 · prototype

```
TSharedPtr<SWidget> UE::PropertyViewer::SObjectPropertyValue::CreateInstance(const FPropertyValueFactory::FGenerateArgs Args)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162554)

<a id="sym-1162918"></a>

## UE::PropertyViewer::SObjectPropertyValue::SLATE_BEGIN_ARGS

Source/Runtime/AdvancedWidgets/Public/Widgets/PropertyViewer/SObjectPropertyValue.h, строка 21 · function

```
UE::PropertyViewer::SObjectPropertyValue::SLATE_BEGIN_ARGS(SObjectPropertyValue)
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-1162919"></a>

## UE::PropertyViewer::SObjectPropertyValue::SLATE_ARGUMENT

Source/Runtime/AdvancedWidgets/Public/Widgets/PropertyViewer/SObjectPropertyValue.h, строка 22 · prototype

```
UE::PropertyViewer::SObjectPropertyValue::SLATE_ARGUMENT(FPropertyPath,Path)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1162920"></a>

## UE::PropertyViewer::SObjectPropertyValue::SLATE_ARGUMENT

Source/Runtime/AdvancedWidgets/Public/Widgets/PropertyViewer/SObjectPropertyValue.h, строка 23 · prototype

```
UE::PropertyViewer::SObjectPropertyValue::SLATE_ARGUMENT(INotifyHook *,NotifyHook)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1162921"></a>

## UE::PropertyViewer::SObjectPropertyValue::SLATE_END_ARGS

Source/Runtime/AdvancedWidgets/Public/Widgets/PropertyViewer/SObjectPropertyValue.h, строка 24 · prototype

```
UE::PropertyViewer::SObjectPropertyValue::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1162922"></a>

## UE::PropertyViewer::SObjectPropertyValue::GetObjectPath

Source/Runtime/AdvancedWidgets/Public/Widgets/PropertyViewer/SObjectPropertyValue.h, строка 33 · prototype

```
FString UE::PropertyViewer::SObjectPropertyValue::GetObjectPath() const
```

[Разбор связанной реализации](symbols-1163.md#sym-1162556)

<a id="sym-1162923"></a>

## UE::PropertyViewer::SObjectPropertyValue::OnObjectSelect

Source/Runtime/AdvancedWidgets/Public/Widgets/PropertyViewer/SObjectPropertyValue.h, строка 35 · prototype

```
void UE::PropertyViewer::SObjectPropertyValue::OnObjectSelect(const FAssetData & InAsset)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162557)

<a id="sym-1162924"></a>

## UE::PropertyViewer::SPropertyViewer::FHandle::operator ==

Source/Runtime/AdvancedWidgets/Public/Widgets/PropertyViewer/SPropertyViewer.h, строка 38 · function

```
bool UE::PropertyViewer::SPropertyViewer::FHandle::operator ==(FHandle Other) const
```

Результат определяет оператор == для левого операнда Id и правого операнда Other.Id.

AST · строки 38–41

```
40 Возвращает Id == Other.Id
```

<a id="sym-1162925"></a>

## UE::PropertyViewer::SPropertyViewer::FHandle::operator !=

Source/Runtime/AdvancedWidgets/Public/Widgets/PropertyViewer/SPropertyViewer.h, строка 42 · function

```
bool UE::PropertyViewer::SPropertyViewer::FHandle::operator !=(FHandle Other) const
```

Результат определяет оператор != для левого операнда Id и правого операнда Other.Id.

AST · строки 42–45

```
44 Возвращает Id != Other.Id
```

<a id="sym-1162926"></a>

## UE::PropertyViewer::SPropertyViewer::FHandle::IsValid

Source/Runtime/AdvancedWidgets/Public/Widgets/PropertyViewer/SPropertyViewer.h, строка 46 · function

```
bool UE::PropertyViewer::SPropertyViewer::FHandle::IsValid() const
```

Результат определяет оператор != для левого операнда Id и правого операнда 0.

AST · строки 46–49

```
48 Возвращает Id != 0
```

<a id="sym-1162927"></a>

## UE::PropertyViewer::SPropertyViewer::GetTypeHash

Source/Runtime/AdvancedWidgets/Public/Widgets/PropertyViewer/SPropertyViewer.h, строка 50 · function

```
uint32 UE::PropertyViewer::SPropertyViewer::GetTypeHash(const FHandle & Other)
```

AST · строки 50–53

```
52 Возвращает ::GetTypeHash(Other.Id)
```

<a id="sym-1162928"></a>

## UE::PropertyViewer::SPropertyViewer::DECLARE_DELEGATE_RetVal_TwoParams

Source/Runtime/AdvancedWidgets/Public/Widgets/PropertyViewer/SPropertyViewer.h, строка 71 · prototype

```
UE::PropertyViewer::SPropertyViewer::DECLARE_DELEGATE_RetVal_TwoParams(TSharedPtr<SWidget>,FGetFieldWidget,FHandle,TArrayView<const FFieldVariant>)
```

Явное объявление · строки 71–71

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedPtr<SWidget>,FGetFieldWidget,FHandle,TArrayView<const FFieldVariant>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-1162929"></a>

## UE::PropertyViewer::SPropertyViewer::DECLARE_DELEGATE_RetVal_TwoParams

Source/Runtime/AdvancedWidgets/Public/Widgets/PropertyViewer/SPropertyViewer.h, строка 72 · prototype

```
UE::PropertyViewer::SPropertyViewer::DECLARE_DELEGATE_RetVal_TwoParams(TSharedPtr<SWidget>,FOnContextMenuOpening,FHandle,TArrayView<const FFieldVariant>)
```

Явное объявление · строки 72–72

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedPtr<SWidget>,FOnContextMenuOpening,FHandle,TArrayView<const FFieldVariant>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-1162930"></a>

## UE::PropertyViewer::SPropertyViewer::DECLARE_DELEGATE_ThreeParams

Source/Runtime/AdvancedWidgets/Public/Widgets/PropertyViewer/SPropertyViewer.h, строка 73 · prototype

```
UE::PropertyViewer::SPropertyViewer::DECLARE_DELEGATE_ThreeParams(FOnSelectionChanged,FHandle,TArrayView<const FFieldVariant>,ESelectInfo::Type)
```

Явное объявление · строки 73–73

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSelectionChanged,FHandle,TArrayView<const FFieldVariant>,ESelectInfo::Type). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1162931"></a>

## UE::PropertyViewer::SPropertyViewer::DECLARE_DELEGATE_TwoParams

Source/Runtime/AdvancedWidgets/Public/Widgets/PropertyViewer/SPropertyViewer.h, строка 74 · prototype

```
UE::PropertyViewer::SPropertyViewer::DECLARE_DELEGATE_TwoParams(FOnDoubleClicked,FHandle,TArrayView<const FFieldVariant>)
```

Явное объявление · строки 74–74

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnDoubleClicked,FHandle,TArrayView<const FFieldVariant>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1162932"></a>

## UE::PropertyViewer::SPropertyViewer::DECLARE_DELEGATE_RetVal_FourParams

Source/Runtime/AdvancedWidgets/Public/Widgets/PropertyViewer/SPropertyViewer.h, строка 75 · prototype

```
UE::PropertyViewer::SPropertyViewer::DECLARE_DELEGATE_RetVal_FourParams(FReply,FOnDragDetected,const FGeometry &,const FPointerEvent &,FHandle,TArrayView<const FFieldVariant>)
```

Явное объявление · строки 75–75

```
Объявляет одноадресный делегат. Аргументы объявления — (FReply,FOnDragDetected,const FGeometry &,const FPointerEvent &,FHandle,TArrayView<const FFieldVariant>). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:81  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type, Param4Type))
```

<a id="sym-1162933"></a>

## UE::PropertyViewer::SPropertyViewer::DECLARE_DELEGATE_RetVal_TwoParams

Source/Runtime/AdvancedWidgets/Public/Widgets/PropertyViewer/SPropertyViewer.h, строка 76 · prototype

```
UE::PropertyViewer::SPropertyViewer::DECLARE_DELEGATE_RetVal_TwoParams(TSharedRef<SWidget>,FOnGenerateContainer,FHandle,TOptional<FText> DisplayName)
```

Явное объявление · строки 76–76

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedRef<SWidget>,FOnGenerateContainer,FHandle,TOptional<FText> DisplayName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-1162934"></a>

## UE::PropertyViewer::SPropertyViewer::SLATE_BEGIN_ARGS

Source/Runtime/AdvancedWidgets/Public/Widgets/PropertyViewer/SPropertyViewer.h, строка 78 · function

```
UE::PropertyViewer::SPropertyViewer::SLATE_BEGIN_ARGS(SPropertyViewer)
```

AST · строки 78–79

```
79 Пустое тело функции.
```

<a id="sym-1162935"></a>

## UE::PropertyViewer::SPropertyViewer::SLATE_ARGUMENT_DEFAULT

Source/Runtime/AdvancedWidgets/Public/Widgets/PropertyViewer/SPropertyViewer.h, строка 81 · prototype

```
UE::PropertyViewer::SPropertyViewer::SLATE_ARGUMENT_DEFAULT(EPropertyVisibility,PropertyVisibility)
```

[Одноимённые определения макроса](macros.md#macro-1804)

Комментарий исходника

```
Allow to edit the instance property.
```

<a id="sym-1162936"></a>

## UE::PropertyViewer::SPropertyViewer::SLATE_ARGUMENT_DEFAULT

Source/Runtime/AdvancedWidgets/Public/Widgets/PropertyViewer/SPropertyViewer.h, строка 83 · prototype

```
UE::PropertyViewer::SPropertyViewer::SLATE_ARGUMENT_DEFAULT(bool,bSanitizeName)
```

[Одноимённые определения макроса](macros.md#macro-1804)

Комментарий исходника

```
Sanitize the field and container name.
```

<a id="sym-1162937"></a>

## UE::PropertyViewer::SPropertyViewer::SLATE_ARGUMENT_DEFAULT

Source/Runtime/AdvancedWidgets/Public/Widgets/PropertyViewer/SPropertyViewer.h, строка 85 · prototype

```
UE::PropertyViewer::SPropertyViewer::SLATE_ARGUMENT_DEFAULT(bool,bShowFieldIcon)
```

[Одноимённые определения макроса](macros.md#macro-1804)

Комментарий исходника

```
Show the icon next to the field name.
```

<a id="sym-1162938"></a>

## UE::PropertyViewer::SPropertyViewer::SLATE_ARGUMENT_DEFAULT

Source/Runtime/AdvancedWidgets/Public/Widgets/PropertyViewer/SPropertyViewer.h, строка 87 · prototype

```
UE::PropertyViewer::SPropertyViewer::SLATE_ARGUMENT_DEFAULT(bool,bSortChildNode)
```

[Одноимённые определения макроса](macros.md#macro-1804)

Комментарий исходника

```
Sort the field after building the list of fields.
```

<a id="sym-1162939"></a>

## UE::PropertyViewer::SPropertyViewer::SLATE_ARGUMENT_DEFAULT

Source/Runtime/AdvancedWidgets/Public/Widgets/PropertyViewer/SPropertyViewer.h, строка 89 · prototype

```
UE::PropertyViewer::SPropertyViewer::SLATE_ARGUMENT_DEFAULT(bool,bShowSearchBox)
```

[Одноимённые определения макроса](macros.md#macro-1804)

Комментарий исходника

```
Show a search box.
```

<a id="sym-1162940"></a>

## UE::PropertyViewer::SPropertyViewer::SLATE_ARGUMENT_DEFAULT

Source/Runtime/AdvancedWidgets/Public/Widgets/PropertyViewer/SPropertyViewer.h, строка 91 · prototype

```
UE::PropertyViewer::SPropertyViewer::SLATE_ARGUMENT_DEFAULT(bool,bFocusSearchBox)
```

[Одноимённые определения макроса](macros.md#macro-1804)

Комментарий исходника

```
Focus the search box when the widget is first displayed.
```

<a id="sym-1162941"></a>

## UE::PropertyViewer::SPropertyViewer::SLATE_ARGUMENT_DEFAULT

Source/Runtime/AdvancedWidgets/Public/Widgets/PropertyViewer/SPropertyViewer.h, строка 93 · prototype

```
UE::PropertyViewer::SPropertyViewer::SLATE_ARGUMENT_DEFAULT(ESelectionMode::Type,SelectionMode)
```

[Одноимённые определения макроса](macros.md#macro-1804)

Комментарий исходника

```
Is selection enabled.
```

<a id="sym-1162942"></a>

## UE::PropertyViewer::SPropertyViewer::SLATE_ARGUMENT_DEFAULT

Source/Runtime/AdvancedWidgets/Public/Widgets/PropertyViewer/SPropertyViewer.h, строка 95 · prototype

```
UE::PropertyViewer::SPropertyViewer::SLATE_ARGUMENT_DEFAULT(IFieldIterator *,FieldIterator)
```

[Одноимённые определения макроса](macros.md#macro-1804)

Комментарий исходника

```
Which properties/functions to show. FFieldIterator_BlueprintVisible is the default.
```

<a id="sym-1162943"></a>

## UE::PropertyViewer::SPropertyViewer::SLATE_ARGUMENT_DEFAULT

Source/Runtime/AdvancedWidgets/Public/Widgets/PropertyViewer/SPropertyViewer.h, строка 97 · prototype

```
UE::PropertyViewer::SPropertyViewer::SLATE_ARGUMENT_DEFAULT(IFieldExpander *,FieldExpander)
```

[Одноимённые определения макроса](macros.md#macro-1804)

Комментарий исходника

```
Which properties/functions that allow expansion. FFieldIterator_NoExpand is the default.
```

<a id="sym-1162944"></a>

## UE::PropertyViewer::SPropertyViewer::SLATE_ARGUMENT_DEFAULT

Source/Runtime/AdvancedWidgets/Public/Widgets/PropertyViewer/SPropertyViewer.h, строка 99 · prototype

```
UE::PropertyViewer::SPropertyViewer::SLATE_ARGUMENT_DEFAULT(INotifyHook *,NotifyHook)
```

[Одноимённые определения макроса](macros.md#macro-1804)

Комментарий исходника

```
Callback when a property is modified.
```

<a id="sym-1162945"></a>

## UE::PropertyViewer::SPropertyViewer::SLATE_ARGUMENT

Source/Runtime/AdvancedWidgets/Public/Widgets/PropertyViewer/SPropertyViewer.h, строка 101 · prototype

```
UE::PropertyViewer::SPropertyViewer::SLATE_ARGUMENT(TOptional<const FFieldColorSettings>,OverrideIconColorSettings)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
Override the color settings of the icons.
```

<a id="sym-1162946"></a>

## UE::PropertyViewer::SPropertyViewer::SLATE_NAMED_SLOT

Source/Runtime/AdvancedWidgets/Public/Widgets/PropertyViewer/SPropertyViewer.h, строка 103 · prototype

```
UE::PropertyViewer::SPropertyViewer::SLATE_NAMED_SLOT(FArguments,SearchBoxPreSlot)
```

[Одноимённые определения макроса](macros.md#macro-1812)

Комментарий исходника

```
Slot for additional widget to go before the search box.
```

<a id="sym-1162947"></a>

## UE::PropertyViewer::SPropertyViewer::SLATE_EVENT

Source/Runtime/AdvancedWidgets/Public/Widgets/PropertyViewer/SPropertyViewer.h, строка 117 · prototype

```
UE::PropertyViewer::SPropertyViewer::SLATE_EVENT(FOnGenerateContainer,OnGenerateContainer)
```

[Одноимённые определения макроса](macros.md#macro-1810)

Комментарий исходника

```
Delegate to invoke when we generate the entry for an added container.
```

<a id="sym-1162948"></a>

## UE::PropertyViewer::SPropertyViewer::SLATE_END_ARGS

Source/Runtime/AdvancedWidgets/Public/Widgets/PropertyViewer/SPropertyViewer.h, строка 120 · prototype

```
UE::PropertyViewer::SPropertyViewer::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1162949"></a>

## UE::PropertyViewer::SPropertyViewer::Construct

Source/Runtime/AdvancedWidgets/Public/Widgets/PropertyViewer/SPropertyViewer.h, строка 123 · prototype

```
void UE::PropertyViewer::SPropertyViewer::Construct(const FArguments & InArgs,const UScriptStruct * Struct)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162560)

<a id="sym-1162950"></a>

## UE::PropertyViewer::SPropertyViewer::Construct

Source/Runtime/AdvancedWidgets/Public/Widgets/PropertyViewer/SPropertyViewer.h, строка 124 · prototype

```
void UE::PropertyViewer::SPropertyViewer::Construct(const FArguments & InArgs,const UScriptStruct * Struct,void * Data)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162561)

<a id="sym-1162951"></a>

## UE::PropertyViewer::SPropertyViewer::Construct

Source/Runtime/AdvancedWidgets/Public/Widgets/PropertyViewer/SPropertyViewer.h, строка 125 · prototype

```
void UE::PropertyViewer::SPropertyViewer::Construct(const FArguments & InArgs,const UClass * Class)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162562)

<a id="sym-1162952"></a>

## UE::PropertyViewer::SPropertyViewer::Construct

Source/Runtime/AdvancedWidgets/Public/Widgets/PropertyViewer/SPropertyViewer.h, строка 126 · prototype

```
void UE::PropertyViewer::SPropertyViewer::Construct(const FArguments & InArgs,UObject * ObjectInstance)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162563)

<a id="sym-1162953"></a>

## UE::PropertyViewer::SPropertyViewer::Construct

Source/Runtime/AdvancedWidgets/Public/Widgets/PropertyViewer/SPropertyViewer.h, строка 127 · prototype

```
void UE::PropertyViewer::SPropertyViewer::Construct(const FArguments & InArgs,const UFunction * Function)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162564)

<a id="sym-1162954"></a>

## UE::PropertyViewer::SPropertyViewer::Tick

Source/Runtime/AdvancedWidgets/Public/Widgets/PropertyViewer/SPropertyViewer.h, строка 129 · prototype

```
void UE::PropertyViewer::SPropertyViewer::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162565)

<a id="sym-1162955"></a>

## UE::PropertyViewer::SPropertyViewer::AddContainer

Source/Runtime/AdvancedWidgets/Public/Widgets/PropertyViewer/SPropertyViewer.h, строка 132 · prototype

```
FHandle UE::PropertyViewer::SPropertyViewer::AddContainer(const UScriptStruct * Struct,TOptional<FText> DisplayName=TOptional<FText> ())
```

[Разбор связанной реализации](symbols-1163.md#sym-1162566)

<a id="sym-1162956"></a>

## UE::PropertyViewer::SPropertyViewer::AddContainer

Source/Runtime/AdvancedWidgets/Public/Widgets/PropertyViewer/SPropertyViewer.h, строка 133 · prototype

```
FHandle UE::PropertyViewer::SPropertyViewer::AddContainer(const UClass * Class,TOptional<FText> DisplayName=TOptional<FText> ())
```

[Разбор связанной реализации](symbols-1163.md#sym-1162567)

<a id="sym-1162957"></a>

## UE::PropertyViewer::SPropertyViewer::AddContainer

Source/Runtime/AdvancedWidgets/Public/Widgets/PropertyViewer/SPropertyViewer.h, строка 134 · prototype

```
FHandle UE::PropertyViewer::SPropertyViewer::AddContainer(const UFunction * Function,TOptional<FText> DisplayName=TOptional<FText> ())
```

[Разбор связанной реализации](symbols-1163.md#sym-1162568)

<a id="sym-1162958"></a>

## UE::PropertyViewer::SPropertyViewer::AddInstance

Source/Runtime/AdvancedWidgets/Public/Widgets/PropertyViewer/SPropertyViewer.h, строка 135 · prototype

```
FHandle UE::PropertyViewer::SPropertyViewer::AddInstance(const UScriptStruct * Struct,void * Data,TOptional<FText> DisplayName=TOptional<FText> ())
```

[Разбор связанной реализации](symbols-1163.md#sym-1162569)

<a id="sym-1162959"></a>

## UE::PropertyViewer::SPropertyViewer::AddInstance

Source/Runtime/AdvancedWidgets/Public/Widgets/PropertyViewer/SPropertyViewer.h, строка 136 · prototype

```
FHandle UE::PropertyViewer::SPropertyViewer::AddInstance(UObject * ObjectInstance,TOptional<FText> DisplayName=TOptional<FText> ())
```

[Разбор связанной реализации](symbols-1163.md#sym-1162570)

<a id="sym-1162960"></a>

## UE::PropertyViewer::SPropertyViewer::Remove

Source/Runtime/AdvancedWidgets/Public/Widgets/PropertyViewer/SPropertyViewer.h, строка 138 · prototype

```
void UE::PropertyViewer::SPropertyViewer::Remove(FHandle Identifier)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162571)

<a id="sym-1162961"></a>

## UE::PropertyViewer::SPropertyViewer::RemoveAll

Source/Runtime/AdvancedWidgets/Public/Widgets/PropertyViewer/SPropertyViewer.h, строка 139 · prototype

```
void UE::PropertyViewer::SPropertyViewer::RemoveAll()
```

[Разбор связанной реализации](symbols-1163.md#sym-1162572)

<a id="sym-1162962"></a>

## UE::PropertyViewer::SPropertyViewer::GetSelectedItems

Source/Runtime/AdvancedWidgets/Public/Widgets/PropertyViewer/SPropertyViewer.h, строка 141 · prototype

```
TArray<FSelectedItem> UE::PropertyViewer::SPropertyViewer::GetSelectedItems() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1162963"></a>

## UE::PropertyViewer::SPropertyViewer::SetRawFilterText

Source/Runtime/AdvancedWidgets/Public/Widgets/PropertyViewer/SPropertyViewer.h, строка 143 · prototype

```
void UE::PropertyViewer::SPropertyViewer::SetRawFilterText(const FText & InFilterText)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162574)

<a id="sym-1162964"></a>

## UE::PropertyViewer::SPropertyViewer::SetSelection

Source/Runtime/AdvancedWidgets/Public/Widgets/PropertyViewer/SPropertyViewer.h, строка 144 · prototype

```
void UE::PropertyViewer::SPropertyViewer::SetSelection(FHandle Container,TArrayView<const FFieldVariant> FieldPath)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162575)

<a id="sym-1162965"></a>

## UE::PropertyViewer::SPropertyViewer::ConstructInternal

Source/Runtime/AdvancedWidgets/Public/Widgets/PropertyViewer/SPropertyViewer.h, строка 147 · prototype

```
void UE::PropertyViewer::SPropertyViewer::ConstructInternal(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162558)

<a id="sym-1162966"></a>

## UE::PropertyViewer::SPropertyViewer::MakeContainerIdentifier

Source/Runtime/AdvancedWidgets/Public/Widgets/PropertyViewer/SPropertyViewer.h, строка 148 · prototype

```
FHandle UE::PropertyViewer::SPropertyViewer::MakeContainerIdentifier()
```

[Разбор связанной реализации](symbols-1163.md#sym-1162576)

<a id="sym-1162967"></a>

## UE::PropertyViewer::SStringPropertyValue::CreateInstance

Source/Runtime/AdvancedWidgets/Public/Widgets/PropertyViewer/SStringPropertyValue.h, строка 19 · prototype

```
TSharedPtr<SWidget> UE::PropertyViewer::SStringPropertyValue::CreateInstance(const FPropertyValueFactory::FGenerateArgs Args)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162689)

<a id="sym-1162968"></a>

## UE::PropertyViewer::SStringPropertyValue::SLATE_BEGIN_ARGS

Source/Runtime/AdvancedWidgets/Public/Widgets/PropertyViewer/SStringPropertyValue.h, строка 22 · function

```
UE::PropertyViewer::SStringPropertyValue::SLATE_BEGIN_ARGS(SStringPropertyValue)
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-1162969"></a>

## UE::PropertyViewer::SStringPropertyValue::SLATE_ARGUMENT

Source/Runtime/AdvancedWidgets/Public/Widgets/PropertyViewer/SStringPropertyValue.h, строка 23 · prototype

```
UE::PropertyViewer::SStringPropertyValue::SLATE_ARGUMENT(FPropertyPath,Path)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1162970"></a>

## UE::PropertyViewer::SStringPropertyValue::SLATE_ARGUMENT

Source/Runtime/AdvancedWidgets/Public/Widgets/PropertyViewer/SStringPropertyValue.h, строка 24 · prototype

```
UE::PropertyViewer::SStringPropertyValue::SLATE_ARGUMENT(INotifyHook *,NotifyHook)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-1162971"></a>

## UE::PropertyViewer::SStringPropertyValue::SLATE_END_ARGS

Source/Runtime/AdvancedWidgets/Public/Widgets/PropertyViewer/SStringPropertyValue.h, строка 25 · prototype

```
UE::PropertyViewer::SStringPropertyValue::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-1162972"></a>

## UE::PropertyViewer::SStringPropertyValue::GetText

Source/Runtime/AdvancedWidgets/Public/Widgets/PropertyViewer/SStringPropertyValue.h, строка 30 · prototype

```
FText UE::PropertyViewer::SStringPropertyValue::GetText() const
```

[Разбор связанной реализации](symbols-1163.md#sym-1162691)

<a id="sym-1162973"></a>

## UE::PropertyViewer::SStringPropertyValue::OnTextCommitted

Source/Runtime/AdvancedWidgets/Public/Widgets/PropertyViewer/SStringPropertyValue.h, строка 31 · prototype

```
void UE::PropertyViewer::SStringPropertyValue::OnTextCommitted(const FText & InText,ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162692)

<a id="sym-1162974"></a>

## SRadialSlider::SLATE_BEGIN_ARGS

Source/Runtime/AdvancedWidgets/Public/Widgets/SRadialSlider.h, строка 30 · function

```
SRadialSlider::SLATE_BEGIN_ARGS(SRadialSlider)
```

AST · строки 30–56

```
31 Инициализирует — : _MouseUsesStep(false) , _RequiresControllerLock(true) , _Locked(false) , _SliderBarColor(FLinearColor::Gray) , _SliderProgressColor(FLinearColor::White) , _SliderHandleColor(FLinearColor::White) , _CenterBackgroundColor(FLinearColor::Transparent) , _CenterBackgroundBrush(FSlateRoundedBoxBrush(FStyleColors::Transparent, FVector2D(90.0f, 90.0f))) // todo: add to a custom radial slider style , _Style(&FCoreStyle::Get().GetWidgetStyle<FSliderStyle>("Slider")) , _StepSize(0.01f) , _Value(1.f) , _bUseCustomDefaultValue(false) , _CustomDefaultValue(0.0f) , _SliderHandleStartAngle(60.0f) , _SliderHandleEndAngle(300.0f) , _AngularOffset(0.0f) , _HandStartEndRatio(FVector2D(0.0f, 1.0f)) , _IsFocusable(true) , _UseVerticalDrag(false) , _ShowSliderHandle(true) , _ShowSliderHand(false) , _OnMouseCaptureBegin() , _OnMouseCaptureEnd() , _OnValueChanged()
55 Пустое тело функции.
```

<a id="sym-1162975"></a>

## SRadialSlider::SLATE_ARGUMENT

Source/Runtime/AdvancedWidgets/Public/Widgets/SRadialSlider.h, строка 59 · prototype

```
SRadialSlider::SLATE_ARGUMENT(bool,MouseUsesStep)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
Sets new value if mouse position is greater/less than half the step size.
```

<a id="sym-1162976"></a>

## SRadialSlider::~SRadialSlider

Source/Runtime/AdvancedWidgets/Public/Widgets/SRadialSlider.h, строка 148 · prototype

```
SRadialSlider::~SRadialSlider()
```

[Разбор связанной реализации](symbols-1163.md#sym-1162336)

<a id="sym-1162977"></a>

## SRadialSlider::Construct

Source/Runtime/AdvancedWidgets/Public/Widgets/SRadialSlider.h, строка 155 · prototype

```
void SRadialSlider::Construct(const SRadialSlider::FArguments & InDeclaration)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162337)

Комментарий исходника

```
Construct the widget.

@param InDeclaration A declaration from which to construct the widget.
```

<a id="sym-1162978"></a>

## SRadialSlider::GetSliderRange

Source/Runtime/AdvancedWidgets/Public/Widgets/SRadialSlider.h, строка 158 · function

```
FRuntimeFloatCurve SRadialSlider::GetSliderRange() const
```

AST · строки 158–158

```
158 Возвращает SliderRange
```

<a id="sym-1162979"></a>

## SRadialSlider::GetMinValue

Source/Runtime/AdvancedWidgets/Public/Widgets/SRadialSlider.h, строка 161 · prototype

```
float SRadialSlider::GetMinValue() const
```

[Разбор связанной реализации](symbols-1163.md#sym-1162361)

Комментарий исходника

```
Get the minumum value in Slider Range
```

<a id="sym-1162980"></a>

## SRadialSlider::GetMaxValue

Source/Runtime/AdvancedWidgets/Public/Widgets/SRadialSlider.h, строка 164 · prototype

```
float SRadialSlider::GetMaxValue() const
```

[Разбор связанной реализации](symbols-1163.md#sym-1162362)

Комментарий исходника

```
Get the maximum value in Slider Range
```

<a id="sym-1162981"></a>

## SRadialSlider::GetSliderHandleStartAngle

Source/Runtime/AdvancedWidgets/Public/Widgets/SRadialSlider.h, строка 167 · function

```
float SRadialSlider::GetSliderHandleStartAngle() const
```

AST · строки 167–167

```
167 Возвращает SliderHandleStartAngle
```

<a id="sym-1162982"></a>

## SRadialSlider::GetSliderHandleEndAngle

Source/Runtime/AdvancedWidgets/Public/Widgets/SRadialSlider.h, строка 170 · function

```
float SRadialSlider::GetSliderHandleEndAngle() const
```

AST · строки 170–170

```
170 Возвращает SliderHandleEndAngle
```

<a id="sym-1162983"></a>

## SRadialSlider::GetAngularOffset

Source/Runtime/AdvancedWidgets/Public/Widgets/SRadialSlider.h, строка 173 · function

```
float SRadialSlider::GetAngularOffset() const
```

AST · строки 173–173

```
173 Возвращает AngularOffset
```

<a id="sym-1162984"></a>

## SRadialSlider::GetValueTags

Source/Runtime/AdvancedWidgets/Public/Widgets/SRadialSlider.h, строка 176 · function

```
TArray<float> SRadialSlider::GetValueTags() const
```

AST · строки 176–176

```
176 Возвращает ValueTags
```

<a id="sym-1162985"></a>

## SRadialSlider::GetValue

Source/Runtime/AdvancedWidgets/Public/Widgets/SRadialSlider.h, строка 179 · prototype

```
float SRadialSlider::GetValue() const
```

[Разбор связанной реализации](symbols-1163.md#sym-1162363)

Комментарий исходника

```
Get the Value attribute
```

<a id="sym-1162986"></a>

## SRadialSlider::GetUseCustomDefaultValue

Source/Runtime/AdvancedWidgets/Public/Widgets/SRadialSlider.h, строка 182 · prototype

```
bool SRadialSlider::GetUseCustomDefaultValue() const
```

[Разбор связанной реализации](symbols-1163.md#sym-1162364)

Комментарий исходника

```
Get the bUseCustomDefaultValue attribute
```

<a id="sym-1162987"></a>

## SRadialSlider::GetCustomDefaultValue

Source/Runtime/AdvancedWidgets/Public/Widgets/SRadialSlider.h, строка 185 · prototype

```
float SRadialSlider::GetCustomDefaultValue() const
```

[Разбор связанной реализации](symbols-1163.md#sym-1162365)

Комментарий исходника

```
Get ths CustomDefaultValue attribute
```

<a id="sym-1162988"></a>

## SRadialSlider::GetNormalizedValue

Source/Runtime/AdvancedWidgets/Public/Widgets/SRadialSlider.h, строка 188 · prototype

```
float SRadialSlider::GetNormalizedValue(float RawValue) const
```

[Разбор связанной реализации](symbols-1163.md#sym-1162366)

Комментарий исходника

```
Get the Value attribute scaled from 0 to 1
```

<a id="sym-1162989"></a>

## SRadialSlider::GetNormalizedSliderHandlePosition

Source/Runtime/AdvancedWidgets/Public/Widgets/SRadialSlider.h, строка 191 · prototype

```
float SRadialSlider::GetNormalizedSliderHandlePosition() const
```

[Разбор связанной реализации](symbols-1163.md#sym-1162367)

Комментарий исходника

```
Get the Slider's Handle position scaled from 0 to 1
```

<a id="sym-1162990"></a>

## SRadialSlider::SetValue

Source/Runtime/AdvancedWidgets/Public/Widgets/SRadialSlider.h, строка 194 · prototype

```
void SRadialSlider::SetValue(const TAttribute<float> & InValueAttribute)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162368)

Комментарий исходника

```
Set the Value attribute
```

<a id="sym-1162991"></a>

## SRadialSlider::SetUseCustomDefaultValue

Source/Runtime/AdvancedWidgets/Public/Widgets/SRadialSlider.h, строка 197 · prototype

```
void SRadialSlider::SetUseCustomDefaultValue(const TAttribute<bool> & InValueAttribute)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162369)

Комментарий исходника

```
Set the bUseCustomDefaultValue attribute
```

<a id="sym-1162992"></a>

## SRadialSlider::SetCustomDefaultValue

Source/Runtime/AdvancedWidgets/Public/Widgets/SRadialSlider.h, строка 200 · prototype

```
void SRadialSlider::SetCustomDefaultValue(const TAttribute<float> & InValueAttribute)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162370)

Комментарий исходника

```
Set the CustomDefaultValue attribute
```

<a id="sym-1162993"></a>

## SRadialSlider::SetSliderRange

Source/Runtime/AdvancedWidgets/Public/Widgets/SRadialSlider.h, строка 203 · function

```
void SRadialSlider::SetSliderRange(const FRuntimeFloatCurve & InSliderRange)
```

Выполняет присваивание SliderRange из InSliderRange. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 203–203

```
203 Записывает в SliderRange значение InSliderRange
```

<a id="sym-1162994"></a>

## SRadialSlider::SetSliderHandleStartAngleAndSliderHandleEndAngle

Source/Runtime/AdvancedWidgets/Public/Widgets/SRadialSlider.h, строка 206 · prototype

```
void SRadialSlider::SetSliderHandleStartAngleAndSliderHandleEndAngle(float InSliderHandleStartAngle,float InSliderHandleEndAngle)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162371)

Комментарий исходника

```
Set the SliderHandleStartAngle and SliderHandleEndAngle attributes. If the new SliderHandleStartAngle is more than the new SliderHandleEndAngle, SliderHandleEndAngle will be changed to equal SliderHandleStartAngle.
```

<a id="sym-1162995"></a>

## SRadialSlider::SetAngularOffset

Source/Runtime/AdvancedWidgets/Public/Widgets/SRadialSlider.h, строка 209 · function

```
void SRadialSlider::SetAngularOffset(float InAngularOffset)
```

Выполняет присваивание AngularOffset из InAngularOffset. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 209–209

```
209 Записывает в AngularOffset значение InAngularOffset
```

<a id="sym-1162996"></a>

## SRadialSlider::SetHandStartEndRatio

Source/Runtime/AdvancedWidgets/Public/Widgets/SRadialSlider.h, строка 212 · prototype

```
void SRadialSlider::SetHandStartEndRatio(FVector2D InHandStartEndRatio)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162372)

Комментарий исходника

```
Set the HandStartEndRatio. Clamped to 0.0 to 1.0, and if the start ratio is more than the end ratio, end ratio will be set to the start ratio.
```

<a id="sym-1162997"></a>

## SRadialSlider::SetValueTags

Source/Runtime/AdvancedWidgets/Public/Widgets/SRadialSlider.h, строка 215 · function

```
void SRadialSlider::SetValueTags(const TArray<float> & InValueTags)
```

Выполняет присваивание ValueTags из InValueTags. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 215–215

```
215 Записывает в ValueTags значение InValueTags
```

<a id="sym-1162998"></a>

## SRadialSlider::SetLocked

Source/Runtime/AdvancedWidgets/Public/Widgets/SRadialSlider.h, строка 218 · prototype

```
void SRadialSlider::SetLocked(const TAttribute<bool> & InLocked)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162373)

Комментарий исходника

```
Set the Locked attribute
```

<a id="sym-1162999"></a>

## SRadialSlider::SetSliderBarColor

Source/Runtime/AdvancedWidgets/Public/Widgets/SRadialSlider.h, строка 221 · prototype

```
void SRadialSlider::SetSliderBarColor(FSlateColor InSliderBarColor)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162374)

Комментарий исходника

```
Set the SliderBarColor attribute
```

<a id="sym-1163000"></a>

## SRadialSlider::SetSliderProgressColor

Source/Runtime/AdvancedWidgets/Public/Widgets/SRadialSlider.h, строка 224 · prototype

```
void SRadialSlider::SetSliderProgressColor(FSlateColor InSliderProgressColor)
```

[Разбор связанной реализации](symbols-1163.md#sym-1162375)

Комментарий исходника

```
Set the SliderProgressColor attribute
```

