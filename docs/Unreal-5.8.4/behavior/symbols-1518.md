# Записи 1517001–1518000

[По модулям](README.md) · [Предыдущий том](symbols-1517.md) · [Следующий том](symbols-1519.md)

<a id="sym-1517001"></a>

## FRHITextureCreateDesc::Create2D

Source/Runtime/RHI/Public/RHIResources.h, строка 1972 · function

```
FRHITextureCreateDesc FRHITextureCreateDesc::Create2D(const TCHAR * InDebugName)
```

Возвращает результат FRHITextureCreateDesc с аргументами InDebugName, ETextureDimension::Texture2D. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1972–1975

```
1974 Возвращает FRHITextureCreateDesc(InDebugName, ETextureDimension::Texture2D)
```

<a id="sym-1517002"></a>

## FRHITextureCreateDesc::Create2DArray

Source/Runtime/RHI/Public/RHIResources.h, строка 1977 · function

```
FRHITextureCreateDesc FRHITextureCreateDesc::Create2DArray(const TCHAR * InDebugName)
```

Возвращает результат FRHITextureCreateDesc с аргументами InDebugName, ETextureDimension::Texture2DArray. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1977–1980

```
1979 Возвращает FRHITextureCreateDesc(InDebugName, ETextureDimension::Texture2DArray)
```

<a id="sym-1517003"></a>

## FRHITextureCreateDesc::Create3D

Source/Runtime/RHI/Public/RHIResources.h, строка 1982 · function

```
FRHITextureCreateDesc FRHITextureCreateDesc::Create3D(const TCHAR * InDebugName)
```

Возвращает результат FRHITextureCreateDesc с аргументами InDebugName, ETextureDimension::Texture3D. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1982–1985

```
1984 Возвращает FRHITextureCreateDesc(InDebugName, ETextureDimension::Texture3D)
```

<a id="sym-1517004"></a>

## FRHITextureCreateDesc::CreateCube

Source/Runtime/RHI/Public/RHIResources.h, строка 1987 · function

```
FRHITextureCreateDesc FRHITextureCreateDesc::CreateCube(const TCHAR * InDebugName)
```

Возвращает результат FRHITextureCreateDesc с аргументами InDebugName, ETextureDimension::TextureCube. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1987–1990

```
1989 Возвращает FRHITextureCreateDesc(InDebugName, ETextureDimension::TextureCube)
```

<a id="sym-1517005"></a>

## FRHITextureCreateDesc::CreateCubeArray

Source/Runtime/RHI/Public/RHIResources.h, строка 1992 · function

```
FRHITextureCreateDesc FRHITextureCreateDesc::CreateCubeArray(const TCHAR * InDebugName)
```

Возвращает результат FRHITextureCreateDesc с аргументами InDebugName, ETextureDimension::TextureCubeArray. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1992–1995

```
1994 Возвращает FRHITextureCreateDesc(InDebugName, ETextureDimension::TextureCubeArray)
```

<a id="sym-1517006"></a>

## FRHITextureCreateDesc::Create2D

Source/Runtime/RHI/Public/RHIResources.h, строка 1997 · function

```
FRHITextureCreateDesc FRHITextureCreateDesc::Create2D(const TCHAR * DebugName,FIntPoint Size,EPixelFormat Format)
```

AST · строки 1997–2002

```
1999 Возвращает Create2D(DebugName) .SetExtent(Size) .SetFormat(Format)
```

<a id="sym-1517007"></a>

## FRHITextureCreateDesc::Create2D

Source/Runtime/RHI/Public/RHIResources.h, строка 2004 · function

```
FRHITextureCreateDesc FRHITextureCreateDesc::Create2D(const TCHAR * DebugName,int32 SizeX,int32 SizeY,EPixelFormat Format)
```

AST · строки 2004–2009

```
2006 Возвращает Create2D(DebugName) .SetExtent(SizeX, SizeY) .SetFormat(Format)
```

<a id="sym-1517008"></a>

## FRHITextureCreateDesc::Create2DArray

Source/Runtime/RHI/Public/RHIResources.h, строка 2011 · function

```
FRHITextureCreateDesc FRHITextureCreateDesc::Create2DArray(const TCHAR * DebugName,FIntPoint Size,uint16 ArraySize,EPixelFormat Format)
```

AST · строки 2011–2017

```
2013 Возвращает Create2DArray(DebugName) .SetExtent(Size) .SetFormat(Format) .SetArraySize((uint16)ArraySize)
```

<a id="sym-1517009"></a>

## FRHITextureCreateDesc::Create2DArray

Source/Runtime/RHI/Public/RHIResources.h, строка 2019 · function

```
FRHITextureCreateDesc FRHITextureCreateDesc::Create2DArray(const TCHAR * DebugName,int32 SizeX,int32 SizeY,int32 ArraySize,EPixelFormat Format)
```

AST · строки 2019–2025

```
2021 Возвращает Create2DArray(DebugName) .SetExtent(SizeX, SizeY) .SetFormat(Format) .SetArraySize((uint16)ArraySize)
```

<a id="sym-1517010"></a>

## FRHITextureCreateDesc::Create3D

Source/Runtime/RHI/Public/RHIResources.h, строка 2027 · function

```
FRHITextureCreateDesc FRHITextureCreateDesc::Create3D(const TCHAR * DebugName,FIntVector Size,EPixelFormat Format)
```

AST · строки 2027–2033

```
2029 Возвращает Create3D(DebugName) .SetExtent(Size.X, Size.Y) .SetDepth((uint16)Size.Z) .SetFormat(Format)
```

<a id="sym-1517011"></a>

## FRHITextureCreateDesc::Create3D

Source/Runtime/RHI/Public/RHIResources.h, строка 2035 · function

```
FRHITextureCreateDesc FRHITextureCreateDesc::Create3D(const TCHAR * DebugName,int32 SizeX,int32 SizeY,int32 SizeZ,EPixelFormat Format)
```

AST · строки 2035–2041

```
2037 Возвращает Create3D(DebugName) .SetExtent(SizeX, SizeY) .SetDepth((uint16)SizeZ) .SetFormat(Format)
```

<a id="sym-1517012"></a>

## FRHITextureCreateDesc::CreateCube

Source/Runtime/RHI/Public/RHIResources.h, строка 2043 · function

```
FRHITextureCreateDesc FRHITextureCreateDesc::CreateCube(const TCHAR * DebugName,uint32 Size,EPixelFormat Format)
```

AST · строки 2043–2048

```
2045 Возвращает CreateCube(DebugName) .SetExtent(Size) .SetFormat(Format)
```

<a id="sym-1517013"></a>

## FRHITextureCreateDesc::CreateCubeArray

Source/Runtime/RHI/Public/RHIResources.h, строка 2050 · function

```
FRHITextureCreateDesc FRHITextureCreateDesc::CreateCubeArray(const TCHAR * DebugName,uint32 Size,uint16 ArraySize,EPixelFormat Format)
```

AST · строки 2050–2056

```
2052 Возвращает CreateCubeArray(DebugName) .SetExtent(Size) .SetFormat(Format) .SetArraySize((uint16)ArraySize)
```

<a id="sym-1517014"></a>

## FRHITextureCreateDesc::FRHITextureCreateDesc

Source/Runtime/RHI/Public/RHIResources.h, строка 2058 · prototype

```
FRHITextureCreateDesc::FRHITextureCreateDesc()
```

Явное объявление · строки 2058–2058

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1517015"></a>

## FRHITextureCreateDesc::FRHITextureCreateDesc

Source/Runtime/RHI/Public/RHIResources.h, строка 2061 · function

```
FRHITextureCreateDesc::FRHITextureCreateDesc(const TCHAR * InDebugName,ETextureDimension InDimension)
```

AST · строки 2061–2065

```
2062 Инициализирует — : FRHITextureDesc(InDimension) , DebugName(InDebugName)
2064 Пустое тело функции.
```

<a id="sym-1517016"></a>

## FRHITextureCreateDesc::FRHITextureCreateDesc

Source/Runtime/RHI/Public/RHIResources.h, строка 2068 · function

```
FRHITextureCreateDesc::FRHITextureCreateDesc(FRHITextureDesc const & InDesc,ERHIAccess InInitialState,TCHAR const * InDebugName,FResourceBulkDataInterface * InBulkData=nullptr)
```

AST · строки 2068–2082

```
2074 Инициализирует — : FRHITextureDesc(InDesc) , DebugName(InDebugName) , InitialState(InInitialState)
2078 Если (InBulkData)
2080   Вызывает SetInitActionBulkData(InBulkData)
```

<a id="sym-1517017"></a>

## FRHITextureCreateDesc::CheckValidity

Source/Runtime/RHI/Public/RHIResources.h, строка 2084 · function

```
void FRHITextureCreateDesc::CheckValidity() const
```

AST · строки 2084–2089

```
2086 Вызывает FRHITextureDesc::CheckValidity(*this, DebugName)
2088 Вызывает ensureMsgf(InitialState != ERHIAccess::Unknown, TEXT("Resource %s cannot be created in an unknown state."), DebugName)
```

<a id="sym-1517018"></a>

## FRHITextureCreateDesc::SetFlags

Source/Runtime/RHI/Public/RHIResources.h, строка 2091 · function

```
FRHITextureCreateDesc & FRHITextureCreateDesc::SetFlags(ETextureCreateFlags InFlags)
```

Границы Ctags · строки 2091–2091

```
2091 Записывает в Flags значение InFlags
2091 Возвращает *this
```

<a id="sym-1517019"></a>

## FRHITextureCreateDesc::AddFlags

Source/Runtime/RHI/Public/RHIResources.h, строка 2092 · function

```
FRHITextureCreateDesc & FRHITextureCreateDesc::AddFlags(ETextureCreateFlags InFlags)
```

Границы Ctags · строки 2092–2092

```
2092 Обновляет Flags операцией |= с InFlags
2092 Возвращает *this
```

<a id="sym-1517020"></a>

## FRHITextureCreateDesc::SetClearValue

Source/Runtime/RHI/Public/RHIResources.h, строка 2093 · function

```
FRHITextureCreateDesc & FRHITextureCreateDesc::SetClearValue(FClearValueBinding InClearValue)
```

Границы Ctags · строки 2093–2093

```
2093 Записывает в ClearValue значение InClearValue
2093 Возвращает *this
```

<a id="sym-1517021"></a>

## FRHITextureCreateDesc::SetExtData

Source/Runtime/RHI/Public/RHIResources.h, строка 2094 · function

```
FRHITextureCreateDesc & FRHITextureCreateDesc::SetExtData(uint32 InExtData)
```

Границы Ctags · строки 2094–2094

```
2094 Записывает в ExtData значение InExtData
2094 Возвращает *this
```

<a id="sym-1517022"></a>

## FRHITextureCreateDesc::SetExtent

Source/Runtime/RHI/Public/RHIResources.h, строка 2095 · function

```
FRHITextureCreateDesc & FRHITextureCreateDesc::SetExtent(const FIntPoint & InExtent)
```

Границы Ctags · строки 2095–2095

```
2095 Записывает в Extent значение InExtent
2095 Возвращает *this
```

<a id="sym-1517023"></a>

## FRHITextureCreateDesc::SetExtent

Source/Runtime/RHI/Public/RHIResources.h, строка 2096 · function

```
FRHITextureCreateDesc & FRHITextureCreateDesc::SetExtent(int32 InExtentX,int32 InExtentY)
```

Границы Ctags · строки 2096–2096

```
2096 Записывает в Extent значение FIntPoint(InExtentX, InExtentY)
2096 Возвращает *this
```

<a id="sym-1517024"></a>

## FRHITextureCreateDesc::SetExtent

Source/Runtime/RHI/Public/RHIResources.h, строка 2097 · function

```
FRHITextureCreateDesc & FRHITextureCreateDesc::SetExtent(uint32 InExtent)
```

Границы Ctags · строки 2097–2097

```
2097 Записывает в Extent значение FIntPoint(InExtent)
2097 Возвращает *this
```

<a id="sym-1517025"></a>

## FRHITextureCreateDesc::SetDepth

Source/Runtime/RHI/Public/RHIResources.h, строка 2098 · function

```
FRHITextureCreateDesc & FRHITextureCreateDesc::SetDepth(uint16 InDepth)
```

Границы Ctags · строки 2098–2098

```
2098 Записывает в Depth значение InDepth
2098 Возвращает *this
```

<a id="sym-1517026"></a>

## FRHITextureCreateDesc::SetArraySize

Source/Runtime/RHI/Public/RHIResources.h, строка 2099 · function

```
FRHITextureCreateDesc & FRHITextureCreateDesc::SetArraySize(uint16 InArraySize)
```

Границы Ctags · строки 2099–2099

```
2099 Записывает в ArraySize значение InArraySize
2099 Возвращает *this
```

<a id="sym-1517027"></a>

## FRHITextureCreateDesc::SetNumMips

Source/Runtime/RHI/Public/RHIResources.h, строка 2100 · function

```
FRHITextureCreateDesc & FRHITextureCreateDesc::SetNumMips(uint8 InNumMips)
```

Границы Ctags · строки 2100–2100

```
2100 Записывает в NumMips значение InNumMips
2100 Возвращает *this
```

<a id="sym-1517028"></a>

## FRHITextureCreateDesc::SetNumSamples

Source/Runtime/RHI/Public/RHIResources.h, строка 2101 · function

```
FRHITextureCreateDesc & FRHITextureCreateDesc::SetNumSamples(uint8 InNumSamples)
```

Границы Ctags · строки 2101–2101

```
2101 Записывает в NumSamples значение InNumSamples
2101 Возвращает *this
```

<a id="sym-1517029"></a>

## FRHITextureCreateDesc::SetDimension

Source/Runtime/RHI/Public/RHIResources.h, строка 2102 · function

```
FRHITextureCreateDesc & FRHITextureCreateDesc::SetDimension(ETextureDimension InDimension)
```

Границы Ctags · строки 2102–2102

```
2102 Записывает в Dimension значение InDimension
2102 Возвращает *this
```

<a id="sym-1517030"></a>

## FRHITextureCreateDesc::SetFormat

Source/Runtime/RHI/Public/RHIResources.h, строка 2103 · function

```
FRHITextureCreateDesc & FRHITextureCreateDesc::SetFormat(EPixelFormat InFormat)
```

Границы Ctags · строки 2103–2103

```
2103 Записывает в Format значение InFormat
2103 Возвращает *this
```

<a id="sym-1517031"></a>

## FRHITextureCreateDesc::SetUAVFormat

Source/Runtime/RHI/Public/RHIResources.h, строка 2104 · function

```
FRHITextureCreateDesc & FRHITextureCreateDesc::SetUAVFormat(EPixelFormat InUAVFormat)
```

Границы Ctags · строки 2104–2104

```
2104 Записывает в UAVFormat значение InUAVFormat
2104 Возвращает *this
```

<a id="sym-1517032"></a>

## FRHITextureCreateDesc::SetDebugName

Source/Runtime/RHI/Public/RHIResources.h, строка 2105 · function

```
FRHITextureCreateDesc & FRHITextureCreateDesc::SetDebugName(const TCHAR * InDebugName)
```

Границы Ctags · строки 2105–2105

```
2105 Записывает в DebugName значение InDebugName
2105 Возвращает *this
```

<a id="sym-1517033"></a>

## FRHITextureCreateDesc::SetInitialState

Source/Runtime/RHI/Public/RHIResources.h, строка 2106 · function

```
FRHITextureCreateDesc & FRHITextureCreateDesc::SetInitialState(ERHIAccess InInitialState)
```

Границы Ctags · строки 2106–2106

```
2106 Записывает в InitialState значение InInitialState
2106 Возвращает *this
```

<a id="sym-1517034"></a>

## FRHITextureCreateDesc::SetInitAction

Source/Runtime/RHI/Public/RHIResources.h, строка 2107 · function

```
FRHITextureCreateDesc & FRHITextureCreateDesc::SetInitAction(ERHITextureInitAction InInitAction)
```

Границы Ctags · строки 2107–2107

```
2107 Записывает в InitAction значение InInitAction
2107 Возвращает *this
```

<a id="sym-1517035"></a>

## FRHITextureCreateDesc::SetGPUMask

Source/Runtime/RHI/Public/RHIResources.h, строка 2108 · function

```
FRHITextureCreateDesc & FRHITextureCreateDesc::SetGPUMask(FRHIGPUMask InGPUMask)
```

Границы Ctags · строки 2108–2108

```
2108 Записывает в GPUMask значение InGPUMask
2108 Возвращает *this
```

<a id="sym-1517036"></a>

## FRHITextureCreateDesc::SetClassName

Source/Runtime/RHI/Public/RHIResources.h, строка 2109 · function

```
FRHITextureCreateDesc & FRHITextureCreateDesc::SetClassName(FName InClassName)
```

Границы Ctags · строки 2109–2109

```
2109 Записывает в ClassName значение InClassName
2109 Возвращает *this
```

<a id="sym-1517037"></a>

## FRHITextureCreateDesc::SetOwnerName

Source/Runtime/RHI/Public/RHIResources.h, строка 2110 · function

```
FRHITextureCreateDesc & FRHITextureCreateDesc::SetOwnerName(FName InOwnerName)
```

Границы Ctags · строки 2110–2110

```
2110 Записывает в OwnerName значение InOwnerName
2110 Возвращает *this
```

<a id="sym-1517038"></a>

## FRHITextureCreateDesc::AddAliasbleFormat

Source/Runtime/RHI/Public/RHIResources.h, строка 2111 · function

```
FRHITextureCreateDesc & FRHITextureCreateDesc::AddAliasbleFormat(EPixelFormat InFormat)
```

Границы Ctags · строки 2111–2111

```
2111 Вызывает AliasableFormats.Add(InFormat)
2111 Возвращает *this
```

<a id="sym-1517039"></a>

## FRHITextureCreateDesc::SetFastVRAMPercentage

Source/Runtime/RHI/Public/RHIResources.h, строка 2113 · function

```
FRHITextureCreateDesc & FRHITextureCreateDesc::SetFastVRAMPercentage(float InFastVRAMPercentage)
```

Границы Ctags · строки 2113–2117

```
2115 Записывает в FastVRAMPercentage значение uint8(FMath::Clamp(InFastVRAMPercentage, 0.f, 1.0f) * 0xFF)
2116 Возвращает *this
```

<a id="sym-1517040"></a>

## FRHITextureCreateDesc::DetermineInititialState

Source/Runtime/RHI/Public/RHIResources.h, строка 2119 · function

```
FRHITextureCreateDesc & FRHITextureCreateDesc::DetermineInititialState()
```

Границы Ctags · строки 2119–2126

```
2121 Если (InitialState == ERHIAccess::Unknown)
2123   Записывает в InitialState значение RHIGetDefaultResourceState(Flags, BulkData != nullptr)
2125 Возвращает *this
```

<a id="sym-1517041"></a>

## FRHITextureCreateDesc::SetInitActionNone

Source/Runtime/RHI/Public/RHIResources.h, строка 2128 · function

```
FRHITextureCreateDesc & FRHITextureCreateDesc::SetInitActionNone()
```

Возвращает результат SetInitAction с аргументами ERHITextureInitAction::Default. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2128–2131

```
2130 Возвращает SetInitAction(ERHITextureInitAction::Default)
```

<a id="sym-1517042"></a>

## FRHITextureCreateDesc::SetInitActionInitializer

Source/Runtime/RHI/Public/RHIResources.h, строка 2132 · function

```
FRHITextureCreateDesc & FRHITextureCreateDesc::SetInitActionInitializer()
```

Возвращает результат SetInitAction с аргументами ERHITextureInitAction::Initializer. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 2132–2135

```
2134 Возвращает SetInitAction(ERHITextureInitAction::Initializer)
```

<a id="sym-1517043"></a>

## FRHITextureCreateDesc::SetInitActionBulkData

Source/Runtime/RHI/Public/RHIResources.h, строка 2136 · function

```
FRHITextureCreateDesc & FRHITextureCreateDesc::SetInitActionBulkData(FResourceBulkDataInterface * InBulkData)
```

Границы Ctags · строки 2136–2140

```
2138 Записывает в BulkData значение InBulkData
2139 Возвращает SetInitAction(ERHITextureInitAction::BulkData)
```

<a id="sym-1517044"></a>

## FRHITextureCreateDesc::GetTraceClassName

Source/Runtime/RHI/Public/RHIResources.h, строка 2142 · function

```
FName FRHITextureCreateDesc::GetTraceClassName() const
```

AST · строки 2142–2146

```
2144 Объявляет — const static FLazyName FRHITextureName(TEXT("FRHITexture"));
2145 Возвращает (ClassName == NAME_None) ? FRHITextureName : ClassName
```

<a id="sym-1517045"></a>

## FRHITexture::FRHITexture

Source/Runtime/RHI/Public/RHIResources.h, строка 2173 · prototype

```
FRHITexture::FRHITexture()
```

Явное объявление · строки 2173–2173

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1517046"></a>

## FRHITexture::FRHITexture

Source/Runtime/RHI/Public/RHIResources.h, строка 2176 · prototype

```
FRHITexture::FRHITexture(const FRHITextureCreateDesc & CreateDesc)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514160)

Комментарий исходника

```
Initialization constructor. Should only be called by platform RHI implementations.
```

<a id="sym-1517047"></a>

## FRHITexture::FRHITexture

Source/Runtime/RHI/Public/RHIResources.h, строка 2179 · prototype

```
FRHITexture::FRHITexture(ERHIResourceType InResourceType)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514161)

Комментарий исходника

```
Constructor for texture references
```

<a id="sym-1517048"></a>

## FRHITexture::GetDesc

Source/Runtime/RHI/Public/RHIResources.h, строка 2188 · function

```
const FRHITextureDesc & FRHITexture::GetDesc() const
```

Границы Ctags · строки 2188–2188

```
2188 Возвращает TextureDesc
```

<a id="sym-1517049"></a>

## FRHITexture::GetTextureReference

Source/Runtime/RHI/Public/RHIResources.h, строка 2194 · function

```
class:FRHITextureReference * FRHITexture::GetTextureReference()
```

AST · строки 2194–2194

```
2194 Возвращает NULL
```

<a id="sym-1517050"></a>

## FRHITexture::GetDefaultBindlessHandle

Source/Runtime/RHI/Public/RHIResources.h, строка 2195 · function

```
FRHIDescriptorHandle FRHITexture::GetDefaultBindlessHandle() const
```

Возвращает результат FRHIDescriptorHandle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2195–2195

```
2195 Возвращает FRHIDescriptorHandle()
```

<a id="sym-1517051"></a>

## FRHITexture::GetNativeResource

Source/Runtime/RHI/Public/RHIResources.h, строка 2203 · function

```
void * FRHITexture::GetNativeResource() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 2203–2207

```
2206 Возвращает nullptr
```

<a id="sym-1517052"></a>

## FRHITexture::GetNativeShaderResourceView

Source/Runtime/RHI/Public/RHIResources.h, строка 2215 · function

```
void * FRHITexture::GetNativeShaderResourceView() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 2215–2219

```
2218 Возвращает nullptr
```

<a id="sym-1517053"></a>

## FRHITexture::GetTextureBaseRHI

Source/Runtime/RHI/Public/RHIResources.h, строка 2225 · function

```
void * FRHITexture::GetTextureBaseRHI()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 2225–2229

```
2228 Возвращает nullptr
```

<a id="sym-1517054"></a>

## FRHITexture::GetWriteMaskProperties

Source/Runtime/RHI/Public/RHIResources.h, строка 2231 · function

```
void FRHITexture::GetWriteMaskProperties(void * & OutData,uint32 & OutSize)
```

AST · строки 2231–2235

```
2233 Записывает в OutData значение nullptr
2234 Записывает в OutSize значение 0
```

<a id="sym-1517055"></a>

## FRHITexture::GetSizeXYZ

Source/Runtime/RHI/Public/RHIResources.h, строка 2245 · function

```
FIntVector FRHITexture::GetSizeXYZ() const
```

AST · строки 2245–2257

```
2247 Объявляет — const FRHITextureDesc& Desc = GetDesc();
2248 Выбор ветви — switch (Desc.Dimension)
2250   Ветка ETextureDimension::Texture2D
2250     Возвращает FIntVector(Desc.Extent.X, Desc.Extent.Y, 1)
2251   Ветка ETextureDimension::Texture2DArray
2251     Возвращает FIntVector(Desc.Extent.X, Desc.Extent.Y, Desc.ArraySize)
2252   Ветка ETextureDimension::Texture3D
2252     Возвращает FIntVector(Desc.Extent.X, Desc.Extent.Y, Desc.Depth)
2253   Ветка ETextureDimension::TextureCube
2253     Возвращает FIntVector(Desc.Extent.X, Desc.Extent.Y, 1)
2254   Ветка ETextureDimension::TextureCubeArray
2254     Возвращает FIntVector(Desc.Extent.X, Desc.Extent.Y, Desc.ArraySize)
2256 Возвращает FIntVector(0, 0, 0)
```

<a id="sym-1517056"></a>

## FRHITexture::GetMipDimensions

Source/Runtime/RHI/Public/RHIResources.h, строка 2264 · function

```
FIntVector FRHITexture::GetMipDimensions(uint8 MipIndex) const
```

AST · строки 2264–2272

```
2266 Объявляет — const FRHITextureDesc& Desc = GetDesc();
2267 Возвращает FIntVector( FMath::Max<int32>(Desc.Extent.X >> MipIndex, 1), FMath::Max<int32>(Desc.Extent.Y >> MipIndex, 1), FMath::Max<int32>(Desc.Depth >> MipIndex, 1) )
```

<a id="sym-1517057"></a>

## FRHITexture::IsMultisampled

Source/Runtime/RHI/Public/RHIResources.h, строка 2275 · function

```
bool FRHITexture::IsMultisampled() const
```

AST · строки 2275–2275

```
2275 Возвращает GetDesc().NumSamples > 1
```

<a id="sym-1517058"></a>

## FRHITexture::HasClearValue

Source/Runtime/RHI/Public/RHIResources.h, строка 2278 · function

```
bool FRHITexture::HasClearValue() const
```

AST · строки 2278–2281

```
2280 Возвращает GetDesc().ClearValue.ColorBinding != EClearBinding::ENoneBound
```

<a id="sym-1517059"></a>

## FRHITexture::GetClearColor

Source/Runtime/RHI/Public/RHIResources.h, строка 2284 · function

```
FLinearColor FRHITexture::GetClearColor() const
```

AST · строки 2284–2287

```
2286 Возвращает GetDesc().ClearValue.GetClearColor()
```

<a id="sym-1517060"></a>

## FRHITexture::GetDepthStencilClearValue

Source/Runtime/RHI/Public/RHIResources.h, строка 2290 · function

```
void FRHITexture::GetDepthStencilClearValue(float & OutDepth,uint32 & OutStencil) const
```

AST · строки 2290–2293

```
2292 Возвращает GetDesc().ClearValue.GetDepthStencil(OutDepth, OutStencil)
```

<a id="sym-1517061"></a>

## FRHITexture::GetDepthClearValue

Source/Runtime/RHI/Public/RHIResources.h, строка 2296 · function

```
float FRHITexture::GetDepthClearValue() const
```

AST · строки 2296–2302

```
2298 Объявляет — float Depth;
2299 Объявляет — uint32 Stencil;
2300 Вызывает GetDesc().ClearValue.GetDepthStencil(Depth, Stencil)
2301 Возвращает Depth
```

<a id="sym-1517062"></a>

## FRHITexture::GetStencilClearValue

Source/Runtime/RHI/Public/RHIResources.h, строка 2305 · function

```
uint32 FRHITexture::GetStencilClearValue() const
```

AST · строки 2305–2311

```
2307 Объявляет — float Depth;
2308 Объявляет — uint32 Stencil;
2309 Вызывает GetDesc().ClearValue.GetDepthStencil(Depth, Stencil)
2310 Возвращает Stencil
```

<a id="sym-1517063"></a>

## FRHITexture::SetLastRenderTime

Source/Runtime/RHI/Public/RHIResources.h, строка 2318 · function

```
void FRHITexture::SetLastRenderTime(double InLastRenderTime)
```

Передаёт управление LastRenderTime.store с аргументами InLastRenderTime, std::memory_order_relaxed. Сам вызов записан как отдельная инструкция.

AST · строки 2318–2321

```
2320 Вызывает LastRenderTime.store(InLastRenderTime, std::memory_order_relaxed)
```

<a id="sym-1517064"></a>

## FRHITexture::GetLastRenderTime

Source/Runtime/RHI/Public/RHIResources.h, строка 2323 · function

```
double FRHITexture::GetLastRenderTime() const
```

Возвращает результат LastRenderTime.load с аргументами std::memory_order_relaxed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2323–2326

```
2325 Возвращает LastRenderTime.load(std::memory_order_relaxed)
```

<a id="sym-1517065"></a>

## FRHITexture::SetName

Source/Runtime/RHI/Public/RHIResources.h, строка 2328 · prototype

```
void FRHITexture::SetName(FName InName)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514162)

<a id="sym-1517066"></a>

## FRHITexture::GetTexture2D

Source/Runtime/RHI/Public/RHIResources.h, строка 2335 · function

```
FRHITexture * FRHITexture::GetTexture2D()
```

AST · строки 2335–2335

```
2335 Возвращает TextureDesc.Dimension == ETextureDimension::Texture2D ? this : nullptr
```

<a id="sym-1517067"></a>

## FRHITexture::GetTexture2DArray

Source/Runtime/RHI/Public/RHIResources.h, строка 2337 · function

```
FRHITexture * FRHITexture::GetTexture2DArray()
```

AST · строки 2337–2337

```
2337 Возвращает TextureDesc.Dimension == ETextureDimension::Texture2DArray ? this : nullptr
```

<a id="sym-1517068"></a>

## FRHITexture::GetTexture3D

Source/Runtime/RHI/Public/RHIResources.h, строка 2339 · function

```
FRHITexture * FRHITexture::GetTexture3D()
```

AST · строки 2339–2339

```
2339 Возвращает TextureDesc.Dimension == ETextureDimension::Texture3D ? this : nullptr
```

<a id="sym-1517069"></a>

## FRHITexture::GetTextureCube

Source/Runtime/RHI/Public/RHIResources.h, строка 2341 · function

```
FRHITexture * FRHITexture::GetTextureCube()
```

AST · строки 2341–2341

```
2341 Возвращает TextureDesc.IsTextureCube() ? this : nullptr
```

<a id="sym-1517070"></a>

## FRHITexture::GetSizeX

Source/Runtime/RHI/Public/RHIResources.h, строка 2344 · function

```
uint32 FRHITexture::GetSizeX() const
```

AST · строки 2344–2344

```
2344 Возвращает GetDesc().Extent.X
```

<a id="sym-1517071"></a>

## FRHITexture::GetSizeY

Source/Runtime/RHI/Public/RHIResources.h, строка 2347 · function

```
uint32 FRHITexture::GetSizeY() const
```

AST · строки 2347–2347

```
2347 Возвращает GetDesc().Extent.Y
```

<a id="sym-1517072"></a>

## FRHITexture::GetSizeXY

Source/Runtime/RHI/Public/RHIResources.h, строка 2350 · function

```
FIntPoint FRHITexture::GetSizeXY() const
```

AST · строки 2350–2350

```
2350 Возвращает FIntPoint(GetDesc().Extent.X, GetDesc().Extent.Y)
```

<a id="sym-1517073"></a>

## FRHITexture::GetSizeZ

Source/Runtime/RHI/Public/RHIResources.h, строка 2353 · function

```
uint32 FRHITexture::GetSizeZ() const
```

AST · строки 2353–2353

```
2353 Возвращает GetSizeXYZ().Z
```

<a id="sym-1517074"></a>

## FRHITexture::GetNumMips

Source/Runtime/RHI/Public/RHIResources.h, строка 2356 · function

```
uint32 FRHITexture::GetNumMips() const
```

AST · строки 2356–2356

```
2356 Возвращает GetDesc().NumMips
```

<a id="sym-1517075"></a>

## FRHITexture::GetFormat

Source/Runtime/RHI/Public/RHIResources.h, строка 2359 · function

```
EPixelFormat FRHITexture::GetFormat() const
```

AST · строки 2359–2359

```
2359 Возвращает GetDesc().Format
```

<a id="sym-1517076"></a>

## FRHITexture::GetFlags

Source/Runtime/RHI/Public/RHIResources.h, строка 2362 · function

```
ETextureCreateFlags FRHITexture::GetFlags() const
```

AST · строки 2362–2362

```
2362 Возвращает GetDesc().Flags
```

<a id="sym-1517077"></a>

## FRHITexture::GetNumSamples

Source/Runtime/RHI/Public/RHIResources.h, строка 2365 · function

```
uint32 FRHITexture::GetNumSamples() const
```

AST · строки 2365–2365

```
2365 Возвращает GetDesc().NumSamples
```

<a id="sym-1517078"></a>

## FRHITexture::GetClearBinding

Source/Runtime/RHI/Public/RHIResources.h, строка 2368 · function

```
const FClearValueBinding FRHITexture::GetClearBinding() const
```

AST · строки 2368–2368

```
2368 Возвращает GetDesc().ClearValue
```

<a id="sym-1517079"></a>

## FRHITexture::GetSize

Source/Runtime/RHI/Public/RHIResources.h, строка 2371 · function

```
uint32 FRHITexture::GetSize() const
```

AST · строки 2371–2371

```
2371 Вызывает check(GetDesc().IsTextureCube())
2371 Возвращает GetDesc().Extent.X
```

<a id="sym-1517080"></a>

## FRHITexture::GetValidationTrackerResource

Source/Runtime/RHI/Public/RHIResources.h, строка 2374 · function

```
RHIValidation::FResource * FRHITexture::GetValidationTrackerResource()
```

Возвращает результат GetTrackerResource без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2374–2379

```
2378 Возвращает GetTrackerResource()
```

<a id="sym-1517081"></a>

## FRHIGPUFence::FRHIGPUFence

Source/Runtime/RHI/Public/RHIResources.h, строка 2400 · function

```
FRHIGPUFence::FRHIGPUFence(FName InName)
```

AST · строки 2400–2403

```
2401 Инициализирует — : FRHIResource(RRT_GPUFence) , FenceName(InName)
2403 Пустое тело функции.
```

<a id="sym-1517082"></a>

## FRHIGPUFence::Clear

Source/Runtime/RHI/Public/RHIResources.h, строка 2405 · prototype

```
void FRHIGPUFence::Clear()
```

Явное объявление · строки 2405–2405

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1517083"></a>

## FRHIGPUFence::Poll

Source/Runtime/RHI/Public/RHIResources.h, строка 2419 · prototype

```
bool FRHIGPUFence::Poll() const
```

Явное объявление · строки 2419–2419

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1517084"></a>

## FRHIGPUFence::Poll

Source/Runtime/RHI/Public/RHIResources.h, строка 2432 · function

```
bool FRHIGPUFence::Poll(FRHIGPUMask GPUMask) const
```

AST · строки 2432–2436

```
2434 Вызывает checkf(GPUMask == FRHIGPUMask::GPU0(), TEXT("The current platform RHI does not implement MGPU support for RHI GPU fences."))
2435 Возвращает Poll()
```

<a id="sym-1517085"></a>

## FRHIGPUFence::Wait

Source/Runtime/RHI/Public/RHIResources.h, строка 2444 · prototype

```
void FRHIGPUFence::Wait(FRHICommandListImmediate & RHICmdList,FRHIGPUMask GPUMask) const
```

Явное объявление · строки 2444–2444

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1517086"></a>

## FRHIGPUFence::GetFName

Source/Runtime/RHI/Public/RHIResources.h, строка 2446 · function

```
FName FRHIGPUFence::GetFName() const
```

AST · строки 2446–2446

```
2446 Возвращает FenceName
```

<a id="sym-1517087"></a>

## FRHIRenderQuery::FRHIRenderQuery

Source/Runtime/RHI/Public/RHIResources.h, строка 2457 · function

```
FRHIRenderQuery::FRHIRenderQuery()
```

AST · строки 2457–2457

```
2457 Инициализирует — : FRHIResource(RRT_RenderQuery)
2457 Пустое тело функции.
```

<a id="sym-1517088"></a>

## FRHIPooledRenderQuery::FRHIPooledRenderQuery

Source/Runtime/RHI/Public/RHIResources.h, строка 2468 · prototype

```
FRHIPooledRenderQuery::FRHIPooledRenderQuery()
```

Явное объявление · строки 2468–2468

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1517089"></a>

## FRHIPooledRenderQuery::FRHIPooledRenderQuery

Source/Runtime/RHI/Public/RHIResources.h, строка 2469 · prototype

```
FRHIPooledRenderQuery::FRHIPooledRenderQuery(FRHIRenderQueryPool * InQueryPool,TRefCountPtr<FRHIRenderQuery> && InQuery)
```

[Разбор связанной реализации](symbols-1518.md#sym-1517102)

<a id="sym-1517090"></a>

## FRHIPooledRenderQuery::~FRHIPooledRenderQuery

Source/Runtime/RHI/Public/RHIResources.h, строка 2470 · prototype

```
FRHIPooledRenderQuery::~FRHIPooledRenderQuery()
```

[Разбор связанной реализации](symbols-1518.md#sym-1517104)

<a id="sym-1517091"></a>

## FRHIPooledRenderQuery::FRHIPooledRenderQuery

Source/Runtime/RHI/Public/RHIResources.h, строка 2472 · prototype

```
FRHIPooledRenderQuery::FRHIPooledRenderQuery(const FRHIPooledRenderQuery &)
```

Явное объявление · строки 2472–2472

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1517092"></a>

## FRHIPooledRenderQuery::operator =

Source/Runtime/RHI/Public/RHIResources.h, строка 2473 · prototype

```
FRHIPooledRenderQuery & FRHIPooledRenderQuery::operator =(const FRHIPooledRenderQuery &)
```

Явное объявление · строки 2473–2473

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1517093"></a>

## FRHIPooledRenderQuery::FRHIPooledRenderQuery

Source/Runtime/RHI/Public/RHIResources.h, строка 2474 · prototype

```
FRHIPooledRenderQuery::FRHIPooledRenderQuery(FRHIPooledRenderQuery &&)
```

Явное объявление · строки 2474–2474

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1517094"></a>

## FRHIPooledRenderQuery::operator =

Source/Runtime/RHI/Public/RHIResources.h, строка 2475 · prototype

```
FRHIPooledRenderQuery & FRHIPooledRenderQuery::operator =(FRHIPooledRenderQuery &&)
```

Явное объявление · строки 2475–2475

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1517095"></a>

## FRHIPooledRenderQuery::IsValid

Source/Runtime/RHI/Public/RHIResources.h, строка 2477 · function

```
bool FRHIPooledRenderQuery::IsValid() const
```

Возвращает результат Query.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2477–2480

```
2479 Возвращает Query.IsValid()
```

<a id="sym-1517096"></a>

## FRHIPooledRenderQuery::GetQuery

Source/Runtime/RHI/Public/RHIResources.h, строка 2482 · function

```
FRHIRenderQuery * FRHIPooledRenderQuery::GetQuery() const
```

AST · строки 2482–2485

```
2484 Возвращает Query
```

<a id="sym-1517097"></a>

## FRHIPooledRenderQuery::ReleaseQuery

Source/Runtime/RHI/Public/RHIResources.h, строка 2487 · prototype

```
void FRHIPooledRenderQuery::ReleaseQuery()
```

[Разбор связанной реализации](symbols-1518.md#sym-1517103)

<a id="sym-1517098"></a>

## FRHIRenderQueryPool::FRHIRenderQueryPool

Source/Runtime/RHI/Public/RHIResources.h, строка 2493 · function

```
FRHIRenderQueryPool::FRHIRenderQueryPool()
```

AST · строки 2493–2493

```
2493 Инициализирует — : FRHIResource(RRT_RenderQueryPool)
2493 Пустое тело функции.
```

<a id="sym-1517099"></a>

## FRHIRenderQueryPool::~FRHIRenderQueryPool

Source/Runtime/RHI/Public/RHIResources.h, строка 2494 · prototype

```
FRHIRenderQueryPool::~FRHIRenderQueryPool()
```

Явное объявление · строки 2494–2494

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1517100"></a>

## FRHIRenderQueryPool::AllocateQuery

Source/Runtime/RHI/Public/RHIResources.h, строка 2495 · prototype

```
FRHIPooledRenderQuery FRHIRenderQueryPool::AllocateQuery()
```

Явное объявление · строки 2495–2495

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1517101"></a>

## FRHIRenderQueryPool::ReleaseQuery

Source/Runtime/RHI/Public/RHIResources.h, строка 2499 · prototype

```
void FRHIRenderQueryPool::ReleaseQuery(TRefCountPtr<FRHIRenderQuery> && Query)
```

Явное объявление · строки 2499–2499

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1517102"></a>

## FRHIPooledRenderQuery::FRHIPooledRenderQuery

Source/Runtime/RHI/Public/RHIResources.h, строка 2502 · function

```
FRHIPooledRenderQuery::FRHIPooledRenderQuery(FRHIRenderQueryPool * InQueryPool,TRefCountPtr<FRHIRenderQuery> && InQuery)
```

AST · строки 2502–2507

```
2503 Инициализирует — : Query(MoveTemp(InQuery)) , QueryPool(InQueryPool)
2506 Вызывает check(IsInParallelRenderingThread())
```

<a id="sym-1517103"></a>

## FRHIPooledRenderQuery::ReleaseQuery

Source/Runtime/RHI/Public/RHIResources.h, строка 2509 · function

```
void FRHIPooledRenderQuery::ReleaseQuery()
```

AST · строки 2509–2517

```
2511 Если (QueryPool && Query.IsValid())
2513   Вызывает QueryPool->ReleaseQuery(MoveTemp(Query))
2514   Записывает в QueryPool значение nullptr
2516 Вызывает check(!Query.IsValid())
```

<a id="sym-1517104"></a>

## FRHIPooledRenderQuery::~FRHIPooledRenderQuery

Source/Runtime/RHI/Public/RHIResources.h, строка 2519 · function

```
FRHIPooledRenderQuery::~FRHIPooledRenderQuery()
```

AST · строки 2519–2523

```
2521 Вызывает check(IsInParallelRenderingThread())
2522 Вызывает ReleaseQuery()
```

<a id="sym-1517105"></a>

## FRHIPresentArgs::FRHIPresentArgs

Source/Runtime/RHI/Public/RHIResources.h, строка 2527 · function

```
FRHIPresentArgs::FRHIPresentArgs(uint64 InFrameCounter,bool bInPresent,bool bInLockToVsync)
```

AST · строки 2527–2531

```
2527 Инициализирует — : FrameCounter(InFrameCounter), bPresent((uint8)bInPresent), bLockToVsync((uint8)bInLockToVsync)
2531 Пустое тело функции.
```

<a id="sym-1517106"></a>

## FRHIViewport::FRHIViewport

Source/Runtime/RHI/Public/RHIResources.h, строка 2547 · function

```
FRHIViewport::FRHIViewport()
```

AST · строки 2547–2547

```
2547 Инициализирует — : FRHIResource(RRT_Viewport)
2547 Пустое тело функции.
```

<a id="sym-1517107"></a>

## FRHIViewport::GetNativeSwapChain

Source/Runtime/RHI/Public/RHIResources.h, строка 2555 · function

```
void * FRHIViewport::GetNativeSwapChain() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 2555–2555

```
2555 Возвращает nullptr
```

<a id="sym-1517108"></a>

## FRHIViewport::GetNativeBackBufferTexture

Source/Runtime/RHI/Public/RHIResources.h, строка 2562 · function

```
void * FRHIViewport::GetNativeBackBufferTexture() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 2562–2562

```
2562 Возвращает nullptr
```

<a id="sym-1517109"></a>

## FRHIViewport::GetNativeBackBufferRT

Source/Runtime/RHI/Public/RHIResources.h, строка 2569 · function

```
void * FRHIViewport::GetNativeBackBufferRT() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 2569–2569

```
2569 Возвращает nullptr
```

<a id="sym-1517110"></a>

## FRHIViewport::GetNativeWindow

Source/Runtime/RHI/Public/RHIResources.h, строка 2578 · function

```
void * FRHIViewport::GetNativeWindow(void ** AddParam=nullptr) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 2578–2578

```
2578 Возвращает nullptr
```

<a id="sym-1517111"></a>

## FRHIViewport::SetCustomPresent

Source/Runtime/RHI/Public/RHIResources.h, строка 2583 · function

```
void FRHIViewport::SetCustomPresent(class FRHICustomPresent *)
```

AST · строки 2583–2583

```
2583 Пустое тело функции.
```

<a id="sym-1517112"></a>

## FRHIViewport::CreateNativeLayer

Source/Runtime/RHI/Public/RHIResources.h, строка 2591 · function

```
void FRHIViewport::CreateNativeLayer(int32 NewNativeLayer,void * NativeViewHandle,const TArray<TInterval<int32>> & LayerRanges)
```

AST · строки 2591–2591

```
2591 Пустое тело функции.
```

<a id="sym-1517113"></a>

## FRHIViewport::DeleteNativeLayer

Source/Runtime/RHI/Public/RHIResources.h, строка 2597 · function

```
void FRHIViewport::DeleteNativeLayer(int32 OldNativeLayer)
```

AST · строки 2597–2597

```
2597 Пустое тело функции.
```

<a id="sym-1517114"></a>

## FRHIViewport::SetDefaultNativeLayer

Source/Runtime/RHI/Public/RHIResources.h, строка 2603 · function

```
void FRHIViewport::SetDefaultNativeLayer(int32 NativeLayer)
```

AST · строки 2603–2603

```
2603 Пустое тело функции.
```

<a id="sym-1517115"></a>

## FRHIViewport::SetWindowCropSize

Source/Runtime/RHI/Public/RHIResources.h, строка 2608 · function

```
void FRHIViewport::SetWindowCropSize(const FIntRect & NewCropWindow)
```

AST · строки 2608–2608

```
2608 Пустое тело функции.
```

<a id="sym-1517116"></a>

## FRHIViewport::GetCustomPresent

Source/Runtime/RHI/Public/RHIResources.h, строка 2613 · function

```
class:FRHICustomPresent * FRHIViewport::GetCustomPresent() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 2613–2613

```
2613 Возвращает nullptr
```

<a id="sym-1517117"></a>

## FRHIViewport::GetOptionalSDRBackBuffer

Source/Runtime/RHI/Public/RHIResources.h, строка 2615 · function

```
FRHITexture * FRHIViewport::GetOptionalSDRBackBuffer(FRHITexture * BackBuffer) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 2615–2615

```
2615 Возвращает nullptr
```

<a id="sym-1517118"></a>

## FRHIViewport::Tick

Source/Runtime/RHI/Public/RHIResources.h, строка 2621 · function

```
void FRHIViewport::Tick(float DeltaTime)
```

AST · строки 2621–2621

```
2621 Пустое тело функции.
```

<a id="sym-1517119"></a>

## FRHIViewport::WaitForFrameEventCompletion

Source/Runtime/RHI/Public/RHIResources.h, строка 2623 · function

```
void FRHIViewport::WaitForFrameEventCompletion()
```

AST · строки 2623–2623

```
2623 Пустое тело функции.
```

<a id="sym-1517120"></a>

## FRHIViewport::IssueFrameEvent

Source/Runtime/RHI/Public/RHIResources.h, строка 2625 · function

```
void FRHIViewport::IssueFrameEvent()
```

AST · строки 2625–2625

```
2625 Пустое тело функции.
```

<a id="sym-1517121"></a>

## FRHIViewport::SetPresentLatencyCallbacks

Source/Runtime/RHI/Public/RHIResources.h, строка 2627 · function

```
void FRHIViewport::SetPresentLatencyCallbacks(TFunction<void ()> && InBeginCallback,TFunction<void ()> && InEndCallback)
```

AST · строки 2627–2631

```
2629 Записывает в PresentBeginLatencyCallback значение MoveTemp(InBeginCallback)
2630 Записывает в PresentEndLatencyCallback значение MoveTemp(InEndCallback)
```

<a id="sym-1517122"></a>

## uint32

Source/Runtime/RHI/Public/RHIResources.h, строка 2671 · prototype

```
static_assert ((1u<<)>=uint32 (ERHITexturePlane::Num),"Not enough bits in the ERHITexturePlane enum") uint32(ERHITexturePlane::NumBits)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 101](symbols-1514.md#sym-1513279) · [строка 128](symbols-1514.md#sym-1513280) · [строка 42](symbols-1517.md#sym-1516721) · [строка 5872](symbols-1518.md#sym-1517408)

<a id="sym-1517123"></a>

## TRHIRange::TRHIRange

Source/Runtime/RHI/Public/RHIResources.h, строка 2686 · prototype

```
TRHIRange::TRHIRange()
```

Явное объявление · строки 2686–2686

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1517124"></a>

## TRHIRange::TRHIRange

Source/Runtime/RHI/Public/RHIResources.h, строка 2687 · function

```
TRHIRange::TRHIRange(uint32 InFirst,uint32 InNum)
```

AST · строки 2687–2694

```
2688 Инициализирует — : First(InFirst) , Num (InNum)
2691 Вызывает check( InFirst < TNumericLimits<TType>::Max() && InNum < TNumericLimits<TType>::Max() && (InFirst + InNum) < TNumericLimits<TType>::Max())
```

<a id="sym-1517125"></a>

## TRHIRange::ExclusiveLast

Source/Runtime/RHI/Public/RHIResources.h, строка 2696 · function

```
TType TRHIRange::ExclusiveLast() const
```

AST · строки 2696–2696

```
2696 Возвращает First + Num
```

<a id="sym-1517126"></a>

## TRHIRange::InclusiveLast

Source/Runtime/RHI/Public/RHIResources.h, строка 2697 · function

```
TType TRHIRange::InclusiveLast() const
```

AST · строки 2697–2697

```
2697 Возвращает First + Num - 1
```

<a id="sym-1517127"></a>

## TRHIRange::IsInRange

Source/Runtime/RHI/Public/RHIResources.h, строка 2699 · function

```
bool TRHIRange::IsInRange(uint32 Value) const
```

AST · строки 2699–2703

```
2701 Вызывает check(Value < TNumericLimits<TType>::Max())
2702 Возвращает Value >= First && Value < ExclusiveLast()
```

<a id="sym-1517128"></a>

## FRHIViewDesc::FBuffer::GetViewInfo

Source/Runtime/RHI/Public/RHIResources.h, строка 2773 · prototype

```
FViewInfo FRHIViewDesc::FBuffer::GetViewInfo(FRHIBuffer * TargetBuffer) const
```

[Разбор связанной реализации](symbols-1515.md#sym-1514165)

<a id="sym-1517129"></a>

## FRHIViewDesc::FTexture::GetViewInfo

Source/Runtime/RHI/Public/RHIResources.h, строка 2787 · prototype

```
FViewInfo FRHIViewDesc::FTexture::GetViewInfo(FRHITexture * TargetTexture) const
```

[Разбор связанной реализации](symbols-1515.md#sym-1514168)

<a id="sym-1517130"></a>

## FRHIViewDesc::FBufferSRV::GetViewInfo

Source/Runtime/RHI/Public/RHIResources.h, строка 2794 · prototype

```
FViewInfo FRHIViewDesc::FBufferSRV::GetViewInfo(FRHIBuffer * TargetBuffer) const
```

[Разбор связанной реализации](symbols-1515.md#sym-1514166)

<a id="sym-1517131"></a>

## FRHIViewDesc::FBufferUAV::GetViewInfo

Source/Runtime/RHI/Public/RHIResources.h, строка 2801 · prototype

```
FViewInfo FRHIViewDesc::FBufferUAV::GetViewInfo(FRHIBuffer * TargetBuffer) const
```

[Разбор связанной реализации](symbols-1515.md#sym-1514167)

<a id="sym-1517132"></a>

## FRHIViewDesc::FTextureSRV::GetViewInfo

Source/Runtime/RHI/Public/RHIResources.h, строка 2808 · prototype

```
FViewInfo FRHIViewDesc::FTextureSRV::GetViewInfo(FRHITexture * TargetTexture) const
```

[Разбор связанной реализации](symbols-1515.md#sym-1514169)

<a id="sym-1517133"></a>

## FRHIViewDesc::FTextureUAV::GetViewInfo

Source/Runtime/RHI/Public/RHIResources.h, строка 2815 · prototype

```
FViewInfo FRHIViewDesc::FTextureUAV::GetViewInfo(FRHITexture * TargetTexture) const
```

[Разбор связанной реализации](symbols-1515.md#sym-1514170)

<a id="sym-1517134"></a>

## FRHIViewDesc::CreateBufferSRV

Source/Runtime/RHI/Public/RHIResources.h, строка 2833 · prototype

```
FBufferSRV::FInitializer FRHIViewDesc::CreateBufferSRV()
```

[Разбор связанной реализации](symbols-1518.md#sym-1517180)

<a id="sym-1517135"></a>

## FRHIViewDesc::CreateBufferUAV

Source/Runtime/RHI/Public/RHIResources.h, строка 2834 · prototype

```
FBufferUAV::FInitializer FRHIViewDesc::CreateBufferUAV()
```

[Разбор связанной реализации](symbols-1518.md#sym-1517181)

<a id="sym-1517136"></a>

## FRHIViewDesc::CreateTextureSRV

Source/Runtime/RHI/Public/RHIResources.h, строка 2836 · prototype

```
FTextureSRV::FInitializer FRHIViewDesc::CreateTextureSRV()
```

[Разбор связанной реализации](symbols-1518.md#sym-1517182)

<a id="sym-1517137"></a>

## FRHIViewDesc::CreateTextureUAV

Source/Runtime/RHI/Public/RHIResources.h, строка 2837 · prototype

```
FTextureUAV::FInitializer FRHIViewDesc::CreateTextureUAV()
```

[Разбор связанной реализации](symbols-1518.md#sym-1517183)

<a id="sym-1517138"></a>

## FRHIViewDesc::IsSRV

Source/Runtime/RHI/Public/RHIResources.h, строка 2839 · function

```
bool FRHIViewDesc::IsSRV() const
```

AST · строки 2839–2839

```
2839 Возвращает Common.ViewType == EViewType::BufferSRV || Common.ViewType == EViewType::TextureSRV
```

<a id="sym-1517139"></a>

## FRHIViewDesc::IsUAV

Source/Runtime/RHI/Public/RHIResources.h, строка 2840 · function

```
bool FRHIViewDesc::IsUAV() const
```

AST · строки 2840–2840

```
2840 Возвращает !IsSRV()
```

<a id="sym-1517140"></a>

## FRHIViewDesc::IsBuffer

Source/Runtime/RHI/Public/RHIResources.h, строка 2842 · function

```
bool FRHIViewDesc::IsBuffer() const
```

AST · строки 2842–2842

```
2842 Возвращает Common.ViewType == EViewType::BufferSRV || Common.ViewType == EViewType::BufferUAV
```

<a id="sym-1517141"></a>

## FRHIViewDesc::IsTexture

Source/Runtime/RHI/Public/RHIResources.h, строка 2843 · function

```
bool FRHIViewDesc::IsTexture() const
```

AST · строки 2843–2843

```
2843 Возвращает !IsBuffer()
```

<a id="sym-1517142"></a>

## FRHIViewDesc::operator ==

Source/Runtime/RHI/Public/RHIResources.h, строка 2845 · function

```
bool FRHIViewDesc::operator ==(FRHIViewDesc const & RHS) const
```

AST · строки 2845–2848

```
2847 Возвращает FMemory::Memcmp(this, &RHS, sizeof(*this)) == 0
```

<a id="sym-1517143"></a>

## FRHIViewDesc::operator !=

Source/Runtime/RHI/Public/RHIResources.h, строка 2850 · function

```
bool FRHIViewDesc::operator !=(FRHIViewDesc const & RHS) const
```

AST · строки 2850–2853

```
2852 Возвращает !(*this == RHS)
```

<a id="sym-1517144"></a>

## FRHIViewDesc::FRHIViewDesc

Source/Runtime/RHI/Public/RHIResources.h, строка 2855 · function

```
FRHIViewDesc::FRHIViewDesc()
```

AST · строки 2855–2859

```
2856 Инициализирует — : FRHIViewDesc(EViewType::BufferSRV)
2858 Вызывает FMemory::Memzero(*this)
```

<a id="sym-1517145"></a>

## FRHIViewDesc::GetBufferTypeString

Source/Runtime/RHI/Public/RHIResources.h, строка 2861 · prototype

```
const TCHAR * FRHIViewDesc::GetBufferTypeString(EBufferType BufferType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1517146"></a>

## FRHIViewDesc::GetTextureDimensionString

Source/Runtime/RHI/Public/RHIResources.h, строка 2862 · prototype

```
const TCHAR * FRHIViewDesc::GetTextureDimensionString(EDimension Dimension)
```

Реализация для этой записи пока не установлена.

<a id="sym-1517147"></a>

## FRHIViewDesc::FRHIViewDesc

Source/Runtime/RHI/Public/RHIResources.h, строка 2865 · function

```
FRHIViewDesc::FRHIViewDesc(EViewType ViewType)
```

AST · строки 2865–2869

```
2867 Вызывает FMemory::Memzero(*this)
2868 Записывает в Common.ViewType значение ViewType
```

<a id="sym-1517148"></a>

## FRHIViewDesc::FBufferSRV::FInitializer::FInitializer

Source/Runtime/RHI/Public/RHIResources.h, строка 2885 · function

```
FRHIViewDesc::FBufferSRV::FInitializer::FInitializer()
```

AST · строки 2885–2887

```
2886 Инициализирует — : FRHIViewDesc(EViewType::BufferSRV)
2887 Пустое тело функции.
```

<a id="sym-1517149"></a>

## FRHIViewDesc::FBufferSRV::FInitializer::SetType

Source/Runtime/RHI/Public/RHIResources.h, строка 2890 · function

```
FInitializer & FRHIViewDesc::FBufferSRV::FInitializer::SetType(EBufferType Type)
```

Границы Ctags · строки 2890–2895

```
2892 Вызывает check(Type != EBufferType::Unknown)
2893 Записывает в Buffer.SRV.BufferType значение Type
2894 Возвращает *this
```

<a id="sym-1517150"></a>

## FRHIViewDesc::FBufferSRV::FInitializer::SetTypeFromBuffer

Source/Runtime/RHI/Public/RHIResources.h, строка 2901 · function

```
FInitializer & FRHIViewDesc::FBufferSRV::FInitializer::SetTypeFromBuffer(FRHIBuffer * TargetBuffer)
```

Границы Ctags · строки 2901–2912

```
2903 Вызывает check(TargetBuffer)
2904 Вызывает checkf(!TargetBuffer->GetDesc().IsNull(), TEXT("Null buffer resources are placeholders for the streaming system. They do not contain a valid descriptor for this function to use. Call SetType() instead."))
2906 Записывает в Buffer.SRV.BufferType значение EnumHasAnyFlags(TargetBuffer->GetUsage(), BUF_ByteAddressBuffer ) ? EBufferType::Raw : EnumHasAnyFlags(TargetBuffer->GetUsage(), BUF_StructuredBuffer ) ? EBufferType::Structured : EnumHasAnyFlags(TargetBuffer->GetUsage(), BUF_AccelerationStructure) ? EBufferType::AccelerationStructure : EBufferType::Typed
2911 Возвращает *this
```

<a id="sym-1517151"></a>

## FRHIViewDesc::FBufferSRV::FInitializer::SetFormat

Source/Runtime/RHI/Public/RHIResources.h, строка 2914 · function

```
FInitializer & FRHIViewDesc::FBufferSRV::FInitializer::SetFormat(EPixelFormat InFormat)
```

Границы Ctags · строки 2914–2918

```
2916 Записывает в Buffer.SRV.Format значение InFormat
2917 Возвращает *this
```

<a id="sym-1517152"></a>

## FRHIViewDesc::FBufferSRV::FInitializer::SetOffsetInBytes

Source/Runtime/RHI/Public/RHIResources.h, строка 2920 · function

```
FInitializer & FRHIViewDesc::FBufferSRV::FInitializer::SetOffsetInBytes(uint32 InOffsetBytes)
```

Границы Ctags · строки 2920–2924

```
2922 Записывает в Buffer.SRV.OffsetInBytes значение InOffsetBytes
2923 Возвращает *this
```

<a id="sym-1517153"></a>

## FRHIViewDesc::FBufferSRV::FInitializer::SetStride

Source/Runtime/RHI/Public/RHIResources.h, строка 2926 · function

```
FInitializer & FRHIViewDesc::FBufferSRV::FInitializer::SetStride(uint32 InStride)
```

Границы Ctags · строки 2926–2931

```
2928 Вызывает check(Buffer.SRV.BufferType != EBufferType::Unknown && Buffer.SRV.BufferType != EBufferType::AccelerationStructure)
2929 Записывает в Buffer.SRV.Stride значение InStride
2930 Возвращает *this
```

<a id="sym-1517154"></a>

## FRHIViewDesc::FBufferSRV::FInitializer::SetNumElements

Source/Runtime/RHI/Public/RHIResources.h, строка 2933 · function

```
FInitializer & FRHIViewDesc::FBufferSRV::FInitializer::SetNumElements(uint32 InNumElements)
```

Границы Ctags · строки 2933–2938

```
2935 Вызывает check(Buffer.SRV.BufferType != EBufferType::Unknown && Buffer.SRV.BufferType != EBufferType::AccelerationStructure)
2936 Записывает в Buffer.SRV.NumElements значение InNumElements
2937 Возвращает *this
```

<a id="sym-1517155"></a>

## FRHIViewDesc::FBufferSRV::FInitializer::SetRayTracingScene

Source/Runtime/RHI/Public/RHIResources.h, строка 2940 · function

```
FInitializer & FRHIViewDesc::FBufferSRV::FInitializer::SetRayTracingScene(FRHIRayTracingScene * InRayTracingScene)
```

Границы Ctags · строки 2940–2945

```
2942 Вызывает check(Buffer.SRV.BufferType == EBufferType::AccelerationStructure)
2943 Записывает в Buffer.SRV.RayTracingScene значение InRayTracingScene
2944 Возвращает *this
```

<a id="sym-1517156"></a>

## FRHIViewDesc::FBufferUAV::FInitializer::FInitializer

Source/Runtime/RHI/Public/RHIResources.h, строка 2954 · function

```
FRHIViewDesc::FBufferUAV::FInitializer::FInitializer()
```

AST · строки 2954–2956

```
2955 Инициализирует — : FRHIViewDesc(EViewType::BufferUAV)
2956 Пустое тело функции.
```

<a id="sym-1517157"></a>

## FRHIViewDesc::FBufferUAV::FInitializer::SetType

Source/Runtime/RHI/Public/RHIResources.h, строка 2959 · function

```
FInitializer & FRHIViewDesc::FBufferUAV::FInitializer::SetType(EBufferType Type)
```

Границы Ctags · строки 2959–2964

```
2961 Вызывает check(Type != EBufferType::Unknown)
2962 Записывает в Buffer.UAV.BufferType значение Type
2963 Возвращает *this
```

<a id="sym-1517158"></a>

## FRHIViewDesc::FBufferUAV::FInitializer::SetTypeFromBuffer

Source/Runtime/RHI/Public/RHIResources.h, строка 2970 · function

```
FInitializer & FRHIViewDesc::FBufferUAV::FInitializer::SetTypeFromBuffer(FRHIBuffer * TargetBuffer)
```

Границы Ctags · строки 2970–2981

```
2972 Вызывает check(TargetBuffer)
2973 Вызывает checkf(!TargetBuffer->GetDesc().IsNull(), TEXT("Null buffer resources are placeholders for the streaming system. They do not contain a valid descriptor for this function to use. Call SetType() instead."))
2975 Записывает в Buffer.UAV.BufferType значение EnumHasAnyFlags(TargetBuffer->GetUsage(), BUF_ByteAddressBuffer ) ? EBufferType::Raw : EnumHasAnyFlags(TargetBuffer->GetUsage(), BUF_StructuredBuffer ) ? EBufferType::Structured : EnumHasAnyFlags(TargetBuffer->GetUsage(), BUF_AccelerationStructure) ? EBufferType::AccelerationStructure : EBufferType::Typed
2980 Возвращает *this
```

<a id="sym-1517159"></a>

## FRHIViewDesc::FBufferUAV::FInitializer::SetFormat

Source/Runtime/RHI/Public/RHIResources.h, строка 2983 · function

```
FInitializer & FRHIViewDesc::FBufferUAV::FInitializer::SetFormat(EPixelFormat InFormat)
```

Границы Ctags · строки 2983–2987

```
2985 Записывает в Buffer.UAV.Format значение InFormat
2986 Возвращает *this
```

<a id="sym-1517160"></a>

## FRHIViewDesc::FBufferUAV::FInitializer::SetOffsetInBytes

Source/Runtime/RHI/Public/RHIResources.h, строка 2989 · function

```
FInitializer & FRHIViewDesc::FBufferUAV::FInitializer::SetOffsetInBytes(uint32 InOffsetBytes)
```

Границы Ctags · строки 2989–2993

```
2991 Записывает в Buffer.UAV.OffsetInBytes значение InOffsetBytes
2992 Возвращает *this
```

<a id="sym-1517161"></a>

## FRHIViewDesc::FBufferUAV::FInitializer::SetStride

Source/Runtime/RHI/Public/RHIResources.h, строка 2995 · function

```
FInitializer & FRHIViewDesc::FBufferUAV::FInitializer::SetStride(uint32 InStride)
```

Границы Ctags · строки 2995–2999

```
2997 Записывает в Buffer.UAV.Stride значение InStride
2998 Возвращает *this
```

<a id="sym-1517162"></a>

## FRHIViewDesc::FBufferUAV::FInitializer::SetNumElements

Source/Runtime/RHI/Public/RHIResources.h, строка 3001 · function

```
FInitializer & FRHIViewDesc::FBufferUAV::FInitializer::SetNumElements(uint32 InNumElements)
```

Границы Ctags · строки 3001–3005

```
3003 Записывает в Buffer.UAV.NumElements значение InNumElements
3004 Возвращает *this
```

<a id="sym-1517163"></a>

## FRHIViewDesc::FBufferUAV::FInitializer::SetAtomicCounter

Source/Runtime/RHI/Public/RHIResources.h, строка 3007 · function

```
FInitializer & FRHIViewDesc::FBufferUAV::FInitializer::SetAtomicCounter(bool InAtomicCounter)
```

Границы Ctags · строки 3007–3011

```
3009 Записывает в Buffer.UAV.bAtomicCounter значение InAtomicCounter
3010 Возвращает *this
```

<a id="sym-1517164"></a>

## FRHIViewDesc::FBufferUAV::FInitializer::SetAppendBuffer

Source/Runtime/RHI/Public/RHIResources.h, строка 3013 · function

```
FInitializer & FRHIViewDesc::FBufferUAV::FInitializer::SetAppendBuffer(bool InAppendBuffer)
```

Границы Ctags · строки 3013–3017

```
3015 Записывает в Buffer.UAV.bAppendBuffer значение InAppendBuffer
3016 Возвращает *this
```

<a id="sym-1517165"></a>

## FRHIViewDesc::FTextureSRV::FInitializer::FInitializer

Source/Runtime/RHI/Public/RHIResources.h, строка 3026 · function

```
FRHIViewDesc::FTextureSRV::FInitializer::FInitializer()
```

AST · строки 3026–3028

```
3027 Инициализирует — : FRHIViewDesc(EViewType::TextureSRV)
3028 Пустое тело функции.
```

<a id="sym-1517166"></a>

## FRHIViewDesc::FTextureSRV::FInitializer::SetDimension

Source/Runtime/RHI/Public/RHIResources.h, строка 3039 · function

```
FInitializer & FRHIViewDesc::FTextureSRV::FInitializer::SetDimension(ETextureDimension InDimension)
```

Границы Ctags · строки 3039–3051

```
3041 Выбор ветви — switch (InDimension)
3043   Ветка default
3043     Вызывает checkNoEntry()
3043     Выходит из ближайшего цикла или switch — break;
3044   Ветка ETextureDimension::Texture2D
3044     Записывает в Texture.SRV.Dimension значение EDimension::Texture2D
3044     Выходит из ближайшего цикла или switch — break;
3045   Ветка ETextureDimension::Texture2DArray
3045     Записывает в Texture.SRV.Dimension значение EDimension::Texture2DArray
3045     Выходит из ближайшего цикла или switch — break;
3046   Ветка ETextureDimension::Texture3D
3046     Записывает в Texture.SRV.Dimension значение EDimension::Texture3D
3046     Выходит из ближайшего цикла или switch — break;
3047   Ветка ETextureDimension::TextureCube
3047     Записывает в Texture.SRV.Dimension значение EDimension::TextureCube
3047     Выходит из ближайшего цикла или switch — break;
3048   Ветка ETextureDimension::TextureCubeArray
3048     Записывает в Texture.SRV.Dimension значение EDimension::TextureCubeArray
3048     Выходит из ближайшего цикла или switch — break;
3050 Возвращает *this
```

<a id="sym-1517167"></a>

## FRHIViewDesc::FTextureSRV::FInitializer::SetDimensionFromTexture

Source/Runtime/RHI/Public/RHIResources.h, строка 3057 · function

```
FInitializer & FRHIViewDesc::FTextureSRV::FInitializer::SetDimensionFromTexture(FRHITexture * TargetTexture)
```

Границы Ctags · строки 3057–3062

```
3059 Вызывает check(TargetTexture)
3060 Вызывает SetDimension(TargetTexture->GetDesc().Dimension)
3061 Возвращает *this
```

<a id="sym-1517168"></a>

## FRHIViewDesc::FTextureSRV::FInitializer::SetFormat

Source/Runtime/RHI/Public/RHIResources.h, строка 3064 · function

```
FInitializer & FRHIViewDesc::FTextureSRV::FInitializer::SetFormat(EPixelFormat InFormat)
```

Границы Ctags · строки 3064–3068

```
3066 Записывает в Texture.SRV.Format значение InFormat
3067 Возвращает *this
```

<a id="sym-1517169"></a>

## FRHIViewDesc::FTextureSRV::FInitializer::SetPlane

Source/Runtime/RHI/Public/RHIResources.h, строка 3070 · function

```
FInitializer & FRHIViewDesc::FTextureSRV::FInitializer::SetPlane(ERHITexturePlane InPlane)
```

Границы Ctags · строки 3070–3074

```
3072 Записывает в Texture.SRV.Plane значение InPlane
3073 Возвращает *this
```

<a id="sym-1517170"></a>

## FRHIViewDesc::FTextureSRV::FInitializer::SetMipRange

Source/Runtime/RHI/Public/RHIResources.h, строка 3076 · function

```
FInitializer & FRHIViewDesc::FTextureSRV::FInitializer::SetMipRange(uint8 InFirstMip,uint8 InNumMips)
```

Границы Ctags · строки 3076–3081

```
3078 Записывает в Texture.SRV.MipRange.First значение InFirstMip
3079 Записывает в Texture.SRV.MipRange.Num значение InNumMips
3080 Возвращает *this
```

<a id="sym-1517171"></a>

## FRHIViewDesc::FTextureSRV::FInitializer::SetArrayRange

Source/Runtime/RHI/Public/RHIResources.h, строка 3093 · function

```
FInitializer & FRHIViewDesc::FTextureSRV::FInitializer::SetArrayRange(uint16 InFirstElement,uint16 InNumElements)
```

Границы Ctags · строки 3093–3098

```
3095 Записывает в Texture.SRV.ArrayRange.First значение InFirstElement
3096 Записывает в Texture.SRV.ArrayRange.Num значение InNumElements
3097 Возвращает *this
```

<a id="sym-1517172"></a>

## FRHIViewDesc::FTextureSRV::FInitializer::SetDisableSRGB

Source/Runtime/RHI/Public/RHIResources.h, строка 3100 · function

```
FInitializer & FRHIViewDesc::FTextureSRV::FInitializer::SetDisableSRGB(bool InDisableSRGB)
```

Границы Ctags · строки 3100–3104

```
3102 Записывает в Texture.SRV.bDisableSRGB значение InDisableSRGB
3103 Возвращает *this
```

<a id="sym-1517173"></a>

## FRHIViewDesc::FTextureUAV::FInitializer::FInitializer

Source/Runtime/RHI/Public/RHIResources.h, строка 3113 · function

```
FRHIViewDesc::FTextureUAV::FInitializer::FInitializer()
```

AST · строки 3113–3118

```
3114 Инициализирует — : FRHIViewDesc(EViewType::TextureUAV)
3117 Записывает в Texture.UAV.MipRange.Num значение 1
```

<a id="sym-1517174"></a>

## FRHIViewDesc::FTextureUAV::FInitializer::SetDimension

Source/Runtime/RHI/Public/RHIResources.h, строка 3129 · function

```
FInitializer & FRHIViewDesc::FTextureUAV::FInitializer::SetDimension(ETextureDimension InDimension)
```

Границы Ctags · строки 3129–3141

```
3131 Выбор ветви — switch (InDimension)
3133   Ветка default
3133     Вызывает checkNoEntry()
3133     Выходит из ближайшего цикла или switch — break;
3134   Ветка ETextureDimension::Texture2D
3134     Записывает в Texture.UAV.Dimension значение EDimension::Texture2D
3134     Выходит из ближайшего цикла или switch — break;
3135   Ветка ETextureDimension::Texture2DArray
3135     Записывает в Texture.UAV.Dimension значение EDimension::Texture2DArray
3135     Выходит из ближайшего цикла или switch — break;
3136   Ветка ETextureDimension::Texture3D
3136     Записывает в Texture.UAV.Dimension значение EDimension::Texture3D
3136     Выходит из ближайшего цикла или switch — break;
3137   Ветка ETextureDimension::TextureCube
3137     Записывает в Texture.UAV.Dimension значение EDimension::TextureCube
3137     Выходит из ближайшего цикла или switch — break;
3138   Ветка ETextureDimension::TextureCubeArray
3138     Записывает в Texture.UAV.Dimension значение EDimension::TextureCubeArray
3138     Выходит из ближайшего цикла или switch — break;
3140 Возвращает *this
```

<a id="sym-1517175"></a>

## FRHIViewDesc::FTextureUAV::FInitializer::SetDimensionFromTexture

Source/Runtime/RHI/Public/RHIResources.h, строка 3147 · function

```
FInitializer & FRHIViewDesc::FTextureUAV::FInitializer::SetDimensionFromTexture(FRHITexture * TargetTexture)
```

Границы Ctags · строки 3147–3152

```
3149 Вызывает check(TargetTexture)
3150 Вызывает SetDimension(TargetTexture->GetDesc().Dimension)
3151 Возвращает *this
```

<a id="sym-1517176"></a>

## FRHIViewDesc::FTextureUAV::FInitializer::SetFormat

Source/Runtime/RHI/Public/RHIResources.h, строка 3154 · function

```
FInitializer & FRHIViewDesc::FTextureUAV::FInitializer::SetFormat(EPixelFormat InFormat)
```

Границы Ctags · строки 3154–3158

```
3156 Записывает в Texture.UAV.Format значение InFormat
3157 Возвращает *this
```

<a id="sym-1517177"></a>

## FRHIViewDesc::FTextureUAV::FInitializer::SetPlane

Source/Runtime/RHI/Public/RHIResources.h, строка 3160 · function

```
FInitializer & FRHIViewDesc::FTextureUAV::FInitializer::SetPlane(ERHITexturePlane InPlane)
```

Границы Ctags · строки 3160–3164

```
3162 Записывает в Texture.UAV.Plane значение InPlane
3163 Возвращает *this
```

<a id="sym-1517178"></a>

## FRHIViewDesc::FTextureUAV::FInitializer::SetMipLevel

Source/Runtime/RHI/Public/RHIResources.h, строка 3166 · function

```
FInitializer & FRHIViewDesc::FTextureUAV::FInitializer::SetMipLevel(uint8 InMipLevel)
```

Границы Ctags · строки 3166–3170

```
3168 Записывает в Texture.UAV.MipRange.First значение InMipLevel
3169 Возвращает *this
```

<a id="sym-1517179"></a>

## FRHIViewDesc::FTextureUAV::FInitializer::SetArrayRange

Source/Runtime/RHI/Public/RHIResources.h, строка 3182 · function

```
FInitializer & FRHIViewDesc::FTextureUAV::FInitializer::SetArrayRange(uint16 InFirstElement,uint16 InNumElements)
```

Границы Ctags · строки 3182–3187

```
3184 Записывает в Texture.UAV.ArrayRange.First значение InFirstElement
3185 Записывает в Texture.UAV.ArrayRange.Num значение InNumElements
3186 Возвращает *this
```

<a id="sym-1517180"></a>

## FRHIViewDesc::CreateBufferSRV

Source/Runtime/RHI/Public/RHIResources.h, строка 3190 · function

```
FRHIViewDesc::FBufferSRV::FInitializer FRHIViewDesc::CreateBufferSRV()
```

Возвращает результат FRHIViewDesc::FBufferSRV::FInitializer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3190–3193

```
3192 Возвращает FRHIViewDesc::FBufferSRV::FInitializer()
```

<a id="sym-1517181"></a>

## FRHIViewDesc::CreateBufferUAV

Source/Runtime/RHI/Public/RHIResources.h, строка 3195 · function

```
FRHIViewDesc::FBufferUAV::FInitializer FRHIViewDesc::CreateBufferUAV()
```

Возвращает результат FRHIViewDesc::FBufferUAV::FInitializer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3195–3198

```
3197 Возвращает FRHIViewDesc::FBufferUAV::FInitializer()
```

<a id="sym-1517182"></a>

## FRHIViewDesc::CreateTextureSRV

Source/Runtime/RHI/Public/RHIResources.h, строка 3200 · function

```
FRHIViewDesc::FTextureSRV::FInitializer FRHIViewDesc::CreateTextureSRV()
```

Возвращает результат FRHIViewDesc::FTextureSRV::FInitializer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3200–3203

```
3202 Возвращает FRHIViewDesc::FTextureSRV::FInitializer()
```

<a id="sym-1517183"></a>

## FRHIViewDesc::CreateTextureUAV

Source/Runtime/RHI/Public/RHIResources.h, строка 3205 · function

```
FRHIViewDesc::FTextureUAV::FInitializer FRHIViewDesc::CreateTextureUAV()
```

Возвращает результат FRHIViewDesc::FTextureUAV::FInitializer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3205–3208

```
3207 Возвращает FRHIViewDesc::FTextureUAV::FInitializer()
```

<a id="sym-1517184"></a>

## FRHIView::FRHIView

Source/Runtime/RHI/Public/RHIResources.h, строка 3307 · function

```
FRHIView::FRHIView(ERHIResourceType InResourceType,FRHIViewableResource * InResource,FRHIViewDesc const & InViewDesc)
```

AST · строки 3307–3313

```
3308 Инициализирует — : FRHIResource(InResourceType) , Resource(InResource) , ViewDesc(InViewDesc)
3312 Вызывает checkf(InResource, TEXT("Cannot create a view of a nullptr resource."))
```

<a id="sym-1517185"></a>

## FRHIView::GetBindlessHandle

Source/Runtime/RHI/Public/RHIResources.h, строка 3315 · function

```
FRHIDescriptorHandle FRHIView::GetBindlessHandle() const
```

Возвращает результат FRHIDescriptorHandle без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3315–3318

```
3317 Возвращает FRHIDescriptorHandle()
```

<a id="sym-1517186"></a>

## FRHIView::GetResource

Source/Runtime/RHI/Public/RHIResources.h, строка 3320 · function

```
FRHIViewableResource * FRHIView::GetResource() const
```

AST · строки 3320–3323

```
3322 Возвращает Resource
```

<a id="sym-1517187"></a>

## FRHIView::GetBuffer

Source/Runtime/RHI/Public/RHIResources.h, строка 3325 · function

```
FRHIBuffer * FRHIView::GetBuffer() const
```

AST · строки 3325–3329

```
3327 Вызывает check(ViewDesc.IsBuffer())
3328 Возвращает static_cast<FRHIBuffer*>(Resource.GetReference())
```

<a id="sym-1517188"></a>

## FRHIView::GetTexture

Source/Runtime/RHI/Public/RHIResources.h, строка 3331 · function

```
FRHITexture * FRHIView::GetTexture() const
```

AST · строки 3331–3335

```
3333 Вызывает check(ViewDesc.IsTexture())
3334 Возвращает static_cast<FRHITexture*>(Resource.GetReference())
```

<a id="sym-1517189"></a>

## FRHIView::IsBuffer

Source/Runtime/RHI/Public/RHIResources.h, строка 3337 · function

```
bool FRHIView::IsBuffer() const
```

AST · строки 3337–3337

```
3337 Возвращает ViewDesc.IsBuffer ()
```

<a id="sym-1517190"></a>

## FRHIView::IsTexture

Source/Runtime/RHI/Public/RHIResources.h, строка 3338 · function

```
bool FRHIView::IsTexture() const
```

Возвращает результат ViewDesc.IsTexture без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3338–3338

```
3338 Возвращает ViewDesc.IsTexture()
```

<a id="sym-1517191"></a>

## FRHIView::GetViewIdentity

Source/Runtime/RHI/Public/RHIResources.h, строка 3341 · function

```
RHIValidation::FViewIdentity FRHIView::GetViewIdentity() const
```

Возвращает результат RHIValidation::FViewIdentity с аргументами Resource, ViewDesc. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3341–3344

```
3343 Возвращает RHIValidation::FViewIdentity(Resource, ViewDesc)
```

<a id="sym-1517192"></a>

## FRHIView::GetDesc

Source/Runtime/RHI/Public/RHIResources.h, строка 3347 · function

```
FRHIViewDesc const & FRHIView::GetDesc() const
```

Границы Ctags · строки 3347–3350

```
3349 Возвращает ViewDesc
```

<a id="sym-1517193"></a>

## FRHIUnorderedAccessView::FRHIUnorderedAccessView

Source/Runtime/RHI/Public/RHIResources.h, строка 3362 · function

```
FRHIUnorderedAccessView::FRHIUnorderedAccessView(FRHIViewableResource * InResource,FRHIViewDesc const & InViewDesc)
```

AST · строки 3362–3366

```
3363 Инициализирует — : FRHIView(RRT_UnorderedAccessView, InResource, InViewDesc)
3365 Вызывает check(ViewDesc.IsUAV())
```

<a id="sym-1517194"></a>

## FRHIShaderResourceView::FRHIShaderResourceView

Source/Runtime/RHI/Public/RHIResources.h, строка 3372 · function

```
FRHIShaderResourceView::FRHIShaderResourceView(FRHIViewableResource * InResource,FRHIViewDesc const & InViewDesc)
```

AST · строки 3372–3376

```
3373 Инициализирует — : FRHIView(RRT_ShaderResourceView, InResource, InViewDesc)
3375 Вызывает check(ViewDesc.IsSRV())
```

<a id="sym-1517195"></a>

## RHIDescriptorTypeFromViewType

Source/Runtime/RHI/Public/RHIResources.h, строка 3379 · function

```
ERHIDescriptorType RHIDescriptorTypeFromViewType(FRHIViewDesc::EViewType ViewType)
```

AST · строки 3379–3396

```
3381 Выбор ветви — switch (ViewType)
3383   Ветка default
3384   Ветка FRHIViewDesc::EViewType::BufferSRV
3385     Возвращает ERHIDescriptorType::BufferSRV
3387   Ветка FRHIViewDesc::EViewType::BufferUAV
3388     Возвращает ERHIDescriptorType::BufferUAV
3390   Ветка FRHIViewDesc::EViewType::TextureSRV
3391     Возвращает ERHIDescriptorType::TextureSRV
3393   Ветка FRHIViewDesc::EViewType::TextureUAV
3394     Возвращает ERHIDescriptorType::TextureUAV
```

<a id="sym-1517196"></a>

## RHIDescriptorTypeFromViewDesc

Source/Runtime/RHI/Public/RHIResources.h, строка 3398 · function

```
ERHIDescriptorType RHIDescriptorTypeFromViewDesc(const FRHIViewDesc & InViewDesc)
```

Возвращает результат RHIDescriptorTypeFromViewType с аргументами InViewDesc.Common.ViewType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3398–3401

```
3400 Возвращает RHIDescriptorTypeFromViewType(InViewDesc.Common.ViewType)
```

<a id="sym-1517197"></a>

## FRayTracingGeometryOfflineDataHeader::IsValid

Source/Runtime/RHI/Public/RHIResources.h, строка 3411 · function

```
bool FRayTracingGeometryOfflineDataHeader::IsValid() const
```

AST · строки 3411–3414

```
3413 Возвращает *this != FRayTracingGeometryOfflineDataHeader()
```

<a id="sym-1517198"></a>

## FRayTracingGeometryOfflineDataHeader::operator ==

Source/Runtime/RHI/Public/RHIResources.h, строка 3416 · function

```
bool FRayTracingGeometryOfflineDataHeader::operator ==(const FRayTracingGeometryOfflineDataHeader & Other) const
```

AST · строки 3416–3424

```
3418 Возвращает Reserved[0] == Other.Reserved[0] && Reserved[1] == Other.Reserved[1] && Reserved[2] == Other.Reserved[2] && Reserved[3] == Other.Reserved[3] && Reserved[4] == Other.Reserved[4] && Reserved[5] == Other.Reserved[5]
```

<a id="sym-1517199"></a>

## FRayTracingGeometryOfflineDataHeader::operator !=

Source/Runtime/RHI/Public/RHIResources.h, строка 3426 · function

```
bool FRayTracingGeometryOfflineDataHeader::operator !=(const FRayTracingGeometryOfflineDataHeader & Other) const
```

AST · строки 3426–3429

```
3428 Возвращает !(*this == Other)
```

<a id="sym-1517200"></a>

## operator <<

Source/Runtime/RHI/Public/RHIResources.h, строка 3431 · function

```
FArchive & operator <<(FArchive & Ar,FRayTracingGeometryOfflineDataHeader & Header)
```

Границы Ctags · строки 3431–3440

```
3433 Операция — Ar << Header.Reserved[0]
3434 Операция — Ar << Header.Reserved[1]
3435 Операция — Ar << Header.Reserved[2]
3436 Операция — Ar << Header.Reserved[3]
3437 Операция — Ar << Header.Reserved[4]
3438 Операция — Ar << Header.Reserved[5]
3439 Возвращает Ar
```

<a id="sym-1517201"></a>

## DECLARE_INTRINSIC_TYPE_LAYOUT

Source/Runtime/RHI/Public/RHIResources.h, строка 3463 · prototype

```
DECLARE_INTRINSIC_TYPE_LAYOUT(ERayTracingGeometryType)
```

[Одноимённые определения макроса](macros.md#macro-325)

<a id="sym-1517202"></a>

## DECLARE_INTRINSIC_TYPE_LAYOUT

Source/Runtime/RHI/Public/RHIResources.h, строка 3476 · prototype

```
DECLARE_INTRINSIC_TYPE_LAYOUT(ERayTracingGeometryInitializerType)
```

[Одноимённые определения макроса](macros.md#macro-325)

<a id="sym-1517203"></a>

## FRayTracingGeometryInitializer::GetIndexBufferStride

Source/Runtime/RHI/Public/RHIResources.h, строка 3549 · function

```
uint32 FRayTracingGeometryInitializer::GetIndexBufferStride() const
```

AST с фрагментами · строки 3549–3565

```
3551 Если (IndexBufferStride != 0)
3553   Возвращает IndexBufferStride
3556 Если (IndexBuffer)
3558   Вызывает ensureMsgf(false, TEXT("FRayTracingGeometryInitializer::IndexBufferStride not set; falling back to IndexBuffer->GetStride(). ") TEXT("Set IndexBufferStride when building the initializer to avoid a data race with index buffer streaming."))
3561   Возвращает IndexBuffer->GetStride()
3564 Возвращает 0
```

<a id="sym-1517204"></a>

## operator ==

Source/Runtime/RHI/Public/RHIResources.h, строка 3569 · function

```
bool operator ==(const FRayTracingGeometryInitializer & LHS,const FRayTracingGeometryInitializer & RHS)
```

AST · строки 3569–3627

```
3573 Если (LHS.IndexBuffer != RHS.IndexBuffer || LHS.IndexBufferOffset != RHS.IndexBufferOffset || LHS.IndexBufferStride != RHS.IndexBufferStride || LHS.GeometryType != RHS.GeometryType || LHS.TotalPrimitiveCount != RHS.TotalPrimitiveCount)
3579   Возвращает false
3583 Если (LHS.Segments.Num() != RHS.Segments.Num())
3585   Возвращает false
3588 Цикл — for (int32 SegmentIndex = 0; SegmentIndex < LHS.Segments.Num(); ++SegmentIndex)
3595   Если (LHS.Segments[SegmentIndex].VertexBuffer != RHS.Segments[SegmentIndex].VertexBuffer || LHS.Segments[SegmentIndex].VertexBufferElementType != RHS.Segments[SegmentIndex].VertexBufferElementType || LHS.Segments[SegmentIndex].VertexBufferOffset != RHS.Segments[SegmentIndex].VertexBufferOffset || LHS.Segments[SegmentIndex].VertexBufferStride != RHS.Segments[SegmentIndex].VertexBufferStride || LHS.Segments[SegmentIndex].MaxVertices != RHS.Segments[SegmentIndex].MaxVertices || LHS.Segments[SegmentIndex].FirstPrimitive != RHS.Segments[SegmentIndex].FirstPrimitive || LHS.Segments[SegmentIndex].NumPrimitives != RHS.Segments[SegmentIndex].NumPrimitives || LHS.Segments[SegmentIndex].bForceOpaque != RHS.Segments[SegmentIndex].bForceOpaque || LHS.Segments[SegmentIndex].bAllowDuplicateAnyHitShaderInvocation != RHS.Segments[SegmentIndex].bAllowDuplicateAnyHitShaderInvocation || LHS.Segments[SegmentIndex].bEnabled != RHS.Segments[SegmentIndex].bEnabled)
3606     Возвращает false
3610 Если (LHS.OfflineData != RHS.OfflineData || LHS.SourceGeometry != RHS.SourceGeometry || LHS.bFastBuild != RHS.bFastBuild || LHS.bAllowUpdate != RHS.bAllowUpdate || LHS.bAllowCompaction != RHS.bAllowCompaction || LHS.Type != RHS.Type)
3617   Возвращает false
3621 Если (LHS.OwnerName != RHS.OwnerName)
3623   Возвращает false
3626 Возвращает true
```

<a id="sym-1517205"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/RHI/Public/RHIResources.h, строка 3648 · prototype

```
ENUM_CLASS_FLAGS(ERayTracingAccelerationStructureFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1517206"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/RHI/Public/RHIResources.h, строка 3655 · prototype

```
ENUM_CLASS_FLAGS(ERayTracingShaderBindingTableLifetime)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1517207"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/RHI/Public/RHIResources.h, строка 3663 · prototype

```
ENUM_CLASS_FLAGS(ERayTracingShaderBindingMode)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1517208"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/RHI/Public/RHIResources.h, строка 3670 · prototype

```
ENUM_CLASS_FLAGS(ERayTracingHitGroupIndexingMode)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1517209"></a>

## FRayTracingSceneInitializer::FRayTracingSceneInitializer

Source/Runtime/RHI/Public/RHIResources.h, строка 3724 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FRayTracingSceneInitializer::FRayTracingSceneInitializer()
```

Явное объявление · строки 3724–3724

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1517210"></a>

## FRayTracingSceneInitializer::FRayTracingSceneInitializer

Source/Runtime/RHI/Public/RHIResources.h, строка 3725 · prototype

```
FRayTracingSceneInitializer::FRayTracingSceneInitializer(FRayTracingSceneInitializer &&)
```

Явное объявление · строки 3725–3725

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1517211"></a>

## FRayTracingSceneInitializer::operator =

Source/Runtime/RHI/Public/RHIResources.h, строка 3726 · prototype

```
FRayTracingSceneInitializer & FRayTracingSceneInitializer::operator =(FRayTracingSceneInitializer &&)
```

Явное объявление · строки 3726–3726

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1517212"></a>

## FRHIRayTracingAccelerationStructure::GetSizeInfo

Source/Runtime/RHI/Public/RHIResources.h, строка 3752 · function

```
FRayTracingAccelerationStructureSize FRHIRayTracingAccelerationStructure::GetSizeInfo() const
```

AST · строки 3752–3755

```
3754 Возвращает SizeInfo
```

<a id="sym-1517213"></a>

## FRHIRayTracingAccelerationStructure::FRHIRayTracingAccelerationStructure

Source/Runtime/RHI/Public/RHIResources.h, строка 3758 · function

```
FRHIRayTracingAccelerationStructure::FRHIRayTracingAccelerationStructure(bool bIsRayTracingScene)
```

AST · строки 3758–3760

```
3759 Инициализирует — : FRHIResource(bIsRayTracingScene ? RRT_RayTracingScene : RRT_RayTracingGeometry)
3760 Пустое тело функции.
```

<a id="sym-1517214"></a>

## FRHIRayTracingGeometry::FRHIRayTracingGeometry

Source/Runtime/RHI/Public/RHIResources.h, строка 3771 · function

```
FRHIRayTracingGeometry::FRHIRayTracingGeometry()
```

AST · строки 3771–3773

```
3772 Инициализирует — : FRHIRayTracingAccelerationStructure(false)
3773 Пустое тело функции.
```

<a id="sym-1517215"></a>

## FRHIRayTracingGeometry::FRHIRayTracingGeometry

Source/Runtime/RHI/Public/RHIResources.h, строка 3775 · function

```
FRHIRayTracingGeometry::FRHIRayTracingGeometry(const FRayTracingGeometryInitializer & InInitializer)
```

AST · строки 3775–3778

```
3776 Инициализирует — : FRHIRayTracingAccelerationStructure(false) , Initializer(InInitializer)
3778 Пустое тело функции.
```

<a id="sym-1517216"></a>

## FRHIRayTracingGeometry::GetAccelerationStructureAddress

Source/Runtime/RHI/Public/RHIResources.h, строка 3782 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FRayTracingAccelerationStructureAddress FRHIRayTracingGeometry::GetAccelerationStructureAddress(uint64 GPUIndex) const
```

Явное объявление · строки 3782–3782

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1517217"></a>

## FRHIRayTracingGeometry::IsCompressed

Source/Runtime/RHI/Public/RHIResources.h, строка 3785 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS bool FRHIRayTracingGeometry::IsCompressed() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 3785–3785

```
3785 Возвращает false
```

<a id="sym-1517218"></a>

## FRHIRayTracingGeometry::GetInitializer

Source/Runtime/RHI/Public/RHIResources.h, строка 3787 · function

```
const FRayTracingGeometryInitializer & FRHIRayTracingGeometry::GetInitializer() const
```

Границы Ctags · строки 3787–3790

```
3789 Возвращает Initializer
```

<a id="sym-1517219"></a>

## FRHIRayTracingGeometry::GetNumSegments

Source/Runtime/RHI/Public/RHIResources.h, строка 3792 · function

```
uint32 FRHIRayTracingGeometry::GetNumSegments() const
```

Возвращает результат Initializer.Segments.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 3792–3795

```
3794 Возвращает Initializer.Segments.Num()
```

<a id="sym-1517220"></a>

## FRHIRayTracingGeometry::ValidateIndexBufferStride

Source/Runtime/RHI/Public/RHIResources.h, строка 3799 · function

```
void FRHIRayTracingGeometry::ValidateIndexBufferStride() const
```

AST с фрагментами · строки 3799–3810

```
3801 Ветка препроцессора — #if DO_CHECK
3802   Если (Initializer.IndexBuffer && Initializer.IndexBufferStride != 0)
3804     Вызывает ensureMsgf(Initializer.IndexBufferStride == Initializer.IndexBuffer->GetStride(), TEXT("FRayTracingGeometryInitializer::IndexBufferStride (%u) does not match the live index buffer ") TEXT("stride (%u) at build time - the captured stride is stale or was set incorrectly by the producer."), Initializer.IndexBufferStride, Initializer.IndexBuffer->GetStride())
```

<a id="sym-1517221"></a>

## FRHIRayTracingScene::FRHIRayTracingScene

Source/Runtime/RHI/Public/RHIResources.h, строка 3820 · function

```
FRHIRayTracingScene::FRHIRayTracingScene()
```

AST · строки 3820–3822

```
3821 Инициализирует — : FRHIRayTracingAccelerationStructure(true)
3822 Пустое тело функции.
```

<a id="sym-1517222"></a>

## FRHIRayTracingScene::GetInitializer

Source/Runtime/RHI/Public/RHIResources.h, строка 3824 · prototype

```
const FRayTracingSceneInitializer & FRHIRayTracingScene::GetInitializer() const
```

Явное объявление · строки 3824–3824

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1517223"></a>

## FRHIRayTracingScene::SetReferencedResources

Source/Runtime/RHI/Public/RHIResources.h, строка 3827 · prototype

```
void FRHIRayTracingScene::SetReferencedResources(TConstArrayView<FRHIRayTracingGeometry * > InReferencedGeometries,TConstArrayView<FRHIBuffer * > InReferencedBuffers)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514178)

<a id="sym-1517224"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/RHI/Public/RHIResources.h, строка 3875 · prototype

```
ENUM_CLASS_FLAGS(ERayTracingClusterOperationFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1517225"></a>

## FRHIShaderBindingTable::FRHIShaderBindingTable

Source/Runtime/RHI/Public/RHIResources.h, строка 3943 · function

```
FRHIShaderBindingTable::FRHIShaderBindingTable(const FRayTracingShaderBindingTableInitializer & InInitializer)
```

AST · строки 3943–3949

```
3944 Инициализирует — : FRHIResource(RRT_RayTracingShaderBindingTable) #if ENABLE_RHI_VALIDATION , RHIValidation::FShaderBindingTable(InInitializer) #endif , Initializer(InInitializer)
3949 Пустое тело функции.
```

<a id="sym-1517226"></a>

## FRHIShaderBindingTable::GetInitializer

Source/Runtime/RHI/Public/RHIResources.h, строка 3951 · function

```
const FRayTracingShaderBindingTableInitializer & FRHIShaderBindingTable::GetInitializer() const
```

Границы Ctags · строки 3951–3954

```
3953 Возвращает Initializer
```

<a id="sym-1517227"></a>

## FRHIShaderBindingTable::GetInlineBindingDataSizeAndStride

Source/Runtime/RHI/Public/RHIResources.h, строка 3958 · function

```
FRHISizeAndStride FRHIShaderBindingTable::GetInlineBindingDataSizeAndStride() const
```

AST · строки 3958–3961

```
3960 Возвращает FRHISizeAndStride{0,0}
```

<a id="sym-1517228"></a>

## FRHIShaderBundle::FRHIShaderBundle

Source/Runtime/RHI/Public/RHIResources.h, строка 3999 · prototype

```
FRHIShaderBundle::FRHIShaderBundle()
```

Явное объявление · строки 3999–3999

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1517229"></a>

## FRHIShaderBundle::FRHIShaderBundle

Source/Runtime/RHI/Public/RHIResources.h, строка 4000 · function

```
FRHIShaderBundle::FRHIShaderBundle(const FShaderBundleCreateInfo & CreateInfo)
```

AST · строки 4000–4028

```
4001 Инициализирует — : FRHIResource(RRT_ShaderBundle) , NumRecords(CreateInfo.NumRecords) , ArgOffset(CreateInfo.ArgOffset) , ArgStride(CreateInfo.ArgStride) , Mode(CreateInfo.Mode)
4007 Ветка препроцессора — #if DO_CHECK
4008   Если (Mode == ERHIShaderBundleMode::CS)
4011     Вызывает check(ArgStride >= 12u)
4013   Иначе
4013     Если (Mode == ERHIShaderBundleMode::MSPS)
4016       Вызывает check(ArgStride >= 4u)
4018     Иначе
4018       Если (Mode == ERHIShaderBundleMode::VSPS)
4021         Вызывает check(ArgStride >= 16u)
4023       Иначе
4025         Вызывает checkNoEntry()
```

<a id="sym-1517230"></a>

## FRHIShaderBundle::GetModeName

Source/Runtime/RHI/Public/RHIResources.h, строка 4030 · function

```
const TCHAR * FRHIShaderBundle::GetModeName() const
```

AST · строки 4030–4046

```
4032 Выбор ветви — switch (Mode)
4034   Ветка ERHIShaderBundleMode::CS
4035     Возвращает TEXT("CS")
4036   Ветка ERHIShaderBundleMode::MSPS
4037     Возвращает TEXT("MSPS")
4038   Ветка ERHIShaderBundleMode::VSPS
4039     Возвращает TEXT("VSPS")
4040     Выходит из ближайшего цикла или switch — break;
4041   Ветка ERHIShaderBundleMode::MAX
4042   Ветка default
4043     Вызывает checkNoEntry()
4044     Возвращает TEXT("<none>")
```

<a id="sym-1517231"></a>

## FRHIStagingBuffer::FRHIStagingBuffer

Source/Runtime/RHI/Public/RHIResources.h, строка 4055 · function

```
FRHIStagingBuffer::FRHIStagingBuffer()
```

AST · строки 4055–4058

```
4056 Инициализирует — : FRHIResource(RRT_StagingBuffer) , bIsLocked(false)
4058 Пустое тело функции.
```

<a id="sym-1517232"></a>

## FRHIStagingBuffer::~FRHIStagingBuffer

Source/Runtime/RHI/Public/RHIResources.h, строка 4060 · prototype

```
FRHIStagingBuffer::~FRHIStagingBuffer()
```

Явное объявление · строки 4060–4060

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1517233"></a>

## FRHIStagingBuffer::Lock

Source/Runtime/RHI/Public/RHIResources.h, строка 4062 · prototype

```
void * FRHIStagingBuffer::Lock(uint32 Offset,uint32 NumBytes)
```

Явное объявление · строки 4062–4062

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1517234"></a>

## FRHIStagingBuffer::Unlock

Source/Runtime/RHI/Public/RHIResources.h, строка 4063 · prototype

```
void FRHIStagingBuffer::Unlock()
```

Явное объявление · строки 4063–4063

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1517235"></a>

## FRHIStagingBuffer::GetGPUSizeBytes

Source/Runtime/RHI/Public/RHIResources.h, строка 4066 · function

```
uint64 FRHIStagingBuffer::GetGPUSizeBytes() const
```

AST · строки 4066–4066

```
4066 Возвращает 0
```

<a id="sym-1517236"></a>

## FGenericRHIStagingBuffer::FGenericRHIStagingBuffer

Source/Runtime/RHI/Public/RHIResources.h, строка 4075 · function

```
FGenericRHIStagingBuffer::FGenericRHIStagingBuffer()
```

AST · строки 4075–4077

```
4076 Инициализирует — : FRHIStagingBuffer()
4077 Пустое тело функции.
```

<a id="sym-1517237"></a>

## FGenericRHIStagingBuffer::~FGenericRHIStagingBuffer

Source/Runtime/RHI/Public/RHIResources.h, строка 4079 · prototype

```
FGenericRHIStagingBuffer::~FGenericRHIStagingBuffer()
```

Явное объявление · строки 4079–4079

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1517238"></a>

## FGenericRHIStagingBuffer::Lock

Source/Runtime/RHI/Public/RHIResources.h, строка 4081 · prototype

```
void * FGenericRHIStagingBuffer::Lock(uint32 Offset,uint32 NumBytes)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514130)

<a id="sym-1517239"></a>

## FGenericRHIStagingBuffer::Unlock

Source/Runtime/RHI/Public/RHIResources.h, строка 4082 · prototype

```
void FGenericRHIStagingBuffer::Unlock()
```

[Разбор связанной реализации](symbols-1515.md#sym-1514131)

<a id="sym-1517240"></a>

## FGenericRHIStagingBuffer::GetGPUSizeBytes

Source/Runtime/RHI/Public/RHIResources.h, строка 4083 · function

```
uint64 FGenericRHIStagingBuffer::GetGPUSizeBytes() const
```

AST · строки 4083–4083

```
4083 Возвращает ShadowBuffer.IsValid() ? ShadowBuffer->GetSize() : 0
```

<a id="sym-1517241"></a>

## FRHIRenderTargetView::FRHIRenderTargetView

Source/Runtime/RHI/Public/RHIResources.h, строка 4101 · prototype

```
FRHIRenderTargetView::FRHIRenderTargetView()
```

Явное объявление · строки 4101–4101

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1517242"></a>

## FRHIRenderTargetView::FRHIRenderTargetView

Source/Runtime/RHI/Public/RHIResources.h, строка 4102 · prototype

```
FRHIRenderTargetView::FRHIRenderTargetView(FRHIRenderTargetView &&)
```

Явное объявление · строки 4102–4102

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1517243"></a>

## FRHIRenderTargetView::FRHIRenderTargetView

Source/Runtime/RHI/Public/RHIResources.h, строка 4103 · prototype

```
FRHIRenderTargetView::FRHIRenderTargetView(const FRHIRenderTargetView &)
```

Явное объявление · строки 4103–4103

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1517244"></a>

## FRHIRenderTargetView::operator =

Source/Runtime/RHI/Public/RHIResources.h, строка 4104 · prototype

```
FRHIRenderTargetView & FRHIRenderTargetView::operator =(FRHIRenderTargetView &&)
```

Явное объявление · строки 4104–4104

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1517245"></a>

## FRHIRenderTargetView::operator =

Source/Runtime/RHI/Public/RHIResources.h, строка 4105 · prototype

```
FRHIRenderTargetView & FRHIRenderTargetView::operator =(const FRHIRenderTargetView &)
```

Явное объявление · строки 4105–4105

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1517246"></a>

## FRHIRenderTargetView::FRHIRenderTargetView

Source/Runtime/RHI/Public/RHIResources.h, строка 4108 · function

```
FRHIRenderTargetView::FRHIRenderTargetView(FRHITexture * InTexture,ERenderTargetLoadAction InLoadAction)
```

AST · строки 4108–4114

```
4108 Инициализирует — : Texture(InTexture), MipIndex(0), ArraySliceIndex(-1), LoadAction(InLoadAction), StoreAction(ERenderTargetStoreAction::EStore)
4114 Пустое тело функции.
```

<a id="sym-1517247"></a>

## FRHIRenderTargetView::FRHIRenderTargetView

Source/Runtime/RHI/Public/RHIResources.h, строка 4117 · function

```
FRHIRenderTargetView::FRHIRenderTargetView(FRHITexture * InTexture,ERenderTargetLoadAction InLoadAction,uint32 InMipIndex,uint32 InArraySliceIndex)
```

AST · строки 4117–4123

```
4117 Инициализирует — : Texture(InTexture), MipIndex(InMipIndex), ArraySliceIndex(InArraySliceIndex), LoadAction(InLoadAction), StoreAction(ERenderTargetStoreAction::EStore)
4123 Пустое тело функции.
```

<a id="sym-1517248"></a>

## FRHIRenderTargetView::FRHIRenderTargetView

Source/Runtime/RHI/Public/RHIResources.h, строка 4125 · function

```
FRHIRenderTargetView::FRHIRenderTargetView(FRHITexture * InTexture,uint32 InMipIndex,uint32 InArraySliceIndex,ERenderTargetLoadAction InLoadAction,ERenderTargetStoreAction InStoreAction)
```

AST · строки 4125–4131

```
4125 Инициализирует — : Texture(InTexture), MipIndex(InMipIndex), ArraySliceIndex(InArraySliceIndex), LoadAction(InLoadAction), StoreAction(InStoreAction)
4131 Пустое тело функции.
```

<a id="sym-1517249"></a>

## FRHIRenderTargetView::operator ==

Source/Runtime/RHI/Public/RHIResources.h, строка 4133 · function

```
bool FRHIRenderTargetView::operator ==(const FRHIRenderTargetView & Other) const
```

AST · строки 4133–4141

```
4135 Возвращает Texture == Other.Texture && MipIndex == Other.MipIndex && ArraySliceIndex == Other.ArraySliceIndex && LoadAction == Other.LoadAction && StoreAction == Other.StoreAction
```

<a id="sym-1517250"></a>

## FRHIDepthRenderTargetView::GetStencilStoreAction

Source/Runtime/RHI/Public/RHIResources.h, строка 4159 · function

```
ERenderTargetStoreAction FRHIDepthRenderTargetView::GetStencilStoreAction() const
```

AST · строки 4159–4159

```
4159 Возвращает StencilStoreAction
```

<a id="sym-1517251"></a>

## FRHIDepthRenderTargetView::GetDepthStencilAccess

Source/Runtime/RHI/Public/RHIResources.h, строка 4161 · function

```
FExclusiveDepthStencil FRHIDepthRenderTargetView::GetDepthStencilAccess() const
```

AST · строки 4161–4161

```
4161 Возвращает DepthStencilAccess
```

<a id="sym-1517252"></a>

## FRHIDepthRenderTargetView::FRHIDepthRenderTargetView

Source/Runtime/RHI/Public/RHIResources.h, строка 4163 · function

```
FRHIDepthRenderTargetView::FRHIDepthRenderTargetView()
```

AST · строки 4163–4172

```
4163 Инициализирует — : Texture(nullptr), DepthLoadAction(ERenderTargetLoadAction::ENoAction), DepthStoreAction(ERenderTargetStoreAction::ENoAction), StencilLoadAction(ERenderTargetLoadAction::ENoAction), StencilStoreAction(ERenderTargetStoreAction::ENoAction), DepthStencilAccess(FExclusiveDepthStencil::DepthNop_StencilNop)
4171 Вызывает Validate()
```

<a id="sym-1517253"></a>

## FRHIDepthRenderTargetView::FRHIDepthRenderTargetView

Source/Runtime/RHI/Public/RHIResources.h, строка 4175 · function

```
FRHIDepthRenderTargetView::FRHIDepthRenderTargetView(FRHITexture * InTexture,ERenderTargetLoadAction InLoadAction,ERenderTargetStoreAction InStoreAction)
```

AST · строки 4175–4184

```
4175 Инициализирует — : Texture(InTexture), DepthLoadAction(InLoadAction), DepthStoreAction(InStoreAction), StencilLoadAction(InLoadAction), StencilStoreAction(InStoreAction), DepthStencilAccess(FExclusiveDepthStencil::DepthWrite_StencilWrite)
4183 Вызывает Validate()
```

<a id="sym-1517254"></a>

## FRHIDepthRenderTargetView::FRHIDepthRenderTargetView

Source/Runtime/RHI/Public/RHIResources.h, строка 4186 · function

```
FRHIDepthRenderTargetView::FRHIDepthRenderTargetView(FRHITexture * InTexture,ERenderTargetLoadAction InLoadAction,ERenderTargetStoreAction InStoreAction,FExclusiveDepthStencil InDepthStencilAccess)
```

AST · строки 4186–4195

```
4186 Инициализирует — : Texture(InTexture), DepthLoadAction(InLoadAction), DepthStoreAction(InStoreAction), StencilLoadAction(InLoadAction), StencilStoreAction(InStoreAction), DepthStencilAccess(InDepthStencilAccess)
4194 Вызывает Validate()
```

<a id="sym-1517255"></a>

## FRHIDepthRenderTargetView::FRHIDepthRenderTargetView

Source/Runtime/RHI/Public/RHIResources.h, строка 4197 · function

```
FRHIDepthRenderTargetView::FRHIDepthRenderTargetView(FRHITexture * InTexture,ERenderTargetLoadAction InDepthLoadAction,ERenderTargetStoreAction InDepthStoreAction,ERenderTargetLoadAction InStencilLoadAction,ERenderTargetStoreAction InStencilStoreAction)
```

AST · строки 4197–4206

```
4197 Инициализирует — : Texture(InTexture), DepthLoadAction(InDepthLoadAction), DepthStoreAction(InDepthStoreAction), StencilLoadAction(InStencilLoadAction), StencilStoreAction(InStencilStoreAction), DepthStencilAccess(FExclusiveDepthStencil::DepthWrite_StencilWrite)
4205 Вызывает Validate()
```

<a id="sym-1517256"></a>

## FRHIDepthRenderTargetView::FRHIDepthRenderTargetView

Source/Runtime/RHI/Public/RHIResources.h, строка 4208 · function

```
FRHIDepthRenderTargetView::FRHIDepthRenderTargetView(FRHITexture * InTexture,ERenderTargetLoadAction InDepthLoadAction,ERenderTargetStoreAction InDepthStoreAction,ERenderTargetLoadAction InStencilLoadAction,ERenderTargetStoreAction InStencilStoreAction,FExclusiveDepthStencil InDepthStencilAccess)
```

AST · строки 4208–4217

```
4208 Инициализирует — : Texture(InTexture), DepthLoadAction(InDepthLoadAction), DepthStoreAction(InDepthStoreAction), StencilLoadAction(InStencilLoadAction), StencilStoreAction(InStencilStoreAction), DepthStencilAccess(InDepthStencilAccess)
4216 Вызывает Validate()
```

<a id="sym-1517257"></a>

## FRHIDepthRenderTargetView::Validate

Source/Runtime/RHI/Public/RHIResources.h, строка 4219 · function

```
void FRHIDepthRenderTargetView::Validate() const
```

AST · строки 4219–4224

```
4220 Пустое тело функции.
```

<a id="sym-1517258"></a>

## FRHIDepthRenderTargetView::operator ==

Source/Runtime/RHI/Public/RHIResources.h, строка 4226 · function

```
bool FRHIDepthRenderTargetView::operator ==(const FRHIDepthRenderTargetView & Other) const
```

AST · строки 4226–4235

```
4228 Возвращает Texture == Other.Texture && DepthLoadAction == Other.DepthLoadAction && DepthStoreAction == Other.DepthStoreAction && StencilLoadAction == Other.StencilLoadAction && StencilStoreAction == Other.StencilStoreAction && DepthStencilAccess == Other.DepthStencilAccess
```

<a id="sym-1517259"></a>

## FRHISetRenderTargetsInfo::FRHISetRenderTargetsInfo

Source/Runtime/RHI/Public/RHIResources.h, строка 4262 · function

```
FRHISetRenderTargetsInfo::FRHISetRenderTargetsInfo()
```

AST · строки 4262–4269

```
4262 Инициализирует — : NumColorRenderTargets(0), bClearColor(false), bHasResolveAttachments(false), bClearDepth(false), ShadingRateTexture(nullptr), MultiViewCount(0)
4269 Пустое тело функции.
```

<a id="sym-1517260"></a>

## FRHISetRenderTargetsInfo::FRHISetRenderTargetsInfo

Source/Runtime/RHI/Public/RHIResources.h, строка 4271 · function

```
FRHISetRenderTargetsInfo::FRHISetRenderTargetsInfo(int32 InNumColorRenderTargets,const FRHIRenderTargetView * InColorRenderTargets,const FRHIDepthRenderTargetView & InDepthStencilRenderTarget)
```

AST · строки 4271–4285

```
4271 Инициализирует — : NumColorRenderTargets(InNumColorRenderTargets), bClearColor(InNumColorRenderTargets > 0 && InColorRenderTargets[0].LoadAction == ERenderTargetLoadAction::EClear), bHasResolveAttachments(false), DepthStencilRenderTarget(InDepthStencilRenderTarget), bClearDepth(InDepthStencilRenderTarget.Texture && InDepthStencilRenderTarget.DepthLoadAction == ERenderTargetLoadAction::EClear), ShadingRateTexture(nullptr), ShadingRateTextureCombiner(VRSRB_Passthrough)
4280 Вызывает check(InNumColorRenderTargets <= 0 || InColorRenderTargets)
4281 Цикл — for (int32 Index = 0; Index < InNumColorRenderTargets; ++Index)
4283   Записывает в ColorRenderTarget[Index] значение InColorRenderTargets[Index]
```

<a id="sym-1517261"></a>

## FRHISetRenderTargetsInfo::SetClearDepthStencil

Source/Runtime/RHI/Public/RHIResources.h, строка 4287 · function

```
void FRHISetRenderTargetsInfo::SetClearDepthStencil(bool bInClearDepth,bool bInClearStencil=false)
```

AST · строки 4287–4299

```
4289 Если (bInClearDepth)
4291   Записывает в DepthStencilRenderTarget.DepthLoadAction значение ERenderTargetLoadAction::EClear
4293 Если (bInClearStencil)
4295   Записывает в DepthStencilRenderTarget.StencilLoadAction значение ERenderTargetLoadAction::EClear
4297 Записывает в bClearDepth значение bInClearDepth
4298 Записывает в bClearStencil значение bInClearStencil
```

<a id="sym-1517262"></a>

## FRHISetRenderTargetsInfo::CalculateHash

Source/Runtime/RHI/Public/RHIResources.h, строка 4301 · function

```
uint32 FRHISetRenderTargetsInfo::CalculateHash() const
```

AST · строки 4301–4362

```
4304 Операция — struct FHashableStruct { // *2 for color and resolves // depth goes in the third-to-last slot // depth resolve goes in the second-to-last slot // shading rate goes in the last slot FRHITexture* Texture[MaxSimultaneousRenderTargets*2 + 3]; uint32 MipIndex[MaxSimultaneousRenderTargets]; uint32 ArraySliceIndex[MaxSimultaneousRenderTargets]; ERenderTargetLoadAction LoadAction[MaxSimultaneousRenderTargets]; ERenderTargetStoreAction StoreAction[MaxSimultaneousRenderTargets]; ERenderTargetLoadAction DepthLoadAction; ERenderTargetStoreAction DepthStoreAction; ERenderTargetLoadAction StencilLoadAction; ERenderTargetStoreAction StencilStoreAction; FExclusiveDepthStencil DepthStencilAccess; bool bClearDepth; bool bClearStencil; bool bClearColor; bool bHasResolveAttachments; uint8 MultiViewCount; void Set(const FRHISetRenderTargetsInfo& RTInfo) { FMemory::Memzero(*this); for (int32 Index = 0; Index < RTInfo.NumColorRenderTargets; ++Index) { Texture[Index] = RTInfo.ColorRenderTarget[Index].Texture; Texture[MaxSimultaneousRenderTargets+Index] = RTInfo.ColorResolveRenderTarget[Index].Texture; MipIndex[Index] = RTInfo.ColorRenderTarget[Index].MipIndex; ArraySliceIndex[Index] = RTInfo.ColorRenderTarget[Index].ArraySliceIndex; LoadAction[Index] = RTInfo.ColorRenderTarget[Index].LoadAction; StoreAction[Index] = RTInfo.ColorRenderTarget[Index].StoreAction; } Texture[MaxSimultaneousRenderTargets*2] = RTInfo.DepthStencilRenderTarget.Texture; Texture[MaxSimultaneousRenderTargets*2 + 1] = RTInfo.DepthStencilResolveRenderTarget.Texture; Texture[MaxSimultaneousRenderTargets*2 + 2] = RTInfo.ShadingRateTexture; DepthLoadAction = RTInfo.DepthStencilRenderTarget.DepthLoadAction; DepthStoreAction = RTInfo.DepthStencilRenderTarget.DepthStoreAction; StencilLoadAction = RTInfo.DepthStencilRenderTarget.StencilLoadAction; StencilStoreAction = RTInfo.DepthStencilRenderTarget.GetStencilStoreAction(); DepthStencilAccess = RTInfo.DepthStencilRenderTarget.GetDepthStencilAccess(); bClearDepth = RTInfo.bClearDepth; bClearStencil = RTInfo.bClearStencil; bClearColor = RTInfo.bClearColor; bHasResolveAttachments = RTInfo.bHasResolveAttachments; MultiViewCount = RTInfo.MultiViewCount; } }
4358 Объявляет — FHashableStruct RTHash;
4359 Вызывает FMemory::Memzero(RTHash)
4360 Вызывает RTHash.Set(*this)
4361 Возвращает FCrc::MemCrc32(&RTHash, sizeof(RTHash))
```

<a id="sym-1517263"></a>

## FRHISetRenderTargetsInfo::CalculateHash::FHashableStruct::Set

Source/Runtime/RHI/Public/RHIResources.h, строка 4328 · function

```
void FRHISetRenderTargetsInfo::CalculateHash::FHashableStruct::Set(const FRHISetRenderTargetsInfo & RTInfo)
```

AST · строки 4328–4355

```
4330 Вызывает FMemory::Memzero(*this)
4331 Цикл — for (int32 Index = 0; Index < RTInfo.NumColorRenderTargets; ++Index)
4333   Записывает в Texture[Index] значение RTInfo.ColorRenderTarget[Index].Texture
4334   Записывает в Texture[MaxSimultaneousRenderTargets+Index] значение RTInfo.ColorResolveRenderTarget[Index].Texture
4335   Записывает в MipIndex[Index] значение RTInfo.ColorRenderTarget[Index].MipIndex
4336   Записывает в ArraySliceIndex[Index] значение RTInfo.ColorRenderTarget[Index].ArraySliceIndex
4337   Записывает в LoadAction[Index] значение RTInfo.ColorRenderTarget[Index].LoadAction
4338   Записывает в StoreAction[Index] значение RTInfo.ColorRenderTarget[Index].StoreAction
4341 Записывает в Texture[MaxSimultaneousRenderTargets*2] значение RTInfo.DepthStencilRenderTarget.Texture
4342 Записывает в Texture[MaxSimultaneousRenderTargets*2 + 1] значение RTInfo.DepthStencilResolveRenderTarget.Texture
4343 Записывает в Texture[MaxSimultaneousRenderTargets*2 + 2] значение RTInfo.ShadingRateTexture
4344 Записывает в DepthLoadAction значение RTInfo.DepthStencilRenderTarget.DepthLoadAction
4345 Записывает в DepthStoreAction значение RTInfo.DepthStencilRenderTarget.DepthStoreAction
4346 Записывает в StencilLoadAction значение RTInfo.DepthStencilRenderTarget.StencilLoadAction
4347 Записывает в StencilStoreAction значение RTInfo.DepthStencilRenderTarget.GetStencilStoreAction()
4348 Записывает в DepthStencilAccess значение RTInfo.DepthStencilRenderTarget.GetDepthStencilAccess()
4350 Записывает в bClearDepth значение RTInfo.bClearDepth
4351 Записывает в bClearStencil значение RTInfo.bClearStencil
4352 Записывает в bClearColor значение RTInfo.bClearColor
4353 Записывает в bHasResolveAttachments значение RTInfo.bHasResolveAttachments
4354 Записывает в MultiViewCount значение RTInfo.MultiViewCount
```

<a id="sym-1517264"></a>

## FRHICustomPresent::FRHICustomPresent

Source/Runtime/RHI/Public/RHIResources.h, строка 4368 · function

```
FRHICustomPresent::FRHICustomPresent()
```

AST · строки 4368–4368

```
4368 Инициализирует — : FRHIResource(RRT_CustomPresent)
4368 Пустое тело функции.
```

<a id="sym-1517265"></a>

## FRHICustomPresent::~FRHICustomPresent

Source/Runtime/RHI/Public/RHIResources.h, строка 4370 · prototype

```
FRHICustomPresent::~FRHICustomPresent()
```

Явное объявление · строки 4370–4370

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1517266"></a>

## FRHICustomPresent::OnBackBufferResize

Source/Runtime/RHI/Public/RHIResources.h, строка 4373 · prototype

```
void FRHICustomPresent::OnBackBufferResize()
```

Явное объявление · строки 4373–4373

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1517267"></a>

## FRHICustomPresent::NeedsNativePresent

Source/Runtime/RHI/Public/RHIResources.h, строка 4378 · prototype

```
bool FRHICustomPresent::NeedsNativePresent()
```

Явное объявление · строки 4378–4378

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1517268"></a>

## FRHICustomPresent::NeedsAdvanceBackbuffer

Source/Runtime/RHI/Public/RHIResources.h, строка 4382 · function

```
bool FRHICustomPresent::NeedsAdvanceBackbuffer()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 4382–4382

```
4382 Возвращает false
```

<a id="sym-1517269"></a>

## FRHICustomPresent::BeginDrawing

Source/Runtime/RHI/Public/RHIResources.h, строка 4386 · function

```
void FRHICustomPresent::BeginDrawing()
```

Границы Ctags · строки 4386–4386

```
4386 Пустое тело функции.
```

<a id="sym-1517270"></a>

## FRHICustomPresent::Present

Source/Runtime/RHI/Public/RHIResources.h, строка 4394 · function

```
bool FRHICustomPresent::Present(FRHIViewport * Viewport,IRHICommandContext & RHICmdContext,int32 & InOutSyncInterval)
```

AST · строки 4394–4394

```
4394 Вызывает check(false)
4394 Возвращает true
```

<a id="sym-1517271"></a>

## FRHICustomPresent::PresentOnSubmissionThread

Source/Runtime/RHI/Public/RHIResources.h, строка 4401 · function

```
bool FRHICustomPresent::PresentOnSubmissionThread(int32 & InOutSyncInterval)
```

AST · строки 4401–4401

```
4401 Вызывает check(false)
4401 Возвращает true
```

<a id="sym-1517272"></a>

## FRHICustomPresent::PostPresent

Source/Runtime/RHI/Public/RHIResources.h, строка 4404 · function

```
void FRHICustomPresent::PostPresent()
```

Границы Ctags · строки 4404–4404

```
4404 Пустое тело функции.
```

<a id="sym-1517273"></a>

## FRHICustomPresent::OnAcquireThreadOwnership

Source/Runtime/RHI/Public/RHIResources.h, строка 4407 · function

```
void FRHICustomPresent::OnAcquireThreadOwnership()
```

AST · строки 4407–4407

```
4407 Пустое тело функции.
```

<a id="sym-1517274"></a>

## FRHICustomPresent::OnReleaseThreadOwnership

Source/Runtime/RHI/Public/RHIResources.h, строка 4409 · function

```
void FRHICustomPresent::OnReleaseThreadOwnership()
```

AST · строки 4409–4409

```
4409 Пустое тело функции.
```

<a id="sym-1517275"></a>

## GetShaderFrequencyString

Source/Runtime/RHI/Public/RHIResources.h, строка 4435 · function

```
const TCHAR * GetShaderFrequencyString(bool bIncludePrefix=true)
```

AST · строки 4435–4438

```
4437 Возвращает GetShaderFrequencyString(static_cast<EShaderFrequency>(TRHIShaderToEnum<TRHIShaderType>::ShaderFrequency), bIncludePrefix)
```

<a id="sym-1517276"></a>

## FBoundShaderStateInput::FBoundShaderStateInput

Source/Runtime/RHI/Public/RHIResources.h, строка 4442 · function

```
FBoundShaderStateInput::FBoundShaderStateInput()
```

AST · строки 4442–4442

```
4442 Пустое тело функции.
```

<a id="sym-1517277"></a>

## FBoundShaderStateInput::FBoundShaderStateInput

Source/Runtime/RHI/Public/RHIResources.h, строка 4444 · function

```
FBoundShaderStateInput::FBoundShaderStateInput(FRHIVertexDeclaration * InVertexDeclarationRHI,FRHIVertexShader * InVertexShaderRHI,FRHIPixelShader * InPixelShaderRHI,FRHIGeometryShader * InGeometryShaderRHI)
```

AST · строки 4444–4460

```
4453 Инициализирует — : VertexDeclarationRHI(InVertexDeclarationRHI) , VertexShaderRHI(InVertexShaderRHI) , PixelShaderRHI(InPixelShaderRHI) #if PLATFORM_SUPPORTS_GEOMETRY_SHADERS , GeometryShaderRHI(InGeometryShaderRHI)
4459 Пустое тело функции.
```

<a id="sym-1517278"></a>

## FBoundShaderStateInput::FBoundShaderStateInput

Source/Runtime/RHI/Public/RHIResources.h, строка 4463 · function

```
FBoundShaderStateInput::FBoundShaderStateInput(FRHIMeshShader * InMeshShaderRHI,FRHIAmplificationShader * InAmplificationShader,FRHIPixelShader * InPixelShaderRHI)
```

AST · строки 4463–4471

```
4467 Инициализирует — : PixelShaderRHI(InPixelShaderRHI) , MeshShaderRHI(InMeshShaderRHI) , AmplificationShaderRHI(InAmplificationShader)
4470 Пустое тело функции.
```

<a id="sym-1517279"></a>

## FBoundShaderStateInput::AddRefResources

Source/Runtime/RHI/Public/RHIResources.h, строка 4474 · function

```
void FBoundShaderStateInput::AddRefResources()
```

AST · строки 4474–4513

```
4476 Если (GetMeshShader())
4478   Вызывает check(VertexDeclarationRHI == nullptr)
4479   Вызывает check(VertexShaderRHI == nullptr)
4480   Вызывает check(GetWorkGraphShader() == nullptr)
4481   Вызывает GetMeshShader()->AddRef()
4483   Если (GetAmplificationShader())
4485     Вызывает GetAmplificationShader()->AddRef()
4488 Иначе
4488   Если (GetWorkGraphShader())
4490     Вызывает check(VertexDeclarationRHI == nullptr)
4491     Вызывает check(VertexShaderRHI == nullptr)
4492     Вызывает check(GetMeshShader() == nullptr)
4493     Вызывает GetWorkGraphShader()->AddRef()
4495   Иначе
4497     Вызывает check(VertexDeclarationRHI)
4498     Вызывает VertexDeclarationRHI->AddRef()
4500     Вызывает check(VertexShaderRHI)
4501     Вызывает VertexShaderRHI->AddRef()
4504 Если (PixelShaderRHI)
4506   Вызывает PixelShaderRHI->AddRef()
4509 Если (GetGeometryShader())
4511   Вызывает GetGeometryShader()->AddRef()
```

<a id="sym-1517280"></a>

## FBoundShaderStateInput::ReleaseResources

Source/Runtime/RHI/Public/RHIResources.h, строка 4515 · function

```
void FBoundShaderStateInput::ReleaseResources()
```

AST · строки 4515–4554

```
4517 Если (GetMeshShader())
4519   Вызывает check(VertexDeclarationRHI == nullptr)
4520   Вызывает check(VertexShaderRHI == nullptr)
4521   Вызывает check(GetWorkGraphShader() == nullptr)
4522   Вызывает GetMeshShader()->Release()
4524   Если (GetAmplificationShader())
4526     Вызывает GetAmplificationShader()->Release()
4529 Иначе
4529   Если (GetWorkGraphShader())
4531     Вызывает check(VertexDeclarationRHI == nullptr)
4532     Вызывает check(VertexShaderRHI == nullptr)
4533     Вызывает check(GetMeshShader() == nullptr)
4534     Вызывает GetWorkGraphShader()->Release()
4536   Иначе
4538     Вызывает check(VertexDeclarationRHI)
4539     Вызывает VertexDeclarationRHI->Release()
4541     Вызывает check(VertexShaderRHI)
4542     Вызывает VertexShaderRHI->Release()
4545 Если (PixelShaderRHI)
4547   Вызывает PixelShaderRHI->Release()
4550 Если (GetGeometryShader())
4552   Вызывает GetGeometryShader()->Release()
```

<a id="sym-1517281"></a>

## FBoundShaderStateInput::GetVertexShader

Source/Runtime/RHI/Public/RHIResources.h, строка 4556 · function

```
FRHIVertexShader * FBoundShaderStateInput::GetVertexShader() const
```

AST · строки 4556–4556

```
4556 Возвращает VertexShaderRHI
```

<a id="sym-1517282"></a>

## FBoundShaderStateInput::GetPixelShader

Source/Runtime/RHI/Public/RHIResources.h, строка 4557 · function

```
FRHIPixelShader * FBoundShaderStateInput::GetPixelShader() const
```

AST · строки 4557–4557

```
4557 Возвращает PixelShaderRHI
```

<a id="sym-1517283"></a>

## FBoundShaderStateInput::GetMeshShader

Source/Runtime/RHI/Public/RHIResources.h, строка 4560 · function

```
FRHIMeshShader * FBoundShaderStateInput::GetMeshShader() const
```

AST · строки 4560–4560

```
4560 Возвращает MeshShaderRHI
```

<a id="sym-1517284"></a>

## FBoundShaderStateInput::SetMeshShader

Source/Runtime/RHI/Public/RHIResources.h, строка 4561 · function

```
void FBoundShaderStateInput::SetMeshShader(FRHIMeshShader * InMeshShader)
```

Выполняет присваивание MeshShaderRHI из InMeshShader. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 4561–4561

```
4561 Записывает в MeshShaderRHI значение InMeshShader
```

<a id="sym-1517285"></a>

## FBoundShaderStateInput::GetAmplificationShader

Source/Runtime/RHI/Public/RHIResources.h, строка 4562 · function

```
FRHIAmplificationShader * FBoundShaderStateInput::GetAmplificationShader() const
```

AST · строки 4562–4562

```
4562 Возвращает AmplificationShaderRHI
```

<a id="sym-1517286"></a>

## FBoundShaderStateInput::SetAmplificationShader

Source/Runtime/RHI/Public/RHIResources.h, строка 4563 · function

```
void FBoundShaderStateInput::SetAmplificationShader(FRHIAmplificationShader * InAmplificationShader)
```

Выполняет присваивание AmplificationShaderRHI из InAmplificationShader. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 4563–4563

```
4563 Записывает в AmplificationShaderRHI значение InAmplificationShader
```

<a id="sym-1517287"></a>

## FBoundShaderStateInput::GetMeshShader

Source/Runtime/RHI/Public/RHIResources.h, строка 4567 · function

```
FRHIMeshShader * FBoundShaderStateInput::GetMeshShader() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 4567–4567

```
4567 Возвращает nullptr
```

<a id="sym-1517288"></a>

## FBoundShaderStateInput::SetMeshShader

Source/Runtime/RHI/Public/RHIResources.h, строка 4568 · function

```
void FBoundShaderStateInput::SetMeshShader(FRHIMeshShader *)
```

AST · строки 4568–4568

```
4568 Пустое тело функции.
```

<a id="sym-1517289"></a>

## FBoundShaderStateInput::GetAmplificationShader

Source/Runtime/RHI/Public/RHIResources.h, строка 4569 · function

```
FRHIAmplificationShader * FBoundShaderStateInput::GetAmplificationShader() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 4569–4569

```
4569 Возвращает nullptr
```

<a id="sym-1517290"></a>

## FBoundShaderStateInput::SetAmplificationShader

Source/Runtime/RHI/Public/RHIResources.h, строка 4570 · function

```
void FBoundShaderStateInput::SetAmplificationShader(FRHIAmplificationShader *)
```

AST · строки 4570–4570

```
4570 Пустое тело функции.
```

<a id="sym-1517291"></a>

## FBoundShaderStateInput::GetGeometryShader

Source/Runtime/RHI/Public/RHIResources.h, строка 4574 · function

```
FRHIGeometryShader * FBoundShaderStateInput::GetGeometryShader() const
```

AST · строки 4574–4574

```
4574 Возвращает GeometryShaderRHI
```

<a id="sym-1517292"></a>

## FBoundShaderStateInput::SetGeometryShader

Source/Runtime/RHI/Public/RHIResources.h, строка 4575 · function

```
void FBoundShaderStateInput::SetGeometryShader(FRHIGeometryShader * InGeometryShader)
```

Выполняет присваивание GeometryShaderRHI из InGeometryShader. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 4575–4575

```
4575 Записывает в GeometryShaderRHI значение InGeometryShader
```

<a id="sym-1517293"></a>

## FBoundShaderStateInput::GetGeometryShader

Source/Runtime/RHI/Public/RHIResources.h, строка 4578 · function

```
FRHIGeometryShader * FBoundShaderStateInput::GetGeometryShader() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 4578–4578

```
4578 Возвращает nullptr
```

<a id="sym-1517294"></a>

## FBoundShaderStateInput::SetGeometryShader

Source/Runtime/RHI/Public/RHIResources.h, строка 4579 · function

```
void FBoundShaderStateInput::SetGeometryShader(FRHIGeometryShader *)
```

AST · строки 4579–4579

```
4579 Пустое тело функции.
```

<a id="sym-1517295"></a>

## FBoundShaderStateInput::GetWorkGraphShader

Source/Runtime/RHI/Public/RHIResources.h, строка 4583 · function

```
FRHIWorkGraphShader * FBoundShaderStateInput::GetWorkGraphShader() const
```

AST · строки 4583–4583

```
4583 Возвращает WorkGraphMeshShaderRHI
```

<a id="sym-1517296"></a>

## FBoundShaderStateInput::SetWorkGraphShader

Source/Runtime/RHI/Public/RHIResources.h, строка 4584 · function

```
void FBoundShaderStateInput::SetWorkGraphShader(FRHIWorkGraphShader * InWorkGraphMeshShader)
```

Выполняет присваивание WorkGraphMeshShaderRHI из InWorkGraphMeshShader. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 4584–4584

```
4584 Записывает в WorkGraphMeshShaderRHI значение InWorkGraphMeshShader
```

<a id="sym-1517297"></a>

## FBoundShaderStateInput::GetWorkGraphShader

Source/Runtime/RHI/Public/RHIResources.h, строка 4586 · function

```
FRHIWorkGraphShader * FBoundShaderStateInput::GetWorkGraphShader() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 4586–4586

```
4586 Возвращает nullptr
```

<a id="sym-1517298"></a>

## FBoundShaderStateInput::SetWorkGraphShader

Source/Runtime/RHI/Public/RHIResources.h, строка 4587 · function

```
void FBoundShaderStateInput::SetWorkGraphShader(FRHIWorkGraphShader * InWorkGraphMeshShader)
```

AST · строки 4587–4587

```
4587 Пустое тело функции.
```

<a id="sym-1517299"></a>

## FGraphicsPipelineRenderTargetsInfo::FGraphicsPipelineRenderTargetsInfo

Source/Runtime/RHI/Public/RHIResources.h, строка 4632 · function

```
FGraphicsPipelineRenderTargetsInfo::FGraphicsPipelineRenderTargetsInfo()
```

AST · строки 4632–4637

```
4633 Инициализирует — : RenderTargetFormats(InPlace, UE_PIXELFORMAT_TO_UINT8(PF_Unknown)) , RenderTargetFlags(InPlace, TexCreate_None) , DepthStencilAccess(FExclusiveDepthStencil::DepthNop_StencilNop)
4636 Пустое тело функции.
```

<a id="sym-1517300"></a>

## FGraphicsPipelineStateInitializer::FGraphicsPipelineStateInitializer

Source/Runtime/RHI/Public/RHIResources.h, строка 4662 · function

```
FGraphicsPipelineStateInitializer::FGraphicsPipelineStateInitializer()
```

AST · строки 4662–4691

```
4663 Инициализирует — : BlendState(nullptr) , RasterizerState(nullptr) , DepthStencilState(nullptr) , RenderTargetsEnabled(0) , RenderTargetFormats(InPlace, UE_PIXELFORMAT_TO_UINT8(PF_Unknown)) , RenderTargetFlags(InPlace, TexCreate_None) , DepthStencilTargetFormat(PF_Unknown) , DepthStencilTargetFlag(TexCreate_None) , DepthTargetLoadAction(ERenderTargetLoadAction::ENoAction) , DepthTargetStoreAction(ERenderTargetStoreAction::ENoAction) , StencilTargetLoadAction(ERenderTargetLoadAction::ENoAction) , StencilTargetStoreAction(ERenderTargetStoreAction::ENoAction) , NumSamples(0) , SubpassHint(ESubpassHint::None) , SubpassIndex(0) , ConservativeRasterization(EConservativeRasterization::Disabled) , bDepthBounds(false) , MultiViewCount(0) , bHasFragmentDensityAttachment(false) , bAllowVariableRateShading(true) , ShadingRate(EVRSShadingRate::VRSSR_1x1) , Flags(0) , StatePrecachePSOHash(0)
4687 Ветка препроцессора — #if PLATFORM_WINDOWS
4688   Операция — static_assert(sizeof(TRenderTargetFormats::ElementType) == sizeof(uint8/*EPixelFormat*/), "Change TRenderTargetFormats's uint8 to EPixelFormat's size!");
4690 Операция — static_assert(PF_MAX < MAX_uint8, "TRenderTargetFormats assumes EPixelFormat can fit in a uint8!");
```

<a id="sym-1517301"></a>

## FGraphicsPipelineStateInitializer::FGraphicsPipelineStateInitializer

Source/Runtime/RHI/Public/RHIResources.h, строка 4693 · function

```
FGraphicsPipelineStateInitializer::FGraphicsPipelineStateInitializer(FBoundShaderStateInput InBoundShaderState,FRHIBlendState * InBlendState,FRHIRasterizerState * InRasterizerState,FRHIDepthStencilState * InDepthStencilState,EPrimitiveType InPrimitiveType,uint32 InRenderTargetsEnabled,const TRenderTargetFormats & InRenderTargetFormats,const TRenderTargetFlags & InRenderTargetFlags,EPixelFormat InDepthStencilTargetFormat,ETextureCreateFlags InDepthStencilTargetFlag,ERenderTargetLoadAction InDepthTargetLoadAction,ERenderTargetStoreAction InDepthTargetStoreAction,ERenderTargetLoadAction InStencilTargetLoadAction,ERenderTargetStoreAction InStencilTargetStoreAction,FExclusiveDepthStencil InDepthStencilAccess,uint16 InNumSamples,ESubpassHint InSubpassHint,uint8 InSubpassIndex,EConservativeRasterization InConservativeRasterization,uint16 InFlags,bool bInDepthBounds,uint8 InMultiViewCount,bool bInHasFragmentDensityAttachment,bool bInAllowVariableRateShading,EVRSShadingRate InShadingRate)
```

AST · строки 4693–4746

```
4719 Инициализирует — : BoundShaderState(InBoundShaderState) , BlendState(InBlendState) , RasterizerState(InRasterizerState) , DepthStencilState(InDepthStencilState) , PrimitiveType(InPrimitiveType) , RenderTargetsEnabled(InRenderTargetsEnabled) , RenderTargetFormats(InRenderTargetFormats) , RenderTargetFlags(InRenderTargetFlags) , DepthStencilTargetFormat(InDepthStencilTargetFormat) , DepthStencilTargetFlag(InDepthStencilTargetFlag) , DepthTargetLoadAction(InDepthTargetLoadAction) , DepthTargetStoreAction(InDepthTargetStoreAction) , StencilTargetLoadAction(InStencilTargetLoadAction) , StencilTargetStoreAction(InStencilTargetStoreAction) , DepthStencilAccess(InDepthStencilAccess) , NumSamples(InNumSamples) , SubpassHint(InSubpassHint) , SubpassIndex(InSubpassIndex) , ConservativeRasterization(EConservativeRasterization::Disabled) , bDepthBounds(bInDepthBounds) , MultiViewCount(InMultiViewCount) , bHasFragmentDensityAttachment(bInHasFragmentDensityAttachment) , bAllowVariableRateShading(bInAllowVariableRateShading) , ShadingRate(InShadingRate) , Flags(InFlags) , StatePrecachePSOHash(0)
4745 Пустое тело функции.
```

<a id="sym-1517302"></a>

## FGraphicsPipelineStateInitializer::operator ==

Source/Runtime/RHI/Public/RHIResources.h, строка 4748 · function

```
bool FGraphicsPipelineStateInitializer::operator ==(const FGraphicsPipelineStateInitializer & rhs) const
```

AST · строки 4748–4785

```
4750 Если (BoundShaderState.VertexDeclarationRHI != rhs.BoundShaderState.VertexDeclarationRHI || BoundShaderState.VertexShaderRHI != rhs.BoundShaderState.VertexShaderRHI || BoundShaderState.PixelShaderRHI != rhs.BoundShaderState.PixelShaderRHI || BoundShaderState.GetMeshShader() != rhs.BoundShaderState.GetMeshShader() || BoundShaderState.GetAmplificationShader() != rhs.BoundShaderState.GetAmplificationShader() || BoundShaderState.GetWorkGraphShader() != rhs.BoundShaderState.GetWorkGraphShader() || BoundShaderState.GetGeometryShader() != rhs.BoundShaderState.GetGeometryShader() || BlendState != rhs.BlendState || RasterizerState != rhs.RasterizerState || DepthStencilState != rhs.DepthStencilState || PrimitiveType != rhs.PrimitiveType || bDepthBounds != rhs.bDepthBounds || MultiViewCount != rhs.MultiViewCount || ShadingRate != rhs.ShadingRate || bAllowVariableRateShading != rhs.bAllowVariableRateShading || bHasFragmentDensityAttachment != rhs.bHasFragmentDensityAttachment || RenderTargetsEnabled != rhs.RenderTargetsEnabled || RenderTargetFormats != rhs.RenderTargetFormats || !RelevantRenderTargetFlagsEqual(RenderTargetFlags, rhs.RenderTargetFlags) || DepthStencilTargetFormat != rhs.DepthStencilTargetFormat || !RelevantDepthStencilFlagsEqual(DepthStencilTargetFlag, rhs.DepthStencilTargetFlag) || DepthTargetLoadAction != rhs.DepthTargetLoadAction || DepthTargetStoreAction != rhs.DepthTargetStoreAction || StencilTargetLoadAction != rhs.StencilTargetLoadAction || StencilTargetStoreAction != rhs.StencilTargetStoreAction || DepthStencilAccess != rhs.DepthStencilAccess || NumSamples != rhs.NumSamples || SubpassHint != rhs.SubpassHint || SubpassIndex != rhs.SubpassIndex || ConservativeRasterization != rhs.ConservativeRasterization)
4781   Возвращает false
4784 Возвращает true
```

<a id="sym-1517303"></a>

## FGraphicsPipelineStateInitializer::RelevantRenderTargetFlagsEqual

Source/Runtime/RHI/Public/RHIResources.h, строка 4795 · function

```
bool FGraphicsPipelineStateInitializer::RelevantRenderTargetFlagsEqual(const TRenderTargetFlags & A,const TRenderTargetFlags & B)
```

AST · строки 4795–4807

```
4797 Цикл — for (int32 Index = 0; Index < A.Num(); ++Index)
4799   Объявляет — ETextureCreateFlags FlagsA = A[Index] & RelevantRenderTargetFlagMask;
4800   Объявляет — ETextureCreateFlags FlagsB = B[Index] & RelevantRenderTargetFlagMask;
4801   Если (FlagsA != FlagsB)
4803     Возвращает false
4806 Возвращает true
```

<a id="sym-1517304"></a>

## FGraphicsPipelineStateInitializer::RelevantDepthStencilFlagsEqual

Source/Runtime/RHI/Public/RHIResources.h, строка 4809 · function

```
bool FGraphicsPipelineStateInitializer::RelevantDepthStencilFlagsEqual(const ETextureCreateFlags A,const ETextureCreateFlags B)
```

AST · строки 4809–4814

```
4811 Объявляет — ETextureCreateFlags FlagsA = (A & RelevantDepthStencilFlagMask);
4812 Объявляет — ETextureCreateFlags FlagsB = (B & RelevantDepthStencilFlagMask);
4813 Возвращает (FlagsA == FlagsB)
```

<a id="sym-1517305"></a>

## FGraphicsPipelineStateInitializer::ComputeNumValidRenderTargets

Source/Runtime/RHI/Public/RHIResources.h, строка 4816 · function

```
uint32 FGraphicsPipelineStateInitializer::ComputeNumValidRenderTargets() const
```

AST · строки 4816–4833

```
4819 Если (RenderTargetsEnabled > 0)
4821   Объявляет — int32 LastValidTarget = -1;
4822   Цикл — for (int32 i = (int32)RenderTargetsEnabled - 1; i >= 0; i--)
4824     Если (RenderTargetFormats[i] != PF_Unknown)
4826       Записывает в LastValidTarget значение i
4827       Выходит из ближайшего цикла или switch — break;
4830   Возвращает uint32(LastValidTarget + 1)
4832 Возвращает RenderTargetsEnabled
```

<a id="sym-1517306"></a>

## FGraphicsPipelineStateInitializer::SetPSOPrecacheCompileType

Source/Runtime/RHI/Public/RHIResources.h, строка 4887 · function

```
void FGraphicsPipelineStateInitializer::SetPSOPrecacheCompileType(EPSOPrecacheCompileType PrecacheCompileTypeIN)
```

AST · строки 4887–4891

```
4889 Вызывает check(PrecacheCompileTypeIN <= EPSOPrecacheCompileType::MaxPri && PrecacheCompileTypeIN >= EPSOPrecacheCompileType::MinPri)
4890 Записывает в PrecacheCompileType значение (uint16)PrecacheCompileTypeIN
```

<a id="sym-1517307"></a>

## FGraphicsPipelineStateInitializer::GetPSOPrecacheCompileType

Source/Runtime/RHI/Public/RHIResources.h, строка 4892 · function

```
EPSOPrecacheCompileType FGraphicsPipelineStateInitializer::GetPSOPrecacheCompileType() const
```

AST · строки 4892–4892

```
4892 Возвращает (EPSOPrecacheCompileType)PrecacheCompileType
```

<a id="sym-1517308"></a>

## FComputePipelineStateInitializer::FComputePipelineStateInitializer

Source/Runtime/RHI/Public/RHIResources.h, строка 4903 · function

```
FComputePipelineStateInitializer::FComputePipelineStateInitializer()
```

AST · строки 4903–4907

```
4904 Инициализирует — : ComputeShader(nullptr) , Flags(0)
4906 Пустое тело функции.
```

<a id="sym-1517309"></a>

## FComputePipelineStateInitializer::FComputePipelineStateInitializer

Source/Runtime/RHI/Public/RHIResources.h, строка 4909 · function

```
FComputePipelineStateInitializer::FComputePipelineStateInitializer(FRHIComputeShader * InComputeShader)
```

AST · строки 4909–4914

```
4910 Инициализирует — : ComputeShader(InComputeShader) , Flags(0)
4913 Вызывает checkf(!InComputeShader || !InComputeShader->HasSpecializationConstants(), TEXT("Shader requires specialization constants to be passed in using FComputePipelineStateInitializer."))
```

<a id="sym-1517310"></a>

## FComputePipelineStateInitializer::FComputePipelineStateInitializer

Source/Runtime/RHI/Public/RHIResources.h, строка 4916 · function

```
FComputePipelineStateInitializer::FComputePipelineStateInitializer(FRHIComputeShader * InComputeShader,const FSpecializationContainerType & InSpecializationConstants)
```

AST · строки 4916–4923

```
4919 Инициализирует — : ComputeShader(InComputeShader) , SpecializationConstants(InSpecializationConstants) , Flags(0)
4922 Пустое тело функции.
```

<a id="sym-1517311"></a>

## FComputePipelineStateInitializer::FComputePipelineStateInitializer

Source/Runtime/RHI/Public/RHIResources.h, строка 4925 · function

```
FComputePipelineStateInitializer::FComputePipelineStateInitializer(FRHIComputeShader * InComputeShader,const FSpecializationContainerType & InSpecializationConstants,uint8 InFlags)
```

AST · строки 4925–4933

```
4929 Инициализирует — : ComputeShader(InComputeShader) , SpecializationConstants(InSpecializationConstants) , Flags(InFlags)
4932 Пустое тело функции.
```

<a id="sym-1517312"></a>

## FComputePipelineStateInitializer::operator ==

Source/Runtime/RHI/Public/RHIResources.h, строка 4935 · function

```
bool FComputePipelineStateInitializer::operator ==(const FComputePipelineStateInitializer & Other) const
```

AST · строки 4935–4939

```
4937 Возвращает (ComputeShader == Other.ComputeShader) && (SpecializationConstants == Other.SpecializationConstants)
```

<a id="sym-1517313"></a>

## ComputeShaderTableHash

Source/Runtime/RHI/Public/RHIResources.h, строка 4962 · function

```
uint64 ComputeShaderTableHash(const TArrayView<TShaderType * > & ShaderTable,uint64 InitialHash=5699878132332235837ull)
```

AST · строки 4962–4978

```
4964 Объявляет — uint64 CombinedHash = InitialHash;
4965 Перебор — for (FRHIShader* ShaderRHI : ShaderTable)
4967   Объявляет — uint64 ShaderHash = 0;
4968   Если (ShaderRHI)
4970     Записывает в ShaderHash значение ShaderRHI->GetHash().Hash
4974   Обновляет CombinedHash операцией ^= с ShaderHash + 0x9e3779b9 + (CombinedHash << 6) + (CombinedHash >> 2)
4977 Возвращает CombinedHash
```

<a id="sym-1517314"></a>

## FWorkGraphPipelineStateSignature::FWorkGraphPipelineStateSignature

Source/Runtime/RHI/Public/RHIResources.h, строка 4983 · prototype

```
FWorkGraphPipelineStateSignature::FWorkGraphPipelineStateSignature()
```

Явное объявление · строки 4983–4983

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1517315"></a>

## FWorkGraphPipelineStateSignature::operator ==

Source/Runtime/RHI/Public/RHIResources.h, строка 4985 · function

```
bool FWorkGraphPipelineStateSignature::operator ==(const FWorkGraphPipelineStateSignature & Rhs) const
```

AST · строки 4985–4991

```
4987 Возвращает NameHash == Rhs.NameHash && NameTableHash == Rhs.NameTableHash && ShaderTableHash == Rhs.ShaderTableHash && GraphicsPSOTableHash == Rhs.GraphicsPSOTableHash
```

<a id="sym-1517316"></a>

## GetTypeHash

Source/Runtime/RHI/Public/RHIResources.h, строка 4993 · function

```
uint32 GetTypeHash(const FWorkGraphPipelineStateSignature & Initializer)
```

AST · строки 4993–4999

```
4995 Возвращает GetTypeHash(Initializer.NameHash) ^ GetTypeHash(Initializer.NameTableHash) ^ GetTypeHash(Initializer.ShaderTableHash) ^ GetTypeHash(Initializer.GraphicsPSOTableHash)
```

<a id="sym-1517317"></a>

## FWorkGraphPipelineStateSignature::GetNameHash

Source/Runtime/RHI/Public/RHIResources.h, строка 5001 · function

```
uint64 FWorkGraphPipelineStateSignature::GetNameHash() const
```

AST · строки 5001–5001

```
5001 Возвращает NameHash
```

<a id="sym-1517318"></a>

## FWorkGraphPipelineStateSignature::GetNameTableHash

Source/Runtime/RHI/Public/RHIResources.h, строка 5002 · function

```
uint64 FWorkGraphPipelineStateSignature::GetNameTableHash() const
```

AST · строки 5002–5002

```
5002 Возвращает NameTableHash
```

<a id="sym-1517319"></a>

## FWorkGraphPipelineStateSignature::GetShaderTableHash

Source/Runtime/RHI/Public/RHIResources.h, строка 5003 · function

```
uint64 FWorkGraphPipelineStateSignature::GetShaderTableHash() const
```

AST · строки 5003–5003

```
5003 Возвращает ShaderTableHash
```

<a id="sym-1517320"></a>

## FWorkGraphPipelineStateSignature::GetGraphicsPSOTableHash

Source/Runtime/RHI/Public/RHIResources.h, строка 5004 · function

```
uint64 FWorkGraphPipelineStateSignature::GetGraphicsPSOTableHash() const
```

AST · строки 5004–5004

```
5004 Возвращает GraphicsPSOTableHash
```

<a id="sym-1517321"></a>

## FWorkGraphPipelineStateInitializer::FWorkGraphPipelineStateInitializer

Source/Runtime/RHI/Public/RHIResources.h, строка 5016 · prototype

```
FWorkGraphPipelineStateInitializer::FWorkGraphPipelineStateInitializer()
```

Явное объявление · строки 5016–5016

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1517322"></a>

## FWorkGraphPipelineStateInitializer::SetProgramName

Source/Runtime/RHI/Public/RHIResources.h, строка 5018 · function

```
void FWorkGraphPipelineStateInitializer::SetProgramName(TCHAR const * InProgramName)
```

AST · строки 5018–5022

```
5020 Записывает в ProgramName значение InProgramName
5021 Записывает в NameHash значение GetTypeHash(ProgramName)
```

<a id="sym-1517323"></a>

## FWorkGraphPipelineStateInitializer::FNameMap::FNameMap

Source/Runtime/RHI/Public/RHIResources.h, строка 5031 · function

```
FWorkGraphPipelineStateInitializer::FNameMap::FNameMap(FString const & InExportName,FString const & InNodeName)
```

AST · строки 5031–5035

```
5032 Инициализирует — : ExportName(InExportName) , NodeName(InNodeName) , ExportNameHash(GetTypeHash(InExportName))
5035 Пустое тело функции.
```

<a id="sym-1517324"></a>

## FWorkGraphPipelineStateInitializer::GetTypeHash

Source/Runtime/RHI/Public/RHIResources.h, строка 5037 · function

```
uint32 FWorkGraphPipelineStateInitializer::GetTypeHash(FNameMap const & NameMap)
```

AST · строки 5037–5040

```
5039 Возвращает HashCombineFast(GetTypeHash(NameMap.ExportName), GetTypeHash(NameMap.NodeName))
```

<a id="sym-1517325"></a>

## FWorkGraphPipelineStateInitializer::SetNameTable

Source/Runtime/RHI/Public/RHIResources.h, строка 5043 · function

```
void FWorkGraphPipelineStateInitializer::SetNameTable(const TArrayView<FNameMap> InNameMaps,uint64 Hash=0)
```

AST · строки 5043–5047

```
5045 Записывает в NameMaps значение InNameMaps
5046 Записывает в NameTableHash значение Hash ? Hash : GetArrayHash(NameMaps.GetData(), NameMaps.Num())
```

<a id="sym-1517326"></a>

## FWorkGraphPipelineStateInitializer::SetShaderTable

Source/Runtime/RHI/Public/RHIResources.h, строка 5049 · function

```
void FWorkGraphPipelineStateInitializer::SetShaderTable(const TArrayView<FRHIWorkGraphShader * > & InShaders,int32 InRootShaderIndex=-1,uint64 Hash=0)
```

AST · строки 5049–5056

```
5051 Записывает в ShaderTable значение InShaders
5052 Записывает в ShaderTableHash значение Hash ? Hash : ComputeShaderTableHash(InShaders)
5055 Записывает в RootShaderIndex значение InRootShaderIndex
```

<a id="sym-1517327"></a>

## FWorkGraphPipelineStateInitializer::SetGraphicsPSOTable

Source/Runtime/RHI/Public/RHIResources.h, строка 5058 · function

```
void FWorkGraphPipelineStateInitializer::SetGraphicsPSOTable(const TArrayView<FGraphicsPipelineStateInitializer const * > & InGraphicsPSOs,uint64 Hash=0)
```

AST · строки 5058–5062

```
5060 Записывает в GraphicsPSOTable значение InGraphicsPSOs
5061 Записывает в GraphicsPSOTableHash значение Hash ? Hash : ComputeGraphicsPSOTableHash(InGraphicsPSOs)
```

<a id="sym-1517328"></a>

## FWorkGraphPipelineStateInitializer::GetProgramName

Source/Runtime/RHI/Public/RHIResources.h, строка 5064 · function

```
FString const & FWorkGraphPipelineStateInitializer::GetProgramName() const
```

Границы Ctags · строки 5064–5064

```
5064 Возвращает ProgramName
```

<a id="sym-1517329"></a>

## FWorkGraphPipelineStateInitializer::GetNameTable

Source/Runtime/RHI/Public/RHIResources.h, строка 5065 · function

```
TArray<FNameMap> const & FWorkGraphPipelineStateInitializer::GetNameTable() const
```

Границы Ctags · строки 5065–5065

```
5065 Возвращает NameMaps
```

<a id="sym-1517330"></a>

## FWorkGraphPipelineStateInitializer::GetRootShaderIndex

Source/Runtime/RHI/Public/RHIResources.h, строка 5066 · function

```
int32 FWorkGraphPipelineStateInitializer::GetRootShaderIndex() const
```

AST · строки 5066–5066

```
5066 Возвращает RootShaderIndex
```

<a id="sym-1517331"></a>

## FWorkGraphPipelineStateInitializer::GetShaderTable

Source/Runtime/RHI/Public/RHIResources.h, строка 5067 · function

```
TArrayView<FRHIWorkGraphShader * > const & FWorkGraphPipelineStateInitializer::GetShaderTable() const
```

Границы Ctags · строки 5067–5067

```
5067 Возвращает ShaderTable
```

<a id="sym-1517332"></a>

## FWorkGraphPipelineStateInitializer::GetGraphicsPSOTable

Source/Runtime/RHI/Public/RHIResources.h, строка 5068 · function

```
TArrayView<FGraphicsPipelineStateInitializer const * > const & FWorkGraphPipelineStateInitializer::GetGraphicsPSOTable() const
```

Границы Ctags · строки 5068–5068

```
5068 Возвращает GraphicsPSOTable
```

<a id="sym-1517333"></a>

## FWorkGraphPipelineStateInitializer::ComputeGraphicsPSOTableHash

Source/Runtime/RHI/Public/RHIResources.h, строка 5071 · prototype

```
uint64 FWorkGraphPipelineStateInitializer::ComputeGraphicsPSOTableHash(const TArrayView<FGraphicsPipelineStateInitializer const * > & InGraphicsPSOTable,uint64 InitialHash=5699878132332235837ull)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513860)

<a id="sym-1517334"></a>

## FRayTracingPipelineStateSignature::operator ==

Source/Runtime/RHI/Public/RHIResources.h, строка 5088 · function

```
bool FRayTracingPipelineStateSignature::operator ==(const FRayTracingPipelineStateSignature & rhs) const
```

AST · строки 5088–5096

```
5090 Возвращает MaxAttributeSizeInBytes == rhs.MaxAttributeSizeInBytes && MaxPayloadSizeInBytes == rhs.MaxPayloadSizeInBytes && RayGenHash == rhs.RayGenHash && MissHash == rhs.MissHash && HitGroupHash == rhs.HitGroupHash && CallableHash == rhs.CallableHash
```

<a id="sym-1517335"></a>

## GetTypeHash

Source/Runtime/RHI/Public/RHIResources.h, строка 5098 · function

```
uint32 GetTypeHash(const FRayTracingPipelineStateSignature & Initializer)
```

AST · строки 5098–5106

```
5100 Возвращает GetTypeHash(Initializer.MaxAttributeSizeInBytes) ^ GetTypeHash(Initializer.MaxPayloadSizeInBytes) ^ GetTypeHash(Initializer.GetRayGenHash()) ^ GetTypeHash(Initializer.GetRayMissHash()) ^ GetTypeHash(Initializer.GetHitGroupHash()) ^ GetTypeHash(Initializer.GetCallableHash())
```

<a id="sym-1517336"></a>

## FRayTracingPipelineStateSignature::GetHitGroupHash

Source/Runtime/RHI/Public/RHIResources.h, строка 5108 · function

```
uint64 FRayTracingPipelineStateSignature::GetHitGroupHash() const
```

AST · строки 5108–5108

```
5108 Возвращает HitGroupHash
```

<a id="sym-1517337"></a>

## FRayTracingPipelineStateSignature::GetRayGenHash

Source/Runtime/RHI/Public/RHIResources.h, строка 5109 · function

```
uint64 FRayTracingPipelineStateSignature::GetRayGenHash() const
```

AST · строки 5109–5109

```
5109 Возвращает RayGenHash
```

<a id="sym-1517338"></a>

## FRayTracingPipelineStateSignature::GetRayMissHash

Source/Runtime/RHI/Public/RHIResources.h, строка 5110 · function

```
uint64 FRayTracingPipelineStateSignature::GetRayMissHash() const
```

AST · строки 5110–5110

```
5110 Возвращает MissHash
```

<a id="sym-1517339"></a>

## FRayTracingPipelineStateSignature::GetCallableHash

Source/Runtime/RHI/Public/RHIResources.h, строка 5111 · function

```
uint64 FRayTracingPipelineStateSignature::GetCallableHash() const
```

AST · строки 5111–5111

```
5111 Возвращает CallableHash
```

<a id="sym-1517340"></a>

## FRayTracingPipelineStateInitializer::FRayTracingPipelineStateInitializer

Source/Runtime/RHI/Public/RHIResources.h, строка 5125 · prototype

```
FRayTracingPipelineStateInitializer::FRayTracingPipelineStateInitializer()
```

Явное объявление · строки 5125–5125

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1517341"></a>

## FRayTracingPipelineStateInitializer::GetRayGenTable

Source/Runtime/RHI/Public/RHIResources.h, строка 5147 · function

```
const TArrayView<FRHIRayTracingShader * > & FRayTracingPipelineStateInitializer::GetRayGenTable() const
```

Границы Ctags · строки 5147–5147

```
5147 Возвращает RayGenTable
```

<a id="sym-1517342"></a>

## FRayTracingPipelineStateInitializer::GetMissTable

Source/Runtime/RHI/Public/RHIResources.h, строка 5148 · function

```
const TArrayView<FRHIRayTracingShader * > & FRayTracingPipelineStateInitializer::GetMissTable() const
```

Границы Ctags · строки 5148–5148

```
5148 Возвращает MissTable
```

<a id="sym-1517343"></a>

## FRayTracingPipelineStateInitializer::GetHitGroupTable

Source/Runtime/RHI/Public/RHIResources.h, строка 5149 · function

```
const TArrayView<FRHIRayTracingShader * > & FRayTracingPipelineStateInitializer::GetHitGroupTable() const
```

Границы Ctags · строки 5149–5149

```
5149 Возвращает HitGroupTable
```

<a id="sym-1517344"></a>

## FRayTracingPipelineStateInitializer::GetCallableTable

Source/Runtime/RHI/Public/RHIResources.h, строка 5150 · function

```
const TArrayView<FRHIRayTracingShader * > & FRayTracingPipelineStateInitializer::GetCallableTable() const
```

Границы Ctags · строки 5150–5150

```
5150 Возвращает CallableTable
```

<a id="sym-1517345"></a>

## FRayTracingPipelineStateInitializer::SetRayGenShaderTable

Source/Runtime/RHI/Public/RHIResources.h, строка 5153 · function

```
void FRayTracingPipelineStateInitializer::SetRayGenShaderTable(const TArrayView<FRHIRayTracingShader * > & InRayGenShaders,uint64 Hash=0)
```

AST · строки 5153–5157

```
5155 Записывает в RayGenTable значение InRayGenShaders
5156 Записывает в RayGenHash значение Hash ? Hash : ComputeShaderTableHash(InRayGenShaders)
```

<a id="sym-1517346"></a>

## FRayTracingPipelineStateInitializer::SetMissShaderTable

Source/Runtime/RHI/Public/RHIResources.h, строка 5162 · function

```
void FRayTracingPipelineStateInitializer::SetMissShaderTable(const TArrayView<FRHIRayTracingShader * > & InMissShaders,uint64 Hash=0)
```

AST · строки 5162–5166

```
5164 Записывает в MissTable значение InMissShaders
5165 Записывает в MissHash значение Hash ? Hash : ComputeShaderTableHash(InMissShaders)
```

<a id="sym-1517347"></a>

## FRayTracingPipelineStateInitializer::SetHitGroupTable

Source/Runtime/RHI/Public/RHIResources.h, строка 5170 · function

```
void FRayTracingPipelineStateInitializer::SetHitGroupTable(const TArrayView<FRHIRayTracingShader * > & InHitGroups,uint64 Hash=0)
```

AST · строки 5170–5174

```
5172 Записывает в HitGroupTable значение InHitGroups
5173 Записывает в HitGroupHash значение Hash ? Hash : ComputeShaderTableHash(HitGroupTable)
```

<a id="sym-1517348"></a>

## FRayTracingPipelineStateInitializer::SetCallableTable

Source/Runtime/RHI/Public/RHIResources.h, строка 5178 · function

```
void FRayTracingPipelineStateInitializer::SetCallableTable(const TArrayView<FRHIRayTracingShader * > & InCallableShaders,uint64 Hash=0)
```

AST · строки 5178–5182

```
5180 Записывает в CallableTable значение InCallableShaders
5181 Записывает в CallableHash значение Hash ? Hash : ComputeShaderTableHash(CallableTable)
```

<a id="sym-1517349"></a>

## FRayTracingPipelineStateInitializer::GetMaxLocalBindingDataSize

Source/Runtime/RHI/Public/RHIResources.h, строка 5185 · prototype

```
uint32 FRayTracingPipelineStateInitializer::GetMaxLocalBindingDataSize() const
```

[Разбор связанной реализации](symbols-1515.md#sym-1514179)

Комментарий исходника

```
Retrieve the max local binding size of all the raytracing shaders used in the RTPSO
```

<a id="sym-1517350"></a>

## FRHIGraphicsPipelineStateFallBack::FRHIGraphicsPipelineStateFallBack

Source/Runtime/RHI/Public/RHIResources.h, строка 5198 · function

```
FRHIGraphicsPipelineStateFallBack::FRHIGraphicsPipelineStateFallBack()
```

AST · строки 5198–5198

```
5198 Пустое тело функции.
```

<a id="sym-1517351"></a>

## FRHIGraphicsPipelineStateFallBack::FRHIGraphicsPipelineStateFallBack

Source/Runtime/RHI/Public/RHIResources.h, строка 5200 · function

```
FRHIGraphicsPipelineStateFallBack::FRHIGraphicsPipelineStateFallBack(const FGraphicsPipelineStateInitializer & Init)
```

AST · строки 5200–5203

```
5201 Инициализирует — : Initializer(Init)
5202 Пустое тело функции.
```

<a id="sym-1517352"></a>

## FRHIGraphicsPipelineStateFallBack::GetShader

Source/Runtime/RHI/Public/RHIResources.h, строка 5205 · function

```
FRHIGraphicsShader * FRHIGraphicsPipelineStateFallBack::GetShader(EShaderFrequency Frequency) const
```

AST · строки 5205–5216

```
5207 Выбор ветви — switch (Frequency)
5209   Ветка SF_Vertex
5209     Возвращает Initializer.BoundShaderState.GetVertexShader()
5210   Ветка SF_Mesh
5210     Возвращает Initializer.BoundShaderState.GetMeshShader()
5211   Ветка SF_Amplification
5211     Возвращает Initializer.BoundShaderState.GetAmplificationShader()
5212   Ветка SF_Pixel
5212     Возвращает Initializer.BoundShaderState.GetPixelShader()
5213   Ветка SF_Geometry
5213     Возвращает Initializer.BoundShaderState.GetGeometryShader()
5214   Ветка default
5214     Возвращает nullptr
```

<a id="sym-1517353"></a>

## FRHIComputePipelineStateFallback::FRHIComputePipelineStateFallback

Source/Runtime/RHI/Public/RHIResources.h, строка 5224 · function

```
FRHIComputePipelineStateFallback::FRHIComputePipelineStateFallback(FRHIComputeShader * InComputeShader)
```

AST · строки 5224–5226

```
5224 Инициализирует — : FRHIComputePipelineState(InComputeShader)
5225 Пустое тело функции.
```

<a id="sym-1517354"></a>

## MakeRenderTargetActions

Source/Runtime/RHI/Public/RHIResources.h, строка 5249 · function

```
ERenderTargetActions MakeRenderTargetActions(ERenderTargetLoadAction Load,ERenderTargetStoreAction Store)
```

AST · строки 5249–5252

```
5251 Возвращает (ERenderTargetActions)(((uint8)Load << (uint8)ERenderTargetActions::LoadOpMask) | (uint8)Store)
```

<a id="sym-1517355"></a>

## GetLoadAction

Source/Runtime/RHI/Public/RHIResources.h, строка 5254 · function

```
ERenderTargetLoadAction GetLoadAction(ERenderTargetActions Action)
```

AST · строки 5254–5257

```
5256 Возвращает (ERenderTargetLoadAction)((uint8)Action >> (uint8)ERenderTargetActions::LoadOpMask)
```

<a id="sym-1517356"></a>

## GetStoreAction

Source/Runtime/RHI/Public/RHIResources.h, строка 5259 · function

```
ERenderTargetStoreAction GetStoreAction(ERenderTargetActions Action)
```

AST · строки 5259–5262

```
5261 Возвращает (ERenderTargetStoreAction)((uint8)Action & ((1 << (uint8)ERenderTargetActions::LoadOpMask) - 1))
```

<a id="sym-1517357"></a>

## MakeDepthStencilTargetActions

Source/Runtime/RHI/Public/RHIResources.h, строка 5292 · function

```
EDepthStencilTargetActions MakeDepthStencilTargetActions(const ERenderTargetActions Depth,const ERenderTargetActions Stencil)
```

AST · строки 5292–5295

```
5294 Возвращает (EDepthStencilTargetActions)(((uint8)Depth << (uint8)EDepthStencilTargetActions::DepthMask) | (uint8)Stencil)
```

<a id="sym-1517358"></a>

## GetDepthActions

Source/Runtime/RHI/Public/RHIResources.h, строка 5297 · function

```
ERenderTargetActions GetDepthActions(EDepthStencilTargetActions Action)
```

AST · строки 5297–5300

```
5299 Возвращает (ERenderTargetActions)((uint8)Action >> (uint8)EDepthStencilTargetActions::DepthMask)
```

<a id="sym-1517359"></a>

## GetStencilActions

Source/Runtime/RHI/Public/RHIResources.h, строка 5302 · function

```
ERenderTargetActions GetStencilActions(EDepthStencilTargetActions Action)
```

AST · строки 5302–5305

```
5304 Возвращает (ERenderTargetActions)((uint8)Action & ((1 << (uint8)EDepthStencilTargetActions::DepthMask) - 1))
```

<a id="sym-1517360"></a>

## FResolveRect::FResolveRect

Source/Runtime/RHI/Public/RHIResources.h, строка 5316 · function

```
FResolveRect::FResolveRect(int32 InX1=-1,int32 InY1=-1,int32 InX2=-1,int32 InY2=-1)
```

AST · строки 5316–5321

```
5317 Инициализирует — : X1(InX1) , Y1(InY1) , X2(InX2) , Y2(InY2)
5321 Пустое тело функции.
```

<a id="sym-1517361"></a>

## FResolveRect::FResolveRect

Source/Runtime/RHI/Public/RHIResources.h, строка 5323 · function

```
FResolveRect::FResolveRect(FIntRect Other)
```

AST · строки 5323–5328

```
5324 Инициализирует — : X1(Other.Min.X) , Y1(Other.Min.Y) , X2(Other.Max.X) , Y2(Other.Max.Y)
5328 Пустое тело функции.
```

<a id="sym-1517362"></a>

## FResolveRect::operator ==

Source/Runtime/RHI/Public/RHIResources.h, строка 5330 · function

```
bool FResolveRect::operator ==(FResolveRect Other) const
```

AST · строки 5330–5333

```
5332 Возвращает X1 == Other.X1 && Y1 == Other.Y1 && X2 == Other.X2 && Y2 == Other.Y2
```

<a id="sym-1517363"></a>

## FResolveRect::operator !=

Source/Runtime/RHI/Public/RHIResources.h, строка 5335 · function

```
bool FResolveRect::operator !=(FResolveRect Other) const
```

AST · строки 5335–5338

```
5337 Возвращает !(*this == Other)
```

<a id="sym-1517364"></a>

## FResolveRect::IsValid

Source/Runtime/RHI/Public/RHIResources.h, строка 5340 · function

```
bool FResolveRect::IsValid() const
```

AST · строки 5340–5343

```
5342 Возвращает X1 >= 0 && Y1 >= 0 && X2 - X1 > 0 && Y2 - Y1 > 0
```

<a id="sym-1517365"></a>

## FRHIRenderPassInfo::FRHIRenderPassInfo

Source/Runtime/RHI/Public/RHIResources.h, строка 5387 · prototype

```
FRHIRenderPassInfo::FRHIRenderPassInfo()
```

Явное объявление · строки 5387–5387

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1517366"></a>

## FRHIRenderPassInfo::FRHIRenderPassInfo

Source/Runtime/RHI/Public/RHIResources.h, строка 5388 · prototype

```
FRHIRenderPassInfo::FRHIRenderPassInfo(const FRHIRenderPassInfo &)
```

Явное объявление · строки 5388–5388

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1517367"></a>

## FRHIRenderPassInfo::operator =

Source/Runtime/RHI/Public/RHIResources.h, строка 5389 · prototype

```
FRHIRenderPassInfo & FRHIRenderPassInfo::operator =(const FRHIRenderPassInfo &)
```

Явное объявление · строки 5389–5389

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-1517368"></a>

## FRHIRenderPassInfo::FRHIRenderPassInfo

Source/Runtime/RHI/Public/RHIResources.h, строка 5392 · function

```
FRHIRenderPassInfo::FRHIRenderPassInfo(FRHITexture * ColorRT,ERenderTargetActions ColorAction,FRHITexture * ResolveRT=nullptr,uint8 InMipIndex=0,int32 InArraySlice=-1)
```

AST · строки 5392–5401

```
5394 Вызывает check(!(ResolveRT && ResolveRT->IsMultisampled()))
5395 Вызывает check(ColorRT)
5396 Записывает в ColorRenderTargets[0].RenderTarget значение ColorRT
5397 Записывает в ColorRenderTargets[0].ResolveTarget значение ResolveRT
5398 Записывает в ColorRenderTargets[0].ArraySlice значение InArraySlice
5399 Записывает в ColorRenderTargets[0].MipIndex значение InMipIndex
5400 Записывает в ColorRenderTargets[0].Action значение ColorAction
```

<a id="sym-1517369"></a>

## FRHIRenderPassInfo::FRHIRenderPassInfo

Source/Runtime/RHI/Public/RHIResources.h, строка 5404 · function

```
FRHIRenderPassInfo::FRHIRenderPassInfo(int32 NumColorRTs,FRHITexture * ColorRTs[],ERenderTargetActions ColorAction)
```

AST · строки 5404–5418

```
5406 Вызывает check(NumColorRTs > 0)
5407 Цикл — for (int32 Index = 0; Index < NumColorRTs; ++Index)
5409   Вызывает check(ColorRTs[Index])
5410   Записывает в ColorRenderTargets[Index].RenderTarget значение ColorRTs[Index]
5411   Записывает в ColorRenderTargets[Index].ArraySlice значение -1
5412   Записывает в ColorRenderTargets[Index].Action значение ColorAction
5414 Записывает в DepthStencilRenderTarget.DepthStencilTarget значение nullptr
5415 Записывает в DepthStencilRenderTarget.Action значение EDepthStencilTargetActions::DontLoad_DontStore
5416 Записывает в DepthStencilRenderTarget.ExclusiveDepthStencil значение FExclusiveDepthStencil::DepthNop_StencilNop
5417 Записывает в DepthStencilRenderTarget.ResolveTarget значение nullptr
```

<a id="sym-1517370"></a>

## FRHIRenderPassInfo::FRHIRenderPassInfo

Source/Runtime/RHI/Public/RHIResources.h, строка 5421 · function

```
FRHIRenderPassInfo::FRHIRenderPassInfo(int32 NumColorRTs,FRHITexture * ColorRTs[],ERenderTargetActions ColorAction,FRHITexture * ResolveTargets[])
```

AST · строки 5421–5437

```
5423 Вызывает check(NumColorRTs > 0)
5424 Цикл — for (int32 Index = 0; Index < NumColorRTs; ++Index)
5426   Вызывает check(ColorRTs[Index])
5427   Записывает в ColorRenderTargets[Index].RenderTarget значение ColorRTs[Index]
5428   Записывает в ColorRenderTargets[Index].ResolveTarget значение ResolveTargets[Index]
5429   Записывает в ColorRenderTargets[Index].ArraySlice значение -1
5430   Записывает в ColorRenderTargets[Index].MipIndex значение 0
5431   Записывает в ColorRenderTargets[Index].Action значение ColorAction
5433 Записывает в DepthStencilRenderTarget.DepthStencilTarget значение nullptr
5434 Записывает в DepthStencilRenderTarget.Action значение EDepthStencilTargetActions::DontLoad_DontStore
5435 Записывает в DepthStencilRenderTarget.ExclusiveDepthStencil значение FExclusiveDepthStencil::DepthNop_StencilNop
5436 Записывает в DepthStencilRenderTarget.ResolveTarget значение nullptr
```

<a id="sym-1517371"></a>

## FRHIRenderPassInfo::FRHIRenderPassInfo

Source/Runtime/RHI/Public/RHIResources.h, строка 5440 · function

```
FRHIRenderPassInfo::FRHIRenderPassInfo(int32 NumColorRTs,FRHITexture * ColorRTs[],ERenderTargetActions ColorAction,FRHITexture * DepthRT,EDepthStencilTargetActions DepthActions,FExclusiveDepthStencil InEDS=FExclusiveDepthStencil::DepthWrite_StencilWrite)
```

AST · строки 5440–5457

```
5442 Вызывает check(NumColorRTs > 0)
5443 Цикл — for (int32 Index = 0; Index < NumColorRTs; ++Index)
5445   Вызывает check(ColorRTs[Index])
5446   Записывает в ColorRenderTargets[Index].RenderTarget значение ColorRTs[Index]
5447   Записывает в ColorRenderTargets[Index].ResolveTarget значение nullptr
5448   Записывает в ColorRenderTargets[Index].ArraySlice значение -1
5449   Записывает в ColorRenderTargets[Index].MipIndex значение 0
5450   Записывает в ColorRenderTargets[Index].Action значение ColorAction
5452 Вызывает check(DepthRT)
5453 Записывает в DepthStencilRenderTarget.DepthStencilTarget значение DepthRT
5454 Записывает в DepthStencilRenderTarget.ResolveTarget значение nullptr
5455 Записывает в DepthStencilRenderTarget.Action значение DepthActions
5456 Записывает в DepthStencilRenderTarget.ExclusiveDepthStencil значение InEDS
```

<a id="sym-1517372"></a>

## FRHIRenderPassInfo::FRHIRenderPassInfo

Source/Runtime/RHI/Public/RHIResources.h, строка 5460 · function

```
FRHIRenderPassInfo::FRHIRenderPassInfo(int32 NumColorRTs,FRHITexture * ColorRTs[],ERenderTargetActions ColorAction,FRHITexture * ResolveRTs[],FRHITexture * DepthRT,EDepthStencilTargetActions DepthActions,FRHITexture * ResolveDepthRT,FExclusiveDepthStencil InEDS=FExclusiveDepthStencil::DepthWrite_StencilWrite)
```

AST · строки 5460–5479

```
5462 Вызывает check(NumColorRTs > 0)
5463 Цикл — for (int32 Index = 0; Index < NumColorRTs; ++Index)
5465   Вызывает check(!ResolveRTs[Index] || ResolveRTs[Index]->IsMultisampled())
5466   Вызывает check(ColorRTs[Index])
5467   Записывает в ColorRenderTargets[Index].RenderTarget значение ColorRTs[Index]
5468   Записывает в ColorRenderTargets[Index].ResolveTarget значение ResolveRTs[Index]
5469   Записывает в ColorRenderTargets[Index].ArraySlice значение -1
5470   Записывает в ColorRenderTargets[Index].MipIndex значение 0
5471   Записывает в ColorRenderTargets[Index].Action значение ColorAction
5473 Вызывает check(!ResolveDepthRT || ResolveDepthRT->IsMultisampled())
5474 Вызывает check(DepthRT)
5475 Записывает в DepthStencilRenderTarget.DepthStencilTarget значение DepthRT
5476 Записывает в DepthStencilRenderTarget.ResolveTarget значение ResolveDepthRT
5477 Записывает в DepthStencilRenderTarget.Action значение DepthActions
5478 Записывает в DepthStencilRenderTarget.ExclusiveDepthStencil значение InEDS
```

<a id="sym-1517373"></a>

## FRHIRenderPassInfo::FRHIRenderPassInfo

Source/Runtime/RHI/Public/RHIResources.h, строка 5482 · function

```
FRHIRenderPassInfo::FRHIRenderPassInfo(FRHITexture * DepthRT,EDepthStencilTargetActions DepthActions,FRHITexture * ResolveDepthRT=nullptr,FExclusiveDepthStencil InEDS=FExclusiveDepthStencil::DepthWrite_StencilWrite)
```

AST · строки 5482–5490

```
5484 Вызывает check(!ResolveDepthRT || ResolveDepthRT->IsMultisampled())
5485 Вызывает check(DepthRT)
5486 Записывает в DepthStencilRenderTarget.DepthStencilTarget значение DepthRT
5487 Записывает в DepthStencilRenderTarget.ResolveTarget значение ResolveDepthRT
5488 Записывает в DepthStencilRenderTarget.Action значение DepthActions
5489 Записывает в DepthStencilRenderTarget.ExclusiveDepthStencil значение InEDS
```

<a id="sym-1517374"></a>

## FRHIRenderPassInfo::FRHIRenderPassInfo

Source/Runtime/RHI/Public/RHIResources.h, строка 5493 · function

```
FRHIRenderPassInfo::FRHIRenderPassInfo(FRHITexture * DepthRT,uint32 InNumOcclusionQueries,EDepthStencilTargetActions DepthActions,FRHITexture * ResolveDepthRT=nullptr,FExclusiveDepthStencil InEDS=FExclusiveDepthStencil::DepthWrite_StencilWrite)
```

AST · строки 5493–5502

```
5494 Инициализирует — : NumOcclusionQueries(InNumOcclusionQueries)
5496 Вызывает check(!ResolveDepthRT || ResolveDepthRT->IsMultisampled())
5497 Вызывает check(DepthRT)
5498 Записывает в DepthStencilRenderTarget.DepthStencilTarget значение DepthRT
5499 Записывает в DepthStencilRenderTarget.ResolveTarget значение ResolveDepthRT
5500 Записывает в DepthStencilRenderTarget.Action значение DepthActions
5501 Записывает в DepthStencilRenderTarget.ExclusiveDepthStencil значение InEDS
```

<a id="sym-1517375"></a>

## FRHIRenderPassInfo::FRHIRenderPassInfo

Source/Runtime/RHI/Public/RHIResources.h, строка 5505 · function

```
FRHIRenderPassInfo::FRHIRenderPassInfo(FRHITexture * ColorRT,ERenderTargetActions ColorAction,FRHITexture * DepthRT,EDepthStencilTargetActions DepthActions,FExclusiveDepthStencil InEDS=FExclusiveDepthStencil::DepthWrite_StencilWrite)
```

AST · строки 5505–5519

```
5507 Вызывает check(ColorRT)
5508 Записывает в ColorRenderTargets[0].RenderTarget значение ColorRT
5509 Записывает в ColorRenderTargets[0].ResolveTarget значение nullptr
5510 Записывает в ColorRenderTargets[0].ArraySlice значение -1
5511 Записывает в ColorRenderTargets[0].MipIndex значение 0
5512 Записывает в ColorRenderTargets[0].Action значение ColorAction
5513 Вызывает check(DepthRT)
5514 Записывает в DepthStencilRenderTarget.DepthStencilTarget значение DepthRT
5515 Записывает в DepthStencilRenderTarget.ResolveTarget значение nullptr
5516 Записывает в DepthStencilRenderTarget.Action значение DepthActions
5517 Записывает в DepthStencilRenderTarget.ExclusiveDepthStencil значение InEDS
5518 Вызывает FMemory::Memzero(&ColorRenderTargets[1], sizeof(FColorEntry) * (MaxSimultaneousRenderTargets - 1))
```

<a id="sym-1517376"></a>

## FRHIRenderPassInfo::FRHIRenderPassInfo

Source/Runtime/RHI/Public/RHIResources.h, строка 5522 · function

```
FRHIRenderPassInfo::FRHIRenderPassInfo(FRHITexture * ColorRT,ERenderTargetActions ColorAction,FRHITexture * ResolveColorRT,FRHITexture * DepthRT,EDepthStencilTargetActions DepthActions,FRHITexture * ResolveDepthRT,FExclusiveDepthStencil InEDS=FExclusiveDepthStencil::DepthWrite_StencilWrite)
```

AST · строки 5522–5539

```
5525 Вызывает check(!ResolveColorRT || ResolveColorRT->IsMultisampled())
5526 Вызывает check(!ResolveDepthRT || ResolveDepthRT->IsMultisampled())
5527 Вызывает check(ColorRT)
5528 Записывает в ColorRenderTargets[0].RenderTarget значение ColorRT
5529 Записывает в ColorRenderTargets[0].ResolveTarget значение ResolveColorRT
5530 Записывает в ColorRenderTargets[0].ArraySlice значение -1
5531 Записывает в ColorRenderTargets[0].MipIndex значение 0
5532 Записывает в ColorRenderTargets[0].Action значение ColorAction
5533 Вызывает check(DepthRT)
5534 Записывает в DepthStencilRenderTarget.DepthStencilTarget значение DepthRT
5535 Записывает в DepthStencilRenderTarget.ResolveTarget значение ResolveDepthRT
5536 Записывает в DepthStencilRenderTarget.Action значение DepthActions
5537 Записывает в DepthStencilRenderTarget.ExclusiveDepthStencil значение InEDS
5538 Вызывает FMemory::Memzero(&ColorRenderTargets[1], sizeof(FColorEntry) * (MaxSimultaneousRenderTargets - 1))
```

<a id="sym-1517377"></a>

## FRHIRenderPassInfo::FRHIRenderPassInfo

Source/Runtime/RHI/Public/RHIResources.h, строка 5542 · function

```
FRHIRenderPassInfo::FRHIRenderPassInfo(FRHITexture * ColorRT,ERenderTargetActions ColorAction,FRHITexture * ResolveColorRT,FRHITexture * DepthRT,EDepthStencilTargetActions DepthActions,FRHITexture * ResolveDepthRT,FRHITexture * InShadingRateTexture,EVRSRateCombiner InShadingRateTextureCombiner,FExclusiveDepthStencil InEDS=FExclusiveDepthStencil::DepthWrite_StencilWrite)
```

AST · строки 5542–5563

```
5547 Вызывает check(!ResolveColorRT || ResolveColorRT->IsMultisampled())
5548 Вызывает check(!ResolveDepthRT || ResolveDepthRT->IsMultisampled())
5549 Вызывает check(ColorRT)
5550 Записывает в ColorRenderTargets[0].RenderTarget значение ColorRT
5551 Записывает в ColorRenderTargets[0].ResolveTarget значение ResolveColorRT
5552 Записывает в ColorRenderTargets[0].ArraySlice значение -1
5553 Записывает в ColorRenderTargets[0].MipIndex значение 0
5554 Записывает в ColorRenderTargets[0].Action значение ColorAction
5555 Вызывает check(DepthRT)
5556 Записывает в DepthStencilRenderTarget.DepthStencilTarget значение DepthRT
5557 Записывает в DepthStencilRenderTarget.ResolveTarget значение ResolveDepthRT
5558 Записывает в DepthStencilRenderTarget.Action значение DepthActions
5559 Записывает в DepthStencilRenderTarget.ExclusiveDepthStencil значение InEDS
5560 Записывает в ShadingRateTexture значение InShadingRateTexture
5561 Записывает в ShadingRateTextureCombiner значение InShadingRateTextureCombiner
5562 Вызывает FMemory::Memzero(&ColorRenderTargets[1], sizeof(FColorEntry) * (MaxSimultaneousRenderTargets - 1))
```

<a id="sym-1517378"></a>

## FRHIRenderPassInfo::GetNumColorRenderTargets

Source/Runtime/RHI/Public/RHIResources.h, строка 5565 · function

```
int32 FRHIRenderPassInfo::GetNumColorRenderTargets() const
```

AST · строки 5565–5578

```
5567 Объявляет — int32 ColorIndex = 0;
5568 Цикл — for (; ColorIndex < MaxSimultaneousRenderTargets; ++ColorIndex)
5570   Объявляет — const FColorEntry& Entry = ColorRenderTargets[ColorIndex];
5571   Если (!Entry.RenderTarget)
5573     Выходит из ближайшего цикла или switch — break;
5577 Возвращает ColorIndex
```

<a id="sym-1517379"></a>

## FRHIRenderPassInfo::ExtractRenderTargetsInfo

Source/Runtime/RHI/Public/RHIResources.h, строка 5580 · function

```
FGraphicsPipelineRenderTargetsInfo FRHIRenderPassInfo::ExtractRenderTargetsInfo() const
```

AST · строки 5580–5629

```
5582 Объявляет — FGraphicsPipelineRenderTargetsInfo RenderTargetsInfo;
5584 Записывает в RenderTargetsInfo.NumSamples значение 1
5585 Объявляет — int32 RenderTargetIndex = 0;
5587 Цикл — for (; RenderTargetIndex < MaxSimultaneousRenderTargets; ++RenderTargetIndex)
5589   Объявляет — FRHITexture* RenderTarget = ColorRenderTargets[RenderTargetIndex].RenderTarget;
5590   Если (!RenderTarget)
5592     Выходит из ближайшего цикла или switch — break;
5595   Записывает в RenderTargetsInfo.RenderTargetFormats[RenderTargetIndex] значение (uint8)RenderTarget->GetFormat()
5596   Записывает в RenderTargetsInfo.RenderTargetFlags[RenderTargetIndex] значение RenderTarget->GetFlags()
5597   Обновляет RenderTargetsInfo.NumSamples операцией |= с RenderTarget->GetNumSamples()
5600 Записывает в RenderTargetsInfo.RenderTargetsEnabled значение RenderTargetIndex
5601 Цикл — for (; RenderTargetIndex < MaxSimultaneousRenderTargets; ++RenderTargetIndex)
5603   Записывает в RenderTargetsInfo.RenderTargetFormats[RenderTargetIndex] значение PF_Unknown
5606 Если (DepthStencilRenderTarget.DepthStencilTarget)
5608   Записывает в RenderTargetsInfo.DepthStencilTargetFormat значение DepthStencilRenderTarget.DepthStencilTarget->GetFormat()
5609   Записывает в RenderTargetsInfo.DepthStencilTargetFlag значение DepthStencilRenderTarget.DepthStencilTarget->GetFlags()
5610   Обновляет RenderTargetsInfo.NumSamples операцией |= с DepthStencilRenderTarget.DepthStencilTarget->GetNumSamples()
5612 Иначе
5614   Записывает в RenderTargetsInfo.DepthStencilTargetFormat значение PF_Unknown
5617 Объявляет — const ERenderTargetActions DepthActions = GetDepthActions(DepthStencilRenderTarget.Action);
5618 Объявляет — const ERenderTargetActions StencilActions = GetStencilActions(DepthStencilRenderTarget.Action);
5619 Записывает в RenderTargetsInfo.DepthTargetLoadAction значение GetLoadAction(DepthActions)
5620 Записывает в RenderTargetsInfo.DepthTargetStoreAction значение GetStoreAction(DepthActions)
5621 Записывает в RenderTargetsInfo.StencilTargetLoadAction значение GetLoadAction(StencilActions)
5622 Записывает в RenderTargetsInfo.StencilTargetStoreAction значение GetStoreAction(StencilActions)
5623 Записывает в RenderTargetsInfo.DepthStencilAccess значение DepthStencilRenderTarget.ExclusiveDepthStencil
5625 Записывает в RenderTargetsInfo.MultiViewCount значение MultiViewCount
5626 Записывает в RenderTargetsInfo.bHasFragmentDensityAttachment значение ShadingRateTexture != nullptr
5628 Возвращает RenderTargetsInfo
```

<a id="sym-1517380"></a>

## FRHIRenderPassInfo::Validate

Source/Runtime/RHI/Public/RHIResources.h, строка 5632 · prototype

```
void FRHIRenderPassInfo::Validate() const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1514.md#sym-1513974) · [вариант 2](symbols-1518.md#sym-1517381)

<a id="sym-1517381"></a>

## FRHIRenderPassInfo::Validate

Source/Runtime/RHI/Public/RHIResources.h, строка 5634 · function

```
void FRHIRenderPassInfo::Validate() const
```

Внешние ветви препроцессора по исходному тексту

```
#if !(UE_BUILD_SHIPPING || UE_BUILD_TEST) → #else
```

AST · строки 5634–5634

```
5634 Пустое тело функции.
```

<a id="sym-1517382"></a>

## FRHIRenderPassInfo::ConvertToRenderTargetsInfo

Source/Runtime/RHI/Public/RHIResources.h, строка 5636 · prototype

```
void FRHIRenderPassInfo::ConvertToRenderTargetsInfo(FRHISetRenderTargetsInfo & OutRTInfo) const
```

[Разбор связанной реализации](symbols-1514.md#sym-1513973)

<a id="sym-1517383"></a>

## FRHIParallelRenderPassInfo::FRHIParallelRenderPassInfo

Source/Runtime/RHI/Public/RHIResources.h, строка 5655 · function

```
FRHIParallelRenderPassInfo::FRHIParallelRenderPassInfo(FRHIRenderPassInfo && Info,const TCHAR * InPassName)
```

AST · строки 5655–5657

```
5656 Инициализирует — : FRHIRenderPassInfo(MoveTemp(Info)), PassName(InPassName)
5657 Пустое тело функции.
```

<a id="sym-1517384"></a>

## FRHITextureSRVCreateInfo::FRHITextureSRVCreateInfo

Source/Runtime/RHI/Public/RHIResources.h, строка 5670 · function

```
FRHITextureSRVCreateInfo::FRHITextureSRVCreateInfo(uint8 InMipLevel=0u,uint8 InNumMipLevels=1u,EPixelFormat InFormat=PF_Unknown)
```

AST · строки 5670–5677

```
5671 Инициализирует — : Format(InFormat) , MipLevel(InMipLevel) , NumMipLevels(InNumMipLevels) , SRGBOverride(SRGBO_Default) , FirstArraySlice(0) , NumArraySlices(0)
5677 Пустое тело функции.
```

<a id="sym-1517385"></a>

## FRHITextureSRVCreateInfo::FRHITextureSRVCreateInfo

Source/Runtime/RHI/Public/RHIResources.h, строка 5679 · function

```
FRHITextureSRVCreateInfo::FRHITextureSRVCreateInfo(uint8 InMipLevel,uint8 InNumMipLevels,uint16 InFirstArraySlice,uint16 InNumArraySlices,EPixelFormat InFormat=PF_Unknown)
```

AST · строки 5679–5686

```
5680 Инициализирует — : Format(InFormat) , MipLevel(InMipLevel) , NumMipLevels(InNumMipLevels) , SRGBOverride(SRGBO_Default) , FirstArraySlice(InFirstArraySlice) , NumArraySlices(InNumArraySlices)
5686 Пустое тело функции.
```

<a id="sym-1517386"></a>

## FRHITextureSRVCreateInfo::operator ==

Source/Runtime/RHI/Public/RHIResources.h, строка 5712 · function

```
bool FRHITextureSRVCreateInfo::operator ==(const FRHITextureSRVCreateInfo & Other) const
```

AST · строки 5712–5723

```
5714 Возвращает ( Format == Other.Format && MipLevel == Other.MipLevel && NumMipLevels == Other.NumMipLevels && SRGBOverride == Other.SRGBOverride && FirstArraySlice == Other.FirstArraySlice && NumArraySlices == Other.NumArraySlices && MetaData == Other.MetaData && DimensionOverride == Other.DimensionOverride)
```

<a id="sym-1517387"></a>

## FRHITextureSRVCreateInfo::operator !=

Source/Runtime/RHI/Public/RHIResources.h, строка 5725 · function

```
bool FRHITextureSRVCreateInfo::operator !=(const FRHITextureSRVCreateInfo & Other) const
```

AST · строки 5725–5728

```
5727 Возвращает !(*this == Other)
```

<a id="sym-1517388"></a>

## GetTypeHash

Source/Runtime/RHI/Public/RHIResources.h, строка 5730 · function

```
uint32 GetTypeHash(const FRHITextureSRVCreateInfo & Info)
```

AST · строки 5730–5737

```
5732 Объявляет — uint32 Hash = uint32(Info.Format) | uint32(Info.MipLevel) << 8 | uint32(Info.NumMipLevels) << 16 | uint32(Info.SRGBOverride) << 24;
5733 Записывает в Hash значение HashCombine(Hash, uint32(Info.FirstArraySlice) | uint32(Info.NumArraySlices) << 16)
5734 Записывает в Hash значение HashCombine(Hash, Info.DimensionOverride.IsSet() ? uint32(*Info.DimensionOverride) : MAX_uint32)
5735 Записывает в Hash значение HashCombine(Hash, uint32(Info.MetaData))
5736 Возвращает Hash
```

<a id="sym-1517389"></a>

## FRHITextureSRVCreateInfo::CheckValidity

Source/Runtime/RHI/Public/RHIResources.h, строка 5740 · function

```
bool FRHITextureSRVCreateInfo::CheckValidity(const FRHITextureDesc & TextureDesc,const FRHITextureSRVCreateInfo & TextureSRVDesc,const TCHAR * TextureName)
```

Возвращает результат FRHITextureSRVCreateInfo::Validate с аргументами TextureDesc, TextureSRVDesc, TextureName, /* bFatal = */ true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 5740–5743

```
5742 Возвращает FRHITextureSRVCreateInfo::Validate(TextureDesc, TextureSRVDesc, TextureName, /* bFatal = */ true)
```

<a id="sym-1517390"></a>

## FRHITextureSRVCreateInfo::Validate

Source/Runtime/RHI/Public/RHIResources.h, строка 5746 · prototype

```
bool FRHITextureSRVCreateInfo::Validate(const FRHITextureDesc & TextureDesc,const FRHITextureSRVCreateInfo & TextureSRVDesc,const TCHAR * TextureName,bool bFatal)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513976)

<a id="sym-1517391"></a>

## FRHITextureUAVCreateInfo::FRHITextureUAVCreateInfo

Source/Runtime/RHI/Public/RHIResources.h, строка 5752 · prototype

```
FRHITextureUAVCreateInfo::FRHITextureUAVCreateInfo()
```

Явное объявление · строки 5752–5752

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1517392"></a>

## FRHITextureUAVCreateInfo::FRHITextureUAVCreateInfo

Source/Runtime/RHI/Public/RHIResources.h, строка 5754 · function

```
FRHITextureUAVCreateInfo::FRHITextureUAVCreateInfo(uint8 InMipLevel,EPixelFormat InFormat=PF_Unknown,uint16 InFirstArraySlice=0,uint16 InNumArraySlices=0)
```

AST · строки 5754–5759

```
5755 Инициализирует — : Format(InFormat) , MipLevel(InMipLevel) , FirstArraySlice(InFirstArraySlice) , NumArraySlices(InNumArraySlices)
5759 Пустое тело функции.
```

<a id="sym-1517393"></a>

## FRHITextureUAVCreateInfo::FRHITextureUAVCreateInfo

Source/Runtime/RHI/Public/RHIResources.h, строка 5761 · function

```
FRHITextureUAVCreateInfo::FRHITextureUAVCreateInfo(ERHITextureMetaDataAccess InMetaData)
```

AST · строки 5761–5763

```
5762 Инициализирует — : MetaData(InMetaData)
5763 Пустое тело функции.
```

<a id="sym-1517394"></a>

## FRHITextureUAVCreateInfo::operator ==

Source/Runtime/RHI/Public/RHIResources.h, строка 5765 · function

```
bool FRHITextureUAVCreateInfo::operator ==(const FRHITextureUAVCreateInfo & Other) const
```

AST · строки 5765–5770

```
5767 Возвращает Format == Other.Format && MipLevel == Other.MipLevel && MetaData == Other.MetaData && FirstArraySlice == Other.FirstArraySlice && NumArraySlices == Other.NumArraySlices && DimensionOverride == Other.DimensionOverride
```

<a id="sym-1517395"></a>

## FRHITextureUAVCreateInfo::operator !=

Source/Runtime/RHI/Public/RHIResources.h, строка 5772 · function

```
bool FRHITextureUAVCreateInfo::operator !=(const FRHITextureUAVCreateInfo & Other) const
```

AST · строки 5772–5775

```
5774 Возвращает !(*this == Other)
```

<a id="sym-1517396"></a>

## GetTypeHash

Source/Runtime/RHI/Public/RHIResources.h, строка 5777 · function

```
uint32 GetTypeHash(const FRHITextureUAVCreateInfo & Info)
```

AST · строки 5777–5783

```
5779 Объявляет — uint32 Hash = uint32(Info.Format) | uint32(Info.MipLevel) << 8 | uint32(Info.FirstArraySlice) << 16;
5780 Записывает в Hash значение HashCombine(Hash, Info.DimensionOverride.IsSet() ? uint32(*Info.DimensionOverride) : MAX_uint32)
5781 Записывает в Hash значение HashCombine(Hash, uint32(Info.NumArraySlices) | uint32(Info.MetaData) << 16)
5782 Возвращает Hash
```

<a id="sym-1517397"></a>

## FRHIBufferSRVCreateInfo::FRHIBufferSRVCreateInfo

Source/Runtime/RHI/Public/RHIResources.h, строка 5800 · prototype

```
FRHIBufferSRVCreateInfo::FRHIBufferSRVCreateInfo()
```

Явное объявление · строки 5800–5800

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1517398"></a>

## FRHIBufferSRVCreateInfo::FRHIBufferSRVCreateInfo

Source/Runtime/RHI/Public/RHIResources.h, строка 5802 · function

```
FRHIBufferSRVCreateInfo::FRHIBufferSRVCreateInfo(EPixelFormat InFormat)
```

AST · строки 5802–5804

```
5803 Инициализирует — : Format(InFormat)
5804 Пустое тело функции.
```

<a id="sym-1517399"></a>

## FRHIBufferSRVCreateInfo::FRHIBufferSRVCreateInfo

Source/Runtime/RHI/Public/RHIResources.h, строка 5806 · function

```
FRHIBufferSRVCreateInfo::FRHIBufferSRVCreateInfo(uint32 InStartOffsetBytes,uint32 InNumElements)
```

AST · строки 5806–5809

```
5807 Инициализирует — : StartOffsetBytes(InStartOffsetBytes) , NumElements(InNumElements)
5809 Пустое тело функции.
```

<a id="sym-1517400"></a>

## FRHIBufferSRVCreateInfo::FRHIBufferSRVCreateInfo

Source/Runtime/RHI/Public/RHIResources.h, строка 5811 · function

```
FRHIBufferSRVCreateInfo::FRHIBufferSRVCreateInfo(FRHIRayTracingScene * InRayTracingScene,uint32 InStartOffsetBytes)
```

AST · строки 5811–5814

```
5812 Инициализирует — : StartOffsetBytes(InStartOffsetBytes) , RayTracingScene(InRayTracingScene)
5814 Пустое тело функции.
```

<a id="sym-1517401"></a>

## FRHIBufferSRVCreateInfo::operator ==

Source/Runtime/RHI/Public/RHIResources.h, строка 5816 · function

```
bool FRHIBufferSRVCreateInfo::operator ==(const FRHIBufferSRVCreateInfo & Other) const
```

AST · строки 5816–5822

```
5818 Возвращает Format == Other.Format && StartOffsetBytes == Other.StartOffsetBytes && NumElements == Other.NumElements && RayTracingScene == Other.RayTracingScene
```

<a id="sym-1517402"></a>

## FRHIBufferSRVCreateInfo::operator !=

Source/Runtime/RHI/Public/RHIResources.h, строка 5824 · function

```
bool FRHIBufferSRVCreateInfo::operator !=(const FRHIBufferSRVCreateInfo & Other) const
```

AST · строки 5824–5827

```
5826 Возвращает !(*this == Other)
```

<a id="sym-1517403"></a>

## GetTypeHash

Source/Runtime/RHI/Public/RHIResources.h, строка 5829 · function

```
uint32 GetTypeHash(const FRHIBufferSRVCreateInfo & Desc)
```

AST · строки 5829–5837

```
5831 Возвращает HashCombine( HashCombine( HashCombine(GetTypeHash(Desc.Format), GetTypeHash(Desc.StartOffsetBytes)), GetTypeHash(Desc.NumElements)), GetTypeHash(Desc.RayTracingScene) )
```

<a id="sym-1517404"></a>

## FRHIBufferUAVCreateInfo::FRHIBufferUAVCreateInfo

Source/Runtime/RHI/Public/RHIResources.h, строка 5854 · prototype

```
FRHIBufferUAVCreateInfo::FRHIBufferUAVCreateInfo()
```

Явное объявление · строки 5854–5854

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1517405"></a>

## FRHIBufferUAVCreateInfo::FRHIBufferUAVCreateInfo

Source/Runtime/RHI/Public/RHIResources.h, строка 5856 · function

```
FRHIBufferUAVCreateInfo::FRHIBufferUAVCreateInfo(EPixelFormat InFormat)
```

AST · строки 5856–5858

```
5857 Инициализирует — : Format(InFormat)
5858 Пустое тело функции.
```

<a id="sym-1517406"></a>

## FRHIBufferUAVCreateInfo::operator ==

Source/Runtime/RHI/Public/RHIResources.h, строка 5860 · function

```
bool FRHIBufferUAVCreateInfo::operator ==(const FRHIBufferUAVCreateInfo & Other) const
```

AST · строки 5860–5863

```
5862 Возвращает Format == Other.Format && bSupportsAtomicCounter == Other.bSupportsAtomicCounter && bSupportsAppendBuffer == Other.bSupportsAppendBuffer
```

<a id="sym-1517407"></a>

## FRHIBufferUAVCreateInfo::operator !=

Source/Runtime/RHI/Public/RHIResources.h, строка 5865 · function

```
bool FRHIBufferUAVCreateInfo::operator !=(const FRHIBufferUAVCreateInfo & Other) const
```

AST · строки 5865–5868

```
5867 Возвращает !(*this == Other)
```

<a id="sym-1517408"></a>

## GetTypeHash

Source/Runtime/RHI/Public/RHIResources.h, строка 5870 · function

```
uint32 GetTypeHash(const FRHIBufferUAVCreateInfo & Info)
```

AST · строки 5870–5873

```
5872 Возвращает uint32(Info.Format) | uint32(Info.bSupportsAtomicCounter) << 8 | uint32(Info.bSupportsAppendBuffer) << 16
```

<a id="sym-1517409"></a>

## FRHITextureViewCache::GetOrCreateUAV

Source/Runtime/RHI/Public/RHIResources.h, строка 5887 · prototype

```
FRHIUnorderedAccessView * FRHITextureViewCache::GetOrCreateUAV(FRHICommandListBase & RHICmdList,FRHITexture * Texture,const FRHITextureUAVCreateInfo & CreateInfo)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513983)

Комментарий исходника

```
Finds a UAV matching the descriptor in the cache or creates a new one and updates the cache.
```

<a id="sym-1517410"></a>

## FRHITextureViewCache::GetOrCreateSRV

Source/Runtime/RHI/Public/RHIResources.h, строка 5890 · prototype

```
FRHIShaderResourceView * FRHITextureViewCache::GetOrCreateSRV(FRHICommandListBase & RHICmdList,FRHITexture * Texture,const FRHITextureSRVCreateInfo & CreateInfo)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513982)

Комментарий исходника

```
Finds a SRV matching the descriptor in the cache or creates a new one and updates the cache.
```

<a id="sym-1517411"></a>

## FRHITextureViewCache::SetDebugName

Source/Runtime/RHI/Public/RHIResources.h, строка 5894 · prototype

```
void FRHITextureViewCache::SetDebugName(FRHICommandListBase & RHICmdList,const TCHAR * DebugName)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1514.md#sym-1513986) · [вариант 2](symbols-1518.md#sym-1517412)

<a id="sym-1517412"></a>

## FRHITextureViewCache::SetDebugName

Source/Runtime/RHI/Public/RHIResources.h, строка 5896 · function

```
void FRHITextureViewCache::SetDebugName(FRHICommandListBase & RHICmdList,const TCHAR * DebugName)
```

Внешние ветви препроцессора по исходному тексту

```
#if RHI_USE_RESOURCE_DEBUG_NAME → #else
```

AST · строки 5896–5896

```
5896 Пустое тело функции.
```

<a id="sym-1517413"></a>

## FRHIBufferViewCache::GetOrCreateUAV

Source/Runtime/RHI/Public/RHIResources.h, строка 5908 · prototype

```
FRHIUnorderedAccessView * FRHIBufferViewCache::GetOrCreateUAV(FRHICommandListBase & RHICmdList,FRHIBuffer * Buffer,const FRHIBufferUAVCreateInfo & CreateInfo)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513985)

Комментарий исходника

```
Finds a UAV matching the descriptor in the cache or creates a new one and updates the cache.
```

<a id="sym-1517414"></a>

## FRHIBufferViewCache::GetOrCreateSRV

Source/Runtime/RHI/Public/RHIResources.h, строка 5911 · prototype

```
FRHIShaderResourceView * FRHIBufferViewCache::GetOrCreateSRV(FRHICommandListBase & RHICmdList,FRHIBuffer * Buffer,const FRHIBufferSRVCreateInfo & CreateInfo)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513984)

Комментарий исходника

```
Finds a SRV matching the descriptor in the cache or creates a new one and updates the cache.
```

<a id="sym-1517415"></a>

## FRHIBufferViewCache::SetDebugName

Source/Runtime/RHI/Public/RHIResources.h, строка 5915 · prototype

```
void FRHIBufferViewCache::SetDebugName(FRHICommandListBase & RHICmdList,const TCHAR * DebugName)
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-1514.md#sym-1513987) · [вариант 2](symbols-1518.md#sym-1517416)

<a id="sym-1517416"></a>

## FRHIBufferViewCache::SetDebugName

Source/Runtime/RHI/Public/RHIResources.h, строка 5917 · function

```
void FRHIBufferViewCache::SetDebugName(FRHICommandListBase & RHICmdList,const TCHAR * DebugName)
```

Внешние ветви препроцессора по исходному тексту

```
#if RHI_USE_RESOURCE_DEBUG_NAME → #else
```

AST · строки 5917–5917

```
5917 Пустое тело функции.
```

<a id="sym-1517417"></a>

## FRHIBufferViewCache::NumItems

Source/Runtime/RHI/Public/RHIResources.h, строка 5919 · function

```
int32 FRHIBufferViewCache::NumItems() const
```

AST · строки 5919–5922

```
5921 Возвращает UAVs.Num() + SRVs.Num()
```

<a id="sym-1517418"></a>

## FRHIUniformBufferShaderBindingLayout::FRHIUniformBufferShaderBindingLayout

Source/Runtime/RHI/Public/RHIShaderBindingLayout.h, строка 29 · function

```
FRHIUniformBufferShaderBindingLayout::FRHIUniformBufferShaderBindingLayout()
```

AST · строки 29–29

```
29 Инициализирует — : Flags(0)
29 Пустое тело функции.
```

<a id="sym-1517419"></a>

## GetTypeHash

Source/Runtime/RHI/Public/RHIShaderBindingLayout.h, строка 31 · function

```
uint32 GetTypeHash(const FRHIUniformBufferShaderBindingLayout & Entry)
```

AST · строки 31–36

```
33 Объявляет — uint32 Hash = GetTypeHash(Entry.LayoutName);
34 Записывает в Hash значение HashCombineFast(Hash, GetTypeHash(Entry.Flags))
35 Возвращает Hash
```

<a id="sym-1517420"></a>

## FRHIUniformBufferShaderBindingLayout::operator ==

Source/Runtime/RHI/Public/RHIShaderBindingLayout.h, строка 38 · function

```
bool FRHIUniformBufferShaderBindingLayout::operator ==(const FRHIUniformBufferShaderBindingLayout & Other) const
```

AST · строки 38–42

```
40 Возвращает LayoutName == Other.LayoutName && Flags == Other.Flags
```

<a id="sym-1517421"></a>

## operator <<

Source/Runtime/RHI/Public/RHIShaderBindingLayout.h, строка 44 · function

```
FArchive & operator <<(FArchive & Ar,FRHIUniformBufferShaderBindingLayout & F)
```

Границы Ctags · строки 44–49

```
46 Операция — Ar << F.LayoutName
47 Операция — Ar << F.Flags
48 Возвращает Ar
```

<a id="sym-1517422"></a>

## FRHIShaderBindingLayout::FRHIShaderBindingLayout

Source/Runtime/RHI/Public/RHIShaderBindingLayout.h, строка 80 · prototype

```
FRHIShaderBindingLayout::FRHIShaderBindingLayout()
```

Явное объявление · строки 80–80

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1517423"></a>

## FRHIShaderBindingLayout::FRHIShaderBindingLayout

Source/Runtime/RHI/Public/RHIShaderBindingLayout.h, строка 82 · function

```
FRHIShaderBindingLayout::FRHIShaderBindingLayout(EShaderBindingLayoutFlags InFlags,TConstArrayView<FRHIUniformBufferShaderBindingLayout> InUniformBufferEntries)
```

AST · строки 82–92

```
82 Инициализирует — : Flags(InFlags)
84 Записывает в NumUniformBufferEntries значение InUniformBufferEntries.Num()
85 Вызывает check(NumUniformBufferEntries < MaxUniformBufferEntries)
86 Цикл — for (uint32 Index = 0; Index < NumUniformBufferEntries; ++Index)
88   Записывает в UniformBufferEntries[Index] значение InUniformBufferEntries[Index]
91 Вызывает ComputeHash()
```

<a id="sym-1517424"></a>

## FRHIShaderBindingLayout::GetHash

Source/Runtime/RHI/Public/RHIShaderBindingLayout.h, строка 94 · function

```
uint32 FRHIShaderBindingLayout::GetHash() const
```

AST · строки 94–94

```
94 Возвращает Hash
```

<a id="sym-1517425"></a>

## FRHIShaderBindingLayout::GetFlags

Source/Runtime/RHI/Public/RHIShaderBindingLayout.h, строка 95 · function

```
EShaderBindingLayoutFlags FRHIShaderBindingLayout::GetFlags() const
```

AST · строки 95–95

```
95 Возвращает Flags
```

<a id="sym-1517426"></a>

## FRHIShaderBindingLayout::GetNumUniformBufferEntries

Source/Runtime/RHI/Public/RHIShaderBindingLayout.h, строка 96 · function

```
uint32 FRHIShaderBindingLayout::GetNumUniformBufferEntries() const
```

AST · строки 96–96

```
96 Возвращает NumUniformBufferEntries
```

<a id="sym-1517427"></a>

## FRHIShaderBindingLayout::GetUniformBufferEntry

Source/Runtime/RHI/Public/RHIShaderBindingLayout.h, строка 97 · function

```
const FRHIUniformBufferShaderBindingLayout & FRHIShaderBindingLayout::GetUniformBufferEntry(uint32 Index) const
```

Границы Ctags · строки 97–97

```
97 Вызывает check(Index < NumUniformBufferEntries)
97 Возвращает UniformBufferEntries[Index]
```

<a id="sym-1517428"></a>

## FRHIShaderBindingLayout::FindEntry

Source/Runtime/RHI/Public/RHIShaderBindingLayout.h, строка 99 · function

```
const FRHIUniformBufferShaderBindingLayout * FRHIShaderBindingLayout::FindEntry(const FString & LayoutName) const
```

AST · строки 99–110

```
101 Перебор — for (const FRHIUniformBufferShaderBindingLayout& Entry : UniformBufferEntries)
103   Если (Entry.LayoutName == LayoutName)
105     Возвращает &Entry
109 Возвращает nullptr
```

<a id="sym-1517429"></a>

## GetTypeHash

Source/Runtime/RHI/Public/RHIShaderBindingLayout.h, строка 112 · function

```
uint32 GetTypeHash(const FRHIShaderBindingLayout & Desc)
```

AST · строки 112–115

```
114 Возвращает Desc.Hash
```

<a id="sym-1517430"></a>

## FRHIShaderBindingLayout::operator ==

Source/Runtime/RHI/Public/RHIShaderBindingLayout.h, строка 117 · function

```
bool FRHIShaderBindingLayout::operator ==(const FRHIShaderBindingLayout & Other) const
```

AST · строки 117–123

```
119 Возвращает Hash == Other.Hash && Flags == Other.Flags && NumUniformBufferEntries == Other.NumUniformBufferEntries && UniformBufferEntries == Other.UniformBufferEntries
```

<a id="sym-1517431"></a>

## operator <<

Source/Runtime/RHI/Public/RHIShaderBindingLayout.h, строка 125 · function

```
FArchive & operator <<(FArchive & Ar,FRHIShaderBindingLayout & F)
```

Границы Ctags · строки 125–132

```
127 Операция — Ar << F.Hash
128 Операция — Ar << F.Flags
129 Операция — Ar << F.NumUniformBufferEntries
130 Операция — Ar << F.UniformBufferEntries
131 Возвращает Ar
```

<a id="sym-1517432"></a>

## FRHIShaderBindingLayout::ComputeHash

Source/Runtime/RHI/Public/RHIShaderBindingLayout.h, строка 136 · function

```
void FRHIShaderBindingLayout::ComputeHash()
```

AST · строки 136–141

```
138 Записывает в Hash значение HashCombineFast(Hash, GetTypeHash(Flags))
139 Записывает в Hash значение HashCombineFast(Hash, GetTypeHash(NumUniformBufferEntries))
140 Записывает в Hash значение HashCombineFast(Hash, GetTypeHash(UniformBufferEntries))
```

<a id="sym-1517433"></a>

## ShaderFormatNameToShaderPlatform

Source/Runtime/RHI/Public/RHIShaderFormatDefinitions.inl, строка 41 · function

```
EShaderPlatform ShaderFormatNameToShaderPlatform(FName ShaderFormat)
```

AST · строки 41–82

```
43 Если (ShaderFormat == NAME_PCD3D_SM6)
43   Возвращает SP_PCD3D_SM6
44 Если (ShaderFormat == NAME_PCD3D_SM5)
44   Возвращает SP_PCD3D_SM5
45 Если (ShaderFormat == NAME_PCD3D_ES3_1)
45   Возвращает SP_PCD3D_ES3_1
47 Если (ShaderFormat == NAME_GLSL_150_ES31)
47   Возвращает SP_OPENGL_PCES3_1
48 Если (ShaderFormat == NAME_GLSL_ES3_1_ANDROID)
48   Возвращает SP_OPENGL_ES3_1_ANDROID
50 Если (ShaderFormat == NAME_SF_METAL_ES3_1_IOS)
50   Возвращает SP_METAL_ES3_1_IOS
51 Если (ShaderFormat == NAME_SF_METAL_ES3_1_IOS_DEPRECATED)
51   Возвращает SP_METAL_ES3_1_IOS
52 Если (ShaderFormat == NAME_SF_METAL_SM5_IOS)
52   Возвращает SP_METAL_SM5_IOS
53 Если (ShaderFormat == NAME_SF_METAL_SM5_IOS_DEPRECATED)
53   Возвращает SP_METAL_SM5_IOS
54 Если (ShaderFormat == NAME_SF_METAL_SM6_IOS)
54   Возвращает SP_METAL_SM6_IOS
55 Если (ShaderFormat == NAME_SF_METAL_ES3_1_TVOS)
55   Возвращает SP_METAL_ES3_1_TVOS
56 Если (ShaderFormat == NAME_SF_METAL_ES3_1_TVOS_DEPRECATED)
56   Возвращает SP_METAL_ES3_1_TVOS
57 Если (ShaderFormat == NAME_SF_METAL_SM5_TVOS)
57   Возвращает SP_METAL_SM5_TVOS
58 Если (ShaderFormat == NAME_SF_METAL_SM5_TVOS_DEPRECATED)
58   Возвращает SP_METAL_SM5_TVOS
59 Если (ShaderFormat == NAME_SF_METAL_SM5)
59   Возвращает SP_METAL_SM5
60 Если (ShaderFormat == NAME_SF_METAL_SM6)
60   Возвращает SP_METAL_SM6
61 Если (ShaderFormat == NAME_SF_METAL_SIM)
61   Возвращает SP_METAL_SIM
62 Если (ShaderFormat == NAME_SF_METAL_ES3_1)
62   Возвращает SP_METAL_ES3_1
63 Если (ShaderFormat == NAME_SF_METAL_MRT_MAC_DEPRECATED)
63   Возвращает SP_METAL_ES3_1
65 Если (ShaderFormat == NAME_VULKAN_ES3_1_ANDROID)
65   Возвращает SP_VULKAN_ES3_1_ANDROID
66 Если (ShaderFormat == NAME_VULKAN_ES3_1)
66   Возвращает SP_VULKAN_PCES3_1
67 Если (ShaderFormat == NAME_VULKAN_SM5)
67   Возвращает SP_VULKAN_SM5
68 Если (ShaderFormat == NAME_VULKAN_SM6)
68   Возвращает SP_VULKAN_SM6
69 Если (ShaderFormat == NAME_VULKAN_SM5_ANDROID)
69   Возвращает SP_VULKAN_SM5_ANDROID
71 Объявляет — const FStaticShaderPlatformNames& StaticNames = FStaticShaderPlatformNames::Get();
73 Цикл — for (int32 StaticPlatform = SP_StaticPlatform_First; StaticPlatform <= SP_StaticPlatform_Last; ++StaticPlatform)
75   Если (ShaderFormat == StaticNames.GetShaderFormat(EShaderPlatform(StaticPlatform)))
77     Возвращает EShaderPlatform(StaticPlatform)
81 Возвращает SP_NumPlatforms
```

<a id="sym-1517434"></a>

## FRHIShaderLibrary::FRHIShaderLibrary

Source/Runtime/RHI/Public/RHIShaderLibrary.h, строка 17 · function

```
FRHIShaderLibrary::FRHIShaderLibrary(EShaderPlatform InPlatform,FString const & InName)
```

AST · строки 17–17

```
17 Инициализирует — : FRHIResource(RRT_ShaderLibrary), Platform(InPlatform), LibraryName(InName), LibraryId(GetTypeHash(InName))
17 Пустое тело функции.
```

<a id="sym-1517435"></a>

## FRHIShaderLibrary::~FRHIShaderLibrary

Source/Runtime/RHI/Public/RHIShaderLibrary.h, строка 18 · prototype

```
FRHIShaderLibrary::~FRHIShaderLibrary()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1517436"></a>

## FRHIShaderLibrary::GetPlatform

Source/Runtime/RHI/Public/RHIShaderLibrary.h, строка 20 · function

```
EShaderPlatform FRHIShaderLibrary::GetPlatform(void) const
```

AST · строки 20–20

```
20 Возвращает Platform
```

<a id="sym-1517437"></a>

## FRHIShaderLibrary::GetName

Source/Runtime/RHI/Public/RHIShaderLibrary.h, строка 21 · function

```
const FString & FRHIShaderLibrary::GetName(void) const
```

Границы Ctags · строки 21–21

```
21 Возвращает LibraryName
```

<a id="sym-1517438"></a>

## FRHIShaderLibrary::GetId

Source/Runtime/RHI/Public/RHIShaderLibrary.h, строка 22 · function

```
uint32 FRHIShaderLibrary::GetId(void) const
```

AST · строки 22–22

```
22 Возвращает LibraryId
```

<a id="sym-1517439"></a>

## FRHIShaderLibrary::IsNativeLibrary

Source/Runtime/RHI/Public/RHIShaderLibrary.h, строка 24 · prototype

```
bool FRHIShaderLibrary::IsNativeLibrary() const
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1517440"></a>

## FRHIShaderLibrary::GetNumShaderMaps

Source/Runtime/RHI/Public/RHIShaderLibrary.h, строка 25 · prototype

```
int32 FRHIShaderLibrary::GetNumShaderMaps() const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1517441"></a>

## FRHIShaderLibrary::GetNumShaders

Source/Runtime/RHI/Public/RHIShaderLibrary.h, строка 26 · prototype

```
int32 FRHIShaderLibrary::GetNumShaders() const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1517442"></a>

## FRHIShaderLibrary::GetNumShadersForShaderMap

Source/Runtime/RHI/Public/RHIShaderLibrary.h, строка 27 · prototype

```
int32 FRHIShaderLibrary::GetNumShadersForShaderMap(int32 ShaderMapIndex) const
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1517443"></a>

## FRHIShaderLibrary::GetShaderIndex

Source/Runtime/RHI/Public/RHIShaderLibrary.h, строка 28 · prototype

```
int32 FRHIShaderLibrary::GetShaderIndex(int32 ShaderMapIndex,int32 i) const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1517444"></a>

## FRHIShaderLibrary::GetAllShaderIndices

Source/Runtime/RHI/Public/RHIShaderLibrary.h, строка 29 · function

```
void FRHIShaderLibrary::GetAllShaderIndices(int32 ShaderMapIndex,TArray<int32> & ShaderIndices) const
```

AST · строки 29–29

```
29 Пустое тело функции.
```

<a id="sym-1517445"></a>

## FRHIShaderLibrary::GetSizeBytes

Source/Runtime/RHI/Public/RHIShaderLibrary.h, строка 30 · prototype

```
uint32 FRHIShaderLibrary::GetSizeBytes() const
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1517446"></a>

## FRHIShaderLibrary::GetShaderHash

Source/Runtime/RHI/Public/RHIShaderLibrary.h, строка 31 · prototype

```
FShaderHash FRHIShaderLibrary::GetShaderHash(int32 ShaderMapIndex,int32 ShaderIndex)
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1517447"></a>

## FRHIShaderLibrary::GetShaderMapHash

Source/Runtime/RHI/Public/RHIShaderLibrary.h, строка 32 · prototype

```
FShaderHash FRHIShaderLibrary::GetShaderMapHash(int32 ShaderMapIndex) const
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1517448"></a>

## FRHIShaderLibrary::FindShaderMapIndex

Source/Runtime/RHI/Public/RHIShaderLibrary.h, строка 33 · prototype

```
int32 FRHIShaderLibrary::FindShaderMapIndex(const FShaderHash & Hash)
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1517449"></a>

## FRHIShaderLibrary::FindShaderIndex

Source/Runtime/RHI/Public/RHIShaderLibrary.h, строка 34 · prototype

```
int32 FRHIShaderLibrary::FindShaderIndex(const FShaderHash & Hash)
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1517450"></a>

## FRHIShaderLibrary::GetShaderSizeBytes

Source/Runtime/RHI/Public/RHIShaderLibrary.h, строка 35 · function

```
uint32 FRHIShaderLibrary::GetShaderSizeBytes(int32 ShaderIndex) const
```

AST · строки 35–35

```
35 Возвращает 0
```

<a id="sym-1517451"></a>

## FRHIShaderLibrary::IsPreloading

Source/Runtime/RHI/Public/RHIShaderLibrary.h, строка 36 · function

```
bool FRHIShaderLibrary::IsPreloading(int32 ShaderIndex,FGraphEventArray & OutCompletionEvents)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 36–36

```
36 Возвращает false
```

<a id="sym-1517452"></a>

## FRHIShaderLibrary::ResolveShaderMap

Source/Runtime/RHI/Public/RHIShaderLibrary.h, строка 37 · function

```
bool FRHIShaderLibrary::ResolveShaderMap(int32 ShaderMapIndex,FCoreDelegates::FIoChunkIdResolvedFunc IoChunkIdResolvedFunc) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 37–37

```
37 Возвращает false
```

<a id="sym-1517453"></a>

## FRHIShaderLibrary::PreloadShader

Source/Runtime/RHI/Public/RHIShaderLibrary.h, строка 38 · function

```
bool FRHIShaderLibrary::PreloadShader(int32 ShaderIndex,FGraphEventArray & OutCompletionEvents)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 38–38

```
38 Возвращает false
```

<a id="sym-1517454"></a>

## FRHIShaderLibrary::PreloadShaderMap

Source/Runtime/RHI/Public/RHIShaderLibrary.h, строка 39 · function

```
bool FRHIShaderLibrary::PreloadShaderMap(int32 ShaderMapIndex,FGraphEventArray & OutCompletionEvents)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 39–39

```
39 Возвращает false
```

<a id="sym-1517455"></a>

## FRHIShaderLibrary::PreloadShaderMap

Source/Runtime/RHI/Public/RHIShaderLibrary.h, строка 40 · function

```
bool FRHIShaderLibrary::PreloadShaderMap(int32 ShaderMapIndex,FCoreDelegates::FAttachShaderReadRequestFunc AttachShaderReadRequestFunc)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 40–40

```
40 Возвращает false
```

<a id="sym-1517456"></a>

## FRHIShaderLibrary::ReleasePreloadedShader

Source/Runtime/RHI/Public/RHIShaderLibrary.h, строка 41 · function

```
void FRHIShaderLibrary::ReleasePreloadedShader(int32 ShaderIndex)
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-1517457"></a>

## FRHIShaderLibrary::IsShaderMapResolved

Source/Runtime/RHI/Public/RHIShaderLibrary.h, строка 50 · function

```
bool FRHIShaderLibrary::IsShaderMapResolved(int32 ShaderMapIndex) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 50–50

```
50 Возвращает true
```

<a id="sym-1517458"></a>

## FRHIShaderLibrary::AddRefPreloadedShaderGroup

Source/Runtime/RHI/Public/RHIShaderLibrary.h, строка 52 · function

```
void FRHIShaderLibrary::AddRefPreloadedShaderGroup(int32 ShaderGroupIndex)
```

AST · строки 52–52

```
52 Пустое тело функции.
```

<a id="sym-1517459"></a>

## FRHIShaderLibrary::ReleasePreloadedShaderGroup

Source/Runtime/RHI/Public/RHIShaderLibrary.h, строка 53 · function

```
void FRHIShaderLibrary::ReleasePreloadedShaderGroup(int32 ShaderGroupIndex)
```

AST · строки 53–53

```
53 Пустое тело функции.
```

<a id="sym-1517460"></a>

## FRHIShaderLibrary::GetGroupIndexForShader

Source/Runtime/RHI/Public/RHIShaderLibrary.h, строка 54 · function

```
int32 FRHIShaderLibrary::GetGroupIndexForShader(int32 ShaderIndex) const
```

AST · строки 54–54

```
54 Возвращает INDEX_NONE
```

<a id="sym-1517461"></a>

## FRHIShaderLibrary::GetLibraryId

Source/Runtime/RHI/Public/RHIShaderLibrary.h, строка 55 · function

```
int32 FRHIShaderLibrary::GetLibraryId()
```

AST · строки 55–55

```
55 Возвращает LibraryId
```

<a id="sym-1517462"></a>

## FRHIShaderLibrary::CreateShader

Source/Runtime/RHI/Public/RHIShaderLibrary.h, строка 57 · function

```
TRefCountPtr<FRHIShader> FRHIShaderLibrary::CreateShader(int32 ShaderIndex,bool bRequired=true)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 57–57

```
57 Возвращает nullptr
```

<a id="sym-1517463"></a>

## FRHIShaderLibrary::Teardown

Source/Runtime/RHI/Public/RHIShaderLibrary.h, строка 58 · function

```
void FRHIShaderLibrary::Teardown()
```

AST · строки 58–58

```
58 Пустое тело функции.
```

<a id="sym-1517464"></a>

## FRHIShaderLibrary::OnCloseShaderCode

Source/Runtime/RHI/Public/RHIShaderLibrary.h, строка 61 · function

```
void FRHIShaderLibrary::OnCloseShaderCode()
```

AST · строки 61–61

```
61 Пустое тело функции.
```

<a id="sym-1517465"></a>

## FRHIShaderParameter::FRHIShaderParameter

Source/Runtime/RHI/Public/RHIShaderParameters.h, строка 18 · function

```
FRHIShaderParameter::FRHIShaderParameter(uint16 InBufferIndex,uint16 InBaseIndex,uint16 InByteOffset,uint16 InByteSize)
```

AST · строки 18–24

```
19 Инициализирует — : BufferIndex(InBufferIndex) , BaseIndex(InBaseIndex) , ByteOffset(InByteOffset) , ByteSize(InByteSize)
23 Пустое тело функции.
```

<a id="sym-1517466"></a>

## FRHIShaderParameterResource::FRHIShaderParameterResource

Source/Runtime/RHI/Public/RHIShaderParameters.h, строка 45 · prototype

```
FRHIShaderParameterResource::FRHIShaderParameterResource()
```

Явное объявление · строки 45–45

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1517467"></a>

## FRHIShaderParameterResource::FRHIShaderParameterResource

Source/Runtime/RHI/Public/RHIShaderParameters.h, строка 46 · function

```
FRHIShaderParameterResource::FRHIShaderParameterResource(EType InType,FRHIResource * InResource,uint16 InIndex)
```

AST · строки 46–51

```
47 Инициализирует — : Resource(InResource) , Index(InIndex) , Type(InType)
50 Пустое тело функции.
```

<a id="sym-1517468"></a>

## FRHIShaderParameterResource::FRHIShaderParameterResource

Source/Runtime/RHI/Public/RHIShaderParameters.h, строка 52 · function

```
FRHIShaderParameterResource::FRHIShaderParameterResource(FRHITexture * InTexture,uint16 InIndex)
```

AST · строки 52–55

```
53 Инициализирует — : FRHIShaderParameterResource(FRHIShaderParameterResource::EType::Texture, InTexture, InIndex)
54 Пустое тело функции.
```

<a id="sym-1517469"></a>

## FRHIShaderParameterResource::FRHIShaderParameterResource

Source/Runtime/RHI/Public/RHIShaderParameters.h, строка 56 · function

```
FRHIShaderParameterResource::FRHIShaderParameterResource(FRHIShaderResourceView * InView,uint16 InIndex)
```

AST · строки 56–59

```
57 Инициализирует — : FRHIShaderParameterResource(FRHIShaderParameterResource::EType::ResourceView, InView, InIndex)
58 Пустое тело функции.
```

<a id="sym-1517470"></a>

## FRHIShaderParameterResource::FRHIShaderParameterResource

Source/Runtime/RHI/Public/RHIShaderParameters.h, строка 60 · function

```
FRHIShaderParameterResource::FRHIShaderParameterResource(FRHIUnorderedAccessView * InUAV,uint16 InIndex)
```

AST · строки 60–63

```
61 Инициализирует — : FRHIShaderParameterResource(FRHIShaderParameterResource::EType::UnorderedAccessView, InUAV, InIndex)
62 Пустое тело функции.
```

<a id="sym-1517471"></a>

## FRHIShaderParameterResource::FRHIShaderParameterResource

Source/Runtime/RHI/Public/RHIShaderParameters.h, строка 64 · function

```
FRHIShaderParameterResource::FRHIShaderParameterResource(FRHISamplerState * InSamplerState,uint16 InIndex)
```

AST · строки 64–67

```
65 Инициализирует — : FRHIShaderParameterResource(FRHIShaderParameterResource::EType::Sampler, InSamplerState, InIndex)
66 Пустое тело функции.
```

<a id="sym-1517472"></a>

## FRHIShaderParameterResource::FRHIShaderParameterResource

Source/Runtime/RHI/Public/RHIShaderParameters.h, строка 68 · function

```
FRHIShaderParameterResource::FRHIShaderParameterResource(FRHIUniformBuffer * InUniformBuffer,uint16 InIndex)
```

AST · строки 68–71

```
69 Инициализирует — : FRHIShaderParameterResource(FRHIShaderParameterResource::EType::UniformBuffer, InUniformBuffer, InIndex)
70 Пустое тело функции.
```

<a id="sym-1517473"></a>

## FRHIShaderParameterResource::FRHIShaderParameterResource

Source/Runtime/RHI/Public/RHIShaderParameters.h, строка 72 · function

```
FRHIShaderParameterResource::FRHIShaderParameterResource(FRHIResourceCollection * InResourceCollection,uint16 InIndex)
```

AST · строки 72–75

```
73 Инициализирует — : FRHIShaderParameterResource(FRHIShaderParameterResource::EType::ResourceCollection, InResourceCollection, InIndex)
74 Пустое тело функции.
```

<a id="sym-1517474"></a>

## FRHIShaderParameterResource::FRHIShaderParameterResource

Source/Runtime/RHI/Public/RHIShaderParameters.h, строка 76 · function

```
FRHIShaderParameterResource::FRHIShaderParameterResource(FRHIDescriptorRange * InDescriptorRange,uint16 InIndex)
```

AST · строки 76–79

```
77 Инициализирует — : FRHIShaderParameterResource(FRHIShaderParameterResource::EType::DescriptorRange, InDescriptorRange, InIndex)
78 Пустое тело функции.
```

<a id="sym-1517475"></a>

## FRHIShaderParameterResource::operator ==

Source/Runtime/RHI/Public/RHIShaderParameters.h, строка 81 · function

```
bool FRHIShaderParameterResource::operator ==(const FRHIShaderParameterResource & Other) const
```

AST · строки 81–86

```
83 Возвращает Resource == Other.Resource && Index == Other.Index && Type == Other.Type
```

<a id="sym-1517476"></a>

## FRHIBatchedShaderParametersAllocator::FRHIBatchedShaderParametersAllocator

Source/Runtime/RHI/Public/RHIShaderParameters.h, строка 116 · function

```
FRHIBatchedShaderParametersAllocator::FRHIBatchedShaderParametersAllocator(FRHIBatchedShaderParametersAllocator * & InOutRootListLink,FRHICommandListBase & InRHICmdList,ERHIBatchedShaderParameterAllocatorPageSize PageSize)
```

AST · строки 116–118

```
117 Инициализирует — : FRHIBatchedShaderParametersAllocator(InOutRootListLink, InRHICmdList, PageSize == ERHIBatchedShaderParameterAllocatorPageSize::Small ? FMemStackBase::EPageSize::Small : FMemStackBase::EPageSize::Large)
118 Пустое тело функции.
```

<a id="sym-1517477"></a>

## FRHIBatchedShaderParametersAllocator::FRHIBatchedShaderParametersAllocator

Source/Runtime/RHI/Public/RHIShaderParameters.h, строка 120 · function

```
FRHIBatchedShaderParametersAllocator::FRHIBatchedShaderParametersAllocator(FRHIBatchedShaderParametersAllocator * & InOutRootListLink,FRHICommandListBase & InRHICmdList,FMemStackBase::EPageSize PageSize)
```

AST · строки 120–129

```
121 Инициализирует — : Next(InOutRootListLink) , RHICmdList(InRHICmdList) , ParametersData(PageSize) , Parameters(PageSize) , ResourceParameters(PageSize) , BindlessParameters(PageSize)
128 Записывает в InOutRootListLink значение this
```

<a id="sym-1517478"></a>

## FRHIBatchedShaderParametersAllocator::Attach

Source/Runtime/RHI/Public/RHIShaderParameters.h, строка 131 · function

```
void FRHIBatchedShaderParametersAllocator::Attach(const FRHIBatchedShaderParameters * InParameters)
```

AST · строки 131–140

```
133 Ветка препроцессора — #if RHI_VALIDATE_BATCHED_SHADER_PARAMETERS
134   Если (AttachedParameters != InParameters)
136     Вызывает checkf(!AttachedParameters, TEXT("Only one FRHIBatchedShaderParameters instance can be used at a time with this allocator. You must call FRHIBatchedShaderParameters::{Reset, Finish} to start processing a new one."))
137     Записывает в AttachedParameters значение InParameters
```

<a id="sym-1517479"></a>

## FRHIBatchedShaderParametersAllocator::Detach

Source/Runtime/RHI/Public/RHIShaderParameters.h, строка 142 · function

```
void FRHIBatchedShaderParametersAllocator::Detach()
```

AST · строки 142–147

```
144 Ветка препроцессора — #if RHI_VALIDATE_BATCHED_SHADER_PARAMETERS
145   Записывает в AttachedParameters значение nullptr
```

<a id="sym-1517480"></a>

## FRHIBatchedShaderParametersAllocator::EmplaceParameter

Source/Runtime/RHI/Public/RHIShaderParameters.h, строка 150 · function

```
void FRHIBatchedShaderParametersAllocator::EmplaceParameter(TArrayView<FRHIShaderParameter> & InOutArray,ArgsType &&...Args)
```

AST · строки 150–153

```
152 Вызывает Emplace(Parameters, InOutArray, Forward<ArgsType&&>(Args)...)
```

<a id="sym-1517481"></a>

## FRHIBatchedShaderParametersAllocator::AddResourceParameter

Source/Runtime/RHI/Public/RHIShaderParameters.h, строка 156 · function

```
void FRHIBatchedShaderParametersAllocator::AddResourceParameter(TArrayView<FRHIShaderParameterResource> & InOutArray,ArgsType &&...Args)
```

AST · строки 156–159

```
158 Вызывает Emplace(ResourceParameters, InOutArray, Forward<ArgsType&&>(Args)...)
```

<a id="sym-1517482"></a>

## FRHIBatchedShaderParametersAllocator::AddBindlessParameter

Source/Runtime/RHI/Public/RHIShaderParameters.h, строка 162 · function

```
void FRHIBatchedShaderParametersAllocator::AddBindlessParameter(TArrayView<FRHIShaderParameterResource> & InOutArray,ArgsType &&...Args)
```

AST · строки 162–165

```
164 Вызывает Emplace(BindlessParameters, InOutArray, Forward<ArgsType&&>(Args)...)
```

<a id="sym-1517483"></a>

## FRHIBatchedShaderParametersAllocator::Emplace

Source/Runtime/RHI/Public/RHIShaderParameters.h, строка 172 · function

```
void FRHIBatchedShaderParametersAllocator::Emplace(FMemStackBase & MemStack,TArrayView<ElementType> & InOutArray,ArgsType &&...Args)
```

AST · строки 172–209

```
174 Операция — static_assert(sizeof(ElementType) % alignof(ElementType) == 0, "Element size must be a multiple of its alignment");
176 Объявляет — const size_t ElementSize = sizeof(ElementType);
177 Объявляет — const size_t Alignment = alignof(ElementType);
178 Объявляет — const int32 NumElements = InOutArray.Num() + 1;
179 Объявляет — ElementType* Elements = InOutArray.GetData();
181 Если (InOutArray.IsEmpty())
183   Записывает в Elements значение new (MemStack.Alloc(ElementSize, Alignment)) ElementType(Forward<ArgsType&>(Args)...)
185 Иначе
188   Вызывает check(MemStack.GetTop() == (uint8*)(InOutArray.GetData() + InOutArray.Num()))
191   Если (MemStack.CanFitInPage(ElementSize, 1))
193     Операция — new (MemStack.Alloc(ElementSize, 1)) ElementType(Forward<ArgsType&>(Args)...)
196   Иначе
198     Записывает в Elements значение reinterpret_cast<ElementType*>(MemStack.Alloc(NumElements * ElementSize, Alignment))
199     Объявляет — ElementType* LastElement = Elements;
200     Цикл — for (int32 Index = 0; Index < InOutArray.Num(); ++Index, ++LastElement)
202       Операция — new (LastElement) ElementType(MoveTemp(InOutArray[Index]))
204     Операция — new (LastElement) ElementType(Forward<ArgsType&>(Args)...)
208 Записывает в InOutArray значение TArrayView<ElementType>(Elements, NumElements)
```

<a id="sym-1517484"></a>

## FRHIBatchedShaderParametersAllocator::AppendParametersData

Source/Runtime/RHI/Public/RHIShaderParameters.h, строка 211 · function

```
void FRHIBatchedShaderParametersAllocator::AppendParametersData(TArrayView<uint8> & InOutArray,uint32 NumBytes,const uint8 * Bytes)
```

AST · строки 211–242

```
213 Объявляет — constexpr size_t Alignment = 1;
214 Объявляет — const int32 NumArrayBytes = InOutArray.Num() + NumBytes;
215 Объявляет — uint8* ArrayBytes = InOutArray.GetData();
217 Если (InOutArray.IsEmpty())
219   Записывает в ArrayBytes значение (uint8*)ParametersData.Alloc(NumBytes, Alignment)
220   Вызывает FMemory::Memcpy(ArrayBytes, Bytes, NumBytes)
222 Иначе
225   Вызывает check(ParametersData.GetTop() == InOutArray.GetData() + InOutArray.Num())
228   Если (ParametersData.CanFitInPage(NumBytes, Alignment))
230     Вызывает FMemory::Memcpy(ParametersData.Alloc(NumBytes, Alignment), Bytes, NumBytes)
233   Иначе
235     Записывает в ArrayBytes значение (uint8*)ParametersData.Alloc(NumArrayBytes, Alignment)
236     Вызывает FMemory::Memcpy(ArrayBytes, InOutArray.GetData(), InOutArray.Num())
237     Вызывает FMemory::Memcpy(ArrayBytes + InOutArray.Num(), Bytes, NumBytes)
241 Записывает в InOutArray значение TArrayView<uint8>(ArrayBytes, NumArrayBytes)
```

<a id="sym-1517485"></a>

## FRHIBatchedShaderParameters::FRHIBatchedShaderParameters

Source/Runtime/RHI/Public/RHIShaderParameters.h, строка 254 · function

```
FRHIBatchedShaderParameters::FRHIBatchedShaderParameters(FRHIBatchedShaderParametersAllocator & InAllocator)
```

AST · строки 254–256

```
255 Инициализирует — : Allocator(InAllocator)
256 Пустое тело функции.
```

<a id="sym-1517486"></a>

## FRHIBatchedShaderParameters::HasParameters

Source/Runtime/RHI/Public/RHIShaderParameters.h, строка 258 · function

```
bool FRHIBatchedShaderParameters::HasParameters() const
```

AST · строки 258–261

```
260 Возвращает (Parameters.Num() + ResourceParameters.Num() + BindlessParameters.Num()) > 0
```

<a id="sym-1517487"></a>

## FRHIBatchedShaderParameters::Finish

Source/Runtime/RHI/Public/RHIShaderParameters.h, строка 264 · function

```
void FRHIBatchedShaderParameters::Finish()
```

Передаёт управление Allocator.Detach без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 264–267

```
266 Вызывает Allocator.Detach()
```

<a id="sym-1517488"></a>

## FRHIBatchedShaderParameters::Reset

Source/Runtime/RHI/Public/RHIShaderParameters.h, строка 270 · function

```
void FRHIBatchedShaderParameters::Reset()
```

AST · строки 270–277

```
272 Вызывает Allocator.Detach()
273 Записывает в ParametersData значение {}
274 Записывает в Parameters значение {}
275 Записывает в ResourceParameters значение {}
276 Записывает в BindlessParameters значение {}
```

<a id="sym-1517489"></a>

## FRHIBatchedShaderParameters::AddResourceParameter

Source/Runtime/RHI/Public/RHIShaderParameters.h, строка 280 · function

```
void FRHIBatchedShaderParameters::AddResourceParameter(ArgsType &&...Args)
```

AST · строки 280–284

```
282 Вызывает Allocator.Attach(this)
283 Вызывает Allocator.AddResourceParameter(ResourceParameters, Forward<ArgsType&>(Args)...)
```

<a id="sym-1517490"></a>

## FRHIBatchedShaderParameters::AddBindlessParameter

Source/Runtime/RHI/Public/RHIShaderParameters.h, строка 287 · function

```
void FRHIBatchedShaderParameters::AddBindlessParameter(ArgsType &&...Args)
```

AST · строки 287–291

```
289 Вызывает Allocator.Attach(this)
290 Вызывает Allocator.AddBindlessParameter(BindlessParameters, Forward<ArgsType&>(Args)...)
```

<a id="sym-1517491"></a>

## FRHIBatchedShaderParameters::SetShaderParameter

Source/Runtime/RHI/Public/RHIShaderParameters.h, строка 293 · function

```
void FRHIBatchedShaderParameters::SetShaderParameter(uint32 BufferIndex,uint32 BaseIndex,uint32 NumBytes,const void * NewValue)
```

AST · строки 293–299

```
295 Объявляет — const int32 DestDataOffset = ParametersData.Num();
296 Вызывает Allocator.Attach(this)
297 Вызывает Allocator.AppendParametersData(ParametersData, NumBytes, (const uint8*)NewValue)
298 Вызывает Allocator.EmplaceParameter(Parameters, (uint16)BufferIndex, (uint16)BaseIndex, (uint16)DestDataOffset, (uint16)NumBytes)
```

<a id="sym-1517492"></a>

## FRHIBatchedShaderParameters::SetShaderUniformBuffer

Source/Runtime/RHI/Public/RHIShaderParameters.h, строка 301 · function

```
void FRHIBatchedShaderParameters::SetShaderUniformBuffer(uint32 Index,FRHIUniformBuffer * UniformBuffer)
```

AST · строки 301–304

```
303 Вызывает AddResourceParameter(UniformBuffer, (uint16)Index)
```

<a id="sym-1517493"></a>

## FRHIBatchedShaderParameters::SetBindlessShaderUniformBuffer

Source/Runtime/RHI/Public/RHIShaderParameters.h, строка 306 · function

```
void FRHIBatchedShaderParameters::SetBindlessShaderUniformBuffer(FRHIUniformBuffer * UniformBuffer)
```

AST · строки 306–309

```
308 Вызывает AddBindlessParameter(UniformBuffer, (uint16)0)
```

<a id="sym-1517494"></a>

## FRHIBatchedShaderParameters::SetShaderTexture

Source/Runtime/RHI/Public/RHIShaderParameters.h, строка 311 · function

```
void FRHIBatchedShaderParameters::SetShaderTexture(uint32 Index,FRHITexture * Texture)
```

AST · строки 311–314

```
313 Вызывает AddResourceParameter(Texture, (uint16)Index)
```

<a id="sym-1517495"></a>

## FRHIBatchedShaderParameters::SetShaderResourceViewParameter

Source/Runtime/RHI/Public/RHIShaderParameters.h, строка 316 · function

```
void FRHIBatchedShaderParameters::SetShaderResourceViewParameter(uint32 Index,FRHIShaderResourceView * SRV)
```

AST · строки 316–319

```
318 Вызывает AddResourceParameter(SRV, (uint16)Index)
```

<a id="sym-1517496"></a>

## FRHIBatchedShaderParameters::SetShaderSampler

Source/Runtime/RHI/Public/RHIShaderParameters.h, строка 321 · function

```
void FRHIBatchedShaderParameters::SetShaderSampler(uint32 Index,FRHISamplerState * State)
```

AST · строки 321–324

```
323 Вызывает AddResourceParameter(State, (uint16)Index)
```

<a id="sym-1517497"></a>

## FRHIBatchedShaderParameters::SetUAVParameter

Source/Runtime/RHI/Public/RHIShaderParameters.h, строка 326 · function

```
void FRHIBatchedShaderParameters::SetUAVParameter(uint32 Index,FRHIUnorderedAccessView * UAV)
```

AST · строки 326–329

```
328 Вызывает AddResourceParameter(UAV, (uint16)Index)
```

<a id="sym-1517498"></a>

## FRHIBatchedShaderParameters::SetResourceCollection

Source/Runtime/RHI/Public/RHIShaderParameters.h, строка 331 · function

```
void FRHIBatchedShaderParameters::SetResourceCollection(uint32 Index,FRHIResourceCollection * ResourceCollection)
```

AST · строки 331–334

```
333 Вызывает AddResourceParameter(ResourceCollection, (uint16)Index)
```

<a id="sym-1517499"></a>

## FRHIBatchedShaderParameters::SetDescriptorRange

Source/Runtime/RHI/Public/RHIShaderParameters.h, строка 336 · function

```
void FRHIBatchedShaderParameters::SetDescriptorRange(uint32 Index,FRHIDescriptorRange * DescriptorRange)
```

AST · строки 336–339

```
338 Вызывает AddResourceParameter(DescriptorRange, (uint16)Index)
```

<a id="sym-1517500"></a>

## FRHIBatchedShaderParameters::SetBindlessTexture

Source/Runtime/RHI/Public/RHIShaderParameters.h, строка 341 · function

```
void FRHIBatchedShaderParameters::SetBindlessTexture(uint32 Index,FRHITexture * Texture)
```

AST · строки 341–344

```
343 Вызывает AddBindlessParameter(Texture, (uint16)Index)
```

<a id="sym-1517501"></a>

## FRHIBatchedShaderParameters::SetBindlessResourceView

Source/Runtime/RHI/Public/RHIShaderParameters.h, строка 346 · function

```
void FRHIBatchedShaderParameters::SetBindlessResourceView(uint32 Index,FRHIShaderResourceView * SRV)
```

AST · строки 346–349

```
348 Вызывает AddBindlessParameter(SRV, (uint16)Index)
```

<a id="sym-1517502"></a>

## FRHIBatchedShaderParameters::SetBindlessSampler

Source/Runtime/RHI/Public/RHIShaderParameters.h, строка 351 · function

```
void FRHIBatchedShaderParameters::SetBindlessSampler(uint32 Index,FRHISamplerState * State)
```

AST · строки 351–354

```
353 Вызывает AddBindlessParameter(State, (uint16)Index)
```

<a id="sym-1517503"></a>

## FRHIBatchedShaderParameters::SetBindlessUAV

Source/Runtime/RHI/Public/RHIShaderParameters.h, строка 356 · function

```
void FRHIBatchedShaderParameters::SetBindlessUAV(uint32 Index,FRHIUnorderedAccessView * UAV)
```

AST · строки 356–359

```
358 Вызывает AddBindlessParameter(UAV, (uint16)Index)
```

<a id="sym-1517504"></a>

## FRHIBatchedShaderParameters::SetBindlessResourceCollection

Source/Runtime/RHI/Public/RHIShaderParameters.h, строка 361 · function

```
void FRHIBatchedShaderParameters::SetBindlessResourceCollection(uint32 Index,FRHIResourceCollection * ResourceCollection)
```

AST · строки 361–364

```
363 Вызывает AddBindlessParameter(ResourceCollection, (uint16)Index)
```

<a id="sym-1517505"></a>

## FRHIShaderParameterUnbind::FRHIShaderParameterUnbind

Source/Runtime/RHI/Public/RHIShaderParameters.h, строка 376 · prototype

```
FRHIShaderParameterUnbind::FRHIShaderParameterUnbind()
```

Явное объявление · строки 376–376

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1517506"></a>

## FRHIShaderParameterUnbind::FRHIShaderParameterUnbind

Source/Runtime/RHI/Public/RHIShaderParameters.h, строка 377 · function

```
FRHIShaderParameterUnbind::FRHIShaderParameterUnbind(EType InType,uint16 InIndex)
```

AST · строки 377–381

```
378 Инициализирует — : Index(InIndex) , Type(InType)
380 Пустое тело функции.
```

<a id="sym-1517507"></a>

## FRHIBatchedShaderUnbinds::HasParameters

Source/Runtime/RHI/Public/RHIShaderParameters.h, строка 392 · function

```
bool FRHIBatchedShaderUnbinds::HasParameters() const
```

AST · строки 392–395

```
394 Возвращает Unbinds.Num() > 0
```

<a id="sym-1517508"></a>

## FRHIBatchedShaderUnbinds::Reset

Source/Runtime/RHI/Public/RHIShaderParameters.h, строка 397 · function

```
void FRHIBatchedShaderUnbinds::Reset()
```

Передаёт управление Unbinds.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 397–400

```
399 Вызывает Unbinds.Reset()
```

<a id="sym-1517509"></a>

## FRHIBatchedShaderUnbinds::UnsetSRV

Source/Runtime/RHI/Public/RHIShaderParameters.h, строка 402 · function

```
void FRHIBatchedShaderUnbinds::UnsetSRV(uint32 Index)
```

AST · строки 402–405

```
404 Вызывает Unbinds.Emplace(FRHIShaderParameterUnbind::EType::ResourceView, (uint16)Index)
```

<a id="sym-1517510"></a>

## FRHIBatchedShaderUnbinds::UnsetUAV

Source/Runtime/RHI/Public/RHIShaderParameters.h, строка 406 · function

```
void FRHIBatchedShaderUnbinds::UnsetUAV(uint32 Index)
```

AST · строки 406–409

```
408 Вызывает Unbinds.Emplace(FRHIShaderParameterUnbind::EType::UnorderedAccessView, (uint16)Index)
```

<a id="sym-1517511"></a>

## FRHIShaderBundleComputeDispatch::IsValid

Source/Runtime/RHI/Public/RHIShaderParameters.h, строка 422 · function

```
bool FRHIShaderBundleComputeDispatch::IsValid() const
```

AST · строки 422–425

```
424 Возвращает RecordIndex != ~uint32(0u)
```

<a id="sym-1517512"></a>

## FRHIShaderBundleGraphicsDispatch::IsValid

Source/Runtime/RHI/Public/RHIShaderParameters.h, строка 455 · function

```
bool FRHIShaderBundleGraphicsDispatch::IsValid() const
```

AST · строки 455–458

```
457 Возвращает RecordIndex != ~uint32(0u)
```

<a id="sym-1517513"></a>

## FStaticShaderPlatform::FStaticShaderPlatform

Source/Runtime/RHI/Public/RHIShaderPlatform.h, строка 62 · function

```
FStaticShaderPlatform::FStaticShaderPlatform(const EShaderPlatform InPlatform)
```

AST · строки 62–62

```
62 Инициализирует — : Platform(InPlatform)
62 Пустое тело функции.
```

<a id="sym-1517514"></a>

## FStaticShaderPlatform::operator EShaderPlatform

Source/Runtime/RHI/Public/RHIShaderPlatform.h, строка 63 · function

```
FStaticShaderPlatform::operator EShaderPlatform() const
```

Границы Ctags · строки 63–66

```
65 Возвращает Platform
```

<a id="sym-1517515"></a>

## FStaticShaderPlatform::operator ==

Source/Runtime/RHI/Public/RHIShaderPlatform.h, строка 68 · function

```
bool FStaticShaderPlatform::operator ==(const EShaderPlatform Other) const
```

Результат определяет оператор == для левого операнда Other и правого операнда Platform.

AST · строки 68–71

```
70 Возвращает Other == Platform
```

<a id="sym-1517516"></a>

## FStaticShaderPlatform::operator !=

Source/Runtime/RHI/Public/RHIShaderPlatform.h, строка 72 · function

```
bool FStaticShaderPlatform::operator !=(const EShaderPlatform Other) const
```

Результат определяет оператор != для левого операнда Other и правого операнда Platform.

AST · строки 72–75

```
74 Возвращает Other != Platform
```

<a id="sym-1517517"></a>

## GetMaxShaderPlatformChecked

Source/Runtime/RHI/Public/RHIShaderPlatform.h, строка 84 · function

```
EShaderPlatform GetMaxShaderPlatformChecked()
```

AST · строки 84–88

```
86 Вызывает checkf(!IsRunningCookCommandlet(), TEXT("Calling GetMaxShaderPlatformChecked while inside a cook commandlet is not correct, as it will return the cookers GMaxRHIShaderPlatform and not the ShaderPlatform you are cooking for"))
87 Возвращает GMaxRHIShaderPlatform
```

<a id="sym-1517518"></a>

## IsCustomPlatform

Source/Runtime/RHI/Public/RHIShaderPlatform.h, строка 90 · function

```
bool IsCustomPlatform(const FStaticShaderPlatform Platform)
```

AST · строки 90–93

```
92 Возвращает (Platform >= SP_CUSTOM_PLATFORM_FIRST && Platform < SP_CUSTOM_PLATFORM_LAST)
```

<a id="sym-1517519"></a>

## FStaticShaderPlatformNames::FStaticShaderPlatformNames

Source/Runtime/RHI/Public/RHIStaticShaderPlatformNames.h, строка 20 · prototype

```
FStaticShaderPlatformNames::FStaticShaderPlatformNames()
```

[Разбор связанной реализации](symbols-1515.md#sym-1514188)

<a id="sym-1517520"></a>

## FStaticShaderPlatformNames::Get

Source/Runtime/RHI/Public/RHIStaticShaderPlatformNames.h, строка 23 · prototype

```
const FStaticShaderPlatformNames & FStaticShaderPlatformNames::Get()
```

[Разбор связанной реализации](symbols-1515.md#sym-1514189)

<a id="sym-1517521"></a>

## FStaticShaderPlatformNames::IsStaticPlatform

Source/Runtime/RHI/Public/RHIStaticShaderPlatformNames.h, строка 25 · function

```
bool FStaticShaderPlatformNames::IsStaticPlatform(EShaderPlatform Platform)
```

AST · строки 25–28

```
27 Возвращает Platform >= SP_StaticPlatform_First && Platform <= SP_StaticPlatform_Last
```

<a id="sym-1517522"></a>

## FStaticShaderPlatformNames::GetShaderPlatform

Source/Runtime/RHI/Public/RHIStaticShaderPlatformNames.h, строка 30 · function

```
const FName & FStaticShaderPlatformNames::GetShaderPlatform(EShaderPlatform Platform) const
```

Границы Ctags · строки 30–33

```
32 Возвращает Platforms[GetStaticPlatformIndex(Platform)].ShaderPlatform
```

<a id="sym-1517523"></a>

## FStaticShaderPlatformNames::GetShaderFormat

Source/Runtime/RHI/Public/RHIStaticShaderPlatformNames.h, строка 35 · function

```
const FName & FStaticShaderPlatformNames::GetShaderFormat(EShaderPlatform Platform) const
```

Границы Ctags · строки 35–38

```
37 Возвращает Platforms[GetStaticPlatformIndex(Platform)].ShaderFormat
```

<a id="sym-1517524"></a>

## FStaticShaderPlatformNames::GetPlatformName

Source/Runtime/RHI/Public/RHIStaticShaderPlatformNames.h, строка 40 · function

```
const FName & FStaticShaderPlatformNames::GetPlatformName(EShaderPlatform Platform) const
```

Границы Ctags · строки 40–43

```
42 Возвращает Platforms[GetStaticPlatformIndex(Platform)].Name
```

<a id="sym-1517525"></a>

## FStaticShaderPlatformNames::GetStaticPlatformIndex

Source/Runtime/RHI/Public/RHIStaticShaderPlatformNames.h, строка 46 · function

```
uint32 FStaticShaderPlatformNames::GetStaticPlatformIndex(EShaderPlatform Platform)
```

AST · строки 46–50

```
48 Вызывает check(IsStaticPlatform(Platform))
49 Возвращает uint32(Platform) - SP_StaticPlatform_First
```

<a id="sym-1517526"></a>

## FTextureMemoryStats::GetTotalDeviceWorkingMemory

Source/Runtime/RHI/Public/RHIStats.h, строка 39 · function

```
int64 FTextureMemoryStats::GetTotalDeviceWorkingMemory() const
```

AST · строки 39–48

```
41 Если (GRHIDeviceIsIntegrated)
44   Возвращает FMath::Max(TotalGraphicsMemory, DedicatedVideoMemory)
47 Возвращает DedicatedVideoMemory
```

<a id="sym-1517527"></a>

## FTextureMemoryStats::AreHardwareStatsValid

Source/Runtime/RHI/Public/RHIStats.h, строка 50 · function

```
bool FTextureMemoryStats::AreHardwareStatsValid() const
```

AST · строки 50–54

```
53 Возвращает ((int64)DedicatedVideoMemory >= 0 && (int64)DedicatedSystemMemory >= 0 && (int64)SharedSystemMemory >= 0)
```

<a id="sym-1517528"></a>

## FTextureMemoryStats::IsUsingLimitedPoolSize

Source/Runtime/RHI/Public/RHIStats.h, строка 56 · function

```
bool FTextureMemoryStats::IsUsingLimitedPoolSize() const
```

Результат определяет оператор > для левого операнда TexturePoolSize и правого операнда 0.

AST · строки 56–59

```
58 Возвращает TexturePoolSize > 0
```

<a id="sym-1517529"></a>

## FTextureMemoryStats::ComputeAvailableMemorySize

Source/Runtime/RHI/Public/RHIStats.h, строка 61 · function

```
int64 FTextureMemoryStats::ComputeAvailableMemorySize() const
```

AST · строки 61–64

```
63 Возвращает FMath::Max<int64>(TexturePoolSize - StreamingMemorySize, 0)
```

<a id="sym-1517530"></a>

## FRHIDrawStatsCategory::FRHIDrawStatsCategory

Source/Runtime/RHI/Public/RHIStats.h, строка 77 · prototype

```
FRHIDrawStatsCategory::FRHIDrawStatsCategory(FName InName)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513915)

<a id="sym-1517531"></a>

## FRHIDrawStatsCategory::FManager::FDrawCountsPerGPU::FDrawCountsPerGPU

Source/Runtime/RHI/Public/RHIStats.h, строка 92 · function

```
FRHIDrawStatsCategory::FManager::FDrawCountsPerGPU::FDrawCountsPerGPU()
```

AST · строки 92–94

```
93 Инициализирует — : TStaticArray<int32, MAX_NUM_GPUS>(InPlace, 0)
94 Пустое тело функции.
```

<a id="sym-1517532"></a>

## FRHIDrawStatsCategory::FManager::FDrawCounts::FDrawCounts

Source/Runtime/RHI/Public/RHIStats.h, строка 99 · function

```
FRHIDrawStatsCategory::FManager::FDrawCounts::FDrawCounts()
```

AST · строки 99–101

```
100 Инициализирует — : TStaticArray<FDrawCountsPerGPU, MAX_DRAWCALL_CATEGORY>(InPlace)
101 Пустое тело функции.
```

<a id="sym-1517533"></a>

## FRHIDrawStatsCategory::FManager::FManager

Source/Runtime/RHI/Public/RHIStats.h, строка 113 · prototype

```
FRHIDrawStatsCategory::FManager::FManager()
```

[Разбор связанной реализации](symbols-1514.md#sym-1513916)

<a id="sym-1517534"></a>

## FRHIDrawStatsCategory::FManager::AccumulateFrameStats

Source/Runtime/RHI/Public/RHIStats.h, строка 115 · prototype

```
void FRHIDrawStatsCategory::FManager::AccumulateFrameStats(FDrawCounts const & Counts)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513918)

<a id="sym-1517535"></a>

## FRHIDrawStatsCategory::GetManager

Source/Runtime/RHI/Public/RHIStats.h, строка 118 · prototype

```
FManager & FRHIDrawStatsCategory::GetManager()
```

[Разбор связанной реализации](symbols-1514.md#sym-1513917)

<a id="sym-1517536"></a>

## FRHIMemoryStats::IsOverBudget

Source/Runtime/RHI/Public/RHIStats.h, строка 200 · function

```
bool FRHIMemoryStats::IsOverBudget() const
```

AST · строки 200–203

```
202 Возвращает DemotedLocal > 0 || DemotedSystem > 0
```

<a id="sym-1517537"></a>

## FRHIMemoryStats::IsValid

Source/Runtime/RHI/Public/RHIStats.h, строка 205 · function

```
bool FRHIMemoryStats::IsValid() const
```

AST · строки 205–208

```
207 Возвращает BudgetLocal > 0 || BudgetSystem > 0
```

<a id="sym-1517538"></a>

## UpdateD3DMemoryStatsAndCSV

Source/Runtime/RHI/Public/RHIStats.h, строка 225 · prototype

```
void UpdateD3DMemoryStatsAndCSV(const FRHIMemoryStats & MemoryStats,bool bUpdateCSV)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514229)

Комментарий исходника

```
Update D3D memory stat counters and CSV profiler stats, if enabled.
```

<a id="sym-1517539"></a>

## RHIVendorIdToString

Source/Runtime/RHI/Public/RHIStrings.h, строка 17 · prototype

```
const TCHAR * RHIVendorIdToString()
```

[Разбор связанной реализации](symbols-1515.md#sym-1514231)

Комментарий исходника

```
helper to convert GRHIVendorId into a printable string, or "Unknown" if unknown.
```

<a id="sym-1517540"></a>

## RHIVendorIdToString

Source/Runtime/RHI/Public/RHIStrings.h, строка 20 · prototype

```
const TCHAR * RHIVendorIdToString(EGpuVendorId VendorId)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514232)

Комментарий исходника

```
helper to convert VendorId into a printable string, or "Unknown" if unknown.
```

<a id="sym-1517541"></a>

## GetFeatureLevelFromName

Source/Runtime/RHI/Public/RHIStrings.h, строка 23 · prototype

```
bool GetFeatureLevelFromName(const FString & Name,ERHIFeatureLevel::Type & OutFeatureLevel)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514236)

Комментарий исходника

```
Finds a corresponding ERHIFeatureLevel::Type given a string, or returns false if one could not be found.
```

<a id="sym-1517542"></a>

## GetFeatureLevelFromName

Source/Runtime/RHI/Public/RHIStrings.h, строка 26 · prototype

```
bool GetFeatureLevelFromName(FName Name,ERHIFeatureLevel::Type & OutFeatureLevel)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514237)

Комментарий исходника

```
Finds a corresponding ERHIFeatureLevel::Type given an FName, or returns false if one could not be found.
```

<a id="sym-1517543"></a>

## GetFeatureLevelName

Source/Runtime/RHI/Public/RHIStrings.h, строка 29 · prototype

```
void GetFeatureLevelName(ERHIFeatureLevel::Type InFeatureLevel,FString & OutName)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514238)

Комментарий исходника

```
Creates a string for the given feature level.
```

<a id="sym-1517544"></a>

## GetFeatureLevelName

Source/Runtime/RHI/Public/RHIStrings.h, строка 32 · prototype

```
void GetFeatureLevelName(ERHIFeatureLevel::Type InFeatureLevel,FName & OutName)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514239)

Комментарий исходника

```
Creates an FName for the given feature level.
```

<a id="sym-1517545"></a>

## GetBindlessConfigurationFromString

Source/Runtime/RHI/Public/RHIStrings.h, строка 35 · prototype

```
bool GetBindlessConfigurationFromString(FStringView InString,ERHIBindlessConfiguration & OutBindlessConfiguration)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514265)

Комментарий исходника

```
Finds a corresponding ERHIBindlessConfiguration given a string, or returns false if one could not be found.
```

<a id="sym-1517546"></a>

## GetBindlessConfigurationString

Source/Runtime/RHI/Public/RHIStrings.h, строка 38 · prototype

```
const TCHAR * GetBindlessConfigurationString(ERHIBindlessConfiguration InBindlessConfiguration)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514266)

Комментарий исходника

```
Get the string for the given BindlessConfiguration or return an empty string if invalid.
```

<a id="sym-1517547"></a>

## GetDescriptorTypeString

Source/Runtime/RHI/Public/RHIStrings.h, строка 40 · prototype

```
const TCHAR * GetDescriptorTypeString(ERHIDescriptorType InDescriptorType)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514267)

<a id="sym-1517548"></a>

## GetDescriptorMaskString

Source/Runtime/RHI/Public/RHIStrings.h, строка 41 · prototype

```
FString GetDescriptorMaskString(ERHIDescriptorTypeMask InTypeMask)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514268)

<a id="sym-1517549"></a>

## LexToString

Source/Runtime/RHI/Public/RHIStrings.h, строка 44 · prototype

```
FString LexToString(ERHIFeatureLevel::Type Level)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514234)

Комментарий исходника

```
Stringifies ERHIFeatureLevel
```

<a id="sym-1517550"></a>

## LegacyShaderPlatformToShaderFormat

Source/Runtime/RHI/Public/RHIStrings.h, строка 46 · prototype

```
FName LegacyShaderPlatformToShaderFormat(EShaderPlatform Platform)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514241)

<a id="sym-1517551"></a>

## ShaderFormatToLegacyShaderPlatform

Source/Runtime/RHI/Public/RHIStrings.h, строка 47 · prototype

```
EShaderPlatform ShaderFormatToLegacyShaderPlatform(FName ShaderFormat)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514242)

<a id="sym-1517552"></a>

## ShaderPlatformToPlatformName

Source/Runtime/RHI/Public/RHIStrings.h, строка 48 · prototype

```
FName ShaderPlatformToPlatformName(EShaderPlatform Platform)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514240)

<a id="sym-1517553"></a>

## LexToString

Source/Runtime/RHI/Public/RHIStrings.h, строка 51 · prototype

```
FString LexToString(EShaderPlatform Platform,bool bError=true)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514233)

Комментарий исходника

```
Stringifies EShaderPlatform
```

<a id="sym-1517554"></a>

## LexToString

Source/Runtime/RHI/Public/RHIStrings.h, строка 54 · prototype

```
const TCHAR * LexToString(ERHIDescriptorHeapType InHeapType)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514243)

Комментарий исходника

```
Stringifies ERHIDescriptorHeapType
```

<a id="sym-1517555"></a>

## GetShadingPathFromName

Source/Runtime/RHI/Public/RHIStrings.h, строка 57 · prototype

```
bool GetShadingPathFromName(FName Name,ERHIShadingPath::Type & OutShadingPath)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514245)

Комментарий исходника

```
Finds a corresponding ERHIShadingPath::Type given an FName, or returns false if one could not be found.
```

<a id="sym-1517556"></a>

## GetShadingPathName

Source/Runtime/RHI/Public/RHIStrings.h, строка 60 · prototype

```
void GetShadingPathName(ERHIShadingPath::Type InShadingPath,FString & OutName)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514246)

Комментарий исходника

```
Creates a string for the given shading path.
```

<a id="sym-1517557"></a>

## GetShadingPathName

Source/Runtime/RHI/Public/RHIStrings.h, строка 63 · prototype

```
void GetShadingPathName(ERHIShadingPath::Type InShadingPath,FName & OutName)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514247)

Комментарий исходника

```
Creates an FName for the given shading path.
```

<a id="sym-1517558"></a>

## GetBufferUsageFlagsName

Source/Runtime/RHI/Public/RHIStrings.h, строка 66 · prototype

```
FString GetBufferUsageFlagsName(EBufferUsageFlags BufferUsage)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514248)

Комментарий исходника

```
Returns a string of friendly name bits for the buffer usage flags enum.
```

<a id="sym-1517559"></a>

## GetTextureCreateFlagsName

Source/Runtime/RHI/Public/RHIStrings.h, строка 69 · prototype

```
FString GetTextureCreateFlagsName(ETextureCreateFlags TextureCreateFlags)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514250)

Комментарий исходника

```
Returns a string of friendly name bits for the texture create flags enum.
```

<a id="sym-1517560"></a>

## StringFromRHIResourceType

Source/Runtime/RHI/Public/RHIStrings.h, строка 72 · prototype

```
const TCHAR * StringFromRHIResourceType(ERHIResourceType ResourceType)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514253)

Комментарий исходника

```
Returns a string of friendly name bits for the texture create flags enum.
```

<a id="sym-1517561"></a>

## RHIResourceTypeFromString

Source/Runtime/RHI/Public/RHIStrings.h, строка 74 · prototype

```
ERHIResourceType RHIResourceTypeFromString(const FString & InString)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514252)

<a id="sym-1517562"></a>

## GetRHIAccessName

Source/Runtime/RHI/Public/RHIStrings.h, строка 76 · prototype

```
FString GetRHIAccessName(ERHIAccess Access)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514254)

<a id="sym-1517563"></a>

## GetResourceTransitionFlagsName

Source/Runtime/RHI/Public/RHIStrings.h, строка 78 · prototype

```
FString GetResourceTransitionFlagsName(EResourceTransitionFlags Flags)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514256)

<a id="sym-1517564"></a>

## GetRHIPipelineName

Source/Runtime/RHI/Public/RHIStrings.h, строка 79 · prototype

```
FString GetRHIPipelineName(ERHIPipeline Pipeline)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514258)

<a id="sym-1517565"></a>

## GetTextureDimensionString

Source/Runtime/RHI/Public/RHIStrings.h, строка 81 · prototype

```
const TCHAR * GetTextureDimensionString(ETextureDimension Dimension)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514260)

<a id="sym-1517566"></a>

## GetTextureCreateFlagString

Source/Runtime/RHI/Public/RHIStrings.h, строка 82 · prototype

```
const TCHAR * GetTextureCreateFlagString(ETextureCreateFlags TextureCreateFlag)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514261)

<a id="sym-1517567"></a>

## GetBufferUsageFlagString

Source/Runtime/RHI/Public/RHIStrings.h, строка 83 · prototype

```
const TCHAR * GetBufferUsageFlagString(EBufferUsageFlags BufferUsage)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514262)

<a id="sym-1517568"></a>

## GetUniformBufferBaseTypeString

Source/Runtime/RHI/Public/RHIStrings.h, строка 84 · prototype

```
const TCHAR * GetUniformBufferBaseTypeString(EUniformBufferBaseType BaseType)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514263)

<a id="sym-1517569"></a>

## GetShaderCodeResourceBindingTypeName

Source/Runtime/RHI/Public/RHIStrings.h, строка 85 · prototype

```
const TCHAR * GetShaderCodeResourceBindingTypeName(EShaderCodeResourceBindingType BindingType)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514264)

<a id="sym-1517570"></a>

## GetShaderFrequencyString

Source/Runtime/RHI/Public/RHIStrings.h, строка 88 · function

```
const TCHAR * GetShaderFrequencyString(EShaderFrequency Frequency,bool bIncludePrefix=true)
```

AST · строки 88–114

```
90 Объявляет — const TCHAR* String = TEXT("SF_NumFrequencies");
91 Выбор ветви — switch (Frequency)
93   Ветка SF_Vertex
93     Записывает в String значение TEXT("SF_Vertex")
93     Выходит из ближайшего цикла или switch — break;
94   Ветка SF_Mesh
94     Записывает в String значение TEXT("SF_Mesh")
94     Выходит из ближайшего цикла или switch — break;
95   Ветка SF_Amplification
95     Записывает в String значение TEXT("SF_Amplification")
95     Выходит из ближайшего цикла или switch — break;
96   Ветка SF_Geometry
96     Записывает в String значение TEXT("SF_Geometry")
96     Выходит из ближайшего цикла или switch — break;
97   Ветка SF_Pixel
97     Записывает в String значение TEXT("SF_Pixel")
97     Выходит из ближайшего цикла или switch — break;
98   Ветка SF_Compute
98     Записывает в String значение TEXT("SF_Compute")
98     Выходит из ближайшего цикла или switch — break;
99   Ветка SF_RayGen
99     Записывает в String значение TEXT("SF_RayGen")
99     Выходит из ближайшего цикла или switch — break;
100   Ветка SF_RayMiss
100     Записывает в String значение TEXT("SF_RayMiss")
100     Выходит из ближайшего цикла или switch — break;
101   Ветка SF_RayHitGroup
101     Записывает в String значение TEXT("SF_RayHitGroup")
101     Выходит из ближайшего цикла или switch — break;
102   Ветка SF_RayCallable
102     Записывает в String значение TEXT("SF_RayCallable")
102     Выходит из ближайшего цикла или switch — break;
103   Ветка SF_WorkGraphRoot
103     Записывает в String значение TEXT("SF_WorkGraphRoot")
103     Выходит из ближайшего цикла или switch — break;
104   Ветка SF_WorkGraphComputeNode
104     Записывает в String значение TEXT("SF_WorkGraphComputeNode")
104     Выходит из ближайшего цикла или switch — break;
106   Ветка default
107     Выходит из ближайшего цикла или switch — break;
111 Объявляет — int32 Index = bIncludePrefix ? 0 : 3;
112 Обновляет String операцией += с Index
113 Возвращает String
```

<a id="sym-1517571"></a>

## GetRenderQueryTypeName

Source/Runtime/RHI/Public/RHIStrings.h, строка 116 · function

```
FName GetRenderQueryTypeName(ERenderQueryType QueryType)
```

AST · строки 116–125

```
118 Выбор ветви — switch (QueryType)
120   Ветка default
120     Вызывает checkNoEntry()
121   Ветка RQT_Undefined
121     Объявляет — static const FName Name(TEXT("Undefined"));
121     Возвращает Name
122   Ветка RQT_Occlusion
122     Объявляет — static const FName Name(TEXT("GPUOcclusion"));
122     Возвращает Name
123   Ветка RQT_AbsoluteTime
123     Объявляет — static const FName Name(TEXT("GPUAbsoluteTime"));
123     Возвращает Name
```

<a id="sym-1517572"></a>

## __anonbb21479a0111::ConvertRawR16DataToFColor

Source/Runtime/RHI/Public/RHISurfaceDataConversion.h, строка 45 · function

```
void __anonbb21479a0111::ConvertRawR16DataToFColor(uint32 Width,uint32 Height,uint8 * In,uint32 SrcPitch,FColor * Out)
```

AST · строки 45–63

```
48 Цикл — for (uint32 Y = 0; Y < Height; Y++)
50   Объявляет — uint16* SrcPtr = (uint16*)(In + Y * SrcPitch);
51   Объявляет — FColor* DestPtr = Out + Y * Width;
53   Цикл — for (uint32 X = 0; X < Width; X++)
55     Объявляет — uint16 Value16 = *SrcPtr;
56     Объявляет — int Value = FColor::Requantize16to8(Value16);
58     Записывает в *DestPtr значение FColor(Value, Value, Value)
59     Операция — ++SrcPtr
60     Операция — ++DestPtr
```

<a id="sym-1517573"></a>

## __anonbb21479a0111::ConvertRawR8G8B8A8DataToFColor

Source/Runtime/RHI/Public/RHISurfaceDataConversion.h, строка 65 · function

```
void __anonbb21479a0111::ConvertRawR8G8B8A8DataToFColor(uint32 Width,uint32 Height,uint8 * In,uint32 SrcPitch,FColor * Out)
```

AST · строки 65–78

```
67 Цикл — for (uint32 Y = 0; Y < Height; Y++)
69   Объявляет — FColor* SrcPtr = (FColor*)(In + Y * SrcPitch);
70   Объявляет — FColor* DestPtr = Out + Y * Width;
71   Цикл — for (uint32 X = 0; X < Width; X++)
73     Записывает в *DestPtr значение FColor(SrcPtr->B, SrcPtr->G, SrcPtr->R, SrcPtr->A)
74     Операция — ++SrcPtr
75     Операция — ++DestPtr
```

<a id="sym-1517574"></a>

## __anonbb21479a0111::ConvertRawB8G8R8A8DataToFColor

Source/Runtime/RHI/Public/RHISurfaceDataConversion.h, строка 80 · function

```
void __anonbb21479a0111::ConvertRawB8G8R8A8DataToFColor(uint32 Width,uint32 Height,uint8 * In,uint32 SrcPitch,FColor * Out)
```

AST · строки 80–101

```
82 Объявляет — const uint32 DstPitch = Width * sizeof(FColor);
85 Если (DstPitch == SrcPitch)
87   Вызывает FPlatformMemory::Memcpy(Out, In, Width * Height * sizeof(FColor))
89 Иначе
91   Вызывает check(SrcPitch > DstPitch)
94   Цикл — for (uint32 Y = 0; Y < Height; Y++)
96     Объявляет — FColor* SrcPtr = (FColor*)(In + Y * SrcPitch);
97     Объявляет — FColor* DestPtr = Out + Y * Width;
98     Вызывает FMemory::Memcpy(DestPtr, SrcPtr, DstPitch)
```

<a id="sym-1517575"></a>

## __anonbb21479a0111::ConvertRawR16G16B16A16FDataToFFloat16Color

Source/Runtime/RHI/Public/RHISurfaceDataConversion.h, строка 103 · function

```
void __anonbb21479a0111::ConvertRawR16G16B16A16FDataToFFloat16Color(uint32 Width,uint32 Height,uint8 * In,uint32 SrcPitch,FFloat16Color * Out)
```

AST · строки 103–124

```
105 Объявляет — const uint32 DstPitch = Width * sizeof(FFloat16Color);
108 Если (DstPitch == SrcPitch)
110   Вызывает FPlatformMemory::Memcpy(Out, In, Width * Height * sizeof(FFloat16Color))
112 Иначе
114   Вызывает check(SrcPitch > DstPitch)
117   Цикл — for (uint32 Y = 0; Y < Height; Y++)
119     Объявляет — FFloat16Color* SrcPtr = (FFloat16Color*)(In + Y * SrcPitch);
120     Объявляет — FFloat16Color* DestPtr = Out + Y * Width;
121     Вызывает FMemory::Memcpy(DestPtr, SrcPtr, DstPitch)
```

<a id="sym-1517576"></a>

## __anonbb21479a0111::ConvertRawR10G10B10A2DataToFColor

Source/Runtime/RHI/Public/RHISurfaceDataConversion.h, строка 126 · function

```
void __anonbb21479a0111::ConvertRawR10G10B10A2DataToFColor(uint32 Width,uint32 Height,uint8 * In,uint32 SrcPitch,FColor * Out)
```

AST · строки 126–144

```
128 Цикл — for (uint32 Y = 0; Y < Height; Y++)
130   Объявляет — FRHIR10G10B10A2* SrcPtr = (FRHIR10G10B10A2*)(In + Y * SrcPitch);
131   Объявляет — FColor* DestPtr = Out + Y * Width;
132   Цикл — for (uint32 X = 0; X < Width; X++)
134     Записывает в *DestPtr значение FColor::MakeRequantizeFrom1010102( SrcPtr->R, SrcPtr->G, SrcPtr->B, SrcPtr->A )
140     Операция — ++SrcPtr
141     Операция — ++DestPtr
```

<a id="sym-1517577"></a>

## __anonbb21479a0111::ConvertRawB10G10R10A2DataToFColor

Source/Runtime/RHI/Public/RHISurfaceDataConversion.h, строка 146 · function

```
void __anonbb21479a0111::ConvertRawB10G10R10A2DataToFColor(uint32 Width,uint32 Height,uint8 * In,uint32 SrcPitch,FColor * Out)
```

AST · строки 146–164

```
148 Цикл — for (uint32 Y = 0; Y < Height; Y++)
150   Объявляет — FRHIR10G10B10A2* SrcPtr = (FRHIR10G10B10A2*)(In + Y * SrcPitch);
151   Объявляет — FColor* DestPtr = Out + Y * Width;
152   Цикл — for (uint32 X = 0; X < Width; X++)
154     Записывает в *DestPtr значение FColor::MakeRequantizeFrom1010102( SrcPtr->B, SrcPtr->G, SrcPtr->R, SrcPtr->A )
160     Операция — ++SrcPtr
161     Операция — ++DestPtr
```

<a id="sym-1517578"></a>

## __anonbb21479a0111::ConvertRawR16G16B16A16FDataToFColor

Source/Runtime/RHI/Public/RHISurfaceDataConversion.h, строка 166 · function

```
void __anonbb21479a0111::ConvertRawR16G16B16A16FDataToFColor(uint32 Width,uint32 Height,uint8 * In,uint32 SrcPitch,FColor * Out,bool LinearToGamma)
```

AST · строки 166–209

```
168 Объявляет — FPlane MinValue(0.0f, 0.0f, 0.0f, 0.0f), MaxValue(1.0f, 1.0f, 1.0f, 1.0f);
171 Вызывает check(sizeof(FFloat16) == sizeof(uint16))
173 Цикл — for (uint32 Y = 0; Y < Height; Y++)
175   Объявляет — FFloat16* SrcPtr = (FFloat16*)(In + Y * SrcPitch);
177   Цикл — for (uint32 X = 0; X < Width; X++)
179     Записывает в MinValue.X значение FMath::Min<float>(SrcPtr[0], MinValue.X)
180     Записывает в MinValue.Y значение FMath::Min<float>(SrcPtr[1], MinValue.Y)
181     Записывает в MinValue.Z значение FMath::Min<float>(SrcPtr[2], MinValue.Z)
182     Записывает в MinValue.W значение FMath::Min<float>(SrcPtr[3], MinValue.W)
183     Записывает в MaxValue.X значение FMath::Max<float>(SrcPtr[0], MaxValue.X)
184     Записывает в MaxValue.Y значение FMath::Max<float>(SrcPtr[1], MaxValue.Y)
185     Записывает в MaxValue.Z значение FMath::Max<float>(SrcPtr[2], MaxValue.Z)
186     Записывает в MaxValue.W значение FMath::Max<float>(SrcPtr[3], MaxValue.W)
187     Обновляет SrcPtr операцией += с 4
191 Цикл — for (uint32 Y = 0; Y < Height; Y++)
193   Объявляет — FFloat16* SrcPtr = (FFloat16*)(In + Y * SrcPitch);
194   Объявляет — FColor* DestPtr = Out + Y * Width;
196   Цикл — for (uint32 X = 0; X < Width; X++)
198     Записывает в *DestPtr значение FLinearColor( (SrcPtr[0] - MinValue.X) / (MaxValue.X - MinValue.X), (SrcPtr[1] - MinValue.Y) / (MaxValue.Y - MinValue.Y), (SrcPtr[2] - MinValue.Z) / (MaxValue.Z - MinValue.Z), (SrcPtr[3] - MinValue.W) / (MaxValue.W - MinValue.W) ).ToFColor(LinearToGamma)
205     Обновляет SrcPtr операцией += с 4
206     Операция — ++DestPtr
```

<a id="sym-1517579"></a>

## __anonbb21479a0111::ConvertRawR11G11B10DataToFColor

Source/Runtime/RHI/Public/RHISurfaceDataConversion.h, строка 211 · function

```
void __anonbb21479a0111::ConvertRawR11G11B10DataToFColor(uint32 Width,uint32 Height,uint8 * In,uint32 SrcPitch,FColor * Out,bool LinearToGamma)
```

AST · строки 211–229

```
213 Вызывает check(sizeof(FFloat3Packed) == sizeof(uint32))
215 Цикл — for (uint32 Y = 0; Y < Height; Y++)
217   Объявляет — FFloat3Packed* SrcPtr = (FFloat3Packed*)(In + Y * SrcPitch);
218   Объявляет — FColor* DestPtr = Out + Y * Width;
220   Цикл — for (uint32 X = 0; X < Width; X++)
222     Объявляет — FLinearColor Value = (*SrcPtr).ToLinearColor();
224     Записывает в *DestPtr значение Value.ToFColor(LinearToGamma)
225     Операция — ++SrcPtr
226     Операция — ++DestPtr
```

<a id="sym-1517580"></a>

## __anonbb21479a0111::ConvertRawR9G9B9E5DataToFColor

Source/Runtime/RHI/Public/RHISurfaceDataConversion.h, строка 231 · function

```
void __anonbb21479a0111::ConvertRawR9G9B9E5DataToFColor(uint32 Width,uint32 Height,uint8 * In,uint32 SrcPitch,FColor * Out,bool LinearToGamma)
```

AST · строки 231–249

```
233 Вызывает check(sizeof(FFloat3PackedSE) == sizeof(uint32))
235 Цикл — for (uint32 Y = 0; Y < Height; Y++)
237   Объявляет — FFloat3PackedSE* SrcPtr = (FFloat3PackedSE*)(In + Y * SrcPitch);
238   Объявляет — FColor* DestPtr = Out + Y * Width;
240   Цикл — for (uint32 X = 0; X < Width; X++)
242     Объявляет — FLinearColor Value = (*SrcPtr).ToLinearColor();
244     Записывает в *DestPtr значение Value.ToFColor(LinearToGamma)
245     Операция — ++SrcPtr
246     Операция — ++DestPtr
```

<a id="sym-1517581"></a>

## __anonbb21479a0111::ConvertRawR32G32B32A32DataToFColor

Source/Runtime/RHI/Public/RHISurfaceDataConversion.h, строка 251 · function

```
void __anonbb21479a0111::ConvertRawR32G32B32A32DataToFColor(uint32 Width,uint32 Height,uint8 * In,uint32 SrcPitch,FColor * Out,bool LinearToGamma)
```

AST · строки 251–292

```
253 Объявляет — FPlane MinValue(0.0f, 0.0f, 0.0f, 0.0f);
254 Объявляет — FPlane MaxValue(1.0f, 1.0f, 1.0f, 1.0f);
256 Цикл — for (uint32 Y = 0; Y < Height; Y++)
258   Объявляет — float* SrcPtr = (float*)(In + Y * SrcPitch);
260   Цикл — for (uint32 X = 0; X < Width; X++)
262     Записывает в MinValue.X значение FMath::Min<float>(SrcPtr[0], MinValue.X)
263     Записывает в MinValue.Y значение FMath::Min<float>(SrcPtr[1], MinValue.Y)
264     Записывает в MinValue.Z значение FMath::Min<float>(SrcPtr[2], MinValue.Z)
265     Записывает в MinValue.W значение FMath::Min<float>(SrcPtr[3], MinValue.W)
266     Записывает в MaxValue.X значение FMath::Max<float>(SrcPtr[0], MaxValue.X)
267     Записывает в MaxValue.Y значение FMath::Max<float>(SrcPtr[1], MaxValue.Y)
268     Записывает в MaxValue.Z значение FMath::Max<float>(SrcPtr[2], MaxValue.Z)
269     Записывает в MaxValue.W значение FMath::Max<float>(SrcPtr[3], MaxValue.W)
270     Обновляет SrcPtr операцией += с 4
274 Цикл — for (uint32 Y = 0; Y < Height; Y++)
276   Объявляет — float* SrcPtr = (float*)(In + Y * SrcPitch);
277   Объявляет — FColor* DestPtr = Out + Y * Width;
279   Цикл — for (uint32 X = 0; X < Width; X++)
281     Записывает в *DestPtr значение FLinearColor( (SrcPtr[0] - MinValue.X) / (MaxValue.X - MinValue.X), (SrcPtr[1] - MinValue.Y) / (MaxValue.Y - MinValue.Y), (SrcPtr[2] - MinValue.Z) / (MaxValue.Z - MinValue.Z), (SrcPtr[3] - MinValue.W) / (MaxValue.W - MinValue.W) ).ToFColor(LinearToGamma)
288     Обновляет SrcPtr операцией += с 4
289     Операция — ++DestPtr
```

<a id="sym-1517582"></a>

## __anonbb21479a0111::ConvertRawR24G8DataToFColor

Source/Runtime/RHI/Public/RHISurfaceDataConversion.h, строка 295 · function

```
void __anonbb21479a0111::ConvertRawR24G8DataToFColor(uint32 Width,uint32 Height,uint8 * In,uint32 SrcPitch,FColor * Out,FReadSurfaceDataFlags InFlags)
```

AST · строки 295–324

```
297 Объявляет — bool bLinearToGamma = InFlags.GetLinearToGamma();
299 Цикл — for (uint32 Y = 0; Y < Height; Y++)
301   Объявляет — uint32* SrcPtr = (uint32 *)In;
302   Объявляет — FColor* DestPtr = Out + Y * Width;
304   Цикл — for (uint32 X = 0; X < Width; X++)
306     Объявляет — FColor NormalizedColor;
307     Если (InFlags.GetOutputStencil())
309       Объявляет — uint8 DeviceStencil = (*SrcPtr & 0xFF000000) >> 24;
310       Записывает в NormalizedColor значение FColor(DeviceStencil, DeviceStencil, DeviceStencil, 0xFF)
312     Иначе
314       Объявляет — float DeviceZ = (*SrcPtr & 0xffffff) / (float)(1 << 24);
315       Объявляет — float LinearValue = FMath::Min(InFlags.ComputeNormalizedDepth(DeviceZ), 1.0f);
316       Записывает в NormalizedColor значение FLinearColor(LinearValue, LinearValue, LinearValue, 0).ToFColor(bLinearToGamma)
319     Записывает в *DestPtr значение NormalizedColor
320     Операция — ++SrcPtr
321     Операция — ++DestPtr
```

<a id="sym-1517583"></a>

## __anonbb21479a0111::ConvertRawDepthStencil64DataToFColor

Source/Runtime/RHI/Public/RHISurfaceDataConversion.h, строка 326 · function

```
void __anonbb21479a0111::ConvertRawDepthStencil64DataToFColor(uint32 Width,uint32 Height,uint8 * In,uint32 SrcPitch,FColor * Out,FReadSurfaceDataFlags InFlags)
```

AST · строки 326–346

```
328 Объявляет — bool bLinearToGamma = InFlags.GetLinearToGamma();
329 Цикл — for (uint32 Y = 0; Y < Height; Y++)
331   Объявляет — float* SrcPtr = (float *)(In + Y * SrcPitch);
332   Объявляет — FColor* DestPtr = Out + Y * Width;
334   Цикл — for (uint32 X = 0; X < Width; X++)
336     Объявляет — float DeviceZ = (*SrcPtr);
338     Объявляет — float LinearValue = FMath::Min(InFlags.ComputeNormalizedDepth(DeviceZ), 1.0f);
340     Записывает в *DestPtr значение FLinearColor(LinearValue, LinearValue, LinearValue, 0).ToFColor(bLinearToGamma)
341     Обновляет SrcPtr операцией += с 1
342     Операция — ++DestPtr
343     Вызывает UE_LOGF(LogRHI, Warning, "CPU read of R32G8X24 is not tested and may not function.")
```

<a id="sym-1517584"></a>

## __anonbb21479a0111::ConvertRawR16G16B16A16DataToFColor

Source/Runtime/RHI/Public/RHISurfaceDataConversion.h, строка 348 · function

```
void __anonbb21479a0111::ConvertRawR16G16B16A16DataToFColor(uint32 Width,uint32 Height,uint8 * In,uint32 SrcPitch,FColor * Out,bool bLinearToGamma=false)
```

AST · строки 348–366

```
350 Цикл — for (uint32 Y = 0; Y < Height; Y++)
352   Объявляет — FRHIRGBA16* SrcPtr = (FRHIRGBA16*)(In + Y * SrcPitch);
353   Объявляет — FColor* DestPtr = Out + Y * Width;
354   Цикл — for (uint32 X = 0; X < Width; X++)
356     Записывает в *DestPtr значение FLinearColor( FColor::DequantizeUNorm16ToFloat(SrcPtr->R), FColor::DequantizeUNorm16ToFloat(SrcPtr->G), FColor::DequantizeUNorm16ToFloat(SrcPtr->B), FColor::DequantizeUNorm16ToFloat(SrcPtr->A) ).ToFColor(bLinearToGamma)
362     Операция — ++SrcPtr
363     Операция — ++DestPtr
```

<a id="sym-1517585"></a>

## __anonbb21479a0111::ConvertRawR16G16DataToFColor

Source/Runtime/RHI/Public/RHISurfaceDataConversion.h, строка 368 · function

```
void __anonbb21479a0111::ConvertRawR16G16DataToFColor(uint32 Width,uint32 Height,uint8 * In,uint32 SrcPitch,FColor * Out)
```

AST · строки 368–384

```
370 Цикл — for (uint32 Y = 0; Y < Height; Y++)
372   Объявляет — FRHIRG16* SrcPtr = (FRHIRG16*)(In + Y * SrcPitch);
373   Объявляет — FColor* DestPtr = Out + Y * Width;
374   Цикл — for (uint32 X = 0; X < Width; X++)
376     Записывает в *DestPtr значение FColor( FColor::Requantize16to8(SrcPtr->R), FColor::Requantize16to8(SrcPtr->G), 0)
380     Операция — ++SrcPtr
381     Операция — ++DestPtr
```

<a id="sym-1517586"></a>

## __anonbb21479a0111::ConvertRawR8DataToFColor

Source/Runtime/RHI/Public/RHISurfaceDataConversion.h, строка 386 · function

```
void __anonbb21479a0111::ConvertRawR8DataToFColor(uint32 Width,uint32 Height,uint8 * In,uint32 SrcPitch,FColor * Out)
```

AST · строки 386–399

```
388 Цикл — for (uint32 Y = 0; Y < Height; Y++)
390   Объявляет — uint8* SrcPtr = (uint8*)(In + Y * SrcPitch);
391   Объявляет — FColor* DestPtr = Out + Y * Width;
392   Цикл — for (uint32 X = 0; X < Width; X++)
394     Записывает в *DestPtr значение FColor(*SrcPtr, *SrcPtr, *SrcPtr, *SrcPtr)
395     Операция — ++SrcPtr
396     Операция — ++DestPtr
```

<a id="sym-1517587"></a>

## __anonbb21479a0111::ConvertRawR8G8DataToFColor

Source/Runtime/RHI/Public/RHISurfaceDataConversion.h, строка 401 · function

```
void __anonbb21479a0111::ConvertRawR8G8DataToFColor(uint32 Width,uint32 Height,uint8 * In,uint32 SrcPitch,FColor * Out)
```

AST · строки 401–414

```
403 Цикл — for (uint32 Y = 0; Y < Height; Y++)
405   Объявляет — uint8* SrcPtr = (uint8*)(In + Y * SrcPitch);
406   Объявляет — FColor* DestPtr = Out + Y * Width;
407   Цикл — for (uint32 X = 0; X < Width; X++)
409     Записывает в *DestPtr значение FColor(*SrcPtr, *(SrcPtr + 1), 0)
410     Обновляет SrcPtr операцией += с 2
411     Операция — ++DestPtr
```

<a id="sym-1517588"></a>

## __anonbb21479a0111::ConvertRawD32S8DataToFColor

Source/Runtime/RHI/Public/RHISurfaceDataConversion.h, строка 416 · function

```
void __anonbb21479a0111::ConvertRawD32S8DataToFColor(uint32 Width,uint32 Height,uint8 * In,uint32 SrcPitch,FColor * Out,FReadSurfaceDataFlags InFlags)
```

AST · строки 416–457

```
418 Объявляет — bool bLinearToGamma = InFlags.GetLinearToGamma();
420 Если (!InFlags.GetOutputStencil())
422   Цикл — for (uint32 Y = 0; Y < Height; Y++)
424     Объявляет — uint32* SrcPtr = (uint32*)(In + Y * SrcPitch);
425     Объявляет — FColor* DestPtr = Out + Y * Width;
427     Цикл — for (uint32 X = 0; X < Width; X++)
429       Объявляет — float DeviceZ = *SrcPtr;
430       Объявляет — float LinearValue = FMath::Min(InFlags.ComputeNormalizedDepth(DeviceZ), 1.0f);
431       Записывает в *DestPtr значение FLinearColor(LinearValue, LinearValue, LinearValue, 0).ToFColor(bLinearToGamma)
433       Операция — ++DestPtr
434       Операция — ++SrcPtr
439 Иначе
442   Цикл — for (uint32 Y = 0; Y < Height; Y++)
444     Объявляет — uint8* SrcPtr = (uint8*)(In + Y * SrcPitch);
445     Объявляет — FColor* DestPtr = Out + Y * Width;
447     Цикл — for (uint32 X = 0; X < Width; X++)
449       Объявляет — uint8 DeviceStencil = *SrcPtr;
450       Записывает в *DestPtr значение FColor(DeviceStencil, DeviceStencil, DeviceStencil, 0xFF)
452       Операция — ++SrcPtr
453       Операция — ++DestPtr
```

<a id="sym-1517589"></a>

## __anonbb21479a0111::ConvertRawR16UDataToFLinearColor

Source/Runtime/RHI/Public/RHISurfaceDataConversion.h, строка 461 · function

```
void __anonbb21479a0111::ConvertRawR16UDataToFLinearColor(uint32 Width,uint32 Height,uint8 * In,uint32 SrcPitch,FLinearColor * Out)
```

AST · строки 461–479

```
464 Цикл — for (uint32 Y = 0; Y < Height; Y++)
466   Объявляет — uint16* SrcPtr = (uint16*)(In + Y * SrcPitch);
467   Объявляет — FLinearColor* DestPtr = Out + Y * Width;
469   Цикл — for (uint32 X = 0; X < Width; X++)
471     Объявляет — uint16 Value16 = *SrcPtr;
472     Объявляет — float Value = Value16 * (1.f/0xffff);
474     Записывает в *DestPtr значение FLinearColor(Value, Value, Value)
475     Операция — ++SrcPtr
476     Операция — ++DestPtr
```

<a id="sym-1517590"></a>

## __anonbb21479a0111::ConvertRawR16FDataToFLinearColor

Source/Runtime/RHI/Public/RHISurfaceDataConversion.h, строка 481 · function

```
void __anonbb21479a0111::ConvertRawR16FDataToFLinearColor(uint32 Width,uint32 Height,uint8 * In,uint32 SrcPitch,FLinearColor * Out)
```

AST · строки 481–498

```
484 Цикл — for (uint32 Y = 0; Y < Height; Y++)
486   Объявляет — FFloat16 * SrcPtr = (FFloat16 *)(In + Y * SrcPitch);
487   Объявляет — FLinearColor* DestPtr = Out + Y * Width;
489   Цикл — for (uint32 X = 0; X < Width; X++)
491     Объявляет — float Value = SrcPtr->GetFloat();
493     Записывает в *DestPtr значение FLinearColor(Value, Value, Value)
494     Операция — ++SrcPtr
495     Операция — ++DestPtr
```

<a id="sym-1517591"></a>

## __anonbb21479a0111::ConvertRawR8G8B8A8DataToFLinearColor

Source/Runtime/RHI/Public/RHISurfaceDataConversion.h, строка 500 · function

```
void __anonbb21479a0111::ConvertRawR8G8B8A8DataToFLinearColor(uint32 Width,uint32 Height,uint8 * In,uint32 SrcPitch,FLinearColor * Out)
```

AST · строки 500–516

```
503 Цикл — for (uint32 Y = 0; Y < Height; Y++)
505   Объявляет — FColor* SrcPtr = (FColor*)(In + Y * SrcPitch);
506   Объявляет — FLinearColor* DestPtr = Out + Y * Width;
507   Цикл — for (uint32 X = 0; X < Width; X++)
509     Объявляет — FColor sRGBColor = FColor(SrcPtr->B, SrcPtr->G, SrcPtr->R, SrcPtr->A);
511     Записывает в *DestPtr значение FLinearColor(sRGBColor)
512     Операция — ++SrcPtr
513     Операция — ++DestPtr
```

<a id="sym-1517592"></a>

## __anonbb21479a0111::ConvertRawB8G8R8A8DataToFLinearColor

Source/Runtime/RHI/Public/RHISurfaceDataConversion.h, строка 518 · function

```
void __anonbb21479a0111::ConvertRawB8G8R8A8DataToFLinearColor(uint32 Width,uint32 Height,uint8 * In,uint32 SrcPitch,FLinearColor * Out)
```

AST · строки 518–532

```
520 Цикл — for (uint32 Y = 0; Y < Height; Y++)
522   Объявляет — FColor* SrcPtr = (FColor*)(In + Y * SrcPitch);
523   Объявляет — FLinearColor* DestPtr = Out + Y * Width;
524   Цикл — for (uint32 X = 0; X < Width; X++)
527     Записывает в *DestPtr значение FLinearColor(*SrcPtr)
528     Операция — ++SrcPtr
529     Операция — ++DestPtr
```

<a id="sym-1517593"></a>

## __anonbb21479a0111::ConvertRawA2B10G10R10DataToFLinearColor

Source/Runtime/RHI/Public/RHISurfaceDataConversion.h, строка 534 · function

```
void __anonbb21479a0111::ConvertRawA2B10G10R10DataToFLinearColor(uint32 Width,uint32 Height,uint8 * In,uint32 SrcPitch,FLinearColor * Out)
```

AST · строки 534–553

```
537 Цикл — for (uint32 Y = 0; Y < Height; Y++)
539   Объявляет — FRHIR10G10B10A2* SrcPtr = (FRHIR10G10B10A2*)(In + Y * SrcPitch);
540   Объявляет — FLinearColor* DestPtr = Out + Y * Width;
541   Цикл — for (uint32 X = 0; X < Width; X++)
543     Записывает в *DestPtr значение FLinearColor( (float)SrcPtr->R / 1023.0f, (float)SrcPtr->G / 1023.0f, (float)SrcPtr->B / 1023.0f, (float)SrcPtr->A / 3.0f )
549     Операция — ++SrcPtr
550     Операция — ++DestPtr
```

<a id="sym-1517594"></a>

## __anonbb21479a0111::ConvertRawR16G16B16A16FDataToFLinearColor

Source/Runtime/RHI/Public/RHISurfaceDataConversion.h, строка 555 · function

```
void __anonbb21479a0111::ConvertRawR16G16B16A16FDataToFLinearColor(uint32 Width,uint32 Height,uint8 * In,uint32 SrcPitch,FLinearColor * Out,FReadSurfaceDataFlags InFlags)
```

AST · строки 555–615

```
557 Если (InFlags.GetCompressionMode() == RCM_MinMax)
559   Цикл — for (uint32 Y = 0; Y < Height; Y++)
561     Объявляет — FFloat16* SrcPtr = (FFloat16*)(In + Y * SrcPitch);
562     Объявляет — FLinearColor* DestPtr = Out + Y * Width;
564     Цикл — for (uint32 X = 0; X < Width; X++)
566       Записывает в *DestPtr значение FLinearColor((float)SrcPtr[0], (float)SrcPtr[1], (float)SrcPtr[2], (float)SrcPtr[3])
567       Операция — ++DestPtr
568       Обновляет SrcPtr операцией += с 4
572 Иначе
574   Объявляет — FPlane MinValue(0.0f, 0.0f, 0.0f, 0.0f);
575   Объявляет — FPlane MaxValue(1.0f, 1.0f, 1.0f, 1.0f);
577   Вызывает check(sizeof(FFloat16) == sizeof(uint16))
579   Цикл — for (uint32 Y = 0; Y < Height; Y++)
581     Объявляет — FFloat16* SrcPtr = (FFloat16*)(In + Y * SrcPitch);
583     Цикл — for (uint32 X = 0; X < Width; X++)
585       Записывает в MinValue.X значение FMath::Min<float>(SrcPtr[0], MinValue.X)
586       Записывает в MinValue.Y значение FMath::Min<float>(SrcPtr[1], MinValue.Y)
587       Записывает в MinValue.Z значение FMath::Min<float>(SrcPtr[2], MinValue.Z)
588       Записывает в MinValue.W значение FMath::Min<float>(SrcPtr[3], MinValue.W)
589       Записывает в MaxValue.X значение FMath::Max<float>(SrcPtr[0], MaxValue.X)
590       Записывает в MaxValue.Y значение FMath::Max<float>(SrcPtr[1], MaxValue.Y)
591       Записывает в MaxValue.Z значение FMath::Max<float>(SrcPtr[2], MaxValue.Z)
592       Записывает в MaxValue.W значение FMath::Max<float>(SrcPtr[3], MaxValue.W)
593       Обновляет SrcPtr операцией += с 4
597   Цикл — for (uint32 Y = 0; Y < Height; Y++)
599     Объявляет — FFloat16* SrcPtr = (FFloat16*)(In + Y * SrcPitch);
600     Объявляет — FLinearColor* DestPtr = Out + Y * Width;
602     Цикл — for (uint32 X = 0; X < Width; X++)
604       Записывает в *DestPtr значение FLinearColor( (SrcPtr[0] - MinValue.X) / (MaxValue.X - MinValue.X), (SrcPtr[1] - MinValue.Y) / (MaxValue.Y - MinValue.Y), (SrcPtr[2] - MinValue.Z) / (MaxValue.Z - MinValue.Z), (SrcPtr[3] - MinValue.W) / (MaxValue.W - MinValue.W) )
610       Операция — ++DestPtr
611       Обновляет SrcPtr операцией += с 4
```

<a id="sym-1517595"></a>

## __anonbb21479a0111::ConvertRawR11G11B10FDataToFLinearColor

Source/Runtime/RHI/Public/RHISurfaceDataConversion.h, строка 618 · function

```
void __anonbb21479a0111::ConvertRawR11G11B10FDataToFLinearColor(uint32 Width,uint32 Height,uint8 * In,uint32 SrcPitch,FLinearColor * Out)
```

AST · строки 618–634

```
620 Вызывает check(sizeof(FFloat3Packed) == sizeof(uint32))
622 Цикл — for (uint32 Y = 0; Y < Height; Y++)
624   Объявляет — FFloat3Packed* SrcPtr = (FFloat3Packed*)(In + Y * SrcPitch);
625   Объявляет — FLinearColor* DestPtr = Out + Y * Width;
627   Цикл — for (uint32 X = 0; X < Width; X++)
629     Записывает в *DestPtr значение (*SrcPtr).ToLinearColor()
630     Операция — ++DestPtr
631     Операция — ++SrcPtr
```

<a id="sym-1517596"></a>

## __anonbb21479a0111::ConvertRawR32G32B32A32DataToFLinearColor

Source/Runtime/RHI/Public/RHISurfaceDataConversion.h, строка 636 · function

```
void __anonbb21479a0111::ConvertRawR32G32B32A32DataToFLinearColor(uint32 Width,uint32 Height,uint8 * In,uint32 SrcPitch,FLinearColor * Out,FReadSurfaceDataFlags InFlags)
```

AST · строки 636–690

```
638 Если (InFlags.GetCompressionMode() == RCM_MinMax)
641   Объявляет — FLinearColor* SrcPtr = (FLinearColor*)In;
642   Объявляет — FLinearColor* DestPtr = (FLinearColor*)Out;
643   Объявляет — const int32 ImageSize = sizeof(FLinearColor) * Height * Width;
645   Вызывает FMemory::Memcpy(DestPtr, SrcPtr, ImageSize)
647 Иначе
650   Объявляет — FPlane MinValue(0.0f, 0.0f, 0.0f, 0.0f);
651   Объявляет — FPlane MaxValue(1.0f, 1.0f, 1.0f, 1.0f);
653   Цикл — for (uint32 Y = 0; Y < Height; Y++)
655     Объявляет — float* SrcPtr = (float*)(In + Y * SrcPitch);
657     Цикл — for (uint32 X = 0; X < Width; X++)
659       Записывает в MinValue.X значение FMath::Min<float>(SrcPtr[0], MinValue.X)
660       Записывает в MinValue.Y значение FMath::Min<float>(SrcPtr[1], MinValue.Y)
661       Записывает в MinValue.Z значение FMath::Min<float>(SrcPtr[2], MinValue.Z)
662       Записывает в MinValue.W значение FMath::Min<float>(SrcPtr[3], MinValue.W)
663       Записывает в MaxValue.X значение FMath::Max<float>(SrcPtr[0], MaxValue.X)
664       Записывает в MaxValue.Y значение FMath::Max<float>(SrcPtr[1], MaxValue.Y)
665       Записывает в MaxValue.Z значение FMath::Max<float>(SrcPtr[2], MaxValue.Z)
666       Записывает в MaxValue.W значение FMath::Max<float>(SrcPtr[3], MaxValue.W)
667       Обновляет SrcPtr операцией += с 4
671   Объявляет — float* SrcPtr = (float*)In;
673   Цикл — for (uint32 Y = 0; Y < Height; Y++)
675     Объявляет — FLinearColor* DestPtr = Out + Y * Width;
677     Цикл — for (uint32 X = 0; X < Width; X++)
679       Записывает в *DestPtr значение FLinearColor( (SrcPtr[0] - MinValue.X) / (MaxValue.X - MinValue.X), (SrcPtr[1] - MinValue.Y) / (MaxValue.Y - MinValue.Y), (SrcPtr[2] - MinValue.Z) / (MaxValue.Z - MinValue.Z), (SrcPtr[3] - MinValue.W) / (MaxValue.W - MinValue.W) )
685       Операция — ++DestPtr
686       Обновляет SrcPtr операцией += с 4
```

<a id="sym-1517597"></a>

## __anonbb21479a0111::ConvertRawR24G8DataToFLinearColor

Source/Runtime/RHI/Public/RHISurfaceDataConversion.h, строка 692 · function

```
void __anonbb21479a0111::ConvertRawR24G8DataToFLinearColor(uint32 Width,uint32 Height,uint8 * In,uint32 SrcPitch,FLinearColor * Out,FReadSurfaceDataFlags InFlags)
```

AST · строки 692–711

```
695 Цикл — for (uint32 Y = 0; Y < Height; Y++)
697   Объявляет — uint32* SrcPtr = (uint32 *)In;
698   Объявляет — FLinearColor* DestPtr = Out + Y * Width;
700   Цикл — for (uint32 X = 0; X < Width; X++)
702     Объявляет — float DeviceStencil = 0.0f;
703     Записывает в DeviceStencil значение (float)((*SrcPtr & 0xFF000000) >> 24) / 255.0f
704     Объявляет — float DeviceZ = (*SrcPtr & 0xffffff) / (float)(1 << 24);
705     Объявляет — float LinearValue = FMath::Min(InFlags.ComputeNormalizedDepth(DeviceZ), 1.0f);
706     Записывает в *DestPtr значение FLinearColor(LinearValue, DeviceStencil, 0.0f, 0.0f)
707     Операция — ++DestPtr
708     Операция — ++SrcPtr
```

<a id="sym-1517598"></a>

## __anonbb21479a0111::ConvertRawDepthStencil64DataToFLinearColor

Source/Runtime/RHI/Public/RHISurfaceDataConversion.h, строка 713 · function

```
void __anonbb21479a0111::ConvertRawDepthStencil64DataToFLinearColor(uint32 Width,uint32 Height,uint8 * In,uint32 SrcPitch,FLinearColor * Out,FReadSurfaceDataFlags InFlags)
```

AST · строки 713–731

```
716 Цикл — for (uint32 Y = 0; Y < Height; Y++)
718   Объявляет — uint8* SrcStart = (uint8 *)(In + Y * SrcPitch);
719   Объявляет — FLinearColor* DestPtr = Out + Y * Width;
721   Цикл — for (uint32 X = 0; X < Width; X++)
723     Объявляет — float DeviceZ = *((float *)(SrcStart));
724     Объявляет — float LinearValue = FMath::Min(InFlags.ComputeNormalizedDepth(DeviceZ), 1.0f);
725     Объявляет — float DeviceStencil = (float)(*(SrcStart + 4)) / 255.0f;
726     Записывает в *DestPtr значение FLinearColor(LinearValue, DeviceStencil, 0.0f, 0.0f)
727     Обновляет SrcStart операцией += с 8
728     Операция — ++DestPtr
```

<a id="sym-1517599"></a>

## __anonbb21479a0111::ConvertRawR16G16B16A16DataToFLinearColor

Source/Runtime/RHI/Public/RHISurfaceDataConversion.h, строка 733 · function

```
void __anonbb21479a0111::ConvertRawR16G16B16A16DataToFLinearColor(uint32 Width,uint32 Height,uint8 * In,uint32 SrcPitch,FLinearColor * Out)
```

AST · строки 733–752

```
736 Цикл — for (uint32 Y = 0; Y < Height; Y++)
738   Объявляет — FRHIRGBA16* SrcPtr = (FRHIRGBA16*)(In + Y * SrcPitch);
739   Объявляет — FLinearColor* DestPtr = Out + Y * Width;
740   Цикл — for (uint32 X = 0; X < Width; X++)
742     Записывает в *DestPtr значение FLinearColor( (float)SrcPtr->R / 65535.0f, (float)SrcPtr->G / 65535.0f, (float)SrcPtr->B / 65535.0f, (float)SrcPtr->A / 65535.0f )
748     Операция — ++SrcPtr
749     Операция — ++DestPtr
```

<a id="sym-1517600"></a>

## __anonbb21479a0111::ConvertRawR16G16DataToFLinearColor

Source/Runtime/RHI/Public/RHISurfaceDataConversion.h, строка 754 · function

```
void __anonbb21479a0111::ConvertRawR16G16DataToFLinearColor(uint32 Width,uint32 Height,uint8 * In,uint32 SrcPitch,FLinearColor * Out)
```

AST · строки 754–771

```
757 Цикл — for (uint32 Y = 0; Y < Height; Y++)
759   Объявляет — FRHIRG16* SrcPtr = (FRHIRG16*)(In + Y * SrcPitch);
760   Объявляет — FLinearColor* DestPtr = Out + Y * Width;
761   Цикл — for (uint32 X = 0; X < Width; X++)
763     Записывает в *DestPtr значение FLinearColor( (float)SrcPtr->R / 65535.0f, (float)SrcPtr->G / 65535.0f, 0)
767     Операция — ++SrcPtr
768     Операция — ++DestPtr
```

<a id="sym-1517601"></a>

## __anonbb21479a0111::ConvertRAWSurfaceDataToFLinearColor

Source/Runtime/RHI/Public/RHISurfaceDataConversion.h, строка 773 · function

```
bool __anonbb21479a0111::ConvertRAWSurfaceDataToFLinearColor(EPixelFormat Format,uint32 Width,uint32 Height,uint8 * In,uint32 SrcPitch,FLinearColor * Out,FReadSurfaceDataFlags InFlags)
```

AST · строки 773–917

```
780 Если (Format == PF_G16 || Format == PF_R16_UINT )
782   Вызывает ConvertRawR16UDataToFLinearColor(Width, Height, In, SrcPitch, Out)
783   Возвращает true
785 Иначе
785   Если (Format == PF_R16F || Format == PF_R16F_FILTER)
787     Вызывает ConvertRawR16FDataToFLinearColor(Width, Height, In, SrcPitch, Out)
788     Возвращает true
790   Иначе
790     Если (Format == PF_R8G8B8A8)
792       Вызывает ConvertRawR8G8B8A8DataToFLinearColor(Width, Height, In, SrcPitch, Out)
793       Возвращает true
795     Иначе
795       Если (Format == PF_B8G8R8A8)
797         Вызывает ConvertRawB8G8R8A8DataToFLinearColor(Width, Height, In, SrcPitch, Out)
798         Возвращает true
800       Иначе
800         Если (Format == PF_A2B10G10R10)
802           Вызывает ConvertRawA2B10G10R10DataToFLinearColor(Width, Height, In, SrcPitch, Out)
803           Возвращает true
805         Иначе
805           Если (Format == PF_FloatRGBA)
807             Вызывает ConvertRawR16G16B16A16FDataToFLinearColor(Width, Height, In, SrcPitch, Out, InFlags)
808             Возвращает true
810           Иначе
810             Если (Format == PF_FloatRGB || Format == PF_FloatR11G11B10)
813               Вызывает check( GPixelFormats[Format].BlockBytes == 4 )
814               Вызывает ConvertRawR11G11B10FDataToFLinearColor(Width, Height, In, SrcPitch, Out)
815               Возвращает true
817             Иначе
817               Если (Format == PF_A32B32G32R32F)
819                 Вызывает ConvertRawR32G32B32A32DataToFLinearColor(Width, Height, In, SrcPitch, Out, InFlags)
820                 Возвращает true
822               Иначе
822                 Если ( Format == PF_D24 || ( (Format == PF_X24_G8 || Format == PF_DepthStencil ) && GPixelFormats[Format].BlockBytes == 4 ) )
827                   Вызывает ConvertRawR24G8DataToFLinearColor(Width, Height, In, SrcPitch, Out, InFlags)
828                   Возвращает true
830                 Иначе
830                   Если ( (Format == PF_X24_G8 || Format == PF_DepthStencil ) && GPixelFormats[Format].BlockBytes > 4 )
846                     Вызывает ConvertRawDepthStencil64DataToFLinearColor(Width, Height, In, SrcPitch, Out, InFlags)
847                     Возвращает true
849                   Иначе
849                     Если (Format == PF_A16B16G16R16)
851                       Вызывает ConvertRawR16G16B16A16DataToFLinearColor(Width, Height, In, SrcPitch, Out)
852                       Возвращает true
854                     Иначе
854                       Если (Format == PF_G16R16)
856                         Вызывает ConvertRawR16G16DataToFLinearColor(Width, Height, In, SrcPitch, Out)
857                         Возвращает true
859                       Иначе
859                         Если (Format == PF_G16R16F)
862                           Цикл — for (uint32 Y = 0; Y < Height; Y++)
864                             Объявляет — FFloat16 * SrcPtr = (FFloat16*)(In + Y * SrcPitch);
865                             Объявляет — FLinearColor* DestPtr = Out + Y * Width;
866                             Цикл — for (uint32 X = 0; X < Width; X++)
868                               Записывает в *DestPtr значение FLinearColor( SrcPtr[0].GetFloat(), SrcPtr[1].GetFloat(), 0.f,1.f)
869                               Обновляет SrcPtr операцией += с 2
870                               Операция — ++DestPtr
873                           Возвращает true
875                         Иначе
875                           Если (Format == PF_G32R32F)
880                             Цикл — for (uint32 Y = 0; Y < Height; Y++)
882                               Объявляет — float * SrcPtr = (float *)(In + Y * SrcPitch);
883                               Объявляет — FLinearColor* DestPtr = Out + Y * Width;
884                               Цикл — for (uint32 X = 0; X < Width; X++)
886                                 Записывает в *DestPtr значение FLinearColor( SrcPtr[0], SrcPtr[1], 0.f, 1.f )
887                                 Обновляет SrcPtr операцией += с 2
888                                 Операция — ++DestPtr
891                             Возвращает true
893                           Иначе
893                             Если (Format == PF_R32_FLOAT)
898                               Цикл — for (uint32 Y = 0; Y < Height; Y++)
900                                 Объявляет — float * SrcPtr = (float *)(In + Y * SrcPitch);
901                                 Объявляет — FLinearColor* DestPtr = Out + Y * Width;
902                                 Цикл — for (uint32 X = 0; X < Width; X++)
904                                   Записывает в *DestPtr значение FLinearColor( SrcPtr[0], 0.f, 0.f, 1.f )
905                                   Операция — ++SrcPtr
906                                   Операция — ++DestPtr
909                               Возвращает true
911                             Иначе
914                               Вызывает checkf(0, TEXT("Surface data to linear color conversion not supported for format %s"), GetPixelFormatString(Format))
915                               Возвращает false
```

<a id="sym-1517602"></a>

## __anonbb21479a0111::ConvertRAWSurfaceDataToFColor

Source/Runtime/RHI/Public/RHISurfaceDataConversion.h, строка 919 · function

```
bool __anonbb21479a0111::ConvertRAWSurfaceDataToFColor(EPixelFormat Format,uint32 Width,uint32 Height,uint8 * In,uint32 SrcPitch,FColor * Out,FReadSurfaceDataFlags InFlags)
```

AST · строки 919–989

```
921 Объявляет — bool bLinearToGamma = InFlags.GetLinearToGamma();
923 Если (Format == PF_G16 || Format == PF_R16_UINT)
925   Вызывает ConvertRawR16DataToFColor(Width, Height, In, SrcPitch, Out)
926   Возвращает true
928 Иначе
928   Если (Format == PF_R8G8B8A8)
930     Вызывает ConvertRawR8G8B8A8DataToFColor(Width, Height, In, SrcPitch, Out)
931     Возвращает true
933   Иначе
933     Если (Format == PF_B8G8R8A8)
935       Вызывает ConvertRawB8G8R8A8DataToFColor(Width, Height, In, SrcPitch, Out)
936       Возвращает true
938     Иначе
938       Если (Format == PF_A2B10G10R10)
940         Вызывает ConvertRawR10G10B10A2DataToFColor(Width, Height, In, SrcPitch, Out)
941         Возвращает true
943       Иначе
943         Если (Format == PF_FloatRGBA)
945           Вызывает ConvertRawR16G16B16A16FDataToFColor(Width, Height, In, SrcPitch, Out, bLinearToGamma)
946           Возвращает true
948         Иначе
948           Если (Format == PF_FloatRGB || Format == PF_FloatR11G11B10)
950             Вызывает ConvertRawR11G11B10DataToFColor(Width, Height, In, SrcPitch, Out, bLinearToGamma)
951             Возвращает true
953           Иначе
953             Если (Format == PF_A32B32G32R32F)
955               Вызывает ConvertRawR32G32B32A32DataToFColor(Width, Height, In, SrcPitch, Out, bLinearToGamma)
956               Возвращает true
958             Иначе
958               Если (Format == PF_D24 || ((Format == PF_X24_G8 || Format == PF_DepthStencil) && GPixelFormats[Format].BlockBytes == 4))
960                 Вызывает ConvertRawR24G8DataToFColor(Width, Height, In, SrcPitch, Out, InFlags)
961                 Возвращает true
963               Иначе
963                 Если (Format == PF_A16B16G16R16)
965                   Вызывает ConvertRawR16G16B16A16DataToFColor(Width, Height, In, SrcPitch, Out)
966                   Возвращает true
968                 Иначе
968                   Если (Format == PF_G16R16)
970                     Вызывает ConvertRawR16G16DataToFColor(Width, Height, In, SrcPitch, Out)
971                     Возвращает true
973                   Иначе
973                     Если (Format == PF_G8)
975                       Вызывает ConvertRawR8DataToFColor(Width, Height, In, SrcPitch, Out)
976                       Возвращает true
978                     Иначе
978                       Если (Format == PF_R8G8)
980                         Вызывает ConvertRawR8G8DataToFColor(Width, Height, In, SrcPitch, Out)
981                         Возвращает true
983                       Иначе
986                         Вызывает checkf(0, TEXT("Surface data to color conversion not supported for format %s"), GetPixelFormatString(Format))
987                         Возвращает false
```

<a id="sym-1517603"></a>

## __anonbb21479a0111::ConvertDXGIToFColor

Source/Runtime/RHI/Public/RHISurfaceDataConversion.h, строка 998 · function

```
bool __anonbb21479a0111::ConvertDXGIToFColor(DXGI_FORMAT Format,uint32 Width,uint32 Height,uint8 * In,uint32 SrcPitch,FColor * Out,FReadSurfaceDataFlags InFlags)
```

AST · строки 998–1055

```
1002 Объявляет — bool bLinearToGamma = InFlags.GetLinearToGamma();
1003 Выбор ветви — switch (Format)
1005   Ветка DXGI_FORMAT_R16_TYPELESS
1006   Ветка DXGI_FORMAT_R16_UNORM
1007     Вызывает ConvertRawR16DataToFColor(Width, Height, In, SrcPitch, Out)
1008     Возвращает true
1009   Ветка DXGI_FORMAT_R8G8B8A8_TYPELESS
1010   Ветка DXGI_FORMAT_R8G8B8A8_UNORM
1011   Ветка DXGI_FORMAT_R8G8B8A8_UNORM_SRGB
1012     Вызывает ConvertRawR8G8B8A8DataToFColor(Width, Height, In, SrcPitch, Out)
1013     Возвращает true
1014   Ветка DXGI_FORMAT_B8G8R8A8_TYPELESS
1015   Ветка DXGI_FORMAT_B8G8R8A8_UNORM
1016   Ветка DXGI_FORMAT_B8G8R8A8_UNORM_SRGB
1017     Вызывает ConvertRawB8G8R8A8DataToFColor(Width, Height, In, SrcPitch, Out)
1018     Возвращает true
1019   Ветка DXGI_FORMAT_R10G10B10A2_UNORM
1020     Вызывает ConvertRawR10G10B10A2DataToFColor(Width, Height, In, SrcPitch, Out)
1021     Возвращает true
1022   Ветка DXGI_FORMAT_R16G16B16A16_FLOAT
1023     Вызывает ConvertRawR16G16B16A16FDataToFColor(Width, Height, In, SrcPitch, Out, bLinearToGamma)
1024     Возвращает true
1025   Ветка DXGI_FORMAT_R11G11B10_FLOAT
1026     Вызывает ConvertRawR11G11B10DataToFColor(Width, Height, In, SrcPitch, Out, bLinearToGamma)
1027     Возвращает true
1028   Ветка DXGI_FORMAT_R9G9B9E5_SHAREDEXP
1029     Вызывает ConvertRawR9G9B9E5DataToFColor(Width, Height, In, SrcPitch, Out, bLinearToGamma)
1030     Возвращает true
1031   Ветка DXGI_FORMAT_R32G32B32A32_FLOAT
1032     Вызывает ConvertRawR32G32B32A32DataToFColor(Width, Height, In, SrcPitch, Out, bLinearToGamma)
1033     Возвращает true
1034   Ветка DXGI_FORMAT_R24G8_TYPELESS
1035     Вызывает ConvertRawR24G8DataToFColor(Width, Height, In, SrcPitch, Out, InFlags)
1036     Возвращает true
1037   Ветка DXGI_FORMAT_R32G8X24_TYPELESS
1038     Вызывает ConvertRawDepthStencil64DataToFColor(Width, Height, In, SrcPitch, Out, InFlags)
1039     Возвращает true
1040   Ветка DXGI_FORMAT_R16G16B16A16_UNORM
1041     Вызывает ConvertRawR16G16B16A16DataToFColor(Width, Height, In, SrcPitch, Out, bLinearToGamma)
1042     Возвращает true
1043   Ветка DXGI_FORMAT_R16G16_UNORM
1044     Вызывает ConvertRawR16G16DataToFColor(Width, Height, In, SrcPitch, Out)
1045     Возвращает true
1046   Ветка DXGI_FORMAT_R8_UNORM
1047     Вызывает ConvertRawR8DataToFColor(Width, Height, In, SrcPitch, Out)
1048     Возвращает true
1049   Ветка DXGI_FORMAT_R8G8_UNORM
1050     Вызывает ConvertRawR8G8DataToFColor(Width, Height, In, SrcPitch, Out)
1051     Возвращает true
1052   Ветка default
1053     Возвращает false
```

<a id="sym-1517604"></a>

## FRHITextureMinimalDesc::FRHITextureMinimalDesc

Source/Runtime/RHI/Public/RHITextureInitializer.h, строка 17 · prototype

```
FRHITextureMinimalDesc::FRHITextureMinimalDesc()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1517605"></a>

## FRHITextureMinimalDesc::FRHITextureMinimalDesc

Source/Runtime/RHI/Public/RHITextureInitializer.h, строка 18 · function

```
FRHITextureMinimalDesc::FRHITextureMinimalDesc(const FRHITextureDesc & InDesc)
```

AST · строки 18–25

```
19 Инициализирует — : Extent(InDesc.Extent) , Depth(InDesc.Depth) , ArraySize(InDesc.ArraySize) , Dimension(InDesc.Dimension) , Format(InDesc.Format)
24 Пустое тело функции.
```

<a id="sym-1517606"></a>

## FRHITextureSubresourceInitializer::WriteData

Source/Runtime/RHI/Public/RHITextureInitializer.h, строка 30 · function

```
void FRHITextureSubresourceInitializer::WriteData(const void * InSource,size_t InSize)
```

Передаёт управление FMemory::Memcpy с аргументами Data, InSource, InSize. Сам вызов записан как отдельная инструкция.

AST · строки 30–33

```
32 Вызывает FMemory::Memcpy(Data, InSource, InSize)
```

<a id="sym-1517607"></a>

## FRHITextureSubresourceInitializer::WriteColor

Source/Runtime/RHI/Public/RHITextureInitializer.h, строка 35 · function

```
void FRHITextureSubresourceInitializer::WriteColor(FColor InColor)
```

AST · строки 35–38

```
37 Вызывает WriteData(&InColor, sizeof(InColor))
```

<a id="sym-1517608"></a>

## FRHITextureInitializer::FRHITextureInitializer

Source/Runtime/RHI/Public/RHITextureInitializer.h, строка 51 · prototype

```
FRHITextureInitializer::FRHITextureInitializer()
```

Явное объявление · строки 51–51

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1517609"></a>

## FRHITextureInitializer::FRHITextureInitializer

Source/Runtime/RHI/Public/RHITextureInitializer.h, строка 52 · function

```
FRHITextureInitializer::FRHITextureInitializer(FRHITextureInitializer && InOther)
```

AST · строки 52–62

```
53 Инициализирует — : FinalizeCallback(MoveTemp(InOther.FinalizeCallback)) , GetSubresourceCallback(MoveTemp(InOther.GetSubresourceCallback)) , CommandList(InOther.CommandList) , Texture(InOther.Texture) , WritableData(InOther.WritableData) , WritableSize(InOther.WritableSize) , Desc(InOther.Desc)
61 Вызывает InOther.Reset()
```

<a id="sym-1517610"></a>

## FRHITextureInitializer::~FRHITextureInitializer

Source/Runtime/RHI/Public/RHITextureInitializer.h, строка 63 · function

```
FRHITextureInitializer::~FRHITextureInitializer()
```

AST · строки 63–69

```
65 Если (CommandList && Texture)
67   Вызывает RemovePendingTextureUpload()
```

<a id="sym-1517611"></a>

## FRHITextureInitializer::GetDesc

Source/Runtime/RHI/Public/RHITextureInitializer.h, строка 71 · function

```
const FRHITextureMinimalDesc & FRHITextureInitializer::GetDesc() const
```

Границы Ctags · строки 71–74

```
73 Возвращает Desc
```

<a id="sym-1517612"></a>

## FRHITextureInitializer::GetSubresource

Source/Runtime/RHI/Public/RHITextureInitializer.h, строка 84 · function

```
FRHITextureSubresourceInitializer FRHITextureInitializer::GetSubresource(FSubresourceIndex SubresourceIndex)
```

AST · строки 84–88

```
86 Вызывает checkf(GetSubresourceCallback, TEXT("Attempting to call GetSubresourceCallback when it is null, make sure you set your InitAction to Initializer."))
87 Возвращает GetSubresourceCallback(SubresourceIndex)
```

<a id="sym-1517613"></a>

## FRHITextureInitializer::GetTexture2DSubresource

Source/Runtime/RHI/Public/RHITextureInitializer.h, строка 91 · function

```
FRHITextureSubresourceInitializer FRHITextureInitializer::GetTexture2DSubresource(int32 MipIndex)
```

AST · строки 91–96

```
93 Объявляет — FSubresourceIndex SubresourceIndex;
94 Записывает в SubresourceIndex.MipIndex значение MipIndex
95 Возвращает GetSubresource(SubresourceIndex)
```

<a id="sym-1517614"></a>

## FRHITextureInitializer::GetTexture2DArraySubresource

Source/Runtime/RHI/Public/RHITextureInitializer.h, строка 99 · function

```
FRHITextureSubresourceInitializer FRHITextureInitializer::GetTexture2DArraySubresource(int32 ArrayIndex,int32 MipIndex)
```

AST · строки 99–105

```
101 Объявляет — FSubresourceIndex SubresourceIndex;
102 Записывает в SubresourceIndex.ArrayIndex значение ArrayIndex
103 Записывает в SubresourceIndex.MipIndex значение MipIndex
104 Возвращает GetSubresource(SubresourceIndex)
```

<a id="sym-1517615"></a>

## FRHITextureInitializer::GetTexture3DSubresource

Source/Runtime/RHI/Public/RHITextureInitializer.h, строка 108 · function

```
FRHITextureSubresourceInitializer FRHITextureInitializer::GetTexture3DSubresource(int32 MipIndex)
```

AST · строки 108–113

```
110 Объявляет — FSubresourceIndex SubresourceIndex;
111 Записывает в SubresourceIndex.MipIndex значение MipIndex
112 Возвращает GetSubresource(SubresourceIndex)
```

<a id="sym-1517616"></a>

## FRHITextureInitializer::GetTextureCubeSubresource

Source/Runtime/RHI/Public/RHITextureInitializer.h, строка 116 · function

```
FRHITextureSubresourceInitializer FRHITextureInitializer::GetTextureCubeSubresource(int32 FaceIndex,int32 MipIndex)
```

AST · строки 116–122

```
118 Объявляет — FSubresourceIndex SubresourceIndex;
119 Записывает в SubresourceIndex.FaceIndex значение FaceIndex
120 Записывает в SubresourceIndex.MipIndex значение MipIndex
121 Возвращает GetSubresource(SubresourceIndex)
```

<a id="sym-1517617"></a>

## FRHITextureInitializer::GetTextureCubeArraySubresource

Source/Runtime/RHI/Public/RHITextureInitializer.h, строка 125 · function

```
FRHITextureSubresourceInitializer FRHITextureInitializer::GetTextureCubeArraySubresource(int32 FaceIndex,int32 ArrayIndex,int32 MipIndex)
```

AST · строки 125–132

```
127 Объявляет — FSubresourceIndex SubresourceIndex;
128 Записывает в SubresourceIndex.FaceIndex значение FaceIndex
129 Записывает в SubresourceIndex.ArrayIndex значение ArrayIndex
130 Записывает в SubresourceIndex.MipIndex значение MipIndex
131 Возвращает GetSubresource(SubresourceIndex)
```

<a id="sym-1517618"></a>

## FRHITextureInitializer::Finalize

Source/Runtime/RHI/Public/RHITextureInitializer.h, строка 135 · prototype

```
FTextureRHIRef FRHITextureInitializer::Finalize()
```

[Разбор связанной реализации](symbols-1515.md#sym-1514270)

Комментарий исходника

```
'Finalizes' the initializer and returns the created FRHITexture. The initializer will be reset to an invalid state and should not be used after calling this.
```

<a id="sym-1517619"></a>

## FRHITextureInitializer::FRHITextureInitializer

Source/Runtime/RHI/Public/RHITextureInitializer.h, строка 145 · prototype

```
FRHITextureInitializer::FRHITextureInitializer(FRHICommandListBase & RHICmdList,FRHITexture * InTexture,void * InWritableData,uint64 InWritableSize,FFinalizeCallback && InFinalizeCallback,FGetSubresourceCallback && InGetSubresourceCallback)
```

Комментарий исходника

```
Should only be called by RHI derived types.
```

<a id="sym-1517620"></a>

## FRHITextureInitializer::RemovePendingTextureUpload

Source/Runtime/RHI/Public/RHITextureInitializer.h, строка 148 · prototype

```
void FRHITextureInitializer::RemovePendingTextureUpload()
```

[Разбор связанной реализации](symbols-1515.md#sym-1514271)

Комментарий исходника

```
Remove the texture from the command list. Has to be in cpp file to prevent circular header dependency.
```

<a id="sym-1517621"></a>

## FRHITextureInitializer::FRHITextureInitializer

Source/Runtime/RHI/Public/RHITextureInitializer.h, строка 151 · prototype

```
FRHITextureInitializer::FRHITextureInitializer(const FRHITextureInitializer &)
```

Явное объявление · строки 151–151

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1517622"></a>

## FRHITextureInitializer::operator =

Source/Runtime/RHI/Public/RHITextureInitializer.h, строка 152 · prototype

```
FRHITextureInitializer & FRHITextureInitializer::operator =(const FRHITextureInitializer &)
```

Явное объявление · строки 152–152

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1517623"></a>

## FRHITextureInitializer::operator =

Source/Runtime/RHI/Public/RHITextureInitializer.h, строка 153 · prototype

```
FRHITextureInitializer & FRHITextureInitializer::operator =(FRHITextureInitializer &&)
```

Явное объявление · строки 153–153

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1517624"></a>

## FRHITextureInitializer::Reset

Source/Runtime/RHI/Public/RHITextureInitializer.h, строка 155 · function

```
void FRHITextureInitializer::Reset()
```

AST · строки 155–164

```
157 Записывает в FinalizeCallback значение {}
158 Записывает в GetSubresourceCallback значение {}
159 Записывает в CommandList значение {}
160 Записывает в Texture значение {}
161 Записывает в WritableData значение {}
162 Записывает в WritableSize значение {}
163 Записывает в Desc значение FRHITextureMinimalDesc()
```

<a id="sym-1517625"></a>

## FRHITextureReference::FRHITextureReference

Source/Runtime/RHI/Public/RHITextureReference.h, строка 10 · prototype

```
FRHITextureReference::FRHITextureReference()
```

Явное объявление · строки 10–10

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1517626"></a>

## FRHITextureReference::FRHITextureReference

Source/Runtime/RHI/Public/RHITextureReference.h, строка 11 · prototype

```
FRHITextureReference::FRHITextureReference(FRHITexture * InReferencedTexture)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514272)

<a id="sym-1517627"></a>

## FRHITextureReference::FRHITextureReference

Source/Runtime/RHI/Public/RHITextureReference.h, строка 13 · prototype

```
FRHITextureReference::FRHITextureReference(FRHITexture * InReferencedTexture,FRHIDescriptorHandle InBindlessHandle)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514273)

<a id="sym-1517628"></a>

## FRHITextureReference::~FRHITextureReference

Source/Runtime/RHI/Public/RHITextureReference.h, строка 15 · prototype

```
FRHITextureReference::~FRHITextureReference()
```

[Разбор связанной реализации](symbols-1515.md#sym-1514274)

<a id="sym-1517629"></a>

## FRHITextureReference::GetTextureReference

Source/Runtime/RHI/Public/RHITextureReference.h, строка 17 · prototype

```
class:FRHITextureReference * FRHITextureReference::GetTextureReference()
```

[Разбор связанной реализации](symbols-1515.md#sym-1514275)

<a id="sym-1517630"></a>

## FRHITextureReference::GetDefaultBindlessHandle

Source/Runtime/RHI/Public/RHITextureReference.h, строка 18 · prototype

```
FRHIDescriptorHandle FRHITextureReference::GetDefaultBindlessHandle() const
```

[Разбор связанной реализации](symbols-1515.md#sym-1514276)

<a id="sym-1517631"></a>

## FRHITextureReference::GetNativeResource

Source/Runtime/RHI/Public/RHITextureReference.h, строка 20 · prototype

```
void * FRHITextureReference::GetNativeResource() const
```

[Разбор связанной реализации](symbols-1515.md#sym-1514277)

<a id="sym-1517632"></a>

## FRHITextureReference::GetNativeShaderResourceView

Source/Runtime/RHI/Public/RHITextureReference.h, строка 21 · prototype

```
void * FRHITextureReference::GetNativeShaderResourceView() const
```

[Разбор связанной реализации](symbols-1515.md#sym-1514278)

<a id="sym-1517633"></a>

## FRHITextureReference::GetTextureBaseRHI

Source/Runtime/RHI/Public/RHITextureReference.h, строка 22 · prototype

```
void * FRHITextureReference::GetTextureBaseRHI()
```

[Разбор связанной реализации](symbols-1515.md#sym-1514279)

<a id="sym-1517634"></a>

## FRHITextureReference::GetWriteMaskProperties

Source/Runtime/RHI/Public/RHITextureReference.h, строка 23 · prototype

```
void FRHITextureReference::GetWriteMaskProperties(void * & OutData,uint32 & OutSize)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514280)

<a id="sym-1517635"></a>

## FRHITextureReference::GetDesc

Source/Runtime/RHI/Public/RHITextureReference.h, строка 24 · prototype

```
const FRHITextureDesc & FRHITextureReference::GetDesc() const
```

[Разбор связанной реализации](symbols-1515.md#sym-1514282)

<a id="sym-1517636"></a>

## FRHITextureReference::GetTrackerResource

Source/Runtime/RHI/Public/RHITextureReference.h, строка 29 · prototype

```
RHIValidation::FResource * FRHITextureReference::GetTrackerResource()
```

[Разбор связанной реализации](symbols-1515.md#sym-1514281)

Комментарий исходника

```
Implement RHIValidation::FTextureResource::GetTrackerResource to use the tracker info
for the referenced texture.
```

<a id="sym-1517637"></a>

## FRHITextureReference::GetReferencedTexture

Source/Runtime/RHI/Public/RHITextureReference.h, строка 32 · function

```
FRHITexture * FRHITextureReference::GetReferencedTexture() const
```

Возвращает результат ReferencedTexture.GetReference без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–32

```
32 Возвращает ReferencedTexture.GetReference()
```

<a id="sym-1517638"></a>

## FRHITextureReference::GetDefaultTexture

Source/Runtime/RHI/Public/RHITextureReference.h, строка 34 · function

```
FRHITexture * FRHITextureReference::GetDefaultTexture()
```

AST · строки 34–34

```
34 Возвращает DefaultTexture
```

<a id="sym-1517639"></a>

## FRHITextureReference::GetBindlessHandle

Source/Runtime/RHI/Public/RHITextureReference.h, строка 37 · function

```
FRHIDescriptorHandle FRHITextureReference::GetBindlessHandle() const
```

AST · строки 37–37

```
37 Возвращает BindlessHandle
```

<a id="sym-1517640"></a>

## FRHITextureReference::IsBindless

Source/Runtime/RHI/Public/RHITextureReference.h, строка 38 · function

```
bool FRHITextureReference::IsBindless() const
```

AST · строки 38–38

```
38 Возвращает GetBindlessHandle().IsValid()
```

<a id="sym-1517641"></a>

## FRHITextureReference::SetTrackedAccessFromContext

Source/Runtime/RHI/Public/RHITextureReference.h, строка 45 · prototype

```
void FRHITextureReference::SetTrackedAccessFromContext(FRHITrackedAccess TrackedAccess)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514283)

Комментарий исходника

```
Only called from Platform Context
```

<a id="sym-1517642"></a>

## FRHITextureReference::SetReferencedTexture

Source/Runtime/RHI/Public/RHITextureReference.h, строка 48 · function

```
void FRHITextureReference::SetReferencedTexture(FRHITexture * InTexture)
```

Выполняет присваивание ReferencedTexture из InTexture. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 48–51

```
50 Записывает в ReferencedTexture значение InTexture
```

<a id="sym-1517643"></a>

## UE::RHITextureUtils::CalculateMipExtent

Source/Runtime/RHI/Public/RHITextureUtils.h, строка 9 · function

```
uint32 UE::RHITextureUtils::CalculateMipExtent(uint32 Extent,uint32 MipIndex)
```

AST · строки 9–12

```
11 Возвращает FMath::Max<uint32>(Extent >> MipIndex, 1)
```

<a id="sym-1517644"></a>

## UE::RHITextureUtils::CalculateMipBlockCount

Source/Runtime/RHI/Public/RHITextureUtils.h, строка 14 · function

```
uint32 UE::RHITextureUtils::CalculateMipBlockCount(uint32 Extent,uint32 MipIndex,uint32 BlockSize)
```

AST · строки 14–17

```
16 Возвращает FMath::Max<uint32>(1, FMath::DivideAndRoundUp(CalculateMipExtent(Extent, MipIndex), BlockSize))
```

<a id="sym-1517645"></a>

## UE::RHITextureUtils::CalculateMipBlockCounts

Source/Runtime/RHI/Public/RHITextureUtils.h, строка 19 · function

```
FUintVector3 UE::RHITextureUtils::CalculateMipBlockCounts(const FRHITextureDesc & Desc,uint32 MipIndex,const FPixelFormatInfo & PixelFormat)
```

AST · строки 19–26

```
21 Объявляет — const uint32 NumBlocksX = UE::RHITextureUtils::CalculateMipBlockCount(Desc.Extent.X, MipIndex, PixelFormat.BlockSizeX);
22 Объявляет — const uint32 NumBlocksY = UE::RHITextureUtils::CalculateMipBlockCount(Desc.Extent.Y, MipIndex, PixelFormat.BlockSizeY);
23 Объявляет — const uint32 NumBlocksZ = UE::RHITextureUtils::CalculateMipBlockCount(Desc.Depth, MipIndex, PixelFormat.BlockSizeZ);
25 Возвращает FUintVector3(NumBlocksX, NumBlocksY, NumBlocksZ)
```

<a id="sym-1517646"></a>

## UE::RHITextureUtils::CalculateMipBlockCounts

Source/Runtime/RHI/Public/RHITextureUtils.h, строка 28 · function

```
FUintVector3 UE::RHITextureUtils::CalculateMipBlockCounts(const FRHITextureDesc & Desc,uint32 MipIndex)
```

AST · строки 28–32

```
30 Объявляет — const FPixelFormatInfo& PixelFormat = GPixelFormats[Desc.Format];
31 Возвращает CalculateMipBlockCounts(Desc, MipIndex, PixelFormat)
```

<a id="sym-1517647"></a>

## UE::RHITextureUtils::CalculateMipExtents

Source/Runtime/RHI/Public/RHITextureUtils.h, строка 34 · function

```
FUintVector3 UE::RHITextureUtils::CalculateMipExtents(const FRHITextureDesc & Desc,uint32 MipIndex)
```

AST · строки 34–41

```
36 Возвращает FUintVector3( CalculateMipExtent(Desc.Extent.X, MipIndex), CalculateMipExtent(Desc.Extent.Y, MipIndex), CalculateMipExtent(Desc.Depth, MipIndex) )
```

<a id="sym-1517648"></a>

## UE::RHITextureUtils::CalculateTextureMipSize

Source/Runtime/RHI/Public/RHITextureUtils.h, строка 43 · function

```
uint64 UE::RHITextureUtils::CalculateTextureMipSize(const FRHITextureDesc & Desc,uint32 MipIndex,uint64 & OutStride)
```

AST · строки 43–53

```
45 Объявляет — const FPixelFormatInfo& PixelFormat = GPixelFormats[Desc.Format];
47 Объявляет — const FUintVector3 BlockCounts = CalculateMipBlockCounts(Desc, MipIndex, PixelFormat);
48 Объявляет — const uint64 MipStride = BlockCounts.X * PixelFormat.BlockBytes;
49 Объявляет — const uint64 SubresourceSize = MipStride * BlockCounts.Y * BlockCounts.Z;
51 Записывает в OutStride значение MipStride
52 Возвращает SubresourceSize
```

<a id="sym-1517649"></a>

## UE::RHITextureUtils::CalculateTextureMipSize

Source/Runtime/RHI/Public/RHITextureUtils.h, строка 55 · function

```
uint64 UE::RHITextureUtils::CalculateTextureMipSize(const FRHITextureDesc & Desc,uint32 MipIndex)
```

AST · строки 55–59

```
57 Объявляет — uint64 TempStride{};
58 Возвращает CalculateTextureMipSize(Desc, MipIndex, TempStride)
```

<a id="sym-1517650"></a>

## UE::RHITextureUtils::CalculateTexturePlaneSize

Source/Runtime/RHI/Public/RHITextureUtils.h, строка 61 · function

```
uint64 UE::RHITextureUtils::CalculateTexturePlaneSize(const FRHITextureDesc & Desc)
```

AST · строки 61–70

```
63 Объявляет — uint64 PlaneSize = 0;
64 Объявляет — uint64 MipStride = 0;
65 Цикл — for (uint32 MipIndex = 0; MipIndex < Desc.NumMips; MipIndex++)
67   Обновляет PlaneSize операцией += с CalculateTextureMipSize(Desc, MipIndex, MipStride)
69 Возвращает PlaneSize
```

<a id="sym-1517651"></a>

## UE::RHITextureUtils::CalculateTextureSize

Source/Runtime/RHI/Public/RHITextureUtils.h, строка 72 · function

```
uint64 UE::RHITextureUtils::CalculateTextureSize(const FRHITextureDesc & Desc)
```

AST · строки 72–77

```
74 Объявляет — const uint64 PlaneSize = CalculateTexturePlaneSize(Desc);
75 Объявляет — const uint64 FaceCount = Desc.IsTextureCube() ? 6 : 1;
76 Возвращает PlaneSize * Desc.ArraySize * Desc.Depth * FaceCount
```

<a id="sym-1517652"></a>

## UE::RHITextureUtils::SubresourceIndexToIndices

Source/Runtime/RHI/Public/RHITextureUtils.h, строка 79 · function

```
void UE::RHITextureUtils::SubresourceIndexToIndices(uint32 SubresourceIndex,uint32 NumMips,uint32 NumSlices,uint32 & OutFaceIndex,uint32 & OutArrayIndex,uint32 & OutMipIndex)
```

AST · строки 79–84

```
81 Записывает в OutMipIndex значение (SubresourceIndex % NumMips)
82 Записывает в OutArrayIndex значение (SubresourceIndex / NumMips) % NumSlices
83 Записывает в OutFaceIndex значение (SubresourceIndex / (NumMips % NumSlices))
```

<a id="sym-1517653"></a>

## UE::RHITextureUtils::CalculateSubresourceOffset

Source/Runtime/RHI/Public/RHITextureUtils.h, строка 86 · function

```
uint64 UE::RHITextureUtils::CalculateSubresourceOffset(const FRHITextureDesc & Desc,int32 FaceIndex,int32 ArrayIndex,int32 MipIndex,uint64 & OutStride,uint64 & OutSize)
```

AST · строки 86–118

```
88 Объявляет — const uint64 FaceCount = Desc.IsTextureCube() ? 6 : 1;
89 Объявляет — const uint64 PlaneIndex = FaceIndex + ArrayIndex * FaceCount;
91 Объявляет — uint64 PlaneSize = 0;
92 Если (PlaneIndex > 0)
94   Записывает в PlaneSize значение CalculateTexturePlaneSize(Desc)
97 Объявляет — const uint64 PlaneOffset = PlaneIndex * PlaneSize;
99 Объявляет — uint64 MipOffset = 0;
100 Объявляет — uint64 MipStride = 0;
102 Цикл — for (int32 Index = 0; Index <= MipIndex; Index++)
104   Объявляет — const uint64 MipSize = CalculateTextureMipSize(Desc, Index, MipStride);
106   Если (Index == MipIndex)
108     Записывает в OutSize значение MipSize
109     Записывает в OutStride значение MipStride
111   Иначе
113     Обновляет MipOffset операцией += с MipSize
117 Возвращает PlaneOffset + MipOffset
```

<a id="sym-1517654"></a>

## FRHITransientAllocationFences::GetAcquireFence

Source/Runtime/RHI/Public/RHITransientResourceAllocator.h, строка 26 · function

```
uint32 FRHITransientAllocationFences::GetAcquireFence(const FRHITransientAllocationFences & Discard,const FRHITransientAllocationFences & Acquire)
```

AST · строки 26–54

```
28 Вызывает check(Acquire.IsSinglePipeline())
30 Если (Discard.Graphics != Invalid)
33   Если (Discard.AsyncCompute == Invalid)
35     Возвращает Discard.Graphics
39   Если (Acquire.AsyncCompute != Invalid)
42     Возвращает Acquire.GraphicsForkJoin.Min
47 Если (Acquire.AsyncCompute != Invalid)
49   Возвращает Discard.AsyncCompute
53 Возвращает Discard.GraphicsForkJoin.Max
```

<a id="sym-1517655"></a>

## FRHITransientAllocationFences::Contains

Source/Runtime/RHI/Public/RHITransientResourceAllocator.h, строка 57 · function

```
bool FRHITransientAllocationFences::Contains(const FRHITransientAllocationFences & Discard,const FRHITransientAllocationFences & Acquire)
```

AST · строки 57–67

```
59 Возвращает Contains(Discard.GraphicsForkJoin, Acquire.Graphics) || Contains(Acquire.GraphicsForkJoin, Discard.Graphics) || // We have to discard on the graphics pipe, which means we can't alias with async compute resources that have a graphics fork pass earlier than the discard join pass. (GRHIGlobals.NeedsTransientDiscardOnGraphicsWorkaround && Discard.GetPipelines() == ERHIPipeline::All && Acquire.GetPipelines() == ERHIPipeline::AsyncCompute && Acquire.GraphicsForkJoin.Min < Discard.GraphicsForkJoin.Max)
```

<a id="sym-1517656"></a>

## FRHITransientAllocationFences::FRHITransientAllocationFences

Source/Runtime/RHI/Public/RHITransientResourceAllocator.h, строка 69 · prototype

```
FRHITransientAllocationFences::FRHITransientAllocationFences()
```

Явное объявление · строки 69–69

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1517657"></a>

## FRHITransientAllocationFences::FRHITransientAllocationFences

Source/Runtime/RHI/Public/RHITransientResourceAllocator.h, строка 72 · function

```
FRHITransientAllocationFences::FRHITransientAllocationFences(ERHIPipeline InPipelines)
```

AST · строки 72–74

```
73 Инициализирует — : Pipelines(InPipelines)
74 Пустое тело функции.
```

<a id="sym-1517658"></a>

## FRHITransientAllocationFences::SetGraphics

Source/Runtime/RHI/Public/RHITransientResourceAllocator.h, строка 76 · function

```
void FRHITransientAllocationFences::SetGraphics(uint32 InGraphics)
```

AST · строки 76–81

```
78 Вызывает check(EnumHasAnyFlags(Pipelines, ERHIPipeline::Graphics))
79 Вызывает check(!GraphicsForkJoin.IsValid() || Contains(GraphicsForkJoin, InGraphics))
80 Записывает в Graphics значение InGraphics
```

<a id="sym-1517659"></a>

## FRHITransientAllocationFences::SetAsyncCompute

Source/Runtime/RHI/Public/RHITransientResourceAllocator.h, строка 83 · function

```
void FRHITransientAllocationFences::SetAsyncCompute(uint32 InAsyncCompute,TInterval<uint32> InGraphicsForkJoin)
```

AST · строки 83–90

```
85 Вызывает check(EnumHasAnyFlags(Pipelines, ERHIPipeline::AsyncCompute))
86 Вызывает check(InGraphicsForkJoin.IsValid() && Contains(InGraphicsForkJoin, InAsyncCompute))
87 Вызывает check(Graphics == Invalid || Contains(InGraphicsForkJoin, Graphics))
88 Записывает в AsyncCompute значение InAsyncCompute
89 Записывает в GraphicsForkJoin значение InGraphicsForkJoin
```

<a id="sym-1517660"></a>

## FRHITransientAllocationFences::GetPipelines

Source/Runtime/RHI/Public/RHITransientResourceAllocator.h, строка 92 · function

```
ERHIPipeline FRHITransientAllocationFences::GetPipelines() const
```

AST · строки 92–95

```
94 Возвращает Pipelines
```

<a id="sym-1517661"></a>

## FRHITransientAllocationFences::GetSinglePipeline

Source/Runtime/RHI/Public/RHITransientResourceAllocator.h, строка 97 · function

```
uint32 FRHITransientAllocationFences::GetSinglePipeline() const
```

AST · строки 97–101

```
99 Вызывает check(IsSinglePipeline())
100 Возвращает Graphics != Invalid ? Graphics : AsyncCompute
```

<a id="sym-1517662"></a>

## FRHITransientAllocationFences::IsSinglePipeline

Source/Runtime/RHI/Public/RHITransientResourceAllocator.h, строка 103 · function

```
bool FRHITransientAllocationFences::IsSinglePipeline() const
```

Результат определяет оператор != для левого операнда Pipelines и правого операнда ERHIPipeline::All.

AST · строки 103–106

```
105 Возвращает Pipelines != ERHIPipeline::All
```

<a id="sym-1517663"></a>

## FRHITransientAllocationFences::Contains

Source/Runtime/RHI/Public/RHITransientResourceAllocator.h, строка 109 · function

```
bool FRHITransientAllocationFences::Contains(TInterval<uint32> Interval,uint32 Element)
```

AST · строки 109–112

```
111 Возвращает Interval.IsValid() && Element > Interval.Min && Element < Interval.Max
```

<a id="sym-1517664"></a>

## FRHITransientPagePoolAllocation::IsValid

Source/Runtime/RHI/Public/RHITransientResourceAllocator.h, строка 133 · function

```
bool FRHITransientPagePoolAllocation::IsValid() const
```

Результат определяет оператор != для левого операнда Pool и правого операнда nullptr.

AST · строки 133–133

```
133 Возвращает Pool != nullptr
```

<a id="sym-1517665"></a>

## FRHITransientHeapAllocation::IsValid

Source/Runtime/RHI/Public/RHITransientResourceAllocator.h, строка 162 · function

```
bool FRHITransientHeapAllocation::IsValid() const
```

Результат определяет оператор != для левого операнда Size и правого операнда 0.

AST · строки 162–162

```
162 Возвращает Size != 0
```

<a id="sym-1517666"></a>

## FRHITransientResource::FRHITransientResource

Source/Runtime/RHI/Public/RHITransientResourceAllocator.h, строка 202 · prototype

```
FRHITransientResource::FRHITransientResource(FRHIResource * InResource,uint64 InGpuVirtualAddress,uint64 InHash,uint64 InSize,ERHITransientAllocationType InAllocationType,ERHITransientResourceType InResourceType)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514310)

<a id="sym-1517667"></a>

## FRHITransientResource::FRHITransientResource

Source/Runtime/RHI/Public/RHITransientResourceAllocator.h, строка 210 · prototype

```
FRHITransientResource::FRHITransientResource(const FResourceTask & InResourceTask,uint64 InHash,uint64 InSize,ERHITransientAllocationType InAllocationType,ERHITransientResourceType InResourceType)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514311)

<a id="sym-1517668"></a>

## FRHITransientResource::~FRHITransientResource

Source/Runtime/RHI/Public/RHITransientResourceAllocator.h, строка 217 · prototype

```
FRHITransientResource::~FRHITransientResource()
```

[Разбор связанной реализации](symbols-1515.md#sym-1514312)

<a id="sym-1517669"></a>

## FRHITransientResource::Acquire

Source/Runtime/RHI/Public/RHITransientResourceAllocator.h, строка 222 · function

```
void FRHITransientResource::Acquire(const TCHAR * InName,uint32 InAcquirePassIndex,ERHIPipeline InAcquirePipeline,uint64 InAllocatorCycle)
```

AST · строки 222–232

```
224 Записывает в Name значение InName
225 Записывает в AcquirePasses значение TInterval<uint32>(0, InAcquirePassIndex)
226 Записывает в DiscardPass значение kInvalidPassIndex
227 Записывает в bAcquired значение true
228 Записывает в AcquirePipeline значение InAcquirePipeline
229 Записывает в AcquireCycle значение InAllocatorCycle
230 Операция — AcquireCount++
231 Вызывает AliasingOverlaps.Reset()
```

<a id="sym-1517670"></a>

## FRHITransientResource::Discard

Source/Runtime/RHI/Public/RHITransientResourceAllocator.h, строка 234 · function

```
void FRHITransientResource::Discard(const FRHITransientAllocationFences & Fences)
```

AST · строки 234–242

```
236 Записывает в bAcquired значение false
238 Если (GRHIGlobals.NeedsTransientDiscardOnGraphicsWorkaround && !Fences.IsSinglePipeline())
240   Записывает в bDiscardOnGraphicsWorkaround значение true
```

<a id="sym-1517671"></a>

## FRHITransientResource::AddAliasingOverlap

Source/Runtime/RHI/Public/RHITransientResourceAllocator.h, строка 244 · function

```
void FRHITransientResource::AddAliasingOverlap(FRHITransientResource * InBeforeResource,uint32 InAcquirePassIndex)
```

AST · строки 244–266

```
246 Вызывает check(!InBeforeResource->IsAcquired())
249 Если (GRHIValidationEnabled)
251   Вызывает AliasingOverlaps.Emplace(InBeforeResource->GetRHI(), InBeforeResource->IsTexture() ? FRHITransientAliasingOverlap::EType::Texture : FRHITransientAliasingOverlap::EType::Buffer)
254 Записывает в AcquirePasses.Min значение FMath::Max(AcquirePasses.Min, InAcquirePassIndex)
256 Если (AcquirePipeline == ERHIPipeline::AsyncCompute && InBeforeResource->bDiscardOnGraphicsWorkaround)
258   Записывает в InBeforeResource->DiscardPass значение FMath::Min(InBeforeResource->DiscardPass, AcquirePasses.Min)
260 Иначе
262   Записывает в InBeforeResource->DiscardPass значение FMath::Min(InBeforeResource->DiscardPass, AcquirePasses.Max)
265 Вызывает check(AcquirePasses.Min <= AcquirePasses.Max)
```

<a id="sym-1517672"></a>

## FRHITransientResource::Finish

Source/Runtime/RHI/Public/RHITransientResourceAllocator.h, строка 268 · function

```
void FRHITransientResource::Finish(FRHICommandListBase & RHICmdList)
```

AST · строки 268–278

```
270 Если (ResourceTask.IsValid())
272   Объявляет — FResourceTaskResult Result = MoveTemp(ResourceTask.GetResult());
273   Записывает в Resource значение MoveTemp(Result.Resource)
274   Записывает в GpuVirtualAddress значение Result.GpuVirtualAddress
275   Записывает в ResourceTask значение {}
277 Вызывает BindDebugLabelName(RHICmdList)
```

<a id="sym-1517673"></a>

## FRHITransientResource::GetHeapAllocation

Source/Runtime/RHI/Public/RHITransientResourceAllocator.h, строка 280 · function

```
FRHITransientHeapAllocation & FRHITransientResource::GetHeapAllocation()
```

Границы Ctags · строки 280–284

```
282 Вызывает check(AllocationType == ERHITransientAllocationType::Heap)
283 Возвращает HeapAllocation
```

<a id="sym-1517674"></a>

## FRHITransientResource::GetHeapAllocation

Source/Runtime/RHI/Public/RHITransientResourceAllocator.h, строка 286 · function

```
const FRHITransientHeapAllocation & FRHITransientResource::GetHeapAllocation() const
```

Границы Ctags · строки 286–290

```
288 Вызывает check(AllocationType == ERHITransientAllocationType::Heap)
289 Возвращает HeapAllocation
```

<a id="sym-1517675"></a>

## FRHITransientResource::GetPageAllocation

Source/Runtime/RHI/Public/RHITransientResourceAllocator.h, строка 292 · function

```
FRHITransientPageAllocation & FRHITransientResource::GetPageAllocation()
```

Границы Ctags · строки 292–296

```
294 Вызывает check(IsPageAllocated())
295 Возвращает PageAllocation
```

<a id="sym-1517676"></a>

## FRHITransientResource::GetPageAllocation

Source/Runtime/RHI/Public/RHITransientResourceAllocator.h, строка 298 · function

```
const FRHITransientPageAllocation & FRHITransientResource::GetPageAllocation() const
```

Границы Ctags · строки 298–302

```
300 Вызывает check(IsPageAllocated())
301 Возвращает PageAllocation
```

<a id="sym-1517677"></a>

## FRHITransientResource::GetRHI

Source/Runtime/RHI/Public/RHITransientResourceAllocator.h, строка 307 · function

```
FRHIResource * FRHITransientResource::GetRHI() const
```

AST · строки 307–307

```
307 Вызывает check(!ResourceTask.IsValid())
307 Возвращает Resource
```

<a id="sym-1517678"></a>

## FRHITransientResource::GetGpuVirtualAddress

Source/Runtime/RHI/Public/RHITransientResourceAllocator.h, строка 310 · function

```
uint64 FRHITransientResource::GetGpuVirtualAddress() const
```

AST · строки 310–310

```
310 Возвращает GpuVirtualAddress
```

<a id="sym-1517679"></a>

## FRHITransientResource::HasResourceTask

Source/Runtime/RHI/Public/RHITransientResourceAllocator.h, строка 313 · function

```
bool FRHITransientResource::HasResourceTask() const
```

Возвращает результат ResourceTask.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 313–313

```
313 Возвращает ResourceTask.IsValid()
```

<a id="sym-1517680"></a>

## FRHITransientResource::GetName

Source/Runtime/RHI/Public/RHITransientResourceAllocator.h, строка 316 · function

```
const TCHAR * FRHITransientResource::GetName() const
```

AST · строки 316–316

```
316 Возвращает Name
```

<a id="sym-1517681"></a>

## FRHITransientResource::GetHash

Source/Runtime/RHI/Public/RHITransientResourceAllocator.h, строка 319 · function

```
uint64 FRHITransientResource::GetHash() const
```

AST · строки 319–319

```
319 Возвращает Hash
```

<a id="sym-1517682"></a>

## FRHITransientResource::GetSize

Source/Runtime/RHI/Public/RHITransientResourceAllocator.h, строка 322 · function

```
uint64 FRHITransientResource::GetSize() const
```

AST · строки 322–322

```
322 Возвращает Size
```

<a id="sym-1517683"></a>

## FRHITransientResource::GetAcquireCycle

Source/Runtime/RHI/Public/RHITransientResourceAllocator.h, строка 325 · function

```
uint64 FRHITransientResource::GetAcquireCycle() const
```

AST · строки 325–325

```
325 Возвращает AcquireCycle
```

<a id="sym-1517684"></a>

## FRHITransientResource::GetAcquireCount

Source/Runtime/RHI/Public/RHITransientResourceAllocator.h, строка 328 · function

```
uint32 FRHITransientResource::GetAcquireCount() const
```

AST · строки 328–328

```
328 Возвращает AcquireCount
```

<a id="sym-1517685"></a>

## FRHITransientResource::GetAliasingOverlaps

Source/Runtime/RHI/Public/RHITransientResourceAllocator.h, строка 331 · function

```
TConstArrayView<FRHITransientAliasingOverlap> FRHITransientResource::GetAliasingOverlaps() const
```

AST · строки 331–331

```
331 Возвращает AliasingOverlaps
```

<a id="sym-1517686"></a>

## FRHITransientResource::GetAcquirePass

Source/Runtime/RHI/Public/RHITransientResourceAllocator.h, строка 334 · function

```
uint32 FRHITransientResource::GetAcquirePass() const
```

AST · строки 334–334

```
334 Возвращает AcquirePasses.Min
```

<a id="sym-1517687"></a>

## FRHITransientResource::GetDiscardPass

Source/Runtime/RHI/Public/RHITransientResourceAllocator.h, строка 337 · function

```
uint32 FRHITransientResource::GetDiscardPass() const
```

AST · строки 337–337

```
337 Возвращает DiscardPass
```

<a id="sym-1517688"></a>

## FRHITransientResource::IsAcquired

Source/Runtime/RHI/Public/RHITransientResourceAllocator.h, строка 340 · function

```
bool FRHITransientResource::IsAcquired() const
```

AST · строки 340–340

```
340 Возвращает bAcquired
```

<a id="sym-1517689"></a>

## FRHITransientResource::IsDiscarded

Source/Runtime/RHI/Public/RHITransientResourceAllocator.h, строка 341 · function

```
bool FRHITransientResource::IsDiscarded() const
```

Возвращает результат применения оператора ! к bAcquired.

AST · строки 341–341

```
341 Возвращает !bAcquired
```

<a id="sym-1517690"></a>

## FRHITransientResource::GetResourceType

Source/Runtime/RHI/Public/RHITransientResourceAllocator.h, строка 343 · function

```
ERHITransientResourceType FRHITransientResource::GetResourceType() const
```

AST · строки 343–343

```
343 Возвращает ResourceType
```

<a id="sym-1517691"></a>

## FRHITransientResource::IsTexture

Source/Runtime/RHI/Public/RHITransientResourceAllocator.h, строка 345 · function

```
bool FRHITransientResource::IsTexture() const
```

Результат определяет оператор == для левого операнда ResourceType и правого операнда ERHITransientResourceType::Texture.

AST · строки 345–345

```
345 Возвращает ResourceType == ERHITransientResourceType::Texture
```

<a id="sym-1517692"></a>

## FRHITransientResource::IsBuffer

Source/Runtime/RHI/Public/RHITransientResourceAllocator.h, строка 346 · function

```
bool FRHITransientResource::IsBuffer() const
```

Результат определяет оператор == для левого операнда ResourceType и правого операнда ERHITransientResourceType::Buffer.

AST · строки 346–346

```
346 Возвращает ResourceType == ERHITransientResourceType::Buffer
```

<a id="sym-1517693"></a>

## FRHITransientResource::GetAllocationType

Source/Runtime/RHI/Public/RHITransientResourceAllocator.h, строка 348 · function

```
ERHITransientAllocationType FRHITransientResource::GetAllocationType() const
```

AST · строки 348–348

```
348 Возвращает AllocationType
```

<a id="sym-1517694"></a>

## FRHITransientResource::IsHeapAllocated

Source/Runtime/RHI/Public/RHITransientResourceAllocator.h, строка 350 · function

```
bool FRHITransientResource::IsHeapAllocated() const
```

Результат определяет оператор == для левого операнда AllocationType и правого операнда ERHITransientAllocationType::Heap.

AST · строки 350–350

```
350 Возвращает AllocationType == ERHITransientAllocationType::Heap
```

<a id="sym-1517695"></a>

## FRHITransientResource::IsPageAllocated

Source/Runtime/RHI/Public/RHITransientResourceAllocator.h, строка 351 · function

```
bool FRHITransientResource::IsPageAllocated() const
```

Результат определяет оператор == для левого операнда AllocationType и правого операнда ERHITransientAllocationType::Page.

AST · строки 351–351

```
351 Возвращает AllocationType == ERHITransientAllocationType::Page
```

<a id="sym-1517696"></a>

## FRHITransientResource::BindDebugLabelName

Source/Runtime/RHI/Public/RHITransientResourceAllocator.h, строка 354 · prototype

```
void FRHITransientResource::BindDebugLabelName(FRHICommandListBase & RHICmdList)
```

Явное объявление · строки 354–354

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1517697"></a>

## FRHITransientTexture::FRHITransientTexture

Source/Runtime/RHI/Public/RHITransientResourceAllocator.h, строка 401 · prototype

```
FRHITransientTexture::FRHITransientTexture(const FResourceTask & InResourceTask,uint64 InHash,uint64 InSize,ERHITransientAllocationType InAllocationType,const FRHITextureCreateInfo & InCreateInfo)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514313)

<a id="sym-1517698"></a>

## FRHITransientTexture::FRHITransientTexture

Source/Runtime/RHI/Public/RHITransientResourceAllocator.h, строка 408 · prototype

```
FRHITransientTexture::FRHITransientTexture(FRHIResource * InTexture,uint64 InGpuVirtualAddress,uint64 InHash,uint64 InSize,ERHITransientAllocationType InAllocationType,const FRHITextureCreateInfo & InCreateInfo)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514314)

<a id="sym-1517699"></a>

## FRHITransientTexture::~FRHITransientTexture

Source/Runtime/RHI/Public/RHITransientResourceAllocator.h, строка 416 · prototype

```
FRHITransientTexture::~FRHITransientTexture()
```

[Разбор связанной реализации](symbols-1515.md#sym-1514315)

<a id="sym-1517700"></a>

## FRHITransientTexture::GetRHI

Source/Runtime/RHI/Public/RHITransientResourceAllocator.h, строка 419 · function

```
FRHITexture * FRHITransientTexture::GetRHI() const
```

AST · строки 419–419

```
419 Возвращает static_cast<FRHITexture*>(FRHITransientResource::GetRHI())
```

<a id="sym-1517701"></a>

## FRHITransientTexture::GetCreateInfo

Source/Runtime/RHI/Public/RHITransientResourceAllocator.h, строка 422 · function

```
const FRHITextureCreateInfo & FRHITransientTexture::GetCreateInfo() const
```

Границы Ctags · строки 422–422

```
422 Возвращает CreateInfo
```

<a id="sym-1517702"></a>

## FRHITransientTexture::GetOrCreateUAV

Source/Runtime/RHI/Public/RHITransientResourceAllocator.h, строка 425 · function

```
FRHIUnorderedAccessView * FRHITransientTexture::GetOrCreateUAV(FRHICommandListBase & RHICmdList,const FRHITextureUAVCreateInfo & InCreateInfo)
```

AST · строки 425–425

```
425 Возвращает ViewCache.GetOrCreateUAV(RHICmdList, GetRHI(), InCreateInfo)
```

<a id="sym-1517703"></a>

## FRHITransientTexture::GetOrCreateSRV

Source/Runtime/RHI/Public/RHITransientResourceAllocator.h, строка 428 · function

```
FRHIShaderResourceView * FRHITransientTexture::GetOrCreateSRV(FRHICommandListBase & RHICmdList,const FRHITextureSRVCreateInfo & InCreateInfo)
```

AST · строки 428–428

```
428 Возвращает ViewCache.GetOrCreateSRV(RHICmdList, GetRHI(), InCreateInfo)
```

<a id="sym-1517704"></a>

## FRHITransientTexture::BindDebugLabelName

Source/Runtime/RHI/Public/RHITransientResourceAllocator.h, строка 437 · prototype

```
void FRHITransientTexture::BindDebugLabelName(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513988)

<a id="sym-1517705"></a>

## FRHITransientBuffer::FRHITransientBuffer

Source/Runtime/RHI/Public/RHITransientResourceAllocator.h, строка 443 · function

```
FRHITransientBuffer::FRHITransientBuffer(const FResourceTask & InResourceTask,uint64 InHash,uint64 InSize,ERHITransientAllocationType InAllocationType,const FRHIBufferCreateInfo & InCreateInfo)
```

AST · строки 443–451

```
449 Инициализирует — : FRHITransientResource(InResourceTask, InHash, InSize, InAllocationType, ERHITransientResourceType::Buffer) , CreateInfo(InCreateInfo)
451 Пустое тело функции.
```

<a id="sym-1517706"></a>

## FRHITransientBuffer::FRHITransientBuffer

Source/Runtime/RHI/Public/RHITransientResourceAllocator.h, строка 453 · function

```
FRHITransientBuffer::FRHITransientBuffer(FRHIResource * InBuffer,uint64 InGpuVirtualAddress,uint64 InHash,uint64 InSize,ERHITransientAllocationType InAllocationType,const FRHIBufferCreateInfo & InCreateInfo)
```

AST · строки 453–462

```
460 Инициализирует — : FRHITransientResource(InBuffer, InGpuVirtualAddress, InHash, InSize, InAllocationType, ERHITransientResourceType::Buffer) , CreateInfo(InCreateInfo)
462 Пустое тело функции.
```

<a id="sym-1517707"></a>

## FRHITransientBuffer::~FRHITransientBuffer

Source/Runtime/RHI/Public/RHITransientResourceAllocator.h, строка 464 · prototype

```
FRHITransientBuffer::~FRHITransientBuffer()
```

[Разбор связанной реализации](symbols-1515.md#sym-1514316)

<a id="sym-1517708"></a>

## FRHITransientBuffer::GetRHI

Source/Runtime/RHI/Public/RHITransientResourceAllocator.h, строка 467 · function

```
FRHIBuffer * FRHITransientBuffer::GetRHI() const
```

AST · строки 467–467

```
467 Возвращает static_cast<FRHIBuffer*>(FRHITransientResource::GetRHI())
```

<a id="sym-1517709"></a>

## FRHITransientBuffer::GetCreateInfo

Source/Runtime/RHI/Public/RHITransientResourceAllocator.h, строка 470 · function

```
const FRHIBufferCreateInfo & FRHITransientBuffer::GetCreateInfo() const
```

Границы Ctags · строки 470–470

```
470 Возвращает CreateInfo
```

<a id="sym-1517710"></a>

## FRHITransientBuffer::GetOrCreateUAV

Source/Runtime/RHI/Public/RHITransientResourceAllocator.h, строка 473 · function

```
FRHIUnorderedAccessView * FRHITransientBuffer::GetOrCreateUAV(FRHICommandListBase & RHICmdList,const FRHIBufferUAVCreateInfo & InCreateInfo)
```

AST · строки 473–473

```
473 Возвращает ViewCache.GetOrCreateUAV(RHICmdList, GetRHI(), InCreateInfo)
```

<a id="sym-1517711"></a>

## FRHITransientBuffer::GetOrCreateSRV

Source/Runtime/RHI/Public/RHITransientResourceAllocator.h, строка 476 · function

```
FRHIShaderResourceView * FRHITransientBuffer::GetOrCreateSRV(FRHICommandListBase & RHICmdList,const FRHIBufferSRVCreateInfo & InCreateInfo)
```

AST · строки 476–476

```
476 Возвращает ViewCache.GetOrCreateSRV(RHICmdList, GetRHI(), InCreateInfo)
```

<a id="sym-1517712"></a>

## FRHITransientBuffer::BindDebugLabelName

Source/Runtime/RHI/Public/RHITransientResourceAllocator.h, строка 485 · prototype

```
void FRHITransientBuffer::BindDebugLabelName(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1514.md#sym-1513989)

<a id="sym-1517713"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/RHI/Public/RHITransientResourceAllocator.h, строка 524 · prototype

```
ENUM_CLASS_FLAGS(FRHITransientAllocationStats::EMemoryRangeFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1517714"></a>

## IRHITransientResourceAllocator::~IRHITransientResourceAllocator

Source/Runtime/RHI/Public/RHITransientResourceAllocator.h, строка 538 · prototype

```
IRHITransientResourceAllocator::~IRHITransientResourceAllocator()
```

Явное объявление · строки 538–538

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1517715"></a>

## IRHITransientResourceAllocator::SupportsResourceType

Source/Runtime/RHI/Public/RHITransientResourceAllocator.h, строка 541 · prototype

```
bool IRHITransientResourceAllocator::SupportsResourceType(ERHITransientResourceType Type) const
```

Явное объявление · строки 541–541

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1517716"></a>

## IRHITransientResourceAllocator::SetCreateMode

Source/Runtime/RHI/Public/RHITransientResourceAllocator.h, строка 544 · function

```
void IRHITransientResourceAllocator::SetCreateMode(ERHITransientResourceCreateMode CreateMode)
```

Границы Ctags · строки 544–544

```
544 Пустое тело функции.
```

<a id="sym-1517717"></a>

## IRHITransientResourceAllocator::CreateTexture

Source/Runtime/RHI/Public/RHITransientResourceAllocator.h, строка 547 · prototype

```
FRHITransientTexture * IRHITransientResourceAllocator::CreateTexture(const FRHITextureCreateInfo & CreateInfo,const TCHAR * DebugName,const FRHITransientAllocationFences & Fences)
```

Явное объявление · строки 547–547

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1517718"></a>

## IRHITransientResourceAllocator::CreateBuffer

Source/Runtime/RHI/Public/RHITransientResourceAllocator.h, строка 548 · prototype

```
FRHITransientBuffer * IRHITransientResourceAllocator::CreateBuffer(const FRHIBufferCreateInfo & CreateInfo,const TCHAR * DebugName,const FRHITransientAllocationFences & Fences)
```

Явное объявление · строки 548–548

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1517719"></a>

## IRHITransientResourceAllocator::DeallocateMemory

Source/Runtime/RHI/Public/RHITransientResourceAllocator.h, строка 551 · prototype

```
void IRHITransientResourceAllocator::DeallocateMemory(FRHITransientTexture * Texture,const FRHITransientAllocationFences & Fences)
```

Явное объявление · строки 551–551

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1517720"></a>

## IRHITransientResourceAllocator::DeallocateMemory

Source/Runtime/RHI/Public/RHITransientResourceAllocator.h, строка 552 · prototype

```
void IRHITransientResourceAllocator::DeallocateMemory(FRHITransientBuffer * Buffer,const FRHITransientAllocationFences & Fences)
```

Явное объявление · строки 552–552

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1517721"></a>

## IRHITransientResourceAllocator::Flush

Source/Runtime/RHI/Public/RHITransientResourceAllocator.h, строка 555 · prototype

```
void IRHITransientResourceAllocator::Flush(FRHICommandListImmediate & RHICmdList,FRHITransientAllocationStats * OutStats=nullptr)
```

Явное объявление · строки 555–555

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1517722"></a>

## IRHITransientResourceAllocator::Release

Source/Runtime/RHI/Public/RHITransientResourceAllocator.h, строка 558 · function

```
void IRHITransientResourceAllocator::Release(FRHICommandListImmediate & RHICmdList)
```

AST · строки 558–558

```
558 Операция — delete this
```

<a id="sym-1517723"></a>

## FRHISubresourceRange::FRHISubresourceRange

Source/Runtime/RHI/Public/RHITransition.h, строка 30 · prototype

```
FRHISubresourceRange::FRHISubresourceRange()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1517724"></a>

## FRHISubresourceRange::FRHISubresourceRange

Source/Runtime/RHI/Public/RHITransition.h, строка 32 · function

```
FRHISubresourceRange::FRHISubresourceRange(uint32 InMipIndex,uint32 InArraySlice,uint32 InPlaneSlice)
```

AST · строки 32–44

```
37 Вызывает checkSlow(InMipIndex <= TNumericLimits<uint16>::Max())
38 Вызывает checkSlow(InArraySlice <= TNumericLimits<uint16>::Max())
39 Вызывает checkSlow(InPlaneSlice <= TNumericLimits<uint16>::Max())
41 Записывает в MipIndex значение (uint16)InMipIndex
42 Записывает в ArraySlice значение (uint16)InArraySlice
43 Записывает в PlaneSlice значение (uint16)InPlaneSlice
```

<a id="sym-1517725"></a>

## FRHISubresourceRange::FRHISubresourceRange

Source/Runtime/RHI/Public/RHITransition.h, строка 46 · function

```
FRHISubresourceRange::FRHISubresourceRange(uint16 InMipIndex,uint16 InArraySlice,uint16 InPlaneSlice)
```

AST · строки 46–53

```
50 Инициализирует — : MipIndex(InMipIndex) , ArraySlice(InArraySlice) , PlaneSlice(InPlaneSlice)
53 Пустое тело функции.
```

<a id="sym-1517726"></a>

## FRHISubresourceRange::IsAllMips

Source/Runtime/RHI/Public/RHITransition.h, строка 55 · function

```
bool FRHISubresourceRange::IsAllMips() const
```

Результат определяет оператор == для левого операнда MipIndex и правого операнда kAllSubresources.

AST · строки 55–58

```
57 Возвращает MipIndex == kAllSubresources
```

<a id="sym-1517727"></a>

## FRHISubresourceRange::IsAllArraySlices

Source/Runtime/RHI/Public/RHITransition.h, строка 60 · function

```
bool FRHISubresourceRange::IsAllArraySlices() const
```

Результат определяет оператор == для левого операнда ArraySlice и правого операнда kAllSubresources.

AST · строки 60–63

```
62 Возвращает ArraySlice == kAllSubresources
```

<a id="sym-1517728"></a>

## FRHISubresourceRange::IsAllPlaneSlices

Source/Runtime/RHI/Public/RHITransition.h, строка 65 · function

```
bool FRHISubresourceRange::IsAllPlaneSlices() const
```

Результат определяет оператор == для левого операнда PlaneSlice и правого операнда kAllSubresources.

AST · строки 65–68

```
67 Возвращает PlaneSlice == kAllSubresources
```

<a id="sym-1517729"></a>

## FRHISubresourceRange::IsWholeResource

Source/Runtime/RHI/Public/RHITransition.h, строка 70 · function

```
bool FRHISubresourceRange::IsWholeResource() const
```

AST · строки 70–73

```
72 Возвращает IsAllMips() && IsAllArraySlices() && IsAllPlaneSlices()
```

<a id="sym-1517730"></a>

## FRHISubresourceRange::IsZeroIndexResource

Source/Runtime/RHI/Public/RHITransition.h, строка 75 · function

```
bool FRHISubresourceRange::IsZeroIndexResource() const
```

AST · строки 75–78

```
77 Возвращает (MipIndex == 0) && (ArraySlice == 0) && (PlaneSlice == 0)
```

<a id="sym-1517731"></a>

## FRHISubresourceRange::IgnoreDepthPlane

Source/Runtime/RHI/Public/RHITransition.h, строка 80 · function

```
bool FRHISubresourceRange::IgnoreDepthPlane() const
```

Результат определяет оператор == для левого операнда PlaneSlice и правого операнда kStencilPlaneSlice.

AST · строки 80–83

```
82 Возвращает PlaneSlice == kStencilPlaneSlice
```

<a id="sym-1517732"></a>

## FRHISubresourceRange::IgnoreStencilPlane

Source/Runtime/RHI/Public/RHITransition.h, строка 85 · function

```
bool FRHISubresourceRange::IgnoreStencilPlane() const
```

Результат определяет оператор == для левого операнда PlaneSlice и правого операнда kDepthPlaneSlice.

AST · строки 85–88

```
87 Возвращает PlaneSlice == kDepthPlaneSlice
```

<a id="sym-1517733"></a>

## FRHISubresourceRange::operator ==

Source/Runtime/RHI/Public/RHITransition.h, строка 90 · function

```
bool FRHISubresourceRange::operator ==(FRHISubresourceRange const & RHS) const
```

AST · строки 90–95

```
92 Возвращает MipIndex == RHS.MipIndex && ArraySlice == RHS.ArraySlice && PlaneSlice == RHS.PlaneSlice
```

<a id="sym-1517734"></a>

## FRHISubresourceRange::operator !=

Source/Runtime/RHI/Public/RHITransition.h, строка 97 · function

```
bool FRHISubresourceRange::operator !=(FRHISubresourceRange const & RHS) const
```

AST · строки 97–100

```
99 Возвращает !(*this == RHS)
```

<a id="sym-1517735"></a>

## FRHICommitResourceInfo::FRHICommitResourceInfo

Source/Runtime/RHI/Public/RHITransition.h, строка 115 · function

```
FRHICommitResourceInfo::FRHICommitResourceInfo(uint64 InSizeInBytes)
```

AST · строки 115–115

```
115 Инициализирует — : SizeInBytes(InSizeInBytes)
115 Пустое тело функции.
```

<a id="sym-1517736"></a>

## FRHITransitionInfo::FRHITransitionInfo

Source/Runtime/RHI/Public/RHITransition.h, строка 144 · prototype

```
FRHITransitionInfo::FRHITransitionInfo()
```

Явное объявление · строки 144–144

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1517737"></a>

## FRHITransitionInfo::FRHITransitionInfo

Source/Runtime/RHI/Public/RHITransition.h, строка 146 · function

```
FRHITransitionInfo::FRHITransitionInfo(class FRHITexture * InTexture,ERHIAccess InPreviousState,ERHIAccess InNewState,EResourceTransitionFlags InFlags=EResourceTransitionFlags::None,uint32 InMipIndex=kAllSubresources,uint32 InArraySlice=kAllSubresources,uint32 InPlaneSlice=kAllSubresources)
```

AST · строки 146–160

```
154 Инициализирует — : FRHISubresourceRange(InMipIndex, InArraySlice, InPlaneSlice) , Texture(InTexture) , Type(EType::Texture) , AccessBefore(InPreviousState) , AccessAfter(InNewState) , Flags(InFlags)
160 Пустое тело функции.
```

<a id="sym-1517738"></a>

## FRHITransitionInfo::FRHITransitionInfo

Source/Runtime/RHI/Public/RHITransition.h, строка 162 · function

```
FRHITransitionInfo::FRHITransitionInfo(class FRHIUnorderedAccessView * InUAV,ERHIAccess InPreviousState,ERHIAccess InNewState,EResourceTransitionFlags InFlags=EResourceTransitionFlags::None)
```

AST · строки 162–168

```
163 Инициализирует — : UAV(InUAV) , Type(EType::UAV) , AccessBefore(InPreviousState) , AccessAfter(InNewState) , Flags(InFlags)
168 Пустое тело функции.
```

<a id="sym-1517739"></a>

## FRHITransitionInfo::FRHITransitionInfo

Source/Runtime/RHI/Public/RHITransition.h, строка 170 · function

```
FRHITransitionInfo::FRHITransitionInfo(class FRHIBuffer * InRHIBuffer,ERHIAccess InPreviousState,ERHIAccess InNewState,EResourceTransitionFlags InFlags=EResourceTransitionFlags::None)
```

AST · строки 170–176

```
171 Инициализирует — : Buffer(InRHIBuffer) , Type(EType::Buffer) , AccessBefore(InPreviousState) , AccessAfter(InNewState) , Flags(InFlags)
176 Пустое тело функции.
```

<a id="sym-1517740"></a>

## FRHITransitionInfo::FRHITransitionInfo

Source/Runtime/RHI/Public/RHITransition.h, строка 178 · function

```
FRHITransitionInfo::FRHITransitionInfo(class FRHIBuffer * InRHIBuffer,ERHIAccess InPreviousState,ERHIAccess InNewState,FRHICommitResourceInfo InCommitInfo)
```

AST · строки 178–184

```
179 Инициализирует — : Buffer(InRHIBuffer) , Type(EType::Buffer) , AccessBefore(InPreviousState) , AccessAfter(InNewState) , CommitInfo(InCommitInfo)
184 Пустое тело функции.
```

<a id="sym-1517741"></a>

## FRHITransitionInfo::FRHITransitionInfo

Source/Runtime/RHI/Public/RHITransition.h, строка 186 · function

```
FRHITransitionInfo::FRHITransitionInfo(class FRHIRayTracingAccelerationStructure * InBVH,ERHIAccess InPreviousState,ERHIAccess InNewState,EResourceTransitionFlags InFlags=EResourceTransitionFlags::None)
```

AST · строки 186–192

```
187 Инициализирует — : BVH(InBVH) , Type(EType::BVH) , AccessBefore(InPreviousState) , AccessAfter(InNewState) , Flags(InFlags)
192 Пустое тело функции.
```

<a id="sym-1517742"></a>

## FRHITransitionInfo::FRHITransitionInfo

Source/Runtime/RHI/Public/RHITransition.h, строка 194 · function

```
FRHITransitionInfo::FRHITransitionInfo(class FRHITexture * InTexture,ERHIAccess InNewState)
```

AST · строки 194–198

```
195 Инициализирует — : Texture(InTexture) , Type(EType::Texture) , AccessAfter(InNewState)
198 Пустое тело функции.
```

<a id="sym-1517743"></a>

## FRHITransitionInfo::FRHITransitionInfo

Source/Runtime/RHI/Public/RHITransition.h, строка 200 · function

```
FRHITransitionInfo::FRHITransitionInfo(class FRHIUnorderedAccessView * InUAV,ERHIAccess InNewState)
```

AST · строки 200–204

```
201 Инициализирует — : UAV(InUAV) , Type(EType::UAV) , AccessAfter(InNewState)
204 Пустое тело функции.
```

<a id="sym-1517744"></a>

## FRHITransitionInfo::FRHITransitionInfo

Source/Runtime/RHI/Public/RHITransition.h, строка 206 · function

```
FRHITransitionInfo::FRHITransitionInfo(class FRHIBuffer * InRHIBuffer,ERHIAccess InNewState)
```

AST · строки 206–210

```
207 Инициализирует — : Buffer(InRHIBuffer) , Type(EType::Buffer) , AccessAfter(InNewState)
210 Пустое тело функции.
```

<a id="sym-1517745"></a>

## FRHITransitionInfo::operator ==

Source/Runtime/RHI/Public/RHITransition.h, строка 212 · function

```
bool FRHITransitionInfo::operator ==(FRHITransitionInfo const & RHS) const
```

AST · строки 212–220

```
214 Возвращает Resource == RHS.Resource && Type == RHS.Type && AccessBefore == RHS.AccessBefore && AccessAfter == RHS.AccessAfter && Flags == RHS.Flags && FRHISubresourceRange::operator==(RHS)
```

<a id="sym-1517746"></a>

## FRHITransitionInfo::operator !=

Source/Runtime/RHI/Public/RHITransition.h, строка 222 · function

```
bool FRHITransitionInfo::operator !=(FRHITransitionInfo const & RHS) const
```

AST · строки 222–225

```
224 Возвращает !(*this == RHS)
```

<a id="sym-1517747"></a>

## FRHITransientAliasingOverlap::FRHITransientAliasingOverlap

Source/Runtime/RHI/Public/RHITransition.h, строка 243 · prototype

```
FRHITransientAliasingOverlap::FRHITransientAliasingOverlap()
```

Явное объявление · строки 243–243

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1517748"></a>

## FRHITransientAliasingOverlap::FRHITransientAliasingOverlap

Source/Runtime/RHI/Public/RHITransition.h, строка 245 · function

```
FRHITransientAliasingOverlap::FRHITransientAliasingOverlap(FRHIResource * InResource,EType InType)
```

AST · строки 245–248

```
246 Инициализирует — : Resource(InResource) , Type(InType)
248 Пустое тело функции.
```

<a id="sym-1517749"></a>

## FRHITransientAliasingOverlap::FRHITransientAliasingOverlap

Source/Runtime/RHI/Public/RHITransition.h, строка 250 · function

```
FRHITransientAliasingOverlap::FRHITransientAliasingOverlap(FRHITexture * InTexture)
```

AST · строки 250–253

```
251 Инициализирует — : Texture(InTexture) , Type(EType::Texture)
253 Пустое тело функции.
```

<a id="sym-1517750"></a>

## FRHITransientAliasingOverlap::FRHITransientAliasingOverlap

Source/Runtime/RHI/Public/RHITransition.h, строка 255 · function

```
FRHITransientAliasingOverlap::FRHITransientAliasingOverlap(FRHIBuffer * InBuffer)
```

AST · строки 255–258

```
256 Инициализирует — : Buffer(InBuffer) , Type(EType::Buffer)
258 Пустое тело функции.
```

<a id="sym-1517751"></a>

## FRHITransientAliasingOverlap::IsTexture

Source/Runtime/RHI/Public/RHITransition.h, строка 260 · function

```
bool FRHITransientAliasingOverlap::IsTexture() const
```

Результат определяет оператор == для левого операнда Type и правого операнда EType::Texture.

AST · строки 260–263

```
262 Возвращает Type == EType::Texture
```

<a id="sym-1517752"></a>

## FRHITransientAliasingOverlap::IsBuffer

Source/Runtime/RHI/Public/RHITransition.h, строка 265 · function

```
bool FRHITransientAliasingOverlap::IsBuffer() const
```

Результат определяет оператор == для левого операнда Type и правого операнда EType::Buffer.

AST · строки 265–268

```
267 Возвращает Type == EType::Buffer
```

<a id="sym-1517753"></a>

## FRHITransientAliasingOverlap::operator ==

Source/Runtime/RHI/Public/RHITransition.h, строка 270 · function

```
bool FRHITransientAliasingOverlap::operator ==(const FRHITransientAliasingOverlap & Other) const
```

Результат определяет оператор == для левого операнда Resource и правого операнда Other.Resource.

AST · строки 270–273

```
272 Возвращает Resource == Other.Resource
```

<a id="sym-1517754"></a>

## FRHITransientAliasingOverlap::operator !=

Source/Runtime/RHI/Public/RHITransition.h, строка 275 · function

```
bool FRHITransientAliasingOverlap::operator !=(const FRHITransientAliasingOverlap & RHS) const
```

AST · строки 275–278

```
277 Возвращает !(*this == RHS)
```

<a id="sym-1517755"></a>

## FRHITransientAliasingInfo::FRHITransientAliasingInfo

Source/Runtime/RHI/Public/RHITransition.h, строка 305 · prototype

```
FRHITransientAliasingInfo::FRHITransientAliasingInfo()
```

Явное объявление · строки 305–305

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1517756"></a>

## FRHITransientAliasingInfo::Acquire

Source/Runtime/RHI/Public/RHITransition.h, строка 307 · function

```
FRHITransientAliasingInfo FRHITransientAliasingInfo::Acquire(class FRHITexture * Texture,TArrayView<const FRHITransientAliasingOverlap> InOverlaps)
```

AST · строки 307–315

```
309 Объявляет — FRHITransientAliasingInfo Info;
310 Записывает в Info.Texture значение Texture
311 Записывает в Info.Overlaps значение InOverlaps
312 Записывает в Info.Type значение EType::Texture
313 Записывает в Info.Action значение EAction::Acquire
314 Возвращает Info
```

<a id="sym-1517757"></a>

## FRHITransientAliasingInfo::Acquire

Source/Runtime/RHI/Public/RHITransition.h, строка 317 · function

```
FRHITransientAliasingInfo FRHITransientAliasingInfo::Acquire(class FRHIBuffer * Buffer,TArrayView<const FRHITransientAliasingOverlap> InOverlaps)
```

AST · строки 317–325

```
319 Объявляет — FRHITransientAliasingInfo Info;
320 Записывает в Info.Buffer значение Buffer
321 Записывает в Info.Overlaps значение InOverlaps
322 Записывает в Info.Type значение EType::Buffer
323 Записывает в Info.Action значение EAction::Acquire
324 Возвращает Info
```

<a id="sym-1517758"></a>

## FRHITransientAliasingInfo::IsAcquire

Source/Runtime/RHI/Public/RHITransition.h, строка 327 · function

```
bool FRHITransientAliasingInfo::IsAcquire() const
```

Результат определяет оператор == для левого операнда Action и правого операнда EAction::Acquire.

AST · строки 327–330

```
329 Возвращает Action == EAction::Acquire
```

<a id="sym-1517759"></a>

## FRHITransientAliasingInfo::IsTexture

Source/Runtime/RHI/Public/RHITransition.h, строка 332 · function

```
bool FRHITransientAliasingInfo::IsTexture() const
```

Результат определяет оператор == для левого операнда Type и правого операнда EType::Texture.

AST · строки 332–335

```
334 Возвращает Type == EType::Texture
```

<a id="sym-1517760"></a>

## FRHITransientAliasingInfo::IsBuffer

Source/Runtime/RHI/Public/RHITransition.h, строка 337 · function

```
bool FRHITransientAliasingInfo::IsBuffer() const
```

Результат определяет оператор == для левого операнда Type и правого операнда EType::Buffer.

AST · строки 337–340

```
339 Возвращает Type == EType::Buffer
```

<a id="sym-1517761"></a>

## FRHITransientAliasingInfo::operator ==

Source/Runtime/RHI/Public/RHITransition.h, строка 342 · function

```
bool FRHITransientAliasingInfo::operator ==(const FRHITransientAliasingInfo & RHS) const
```

AST · строки 342–347

```
344 Возвращает Resource == RHS.Resource && Type == RHS.Type && Action == RHS.Action
```

<a id="sym-1517762"></a>

## FRHITransientAliasingInfo::operator !=

Source/Runtime/RHI/Public/RHITransition.h, строка 349 · function

```
bool FRHITransientAliasingInfo::operator !=(const FRHITransientAliasingInfo & RHS) const
```

AST · строки 349–352

```
351 Возвращает !(*this == RHS)
```

<a id="sym-1517763"></a>

## FRHITransitionCreateInfo::FRHITransitionCreateInfo

Source/Runtime/RHI/Public/RHITransition.h, строка 357 · prototype

```
FRHITransitionCreateInfo::FRHITransitionCreateInfo()
```

Явное объявление · строки 357–357

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1517764"></a>

## FRHITransitionCreateInfo::FRHITransitionCreateInfo

Source/Runtime/RHI/Public/RHITransition.h, строка 359 · function

```
FRHITransitionCreateInfo::FRHITransitionCreateInfo(ERHIPipeline InSrcPipelines,ERHIPipeline InDstPipelines,ERHITransitionCreateFlags InFlags=ERHITransitionCreateFlags::None,TArrayView<const FRHITransitionInfo> InTransitionInfos={},TArrayView<const FRHITransientAliasingInfo> InAliasingInfos={})
```

AST · строки 359–370

```
365 Инициализирует — : SrcPipelines(InSrcPipelines) , DstPipelines(InDstPipelines) , Flags(InFlags) , TransitionInfos(InTransitionInfos) , AliasingInfos(InAliasingInfos)
370 Пустое тело функции.
```

<a id="sym-1517765"></a>

## FRHITransitionCreateInfo::operator ==

Source/Runtime/RHI/Public/RHITransition.h, строка 378 · function

```
bool FRHITransitionCreateInfo::operator ==(FRHITransitionCreateInfo const & RHS) const
```

AST · строки 378–402

```
380 Если (SrcPipelines != RHS.SrcPipelines)
381   Возвращает false
383 Если (DstPipelines != RHS.DstPipelines)
384   Возвращает false
386 Если (Flags != RHS.Flags)
387   Возвращает false
389 Цикл — for (int32 i = 0; i < RHS.TransitionInfos.Num(); i++)
391   Если (TransitionInfos[i] != RHS.TransitionInfos[i])
392     Возвращает false
395 Цикл — for (int32 i = 0; i < RHS.AliasingInfos.Num(); i++)
397   Если (AliasingInfos[i] != RHS.AliasingInfos[i])
398     Возвращает false
401 Возвращает true
```

<a id="sym-1517766"></a>

## FRHITrackedAccess::FRHITrackedAccess

Source/Runtime/RHI/Public/RHITransition.h, строка 408 · prototype

```
FRHITrackedAccess::FRHITrackedAccess()
```

Явное объявление · строки 408–408

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1517767"></a>

## FRHITrackedAccess::FRHITrackedAccess

Source/Runtime/RHI/Public/RHITransition.h, строка 410 · function

```
FRHITrackedAccess::FRHITrackedAccess(ERHIAccess InAccess)
```

AST · строки 410–412

```
411 Инициализирует — : Access(InAccess)
412 Пустое тело функции.
```

<a id="sym-1517768"></a>

## FRHITrackedAccess::FRHITrackedAccess

Source/Runtime/RHI/Public/RHITransition.h, строка 414 · function

```
FRHITrackedAccess::FRHITrackedAccess(ERHIAccess InAccess,ERHIPipeline InPipelines)
```

AST · строки 414–417

```
415 Инициализирует — : Access(InAccess) , Pipelines(InPipelines)
417 Пустое тело функции.
```

<a id="sym-1517769"></a>

## FRHITrackedAccessInfo::FRHITrackedAccessInfo

Source/Runtime/RHI/Public/RHITransition.h, строка 425 · prototype

```
FRHITrackedAccessInfo::FRHITrackedAccessInfo()
```

Явное объявление · строки 425–425

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1517770"></a>

## FRHITrackedAccessInfo::FRHITrackedAccessInfo

Source/Runtime/RHI/Public/RHITransition.h, строка 427 · function

```
FRHITrackedAccessInfo::FRHITrackedAccessInfo(FRHIViewableResource * InResource,ERHIAccess InAccess,ERHIPipeline InPipelines)
```

AST · строки 427–430

```
428 Инициализирует — : FRHITrackedAccess(InAccess, InPipelines) , Resource(InResource)
430 Пустое тело функции.
```

<a id="sym-1517771"></a>

## RHICreateTransition

Source/Runtime/RHI/Public/RHITransition.h, строка 436 · prototype

```
FRHITransition * RHICreateTransition(const FRHITransitionCreateInfo & CreateInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1517772"></a>

## FRHITransition::GetPrivateData

Source/Runtime/RHI/Public/RHITransition.h, строка 452 · function

```
T * FRHITransition::GetPrivateData()
```

AST · строки 452–458

```
454 Вызывает checkSlow(sizeof(T) == GRHITransitionPrivateData_SizeInBytes && GRHITransitionPrivateData_AlignInBytes != 0)
455 Объявляет — uintptr_t Addr = Align(uintptr_t(this + 1), GRHITransitionPrivateData_AlignInBytes);
456 Вызывает checkSlow(Addr + GRHITransitionPrivateData_SizeInBytes - (uintptr_t)this == GetTotalAllocationSize())
457 Возвращает reinterpret_cast<T*>(Addr)
```

<a id="sym-1517773"></a>

## FRHITransition::GetPrivateData

Source/Runtime/RHI/Public/RHITransition.h, строка 461 · function

```
const T * FRHITransition::GetPrivateData() const
```

AST · строки 461–464

```
463 Возвращает const_cast<FRHITransition*>(this)->GetPrivateData<T>()
```

<a id="sym-1517774"></a>

## FRHITransition::AllowInRenderingPass

Source/Runtime/RHI/Public/RHITransition.h, строка 466 · function

```
bool FRHITransition::AllowInRenderingPass() const
```

Возвращает результат EnumHasAnyFlags с аргументами Flags, ERHITransitionCreateFlags::AllowDuringRenderPass. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 466–466

```
466 Возвращает EnumHasAnyFlags(Flags, ERHITransitionCreateFlags::AllowDuringRenderPass)
```

<a id="sym-1517775"></a>

## FRHITransition::FRHITransition

Source/Runtime/RHI/Public/RHITransition.h, строка 470 · prototype

```
FRHITransition::FRHITransition(const FRHITransition &)
```

Явное объявление · строки 470–470

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1517776"></a>

## FRHITransition::FRHITransition

Source/Runtime/RHI/Public/RHITransition.h, строка 471 · prototype

```
FRHITransition::FRHITransition(FRHITransition &&)
```

Явное объявление · строки 471–471

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1517777"></a>

## FRHITransition::FRHITransition

Source/Runtime/RHI/Public/RHITransition.h, строка 474 · function

```
FRHITransition::FRHITransition(ERHIPipeline SrcPipelines,ERHIPipeline DstPipelines,ERHITransitionCreateFlags InFlags)
```

AST · строки 474–481

```
475 Инициализирует — : State(int8(int32(SrcPipelines) | (int32(DstPipelines) << int32(ERHIPipeline::Num)))) , Flags(InFlags) #if DO_CHECK || USING_CODE_ANALYSIS , AllowedSrc(SrcPipelines) , AllowedDst(DstPipelines)
481 Пустое тело функции.
```

<a id="sym-1517778"></a>

## FRHITransition::GetTotalAllocationSize

Source/Runtime/RHI/Public/RHITransition.h, строка 491 · function

```
uint64 FRHITransition::GetTotalAllocationSize()
```

AST · строки 491–495

```
494 Возвращает Align(sizeof(FRHITransition), FMath::Max(GRHITransitionPrivateData_AlignInBytes, 1ull)) + GRHITransitionPrivateData_SizeInBytes
```

<a id="sym-1517779"></a>

## FRHITransition::GetAlignment

Source/Runtime/RHI/Public/RHITransition.h, строка 497 · function

```
uint64 FRHITransition::GetAlignment()
```

AST · строки 497–500

```
499 Возвращает FMath::Max((uint64)alignof(FRHITransition), GRHITransitionPrivateData_AlignInBytes)
```

<a id="sym-1517780"></a>

## FRHITransition::MarkBegin

Source/Runtime/RHI/Public/RHITransition.h, строка 502 · function

```
void FRHITransition::MarkBegin(ERHIPipeline Pipeline) const
```

AST · строки 502–516

```
504 Ветка препроцессора — #if DO_CHECK || USING_CODE_ANALYSIS
505   Вызывает checkf(EnumHasAllFlags(AllowedSrc, Pipeline), TEXT("Transition is being used on a source pipeline that it wasn't created for."))
508 Объявляет — int8 Mask = int8(Pipeline);
509 Объявляет — int8 PreviousValue = FPlatformAtomics::InterlockedAnd(&State, ~Mask);
510 Вызывает checkf((PreviousValue & Mask) == Mask, TEXT("RHIBeginTransitions has been called twice on this transition for at least one pipeline."))
512 Если (PreviousValue == Mask)
514   Вызывает Cleanup()
```

<a id="sym-1517781"></a>

## FRHITransition::MarkEnd

Source/Runtime/RHI/Public/RHITransition.h, строка 518 · function

```
void FRHITransition::MarkEnd(ERHIPipeline Pipeline) const
```

AST · строки 518–532

```
520 Ветка препроцессора — #if DO_CHECK || USING_CODE_ANALYSIS
521   Вызывает checkf(EnumHasAllFlags(AllowedDst, Pipeline), TEXT("Transition is being used on a destination pipeline that it wasn't created for."))
524 Объявляет — int8 Mask = int8(int32(Pipeline) << int32(ERHIPipeline::Num));
525 Объявляет — int8 PreviousValue = FPlatformAtomics::InterlockedAnd(&State, ~Mask);
526 Вызывает checkf((PreviousValue & Mask) == Mask, TEXT("RHIEndTransitions has been called twice on this transition for at least one pipeline."))
528 Если (PreviousValue == Mask)
530   Вызывает Cleanup()
```

<a id="sym-1517782"></a>

## FRHITransition::Cleanup

Source/Runtime/RHI/Public/RHITransition.h, строка 534 · prototype

```
void FRHITransition::Cleanup() const
```

[Разбор связанной реализации](symbols-1515.md#sym-1514318)

<a id="sym-1517783"></a>

## FRHITransition::int32

Source/Runtime/RHI/Public/RHITransition.h, строка 537 · prototype

```
static_assert ((* 2)<(sizeof (State)* 8),"Not enough bits to hold pipeline state.") FRHITransition::int32(ERHIPipeline::Num)
```

Реализация для этой записи пока не установлена.

<a id="sym-1517784"></a>

## GetViewableResource

Source/Runtime/RHI/Public/RHITransition.h, строка 546 · prototype

```
FRHIViewableResource * GetViewableResource(const FRHITransitionInfo & Info)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514317)

<a id="sym-1517785"></a>

## FReadSurfaceDataFlags::FReadSurfaceDataFlags

Source/Runtime/RHI/Public/RHITypes.h, строка 23 · function

```
FReadSurfaceDataFlags::FReadSurfaceDataFlags(ERangeCompressionMode InCompressionMode=RCM_UNorm,ECubeFace InCubeFace=CubeFace_MAX)
```

AST · строки 23–26

```
24 Инициализирует — :CubeFace(InCubeFace), CompressionMode(InCompressionMode)
25 Пустое тело функции.
```

<a id="sym-1517786"></a>

## FReadSurfaceDataFlags::GetCubeFace

Source/Runtime/RHI/Public/RHITypes.h, строка 28 · function

```
ECubeFace FReadSurfaceDataFlags::GetCubeFace() const
```

AST · строки 28–31

```
30 Возвращает CubeFace
```

<a id="sym-1517787"></a>

## FReadSurfaceDataFlags::SetCubeFace

Source/Runtime/RHI/Public/RHITypes.h, строка 32 · function

```
void FReadSurfaceDataFlags::SetCubeFace(ECubeFace InCubeFace)
```

Выполняет присваивание CubeFace из InCubeFace. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 32–35

```
34 Записывает в CubeFace значение InCubeFace
```

<a id="sym-1517788"></a>

## FReadSurfaceDataFlags::GetCompressionMode

Source/Runtime/RHI/Public/RHITypes.h, строка 37 · function

```
ERangeCompressionMode FReadSurfaceDataFlags::GetCompressionMode() const
```

AST · строки 37–40

```
39 Возвращает CompressionMode
```

<a id="sym-1517789"></a>

## FReadSurfaceDataFlags::SetLinearToGamma

Source/Runtime/RHI/Public/RHITypes.h, строка 42 · function

```
void FReadSurfaceDataFlags::SetLinearToGamma(bool Value)
```

Выполняет присваивание bLinearToGamma из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 42–45

```
44 Записывает в bLinearToGamma значение Value
```

<a id="sym-1517790"></a>

## FReadSurfaceDataFlags::GetLinearToGamma

Source/Runtime/RHI/Public/RHITypes.h, строка 47 · function

```
bool FReadSurfaceDataFlags::GetLinearToGamma() const
```

AST · строки 47–50

```
49 Возвращает bLinearToGamma
```

<a id="sym-1517791"></a>

## FReadSurfaceDataFlags::SetOutputStencil

Source/Runtime/RHI/Public/RHITypes.h, строка 52 · function

```
void FReadSurfaceDataFlags::SetOutputStencil(bool Value)
```

Выполняет присваивание bOutputStencil из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 52–55

```
54 Записывает в bOutputStencil значение Value
```

<a id="sym-1517792"></a>

## FReadSurfaceDataFlags::GetOutputStencil

Source/Runtime/RHI/Public/RHITypes.h, строка 57 · function

```
bool FReadSurfaceDataFlags::GetOutputStencil() const
```

AST · строки 57–60

```
59 Возвращает bOutputStencil
```

<a id="sym-1517793"></a>

## FReadSurfaceDataFlags::SetMip

Source/Runtime/RHI/Public/RHITypes.h, строка 62 · function

```
void FReadSurfaceDataFlags::SetMip(uint8 InMipLevel)
```

Выполняет присваивание MipLevel из InMipLevel. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 62–65

```
64 Записывает в MipLevel значение InMipLevel
```

<a id="sym-1517794"></a>

## FReadSurfaceDataFlags::GetMip

Source/Runtime/RHI/Public/RHITypes.h, строка 67 · function

```
uint8 FReadSurfaceDataFlags::GetMip() const
```

AST · строки 67–70

```
69 Возвращает MipLevel
```

<a id="sym-1517795"></a>

## FReadSurfaceDataFlags::SetMaxDepthRange

Source/Runtime/RHI/Public/RHITypes.h, строка 72 · function

```
void FReadSurfaceDataFlags::SetMaxDepthRange(float Value)
```

Выполняет присваивание MaxDepthRange из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 72–75

```
74 Записывает в MaxDepthRange значение Value
```

<a id="sym-1517796"></a>

## FReadSurfaceDataFlags::ComputeNormalizedDepth

Source/Runtime/RHI/Public/RHITypes.h, строка 77 · function

```
float FReadSurfaceDataFlags::ComputeNormalizedDepth(float DeviceZ) const
```

AST · строки 77–80

```
79 Возвращает FMath::Abs(ConvertFromDeviceZ(DeviceZ) / MaxDepthRange)
```

<a id="sym-1517797"></a>

## FReadSurfaceDataFlags::SetGPUIndex

Source/Runtime/RHI/Public/RHITypes.h, строка 82 · function

```
void FReadSurfaceDataFlags::SetGPUIndex(uint32 InGPUIndex)
```

Выполняет присваивание GPUIndex из InGPUIndex. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 82–85

```
84 Записывает в GPUIndex значение InGPUIndex
```

<a id="sym-1517798"></a>

## FReadSurfaceDataFlags::GetGPUIndex

Source/Runtime/RHI/Public/RHITypes.h, строка 87 · function

```
uint32 FReadSurfaceDataFlags::GetGPUIndex() const
```

AST · строки 87–90

```
89 Возвращает GPUIndex
```

<a id="sym-1517799"></a>

## FReadSurfaceDataFlags::SetArrayIndex

Source/Runtime/RHI/Public/RHITypes.h, строка 92 · function

```
void FReadSurfaceDataFlags::SetArrayIndex(int32 InArrayIndex)
```

Выполняет присваивание ArrayIndex из InArrayIndex. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 92–95

```
94 Записывает в ArrayIndex значение InArrayIndex
```

<a id="sym-1517800"></a>

## FReadSurfaceDataFlags::GetArrayIndex

Source/Runtime/RHI/Public/RHITypes.h, строка 97 · function

```
int32 FReadSurfaceDataFlags::GetArrayIndex() const
```

AST · строки 97–100

```
99 Возвращает ArrayIndex
```

<a id="sym-1517801"></a>

## FReadSurfaceDataFlags::ConvertFromDeviceZ

Source/Runtime/RHI/Public/RHITypes.h, строка 105 · function

```
float FReadSurfaceDataFlags::ConvertFromDeviceZ(float DeviceZ) const
```

AST · строки 105–113

```
107 Записывает в DeviceZ значение FMath::Min(DeviceZ, 1 - Z_PRECISION)
110 Объявляет — const FVector2f InvDeviceZToWorldZ(0.1f, 0.1f);
112 Возвращает 1.0f / (DeviceZ * InvDeviceZToWorldZ.X - InvDeviceZToWorldZ.Y)
```

<a id="sym-1517802"></a>

## FUpdateTextureRegion2D::FUpdateTextureRegion2D

Source/Runtime/RHI/Public/RHITypes.h, строка 140 · function

```
FUpdateTextureRegion2D::FUpdateTextureRegion2D()
```

AST · строки 140–141

```
141 Пустое тело функции.
```

<a id="sym-1517803"></a>

## FUpdateTextureRegion2D::FUpdateTextureRegion2D

Source/Runtime/RHI/Public/RHITypes.h, строка 143 · function

```
FUpdateTextureRegion2D::FUpdateTextureRegion2D(uint32 InDestX,uint32 InDestY,int32 InSrcX,int32 InSrcY,uint32 InWidth,uint32 InHeight)
```

AST · строки 143–150

```
144 Инициализирует — : DestX(InDestX) , DestY(InDestY) , SrcX(InSrcX) , SrcY(InSrcY) , Width(InWidth) , Height(InHeight)
150 Пустое тело функции.
```

<a id="sym-1517804"></a>

## FUpdateTextureRegion3D::FUpdateTextureRegion3D

Source/Runtime/RHI/Public/RHITypes.h, строка 171 · function

```
FUpdateTextureRegion3D::FUpdateTextureRegion3D()
```

AST · строки 171–172

```
172 Пустое тело функции.
```

<a id="sym-1517805"></a>

## FUpdateTextureRegion3D::FUpdateTextureRegion3D

Source/Runtime/RHI/Public/RHITypes.h, строка 174 · function

```
FUpdateTextureRegion3D::FUpdateTextureRegion3D(uint32 InDestX,uint32 InDestY,uint32 InDestZ,int32 InSrcX,int32 InSrcY,int32 InSrcZ,uint32 InWidth,uint32 InHeight,uint32 InDepth)
```

AST · строки 174–184

```
175 Инициализирует — : DestX(InDestX) , DestY(InDestY) , DestZ(InDestZ) , SrcX(InSrcX) , SrcY(InSrcY) , SrcZ(InSrcZ) , Width(InWidth) , Height(InHeight) , Depth(InDepth)
184 Пустое тело функции.
```

<a id="sym-1517806"></a>

## FUpdateTextureRegion3D::FUpdateTextureRegion3D

Source/Runtime/RHI/Public/RHITypes.h, строка 186 · function

```
FUpdateTextureRegion3D::FUpdateTextureRegion3D(FIntVector InDest,FIntVector InSource,FIntVector InSourceSize)
```

AST · строки 186–196

```
187 Инициализирует — : DestX(InDest.X) , DestY(InDest.Y) , DestZ(InDest.Z) , SrcX(InSource.X) , SrcY(InSource.Y) , SrcZ(InSource.Z) , Width(InSourceSize.X) , Height(InSourceSize.Y) , Depth(InSourceSize.Z)
196 Пустое тело функции.
```

<a id="sym-1517807"></a>

## FRHIUniformBufferResourceInitializer::LAYOUT_FIELD

Source/Runtime/RHI/Public/RHIUniformBufferLayoutInitializer.h, строка 17 · prototype

```
FRHIUniformBufferResourceInitializer::LAYOUT_FIELD(uint16,MemberOffset)
```

[Одноимённые определения макроса](macros.md#macro-1508)

Комментарий исходника

```
Byte offset to each resource in the uniform buffer memory.
```

<a id="sym-1517808"></a>

## FRHIUniformBufferResourceInitializer::LAYOUT_FIELD

Source/Runtime/RHI/Public/RHIUniformBufferLayoutInitializer.h, строка 20 · prototype

```
FRHIUniformBufferResourceInitializer::LAYOUT_FIELD(EUniformBufferBaseType,MemberType)
```

[Одноимённые определения макроса](macros.md#macro-1508)

Комментарий исходника

```
Type of the member that allow ().
```

<a id="sym-1517809"></a>

## operator ==

Source/Runtime/RHI/Public/RHIUniformBufferLayoutInitializer.h, строка 23 · function

```
bool operator ==(const FRHIUniformBufferResourceInitializer & A,const FRHIUniformBufferResourceInitializer & B)
```

AST · строки 23–27

```
25 Возвращает A.MemberOffset == B.MemberOffset && A.MemberType == B.MemberType
```

<a id="sym-1517810"></a>

## operator <<

Source/Runtime/RHI/Public/RHIUniformBufferLayoutInitializer.h, строка 30 · function

```
FArchive & operator <<(FArchive & Ar,FRHIUniformBufferResourceInitializer & Ref)
```

Границы Ctags · строки 30–37

```
32 Объявляет — uint8 Type = (uint8)Ref.MemberType;
33 Операция — Ar << Ref.MemberOffset
34 Операция — Ar << Type
35 Записывает в Ref.MemberType значение (EUniformBufferBaseType)Type
36 Возвращает Ar
```

<a id="sym-1517811"></a>

## FRHIUniformBufferLayoutInitializer::FRHIUniformBufferLayoutInitializer

Source/Runtime/RHI/Public/RHIUniformBufferLayoutInitializer.h, строка 44 · prototype

```
FRHIUniformBufferLayoutInitializer::FRHIUniformBufferLayoutInitializer()
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1517812"></a>

## FRHIUniformBufferLayoutInitializer::FRHIUniformBufferLayoutInitializer

Source/Runtime/RHI/Public/RHIUniformBufferLayoutInitializer.h, строка 46 · function

```
FRHIUniformBufferLayoutInitializer::FRHIUniformBufferLayoutInitializer(const TCHAR * InName)
```

AST · строки 46–48

```
47 Инициализирует — : Name(InName)
48 Пустое тело функции.
```

<a id="sym-1517813"></a>

## FRHIUniformBufferLayoutInitializer::FRHIUniformBufferLayoutInitializer

Source/Runtime/RHI/Public/RHIUniformBufferLayoutInitializer.h, строка 49 · function

```
FRHIUniformBufferLayoutInitializer::FRHIUniformBufferLayoutInitializer(const TCHAR * InName,uint32 InConstantBufferSize)
```

AST · строки 49–54

```
50 Инициализирует — : Name(InName) , ConstantBufferSize(InConstantBufferSize)
53 Вызывает ComputeHash()
```

<a id="sym-1517814"></a>

## FRHIUniformBufferLayoutInitializer::GetHash

Source/Runtime/RHI/Public/RHIUniformBufferLayoutInitializer.h, строка 56 · function

```
uint32 FRHIUniformBufferLayoutInitializer::GetHash() const
```

AST · строки 56–60

```
58 Вызывает checkSlow(Hash != 0)
59 Возвращает Hash
```

<a id="sym-1517815"></a>

## FRHIUniformBufferLayoutInitializer::ComputeHash

Source/Runtime/RHI/Public/RHIUniformBufferLayoutInitializer.h, строка 68 · function

```
void FRHIUniformBufferLayoutInitializer::ComputeHash()
```

AST · строки 68–113

```
70 Объявляет — uint32 TmpHash = 0;
72 Обновляет TmpHash операцией |= с (ConstantBufferSize << 16)
73 Обновляет TmpHash операцией |= с (static_cast<uint32>(BindingFlags) << 8)
76 Обновляет TmpHash операцией |= с (StaticSlot != MAX_UNIFORM_BUFFER_STATIC_SLOTS ? 1 << 0 : 0)
79 Обновляет TmpHash операцией |= с (EnumHasAnyFlags(Flags, ERHIUniformBufferFlags::NoEmulatedUniformBuffer) ? 1 << 1 : 0)
80 Обновляет TmpHash операцией |= с (EnumHasAnyFlags(Flags, ERHIUniformBufferFlags::NeedsReflectedMembers) ? 1 << 2 : 0)
81 Обновляет TmpHash операцией |= с (EnumHasAnyFlags(Flags, ERHIUniformBufferFlags::UniformView) ? 1 << 3 : 0)
83 Цикл — for (int32 ResourceIndex = 0; ResourceIndex < Resources.Num(); ResourceIndex++)
86   Вызывает checkSlow(Resources[ResourceIndex].MemberOffset == Align(Resources[ResourceIndex].MemberOffset, SHADER_PARAMETER_POINTER_ALIGNMENT))
87   Обновляет TmpHash операцией ^= с Resources[ResourceIndex].MemberOffset
90 Объявляет — uint32 N = Resources.Num();
91 Цикл с условием — while (N >= 4)
93   Обновляет TmpHash операцией ^= с (Resources[--N].MemberType << 0)
94   Обновляет TmpHash операцией ^= с (Resources[--N].MemberType << 8)
95   Обновляет TmpHash операцией ^= с (Resources[--N].MemberType << 16)
96   Обновляет TmpHash операцией ^= с (Resources[--N].MemberType << 24)
98 Цикл с условием — while (N >= 2)
100   Обновляет TmpHash операцией ^= с Resources[--N].MemberType << 0
101   Обновляет TmpHash операцией ^= с Resources[--N].MemberType << 16
103 Цикл с условием — while (N > 0)
105   Обновляет TmpHash операцией ^= с Resources[--N].MemberType
110 Обновляет TmpHash операцией ^= с FCrc::StrCrc32(*Name)
112 Записывает в Hash значение TmpHash
```

<a id="sym-1517816"></a>

## FRHIUniformBufferLayoutInitializer::CopyFrom

Source/Runtime/RHI/Public/RHIUniformBufferLayoutInitializer.h, строка 115 · function

```
void FRHIUniformBufferLayoutInitializer::CopyFrom(const FRHIUniformBufferLayoutInitializer & Source)
```

AST · строки 115–124

```
117 Записывает в ConstantBufferSize значение Source.ConstantBufferSize
118 Записывает в StaticSlot значение Source.StaticSlot
119 Записывает в BindingFlags значение Source.BindingFlags
120 Записывает в Flags значение Source.Flags
121 Записывает в Resources значение Source.Resources
122 Записывает в Name значение Source.Name
123 Записывает в Hash значение Source.Hash
```

<a id="sym-1517817"></a>

## FRHIUniformBufferLayoutInitializer::GetDebugName

Source/Runtime/RHI/Public/RHIUniformBufferLayoutInitializer.h, строка 126 · function

```
const FMemoryImageString & FRHIUniformBufferLayoutInitializer::GetDebugName() const
```

Границы Ctags · строки 126–129

```
128 Возвращает Name
```

<a id="sym-1517818"></a>

## FRHIUniformBufferLayoutInitializer::HasRenderTargets

Source/Runtime/RHI/Public/RHIUniformBufferLayoutInitializer.h, строка 131 · function

```
bool FRHIUniformBufferLayoutInitializer::HasRenderTargets() const
```

Результат определяет оператор != для левого операнда RenderTargetsOffset и правого операнда kUniformBufferInvalidOffset.

AST · строки 131–134

```
133 Возвращает RenderTargetsOffset != kUniformBufferInvalidOffset
```

<a id="sym-1517819"></a>

## FRHIUniformBufferLayoutInitializer::HasStaticSlot

Source/Runtime/RHI/Public/RHIUniformBufferLayoutInitializer.h, строка 136 · function

```
bool FRHIUniformBufferLayoutInitializer::HasStaticSlot() const
```

Возвращает результат IsUniformBufferStaticSlotValid с аргументами StaticSlot. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 136–139

```
138 Возвращает IsUniformBufferStaticSlotValid(StaticSlot)
```

<a id="sym-1517820"></a>

## operator <<

Source/Runtime/RHI/Public/RHIUniformBufferLayoutInitializer.h, строка 141 · function

```
FArchive & operator <<(FArchive & Ar,FRHIUniformBufferLayoutInitializer & Ref)
```

Границы Ctags · строки 141–157

```
143 Операция — Ar << Ref.ConstantBufferSize
144 Операция — Ar << Ref.StaticSlot
145 Операция — Ar << Ref.RenderTargetsOffset
146 Операция — Ar << Ref.BindingFlags
147 Операция — Ar << Ref.Flags
148 Операция — Ar << Ref.Resources
149 Операция — Ar << Ref.GraphResources
150 Операция — Ar << Ref.GraphTextures
151 Операция — Ar << Ref.GraphBuffers
152 Операция — Ar << Ref.GraphUniformBuffers
153 Операция — Ar << Ref.UniformBuffers
154 Операция — Ar << Ref.Name
155 Операция — Ar << Ref.Hash
156 Возвращает Ar
```

<a id="sym-1517821"></a>

## FRHIUniformBufferLayoutInitializer::LAYOUT_FIELD

Source/Runtime/RHI/Public/RHIUniformBufferLayoutInitializer.h, строка 161 · prototype

```
FRHIUniformBufferLayoutInitializer::LAYOUT_FIELD(FMemoryImageString,Name)
```

[Одноимённые определения макроса](macros.md#macro-1508)

Комментарий исходника

```
for debugging / error message
```

<a id="sym-1517822"></a>

## FRHIUniformBufferLayoutInitializer::LAYOUT_FIELD

Source/Runtime/RHI/Public/RHIUniformBufferLayoutInitializer.h, строка 165 · prototype

```
FRHIUniformBufferLayoutInitializer::LAYOUT_FIELD(TMemoryImageArray<FRHIUniformBufferResourceInitializer>,Resources)
```

[Одноимённые определения макроса](macros.md#macro-1508)

Комментарий исходника

```
The list of all resource inlined into the shader parameter structure.
```

<a id="sym-1517823"></a>

## FRHIUniformBufferLayoutInitializer::LAYOUT_FIELD

Source/Runtime/RHI/Public/RHIUniformBufferLayoutInitializer.h, строка 168 · prototype

```
FRHIUniformBufferLayoutInitializer::LAYOUT_FIELD(TMemoryImageArray<FRHIUniformBufferResourceInitializer>,GraphResources)
```

[Одноимённые определения макроса](macros.md#macro-1508)

Комментарий исходника

```
The list of all RDG resource references inlined into the shader parameter structure.
```

<a id="sym-1517824"></a>

## FRHIUniformBufferLayoutInitializer::LAYOUT_FIELD

Source/Runtime/RHI/Public/RHIUniformBufferLayoutInitializer.h, строка 171 · prototype

```
FRHIUniformBufferLayoutInitializer::LAYOUT_FIELD(TMemoryImageArray<FRHIUniformBufferResourceInitializer>,GraphTextures)
```

[Одноимённые определения макроса](macros.md#macro-1508)

Комментарий исходника

```
The list of all RDG texture references inlined into the shader parameter structure.
```

<a id="sym-1517825"></a>

## FRHIUniformBufferLayoutInitializer::LAYOUT_FIELD

Source/Runtime/RHI/Public/RHIUniformBufferLayoutInitializer.h, строка 174 · prototype

```
FRHIUniformBufferLayoutInitializer::LAYOUT_FIELD(TMemoryImageArray<FRHIUniformBufferResourceInitializer>,GraphBuffers)
```

[Одноимённые определения макроса](macros.md#macro-1508)

Комментарий исходника

```
The list of all RDG buffer references inlined into the shader parameter structure.
```

<a id="sym-1517826"></a>

## FRHIUniformBufferLayoutInitializer::LAYOUT_FIELD

Source/Runtime/RHI/Public/RHIUniformBufferLayoutInitializer.h, строка 177 · prototype

```
FRHIUniformBufferLayoutInitializer::LAYOUT_FIELD(TMemoryImageArray<FRHIUniformBufferResourceInitializer>,GraphUniformBuffers)
```

[Одноимённые определения макроса](macros.md#macro-1508)

Комментарий исходника

```
The list of all RDG uniform buffer references inlined into the shader parameter structure.
```

<a id="sym-1517827"></a>

## FRHIUniformBufferLayoutInitializer::LAYOUT_FIELD

Source/Runtime/RHI/Public/RHIUniformBufferLayoutInitializer.h, строка 180 · prototype

```
FRHIUniformBufferLayoutInitializer::LAYOUT_FIELD(TMemoryImageArray<FRHIUniformBufferResourceInitializer>,UniformBuffers)
```

[Одноимённые определения макроса](macros.md#macro-1508)

Комментарий исходника

```
The list of all non-RDG uniform buffer references inlined into the shader parameter structure.
```

<a id="sym-1517828"></a>

## FRHIUniformBufferLayoutInitializer::LAYOUT_FIELD_INITIALIZED

Source/Runtime/RHI/Public/RHIUniformBufferLayoutInitializer.h, строка 190 · prototype

```
FRHIUniformBufferLayoutInitializer::LAYOUT_FIELD_INITIALIZED(uint16,RenderTargetsOffset,kUniformBufferInvalidOffset)
```

[Одноимённые определения макроса](macros.md#macro-1510)

Комментарий исходника

```
The render target binding slots offset, if it exists.
```

<a id="sym-1517829"></a>

## FRHIUniformBufferLayoutInitializer::LAYOUT_FIELD_INITIALIZED

Source/Runtime/RHI/Public/RHIUniformBufferLayoutInitializer.h, строка 193 · prototype

```
FRHIUniformBufferLayoutInitializer::LAYOUT_FIELD_INITIALIZED(FUniformBufferStaticSlot,StaticSlot,MAX_UNIFORM_BUFFER_STATIC_SLOTS)
```

[Одноимённые определения макроса](macros.md#macro-1510)

Комментарий исходника

```
The static slot (if applicable).
```

<a id="sym-1517830"></a>

## FRHIUniformBufferLayoutInitializer::LAYOUT_FIELD_INITIALIZED

Source/Runtime/RHI/Public/RHIUniformBufferLayoutInitializer.h, строка 196 · prototype

```
FRHIUniformBufferLayoutInitializer::LAYOUT_FIELD_INITIALIZED(EUniformBufferBindingFlags,BindingFlags,EUniformBufferBindingFlags::Shader)
```

[Одноимённые определения макроса](macros.md#macro-1510)

Комментарий исходника

```
The binding flags describing how this resource can be bound to the RHI.
```

<a id="sym-1517831"></a>

## FRHIUniformBufferLayoutInitializer::LAYOUT_FIELD_INITIALIZED

Source/Runtime/RHI/Public/RHIUniformBufferLayoutInitializer.h, строка 199 · prototype

```
FRHIUniformBufferLayoutInitializer::LAYOUT_FIELD_INITIALIZED(ERHIUniformBufferFlags,Flags,ERHIUniformBufferFlags::None)
```

[Одноимённые определения макроса](macros.md#macro-1510)

Комментарий исходника

```
Flags for the uniform buffer
```

<a id="sym-1517832"></a>

## operator ==

Source/Runtime/RHI/Public/RHIUniformBufferLayoutInitializer.h, строка 202 · function

```
bool operator ==(const FRHIUniformBufferLayoutInitializer & A,const FRHIUniformBufferLayoutInitializer & B)
```

AST · строки 202–208

```
204 Возвращает A.ConstantBufferSize == B.ConstantBufferSize && A.StaticSlot == B.StaticSlot && A.BindingFlags == B.BindingFlags && A.Resources == B.Resources
```

<a id="sym-1517833"></a>

## GetBlockCompressedFormatUAVAliasFormat

Source/Runtime/RHI/Public/RHIUtilities.h, строка 26 · function

```
EPixelFormat GetBlockCompressedFormatUAVAliasFormat(EPixelFormat Format)
```

AST · строки 26–48

```
28 Выбор ветви — switch (Format)
30   Ветка PF_DXT1
31   Ветка PF_BC4
32   Ветка PF_ETC1
33   Ветка PF_ETC2_RGB
34   Ветка PF_ETC2_R11_EAC
35     Возвращает PF_R32G32_UINT
37   Ветка PF_DXT3
38   Ветка PF_DXT5
39   Ветка PF_BC5
40   Ветка PF_BC6H
41   Ветка PF_BC7
42   Ветка PF_ETC2_RGBA
43   Ветка PF_ETC2_RG11_EAC
44     Возвращает PF_R32G32B32A32_UINT
47 Возвращает Format
```

<a id="sym-1517834"></a>

## IsUnormFormat

Source/Runtime/RHI/Public/RHIUtilities.h, строка 50 · function

```
bool IsUnormFormat(EPixelFormat Format)
```

AST · строки 50–63

```
52 Выбор ветви — switch (Format)
54   Ветка PF_R5G6B5_UNORM
55   Ветка PF_R16G16B16A16_UNORM
56   Ветка PF_B5G5R5A1_UNORM
57     Возвращает true
59   Ветка default
60     Выходит из ближайшего цикла или switch — break;
62 Возвращает false
```

<a id="sym-1517835"></a>

## IsSnormFormat

Source/Runtime/RHI/Public/RHIUtilities.h, строка 65 · function

```
bool IsSnormFormat(EPixelFormat Format)
```

AST · строки 65–78

```
67 Выбор ветви — switch (Format)
69   Ветка PF_R8G8B8A8_SNORM
70   Ветка PF_R16G16B16A16_SNORM
71   Ветка PF_G16R16_SNORM
72     Возвращает true
74   Ветка default
75     Выходит из ближайшего цикла или switch — break;
77 Возвращает false
```

<a id="sym-1517836"></a>

## IsUintFormat

Source/Runtime/RHI/Public/RHIUtilities.h, строка 80 · function

```
bool IsUintFormat(EPixelFormat Format)
```

AST · строки 80–98

```
82 Выбор ветви — switch (Format)
84   Ветка PF_R32_UINT
85   Ветка PF_R16_UINT
86   Ветка PF_R16G16B16A16_UINT
87   Ветка PF_R32G32B32A32_UINT
88   Ветка PF_R16G16_UINT
89   Ветка PF_R8_UINT
90   Ветка PF_R8G8B8A8_UINT
91   Ветка PF_R32G32_UINT
92     Возвращает true
94   Ветка default
95     Выходит из ближайшего цикла или switch — break;
97 Возвращает false
```

<a id="sym-1517837"></a>

## IsSintFormat

Source/Runtime/RHI/Public/RHIUtilities.h, строка 100 · function

```
bool IsSintFormat(EPixelFormat Format)
```

AST · строки 100–113

```
102 Выбор ветви — switch (Format)
104   Ветка PF_R32_SINT
105   Ветка PF_R16_SINT
106   Ветка PF_R16G16B16A16_SINT
107     Возвращает true
109   Ветка default
110     Выходит из ближайшего цикла или switch — break;
112 Возвращает false
```

<a id="sym-1517838"></a>

## RHIGetDefaultResourceState

Source/Runtime/RHI/Public/RHIUtilities.h, строка 116 · prototype

```
ERHIAccess RHIGetDefaultResourceState(ETextureCreateFlags InUsage,bool bInHasInitialData)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514356)

Комментарий исходника

```
Get the best default resource state for the given texture creation flags
```

<a id="sym-1517839"></a>

## RHIGetDefaultResourceState

Source/Runtime/RHI/Public/RHIUtilities.h, строка 119 · prototype

```
ERHIAccess RHIGetDefaultResourceState(EBufferUsageFlags InUsage,bool bInHasInitialData)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514357)

Комментарий исходника

```
Get the best default resource state for the given buffer creation flags
```

<a id="sym-1517840"></a>

## FTextureRWBuffer::FTextureRWBuffer

Source/Runtime/RHI/Public/RHIUtilities.h, строка 129 · prototype

```
FTextureRWBuffer::FTextureRWBuffer()
```

Явное объявление · строки 129–129

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1517841"></a>

## FTextureRWBuffer::~FTextureRWBuffer

Source/Runtime/RHI/Public/RHIUtilities.h, строка 131 · function

```
FTextureRWBuffer::~FTextureRWBuffer()
```

Передаёт управление Release без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 131–134

```
133 Вызывает Release()
```

<a id="sym-1517842"></a>

## FTextureRWBuffer::Initialize2D

Source/Runtime/RHI/Public/RHIUtilities.h, строка 138 · function

```
void FTextureRWBuffer::Initialize2D(FRHICommandListBase & RHICmdList,const TCHAR * InDebugName,uint32 BytesPerElement,uint32 SizeX,uint32 SizeY,EPixelFormat Format,ETextureCreateFlags Flags=DefaultTextureInitFlag)
```

AST · строки 138–149

```
140 Записывает в NumBytes значение SizeX * SizeY * BytesPerElement
142 Объявляет — const FRHITextureCreateDesc Desc = FRHITextureCreateDesc::Create2D(InDebugName, SizeX, SizeY, Format) .SetFlags(Flags);
146 Записывает в Buffer значение RHICmdList.CreateTexture(Desc)
147 Записывает в UAV значение RHICmdList.CreateUnorderedAccessView(Buffer, FRHIViewDesc::CreateTextureUAV().SetDimensionFromTexture(Buffer))
148 Записывает в SRV значение RHICmdList.CreateShaderResourceView(Buffer, FRHIViewDesc::CreateTextureSRV().SetDimensionFromTexture(Buffer))
```

<a id="sym-1517843"></a>

## FTextureRWBuffer::Initialize2D

Source/Runtime/RHI/Public/RHIUtilities.h, строка 152 · function

```
void FTextureRWBuffer::Initialize2D(const TCHAR * InDebugName,uint32 BytesPerElement,uint32 SizeX,uint32 SizeY,EPixelFormat Format,ETextureCreateFlags Flags=DefaultTextureInitFlag)
```

AST · строки 152–156

```
154 Объявляет — FRHICommandListBase& RHICmdList = FRHICommandListImmediate::Get();
155 Вызывает Initialize2D(RHICmdList, InDebugName, BytesPerElement, SizeX, SizeY, Format, Flags)
```

<a id="sym-1517844"></a>

## FTextureRWBuffer::Initialize3D

Source/Runtime/RHI/Public/RHIUtilities.h, строка 158 · function

```
void FTextureRWBuffer::Initialize3D(FRHICommandListBase & RHICmdList,const TCHAR * InDebugName,uint32 BytesPerElement,uint32 SizeX,uint32 SizeY,uint32 SizeZ,EPixelFormat Format,ETextureCreateFlags Flags=DefaultTextureInitFlag)
```

AST · строки 158–169

```
160 Записывает в NumBytes значение SizeX * SizeY * SizeZ * BytesPerElement
162 Объявляет — const FRHITextureCreateDesc Desc = FRHITextureCreateDesc::Create3D(InDebugName, SizeX, SizeY, SizeZ, Format) .SetFlags(Flags);
166 Записывает в Buffer значение RHICmdList.CreateTexture(Desc)
167 Записывает в UAV значение RHICmdList.CreateUnorderedAccessView(Buffer, FRHIViewDesc::CreateTextureUAV().SetDimensionFromTexture(Buffer))
168 Записывает в SRV значение RHICmdList.CreateShaderResourceView(Buffer, FRHIViewDesc::CreateTextureSRV().SetDimensionFromTexture(Buffer))
```

<a id="sym-1517845"></a>

## FTextureRWBuffer::Initialize3D

Source/Runtime/RHI/Public/RHIUtilities.h, строка 172 · function

```
void FTextureRWBuffer::Initialize3D(const TCHAR * InDebugName,uint32 BytesPerElement,uint32 SizeX,uint32 SizeY,uint32 SizeZ,EPixelFormat Format,ETextureCreateFlags Flags=DefaultTextureInitFlag)
```

AST · строки 172–176

```
174 Объявляет — FRHICommandListBase& RHICmdList = FRHICommandListImmediate::Get();
175 Вызывает Initialize3D(RHICmdList, InDebugName, BytesPerElement, SizeX, SizeY, SizeZ, Format, Flags)
```

<a id="sym-1517846"></a>

## FTextureRWBuffer::Release

Source/Runtime/RHI/Public/RHIUtilities.h, строка 178 · function

```
void FTextureRWBuffer::Release()
```

AST · строки 178–184

```
180 Записывает в NumBytes значение 0
181 Вызывает Buffer.SafeRelease()
182 Вызывает UAV.SafeRelease()
183 Вызывает SRV.SafeRelease()
```

<a id="sym-1517847"></a>

## FRWBuffer::FRWBuffer

Source/Runtime/RHI/Public/RHIUtilities.h, строка 197 · function

```
FRWBuffer::FRWBuffer()
```

AST · строки 197–199

```
198 Инициализирует — : NumBytes(0)
199 Пустое тело функции.
```

<a id="sym-1517848"></a>

## FRWBuffer::FRWBuffer

Source/Runtime/RHI/Public/RHIUtilities.h, строка 201 · function

```
FRWBuffer::FRWBuffer(FRWBuffer && Other)
```

AST · строки 201–208

```
202 Инициализирует — : Buffer(MoveTemp(Other.Buffer)) , UAV(MoveTemp(Other.UAV)) , SRV(MoveTemp(Other.SRV)) , NumBytes(Other.NumBytes)
207 Записывает в Other.NumBytes значение 0
```

<a id="sym-1517849"></a>

## FRWBuffer::FRWBuffer

Source/Runtime/RHI/Public/RHIUtilities.h, строка 210 · function

```
FRWBuffer::FRWBuffer(const FRWBuffer & Other)
```

AST · строки 210–216

```
211 Инициализирует — : Buffer(Other.Buffer) , UAV(Other.UAV) , SRV(Other.SRV) , NumBytes(Other.NumBytes)
215 Пустое тело функции.
```

<a id="sym-1517850"></a>

## FRWBuffer::operator =

Source/Runtime/RHI/Public/RHIUtilities.h, строка 218 · function

```
FRWBuffer & FRWBuffer::operator =(FRWBuffer && Other)
```

Границы Ctags · строки 218–227

```
220 Записывает в Buffer значение MoveTemp(Other.Buffer)
221 Записывает в UAV значение MoveTemp(Other.UAV)
222 Записывает в SRV значение MoveTemp(Other.SRV)
223 Записывает в NumBytes значение Other.NumBytes
224 Записывает в Other.NumBytes значение 0
226 Возвращает *this
```

<a id="sym-1517851"></a>

## FRWBuffer::operator =

Source/Runtime/RHI/Public/RHIUtilities.h, строка 229 · function

```
FRWBuffer & FRWBuffer::operator =(const FRWBuffer & Other)
```

Границы Ctags · строки 229–237

```
231 Записывает в Buffer значение Other.Buffer
232 Записывает в UAV значение Other.UAV
233 Записывает в SRV значение Other.SRV
234 Записывает в NumBytes значение Other.NumBytes
236 Возвращает *this
```

<a id="sym-1517852"></a>

## FRWBuffer::~FRWBuffer

Source/Runtime/RHI/Public/RHIUtilities.h, строка 239 · function

```
FRWBuffer::~FRWBuffer()
```

Передаёт управление Release без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 239–242

```
241 Вызывает Release()
```

<a id="sym-1517853"></a>

## FRWBuffer::Initialize

Source/Runtime/RHI/Public/RHIUtilities.h, строка 245 · function

```
void FRWBuffer::Initialize(FRHICommandListBase & RHICmdList,const TCHAR * InDebugName,uint32 BytesPerElement,uint32 NumElements,EPixelFormat Format,ERHIAccess InResourceState,EBufferUsageFlags AdditionalUsage=BUF_None,FResourceArrayUploadInterface * InResourceArray=nullptr)
```

AST · строки 245–276

```
248 Вызывает ensure(!(EnumHasAnyFlags(AdditionalUsage, BUF_FastVRAM) && !InDebugName))
250 Записывает в NumBytes значение BytesPerElement * NumElements
252 Объявляет — FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::CreateVertex(InDebugName, NumBytes) .AddUsage(EBufferUsageFlags::UnorderedAccess | EBufferUsageFlags::ShaderResource | AdditionalUsage) .SetInitialState(InResourceState) .SetClassName(ClassName) .SetOwnerName(OwnerName);
259 Если (InResourceArray)
261   Вызывает CreateDesc.SetInitActionResourceArray(InResourceArray)
264 Записывает в Buffer значение RHICmdList.CreateBuffer(CreateDesc)
265 Записывает в UAV значение RHICmdList.CreateUnorderedAccessView( Buffer, FRHIViewDesc::CreateBufferUAV() .SetType(FRHIViewDesc::EBufferType::Typed) .SetFormat(Format))
271 Записывает в SRV значение RHICmdList.CreateShaderResourceView( Buffer, FRHIViewDesc::CreateBufferSRV() .SetType(FRHIViewDesc::EBufferType::Typed) .SetFormat(Format))
```

<a id="sym-1517854"></a>

## FRWBuffer::Initialize

Source/Runtime/RHI/Public/RHIUtilities.h, строка 278 · function

```
void FRWBuffer::Initialize(FRHICommandListBase & RHICmdList,const TCHAR * InDebugName,uint32 BytesPerElement,uint32 NumElements,EPixelFormat Format,EBufferUsageFlags AdditionalUsage=BUF_None,FResourceArrayUploadInterface * InResourceArray=nullptr)
```

Передаёт управление Initialize с аргументами RHICmdList, InDebugName, BytesPerElement, NumElements, Format, ERHIAccess::UAVCompute, AdditionalUsage, InResourceArray. Сам вызов записан как отдельная инструкция.

AST · строки 278–281

```
280 Вызывает Initialize(RHICmdList, InDebugName, BytesPerElement, NumElements, Format, ERHIAccess::UAVCompute, AdditionalUsage, InResourceArray)
```

<a id="sym-1517855"></a>

## FRWBuffer::InitializeWithData

Source/Runtime/RHI/Public/RHIUtilities.h, строка 284 · function

```
void FRWBuffer::InitializeWithData(FRHICommandListBase & RHICmdList,const TCHAR * InDebugName,uint32 BytesPerElement,uint32 NumElements,EPixelFormat Format,ERHIAccess InResourceState,EBufferUsageFlags AdditionalUsage,LAMBDA && InitializerFunction)
```

AST · строки 284–313

```
287 Вызывает ensure(!(EnumHasAnyFlags(AdditionalUsage, BUF_FastVRAM) && !InDebugName))
289 Записывает в NumBytes значение BytesPerElement * NumElements
291 Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::CreateVertex(InDebugName, NumBytes) .AddUsage(EBufferUsageFlags::UnorderedAccess | EBufferUsageFlags::ShaderResource | AdditionalUsage) .SetInitialState(InResourceState) .SetClassName(ClassName) .SetOwnerName(OwnerName) .SetInitActionInitializer();
299 Объявляет — FRHIBufferInitializer Initializer = RHICmdList.CreateBufferInitializer(CreateDesc);
300 Вызывает InitializerFunction(Initializer)
301 Записывает в Buffer значение Initializer.Finalize()
303 Записывает в UAV значение RHICmdList.CreateUnorderedAccessView( Buffer, FRHIViewDesc::CreateBufferUAV() .SetType(FRHIViewDesc::EBufferType::Typed) .SetFormat(Format))
308 Записывает в SRV значение RHICmdList.CreateShaderResourceView( Buffer, FRHIViewDesc::CreateBufferSRV() .SetType(FRHIViewDesc::EBufferType::Typed) .SetFormat(Format))
```

<a id="sym-1517856"></a>

## FRWBuffer::Release

Source/Runtime/RHI/Public/RHIUtilities.h, строка 315 · function

```
void FRWBuffer::Release()
```

AST · строки 315–321

```
317 Записывает в NumBytes значение 0
318 Вызывает Buffer.SafeRelease()
319 Вызывает UAV.SafeRelease()
320 Вызывает SRV.SafeRelease()
```

<a id="sym-1517857"></a>

## FTextureReadBuffer2D::FTextureReadBuffer2D

Source/Runtime/RHI/Public/RHIUtilities.h, строка 331 · prototype

```
FTextureReadBuffer2D::FTextureReadBuffer2D()
```

Явное объявление · строки 331–331

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1517858"></a>

## FTextureReadBuffer2D::~FTextureReadBuffer2D

Source/Runtime/RHI/Public/RHIUtilities.h, строка 332 · function

```
FTextureReadBuffer2D::~FTextureReadBuffer2D()
```

Передаёт управление Release без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 332–335

```
334 Вызывает Release()
```

<a id="sym-1517859"></a>

## FTextureReadBuffer2D::Initialize

Source/Runtime/RHI/Public/RHIUtilities.h, строка 339 · function

```
void FTextureReadBuffer2D::Initialize(FRHICommandListBase & RHICmdList,const TCHAR * InDebugName,uint32 BytesPerElement,uint32 SizeX,uint32 SizeY,EPixelFormat Format,ETextureCreateFlags Flags=DefaultTextureInitFlag,FResourceBulkDataInterface * InBulkData=nullptr)
```

AST · строки 339–350

```
341 Записывает в NumBytes значение SizeX * SizeY * BytesPerElement
343 Объявляет — const FRHITextureCreateDesc Desc = FRHITextureCreateDesc::Create2D(InDebugName, SizeX, SizeY, Format) .SetFlags(Flags) .SetInitActionBulkData(InBulkData);
348 Записывает в Buffer значение RHICmdList.CreateTexture(Desc)
349 Записывает в SRV значение RHICmdList.CreateShaderResourceView(Buffer, FRHIViewDesc::CreateTextureSRV().SetDimensionFromTexture(Buffer))
```

<a id="sym-1517860"></a>

## FTextureReadBuffer2D::Initialize

Source/Runtime/RHI/Public/RHIUtilities.h, строка 353 · function

```
void FTextureReadBuffer2D::Initialize(const TCHAR * InDebugName,uint32 BytesPerElement,uint32 SizeX,uint32 SizeY,EPixelFormat Format,ETextureCreateFlags Flags=DefaultTextureInitFlag,FResourceBulkDataInterface * InBulkData=nullptr)
```

AST · строки 353–357

```
355 Объявляет — FRHICommandListBase& RHICmdList = FRHICommandListImmediate::Get();
356 Вызывает Initialize(RHICmdList, InDebugName, BytesPerElement, SizeX, SizeY, Format, Flags, InBulkData)
```

<a id="sym-1517861"></a>

## FTextureReadBuffer2D::Release

Source/Runtime/RHI/Public/RHIUtilities.h, строка 359 · function

```
void FTextureReadBuffer2D::Release()
```

AST · строки 359–364

```
361 Записывает в NumBytes значение 0
362 Вызывает Buffer.SafeRelease()
363 Вызывает SRV.SafeRelease()
```

<a id="sym-1517862"></a>

## FReadBuffer::FReadBuffer

Source/Runtime/RHI/Public/RHIUtilities.h, строка 374 · function

```
FReadBuffer::FReadBuffer()
```

AST · строки 374–374

```
374 Инициализирует — : NumBytes(0)
374 Пустое тело функции.
```

<a id="sym-1517863"></a>

## FReadBuffer::Initialize

Source/Runtime/RHI/Public/RHIUtilities.h, строка 376 · function

```
void FReadBuffer::Initialize(FRHICommandListBase & RHICmdList,const TCHAR * InDebugName,uint32 BytesPerElement,uint32 NumElements,EPixelFormat Format,EBufferUsageFlags AdditionalUsage=BUF_None,FResourceArrayUploadInterface * InResourceArray=nullptr)
```

AST · строки 376–396

```
378 Записывает в NumBytes значение BytesPerElement * NumElements
380 Объявляет — FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::CreateVertex(InDebugName, NumBytes) .AddUsage(EBufferUsageFlags::ShaderResource | AdditionalUsage) .SetInitialState(ERHIAccess::SRVMask);
385 Если (InResourceArray)
387   Вызывает CreateDesc.SetInitActionResourceArray(InResourceArray)
390 Записывает в Buffer значение RHICmdList.CreateBuffer(CreateDesc)
391 Записывает в SRV значение RHICmdList.CreateShaderResourceView( Buffer, FRHIViewDesc::CreateBufferSRV() .SetType(FRHIViewDesc::EBufferType::Typed) .SetFormat(Format))
```

<a id="sym-1517864"></a>

## FReadBuffer::InitializeWithData

Source/Runtime/RHI/Public/RHIUtilities.h, строка 399 · function

```
void FReadBuffer::InitializeWithData(FRHICommandListBase & RHICmdList,const TCHAR * InDebugName,uint32 BytesPerElement,uint32 NumElements,EPixelFormat Format,EBufferUsageFlags AdditionalUsage,LAMBDA && InitializerFunction)
```

AST · строки 399–419

```
401 Записывает в NumBytes значение BytesPerElement * NumElements
403 Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::CreateVertex(InDebugName, NumBytes) .AddUsage(EBufferUsageFlags::ShaderResource | AdditionalUsage) .SetInitialState(ERHIAccess::SRVMask) .SetInitActionInitializer();
409 Объявляет — FRHIBufferInitializer Initializer = RHICmdList.CreateBufferInitializer(CreateDesc);
410 Вызывает InitializerFunction(Initializer)
411 Записывает в Buffer значение Initializer.Finalize()
414 Записывает в SRV значение RHICmdList.CreateShaderResourceView( Buffer, FRHIViewDesc::CreateBufferSRV() .SetType(FRHIViewDesc::EBufferType::Typed) .SetFormat(Format))
```

<a id="sym-1517865"></a>

## FReadBuffer::Release

Source/Runtime/RHI/Public/RHIUtilities.h, строка 421 · function

```
void FReadBuffer::Release()
```

AST · строки 421–426

```
423 Записывает в NumBytes значение 0
424 Вызывает Buffer.SafeRelease()
425 Вызывает SRV.SafeRelease()
```

<a id="sym-1517866"></a>

## FRWBufferStructured::FRWBufferStructured

Source/Runtime/RHI/Public/RHIUtilities.h, строка 437 · function

```
FRWBufferStructured::FRWBufferStructured()
```

AST · строки 437–437

```
437 Инициализирует — : NumBytes(0)
437 Пустое тело функции.
```

<a id="sym-1517867"></a>

## FRWBufferStructured::~FRWBufferStructured

Source/Runtime/RHI/Public/RHIUtilities.h, строка 439 · function

```
FRWBufferStructured::~FRWBufferStructured()
```

Передаёт управление Release без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 439–442

```
441 Вызывает Release()
```

<a id="sym-1517868"></a>

## FRWBufferStructured::Initialize

Source/Runtime/RHI/Public/RHIUtilities.h, строка 444 · function

```
void FRWBufferStructured::Initialize(FRHICommandListBase & RHICmdList,const TCHAR * InDebugName,uint32 BytesPerElement,uint32 NumElements,EBufferUsageFlags AdditionalUsage=EBufferUsageFlags::None,bool bUseUavCounter=false,bool bAppendBuffer=false,ERHIAccess InitialState=ERHIAccess::UAVMask)
```

AST · строки 444–464

```
447 Вызывает ensure(!(EnumHasAnyFlags(AdditionalUsage, EBufferUsageFlags::FastVRAM) && !InDebugName))
449 Записывает в NumBytes значение BytesPerElement * NumElements
451 Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::CreateStructured(InDebugName, NumBytes, BytesPerElement) .AddUsage(EBufferUsageFlags::UnorderedAccess | EBufferUsageFlags::ShaderResource | AdditionalUsage) .SetInitialState(InitialState);
456 Записывает в Buffer значение RHICmdList.CreateBuffer(CreateDesc)
457 Записывает в UAV значение RHICmdList.CreateUnorderedAccessView( Buffer, FRHIViewDesc::CreateBufferUAV() .SetTypeFromBuffer(Buffer) .SetAtomicCounter(bUseUavCounter) .SetAppendBuffer(bAppendBuffer))
463 Записывает в SRV значение RHICmdList.CreateShaderResourceView(Buffer, FRHIViewDesc::CreateBufferSRV().SetTypeFromBuffer(Buffer))
```

<a id="sym-1517869"></a>

## FRWBufferStructured::InitializeWithData

Source/Runtime/RHI/Public/RHIUtilities.h, строка 467 · function

```
void FRWBufferStructured::InitializeWithData(FRHICommandListBase & RHICmdList,const TCHAR * InDebugName,uint32 BytesPerElement,uint32 NumElements,LAMBDA && InitializerFunction,EBufferUsageFlags AdditionalUsage=EBufferUsageFlags::None,bool bUseUavCounter=false,bool bAppendBuffer=false,ERHIAccess InitialState=ERHIAccess::UAVMask)
```

AST · строки 467–491

```
470 Вызывает ensure(!(EnumHasAnyFlags(AdditionalUsage, EBufferUsageFlags::FastVRAM) && !InDebugName))
472 Записывает в NumBytes значение BytesPerElement * NumElements
474 Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::CreateStructured(InDebugName, NumBytes, BytesPerElement) .AddUsage(EBufferUsageFlags::UnorderedAccess | EBufferUsageFlags::ShaderResource | AdditionalUsage) .SetInitialState(InitialState) .SetInitActionInitializer();
480 Объявляет — FRHIBufferInitializer Initializer = RHICmdList.CreateBufferInitializer(CreateDesc);
481 Вызывает InitializerFunction(Initializer)
482 Записывает в Buffer значение Initializer.Finalize()
484 Записывает в UAV значение RHICmdList.CreateUnorderedAccessView( Buffer, FRHIViewDesc::CreateBufferUAV() .SetTypeFromBuffer(Buffer) .SetAtomicCounter(bUseUavCounter) .SetAppendBuffer(bAppendBuffer))
490 Записывает в SRV значение RHICmdList.CreateShaderResourceView(Buffer, FRHIViewDesc::CreateBufferSRV().SetTypeFromBuffer(Buffer))
```

<a id="sym-1517870"></a>

## FRWBufferStructured::Release

Source/Runtime/RHI/Public/RHIUtilities.h, строка 493 · function

```
void FRWBufferStructured::Release()
```

AST · строки 493–499

```
495 Записывает в NumBytes значение 0
496 Вызывает Buffer.SafeRelease()
497 Вызывает UAV.SafeRelease()
498 Вызывает SRV.SafeRelease()
```

<a id="sym-1517871"></a>

## FByteAddressBuffer::FByteAddressBuffer

Source/Runtime/RHI/Public/RHIUtilities.h, строка 508 · prototype

```
FByteAddressBuffer::FByteAddressBuffer()
```

Явное объявление · строки 508–508

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1517872"></a>

## FByteAddressBuffer::Initialize

Source/Runtime/RHI/Public/RHIUtilities.h, строка 510 · function

```
void FByteAddressBuffer::Initialize(FRHICommandListBase & RHICmdList,const TCHAR * InDebugName,uint32 InNumBytes,EBufferUsageFlags AdditionalUsage=EBufferUsageFlags::None)
```

AST · строки 510–522

```
512 Записывает в NumBytes значение InNumBytes
513 Вызывает check( NumBytes % 4 == 0 )
515 Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::CreateStructured(InDebugName, NumBytes, 4) .AddUsage(EBufferUsageFlags::ShaderResource | EBufferUsageFlags::ByteAddressBuffer | AdditionalUsage) .SetInitialState(ERHIAccess::SRVMask);
520 Записывает в Buffer значение RHICmdList.CreateBuffer(CreateDesc)
521 Записывает в SRV значение RHICmdList.CreateShaderResourceView(Buffer, FRHIViewDesc::CreateBufferSRV().SetType(FRHIViewDesc::EBufferType::Raw))
```

<a id="sym-1517873"></a>

## FByteAddressBuffer::Initialize

Source/Runtime/RHI/Public/RHIUtilities.h, строка 525 · function

```
void FByteAddressBuffer::Initialize(FRHICommandListBase & RHICmdList,const TCHAR * InDebugName,TConstArrayView<TElement> InData)
```

AST · строки 525–539

```
527 Записывает в NumBytes значение InData.NumBytes()
528 Вызывает check( NumBytes % 4 == 0 )
530 Объявляет — FResourceArrayUploadArrayView UploadView(InData);
531 Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::CreateStructured(InDebugName, NumBytes, 4) .AddUsage(EBufferUsageFlags::ShaderResource | EBufferUsageFlags::ByteAddressBuffer) .SetInitialState(ERHIAccess::SRVMask) .SetInitActionResourceArray(&UploadView);
537 Записывает в Buffer значение RHICmdList.CreateBuffer(CreateDesc)
538 Записывает в SRV значение RHICmdList.CreateShaderResourceView(Buffer, FRHIViewDesc::CreateBufferSRV().SetType(FRHIViewDesc::EBufferType::Raw))
```

<a id="sym-1517874"></a>

## FByteAddressBuffer::Release

Source/Runtime/RHI/Public/RHIUtilities.h, строка 541 · function

```
void FByteAddressBuffer::Release()
```

AST · строки 541–546

```
543 Записывает в NumBytes значение 0
544 Вызывает Buffer.SafeRelease()
545 Вызывает SRV.SafeRelease()
```

<a id="sym-1517875"></a>

## FRWByteAddressBuffer::Initialize

Source/Runtime/RHI/Public/RHIUtilities.h, строка 554 · function

```
void FRWByteAddressBuffer::Initialize(FRHICommandListBase & RHICmdList,const TCHAR * DebugName,uint32 InNumBytes,EBufferUsageFlags AdditionalUsage=BUF_None)
```

AST · строки 554–558

```
556 Вызывает FByteAddressBuffer::Initialize(RHICmdList, DebugName, InNumBytes, BUF_UnorderedAccess | AdditionalUsage)
557 Записывает в UAV значение RHICmdList.CreateUnorderedAccessView(Buffer, FRHIViewDesc::CreateBufferUAV().SetType(FRHIViewDesc::EBufferType::Raw))
```

<a id="sym-1517876"></a>

## FRWByteAddressBuffer::Release

Source/Runtime/RHI/Public/RHIUtilities.h, строка 560 · function

```
void FRWByteAddressBuffer::Release()
```

AST · строки 560–564

```
562 Вызывает FByteAddressBuffer::Release()
563 Вызывает UAV.SafeRelease()
```

<a id="sym-1517877"></a>

## FDynamicReadBuffer::FDynamicReadBuffer

Source/Runtime/RHI/Public/RHIUtilities.h, строка 573 · function

```
FDynamicReadBuffer::FDynamicReadBuffer()
```

AST · строки 573–576

```
574 Инициализирует — : MappedBuffer(nullptr)
575 Пустое тело функции.
```

<a id="sym-1517878"></a>

## FDynamicReadBuffer::~FDynamicReadBuffer

Source/Runtime/RHI/Public/RHIUtilities.h, строка 578 · function

```
FDynamicReadBuffer::~FDynamicReadBuffer()
```

Передаёт управление Release без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 578–581

```
580 Вызывает Release()
```

<a id="sym-1517879"></a>

## FDynamicReadBuffer::Initialize

Source/Runtime/RHI/Public/RHIUtilities.h, строка 583 · function

```
void FDynamicReadBuffer::Initialize(FRHICommandListBase & RHICmdList,const TCHAR * DebugName,uint32 BytesPerElement,uint32 NumElements,EPixelFormat Format,EBufferUsageFlags AdditionalUsage=BUF_None)
```

Передаёт управление FReadBuffer::Initialize с аргументами RHICmdList, DebugName, BytesPerElement, NumElements, Format, AdditionalUsage. Сам вызов записан как отдельная инструкция.

AST · строки 583–592

```
591 Вызывает FReadBuffer::Initialize(RHICmdList, DebugName, BytesPerElement, NumElements, Format, AdditionalUsage)
```

<a id="sym-1517880"></a>

## FDynamicReadBuffer::Lock

Source/Runtime/RHI/Public/RHIUtilities.h, строка 597 · function

```
void FDynamicReadBuffer::Lock(FRHICommandListBase & RHICmdList)
```

AST · строки 597–602

```
599 Вызывает check(MappedBuffer == nullptr)
600 Вызывает check(IsValidRef(Buffer))
601 Записывает в MappedBuffer значение (uint8*)RHICmdList.LockBuffer(Buffer, 0, NumBytes, RLM_WriteOnly)
```

<a id="sym-1517881"></a>

## FDynamicReadBuffer::Unlock

Source/Runtime/RHI/Public/RHIUtilities.h, строка 607 · function

```
void FDynamicReadBuffer::Unlock(FRHICommandListBase & RHICmdList)
```

AST · строки 607–613

```
609 Вызывает check(MappedBuffer)
610 Вызывает check(IsValidRef(Buffer))
611 Вызывает RHICmdList.UnlockBuffer(Buffer)
612 Записывает в MappedBuffer значение nullptr
```

<a id="sym-1517882"></a>

## DecodeRenderTargetMode

Source/Runtime/RHI/Public/RHIUtilities.h, строка 620 · prototype

```
void DecodeRenderTargetMode(ESimpleRenderTargetMode Mode,ERenderTargetLoadAction & ColorLoadAction,ERenderTargetStoreAction & ColorStoreAction,ERenderTargetLoadAction & DepthLoadAction,ERenderTargetStoreAction & DepthStoreAction,ERenderTargetLoadAction & StencilLoadAction,ERenderTargetStoreAction & StencilStoreAction,FExclusiveDepthStencil DepthStencilUsage)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514358)

Комментарий исходника

```
Convert the ESimpleRenderTargetMode into usable values 
@todo: Can we easily put this into a .cpp somewhere?
```

<a id="sym-1517883"></a>

## TransitionRenderPassTargets

Source/Runtime/RHI/Public/RHIUtilities.h, строка 622 · function

```
void TransitionRenderPassTargets(FRHICommandList & RHICmdList,const FRHIRenderPassInfo & RPInfo)
```

AST · строки 622–644

```
624 Объявляет — FRHITransitionInfo Transitions[MaxSimultaneousRenderTargets];
625 Объявляет — int32 TransitionIndex = 0;
626 Объявляет — uint32 NumColorRenderTargets = RPInfo.GetNumColorRenderTargets();
627 Цикл — for (uint32 Index = 0; Index < NumColorRenderTargets; Index++)
629   Объявляет — const FRHIRenderPassInfo::FColorEntry& ColorRenderTarget = RPInfo.ColorRenderTargets[Index];
630   Если (ColorRenderTarget.RenderTarget != nullptr)
632     Записывает в Transitions[TransitionIndex] значение FRHITransitionInfo(ColorRenderTarget.RenderTarget, ERHIAccess::Unknown, ERHIAccess::RTV)
633     Операция — TransitionIndex++
637 Объявляет — const FRHIRenderPassInfo::FDepthStencilEntry& DepthStencilTarget = RPInfo.DepthStencilRenderTarget;
638 Если (DepthStencilTarget.DepthStencilTarget != nullptr && (RPInfo.DepthStencilRenderTarget.ExclusiveDepthStencil.IsAnyWrite()))
640   Вызывает RHICmdList.Transition(FRHITransitionInfo(DepthStencilTarget.DepthStencilTarget, ERHIAccess::Unknown, ERHIAccess::DSVRead | ERHIAccess::DSVWrite))
643 Вызывает RHICmdList.Transition(MakeArrayView(Transitions, TransitionIndex))
```

<a id="sym-1517884"></a>

## ClearRenderTarget

Source/Runtime/RHI/Public/RHIUtilities.h, строка 647 · function

```
void ClearRenderTarget(FRHICommandList & RHICmdList,FRHITexture * Texture,uint32 MipIndex=0,uint32 ArraySlice=0)
```

AST · строки 647–655

```
649 Вызывает check(Texture)
650 Объявляет — FRHIRenderPassInfo Info(Texture, ERenderTargetActions::Clear_Store);
651 Записывает в Info.ColorRenderTargets[0].MipIndex значение (uint8)MipIndex
652 Записывает в Info.ColorRenderTargets[0].ArraySlice значение (int32)ArraySlice
653 Вызывает RHICmdList.BeginRenderPass(Info, TEXT("ClearRenderTarget"))
654 Вызывает RHICmdList.EndRenderPass()
```

<a id="sym-1517885"></a>

## TransitionAndCopyTexture

Source/Runtime/RHI/Public/RHIUtilities.h, строка 657 · function

```
void TransitionAndCopyTexture(FRHICommandList & RHICmdList,FRHITexture * SrcTexture,FRHITexture * DstTexture,const FRHICopyTextureInfo & Info)
```

AST · строки 657–681

```
659 Вызывает check(SrcTexture && DstTexture)
660 Вызывает check(SrcTexture->GetNumSamples() == DstTexture->GetNumSamples())
662 Если (SrcTexture == DstTexture)
664   Вызывает RHICmdList.Transition({ FRHITransitionInfo(SrcTexture, ERHIAccess::Unknown, ERHIAccess::SRVMask) })
667   Завершает вызов без значения
670 Вызывает RHICmdList.Transition({ FRHITransitionInfo(SrcTexture, ERHIAccess::Unknown, ERHIAccess::CopySrc), FRHITransitionInfo(DstTexture, ERHIAccess::Unknown, ERHIAccess::CopyDest) })
675 Вызывает RHICmdList.CopyTexture(SrcTexture, DstTexture, Info)
677 Вызывает RHICmdList.Transition({ FRHITransitionInfo(SrcTexture, ERHIAccess::CopySrc, ERHIAccess::SRVMask), FRHITransitionInfo(DstTexture, ERHIAccess::CopyDest, ERHIAccess::SRVMask) })
```

<a id="sym-1517886"></a>

## GetVertexCountForPrimitiveCount

Source/Runtime/RHI/Public/RHIUtilities.h, строка 689 · function

```
uint32 GetVertexCountForPrimitiveCount(uint32 NumPrimitives,uint32 PrimitiveType)
```

AST · строки 689–697

```
691 Операция — static_assert(PT_Num == 6, "This function needs to be updated");
692 Объявляет — uint32 Factor = (PrimitiveType == PT_TriangleList) ? 3 : (PrimitiveType == PT_LineList) ? 2 : (PrimitiveType == PT_RectList) ? 3 : 1;
693 Объявляет — uint32 Offset = (PrimitiveType == PT_TriangleStrip) ? 2 : 0;
695 Возвращает NumPrimitives * Factor + Offset
```

<a id="sym-1517887"></a>

## ComputeAnisotropyRT

Source/Runtime/RHI/Public/RHIUtilities.h, строка 699 · function

```
uint32 ComputeAnisotropyRT(int32 InitializerMaxAnisotropy)
```

AST · строки 699–705

```
701 Объявляет — static const auto CVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.MaxAnisotropy"));
702 Объявляет — int32 CVarValue = CVar->GetValueOnAnyThread();
704 Возвращает FMath::Clamp(InitializerMaxAnisotropy > 0 ? InitializerMaxAnisotropy : CVarValue, 1, 16)
```

<a id="sym-1517888"></a>

## FDumpTransitionsHelper::DumpResourceTransition

Source/Runtime/RHI/Public/RHIUtilities.h, строка 716 · prototype

```
void FDumpTransitionsHelper::DumpResourceTransition(const FName & ResourceName,const ERHIAccess TransitionType)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514320)

<a id="sym-1517889"></a>

## FDumpTransitionsHelper::DumpTransitionForResourceHandler

Source/Runtime/RHI/Public/RHIUtilities.h, строка 719 · prototype

```
void FDumpTransitionsHelper::DumpTransitionForResourceHandler()
```

[Разбор связанной реализации](symbols-1515.md#sym-1514319)

<a id="sym-1517890"></a>

## SetDepthBoundsTest

Source/Runtime/RHI/Public/RHIUtilities.h, строка 732 · prototype

```
void SetDepthBoundsTest(FRHICommandList & RHICmdList,float WorldSpaceDepthNear,float WorldSpaceDepthFar,const FMatrix & ProjectionMatrix)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514322)

<a id="sym-1517891"></a>

## RHIGetSyncInterval

Source/Runtime/RHI/Public/RHIUtilities.h, строка 735 · prototype

```
uint32 RHIGetSyncInterval()
```

[Разбор связанной реализации](symbols-1515.md#sym-1514347)

Комментарий исходника

```
Returns the value of the rhi.SyncInterval CVar.
```

<a id="sym-1517892"></a>

## RHIGetSyncSlackMS

Source/Runtime/RHI/Public/RHIUtilities.h, строка 738 · prototype

```
float RHIGetSyncSlackMS()
```

[Разбор связанной реализации](symbols-1515.md#sym-1514348)

Комментарий исходника

```
Returns the value of the rhi.SyncSlackMS CVar or length of a full frame interval if the frame offset system is disabled.
```

<a id="sym-1517893"></a>

## RHIGetPresentThresholds

Source/Runtime/RHI/Public/RHIUtilities.h, строка 741 · prototype

```
void RHIGetPresentThresholds(float & OutTopPercent,float & OutBottomPercent)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514350)

Комментарий исходника

```
Returns the top and bottom vsync present thresholds (the values of rhi.PresentThreshold.Top and rhi.PresentThreshold.Bottom)
```

<a id="sym-1517894"></a>

## RHIGetSyncAllowVariable

Source/Runtime/RHI/Public/RHIUtilities.h, строка 744 · prototype

```
bool RHIGetSyncAllowVariable()
```

[Разбор связанной реализации](symbols-1515.md#sym-1514349)

Комментарий исходника

```
Returns the value of the rhi.SyncAllowVariable CVar.
```

<a id="sym-1517895"></a>

## RHITriggerTaskEventOnFlip

Source/Runtime/RHI/Public/RHIUtilities.h, строка 746 · prototype

```
void RHITriggerTaskEventOnFlip(uint64 PresentIndex,const UE::Tasks::FTaskEvent & TaskEvent)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514351)

<a id="sym-1517896"></a>

## RHIInitializeFlipTracking

Source/Runtime/RHI/Public/RHIUtilities.h, строка 748 · prototype

```
void RHIInitializeFlipTracking()
```

[Разбор связанной реализации](symbols-1515.md#sym-1514352)

<a id="sym-1517897"></a>

## RHIShutdownFlipTracking

Source/Runtime/RHI/Public/RHIUtilities.h, строка 749 · prototype

```
void RHIShutdownFlipTracking()
```

[Разбор связанной реализации](symbols-1515.md#sym-1514355)

<a id="sym-1517898"></a>

## RHIGetFrameTime

Source/Runtime/RHI/Public/RHIUtilities.h, строка 752 · prototype

```
float RHIGetFrameTime()
```

[Разбор связанной реализации](symbols-1515.md#sym-1514354)

Комментарий исходника

```
Sets the FrameIndex and InputTime for the current frame.
```

<a id="sym-1517899"></a>

## RHICalculateFrameTime

Source/Runtime/RHI/Public/RHIUtilities.h, строка 754 · prototype

```
void RHICalculateFrameTime()
```

[Разбор связанной реализации](symbols-1515.md#sym-1514353)

<a id="sym-1517900"></a>

## RHIGetPreferredAdapterVendor

Source/Runtime/RHI/Public/RHIUtilities.h, строка 757 · prototype

```
EGpuVendorId RHIGetPreferredAdapterVendor()
```

[Разбор связанной реализации](symbols-1515.md#sym-1514359)

Комментарий исходника

```
Returns the VendorID of the preferred vendor or -1 if none were specified.
```

<a id="sym-1517901"></a>

## FRHIFrameInfo::FRHIFrameInfo

Source/Runtime/RHI/Public/RHIUtilities.h, строка 777 · function

```
FRHIFrameInfo::FRHIFrameInfo()
```

AST · строки 777–778

```
778 Пустое тело функции.
```

<a id="sym-1517902"></a>

## FRHIFrameInfo::~FRHIFrameInfo

Source/Runtime/RHI/Public/RHIUtilities.h, строка 780 · function

```
FRHIFrameInfo::~FRHIFrameInfo()
```

AST · строки 780–780

```
780 Пустое тело функции.
```

<a id="sym-1517903"></a>

## FRHIFrameInfo::SetInputSampleMarker

Source/Runtime/RHI/Public/RHIUtilities.h, строка 785 · prototype

```
void FRHIFrameInfo::SetInputSampleMarker(uint64 FrameIndex)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514360)

<a id="sym-1517904"></a>

## FRHIFrameInfo::SetPresentCounter

Source/Runtime/RHI/Public/RHIUtilities.h, строка 786 · prototype

```
void FRHIFrameInfo::SetPresentCounter(uint64 FrameIndex,uint64 PresentCounter)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514361)

<a id="sym-1517905"></a>

## FRHIFrameInfo::SetVsyncDetails

Source/Runtime/RHI/Public/RHIUtilities.h, строка 787 · prototype

```
void FRHIFrameInfo::SetVsyncDetails(const FRHIFlipDetails & NewFlipFrame)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514362)

<a id="sym-1517906"></a>

## FRHIFrameInfo::GetAverageInputLatencyInMs

Source/Runtime/RHI/Public/RHIUtilities.h, строка 789 · function

```
float FRHIFrameInfo::GetAverageInputLatencyInMs()
```

AST · строки 789–789

```
789 Возвращает AverageInputLatencyMs
```

<a id="sym-1517907"></a>

## FRHIFrameInfo::ComputeHistory

Source/Runtime/RHI/Public/RHIUtilities.h, строка 792 · prototype

```
void FRHIFrameInfo::ComputeHistory(uint64 FrameIndex)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514363)

<a id="sym-1517908"></a>

## FRHIFrameInfo::Trim

Source/Runtime/RHI/Public/RHIUtilities.h, строка 793 · prototype

```
void FRHIFrameInfo::Trim()
```

[Разбор связанной реализации](symbols-1515.md#sym-1514364)

<a id="sym-1517909"></a>

## RHIFrameInfoSetInputSampleMarker

Source/Runtime/RHI/Public/RHIUtilities.h, строка 800 · prototype

```
void RHIFrameInfoSetInputSampleMarker(uint64 FrameNumber)
```

[Разбор связанной реализации](symbols-1518.md#sym-1517912)

<a id="sym-1517910"></a>

## RHIFrameInfoSetPresentCounter

Source/Runtime/RHI/Public/RHIUtilities.h, строка 801 · prototype

```
void RHIFrameInfoSetPresentCounter(uint64 FrameNumber,uint64 PresentCounter)
```

[Разбор связанной реализации](symbols-1518.md#sym-1517913)

<a id="sym-1517911"></a>

## RHIFrameInfoSetVsyncDetails

Source/Runtime/RHI/Public/RHIUtilities.h, строка 802 · prototype

```
void RHIFrameInfoSetVsyncDetails(const FRHIFlipDetails & NewFlipFrame)
```

[Разбор связанной реализации](symbols-1518.md#sym-1517914)

<a id="sym-1517912"></a>

## RHIFrameInfoSetInputSampleMarker

Source/Runtime/RHI/Public/RHIUtilities.h, строка 804 · function

```
void RHIFrameInfoSetInputSampleMarker(uint64 FrameNumber)
```

AST · строки 804–804

```
804 Пустое тело функции.
```

<a id="sym-1517913"></a>

## RHIFrameInfoSetPresentCounter

Source/Runtime/RHI/Public/RHIUtilities.h, строка 805 · function

```
void RHIFrameInfoSetPresentCounter(uint64 FrameNumber,uint64 PresentCounter)
```

AST · строки 805–805

```
805 Пустое тело функции.
```

<a id="sym-1517914"></a>

## RHIFrameInfoSetVsyncDetails

Source/Runtime/RHI/Public/RHIUtilities.h, строка 806 · function

```
void RHIFrameInfoSetVsyncDetails(const FRHIFlipDetails & NewFlipFrame)
```

AST · строки 806–806

```
806 Пустое тело функции.
```

<a id="sym-1517915"></a>

## FValidationRHI::FValidationRHI

Source/Runtime/RHI/Public/RHIValidation.h, строка 46 · prototype

```
FValidationRHI::FValidationRHI(FDynamicRHI * InRHI)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514396)

<a id="sym-1517916"></a>

## FValidationRHI::~FValidationRHI

Source/Runtime/RHI/Public/RHIValidation.h, строка 47 · prototype

```
FValidationRHI::~FValidationRHI()
```

[Разбор связанной реализации](symbols-1515.md#sym-1514397)

<a id="sym-1517917"></a>

## FValidationRHI::ValidateThreadGroupCount

Source/Runtime/RHI/Public/RHIValidation.h, строка 49 · function

```
void FValidationRHI::ValidateThreadGroupCount(uint32 ThreadGroupCountX,uint32 ThreadGroupCountY,uint32 ThreadGroupCountZ)
```

AST · строки 49–54

```
51 Вызывает RHI_VALIDATION_CHECK((ThreadGroupCountX <= (uint32)GRHIMaxDispatchThreadGroupsPerDimension.X), *FString::Printf(TEXT("ThreadGroupCountX is invalid: %u. Must be greater than 0 and less than %d"), ThreadGroupCountX, GRHIMaxDispatchThreadGroupsPerDimension.X))
52 Вызывает RHI_VALIDATION_CHECK((ThreadGroupCountY <= (uint32)GRHIMaxDispatchThreadGroupsPerDimension.Y), *FString::Printf(TEXT("ThreadGroupCountY is invalid: %u. Must be greater than 0 and less than %d"), ThreadGroupCountY, GRHIMaxDispatchThreadGroupsPerDimension.Y))
53 Вызывает RHI_VALIDATION_CHECK((ThreadGroupCountZ <= (uint32)GRHIMaxDispatchThreadGroupsPerDimension.Z), *FString::Printf(TEXT("ThreadGroupCountZ is invalid: %u. Must be greater than 0 and less than %d"), ThreadGroupCountZ, GRHIMaxDispatchThreadGroupsPerDimension.Z))
```

<a id="sym-1517918"></a>

## FValidationRHI::ValidateIndirectArgsBuffer

Source/Runtime/RHI/Public/RHIValidation.h, строка 56 · function

```
void FValidationRHI::ValidateIndirectArgsBuffer(FRHIBuffer * ArgumentBuffer,uint32 ArgumentOffset,uint32 ArgumentSize,uint32 ArgumentsBoundarySize)
```

AST · строки 56–68

```
58 Объявляет — auto GetBufferDesc = [&]() -> FString { return FString::Printf(TEXT("Buffer: %s, Size: %u, Stride: %u, Offset: %u, ArgSize: %u"), ArgumentBuffer->GetDebugName(), ArgumentBuffer->GetSize(), ArgumentBuffer->GetStride(), ArgumentOffset, ArgumentSize); };
59 Вызывает RHI_VALIDATION_CHECK(EnumHasAnyFlags(ArgumentBuffer->GetUsage(), EBufferUsageFlags::VertexBuffer | EBufferUsageFlags::ByteAddressBuffer), *FString::Printf(TEXT("Indirect argument buffer must be a vertex or byte address buffer to be used as an indirect dispatch parameter. %s"), *GetBufferDesc()))
60 Вызывает RHI_VALIDATION_CHECK(EnumHasAnyFlags(ArgumentBuffer->GetUsage(), EBufferUsageFlags::DrawIndirect), *FString::Printf(TEXT("Indirect dispatch parameter buffer was not flagged with BUF_DrawIndirect. %s"), *GetBufferDesc()))
61 Вызывает RHI_VALIDATION_CHECK((ArgumentOffset % 4) == 0, *FString::Printf(TEXT("Indirect argument offset must be a multiple of 4. %s"), *GetBufferDesc()))
62 Вызывает RHI_VALIDATION_CHECK((ArgumentOffset + ArgumentSize) <= ArgumentBuffer->GetSize(), *FString::Printf(TEXT("Indirect argument doesn't fit in the buffer. %s"), *GetBufferDesc()))
63 Если (ArgumentsBoundarySize > 0)
65   Вызывает RHI_VALIDATION_CHECK(ArgumentOffset / ArgumentsBoundarySize == (ArgumentOffset + sizeof(FRHIDispatchIndirectParametersNoPadding) - 1) / ArgumentsBoundarySize, *FString::Printf(TEXT("Indirect arguments cannot cross %d byte boundary. %s"), ArgumentsBoundarySize, *GetBufferDesc()))
```

<a id="sym-1517919"></a>

## FValidationRHI::ValidateIndirectArgsBuffer::__anon72a8fdfc0102

Source/Runtime/RHI/Public/RHIValidation.h, строка 58 · function

```
FString FValidationRHI::ValidateIndirectArgsBuffer::__anon72a8fdfc0102()
```

Лямбда AST · строки 58–58

```
58 Захват лямбды — [&]
58 Возвращает FString::Printf(TEXT("Buffer: %s, Size: %u, Stride: %u, Offset: %u, ArgSize: %u"), ArgumentBuffer->GetDebugName(), ArgumentBuffer->GetSize(), ArgumentBuffer->GetStride(), ArgumentOffset, ArgumentSize)
```

<a id="sym-1517920"></a>

## FValidationRHI::ValidateDispatchIndirectArgsBuffer

Source/Runtime/RHI/Public/RHIValidation.h, строка 70 · function

```
void FValidationRHI::ValidateDispatchIndirectArgsBuffer(FRHIBuffer * ArgumentBuffer,uint32 ArgumentOffset)
```

AST · строки 70–73

```
72 Вызывает ValidateIndirectArgsBuffer(ArgumentBuffer, ArgumentOffset, sizeof(FRHIDispatchIndirectParametersNoPadding), PLATFORM_DISPATCH_INDIRECT_ARGUMENT_BOUNDARY_SIZE)
```

<a id="sym-1517921"></a>

## FValidationRHI::Init

Source/Runtime/RHI/Public/RHIValidation.h, строка 75 · function

```
void FValidationRHI::Init()
```

AST · строки 75–82

```
77 Вызывает RHI->Init()
78 Записывает в RHIName значение RHI->GetName()
79 Обновляет RHIName операцией += с TEXT("_Validation")
80 Записывает в RenderThreadFrameID значение 0
81 Записывает в RHIThreadFrameID значение 0
```

<a id="sym-1517922"></a>

## FValidationRHI::PostInit

Source/Runtime/RHI/Public/RHIValidation.h, строка 85 · function

```
void FValidationRHI::PostInit()
```

AST · строки 85–91

```
88 Вызывает check(RHI->PixelFormatBlockBytes.Num() <= PixelFormatBlockBytes.Num())
89 Записывает в RHI->PixelFormatBlockBytes значение PixelFormatBlockBytes
90 Вызывает RHI->PostInit()
```

<a id="sym-1517923"></a>

## FValidationRHI::Shutdown

Source/Runtime/RHI/Public/RHIValidation.h, строка 94 · function

```
void FValidationRHI::Shutdown()
```

Передаёт управление RHI->Shutdown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 94–97

```
96 Вызывает RHI->Shutdown()
```

<a id="sym-1517924"></a>

## FValidationRHI::GetName

Source/Runtime/RHI/Public/RHIValidation.h, строка 99 · function

```
const TCHAR * FValidationRHI::GetName()
```

AST · строки 99–102

```
101 Возвращает *RHIName
```

<a id="sym-1517925"></a>

## FValidationRHI::GetInterfaceType

Source/Runtime/RHI/Public/RHIValidation.h, строка 104 · function

```
ERHIInterfaceType FValidationRHI::GetInterfaceType() const
```

Возвращает результат RHI->GetInterfaceType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–107

```
106 Возвращает RHI->GetInterfaceType()
```

<a id="sym-1517926"></a>

## FValidationRHI::GetNonValidationRHI

Source/Runtime/RHI/Public/RHIValidation.h, строка 109 · function

```
FDynamicRHI * FValidationRHI::GetNonValidationRHI()
```

AST · строки 109–112

```
111 Возвращает RHI
```

<a id="sym-1517927"></a>

## FValidationRHI::RHIEndFrame_RenderThread

Source/Runtime/RHI/Public/RHIValidation.h, строка 116 · prototype

```
void FValidationRHI::RHIEndFrame_RenderThread(FRHICommandListImmediate & RHICmdList)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514441)

<a id="sym-1517928"></a>

## FValidationRHI::RHIEndFrame

Source/Runtime/RHI/Public/RHIValidation.h, строка 117 · prototype

```
void FValidationRHI::RHIEndFrame(const FRHIEndFrameArgs & Args)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514442)

<a id="sym-1517929"></a>

## FValidationRHI::RHICreateSamplerState

Source/Runtime/RHI/Public/RHIValidation.h, строка 120 · function

```
FSamplerStateRHIRef FValidationRHI::RHICreateSamplerState(const FSamplerStateInitializerRHI & Initializer)
```

Возвращает результат RHI->RHICreateSamplerState с аргументами Initializer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–123

```
122 Возвращает RHI->RHICreateSamplerState(Initializer)
```

<a id="sym-1517930"></a>

## FValidationRHI::RHICreateRasterizerState

Source/Runtime/RHI/Public/RHIValidation.h, строка 126 · function

```
FRasterizerStateRHIRef FValidationRHI::RHICreateRasterizerState(const FRasterizerStateInitializerRHI & Initializer)
```

Возвращает результат RHI->RHICreateRasterizerState с аргументами Initializer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–129

```
128 Возвращает RHI->RHICreateRasterizerState(Initializer)
```

<a id="sym-1517931"></a>

## FValidationRHI::RHICreateDepthStencilState

Source/Runtime/RHI/Public/RHIValidation.h, строка 132 · function

```
FDepthStencilStateRHIRef FValidationRHI::RHICreateDepthStencilState(const FDepthStencilStateInitializerRHI & Initializer)
```

AST · строки 132–182

```
134 Объявляет — FDepthStencilStateRHIRef State = RHI->RHICreateDepthStencilState(Initializer);
138 Объявляет — FExclusiveDepthStencil::Type DepthStencilMode = FExclusiveDepthStencil::DepthNop_StencilNop;
139 Если (Initializer.DepthTest != CF_Always || Initializer.bEnableDepthWrite)
141   Записывает в DepthStencilMode значение Initializer.bEnableDepthWrite ? FExclusiveDepthStencil::DepthWrite : FExclusiveDepthStencil::DepthRead
147 Если (Initializer.bEnableFrontFaceStencil || Initializer.bEnableBackFaceStencil)
149   Объявляет — bool bBackFaceStencilWriteEnabled = false;
152   Если (Initializer.bEnableBackFaceStencil)
154     Записывает в bBackFaceStencilWriteEnabled значение (Initializer.BackFaceStencilFailStencilOp != SO_Keep || Initializer.BackFacePassStencilOp != SO_Keep || Initializer.BackFaceDepthFailStencilOp != SO_Keep)
160   Если (Initializer.StencilReadMask != 0)
162     Записывает в DepthStencilMode значение FExclusiveDepthStencil::Type(DepthStencilMode | FExclusiveDepthStencil::StencilRead)
164   Если (Initializer.StencilWriteMask != 0)
166     Объявляет — bool bFrontFaceStencilWriteEnabled = Initializer.FrontFaceStencilFailStencilOp != SO_Keep || Initializer.FrontFacePassStencilOp != SO_Keep || Initializer.FrontFaceDepthFailStencilOp != SO_Keep;
171     Если (bFrontFaceStencilWriteEnabled || bBackFaceStencilWriteEnabled)
173       Записывает в DepthStencilMode значение FExclusiveDepthStencil::Type(DepthStencilMode | FExclusiveDepthStencil::StencilWrite)
177 Записывает в State->ActualDSMode значение DepthStencilMode
180 Записывает в DepthStencilStates.FindOrAdd(State.GetReference()) значение Initializer
181 Возвращает State
```

<a id="sym-1517932"></a>

## FValidationRHI::RHICreateBlendState

Source/Runtime/RHI/Public/RHIValidation.h, строка 185 · function

```
FBlendStateRHIRef FValidationRHI::RHICreateBlendState(const FBlendStateInitializerRHI & Initializer)
```

Возвращает результат RHI->RHICreateBlendState с аргументами Initializer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 185–188

```
187 Возвращает RHI->RHICreateBlendState(Initializer)
```

<a id="sym-1517933"></a>

## FValidationRHI::RHICreateVertexDeclaration

Source/Runtime/RHI/Public/RHIValidation.h, строка 191 · function

```
FVertexDeclarationRHIRef FValidationRHI::RHICreateVertexDeclaration(const FVertexDeclarationElementList & Elements)
```

Возвращает результат RHI->RHICreateVertexDeclaration с аргументами Elements. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 191–194

```
193 Возвращает RHI->RHICreateVertexDeclaration(Elements)
```

<a id="sym-1517934"></a>

## FValidationRHI::RHICreatePixelShader

Source/Runtime/RHI/Public/RHIValidation.h, строка 197 · function

```
FPixelShaderRHIRef FValidationRHI::RHICreatePixelShader(const FRHICreateShaderDesc & CreateShaderDesc)
```

Возвращает результат RHI->RHICreatePixelShader с аргументами CreateShaderDesc. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 197–200

```
199 Возвращает RHI->RHICreatePixelShader(CreateShaderDesc)
```

<a id="sym-1517935"></a>

## FValidationRHI::RHICreateVertexShader

Source/Runtime/RHI/Public/RHIValidation.h, строка 203 · function

```
FVertexShaderRHIRef FValidationRHI::RHICreateVertexShader(const FRHICreateShaderDesc & CreateShaderDesc)
```

Возвращает результат RHI->RHICreateVertexShader с аргументами CreateShaderDesc. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 203–206

```
205 Возвращает RHI->RHICreateVertexShader(CreateShaderDesc)
```

<a id="sym-1517936"></a>

## FValidationRHI::RHICreateGeometryShader

Source/Runtime/RHI/Public/RHIValidation.h, строка 209 · function

```
FGeometryShaderRHIRef FValidationRHI::RHICreateGeometryShader(const FRHICreateShaderDesc & CreateShaderDesc)
```

AST · строки 209–213

```
211 Вызывает check(RHISupportsGeometryShaders(GMaxRHIShaderPlatform))
212 Возвращает RHI->RHICreateGeometryShader(CreateShaderDesc)
```

<a id="sym-1517937"></a>

## FValidationRHI::RHICreateMeshShader

Source/Runtime/RHI/Public/RHIValidation.h, строка 216 · function

```
FMeshShaderRHIRef FValidationRHI::RHICreateMeshShader(const FRHICreateShaderDesc & CreateShaderDesc)
```

AST · строки 216–220

```
218 Вызывает check(RHISupportsMeshShadersTier0(GMaxRHIShaderPlatform))
219 Возвращает RHI->RHICreateMeshShader(CreateShaderDesc)
```

<a id="sym-1517938"></a>

## FValidationRHI::RHICreateAmplificationShader

Source/Runtime/RHI/Public/RHIValidation.h, строка 223 · function

```
FAmplificationShaderRHIRef FValidationRHI::RHICreateAmplificationShader(const FRHICreateShaderDesc & CreateShaderDesc)
```

AST · строки 223–227

```
225 Вызывает check(RHISupportsMeshShadersTier0(GMaxRHIShaderPlatform))
226 Возвращает RHI->RHICreateAmplificationShader(CreateShaderDesc)
```

<a id="sym-1517939"></a>

## FValidationRHI::FlushPendingLogs

Source/Runtime/RHI/Public/RHIValidation.h, строка 230 · function

```
void FValidationRHI::FlushPendingLogs()
```

Передаёт управление RHI->FlushPendingLogs без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 230–233

```
232 Вызывает RHI->FlushPendingLogs()
```

<a id="sym-1517940"></a>

## FValidationRHI::RHICreateComputeShader

Source/Runtime/RHI/Public/RHIValidation.h, строка 236 · function

```
FComputeShaderRHIRef FValidationRHI::RHICreateComputeShader(const FRHICreateShaderDesc & CreateShaderDesc)
```

Возвращает результат RHI->RHICreateComputeShader с аргументами CreateShaderDesc. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 236–239

```
238 Возвращает RHI->RHICreateComputeShader(CreateShaderDesc)
```

<a id="sym-1517941"></a>

## FValidationRHI::RHICreateShaderLibrary

Source/Runtime/RHI/Public/RHIValidation.h, строка 249 · function

```
FRHIShaderLibraryRef FValidationRHI::RHICreateShaderLibrary(EShaderPlatform Platform,FString const & FilePath,FString const & Name)
```

Возвращает результат RHI->RHICreateShaderLibrary с аргументами Platform, FilePath, Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 249–252

```
251 Возвращает RHI->RHICreateShaderLibrary(Platform, FilePath, Name)
```

<a id="sym-1517942"></a>

## FValidationRHI::RHICreateGPUFence

Source/Runtime/RHI/Public/RHIValidation.h, строка 254 · function

```
FGPUFenceRHIRef FValidationRHI::RHICreateGPUFence(const FName & Name)
```

Возвращает результат RHI->RHICreateGPUFence с аргументами Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 254–257

```
256 Возвращает RHI->RHICreateGPUFence(Name)
```

<a id="sym-1517943"></a>

## FValidationRHI::RHIWriteGPUFence_TopOfPipe

Source/Runtime/RHI/Public/RHIValidation.h, строка 259 · function

```
void FValidationRHI::RHIWriteGPUFence_TopOfPipe(FRHICommandListBase & RHICmdList,FRHIGPUFence * FenceRHI)
```

Передаёт управление RHI->RHIWriteGPUFence_TopOfPipe с аргументами RHICmdList, FenceRHI. Сам вызов записан как отдельная инструкция.

AST · строки 259–262

```
261 Вызывает RHI->RHIWriteGPUFence_TopOfPipe(RHICmdList, FenceRHI)
```

<a id="sym-1517944"></a>

## FValidationRHI::RHICreateTransition

Source/Runtime/RHI/Public/RHIValidation.h, строка 264 · prototype

```
void FValidationRHI::RHICreateTransition(FRHITransition * Transition,const FRHITransitionCreateInfo & CreateInfo)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514409)

<a id="sym-1517945"></a>

## FValidationRHI::RHIReleaseTransition

Source/Runtime/RHI/Public/RHIValidation.h, строка 266 · function

```
void FValidationRHI::RHIReleaseTransition(FRHITransition * Transition)
```

Передаёт управление RHI->RHIReleaseTransition с аргументами Transition. Сам вызов записан как отдельная инструкция.

AST · строки 266–269

```
268 Вызывает RHI->RHIReleaseTransition(Transition)
```

<a id="sym-1517946"></a>

## FValidationRHI::RHICreateTransientResourceAllocator

Source/Runtime/RHI/Public/RHIValidation.h, строка 271 · prototype

```
IRHITransientResourceAllocator * FValidationRHI::RHICreateTransientResourceAllocator()
```

[Разбор связанной реализации](symbols-1515.md#sym-1514398)

<a id="sym-1517947"></a>

## FValidationRHI::RHICreateStagingBuffer

Source/Runtime/RHI/Public/RHIValidation.h, строка 278 · function

```
FStagingBufferRHIRef FValidationRHI::RHICreateStagingBuffer()
```

Возвращает результат RHI->RHICreateStagingBuffer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 278–281

```
280 Возвращает RHI->RHICreateStagingBuffer()
```

<a id="sym-1517948"></a>

## FValidationRHI::RHILockStagingBuffer

Source/Runtime/RHI/Public/RHIValidation.h, строка 292 · function

```
void * FValidationRHI::RHILockStagingBuffer(FRHIStagingBuffer * StagingBuffer,FRHIGPUFence * Fence,uint32 Offset,uint32 SizeRHI)
```

Возвращает результат RHI->RHILockStagingBuffer с аргументами StagingBuffer, Fence, Offset, SizeRHI. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 292–295

```
294 Возвращает RHI->RHILockStagingBuffer(StagingBuffer, Fence, Offset, SizeRHI)
```

<a id="sym-1517949"></a>

## FValidationRHI::RHIUnlockStagingBuffer

Source/Runtime/RHI/Public/RHIValidation.h, строка 301 · function

```
void FValidationRHI::RHIUnlockStagingBuffer(FRHIStagingBuffer * StagingBuffer)
```

Передаёт управление RHI->RHIUnlockStagingBuffer с аргументами StagingBuffer. Сам вызов записан как отдельная инструкция.

AST · строки 301–304

```
303 Вызывает RHI->RHIUnlockStagingBuffer(StagingBuffer)
```

<a id="sym-1517950"></a>

## FValidationRHI::LockStagingBuffer_RenderThread

Source/Runtime/RHI/Public/RHIValidation.h, строка 316 · function

```
void * FValidationRHI::LockStagingBuffer_RenderThread(class FRHICommandListImmediate & RHICmdList,FRHIStagingBuffer * StagingBuffer,FRHIGPUFence * Fence,uint32 Offset,uint32 SizeRHI)
```

Возвращает результат RHI->LockStagingBuffer_RenderThread с аргументами RHICmdList, StagingBuffer, Fence, Offset, SizeRHI. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 316–319

```
318 Возвращает RHI->LockStagingBuffer_RenderThread(RHICmdList, StagingBuffer, Fence, Offset, SizeRHI)
```

<a id="sym-1517951"></a>

## FValidationRHI::UnlockStagingBuffer_RenderThread

Source/Runtime/RHI/Public/RHIValidation.h, строка 326 · function

```
void FValidationRHI::UnlockStagingBuffer_RenderThread(class FRHICommandListImmediate & RHICmdList,FRHIStagingBuffer * StagingBuffer)
```

Передаёт управление RHI->UnlockStagingBuffer_RenderThread с аргументами RHICmdList, StagingBuffer. Сам вызов записан как отдельная инструкция.

AST · строки 326–329

```
328 Вызывает RHI->UnlockStagingBuffer_RenderThread(RHICmdList, StagingBuffer)
```

<a id="sym-1517952"></a>

## FValidationRHI::RHIMapStagingSurface_RenderThread

Source/Runtime/RHI/Public/RHIValidation.h, строка 331 · function

```
void FValidationRHI::RHIMapStagingSurface_RenderThread(class FRHICommandListImmediate & RHICmdList,FRHITexture * Texture,uint32 GPUIndex,FRHIGPUFence * Fence,void * & OutData,int32 & OutWidth,int32 & OutHeight)
```

Передаёт управление RHI->RHIMapStagingSurface_RenderThread с аргументами RHICmdList, Texture, GPUIndex, Fence, OutData, OutWidth, OutHeight. Сам вызов записан как отдельная инструкция.

AST · строки 331–334

```
333 Вызывает RHI->RHIMapStagingSurface_RenderThread(RHICmdList, Texture, GPUIndex, Fence, OutData, OutWidth, OutHeight)
```

<a id="sym-1517953"></a>

## FValidationRHI::RHIUnmapStagingSurface_RenderThread

Source/Runtime/RHI/Public/RHIValidation.h, строка 336 · function

```
void FValidationRHI::RHIUnmapStagingSurface_RenderThread(class FRHICommandListImmediate & RHICmdList,FRHITexture * Texture,uint32 GPUIndex)
```

Передаёт управление RHI->RHIUnmapStagingSurface_RenderThread с аргументами RHICmdList, Texture, GPUIndex. Сам вызов записан как отдельная инструкция.

AST · строки 336–339

```
338 Вызывает RHI->RHIUnmapStagingSurface_RenderThread(RHICmdList, Texture, GPUIndex)
```

<a id="sym-1517954"></a>

## FValidationRHI::RHICreateBoundShaderState

Source/Runtime/RHI/Public/RHIValidation.h, строка 341 · function

```
FBoundShaderStateRHIRef FValidationRHI::RHICreateBoundShaderState(FRHIVertexDeclaration * VertexDeclaration,FRHIVertexShader * VertexShader,FRHIPixelShader * PixelShader,FRHIGeometryShader * GeometryShader)
```

Возвращает результат RHI->RHICreateBoundShaderState с аргументами VertexDeclaration, VertexShader, PixelShader, GeometryShader. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 341–344

```
343 Возвращает RHI->RHICreateBoundShaderState(VertexDeclaration, VertexShader, PixelShader, GeometryShader)
```

<a id="sym-1517955"></a>

## FValidationRHI::RHICreateBoundShaderState

Source/Runtime/RHI/Public/RHIValidation.h, строка 347 · function

```
FBoundShaderStateRHIRef FValidationRHI::RHICreateBoundShaderState(FRHIAmplificationShader * AmplificationShader,FRHIMeshShader * MeshShader,FRHIPixelShader * PixelShader)
```

Возвращает результат RHI->RHICreateBoundShaderState с аргументами AmplificationShader, MeshShader, PixelShader. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 347–350

```
349 Возвращает RHI->RHICreateBoundShaderState(AmplificationShader, MeshShader, PixelShader)
```

<a id="sym-1517956"></a>

## FValidationRHI::RHICreateGraphicsPipelineState

Source/Runtime/RHI/Public/RHIValidation.h, строка 353 · function

```
FGraphicsPipelineStateRHIRef FValidationRHI::RHICreateGraphicsPipelineState(const FGraphicsPipelineStateInitializer & Initializer)
```

AST · строки 353–362

```
355 Вызывает ValidatePipeline(Initializer)
356 Объявляет — FGraphicsPipelineStateRHIRef PSO = RHI->RHICreateGraphicsPipelineState(Initializer);
357 Если (PSO.IsValid())
359   Записывает в PSO->DSMode значение Initializer.DepthStencilState->ActualDSMode
361 Возвращает PSO
```

<a id="sym-1517957"></a>

## FValidationRHI::RHICreateComputePipelineState

Source/Runtime/RHI/Public/RHIValidation.h, строка 364 · function

```
TRefCountPtr<FRHIComputePipelineState> FValidationRHI::RHICreateComputePipelineState(const FComputePipelineStateInitializer & Initializer)
```

Возвращает результат RHI->RHICreateComputePipelineState с аргументами Initializer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 364–367

```
366 Возвращает RHI->RHICreateComputePipelineState(Initializer)
```

<a id="sym-1517958"></a>

## FValidationRHI::RHICreateUniformBuffer

Source/Runtime/RHI/Public/RHIValidation.h, строка 377 · function

```
FUniformBufferRHIRef FValidationRHI::RHICreateUniformBuffer(const void * Contents,const FRHIUniformBufferLayout * Layout,EUniformBufferUsage Usage,EUniformBufferValidation Validation)
```

AST · строки 377–390

```
379 Вызывает check(Layout)
380 Вызывает check(Layout->Resources.Num() > 0 || Layout->ConstantBufferSize > 0)
381 Объявляет — FUniformBufferRHIRef UniformBuffer = RHI->RHICreateUniformBuffer(Contents, Layout, Usage, Validation);
388 Вызывает UniformBuffer->InitLifetimeTracking(IsInRHIThread() ? RHIThreadFrameID : RenderThreadFrameID.load(std::memory_order_relaxed), Contents, Usage)
389 Возвращает UniformBuffer
```

<a id="sym-1517959"></a>

## FValidationRHI::RHIUpdateUniformBuffer

Source/Runtime/RHI/Public/RHIValidation.h, строка 392 · function

```
void FValidationRHI::RHIUpdateUniformBuffer(FRHICommandListBase & RHICmdList,FRHIUniformBuffer * UniformBufferRHI,const void * Contents)
```

AST · строки 392–402

```
394 Вызывает check(UniformBufferRHI)
395 Вызывает check(Contents)
396 Вызывает RHI->RHIUpdateUniformBuffer(RHICmdList, UniformBufferRHI, Contents)
398 Вызывает RHICmdList.EnqueueLambda([this, UniformBufferRHI] (FRHICommandListBase& RHICmdList) { UniformBufferRHI->UpdateAllocation(RHIThreadFrameID); })
```

<a id="sym-1517960"></a>

## FValidationRHI::RHIUpdateUniformBuffer::__anon72a8fdfc0202

Source/Runtime/RHI/Public/RHIValidation.h, строка 399 · function

```
FValidationRHI::RHIUpdateUniformBuffer::__anon72a8fdfc0202(FRHICommandListBase& RHICmdList)
```

Лямбда AST · строки 399–401

```
398 Захват лямбды — [this, UniformBufferRHI]
400 Вызывает UniformBufferRHI->UpdateAllocation(RHIThreadFrameID)
```

<a id="sym-1517961"></a>

## FValidationRHI::RHICreateBufferInitializer

Source/Runtime/RHI/Public/RHIValidation.h, строка 404 · function

```
FRHIBufferInitializer FValidationRHI::RHICreateBufferInitializer(FRHICommandListBase & RHICmdList,const FRHIBufferCreateDesc & CreateDesc)
```

Возвращает результат RHI->RHICreateBufferInitializer с аргументами RHICmdList, CreateDesc. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 404–407

```
406 Возвращает RHI->RHICreateBufferInitializer(RHICmdList, CreateDesc)
```

<a id="sym-1517962"></a>

## FValidationRHI::RHILockBuffer

Source/Runtime/RHI/Public/RHIValidation.h, строка 410 · prototype

```
void * FValidationRHI::RHILockBuffer(class FRHICommandListBase & RHICmdList,FRHIBuffer * Buffer,uint32 Offset,uint32 SizeRHI,EResourceLockMode LockMode)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514412)

Комментарий исходника

```
FlushType: Flush RHI Thread
```

<a id="sym-1517963"></a>

## FValidationRHI::RHILockBufferMGPU

Source/Runtime/RHI/Public/RHIValidation.h, строка 411 · prototype

```
void * FValidationRHI::RHILockBufferMGPU(class FRHICommandListBase & RHICmdList,FRHIBuffer * Buffer,uint32 GPUIndex,uint32 Offset,uint32 SizeRHI,EResourceLockMode LockMode)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514413)

<a id="sym-1517964"></a>

## FValidationRHI::RHIUnlockBuffer

Source/Runtime/RHI/Public/RHIValidation.h, строка 414 · function

```
void FValidationRHI::RHIUnlockBuffer(class FRHICommandListBase & RHICmdList,FRHIBuffer * Buffer)
```

Передаёт управление RHI->RHIUnlockBuffer с аргументами RHICmdList, Buffer. Сам вызов записан как отдельная инструкция.

AST · строки 414–417

```
416 Вызывает RHI->RHIUnlockBuffer(RHICmdList, Buffer)
```

<a id="sym-1517965"></a>

## FValidationRHI::RHIUnlockBufferMGPU

Source/Runtime/RHI/Public/RHIValidation.h, строка 418 · function

```
void FValidationRHI::RHIUnlockBufferMGPU(class FRHICommandListBase & RHICmdList,FRHIBuffer * Buffer,uint32 GPUIndex)
```

Передаёт управление RHI->RHIUnlockBufferMGPU с аргументами RHICmdList, Buffer, GPUIndex. Сам вызов записан как отдельная инструкция.

AST · строки 418–421

```
420 Вызывает RHI->RHIUnlockBufferMGPU(RHICmdList, Buffer, GPUIndex)
```

<a id="sym-1517966"></a>

## FValidationRHI::RHIUpdateAllocationTags

Source/Runtime/RHI/Public/RHIValidation.h, строка 424 · function

```
void FValidationRHI::RHIUpdateAllocationTags(class FRHICommandListBase & RHICmdList,FRHIBuffer * Buffer)
```

Передаёт управление RHI->RHIUpdateAllocationTags с аргументами RHICmdList, Buffer. Сам вызов записан как отдельная инструкция.

AST · строки 424–427

```
426 Вызывает RHI->RHIUpdateAllocationTags(RHICmdList, Buffer)
```

<a id="sym-1517967"></a>

## FValidationRHI::RHICreateTextureReference

Source/Runtime/RHI/Public/RHIValidation.h, строка 430 · function

```
FTextureReferenceRHIRef FValidationRHI::RHICreateTextureReference(FRHICommandListBase & RHICmdList,FRHITexture * InReferencedTexture)
```

Возвращает результат RHI->RHICreateTextureReference с аргументами RHICmdList, InReferencedTexture. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 430–433

```
432 Возвращает RHI->RHICreateTextureReference(RHICmdList, InReferencedTexture)
```

<a id="sym-1517968"></a>

## FValidationRHI::RHIUpdateTextureReference

Source/Runtime/RHI/Public/RHIValidation.h, строка 434 · function

```
void FValidationRHI::RHIUpdateTextureReference(FRHICommandListBase & RHICmdList,FRHITextureReference * TextureRef,FRHITexture * NewTexture)
```

Передаёт управление RHI->RHIUpdateTextureReference с аргументами RHICmdList, TextureRef, NewTexture. Сам вызов записан как отдельная инструкция.

AST · строки 434–437

```
436 Вызывает RHI->RHIUpdateTextureReference(RHICmdList, TextureRef, NewTexture)
```

<a id="sym-1517969"></a>

## FValidationRHI::RHICreateShaderResourceView

Source/Runtime/RHI/Public/RHIValidation.h, строка 439 · prototype

```
FShaderResourceViewRHIRef FValidationRHI::RHICreateShaderResourceView(class FRHICommandListBase & RHICmdList,FRHIViewableResource * Resource,FRHIViewDesc const & ViewDesc)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514415)

<a id="sym-1517970"></a>

## FValidationRHI::RHICreateUnorderedAccessView

Source/Runtime/RHI/Public/RHIValidation.h, строка 440 · prototype

```
FUnorderedAccessViewRHIRef FValidationRHI::RHICreateUnorderedAccessView(class FRHICommandListBase & RHICmdList,FRHIViewableResource * Resource,FRHIViewDesc const & ViewDesc)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514416)

<a id="sym-1517971"></a>

## FValidationRHI::RHICreateResourceCollection

Source/Runtime/RHI/Public/RHIValidation.h, строка 442 · function

```
FRHIResourceCollectionRef FValidationRHI::RHICreateResourceCollection(FRHICommandListBase & RHICmdList,TConstArrayView<FRHIResourceCollectionMember> InMembers)
```

Возвращает результат RHI->RHICreateResourceCollection с аргументами RHICmdList, InMembers. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 442–445

```
444 Возвращает RHI->RHICreateResourceCollection(RHICmdList, InMembers)
```

<a id="sym-1517972"></a>

## FValidationRHI::RHIUpdateResourceCollection

Source/Runtime/RHI/Public/RHIValidation.h, строка 447 · function

```
void FValidationRHI::RHIUpdateResourceCollection(FRHICommandListBase & RHICmdList,FRHIResourceCollection * InResourceCollection,uint32 InStartIndex,TConstArrayView<FRHIResourceCollectionMember> InMemberUpdates)
```

AST · строки 447–453

```
449 Вызывает RHI_VALIDATION_CHECK(InStartIndex < static_cast<uint32>(InResourceCollection->GetMembers().Num()) && InStartIndex + InMemberUpdates.Num() <= static_cast<uint32>(InResourceCollection->GetMembers().Num()), *FString::Printf(TEXT("ResourceCollection update range of [%d, %d) is invalid for a ResourceCollection of size '%d'"), InStartIndex, InStartIndex + InMemberUpdates.Num(), InResourceCollection->GetMembers().Num()))
452 Вызывает RHI->RHIUpdateResourceCollection(RHICmdList, InResourceCollection, InStartIndex, InMemberUpdates)
```

<a id="sym-1517973"></a>

## FValidationRHI::RHICalcTexturePlatformSize

Source/Runtime/RHI/Public/RHIValidation.h, строка 455 · function

```
FRHICalcTextureSizeResult FValidationRHI::RHICalcTexturePlatformSize(FRHITextureDesc const & Desc,uint32 FirstMipIndex)
```

AST · строки 455–461

```
457 Вызывает ensure(Desc.IsValid())
458 Вызывает ensure(FirstMipIndex < Desc.NumMips)
460 Возвращает RHI->RHICalcTexturePlatformSize(Desc, FirstMipIndex)
```

<a id="sym-1517974"></a>

## FValidationRHI::RHIGetTextureMemoryStats

Source/Runtime/RHI/Public/RHIValidation.h, строка 468 · function

```
void FValidationRHI::RHIGetTextureMemoryStats(FTextureMemoryStats & OutStats)
```

Передаёт управление RHI->RHIGetTextureMemoryStats с аргументами OutStats. Сам вызов записан как отдельная инструкция.

AST · строки 468–471

```
470 Вызывает RHI->RHIGetTextureMemoryStats(OutStats)
```

<a id="sym-1517975"></a>

## FValidationRHI::RHIGetTextureMemoryVisualizeData

Source/Runtime/RHI/Public/RHIValidation.h, строка 485 · function

```
bool FValidationRHI::RHIGetTextureMemoryVisualizeData(FColor * TextureData,int32 SizeX,int32 SizeY,int32 Pitch,int32 PixelSize)
```

Возвращает результат RHI->RHIGetTextureMemoryVisualizeData с аргументами TextureData, SizeX, SizeY, Pitch, PixelSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 485–488

```
487 Возвращает RHI->RHIGetTextureMemoryVisualizeData(TextureData, SizeX, SizeY, Pitch, PixelSize)
```

<a id="sym-1517976"></a>

## FValidationRHI::FRHIValidationTextureInitializer::FRHIValidationTextureInitializer

Source/Runtime/RHI/Public/RHIValidation.h, строка 492 · function

```
FValidationRHI::FRHIValidationTextureInitializer::FRHIValidationTextureInitializer(const FRHITextureCreateDesc & CreateDesc,FRHITextureInitializer && InOther)
```

AST · строки 492–504

```
493 Инициализирует — : FRHITextureInitializer(MoveTemp(InOther))
495 Объявляет — FFinalizeCallback OriginalFinalizeCallback = MoveTemp(FinalizeCallback);
496 Записывает в FinalizeCallback значение [OriginalFinalizeCallback = MoveTemp(OriginalFinalizeCallback)](FRHICommandListBase& RHICmdList) { FTextureRHIRef Texture = OriginalFinalizeCallback(RHICmdList); ensure(Texture->IsBarrierTrackingInitialized()); return Texture; }
```

<a id="sym-1517977"></a>

## FValidationRHI::FRHIValidationTextureInitializer::FRHIValidationTextureInitializer::__anon72a8fdfc0302

Source/Runtime/RHI/Public/RHIValidation.h, строка 497 · function

```
FValidationRHI::FRHIValidationTextureInitializer::FRHIValidationTextureInitializer::__anon72a8fdfc0302(FRHICommandListBase& RHICmdList)
```

Лямбда AST · строки 497–501

```
496 Захват лямбды — [OriginalFinalizeCallback = MoveTemp(OriginalFinalizeCallback)]
498 Объявляет — FTextureRHIRef Texture = OriginalFinalizeCallback(RHICmdList);
499 Вызывает ensure(Texture->IsBarrierTrackingInitialized())
500 Возвращает Texture
```

<a id="sym-1517978"></a>

## FValidationRHI::RHICreateTextureInitializer

Source/Runtime/RHI/Public/RHIValidation.h, строка 508 · function

```
FRHITextureInitializer FValidationRHI::RHICreateTextureInitializer(FRHICommandListBase & RHICmdList,const FRHITextureCreateDesc & CreateDesc)
```

AST · строки 508–512

```
510 Вызывает CreateDesc.CheckValidity()
511 Возвращает FRHIValidationTextureInitializer(CreateDesc, RHI->RHICreateTextureInitializer(RHICmdList, CreateDesc))
```

<a id="sym-1517979"></a>

## FValidationRHI::RHIAsyncCreateTexture2D

Source/Runtime/RHI/Public/RHIValidation.h, строка 530 · function

```
FTextureRHIRef FValidationRHI::RHIAsyncCreateTexture2D(uint32 SizeX,uint32 SizeY,uint8 Format,uint32 NumMips,ETextureCreateFlags Flags,ERHIAccess InResourceState,void ** InitialMipData,uint32 NumInitialMips,const TCHAR * DebugName,FGraphEventRef & OutCompletionEvent)
```

AST · строки 530–537

```
532 Вызывает check(GRHISupportsAsyncTextureCreation)
533 Вызывает ensure(FMath::Max(SizeX, SizeY) >= (1u << (FMath::Max(1u, NumMips) - 1)))
534 Объявляет — FTextureRHIRef Texture = RHI->RHIAsyncCreateTexture2D(SizeX, SizeY, Format, NumMips, Flags, InResourceState, InitialMipData, NumInitialMips, DebugName, OutCompletionEvent);
535 Вызывает ensure(Texture->IsBarrierTrackingInitialized())
536 Возвращает Texture
```

<a id="sym-1517980"></a>

## FValidationRHI::RHIReplaceResources

Source/Runtime/RHI/Public/RHIValidation.h, строка 539 · function

```
void FValidationRHI::RHIReplaceResources(FRHICommandListBase & RHICmdList,TArray<FRHIResourceReplaceInfo> && ReplaceInfos)
```

AST · строки 539–542

```
541 Вызывает RHI->RHIReplaceResources(RHICmdList, MoveTemp(ReplaceInfos))
```

<a id="sym-1517981"></a>

## FValidationRHI::RHIComputeMemorySize

Source/Runtime/RHI/Public/RHIValidation.h, строка 551 · function

```
uint32 FValidationRHI::RHIComputeMemorySize(FRHITexture * TextureRHI)
```

Возвращает результат RHI->RHIComputeMemorySize с аргументами TextureRHI. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 551–554

```
553 Возвращает RHI->RHIComputeMemorySize(TextureRHI)
```

<a id="sym-1517982"></a>

## FValidationRHI::RHILockTexture

Source/Runtime/RHI/Public/RHIValidation.h, строка 556 · prototype

```
FRHILockTextureResult FValidationRHI::RHILockTexture(FRHICommandListImmediate & RHICmdList,const FRHILockTextureArgs & Arguments)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514417)

<a id="sym-1517983"></a>

## FValidationRHI::RHIUnlockTexture

Source/Runtime/RHI/Public/RHIValidation.h, строка 557 · prototype

```
void FValidationRHI::RHIUnlockTexture(FRHICommandListImmediate & RHICmdList,const FRHILockTextureArgs & Arguments)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514418)

<a id="sym-1517984"></a>

## FValidationRHI::RHIUpdateTexture2D

Source/Runtime/RHI/Public/RHIValidation.h, строка 568 · function

```
void FValidationRHI::RHIUpdateTexture2D(FRHICommandListBase & RHICmdList,FRHITexture * Texture,uint32 MipIndex,const struct FUpdateTextureRegion2D & UpdateRegion,uint32 SourcePitch,const uint8 * SourceData)
```

Передаёт управление RHI->RHIUpdateTexture2D с аргументами RHICmdList, Texture, MipIndex, UpdateRegion, SourcePitch, SourceData. Сам вызов записан как отдельная инструкция.

AST · строки 568–571

```
570 Вызывает RHI->RHIUpdateTexture2D(RHICmdList, Texture, MipIndex, UpdateRegion, SourcePitch, SourceData)
```

<a id="sym-1517985"></a>

## FValidationRHI::RHIUpdateFromBufferTexture2D

Source/Runtime/RHI/Public/RHIValidation.h, строка 573 · function

```
void FValidationRHI::RHIUpdateFromBufferTexture2D(FRHICommandListBase & RHICmdList,FRHITexture * Texture,uint32 MipIndex,const struct FUpdateTextureRegion2D & UpdateRegion,uint32 SourcePitch,FRHIBuffer * Buffer,uint32 BufferOffset)
```

Передаёт управление RHI->RHIUpdateFromBufferTexture2D с аргументами RHICmdList, Texture, MipIndex, UpdateRegion, SourcePitch, Buffer, BufferOffset. Сам вызов записан как отдельная инструкция.

AST · строки 573–576

```
575 Вызывает RHI->RHIUpdateFromBufferTexture2D(RHICmdList, Texture, MipIndex, UpdateRegion, SourcePitch, Buffer, BufferOffset)
```

<a id="sym-1517986"></a>

## FValidationRHI::RHIUpdateTexture3D

Source/Runtime/RHI/Public/RHIValidation.h, строка 588 · function

```
void FValidationRHI::RHIUpdateTexture3D(FRHICommandListBase & RHICmdList,FRHITexture * Texture,uint32 MipIndex,const struct FUpdateTextureRegion3D & UpdateRegion,uint32 SourceRowPitch,uint32 SourceDepthPitch,const uint8 * SourceData)
```

Передаёт управление RHI->RHIUpdateTexture3D с аргументами RHICmdList, Texture, MipIndex, UpdateRegion, SourceRowPitch, SourceDepthPitch, SourceData. Сам вызов записан как отдельная инструкция.

AST · строки 588–591

```
590 Вызывает RHI->RHIUpdateTexture3D(RHICmdList, Texture, MipIndex, UpdateRegion, SourceRowPitch, SourceDepthPitch, SourceData)
```

<a id="sym-1517987"></a>

## FValidationRHI::RHIBindDebugLabelName

Source/Runtime/RHI/Public/RHIValidation.h, строка 594 · prototype

```
void FValidationRHI::RHIBindDebugLabelName(FRHICommandListBase & RHICmdList,FRHITexture * Texture,const TCHAR * Name)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514426)

Комментарий исходника

```
FlushType: Thread safe
```

<a id="sym-1517988"></a>

## FValidationRHI::RHIBindDebugLabelName

Source/Runtime/RHI/Public/RHIValidation.h, строка 596 · prototype

```
void FValidationRHI::RHIBindDebugLabelName(FRHICommandListBase & RHICmdList,FRHIBuffer * Buffer,const TCHAR * Name)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514428)

<a id="sym-1517989"></a>

## FValidationRHI::RHIBindDebugLabelName

Source/Runtime/RHI/Public/RHIValidation.h, строка 598 · prototype

```
void FValidationRHI::RHIBindDebugLabelName(FRHICommandListBase & RHICmdList,FRHIUnorderedAccessView * UnorderedAccessViewRHI,const TCHAR * Name)
```

[Разбор связанной реализации](symbols-1515.md#sym-1514430)

<a id="sym-1517990"></a>

## FValidationRHI::RHIReadSurfaceData

Source/Runtime/RHI/Public/RHIValidation.h, строка 605 · function

```
void FValidationRHI::RHIReadSurfaceData(FRHITexture * Texture,FIntRect Rect,TArray<FColor> & OutData,FReadSurfaceDataFlags InFlags)
```

Передаёт управление RHI->RHIReadSurfaceData с аргументами Texture, Rect, OutData, InFlags. Сам вызов записан как отдельная инструкция.

AST · строки 605–608

```
607 Вызывает RHI->RHIReadSurfaceData(Texture, Rect, OutData, InFlags)
```

<a id="sym-1517991"></a>

## FValidationRHI::RHIReadSurfaceData

Source/Runtime/RHI/Public/RHIValidation.h, строка 611 · function

```
void FValidationRHI::RHIReadSurfaceData(FRHITexture * Texture,FIntRect Rect,TArray<FLinearColor> & OutData,FReadSurfaceDataFlags InFlags)
```

Передаёт управление RHI->RHIReadSurfaceData с аргументами Texture, Rect, OutData, InFlags. Сам вызов записан как отдельная инструкция.

AST · строки 611–614

```
613 Вызывает RHI->RHIReadSurfaceData(Texture, Rect, OutData, InFlags)
```

<a id="sym-1517992"></a>

## FValidationRHI::RHIMapStagingSurface

Source/Runtime/RHI/Public/RHIValidation.h, строка 618 · function

```
void FValidationRHI::RHIMapStagingSurface(FRHITexture * Texture,FRHIGPUFence * Fence,void * & OutData,int32 & OutWidth,int32 & OutHeight,uint32 GPUIndex=0)
```

Передаёт управление RHI->RHIMapStagingSurface с аргументами Texture, Fence, OutData, OutWidth, OutHeight, GPUIndex. Сам вызов записан как отдельная инструкция.

AST · строки 618–621

```
620 Вызывает RHI->RHIMapStagingSurface(Texture, Fence, OutData, OutWidth, OutHeight, GPUIndex)
```

<a id="sym-1517993"></a>

## FValidationRHI::RHIUnmapStagingSurface

Source/Runtime/RHI/Public/RHIValidation.h, строка 625 · function

```
void FValidationRHI::RHIUnmapStagingSurface(FRHITexture * Texture,uint32 GPUIndex=0)
```

Передаёт управление RHI->RHIUnmapStagingSurface с аргументами Texture, GPUIndex. Сам вызов записан как отдельная инструкция.

AST · строки 625–628

```
627 Вызывает RHI->RHIUnmapStagingSurface(Texture, GPUIndex)
```

<a id="sym-1517994"></a>

## FValidationRHI::RHIReadSurfaceFloatData

Source/Runtime/RHI/Public/RHIValidation.h, строка 631 · function

```
void FValidationRHI::RHIReadSurfaceFloatData(FRHITexture * Texture,FIntRect Rect,TArray<FFloat16Color> & OutData,ECubeFace CubeFace,int32 ArrayIndex,int32 MipIndex)
```

Передаёт управление RHI->RHIReadSurfaceFloatData с аргументами Texture, Rect, OutData, CubeFace, ArrayIndex, MipIndex. Сам вызов записан как отдельная инструкция.

AST · строки 631–634

```
633 Вызывает RHI->RHIReadSurfaceFloatData(Texture, Rect, OutData, CubeFace, ArrayIndex, MipIndex)
```

<a id="sym-1517995"></a>

## FValidationRHI::RHIRead3DSurfaceFloatData

Source/Runtime/RHI/Public/RHIValidation.h, строка 637 · function

```
void FValidationRHI::RHIRead3DSurfaceFloatData(FRHITexture * Texture,FIntRect Rect,FIntPoint ZMinMax,TArray<FFloat16Color> & OutData)
```

Передаёт управление RHI->RHIRead3DSurfaceFloatData с аргументами Texture, Rect, ZMinMax, OutData. Сам вызов записан как отдельная инструкция.

AST · строки 637–640

```
639 Вызывает RHI->RHIRead3DSurfaceFloatData(Texture, Rect, ZMinMax, OutData)
```

<a id="sym-1517996"></a>

## FValidationRHI::RHIRead3DSurfaceFloatData

Source/Runtime/RHI/Public/RHIValidation.h, строка 642 · function

```
void FValidationRHI::RHIRead3DSurfaceFloatData(FRHITexture * Texture,FIntRect Rect,FIntPoint ZMinMax,TArray<FFloat16Color> & OutData,FReadSurfaceDataFlags InFlags)
```

Передаёт управление RHI->RHIRead3DSurfaceFloatData с аргументами Texture, Rect, ZMinMax, OutData, InFlags. Сам вызов записан как отдельная инструкция.

AST · строки 642–645

```
644 Вызывает RHI->RHIRead3DSurfaceFloatData(Texture, Rect, ZMinMax, OutData, InFlags)
```

<a id="sym-1517997"></a>

## FValidationRHI::RHICreateRenderQuery

Source/Runtime/RHI/Public/RHIValidation.h, строка 648 · function

```
FRenderQueryRHIRef FValidationRHI::RHICreateRenderQuery(ERenderQueryType QueryType)
```

Возвращает результат RHI->RHICreateRenderQuery с аргументами QueryType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 648–651

```
650 Возвращает RHI->RHICreateRenderQuery(QueryType)
```

<a id="sym-1517998"></a>

## FValidationRHI::RHIGetRenderQueryResult

Source/Runtime/RHI/Public/RHIValidation.h, строка 654 · function

```
bool FValidationRHI::RHIGetRenderQueryResult(FRHIRenderQuery * RenderQuery,uint64 & OutResult,bool bWait,uint32 GPUIndex=INDEX_NONE)
```

Возвращает результат RHI->RHIGetRenderQueryResult с аргументами RenderQuery, OutResult, bWait, GPUIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 654–657

```
656 Возвращает RHI->RHIGetRenderQueryResult(RenderQuery, OutResult, bWait, GPUIndex)
```

<a id="sym-1517999"></a>

## FValidationRHI::RHIBeginRenderQueryBatch_TopOfPipe

Source/Runtime/RHI/Public/RHIValidation.h, строка 659 · function

```
void FValidationRHI::RHIBeginRenderQueryBatch_TopOfPipe(FRHICommandListBase & RHICmdList,ERenderQueryType QueryType)
```

Передаёт управление RHI->RHIBeginRenderQueryBatch_TopOfPipe с аргументами RHICmdList, QueryType. Сам вызов записан как отдельная инструкция.

AST · строки 659–662

```
661 Вызывает RHI->RHIBeginRenderQueryBatch_TopOfPipe(RHICmdList, QueryType)
```

<a id="sym-1518000"></a>

## FValidationRHI::RHIEndRenderQueryBatch_TopOfPipe

Source/Runtime/RHI/Public/RHIValidation.h, строка 664 · function

```
void FValidationRHI::RHIEndRenderQueryBatch_TopOfPipe(FRHICommandListBase & RHICmdList,ERenderQueryType QueryType)
```

Передаёт управление RHI->RHIEndRenderQueryBatch_TopOfPipe с аргументами RHICmdList, QueryType. Сам вызов записан как отдельная инструкция.

AST · строки 664–667

```
666 Вызывает RHI->RHIEndRenderQueryBatch_TopOfPipe(RHICmdList, QueryType)
```

