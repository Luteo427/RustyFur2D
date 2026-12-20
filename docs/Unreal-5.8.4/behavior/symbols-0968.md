# Записи 967001–968000

[По модулям](README.md) · [Предыдущий том](symbols-0967.md) · [Следующий том](symbols-0969.md)

<a id="sym-967001"></a>

## FSlateTextureAtlasD3D::~FSlateTextureAtlasD3D

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DTextures.cpp, строка 281 · function

```
FSlateTextureAtlasD3D::~FSlateTextureAtlasD3D()
```

AST · строки 281–287

```
283 Если ( AtlasTexture )
285   Операция — delete AtlasTexture
```

<a id="sym-967002"></a>

## FSlateTextureAtlasD3D::InitAtlasTexture

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DTextures.cpp, строка 289 · function

```
void FSlateTextureAtlasD3D::InitAtlasTexture()
```

AST · строки 289–296

```
291 Вызывает check(!AtlasTexture)
293 Записывает в AtlasTexture значение new FSlateD3DTexture(AtlasWidth, AtlasHeight)
295 Вызывает AtlasTexture->Init( DXGI_FORMAT_B8G8R8A8_UNORM_SRGB, nullptr, true )
```

<a id="sym-967003"></a>

## FSlateTextureAtlasD3D::ConditionalUpdateTexture

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DTextures.cpp, строка 298 · function

```
void FSlateTextureAtlasD3D::ConditionalUpdateTexture()
```

AST · строки 298–305

```
300 Если (bNeedsUpdate)
302   Вызывает AtlasTexture->UpdateTexture(AtlasData)
303   Записывает в bNeedsUpdate значение false
```

<a id="sym-967004"></a>

## FSlateFontAtlasD3D::FSlateFontAtlasD3D

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DTextures.cpp, строка 307 · function

```
FSlateFontAtlasD3D::FSlateFontAtlasD3D(uint32 Width,uint32 Height,ESlateFontAtlasContentType InContentType)
```

AST · строки 307–331

```
308 Инициализирует — : FSlateFontAtlas(Width, Height, InContentType, NoPadding)
310 Записывает в FontTexture значение new FSlateD3DTexture(Width, Height)
311 Объявляет — DXGI_FORMAT Format = DXGI_FORMAT_UNKNOWN;
312 Выбор ветви — switch (InContentType)
314   Ветка ESlateFontAtlasContentType::Alpha
315     Записывает в Format значение DXGI_FORMAT_A8_UNORM
316     Выходит из ближайшего цикла или switch — break;
317   Ветка ESlateFontAtlasContentType::Color
318     Записывает в Format значение DXGI_FORMAT_B8G8R8A8_UNORM_SRGB
319     Выходит из ближайшего цикла или switch — break;
320   Ветка ESlateFontAtlasContentType::Msdf
321     Записывает в Format значение DXGI_FORMAT_B8G8R8A8_UNORM
322     Выходит из ближайшего цикла или switch — break;
323   Ветка default
324     Вызывает checkNoEntry()
326     Записывает в Format значение DXGI_FORMAT_B8G8R8A8_UNORM_SRGB
327     Выходит из ближайшего цикла или switch — break;
329 Вызывает check(Format != DXGI_FORMAT_UNKNOWN)
330 Вызывает FontTexture->Init(Format, NULL, true, false)
```

<a id="sym-967005"></a>

## FSlateFontAtlasD3D::~FSlateFontAtlasD3D

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DTextures.cpp, строка 333 · function

```
FSlateFontAtlasD3D::~FSlateFontAtlasD3D()
```

AST · строки 333–336

```
335 Операция — delete FontTexture
```

<a id="sym-967006"></a>

## FSlateFontAtlasD3D::ConditionalUpdateTexture

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DTextures.cpp, строка 338 · function

```
void FSlateFontAtlasD3D::ConditionalUpdateTexture()
```

AST · строки 338–345

```
340 Если ( bNeedsUpdate )
342   Вызывает FontTexture->UpdateTexture(AtlasData)
343   Записывает в bNeedsUpdate значение false
```

<a id="sym-967007"></a>

## FSlateD3DTexture::FSlateD3DTexture

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DTextures.h, строка 18 · function

```
FSlateD3DTexture::FSlateD3DTexture(uint32 InSizeX,uint32 InSizeY)
```

AST · строки 18–24

```
19 Инициализирует — : TSlateTexture() , SizeX(InSizeX) , SizeY(InSizeY)
22 Пустое тело функции.
```

<a id="sym-967008"></a>

## FSlateD3DTexture::FSlateD3DTexture

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DTextures.h, строка 26 · function

```
FSlateD3DTexture::FSlateD3DTexture()
```

AST · строки 26–32

```
27 Инициализирует — : TSlateTexture() , SizeX(0) , SizeY(0)
30 Пустое тело функции.
```

<a id="sym-967009"></a>

## FSlateD3DTexture::~FSlateD3DTexture

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DTextures.h, строка 35 · function

```
FSlateD3DTexture::~FSlateD3DTexture()
```

AST · строки 35–38

```
36 Пустое тело функции.
```

<a id="sym-967010"></a>

## FSlateD3DTexture::Init

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DTextures.h, строка 40 · prototype

```
void FSlateD3DTexture::Init(DXGI_FORMAT InFormat,D3D11_SUBRESOURCE_DATA * InitalData=NULL,bool bUpdatable=false,bool bUseStagingTexture=false)
```

[Разбор связанной реализации](symbols-0967.md#sym-966992)

<a id="sym-967011"></a>

## FSlateD3DTexture::Init

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DTextures.h, строка 41 · prototype

```
void FSlateD3DTexture::Init(void * ShareHandle)
```

[Разбор связанной реализации](symbols-0967.md#sym-966998)

<a id="sym-967012"></a>

## FSlateD3DTexture::Cleanup

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DTextures.h, строка 43 · function

```
void FSlateD3DTexture::Cleanup()
```

AST · строки 43–43

```
43 Операция — delete this
```

<a id="sym-967013"></a>

## FSlateD3DTexture::GetWidth

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DTextures.h, строка 45 · function

```
uint32 FSlateD3DTexture::GetWidth() const
```

AST · строки 45–45

```
45 Возвращает SizeX
```

<a id="sym-967014"></a>

## FSlateD3DTexture::GetHeight

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DTextures.h, строка 46 · function

```
uint32 FSlateD3DTexture::GetHeight() const
```

AST · строки 46–46

```
46 Возвращает SizeY
```

<a id="sym-967015"></a>

## FSlateD3DTexture::GetTextureResource

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DTextures.h, строка 48 · function

```
TRefCountPtr<ID3D11Texture2D> FSlateD3DTexture::GetTextureResource() const
```

AST · строки 48–48

```
48 Возвращает D3DTexture
```

<a id="sym-967016"></a>

## FSlateD3DTexture::GetSlateResource

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DTextures.h, строка 51 · function

```
FSlateShaderResource * FSlateD3DTexture::GetSlateResource()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 51–51

```
51 Возвращает this
```

<a id="sym-967017"></a>

## FSlateD3DTexture::ResizeTexture

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DTextures.h, строка 52 · prototype

```
void FSlateD3DTexture::ResizeTexture(uint32 Width,uint32 Height)
```

[Разбор связанной реализации](symbols-0967.md#sym-966993)

<a id="sym-967018"></a>

## FSlateD3DTexture::UpdateTexture

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DTextures.h, строка 53 · prototype

```
void FSlateD3DTexture::UpdateTexture(const TArray<uint8> & Bytes)
```

[Разбор связанной реализации](symbols-0967.md#sym-966995)

<a id="sym-967019"></a>

## FSlateD3DTexture::UpdateTextureThreadSafe

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DTextures.h, строка 54 · function

```
void FSlateD3DTexture::UpdateTextureThreadSafe(const TArray<uint8> & Bytes)
```

Передаёт управление UpdateTexture с аргументами Bytes. Сам вызов записан как отдельная инструкция.

AST · строки 54–54

```
54 Вызывает UpdateTexture(Bytes)
```

<a id="sym-967020"></a>

## FSlateD3DTexture::UpdateTextureThreadSafeRaw

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DTextures.h, строка 55 · prototype

```
void FSlateD3DTexture::UpdateTextureThreadSafeRaw(uint32 Width,uint32 Height,const void * Buffer,const FIntRect & Dirty=FIntRect ())
```

[Разбор связанной реализации](symbols-0967.md#sym-966996)

<a id="sym-967021"></a>

## FSlateD3DTexture::UpdateTextureThreadSafeWithTextureData

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DTextures.h, строка 56 · prototype

```
void FSlateD3DTexture::UpdateTextureThreadSafeWithTextureData(FSlateTextureData * TextureData)
```

[Разбор связанной реализации](symbols-0967.md#sym-966997)

<a id="sym-967022"></a>

## FSlateD3DTexture::UpdateTextureThreadSafeWithKeyedTextureHandle

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DTextures.h, строка 57 · prototype

```
void FSlateD3DTexture::UpdateTextureThreadSafeWithKeyedTextureHandle(void * TextureHandle,int KeyLockVal,int KeyUnlockVal,const FIntRect & Dirty=FIntRect ())
```

[Разбор связанной реализации](symbols-0967.md#sym-966999)

<a id="sym-967023"></a>

## FSlateD3DTexture::UpdateTextureRaw

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DTextures.h, строка 60 · prototype

```
void FSlateD3DTexture::UpdateTextureRaw(const void * Buffer,const FIntRect & Dirty)
```

[Разбор связанной реализации](symbols-0967.md#sym-966994)

Комментарий исходника

```
Helper method used by the different UpdateTexture* methods
```

<a id="sym-967024"></a>

## FSlateTextureAtlasD3D::FSlateTextureAtlasD3D

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DTextures.h, строка 75 · prototype

```
FSlateTextureAtlasD3D::FSlateTextureAtlasD3D(uint32 Width,uint32 Height,uint32 StrideBytes,ESlateTextureAtlasPaddingStyle PaddingStyle)
```

[Разбор связанной реализации](symbols-0967.md#sym-967000)

<a id="sym-967025"></a>

## FSlateTextureAtlasD3D::~FSlateTextureAtlasD3D

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DTextures.h, строка 76 · prototype

```
FSlateTextureAtlasD3D::~FSlateTextureAtlasD3D()
```

[Разбор связанной реализации](symbols-0968.md#sym-967001)

<a id="sym-967026"></a>

## FSlateTextureAtlasD3D::ConditionalUpdateTexture

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DTextures.h, строка 79 · prototype

```
void FSlateTextureAtlasD3D::ConditionalUpdateTexture()
```

[Разбор связанной реализации](symbols-0968.md#sym-967003)

<a id="sym-967027"></a>

## FSlateTextureAtlasD3D::ReleaseResources

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DTextures.h, строка 80 · function

```
void FSlateTextureAtlasD3D::ReleaseResources()
```

AST · строки 80–80

```
80 Пустое тело функции.
```

<a id="sym-967028"></a>

## FSlateTextureAtlasD3D::GetAtlasTexture

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DTextures.h, строка 82 · function

```
FSlateD3DTexture * FSlateTextureAtlasD3D::GetAtlasTexture() const
```

AST · строки 82–82

```
82 Возвращает AtlasTexture
```

<a id="sym-967029"></a>

## FSlateTextureAtlasD3D::InitAtlasTexture

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DTextures.h, строка 84 · prototype

```
void FSlateTextureAtlasD3D::InitAtlasTexture()
```

[Разбор связанной реализации](symbols-0968.md#sym-967002)

<a id="sym-967030"></a>

## FSlateFontAtlasD3D::FSlateFontAtlasD3D

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DTextures.h, строка 95 · prototype

```
FSlateFontAtlasD3D::FSlateFontAtlasD3D(uint32 Width,uint32 Height,ESlateFontAtlasContentType InContentType)
```

[Разбор связанной реализации](symbols-0968.md#sym-967004)

<a id="sym-967031"></a>

## FSlateFontAtlasD3D::~FSlateFontAtlasD3D

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DTextures.h, строка 96 · prototype

```
FSlateFontAtlasD3D::~FSlateFontAtlasD3D()
```

[Разбор связанной реализации](symbols-0968.md#sym-967005)

<a id="sym-967032"></a>

## FSlateFontAtlasD3D::ConditionalUpdateTexture

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DTextures.h, строка 99 · prototype

```
void FSlateFontAtlasD3D::ConditionalUpdateTexture()
```

[Разбор связанной реализации](symbols-0968.md#sym-967006)

Комментарий исходника

```
FSlateFontAtlas interface
```

<a id="sym-967033"></a>

## FSlateFontAtlasD3D::GetSlateTexture

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DTextures.h, строка 100 · function

```
class:FSlateShaderResource * FSlateFontAtlasD3D::GetSlateTexture() const
```

AST · строки 100–100

```
100 Возвращает FontTexture
```

<a id="sym-967034"></a>

## FSlateFontAtlasD3D::GetEngineTexture

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DTextures.h, строка 101 · function

```
class:FTextureResource * FSlateFontAtlasD3D::GetEngineTexture()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 101–101

```
101 Возвращает nullptr
```

<a id="sym-967035"></a>

## FSlateFontAtlasD3D::ReleaseResources

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DTextures.h, строка 102 · function

```
void FSlateFontAtlasD3D::ReleaseResources()
```

AST · строки 102–102

```
102 Пустое тело функции.
```

<a id="sym-967036"></a>

## FSlateD3DVertexBuffer::FSlateD3DVertexBuffer

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DVertexBuffer.cpp, строка 7 · function

```
FSlateD3DVertexBuffer::FSlateD3DVertexBuffer()
```

AST · строки 7–11

```
8 Инициализирует — : BufferSize(0), Stride(0)
9 Пустое тело функции.
```

<a id="sym-967037"></a>

## FSlateD3DVertexBuffer::~FSlateD3DVertexBuffer

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DVertexBuffer.cpp, строка 13 · function

```
FSlateD3DVertexBuffer::~FSlateD3DVertexBuffer()
```

AST · строки 13–16

```
14 Пустое тело функции.
```

<a id="sym-967038"></a>

## FSlateD3DVertexBuffer::CreateBuffer

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DVertexBuffer.cpp, строка 19 · function

```
void FSlateD3DVertexBuffer::CreateBuffer(uint32 InStride)
```

AST · строки 19–43

```
21 Записывает в Stride значение InStride
23 Если ( BufferSize == 0 )
26   Записывает в BufferSize значение 2000 * Stride
29 Объявляет — D3D11_BUFFER_DESC BufferDesc;
31 Записывает в BufferDesc.Usage значение D3D11_USAGE_DYNAMIC
32 Записывает в BufferDesc.ByteWidth значение BufferSize
33 Записывает в BufferDesc.BindFlags значение D3D11_BIND_VERTEX_BUFFER
34 Записывает в BufferDesc.CPUAccessFlags значение D3D11_CPU_ACCESS_WRITE
35 Записывает в BufferDesc.MiscFlags значение 0
37 Объявляет — HRESULT Hr = GD3DDevice->CreateBuffer( &BufferDesc, NULL, Buffer.GetInitReference() );
38 Если (FAILED(Hr))
40   Вызывает LogSlateD3DRendererFailure(TEXT("FSlateD3DVertexBuffer::CreateBuffer() - ID3D11Device::CreateBuffer"), Hr)
41   Записывает в GEncounteredCriticalD3DDeviceError значение true
```

<a id="sym-967039"></a>

## FSlateD3DVertexBuffer::DestroyBuffer

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DVertexBuffer.cpp, строка 46 · function

```
void FSlateD3DVertexBuffer::DestroyBuffer()
```

Передаёт управление Buffer.SafeRelease без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 46–49

```
48 Вызывает Buffer.SafeRelease()
```

<a id="sym-967040"></a>

## FSlateD3DVertexBuffer::ResizeBuffer

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DVertexBuffer.cpp, строка 52 · function

```
void FSlateD3DVertexBuffer::ResizeBuffer(uint32 NewSize)
```

AST · строки 52–99

```
55 Вызывает check( BufferSize > 0 )
57 Если ( NewSize > BufferSize )
59   Объявляет — uint8 *SavedVertices = NULL;
62   Объявляет — void *Vertices = Lock(0);
64   Записывает в SavedVertices значение new uint8[BufferSize]
65   Вызывает FMemory::Memcpy( SavedVertices, Vertices, BufferSize )
67   Вызывает Unlock()
70   Объявляет — D3D11_BUFFER_DESC BufferDesc;
71   Записывает в BufferDesc.Usage значение D3D11_USAGE_DYNAMIC
72   Записывает в BufferDesc.ByteWidth значение NewSize
73   Записывает в BufferDesc.BindFlags значение D3D11_BIND_VERTEX_BUFFER
74   Записывает в BufferDesc.CPUAccessFlags значение D3D11_CPU_ACCESS_WRITE
75   Записывает в BufferDesc.MiscFlags значение 0
77   Объявляет — HRESULT Hr = GD3DDevice->CreateBuffer( &BufferDesc, NULL, Buffer.GetInitReference() );
78   Если (SUCCEEDED(Hr))
80     Если (SavedVertices)
82       Объявляет — void *Vertices = Lock(0);
84       Вызывает FMemory::Memcpy(Vertices, SavedVertices, BufferSize)
86       Вызывает Unlock()
89     Записывает в BufferSize значение NewSize
91   Иначе
93     Вызывает LogSlateD3DRendererFailure(TEXT("FSlateD3DVertexBuffer::ResizeBuffer() - ID3D11Device::CreateBuffer"), Hr)
94     Записывает в GEncounteredCriticalD3DDeviceError значение true
97   Операция — delete[] SavedVertices
```

<a id="sym-967041"></a>

## FSlateD3DVertexBuffer::Lock

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DVertexBuffer.cpp, строка 102 · function

```
void * FSlateD3DVertexBuffer::Lock(uint32 Offset)
```

AST · строки 102–109

```
104 Объявляет — D3D11_MAPPED_SUBRESOURCE Resource;
105 Вызывает GD3DDeviceContext->Map( Buffer, 0, D3D11_MAP_WRITE_DISCARD, 0, &Resource )
106 Объявляет — void* Data = Resource.pData;
108 Возвращает (void*)((uint8*)Data + Offset)
```

<a id="sym-967042"></a>

## FSlateD3DVertexBuffer::Unlock

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DVertexBuffer.cpp, строка 111 · function

```
void FSlateD3DVertexBuffer::Unlock()
```

Передаёт управление GD3DDeviceContext->Unmap с аргументами  Buffer, 0 . Сам вызов записан как отдельная инструкция.

AST · строки 111–114

```
113 Вызывает GD3DDeviceContext->Unmap( Buffer, 0 )
```

<a id="sym-967043"></a>

## FSlateD3DVertexBuffer::FSlateD3DVertexBuffer

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DVertexBuffer.h, строка 15 · prototype

```
FSlateD3DVertexBuffer::FSlateD3DVertexBuffer()
```

[Разбор связанной реализации](symbols-0968.md#sym-967036)

<a id="sym-967044"></a>

## FSlateD3DVertexBuffer::~FSlateD3DVertexBuffer

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DVertexBuffer.h, строка 16 · prototype

```
FSlateD3DVertexBuffer::~FSlateD3DVertexBuffer()
```

[Разбор связанной реализации](symbols-0968.md#sym-967037)

<a id="sym-967045"></a>

## FSlateD3DVertexBuffer::CreateBuffer

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DVertexBuffer.h, строка 19 · prototype

```
void FSlateD3DVertexBuffer::CreateBuffer(uint32 InStride)
```

[Разбор связанной реализации](symbols-0968.md#sym-967038)

Комментарий исходника

```
Initializes the vertex buffers RHI resource.
```

<a id="sym-967046"></a>

## FSlateD3DVertexBuffer::DestroyBuffer

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DVertexBuffer.h, строка 22 · prototype

```
void FSlateD3DVertexBuffer::DestroyBuffer()
```

[Разбор связанной реализации](symbols-0968.md#sym-967039)

Комментарий исходника

```
Releases the vertex buffers RHI resource.
```

<a id="sym-967047"></a>

## FSlateD3DVertexBuffer::GetBufferSize

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DVertexBuffer.h, строка 25 · function

```
uint32 FSlateD3DVertexBuffer::GetBufferSize() const
```

AST · строки 25–25

```
25 Возвращает BufferSize
```

<a id="sym-967048"></a>

## FSlateD3DVertexBuffer::ResizeBuffer

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DVertexBuffer.h, строка 28 · prototype

```
void FSlateD3DVertexBuffer::ResizeBuffer(uint32 NewSize)
```

[Разбор связанной реализации](symbols-0968.md#sym-967040)

Комментарий исходника

```
Resizes the buffer to the passed in size.  Preserves internal data
```

<a id="sym-967049"></a>

## FSlateD3DVertexBuffer::Lock

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DVertexBuffer.h, строка 30 · prototype

```
void * FSlateD3DVertexBuffer::Lock(uint32 Offset)
```

[Разбор связанной реализации](symbols-0968.md#sym-967041)

<a id="sym-967050"></a>

## FSlateD3DVertexBuffer::Unlock

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DVertexBuffer.h, строка 31 · prototype

```
void FSlateD3DVertexBuffer::Unlock()
```

[Разбор связанной реализации](symbols-0968.md#sym-967042)

<a id="sym-967051"></a>

## FSlateD3DVertexBuffer::GetResource

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DVertexBuffer.h, строка 33 · function

```
TRefCountPtr<ID3D11Buffer> FSlateD3DVertexBuffer::GetResource()
```

AST · строки 33–33

```
33 Возвращает Buffer
```

<a id="sym-967052"></a>

## FSlateD3DVertexBuffer::FSlateD3DVertexBuffer

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DVertexBuffer.h, строка 40 · prototype

```
FSlateD3DVertexBuffer::FSlateD3DVertexBuffer(const FSlateD3DVertexBuffer &)
```

Комментарий исходника

```
Hidden copy methods.
```

<a id="sym-967053"></a>

## FSlateD3DVertexBuffer::operator =

Source/Developer/StandaloneRenderer/Private/Windows/D3D/SlateD3DVertexBuffer.h, строка 41 · prototype

```
void FSlateD3DVertexBuffer::operator =(const FSlateD3DVertexBuffer &)
```

Реализация для этой записи пока не установлена.

<a id="sym-967054"></a>

## DummyGLWndproc

Source/Developer/StandaloneRenderer/Private/Windows/OpenGL/SlateOpenGLContext.cpp, строка 12 · function

```
LRESULT CALLBACK DummyGLWndproc(HWND hWnd,uint32 Message,WPARAM wParam,LPARAM lParam)
```

Возвращает результат DefWindowProc с аргументами hWnd, Message, wParam, lParam. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–15

```
14 Возвращает DefWindowProc(hWnd, Message, wParam, lParam)
```

<a id="sym-967055"></a>

## CreateDummyGLWindow

Source/Developer/StandaloneRenderer/Private/Windows/OpenGL/SlateOpenGLContext.cpp, строка 20 · function

```
HWND CreateDummyGLWindow()
```

AST · строки 20–57

```
22 Объявляет — const TCHAR* WindowClassName = TEXT("DummyGLWindow");
25 Объявляет — static bool bInitializedWindowClass = false;
26 Если (!bInitializedWindowClass)
28   Объявляет — WNDCLASS wc;
30   Записывает в bInitializedWindowClass значение true
31   Вызывает FMemory::Memzero(wc)
32   Записывает в wc.style значение CS_OWNDC
33   Записывает в wc.lpfnWndProc значение DummyGLWndproc
34   Записывает в wc.cbClsExtra значение 0
35   Записывает в wc.cbWndExtra значение 0
36   Записывает в wc.hInstance значение NULL
37   Записывает в wc.hIcon значение NULL
38   Записывает в wc.hCursor значение NULL
39   Записывает в wc.hbrBackground значение (HBRUSH)(COLOR_MENUTEXT)
40   Записывает в wc.lpszMenuName значение NULL
41   Записывает в wc.lpszClassName значение WindowClassName
42   Объявляет — ATOM ClassAtom = ::RegisterClass(&wc);
43   Вызывает check(ClassAtom)
47 Объявляет — HWND WindowHandle = CreateWindowEx( WS_EX_WINDOWEDGE, WindowClassName, NULL, WS_POPUP, 0, 0, 1, 1, NULL, NULL, NULL, NULL);
54 Вызывает check(WindowHandle)
56 Возвращает WindowHandle
```

<a id="sym-967056"></a>

## FSlateOpenGLContext::FSlateOpenGLContext

Source/Developer/StandaloneRenderer/Private/Windows/OpenGL/SlateOpenGLContext.cpp, строка 59 · function

```
FSlateOpenGLContext::FSlateOpenGLContext()
```

AST · строки 59–65

```
60 Инициализирует — : WindowHandle(NULL) , WindowDC(NULL) , Context(NULL) , bReleaseWindowOnDestroy(false)
64 Пустое тело функции.
```

<a id="sym-967057"></a>

## FSlateOpenGLContext::~FSlateOpenGLContext

Source/Developer/StandaloneRenderer/Private/Windows/OpenGL/SlateOpenGLContext.cpp, строка 67 · function

```
FSlateOpenGLContext::~FSlateOpenGLContext()
```

Передаёт управление Destroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 67–70

```
69 Вызывает Destroy()
```

<a id="sym-967058"></a>

## FSlateOpenGLContext::Initialize

Source/Developer/StandaloneRenderer/Private/Windows/OpenGL/SlateOpenGLContext.cpp, строка 72 · function

```
void FSlateOpenGLContext::Initialize(void * InWindow,const FSlateOpenGLContext * SharedContext)
```

AST · строки 72–132

```
74 Записывает в WindowHandle значение (HWND)InWindow
76 Если ( WindowHandle == NULL )
78   Записывает в WindowHandle значение CreateDummyGLWindow()
79   Записывает в bReleaseWindowOnDestroy значение true
83 Объявляет — PIXELFORMATDESCRIPTOR PFD;
84 Вызывает FMemory::Memzero( &PFD, sizeof(PIXELFORMATDESCRIPTOR) )
86 Записывает в PFD.nSize значение sizeof(PIXELFORMATDESCRIPTOR)
87 Записывает в PFD.nVersion значение 1
88 Записывает в PFD.dwFlags значение PFD_DRAW_TO_WINDOW | PFD_SUPPORT_OPENGL| PFD_DOUBLEBUFFER
89 Записывает в PFD.iPixelType значение PFD_TYPE_RGBA
90 Записывает в PFD.cColorBits значение 32
91 Записывает в PFD.cStencilBits значение 0
92 Записывает в PFD.cDepthBits значение 0
93 Записывает в PFD.iLayerType значение PFD_MAIN_PLANE
95 Записывает в WindowDC значение GetDC( WindowHandle )
96 Вызывает check(WindowDC)
99 Объявляет — uint32 PixelFormat = ChoosePixelFormat( WindowDC, &PFD );
101 Вызывает check(PixelFormat)
103 Объявляет — BOOL Result = SetPixelFormat( WindowDC, PixelFormat, &PFD );
105 Вызывает check(Result)
107 Записывает в Context значение wglCreateContext( WindowDC )
110 Записывает в Result значение wglMakeCurrent( WindowDC, Context )
111 Вызывает check( Result )
113 Объявляет — PRAGMA_DISABLE_CAST_FUNCTION_TYPE_MISMATCH_WARNINGS wglCreateContextAttribsARB = ( PFNWGLCREATECONTEXTATTRIBSARBPROC )wglGetProcAddress( "wglCreateContextAttribsARB" );
115 Объявляет — PRAGMA_ENABLE_CAST_FUNCTION_TYPE_MISMATCH_WARNINGS check( wglCreateContextAttribsARB );
118 Объявляет — int32 ContextAttribs[] = { WGL_CONTEXT_MAJOR_VERSION_ARB, 3, WGL_CONTEXT_MINOR_VERSION_ARB, 2, WGL_CONTEXT_PROFILE_MASK_ARB, WGL_CONTEXT_COMPATIBILITY_PROFILE_BIT_ARB, WGL_CONTEXT_FLAGS_ARB, WGL_CONTEXT_FORWARD_COMPATIBLE_BIT_ARB, 0 };
127 Объявляет — HGLRC OldContext = Context;
128 Записывает в Context значение wglCreateContextAttribsARB( WindowDC, SharedContext ? SharedContext->Context : NULL, ContextAttribs )
129 Вызывает wglMakeCurrent( NULL, NULL )
130 Вызывает wglDeleteContext( OldContext )
131 Вызывает wglMakeCurrent( WindowDC, Context )
```

<a id="sym-967059"></a>

## FSlateOpenGLContext::Destroy

Source/Developer/StandaloneRenderer/Private/Windows/OpenGL/SlateOpenGLContext.cpp, строка 134 · function

```
void FSlateOpenGLContext::Destroy()
```

AST · строки 134–150

```
136 Если ( WindowHandle != NULL )
138   Вызывает wglMakeCurrent( NULL, NULL )
139   Вызывает wglDeleteContext( Context )
140   Вызывает ReleaseDC( WindowHandle, WindowDC )
141   Записывает в WindowDC значение NULL
142   Записывает в Context значение NULL
144   Если ( bReleaseWindowOnDestroy )
146     Вызывает DestroyWindow( WindowHandle )
148   Записывает в WindowHandle значение NULL
```

<a id="sym-967060"></a>

## FSlateOpenGLContext::MakeCurrent

Source/Developer/StandaloneRenderer/Private/Windows/OpenGL/SlateOpenGLContext.cpp, строка 152 · function

```
void FSlateOpenGLContext::MakeCurrent()
```

Передаёт управление wglMakeCurrent с аргументами  WindowDC, Context . Сам вызов записан как отдельная инструкция.

AST · строки 152–155

```
154 Вызывает wglMakeCurrent( WindowDC, Context )
```

<a id="sym-967061"></a>

## FSlateOpenGLViewport::FSlateOpenGLViewport

Source/Developer/StandaloneRenderer/Private/Windows/OpenGL/SlateOpenGLViewport.cpp, строка 9 · function

```
FSlateOpenGLViewport::FSlateOpenGLViewport()
```

AST · строки 9–12

```
10 Инициализирует — : bFullscreen(false)
11 Пустое тело функции.
```

<a id="sym-967062"></a>

## FSlateOpenGLViewport::Initialize

Source/Developer/StandaloneRenderer/Private/Windows/OpenGL/SlateOpenGLViewport.cpp, строка 14 · function

```
void FSlateOpenGLViewport::Initialize(TSharedRef<SWindow> InWindow,const FSlateOpenGLContext & SharedContext)
```

AST · строки 14–29

```
16 Объявляет — TSharedRef<FGenericWindow> NativeWindow = InWindow->GetNativeWindow().ToSharedRef();
17 Вызывает RenderingContext.Initialize(NativeWindow->GetOSWindowHandle(), &SharedContext)
20 Объявляет — const int32 Width = FMath::TruncToInt(InWindow->GetSizeInScreen().X);
21 Объявляет — const int32 Height = FMath::TruncToInt(InWindow->GetSizeInScreen().Y);
23 Записывает в ProjectionMatrix значение CreateProjectionMatrix( Width, Height )
25 Записывает в ViewportRect.Right значение Width
26 Записывает в ViewportRect.Bottom значение Height
27 Записывает в ViewportRect.Top значение 0
28 Записывает в ViewportRect.Left значение 0
```

<a id="sym-967063"></a>

## FSlateOpenGLViewport::Destroy

Source/Developer/StandaloneRenderer/Private/Windows/OpenGL/SlateOpenGLViewport.cpp, строка 31 · function

```
void FSlateOpenGLViewport::Destroy()
```

Передаёт управление RenderingContext.Destroy без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 31–34

```
33 Вызывает RenderingContext.Destroy()
```

<a id="sym-967064"></a>

## FSlateOpenGLViewport::MakeCurrent

Source/Developer/StandaloneRenderer/Private/Windows/OpenGL/SlateOpenGLViewport.cpp, строка 36 · function

```
void FSlateOpenGLViewport::MakeCurrent()
```

Передаёт управление RenderingContext.MakeCurrent без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 36–39

```
38 Вызывает RenderingContext.MakeCurrent()
```

<a id="sym-967065"></a>

## FSlateOpenGLViewport::SwapBuffers

Source/Developer/StandaloneRenderer/Private/Windows/OpenGL/SlateOpenGLViewport.cpp, строка 41 · function

```
void FSlateOpenGLViewport::SwapBuffers()
```

AST · строки 41–44

```
43 Вызывает ::SwapBuffers( RenderingContext.WindowDC )
```

<a id="sym-967066"></a>

## FSlateOpenGLViewport::Resize

Source/Developer/StandaloneRenderer/Private/Windows/OpenGL/SlateOpenGLViewport.cpp, строка 46 · function

```
void FSlateOpenGLViewport::Resize(int32 Width,int32 Height,bool bInFullscreen)
```

AST · строки 46–53

```
48 Записывает в ViewportRect.Right значение Width
49 Записывает в ViewportRect.Bottom значение Height
50 Записывает в bFullscreen значение bInFullscreen
52 Записывает в ProjectionMatrix значение CreateProjectionMatrix( Width, Height )
```

<a id="sym-967067"></a>

## GetStandardStandaloneRenderer

Source/Developer/StandaloneRenderer/Public/StandaloneRenderer.h, строка 12 · prototype

```
TSharedRef<FSlateRenderer> GetStandardStandaloneRenderer()
```

[Разбор связанной реализации](symbols-0967.md#sym-966751)

Комментарий исходника

```
Single function to create the standalone renderer for the running platform
```

<a id="sym-967068"></a>

## FInstancedStructContainerTest::FTest_BasicInstancedStructContainer::InstantTest

Source/Developer/StructUtilsTestSuite/Private/InstancedStructContainerTest.cpp, строка 17 · function

```
bool FInstancedStructContainerTest::FTest_BasicInstancedStructContainer::InstantTest()
```

AST · строки 17–76

```
19 Объявляет — FInstancedStructContainer Array;
21 Объявляет — TArray<FConstStructView> TestStructs;
22 Вызывает TestStructs.Add(TBaseStructure<FTestStructSimple>::Get())
23 Вызывает TestStructs.Add(TBaseStructure<FVector>::Get())
24 Вызывает TestStructs.Add(TBaseStructure<FTestStructComplex>::Get())
26 Вызывает Array.Append(TestStructs)
28 Записывает в Array[1].Get<FVector>().X значение 42.0
30 Вызывает AITEST_EQUAL(TEXT("Should have 3 items"), Array.Num(), 3)
31 Вызывает AITEST_TRUE(TEXT("Item 0 should be FTestStructSimple"), Array[0].GetScriptStruct() == TBaseStructure<FTestStructSimple>::Get())
32 Вызывает AITEST_TRUE(TEXT("Item 1 should be FVector"), Array[1].GetScriptStruct() == TBaseStructure<FVector>::Get())
33 Вызывает AITEST_TRUE(TEXT("Item 2 should be FTestStructComplex"), Array[2].GetScriptStruct() == TBaseStructure<FTestStructComplex>::Get())
34 Вызывает AITEST_TRUE(TEXT("Item 1 should have X == 42.0"), FMath::IsNearlyEqual(Array[1].Get<FVector>().X, 42.0))
36 Вызывает Array[2].Get<FTestStructComplex>().StringArray.Add(TEXT("Foo"))
38 Объявляет — TArray<FInstancedStruct> TestInstanced;
39 Вызывает TestInstanced.AddDefaulted_GetRef().InitializeAs<FTransform>()
40 Вызывает TestInstanced.AddDefaulted_GetRef().InitializeAs<FVector>(1,2,3)
41 Вызывает Array.Append(TestInstanced)
43 Вызывает AITEST_EQUAL(TEXT("Should have 5 items"), Array.Num(), 5)
44 Вызывает AITEST_TRUE(TEXT("Item 4 should have Z == 3.0"), FMath::IsNearlyEqual(Array[4].Get<FVector>().Z, 3.0))
45 Вызывает AITEST_TRUE(TEXT("Item 2 should have text Foo"), Array[2].Get<FTestStructComplex>().StringArray[0] == TEXT("Foo"))
47 Вызывает Array.RemoveAt(2, 1)
48 Вызывает AITEST_EQUAL(TEXT("Should have 4 items"), Array.Num(), 4)
49 Вызывает AITEST_TRUE(TEXT("Item 2 should be FTransform"), Array[2].GetScriptStruct() == TBaseStructure<FTransform>::Get())
50 Вызывает AITEST_TRUE(TEXT("Item 3 should be FVector"), Array[3].GetScriptStruct() == TBaseStructure<FVector>::Get())
51 Вызывает AITEST_TRUE(TEXT("Item 3 should have Z == 3.0"), FMath::IsNearlyEqual(Array[3].Get<FVector>().Z, 3.0))
53 Вызывает Array.SetNum(2)
54 Вызывает AITEST_EQUAL(TEXT("Should have 2 items"), Array.Num(), 2)
56 Объявляет — FInstancedStructContainer Array2;
57 Вызывает Array2.Append({ TBaseStructure<FQuat>::Get(), TBaseStructure<FTestStructSimple1>::Get() })
58 Вызывает Array.InsertAt(1, Array2)
59 Вызывает AITEST_EQUAL(TEXT("Should have 4 items"), Array.Num(), 4)
60 Вызывает AITEST_TRUE(TEXT("Item 0 should be FTestStructSimple"), Array[0].GetScriptStruct() == TBaseStructure<FTestStructSimple>::Get())
61 Вызывает AITEST_TRUE(TEXT("Item 1 should be FQuat"), Array[1].GetScriptStruct() == TBaseStructure<FQuat>::Get())
62 Вызывает AITEST_TRUE(TEXT("Item 2 should be FTestStructSimple1"), Array[2].GetScriptStruct() == TBaseStructure<FTestStructSimple1>::Get())
63 Вызывает AITEST_TRUE(TEXT("Item 3 should be FVector"), Array[3].GetScriptStruct() == TBaseStructure<FVector>::Get())
64 Вызывает AITEST_TRUE(TEXT("Item 3 should have X == 42.0"), FMath::IsNearlyEqual(Array[3].Get<FVector>().X, 42.0))
66 Вызывает Array.RemoveAt(0, 3)
67 Вызывает AITEST_EQUAL(TEXT("Should have 1 item"), Array.Num(), 1)
68 Вызывает AITEST_TRUE(TEXT("Item 0 should be FVector"), Array[0].GetScriptStruct() == TBaseStructure<FVector>::Get())
69 Вызывает AITEST_TRUE(TEXT("Item 0 should have X == 42.0"), FMath::IsNearlyEqual(Array[0].Get<FVector>().X, 42.0))
71 Вызывает Array.InsertAt(0, Array2)
72 Вызывает AITEST_EQUAL(TEXT("Should have 1 item"), Array.Num(), 3)
73 Вызывает AITEST_TRUE(TEXT("Item 2 should have X == 42.0"), FMath::IsNearlyEqual(Array[2].Get<FVector>().X, 42.0))
75 Возвращает true
```

<a id="sym-967069"></a>

## FInstancedStructContainerTest::FTest_SerializeInstancedStructContainer::InstantTest

Source/Developer/StructUtilsTestSuite/Private/InstancedStructContainerTest.cpp, строка 82 · function

```
bool FInstancedStructContainerTest::FTest_SerializeInstancedStructContainer::InstantTest()
```

AST · строки 82–118

```
84 Объявляет — FInstancedStructContainer Array;
86 Объявляет — TArray<FInstancedStruct> TestInstanced;
87 Вызывает TestInstanced.AddDefaulted_GetRef().InitializeAs<FTransform>()
88 Вызывает TestInstanced.AddDefaulted_GetRef().InitializeAs<FVector>(1,2,3)
89 Вызывает TestInstanced.AddDefaulted_GetRef().InitializeAs<FTestStructComplex>()
90 Вызывает Array.Append(TestInstanced)
92 Вызывает Array[2].Get<FTestStructComplex>().StringArray.Add(TEXT("Foo"))
94 Вызывает AITEST_EQUAL(TEXT("Should have 3 items"), Array.Num(), 3)
95 Вызывает AITEST_TRUE(TEXT("Item 2 should have text Foo"), Array[2].Get<FTestStructComplex>().StringArray[0] == TEXT("Foo"))
97 Объявляет — TArray<uint8> Memory;
99 Объявляет — FMemoryWriter Writer(Memory);
100 Объявляет — FObjectAndNameAsStringProxyArchive WriterProxy(Writer, /*bInLoadIfFindFails*/false);
101 Объявляет — const bool bSaveResult = Array.Serialize(WriterProxy);
102 Вызывает AITEST_TRUE(TEXT("Saving should succeed"), bSaveResult)
104 Объявляет — FMemoryReader Reader(Memory);
105 Объявляет — FObjectAndNameAsStringProxyArchive ReaderProxy(Reader, /*bInLoadIfFindFails*/true);
106 Объявляет — const bool bLoadResult = Array.Serialize(ReaderProxy);
107 Вызывает AITEST_TRUE(TEXT("Loading to same array should succeed"), bLoadResult)
109 Объявляет — FInstancedStructContainer Array2;
110 Объявляет — FMemoryReader Reader2(Memory);
111 Объявляет — FObjectAndNameAsStringProxyArchive ReaderProxy2(Reader2, /*bInLoadIfFindFails*/true);
112 Объявляет — const bool bLoadResult2 = Array2.Serialize(ReaderProxy2);
113 Вызывает AITEST_TRUE(TEXT("Loading to Array2 should succeed"), bLoadResult2)
114 Вызывает AITEST_EQUAL(TEXT("Array2 should have 3 items"), Array2.Num(), 3)
115 Вызывает AITEST_TRUE(TEXT("Array2 item 2 should have text Foo"), Array2[2].Get<FTestStructComplex>().StringArray[0] == TEXT("Foo"))
117 Возвращает true
```

<a id="sym-967070"></a>

## FInstancedStructContainerTest::FTest_RangedForInstancedStructContainer::InstantTest

Source/Developer/StructUtilsTestSuite/Private/InstancedStructContainerTest.cpp, строка 124 · function

```
bool FInstancedStructContainerTest::FTest_RangedForInstancedStructContainer::InstantTest()
```

AST · строки 124–180

```
126 Объявляет — FInstancedStructContainer Array;
127 Объявляет — const FInstancedStructContainer& ConstArray = Array;
129 Объявляет — TArray<FInstancedStruct> TestInstanced;
130 Вызывает TestInstanced.AddDefaulted_GetRef().InitializeAs<FTestStructComplex>(TEXT("0"))
131 Вызывает TestInstanced.AddDefaulted_GetRef().InitializeAs<FTestStructComplex>(TEXT("1"))
132 Вызывает TestInstanced.AddDefaulted_GetRef().InitializeAs<FTestStructComplex>(TEXT("2"))
133 Вызывает Array.Append(TestInstanced)
135 Объявляет — int32 Count = 0;
136 Перебор — for (FStructView Item : Array)
138   Если (Item.GetPtr<FTestStructComplex>())
140     Операция — Count++
143 Вызывает AITEST_EQUAL(TEXT("Count should be 3"), Count, 3)
145 Перебор — for (FConstStructView Item : ConstArray)
147   Если (Item.GetPtr<const FTestStructComplex>())
149     Операция — Count++
152 Вызывает AITEST_EQUAL(TEXT("Count should be 6"), Count, 6)
154 Объявляет — int32 ItemIndex = 0;
155 Перебор — for (FConstStructView Item : ConstArray)
157   Вызывает AITEST_EQUAL("Should iterate in order", Item, ConstArray[ItemIndex++])
160 Объявляет — FInstancedStructContainer::FIterator Iter = Array.CreateIterator();
161 Операция — ++Iter
162 Вызывает Iter.RemoveCurrent()
163 Вызывает AITEST_EQUAL(TEXT("Array should have 2 items"), Array.Num(), 2)
164 Вызывает AITEST_EQUAL(TEXT("Iter should be at 0"), Iter.GetIndex(), 0)
165 Вызывает AITEST_TRUE(TEXT("Iter should be true"), (bool)Iter)
166 Вызывает AITEST_EQUAL(TEXT("Array[0] should be 0"), Array[0].Get<FTestStructComplex>().String, TEXT("0"))
167 Вызывает AITEST_EQUAL(TEXT("Array[1] should be 2"), Array[1].Get<FTestStructComplex>().String, TEXT("2"))
169 Операция — ++Iter
170 Операция — ++Iter
171 Вызывает AITEST_FALSE(TEXT("Iter should be false"), (bool)Iter)
173 Цикл — for (FInstancedStructContainer::FIterator Iter2 = Array.CreateIterator(); Iter2; ++Iter2)
175   Вызывает Iter2.RemoveCurrent()
177 Вызывает AITEST_EQUAL(TEXT("Array should have 0 items"), Array.Num(), 0)
179 Возвращает true
```

<a id="sym-967071"></a>

## FInstancedStructContainerTest::FTest_SerializeInstancedStructContainerWithDefaults::InstantTest

Source/Developer/StructUtilsTestSuite/Private/InstancedStructContainerTest.cpp, строка 193 · function

```
bool FInstancedStructContainerTest::FTest_SerializeInstancedStructContainerWithDefaults::InstantTest()
```

AST · строки 193–279

```
196 Объявляет — auto MakeContainer = [](FInstancedStructContainer& Container) { TArray<FInstancedStruct> TestInstanced; TestInstanced.AddDefaulted_GetRef().InitializeAs<FTestStructSimpleNonZeroDefault>(); // Item 0: Float=100.0f FTestStructSimpleNonZeroDefault& Item1 = TestInstanced.AddDefaulted_GetRef().InitializeAs<FTestStructSimpleNonZeroDefault>(); // Item 1 Item1.Float = 0.0f; TestInstanced.AddDefaulted_GetRef().InitializeAs<FTestStructSimple>(); // Item 2: Float=0.0f FTestStructSimple& Item3 = TestInstanced.AddDefaulted_GetRef().InitializeAs<FTestStructSimple>(); // Item 3 Item3.Float = 50.0f; Container.Append(TestInstanced); };
209 Объявляет — auto ScrambleItems = [](FInstancedStructContainer& Container) { Container[0].Get<FTestStructSimpleNonZeroDefault>().Float = 0.0f; // was 100.0f Container[1].Get<FTestStructSimpleNonZeroDefault>().Float = 100.0f; // was 0.0f Container[2].Get<FTestStructSimple>().Float = 50.0f; // was 0.0f Container[3].Get<FTestStructSimple>().Float = 0.0f; // was 50.0f };
220 Объявляет — FInstancedStructContainer DefaultContainer;
222 Объявляет — TArray<FInstancedStruct> DefaultInstanced;
223 Вызывает DefaultInstanced.AddDefaulted_GetRef().InitializeAs<FTestStructSimpleNonZeroDefault>()
224 Вызывает DefaultInstanced.AddDefaulted_GetRef().InitializeAs<FTestStructSimpleNonZeroDefault>()
225 Вызывает DefaultInstanced.AddDefaulted_GetRef().InitializeAs<FTestStructSimple>()
226 Вызывает DefaultInstanced.AddDefaulted_GetRef().InitializeAs<FTestStructSimple>()
227 Вызывает DefaultContainer.Append(DefaultInstanced)
230 Объявляет — FInstancedStructContainer Container;
231 Вызывает MakeContainer(Container)
232 Вызывает AITEST_EQUAL(TEXT("Explicit: Should have 4 items before save"), Container.Num(), 4)
234 Объявляет — TArray<uint8> Memory;
235 Объявляет — FMemoryWriter Writer(Memory);
236 Объявляет — FObjectAndNameAsStringProxyArchive WriterProxy(Writer, /*bInLoadIfFindFails*/false);
237 Вызывает AITEST_TRUE(TEXT("Explicit: saving should succeed"), Container.Serialize(WriterProxy, FInstancedStructContainer::StaticStruct(), &DefaultContainer))
239 Вызывает ScrambleItems(Container)
241 Объявляет — FMemoryReader Reader(Memory);
242 Объявляет — FObjectAndNameAsStringProxyArchive ReaderProxy(Reader, /*bInLoadIfFindFails*/true);
243 Вызывает AITEST_TRUE(TEXT("Explicit: loading should succeed"), Container.Serialize(ReaderProxy, FInstancedStructContainer::StaticStruct(), &DefaultContainer))
245 Вызывает AITEST_EQUAL(TEXT("Explicit: Should have 4 items after load"), Container.Num(), 4)
246 Вызывает AITEST_EQUAL(TEXT("Explicit: Item 0 Float should be restored to default 100.0f"), 100.0f, Container[0].Get<FTestStructSimpleNonZeroDefault>().Float)
247 Вызывает AITEST_EQUAL(TEXT("Explicit: Item 1 Float should be restored to saved zero 0.0f"), 0.0f, Container[1].Get<FTestStructSimpleNonZeroDefault>().Float)
248 Вызывает AITEST_EQUAL(TEXT("Explicit: Item 2 Float should be restored to default 0.0f"), 0.0f, Container[2].Get<FTestStructSimple>().Float)
249 Вызывает AITEST_EQUAL(TEXT("Explicit: Item 3 Float should be restored to saved value 50.0f"), 50.0f, Container[3].Get<FTestStructSimple>().Float)
256 Объявляет — FInstancedStructContainer Container;
257 Вызывает MakeContainer(Container)
258 Вызывает AITEST_EQUAL(TEXT("Nullptr: Should have 4 items before save"), Container.Num(), 4)
260 Объявляет — TArray<uint8> Memory;
261 Объявляет — FMemoryWriter Writer(Memory);
262 Объявляет — FObjectAndNameAsStringProxyArchive WriterProxy(Writer, /*bInLoadIfFindFails*/false);
263 Вызывает AITEST_TRUE(TEXT("Nullptr: saving should succeed"), Container.Serialize(WriterProxy, nullptr, nullptr))
265 Вызывает ScrambleItems(Container)
267 Объявляет — FMemoryReader Reader(Memory);
268 Объявляет — FObjectAndNameAsStringProxyArchive ReaderProxy(Reader, /*bInLoadIfFindFails*/true);
269 Вызывает AITEST_TRUE(TEXT("Nullptr: loading should succeed"), Container.Serialize(ReaderProxy, nullptr, nullptr))
271 Вызывает AITEST_EQUAL(TEXT("Nullptr: Should have 4 items after load"), Container.Num(), 4)
272 Вызывает AITEST_EQUAL(TEXT("Nullptr: Item 0 Float should be restored to C++ default 100.0f"), 100.0f, Container[0].Get<FTestStructSimpleNonZeroDefault>().Float)
273 Вызывает AITEST_EQUAL(TEXT("Nullptr: Item 1 Float should be restored to saved zero 0.0f"), 0.0f, Container[1].Get<FTestStructSimpleNonZeroDefault>().Float)
274 Вызывает AITEST_EQUAL(TEXT("Nullptr: Item 2 Float should be restored to C++ default 0.0f"), 0.0f, Container[2].Get<FTestStructSimple>().Float)
275 Вызывает AITEST_EQUAL(TEXT("Nullptr: Item 3 Float should be restored to saved value 50.0f"), 50.0f, Container[3].Get<FTestStructSimple>().Float)
278 Возвращает true
```

<a id="sym-967072"></a>

## FInstancedStructContainerTest::FTest_SerializeInstancedStructContainerWithDefaults::InstantTest::__anona539bf450102

Source/Developer/StructUtilsTestSuite/Private/InstancedStructContainerTest.cpp, строка 197 · function

```
FInstancedStructContainerTest::FTest_SerializeInstancedStructContainerWithDefaults::InstantTest::__anona539bf450102(FInstancedStructContainer& Container)
```

Лямбда AST · строки 197–206

```
196 Захват лямбды — []
198 Объявляет — TArray<FInstancedStruct> TestInstanced;
199 Вызывает TestInstanced.AddDefaulted_GetRef().InitializeAs<FTestStructSimpleNonZeroDefault>()
200 Объявляет — FTestStructSimpleNonZeroDefault& Item1 = TestInstanced.AddDefaulted_GetRef().InitializeAs<FTestStructSimpleNonZeroDefault>();
201 Записывает в Item1.Float значение 0.0f
202 Вызывает TestInstanced.AddDefaulted_GetRef().InitializeAs<FTestStructSimple>()
203 Объявляет — FTestStructSimple& Item3 = TestInstanced.AddDefaulted_GetRef().InitializeAs<FTestStructSimple>();
204 Записывает в Item3.Float значение 50.0f
205 Вызывает Container.Append(TestInstanced)
```

<a id="sym-967073"></a>

## FInstancedStructContainerTest::FTest_SerializeInstancedStructContainerWithDefaults::InstantTest::__anona539bf450202

Source/Developer/StructUtilsTestSuite/Private/InstancedStructContainerTest.cpp, строка 210 · function

```
FInstancedStructContainerTest::FTest_SerializeInstancedStructContainerWithDefaults::InstantTest::__anona539bf450202(FInstancedStructContainer& Container)
```

Лямбда AST · строки 210–215

```
209 Захват лямбды — []
211 Записывает в Container[0].Get<FTestStructSimpleNonZeroDefault>().Float значение 0.0f
212 Записывает в Container[1].Get<FTestStructSimpleNonZeroDefault>().Float значение 100.0f
213 Записывает в Container[2].Get<FTestStructSimple>().Float значение 50.0f
214 Записывает в Container[3].Get<FTestStructSimple>().Float значение 0.0f
```

<a id="sym-967074"></a>

## FInstancedStructTest::FTest_InstancedStructCreate::InstantTest

Source/Developer/StructUtilsTestSuite/Private/InstancedStructTest.cpp, строка 18 · function

```
bool FInstancedStructTest::FTest_InstancedStructCreate::InstantTest()
```

AST · строки 18–84

```
20 Объявляет — constexpr float Val = 99.f;
23 Объявляет — FInstancedStruct InstancedStruct = FInstancedStruct::Make<FTestStructSimpleNonZeroDefault>();
25 Вызывает AITEST_EQUAL("FInstancedStruct default initialized from Make should have same value as default constructed", FTestStructSimpleNonZeroDefault(), InstancedStruct.Get<FTestStructSimpleNonZeroDefault>())
29 Объявляет — FTestStructSimple Simple(Val);
31 Объявляет — FInstancedStruct InstancedStruct = FInstancedStruct::Make(Simple);
33 Вызывает AITEST_EQUAL("FInstancedStruct initialized from Make should have value of FTestStructSimple its initiliazed from", Val, InstancedStruct.Get<FTestStructSimple>().Float)
37 Объявляет — FTestStructSimple Simple(Val);
38 Объявляет — FStructView StructView = FStructView::Make(Simple);
39 Объявляет — FInstancedStruct InstancedStruct(StructView);
41 Вызывает AITEST_EQUAL("FInstancedStruct initialized from Make should have value of FStructView its initiliazed from", Val, InstancedStruct.Get<FTestStructSimple>().Float)
45 Объявляет — FTestStructSimple Simple(Val);
46 Объявляет — TConstStructView<FTestStructSimple> ConstStructView(Simple);
47 Объявляет — TInstancedStruct<FTestStructSimple> InstancedStruct(ConstStructView);
49 Вызывает AITEST_EQUAL("TInstancedStruct initialized from Make should have value of TConstStructView its initiliazed from", Val, InstancedStruct.Get<FTestStructSimple>().Float)
53 Объявляет — FTestStructSimple Simple(Val);
55 Объявляет — FInstancedStruct InstancedStruct = FInstancedStruct::Make<FTestStructSimple>(Val);
57 Вызывает AITEST_EQUAL("FInstancedStruct initialized from Make should have value reflecting TArgs", Val, InstancedStruct.Get<FTestStructSimple>().Float)
61 Объявляет — FTestStructSimple Simple(Val);
63 Объявляет — FInstancedStruct InstancedStruct;
64 Вызывает InstancedStruct.InitializeAs<FTestStructSimple>(Val)
66 Вызывает AITEST_EQUAL("FInstancedStruct initialized from Make should have value reflecting TArgs", Val, InstancedStruct.Get<FTestStructSimple>().Float)
70 Объявляет — FTestStructSimple Simple(Val);
72 Объявляет — FInstancedStruct InstancedStruct;
73 Вызывает InstancedStruct.InitializeAs<FTestStructSimple>(Val)
74 Вызывает AITEST_EQUAL("FInstancedStruct initialized from InitializeAs should have value reflecting TArgs", Val, InstancedStruct.Get<FTestStructSimple>().Float)
76 Вызывает InstancedStruct.InitializeAs<FTestStructSimpleNonZeroDefault>()
77 Вызывает AITEST_EQUAL("FInstancedStruct initialized from InitializeAs should have same value as default constructed", FTestStructSimpleNonZeroDefault(), InstancedStruct.Get<FTestStructSimpleNonZeroDefault>())
79 Вызывает InstancedStruct.InitializeAs(nullptr)
80 Вызывает AITEST_FALSE("FInstancedStruct initialized from InitializeAs with empty struct should not be valid", InstancedStruct.IsValid())
83 Возвращает true
```

<a id="sym-967075"></a>

## FInstancedStructTest::FTest_InstancedStructBasic::InstantTest

Source/Developer/StructUtilsTestSuite/Private/InstancedStructTest.cpp, строка 91 · function

```
bool FInstancedStructTest::FTest_InstancedStructBasic::InstantTest()
```

AST · строки 91–120

```
94 Объявляет — FInstancedStruct InstancedStruct = FInstancedStruct::Make<FTestStructSimple>();
95 Объявляет — FInstancedStruct InstancedStruct2(InstancedStruct);
97 Вызывает AITEST_EQUAL("InstancedStruct and InstancedStruct2 should be equal from copy construction", InstancedStruct, InstancedStruct2)
101 Объявляет — FInstancedStruct InstancedStruct = FInstancedStruct::Make<FTestStructSimple>();
102 Объявляет — FInstancedStruct InstancedStruct2;
104 Записывает в InstancedStruct2 значение InstancedStruct
106 Вызывает AITEST_EQUAL("FInstancedStruct and FInstancedStruct should be equal from copy assignment", InstancedStruct, InstancedStruct2)
110 Объявляет — FInstancedStruct InstancedStruct;
111 Вызывает AITEST_FALSE("Default constructed FInstancedStruct should IsValid() == false", InstancedStruct.IsValid())
115 Объявляет — FInstancedStruct InstancedStruct = FInstancedStruct::Make<FTestStructSimple>();
116 Вызывает AITEST_TRUE("FInstancedStruct created to a specific struct type should be IsValid()", InstancedStruct.IsValid())
119 Возвращает true
```

<a id="sym-967076"></a>

## FInstancedStructTest::FTest_InstancedStructCustomScriptStruct::InstantTest

Source/Developer/StructUtilsTestSuite/Private/InstancedStructTest.cpp, строка 126 · function

```
bool FInstancedStructTest::FTest_InstancedStructCustomScriptStruct::InstantTest()
```

AST · строки 126–158

```
129 Объявляет — TWeakObjectPtr<UTestObjectWithInstanceStruct> TestObject = NewObject<UTestObjectWithInstanceStruct>();
130 Вызывает check(TestObject.IsValid())
132 Объявляет — TWeakObjectPtr<UScriptStruct> CustomStruct = NewObject<UScriptStruct>();
133 Вызывает check(CustomStruct.IsValid())
135 Объявляет — FIntProperty* IntProp = new FIntProperty(CustomStruct.Get(), FName("Int"));
136 Вызывает check(IntProp)
137 Вызывает CustomStruct->AddCppProperty(IntProp)
139 Объявляет — FStrProperty* StrProp = new FStrProperty(CustomStruct.Get(), FName("String"));
140 Вызывает check(StrProp)
141 Вызывает CustomStruct->AddCppProperty(StrProp)
143 Вызывает CustomStruct->SetSuperStruct(nullptr)
144 Вызывает CustomStruct->Bind()
145 Вызывает CustomStruct->StaticLink(/*RelinkExistingProperties*/true)
148 Вызывает TestObject->Value.InitializeAs(CustomStruct.Get())
149 Вызывает AITEST_TRUE("FInstancedStruct created to a specific struct type should be IsValid()", TestObject->Value.IsValid())
152 Вызывает CollectGarbage(GARBAGE_COLLECTION_KEEPFLAGS)
154 Вызывает AITEST_FALSE("CustomStruct should not be valid", CustomStruct.IsValid())
155 Вызывает AITEST_FALSE("TestObject should not be valid", TestObject.IsValid())
157 Возвращает true
```

<a id="sym-967077"></a>

## FInstancedStructTest::FTest_InstancedStructSerializeWithDefaults::InstantTest

Source/Developer/StructUtilsTestSuite/Private/InstancedStructTest.cpp, строка 175 · function

```
bool FInstancedStructTest::FTest_InstancedStructSerializeWithDefaults::InstantTest()
```

AST · строки 175–390

```
180 Объявляет — const FInstancedStruct DefaultStruct = FInstancedStruct::Make<FTestStructSimpleNonZeroDefault>();
182 Объявляет — FInstancedStruct InstancedStruct = FInstancedStruct::Make<FTestStructSimpleNonZeroDefault>();
184 Объявляет — TArray<uint8> Memory;
185 Объявляет — FMemoryWriter Writer(Memory);
186 Объявляет — FObjectAndNameAsStringProxyArchive WriterProxy(Writer, /*bInLoadIfFindFails*/false);
187 Вызывает AITEST_TRUE(TEXT("Case1: saving should succeed"), InstancedStruct.Serialize(WriterProxy, FInstancedStruct::StaticStruct(), &DefaultStruct))
189 Записывает в InstancedStruct.GetMutable<FTestStructSimpleNonZeroDefault>().Float значение 0.0f
191 Объявляет — FMemoryReader Reader(Memory);
192 Объявляет — FObjectAndNameAsStringProxyArchive ReaderProxy(Reader, /*bInLoadIfFindFails*/true);
193 Вызывает AITEST_TRUE(TEXT("Case1: loading should succeed"), InstancedStruct.Serialize(ReaderProxy, FInstancedStruct::StaticStruct(), &DefaultStruct))
195 Вызывает AITEST_EQUAL(TEXT("Case1: Float should be restored to default 100.0f"), 100.0f, InstancedStruct.Get<FTestStructSimpleNonZeroDefault>().Float)
201 Объявляет — const FInstancedStruct DefaultStruct = FInstancedStruct::Make<FTestStructSimpleNonZeroDefault>();
203 Объявляет — FInstancedStruct InstancedStruct = FInstancedStruct::Make<FTestStructSimpleNonZeroDefault>();
204 Записывает в InstancedStruct.GetMutable<FTestStructSimpleNonZeroDefault>().Float значение 0.0f
206 Объявляет — TArray<uint8> Memory;
207 Объявляет — FMemoryWriter Writer(Memory);
208 Объявляет — FObjectAndNameAsStringProxyArchive WriterProxy(Writer, /*bInLoadIfFindFails*/false);
209 Вызывает AITEST_TRUE(TEXT("Case2: saving should succeed"), InstancedStruct.Serialize(WriterProxy, FInstancedStruct::StaticStruct(), &DefaultStruct))
211 Записывает в InstancedStruct.GetMutable<FTestStructSimpleNonZeroDefault>().Float значение 100.0f
213 Объявляет — FMemoryReader Reader(Memory);
214 Объявляет — FObjectAndNameAsStringProxyArchive ReaderProxy(Reader, /*bInLoadIfFindFails*/true);
215 Вызывает AITEST_TRUE(TEXT("Case2: loading should succeed"), InstancedStruct.Serialize(ReaderProxy, FInstancedStruct::StaticStruct(), &DefaultStruct))
217 Вызывает AITEST_EQUAL(TEXT("Case2: Float should be restored to saved zero 0.0f"), 0.0f, InstancedStruct.Get<FTestStructSimpleNonZeroDefault>().Float)
223 Объявляет — const FInstancedStruct DefaultStruct = FInstancedStruct::Make<FTestStructSimple>();
225 Объявляет — FInstancedStruct InstancedStruct = FInstancedStruct::Make<FTestStructSimple>();
227 Объявляет — TArray<uint8> Memory;
228 Объявляет — FMemoryWriter Writer(Memory);
229 Объявляет — FObjectAndNameAsStringProxyArchive WriterProxy(Writer, /*bInLoadIfFindFails*/false);
230 Вызывает AITEST_TRUE(TEXT("Case3: saving should succeed"), InstancedStruct.Serialize(WriterProxy, FInstancedStruct::StaticStruct(), &DefaultStruct))
232 Записывает в InstancedStruct.GetMutable<FTestStructSimple>().Float значение 50.0f
234 Объявляет — FMemoryReader Reader(Memory);
235 Объявляет — FObjectAndNameAsStringProxyArchive ReaderProxy(Reader, /*bInLoadIfFindFails*/true);
236 Вызывает AITEST_TRUE(TEXT("Case3: loading should succeed"), InstancedStruct.Serialize(ReaderProxy, FInstancedStruct::StaticStruct(), &DefaultStruct))
238 Вызывает AITEST_EQUAL(TEXT("Case3: Float should be restored to default 0.0f"), 0.0f, InstancedStruct.Get<FTestStructSimple>().Float)
244 Объявляет — const FInstancedStruct DefaultStruct = FInstancedStruct::Make<FTestStructSimple>();
246 Объявляет — FInstancedStruct InstancedStruct = FInstancedStruct::Make<FTestStructSimple>(50.0f);
248 Объявляет — TArray<uint8> Memory;
249 Объявляет — FMemoryWriter Writer(Memory);
250 Объявляет — FObjectAndNameAsStringProxyArchive WriterProxy(Writer, /*bInLoadIfFindFails*/false);
251 Вызывает AITEST_TRUE(TEXT("Case4: saving should succeed"), InstancedStruct.Serialize(WriterProxy, FInstancedStruct::StaticStruct(), &DefaultStruct))
253 Записывает в InstancedStruct.GetMutable<FTestStructSimple>().Float значение 0.0f
255 Объявляет — FMemoryReader Reader(Memory);
256 Объявляет — FObjectAndNameAsStringProxyArchive ReaderProxy(Reader, /*bInLoadIfFindFails*/true);
257 Вызывает AITEST_TRUE(TEXT("Case4: loading should succeed"), InstancedStruct.Serialize(ReaderProxy, FInstancedStruct::StaticStruct(), &DefaultStruct))
259 Вызывает AITEST_EQUAL(TEXT("Case4: Float should be restored to saved value 50.0f"), 50.0f, InstancedStruct.Get<FTestStructSimple>().Float)
268 Объявляет — FInstancedStruct InstancedStruct = FInstancedStruct::Make<FTestStructSimpleNonZeroDefault>();
270 Объявляет — TArray<uint8> Memory;
271 Объявляет — FMemoryWriter Writer(Memory);
272 Объявляет — FObjectAndNameAsStringProxyArchive WriterProxy(Writer, /*bInLoadIfFindFails*/false);
273 Вызывает AITEST_TRUE(TEXT("Case5: saving should succeed"), InstancedStruct.Serialize(WriterProxy, nullptr, nullptr))
275 Записывает в InstancedStruct.GetMutable<FTestStructSimpleNonZeroDefault>().Float значение 0.0f
277 Объявляет — FMemoryReader Reader(Memory);
278 Объявляет — FObjectAndNameAsStringProxyArchive ReaderProxy(Reader, /*bInLoadIfFindFails*/true);
279 Вызывает AITEST_TRUE(TEXT("Case5: loading should succeed"), InstancedStruct.Serialize(ReaderProxy, nullptr, nullptr))
281 Вызывает AITEST_EQUAL(TEXT("Case5: Float should be restored to C++ default 100.0f"), 100.0f, InstancedStruct.Get<FTestStructSimpleNonZeroDefault>().Float)
286 Объявляет — FInstancedStruct InstancedStruct = FInstancedStruct::Make<FTestStructSimpleNonZeroDefault>();
287 Записывает в InstancedStruct.GetMutable<FTestStructSimpleNonZeroDefault>().Float значение 0.0f
289 Объявляет — TArray<uint8> Memory;
290 Объявляет — FMemoryWriter Writer(Memory);
291 Объявляет — FObjectAndNameAsStringProxyArchive WriterProxy(Writer, /*bInLoadIfFindFails*/false);
292 Вызывает AITEST_TRUE(TEXT("Case6: saving should succeed"), InstancedStruct.Serialize(WriterProxy, nullptr, nullptr))
294 Записывает в InstancedStruct.GetMutable<FTestStructSimpleNonZeroDefault>().Float значение 100.0f
296 Объявляет — FMemoryReader Reader(Memory);
297 Объявляет — FObjectAndNameAsStringProxyArchive ReaderProxy(Reader, /*bInLoadIfFindFails*/true);
298 Вызывает AITEST_TRUE(TEXT("Case6: loading should succeed"), InstancedStruct.Serialize(ReaderProxy, nullptr, nullptr))
300 Вызывает AITEST_EQUAL(TEXT("Case6: Float should be restored to saved zero 0.0f"), 0.0f, InstancedStruct.Get<FTestStructSimpleNonZeroDefault>().Float)
305 Объявляет — FInstancedStruct InstancedStruct = FInstancedStruct::Make<FTestStructSimple>();
307 Объявляет — TArray<uint8> Memory;
308 Объявляет — FMemoryWriter Writer(Memory);
309 Объявляет — FObjectAndNameAsStringProxyArchive WriterProxy(Writer, /*bInLoadIfFindFails*/false);
310 Вызывает AITEST_TRUE(TEXT("Case7: saving should succeed"), InstancedStruct.Serialize(WriterProxy, nullptr, nullptr))
312 Записывает в InstancedStruct.GetMutable<FTestStructSimple>().Float значение 50.0f
314 Объявляет — FMemoryReader Reader(Memory);
315 Объявляет — FObjectAndNameAsStringProxyArchive ReaderProxy(Reader, /*bInLoadIfFindFails*/true);
316 Вызывает AITEST_TRUE(TEXT("Case7: loading should succeed"), InstancedStruct.Serialize(ReaderProxy, nullptr, nullptr))
318 Вызывает AITEST_EQUAL(TEXT("Case7: Float should be restored to C++ default 0.0f"), 0.0f, InstancedStruct.Get<FTestStructSimple>().Float)
323 Объявляет — FInstancedStruct InstancedStruct = FInstancedStruct::Make<FTestStructSimple>(50.0f);
325 Объявляет — TArray<uint8> Memory;
326 Объявляет — FMemoryWriter Writer(Memory);
327 Объявляет — FObjectAndNameAsStringProxyArchive WriterProxy(Writer, /*bInLoadIfFindFails*/false);
328 Вызывает AITEST_TRUE(TEXT("Case8: saving should succeed"), InstancedStruct.Serialize(WriterProxy, nullptr, nullptr))
330 Записывает в InstancedStruct.GetMutable<FTestStructSimple>().Float значение 0.0f
332 Объявляет — FMemoryReader Reader(Memory);
333 Объявляет — FObjectAndNameAsStringProxyArchive ReaderProxy(Reader, /*bInLoadIfFindFails*/true);
334 Вызывает AITEST_TRUE(TEXT("Case8: loading should succeed"), InstancedStruct.Serialize(ReaderProxy, nullptr, nullptr))
336 Вызывает AITEST_EQUAL(TEXT("Case8: Float should be restored to saved value 50.0f"), 50.0f, InstancedStruct.Get<FTestStructSimple>().Float)
347 Объявляет — const FInstancedStruct DefaultStruct = FInstancedStruct::Make<FTestStructSimpleBase>();
349 Объявляет — FInstancedStruct InstancedStruct = FInstancedStruct::Make<FTestStructSimpleNonZeroDefault>();
351 Объявляет — TArray<uint8> Memory;
352 Объявляет — FMemoryWriter Writer(Memory);
353 Объявляет — FObjectAndNameAsStringProxyArchive WriterProxy(Writer, /*bInLoadIfFindFails*/false);
354 Вызывает AITEST_TRUE(TEXT("Case9: saving should succeed"), InstancedStruct.Serialize(WriterProxy, FInstancedStruct::StaticStruct(), &DefaultStruct))
357 Записывает в InstancedStruct.GetMutable<FTestStructSimpleNonZeroDefault>().Float значение 0.0f
359 Объявляет — FMemoryReader Reader(Memory);
360 Объявляет — FObjectAndNameAsStringProxyArchive ReaderProxy(Reader, /*bInLoadIfFindFails*/true);
361 Вызывает AITEST_TRUE(TEXT("Case9: loading should succeed"), InstancedStruct.Serialize(ReaderProxy, FInstancedStruct::StaticStruct(), &DefaultStruct))
363 Вызывает AITEST_EQUAL(TEXT("Case9: subclass Float should be restored to its own default 100.0f, not out-of-bounds garbage"), 100.0f, InstancedStruct.Get<FTestStructSimpleNonZeroDefault>().Float)
370 Объявляет — const FInstancedStruct DefaultStruct = FInstancedStruct::Make<FTestStructSimpleBase>();
372 Объявляет — FInstancedStruct InstancedStruct = FInstancedStruct::Make<FTestStructSimpleNonZeroDefault>();
373 Записывает в InstancedStruct.GetMutable<FTestStructSimpleNonZeroDefault>().Float значение 50.0f
375 Объявляет — TArray<uint8> Memory;
376 Объявляет — FMemoryWriter Writer(Memory);
377 Объявляет — FObjectAndNameAsStringProxyArchive WriterProxy(Writer, /*bInLoadIfFindFails*/false);
378 Вызывает AITEST_TRUE(TEXT("Case10: saving should succeed"), InstancedStruct.Serialize(WriterProxy, FInstancedStruct::StaticStruct(), &DefaultStruct))
380 Записывает в InstancedStruct.GetMutable<FTestStructSimpleNonZeroDefault>().Float значение 0.0f
382 Объявляет — FMemoryReader Reader(Memory);
383 Объявляет — FObjectAndNameAsStringProxyArchive ReaderProxy(Reader, /*bInLoadIfFindFails*/true);
384 Вызывает AITEST_TRUE(TEXT("Case10: loading should succeed"), InstancedStruct.Serialize(ReaderProxy, FInstancedStruct::StaticStruct(), &DefaultStruct))
386 Вызывает AITEST_EQUAL(TEXT("Case10: subclass Float should be restored to saved value 50.0f"), 50.0f, InstancedStruct.Get<FTestStructSimpleNonZeroDefault>().Float)
389 Возвращает true
```

<a id="sym-967078"></a>

## FPropertyBagTest::FTest_CreatePropertyBag::InstantTest

Source/Developer/StructUtilsTestSuite/Private/PropertyBagTest.cpp, строка 17 · function

```
bool FPropertyBagTest::FTest_CreatePropertyBag::InstantTest()
```

AST · строки 17–55

```
19 Объявляет — static const FName IsHotName(TEXT("bIsHot"));
20 Объявляет — static const FName TemperatureName(TEXT("Temperature"));
21 Объявляет — static const FName CountName(TEXT("Count"));
22 Объявляет — static const FName UInt32Name(TEXT("Unsigned32"));
23 Объявляет — static const FName UInt64Name(TEXT("Unsigned64"));
25 Объявляет — FInstancedPropertyBag Bag;
27 Вызывает Bag.AddProperty(IsHotName, EPropertyBagPropertyType::Bool)
28 Вызывает AITEST_TRUE(TEXT("Should have bIsHot property"), Bag.FindPropertyDescByName(IsHotName) != nullptr)
29 Вызывает AITEST_TRUE(TEXT("Set bIsHot should succeed"), Bag.SetValueBool(IsHotName, true) == EPropertyBagResult::Success)
32 Вызывает Bag.AddProperties({ { TemperatureName, EPropertyBagPropertyType::Float }, { CountName, EPropertyBagPropertyType::Int32 }, { UInt32Name, EPropertyBagPropertyType::UInt32 }, { UInt64Name, EPropertyBagPropertyType::UInt64 } })
38 Вызывает AITEST_TRUE(TEXT("Set Temperature should succeed"), Bag.SetValueFloat(TemperatureName, 451.0f) == EPropertyBagResult::Success)
39 Вызывает AITEST_TRUE(TEXT("Set Count should succeed"), Bag.SetValueFloat(CountName, 42) == EPropertyBagResult::Success)
41 Вызывает AITEST_TRUE(TEXT("Set UInt32 should succeed"), Bag.SetValueUInt32(UInt32Name, MAX_uint32) == EPropertyBagResult::Success)
42 Вызывает AITEST_TRUE(TEXT("Set UInt64 should succeed"), Bag.SetValueUInt64(UInt64Name, MAX_uint64) == EPropertyBagResult::Success)
44 Вызывает AITEST_TRUE(TEXT("UInt32 value could not be retrieved"), Bag.GetValueUInt32(UInt32Name).HasError() == false)
45 Вызывает AITEST_TRUE(TEXT("UInt32 value not correct"), Bag.GetValueUInt32(UInt32Name).GetValue() == MAX_uint32)
47 Вызывает AITEST_TRUE(TEXT("UInt64 value could not be retrieved"), Bag.GetValueUInt64(UInt64Name).HasError() == false)
48 Вызывает AITEST_TRUE(TEXT("UInt64 value not correct"), Bag.GetValueUInt64(UInt64Name).GetValue() == MAX_uint64)
50 Вызывает Bag.RemovePropertyByName(IsHotName)
51 Вызывает AITEST_TRUE(TEXT("Should not have bIsHot property"), Bag.FindPropertyDescByName(IsHotName) == nullptr)
52 Вызывает AITEST_TRUE(TEXT("Set bIsHot should not succeed"), Bag.SetValueBool(IsHotName, true) != EPropertyBagResult::Success)
54 Возвращает true
```

<a id="sym-967079"></a>

## FPropertyBagTest::FTest_MovePropertyBag::InstantTest

Source/Developer/StructUtilsTestSuite/Private/PropertyBagTest.cpp, строка 61 · function

```
bool FPropertyBagTest::FTest_MovePropertyBag::InstantTest()
```

AST · строки 61–95

```
63 Объявляет — static const FName IsHotName(TEXT("bIsHot"));
64 Объявляет — static const FName TemperatureName(TEXT("Temperature"));
66 Объявляет — FInstancedPropertyBag Bag;
68 Вызывает Bag.AddProperty(IsHotName, EPropertyBagPropertyType::Bool)
69 Вызывает AITEST_TRUE(TEXT("Bag should have bIsHot property"), Bag.FindPropertyDescByName(IsHotName) != nullptr)
70 Вызывает AITEST_TRUE(TEXT("Bag set bIsHot should succeed"), Bag.SetValueBool(IsHotName, true) == EPropertyBagResult::Success)
72 Объявляет — FInstancedPropertyBag Bag2(Bag);
73 Вызывает Bag2.AddProperty(TemperatureName, EPropertyBagPropertyType::Float)
74 Вызывает AITEST_TRUE(TEXT("Bag should have bIsHot property"), Bag.FindPropertyDescByName(IsHotName) != nullptr)
75 Вызывает AITEST_TRUE(TEXT("Bag2 should have bIsHot property"), Bag2.FindPropertyDescByName(IsHotName) != nullptr)
76 Вызывает AITEST_TRUE(TEXT("Bag2 should have Temperature property"), Bag2.FindPropertyDescByName(TemperatureName) != nullptr)
78 Объявляет — FInstancedPropertyBag Bag3(MoveTemp(Bag));
79 Вызывает AITEST_TRUE(TEXT("Bag should not have bIsHot property"), Bag.FindPropertyDescByName(IsHotName) == nullptr)
80 Вызывает AITEST_TRUE(TEXT("Bag3 should have bIsHot property"), Bag3.FindPropertyDescByName(IsHotName) != nullptr)
82 Записывает в Bag значение Bag2
83 Вызывает AITEST_TRUE(TEXT("Bag should have bIsHot property"), Bag.FindPropertyDescByName(IsHotName) != nullptr)
84 Вызывает AITEST_TRUE(TEXT("Bag should have Temperature property"), Bag.FindPropertyDescByName(TemperatureName) != nullptr)
85 Вызывает AITEST_TRUE(TEXT("Bag2 should have bIsHot property"), Bag2.FindPropertyDescByName(IsHotName) != nullptr)
86 Вызывает AITEST_TRUE(TEXT("Bag2 should have Temperature property"), Bag2.FindPropertyDescByName(TemperatureName) != nullptr)
88 Записывает в Bag значение MoveTemp(Bag2)
89 Вызывает AITEST_TRUE(TEXT("Bag should have bIsHot property"), Bag.FindPropertyDescByName(IsHotName) != nullptr)
90 Вызывает AITEST_TRUE(TEXT("Bag should have Temperature property"), Bag.FindPropertyDescByName(TemperatureName) != nullptr)
91 Вызывает AITEST_TRUE(TEXT("Bag2 should not have bIsHot property"), Bag2.FindPropertyDescByName(IsHotName) == nullptr)
92 Вызывает AITEST_TRUE(TEXT("Bag2 should not have Temperature property"), Bag2.FindPropertyDescByName(TemperatureName) == nullptr)
94 Возвращает true
```

<a id="sym-967080"></a>

## FPropertyBagTest::FTest_MigrateProperty::InstantTest

Source/Developer/StructUtilsTestSuite/Private/PropertyBagTest.cpp, строка 101 · function

```
bool FPropertyBagTest::FTest_MigrateProperty::InstantTest()
```

AST · строки 101–131

```
103 Объявляет — static const FName TemperatureName(TEXT("Temperature"));
105 Объявляет — FInstancedPropertyBag Bag;
106 Вызывает Bag.AddProperty(TemperatureName, EPropertyBagPropertyType::Float)
107 Вызывает AITEST_TRUE(TEXT("Bag should have Temperature property"), Bag.FindPropertyDescByName(TemperatureName) != nullptr)
109 Объявляет — TValueOrError<float, EPropertyBagResult> FloatDefaultRes = Bag.GetValueFloat(TemperatureName);
110 Вызывает AITEST_TRUE(TEXT("Bag getting Temperature default value should succeed"), FloatDefaultRes.IsValid())
111 Вызывает AITEST_TRUE(TEXT("Bag Temperature default value should be 0"), FMath::IsNearlyEqual(FloatDefaultRes.GetValue(), 0.0f))
113 Вызывает AITEST_TRUE(TEXT("Bag set Temperature as float should succeed"), Bag.SetValueFloat(TemperatureName, 451.0f) == EPropertyBagResult::Success)
114 Объявляет — TValueOrError<float, EPropertyBagResult> FloatRes = Bag.GetValueFloat(TemperatureName);
115 Вызывает AITEST_TRUE(TEXT("Bag Temperature as float should be 451"), FloatRes.IsValid() && FMath::IsNearlyEqual(FloatRes.GetValue(), 451.0f))
117 Вызывает AITEST_TRUE(TEXT("Bag set Temperature as int should succeed"), Bag.SetValueInt32(TemperatureName, 451) == EPropertyBagResult::Success)
118 Записывает в FloatRes значение Bag.GetValueFloat(TemperatureName)
119 Вызывает AITEST_TRUE(TEXT("Bag Temperature as float should be 451"), FloatRes.IsValid() && FMath::IsNearlyEqual(FloatRes.GetValue(), 451.0f))
120 Объявляет — TValueOrError<int64, EPropertyBagResult> Int64Res = Bag.GetValueInt64(TemperatureName);
121 Вызывает AITEST_TRUE(TEXT("Bag Temperature as int64 should be 451"), Int64Res.IsValid() && Int64Res.GetValue() == 451)
123 Вызывает Bag.AddProperty(TemperatureName, EPropertyBagPropertyType::Int32)
124 Объявляет — const FPropertyBagPropertyDesc* TempDesc = Bag.FindPropertyDescByName(TemperatureName);
125 Вызывает AITEST_TRUE(TEXT("Temperature property should be int32"), TempDesc != nullptr && TempDesc->ValueType == EPropertyBagPropertyType::Int32)
127 Объявляет — TValueOrError<int32, EPropertyBagResult> Int32Res = Bag.GetValueInt32(TemperatureName);
128 Вызывает AITEST_TRUE(TEXT("Bag Temperature as int32 should be 451"), Int32Res.IsValid() && Int32Res.GetValue() == 451)
130 Возвращает true
```

<a id="sym-967081"></a>

## FPropertyBagTest::FTest_Object::InstantTest

Source/Developer/StructUtilsTestSuite/Private/PropertyBagTest.cpp, строка 137 · function

```
bool FPropertyBagTest::FTest_Object::InstantTest()
```

AST · строки 137–180

```
139 Объявляет — static const FName ObjectName(TEXT("Object"));
141 Объявляет — UBagTestObject1* Test1 = NewObject<UBagTestObject1>();
142 Объявляет — UBagTestObject2* Test2 = NewObject<UBagTestObject2>();
143 Объявляет — UBagTestObject1Derived* Test1Derived = NewObject<UBagTestObject1Derived>();
145 Объявляет — FInstancedPropertyBag Bag;
146 Вызывает Bag.AddProperty(ObjectName, EPropertyBagPropertyType::Object, UBagTestObject1::StaticClass())
147 Вызывает AITEST_TRUE(TEXT("Bag should have Object property"), Bag.FindPropertyDescByName(ObjectName) != nullptr)
149 Вызывает AITEST_TRUE(TEXT("Bag set Object to Test1Derived should succeed"), Bag.SetValueObject(ObjectName, Test1Derived) == EPropertyBagResult::Success)
150 Вызывает AITEST_FALSE(TEXT("Bag set Object to Test2 should fail"), Bag.SetValueObject(ObjectName, Test2) == EPropertyBagResult::Success)
151 Вызывает AITEST_TRUE(TEXT("Bag set Object to Test1 should succeed"), Bag.SetValueObject(ObjectName, Test1) == EPropertyBagResult::Success)
153 Объявляет — TValueOrError<UBagTestObject1*, EPropertyBagResult> Test1Res = Bag.GetValueObject<UBagTestObject1>(ObjectName);
154 Объявляет — TValueOrError<UBagTestObject1Derived*, EPropertyBagResult> Test1DerivedRes = Bag.GetValueObject<UBagTestObject1Derived>(ObjectName);
156 Вызывает AITEST_TRUE(TEXT("Bag get Object as Test1 should succeed"), Test1Res.IsValid())
157 Вызывает AITEST_FALSE(TEXT("Bag get Object as Test1Derived should fail"), Test1DerivedRes.IsValid())
160 Вызывает Bag.AddProperty(ObjectName, EPropertyBagPropertyType::SoftObject, UBagTestObject1::StaticClass())
161 Объявляет — TValueOrError<UBagTestObject1*, EPropertyBagResult> Test1Res2 = Bag.GetValueObject<UBagTestObject1>(ObjectName);
162 Вызывает AITEST_TRUE(TEXT("Bag get Object as Test1 should succeed after migration soft object"), Test1Res2.IsValid())
163 Вызывает AITEST_TRUE(TEXT("Bag get Object Test1 should be Test1 after migration soft object"), Test1Res2.GetValue() == Test1)
166 Вызывает Bag.AddProperty(ObjectName, EPropertyBagPropertyType::Object, UBagTestObject1::StaticClass())
167 Объявляет — TValueOrError<UBagTestObject1*, EPropertyBagResult> Test1Res3 = Bag.GetValueObject<UBagTestObject1>(ObjectName);
168 Вызывает AITEST_TRUE(TEXT("Bag get Object as Test1 should succeed after migration object"), Test1Res3.IsValid())
169 Вызывает AITEST_TRUE(TEXT("Bag get Object Test1 should be Test1 after migration object"), Test1Res3.GetValue() == Test1)
172 Вызывает Bag.AddProperty(ObjectName, EPropertyBagPropertyType::Object, UBagTestObject2::StaticClass())
173 Объявляет — TValueOrError<UBagTestObject1*, EPropertyBagResult> Test1Res4 = Bag.GetValueObject<UBagTestObject1>(ObjectName);
174 Объявляет — TValueOrError<UBagTestObject2*, EPropertyBagResult> Test2Res = Bag.GetValueObject<UBagTestObject2>(ObjectName);
175 Вызывает AITEST_FALSE(TEXT("Bag get Object as Test1 should fail after migration to test2"), Test1Res4.IsValid())
176 Вызывает AITEST_TRUE(TEXT("Bag get Object as Test1 should succeed after migration to test2"), Test2Res.IsValid())
177 Вызывает AITEST_TRUE(TEXT("Bag get Object Test2 should be null after migration to test2"), Test2Res.GetValue() == nullptr)
179 Возвращает true
```

<a id="sym-967082"></a>

## FPropertyBagTest::FTest_Struct::InstantTest

Source/Developer/StructUtilsTestSuite/Private/PropertyBagTest.cpp, строка 186 · function

```
bool FPropertyBagTest::FTest_Struct::InstantTest()
```

AST · строки 186–223

```
188 Объявляет — static const FName StructName(TEXT("Struct"));
190 Объявляет — FInstancedPropertyBag Bag;
191 Вызывает Bag.AddProperty(StructName, EPropertyBagPropertyType::Struct, FTestStructSimple::StaticStruct())
192 Вызывает AITEST_TRUE(TEXT("Bag should have Struct property"), Bag.FindPropertyDescByName(StructName) != nullptr)
194 Объявляет — FTestStructSimple Value;
195 Записывает в Value.Float значение 42.0f
197 Объявляет — FTestStructComplex Value2;
199 Вызывает AITEST_TRUE(TEXT("Bag set Struct as struct view should succeed"), Bag.SetValueStruct(StructName, FConstStructView::Make(Value)) == EPropertyBagResult::Success)
200 Вызывает AITEST_TRUE(TEXT("Bag set Struct with template should succeed"), Bag.SetValueStruct(StructName, Value) == EPropertyBagResult::Success)
201 Вызывает AITEST_FALSE(TEXT("Bag set Struct to complex as struct view should succeed"), Bag.SetValueStruct(StructName, FConstStructView::Make(Value2)) == EPropertyBagResult::Success)
202 Вызывает AITEST_FALSE(TEXT("Bag set Struct to complex  with template should succeed"), Bag.SetValueStruct(StructName, Value2) == EPropertyBagResult::Success)
204 Объявляет — TValueOrError<FStructView, EPropertyBagResult> Res1 = Bag.GetValueStruct(StructName);
205 Объявляет — TValueOrError<FTestStructSimple*, EPropertyBagResult> Res2 = Bag.GetValueStruct<FTestStructSimple>(StructName);
206 Объявляет — TValueOrError<FTestStructSimpleBase*, EPropertyBagResult> Res3 = Bag.GetValueStruct<FTestStructSimpleBase>(StructName);
207 Объявляет — TValueOrError<FTestStructComplex*, EPropertyBagResult> Res4 = Bag.GetValueStruct<FTestStructComplex>(StructName);
209 Вызывает AITEST_TRUE(TEXT("Bag get Struct as struct view should succeed"), Res1.IsValid())
210 Вызывает AITEST_TRUE(TEXT("Bag get Struct as simple should succeed"), Res2.IsValid())
211 Вызывает AITEST_TRUE(TEXT("Bag result value should be 42"), FMath::IsNearlyEqual(Res2.GetValue()->Float, 42.0f))
212 Вызывает AITEST_TRUE(TEXT("Bag get Struct as simple base should succeed"), Res3.IsValid())
213 Вызывает AITEST_FALSE(TEXT("Bag get Struct as complex should succeed"), Res4.IsValid())
215 Вызывает Bag.AddProperty(StructName, EPropertyBagPropertyType::Bool)
216 Объявляет — TValueOrError<FStructView, EPropertyBagResult> MigRes1 = Bag.GetValueStruct(StructName);
217 Объявляет — TValueOrError<FTestStructSimple*, EPropertyBagResult> MigRes2 = Bag.GetValueStruct<FTestStructSimple>(StructName);
219 Вызывает AITEST_FALSE(TEXT("Bag get Struct as struct view should fail after migration"), MigRes1.IsValid())
220 Вызывает AITEST_FALSE(TEXT("Bag get Struct as simple should succeed after migration"), MigRes2.IsValid())
222 Возвращает true
```

<a id="sym-967083"></a>

## FPropertyBagTest::FTest_Class::InstantTest

Source/Developer/StructUtilsTestSuite/Private/PropertyBagTest.cpp, строка 229 · function

```
bool FPropertyBagTest::FTest_Class::InstantTest()
```

AST · строки 229–246

```
231 Объявляет — static const FName ClassName(TEXT("Class"));
233 Объявляет — FInstancedPropertyBag Bag;
234 Вызывает Bag.AddProperty(ClassName, EPropertyBagPropertyType::Class, UBagTestObject1::StaticClass())
235 Вызывает AITEST_TRUE(TEXT("Bag should have Class property"), Bag.FindPropertyDescByName(ClassName) != nullptr)
237 Вызывает AITEST_TRUE(TEXT("Bag set Class to UBagTestObject1 should succeed"), Bag.SetValueClass(ClassName, UBagTestObject1::StaticClass()) == EPropertyBagResult::Success)
238 Вызывает AITEST_FALSE(TEXT("Bag set Class to UBagTestObject2 should fail"), Bag.SetValueClass(ClassName, UBagTestObject2::StaticClass()) == EPropertyBagResult::Success)
239 Вызывает AITEST_TRUE(TEXT("Bag set Class to UBagTestObject1Derived should succeed"), Bag.SetValueClass(ClassName, UBagTestObject1Derived::StaticClass()) == EPropertyBagResult::Success)
241 Объявляет — TValueOrError<UClass*, EPropertyBagResult> Res1 = Bag.GetValueClass(ClassName);
242 Вызывает AITEST_TRUE(TEXT("Bag get Class should succeed"), Res1.IsValid())
243 Вызывает AITEST_TRUE(TEXT("Bag Class result should be UBagTestObject1Derived"), Res1.GetValue() == UBagTestObject1Derived::StaticClass())
245 Возвращает true
```

<a id="sym-967084"></a>

## FPropertyBagTest::FTest_SubclassOf::InstantTest

Source/Developer/StructUtilsTestSuite/Private/PropertyBagTest.cpp, строка 252 · function

```
bool FPropertyBagTest::FTest_SubclassOf::InstantTest()
```

AST · строки 252–284

```
254 Объявляет — static const FName PropertyName = GET_MEMBER_NAME_CHECKED(FTestStructWithSubClassOf, ClassProperty);
255 Объявляет — const UScriptStruct& Struct = *FTestStructWithSubClassOf::StaticStruct();
256 Объявляет — const FClassProperty& Property = *CastFieldChecked<FClassProperty>(Struct.FindPropertyByName(PropertyName));
258 Объявляет — FInstancedPropertyBag Bag;
259 Вызывает Bag.AddProperty(PropertyName, &Property)
260 Объявляет — const FPropertyBagPropertyDesc* BagPropertyDesc = Bag.FindPropertyDescByName(PropertyName);
261 Вызывает AITEST_NOT_NULL(TEXT("Expecting to find inserted property"), BagPropertyDesc)
263 Ветка препроцессора — #if WITH_EDITOR // FPropertyBagPropertyDesc::MetaClass is in WITH_EDITORONLY_DATA
264   Вызывает AITEST_NOT_NULL(TEXT("Created bag property MetaClass pointer"), BagPropertyDesc->MetaClass.Get())
265   Вызывает AITEST_EQUAL(TEXT("Created bag property MetaClass type"), BagPropertyDesc->MetaClass->GetFName(), Property.MetaClass->GetFName())
268 Вызывает AITEST_NOT_NULL(TEXT("Created bag property ValueTypeObject pointer"), BagPropertyDesc->ValueTypeObject.Get())
269 Вызывает AITEST_EQUAL(TEXT("Created bag property ValueTypeObject type"), BagPropertyDesc->ValueTypeObject->GetFName(), Property.MetaClass->GetFName())
271 Объявляет — const FString ResultSuccess = UEnum::GetValueAsString(EPropertyBagResult::Success);
273 Объявляет — EPropertyBagResult SetResult = Bag.SetValueClass(PropertyName, UBagTestObject1::StaticClass());
274 Вызывает AITEST_EQUAL(TEXT("SetValueClass result for allowed class") , FStringView(UEnum::GetValueAsString(SetResult)) , FStringView(ResultSuccess))
278 Записывает в SetResult значение Bag.SetValueClass(PropertyName, UClass::StaticClass())
279 Вызывает AITEST_NOT_EQUAL(TEXT("SetValueClass result for non-allowed class") , FStringView(UEnum::GetValueAsString(SetResult)) , FStringView(ResultSuccess))
283 Возвращает true
```

<a id="sym-967085"></a>

## FPropertyBagTest::FTest_SoftClassPtr::InstantTest

Source/Developer/StructUtilsTestSuite/Private/PropertyBagTest.cpp, строка 290 · function

```
bool FPropertyBagTest::FTest_SoftClassPtr::InstantTest()
```

AST · строки 290–322

```
292 Объявляет — static const FName PropertyName = GET_MEMBER_NAME_CHECKED(FTestStructWithSubClassOf, SoftClassProperty);
293 Объявляет — const UScriptStruct& Struct = *FTestStructWithSubClassOf::StaticStruct();
294 Объявляет — const FSoftClassProperty& Property = *CastFieldChecked<FSoftClassProperty>(Struct.FindPropertyByName(PropertyName));
296 Объявляет — FInstancedPropertyBag Bag;
297 Вызывает Bag.AddProperty(PropertyName, &Property)
298 Объявляет — const FPropertyBagPropertyDesc* BagPropertyDesc = Bag.FindPropertyDescByName(PropertyName);
299 Вызывает AITEST_NOT_NULL(TEXT("Expecting to find inserted property"), BagPropertyDesc)
301 Ветка препроцессора — #if WITH_EDITOR // FPropertyBagPropertyDesc::MetaClass is in WITH_EDITORONLY_DATA
302   Вызывает AITEST_NOT_NULL(TEXT("Created bag property MetaClass pointer"), BagPropertyDesc->MetaClass.Get())
303   Вызывает AITEST_EQUAL(TEXT("Created bag property MetaClass type"), BagPropertyDesc->MetaClass->GetFName(), Property.MetaClass->GetFName())
306 Вызывает AITEST_NOT_NULL(TEXT("Created bag property ValueTypeObject pointer"), BagPropertyDesc->ValueTypeObject.Get())
307 Вызывает AITEST_EQUAL(TEXT("Created bag property ValueTypeObject type"), BagPropertyDesc->ValueTypeObject->GetFName(), Property.MetaClass->GetFName())
309 Объявляет — const FString ResultSuccess = UEnum::GetValueAsString(EPropertyBagResult::Success);
311 Объявляет — EPropertyBagResult SetResult = Bag.SetValueSoftPath(PropertyName, UBagTestObject1::StaticClass());
312 Вызывает AITEST_EQUAL(TEXT("SetValueSoftPath result for allowed class") , FStringView(UEnum::GetValueAsString(SetResult)) , FStringView(ResultSuccess))
316 Записывает в SetResult значение Bag.SetValueSoftPath(PropertyName, UClass::StaticClass())
317 Вызывает AITEST_NOT_EQUAL(TEXT("SetValueSoftPath result for non-allowed class") , FStringView(UEnum::GetValueAsString(SetResult)) , FStringView(ResultSuccess))
321 Возвращает true
```

<a id="sym-967086"></a>

## FPropertyBagTest::FTest_Enum::InstantTest

Source/Developer/StructUtilsTestSuite/Private/PropertyBagTest.cpp, строка 328 · function

```
bool FPropertyBagTest::FTest_Enum::InstantTest()
```

AST · строки 328–347

```
330 Объявляет — static const FName EnumName(TEXT("Enum"));
332 Объявляет — FInstancedPropertyBag Bag;
333 Вызывает Bag.AddProperty(EnumName, EPropertyBagPropertyType::Enum, StaticEnum<EPropertyBagTest1>())
334 Вызывает AITEST_TRUE(TEXT("Bag should have Enum property"), Bag.FindPropertyDescByName(EnumName) != nullptr)
336 Вызывает AITEST_TRUE(TEXT("Bag set Enum to Foo should succeed"), Bag.SetValueEnum(EnumName, EPropertyBagTest1::Foo) == EPropertyBagResult::Success)
337 Вызывает AITEST_FALSE(TEXT("Bag set Enum to Bongo should fail"), Bag.SetValueEnum(EnumName, EPropertyBagTest2::Bongo) == EPropertyBagResult::Success)
339 Объявляет — TValueOrError<EPropertyBagTest1, EPropertyBagResult> Res1 = Bag.GetValueEnum<EPropertyBagTest1>(EnumName);
340 Объявляет — TValueOrError<EPropertyBagTest2, EPropertyBagResult> Res2 = Bag.GetValueEnum<EPropertyBagTest2>(EnumName);
342 Вызывает AITEST_TRUE(TEXT("Bag get Enum should succeed"), Res1.IsValid())
343 Вызывает AITEST_TRUE(TEXT("Bag Enum result should be Byte"), Res1.GetValue() == EPropertyBagTest1::Foo)
344 Вызывает AITEST_FALSE(TEXT("Bag get Enum with different type should fail"), Res2.IsValid())
346 Возвращает true
```

<a id="sym-967087"></a>

## FPropertyBagTest::FTest_ContainerTypes::InstantTest

Source/Developer/StructUtilsTestSuite/Private/PropertyBagTest.cpp, строка 353 · function

```
bool FPropertyBagTest::FTest_ContainerTypes::InstantTest()
```

AST · строки 353–380

```
355 Объявляет — FPropertyBagContainerTypes Container = { EPropertyBagContainerType::None, EPropertyBagContainerType::None };
356 Вызывает AITEST_TRUE(TEXT("Invalid Num Containers after creation."), Container.Num() == 0)
357 Вызывает AITEST_TRUE(TEXT("Invalid First Container type after creation."), Container.GetFirstContainerType() == EPropertyBagContainerType::None)
359 Вызывает Container.Add(EPropertyBagContainerType::Array)
360 Вызывает AITEST_TRUE(TEXT("Invalid num containers"), Container.Num() == 1)
361 Вызывает AITEST_TRUE(TEXT("Invalid First Container type."), Container.GetFirstContainerType() == EPropertyBagContainerType::Array)
363 Вызывает Container.Add(EPropertyBagContainerType::Array)
364 Вызывает AITEST_TRUE(TEXT("Invalid num containers"), Container.Num() == 2)
366 Объявляет — const EPropertyBagContainerType HeadContainerType1 = Container.PopHead();
367 Вызывает AITEST_TRUE(TEXT("Invalid num containers"), Container.Num() == 1)
368 Вызывает AITEST_TRUE(TEXT("Invalid extracted head container 1"), HeadContainerType1 == EPropertyBagContainerType::Array)
369 Вызывает AITEST_TRUE(TEXT("Invalid first container type after removing Head 1"), Container.GetFirstContainerType() == EPropertyBagContainerType::Array)
371 Объявляет — const EPropertyBagContainerType HeadContainerType2 = Container.PopHead();
372 Вызывает AITEST_TRUE(TEXT("Invalid num containers"), Container.Num() == 0)
373 Вызывает AITEST_TRUE(TEXT("Invalid extracted head container 2"), HeadContainerType2 == EPropertyBagContainerType::Array)
374 Вызывает AITEST_TRUE(TEXT("Invalid first container type after removing Head 2"), Container.GetFirstContainerType() == EPropertyBagContainerType::None)
376 Вызывает Container.Add(EPropertyBagContainerType::None)
377 Вызывает AITEST_TRUE(TEXT("Adding None sould not change Num containers"), Container.Num() == 0)
379 Возвращает true
```

<a id="sym-967088"></a>

## FPropertyBagTest::FTest_NestedArray::InstantTest

Source/Developer/StructUtilsTestSuite/Private/PropertyBagTest.cpp, строка 386 · function

```
bool FPropertyBagTest::FTest_NestedArray::InstantTest()
```

AST · строки 386–483

```
388 Объявляет — static const FName NestedInt32ArrayPropName(TEXT("NestedInt32ArrayProp"));
389 Объявляет — static const TArray<TArray<int32>> NestedInt32ArrayTestValue = { { 1, 2, 3} };
391 Объявляет — FInstancedPropertyBag Bag;
395 Вызывает Bag.AddContainerProperty(NestedInt32ArrayPropName, { EPropertyBagContainerType::Array, EPropertyBagContainerType::Array }, EPropertyBagPropertyType::Int32, nullptr)
397 Вызывает AITEST_TRUE(TEXT("Missing Float Array property in the Bag."), Bag.FindPropertyDescByName(NestedInt32ArrayPropName) != nullptr)
402 Объявляет — TValueOrError<const FPropertyBagArrayRef, EPropertyBagResult> NestedInt32ArrayDefaultResult = Bag.GetArrayRef(NestedInt32ArrayPropName);
404 Вызывает AITEST_TRUE(TEXT("Bag getting Nested Int32 Array default value should succeed."), NestedInt32ArrayDefaultResult.IsValid())
406 Если (NestedInt32ArrayDefaultResult.IsValid())
408   Вызывает AITEST_TRUE(TEXT("Bag Nested Int32 Array default value incorrect size"), NestedInt32ArrayDefaultResult.GetValue().Num() == 0)
414 Объявляет — TValueOrError<FPropertyBagArrayRef, EPropertyBagResult> NestedInt32ArrayMutable = Bag.GetMutableArrayRef(NestedInt32ArrayPropName);
416 Вызывает AITEST_TRUE(TEXT("Getting PropertyBag Nested Int32 Array should succeed."), NestedInt32ArrayMutable.IsValid())
418 Объявляет — FPropertyBagArrayRef& PropertyBagArrayRef = NestedInt32ArrayMutable.GetValue();
420 Объявляет — const int32 NumArrays = NestedInt32ArrayTestValue.Num();
421 Вызывает PropertyBagArrayRef.AddValues(NumArrays)
423 Цикл — for (int32 n = 0; n < NumArrays; n++)
425   Объявляет — TValueOrError<FPropertyBagArrayRef, EPropertyBagResult> InnerArrayTestResult = PropertyBagArrayRef.GetMutableNestedArrayRef(n);
427   Вызывает AITEST_TRUE(TEXT("Getting PropertyBag Nested Inner Int32 Array should succeed."), InnerArrayTestResult.IsValid())
429   Объявляет — FPropertyBagArrayRef& InnerPropertyBagArrayRef = InnerArrayTestResult.GetValue();
431   Объявляет — const int32 NumElem = NestedInt32ArrayTestValue[n].Num();
432   Вызывает InnerPropertyBagArrayRef.AddUninitializedValues(NumElem)
434   Цикл — for (int32 i = 0; i < NumElem; i++)
436     Объявляет — const int32& value = NestedInt32ArrayTestValue[n][i];
438     Вызывает AITEST_TRUE(TEXT("Setting value to Nested Inner Array property failed."), InnerPropertyBagArrayRef.SetValueInt32(i, value) == EPropertyBagResult::Success)
445 Объявляет — TValueOrError<const FPropertyBagArrayRef, EPropertyBagResult> NestedInt32ArrayTestResult = Bag.GetArrayRef(NestedInt32ArrayPropName);
447 Вызывает AITEST_TRUE(TEXT("Getting PropertyBag Nested Int32 Array should succeed."), NestedInt32ArrayTestResult.IsValid())
449 Если (NestedInt32ArrayTestResult.IsValid())
451   Объявляет — const FPropertyBagArrayRef& NestedPropertyBagArrayRef = NestedInt32ArrayTestResult.GetValue();
453   Объявляет — const int32 NumArrays = NestedPropertyBagArrayRef.Num();
454   Объявляет — const int32 NumTestArrays = NestedInt32ArrayTestValue.Num();
456   Вызывает AITEST_TRUE(TEXT("Bag [%s] Nested Int32 Array Num value mismatch."), NumArrays == NumTestArrays)
458   Цикл — for (int32 n = 0; n < NumArrays; ++n)
460     Объявляет — TValueOrError<const FPropertyBagArrayRef, EPropertyBagResult> InnerArrayTestResult = NestedPropertyBagArrayRef.GetNestedArrayRef();
462     Вызывает AITEST_TRUE(TEXT("Getting PropertyBag Nested Inner Int32 Array should succeed."), InnerArrayTestResult.IsValid())
464     Объявляет — const FPropertyBagArrayRef& PropertyBagArrayRef = InnerArrayTestResult.GetValue();
466     Объявляет — const int32 NumElem = InnerArrayTestResult.GetValue().Num();
467     Цикл — for (int32 i = 0; i < NumElem; i++)
469       Объявляет — const TValueOrError<int32, EPropertyBagResult> Int32Res = PropertyBagArrayRef.GetValueInt32(i);
471       Вызывает AITEST_TRUE(TEXT("Getting Nested Array Element should succeed."), Int32Res.IsValid())
473       Если (Int32Res.IsValid())
475         Вызывает AITEST_TRUE(TEXT("Nested Arrauy test value mismatch."), Int32Res.GetValue() == NestedInt32ArrayTestValue[n][i])
482 Возвращает true
```

<a id="sym-967089"></a>

## FPropertyBagTest::FTest_GC::InstantTest

Source/Developer/StructUtilsTestSuite/Private/PropertyBagTest.cpp, строка 489 · function

```
bool FPropertyBagTest::FTest_GC::InstantTest()
```

AST · строки 489–521

```
491 Объявляет — static const FName EnumName(TEXT("Enum"));
493 Объявляет — UTestObjectWithPropertyBag* Obj = NewObject<UTestObjectWithPropertyBag>();
494 Вызывает Obj->Bag.AddProperty(EnumName, EPropertyBagPropertyType::Enum, StaticEnum<EPropertyBagTest1>())
496 Объявляет — const UPropertyBag* BagStruct = Obj->Bag.GetPropertyBagStruct();
497 Вызывает check(BagStruct)
499 Объявляет — const FString BagStructName = BagStruct->GetName();
500 Объявляет — const FString ObjName = Obj->GetName();
503 Записывает в Obj значение nullptr
504 Вызывает CollectGarbage(GARBAGE_COLLECTION_KEEPFLAGS)
507 Объявляет — const UPropertyBag* ExistingObj = FindObject<UPropertyBag>(GetTransientPackage(), *ObjName);
508 Объявляет — UPropertyBag* ExistingBagStruct1 = FindObject<UPropertyBag>(GetTransientPackage(), *BagStructName);
510 Вызывает AITEST_NULL(TEXT("Obj should have been released"), ExistingObj)
511 Вызывает AITEST_NOT_NULL(TEXT("Bag struct should exists after Obj released"), ExistingBagStruct1)
514 Вызывает ExistingBagStruct1->ClearFlags(RF_Standalone)
515 Вызывает CollectGarbage(GARBAGE_COLLECTION_KEEPFLAGS)
517 Объявляет — const UPropertyBag* ExistingBagStruct2 = FindObject<UPropertyBag>(GetTransientPackage(), *BagStructName);
518 Вызывает AITEST_NULL(TEXT("Bag struct should not exists after second GC"), ExistingBagStruct2)
520 Возвращает true
```

<a id="sym-967090"></a>

## FPropertyBagTest::FTest_Arrays::InstantTest

Source/Developer/StructUtilsTestSuite/Private/PropertyBagTest.cpp, строка 527 · function

```
bool FPropertyBagTest::FTest_Arrays::InstantTest()
```

AST · строки 527–562

```
529 Объявляет — static const FName FloatArrayName(TEXT("FloatArray"));
531 Объявляет — FInstancedPropertyBag Bag;
532 Вызывает Bag.AddProperties({ { FloatArrayName, EPropertyBagContainerType::Array, EPropertyBagPropertyType::Float }, })
536 Объявляет — TValueOrError<const FPropertyBagArrayRef, EPropertyBagResult> FloatArrayRes = Bag.GetArrayRef(FloatArrayName);
537 Вызывает AITEST_TRUE(TEXT("Get float array should succeed"), FloatArrayRes.IsValid())
539 Объявляет — FPropertyBagArrayRef FloatArray = FloatArrayRes.GetValue();
540 Объявляет — const int32 FloatIndex = FloatArray.AddValue();
541 Вызывает AITEST_TRUE(TEXT("Float array should have 1 item"), FloatArray.Num() == 1)
543 Объявляет — const TValueOrError<float, EPropertyBagResult> GetDefaultFloatRes = FloatArray.GetValueFloat(FloatIndex);
544 Вызывает AITEST_TRUE(TEXT("Get float should succeed immediately after add"), GetDefaultFloatRes.IsValid())
545 Вызывает AITEST_TRUE(TEXT("Default value for Float should be 0.0f"), FMath::IsNearlyEqual(GetDefaultFloatRes.GetValue(), 0.0f))
547 Объявляет — const EPropertyBagResult SetFloatRes = FloatArray.SetValueFloat(FloatIndex, 123.0f);
548 Вызывает AITEST_TRUE(TEXT("Set float should succeed"), SetFloatRes == EPropertyBagResult::Success)
550 Объявляет — const TValueOrError<float, EPropertyBagResult> GetFloatRes = FloatArray.GetValueFloat(FloatIndex);
551 Вызывает AITEST_TRUE(TEXT("Get float should succeed"), GetFloatRes.IsValid())
552 Вызывает AITEST_TRUE(TEXT("Float value should be 123.0f"), FMath::IsNearlyEqual(GetFloatRes.GetValue(), 123.0f))
554 Объявляет — const TValueOrError<float, EPropertyBagResult> GetFloatOOBRes = FloatArray.GetValueFloat(42);
555 Вызывает AITEST_FALSE(TEXT("Get float out of bounds should not succeed"), GetFloatOOBRes.IsValid())
556 Вызывает AITEST_TRUE(TEXT("Error should be our of bounds"), GetFloatOOBRes.GetError() == EPropertyBagResult::OutOfBounds)
558 Объявляет — const EPropertyBagResult SetFloatOOBRes = FloatArray.SetValueFloat(-1, 0.0);
559 Вызывает AITEST_TRUE(TEXT("Set float out of bounds should return out of bounds"), SetFloatOOBRes == EPropertyBagResult::OutOfBounds)
561 Возвращает true
```

<a id="sym-967091"></a>

## FPropertyBagTest::FTest_Sets::InstantTest

Source/Developer/StructUtilsTestSuite/Private/PropertyBagTest.cpp, строка 568 · function

```
bool FPropertyBagTest::FTest_Sets::InstantTest()
```

AST · строки 568–697

```
570 Объявляет — static const FName FloatSetName(TEXT("FloatSet"));
571 Объявляет — static const FName EnumSetName(TEXT("EnumSet"));
572 Объявляет — static const FName StructSetName(TEXT("StructSet"));
573 Объявляет — static const FName ObjectSetName(TEXT("ObjectSet"));
574 Объявляет — static const FName ClassSetName(TEXT("ClassSet"));
576 Объявляет — FInstancedPropertyBag Bag;
577 Вызывает Bag.AddProperties({ { FloatSetName, EPropertyBagContainerType::Set, EPropertyBagPropertyType::Float }, { EnumSetName, EPropertyBagContainerType::Set, EPropertyBagPropertyType::Enum, StaticEnum<EPropertyBagTest1>() }, { StructSetName, EPropertyBagContainerType::Set, EPropertyBagPropertyType::Struct, FTestStructHashable1::StaticStruct()}, { ObjectSetName, EPropertyBagContainerType::Set, EPropertyBagPropertyType::Object, UBagTestObject1::StaticClass()}, { ClassSetName, EPropertyBagContainerType::Set, EPropertyBagPropertyType::Class, UBagTestObject1::StaticClass()} })
586 Объявляет — TValueOrError<const FPropertyBagSetRef, EPropertyBagResult> FloatSetRes = Bag.GetSetRef(FloatSetName);
587 Вызывает AITEST_TRUE(TEXT("Bag should have float set"), FloatSetRes.IsValid())
589 Объявляет — FPropertyBagSetRef FloatSet = FloatSetRes.GetValue();
590 Объявляет — float FloatValue1 = 1.f;
591 Объявляет — TValueOrError<bool, EPropertyBagResult> EmptySetContainsResult = FloatSet.Contains(FloatValue1);
592 Вызывает AITEST_TRUE(TEXT("Float set contain result should have value"), EmptySetContainsResult.HasValue())
593 Вызывает AITEST_EQUAL(TEXT("Float set contain result should be false"), EmptySetContainsResult.GetValue(), false)
595 Объявляет — const EPropertyBagResult SetFloatRes = FloatSet.AddValueFloat(FloatValue1);
596 Вызывает AITEST_EQUAL(TEXT("Float set should have 1 item"), FloatSet.Num(), 1)
597 Вызывает AITEST_EQUAL(TEXT("Set float should succeed"), SetFloatRes, EPropertyBagResult::Success)
599 Объявляет — TValueOrError<bool, EPropertyBagResult> FilledSetContainsResult = FloatSet.Contains(FloatValue1);
600 Вызывает AITEST_TRUE(TEXT("Float set contain result should have value"), FilledSetContainsResult.HasValue())
601 Вызывает AITEST_EQUAL(TEXT("Float set contain result should be true"), FilledSetContainsResult.GetValue(), true)
603 Объявляет — const float FloatValue2 = 2.f;
604 Объявляет — const EPropertyBagResult NewSetFloatRes = FloatSet.AddValueFloat(FloatValue2);
605 Вызывает AITEST_TRUE(TEXT("Setting a new float value should succeed"), NewSetFloatRes == EPropertyBagResult::Success)
606 Вызывает AITEST_EQUAL(TEXT("Float set should have 2 items"), FloatSet.Num(), 2)
608 Объявляет — const float FloatValue3 = 3.f;
609 Объявляет — TValueOrError<bool, EPropertyBagResult> ContainsUnknownResult = FloatSet.Contains(FloatValue3);
610 Вызывает AITEST_EQUAL(TEXT("Calling Contains with a value not stored in the set should return false"), ContainsUnknownResult.GetValue(), false)
612 Объявляет — EPropertyBagResult RemoveUnknownResult = FloatSet.Remove(FloatValue3);
613 Вызывает AITEST_EQUAL(TEXT("Calling Remove with a value not stored in the set should return a property not found error"), RemoveUnknownResult, EPropertyBagResult::PropertyNotFound)
614 Вызывает AITEST_EQUAL(TEXT("Float set should still 2 items after failed removal"), FloatSet.Num(), 2)
616 Объявляет — const EPropertyBagResult AddExistingFloatRes = FloatSet.AddValueFloat(FloatValue2);
617 Вызывает AITEST_EQUAL(TEXT("Setting an existing element to a value already present in the set should return a duplicated value error"), AddExistingFloatRes, EPropertyBagResult::DuplicatedValue)
619 Объявляет — EPropertyBagResult RemoveKnownResult = FloatSet.Remove(FloatValue2);
620 Вызывает AITEST_EQUAL(TEXT("Removing an element in the set should result in success"), RemoveKnownResult, EPropertyBagResult::Success)
621 Вызывает AITEST_EQUAL(TEXT("Float set should have 1 item after successfull removal"), FloatSet.Num(), 1)
623 Объявляет — const int32 IntValue = 3;
624 Объявляет — const EPropertyBagResult SetIntRes = FloatSet.AddValueInt32(IntValue);
625 Вызывает AITEST_EQUAL(TEXT("Setting a signed integer on a float set should succeed"), SetIntRes, EPropertyBagResult::Success)
626 Вызывает AITEST_TRUE(TEXT("Float set should contain the new int value"), FloatSet.Contains(IntValue).GetValue())
628 Объявляет — const uint32 UIntValue = 4;
629 Объявляет — const EPropertyBagResult SetUIntRes = FloatSet.AddValueUInt32(UIntValue);
630 Вызывает AITEST_EQUAL(TEXT("Setting an unsigned integer on a float set should succeed"), SetUIntRes, EPropertyBagResult::Success)
631 Вызывает AITEST_TRUE(TEXT("Float set should contain the new uint value"), FloatSet.Contains(UIntValue).GetValue())
633 Объявляет — const FString TestString = TEXT("TestString");
634 Объявляет — const EPropertyBagResult SetStringResult = FloatSet.AddValueString(TestString);
635 Вызывает AITEST_NOT_EQUAL(TEXT("Setting a string on a float set should not succeed"), SetStringResult, EPropertyBagResult::Success)
636 Вызывает AITEST_FALSE(TEXT("Float set should not contain the new string value"), FloatSet.Contains(TestString).GetValue())
639 Объявляет — TValueOrError<const FPropertyBagSetRef, EPropertyBagResult> EnumSetRes = Bag.GetSetRef(EnumSetName);
640 Вызывает AITEST_TRUE(TEXT("Bag should have Enum set property"), EnumSetRes.IsValid())
641 Объявляет — FPropertyBagSetRef EnumSet = EnumSetRes.GetValue();
643 Вызывает AITEST_EQUAL(TEXT("Adding enum value to set should succeed"), EnumSet.AddValueEnum(EPropertyBagTest1::Foo), EPropertyBagResult::Success)
644 Вызывает AITEST_TRUE(TEXT("We should be able to find the enum value we just added"), EnumSet.Contains(EPropertyBagTest1::Foo).GetValue())
645 Вызывает AITEST_EQUAL(TEXT("Adding a different enum value to set should succeed"), EnumSet.AddValueEnum(EPropertyBagTest1::Bar), EPropertyBagResult::Success)
646 Вызывает AITEST_EQUAL(TEXT("Adding an already store enum value should return a duplicated value error"), EnumSet.AddValueEnum(EPropertyBagTest1::Bar), EPropertyBagResult::DuplicatedValue)
647 Вызывает AITEST_EQUAL(TEXT("Adding value from a different enum type to set should return a type mismatch error"), EnumSet.AddValueEnum(EPropertyBagTest2::Bongo), EPropertyBagResult::TypeMismatch)
648 Вызывает AITEST_EQUAL(TEXT("Adding a non enum value to an enum set should return a type mismatch error"), EnumSet.AddValueInt32(1), EPropertyBagResult::TypeMismatch)
651 Объявляет — TValueOrError<const FPropertyBagSetRef, EPropertyBagResult> StructSetRes = Bag.GetSetRef(StructSetName);
652 Вызывает AITEST_TRUE(TEXT("Bag should have Struct set property"), StructSetRes.IsValid())
653 Объявляет — FPropertyBagSetRef StructSet = StructSetRes.GetValue();
655 Объявляет — FTestStructHashable1 TestStructInstance1;
656 Записывает в TestStructInstance1.Float значение 1.0f
658 Объявляет — FTestStructHashable1 TestStructInstance2;
659 Записывает в TestStructInstance2.Float значение 2.0f
661 Объявляет — FTestStructComplex ComplexStructInstance;
663 Вызывает AITEST_EQUAL(TEXT("Adding struct value to set should succeed"), StructSet.AddValueStruct(FConstStructView::Make(TestStructInstance1)), EPropertyBagResult::Success)
664 Вызывает AITEST_TRUE(TEXT("We should be able to find the struct we just added"), StructSet.Contains(FConstStructView::Make(TestStructInstance1).GetMemory()).GetValue())
665 Вызывает AITEST_EQUAL(TEXT("Adding a different struct value to set should succeed"), StructSet.AddValueStruct(FConstStructView::Make(TestStructInstance2)), EPropertyBagResult::Success)
666 Вызывает AITEST_EQUAL(TEXT("Adding the same struct value to set should return a duplicated value error"), StructSet.AddValueStruct(FConstStructView::Make(TestStructInstance2)), EPropertyBagResult::DuplicatedValue)
667 Вызывает AITEST_EQUAL(TEXT("Adding a different struct type should return a type mismatch error"), StructSet.AddValueStruct(FConstStructView::Make(ComplexStructInstance)), EPropertyBagResult::TypeMismatch)
668 Вызывает AITEST_EQUAL(TEXT("Adding a non struct type to a struct set should return a type mismatch error"), StructSet.AddValueInt32(1), EPropertyBagResult::TypeMismatch)
671 Объявляет — UBagTestObject1* TestObject1_Instance1 = NewObject<UBagTestObject1>();
672 Объявляет — UBagTestObject1* TestObject1_Instance2 = NewObject<UBagTestObject1>();
673 Объявляет — UBagTestObject2* TestObject2 = NewObject<UBagTestObject2>();
674 Объявляет — UBagTestObject1Derived* TestObject1Derived = NewObject<UBagTestObject1Derived>();
676 Объявляет — TValueOrError<const FPropertyBagSetRef, EPropertyBagResult> ObjectSetRes = Bag.GetSetRef(ObjectSetName);
677 Вызывает AITEST_TRUE(TEXT("Bag should have Object set property"), ObjectSetRes.IsValid())
678 Объявляет — FPropertyBagSetRef ObjectSet = ObjectSetRes.GetValue();
680 Вызывает AITEST_EQUAL(TEXT("Adding a TestObject1 type instance to set should succeed"), ObjectSet.AddValueObject(TestObject1_Instance1), EPropertyBagResult::Success)
681 Вызывает AITEST_TRUE(TEXT("We should be able to find the object we just added"), ObjectSet.Contains(TestObject1_Instance1).GetValue())
682 Вызывает AITEST_EQUAL(TEXT("Adding a second instance of type TestObject1 to set should succeed"), ObjectSet.AddValueObject(TestObject1_Instance2), EPropertyBagResult::Success)
683 Вызывает AITEST_EQUAL(TEXT("Adding an object type derived from TestObject1 to set should succeed"), ObjectSet.AddValueObject(TestObject1Derived), EPropertyBagResult::Success)
684 Вызывает AITEST_EQUAL(TEXT("Adding a TestObject2 type instance to a TestObject1 type set should return a type mismatch error"), ObjectSet.AddValueObject(TestObject2), EPropertyBagResult::TypeMismatch)
687 Объявляет — TValueOrError<const FPropertyBagSetRef, EPropertyBagResult> ClassSetRes = Bag.GetSetRef(ClassSetName);
688 Вызывает AITEST_TRUE(TEXT("Bag should have Object set property"), ClassSetRes.IsValid())
689 Объявляет — FPropertyBagSetRef ClassSet = ClassSetRes.GetValue();
691 Вызывает AITEST_EQUAL(TEXT("Adding a class to a class set should succeed"), ClassSet.AddValueClass(UBagTestObject1::StaticClass()), EPropertyBagResult::Success)
692 Вызывает AITEST_TRUE(TEXT("We should be able to find the class we just added"), ClassSet.Contains(UBagTestObject1::StaticClass()).GetValue())
693 Вызывает AITEST_EQUAL(TEXT("Adding a different type to a class set should return a type mismatch error"), ClassSet.AddValueClass(UBagTestObject2::StaticClass()), EPropertyBagResult::TypeMismatch)
694 Вызывает AITEST_EQUAL(TEXT("Adding a derived class type to a class set should succeed"), ClassSet.AddValueClass(UBagTestObject1Derived::StaticClass()), EPropertyBagResult::Success)
696 Возвращает true
```

<a id="sym-967092"></a>

## FPropertyBagTest::FTest_Maps::InstantTest

Source/Developer/StructUtilsTestSuite/Private/PropertyBagTest.cpp, строка 703 · function

```
bool FPropertyBagTest::FTest_Maps::InstantTest()
```

AST · строки 703–1244

```
705 Объявляет — static const FName NameToFloatMapName(TEXT("NameToFloatMap"));
706 Объявляет — static const FName EnumToStructMapName(TEXT("EnumToStructMap"));
707 Объявляет — static const FName StringToObjectMapName(TEXT("StringToObjectMap"));
708 Объявляет — static const FName ClassToTextMapName(TEXT("ClassToTextMap"));
709 Объявляет — static const FName IntToSoftObjectMapName(TEXT("IntToSoftObjectMap"));
710 Объявляет — static const FName SoftClassToSoftObjectMapName(TEXT("SoftClassToSoftObjectMap"));
711 Объявляет — static const FName StructToSoftClassMapName(TEXT("StructToSoftClassMap"));
712 Объявляет — static const FName VectorToClassMapName(TEXT("VectorToClassMap"));
714 Объявляет — FInstancedPropertyBag Bag;
715 Объявляет — EPropertyBagAlterationResult AlterationResult = Bag.AddProperties({ { NameToFloatMapName, EPropertyBagContainerType::Map, EPropertyBagPropertyType::Float, nullptr, CPF_Edit, EPropertyBagPropertyType::Name }, { EnumToStructMapName, EPropertyBagContainerType::Map, EPropertyBagPropertyType::Struct, FTestStructHashable1::StaticStruct(), CPF_Edit, EPropertyBagPropertyType::Enum, StaticEnum<EPropertyBagTest1>() }, { StringToObjectMapName, EPropertyBagContainerType::Map, EPropertyBagPropertyType::Object, UBagTestObject1::StaticClass(), CPF_Edit, EPropertyBagPropertyType::String }, { ClassToTextMapName, EPropertyBagContainerType::Map, EPropertyBagPropertyType::Text, nullptr, CPF_Edit, EPropertyBagPropertyType::Class, UBagTestObject1::StaticClass() }, { IntToSoftObjectMapName, EPropertyBagContainerType::Map, EPropertyBagPropertyType::SoftObject, UBagTestObject1::StaticClass(), CPF_Edit, EPropertyBagPropertyType::Int32 }, { SoftClassToSoftObjectMapName, EPropertyBagContainerType::Map, EPropertyBagPropertyType::SoftObject, UBagTestObject1::StaticClass(), CPF_Edit, EPropertyBagPropertyType::SoftClass, UBagTestObject2::StaticClass() }, { StructToSoftClassMapName, EPropertyBagContainerType::Map, EPropertyBagPropertyType::SoftClass, UBagTestObject1::StaticClass(), CPF_Edit, EPropertyBagPropertyType::Struct, FTestStructHashable1::StaticStruct() }, });
724 Вызывает AITEST_EQUAL(TEXT("Bag.AddProperties should succeed"), AlterationResult, EPropertyBagAlterationResult::Success)
727 Записывает в AlterationResult значение Bag.AddMapProperty(VectorToClassMapName, EPropertyBagPropertyType::Struct, EPropertyBagPropertyType::Class, TBaseStructure<FVector>::Get(), UBagTestObject1::StaticClass())
728 Вызывает AITEST_EQUAL(TEXT("Bag.AddMapProperty should succeed"), AlterationResult, EPropertyBagAlterationResult::Success)
732 Записывает в AlterationResult значение Bag.AddMapProperty(FName("BoolKeyTypeIsNotHashable"), EPropertyBagPropertyType::Bool, EPropertyBagPropertyType::Struct, nullptr, FTestStructHashable1::StaticStruct())
733 Вызывает AITEST_EQUAL(TEXT("Bag.AddMapProperty should fail with PropertyKeyTypeNotHashable for Bool KeyType"), AlterationResult, EPropertyBagAlterationResult::PropertyKeyTypeNotHashable)
735 Записывает в AlterationResult значение Bag.AddMapProperty(FName("TextKeyTypeIsNotHashable"), EPropertyBagPropertyType::Text, EPropertyBagPropertyType::Struct, nullptr, FTestStructHashable1::StaticStruct())
736 Вызывает AITEST_EQUAL(TEXT("Bag.AddMapProperty should fail with PropertyKeyTypeNotHashable for Text KeyType"), AlterationResult, EPropertyBagAlterationResult::PropertyKeyTypeNotHashable)
738 Записывает в AlterationResult значение Bag.AddMapProperty(FName("RotatorKeyTypeIsNotHashable"), EPropertyBagPropertyType::Struct, EPropertyBagPropertyType::Struct, TBaseStructure<FRotator>::Get(), FTestStructHashable1::StaticStruct())
739 Вызывает AITEST_EQUAL(TEXT("Bag.AddMapProperty should fail with PropertyKeyTypeNotHashable for FRotator KeyType"), AlterationResult, EPropertyBagAlterationResult::PropertyKeyTypeNotHashable)
744 Объявляет — TValueOrError<const FPropertyBagMapRef, EPropertyBagResult> GetMapResult = Bag.GetMapRef(NameToFloatMapName);
745 Вызывает AITEST_TRUE(TEXT("Bag should have map: Name->Float"), GetMapResult.IsValid())
747 Объявляет — FPropertyBagMapRef NameToFloatMap = GetMapResult.GetValue();
748 Вызывает AITEST_EQUAL(TEXT("NameToFloatMap should be empty"), NameToFloatMap.Num(), 0)
750 Объявляет — TValueOrError<bool, EPropertyBagResult> ContainsResult = NameToFloatMap.Contains(FName("NotGonnaFindIt"));
751 Вызывает AITEST_TRUE(TEXT("NameToFloatMap.Contains result should have value"), ContainsResult.HasValue())
752 Вызывает AITEST_EQUAL(TEXT("NameToFloatMap.Contains result should be false"), ContainsResult.GetValue(), false)
754 Записывает в ContainsResult значение NameToFloatMap.Contains(42)
755 Вызывает AITEST_TRUE(TEXT("NameToFloatMap.Contains result should have error"), ContainsResult.HasError())
756 Вызывает AITEST_EQUAL(TEXT("NameToFloatMap.Contains result should be TypeMismatch"), ContainsResult.GetError(), EPropertyBagResult::TypeMismatch)
758 Объявляет — EPropertyBagResult AddResult = NameToFloatMap.Add(FName("PI"), 3.14f);
759 Вызывает AITEST_EQUAL(TEXT("NameToFloatMap.Add should succeed"), AddResult, EPropertyBagResult::Success)
760 Вызывает AITEST_EQUAL(TEXT("NameToFloatMap should have 1 pair"), NameToFloatMap.Num(), 1)
762 Записывает в AddResult значение NameToFloatMap.Add(FName("Wrong"), FName("Type"))
763 Вызывает AITEST_EQUAL(TEXT("NameToFloatMap.Add should fail with TypeMismatch"), AddResult, EPropertyBagResult::TypeMismatch)
764 Вызывает AITEST_EQUAL(TEXT("NameToFloatMap should have 1 pair"), NameToFloatMap.Num(), 1)
766 Записывает в AddResult значение NameToFloatMap.Add(FName("PI"), 3.14159f)
767 Вызывает AITEST_EQUAL(TEXT("NameToFloatMap.Add should succeed"), AddResult, EPropertyBagResult::Success)
768 Вызывает AITEST_EQUAL(TEXT("NameToFloatMap should have 1 pair"), NameToFloatMap.Num(), 1)
770 Записывает в AddResult значение NameToFloatMap.Add(FName("Answer"), 42.f)
771 Вызывает AITEST_EQUAL(TEXT("NameToFloatMap.Add should succeed"), AddResult, EPropertyBagResult::Success)
772 Вызывает AITEST_EQUAL(TEXT("NameToFloatMap should have 2 pairs"), NameToFloatMap.Num(), 2)
774 Записывает в ContainsResult значение NameToFloatMap.Contains(FName("Answer"))
775 Вызывает AITEST_TRUE(TEXT("NameToFloatMap.Contains result should have value"), ContainsResult.HasValue())
776 Вызывает AITEST_EQUAL(TEXT("NameToFloatMap.Contains result should be true"), ContainsResult.GetValue(), true)
778 Объявляет — TValueOrError<float, EPropertyBagResult> FindResult = NameToFloatMap.Find<FName, float>(FName("PI"));
779 Вызывает AITEST_TRUE(TEXT("NameToFloatMap.Find result should have value"), FindResult.HasValue())
780 Вызывает AITEST_EQUAL(TEXT("NameToFloatMap.Find result should be expected value"), FindResult.GetValue(), 3.14159f)
782 Записывает в FindResult значение NameToFloatMap.Find<FName, float>(FName("NotGonnaFindIt"))
783 Вызывает AITEST_TRUE(TEXT("NameToFloatMap.Find result should have error"), FindResult.HasError())
784 Вызывает AITEST_EQUAL(TEXT("NameToFloatMap.Find result should be PropertyNotFound"), FindResult.GetError(), EPropertyBagResult::PropertyNotFound)
786 Объявляет — EPropertyBagResult RemoveResult = NameToFloatMap.Remove(FName("Answer"));
787 Вызывает AITEST_EQUAL(TEXT("NameToFloatMap.Remove should succeed"), RemoveResult, EPropertyBagResult::Success)
788 Вызывает AITEST_EQUAL(TEXT("NameToFloatMap should have 1 pair"), NameToFloatMap.Num(), 1)
790 Записывает в ContainsResult значение NameToFloatMap.Contains(FName("Answer"))
791 Вызывает AITEST_TRUE(TEXT("NameToFloatMap.Contains result should have value"), ContainsResult.HasValue())
792 Вызывает AITEST_EQUAL(TEXT("NameToFloatMap.Contains result should be false"), ContainsResult.GetValue(), false)
794 Вызывает NameToFloatMap.Empty()
795 Вызывает AITEST_EQUAL(TEXT("NameToFloatMap should be empty"), NameToFloatMap.Num(), 0)
797 Записывает в ContainsResult значение NameToFloatMap.Contains(FName("PI"))
798 Вызывает AITEST_TRUE(TEXT("NameToFloatMap.Contains result should have value"), ContainsResult.HasValue())
799 Вызывает AITEST_EQUAL(TEXT("NameToFloatMap.Contains result should be false"), ContainsResult.GetValue(), false)
804 Объявляет — TValueOrError<const FPropertyBagMapRef, EPropertyBagResult> GetMapResult = Bag.GetMapRef(EnumToStructMapName);
805 Вызывает AITEST_TRUE(TEXT("Bag should have map: Enum->Struct"), GetMapResult.IsValid())
807 Объявляет — FPropertyBagMapRef EnumToStructMap = GetMapResult.GetValue();
808 Вызывает AITEST_EQUAL(TEXT("EnumToStructMap should be empty"), EnumToStructMap.Num(), 0)
810 Объявляет — TValueOrError<bool, EPropertyBagResult> ContainsResult = EnumToStructMap.Contains(EPropertyBagTest1::Foo);
811 Вызывает AITEST_TRUE(TEXT("EnumToStructMap.Contains result should have value"), ContainsResult.HasValue())
812 Вызывает AITEST_EQUAL(TEXT("EnumToStructMap.Contains result should be false"), ContainsResult.GetValue(), false)
814 Записывает в ContainsResult значение EnumToStructMap.Contains(EPropertyBagTest2::Bingo)
815 Вызывает AITEST_TRUE(TEXT("EnumToStructMap.Contains result should have error"), ContainsResult.HasError())
816 Вызывает AITEST_EQUAL(TEXT("EnumToStructMap.Contains result should be TypeMismatch"), ContainsResult.GetError(), EPropertyBagResult::TypeMismatch)
818 Объявляет — FTestStructHashable1 Struct1;
819 Записывает в Struct1.Float значение 3.14f
821 Объявляет — EPropertyBagResult AddResult = EnumToStructMap.Add(EPropertyBagTest1::Foo, Struct1);
822 Вызывает AITEST_EQUAL(TEXT("EnumToStructMap.Add should succeed"), AddResult, EPropertyBagResult::Success)
823 Вызывает AITEST_EQUAL(TEXT("EnumToStructMap should have 1 pair"), EnumToStructMap.Num(), 1)
825 Записывает в AddResult значение EnumToStructMap.Add(EPropertyBagTest1::Bar, FName("WrongType"))
826 Вызывает AITEST_EQUAL(TEXT("EnumToStructMap.Add should fail with TypeMismatch"), AddResult, EPropertyBagResult::TypeMismatch)
827 Вызывает AITEST_EQUAL(TEXT("EnumToStructMap should have 1 pair"), EnumToStructMap.Num(), 1)
829 Объявляет — FTestStructHashable1 Struct2;
830 Записывает в Struct2.Float значение 3.14159f
832 Записывает в AddResult значение EnumToStructMap.Add(EPropertyBagTest1::Foo, Struct2)
833 Вызывает AITEST_EQUAL(TEXT("EnumToStructMap.Add should succeed"), AddResult, EPropertyBagResult::Success)
834 Вызывает AITEST_EQUAL(TEXT("EnumToStructMap should have 1 pair"), EnumToStructMap.Num(), 1)
836 Объявляет — FTestStructHashable1 Struct3;
837 Записывает в Struct3.Float значение 42.f
839 Записывает в AddResult значение EnumToStructMap.Add(EPropertyBagTest1::Bar, Struct3)
840 Вызывает AITEST_EQUAL(TEXT("EnumToStructMap.Add should succeed"), AddResult, EPropertyBagResult::Success)
841 Вызывает AITEST_EQUAL(TEXT("EnumToStructMap should have 2 pairs"), EnumToStructMap.Num(), 2)
843 Записывает в ContainsResult значение EnumToStructMap.Contains(EPropertyBagTest1::Bar)
844 Вызывает AITEST_TRUE(TEXT("EnumToStructMap.Contains result should have value"), ContainsResult.HasValue())
845 Вызывает AITEST_EQUAL(TEXT("EnumToStructMap.Contains result should be true"), ContainsResult.GetValue(), true)
847 Объявляет — TValueOrError<FTestStructHashable1, EPropertyBagResult> FindResult = EnumToStructMap.Find<EPropertyBagTest1, FTestStructHashable1>(EPropertyBagTest1::Bar);
848 Вызывает AITEST_TRUE(TEXT("EnumToStructMap.Find result should have value"), FindResult.HasValue())
849 Вызывает AITEST_EQUAL(TEXT("EnumToStructMap.Find result should be expected value"), FindResult.GetValue().Float, 42.f)
851 Записывает в FindResult значение EnumToStructMap.Find<EPropertyBagTest1, FTestStructHashable1>(EPropertyBagTest1::Baz)
852 Вызывает AITEST_TRUE(TEXT("EnumToStructMap.Find result should have error"), FindResult.HasError())
853 Вызывает AITEST_EQUAL(TEXT("EnumToStructMap.Find result should be PropertyNotFound"), FindResult.GetError(), EPropertyBagResult::PropertyNotFound)
855 Объявляет — EPropertyBagResult RemoveResult = EnumToStructMap.Remove(EPropertyBagTest1::Bar);
856 Вызывает AITEST_EQUAL(TEXT("EnumToStructMap.Remove should succeed"), RemoveResult, EPropertyBagResult::Success)
857 Вызывает AITEST_EQUAL(TEXT("EnumToStructMap should have 1 pair"), EnumToStructMap.Num(), 1)
859 Записывает в ContainsResult значение EnumToStructMap.Contains(EPropertyBagTest1::Bar)
860 Вызывает AITEST_TRUE(TEXT("EnumToStructMap.Contains result should have value"), ContainsResult.HasValue())
861 Вызывает AITEST_EQUAL(TEXT("EnumToStructMap.Contains result should be false"), ContainsResult.GetValue(), false)
863 Вызывает EnumToStructMap.Empty()
864 Вызывает AITEST_EQUAL(TEXT("EnumToStructMap should be empty"), EnumToStructMap.Num(), 0)
866 Записывает в ContainsResult значение EnumToStructMap.Contains(EPropertyBagTest1::Foo)
867 Вызывает AITEST_TRUE(TEXT("EnumToStructMap.Contains result should have value"), ContainsResult.HasValue())
868 Вызывает AITEST_EQUAL(TEXT("EnumToStructMap.Contains result should be false"), ContainsResult.GetValue(), false)
873 Объявляет — TValueOrError<const FPropertyBagMapRef, EPropertyBagResult> GetMapResult = Bag.GetMapRef(StringToObjectMapName);
874 Вызывает AITEST_TRUE(TEXT("Bag should have map: String->Object"), GetMapResult.IsValid())
876 Объявляет — FPropertyBagMapRef StringToObjectMap = GetMapResult.GetValue();
877 Вызывает AITEST_EQUAL(TEXT("StringToObjectMap should be empty"), StringToObjectMap.Num(), 0)
879 Объявляет — TValueOrError<bool, EPropertyBagResult> ContainsResult = StringToObjectMap.Contains(FString(TEXT("Key")));
880 Вызывает AITEST_TRUE(TEXT("StringToObjectMap.Contains result should have value"), ContainsResult.HasValue())
881 Вызывает AITEST_EQUAL(TEXT("StringToObjectMap.Contains result should be false"), ContainsResult.GetValue(), false)
883 Объявляет — UBagTestObject1* TestObject1_Instance1 = NewObject<UBagTestObject1>();
885 Объявляет — EPropertyBagResult AddResult = StringToObjectMap.Add(FString(TEXT("Key")), TestObject1_Instance1);
886 Вызывает AITEST_EQUAL(TEXT("StringToObjectMap.Add should succeed"), AddResult, EPropertyBagResult::Success)
887 Вызывает AITEST_EQUAL(TEXT("StringToObjectMap should have 1 pair"), StringToObjectMap.Num(), 1)
889 Объявляет — UBagTestObject2* TestObject2_Instance1 = NewObject<UBagTestObject2>();
891 Записывает в AddResult значение StringToObjectMap.Add(FString(TEXT("AnotherKey")), TestObject2_Instance1)
892 Вызывает AITEST_EQUAL(TEXT("StringToObjectMap.Add should fail with TypeMismatch"), AddResult, EPropertyBagResult::TypeMismatch)
893 Вызывает AITEST_EQUAL(TEXT("StringToObjectMap should have 1 pair"), StringToObjectMap.Num(), 1)
895 Объявляет — UBagTestObject1* TestObject1_Instance2 = NewObject<UBagTestObject1>();
897 Записывает в AddResult значение StringToObjectMap.Add(FString(TEXT("Key")), TestObject1_Instance2)
898 Вызывает AITEST_EQUAL(TEXT("StringToObjectMap.Add should succeed"), AddResult, EPropertyBagResult::Success)
899 Вызывает AITEST_EQUAL(TEXT("StringToObjectMap should have 1 pair"), StringToObjectMap.Num(), 1)
901 Объявляет — UBagTestObject1* TestObject1_Instance3 = NewObject<UBagTestObject1>();
903 Записывает в AddResult значение StringToObjectMap.Add(FString(TEXT("AnotherKey")), TestObject1_Instance3)
904 Вызывает AITEST_EQUAL(TEXT("StringToObjectMap.Add should succeed"), AddResult, EPropertyBagResult::Success)
905 Вызывает AITEST_EQUAL(TEXT("StringToObjectMap should have 2 pairs"), StringToObjectMap.Num(), 2)
907 Записывает в ContainsResult значение StringToObjectMap.Contains(FString(TEXT("AnotherKey")))
908 Вызывает AITEST_TRUE(TEXT("StringToObjectMap.Contains result should have value"), ContainsResult.HasValue())
909 Вызывает AITEST_EQUAL(TEXT("StringToObjectMap.Contains result should be true"), ContainsResult.GetValue(), true)
911 Объявляет — TValueOrError<UBagTestObject1*, EPropertyBagResult> FindResult = StringToObjectMap.Find<FString, UBagTestObject1*>(FString(TEXT("AnotherKey")));
912 Вызывает AITEST_TRUE(TEXT("StringToObjectMap.Find result should have value"), FindResult.HasValue())
913 Вызывает AITEST_EQUAL(TEXT("StringToObjectMap.Find result should be expected value"), FindResult.GetValue(), TestObject1_Instance3)
915 Записывает в FindResult значение StringToObjectMap.Find<FString, UBagTestObject1*>(FString(TEXT("MissingKey")))
916 Вызывает AITEST_TRUE(TEXT("StringToObjectMap.Find result should have error"), FindResult.HasError())
917 Вызывает AITEST_EQUAL(TEXT("StringToObjectMap.Find result should be PropertyNotFound"), FindResult.GetError(), EPropertyBagResult::PropertyNotFound)
919 Объявляет — EPropertyBagResult RemoveResult = StringToObjectMap.Remove(FString(TEXT("AnotherKey")));
920 Вызывает AITEST_EQUAL(TEXT("StringToObjectMap.Remove should succeed"), RemoveResult, EPropertyBagResult::Success)
921 Вызывает AITEST_EQUAL(TEXT("StringToObjectMap should have 1 pair"), StringToObjectMap.Num(), 1)
923 Записывает в ContainsResult значение StringToObjectMap.Contains(FString(TEXT("AnotherKey")))
924 Вызывает AITEST_TRUE(TEXT("StringToObjectMap.Contains result should have value"), ContainsResult.HasValue())
925 Вызывает AITEST_EQUAL(TEXT("StringToObjectMap.Contains result should be false"), ContainsResult.GetValue(), false)
927 Вызывает StringToObjectMap.Empty()
928 Вызывает AITEST_EQUAL(TEXT("StringToObjectMap should be empty"), StringToObjectMap.Num(), 0)
930 Записывает в ContainsResult значение StringToObjectMap.Contains(FString(TEXT("Key")))
931 Вызывает AITEST_TRUE(TEXT("StringToObjectMap.Contains result should have value"), ContainsResult.HasValue())
932 Вызывает AITEST_EQUAL(TEXT("StringToObjectMap.Contains result should be false"), ContainsResult.GetValue(), false)
937 Объявляет — TValueOrError<const FPropertyBagMapRef, EPropertyBagResult> GetMapResult = Bag.GetMapRef(ClassToTextMapName);
938 Вызывает AITEST_TRUE(TEXT("Bag should have map: Class->Text"), GetMapResult.IsValid())
940 Объявляет — FPropertyBagMapRef ClassToTextMap = GetMapResult.GetValue();
941 Вызывает AITEST_EQUAL(TEXT("ClassToTextMap should be empty"), ClassToTextMap.Num(), 0)
943 Объявляет — TValueOrError<bool, EPropertyBagResult> ContainsResult = ClassToTextMap.Contains(UBagTestObject1::StaticClass());
944 Вызывает AITEST_TRUE(TEXT("ClassToTextMap.Contains result should have value"), ContainsResult.HasValue())
945 Вызывает AITEST_EQUAL(TEXT("ClassToTextMap.Contains result should be false"), ContainsResult.GetValue(), false)
947 Объявляет — EPropertyBagResult AddResult = ClassToTextMap.Add(UBagTestObject1::StaticClass(), FText::FromString(TEXT("Value")));
948 Вызывает AITEST_EQUAL(TEXT("ClassToTextMap.Add should succeed"), AddResult, EPropertyBagResult::Success)
949 Вызывает AITEST_EQUAL(TEXT("ClassToTextMap should have 1 pair"), ClassToTextMap.Num(), 1)
951 Записывает в AddResult значение ClassToTextMap.Add(UBagTestObject2::StaticClass(), FText::FromString(TEXT("WrongKeyType")))
952 Вызывает AITEST_EQUAL(TEXT("ClassToTextMap.Add should fail with TypeMismatch"), AddResult, EPropertyBagResult::TypeMismatch)
953 Вызывает AITEST_EQUAL(TEXT("ClassToTextMap should have 1 pair"), ClassToTextMap.Num(), 1)
955 Записывает в AddResult значение ClassToTextMap.Add(UBagTestObject1::StaticClass(), FText::FromString(TEXT("AnotherValue")))
956 Вызывает AITEST_EQUAL(TEXT("ClassToTextMap.Add should succeed"), AddResult, EPropertyBagResult::Success)
957 Вызывает AITEST_EQUAL(TEXT("ClassToTextMap should have 1 pair"), ClassToTextMap.Num(), 1)
959 Записывает в AddResult значение ClassToTextMap.Add(UBagTestObject1Derived::StaticClass(), FText::FromString(TEXT("ValueForSecondPair")))
960 Вызывает AITEST_EQUAL(TEXT("ClassToTextMap.Add should succeed"), AddResult, EPropertyBagResult::Success)
961 Вызывает AITEST_EQUAL(TEXT("ClassToTextMap should have 2 pairs"), ClassToTextMap.Num(), 2)
963 Записывает в ContainsResult значение ClassToTextMap.Contains(UBagTestObject1Derived::StaticClass())
964 Вызывает AITEST_TRUE(TEXT("ClassToTextMap.Contains result should have value"), ContainsResult.HasValue())
965 Вызывает AITEST_EQUAL(TEXT("ClassToTextMap.Contains result should be true"), ContainsResult.GetValue(), true)
967 Объявляет — TValueOrError<FText, EPropertyBagResult> FindResult = ClassToTextMap.Find<UClass*, FText>(UBagTestObject1Derived::StaticClass());
968 Вызывает AITEST_TRUE(TEXT("ClassToTextMap.Find result should have value"), FindResult.HasValue())
969 Вызывает AITEST_EQUAL(TEXT("ClassToTextMap.Find result should be expected value"), FindResult.GetValue(), FText::FromString(TEXT("ValueForSecondPair")))
971 Записывает в FindResult значение ClassToTextMap.Find<UClass*, FText>(UBagTestObject1Derived2::StaticClass())
972 Вызывает AITEST_TRUE(TEXT("ClassToTextMap.Find result should have error"), FindResult.HasError())
973 Вызывает AITEST_EQUAL(TEXT("ClassToTextMap.Find result should be PropertyNotFound"), FindResult.GetError(), EPropertyBagResult::PropertyNotFound)
975 Объявляет — EPropertyBagResult RemoveResult = ClassToTextMap.Remove(UBagTestObject1Derived::StaticClass());
976 Вызывает AITEST_EQUAL(TEXT("ClassToTextMap.Remove should succeed"), RemoveResult, EPropertyBagResult::Success)
977 Вызывает AITEST_EQUAL(TEXT("ClassToTextMap should have 1 pair"), ClassToTextMap.Num(), 1)
979 Записывает в ContainsResult значение ClassToTextMap.Contains(UBagTestObject1Derived::StaticClass())
980 Вызывает AITEST_TRUE(TEXT("ClassToTextMap.Contains result should have value"), ContainsResult.HasValue())
981 Вызывает AITEST_EQUAL(TEXT("ClassToTextMap.Contains result should be false"), ContainsResult.GetValue(), false)
983 Вызывает ClassToTextMap.Empty()
984 Вызывает AITEST_EQUAL(TEXT("ClassToTextMap should be empty"), ClassToTextMap.Num(), 0)
986 Записывает в ContainsResult значение ClassToTextMap.Contains(UBagTestObject1::StaticClass())
987 Вызывает AITEST_TRUE(TEXT("ClassToTextMap.Contains result should have value"), ContainsResult.HasValue())
988 Вызывает AITEST_EQUAL(TEXT("ClassToTextMap.Contains result should be false"), ContainsResult.GetValue(), false)
993 Объявляет — TValueOrError<const FPropertyBagMapRef, EPropertyBagResult> GetMapResult = Bag.GetMapRef(IntToSoftObjectMapName);
994 Вызывает AITEST_TRUE(TEXT("Bag should have map: int->SoftObject"), GetMapResult.IsValid())
996 Объявляет — FPropertyBagMapRef IntToSoftObjectMap = GetMapResult.GetValue();
997 Вызывает AITEST_EQUAL(TEXT("IntToSoftObjectMap should be empty"), IntToSoftObjectMap.Num(), 0)
999 Объявляет — TValueOrError<bool, EPropertyBagResult> ContainsResult = IntToSoftObjectMap.Contains(42);
1000 Вызывает AITEST_TRUE(TEXT("IntToSoftObjectMap.Contains result should have value"), ContainsResult.HasValue())
1001 Вызывает AITEST_EQUAL(TEXT("IntToSoftObjectMap.Contains result should be false"), ContainsResult.GetValue(), false)
1003 Объявляет — EPropertyBagResult AddResult = IntToSoftObjectMap.Add(42, FSoftObjectPath("/Game/Answer"));
1004 Вызывает AITEST_EQUAL(TEXT("IntToSoftObjectMap.Add<FSoftObjectPath> should succeed"), AddResult, EPropertyBagResult::Success)
1005 Вызывает AITEST_EQUAL(TEXT("IntToSoftObjectMap should have 1 pair"), IntToSoftObjectMap.Num(), 1)
1007 Объявляет — UBagTestObject2* TestObject2_Instance1 = NewObject<UBagTestObject2>();
1009 Записывает в AddResult значение IntToSoftObjectMap.Add(13, TestObject2_Instance1)
1010 Вызывает AITEST_EQUAL(TEXT("IntToSoftObjectMap.Add<UBagTestObject2> should fail with TypeMismatch"), AddResult, EPropertyBagResult::TypeMismatch)
1011 Вызывает AITEST_EQUAL(TEXT("IntToSoftObjectMap should have 1 pair"), IntToSoftObjectMap.Num(), 1)
1013 Объявляет — UBagTestObject1* TestObject1_Instance1 = NewObject<UBagTestObject1>();
1015 Записывает в AddResult значение IntToSoftObjectMap.Add(128, TestObject1_Instance1)
1016 Вызывает AITEST_EQUAL(TEXT("IntToSoftObjectMap.Add<UBagTestObject1> should succeed"), AddResult, EPropertyBagResult::Success)
1017 Вызывает AITEST_EQUAL(TEXT("IntToSoftObjectMap should have 2 pairs"), IntToSoftObjectMap.Num(), 2)
1019 Объявляет — UBagTestObject1* TestObject1_Instance2 = NewObject<UBagTestObject1>();
1021 Записывает в AddResult значение IntToSoftObjectMap.Add(13, FSoftObjectPath(TestObject1_Instance2))
1022 Вызывает AITEST_EQUAL(TEXT("IntToSoftObjectMap.Add<FSoftObjectPath> should succeed"), AddResult, EPropertyBagResult::Success)
1023 Вызывает AITEST_EQUAL(TEXT("IntToSoftObjectMap should have 3 pairs"), IntToSoftObjectMap.Num(), 3)
1025 Записывает в ContainsResult значение IntToSoftObjectMap.Contains(42)
1026 Вызывает AITEST_TRUE(TEXT("IntToSoftObjectMap.Contains result should have value"), ContainsResult.HasValue())
1027 Вызывает AITEST_EQUAL(TEXT("IntToSoftObjectMap.Contains result should be true"), ContainsResult.GetValue(), true)
1029 Объявляет — TValueOrError<FSoftObjectPath, EPropertyBagResult> FindAsSoftObjectPathResult = IntToSoftObjectMap.Find<int, FSoftObjectPath>(13);
1030 Вызывает AITEST_TRUE(TEXT("IntToSoftObjectMap.Find<FSoftObjectPath> result should have value"), FindAsSoftObjectPathResult.HasValue())
1031 Вызывает AITEST_EQUAL(TEXT("IntToSoftObjectMap.Find<FSoftObjectPath> result should be expected value"), FindAsSoftObjectPathResult.GetValue(), FSoftObjectPath(TestObject1_Instance2))
1033 Объявляет — TValueOrError<FSoftObjectPtr, EPropertyBagResult> FindAsSoftObjectPtrResult = IntToSoftObjectMap.Find<int, FSoftObjectPtr>(13);
1034 Вызывает AITEST_TRUE(TEXT("IntToSoftObjectMap.Find<FSoftObjectPtr> result should have value"), FindAsSoftObjectPtrResult.HasValue())
1035 Вызывает AITEST_EQUAL(TEXT("IntToSoftObjectMap.Find<FSoftObjectPtr> result should be expected value"), FindAsSoftObjectPtrResult.GetValue(), FSoftObjectPtr(TestObject1_Instance2))
1037 Объявляет — TValueOrError<UBagTestObject1*, EPropertyBagResult> FindAsUObjectPtrResult = IntToSoftObjectMap.Find<int, UBagTestObject1*>(13);
1038 Вызывает AITEST_TRUE(TEXT("IntToSoftObjectMap.Find<UBagTestObject1> result should have value"), FindAsUObjectPtrResult.HasValue())
1039 Вызывает AITEST_EQUAL(TEXT("IntToSoftObjectMap.Find<UBagTestObject1> result should be expected value"), FindAsUObjectPtrResult.GetValue(), TestObject1_Instance2)
1041 Записывает в FindAsSoftObjectPathResult значение IntToSoftObjectMap.Find<int, FSoftObjectPath>(42)
1042 Вызывает AITEST_TRUE(TEXT("IntToSoftObjectMap.Find<FSoftObjectPath> result should have value"), FindAsSoftObjectPathResult.HasValue())
1043 Вызывает AITEST_EQUAL(TEXT("IntToSoftObjectMap.Find<FSoftObjectPath> result should be expected value"), FindAsSoftObjectPathResult.GetValue(), FSoftObjectPath("/Game/Answer"))
1045 Записывает в FindAsSoftObjectPtrResult значение IntToSoftObjectMap.Find<int, FSoftObjectPtr>(42)
1046 Вызывает AITEST_TRUE(TEXT("IntToSoftObjectMap.Find<FSoftObjectPtr> result should have value"), FindAsSoftObjectPtrResult.HasValue())
1047 Вызывает AITEST_EQUAL(TEXT("IntToSoftObjectMap.Find<FSoftObjectPtr> result should be expected value"), FindAsSoftObjectPtrResult.GetValue(), FSoftObjectPtr(FSoftObjectPath("/Game/Answer")))
1049 Записывает в FindAsUObjectPtrResult значение IntToSoftObjectMap.Find<int, UBagTestObject1*>(42)
1050 Вызывает AITEST_TRUE(TEXT("IntToSoftObjectMap.Find<UBagTestObject1> result should have value"), FindAsUObjectPtrResult.HasValue())
1051 Вызывает AITEST_NULL(TEXT("IntToSoftObjectMap.Find<UBagTestObject1> result should be null"), FindAsUObjectPtrResult.GetValue())
1053 Объявляет — EPropertyBagResult RemoveResult = IntToSoftObjectMap.Remove(128);
1054 Вызывает AITEST_EQUAL(TEXT("IntToSoftObjectMap.Remove should succeed"), RemoveResult, EPropertyBagResult::Success)
1055 Вызывает AITEST_EQUAL(TEXT("IntToSoftObjectMap should have 2 pair"), IntToSoftObjectMap.Num(), 2)
1057 Записывает в ContainsResult значение IntToSoftObjectMap.Contains(128)
1058 Вызывает AITEST_TRUE(TEXT("IntToSoftObjectMap.Contains result should have value"), ContainsResult.HasValue())
1059 Вызывает AITEST_EQUAL(TEXT("IntToSoftObjectMap.Contains result should be false"), ContainsResult.GetValue(), false)
1061 Вызывает IntToSoftObjectMap.Empty()
1062 Вызывает AITEST_EQUAL(TEXT("IntToSoftObjectMap should be empty"), IntToSoftObjectMap.Num(), 0)
1064 Записывает в ContainsResult значение IntToSoftObjectMap.Contains(42)
1065 Вызывает AITEST_TRUE(TEXT("IntToSoftObjectMap.Contains result should have value"), ContainsResult.HasValue())
1066 Вызывает AITEST_EQUAL(TEXT("IntToSoftObjectMap.Contains result should be false"), ContainsResult.GetValue(), false)
1071 Объявляет — TValueOrError<const FPropertyBagMapRef, EPropertyBagResult> GetMapResult = Bag.GetMapRef(SoftClassToSoftObjectMapName);
1072 Вызывает AITEST_TRUE(TEXT("Bag should have map: SoftClass->SoftObject"), GetMapResult.IsValid())
1074 Объявляет — FPropertyBagMapRef SoftClassToSoftObjectMap = GetMapResult.GetValue();
1075 Вызывает AITEST_EQUAL(TEXT("SoftClassToSoftObjectMap should be empty"), SoftClassToSoftObjectMap.Num(), 0)
1077 Объявляет — TValueOrError<bool, EPropertyBagResult> ContainsResult = SoftClassToSoftObjectMap.Contains(FSoftClassPath("/Game/Classy"));
1078 Вызывает AITEST_TRUE(TEXT("SoftClassToSoftObjectMap.Contains result should have value"), ContainsResult.HasValue())
1079 Вызывает AITEST_EQUAL(TEXT("SoftClassToSoftObjectMap.Contains result should be false"), ContainsResult.GetValue(), false)
1081 Объявляет — EPropertyBagResult AddResult = SoftClassToSoftObjectMap.Add(FSoftClassPath("/Game/Classy"), FSoftObjectPath("/Game/Answer"));
1082 Вызывает AITEST_EQUAL(TEXT("SoftClassToSoftObjectMap.Add<FSoftClassPath, FSoftObjectPath> should succeed"), AddResult, EPropertyBagResult::Success)
1083 Вызывает AITEST_EQUAL(TEXT("SoftClassToSoftObjectMap should have 1 pair"), SoftClassToSoftObjectMap.Num(), 1)
1085 Записывает в ContainsResult значение SoftClassToSoftObjectMap.Contains(FSoftClassPath("/Game/Classy"))
1086 Вызывает AITEST_TRUE(TEXT("SoftClassToSoftObjectMap.Contains result should have value"), ContainsResult.HasValue())
1087 Вызывает AITEST_EQUAL(TEXT("SoftClassToSoftObjectMap.Contains result should be true"), ContainsResult.GetValue(), true)
1089 Объявляет — UBagTestObject1* TestObject1_Instance1 = NewObject<UBagTestObject1>();
1091 Записывает в AddResult значение SoftClassToSoftObjectMap.Add(UBagTestObject2::StaticClass(), FSoftObjectPath(TestObject1_Instance1))
1092 Вызывает AITEST_EQUAL(TEXT("SoftClassToSoftObjectMap.Add<FSoftClassPath, FSoftObjectPath> should succeed"), AddResult, EPropertyBagResult::Success)
1093 Вызывает AITEST_EQUAL(TEXT("SoftClassToSoftObjectMap should have 2 pairs"), SoftClassToSoftObjectMap.Num(), 2)
1095 Записывает в ContainsResult значение SoftClassToSoftObjectMap.Contains(FSoftClassPath(UBagTestObject2::StaticClass()))
1096 Вызывает AITEST_TRUE(TEXT("SoftClassToSoftObjectMap.Contains result should have value"), ContainsResult.HasValue())
1097 Вызывает AITEST_EQUAL(TEXT("SoftClassToSoftObjectMap.Contains result should be true"), ContainsResult.GetValue(), true)
1099 Записывает в AddResult значение SoftClassToSoftObjectMap.Add(UBagTestObject1::StaticClass(), FSoftObjectPath("/Game/Mismatch"))
1100 Вызывает AITEST_EQUAL(TEXT("SoftClassToSoftObjectMap.Add<UBagTestObject2> should fail with TypeMismatch"), AddResult, EPropertyBagResult::TypeMismatch)
1101 Вызывает AITEST_EQUAL(TEXT("SoftClassToSoftObjectMap should have 2 pairs"), SoftClassToSoftObjectMap.Num(), 2)
1103 Объявляет — TValueOrError<FSoftObjectPath, EPropertyBagResult> FindAsSoftObjectPathResult = SoftClassToSoftObjectMap.Find<FSoftClassPath, FSoftObjectPath>(FSoftClassPath(UBagTestObject2::StaticClass()));
1104 Вызывает AITEST_TRUE(TEXT("SoftClassToSoftObjectMap.Find<FSoftClassPath, FSoftObjectPath> result should have value"), FindAsSoftObjectPathResult.HasValue())
1105 Вызывает AITEST_EQUAL(TEXT("SoftClassToSoftObjectMap.Find<FSoftClassPath, FSoftObjectPath> result should be expected value"), FindAsSoftObjectPathResult.GetValue(), FSoftObjectPath(TestObject1_Instance1))
1107 Записывает в FindAsSoftObjectPathResult значение SoftClassToSoftObjectMap.Find<UClass*, FSoftObjectPath>(UBagTestObject2::StaticClass())
1108 Вызывает AITEST_TRUE(TEXT("SoftClassToSoftObjectMap.Find<UClass*, FSoftObjectPath> result should have value"), FindAsSoftObjectPathResult.HasValue())
1109 Вызывает AITEST_EQUAL(TEXT("SoftClassToSoftObjectMap.Find<UClass*, FSoftObjectPath> result should be expected value"), FindAsSoftObjectPathResult.GetValue(), FSoftObjectPath(TestObject1_Instance1))
1111 Объявляет — TValueOrError<UBagTestObject1*, EPropertyBagResult> FindAsUObjectPtrResult = SoftClassToSoftObjectMap.Find<FSoftClassPath, UBagTestObject1*>(FSoftClassPath(UBagTestObject2::StaticClass()));
1112 Вызывает AITEST_TRUE(TEXT("SoftClassToSoftObjectMap.Find<FSoftClassPath, UBagTestObject1*> result should have value"), FindAsUObjectPtrResult.HasValue())
1113 Вызывает AITEST_EQUAL(TEXT("SoftClassToSoftObjectMap.Find<FSoftClassPath, UBagTestObject1*> result should be expected value"), FindAsUObjectPtrResult.GetValue(), TestObject1_Instance1)
1115 Записывает в FindAsUObjectPtrResult значение SoftClassToSoftObjectMap.Find<UClass*, UBagTestObject1*>(UBagTestObject2::StaticClass())
1116 Вызывает AITEST_TRUE(TEXT("SoftClassToSoftObjectMap.Find<UClass*, UBagTestObject1*> result should have value"), FindAsUObjectPtrResult.HasValue())
1117 Вызывает AITEST_EQUAL(TEXT("SoftClassToSoftObjectMap.Find<UClass*, UBagTestObject1*> result should be expected value"), FindAsUObjectPtrResult.GetValue(), TestObject1_Instance1)
1119 Объявляет — EPropertyBagResult RemoveResult = SoftClassToSoftObjectMap.Remove(FSoftClassPath("/Game/Classy"));
1120 Вызывает AITEST_EQUAL(TEXT("SoftClassToSoftObjectMap.Remove should succeed"), RemoveResult, EPropertyBagResult::Success)
1121 Вызывает AITEST_EQUAL(TEXT("SoftClassToSoftObjectMap should have 1 pair"), SoftClassToSoftObjectMap.Num(), 1)
1123 Записывает в RemoveResult значение SoftClassToSoftObjectMap.Remove(UBagTestObject2::StaticClass())
1124 Вызывает AITEST_EQUAL(TEXT("SoftClassToSoftObjectMap.Remove should succeed"), RemoveResult, EPropertyBagResult::Success)
1125 Вызывает AITEST_EQUAL(TEXT("SoftClassToSoftObjectMap should be empty"), SoftClassToSoftObjectMap.Num(), 0)
1130 Объявляет — TValueOrError<const FPropertyBagMapRef, EPropertyBagResult> GetMapResult = Bag.GetMapRef(StructToSoftClassMapName);
1131 Вызывает AITEST_TRUE(TEXT("Bag should have map: Struct->SoftClass"), GetMapResult.IsValid())
1133 Объявляет — FPropertyBagMapRef StructToSoftClassMap = GetMapResult.GetValue();
1134 Вызывает AITEST_EQUAL(TEXT("StructToSoftClassMap should be empty"), StructToSoftClassMap.Num(), 0)
1136 Объявляет — FTestStructHashable1 Struct1;
1137 Записывает в Struct1.Float значение 3.14f
1139 Объявляет — TValueOrError<bool, EPropertyBagResult> ContainsResult = StructToSoftClassMap.Contains(Struct1);
1140 Вызывает AITEST_TRUE(TEXT("StructToSoftClassMap.Contains result should have value"), ContainsResult.HasValue())
1141 Вызывает AITEST_EQUAL(TEXT("StructToSoftClassMap.Contains result should be false"), ContainsResult.GetValue(), false)
1143 Объявляет — EPropertyBagResult AddResult = StructToSoftClassMap.Add(Struct1, FSoftClassPath("/Game/Classy"));
1144 Вызывает AITEST_EQUAL(TEXT("StructToSoftClassMap.Add<FSoftClassPath> should succeed"), AddResult, EPropertyBagResult::Success)
1145 Вызывает AITEST_EQUAL(TEXT("StructToSoftClassMap should have 1 pair"), StructToSoftClassMap.Num(), 1)
1147 Записывает в ContainsResult значение StructToSoftClassMap.Contains(Struct1)
1148 Вызывает AITEST_TRUE(TEXT("StructToSoftClassMap.Contains result should have value"), ContainsResult.HasValue())
1149 Вызывает AITEST_EQUAL(TEXT("StructToSoftClassMap.Contains result should be true"), ContainsResult.GetValue(), true)
1151 Объявляет — FTestStructHashable1 Struct2;
1152 Записывает в Struct2.Float значение 3.14159f
1154 Записывает в AddResult значение StructToSoftClassMap.Add(Struct2, UBagTestObject1::StaticClass())
1155 Вызывает AITEST_EQUAL(TEXT("StructToSoftClassMap.Add<UClass*> should succeed"), AddResult, EPropertyBagResult::Success)
1156 Вызывает AITEST_EQUAL(TEXT("StructToSoftClassMap should have 2 pairs"), StructToSoftClassMap.Num(), 2)
1158 Записывает в ContainsResult значение StructToSoftClassMap.Contains(Struct2)
1159 Вызывает AITEST_TRUE(TEXT("StructToSoftClassMap.Contains result should have value"), ContainsResult.HasValue())
1160 Вызывает AITEST_EQUAL(TEXT("StructToSoftClassMap.Contains result should be true"), ContainsResult.GetValue(), true)
1162 Объявляет — FTestStructHashable2 WrongStructType;
1163 Записывает в WrongStructType.Int значение 42
1165 Записывает в AddResult значение StructToSoftClassMap.Add(WrongStructType, FSoftClassPath("/Game/Mismatch"))
1166 Вызывает AITEST_EQUAL(TEXT("StructToSoftClassMap.Add<FSoftClassPath> should fail with TypeMismatch"), AddResult, EPropertyBagResult::TypeMismatch)
1167 Вызывает AITEST_EQUAL(TEXT("StructToSoftClassMap should have 2 pairs"), StructToSoftClassMap.Num(), 2)
1169 Объявляет — TValueOrError<UClass*, EPropertyBagResult> FindAsUClassPtrResult = StructToSoftClassMap.Find<FTestStructHashable1, UClass*>(Struct1);
1170 Вызывает AITEST_TRUE(TEXT("StructToSoftClassMap.Find<FTestStructHashable1, UClass*> result should have value"), FindAsUClassPtrResult.HasValue())
1171 Вызывает AITEST_NULL(TEXT("StructToSoftClassMap.Find<FTestStructHashable1, UClass*> result should be null"), FindAsUClassPtrResult.GetValue())
1173 Объявляет — TValueOrError<FSoftClassPath, EPropertyBagResult> FindAsSoftClassPathResult = StructToSoftClassMap.Find<FTestStructHashable1, FSoftClassPath>(Struct1);
1174 Вызывает AITEST_TRUE(TEXT("StructToSoftClassMap.Find<FTestStructHashable1, FSoftClassPath> result should have value"), FindAsSoftClassPathResult.HasValue())
1175 Вызывает AITEST_EQUAL(TEXT("StructToSoftClassMap.Find<FTestStructHashable1, FSoftClassPath> result should be expected value"), FindAsSoftClassPathResult.GetValue(), FSoftClassPath("/Game/Classy"))
1177 Записывает в FindAsUClassPtrResult значение StructToSoftClassMap.Find<FTestStructHashable1, UClass*>(Struct2)
1178 Вызывает AITEST_TRUE(TEXT("StructToSoftClassMap.Find<FTestStructHashable1, UClass*> result should have value"), FindAsUClassPtrResult.HasValue())
1179 Вызывает AITEST_EQUAL(TEXT("StructToSoftClassMap.Find<FTestStructHashable1, UClass*> result should be expected value"), FindAsUClassPtrResult.GetValue(), UBagTestObject1::StaticClass())
1181 Записывает в FindAsSoftClassPathResult значение StructToSoftClassMap.Find<FTestStructHashable1, FSoftClassPath>(Struct2)
1182 Вызывает AITEST_TRUE(TEXT("StructToSoftClassMap.Find<FTestStructHashable1, FSoftClassPath> result should have value"), FindAsSoftClassPathResult.HasValue())
1183 Вызывает AITEST_EQUAL(TEXT("StructToSoftClassMap.Find<FTestStructHashable1, FSoftClassPath> result should be expected value"), FindAsSoftClassPathResult.GetValue(), FSoftClassPath(UBagTestObject1::StaticClass()))
1185 Объявляет — EPropertyBagResult RemoveResult = StructToSoftClassMap.Remove(Struct2);
1186 Вызывает AITEST_EQUAL(TEXT("StructToSoftClassMap.Remove should succeed"), RemoveResult, EPropertyBagResult::Success)
1187 Вызывает AITEST_EQUAL(TEXT("StructToSoftClassMap should have 1 pair"), StructToSoftClassMap.Num(), 1)
1189 Записывает в RemoveResult значение StructToSoftClassMap.Remove(Struct1)
1190 Вызывает AITEST_EQUAL(TEXT("StructToSoftClassMap.Remove should succeed"), RemoveResult, EPropertyBagResult::Success)
1191 Вызывает AITEST_EQUAL(TEXT("StructToSoftClassMap should be empty"), StructToSoftClassMap.Num(), 0)
1196 Объявляет — TValueOrError<const FPropertyBagMapRef, EPropertyBagResult> GetMapResult = Bag.GetMapRef(VectorToClassMapName);
1197 Вызывает AITEST_TRUE(TEXT("Bag should have map: Vector->Class"), GetMapResult.IsValid())
1199 Объявляет — FPropertyBagMapRef VectorToClassMap = GetMapResult.GetValue();
1200 Вызывает AITEST_EQUAL(TEXT("VectorToClassMap should be empty"), VectorToClassMap.Num(), 0)
1202 Объявляет — TValueOrError<bool, EPropertyBagResult> ContainsResult = VectorToClassMap.Contains(FVector{ 1.0, 2.0, 3.0 });
1203 Вызывает AITEST_TRUE(TEXT("VectorToClassMap.Contains result should have value"), ContainsResult.HasValue())
1204 Вызывает AITEST_EQUAL(TEXT("VectorToClassMap.Contains result should be false"), ContainsResult.GetValue(), false)
1206 Объявляет — EPropertyBagResult AddResult = VectorToClassMap.Add(FVector{ 1.0, 2.0, 3.0 }, UBagTestObject1::StaticClass());
1207 Вызывает AITEST_EQUAL(TEXT("VectorToClassMap.Add should succeed"), AddResult, EPropertyBagResult::Success)
1208 Вызывает AITEST_EQUAL(TEXT("VectorToClassMap should have 1 pair"), VectorToClassMap.Num(), 1)
1210 Записывает в ContainsResult значение VectorToClassMap.Contains(FVector{ 1.0, 2.0, 3.0 })
1211 Вызывает AITEST_TRUE(TEXT("VectorToClassMap.Contains result should have value"), ContainsResult.HasValue())
1212 Вызывает AITEST_EQUAL(TEXT("VectorToClassMap.Contains result should be true"), ContainsResult.GetValue(), true)
1214 Записывает в AddResult значение VectorToClassMap.Add(FVector{ 4.0, 5.0, 6.0 }, UBagTestObject1Derived::StaticClass())
1215 Вызывает AITEST_EQUAL(TEXT("VectorToClassMap.Add should succeed"), AddResult, EPropertyBagResult::Success)
1216 Вызывает AITEST_EQUAL(TEXT("VectorToClassMap should have 2 pairs"), VectorToClassMap.Num(), 2)
1218 Записывает в ContainsResult значение VectorToClassMap.Contains(FVector{ 4.0, 5.0, 6.0 })
1219 Вызывает AITEST_TRUE(TEXT("VectorToClassMap.Contains result should have value"), ContainsResult.HasValue())
1220 Вызывает AITEST_EQUAL(TEXT("VectorToClassMap.Contains result should be true"), ContainsResult.GetValue(), true)
1222 Объявляет — TValueOrError<UClass*, EPropertyBagResult> FindResult = VectorToClassMap.Find<FVector, UClass*>(FVector{ 1.0, 2.0, 3.0 });
1223 Вызывает AITEST_TRUE(TEXT("VectorToClassMap.Find result should have value"), FindResult.HasValue())
1224 Вызывает AITEST_EQUAL(TEXT("VectorToClassMap.Find result should be expected value"), FindResult.GetValue(), UBagTestObject1::StaticClass())
1226 Записывает в FindResult значение VectorToClassMap.Find<FVector, UClass*>(FVector{ 4.0, 5.0, 6.0 })
1227 Вызывает AITEST_TRUE(TEXT("VectorToClassMap.Find result should have value"), FindResult.HasValue())
1228 Вызывает AITEST_EQUAL(TEXT("VectorToClassMap.Find result should be expected value"), FindResult.GetValue(), UBagTestObject1Derived::StaticClass())
1230 Объявляет — EPropertyBagResult RemoveResult = VectorToClassMap.Remove(FVector{ 1.0, 2.0, 3.0 });
1231 Вызывает AITEST_EQUAL(TEXT("VectorToClassMap.Remove should succeed"), RemoveResult, EPropertyBagResult::Success)
1232 Вызывает AITEST_EQUAL(TEXT("VectorToClassMap should have 1 pair"), VectorToClassMap.Num(), 1)
1234 Записывает в RemoveResult значение VectorToClassMap.Remove(FVector{ 1.0, 2.0, 3.0 })
1235 Вызывает AITEST_EQUAL(TEXT("VectorToClassMap.Remove should fail"), RemoveResult, EPropertyBagResult::PropertyNotFound)
1236 Вызывает AITEST_EQUAL(TEXT("VectorToClassMap should have 1 pair"), VectorToClassMap.Num(), 1)
1238 Записывает в RemoveResult значение VectorToClassMap.Remove(FVector{ 4.0, 5.0, 6.0 })
1239 Вызывает AITEST_EQUAL(TEXT("VectorToClassMap.Remove should succeed"), RemoveResult, EPropertyBagResult::Success)
1240 Вызывает AITEST_EQUAL(TEXT("VectorToClassMap should be empty"), VectorToClassMap.Num(), 0)
1243 Возвращает true
```

<a id="sym-967093"></a>

## FPropertyBagTest::FTest_MapsSerialize::InstantTest

Source/Developer/StructUtilsTestSuite/Private/PropertyBagTest.cpp, строка 1250 · function

```
bool FPropertyBagTest::FTest_MapsSerialize::InstantTest()
```

AST · строки 1250–1311

```
1252 Объявляет — static const FName NameToFloatMapName(TEXT("NameToFloatMap"));
1253 Объявляет — static const FName EnumToStructMapName(TEXT("EnumToStructMap"));
1254 Объявляет — static const FName VectorToClassMapName(TEXT("VectorToClassMap"));
1256 Объявляет — FInstancedPropertyBag Bag;
1257 Вызывает Bag.AddProperties({ { NameToFloatMapName, EPropertyBagContainerType::Map, EPropertyBagPropertyType::Float, nullptr, CPF_Edit, EPropertyBagPropertyType::Name }, { EnumToStructMapName, EPropertyBagContainerType::Map, EPropertyBagPropertyType::Struct, FTestStructHashable1::StaticStruct(), CPF_Edit, EPropertyBagPropertyType::Enum, StaticEnum<EPropertyBagTest1>() }, { VectorToClassMapName, EPropertyBagContainerType::Map, EPropertyBagPropertyType::Class, UBagTestObject1::StaticClass(), CPF_Edit, EPropertyBagPropertyType::Struct, TBaseStructure<FVector>::Get() }, })
1263 Объявляет — TArray<uint8> Memory;
1265 Объявляет — FMemoryWriter Writer(Memory);
1266 Объявляет — FObjectAndNameAsStringProxyArchive WriterProxy(Writer, /*bInLoadIfFindFails*/false);
1267 Объявляет — const bool bSaveResult = Bag.Serialize(WriterProxy);
1268 Вызывает AITEST_TRUE(TEXT("Saving should succeed"), bSaveResult)
1270 Объявляет — FInstancedPropertyBag Bag2;
1271 Объявляет — FMemoryReader Reader(Memory);
1272 Объявляет — FObjectAndNameAsStringProxyArchive ReaderProxy(Reader, /*bInLoadIfFindFails*/true);
1273 Объявляет — const bool bLoadResult = Bag2.Serialize(ReaderProxy);
1274 Вызывает AITEST_TRUE(TEXT("Loading to Bag2 should succeed"), bLoadResult)
1275 Вызывает AITEST_EQUAL(TEXT("Bag2 should have 3 items"), Bag2.GetNumPropertiesInBag(), 3)
1278 Объявляет — const FPropertyBagPropertyDesc* NameToFloatMapPropertyDesc = Bag2.FindPropertyDescByName(NameToFloatMapName);
1279 Вызывает AITEST_NOT_NULL(TEXT("NameToFloatMapPropertyDesc should be not null"), NameToFloatMapPropertyDesc)
1280 Вызывает AITEST_EQUAL(TEXT("NameToFloatMapPropertyDesc->KeyType should be Name"), NameToFloatMapPropertyDesc->KeyType, EPropertyBagPropertyType::Name)
1281 Вызывает AITEST_NULL(TEXT("NameToFloatMapPropertyDesc->KeyTypeObject should be null"), NameToFloatMapPropertyDesc->KeyTypeObject)
1282 Вызывает AITEST_EQUAL(TEXT("NameToFloatMapPropertyDesc->ValueType should be Float"), NameToFloatMapPropertyDesc->ValueType, EPropertyBagPropertyType::Float)
1283 Вызывает AITEST_NULL(TEXT("NameToFloatMapPropertyDesc->ValueTypeObject should be null"), NameToFloatMapPropertyDesc->ValueTypeObject)
1284 Вызывает AITEST_EQUAL(TEXT("NameToFloatMapPropertyDesc->ContainerTypes should have 1 type"), NameToFloatMapPropertyDesc->ContainerTypes.Num(), 1)
1285 Вызывает AITEST_EQUAL(TEXT("NameToFloatMapPropertyDesc->ContainerTypes.GetFirstContainerType() should be Map"), NameToFloatMapPropertyDesc->ContainerTypes.GetFirstContainerType(), EPropertyBagContainerType::Map)
1289 Объявляет — const FPropertyBagPropertyDesc* EnumToStructMapPropertyDesc = Bag2.FindPropertyDescByName(EnumToStructMapName);
1290 Вызывает AITEST_NOT_NULL(TEXT("EnumToStructMapPropertyDesc should be not null"), EnumToStructMapPropertyDesc)
1291 Вызывает AITEST_EQUAL(TEXT("EnumToStructMapPropertyDesc->KeyType should be Enum"), EnumToStructMapPropertyDesc->KeyType, EPropertyBagPropertyType::Enum)
1292 Вызывает AITEST_EQUAL(TEXT("EnumToStructMapPropertyDesc->KeyTypeObject should be EPropertyBagTest1"), Cast<UEnum>(EnumToStructMapPropertyDesc->KeyTypeObject), StaticEnum<EPropertyBagTest1>())
1293 Вызывает AITEST_EQUAL(TEXT("EnumToStructMapPropertyDesc->ValueType should be Struct"), EnumToStructMapPropertyDesc->ValueType, EPropertyBagPropertyType::Struct)
1294 Вызывает AITEST_EQUAL(TEXT("EnumToStructMapPropertyDesc->ValueTypeObject should be FTestStructHashable1"), Cast<UScriptStruct>(EnumToStructMapPropertyDesc->ValueTypeObject), FTestStructHashable1::StaticStruct())
1295 Вызывает AITEST_EQUAL(TEXT("EnumToStructMapPropertyDesc->ContainerTypes should have 1 type"), EnumToStructMapPropertyDesc->ContainerTypes.Num(), 1)
1296 Вызывает AITEST_EQUAL(TEXT("EnumToStructMapPropertyDesc->ContainerTypes.GetFirstContainerType() should be Map"), EnumToStructMapPropertyDesc->ContainerTypes.GetFirstContainerType(), EPropertyBagContainerType::Map)
1300 Объявляет — const FPropertyBagPropertyDesc* VectorToClassMapPropertyDesc = Bag2.FindPropertyDescByName(VectorToClassMapName);
1301 Вызывает AITEST_NOT_NULL(TEXT("VectorToClassMapPropertyDesc should be not null"), VectorToClassMapPropertyDesc)
1302 Вызывает AITEST_EQUAL(TEXT("VectorToClassMapPropertyDesc->KeyType should be Struct"), VectorToClassMapPropertyDesc->KeyType, EPropertyBagPropertyType::Struct)
1303 Вызывает AITEST_EQUAL(TEXT("VectorToClassMapPropertyDesc->KeyTypeObject should be FVector"), Cast<UScriptStruct>(VectorToClassMapPropertyDesc->KeyTypeObject), TBaseStructure<FVector>::Get())
1304 Вызывает AITEST_EQUAL(TEXT("VectorToClassMapPropertyDesc->ValueType should be Class"), VectorToClassMapPropertyDesc->ValueType, EPropertyBagPropertyType::Class)
1305 Вызывает AITEST_EQUAL(TEXT("VectorToClassMapPropertyDesc->ValueTypeObject should be UBagTestObject1"), Cast<UClass>(VectorToClassMapPropertyDesc->ValueTypeObject), UBagTestObject1::StaticClass())
1306 Вызывает AITEST_EQUAL(TEXT("VectorToClassMapPropertyDesc->ContainerTypes should have 1 type"), VectorToClassMapPropertyDesc->ContainerTypes.Num(), 1)
1307 Вызывает AITEST_EQUAL(TEXT("VectorToClassMapPropertyDesc->ContainerTypes.GetFirstContainerType() should be Map"), VectorToClassMapPropertyDesc->ContainerTypes.GetFirstContainerType(), EPropertyBagContainerType::Map)
1310 Возвращает true
```

<a id="sym-967094"></a>

## FPropertyBagTest::FTest_MapsNestedArray::InstantTest

Source/Developer/StructUtilsTestSuite/Private/PropertyBagTest.cpp, строка 1317 · function

```
bool FPropertyBagTest::FTest_MapsNestedArray::InstantTest()
```

AST · строки 1317–1405

```
1319 Объявляет — static const FName NameToIntArrayMapName(TEXT("NameToIntArrayMap"));
1320 Объявляет — static const FName NestedArrayName(TEXT("NestedIntArray"));
1321 Объявляет — static const TArray<int32> TestArray = {42, 13, 57};
1323 Объявляет — FInstancedPropertyBag Bag;
1326 Объявляет — EPropertyBagAlterationResult AlterationResult = Bag.AddMapProperty(NameToIntArrayMapName, EPropertyBagPropertyType::Name, EPropertyBagPropertyType::Int32, nullptr, nullptr, EPropertyBagContainerType::Array);
1327 Вызывает AITEST_EQUAL(TEXT("Bag.AddMapProperty should succeed"), AlterationResult, EPropertyBagAlterationResult::Success)
1330 Объявляет — TValueOrError<const FPropertyBagMapRef, EPropertyBagResult> GetMapResult = Bag.GetMapRef(NameToIntArrayMapName);
1331 Вызывает AITEST_TRUE(TEXT("Bag should have map: Name->IntArray"), GetMapResult.IsValid())
1333 Объявляет — FPropertyBagMapRef NameToIntArrayMap = GetMapResult.GetValue();
1334 Вызывает AITEST_EQUAL(TEXT("NameToIntArrayMap should be empty"), NameToIntArrayMap.Num(), 0)
1338 Объявляет — EPropertyBagResult AddResult = NameToIntArrayMap.Add(FName("NotAnArray"), 42);
1339 Вызывает AITEST_EQUAL(TEXT("NameToIntArrayMap.Add<FName,int> should fail with TypeMismatch"), AddResult, EPropertyBagResult::TypeMismatch)
1340 Вызывает AITEST_EQUAL(TEXT("NameToIntArrayMap should be empty"), NameToIntArrayMap.Num(), 0)
1342 Записывает в AddResult значение NameToIntArrayMap.Add(FName("AnIntArray"), TArray<int32>{ 1, 2, 3 })
1343 Вызывает AITEST_EQUAL(TEXT("NameToIntArrayMap.Add<FName,TArray<int32>> should fail with TypeMismatch"), AddResult, EPropertyBagResult::TypeMismatch)
1344 Вызывает AITEST_EQUAL(TEXT("NameToIntArrayMap should be empty"), NameToIntArrayMap.Num(), 0)
1349 Объявляет — EPropertyBagResult AddResult = NameToIntArrayMap.Add(NestedArrayName);
1350 Вызывает AITEST_EQUAL(TEXT("NameToIntArrayMap.Add<FName> should succeed"), AddResult, EPropertyBagResult::Success)
1351 Вызывает AITEST_EQUAL(TEXT("NameToIntArrayMap should have 1 pair"), NameToIntArrayMap.Num(), 1)
1353 Записывает в AddResult значение NameToIntArrayMap.Add(NestedArrayName)
1354 Вызывает AITEST_EQUAL(TEXT("NameToIntArrayMap.Add<FName> should fail with DuplicatedValue"), AddResult, EPropertyBagResult::DuplicatedValue)
1355 Вызывает AITEST_EQUAL(TEXT("NameToIntArrayMap should have 1 pair"), NameToIntArrayMap.Num(), 1)
1360 Объявляет — TValueOrError<FPropertyBagSetRef, EPropertyBagResult> GetMutableNestedSetResult = NameToIntArrayMap.GetMutableNestedSetRef(NestedArrayName);
1361 Вызывает AITEST_TRUE(TEXT("NameToIntArrayMap.GetMutableNestedSetRef<FName>"), GetMutableNestedSetResult.HasError())
1362 Вызывает AITEST_EQUAL(TEXT("NameToIntArrayMap.GetMutableNestedSetRef<FName> should fail with TypeMismatch"), GetMutableNestedSetResult.GetError(), EPropertyBagResult::TypeMismatch)
1364 Объявляет — TValueOrError<FPropertyBagMapRef, EPropertyBagResult> GetMutableNestedMapResult = NameToIntArrayMap.GetMutableNestedMapRef(NestedArrayName);
1365 Вызывает AITEST_TRUE(TEXT("NameToIntArrayMap.GetMutableNestedMapRef<FName>"), GetMutableNestedMapResult.HasError())
1366 Вызывает AITEST_EQUAL(TEXT("NameToIntArrayMap.GetMutableNestedMapRef<FName> should fail with TypeMismatch"), GetMutableNestedMapResult.GetError(), EPropertyBagResult::TypeMismatch)
1371 Объявляет — TValueOrError<FPropertyBagArrayRef, EPropertyBagResult> GetMutableNestedArrayResult = NameToIntArrayMap.GetMutableNestedArrayRef(NestedArrayName);
1372 Вызывает AITEST_TRUE(TEXT("NameToIntArrayMap.GetMutableNestedArrayRef<FName> should succeed."), GetMutableNestedArrayResult.HasValue())
1374 Объявляет — FPropertyBagArrayRef MutableNestedIntArray = GetMutableNestedArrayResult.GetValue();
1375 Вызывает AITEST_EQUAL(TEXT("MutableNestedIntArray should be empty"), MutableNestedIntArray.Num(), 0)
1377 Вызывает MutableNestedIntArray.AddUninitializedValues(TestArray.Num())
1379 Цикл — for (int32 i = 0; i < TestArray.Num(); i++)
1381   Объявляет — EPropertyBagResult SetValueResult = MutableNestedIntArray.SetValueInt32(i, TestArray[i]);
1382   Вызывает AITEST_EQUAL(TEXT("MutableNestedIntArray.SetValueInt32 should succeed"), SetValueResult, EPropertyBagResult::Success)
1385 Вызывает AITEST_EQUAL(TEXT("MutableNestedIntArray.Num should match expected count"), MutableNestedIntArray.Num(), TestArray.Num())
1390 Объявляет — TValueOrError<const FPropertyBagArrayRef, EPropertyBagResult> GetNestedArrayResult = NameToIntArrayMap.GetNestedArrayRef(NestedArrayName);
1391 Вызывает AITEST_TRUE(TEXT("NameToIntArrayMap.GetNestedArrayResult<FName> should succeed."), GetNestedArrayResult.HasValue())
1393 Объявляет — const FPropertyBagArrayRef& NestedIntArray = GetNestedArrayResult.GetValue();
1394 Вызывает AITEST_EQUAL(TEXT("NestedIntArray.Num should match expected count"), NestedIntArray.Num(), TestArray.Num())
1396 Цикл — for (int32 i = 0; i < NestedIntArray.Num(); i++)
1398   Объявляет — const TValueOrError<int32, EPropertyBagResult> GetValueResult = NestedIntArray.GetValueInt32(i);
1399   Вызывает AITEST_TRUE(TEXT("NestedIntArray.GetValueInt32 should succeed"), GetValueResult.HasValue())
1400   Вызывает AITEST_EQUAL(TEXT("NestedIntArray.GetValueInt32 should match expected value"), GetValueResult.GetValue(), TestArray[i])
1404 Возвращает true
```

<a id="sym-967095"></a>

## FPropertyBagTest::FTest_MapsNestedSet::InstantTest

Source/Developer/StructUtilsTestSuite/Private/PropertyBagTest.cpp, строка 1411 · function

```
bool FPropertyBagTest::FTest_MapsNestedSet::InstantTest()
```

AST · строки 1411–1497

```
1413 Объявляет — static const FName NameToEnumSetMapName(TEXT("NameToEnumSetMap"));
1414 Объявляет — static const FName NestedSetName(TEXT("NestedEnumSet"));
1415 Объявляет — static const TSet<EPropertyBagTest1> TestSet = { EPropertyBagTest1::Foo, EPropertyBagTest1::Bar, EPropertyBagTest1::Baz };
1417 Объявляет — FInstancedPropertyBag Bag;
1420 Объявляет — EPropertyBagAlterationResult AlterationResult = Bag.AddMapProperty(NameToEnumSetMapName, EPropertyBagPropertyType::Name, EPropertyBagPropertyType::Enum, nullptr, StaticEnum<EPropertyBagTest1>(), EPropertyBagContainerType::Set);
1421 Вызывает AITEST_EQUAL(TEXT("Bag.AddMapProperty should succeed"), AlterationResult, EPropertyBagAlterationResult::Success)
1424 Объявляет — TValueOrError<const FPropertyBagMapRef, EPropertyBagResult> GetMapResult = Bag.GetMapRef(NameToEnumSetMapName);
1425 Вызывает AITEST_TRUE(TEXT("Bag should have map: Name->EnumSet"), GetMapResult.IsValid())
1427 Объявляет — FPropertyBagMapRef NameToEnumSetMap = GetMapResult.GetValue();
1428 Вызывает AITEST_EQUAL(TEXT("NameToEnumSetMap should be empty"), NameToEnumSetMap.Num(), 0)
1432 Объявляет — EPropertyBagResult AddResult = NameToEnumSetMap.Add(FName("NotASet"), EPropertyBagTest1::Foo);
1433 Вызывает AITEST_EQUAL(TEXT("NameToEnumSetMap.Add<FName,Enum> should fail with TypeMismatch"), AddResult, EPropertyBagResult::TypeMismatch)
1434 Вызывает AITEST_EQUAL(TEXT("NameToEnumSetMap should be empty"), NameToEnumSetMap.Num(), 0)
1436 Записывает в AddResult значение NameToEnumSetMap.Add(FName("AnEnumSet"), TSet<EPropertyBagTest1>{ EPropertyBagTest1::Foo })
1437 Вызывает AITEST_EQUAL(TEXT("NameToEnumSetMap.Add<FName,TSet<Enum>> should fail with TypeMismatch"), AddResult, EPropertyBagResult::TypeMismatch)
1438 Вызывает AITEST_EQUAL(TEXT("NameToEnumSetMap should be empty"), NameToEnumSetMap.Num(), 0)
1443 Объявляет — EPropertyBagResult AddResult = NameToEnumSetMap.Add(NestedSetName);
1444 Вызывает AITEST_EQUAL(TEXT("NameToEnumSetMap.Add<FName> should succeed"), AddResult, EPropertyBagResult::Success)
1445 Вызывает AITEST_EQUAL(TEXT("NameToEnumSetMap should have 1 pair"), NameToEnumSetMap.Num(), 1)
1447 Записывает в AddResult значение NameToEnumSetMap.Add(NestedSetName)
1448 Вызывает AITEST_EQUAL(TEXT("NameToEnumSetMap.Add<FName> should fail with DuplicatedValue"), AddResult, EPropertyBagResult::DuplicatedValue)
1449 Вызывает AITEST_EQUAL(TEXT("NameToEnumSetMap should have 1 pair"), NameToEnumSetMap.Num(), 1)
1454 Объявляет — TValueOrError<FPropertyBagArrayRef, EPropertyBagResult> GetMutableNestedArrayResult = NameToEnumSetMap.GetMutableNestedArrayRef(NestedSetName);
1455 Вызывает AITEST_TRUE(TEXT("NameToEnumSetMap.GetMutableNestedArrayRef<FName>"), GetMutableNestedArrayResult.HasError())
1456 Вызывает AITEST_EQUAL(TEXT("NameToEnumSetMap.GetMutableNestedArrayRef<FName> should fail with TypeMismatch"), GetMutableNestedArrayResult.GetError(), EPropertyBagResult::TypeMismatch)
1458 Объявляет — TValueOrError<FPropertyBagMapRef, EPropertyBagResult> GetMutableNestedMapResult = NameToEnumSetMap.GetMutableNestedMapRef(NestedSetName);
1459 Вызывает AITEST_TRUE(TEXT("NameToEnumSetMap.GetMutableNestedMapRef<FName>"), GetMutableNestedMapResult.HasError())
1460 Вызывает AITEST_EQUAL(TEXT("NameToEnumSetMap.GetMutableNestedMapRef<FName> should fail with TypeMismatch"), GetMutableNestedMapResult.GetError(), EPropertyBagResult::TypeMismatch)
1465 Объявляет — TValueOrError<FPropertyBagSetRef, EPropertyBagResult> GetMutableNestedSetResult = NameToEnumSetMap.GetMutableNestedSetRef(NestedSetName);
1466 Вызывает AITEST_TRUE(TEXT("NameToEnumSetMap.GetMutableNestedSetRef<FName> should succeed."), GetMutableNestedSetResult.HasValue())
1468 Объявляет — FPropertyBagSetRef MutableNestedEnumSet = GetMutableNestedSetResult.GetValue();
1469 Вызывает AITEST_EQUAL(TEXT("MutableNestedEnumSet should be empty"), MutableNestedEnumSet.Num(), 0)
1471 Перебор — for (EPropertyBagTest1 TestEnum : TestSet)
1473   Объявляет — EPropertyBagResult AddValueResult = MutableNestedEnumSet.AddValueEnum(TestEnum);
1474   Вызывает AITEST_EQUAL(TEXT("MutableNestedEnumSet.AddValueEnum should succeed"), AddValueResult, EPropertyBagResult::Success)
1477 Вызывает AITEST_EQUAL(TEXT("MutableNestedEnumSet.Num should match expected count"), MutableNestedEnumSet.Num(), TestSet.Num())
1482 Объявляет — TValueOrError<const FPropertyBagSetRef, EPropertyBagResult> GetNestedSetResult = NameToEnumSetMap.GetNestedSetRef(NestedSetName);
1483 Вызывает AITEST_TRUE(TEXT("NameToEnumSetMap.GetNestedSetRef<FName> should succeed."), GetNestedSetResult.HasValue())
1485 Объявляет — const FPropertyBagSetRef& NestedEnumSet = GetNestedSetResult.GetValue();
1486 Вызывает AITEST_EQUAL(TEXT("NestedEnumSet.Num should match expected count"), NestedEnumSet.Num(), TestSet.Num())
1488 Перебор — for (EPropertyBagTest1 TestEnum : TestSet)
1490   Объявляет — TValueOrError<bool, EPropertyBagResult> ContainsResult = NestedEnumSet.Contains(TestEnum);
1491   Вызывает AITEST_TRUE(TEXT("NestedEnumSet.Contains should have value"), ContainsResult.HasValue())
1492   Вызывает AITEST_TRUE(TEXT("NestedEnumSet.Contains should succeed."), ContainsResult.GetValue())
1496 Возвращает true
```

<a id="sym-967096"></a>

## FPropertyBagTest::FTest_MapsNestedMap::InstantTest

Source/Developer/StructUtilsTestSuite/Private/PropertyBagTest.cpp, строка 1503 · function

```
bool FPropertyBagTest::FTest_MapsNestedMap::InstantTest()
```

AST · строки 1503–1593

```
1505 Объявляет — static const FName NameToVectorMapMapName(TEXT("NameToVectorMapMap"));
1506 Объявляет — static const FName NestedMapName(TEXT("NestedVectorMap"));
1507 Объявляет — static const TMap<FName, FVector> TestMap = { { FName("OneTwoThree"), FVector{1, 2, 3} }, { FName("FourFiveSix"), FVector{4, 5, 6} } };
1509 Объявляет — FInstancedPropertyBag Bag;
1512 Объявляет — EPropertyBagAlterationResult AlterationResult = Bag.AddMapProperty(NameToVectorMapMapName, EPropertyBagPropertyType::Name, EPropertyBagPropertyType::Struct, nullptr, TBaseStructure<FVector>::Get(), EPropertyBagContainerType::Map);
1513 Вызывает AITEST_EQUAL(TEXT("Bag.AddMapProperty should succeed"), AlterationResult, EPropertyBagAlterationResult::Success)
1516 Объявляет — TValueOrError<const FPropertyBagMapRef, EPropertyBagResult> GetMapResult = Bag.GetMapRef(NameToVectorMapMapName);
1517 Вызывает AITEST_TRUE(TEXT("Bag should have map: Name->VectorMap"), GetMapResult.IsValid())
1519 Объявляет — FPropertyBagMapRef NameToVectorMapMap = GetMapResult.GetValue();
1520 Вызывает AITEST_EQUAL(TEXT("NameToVectorMapMap should be empty"), NameToVectorMapMap.Num(), 0)
1524 Объявляет — EPropertyBagResult AddResult = NameToVectorMapMap.Add(FName("NotAMap"), FVector{ 1, 2, 3});
1525 Вызывает AITEST_EQUAL(TEXT("NameToVectorMapMap.Add<FName,FVector> should fail with TypeMismatch"), AddResult, EPropertyBagResult::TypeMismatch)
1526 Вызывает AITEST_EQUAL(TEXT("NameToVectorMapMap should be empty"), NameToVectorMapMap.Num(), 0)
1528 Записывает в AddResult значение NameToVectorMapMap.Add(FName("AVectorMap"), TMap<FName, FVector>{ { FName("OneTwoThree"), FVector{ 1, 2, 3 } } })
1529 Вызывает AITEST_EQUAL(TEXT("NameToVectorMapMap.Add<FName,TMap<FName, FVector>> should fail with TypeMismatch"), AddResult, EPropertyBagResult::TypeMismatch)
1530 Вызывает AITEST_EQUAL(TEXT("NameToVectorMapMap should be empty"), NameToVectorMapMap.Num(), 0)
1535 Объявляет — EPropertyBagResult AddResult = NameToVectorMapMap.Add(NestedMapName);
1536 Вызывает AITEST_EQUAL(TEXT("NameToVectorMapMap.Add<FName> should succeed"), AddResult, EPropertyBagResult::Success)
1537 Вызывает AITEST_EQUAL(TEXT("NameToVectorMapMap should have 1 pair"), NameToVectorMapMap.Num(), 1)
1539 Записывает в AddResult значение NameToVectorMapMap.Add(NestedMapName)
1540 Вызывает AITEST_EQUAL(TEXT("NameToVectorMapMap.Add<FName> should fail with DuplicatedValue"), AddResult, EPropertyBagResult::DuplicatedValue)
1541 Вызывает AITEST_EQUAL(TEXT("NameToVectorMapMap should have 1 pair"), NameToVectorMapMap.Num(), 1)
1546 Объявляет — TValueOrError<FPropertyBagArrayRef, EPropertyBagResult> GetMutableNestedArrayResult = NameToVectorMapMap.GetMutableNestedArrayRef(NestedMapName);
1547 Вызывает AITEST_TRUE(TEXT("NameToVectorMapMap.GetMutableNestedArrayRef<FName>"), GetMutableNestedArrayResult.HasError())
1548 Вызывает AITEST_EQUAL(TEXT("NameToVectorMapMap.GetMutableNestedArrayRef<FName> should fail with TypeMismatch"), GetMutableNestedArrayResult.GetError(), EPropertyBagResult::TypeMismatch)
1550 Объявляет — TValueOrError<FPropertyBagSetRef, EPropertyBagResult> GetMutableNestedSetResult = NameToVectorMapMap.GetMutableNestedSetRef(NestedMapName);
1551 Вызывает AITEST_TRUE(TEXT("NameToVectorMapMap.GetMutableNestedSetRef<FName>"), GetMutableNestedSetResult.HasError())
1552 Вызывает AITEST_EQUAL(TEXT("NameToVectorMapMap.GetMutableNestedSetRef<FName> should fail with TypeMismatch"), GetMutableNestedSetResult.GetError(), EPropertyBagResult::TypeMismatch)
1557 Объявляет — TValueOrError<FPropertyBagMapRef, EPropertyBagResult> GetMutableNestedMapResult = NameToVectorMapMap.GetMutableNestedMapRef(NestedMapName);
1558 Вызывает AITEST_TRUE(TEXT("NameToVectorMapMap.GetMutableNestedMapRef<FName> should succeed."), GetMutableNestedMapResult.HasValue())
1560 Объявляет — FPropertyBagMapRef MutableNestedVectorMap = GetMutableNestedMapResult.GetValue();
1561 Вызывает AITEST_EQUAL(TEXT("MutableNestedVectorMap should be empty"), MutableNestedVectorMap.Num(), 0)
1563 Перебор — for (const TPair<FName, FVector>& Pair : TestMap)
1565   Объявляет — EPropertyBagResult AddValueResult = MutableNestedVectorMap.Add(Pair.Key, Pair.Value);
1566   Вызывает AITEST_EQUAL(TEXT("MutableNestedVectorMap.Add should succeed"), AddValueResult, EPropertyBagResult::Success)
1569 Вызывает AITEST_EQUAL(TEXT("MutableNestedVectorMap.Num should match expected count"), MutableNestedVectorMap.Num(), TestMap.Num())
1574 Объявляет — TValueOrError<const FPropertyBagMapRef, EPropertyBagResult> GetNestedMapResult = NameToVectorMapMap.GetNestedMapRef(NestedMapName);
1575 Вызывает AITEST_TRUE(TEXT("NameToVectorMapMap.GetNestedMapRef<FName> should succeed."), GetNestedMapResult.HasValue())
1577 Объявляет — const FPropertyBagMapRef& NestedVectorMap = GetNestedMapResult.GetValue();
1578 Вызывает AITEST_EQUAL(TEXT("NestedVectorMap.Num should match expected count"), NestedVectorMap.Num(), TestMap.Num())
1580 Перебор — for (const TPair<FName, FVector>& Pair : TestMap)
1582   Объявляет — TValueOrError<bool, EPropertyBagResult> ContainsResult = NestedVectorMap.Contains(Pair.Key);
1583   Вызывает AITEST_TRUE(TEXT("NestedVectorMap.Contains should have value"), ContainsResult.HasValue())
1584   Вызывает AITEST_TRUE(TEXT("NestedVectorMap.Contains should succeed."), ContainsResult.GetValue())
1586   Объявляет — TValueOrError<FVector, EPropertyBagResult> FindResult = NestedVectorMap.Find<FName, FVector>(Pair.Key);
1587   Вызывает AITEST_TRUE(TEXT("NestedVectorMap.Find should have value"), FindResult.HasValue())
1588   Вызывает AITEST_EQUAL(TEXT("NestedVectorMap.Find should match expected value"), FindResult.GetValue(), Pair.Value)
1592 Возвращает true
```

<a id="sym-967097"></a>

## FPropertyBagTest::FTest_SameBag::InstantTest

Source/Developer/StructUtilsTestSuite/Private/PropertyBagTest.cpp, строка 1599 · function

```
bool FPropertyBagTest::FTest_SameBag::InstantTest()
```

AST · строки 1599–1639

```
1601 Объявляет — static const FName TemperatureName(TEXT("Temperature"));
1602 Объявляет — static const FName CountName(TEXT("Count"));
1603 Объявляет — static const FName AmountName(TEXT("Amount"));
1605 Объявляет — FInstancedPropertyBag BagA;
1606 Вызывает BagA.AddProperties({ { TemperatureName, EPropertyBagPropertyType::Float }, { CountName, EPropertyBagPropertyType::Int32 } })
1612 Объявляет — FInstancedPropertyBag BagB;
1613 Вызывает BagB.AddProperties({ { TemperatureName, EPropertyBagPropertyType::Float }, { CountName, EPropertyBagPropertyType::Int32 } })
1619 Вызывает AITEST_TRUE(TEXT("Property bags should match"), BagA.GetPropertyBagStruct() == BagB.GetPropertyBagStruct())
1638 Возвращает true
```

<a id="sym-967098"></a>

## FPropertyBagTest::FTest_StructOfStructRefCounting::InstantTest

Source/Developer/StructUtilsTestSuite/Private/PropertyBagTest.cpp, строка 1645 · function

```
bool FPropertyBagTest::FTest_StructOfStructRefCounting::InstantTest()
```

AST · строки 1645–1684

```
1647 Объявляет — static const FName InnerName(TEXT("Inner"));
1648 Объявляет — static const FName StringName(TEXT("String"));
1660 Объявляет — FInstancedPropertyBag InnerBag;
1661 Вызывает InnerBag.AddProperties({ { StringName, EPropertyBagPropertyType::String }, })
1665 Объявляет — const UPropertyBag* InnerPropertyBag = InnerBag.GetPropertyBagStruct();
1666 Вызывает AITEST_NOT_NULL(TEXT("Inner property bag is valid"), InnerPropertyBag)
1667 Вызывает AITEST_TRUE(TEXT("Inner property bag is not zero constructible"), (InnerPropertyBag->StructFlags & STRUCT_ZeroConstructor) == 0)
1668 Вызывает AITEST_TRUE(TEXT("Inner property bag has a destructor"), (InnerPropertyBag->StructFlags & STRUCT_NoDestructor) == 0)
1669 Вызывает AITEST_TRUE(TEXT("Inner property bag is not plain old data"), (InnerPropertyBag->StructFlags & STRUCT_IsPlainOldData) == 0)
1671 Объявляет — FInstancedPropertyBag OuterBag;
1672 Вызывает OuterBag.AddProperties({ { InnerName, EPropertyBagContainerType::None, EPropertyBagPropertyType::Struct, InnerPropertyBag } })
1676 Объявляет — const UPropertyBag* OuterPropertyBag = OuterBag.GetPropertyBagStruct();
1677 Вызывает AITEST_NOT_NULL(TEXT("Outer property bag is valid"), OuterPropertyBag)
1678 Вызывает AITEST_TRUE(TEXT("Outer property bag is not zero constructible"), (OuterPropertyBag->StructFlags & STRUCT_ZeroConstructor) == 0)
1679 Вызывает AITEST_TRUE(TEXT("Outer property bag has a destructor"), (OuterPropertyBag->StructFlags & STRUCT_NoDestructor) == 0)
1680 Вызывает AITEST_TRUE(TEXT("Outer property bag is not plain old data"), (OuterPropertyBag->StructFlags & STRUCT_IsPlainOldData) == 0)
1683 Возвращает true
```

<a id="sym-967099"></a>

## DECLARE_STRUCTTYPEBITSET

Source/Developer/StructUtilsTestSuite/Private/ScriptStructTypeBitSetTest.cpp, строка 11 · prototype

```
DECLARE_STRUCTTYPEBITSET(FTestStructBaseBitSet,FTestStructSimpleBase)
```

[Одноимённые определения макроса](macros.md#macro-367)

<a id="sym-967100"></a>

## DEFINE_TYPEBITSET

Source/Developer/StructUtilsTestSuite/Private/ScriptStructTypeBitSetTest.cpp, строка 12 · prototype

```
DEFINE_TYPEBITSET(FTestStructBaseBitSet)
```

[Одноимённые определения макроса](macros.md#macro-453)

<a id="sym-967101"></a>

## FStructTypeBitSetTests::__anon3b6f616b0102

Source/Developer/StructUtilsTestSuite/Private/ScriptStructTypeBitSetTest.cpp, строка 20 · function

```
FStructTypeBitSetTests::__anon3b6f616b0102()
```

Лямбда AST · строки 20–20

```
20 Захват лямбды — []
20 Возвращает FTestStructSimpleBase::StaticStruct()
```

<a id="sym-967102"></a>

## FStructTypeBitSetTests::FTestStructBitSet::FTestStructBitSet

Source/Developer/StructUtilsTestSuite/Private/ScriptStructTypeBitSetTest.cpp, строка 25 · prototype

```
FStructTypeBitSetTests::FTestStructBitSet::FTestStructBitSet()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-967103"></a>

## FStructTypeBitSetTests::FTestStructBitSet::FTestStructBitSet

Source/Developer/StructUtilsTestSuite/Private/ScriptStructTypeBitSetTest.cpp, строка 26 · function

```
FStructTypeBitSetTests::FTestStructBitSet::FTestStructBitSet(const Super & Other)
```

AST · строки 26–30

```
27 Инициализирует — : Super(Other)
28 Пустое тело функции.
```

<a id="sym-967104"></a>

## FStructTypeBitSetTests::FTestStructBitSet::AddBit

Source/Developer/StructUtilsTestSuite/Private/ScriptStructTypeBitSetTest.cpp, строка 32 · function

```
void FStructTypeBitSetTests::FTestStructBitSet::AddBit(const int32 Index)
```

AST · строки 32–36

```
34 Вызывает DebugGetMutableStructTypesBitArray().PadToNum(Index + 1, false)
35 Записывает в DebugGetMutableStructTypesBitArray()[Index] значение true
```

<a id="sym-967105"></a>

## FStructTypeBitSetTests::FTestStructBitSet::RemoveBit

Source/Developer/StructUtilsTestSuite/Private/ScriptStructTypeBitSetTest.cpp, строка 38 · function

```
void FStructTypeBitSetTests::FTestStructBitSet::RemoveBit(const int32 Index)
```

AST · строки 38–41

```
40 Записывает в DebugGetMutableStructTypesBitArray()[Index] значение false
```

<a id="sym-967106"></a>

## FStructTypeBitSetTests::FTestStructBitSet::TestBit

Source/Developer/StructUtilsTestSuite/Private/ScriptStructTypeBitSetTest.cpp, строка 43 · function

```
bool FStructTypeBitSetTests::FTestStructBitSet::TestBit(const int32 Index) const
```

AST · строки 43–46

```
45 Возвращает Index >= 0 && Index < DebugGetStructTypesBitArray().Num() && DebugGetStructTypesBitArray()[Index]
```

<a id="sym-967107"></a>

## FStructTypeBitSetTests::FStructUtilsTest_BitSetEquivalence::InstantTest

Source/Developer/StructUtilsTestSuite/Private/ScriptStructTypeBitSetTest.cpp, строка 51 · function

```
bool FStructTypeBitSetTests::FStructUtilsTest_BitSetEquivalence::InstantTest()
```

AST · строки 51–76

```
53 Объявляет — FTestStructBitSet CollectionA;
54 Объявляет — FTestStructBitSet CollectionB;
56 Вызывает AITEST_TRUE("Empty collections are equivalent", CollectionA.IsEquivalent(CollectionB))
57 Вызывает AITEST_TRUE("Equivalence check is commutative", CollectionA.IsEquivalent(CollectionB) == CollectionB.IsEquivalent(CollectionA))
59 Вызывает CollectionA.AddBit(1)
60 Вызывает AITEST_FALSE("Given collections are not equivalent", CollectionA.IsEquivalent(CollectionB))
61 Вызывает AITEST_TRUE("Equivalence check is commutative", CollectionA.IsEquivalent(CollectionB) == CollectionB.IsEquivalent(CollectionA))
63 Вызывает CollectionB.AddBit(1)
64 Вызывает AITEST_TRUE("Given collections are equivalent", CollectionA.IsEquivalent(CollectionB))
65 Вызывает AITEST_TRUE("Equivalence check is commutative", CollectionA.IsEquivalent(CollectionB) == CollectionB.IsEquivalent(CollectionA))
67 Вызывает CollectionA.AddBit(124)
68 Вызывает AITEST_FALSE("Given collections are not equivalent", CollectionA.IsEquivalent(CollectionB))
69 Вызывает AITEST_TRUE("Equivalence check is commutative", CollectionA.IsEquivalent(CollectionB) == CollectionB.IsEquivalent(CollectionA))
71 Вызывает CollectionA.RemoveBit(124)
72 Вызывает AITEST_TRUE("Given collections are equivalent", CollectionA.IsEquivalent(CollectionB))
73 Вызывает AITEST_TRUE("Equivalence check is commutative", CollectionA.IsEquivalent(CollectionB) == CollectionB.IsEquivalent(CollectionA))
75 Возвращает true
```

<a id="sym-967108"></a>

## FStructTypeBitSetTests::FStructUtilsTest_BitSetEmptiness::InstantTest

Source/Developer/StructUtilsTestSuite/Private/ScriptStructTypeBitSetTest.cpp, строка 83 · function

```
bool FStructTypeBitSetTests::FStructUtilsTest_BitSetEmptiness::InstantTest()
```

AST · строки 83–96

```
85 Объявляет — FTestStructBitSet Collection;
87 Вызывает AITEST_TRUE("New collection is empty", Collection.IsEmpty())
89 Вызывает Collection.AddBit(125)
90 Вызывает AITEST_FALSE("Extended collection is not empty", Collection.IsEmpty())
92 Вызывает Collection.RemoveBit(125)
93 Вызывает AITEST_TRUE("Removing the remote bit should make the collection empty again", Collection.IsEmpty())
95 Возвращает true
```

<a id="sym-967109"></a>

## FStructTypeBitSetTests::FStructUtilsTest_BitSetComparison::InstantTest

Source/Developer/StructUtilsTestSuite/Private/ScriptStructTypeBitSetTest.cpp, строка 103 · function

```
bool FStructTypeBitSetTests::FStructUtilsTest_BitSetComparison::InstantTest()
```

AST · строки 103–142

```
105 Объявляет — FTestStructBitSet CollectionA;
106 Объявляет — FTestStructBitSet CollectionNone;
107 Объявляет — FTestStructBitSet CollectionAll;
108 Объявляет — FTestStructBitSet CollectionSome;
110 Вызывает CollectionA.AddBit(1)
111 Вызывает CollectionA.AddBit(32)
112 Записывает в CollectionSome значение CollectionA
113 Вызывает CollectionSome.AddBit(111)
115 Вызывает CollectionA.AddBit(65)
116 Записывает в CollectionAll значение CollectionA
118 Вызывает CollectionA.AddBit(76)
120 Вызывает CollectionNone.AddBit(2)
121 Вызывает CollectionNone.AddBit(77)
123 Вызывает AITEST_TRUE("Given collection should confirm it has all its element", CollectionA.HasAll(CollectionA))
124 Вызывает AITEST_TRUE("CollectionA has all the elements indicated by CollectionAll set", CollectionA.HasAll(CollectionAll))
125 Вызывает AITEST_FALSE("HasAll is not commutative", CollectionAll.HasAll(CollectionA))
127 Вызывает AITEST_TRUE("CollectionA has none of the elements stored in CollectionNone", CollectionA.HasNone(CollectionNone))
128 Вызывает AITEST_TRUE("HasNone is commutative", CollectionNone.HasNone(CollectionA))
130 Вызывает AITEST_TRUE("", CollectionA.HasAny(CollectionSome))
131 Вызывает AITEST_TRUE("HasAny is commutative", CollectionSome.HasAny(CollectionA))
133 Объявляет — FTestStructBitSet CollectionEmpty;
134 Вызывает AITEST_NOT_EQUAL("Empty bitset is not equal to non-empty", CollectionEmpty, CollectionNone)
136 Объявляет — FTestStructBitSet CollectionEmptied = CollectionNone;
137 Вызывает CollectionEmptied.RemoveBit(2)
138 Вызывает CollectionEmptied.RemoveBit(77)
139 Вызывает AITEST_EQUAL("Empty bitset is equal to an emptied one", CollectionEmpty, CollectionEmptied)
141 Возвращает true
```

<a id="sym-967110"></a>

## FStructTypeBitSetTests::FStructUtilsTest_BitSetSubtraction::InstantTest

Source/Developer/StructUtilsTestSuite/Private/ScriptStructTypeBitSetTest.cpp, строка 149 · function

```
bool FStructTypeBitSetTests::FStructUtilsTest_BitSetSubtraction::InstantTest()
```

AST · строки 149–178

```
151 Объявляет — constexpr int TotalBits = 60;
152 Объявляет — constexpr int BitsToClear = 40;
154 Объявляет — FTestStructBitSet CollectionA;
155 Объявляет — FTestStructBitSet CollectionB;
157 Цикл — for (int i = 0; i < TotalBits; ++i)
159   Вызывает CollectionA.AddBit(i)
161 Цикл — for (int i = 0; i < BitsToClear; ++i)
163   Вызывает CollectionB.AddBit(i)
166 Объявляет — FTestStructBitSet CollectionC = CollectionA - CollectionB;
168 Цикл — for (int i = 0; i < BitsToClear; ++i)
170   Вызывает AITEST_FALSE("Testing expected bit cleared", CollectionC.TestBit(i))
172 Цикл — for (int i = BitsToClear; i < TotalBits; ++i)
174   Вызывает AITEST_TRUE("Testing expected bit remaining", CollectionC.TestBit(i))
177 Возвращает true
```

<a id="sym-967111"></a>

## FStructTypeBitSetTests::FStructUtilsTest_BitSetOverlap::InstantTest

Source/Developer/StructUtilsTestSuite/Private/ScriptStructTypeBitSetTest.cpp, строка 185 · function

```
bool FStructTypeBitSetTests::FStructUtilsTest_BitSetOverlap::InstantTest()
```

AST · строки 185–223

```
187 Объявляет — constexpr int BitsACount = 40;
188 Объявляет — constexpr int OverlapBitsCount = 10;
189 Объявляет — constexpr int BitsBCount = 30;
191 Объявляет — FTestStructBitSet CollectionA;
192 Объявляет — FTestStructBitSet CollectionB;
194 Цикл — for (int i = 0; i < BitsACount; ++i)
196   Вызывает CollectionA.AddBit(i)
198 Цикл — for (int i = 0; i < BitsBCount; ++i)
200   Вызывает CollectionB.AddBit(BitsACount - OverlapBitsCount + i)
203 Объявляет — FTestStructBitSet CollectionC = CollectionA & CollectionB;
204 Объявляет — FTestStructBitSet CollectionD = CollectionB & CollectionA;
206 Вызывает AITEST_TRUE("Overlap operator is commutative", CollectionC.IsEquivalent(CollectionD))
208 Объявляет — int j = 0;
209 Цикл — for (int i = 0; i < BitsACount - OverlapBitsCount; ++i, ++j)
211   Вызывает AITEST_FALSE("Testing not-overlapping bits", CollectionC.TestBit(j))
213 Цикл — for (int i = 0; i < OverlapBitsCount; ++i, ++j)
215   Вызывает AITEST_TRUE("Testing overlapping bits", CollectionC.TestBit(j))
217 Цикл — for (int i = 0; i < BitsBCount - OverlapBitsCount; ++i, ++j)
219   Вызывает AITEST_FALSE("Testing remaining non-overlapping bits", CollectionC.TestBit(j))
222 Возвращает true
```

<a id="sym-967112"></a>

## FStructTypeBitSetTests::FStructUtilsTest_BitSetHash::InstantTest

Source/Developer/StructUtilsTestSuite/Private/ScriptStructTypeBitSetTest.cpp, строка 230 · function

```
bool FStructTypeBitSetTests::FStructUtilsTest_BitSetHash::InstantTest()
```

AST · строки 230–255

```
232 Объявляет — FTestStructBitSet EmptyCollection;
233 Объявляет — FTestStructBitSet CollectionA;
234 Объявляет — FTestStructBitSet CollectionB;
236 Вызывает CollectionA.AddBit(9)
237 Вызывает CollectionB.AddBit(9)
238 Вызывает CollectionB.AddBit(1024)
240 Объявляет — const uint32 HashA = GetTypeHash(CollectionA);
241 Объявляет — const uint32 HashB = GetTypeHash(CollectionB);
243 Вызывает AITEST_NOT_EQUAL("Two distinct bit sets should have distinct hashes", HashA, HashB)
245 Вызывает CollectionB.RemoveBit(1024)
246 Объявляет — const uint32 HashB2 = GetTypeHash(CollectionB);
247 Вызывает AITEST_EQUAL("Two bit sets of the same composition should have have identical hashes", HashA, HashB2)
249 Вызывает CollectionB.RemoveBit(9)
250 Объявляет — const uint32 HashEmpty = GetTypeHash(EmptyCollection);
251 Объявляет — const uint32 HashEmptyB = GetTypeHash(CollectionB);
252 Вызывает AITEST_EQUAL("An emptied bit set needs to have the same hash as an empty bit set", HashEmpty, HashEmptyB)
254 Возвращает true
```

<a id="sym-967113"></a>

## FStructTypeBitSetTests::FStructUtilsTest_CompileTimeBitSet::InstantTest

Source/Developer/StructUtilsTestSuite/Private/ScriptStructTypeBitSetTest.cpp, строка 262 · function

```
bool FStructTypeBitSetTests::FStructUtilsTest_CompileTimeBitSet::InstantTest()
```

AST · строки 262–292

```
264 Вызывает FTestStructBaseBitSet::DebugResetStructTypeMappingInfo()
266 Объявляет — FTestStructBaseBitSet BitSet1 = FTestStructBaseBitSet::GetTypeBitSet<FTestStructSimple1>();
267 Объявляет — FTestStructBaseBitSet BitSet3 = FTestStructBaseBitSet::GetTypeBitSet<FTestStructSimple3>();
268 Объявляет — FTestStructBaseBitSet BitSet5 = FTestStructBaseBitSet::GetTypeBitSet<FTestStructSimple5>();
269 Объявляет — FTestStructBaseBitSet BitSet4 = FTestStructBaseBitSet::GetTypeBitSet<FTestStructSimple4>();
270 Объявляет — FTestStructBaseBitSet BitSet2 = FTestStructBaseBitSet::GetTypeBitSet<FTestStructSimple2>();
271 Объявляет — FTestStructBaseBitSet BitSet6 = FTestStructBaseBitSet::GetTypeBitSet<FTestStructSimple6>();
272 Объявляет — FTestStructBaseBitSet BitSet7 = FTestStructBaseBitSet::GetTypeBitSet<FTestStructSimple7>();
274 Вызывает AITEST_FALSE("BitSets created for different types should not be equivalent", BitSet1.IsEquivalent(BitSet2))
275 Вызывает AITEST_FALSE("BitSets created for different types should not be equivalent", BitSet1.IsEquivalent(BitSet5))
276 Вызывает AITEST_FALSE("BitSets created for different types should not be equivalent", BitSet2.IsEquivalent(BitSet1))
277 Вызывает AITEST_FALSE("BitSets created for different types should not be equivalent", BitSet2.IsEquivalent(BitSet5))
278 Вызывает AITEST_FALSE("BitSets created for different types should not be equivalent", BitSet5.IsEquivalent(BitSet1))
279 Вызывает AITEST_FALSE("BitSets created for different types should not be equivalent", BitSet5.IsEquivalent(BitSet2))
281 Объявляет — FTestStructBaseBitSet BitSet15;
282 Вызывает BitSet15.Add<FTestStructSimple1>()
283 Вызывает BitSet15.Add<FTestStructSimple5>()
284 Вызывает AITEST_TRUE("BitSets created for a list of types should be equivalent to the combination of BitSets to individual types", BitSet15.IsEquivalent(BitSet1 | BitSet5))
285 Вызывает AITEST_FALSE("BitSets created for a list of types should not contain bit for other types", BitSet15.HasAny(BitSet2))
286 Вызывает AITEST_FALSE("BitSets created for a list of types should not contain bit for other types", BitSet15.HasAny(BitSet3))
287 Вызывает AITEST_FALSE("BitSets created for a list of types should not contain bit for other types", BitSet15.HasAny(BitSet4))
288 Вызывает AITEST_FALSE("BitSets created for a list of types should not contain bit for other types", BitSet15.HasAny(BitSet6))
289 Вызывает AITEST_FALSE("BitSets created for a list of types should not contain bit for other types", BitSet15.HasAny(BitSet7))
291 Возвращает true
```

<a id="sym-967114"></a>

## FStructTypeBitSetTests::FStructUtilsTest_CompileTimeBitSetReversed::InstantTest

Source/Developer/StructUtilsTestSuite/Private/ScriptStructTypeBitSetTest.cpp, строка 299 · function

```
bool FStructTypeBitSetTests::FStructUtilsTest_CompileTimeBitSetReversed::InstantTest()
```

AST · строки 299–330

```
301 Вызывает FTestStructBaseBitSet::DebugResetStructTypeMappingInfo()
303 Объявляет — FTestStructBaseBitSet BitSet15;
304 Вызывает BitSet15.Add<FTestStructSimple1>()
305 Вызывает BitSet15.Add<FTestStructSimple5>()
307 Объявляет — FTestStructBaseBitSet BitSet1 = FTestStructBaseBitSet::GetTypeBitSet<FTestStructSimple1>();
308 Объявляет — FTestStructBaseBitSet BitSet3 = FTestStructBaseBitSet::GetTypeBitSet<FTestStructSimple3>();
309 Объявляет — FTestStructBaseBitSet BitSet5 = FTestStructBaseBitSet::GetTypeBitSet<FTestStructSimple5>();
310 Объявляет — FTestStructBaseBitSet BitSet4 = FTestStructBaseBitSet::GetTypeBitSet<FTestStructSimple4>();
311 Объявляет — FTestStructBaseBitSet BitSet2 = FTestStructBaseBitSet::GetTypeBitSet<FTestStructSimple2>();
312 Объявляет — FTestStructBaseBitSet BitSet6 = FTestStructBaseBitSet::GetTypeBitSet<FTestStructSimple6>();
313 Объявляет — FTestStructBaseBitSet BitSet7 = FTestStructBaseBitSet::GetTypeBitSet<FTestStructSimple7>();
315 Вызывает AITEST_FALSE("BitSets created for different types should not be equivalent", BitSet1.IsEquivalent(BitSet2))
316 Вызывает AITEST_FALSE("BitSets created for different types should not be equivalent", BitSet1.IsEquivalent(BitSet5))
317 Вызывает AITEST_FALSE("BitSets created for different types should not be equivalent", BitSet2.IsEquivalent(BitSet1))
318 Вызывает AITEST_FALSE("BitSets created for different types should not be equivalent", BitSet2.IsEquivalent(BitSet5))
319 Вызывает AITEST_FALSE("BitSets created for different types should not be equivalent", BitSet5.IsEquivalent(BitSet1))
320 Вызывает AITEST_FALSE("BitSets created for different types should not be equivalent", BitSet5.IsEquivalent(BitSet2))
322 Вызывает AITEST_TRUE("BitSets created for a list of types should be equivalent to the combination of BitSets to individual types", BitSet15.IsEquivalent(BitSet1 | BitSet5))
323 Вызывает AITEST_FALSE("BitSets created for a list of types should not contain bit for other types", BitSet15.HasAny(BitSet2))
324 Вызывает AITEST_FALSE("BitSets created for a list of types should not contain bit for other types", BitSet15.HasAny(BitSet3))
325 Вызывает AITEST_FALSE("BitSets created for a list of types should not contain bit for other types", BitSet15.HasAny(BitSet4))
326 Вызывает AITEST_FALSE("BitSets created for a list of types should not contain bit for other types", BitSet15.HasAny(BitSet6))
327 Вызывает AITEST_FALSE("BitSets created for a list of types should not contain bit for other types", BitSet15.HasAny(BitSet7))
329 Возвращает true
```

<a id="sym-967115"></a>

## FStructTypeBitSetTests::FStructUtilsTest_BitSetIndexIteratorBase::FStructUtilsTest_BitSetIndexIteratorBase

Source/Developer/StructUtilsTestSuite/Private/ScriptStructTypeBitSetTest.cpp, строка 341 · function

```
FStructTypeBitSetTests::FStructUtilsTest_BitSetIndexIteratorBase::FStructUtilsTest_BitSetIndexIteratorBase()
```

AST · строки 341–343

```
342 Инициализирует — : Indices({ 0, 3, 9, 230 })
343 Пустое тело функции.
```

<a id="sym-967116"></a>

## FStructTypeBitSetTests::FStructUtilsTest_BitSetIndexIteratorBase::SetUp

Source/Developer/StructUtilsTestSuite/Private/ScriptStructTypeBitSetTest.cpp, строка 345 · function

```
bool FStructTypeBitSetTests::FStructUtilsTest_BitSetIndexIteratorBase::SetUp()
```

AST · строки 345–352

```
347 Перебор — for (int32 Index : Indices)
349   Вызывает BitSet.AddBit(Index)
351 Возвращает FAITestBase::SetUp()
```

<a id="sym-967117"></a>

## FStructTypeBitSetTests::FStructUtilsTest_BitSetIndexIteratorBase::InstantTest

Source/Developer/StructUtilsTestSuite/Private/ScriptStructTypeBitSetTest.cpp, строка 354 · function

```
bool FStructTypeBitSetTests::FStructUtilsTest_BitSetIndexIteratorBase::InstantTest()
```

AST · строки 354–362

```
356 Объявляет — int32 i = 0;
357 Цикл — for (auto It = BitSet.GetIndexIterator(/*bValue=*/bValue); It; ++It, ++i)
359   Вызывает AITEST_EQUAL("Indices fetched by FIndexIterator need to reflect Bitset\'s contents", Indices[i], *It)
361 Возвращает true
```

<a id="sym-967118"></a>

## FStructTypeBitSetTests::FStructUtilsTest_BitSetIndexIteratorEmpty::FStructUtilsTest_BitSetIndexIteratorEmpty

Source/Developer/StructUtilsTestSuite/Private/ScriptStructTypeBitSetTest.cpp, строка 369 · function

```
FStructTypeBitSetTests::FStructUtilsTest_BitSetIndexIteratorEmpty::FStructUtilsTest_BitSetIndexIteratorEmpty()
```

AST · строки 369–372

```
371 Записывает в Indices значение {}
```

<a id="sym-967119"></a>

## FStructTypeBitSetTests::FStructUtilsTest_BitSetIndexIteratorTrailingFalse::SetUp

Source/Developer/StructUtilsTestSuite/Private/ScriptStructTypeBitSetTest.cpp, строка 378 · function

```
bool FStructTypeBitSetTests::FStructUtilsTest_BitSetIndexIteratorTrailingFalse::SetUp()
```

AST · строки 378–390

```
380 Вызывает Indices.Sort()
381 Перебор — for (int32 Index : Indices)
383   Вызывает BitSet.AddBit(Index)
385 Объявляет — const int32 TrailingFalseBitIndex = Indices.Last() + 1;
386 Вызывает BitSet.AddBit(TrailingFalseBitIndex)
387 Вызывает BitSet.RemoveBit(TrailingFalseBitIndex)
389 Возвращает FAITestBase::SetUp()
```

<a id="sym-967120"></a>

## FStructTypeBitSetTests::FStructUtilsTest_BitSetIndexIteratorBeginningFalse::SetUp

Source/Developer/StructUtilsTestSuite/Private/ScriptStructTypeBitSetTest.cpp, строка 396 · function

```
bool FStructTypeBitSetTests::FStructUtilsTest_BitSetIndexIteratorBeginningFalse::SetUp()
```

AST · строки 396–407

```
398 Вызывает Indices.Sort()
399 Перебор — for (int32 Index : Indices)
401   Вызывает BitSet.AddBit(Index)
403 Вызывает BitSet.RemoveBit(Indices[0])
404 Вызывает Indices.RemoveAt(0)
406 Возвращает FAITestBase::SetUp()
```

<a id="sym-967121"></a>

## FStructArrayViewTest::FTest_ArrayViewChangeElements::InstantTest

Source/Developer/StructUtilsTestSuite/Private/StructArrayViewTest.cpp, строка 14 · function

```
bool FStructArrayViewTest::FTest_ArrayViewChangeElements::InstantTest()
```

AST · строки 14–140

```
16 Объявляет — constexpr float Increment = 10.f;
17 Объявляет — TArray<float> OriginalValues = { 1,2,3,4,5,6,7,8,9,10 };
18 Объявляет — TArray<FTestStructSimple> ValuesF;
19 Перебор — for (float Value : OriginalValues)
21   Вызывает ValuesF.Add(Value)
23 Объявляет — FStructArrayView ViewF(ValuesF);
25 Цикл — for (int32 i = 0; i < ValuesF.Num(); ++i)
27   Обновляет ViewF.GetAt<FTestStructSimple>(i).Float операцией += с 10.f
31 Объявляет — int32 i = 0;
32 Перебор — for (FStructView StructViewTest : ViewF)
34   Вызывает AITEST_EQUAL(TEXT("FStructView should have the same value as TArray"), ValuesF[i].Float, StructViewTest.Get<FTestStructSimple>().Float)
35   Вызывает AITEST_EQUAL(TEXT("FStructArrayView GetAt() should have the same value as TArray"), ValuesF[i].Float, ViewF.GetAt< FTestStructSimple>(i).Float)
36   Вызывает AITEST_TRUE(TEXT("FStructArrayView GetPtrAt() should be non Null"), ViewF.GetPtrAt< FTestStructSimple>(i) != nullptr)
37   Вызывает AITEST_EQUAL(TEXT("FStructArrayView GetPtrAt() should have the same value as TArray"), ValuesF[i].Float, ViewF.GetPtrAt< FTestStructSimple>(i)->Float)
38   Вызывает AITEST_EQUAL(TEXT("FStructArrayView operator[] should have the same value as TArray"), ValuesF[i].Float, ViewF[i].Get<FTestStructSimple>().Float)
39   Вызывает AITEST_EQUAL(TEXT("FStructArrayView Element should reflect the change done to it"), ViewF.GetAt<FTestStructSimple>(i).Float, OriginalValues[i] + Increment)
40   Вызывает AITEST_EQUAL(TEXT("FStructArrayView Element should point at the same adress in memory as TArray"), (void*)&ValuesF[i], ViewF.GetDataAt(i))
42   Операция — ++i
44 Вызывает AITEST_EQUAL(TEXT("FStructArrayView should have the same number of elements value as TArray"), i, ValuesF.Num())
48 Объявляет — FStructArrayView ViewLeft(ViewF);
49 Объявляет — const int32 LeftNum = 3;
50 Вызывает ViewLeft.LeftInline(LeftNum)
51 Вызывает AITEST_EQUAL(TEXT("Incorrect LeftInline() modified FStructArrayView Num"), LeftNum, ViewLeft.Num())
53 Объявляет — int32 i = 0;
54 Перебор — for (FStructView StructViewTest : ViewLeft)
56   Вызывает AITEST_EQUAL(TEXT("LeftInline() modified FStructArrayView element should be the same as correpsonding element in TArray"), StructViewTest.Get<FTestStructSimple>().Float, ValuesF[i].Float)
58   Операция — ++i
63 Объявляет — FStructArrayView ViewLeftChop(ViewF);
64 Объявляет — const int32 LeftChopNum = 4;
65 Вызывает ViewLeftChop.LeftChopInline(LeftChopNum)
66 Вызывает AITEST_EQUAL(TEXT("Incorrect LeftChopInline() modified FStructArrayView Num"), ViewF.Num() - LeftChopNum, ViewLeftChop.Num())
68 Объявляет — int32 i = 0;
69 Перебор — for (FStructView StructViewTest : ViewLeftChop)
71   Вызывает AITEST_EQUAL(TEXT("LeftChopInline() modified FStructArrayView element should be the same as correpsonding element in TArray"), StructViewTest.Get<FTestStructSimple>().Float, ValuesF[i].Float)
73   Операция — ++i
78 Объявляет — FStructArrayView ViewRight(ViewF);
79 Объявляет — const int32 RightNum = 2;
80 Вызывает ViewRight.RightInline(RightNum)
81 Вызывает AITEST_EQUAL(TEXT("Incorrect RightInline() modified FStructArrayView Num"), RightNum, ViewRight.Num())
83 Объявляет — int32 i = ViewF.Num() - RightNum;
84 Перебор — for (FStructView StructViewTest : ViewRight)
86   Вызывает AITEST_EQUAL(TEXT("RightInline() modified FStructArrayView element should be the same as correpsonding element in TArray"), StructViewTest.Get<FTestStructSimple>().Float, ValuesF[i].Float)
88   Операция — ++i
93 Объявляет — FStructArrayView ViewRightChop(ViewF);
94 Объявляет — const int32 RightChopNum = 6;
95 Вызывает ViewRightChop.RightChopInline(RightChopNum)
96 Вызывает AITEST_EQUAL(TEXT("Incorrect RightChopInline() modified FStructArrayView Num"), ViewF.Num() - RightChopNum, ViewRightChop.Num())
98 Объявляет — int32 i = RightChopNum;
99 Перебор — for (FStructView StructViewTest : ViewRightChop)
101   Вызывает AITEST_EQUAL(TEXT("RightChopInline() modified FStructArrayView element should be the same as correpsonding element in TArray"), StructViewTest.Get<FTestStructSimple>().Float, ValuesF[i].Float)
103   Операция — ++i
108 Объявляет — FStructArrayView ViewMid(ViewF);
109 Объявляет — const int32 MidPositon = 3;
110 Объявляет — const int32 MidNum = 4;
111 Вызывает ViewMid.MidInline(MidPositon, MidNum)
112 Вызывает AITEST_EQUAL(TEXT("Incorrect MidInline() modified FStructArrayView Num"), MidNum, ViewMid.Num())
114 Объявляет — int32 i = MidPositon;
115 Перебор — for (FStructView StructViewTest : ViewMid)
117   Вызывает AITEST_EQUAL(TEXT("MidInline() modified FStructArrayView element should be the same as correpsonding element in TArray"), StructViewTest.Get<FTestStructSimple>().Float, ValuesF[i].Float)
119   Операция — ++i
124 Объявляет — FStructArrayView ViewSlice(ViewF);
125 Объявляет — const int32 SlicePositon = 2;
126 Объявляет — const int32 SliceNum = 5;
127 Записывает в ViewSlice значение ViewSlice.Slice(SlicePositon, SliceNum)
128 Вызывает AITEST_EQUAL(TEXT("Incorrect Slice() modified FStructArrayView Num"), SliceNum, ViewSlice.Num())
130 Объявляет — int32 i = SlicePositon;
131 Перебор — for (FStructView StructViewTest : ViewSlice)
133   Вызывает AITEST_EQUAL(TEXT("Slice() modified FStructArrayView element should be the same as correpsonding element in TArray"), StructViewTest.Get<FTestStructSimple>().Float, ValuesF[i].Float)
135   Операция — ++i
139 Возвращает true
```

<a id="sym-967122"></a>

## FStructArrayViewTest::FTest_ConstArrayViewChangeElements::InstantTest

Source/Developer/StructUtilsTestSuite/Private/StructArrayViewTest.cpp, строка 147 · function

```
bool FStructArrayViewTest::FTest_ConstArrayViewChangeElements::InstantTest()
```

AST · строки 147–274

```
149 Объявляет — constexpr float Increment = 10.f;
150 Объявляет — TArray<float> OriginalValues = { 1,2,3,4,5,6,7,8,9,10 };
151 Объявляет — TArray<FTestStructSimple> ValuesF;
152 Перебор — for (float Value : OriginalValues)
154   Вызывает ValuesF.Add(Value)
156 Объявляет — FStructArrayView ViewF(ValuesF);
157 Объявляет — FConstStructArrayView ViewConstF(ViewF);
159 Цикл — for (int32 i = 0; i < ValuesF.Num(); ++i)
161   Обновляет ViewF.GetAt<FTestStructSimple>(i).Float операцией += с 10.f
165 Объявляет — int32 i = 0;
166 Перебор — for (FConstStructView StructViewTest : ViewConstF)
168   Вызывает AITEST_EQUAL(TEXT("FConstStructView should have the same value as TArray"), ValuesF[i].Float, StructViewTest.Get<const FTestStructSimple>().Float)
169   Вызывает AITEST_EQUAL(TEXT("FConstStructArrayView GetAt() should have the same value as TArray"), ValuesF[i].Float, ViewConstF.GetAt<const FTestStructSimple>(i).Float)
170   Вызывает AITEST_TRUE(TEXT("FConstStructArrayView GetPtrAt() should be non Null"), ViewConstF.GetPtrAt<const FTestStructSimple>(i) != nullptr)
171   Вызывает AITEST_EQUAL(TEXT("FConstStructArrayView GetPtrAt() should have the same value as TArray"), ValuesF[i].Float, ViewConstF.GetPtrAt<const FTestStructSimple>(i)->Float)
172   Вызывает AITEST_EQUAL(TEXT("FConstStructArrayView operator[] should have the same value as TArray"), ValuesF[i].Float, ViewConstF[i].Get<const FTestStructSimple>().Float)
173   Вызывает AITEST_EQUAL(TEXT("FConstStructArrayView Element should reflect the change done to it"), ViewConstF.GetAt<const FTestStructSimple>(i).Float, OriginalValues[i] + Increment)
174   Вызывает AITEST_EQUAL(TEXT("FConstStructArrayView Element should point at the same adress in memory as TArray"), (void*)&ValuesF[i], ViewConstF.GetDataAt(i))
176   Операция — ++i
178 Вызывает AITEST_EQUAL(TEXT("FConstStructArrayView should have the same number of elements value as TArray"), i, ViewConstF.Num())
182 Объявляет — FConstStructArrayView ViewLeft(ViewF);
183 Объявляет — const int32 LeftNum = 3;
184 Вызывает ViewLeft.LeftInline(LeftNum)
185 Вызывает AITEST_EQUAL(TEXT("Incorrect LeftInline() modified FConstStructArrayView Num"), LeftNum, ViewLeft.Num())
187 Объявляет — int32 i = 0;
188 Перебор — for (FConstStructView StructViewTest : ViewLeft)
190   Вызывает AITEST_EQUAL(TEXT("LeftInline() modified FConstStructArrayView element should be the same as correpsonding element in TArray"), StructViewTest.Get<const FTestStructSimple>().Float, ValuesF[i].Float)
192   Операция — ++i
197 Объявляет — FConstStructArrayView ViewLeftChop(ViewF);
198 Объявляет — const int32 LeftChopNum = 4;
199 Вызывает ViewLeftChop.LeftChopInline(LeftChopNum)
200 Вызывает AITEST_EQUAL(TEXT("Incorrect LeftChopInline() modified FConstStructArrayView Num"), ViewF.Num() - LeftChopNum, ViewLeftChop.Num())
202 Объявляет — int32 i = 0;
203 Перебор — for (FConstStructView StructViewTest : ViewLeftChop)
205   Вызывает AITEST_EQUAL(TEXT("LeftChopInline() modified FConstStructArrayView element should be the same as correpsonding element in TArray"), StructViewTest.Get<const FTestStructSimple>().Float, ValuesF[i].Float)
207   Операция — ++i
212 Объявляет — FConstStructArrayView ViewRight(ViewF);
213 Объявляет — const int32 RightNum = 2;
214 Вызывает ViewRight.RightInline(RightNum)
215 Вызывает AITEST_EQUAL(TEXT("Incorrect RightInline() modified FConstStructArrayView Num"), RightNum, ViewRight.Num())
217 Объявляет — int32 i = ViewF.Num() - RightNum;
218 Перебор — for (FConstStructView StructViewTest : ViewRight)
220   Вызывает AITEST_EQUAL(TEXT("RightInline() modified FConstStructArrayView element should be the same as correpsonding element in TArray"), StructViewTest.Get<const FTestStructSimple>().Float, ValuesF[i].Float)
222   Операция — ++i
227 Объявляет — FConstStructArrayView ViewRightChop(ViewF);
228 Объявляет — const int32 RightChopNum = 6;
229 Вызывает ViewRightChop.RightChopInline(RightChopNum)
230 Вызывает AITEST_EQUAL(TEXT("Incorrect RightChopInline() modified FConstStructArrayView Num"), ViewF.Num() - RightChopNum, ViewRightChop.Num())
232 Объявляет — int32 i = RightChopNum;
233 Перебор — for (FConstStructView StructViewTest : ViewRightChop)
235   Вызывает AITEST_EQUAL(TEXT("RightChopInline() modified FConstStructArrayView element should be the same as correpsonding element in TArray"), StructViewTest.Get<const FTestStructSimple>().Float, ValuesF[i].Float)
237   Операция — ++i
242 Объявляет — FConstStructArrayView ViewMid(ViewF);
243 Объявляет — const int32 MidPositon = 3;
244 Объявляет — const int32 MidNum = 4;
245 Вызывает ViewMid.MidInline(MidPositon, MidNum)
246 Вызывает AITEST_EQUAL(TEXT("Incorrect MidInline() modified FConstStructArrayView Num"), MidNum, ViewMid.Num())
248 Объявляет — int32 i = MidPositon;
249 Перебор — for (FConstStructView StructViewTest : ViewMid)
251   Вызывает AITEST_EQUAL(TEXT("MidInline() modified FConstStructArrayView element should be the same as correpsonding element in TArray"), StructViewTest.Get<const FTestStructSimple>().Float, ValuesF[i].Float)
253   Операция — ++i
258 Объявляет — FConstStructArrayView ViewSlice(ViewF);
259 Объявляет — const int32 SlicePositon = 2;
260 Объявляет — const int32 SliceNum = 5;
261 Записывает в ViewSlice значение ViewSlice.Slice(SlicePositon, SliceNum)
262 Вызывает AITEST_EQUAL(TEXT("Incorrect Slice() modified FConstStructArrayView Num"), SliceNum, ViewSlice.Num())
264 Объявляет — int32 i = SlicePositon;
265 Перебор — for (FConstStructView StructViewTest : ViewSlice)
267   Вызывает AITEST_EQUAL(TEXT("Slice() modified FConstStructArrayView element should be the same as correpsonding element in TArray"), StructViewTest.Get<const FTestStructSimple>().Float, ValuesF[i].Float)
269   Операция — ++i
273 Возвращает true
```

<a id="sym-967123"></a>

## FStructSharedStructTest::FTest_SharedStructCreate::InstantTest

Source/Developer/StructUtilsTestSuite/Private/StructSharedStructTest.cpp, строка 15 · function

```
bool FStructSharedStructTest::FTest_SharedStructCreate::InstantTest()
```

AST · строки 15–60

```
18 Объявляет — FSharedStruct SharedStruct = FSharedStruct::Make<FTestStructSimpleNonZeroDefault>();
20 Вызывает AITEST_EQUAL("FSharedStruct default initialized from Make should have same value as default constructed", FTestStructSimpleNonZeroDefault(), SharedStruct.Get<FTestStructSimpleNonZeroDefault>())
24 Объявляет — const float Val = 99.f;
25 Объявляет — FTestStructSimple Simple(Val);
27 Объявляет — FSharedStruct SharedStruct = FSharedStruct::Make(Simple);
29 Вызывает AITEST_EQUAL("FSharedStruct initialized from Make should have value of FTestStructSimple its initiliazed from", Val, SharedStruct.Get<FTestStructSimple>().Float)
33 Объявляет — const float Val = 99.f;
34 Объявляет — FTestStructSimple Simple(Val);
36 Объявляет — FSharedStruct SharedStruct = FSharedStruct::Make(FTestStructSimple::StaticStruct(), (uint8*)&Simple);
38 Вызывает AITEST_EQUAL("FSharedStruct initialized from Make should have value of StaticStruct and memory its initiliazed from", Val, SharedStruct.Get<FTestStructSimple>().Float)
42 Объявляет — const float Val = 99.f;
43 Объявляет — FTestStructSimple Simple(Val);
44 Объявляет — FStructView StructView = FStructView::Make(Simple);
45 Объявляет — FSharedStruct SharedStruct = FSharedStruct::Make(StructView);
47 Вызывает AITEST_EQUAL("FSharedStruct initialized from Make should have value of FStructView its initiliazed from", Val, SharedStruct.Get<const FTestStructSimple>().Float)
51 Объявляет — const float Val = 99.f;
52 Объявляет — FTestStructSimple Simple(Val);
54 Объявляет — FSharedStruct SharedStruct = FSharedStruct::Make<FTestStructSimple>(99);
56 Вызывает AITEST_EQUAL("FSharedStruct initialized from Make should have value reflecting TArgs", Val, SharedStruct.Get<FTestStructSimple>().Float)
59 Возвращает true
```

<a id="sym-967124"></a>

## FStructSharedStructTest::FTest_SharedStructBasic::InstantTest

Source/Developer/StructUtilsTestSuite/Private/StructSharedStructTest.cpp, строка 67 · function

```
bool FStructSharedStructTest::FTest_SharedStructBasic::InstantTest()
```

AST · строки 67–124

```
70 Объявляет — FSharedStruct SharedStruct = FSharedStruct::Make<FTestStructSimple>();
71 Объявляет — FSharedStruct SharedStruct2(SharedStruct);
73 Вызывает AITEST_EQUAL("FSharedStruct and FSharedStruct should be equal from copy construction", SharedStruct, SharedStruct2)
77 Объявляет — FSharedStruct SharedStruct = FSharedStruct::Make<FTestStructSimple>();
78 Объявляет — FSharedStruct SharedStruct2;
80 Записывает в SharedStruct2 значение SharedStruct
82 Вызывает AITEST_EQUAL("FSharedStruct and FSharedStruct should be equal from copy asignment", SharedStruct, SharedStruct2)
86 Объявляет — const float Val = 99.f;
88 Объявляет — FSharedStruct SharedStruct = FSharedStruct::Make<FTestStructSimple>();
89 Объявляет — FSharedStruct SharedStruct2(SharedStruct);
91 Записывает в SharedStruct.Get<FTestStructSimple>().Float значение Val
93 Вызывает AITEST_EQUAL("SharedStruct and SharedStruct2 should reflect the same changes to shared FTestStructSimple", SharedStruct.Get<FTestStructSimple>().Float, SharedStruct2.Get<FTestStructSimple>().Float)
97 Объявляет — FSharedStruct SharedStruct;
98 Вызывает AITEST_FALSE("Default constructed FSharedStruct should IsValid() == false", SharedStruct.IsValid())
102 Объявляет — FSharedStruct SharedStruct = FSharedStruct::Make<FTestStructSimple>();
103 Вызывает AITEST_TRUE("FSharedStruct created to a specific struct type should be IsValid()", SharedStruct.IsValid())
107 Объявляет — FSharedStruct SharedStruct1 = FSharedStruct::Make<FTestStructSimple>();
108 Объявляет — FSharedStruct SharedStruct2 = FSharedStruct::Make<FTestStructSimple>();
109 Объявляет — const bool bEqual = SharedStruct1 == SharedStruct2;
110 Вызывает AITEST_FALSE("FSharedStruct operator== should compare what is shared and not what it contains", bEqual)
114 Объявляет — FSharedStruct SharedStruct1 = FSharedStruct::Make<FTestStructSimple>();
115 Объявляет — FSharedStruct SharedStruct2 = FSharedStruct::Make<FTestStructSimple>();
116 Объявляет — TArray<FSharedStruct> Array;
117 Вызывает Array.Add(SharedStruct1)
119 Вызывает AITEST_TRUE("FSharedStruct should support TArray", Array.Contains(SharedStruct1))
120 Вызывает AITEST_FALSE("FSharedStruct should support TArray", Array.Contains(SharedStruct2))
123 Возвращает true
```

<a id="sym-967125"></a>

## FStructSharedStructTest::FTest_ConstSharedStructCreate::InstantTest

Source/Developer/StructUtilsTestSuite/Private/StructSharedStructTest.cpp, строка 131 · function

```
bool FStructSharedStructTest::FTest_ConstSharedStructCreate::InstantTest()
```

AST · строки 131–176

```
134 Объявляет — FConstSharedStruct SharedStruct = FConstSharedStruct::Make<FTestStructSimpleNonZeroDefault>();
136 Вызывает AITEST_EQUAL("FConstSharedStruct default initialized from Make should have same value as default constructed", FTestStructSimpleNonZeroDefault(), SharedStruct.Get<const FTestStructSimpleNonZeroDefault>())
140 Объявляет — const float Val = 99.f;
141 Объявляет — FTestStructSimple Simple(Val);
143 Объявляет — FConstSharedStruct SharedStruct = FConstSharedStruct::Make(Simple);
145 Вызывает AITEST_EQUAL("FConstSharedStruct initialized from Make should have value of FTestStructSimple its initiliazed from", Val, SharedStruct.Get<const FTestStructSimple>().Float)
149 Объявляет — const float Val = 99.f;
150 Объявляет — FTestStructSimple Simple(Val);
152 Объявляет — FConstSharedStruct ConstSharedStruct = FConstSharedStruct::Make(FTestStructSimple::StaticStruct(), (uint8*)&Simple);
154 Вызывает AITEST_EQUAL("FConstSharedStruct initialized from Make should have value of StaticStruct and memory its initiliazed from", Val, ConstSharedStruct.Get<const FTestStructSimple>().Float)
158 Объявляет — const float Val = 99.f;
159 Объявляет — FTestStructSimple Simple(Val);
160 Объявляет — FStructView StructView = FStructView::Make(Simple);
161 Объявляет — FConstSharedStruct ConstSharedStruct = FConstSharedStruct::Make(StructView);
163 Вызывает AITEST_EQUAL("FConstSharedStruct initialized from Make should have value of FStructView its initiliazed from", Val, ConstSharedStruct.Get<const FTestStructSimple>().Float)
167 Объявляет — const float Val = 99.f;
168 Объявляет — FTestStructSimple Simple(Val);
170 Объявляет — FConstSharedStruct ConstSharedStruct = FConstSharedStruct::Make<FTestStructSimple>(99);
172 Вызывает AITEST_EQUAL("FConstSharedStruct initialized from Make should have value reflecting TArgs", Val, ConstSharedStruct.Get<const FTestStructSimple>().Float)
175 Возвращает true
```

<a id="sym-967126"></a>

## FStructSharedStructTest::FTest_ConstSharedStructBasic::InstantTest

Source/Developer/StructUtilsTestSuite/Private/StructSharedStructTest.cpp, строка 183 · function

```
bool FStructSharedStructTest::FTest_ConstSharedStructBasic::InstantTest()
```

AST · строки 183–256

```
186 Объявляет — FConstSharedStruct ConstSharedStruct = FConstSharedStruct::Make<FTestStructSimple>();
187 Объявляет — FConstSharedStruct ConstSharedStruct2(ConstSharedStruct);
189 Вызывает AITEST_EQUAL("FConstSharedStruct and FConstSharedStruct should be equal from copy construction", ConstSharedStruct, ConstSharedStruct2)
193 Объявляет — FConstSharedStruct ConstSharedStruct = FConstSharedStruct::Make<FTestStructSimple>();
194 Объявляет — FConstSharedStruct ConstSharedStruct2;
196 Записывает в ConstSharedStruct2 значение ConstSharedStruct
198 Вызывает AITEST_EQUAL("FConstSharedStruct and FConstSharedStruct should be equal from copy asignment", ConstSharedStruct, ConstSharedStruct2)
202 Объявляет — FSharedStruct SharedStruct = FSharedStruct::Make<FTestStructSimple>();
203 Объявляет — FConstSharedStruct ConstSharedStruct(SharedStruct);
205 Вызывает AITEST_TRUE("FSharedStruct and FConstSharedStruct should be equal from copy construction", SharedStruct == ConstSharedStruct)
209 Объявляет — FSharedStruct SharedStruct = FSharedStruct::Make<FTestStructSimple>();
210 Объявляет — FConstSharedStruct ConstSharedStruct;
212 Записывает в ConstSharedStruct значение SharedStruct
214 Вызывает AITEST_TRUE("FSharedStruct and FConstSharedStruct should be equal from copy asignment", SharedStruct == ConstSharedStruct)
218 Объявляет — const float Val = 99.f;
220 Объявляет — FSharedStruct SharedStruct = FSharedStruct::Make<FTestStructSimple>();
221 Объявляет — FConstSharedStruct ConstSharedStruct(SharedStruct);
223 Записывает в SharedStruct.Get<FTestStructSimple>().Float значение Val
225 Вызывает AITEST_EQUAL("FSharedStruct and FConstSharedStruct should reflect the same changes to shared FTestStructSimple", SharedStruct.Get<FTestStructSimple>().Float, ConstSharedStruct.Get<const FTestStructSimple>().Float)
229 Объявляет — FConstSharedStruct ConstSharedStruct;
230 Вызывает AITEST_FALSE("Default constructed FConstSharedStruct should IsValid() == false", ConstSharedStruct.IsValid())
234 Объявляет — FConstSharedStruct ConstSharedStruct = FConstSharedStruct::Make<FTestStructSimple>();
235 Вызывает AITEST_TRUE("FConstSharedStruct created to a specific struct type should be IsValid()", ConstSharedStruct.IsValid())
239 Объявляет — FConstSharedStruct ConstSharedStruct1 = FConstSharedStruct::Make<FTestStructSimple>();
240 Объявляет — FConstSharedStruct ConstSharedStruct2 = FConstSharedStruct::Make<FTestStructSimple>();
241 Объявляет — const bool bEqual = ConstSharedStruct1 == ConstSharedStruct2;
242 Вызывает AITEST_FALSE("FConstSharedStruct operator== should compare what is shared and not what it contains", bEqual)
246 Объявляет — FConstSharedStruct ConstSharedStruct1 = FConstSharedStruct::Make<FTestStructSimple>();
247 Объявляет — FConstSharedStruct ConstSharedStruct2 = FConstSharedStruct::Make<FTestStructSimple>();
248 Объявляет — TArray<FConstSharedStruct> Array;
249 Вызывает Array.Add(ConstSharedStruct1)
251 Вызывает AITEST_TRUE("FConstSharedStruct should support TArray", Array.Contains(ConstSharedStruct1))
252 Вызывает AITEST_FALSE("FConstSharedStruct should support TArray", Array.Contains(ConstSharedStruct2))
255 Возвращает true
```

<a id="sym-967127"></a>

## FStructSharedStructTest::FTest_TSharedStructBasic::InstantTest

Source/Developer/StructUtilsTestSuite/Private/StructSharedStructTest.cpp, строка 263 · function

```
bool FStructSharedStructTest::FTest_TSharedStructBasic::InstantTest()
```

AST · строки 263–318

```
266 Объявляет — TSharedStruct<FTestStructSimple> SharedStruct = TSharedStruct<FTestStructSimple>::Make();
267 Объявляет — TSharedStruct<FTestStructSimple> SharedStruct2(SharedStruct);
269 Вызывает AITEST_EQUAL("TSharedStruct and TSharedStruct should be equal from copy construction", SharedStruct, SharedStruct2)
273 Объявляет — TSharedStruct<FTestStructSimple> SharedStruct = TSharedStruct<FTestStructSimple>::Make();
274 Объявляет — TSharedStruct<FTestStructSimple> SharedStruct2;
276 Записывает в SharedStruct2 значение SharedStruct
278 Вызывает AITEST_EQUAL("TSharedStruct and TSharedStruct should be equal from copy asignment", SharedStruct, SharedStruct2)
281 Объявляет — constexpr float Val = 99.f;
283 Объявляет — TSharedStruct<FTestStructSimple> SharedStruct1 = TSharedStruct<FTestStructSimple>::Make();
284 Объявляет — TSharedStruct<FTestStructSimple> SharedStruct2(SharedStruct1);
286 Записывает в SharedStruct1.Get<FTestStructSimple>().Float значение Val
287 Вызывает AITEST_EQUAL("FSharedStruct and TSharedStruct should reflect the same changes to shared FTestStructSimple", SharedStruct1.Get().Float, SharedStruct2.Get().Float)
291 Объявляет — TSharedStruct<FTestStructSimple> SharedStructTemplated;
292 Вызывает AITEST_FALSE("Default constructed TSharedStruct should IsValid() == false", SharedStructTemplated.IsValid())
296 Объявляет — TSharedStruct<FTestStructSimple> SharedStructTemplated = TSharedStruct<FTestStructSimple>::Make();
297 Вызывает AITEST_TRUE("TSharedStruct created to a specific struct type should be IsValid()", SharedStructTemplated.IsValid())
301 Объявляет — TSharedStruct<FTestStructSimple> SharedStructTemplated1 = TSharedStruct<FTestStructSimple>::Make();
302 Объявляет — TSharedStruct<FTestStructSimple> SharedStructTemplated2 = TSharedStruct<FTestStructSimple>::Make();
303 Объявляет — const bool bEqual = SharedStructTemplated1 == SharedStructTemplated2;
304 Вызывает AITEST_FALSE("TSharedStruct operator== should compare what is shared and not what it contains", bEqual)
308 Объявляет — TSharedStruct<FTestStructSimple> SharedStructTemplated1 = TSharedStruct<FTestStructSimple>::Make();
309 Объявляет — TSharedStruct<FTestStructSimple> SharedStructTemplated2 = TSharedStruct<FTestStructSimple>::Make();
310 Объявляет — TArray<TSharedStruct<FTestStructSimple>> Array;
311 Вызывает Array.Add(SharedStructTemplated1)
313 Вызывает AITEST_TRUE("TSharedStruct should support TArray", Array.Contains(SharedStructTemplated1))
314 Вызывает AITEST_FALSE("TSharedStruct should support TArray", Array.Contains(SharedStructTemplated2))
317 Возвращает true
```

<a id="sym-967128"></a>

## FStructSharedStructTest::FTest_TConstSharedStructBasic::InstantTest

Source/Developer/StructUtilsTestSuite/Private/StructSharedStructTest.cpp, строка 325 · function

```
bool FStructSharedStructTest::FTest_TConstSharedStructBasic::InstantTest()
```

AST · строки 325–418

```
328 Объявляет — TConstSharedStruct<FTestStructSimple> SharedStruct1 = TConstSharedStruct<FTestStructSimple>::Make();
329 Объявляет — TConstSharedStruct<FTestStructSimple> SharedStruct2(SharedStruct1);
331 Вызывает AITEST_EQUAL("TConstSharedStruct and TConstSharedStruct should be equal from copy construction", SharedStruct1, SharedStruct2)
335 Объявляет — TSharedStruct<FTestStructSimple> SharedStruct1 = TSharedStruct<FTestStructSimple>::Make();
336 Объявляет — TConstSharedStruct<FTestStructSimple> SharedStruct2(SharedStruct1);
338 Объявляет — const bool bEqual = SharedStruct1 == SharedStruct2;
339 Объявляет — const bool bNotEqual = SharedStruct1 != SharedStruct2;
340 Вызывает AITEST_TRUE("TConstSharedStruct and TSharedStruct should be equal from copy construction", bEqual)
341 Вызывает AITEST_FALSE("TConstSharedStruct and TSharedStruct should be equal from copy construction", bNotEqual)
345 Объявляет — TConstSharedStruct<FTestStructSimple> SharedStruct1 = TConstSharedStruct<FTestStructSimple>::Make();
346 Объявляет — TConstSharedStruct<FTestStructSimple> SharedStruct2;
348 Записывает в SharedStruct2 значение SharedStruct1
350 Вызывает AITEST_EQUAL("TConstSharedStruct and TConstSharedStruct should be equal from copy asignment", SharedStruct1, SharedStruct2)
354 Объявляет — TSharedStruct<FTestStructSimple> SharedStruct1 = TSharedStruct<FTestStructSimple>::Make();
355 Объявляет — TConstSharedStruct<FTestStructSimple> SharedStruct2;
357 Записывает в SharedStruct2 значение SharedStruct1
358 Объявляет — const bool bEqual = SharedStruct1 == SharedStruct2;
359 Объявляет — const bool bNotEqual = SharedStruct1 != SharedStruct2;
360 Вызывает AITEST_TRUE("TSharedStruct and TConstSharedStruct should be equal from copy asignment", bEqual)
361 Вызывает AITEST_FALSE("TSharedStruct and TConstSharedStruct should be equal from copy asignment", bNotEqual)
365 Объявляет — constexpr float Val = 99.f;
367 Объявляет — TConstSharedStruct<FTestStructSimple> SharedStruct1 = TConstSharedStruct<FTestStructSimple>::Make(Val);
368 Объявляет — TConstSharedStruct<FTestStructSimple> SharedStruct2(SharedStruct1);
370 Вызывает AITEST_EQUAL("TConstSharedStruct and TConstSharedStruct should reflect the same changes to shared FTestStructSimple", SharedStruct1.Get().Float, SharedStruct2.Get().Float)
371 Вызывает AITEST_EQUAL("TConstSharedStruct and TConstSharedStruct should reflect the same changes to shared FTestStructSimple", SharedStruct1.GetPtr()->Float, SharedStruct2.GetPtr()->Float)
372 Вызывает AITEST_EQUAL("TConstSharedStruct and TConstSharedStruct should reflect the same changes to shared FTestStructSimple", SharedStruct1.Get<FTestStructSimple>().Float, SharedStruct2.Get<const FTestStructSimple>().Float)
373 Вызывает AITEST_EQUAL("TConstSharedStruct and TConstSharedStruct should reflect the same changes to shared FTestStructSimple", SharedStruct1.GetPtr<FTestStructSimple>()->Float, SharedStruct2.GetPtr<const FTestStructSimple>()->Float)
377 Объявляет — TConstSharedStruct<FTestStructSimple> SharedStructTemplated;
378 Вызывает AITEST_FALSE("Default constructed TConstSharedStruct should IsValid() == false", SharedStructTemplated.IsValid())
382 Объявляет — TConstSharedStruct<FTestStructSimple> SharedStructTemplated = TConstSharedStruct<FTestStructSimple>::Make();
383 Вызывает AITEST_TRUE("TConstSharedStruct created to a specific struct type should be IsValid()", SharedStructTemplated.IsValid())
387 Объявляет — TConstSharedStruct<FTestStructSimple> SharedStructTemplated1 = TConstSharedStruct<FTestStructSimple>::Make();
388 Объявляет — TConstSharedStruct<FTestStructSimple> SharedStructTemplated2 = TConstSharedStruct<FTestStructSimple>::Make();
389 Объявляет — const bool bEqual = SharedStructTemplated1 == SharedStructTemplated2;
390 Вызывает AITEST_FALSE("TConstSharedStruct operator== should compare what is shared and not what it contains", bEqual)
394 Объявляет — TSharedStruct<FTestStructSimple> SharedStructTemplated1 = TSharedStruct<FTestStructSimple>::Make();
395 Объявляет — TConstSharedStruct<FTestStructSimple> SharedStructTemplated2 = TConstSharedStruct<FTestStructSimple>::Make();
396 Объявляет — const bool bEqual = SharedStructTemplated1 == SharedStructTemplated2;
397 Вызывает AITEST_FALSE("TConstSharedStruct operator== should compare what is shared and not what it contains", bEqual)
401 Объявляет — TConstSharedStruct<FTestStructSimple> SharedStructTemplated1 = TConstSharedStruct<FTestStructSimple>::Make();
402 Объявляет — TSharedStruct<FTestStructSimple> SharedStructTemplated2 = TSharedStruct<FTestStructSimple>::Make();
403 Объявляет — const bool bEqual = SharedStructTemplated1 == SharedStructTemplated2;
404 Вызывает AITEST_FALSE("TConstSharedStruct operator== should compare what is shared and not what it contains", bEqual)
408 Объявляет — TConstSharedStruct<FTestStructSimple> SharedStructTemplated1 = TConstSharedStruct<FTestStructSimple>::Make();
409 Объявляет — TConstSharedStruct<FTestStructSimple> SharedStructTemplated2 = TConstSharedStruct<FTestStructSimple>::Make();
410 Объявляет — TArray<TConstSharedStruct<FTestStructSimple>> Array;
411 Вызывает Array.Add(SharedStructTemplated1)
413 Вызывает AITEST_TRUE("TSharedStruct should support TArray", Array.Contains(SharedStructTemplated1))
414 Вызывает AITEST_FALSE("TSharedStruct should support TArray", Array.Contains(SharedStructTemplated2))
417 Возвращает true
```

<a id="sym-967129"></a>

## FStructSharedStructTest::FTest_SharedStructDestruction::InstantTest

Source/Developer/StructUtilsTestSuite/Private/StructSharedStructTest.cpp, строка 425 · function

```
bool FStructSharedStructTest::FTest_SharedStructDestruction::InstantTest()
```

AST · строки 425–443

```
427 Объявляет — int32 NumConstructedStructBefore = FTestStructNonTrivialDestructor::NumConstructed;
429 Объявляет — FTestStructNonTrivialDestructor Struct;
430 Вызывает AITEST_EQUAL("Number of constructed FTestStructNonTrivialDestructor should have increased by 1 after local struct ctor", FTestStructNonTrivialDestructor::NumConstructed, NumConstructedStructBefore+1)
432 Вызывает AITEST_EQUAL("Number of constructed FTestStructNonTrivialDestructor should be decreased by 1 after local struct dtor", FTestStructNonTrivialDestructor::NumConstructed, NumConstructedStructBefore)
434 Записывает в NumConstructedStructBefore значение FTestStructNonTrivialDestructor::NumConstructed
436 Объявляет — FTestStructNonTrivialDestructor Struct;
437 Объявляет — FSharedStruct SharedStruct = FSharedStruct::Make(Struct);
438 Вызывает AITEST_EQUAL("Number of constructed FTestStructNonTrivialDestructor should have increased by 2 after local struct and shared struct ctors", FTestStructNonTrivialDestructor::NumConstructed, NumConstructedStructBefore+2)
440 Вызывает AITEST_EQUAL("Number of constructed FTestStructNonTrivialDestructor should be decreased by 2 after local struct and shared struct dtors", FTestStructNonTrivialDestructor::NumConstructed, NumConstructedStructBefore)
442 Возвращает true
```

<a id="sym-967130"></a>

## GetTypeHash

Source/Developer/StructUtilsTestSuite/Private/StructUtilsTestTypes.cpp, строка 7 · function

```
uint32 GetTypeHash(const FTestStructHashable1 & other)
```

AST · строки 7–10

```
9 Возвращает FCrc::MemCrc32(&other, sizeof(FTestStructHashable1))
```

<a id="sym-967131"></a>

## GetTypeHash

Source/Developer/StructUtilsTestSuite/Private/StructUtilsTestTypes.cpp, строка 12 · function

```
uint32 GetTypeHash(const FTestStructHashable2 & other)
```

AST · строки 12–15

```
14 Возвращает FCrc::MemCrc32(&other, sizeof(FTestStructHashable2))
```

<a id="sym-967132"></a>

## FInstancedStructTest::FTest_StructViewCreate::InstantTest

Source/Developer/StructUtilsTestSuite/Private/StructViewTest.cpp, строка 15 · function

```
bool FInstancedStructTest::FTest_StructViewCreate::InstantTest()
```

AST · строки 15–42

```
18 Объявляет — FTestStructSimple TestStruct;
20 Объявляет — TStructView<FTestStructSimpleBase> StructView;
21 Записывает в StructView значение TStructView<FTestStructSimpleBase>(TestStruct)
23 Вызывает AITEST_EQUAL( "TStructView initialized from a value who's type is a child of the templated type should return the child type, not the templated type when calling GetScriptStruct()", StructView.GetScriptStruct(), FTestStructSimple::StaticStruct())
30 Объявляет — FTestStructSimple TestStruct;
32 Объявляет — TConstStructView<FTestStructSimpleBase> ConstStructView;
33 Записывает в ConstStructView значение TConstStructView<FTestStructSimpleBase>(TestStruct)
35 Вызывает AITEST_EQUAL( "TConstStructView initialized from a value who's type is a child of the templated type should return the child type, not the templated type when calling GetScriptStruct()", ConstStructView.GetScriptStruct(), FTestStructSimple::StaticStruct())
41 Возвращает true
```

<a id="sym-967133"></a>

## IStructUtilsTestSuiteModule::Get

Source/Developer/StructUtilsTestSuite/Public/StructUtilsTestSuiteModule.h, строка 21 · function

```
IStructUtilsTestSuiteModule & IStructUtilsTestSuiteModule::Get()
```

Границы Ctags · строки 21–24

```
23 Возвращает FModuleManager::LoadModuleChecked<IStructUtilsTestSuiteModule>("StructUtilsTestSuite")
```

<a id="sym-967134"></a>

## IStructUtilsTestSuiteModule::IsAvailable

Source/Developer/StructUtilsTestSuite/Public/StructUtilsTestSuiteModule.h, строка 31 · function

```
bool IStructUtilsTestSuiteModule::IsAvailable()
```

AST · строки 31–34

```
33 Возвращает FModuleManager::Get().IsModuleLoaded("StructUtilsTestSuite")
```

<a id="sym-967135"></a>

## FTestStructSimple::FTestStructSimple

Source/Developer/StructUtilsTestSuite/Public/StructUtilsTestTypes.h, строка 20 · prototype

```
FTestStructSimple::FTestStructSimple()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-967136"></a>

## FTestStructSimple::FTestStructSimple

Source/Developer/StructUtilsTestSuite/Public/StructUtilsTestTypes.h, строка 21 · function

```
FTestStructSimple::FTestStructSimple(const float InFloat)
```

AST · строки 21–21

```
21 Инициализирует — : Float(InFloat)
21 Пустое тело функции.
```

<a id="sym-967137"></a>

## FTestStructSimple::operator ==

Source/Developer/StructUtilsTestSuite/Public/StructUtilsTestTypes.h, строка 23 · function

```
bool FTestStructSimple::operator ==(const FTestStructSimple & Other) const
```

Результат определяет оператор == для левого операнда Float и правого операнда Other.Float.

AST · строки 23–26

```
25 Возвращает Float == Other.Float
```

<a id="sym-967138"></a>

## FTestStructSimpleNonZeroDefault::FTestStructSimpleNonZeroDefault

Source/Developer/StructUtilsTestSuite/Public/StructUtilsTestTypes.h, строка 37 · prototype

```
FTestStructSimpleNonZeroDefault::FTestStructSimpleNonZeroDefault()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-967139"></a>

## FTestStructSimpleNonZeroDefault::operator ==

Source/Developer/StructUtilsTestSuite/Public/StructUtilsTestTypes.h, строка 39 · function

```
bool FTestStructSimpleNonZeroDefault::operator ==(const FTestStructSimpleNonZeroDefault & Other) const
```

AST · строки 39–42

```
41 Возвращает Float == Other.Float && Bool == Other.Bool
```

<a id="sym-967140"></a>

## FTestStructSimpleNonZeroDefault::operator !=

Source/Developer/StructUtilsTestSuite/Public/StructUtilsTestTypes.h, строка 44 · function

```
bool FTestStructSimpleNonZeroDefault::operator !=(const FTestStructSimpleNonZeroDefault & Other) const
```

AST · строки 44–47

```
46 Возвращает !operator==(Other)
```

<a id="sym-967141"></a>

## FTestStructComplex::FTestStructComplex

Source/Developer/StructUtilsTestSuite/Public/StructUtilsTestTypes.h, строка 60 · prototype

```
FTestStructComplex::FTestStructComplex()
```

Явное объявление · строки 60–60

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-967142"></a>

## FTestStructComplex::FTestStructComplex

Source/Developer/StructUtilsTestSuite/Public/StructUtilsTestTypes.h, строка 61 · function

```
FTestStructComplex::FTestStructComplex(const FString & InString)
```

AST · строки 61–61

```
61 Инициализирует — : String(InString)
61 Пустое тело функции.
```

<a id="sym-967143"></a>

## FTestStructSimple1::FTestStructSimple1

Source/Developer/StructUtilsTestSuite/Public/StructUtilsTestTypes.h, строка 75 · prototype

```
FTestStructSimple1::FTestStructSimple1()
```

Явное объявление · строки 75–75

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-967144"></a>

## FTestStructSimple2::FTestStructSimple2

Source/Developer/StructUtilsTestSuite/Public/StructUtilsTestTypes.h, строка 86 · prototype

```
FTestStructSimple2::FTestStructSimple2()
```

Явное объявление · строки 86–86

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-967145"></a>

## FTestStructSimple3::FTestStructSimple3

Source/Developer/StructUtilsTestSuite/Public/StructUtilsTestTypes.h, строка 97 · prototype

```
FTestStructSimple3::FTestStructSimple3()
```

Явное объявление · строки 97–97

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-967146"></a>

## FTestStructSimple4::FTestStructSimple4

Source/Developer/StructUtilsTestSuite/Public/StructUtilsTestTypes.h, строка 108 · prototype

```
FTestStructSimple4::FTestStructSimple4()
```

Явное объявление · строки 108–108

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-967147"></a>

## FTestStructSimple5::FTestStructSimple5

Source/Developer/StructUtilsTestSuite/Public/StructUtilsTestTypes.h, строка 119 · prototype

```
FTestStructSimple5::FTestStructSimple5()
```

Явное объявление · строки 119–119

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-967148"></a>

## FTestStructSimple6::FTestStructSimple6

Source/Developer/StructUtilsTestSuite/Public/StructUtilsTestTypes.h, строка 130 · prototype

```
FTestStructSimple6::FTestStructSimple6()
```

Явное объявление · строки 130–130

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-967149"></a>

## FTestStructSimple7::FTestStructSimple7

Source/Developer/StructUtilsTestSuite/Public/StructUtilsTestTypes.h, строка 141 · prototype

```
FTestStructSimple7::FTestStructSimple7()
```

Явное объявление · строки 141–141

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-967150"></a>

## FTestStructHashable1::FTestStructHashable1

Source/Developer/StructUtilsTestSuite/Public/StructUtilsTestTypes.h, строка 152 · prototype

```
FTestStructHashable1::FTestStructHashable1()
```

Явное объявление · строки 152–152

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-967151"></a>

## GetTypeHash

Source/Developer/StructUtilsTestSuite/Public/StructUtilsTestTypes.h, строка 158 · prototype

```
uint32 GetTypeHash(const FTestStructHashable1 & other)
```

[Разбор связанной реализации](symbols-0968.md#sym-967130)

<a id="sym-967152"></a>

## FTestStructHashable2::FTestStructHashable2

Source/Developer/StructUtilsTestSuite/Public/StructUtilsTestTypes.h, строка 165 · prototype

```
FTestStructHashable2::FTestStructHashable2()
```

Явное объявление · строки 165–165

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-967153"></a>

## GetTypeHash

Source/Developer/StructUtilsTestSuite/Public/StructUtilsTestTypes.h, строка 171 · prototype

```
uint32 GetTypeHash(const FTestStructHashable2 & other)
```

[Разбор связанной реализации](symbols-0968.md#sym-967131)

<a id="sym-967154"></a>

## FTestStructNonTrivialDestructor::FTestStructNonTrivialDestructor

Source/Developer/StructUtilsTestSuite/Public/StructUtilsTestTypes.h, строка 178 · function

```
FTestStructNonTrivialDestructor::FTestStructNonTrivialDestructor()
```

AST · строки 178–181

```
180 Операция — NumConstructed++
```

<a id="sym-967155"></a>

## FTestStructNonTrivialDestructor::~FTestStructNonTrivialDestructor

Source/Developer/StructUtilsTestSuite/Public/StructUtilsTestTypes.h, строка 183 · function

```
FTestStructNonTrivialDestructor::~FTestStructNonTrivialDestructor()
```

AST · строки 183–186

```
185 Операция — NumConstructed--
```

<a id="sym-967156"></a>

## FCmdLineParameters::FCmdLineParameters

Source/Developer/SubmitToolCore/Private/CommandLine/CmdLineParameters.cpp, строка 12 · function

```
FCmdLineParameters::FCmdLineParameters()
```

AST · строки 12–15

```
13 Инициализирует — : Parameters(FSubmitToolCmdLine::SubmitToolCmdLineArgs)
14 Пустое тело функции.
```

<a id="sym-967157"></a>

## FCmdLineParameters::InitializeParameters

Source/Developer/SubmitToolCore/Private/CommandLine/CmdLineParameters.cpp, строка 17 · function

```
const TCHAR * FCmdLineParameters::InitializeParameters() const
```

AST · строки 17–25

```
19 Вызывает UE_LOGF(LogSubmitTool, Log, "Original command line: %ls", FCommandLine::Get())
20 Вызывает ConfigurePerforce()
21 Вызывает ConfigureCoreLimit()
22 Вызывает ConfigureTrace()
23 Вызывает UE_LOGF(LogSubmitTool, Log, "Modified command line: %ls", FCommandLine::Get())
24 Возвращает FCommandLine::Get()
```

<a id="sym-967158"></a>

## FCmdLineParameters::ConfigureCoreLimit

Source/Developer/SubmitToolCore/Private/CommandLine/CmdLineParameters.cpp, строка 27 · function

```
void FCmdLineParameters::ConfigureCoreLimit() const
```

AST · строки 27–35

```
30 Объявляет — FString CommandLine = FCommandLine::Get();
31 Если (CommandLine.Find("-corelimit") == INDEX_NONE)
33   Вызывает FCommandLine::Append(TEXT(" -corelimit=16"))
```

<a id="sym-967159"></a>

## FCmdLineParameters::ConfigurePerforce

Source/Developer/SubmitToolCore/Private/CommandLine/CmdLineParameters.cpp, строка 37 · function

```
void FCmdLineParameters::ConfigurePerforce() const
```

AST · строки 37–139

```
39 Объявляет — const TCHAR* CommandLine = FCommandLine::Get();
41 Объявляет — FString ServerAndPort;
42 Объявляет — FString UserName;
43 Объявляет — FString ClientName;
46 Объявляет — int32 NumParameters = 0;
47 Обновляет NumParameters операцией += с FParse::Value(CommandLine, *FSubmitToolCmdLine::P4Server, ServerAndPort)
48 Обновляет NumParameters операцией += с FParse::Value(CommandLine, *FSubmitToolCmdLine::P4User, UserName)
49 Обновляет NumParameters операцией += с FParse::Value(CommandLine, *FSubmitToolCmdLine::P4Client, ClientName)
51 Вызывает UE_LOGF(LogSubmitTool, Log, "Perforce parameters after reading command line: Server: '%ls' | User: '%ls' | Workspace: '%ls'", *ServerAndPort, *UserName, *ClientName)
52 Если (NumParameters == 3)
54   Завершает вызов без значения
59 Объявляет — TArray<FString, TInlineAllocator<3>> ConfigFilenames;
60 Если (FString Filename = FPlatformMisc::GetEnvironmentVariable(TEXT("P4CONFIG")); !Filename.IsEmpty())
62   Вызывает ConfigFilenames.Add(MoveTemp(Filename))
64 Иначе
66   Вызывает ConfigFilenames.Append({"p4config.txt", ".p4config.txt", ".p4config"})
68 Перебор — for (const FString& P4ConfigFilename : ConfigFilenames)
70   Объявляет — FString P4ConfigFilePath = FPaths::RootDir() / P4ConfigFilename;
71   Если (IFileManager::Get().FileExists(*P4ConfigFilePath))
73     Вызывает FFileHelper::LoadFileToStringWithLineVisitor( *P4ConfigFilePath, [&NumParameters, &ServerAndPort, &UserName, &ClientName](FStringView Line) { using namespace UE::String; TArray<FStringView, TInlineAllocator<2>> Tokens; ParseTokens(Line, '=', Tokens, EParseTokensOptions::Trim | EParseTokensOptions::SkipEmpty); if (Tokens.Num() != 2) { return; } if (Tokens[0] == TEXTVIEW("P4PORT")) { if (ServerAndPort.IsEmpty()) { ++NumParameters; ServerAndPort = Tokens[1]; FCommandLine::Append(*WriteToString<128>(" -", FSubmitToolCmdLine::P4Server, " ", ServerAndPort)); } } else if (Tokens[0] == TEXTVIEW("P4USER")) { if (UserName.IsEmpty()) { ++NumParameters; UserName = Tokens[1]; FCommandLine::Append(*WriteToString<128>(" -", FSubmitToolCmdLine::P4User, " ", UserName)); } } else if (Tokens[0] == TEXTVIEW("P4CLIENT")) { if (ClientName.IsEmpty()) { ++NumParameters; ClientName = Tokens[1]; FCommandLine::Append(*WriteToString<128>(" -", FSubmitToolCmdLine::P4Client, " ", ClientName)); } } })
112     Вызывает UE_LOGF(LogSubmitTool, Log, "Perforce parameters after reading file \"%ls\": Server: '%ls' | User: '%ls' | Workspace: '%ls'", *P4ConfigFilePath, *ServerAndPort, *UserName, *ClientName)
114     Если (NumParameters == 3)
116       Завершает вызов без значения
122 Если (ServerAndPort.IsEmpty())
124   Записывает в ServerAndPort значение FPlatformMisc::GetEnvironmentVariable(TEXT("P4PORT"))
125   Вызывает FCommandLine::Append(*WriteToString<128>(" -", FSubmitToolCmdLine::P4Server, " ", ServerAndPort))
127 Если (UserName.IsEmpty())
129   Записывает в UserName значение FPlatformMisc::GetEnvironmentVariable(TEXT("P4USER"))
130   Вызывает FCommandLine::Append(*WriteToString<128>(" -", FSubmitToolCmdLine::P4User, " ", UserName))
132 Если (ClientName.IsEmpty())
134   Записывает в ClientName значение FPlatformMisc::GetEnvironmentVariable(TEXT("P4CLIENT"))
134   Операция — ;
135   Вызывает FCommandLine::Append(*WriteToString<128>(" -", FSubmitToolCmdLine::P4Client, " ", ClientName))
137 Вызывает UE_LOGF(LogSubmitTool, Log, "Perforce parameters after reading environment variables: Server: '%ls' | User: '%ls' | Workspace: '%ls'", *ServerAndPort, *UserName, *ClientName)
```

<a id="sym-967160"></a>

## FCmdLineParameters::ConfigurePerforce::__anonca139e250102

Source/Developer/SubmitToolCore/Private/CommandLine/CmdLineParameters.cpp, строка 76 · function

```
FCmdLineParameters::ConfigurePerforce::__anonca139e250102(FStringView Line)
```

Лямбда AST · строки 76–111

```
75 Захват лямбды — [&NumParameters, &ServerAndPort, &UserName, &ClientName]
77 Объявляет — using namespace UE::String;
78 Объявляет — TArray<FStringView, TInlineAllocator<2>> Tokens;
79 Вызывает ParseTokens(Line, '=', Tokens, EParseTokensOptions::Trim | EParseTokensOptions::SkipEmpty)
80 Если (Tokens.Num() != 2)
82   Завершает вызов без значения
84 Если (Tokens[0] == TEXTVIEW("P4PORT"))
86   Если (ServerAndPort.IsEmpty())
88     Операция — ++NumParameters
89     Записывает в ServerAndPort значение Tokens[1]
90     Вызывает FCommandLine::Append(*WriteToString<128>(" -", FSubmitToolCmdLine::P4Server, " ", ServerAndPort))
93 Иначе
93   Если (Tokens[0] == TEXTVIEW("P4USER"))
95     Если (UserName.IsEmpty())
97       Операция — ++NumParameters
98       Записывает в UserName значение Tokens[1]
99       Вызывает FCommandLine::Append(*WriteToString<128>(" -", FSubmitToolCmdLine::P4User, " ", UserName))
102   Иначе
102     Если (Tokens[0] == TEXTVIEW("P4CLIENT"))
104       Если (ClientName.IsEmpty())
106         Операция — ++NumParameters
107         Записывает в ClientName значение Tokens[1]
108         Вызывает FCommandLine::Append(*WriteToString<128>(" -", FSubmitToolCmdLine::P4Client, " ", ClientName))
```

<a id="sym-967161"></a>

## FCmdLineParameters::ConfigureTrace

Source/Developer/SubmitToolCore/Private/CommandLine/CmdLineParameters.cpp, строка 142 · function

```
void FCmdLineParameters::ConfigureTrace() const
```

AST · строки 142–156

```
145 Объявляет — FString CommandLine = FCommandLine::Get();
146 Если (CommandLine.Find("-trace") == INDEX_NONE)
148   Объявляет — FString TraceFile = FPaths::Combine(FPaths::ProjectLogDir(), "SubmitTool.utrace");
149   Записывает в TraceFile значение FPaths::ConvertRelativePathToFull(TraceFile)
150   Если (IFileManager::Get().FileExists(*TraceFile))
152     Вызывает IFileManager::Get().Delete(*TraceFile)
154   Вызывает FCommandLine::Append(*WriteToString<128>(" -trace=cpu,log,bookmark,region,tasks -tracefile=\"", *TraceFile, "\""))
```

<a id="sym-967162"></a>

## FCmdLineParameters::ValidateParameters

Source/Developer/SubmitToolCore/Private/CommandLine/CmdLineParameters.cpp, строка 158 · function

```
bool FCmdLineParameters::ValidateParameters() const
```

AST · строки 158–209

```
160 Объявляет — const TCHAR* CommandLine = FCommandLine::Get();
162 Объявляет — bool bIsValid = true;
163 Перебор — for (const TSharedPtr<FCmdLineParameter>& Parameter : Parameters)
165   Если (Parameter->bIsRequired)
167     Объявляет — FString Key = Parameter->Key;
168     Если (!Key.EndsWith(TEXT(" ")))
170       Обновляет Key операцией += с TEXT(" ")
173     Объявляет — FString Val;
174     Если (FParse::Value(CommandLine, *Key, Val))
176       Если (Val.IsEmpty())
178         Вызывает UE_LOGF(LogSubmitTool, Error, "Command Line argument '-%ls' has no value.", *Parameter->Key)
179         Записывает в bIsValid значение false
181       Иначе
181         Если (!Parameter->IsValid(Val))
183           Вызывает UE_LOGF(LogSubmitTool, Error, "Command Line argument '-%ls' value '%ls' is invalid.", *Parameter->Key, *Val)
184           Записывает в bIsValid значение false
187     Иначе
189       Вызывает UE_LOGF(LogSubmitTool, Error, "Command Line missing '-%ls' argument.", *Parameter->Key)
190       Записывает в bIsValid значение false
193   Иначе
196     Объявляет — FString Val;
197     Если (!Parameter->bIsFlag && FParse::Value(CommandLine, *Parameter->Key, Val))
199       Если (Val.IsEmpty())
201         Вызывает UE_LOGF(LogSubmitTool, Error, "Command Line argument '-%ls' has no value.", *Parameter->Key)
202         Записывает в bIsValid значение false
208 Возвращает bIsValid
```

<a id="sym-967163"></a>

## FCmdLineParameters::LogParameters

Source/Developer/SubmitToolCore/Private/CommandLine/CmdLineParameters.cpp, строка 211 · function

```
void FCmdLineParameters::LogParameters() const
```

AST · строки 211–217

```
213 Перебор — for (const TSharedPtr<FCmdLineParameter>& Parameter : Parameters)
215   Вызывает UE_LOGF(LogSubmitTool, Warning, "-%ls\t%ls", *Parameter->Key, *Parameter->Description)
```

<a id="sym-967164"></a>

## FCmdLineParameters::Get

Source/Developer/SubmitToolCore/Private/CommandLine/CmdLineParameters.cpp, строка 219 · function

```
const FCmdLineParameters & FCmdLineParameters::Get()
```

Границы Ctags · строки 219–222

```
221 Возвращает Instance
```

<a id="sym-967165"></a>

## FCmdLineParameters::Contains

Source/Developer/SubmitToolCore/Private/CommandLine/CmdLineParameters.cpp, строка 224 · function

```
bool FCmdLineParameters::Contains(const FString & InKey) const
```

AST · строки 224–227

```
226 Возвращает FParse::Param(FCommandLine::Get(), *InKey)
```

<a id="sym-967166"></a>

## FCmdLineParameters::GetValue

Source/Developer/SubmitToolCore/Private/CommandLine/CmdLineParameters.cpp, строка 229 · function

```
bool FCmdLineParameters::GetValue(const FString & InKey,FString & OutValue) const
```

AST · строки 229–272

```
231 Объявляет — const TCHAR* CommandLine = FCommandLine::Get();
233 Объявляет — TArray<FString> Tokens;
234 Объявляет — TArray<FString> Switches;
235 Вызывает FCommandLine::Parse(CommandLine, Tokens, Switches)
236 Объявляет — const TSharedPtr<FCmdLineParameter>* Definition = Parameters.FindByPredicate([InKey](const TSharedPtr<FCmdLineParameter>& InCmdParam) { return InCmdParam->Key == InKey; });
238 Цикл — for (int i = 0; i < Switches.Num(); i++)
240   Объявляет — FString Switch = Switches[i];
242   Если (Switch.StartsWith(InKey, ESearchCase::IgnoreCase))
244     Объявляет — TArray<FString> SplitSwitch;
245     Если (2 == Switch.ParseIntoArray(SplitSwitch, TEXT("="), true))
247       Записывает в OutValue значение SplitSwitch[1]
248       Если (Definition)
250         Вызывает (*Definition)->CustomParse(OutValue)
253       Возвращает true
258 Цикл — for(int i = 0; i < Tokens.Num(); i++)
260   Если (Tokens[i].Equals(InKey, ESearchCase::IgnoreCase) && i + 1 < Tokens.Num())
262     Если (Definition != nullptr)
264       Записывает в OutValue значение (*Definition)->bIsFlag ? TEXT("true") : Tokens[i + 1]
265       Вызывает (*Definition)->CustomParse(OutValue)
266       Возвращает true
271 Возвращает false
```

<a id="sym-967167"></a>

## FCmdLineParameters::GetValue::__anonca139e250202

Source/Developer/SubmitToolCore/Private/CommandLine/CmdLineParameters.cpp, строка 236 · function

```
FCmdLineParameters::GetValue::__anonca139e250202(const TSharedPtr<FCmdLineParameter>& InCmdParam)
```

Лямбда AST · строки 236–236

```
236 Захват лямбды — [InKey]
236 Возвращает InCmdParam->Key == InKey
```

<a id="sym-967168"></a>

## FCmdLineParameters::GetValueArray

Source/Developer/SubmitToolCore/Private/CommandLine/CmdLineParameters.cpp, строка 275 · function

```
bool FCmdLineParameters::GetValueArray(const FString & InKey,TArray<FString> & OutValue,FString && Delimiter) const
```

AST · строки 275–285

```
277 Объявляет — FString StringValue;
278 Если (GetValue(InKey, StringValue))
280   Вызывает StringValue.ParseIntoArray(OutValue, *Delimiter)
281   Возвращает true
284 Возвращает false
```

<a id="sym-967169"></a>

## FConfiguration::Init

Source/Developer/SubmitToolCore/Private/Configuration/Configuration.cpp, строка 14 · function

```
void FConfiguration::Init()
```

AST · строки 14–79

```
16 Объявляет — FConfiguration Configuration;
18 Объявляет — FString RootDir;
19 Вызывает FCmdLineParameters::Get().GetValue(FSubmitToolCmdLine::RootDir, RootDir)
20 Если (RootDir.Len() == 0)
23   Записывает в RootDir значение FPaths::ConvertRelativePathToFull(FPaths::EngineDir() + TEXT(".."))
26 Вызывает FPaths::NormalizeDirectoryName(RootDir)
28 Вызывает Configuration.Values.Add(TEXT("$(root)"), RootDir)
30 Объявляет — const FString EngineDir = RootDir + TEXT("/Engine");
31 Вызывает Configuration.Values.Add(TEXT("$(engine)"), EngineDir)
33 Объявляет — const FString BatchFileDir = EngineDir + TEXT("/Build/BatchFiles");
35 Вызывает Configuration.Values.Add(TEXT("$(PackagedRoot)"), FPaths::ConvertRelativePathToFull(FPaths::EngineDir() + TEXT("..")))
36 Вызывает UE_LOGF(LogSubmitToolDebug, Log, "Packaged Root %ls", *FPaths::ConvertRelativePathToFull(FPaths::EngineDir() + TEXT("..")))
38 Ветка препроцессора — #if PLATFORM_WINDOWS
39   Вызывает Configuration.Values.Add(TEXT("$(ScriptExt)"), TEXT(".bat"))
40   Вызывает Configuration.Values.Add(TEXT("$(RunUAT)"), BatchFileDir + TEXT("/RunUAT.bat"))
41   Вызывает Configuration.Values.Add(TEXT("$(RunUBT)"), BatchFileDir + TEXT("/RunUBT.bat"))
42   Ветка препроцессора — #elif (PLATFORM_LINUX || PLATFORM_MAC)
43     Вызывает Configuration.Values.Add(TEXT("$(ScriptExt)"), TEXT(".sh"))
44     Вызывает Configuration.Values.Add(TEXT("$(RunUAT)"), BatchFileDir + TEXT("/RunUAT.sh"))
45     Вызывает Configuration.Values.Add(TEXT("$(RunUBT)"), BatchFileDir + TEXT("/RunUBT.sh"))
46     Ветка препроцессора — #else
47       Вызывает UE_LOGF(LogSubmitTool, Error, "Unknown platform, cannot resolve aliases $(RunUAT) and $(RunUBT)")
50 Вызывает Configuration.Values.Add(TEXT("$(UBTPlatform)"), FGenericPlatformMisc::GetUBTPlatform())
52 Объявляет — FString Changelist;
53 Вызывает FCmdLineParameters::Get().GetValue(FSubmitToolCmdLine::P4ChangeList, Changelist)
54 Вызывает Configuration.Values.Add(TEXT("$(CL)"), Changelist)
56 Объявляет — FString PerforceServerAndPort;
57 Вызывает FCmdLineParameters::Get().GetValue(FSubmitToolCmdLine::P4Server, PerforceServerAndPort)
58 Вызывает Configuration.Values.Add(TEXT("$(SERVER)"), PerforceServerAndPort)
60 Объявляет — FString PerforceUserName;
61 Вызывает FCmdLineParameters::Get().GetValue(FSubmitToolCmdLine::P4User, PerforceUserName)
62 Вызывает Configuration.Values.Add(TEXT("$(USER)"), PerforceUserName)
64 Объявляет — FString PerforceClientName;
65 Вызывает FCmdLineParameters::Get().GetValue(FSubmitToolCmdLine::P4Client, PerforceClientName)
66 Вызывает Configuration.Values.Add(TEXT("$(CLIENT)"), PerforceClientName)
68 Вызывает Configuration.Values.Add(TEXT("$(localappdata)"), *FSubmitToolCoreUtils::GetLocalAppDataPath())
70 Вызывает Configuration.Values.Add(TEXT("$(SubmitToolSavedDir)"), *FPaths::ConvertRelativePathToFull(FPaths::ProjectSavedDir()))
72 Вызывает Configuration.Values.Add(TEXT("$(SubmitToolLogsDir)"), *FPaths::ConvertRelativePathToFull(FPaths::ProjectLogDir()))
74 Вызывает Configuration.Values.Add(TEXT("$(SubmitToolConfigDir)"), *FPaths::ConvertRelativePathToFull(FPaths::ProjectConfigDir()))
76 Вызывает Configuration.Values.Add(TEXT("$(UGSSyncedCL)"), GetLastSyncedCLFromUGS(RootDir))
78 Записывает в Instance значение MakeShared<FConfiguration>(Configuration)
```

<a id="sym-967170"></a>

## FConfiguration::AddOrUpdateEntry

Source/Developer/SubmitToolCore/Private/Configuration/Configuration.cpp, строка 81 · function

```
void FConfiguration::AddOrUpdateEntry(const FString & Key,const FString & NewValue)
```

AST · строки 81–100

```
83 Если (Instance.IsValid())
85   Если (Instance->Values.Contains(Key))
87     Вызывает UE_LOGF(LogSubmitToolDebug, Log, "Configuration succesfully updated entry with key %ls, to %ls", *Key, *NewValue)
88     Записывает в Instance->Values[Key] значение NewValue
90   Иначе
92     Вызывает UE_LOGF(LogSubmitToolDebug, Log, "Configuration succesfully added entry with key %ls, to %ls", *Key, *NewValue)
93     Вызывает Instance->Values.Add(Key, NewValue)
96 Иначе
98   Вызывает UE_LOGF(LogSubmitTool, Log, "Configuration failed to update entry with key %ls", *Key)
```

<a id="sym-967171"></a>

## FConfiguration::GetLastSyncedCLFromUGS

Source/Developer/SubmitToolCore/Private/Configuration/Configuration.cpp, строка 102 · function

```
FString FConfiguration::GetLastSyncedCLFromUGS(const FString & InRootDir)
```

AST · строки 102–124

```
104 Объявляет — auto ReadFileProperty = [](const FString& InFile, const FString& InProperty) { FString FileContents; if (FPaths::FileExists(InFile) && FFileHelper::LoadFileToString(FileContents, *InFile)) { TSharedPtr<FJsonObject> RootJsonObject; TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(FileContents); FJsonSerializer::Deserialize(Reader, RootJsonObject); int64 PropertyValue; if (RootJsonObject.IsValid() && RootJsonObject->TryGetNumberField(InProperty, PropertyValue)) { return PropertyValue; } } return -1LL; };
120 Объявляет — int64 StateJsonCL = ReadFileProperty(InRootDir / TEXT(".ugs/state.json"), TEXT("LastSyncChangeNumber"));
121 Объявляет — int64 BuildVersionCL = ReadFileProperty(InRootDir / TEXT("Engine/Build/Build.version"), TEXT("Changelist"));
123 Возвращает LexToString(FMath::Max(StateJsonCL, BuildVersionCL))
```

<a id="sym-967172"></a>

## FConfiguration::GetLastSyncedCLFromUGS::__anon9d4182de0102

Source/Developer/SubmitToolCore/Private/Configuration/Configuration.cpp, строка 104 · function

```
FConfiguration::GetLastSyncedCLFromUGS::__anon9d4182de0102(const FString& InFile, const FString& InProperty)
```

Лямбда AST · строки 104–118

```
104 Захват лямбды — []
105 Объявляет — FString FileContents;
106 Если (FPaths::FileExists(InFile) && FFileHelper::LoadFileToString(FileContents, *InFile))
108   Объявляет — TSharedPtr<FJsonObject> RootJsonObject;
109   Объявляет — TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(FileContents);
110   Вызывает FJsonSerializer::Deserialize(Reader, RootJsonObject)
111   Объявляет — int64 PropertyValue;
112   Если (RootJsonObject.IsValid() && RootJsonObject->TryGetNumberField(InProperty, PropertyValue))
114     Возвращает PropertyValue
117 Возвращает -1LL
```

<a id="sym-967173"></a>

## FConfiguration::Substitute

Source/Developer/SubmitToolCore/Private/Configuration/Configuration.cpp, строка 126 · function

```
FString FConfiguration::Substitute(const FString & InStr)
```

AST · строки 126–152

```
128 Если (!Instance.IsValid())
130   Возвращает InStr
133 Объявляет — FString Output(InStr);
135 Объявляет — bool bReplaced = true;
136 Цикл с условием — while (bReplaced)
139   Записывает в bReplaced значение false
142   Перебор — for (const TPair<FString, FString>& Pair : Instance->Values)
144     Если (Output.ReplaceInline(*Pair.Key, *Pair.Value, ESearchCase::IgnoreCase) != 0)
146       Записывает в bReplaced значение true
151 Возвращает Output
```

<a id="sym-967174"></a>

## FConfiguration::SubstituteAndNormalizeFilename

Source/Developer/SubmitToolCore/Private/Configuration/Configuration.cpp, строка 155 · function

```
FString FConfiguration::SubstituteAndNormalizeFilename(const FString & InStr)
```

AST · строки 155–162

```
157 Объявляет — FString Output = Substitute(InStr);
159 Вызывает FPaths::NormalizeFilename(Output)
161 Возвращает Output
```

<a id="sym-967175"></a>

## FConfiguration::SubstituteAndNormalizeDirectory

Source/Developer/SubmitToolCore/Private/Configuration/Configuration.cpp, строка 164 · function

```
FString FConfiguration::SubstituteAndNormalizeDirectory(const FString & InStr)
```

AST · строки 164–171

```
166 Объявляет — FString Output = Substitute(InStr);
168 Вызывает FPaths::NormalizeDirectoryName(Output)
170 Возвращает Output
```

<a id="sym-967176"></a>

## DEFINE_LOG_CATEGORY

Source/Developer/SubmitToolCore/Private/Logging/SubmitToolLog.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY(LogValidators)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-967177"></a>

## DEFINE_LOG_CATEGORY

Source/Developer/SubmitToolCore/Private/Logging/SubmitToolLog.cpp, строка 6 · prototype

```
DEFINE_LOG_CATEGORY(LogValidatorsResult)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-967178"></a>

## DEFINE_LOG_CATEGORY

Source/Developer/SubmitToolCore/Private/Logging/SubmitToolLog.cpp, строка 7 · prototype

```
DEFINE_LOG_CATEGORY(LogPresubmit)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-967179"></a>

## DEFINE_LOG_CATEGORY

Source/Developer/SubmitToolCore/Private/Logging/SubmitToolLog.cpp, строка 8 · prototype

```
DEFINE_LOG_CATEGORY(LogPresubmitResult)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-967180"></a>

## DEFINE_LOG_CATEGORY

Source/Developer/SubmitToolCore/Private/Logging/SubmitToolLog.cpp, строка 9 · prototype

```
DEFINE_LOG_CATEGORY(LogSubmitTool)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-967181"></a>

## DEFINE_LOG_CATEGORY

Source/Developer/SubmitToolCore/Private/Logging/SubmitToolLog.cpp, строка 10 · prototype

```
DEFINE_LOG_CATEGORY(LogSubmitToolDebug)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-967182"></a>

## DEFINE_LOG_CATEGORY

Source/Developer/SubmitToolCore/Private/Logging/SubmitToolLog.cpp, строка 11 · prototype

```
DEFINE_LOG_CATEGORY(LogSubmitToolP4)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-967183"></a>

## DEFINE_LOG_CATEGORY

Source/Developer/SubmitToolCore/Private/Logging/SubmitToolLog.cpp, строка 12 · prototype

```
DEFINE_LOG_CATEGORY(LogSubmitToolP4Debug)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-967184"></a>

## FValidatorFactory::Get

Source/Developer/SubmitToolCore/Private/Logic/Validators/ValidatorFactory.cpp, строка 5 · function

```
FValidatorFactory & FValidatorFactory::Get()
```

Границы Ctags · строки 5–9

```
7 Объявляет — static FValidatorFactory Instance;
8 Возвращает Instance
```

<a id="sym-967185"></a>

## FValidatorFactory::Register

Source/Developer/SubmitToolCore/Private/Logic/Validators/ValidatorFactory.cpp, строка 11 · function

```
void FValidatorFactory::Register(const FString & TypeName,FValidatorConstructor InCreator)
```

AST · строки 11–17

```
13 Объявляет — FString LowerCase = TypeName.ToLower();
14 Вызывает ensureAlwaysMsgf(!Registry.Contains(LowerCase), TEXT("Validator type '%s' was registered twice"), *TypeName)
16 Вызывает Registry.Add(LowerCase, MoveTemp(InCreator))
```

<a id="sym-967186"></a>

## FValidatorFactory::Create

Source/Developer/SubmitToolCore/Private/Logic/Validators/ValidatorFactory.cpp, строка 19 · function

```
TSharedPtr<FValidatorBase> FValidatorFactory::Create(const FString & TypeName,const FName & Id,const FSubmitToolParameters & Params,const TSharedRef<FSubmitToolServiceProvider> & ServiceProvider,const FString & Definition) const
```

AST · строки 19–31

```
25 Объявляет — const FValidatorConstructor* Creator = Registry.Find(TypeName.ToLower());
26 Если (!Creator)
28   Возвращает nullptr
30 Возвращает (*Creator)(Id, Params, ServiceProvider, Definition)
```

<a id="sym-967187"></a>

## FSubmitToolUserPrefs::~FSubmitToolUserPrefs

Source/Developer/SubmitToolCore/Private/Models/SubmitToolUserPrefs.cpp, строка 12 · function

```
FSubmitToolUserPrefs::~FSubmitToolUserPrefs()
```

AST · строки 12–34

```
14 Если (Instance != nullptr)
16   Объявляет — FString OutputText;
17   Вызывает FSubmitToolUserPrefs::StaticStruct()->ExportText(OutputText, Instance, Instance, nullptr, PPF_None, nullptr)
19   Объявляет — FArchive* File = IFileManager::Get().CreateFileWriter(*FilePath, EFileWrite::FILEWRITE_EvenIfReadOnly);
20   Если (File != nullptr)
22     Операция — *File << OutputText
23     Вызывает File->Close()
24     Операция — delete File
25     Записывает в File значение nullptr
26     Вызывает UE_LOGF(LogSubmitToolDebug, Verbose, "Saved User Prefs to %ls:\n%ls", *FilePath, *OutputText)
28   Иначе
30     Вызывает UE_LOGF(LogSubmitToolDebug, Verbose, "Failed to create a file for User Prefs with path %ls:", *FilePath)
32   Записывает в Instance значение nullptr
```

<a id="sym-967188"></a>

## FSubmitToolUserPrefs::Initialize

Source/Developer/SubmitToolCore/Private/Models/SubmitToolUserPrefs.cpp, строка 36 · function

```
TUniquePtr<FSubmitToolUserPrefs> FSubmitToolUserPrefs::Initialize(const FString & InFilePath)
```

AST · строки 36–80

```
38 Записывает в FilePath значение InFilePath
39 Объявляет — TUniquePtr<FSubmitToolUserPrefs> NewPrefs = MakeUnique<FSubmitToolUserPrefs>();
40 Если (FPaths::FileExists(FilePath))
42   Объявляет — FString InText;
43   Объявляет — FArchive* File = IFileManager::Get().CreateFileReader(*FilePath, EFileRead::FILEREAD_None);
44   Если (File != nullptr)
46     Операция — *File << InText
47     Вызывает File->Close()
48     Операция — delete File
49     Записывает в File значение nullptr
50     Объявляет — FStringOutputDevice Errors;
51     Вызывает FSubmitToolUserPrefs::StaticStruct()->ImportText(*InText, NewPrefs.Get(), nullptr, 0, &Errors, FSubmitToolUserPrefs::StaticStruct()->GetName())
53     Если (!Errors.IsEmpty())
55       Вызывает UE_LOGF(LogSubmitTool, Error, "Error loading User prefs file %ls, using defaults", *Errors)
57     Иначе
59       Вызывает UE_LOGF(LogSubmitToolDebug, Verbose, "Loaded User Prefs from %ls:\n%ls", *FilePath, *InText)
62   Иначе
64     Вызывает UE_LOGF(LogSubmitToolDebug, Verbose, "Failed to open file for reading User Prefs %ls:", *FilePath)
67   Если (Instance != nullptr)
69     Вызывает UE_LOGF(LogSubmitTool, Warning, "UserPrefs have been reloaded")
72 Иначе
74   Вызывает UE_LOGF(LogSubmitTool, Warning, "File %ls does not exist, generating one.", *FilePath)
77 Записывает в Instance значение NewPrefs.Get()
79 Возвращает NewPrefs
```

<a id="sym-967189"></a>

## FTag::FTag

Source/Developer/SubmitToolCore/Private/Models/Tag.cpp, строка 10 · function

```
FTag::FTag(const FTagDefinition & def,size_t start)
```

AST · строки 10–17

```
10 Инициализирует — : Definition(def), StartPos(start)
12 Перебор — for(const TCHAR& c : Definition.ValueDelimiter)
14   Объявляет — int idx = SplittedDelims.Add(FString::Chr(c));
15   Вызывает Delimiters.Add(*SplittedDelims[idx])
```

<a id="sym-967190"></a>

## FTag::GetFullTag

Source/Developer/SubmitToolCore/Private/Models/Tag.cpp, строка 19 · function

```
FString FTag::GetFullTag() const
```

AST · строки 19–41

```
21 Объявляет — TStringBuilder<256> strBuilder;
23 Вызывает strBuilder.AppendChar('\n')
24 Вызывает strBuilder.Append(TagKeyValue.IsEmpty() ? Definition.TagId : TagKeyValue)
26 Если (TagValues.Num() > 0)
28   Вызывает strBuilder.AppendChar(' ')
30   Цикл — for(size_t i = 0; i < TagValues.Num(); ++i)
32     Если (i != 0)
34       Вызывает strBuilder.Append(Definition.ValueDelimiter)
36     Вызывает strBuilder.Append(TagValues[i])
40 Возвращает strBuilder.ToString()
```

<a id="sym-967191"></a>

## FTag::ParseTag

Source/Developer/SubmitToolCore/Private/Models/Tag.cpp, строка 43 · function

```
bool FTag::ParseTag(const FString & source)
```

AST · строки 43–85

```
49 Объявляет — const FString TagIdParse = Definition.RegexParseOverride.IsEmpty() ? Definition.GetTagId() : Definition.RegexParseOverride;
50 Объявляет — const FString RegexPat = "(?:(?:\\r\\n|\\r|\\n)?(" + TagIdParse + ")(?= |\n|$))( +(?:[" + Definition.ValueDelimiter + "]*(?!#)(?:[\\w!\"\\$-\\/\\:-\\@\\[-\\`\\{-\\~]+)){" + FString::FromInt(Definition.MinValues) + "," + FString::FromInt(Definition.MaxValues) + "})?";
51 Объявляет — FRegexPattern Pattern = FRegexPattern(RegexPat, ERegexPatternFlags::CaseInsensitive);
52 Объявляет — FRegexMatcher Regex = FRegexMatcher(Pattern, source);
53 Объявляет — bool Match = Regex.FindNext();
54 Если (Match)
56   Записывает в bIsDirty значение false
57   Записывает в StartPos значение Regex.GetMatchBeginning()
58   Записывает в LastSize значение Regex.GetMatchEnding() - Regex.GetMatchBeginning()
60   Вызывает UE_LOGF(LogSubmitToolDebug, Log, "Start: %d", Regex.GetMatchBeginning())
61   Вызывает UE_LOGF(LogSubmitToolDebug, Log, "Regex matched: %ls", *Regex.GetCaptureGroup(0))
63   Записывает в TagKeyValue значение Regex.GetCaptureGroup(1).TrimStartAndEnd()
64   Объявляет — const FString Capture = Regex.GetCaptureGroup(2).TrimStart();
65   Вызывает Capture.ParseIntoArray(TagValues, Delimiters.GetData(), SplittedDelims.Num())
67   Перебор — for(const FString& Value : TagValues)
69     Вызывает UE_LOGF(LogSubmitToolDebug, Log, "Captured Value: %ls", *Value)
72   Вызывает UE_LOGF(LogSubmitToolDebug, Log, "End: %d", Regex.GetMatchEnding())
74 Иначе
76   Вызывает Reset()
77   Вызывает UE_LOGF(LogSubmitToolDebug, Log, "Tag %ls not found in description", *Definition.GetTagId())
80 Если (OnTagUpdated.IsBound())
82   Вызывает OnTagUpdated.Broadcast(*this)
84 Возвращает Match
```

<a id="sym-967192"></a>

## FTag::SetValues

Source/Developer/SubmitToolCore/Private/Models/Tag.cpp, строка 87 · function

```
void FTag::SetValues(const FString & valuesText)
```

AST · строки 87–98

```
89 Записывает в bIsDirty значение true
90 Вызывает TagValues.Empty()
91 Вызывает valuesText.ParseIntoArray(TagValues, Delimiters.GetData(), SplittedDelims.Num())
92 Записывает в ValidationState значение ETagState::Unchecked
94 Если (OnTagUpdated.IsBound())
96   Вызывает OnTagUpdated.Broadcast(*this)
```

<a id="sym-967193"></a>

## FTag::GetValuesText

Source/Developer/SubmitToolCore/Private/Models/Tag.cpp, строка 100 · function

```
FString FTag::GetValuesText() const
```

AST · строки 100–113

```
102 Объявляет — TStringBuilder<256> strBuilder;
103 Цикл — for(size_t i = 0; i < TagValues.Num(); ++i)
105   Если (i != 0)
107     Вызывает strBuilder.Append(Definition.ValueDelimiter)
109   Вызывает strBuilder.Append(TagValues[i])
112 Возвращает strBuilder.ToString()
```

<a id="sym-967194"></a>

## FTag::SetValues

Source/Developer/SubmitToolCore/Private/Models/Tag.cpp, строка 115 · function

```
void FTag::SetValues(const TArray<FString> & InValues)
```

AST · строки 115–142

```
117 Записывает в bIsDirty значение true
118 Записывает в this->TagValues значение InValues
120 Цикл — for(size_t i = 0; i<TagValues.Num();++i)
122   Объявляет — bool removedChar;
123   Тело цикла — do
125     Записывает в removedChar значение false
126     Перебор — for(const FString& Delim : SplittedDelims)
128       Объявляет — bool localRemoved;
129       Тело цикла — do
131         Вызывает TagValues[i].TrimCharInline(Delim[0], &localRemoved)
132         Обновляет removedChar операцией |= с localRemoved
129       Условие продолжения — (localRemoved)
123   Условие продолжения — (removedChar)
138 Если (OnTagUpdated.IsBound())
140   Вызывает OnTagUpdated.Broadcast(*this)
```

<a id="sym-967195"></a>

## FTag::SetValues

Source/Developer/SubmitToolCore/Private/Models/Tag.cpp, строка 144 · function

```
void FTag::SetValues(TArray<FString> && InValues)
```

AST · строки 144–171

```
146 Записывает в bIsDirty значение true
147 Записывает в this->TagValues значение MoveTemp(InValues)
149 Цикл — for(size_t i = 0; i<TagValues.Num();++i)
151   Объявляет — bool removedChar;
152   Тело цикла — do
154     Записывает в removedChar значение false
155     Перебор — for(const FString& Delim : SplittedDelims)
157       Объявляет — bool localRemoved;
158       Тело цикла — do
160         Вызывает TagValues[i].TrimCharInline(Delim[0], &localRemoved)
161         Обновляет removedChar операцией |= с localRemoved
158       Условие продолжения — (localRemoved)
152   Условие продолжения — (removedChar)
167 Если (OnTagUpdated.IsBound())
169   Вызывает OnTagUpdated.Broadcast(*this)
```

<a id="sym-967196"></a>

## FTag::GetValues

Source/Developer/SubmitToolCore/Private/Models/Tag.cpp, строка 173 · function

```
const TArray<FString> FTag::GetValues(bool bEvenIfDisabled) const
```

AST · строки 173–183

```
175 Если (IsEnabled() || bEvenIfDisabled)
177   Возвращает TagValues
179 Иначе
181   Возвращает TArray<FString>()
```

<a id="sym-967197"></a>

## FTag::GetCurrentValidationConfig

Source/Developer/SubmitToolCore/Private/Models/Tag.cpp, строка 185 · function

```
const FTagValidationConfig & FTag::GetCurrentValidationConfig(const TArray<FSCFileRef> & InFiles) const
```

Границы Ctags · строки 185–204

```
187 Если (Definition.ValidationOverrides.Num() != 0)
189   Перебор — for(const FTagValidationOverride& ValidationOverride : Definition.ValidationOverrides)
191     Объявляет — FRegexPattern RegexPattern = FRegexPattern(ValidationOverride.RegexPath, ERegexPatternFlags::CaseInsensitive);
192     Перебор — for(const FSCFileRef& File : InFiles)
194       Объявляет — FRegexMatcher Regex = FRegexMatcher(RegexPattern, File->GetDepotPath());
195       Если (Regex.FindNext())
197         Возвращает ValidationOverride.ConfigOverride
203 Возвращает Definition.Validation
```

<a id="sym-967198"></a>

## FSubmitToolCoreUtils::GetLocalAppDataPath

Source/Developer/SubmitToolCore/Private/SubmitToolCoreUtils.cpp, строка 20 · function

```
FString FSubmitToolCoreUtils::GetLocalAppDataPath()
```

AST · строки 20–34

```
22 Ветка препроцессора — #if PLATFORM_WINDOWS
23   Объявляет — FString LocalAppData = FPlatformMisc::GetEnvironmentVariable(TEXT("LOCALAPPDATA"));
24   Вызывает FPaths::NormalizeDirectoryName(LocalAppData)
25   Ветка препроцессора — #elif PLATFORM_MAC
26     Объявляет — const FString LocalAppData = FPaths::Combine(FPlatformMisc::GetEnvironmentVariable(TEXT("HOME")), TEXT("Library"), TEXT("Application Support"));
27     Ветка препроцессора — #elif PLATFORM_LINUX
28       Объявляет — const FString LocalAppData = FPaths::Combine(FPlatformMisc::GetEnvironmentVariable(TEXT("HOME")), TEXT(".local"), TEXT("share"));
29       Ветка препроцессора — #else
30         Операция — static_assert(false);
33 Возвращает LocalAppData
```

<a id="sym-967199"></a>

## FSubmitToolCoreUtils::CopyDiagnosticFilesToClipboard

Source/Developer/SubmitToolCore/Private/SubmitToolCoreUtils.cpp, строка 36 · function

```
void FSubmitToolCoreUtils::CopyDiagnosticFilesToClipboard(TConstArrayView<FString> Files)
```

AST · строки 36–87

```
38 Ветка препроцессора — #if PLATFORM_WINDOWS
39   Если (OpenClipboard(GetActiveWindow()))
41     Вызывает verify(EmptyClipboard())
42     Объявляет — HGLOBAL GlobalMem;
43     Объявляет — SIZE_T RequiredSize = sizeof(DROPFILES) + sizeof(TCHAR);
44     Перебор — for (const FString& File : Files)
46       Обновляет RequiredSize операцией += с (File.Len() * sizeof(TCHAR)) + sizeof(TCHAR)
48     Записывает в GlobalMem значение GlobalAlloc(GMEM_MOVEABLE, RequiredSize)
49     Вызывает check(GlobalMem)
51     Объявляет — uint8* Data = (uint8*)GlobalLock(GlobalMem);
52     Объявляет — DROPFILES* Drop = (DROPFILES*)Data;
53     Если (Drop == NULL)
55       Вызывает UE_LOGF(LogSubmitTool, Error, "GlobalLock Failed with error code: %i", (uint32)GetLastError())
56       Вызывает GlobalFree(GlobalMem)
57       Завершает вызов без значения
60     Записывает в Drop->pFiles значение sizeof(DROPFILES)
61     Записывает в Drop->fWide значение 1
63     Объявляет — TCHAR* Dest = (TCHAR*)(Data + sizeof(DROPFILES));
64     Объявляет — TCHAR* End = (TCHAR*)(Data + RequiredSize);
65     Перебор — for (const FString& File : Files)
67       Вызывает FCString::Strncpy(Dest, *File, End - Dest)
68       Обновляет Dest операцией += с (File.Len() + 1)
71     Если (SetClipboardData(CF_HDROP, GlobalMem) == NULL)
73       Вызывает UE_LOGF(LogSubmitTool, Warning, "SetClipboardData failed with error code %i", (uint32)GetLastError())
74       Вызывает GlobalFree(GlobalMem)
75       Завершает вызов без значения
78     Вызывает GlobalUnlock(GlobalMem)
80     Вызывает verify(CloseClipboard())
82   Иначе
84     Вызывает UE_LOGF(LogSubmitTool, Warning, "OpenClipboard failed with error code %i", (uint32)GetLastError())
```

<a id="sym-967200"></a>

## FSubmitToolCoreUtils::IsFileInHierarchy

Source/Developer/SubmitToolCore/Private/SubmitToolCoreUtils.cpp, строка 89 · function

```
bool FSubmitToolCoreUtils::IsFileInHierarchy(const FString & InWildcard,const FString & InPath)
```

AST · строки 89–145

```
91 Вызывает HierarchyWildcardsCache.FindOrAdd(InWildcard)
92 Перебор — for (const FString& PathWithFile : HierarchyWildcardsCache[InWildcard].FindOrAdd(true))
94   Если (FPaths::IsUnderDirectory(InPath, PathWithFile))
96     Возвращает true
100 Объявляет — FString CurrentDirectory = InPath;
101 Если (!FPaths::GetExtension(InPath).IsEmpty())
103   Записывает в CurrentDirectory значение FPaths::GetPath(InPath)
106 Объявляет — const TSet<FString>& NegativeDirectories = HierarchyWildcardsCache[InWildcard].FindOrAdd(false);
107 Объявляет — TSet<FString> WalkedDirs;
108 Объявляет — bool bFound = false;
110 Цикл с условием — while (!CurrentDirectory.IsEmpty())
113   Если (NegativeDirectories.Contains(CurrentDirectory))
115     Выходит из ближайшего цикла или switch — break;
118   Вызывает WalkedDirs.Add(CurrentDirectory)
120   Если (IFileManager::Get().DirectoryExists(*CurrentDirectory))
122     Объявляет — TArray<FString> FilesInFolder;
123     Вызывает IFileManager::Get().FindFiles(FilesInFolder, *(CurrentDirectory / InWildcard), true, false)
125     Записывает в bFound значение FilesInFolder.Num() != 0
126     Если (bFound)
129       Вызывает HierarchyWildcardsCache[InWildcard].FindOrAdd(true).Add(CurrentDirectory)
130       Вызывает UE_LOGF(LogSubmitToolDebug, Log, "File '%ls' found in directory '%ls' for wildcard '%ls'. Tested path: '%ls'", *FilesInFolder[0], *CurrentDirectory, *InWildcard, *InPath)
131       Выходит из ближайшего цикла или switch — break;
135   Записывает в CurrentDirectory значение FPaths::GetPath(CurrentDirectory)
139 Если (!bFound)
141   Вызывает HierarchyWildcardsCache[InWildcard].FindOrAdd(false).Append(WalkedDirs)
144 Возвращает bFound
```

<a id="sym-967201"></a>

## FCmdLineParameter::FCmdLineParameter

Source/Developer/SubmitToolCore/Public/CommandLine/CmdLineParameter.h, строка 10 · prototype

```
FCmdLineParameter::FCmdLineParameter()
```

Явное объявление · строки 10–10

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-967202"></a>

## FCmdLineParameter::FCmdLineParameter

Source/Developer/SubmitToolCore/Public/CommandLine/CmdLineParameter.h, строка 11 · function

```
FCmdLineParameter::FCmdLineParameter(FString InKey,bool InIsRequired,FString InDescription,bool InIsFlag=false,TFunction<bool (const FString & InValue)> InValidator=nullptr,TFunction<void (FString & InValue)> InParseInPlace=nullptr)
```

AST · строки 11–18

```
11 Инициализирует — : Key(InKey), bIsRequired(InIsRequired), bIsFlag(InIsFlag), Description(InDescription), Validator(InValidator), Parser(InParseInPlace)
18 Пустое тело функции.
```

<a id="sym-967203"></a>

## FCmdLineParameter::IsValid

Source/Developer/SubmitToolCore/Public/CommandLine/CmdLineParameter.h, строка 25 · function

```
bool FCmdLineParameter::IsValid(const FString & value) const
```

AST · строки 25–33

```
27 Если (Validator != nullptr)
29   Возвращает Validator(value)
32 Возвращает true
```

<a id="sym-967204"></a>

## FCmdLineParameter::CustomParse

Source/Developer/SubmitToolCore/Public/CommandLine/CmdLineParameter.h, строка 35 · function

```
void FCmdLineParameter::CustomParse(FString & InOutValue) const
```

AST · строки 35–41

```
37 Если (Parser != nullptr)
39   Вызывает Parser(InOutValue)
```

<a id="sym-967205"></a>

## FSubmitToolCmdLine::__anon73e6e3ae0102

Source/Developer/SubmitToolCore/Public/CommandLine/CmdLineParameters.h, строка 26 · function

```
FSubmitToolCmdLine::__anon73e6e3ae0102()
```

Лямбда AST · строки 26–26

```
26 Захват лямбды — []
26 Возвращает InValue.IsNumeric() || InValue.Equals(TEXT("default"))
```

<a id="sym-967206"></a>

## FSubmitToolCmdLine::__anon73e6e3ae0202

Source/Developer/SubmitToolCore/Public/CommandLine/CmdLineParameters.h, строка 29 · function

```
FSubmitToolCmdLine::__anon73e6e3ae0202()
```

Лямбда AST · строки 29–62

```
28 Захват лямбды — []
30 Объявляет — TArray<TCHAR> CharactersToRemove{ '\\', '\"' , '\''};
32 Объявляет — size_t Left = 0;
33 Объявляет — size_t Right = OutValue.Len() - 1;
34 Объявляет — bool bKeepLooping = true;
36 Цикл с условием — while (bKeepLooping)
38   Записывает в bKeepLooping значение false
40   Если (CharactersToRemove.Contains(OutValue[Left]))
42     Операция — Left++
43     Записывает в bKeepLooping значение true
46   Если (CharactersToRemove.Contains(OutValue[Right]))
48     Операция — Right--
49     Записывает в bKeepLooping значение true
52 Вызывает OutValue.MidInline(Left, (Right - Left) + 1)
54 Ветка препроцессора — #if PLATFORM_WINDOWS
55   Если (OutValue.Len() > 1 && OutValue[1] == ':')
57     Записывает в OutValue[0] значение FChar::ToUpper(OutValue[0])
61 Вызывает FPaths::NormalizeDirectoryName(OutValue)
```

<a id="sym-967207"></a>

## FCmdLineParameters::FCmdLineParameters

Source/Developer/SubmitToolCore/Public/CommandLine/CmdLineParameters.h, строка 73 · prototype

```
FCmdLineParameters::FCmdLineParameters()
```

[Разбор связанной реализации](symbols-0968.md#sym-967156)

<a id="sym-967208"></a>

## FCmdLineParameters::InitializeParameters

Source/Developer/SubmitToolCore/Public/CommandLine/CmdLineParameters.h, строка 74 · prototype

```
const TCHAR * FCmdLineParameters::InitializeParameters() const
```

[Разбор связанной реализации](symbols-0968.md#sym-967157)

<a id="sym-967209"></a>

## FCmdLineParameters::ValidateParameters

Source/Developer/SubmitToolCore/Public/CommandLine/CmdLineParameters.h, строка 75 · prototype

```
bool FCmdLineParameters::ValidateParameters() const
```

[Разбор связанной реализации](symbols-0968.md#sym-967162)

<a id="sym-967210"></a>

## FCmdLineParameters::LogParameters

Source/Developer/SubmitToolCore/Public/CommandLine/CmdLineParameters.h, строка 76 · prototype

```
void FCmdLineParameters::LogParameters() const
```

[Разбор связанной реализации](symbols-0968.md#sym-967163)

<a id="sym-967211"></a>

## FCmdLineParameters::Get

Source/Developer/SubmitToolCore/Public/CommandLine/CmdLineParameters.h, строка 78 · prototype

```
const FCmdLineParameters & FCmdLineParameters::Get()
```

[Разбор связанной реализации](symbols-0968.md#sym-967164)

<a id="sym-967212"></a>

## FCmdLineParameters::Contains

Source/Developer/SubmitToolCore/Public/CommandLine/CmdLineParameters.h, строка 80 · prototype

```
bool FCmdLineParameters::Contains(const FString & InKey) const
```

[Разбор связанной реализации](symbols-0968.md#sym-967165)

<a id="sym-967213"></a>

## FCmdLineParameters::GetValue

Source/Developer/SubmitToolCore/Public/CommandLine/CmdLineParameters.h, строка 81 · prototype

```
bool FCmdLineParameters::GetValue(const FString & InKey,FString & OutValue) const
```

[Разбор связанной реализации](symbols-0968.md#sym-967166)

<a id="sym-967214"></a>

## FCmdLineParameters::GetValueArray

Source/Developer/SubmitToolCore/Public/CommandLine/CmdLineParameters.h, строка 82 · prototype

```
bool FCmdLineParameters::GetValueArray(const FString & InKey,TArray<FString> & OutValue,FString && Delimiter=TEXT (",")) const
```

[Разбор связанной реализации](symbols-0968.md#sym-967168)

<a id="sym-967215"></a>

## FCmdLineParameters::ConfigureCoreLimit

Source/Developer/SubmitToolCore/Public/CommandLine/CmdLineParameters.h, строка 85 · prototype

```
void FCmdLineParameters::ConfigureCoreLimit() const
```

[Разбор связанной реализации](symbols-0968.md#sym-967158)

<a id="sym-967216"></a>

## FCmdLineParameters::ConfigurePerforce

Source/Developer/SubmitToolCore/Public/CommandLine/CmdLineParameters.h, строка 86 · prototype

```
void FCmdLineParameters::ConfigurePerforce() const
```

[Разбор связанной реализации](symbols-0968.md#sym-967159)

<a id="sym-967217"></a>

## FCmdLineParameters::ConfigureTrace

Source/Developer/SubmitToolCore/Public/CommandLine/CmdLineParameters.h, строка 87 · prototype

```
void FCmdLineParameters::ConfigureTrace() const
```

[Разбор связанной реализации](symbols-0968.md#sym-967161)

<a id="sym-967218"></a>

## FConfiguration::Init

Source/Developer/SubmitToolCore/Public/Configuration/Configuration.h, строка 10 · prototype

```
void FConfiguration::Init()
```

[Разбор связанной реализации](symbols-0968.md#sym-967169)

<a id="sym-967219"></a>

## FConfiguration::Substitute

Source/Developer/SubmitToolCore/Public/Configuration/Configuration.h, строка 11 · prototype

```
FString FConfiguration::Substitute(const FString & InStr)
```

[Разбор связанной реализации](symbols-0968.md#sym-967173)

<a id="sym-967220"></a>

## FConfiguration::SubstituteAndNormalizeFilename

Source/Developer/SubmitToolCore/Public/Configuration/Configuration.h, строка 12 · prototype

```
FString FConfiguration::SubstituteAndNormalizeFilename(const FString & InStr)
```

[Разбор связанной реализации](symbols-0968.md#sym-967174)

<a id="sym-967221"></a>

## FConfiguration::SubstituteAndNormalizeDirectory

Source/Developer/SubmitToolCore/Public/Configuration/Configuration.h, строка 13 · prototype

```
FString FConfiguration::SubstituteAndNormalizeDirectory(const FString & InStr)
```

[Разбор связанной реализации](symbols-0968.md#sym-967175)

<a id="sym-967222"></a>

## FConfiguration::AddOrUpdateEntry

Source/Developer/SubmitToolCore/Public/Configuration/Configuration.h, строка 14 · prototype

```
void FConfiguration::AddOrUpdateEntry(const FString & Key,const FString & NewValue)
```

[Разбор связанной реализации](symbols-0968.md#sym-967170)

<a id="sym-967223"></a>

## FConfiguration::GetLastSyncedCLFromUGS

Source/Developer/SubmitToolCore/Public/Configuration/Configuration.h, строка 17 · prototype

```
FString FConfiguration::GetLastSyncedCLFromUGS(const FString & InRootDir)
```

[Разбор связанной реализации](symbols-0968.md#sym-967171)

<a id="sym-967224"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Developer/SubmitToolCore/Public/Logging/SubmitToolLog.h, строка 6 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogValidators,Verbose,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-967225"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Developer/SubmitToolCore/Public/Logging/SubmitToolLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogValidatorsResult,Verbose,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-967226"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Developer/SubmitToolCore/Public/Logging/SubmitToolLog.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogPresubmit,Verbose,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-967227"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Developer/SubmitToolCore/Public/Logging/SubmitToolLog.h, строка 9 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogPresubmitResult,Verbose,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-967228"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Developer/SubmitToolCore/Public/Logging/SubmitToolLog.h, строка 11 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogSubmitTool,Verbose,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-967229"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Developer/SubmitToolCore/Public/Logging/SubmitToolLog.h, строка 12 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogSubmitToolDebug,Verbose,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-967230"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Developer/SubmitToolCore/Public/Logging/SubmitToolLog.h, строка 13 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogSubmitToolP4,Verbose,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-967231"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Developer/SubmitToolCore/Public/Logging/SubmitToolLog.h, строка 14 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogSubmitToolP4Debug,Verbose,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-967232"></a>

## ICacheDataService::GetChangelistCacheData

Source/Developer/SubmitToolCore/Public/Logic/Services/Interfaces/ICacheDataService.h, строка 15 · prototype

```
bool ICacheDataService::GetChangelistCacheData(const FString & InCLId,FChangelistCacheData & OutCLData) const
```

Явное объявление · строки 15–15

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967233"></a>

## ICacheDataService::GetLastValidationDate

Source/Developer/SubmitToolCore/Public/Logic/Services/Interfaces/ICacheDataService.h, строка 17 · prototype

```
const FDateTime ICacheDataService::GetLastValidationDate(const FString & InCLId,const FName & InValidatorId,const FString & InValidatorConfig,const FString & InDepotPath) const
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967234"></a>

## ICacheDataService::UpdateLastValidationForFiles

Source/Developer/SubmitToolCore/Public/Logic/Services/Interfaces/ICacheDataService.h, строка 18 · prototype

```
void ICacheDataService::UpdateLastValidationForFiles(const FString & InCLId,const FName & InValidatorId,const FString & InValidatorConfig,const TArray<FSCFileRef> & InFiles,const FDateTime & InNewTimestamp)
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967235"></a>

## ICacheDataService::GetIntegrationFieldValue

Source/Developer/SubmitToolCore/Public/Logic/Services/Interfaces/ICacheDataService.h, строка 20 · prototype

```
FString ICacheDataService::GetIntegrationFieldValue(const FString & InCLId,const FString & InIntegrationFieldId) const
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967236"></a>

## ICacheDataService::SetIntegrationFieldValue

Source/Developer/SubmitToolCore/Public/Logic/Services/Interfaces/ICacheDataService.h, строка 21 · prototype

```
void ICacheDataService::SetIntegrationFieldValue(const FString & InCLId,const FString & InIntegrationFieldId,const FString & InValue)
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967237"></a>

## ICacheDataService::GetLastKnownShelfUpToDate

Source/Developer/SubmitToolCore/Public/Logic/Services/Interfaces/ICacheDataService.h, строка 23 · prototype

```
FDateTime ICacheDataService::GetLastKnownShelfUpToDate(const FString & InCLId) const
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967238"></a>

## ICacheDataService::SetLastShelfKnownUpToDate

Source/Developer/SubmitToolCore/Public/Logic/Services/Interfaces/ICacheDataService.h, строка 24 · prototype

```
void ICacheDataService::SetLastShelfKnownUpToDate(const FString & InCLId,const FDateTime & InDateTime)
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967239"></a>

## ICacheDataService::SaveCacheToDisk

Source/Developer/SubmitToolCore/Public/Logic/Services/Interfaces/ICacheDataService.h, строка 26 · prototype

```
void ICacheDataService::SaveCacheToDisk()
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967240"></a>

## Expose_TNameOf

Source/Developer/SubmitToolCore/Public/Logic/Services/Interfaces/ICacheDataService.h, строка 29 · prototype

```
Expose_TNameOf(ICacheDataService)
```

[Одноимённые определения макроса](macros.md#macro-532)

<a id="sym-967241"></a>

## IChangelistService::GetCLID

Source/Developer/SubmitToolCore/Public/Logic/Services/Interfaces/IChangelistService.h, строка 17 · prototype

```
const FString IChangelistService::GetCLID() const
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967242"></a>

## IChangelistService::GetCLDescription

Source/Developer/SubmitToolCore/Public/Logic/Services/Interfaces/IChangelistService.h, строка 18 · prototype

```
const FString & IChangelistService::GetCLDescription()
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967243"></a>

## IChangelistService::SetCLDescription

Source/Developer/SubmitToolCore/Public/Logic/Services/Interfaces/IChangelistService.h, строка 19 · prototype

```
bool IChangelistService::SetCLDescription(const FString & NewDescription,bool bNotifyEvent=false)
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967244"></a>

## IChangelistService::GetFilesInCL

Source/Developer/SubmitToolCore/Public/Logic/Services/Interfaces/IChangelistService.h, строка 20 · prototype

```
const TArray<FSCFileRef> & IChangelistService::GetFilesInCL() const
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967245"></a>

## IChangelistService::GetShelvedFilesInCL

Source/Developer/SubmitToolCore/Public/Logic/Services/Interfaces/IChangelistService.h, строка 21 · prototype

```
const TArray<FSCFileRef> & IChangelistService::GetShelvedFilesInCL() const
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967246"></a>

## IChangelistService::HasShelvedFiles

Source/Developer/SubmitToolCore/Public/Logic/Services/Interfaces/IChangelistService.h, строка 22 · prototype

```
bool IChangelistService::HasShelvedFiles() const
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967247"></a>

## IChangelistService::HasP4OperationsRunning

Source/Developer/SubmitToolCore/Public/Logic/Services/Interfaces/IChangelistService.h, строка 23 · prototype

```
bool IChangelistService::HasP4OperationsRunning() const
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967248"></a>

## IChangelistService::IsShelfReady

Source/Developer/SubmitToolCore/Public/Logic/Services/Interfaces/IChangelistService.h, строка 24 · prototype

```
bool IChangelistService::IsShelfReady() const
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967249"></a>

## IChangelistService::IsShelfComplete

Source/Developer/SubmitToolCore/Public/Logic/Services/Interfaces/IChangelistService.h, строка 25 · prototype

```
bool IChangelistService::IsShelfComplete() const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967250"></a>

## IChangelistService::GetOpenFilesInChangelists

Source/Developer/SubmitToolCore/Public/Logic/Services/Interfaces/IChangelistService.h, строка 26 · prototype

```
const TMap<FString,FString> & IChangelistService::GetOpenFilesInChangelists() const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967251"></a>

## IChangelistService::Init

Source/Developer/SubmitToolCore/Public/Logic/Services/Interfaces/IChangelistService.h, строка 28 · prototype

```
void IChangelistService::Init()
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967252"></a>

## IChangelistService::Submit

Source/Developer/SubmitToolCore/Public/Logic/Services/Interfaces/IChangelistService.h, строка 29 · prototype

```
void IChangelistService::Submit(const FString & InDescriptionAddendum=TEXT (""),TFunction<void (const FSCCommand &)> OnComplete=nullptr)
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967253"></a>

## IChangelistService::CreateCLFromDefaultCL

Source/Developer/SubmitToolCore/Public/Logic/Services/Interfaces/IChangelistService.h, строка 30 · prototype

```
void IChangelistService::CreateCLFromDefaultCL()
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967254"></a>

## IChangelistService::FetchChangelistDataAsync

Source/Developer/SubmitToolCore/Public/Logic/Services/Interfaces/IChangelistService.h, строка 31 · prototype

```
void IChangelistService::FetchChangelistDataAsync()
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967255"></a>

## IChangelistService::RevertUnchangedFiles

Source/Developer/SubmitToolCore/Public/Logic/Services/Interfaces/IChangelistService.h, строка 32 · prototype

```
void IChangelistService::RevertUnchangedFiles(TFunction<void (const FSCCommand &)> OnComplete=nullptr)
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967256"></a>

## IChangelistService::UpdateP4CLDescription

Source/Developer/SubmitToolCore/Public/Logic/Services/Interfaces/IChangelistService.h, строка 33 · prototype

```
void IChangelistService::UpdateP4CLDescription()
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967257"></a>

## IChangelistService::UpdateP4CLDescriptionSynchronously

Source/Developer/SubmitToolCore/Public/Logic/Services/Interfaces/IChangelistService.h, строка 34 · prototype

```
void IChangelistService::UpdateP4CLDescriptionSynchronously()
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967258"></a>

## IChangelistService::DeleteShelvedFiles

Source/Developer/SubmitToolCore/Public/Logic/Services/Interfaces/IChangelistService.h, строка 35 · prototype

```
void IChangelistService::DeleteShelvedFiles(TFunction<void (const FSCCommand &)> OnComplete=nullptr)
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967259"></a>

## IChangelistService::ReplaceShelvedFiles

Source/Developer/SubmitToolCore/Public/Logic/Services/Interfaces/IChangelistService.h, строка 36 · prototype

```
void IChangelistService::ReplaceShelvedFiles(TFunction<void (const FSCCommand &)> OnComplete=nullptr)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967260"></a>

## IChangelistService::CreateShelvedFiles

Source/Developer/SubmitToolCore/Public/Logic/Services/Interfaces/IChangelistService.h, строка 37 · prototype

```
void IChangelistService::CreateShelvedFiles(TFunction<void (const FSCCommand &)> OnComplete=nullptr)
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967261"></a>

## IChangelistService::UpdateShelvedFiles

Source/Developer/SubmitToolCore/Public/Logic/Services/Interfaces/IChangelistService.h, строка 38 · prototype

```
void IChangelistService::UpdateShelvedFiles(TArray<FString> InFiles,TFunction<void (const FSCCommand &)> OnComplete=nullptr)
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967262"></a>

## IChangelistService::CheckShelfIsUpToDate

Source/Developer/SubmitToolCore/Public/Logic/Services/Interfaces/IChangelistService.h, строка 39 · prototype

```
void IChangelistService::CheckShelfIsUpToDate(TFunction<void (bool,TArray<FString>)> OnComplete)
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967263"></a>

## IChangelistService::EnsureShelfIsCurrent

Source/Developer/SubmitToolCore/Public/Logic/Services/Interfaces/IChangelistService.h, строка 40 · prototype

```
void IChangelistService::EnsureShelfIsCurrent()
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967264"></a>

## IChangelistService::CancelP4Operations

Source/Developer/SubmitToolCore/Public/Logic/Services/Interfaces/IChangelistService.h, строка 41 · prototype

```
void IChangelistService::CancelP4Operations()
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967265"></a>

## Expose_TNameOf

Source/Developer/SubmitToolCore/Public/Logic/Services/Interfaces/IChangelistService.h, строка 46 · prototype

```
Expose_TNameOf(IChangelistService)
```

[Одноимённые определения макроса](macros.md#macro-532)

<a id="sym-967266"></a>

## ICredentialsService::HasJiraCredentials

Source/Developer/SubmitToolCore/Public/Logic/Services/Interfaces/ICredentialsService.h, строка 13 · prototype

```
bool ICredentialsService::HasJiraCredentials() const
```

Явное объявление · строки 13–13

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967267"></a>

## ICredentialsService::GetEncodedLoginString

Source/Developer/SubmitToolCore/Public/Logic/Services/Interfaces/ICredentialsService.h, строка 14 · prototype

```
const FString & ICredentialsService::GetEncodedLoginString() const
```

Явное объявление · строки 14–14

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967268"></a>

## ICredentialsService::GetUsername

Source/Developer/SubmitToolCore/Public/Logic/Services/Interfaces/ICredentialsService.h, строка 15 · prototype

```
FString ICredentialsService::GetUsername() const
```

Явное объявление · строки 15–15

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967269"></a>

## ICredentialsService::IsOIDCTokenEnabled

Source/Developer/SubmitToolCore/Public/Logic/Services/Interfaces/ICredentialsService.h, строка 16 · prototype

```
bool ICredentialsService::IsOIDCTokenEnabled()
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967270"></a>

## ICredentialsService::IsTokenReady

Source/Developer/SubmitToolCore/Public/Logic/Services/Interfaces/ICredentialsService.h, строка 17 · prototype

```
bool ICredentialsService::IsTokenReady() const
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967271"></a>

## ICredentialsService::GetToken

Source/Developer/SubmitToolCore/Public/Logic/Services/Interfaces/ICredentialsService.h, строка 18 · prototype

```
const FString & ICredentialsService::GetToken() const
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967272"></a>

## ICredentialsService::QueueWorkForToken

Source/Developer/SubmitToolCore/Public/Logic/Services/Interfaces/ICredentialsService.h, строка 19 · prototype

```
UE::Tasks::TTask<void> ICredentialsService::QueueWorkForToken(TFunction<void (const FString &)> InFunction)
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967273"></a>

## ICredentialsService::InvalidateCredentials

Source/Developer/SubmitToolCore/Public/Logic/Services/Interfaces/ICredentialsService.h, строка 21 · prototype

```
void ICredentialsService::InvalidateCredentials()
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967274"></a>

## ICredentialsService::SetLogin

Source/Developer/SubmitToolCore/Public/Logic/Services/Interfaces/ICredentialsService.h, строка 22 · prototype

```
void ICredentialsService::SetLogin(const FString & InUsername,const FString & InPassword)
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967275"></a>

## ICredentialsService::SetJiraToken

Source/Developer/SubmitToolCore/Public/Logic/Services/Interfaces/ICredentialsService.h, строка 23 · prototype

```
void ICredentialsService::SetJiraToken(FJiraToken && InJiraToken)
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967276"></a>

## ICredentialsService::GetJiraToken

Source/Developer/SubmitToolCore/Public/Logic/Services/Interfaces/ICredentialsService.h, строка 24 · prototype

```
const TUniquePtr<FJiraToken> & ICredentialsService::GetJiraToken() const
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967277"></a>

## Expose_TNameOf

Source/Developer/SubmitToolCore/Public/Logic/Services/Interfaces/ICredentialsService.h, строка 27 · prototype

```
Expose_TNameOf(ICredentialsService)
```

[Одноимённые определения макроса](macros.md#macro-532)

<a id="sym-967278"></a>

## ILockdownService::ArePathsInLockdown

Source/Developer/SubmitToolCore/Public/Logic/Services/Interfaces/ILockdownService.h, строка 13 · prototype

```
FSubmitToolLockdownData ILockdownService::ArePathsInLockdown(const TArray<FSCFileRef> & InPaths,const TSet<FString> & InDynamicFiles=TSet<FString> ())
```

Явное объявление · строки 13–13

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967279"></a>

## ILockdownService::IsBlockingOperationRunning

Source/Developer/SubmitToolCore/Public/Logic/Services/Interfaces/ILockdownService.h, строка 14 · prototype

```
bool ILockdownService::IsBlockingOperationRunning() const
```

Явное объявление · строки 14–14

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967280"></a>

## Expose_TNameOf

Source/Developer/SubmitToolCore/Public/Logic/Services/Interfaces/ILockdownService.h, строка 17 · prototype

```
Expose_TNameOf(ILockdownService)
```

[Одноимённые определения макроса](macros.md#macro-532)

<a id="sym-967281"></a>

## FAuthTicket::FAuthTicket

Source/Developer/SubmitToolCore/Public/Logic/Services/Interfaces/ISTSourceControlService.h, строка 15 · prototype

```
FAuthTicket::FAuthTicket()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-967282"></a>

## FAuthTicket::FAuthTicket

Source/Developer/SubmitToolCore/Public/Logic/Services/Interfaces/ISTSourceControlService.h, строка 16 · function

```
FAuthTicket::FAuthTicket(const FString & InUsername,const FString & InPassword)
```

AST · строки 16–16

```
16 Инициализирует — : Username(InUsername), Password(InPassword)
16 Пустое тело функции.
```

<a id="sym-967283"></a>

## FAuthTicket::FAuthTicket

Source/Developer/SubmitToolCore/Public/Logic/Services/Interfaces/ISTSourceControlService.h, строка 17 · function

```
FAuthTicket::FAuthTicket(FStringView TicketString)
```

AST · строки 17–25

```
19 Объявляет — int32 ChopIndex;
20 Если (TicketString.FindChar(':', ChopIndex))
22   Записывает в Username значение TicketString.Left(ChopIndex)
23   Записывает в Password значение TicketString.RightChop(ChopIndex + 1)
```

<a id="sym-967284"></a>

## FAuthTicket::~FAuthTicket

Source/Developer/SubmitToolCore/Public/Logic/Services/Interfaces/ISTSourceControlService.h, строка 26 · function

```
FAuthTicket::~FAuthTicket()
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-967285"></a>

## FAuthTicket::ToString

Source/Developer/SubmitToolCore/Public/Logic/Services/Interfaces/ISTSourceControlService.h, строка 28 · function

```
FString FAuthTicket::ToString() const
```

AST · строки 28–31

```
30 Возвращает TEXT("Basic ") + FBase64::Encode(Username + TEXT(":") + Password)
```

<a id="sym-967286"></a>

## FAuthTicket::IsValid

Source/Developer/SubmitToolCore/Public/Logic/Services/Interfaces/ISTSourceControlService.h, строка 33 · function

```
bool FAuthTicket::IsValid() const
```

AST · строки 33–36

```
35 Возвращает !Username.IsEmpty() && !Password.IsEmpty()
```

<a id="sym-967287"></a>

## FUserData::FUserData

Source/Developer/SubmitToolCore/Public/Logic/Services/Interfaces/ISTSourceControlService.h, строка 44 · function

```
FUserData::FUserData(const FString & Username,const FString & Name,const FString & Email)
```

AST · строки 44–45

```
44 Инициализирует — : Name(Name), Username(Username), Email(Email)
45 Пустое тело функции.
```

<a id="sym-967288"></a>

## FUserData::Contains

Source/Developer/SubmitToolCore/Public/Logic/Services/Interfaces/ISTSourceControlService.h, строка 51 · function

```
bool FUserData::Contains(const FString & SubString) const
```

AST · строки 51–56

```
53 Возвращает Name.Contains(SubString, ESearchCase::IgnoreCase) || Username.Contains(SubString, ESearchCase::IgnoreCase) || Email.Contains(SubString, ESearchCase::IgnoreCase)
```

<a id="sym-967289"></a>

## FUserData::GetDisplayText

Source/Developer/SubmitToolCore/Public/Logic/Services/Interfaces/ISTSourceControlService.h, строка 58 · function

```
FString FUserData::GetDisplayText()
```

AST · строки 58–61

```
60 Возвращает Name + " - " + Username + " - " + Email
```

<a id="sym-967290"></a>

## FSCResultInfo::Append

Source/Developer/SubmitToolCore/Public/Logic/Services/Interfaces/ISTSourceControlService.h, строка 67 · function

```
void FSCResultInfo::Append(const FSCResultInfo & InResultInfo)
```

AST · строки 67–71

```
69 Вызывает InfoMessages.Append(InResultInfo.InfoMessages)
70 Вызывает ErrorMessages.Append(InResultInfo.ErrorMessages)
```

<a id="sym-967291"></a>

## FSCResultInfo::HasErrors

Source/Developer/SubmitToolCore/Public/Logic/Services/Interfaces/ISTSourceControlService.h, строка 73 · function

```
bool FSCResultInfo::HasErrors() const
```

AST · строки 73–76

```
75 Возвращает !ErrorMessages.IsEmpty()
```

<a id="sym-967292"></a>

## FSCCStream::FSCCStream

Source/Developer/SubmitToolCore/Public/Logic/Services/Interfaces/ISTSourceControlService.h, строка 89 · function

```
FSCCStream::FSCCStream(const FString & InName,const FString & InParent,const FString & InType)
```

AST · строки 89–91

```
90 Инициализирует — : Name(InName), Parent(InParent), Type(InType)
91 Пустое тело функции.
```

<a id="sym-967293"></a>

## ISTSourceControlService::InitializeParameters

Source/Developer/SubmitToolCore/Public/Logic/Services/Interfaces/ISTSourceControlService.h, строка 127 · prototype

```
void ISTSourceControlService::InitializeParameters(const FSubmitToolParameters & InParameters)
```

Явное объявление · строки 127–127

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967294"></a>

## ISTSourceControlService::GetUsers

Source/Developer/SubmitToolCore/Public/Logic/Services/Interfaces/ISTSourceControlService.h, строка 128 · prototype

```
void ISTSourceControlService::GetUsers(const FOnUsersGet::FDelegate & Callback)
```

Явное объявление · строки 128–128

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967295"></a>

## ISTSourceControlService::GetGroups

Source/Developer/SubmitToolCore/Public/Logic/Services/Interfaces/ISTSourceControlService.h, строка 129 · prototype

```
void ISTSourceControlService::GetGroups(const FOnGroupsGet::FDelegate & Callback)
```

Явное объявление · строки 129–129

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967296"></a>

## ISTSourceControlService::GetUsersAndGroups

Source/Developer/SubmitToolCore/Public/Logic/Services/Interfaces/ISTSourceControlService.h, строка 130 · prototype

```
void ISTSourceControlService::GetUsersAndGroups(const FOnUsersAndGroupsGet::FDelegate & Callback)
```

Явное объявление · строки 130–130

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967297"></a>

## ISTSourceControlService::DownloadFiles

Source/Developer/SubmitToolCore/Public/Logic/Services/Interfaces/ISTSourceControlService.h, строка 132 · prototype

```
UE::Tasks::TTask<bool> ISTSourceControlService::DownloadFiles(TArray<FString> && FilePaths,TMap<FString,FSharedBuffer> & OutFileBuffers,bool bSilentErrors=false)
```

Явное объявление · строки 132–132

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967298"></a>

## ISTSourceControlService::GetRecentUsers

Source/Developer/SubmitToolCore/Public/Logic/Services/Interfaces/ISTSourceControlService.h, строка 133 · prototype

```
const TArray<TSharedPtr<FUserData>> & ISTSourceControlService::GetRecentUsers() const
```

Явное объявление · строки 133–133

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967299"></a>

## ISTSourceControlService::AddRecentUser

Source/Developer/SubmitToolCore/Public/Logic/Services/Interfaces/ISTSourceControlService.h, строка 134 · prototype

```
void ISTSourceControlService::AddRecentUser(TSharedPtr<FUserData> & User)
```

Явное объявление · строки 134–134

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967300"></a>

## ISTSourceControlService::GetRecentGroups

Source/Developer/SubmitToolCore/Public/Logic/Services/Interfaces/ISTSourceControlService.h, строка 135 · prototype

```
const TArray<TSharedPtr<FString>> & ISTSourceControlService::GetRecentGroups() const
```

Явное объявление · строки 135–135

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967301"></a>

## ISTSourceControlService::AddRecentGroup

Source/Developer/SubmitToolCore/Public/Logic/Services/Interfaces/ISTSourceControlService.h, строка 136 · prototype

```
void ISTSourceControlService::AddRecentGroup(TSharedPtr<FString> & Group)
```

Явное объявление · строки 136–136

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967302"></a>

## ISTSourceControlService::GetUserDataFromCache

Source/Developer/SubmitToolCore/Public/Logic/Services/Interfaces/ISTSourceControlService.h, строка 138 · prototype

```
TSharedPtr<FUserData> ISTSourceControlService::GetUserDataFromCache(const FString & Username) const
```

Явное объявление · строки 138–138

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967303"></a>

## ISTSourceControlService::GetClientStreams

Source/Developer/SubmitToolCore/Public/Logic/Services/Interfaces/ISTSourceControlService.h, строка 140 · prototype

```
const TArray<FSCCStream * > & ISTSourceControlService::GetClientStreams() const
```

Явное объявление · строки 140–140

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967304"></a>

## ISTSourceControlService::GetSCCStream

Source/Developer/SubmitToolCore/Public/Logic/Services/Interfaces/ISTSourceControlService.h, строка 141 · prototype

```
const FSCCStream * ISTSourceControlService::GetSCCStream(const FString & InStreamName)
```

Явное объявление · строки 141–141

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967305"></a>

## ISTSourceControlService::GetRootStreamName

Source/Developer/SubmitToolCore/Public/Logic/Services/Interfaces/ISTSourceControlService.h, строка 142 · prototype

```
const FString ISTSourceControlService::GetRootStreamName()
```

Явное объявление · строки 142–142

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967306"></a>

## ISTSourceControlService::GetCurrentStreamName

Source/Developer/SubmitToolCore/Public/Logic/Services/Interfaces/ISTSourceControlService.h, строка 143 · prototype

```
const FString ISTSourceControlService::GetCurrentStreamName()
```

Явное объявление · строки 143–143

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967307"></a>

## ISTSourceControlService::GetDepotStreamDepth

Source/Developer/SubmitToolCore/Public/Logic/Services/Interfaces/ISTSourceControlService.h, строка 144 · prototype

```
int32 ISTSourceControlService::GetDepotStreamDepth(const FString & InDepotName)
```

Явное объявление · строки 144–144

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967308"></a>

## ISTSourceControlService::GetAuthTicket

Source/Developer/SubmitToolCore/Public/Logic/Services/Interfaces/ISTSourceControlService.h, строка 145 · prototype

```
const FAuthTicket & ISTSourceControlService::GetAuthTicket()
```

Явное объявление · строки 145–145

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967309"></a>

## ISTSourceControlService::RequestCancel

Source/Developer/SubmitToolCore/Public/Logic/Services/Interfaces/ISTSourceControlService.h, строка 146 · prototype

```
void ISTSourceControlService::RequestCancel()
```

Явное объявление · строки 146–146

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967310"></a>

## ISTSourceControlService::IsBusy

Source/Developer/SubmitToolCore/Public/Logic/Services/Interfaces/ISTSourceControlService.h, строка 147 · prototype

```
bool ISTSourceControlService::IsBusy() const
```

Явное объявление · строки 147–147

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967311"></a>

## ISTSourceControlService::RunCommand

Source/Developer/SubmitToolCore/Public/Logic/Services/Interfaces/ISTSourceControlService.h, строка 149 · function

```
void ISTSourceControlService::RunCommand(FSCCommand && InCommand,FOnSCCCommandComplete InCompleteCallback)
```

AST · строки 149–163

```
151 Вызывает check(InCompleteCallback.IsBound())
152 Объявляет — TSharedRef<FSCCommand> Command = MakeShared<FSCCommand>(MoveTemp(InCommand));
154 Объявляет — UE::Tasks::FTask CommandTask = UE::Tasks::Launch(UE_SOURCE_LOCATION, [this, Command, InCompleteCallback] { Command->bSuccess = RunCommandInternal(*Command); UE::Tasks::Launch(UE_SOURCE_LOCATION, [InCompleteCallback, Command] { TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*FString::Printf(TEXT("RunP4Command_%s_Callback"), *Command->Command)); InCompleteCallback.Execute(*Command); }, LowLevelTasks::ETaskPriority::Normal, UE::Tasks::EExtendedTaskPriority::GameThreadNormalPri); });
```

<a id="sym-967312"></a>

## ISTSourceControlService::RunCommand::__anon197add1e0102

Source/Developer/SubmitToolCore/Public/Logic/Services/Interfaces/ISTSourceControlService.h, строка 155 · function

```
ISTSourceControlService::RunCommand::__anon197add1e0102
```

Лямбда AST · строки 155–162

```
154 Захват лямбды — [this, Command, InCompleteCallback]
156 Записывает в Command->bSuccess значение RunCommandInternal(*Command)
157 Вызывает UE::Tasks::Launch(UE_SOURCE_LOCATION, [InCompleteCallback, Command] { TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*FString::Printf(TEXT("RunP4Command_%s_Callback"), *Command->Command)); InCompleteCallback.Execute(*Command); }, LowLevelTasks::ETaskPriority::Normal, UE::Tasks::EExtendedTaskPriority::GameThreadNormalPri)
```

<a id="sym-967313"></a>

## ISTSourceControlService::RunCommand::__anon197add1e0102::__anon197add1e0202

Source/Developer/SubmitToolCore/Public/Logic/Services/Interfaces/ISTSourceControlService.h, строка 158 · function

```
ISTSourceControlService::RunCommand::__anon197add1e0102::__anon197add1e0202
```

Лямбда AST · строки 158–161

```
157 Захват лямбды — [InCompleteCallback, Command]
159 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*FString::Printf(TEXT("RunP4Command_%s_Callback"), *Command->Command))
160 Вызывает InCompleteCallback.Execute(*Command)
```

<a id="sym-967314"></a>

## ISTSourceControlService::RunCommand

Source/Developer/SubmitToolCore/Public/Logic/Services/Interfaces/ISTSourceControlService.h, строка 166 · function

```
void ISTSourceControlService::RunCommand(FString && InCommand,TArray<FString> && InAdditionalArgs,FOnSCCCommandComplete InCompleteCallback,bool bSilentErrors=false)
```

AST · строки 166–170

```
168 Вызывает check(InCompleteCallback.IsBound())
169 Вызывает RunCommand(FSCCommand(MoveTemp(InCommand), MoveTemp(InAdditionalArgs), false, bSilentErrors), InCompleteCallback)
```

<a id="sym-967315"></a>

## ISTSourceControlService::RunCommand

Source/Developer/SubmitToolCore/Public/Logic/Services/Interfaces/ISTSourceControlService.h, строка 173 · function

```
UE::Tasks::TTask<TSharedRef<FSCCommand>> ISTSourceControlService::RunCommand(FString && InCommand,TArray<FString> && InAdditionalArgs,bool bSilentErrors=false)
```

AST · строки 173–181

```
175 Объявляет — TSharedRef<FSCCommand> Command = MakeShared<FSCCommand>(MoveTemp(InCommand), MoveTemp(InAdditionalArgs), false, bSilentErrors);
176 Возвращает UE::Tasks::Launch(UE_SOURCE_LOCATION, [this, Command, bSilentErrors] { Command->bSuccess = RunCommandInternal(*Command); return Command; })
```

<a id="sym-967316"></a>

## ISTSourceControlService::RunCommand::__anon197add1e0302

Source/Developer/SubmitToolCore/Public/Logic/Services/Interfaces/ISTSourceControlService.h, строка 177 · function

```
ISTSourceControlService::RunCommand::__anon197add1e0302
```

Лямбда AST · строки 177–180

```
176 Захват лямбды — [this, Command, bSilentErrors]
178 Записывает в Command->bSuccess значение RunCommandInternal(*Command)
179 Возвращает Command
```

<a id="sym-967317"></a>

## ISTSourceControlService::RunSyncCommand

Source/Developer/SubmitToolCore/Public/Logic/Services/Interfaces/ISTSourceControlService.h, строка 184 · function

```
FSCCommand ISTSourceControlService::RunSyncCommand(FString && InCommand,TArray<FString> && InAdditionalArgs,bool bSilentErrors=false)
```

AST · строки 184–189

```
186 Объявляет — FSCCommand Command(MoveTemp(InCommand), MoveTemp(InAdditionalArgs), false, bSilentErrors);
187 Записывает в Command.bSuccess значение RunCommandInternal(Command)
188 Возвращает MoveTemp(Command)
```

<a id="sym-967318"></a>

## ISTSourceControlService::RunSyncCommand

Source/Developer/SubmitToolCore/Public/Logic/Services/Interfaces/ISTSourceControlService.h, строка 191 · function

```
void ISTSourceControlService::RunSyncCommand(FSCCommand & InCommand)
```

AST · строки 191–194

```
193 Записывает в InCommand.bSuccess значение RunCommandInternal(InCommand)
```

<a id="sym-967319"></a>

## ISTSourceControlService::RunCommandInternal

Source/Developer/SubmitToolCore/Public/Logic/Services/Interfaces/ISTSourceControlService.h, строка 196 · prototype

```
bool ISTSourceControlService::RunCommandInternal(FSCCommand & InCommand)
```

Явное объявление · строки 196–196

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967320"></a>

## Expose_TNameOf

Source/Developer/SubmitToolCore/Public/Logic/Services/Interfaces/ISTSourceControlService.h, строка 200 · prototype

```
Expose_TNameOf(ISTSourceControlService)
```

[Одноимённые определения макроса](macros.md#macro-532)

<a id="sym-967321"></a>

## ISubmitToolExtensions::SelectPreflightTemplate

Source/Developer/SubmitToolCore/Public/Logic/Services/Interfaces/ISubmitToolExtensions.h, строка 16 · prototype

```
TOptional<FPreflightTemplateDefinition> ISubmitToolExtensions::SelectPreflightTemplate(const TArray<FSCFileRef> & InFilesInCL,const TSharedPtr<FSubmitToolServiceProvider> & InServiceProvider,const FHordeParameters & InHordeParams) const
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967322"></a>

## Expose_TNameOf

Source/Developer/SubmitToolCore/Public/Logic/Services/Interfaces/ISubmitToolExtensions.h, строка 22 · prototype

```
Expose_TNameOf(ISubmitToolExtensions)
```

[Одноимённые определения макроса](macros.md#macro-532)

<a id="sym-967323"></a>

## ISubmitToolService::~ISubmitToolService

Source/Developer/SubmitToolCore/Public/Logic/Services/Interfaces/ISubmitToolService.h, строка 10 · prototype

```
ISubmitToolService::~ISubmitToolService()
```

Явное объявление · строки 10–10

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-967324"></a>

## ITagService::GetTag

Source/Developer/SubmitToolCore/Public/Logic/Services/Interfaces/ITagService.h, строка 12 · prototype

```
FTag * ITagService::GetTag(const FString & InTagID)
```

Явное объявление · строки 12–12

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967325"></a>

## ITagService::GetTagOfType

Source/Developer/SubmitToolCore/Public/Logic/Services/Interfaces/ITagService.h, строка 13 · prototype

```
FTag * ITagService::GetTagOfType(const FString & InType)
```

Явное объявление · строки 13–13

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967326"></a>

## ITagService::GetTagOfSubtype

Source/Developer/SubmitToolCore/Public/Logic/Services/Interfaces/ITagService.h, строка 14 · prototype

```
FTag * ITagService::GetTagOfSubtype(const FString & InTagSubtype)
```

Явное объявление · строки 14–14

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967327"></a>

## ITagService::GetTagsArray

Source/Developer/SubmitToolCore/Public/Logic/Services/Interfaces/ITagService.h, строка 15 · prototype

```
const TArray<const FTag * > & ITagService::GetTagsArray() const
```

Явное объявление · строки 15–15

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967328"></a>

## ITagService::ParseCLDescription

Source/Developer/SubmitToolCore/Public/Logic/Services/Interfaces/ITagService.h, строка 17 · prototype

```
void ITagService::ParseCLDescription()
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967329"></a>

## ITagService::ReApplyTags

Source/Developer/SubmitToolCore/Public/Logic/Services/Interfaces/ITagService.h, строка 18 · prototype

```
void ITagService::ReApplyTags()
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967330"></a>

## ITagService::ApplyTag

Source/Developer/SubmitToolCore/Public/Logic/Services/Interfaces/ITagService.h, строка 19 · prototype

```
void ITagService::ApplyTag(const FString & InTagID)
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967331"></a>

## ITagService::ApplyTag

Source/Developer/SubmitToolCore/Public/Logic/Services/Interfaces/ITagService.h, строка 20 · prototype

```
void ITagService::ApplyTag(FTag & InTag)
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967332"></a>

## ITagService::UpdateTagsInCL

Source/Developer/SubmitToolCore/Public/Logic/Services/Interfaces/ITagService.h, строка 21 · prototype

```
void ITagService::UpdateTagsInCL()
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967333"></a>

## ITagService::RemoveTag

Source/Developer/SubmitToolCore/Public/Logic/Services/Interfaces/ITagService.h, строка 22 · prototype

```
void ITagService::RemoveTag(const FString & InTagID)
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967334"></a>

## ITagService::RemoveTag

Source/Developer/SubmitToolCore/Public/Logic/Services/Interfaces/ITagService.h, строка 23 · prototype

```
void ITagService::RemoveTag(FTag & InTag)
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967335"></a>

## ITagService::SetTagValues

Source/Developer/SubmitToolCore/Public/Logic/Services/Interfaces/ITagService.h, строка 24 · prototype

```
void ITagService::SetTagValues(const FString & InTagID,const FString & InValues)
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967336"></a>

## ITagService::SetTagValues

Source/Developer/SubmitToolCore/Public/Logic/Services/Interfaces/ITagService.h, строка 25 · prototype

```
void ITagService::SetTagValues(FTag & InTag,const FString & InValues)
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967337"></a>

## ITagService::SetTagValues

Source/Developer/SubmitToolCore/Public/Logic/Services/Interfaces/ITagService.h, строка 26 · prototype

```
void ITagService::SetTagValues(FTag & InTag,const TArray<FString> & InValues)
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967338"></a>

## Expose_TNameOf

Source/Developer/SubmitToolCore/Public/Logic/Services/Interfaces/ITagService.h, строка 31 · prototype

```
Expose_TNameOf(ITagService)
```

[Одноимённые определения макроса](macros.md#macro-532)

<a id="sym-967339"></a>

## FSubmitToolServiceProvider::FSubmitToolServiceProvider

Source/Developer/SubmitToolCore/Public/Logic/Services/SubmitToolServiceProvider.h, строка 18 · function

```
FSubmitToolServiceProvider::FSubmitToolServiceProvider()
```

Передаёт управление OnProviderReady.Broadcast с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 18–21

```
20 Вызывает OnProviderReady.Broadcast(*this)
```

<a id="sym-967340"></a>

## FSubmitToolServiceProvider::GetService

Source/Developer/SubmitToolCore/Public/Logic/Services/SubmitToolServiceProvider.h, строка 26 · function

```
TSharedPtr<T> FSubmitToolServiceProvider::GetService()
```

AST · строки 26–35

```
28 Объявляет — FString TypeIdx = TNameOf<T>::GetName();
29 Если (Services.Contains(TypeIdx))
31   Возвращает StaticCastSharedPtr<T>(Services[TypeIdx])
34 Возвращает nullptr
```

<a id="sym-967341"></a>

## FSubmitToolServiceProvider::HasService

Source/Developer/SubmitToolCore/Public/Logic/Services/SubmitToolServiceProvider.h, строка 38 · function

```
bool FSubmitToolServiceProvider::HasService() const
```

AST · строки 38–41

```
40 Возвращает Services.Contains(TNameOf<T>::GetName())
```

<a id="sym-967342"></a>

## FSubmitToolServiceProvider::GetService

Source/Developer/SubmitToolCore/Public/Logic/Services/SubmitToolServiceProvider.h, строка 44 · function

```
TSharedPtr<T> FSubmitToolServiceProvider::GetService(const FString & InName)
```

AST · строки 44–52

```
46 Если (Services.Contains(InName))
48   Возвращает StaticCastSharedPtr<T>(Services[InName])
51 Возвращает nullptr
```

<a id="sym-967343"></a>

## FSubmitToolServiceProvider::RegisterService

Source/Developer/SubmitToolCore/Public/Logic/Services/SubmitToolServiceProvider.h, строка 55 · function

```
void FSubmitToolServiceProvider::RegisterService(TSharedRef<T> InService)
```

AST · строки 55–60

```
57 Объявляет — TSharedPtr<ISubmitToolService>& Service = Services.FindOrAdd(TNameOf<T>::GetName());
58 Вызывает ensureAlwaysMsgf(Service == nullptr, TEXT("Service %s was re-registered"), TNameOf<T>::GetName())
59 Записывает в Service значение StaticCastSharedPtr<ISubmitToolService>(InService.ToSharedPtr())
```

<a id="sym-967344"></a>

## FSubmitToolServiceProvider::RegisterService

Source/Developer/SubmitToolCore/Public/Logic/Services/SubmitToolServiceProvider.h, строка 64 · function

```
void FSubmitToolServiceProvider::RegisterService(TSharedRef<T> InService,const FString & InName)
```

AST · строки 64–69

```
66 Объявляет — TSharedPtr<ISubmitToolService>& Service = Services.FindOrAdd(InName);
67 Вызывает ensureAlwaysMsgf(Service == nullptr, TEXT("Service %s was re-registered"), *InName)
68 Записывает в Service значение StaticCastSharedPtr<ISubmitToolService>(InService.ToSharedPtr())
```

<a id="sym-967345"></a>

## FValidatorFactory::Get

Source/Developer/SubmitToolCore/Public/Logic/Validators/ValidatorFactory.h, строка 18 · prototype

```
FValidatorFactory & FValidatorFactory::Get()
```

[Разбор связанной реализации](symbols-0968.md#sym-967184)

<a id="sym-967346"></a>

## FValidatorFactory::Register

Source/Developer/SubmitToolCore/Public/Logic/Validators/ValidatorFactory.h, строка 20 · prototype

```
void FValidatorFactory::Register(const FString & TypeName,FValidatorConstructor InCreator)
```

[Разбор связанной реализации](symbols-0968.md#sym-967185)

<a id="sym-967347"></a>

## FValidatorFactory::Create

Source/Developer/SubmitToolCore/Public/Logic/Validators/ValidatorFactory.h, строка 22 · prototype

```
TSharedPtr<FValidatorBase> FValidatorFactory::Create(const FString & TypeName,const FName & Id,const FSubmitToolParameters & Params,const TSharedRef<FSubmitToolServiceProvider> & ServiceProvider,const FString & Definition) const
```

[Разбор связанной реализации](symbols-0968.md#sym-967186)

<a id="sym-967348"></a>

## FValidatorRegistrar::FValidatorRegistrar

Source/Developer/SubmitToolCore/Public/Logic/Validators/ValidatorFactory.h, строка 35 · function

```
FValidatorRegistrar::FValidatorRegistrar(const FString & TypeName,FValidatorFactory::FValidatorConstructor Creator)
```

AST · строки 35–38

```
37 Вызывает FValidatorFactory::Get().Register(TypeName, MoveTemp(Creator))
```

<a id="sym-967349"></a>

## FChangelistCacheData::GetLastValidationDate

Source/Developer/SubmitToolCore/Public/Models/CacheData.h, строка 48 · function

```
const FDateTime FChangelistCacheData::GetLastValidationDate(const FString & InFilePath,const FName & InValidatorId,const FString & InValidatorConfig) const
```

AST · строки 48–56

```
50 Если (LastFileValidations.Contains(InFilePath) && LastFileValidations[InFilePath].LastValidationDateTimes.Contains(InValidatorId) && LastFileValidations[InFilePath].LastValidationDateTimes[InValidatorId].ValidatorConfig.Equals(InValidatorConfig, ESearchCase::IgnoreCase))
52   Возвращает LastFileValidations[InFilePath].LastValidationDateTimes[InValidatorId].LastValidationSuccess
55 Возвращает FDateTime::MinValue()
```

<a id="sym-967350"></a>

## FIntegrationOptionBase::FIntegrationOptionBase

Source/Developer/SubmitToolCore/Public/Models/IntegrationOptions.h, строка 11 · function

```
FIntegrationOptionBase::FIntegrationOptionBase(const FJiraIntegrationField & InFieldDefinition)
```

AST · строки 11–12

```
11 Инициализирует — : FieldDefinition(InFieldDefinition)
12 Пустое тело функции.
```

<a id="sym-967351"></a>

## FIntegrationOptionBase::~FIntegrationOptionBase

Source/Developer/SubmitToolCore/Public/Models/IntegrationOptions.h, строка 13 · function

```
FIntegrationOptionBase::~FIntegrationOptionBase()
```

AST · строки 13–13

```
13 Пустое тело функции.
```

<a id="sym-967352"></a>

## FIntegrationOptionBase::GetJiraValue

Source/Developer/SubmitToolCore/Public/Models/IntegrationOptions.h, строка 19 · prototype

```
bool FIntegrationOptionBase::GetJiraValue(FString & OutValue)
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967353"></a>

## FIntegrationOptionBase::SetValue

Source/Developer/SubmitToolCore/Public/Models/IntegrationOptions.h, строка 20 · prototype

```
void FIntegrationOptionBase::SetValue(const FString & InValue)
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967354"></a>

## FIntegrationEmptyOption::FIntegrationEmptyOption

Source/Developer/SubmitToolCore/Public/Models/IntegrationOptions.h, строка 27 · function

```
FIntegrationEmptyOption::FIntegrationEmptyOption(const FJiraIntegrationField & InFieldDefinition)
```

AST · строки 27–28

```
27 Инициализирует — : FIntegrationOptionBase(InFieldDefinition)
28 Пустое тело функции.
```

<a id="sym-967355"></a>

## FIntegrationEmptyOption::GetJiraValue

Source/Developer/SubmitToolCore/Public/Models/IntegrationOptions.h, строка 30 · function

```
bool FIntegrationEmptyOption::GetJiraValue(FString & OutValue)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 30–33

```
32 Возвращает false
```

<a id="sym-967356"></a>

## FIntegrationEmptyOption::SetValue

Source/Developer/SubmitToolCore/Public/Models/IntegrationOptions.h, строка 35 · function

```
void FIntegrationEmptyOption::SetValue(const FString & InValue)
```

AST · строки 35–37

```
36 Пустое тело функции.
```

<a id="sym-967357"></a>

## FIntegrationBoolOption::FIntegrationBoolOption

Source/Developer/SubmitToolCore/Public/Models/IntegrationOptions.h, строка 43 · function

```
FIntegrationBoolOption::FIntegrationBoolOption(const FJiraIntegrationField & InFieldDefinition,bool InDefaultValue=false)
```

AST · строки 43–46

```
43 Инициализирует — : FIntegrationOptionBase(InFieldDefinition), Value(InDefaultValue)
46 Пустое тело функции.
```

<a id="sym-967358"></a>

## FIntegrationBoolOption::GetJiraValue

Source/Developer/SubmitToolCore/Public/Models/IntegrationOptions.h, строка 49 · function

```
bool FIntegrationBoolOption::GetJiraValue(FString & OutValue)
```

AST · строки 49–69

```
51 Если (FieldDefinition.JiraValues.Num() == 0)
53   Возвращает false
55 Иначе
55   Если (FieldDefinition.JiraValues.Num() == 1)
57     Если (Value)
59       Записывает в OutValue значение FieldDefinition.JiraValues[0]
62     Возвращает Value
64   Иначе
66     Записывает в OutValue значение Value ? FieldDefinition.JiraValues[0] : FieldDefinition.JiraValues[1]
67     Возвращает true
```

<a id="sym-967359"></a>

## FIntegrationBoolOption::SetValue

Source/Developer/SubmitToolCore/Public/Models/IntegrationOptions.h, строка 71 · function

```
void FIntegrationBoolOption::SetValue(const FString & InValue)
```

AST · строки 71–77

```
73 Если (InValue.Equals(FieldDefinition.JiraValues[0], ESearchCase::IgnoreCase))
75   Записывает в Value значение true
```

<a id="sym-967360"></a>

## FIntegrationTextOption::FIntegrationTextOption

Source/Developer/SubmitToolCore/Public/Models/IntegrationOptions.h, строка 83 · function

```
FIntegrationTextOption::FIntegrationTextOption(const FJiraIntegrationField & InFieldDefinition)
```

AST · строки 83–86

```
83 Инициализирует — : FIntegrationOptionBase(InFieldDefinition), Value(InFieldDefinition.Default)
86 Пустое тело функции.
```

<a id="sym-967361"></a>

## FIntegrationTextOption::GetJiraValue

Source/Developer/SubmitToolCore/Public/Models/IntegrationOptions.h, строка 90 · function

```
bool FIntegrationTextOption::GetJiraValue(FString & OutValue)
```

AST · строки 90–94

```
92 Записывает в OutValue значение Value
93 Возвращает !OutValue.IsEmpty()
```

<a id="sym-967362"></a>

## FIntegrationTextOption::SetValue

Source/Developer/SubmitToolCore/Public/Models/IntegrationOptions.h, строка 96 · function

```
void FIntegrationTextOption::SetValue(const FString & InValue)
```

Выполняет присваивание Value из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 96–99

```
98 Записывает в Value значение InValue
```

<a id="sym-967363"></a>

## FIntegrationComboOption::FIntegrationComboOption

Source/Developer/SubmitToolCore/Public/Models/IntegrationOptions.h, строка 105 · function

```
FIntegrationComboOption::FIntegrationComboOption(const FJiraIntegrationField & InFieldDefinition)
```

AST · строки 105–111

```
105 Инициализирует — : FIntegrationTextOption(InFieldDefinition)
107 Перебор — for(const FString& OptionValue : FieldDefinition.JiraValues)
109   Вызывает ComboValues.Add(MakeShared<FString>(OptionValue))
```

<a id="sym-967364"></a>

## FJiraIssue::FJiraIssue

Source/Developer/SubmitToolCore/Public/Models/JiraIssue.h, строка 14 · prototype

```
FJiraIssue::FJiraIssue()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-967365"></a>

## FJiraIssue::FJiraIssue

Source/Developer/SubmitToolCore/Public/Models/JiraIssue.h, строка 15 · function

```
FJiraIssue::FJiraIssue(const FString & InKey,const FString & InSummary,const FString & InLink,const FString & InDescription,const FString & InPriority,const FString & InStatus,const FString & InIssueType)
```

AST · строки 15–24

```
15 Инициализирует — : Key(InKey), Summary(InSummary), Link(InLink), Description(InDescription), Priority(InPriority), Status(InStatus), IssueType(InIssueType)
23 Пустое тело функции.
```

<a id="sym-967366"></a>

## FCaseInsensitiveStringKeyFuncs::Matches

Source/Developer/SubmitToolCore/Public/Models/LockdownData.h, строка 19 · function

```
bool FCaseInsensitiveStringKeyFuncs::Matches(const FString & A,const FString & B)
```

Возвращает результат A.Equals с аргументами B, ESearchCase::IgnoreCase. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает A.Equals(B, ESearchCase::IgnoreCase)
```

<a id="sym-967367"></a>

## FCaseInsensitiveStringKeyFuncs::GetKeyHash

Source/Developer/SubmitToolCore/Public/Models/LockdownData.h, строка 23 · function

```
uint32 FCaseInsensitiveStringKeyFuncs::GetKeyHash(const FString & Key)
```

AST · строки 23–27

```
25 Объявляет — const FString Lower = Key.ToLower();
26 Возвращает UE::HashStringFNV1a32(MakeStringView(*Lower))
```

<a id="sym-967368"></a>

## FSubmitToolLockdownData::Append

Source/Developer/SubmitToolCore/Public/Models/LockdownData.h, строка 38 · function

```
void FSubmitToolLockdownData::Append(FSubmitToolLockdownData && OtherLockdown)
```

AST · строки 38–61

```
40 Если (OtherLockdown.LockdownType == ELockdownType::None)
42   Завершает вызов без значения
45 Вызывает GroupNames.Append(MoveTemp(OtherLockdown.GroupNames))
46 Вызывает GroupMessages.Append(MoveTemp(OtherLockdown.GroupMessages))
47 Цикл — for (auto It = OtherLockdown.RequiredTags.CreateIterator(); It; ++It)
49   Если (RequiredTags.Contains(It->Key))
51     Вызывает RequiredTags[It->Key].Append(MoveTemp(It->Value))
52     Вызывает It.RemoveCurrent()
55 Вызывает RequiredTags.Append(MoveTemp(OtherLockdown.RequiredTags))
56 Обновляет bIsAllowlisted операцией &= с OtherLockdown.bIsAllowlisted
57 Если (LockdownType < OtherLockdown.LockdownType)
59   Записывает в LockdownType значение OtherLockdown.LockdownType
```

<a id="sym-967369"></a>

## ParsePreflightEnum

Source/Developer/SubmitToolCore/Public/Models/PreflightData.h, строка 28 · function

```
PreflightEnum ParsePreflightEnum(const FString & String)
```

AST · строки 28–35

```
30 Объявляет — UEnum* PreflightOutcomeEnum = StaticEnum<PreflightEnum>();
31 Вызывает check(PreflightOutcomeEnum)
33 Объявляет — int64 EnumValue = PreflightOutcomeEnum->GetValueByNameString(String);
34 Возвращает (PreflightEnum)(EnumValue >= 0 ? EnumValue : 0)
```

<a id="sym-967370"></a>

## FPreflightResultData::WasSuccessful

Source/Developer/SubmitToolCore/Public/Models/PreflightData.h, строка 49 · function

```
bool FPreflightResultData::WasSuccessful() const
```

AST · строки 49–52

```
51 Возвращает State == EPreflightState::Completed && Outcome == EPreflightOutcome::Success && Errors.Num() == 0
```

<a id="sym-967371"></a>

## FPreflightResultData::operator ==

Source/Developer/SubmitToolCore/Public/Models/PreflightData.h, строка 54 · function

```
bool FPreflightResultData::operator ==(const FPreflightResultData & other) const
```

AST · строки 54–57

```
56 Возвращает State == other.State && Outcome == other.Outcome
```

<a id="sym-967372"></a>

## FPreflightResultData::operator !=

Source/Developer/SubmitToolCore/Public/Models/PreflightData.h, строка 59 · function

```
bool FPreflightResultData::operator !=(const FPreflightResultData & other) const
```

AST · строки 59–62

```
61 Возвращает !(*this == other)
```

<a id="sym-967373"></a>

## FPFStep::operator ==

Source/Developer/SubmitToolCore/Public/Models/PreflightData.h, строка 82 · prototype

```
bool FPFStep::operator ==(const FPFStep & other) const
```

Явное объявление · строки 82–82

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-967374"></a>

## FPFStep::operator !=

Source/Developer/SubmitToolCore/Public/Models/PreflightData.h, строка 83 · prototype

```
bool FPFStep::operator !=(const FPFStep & other) const
```

Явное объявление · строки 83–83

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-967375"></a>

## FPFBatch::operator ==

Source/Developer/SubmitToolCore/Public/Models/PreflightData.h, строка 99 · prototype

```
bool FPFBatch::operator ==(const FPFBatch & other) const
```

Явное объявление · строки 99–99

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-967376"></a>

## FPFBatch::operator !=

Source/Developer/SubmitToolCore/Public/Models/PreflightData.h, строка 100 · prototype

```
bool FPFBatch::operator !=(const FPFBatch & other) const
```

Явное объявление · строки 100–100

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-967377"></a>

## FPreflightData::RecalculateCachedResults

Source/Developer/SubmitToolCore/Public/Models/PreflightData.h, строка 123 · function

```
void FPreflightData::RecalculateCachedResults()
```

AST · строки 123–172

```
125 Записывает в CachedResults значение FPreflightResultData()
127 Объявляет — TMap<EPreflightState, int32> StateCounts;
128 Объявляет — TMap<EPreflightOutcome, int32> OutcomeCounts;
129 Перебор — for (const FPFBatch& Batch : Batches)
131   Перебор — for (const FPFStep& Step : Batch.Steps)
133     Если (!Step.RetryByUser.IsEmpty())
136       Переходит к следующей итерации — continue;
139     Операция — StateCounts.FindOrAdd(ParsePreflightEnum<EPreflightState>(Step.State), 0)++
140     Операция — OutcomeCounts.FindOrAdd(ParsePreflightEnum<EPreflightOutcome>(Step.Outcome), 0)++
142     Если (!Step.Error.IsEmpty() && Step.Error != "None")
144       Вызывает CachedResults.Errors.Add(Step.Error)
150 Объявляет — const bool bHaveAllStepsFinished = (StateCounts.Contains(EPreflightState::Completed) || StateCounts.Contains(EPreflightState::Skipped)) && !StateCounts.Contains(EPreflightState::Running) && !StateCounts.Contains(EPreflightState::Ready);
153 Записывает в CachedResults.State значение bHaveAllStepsFinished ? EPreflightState::Completed : EPreflightState::Running
154 Записывает в CachedResults.Outcome значение EPreflightOutcome::Unspecified
156 Если (CachedResults.State == EPreflightState::Completed)
158   Объявляет — auto testOutcome = [this, &OutcomeCounts](EPreflightOutcome OutcomeToTest) { if (OutcomeCounts.Contains(OutcomeToTest) && OutcomeCounts[OutcomeToTest] > 0) { CachedResults.Outcome = OutcomeToTest; } };
167   Вызывает testOutcome(EPreflightOutcome::Success)
168   Вызывает testOutcome(EPreflightOutcome::Warnings)
169   Вызывает testOutcome(EPreflightOutcome::Failure)
170   Вызывает testOutcome(EPreflightOutcome::Unspecified)
```

<a id="sym-967378"></a>

## FPreflightData::RecalculateCachedResults::__anona180c6ba0102

Source/Developer/SubmitToolCore/Public/Models/PreflightData.h, строка 159 · function

```
FPreflightData::RecalculateCachedResults::__anona180c6ba0102(EPreflightOutcome OutcomeToTest)
```

Лямбда AST · строки 159–164

```
158 Захват лямбды — [this, &OutcomeCounts]
160 Если (OutcomeCounts.Contains(OutcomeToTest) && OutcomeCounts[OutcomeToTest] > 0)
162   Записывает в CachedResults.Outcome значение OutcomeToTest
```

<a id="sym-967379"></a>

## FPreflightData::operator ==

Source/Developer/SubmitToolCore/Public/Models/PreflightData.h, строка 175 · prototype

```
bool FPreflightData::operator ==(const FPreflightData & other) const
```

Явное объявление · строки 175–175

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-967380"></a>

## FPreflightData::operator !=

Source/Developer/SubmitToolCore/Public/Models/PreflightData.h, строка 176 · prototype

```
bool FPreflightData::operator !=(const FPreflightData & other) const
```

Явное объявление · строки 176–176

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-967381"></a>

## FPreflightList::Initialize

Source/Developer/SubmitToolCore/Public/Models/PreflightData.h, строка 187 · function

```
void FPreflightList::Initialize()
```

AST · строки 187–193

```
189 Перебор — for(FPreflightData& PFData : PreflightList)
191   Вызывает PFData.RecalculateCachedResults()
```

<a id="sym-967382"></a>

## FPreflightList::operator ==

Source/Developer/SubmitToolCore/Public/Models/PreflightData.h, строка 195 · prototype

```
bool FPreflightList::operator ==(const FPreflightList & other) const
```

Явное объявление · строки 195–195

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-967383"></a>

## FPreflightList::operator !=

Source/Developer/SubmitToolCore/Public/Models/PreflightData.h, строка 196 · prototype

```
bool FPreflightList::operator !=(const FPreflightList & other) const
```

Явное объявление · строки 196–196

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-967384"></a>

## FSCFile::FSCFile

Source/Developer/SubmitToolCore/Public/Models/SCFile.h, строка 22 · function

```
FSCFile::FSCFile(const FString & InFilename,const FString & InDepotPath,ESCFileState InState)
```

AST · строки 22–29

```
23 Инициализирует — : Filename(InFilename) , DepotPath(InDepotPath) , State(InState)
27 Вызывает FPaths::NormalizeFilename(Filename)
28 Вызывает FPaths::NormalizeFilename(DepotPath)
```

<a id="sym-967385"></a>

## FSCFile::~FSCFile

Source/Developer/SubmitToolCore/Public/Models/SCFile.h, строка 30 · function

```
FSCFile::~FSCFile()
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-967386"></a>

## FSCFile::GetFilename

Source/Developer/SubmitToolCore/Public/Models/SCFile.h, строка 32 · function

```
const FString & FSCFile::GetFilename() const
```

Границы Ctags · строки 32–32

```
32 Возвращает Filename
```

<a id="sym-967387"></a>

## FSCFile::GetDepotPath

Source/Developer/SubmitToolCore/Public/Models/SCFile.h, строка 33 · function

```
const FString & FSCFile::GetDepotPath() const
```

Границы Ctags · строки 33–33

```
33 Возвращает DepotPath
```

<a id="sym-967388"></a>

## FSCFile::GetState

Source/Developer/SubmitToolCore/Public/Models/SCFile.h, строка 34 · function

```
ESCFileState FSCFile::GetState() const
```

AST · строки 34–34

```
34 Возвращает State
```

<a id="sym-967389"></a>

## FSCFile::UpdateState

Source/Developer/SubmitToolCore/Public/Models/SCFile.h, строка 35 · function

```
void FSCFile::UpdateState(ESCFileState NewState)
```

Выполняет присваивание State из NewState. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 35–35

```
35 Записывает в State значение NewState
```

<a id="sym-967390"></a>

## FSCFile::UpdateFilename

Source/Developer/SubmitToolCore/Public/Models/SCFile.h, строка 36 · function

```
void FSCFile::UpdateFilename(const FString & NewFilename)
```

Выполняет присваивание Filename из NewFilename. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 36–36

```
36 Записывает в Filename значение NewFilename
```

<a id="sym-967391"></a>

## FSCFile::IsAdded

Source/Developer/SubmitToolCore/Public/Models/SCFile.h, строка 38 · function

```
bool FSCFile::IsAdded() const
```

Результат определяет оператор == для левого операнда State и правого операнда ESCFileState::Add.

AST · строки 38–38

```
38 Возвращает State == ESCFileState::Add
```

<a id="sym-967392"></a>

## FSCFile::IsCheckedOut

Source/Developer/SubmitToolCore/Public/Models/SCFile.h, строка 39 · function

```
bool FSCFile::IsCheckedOut() const
```

AST · строки 39–39

```
39 Возвращает State == ESCFileState::Edit || State == ESCFileState::Unknown
```

<a id="sym-967393"></a>

## FSCFile::IsIntegrate

Source/Developer/SubmitToolCore/Public/Models/SCFile.h, строка 40 · function

```
bool FSCFile::IsIntegrate() const
```

Результат определяет оператор == для левого операнда State и правого операнда ESCFileState::Integrate.

AST · строки 40–40

```
40 Возвращает State == ESCFileState::Integrate
```

<a id="sym-967394"></a>

## FSCFile::IsDeleted

Source/Developer/SubmitToolCore/Public/Models/SCFile.h, строка 41 · function

```
bool FSCFile::IsDeleted() const
```

Результат определяет оператор == для левого операнда State и правого операнда ESCFileState::Delete.

AST · строки 41–41

```
41 Возвращает State == ESCFileState::Delete
```

<a id="sym-967395"></a>

## FSubmitToolUserPrefs::~FSubmitToolUserPrefs

Source/Developer/SubmitToolCore/Public/Models/SubmitToolUserPrefs.h, строка 70 · prototype

```
FSubmitToolUserPrefs::~FSubmitToolUserPrefs()
```

[Разбор связанной реализации](symbols-0968.md#sym-967187)

<a id="sym-967396"></a>

## FSubmitToolUserPrefs::Get

Source/Developer/SubmitToolCore/Public/Models/SubmitToolUserPrefs.h, строка 72 · function

```
FSubmitToolUserPrefs * FSubmitToolUserPrefs::Get()
```

AST · строки 72–80

```
74 Если (Instance == nullptr)
76   Вызывает UE_LOGF(LogSubmitTool, Error, "SubmitToolUserPrefs is not valid")
79 Возвращает Instance
```

<a id="sym-967397"></a>

## FSubmitToolUserPrefs::Initialize

Source/Developer/SubmitToolCore/Public/Models/SubmitToolUserPrefs.h, строка 82 · prototype

```
TUniquePtr<FSubmitToolUserPrefs> FSubmitToolUserPrefs::Initialize(const FString & InFilePath)
```

[Разбор связанной реализации](symbols-0968.md#sym-967188)

<a id="sym-967398"></a>

## FTag::FTag

Source/Developer/SubmitToolCore/Public/Models/Tag.h, строка 21 · function

```
FTag::FTag(const FTagDefinition & def)
```

AST · строки 21–22

```
21 Инициализирует — : FTag(def, std::numeric_limits<size_t>::max())
22 Пустое тело функции.
```

<a id="sym-967399"></a>

## FTag::FTag

Source/Developer/SubmitToolCore/Public/Models/Tag.h, строка 24 · prototype

```
FTag::FTag(const FTagDefinition & def,size_t start)
```

[Разбор связанной реализации](symbols-0968.md#sym-967189)

<a id="sym-967400"></a>

## FTag::FTag

Source/Developer/SubmitToolCore/Public/Models/Tag.h, строка 26 · function

```
FTag::FTag(const FTag & InOther)
```

AST · строки 26–34

```
26 Инициализирует — : FTag(InOther.Definition, InOther.StartPos)
28 Записывает в TagValues значение InOther.TagValues
29 Записывает в TagKeyValue значение InOther.TagKeyValue
31 Записывает в ValidationState значение ETagState::Unchecked
32 Записывает в bIsDirty значение InOther.bIsDirty
33 Записывает в OnTagUpdated значение InOther.OnTagUpdated
```

<a id="sym-967401"></a>

## FTag::FTag

Source/Developer/SubmitToolCore/Public/Models/Tag.h, строка 36 · function

```
FTag::FTag(FTag && InOther)
```

AST · строки 36–44

```
36 Инициализирует — : FTag(InOther.Definition, InOther.StartPos)
38 Записывает в TagValues значение MoveTemp(InOther.TagValues)
39 Записывает в TagKeyValue значение MoveTemp(InOther.TagKeyValue)
41 Записывает в ValidationState значение ETagState::Unchecked
42 Записывает в bIsDirty значение MoveTemp(InOther.bIsDirty)
43 Записывает в OnTagUpdated значение MoveTemp(InOther.OnTagUpdated)
```

<a id="sym-967402"></a>

## FTag::operator =

Source/Developer/SubmitToolCore/Public/Models/Tag.h, строка 46 · prototype

```
FTag & FTag::operator =(const FTag & InOther)
```

Явное объявление · строки 46–46

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-967403"></a>

## FTag::operator =

Source/Developer/SubmitToolCore/Public/Models/Tag.h, строка 47 · prototype

```
FTag & FTag::operator =(FTag && InOther)
```

Явное объявление · строки 47–47

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-967404"></a>

## FTag::GetFullTag

Source/Developer/SubmitToolCore/Public/Models/Tag.h, строка 49 · prototype

```
FString FTag::GetFullTag() const
```

[Разбор связанной реализации](symbols-0968.md#sym-967190)

<a id="sym-967405"></a>

## FTag::ParseTag

Source/Developer/SubmitToolCore/Public/Models/Tag.h, строка 50 · prototype

```
bool FTag::ParseTag(const FString & source)
```

[Разбор связанной реализации](symbols-0968.md#sym-967191)

<a id="sym-967406"></a>

## FTag::SetValues

Source/Developer/SubmitToolCore/Public/Models/Tag.h, строка 52 · prototype

```
void FTag::SetValues(const FString & valuesText)
```

[Разбор связанной реализации](symbols-0968.md#sym-967192)

<a id="sym-967407"></a>

## FTag::GetValuesText

Source/Developer/SubmitToolCore/Public/Models/Tag.h, строка 53 · prototype

```
FString FTag::GetValuesText() const
```

[Разбор связанной реализации](symbols-0968.md#sym-967193)

<a id="sym-967408"></a>

## FTag::SetValues

Source/Developer/SubmitToolCore/Public/Models/Tag.h, строка 55 · prototype

```
void FTag::SetValues(const TArray<FString> & InValues)
```

[Разбор связанной реализации](symbols-0968.md#sym-967194)

<a id="sym-967409"></a>

## FTag::SetValues

Source/Developer/SubmitToolCore/Public/Models/Tag.h, строка 56 · prototype

```
void FTag::SetValues(TArray<FString> && InValues)
```

[Разбор связанной реализации](symbols-0968.md#sym-967195)

<a id="sym-967410"></a>

## FTag::GetValues

Source/Developer/SubmitToolCore/Public/Models/Tag.h, строка 57 · prototype

```
const TArray<FString> FTag::GetValues(bool bIncludeInactive=false) const
```

[Разбор связанной реализации](symbols-0968.md#sym-967196)

<a id="sym-967411"></a>

## FTag::GetCurrentValidationConfig

Source/Developer/SubmitToolCore/Public/Models/Tag.h, строка 59 · prototype

```
const FTagValidationConfig & FTag::GetCurrentValidationConfig(const TArray<FSCFileRef> & InDepotPaths) const
```

[Разбор связанной реализации](symbols-0968.md#sym-967197)

<a id="sym-967412"></a>

## FTag::GetTagState

Source/Developer/SubmitToolCore/Public/Models/Tag.h, строка 61 · function

```
const ETagState FTag::GetTagState() const
```

AST · строки 61–64

```
63 Возвращает ValidationState
```

<a id="sym-967413"></a>

## FTag::SetTagState

Source/Developer/SubmitToolCore/Public/Models/Tag.h, строка 66 · function

```
void FTag::SetTagState(ETagState InState) const
```

Выполняет присваивание ValidationState из InState. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 66–69

```
68 Записывает в ValidationState значение InState
```

<a id="sym-967414"></a>

## FTag::IsEnabled

Source/Developer/SubmitToolCore/Public/Models/Tag.h, строка 71 · function

```
bool FTag::IsEnabled() const
```

AST · строки 71–74

```
73 Возвращает StartPos != std::numeric_limits<size_t>::max()
```

<a id="sym-967415"></a>

## FTag::Reset

Source/Developer/SubmitToolCore/Public/Models/Tag.h, строка 83 · function

```
void FTag::Reset()
```

AST · строки 83–91

```
85 Записывает в ValidationState значение ETagState::Unchecked
86 Записывает в bIsDirty значение false
87 Записывает в StartPos значение std::numeric_limits<size_t>::max()
88 Записывает в LastSize значение std::numeric_limits<size_t>::max()
89 Вызывает TagValues.Empty()
90 Вызывает OnTagUpdated.Broadcast(*this)
```

<a id="sym-967416"></a>

## FTagValidationConfig::FTagValidationConfig

Source/Developer/SubmitToolCore/Public/Models/TagDefinition.h, строка 15 · prototype

```
FTagValidationConfig::FTagValidationConfig()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-967417"></a>

## FTagDefinition::FTagDefinition

Source/Developer/SubmitToolCore/Public/Models/TagDefinition.h, строка 44 · prototype

```
FTagDefinition::FTagDefinition()
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-967418"></a>

## FTagDefinition::GetTagId

Source/Developer/SubmitToolCore/Public/Models/TagDefinition.h, строка 46 · function

```
const FString & FTagDefinition::GetTagId() const
```

Границы Ctags · строки 46–46

```
46 Возвращает TagId
```

<a id="sym-967419"></a>

## FIncompatibleFilesGroup::GetMessage

Source/Developer/SubmitToolCore/Public/Parameters/SubmitToolParameters.h, строка 293 · function

```
const FString FIncompatibleFilesGroup::GetMessage() const
```

AST · строки 293–309

```
295 Объявляет — TArray<FString> SubstFileGroups;
296 Перебор — for(const FString& Group : FileGroups)
298   Вызывает SubstFileGroups.Add(FConfiguration::Substitute(Group))
301 Объявляет — FStringFormatNamedArguments Args = { { TEXT("Groups"), FString::Join(SubstFileGroups, TEXT("\n")) } };
308 Возвращает FString::Format(*MessageFormat, Args)
```

<a id="sym-967420"></a>

## FSubmitToolCoreUtils::GetLocalAppDataPath

Source/Developer/SubmitToolCore/Public/SubmitToolCoreUtils.h, строка 13 · prototype

```
FString FSubmitToolCoreUtils::GetLocalAppDataPath()
```

[Разбор связанной реализации](symbols-0968.md#sym-967198)

<a id="sym-967421"></a>

## FSubmitToolCoreUtils::CopyDiagnosticFilesToClipboard

Source/Developer/SubmitToolCore/Public/SubmitToolCoreUtils.h, строка 15 · prototype

```
void FSubmitToolCoreUtils::CopyDiagnosticFilesToClipboard(TConstArrayView<FString> Files)
```

[Разбор связанной реализации](symbols-0968.md#sym-967199)

<a id="sym-967422"></a>

## FSubmitToolCoreUtils::IsFileInHierarchy

Source/Developer/SubmitToolCore/Public/SubmitToolCoreUtils.h, строка 17 · prototype

```
bool FSubmitToolCoreUtils::IsFileInHierarchy(const FString & InWildcard,const FString & InPath)
```

[Разбор связанной реализации](symbols-0968.md#sym-967200)

<a id="sym-967423"></a>

## FSubmitToolCoreUtils::StringBuilderJoin

Source/Developer/SubmitToolCore/Public/SubmitToolCoreUtils.h, строка 20 · function

```
FString FSubmitToolCoreUtils::StringBuilderJoin(const RangeType & InRange,const FString && Delimiter)
```

AST · строки 20–25

```
22 Объявляет — TStringBuilder<BufferSize> Builder;
23 Вызывает Builder.Join(InRange, Delimiter)
24 Возвращает Builder.ToString()
```

<a id="sym-967424"></a>

## __anona58c4eea0102

Source/Developer/SubmitToolCore/Tests/CommandLine/CmdLineParameterTest.cpp, строка 18 · function

```
__anona58c4eea0102(const FString& InValue)
```

Лямбда AST · строки 18–20

```
17 Захват лямбды — []
19 Возвращает !InValue.IsEmpty()
```

<a id="sym-967425"></a>

## __anona58c4eea0202

Source/Developer/SubmitToolCore/Tests/CommandLine/CmdLineParameterTest.cpp, строка 36 · function

```
__anona58c4eea0202(FString& OutValue)
```

Лямбда AST · строки 36–38

```
35 Захват лямбды — [&ExpectedParseValue]
37 Записывает в OutValue значение ExpectedParseValue
```

<a id="sym-967426"></a>

## LOG_SCOPE_VERBOSITY_OVERRIDE

Source/Developer/SubmitToolCore/Tests/CommandLine/CmdLineParametersTest.cpp, строка 23 · prototype

```
LOG_SCOPE_VERBOSITY_OVERRIDE(LogSubmitTool,ELogVerbosity::NoLogging)
```

[Одноимённые определения макроса](macros.md#macro-1529)

<a id="sym-967427"></a>

## FCmdLineParameters::Get

Source/Developer/SubmitToolCore/Tests/CommandLine/CmdLineParametersTest.cpp, строка 26 · prototype

```
CHECK_FALSE (.ValidateParameters ()) FCmdLineParameters::Get()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 19](symbols-0968.md#sym-967169)

<a id="sym-967428"></a>

## LOG_SCOPE_VERBOSITY_OVERRIDE

Source/Developer/SubmitToolCore/Tests/CommandLine/CmdLineParametersTest.cpp, строка 31 · prototype

```
LOG_SCOPE_VERBOSITY_OVERRIDE(LogSubmitTool,ELogVerbosity::NoLogging)
```

[Одноимённые определения макроса](macros.md#macro-1529)

<a id="sym-967429"></a>

## FCmdLineParameters::Get

Source/Developer/SubmitToolCore/Tests/CommandLine/CmdLineParametersTest.cpp, строка 34 · prototype

```
CHECK_FALSE (.ValidateParameters ()) FCmdLineParameters::Get()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 19](symbols-0968.md#sym-967169)

<a id="sym-967430"></a>

## LOG_SCOPE_VERBOSITY_OVERRIDE

Source/Developer/SubmitToolCore/Tests/CommandLine/CmdLineParametersTest.cpp, строка 39 · prototype

```
LOG_SCOPE_VERBOSITY_OVERRIDE(LogSubmitTool,ELogVerbosity::NoLogging)
```

[Одноимённые определения макроса](macros.md#macro-1529)

<a id="sym-967431"></a>

## FCmdLineParameters::Get

Source/Developer/SubmitToolCore/Tests/CommandLine/CmdLineParametersTest.cpp, строка 42 · prototype

```
CHECK_FALSE (.ValidateParameters ()) FCmdLineParameters::Get()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 19](symbols-0968.md#sym-967169)

<a id="sym-967432"></a>

## LOG_SCOPE_VERBOSITY_OVERRIDE

Source/Developer/SubmitToolCore/Tests/CommandLine/CmdLineParametersTest.cpp, строка 47 · prototype

```
LOG_SCOPE_VERBOSITY_OVERRIDE(LogSubmitTool,ELogVerbosity::NoLogging)
```

[Одноимённые определения макроса](macros.md#macro-1529)

<a id="sym-967433"></a>

## FCmdLineParameters::Get

Source/Developer/SubmitToolCore/Tests/CommandLine/CmdLineParametersTest.cpp, строка 50 · prototype

```
CHECK_FALSE (.ValidateParameters ()) FCmdLineParameters::Get()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 19](symbols-0968.md#sym-967169)

<a id="sym-967434"></a>

## FCmdLineParameters::Get

Source/Developer/SubmitToolCore/Tests/CommandLine/CmdLineParametersTest.cpp, строка 56 · prototype

```
CHECK (.ValidateParameters ()) FCmdLineParameters::Get()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 19](symbols-0968.md#sym-967169)

<a id="sym-967435"></a>

## FCmdLineParameters::Get

Source/Developer/SubmitToolCore/Tests/CommandLine/CmdLineParametersTest.cpp, строка 62 · prototype

```
CHECK (.Contains (TEXT ("server"))) FCmdLineParameters::Get()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 19](symbols-0968.md#sym-967169)

<a id="sym-967436"></a>

## FCmdLineParameters::Get

Source/Developer/SubmitToolCore/Tests/CommandLine/CmdLineParametersTest.cpp, строка 63 · prototype

```
CHECK (.Contains (TEXT ("client"))) FCmdLineParameters::Get()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 19](symbols-0968.md#sym-967169)

<a id="sym-967437"></a>

## FCmdLineParameters::Get

Source/Developer/SubmitToolCore/Tests/CommandLine/CmdLineParametersTest.cpp, строка 64 · prototype

```
CHECK (.Contains (TEXT ("user"))) FCmdLineParameters::Get()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 19](symbols-0968.md#sym-967169)

<a id="sym-967438"></a>

## FCmdLineParameters::Get

Source/Developer/SubmitToolCore/Tests/CommandLine/CmdLineParametersTest.cpp, строка 65 · prototype

```
CHECK (.Contains (TEXT ("cl"))) FCmdLineParameters::Get()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 19](symbols-0968.md#sym-967169)

<a id="sym-967439"></a>

## FCmdLineParameters::Get

Source/Developer/SubmitToolCore/Tests/CommandLine/CmdLineParametersTest.cpp, строка 66 · prototype

```
CHECK_FALSE (.Contains (TEXT ("1234567"))) FCmdLineParameters::Get()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 19](symbols-0968.md#sym-967169)

<a id="sym-967440"></a>

## FCmdLineParameters::Get

Source/Developer/SubmitToolCore/Tests/CommandLine/CmdLineParametersTest.cpp, строка 75 · prototype

```
FCmdLineParameters::Get()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 19](symbols-0968.md#sym-967169)

<a id="sym-967441"></a>

## FCmdLineParameters::Get

Source/Developer/SubmitToolCore/Tests/CommandLine/CmdLineParametersTest.cpp, строка 78 · prototype

```
FCmdLineParameters::Get()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 19](symbols-0968.md#sym-967169)

<a id="sym-967442"></a>

## FCmdLineParameters::Get

Source/Developer/SubmitToolCore/Tests/CommandLine/CmdLineParametersTest.cpp, строка 81 · prototype

```
FCmdLineParameters::Get()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 19](symbols-0968.md#sym-967169)

<a id="sym-967443"></a>

## FCmdLineParameters::Get

Source/Developer/SubmitToolCore/Tests/CommandLine/CmdLineParametersTest.cpp, строка 84 · prototype

```
FCmdLineParameters::Get()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 19](symbols-0968.md#sym-967169)

<a id="sym-967444"></a>

## FTargetDeviceProxy::FTargetDeviceProxy

Source/Developer/TargetDeviceServices/Private/Proxies/TargetDeviceProxy.cpp, строка 15 · function

```
FTargetDeviceProxy::FTargetDeviceProxy(const FString & InName)
```

AST · строки 15–27

```
16 Инициализирует — : Connected(false) , Authorized(false) , Name(InName) , SupportsMultiLaunch(false) , SupportsPowerOff(false) , SupportsPowerOn(false) , SupportsReboot(false) , Aggregated(false)
26 Вызывает InitializeMessaging()
```

<a id="sym-967445"></a>

## FTargetDeviceProxy::FTargetDeviceProxy

Source/Developer/TargetDeviceServices/Private/Proxies/TargetDeviceProxy.cpp, строка 30 · function

```
FTargetDeviceProxy::FTargetDeviceProxy(const FString & InName,const FTargetDeviceServicePong & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context,bool InIsAggregated)
```

AST · строки 30–42

```
31 Инициализирует — : Connected(false) , Authorized(false) , Name(InName) , SupportsMultiLaunch(false) , SupportsPowerOff(false) , SupportsPowerOn(false) , SupportsReboot(false) , Aggregated(InIsAggregated)
40 Вызывает UpdateFromMessage(Message, Context)
41 Вызывает InitializeMessaging()
```

<a id="sym-967446"></a>

## FTargetDeviceProxy::UpdateFromMessage

Source/Developer/TargetDeviceServices/Private/Proxies/TargetDeviceProxy.cpp, строка 48 · function

```
void FTargetDeviceProxy::UpdateFromMessage(const FTargetDeviceServicePong & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

AST · строки 48–100

```
50 Если (Name != (!Aggregated? Message.Name: Message.AllDevicesName))
52   Завершает вызов без значения
55 Записывает в MessageAddress значение Context->GetSender()
57 Записывает в Connected значение Message.Connected
58 Записывает в Authorized значение Message.Authorized
59 Записывает в HostName значение Message.HostName
60 Записывает в HostUser значение Message.HostUser
61 Записывает в Make значение Message.Make
62 Записывает в Model значение Message.Model
63 Записывает в Type значение Message.Type
64 Записывает в Name значение Aggregated? Message.AllDevicesName: Message.Name
65 Записывает в DeviceUser значение Message.DeviceUser
66 Записывает в DeviceUserPassword значение Message.DeviceUserPassword
67 Записывает в OSVersion значение Message.OSVersion
68 Записывает в Architecture значение Message.Architecture
69 Записывает в ConnectionType значение Message.ConnectionType
70 Записывает в Shared значение Message.Shared
71 Записывает в SupportsMultiLaunch значение Message.SupportsMultiLaunch
72 Записывает в SupportsPowerOff значение Message.SupportsPowerOff
73 Записывает в SupportsPowerOn значение Message.SupportsPowerOn
74 Записывает в SupportsReboot значение Message.SupportsReboot
75 Записывает в SupportsVariants значение Message.SupportsVariants
76 Записывает в DefaultVariant значение Message.DefaultVariant
79 Цикл — for (int Index = 0; Index < Message.Variants.Num(); Index++)
81   Объявляет — const FTargetDeviceVariant& MsgVariant = Message.Variants[Index];
84   Объявляет — FTargetDeviceProxyVariant & Variant = TargetDeviceVariants.FindOrAdd(MsgVariant.VariantName);
85   Вызывает Variant.DeviceIDs.Add(MsgVariant.DeviceID)
86   Записывает в Variant.VariantName значение MsgVariant.VariantName
87   Записывает в Variant.TargetPlatformName значение MsgVariant.TargetPlatformName
88   Записывает в Variant.TargetPlatformId значение MsgVariant.TargetPlatformId
89   Записывает в Variant.VanillaPlatformId значение MsgVariant.VanillaPlatformId
90   Записывает в Variant.PlatformDisplayName значение FText::FromString(MsgVariant.PlatformDisplayName)
92   Если (Aggregated && MsgVariant.TargetPlatformId.IsEqual(Message.AllDevicesDefaultVariant))
95     Записывает в DefaultVariant значение Message.AllDevicesDefaultVariant
99 Вызывает PingTimeout.Reset()
```

<a id="sym-967447"></a>

## FTargetDeviceProxy::GetNumVariants

Source/Developer/TargetDeviceServices/Private/Proxies/TargetDeviceProxy.cpp, строка 106 · function

```
int32 FTargetDeviceProxy::GetNumVariants() const
```

Возвращает результат TargetDeviceVariants.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–109

```
108 Возвращает TargetDeviceVariants.Num()
```

<a id="sym-967448"></a>

## FTargetDeviceProxy::GetVariants

Source/Developer/TargetDeviceServices/Private/Proxies/TargetDeviceProxy.cpp, строка 112 · function

```
int32 FTargetDeviceProxy::GetVariants(TArray<FName> & OutVariants) const
```

Возвращает результат TargetDeviceVariants.GetKeys с аргументами OutVariants. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 112–115

```
114 Возвращает TargetDeviceVariants.GetKeys(OutVariants)
```

<a id="sym-967449"></a>

## FTargetDeviceProxy::GetTargetDeviceVariant

Source/Developer/TargetDeviceServices/Private/Proxies/TargetDeviceProxy.cpp, строка 118 · function

```
FName FTargetDeviceProxy::GetTargetDeviceVariant(const FString & InDeviceId) const
```

AST · строки 118–137

```
120 Цикл — for (TMap<FName, FTargetDeviceProxyVariant>::TConstIterator ItVariant(TargetDeviceVariants); ItVariant; ++ItVariant)
122   Объявляет — const FTargetDeviceProxyVariant& Variant = ItVariant.Value();
125   Если (TSet<FString>::TConstIterator ItDeviceID(Variant.DeviceIDs); ItDeviceID)
129     Если (*ItDeviceID == InDeviceId)
131       Возвращает ItVariant.Key()
136 Возвращает NAME_None
```

<a id="sym-967450"></a>

## FTargetDeviceProxy::GetTargetDeviceIds

Source/Developer/TargetDeviceServices/Private/Proxies/TargetDeviceProxy.cpp, строка 141 · function

```
const TSet<FString> & FTargetDeviceProxy::GetTargetDeviceIds(FName InVariant) const
```

Границы Ctags · строки 141–149

```
143 Если (InVariant == NAME_None)
145   Возвращает TargetDeviceVariants[DefaultVariant].DeviceIDs
148 Возвращает TargetDeviceVariants[InVariant].DeviceIDs
```

<a id="sym-967451"></a>

## FTargetDeviceProxy::GetTargetDeviceId

Source/Developer/TargetDeviceServices/Private/Proxies/TargetDeviceProxy.cpp, строка 152 · function

```
const FString FTargetDeviceProxy::GetTargetDeviceId(FName InVariant) const
```

AST · строки 152–163

```
154 Объявляет — FString Variant;
156 Если (TSet<FString>::TConstIterator ItVariant(TargetDeviceVariants[(InVariant == NAME_None) ? DefaultVariant : InVariant].DeviceIDs); ItVariant)
160   Записывает в Variant значение *ItVariant
162 Возвращает Variant
```

<a id="sym-967452"></a>

## FTargetDeviceProxy::GetTargetPlatformName

Source/Developer/TargetDeviceServices/Private/Proxies/TargetDeviceProxy.cpp, строка 165 · function

```
FString FTargetDeviceProxy::GetTargetPlatformName(FName InVariant) const
```

AST · строки 165–173

```
167 Если (InVariant == NAME_None)
169   Возвращает TargetDeviceVariants[DefaultVariant].TargetPlatformName
172 Возвращает TargetDeviceVariants[InVariant].TargetPlatformName
```

<a id="sym-967453"></a>

## FTargetDeviceProxy::GetTargetPlatformId

Source/Developer/TargetDeviceServices/Private/Proxies/TargetDeviceProxy.cpp, строка 176 · function

```
FName FTargetDeviceProxy::GetTargetPlatformId(FName InVariant) const
```

AST · строки 176–184

```
178 Если (InVariant == NAME_None)
180   Возвращает TargetDeviceVariants[DefaultVariant].TargetPlatformId
183 Возвращает TargetDeviceVariants[InVariant].TargetPlatformId
```

<a id="sym-967454"></a>

## FTargetDeviceProxy::GetVanillaPlatformId

Source/Developer/TargetDeviceServices/Private/Proxies/TargetDeviceProxy.cpp, строка 187 · function

```
FName FTargetDeviceProxy::GetVanillaPlatformId(FName InVariant) const
```

AST · строки 187–195

```
189 Если (InVariant == NAME_None)
191   Возвращает TargetDeviceVariants[DefaultVariant].VanillaPlatformId
194 Возвращает TargetDeviceVariants[InVariant].VanillaPlatformId
```

<a id="sym-967455"></a>

## FTargetDeviceProxy::GetPlatformDisplayName

Source/Developer/TargetDeviceServices/Private/Proxies/TargetDeviceProxy.cpp, строка 198 · function

```
FText FTargetDeviceProxy::GetPlatformDisplayName(FName InVariant) const
```

AST · строки 198–206

```
200 Если (InVariant == NAME_None)
202   Возвращает TargetDeviceVariants[DefaultVariant].PlatformDisplayName
205 Возвращает TargetDeviceVariants[InVariant].PlatformDisplayName
```

<a id="sym-967456"></a>

## FTargetDeviceProxy::HasDeviceId

Source/Developer/TargetDeviceServices/Private/Proxies/TargetDeviceProxy.cpp, строка 209 · function

```
bool FTargetDeviceProxy::HasDeviceId(const FString & InDeviceId) const
```

AST · строки 209–232

```
212 Если (Aggregated)
214   Возвращает false
217 Цикл — for (TMap<FName, FTargetDeviceProxyVariant>::TConstIterator ItVariant(TargetDeviceVariants); ItVariant; ++ItVariant)
219   Объявляет — const FTargetDeviceProxyVariant& Variant = ItVariant.Value();
221   Если (TSet<FString>::TConstIterator ItDeviceID(Variant.DeviceIDs); ItDeviceID)
225     Если (*ItDeviceID == InDeviceId)
227       Возвращает true
231 Возвращает false
```

<a id="sym-967457"></a>

## FTargetDeviceProxy::HasTargetPlatform

Source/Developer/TargetDeviceServices/Private/Proxies/TargetDeviceProxy.cpp, строка 235 · function

```
bool FTargetDeviceProxy::HasTargetPlatform(FName InTargetPlatformId) const
```

AST · строки 235–248

```
237 Цикл — for (TMap<FName, FTargetDeviceProxyVariant>::TConstIterator ItVariant(TargetDeviceVariants); ItVariant; ++ItVariant)
239   Объявляет — const FTargetDeviceProxyVariant& Variant = ItVariant.Value();
241   Если (Variant.TargetPlatformId == InTargetPlatformId)
243     Возвращает true
247 Возвращает false
```

<a id="sym-967458"></a>

## FTargetDeviceProxy::HasVariant

Source/Developer/TargetDeviceServices/Private/Proxies/TargetDeviceProxy.cpp, строка 251 · function

```
bool FTargetDeviceProxy::HasVariant(FName InVariant) const
```

AST · строки 251–259

```
253 Если (InVariant == NAME_None)
255   Возвращает TargetDeviceVariants.Contains(DefaultVariant)
258 Возвращает TargetDeviceVariants.Contains(InVariant)
```

<a id="sym-967459"></a>

## FTargetDeviceProxy::TerminateLaunchedProcess

Source/Developer/TargetDeviceServices/Private/Proxies/TargetDeviceProxy.cpp, строка 263 · function

```
bool FTargetDeviceProxy::TerminateLaunchedProcess(FName InVariant,const FString & ProcessIdentifier)
```

AST · строки 263–268

```
265 Вызывает MessageEndpoint->Send(FMessageEndpoint::MakeMessage<FTargetDeviceServiceTerminateLaunchedProcess>(InVariant, ProcessIdentifier), MessageAddress)
267 Возвращает true
```

<a id="sym-967460"></a>

## FTargetDeviceProxy::PowerOff

Source/Developer/TargetDeviceServices/Private/Proxies/TargetDeviceProxy.cpp, строка 271 · function

```
void FTargetDeviceProxy::PowerOff(bool Force)
```

AST · строки 271–274

```
273 Вызывает MessageEndpoint->Send(FMessageEndpoint::MakeMessage<FTargetDeviceServicePowerOff>(FPlatformProcess::UserName(false), Force), MessageAddress)
```

<a id="sym-967461"></a>

## FTargetDeviceProxy::PowerOn

Source/Developer/TargetDeviceServices/Private/Proxies/TargetDeviceProxy.cpp, строка 277 · function

```
void FTargetDeviceProxy::PowerOn()
```

AST · строки 277–280

```
279 Вызывает MessageEndpoint->Send(FMessageEndpoint::MakeMessage<FTargetDeviceServicePowerOn>(FPlatformProcess::UserName(false)), MessageAddress)
```

<a id="sym-967462"></a>

## FTargetDeviceProxy::Reboot

Source/Developer/TargetDeviceServices/Private/Proxies/TargetDeviceProxy.cpp, строка 283 · function

```
void FTargetDeviceProxy::Reboot()
```

AST · строки 283–286

```
285 Вызывает MessageEndpoint->Send(FMessageEndpoint::MakeMessage<FTargetDeviceServiceReboot>(FPlatformProcess::UserName(false)), MessageAddress)
```

<a id="sym-967463"></a>

## FTargetDeviceProxy::InitializeMessaging

Source/Developer/TargetDeviceServices/Private/Proxies/TargetDeviceProxy.cpp, строка 293 · function

```
void FTargetDeviceProxy::InitializeMessaging()
```

AST · строки 293–296

```
295 Записывает в MessageEndpoint значение FMessageEndpoint::Builder(FName(*FString::Printf(TEXT("FTargetDeviceProxy (%s)"), *Name))).Build()
```

<a id="sym-967464"></a>

## FTargetDeviceProxy::FTargetDeviceProxy

Source/Developer/TargetDeviceServices/Private/Proxies/TargetDeviceProxy.h, строка 32 · function

```
FTargetDeviceProxy::FTargetDeviceProxy()
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-967465"></a>

## FTargetDeviceProxy::FTargetDeviceProxy

Source/Developer/TargetDeviceServices/Private/Proxies/TargetDeviceProxy.h, строка 39 · prototype

```
FTargetDeviceProxy::FTargetDeviceProxy(const FString & InId)
```

[Разбор связанной реализации](symbols-0968.md#sym-967444)

Комментарий исходника

```
Creates and initializes a new instance.

@param InId The identifier of the target device to create this proxy for.
```

<a id="sym-967466"></a>

## FTargetDeviceProxy::FTargetDeviceProxy

Source/Developer/TargetDeviceServices/Private/Proxies/TargetDeviceProxy.h, строка 49 · prototype

```
FTargetDeviceProxy::FTargetDeviceProxy(const FString & InName,const FTargetDeviceServicePong & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context,bool InIsAggregated)
```

[Разбор связанной реализации](symbols-0968.md#sym-967445)

Комментарий исходника

```
Creates and initializes a new instance.

@param InId The identifier of the target device to create this proxy for.
@param Message The message to initialize from.
@param Context The message context.
@param InIsAggregated Indicates if the proxy is of type "All Devices".
```

<a id="sym-967467"></a>

## FTargetDeviceProxy::AddTimeout

Source/Developer/TargetDeviceServices/Private/Proxies/TargetDeviceProxy.h, строка 56 · function

```
void FTargetDeviceProxy::AddTimeout(const FDateTime & NewTimeout)
```

AST · строки 56–62

```
58 Если (!PingTimeout || NewTimeout < PingTimeout.GetValue())
60   Записывает в PingTimeout значение NewTimeout
```

<a id="sym-967468"></a>

## FTargetDeviceProxy::HasTimedOut

Source/Developer/TargetDeviceServices/Private/Proxies/TargetDeviceProxy.h, строка 67 · function

```
bool FTargetDeviceProxy::HasTimedOut(const FDateTime & Now) const
```

AST · строки 67–70

```
69 Возвращает PingTimeout && Now > PingTimeout.GetValue()
```

<a id="sym-967469"></a>

## FTargetDeviceProxy::UpdateFromMessage

Source/Developer/TargetDeviceServices/Private/Proxies/TargetDeviceProxy.h, строка 78 · prototype

```
void FTargetDeviceProxy::UpdateFromMessage(const FTargetDeviceServicePong & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

[Разбор связанной реализации](symbols-0968.md#sym-967446)

Комментарий исходника

```
Updates the proxy's information from the given device service response and clear timeout expectations

@param Message The message containing the response.
@param Context The message context.
```

<a id="sym-967470"></a>

## FTargetDeviceProxy::CanMultiLaunch

Source/Developer/TargetDeviceServices/Private/Proxies/TargetDeviceProxy.h, строка 84 · function

```
const bool FTargetDeviceProxy::CanMultiLaunch() const
```

AST · строки 84–87

```
86 Возвращает SupportsMultiLaunch
```

<a id="sym-967471"></a>

## FTargetDeviceProxy::CanPowerOff

Source/Developer/TargetDeviceServices/Private/Proxies/TargetDeviceProxy.h, строка 89 · function

```
bool FTargetDeviceProxy::CanPowerOff() const
```

AST · строки 89–92

```
91 Возвращает SupportsPowerOff
```

<a id="sym-967472"></a>

## FTargetDeviceProxy::CanPowerOn

Source/Developer/TargetDeviceServices/Private/Proxies/TargetDeviceProxy.h, строка 94 · function

```
bool FTargetDeviceProxy::CanPowerOn() const
```

AST · строки 94–97

```
96 Возвращает SupportsPowerOn
```

<a id="sym-967473"></a>

## FTargetDeviceProxy::CanReboot

Source/Developer/TargetDeviceServices/Private/Proxies/TargetDeviceProxy.h, строка 99 · function

```
bool FTargetDeviceProxy::CanReboot() const
```

AST · строки 99–102

```
101 Возвращает SupportsReboot
```

<a id="sym-967474"></a>

## FTargetDeviceProxy::CanSupportVariants

Source/Developer/TargetDeviceServices/Private/Proxies/TargetDeviceProxy.h, строка 104 · function

```
bool FTargetDeviceProxy::CanSupportVariants() const
```

AST · строки 104–107

```
106 Возвращает SupportsVariants
```

<a id="sym-967475"></a>

## FTargetDeviceProxy::GetNumVariants

Source/Developer/TargetDeviceServices/Private/Proxies/TargetDeviceProxy.h, строка 109 · prototype

```
int32 FTargetDeviceProxy::GetNumVariants() const
```

[Разбор связанной реализации](symbols-0968.md#sym-967447)

<a id="sym-967476"></a>

## FTargetDeviceProxy::GetVariants

Source/Developer/TargetDeviceServices/Private/Proxies/TargetDeviceProxy.h, строка 110 · prototype

```
int32 FTargetDeviceProxy::GetVariants(TArray<FName> & OutVariants) const
```

[Разбор связанной реализации](symbols-0968.md#sym-967448)

<a id="sym-967477"></a>

## FTargetDeviceProxy::GetTargetDeviceVariant

Source/Developer/TargetDeviceServices/Private/Proxies/TargetDeviceProxy.h, строка 111 · prototype

```
FName FTargetDeviceProxy::GetTargetDeviceVariant(const FString & InDeviceId) const
```

[Разбор связанной реализации](symbols-0968.md#sym-967449)

<a id="sym-967478"></a>

## FTargetDeviceProxy::GetTargetDeviceId

Source/Developer/TargetDeviceServices/Private/Proxies/TargetDeviceProxy.h, строка 112 · prototype

```
const FString FTargetDeviceProxy::GetTargetDeviceId(FName InVariant) const
```

[Разбор связанной реализации](symbols-0968.md#sym-967451)

<a id="sym-967479"></a>

## FTargetDeviceProxy::GetTargetDeviceIds

Source/Developer/TargetDeviceServices/Private/Proxies/TargetDeviceProxy.h, строка 113 · prototype

```
const TSet<FString> & FTargetDeviceProxy::GetTargetDeviceIds(FName InVariant) const
```

[Разбор связанной реализации](symbols-0968.md#sym-967450)

<a id="sym-967480"></a>

## FTargetDeviceProxy::GetTargetPlatformName

Source/Developer/TargetDeviceServices/Private/Proxies/TargetDeviceProxy.h, строка 114 · prototype

```
FString FTargetDeviceProxy::GetTargetPlatformName(FName InVariant) const
```

[Разбор связанной реализации](symbols-0968.md#sym-967452)

<a id="sym-967481"></a>

## FTargetDeviceProxy::GetTargetPlatformId

Source/Developer/TargetDeviceServices/Private/Proxies/TargetDeviceProxy.h, строка 115 · prototype

```
FName FTargetDeviceProxy::GetTargetPlatformId(FName InVariant) const
```

[Разбор связанной реализации](symbols-0968.md#sym-967453)

<a id="sym-967482"></a>

## FTargetDeviceProxy::GetVanillaPlatformId

Source/Developer/TargetDeviceServices/Private/Proxies/TargetDeviceProxy.h, строка 116 · prototype

```
FName FTargetDeviceProxy::GetVanillaPlatformId(FName InVariant) const
```

[Разбор связанной реализации](symbols-0968.md#sym-967454)

<a id="sym-967483"></a>

## FTargetDeviceProxy::GetPlatformDisplayName

Source/Developer/TargetDeviceServices/Private/Proxies/TargetDeviceProxy.h, строка 117 · prototype

```
FText FTargetDeviceProxy::GetPlatformDisplayName(FName InVariant) const
```

[Разбор связанной реализации](symbols-0968.md#sym-967455)

<a id="sym-967484"></a>

## FTargetDeviceProxy::GetHostName

Source/Developer/TargetDeviceServices/Private/Proxies/TargetDeviceProxy.h, строка 119 · function

```
const FString & FTargetDeviceProxy::GetHostName() const
```

Границы Ctags · строки 119–122

```
121 Возвращает HostName
```

<a id="sym-967485"></a>

## FTargetDeviceProxy::GetHostUser

Source/Developer/TargetDeviceServices/Private/Proxies/TargetDeviceProxy.h, строка 124 · function

```
const FString & FTargetDeviceProxy::GetHostUser() const
```

Границы Ctags · строки 124–127

```
126 Возвращает HostUser
```

<a id="sym-967486"></a>

## FTargetDeviceProxy::GetMake

Source/Developer/TargetDeviceServices/Private/Proxies/TargetDeviceProxy.h, строка 129 · function

```
const FString & FTargetDeviceProxy::GetMake() const
```

Границы Ctags · строки 129–132

```
131 Возвращает Make
```

<a id="sym-967487"></a>

## FTargetDeviceProxy::GetModel

Source/Developer/TargetDeviceServices/Private/Proxies/TargetDeviceProxy.h, строка 134 · function

```
const FString & FTargetDeviceProxy::GetModel() const
```

Границы Ctags · строки 134–137

```
136 Возвращает Model
```

<a id="sym-967488"></a>

## FTargetDeviceProxy::GetName

Source/Developer/TargetDeviceServices/Private/Proxies/TargetDeviceProxy.h, строка 139 · function

```
const FString & FTargetDeviceProxy::GetName() const
```

Границы Ctags · строки 139–142

```
141 Возвращает Name
```

<a id="sym-967489"></a>

## FTargetDeviceProxy::GetDeviceUser

Source/Developer/TargetDeviceServices/Private/Proxies/TargetDeviceProxy.h, строка 144 · function

```
const FString & FTargetDeviceProxy::GetDeviceUser() const
```

Границы Ctags · строки 144–147

```
146 Возвращает DeviceUser
```

<a id="sym-967490"></a>

## FTargetDeviceProxy::GetDeviceUserPassword

Source/Developer/TargetDeviceServices/Private/Proxies/TargetDeviceProxy.h, строка 149 · function

```
const FString & FTargetDeviceProxy::GetDeviceUserPassword() const
```

Границы Ctags · строки 149–152

```
151 Возвращает DeviceUserPassword
```

<a id="sym-967491"></a>

## FTargetDeviceProxy::GetType

Source/Developer/TargetDeviceServices/Private/Proxies/TargetDeviceProxy.h, строка 154 · function

```
const FString & FTargetDeviceProxy::GetType() const
```

Границы Ctags · строки 154–157

```
156 Возвращает Type
```

<a id="sym-967492"></a>

## FTargetDeviceProxy::GetOSVersion

Source/Developer/TargetDeviceServices/Private/Proxies/TargetDeviceProxy.h, строка 159 · function

```
const FString & FTargetDeviceProxy::GetOSVersion() const
```

Границы Ctags · строки 159–162

```
161 Возвращает OSVersion
```

<a id="sym-967493"></a>

## FTargetDeviceProxy::GetArchitecture

Source/Developer/TargetDeviceServices/Private/Proxies/TargetDeviceProxy.h, строка 164 · function

```
FStringView FTargetDeviceProxy::GetArchitecture() const
```

AST · строки 164–167

```
166 Возвращает Architecture
```

<a id="sym-967494"></a>

## FTargetDeviceProxy::GetConnectionType

Source/Developer/TargetDeviceServices/Private/Proxies/TargetDeviceProxy.h, строка 169 · function

```
const FString & FTargetDeviceProxy::GetConnectionType() const
```

Границы Ctags · строки 169–172

```
171 Возвращает ConnectionType
```

<a id="sym-967495"></a>

## FTargetDeviceProxy::HasDeviceId

Source/Developer/TargetDeviceServices/Private/Proxies/TargetDeviceProxy.h, строка 174 · prototype

```
bool FTargetDeviceProxy::HasDeviceId(const FString & InDeviceId) const
```

[Разбор связанной реализации](symbols-0968.md#sym-967456)

<a id="sym-967496"></a>

## FTargetDeviceProxy::HasVariant

Source/Developer/TargetDeviceServices/Private/Proxies/TargetDeviceProxy.h, строка 175 · prototype

```
bool FTargetDeviceProxy::HasVariant(FName InVariant) const
```

[Разбор связанной реализации](symbols-0968.md#sym-967458)

<a id="sym-967497"></a>

## FTargetDeviceProxy::HasTargetPlatform

Source/Developer/TargetDeviceServices/Private/Proxies/TargetDeviceProxy.h, строка 176 · prototype

```
bool FTargetDeviceProxy::HasTargetPlatform(FName InTargetPlatformId) const
```

[Разбор связанной реализации](symbols-0968.md#sym-967457)

<a id="sym-967498"></a>

## FTargetDeviceProxy::IsConnected

Source/Developer/TargetDeviceServices/Private/Proxies/TargetDeviceProxy.h, строка 178 · function

```
bool FTargetDeviceProxy::IsConnected() const
```

AST · строки 178–181

```
180 Возвращает Connected
```

<a id="sym-967499"></a>

## FTargetDeviceProxy::IsAuthorized

Source/Developer/TargetDeviceServices/Private/Proxies/TargetDeviceProxy.h, строка 183 · function

```
bool FTargetDeviceProxy::IsAuthorized() const
```

AST · строки 183–186

```
185 Возвращает Authorized
```

<a id="sym-967500"></a>

## FTargetDeviceProxy::IsShared

Source/Developer/TargetDeviceServices/Private/Proxies/TargetDeviceProxy.h, строка 188 · function

```
bool FTargetDeviceProxy::IsShared() const
```

AST · строки 188–191

```
190 Возвращает Shared
```

<a id="sym-967501"></a>

## FTargetDeviceProxy::IsSimulated

Source/Developer/TargetDeviceServices/Private/Proxies/TargetDeviceProxy.h, строка 193 · function

```
bool FTargetDeviceProxy::IsSimulated() const
```

AST · строки 193–196

```
195 Возвращает (ConnectionType == TEXT("Simulator"))
```

<a id="sym-967502"></a>

## FTargetDeviceProxy::TerminateLaunchedProcess

Source/Developer/TargetDeviceServices/Private/Proxies/TargetDeviceProxy.h, строка 198 · prototype

```
bool FTargetDeviceProxy::TerminateLaunchedProcess(FName InVariant,const FString & ProcessIdentifier)
```

[Разбор связанной реализации](symbols-0968.md#sym-967459)

<a id="sym-967503"></a>

## FTargetDeviceProxy::PowerOff

Source/Developer/TargetDeviceServices/Private/Proxies/TargetDeviceProxy.h, строка 200 · prototype

```
void FTargetDeviceProxy::PowerOff(bool Force)
```

[Разбор связанной реализации](symbols-0968.md#sym-967460)

<a id="sym-967504"></a>

## FTargetDeviceProxy::PowerOn

Source/Developer/TargetDeviceServices/Private/Proxies/TargetDeviceProxy.h, строка 201 · prototype

```
void FTargetDeviceProxy::PowerOn()
```

[Разбор связанной реализации](symbols-0968.md#sym-967461)

<a id="sym-967505"></a>

## FTargetDeviceProxy::Reboot

Source/Developer/TargetDeviceServices/Private/Proxies/TargetDeviceProxy.h, строка 202 · prototype

```
void FTargetDeviceProxy::Reboot()
```

[Разбор связанной реализации](symbols-0968.md#sym-967462)

<a id="sym-967506"></a>

## FTargetDeviceProxy::IsAggregated

Source/Developer/TargetDeviceServices/Private/Proxies/TargetDeviceProxy.h, строка 205 · function

```
bool FTargetDeviceProxy::IsAggregated() const
```

AST · строки 205–208

```
207 Возвращает Aggregated
```

<a id="sym-967507"></a>

## FTargetDeviceProxy::InitializeMessaging

Source/Developer/TargetDeviceServices/Private/Proxies/TargetDeviceProxy.h, строка 213 · prototype

```
void FTargetDeviceProxy::InitializeMessaging()
```

[Разбор связанной реализации](symbols-0968.md#sym-967463)

Комментарий исходника

```
Initializes the message endpoint.
```

<a id="sym-967508"></a>

## LLM_DEFINE_TAG

Source/Developer/TargetDeviceServices/Private/Proxies/TargetDeviceProxyManager.cpp, строка 16 · prototype

```
LLM_DEFINE_TAG(TargetDeviceProxyManager)
```

[Одноимённые определения макроса](macros.md#macro-1525)

<a id="sym-967509"></a>

## FTargetDeviceProxyManager::FTargetDeviceProxyManager

Source/Developer/TargetDeviceServices/Private/Proxies/TargetDeviceProxyManager.cpp, строка 21 · function

```
FTargetDeviceProxyManager::FTargetDeviceProxyManager()
```

AST · строки 21–33

```
23 Записывает в MessageEndpoint значение FMessageEndpoint::Builder("FTargetDeviceProxyManager") .Handling<FTargetDeviceServicePong>(this, &FTargetDeviceProxyManager::HandlePongMessage)
26 Если (MessageEndpoint.IsValid())
28   Записывает в TickDelegate значение FTickerDelegate::CreateRaw(this, &FTargetDeviceProxyManager::HandleTicker)
29   Записывает в TickDelegateHandle значение FTSTicker::GetCoreTicker().AddTicker(TickDelegate, TARGET_DEVICE_SERVICES_PING_INTERVAL)
31   Вызывает SendPing()
```

<a id="sym-967510"></a>

## FTargetDeviceProxyManager::~FTargetDeviceProxyManager

Source/Developer/TargetDeviceServices/Private/Proxies/TargetDeviceProxyManager.cpp, строка 36 · function

```
FTargetDeviceProxyManager::~FTargetDeviceProxyManager()
```

AST · строки 36–40

```
38 Вызывает FTSTicker::RemoveTicker(TickDelegateHandle)
39 Вызывает FMessageEndpoint::SafeRelease(MessageEndpoint)
```

<a id="sym-967511"></a>

## FTargetDeviceProxyManager::FindProxy

Source/Developer/TargetDeviceServices/Private/Proxies/TargetDeviceProxyManager.cpp, строка 46 · function

```
TSharedPtr<ITargetDeviceProxy> FTargetDeviceProxyManager::FindProxy(const FString & Name)
```

Возвращает результат Proxies.FindRef с аргументами Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–49

```
48 Возвращает Proxies.FindRef(Name)
```

<a id="sym-967512"></a>

## FTargetDeviceProxyManager::FindOrAddProxy

Source/Developer/TargetDeviceServices/Private/Proxies/TargetDeviceProxyManager.cpp, строка 52 · function

```
TSharedRef<ITargetDeviceProxy> FTargetDeviceProxyManager::FindOrAddProxy(const FString & Name)
```

AST · строки 52–64

```
54 Объявляет — TSharedPtr<FTargetDeviceProxy>& Proxy = Proxies.FindOrAdd(Name);
56 Если (!Proxy.IsValid())
58   Записывает в Proxy значение MakeShareable(new FTargetDeviceProxy(Name))
60   Вызывает ProxyAddedDelegate.Broadcast(Proxy.ToSharedRef())
63 Возвращает Proxy.ToSharedRef()
```

<a id="sym-967513"></a>

## FTargetDeviceProxyManager::FindProxyDeviceForTargetDevice

Source/Developer/TargetDeviceServices/Private/Proxies/TargetDeviceProxyManager.cpp, строка 67 · function

```
TSharedPtr<ITargetDeviceProxy> FTargetDeviceProxyManager::FindProxyDeviceForTargetDevice(const FString & DeviceId)
```

AST · строки 67–80

```
69 Цикл — for (TMap<FString, TSharedPtr<FTargetDeviceProxy> >::TConstIterator ItProxies(Proxies); ItProxies; ++ItProxies)
71   Объявляет — const TSharedPtr<FTargetDeviceProxy>& Proxy = ItProxies.Value();
73   Если (Proxy->HasDeviceId(DeviceId))
75     Возвращает Proxy
79 Возвращает TSharedPtr<ITargetDeviceProxy>()
```

<a id="sym-967514"></a>

## FTargetDeviceProxyManager::GetProxies

Source/Developer/TargetDeviceServices/Private/Proxies/TargetDeviceProxyManager.cpp, строка 83 · function

```
void FTargetDeviceProxyManager::GetProxies(FName TargetPlatformName,bool IncludeUnshared,TArray<TSharedPtr<ITargetDeviceProxy>> & OutProxies)
```

Передаёт управление GetProxyList с аргументами TargetPlatformName, IncludeUnshared, false, OutProxies. Сам вызов записан как отдельная инструкция.

AST · строки 83–86

```
85 Вызывает GetProxyList(TargetPlatformName, IncludeUnshared, false, OutProxies)
```

<a id="sym-967515"></a>

## FTargetDeviceProxyManager::GetAllProxies

Source/Developer/TargetDeviceServices/Private/Proxies/TargetDeviceProxyManager.cpp, строка 90 · function

```
void FTargetDeviceProxyManager::GetAllProxies(FName TargetPlatformName,TArray<TSharedPtr<ITargetDeviceProxy>> & OutProxies)
```

Передаёт управление GetProxyList с аргументами TargetPlatformName, false, true, OutProxies. Сам вызов записан как отдельная инструкция.

AST · строки 90–93

```
92 Вызывает GetProxyList(TargetPlatformName, false, true, OutProxies)
```

<a id="sym-967516"></a>

## FTargetDeviceProxyManager::GetProxyList

Source/Developer/TargetDeviceServices/Private/Proxies/TargetDeviceProxyManager.cpp, строка 97 · function

```
void FTargetDeviceProxyManager::GetProxyList(FName TargetPlatformName,bool IncludeUnshared,bool bIncludeAggregate,TArray<TSharedPtr<ITargetDeviceProxy>> & OutProxies)
```

AST · строки 97–116

```
99 Вызывает OutProxies.Reset()
101 Цикл — for (TMap<FString, TSharedPtr<FTargetDeviceProxy> >::TConstIterator It(Proxies); It; ++It)
103   Объявляет — const TSharedPtr<FTargetDeviceProxy>& Proxy = It.Value();
105   Если ((IncludeUnshared || Proxy->IsShared()) || (Proxy->GetHostUser() == FPlatformProcess::UserName(false)))
107     Если (TargetPlatformName == NAME_None || Proxy->HasTargetPlatform(TargetPlatformName))
109       Если (bIncludeAggregate || !Proxy->IsAggregated())
111         Вызывает OutProxies.Add(Proxy)
```

<a id="sym-967517"></a>

## FTargetDeviceProxyManager::RemoveDeadProxies

Source/Developer/TargetDeviceServices/Private/Proxies/TargetDeviceProxyManager.cpp, строка 121 · function

```
void FTargetDeviceProxyManager::RemoveDeadProxies()
```

AST · строки 121–136

```
123 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FTargetDeviceProxyManager_RemoveDeadProxies)
125 Объявляет — FDateTime CurrentTime = FDateTime::UtcNow();
127 Цикл — for (auto ProxyIter = Proxies.CreateIterator(); ProxyIter; ++ProxyIter)
129   Если (ProxyIter.Value()->HasTimedOut(CurrentTime))
131     Объявляет — TSharedPtr<ITargetDeviceProxy> RemovedProxy = ProxyIter.Value();
132     Вызывает ProxyIter.RemoveCurrent()
133     Вызывает ProxyRemovedDelegate.Broadcast(RemovedProxy.ToSharedRef())
```

<a id="sym-967518"></a>

## FTargetDeviceProxyManager::SendPing

Source/Developer/TargetDeviceServices/Private/Proxies/TargetDeviceProxyManager.cpp, строка 139 · function

```
void FTargetDeviceProxyManager::SendPing()
```

AST · строки 139–155

```
141 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FTargetDeviceProxyManager_SendPing)
143 Если (MessageEndpoint.IsValid())
146   Объявляет — const FDateTime Timeout = FDateTime::UtcNow() + FTimespan:: FromSeconds(3 * TARGET_DEVICE_SERVICES_PING_INTERVAL);
147   Перебор — for (const TPair<FString, TSharedPtr<FTargetDeviceProxy>>& Proxy : Proxies)
149     Вызывает Proxy.Value->AddTimeout(Timeout)
153   Вызывает MessageEndpoint->Publish(FMessageEndpoint::MakeMessage<FTargetDeviceServicePing>(FPlatformProcess::UserName(false)), EMessageScope::Process)
```

<a id="sym-967519"></a>

## FTargetDeviceProxyManager::HandlePongMessage

Source/Developer/TargetDeviceServices/Private/Proxies/TargetDeviceProxyManager.cpp, строка 161 · function

```
void FTargetDeviceProxyManager::HandlePongMessage(const FTargetDeviceServicePong & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

AST · строки 161–179

```
164 Если (Message.HostName != FPlatformProcess::ComputerName())
166   Завершает вызов без значения
169 Вызывает LLM_SCOPE_BYTAG(TargetDeviceProxyManager)
171 Вызывает AddProxyFromPongMessage(Message, Context, false)
173 Если (Message.Aggregated)
177   Вызывает AddProxyFromPongMessage(Message, Context, true)
```

<a id="sym-967520"></a>

## FTargetDeviceProxyManager::AddProxyFromPongMessage

Source/Developer/TargetDeviceServices/Private/Proxies/TargetDeviceProxyManager.cpp, строка 182 · function

```
void FTargetDeviceProxyManager::AddProxyFromPongMessage(const FTargetDeviceServicePong & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context,bool InIsAggregated)
```

AST · строки 182–196

```
184 Объявляет — FString ProxyName = InIsAggregated ? Message.AllDevicesName : Message.Name;
185 Объявляет — TSharedPtr<FTargetDeviceProxy>& Proxy = Proxies.FindOrAdd(ProxyName);
187 Если (!Proxy.IsValid())
189   Записывает в Proxy значение MakeShareable(new FTargetDeviceProxy(ProxyName, Message, Context, InIsAggregated))
190   Вызывает ProxyAddedDelegate.Broadcast(Proxy.ToSharedRef())
192 Иначе
194   Вызывает Proxy->UpdateFromMessage(Message, Context)
```

<a id="sym-967521"></a>

## FTargetDeviceProxyManager::HandleTicker

Source/Developer/TargetDeviceServices/Private/Proxies/TargetDeviceProxyManager.cpp, строка 199 · function

```
bool FTargetDeviceProxyManager::HandleTicker(float DeltaTime)
```

AST · строки 199–207

```
201 Вызывает LLM_SCOPE_BYTAG(TargetDeviceProxyManager)
203 Вызывает RemoveDeadProxies()
204 Вызывает SendPing()
206 Возвращает true
```

<a id="sym-967522"></a>

## FTargetDeviceProxyManager::FTargetDeviceProxyManager

Source/Developer/TargetDeviceServices/Private/Proxies/TargetDeviceProxyManager.h, строка 30 · prototype

```
FTargetDeviceProxyManager::FTargetDeviceProxyManager()
```

[Разбор связанной реализации](symbols-0968.md#sym-967509)

Комментарий исходника

```
Default constructor.
```

<a id="sym-967523"></a>

## FTargetDeviceProxyManager::~FTargetDeviceProxyManager

Source/Developer/TargetDeviceServices/Private/Proxies/TargetDeviceProxyManager.h, строка 33 · prototype

```
FTargetDeviceProxyManager::~FTargetDeviceProxyManager()
```

[Разбор связанной реализации](symbols-0968.md#sym-967510)

Комментарий исходника

```
Virtual destructor.
```

<a id="sym-967524"></a>

## FTargetDeviceProxyManager::FindOrAddProxy

Source/Developer/TargetDeviceServices/Private/Proxies/TargetDeviceProxyManager.h, строка 39 · prototype

```
TSharedRef<ITargetDeviceProxy> FTargetDeviceProxyManager::FindOrAddProxy(const FString & Name)
```

[Разбор связанной реализации](symbols-0968.md#sym-967512)

<a id="sym-967525"></a>

## FTargetDeviceProxyManager::FindProxy

Source/Developer/TargetDeviceServices/Private/Proxies/TargetDeviceProxyManager.h, строка 40 · prototype

```
TSharedPtr<ITargetDeviceProxy> FTargetDeviceProxyManager::FindProxy(const FString & Name)
```

[Разбор связанной реализации](symbols-0968.md#sym-967511)

<a id="sym-967526"></a>

## FTargetDeviceProxyManager::FindProxyDeviceForTargetDevice

Source/Developer/TargetDeviceServices/Private/Proxies/TargetDeviceProxyManager.h, строка 41 · prototype

```
TSharedPtr<ITargetDeviceProxy> FTargetDeviceProxyManager::FindProxyDeviceForTargetDevice(const FString & DeviceId)
```

[Разбор связанной реализации](symbols-0968.md#sym-967513)

<a id="sym-967527"></a>

## FTargetDeviceProxyManager::GetProxies

Source/Developer/TargetDeviceServices/Private/Proxies/TargetDeviceProxyManager.h, строка 42 · prototype

```
void FTargetDeviceProxyManager::GetProxies(FName TargetPlatformName,bool IncludeUnshared,TArray<TSharedPtr<ITargetDeviceProxy>> & OutProxies)
```

[Разбор связанной реализации](symbols-0968.md#sym-967514)

<a id="sym-967528"></a>

## FTargetDeviceProxyManager::GetAllProxies

Source/Developer/TargetDeviceServices/Private/Proxies/TargetDeviceProxyManager.h, строка 45 · prototype

```
void FTargetDeviceProxyManager::GetAllProxies(FName TargetPlatformName,TArray<TSharedPtr<ITargetDeviceProxy>> & OutProxies)
```

[Разбор связанной реализации](symbols-0968.md#sym-967515)

Комментарий исходника

```
the proxy list include aggregate (All_<platform>_devices_on_<host>) proxies
```

<a id="sym-967529"></a>

## FTargetDeviceProxyManager::DECLARE_DERIVED_EVENT

Source/Developer/TargetDeviceServices/Private/Proxies/TargetDeviceProxyManager.h, строка 47 · prototype

```
FTargetDeviceProxyManager::DECLARE_DERIVED_EVENT(FTargetDeviceProxyManager,ITargetDeviceProxyManager::FOnTargetDeviceProxyAdded,FOnTargetDeviceProxyAdded)
```

[Одноимённые определения макроса](macros.md#macro-266)

<a id="sym-967530"></a>

## FTargetDeviceProxyManager::OnProxyAdded

Source/Developer/TargetDeviceServices/Private/Proxies/TargetDeviceProxyManager.h, строка 48 · function

```
FOnTargetDeviceProxyAdded & FTargetDeviceProxyManager::OnProxyAdded()
```

Границы Ctags · строки 48–51

```
50 Возвращает ProxyAddedDelegate
```

<a id="sym-967531"></a>

## FTargetDeviceProxyManager::DECLARE_DERIVED_EVENT

Source/Developer/TargetDeviceServices/Private/Proxies/TargetDeviceProxyManager.h, строка 53 · prototype

```
FTargetDeviceProxyManager::DECLARE_DERIVED_EVENT(FTargetDeviceProxyManager,ITargetDeviceProxyManager::FOnTargetDeviceProxyRemoved,FOnTargetDeviceProxyRemoved)
```

[Одноимённые определения макроса](macros.md#macro-266)

<a id="sym-967532"></a>

## FTargetDeviceProxyManager::OnProxyRemoved

Source/Developer/TargetDeviceServices/Private/Proxies/TargetDeviceProxyManager.h, строка 54 · function

```
FOnTargetDeviceProxyRemoved & FTargetDeviceProxyManager::OnProxyRemoved()
```

Границы Ctags · строки 54–57

```
56 Возвращает ProxyRemovedDelegate
```

<a id="sym-967533"></a>

## FTargetDeviceProxyManager::RemoveDeadProxies

Source/Developer/TargetDeviceServices/Private/Proxies/TargetDeviceProxyManager.h, строка 62 · prototype

```
void FTargetDeviceProxyManager::RemoveDeadProxies()
```

[Разбор связанной реализации](symbols-0968.md#sym-967517)

Комментарий исходника

```
Removes all target device proxies that timed out.
```

<a id="sym-967534"></a>

## FTargetDeviceProxyManager::SendPing

Source/Developer/TargetDeviceServices/Private/Proxies/TargetDeviceProxyManager.h, строка 65 · prototype

```
void FTargetDeviceProxyManager::SendPing()
```

[Разбор связанной реализации](symbols-0968.md#sym-967518)

Комментарий исходника

```
Pings all target devices on the network.
```

<a id="sym-967535"></a>

## FTargetDeviceProxyManager::HandlePongMessage

Source/Developer/TargetDeviceServices/Private/Proxies/TargetDeviceProxyManager.h, строка 70 · prototype

```
void FTargetDeviceProxyManager::HandlePongMessage(const FTargetDeviceServicePong & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

[Разбор связанной реализации](symbols-0968.md#sym-967519)

Комментарий исходника

```
Handles FTargetDeviceServicePong messages.
```

<a id="sym-967536"></a>

## FTargetDeviceProxyManager::AddProxyFromPongMessage

Source/Developer/TargetDeviceServices/Private/Proxies/TargetDeviceProxyManager.h, строка 73 · prototype

```
void FTargetDeviceProxyManager::AddProxyFromPongMessage(const FTargetDeviceServicePong & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context,bool InIsAggregated)
```

[Разбор связанной реализации](symbols-0968.md#sym-967520)

Комментарий исходника

```
Add or update the proxy from the FTargetDeviceServicePong message
```

<a id="sym-967537"></a>

## FTargetDeviceProxyManager::HandleTicker

Source/Developer/TargetDeviceServices/Private/Proxies/TargetDeviceProxyManager.h, строка 76 · prototype

```
bool FTargetDeviceProxyManager::HandleTicker(float DeltaTime)
```

[Разбор связанной реализации](symbols-0968.md#sym-967521)

Комментарий исходника

```
Handles ticks from the ticker.
```

<a id="sym-967538"></a>

## FTargetDeviceProxyManager::GetProxyList

Source/Developer/TargetDeviceServices/Private/Proxies/TargetDeviceProxyManager.h, строка 87 · prototype

```
void FTargetDeviceProxyManager::GetProxyList(FName TargetPlatformName,bool IncludeUnshared,bool bIncludeAggregate,TArray<TSharedPtr<ITargetDeviceProxy>> & OutProxies)
```

[Разбор связанной реализации](symbols-0968.md#sym-967516)

Комментарий исходника

```
Gets a filtered list of proxies created by the device discovery routine

@param PlatformName The the name of the target platform to get proxies for (or empty string for all proxies).
@param IncludeUnshared Will hold the list of devices found by the locator.
@param IncludeAggregate Will include the "All devices" entries.
@param OutProxies Will hold the list of devices found by the locator.
@see FindOrAddProxy, FindProxy, FindProxyDeviceForTargetDevice
```

<a id="sym-967539"></a>

## LLM_DECLARE_TAG

Source/Developer/TargetDeviceServices/Private/Services/TargetDeviceService.cpp, строка 21 · prototype

```
LLM_DECLARE_TAG(TargetDeviceProxyManager)
```

[Одноимённые определения макроса](macros.md#macro-1523)

<a id="sym-967540"></a>

## FVariantSortCallback::operator ()

Source/Developer/TargetDeviceServices/Private/Services/TargetDeviceService.cpp, строка 29 · function

```
bool FVariantSortCallback::operator ()(const ITargetDeviceWeakPtr & A,const ITargetDeviceWeakPtr & B) const
```

AST · строки 29–35

```
31 Объявляет — ITargetDevicePtr APtr = A.Pin();
32 Объявляет — ITargetDevicePtr BPtr = B.Pin();
34 Возвращает APtr->GetPlatformControls().GetVariantPriority() > BPtr->GetPlatformControls().GetVariantPriority()
```

<a id="sym-967541"></a>

## FTargetDeviceService::FTargetDeviceService

Source/Developer/TargetDeviceServices/Private/Services/TargetDeviceService.cpp, строка 42 · function

```
FTargetDeviceService::FTargetDeviceService(const FString & InDeviceName,const TSharedRef<IMessageBus,ESPMode::ThreadSafe> & InMessageBus)
```

AST · строки 42–64

```
43 Инициализирует — : DeviceName(InDeviceName) , Running(false) , Shared(false)
48 Записывает в MessageEndpoint значение FMessageEndpoint::Builder(FName(*FString::Printf(TEXT("FTargetDeviceService (%s)"), *DeviceName)), InMessageBus) .Handling<FTargetDeviceClaimDenied>(this, &FTargetDeviceService::HandleClaimDeniedMessage) .Handling<FTargetDeviceClaimed>(this, &FTargetDeviceService::HandleClaimedMessage) .Handling<FTargetDeviceServiceTerminateLaunchedProcess>(this, &FTargetDeviceService::HandleTerminateLaunchedProcessMessage) .Handling<FTargetDeviceServicePing>(this, &FTargetDeviceService::HandlePingMessage) .Handling<FTargetDeviceServicePowerOff>(this, &FTargetDeviceService::HandlePowerOffMessage) .Handling<FTargetDeviceServicePowerOn>(this, &FTargetDeviceService::HandlePowerOnMessage) .Handling<FTargetDeviceServiceReboot>(this, &FTargetDeviceService::HandleRebootMessage) .Handling<FTargetDeviceUnclaimed>(this, &FTargetDeviceService::HandleUnclaimedMessage)
58 Если (MessageEndpoint.IsValid())
60   Вызывает MessageEndpoint->Subscribe<FTargetDeviceClaimed>()
61   Вызывает MessageEndpoint->Subscribe<FTargetDeviceUnclaimed>()
62   Вызывает MessageEndpoint->Subscribe<FTargetDeviceServicePing>()
```

<a id="sym-967542"></a>

## FTargetDeviceService::~FTargetDeviceService

Source/Developer/TargetDeviceServices/Private/Services/TargetDeviceService.cpp, строка 67 · function

```
FTargetDeviceService::~FTargetDeviceService()
```

AST · строки 67–71

```
69 Вызывает Stop()
70 Вызывает FMessageEndpoint::SafeRelease(MessageEndpoint)
```

<a id="sym-967543"></a>

## FTargetDeviceService::AddTargetDevice

Source/Developer/TargetDeviceServices/Private/Services/TargetDeviceService.cpp, строка 77 · function

```
void FTargetDeviceService::AddTargetDevice(TSharedPtr<ITargetDevice,ESPMode::ThreadSafe> InDevice)
```

AST · строки 77–123

```
79 Если (!InDevice.IsValid())
81   Завершает вызов без значения
84 Объявляет — FName Variant = FName(InDevice->GetPlatformControls().PlatformName().GetCharArray().GetData());
86 Если (DevicePlatformName == NAME_None)
90   Объявляет — const PlatformInfo::FTargetPlatformInfo& Info = InDevice->GetPlatformControls().GetTargetPlatformInfo();
91   Объявляет — const PlatformInfo::FTargetPlatformInfo* VanillaInfo = Info.VanillaInfo;
93   Записывает в DevicePlatformName значение Info.Name
94   Записывает в DevicePlatformDisplayName значение VanillaInfo->DisplayName.ToString()
97   Объявляет — const FString VariableSplit(TEXT("("));
98   Объявляет — FString Full = VanillaInfo->DisplayName.ToString();
99   Объявляет — FString Left;
100   Объявляет — FString Right;
101   Объявляет — bool bSplit = Full.Split(VariableSplit, &Left, &Right);
102   Записывает в DevicePlatformDisplayName значение bSplit ? Left.TrimStart() : Full
106 Если (!(TargetDevicePtrs.FindRef(Variant).IsValid()))
108   Вызывает TargetDevicePtrs.Add(Variant, InDevice)
111   Вызывает TargetDevicePtrs.ValueSort(FVariantSortCallback())
112   Объявляет — auto DeviceIterator = TargetDevicePtrs.CreateIterator();
114   Если (DeviceIterator)
116     Записывает в DefaultDevicePtr значение (*DeviceIterator).Value
118   Иначе
120     Записывает в DefaultDevicePtr значение nullptr
```

<a id="sym-967544"></a>

## FTargetDeviceService::CanStart

Source/Developer/TargetDeviceServices/Private/Services/TargetDeviceService.cpp, строка 126 · function

```
bool FTargetDeviceService::CanStart(FName InFlavor) const
```

AST · строки 126–136

```
128 Объявляет — ITargetDevicePtr TargetDevice = GetDevice(InFlavor);
130 Если (TargetDevice.IsValid())
132   Возвращает TargetDevice->IsConnected()
135 Возвращает false
```

<a id="sym-967545"></a>

## FTargetDeviceService::GetClaimHost

Source/Developer/TargetDeviceServices/Private/Services/TargetDeviceService.cpp, строка 139 · function

```
const FString & FTargetDeviceService::GetClaimHost()
```

Границы Ctags · строки 139–142

```
141 Возвращает ClaimHost
```

<a id="sym-967546"></a>

## FTargetDeviceService::GetClaimUser

Source/Developer/TargetDeviceServices/Private/Services/TargetDeviceService.cpp, строка 145 · function

```
const FString & FTargetDeviceService::GetClaimUser()
```

Границы Ctags · строки 145–148

```
147 Возвращает ClaimUser
```

<a id="sym-967547"></a>

## FTargetDeviceService::GetDevice

Source/Developer/TargetDeviceServices/Private/Services/TargetDeviceService.cpp, строка 151 · function

```
ITargetDevicePtr FTargetDeviceService::GetDevice(FName InVariant) const
```

AST · строки 151–170

```
153 Объявляет — ITargetDevicePtr TargetDevice;
155 Если (InVariant == NAME_None)
157   Записывает в TargetDevice значение DefaultDevicePtr.Pin()
159 Иначе
161   Объявляет — const ITargetDeviceWeakPtr * WeakTargetDevicePtr = TargetDevicePtrs.Find(InVariant);
163   Если (WeakTargetDevicePtr != nullptr)
165     Записывает в TargetDevice значение WeakTargetDevicePtr->Pin()
169 Возвращает TargetDevice
```

<a id="sym-967548"></a>

## FTargetDeviceService::GetDeviceName

Source/Developer/TargetDeviceServices/Private/Services/TargetDeviceService.cpp, строка 173 · function

```
FString FTargetDeviceService::GetDeviceName() const
```

AST · строки 173–176

```
175 Возвращает DeviceName
```

<a id="sym-967549"></a>

## FTargetDeviceService::GetDevicePlatformName

Source/Developer/TargetDeviceServices/Private/Services/TargetDeviceService.cpp, строка 179 · function

```
FName FTargetDeviceService::GetDevicePlatformName() const
```

AST · строки 179–182

```
181 Возвращает DevicePlatformName
```

<a id="sym-967550"></a>

## FTargetDeviceService::GetDevicePlatformDisplayName

Source/Developer/TargetDeviceServices/Private/Services/TargetDeviceService.cpp, строка 185 · function

```
FString FTargetDeviceService::GetDevicePlatformDisplayName() const
```

AST · строки 185–188

```
187 Возвращает DevicePlatformDisplayName
```

<a id="sym-967551"></a>

## FTargetDeviceService::IsRunning

Source/Developer/TargetDeviceServices/Private/Services/TargetDeviceService.cpp, строка 191 · function

```
bool FTargetDeviceService::IsRunning() const
```

AST · строки 191–194

```
193 Возвращает Running
```

<a id="sym-967552"></a>

## FTargetDeviceService::IsShared

Source/Developer/TargetDeviceServices/Private/Services/TargetDeviceService.cpp, строка 197 · function

```
bool FTargetDeviceService::IsShared() const
```

AST · строки 197–200

```
199 Возвращает (Running && Shared)
```

<a id="sym-967553"></a>

## FTargetDeviceService::NumTargetDevices

Source/Developer/TargetDeviceServices/Private/Services/TargetDeviceService.cpp, строка 203 · function

```
int32 FTargetDeviceService::NumTargetDevices()
```

Возвращает результат TargetDevicePtrs.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 203–206

```
205 Возвращает TargetDevicePtrs.Num()
```

<a id="sym-967554"></a>

## FTargetDeviceService::RemoveTargetDevice

Source/Developer/TargetDeviceServices/Private/Services/TargetDeviceService.cpp, строка 209 · function

```
void FTargetDeviceService::RemoveTargetDevice(TSharedPtr<ITargetDevice,ESPMode::ThreadSafe> InDevice)
```

AST · строки 209–231

```
211 Если (!InDevice.IsValid())
213   Завершает вызов без значения
216 Объявляет — FName Variant = FName(InDevice->GetPlatformControls().PlatformName().GetCharArray().GetData());
218 Вызывает TargetDevicePtrs.Remove(Variant)
221 Объявляет — auto DeviceIterator = TargetDevicePtrs.CreateIterator();
223 Если (DeviceIterator)
225   Записывает в DefaultDevicePtr значение (*DeviceIterator).Value
227 Иначе
229   Записывает в DefaultDevicePtr значение nullptr
```

<a id="sym-967555"></a>

## FTargetDeviceService::SetShared

Source/Developer/TargetDeviceServices/Private/Services/TargetDeviceService.cpp, строка 234 · function

```
void FTargetDeviceService::SetShared(bool InShared)
```

Выполняет присваивание Shared из InShared. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 234–237

```
236 Записывает в Shared значение InShared
```

<a id="sym-967556"></a>

## FTargetDeviceService::Start

Source/Developer/TargetDeviceServices/Private/Services/TargetDeviceService.cpp, строка 240 · function

```
bool FTargetDeviceService::Start()
```

AST · строки 240–255

```
242 Если (!Running && MessageEndpoint.IsValid())
245   Записывает в ClaimAddress значение MessageEndpoint->GetAddress()
246   Записывает в ClaimHost значение FPlatformProcess::ComputerName()
247   Записывает в ClaimUser значение FPlatformProcess::UserName(false)
249   Вызывает MessageEndpoint->Publish(FMessageEndpoint::MakeMessage<FTargetDeviceClaimed>(DeviceName, ClaimHost, ClaimUser))
251   Записывает в Running значение true
254 Возвращает true
```

<a id="sym-967557"></a>

## FTargetDeviceService::Stop

Source/Developer/TargetDeviceServices/Private/Services/TargetDeviceService.cpp, строка 258 · function

```
void FTargetDeviceService::Stop()
```

AST · строки 258–273

```
260 Если (Running)
263   Вызывает MessageEndpoint->Publish(FMessageEndpoint::MakeMessage<FTargetDeviceUnclaimed>(DeviceName, FPlatformProcess::ComputerName(), FPlatformProcess::UserName(false)))
264   Вызывает FPlatformProcess::SleepNoStats(0.01f)
267   Объявляет — bool bDisableDeviceClaiming = false;
268   Если (!GConfig->GetBool(TEXT("/Script/Engine.Engine"), TEXT("DisableDeviceClaiming"), bDisableDeviceClaiming, GEngineIni) || !bDisableDeviceClaiming)
270     Записывает в Running значение false
```

<a id="sym-967558"></a>

## FTargetDeviceService::StoreDeployedFile

Source/Developer/TargetDeviceServices/Private/Services/TargetDeviceService.cpp, строка 279 · function

```
bool FTargetDeviceService::StoreDeployedFile(FArchive * FileReader,const FString & TargetFileName) const
```

AST · строки 279–325

```
281 Если (FileReader == nullptr)
283   Возвращает false
287 Объявляет — FArchive* FileWriter = IFileManager::Get().CreateFileWriter(*TargetFileName);
289 Если (FileWriter == nullptr)
291   Возвращает false
294 Вызывает FileReader->Seek(0)
297 Объявляет — int64 BytesRemaining = FileReader->TotalSize();
298 Объявляет — int64 BufferSize = 128 * 1024;
300 Если (BytesRemaining < BufferSize)
302   Записывает в BufferSize значение BytesRemaining
305 Объявляет — void* Buffer = FMemory::Malloc(BufferSize);
307 Цикл с условием — while (BytesRemaining > 0)
309   Вызывает FileReader->Serialize(Buffer, BufferSize)
310   Вызывает FileWriter->Serialize(Buffer, BufferSize)
312   Обновляет BytesRemaining операцией -= с BufferSize
314   Если (BytesRemaining < BufferSize)
316     Записывает в BufferSize значение BytesRemaining
321 Вызывает FMemory::Free(Buffer)
322 Операция — delete FileWriter
324 Возвращает true
```

<a id="sym-967559"></a>

## FTargetDeviceService::HandleClaimDeniedMessage

Source/Developer/TargetDeviceServices/Private/Services/TargetDeviceService.cpp, строка 331 · function

```
void FTargetDeviceService::HandleClaimDeniedMessage(const FTargetDeviceClaimDenied & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

AST · строки 331–346

```
336 Ветка препроцессора — #if 0
337   Если (Running && (Message.DeviceName == DeviceName))
339     Вызывает Stop()
341     Записывает в ClaimAddress значение Context->GetSender()
342     Записывает в ClaimHost значение Message.HostName
343     Записывает в ClaimUser значение Message.HostUser
```

<a id="sym-967560"></a>

## FTargetDeviceService::HandleClaimedMessage

Source/Developer/TargetDeviceServices/Private/Services/TargetDeviceService.cpp, строка 349 · function

```
void FTargetDeviceService::HandleClaimedMessage(const FTargetDeviceClaimed & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

AST · строки 349–369

```
351 Если (Message.DeviceName != DeviceName)
353   Завершает вызов без значения
356 Если (Running)
358   Если (Context->GetSender() != MessageEndpoint->GetAddress())
360     Вызывает MessageEndpoint->Send(FMessageEndpoint::MakeMessage<FTargetDeviceClaimDenied>(DeviceName, FPlatformProcess::ComputerName(), FPlatformProcess::UserName(false)), Context->GetSender())
363 Иначе
365   Записывает в ClaimAddress значение Context->GetSender()
366   Записывает в ClaimHost значение Message.HostName
367   Записывает в ClaimUser значение Message.HostUser
```

<a id="sym-967561"></a>

## FTargetDeviceService::HandleUnclaimedMessage

Source/Developer/TargetDeviceServices/Private/Services/TargetDeviceService.cpp, строка 372 · function

```
void FTargetDeviceService::HandleUnclaimedMessage(const FTargetDeviceUnclaimed & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

AST · строки 372–383

```
374 Если (Message.DeviceName == DeviceName)
376   Если (Context->GetSender() == ClaimAddress)
378     Вызывает ClaimAddress.Invalidate()
379     Вызывает ClaimHost.Empty()
380     Вызывает ClaimUser.Empty()
```

<a id="sym-967562"></a>

## FTargetDeviceService::HandleTerminateLaunchedProcessMessage

Source/Developer/TargetDeviceServices/Private/Services/TargetDeviceService.cpp, строка 386 · function

```
void FTargetDeviceService::HandleTerminateLaunchedProcessMessage(const FTargetDeviceServiceTerminateLaunchedProcess & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

AST · строки 386–399

```
388 Если (!Running)
390   Завершает вызов без значения
393 Объявляет — ITargetDevicePtr TargetDevice = GetDevice(Message.Variant);
395 Если (TargetDevice.IsValid())
397   Вызывает TargetDevice->TerminateLaunchedProcess(Message.AppID)
```

<a id="sym-967563"></a>

## FTargetDeviceService::HandlePingMessage

Source/Developer/TargetDeviceServices/Private/Services/TargetDeviceService.cpp, строка 401 · function

```
void FTargetDeviceService::HandlePingMessage(const FTargetDeviceServicePing & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

AST · строки 401–470

```
403 Если (!Running)
405   Завершает вызов без значения
408 Если (!Shared && (InMessage.HostUser != FPlatformProcess::UserName(false)))
410   Завершает вызов без значения
413 Вызывает LLM_SCOPE_BYTAG(TargetDeviceProxyManager)
415 Объявляет — ITargetDevicePtr DefaultDevice = GetDevice();
417 Если (DefaultDevice.IsValid())
419   Объявляет — const FString& PlatformName = DefaultDevice->GetPlatformControls().PlatformName();
420   Объявляет — const PlatformInfo::FTargetPlatformInfo* VanillaInfo = DefaultDevice->GetPlatformControls().GetTargetPlatformInfo().VanillaInfo;
422   Объявляет — FTargetDeviceServicePong* Message = FMessageEndpoint::MakeMessage<FTargetDeviceServicePong>();
424   Записывает в Message->Name значение DefaultDevice->GetName()
425   Записывает в Message->Type значение TargetDeviceTypes::ToString(DefaultDevice->GetDeviceType())
426   Записывает в Message->HostName значение FPlatformProcess::ComputerName()
427   Записывает в Message->HostUser значение FPlatformProcess::UserName(false)
428   Записывает в Message->Connected значение DefaultDevice->IsConnected()
429   Записывает в Message->ConnectionType значение TargetDeviceConnectionTypes::ToString(DefaultDevice->GetDeviceConnectionType())
430   Записывает в Message->Authorized значение DefaultDevice->IsAuthorized()
431   Записывает в Message->Make значение TEXT("@todo")
432   Записывает в Message->Model значение DefaultDevice->GetModelId()
433   Записывает в Message->OSVersion значение DefaultDevice->GetOSVersion()
434   Записывает в Message->Architecture значение DefaultDevice->GetArchitecture()
435   Вызывает DefaultDevice->GetUserCredentials(Message->DeviceUser, Message->DeviceUserPassword)
436   Записывает в Message->Shared значение Shared
437   Записывает в Message->SupportsMultiLaunch значение DefaultDevice->SupportsFeature(ETargetDeviceFeatures::MultiLaunch)
438   Записывает в Message->SupportsPowerOff значение DefaultDevice->SupportsFeature(ETargetDeviceFeatures::PowerOff)
439   Записывает в Message->SupportsPowerOn значение DefaultDevice->SupportsFeature(ETargetDeviceFeatures::PowerOn)
440   Записывает в Message->SupportsReboot значение DefaultDevice->SupportsFeature(ETargetDeviceFeatures::Reboot)
441   Записывает в Message->SupportsVariants значение DefaultDevice->GetPlatformControls().SupportsVariants()
442   Записывает в Message->DefaultVariant значение FName(DefaultDevice->GetPlatformControls().PlatformName().GetCharArray().GetData())
445   Записывает в Message->Aggregated значение DefaultDevice->IsPlatformAggregated()
446   Записывает в Message->AllDevicesName значение DefaultDevice->GetAllDevicesName().IsEmpty() ? VanillaInfo->Name.ToString() : DefaultDevice->GetAllDevicesName()
447   Записывает в Message->AllDevicesDefaultVariant значение DefaultDevice->GetAllDevicesDefaultVariant().IsNone() ? Message->DefaultVariant : DefaultDevice->GetAllDevicesDefaultVariant()
450   Вызывает Message->Variants.SetNumZeroed(TargetDevicePtrs.Num())
452   Объявляет — int Index = 0;
453   Цикл — for (auto TargetDeviceIt = TargetDevicePtrs.CreateIterator(); TargetDeviceIt; ++TargetDeviceIt, ++Index)
455     Объявляет — const ITargetDevicePtr& TargetDevice = TargetDeviceIt.Value().Pin();
456     Объявляет — const PlatformInfo::FTargetPlatformInfo& Info = TargetDevice->GetPlatformControls().GetTargetPlatformInfo();
458     Объявляет — FTargetDeviceVariant& Variant = Message->Variants[Index];
460     Записывает в Variant.DeviceID значение TargetDevice->GetId().ToString()
461     Записывает в Variant.VariantName значение TargetDeviceIt.Key()
462     Записывает в Variant.TargetPlatformName значение TargetDevice->GetPlatformControls().PlatformName()
463     Записывает в Variant.TargetPlatformId значение Info.Name
464     Записывает в Variant.VanillaPlatformId значение Info.VanillaInfo->Name
465     Записывает в Variant.PlatformDisplayName значение Info.DisplayName.ToString()
468   Вызывает MessageEndpoint->Send(Message, Context->GetSender())
```

<a id="sym-967564"></a>

## FTargetDeviceService::HandlePowerOffMessage

Source/Developer/TargetDeviceServices/Private/Services/TargetDeviceService.cpp, строка 473 · function

```
void FTargetDeviceService::HandlePowerOffMessage(const FTargetDeviceServicePowerOff & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

AST · строки 473–486

```
475 Если (!Running)
477   Завершает вызов без значения
480 Объявляет — ITargetDevicePtr TargetDevice = GetDevice();
482 Если (TargetDevice.IsValid())
484   Вызывает TargetDevice->PowerOff(Message.Force)
```

<a id="sym-967565"></a>

## FTargetDeviceService::HandlePowerOnMessage

Source/Developer/TargetDeviceServices/Private/Services/TargetDeviceService.cpp, строка 489 · function

```
void FTargetDeviceService::HandlePowerOnMessage(const FTargetDeviceServicePowerOn & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

AST · строки 489–502

```
491 Если (!Running)
493   Завершает вызов без значения
496 Объявляет — ITargetDevicePtr TargetDevice = GetDevice();
498 Если (TargetDevice.IsValid())
500   Вызывает TargetDevice->PowerOn()
```

<a id="sym-967566"></a>

## FTargetDeviceService::HandleRebootMessage

Source/Developer/TargetDeviceServices/Private/Services/TargetDeviceService.cpp, строка 505 · function

```
void FTargetDeviceService::HandleRebootMessage(const FTargetDeviceServiceReboot & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

AST · строки 505–518

```
507 Если (!Running)
509   Завершает вызов без значения
512 Объявляет — ITargetDevicePtr TargetDevice = GetDevice();
514 Если (TargetDevice.IsValid())
516   Вызывает TargetDevice->Reboot()
```

<a id="sym-967567"></a>

## FTargetDeviceService::FTargetDeviceService

Source/Developer/TargetDeviceServices/Private/Services/TargetDeviceService.h, строка 47 · prototype

```
FTargetDeviceService::FTargetDeviceService(const FString & InDeviceName,const TSharedRef<IMessageBus,ESPMode::ThreadSafe> & InMessageBus)
```

[Разбор связанной реализации](symbols-0968.md#sym-967541)

Комментарий исходника

```
Creates and initializes a new instance.

@param InDeviceName The name of the device to expose.
@param InMessageBus The message bus to listen on for clients.
```

<a id="sym-967568"></a>

## FTargetDeviceService::~FTargetDeviceService

Source/Developer/TargetDeviceServices/Private/Services/TargetDeviceService.h, строка 50 · prototype

```
FTargetDeviceService::~FTargetDeviceService()
```

[Разбор связанной реализации](symbols-0968.md#sym-967542)

Комментарий исходника

```
Destructor.
```

<a id="sym-967569"></a>

## FTargetDeviceService::AddTargetDevice

Source/Developer/TargetDeviceServices/Private/Services/TargetDeviceService.h, строка 56 · prototype

```
void FTargetDeviceService::AddTargetDevice(TSharedPtr<ITargetDevice,ESPMode::ThreadSafe> InDevice)
```

[Разбор связанной реализации](symbols-0968.md#sym-967543)

<a id="sym-967570"></a>

## FTargetDeviceService::CanStart

Source/Developer/TargetDeviceServices/Private/Services/TargetDeviceService.h, строка 57 · prototype

```
bool FTargetDeviceService::CanStart(FName InFlavor=NAME_None) const
```

[Разбор связанной реализации](symbols-0968.md#sym-967544)

<a id="sym-967571"></a>

## FTargetDeviceService::GetClaimHost

Source/Developer/TargetDeviceServices/Private/Services/TargetDeviceService.h, строка 58 · prototype

```
const FString & FTargetDeviceService::GetClaimHost()
```

[Разбор связанной реализации](symbols-0968.md#sym-967545)

<a id="sym-967572"></a>

## FTargetDeviceService::GetClaimUser

Source/Developer/TargetDeviceServices/Private/Services/TargetDeviceService.h, строка 59 · prototype

```
const FString & FTargetDeviceService::GetClaimUser()
```

[Разбор связанной реализации](symbols-0968.md#sym-967546)

<a id="sym-967573"></a>

## FTargetDeviceService::GetDevice

Source/Developer/TargetDeviceServices/Private/Services/TargetDeviceService.h, строка 60 · prototype

```
ITargetDevicePtr FTargetDeviceService::GetDevice(FName InVariant=NAME_None) const
```

[Разбор связанной реализации](symbols-0968.md#sym-967547)

<a id="sym-967574"></a>

## FTargetDeviceService::GetDeviceName

Source/Developer/TargetDeviceServices/Private/Services/TargetDeviceService.h, строка 61 · prototype

```
FString FTargetDeviceService::GetDeviceName() const
```

[Разбор связанной реализации](symbols-0968.md#sym-967548)

<a id="sym-967575"></a>

## FTargetDeviceService::GetDevicePlatformName

Source/Developer/TargetDeviceServices/Private/Services/TargetDeviceService.h, строка 62 · prototype

```
FName FTargetDeviceService::GetDevicePlatformName() const
```

[Разбор связанной реализации](symbols-0968.md#sym-967549)

<a id="sym-967576"></a>

## FTargetDeviceService::GetDevicePlatformDisplayName

Source/Developer/TargetDeviceServices/Private/Services/TargetDeviceService.h, строка 63 · prototype

```
FString FTargetDeviceService::GetDevicePlatformDisplayName() const
```

[Разбор связанной реализации](symbols-0968.md#sym-967550)

<a id="sym-967577"></a>

## FTargetDeviceService::IsRunning

Source/Developer/TargetDeviceServices/Private/Services/TargetDeviceService.h, строка 64 · prototype

```
bool FTargetDeviceService::IsRunning() const
```

[Разбор связанной реализации](symbols-0968.md#sym-967551)

<a id="sym-967578"></a>

## FTargetDeviceService::IsShared

Source/Developer/TargetDeviceServices/Private/Services/TargetDeviceService.h, строка 65 · prototype

```
bool FTargetDeviceService::IsShared() const
```

[Разбор связанной реализации](symbols-0968.md#sym-967552)

<a id="sym-967579"></a>

## FTargetDeviceService::NumTargetDevices

Source/Developer/TargetDeviceServices/Private/Services/TargetDeviceService.h, строка 66 · prototype

```
int32 FTargetDeviceService::NumTargetDevices()
```

[Разбор связанной реализации](symbols-0968.md#sym-967553)

<a id="sym-967580"></a>

## FTargetDeviceService::RemoveTargetDevice

Source/Developer/TargetDeviceServices/Private/Services/TargetDeviceService.h, строка 67 · prototype

```
void FTargetDeviceService::RemoveTargetDevice(TSharedPtr<ITargetDevice,ESPMode::ThreadSafe> InDevice)
```

[Разбор связанной реализации](symbols-0968.md#sym-967554)

<a id="sym-967581"></a>

## FTargetDeviceService::SetShared

Source/Developer/TargetDeviceServices/Private/Services/TargetDeviceService.h, строка 68 · prototype

```
void FTargetDeviceService::SetShared(bool InShared)
```

[Разбор связанной реализации](symbols-0968.md#sym-967555)

<a id="sym-967582"></a>

## FTargetDeviceService::Start

Source/Developer/TargetDeviceServices/Private/Services/TargetDeviceService.h, строка 69 · prototype

```
bool FTargetDeviceService::Start()
```

[Разбор связанной реализации](symbols-0968.md#sym-967556)

<a id="sym-967583"></a>

## FTargetDeviceService::Stop

Source/Developer/TargetDeviceServices/Private/Services/TargetDeviceService.h, строка 70 · prototype

```
void FTargetDeviceService::Stop()
```

[Разбор связанной реализации](symbols-0968.md#sym-967557)

<a id="sym-967584"></a>

## FTargetDeviceService::StoreDeployedFile

Source/Developer/TargetDeviceServices/Private/Services/TargetDeviceService.h, строка 80 · prototype

```
bool FTargetDeviceService::StoreDeployedFile(FArchive * FileReader,const FString & TargetFileName) const
```

[Разбор связанной реализации](symbols-0968.md#sym-967558)

Комментарий исходника

```
Stores the specified file to deploy.

@param FileReader The archive reader providing access to the file data.
@param TargetFileName The desired name of the file on the target device.
```

<a id="sym-967585"></a>

## FTargetDeviceService::HandleClaimDeniedMessage

Source/Developer/TargetDeviceServices/Private/Services/TargetDeviceService.h, строка 85 · prototype

```
void FTargetDeviceService::HandleClaimDeniedMessage(const FTargetDeviceClaimDenied & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

[Разбор связанной реализации](symbols-0968.md#sym-967559)

Комментарий исходника

```
Callback for FTargetDeviceClaimDenied messages.
```

<a id="sym-967586"></a>

## FTargetDeviceService::HandleClaimedMessage

Source/Developer/TargetDeviceServices/Private/Services/TargetDeviceService.h, строка 88 · prototype

```
void FTargetDeviceService::HandleClaimedMessage(const FTargetDeviceClaimed & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

[Разбор связанной реализации](symbols-0968.md#sym-967560)

Комментарий исходника

```
Callback for FTargetDeviceClaimDenied messages.
```

<a id="sym-967587"></a>

## FTargetDeviceService::HandleUnclaimedMessage

Source/Developer/TargetDeviceServices/Private/Services/TargetDeviceService.h, строка 91 · prototype

```
void FTargetDeviceService::HandleUnclaimedMessage(const FTargetDeviceUnclaimed & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

[Разбор связанной реализации](symbols-0968.md#sym-967561)

Комментарий исходника

```
Callback for FTargetDeviceClaimDropped messages.
```

<a id="sym-967588"></a>

## FTargetDeviceService::HandleTerminateLaunchedProcessMessage

Source/Developer/TargetDeviceServices/Private/Services/TargetDeviceService.h, строка 94 · prototype

```
void FTargetDeviceService::HandleTerminateLaunchedProcessMessage(const FTargetDeviceServiceTerminateLaunchedProcess & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

[Разбор связанной реализации](symbols-0968.md#sym-967562)

Комментарий исходника

```
Callback for FTargetDeviceServiceTerminateLaunchedProcess messages.
```

<a id="sym-967589"></a>

## FTargetDeviceService::HandlePingMessage

Source/Developer/TargetDeviceServices/Private/Services/TargetDeviceService.h, строка 97 · prototype

```
void FTargetDeviceService::HandlePingMessage(const FTargetDeviceServicePing & InMessage,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

[Разбор связанной реализации](symbols-0968.md#sym-967563)

Комментарий исходника

```
Callback for FTargetDeviceServicePing messages.
```

<a id="sym-967590"></a>

## FTargetDeviceService::HandlePowerOffMessage

Source/Developer/TargetDeviceServices/Private/Services/TargetDeviceService.h, строка 100 · prototype

```
void FTargetDeviceService::HandlePowerOffMessage(const FTargetDeviceServicePowerOff & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

[Разбор связанной реализации](symbols-0968.md#sym-967564)

Комментарий исходника

```
Callback for FTargetDeviceServicePowerOff messages.
```

<a id="sym-967591"></a>

## FTargetDeviceService::HandlePowerOnMessage

Source/Developer/TargetDeviceServices/Private/Services/TargetDeviceService.h, строка 103 · prototype

```
void FTargetDeviceService::HandlePowerOnMessage(const FTargetDeviceServicePowerOn & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

[Разбор связанной реализации](symbols-0968.md#sym-967565)

Комментарий исходника

```
Callback for FTargetDeviceServicePowerOn messages.
```

<a id="sym-967592"></a>

## FTargetDeviceService::HandleRebootMessage

Source/Developer/TargetDeviceServices/Private/Services/TargetDeviceService.h, строка 106 · prototype

```
void FTargetDeviceService::HandleRebootMessage(const FTargetDeviceServiceReboot & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

[Разбор связанной реализации](symbols-0968.md#sym-967566)

Комментарий исходника

```
Callback for FTargetDeviceServiceReboot messages.
```

<a id="sym-967593"></a>

## FTargetDeviceServiceManager::FTargetDeviceServiceManager

Source/Developer/TargetDeviceServices/Private/Services/TargetDeviceServiceManager.cpp, строка 22 · function

```
FTargetDeviceServiceManager::FTargetDeviceServiceManager()
```

AST · строки 22–34

```
24 Объявляет — TSharedPtr<IMessageBus, ESPMode::ThreadSafe> MessageBus = IMessagingModule::Get().GetDefaultBus();
26 Если (MessageBus.IsValid())
28   Вызывает MessageBus->OnShutdown().AddRaw(this, &FTargetDeviceServiceManager::HandleMessageBusShutdown)
29   Записывает в MessageBusPtr значение MessageBus
32 Вызывает LoadSettings()
33 Вызывает InitializeTargetPlatforms()
```

<a id="sym-967594"></a>

## FTargetDeviceServiceManager::~FTargetDeviceServiceManager

Source/Developer/TargetDeviceServices/Private/Services/TargetDeviceServiceManager.cpp, строка 37 · function

```
FTargetDeviceServiceManager::~FTargetDeviceServiceManager()
```

AST · строки 37–52

```
39 Вызывает ShutdownTargetPlatforms()
41 Объявляет — FScopeLock Lock(&CriticalSection);
43 Вызывает SaveSettings()
46 Объявляет — auto MessageBus = MessageBusPtr.Pin();
48 Если (MessageBus.IsValid())
50   Вызывает MessageBus->OnShutdown().RemoveAll(this)
```

<a id="sym-967595"></a>

## FTargetDeviceServiceManager::AddStartupService

Source/Developer/TargetDeviceServices/Private/Services/TargetDeviceServiceManager.cpp, строка 58 · function

```
bool FTargetDeviceServiceManager::AddStartupService(const FString & DeviceName)
```

AST · строки 58–66

```
60 Объявляет — FScopeLock Lock(&CriticalSection);
62 Вызывает StartupServices.Add(DeviceName, false)
64 Возвращает AddService(DeviceName).IsValid()
```

<a id="sym-967596"></a>

## FTargetDeviceServiceManager::GetServices

Source/Developer/TargetDeviceServices/Private/Services/TargetDeviceServiceManager.cpp, строка 69 · function

```
int32 FTargetDeviceServiceManager::GetServices(TArray<ITargetDeviceServicePtr> & OutServices)
```

AST · строки 69–77

```
71 Объявляет — FScopeLock Lock(&CriticalSection);
73 Вызывает DeviceServices.GenerateValueArray(OutServices)
76 Возвращает OutServices.Num()
```

<a id="sym-967597"></a>

## FTargetDeviceServiceManager::RemoveStartupService

Source/Developer/TargetDeviceServices/Private/Services/TargetDeviceServiceManager.cpp, строка 80 · function

```
void FTargetDeviceServiceManager::RemoveStartupService(const FString & DeviceName)
```

AST · строки 80–89

```
82 Объявляет — FScopeLock Lock(&CriticalSection);
84 Если (StartupServices.Remove(DeviceName) > 0)
86   Вызывает RemoveService(DeviceName)
```

<a id="sym-967598"></a>

## FTargetDeviceServiceManager::AddService

Source/Developer/TargetDeviceServices/Private/Services/TargetDeviceServiceManager.cpp, строка 95 · function

```
ITargetDeviceServicePtr FTargetDeviceServiceManager::AddService(const FString & DeviceName)
```

AST · строки 95–124

```
97 Объявляет — auto MessageBus = MessageBusPtr.Pin();
99 Если (!MessageBus.IsValid())
101   Возвращает nullptr
104 Объявляет — ITargetDeviceServicePtr DeviceService = DeviceServices.FindRef(DeviceName);
107 Если (!DeviceService.IsValid())
109   Записывает в DeviceService значение MakeShareable(new FTargetDeviceService(DeviceName, MessageBus.ToSharedRef()))
110   Вызывает DeviceServices.Add(DeviceName, DeviceService)
112   Вызывает ServiceAddedDelegate.Broadcast(DeviceService.ToSharedRef())
116 Объявляет — const bool* Shared = StartupServices.Find(DeviceName);
117 Если (Shared != nullptr)
119   Вызывает DeviceService->SetShared(*Shared)
120   Вызывает DeviceService->Start()
123 Возвращает DeviceService
```

<a id="sym-967599"></a>

## FTargetDeviceServiceManager::AddTargetDevice

Source/Developer/TargetDeviceServices/Private/Services/TargetDeviceServiceManager.cpp, строка 126 · function

```
bool FTargetDeviceServiceManager::AddTargetDevice(ITargetDevicePtr InDevice)
```

AST · строки 126–151

```
128 Объявляет — FScopeLock Lock(&CriticalSection);
130 Объявляет — auto MessageBus = MessageBusPtr.Pin();
132 Если (!MessageBus.IsValid())
134   Возвращает false
137 Объявляет — FString DeviceName = InDevice->GetName();
138 Объявляет — ITargetDeviceServicePtr DeviceService = AddService(DeviceName);
140 Если (DeviceService.IsValid())
142   Вызывает DeviceService->AddTargetDevice(InDevice)
144   Если (InDevice.IsValid() && InDevice->IsDefault())
146     Вызывает DeviceService->Start()
150 Возвращает true
```

<a id="sym-967600"></a>

## FTargetDeviceServiceManager::InitializeTargetPlatforms

Source/Developer/TargetDeviceServices/Private/Services/TargetDeviceServiceManager.cpp, строка 154 · function

```
void FTargetDeviceServiceManager::InitializeTargetPlatforms()
```

AST · строки 154–175

```
156 Вызывает ITargetPlatformControls::OnDeviceDiscovered().AddRaw(this, &FTargetDeviceServiceManager::HandleTargetPlatformDeviceDiscovered)
157 Вызывает ITargetPlatformControls::OnDeviceLost().AddRaw(this, &FTargetDeviceServiceManager::HandleTargetPlatformDeviceLost)
159 Перебор — for (ITargetPlatform* Platform : GetTargetPlatformManager()->GetTargetPlatforms())
162   Объявляет — TArray<ITargetDevicePtr> Devices;
163   Вызывает Platform->GetAllDevices(Devices)
165   Цикл — for (int32 DeviceIndex = 0; DeviceIndex < Devices.Num(); ++DeviceIndex)
167     Объявляет — ITargetDevicePtr& Device = Devices[DeviceIndex];
169     Если (Device.IsValid())
171       Вызывает AddTargetDevice(Device)
```

<a id="sym-967601"></a>

## FTargetDeviceServiceManager::LoadSettings

Source/Developer/TargetDeviceServices/Private/Services/TargetDeviceServiceManager.cpp, строка 178 · function

```
void FTargetDeviceServiceManager::LoadSettings()
```

AST · строки 178–237

```
180 Если (GConfig == nullptr)
182   Завершает вызов без значения
185 Объявляет — const FConfigSection* OwnedDevices = GConfig->GetSection(TEXT("TargetDeviceServices"), false, GEngineIni);
187 Если (OwnedDevices == nullptr)
189   Завершает вызов без значения
193 Цикл — for (FConfigSection::TConstIterator It(*OwnedDevices); It; ++It)
195   Если (It.Key() != TEXT("StartupServices"))
197     Переходит к следующей итерации — continue;
200   Объявляет — const FString& ServiceString = It.Value().GetValue();
203   Объявляет — FString DeviceName;
205   Если (!FParse::Value(*ServiceString, TEXT("DeviceName="), DeviceName))
207     Вызывает UE_LOGF(TargetDeviceServicesLog, Warning, "[TargetDeviceServices] failed to parse DeviceName in configuration setting: StartupServices=%ls", *ServiceString)
209     Переходит к следующей итерации — continue;
212   Если (DeviceServices.Contains(DeviceName))
214     Вызывает UE_LOGF(TargetDeviceServicesLog, Warning, "[TargetDeviceServices] duplicate entry for : StartupServices=%ls", *ServiceString)
216     Переходит к следующей итерации — continue;
220   Объявляет — bool Shared;
222   Если (FParse::Bool(*ServiceString, TEXT("Shared="), Shared))
224     Записывает в Shared значение false
227   Вызывает StartupServices.Add(DeviceName, Shared)
230   Объявляет — ITargetDeviceServicePtr DeviceService;
232   Если (!AddService(DeviceName).IsValid())
234     Вызывает UE_LOGF(TargetDeviceServicesLog, Warning, "[TargetDeviceServices] failed to create service for: StartupServices=%ls", *ServiceString)
```

<a id="sym-967602"></a>

## FTargetDeviceServiceManager::RemoveService

Source/Developer/TargetDeviceServices/Private/Services/TargetDeviceServiceManager.cpp, строка 240 · function

```
void FTargetDeviceServiceManager::RemoveService(const FString & DeviceName)
```

AST · строки 240–257

```
242 Объявляет — ITargetDeviceServicePtr DeviceService = DeviceServices.FindRef(DeviceName);
244 Если (!DeviceService.IsValid())
246   Завершает вызов без значения
249 Вызывает DeviceService->Stop()
252 Если (!StartupServices.Contains(DeviceName) && !DeviceService->GetDevice().IsValid())
254   Вызывает DeviceServices.Remove(DeviceName)
255   Вызывает ServiceRemovedDelegate.Broadcast(DeviceService.ToSharedRef())
```

<a id="sym-967603"></a>

## FTargetDeviceServiceManager::RemoveTargetDevice

Source/Developer/TargetDeviceServices/Private/Services/TargetDeviceServiceManager.cpp, строка 259 · function

```
void FTargetDeviceServiceManager::RemoveTargetDevice(ITargetDevicePtr InDevice)
```

AST · строки 259–277

```
261 Объявляет — FScopeLock Lock(&CriticalSection);
262 Объявляет — ITargetDeviceServicePtr DeviceService = DeviceServices.FindRef(InDevice->GetName());
264 Если (!DeviceService.IsValid())
266   Завершает вызов без значения
269 Вызывает DeviceService->RemoveTargetDevice(InDevice)
271 Если (DeviceService->NumTargetDevices() <= 0)
273   Вызывает RemoveService(InDevice->GetName())
276 Завершает вызов без значения
```

<a id="sym-967604"></a>

## FTargetDeviceServiceManager::SaveSettings

Source/Developer/TargetDeviceServices/Private/Services/TargetDeviceServiceManager.cpp, строка 280 · function

```
void FTargetDeviceServiceManager::SaveSettings()
```

AST · строки 280–323

```
282 Если (GConfig == nullptr)
284   Завершает вызов без значения
287 Вызывает GConfig->EmptySection(TEXT("TargetDeviceServices"), GEngineIni)
289 Объявляет — TArray<FString> ServiceStrings;
292 Цикл — for (TMap<FString, ITargetDeviceServicePtr>::TConstIterator It(DeviceServices); It; ++It)
294   Объявляет — const FString& DeviceName= It.Key();
295   Объявляет — const ITargetDeviceServicePtr& DeviceService = It.Value();
298   Объявляет — ITargetDevicePtr TargetDevice = DeviceService->GetDevice();
300   Если (TargetDevice.IsValid() && TargetDevice->IsDefault())
302     Переходит к следующей итерации — continue;
306   Объявляет — const bool* Shared = StartupServices.Find(DeviceName);
308   Если ((Shared != nullptr) || DeviceService->IsRunning())
311     Объявляет — FString ServiceString = FString::Printf(TEXT("DeviceName=\"%s\",Shared=%s"), *DeviceName, ((Shared != nullptr) && *Shared) ? TEXT("true") : TEXT("false") );
316     Вызывает ServiceStrings.Add(ServiceString)
321 Вызывает GConfig->SetArray(TEXT("TargetDeviceServices"), TEXT("StartupServices"), ServiceStrings, GEngineIni)
322 Вызывает GConfig->Flush(false, GEngineIni)
```

<a id="sym-967605"></a>

## FTargetDeviceServiceManager::ShutdownTargetPlatforms

Source/Developer/TargetDeviceServices/Private/Services/TargetDeviceServiceManager.cpp, строка 326 · function

```
void FTargetDeviceServiceManager::ShutdownTargetPlatforms()
```

AST · строки 326–330

```
328 Вызывает ITargetPlatformControls::OnDeviceDiscovered().RemoveAll(this)
329 Вызывает ITargetPlatformControls::OnDeviceLost().RemoveAll(this)
```

<a id="sym-967606"></a>

## FTargetDeviceServiceManager::HandleMessageBusShutdown

Source/Developer/TargetDeviceServices/Private/Services/TargetDeviceServiceManager.cpp, строка 336 · function

```
void FTargetDeviceServiceManager::HandleMessageBusShutdown()
```

Передаёт управление MessageBusPtr.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 336–339

```
338 Вызывает MessageBusPtr.Reset()
```

<a id="sym-967607"></a>

## FTargetDeviceServiceManager::HandleTargetPlatformDeviceDiscovered

Source/Developer/TargetDeviceServices/Private/Services/TargetDeviceServiceManager.cpp, строка 342 · function

```
void FTargetDeviceServiceManager::HandleTargetPlatformDeviceDiscovered(ITargetDeviceRef DiscoveredDevice)
```

Передаёт управление AddTargetDevice с аргументами DiscoveredDevice. Сам вызов записан как отдельная инструкция.

AST · строки 342–345

```
344 Вызывает AddTargetDevice(DiscoveredDevice)
```

<a id="sym-967608"></a>

## FTargetDeviceServiceManager::HandleTargetPlatformDeviceLost

Source/Developer/TargetDeviceServices/Private/Services/TargetDeviceServiceManager.cpp, строка 348 · function

```
void FTargetDeviceServiceManager::HandleTargetPlatformDeviceLost(ITargetDeviceRef LostDevice)
```

Передаёт управление RemoveTargetDevice с аргументами LostDevice. Сам вызов записан как отдельная инструкция.

AST · строки 348–351

```
350 Вызывает RemoveTargetDevice(LostDevice)
```

<a id="sym-967609"></a>

## FTargetDeviceServiceManager::FTargetDeviceServiceManager

Source/Developer/TargetDeviceServices/Private/Services/TargetDeviceServiceManager.h, строка 28 · prototype

```
FTargetDeviceServiceManager::FTargetDeviceServiceManager()
```

[Разбор связанной реализации](symbols-0968.md#sym-967593)

Комментарий исходника

```
Default constructor.
```

<a id="sym-967610"></a>

## FTargetDeviceServiceManager::~FTargetDeviceServiceManager

Source/Developer/TargetDeviceServices/Private/Services/TargetDeviceServiceManager.h, строка 31 · prototype

```
FTargetDeviceServiceManager::~FTargetDeviceServiceManager()
```

[Разбор связанной реализации](symbols-0968.md#sym-967594)

Комментарий исходника

```
Destructor.
```

<a id="sym-967611"></a>

## FTargetDeviceServiceManager::AddStartupService

Source/Developer/TargetDeviceServices/Private/Services/TargetDeviceServiceManager.h, строка 37 · prototype

```
bool FTargetDeviceServiceManager::AddStartupService(const FString & DeviceName)
```

[Разбор связанной реализации](symbols-0968.md#sym-967595)

<a id="sym-967612"></a>

## FTargetDeviceServiceManager::GetServices

Source/Developer/TargetDeviceServices/Private/Services/TargetDeviceServiceManager.h, строка 38 · prototype

```
int32 FTargetDeviceServiceManager::GetServices(TArray<TSharedPtr<ITargetDeviceService,ESPMode::ThreadSafe>> & OutServices)
```

Реализация для этой записи пока не установлена.

<a id="sym-967613"></a>

## FTargetDeviceServiceManager::RemoveStartupService

Source/Developer/TargetDeviceServices/Private/Services/TargetDeviceServiceManager.h, строка 39 · prototype

```
void FTargetDeviceServiceManager::RemoveStartupService(const FString & DeviceName)
```

[Разбор связанной реализации](symbols-0968.md#sym-967597)

<a id="sym-967614"></a>

## FTargetDeviceServiceManager::DECLARE_DERIVED_EVENT

Source/Developer/TargetDeviceServices/Private/Services/TargetDeviceServiceManager.h, строка 41 · prototype

```
FTargetDeviceServiceManager::DECLARE_DERIVED_EVENT(FTargetDeviceServiceManager,ITargetDeviceServiceManager::FOnTargetDeviceServiceAdded,FOnTargetDeviceServiceAdded)
```

[Одноимённые определения макроса](macros.md#macro-266)

<a id="sym-967615"></a>

## FTargetDeviceServiceManager::OnServiceAdded

Source/Developer/TargetDeviceServices/Private/Services/TargetDeviceServiceManager.h, строка 42 · function

```
FOnTargetDeviceServiceAdded & FTargetDeviceServiceManager::OnServiceAdded()
```

Границы Ctags · строки 42–45

```
44 Возвращает ServiceAddedDelegate
```

<a id="sym-967616"></a>

## FTargetDeviceServiceManager::DECLARE_DERIVED_EVENT

Source/Developer/TargetDeviceServices/Private/Services/TargetDeviceServiceManager.h, строка 47 · prototype

```
FTargetDeviceServiceManager::DECLARE_DERIVED_EVENT(FTargetDeviceServiceManager,ITargetDeviceServiceManager::FOnTargetDeviceServiceRemoved,FOnTargetDeviceServiceRemoved)
```

[Одноимённые определения макроса](macros.md#macro-266)

<a id="sym-967617"></a>

## FTargetDeviceServiceManager::OnServiceRemoved

Source/Developer/TargetDeviceServices/Private/Services/TargetDeviceServiceManager.h, строка 48 · function

```
FOnTargetDeviceServiceRemoved & FTargetDeviceServiceManager::OnServiceRemoved()
```

Границы Ctags · строки 48–51

```
50 Возвращает ServiceRemovedDelegate
```

<a id="sym-967618"></a>

## FTargetDeviceServiceManager::AddService

Source/Developer/TargetDeviceServices/Private/Services/TargetDeviceServiceManager.h, строка 61 · prototype

```
TSharedPtr<ITargetDeviceService,ESPMode::ThreadSafe> FTargetDeviceServiceManager::AddService(const FString & DeviceName)
```

Комментарий исходника

```
Adds a device service for the given device.

@param DeviceName The name to of the device to add.
@return the created or preexisting service, nullptr if creation failed.
```

<a id="sym-967619"></a>

## FTargetDeviceServiceManager::AddTargetDevice

Source/Developer/TargetDeviceServices/Private/Services/TargetDeviceServiceManager.h, строка 69 · prototype

```
bool FTargetDeviceServiceManager::AddTargetDevice(ITargetDevicePtr InDevice)
```

[Разбор связанной реализации](symbols-0968.md#sym-967599)

Комментарий исходника

```
Adds a target device, a device service will be created if needed.

@param InDevice The target device to add
@return true if the device was added to the device service, false if the service failed to create.
```

<a id="sym-967620"></a>

## FTargetDeviceServiceManager::InitializeTargetPlatforms

Source/Developer/TargetDeviceServices/Private/Services/TargetDeviceServiceManager.h, строка 76 · prototype

```
void FTargetDeviceServiceManager::InitializeTargetPlatforms()
```

[Разбор связанной реализации](symbols-0968.md#sym-967600)

Комментарий исходника

```
Initializes target platforms callbacks.

@see ShutdownTargetPlatforms
```

<a id="sym-967621"></a>

## FTargetDeviceServiceManager::LoadSettings

Source/Developer/TargetDeviceServices/Private/Services/TargetDeviceServiceManager.h, строка 83 · prototype

```
void FTargetDeviceServiceManager::LoadSettings()
```

[Разбор связанной реализации](symbols-0968.md#sym-967601)

Комментарий исходника

```
Loads all settings from disk.

@see SaveSettings
```

<a id="sym-967622"></a>

## FTargetDeviceServiceManager::RemoveService

Source/Developer/TargetDeviceServices/Private/Services/TargetDeviceServiceManager.h, строка 90 · prototype

```
void FTargetDeviceServiceManager::RemoveService(const FString & DeviceName)
```

[Разбор связанной реализации](symbols-0968.md#sym-967602)

Комментарий исходника

```
Removes the device service for the given target device.

@param DeviceName The name of the device to remove the service for.
```

<a id="sym-967623"></a>

## FTargetDeviceServiceManager::RemoveTargetDevice

Source/Developer/TargetDeviceServices/Private/Services/TargetDeviceServiceManager.h, строка 97 · prototype

```
void FTargetDeviceServiceManager::RemoveTargetDevice(ITargetDevicePtr InDevice)
```

[Разбор связанной реализации](symbols-0968.md#sym-967603)

Комментарий исходника

```
Removes the given target device, if that is the last target device in the device service the entire service is removed.

@param InDevice The target device to remove.
```

<a id="sym-967624"></a>

## FTargetDeviceServiceManager::SaveSettings

Source/Developer/TargetDeviceServices/Private/Services/TargetDeviceServiceManager.h, строка 104 · prototype

```
void FTargetDeviceServiceManager::SaveSettings()
```

[Разбор связанной реализации](symbols-0968.md#sym-967604)

Комментарий исходника

```
Saves all settings to disk.

@see LoadSettings
```

<a id="sym-967625"></a>

## FTargetDeviceServiceManager::ShutdownTargetPlatforms

Source/Developer/TargetDeviceServices/Private/Services/TargetDeviceServiceManager.h, строка 111 · prototype

```
void FTargetDeviceServiceManager::ShutdownTargetPlatforms()
```

[Разбор связанной реализации](symbols-0968.md#sym-967605)

Комментарий исходника

```
Shuts down target platforms callbacks.

@see InitializeTargetPlatforms
```

<a id="sym-967626"></a>

## FTargetDeviceServiceManager::HandleMessageBusShutdown

Source/Developer/TargetDeviceServices/Private/Services/TargetDeviceServiceManager.h, строка 116 · prototype

```
void FTargetDeviceServiceManager::HandleMessageBusShutdown()
```

[Разбор связанной реализации](symbols-0968.md#sym-967606)

Комментарий исходника

```
Callback for handling message bus shutdowns.
```

<a id="sym-967627"></a>

## FTargetDeviceServiceManager::HandleTargetPlatformDeviceDiscovered

Source/Developer/TargetDeviceServices/Private/Services/TargetDeviceServiceManager.h, строка 119 · prototype

```
void FTargetDeviceServiceManager::HandleTargetPlatformDeviceDiscovered(ITargetDeviceRef DiscoveredDevice)
```

[Разбор связанной реализации](symbols-0968.md#sym-967607)

Комментарий исходника

```
Callback for discovered target devices.
```

<a id="sym-967628"></a>

## FTargetDeviceServiceManager::HandleTargetPlatformDeviceLost

Source/Developer/TargetDeviceServices/Private/Services/TargetDeviceServiceManager.h, строка 122 · prototype

```
void FTargetDeviceServiceManager::HandleTargetPlatformDeviceLost(ITargetDeviceRef LostDevice)
```

[Разбор связанной реализации](symbols-0968.md#sym-967608)

Комментарий исходника

```
Callback for lost target devices.
```

<a id="sym-967629"></a>

## DEFINE_LOG_CATEGORY

Source/Developer/TargetDeviceServices/Private/TargetDeviceServicesModule.cpp, строка 13 · prototype

```
DEFINE_LOG_CATEGORY(TargetDeviceServicesLog)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-967630"></a>

## FTargetDeviceServicesModule::GetDeviceProxyManager

Source/Developer/TargetDeviceServices/Private/TargetDeviceServicesModule.cpp, строка 26 · function

```
TSharedRef<ITargetDeviceProxyManager> FTargetDeviceServicesModule::GetDeviceProxyManager()
```

AST · строки 26–34

```
28 Если (!DeviceProxyManagerSingleton.IsValid())
30   Записывает в DeviceProxyManagerSingleton значение MakeShareable(new FTargetDeviceProxyManager())
33 Возвращает DeviceProxyManagerSingleton.ToSharedRef()
```

<a id="sym-967631"></a>

## FTargetDeviceServicesModule::GetDeviceServiceManager

Source/Developer/TargetDeviceServices/Private/TargetDeviceServicesModule.cpp, строка 36 · function

```
TSharedRef<ITargetDeviceServiceManager> FTargetDeviceServicesModule::GetDeviceServiceManager()
```

AST · строки 36–44

```
38 Если (!DeviceServiceManagerSingleton.IsValid())
40   Записывает в DeviceServiceManagerSingleton значение MakeShareable(new FTargetDeviceServiceManager())
43 Возвращает DeviceServiceManagerSingleton.ToSharedRef()
```

<a id="sym-967632"></a>

## IMPLEMENT_MODULE

Source/Developer/TargetDeviceServices/Private/TargetDeviceServicesModule.cpp, строка 56 · prototype

```
IMPLEMENT_MODULE(FTargetDeviceServicesModule,TargetDeviceServices)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-967633"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Developer/TargetDeviceServices/Private/TargetDeviceServicesPrivate.h, строка 9 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(TargetDeviceServicesLog,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

Комментарий исходника

```
Declares the module's log category.
```

<a id="sym-967634"></a>

## ITargetDeviceProxy::CanMultiLaunch

Source/Developer/TargetDeviceServices/Public/ITargetDeviceProxy.h, строка 28 · prototype

```
const bool ITargetDeviceProxy::CanMultiLaunch() const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967635"></a>

## ITargetDeviceProxy::CanPowerOff

Source/Developer/TargetDeviceServices/Public/ITargetDeviceProxy.h, строка 35 · prototype

```
bool ITargetDeviceProxy::CanPowerOff() const
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967636"></a>

## ITargetDeviceProxy::CanPowerOn

Source/Developer/TargetDeviceServices/Public/ITargetDeviceProxy.h, строка 42 · prototype

```
bool ITargetDeviceProxy::CanPowerOn() const
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967637"></a>

## ITargetDeviceProxy::CanReboot

Source/Developer/TargetDeviceServices/Public/ITargetDeviceProxy.h, строка 49 · prototype

```
bool ITargetDeviceProxy::CanReboot() const
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967638"></a>

## ITargetDeviceProxy::CanSupportVariants

Source/Developer/TargetDeviceServices/Public/ITargetDeviceProxy.h, строка 56 · prototype

```
bool ITargetDeviceProxy::CanSupportVariants() const
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967639"></a>

## ITargetDeviceProxy::GetNumVariants

Source/Developer/TargetDeviceServices/Public/ITargetDeviceProxy.h, строка 63 · prototype

```
int32 ITargetDeviceProxy::GetNumVariants() const
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967640"></a>

## ITargetDeviceProxy::GetVariants

Source/Developer/TargetDeviceServices/Public/ITargetDeviceProxy.h, строка 71 · prototype

```
int32 ITargetDeviceProxy::GetVariants(TArray<FName> & OutVariants) const
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967641"></a>

## ITargetDeviceProxy::HasVariant

Source/Developer/TargetDeviceServices/Public/ITargetDeviceProxy.h, строка 79 · prototype

```
bool ITargetDeviceProxy::HasVariant(FName InVariant) const
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967642"></a>

## ITargetDeviceProxy::GetTargetDeviceVariant

Source/Developer/TargetDeviceServices/Public/ITargetDeviceProxy.h, строка 87 · prototype

```
FName ITargetDeviceProxy::GetTargetDeviceVariant(const FString & InDeviceId) const
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967643"></a>

## ITargetDeviceProxy::HasDeviceId

Source/Developer/TargetDeviceServices/Public/ITargetDeviceProxy.h, строка 95 · prototype

```
bool ITargetDeviceProxy::HasDeviceId(const FString & InDeviceId) const
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967644"></a>

## ITargetDeviceProxy::GetTargetDeviceId

Source/Developer/TargetDeviceServices/Public/ITargetDeviceProxy.h, строка 103 · prototype

```
const FString ITargetDeviceProxy::GetTargetDeviceId(FName InVariant) const
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967645"></a>

## ITargetDeviceProxy::GetTargetDeviceIds

Source/Developer/TargetDeviceServices/Public/ITargetDeviceProxy.h, строка 111 · prototype

```
const TSet<FString> & ITargetDeviceProxy::GetTargetDeviceIds(FName InVariant) const
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967646"></a>

## ITargetDeviceProxy::HasTargetPlatform

Source/Developer/TargetDeviceServices/Public/ITargetDeviceProxy.h, строка 119 · prototype

```
bool ITargetDeviceProxy::HasTargetPlatform(FName InTargetPlatformId) const
```

Явное объявление · строки 119–119

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967647"></a>

## ITargetDeviceProxy::GetTargetPlatformName

Source/Developer/TargetDeviceServices/Public/ITargetDeviceProxy.h, строка 127 · prototype

```
FString ITargetDeviceProxy::GetTargetPlatformName(FName InVariant) const
```

Явное объявление · строки 127–127

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967648"></a>

## ITargetDeviceProxy::GetTargetPlatformId

Source/Developer/TargetDeviceServices/Public/ITargetDeviceProxy.h, строка 135 · prototype

```
FName ITargetDeviceProxy::GetTargetPlatformId(FName InVariant) const
```

Явное объявление · строки 135–135

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967649"></a>

## ITargetDeviceProxy::GetVanillaPlatformId

Source/Developer/TargetDeviceServices/Public/ITargetDeviceProxy.h, строка 143 · prototype

```
FName ITargetDeviceProxy::GetVanillaPlatformId(FName InVariant) const
```

Явное объявление · строки 143–143

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967650"></a>

## ITargetDeviceProxy::GetPlatformDisplayName

Source/Developer/TargetDeviceServices/Public/ITargetDeviceProxy.h, строка 151 · prototype

```
FText ITargetDeviceProxy::GetPlatformDisplayName(FName InVariant) const
```

Явное объявление · строки 151–151

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967651"></a>

## ITargetDeviceProxy::GetHostName

Source/Developer/TargetDeviceServices/Public/ITargetDeviceProxy.h, строка 158 · prototype

```
const FString & ITargetDeviceProxy::GetHostName() const
```

Явное объявление · строки 158–158

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967652"></a>

## ITargetDeviceProxy::GetHostUser

Source/Developer/TargetDeviceServices/Public/ITargetDeviceProxy.h, строка 165 · prototype

```
const FString & ITargetDeviceProxy::GetHostUser() const
```

Явное объявление · строки 165–165

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967653"></a>

## ITargetDeviceProxy::GetDeviceUser

Source/Developer/TargetDeviceServices/Public/ITargetDeviceProxy.h, строка 172 · prototype

```
const FString & ITargetDeviceProxy::GetDeviceUser() const
```

Явное объявление · строки 172–172

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967654"></a>

## ITargetDeviceProxy::GetDeviceUserPassword

Source/Developer/TargetDeviceServices/Public/ITargetDeviceProxy.h, строка 179 · prototype

```
const FString & ITargetDeviceProxy::GetDeviceUserPassword() const
```

Явное объявление · строки 179–179

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967655"></a>

## ITargetDeviceProxy::GetMake

Source/Developer/TargetDeviceServices/Public/ITargetDeviceProxy.h, строка 186 · prototype

```
const FString & ITargetDeviceProxy::GetMake() const
```

Явное объявление · строки 186–186

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967656"></a>

## ITargetDeviceProxy::GetModel

Source/Developer/TargetDeviceServices/Public/ITargetDeviceProxy.h, строка 193 · prototype

```
const FString & ITargetDeviceProxy::GetModel() const
```

Явное объявление · строки 193–193

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967657"></a>

## ITargetDeviceProxy::GetName

Source/Developer/TargetDeviceServices/Public/ITargetDeviceProxy.h, строка 200 · prototype

```
const FString & ITargetDeviceProxy::GetName() const
```

Явное объявление · строки 200–200

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967658"></a>

## ITargetDeviceProxy::GetType

Source/Developer/TargetDeviceServices/Public/ITargetDeviceProxy.h, строка 207 · prototype

```
const FString & ITargetDeviceProxy::GetType() const
```

Явное объявление · строки 207–207

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967659"></a>

## ITargetDeviceProxy::GetOSVersion

Source/Developer/TargetDeviceServices/Public/ITargetDeviceProxy.h, строка 214 · prototype

```
const FString & ITargetDeviceProxy::GetOSVersion() const
```

Явное объявление · строки 214–214

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967660"></a>

## ITargetDeviceProxy::GetArchitecture

Source/Developer/TargetDeviceServices/Public/ITargetDeviceProxy.h, строка 221 · function

```
FStringView ITargetDeviceProxy::GetArchitecture() const
```

AST · строки 221–224

```
223 Возвращает {}
```

<a id="sym-967661"></a>

## ITargetDeviceProxy::GetConnectionType

Source/Developer/TargetDeviceServices/Public/ITargetDeviceProxy.h, строка 231 · prototype

```
const FString & ITargetDeviceProxy::GetConnectionType() const
```

Явное объявление · строки 231–231

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967662"></a>

## ITargetDeviceProxy::IsConnected

Source/Developer/TargetDeviceServices/Public/ITargetDeviceProxy.h, строка 238 · prototype

```
bool ITargetDeviceProxy::IsConnected() const
```

Явное объявление · строки 238–238

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967663"></a>

## ITargetDeviceProxy::IsAuthorized

Source/Developer/TargetDeviceServices/Public/ITargetDeviceProxy.h, строка 245 · prototype

```
bool ITargetDeviceProxy::IsAuthorized() const
```

Явное объявление · строки 245–245

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967664"></a>

## ITargetDeviceProxy::IsShared

Source/Developer/TargetDeviceServices/Public/ITargetDeviceProxy.h, строка 252 · prototype

```
bool ITargetDeviceProxy::IsShared() const
```

Явное объявление · строки 252–252

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967665"></a>

## ITargetDeviceProxy::IsSimulated

Source/Developer/TargetDeviceServices/Public/ITargetDeviceProxy.h, строка 259 · prototype

```
bool ITargetDeviceProxy::IsSimulated() const
```

Явное объявление · строки 259–259

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967666"></a>

## ITargetDeviceProxy::TerminateLaunchedProcess

Source/Developer/TargetDeviceServices/Public/ITargetDeviceProxy.h, строка 267 · prototype

```
bool ITargetDeviceProxy::TerminateLaunchedProcess(FName InVariant,const FString & ProcessIdentifier)
```

Явное объявление · строки 267–267

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967667"></a>

## ITargetDeviceProxy::IsAggregated

Source/Developer/TargetDeviceServices/Public/ITargetDeviceProxy.h, строка 274 · function

```
bool ITargetDeviceProxy::IsAggregated() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 274–274

```
274 Возвращает false
```

<a id="sym-967668"></a>

## ITargetDeviceProxy::PowerOff

Source/Developer/TargetDeviceServices/Public/ITargetDeviceProxy.h, строка 285 · prototype

```
void ITargetDeviceProxy::PowerOff(bool Force)
```

Явное объявление · строки 285–285

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967669"></a>

## ITargetDeviceProxy::PowerOn

Source/Developer/TargetDeviceServices/Public/ITargetDeviceProxy.h, строка 292 · prototype

```
void ITargetDeviceProxy::PowerOn()
```

Явное объявление · строки 292–292

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967670"></a>

## ITargetDeviceProxy::Reboot

Source/Developer/TargetDeviceServices/Public/ITargetDeviceProxy.h, строка 299 · prototype

```
void ITargetDeviceProxy::Reboot()
```

Явное объявление · строки 299–299

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967671"></a>

## ITargetDeviceProxy::~ITargetDeviceProxy

Source/Developer/TargetDeviceServices/Public/ITargetDeviceProxy.h, строка 304 · prototype

```
ITargetDeviceProxy::~ITargetDeviceProxy()
```

Явное объявление · строки 304–304

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-967672"></a>

## ITargetDeviceProxyManager::FindOrAddProxy

Source/Developer/TargetDeviceServices/Public/ITargetDeviceProxyManager.h, строка 29 · prototype

```
TSharedRef<ITargetDeviceProxy> ITargetDeviceProxyManager::FindOrAddProxy(const FString & Name)
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967673"></a>

## ITargetDeviceProxyManager::FindProxy

Source/Developer/TargetDeviceServices/Public/ITargetDeviceProxyManager.h, строка 38 · prototype

```
TSharedPtr<ITargetDeviceProxy> ITargetDeviceProxyManager::FindProxy(const FString & Name)
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967674"></a>

## ITargetDeviceProxyManager::FindProxyDeviceForTargetDevice

Source/Developer/TargetDeviceServices/Public/ITargetDeviceProxyManager.h, строка 47 · prototype

```
TSharedPtr<ITargetDeviceProxy> ITargetDeviceProxyManager::FindProxyDeviceForTargetDevice(const FString & DeviceId)
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967675"></a>

## ITargetDeviceProxyManager::GetProxies

Source/Developer/TargetDeviceServices/Public/ITargetDeviceProxyManager.h, строка 57 · prototype

```
void ITargetDeviceProxyManager::GetProxies(FName TargetPlatformName,bool IncludeUnshared,TArray<TSharedPtr<ITargetDeviceProxy>> & OutProxies)
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967676"></a>

## ITargetDeviceProxyManager::GetAllProxies

Source/Developer/TargetDeviceServices/Public/ITargetDeviceProxyManager.h, строка 66 · prototype

```
void ITargetDeviceProxyManager::GetAllProxies(FName TargetPlatformName,TArray<TSharedPtr<ITargetDeviceProxy>> & OutProxies)
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967677"></a>

## ITargetDeviceProxyManager::DECLARE_EVENT_OneParam

Source/Developer/TargetDeviceServices/Public/ITargetDeviceProxyManager.h, строка 75 · prototype

```
ITargetDeviceProxyManager::DECLARE_EVENT_OneParam(ITargetDeviceServiceManager,FOnTargetDeviceProxyAdded,const TSharedRef<ITargetDeviceProxy> &)
```

Явное объявление · строки 75–75

```
Объявляет событие. Аргументы объявления — (ITargetDeviceServiceManager,FOnTargetDeviceProxyAdded,const TSharedRef<ITargetDeviceProxy> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-967678"></a>

## ITargetDeviceProxyManager::OnProxyAdded

Source/Developer/TargetDeviceServices/Public/ITargetDeviceProxyManager.h, строка 76 · prototype

```
FOnTargetDeviceProxyAdded & ITargetDeviceProxyManager::OnProxyAdded()
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967679"></a>

## ITargetDeviceProxyManager::DECLARE_EVENT_OneParam

Source/Developer/TargetDeviceServices/Public/ITargetDeviceProxyManager.h, строка 83 · prototype

```
ITargetDeviceProxyManager::DECLARE_EVENT_OneParam(ITargetDeviceServiceManager,FOnTargetDeviceProxyRemoved,const TSharedRef<ITargetDeviceProxy> &)
```

Явное объявление · строки 83–83

```
Объявляет событие. Аргументы объявления — (ITargetDeviceServiceManager,FOnTargetDeviceProxyRemoved,const TSharedRef<ITargetDeviceProxy> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-967680"></a>

## ITargetDeviceProxyManager::OnProxyRemoved

Source/Developer/TargetDeviceServices/Public/ITargetDeviceProxyManager.h, строка 84 · prototype

```
FOnTargetDeviceProxyRemoved & ITargetDeviceProxyManager::OnProxyRemoved()
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967681"></a>

## ITargetDeviceProxyManager::~ITargetDeviceProxyManager

Source/Developer/TargetDeviceServices/Public/ITargetDeviceProxyManager.h, строка 89 · prototype

```
ITargetDeviceProxyManager::~ITargetDeviceProxyManager()
```

Явное объявление · строки 89–89

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-967682"></a>

## ITargetDeviceService::AddTargetDevice

Source/Developer/TargetDeviceServices/Public/ITargetDeviceService.h, строка 40 · prototype

```
void ITargetDeviceService::AddTargetDevice(TSharedPtr<ITargetDevice,ESPMode::ThreadSafe> InDevice)
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967683"></a>

## ITargetDeviceService::CanStart

Source/Developer/TargetDeviceServices/Public/ITargetDeviceService.h, строка 50 · prototype

```
bool ITargetDeviceService::CanStart(FName InFlavor=NAME_None) const
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967684"></a>

## ITargetDeviceService::GetClaimHost

Source/Developer/TargetDeviceServices/Public/ITargetDeviceService.h, строка 57 · prototype

```
const FString & ITargetDeviceService::GetClaimHost()
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967685"></a>

## ITargetDeviceService::GetClaimUser

Source/Developer/TargetDeviceServices/Public/ITargetDeviceService.h, строка 64 · prototype

```
const FString & ITargetDeviceService::GetClaimUser()
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967686"></a>

## ITargetDeviceService::GetDevice

Source/Developer/TargetDeviceServices/Public/ITargetDeviceService.h, строка 71 · prototype

```
TSharedPtr<ITargetDevice,ESPMode::ThreadSafe> ITargetDeviceService::GetDevice(FName InFlavor=NAME_None) const
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967687"></a>

## ITargetDeviceService::GetDeviceName

Source/Developer/TargetDeviceServices/Public/ITargetDeviceService.h, строка 78 · prototype

```
FString ITargetDeviceService::GetDeviceName() const
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967688"></a>

## ITargetDeviceService::GetDevicePlatformName

Source/Developer/TargetDeviceServices/Public/ITargetDeviceService.h, строка 85 · prototype

```
FName ITargetDeviceService::GetDevicePlatformName() const
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967689"></a>

## ITargetDeviceService::GetDevicePlatformDisplayName

Source/Developer/TargetDeviceServices/Public/ITargetDeviceService.h, строка 92 · prototype

```
FString ITargetDeviceService::GetDevicePlatformDisplayName() const
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967690"></a>

## ITargetDeviceService::IsRunning

Source/Developer/TargetDeviceServices/Public/ITargetDeviceService.h, строка 99 · prototype

```
bool ITargetDeviceService::IsRunning() const
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967691"></a>

## ITargetDeviceService::IsShared

Source/Developer/TargetDeviceServices/Public/ITargetDeviceService.h, строка 110 · prototype

```
bool ITargetDeviceService::IsShared() const
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967692"></a>

## ITargetDeviceService::NumTargetDevices

Source/Developer/TargetDeviceServices/Public/ITargetDeviceService.h, строка 117 · prototype

```
int32 ITargetDeviceService::NumTargetDevices()
```

Явное объявление · строки 117–117

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967693"></a>

## ITargetDeviceService::RemoveTargetDevice

Source/Developer/TargetDeviceServices/Public/ITargetDeviceService.h, строка 124 · prototype

```
void ITargetDeviceService::RemoveTargetDevice(TSharedPtr<ITargetDevice,ESPMode::ThreadSafe> InDevice)
```

Явное объявление · строки 124–124

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967694"></a>

## ITargetDeviceService::SetShared

Source/Developer/TargetDeviceServices/Public/ITargetDeviceService.h, строка 135 · prototype

```
void ITargetDeviceService::SetShared(bool InShared)
```

Явное объявление · строки 135–135

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967695"></a>

## ITargetDeviceService::Start

Source/Developer/TargetDeviceServices/Public/ITargetDeviceService.h, строка 143 · prototype

```
bool ITargetDeviceService::Start()
```

Явное объявление · строки 143–143

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967696"></a>

## ITargetDeviceService::Stop

Source/Developer/TargetDeviceServices/Public/ITargetDeviceService.h, строка 150 · prototype

```
void ITargetDeviceService::Stop()
```

Явное объявление · строки 150–150

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967697"></a>

## ITargetDeviceService::~ITargetDeviceService

Source/Developer/TargetDeviceServices/Public/ITargetDeviceService.h, строка 155 · prototype

```
ITargetDeviceService::~ITargetDeviceService()
```

Явное объявление · строки 155–155

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-967698"></a>

## ITargetDeviceServiceManager::AddStartupService

Source/Developer/TargetDeviceServices/Public/ITargetDeviceServiceManager.h, строка 32 · prototype

```
bool ITargetDeviceServiceManager::AddStartupService(const FString & DeviceName)
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967699"></a>

## ITargetDeviceServiceManager::GetServices

Source/Developer/TargetDeviceServices/Public/ITargetDeviceServiceManager.h, строка 40 · prototype

```
int32 ITargetDeviceServiceManager::GetServices(TArray<TSharedPtr<ITargetDeviceService,ESPMode::ThreadSafe>> & OutServices)
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967700"></a>

## ITargetDeviceServiceManager::RemoveStartupService

Source/Developer/TargetDeviceServices/Public/ITargetDeviceServiceManager.h, строка 48 · prototype

```
void ITargetDeviceServiceManager::RemoveStartupService(const FString & DeviceName)
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967701"></a>

## ITargetDeviceServiceManager::DECLARE_EVENT_OneParam

Source/Developer/TargetDeviceServices/Public/ITargetDeviceServiceManager.h, строка 57 · prototype

```
ITargetDeviceServiceManager::DECLARE_EVENT_OneParam(ITargetDeviceServiceManager,FOnTargetDeviceServiceAdded,const ITargetDeviceServiceRef &)
```

Явное объявление · строки 57–57

```
Объявляет событие. Аргументы объявления — (ITargetDeviceServiceManager,FOnTargetDeviceServiceAdded,const ITargetDeviceServiceRef &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-967702"></a>

## ITargetDeviceServiceManager::OnServiceAdded

Source/Developer/TargetDeviceServices/Public/ITargetDeviceServiceManager.h, строка 58 · prototype

```
FOnTargetDeviceServiceAdded & ITargetDeviceServiceManager::OnServiceAdded()
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967703"></a>

## ITargetDeviceServiceManager::DECLARE_EVENT_OneParam

Source/Developer/TargetDeviceServices/Public/ITargetDeviceServiceManager.h, строка 65 · prototype

```
ITargetDeviceServiceManager::DECLARE_EVENT_OneParam(ITargetDeviceServiceManager,FOnTargetDeviceServiceRemoved,const ITargetDeviceServiceRef &)
```

Явное объявление · строки 65–65

```
Объявляет событие. Аргументы объявления — (ITargetDeviceServiceManager,FOnTargetDeviceServiceRemoved,const ITargetDeviceServiceRef &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-967704"></a>

## ITargetDeviceServiceManager::OnServiceRemoved

Source/Developer/TargetDeviceServices/Public/ITargetDeviceServiceManager.h, строка 66 · prototype

```
FOnTargetDeviceServiceRemoved & ITargetDeviceServiceManager::OnServiceRemoved()
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967705"></a>

## ITargetDeviceServiceManager::~ITargetDeviceServiceManager

Source/Developer/TargetDeviceServices/Public/ITargetDeviceServiceManager.h, строка 71 · prototype

```
ITargetDeviceServiceManager::~ITargetDeviceServiceManager()
```

Явное объявление · строки 71–71

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-967706"></a>

## ITargetDeviceServicesModule::GetDeviceProxyManager

Source/Developer/TargetDeviceServices/Public/ITargetDeviceServicesModule.h, строка 24 · prototype

```
TSharedRef<ITargetDeviceProxyManager> ITargetDeviceServicesModule::GetDeviceProxyManager()
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967707"></a>

## ITargetDeviceServicesModule::GetDeviceServiceManager

Source/Developer/TargetDeviceServices/Public/ITargetDeviceServicesModule.h, строка 32 · prototype

```
TSharedRef<ITargetDeviceServiceManager> ITargetDeviceServicesModule::GetDeviceServiceManager()
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-967708"></a>

## ITargetDeviceServicesModule::~ITargetDeviceServicesModule

Source/Developer/TargetDeviceServices/Public/ITargetDeviceServicesModule.h, строка 37 · prototype

```
ITargetDeviceServicesModule::~ITargetDeviceServicesModule()
```

Явное объявление · строки 37–37

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-967709"></a>

## FTargetDeviceServiceTerminateLaunchedProcess::GENERATED_USTRUCT_BODY

Source/Developer/TargetDeviceServices/Public/TargetDeviceServiceMessages.h, строка 27 · prototype

```
FTargetDeviceServiceTerminateLaunchedProcess::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-967710"></a>

## FTargetDeviceServiceTerminateLaunchedProcess::FTargetDeviceServiceTerminateLaunchedProcess

Source/Developer/TargetDeviceServices/Public/TargetDeviceServiceMessages.h, строка 45 · function

```
FTargetDeviceServiceTerminateLaunchedProcess::FTargetDeviceServiceTerminateLaunchedProcess()
```

AST · строки 45–45

```
45 Пустое тело функции.
```

<a id="sym-967711"></a>

## FTargetDeviceServiceTerminateLaunchedProcess::FTargetDeviceServiceTerminateLaunchedProcess

Source/Developer/TargetDeviceServices/Public/TargetDeviceServiceMessages.h, строка 48 · function

```
FTargetDeviceServiceTerminateLaunchedProcess::FTargetDeviceServiceTerminateLaunchedProcess(FName InVariant,const FString & InAppId)
```

AST · строки 48–51

```
49 Инициализирует — : Variant(InVariant) , AppID(InAppId)
51 Пустое тело функции.
```

<a id="sym-967712"></a>

## FTargetDeviceClaimDenied::GENERATED_USTRUCT_BODY

Source/Developer/TargetDeviceServices/Public/TargetDeviceServiceMessages.h, строка 67 · prototype

```
FTargetDeviceClaimDenied::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-967713"></a>

## FTargetDeviceClaimDenied::FTargetDeviceClaimDenied

Source/Developer/TargetDeviceServices/Public/TargetDeviceServiceMessages.h, строка 83 · function

```
FTargetDeviceClaimDenied::FTargetDeviceClaimDenied()
```

AST · строки 83–83

```
83 Пустое тело функции.
```

<a id="sym-967714"></a>

## FTargetDeviceClaimDenied::FTargetDeviceClaimDenied

Source/Developer/TargetDeviceServices/Public/TargetDeviceServiceMessages.h, строка 86 · function

```
FTargetDeviceClaimDenied::FTargetDeviceClaimDenied(const FString & InDeviceName,const FString & InHostName,const FString & InHostUser)
```

AST · строки 86–90

```
87 Инициализирует — : DeviceName(InDeviceName) , HostName(InHostName) , HostUser(InHostUser)
90 Пустое тело функции.
```

<a id="sym-967715"></a>

## FTargetDeviceClaimed::GENERATED_USTRUCT_BODY

Source/Developer/TargetDeviceServices/Public/TargetDeviceServiceMessages.h, строка 103 · prototype

```
FTargetDeviceClaimed::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-967716"></a>

## FTargetDeviceClaimed::FTargetDeviceClaimed

Source/Developer/TargetDeviceServices/Public/TargetDeviceServiceMessages.h, строка 119 · function

```
FTargetDeviceClaimed::FTargetDeviceClaimed()
```

AST · строки 119–119

```
119 Пустое тело функции.
```

<a id="sym-967717"></a>

## FTargetDeviceClaimed::FTargetDeviceClaimed

Source/Developer/TargetDeviceServices/Public/TargetDeviceServiceMessages.h, строка 122 · function

```
FTargetDeviceClaimed::FTargetDeviceClaimed(const FString & InDeviceName,const FString & InHostName,const FString & InHostUser)
```

AST · строки 122–126

```
123 Инициализирует — : DeviceName(InDeviceName) , HostName(InHostName) , HostUser(InHostUser)
126 Пустое тело функции.
```

<a id="sym-967718"></a>

## FTargetDeviceUnclaimed::GENERATED_USTRUCT_BODY

Source/Developer/TargetDeviceServices/Public/TargetDeviceServiceMessages.h, строка 138 · prototype

```
FTargetDeviceUnclaimed::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-967719"></a>

## FTargetDeviceUnclaimed::FTargetDeviceUnclaimed

Source/Developer/TargetDeviceServices/Public/TargetDeviceServiceMessages.h, строка 154 · function

```
FTargetDeviceUnclaimed::FTargetDeviceUnclaimed()
```

AST · строки 154–154

```
154 Пустое тело функции.
```

<a id="sym-967720"></a>

## FTargetDeviceUnclaimed::FTargetDeviceUnclaimed

Source/Developer/TargetDeviceServices/Public/TargetDeviceServiceMessages.h, строка 157 · function

```
FTargetDeviceUnclaimed::FTargetDeviceUnclaimed(const FString & InDeviceName,const FString & InHostName,const FString & InHostUser)
```

AST · строки 157–161

```
158 Инициализирует — : DeviceName(InDeviceName) , HostName(InHostName) , HostUser(InHostUser)
161 Пустое тело функции.
```

<a id="sym-967721"></a>

## FTargetDeviceServicePing::GENERATED_USTRUCT_BODY

Source/Developer/TargetDeviceServices/Public/TargetDeviceServiceMessages.h, строка 174 · prototype

```
FTargetDeviceServicePing::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-967722"></a>

## FTargetDeviceServicePing::FTargetDeviceServicePing

Source/Developer/TargetDeviceServices/Public/TargetDeviceServiceMessages.h, строка 182 · function

```
FTargetDeviceServicePing::FTargetDeviceServicePing()
```

AST · строки 182–182

```
182 Пустое тело функции.
```

<a id="sym-967723"></a>

## FTargetDeviceServicePing::FTargetDeviceServicePing

Source/Developer/TargetDeviceServices/Public/TargetDeviceServiceMessages.h, строка 185 · function

```
FTargetDeviceServicePing::FTargetDeviceServicePing(const FString & InHostUser)
```

AST · строки 185–187

```
186 Инициализирует — : HostUser(InHostUser)
187 Пустое тело функции.
```

<a id="sym-967724"></a>

## FTargetDeviceVariant::GENERATED_USTRUCT_BODY

Source/Developer/TargetDeviceServices/Public/TargetDeviceServiceMessages.h, строка 197 · prototype

```
FTargetDeviceVariant::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-967725"></a>

## FTargetDeviceServicePong::GENERATED_USTRUCT_BODY

Source/Developer/TargetDeviceServices/Public/TargetDeviceServiceMessages.h, строка 225 · prototype

```
FTargetDeviceServicePong::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-967726"></a>

## FTargetDeviceServicePowerOff::GENERATED_USTRUCT_BODY

Source/Developer/TargetDeviceServices/Public/TargetDeviceServiceMessages.h, строка 334 · prototype

```
FTargetDeviceServicePowerOff::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-967727"></a>

## FTargetDeviceServicePowerOff::FTargetDeviceServicePowerOff

Source/Developer/TargetDeviceServices/Public/TargetDeviceServiceMessages.h, строка 350 · function

```
FTargetDeviceServicePowerOff::FTargetDeviceServicePowerOff()
```

AST · строки 350–350

```
350 Инициализирует — : Force(false)
350 Пустое тело функции.
```

<a id="sym-967728"></a>

## FTargetDeviceServicePowerOff::FTargetDeviceServicePowerOff

Source/Developer/TargetDeviceServices/Public/TargetDeviceServiceMessages.h, строка 353 · function

```
FTargetDeviceServicePowerOff::FTargetDeviceServicePowerOff(const FString & InOperator,bool InForce)
```

AST · строки 353–356

```
354 Инициализирует — : Force(InForce) , Operator(InOperator)
356 Пустое тело функции.
```

<a id="sym-967729"></a>

## FTargetDeviceServicePowerOn::GENERATED_USTRUCT_BODY

Source/Developer/TargetDeviceServices/Public/TargetDeviceServiceMessages.h, строка 366 · prototype

```
FTargetDeviceServicePowerOn::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-967730"></a>

## FTargetDeviceServicePowerOn::FTargetDeviceServicePowerOn

Source/Developer/TargetDeviceServices/Public/TargetDeviceServiceMessages.h, строка 374 · function

```
FTargetDeviceServicePowerOn::FTargetDeviceServicePowerOn()
```

AST · строки 374–374

```
374 Пустое тело функции.
```

<a id="sym-967731"></a>

## FTargetDeviceServicePowerOn::FTargetDeviceServicePowerOn

Source/Developer/TargetDeviceServices/Public/TargetDeviceServiceMessages.h, строка 377 · function

```
FTargetDeviceServicePowerOn::FTargetDeviceServicePowerOn(const FString & InOperator)
```

AST · строки 377–379

```
378 Инициализирует — : Operator(InOperator)
379 Пустое тело функции.
```

<a id="sym-967732"></a>

## FTargetDeviceServiceReboot::GENERATED_USTRUCT_BODY

Source/Developer/TargetDeviceServices/Public/TargetDeviceServiceMessages.h, строка 389 · prototype

```
FTargetDeviceServiceReboot::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-967733"></a>

## FTargetDeviceServiceReboot::FTargetDeviceServiceReboot

Source/Developer/TargetDeviceServices/Public/TargetDeviceServiceMessages.h, строка 397 · function

```
FTargetDeviceServiceReboot::FTargetDeviceServiceReboot()
```

AST · строки 397–397

```
397 Пустое тело функции.
```

<a id="sym-967734"></a>

## FTargetDeviceServiceReboot::FTargetDeviceServiceReboot

Source/Developer/TargetDeviceServices/Public/TargetDeviceServiceMessages.h, строка 400 · function

```
FTargetDeviceServiceReboot::FTargetDeviceServiceReboot(const FString & InOperator)
```

AST · строки 400–402

```
401 Инициализирует — : Operator(InOperator)
402 Пустое тело функции.
```

<a id="sym-967735"></a>

## FDeviceBrowserDefaultPlatformWidgetCreator::IsAddDeviceInputValid

Source/Developer/TargetPlatform/Private/DeviceBrowserDefaultPlatformWidgetCreator.cpp, строка 18 · function

```
bool FDeviceBrowserDefaultPlatformWidgetCreator::IsAddDeviceInputValid(const FString & InPlatformName,const TSharedPtr<SWidget> & UserData)
```

AST · строки 18–47

```
20 Объявляет — SDeviceBrowserDefaultPlatformAddWidget& CustomWidget = static_cast<SDeviceBrowserDefaultPlatformAddWidget&>(*UserData);
22 Объявляет — ITargetPlatform* Platform = GetTargetPlatformManager()->FindTargetPlatform(*InPlatformName);
23 Вызывает check(Platform)
25 Объявляет — FString TextCheck = CustomWidget.DeviceIdTextBox->GetText().ToString();
26 Вызывает TextCheck.TrimStartAndEndInline()
28 Если (!TextCheck.IsEmpty())
30   Если (Platform->RequiresUserCredentials() != EPlatformAuthentication::Always)
32     Возвращает true
36   Записывает в TextCheck значение CustomWidget.UserNameTextBox->GetText().ToString()
37   Вызывает TextCheck.TrimStartAndEndInline()
39   Если (!TextCheck.IsEmpty())
42     Возвращает !CustomWidget.UserPasswordTextBox->GetText().ToString().IsEmpty()
46 Возвращает false
```

<a id="sym-967736"></a>

## FDeviceBrowserDefaultPlatformWidgetCreator::AddDevice

Source/Developer/TargetPlatform/Private/DeviceBrowserDefaultPlatformWidgetCreator.cpp, строка 49 · function

```
void FDeviceBrowserDefaultPlatformWidgetCreator::AddDevice(const FString & InPlatformName,const TSharedPtr<SWidget> & UserData)
```

AST · строки 49–72

```
51 Объявляет — SDeviceBrowserDefaultPlatformAddWidget& CustomWidget = static_cast<SDeviceBrowserDefaultPlatformAddWidget&>(*UserData);
53 Объявляет — ITargetPlatform* Platform = GetTargetPlatformManager()->FindTargetPlatform(*InPlatformName);
54 Вызывает check(Platform)
56 Объявляет — FString DeviceIdString = CustomWidget.DeviceIdTextBox->GetText().ToString();
57 Объявляет — FString UserNameString = CustomWidget.UserNameTextBox->GetText().ToString();
58 Объявляет — FString UserPassString = CustomWidget.UserPasswordTextBox->GetText().ToString();
59 Объявляет — FString DeviceUserFriendlyNameString = CustomWidget.DeviceNameTextBox->GetText().ToString();
60 Объявляет — bool bAdded = Platform->AddDevice(DeviceIdString, DeviceUserFriendlyNameString, UserNameString, UserPassString, false);
61 Если (bAdded)
63   Вызывает CustomWidget.DeviceIdTextBox->SetText(FText::GetEmpty())
64   Вызывает CustomWidget.DeviceNameTextBox->SetText(FText::GetEmpty())
65   Вызывает CustomWidget.UserNameTextBox->SetText(FText::GetEmpty())
66   Вызывает CustomWidget.UserPasswordTextBox->SetText(FText::GetEmpty())
68 Иначе
70   Вызывает FMessageDialog::Open(EAppMsgType::Ok, LOCTEXT("DeviceAdderFailedToAddDeviceMessage", "Failed to add the device!"))
```

<a id="sym-967737"></a>

## FDeviceBrowserDefaultPlatformWidgetCreator::CreateAddDeviceWidget

Source/Developer/TargetPlatform/Private/DeviceBrowserDefaultPlatformWidgetCreator.cpp, строка 74 · function

```
TSharedPtr<SWidget> FDeviceBrowserDefaultPlatformWidgetCreator::CreateAddDeviceWidget(const FString & InPlatformName)
```

Возвращает результат SNew с аргументами SDeviceBrowserDefaultPlatformAddWidget, InPlatformName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–77

```
76 Возвращает SNew(SDeviceBrowserDefaultPlatformAddWidget, InPlatformName)
```

<a id="sym-967738"></a>

## FDeviceBrowserDefaultPlatformWidgetCreator::CreateDeviceInfoWidget

Source/Developer/TargetPlatform/Private/DeviceBrowserDefaultPlatformWidgetCreator.cpp, строка 79 · function

```
TSharedPtr<SWidget> FDeviceBrowserDefaultPlatformWidgetCreator::CreateDeviceInfoWidget(const FString & InPlatformName,const ITargetDevicePtr & InDevice)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 79–82

```
81 Возвращает nullptr
```

<a id="sym-967739"></a>

## FDeviceBrowserDefaultPlatformWidgetCreator::CreateAddDeviceWidget

Source/Developer/TargetPlatform/Private/DeviceBrowserDefaultPlatformWidgetCreator.h, строка 11 · prototype

```
TSharedPtr<SWidget> FDeviceBrowserDefaultPlatformWidgetCreator::CreateAddDeviceWidget(const FString & InPlatformName)
```

[Разбор связанной реализации](symbols-0968.md#sym-967737)

<a id="sym-967740"></a>

## FDeviceBrowserDefaultPlatformWidgetCreator::IsAddDeviceInputValid

Source/Developer/TargetPlatform/Private/DeviceBrowserDefaultPlatformWidgetCreator.h, строка 12 · prototype

```
bool FDeviceBrowserDefaultPlatformWidgetCreator::IsAddDeviceInputValid(const FString & InPlatformName,const TSharedPtr<SWidget> & UserData)
```

[Разбор связанной реализации](symbols-0968.md#sym-967735)

<a id="sym-967741"></a>

## FDeviceBrowserDefaultPlatformWidgetCreator::CreateDeviceInfoWidget

Source/Developer/TargetPlatform/Private/DeviceBrowserDefaultPlatformWidgetCreator.h, строка 14 · prototype

```
TSharedPtr<SWidget> FDeviceBrowserDefaultPlatformWidgetCreator::CreateDeviceInfoWidget(const FString & InPlatformName,const ITargetDevicePtr & InDevice)
```

[Разбор связанной реализации](symbols-0968.md#sym-967738)

<a id="sym-967742"></a>

## FDeviceBrowserDefaultPlatformWidgetCreator::AddDevice

Source/Developer/TargetPlatform/Private/DeviceBrowserDefaultPlatformWidgetCreator.h, строка 16 · prototype

```
void FDeviceBrowserDefaultPlatformWidgetCreator::AddDevice(const FString & InPlatformName,const TSharedPtr<SWidget> & UserData)
```

[Разбор связанной реализации](symbols-0968.md#sym-967736)

<a id="sym-967743"></a>

## SDeviceBrowserDefaultPlatformAddWidget::Construct

Source/Developer/TargetPlatform/Private/SDeviceBrowserDefaultPlatformAddWidget.cpp, строка 19 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SDeviceBrowserDefaultPlatformAddWidget::Construct(const FArguments & InArgs,const FString & InPlatformName)
```

AST · строки 19–148

```
22 Объявляет — auto CredentialsBoxVisibility = [this, InPlatformName]() -> EVisibility { ITargetPlatform* Platform = GetTargetPlatformManager()->FindTargetPlatform(*InPlatformName); if ((Platform != nullptr) && Platform->RequiresUserCredentials() != EPlatformAuthentication::Never) { return EVisibility::Visible; } return EVisibility::Collapsed; };
34 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) [ SNew(SHorizontalBox) // device identifier input + SHorizontalBox::Slot() .HAlign(HAlign_Fill) .Padding(4.0f, 0.0f, 0.0f, 0.0f) [ SNew(SVerticalBox) .ToolTipText(LOCTEXT("DeviceIdToolTip", "The device's unique identifier. Depending on the selected Platform, this can be a host name, an IP address, a MAC address or some other platform specific unique identifier.")) + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Left) [ SNew(STextBlock) .Text(LOCTEXT("DeviceIdLabel", "Device Identifier:")) ] + SVerticalBox::Slot() .FillHeight(1.0) .Padding(0.0f, 4.0f, 0.0f, 0.0f) [ SAssignNew(DeviceIdTextBox, SEditableTextBox) ] ] // device name input + SHorizontalBox::Slot() .HAlign(HAlign_Fill) .Padding(4.0f, 0.0f, 0.0f, 0.0f) [ SNew(SVerticalBox) .ToolTipText(LOCTEXT("DeviceNameToolTip", "A display name for this device. Once the device is connected, this will be replaced with the device's actual name.")) + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Left) [ SNew(STextBlock) .Text(LOCTEXT("DisplayNameLabel", "Display Name:")) ] + SVerticalBox::Slot() .FillHeight(1.0) .Padding(0.0f, 4.0f, 0.0f, 0.0f) [ SAssignNew(DeviceNameTextBox, SEditableTextBox) ] ] ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) [ SNew(SHorizontalBox) .Visibility_Lambda(CredentialsBoxVisibility) // user name input + SHorizontalBox::Slot() .FillWidth(0.5f) .Padding(4.0f, 0.0f, 0.0f, 0.0f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Left) [ SNew(STextBlock) .Text(LOCTEXT("UserNameLabel", "User:")) ] + SVerticalBox::Slot() .FillHeight(1.0f) .Padding(0.0f, 4.0f, 0.0f, 0.0f) [ SAssignNew(UserNameTextBox, SEditableTextBox) ] ] // user password input + SHorizontalBox::Slot() .FillWidth(0.5f) .Padding(4.0f, 0.0f, 0.0f, 0.0f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Left) [ SNew(STextBlock) .Text(LOCTEXT("UserPasswordLabel", "Password:")) ] + SVerticalBox::Slot() .FillHeight(1.0f) .Padding(0.0f, 4.0f, 0.0f, 0.0f) [ SAssignNew(UserPasswordTextBox, SEditableTextBox) .IsPassword(true) ] ] ] ]
```

<a id="sym-967744"></a>

## SDeviceBrowserDefaultPlatformAddWidget::Construct::__anon4933416e0102

Source/Developer/TargetPlatform/Private/SDeviceBrowserDefaultPlatformAddWidget.cpp, строка 22 · function

```
EVisibility SDeviceBrowserDefaultPlatformAddWidget::Construct::__anon4933416e0102()
```

Лямбда AST · строки 22–31

```
22 Захват лямбды — [this, InPlatformName]
23 Объявляет — ITargetPlatform* Platform = GetTargetPlatformManager()->FindTargetPlatform(*InPlatformName);
25 Если ((Platform != nullptr) && Platform->RequiresUserCredentials() != EPlatformAuthentication::Never)
27   Возвращает EVisibility::Visible
30 Возвращает EVisibility::Collapsed
```

<a id="sym-967745"></a>

## SDeviceBrowserDefaultPlatformAddWidget::IsInputValid

Source/Developer/TargetPlatform/Private/SDeviceBrowserDefaultPlatformAddWidget.cpp, строка 152 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION bool SDeviceBrowserDefaultPlatformAddWidget::IsInputValid(const FString & InPlatformName)
```

AST · строки 152–178

```
154 Объявляет — FString TextCheck = DeviceNameTextBox->GetText().ToString();
155 Вызывает TextCheck.TrimStartAndEndInline()
157 Если (!TextCheck.IsEmpty())
159   Объявляет — ITargetPlatform* Platform = GetTargetPlatformManager()->FindTargetPlatform(*InPlatformName);
161   Если (!Platform || Platform->RequiresUserCredentials() != EPlatformAuthentication::Always)
163     Возвращает true
167   Записывает в TextCheck значение UserNameTextBox->GetText().ToString()
168   Вызывает TextCheck.TrimStartAndEndInline()
170   Если (!TextCheck.IsEmpty())
173     Возвращает !UserPasswordTextBox->GetText().ToString().IsEmpty()
177 Возвращает false
```

<a id="sym-967746"></a>

## SDeviceBrowserDefaultPlatformAddWidget::SLATE_BEGIN_ARGS

Source/Developer/TargetPlatform/Private/SDeviceBrowserDefaultPlatformAddWidget.h, строка 22 · function

```
SDeviceBrowserDefaultPlatformAddWidget::SLATE_BEGIN_ARGS(SDeviceBrowserDefaultPlatformAddWidget)
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-967747"></a>

## SDeviceBrowserDefaultPlatformAddWidget::Construct

Source/Developer/TargetPlatform/Private/SDeviceBrowserDefaultPlatformAddWidget.h, строка 33 · prototype

```
void SDeviceBrowserDefaultPlatformAddWidget::Construct(const FArguments & InArgs,const FString & InPlatformName)
```

Комментарий исходника

```
Construct the widget.

@param InArgs The construction arguments.
@param InDeviceManager The target device manager to use.
```

<a id="sym-967748"></a>

## SDeviceBrowserDefaultPlatformAddWidget::IsInputValid

Source/Developer/TargetPlatform/Private/SDeviceBrowserDefaultPlatformAddWidget.h, строка 36 · prototype

```
bool SDeviceBrowserDefaultPlatformAddWidget::IsInputValid(const FString & InPlatformName)
```

Комментарий исходника

```
Checks if input user provided in all fields is valid
```

<a id="sym-967749"></a>

## FTargetPlatformBase::UsesForwardShading

Source/Developer/TargetPlatform/Private/TargetPlatformBase.cpp, строка 21 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS bool FTargetPlatformBase::UsesForwardShading() const
```

AST · строки 21–25

```
23 Объявляет — static IConsoleVariable* CVarForwardShading = IConsoleManager::Get().FindConsoleVariable(TEXT("r.ForwardShading"));
24 Возвращает CVarForwardShading ? (CVarForwardShading->GetInt() != 0) : false
```

<a id="sym-967750"></a>

## FTargetPlatformBase::UsesDBuffer

Source/Developer/TargetPlatform/Private/TargetPlatformBase.cpp, строка 27 · function

```
bool FTargetPlatformBase::UsesDBuffer() const
```

AST · строки 27–31

```
29 Объявляет — static IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.DBuffer"));
30 Возвращает CVar ? (CVar->GetInt() != 0) : false
```

<a id="sym-967751"></a>

## FTargetPlatformBase::UsesBasePassVelocity

Source/Developer/TargetPlatform/Private/TargetPlatformBase.cpp, строка 33 · function

```
bool FTargetPlatformBase::UsesBasePassVelocity() const
```

AST · строки 33–37

```
35 Объявляет — static IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.VelocityOutputPass"));
36 Возвращает CVar ? (CVar->GetInt() == 1) : false
```

<a id="sym-967752"></a>

## FTargetPlatformBase::VelocityEncodeDepth

Source/Developer/TargetPlatform/Private/TargetPlatformBase.cpp, строка 39 · function

```
bool FTargetPlatformBase::VelocityEncodeDepth() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 39–42

```
41 Возвращает true
```

<a id="sym-967753"></a>

## FTargetPlatformBase::UsesSelectiveBasePassOutputs

Source/Developer/TargetPlatform/Private/TargetPlatformBase.cpp, строка 44 · function

```
bool FTargetPlatformBase::UsesSelectiveBasePassOutputs() const
```

AST · строки 44–48

```
46 Объявляет — static IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.SelectiveBasePassOutputs"));
47 Возвращает CVar ? (CVar->GetInt() != 0) : false
```

<a id="sym-967754"></a>

## FTargetPlatformBase::ShouldStripNaniteFallbackMeshes

Source/Developer/TargetPlatform/Private/TargetPlatformBase.cpp, строка 50 · function

```
bool FTargetPlatformBase::ShouldStripNaniteFallbackMeshes() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 50–53

```
52 Возвращает false
```

<a id="sym-967755"></a>

## FTargetPlatformBase::UsesDistanceFields

Source/Developer/TargetPlatform/Private/TargetPlatformBase.cpp, строка 55 · function

```
bool FTargetPlatformBase::UsesDistanceFields() const
```

AST · строки 55–59

```
57 Объявляет — static IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.DistanceFields"));
58 Возвращает CVar ? (CVar->GetInt() != 0) : false
```

<a id="sym-967756"></a>

## FTargetPlatformBase::UsesRayTracing

Source/Developer/TargetPlatform/Private/TargetPlatformBase.cpp, строка 61 · function

```
bool FTargetPlatformBase::UsesRayTracing() const
```

AST · строки 61–65

```
63 Объявляет — static IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.RayTracing"));
64 Возвращает CVar ? (CVar->GetInt() != 0) : false
```

<a id="sym-967757"></a>

## FTargetPlatformBase::GetRayTracingMode

Source/Developer/TargetPlatform/Private/TargetPlatformBase.cpp, строка 67 · function

```
ERayTracingRuntimeMode FTargetPlatformBase::GetRayTracingMode() const
```

AST · строки 67–70

```
69 Возвращает ERayTracingRuntimeMode::Disabled
```

<a id="sym-967758"></a>

## FTargetPlatformBase::GetSupportedHardwareMask

Source/Developer/TargetPlatform/Private/TargetPlatformBase.cpp, строка 72 · function

```
uint32 FTargetPlatformBase::GetSupportedHardwareMask() const
```

AST · строки 72–75

```
74 Возвращает 0
```

<a id="sym-967759"></a>

## FTargetPlatformBase::GetStaticMeshOfflineBVHMode

Source/Developer/TargetPlatform/Private/TargetPlatformBase.cpp, строка 77 · function

```
EOfflineBVHMode FTargetPlatformBase::GetStaticMeshOfflineBVHMode() const
```

AST · строки 77–80

```
79 Возвращает EOfflineBVHMode::Disabled
```

<a id="sym-967760"></a>

## FTargetPlatformBase::GetStaticMeshOfflineBVHCompression

Source/Developer/TargetPlatform/Private/TargetPlatformBase.cpp, строка 82 · function

```
bool FTargetPlatformBase::GetStaticMeshOfflineBVHCompression() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 82–85

```
84 Возвращает false
```

<a id="sym-967761"></a>

## FTargetPlatformBase::GetSkeletalMeshOfflineBVHMode

Source/Developer/TargetPlatform/Private/TargetPlatformBase.cpp, строка 87 · function

```
EOfflineBVHMode FTargetPlatformBase::GetSkeletalMeshOfflineBVHMode() const
```

AST · строки 87–90

```
89 Возвращает EOfflineBVHMode::Disabled
```

<a id="sym-967762"></a>

## FTargetPlatformBase::ForcesSimpleSkyDiffuse

Source/Developer/TargetPlatform/Private/TargetPlatformBase.cpp, строка 92 · function

```
bool FTargetPlatformBase::ForcesSimpleSkyDiffuse() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 92–95

```
94 Возвращает false
```

<a id="sym-967763"></a>

## FTargetPlatformBase::GetDownSampleMeshDistanceFieldDivider

Source/Developer/TargetPlatform/Private/TargetPlatformBase.cpp, строка 97 · function

```
float FTargetPlatformBase::GetDownSampleMeshDistanceFieldDivider() const
```

AST · строки 97–100

```
99 Возвращает 1.0f
```

<a id="sym-967764"></a>

## FTargetPlatformBase::GetHeightFogModeForOpaque

Source/Developer/TargetPlatform/Private/TargetPlatformBase.cpp, строка 102 · function

```
int32 FTargetPlatformBase::GetHeightFogModeForOpaque() const
```

AST · строки 102–107

```
106 Возвращает 0
```

<a id="sym-967765"></a>

## FTargetPlatformBase::UsesMobileDBuffer

Source/Developer/TargetPlatform/Private/TargetPlatformBase.cpp, строка 109 · function

```
bool FTargetPlatformBase::UsesMobileDBuffer() const
```

AST · строки 109–113

```
111 Объявляет — static IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.Mobile.DBuffer"));
112 Возвращает CVar ? (CVar->GetInt() != 0) : false
```

<a id="sym-967766"></a>

## FTargetPlatformBase::UsesASTCHDR

Source/Developer/TargetPlatform/Private/TargetPlatformBase.cpp, строка 123 · function

```
bool FTargetPlatformBase::UsesASTCHDR() const
```

AST · строки 123–126

```
125 Возвращает (GASTCHDRProfile != 0)
```

<a id="sym-967767"></a>

## FTargetPlatformBase::GetFallbackASTCHDR

Source/Developer/TargetPlatform/Private/TargetPlatformBase.cpp, строка 128 · function

```
FName FTargetPlatformBase::GetFallbackASTCHDR() const
```

AST · строки 128–142

```
130 Объявляет — static IConsoleVariable* CVarFallbackForASTCHDRProfile = IConsoleManager::Get().FindConsoleVariable(TEXT("cook.FallbackForASTCHDRProfile"));
131 Объявляет — static const FName NameRGBA16F(TEXT("RGBA16F"));
132 Объявляет — static const FName NameASTC_RGB_LDR(TEXT("ASTC_RGB"));
134 Выбор ветви — switch (CVarFallbackForASTCHDRProfile->GetInt())
136   Ветка 0
137     Возвращает NameASTC_RGB_LDR
138   Ветка 1
139     Возвращает NameRGBA16F
141 Возвращает NameRGBA16F
```

<a id="sym-967768"></a>

## FTargetPlatformBase::GetRayTracingShaderFormats

Source/Developer/TargetPlatform/Private/TargetPlatformBase.cpp, строка 144 · function

```
void FTargetPlatformBase::GetRayTracingShaderFormats(TArray<FName> & OutFormats) const
```

AST · строки 144–150

```
146 Если (UsesRayTracing())
148   Вызывает GetAllTargetedShaderFormats(OutFormats)
```

<a id="sym-967769"></a>

## FTargetPlatformBase::GetPlatformSpecificProjectAnalytics

Source/Developer/TargetPlatform/Private/TargetPlatformBase.cpp, строка 152 · function

```
void FTargetPlatformBase::GetPlatformSpecificProjectAnalytics(TArray<FAnalyticsEventAttribute> & AnalyticsParamArray) const
```

AST · строки 152–158

```
154 Вызывает AppendAnalyticsEventAttributeArray( AnalyticsParamArray, TEXT("UsesDistanceFields"), UsesDistanceFields(), TEXT("UsesForwardShading"), UsesForwardShading() )
```

<a id="sym-967770"></a>

## FTargetPlatformBase::AppendAnalyticsEventConfigBool

Source/Developer/TargetPlatform/Private/TargetPlatformBase.cpp, строка 160 · function

```
void FTargetPlatformBase::AppendAnalyticsEventConfigBool(TArray<FAnalyticsEventAttribute> & AnalyticsParamArray,const TCHAR * ConfigSection,const TCHAR * ConfigKey,const FString & IniFileName,const TCHAR * AnalyticsKeyNameOverride)
```

AST · строки 160–167

```
162 Объявляет — bool ConfigValue;
163 Если (GConfig->GetBool(ConfigSection, ConfigKey, ConfigValue, IniFileName))
165   Вызывает AnalyticsParamArray.Add( FAnalyticsEventAttribute( AnalyticsKeyNameOverride ? AnalyticsKeyNameOverride : ConfigKey, ConfigValue ) )
```

<a id="sym-967771"></a>

## FTargetPlatformBase::AppendAnalyticsEventConfigInt

Source/Developer/TargetPlatform/Private/TargetPlatformBase.cpp, строка 169 · function

```
void FTargetPlatformBase::AppendAnalyticsEventConfigInt(TArray<FAnalyticsEventAttribute> & AnalyticsParamArray,const TCHAR * ConfigSection,const TCHAR * ConfigKey,const FString & IniFileName,const TCHAR * AnalyticsKeyNameOverride)
```

AST · строки 169–176

```
171 Объявляет — int32 ConfigValue;
172 Если (GConfig->GetInt(ConfigSection, ConfigKey, ConfigValue, IniFileName))
174   Вызывает AnalyticsParamArray.Add( FAnalyticsEventAttribute( AnalyticsKeyNameOverride ? AnalyticsKeyNameOverride : ConfigKey, ConfigValue ) )
```

<a id="sym-967772"></a>

## FTargetPlatformBase::AppendAnalyticsEventConfigFloat

Source/Developer/TargetPlatform/Private/TargetPlatformBase.cpp, строка 178 · function

```
void FTargetPlatformBase::AppendAnalyticsEventConfigFloat(TArray<FAnalyticsEventAttribute> & AnalyticsParamArray,const TCHAR * ConfigSection,const TCHAR * ConfigKey,const FString & IniFileName,const TCHAR * AnalyticsKeyNameOverride)
```

AST · строки 178–185

```
180 Объявляет — float ConfigValue;
181 Если (GConfig->GetFloat(ConfigSection, ConfigKey, ConfigValue, IniFileName))
183   Вызывает AnalyticsParamArray.Add( FAnalyticsEventAttribute( AnalyticsKeyNameOverride ? AnalyticsKeyNameOverride : ConfigKey, ConfigValue ) )
```

<a id="sym-967773"></a>

## FTargetPlatformBase::AppendAnalyticsEventConfigString

Source/Developer/TargetPlatform/Private/TargetPlatformBase.cpp, строка 187 · function

```
void FTargetPlatformBase::AppendAnalyticsEventConfigString(TArray<FAnalyticsEventAttribute> & AnalyticsParamArray,const TCHAR * ConfigSection,const TCHAR * ConfigKey,const FString & IniFileName,const TCHAR * AnalyticsKeyNameOverride)
```

AST · строки 187–194

```
189 Объявляет — FString ConfigValue;
190 Если (GConfig->GetString(ConfigSection, ConfigKey, ConfigValue, IniFileName))
192   Вызывает AnalyticsParamArray.Add( FAnalyticsEventAttribute( AnalyticsKeyNameOverride ? AnalyticsKeyNameOverride : ConfigKey, ConfigValue ) )
```

<a id="sym-967774"></a>

## FTargetPlatformBase::AppendAnalyticsEventConfigArray

Source/Developer/TargetPlatform/Private/TargetPlatformBase.cpp, строка 196 · function

```
void FTargetPlatformBase::AppendAnalyticsEventConfigArray(TArray<FAnalyticsEventAttribute> & AnalyticsParamArray,const TCHAR * ConfigSection,const TCHAR * ConfigKey,const FString & IniFileName,const TCHAR * AnalyticsKeyNameOverride)
```

AST · строки 196–203

```
198 Объявляет — TArray<FString> ConfigValue;
199 Если (GConfig->GetArray(ConfigSection, ConfigKey, ConfigValue, IniFileName))
201   Вызывает AnalyticsParamArray.Add( FAnalyticsEventAttribute( AnalyticsKeyNameOverride ? AnalyticsKeyNameOverride : ConfigKey, ConfigValue ) )
```

<a id="sym-967775"></a>

## IsPluginEnabledForTarget

Source/Developer/TargetPlatform/Private/TargetPlatformBase.cpp, строка 207 · function

```
bool IsPluginEnabledForTarget(const IPlugin & Plugin,const FProjectDescriptor * Project,const FString & Platform,EBuildConfiguration Configuration,EBuildTargetType TargetType)
```

AST · строки 207–253

```
209 Если (!Plugin.GetDescriptor().SupportsTargetPlatform(Platform))
211   Возвращает false
219 Объявляет — IPluginManager& PluginManager = IPluginManager::Get();
221 Если (Project != nullptr)
223   Объявляет — const FString& PluginName = Plugin.GetName();
224   Объявляет — const FPluginReferenceDescriptor* PluginReference = Project->Plugins.FindByPredicate( [&PluginName](const FPluginReferenceDescriptor& ExistingReference) { return ExistingReference.Name == PluginName; });
229   Если (PluginReference)
240     Если (PluginReference->bEnabled || PluginReference->bEnabled == Plugin.IsEnabled())
242       Объявляет — bool bEnabledForProject = PluginReference->IsEnabledForPlatform(Platform) && (Configuration == EBuildConfiguration::Unknown || PluginReference->IsEnabledForTargetConfiguration(Configuration)) && PluginReference->IsEnabledForTarget(TargetType);
245       Если (!bEnabledForProject)
247         Возвращает false
252 Возвращает true
```

<a id="sym-967776"></a>

## IsPluginEnabledForTarget::__anon8482ac570102

Source/Developer/TargetPlatform/Private/TargetPlatformBase.cpp, строка 226 · function

```
IsPluginEnabledForTarget::__anon8482ac570102(const FPluginReferenceDescriptor& ExistingReference)
```

Лямбда AST · строки 226–228

```
225 Захват лямбды — [&PluginName]
227 Возвращает ExistingReference.Name == PluginName
```

<a id="sym-967777"></a>

## FTargetPlatformBase::RequiresTempTarget

Source/Developer/TargetPlatform/Private/TargetPlatformBase.cpp, строка 255 · function

```
bool FTargetPlatformBase::RequiresTempTarget(bool bProjectHasCode,EBuildConfiguration Configuration,bool bRequiresAssetNativization,FText & OutReason) const
```

AST · строки 255–296

```
258 Если (bProjectHasCode)
260   Возвращает false
264 Если (bRequiresAssetNativization)
266   Записывает в OutReason значение LOCTEXT("TempTarget_Nativization", "asset nativization is enabled")
267   Возвращает true
271 Перебор — for (IProjectBuildMutatorFeature* Feature : IModularFeatures::Get().GetModularFeatureImplementations<IProjectBuildMutatorFeature>(PROJECT_BUILD_MUTATOR_FEATURE))
273   Если (Feature->RequiresProjectBuild(PlatformInfo->Name, OutReason))
275     Возвращает true
280 Объявляет — const FProjectDescriptor* Project = IProjectManager::Get().GetCurrentProject();
281 Если (!FApp::IsEngineInstalled() && !HasDefaultBuildSettings())
283   Записывает в OutReason значение LOCTEXT("TempTarget_NonDefaultBuildConfig", "project has non-default build configuration")
284   Возвращает true
288 Объявляет — FText Reason;
289 Если (IPluginManager::Get().RequiresTempTargetForCodePlugin(Project, GetPlatformInfo().UBTPlatformString, Configuration, PlatformInfo->PlatformType, Reason))
291   Записывает в OutReason значение Reason
292   Возвращает true
295 Возвращает false
```

<a id="sym-967778"></a>

## FTargetPlatformBase::IsEnabledForPlugin

Source/Developer/TargetPlatform/Private/TargetPlatformBase.cpp, строка 298 · function

```
bool FTargetPlatformBase::IsEnabledForPlugin(const IPlugin & Plugin) const
```

AST · строки 298–303

```
300 Объявляет — const FProjectDescriptor* Project = IProjectManager::Get().GetCurrentProject();
301 Возвращает IsPluginEnabledForTarget(Plugin, Project, GetPlatformInfo().UBTPlatformString, EBuildConfiguration::Unknown, GetRuntimePlatformType())
```

<a id="sym-967779"></a>

## FTargetPlatformBase::GetCustomWidgetCreator

Source/Developer/TargetPlatform/Private/TargetPlatformBase.cpp, строка 305 · function

```
TSharedPtr<IDeviceManagerCustomPlatformWidgetCreator> FTargetPlatformBase::GetCustomWidgetCreator() const
```

AST · строки 305–309

```
307 Объявляет — static TSharedPtr<FDeviceBrowserDefaultPlatformWidgetCreator> DefaultWidgetCreator = MakeShared<FDeviceBrowserDefaultPlatformWidgetCreator>();
308 Возвращает DefaultWidgetCreator
```

<a id="sym-967780"></a>

## FTargetPlatformBase::HasDefaultBuildSettings

Source/Developer/TargetPlatform/Private/TargetPlatformBase.cpp, строка 311 · function

```
bool FTargetPlatformBase::HasDefaultBuildSettings() const
```

AST · строки 311–342

```
314 Объявляет — TArray<FString> BoolKeys, IntKeys, StringKeys, BuildKeys;
315 Вызывает BuildKeys.Add(TEXT("bCompileApex"))
316 Вызывает BuildKeys.Add(TEXT("bCompileICU"))
317 Вызывает BuildKeys.Add(TEXT("bCompileSimplygon"))
318 Вызывает BuildKeys.Add(TEXT("bCompileSimplygonSSF"))
319 Вызывает BuildKeys.Add(TEXT("bCompileRecast"))
320 Вызывает BuildKeys.Add(TEXT("bCompileSpeedTree"))
321 Вызывает BuildKeys.Add(TEXT("bCompileWithPluginSupport"))
322 Вызывает BuildKeys.Add(TEXT("bCompilePhysXVehicle"))
323 Вызывает BuildKeys.Add(TEXT("bCompileFreeType"))
324 Вызывает BuildKeys.Add(TEXT("bCompileForSize"))
325 Вызывает BuildKeys.Add(TEXT("bCompileCEF3"))
326 Вызывает BuildKeys.Add(TEXT("bCompileCustomSQLitePlatform"))
328 Если (!DoProjectSettingsMatchDefault(IniPlatformName(), TEXT("/Script/BuildSettings.BuildSettings"), &BuildKeys, nullptr, nullptr))
330   Возвращает false
333 Объявляет — FString PlatformSection;
334 Вызывает GetBuildProjectSettingKeys(PlatformSection, BoolKeys, IntKeys, StringKeys)
336 Если (!DoProjectSettingsMatchDefault(IniPlatformName(), PlatformSection, &BoolKeys, &IntKeys, &StringKeys))
338   Возвращает false
341 Возвращает true
```

<a id="sym-967781"></a>

## FTargetPlatformBase::DoProjectSettingsMatchDefault

Source/Developer/TargetPlatform/Private/TargetPlatformBase.cpp, строка 344 · function

```
bool FTargetPlatformBase::DoProjectSettingsMatchDefault(const FString & InPlatformName,const FString & InSection,const TArray<FString> * InBoolKeys,const TArray<FString> * InIntKeys,const TArray<FString> * InStringKeys)
```

AST · строки 344–394

```
346 Объявляет — FConfigFile ProjIni;
347 Объявляет — FConfigFile DefaultIni;
348 Вызывает FConfigCacheIni::LoadLocalIniFile(ProjIni, TEXT("Engine"), true, *InPlatformName, true)
349 Вызывает FConfigCacheIni::LoadExternalIniFile(DefaultIni, TEXT("Engine"), *FPaths::EngineConfigDir(), *FPaths::EngineConfigDir(), true, NULL, true)
351 Если (InBoolKeys != NULL)
353   Цикл — for (int Index = 0; Index < InBoolKeys->Num(); ++Index)
355     Объявляет — FString Default(TEXT("False")), Project(TEXT("False"));
356     Вызывает DefaultIni.GetString(*InSection, *((*InBoolKeys)[Index]), Default)
357     Вызывает ProjIni.GetString(*InSection, *((*InBoolKeys)[Index]), Project)
358     Если (Default.Compare(Project, ESearchCase::IgnoreCase))
360       Возвращает false
365 Если (InIntKeys != NULL)
367   Цикл — for (int Index = 0; Index < InIntKeys->Num(); ++Index)
369     Объявляет — int64 Default(0), Project(0);
370     Вызывает DefaultIni.GetInt64(*InSection, *((*InIntKeys)[Index]), Default)
371     Вызывает ProjIni.GetInt64(*InSection, *((*InIntKeys)[Index]), Project)
372     Если (Default != Project)
374       Возвращает false
379 Если (InStringKeys != NULL)
381   Цикл — for (int Index = 0; Index < InStringKeys->Num(); ++Index)
383     Объявляет — FString Default(TEXT("False")), Project(TEXT("False"));
384     Вызывает DefaultIni.GetString(*InSection, *((*InStringKeys)[Index]), Default)
385     Вызывает ProjIni.GetString(*InSection, *((*InStringKeys)[Index]), Project)
386     Если (Default.Compare(Project, ESearchCase::IgnoreCase))
388       Возвращает false
393 Возвращает true
```

<a id="sym-967782"></a>

## FTargetPlatformBase::FTargetPlatformBase

Source/Developer/TargetPlatform/Private/TargetPlatformBase.cpp, строка 397 · function

```
FTargetPlatformBase::FTargetPlatformBase(const PlatformInfo::FTargetPlatformInfo * const InPlatformInfo)
```

AST · строки 397–409

```
397 Инициализирует — : PlatformInfo(InPlatformInfo)
399 Вызывает checkf(PlatformInfo, TEXT("Null PlatformInfo was passed to FTargetPlatformBase. Check the static IsUsable function before creating this object. See FWindowsTargetPlatformModule::GetTargetPlatform()"))
401 Записывает в PlatformOrdinal значение AssignPlatformOrdinal(*this)
403 Ветка препроцессора — #if WITH_ENGINE
405   Записывает в AudioFormatSettings значение MakePimpl<Audio::FAudioFormatSettings>( FConfigCacheIni::ForPlatform(InPlatformInfo->IniPlatformName), GEngineIni, InPlatformInfo->IniPlatformName.ToString())
```

<a id="sym-967783"></a>

## FTargetPlatformBase::GetAudioFormatSettings

Source/Developer/TargetPlatform/Private/TargetPlatformBase.cpp, строка 413 · function

```
const Audio::FAudioFormatSettings & FTargetPlatformBase::GetAudioFormatSettings() const
```

Границы Ctags с фрагментами · строки 413–417

```
415 Операция — check(AudioFormatSettings.IsValid()) return *AudioFormatSettings
```

<a id="sym-967784"></a>

## FTargetPlatformBase::GetWaveFormat

Source/Developer/TargetPlatform/Private/TargetPlatformBase.cpp, строка 419 · function

```
FName FTargetPlatformBase::GetWaveFormat(const class USoundWave * InWave) const
```

AST · строки 419–422

```
421 Возвращает GetAudioFormatSettings().GetWaveFormat(InWave)
```

<a id="sym-967785"></a>

## FTargetPlatformBase::GetAllWaveFormats

Source/Developer/TargetPlatform/Private/TargetPlatformBase.cpp, строка 424 · function

```
void FTargetPlatformBase::GetAllWaveFormats(TArray<FName> & OutFormats) const
```

AST · строки 424–427

```
426 Вызывает GetAudioFormatSettings().GetAllWaveFormats(OutFormats)
```

<a id="sym-967786"></a>

## FTargetPlatformBase::GetWaveFormatModuleHints

Source/Developer/TargetPlatform/Private/TargetPlatformBase.cpp, строка 429 · function

```
void FTargetPlatformBase::GetWaveFormatModuleHints(TArray<FName> & OutModuleNames) const
```

AST · строки 429–432

```
431 Вызывает GetAudioFormatSettings().GetWaveFormatModuleHints(OutModuleNames)
```

<a id="sym-967787"></a>

## FTargetPlatformBase::GetTextureSizeLimits

Source/Developer/TargetPlatform/Private/TargetPlatformBase.cpp, строка 434 · function

```
void FTargetPlatformBase::GetTextureSizeLimits(uint64 & OutMaximumSurfaceBytes,uint64 & OutMaximumPackageBytes) const
```

AST · строки 434–437

```
436 Вызывает FTargetPlatformControlsBase::GetTextureSizeLimitsDefault(GetConfigSystem(),OutMaximumSurfaceBytes,OutMaximumPackageBytes)
```

<a id="sym-967788"></a>

## FTargetPlatformControlsBase::GetPlatformSpecificProjectAnalytics

Source/Developer/TargetPlatform/Private/TargetPlatformControlsBase.cpp, строка 18 · function

```
void FTargetPlatformControlsBase::GetPlatformSpecificProjectAnalytics(TArray<FAnalyticsEventAttribute> & AnalyticsParamArray) const
```

AST · строки 18–45

```
20 Объявляет — static IConsoleVariable* CVarDesktopForwardShading = IConsoleManager::Get().FindConsoleVariable(TEXT("r.ForwardShading"));
21 Объявляет — const bool bRForwardShading = CVarDesktopForwardShading ? (CVarDesktopForwardShading->GetInt() != 0) : false;
23 Объявляет — static IConsoleVariable* CVarMobileHdr = IConsoleManager::Get().FindConsoleVariable(TEXT("r.MobileHDR"));
24 Объявляет — const bool bRMobileHdr = CVarMobileHdr ? (CVarMobileHdr->GetInt() != 0) : false;
26 Объявляет — static IConsoleVariable* CVarInstancedStereo = IConsoleManager::Get().FindConsoleVariable(TEXT("vr.InstancedStereo"));
27 Объявляет — const bool bVrInstancedStereo = CVarInstancedStereo ? (CVarInstancedStereo->GetInt() != 0) : false;
29 Объявляет — static IConsoleVariable* CVarMobileMultiView = IConsoleManager::Get().FindConsoleVariable(TEXT("vr.MobileMultiView"));
30 Объявляет — const bool bVrMobileMultiView = CVarMobileMultiView ? (CVarMobileMultiView->GetInt() != 0) : false;
32 Объявляет — static IConsoleVariable* CVarAllowStaticLighting = IConsoleManager::Get().FindConsoleVariable(TEXT("r.AllowStaticLighting"));
33 Объявляет — const bool bRAllowStaticLighting = CVarAllowStaticLighting ? (CVarAllowStaticLighting->GetInt() != 0) : false;
35 Вызывает AppendAnalyticsEventAttributeArray(AnalyticsParamArray, TEXT("UsesDistanceFields"), TargetPlatformSettings->UsesDistanceFields(), TEXT("UsesForwardShading"), TargetPlatformSettings->UsesForwardShading(), // TP settings sometimes take value from r.ForwardShading, but some platforms have their own settings, hence adding TEXT("RForwardShading"), bRForwardShading, TEXT("RMobileHdr"), bRMobileHdr, TEXT("VrInstancedStereo"), bVrInstancedStereo, TEXT("VrMobileMultiView"), bVrMobileMultiView, TEXT("RAllowStaticLighting"), bRAllowStaticLighting )
```

<a id="sym-967789"></a>

## FTargetPlatformControlsBase::AppendAnalyticsEventConfigBool

Source/Developer/TargetPlatform/Private/TargetPlatformControlsBase.cpp, строка 47 · function

```
void FTargetPlatformControlsBase::AppendAnalyticsEventConfigBool(TArray<FAnalyticsEventAttribute> & AnalyticsParamArray,const TCHAR * ConfigSection,const TCHAR * ConfigKey,const FString & IniFileName,const TCHAR * AnalyticsKeyNameOverride)
```

AST · строки 47–54

```
49 Объявляет — bool ConfigValue;
50 Если (GConfig->GetBool(ConfigSection, ConfigKey, ConfigValue, IniFileName))
52   Вызывает AnalyticsParamArray.Add(FAnalyticsEventAttribute(AnalyticsKeyNameOverride ? AnalyticsKeyNameOverride : ConfigKey, ConfigValue))
```

<a id="sym-967790"></a>

## FTargetPlatformControlsBase::AppendAnalyticsEventConfigInt

Source/Developer/TargetPlatform/Private/TargetPlatformControlsBase.cpp, строка 56 · function

```
void FTargetPlatformControlsBase::AppendAnalyticsEventConfigInt(TArray<FAnalyticsEventAttribute> & AnalyticsParamArray,const TCHAR * ConfigSection,const TCHAR * ConfigKey,const FString & IniFileName,const TCHAR * AnalyticsKeyNameOverride)
```

AST · строки 56–63

```
58 Объявляет — int32 ConfigValue;
59 Если (GConfig->GetInt(ConfigSection, ConfigKey, ConfigValue, IniFileName))
61   Вызывает AnalyticsParamArray.Add(FAnalyticsEventAttribute(AnalyticsKeyNameOverride ? AnalyticsKeyNameOverride : ConfigKey, ConfigValue))
```

<a id="sym-967791"></a>

## FTargetPlatformControlsBase::AppendAnalyticsEventConfigFloat

Source/Developer/TargetPlatform/Private/TargetPlatformControlsBase.cpp, строка 65 · function

```
void FTargetPlatformControlsBase::AppendAnalyticsEventConfigFloat(TArray<FAnalyticsEventAttribute> & AnalyticsParamArray,const TCHAR * ConfigSection,const TCHAR * ConfigKey,const FString & IniFileName,const TCHAR * AnalyticsKeyNameOverride)
```

AST · строки 65–72

```
67 Объявляет — float ConfigValue;
68 Если (GConfig->GetFloat(ConfigSection, ConfigKey, ConfigValue, IniFileName))
70   Вызывает AnalyticsParamArray.Add(FAnalyticsEventAttribute(AnalyticsKeyNameOverride ? AnalyticsKeyNameOverride : ConfigKey, ConfigValue))
```

<a id="sym-967792"></a>

## FTargetPlatformControlsBase::AppendAnalyticsEventConfigString

Source/Developer/TargetPlatform/Private/TargetPlatformControlsBase.cpp, строка 74 · function

```
void FTargetPlatformControlsBase::AppendAnalyticsEventConfigString(TArray<FAnalyticsEventAttribute> & AnalyticsParamArray,const TCHAR * ConfigSection,const TCHAR * ConfigKey,const FString & IniFileName,const TCHAR * AnalyticsKeyNameOverride)
```

AST · строки 74–81

```
76 Объявляет — FString ConfigValue;
77 Если (GConfig->GetString(ConfigSection, ConfigKey, ConfigValue, IniFileName))
79   Вызывает AnalyticsParamArray.Add(FAnalyticsEventAttribute(AnalyticsKeyNameOverride ? AnalyticsKeyNameOverride : ConfigKey, ConfigValue))
```

<a id="sym-967793"></a>

## FTargetPlatformControlsBase::AppendAnalyticsEventConfigArray

Source/Developer/TargetPlatform/Private/TargetPlatformControlsBase.cpp, строка 83 · function

```
void FTargetPlatformControlsBase::AppendAnalyticsEventConfigArray(TArray<FAnalyticsEventAttribute> & AnalyticsParamArray,const TCHAR * ConfigSection,const TCHAR * ConfigKey,const FString & IniFileName,const TCHAR * AnalyticsKeyNameOverride)
```

AST · строки 83–90

```
85 Объявляет — TArray<FString> ConfigValue;
86 Если (GConfig->GetArray(ConfigSection, ConfigKey, ConfigValue, IniFileName))
88   Вызывает AnalyticsParamArray.Add(FAnalyticsEventAttribute(AnalyticsKeyNameOverride ? AnalyticsKeyNameOverride : ConfigKey, ConfigValue))
```

<a id="sym-967794"></a>

## FTargetPlatformControlsBase::IsPluginEnabledForTarget

Source/Developer/TargetPlatform/Private/TargetPlatformControlsBase.cpp, строка 92 · function

```
bool FTargetPlatformControlsBase::IsPluginEnabledForTarget(const IPlugin & Plugin,const FProjectDescriptor * Project,const FString & Platform,EBuildConfiguration Configuration,EBuildTargetType TargetType)
```

AST · строки 92–138

```
94 Если (!Plugin.GetDescriptor().SupportsTargetPlatform(Platform))
96   Возвращает false
104 Объявляет — IPluginManager& PluginManager = IPluginManager::Get();
106 Если (Project != nullptr)
108   Объявляет — const FString& PluginName = Plugin.GetName();
109   Объявляет — const FPluginReferenceDescriptor* PluginReference = Project->Plugins.FindByPredicate( [&PluginName](const FPluginReferenceDescriptor& ExistingReference) { return ExistingReference.Name == PluginName; });
114   Если (PluginReference)
125     Если (PluginReference->bEnabled || PluginReference->bEnabled == Plugin.IsEnabled())
127       Объявляет — bool bEnabledForProject = PluginReference->IsEnabledForPlatform(Platform) && (Configuration == EBuildConfiguration::Unknown || PluginReference->IsEnabledForTargetConfiguration(Configuration)) && PluginReference->IsEnabledForTarget(TargetType);
130       Если (!bEnabledForProject)
132         Возвращает false
137 Возвращает true
```

<a id="sym-967795"></a>

## FTargetPlatformControlsBase::IsPluginEnabledForTarget::__anon46b8c34b0102

Source/Developer/TargetPlatform/Private/TargetPlatformControlsBase.cpp, строка 111 · function

```
FTargetPlatformControlsBase::IsPluginEnabledForTarget::__anon46b8c34b0102(const FPluginReferenceDescriptor& ExistingReference)
```

Лямбда AST · строки 111–113

```
110 Захват лямбды — [&PluginName]
112 Возвращает ExistingReference.Name == PluginName
```

<a id="sym-967796"></a>

## FTargetPlatformControlsBase::RequiresTempTarget

Source/Developer/TargetPlatform/Private/TargetPlatformControlsBase.cpp, строка 140 · function

```
bool FTargetPlatformControlsBase::RequiresTempTarget(bool bProjectHasCode,EBuildConfiguration Configuration,bool bRequiresAssetNativization,FText & OutReason) const
```

AST · строки 140–181

```
143 Если (bProjectHasCode)
145   Возвращает false
149 Если (bRequiresAssetNativization)
151   Записывает в OutReason значение LOCTEXT("TempTarget_Nativization", "asset nativization is enabled")
152   Возвращает true
156 Перебор — for (IProjectBuildMutatorFeature* Feature : IModularFeatures::Get().GetModularFeatureImplementations<IProjectBuildMutatorFeature>(PROJECT_BUILD_MUTATOR_FEATURE))
158   Если (Feature->RequiresProjectBuild(PlatformInfo->Name, OutReason))
160     Возвращает true
165 Объявляет — const FProjectDescriptor* Project = IProjectManager::Get().GetCurrentProject();
166 Если (!FApp::IsEngineInstalled() && !HasDefaultBuildSettings())
168   Записывает в OutReason значение LOCTEXT("TempTarget_NonDefaultBuildConfig", "project has non-default build configuration")
169   Возвращает true
173 Объявляет — FText Reason;
174 Если (IPluginManager::Get().RequiresTempTargetForCodePlugin(Project, GetPlatformInfo().UBTPlatformString, Configuration, PlatformInfo->PlatformType, Reason))
176   Записывает в OutReason значение Reason
177   Возвращает true
180 Возвращает false
```

<a id="sym-967797"></a>

## FTargetPlatformControlsBase::IsEnabledForPlugin

Source/Developer/TargetPlatform/Private/TargetPlatformControlsBase.cpp, строка 183 · function

```
bool FTargetPlatformControlsBase::IsEnabledForPlugin(const IPlugin & Plugin) const
```

AST · строки 183–188

```
185 Объявляет — const FProjectDescriptor* Project = IProjectManager::Get().GetCurrentProject();
186 Возвращает IsPluginEnabledForTarget(Plugin, Project, GetPlatformInfo().UBTPlatformString, EBuildConfiguration::Unknown, GetRuntimePlatformType())
```

<a id="sym-967798"></a>

## FTargetPlatformControlsBase::GetCustomWidgetCreator

Source/Developer/TargetPlatform/Private/TargetPlatformControlsBase.cpp, строка 190 · function

```
TSharedPtr<IDeviceManagerCustomPlatformWidgetCreator> FTargetPlatformControlsBase::GetCustomWidgetCreator() const
```

AST · строки 190–194

```
192 Объявляет — static TSharedPtr<FDeviceBrowserDefaultPlatformWidgetCreator> DefaultWidgetCreator = MakeShared<FDeviceBrowserDefaultPlatformWidgetCreator>();
193 Возвращает DefaultWidgetCreator
```

<a id="sym-967799"></a>

## FTargetPlatformControlsBase::HasDefaultBuildSettings

Source/Developer/TargetPlatform/Private/TargetPlatformControlsBase.cpp, строка 196 · function

```
bool FTargetPlatformControlsBase::HasDefaultBuildSettings() const
```

AST · строки 196–227

```
199 Объявляет — TArray<FString> BoolKeys, IntKeys, StringKeys, BuildKeys;
200 Вызывает BuildKeys.Add(TEXT("bCompileApex"))
201 Вызывает BuildKeys.Add(TEXT("bCompileICU"))
202 Вызывает BuildKeys.Add(TEXT("bCompileSimplygon"))
203 Вызывает BuildKeys.Add(TEXT("bCompileSimplygonSSF"))
204 Вызывает BuildKeys.Add(TEXT("bCompileRecast"))
205 Вызывает BuildKeys.Add(TEXT("bCompileSpeedTree"))
206 Вызывает BuildKeys.Add(TEXT("bCompileWithPluginSupport"))
207 Вызывает BuildKeys.Add(TEXT("bCompilePhysXVehicle"))
208 Вызывает BuildKeys.Add(TEXT("bCompileFreeType"))
209 Вызывает BuildKeys.Add(TEXT("bCompileForSize"))
210 Вызывает BuildKeys.Add(TEXT("bCompileCEF3"))
211 Вызывает BuildKeys.Add(TEXT("bCompileCustomSQLitePlatform"))
213 Если (!DoProjectSettingsMatchDefault(TargetPlatformSettings->IniPlatformName(), TEXT("/Script/BuildSettings.BuildSettings"), &BuildKeys, nullptr, nullptr))
215   Возвращает false
218 Объявляет — FString PlatformSection;
219 Вызывает GetBuildProjectSettingKeys(PlatformSection, BoolKeys, IntKeys, StringKeys)
221 Если (!DoProjectSettingsMatchDefault(TargetPlatformSettings->IniPlatformName(), PlatformSection, &BoolKeys, &IntKeys, &StringKeys))
223   Возвращает false
226 Возвращает true
```

<a id="sym-967800"></a>

## FTargetPlatformControlsBase::DoProjectSettingsMatchDefault

Source/Developer/TargetPlatform/Private/TargetPlatformControlsBase.cpp, строка 229 · function

```
bool FTargetPlatformControlsBase::DoProjectSettingsMatchDefault(const FString & InPlatformName,const FString & InSection,const TArray<FString> * InBoolKeys,const TArray<FString> * InIntKeys,const TArray<FString> * InStringKeys)
```

AST · строки 229–279

```
231 Объявляет — FConfigFile ProjIni;
232 Объявляет — FConfigFile DefaultIni;
233 Вызывает FConfigCacheIni::LoadLocalIniFile(ProjIni, TEXT("Engine"), true, *InPlatformName, true)
234 Вызывает FConfigCacheIni::LoadExternalIniFile(DefaultIni, TEXT("Engine"), *FPaths::EngineConfigDir(), *FPaths::EngineConfigDir(), true, NULL, true)
236 Если (InBoolKeys != NULL)
238   Цикл — for (int Index = 0; Index < InBoolKeys->Num(); ++Index)
240     Объявляет — FString Default(TEXT("False")), Project(TEXT("False"));
241     Вызывает DefaultIni.GetString(*InSection, *((*InBoolKeys)[Index]), Default)
242     Вызывает ProjIni.GetString(*InSection, *((*InBoolKeys)[Index]), Project)
243     Если (Default.Compare(Project, ESearchCase::IgnoreCase))
245       Возвращает false
250 Если (InIntKeys != NULL)
252   Цикл — for (int Index = 0; Index < InIntKeys->Num(); ++Index)
254     Объявляет — int64 Default(0), Project(0);
255     Вызывает DefaultIni.GetInt64(*InSection, *((*InIntKeys)[Index]), Default)
256     Вызывает ProjIni.GetInt64(*InSection, *((*InIntKeys)[Index]), Project)
257     Если (Default != Project)
259       Возвращает false
264 Если (InStringKeys != NULL)
266   Цикл — for (int Index = 0; Index < InStringKeys->Num(); ++Index)
268     Объявляет — FString Default(TEXT("False")), Project(TEXT("False"));
269     Вызывает DefaultIni.GetString(*InSection, *((*InStringKeys)[Index]), Default)
270     Вызывает ProjIni.GetString(*InSection, *((*InStringKeys)[Index]), Project)
271     Если (Default.Compare(Project, ESearchCase::IgnoreCase))
273       Возвращает false
278 Возвращает true
```

<a id="sym-967801"></a>

## FTargetPlatformControlsBase::FTargetPlatformControlsBase

Source/Developer/TargetPlatform/Private/TargetPlatformControlsBase.cpp, строка 281 · function

```
FTargetPlatformControlsBase::FTargetPlatformControlsBase(const PlatformInfo::FTargetPlatformInfo * const InPlatformInfo,ITargetPlatformSettings * TargetPlatformSettings)
```

AST · строки 281–295

```
282 Инициализирует — : ITargetPlatformControls(TargetPlatformSettings) , PlatformInfo(InPlatformInfo)
285 Вызывает checkf(PlatformInfo, TEXT("Null PlatformInfo was passed to FTargetPlatformControlsBase. Check the static IsUsable function before creating this object. See FWindowsTargetPlatformModule::GetTargetPlatform()"))
287 Записывает в PlatformOrdinal значение AssignPlatformOrdinal(*this)
289 Ветка препроцессора — #if WITH_ENGINE
291   Записывает в AudioFormatSettings значение MakePimpl<Audio::FAudioFormatSettings>( FConfigCacheIni::ForPlatform(InPlatformInfo->IniPlatformName), GEngineIni, InPlatformInfo->IniPlatformName.ToString())
```

<a id="sym-967802"></a>

## FTargetPlatformControlsBase::GetAudioFormatSettings

Source/Developer/TargetPlatform/Private/TargetPlatformControlsBase.cpp, строка 299 · function

```
const Audio::FAudioFormatSettings & FTargetPlatformControlsBase::GetAudioFormatSettings() const
```

Границы Ctags с фрагментами · строки 299–303

```
301 Операция — check(AudioFormatSettings.IsValid()) return *AudioFormatSettings
```

<a id="sym-967803"></a>

## FTargetPlatformControlsBase::GetWaveFormat

Source/Developer/TargetPlatform/Private/TargetPlatformControlsBase.cpp, строка 305 · function

```
FName FTargetPlatformControlsBase::GetWaveFormat(const class USoundWave * InWave) const
```

AST · строки 305–308

```
307 Возвращает GetAudioFormatSettings().GetWaveFormat(InWave)
```

<a id="sym-967804"></a>

## FTargetPlatformControlsBase::GetAllWaveFormats

Source/Developer/TargetPlatform/Private/TargetPlatformControlsBase.cpp, строка 310 · function

```
void FTargetPlatformControlsBase::GetAllWaveFormats(TArray<FName> & OutFormats) const
```

AST · строки 310–313

```
312 Вызывает GetAudioFormatSettings().GetAllWaveFormats(OutFormats)
```

<a id="sym-967805"></a>

## FTargetPlatformControlsBase::GetWaveFormatModuleHints

Source/Developer/TargetPlatform/Private/TargetPlatformControlsBase.cpp, строка 315 · function

```
void FTargetPlatformControlsBase::GetWaveFormatModuleHints(TArray<FName> & OutModuleNames) const
```

AST · строки 315–318

```
317 Вызывает GetAudioFormatSettings().GetWaveFormatModuleHints(OutModuleNames)
```

<a id="sym-967806"></a>

## FTargetPlatformControlsBase::GetTextureSizeLimitsDefault

Source/Developer/TargetPlatform/Private/TargetPlatformControlsBase.cpp, строка 320 · function

```
void FTargetPlatformControlsBase::GetTextureSizeLimitsDefault(FConfigCacheIni * ConfigSystem,uint64 & OutMaximumSurfaceBytes,uint64 & OutMaximumPackageBytes)
```

AST · строки 320–342

```
322 Записывает в OutMaximumSurfaceBytes значение 1ULL << 31
324 Записывает в OutMaximumPackageBytes значение 1ULL << 31
326 Ветка препроцессора — #if 0
328   Записывает в OutMaximumSurfaceBytes значение 32 * 1024 * 1024
329   Записывает в OutMaximumPackageBytes значение OutMaximumSurfaceBytes * 2
332 Объявляет — int64 MaxChunkSize = 0;
333 Если ( ConfigSystem->GetInt64(TEXT("/Script/UnrealEd.ProjectPackagingSettings"), TEXT("MaxChunkSize"), MaxChunkSize, GGameIni) && MaxChunkSize != 0 )
336   Вызывает check( MaxChunkSize > 0 )
338   Записывает в OutMaximumPackageBytes значение FMath::Min<uint64>(OutMaximumPackageBytes,MaxChunkSize)
341 Записывает в OutMaximumSurfaceBytes значение FMath::Min<uint64>(OutMaximumSurfaceBytes,OutMaximumPackageBytes)
```

<a id="sym-967807"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Developer/TargetPlatform/Private/TargetPlatformManagerModule.cpp, строка 38 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogTargetPlatformManager,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-967808"></a>

## GetCachedInfoToSaveAfterUBT

Source/Developer/TargetPlatform/Private/TargetPlatformManagerModule.cpp, строка 57 · function

```
FConfigFile & GetCachedInfoToSaveAfterUBT()
```

Границы Ctags · строки 57–61

```
59 Объявляет — static FConfigFile CachedInfoToSaveAfterUBT;
60 Возвращает CachedInfoToSaveAfterUBT
```

<a id="sym-967809"></a>

## IsAutoSDKsEnabled

Source/Developer/TargetPlatform/Private/TargetPlatformManagerModule.cpp, строка 63 · function

```
bool IsAutoSDKsEnabled()
```

AST · строки 63–75

```
65 Ветка препроцессора — #if AUTOSDKS_ENABLED
66   Объявляет — FString SDKPath = FPlatformMisc::GetEnvironmentVariable(UE::AutoSDK::SDKRootEnvVar);
69   Если (SDKPath.Len() != 0)
71     Возвращает true
74 Возвращает false
```

<a id="sym-967810"></a>

## GetProjectPathForUBT

Source/Developer/TargetPlatform/Private/TargetPlatformManagerModule.cpp, строка 77 · function

```
FString GetProjectPathForUBT()
```

AST · строки 77–92

```
79 Если (FPaths::IsProjectFilePathSet())
81   Возвращает FPaths::ConvertRelativePathToFull(FPaths::GetProjectFilePath())
83 Если (FApp::HasProjectName())
85   Объявляет — FString ProjectPath = FPaths::ProjectDir() / FApp::GetProjectName() + TEXT(".uproject");
86   Если (FPaths::FileExists(ProjectPath))
88     Возвращает ProjectPath
91 Возвращает FString()
```

<a id="sym-967811"></a>

## GetSDKInfo

Source/Developer/TargetPlatform/Private/TargetPlatformManagerModule.cpp, строка 95 · function

```
FString GetSDKInfo(const TCHAR * Platform,const TCHAR * Key)
```

AST · строки 95–182

```
102 Объявляет — auto MakeConfigFilename = [Platform](const FString& RootDir) -> FString { FString PlatformExtensionLocation = FString::Printf(TEXT("%s/Platforms/%s/Config/%s_SDK.json"), *RootDir, Platform, Platform); if (FPaths::FileExists(PlatformExtensionLocation)) { return PlatformExtensionLocation; } FString StandardLocation = FString::Printf(TEXT("%s/Config/%s/%s_SDK.json"), *RootDir, Platform, Platform); if (FPaths::FileExists(StandardLocation)) { return StandardLocation; } return TEXT(""); };
117 Объявляет — auto GetJsonObject = [](const FString& Filename) -> TSharedPtr<FJsonObject> { FString FileContents; if (!FFileHelper::LoadFileToString(FileContents, *Filename)) { return nullptr; } TSharedPtr<FJsonObject> Object; TSharedRef<TJsonReader<> > Reader = TJsonReaderFactory<>::Create(FileContents); if (!FJsonSerializer::Deserialize(Reader, Object) || !Object.IsValid()) { return nullptr; } return Object; };
136 Цикл — for (int Pass = 0; Pass < 2; Pass++)
139   Объявляет — FString RootDir = Pass == 0 ? GetProjectPathForUBT() : FPaths::EngineDir();
141   Объявляет — FString InfoFile = RootDir.IsEmpty() ? FString() : MakeConfigFilename(RootDir);
144   Если (InfoFile.IsEmpty())
146     Переходит к следующей итерации — continue;
149   Объявляет — bool bContinueUpToParent;
150   Тело цикла — do
152     Записывает в bContinueUpToParent значение false
155     Объявляет — TSharedPtr<FJsonObject> JsonObj = GetJsonObject(InfoFile);
156     Если (JsonObj != nullptr)
158       Если (JsonObj->HasField(Key))
161         Возвращает JsonObj->GetStringField(Key)
164       Если (JsonObj->HasField(TEXT("ParentSDKFile")))
167         Записывает в InfoFile значение FPaths::GetPath(InfoFile) / JsonObj->GetStringField(TEXT("ParentSDKFile"))
168         Вызывает FPaths::NormalizeFilename(InfoFile)
170         Записывает в bContinueUpToParent значение true
173     Иначе
175       Вызывает UE_LOGF(LogTargetPlatformManager, Error, "Failed to parse SDK json file '%ls'", *InfoFile)
150   Условие продолжения — (bContinueUpToParent)
181 Возвращает FString()
```

<a id="sym-967812"></a>

## GetSDKInfo::__anonea5f3c3d0102

Source/Developer/TargetPlatform/Private/TargetPlatformManagerModule.cpp, строка 103 · function

```
FString GetSDKInfo::__anonea5f3c3d0102(const FString& RootDir)
```

Лямбда AST · строки 103–115

```
102 Захват лямбды — [Platform]
104 Объявляет — FString PlatformExtensionLocation = FString::Printf(TEXT("%s/Platforms/%s/Config/%s_SDK.json"), *RootDir, Platform, Platform);
105 Если (FPaths::FileExists(PlatformExtensionLocation))
107   Возвращает PlatformExtensionLocation
109 Объявляет — FString StandardLocation = FString::Printf(TEXT("%s/Config/%s/%s_SDK.json"), *RootDir, Platform, Platform);
110 Если (FPaths::FileExists(StandardLocation))
112   Возвращает StandardLocation
114 Возвращает TEXT("")
```

<a id="sym-967813"></a>

## GetSDKInfo::__anonea5f3c3d0202

Source/Developer/TargetPlatform/Private/TargetPlatformManagerModule.cpp, строка 118 · function

```
TSharedPtr<FJsonObject> GetSDKInfo::__anonea5f3c3d0202(const FString& Filename)
```

Лямбда AST · строки 118–133

```
117 Захват лямбды — []
119 Объявляет — FString FileContents;
120 Если (!FFileHelper::LoadFileToString(FileContents, *Filename))
122   Возвращает nullptr
125 Объявляет — TSharedPtr<FJsonObject> Object;
126 Объявляет — TSharedRef<TJsonReader<> > Reader = TJsonReaderFactory<>::Create(FileContents);
127 Если (!FJsonSerializer::Deserialize(Reader, Object) || !Object.IsValid())
129   Возвращает nullptr
132 Возвращает Object
```

<a id="sym-967814"></a>

## GetAutoSDKPlatformDir

Source/Developer/TargetPlatform/Private/TargetPlatformManagerModule.cpp, строка 184 · function

```
FString GetAutoSDKPlatformDir(const TCHAR * Platform)
```

AST · строки 184–195

```
186 Объявляет — FString SDKPath = FPlatformMisc::GetEnvironmentVariable(UE::AutoSDK::SDKRootEnvVar);
187 Ветка препроцессора — #if PLATFORM_WINDOWS
188   Объявляет — static FString HostPlatform(TEXT("HostWin64"));
189   Ветка препроцессора — #else
190     Объявляет — static FString HostPlatform = FString::Printf(TEXT("Host%hs"), FPlatformProperties::IniPlatformName());
192 Объявляет — FString AutoSDKPlatform = GetSDKInfo(Platform, TEXT("AutoSDKPlatform"));
194 Возвращает FPaths::Combine(*SDKPath, *HostPlatform, AutoSDKPlatform.Len() > 0 ? *AutoSDKPlatform : Platform)
```

<a id="sym-967815"></a>

## NeedsToRunSetupPlatformsUBT

Source/Developer/TargetPlatform/Private/TargetPlatformManagerModule.cpp, строка 221 · function

```
bool NeedsToRunSetupPlatformsUBT()
```

AST · строки 221–364

```
223 Объявляет — int32 SkipUBTSDKSetupEnvVarValue = FCString::Atoi(*FPlatformMisc::GetEnvironmentVariable(SkipUBTSDKSetupEnvVar));
224 Если (SkipUBTSDKSetupEnvVarValue == 1)
226   Возвращает false
229 Если (!IsAutoSDKsEnabled())
234   Ветка препроцессора — #if IS_PROGRAM
235     Возвращает false
236     Ветка препроцессора — #else
237       Возвращает true
242 Если (GIsBuildMachine)
244   Возвращает true
247 Вызывает SCOPED_BOOT_TIMING("AutoSDKInit - NeedsToRunSetupPlatformsUBT")
249 Объявляет — FString CachedAutoSDKPath = FPaths::ProjectIntermediateDir() / TEXT("CachedAutoSdkInfo.ini");
250 Объявляет — FConfigFile CachedInfo;
251 Вызывает CachedInfo.Read(CachedAutoSDKPath)
254 Объявляет — FString SDKsRoot = FPlatformMisc::GetEnvironmentVariable(UE::AutoSDK::SDKRootEnvVar);
255 Объявляет — FString CachedValue;
256 Вызывает CachedInfo.GetString(TEXT("Global"), TEXT("SDKsRoot"), CachedValue)
257 Вызывает GetCachedInfoToSaveAfterUBT().SetString(TEXT("Global"), TEXT("SDKsRoot"), *SDKsRoot)
260 Объявляет — bool bNeedsToRun = false;
261 Если (SDKsRoot != CachedValue)
263   Вызывает UE_LOGF(LogTargetPlatformManager, Log, "Running UBT for AutoSDK init because the value of %ls changed", UE::AutoSDK::SDKRootEnvVar)
264   Записывает в bNeedsToRun значение true
267 Перебор — for (const TPair<FName, FDataDrivenPlatformInfo>& Pair : FDataDrivenPlatformInfoRegistry::GetAllPlatformInfos())
270   Если (!Pair.Value.bEnabledForUse || Pair.Value.bIsFakePlatform || Pair.Value.AutoSDKPath.IsEmpty())
272     Переходит к следующей итерации — continue;
276   Объявляет — FString PlatformName = Pair.Key.ToString();
277   Объявляет — FString AutoSDKVersion = GetSDKInfo(*PlatformName, TEXT("AutoSDKDirectory"));
278   Если (AutoSDKVersion.IsEmpty())
280     Записывает в AutoSDKVersion значение GetSDKInfo(*PlatformName, TEXT("MainVersion"))
282   Вызывает CachedInfo.GetString(*PlatformName, TEXT("AutoSDKDirectory"), CachedValue)
283   Вызывает GetCachedInfoToSaveAfterUBT().SetString(*PlatformName, TEXT("AutoSDKDirectory"), *AutoSDKVersion)
285   Если (AutoSDKVersion != CachedValue)
287     Вызывает UE_LOGF(LogTargetPlatformManager, Log, "Running UBT for AutoSDK init because AutoSDK version for %ls changed", *PlatformName)
288     Записывает в bNeedsToRun значение true
291   Объявляет — FString TargetSDKRoot = GetAutoSDKPlatformDir(*PlatformName);
294   Ветка препроцессора — #if PLATFORM_WINDOWS
295     Объявляет — FString SetupScript = TargetSDKRoot / AutoSDKVersion / "setup.bat";
296     Ветка препроцессора — #else
297       Объявляет — FString SetupScript = TargetSDKRoot / AutoSDKVersion / "setup.sh";
299   Объявляет — bool bSetupScriptExists = FPaths::FileExists(SetupScript);
300   Объявляет — bool bCachedValue;
301   Вызывает CachedInfo.GetBool(*PlatformName, TEXT("bSetupScriptExists"), bCachedValue)
302   Вызывает GetCachedInfoToSaveAfterUBT().SetBool(*PlatformName, TEXT("bSetupScriptExists"), bSetupScriptExists)
303   Если (bSetupScriptExists != bCachedValue)
305     Вызывает UE_LOGF(LogTargetPlatformManager, Log, "Running UBT for AutoSDK init because the existence of %ls changed", *SetupScript)
306     Записывает в bNeedsToRun значение true
310   Если (bSetupScriptExists)
314     Объявляет — TArray<FString> FileLines;
315     Объявляет — bool bIsManualInstall = false;
316     Если (FFileHelper::LoadFileToStringArray(FileLines, *(TargetSDKRoot / UE::AutoSDK::SDKInstallManifestFileName)) && FileLines.Num() > 1)
319       Если (FileLines[1] == TEXT("ManualSDK"))
321         Записывает в bIsManualInstall значение true
323       Если (FileLines[0] != AutoSDKVersion && !bIsManualInstall)
325         Вызывает UE_LOGF(LogTargetPlatformManager, Log, "Running UBT for AutoSDK init because the installed version of %ls doesn't match the required version", *PlatformName)
326         Записывает в bNeedsToRun значение true
329     Иначе
331       Вызывает UE_LOGF(LogTargetPlatformManager, Log, "Running UBT for AutoSDK init because the the file %ls is invalid", *(TargetSDKRoot / UE::AutoSDK::SDKInstallManifestFileName))
332       Записывает в bNeedsToRun значение true
335     Если (!bIsManualInstall)
339       Объявляет — FString InstalledScriptVersion;
340       Объявляет — FString RequiredScriptVersion;
341       Если (!FFileHelper::LoadFileToString(RequiredScriptVersion, *(TargetSDKRoot / AutoSDKVersion / UE::AutoSDK::SDKRequiredScriptVersionFileName)))
343         Записывает в RequiredScriptVersion значение TEXT("UnspecifiedScriptVersion")
345       Если (!FFileHelper::LoadFileToString(InstalledScriptVersion, *(TargetSDKRoot / UE::AutoSDK::SDKLastScriptRunVersionFileName)) || RequiredScriptVersion.TrimStartAndEnd() != InstalledScriptVersion.TrimStartAndEnd())
348         Вызывает UE_LOGF(LogTargetPlatformManager, Log, "Running UBT for AutoSDK init because the last run script version in %ls doesn't match required (%ls !- %ls)", *(TargetSDKRoot / UE::AutoSDK::SDKLastScriptRunVersionFileName), *InstalledScriptVersion, *RequiredScriptVersion)
349         Записывает в bNeedsToRun значение true
354     Если (!bIsManualInstall && !FPaths::FileExists(*(TargetSDKRoot / UE::AutoSDK::SDKEnvironmentVarsFile)))
356       Вызывает UE_LOGF(LogTargetPlatformManager, Log, "Running UBT for AutoSDK init because the file %ls is missing", *(TargetSDKRoot / UE::AutoSDK::SDKEnvironmentVarsFile))
357       Записывает в bNeedsToRun значение true
362 Вызывает UE_LOGFMT(LogTargetPlatformManager, Log, "{CachedAutoSDKPath} is {Status}", CachedAutoSDKPath, bNeedsToRun ? "out-of-date" : "up-to-date")
363 Возвращает bNeedsToRun
```

<a id="sym-967816"></a>

## LaunchUBTValidatePlatformsProc

Source/Developer/TargetPlatform/Private/TargetPlatformManagerModule.cpp, строка 366 · function

```
void LaunchUBTValidatePlatformsProc(FName PlatformName=NAME_None)
```

AST · строки 366–402

```
368 Объявляет — FString UBTParams(TEXT("-Mode=ValidatePlatforms -OutputSDKs "));
369 Если (PlatformName == NAME_None)
371   Обновляет UBTParams операцией += с TEXT(" -AllPlatforms ")
373 Иначе
375   Обновляет UBTParams операцией += с FString::Printf(TEXT("  -Platforms=%s "), *(PlatformName.ToString()))
378 Если (FString Project = GetProjectPathForUBT(); Project.Len() > 0)
380   Обновляет UBTParams операцией += с FString::Printf(TEXT(" -project=\"%s\""), *Project)
385 Объявляет — FString LogFile = FPaths::Combine(FPaths::ProjectLogDir(), "AutoSDKInfo.txt");
386 Объявляет — FString AbsLogFile = IFileManager::Get().ConvertToAbsolutePathForExternalAppForWrite(*LogFile);
387 Обновляет UBTParams операцией += с FString::Printf(TEXT(" -log=\"%s\" -verbose -timestamps"), *AbsLogFile)
390 Если (FParse::Param(FCommandLine::Get(), TEXT("Multiprocess")) == false && NeedsToRunSetupPlatformsUBT())
392   Объявляет — int32 UBTReturnCode = -1;
394   Объявляет — void* ReadPipe = nullptr;
395   Объявляет — void* WritePipe = nullptr;
396   Записывает в SDKSetupUBTProc значение FDesktopPlatformModule::Get()->InvokeUnrealBuildToolAsync(UBTParams, *GLog, ReadPipe, WritePipe, true)
397   Если (!SDKSetupUBTProc.IsValid())
399     Вызывает UE_LOGF(LogTargetPlatformManager, Warning, "AutoSDK is enabled (UE_SDKS_ROOT is set), but failed to run UBT to check SDK status! Check your installation.")
```

<a id="sym-967817"></a>

## __anonea5f3c3d0302

Source/Developer/TargetPlatform/Private/TargetPlatformManagerModule.cpp, строка 406 · function

```
__anonea5f3c3d0302
```

Лямбда AST · строки 406–409

```
405 Захват лямбды — []
407 Вызывает SCOPED_BOOT_TIMING("AutoSDKInit - DelayedAutoRegisterHelper")
408 Вызывает LaunchUBTValidatePlatformsProc()
```

<a id="sym-967818"></a>

## ITargetPlatform::AssignPlatformOrdinal

Source/Developer/TargetPlatform/Private/TargetPlatformManagerModule.cpp, строка 423 · function

```
int32 ITargetPlatform::AssignPlatformOrdinal(const ITargetPlatform & Platform)
```

AST · строки 423–433

```
425 Вызывает check(PlatformCounter < MaxPlatformCount)
427 Объявляет — const int32 Ordinal = PlatformCounter++;
429 Вызывает check(TargetPlatformArray[Ordinal] == nullptr)
430 Записывает в TargetPlatformArray[Ordinal] значение &Platform
432 Возвращает Ordinal
```

<a id="sym-967819"></a>

## ITargetPlatformControls::AssignPlatformOrdinal

Source/Developer/TargetPlatform/Private/TargetPlatformManagerModule.cpp, строка 434 · function

```
int32 ITargetPlatformControls::AssignPlatformOrdinal(const ITargetPlatformControls & Platform)
```

AST · строки 434–444

```
436 Вызывает check(PlatformControlsCounter < MaxPlatformCount)
438 Объявляет — const int32 Ordinal = PlatformControlsCounter++;
440 Вызывает check(TargetPlatformControlsArray[Ordinal] == nullptr)
441 Записывает в TargetPlatformControlsArray[Ordinal] значение &Platform
443 Возвращает Ordinal
```

<a id="sym-967820"></a>

## ITargetPlatformControls::GetPlatformFromOrdinal

Source/Developer/TargetPlatform/Private/TargetPlatformManagerModule.cpp, строка 446 · function

```
const ITargetPlatformControls * ITargetPlatformControls::GetPlatformFromOrdinal(int32 Ordinal)
```

AST · строки 446–451

```
448 Вызывает check(Ordinal < PlatformControlsCounter)
450 Возвращает TargetPlatformControlsArray[Ordinal]
```

<a id="sym-967821"></a>

## ITargetDevice::GetPlatformSettings

Source/Developer/TargetPlatform/Private/TargetPlatformManagerModule.cpp, строка 453 · function

```
const class ITargetPlatformSettings & ITargetDevice::GetPlatformSettings() const
```

Границы Ctags · строки 453–456

```
455 Возвращает *(GetTargetPlatform().GetTargetPlatformSettings())
```

<a id="sym-967822"></a>

## ITargetDevice::GetPlatformControls

Source/Developer/TargetPlatform/Private/TargetPlatformManagerModule.cpp, строка 457 · function

```
const class ITargetPlatformControls & ITargetDevice::GetPlatformControls() const
```

Границы Ctags · строки 457–460

```
459 Возвращает *(GetTargetPlatform().GetTargetPlatformControls())
```

<a id="sym-967823"></a>

## ITargetPlatform::OnDeviceDiscovered

Source/Developer/TargetPlatform/Private/TargetPlatformManagerModule.cpp, строка 462 · function

```
ITargetPlatform::FOnTargetDeviceDiscovered & ITargetPlatform::OnDeviceDiscovered()
```

Границы Ctags · строки 462–466

```
464 Объявляет — static FOnTargetDeviceDiscovered Delegate;
465 Возвращает Delegate
```

<a id="sym-967824"></a>

## ITargetPlatform::OnDeviceLost

Source/Developer/TargetPlatform/Private/TargetPlatformManagerModule.cpp, строка 468 · function

```
ITargetPlatform::FOnTargetDeviceLost & ITargetPlatform::OnDeviceLost()
```

Границы Ctags · строки 468–472

```
470 Объявляет — static FOnTargetDeviceLost Delegate;
471 Возвращает Delegate
```

<a id="sym-967825"></a>

## ITargetPlatformControls::OnDeviceDiscovered

Source/Developer/TargetPlatform/Private/TargetPlatformManagerModule.cpp, строка 474 · function

```
ITargetPlatformControls::FOnTargetDeviceDiscovered & ITargetPlatformControls::OnDeviceDiscovered()
```

Границы Ctags · строки 474–478

```
476 Объявляет — static FOnTargetDeviceDiscovered Delegate;
477 Возвращает Delegate
```

<a id="sym-967826"></a>

## ITargetPlatformControls::OnDeviceLost

Source/Developer/TargetPlatform/Private/TargetPlatformManagerModule.cpp, строка 480 · function

```
ITargetPlatformControls::FOnTargetDeviceLost & ITargetPlatformControls::OnDeviceLost()
```

Границы Ctags · строки 480–484

```
482 Объявляет — static FOnTargetDeviceLost Delegate;
483 Возвращает Delegate
```

<a id="sym-967827"></a>

## FTargetPlatformManagerModule::SDKSetup

Source/Developer/TargetPlatform/Private/TargetPlatformManagerModule.cpp, строка 492 · function

```
void FTargetPlatformManagerModule::SDKSetup(FName InPlatformName=NAME_None)
```

AST · строки 492–588

```
494 Если (SDKSetupUBTProc.IsValid())
496   Вызывает SCOPED_BOOT_TIMING("AutoSDKInit - WaitForUBTProc")
498   Вызывает FPlatformProcess::WaitForProc(SDKSetupUBTProc)
500   Объявляет — FString LogFile = FPaths::Combine(FPaths::ProjectLogDir(), "AutoSDKInfo.txt");
501   Объявляет — FString AbsLogFile = IFileManager::Get().ConvertToAbsolutePathForExternalAppForWrite(*LogFile);
503   Объявляет — TArray<FString> Lines;
505   Объявляет — bool bIsAutoSDKEnabled = IsAutoSDKsEnabled();
506   Если (FFileHelper::LoadFileToStringArray(Lines, *AbsLogFile) && !bIsAutoSDKEnabled)
508     Объявляет — TMap<FName, FName> UBTNameToIniPlatformName;
509     Перебор — for (auto Pair : FDataDrivenPlatformInfoRegistry::GetAllPlatformInfos())
511       Объявляет — FName PlatformName = Pair.Key;
512       Если (InPlatformName == PlatformName || InPlatformName == NAME_None)
514         Объявляет — const FDataDrivenPlatformInfo& Info = Pair.Value;
515         Вызывает UBTNameToIniPlatformName.Add(Info.UBTPlatformName, PlatformName)
519     Цикл — for (int Index = 0; Index < Lines.Num(); ++Index)
521       Объявляет — FString Item = Lines[Index];
522       Объявляет — FString ValidateTag = TEXT("##PlatformValidate: ");
523       Объявляет — int32 StartIndex = Item.Find(ValidateTag, ESearchCase::IgnoreCase);
524       Если (StartIndex != INDEX_NONE)
526         Обновляет StartIndex операцией += с ValidateTag.Len()
527         Объявляет — int32 EndIndex = Item.Find(TEXT(" "), ESearchCase::IgnoreCase, ESearchDir::FromStart, StartIndex);
528         Объявляет — bool bIsSDKValid = !Item.Contains(TEXT("INVALID"));
529         Если (EndIndex != INDEX_NONE)
531           Объявляет — FName UBTName = FName(Item.Mid(StartIndex, EndIndex - StartIndex));
532           Объявляет — FName* IniPlatformName = UBTNameToIniPlatformName.Find(UBTName);
533           Если (IniPlatformName != nullptr)
535             Вызывает PlatformsSetup.Add(*IniPlatformName, bIsSDKValid)
542   Объявляет — int32 ReturnCode = 0;
544   Вызывает FPlatformProcess::GetProcReturnCode(SDKSetupUBTProc, &ReturnCode)
545   Вызывает FPlatformProcess::CloseProc(SDKSetupUBTProc)
546   Вызывает SDKSetupUBTProc.Reset()
547   Если (IsAutoSDKsEnabled() && ReturnCode == 0)
550     Вызывает GetCachedInfoToSaveAfterUBT().Write(*(FPaths::ProjectIntermediateDir() / TEXT("CachedAutoSdkInfo.ini")))
553   Вызывает UE_LOGFMT(LogTargetPlatformManager, Log, "UBT AutoSDK ReturnCode: {ReturnCode}", ReturnCode)
558 Вызывает SCOPED_BOOT_TIMING("AutoSDKInit - SetupAutoSDK")
559 Если (IsAutoSDKsEnabled())
561   Перебор — for (auto Pair : FDataDrivenPlatformInfoRegistry::GetAllPlatformInfos())
563     Объявляет — FName PlatformName = Pair.Key;
564     Если (InPlatformName == PlatformName || InPlatformName == NAME_None)
566       Если (Pair.Value.AutoSDKPath.Len() > 0)
568         Вызывает SetupAutoSDK(Pair.Value.AutoSDKPath)
573 Иначе
573   Если (!NeedsToRunSetupPlatformsUBT())
576     Перебор — for (auto Pair : FDataDrivenPlatformInfoRegistry::GetAllPlatformInfos())
578       Объявляет — FName PlatformName = Pair.Key;
579       Вызывает PlatformsSetup.Add(PlatformName, true)
583 Объявляет — FString ManualSDKEnvironmentVarsPath = FPaths::EngineIntermediateDir() / FString(TEXT("ManualSDKEnvVars.txt"));
584 Если (IFileManager::Get().FileExists(*ManualSDKEnvironmentVarsPath))
586   Вызывает SetupEnvironmentFromManualSDK(ManualSDKEnvironmentVarsPath)
```

<a id="sym-967828"></a>

## FTargetPlatformManagerModule::FTargetPlatformManagerModule

Source/Developer/TargetPlatform/Private/TargetPlatformManagerModule.cpp, строка 593 · function

```
FTargetPlatformManagerModule::FTargetPlatformManagerModule()
```

AST · строки 593–599

```
594 Инициализирует — : bRestrictFormatsToRuntimeOnly(false) , bForceCacheUpdate(true) , bHasInitErrors(false) , bIgnoreFirstDelegateCall(true)
598 Пустое тело функции.
```

<a id="sym-967829"></a>

## FTargetPlatformManagerModule::~FTargetPlatformManagerModule

Source/Developer/TargetPlatform/Private/TargetPlatformManagerModule.cpp, строка 602 · function

```
FTargetPlatformManagerModule::~FTargetPlatformManagerModule()
```

AST · строки 602–608

```
604 Если (bIsInitialized)
606   Вызывает FModuleManager::Get().OnModulesChanged().RemoveAll(this)
```

<a id="sym-967830"></a>

## FTargetPlatformManagerModule::Initialize

Source/Developer/TargetPlatform/Private/TargetPlatformManagerModule.cpp, строка 611 · function

```
void FTargetPlatformManagerModule::Initialize()
```

AST · строки 611–631

```
613 Если (bIsInitialized)
615   Завершает вызов без значения
618 Записывает в bIsInitialized значение true
620 Ветка препроцессора — #if WITH_EDITOR && UE_WITH_TURNKEY_SUPPORT
621   Вызывает ITurnkeySupportModule::Get().UpdateSdkInfo()
624 Вызывает SDKSetup()
626 Записывает в TextureFormatManager значение FModuleManager::LoadModulePtr<ITextureFormatManagerModule>("TextureFormat")
628 Вызывает Invalidate()
630 Вызывает FModuleManager::Get().OnModulesChanged().AddRaw(this, &FTargetPlatformManagerModule::ModulesChangesCallback)
```

<a id="sym-967831"></a>

## FTargetPlatformManagerModule::HasInitErrors

Source/Developer/TargetPlatform/Private/TargetPlatformManagerModule.cpp, строка 637 · function

```
bool FTargetPlatformManagerModule::HasInitErrors(FString * OutErrorMessages) const
```

AST · строки 637–644

```
639 Если (OutErrorMessages)
641   Записывает в *OutErrorMessages значение InitErrorMessages
643 Возвращает bHasInitErrors
```

<a id="sym-967832"></a>

## FTargetPlatformManagerModule::Invalidate

Source/Developer/TargetPlatform/Private/TargetPlatformManagerModule.cpp, строка 646 · function

```
void FTargetPlatformManagerModule::Invalidate()
```

AST · строки 646–661

```
648 Записывает в bForceCacheUpdate значение true
649 Вызывает GetActiveTargetPlatforms()
651 Записывает в bForceCacheUpdate значение false
654 Если (!bHasInitErrors)
656   Вызывает GetAudioFormats()
657   Вызывает GetShaderFormats()
660 Вызывает OnTargetPlatformsInvalidated.Broadcast()
```

<a id="sym-967833"></a>

## FTargetPlatformManagerModule::GetOnTargetPlatformsInvalidatedDelegate

Source/Developer/TargetPlatform/Private/TargetPlatformManagerModule.cpp, строка 663 · function

```
FOnTargetPlatformsInvalidated & FTargetPlatformManagerModule::GetOnTargetPlatformsInvalidatedDelegate()
```

Границы Ctags · строки 663–666

```
665 Возвращает OnTargetPlatformsInvalidated
```

<a id="sym-967834"></a>

## FTargetPlatformManagerModule::GetTargetPlatforms

Source/Developer/TargetPlatform/Private/TargetPlatformManagerModule.cpp, строка 668 · function

```
const TArray<ITargetPlatform * > & FTargetPlatformManagerModule::GetTargetPlatforms()
```

Границы Ctags · строки 668–676

```
670 Если (Platforms.Num() == 0 || bForceCacheUpdate)
672   Вызывает DiscoverAvailablePlatforms()
675 Возвращает Platforms
```

<a id="sym-967835"></a>

## FTargetPlatformManagerModule::GetTargetPlatformControls

Source/Developer/TargetPlatform/Private/TargetPlatformManagerModule.cpp, строка 678 · function

```
const TArray<ITargetPlatformControls * > & FTargetPlatformManagerModule::GetTargetPlatformControls()
```

Границы Ctags · строки 678–686

```
680 Если (PlatformControls.Num() == 0 || bForceCacheUpdate)
682   Вызывает DiscoverAvailablePlatforms()
685 Возвращает PlatformControls
```

<a id="sym-967836"></a>

## FTargetPlatformManagerModule::GetTargetPlatformSettings

Source/Developer/TargetPlatform/Private/TargetPlatformManagerModule.cpp, строка 688 · function

```
const TArray<ITargetPlatformSettings * > & FTargetPlatformManagerModule::GetTargetPlatformSettings()
```

Границы Ctags · строки 688–696

```
690 Если (PlatformSettings.Num() == 0 || bForceCacheUpdate)
692   Вызывает DiscoverAvailablePlatforms()
695 Возвращает PlatformSettings
```

<a id="sym-967837"></a>

## FTargetPlatformManagerModule::FindTargetDevice

Source/Developer/TargetPlatform/Private/TargetPlatformManagerModule.cpp, строка 698 · function

```
ITargetDevicePtr FTargetPlatformManagerModule::FindTargetDevice(const FTargetDeviceId & DeviceId)
```

AST · строки 698–708

```
700 Объявляет — ITargetPlatform* Platform = FindTargetPlatform(DeviceId.GetPlatformName());
702 Если (Platform != nullptr)
704   Возвращает Platform->GetDevice(DeviceId)
707 Возвращает nullptr
```

<a id="sym-967838"></a>

## FTargetPlatformManagerModule::FindTargetPlatform

Source/Developer/TargetPlatform/Private/TargetPlatformManagerModule.cpp, строка 710 · function

```
ITargetPlatform * FTargetPlatformManagerModule::FindTargetPlatform(FStringView Name)
```

AST · строки 710–720

```
712 Вызывает GetTargetPlatforms()
714 Если (ITargetPlatform** Platform = PlatformsByName.Find(FName(Name)))
716   Возвращает *Platform
719 Возвращает nullptr
```

<a id="sym-967839"></a>

## FTargetPlatformManagerModule::FindTargetPlatform

Source/Developer/TargetPlatform/Private/TargetPlatformManagerModule.cpp, строка 722 · function

```
ITargetPlatform * FTargetPlatformManagerModule::FindTargetPlatform(FName Name)
```

AST · строки 722–732

```
724 Вызывает GetTargetPlatforms()
726 Если (ITargetPlatform** Platform = PlatformsByName.Find(Name))
728   Возвращает *Platform
731 Возвращает nullptr
```

<a id="sym-967840"></a>

## FTargetPlatformManagerModule::FindTargetPlatform

Source/Developer/TargetPlatform/Private/TargetPlatformManagerModule.cpp, строка 734 · function

```
ITargetPlatform * FTargetPlatformManagerModule::FindTargetPlatform(const TCHAR * Name)
```

AST · строки 734–737

```
736 Возвращает FindTargetPlatform(FName(Name))
```

<a id="sym-967841"></a>

## FTargetPlatformManagerModule::FindTargetPlatformWithSupport

Source/Developer/TargetPlatform/Private/TargetPlatformManagerModule.cpp, строка 739 · function

```
ITargetPlatform * FTargetPlatformManagerModule::FindTargetPlatformWithSupport(FName SupportType,FName RequiredSupportedValue)
```

AST · строки 739–757

```
743 Цикл — for (int Pass = 0; Pass < 2; Pass++)
745   Объявляет — const TArray<ITargetPlatform*>& TargetPlatforms = (Pass == 0) ? GetActiveTargetPlatforms() : GetTargetPlatforms();
747   Цикл — for (int32 Index = 0; Index < TargetPlatforms.Num(); Index++)
749     Если (TargetPlatforms[Index]->SupportsValueForType(SupportType, RequiredSupportedValue))
751       Возвращает TargetPlatforms[Index]
756 Возвращает nullptr
```

<a id="sym-967842"></a>

## FTargetPlatformManagerModule::GetCookingTargetPlatforms

Source/Developer/TargetPlatform/Private/TargetPlatformManagerModule.cpp, строка 759 · function

```
const TArray<ITargetPlatform * > & FTargetPlatformManagerModule::GetCookingTargetPlatforms()
```

Возвращает результат GetActiveTargetPlatforms без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 759–762

```
761 Возвращает GetActiveTargetPlatforms()
```

<a id="sym-967843"></a>

## FTargetPlatformManagerModule::GetActiveTargetPlatforms

Source/Developer/TargetPlatform/Private/TargetPlatformManagerModule.cpp, строка 764 · function

```
const TArray<ITargetPlatform * > & FTargetPlatformManagerModule::GetActiveTargetPlatforms()
```

Границы Ctags · строки 764–790

```
766 Объявляет — static bool bInitialized = false;
767 Объявляет — static FRWLock InitializedLock;
768 Объявляет — static TArray<ITargetPlatform*> Results;
772 Объявляет — FRWScopeLock InitializedLockGuard(InitializedLock, FRWScopeLockType::SLT_ReadOnly);
773 Если (bInitialized && !bForceCacheUpdate)
775   Возвращает Results
781 Объявляет — FRWScopeLock InitializedLockGuard(InitializedLock, FRWScopeLockType::SLT_Write);
783 Если (!bInitialized || bForceCacheUpdate)
785   Записывает в bInitialized значение InitializeActiveTargetPlatforms(Results)
789 Возвращает Results
```

<a id="sym-967844"></a>

## FTargetPlatformManagerModule::RestrictFormatsToRuntimeOnly

Source/Developer/TargetPlatform/Private/TargetPlatformManagerModule.cpp, строка 792 · function

```
bool FTargetPlatformManagerModule::RestrictFormatsToRuntimeOnly()
```

AST · строки 792–797

```
794 Вызывает GetActiveTargetPlatforms()
796 Возвращает bRestrictFormatsToRuntimeOnly
```

<a id="sym-967845"></a>

## FTargetPlatformManagerModule::GetRunningTargetPlatform

Source/Developer/TargetPlatform/Private/TargetPlatformManagerModule.cpp, строка 799 · function

```
ITargetPlatform * FTargetPlatformManagerModule::GetRunningTargetPlatform()
```

AST · строки 799–842

```
801 Объявляет — static bool bInitialized = false;
802 Объявляет — static FRWLock InitializedLock;
803 Объявляет — static ITargetPlatform* Result = nullptr;
807 Объявляет — FRWScopeLock InitializedLockGuard(InitializedLock, FRWScopeLockType::SLT_ReadOnly);
808 Если (bInitialized && !bForceCacheUpdate)
810   Возвращает Result
816 Объявляет — FRWScopeLock InitializedLockGuard(InitializedLock, FRWScopeLockType::SLT_Write);
818 Если (!bInitialized || bForceCacheUpdate)
820   Записывает в Result значение nullptr
822   Объявляет — const TArray<ITargetPlatform*>& TargetPlatforms = GetTargetPlatforms();
824   Цикл — for (int32 Index = 0; Index < TargetPlatforms.Num(); Index++)
826     Если (TargetPlatforms[Index]->IsRunningPlatform())
829       Вызывает checkf((Result == nullptr), TEXT("Found multiple running platforms.\n\t%s\nand\n\t%s"), *Result->PlatformName(), *TargetPlatforms[Index]->PlatformName() )
834       Записывает в Result значение TargetPlatforms[Index]
835       Записывает в bInitialized значение (Result != nullptr)
841 Возвращает Result
```

<a id="sym-967846"></a>

## FTargetPlatformManagerModule::GetFormatsWithHints

Source/Developer/TargetPlatform/Private/TargetPlatformManagerModule.cpp, строка 845 · function

```
const TArray<const FormatType * > & FTargetPlatformManagerModule::GetFormatsWithHints()
```

Границы Ctags · строки 845–872

```
847 Объявляет — static bool bInitialized = false;
848 Объявляет — static FRWLock InitializedLock;
849 Объявляет — static TArray<const FormatType*> Results;
853 Объявляет — FRWScopeLock InitializedLockGuard(InitializedLock, FRWScopeLockType::SLT_ReadOnly);
854 Если (bInitialized && !bForceCacheUpdate)
856   Возвращает Results
862 Объявляет — FRWScopeLock InitializedLockGuard(InitializedLock, FRWScopeLockType::SLT_Write);
864 Если (!bInitialized || bForceCacheUpdate)
866   Вызывает InitializeFormatsWithHints<FormatType, FormatModuleType, HelperType>(Results)
867   Записывает в bInitialized значение true
871 Возвращает Results
```

<a id="sym-967847"></a>

## FTargetPlatformManagerModule::FAudioHintHelper::GetFormatFromModule

Source/Developer/TargetPlatform/Private/TargetPlatformManagerModule.cpp, строка 876 · function

```
IAudioFormat * FTargetPlatformManagerModule::FAudioHintHelper::GetFormatFromModule(IAudioFormatModule * Module)
```

Возвращает результат Module->GetAudioFormat без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 876–879

```
878 Возвращает Module->GetAudioFormat()
```

<a id="sym-967848"></a>

## FTargetPlatformManagerModule::FAudioHintHelper::GetAllModuleWildcard

Source/Developer/TargetPlatform/Private/TargetPlatformManagerModule.cpp, строка 880 · function

```
const TCHAR * FTargetPlatformManagerModule::FAudioHintHelper::GetAllModuleWildcard()
```

Возвращает результат TEXT с аргументами "*AudioFormat*". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 880–883

```
882 Возвращает TEXT("*AudioFormat*")
```

<a id="sym-967849"></a>

## FTargetPlatformManagerModule::FAudioHintHelper::GetFormatDesc

Source/Developer/TargetPlatform/Private/TargetPlatformManagerModule.cpp, строка 884 · function

```
const TCHAR * FTargetPlatformManagerModule::FAudioHintHelper::GetFormatDesc()
```

Возвращает результат TEXT с аргументами "audio". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 884–887

```
886 Возвращает TEXT("audio")
```

<a id="sym-967850"></a>

## FTargetPlatformManagerModule::FAudioHintHelper::GetHintedModules

Source/Developer/TargetPlatform/Private/TargetPlatformManagerModule.cpp, строка 889 · function

```
void FTargetPlatformManagerModule::FAudioHintHelper::GetHintedModules(ITargetPlatform * Platform,TArray<FName> & Hints)
```

Передаёт управление Platform->GetWaveFormatModuleHints с аргументами Hints. Сам вызов записан как отдельная инструкция.

AST · строки 889–892

```
891 Вызывает Platform->GetWaveFormatModuleHints(Hints)
```

<a id="sym-967851"></a>

## FTargetPlatformManagerModule::FAudioHintHelper::GetRequiredFormats

Source/Developer/TargetPlatform/Private/TargetPlatformManagerModule.cpp, строка 893 · function

```
void FTargetPlatformManagerModule::FAudioHintHelper::GetRequiredFormats(ITargetPlatform * Platform,TArray<FName> & RequiredFormats)
```

Передаёт управление Platform->GetAllWaveFormats с аргументами RequiredFormats. Сам вызов записан как отдельная инструкция.

AST · строки 893–896

```
895 Вызывает Platform->GetAllWaveFormats(RequiredFormats)
```

<a id="sym-967852"></a>

## FTargetPlatformManagerModule::FShaderHintHelper::GetFormatFromModule

Source/Developer/TargetPlatform/Private/TargetPlatformManagerModule.cpp, строка 902 · function

```
IShaderFormat * FTargetPlatformManagerModule::FShaderHintHelper::GetFormatFromModule(IShaderFormatModule * Module)
```

Возвращает результат Module->GetShaderFormat без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 902–905

```
904 Возвращает Module->GetShaderFormat()
```

<a id="sym-967853"></a>

## FTargetPlatformManagerModule::FShaderHintHelper::GetAllModuleWildcard

Source/Developer/TargetPlatform/Private/TargetPlatformManagerModule.cpp, строка 906 · function

```
const TCHAR * FTargetPlatformManagerModule::FShaderHintHelper::GetAllModuleWildcard()
```

AST · строки 906–909

```
908 Возвращает SHADERFORMAT_MODULE_WILDCARD
```

<a id="sym-967854"></a>

## FTargetPlatformManagerModule::FShaderHintHelper::GetFormatDesc

Source/Developer/TargetPlatform/Private/TargetPlatformManagerModule.cpp, строка 910 · function

```
const TCHAR * FTargetPlatformManagerModule::FShaderHintHelper::GetFormatDesc()
```

Возвращает результат TEXT с аргументами "shader". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 910–913

```
912 Возвращает TEXT("shader")
```

<a id="sym-967855"></a>

## FTargetPlatformManagerModule::FShaderHintHelper::GetHintedModules

Source/Developer/TargetPlatform/Private/TargetPlatformManagerModule.cpp, строка 915 · function

```
void FTargetPlatformManagerModule::FShaderHintHelper::GetHintedModules(ITargetPlatform * Platform,TArray<FName> & Hints)
```

AST · строки 915–919

```
917 Вызывает Platform->GetShaderFormatModuleHints(Hints)
918 Вызывает Hints.Add(TEXT("ShaderFormatVectorVM"))
```

<a id="sym-967856"></a>

## FTargetPlatformManagerModule::FShaderHintHelper::GetRequiredFormats

Source/Developer/TargetPlatform/Private/TargetPlatformManagerModule.cpp, строка 920 · function

```
void FTargetPlatformManagerModule::FShaderHintHelper::GetRequiredFormats(ITargetPlatform * Platform,TArray<FName> & RequiredFormats)
```

Передаёт управление Platform->GetAllTargetedShaderFormats с аргументами RequiredFormats. Сам вызов записан как отдельная инструкция.

AST · строки 920–923

```
922 Вызывает Platform->GetAllTargetedShaderFormats(RequiredFormats)
```

<a id="sym-967857"></a>

## FTargetPlatformManagerModule::GetAudioFormats

Source/Developer/TargetPlatform/Private/TargetPlatformManagerModule.cpp, строка 927 · function

```
const TArray<const IAudioFormat * > & FTargetPlatformManagerModule::GetAudioFormats()
```

Границы Ctags · строки 927–930

```
929 Возвращает GetFormatsWithHints<IAudioFormat, IAudioFormatModule, FAudioHintHelper>()
```

<a id="sym-967858"></a>

## FTargetPlatformManagerModule::FindAudioFormat

Source/Developer/TargetPlatform/Private/TargetPlatformManagerModule.cpp, строка 932 · function

```
const IAudioFormat * FTargetPlatformManagerModule::FindAudioFormat(FName Name)
```

AST · строки 932–952

```
934 Объявляет — const TArray<const IAudioFormat*>& AudioFormats = GetAudioFormats();
936 Цикл — for (int32 Index = 0; Index < AudioFormats.Num(); Index++)
938   Объявляет — TArray<FName> Formats;
940   Вызывает AudioFormats[Index]->GetSupportedFormats(Formats)
942   Цикл — for (int32 FormatIndex = 0; FormatIndex < Formats.Num(); FormatIndex++)
944     Если (Formats[FormatIndex] == Name)
946       Возвращает AudioFormats[Index]
951 Возвращает nullptr
```

<a id="sym-967859"></a>

## FTargetPlatformManagerModule::FindTextureFormat

Source/Developer/TargetPlatform/Private/TargetPlatformManagerModule.cpp, строка 954 · function

```
const ITextureFormat * FTargetPlatformManagerModule::FindTextureFormat(FName Name)
```

Возвращает результат TextureFormatManager->FindTextureFormat с аргументами Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 954–957

```
956 Возвращает TextureFormatManager->FindTextureFormat(Name)
```

<a id="sym-967860"></a>

## FTargetPlatformManagerModule::GetShaderFormats

Source/Developer/TargetPlatform/Private/TargetPlatformManagerModule.cpp, строка 959 · function

```
const TArray<const IShaderFormat * > & FTargetPlatformManagerModule::GetShaderFormats()
```

Границы Ctags · строки 959–968

```
967 Возвращает GetFormatsWithHints<IShaderFormat, IShaderFormatModule, FShaderHintHelper>()
```

<a id="sym-967861"></a>

## FTargetPlatformManagerModule::FindShaderFormat

Source/Developer/TargetPlatform/Private/TargetPlatformManagerModule.cpp, строка 970 · function

```
const IShaderFormat * FTargetPlatformManagerModule::FindShaderFormat(FName Name)
```

AST · строки 970–973

```
972 Возвращает ::FindShaderFormat(Name, GetShaderFormats())
```

<a id="sym-967862"></a>

## FTargetPlatformManagerModule::ShaderFormatVersion

Source/Developer/TargetPlatform/Private/TargetPlatformManagerModule.cpp, строка 975 · function

```
uint32 FTargetPlatformManagerModule::ShaderFormatVersion(FName Name)
```

AST · строки 975–1002

```
977 Объявляет — static bool bInitialized = false;
978 Объявляет — static FRWLock InitializedLock;
979 Объявляет — static TMap<FName, uint32> FormatVersionCache;
983 Объявляет — FRWScopeLock InitializedLockGuard(InitializedLock, FRWScopeLockType::SLT_ReadOnly);
984 Если (bInitialized && !bForceCacheUpdate)
986   Возвращает FindShaderFormatVersion(FormatVersionCache, Name)
992 Объявляет — FRWScopeLock InitializedLockGuard(InitializedLock, FRWScopeLockType::SLT_Write);
994 Если (!bInitialized || bForceCacheUpdate)
996   Вызывает InitializeShaderFormatVersions(FormatVersionCache)
997   Записывает в bInitialized значение true
1001 Возвращает FindShaderFormatVersion(FormatVersionCache, Name)
```

<a id="sym-967863"></a>

## FTargetPlatformManagerModule::GetPhysXCooking

Source/Developer/TargetPlatform/Private/TargetPlatformManagerModule.cpp, строка 1004 · function

```
const TArray<const IPhysXCooking * > & FTargetPlatformManagerModule::GetPhysXCooking()
```

Границы Ctags · строки 1004–1009

```
1006 Объявляет — static TArray<const IPhysXCooking*> Results;
1008 Возвращает Results
```

<a id="sym-967864"></a>

## FTargetPlatformManagerModule::FindPhysXCooking

Source/Developer/TargetPlatform/Private/TargetPlatformManagerModule.cpp, строка 1011 · function

```
const IPhysXCooking * FTargetPlatformManagerModule::FindPhysXCooking(FName Name)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 1011–1014

```
1013 Возвращает nullptr
```

<a id="sym-967865"></a>

## FTargetPlatformManagerModule::SetupEnvironmentVariables

Source/Developer/TargetPlatform/Private/TargetPlatformManagerModule.cpp, строка 1016 · function

```
void FTargetPlatformManagerModule::SetupEnvironmentVariables(TArray<FString> & EnvVarNames,const TArray<FString> & EnvVarValues)
```

AST · строки 1016–1026

```
1018 Вызывает checkf(EnvVarNames.Num() == EnvVarValues.Num(), TEXT("EnvVarNames and EnvVarValues are expected to have the same number of elements."))
1019 Цикл — for (int i = 0; i < EnvVarNames.Num(); ++i)
1021   Объявляет — const FString& EnvVarName = EnvVarNames[i];
1022   Объявляет — const FString& EnvVarValue = EnvVarValues[i];
1023   Вызывает UE_LOGF(LogTargetPlatformManager, Verbose, "Setting variable '%ls' to '%ls'.", *EnvVarName, *EnvVarValue)
1024   Вызывает FPlatformMisc::SetEnvironmentVar(*EnvVarName, *EnvVarValue)
```

<a id="sym-967866"></a>

## FTargetPlatformManagerModule::InitializeSinglePlatform

Source/Developer/TargetPlatform/Private/TargetPlatformManagerModule.cpp, строка 1030 · function

```
bool FTargetPlatformManagerModule::InitializeSinglePlatform(FName PlatformName,const FString & AutoSDKPath)
```

AST с фрагментами · строки 1030–1174

```
1032 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FTargetPlatformManagerModule::InitializeSinglePlatform)
1035 Объявляет — FName PlatformModuleName = PlatformName;
1037 Объявляет — FName PlatformControlsModuleName = *(PlatformName.ToString() + TEXT("TargetPlatformControls"));
1037 Операция — ;
1038 Объявляет — FName PlatformSettingsModuleName = *(PlatformName.ToString() + TEXT("TargetPlatformSettings"));
1038 Операция — ;
1040 Объявляет — ITargetPlatformModule* Module = nullptr;
1041 Объявляет — ITargetPlatformControlsModule* ModuleControls = nullptr;
1042 Объявляет — ITargetPlatformSettingsModule* ModuleSettings = nullptr;
1044 Объявляет — FModuleManager& ModuleManager = FModuleManager::Get();
1046 Если (!ModuleManager.ModuleExists(*PlatformModuleName.ToString()))
1048   Записывает в PlatformModuleName значение *(PlatformName.ToString() + TEXT("TargetPlatform"))
1051 Если (ModuleManager.ModuleExists(*PlatformModuleName.ToString()))
1053   Записывает в Module значение FModuleManager::LoadModulePtr<ITargetPlatformModule>(PlatformModuleName)
1056 Если (ModuleManager.ModuleExists(*PlatformSettingsModuleName.ToString()))
1058   Записывает в ModuleSettings значение FModuleManager::LoadModulePtr<ITargetPlatformSettingsModule>(PlatformSettingsModuleName)
1061 Объявляет — bool bIsRunningPlatform = false;
1062 Если (ModuleSettings != nullptr)
1064   Объявляет — TArray<ITargetPlatformSettings*> TargetPlatformSettings = ModuleSettings->GetTargetPlatformSettings();
1065   Перебор — for (ITargetPlatformSettings* Platform : TargetPlatformSettings)
1068     Если (Platform->IsRunningPlatform())
1070       Вызывает checkf(!bIsRunningPlatform, TEXT("Cannot have more than one Running Platform"))
1071       Записывает в bIsRunningPlatform значение true
1073     Вызывает PlatformSettings.Add(Platform)
1074     Если (Module != nullptr)
1076       Вызывает Module->PlatformSettings.Add(Platform)
1081 Если (Module == nullptr)
1083   Если (ModuleManager.ModuleExists(*PlatformModuleName.ToString()))
1086     Объявляет — EModuleLoadResult Result;
1087     Записывает в Module значение static_cast<ITargetPlatformModule*>(ModuleManager.LoadModuleWithFailureReason(PlatformModuleName, Result, ELoadModuleFlags::LogFailures))
1088     Вызывает UE_CLOGFMT(!Module, LogTargetPlatformManager, Warning, "Failed to load module '{PlatformModuleName}' for platform {PlatformName} (Reason={Reason}).", PlatformModuleName, PlatformName.ToString(), LexToString(Result))
1092   Иначе
1094     Вызывает UE_LOGFMT(LogTargetPlatformManager, Log, "Failed to load module '{PlatformModuleName}' for platform {PlatformName} (Reason={Reason}).", PlatformModuleName, PlatformName.ToString(), LexToString(EModuleLoadResult::FileNotFound))
1101 Если (Module)
1103   Фрагмент с неоднозначным синтаксисом — TRACE_CPUPROFILER_EVENT_SCOPE(FTargetPlatformManagerModule::InitializeSinglePlatform Loading)
1103   Операция — ;
1108   Объявляет — bool bSkipSDKCheck = !FDataDrivenPlatformInfoRegistry::GetAllPlatformInfos().Contains(PlatformName);
1109   Если (bSkipSDKCheck)
1111     Вызывает UE_LOGF(LogTargetPlatformManager, Log, "Platform '%ls' not in DataDrivenPlatformInfoRegistry, skipping SDK validation", *PlatformName.ToString())
1113   Объявляет — FName PlatformSDKNameToCheck = PlatformName;
1116   Операция — RETRY_SETUPANDVALIDATE: // This is done here in case autosdk setup failed because shared files are in use by another child cooker if (IsAutoSDKsEnabled()) { bSkipSDKCheck = bSkipSDKCheck || (AutoSDKPath == TEXT("")); PlatformSDKNameToCheck = FName(*AutoSDKPath); if (!bSkipSDKCheck) { SetupAutoSDK(AutoSDKPath); } }
1128   Если (bSkipSDKCheck || bIsRunningPlatform || ValidateSDK(PlatformSDKNameToCheck))
1130     Если (ModuleManager.ModuleExists(*PlatformControlsModuleName.ToString()))
1132       Записывает в ModuleControls значение FModuleManager::LoadModulePtr<ITargetPlatformControlsModule>(PlatformControlsModuleName)
1135     Если (ModuleControls != nullptr)
1137       Объявляет — TArray<ITargetPlatformControls*> TargetPlatformControls = ModuleControls->GetTargetPlatformControls(PlatformSettingsModuleName);
1138       Перебор — for (ITargetPlatformControls* Platform : TargetPlatformControls)
1140         Вызывает PlatformControls.Add(Platform)
1141         Вызывает Module->PlatformControls.Add(Platform)
1145     Объявляет — TArray<ITargetPlatform*> TargetPlatforms = Module->GetTargetPlatforms();
1146     Перебор — for (ITargetPlatform* Platform : TargetPlatforms)
1148       Вызывает UE_LOGF(LogTargetPlatformManager, Display, "Loaded TargetPlatform '%ls'", *Platform->PlatformName())
1149       Вызывает Platforms.Add(Platform)
1150       Вызывает PlatformsByName.Add(FName(Platform->PlatformName()), Platform)
1154     Возвращает true
1156   Иначе
1159     Объявляет — static bool bIsChildCooker = FParse::Param(FCommandLine::Get(), TEXT("cookchild"));
1160     Если (bIsChildCooker)
1162       Объявляет — static int Counter = 0;
1163       Операция — ++Counter
1164       Если (Counter < 10)
1166         Переходит к метке — goto RETRY_SETUPANDVALIDATE;
1169     Вызывает UE_LOGF(LogTargetPlatformManager, Display, "Failed to SetupSDK for platform '%ls'", *PlatformName.ToString())
1173 Возвращает false
```

<a id="sym-967867"></a>

## FTargetPlatformManagerModule::DiscoverAvailablePlatforms

Source/Developer/TargetPlatform/Private/TargetPlatformManagerModule.cpp, строка 1177 · function

```
void FTargetPlatformManagerModule::DiscoverAvailablePlatforms()
```

AST с фрагментами · строки 1177–1260

```
1179 Вызывает DECLARE_SCOPE_CYCLE_COUNTER(TEXT("FTargetPlatformManagerModule::DiscoverAvailablePlatforms"), STAT_FTargetPlatformManagerModule_DiscoverAvailablePlatforms, STATGROUP_TargetPlatform)
1181 Вызывает Platforms.Empty(Platforms.Num())
1182 Вызывает PlatformsByName.Empty(PlatformsByName.Num())
1184 Ветка препроцессора — #if !IS_MONOLITHIC
1189   Фрагмент с неоднозначным синтаксисом — TRACE_CPUPROFILER_EVENT_SCOPE(FTargetPlatformManagerModule::DiscoverAvailablePlatforms FindFilesRecursive)
1189   Операция — ;
1191   Объявляет — TArray<FString> ModuleSubdirs;
1192   Вызывает IFileManager::Get().FindFilesRecursive(ModuleSubdirs, *FPlatformProcess::GetModulesDirectory(), TEXT("*"), false, true)
1193   Перебор — for (const FString& ModuleSubdir : ModuleSubdirs)
1195     Вызывает FModuleManager::Get().AddBinariesDirectory(*ModuleSubdir, false)
1200 Ветка препроцессора — #if WITH_EDITOR
1202   Объявляет — FName PlatformNamePreview = NAME_None;
1203   Если (IsRunningGame())
1205     Если (FDataDrivenShaderPlatformInfo::GetIsPreviewPlatform(GMaxRHIShaderPlatform))
1207       Записывает в PlatformNamePreview значение FDataDrivenShaderPlatformInfo::GetPlatformName(GMaxRHIShaderPlatform)
1215 Объявляет — FScopedSlowTask SlowTask((float)FDataDrivenPlatformInfoRegistry::GetAllPlatformInfos().Num());
1216 Перебор — for (auto Pair : FDataDrivenPlatformInfoRegistry::GetAllPlatformInfos())
1218   Объявляет — FName PlatformName = Pair.Key;
1220   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE_TEXT(*PlatformName.ToString())
1222   Объявляет — const FDataDrivenPlatformInfo& Info = Pair.Value;
1224   Вызывает SlowTask.EnterProgressFrame(1)
1226   Ветка препроцессора — #if WITH_EDITOR
1231     Если (IsRunningGame())
1233       Объявляет — static bool bUsingPlatformRHI = FString(FCommandLine::Get()).Contains(TEXT("-platformrhi="));
1234       Если (!bUsingPlatformRHI && PlatformName != FPlatformProperties::IniPlatformName() && (PlatformName != PlatformNamePreview))
1237         Переходит к следующей итерации — continue;
1242   Если (Info.bEnabledForUse)
1244     Вызывает InitializeSinglePlatform(PlatformName, Info.AutoSDKPath)
1248 Объявляет — TArray<FString> CustomTargetPlatformModules;
1249 Вызывает GConfig->GetArray(TEXT("CustomTargetPlatforms"), TEXT("ModuleName"), CustomTargetPlatformModules, GEditorIni)
1250 Перебор — for (const FString& ModuleName : CustomTargetPlatformModules)
1252   Вызывает InitializeSinglePlatform(*ModuleName, TEXT(""))
1256 Если (!Platforms.Num())
1258   Вызывает UE_LOGF(LogTargetPlatformManager, Error, "No target platforms found!")
```

<a id="sym-967868"></a>

## FTargetPlatformManagerModule::SetupEnvironmentFromAutoSDK

Source/Developer/TargetPlatform/Private/TargetPlatformManagerModule.cpp, строка 1262 · function

```
bool FTargetPlatformManagerModule::SetupEnvironmentFromAutoSDK(const FString & AutoSDKPath)
```

AST · строки 1262–1316

```
1264 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FTargetPlatformManagerModule::SetupEnvironmentFromAutoSDK)
1266 Если (!IsAutoSDKsEnabled())
1268   Возвращает false
1272 Ветка препроцессора — #if PLATFORM_WINDOWS
1273   Объявляет — FString HostPlatform(TEXT("HostWin64"));
1274   Ветка препроцессора — #else
1275     Объявляет — FString HostPlatform = FString::Printf(TEXT("Host%hs"), FPlatformProperties::IniPlatformName());
1278 Объявляет — FString TargetSDKRoot = GetAutoSDKPlatformDir(*AutoSDKPath);
1279 Объявляет — FString SDKInstallManifestFilePath = TargetSDKRoot / UE::AutoSDK::SDKInstallManifestFileName;
1281 Объявляет — TArray<FString> FileLines;
1284 Если (FFileHelper::LoadFileToStringArray(FileLines, *SDKInstallManifestFilePath))
1286   Если (FileLines.Num() != 2 && FileLines.Num() != 3)
1288     Вызывает UE_LOGF(LogTargetPlatformManager, Warning, "Malformed install manifest file for Platform %ls", *AutoSDKPath)
1289     Возвращает false
1292   Объявляет — static const FString ManualSDKString(TEXT("ManualSDK"));
1293   Если (FileLines[1].Compare(ManualSDKString, ESearchCase::IgnoreCase) == 0)
1295     Вызывает UE_LOGF(LogTargetPlatformManager, Verbose, "Platform %ls has manual sdk install", *AutoSDKPath)
1296     Возвращает true
1299 Иначе
1301   Вызывает UE_LOGF(LogTargetPlatformManager, Log, "Install manifest file for Platform %ls not found.  Platform not set up.", *AutoSDKPath)
1302   Возвращает false
1305 Объявляет — static const FString SDKEnvironmentVarsFile(TEXT("OutputEnvVars.txt"));
1306 Объявляет — FString EnvVarFileName = FPaths::Combine(*TargetSDKRoot, *SDKEnvironmentVarsFile);
1308 Если (!SetupEnvironmentFromEnvVarFile(EnvVarFileName))
1310   Вызывает UE_LOGF(LogTargetPlatformManager, Warning, "OutputEnvVars.txt not found for platform: '%ls'", *AutoSDKPath)
1311   Возвращает false
1314 Вызывает UE_LOGF(LogTargetPlatformManager, Verbose, "Platform %ls has auto sdk install", *AutoSDKPath)
1315 Возвращает true
```

<a id="sym-967869"></a>

## FTargetPlatformManagerModule::SetupAutoSDK

Source/Developer/TargetPlatform/Private/TargetPlatformManagerModule.cpp, строка 1318 · function

```
void FTargetPlatformManagerModule::SetupAutoSDK(const FString & AutoSDKPath)
```

AST · строки 1318–1334

```
1320 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FTargetPlatformManagerModule::SetupAndValidateAutoSDK)
1321 Объявляет — bool bValidSDK = false;
1322 Если (AutoSDKPath.Len() > 0)
1324   Объявляет — FName AutoSDKName(*AutoSDKPath);
1327   Объявляет — bool* bPreviousSetupSuccessful = PlatformsSetup.Find(AutoSDKName);
1328   Если (!bPreviousSetupSuccessful)
1330     Записывает в bValidSDK значение SetupEnvironmentFromAutoSDK(AutoSDKPath)
1331     Вызывает PlatformsSetup.Add(AutoSDKName, bValidSDK)
```

<a id="sym-967870"></a>

## FTargetPlatformManagerModule::ValidateSDK

Source/Developer/TargetPlatform/Private/TargetPlatformManagerModule.cpp, строка 1336 · function

```
bool FTargetPlatformManagerModule::ValidateSDK(FName PlatformName)
```

AST · строки 1336–1345

```
1338 Объявляет — bool bValidSDK = false;
1339 Объявляет — bool* SetupSuccessful = PlatformsSetup.Find(PlatformName);
1340 Если (SetupSuccessful)
1342   Записывает в bValidSDK значение *SetupSuccessful
1344 Возвращает bValidSDK
```

<a id="sym-967871"></a>

## FTargetPlatformManagerModule::SetupEnvironmentFromManualSDK

Source/Developer/TargetPlatform/Private/TargetPlatformManagerModule.cpp, строка 1347 · function

```
bool FTargetPlatformManagerModule::SetupEnvironmentFromManualSDK(const FString & EnvVarFileName)
```

AST · строки 1347–1355

```
1349 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FTargetPlatformManagerModule::SetupEnvironmentFromManualSDK)
1351 Вызывает UE_LOGF(LogTargetPlatformManager, Verbose, "Reading the manifest for auto-selected manual sdks" )
1352 Объявляет — bool bResult = SetupEnvironmentFromEnvVarFile(EnvVarFileName);
1353 Вызывает IFileManager::Get().Delete(*EnvVarFileName)
1354 Возвращает bResult
```

<a id="sym-967872"></a>

## FTargetPlatformManagerModule::SetupEnvironmentFromEnvVarFile

Source/Developer/TargetPlatform/Private/TargetPlatformManagerModule.cpp, строка 1357 · function

```
bool FTargetPlatformManagerModule::SetupEnvironmentFromEnvVarFile(const FString & EnvVarFileName)
```

AST · строки 1357–1475

```
1360 Объявляет — TUniquePtr<FArchive> EnvVarFile(IFileManager::Get().CreateFileReader(*EnvVarFileName));
1361 Если (EnvVarFile)
1363   Объявляет — TArray<FString> FileLines;
1365   Объявляет — int64 FileSize = EnvVarFile->TotalSize();
1366   Объявляет — int64 MemSize = FileSize + 1;
1367   Объявляет — void* FileMem = FMemory::Malloc(MemSize);
1368   Вызывает FMemory::Memset(FileMem, 0, MemSize)
1370   Вызывает EnvVarFile->Serialize(FileMem, FileSize)
1372   Объявляет — FString FileAsString(ANSI_TO_TCHAR(FileMem));
1373   Вызывает FileAsString.ParseIntoArrayLines(FileLines)
1375   Вызывает FMemory::Free(FileMem)
1376   Вызывает EnvVarFile->Close()
1379   Объявляет — TArray<FString> PathAdds;
1380   Объявляет — TArray<FString> PathRemoves;
1381   Объявляет — TArray<FString> EnvVarNames;
1382   Объявляет — TArray<FString> EnvVarValues;
1384   Объявляет — const FString VariableSplit(TEXT("="));
1385   Цикл — for (int32 i = 0; i < FileLines.Num(); ++i)
1387     Объявляет — const FString& VariableString = FileLines[i];
1389     Объявляет — FString Left;
1390     Объявляет — FString Right;
1391     Вызывает VariableString.Split(VariableSplit, &Left, &Right)
1393     Если (Left.Compare(TEXT("strippath"), ESearchCase::IgnoreCase) == 0)
1395       Вызывает PathRemoves.Add(Right)
1397     Иначе
1397       Если (Left.Compare(TEXT("addpath"), ESearchCase::IgnoreCase) == 0)
1399         Вызывает PathAdds.Add(Right)
1401       Иначе
1404         Вызывает EnvVarNames.Add(Left.TrimStartAndEnd())
1405         Вызывает EnvVarValues.Add(Right.TrimStartAndEnd())
1412   Вызывает SetupEnvironmentVariables(EnvVarNames, EnvVarValues)
1415   Объявляет — FString OrigPathVar = FPlatformMisc::GetEnvironmentVariable(TEXT("PATH"));
1418   Объявляет — const TCHAR* PathDelimiter = FPlatformMisc::GetPathVarDelimiter();
1419   Объявляет — TArray<FString> PathVars;
1420   Вызывает OrigPathVar.ParseIntoArray(PathVars, PathDelimiter, true)
1422   Объявляет — TArray<FString> ModifiedPathVars;
1423   Записывает в ModifiedPathVars значение PathVars
1426   Цикл — for (int32 PathRemoveIndex = 0; PathRemoveIndex < PathRemoves.Num(); ++PathRemoveIndex)
1428     Объявляет — const FString& PathRemove = PathRemoves[PathRemoveIndex];
1429     Цикл — for (int32 PathVarIndex = 0; PathVarIndex < PathVars.Num(); ++PathVarIndex)
1431       Объявляет — const FString& PathVar = PathVars[PathVarIndex];
1432       Если (PathVar.Find(PathRemove, ESearchCase::IgnoreCase) >= 0)
1434         Вызывает UE_LOGF(LogTargetPlatformManager, Verbose, "Removing Path: '%ls'", *PathVar)
1435         Вызывает ModifiedPathVars.Remove(PathVar)
1442   Цикл — for (int32 PathAddIndex = 0; PathAddIndex < PathAdds.Num(); ++PathAddIndex)
1444     Объявляет — const FString& PathAdd = PathAdds[PathAddIndex];
1445     Цикл — for (int32 PathVarIndex = 0; PathVarIndex < PathVars.Num(); ++PathVarIndex)
1447       Объявляет — const FString& PathVar = PathVars[PathVarIndex];
1448       Если (PathVar.Find(PathAdd, ESearchCase::IgnoreCase) >= 0)
1450         Вызывает UE_LOGF(LogTargetPlatformManager, Verbose, "Removing Path: '%ls'", *PathVar)
1451         Вызывает ModifiedPathVars.Remove(PathVar)
1457   Цикл — for (int32 PathAddIndex = 0; PathAddIndex < PathAdds.Num(); ++PathAddIndex)
1459     Объявляет — const FString& PathAdd = PathAdds[PathAddIndex];
1460     Если (!ModifiedPathVars.Contains(PathAdd))
1462       Вызывает UE_LOGF(LogTargetPlatformManager, Verbose, "Adding Path: '%ls'", *PathAdd)
1463       Вызывает ModifiedPathVars.Add(PathAdd)
1467   Объявляет — FString ModifiedPath = FString::Join(ModifiedPathVars, PathDelimiter);
1468   Вызывает FPlatformMisc::SetEnvironmentVar(TEXT("PATH"), *ModifiedPath)
1469   Возвращает true
1471 Иначе
1473   Возвращает false
```

<a id="sym-967873"></a>

## FTargetPlatformManagerModule::UpdateAfterSDKInstall

Source/Developer/TargetPlatform/Private/TargetPlatformManagerModule.cpp, строка 1477 · function

```
bool FTargetPlatformManagerModule::UpdateAfterSDKInstall(FName PlatformName)
```

AST · строки 1477–1541

```
1479 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FTargetPlatformManagerModule::UpdateAfterSDKInstall)
1481 Объявляет — const FDataDrivenPlatformInfo& Info = FDataDrivenPlatformInfoRegistry::GetPlatformInfo(PlatformName);
1484 Объявляет — FName AutoSDKName = NAME_None;
1485 Объявляет — FString AutoSDKPath;
1486 Если (IsAutoSDKsEnabled())
1488   Записывает в AutoSDKPath значение Info.AutoSDKPath
1489   Записывает в AutoSDKName значение *AutoSDKPath
1490   Если (AutoSDKName != NAME_None)
1493     Вызывает PlatformsSetup.Remove(AutoSDKName)
1496 Иначе
1499   Вызывает LaunchUBTValidatePlatformsProc(PlatformName)
1502 Вызывает SDKSetup(PlatformName)
1505 Объявляет — ITargetPlatform* TargetPlatform = FindTargetPlatform(PlatformName);
1507 Объявляет — bool bTPInitialized = false;
1509 Если (TargetPlatform == nullptr)
1512   Если (Info.bEnabledForUse)
1514     Записывает в bTPInitialized значение InitializeSinglePlatform(PlatformName, Info.AutoSDKPath)
1517 Иначе
1519   Если (IsAutoSDKsEnabled())
1521     Если (!AutoSDKPath.IsEmpty())
1524       Вызывает SetupAutoSDK(AutoSDKPath)
1527   Записывает в bTPInitialized значение TargetPlatform->InitializeHostPlatform()
1530 Ветка препроцессора — #if UE_WITH_TURNKEY_SUPPORT
1531   Если (bTPInitialized)
1533     Вызывает ITurnkeySupportModule::Get().UpdateSdkInfo()
1536   Вызывает ITurnkeySupportModule::Get().ClearDeviceStatus(PlatformName)
1538 Вызывает Invalidate()
1540 Возвращает bTPInitialized
```

<a id="sym-967874"></a>

## FTargetPlatformManagerModule::ModulesChangesCallback

Source/Developer/TargetPlatform/Private/TargetPlatformManagerModule.cpp, строка 1545 · function

```
void FTargetPlatformManagerModule::ModulesChangesCallback(FName ModuleName,EModuleChangeReason ReasonForChange)
```

AST · строки 1545–1559

```
1547 Если (bIsInDelegateCall)
1549   Завершает вызов без значения
1552 Если (!bIgnoreFirstDelegateCall && ModuleName.ToString().Contains(TEXT("TargetPlatform")) && !ModuleName.ToString().Contains(TEXT("ProjectTargetPlatformEditor")))
1554   Записывает в bIsInDelegateCall значение true
1555   Вызывает Invalidate()
1556   Записывает в bIsInDelegateCall значение false
1558 Записывает в bIgnoreFirstDelegateCall значение false
```

<a id="sym-967875"></a>

## FTargetPlatformManagerModule::InitializeActiveTargetPlatforms

Source/Developer/TargetPlatform/Private/TargetPlatformManagerModule.cpp, строка 1561 · function

```
bool FTargetPlatformManagerModule::InitializeActiveTargetPlatforms(TArray<ITargetPlatform * > & OutResults)
```

AST · строки 1561–1642

```
1563 Записывает в bHasInitErrors значение false
1564 Вызывает InitErrorMessages.Empty()
1566 Вызывает OutResults.Empty(OutResults.Num())
1568 Объявляет — const TArray<ITargetPlatform*>& TargetPlatforms = GetTargetPlatforms();
1570 Объявляет — FString PlatformStr;
1572 Если (FParse::Value(FCommandLine::Get(), TEXT("TARGETPLATFORM="), PlatformStr))
1574   Если (PlatformStr == TEXT("None"))
1577   Иначе
1577     Если (PlatformStr == TEXT("All"))
1579       Записывает в OutResults значение TargetPlatforms
1581     Иначе
1583       Объявляет — TArray<FString> PlatformNames;
1585       Вызывает PlatformStr.ParseIntoArray(PlatformNames, TEXT("+"), true)
1587       Цикл — for (int32 Index = 0; Index < TargetPlatforms.Num(); Index++)
1589         Если (PlatformNames.Contains(TargetPlatforms[Index]->PlatformName()))
1591           Вызывает OutResults.Add(TargetPlatforms[Index])
1595       Если (OutResults.Num() == 0)
1599         Объявляет — TStringBuilder<1024> AvailablePlatforms;
1600         Цикл — for (int32 Index = 0; Index < TargetPlatforms.Num(); Index++)
1602           Если (Index > 0)
1604             Операция — AvailablePlatforms << TEXT(", ")
1606           Операция — AvailablePlatforms << TargetPlatforms[Index]->PlatformName()
1608         Записывает в bHasInitErrors значение true
1609         Вызывает InitErrorMessages.Appendf(TEXT("Invalid target platform specified (%s). Available = { %s } "), *PlatformStr, *AvailablePlatforms)
1610         Вызывает UE_LOGF(LogTargetPlatformManager, Error, "Invalid target platform specified (%ls). Available = { %ls } ", *PlatformStr, *AvailablePlatforms)
1611         Возвращает false
1615 Иначе
1618   Записывает в bRestrictFormatsToRuntimeOnly значение true
1620   Цикл — for (int32 Index = 0; Index < TargetPlatforms.Num(); Index++)
1622     Если (TargetPlatforms[Index]->IsRunningPlatform())
1624       Вызывает OutResults.Add(TargetPlatforms[Index])
1629 Если (!OutResults.Num())
1631   Вызывает UE_LOGF(LogTargetPlatformManager, Display, "Not building assets for any platform.")
1633 Иначе
1635   Цикл — for (int32 Index = 0; Index < OutResults.Num(); Index++)
1637     Вызывает UE_LOGF(LogTargetPlatformManager, Display, "Building Assets For %ls", *OutResults[Index]->PlatformName())
1641 Возвращает true
```

<a id="sym-967876"></a>

## FTargetPlatformManagerModule::InitializeFormatsWithHints

Source/Developer/TargetPlatform/Private/TargetPlatformManagerModule.cpp, строка 1645 · function

```
void FTargetPlatformManagerModule::InitializeFormatsWithHints(TArray<const FormatType * > & OutResults)
```

AST · строки 1645–1736

```
1647 Вызывает OutResults.Empty(OutResults.Num())
1650 Ветка препроцессора — #if WITH_ENGINE
1651   Объявляет — TArray<FName> SupportedFormatsByHints;
1652   Объявляет — TSet<FName> RequiredFormats;
1654   Объявляет — TArray<ITargetPlatform*> TargetPlatforms = GetTargetPlatforms();
1655   Перебор — for (ITargetPlatform* Platform : TargetPlatforms)
1657     Объявляет — TArray<FName> FormatHints;
1658     Вызывает HelperType::GetHintedModules(Platform, FormatHints)
1659     Перебор — for (FName HintedModuleName : FormatHints)
1661       Объявляет — FormatModuleType* Module = FModuleManager::Get().LoadModulePtr<FormatModuleType>(HintedModuleName);
1662       Если (Module != nullptr)
1664         Объявляет — FormatType* Format = HelperType::GetFormatFromModule(Module);
1665         Если (Format && !OutResults.Contains(Format))
1668           Вызывает OutResults.Add(Format)
1670           Вызывает Format->GetSupportedFormats(SupportedFormatsByHints)
1676     Объявляет — TArray<FName> PlatformRequiredFormats;
1677     Вызывает HelperType::GetRequiredFormats(Platform, PlatformRequiredFormats)
1678     Вызывает RequiredFormats.Append(PlatformRequiredFormats)
1682   Объявляет — bool bFoundAllFormats = true;
1683   Перебор — for (FName Format : RequiredFormats)
1685     Если (!SupportedFormatsByHints.Contains(Format))
1687       Вызывает UE_LOGF(LogTargetPlatformManager, Log, "Unable to find %ls format %ls from hinted modules, loading all potential format modules to find it", HelperType::GetFormatDesc(), *Format.ToString())
1688       Записывает в bFoundAllFormats значение false
1689       Выходит из ближайшего цикла или switch — break;
1694   Если (bFoundAllFormats)
1696     Завершает вызов без значения
1701 Объявляет — TArray<FName> Modules;
1702 Вызывает FModuleManager::Get().FindModules(HelperType::GetAllModuleWildcard(), Modules)
1704 Если (!Modules.Num())
1706   Ветка препроцессора — #if IS_PROGRAM
1710     Вызывает UE_LOGF(LogTargetPlatformManager, Log, "No target %ls formats found!", HelperType::GetFormatDesc())
1711     Ветка препроцессора — #else
1712       Вызывает UE_LOGF(LogTargetPlatformManager, Error, "No target %ls formats found!", HelperType::GetFormatDesc())
1716 Цикл — for (int32 Index = 0; Index < Modules.Num(); Index++)
1718   Объявляет — FormatModuleType* Module = FModuleManager::LoadModulePtr<FormatModuleType>(Modules[Index]);
1719   Если (Module)
1721     Объявляет — FormatType* Format = HelperType::GetFormatFromModule(Module);
1722     Вызывает UE_LOGF(LogTargetPlatformManager, Log, "Loaded format module %ls", *Modules[Index].ToString())
1723     Если (Format != nullptr)
1725       Объявляет — TArray<FName> Formats;
1726       Вызывает Format->GetSupportedFormats(Formats)
1727       Перебор — for (FName Name : Formats)
1729         Вызывает UE_LOGF(LogTargetPlatformManager, Log, "  %ls", *Name.ToString())
1732       Вызывает OutResults.AddUnique(Format)
```

<a id="sym-967877"></a>

## FTargetPlatformManagerModule::InitializeShaderFormatVersions

Source/Developer/TargetPlatform/Private/TargetPlatformManagerModule.cpp, строка 1738 · function

```
void FTargetPlatformManagerModule::InitializeShaderFormatVersions(TMap<FName,uint32> & OutFormatVersionCache)
```

AST · строки 1738–1751

```
1740 Вызывает OutFormatVersionCache.Reset()
1742 Перебор — for (const IShaderFormat* SF : GetShaderFormats())
1744   Объявляет — TArray<FName> Formats;
1745   Вызывает SF->GetSupportedFormats(Formats)
1746   Перебор — for (FName FormatName : Formats)
1748     Вызывает OutFormatVersionCache.FindOrAdd(FormatName, SF->GetVersion(FormatName))
```

<a id="sym-967878"></a>

## FTargetPlatformManagerModule::FindShaderFormatVersion

Source/Developer/TargetPlatform/Private/TargetPlatformManagerModule.cpp, строка 1753 · function

```
uint32 FTargetPlatformManagerModule::FindShaderFormatVersion(const TMap<FName,uint32> & FormatVersionCache,FName Name) const
```

AST · строки 1753–1762

```
1755 Объявляет — const uint32* Result = FormatVersionCache.Find(Name);
1756 Если (!Result)
1758   Вызывает UE_LOGF(LogTargetPlatformManager, Fatal, "ShaderFormat not found for %ls!  Dynamically loaded shader formats require invalidation of FormatVersionCache.", *Name.ToString())
1759   Возвращает INDEX_NONE
1761 Возвращает *Result
```

<a id="sym-967879"></a>

## FTargetPlatformManagerModule::OnStatusOutput

Source/Developer/TargetPlatform/Private/TargetPlatformManagerModule.cpp, строка 1765 · function

```
void FTargetPlatformManagerModule::OnStatusOutput(FString Message)
```

AST · строки 1765–1768

```
1767 Обновляет SDKStatusMessage операцией += с Message
```

<a id="sym-967880"></a>

## IMPLEMENT_MODULE

Source/Developer/TargetPlatform/Private/TargetPlatformManagerModule.cpp, строка 1815 · prototype

```
IMPLEMENT_MODULE(FTargetPlatformManagerModule,TargetPlatform)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-967881"></a>

## FTargetPlatformSettingsBase::UsesForwardShading

Source/Developer/TargetPlatform/Private/TargetPlatformSettingsBase.cpp, строка 17 · function

```
bool FTargetPlatformSettingsBase::UsesForwardShading() const
```

AST · строки 17–21

```
19 Объявляет — static IConsoleVariable* CVarForwardShading = IConsoleManager::Get().FindConsoleVariable(TEXT("r.ForwardShading"));
20 Возвращает CVarForwardShading ? (CVarForwardShading->GetInt() != 0) : false
```

<a id="sym-967882"></a>

## FTargetPlatformSettingsBase::UsesDBuffer

Source/Developer/TargetPlatform/Private/TargetPlatformSettingsBase.cpp, строка 23 · function

```
bool FTargetPlatformSettingsBase::UsesDBuffer() const
```

AST · строки 23–27

```
25 Объявляет — static IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.DBuffer"));
26 Возвращает CVar ? (CVar->GetInt() != 0) : false
```

<a id="sym-967883"></a>

## FTargetPlatformSettingsBase::UsesBasePassVelocity

Source/Developer/TargetPlatform/Private/TargetPlatformSettingsBase.cpp, строка 29 · function

```
bool FTargetPlatformSettingsBase::UsesBasePassVelocity() const
```

AST · строки 29–33

```
31 Объявляет — static IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.VelocityOutputPass"));
32 Возвращает CVar ? (CVar->GetInt() == 1) : false
```

<a id="sym-967884"></a>

## FTargetPlatformSettingsBase::VelocityEncodeDepth

Source/Developer/TargetPlatform/Private/TargetPlatformSettingsBase.cpp, строка 35 · function

```
bool FTargetPlatformSettingsBase::VelocityEncodeDepth() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 35–38

```
37 Возвращает true
```

<a id="sym-967885"></a>

## FTargetPlatformSettingsBase::UsesSelectiveBasePassOutputs

Source/Developer/TargetPlatform/Private/TargetPlatformSettingsBase.cpp, строка 40 · function

```
bool FTargetPlatformSettingsBase::UsesSelectiveBasePassOutputs() const
```

AST · строки 40–44

```
42 Объявляет — static IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.SelectiveBasePassOutputs"));
43 Возвращает CVar ? (CVar->GetInt() != 0) : false
```

<a id="sym-967886"></a>

## FTargetPlatformSettingsBase::ShouldStripNaniteFallbackMeshes

Source/Developer/TargetPlatform/Private/TargetPlatformSettingsBase.cpp, строка 46 · function

```
bool FTargetPlatformSettingsBase::ShouldStripNaniteFallbackMeshes() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 46–49

```
48 Возвращает false
```

<a id="sym-967887"></a>

## FTargetPlatformSettingsBase::UsesDistanceFields

Source/Developer/TargetPlatform/Private/TargetPlatformSettingsBase.cpp, строка 51 · function

```
bool FTargetPlatformSettingsBase::UsesDistanceFields() const
```

AST · строки 51–55

```
53 Объявляет — static IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.DistanceFields"));
54 Возвращает CVar ? (CVar->GetInt() != 0) : false
```

<a id="sym-967888"></a>

## FTargetPlatformSettingsBase::UsesRayTracing

Source/Developer/TargetPlatform/Private/TargetPlatformSettingsBase.cpp, строка 57 · function

```
bool FTargetPlatformSettingsBase::UsesRayTracing() const
```

AST · строки 57–61

```
59 Объявляет — static IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.RayTracing"));
60 Возвращает CVar ? (CVar->GetInt() != 0) : false
```

<a id="sym-967889"></a>

## FTargetPlatformSettingsBase::GetRayTracingMode

Source/Developer/TargetPlatform/Private/TargetPlatformSettingsBase.cpp, строка 63 · function

```
ERayTracingRuntimeMode FTargetPlatformSettingsBase::GetRayTracingMode() const
```

AST · строки 63–66

```
65 Возвращает ERayTracingRuntimeMode::Disabled
```

<a id="sym-967890"></a>

## FTargetPlatformSettingsBase::ParseRuntimeRayTracingMode

Source/Developer/TargetPlatform/Private/TargetPlatformSettingsBase.cpp, строка 68 · function

```
ERayTracingRuntimeMode FTargetPlatformSettingsBase::ParseRuntimeRayTracingMode(const TCHAR * SectionName) const
```

AST · строки 68–81

```
70 Объявляет — FString ModeString;
71 Вызывает GetConfigSystem()->GetString(SectionName, TEXT("RayTracingMode"), ModeString, GEngineIni)
72 Если (ModeString.Equals(TEXT("Inline"), ESearchCase::IgnoreCase))
74   Возвращает ERayTracingRuntimeMode::Inline
76 Иначе
76   Если (ModeString.Equals(TEXT("Full"), ESearchCase::IgnoreCase))
78     Возвращает ERayTracingRuntimeMode::Full
80 Возвращает ERayTracingRuntimeMode::Disabled
```

<a id="sym-967891"></a>

## FTargetPlatformSettingsBase::GetSupportedHardwareMask

Source/Developer/TargetPlatform/Private/TargetPlatformSettingsBase.cpp, строка 83 · function

```
uint32 FTargetPlatformSettingsBase::GetSupportedHardwareMask() const
```

AST · строки 83–86

```
85 Возвращает 0
```

<a id="sym-967892"></a>

## FTargetPlatformSettingsBase::GetStaticMeshOfflineBVHMode

Source/Developer/TargetPlatform/Private/TargetPlatformSettingsBase.cpp, строка 88 · function

```
EOfflineBVHMode FTargetPlatformSettingsBase::GetStaticMeshOfflineBVHMode() const
```

AST · строки 88–91

```
90 Возвращает EOfflineBVHMode::Disabled
```

<a id="sym-967893"></a>

## FTargetPlatformSettingsBase::GetStaticMeshOfflineBVHCompression

Source/Developer/TargetPlatform/Private/TargetPlatformSettingsBase.cpp, строка 93 · function

```
bool FTargetPlatformSettingsBase::GetStaticMeshOfflineBVHCompression() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 93–96

```
95 Возвращает false
```

<a id="sym-967894"></a>

## FTargetPlatformSettingsBase::GetSkeletalMeshOfflineBVHMode

Source/Developer/TargetPlatform/Private/TargetPlatformSettingsBase.cpp, строка 98 · function

```
EOfflineBVHMode FTargetPlatformSettingsBase::GetSkeletalMeshOfflineBVHMode() const
```

AST · строки 98–101

```
100 Возвращает EOfflineBVHMode::Disabled
```

<a id="sym-967895"></a>

## FTargetPlatformSettingsBase::ForcesSimpleSkyDiffuse

Source/Developer/TargetPlatform/Private/TargetPlatformSettingsBase.cpp, строка 103 · function

```
bool FTargetPlatformSettingsBase::ForcesSimpleSkyDiffuse() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 103–106

```
105 Возвращает false
```

<a id="sym-967896"></a>

## FTargetPlatformSettingsBase::GetDownSampleMeshDistanceFieldDivider

Source/Developer/TargetPlatform/Private/TargetPlatformSettingsBase.cpp, строка 108 · function

```
float FTargetPlatformSettingsBase::GetDownSampleMeshDistanceFieldDivider() const
```

AST · строки 108–111

```
110 Возвращает 1.0f
```

<a id="sym-967897"></a>

## FTargetPlatformSettingsBase::GetHeightFogModeForOpaque

Source/Developer/TargetPlatform/Private/TargetPlatformSettingsBase.cpp, строка 113 · function

```
int32 FTargetPlatformSettingsBase::GetHeightFogModeForOpaque() const
```

AST · строки 113–118

```
117 Возвращает 0
```

<a id="sym-967898"></a>

## FTargetPlatformSettingsBase::UsesMobileDBuffer

Source/Developer/TargetPlatform/Private/TargetPlatformSettingsBase.cpp, строка 120 · function

```
bool FTargetPlatformSettingsBase::UsesMobileDBuffer() const
```

AST · строки 120–124

```
122 Объявляет — static IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.Mobile.DBuffer"));
123 Возвращает CVar ? (CVar->GetInt() != 0) : false
```

<a id="sym-967899"></a>

## FTargetPlatformSettingsBase::UsesASTCHDR

Source/Developer/TargetPlatform/Private/TargetPlatformSettingsBase.cpp, строка 126 · function

```
bool FTargetPlatformSettingsBase::UsesASTCHDR() const
```

AST · строки 126–130

```
128 Объявляет — static IConsoleVariable* CVarASTCHDR = IConsoleManager::Get().FindConsoleVariable(TEXT("cook.AllowASTCHDRProfile"));
129 Возвращает (CVarASTCHDR ? (CVarASTCHDR->GetInt() != 0) : false)
```

<a id="sym-967900"></a>

## FTargetPlatformSettingsBase::GetFallbackASTCHDR

Source/Developer/TargetPlatform/Private/TargetPlatformSettingsBase.cpp, строка 132 · function

```
FName FTargetPlatformSettingsBase::GetFallbackASTCHDR() const
```

AST · строки 132–145

```
134 Объявляет — static const FName NameRGBA16F(TEXT("RGBA16F"));
135 Объявляет — static const FName NameASTC_RGB_LDR(TEXT("ASTC_RGB"));
137 Выбор ветви — switch (GFallbackASTCHDRProfile)
139   Ветка 0
140     Возвращает NameASTC_RGB_LDR
141   Ветка 1
142     Возвращает NameRGBA16F
144 Возвращает NameRGBA16F
```

<a id="sym-967901"></a>

## FTargetPlatformSettingsBase::GetRayTracingShaderFormats

Source/Developer/TargetPlatform/Private/TargetPlatformSettingsBase.cpp, строка 147 · function

```
void FTargetPlatformSettingsBase::GetRayTracingShaderFormats(TArray<FName> & OutFormats) const
```

AST · строки 147–153

```
149 Если (UsesRayTracing())
151   Вызывает GetAllTargetedShaderFormats(OutFormats)
```

<a id="sym-967902"></a>

## FTargetPlatformSettingsBase::GetPossibleArchitectures

Source/Developer/TargetPlatform/Private/TargetPlatformSettingsBase.cpp, строка 155 · function

```
void FTargetPlatformSettingsBase::GetPossibleArchitectures(TArray<FString> & OutArchitectures) const
```

AST · строки 155–157

```
156 Пустое тело функции.
```

<a id="sym-967903"></a>

## FTargetPlatformSettingsBase::GetHostArchitecture

Source/Developer/TargetPlatform/Private/TargetPlatformSettingsBase.cpp, строка 159 · function

```
FString FTargetPlatformSettingsBase::GetHostArchitecture() const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 159–162

```
161 Возвращает FString()
```

<a id="sym-967904"></a>

## FTargetPlatformBase::AddDevice

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 46 · function

```
bool FTargetPlatformBase::AddDevice(const FString & DeviceName,bool bDefault)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 46–49

```
48 Возвращает false
```

<a id="sym-967905"></a>

## FTargetPlatformBase::AddDevice

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 51 · function

```
bool FTargetPlatformBase::AddDevice(const FString & DeviceId,const FString & DeviceUserFriendlyName,const FString & Username,const FString & Password,bool bDefault)
```

Возвращает результат AddDevice с аргументами DeviceId, bDefault. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–54

```
53 Возвращает AddDevice(DeviceId, bDefault)
```

<a id="sym-967906"></a>

## FTargetPlatformBase::DisplayName

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 56 · function

```
FText FTargetPlatformBase::DisplayName() const
```

AST · строки 56–59

```
58 Возвращает PlatformInfo->DisplayName
```

<a id="sym-967907"></a>

## FTargetPlatformBase::GetTargetPlatformInfo

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 61 · function

```
const PlatformInfo::FTargetPlatformInfo & FTargetPlatformBase::GetTargetPlatformInfo() const
```

Границы Ctags · строки 61–64

```
63 Возвращает *PlatformInfo
```

<a id="sym-967908"></a>

## FTargetPlatformBase::GetPlatformInfo

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 66 · function

```
const FDataDrivenPlatformInfo & FTargetPlatformBase::GetPlatformInfo() const
```

Границы Ctags · строки 66–69

```
68 Возвращает *PlatformInfo->DataDrivenPlatformInfo
```

<a id="sym-967909"></a>

## FTargetPlatformBase::GetConfigSystem

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 71 · function

```
FConfigCacheIni * FTargetPlatformBase::GetConfigSystem() const
```

AST · строки 71–74

```
73 Возвращает FConfigCacheIni::ForPlatform(*IniPlatformName())
```

<a id="sym-967910"></a>

## FTargetPlatformBase::IsEnabledForPlugin

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 76 · prototype

```
bool FTargetPlatformBase::IsEnabledForPlugin(const IPlugin & Plugin) const
```

[Разбор связанной реализации](symbols-0968.md#sym-967778)

<a id="sym-967911"></a>

## FTargetPlatformBase::UsesForwardShading

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 78 · prototype

```
bool FTargetPlatformBase::UsesForwardShading() const
```

[Разбор связанной реализации](symbols-0968.md#sym-967749)

<a id="sym-967912"></a>

## FTargetPlatformBase::UsesDBuffer

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 80 · prototype

```
bool FTargetPlatformBase::UsesDBuffer() const
```

[Разбор связанной реализации](symbols-0968.md#sym-967750)

<a id="sym-967913"></a>

## FTargetPlatformBase::UsesBasePassVelocity

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 83 · prototype

```
bool FTargetPlatformBase::UsesBasePassVelocity() const
```

[Разбор связанной реализации](symbols-0968.md#sym-967751)

<a id="sym-967914"></a>

## FTargetPlatformBase::VelocityEncodeDepth

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 85 · prototype

```
bool FTargetPlatformBase::VelocityEncodeDepth() const
```

[Разбор связанной реализации](symbols-0968.md#sym-967752)

<a id="sym-967915"></a>

## FTargetPlatformBase::UsesSelectiveBasePassOutputs

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 87 · prototype

```
bool FTargetPlatformBase::UsesSelectiveBasePassOutputs() const
```

[Разбор связанной реализации](symbols-0968.md#sym-967753)

<a id="sym-967916"></a>

## FTargetPlatformBase::ShouldStripNaniteFallbackMeshes

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 89 · prototype

```
bool FTargetPlatformBase::ShouldStripNaniteFallbackMeshes() const
```

[Разбор связанной реализации](symbols-0968.md#sym-967754)

<a id="sym-967917"></a>

## FTargetPlatformBase::UsesDistanceFields

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 91 · prototype

```
bool FTargetPlatformBase::UsesDistanceFields() const
```

[Разбор связанной реализации](symbols-0968.md#sym-967755)

<a id="sym-967918"></a>

## FTargetPlatformBase::UsesRayTracing

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 93 · prototype

```
bool FTargetPlatformBase::UsesRayTracing() const
```

[Разбор связанной реализации](symbols-0968.md#sym-967756)

<a id="sym-967919"></a>

## FTargetPlatformBase::GetRayTracingMode

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 95 · prototype

```
ERayTracingRuntimeMode FTargetPlatformBase::GetRayTracingMode() const
```

[Разбор связанной реализации](symbols-0968.md#sym-967757)

<a id="sym-967920"></a>

## FTargetPlatformBase::GetSupportedHardwareMask

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 97 · prototype

```
uint32 FTargetPlatformBase::GetSupportedHardwareMask() const
```

[Разбор связанной реализации](symbols-0968.md#sym-967758)

<a id="sym-967921"></a>

## FTargetPlatformBase::GetStaticMeshOfflineBVHMode

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 99 · prototype

```
EOfflineBVHMode FTargetPlatformBase::GetStaticMeshOfflineBVHMode() const
```

[Разбор связанной реализации](symbols-0968.md#sym-967759)

<a id="sym-967922"></a>

## FTargetPlatformBase::GetStaticMeshOfflineBVHCompression

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 101 · prototype

```
bool FTargetPlatformBase::GetStaticMeshOfflineBVHCompression() const
```

[Разбор связанной реализации](symbols-0968.md#sym-967760)

<a id="sym-967923"></a>

## FTargetPlatformBase::GetSkeletalMeshOfflineBVHMode

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 103 · prototype

```
EOfflineBVHMode FTargetPlatformBase::GetSkeletalMeshOfflineBVHMode() const
```

[Разбор связанной реализации](symbols-0968.md#sym-967761)

<a id="sym-967924"></a>

## FTargetPlatformBase::ForcesSimpleSkyDiffuse

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 105 · prototype

```
bool FTargetPlatformBase::ForcesSimpleSkyDiffuse() const
```

[Разбор связанной реализации](symbols-0968.md#sym-967762)

<a id="sym-967925"></a>

## FTargetPlatformBase::GetDownSampleMeshDistanceFieldDivider

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 107 · prototype

```
float FTargetPlatformBase::GetDownSampleMeshDistanceFieldDivider() const
```

[Разбор связанной реализации](symbols-0968.md#sym-967763)

<a id="sym-967926"></a>

## FTargetPlatformBase::GetHeightFogModeForOpaque

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 109 · prototype

```
int32 FTargetPlatformBase::GetHeightFogModeForOpaque() const
```

[Разбор связанной реализации](symbols-0968.md#sym-967764)

<a id="sym-967927"></a>

## FTargetPlatformBase::UsesMobileDBuffer

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 111 · prototype

```
bool FTargetPlatformBase::UsesMobileDBuffer() const
```

[Разбор связанной реализации](symbols-0968.md#sym-967765)

<a id="sym-967928"></a>

## FTargetPlatformBase::UsesASTCHDR

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 113 · prototype

```
bool FTargetPlatformBase::UsesASTCHDR() const
```

[Разбор связанной реализации](symbols-0968.md#sym-967766)

<a id="sym-967929"></a>

## FTargetPlatformBase::GetFallbackASTCHDR

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 115 · prototype

```
FName FTargetPlatformBase::GetFallbackASTCHDR() const
```

[Разбор связанной реализации](symbols-0968.md#sym-967767)

<a id="sym-967930"></a>

## FTargetPlatformBase::GetRayTracingShaderFormats

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 117 · prototype

```
void FTargetPlatformBase::GetRayTracingShaderFormats(TArray<FName> & OutFormats) const
```

[Разбор связанной реализации](symbols-0968.md#sym-967768)

<a id="sym-967931"></a>

## FTargetPlatformBase::GetPlatformSpecificProjectAnalytics

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 119 · prototype

```
void FTargetPlatformBase::GetPlatformSpecificProjectAnalytics(TArray<struct FAnalyticsEventAttribute> & AnalyticsParamArray) const
```

[Разбор связанной реализации](symbols-0968.md#sym-967769)

<a id="sym-967932"></a>

## FTargetPlatformBase::GetReflectionCaptureFormats

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 122 · function

```
void FTargetPlatformBase::GetReflectionCaptureFormats(TArray<FName> & OutFormats) const
```

AST · строки 122–125

```
124 Вызывает OutFormats.Add(FName(TEXT("FullHDR")))
```

<a id="sym-967933"></a>

## FTargetPlatformBase::FinalizeVirtualTextureLayerFormat

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 127 · function

```
FName FTargetPlatformBase::FinalizeVirtualTextureLayerFormat(FName Format) const
```

AST · строки 127–130

```
129 Возвращает Format
```

<a id="sym-967934"></a>

## FTargetPlatformBase::SupportsLQCompressionTextureFormat

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 132 · function

```
bool FTargetPlatformBase::SupportsLQCompressionTextureFormat() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 132–132

```
132 Возвращает true
```

<a id="sym-967935"></a>

## FTargetPlatformBase::PackageBuild

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 136 · function

```
bool FTargetPlatformBase::PackageBuild(const FString & InPackgeDirectory)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 136–139

```
138 Возвращает true
```

<a id="sym-967936"></a>

## FTargetPlatformBase::CanSupportRemoteShaderCompile

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 141 · function

```
bool FTargetPlatformBase::CanSupportRemoteShaderCompile() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 141–144

```
143 Возвращает true
```

<a id="sym-967937"></a>

## FTargetPlatformBase::GetShaderCompilerDependencies

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 146 · function

```
void FTargetPlatformBase::GetShaderCompilerDependencies(TArray<FString> & OutDependencies) const
```

AST · строки 146–148

```
147 Пустое тело функции.
```

<a id="sym-967938"></a>

## FTargetPlatformBase::AddDependencySCArrayHelper

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 151 · function

```
void FTargetPlatformBase::AddDependencySCArrayHelper(TArray<FString> & OutDependencies,const FString & DependencyRelativePath)
```

AST · строки 151–157

```
153 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
154 Объявляет — FString DependencyAbsolutePath = PlatformFile.ConvertToAbsolutePathForExternalAppForRead(*(FPaths::EngineDir() / DependencyRelativePath));
155 Вызывает FPaths::NormalizeDirectoryName(DependencyAbsolutePath)
156 Вызывает OutDependencies.AddUnique(DependencyAbsolutePath)
```

<a id="sym-967939"></a>

## FTargetPlatformBase::IsSdkInstalled

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 159 · function

```
bool FTargetPlatformBase::IsSdkInstalled(bool bProjectHasCode,FString & OutDocumentationPath) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 159–162

```
161 Возвращает true
```

<a id="sym-967940"></a>

## FTargetPlatformBase::CheckRequirements

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 164 · function

```
int32 FTargetPlatformBase::CheckRequirements(bool bProjectHasCode,EBuildConfiguration Configuration,bool bRequiresAssetNativization,FString & OutTutorialPath,FString & OutDocumentationPath,FText & CustomizedLogMessage) const
```

AST · строки 164–172

```
166 Объявляет — int32 bReadyToBuild = ETargetPlatformReadyStatus::Ready;
167 Если (!IsSdkInstalled(bProjectHasCode, OutTutorialPath))
169   Обновляет bReadyToBuild операцией |= с ETargetPlatformReadyStatus::SDKNotFound
171 Возвращает bReadyToBuild
```

<a id="sym-967941"></a>

## FTargetPlatformBase::RequiresTempTarget

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 174 · prototype

```
bool FTargetPlatformBase::RequiresTempTarget(bool bProjectHasCode,EBuildConfiguration Configuration,bool bRequiresAssetNativization,FText & OutReason) const
```

[Разбор связанной реализации](symbols-0968.md#sym-967777)

<a id="sym-967942"></a>

## FTargetPlatformBase::SupportsValueForType

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 176 · function

```
bool FTargetPlatformBase::SupportsValueForType(FName SupportedType,FName RequiredSupportedValue) const
```

AST · строки 176–187

```
179 Если (SupportedType == TEXT("ShaderFormat"))
181   Объявляет — TArray<FName> AllPossibleShaderFormats;
182   Вызывает GetAllPossibleShaderFormats(AllPossibleShaderFormats)
183   Возвращает AllPossibleShaderFormats.Contains(RequiredSupportedValue)
186 Возвращает false
```

<a id="sym-967943"></a>

## FTargetPlatformBase::SupportsVariants

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 189 · function

```
bool FTargetPlatformBase::SupportsVariants() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 189–192

```
191 Возвращает false
```

<a id="sym-967944"></a>

## FTargetPlatformBase::GetVariantPriority

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 194 · function

```
float FTargetPlatformBase::GetVariantPriority() const
```

AST · строки 194–197

```
196 Возвращает IsClientOnly() ? 0.0f : 0.2f
```

<a id="sym-967945"></a>

## FTargetPlatformBase::SendLowerCaseFilePaths

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 199 · function

```
bool FTargetPlatformBase::SendLowerCaseFilePaths() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 199–202

```
201 Возвращает false
```

<a id="sym-967946"></a>

## FTargetPlatformBase::AllowsEditorObjects

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 204 · function

```
bool FTargetPlatformBase::AllowsEditorObjects() const
```

Возвращает результат HasEditorOnlyData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 204–207

```
206 Возвращает HasEditorOnlyData()
```

<a id="sym-967947"></a>

## FTargetPlatformBase::AllowsDevelopmentObjects

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 209 · function

```
bool FTargetPlatformBase::AllowsDevelopmentObjects() const
```

Возвращает результат AllowsEditorObjects без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 209–212

```
211 Возвращает AllowsEditorObjects()
```

<a id="sym-967948"></a>

## FTargetPlatformBase::GetBuildProjectSettingKeys

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 214 · function

```
void FTargetPlatformBase::GetBuildProjectSettingKeys(FString & OutSection,TArray<FString> & InBoolKeys,TArray<FString> & InIntKeys,TArray<FString> & InStringKeys) const
```

AST · строки 214–217

```
215 Пустое тело функции.
```

<a id="sym-967949"></a>

## FTargetPlatformBase::GetPlatformOrdinal

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 219 · function

```
int32 FTargetPlatformBase::GetPlatformOrdinal() const
```

AST · строки 219–222

```
221 Возвращает PlatformOrdinal
```

<a id="sym-967950"></a>

## FTargetPlatformBase::GetCustomWidgetCreator

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 224 · prototype

```
TSharedPtr<IDeviceManagerCustomPlatformWidgetCreator> FTargetPlatformBase::GetCustomWidgetCreator() const
```

[Разбор связанной реализации](symbols-0968.md#sym-967779)

<a id="sym-967951"></a>

## FTargetPlatformBase::ShouldExpandTo32Bit

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 226 · function

```
bool FTargetPlatformBase::ShouldExpandTo32Bit(const uint16 * Indices,const int32 NumIndices) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 226–229

```
228 Возвращает false
```

<a id="sym-967952"></a>

## FTargetPlatformBase::AllowAudioVisualData

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 232 · function

```
bool FTargetPlatformBase::AllowAudioVisualData() const
```

AST · строки 232–235

```
234 Возвращает !IsServerOnly()
```

<a id="sym-967953"></a>

## FTargetPlatformBase::AllowObject

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 237 · function

```
bool FTargetPlatformBase::AllowObject(const class UObject * Object) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 237–240

```
239 Возвращает true
```

<a id="sym-967954"></a>

## FTargetPlatformBase::GetMeshBuilderModuleName

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 242 · function

```
FName FTargetPlatformBase::GetMeshBuilderModuleName() const
```

AST · строки 242–247

```
245 Объявляет — static const FName NAME_MeshBuilder(TEXT("MeshBuilder"));
246 Возвращает NAME_MeshBuilder
```

<a id="sym-967955"></a>

## FTargetPlatformBase::GetShaderFormatModuleHints

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 249 · function

```
void FTargetPlatformBase::GetShaderFormatModuleHints(TArray<FName> & OutModuleNames) const
```

AST · строки 249–251

```
250 Пустое тело функции.
```

<a id="sym-967956"></a>

## FTargetPlatformBase::GetTextureFormatModuleHints

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 253 · function

```
void FTargetPlatformBase::GetTextureFormatModuleHints(TArray<FName> & OutModuleNames) const
```

AST · строки 253–255

```
254 Пустое тело функции.
```

<a id="sym-967957"></a>

## FTargetPlatformBase::GetTextureSizeLimits

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 258 · prototype

```
void FTargetPlatformBase::GetTextureSizeLimits(uint64 & OutMaximumSurfaceBytes,uint64 & OutMaximumPackageBytes) const
```

[Разбор связанной реализации](symbols-0968.md#sym-967787)

Комментарий исходника

```
beware this is duplicated between TargetPlatformBase and TargetPlatformControlsBase
```

<a id="sym-967958"></a>

## FTargetPlatformBase::GetWaveFormat

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 260 · prototype

```
FName FTargetPlatformBase::GetWaveFormat(const class USoundWave * Wave) const
```

[Разбор связанной реализации](symbols-0968.md#sym-967784)

<a id="sym-967959"></a>

## FTargetPlatformBase::GetAllWaveFormats

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 262 · prototype

```
void FTargetPlatformBase::GetAllWaveFormats(TArray<FName> & OutFormats) const
```

[Разбор связанной реализации](symbols-0968.md#sym-967785)

<a id="sym-967960"></a>

## FTargetPlatformBase::GetWaveFormatModuleHints

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 264 · prototype

```
void FTargetPlatformBase::GetWaveFormatModuleHints(TArray<FName> & OutModuleNames) const
```

[Разбор связанной реализации](symbols-0968.md#sym-967786)

<a id="sym-967961"></a>

## FTargetPlatformBase::CopyFileToTarget

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 268 · function

```
bool FTargetPlatformBase::CopyFileToTarget(const FString & TargetAddress,const FString & HostFilename,const FString & TargetFilename,const TMap<FString,FString> & CustomPlatformData)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 268–271

```
270 Возвращает false
```

<a id="sym-967962"></a>

## FTargetPlatformBase::InitializeForCook

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 273 · function

```
void FTargetPlatformBase::InitializeForCook()
```

AST · строки 273–276

```
274 Пустое тело функции.
```

<a id="sym-967963"></a>

## FTargetPlatformBase::GetExtraPackagesToCook

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 278 · function

```
void FTargetPlatformBase::GetExtraPackagesToCook(TArray<FName> & PackageNames) const
```

AST · строки 278–281

```
279 Пустое тело функции.
```

<a id="sym-967964"></a>

## FTargetPlatformBase::InitializeHostPlatform

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 283 · function

```
bool FTargetPlatformBase::InitializeHostPlatform()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 283–287

```
286 Возвращает true
```

<a id="sym-967965"></a>

## FTargetPlatformBase::FTargetPlatformBase

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 292 · prototype

```
FTargetPlatformBase::FTargetPlatformBase(const PlatformInfo::FTargetPlatformInfo * const InPlatformInfo)
```

[Разбор связанной реализации](symbols-0968.md#sym-967782)

<a id="sym-967966"></a>

## FTargetPlatformBase::GetAudioFormatSettings

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 298 · prototype

```
const Audio::FAudioFormatSettings & FTargetPlatformBase::GetAudioFormatSettings() const
```

[Разбор связанной реализации](symbols-0968.md#sym-967783)

<a id="sym-967967"></a>

## FTargetPlatformBase::AppendAnalyticsEventConfigBool

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 301 · prototype

```
void FTargetPlatformBase::AppendAnalyticsEventConfigBool(TArray<struct FAnalyticsEventAttribute> & AnalyticsParamArray,const TCHAR * ConfigSection,const TCHAR * ConfigKey,const FString & IniFileName,const TCHAR * AnalyticsKeyNameOverride=nullptr)
```

[Разбор связанной реализации](symbols-0968.md#sym-967770)

Комментарий исходника

```
Analytics helper functions
```

<a id="sym-967968"></a>

## FTargetPlatformBase::AppendAnalyticsEventConfigInt

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 302 · prototype

```
void FTargetPlatformBase::AppendAnalyticsEventConfigInt(TArray<struct FAnalyticsEventAttribute> & AnalyticsParamArray,const TCHAR * ConfigSection,const TCHAR * ConfigKey,const FString & IniFileName,const TCHAR * AnalyticsKeyNameOverride=nullptr)
```

[Разбор связанной реализации](symbols-0968.md#sym-967771)

<a id="sym-967969"></a>

## FTargetPlatformBase::AppendAnalyticsEventConfigFloat

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 303 · prototype

```
void FTargetPlatformBase::AppendAnalyticsEventConfigFloat(TArray<struct FAnalyticsEventAttribute> & AnalyticsParamArray,const TCHAR * ConfigSection,const TCHAR * ConfigKey,const FString & IniFileName,const TCHAR * AnalyticsKeyNameOverride=nullptr)
```

[Разбор связанной реализации](symbols-0968.md#sym-967772)

<a id="sym-967970"></a>

## FTargetPlatformBase::AppendAnalyticsEventConfigString

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 304 · prototype

```
void FTargetPlatformBase::AppendAnalyticsEventConfigString(TArray<struct FAnalyticsEventAttribute> & AnalyticsParamArray,const TCHAR * ConfigSection,const TCHAR * ConfigKey,const FString & IniFileName,const TCHAR * AnalyticsKeyNameOverride=nullptr)
```

[Разбор связанной реализации](symbols-0968.md#sym-967773)

<a id="sym-967971"></a>

## FTargetPlatformBase::AppendAnalyticsEventConfigArray

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 305 · prototype

```
void FTargetPlatformBase::AppendAnalyticsEventConfigArray(TArray<struct FAnalyticsEventAttribute> & AnalyticsParamArray,const TCHAR * ConfigSection,const TCHAR * ConfigKey,const FString & IniFileName,const TCHAR * AnalyticsKeyNameOverride=nullptr)
```

[Разбор связанной реализации](symbols-0968.md#sym-967774)

<a id="sym-967972"></a>

## FTargetPlatformBase::HasDefaultBuildSettings

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 310 · prototype

```
bool FTargetPlatformBase::HasDefaultBuildSettings() const
```

[Разбор связанной реализации](symbols-0968.md#sym-967780)

<a id="sym-967973"></a>

## FTargetPlatformBase::DoProjectSettingsMatchDefault

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 311 · prototype

```
bool FTargetPlatformBase::DoProjectSettingsMatchDefault(const FString & InPlatformName,const FString & InSection,const TArray<FString> * InBoolKeys,const TArray<FString> * InIntKeys,const TArray<FString> * InStringKeys)
```

[Разбор связанной реализации](symbols-0968.md#sym-967781)

<a id="sym-967974"></a>

## TTargetPlatformBase::IsUsable

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 330 · function

```
bool TTargetPlatformBase::IsUsable()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 330–333

```
332 Возвращает true
```

<a id="sym-967975"></a>

## TTargetPlatformBase::TTargetPlatformBase

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 340 · function

```
TTargetPlatformBase::TTargetPlatformBase(PlatformInfo::FTargetPlatformInfo * PremadePlatformInfo)
```

AST · строки 340–345

```
341 Инициализирует — : FTargetPlatformBase(PremadePlatformInfo)
344 Вызывает check(TPlatformProperties::HasEditorOnlyData() != TPlatformProperties::RequiresCookedData())
```

<a id="sym-967976"></a>

## TTargetPlatformBase::TTargetPlatformBase

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 350 · function

```
TTargetPlatformBase::TTargetPlatformBase()
```

AST · строки 350–360

```
351 Инициализирует — : TTargetPlatformBase( new PlatformInfo::FTargetPlatformInfo( TPlatformProperties::IniPlatformName(), TPlatformProperties::HasEditorOnlyData() ? EBuildTargetType::Editor : TPlatformProperties::IsServerOnly() ? EBuildTargetType::Server : TPlatformProperties::IsClientOnly() ? EBuildTargetType::Client : EBuildTargetType::Game, TEXT("")) )
359 Пустое тело функции.
```

<a id="sym-967977"></a>

## TTargetPlatformBase::HasEditorOnlyData

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 366 · function

```
bool TTargetPlatformBase::HasEditorOnlyData() const
```

Возвращает результат TPlatformProperties::HasEditorOnlyData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 366–369

```
368 Возвращает TPlatformProperties::HasEditorOnlyData()
```

<a id="sym-967978"></a>

## TTargetPlatformBase::IsLittleEndian

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 371 · function

```
bool TTargetPlatformBase::IsLittleEndian() const
```

Возвращает результат TPlatformProperties::IsLittleEndian без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 371–374

```
373 Возвращает TPlatformProperties::IsLittleEndian()
```

<a id="sym-967979"></a>

## TTargetPlatformBase::IsServerOnly

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 376 · function

```
bool TTargetPlatformBase::IsServerOnly() const
```

Возвращает результат TPlatformProperties::IsServerOnly без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 376–379

```
378 Возвращает TPlatformProperties::IsServerOnly()
```

<a id="sym-967980"></a>

## TTargetPlatformBase::IsClientOnly

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 381 · function

```
bool TTargetPlatformBase::IsClientOnly() const
```

Возвращает результат TPlatformProperties::IsClientOnly без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 381–384

```
383 Возвращает TPlatformProperties::IsClientOnly()
```

<a id="sym-967981"></a>

## TTargetPlatformBase::PlatformName

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 386 · function

```
FString TTargetPlatformBase::PlatformName() const
```

AST · строки 386–392

```
389 Вызывает checkSlow(this->PlatformInfo->Name == TPlatformProperties::PlatformName())
391 Возвращает FString(TPlatformProperties::PlatformName())
```

<a id="sym-967982"></a>

## TTargetPlatformBase::IniPlatformName

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 394 · function

```
FString TTargetPlatformBase::IniPlatformName() const
```

AST · строки 394–397

```
396 Возвращает FString(TPlatformProperties::IniPlatformName())
```

<a id="sym-967983"></a>

## TTargetPlatformBase::CookingDeviceProfileName

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 399 · function

```
FString TTargetPlatformBase::CookingDeviceProfileName() const
```

Возвращает результат PlatformName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 399–403

```
402 Возвращает PlatformName()
```

<a id="sym-967984"></a>

## TTargetPlatformBase::RequiresCookedData

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 405 · function

```
bool TTargetPlatformBase::RequiresCookedData() const
```

Возвращает результат TPlatformProperties::RequiresCookedData без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 405–408

```
407 Возвращает TPlatformProperties::RequiresCookedData()
```

<a id="sym-967985"></a>

## TTargetPlatformBase::RequiresOriginalReleaseVersionForPatch

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 410 · function

```
bool TTargetPlatformBase::RequiresOriginalReleaseVersionForPatch() const
```

Возвращает результат TPlatformProperties::RequiresOriginalReleaseVersionForPatch без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 410–413

```
412 Возвращает TPlatformProperties::RequiresOriginalReleaseVersionForPatch()
```

<a id="sym-967986"></a>

## TTargetPlatformBase::HasNonTrivialPatchGeneration

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 415 · function

```
bool TTargetPlatformBase::HasNonTrivialPatchGeneration() const
```

Возвращает результат TPlatformProperties::HasNonTrivialPatchGeneration без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 415–418

```
417 Возвращает TPlatformProperties::HasNonTrivialPatchGeneration()
```

<a id="sym-967987"></a>

## TTargetPlatformBase::HasSecurePackageFormat

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 420 · function

```
bool TTargetPlatformBase::HasSecurePackageFormat() const
```

Возвращает результат TPlatformProperties::HasSecurePackageFormat без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 420–423

```
422 Возвращает TPlatformProperties::HasSecurePackageFormat()
```

<a id="sym-967988"></a>

## TTargetPlatformBase::RequiresUserCredentials

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 425 · function

```
EPlatformAuthentication TTargetPlatformBase::RequiresUserCredentials() const
```

AST · строки 425–435

```
427 Если (TPlatformProperties::RequiresUserCredentials())
429   Возвращает EPlatformAuthentication::Always
431 Иначе
433   Возвращает EPlatformAuthentication::Never
```

<a id="sym-967989"></a>

## TTargetPlatformBase::SupportsBuildTarget

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 437 · function

```
bool TTargetPlatformBase::SupportsBuildTarget(EBuildTargetType TargetType) const
```

Возвращает результат TPlatformProperties::SupportsBuildTarget с аргументами TargetType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 437–440

```
439 Возвращает TPlatformProperties::SupportsBuildTarget(TargetType)
```

<a id="sym-967990"></a>

## TTargetPlatformBase::GetRuntimePlatformType

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 442 · function

```
EBuildTargetType TTargetPlatformBase::GetRuntimePlatformType() const
```

AST · строки 442–450

```
444 Если (AllowsEditorObjects())
447   Возвращает EBuildTargetType::Editor
449 Возвращает PlatformInfo->PlatformType
```

<a id="sym-967991"></a>

## TTargetPlatformBase::SupportsAutoSDK

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 452 · function

```
bool TTargetPlatformBase::SupportsAutoSDK() const
```

Возвращает результат TPlatformProperties::SupportsAutoSDK без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 452–455

```
454 Возвращает TPlatformProperties::SupportsAutoSDK()
```

<a id="sym-967992"></a>

## TTargetPlatformBase::SupportsFeature

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 457 · function

```
bool TTargetPlatformBase::SupportsFeature(ETargetPlatformFeatures Feature) const
```

AST · строки 457–524

```
459 Выбор ветви — switch (Feature)
461   Ветка ETargetPlatformFeatures::AudioStreaming
462     Возвращает TPlatformProperties::SupportsAudioStreaming()
464   Ветка ETargetPlatformFeatures::DistanceFieldShadows
465     Возвращает TPlatformProperties::SupportsDistanceFieldShadows()
467   Ветка ETargetPlatformFeatures::DistanceFieldAO
468     Возвращает TPlatformProperties::SupportsDistanceFieldAO()
470   Ветка ETargetPlatformFeatures::GrayscaleSRGB
471     Возвращает TPlatformProperties::SupportsGrayscaleSRGB()
473   Ветка ETargetPlatformFeatures::HighQualityLightmaps
474     Возвращает TPlatformProperties::SupportsHighQualityLightmaps()
476   Ветка ETargetPlatformFeatures::LowQualityLightmaps
477     Возвращает TPlatformProperties::SupportsLowQualityLightmaps()
479   Ветка ETargetPlatformFeatures::MultipleGameInstances
480     Возвращает TPlatformProperties::SupportsMultipleGameInstances()
482   Ветка ETargetPlatformFeatures::Packaging
483     Возвращает false
485   Ветка ETargetPlatformFeatures::CanCookPackages
486     Возвращает false
488   Ветка ETargetPlatformFeatures::TextureStreaming
489     Возвращает TPlatformProperties::SupportsTextureStreaming()
490   Ветка ETargetPlatformFeatures::MeshLODStreaming
491     Возвращает TPlatformProperties::SupportsMeshLODStreaming()
493   Ветка ETargetPlatformFeatures::MemoryMappedFiles
494     Возвращает TPlatformProperties::SupportsMemoryMappedFiles()
496   Ветка ETargetPlatformFeatures::MemoryMappedAudio
497     Возвращает TPlatformProperties::SupportsMemoryMappedAudio()
498   Ветка ETargetPlatformFeatures::MemoryMappedAnimation
499     Возвращает TPlatformProperties::SupportsMemoryMappedAnimation()
501   Ветка ETargetPlatformFeatures::SdkConnectDisconnect
502   Ветка ETargetPlatformFeatures::UserCredentials
503     Выходит из ближайшего цикла или switch — break;
505   Ветка ETargetPlatformFeatures::MobileRendering
506     Возвращает false
507   Ветка ETargetPlatformFeatures::DeferredRendering
508     Возвращает true
510   Ветка ETargetPlatformFeatures::ShouldSplitPaksIntoSmallerSizes
511     Возвращает false
513   Ветка ETargetPlatformFeatures::HalfFloatVertexFormat
514     Возвращает true
516   Ветка ETargetPlatformFeatures::LumenGI
517     Возвращает TPlatformProperties::SupportsLumenGI()
519   Ветка ETargetPlatformFeatures::HardwareLZDecompression
520     Возвращает TPlatformProperties::SupportsHardwareLZDecompression()
523 Возвращает false
```

<a id="sym-967993"></a>

## TTargetPlatformBase::GetZlibReplacementFormat

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 525 · function

```
FName TTargetPlatformBase::GetZlibReplacementFormat() const
```

AST · строки 525–528

```
527 Возвращает TPlatformProperties::GetZlibReplacementFormat() != nullptr ? FName(TPlatformProperties::GetZlibReplacementFormat()) : NAME_Zlib
```

<a id="sym-967994"></a>

## TTargetPlatformBase::GetMemoryMappingAlignment

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 530 · function

```
int64 TTargetPlatformBase::GetMemoryMappingAlignment() const
```

Возвращает результат TPlatformProperties::GetMemoryMappingAlignment без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 530–533

```
532 Возвращает TPlatformProperties::GetMemoryMappingAlignment()
```

<a id="sym-967995"></a>

## TTargetPlatformBase::UsesRayTracing

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 535 · function

```
bool TTargetPlatformBase::UsesRayTracing() const
```

AST · строки 535–542

```
537 Если (TPlatformProperties::SupportsRayTracing())
539   Возвращает FTargetPlatformBase::UsesRayTracing()
541 Возвращает false
```

<a id="sym-967996"></a>

## TTargetPlatformBase::GetPhysicsFormat

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 546 · function

```
FName TTargetPlatformBase::GetPhysicsFormat(class UBodySetup * Body) const
```

AST · строки 546–549

```
548 Возвращает FName(TPlatformProperties::GetPhysicsFormat())
```

<a id="sym-967997"></a>

## TNonDesktopTargetPlatformBase::TNonDesktopTargetPlatformBase

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 565 · function

```
TNonDesktopTargetPlatformBase::TNonDesktopTargetPlatformBase(bool bInIsClientOnly,const TCHAR * CookFlavor=nullptr,const TCHAR * OverrideIniPlatformName=nullptr)
```

AST · строки 565–573

```
566 Инициализирует — : TTargetPlatformBase<TPlatformProperties>(new PlatformInfo::FTargetPlatformInfo( OverrideIniPlatformName ? FString(OverrideIniPlatformName) : FString(TPlatformProperties::IniPlatformName()), bInIsClientOnly ? EBuildTargetType::Client : EBuildTargetType::Game, CookFlavor)) , bIsClientOnly(bInIsClientOnly)
571 Пустое тело функции.
```

<a id="sym-967998"></a>

## TNonDesktopTargetPlatformBase::PlatformName

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 575 · function

```
FString TNonDesktopTargetPlatformBase::PlatformName() const
```

Возвращает результат this->PlatformInfo->Name.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 575–579

```
578 Возвращает this->PlatformInfo->Name.ToString()
```

<a id="sym-967999"></a>

## TNonDesktopTargetPlatformBase::IniPlatformName

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 581 · function

```
FString TNonDesktopTargetPlatformBase::IniPlatformName() const
```

Возвращает результат this->PlatformInfo->IniPlatformName.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 581–585

```
584 Возвращает this->PlatformInfo->IniPlatformName.ToString()
```

<a id="sym-968000"></a>

## TNonDesktopTargetPlatformBase::CookingDeviceProfileName

Source/Developer/TargetPlatform/Public/Common/TargetPlatformBase.h, строка 587 · function

```
FString TNonDesktopTargetPlatformBase::CookingDeviceProfileName() const
```

Возвращает результат IniPlatformName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 587–591

```
590 Возвращает IniPlatformName()
```

