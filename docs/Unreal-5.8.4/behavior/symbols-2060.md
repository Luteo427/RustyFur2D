# Записи 2059001–2060000

[По модулям](README.md) · [Предыдущий том](symbols-2059.md) · [Следующий том](symbols-2061.md)

<a id="sym-2059001"></a>

## CD3D10_TEXTURE2D_DESC::CD3D10_TEXTURE2D_DESC

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 2112 · function

```
CD3D10_TEXTURE2D_DESC::CD3D10_TEXTURE2D_DESC(DXGI_FORMAT format,UINT width,UINT height,UINT arraySize=1,UINT mipLevels=0,UINT bindFlags=D3D10_BIND_SHADER_RESOURCE,D3D10_USAGE usage=D3D10_USAGE_DEFAULT,UINT cpuaccessFlags=0,UINT sampleCount=1,UINT sampleQuality=0,UINT miscFlags=0)
```

AST · строки 2112–2136

```
2125 Записывает в Width значение width
2126 Записывает в Height значение height
2127 Записывает в MipLevels значение mipLevels
2128 Записывает в ArraySize значение arraySize
2129 Записывает в Format значение format
2130 Записывает в SampleDesc.Count значение sampleCount
2131 Записывает в SampleDesc.Quality значение sampleQuality
2132 Записывает в Usage значение usage
2133 Записывает в BindFlags значение bindFlags
2134 Записывает в CPUAccessFlags значение cpuaccessFlags
2135 Записывает в MiscFlags значение miscFlags
```

<a id="sym-2059002"></a>

## CD3D10_TEXTURE2D_DESC::~CD3D10_TEXTURE2D_DESC

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 2137 · function

```
CD3D10_TEXTURE2D_DESC::~CD3D10_TEXTURE2D_DESC()
```

AST · строки 2137–2137

```
2137 Пустое тело функции.
```

<a id="sym-2059003"></a>

## Unmap

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 2176 · prototype

```
void STDMETHODCALLTYPE Unmap(_In_ UINT Subresource)
```

Явное объявление · строки 2176–2176

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059004"></a>

## GetDesc

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 2180 · prototype

```
void STDMETHODCALLTYPE GetDesc(_Out_ D3D10_TEXTURE2D_DESC * pDesc)
```

Явное объявление · строки 2180–2180

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059005"></a>

## ID3D10Texture2DVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 2193 · prototype

```
BEGIN_INTERFACE ID3D10Texture2DVtbl::HRESULT(STDMETHODCALLTYPE * QueryInterface)
```

Явное объявление · строки 2193–2193

```
2193 Объявляет указатель на функцию в поле QueryInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059006"></a>

## ID3D10Texture2DVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 2199 · prototype

```
ID3D10Texture2DVtbl::ULONG(STDMETHODCALLTYPE * AddRef)
```

Явное объявление · строки 2199–2199

```
2199 Объявляет указатель на функцию в поле AddRef. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059007"></a>

## ID3D10Texture2DVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 2202 · prototype

```
ID3D10Texture2DVtbl::ULONG(STDMETHODCALLTYPE * Release)
```

Явное объявление · строки 2202–2202

```
2202 Объявляет указатель на функцию в поле Release. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059008"></a>

## ID3D10Texture2DVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 2210 · prototype

```
ID3D10Texture2DVtbl::HRESULT(STDMETHODCALLTYPE * GetPrivateData)
```

Явное объявление · строки 2210–2210

```
2210 Объявляет указатель на функцию в поле GetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059009"></a>

## ID3D10Texture2DVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 2219 · prototype

```
ID3D10Texture2DVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateData)
```

Явное объявление · строки 2219–2219

```
2219 Объявляет указатель на функцию в поле SetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059010"></a>

## ID3D10Texture2DVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 2228 · prototype

```
ID3D10Texture2DVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateDataInterface)
```

Явное объявление · строки 2228–2228

```
2228 Объявляет указатель на функцию в поле SetPrivateDataInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059011"></a>

## ID3D10Texture2DVtbl::UINT

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 2245 · prototype

```
ID3D10Texture2DVtbl::UINT(STDMETHODCALLTYPE * GetEvictionPriority)
```

Явное объявление · строки 2245–2245

```
2245 Объявляет указатель на функцию в поле GetEvictionPriority. Тип результата — UINT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059012"></a>

## ID3D10Texture2DVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 2248 · prototype

```
ID3D10Texture2DVtbl::HRESULT(STDMETHODCALLTYPE * Map)
```

Явное объявление · строки 2248–2248

```
2248 Объявляет указатель на функцию в поле Map. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059013"></a>

## CD3D10_TEXTURE3D_DESC::CD3D10_TEXTURE3D_DESC

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 2354 · prototype

```
CD3D10_TEXTURE3D_DESC::CD3D10_TEXTURE3D_DESC()
```

Явное объявление · строки 2354–2354

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2059014"></a>

## CD3D10_TEXTURE3D_DESC::CD3D10_TEXTURE3D_DESC

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 2355 · function

```
CD3D10_TEXTURE3D_DESC::CD3D10_TEXTURE3D_DESC(const D3D10_TEXTURE3D_DESC & o)
```

AST · строки 2355–2357

```
2355 Инициализирует — : D3D10_TEXTURE3D_DESC( o )
2357 Пустое тело функции.
```

<a id="sym-2059015"></a>

## CD3D10_TEXTURE3D_DESC::CD3D10_TEXTURE3D_DESC

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 2358 · function

```
CD3D10_TEXTURE3D_DESC::CD3D10_TEXTURE3D_DESC(DXGI_FORMAT format,UINT width,UINT height,UINT depth,UINT mipLevels=0,UINT bindFlags=D3D10_BIND_SHADER_RESOURCE,D3D10_USAGE usage=D3D10_USAGE_DEFAULT,UINT cpuaccessFlags=0,UINT miscFlags=0)
```

AST · строки 2358–2378

```
2369 Записывает в Width значение width
2370 Записывает в Height значение height
2371 Записывает в Depth значение depth
2372 Записывает в MipLevels значение mipLevels
2373 Записывает в Format значение format
2374 Записывает в Usage значение usage
2375 Записывает в BindFlags значение bindFlags
2376 Записывает в CPUAccessFlags значение cpuaccessFlags
2377 Записывает в MiscFlags значение miscFlags
```

<a id="sym-2059016"></a>

## CD3D10_TEXTURE3D_DESC::~CD3D10_TEXTURE3D_DESC

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 2379 · function

```
CD3D10_TEXTURE3D_DESC::~CD3D10_TEXTURE3D_DESC()
```

AST · строки 2379–2379

```
2379 Пустое тело функции.
```

<a id="sym-2059017"></a>

## Unmap

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 2419 · prototype

```
void STDMETHODCALLTYPE Unmap(_In_ UINT Subresource)
```

Явное объявление · строки 2419–2419

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059018"></a>

## GetDesc

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 2423 · prototype

```
void STDMETHODCALLTYPE GetDesc(_Out_ D3D10_TEXTURE3D_DESC * pDesc)
```

Явное объявление · строки 2423–2423

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059019"></a>

## ID3D10Texture3DVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 2436 · prototype

```
BEGIN_INTERFACE ID3D10Texture3DVtbl::HRESULT(STDMETHODCALLTYPE * QueryInterface)
```

Явное объявление · строки 2436–2436

```
2436 Объявляет указатель на функцию в поле QueryInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059020"></a>

## ID3D10Texture3DVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 2442 · prototype

```
ID3D10Texture3DVtbl::ULONG(STDMETHODCALLTYPE * AddRef)
```

Явное объявление · строки 2442–2442

```
2442 Объявляет указатель на функцию в поле AddRef. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059021"></a>

## ID3D10Texture3DVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 2445 · prototype

```
ID3D10Texture3DVtbl::ULONG(STDMETHODCALLTYPE * Release)
```

Явное объявление · строки 2445–2445

```
2445 Объявляет указатель на функцию в поле Release. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059022"></a>

## ID3D10Texture3DVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 2453 · prototype

```
ID3D10Texture3DVtbl::HRESULT(STDMETHODCALLTYPE * GetPrivateData)
```

Явное объявление · строки 2453–2453

```
2453 Объявляет указатель на функцию в поле GetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059023"></a>

## ID3D10Texture3DVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 2462 · prototype

```
ID3D10Texture3DVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateData)
```

Явное объявление · строки 2462–2462

```
2462 Объявляет указатель на функцию в поле SetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059024"></a>

## ID3D10Texture3DVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 2471 · prototype

```
ID3D10Texture3DVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateDataInterface)
```

Явное объявление · строки 2471–2471

```
2471 Объявляет указатель на функцию в поле SetPrivateDataInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059025"></a>

## ID3D10Texture3DVtbl::UINT

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 2488 · prototype

```
ID3D10Texture3DVtbl::UINT(STDMETHODCALLTYPE * GetEvictionPriority)
```

Явное объявление · строки 2488–2488

```
2488 Объявляет указатель на функцию в поле GetEvictionPriority. Тип результата — UINT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059026"></a>

## ID3D10Texture3DVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 2491 · prototype

```
ID3D10Texture3DVtbl::HRESULT(STDMETHODCALLTYPE * Map)
```

Явное объявление · строки 2491–2491

```
2491 Объявляет указатель на функцию в поле Map. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059027"></a>

## ID3D10ViewVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 2625 · prototype

```
BEGIN_INTERFACE ID3D10ViewVtbl::HRESULT(STDMETHODCALLTYPE * QueryInterface)
```

Явное объявление · строки 2625–2625

```
2625 Объявляет указатель на функцию в поле QueryInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059028"></a>

## ID3D10ViewVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 2631 · prototype

```
ID3D10ViewVtbl::ULONG(STDMETHODCALLTYPE * AddRef)
```

Явное объявление · строки 2631–2631

```
2631 Объявляет указатель на функцию в поле AddRef. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059029"></a>

## ID3D10ViewVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 2634 · prototype

```
ID3D10ViewVtbl::ULONG(STDMETHODCALLTYPE * Release)
```

Явное объявление · строки 2634–2634

```
2634 Объявляет указатель на функцию в поле Release. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059030"></a>

## ID3D10ViewVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 2642 · prototype

```
ID3D10ViewVtbl::HRESULT(STDMETHODCALLTYPE * GetPrivateData)
```

Явное объявление · строки 2642–2642

```
2642 Объявляет указатель на функцию в поле GetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059031"></a>

## ID3D10ViewVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 2651 · prototype

```
ID3D10ViewVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateData)
```

Явное объявление · строки 2651–2651

```
2651 Объявляет указатель на функцию в поле SetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059032"></a>

## ID3D10ViewVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 2660 · prototype

```
ID3D10ViewVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateDataInterface)
```

Явное объявление · строки 2660–2660

```
2660 Объявляет указатель на функцию в поле SetPrivateDataInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059033"></a>

## ID3D10ShaderResourceViewVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 2841 · prototype

```
BEGIN_INTERFACE ID3D10ShaderResourceViewVtbl::HRESULT(STDMETHODCALLTYPE * QueryInterface)
```

Явное объявление · строки 2841–2841

```
2841 Объявляет указатель на функцию в поле QueryInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059034"></a>

## ID3D10ShaderResourceViewVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 2847 · prototype

```
ID3D10ShaderResourceViewVtbl::ULONG(STDMETHODCALLTYPE * AddRef)
```

Явное объявление · строки 2847–2847

```
2847 Объявляет указатель на функцию в поле AddRef. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059035"></a>

## ID3D10ShaderResourceViewVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 2850 · prototype

```
ID3D10ShaderResourceViewVtbl::ULONG(STDMETHODCALLTYPE * Release)
```

Явное объявление · строки 2850–2850

```
2850 Объявляет указатель на функцию в поле Release. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059036"></a>

## ID3D10ShaderResourceViewVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 2858 · prototype

```
ID3D10ShaderResourceViewVtbl::HRESULT(STDMETHODCALLTYPE * GetPrivateData)
```

Явное объявление · строки 2858–2858

```
2858 Объявляет указатель на функцию в поле GetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059037"></a>

## ID3D10ShaderResourceViewVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 2867 · prototype

```
ID3D10ShaderResourceViewVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateData)
```

Явное объявление · строки 2867–2867

```
2867 Объявляет указатель на функцию в поле SetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059038"></a>

## ID3D10ShaderResourceViewVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 2876 · prototype

```
ID3D10ShaderResourceViewVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateDataInterface)
```

Явное объявление · строки 2876–2876

```
2876 Объявляет указатель на функцию в поле SetPrivateDataInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059039"></a>

## ID3D10RenderTargetViewVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 3056 · prototype

```
BEGIN_INTERFACE ID3D10RenderTargetViewVtbl::HRESULT(STDMETHODCALLTYPE * QueryInterface)
```

Явное объявление · строки 3056–3056

```
3056 Объявляет указатель на функцию в поле QueryInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059040"></a>

## ID3D10RenderTargetViewVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 3062 · prototype

```
ID3D10RenderTargetViewVtbl::ULONG(STDMETHODCALLTYPE * AddRef)
```

Явное объявление · строки 3062–3062

```
3062 Объявляет указатель на функцию в поле AddRef. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059041"></a>

## ID3D10RenderTargetViewVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 3065 · prototype

```
ID3D10RenderTargetViewVtbl::ULONG(STDMETHODCALLTYPE * Release)
```

Явное объявление · строки 3065–3065

```
3065 Объявляет указатель на функцию в поле Release. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059042"></a>

## ID3D10RenderTargetViewVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 3073 · prototype

```
ID3D10RenderTargetViewVtbl::HRESULT(STDMETHODCALLTYPE * GetPrivateData)
```

Явное объявление · строки 3073–3073

```
3073 Объявляет указатель на функцию в поле GetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059043"></a>

## ID3D10RenderTargetViewVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 3082 · prototype

```
ID3D10RenderTargetViewVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateData)
```

Явное объявление · строки 3082–3082

```
3082 Объявляет указатель на функцию в поле SetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059044"></a>

## ID3D10RenderTargetViewVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 3091 · prototype

```
ID3D10RenderTargetViewVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateDataInterface)
```

Явное объявление · строки 3091–3091

```
3091 Объявляет указатель на функцию в поле SetPrivateDataInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059045"></a>

## ID3D10DepthStencilViewVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 3248 · prototype

```
BEGIN_INTERFACE ID3D10DepthStencilViewVtbl::HRESULT(STDMETHODCALLTYPE * QueryInterface)
```

Явное объявление · строки 3248–3248

```
3248 Объявляет указатель на функцию в поле QueryInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059046"></a>

## ID3D10DepthStencilViewVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 3254 · prototype

```
ID3D10DepthStencilViewVtbl::ULONG(STDMETHODCALLTYPE * AddRef)
```

Явное объявление · строки 3254–3254

```
3254 Объявляет указатель на функцию в поле AddRef. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059047"></a>

## ID3D10DepthStencilViewVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 3257 · prototype

```
ID3D10DepthStencilViewVtbl::ULONG(STDMETHODCALLTYPE * Release)
```

Явное объявление · строки 3257–3257

```
3257 Объявляет указатель на функцию в поле Release. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059048"></a>

## ID3D10DepthStencilViewVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 3265 · prototype

```
ID3D10DepthStencilViewVtbl::HRESULT(STDMETHODCALLTYPE * GetPrivateData)
```

Явное объявление · строки 3265–3265

```
3265 Объявляет указатель на функцию в поле GetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059049"></a>

## ID3D10DepthStencilViewVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 3274 · prototype

```
ID3D10DepthStencilViewVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateData)
```

Явное объявление · строки 3274–3274

```
3274 Объявляет указатель на функцию в поле SetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059050"></a>

## ID3D10DepthStencilViewVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 3283 · prototype

```
ID3D10DepthStencilViewVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateDataInterface)
```

Явное объявление · строки 3283–3283

```
3283 Объявляет указатель на функцию в поле SetPrivateDataInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059051"></a>

## ID3D10VertexShaderVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 3378 · prototype

```
BEGIN_INTERFACE ID3D10VertexShaderVtbl::HRESULT(STDMETHODCALLTYPE * QueryInterface)
```

Явное объявление · строки 3378–3378

```
3378 Объявляет указатель на функцию в поле QueryInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059052"></a>

## ID3D10VertexShaderVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 3384 · prototype

```
ID3D10VertexShaderVtbl::ULONG(STDMETHODCALLTYPE * AddRef)
```

Явное объявление · строки 3384–3384

```
3384 Объявляет указатель на функцию в поле AddRef. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059053"></a>

## ID3D10VertexShaderVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 3387 · prototype

```
ID3D10VertexShaderVtbl::ULONG(STDMETHODCALLTYPE * Release)
```

Явное объявление · строки 3387–3387

```
3387 Объявляет указатель на функцию в поле Release. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059054"></a>

## ID3D10VertexShaderVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 3395 · prototype

```
ID3D10VertexShaderVtbl::HRESULT(STDMETHODCALLTYPE * GetPrivateData)
```

Явное объявление · строки 3395–3395

```
3395 Объявляет указатель на функцию в поле GetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059055"></a>

## ID3D10VertexShaderVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 3404 · prototype

```
ID3D10VertexShaderVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateData)
```

Явное объявление · строки 3404–3404

```
3404 Объявляет указатель на функцию в поле SetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059056"></a>

## ID3D10VertexShaderVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 3413 · prototype

```
ID3D10VertexShaderVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateDataInterface)
```

Явное объявление · строки 3413–3413

```
3413 Объявляет указатель на функцию в поле SetPrivateDataInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059057"></a>

## ID3D10GeometryShaderVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 3491 · prototype

```
BEGIN_INTERFACE ID3D10GeometryShaderVtbl::HRESULT(STDMETHODCALLTYPE * QueryInterface)
```

Явное объявление · строки 3491–3491

```
3491 Объявляет указатель на функцию в поле QueryInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059058"></a>

## ID3D10GeometryShaderVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 3497 · prototype

```
ID3D10GeometryShaderVtbl::ULONG(STDMETHODCALLTYPE * AddRef)
```

Явное объявление · строки 3497–3497

```
3497 Объявляет указатель на функцию в поле AddRef. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059059"></a>

## ID3D10GeometryShaderVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 3500 · prototype

```
ID3D10GeometryShaderVtbl::ULONG(STDMETHODCALLTYPE * Release)
```

Явное объявление · строки 3500–3500

```
3500 Объявляет указатель на функцию в поле Release. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059060"></a>

## ID3D10GeometryShaderVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 3508 · prototype

```
ID3D10GeometryShaderVtbl::HRESULT(STDMETHODCALLTYPE * GetPrivateData)
```

Явное объявление · строки 3508–3508

```
3508 Объявляет указатель на функцию в поле GetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059061"></a>

## ID3D10GeometryShaderVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 3517 · prototype

```
ID3D10GeometryShaderVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateData)
```

Явное объявление · строки 3517–3517

```
3517 Объявляет указатель на функцию в поле SetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059062"></a>

## ID3D10GeometryShaderVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 3526 · prototype

```
ID3D10GeometryShaderVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateDataInterface)
```

Явное объявление · строки 3526–3526

```
3526 Объявляет указатель на функцию в поле SetPrivateDataInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059063"></a>

## ID3D10PixelShaderVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 3604 · prototype

```
BEGIN_INTERFACE ID3D10PixelShaderVtbl::HRESULT(STDMETHODCALLTYPE * QueryInterface)
```

Явное объявление · строки 3604–3604

```
3604 Объявляет указатель на функцию в поле QueryInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059064"></a>

## ID3D10PixelShaderVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 3610 · prototype

```
ID3D10PixelShaderVtbl::ULONG(STDMETHODCALLTYPE * AddRef)
```

Явное объявление · строки 3610–3610

```
3610 Объявляет указатель на функцию в поле AddRef. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059065"></a>

## ID3D10PixelShaderVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 3613 · prototype

```
ID3D10PixelShaderVtbl::ULONG(STDMETHODCALLTYPE * Release)
```

Явное объявление · строки 3613–3613

```
3613 Объявляет указатель на функцию в поле Release. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059066"></a>

## ID3D10PixelShaderVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 3621 · prototype

```
ID3D10PixelShaderVtbl::HRESULT(STDMETHODCALLTYPE * GetPrivateData)
```

Явное объявление · строки 3621–3621

```
3621 Объявляет указатель на функцию в поле GetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059067"></a>

## ID3D10PixelShaderVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 3630 · prototype

```
ID3D10PixelShaderVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateData)
```

Явное объявление · строки 3630–3630

```
3630 Объявляет указатель на функцию в поле SetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059068"></a>

## ID3D10PixelShaderVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 3639 · prototype

```
ID3D10PixelShaderVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateDataInterface)
```

Явное объявление · строки 3639–3639

```
3639 Объявляет указатель на функцию в поле SetPrivateDataInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059069"></a>

## ID3D10InputLayoutVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 3717 · prototype

```
BEGIN_INTERFACE ID3D10InputLayoutVtbl::HRESULT(STDMETHODCALLTYPE * QueryInterface)
```

Явное объявление · строки 3717–3717

```
3717 Объявляет указатель на функцию в поле QueryInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059070"></a>

## ID3D10InputLayoutVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 3723 · prototype

```
ID3D10InputLayoutVtbl::ULONG(STDMETHODCALLTYPE * AddRef)
```

Явное объявление · строки 3723–3723

```
3723 Объявляет указатель на функцию в поле AddRef. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059071"></a>

## ID3D10InputLayoutVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 3726 · prototype

```
ID3D10InputLayoutVtbl::ULONG(STDMETHODCALLTYPE * Release)
```

Явное объявление · строки 3726–3726

```
3726 Объявляет указатель на функцию в поле Release. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059072"></a>

## ID3D10InputLayoutVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 3734 · prototype

```
ID3D10InputLayoutVtbl::HRESULT(STDMETHODCALLTYPE * GetPrivateData)
```

Явное объявление · строки 3734–3734

```
3734 Объявляет указатель на функцию в поле GetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059073"></a>

## ID3D10InputLayoutVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 3743 · prototype

```
ID3D10InputLayoutVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateData)
```

Явное объявление · строки 3743–3743

```
3743 Объявляет указатель на функцию в поле SetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059074"></a>

## ID3D10InputLayoutVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 3752 · prototype

```
ID3D10InputLayoutVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateDataInterface)
```

Явное объявление · строки 3752–3752

```
3752 Объявляет указатель на функцию в поле SetPrivateDataInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059075"></a>

## ID3D10SamplerStateVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 3942 · prototype

```
BEGIN_INTERFACE ID3D10SamplerStateVtbl::HRESULT(STDMETHODCALLTYPE * QueryInterface)
```

Явное объявление · строки 3942–3942

```
3942 Объявляет указатель на функцию в поле QueryInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059076"></a>

## ID3D10SamplerStateVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 3948 · prototype

```
ID3D10SamplerStateVtbl::ULONG(STDMETHODCALLTYPE * AddRef)
```

Явное объявление · строки 3948–3948

```
3948 Объявляет указатель на функцию в поле AddRef. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059077"></a>

## ID3D10SamplerStateVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 3951 · prototype

```
ID3D10SamplerStateVtbl::ULONG(STDMETHODCALLTYPE * Release)
```

Явное объявление · строки 3951–3951

```
3951 Объявляет указатель на функцию в поле Release. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059078"></a>

## ID3D10SamplerStateVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 3959 · prototype

```
ID3D10SamplerStateVtbl::HRESULT(STDMETHODCALLTYPE * GetPrivateData)
```

Явное объявление · строки 3959–3959

```
3959 Объявляет указатель на функцию в поле GetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059079"></a>

## ID3D10SamplerStateVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 3968 · prototype

```
ID3D10SamplerStateVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateData)
```

Явное объявление · строки 3968–3968

```
3968 Объявляет указатель на функцию в поле SetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059080"></a>

## ID3D10SamplerStateVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 3977 · prototype

```
ID3D10SamplerStateVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateDataInterface)
```

Явное объявление · строки 3977–3977

```
3977 Объявляет указатель на функцию в поле SetPrivateDataInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059081"></a>

## End

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 4094 · prototype

```
void STDMETHODCALLTYPE End(void)
```

Явное объявление · строки 4094–4094

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059082"></a>

## GetData

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 4096 · prototype

```
HRESULT STDMETHODCALLTYPE GetData(_Out_writes_bytes_opt_ (DataSize)void * pData,_In_ UINT DataSize,_In_ UINT GetDataFlags)
```

Явное объявление · строки 4096–4096

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059083"></a>

## GetDataSize

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 4104 · prototype

```
UINT STDMETHODCALLTYPE GetDataSize(void)
```

Явное объявление · строки 4104–4104

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059084"></a>

## ID3D10AsynchronousVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 4115 · prototype

```
BEGIN_INTERFACE ID3D10AsynchronousVtbl::HRESULT(STDMETHODCALLTYPE * QueryInterface)
```

Явное объявление · строки 4115–4115

```
4115 Объявляет указатель на функцию в поле QueryInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059085"></a>

## ID3D10AsynchronousVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 4121 · prototype

```
ID3D10AsynchronousVtbl::ULONG(STDMETHODCALLTYPE * AddRef)
```

Явное объявление · строки 4121–4121

```
4121 Объявляет указатель на функцию в поле AddRef. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059086"></a>

## ID3D10AsynchronousVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 4124 · prototype

```
ID3D10AsynchronousVtbl::ULONG(STDMETHODCALLTYPE * Release)
```

Явное объявление · строки 4124–4124

```
4124 Объявляет указатель на функцию в поле Release. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059087"></a>

## ID3D10AsynchronousVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 4132 · prototype

```
ID3D10AsynchronousVtbl::HRESULT(STDMETHODCALLTYPE * GetPrivateData)
```

Явное объявление · строки 4132–4132

```
4132 Объявляет указатель на функцию в поле GetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059088"></a>

## ID3D10AsynchronousVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 4141 · prototype

```
ID3D10AsynchronousVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateData)
```

Явное объявление · строки 4141–4141

```
4141 Объявляет указатель на функцию в поле SetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059089"></a>

## ID3D10AsynchronousVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 4150 · prototype

```
ID3D10AsynchronousVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateDataInterface)
```

Явное объявление · строки 4150–4150

```
4150 Объявляет указатель на функцию в поле SetPrivateDataInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059090"></a>

## ID3D10AsynchronousVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 4163 · prototype

```
ID3D10AsynchronousVtbl::HRESULT(STDMETHODCALLTYPE * GetData)
```

Явное объявление · строки 4163–4163

```
4163 Объявляет указатель на функцию в поле GetData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059091"></a>

## ID3D10AsynchronousVtbl::UINT

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 4172 · prototype

```
ID3D10AsynchronousVtbl::UINT(STDMETHODCALLTYPE * GetDataSize)
```

Явное объявление · строки 4172–4172

```
4172 Объявляет указатель на функцию в поле GetDataSize. Тип результата — UINT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059092"></a>

## ID3D10QueryVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 4301 · prototype

```
BEGIN_INTERFACE ID3D10QueryVtbl::HRESULT(STDMETHODCALLTYPE * QueryInterface)
```

Явное объявление · строки 4301–4301

```
4301 Объявляет указатель на функцию в поле QueryInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059093"></a>

## ID3D10QueryVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 4307 · prototype

```
ID3D10QueryVtbl::ULONG(STDMETHODCALLTYPE * AddRef)
```

Явное объявление · строки 4307–4307

```
4307 Объявляет указатель на функцию в поле AddRef. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059094"></a>

## ID3D10QueryVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 4310 · prototype

```
ID3D10QueryVtbl::ULONG(STDMETHODCALLTYPE * Release)
```

Явное объявление · строки 4310–4310

```
4310 Объявляет указатель на функцию в поле Release. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059095"></a>

## ID3D10QueryVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 4318 · prototype

```
ID3D10QueryVtbl::HRESULT(STDMETHODCALLTYPE * GetPrivateData)
```

Явное объявление · строки 4318–4318

```
4318 Объявляет указатель на функцию в поле GetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059096"></a>

## ID3D10QueryVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 4327 · prototype

```
ID3D10QueryVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateData)
```

Явное объявление · строки 4327–4327

```
4327 Объявляет указатель на функцию в поле SetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059097"></a>

## ID3D10QueryVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 4336 · prototype

```
ID3D10QueryVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateDataInterface)
```

Явное объявление · строки 4336–4336

```
4336 Объявляет указатель на функцию в поле SetPrivateDataInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059098"></a>

## ID3D10QueryVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 4349 · prototype

```
ID3D10QueryVtbl::HRESULT(STDMETHODCALLTYPE * GetData)
```

Явное объявление · строки 4349–4349

```
4349 Объявляет указатель на функцию в поле GetData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059099"></a>

## ID3D10QueryVtbl::UINT

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 4358 · prototype

```
ID3D10QueryVtbl::UINT(STDMETHODCALLTYPE * GetDataSize)
```

Явное объявление · строки 4358–4358

```
4358 Объявляет указатель на функцию в поле GetDataSize. Тип результата — UINT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059100"></a>

## ID3D10PredicateVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 4453 · prototype

```
BEGIN_INTERFACE ID3D10PredicateVtbl::HRESULT(STDMETHODCALLTYPE * QueryInterface)
```

Явное объявление · строки 4453–4453

```
4453 Объявляет указатель на функцию в поле QueryInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059101"></a>

## ID3D10PredicateVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 4459 · prototype

```
ID3D10PredicateVtbl::ULONG(STDMETHODCALLTYPE * AddRef)
```

Явное объявление · строки 4459–4459

```
4459 Объявляет указатель на функцию в поле AddRef. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059102"></a>

## ID3D10PredicateVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 4462 · prototype

```
ID3D10PredicateVtbl::ULONG(STDMETHODCALLTYPE * Release)
```

Явное объявление · строки 4462–4462

```
4462 Объявляет указатель на функцию в поле Release. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059103"></a>

## ID3D10PredicateVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 4470 · prototype

```
ID3D10PredicateVtbl::HRESULT(STDMETHODCALLTYPE * GetPrivateData)
```

Явное объявление · строки 4470–4470

```
4470 Объявляет указатель на функцию в поле GetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059104"></a>

## ID3D10PredicateVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 4479 · prototype

```
ID3D10PredicateVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateData)
```

Явное объявление · строки 4479–4479

```
4479 Объявляет указатель на функцию в поле SetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059105"></a>

## ID3D10PredicateVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 4488 · prototype

```
ID3D10PredicateVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateDataInterface)
```

Явное объявление · строки 4488–4488

```
4488 Объявляет указатель на функцию в поле SetPrivateDataInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059106"></a>

## ID3D10PredicateVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 4501 · prototype

```
ID3D10PredicateVtbl::HRESULT(STDMETHODCALLTYPE * GetData)
```

Явное объявление · строки 4501–4501

```
4501 Объявляет указатель на функцию в поле GetData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059107"></a>

## ID3D10PredicateVtbl::UINT

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 4510 · prototype

```
ID3D10PredicateVtbl::UINT(STDMETHODCALLTYPE * GetDataSize)
```

Явное объявление · строки 4510–4510

```
4510 Объявляет указатель на функцию в поле GetDataSize. Тип результата — UINT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059108"></a>

## ID3D10CounterVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 4688 · prototype

```
BEGIN_INTERFACE ID3D10CounterVtbl::HRESULT(STDMETHODCALLTYPE * QueryInterface)
```

Явное объявление · строки 4688–4688

```
4688 Объявляет указатель на функцию в поле QueryInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059109"></a>

## ID3D10CounterVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 4694 · prototype

```
ID3D10CounterVtbl::ULONG(STDMETHODCALLTYPE * AddRef)
```

Явное объявление · строки 4694–4694

```
4694 Объявляет указатель на функцию в поле AddRef. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059110"></a>

## ID3D10CounterVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 4697 · prototype

```
ID3D10CounterVtbl::ULONG(STDMETHODCALLTYPE * Release)
```

Явное объявление · строки 4697–4697

```
4697 Объявляет указатель на функцию в поле Release. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059111"></a>

## ID3D10CounterVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 4705 · prototype

```
ID3D10CounterVtbl::HRESULT(STDMETHODCALLTYPE * GetPrivateData)
```

Явное объявление · строки 4705–4705

```
4705 Объявляет указатель на функцию в поле GetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059112"></a>

## ID3D10CounterVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 4714 · prototype

```
ID3D10CounterVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateData)
```

Явное объявление · строки 4714–4714

```
4714 Объявляет указатель на функцию в поле SetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059113"></a>

## ID3D10CounterVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 4723 · prototype

```
ID3D10CounterVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateDataInterface)
```

Явное объявление · строки 4723–4723

```
4723 Объявляет указатель на функцию в поле SetPrivateDataInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059114"></a>

## ID3D10CounterVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 4736 · prototype

```
ID3D10CounterVtbl::HRESULT(STDMETHODCALLTYPE * GetData)
```

Явное объявление · строки 4736–4736

```
4736 Объявляет указатель на функцию в поле GetData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059115"></a>

## ID3D10CounterVtbl::UINT

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 4745 · prototype

```
ID3D10CounterVtbl::UINT(STDMETHODCALLTYPE * GetDataSize)
```

Явное объявление · строки 4745–4745

```
4745 Объявляет указатель на функцию в поле GetDataSize. Тип результата — UINT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059116"></a>

## PSSetShader

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 4847 · prototype

```
void STDMETHODCALLTYPE PSSetShader(_In_opt_ ID3D10PixelShader * pPixelShader)
```

Явное объявление · строки 4847–4847

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059117"></a>

## VSSetShader

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 4859 · prototype

```
void STDMETHODCALLTYPE VSSetShader(_In_opt_ ID3D10VertexShader * pVertexShader)
```

Явное объявление · строки 4859–4859

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059118"></a>

## DrawIndexed

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 4863 · prototype

```
void STDMETHODCALLTYPE DrawIndexed(_In_ UINT IndexCount,_In_ UINT StartIndexLocation,_In_ INT BaseVertexLocation)
```

Явное объявление · строки 4863–4863

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059119"></a>

## Draw

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 4871 · prototype

```
void STDMETHODCALLTYPE Draw(_In_ UINT VertexCount,_In_ UINT StartVertexLocation)
```

Явное объявление · строки 4871–4871

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059120"></a>

## IASetInputLayout

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 4885 · prototype

```
void STDMETHODCALLTYPE IASetInputLayout(_In_opt_ ID3D10InputLayout * pInputLayout)
```

Явное объявление · строки 4885–4885

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059121"></a>

## IASetIndexBuffer

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 4901 · prototype

```
void STDMETHODCALLTYPE IASetIndexBuffer(_In_opt_ ID3D10Buffer * pIndexBuffer,_In_ DXGI_FORMAT Format,_In_ UINT Offset)
```

Явное объявление · строки 4901–4901

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059122"></a>

## DrawIndexedInstanced

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 4909 · prototype

```
void STDMETHODCALLTYPE DrawIndexedInstanced(_In_ UINT IndexCountPerInstance,_In_ UINT InstanceCount,_In_ UINT StartIndexLocation,_In_ INT BaseVertexLocation,_In_ UINT StartInstanceLocation)
```

Явное объявление · строки 4909–4909

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059123"></a>

## DrawInstanced

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 4921 · prototype

```
void STDMETHODCALLTYPE DrawInstanced(_In_ UINT VertexCountPerInstance,_In_ UINT InstanceCount,_In_ UINT StartVertexLocation,_In_ UINT StartInstanceLocation)
```

Явное объявление · строки 4921–4921

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059124"></a>

## GSSetShader

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 4939 · prototype

```
void STDMETHODCALLTYPE GSSetShader(_In_opt_ ID3D10GeometryShader * pShader)
```

Явное объявление · строки 4939–4939

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059125"></a>

## IASetPrimitiveTopology

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 4943 · prototype

```
void STDMETHODCALLTYPE IASetPrimitiveTopology(_In_ D3D10_PRIMITIVE_TOPOLOGY Topology)
```

Явное объявление · строки 4943–4943

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059126"></a>

## SetPredication

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 4963 · prototype

```
void STDMETHODCALLTYPE SetPredication(_In_opt_ ID3D10Predicate * pPredicate,_In_ BOOL PredicateValue)
```

Явное объявление · строки 4963–4963

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059127"></a>

## OMSetBlendState

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 4993 · prototype

```
void STDMETHODCALLTYPE OMSetBlendState(_In_opt_ ID3D10BlendState * pBlendState,_In_ const FLOAT BlendFactor[4],_In_ UINT SampleMask)
```

Явное объявление · строки 4993–4993

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059128"></a>

## OMSetDepthStencilState

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 5001 · prototype

```
void STDMETHODCALLTYPE OMSetDepthStencilState(_In_opt_ ID3D10DepthStencilState * pDepthStencilState,_In_ UINT StencilRef)
```

Явное объявление · строки 5001–5001

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059129"></a>

## DrawAuto

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 5015 · prototype

```
void STDMETHODCALLTYPE DrawAuto(void)
```

Явное объявление · строки 5015–5015

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059130"></a>

## RSSetState

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 5017 · prototype

```
void STDMETHODCALLTYPE RSSetState(_In_opt_ ID3D10RasterizerState * pRasterizerState)
```

Явное объявление · строки 5017–5017

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059131"></a>

## CopySubresourceRegion

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 5033 · prototype

```
void STDMETHODCALLTYPE CopySubresourceRegion(_In_ ID3D10Resource * pDstResource,_In_ UINT DstSubresource,_In_ UINT DstX,_In_ UINT DstY,_In_ UINT DstZ,_In_ ID3D10Resource * pSrcResource,_In_ UINT SrcSubresource,_In_opt_ const D3D10_BOX * pSrcBox)
```

Явное объявление · строки 5033–5033

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059132"></a>

## CopyResource

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 5051 · prototype

```
void STDMETHODCALLTYPE CopyResource(_In_ ID3D10Resource * pDstResource,_In_ ID3D10Resource * pSrcResource)
```

Явное объявление · строки 5051–5051

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059133"></a>

## UpdateSubresource

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 5057 · prototype

```
void STDMETHODCALLTYPE UpdateSubresource(_In_ ID3D10Resource * pDstResource,_In_ UINT DstSubresource,_In_opt_ const D3D10_BOX * pDstBox,_In_ const void * pSrcData,_In_ UINT SrcRowPitch,_In_ UINT SrcDepthPitch)
```

Явное объявление · строки 5057–5057

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059134"></a>

## ClearRenderTargetView

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 5071 · prototype

```
void STDMETHODCALLTYPE ClearRenderTargetView(_In_ ID3D10RenderTargetView * pRenderTargetView,_In_ const FLOAT ColorRGBA[4])
```

Явное объявление · строки 5071–5071

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059135"></a>

## ClearDepthStencilView

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 5077 · prototype

```
void STDMETHODCALLTYPE ClearDepthStencilView(_In_ ID3D10DepthStencilView * pDepthStencilView,_In_ UINT ClearFlags,_In_ FLOAT Depth,_In_ UINT8 Stencil)
```

Явное объявление · строки 5077–5077

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059136"></a>

## GenerateMips

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 5087 · prototype

```
void STDMETHODCALLTYPE GenerateMips(_In_ ID3D10ShaderResourceView * pShaderResourceView)
```

Явное объявление · строки 5087–5087

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059137"></a>

## ResolveSubresource

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 5091 · prototype

```
void STDMETHODCALLTYPE ResolveSubresource(_In_ ID3D10Resource * pDstResource,_In_ UINT DstSubresource,_In_ ID3D10Resource * pSrcResource,_In_ UINT SrcSubresource,_In_ DXGI_FORMAT Format)
```

Явное объявление · строки 5091–5091

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059138"></a>

## PSGetShader

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 5119 · prototype

```
void STDMETHODCALLTYPE PSGetShader(_Out_ ID3D10PixelShader ** ppPixelShader)
```

Явное объявление · строки 5119–5119

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059139"></a>

## VSGetShader

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 5131 · prototype

```
void STDMETHODCALLTYPE VSGetShader(_Out_ ID3D10VertexShader ** ppVertexShader)
```

Явное объявление · строки 5131–5131

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059140"></a>

## IAGetInputLayout

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 5143 · prototype

```
void STDMETHODCALLTYPE IAGetInputLayout(_Out_ ID3D10InputLayout ** ppInputLayout)
```

Явное объявление · строки 5143–5143

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059141"></a>

## IAGetIndexBuffer

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 5159 · prototype

```
void STDMETHODCALLTYPE IAGetIndexBuffer(_Out_opt_ ID3D10Buffer ** pIndexBuffer,_Out_opt_ DXGI_FORMAT * Format,_Out_opt_ UINT * Offset)
```

Явное объявление · строки 5159–5159

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059142"></a>

## GSGetShader

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 5175 · prototype

```
void STDMETHODCALLTYPE GSGetShader(_Out_ ID3D10GeometryShader ** ppGeometryShader)
```

Явное объявление · строки 5175–5175

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059143"></a>

## IAGetPrimitiveTopology

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 5179 · prototype

```
void STDMETHODCALLTYPE IAGetPrimitiveTopology(_Out_ D3D10_PRIMITIVE_TOPOLOGY * pTopology)
```

Явное объявление · строки 5179–5179

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059144"></a>

## GetPredication

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 5199 · prototype

```
void STDMETHODCALLTYPE GetPredication(_Out_opt_ ID3D10Predicate ** ppPredicate,_Out_opt_ BOOL * pPredicateValue)
```

Явное объявление · строки 5199–5199

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059145"></a>

## OMGetBlendState

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 5229 · prototype

```
void STDMETHODCALLTYPE OMGetBlendState(_Out_opt_ ID3D10BlendState ** ppBlendState,_Out_opt_ FLOAT BlendFactor[4],_Out_opt_ UINT * pSampleMask)
```

Явное объявление · строки 5229–5229

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059146"></a>

## OMGetDepthStencilState

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 5237 · prototype

```
void STDMETHODCALLTYPE OMGetDepthStencilState(_Out_opt_ ID3D10DepthStencilState ** ppDepthStencilState,_Out_opt_ UINT * pStencilRef)
```

Явное объявление · строки 5237–5237

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059147"></a>

## RSGetState

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 5251 · prototype

```
void STDMETHODCALLTYPE RSGetState(_Out_ ID3D10RasterizerState ** ppRasterizerState)
```

Явное объявление · строки 5251–5251

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059148"></a>

## RSGetViewports

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 5255 · prototype

```
void STDMETHODCALLTYPE RSGetViewports(_Inout_ UINT * NumViewports,_Out_writes_opt_ (* NumViewports)D3D10_VIEWPORT * pViewports)
```

Явное объявление · строки 5255–5255

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059149"></a>

## RSGetScissorRects

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 5261 · prototype

```
void STDMETHODCALLTYPE RSGetScissorRects(_Inout_ UINT * NumRects,_Out_writes_opt_ (* NumRects)D3D10_RECT * pRects)
```

Явное объявление · строки 5261–5261

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059150"></a>

## GetDeviceRemovedReason

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 5267 · prototype

```
HRESULT STDMETHODCALLTYPE GetDeviceRemovedReason(void)
```

Явное объявление · строки 5267–5267

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059151"></a>

## SetExceptionMode

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 5269 · prototype

```
HRESULT STDMETHODCALLTYPE SetExceptionMode(UINT RaiseFlags)
```

Явное объявление · строки 5269–5269

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059152"></a>

## GetExceptionMode

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 5272 · prototype

```
UINT STDMETHODCALLTYPE GetExceptionMode(void)
```

Явное объявление · строки 5272–5272

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059153"></a>

## GetPrivateData

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 5274 · prototype

```
HRESULT STDMETHODCALLTYPE GetPrivateData(_In_ REFGUID guid,_Inout_ UINT * pDataSize,_Out_writes_bytes_opt_ (* pDataSize)void * pData)
```

Явное объявление · строки 5274–5274

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059154"></a>

## SetPrivateData

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 5282 · prototype

```
HRESULT STDMETHODCALLTYPE SetPrivateData(_In_ REFGUID guid,_In_ UINT DataSize,_In_reads_bytes_opt_ (DataSize)const void * pData)
```

Явное объявление · строки 5282–5282

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059155"></a>

## SetPrivateDataInterface

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 5290 · prototype

```
HRESULT STDMETHODCALLTYPE SetPrivateDataInterface(_In_ REFGUID guid,_In_opt_ const IUnknown * pData)
```

Явное объявление · строки 5290–5290

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059156"></a>

## ClearState

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 5296 · prototype

```
void STDMETHODCALLTYPE ClearState(void)
```

Явное объявление · строки 5296–5296

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059157"></a>

## Flush

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 5298 · prototype

```
void STDMETHODCALLTYPE Flush(void)
```

Явное объявление · строки 5298–5298

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059158"></a>

## CreateBuffer

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 5300 · prototype

```
HRESULT STDMETHODCALLTYPE CreateBuffer(_In_ const D3D10_BUFFER_DESC * pDesc,_In_opt_ const D3D10_SUBRESOURCE_DATA * pInitialData,_Out_opt_ ID3D10Buffer ** ppBuffer)
```

Явное объявление · строки 5300–5300

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059159"></a>

## CreateShaderResourceView

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 5332 · prototype

```
HRESULT STDMETHODCALLTYPE CreateShaderResourceView(_In_ ID3D10Resource * pResource,_In_opt_ const D3D10_SHADER_RESOURCE_VIEW_DESC * pDesc,_Out_opt_ ID3D10ShaderResourceView ** ppSRView)
```

Явное объявление · строки 5332–5332

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059160"></a>

## CreateRenderTargetView

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 5340 · prototype

```
HRESULT STDMETHODCALLTYPE CreateRenderTargetView(_In_ ID3D10Resource * pResource,_In_opt_ const D3D10_RENDER_TARGET_VIEW_DESC * pDesc,_Out_opt_ ID3D10RenderTargetView ** ppRTView)
```

Явное объявление · строки 5340–5340

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059161"></a>

## CreateDepthStencilView

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 5348 · prototype

```
HRESULT STDMETHODCALLTYPE CreateDepthStencilView(_In_ ID3D10Resource * pResource,_In_opt_ const D3D10_DEPTH_STENCIL_VIEW_DESC * pDesc,_Out_opt_ ID3D10DepthStencilView ** ppDepthStencilView)
```

Явное объявление · строки 5348–5348

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059162"></a>

## _In_reads_

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 5358 · prototype

```
HRESULT STDMETHODCALLTYPE CreateInputLayout (const D3D10_INPUT_ELEMENT_DESC * pInputElementDescs,_In_range_ (0,D3D10_1_IA_VERTEX_INPUT_STRUCTURE_ELEMENT_COUNT)UINT NumElements,_In_reads_ (BytecodeLength)const void * pShaderBytecodeWithInputSignature,_In_ SIZE_T BytecodeLength,_Out_opt_ ID3D10InputLayout ** ppInputLayout) _In_reads_(NumElements) const
```

[Одноимённые определения макроса](macros.md#macro-2065)

Комментарий исходника

```
[annotation]
```

<a id="sym-2059163"></a>

## CreateVertexShader

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 5368 · prototype

```
HRESULT STDMETHODCALLTYPE CreateVertexShader(_In_reads_ (BytecodeLength)const void * pShaderBytecode,_In_ SIZE_T BytecodeLength,_Out_opt_ ID3D10VertexShader ** ppVertexShader)
```

Явное объявление · строки 5368–5368

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059164"></a>

## CreateGeometryShader

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 5376 · prototype

```
HRESULT STDMETHODCALLTYPE CreateGeometryShader(_In_reads_ (BytecodeLength)const void * pShaderBytecode,_In_ SIZE_T BytecodeLength,_Out_opt_ ID3D10GeometryShader ** ppGeometryShader)
```

Явное объявление · строки 5376–5376

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059165"></a>

## _In_reads_

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 5386 · prototype

```
HRESULT STDMETHODCALLTYPE CreateGeometryShaderWithStreamOutput (const void * pShaderBytecode,_In_ SIZE_T BytecodeLength,_In_reads_opt_ (NumEntries)const D3D10_SO_DECLARATION_ENTRY * pSODeclaration,_In_range_ (0,D3D10_SO_SINGLE_BUFFER_COMPONENT_LIMIT)UINT NumEntries,_In_ UINT OutputStreamStride,_Out_opt_ ID3D10GeometryShader ** ppGeometryShader) _In_reads_(BytecodeLength) const
```

[Одноимённые определения макроса](macros.md#macro-2065)

Комментарий исходника

```
[annotation]
```

<a id="sym-2059166"></a>

## CreatePixelShader

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 5398 · prototype

```
HRESULT STDMETHODCALLTYPE CreatePixelShader(_In_reads_ (BytecodeLength)const void * pShaderBytecode,_In_ SIZE_T BytecodeLength,_Out_opt_ ID3D10PixelShader ** ppPixelShader)
```

Явное объявление · строки 5398–5398

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059167"></a>

## CreateBlendState

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 5406 · prototype

```
HRESULT STDMETHODCALLTYPE CreateBlendState(_In_ const D3D10_BLEND_DESC * pBlendStateDesc,_Out_opt_ ID3D10BlendState ** ppBlendState)
```

Явное объявление · строки 5406–5406

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059168"></a>

## CreateDepthStencilState

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 5412 · prototype

```
HRESULT STDMETHODCALLTYPE CreateDepthStencilState(_In_ const D3D10_DEPTH_STENCIL_DESC * pDepthStencilDesc,_Out_opt_ ID3D10DepthStencilState ** ppDepthStencilState)
```

Явное объявление · строки 5412–5412

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059169"></a>

## CreateRasterizerState

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 5418 · prototype

```
HRESULT STDMETHODCALLTYPE CreateRasterizerState(_In_ const D3D10_RASTERIZER_DESC * pRasterizerDesc,_Out_opt_ ID3D10RasterizerState ** ppRasterizerState)
```

Явное объявление · строки 5418–5418

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059170"></a>

## CreateSamplerState

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 5424 · prototype

```
HRESULT STDMETHODCALLTYPE CreateSamplerState(_In_ const D3D10_SAMPLER_DESC * pSamplerDesc,_Out_opt_ ID3D10SamplerState ** ppSamplerState)
```

Явное объявление · строки 5424–5424

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059171"></a>

## CreateQuery

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 5430 · prototype

```
HRESULT STDMETHODCALLTYPE CreateQuery(_In_ const D3D10_QUERY_DESC * pQueryDesc,_Out_opt_ ID3D10Query ** ppQuery)
```

Явное объявление · строки 5430–5430

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059172"></a>

## CreatePredicate

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 5436 · prototype

```
HRESULT STDMETHODCALLTYPE CreatePredicate(_In_ const D3D10_QUERY_DESC * pPredicateDesc,_Out_opt_ ID3D10Predicate ** ppPredicate)
```

Явное объявление · строки 5436–5436

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059173"></a>

## CreateCounter

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 5442 · prototype

```
HRESULT STDMETHODCALLTYPE CreateCounter(_In_ const D3D10_COUNTER_DESC * pCounterDesc,_Out_opt_ ID3D10Counter ** ppCounter)
```

Явное объявление · строки 5442–5442

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059174"></a>

## CheckFormatSupport

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 5448 · prototype

```
HRESULT STDMETHODCALLTYPE CheckFormatSupport(_In_ DXGI_FORMAT Format,_Out_ UINT * pFormatSupport)
```

Явное объявление · строки 5448–5448

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059175"></a>

## CheckMultisampleQualityLevels

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 5454 · prototype

```
HRESULT STDMETHODCALLTYPE CheckMultisampleQualityLevels(_In_ DXGI_FORMAT Format,_In_ UINT SampleCount,_Out_ UINT * pNumQualityLevels)
```

Явное объявление · строки 5454–5454

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059176"></a>

## CheckCounterInfo

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 5462 · prototype

```
void STDMETHODCALLTYPE CheckCounterInfo(_Out_ D3D10_COUNTER_INFO * pCounterInfo)
```

Явное объявление · строки 5462–5462

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059177"></a>

## CheckCounter

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 5466 · prototype

```
HRESULT STDMETHODCALLTYPE CheckCounter(_In_ const D3D10_COUNTER_DESC * pDesc,_Out_ D3D10_COUNTER_TYPE * pType,_Out_ UINT * pActiveCounters,_Out_writes_opt_ (* pNameLength)LPSTR szName,_Inout_opt_ UINT * pNameLength,_Out_writes_opt_ (* pUnitsLength)LPSTR szUnits,_Inout_opt_ UINT * pUnitsLength,_Out_writes_opt_ (* pDescriptionLength)LPSTR szDescription,_Inout_opt_ UINT * pDescriptionLength)
```

Явное объявление · строки 5466–5466

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059178"></a>

## GetCreationFlags

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 5486 · prototype

```
UINT STDMETHODCALLTYPE GetCreationFlags(void)
```

Явное объявление · строки 5486–5486

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059179"></a>

## OpenSharedResource

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 5488 · prototype

```
HRESULT STDMETHODCALLTYPE OpenSharedResource(_In_ HANDLE hResource,_In_ REFIID ReturnedInterface,_Out_opt_ void ** ppResource)
```

Явное объявление · строки 5488–5488

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059180"></a>

## SetTextFilterSize

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 5496 · prototype

```
void STDMETHODCALLTYPE SetTextFilterSize(_In_ UINT Width,_In_ UINT Height)
```

Явное объявление · строки 5496–5496

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059181"></a>

## GetTextFilterSize

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 5502 · prototype

```
void STDMETHODCALLTYPE GetTextFilterSize(_Out_opt_ UINT * pWidth,_Out_opt_ UINT * pHeight)
```

Явное объявление · строки 5502–5502

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059182"></a>

## ID3D10DeviceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 5517 · prototype

```
BEGIN_INTERFACE ID3D10DeviceVtbl::HRESULT(STDMETHODCALLTYPE * QueryInterface)
```

Явное объявление · строки 5517–5517

```
5517 Объявляет указатель на функцию в поле QueryInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059183"></a>

## ID3D10DeviceVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 5523 · prototype

```
ID3D10DeviceVtbl::ULONG(STDMETHODCALLTYPE * AddRef)
```

Явное объявление · строки 5523–5523

```
5523 Объявляет указатель на функцию в поле AddRef. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059184"></a>

## ID3D10DeviceVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 5526 · prototype

```
ID3D10DeviceVtbl::ULONG(STDMETHODCALLTYPE * Release)
```

Явное объявление · строки 5526–5526

```
5526 Объявляет указатель на функцию в поле Release. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059185"></a>

## ID3D10DeviceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 6025 · prototype

```
ID3D10DeviceVtbl::HRESULT(STDMETHODCALLTYPE * GetDeviceRemovedReason)
```

Явное объявление · строки 6025–6025

```
6025 Объявляет указатель на функцию в поле GetDeviceRemovedReason. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059186"></a>

## ID3D10DeviceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 6028 · prototype

```
ID3D10DeviceVtbl::HRESULT(STDMETHODCALLTYPE * SetExceptionMode)
```

Явное объявление · строки 6028–6028

```
6028 Объявляет указатель на функцию в поле SetExceptionMode. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059187"></a>

## ID3D10DeviceVtbl::UINT

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 6032 · prototype

```
ID3D10DeviceVtbl::UINT(STDMETHODCALLTYPE * GetExceptionMode)
```

Явное объявление · строки 6032–6032

```
6032 Объявляет указатель на функцию в поле GetExceptionMode. Тип результата — UINT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059188"></a>

## ID3D10DeviceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 6035 · prototype

```
ID3D10DeviceVtbl::HRESULT(STDMETHODCALLTYPE * GetPrivateData)
```

Явное объявление · строки 6035–6035

```
6035 Объявляет указатель на функцию в поле GetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059189"></a>

## ID3D10DeviceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 6044 · prototype

```
ID3D10DeviceVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateData)
```

Явное объявление · строки 6044–6044

```
6044 Объявляет указатель на функцию в поле SetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059190"></a>

## ID3D10DeviceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 6053 · prototype

```
ID3D10DeviceVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateDataInterface)
```

Явное объявление · строки 6053–6053

```
6053 Объявляет указатель на функцию в поле SetPrivateDataInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059191"></a>

## ID3D10DeviceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 6066 · prototype

```
ID3D10DeviceVtbl::HRESULT(STDMETHODCALLTYPE * CreateBuffer)
```

Явное объявление · строки 6066–6066

```
6066 Объявляет указатель на функцию в поле CreateBuffer. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059192"></a>

## ID3D10DeviceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 6075 · prototype

```
ID3D10DeviceVtbl::HRESULT(STDMETHODCALLTYPE * CreateTexture1D)
```

Явное объявление · строки 6075–6075

```
6075 Объявляет указатель на функцию в поле CreateTexture1D. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059193"></a>

## ID3D10DeviceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 6084 · prototype

```
ID3D10DeviceVtbl::HRESULT(STDMETHODCALLTYPE * CreateTexture2D)
```

Явное объявление · строки 6084–6084

```
6084 Объявляет указатель на функцию в поле CreateTexture2D. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059194"></a>

## ID3D10DeviceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 6093 · prototype

```
ID3D10DeviceVtbl::HRESULT(STDMETHODCALLTYPE * CreateTexture3D)
```

Явное объявление · строки 6093–6093

```
6093 Объявляет указатель на функцию в поле CreateTexture3D. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059195"></a>

## ID3D10DeviceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 6102 · prototype

```
ID3D10DeviceVtbl::HRESULT(STDMETHODCALLTYPE * CreateShaderResourceView)
```

Явное объявление · строки 6102–6102

```
6102 Объявляет указатель на функцию в поле CreateShaderResourceView. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059196"></a>

## ID3D10DeviceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 6111 · prototype

```
ID3D10DeviceVtbl::HRESULT(STDMETHODCALLTYPE * CreateRenderTargetView)
```

Явное объявление · строки 6111–6111

```
6111 Объявляет указатель на функцию в поле CreateRenderTargetView. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059197"></a>

## ID3D10DeviceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 6120 · prototype

```
ID3D10DeviceVtbl::HRESULT(STDMETHODCALLTYPE * CreateDepthStencilView)
```

Явное объявление · строки 6120–6120

```
6120 Объявляет указатель на функцию в поле CreateDepthStencilView. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059198"></a>

## ID3D10DeviceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 6129 · prototype

```
ID3D10DeviceVtbl::HRESULT(STDMETHODCALLTYPE * CreateInputLayout)
```

Явное объявление · строки 6129–6129

```
6129 Объявляет указатель на функцию в поле CreateInputLayout. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059199"></a>

## ID3D10DeviceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 6142 · prototype

```
ID3D10DeviceVtbl::HRESULT(STDMETHODCALLTYPE * CreateVertexShader)
```

Явное объявление · строки 6142–6142

```
6142 Объявляет указатель на функцию в поле CreateVertexShader. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059200"></a>

## ID3D10DeviceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 6151 · prototype

```
ID3D10DeviceVtbl::HRESULT(STDMETHODCALLTYPE * CreateGeometryShader)
```

Явное объявление · строки 6151–6151

```
6151 Объявляет указатель на функцию в поле CreateGeometryShader. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059201"></a>

## ID3D10DeviceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 6160 · prototype

```
ID3D10DeviceVtbl::HRESULT(STDMETHODCALLTYPE * CreateGeometryShaderWithStreamOutput)
```

Явное объявление · строки 6160–6160

```
6160 Объявляет указатель на функцию в поле CreateGeometryShaderWithStreamOutput. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059202"></a>

## ID3D10DeviceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 6175 · prototype

```
ID3D10DeviceVtbl::HRESULT(STDMETHODCALLTYPE * CreatePixelShader)
```

Явное объявление · строки 6175–6175

```
6175 Объявляет указатель на функцию в поле CreatePixelShader. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059203"></a>

## ID3D10DeviceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 6184 · prototype

```
ID3D10DeviceVtbl::HRESULT(STDMETHODCALLTYPE * CreateBlendState)
```

Явное объявление · строки 6184–6184

```
6184 Объявляет указатель на функцию в поле CreateBlendState. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059204"></a>

## ID3D10DeviceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 6191 · prototype

```
ID3D10DeviceVtbl::HRESULT(STDMETHODCALLTYPE * CreateDepthStencilState)
```

Явное объявление · строки 6191–6191

```
6191 Объявляет указатель на функцию в поле CreateDepthStencilState. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059205"></a>

## ID3D10DeviceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 6198 · prototype

```
ID3D10DeviceVtbl::HRESULT(STDMETHODCALLTYPE * CreateRasterizerState)
```

Явное объявление · строки 6198–6198

```
6198 Объявляет указатель на функцию в поле CreateRasterizerState. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059206"></a>

## ID3D10DeviceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 6205 · prototype

```
ID3D10DeviceVtbl::HRESULT(STDMETHODCALLTYPE * CreateSamplerState)
```

Явное объявление · строки 6205–6205

```
6205 Объявляет указатель на функцию в поле CreateSamplerState. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059207"></a>

## ID3D10DeviceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 6212 · prototype

```
ID3D10DeviceVtbl::HRESULT(STDMETHODCALLTYPE * CreateQuery)
```

Явное объявление · строки 6212–6212

```
6212 Объявляет указатель на функцию в поле CreateQuery. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059208"></a>

## ID3D10DeviceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 6219 · prototype

```
ID3D10DeviceVtbl::HRESULT(STDMETHODCALLTYPE * CreatePredicate)
```

Явное объявление · строки 6219–6219

```
6219 Объявляет указатель на функцию в поле CreatePredicate. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059209"></a>

## ID3D10DeviceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 6226 · prototype

```
ID3D10DeviceVtbl::HRESULT(STDMETHODCALLTYPE * CreateCounter)
```

Явное объявление · строки 6226–6226

```
6226 Объявляет указатель на функцию в поле CreateCounter. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059210"></a>

## ID3D10DeviceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 6233 · prototype

```
ID3D10DeviceVtbl::HRESULT(STDMETHODCALLTYPE * CheckFormatSupport)
```

Явное объявление · строки 6233–6233

```
6233 Объявляет указатель на функцию в поле CheckFormatSupport. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059211"></a>

## ID3D10DeviceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 6240 · prototype

```
ID3D10DeviceVtbl::HRESULT(STDMETHODCALLTYPE * CheckMultisampleQualityLevels)
```

Явное объявление · строки 6240–6240

```
6240 Объявляет указатель на функцию в поле CheckMultisampleQualityLevels. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059212"></a>

## ID3D10DeviceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 6254 · prototype

```
ID3D10DeviceVtbl::HRESULT(STDMETHODCALLTYPE * CheckCounter)
```

Явное объявление · строки 6254–6254

```
6254 Объявляет указатель на функцию в поле CheckCounter. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059213"></a>

## ID3D10DeviceVtbl::UINT

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 6275 · prototype

```
ID3D10DeviceVtbl::UINT(STDMETHODCALLTYPE * GetCreationFlags)
```

Явное объявление · строки 6275–6275

```
6275 Объявляет указатель на функцию в поле GetCreationFlags. Тип результата — UINT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059214"></a>

## ID3D10DeviceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 6278 · prototype

```
ID3D10DeviceVtbl::HRESULT(STDMETHODCALLTYPE * OpenSharedResource)
```

Явное объявление · строки 6278–6278

```
6278 Объявляет указатель на функцию в поле OpenSharedResource. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059215"></a>

## Leave

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 6650 · prototype

```
void STDMETHODCALLTYPE Leave(void)
```

Явное объявление · строки 6650–6650

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059216"></a>

## SetMultithreadProtected

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 6652 · prototype

```
BOOL STDMETHODCALLTYPE SetMultithreadProtected(_In_ BOOL bMTProtect)
```

Явное объявление · строки 6652–6652

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059217"></a>

## GetMultithreadProtected

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 6656 · prototype

```
BOOL STDMETHODCALLTYPE GetMultithreadProtected(void)
```

Явное объявление · строки 6656–6656

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059218"></a>

## ID3D10MultithreadVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 6667 · prototype

```
BEGIN_INTERFACE ID3D10MultithreadVtbl::HRESULT(STDMETHODCALLTYPE * QueryInterface)
```

Явное объявление · строки 6667–6667

```
6667 Объявляет указатель на функцию в поле QueryInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059219"></a>

## ID3D10MultithreadVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 6673 · prototype

```
ID3D10MultithreadVtbl::ULONG(STDMETHODCALLTYPE * AddRef)
```

Явное объявление · строки 6673–6673

```
6673 Объявляет указатель на функцию в поле AddRef. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059220"></a>

## ID3D10MultithreadVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 6676 · prototype

```
ID3D10MultithreadVtbl::ULONG(STDMETHODCALLTYPE * Release)
```

Явное объявление · строки 6676–6676

```
6676 Объявляет указатель на функцию в поле Release. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059221"></a>

## ID3D10MultithreadVtbl::BOOL

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 6685 · prototype

```
ID3D10MultithreadVtbl::BOOL(STDMETHODCALLTYPE * SetMultithreadProtected)
```

Явное объявление · строки 6685–6685

```
6685 Объявляет указатель на функцию в поле SetMultithreadProtected. Тип результата — BOOL. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059222"></a>

## ID3D10MultithreadVtbl::BOOL

Source/ThirdParty/Windows/DirectX/include/D3D10.h, строка 6690 · prototype

```
ID3D10MultithreadVtbl::BOOL(STDMETHODCALLTYPE * GetMultithreadProtected)
```

Явное объявление · строки 6690–6690

```
6690 Объявляет указатель на функцию в поле GetMultithreadProtected. Тип результата — BOOL. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059223"></a>

## ID3D10BlendState1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10_1.h, строка 194 · prototype

```
BEGIN_INTERFACE ID3D10BlendState1Vtbl::HRESULT(STDMETHODCALLTYPE * QueryInterface)
```

Явное объявление · строки 194–194

```
194 Объявляет указатель на функцию в поле QueryInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059224"></a>

## ID3D10BlendState1Vtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D10_1.h, строка 200 · prototype

```
ID3D10BlendState1Vtbl::ULONG(STDMETHODCALLTYPE * AddRef)
```

Явное объявление · строки 200–200

```
200 Объявляет указатель на функцию в поле AddRef. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059225"></a>

## ID3D10BlendState1Vtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D10_1.h, строка 203 · prototype

```
ID3D10BlendState1Vtbl::ULONG(STDMETHODCALLTYPE * Release)
```

Явное объявление · строки 203–203

```
203 Объявляет указатель на функцию в поле Release. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059226"></a>

## ID3D10BlendState1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10_1.h, строка 211 · prototype

```
ID3D10BlendState1Vtbl::HRESULT(STDMETHODCALLTYPE * GetPrivateData)
```

Явное объявление · строки 211–211

```
211 Объявляет указатель на функцию в поле GetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059227"></a>

## ID3D10BlendState1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10_1.h, строка 220 · prototype

```
ID3D10BlendState1Vtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateData)
```

Явное объявление · строки 220–220

```
220 Объявляет указатель на функцию в поле SetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059228"></a>

## ID3D10BlendState1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10_1.h, строка 229 · prototype

```
ID3D10BlendState1Vtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateDataInterface)
```

Явное объявление · строки 229–229

```
229 Объявляет указатель на функцию в поле SetPrivateDataInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059229"></a>

## ID3D10ShaderResourceView1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10_1.h, строка 365 · prototype

```
BEGIN_INTERFACE ID3D10ShaderResourceView1Vtbl::HRESULT(STDMETHODCALLTYPE * QueryInterface)
```

Явное объявление · строки 365–365

```
365 Объявляет указатель на функцию в поле QueryInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059230"></a>

## ID3D10ShaderResourceView1Vtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D10_1.h, строка 371 · prototype

```
ID3D10ShaderResourceView1Vtbl::ULONG(STDMETHODCALLTYPE * AddRef)
```

Явное объявление · строки 371–371

```
371 Объявляет указатель на функцию в поле AddRef. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059231"></a>

## ID3D10ShaderResourceView1Vtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D10_1.h, строка 374 · prototype

```
ID3D10ShaderResourceView1Vtbl::ULONG(STDMETHODCALLTYPE * Release)
```

Явное объявление · строки 374–374

```
374 Объявляет указатель на функцию в поле Release. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059232"></a>

## ID3D10ShaderResourceView1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10_1.h, строка 382 · prototype

```
ID3D10ShaderResourceView1Vtbl::HRESULT(STDMETHODCALLTYPE * GetPrivateData)
```

Явное объявление · строки 382–382

```
382 Объявляет указатель на функцию в поле GetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059233"></a>

## ID3D10ShaderResourceView1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10_1.h, строка 391 · prototype

```
ID3D10ShaderResourceView1Vtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateData)
```

Явное объявление · строки 391–391

```
391 Объявляет указатель на функцию в поле SetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059234"></a>

## ID3D10ShaderResourceView1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10_1.h, строка 400 · prototype

```
ID3D10ShaderResourceView1Vtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateDataInterface)
```

Явное объявление · строки 400–400

```
400 Объявляет указатель на функцию в поле SetPrivateDataInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059235"></a>

## CreateBlendState1

Source/ThirdParty/Windows/DirectX/include/D3D10_1.h, строка 518 · prototype

```
HRESULT STDMETHODCALLTYPE CreateBlendState1(_In_ const D3D10_BLEND_DESC1 * pBlendStateDesc,_Out_opt_ ID3D10BlendState1 ** ppBlendState)
```

Явное объявление · строки 518–518

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059236"></a>

## GetFeatureLevel

Source/ThirdParty/Windows/DirectX/include/D3D10_1.h, строка 524 · prototype

```
D3D10_FEATURE_LEVEL1 STDMETHODCALLTYPE GetFeatureLevel(void)
```

Явное объявление · строки 524–524

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059237"></a>

## ID3D10Device1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10_1.h, строка 535 · prototype

```
BEGIN_INTERFACE ID3D10Device1Vtbl::HRESULT(STDMETHODCALLTYPE * QueryInterface)
```

Явное объявление · строки 535–535

```
535 Объявляет указатель на функцию в поле QueryInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059238"></a>

## ID3D10Device1Vtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D10_1.h, строка 541 · prototype

```
ID3D10Device1Vtbl::ULONG(STDMETHODCALLTYPE * AddRef)
```

Явное объявление · строки 541–541

```
541 Объявляет указатель на функцию в поле AddRef. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059239"></a>

## ID3D10Device1Vtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D10_1.h, строка 544 · prototype

```
ID3D10Device1Vtbl::ULONG(STDMETHODCALLTYPE * Release)
```

Явное объявление · строки 544–544

```
544 Объявляет указатель на функцию в поле Release. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059240"></a>

## ID3D10Device1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10_1.h, строка 1043 · prototype

```
ID3D10Device1Vtbl::HRESULT(STDMETHODCALLTYPE * GetDeviceRemovedReason)
```

Явное объявление · строки 1043–1043

```
1043 Объявляет указатель на функцию в поле GetDeviceRemovedReason. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059241"></a>

## ID3D10Device1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10_1.h, строка 1046 · prototype

```
ID3D10Device1Vtbl::HRESULT(STDMETHODCALLTYPE * SetExceptionMode)
```

Явное объявление · строки 1046–1046

```
1046 Объявляет указатель на функцию в поле SetExceptionMode. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059242"></a>

## ID3D10Device1Vtbl::UINT

Source/ThirdParty/Windows/DirectX/include/D3D10_1.h, строка 1050 · prototype

```
ID3D10Device1Vtbl::UINT(STDMETHODCALLTYPE * GetExceptionMode)
```

Явное объявление · строки 1050–1050

```
1050 Объявляет указатель на функцию в поле GetExceptionMode. Тип результата — UINT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059243"></a>

## ID3D10Device1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10_1.h, строка 1053 · prototype

```
ID3D10Device1Vtbl::HRESULT(STDMETHODCALLTYPE * GetPrivateData)
```

Явное объявление · строки 1053–1053

```
1053 Объявляет указатель на функцию в поле GetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059244"></a>

## ID3D10Device1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10_1.h, строка 1062 · prototype

```
ID3D10Device1Vtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateData)
```

Явное объявление · строки 1062–1062

```
1062 Объявляет указатель на функцию в поле SetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059245"></a>

## ID3D10Device1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10_1.h, строка 1071 · prototype

```
ID3D10Device1Vtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateDataInterface)
```

Явное объявление · строки 1071–1071

```
1071 Объявляет указатель на функцию в поле SetPrivateDataInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059246"></a>

## ID3D10Device1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10_1.h, строка 1084 · prototype

```
ID3D10Device1Vtbl::HRESULT(STDMETHODCALLTYPE * CreateBuffer)
```

Явное объявление · строки 1084–1084

```
1084 Объявляет указатель на функцию в поле CreateBuffer. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059247"></a>

## ID3D10Device1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10_1.h, строка 1093 · prototype

```
ID3D10Device1Vtbl::HRESULT(STDMETHODCALLTYPE * CreateTexture1D)
```

Явное объявление · строки 1093–1093

```
1093 Объявляет указатель на функцию в поле CreateTexture1D. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059248"></a>

## ID3D10Device1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10_1.h, строка 1102 · prototype

```
ID3D10Device1Vtbl::HRESULT(STDMETHODCALLTYPE * CreateTexture2D)
```

Явное объявление · строки 1102–1102

```
1102 Объявляет указатель на функцию в поле CreateTexture2D. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059249"></a>

## ID3D10Device1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10_1.h, строка 1111 · prototype

```
ID3D10Device1Vtbl::HRESULT(STDMETHODCALLTYPE * CreateTexture3D)
```

Явное объявление · строки 1111–1111

```
1111 Объявляет указатель на функцию в поле CreateTexture3D. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059250"></a>

## ID3D10Device1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10_1.h, строка 1120 · prototype

```
ID3D10Device1Vtbl::HRESULT(STDMETHODCALLTYPE * CreateShaderResourceView)
```

Явное объявление · строки 1120–1120

```
1120 Объявляет указатель на функцию в поле CreateShaderResourceView. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059251"></a>

## ID3D10Device1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10_1.h, строка 1129 · prototype

```
ID3D10Device1Vtbl::HRESULT(STDMETHODCALLTYPE * CreateRenderTargetView)
```

Явное объявление · строки 1129–1129

```
1129 Объявляет указатель на функцию в поле CreateRenderTargetView. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059252"></a>

## ID3D10Device1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10_1.h, строка 1138 · prototype

```
ID3D10Device1Vtbl::HRESULT(STDMETHODCALLTYPE * CreateDepthStencilView)
```

Явное объявление · строки 1138–1138

```
1138 Объявляет указатель на функцию в поле CreateDepthStencilView. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059253"></a>

## ID3D10Device1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10_1.h, строка 1147 · prototype

```
ID3D10Device1Vtbl::HRESULT(STDMETHODCALLTYPE * CreateInputLayout)
```

Явное объявление · строки 1147–1147

```
1147 Объявляет указатель на функцию в поле CreateInputLayout. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059254"></a>

## ID3D10Device1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10_1.h, строка 1160 · prototype

```
ID3D10Device1Vtbl::HRESULT(STDMETHODCALLTYPE * CreateVertexShader)
```

Явное объявление · строки 1160–1160

```
1160 Объявляет указатель на функцию в поле CreateVertexShader. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059255"></a>

## ID3D10Device1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10_1.h, строка 1169 · prototype

```
ID3D10Device1Vtbl::HRESULT(STDMETHODCALLTYPE * CreateGeometryShader)
```

Явное объявление · строки 1169–1169

```
1169 Объявляет указатель на функцию в поле CreateGeometryShader. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059256"></a>

## ID3D10Device1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10_1.h, строка 1178 · prototype

```
ID3D10Device1Vtbl::HRESULT(STDMETHODCALLTYPE * CreateGeometryShaderWithStreamOutput)
```

Явное объявление · строки 1178–1178

```
1178 Объявляет указатель на функцию в поле CreateGeometryShaderWithStreamOutput. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059257"></a>

## ID3D10Device1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10_1.h, строка 1193 · prototype

```
ID3D10Device1Vtbl::HRESULT(STDMETHODCALLTYPE * CreatePixelShader)
```

Явное объявление · строки 1193–1193

```
1193 Объявляет указатель на функцию в поле CreatePixelShader. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059258"></a>

## ID3D10Device1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10_1.h, строка 1202 · prototype

```
ID3D10Device1Vtbl::HRESULT(STDMETHODCALLTYPE * CreateBlendState)
```

Явное объявление · строки 1202–1202

```
1202 Объявляет указатель на функцию в поле CreateBlendState. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059259"></a>

## ID3D10Device1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10_1.h, строка 1209 · prototype

```
ID3D10Device1Vtbl::HRESULT(STDMETHODCALLTYPE * CreateDepthStencilState)
```

Явное объявление · строки 1209–1209

```
1209 Объявляет указатель на функцию в поле CreateDepthStencilState. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059260"></a>

## ID3D10Device1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10_1.h, строка 1216 · prototype

```
ID3D10Device1Vtbl::HRESULT(STDMETHODCALLTYPE * CreateRasterizerState)
```

Явное объявление · строки 1216–1216

```
1216 Объявляет указатель на функцию в поле CreateRasterizerState. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059261"></a>

## ID3D10Device1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10_1.h, строка 1223 · prototype

```
ID3D10Device1Vtbl::HRESULT(STDMETHODCALLTYPE * CreateSamplerState)
```

Явное объявление · строки 1223–1223

```
1223 Объявляет указатель на функцию в поле CreateSamplerState. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059262"></a>

## ID3D10Device1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10_1.h, строка 1230 · prototype

```
ID3D10Device1Vtbl::HRESULT(STDMETHODCALLTYPE * CreateQuery)
```

Явное объявление · строки 1230–1230

```
1230 Объявляет указатель на функцию в поле CreateQuery. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059263"></a>

## ID3D10Device1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10_1.h, строка 1237 · prototype

```
ID3D10Device1Vtbl::HRESULT(STDMETHODCALLTYPE * CreatePredicate)
```

Явное объявление · строки 1237–1237

```
1237 Объявляет указатель на функцию в поле CreatePredicate. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059264"></a>

## ID3D10Device1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10_1.h, строка 1244 · prototype

```
ID3D10Device1Vtbl::HRESULT(STDMETHODCALLTYPE * CreateCounter)
```

Явное объявление · строки 1244–1244

```
1244 Объявляет указатель на функцию в поле CreateCounter. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059265"></a>

## ID3D10Device1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10_1.h, строка 1251 · prototype

```
ID3D10Device1Vtbl::HRESULT(STDMETHODCALLTYPE * CheckFormatSupport)
```

Явное объявление · строки 1251–1251

```
1251 Объявляет указатель на функцию в поле CheckFormatSupport. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059266"></a>

## ID3D10Device1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10_1.h, строка 1258 · prototype

```
ID3D10Device1Vtbl::HRESULT(STDMETHODCALLTYPE * CheckMultisampleQualityLevels)
```

Явное объявление · строки 1258–1258

```
1258 Объявляет указатель на функцию в поле CheckMultisampleQualityLevels. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059267"></a>

## ID3D10Device1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10_1.h, строка 1272 · prototype

```
ID3D10Device1Vtbl::HRESULT(STDMETHODCALLTYPE * CheckCounter)
```

Явное объявление · строки 1272–1272

```
1272 Объявляет указатель на функцию в поле CheckCounter. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059268"></a>

## ID3D10Device1Vtbl::UINT

Source/ThirdParty/Windows/DirectX/include/D3D10_1.h, строка 1293 · prototype

```
ID3D10Device1Vtbl::UINT(STDMETHODCALLTYPE * GetCreationFlags)
```

Явное объявление · строки 1293–1293

```
1293 Объявляет указатель на функцию в поле GetCreationFlags. Тип результата — UINT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059269"></a>

## ID3D10Device1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10_1.h, строка 1296 · prototype

```
ID3D10Device1Vtbl::HRESULT(STDMETHODCALLTYPE * OpenSharedResource)
```

Явное объявление · строки 1296–1296

```
1296 Объявляет указатель на функцию в поле OpenSharedResource. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059270"></a>

## ID3D10Device1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10_1.h, строка 1319 · prototype

```
ID3D10Device1Vtbl::HRESULT(STDMETHODCALLTYPE * CreateShaderResourceView1)
```

Явное объявление · строки 1319–1319

```
1319 Объявляет указатель на функцию в поле CreateShaderResourceView1. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059271"></a>

## ID3D10Device1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D10_1.h, строка 1328 · prototype

```
ID3D10Device1Vtbl::HRESULT(STDMETHODCALLTYPE * CreateBlendState1)
```

Явное объявление · строки 1328–1328

```
1328 Объявляет указатель на функцию в поле CreateBlendState1. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059272"></a>

## ID3D10Device1Vtbl::D3D10_FEATURE_LEVEL1

Source/ThirdParty/Windows/DirectX/include/D3D10_1.h, строка 1335 · prototype

```
ID3D10Device1Vtbl::D3D10_FEATURE_LEVEL1(STDMETHODCALLTYPE * GetFeatureLevel)
```

Явное объявление · строки 1335–1335

```
1335 Объявляет указатель на функцию в поле GetFeatureLevel. Тип результата — D3D10_FEATURE_LEVEL1. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059273"></a>

## D3D10CreateDevice1

Source/ThirdParty/Windows/DirectX/include/D3D10_1.h, строка 1710 · prototype

```
HRESULT WINAPI D3D10CreateDevice1(_In_opt_ IDXGIAdapter * pAdapter,D3D10_DRIVER_TYPE DriverType,HMODULE Software,UINT Flags,D3D10_FEATURE_LEVEL1 HardwareLevel,UINT SDKVersion,_Out_opt_ ID3D10Device1 ** ppDevice)
```

Реализация для этой записи пока не установлена.

<a id="sym-2059274"></a>

## D3D10CreateDeviceAndSwapChain1

Source/ThirdParty/Windows/DirectX/include/D3D10_1.h, строка 1762 · prototype

```
HRESULT WINAPI D3D10CreateDeviceAndSwapChain1(_In_opt_ IDXGIAdapter * pAdapter,D3D10_DRIVER_TYPE DriverType,HMODULE Software,UINT Flags,D3D10_FEATURE_LEVEL1 HardwareLevel,UINT SDKVersion,_In_opt_ DXGI_SWAP_CHAIN_DESC * pSwapChainDesc,_Out_opt_ IDXGISwapChain ** ppSwapChain,_Out_opt_ ID3D10Device1 ** ppDevice)
```

Реализация для этой записи пока не установлена.

<a id="sym-2059275"></a>

## DECLARE_INTERFACE_

Source/ThirdParty/Windows/DirectX/include/D3D10_1shader.h, строка 263 · function

```
DECLARE_INTERFACE_(ID3D10ShaderReflection1,IUnknown)
```

AST с фрагментами · строки 263–291

```
265 Фрагмент с неоднозначным синтаксисом — STDMETHOD(QueryInterface)(THIS_ REFIID iid, LPVOID *ppv)
265 Операция — PURE
266 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ULONG, AddRef)(THIS)
266 Операция — PURE
267 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ULONG, Release)(THIS)
267 Операция — PURE
269 Фрагмент с неоднозначным синтаксисом — STDMETHOD(GetDesc)(THIS_ _Out_ D3D10_SHADER_DESC *pDesc)
269 Операция — PURE
271 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10ShaderReflectionConstantBuffer*, GetConstantBufferByIndex)(THIS_ UINT Index)
271 Операция — PURE
272 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10ShaderReflectionConstantBuffer*, GetConstantBufferByName)(THIS_ LPCSTR Name)
272 Операция — PURE
274 Фрагмент с неоднозначным синтаксисом — STDMETHOD(GetResourceBindingDesc)(THIS_ UINT ResourceIndex, _Out_ D3D10_SHADER_INPUT_BIND_DESC *pDesc)
274 Операция — PURE
276 Фрагмент с неоднозначным синтаксисом — STDMETHOD(GetInputParameterDesc)(THIS_ UINT ParameterIndex, _Out_ D3D10_SIGNATURE_PARAMETER_DESC *pDesc)
276 Операция — PURE
277 Фрагмент с неоднозначным синтаксисом — STDMETHOD(GetOutputParameterDesc)(THIS_ UINT ParameterIndex, _Out_ D3D10_SIGNATURE_PARAMETER_DESC *pDesc)
277 Операция — PURE
279 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10ShaderReflectionVariable*, GetVariableByName)(THIS_ LPCSTR Name)
279 Операция — PURE
281 Фрагмент с неоднозначным синтаксисом — STDMETHOD(GetResourceBindingDescByName)(THIS_ LPCSTR Name, _Out_ D3D10_SHADER_INPUT_BIND_DESC *pDesc)
281 Операция — PURE
283 Фрагмент с неоднозначным синтаксисом — STDMETHOD(GetMovInstructionCount)(THIS_ _Out_ UINT* pCount)
283 Операция — PURE
284 Фрагмент с неоднозначным синтаксисом — STDMETHOD(GetMovcInstructionCount)(THIS_ _Out_ UINT* pCount)
284 Операция — PURE
285 Фрагмент с неоднозначным синтаксисом — STDMETHOD(GetConversionInstructionCount)(THIS_ _Out_ UINT* pCount)
285 Операция — PURE
286 Фрагмент с неоднозначным синтаксисом — STDMETHOD(GetBitwiseInstructionCount)(THIS_ _Out_ UINT* pCount)
286 Операция — PURE
288 Фрагмент с неоднозначным синтаксисом — STDMETHOD(GetGSInputPrimitive)(THIS_ _Out_ D3D10_PRIMITIVE* pPrim)
288 Операция — PURE
289 Фрагмент с неоднозначным синтаксисом — STDMETHOD(IsLevel9Shader)(THIS_ _Out_ BOOL* pbLevel9Shader)
289 Операция — PURE
290 Фрагмент с неоднозначным синтаксисом — STDMETHOD(IsSampleFrequencyShader)(THIS_ _Out_ BOOL* pbSampleFrequency)
290 Операция — PURE
```

<a id="sym-2059276"></a>

## DECLARE_INTERFACE_

Source/ThirdParty/Windows/DirectX/include/D3D10effect.h, строка 130 · function

```
DECLARE_INTERFACE_(ID3D10StateBlock,IUnknown)
```

AST с фрагментами · строки 130–140

```
132 Фрагмент с неоднозначным синтаксисом — STDMETHOD(QueryInterface)(THIS_ REFIID iid, LPVOID *ppv)
132 Операция — PURE
133 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ULONG, AddRef)(THIS)
133 Операция — PURE
134 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ULONG, Release)(THIS)
134 Операция — PURE
136 Фрагмент с неоднозначным синтаксисом — STDMETHOD(Capture)(THIS)
136 Операция — PURE
137 Фрагмент с неоднозначным синтаксисом — STDMETHOD(Apply)(THIS)
137 Операция — PURE
138 Фрагмент с неоднозначным синтаксисом — STDMETHOD(ReleaseAllDeviceObjects)(THIS)
138 Операция — PURE
139 Фрагмент с неоднозначным синтаксисом — STDMETHOD(GetDevice)(_Out_ THIS_ ID3D10Device **ppDevice)
139 Операция — PURE
```

<a id="sym-2059277"></a>

## D3D10StateBlockMaskUnion

Source/ThirdParty/Windows/DirectX/include/D3D10effect.h, строка 171 · prototype

```
HRESULT WINAPI D3D10StateBlockMaskUnion(_In_ D3D10_STATE_BLOCK_MASK * pA,_In_ D3D10_STATE_BLOCK_MASK * pB,_Out_ D3D10_STATE_BLOCK_MASK * pResult)
```

Реализация для этой записи пока не установлена.

<a id="sym-2059278"></a>

## D3D10StateBlockMaskIntersect

Source/ThirdParty/Windows/DirectX/include/D3D10effect.h, строка 172 · prototype

```
HRESULT WINAPI D3D10StateBlockMaskIntersect(_In_ D3D10_STATE_BLOCK_MASK * pA,_In_ D3D10_STATE_BLOCK_MASK * pB,_Out_ D3D10_STATE_BLOCK_MASK * pResult)
```

Реализация для этой записи пока не установлена.

<a id="sym-2059279"></a>

## D3D10StateBlockMaskDifference

Source/ThirdParty/Windows/DirectX/include/D3D10effect.h, строка 173 · prototype

```
HRESULT WINAPI D3D10StateBlockMaskDifference(_In_ D3D10_STATE_BLOCK_MASK * pA,_In_ D3D10_STATE_BLOCK_MASK * pB,_Out_ D3D10_STATE_BLOCK_MASK * pResult)
```

Реализация для этой записи пока не установлена.

<a id="sym-2059280"></a>

## D3D10StateBlockMaskEnableCapture

Source/ThirdParty/Windows/DirectX/include/D3D10effect.h, строка 174 · prototype

```
HRESULT WINAPI D3D10StateBlockMaskEnableCapture(_Inout_ D3D10_STATE_BLOCK_MASK * pMask,D3D10_DEVICE_STATE_TYPES StateType,UINT RangeStart,UINT RangeLength)
```

Реализация для этой записи пока не установлена.

<a id="sym-2059281"></a>

## D3D10StateBlockMaskDisableCapture

Source/ThirdParty/Windows/DirectX/include/D3D10effect.h, строка 175 · prototype

```
HRESULT WINAPI D3D10StateBlockMaskDisableCapture(_Inout_ D3D10_STATE_BLOCK_MASK * pMask,D3D10_DEVICE_STATE_TYPES StateType,UINT RangeStart,UINT RangeLength)
```

Реализация для этой записи пока не установлена.

<a id="sym-2059282"></a>

## D3D10StateBlockMaskEnableAll

Source/ThirdParty/Windows/DirectX/include/D3D10effect.h, строка 176 · prototype

```
HRESULT WINAPI D3D10StateBlockMaskEnableAll(_Out_ D3D10_STATE_BLOCK_MASK * pMask)
```

Реализация для этой записи пока не установлена.

<a id="sym-2059283"></a>

## D3D10StateBlockMaskDisableAll

Source/ThirdParty/Windows/DirectX/include/D3D10effect.h, строка 177 · prototype

```
HRESULT WINAPI D3D10StateBlockMaskDisableAll(_Out_ D3D10_STATE_BLOCK_MASK * pMask)
```

Реализация для этой записи пока не установлена.

<a id="sym-2059284"></a>

## D3D10StateBlockMaskGetSetting

Source/ThirdParty/Windows/DirectX/include/D3D10effect.h, строка 178 · prototype

```
BOOL WINAPI D3D10StateBlockMaskGetSetting(_In_ D3D10_STATE_BLOCK_MASK * pMask,D3D10_DEVICE_STATE_TYPES StateType,UINT Entry)
```

Реализация для этой записи пока не установлена.

<a id="sym-2059285"></a>

## D3D10CreateStateBlock

Source/ThirdParty/Windows/DirectX/include/D3D10effect.h, строка 200 · prototype

```
HRESULT WINAPI D3D10CreateStateBlock(_In_ ID3D10Device * pDevice,_In_ D3D10_STATE_BLOCK_MASK * pStateBlockMask,_Out_ ID3D10StateBlock ** ppStateBlock)
```

Реализация для этой записи пока не установлена.

<a id="sym-2059286"></a>

## DECLARE_INTERFACE

Source/ThirdParty/Windows/DirectX/include/D3D10effect.h, строка 306 · function

```
DECLARE_INTERFACE(ID3D10EffectType)
```

AST с фрагментами · строки 306–315

```
308 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(BOOL, IsValid)(THIS)
308 Операция — PURE
309 Фрагмент с неоднозначным синтаксисом — STDMETHOD(GetDesc)(THIS_ D3D10_EFFECT_TYPE_DESC *pDesc)
309 Операция — PURE
310 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectType*, GetMemberTypeByIndex)(THIS_ UINT Index)
310 Операция — PURE
311 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectType*, GetMemberTypeByName)(THIS_ LPCSTR Name)
311 Операция — PURE
312 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectType*, GetMemberTypeBySemantic)(THIS_ LPCSTR Semantic)
312 Операция — PURE
313 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(LPCSTR, GetMemberName)(THIS_ UINT Index)
313 Операция — PURE
314 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(LPCSTR, GetMemberSemantic)(THIS_ UINT Index)
314 Операция — PURE
```

<a id="sym-2059287"></a>

## DECLARE_INTERFACE

Source/ThirdParty/Windows/DirectX/include/D3D10effect.h, строка 373 · function

```
DECLARE_INTERFACE(ID3D10EffectVariable)
```

AST с фрагментами · строки 373–406

```
375 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(BOOL, IsValid)(THIS)
375 Операция — PURE
376 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectType*, GetType)(THIS)
376 Операция — PURE
377 Фрагмент с неоднозначным синтаксисом — STDMETHOD(GetDesc)(THIS_ _Out_ D3D10_EFFECT_VARIABLE_DESC *pDesc)
377 Операция — PURE
379 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectVariable*, GetAnnotationByIndex)(THIS_ UINT Index)
379 Операция — PURE
380 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectVariable*, GetAnnotationByName)(THIS_ LPCSTR Name)
380 Операция — PURE
382 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectVariable*, GetMemberByIndex)(THIS_ UINT Index)
382 Операция — PURE
383 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectVariable*, GetMemberByName)(THIS_ LPCSTR Name)
383 Операция — PURE
384 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectVariable*, GetMemberBySemantic)(THIS_ LPCSTR Semantic)
384 Операция — PURE
386 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectVariable*, GetElement)(THIS_ UINT Index)
386 Операция — PURE
388 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectConstantBuffer*, GetParentConstantBuffer)(THIS)
388 Операция — PURE
390 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectScalarVariable*, AsScalar)(THIS)
390 Операция — PURE
391 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectVectorVariable*, AsVector)(THIS)
391 Операция — PURE
392 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectMatrixVariable*, AsMatrix)(THIS)
392 Операция — PURE
393 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectStringVariable*, AsString)(THIS)
393 Операция — PURE
394 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectShaderResourceVariable*, AsShaderResource)(THIS)
394 Операция — PURE
395 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectRenderTargetViewVariable*, AsRenderTargetView)(THIS)
395 Операция — PURE
396 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectDepthStencilViewVariable*, AsDepthStencilView)(THIS)
396 Операция — PURE
397 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectConstantBuffer*, AsConstantBuffer)(THIS)
397 Операция — PURE
398 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectShaderVariable*, AsShader)(THIS)
398 Операция — PURE
399 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectBlendVariable*, AsBlend)(THIS)
399 Операция — PURE
400 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectDepthStencilVariable*, AsDepthStencil)(THIS)
400 Операция — PURE
401 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectRasterizerVariable*, AsRasterizer)(THIS)
401 Операция — PURE
402 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectSamplerVariable*, AsSampler)(THIS)
402 Операция — PURE
404 Фрагмент с неоднозначным синтаксисом — STDMETHOD(SetRawValue)(THIS_ _In_reads_bytes_(ByteCount) void *pData, UINT Offset, UINT ByteCount)
404 Операция — PURE
405 Фрагмент с неоднозначным синтаксисом — STDMETHOD(GetRawValue)(THIS_ _Out_writes_bytes_(ByteCount) void *pData, UINT Offset, UINT ByteCount)
405 Операция — PURE
```

<a id="sym-2059288"></a>

## DECLARE_INTERFACE_

Source/ThirdParty/Windows/DirectX/include/D3D10effect.h, строка 422 · function

```
DECLARE_INTERFACE_(ID3D10EffectScalarVariable,ID3D10EffectVariable)
```

AST с фрагментами · строки 422–473

```
424 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(BOOL, IsValid)(THIS)
424 Операция — PURE
425 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectType*, GetType)(THIS)
425 Операция — PURE
426 Фрагмент с неоднозначным синтаксисом — STDMETHOD(GetDesc)(THIS_ _Out_ D3D10_EFFECT_VARIABLE_DESC *pDesc)
426 Операция — PURE
428 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectVariable*, GetAnnotationByIndex)(THIS_ UINT Index)
428 Операция — PURE
429 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectVariable*, GetAnnotationByName)(THIS_ LPCSTR Name)
429 Операция — PURE
431 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectVariable*, GetMemberByIndex)(THIS_ UINT Index)
431 Операция — PURE
432 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectVariable*, GetMemberByName)(THIS_ LPCSTR Name)
432 Операция — PURE
433 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectVariable*, GetMemberBySemantic)(THIS_ LPCSTR Semantic)
433 Операция — PURE
435 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectVariable*, GetElement)(THIS_ UINT Index)
435 Операция — PURE
437 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectConstantBuffer*, GetParentConstantBuffer)(THIS)
437 Операция — PURE
439 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectScalarVariable*, AsScalar)(THIS)
439 Операция — PURE
440 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectVectorVariable*, AsVector)(THIS)
440 Операция — PURE
441 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectMatrixVariable*, AsMatrix)(THIS)
441 Операция — PURE
442 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectStringVariable*, AsString)(THIS)
442 Операция — PURE
443 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectShaderResourceVariable*, AsShaderResource)(THIS)
443 Операция — PURE
444 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectRenderTargetViewVariable*, AsRenderTargetView)(THIS)
444 Операция — PURE
445 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectDepthStencilViewVariable*, AsDepthStencilView)(THIS)
445 Операция — PURE
446 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectConstantBuffer*, AsConstantBuffer)(THIS)
446 Операция — PURE
447 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectShaderVariable*, AsShader)(THIS)
447 Операция — PURE
448 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectBlendVariable*, AsBlend)(THIS)
448 Операция — PURE
449 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectDepthStencilVariable*, AsDepthStencil)(THIS)
449 Операция — PURE
450 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectRasterizerVariable*, AsRasterizer)(THIS)
450 Операция — PURE
451 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectSamplerVariable*, AsSampler)(THIS)
451 Операция — PURE
453 Фрагмент с неоднозначным синтаксисом — STDMETHOD(SetRawValue)(THIS_ _In_reads_bytes_(ByteCount) void *pData, UINT ByteOffset, UINT ByteCount)
453 Операция — PURE
454 Фрагмент с неоднозначным синтаксисом — STDMETHOD(GetRawValue)(THIS_ _Out_writes_bytes_(ByteCount) void *pData, UINT ByteOffset, UINT ByteCount)
454 Операция — PURE
456 Фрагмент с неоднозначным синтаксисом — STDMETHOD(SetFloat)(THIS_ float Value)
456 Операция — PURE
457 Фрагмент с неоднозначным синтаксисом — STDMETHOD(GetFloat)(THIS_ _Out_ float *pValue)
457 Операция — PURE
459 Фрагмент с неоднозначным синтаксисом — STDMETHOD(SetFloatArray)(THIS_ _In_reads_(Count) float *pData, UINT Offset, UINT Count)
459 Операция — PURE
460 Фрагмент с неоднозначным синтаксисом — STDMETHOD(GetFloatArray)(THIS_ _Out_writes_(Count) float *pData, UINT Offset, UINT Count)
460 Операция — PURE
462 Фрагмент с неоднозначным синтаксисом — STDMETHOD(SetInt)(THIS_ int Value)
462 Операция — PURE
463 Фрагмент с неоднозначным синтаксисом — STDMETHOD(GetInt)(THIS_ _Out_ int *pValue)
463 Операция — PURE
465 Фрагмент с неоднозначным синтаксисом — STDMETHOD(SetIntArray)(THIS_ _In_reads_(Count) int *pData, UINT Offset, UINT Count)
465 Операция — PURE
466 Фрагмент с неоднозначным синтаксисом — STDMETHOD(GetIntArray)(THIS_ _Out_writes_(Count) int *pData, UINT Offset, UINT Count)
466 Операция — PURE
468 Фрагмент с неоднозначным синтаксисом — STDMETHOD(SetBool)(THIS_ BOOL Value)
468 Операция — PURE
469 Фрагмент с неоднозначным синтаксисом — STDMETHOD(GetBool)(THIS_ _Out_ BOOL *pValue)
469 Операция — PURE
471 Фрагмент с неоднозначным синтаксисом — STDMETHOD(SetBoolArray)(THIS_ _In_reads_(Count) BOOL *pData, UINT Offset, UINT Count)
471 Операция — PURE
472 Фрагмент с неоднозначным синтаксисом — STDMETHOD(GetBoolArray)(THIS_ _Out_writes_(Count) BOOL *pData, UINT Offset, UINT Count)
472 Операция — PURE
```

<a id="sym-2059289"></a>

## DECLARE_INTERFACE_

Source/ThirdParty/Windows/DirectX/include/D3D10effect.h, строка 489 · function

```
DECLARE_INTERFACE_(ID3D10EffectVectorVariable,ID3D10EffectVariable)
```

AST с фрагментами · строки 489–538

```
491 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(BOOL, IsValid)(THIS)
491 Операция — PURE
492 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectType*, GetType)(THIS)
492 Операция — PURE
493 Фрагмент с неоднозначным синтаксисом — STDMETHOD(GetDesc)(THIS_ _Out_ D3D10_EFFECT_VARIABLE_DESC *pDesc)
493 Операция — PURE
495 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectVariable*, GetAnnotationByIndex)(THIS_ UINT Index)
495 Операция — PURE
496 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectVariable*, GetAnnotationByName)(THIS_ LPCSTR Name)
496 Операция — PURE
498 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectVariable*, GetMemberByIndex)(THIS_ UINT Index)
498 Операция — PURE
499 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectVariable*, GetMemberByName)(THIS_ LPCSTR Name)
499 Операция — PURE
500 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectVariable*, GetMemberBySemantic)(THIS_ LPCSTR Semantic)
500 Операция — PURE
502 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectVariable*, GetElement)(THIS_ UINT Index)
502 Операция — PURE
504 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectConstantBuffer*, GetParentConstantBuffer)(THIS)
504 Операция — PURE
506 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectScalarVariable*, AsScalar)(THIS)
506 Операция — PURE
507 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectVectorVariable*, AsVector)(THIS)
507 Операция — PURE
508 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectMatrixVariable*, AsMatrix)(THIS)
508 Операция — PURE
509 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectStringVariable*, AsString)(THIS)
509 Операция — PURE
510 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectShaderResourceVariable*, AsShaderResource)(THIS)
510 Операция — PURE
511 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectRenderTargetViewVariable*, AsRenderTargetView)(THIS)
511 Операция — PURE
512 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectDepthStencilViewVariable*, AsDepthStencilView)(THIS)
512 Операция — PURE
513 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectConstantBuffer*, AsConstantBuffer)(THIS)
513 Операция — PURE
514 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectShaderVariable*, AsShader)(THIS)
514 Операция — PURE
515 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectBlendVariable*, AsBlend)(THIS)
515 Операция — PURE
516 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectDepthStencilVariable*, AsDepthStencil)(THIS)
516 Операция — PURE
517 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectRasterizerVariable*, AsRasterizer)(THIS)
517 Операция — PURE
518 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectSamplerVariable*, AsSampler)(THIS)
518 Операция — PURE
520 Фрагмент с неоднозначным синтаксисом — STDMETHOD(SetRawValue)(THIS_ _In_reads_bytes_(ByteCount) void *pData, UINT ByteOffset, UINT ByteCount)
520 Операция — PURE
521 Фрагмент с неоднозначным синтаксисом — STDMETHOD(GetRawValue)(THIS_ _Out_writes_bytes_(ByteCount) void *pData, UINT ByteOffset, UINT ByteCount)
521 Операция — PURE
523 Фрагмент с неоднозначным синтаксисом — STDMETHOD(SetBoolVector) (THIS_ BOOL *pData)
523 Операция — PURE
524 Фрагмент с неоднозначным синтаксисом — STDMETHOD(SetIntVector) (THIS_ int *pData)
524 Операция — PURE
525 Фрагмент с неоднозначным синтаксисом — STDMETHOD(SetFloatVector)(THIS_ float *pData)
525 Операция — PURE
527 Фрагмент с неоднозначным синтаксисом — STDMETHOD(GetBoolVector) (THIS_ BOOL *pData)
527 Операция — PURE
528 Фрагмент с неоднозначным синтаксисом — STDMETHOD(GetIntVector) (THIS_ int *pData)
528 Операция — PURE
529 Фрагмент с неоднозначным синтаксисом — STDMETHOD(GetFloatVector)(THIS_ float *pData)
529 Операция — PURE
531 Фрагмент с неоднозначным синтаксисом — STDMETHOD(SetBoolVectorArray) (THIS_ BOOL *pData, UINT Offset, UINT Count)
531 Операция — PURE
532 Фрагмент с неоднозначным синтаксисом — STDMETHOD(SetIntVectorArray) (THIS_ int *pData, UINT Offset, UINT Count)
532 Операция — PURE
533 Фрагмент с неоднозначным синтаксисом — STDMETHOD(SetFloatVectorArray)(THIS_ float *pData, UINT Offset, UINT Count)
533 Операция — PURE
535 Фрагмент с неоднозначным синтаксисом — STDMETHOD(GetBoolVectorArray) (THIS_ BOOL *pData, UINT Offset, UINT Count)
535 Операция — PURE
536 Фрагмент с неоднозначным синтаксисом — STDMETHOD(GetIntVectorArray) (THIS_ int *pData, UINT Offset, UINT Count)
536 Операция — PURE
537 Фрагмент с неоднозначным синтаксисом — STDMETHOD(GetFloatVectorArray)(THIS_ float *pData, UINT Offset, UINT Count)
537 Операция — PURE
```

<a id="sym-2059290"></a>

## DECLARE_INTERFACE_

Source/ThirdParty/Windows/DirectX/include/D3D10effect.h, строка 554 · function

```
DECLARE_INTERFACE_(ID3D10EffectMatrixVariable,ID3D10EffectVariable)
```

AST с фрагментами · строки 554–599

```
556 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(BOOL, IsValid)(THIS)
556 Операция — PURE
557 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectType*, GetType)(THIS)
557 Операция — PURE
558 Фрагмент с неоднозначным синтаксисом — STDMETHOD(GetDesc)(THIS_ _Out_ D3D10_EFFECT_VARIABLE_DESC *pDesc)
558 Операция — PURE
560 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectVariable*, GetAnnotationByIndex)(THIS_ UINT Index)
560 Операция — PURE
561 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectVariable*, GetAnnotationByName)(THIS_ LPCSTR Name)
561 Операция — PURE
563 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectVariable*, GetMemberByIndex)(THIS_ UINT Index)
563 Операция — PURE
564 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectVariable*, GetMemberByName)(THIS_ LPCSTR Name)
564 Операция — PURE
565 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectVariable*, GetMemberBySemantic)(THIS_ LPCSTR Semantic)
565 Операция — PURE
567 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectVariable*, GetElement)(THIS_ UINT Index)
567 Операция — PURE
569 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectConstantBuffer*, GetParentConstantBuffer)(THIS)
569 Операция — PURE
571 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectScalarVariable*, AsScalar)(THIS)
571 Операция — PURE
572 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectVectorVariable*, AsVector)(THIS)
572 Операция — PURE
573 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectMatrixVariable*, AsMatrix)(THIS)
573 Операция — PURE
574 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectStringVariable*, AsString)(THIS)
574 Операция — PURE
575 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectShaderResourceVariable*, AsShaderResource)(THIS)
575 Операция — PURE
576 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectRenderTargetViewVariable*, AsRenderTargetView)(THIS)
576 Операция — PURE
577 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectDepthStencilViewVariable*, AsDepthStencilView)(THIS)
577 Операция — PURE
578 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectConstantBuffer*, AsConstantBuffer)(THIS)
578 Операция — PURE
579 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectShaderVariable*, AsShader)(THIS)
579 Операция — PURE
580 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectBlendVariable*, AsBlend)(THIS)
580 Операция — PURE
581 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectDepthStencilVariable*, AsDepthStencil)(THIS)
581 Операция — PURE
582 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectRasterizerVariable*, AsRasterizer)(THIS)
582 Операция — PURE
583 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectSamplerVariable*, AsSampler)(THIS)
583 Операция — PURE
585 Фрагмент с неоднозначным синтаксисом — STDMETHOD(SetRawValue)(THIS_ _In_reads_bytes_(ByteCount) void *pData, UINT ByteOffset, UINT ByteCount)
585 Операция — PURE
586 Фрагмент с неоднозначным синтаксисом — STDMETHOD(GetRawValue)(THIS_ _Out_writes_bytes_(ByteCount) void *pData, UINT ByteOffset, UINT ByteCount)
586 Операция — PURE
588 Фрагмент с неоднозначным синтаксисом — STDMETHOD(SetMatrix)(THIS_ float *pData)
588 Операция — PURE
589 Фрагмент с неоднозначным синтаксисом — STDMETHOD(GetMatrix)(THIS_ float *pData)
589 Операция — PURE
591 Фрагмент с неоднозначным синтаксисом — STDMETHOD(SetMatrixArray)(THIS_ float *pData, UINT Offset, UINT Count)
591 Операция — PURE
592 Фрагмент с неоднозначным синтаксисом — STDMETHOD(GetMatrixArray)(THIS_ float *pData, UINT Offset, UINT Count)
592 Операция — PURE
594 Фрагмент с неоднозначным синтаксисом — STDMETHOD(SetMatrixTranspose)(THIS_ float *pData)
594 Операция — PURE
595 Фрагмент с неоднозначным синтаксисом — STDMETHOD(GetMatrixTranspose)(THIS_ float *pData)
595 Операция — PURE
597 Фрагмент с неоднозначным синтаксисом — STDMETHOD(SetMatrixTransposeArray)(THIS_ float *pData, UINT Offset, UINT Count)
597 Операция — PURE
598 Фрагмент с неоднозначным синтаксисом — STDMETHOD(GetMatrixTransposeArray)(THIS_ float *pData, UINT Offset, UINT Count)
598 Операция — PURE
```

<a id="sym-2059291"></a>

## DECLARE_INTERFACE_

Source/ThirdParty/Windows/DirectX/include/D3D10effect.h, строка 615 · function

```
DECLARE_INTERFACE_(ID3D10EffectStringVariable,ID3D10EffectVariable)
```

AST с фрагментами · строки 615–651

```
617 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(BOOL, IsValid)(THIS)
617 Операция — PURE
618 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectType*, GetType)(THIS)
618 Операция — PURE
619 Фрагмент с неоднозначным синтаксисом — STDMETHOD(GetDesc)(THIS_ _Out_ D3D10_EFFECT_VARIABLE_DESC *pDesc)
619 Операция — PURE
621 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectVariable*, GetAnnotationByIndex)(THIS_ UINT Index)
621 Операция — PURE
622 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectVariable*, GetAnnotationByName)(THIS_ LPCSTR Name)
622 Операция — PURE
624 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectVariable*, GetMemberByIndex)(THIS_ UINT Index)
624 Операция — PURE
625 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectVariable*, GetMemberByName)(THIS_ LPCSTR Name)
625 Операция — PURE
626 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectVariable*, GetMemberBySemantic)(THIS_ LPCSTR Semantic)
626 Операция — PURE
628 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectVariable*, GetElement)(THIS_ UINT Index)
628 Операция — PURE
630 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectConstantBuffer*, GetParentConstantBuffer)(THIS)
630 Операция — PURE
632 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectScalarVariable*, AsScalar)(THIS)
632 Операция — PURE
633 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectVectorVariable*, AsVector)(THIS)
633 Операция — PURE
634 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectMatrixVariable*, AsMatrix)(THIS)
634 Операция — PURE
635 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectStringVariable*, AsString)(THIS)
635 Операция — PURE
636 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectShaderResourceVariable*, AsShaderResource)(THIS)
636 Операция — PURE
637 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectRenderTargetViewVariable*, AsRenderTargetView)(THIS)
637 Операция — PURE
638 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectDepthStencilViewVariable*, AsDepthStencilView)(THIS)
638 Операция — PURE
639 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectConstantBuffer*, AsConstantBuffer)(THIS)
639 Операция — PURE
640 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectShaderVariable*, AsShader)(THIS)
640 Операция — PURE
641 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectBlendVariable*, AsBlend)(THIS)
641 Операция — PURE
642 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectDepthStencilVariable*, AsDepthStencil)(THIS)
642 Операция — PURE
643 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectRasterizerVariable*, AsRasterizer)(THIS)
643 Операция — PURE
644 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectSamplerVariable*, AsSampler)(THIS)
644 Операция — PURE
646 Фрагмент с неоднозначным синтаксисом — STDMETHOD(SetRawValue)(THIS_ _In_reads_bytes_(ByteCount) void *pData, UINT Offset, UINT ByteCount)
646 Операция — PURE
647 Фрагмент с неоднозначным синтаксисом — STDMETHOD(GetRawValue)(THIS_ _Out_writes_bytes_(ByteCount) void *pData, UINT Offset, UINT ByteCount)
647 Операция — PURE
649 Фрагмент с неоднозначным синтаксисом — STDMETHOD(GetString)(THIS_ _Out_ LPCSTR *ppString)
649 Операция — PURE
650 Фрагмент с неоднозначным синтаксисом — STDMETHOD(GetStringArray)(THIS_ _Out_writes_(Count) LPCSTR *ppStrings, UINT Offset, UINT Count)
650 Операция — PURE
```

<a id="sym-2059292"></a>

## DECLARE_INTERFACE_

Source/ThirdParty/Windows/DirectX/include/D3D10effect.h, строка 668 · function

```
DECLARE_INTERFACE_(ID3D10EffectShaderResourceVariable,ID3D10EffectVariable)
```

AST с фрагментами · строки 668–707

```
670 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(BOOL, IsValid)(THIS)
670 Операция — PURE
671 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectType*, GetType)(THIS)
671 Операция — PURE
672 Фрагмент с неоднозначным синтаксисом — STDMETHOD(GetDesc)(THIS_ _Out_ D3D10_EFFECT_VARIABLE_DESC *pDesc)
672 Операция — PURE
674 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectVariable*, GetAnnotationByIndex)(THIS_ UINT Index)
674 Операция — PURE
675 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectVariable*, GetAnnotationByName)(THIS_ LPCSTR Name)
675 Операция — PURE
677 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectVariable*, GetMemberByIndex)(THIS_ UINT Index)
677 Операция — PURE
678 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectVariable*, GetMemberByName)(THIS_ LPCSTR Name)
678 Операция — PURE
679 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectVariable*, GetMemberBySemantic)(THIS_ LPCSTR Semantic)
679 Операция — PURE
681 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectVariable*, GetElement)(THIS_ UINT Index)
681 Операция — PURE
683 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectConstantBuffer*, GetParentConstantBuffer)(THIS)
683 Операция — PURE
685 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectScalarVariable*, AsScalar)(THIS)
685 Операция — PURE
686 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectVectorVariable*, AsVector)(THIS)
686 Операция — PURE
687 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectMatrixVariable*, AsMatrix)(THIS)
687 Операция — PURE
688 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectStringVariable*, AsString)(THIS)
688 Операция — PURE
689 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectShaderResourceVariable*, AsShaderResource)(THIS)
689 Операция — PURE
690 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectRenderTargetViewVariable*, AsRenderTargetView)(THIS)
690 Операция — PURE
691 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectDepthStencilViewVariable*, AsDepthStencilView)(THIS)
691 Операция — PURE
692 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectConstantBuffer*, AsConstantBuffer)(THIS)
692 Операция — PURE
693 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectShaderVariable*, AsShader)(THIS)
693 Операция — PURE
694 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectBlendVariable*, AsBlend)(THIS)
694 Операция — PURE
695 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectDepthStencilVariable*, AsDepthStencil)(THIS)
695 Операция — PURE
696 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectRasterizerVariable*, AsRasterizer)(THIS)
696 Операция — PURE
697 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectSamplerVariable*, AsSampler)(THIS)
697 Операция — PURE
699 Фрагмент с неоднозначным синтаксисом — STDMETHOD(SetRawValue)(THIS_ _In_reads_bytes_(ByteCount) void *pData, UINT Offset, UINT ByteCount)
699 Операция — PURE
700 Фрагмент с неоднозначным синтаксисом — STDMETHOD(GetRawValue)(THIS_ _Out_writes_bytes_(ByteCount) void *pData, UINT Offset, UINT ByteCount)
700 Операция — PURE
702 Фрагмент с неоднозначным синтаксисом — STDMETHOD(SetResource)(THIS_ _In_opt_ ID3D10ShaderResourceView *pResource)
702 Операция — PURE
703 Фрагмент с неоднозначным синтаксисом — STDMETHOD(GetResource)(THIS_ _Out_ ID3D10ShaderResourceView **ppResource)
703 Операция — PURE
705 Фрагмент с неоднозначным синтаксисом — STDMETHOD(SetResourceArray)(THIS_ _In_reads_(Count) ID3D10ShaderResourceView **ppResources, UINT Offset, UINT Count)
705 Операция — PURE
706 Фрагмент с неоднозначным синтаксисом — STDMETHOD(GetResourceArray)(THIS_ _Out_writes_(Count) ID3D10ShaderResourceView **ppResources, UINT Offset, UINT Count)
706 Операция — PURE
```

<a id="sym-2059293"></a>

## DECLARE_INTERFACE_

Source/ThirdParty/Windows/DirectX/include/D3D10effect.h, строка 723 · function

```
DECLARE_INTERFACE_(ID3D10EffectRenderTargetViewVariable,ID3D10EffectVariable)
```

AST с фрагментами · строки 723–762

```
725 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(BOOL, IsValid)(THIS)
725 Операция — PURE
726 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectType*, GetType)(THIS)
726 Операция — PURE
727 Фрагмент с неоднозначным синтаксисом — STDMETHOD(GetDesc)(THIS_ _Out_ D3D10_EFFECT_VARIABLE_DESC *pDesc)
727 Операция — PURE
729 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectVariable*, GetAnnotationByIndex)(THIS_ UINT Index)
729 Операция — PURE
730 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectVariable*, GetAnnotationByName)(THIS_ LPCSTR Name)
730 Операция — PURE
732 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectVariable*, GetMemberByIndex)(THIS_ UINT Index)
732 Операция — PURE
733 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectVariable*, GetMemberByName)(THIS_ LPCSTR Name)
733 Операция — PURE
734 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectVariable*, GetMemberBySemantic)(THIS_ LPCSTR Semantic)
734 Операция — PURE
736 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectVariable*, GetElement)(THIS_ UINT Index)
736 Операция — PURE
738 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectConstantBuffer*, GetParentConstantBuffer)(THIS)
738 Операция — PURE
740 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectScalarVariable*, AsScalar)(THIS)
740 Операция — PURE
741 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectVectorVariable*, AsVector)(THIS)
741 Операция — PURE
742 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectMatrixVariable*, AsMatrix)(THIS)
742 Операция — PURE
743 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectStringVariable*, AsString)(THIS)
743 Операция — PURE
744 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectShaderResourceVariable*, AsShaderResource)(THIS)
744 Операция — PURE
745 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectRenderTargetViewVariable*, AsRenderTargetView)(THIS)
745 Операция — PURE
746 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectDepthStencilViewVariable*, AsDepthStencilView)(THIS)
746 Операция — PURE
747 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectConstantBuffer*, AsConstantBuffer)(THIS)
747 Операция — PURE
748 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectShaderVariable*, AsShader)(THIS)
748 Операция — PURE
749 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectBlendVariable*, AsBlend)(THIS)
749 Операция — PURE
750 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectDepthStencilVariable*, AsDepthStencil)(THIS)
750 Операция — PURE
751 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectRasterizerVariable*, AsRasterizer)(THIS)
751 Операция — PURE
752 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectSamplerVariable*, AsSampler)(THIS)
752 Операция — PURE
754 Фрагмент с неоднозначным синтаксисом — STDMETHOD(SetRawValue)(THIS_ _In_reads_bytes_(ByteCount) void *pData, UINT Offset, UINT ByteCount)
754 Операция — PURE
755 Фрагмент с неоднозначным синтаксисом — STDMETHOD(GetRawValue)(THIS_ _Out_writes_bytes_(ByteCount) void *pData, UINT Offset, UINT ByteCount)
755 Операция — PURE
757 Фрагмент с неоднозначным синтаксисом — STDMETHOD(SetRenderTarget)(THIS_ _In_opt_ ID3D10RenderTargetView *pResource)
757 Операция — PURE
758 Фрагмент с неоднозначным синтаксисом — STDMETHOD(GetRenderTarget)(THIS_ _Out_ ID3D10RenderTargetView **ppResource)
758 Операция — PURE
760 Фрагмент с неоднозначным синтаксисом — STDMETHOD(SetRenderTargetArray)(THIS_ _In_reads_(Count) ID3D10RenderTargetView **ppResources, UINT Offset, UINT Count)
760 Операция — PURE
761 Фрагмент с неоднозначным синтаксисом — STDMETHOD(GetRenderTargetArray)(THIS_ _Out_writes_(Count) ID3D10RenderTargetView **ppResources, UINT Offset, UINT Count)
761 Операция — PURE
```

<a id="sym-2059294"></a>

## DECLARE_INTERFACE_

Source/ThirdParty/Windows/DirectX/include/D3D10effect.h, строка 778 · function

```
DECLARE_INTERFACE_(ID3D10EffectDepthStencilViewVariable,ID3D10EffectVariable)
```

AST с фрагментами · строки 778–817

```
780 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(BOOL, IsValid)(THIS)
780 Операция — PURE
781 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectType*, GetType)(THIS)
781 Операция — PURE
782 Фрагмент с неоднозначным синтаксисом — STDMETHOD(GetDesc)(THIS_ _Out_ D3D10_EFFECT_VARIABLE_DESC *pDesc)
782 Операция — PURE
784 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectVariable*, GetAnnotationByIndex)(THIS_ UINT Index)
784 Операция — PURE
785 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectVariable*, GetAnnotationByName)(THIS_ LPCSTR Name)
785 Операция — PURE
787 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectVariable*, GetMemberByIndex)(THIS_ UINT Index)
787 Операция — PURE
788 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectVariable*, GetMemberByName)(THIS_ LPCSTR Name)
788 Операция — PURE
789 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectVariable*, GetMemberBySemantic)(THIS_ LPCSTR Semantic)
789 Операция — PURE
791 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectVariable*, GetElement)(THIS_ UINT Index)
791 Операция — PURE
793 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectConstantBuffer*, GetParentConstantBuffer)(THIS)
793 Операция — PURE
795 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectScalarVariable*, AsScalar)(THIS)
795 Операция — PURE
796 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectVectorVariable*, AsVector)(THIS)
796 Операция — PURE
797 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectMatrixVariable*, AsMatrix)(THIS)
797 Операция — PURE
798 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectStringVariable*, AsString)(THIS)
798 Операция — PURE
799 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectShaderResourceVariable*, AsShaderResource)(THIS)
799 Операция — PURE
800 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectRenderTargetViewVariable*, AsRenderTargetView)(THIS)
800 Операция — PURE
801 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectDepthStencilViewVariable*, AsDepthStencilView)(THIS)
801 Операция — PURE
802 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectConstantBuffer*, AsConstantBuffer)(THIS)
802 Операция — PURE
803 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectShaderVariable*, AsShader)(THIS)
803 Операция — PURE
804 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectBlendVariable*, AsBlend)(THIS)
804 Операция — PURE
805 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectDepthStencilVariable*, AsDepthStencil)(THIS)
805 Операция — PURE
806 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectRasterizerVariable*, AsRasterizer)(THIS)
806 Операция — PURE
807 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectSamplerVariable*, AsSampler)(THIS)
807 Операция — PURE
809 Фрагмент с неоднозначным синтаксисом — STDMETHOD(SetRawValue)(THIS_ _In_reads_bytes_(ByteCount) void *pData, UINT Offset, UINT ByteCount)
809 Операция — PURE
810 Фрагмент с неоднозначным синтаксисом — STDMETHOD(GetRawValue)(THIS_ _Out_writes_bytes_(ByteCount) void *pData, UINT Offset, UINT ByteCount)
810 Операция — PURE
812 Фрагмент с неоднозначным синтаксисом — STDMETHOD(SetDepthStencil)(THIS_ _In_opt_ ID3D10DepthStencilView *pResource)
812 Операция — PURE
813 Фрагмент с неоднозначным синтаксисом — STDMETHOD(GetDepthStencil)(THIS_ _Out_ ID3D10DepthStencilView **ppResource)
813 Операция — PURE
815 Фрагмент с неоднозначным синтаксисом — STDMETHOD(SetDepthStencilArray)(THIS_ _In_reads_(Count) ID3D10DepthStencilView **ppResources, UINT Offset, UINT Count)
815 Операция — PURE
816 Фрагмент с неоднозначным синтаксисом — STDMETHOD(GetDepthStencilArray)(THIS_ _Out_writes_(Count) ID3D10DepthStencilView **ppResources, UINT Offset, UINT Count)
816 Операция — PURE
```

<a id="sym-2059295"></a>

## DECLARE_INTERFACE_

Source/ThirdParty/Windows/DirectX/include/D3D10effect.h, строка 833 · function

```
DECLARE_INTERFACE_(ID3D10EffectConstantBuffer,ID3D10EffectVariable)
```

AST с фрагментами · строки 833–871

```
835 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectType*, GetType)(THIS)
835 Операция — PURE
836 Фрагмент с неоднозначным синтаксисом — STDMETHOD(GetDesc)(THIS_ _Out_ D3D10_EFFECT_VARIABLE_DESC *pDesc)
836 Операция — PURE
838 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectVariable*, GetAnnotationByIndex)(THIS_ UINT Index)
838 Операция — PURE
839 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectVariable*, GetAnnotationByName)(THIS_ LPCSTR Name)
839 Операция — PURE
841 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectVariable*, GetMemberByIndex)(THIS_ UINT Index)
841 Операция — PURE
842 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectVariable*, GetMemberByName)(THIS_ LPCSTR Name)
842 Операция — PURE
843 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectVariable*, GetMemberBySemantic)(THIS_ LPCSTR Semantic)
843 Операция — PURE
845 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectVariable*, GetElement)(THIS_ UINT Index)
845 Операция — PURE
847 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectConstantBuffer*, GetParentConstantBuffer)(THIS)
847 Операция — PURE
849 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectScalarVariable*, AsScalar)(THIS)
849 Операция — PURE
850 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectVectorVariable*, AsVector)(THIS)
850 Операция — PURE
851 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectMatrixVariable*, AsMatrix)(THIS)
851 Операция — PURE
852 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectStringVariable*, AsString)(THIS)
852 Операция — PURE
853 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectShaderResourceVariable*, AsShaderResource)(THIS)
853 Операция — PURE
854 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectRenderTargetViewVariable*, AsRenderTargetView)(THIS)
854 Операция — PURE
855 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectDepthStencilViewVariable*, AsDepthStencilView)(THIS)
855 Операция — PURE
856 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectConstantBuffer*, AsConstantBuffer)(THIS)
856 Операция — PURE
857 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectShaderVariable*, AsShader)(THIS)
857 Операция — PURE
858 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectBlendVariable*, AsBlend)(THIS)
858 Операция — PURE
859 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectDepthStencilVariable*, AsDepthStencil)(THIS)
859 Операция — PURE
860 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectRasterizerVariable*, AsRasterizer)(THIS)
860 Операция — PURE
861 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectSamplerVariable*, AsSampler)(THIS)
861 Операция — PURE
863 Фрагмент с неоднозначным синтаксисом — STDMETHOD(SetRawValue)(THIS_ _In_reads_bytes_(ByteCount) void *pData, UINT Offset, UINT ByteCount)
863 Операция — PURE
864 Фрагмент с неоднозначным синтаксисом — STDMETHOD(GetRawValue)(THIS_ _Out_writes_bytes_(ByteCount) void *pData, UINT Offset, UINT ByteCount)
864 Операция — PURE
866 Фрагмент с неоднозначным синтаксисом — STDMETHOD(SetConstantBuffer)(THIS_ _In_opt_ ID3D10Buffer *pConstantBuffer)
866 Операция — PURE
867 Фрагмент с неоднозначным синтаксисом — STDMETHOD(GetConstantBuffer)(THIS_ _Out_ ID3D10Buffer **ppConstantBuffer)
867 Операция — PURE
869 Фрагмент с неоднозначным синтаксисом — STDMETHOD(SetTextureBuffer)(THIS_ _In_opt_ ID3D10ShaderResourceView *pTextureBuffer)
869 Операция — PURE
870 Фрагмент с неоднозначным синтаксисом — STDMETHOD(GetTextureBuffer)(THIS_ _Out_ ID3D10ShaderResourceView **ppTextureBuffer)
870 Операция — PURE
```

<a id="sym-2059296"></a>

## DECLARE_INTERFACE_

Source/ThirdParty/Windows/DirectX/include/D3D10effect.h, строка 913 · function

```
DECLARE_INTERFACE_(ID3D10EffectShaderVariable,ID3D10EffectVariable)
```

AST с фрагментами · строки 913–954

```
915 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectType*, GetType)(THIS)
915 Операция — PURE
916 Фрагмент с неоднозначным синтаксисом — STDMETHOD(GetDesc)(THIS_ _Out_ D3D10_EFFECT_VARIABLE_DESC *pDesc)
916 Операция — PURE
918 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectVariable*, GetAnnotationByIndex)(THIS_ UINT Index)
918 Операция — PURE
919 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectVariable*, GetAnnotationByName)(THIS_ LPCSTR Name)
919 Операция — PURE
921 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectVariable*, GetMemberByIndex)(THIS_ UINT Index)
921 Операция — PURE
922 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectVariable*, GetMemberByName)(THIS_ LPCSTR Name)
922 Операция — PURE
923 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectVariable*, GetMemberBySemantic)(THIS_ LPCSTR Semantic)
923 Операция — PURE
925 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectVariable*, GetElement)(THIS_ UINT Index)
925 Операция — PURE
927 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectConstantBuffer*, GetParentConstantBuffer)(THIS)
927 Операция — PURE
929 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectScalarVariable*, AsScalar)(THIS)
929 Операция — PURE
930 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectVectorVariable*, AsVector)(THIS)
930 Операция — PURE
931 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectMatrixVariable*, AsMatrix)(THIS)
931 Операция — PURE
932 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectStringVariable*, AsString)(THIS)
932 Операция — PURE
933 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectShaderResourceVariable*, AsShaderResource)(THIS)
933 Операция — PURE
934 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectRenderTargetViewVariable*, AsRenderTargetView)(THIS)
934 Операция — PURE
935 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectDepthStencilViewVariable*, AsDepthStencilView)(THIS)
935 Операция — PURE
936 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectConstantBuffer*, AsConstantBuffer)(THIS)
936 Операция — PURE
937 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectShaderVariable*, AsShader)(THIS)
937 Операция — PURE
938 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectBlendVariable*, AsBlend)(THIS)
938 Операция — PURE
939 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectDepthStencilVariable*, AsDepthStencil)(THIS)
939 Операция — PURE
940 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectRasterizerVariable*, AsRasterizer)(THIS)
940 Операция — PURE
941 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectSamplerVariable*, AsSampler)(THIS)
941 Операция — PURE
943 Фрагмент с неоднозначным синтаксисом — STDMETHOD(SetRawValue)(THIS_ _In_reads_bytes_(ByteCount) void *pData, UINT Offset, UINT ByteCount)
943 Операция — PURE
944 Фрагмент с неоднозначным синтаксисом — STDMETHOD(GetRawValue)(THIS_ _Out_writes_bytes_(ByteCount) void *pData, UINT Offset, UINT ByteCount)
944 Операция — PURE
946 Фрагмент с неоднозначным синтаксисом — STDMETHOD(GetShaderDesc)(THIS_ UINT ShaderIndex, _Out_ D3D10_EFFECT_SHADER_DESC *pDesc)
946 Операция — PURE
948 Фрагмент с неоднозначным синтаксисом — STDMETHOD(GetVertexShader)(THIS_ UINT ShaderIndex, _Out_ ID3D10VertexShader **ppVS)
948 Операция — PURE
949 Фрагмент с неоднозначным синтаксисом — STDMETHOD(GetGeometryShader)(THIS_ UINT ShaderIndex, _Out_ ID3D10GeometryShader **ppGS)
949 Операция — PURE
950 Фрагмент с неоднозначным синтаксисом — STDMETHOD(GetPixelShader)(THIS_ UINT ShaderIndex, _Out_ ID3D10PixelShader **ppPS)
950 Операция — PURE
952 Фрагмент с неоднозначным синтаксисом — STDMETHOD(GetInputSignatureElementDesc)(THIS_ UINT ShaderIndex, UINT Element, _Out_ D3D10_SIGNATURE_PARAMETER_DESC *pDesc)
952 Операция — PURE
953 Фрагмент с неоднозначным синтаксисом — STDMETHOD(GetOutputSignatureElementDesc)(THIS_ UINT ShaderIndex, UINT Element, _Out_ D3D10_SIGNATURE_PARAMETER_DESC *pDesc)
953 Операция — PURE
```

<a id="sym-2059297"></a>

## DECLARE_INTERFACE_

Source/ThirdParty/Windows/DirectX/include/D3D10effect.h, строка 970 · function

```
DECLARE_INTERFACE_(ID3D10EffectBlendVariable,ID3D10EffectVariable)
```

AST с фрагментами · строки 970–1005

```
972 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectType*, GetType)(THIS)
972 Операция — PURE
973 Фрагмент с неоднозначным синтаксисом — STDMETHOD(GetDesc)(THIS_ _Out_ D3D10_EFFECT_VARIABLE_DESC *pDesc)
973 Операция — PURE
975 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectVariable*, GetAnnotationByIndex)(THIS_ UINT Index)
975 Операция — PURE
976 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectVariable*, GetAnnotationByName)(THIS_ LPCSTR Name)
976 Операция — PURE
978 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectVariable*, GetMemberByIndex)(THIS_ UINT Index)
978 Операция — PURE
979 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectVariable*, GetMemberByName)(THIS_ LPCSTR Name)
979 Операция — PURE
980 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectVariable*, GetMemberBySemantic)(THIS_ LPCSTR Semantic)
980 Операция — PURE
982 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectVariable*, GetElement)(THIS_ UINT Index)
982 Операция — PURE
984 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectConstantBuffer*, GetParentConstantBuffer)(THIS)
984 Операция — PURE
986 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectScalarVariable*, AsScalar)(THIS)
986 Операция — PURE
987 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectVectorVariable*, AsVector)(THIS)
987 Операция — PURE
988 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectMatrixVariable*, AsMatrix)(THIS)
988 Операция — PURE
989 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectStringVariable*, AsString)(THIS)
989 Операция — PURE
990 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectShaderResourceVariable*, AsShaderResource)(THIS)
990 Операция — PURE
991 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectRenderTargetViewVariable*, AsRenderTargetView)(THIS)
991 Операция — PURE
992 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectDepthStencilViewVariable*, AsDepthStencilView)(THIS)
992 Операция — PURE
993 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectConstantBuffer*, AsConstantBuffer)(THIS)
993 Операция — PURE
994 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectShaderVariable*, AsShader)(THIS)
994 Операция — PURE
995 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectBlendVariable*, AsBlend)(THIS)
995 Операция — PURE
996 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectDepthStencilVariable*, AsDepthStencil)(THIS)
996 Операция — PURE
997 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectRasterizerVariable*, AsRasterizer)(THIS)
997 Операция — PURE
998 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectSamplerVariable*, AsSampler)(THIS)
998 Операция — PURE
1000 Фрагмент с неоднозначным синтаксисом — STDMETHOD(SetRawValue)(THIS_ _In_reads_bytes_(ByteCount) void *pData, UINT Offset, UINT ByteCount)
1000 Операция — PURE
1001 Фрагмент с неоднозначным синтаксисом — STDMETHOD(GetRawValue)(THIS_ _Out_writes_bytes_(ByteCount) void *pData, UINT Offset, UINT ByteCount)
1001 Операция — PURE
1003 Фрагмент с неоднозначным синтаксисом — STDMETHOD(GetBlendState)(THIS_ UINT Index, ID3D10BlendState **ppBlendState)
1003 Операция — PURE
1004 Фрагмент с неоднозначным синтаксисом — STDMETHOD(GetBackingStore)(THIS_ UINT Index, D3D10_BLEND_DESC *pBlendDesc)
1004 Операция — PURE
```

<a id="sym-2059298"></a>

## DECLARE_INTERFACE_

Source/ThirdParty/Windows/DirectX/include/D3D10effect.h, строка 1021 · function

```
DECLARE_INTERFACE_(ID3D10EffectDepthStencilVariable,ID3D10EffectVariable)
```

AST с фрагментами · строки 1021–1056

```
1023 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectType*, GetType)(THIS)
1023 Операция — PURE
1024 Фрагмент с неоднозначным синтаксисом — STDMETHOD(GetDesc)(THIS_ _Out_ D3D10_EFFECT_VARIABLE_DESC *pDesc)
1024 Операция — PURE
1026 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectVariable*, GetAnnotationByIndex)(THIS_ UINT Index)
1026 Операция — PURE
1027 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectVariable*, GetAnnotationByName)(THIS_ LPCSTR Name)
1027 Операция — PURE
1029 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectVariable*, GetMemberByIndex)(THIS_ UINT Index)
1029 Операция — PURE
1030 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectVariable*, GetMemberByName)(THIS_ LPCSTR Name)
1030 Операция — PURE
1031 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectVariable*, GetMemberBySemantic)(THIS_ LPCSTR Semantic)
1031 Операция — PURE
1033 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectVariable*, GetElement)(THIS_ UINT Index)
1033 Операция — PURE
1035 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectConstantBuffer*, GetParentConstantBuffer)(THIS)
1035 Операция — PURE
1037 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectScalarVariable*, AsScalar)(THIS)
1037 Операция — PURE
1038 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectVectorVariable*, AsVector)(THIS)
1038 Операция — PURE
1039 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectMatrixVariable*, AsMatrix)(THIS)
1039 Операция — PURE
1040 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectStringVariable*, AsString)(THIS)
1040 Операция — PURE
1041 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectShaderResourceVariable*, AsShaderResource)(THIS)
1041 Операция — PURE
1042 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectRenderTargetViewVariable*, AsRenderTargetView)(THIS)
1042 Операция — PURE
1043 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectDepthStencilViewVariable*, AsDepthStencilView)(THIS)
1043 Операция — PURE
1044 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectConstantBuffer*, AsConstantBuffer)(THIS)
1044 Операция — PURE
1045 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectShaderVariable*, AsShader)(THIS)
1045 Операция — PURE
1046 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectBlendVariable*, AsBlend)(THIS)
1046 Операция — PURE
1047 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectDepthStencilVariable*, AsDepthStencil)(THIS)
1047 Операция — PURE
1048 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectRasterizerVariable*, AsRasterizer)(THIS)
1048 Операция — PURE
1049 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectSamplerVariable*, AsSampler)(THIS)
1049 Операция — PURE
1051 Фрагмент с неоднозначным синтаксисом — STDMETHOD(SetRawValue)(THIS_ _In_reads_bytes_(ByteCount) void *pData, UINT Offset, UINT ByteCount)
1051 Операция — PURE
1052 Фрагмент с неоднозначным синтаксисом — STDMETHOD(GetRawValue)(THIS_ _Out_writes_bytes_(ByteCount) void *pData, UINT Offset, UINT ByteCount)
1052 Операция — PURE
1054 Фрагмент с неоднозначным синтаксисом — STDMETHOD(GetDepthStencilState)(THIS_ UINT Index, _Out_ ID3D10DepthStencilState **ppDepthStencilState)
1054 Операция — PURE
1055 Фрагмент с неоднозначным синтаксисом — STDMETHOD(GetBackingStore)(THIS_ UINT Index, _Out_ D3D10_DEPTH_STENCIL_DESC *pDepthStencilDesc)
1055 Операция — PURE
```

<a id="sym-2059299"></a>

## DECLARE_INTERFACE_

Source/ThirdParty/Windows/DirectX/include/D3D10effect.h, строка 1072 · function

```
DECLARE_INTERFACE_(ID3D10EffectRasterizerVariable,ID3D10EffectVariable)
```

AST с фрагментами · строки 1072–1107

```
1074 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectType*, GetType)(THIS)
1074 Операция — PURE
1075 Фрагмент с неоднозначным синтаксисом — STDMETHOD(GetDesc)(THIS_ _Out_ D3D10_EFFECT_VARIABLE_DESC *pDesc)
1075 Операция — PURE
1077 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectVariable*, GetAnnotationByIndex)(THIS_ UINT Index)
1077 Операция — PURE
1078 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectVariable*, GetAnnotationByName)(THIS_ LPCSTR Name)
1078 Операция — PURE
1080 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectVariable*, GetMemberByIndex)(THIS_ UINT Index)
1080 Операция — PURE
1081 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectVariable*, GetMemberByName)(THIS_ LPCSTR Name)
1081 Операция — PURE
1082 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectVariable*, GetMemberBySemantic)(THIS_ LPCSTR Semantic)
1082 Операция — PURE
1084 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectVariable*, GetElement)(THIS_ UINT Index)
1084 Операция — PURE
1086 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectConstantBuffer*, GetParentConstantBuffer)(THIS)
1086 Операция — PURE
1088 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectScalarVariable*, AsScalar)(THIS)
1088 Операция — PURE
1089 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectVectorVariable*, AsVector)(THIS)
1089 Операция — PURE
1090 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectMatrixVariable*, AsMatrix)(THIS)
1090 Операция — PURE
1091 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectStringVariable*, AsString)(THIS)
1091 Операция — PURE
1092 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectShaderResourceVariable*, AsShaderResource)(THIS)
1092 Операция — PURE
1093 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectRenderTargetViewVariable*, AsRenderTargetView)(THIS)
1093 Операция — PURE
1094 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectDepthStencilViewVariable*, AsDepthStencilView)(THIS)
1094 Операция — PURE
1095 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectConstantBuffer*, AsConstantBuffer)(THIS)
1095 Операция — PURE
1096 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectShaderVariable*, AsShader)(THIS)
1096 Операция — PURE
1097 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectBlendVariable*, AsBlend)(THIS)
1097 Операция — PURE
1098 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectDepthStencilVariable*, AsDepthStencil)(THIS)
1098 Операция — PURE
1099 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectRasterizerVariable*, AsRasterizer)(THIS)
1099 Операция — PURE
1100 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectSamplerVariable*, AsSampler)(THIS)
1100 Операция — PURE
1102 Фрагмент с неоднозначным синтаксисом — STDMETHOD(SetRawValue)(THIS_ _In_reads_bytes_(ByteCount) void *pData, UINT Offset, UINT ByteCount)
1102 Операция — PURE
1103 Фрагмент с неоднозначным синтаксисом — STDMETHOD(GetRawValue)(THIS_ _Out_writes_bytes_(ByteCount) void *pData, UINT Offset, UINT ByteCount)
1103 Операция — PURE
1105 Фрагмент с неоднозначным синтаксисом — STDMETHOD(GetRasterizerState)(THIS_ UINT Index, _Out_ ID3D10RasterizerState **ppRasterizerState)
1105 Операция — PURE
1106 Фрагмент с неоднозначным синтаксисом — STDMETHOD(GetBackingStore)(THIS_ UINT Index, _Out_ D3D10_RASTERIZER_DESC *pRasterizerDesc)
1106 Операция — PURE
```

<a id="sym-2059300"></a>

## DECLARE_INTERFACE_

Source/ThirdParty/Windows/DirectX/include/D3D10effect.h, строка 1123 · function

```
DECLARE_INTERFACE_(ID3D10EffectSamplerVariable,ID3D10EffectVariable)
```

AST с фрагментами · строки 1123–1158

```
1125 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectType*, GetType)(THIS)
1125 Операция — PURE
1126 Фрагмент с неоднозначным синтаксисом — STDMETHOD(GetDesc)(THIS_ _Out_ D3D10_EFFECT_VARIABLE_DESC *pDesc)
1126 Операция — PURE
1128 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectVariable*, GetAnnotationByIndex)(THIS_ UINT Index)
1128 Операция — PURE
1129 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectVariable*, GetAnnotationByName)(THIS_ LPCSTR Name)
1129 Операция — PURE
1131 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectVariable*, GetMemberByIndex)(THIS_ UINT Index)
1131 Операция — PURE
1132 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectVariable*, GetMemberByName)(THIS_ LPCSTR Name)
1132 Операция — PURE
1133 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectVariable*, GetMemberBySemantic)(THIS_ LPCSTR Semantic)
1133 Операция — PURE
1135 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectVariable*, GetElement)(THIS_ UINT Index)
1135 Операция — PURE
1137 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectConstantBuffer*, GetParentConstantBuffer)(THIS)
1137 Операция — PURE
1139 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectScalarVariable*, AsScalar)(THIS)
1139 Операция — PURE
1140 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectVectorVariable*, AsVector)(THIS)
1140 Операция — PURE
1141 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectMatrixVariable*, AsMatrix)(THIS)
1141 Операция — PURE
1142 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectStringVariable*, AsString)(THIS)
1142 Операция — PURE
1143 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectShaderResourceVariable*, AsShaderResource)(THIS)
1143 Операция — PURE
1144 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectRenderTargetViewVariable*, AsRenderTargetView)(THIS)
1144 Операция — PURE
1145 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectDepthStencilViewVariable*, AsDepthStencilView)(THIS)
1145 Операция — PURE
1146 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectConstantBuffer*, AsConstantBuffer)(THIS)
1146 Операция — PURE
1147 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectShaderVariable*, AsShader)(THIS)
1147 Операция — PURE
1148 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectBlendVariable*, AsBlend)(THIS)
1148 Операция — PURE
1149 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectDepthStencilVariable*, AsDepthStencil)(THIS)
1149 Операция — PURE
1150 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectRasterizerVariable*, AsRasterizer)(THIS)
1150 Операция — PURE
1151 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectSamplerVariable*, AsSampler)(THIS)
1151 Операция — PURE
1153 Фрагмент с неоднозначным синтаксисом — STDMETHOD(SetRawValue)(THIS_ _In_reads_bytes_(ByteCount) void *pData, UINT Offset, UINT ByteCount)
1153 Операция — PURE
1154 Фрагмент с неоднозначным синтаксисом — STDMETHOD(GetRawValue)(THIS_ _Out_writes_bytes_(ByteCount) void *pData, UINT Offset, UINT ByteCount)
1154 Операция — PURE
1156 Фрагмент с неоднозначным синтаксисом — STDMETHOD(GetSampler)(THIS_ UINT Index, _Out_ ID3D10SamplerState **ppSampler)
1156 Операция — PURE
1157 Фрагмент с неоднозначным синтаксисом — STDMETHOD(GetBackingStore)(THIS_ UINT Index, _Out_ D3D10_SAMPLER_DESC *pSamplerDesc)
1157 Операция — PURE
```

<a id="sym-2059301"></a>

## DECLARE_INTERFACE

Source/ThirdParty/Windows/DirectX/include/D3D10effect.h, строка 1217 · function

```
DECLARE_INTERFACE(ID3D10EffectPass)
```

AST с фрагментами · строки 1217–1232

```
1219 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(BOOL, IsValid)(THIS)
1219 Операция — PURE
1220 Фрагмент с неоднозначным синтаксисом — STDMETHOD(GetDesc)(THIS_ D3D10_PASS_DESC *pDesc)
1220 Операция — PURE
1222 Фрагмент с неоднозначным синтаксисом — STDMETHOD(GetVertexShaderDesc)(THIS_ D3D10_PASS_SHADER_DESC *pDesc)
1222 Операция — PURE
1223 Фрагмент с неоднозначным синтаксисом — STDMETHOD(GetGeometryShaderDesc)(THIS_ D3D10_PASS_SHADER_DESC *pDesc)
1223 Операция — PURE
1224 Фрагмент с неоднозначным синтаксисом — STDMETHOD(GetPixelShaderDesc)(THIS_ D3D10_PASS_SHADER_DESC *pDesc)
1224 Операция — PURE
1226 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectVariable*, GetAnnotationByIndex)(THIS_ UINT Index)
1226 Операция — PURE
1227 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectVariable*, GetAnnotationByName)(THIS_ LPCSTR Name)
1227 Операция — PURE
1229 Фрагмент с неоднозначным синтаксисом — STDMETHOD(Apply)(THIS_ UINT Flags)
1229 Операция — PURE
1231 Фрагмент с неоднозначным синтаксисом — STDMETHOD(ComputeStateBlockMask)(THIS_ _Out_ D3D10_STATE_BLOCK_MASK *pStateBlockMask)
1231 Операция — PURE
```

<a id="sym-2059302"></a>

## DECLARE_INTERFACE

Source/ThirdParty/Windows/DirectX/include/D3D10effect.h, строка 1261 · function

```
DECLARE_INTERFACE(ID3D10EffectTechnique)
```

AST с фрагментами · строки 1261–1273

```
1263 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(BOOL, IsValid)(THIS)
1263 Операция — PURE
1264 Фрагмент с неоднозначным синтаксисом — STDMETHOD(GetDesc)(THIS_ D3D10_TECHNIQUE_DESC *pDesc)
1264 Операция — PURE
1266 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectVariable*, GetAnnotationByIndex)(THIS_ UINT Index)
1266 Операция — PURE
1267 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectVariable*, GetAnnotationByName)(THIS_ LPCSTR Name)
1267 Операция — PURE
1269 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectPass*, GetPassByIndex)(THIS_ UINT Index)
1269 Операция — PURE
1270 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectPass*, GetPassByName)(THIS_ LPCSTR Name)
1270 Операция — PURE
1272 Фрагмент с неоднозначным синтаксисом — STDMETHOD(ComputeStateBlockMask)(THIS_ _Out_ D3D10_STATE_BLOCK_MASK *pStateBlockMask)
1272 Операция — PURE
```

<a id="sym-2059303"></a>

## DECLARE_INTERFACE_

Source/ThirdParty/Windows/DirectX/include/D3D10effect.h, строка 1315 · function

```
DECLARE_INTERFACE_(ID3D10Effect,IUnknown)
```

AST с фрагментами · строки 1315–1344

```
1318 Фрагмент с неоднозначным синтаксисом — STDMETHOD(QueryInterface)(THIS_ REFIID iid, LPVOID *ppv)
1318 Операция — PURE
1319 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ULONG, AddRef)(THIS)
1319 Операция — PURE
1320 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ULONG, Release)(THIS)
1320 Операция — PURE
1322 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(BOOL, IsValid)(THIS)
1322 Операция — PURE
1323 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(BOOL, IsPool)(THIS)
1323 Операция — PURE
1326 Фрагмент с неоднозначным синтаксисом — STDMETHOD(GetDevice)(THIS_ _Out_ ID3D10Device** ppDevice)
1326 Операция — PURE
1329 Фрагмент с неоднозначным синтаксисом — STDMETHOD(GetDesc)(THIS_ _Out_ D3D10_EFFECT_DESC *pDesc)
1329 Операция — PURE
1331 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectConstantBuffer*, GetConstantBufferByIndex)(THIS_ UINT Index)
1331 Операция — PURE
1332 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectConstantBuffer*, GetConstantBufferByName)(THIS_ LPCSTR Name)
1332 Операция — PURE
1334 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectVariable*, GetVariableByIndex)(THIS_ UINT Index)
1334 Операция — PURE
1335 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectVariable*, GetVariableByName)(THIS_ LPCSTR Name)
1335 Операция — PURE
1336 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectVariable*, GetVariableBySemantic)(THIS_ LPCSTR Semantic)
1336 Операция — PURE
1338 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectTechnique*, GetTechniqueByIndex)(THIS_ UINT Index)
1338 Операция — PURE
1339 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10EffectTechnique*, GetTechniqueByName)(THIS_ LPCSTR Name)
1339 Операция — PURE
1341 Фрагмент с неоднозначным синтаксисом — STDMETHOD(Optimize)(THIS)
1341 Операция — PURE
1342 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(BOOL, IsOptimized)(THIS)
1342 Операция — PURE
```

<a id="sym-2059304"></a>

## DECLARE_INTERFACE_

Source/ThirdParty/Windows/DirectX/include/D3D10effect.h, строка 1360 · function

```
DECLARE_INTERFACE_(ID3D10EffectPool,IUnknown)
```

AST с фрагментами · строки 1360–1370

```
1363 Фрагмент с неоднозначным синтаксисом — STDMETHOD(QueryInterface)(THIS_ REFIID iid, LPVOID *ppv)
1363 Операция — PURE
1364 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ULONG, AddRef)(THIS)
1364 Операция — PURE
1365 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ULONG, Release)(THIS)
1365 Операция — PURE
1367 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10Effect*, AsEffect)(THIS)
1367 Операция — PURE
```

<a id="sym-2059305"></a>

## D3D10CompileEffectFromMemory

Source/ThirdParty/Windows/DirectX/include/D3D10effect.h, строка 1427 · prototype

```
HRESULT WINAPI D3D10CompileEffectFromMemory(_In_reads_bytes_ (DataLength)void * pData,SIZE_T DataLength,LPCSTR pSrcFileName,_In_opt_ CONST D3D10_SHADER_MACRO * pDefines,_In_opt_ ID3D10Include * pInclude,UINT HLSLFlags,UINT FXFlags,_Out_ ID3D10Blob ** ppCompiledEffect,_Out_opt_ ID3D10Blob ** ppErrors)
```

Реализация для этой записи пока не установлена.

<a id="sym-2059306"></a>

## D3D10CreateEffectFromMemory

Source/ThirdParty/Windows/DirectX/include/D3D10effect.h, строка 1431 · prototype

```
HRESULT WINAPI D3D10CreateEffectFromMemory(_In_reads_bytes_ (DataLength)void * pData,SIZE_T DataLength,UINT FXFlags,_In_ ID3D10Device * pDevice,_In_opt_ ID3D10EffectPool * pEffectPool,_Out_ ID3D10Effect ** ppEffect)
```

Реализация для этой записи пока не установлена.

<a id="sym-2059307"></a>

## D3D10CreateEffectPoolFromMemory

Source/ThirdParty/Windows/DirectX/include/D3D10effect.h, строка 1434 · prototype

```
HRESULT WINAPI D3D10CreateEffectPoolFromMemory(_In_reads_bytes_ (DataLength)void * pData,SIZE_T DataLength,UINT FXFlags,_In_ ID3D10Device * pDevice,_Out_ ID3D10EffectPool ** ppEffectPool)
```

Реализация для этой записи пока не установлена.

<a id="sym-2059308"></a>

## D3D10DisassembleEffect

Source/ThirdParty/Windows/DirectX/include/D3D10effect.h, строка 1452 · prototype

```
HRESULT WINAPI D3D10DisassembleEffect(_In_ ID3D10Effect * pEffect,BOOL EnableColorCode,_Out_ ID3D10Blob ** ppDisassembly)
```

Реализация для этой записи пока не установлена.

<a id="sym-2059309"></a>

## DECLARE_INTERFACE

Source/ThirdParty/Windows/DirectX/include/D3D10shader.h, строка 288 · function

```
DECLARE_INTERFACE(ID3D10ShaderReflectionType)
```

AST с фрагментами · строки 288–295

```
290 Фрагмент с неоднозначным синтаксисом — STDMETHOD(GetDesc)(THIS_ D3D10_SHADER_TYPE_DESC *pDesc)
290 Операция — PURE
292 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10ShaderReflectionType*, GetMemberTypeByIndex)(THIS_ UINT Index)
292 Операция — PURE
293 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10ShaderReflectionType*, GetMemberTypeByName)(THIS_ LPCSTR Name)
293 Операция — PURE
294 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(LPCSTR, GetMemberTypeName)(THIS_ UINT Index)
294 Операция — PURE
```

<a id="sym-2059310"></a>

## DECLARE_INTERFACE

Source/ThirdParty/Windows/DirectX/include/D3D10shader.h, строка 308 · function

```
DECLARE_INTERFACE(ID3D10ShaderReflectionVariable)
```

AST с фрагментами · строки 308–313

```
310 Фрагмент с неоднозначным синтаксисом — STDMETHOD(GetDesc)(THIS_ _Out_ D3D10_SHADER_VARIABLE_DESC *pDesc)
310 Операция — PURE
312 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10ShaderReflectionType*, GetType)(THIS)
312 Операция — PURE
```

<a id="sym-2059311"></a>

## DECLARE_INTERFACE

Source/ThirdParty/Windows/DirectX/include/D3D10shader.h, строка 326 · function

```
DECLARE_INTERFACE(ID3D10ShaderReflectionConstantBuffer)
```

AST с фрагментами · строки 326–332

```
328 Фрагмент с неоднозначным синтаксисом — STDMETHOD(GetDesc)(THIS_ _Out_ D3D10_SHADER_BUFFER_DESC *pDesc)
328 Операция — PURE
330 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10ShaderReflectionVariable*, GetVariableByIndex)(THIS_ UINT Index)
330 Операция — PURE
331 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10ShaderReflectionVariable*, GetVariableByName)(THIS_ LPCSTR Name)
331 Операция — PURE
```

<a id="sym-2059312"></a>

## DECLARE_INTERFACE_

Source/ThirdParty/Windows/DirectX/include/D3D10shader.h, строка 345 · function

```
DECLARE_INTERFACE_(ID3D10ShaderReflection,IUnknown)
```

AST с фрагментами · строки 345–361

```
347 Фрагмент с неоднозначным синтаксисом — STDMETHOD(QueryInterface)(THIS_ REFIID iid, LPVOID *ppv)
347 Операция — PURE
348 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ULONG, AddRef)(THIS)
348 Операция — PURE
349 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ULONG, Release)(THIS)
349 Операция — PURE
351 Фрагмент с неоднозначным синтаксисом — STDMETHOD(GetDesc)(THIS_ _Out_ D3D10_SHADER_DESC *pDesc)
351 Операция — PURE
353 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10ShaderReflectionConstantBuffer*, GetConstantBufferByIndex)(THIS_ UINT Index)
353 Операция — PURE
354 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D10ShaderReflectionConstantBuffer*, GetConstantBufferByName)(THIS_ LPCSTR Name)
354 Операция — PURE
356 Фрагмент с неоднозначным синтаксисом — STDMETHOD(GetResourceBindingDesc)(THIS_ UINT ResourceIndex, _Out_ D3D10_SHADER_INPUT_BIND_DESC *pDesc)
356 Операция — PURE
358 Фрагмент с неоднозначным синтаксисом — STDMETHOD(GetInputParameterDesc)(THIS_ UINT ParameterIndex, _Out_ D3D10_SIGNATURE_PARAMETER_DESC *pDesc)
358 Операция — PURE
359 Фрагмент с неоднозначным синтаксисом — STDMETHOD(GetOutputParameterDesc)(THIS_ UINT ParameterIndex, _Out_ D3D10_SIGNATURE_PARAMETER_DESC *pDesc)
359 Операция — PURE
```

<a id="sym-2059313"></a>

## D3D10CompileShader

Source/ThirdParty/Windows/DirectX/include/D3D10shader.h, строка 410 · prototype

```
HRESULT WINAPI D3D10CompileShader(_In_reads_bytes_ (SrcDataSize)LPCSTR pSrcData,SIZE_T SrcDataSize,_In_opt_ LPCSTR pFileName,_In_opt_ CONST D3D10_SHADER_MACRO * pDefines,_In_opt_ LPD3D10INCLUDE pInclude,LPCSTR pFunctionName,LPCSTR pProfile,UINT Flags,_Out_ ID3D10Blob ** ppShader,_Out_opt_ ID3D10Blob ** ppErrorMsgs)
```

Реализация для этой записи пока не установлена.

<a id="sym-2059314"></a>

## D3D10DisassembleShader

Source/ThirdParty/Windows/DirectX/include/D3D10shader.h, строка 431 · prototype

```
HRESULT WINAPI D3D10DisassembleShader(_In_reads_bytes_ (BytecodeLength)CONST void * pShader,SIZE_T BytecodeLength,BOOL EnableColorCode,_In_opt_ LPCSTR pComments,_Out_ ID3D10Blob ** ppDisassembly)
```

Реализация для этой записи пока не установлена.

<a id="sym-2059315"></a>

## D3D10GetPixelShaderProfile

Source/ThirdParty/Windows/DirectX/include/D3D10shader.h, строка 444 · prototype

```
LPCSTR WINAPI D3D10GetPixelShaderProfile(_In_ ID3D10Device * pDevice)
```

Реализация для этой записи пока не установлена.

<a id="sym-2059316"></a>

## D3D10GetVertexShaderProfile

Source/ThirdParty/Windows/DirectX/include/D3D10shader.h, строка 446 · prototype

```
LPCSTR WINAPI D3D10GetVertexShaderProfile(_In_ ID3D10Device * pDevice)
```

Реализация для этой записи пока не установлена.

<a id="sym-2059317"></a>

## D3D10GetGeometryShaderProfile

Source/ThirdParty/Windows/DirectX/include/D3D10shader.h, строка 448 · prototype

```
LPCSTR WINAPI D3D10GetGeometryShaderProfile(_In_ ID3D10Device * pDevice)
```

Реализация для этой записи пока не установлена.

<a id="sym-2059318"></a>

## D3D10ReflectShader

Source/ThirdParty/Windows/DirectX/include/D3D10shader.h, строка 468 · prototype

```
HRESULT WINAPI D3D10ReflectShader(_In_reads_bytes_ (BytecodeLength)CONST void * pShaderBytecode,SIZE_T BytecodeLength,_Out_ ID3D10ShaderReflection ** ppReflector)
```

Реализация для этой записи пока не установлена.

<a id="sym-2059319"></a>

## D3D10PreprocessShader

Source/ThirdParty/Windows/DirectX/include/D3D10shader.h, строка 498 · prototype

```
HRESULT WINAPI D3D10PreprocessShader(_In_reads_bytes_ (SrcDataSize)LPCSTR pSrcData,SIZE_T SrcDataSize,_In_opt_ LPCSTR pFileName,_In_opt_ CONST D3D10_SHADER_MACRO * pDefines,_In_opt_ LPD3D10INCLUDE pInclude,_Out_ ID3D10Blob ** ppShaderText,_Out_opt_ ID3D10Blob ** ppErrorMsgs)
```

Реализация для этой записи пока не установлена.

<a id="sym-2059320"></a>

## D3D10GetInputSignatureBlob

Source/ThirdParty/Windows/DirectX/include/D3D10shader.h, строка 530 · prototype

```
HRESULT WINAPI D3D10GetInputSignatureBlob(_In_reads_bytes_ (BytecodeLength)CONST void * pShaderBytecode,SIZE_T BytecodeLength,_Out_ ID3D10Blob ** ppSignatureBlob)
```

Реализация для этой записи пока не установлена.

<a id="sym-2059321"></a>

## D3D10GetOutputSignatureBlob

Source/ThirdParty/Windows/DirectX/include/D3D10shader.h, строка 531 · prototype

```
HRESULT WINAPI D3D10GetOutputSignatureBlob(_In_reads_bytes_ (BytecodeLength)CONST void * pShaderBytecode,SIZE_T BytecodeLength,_Out_ ID3D10Blob ** ppSignatureBlob)
```

Реализация для этой записи пока не установлена.

<a id="sym-2059322"></a>

## D3D10GetInputAndOutputSignatureBlob

Source/ThirdParty/Windows/DirectX/include/D3D10shader.h, строка 532 · prototype

```
HRESULT WINAPI D3D10GetInputAndOutputSignatureBlob(_In_reads_bytes_ (BytecodeLength)CONST void * pShaderBytecode,SIZE_T BytecodeLength,_Out_ ID3D10Blob ** ppSignatureBlob)
```

Реализация для этой записи пока не установлена.

<a id="sym-2059323"></a>

## D3D10GetShaderDebugInfo

Source/ThirdParty/Windows/DirectX/include/D3D10shader.h, строка 550 · prototype

```
HRESULT WINAPI D3D10GetShaderDebugInfo(_In_reads_bytes_ (BytecodeLength)CONST void * pShaderBytecode,SIZE_T BytecodeLength,_Out_ ID3D10Blob ** ppDebugInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-2059324"></a>

## operator ==

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 1132 · function

```
bool operator ==(const D3D11_VIEWPORT & l,const D3D11_VIEWPORT & r)
```

AST · строки 1132–1136

```
1134 Возвращает l.TopLeftX == r.TopLeftX && l.TopLeftY == r.TopLeftY && l.Width == r.Width && l.Height == r.Height && l.MinDepth == r.MinDepth && l.MaxDepth == r.MaxDepth
```

<a id="sym-2059325"></a>

## operator !=

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 1137 · function

```
bool operator !=(const D3D11_VIEWPORT & l,const D3D11_VIEWPORT & r)
```

AST · строки 1137–1138

```
1138 Возвращает !( l == r )
```

<a id="sym-2059326"></a>

## CD3D11_RECT::CD3D11_RECT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 1296 · prototype

```
CD3D11_RECT::CD3D11_RECT()
```

Явное объявление · строки 1296–1296

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2059327"></a>

## CD3D11_RECT::CD3D11_RECT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 1297 · function

```
CD3D11_RECT::CD3D11_RECT(const D3D11_RECT & o)
```

AST · строки 1297–1299

```
1297 Инициализирует — : D3D11_RECT( o )
1299 Пустое тело функции.
```

<a id="sym-2059328"></a>

## CD3D11_RECT::CD3D11_RECT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 1300 · function

```
CD3D11_RECT::CD3D11_RECT(LONG Left,LONG Top,LONG Right,LONG Bottom)
```

AST · строки 1300–1310

```
1306 Записывает в left значение Left
1307 Записывает в top значение Top
1308 Записывает в right значение Right
1309 Записывает в bottom значение Bottom
```

<a id="sym-2059329"></a>

## CD3D11_RECT::~CD3D11_RECT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 1311 · function

```
CD3D11_RECT::~CD3D11_RECT()
```

AST · строки 1311–1311

```
1311 Пустое тело функции.
```

<a id="sym-2059330"></a>

## operator ==

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 1313 · function

```
bool operator ==(const D3D11_RECT & l,const D3D11_RECT & r)
```

AST · строки 1313–1317

```
1315 Возвращает l.left == r.left && l.top == r.top && l.right == r.right && l.bottom == r.bottom
```

<a id="sym-2059331"></a>

## operator !=

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 1318 · function

```
bool operator !=(const D3D11_RECT & l,const D3D11_RECT & r)
```

AST · строки 1318–1319

```
1319 Возвращает !( l == r )
```

<a id="sym-2059332"></a>

## CD3D11_BOX::CD3D11_BOX

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 1336 · prototype

```
CD3D11_BOX::CD3D11_BOX()
```

Явное объявление · строки 1336–1336

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2059333"></a>

## CD3D11_BOX::CD3D11_BOX

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 1337 · function

```
CD3D11_BOX::CD3D11_BOX(const D3D11_BOX & o)
```

AST · строки 1337–1339

```
1337 Инициализирует — : D3D11_BOX( o )
1339 Пустое тело функции.
```

<a id="sym-2059334"></a>

## CD3D11_BOX::CD3D11_BOX

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 1340 · function

```
CD3D11_BOX::CD3D11_BOX(LONG Left,LONG Top,LONG Front,LONG Right,LONG Bottom,LONG Back)
```

AST · строки 1340–1354

```
1348 Записывает в left значение Left
1349 Записывает в top значение Top
1350 Записывает в front значение Front
1351 Записывает в right значение Right
1352 Записывает в bottom значение Bottom
1353 Записывает в back значение Back
```

<a id="sym-2059335"></a>

## CD3D11_BOX::~CD3D11_BOX

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 1355 · function

```
CD3D11_BOX::~CD3D11_BOX()
```

AST · строки 1355–1355

```
1355 Пустое тело функции.
```

<a id="sym-2059336"></a>

## operator ==

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 1357 · function

```
bool operator ==(const D3D11_BOX & l,const D3D11_BOX & r)
```

AST · строки 1357–1361

```
1359 Возвращает l.left == r.left && l.top == r.top && l.front == r.front && l.right == r.right && l.bottom == r.bottom && l.back == r.back
```

<a id="sym-2059337"></a>

## operator !=

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 1362 · function

```
bool operator !=(const D3D11_BOX & l,const D3D11_BOX & r)
```

AST · строки 1362–1363

```
1363 Возвращает !( l == r )
```

<a id="sym-2059338"></a>

## GetPrivateData

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 1392 · prototype

```
HRESULT STDMETHODCALLTYPE GetPrivateData(_In_ REFGUID guid,_Inout_ UINT * pDataSize,_Out_writes_bytes_opt_ (* pDataSize)void * pData)
```

Явное объявление · строки 1392–1392

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059339"></a>

## SetPrivateData

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 1400 · prototype

```
HRESULT STDMETHODCALLTYPE SetPrivateData(_In_ REFGUID guid,_In_ UINT DataSize,_In_reads_bytes_opt_ (DataSize)const void * pData)
```

Явное объявление · строки 1400–1400

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059340"></a>

## SetPrivateDataInterface

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 1408 · prototype

```
HRESULT STDMETHODCALLTYPE SetPrivateDataInterface(_In_ REFGUID guid,_In_opt_ const IUnknown * pData)
```

Явное объявление · строки 1408–1408

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059341"></a>

## ID3D11DeviceChildVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 1423 · prototype

```
BEGIN_INTERFACE ID3D11DeviceChildVtbl::HRESULT(STDMETHODCALLTYPE * QueryInterface)
```

Явное объявление · строки 1423–1423

```
1423 Объявляет указатель на функцию в поле QueryInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059342"></a>

## ID3D11DeviceChildVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 1429 · prototype

```
ID3D11DeviceChildVtbl::ULONG(STDMETHODCALLTYPE * AddRef)
```

Явное объявление · строки 1429–1429

```
1429 Объявляет указатель на функцию в поле AddRef. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059343"></a>

## ID3D11DeviceChildVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 1432 · prototype

```
ID3D11DeviceChildVtbl::ULONG(STDMETHODCALLTYPE * Release)
```

Явное объявление · строки 1432–1432

```
1432 Объявляет указатель на функцию в поле Release. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059344"></a>

## ID3D11DeviceChildVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 1440 · prototype

```
ID3D11DeviceChildVtbl::HRESULT(STDMETHODCALLTYPE * GetPrivateData)
```

Явное объявление · строки 1440–1440

```
1440 Объявляет указатель на функцию в поле GetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059345"></a>

## ID3D11DeviceChildVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 1449 · prototype

```
ID3D11DeviceChildVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateData)
```

Явное объявление · строки 1449–1449

```
1449 Объявляет указатель на функцию в поле SetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059346"></a>

## ID3D11DeviceChildVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 1458 · prototype

```
ID3D11DeviceChildVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateDataInterface)
```

Явное объявление · строки 1458–1458

```
1458 Объявляет указатель на функцию в поле SetPrivateDataInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059347"></a>

## CD3D11_DEPTH_STENCIL_DESC::CD3D11_DEPTH_STENCIL_DESC

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 1571 · prototype

```
CD3D11_DEPTH_STENCIL_DESC::CD3D11_DEPTH_STENCIL_DESC()
```

Явное объявление · строки 1571–1571

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2059348"></a>

## CD3D11_DEPTH_STENCIL_DESC::CD3D11_DEPTH_STENCIL_DESC

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 1572 · function

```
CD3D11_DEPTH_STENCIL_DESC::CD3D11_DEPTH_STENCIL_DESC(const D3D11_DEPTH_STENCIL_DESC & o)
```

AST · строки 1572–1574

```
1572 Инициализирует — : D3D11_DEPTH_STENCIL_DESC( o )
1574 Пустое тело функции.
```

<a id="sym-2059349"></a>

## CD3D11_DEPTH_STENCIL_DESC::CD3D11_DEPTH_STENCIL_DESC

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 1575 · function

```
CD3D11_DEPTH_STENCIL_DESC::CD3D11_DEPTH_STENCIL_DESC(CD3D11_DEFAULT)
```

AST · строки 1575–1587

```
1577 Записывает в DepthEnable значение TRUE
1578 Записывает в DepthWriteMask значение D3D11_DEPTH_WRITE_MASK_ALL
1579 Записывает в DepthFunc значение D3D11_COMPARISON_LESS
1580 Записывает в StencilEnable значение FALSE
1581 Записывает в StencilReadMask значение D3D11_DEFAULT_STENCIL_READ_MASK
1582 Записывает в StencilWriteMask значение D3D11_DEFAULT_STENCIL_WRITE_MASK
1583 Объявляет — const D3D11_DEPTH_STENCILOP_DESC defaultStencilOp = { D3D11_STENCIL_OP_KEEP, D3D11_STENCIL_OP_KEEP, D3D11_STENCIL_OP_KEEP, D3D11_COMPARISON_ALWAYS };
1585 Записывает в FrontFace значение defaultStencilOp
1586 Записывает в BackFace значение defaultStencilOp
```

<a id="sym-2059350"></a>

## CD3D11_DEPTH_STENCIL_DESC::CD3D11_DEPTH_STENCIL_DESC

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 1588 · function

```
CD3D11_DEPTH_STENCIL_DESC::CD3D11_DEPTH_STENCIL_DESC(BOOL depthEnable,D3D11_DEPTH_WRITE_MASK depthWriteMask,D3D11_COMPARISON_FUNC depthFunc,BOOL stencilEnable,UINT8 stencilReadMask,UINT8 stencilWriteMask,D3D11_STENCIL_OP frontStencilFailOp,D3D11_STENCIL_OP frontStencilDepthFailOp,D3D11_STENCIL_OP frontStencilPassOp,D3D11_COMPARISON_FUNC frontStencilFunc,D3D11_STENCIL_OP backStencilFailOp,D3D11_STENCIL_OP backStencilDepthFailOp,D3D11_STENCIL_OP backStencilPassOp,D3D11_COMPARISON_FUNC backStencilFunc)
```

AST · строки 1588–1618

```
1604 Записывает в DepthEnable значение depthEnable
1605 Записывает в DepthWriteMask значение depthWriteMask
1606 Записывает в DepthFunc значение depthFunc
1607 Записывает в StencilEnable значение stencilEnable
1608 Записывает в StencilReadMask значение stencilReadMask
1609 Записывает в StencilWriteMask значение stencilWriteMask
1610 Записывает в FrontFace.StencilFailOp значение frontStencilFailOp
1611 Записывает в FrontFace.StencilDepthFailOp значение frontStencilDepthFailOp
1612 Записывает в FrontFace.StencilPassOp значение frontStencilPassOp
1613 Записывает в FrontFace.StencilFunc значение frontStencilFunc
1614 Записывает в BackFace.StencilFailOp значение backStencilFailOp
1615 Записывает в BackFace.StencilDepthFailOp значение backStencilDepthFailOp
1616 Записывает в BackFace.StencilPassOp значение backStencilPassOp
1617 Записывает в BackFace.StencilFunc значение backStencilFunc
```

<a id="sym-2059351"></a>

## CD3D11_DEPTH_STENCIL_DESC::~CD3D11_DEPTH_STENCIL_DESC

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 1619 · function

```
CD3D11_DEPTH_STENCIL_DESC::~CD3D11_DEPTH_STENCIL_DESC()
```

AST · строки 1619–1619

```
1619 Пустое тело функции.
```

<a id="sym-2059352"></a>

## ID3D11DepthStencilStateVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 1656 · prototype

```
BEGIN_INTERFACE ID3D11DepthStencilStateVtbl::HRESULT(STDMETHODCALLTYPE * QueryInterface)
```

Явное объявление · строки 1656–1656

```
1656 Объявляет указатель на функцию в поле QueryInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059353"></a>

## ID3D11DepthStencilStateVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 1662 · prototype

```
ID3D11DepthStencilStateVtbl::ULONG(STDMETHODCALLTYPE * AddRef)
```

Явное объявление · строки 1662–1662

```
1662 Объявляет указатель на функцию в поле AddRef. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059354"></a>

## ID3D11DepthStencilStateVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 1665 · prototype

```
ID3D11DepthStencilStateVtbl::ULONG(STDMETHODCALLTYPE * Release)
```

Явное объявление · строки 1665–1665

```
1665 Объявляет указатель на функцию в поле Release. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059355"></a>

## ID3D11DepthStencilStateVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 1673 · prototype

```
ID3D11DepthStencilStateVtbl::HRESULT(STDMETHODCALLTYPE * GetPrivateData)
```

Явное объявление · строки 1673–1673

```
1673 Объявляет указатель на функцию в поле GetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059356"></a>

## ID3D11DepthStencilStateVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 1682 · prototype

```
ID3D11DepthStencilStateVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateData)
```

Явное объявление · строки 1682–1682

```
1682 Объявляет указатель на функцию в поле SetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059357"></a>

## ID3D11DepthStencilStateVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 1691 · prototype

```
ID3D11DepthStencilStateVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateDataInterface)
```

Явное объявление · строки 1691–1691

```
1691 Объявляет указатель на функцию в поле SetPrivateDataInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059358"></a>

## CD3D11_BLEND_DESC::CD3D11_BLEND_DESC

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 1823 · prototype

```
CD3D11_BLEND_DESC::CD3D11_BLEND_DESC()
```

Явное объявление · строки 1823–1823

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2059359"></a>

## CD3D11_BLEND_DESC::CD3D11_BLEND_DESC

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 1824 · function

```
CD3D11_BLEND_DESC::CD3D11_BLEND_DESC(const D3D11_BLEND_DESC & o)
```

AST · строки 1824–1826

```
1824 Инициализирует — : D3D11_BLEND_DESC( o )
1826 Пустое тело функции.
```

<a id="sym-2059360"></a>

## CD3D11_BLEND_DESC::CD3D11_BLEND_DESC

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 1827 · function

```
CD3D11_BLEND_DESC::CD3D11_BLEND_DESC(CD3D11_DEFAULT)
```

AST · строки 1827–1840

```
1829 Записывает в AlphaToCoverageEnable значение FALSE
1830 Записывает в IndependentBlendEnable значение FALSE
1831 Объявляет — const D3D11_RENDER_TARGET_BLEND_DESC defaultRenderTargetBlendDesc = { FALSE, D3D11_BLEND_ONE, D3D11_BLEND_ZERO, D3D11_BLEND_OP_ADD, D3D11_BLEND_ONE, D3D11_BLEND_ZERO, D3D11_BLEND_OP_ADD, D3D11_COLOR_WRITE_ENABLE_ALL, };
1838 Цикл — for (UINT i = 0; i < D3D11_SIMULTANEOUS_RENDER_TARGET_COUNT; ++i)
1839   Записывает в RenderTarget[ i ] значение defaultRenderTargetBlendDesc
```

<a id="sym-2059361"></a>

## CD3D11_BLEND_DESC::~CD3D11_BLEND_DESC

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 1841 · function

```
CD3D11_BLEND_DESC::~CD3D11_BLEND_DESC()
```

AST · строки 1841–1841

```
1841 Пустое тело функции.
```

<a id="sym-2059362"></a>

## ID3D11BlendStateVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 1878 · prototype

```
BEGIN_INTERFACE ID3D11BlendStateVtbl::HRESULT(STDMETHODCALLTYPE * QueryInterface)
```

Явное объявление · строки 1878–1878

```
1878 Объявляет указатель на функцию в поле QueryInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059363"></a>

## ID3D11BlendStateVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 1884 · prototype

```
ID3D11BlendStateVtbl::ULONG(STDMETHODCALLTYPE * AddRef)
```

Явное объявление · строки 1884–1884

```
1884 Объявляет указатель на функцию в поле AddRef. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059364"></a>

## ID3D11BlendStateVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 1887 · prototype

```
ID3D11BlendStateVtbl::ULONG(STDMETHODCALLTYPE * Release)
```

Явное объявление · строки 1887–1887

```
1887 Объявляет указатель на функцию в поле Release. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059365"></a>

## ID3D11BlendStateVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 1895 · prototype

```
ID3D11BlendStateVtbl::HRESULT(STDMETHODCALLTYPE * GetPrivateData)
```

Явное объявление · строки 1895–1895

```
1895 Объявляет указатель на функцию в поле GetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059366"></a>

## ID3D11BlendStateVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 1904 · prototype

```
ID3D11BlendStateVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateData)
```

Явное объявление · строки 1904–1904

```
1904 Объявляет указатель на функцию в поле SetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059367"></a>

## ID3D11BlendStateVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 1913 · prototype

```
ID3D11BlendStateVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateDataInterface)
```

Явное объявление · строки 1913–1913

```
1913 Объявляет указатель на функцию в поле SetPrivateDataInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059368"></a>

## CD3D11_RASTERIZER_DESC::CD3D11_RASTERIZER_DESC

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 1996 · prototype

```
CD3D11_RASTERIZER_DESC::CD3D11_RASTERIZER_DESC()
```

Явное объявление · строки 1996–1996

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2059369"></a>

## CD3D11_RASTERIZER_DESC::CD3D11_RASTERIZER_DESC

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 1997 · function

```
CD3D11_RASTERIZER_DESC::CD3D11_RASTERIZER_DESC(const D3D11_RASTERIZER_DESC & o)
```

AST · строки 1997–1999

```
1997 Инициализирует — : D3D11_RASTERIZER_DESC( o )
1999 Пустое тело функции.
```

<a id="sym-2059370"></a>

## CD3D11_RASTERIZER_DESC::CD3D11_RASTERIZER_DESC

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 2000 · function

```
CD3D11_RASTERIZER_DESC::CD3D11_RASTERIZER_DESC(CD3D11_DEFAULT)
```

AST · строки 2000–2012

```
2002 Записывает в FillMode значение D3D11_FILL_SOLID
2003 Записывает в CullMode значение D3D11_CULL_BACK
2004 Записывает в FrontCounterClockwise значение FALSE
2005 Записывает в DepthBias значение D3D11_DEFAULT_DEPTH_BIAS
2006 Записывает в DepthBiasClamp значение D3D11_DEFAULT_DEPTH_BIAS_CLAMP
2007 Записывает в SlopeScaledDepthBias значение D3D11_DEFAULT_SLOPE_SCALED_DEPTH_BIAS
2008 Записывает в DepthClipEnable значение TRUE
2009 Записывает в ScissorEnable значение FALSE
2010 Записывает в MultisampleEnable значение FALSE
2011 Записывает в AntialiasedLineEnable значение FALSE
```

<a id="sym-2059371"></a>

## CD3D11_RASTERIZER_DESC::CD3D11_RASTERIZER_DESC

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 2013 · function

```
CD3D11_RASTERIZER_DESC::CD3D11_RASTERIZER_DESC(D3D11_FILL_MODE fillMode,D3D11_CULL_MODE cullMode,BOOL frontCounterClockwise,INT depthBias,FLOAT depthBiasClamp,FLOAT slopeScaledDepthBias,BOOL depthClipEnable,BOOL scissorEnable,BOOL multisampleEnable,BOOL antialiasedLineEnable)
```

AST · строки 2013–2035

```
2025 Записывает в FillMode значение fillMode
2026 Записывает в CullMode значение cullMode
2027 Записывает в FrontCounterClockwise значение frontCounterClockwise
2028 Записывает в DepthBias значение depthBias
2029 Записывает в DepthBiasClamp значение depthBiasClamp
2030 Записывает в SlopeScaledDepthBias значение slopeScaledDepthBias
2031 Записывает в DepthClipEnable значение depthClipEnable
2032 Записывает в ScissorEnable значение scissorEnable
2033 Записывает в MultisampleEnable значение multisampleEnable
2034 Записывает в AntialiasedLineEnable значение antialiasedLineEnable
```

<a id="sym-2059372"></a>

## CD3D11_RASTERIZER_DESC::~CD3D11_RASTERIZER_DESC

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 2036 · function

```
CD3D11_RASTERIZER_DESC::~CD3D11_RASTERIZER_DESC()
```

AST · строки 2036–2036

```
2036 Пустое тело функции.
```

<a id="sym-2059373"></a>

## ID3D11RasterizerStateVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 2073 · prototype

```
BEGIN_INTERFACE ID3D11RasterizerStateVtbl::HRESULT(STDMETHODCALLTYPE * QueryInterface)
```

Явное объявление · строки 2073–2073

```
2073 Объявляет указатель на функцию в поле QueryInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059374"></a>

## ID3D11RasterizerStateVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 2079 · prototype

```
ID3D11RasterizerStateVtbl::ULONG(STDMETHODCALLTYPE * AddRef)
```

Явное объявление · строки 2079–2079

```
2079 Объявляет указатель на функцию в поле AddRef. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059375"></a>

## ID3D11RasterizerStateVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 2082 · prototype

```
ID3D11RasterizerStateVtbl::ULONG(STDMETHODCALLTYPE * Release)
```

Явное объявление · строки 2082–2082

```
2082 Объявляет указатель на функцию в поле Release. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059376"></a>

## ID3D11RasterizerStateVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 2090 · prototype

```
ID3D11RasterizerStateVtbl::HRESULT(STDMETHODCALLTYPE * GetPrivateData)
```

Явное объявление · строки 2090–2090

```
2090 Объявляет указатель на функцию в поле GetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059377"></a>

## ID3D11RasterizerStateVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 2099 · prototype

```
ID3D11RasterizerStateVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateData)
```

Явное объявление · строки 2099–2099

```
2099 Объявляет указатель на функцию в поле SetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059378"></a>

## ID3D11RasterizerStateVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 2108 · prototype

```
ID3D11RasterizerStateVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateDataInterface)
```

Явное объявление · строки 2108–2108

```
2108 Объявляет указатель на функцию в поле SetPrivateDataInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059379"></a>

## D3D11CalcSubresource

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 2175 · function

```
UINT D3D11CalcSubresource(UINT MipSlice,UINT ArraySlice,UINT MipLevels)
```

AST · строки 2175–2176

```
2176 Возвращает MipSlice + ArraySlice * MipLevels
```

<a id="sym-2059380"></a>

## SetEvictionPriority

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 2217 · prototype

```
void STDMETHODCALLTYPE SetEvictionPriority(_In_ UINT EvictionPriority)
```

Явное объявление · строки 2217–2217

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059381"></a>

## GetEvictionPriority

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 2221 · prototype

```
UINT STDMETHODCALLTYPE GetEvictionPriority(void)
```

Явное объявление · строки 2221–2221

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059382"></a>

## ID3D11ResourceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 2232 · prototype

```
BEGIN_INTERFACE ID3D11ResourceVtbl::HRESULT(STDMETHODCALLTYPE * QueryInterface)
```

Явное объявление · строки 2232–2232

```
2232 Объявляет указатель на функцию в поле QueryInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059383"></a>

## ID3D11ResourceVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 2238 · prototype

```
ID3D11ResourceVtbl::ULONG(STDMETHODCALLTYPE * AddRef)
```

Явное объявление · строки 2238–2238

```
2238 Объявляет указатель на функцию в поле AddRef. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059384"></a>

## ID3D11ResourceVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 2241 · prototype

```
ID3D11ResourceVtbl::ULONG(STDMETHODCALLTYPE * Release)
```

Явное объявление · строки 2241–2241

```
2241 Объявляет указатель на функцию в поле Release. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059385"></a>

## ID3D11ResourceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 2249 · prototype

```
ID3D11ResourceVtbl::HRESULT(STDMETHODCALLTYPE * GetPrivateData)
```

Явное объявление · строки 2249–2249

```
2249 Объявляет указатель на функцию в поле GetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059386"></a>

## ID3D11ResourceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 2258 · prototype

```
ID3D11ResourceVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateData)
```

Явное объявление · строки 2258–2258

```
2258 Объявляет указатель на функцию в поле SetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059387"></a>

## ID3D11ResourceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 2267 · prototype

```
ID3D11ResourceVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateDataInterface)
```

Явное объявление · строки 2267–2267

```
2267 Объявляет указатель на функцию в поле SetPrivateDataInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059388"></a>

## ID3D11ResourceVtbl::UINT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 2284 · prototype

```
ID3D11ResourceVtbl::UINT(STDMETHODCALLTYPE * GetEvictionPriority)
```

Явное объявление · строки 2284–2284

```
2284 Объявляет указатель на функцию в поле GetEvictionPriority. Тип результата — UINT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059389"></a>

## CD3D11_BUFFER_DESC::CD3D11_BUFFER_DESC

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 2360 · prototype

```
CD3D11_BUFFER_DESC::CD3D11_BUFFER_DESC()
```

Явное объявление · строки 2360–2360

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2059390"></a>

## CD3D11_BUFFER_DESC::CD3D11_BUFFER_DESC

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 2361 · function

```
CD3D11_BUFFER_DESC::CD3D11_BUFFER_DESC(const D3D11_BUFFER_DESC & o)
```

AST · строки 2361–2363

```
2361 Инициализирует — : D3D11_BUFFER_DESC( o )
2363 Пустое тело функции.
```

<a id="sym-2059391"></a>

## CD3D11_BUFFER_DESC::CD3D11_BUFFER_DESC

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 2364 · function

```
CD3D11_BUFFER_DESC::CD3D11_BUFFER_DESC(UINT byteWidth,UINT bindFlags,D3D11_USAGE usage=D3D11_USAGE_DEFAULT,UINT cpuaccessFlags=0,UINT miscFlags=0,UINT structureByteStride=0)
```

AST · строки 2364–2378

```
2372 Записывает в ByteWidth значение byteWidth
2373 Записывает в Usage значение usage
2374 Записывает в BindFlags значение bindFlags
2375 Записывает в CPUAccessFlags значение cpuaccessFlags
2376 Записывает в MiscFlags значение miscFlags
2377 Записывает в StructureByteStride значение structureByteStride
```

<a id="sym-2059392"></a>

## CD3D11_BUFFER_DESC::~CD3D11_BUFFER_DESC

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 2379 · function

```
CD3D11_BUFFER_DESC::~CD3D11_BUFFER_DESC()
```

AST · строки 2379–2379

```
2379 Пустое тело функции.
```

<a id="sym-2059393"></a>

## ID3D11BufferVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 2416 · prototype

```
BEGIN_INTERFACE ID3D11BufferVtbl::HRESULT(STDMETHODCALLTYPE * QueryInterface)
```

Явное объявление · строки 2416–2416

```
2416 Объявляет указатель на функцию в поле QueryInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059394"></a>

## ID3D11BufferVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 2422 · prototype

```
ID3D11BufferVtbl::ULONG(STDMETHODCALLTYPE * AddRef)
```

Явное объявление · строки 2422–2422

```
2422 Объявляет указатель на функцию в поле AddRef. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059395"></a>

## ID3D11BufferVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 2425 · prototype

```
ID3D11BufferVtbl::ULONG(STDMETHODCALLTYPE * Release)
```

Явное объявление · строки 2425–2425

```
2425 Объявляет указатель на функцию в поле Release. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059396"></a>

## ID3D11BufferVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 2433 · prototype

```
ID3D11BufferVtbl::HRESULT(STDMETHODCALLTYPE * GetPrivateData)
```

Явное объявление · строки 2433–2433

```
2433 Объявляет указатель на функцию в поле GetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059397"></a>

## ID3D11BufferVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 2442 · prototype

```
ID3D11BufferVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateData)
```

Явное объявление · строки 2442–2442

```
2442 Объявляет указатель на функцию в поле SetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059398"></a>

## ID3D11BufferVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 2451 · prototype

```
ID3D11BufferVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateDataInterface)
```

Явное объявление · строки 2451–2451

```
2451 Объявляет указатель на функцию в поле SetPrivateDataInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059399"></a>

## ID3D11BufferVtbl::UINT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 2468 · prototype

```
ID3D11BufferVtbl::UINT(STDMETHODCALLTYPE * GetEvictionPriority)
```

Явное объявление · строки 2468–2468

```
2468 Объявляет указатель на функцию в поле GetEvictionPriority. Тип результата — UINT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059400"></a>

## CD3D11_TEXTURE1D_DESC::CD3D11_TEXTURE1D_DESC

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 2555 · prototype

```
CD3D11_TEXTURE1D_DESC::CD3D11_TEXTURE1D_DESC()
```

Явное объявление · строки 2555–2555

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2059401"></a>

## CD3D11_TEXTURE1D_DESC::CD3D11_TEXTURE1D_DESC

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 2556 · function

```
CD3D11_TEXTURE1D_DESC::CD3D11_TEXTURE1D_DESC(const D3D11_TEXTURE1D_DESC & o)
```

AST · строки 2556–2558

```
2556 Инициализирует — : D3D11_TEXTURE1D_DESC( o )
2558 Пустое тело функции.
```

<a id="sym-2059402"></a>

## CD3D11_TEXTURE1D_DESC::CD3D11_TEXTURE1D_DESC

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 2559 · function

```
CD3D11_TEXTURE1D_DESC::CD3D11_TEXTURE1D_DESC(DXGI_FORMAT format,UINT width,UINT arraySize=1,UINT mipLevels=0,UINT bindFlags=D3D11_BIND_SHADER_RESOURCE,D3D11_USAGE usage=D3D11_USAGE_DEFAULT,UINT cpuaccessFlags=0,UINT miscFlags=0)
```

AST · строки 2559–2577

```
2569 Записывает в Width значение width
2570 Записывает в MipLevels значение mipLevels
2571 Записывает в ArraySize значение arraySize
2572 Записывает в Format значение format
2573 Записывает в Usage значение usage
2574 Записывает в BindFlags значение bindFlags
2575 Записывает в CPUAccessFlags значение cpuaccessFlags
2576 Записывает в MiscFlags значение miscFlags
```

<a id="sym-2059403"></a>

## CD3D11_TEXTURE1D_DESC::~CD3D11_TEXTURE1D_DESC

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 2578 · function

```
CD3D11_TEXTURE1D_DESC::~CD3D11_TEXTURE1D_DESC()
```

AST · строки 2578–2578

```
2578 Пустое тело функции.
```

<a id="sym-2059404"></a>

## ID3D11Texture1DVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 2615 · prototype

```
BEGIN_INTERFACE ID3D11Texture1DVtbl::HRESULT(STDMETHODCALLTYPE * QueryInterface)
```

Явное объявление · строки 2615–2615

```
2615 Объявляет указатель на функцию в поле QueryInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059405"></a>

## ID3D11Texture1DVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 2621 · prototype

```
ID3D11Texture1DVtbl::ULONG(STDMETHODCALLTYPE * AddRef)
```

Явное объявление · строки 2621–2621

```
2621 Объявляет указатель на функцию в поле AddRef. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059406"></a>

## ID3D11Texture1DVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 2624 · prototype

```
ID3D11Texture1DVtbl::ULONG(STDMETHODCALLTYPE * Release)
```

Явное объявление · строки 2624–2624

```
2624 Объявляет указатель на функцию в поле Release. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059407"></a>

## ID3D11Texture1DVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 2632 · prototype

```
ID3D11Texture1DVtbl::HRESULT(STDMETHODCALLTYPE * GetPrivateData)
```

Явное объявление · строки 2632–2632

```
2632 Объявляет указатель на функцию в поле GetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059408"></a>

## ID3D11Texture1DVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 2641 · prototype

```
ID3D11Texture1DVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateData)
```

Явное объявление · строки 2641–2641

```
2641 Объявляет указатель на функцию в поле SetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059409"></a>

## ID3D11Texture1DVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 2650 · prototype

```
ID3D11Texture1DVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateDataInterface)
```

Явное объявление · строки 2650–2650

```
2650 Объявляет указатель на функцию в поле SetPrivateDataInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059410"></a>

## ID3D11Texture1DVtbl::UINT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 2667 · prototype

```
ID3D11Texture1DVtbl::UINT(STDMETHODCALLTYPE * GetEvictionPriority)
```

Явное объявление · строки 2667–2667

```
2667 Объявляет указатель на функцию в поле GetEvictionPriority. Тип результата — UINT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059411"></a>

## CD3D11_TEXTURE2D_DESC::CD3D11_TEXTURE2D_DESC

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 2756 · prototype

```
CD3D11_TEXTURE2D_DESC::CD3D11_TEXTURE2D_DESC()
```

Явное объявление · строки 2756–2756

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2059412"></a>

## CD3D11_TEXTURE2D_DESC::CD3D11_TEXTURE2D_DESC

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 2757 · function

```
CD3D11_TEXTURE2D_DESC::CD3D11_TEXTURE2D_DESC(const D3D11_TEXTURE2D_DESC & o)
```

AST · строки 2757–2759

```
2757 Инициализирует — : D3D11_TEXTURE2D_DESC( o )
2759 Пустое тело функции.
```

<a id="sym-2059413"></a>

## CD3D11_TEXTURE2D_DESC::CD3D11_TEXTURE2D_DESC

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 2760 · function

```
CD3D11_TEXTURE2D_DESC::CD3D11_TEXTURE2D_DESC(DXGI_FORMAT format,UINT width,UINT height,UINT arraySize=1,UINT mipLevels=0,UINT bindFlags=D3D11_BIND_SHADER_RESOURCE,D3D11_USAGE usage=D3D11_USAGE_DEFAULT,UINT cpuaccessFlags=0,UINT sampleCount=1,UINT sampleQuality=0,UINT miscFlags=0)
```

AST · строки 2760–2784

```
2773 Записывает в Width значение width
2774 Записывает в Height значение height
2775 Записывает в MipLevels значение mipLevels
2776 Записывает в ArraySize значение arraySize
2777 Записывает в Format значение format
2778 Записывает в SampleDesc.Count значение sampleCount
2779 Записывает в SampleDesc.Quality значение sampleQuality
2780 Записывает в Usage значение usage
2781 Записывает в BindFlags значение bindFlags
2782 Записывает в CPUAccessFlags значение cpuaccessFlags
2783 Записывает в MiscFlags значение miscFlags
```

<a id="sym-2059414"></a>

## CD3D11_TEXTURE2D_DESC::~CD3D11_TEXTURE2D_DESC

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 2785 · function

```
CD3D11_TEXTURE2D_DESC::~CD3D11_TEXTURE2D_DESC()
```

AST · строки 2785–2785

```
2785 Пустое тело функции.
```

<a id="sym-2059415"></a>

## ID3D11Texture2DVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 2822 · prototype

```
BEGIN_INTERFACE ID3D11Texture2DVtbl::HRESULT(STDMETHODCALLTYPE * QueryInterface)
```

Явное объявление · строки 2822–2822

```
2822 Объявляет указатель на функцию в поле QueryInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059416"></a>

## ID3D11Texture2DVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 2828 · prototype

```
ID3D11Texture2DVtbl::ULONG(STDMETHODCALLTYPE * AddRef)
```

Явное объявление · строки 2828–2828

```
2828 Объявляет указатель на функцию в поле AddRef. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059417"></a>

## ID3D11Texture2DVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 2831 · prototype

```
ID3D11Texture2DVtbl::ULONG(STDMETHODCALLTYPE * Release)
```

Явное объявление · строки 2831–2831

```
2831 Объявляет указатель на функцию в поле Release. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059418"></a>

## ID3D11Texture2DVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 2839 · prototype

```
ID3D11Texture2DVtbl::HRESULT(STDMETHODCALLTYPE * GetPrivateData)
```

Явное объявление · строки 2839–2839

```
2839 Объявляет указатель на функцию в поле GetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059419"></a>

## ID3D11Texture2DVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 2848 · prototype

```
ID3D11Texture2DVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateData)
```

Явное объявление · строки 2848–2848

```
2848 Объявляет указатель на функцию в поле SetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059420"></a>

## ID3D11Texture2DVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 2857 · prototype

```
ID3D11Texture2DVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateDataInterface)
```

Явное объявление · строки 2857–2857

```
2857 Объявляет указатель на функцию в поле SetPrivateDataInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059421"></a>

## ID3D11Texture2DVtbl::UINT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 2874 · prototype

```
ID3D11Texture2DVtbl::UINT(STDMETHODCALLTYPE * GetEvictionPriority)
```

Явное объявление · строки 2874–2874

```
2874 Объявляет указатель на функцию в поле GetEvictionPriority. Тип результата — UINT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059422"></a>

## CD3D11_TEXTURE3D_DESC::CD3D11_TEXTURE3D_DESC

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 2962 · prototype

```
CD3D11_TEXTURE3D_DESC::CD3D11_TEXTURE3D_DESC()
```

Явное объявление · строки 2962–2962

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2059423"></a>

## CD3D11_TEXTURE3D_DESC::CD3D11_TEXTURE3D_DESC

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 2963 · function

```
CD3D11_TEXTURE3D_DESC::CD3D11_TEXTURE3D_DESC(const D3D11_TEXTURE3D_DESC & o)
```

AST · строки 2963–2965

```
2963 Инициализирует — : D3D11_TEXTURE3D_DESC( o )
2965 Пустое тело функции.
```

<a id="sym-2059424"></a>

## CD3D11_TEXTURE3D_DESC::CD3D11_TEXTURE3D_DESC

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 2966 · function

```
CD3D11_TEXTURE3D_DESC::CD3D11_TEXTURE3D_DESC(DXGI_FORMAT format,UINT width,UINT height,UINT depth,UINT mipLevels=0,UINT bindFlags=D3D11_BIND_SHADER_RESOURCE,D3D11_USAGE usage=D3D11_USAGE_DEFAULT,UINT cpuaccessFlags=0,UINT miscFlags=0)
```

AST · строки 2966–2986

```
2977 Записывает в Width значение width
2978 Записывает в Height значение height
2979 Записывает в Depth значение depth
2980 Записывает в MipLevels значение mipLevels
2981 Записывает в Format значение format
2982 Записывает в Usage значение usage
2983 Записывает в BindFlags значение bindFlags
2984 Записывает в CPUAccessFlags значение cpuaccessFlags
2985 Записывает в MiscFlags значение miscFlags
```

<a id="sym-2059425"></a>

## CD3D11_TEXTURE3D_DESC::~CD3D11_TEXTURE3D_DESC

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 2987 · function

```
CD3D11_TEXTURE3D_DESC::~CD3D11_TEXTURE3D_DESC()
```

AST · строки 2987–2987

```
2987 Пустое тело функции.
```

<a id="sym-2059426"></a>

## ID3D11Texture3DVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 3024 · prototype

```
BEGIN_INTERFACE ID3D11Texture3DVtbl::HRESULT(STDMETHODCALLTYPE * QueryInterface)
```

Явное объявление · строки 3024–3024

```
3024 Объявляет указатель на функцию в поле QueryInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059427"></a>

## ID3D11Texture3DVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 3030 · prototype

```
ID3D11Texture3DVtbl::ULONG(STDMETHODCALLTYPE * AddRef)
```

Явное объявление · строки 3030–3030

```
3030 Объявляет указатель на функцию в поле AddRef. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059428"></a>

## ID3D11Texture3DVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 3033 · prototype

```
ID3D11Texture3DVtbl::ULONG(STDMETHODCALLTYPE * Release)
```

Явное объявление · строки 3033–3033

```
3033 Объявляет указатель на функцию в поле Release. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059429"></a>

## ID3D11Texture3DVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 3041 · prototype

```
ID3D11Texture3DVtbl::HRESULT(STDMETHODCALLTYPE * GetPrivateData)
```

Явное объявление · строки 3041–3041

```
3041 Объявляет указатель на функцию в поле GetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059430"></a>

## ID3D11Texture3DVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 3050 · prototype

```
ID3D11Texture3DVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateData)
```

Явное объявление · строки 3050–3050

```
3050 Объявляет указатель на функцию в поле SetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059431"></a>

## ID3D11Texture3DVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 3059 · prototype

```
ID3D11Texture3DVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateDataInterface)
```

Явное объявление · строки 3059–3059

```
3059 Объявляет указатель на функцию в поле SetPrivateDataInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059432"></a>

## ID3D11Texture3DVtbl::UINT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 3076 · prototype

```
ID3D11Texture3DVtbl::UINT(STDMETHODCALLTYPE * GetEvictionPriority)
```

Явное объявление · строки 3076–3076

```
3076 Объявляет указатель на функцию в поле GetEvictionPriority. Тип результата — UINT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059433"></a>

## ID3D11ViewVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 3191 · prototype

```
BEGIN_INTERFACE ID3D11ViewVtbl::HRESULT(STDMETHODCALLTYPE * QueryInterface)
```

Явное объявление · строки 3191–3191

```
3191 Объявляет указатель на функцию в поле QueryInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059434"></a>

## ID3D11ViewVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 3197 · prototype

```
ID3D11ViewVtbl::ULONG(STDMETHODCALLTYPE * AddRef)
```

Явное объявление · строки 3197–3197

```
3197 Объявляет указатель на функцию в поле AddRef. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059435"></a>

## ID3D11ViewVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 3200 · prototype

```
ID3D11ViewVtbl::ULONG(STDMETHODCALLTYPE * Release)
```

Явное объявление · строки 3200–3200

```
3200 Объявляет указатель на функцию в поле Release. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059436"></a>

## ID3D11ViewVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 3208 · prototype

```
ID3D11ViewVtbl::HRESULT(STDMETHODCALLTYPE * GetPrivateData)
```

Явное объявление · строки 3208–3208

```
3208 Объявляет указатель на функцию в поле GetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059437"></a>

## ID3D11ViewVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 3217 · prototype

```
ID3D11ViewVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateData)
```

Явное объявление · строки 3217–3217

```
3217 Объявляет указатель на функцию в поле SetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059438"></a>

## ID3D11ViewVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 3226 · prototype

```
ID3D11ViewVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateDataInterface)
```

Явное объявление · строки 3226–3226

```
3226 Объявляет указатель на функцию в поле SetPrivateDataInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059439"></a>

## CD3D11_SHADER_RESOURCE_VIEW_DESC::CD3D11_SHADER_RESOURCE_VIEW_DESC

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 3401 · prototype

```
CD3D11_SHADER_RESOURCE_VIEW_DESC::CD3D11_SHADER_RESOURCE_VIEW_DESC()
```

Явное объявление · строки 3401–3401

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2059440"></a>

## CD3D11_SHADER_RESOURCE_VIEW_DESC::CD3D11_SHADER_RESOURCE_VIEW_DESC

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 3402 · function

```
CD3D11_SHADER_RESOURCE_VIEW_DESC::CD3D11_SHADER_RESOURCE_VIEW_DESC(const D3D11_SHADER_RESOURCE_VIEW_DESC & o)
```

AST · строки 3402–3404

```
3402 Инициализирует — : D3D11_SHADER_RESOURCE_VIEW_DESC( o )
3404 Пустое тело функции.
```

<a id="sym-2059441"></a>

## CD3D11_SHADER_RESOURCE_VIEW_DESC::CD3D11_SHADER_RESOURCE_VIEW_DESC

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 3405 · function

```
CD3D11_SHADER_RESOURCE_VIEW_DESC::CD3D11_SHADER_RESOURCE_VIEW_DESC(D3D11_SRV_DIMENSION viewDimension,DXGI_FORMAT format=DXGI_FORMAT_UNKNOWN,UINT mostDetailedMip=0,UINT mipLevels=-1,UINT firstArraySlice=0,UINT arraySize=-1,UINT flags=0)
```

AST · строки 3405–3469

```
3414 Записывает в Format значение format
3415 Записывает в ViewDimension значение viewDimension
3416 Выбор ветви — switch (viewDimension)
3418   Ветка D3D11_SRV_DIMENSION_BUFFER
3419     Записывает в Buffer.FirstElement значение mostDetailedMip
3420     Записывает в Buffer.NumElements значение mipLevels
3421     Выходит из ближайшего цикла или switch — break;
3422   Ветка D3D11_SRV_DIMENSION_TEXTURE1D
3423     Записывает в Texture1D.MostDetailedMip значение mostDetailedMip
3424     Записывает в Texture1D.MipLevels значение mipLevels
3425     Выходит из ближайшего цикла или switch — break;
3426   Ветка D3D11_SRV_DIMENSION_TEXTURE1DARRAY
3427     Записывает в Texture1DArray.MostDetailedMip значение mostDetailedMip
3428     Записывает в Texture1DArray.MipLevels значение mipLevels
3429     Записывает в Texture1DArray.FirstArraySlice значение firstArraySlice
3430     Записывает в Texture1DArray.ArraySize значение arraySize
3431     Выходит из ближайшего цикла или switch — break;
3432   Ветка D3D11_SRV_DIMENSION_TEXTURE2D
3433     Записывает в Texture2D.MostDetailedMip значение mostDetailedMip
3434     Записывает в Texture2D.MipLevels значение mipLevels
3435     Выходит из ближайшего цикла или switch — break;
3436   Ветка D3D11_SRV_DIMENSION_TEXTURE2DARRAY
3437     Записывает в Texture2DArray.MostDetailedMip значение mostDetailedMip
3438     Записывает в Texture2DArray.MipLevels значение mipLevels
3439     Записывает в Texture2DArray.FirstArraySlice значение firstArraySlice
3440     Записывает в Texture2DArray.ArraySize значение arraySize
3441     Выходит из ближайшего цикла или switch — break;
3442   Ветка D3D11_SRV_DIMENSION_TEXTURE2DMS
3443     Выходит из ближайшего цикла или switch — break;
3444   Ветка D3D11_SRV_DIMENSION_TEXTURE2DMSARRAY
3445     Записывает в Texture2DMSArray.FirstArraySlice значение firstArraySlice
3446     Записывает в Texture2DMSArray.ArraySize значение arraySize
3447     Выходит из ближайшего цикла или switch — break;
3448   Ветка D3D11_SRV_DIMENSION_TEXTURE3D
3449     Записывает в Texture3D.MostDetailedMip значение mostDetailedMip
3450     Записывает в Texture3D.MipLevels значение mipLevels
3451     Выходит из ближайшего цикла или switch — break;
3452   Ветка D3D11_SRV_DIMENSION_TEXTURECUBE
3453     Записывает в TextureCube.MostDetailedMip значение mostDetailedMip
3454     Записывает в TextureCube.MipLevels значение mipLevels
3455     Выходит из ближайшего цикла или switch — break;
3456   Ветка D3D11_SRV_DIMENSION_TEXTURECUBEARRAY
3457     Записывает в TextureCubeArray.MostDetailedMip значение mostDetailedMip
3458     Записывает в TextureCubeArray.MipLevels значение mipLevels
3459     Записывает в TextureCubeArray.First2DArrayFace значение firstArraySlice
3460     Записывает в TextureCubeArray.NumCubes значение arraySize
3461     Выходит из ближайшего цикла или switch — break;
3462   Ветка D3D11_SRV_DIMENSION_BUFFEREX
3463     Записывает в BufferEx.FirstElement значение mostDetailedMip
3464     Записывает в BufferEx.NumElements значение mipLevels
3465     Записывает в BufferEx.Flags значение flags
3466     Выходит из ближайшего цикла или switch — break;
3467   Ветка default
3467     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-2059442"></a>

## CD3D11_SHADER_RESOURCE_VIEW_DESC::CD3D11_SHADER_RESOURCE_VIEW_DESC

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 3470 · function

```
CD3D11_SHADER_RESOURCE_VIEW_DESC::CD3D11_SHADER_RESOURCE_VIEW_DESC(_In_ ID3D11Buffer *,DXGI_FORMAT format,UINT firstElement,UINT numElements,UINT flags=0)
```

AST · строки 3470–3482

```
3477 Записывает в Format значение format
3478 Записывает в ViewDimension значение D3D11_SRV_DIMENSION_BUFFEREX
3479 Записывает в BufferEx.FirstElement значение firstElement
3480 Записывает в BufferEx.NumElements значение numElements
3481 Записывает в BufferEx.Flags значение flags
```

<a id="sym-2059443"></a>

## CD3D11_SHADER_RESOURCE_VIEW_DESC::CD3D11_SHADER_RESOURCE_VIEW_DESC

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 3483 · function

```
CD3D11_SHADER_RESOURCE_VIEW_DESC::CD3D11_SHADER_RESOURCE_VIEW_DESC(_In_ ID3D11Texture1D * pTex1D,D3D11_SRV_DIMENSION viewDimension,DXGI_FORMAT format=DXGI_FORMAT_UNKNOWN,UINT mostDetailedMip=0,UINT mipLevels=-1,UINT firstArraySlice=0,UINT arraySize=-1)
```

AST · строки 3483–3517

```
3492 Записывает в ViewDimension значение viewDimension
3493 Если (DXGI_FORMAT_UNKNOWN == format || -1 == mipLevels || (-1 == arraySize && D3D11_SRV_DIMENSION_TEXTURE1DARRAY == viewDimension))
3496   Объявляет — D3D11_TEXTURE1D_DESC TexDesc;
3497   Вызывает pTex1D->GetDesc( &TexDesc )
3498   Если (DXGI_FORMAT_UNKNOWN == format)
3498     Записывает в format значение TexDesc.Format
3499   Если (-1 == mipLevels)
3499     Записывает в mipLevels значение TexDesc.MipLevels - mostDetailedMip
3500   Если (-1 == arraySize)
3500     Записывает в arraySize значение TexDesc.ArraySize - firstArraySlice
3502 Записывает в Format значение format
3503 Выбор ветви — switch (viewDimension)
3505   Ветка D3D11_SRV_DIMENSION_TEXTURE1D
3506     Записывает в Texture1D.MostDetailedMip значение mostDetailedMip
3507     Записывает в Texture1D.MipLevels значение mipLevels
3508     Выходит из ближайшего цикла или switch — break;
3509   Ветка D3D11_SRV_DIMENSION_TEXTURE1DARRAY
3510     Записывает в Texture1DArray.MostDetailedMip значение mostDetailedMip
3511     Записывает в Texture1DArray.MipLevels значение mipLevels
3512     Записывает в Texture1DArray.FirstArraySlice значение firstArraySlice
3513     Записывает в Texture1DArray.ArraySize значение arraySize
3514     Выходит из ближайшего цикла или switch — break;
3515   Ветка default
3515     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-2059444"></a>

## CD3D11_SHADER_RESOURCE_VIEW_DESC::CD3D11_SHADER_RESOURCE_VIEW_DESC

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 3518 · function

```
CD3D11_SHADER_RESOURCE_VIEW_DESC::CD3D11_SHADER_RESOURCE_VIEW_DESC(_In_ ID3D11Texture2D * pTex2D,D3D11_SRV_DIMENSION viewDimension,DXGI_FORMAT format=DXGI_FORMAT_UNKNOWN,UINT mostDetailedMip=0,UINT mipLevels=-1,UINT firstArraySlice=0,UINT arraySize=-1)
```

AST · строки 3518–3578

```
3527 Записывает в ViewDimension значение viewDimension
3528 Если (DXGI_FORMAT_UNKNOWN == format || (-1 == mipLevels && D3D11_SRV_DIMENSION_TEXTURE2DMS != viewDimension && D3D11_SRV_DIMENSION_TEXTURE2DMSARRAY != viewDimension) || (-1 == arraySize && (D3D11_SRV_DIMENSION_TEXTURE2DARRAY == viewDimension || D3D11_SRV_DIMENSION_TEXTURE2DMSARRAY == viewDimension || D3D11_SRV_DIMENSION_TEXTURECUBEARRAY == viewDimension)))
3537   Объявляет — D3D11_TEXTURE2D_DESC TexDesc;
3538   Вызывает pTex2D->GetDesc( &TexDesc )
3539   Если (DXGI_FORMAT_UNKNOWN == format)
3539     Записывает в format значение TexDesc.Format
3540   Если (-1 == mipLevels)
3540     Записывает в mipLevels значение TexDesc.MipLevels - mostDetailedMip
3541   Если (-1 == arraySize)
3543     Записывает в arraySize значение TexDesc.ArraySize - firstArraySlice
3544     Если (D3D11_SRV_DIMENSION_TEXTURECUBEARRAY == viewDimension)
3544       Обновляет arraySize операцией /= с 6
3547 Записывает в Format значение format
3548 Выбор ветви — switch (viewDimension)
3550   Ветка D3D11_SRV_DIMENSION_TEXTURE2D
3551     Записывает в Texture2D.MostDetailedMip значение mostDetailedMip
3552     Записывает в Texture2D.MipLevels значение mipLevels
3553     Выходит из ближайшего цикла или switch — break;
3554   Ветка D3D11_SRV_DIMENSION_TEXTURE2DARRAY
3555     Записывает в Texture2DArray.MostDetailedMip значение mostDetailedMip
3556     Записывает в Texture2DArray.MipLevels значение mipLevels
3557     Записывает в Texture2DArray.FirstArraySlice значение firstArraySlice
3558     Записывает в Texture2DArray.ArraySize значение arraySize
3559     Выходит из ближайшего цикла или switch — break;
3560   Ветка D3D11_SRV_DIMENSION_TEXTURE2DMS
3561     Выходит из ближайшего цикла или switch — break;
3562   Ветка D3D11_SRV_DIMENSION_TEXTURE2DMSARRAY
3563     Записывает в Texture2DMSArray.FirstArraySlice значение firstArraySlice
3564     Записывает в Texture2DMSArray.ArraySize значение arraySize
3565     Выходит из ближайшего цикла или switch — break;
3566   Ветка D3D11_SRV_DIMENSION_TEXTURECUBE
3567     Записывает в TextureCube.MostDetailedMip значение mostDetailedMip
3568     Записывает в TextureCube.MipLevels значение mipLevels
3569     Выходит из ближайшего цикла или switch — break;
3570   Ветка D3D11_SRV_DIMENSION_TEXTURECUBEARRAY
3571     Записывает в TextureCubeArray.MostDetailedMip значение mostDetailedMip
3572     Записывает в TextureCubeArray.MipLevels значение mipLevels
3573     Записывает в TextureCubeArray.First2DArrayFace значение firstArraySlice
3574     Записывает в TextureCubeArray.NumCubes значение arraySize
3575     Выходит из ближайшего цикла или switch — break;
3576   Ветка default
3576     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-2059445"></a>

## CD3D11_SHADER_RESOURCE_VIEW_DESC::CD3D11_SHADER_RESOURCE_VIEW_DESC

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 3579 · function

```
CD3D11_SHADER_RESOURCE_VIEW_DESC::CD3D11_SHADER_RESOURCE_VIEW_DESC(_In_ ID3D11Texture3D * pTex3D,DXGI_FORMAT format=DXGI_FORMAT_UNKNOWN,UINT mostDetailedMip=0,UINT mipLevels=-1)
```

AST · строки 3579–3596

```
3585 Записывает в ViewDimension значение D3D11_SRV_DIMENSION_TEXTURE3D
3586 Если (DXGI_FORMAT_UNKNOWN == format || -1 == mipLevels)
3588   Объявляет — D3D11_TEXTURE3D_DESC TexDesc;
3589   Вызывает pTex3D->GetDesc( &TexDesc )
3590   Если (DXGI_FORMAT_UNKNOWN == format)
3590     Записывает в format значение TexDesc.Format
3591   Если (-1 == mipLevels)
3591     Записывает в mipLevels значение TexDesc.MipLevels - mostDetailedMip
3593 Записывает в Format значение format
3594 Записывает в Texture3D.MostDetailedMip значение mostDetailedMip
3595 Записывает в Texture3D.MipLevels значение mipLevels
```

<a id="sym-2059446"></a>

## CD3D11_SHADER_RESOURCE_VIEW_DESC::~CD3D11_SHADER_RESOURCE_VIEW_DESC

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 3597 · function

```
CD3D11_SHADER_RESOURCE_VIEW_DESC::~CD3D11_SHADER_RESOURCE_VIEW_DESC()
```

AST · строки 3597–3597

```
3597 Пустое тело функции.
```

<a id="sym-2059447"></a>

## ID3D11ShaderResourceViewVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 3634 · prototype

```
BEGIN_INTERFACE ID3D11ShaderResourceViewVtbl::HRESULT(STDMETHODCALLTYPE * QueryInterface)
```

Явное объявление · строки 3634–3634

```
3634 Объявляет указатель на функцию в поле QueryInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059448"></a>

## ID3D11ShaderResourceViewVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 3640 · prototype

```
ID3D11ShaderResourceViewVtbl::ULONG(STDMETHODCALLTYPE * AddRef)
```

Явное объявление · строки 3640–3640

```
3640 Объявляет указатель на функцию в поле AddRef. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059449"></a>

## ID3D11ShaderResourceViewVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 3643 · prototype

```
ID3D11ShaderResourceViewVtbl::ULONG(STDMETHODCALLTYPE * Release)
```

Явное объявление · строки 3643–3643

```
3643 Объявляет указатель на функцию в поле Release. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059450"></a>

## ID3D11ShaderResourceViewVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 3651 · prototype

```
ID3D11ShaderResourceViewVtbl::HRESULT(STDMETHODCALLTYPE * GetPrivateData)
```

Явное объявление · строки 3651–3651

```
3651 Объявляет указатель на функцию в поле GetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059451"></a>

## ID3D11ShaderResourceViewVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 3660 · prototype

```
ID3D11ShaderResourceViewVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateData)
```

Явное объявление · строки 3660–3660

```
3660 Объявляет указатель на функцию в поле SetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059452"></a>

## ID3D11ShaderResourceViewVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 3669 · prototype

```
ID3D11ShaderResourceViewVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateDataInterface)
```

Явное объявление · строки 3669–3669

```
3669 Объявляет указатель на функцию в поле SetPrivateDataInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059453"></a>

## CD3D11_RENDER_TARGET_VIEW_DESC::CD3D11_RENDER_TARGET_VIEW_DESC

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 3820 · prototype

```
CD3D11_RENDER_TARGET_VIEW_DESC::CD3D11_RENDER_TARGET_VIEW_DESC()
```

Явное объявление · строки 3820–3820

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2059454"></a>

## CD3D11_RENDER_TARGET_VIEW_DESC::CD3D11_RENDER_TARGET_VIEW_DESC

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 3821 · function

```
CD3D11_RENDER_TARGET_VIEW_DESC::CD3D11_RENDER_TARGET_VIEW_DESC(const D3D11_RENDER_TARGET_VIEW_DESC & o)
```

AST · строки 3821–3823

```
3821 Инициализирует — : D3D11_RENDER_TARGET_VIEW_DESC( o )
3823 Пустое тело функции.
```

<a id="sym-2059455"></a>

## CD3D11_RENDER_TARGET_VIEW_DESC::CD3D11_RENDER_TARGET_VIEW_DESC

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 3824 · function

```
CD3D11_RENDER_TARGET_VIEW_DESC::CD3D11_RENDER_TARGET_VIEW_DESC(D3D11_RTV_DIMENSION viewDimension,DXGI_FORMAT format=DXGI_FORMAT_UNKNOWN,UINT mipSlice=0,UINT firstArraySlice=0,UINT arraySize=-1)
```

AST · строки 3824–3868

```
3831 Записывает в Format значение format
3832 Записывает в ViewDimension значение viewDimension
3833 Выбор ветви — switch (viewDimension)
3835   Ветка D3D11_RTV_DIMENSION_BUFFER
3836     Записывает в Buffer.FirstElement значение mipSlice
3837     Записывает в Buffer.NumElements значение firstArraySlice
3838     Выходит из ближайшего цикла или switch — break;
3839   Ветка D3D11_RTV_DIMENSION_TEXTURE1D
3840     Записывает в Texture1D.MipSlice значение mipSlice
3841     Выходит из ближайшего цикла или switch — break;
3842   Ветка D3D11_RTV_DIMENSION_TEXTURE1DARRAY
3843     Записывает в Texture1DArray.MipSlice значение mipSlice
3844     Записывает в Texture1DArray.FirstArraySlice значение firstArraySlice
3845     Записывает в Texture1DArray.ArraySize значение arraySize
3846     Выходит из ближайшего цикла или switch — break;
3847   Ветка D3D11_RTV_DIMENSION_TEXTURE2D
3848     Записывает в Texture2D.MipSlice значение mipSlice
3849     Выходит из ближайшего цикла или switch — break;
3850   Ветка D3D11_RTV_DIMENSION_TEXTURE2DARRAY
3851     Записывает в Texture2DArray.MipSlice значение mipSlice
3852     Записывает в Texture2DArray.FirstArraySlice значение firstArraySlice
3853     Записывает в Texture2DArray.ArraySize значение arraySize
3854     Выходит из ближайшего цикла или switch — break;
3855   Ветка D3D11_RTV_DIMENSION_TEXTURE2DMS
3856     Выходит из ближайшего цикла или switch — break;
3857   Ветка D3D11_RTV_DIMENSION_TEXTURE2DMSARRAY
3858     Записывает в Texture2DMSArray.FirstArraySlice значение firstArraySlice
3859     Записывает в Texture2DMSArray.ArraySize значение arraySize
3860     Выходит из ближайшего цикла или switch — break;
3861   Ветка D3D11_RTV_DIMENSION_TEXTURE3D
3862     Записывает в Texture3D.MipSlice значение mipSlice
3863     Записывает в Texture3D.FirstWSlice значение firstArraySlice
3864     Записывает в Texture3D.WSize значение arraySize
3865     Выходит из ближайшего цикла или switch — break;
3866   Ветка default
3866     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-2059456"></a>

## CD3D11_RENDER_TARGET_VIEW_DESC::CD3D11_RENDER_TARGET_VIEW_DESC

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 3869 · function

```
CD3D11_RENDER_TARGET_VIEW_DESC::CD3D11_RENDER_TARGET_VIEW_DESC(_In_ ID3D11Buffer *,DXGI_FORMAT format,UINT firstElement,UINT numElements)
```

AST · строки 3869–3879

```
3875 Записывает в Format значение format
3876 Записывает в ViewDimension значение D3D11_RTV_DIMENSION_BUFFER
3877 Записывает в Buffer.FirstElement значение firstElement
3878 Записывает в Buffer.NumElements значение numElements
```

<a id="sym-2059457"></a>

## CD3D11_RENDER_TARGET_VIEW_DESC::CD3D11_RENDER_TARGET_VIEW_DESC

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 3880 · function

```
CD3D11_RENDER_TARGET_VIEW_DESC::CD3D11_RENDER_TARGET_VIEW_DESC(_In_ ID3D11Texture1D * pTex1D,D3D11_RTV_DIMENSION viewDimension,DXGI_FORMAT format=DXGI_FORMAT_UNKNOWN,UINT mipSlice=0,UINT firstArraySlice=0,UINT arraySize=-1)
```

AST · строки 3880–3910

```
3888 Записывает в ViewDimension значение viewDimension
3889 Если (DXGI_FORMAT_UNKNOWN == format || (-1 == arraySize && D3D11_RTV_DIMENSION_TEXTURE1DARRAY == viewDimension))
3892   Объявляет — D3D11_TEXTURE1D_DESC TexDesc;
3893   Вызывает pTex1D->GetDesc( &TexDesc )
3894   Если (DXGI_FORMAT_UNKNOWN == format)
3894     Записывает в format значение TexDesc.Format
3895   Если (-1 == arraySize)
3895     Записывает в arraySize значение TexDesc.ArraySize - firstArraySlice
3897 Записывает в Format значение format
3898 Выбор ветви — switch (viewDimension)
3900   Ветка D3D11_RTV_DIMENSION_TEXTURE1D
3901     Записывает в Texture1D.MipSlice значение mipSlice
3902     Выходит из ближайшего цикла или switch — break;
3903   Ветка D3D11_RTV_DIMENSION_TEXTURE1DARRAY
3904     Записывает в Texture1DArray.MipSlice значение mipSlice
3905     Записывает в Texture1DArray.FirstArraySlice значение firstArraySlice
3906     Записывает в Texture1DArray.ArraySize значение arraySize
3907     Выходит из ближайшего цикла или switch — break;
3908   Ветка default
3908     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-2059458"></a>

## CD3D11_RENDER_TARGET_VIEW_DESC::CD3D11_RENDER_TARGET_VIEW_DESC

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 3911 · function

```
CD3D11_RENDER_TARGET_VIEW_DESC::CD3D11_RENDER_TARGET_VIEW_DESC(_In_ ID3D11Texture2D * pTex2D,D3D11_RTV_DIMENSION viewDimension,DXGI_FORMAT format=DXGI_FORMAT_UNKNOWN,UINT mipSlice=0,UINT firstArraySlice=0,UINT arraySize=-1)
```

AST · строки 3911–3949

```
3919 Записывает в ViewDimension значение viewDimension
3920 Если (DXGI_FORMAT_UNKNOWN == format || (-1 == arraySize && (D3D11_RTV_DIMENSION_TEXTURE2DARRAY == viewDimension || D3D11_RTV_DIMENSION_TEXTURE2DMSARRAY == viewDimension)))
3925   Объявляет — D3D11_TEXTURE2D_DESC TexDesc;
3926   Вызывает pTex2D->GetDesc( &TexDesc )
3927   Если (DXGI_FORMAT_UNKNOWN == format)
3927     Записывает в format значение TexDesc.Format
3928   Если (-1 == arraySize)
3928     Записывает в arraySize значение TexDesc.ArraySize - firstArraySlice
3930 Записывает в Format значение format
3931 Выбор ветви — switch (viewDimension)
3933   Ветка D3D11_RTV_DIMENSION_TEXTURE2D
3934     Записывает в Texture2D.MipSlice значение mipSlice
3935     Выходит из ближайшего цикла или switch — break;
3936   Ветка D3D11_RTV_DIMENSION_TEXTURE2DARRAY
3937     Записывает в Texture2DArray.MipSlice значение mipSlice
3938     Записывает в Texture2DArray.FirstArraySlice значение firstArraySlice
3939     Записывает в Texture2DArray.ArraySize значение arraySize
3940     Выходит из ближайшего цикла или switch — break;
3941   Ветка D3D11_RTV_DIMENSION_TEXTURE2DMS
3942     Выходит из ближайшего цикла или switch — break;
3943   Ветка D3D11_RTV_DIMENSION_TEXTURE2DMSARRAY
3944     Записывает в Texture2DMSArray.FirstArraySlice значение firstArraySlice
3945     Записывает в Texture2DMSArray.ArraySize значение arraySize
3946     Выходит из ближайшего цикла или switch — break;
3947   Ветка default
3947     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-2059459"></a>

## CD3D11_RENDER_TARGET_VIEW_DESC::CD3D11_RENDER_TARGET_VIEW_DESC

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 3950 · function

```
CD3D11_RENDER_TARGET_VIEW_DESC::CD3D11_RENDER_TARGET_VIEW_DESC(_In_ ID3D11Texture3D * pTex3D,DXGI_FORMAT format=DXGI_FORMAT_UNKNOWN,UINT mipSlice=0,UINT firstWSlice=0,UINT wSize=-1)
```

AST · строки 3950–3969

```
3957 Записывает в ViewDimension значение D3D11_RTV_DIMENSION_TEXTURE3D
3958 Если (DXGI_FORMAT_UNKNOWN == format || -1 == wSize)
3960   Объявляет — D3D11_TEXTURE3D_DESC TexDesc;
3961   Вызывает pTex3D->GetDesc( &TexDesc )
3962   Если (DXGI_FORMAT_UNKNOWN == format)
3962     Записывает в format значение TexDesc.Format
3963   Если (-1 == wSize)
3963     Записывает в wSize значение TexDesc.Depth - firstWSlice
3965 Записывает в Format значение format
3966 Записывает в Texture3D.MipSlice значение mipSlice
3967 Записывает в Texture3D.FirstWSlice значение firstWSlice
3968 Записывает в Texture3D.WSize значение wSize
```

<a id="sym-2059460"></a>

## CD3D11_RENDER_TARGET_VIEW_DESC::~CD3D11_RENDER_TARGET_VIEW_DESC

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 3970 · function

```
CD3D11_RENDER_TARGET_VIEW_DESC::~CD3D11_RENDER_TARGET_VIEW_DESC()
```

AST · строки 3970–3970

```
3970 Пустое тело функции.
```

<a id="sym-2059461"></a>

## ID3D11RenderTargetViewVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 4007 · prototype

```
BEGIN_INTERFACE ID3D11RenderTargetViewVtbl::HRESULT(STDMETHODCALLTYPE * QueryInterface)
```

Явное объявление · строки 4007–4007

```
4007 Объявляет указатель на функцию в поле QueryInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059462"></a>

## ID3D11RenderTargetViewVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 4013 · prototype

```
ID3D11RenderTargetViewVtbl::ULONG(STDMETHODCALLTYPE * AddRef)
```

Явное объявление · строки 4013–4013

```
4013 Объявляет указатель на функцию в поле AddRef. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059463"></a>

## ID3D11RenderTargetViewVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 4016 · prototype

```
ID3D11RenderTargetViewVtbl::ULONG(STDMETHODCALLTYPE * Release)
```

Явное объявление · строки 4016–4016

```
4016 Объявляет указатель на функцию в поле Release. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059464"></a>

## ID3D11RenderTargetViewVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 4024 · prototype

```
ID3D11RenderTargetViewVtbl::HRESULT(STDMETHODCALLTYPE * GetPrivateData)
```

Явное объявление · строки 4024–4024

```
4024 Объявляет указатель на функцию в поле GetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059465"></a>

## ID3D11RenderTargetViewVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 4033 · prototype

```
ID3D11RenderTargetViewVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateData)
```

Явное объявление · строки 4033–4033

```
4033 Объявляет указатель на функцию в поле SetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059466"></a>

## ID3D11RenderTargetViewVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 4042 · prototype

```
ID3D11RenderTargetViewVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateDataInterface)
```

Явное объявление · строки 4042–4042

```
4042 Объявляет указатель на функцию в поле SetPrivateDataInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059467"></a>

## CD3D11_VIEWPORT::CD3D11_VIEWPORT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 4120 · prototype

```
CD3D11_VIEWPORT::CD3D11_VIEWPORT()
```

Явное объявление · строки 4120–4120

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2059468"></a>

## CD3D11_VIEWPORT::CD3D11_VIEWPORT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 4121 · function

```
CD3D11_VIEWPORT::CD3D11_VIEWPORT(const D3D11_VIEWPORT & o)
```

AST · строки 4121–4123

```
4121 Инициализирует — : D3D11_VIEWPORT( o )
4123 Пустое тело функции.
```

<a id="sym-2059469"></a>

## CD3D11_VIEWPORT::CD3D11_VIEWPORT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 4124 · function

```
CD3D11_VIEWPORT::CD3D11_VIEWPORT(FLOAT topLeftX,FLOAT topLeftY,FLOAT width,FLOAT height,FLOAT minDepth=D3D11_MIN_DEPTH,FLOAT maxDepth=D3D11_MAX_DEPTH)
```

AST · строки 4124–4138

```
4132 Записывает в TopLeftX значение topLeftX
4133 Записывает в TopLeftY значение topLeftY
4134 Записывает в Width значение width
4135 Записывает в Height значение height
4136 Записывает в MinDepth значение minDepth
4137 Записывает в MaxDepth значение maxDepth
```

<a id="sym-2059470"></a>

## CD3D11_VIEWPORT::CD3D11_VIEWPORT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 4139 · function

```
CD3D11_VIEWPORT::CD3D11_VIEWPORT(_In_ ID3D11Buffer *,_In_ ID3D11RenderTargetView * pRTView,FLOAT topLeftX=0.0f,FLOAT minDepth=D3D11_MIN_DEPTH,FLOAT maxDepth=D3D11_MAX_DEPTH)
```

AST · строки 4139–4162

```
4146 Объявляет — D3D11_RENDER_TARGET_VIEW_DESC RTVDesc;
4147 Вызывает pRTView->GetDesc( &RTVDesc )
4148 Объявляет — UINT NumElements = 0;
4149 Выбор ветви — switch (RTVDesc.ViewDimension)
4151   Ветка D3D11_RTV_DIMENSION_BUFFER
4152     Записывает в NumElements значение RTVDesc.Buffer.NumElements
4153     Выходит из ближайшего цикла или switch — break;
4154   Ветка default
4154     Выходит из ближайшего цикла или switch — break;
4156 Записывает в TopLeftX значение topLeftX
4157 Записывает в TopLeftY значение 0.0f
4158 Записывает в Width значение NumElements - topLeftX
4159 Записывает в Height значение 1.0f
4160 Записывает в MinDepth значение minDepth
4161 Записывает в MaxDepth значение maxDepth
```

<a id="sym-2059471"></a>

## CD3D11_VIEWPORT::CD3D11_VIEWPORT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 4163 · function

```
CD3D11_VIEWPORT::CD3D11_VIEWPORT(_In_ ID3D11Texture1D * pTex1D,_In_ ID3D11RenderTargetView * pRTView,FLOAT topLeftX=0.0f,FLOAT minDepth=D3D11_MIN_DEPTH,FLOAT maxDepth=D3D11_MAX_DEPTH)
```

AST · строки 4163–4192

```
4170 Объявляет — D3D11_TEXTURE1D_DESC TexDesc;
4171 Вызывает pTex1D->GetDesc( &TexDesc )
4172 Объявляет — D3D11_RENDER_TARGET_VIEW_DESC RTVDesc;
4173 Вызывает pRTView->GetDesc( &RTVDesc )
4174 Объявляет — UINT MipSlice = 0;
4175 Выбор ветви — switch (RTVDesc.ViewDimension)
4177   Ветка D3D11_RTV_DIMENSION_TEXTURE1D
4178     Записывает в MipSlice значение RTVDesc.Texture1D.MipSlice
4179     Выходит из ближайшего цикла или switch — break;
4180   Ветка D3D11_RTV_DIMENSION_TEXTURE1DARRAY
4181     Записывает в MipSlice значение RTVDesc.Texture1DArray.MipSlice
4182     Выходит из ближайшего цикла или switch — break;
4183   Ветка default
4183     Выходит из ближайшего цикла или switch — break;
4185 Объявляет — const UINT SubResourceWidth = TexDesc.Width / (UINT( 1 ) << MipSlice);
4186 Записывает в TopLeftX значение topLeftX
4187 Записывает в TopLeftY значение 0.0f
4188 Записывает в Width значение (SubResourceWidth ? SubResourceWidth : 1) - topLeftX
4189 Записывает в Height значение 1.0f
4190 Записывает в MinDepth значение minDepth
4191 Записывает в MaxDepth значение maxDepth
```

<a id="sym-2059472"></a>

## CD3D11_VIEWPORT::CD3D11_VIEWPORT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 4193 · function

```
CD3D11_VIEWPORT::CD3D11_VIEWPORT(_In_ ID3D11Texture2D * pTex2D,_In_ ID3D11RenderTargetView * pRTView,FLOAT topLeftX=0.0f,FLOAT topLeftY=0.0f,FLOAT minDepth=D3D11_MIN_DEPTH,FLOAT maxDepth=D3D11_MAX_DEPTH)
```

AST · строки 4193–4227

```
4201 Объявляет — D3D11_TEXTURE2D_DESC TexDesc;
4202 Вызывает pTex2D->GetDesc( &TexDesc )
4203 Объявляет — D3D11_RENDER_TARGET_VIEW_DESC RTVDesc;
4204 Вызывает pRTView->GetDesc( &RTVDesc )
4205 Объявляет — UINT MipSlice = 0;
4206 Выбор ветви — switch (RTVDesc.ViewDimension)
4208   Ветка D3D11_RTV_DIMENSION_TEXTURE2D
4209     Записывает в MipSlice значение RTVDesc.Texture2D.MipSlice
4210     Выходит из ближайшего цикла или switch — break;
4211   Ветка D3D11_RTV_DIMENSION_TEXTURE2DARRAY
4212     Записывает в MipSlice значение RTVDesc.Texture2DArray.MipSlice
4213     Выходит из ближайшего цикла или switch — break;
4214   Ветка D3D11_RTV_DIMENSION_TEXTURE2DMS
4215   Ветка D3D11_RTV_DIMENSION_TEXTURE2DMSARRAY
4216     Выходит из ближайшего цикла или switch — break;
4217   Ветка default
4217     Выходит из ближайшего цикла или switch — break;
4219 Объявляет — const UINT SubResourceWidth = TexDesc.Width / (UINT( 1 ) << MipSlice);
4220 Объявляет — const UINT SubResourceHeight = TexDesc.Height / (UINT( 1 ) << MipSlice);
4221 Записывает в TopLeftX значение topLeftX
4222 Записывает в TopLeftY значение topLeftY
4223 Записывает в Width значение (SubResourceWidth ? SubResourceWidth : 1) - topLeftX
4224 Записывает в Height значение (SubResourceHeight ? SubResourceHeight : 1) - topLeftY
4225 Записывает в MinDepth значение minDepth
4226 Записывает в MaxDepth значение maxDepth
```

<a id="sym-2059473"></a>

## CD3D11_VIEWPORT::CD3D11_VIEWPORT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 4228 · function

```
CD3D11_VIEWPORT::CD3D11_VIEWPORT(_In_ ID3D11Texture3D * pTex3D,_In_ ID3D11RenderTargetView * pRTView,FLOAT topLeftX=0.0f,FLOAT topLeftY=0.0f,FLOAT minDepth=D3D11_MIN_DEPTH,FLOAT maxDepth=D3D11_MAX_DEPTH)
```

AST · строки 4228–4256

```
4236 Объявляет — D3D11_TEXTURE3D_DESC TexDesc;
4237 Вызывает pTex3D->GetDesc( &TexDesc )
4238 Объявляет — D3D11_RENDER_TARGET_VIEW_DESC RTVDesc;
4239 Вызывает pRTView->GetDesc( &RTVDesc )
4240 Объявляет — UINT MipSlice = 0;
4241 Выбор ветви — switch (RTVDesc.ViewDimension)
4243   Ветка D3D11_RTV_DIMENSION_TEXTURE3D
4244     Записывает в MipSlice значение RTVDesc.Texture3D.MipSlice
4245     Выходит из ближайшего цикла или switch — break;
4246   Ветка default
4246     Выходит из ближайшего цикла или switch — break;
4248 Объявляет — const UINT SubResourceWidth = TexDesc.Width / (UINT( 1 ) << MipSlice);
4249 Объявляет — const UINT SubResourceHeight = TexDesc.Height / (UINT( 1 ) << MipSlice);
4250 Записывает в TopLeftX значение topLeftX
4251 Записывает в TopLeftY значение topLeftY
4252 Записывает в Width значение (SubResourceWidth ? SubResourceWidth : 1) - topLeftX
4253 Записывает в Height значение (SubResourceHeight ? SubResourceHeight : 1) - topLeftY
4254 Записывает в MinDepth значение minDepth
4255 Записывает в MaxDepth значение maxDepth
```

<a id="sym-2059474"></a>

## CD3D11_VIEWPORT::~CD3D11_VIEWPORT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 4257 · function

```
CD3D11_VIEWPORT::~CD3D11_VIEWPORT()
```

AST · строки 4257–4257

```
4257 Пустое тело функции.
```

<a id="sym-2059475"></a>

## CD3D11_DEPTH_STENCIL_VIEW_DESC::CD3D11_DEPTH_STENCIL_VIEW_DESC

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 4323 · prototype

```
CD3D11_DEPTH_STENCIL_VIEW_DESC::CD3D11_DEPTH_STENCIL_VIEW_DESC()
```

Явное объявление · строки 4323–4323

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2059476"></a>

## CD3D11_DEPTH_STENCIL_VIEW_DESC::CD3D11_DEPTH_STENCIL_VIEW_DESC

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 4324 · function

```
CD3D11_DEPTH_STENCIL_VIEW_DESC::CD3D11_DEPTH_STENCIL_VIEW_DESC(const D3D11_DEPTH_STENCIL_VIEW_DESC & o)
```

AST · строки 4324–4326

```
4324 Инициализирует — : D3D11_DEPTH_STENCIL_VIEW_DESC( o )
4326 Пустое тело функции.
```

<a id="sym-2059477"></a>

## CD3D11_DEPTH_STENCIL_VIEW_DESC::CD3D11_DEPTH_STENCIL_VIEW_DESC

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 4327 · function

```
CD3D11_DEPTH_STENCIL_VIEW_DESC::CD3D11_DEPTH_STENCIL_VIEW_DESC(D3D11_DSV_DIMENSION viewDimension,DXGI_FORMAT format=DXGI_FORMAT_UNKNOWN,UINT mipSlice=0,UINT firstArraySlice=0,UINT arraySize=-1,UINT flags=0)
```

AST · строки 4327–4364

```
4335 Записывает в Format значение format
4336 Записывает в ViewDimension значение viewDimension
4337 Записывает в Flags значение flags
4338 Выбор ветви — switch (viewDimension)
4340   Ветка D3D11_DSV_DIMENSION_TEXTURE1D
4341     Записывает в Texture1D.MipSlice значение mipSlice
4342     Выходит из ближайшего цикла или switch — break;
4343   Ветка D3D11_DSV_DIMENSION_TEXTURE1DARRAY
4344     Записывает в Texture1DArray.MipSlice значение mipSlice
4345     Записывает в Texture1DArray.FirstArraySlice значение firstArraySlice
4346     Записывает в Texture1DArray.ArraySize значение arraySize
4347     Выходит из ближайшего цикла или switch — break;
4348   Ветка D3D11_DSV_DIMENSION_TEXTURE2D
4349     Записывает в Texture2D.MipSlice значение mipSlice
4350     Выходит из ближайшего цикла или switch — break;
4351   Ветка D3D11_DSV_DIMENSION_TEXTURE2DARRAY
4352     Записывает в Texture2DArray.MipSlice значение mipSlice
4353     Записывает в Texture2DArray.FirstArraySlice значение firstArraySlice
4354     Записывает в Texture2DArray.ArraySize значение arraySize
4355     Выходит из ближайшего цикла или switch — break;
4356   Ветка D3D11_DSV_DIMENSION_TEXTURE2DMS
4357     Выходит из ближайшего цикла или switch — break;
4358   Ветка D3D11_DSV_DIMENSION_TEXTURE2DMSARRAY
4359     Записывает в Texture2DMSArray.FirstArraySlice значение firstArraySlice
4360     Записывает в Texture2DMSArray.ArraySize значение arraySize
4361     Выходит из ближайшего цикла или switch — break;
4362   Ветка default
4362     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-2059478"></a>

## CD3D11_DEPTH_STENCIL_VIEW_DESC::CD3D11_DEPTH_STENCIL_VIEW_DESC

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 4365 · function

```
CD3D11_DEPTH_STENCIL_VIEW_DESC::CD3D11_DEPTH_STENCIL_VIEW_DESC(_In_ ID3D11Texture1D * pTex1D,D3D11_DSV_DIMENSION viewDimension,DXGI_FORMAT format=DXGI_FORMAT_UNKNOWN,UINT mipSlice=0,UINT firstArraySlice=0,UINT arraySize=-1,UINT flags=0)
```

AST · строки 4365–4397

```
4374 Записывает в ViewDimension значение viewDimension
4375 Записывает в Flags значение flags
4376 Если (DXGI_FORMAT_UNKNOWN == format || (-1 == arraySize && D3D11_DSV_DIMENSION_TEXTURE1DARRAY == viewDimension))
4379   Объявляет — D3D11_TEXTURE1D_DESC TexDesc;
4380   Вызывает pTex1D->GetDesc( &TexDesc )
4381   Если (DXGI_FORMAT_UNKNOWN == format)
4381     Записывает в format значение TexDesc.Format
4382   Если (-1 == arraySize)
4382     Записывает в arraySize значение TexDesc.ArraySize - firstArraySlice
4384 Записывает в Format значение format
4385 Выбор ветви — switch (viewDimension)
4387   Ветка D3D11_DSV_DIMENSION_TEXTURE1D
4388     Записывает в Texture1D.MipSlice значение mipSlice
4389     Выходит из ближайшего цикла или switch — break;
4390   Ветка D3D11_DSV_DIMENSION_TEXTURE1DARRAY
4391     Записывает в Texture1DArray.MipSlice значение mipSlice
4392     Записывает в Texture1DArray.FirstArraySlice значение firstArraySlice
4393     Записывает в Texture1DArray.ArraySize значение arraySize
4394     Выходит из ближайшего цикла или switch — break;
4395   Ветка default
4395     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-2059479"></a>

## CD3D11_DEPTH_STENCIL_VIEW_DESC::CD3D11_DEPTH_STENCIL_VIEW_DESC

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 4398 · function

```
CD3D11_DEPTH_STENCIL_VIEW_DESC::CD3D11_DEPTH_STENCIL_VIEW_DESC(_In_ ID3D11Texture2D * pTex2D,D3D11_DSV_DIMENSION viewDimension,DXGI_FORMAT format=DXGI_FORMAT_UNKNOWN,UINT mipSlice=0,UINT firstArraySlice=0,UINT arraySize=-1,UINT flags=0)
```

AST · строки 4398–4438

```
4407 Записывает в ViewDimension значение viewDimension
4408 Записывает в Flags значение flags
4409 Если (DXGI_FORMAT_UNKNOWN == format || (-1 == arraySize && (D3D11_DSV_DIMENSION_TEXTURE2DARRAY == viewDimension || D3D11_DSV_DIMENSION_TEXTURE2DMSARRAY == viewDimension)))
4414   Объявляет — D3D11_TEXTURE2D_DESC TexDesc;
4415   Вызывает pTex2D->GetDesc( &TexDesc )
4416   Если (DXGI_FORMAT_UNKNOWN == format)
4416     Записывает в format значение TexDesc.Format
4417   Если (-1 == arraySize)
4417     Записывает в arraySize значение TexDesc.ArraySize - firstArraySlice
4419 Записывает в Format значение format
4420 Выбор ветви — switch (viewDimension)
4422   Ветка D3D11_DSV_DIMENSION_TEXTURE2D
4423     Записывает в Texture2D.MipSlice значение mipSlice
4424     Выходит из ближайшего цикла или switch — break;
4425   Ветка D3D11_DSV_DIMENSION_TEXTURE2DARRAY
4426     Записывает в Texture2DArray.MipSlice значение mipSlice
4427     Записывает в Texture2DArray.FirstArraySlice значение firstArraySlice
4428     Записывает в Texture2DArray.ArraySize значение arraySize
4429     Выходит из ближайшего цикла или switch — break;
4430   Ветка D3D11_DSV_DIMENSION_TEXTURE2DMS
4431     Выходит из ближайшего цикла или switch — break;
4432   Ветка D3D11_DSV_DIMENSION_TEXTURE2DMSARRAY
4433     Записывает в Texture2DMSArray.FirstArraySlice значение firstArraySlice
4434     Записывает в Texture2DMSArray.ArraySize значение arraySize
4435     Выходит из ближайшего цикла или switch — break;
4436   Ветка default
4436     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-2059480"></a>

## CD3D11_DEPTH_STENCIL_VIEW_DESC::~CD3D11_DEPTH_STENCIL_VIEW_DESC

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 4439 · function

```
CD3D11_DEPTH_STENCIL_VIEW_DESC::~CD3D11_DEPTH_STENCIL_VIEW_DESC()
```

AST · строки 4439–4439

```
4439 Пустое тело функции.
```

<a id="sym-2059481"></a>

## ID3D11DepthStencilViewVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 4476 · prototype

```
BEGIN_INTERFACE ID3D11DepthStencilViewVtbl::HRESULT(STDMETHODCALLTYPE * QueryInterface)
```

Явное объявление · строки 4476–4476

```
4476 Объявляет указатель на функцию в поле QueryInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059482"></a>

## ID3D11DepthStencilViewVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 4482 · prototype

```
ID3D11DepthStencilViewVtbl::ULONG(STDMETHODCALLTYPE * AddRef)
```

Явное объявление · строки 4482–4482

```
4482 Объявляет указатель на функцию в поле AddRef. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059483"></a>

## ID3D11DepthStencilViewVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 4485 · prototype

```
ID3D11DepthStencilViewVtbl::ULONG(STDMETHODCALLTYPE * Release)
```

Явное объявление · строки 4485–4485

```
4485 Объявляет указатель на функцию в поле Release. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059484"></a>

## ID3D11DepthStencilViewVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 4493 · prototype

```
ID3D11DepthStencilViewVtbl::HRESULT(STDMETHODCALLTYPE * GetPrivateData)
```

Явное объявление · строки 4493–4493

```
4493 Объявляет указатель на функцию в поле GetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059485"></a>

## ID3D11DepthStencilViewVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 4502 · prototype

```
ID3D11DepthStencilViewVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateData)
```

Явное объявление · строки 4502–4502

```
4502 Объявляет указатель на функцию в поле SetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059486"></a>

## ID3D11DepthStencilViewVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 4511 · prototype

```
ID3D11DepthStencilViewVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateDataInterface)
```

Явное объявление · строки 4511–4511

```
4511 Объявляет указатель на функцию в поле SetPrivateDataInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059487"></a>

## CD3D11_UNORDERED_ACCESS_VIEW_DESC::CD3D11_UNORDERED_ACCESS_VIEW_DESC

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 4650 · prototype

```
CD3D11_UNORDERED_ACCESS_VIEW_DESC::CD3D11_UNORDERED_ACCESS_VIEW_DESC()
```

Явное объявление · строки 4650–4650

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2059488"></a>

## CD3D11_UNORDERED_ACCESS_VIEW_DESC::CD3D11_UNORDERED_ACCESS_VIEW_DESC

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 4651 · function

```
CD3D11_UNORDERED_ACCESS_VIEW_DESC::CD3D11_UNORDERED_ACCESS_VIEW_DESC(const D3D11_UNORDERED_ACCESS_VIEW_DESC & o)
```

AST · строки 4651–4653

```
4651 Инициализирует — : D3D11_UNORDERED_ACCESS_VIEW_DESC( o )
4653 Пустое тело функции.
```

<a id="sym-2059489"></a>

## CD3D11_UNORDERED_ACCESS_VIEW_DESC::CD3D11_UNORDERED_ACCESS_VIEW_DESC

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 4654 · function

```
CD3D11_UNORDERED_ACCESS_VIEW_DESC::CD3D11_UNORDERED_ACCESS_VIEW_DESC(D3D11_UAV_DIMENSION viewDimension,DXGI_FORMAT format=DXGI_FORMAT_UNKNOWN,UINT mipSlice=0,UINT firstArraySlice=0,UINT arraySize=-1,UINT flags=0)
```

AST · строки 4654–4694

```
4662 Записывает в Format значение format
4663 Записывает в ViewDimension значение viewDimension
4664 Выбор ветви — switch (viewDimension)
4666   Ветка D3D11_UAV_DIMENSION_BUFFER
4667     Записывает в Buffer.FirstElement значение mipSlice
4668     Записывает в Buffer.NumElements значение firstArraySlice
4669     Записывает в Buffer.Flags значение flags
4670     Выходит из ближайшего цикла или switch — break;
4671   Ветка D3D11_UAV_DIMENSION_TEXTURE1D
4672     Записывает в Texture1D.MipSlice значение mipSlice
4673     Выходит из ближайшего цикла или switch — break;
4674   Ветка D3D11_UAV_DIMENSION_TEXTURE1DARRAY
4675     Записывает в Texture1DArray.MipSlice значение mipSlice
4676     Записывает в Texture1DArray.FirstArraySlice значение firstArraySlice
4677     Записывает в Texture1DArray.ArraySize значение arraySize
4678     Выходит из ближайшего цикла или switch — break;
4679   Ветка D3D11_UAV_DIMENSION_TEXTURE2D
4680     Записывает в Texture2D.MipSlice значение mipSlice
4681     Выходит из ближайшего цикла или switch — break;
4682   Ветка D3D11_UAV_DIMENSION_TEXTURE2DARRAY
4683     Записывает в Texture2DArray.MipSlice значение mipSlice
4684     Записывает в Texture2DArray.FirstArraySlice значение firstArraySlice
4685     Записывает в Texture2DArray.ArraySize значение arraySize
4686     Выходит из ближайшего цикла или switch — break;
4687   Ветка D3D11_UAV_DIMENSION_TEXTURE3D
4688     Записывает в Texture3D.MipSlice значение mipSlice
4689     Записывает в Texture3D.FirstWSlice значение firstArraySlice
4690     Записывает в Texture3D.WSize значение arraySize
4691     Выходит из ближайшего цикла или switch — break;
4692   Ветка default
4692     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-2059490"></a>

## CD3D11_UNORDERED_ACCESS_VIEW_DESC::CD3D11_UNORDERED_ACCESS_VIEW_DESC

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 4695 · function

```
CD3D11_UNORDERED_ACCESS_VIEW_DESC::CD3D11_UNORDERED_ACCESS_VIEW_DESC(_In_ ID3D11Buffer *,DXGI_FORMAT format,UINT firstElement,UINT numElements,UINT flags=0)
```

AST · строки 4695–4707

```
4702 Записывает в Format значение format
4703 Записывает в ViewDimension значение D3D11_UAV_DIMENSION_BUFFER
4704 Записывает в Buffer.FirstElement значение firstElement
4705 Записывает в Buffer.NumElements значение numElements
4706 Записывает в Buffer.Flags значение flags
```

<a id="sym-2059491"></a>

## CD3D11_UNORDERED_ACCESS_VIEW_DESC::CD3D11_UNORDERED_ACCESS_VIEW_DESC

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 4708 · function

```
CD3D11_UNORDERED_ACCESS_VIEW_DESC::CD3D11_UNORDERED_ACCESS_VIEW_DESC(_In_ ID3D11Texture1D * pTex1D,D3D11_UAV_DIMENSION viewDimension,DXGI_FORMAT format=DXGI_FORMAT_UNKNOWN,UINT mipSlice=0,UINT firstArraySlice=0,UINT arraySize=-1)
```

AST · строки 4708–4738

```
4716 Записывает в ViewDimension значение viewDimension
4717 Если (DXGI_FORMAT_UNKNOWN == format || (-1 == arraySize && D3D11_UAV_DIMENSION_TEXTURE1DARRAY == viewDimension))
4720   Объявляет — D3D11_TEXTURE1D_DESC TexDesc;
4721   Вызывает pTex1D->GetDesc( &TexDesc )
4722   Если (DXGI_FORMAT_UNKNOWN == format)
4722     Записывает в format значение TexDesc.Format
4723   Если (-1 == arraySize)
4723     Записывает в arraySize значение TexDesc.ArraySize - firstArraySlice
4725 Записывает в Format значение format
4726 Выбор ветви — switch (viewDimension)
4728   Ветка D3D11_UAV_DIMENSION_TEXTURE1D
4729     Записывает в Texture1D.MipSlice значение mipSlice
4730     Выходит из ближайшего цикла или switch — break;
4731   Ветка D3D11_UAV_DIMENSION_TEXTURE1DARRAY
4732     Записывает в Texture1DArray.MipSlice значение mipSlice
4733     Записывает в Texture1DArray.FirstArraySlice значение firstArraySlice
4734     Записывает в Texture1DArray.ArraySize значение arraySize
4735     Выходит из ближайшего цикла или switch — break;
4736   Ветка default
4736     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-2059492"></a>

## CD3D11_UNORDERED_ACCESS_VIEW_DESC::CD3D11_UNORDERED_ACCESS_VIEW_DESC

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 4739 · function

```
CD3D11_UNORDERED_ACCESS_VIEW_DESC::CD3D11_UNORDERED_ACCESS_VIEW_DESC(_In_ ID3D11Texture2D * pTex2D,D3D11_UAV_DIMENSION viewDimension,DXGI_FORMAT format=DXGI_FORMAT_UNKNOWN,UINT mipSlice=0,UINT firstArraySlice=0,UINT arraySize=-1)
```

AST · строки 4739–4769

```
4747 Записывает в ViewDimension значение viewDimension
4748 Если (DXGI_FORMAT_UNKNOWN == format || (-1 == arraySize && D3D11_UAV_DIMENSION_TEXTURE2DARRAY == viewDimension))
4751   Объявляет — D3D11_TEXTURE2D_DESC TexDesc;
4752   Вызывает pTex2D->GetDesc( &TexDesc )
4753   Если (DXGI_FORMAT_UNKNOWN == format)
4753     Записывает в format значение TexDesc.Format
4754   Если (-1 == arraySize)
4754     Записывает в arraySize значение TexDesc.ArraySize - firstArraySlice
4756 Записывает в Format значение format
4757 Выбор ветви — switch (viewDimension)
4759   Ветка D3D11_UAV_DIMENSION_TEXTURE2D
4760     Записывает в Texture2D.MipSlice значение mipSlice
4761     Выходит из ближайшего цикла или switch — break;
4762   Ветка D3D11_UAV_DIMENSION_TEXTURE2DARRAY
4763     Записывает в Texture2DArray.MipSlice значение mipSlice
4764     Записывает в Texture2DArray.FirstArraySlice значение firstArraySlice
4765     Записывает в Texture2DArray.ArraySize значение arraySize
4766     Выходит из ближайшего цикла или switch — break;
4767   Ветка default
4767     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-2059493"></a>

## CD3D11_UNORDERED_ACCESS_VIEW_DESC::CD3D11_UNORDERED_ACCESS_VIEW_DESC

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 4770 · function

```
CD3D11_UNORDERED_ACCESS_VIEW_DESC::CD3D11_UNORDERED_ACCESS_VIEW_DESC(_In_ ID3D11Texture3D * pTex3D,DXGI_FORMAT format=DXGI_FORMAT_UNKNOWN,UINT mipSlice=0,UINT firstWSlice=0,UINT wSize=-1)
```

AST · строки 4770–4789

```
4777 Записывает в ViewDimension значение D3D11_UAV_DIMENSION_TEXTURE3D
4778 Если (DXGI_FORMAT_UNKNOWN == format || -1 == wSize)
4780   Объявляет — D3D11_TEXTURE3D_DESC TexDesc;
4781   Вызывает pTex3D->GetDesc( &TexDesc )
4782   Если (DXGI_FORMAT_UNKNOWN == format)
4782     Записывает в format значение TexDesc.Format
4783   Если (-1 == wSize)
4783     Записывает в wSize значение TexDesc.Depth - firstWSlice
4785 Записывает в Format значение format
4786 Записывает в Texture3D.MipSlice значение mipSlice
4787 Записывает в Texture3D.FirstWSlice значение firstWSlice
4788 Записывает в Texture3D.WSize значение wSize
```

<a id="sym-2059494"></a>

## CD3D11_UNORDERED_ACCESS_VIEW_DESC::~CD3D11_UNORDERED_ACCESS_VIEW_DESC

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 4790 · function

```
CD3D11_UNORDERED_ACCESS_VIEW_DESC::~CD3D11_UNORDERED_ACCESS_VIEW_DESC()
```

AST · строки 4790–4790

```
4790 Пустое тело функции.
```

<a id="sym-2059495"></a>

## ID3D11UnorderedAccessViewVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 4827 · prototype

```
BEGIN_INTERFACE ID3D11UnorderedAccessViewVtbl::HRESULT(STDMETHODCALLTYPE * QueryInterface)
```

Явное объявление · строки 4827–4827

```
4827 Объявляет указатель на функцию в поле QueryInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059496"></a>

## ID3D11UnorderedAccessViewVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 4833 · prototype

```
ID3D11UnorderedAccessViewVtbl::ULONG(STDMETHODCALLTYPE * AddRef)
```

Явное объявление · строки 4833–4833

```
4833 Объявляет указатель на функцию в поле AddRef. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059497"></a>

## ID3D11UnorderedAccessViewVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 4836 · prototype

```
ID3D11UnorderedAccessViewVtbl::ULONG(STDMETHODCALLTYPE * Release)
```

Явное объявление · строки 4836–4836

```
4836 Объявляет указатель на функцию в поле Release. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059498"></a>

## ID3D11UnorderedAccessViewVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 4844 · prototype

```
ID3D11UnorderedAccessViewVtbl::HRESULT(STDMETHODCALLTYPE * GetPrivateData)
```

Явное объявление · строки 4844–4844

```
4844 Объявляет указатель на функцию в поле GetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059499"></a>

## ID3D11UnorderedAccessViewVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 4853 · prototype

```
ID3D11UnorderedAccessViewVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateData)
```

Явное объявление · строки 4853–4853

```
4853 Объявляет указатель на функцию в поле SetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059500"></a>

## ID3D11UnorderedAccessViewVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 4862 · prototype

```
ID3D11UnorderedAccessViewVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateDataInterface)
```

Явное объявление · строки 4862–4862

```
4862 Объявляет указатель на функцию в поле SetPrivateDataInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059501"></a>

## ID3D11VertexShaderVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 4957 · prototype

```
BEGIN_INTERFACE ID3D11VertexShaderVtbl::HRESULT(STDMETHODCALLTYPE * QueryInterface)
```

Явное объявление · строки 4957–4957

```
4957 Объявляет указатель на функцию в поле QueryInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059502"></a>

## ID3D11VertexShaderVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 4963 · prototype

```
ID3D11VertexShaderVtbl::ULONG(STDMETHODCALLTYPE * AddRef)
```

Явное объявление · строки 4963–4963

```
4963 Объявляет указатель на функцию в поле AddRef. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059503"></a>

## ID3D11VertexShaderVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 4966 · prototype

```
ID3D11VertexShaderVtbl::ULONG(STDMETHODCALLTYPE * Release)
```

Явное объявление · строки 4966–4966

```
4966 Объявляет указатель на функцию в поле Release. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059504"></a>

## ID3D11VertexShaderVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 4974 · prototype

```
ID3D11VertexShaderVtbl::HRESULT(STDMETHODCALLTYPE * GetPrivateData)
```

Явное объявление · строки 4974–4974

```
4974 Объявляет указатель на функцию в поле GetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059505"></a>

## ID3D11VertexShaderVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 4983 · prototype

```
ID3D11VertexShaderVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateData)
```

Явное объявление · строки 4983–4983

```
4983 Объявляет указатель на функцию в поле SetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059506"></a>

## ID3D11VertexShaderVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 4992 · prototype

```
ID3D11VertexShaderVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateDataInterface)
```

Явное объявление · строки 4992–4992

```
4992 Объявляет указатель на функцию в поле SetPrivateDataInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059507"></a>

## ID3D11HullShaderVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 5070 · prototype

```
BEGIN_INTERFACE ID3D11HullShaderVtbl::HRESULT(STDMETHODCALLTYPE * QueryInterface)
```

Явное объявление · строки 5070–5070

```
5070 Объявляет указатель на функцию в поле QueryInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059508"></a>

## ID3D11HullShaderVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 5076 · prototype

```
ID3D11HullShaderVtbl::ULONG(STDMETHODCALLTYPE * AddRef)
```

Явное объявление · строки 5076–5076

```
5076 Объявляет указатель на функцию в поле AddRef. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059509"></a>

## ID3D11HullShaderVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 5079 · prototype

```
ID3D11HullShaderVtbl::ULONG(STDMETHODCALLTYPE * Release)
```

Явное объявление · строки 5079–5079

```
5079 Объявляет указатель на функцию в поле Release. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059510"></a>

## ID3D11HullShaderVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 5087 · prototype

```
ID3D11HullShaderVtbl::HRESULT(STDMETHODCALLTYPE * GetPrivateData)
```

Явное объявление · строки 5087–5087

```
5087 Объявляет указатель на функцию в поле GetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059511"></a>

## ID3D11HullShaderVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 5096 · prototype

```
ID3D11HullShaderVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateData)
```

Явное объявление · строки 5096–5096

```
5096 Объявляет указатель на функцию в поле SetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059512"></a>

## ID3D11HullShaderVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 5105 · prototype

```
ID3D11HullShaderVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateDataInterface)
```

Явное объявление · строки 5105–5105

```
5105 Объявляет указатель на функцию в поле SetPrivateDataInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059513"></a>

## ID3D11DomainShaderVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 5183 · prototype

```
BEGIN_INTERFACE ID3D11DomainShaderVtbl::HRESULT(STDMETHODCALLTYPE * QueryInterface)
```

Явное объявление · строки 5183–5183

```
5183 Объявляет указатель на функцию в поле QueryInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059514"></a>

## ID3D11DomainShaderVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 5189 · prototype

```
ID3D11DomainShaderVtbl::ULONG(STDMETHODCALLTYPE * AddRef)
```

Явное объявление · строки 5189–5189

```
5189 Объявляет указатель на функцию в поле AddRef. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059515"></a>

## ID3D11DomainShaderVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 5192 · prototype

```
ID3D11DomainShaderVtbl::ULONG(STDMETHODCALLTYPE * Release)
```

Явное объявление · строки 5192–5192

```
5192 Объявляет указатель на функцию в поле Release. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059516"></a>

## ID3D11DomainShaderVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 5200 · prototype

```
ID3D11DomainShaderVtbl::HRESULT(STDMETHODCALLTYPE * GetPrivateData)
```

Явное объявление · строки 5200–5200

```
5200 Объявляет указатель на функцию в поле GetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059517"></a>

## ID3D11DomainShaderVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 5209 · prototype

```
ID3D11DomainShaderVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateData)
```

Явное объявление · строки 5209–5209

```
5209 Объявляет указатель на функцию в поле SetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059518"></a>

## ID3D11DomainShaderVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 5218 · prototype

```
ID3D11DomainShaderVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateDataInterface)
```

Явное объявление · строки 5218–5218

```
5218 Объявляет указатель на функцию в поле SetPrivateDataInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059519"></a>

## ID3D11GeometryShaderVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 5296 · prototype

```
BEGIN_INTERFACE ID3D11GeometryShaderVtbl::HRESULT(STDMETHODCALLTYPE * QueryInterface)
```

Явное объявление · строки 5296–5296

```
5296 Объявляет указатель на функцию в поле QueryInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059520"></a>

## ID3D11GeometryShaderVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 5302 · prototype

```
ID3D11GeometryShaderVtbl::ULONG(STDMETHODCALLTYPE * AddRef)
```

Явное объявление · строки 5302–5302

```
5302 Объявляет указатель на функцию в поле AddRef. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059521"></a>

## ID3D11GeometryShaderVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 5305 · prototype

```
ID3D11GeometryShaderVtbl::ULONG(STDMETHODCALLTYPE * Release)
```

Явное объявление · строки 5305–5305

```
5305 Объявляет указатель на функцию в поле Release. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059522"></a>

## ID3D11GeometryShaderVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 5313 · prototype

```
ID3D11GeometryShaderVtbl::HRESULT(STDMETHODCALLTYPE * GetPrivateData)
```

Явное объявление · строки 5313–5313

```
5313 Объявляет указатель на функцию в поле GetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059523"></a>

## ID3D11GeometryShaderVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 5322 · prototype

```
ID3D11GeometryShaderVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateData)
```

Явное объявление · строки 5322–5322

```
5322 Объявляет указатель на функцию в поле SetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059524"></a>

## ID3D11GeometryShaderVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 5331 · prototype

```
ID3D11GeometryShaderVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateDataInterface)
```

Явное объявление · строки 5331–5331

```
5331 Объявляет указатель на функцию в поле SetPrivateDataInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059525"></a>

## ID3D11PixelShaderVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 5409 · prototype

```
BEGIN_INTERFACE ID3D11PixelShaderVtbl::HRESULT(STDMETHODCALLTYPE * QueryInterface)
```

Явное объявление · строки 5409–5409

```
5409 Объявляет указатель на функцию в поле QueryInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059526"></a>

## ID3D11PixelShaderVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 5415 · prototype

```
ID3D11PixelShaderVtbl::ULONG(STDMETHODCALLTYPE * AddRef)
```

Явное объявление · строки 5415–5415

```
5415 Объявляет указатель на функцию в поле AddRef. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059527"></a>

## ID3D11PixelShaderVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 5418 · prototype

```
ID3D11PixelShaderVtbl::ULONG(STDMETHODCALLTYPE * Release)
```

Явное объявление · строки 5418–5418

```
5418 Объявляет указатель на функцию в поле Release. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059528"></a>

## ID3D11PixelShaderVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 5426 · prototype

```
ID3D11PixelShaderVtbl::HRESULT(STDMETHODCALLTYPE * GetPrivateData)
```

Явное объявление · строки 5426–5426

```
5426 Объявляет указатель на функцию в поле GetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059529"></a>

## ID3D11PixelShaderVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 5435 · prototype

```
ID3D11PixelShaderVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateData)
```

Явное объявление · строки 5435–5435

```
5435 Объявляет указатель на функцию в поле SetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059530"></a>

## ID3D11PixelShaderVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 5444 · prototype

```
ID3D11PixelShaderVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateDataInterface)
```

Явное объявление · строки 5444–5444

```
5444 Объявляет указатель на функцию в поле SetPrivateDataInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059531"></a>

## ID3D11ComputeShaderVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 5522 · prototype

```
BEGIN_INTERFACE ID3D11ComputeShaderVtbl::HRESULT(STDMETHODCALLTYPE * QueryInterface)
```

Явное объявление · строки 5522–5522

```
5522 Объявляет указатель на функцию в поле QueryInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059532"></a>

## ID3D11ComputeShaderVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 5528 · prototype

```
ID3D11ComputeShaderVtbl::ULONG(STDMETHODCALLTYPE * AddRef)
```

Явное объявление · строки 5528–5528

```
5528 Объявляет указатель на функцию в поле AddRef. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059533"></a>

## ID3D11ComputeShaderVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 5531 · prototype

```
ID3D11ComputeShaderVtbl::ULONG(STDMETHODCALLTYPE * Release)
```

Явное объявление · строки 5531–5531

```
5531 Объявляет указатель на функцию в поле Release. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059534"></a>

## ID3D11ComputeShaderVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 5539 · prototype

```
ID3D11ComputeShaderVtbl::HRESULT(STDMETHODCALLTYPE * GetPrivateData)
```

Явное объявление · строки 5539–5539

```
5539 Объявляет указатель на функцию в поле GetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059535"></a>

## ID3D11ComputeShaderVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 5548 · prototype

```
ID3D11ComputeShaderVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateData)
```

Явное объявление · строки 5548–5548

```
5548 Объявляет указатель на функцию в поле SetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059536"></a>

## ID3D11ComputeShaderVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 5557 · prototype

```
ID3D11ComputeShaderVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateDataInterface)
```

Явное объявление · строки 5557–5557

```
5557 Объявляет указатель на функцию в поле SetPrivateDataInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059537"></a>

## ID3D11InputLayoutVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 5635 · prototype

```
BEGIN_INTERFACE ID3D11InputLayoutVtbl::HRESULT(STDMETHODCALLTYPE * QueryInterface)
```

Явное объявление · строки 5635–5635

```
5635 Объявляет указатель на функцию в поле QueryInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059538"></a>

## ID3D11InputLayoutVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 5641 · prototype

```
ID3D11InputLayoutVtbl::ULONG(STDMETHODCALLTYPE * AddRef)
```

Явное объявление · строки 5641–5641

```
5641 Объявляет указатель на функцию в поле AddRef. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059539"></a>

## ID3D11InputLayoutVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 5644 · prototype

```
ID3D11InputLayoutVtbl::ULONG(STDMETHODCALLTYPE * Release)
```

Явное объявление · строки 5644–5644

```
5644 Объявляет указатель на функцию в поле Release. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059540"></a>

## ID3D11InputLayoutVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 5652 · prototype

```
ID3D11InputLayoutVtbl::HRESULT(STDMETHODCALLTYPE * GetPrivateData)
```

Явное объявление · строки 5652–5652

```
5652 Объявляет указатель на функцию в поле GetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059541"></a>

## ID3D11InputLayoutVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 5661 · prototype

```
ID3D11InputLayoutVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateData)
```

Явное объявление · строки 5661–5661

```
5661 Объявляет указатель на функцию в поле SetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059542"></a>

## ID3D11InputLayoutVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 5670 · prototype

```
ID3D11InputLayoutVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateDataInterface)
```

Явное объявление · строки 5670–5670

```
5670 Объявляет указатель на функцию в поле SetPrivateDataInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059543"></a>

## CD3D11_SAMPLER_DESC::CD3D11_SAMPLER_DESC

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 5863 · prototype

```
CD3D11_SAMPLER_DESC::CD3D11_SAMPLER_DESC()
```

Явное объявление · строки 5863–5863

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2059544"></a>

## CD3D11_SAMPLER_DESC::CD3D11_SAMPLER_DESC

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 5864 · function

```
CD3D11_SAMPLER_DESC::CD3D11_SAMPLER_DESC(const D3D11_SAMPLER_DESC & o)
```

AST · строки 5864–5866

```
5864 Инициализирует — : D3D11_SAMPLER_DESC( o )
5866 Пустое тело функции.
```

<a id="sym-2059545"></a>

## CD3D11_SAMPLER_DESC::CD3D11_SAMPLER_DESC

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 5867 · function

```
CD3D11_SAMPLER_DESC::CD3D11_SAMPLER_DESC(CD3D11_DEFAULT)
```

AST · строки 5867–5882

```
5869 Записывает в Filter значение D3D11_FILTER_MIN_MAG_MIP_LINEAR
5870 Записывает в AddressU значение D3D11_TEXTURE_ADDRESS_CLAMP
5871 Записывает в AddressV значение D3D11_TEXTURE_ADDRESS_CLAMP
5872 Записывает в AddressW значение D3D11_TEXTURE_ADDRESS_CLAMP
5873 Записывает в MipLODBias значение 0
5874 Записывает в MaxAnisotropy значение 1
5875 Записывает в ComparisonFunc значение D3D11_COMPARISON_NEVER
5876 Записывает в BorderColor[ 0 ] значение 1.0f
5877 Записывает в BorderColor[ 1 ] значение 1.0f
5878 Записывает в BorderColor[ 2 ] значение 1.0f
5879 Записывает в BorderColor[ 3 ] значение 1.0f
5880 Записывает в MinLOD значение -3.402823466e+38F
5881 Записывает в MaxLOD значение 3.402823466e+38F
```

<a id="sym-2059546"></a>

## CD3D11_SAMPLER_DESC::~CD3D11_SAMPLER_DESC

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 5911 · function

```
CD3D11_SAMPLER_DESC::~CD3D11_SAMPLER_DESC()
```

AST · строки 5911–5911

```
5911 Пустое тело функции.
```

<a id="sym-2059547"></a>

## ID3D11SamplerStateVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 5948 · prototype

```
BEGIN_INTERFACE ID3D11SamplerStateVtbl::HRESULT(STDMETHODCALLTYPE * QueryInterface)
```

Явное объявление · строки 5948–5948

```
5948 Объявляет указатель на функцию в поле QueryInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059548"></a>

## ID3D11SamplerStateVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 5954 · prototype

```
ID3D11SamplerStateVtbl::ULONG(STDMETHODCALLTYPE * AddRef)
```

Явное объявление · строки 5954–5954

```
5954 Объявляет указатель на функцию в поле AddRef. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059549"></a>

## ID3D11SamplerStateVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 5957 · prototype

```
ID3D11SamplerStateVtbl::ULONG(STDMETHODCALLTYPE * Release)
```

Явное объявление · строки 5957–5957

```
5957 Объявляет указатель на функцию в поле Release. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059550"></a>

## ID3D11SamplerStateVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 5965 · prototype

```
ID3D11SamplerStateVtbl::HRESULT(STDMETHODCALLTYPE * GetPrivateData)
```

Явное объявление · строки 5965–5965

```
5965 Объявляет указатель на функцию в поле GetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059551"></a>

## ID3D11SamplerStateVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 5974 · prototype

```
ID3D11SamplerStateVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateData)
```

Явное объявление · строки 5974–5974

```
5974 Объявляет указатель на функцию в поле SetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059552"></a>

## ID3D11SamplerStateVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 5983 · prototype

```
ID3D11SamplerStateVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateDataInterface)
```

Явное объявление · строки 5983–5983

```
5983 Объявляет указатель на функцию в поле SetPrivateDataInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059553"></a>

## ID3D11AsynchronousVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 6132 · prototype

```
BEGIN_INTERFACE ID3D11AsynchronousVtbl::HRESULT(STDMETHODCALLTYPE * QueryInterface)
```

Явное объявление · строки 6132–6132

```
6132 Объявляет указатель на функцию в поле QueryInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059554"></a>

## ID3D11AsynchronousVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 6138 · prototype

```
ID3D11AsynchronousVtbl::ULONG(STDMETHODCALLTYPE * AddRef)
```

Явное объявление · строки 6138–6138

```
6138 Объявляет указатель на функцию в поле AddRef. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059555"></a>

## ID3D11AsynchronousVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 6141 · prototype

```
ID3D11AsynchronousVtbl::ULONG(STDMETHODCALLTYPE * Release)
```

Явное объявление · строки 6141–6141

```
6141 Объявляет указатель на функцию в поле Release. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059556"></a>

## ID3D11AsynchronousVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 6149 · prototype

```
ID3D11AsynchronousVtbl::HRESULT(STDMETHODCALLTYPE * GetPrivateData)
```

Явное объявление · строки 6149–6149

```
6149 Объявляет указатель на функцию в поле GetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059557"></a>

## ID3D11AsynchronousVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 6158 · prototype

```
ID3D11AsynchronousVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateData)
```

Явное объявление · строки 6158–6158

```
6158 Объявляет указатель на функцию в поле SetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059558"></a>

## ID3D11AsynchronousVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 6167 · prototype

```
ID3D11AsynchronousVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateDataInterface)
```

Явное объявление · строки 6167–6167

```
6167 Объявляет указатель на функцию в поле SetPrivateDataInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059559"></a>

## ID3D11AsynchronousVtbl::UINT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 6174 · prototype

```
ID3D11AsynchronousVtbl::UINT(STDMETHODCALLTYPE * GetDataSize)
```

Явное объявление · строки 6174–6174

```
6174 Объявляет указатель на функцию в поле GetDataSize. Тип результата — UINT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059560"></a>

## CD3D11_QUERY_DESC::CD3D11_QUERY_DESC

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 6273 · prototype

```
CD3D11_QUERY_DESC::CD3D11_QUERY_DESC()
```

Явное объявление · строки 6273–6273

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2059561"></a>

## CD3D11_QUERY_DESC::CD3D11_QUERY_DESC

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 6274 · function

```
CD3D11_QUERY_DESC::CD3D11_QUERY_DESC(const D3D11_QUERY_DESC & o)
```

AST · строки 6274–6276

```
6274 Инициализирует — : D3D11_QUERY_DESC( o )
6276 Пустое тело функции.
```

<a id="sym-2059562"></a>

## CD3D11_QUERY_DESC::CD3D11_QUERY_DESC

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 6277 · function

```
CD3D11_QUERY_DESC::CD3D11_QUERY_DESC(D3D11_QUERY query,UINT miscFlags=0)
```

AST · строки 6277–6283

```
6281 Записывает в Query значение query
6282 Записывает в MiscFlags значение miscFlags
```

<a id="sym-2059563"></a>

## CD3D11_QUERY_DESC::~CD3D11_QUERY_DESC

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 6284 · function

```
CD3D11_QUERY_DESC::~CD3D11_QUERY_DESC()
```

AST · строки 6284–6284

```
6284 Пустое тело функции.
```

<a id="sym-2059564"></a>

## ID3D11QueryVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 6321 · prototype

```
BEGIN_INTERFACE ID3D11QueryVtbl::HRESULT(STDMETHODCALLTYPE * QueryInterface)
```

Явное объявление · строки 6321–6321

```
6321 Объявляет указатель на функцию в поле QueryInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059565"></a>

## ID3D11QueryVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 6327 · prototype

```
ID3D11QueryVtbl::ULONG(STDMETHODCALLTYPE * AddRef)
```

Явное объявление · строки 6327–6327

```
6327 Объявляет указатель на функцию в поле AddRef. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059566"></a>

## ID3D11QueryVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 6330 · prototype

```
ID3D11QueryVtbl::ULONG(STDMETHODCALLTYPE * Release)
```

Явное объявление · строки 6330–6330

```
6330 Объявляет указатель на функцию в поле Release. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059567"></a>

## ID3D11QueryVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 6338 · prototype

```
ID3D11QueryVtbl::HRESULT(STDMETHODCALLTYPE * GetPrivateData)
```

Явное объявление · строки 6338–6338

```
6338 Объявляет указатель на функцию в поле GetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059568"></a>

## ID3D11QueryVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 6347 · prototype

```
ID3D11QueryVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateData)
```

Явное объявление · строки 6347–6347

```
6347 Объявляет указатель на функцию в поле SetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059569"></a>

## ID3D11QueryVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 6356 · prototype

```
ID3D11QueryVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateDataInterface)
```

Явное объявление · строки 6356–6356

```
6356 Объявляет указатель на функцию в поле SetPrivateDataInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059570"></a>

## ID3D11QueryVtbl::UINT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 6363 · prototype

```
ID3D11QueryVtbl::UINT(STDMETHODCALLTYPE * GetDataSize)
```

Явное объявление · строки 6363–6363

```
6363 Объявляет указатель на функцию в поле GetDataSize. Тип результата — UINT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059571"></a>

## ID3D11PredicateVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 6449 · prototype

```
BEGIN_INTERFACE ID3D11PredicateVtbl::HRESULT(STDMETHODCALLTYPE * QueryInterface)
```

Явное объявление · строки 6449–6449

```
6449 Объявляет указатель на функцию в поле QueryInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059572"></a>

## ID3D11PredicateVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 6455 · prototype

```
ID3D11PredicateVtbl::ULONG(STDMETHODCALLTYPE * AddRef)
```

Явное объявление · строки 6455–6455

```
6455 Объявляет указатель на функцию в поле AddRef. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059573"></a>

## ID3D11PredicateVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 6458 · prototype

```
ID3D11PredicateVtbl::ULONG(STDMETHODCALLTYPE * Release)
```

Явное объявление · строки 6458–6458

```
6458 Объявляет указатель на функцию в поле Release. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059574"></a>

## ID3D11PredicateVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 6466 · prototype

```
ID3D11PredicateVtbl::HRESULT(STDMETHODCALLTYPE * GetPrivateData)
```

Явное объявление · строки 6466–6466

```
6466 Объявляет указатель на функцию в поле GetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059575"></a>

## ID3D11PredicateVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 6475 · prototype

```
ID3D11PredicateVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateData)
```

Явное объявление · строки 6475–6475

```
6475 Объявляет указатель на функцию в поле SetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059576"></a>

## ID3D11PredicateVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 6484 · prototype

```
ID3D11PredicateVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateDataInterface)
```

Явное объявление · строки 6484–6484

```
6484 Объявляет указатель на функцию в поле SetPrivateDataInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059577"></a>

## ID3D11PredicateVtbl::UINT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 6491 · prototype

```
ID3D11PredicateVtbl::UINT(STDMETHODCALLTYPE * GetDataSize)
```

Явное объявление · строки 6491–6491

```
6491 Объявляет указатель на функцию в поле GetDataSize. Тип результата — UINT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059578"></a>

## CD3D11_COUNTER_DESC::CD3D11_COUNTER_DESC

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 6609 · prototype

```
CD3D11_COUNTER_DESC::CD3D11_COUNTER_DESC()
```

Явное объявление · строки 6609–6609

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2059579"></a>

## CD3D11_COUNTER_DESC::CD3D11_COUNTER_DESC

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 6610 · function

```
CD3D11_COUNTER_DESC::CD3D11_COUNTER_DESC(const D3D11_COUNTER_DESC & o)
```

AST · строки 6610–6612

```
6610 Инициализирует — : D3D11_COUNTER_DESC( o )
6612 Пустое тело функции.
```

<a id="sym-2059580"></a>

## CD3D11_COUNTER_DESC::CD3D11_COUNTER_DESC

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 6613 · function

```
CD3D11_COUNTER_DESC::CD3D11_COUNTER_DESC(D3D11_COUNTER counter,UINT miscFlags=0)
```

AST · строки 6613–6619

```
6617 Записывает в Counter значение counter
6618 Записывает в MiscFlags значение miscFlags
```

<a id="sym-2059581"></a>

## CD3D11_COUNTER_DESC::~CD3D11_COUNTER_DESC

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 6620 · function

```
CD3D11_COUNTER_DESC::~CD3D11_COUNTER_DESC()
```

AST · строки 6620–6620

```
6620 Пустое тело функции.
```

<a id="sym-2059582"></a>

## ID3D11CounterVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 6664 · prototype

```
BEGIN_INTERFACE ID3D11CounterVtbl::HRESULT(STDMETHODCALLTYPE * QueryInterface)
```

Явное объявление · строки 6664–6664

```
6664 Объявляет указатель на функцию в поле QueryInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059583"></a>

## ID3D11CounterVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 6670 · prototype

```
ID3D11CounterVtbl::ULONG(STDMETHODCALLTYPE * AddRef)
```

Явное объявление · строки 6670–6670

```
6670 Объявляет указатель на функцию в поле AddRef. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059584"></a>

## ID3D11CounterVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 6673 · prototype

```
ID3D11CounterVtbl::ULONG(STDMETHODCALLTYPE * Release)
```

Явное объявление · строки 6673–6673

```
6673 Объявляет указатель на функцию в поле Release. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059585"></a>

## ID3D11CounterVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 6681 · prototype

```
ID3D11CounterVtbl::HRESULT(STDMETHODCALLTYPE * GetPrivateData)
```

Явное объявление · строки 6681–6681

```
6681 Объявляет указатель на функцию в поле GetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059586"></a>

## ID3D11CounterVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 6690 · prototype

```
ID3D11CounterVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateData)
```

Явное объявление · строки 6690–6690

```
6690 Объявляет указатель на функцию в поле SetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059587"></a>

## ID3D11CounterVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 6699 · prototype

```
ID3D11CounterVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateDataInterface)
```

Явное объявление · строки 6699–6699

```
6699 Объявляет указатель на функцию в поле SetPrivateDataInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059588"></a>

## ID3D11CounterVtbl::UINT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 6706 · prototype

```
ID3D11CounterVtbl::UINT(STDMETHODCALLTYPE * GetDataSize)
```

Явное объявление · строки 6706–6706

```
6706 Объявляет указатель на функцию в поле GetDataSize. Тип результата — UINT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059589"></a>

## GetDesc

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 6821 · prototype

```
void STDMETHODCALLTYPE GetDesc(_Out_ D3D11_CLASS_INSTANCE_DESC * pDesc)
```

Явное объявление · строки 6821–6821

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059590"></a>

## GetInstanceName

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 6825 · prototype

```
void STDMETHODCALLTYPE GetInstanceName(_Out_writes_opt_ (* pBufferLength)LPSTR pInstanceName,_Inout_ SIZE_T * pBufferLength)
```

Явное объявление · строки 6825–6825

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059591"></a>

## GetTypeName

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 6831 · prototype

```
void STDMETHODCALLTYPE GetTypeName(_Out_writes_opt_ (* pBufferLength)LPSTR pTypeName,_Inout_ SIZE_T * pBufferLength)
```

Явное объявление · строки 6831–6831

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059592"></a>

## ID3D11ClassInstanceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 6846 · prototype

```
BEGIN_INTERFACE ID3D11ClassInstanceVtbl::HRESULT(STDMETHODCALLTYPE * QueryInterface)
```

Явное объявление · строки 6846–6846

```
6846 Объявляет указатель на функцию в поле QueryInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059593"></a>

## ID3D11ClassInstanceVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 6852 · prototype

```
ID3D11ClassInstanceVtbl::ULONG(STDMETHODCALLTYPE * AddRef)
```

Явное объявление · строки 6852–6852

```
6852 Объявляет указатель на функцию в поле AddRef. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059594"></a>

## ID3D11ClassInstanceVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 6855 · prototype

```
ID3D11ClassInstanceVtbl::ULONG(STDMETHODCALLTYPE * Release)
```

Явное объявление · строки 6855–6855

```
6855 Объявляет указатель на функцию в поле Release. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059595"></a>

## ID3D11ClassInstanceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 6863 · prototype

```
ID3D11ClassInstanceVtbl::HRESULT(STDMETHODCALLTYPE * GetPrivateData)
```

Явное объявление · строки 6863–6863

```
6863 Объявляет указатель на функцию в поле GetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059596"></a>

## ID3D11ClassInstanceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 6872 · prototype

```
ID3D11ClassInstanceVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateData)
```

Явное объявление · строки 6872–6872

```
6872 Объявляет указатель на функцию в поле SetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059597"></a>

## ID3D11ClassInstanceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 6881 · prototype

```
ID3D11ClassInstanceVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateDataInterface)
```

Явное объявление · строки 6881–6881

```
6881 Объявляет указатель на функцию в поле SetPrivateDataInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059598"></a>

## CreateClassInstance

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 6994 · prototype

```
HRESULT STDMETHODCALLTYPE CreateClassInstance(_In_ LPCSTR pClassTypeName,_In_ UINT ConstantBufferOffset,_In_ UINT ConstantVectorOffset,_In_ UINT TextureOffset,_In_ UINT SamplerOffset,_COM_Outptr_ ID3D11ClassInstance ** ppInstance)
```

Явное объявление · строки 6994–6994

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059599"></a>

## ID3D11ClassLinkageVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 7017 · prototype

```
BEGIN_INTERFACE ID3D11ClassLinkageVtbl::HRESULT(STDMETHODCALLTYPE * QueryInterface)
```

Явное объявление · строки 7017–7017

```
7017 Объявляет указатель на функцию в поле QueryInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059600"></a>

## ID3D11ClassLinkageVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 7023 · prototype

```
ID3D11ClassLinkageVtbl::ULONG(STDMETHODCALLTYPE * AddRef)
```

Явное объявление · строки 7023–7023

```
7023 Объявляет указатель на функцию в поле AddRef. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059601"></a>

## ID3D11ClassLinkageVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 7026 · prototype

```
ID3D11ClassLinkageVtbl::ULONG(STDMETHODCALLTYPE * Release)
```

Явное объявление · строки 7026–7026

```
7026 Объявляет указатель на функцию в поле Release. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059602"></a>

## ID3D11ClassLinkageVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 7034 · prototype

```
ID3D11ClassLinkageVtbl::HRESULT(STDMETHODCALLTYPE * GetPrivateData)
```

Явное объявление · строки 7034–7034

```
7034 Объявляет указатель на функцию в поле GetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059603"></a>

## ID3D11ClassLinkageVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 7043 · prototype

```
ID3D11ClassLinkageVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateData)
```

Явное объявление · строки 7043–7043

```
7043 Объявляет указатель на функцию в поле SetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059604"></a>

## ID3D11ClassLinkageVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 7052 · prototype

```
ID3D11ClassLinkageVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateDataInterface)
```

Явное объявление · строки 7052–7052

```
7052 Объявляет указатель на функцию в поле SetPrivateDataInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059605"></a>

## ID3D11ClassLinkageVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 7059 · prototype

```
ID3D11ClassLinkageVtbl::HRESULT(STDMETHODCALLTYPE * GetClassInstance)
```

Явное объявление · строки 7059–7059

```
7059 Объявляет указатель на функцию в поле GetClassInstance. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059606"></a>

## ID3D11ClassLinkageVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 7068 · prototype

```
ID3D11ClassLinkageVtbl::HRESULT(STDMETHODCALLTYPE * CreateClassInstance)
```

Явное объявление · строки 7068–7068

```
7068 Объявляет указатель на функцию в поле CreateClassInstance. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059607"></a>

## ID3D11CommandListVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 7162 · prototype

```
BEGIN_INTERFACE ID3D11CommandListVtbl::HRESULT(STDMETHODCALLTYPE * QueryInterface)
```

Явное объявление · строки 7162–7162

```
7162 Объявляет указатель на функцию в поле QueryInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059608"></a>

## ID3D11CommandListVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 7168 · prototype

```
ID3D11CommandListVtbl::ULONG(STDMETHODCALLTYPE * AddRef)
```

Явное объявление · строки 7168–7168

```
7168 Объявляет указатель на функцию в поле AddRef. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059609"></a>

## ID3D11CommandListVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 7171 · prototype

```
ID3D11CommandListVtbl::ULONG(STDMETHODCALLTYPE * Release)
```

Явное объявление · строки 7171–7171

```
7171 Объявляет указатель на функцию в поле Release. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059610"></a>

## ID3D11CommandListVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 7179 · prototype

```
ID3D11CommandListVtbl::HRESULT(STDMETHODCALLTYPE * GetPrivateData)
```

Явное объявление · строки 7179–7179

```
7179 Объявляет указатель на функцию в поле GetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059611"></a>

## ID3D11CommandListVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 7188 · prototype

```
ID3D11CommandListVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateData)
```

Явное объявление · строки 7188–7188

```
7188 Объявляет указатель на функцию в поле SetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059612"></a>

## ID3D11CommandListVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 7197 · prototype

```
ID3D11CommandListVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateDataInterface)
```

Явное объявление · строки 7197–7197

```
7197 Объявляет указатель на функцию в поле SetPrivateDataInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059613"></a>

## ID3D11CommandListVtbl::UINT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 7204 · prototype

```
ID3D11CommandListVtbl::UINT(STDMETHODCALLTYPE * GetContextFlags)
```

Явное объявление · строки 7204–7204

```
7204 Объявляет указатель на функцию в поле GetContextFlags. Тип результата — UINT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059614"></a>

## PSSetShader

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 7502 · prototype

```
void STDMETHODCALLTYPE PSSetShader(_In_opt_ ID3D11PixelShader * pPixelShader,_In_reads_opt_ (NumClassInstances)ID3D11ClassInstance * const * ppClassInstances,UINT NumClassInstances)
```

Явное объявление · строки 7502–7502

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059615"></a>

## VSSetShader

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 7517 · prototype

```
void STDMETHODCALLTYPE VSSetShader(_In_opt_ ID3D11VertexShader * pVertexShader,_In_reads_opt_ (NumClassInstances)ID3D11ClassInstance * const * ppClassInstances,UINT NumClassInstances)
```

Явное объявление · строки 7517–7517

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059616"></a>

## DrawIndexed

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 7524 · prototype

```
void STDMETHODCALLTYPE DrawIndexed(_In_ UINT IndexCount,_In_ UINT StartIndexLocation,_In_ INT BaseVertexLocation)
```

Явное объявление · строки 7524–7524

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059617"></a>

## Draw

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 7532 · prototype

```
void STDMETHODCALLTYPE Draw(_In_ UINT VertexCount,_In_ UINT StartVertexLocation)
```

Явное объявление · строки 7532–7532

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059618"></a>

## Map

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 7538 · prototype

```
HRESULT STDMETHODCALLTYPE Map(_In_ ID3D11Resource * pResource,_In_ UINT Subresource,_In_ D3D11_MAP MapType,_In_ UINT MapFlags,_Out_opt_ D3D11_MAPPED_SUBRESOURCE * pMappedResource)
```

Явное объявление · строки 7538–7538

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059619"></a>

## Unmap

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 7550 · prototype

```
void STDMETHODCALLTYPE Unmap(_In_ ID3D11Resource * pResource,_In_ UINT Subresource)
```

Явное объявление · строки 7550–7550

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059620"></a>

## IASetInputLayout

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 7564 · prototype

```
void STDMETHODCALLTYPE IASetInputLayout(_In_opt_ ID3D11InputLayout * pInputLayout)
```

Явное объявление · строки 7564–7564

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059621"></a>

## IASetIndexBuffer

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 7580 · prototype

```
void STDMETHODCALLTYPE IASetIndexBuffer(_In_opt_ ID3D11Buffer * pIndexBuffer,_In_ DXGI_FORMAT Format,_In_ UINT Offset)
```

Явное объявление · строки 7580–7580

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059622"></a>

## DrawIndexedInstanced

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 7588 · prototype

```
void STDMETHODCALLTYPE DrawIndexedInstanced(_In_ UINT IndexCountPerInstance,_In_ UINT InstanceCount,_In_ UINT StartIndexLocation,_In_ INT BaseVertexLocation,_In_ UINT StartInstanceLocation)
```

Явное объявление · строки 7588–7588

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059623"></a>

## DrawInstanced

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 7600 · prototype

```
void STDMETHODCALLTYPE DrawInstanced(_In_ UINT VertexCountPerInstance,_In_ UINT InstanceCount,_In_ UINT StartVertexLocation,_In_ UINT StartInstanceLocation)
```

Явное объявление · строки 7600–7600

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059624"></a>

## GSSetShader

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 7618 · prototype

```
void STDMETHODCALLTYPE GSSetShader(_In_opt_ ID3D11GeometryShader * pShader,_In_reads_opt_ (NumClassInstances)ID3D11ClassInstance * const * ppClassInstances,UINT NumClassInstances)
```

Явное объявление · строки 7618–7618

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059625"></a>

## IASetPrimitiveTopology

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 7625 · prototype

```
void STDMETHODCALLTYPE IASetPrimitiveTopology(_In_ D3D11_PRIMITIVE_TOPOLOGY Topology)
```

Явное объявление · строки 7625–7625

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059626"></a>

## Begin

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 7645 · prototype

```
void STDMETHODCALLTYPE Begin(_In_ ID3D11Asynchronous * pAsync)
```

Явное объявление · строки 7645–7645

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059627"></a>

## End

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 7649 · prototype

```
void STDMETHODCALLTYPE End(_In_ ID3D11Asynchronous * pAsync)
```

Явное объявление · строки 7649–7649

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059628"></a>

## GetData

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 7653 · prototype

```
HRESULT STDMETHODCALLTYPE GetData(_In_ ID3D11Asynchronous * pAsync,_Out_writes_bytes_opt_ (DataSize)void * pData,_In_ UINT DataSize,_In_ UINT GetDataFlags)
```

Явное объявление · строки 7653–7653

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059629"></a>

## SetPredication

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 7663 · prototype

```
void STDMETHODCALLTYPE SetPredication(_In_opt_ ID3D11Predicate * pPredicate,_In_ BOOL PredicateValue)
```

Явное объявление · строки 7663–7663

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059630"></a>

## OMSetBlendState

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 7709 · prototype

```
void STDMETHODCALLTYPE OMSetBlendState(_In_opt_ ID3D11BlendState * pBlendState,_In_opt_ const FLOAT BlendFactor[4],_In_ UINT SampleMask)
```

Явное объявление · строки 7709–7709

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059631"></a>

## OMSetDepthStencilState

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 7717 · prototype

```
void STDMETHODCALLTYPE OMSetDepthStencilState(_In_opt_ ID3D11DepthStencilState * pDepthStencilState,_In_ UINT StencilRef)
```

Явное объявление · строки 7717–7717

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059632"></a>

## DrawAuto

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 7731 · prototype

```
void STDMETHODCALLTYPE DrawAuto(void)
```

Явное объявление · строки 7731–7731

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059633"></a>

## DrawIndexedInstancedIndirect

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 7733 · prototype

```
void STDMETHODCALLTYPE DrawIndexedInstancedIndirect(_In_ ID3D11Buffer * pBufferForArgs,_In_ UINT AlignedByteOffsetForArgs)
```

Явное объявление · строки 7733–7733

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059634"></a>

## DrawInstancedIndirect

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 7739 · prototype

```
void STDMETHODCALLTYPE DrawInstancedIndirect(_In_ ID3D11Buffer * pBufferForArgs,_In_ UINT AlignedByteOffsetForArgs)
```

Явное объявление · строки 7739–7739

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059635"></a>

## Dispatch

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 7745 · prototype

```
void STDMETHODCALLTYPE Dispatch(_In_ UINT ThreadGroupCountX,_In_ UINT ThreadGroupCountY,_In_ UINT ThreadGroupCountZ)
```

Явное объявление · строки 7745–7745

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059636"></a>

## DispatchIndirect

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 7753 · prototype

```
void STDMETHODCALLTYPE DispatchIndirect(_In_ ID3D11Buffer * pBufferForArgs,_In_ UINT AlignedByteOffsetForArgs)
```

Явное объявление · строки 7753–7753

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059637"></a>

## RSSetState

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 7759 · prototype

```
void STDMETHODCALLTYPE RSSetState(_In_opt_ ID3D11RasterizerState * pRasterizerState)
```

Явное объявление · строки 7759–7759

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059638"></a>

## CopySubresourceRegion

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 7775 · prototype

```
void STDMETHODCALLTYPE CopySubresourceRegion(_In_ ID3D11Resource * pDstResource,_In_ UINT DstSubresource,_In_ UINT DstX,_In_ UINT DstY,_In_ UINT DstZ,_In_ ID3D11Resource * pSrcResource,_In_ UINT SrcSubresource,_In_opt_ const D3D11_BOX * pSrcBox)
```

Явное объявление · строки 7775–7775

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059639"></a>

## CopyResource

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 7793 · prototype

```
void STDMETHODCALLTYPE CopyResource(_In_ ID3D11Resource * pDstResource,_In_ ID3D11Resource * pSrcResource)
```

Явное объявление · строки 7793–7793

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059640"></a>

## UpdateSubresource

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 7799 · prototype

```
void STDMETHODCALLTYPE UpdateSubresource(_In_ ID3D11Resource * pDstResource,_In_ UINT DstSubresource,_In_opt_ const D3D11_BOX * pDstBox,_In_ const void * pSrcData,_In_ UINT SrcRowPitch,_In_ UINT SrcDepthPitch)
```

Явное объявление · строки 7799–7799

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059641"></a>

## CopyStructureCount

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 7813 · prototype

```
void STDMETHODCALLTYPE CopyStructureCount(_In_ ID3D11Buffer * pDstBuffer,_In_ UINT DstAlignedByteOffset,_In_ ID3D11UnorderedAccessView * pSrcView)
```

Явное объявление · строки 7813–7813

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059642"></a>

## ClearRenderTargetView

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 7821 · prototype

```
void STDMETHODCALLTYPE ClearRenderTargetView(_In_ ID3D11RenderTargetView * pRenderTargetView,_In_ const FLOAT ColorRGBA[4])
```

Явное объявление · строки 7821–7821

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059643"></a>

## ClearUnorderedAccessViewUint

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 7827 · prototype

```
void STDMETHODCALLTYPE ClearUnorderedAccessViewUint(_In_ ID3D11UnorderedAccessView * pUnorderedAccessView,_In_ const UINT Values[4])
```

Явное объявление · строки 7827–7827

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059644"></a>

## ClearUnorderedAccessViewFloat

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 7833 · prototype

```
void STDMETHODCALLTYPE ClearUnorderedAccessViewFloat(_In_ ID3D11UnorderedAccessView * pUnorderedAccessView,_In_ const FLOAT Values[4])
```

Явное объявление · строки 7833–7833

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059645"></a>

## ClearDepthStencilView

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 7839 · prototype

```
void STDMETHODCALLTYPE ClearDepthStencilView(_In_ ID3D11DepthStencilView * pDepthStencilView,_In_ UINT ClearFlags,_In_ FLOAT Depth,_In_ UINT8 Stencil)
```

Явное объявление · строки 7839–7839

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059646"></a>

## GenerateMips

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 7849 · prototype

```
void STDMETHODCALLTYPE GenerateMips(_In_ ID3D11ShaderResourceView * pShaderResourceView)
```

Явное объявление · строки 7849–7849

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059647"></a>

## SetResourceMinLOD

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 7853 · prototype

```
void STDMETHODCALLTYPE SetResourceMinLOD(_In_ ID3D11Resource * pResource,FLOAT MinLOD)
```

Явное объявление · строки 7853–7853

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059648"></a>

## GetResourceMinLOD

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 7858 · prototype

```
FLOAT STDMETHODCALLTYPE GetResourceMinLOD(_In_ ID3D11Resource * pResource)
```

Явное объявление · строки 7858–7858

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059649"></a>

## ResolveSubresource

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 7862 · prototype

```
void STDMETHODCALLTYPE ResolveSubresource(_In_ ID3D11Resource * pDstResource,_In_ UINT DstSubresource,_In_ ID3D11Resource * pSrcResource,_In_ UINT SrcSubresource,_In_ DXGI_FORMAT Format)
```

Явное объявление · строки 7862–7862

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059650"></a>

## ExecuteCommandList

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 7874 · prototype

```
void STDMETHODCALLTYPE ExecuteCommandList(_In_ ID3D11CommandList * pCommandList,BOOL RestoreContextState)
```

Явное объявление · строки 7874–7874

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059651"></a>

## HSSetShader

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 7887 · prototype

```
void STDMETHODCALLTYPE HSSetShader(_In_opt_ ID3D11HullShader * pHullShader,_In_reads_opt_ (NumClassInstances)ID3D11ClassInstance * const * ppClassInstances,UINT NumClassInstances)
```

Явное объявление · строки 7887–7887

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059652"></a>

## DSSetShader

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 7918 · prototype

```
void STDMETHODCALLTYPE DSSetShader(_In_opt_ ID3D11DomainShader * pDomainShader,_In_reads_opt_ (NumClassInstances)ID3D11ClassInstance * const * ppClassInstances,UINT NumClassInstances)
```

Явное объявление · строки 7918–7918

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059653"></a>

## CSSetShader

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 7959 · prototype

```
void STDMETHODCALLTYPE CSSetShader(_In_opt_ ID3D11ComputeShader * pComputeShader,_In_reads_opt_ (NumClassInstances)ID3D11ClassInstance * const * ppClassInstances,UINT NumClassInstances)
```

Явное объявление · строки 7959–7959

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059654"></a>

## PSGetShader

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 7998 · prototype

```
void STDMETHODCALLTYPE PSGetShader(_Outptr_result_maybenull_ ID3D11PixelShader ** ppPixelShader,_Out_writes_opt_ (* pNumClassInstances)ID3D11ClassInstance ** ppClassInstances,_Inout_opt_ UINT * pNumClassInstances)
```

Явное объявление · строки 7998–7998

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059655"></a>

## VSGetShader

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 8014 · prototype

```
void STDMETHODCALLTYPE VSGetShader(_Outptr_result_maybenull_ ID3D11VertexShader ** ppVertexShader,_Out_writes_opt_ (* pNumClassInstances)ID3D11ClassInstance ** ppClassInstances,_Inout_opt_ UINT * pNumClassInstances)
```

Явное объявление · строки 8014–8014

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059656"></a>

## IAGetInputLayout

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 8030 · prototype

```
void STDMETHODCALLTYPE IAGetInputLayout(_Outptr_result_maybenull_ ID3D11InputLayout ** ppInputLayout)
```

Явное объявление · строки 8030–8030

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059657"></a>

## IAGetIndexBuffer

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 8046 · prototype

```
void STDMETHODCALLTYPE IAGetIndexBuffer(_Outptr_opt_result_maybenull_ ID3D11Buffer ** pIndexBuffer,_Out_opt_ DXGI_FORMAT * Format,_Out_opt_ UINT * Offset)
```

Явное объявление · строки 8046–8046

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059658"></a>

## GSGetShader

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 8062 · prototype

```
void STDMETHODCALLTYPE GSGetShader(_Outptr_result_maybenull_ ID3D11GeometryShader ** ppGeometryShader,_Out_writes_opt_ (* pNumClassInstances)ID3D11ClassInstance ** ppClassInstances,_Inout_opt_ UINT * pNumClassInstances)
```

Явное объявление · строки 8062–8062

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059659"></a>

## IAGetPrimitiveTopology

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 8070 · prototype

```
void STDMETHODCALLTYPE IAGetPrimitiveTopology(_Out_ D3D11_PRIMITIVE_TOPOLOGY * pTopology)
```

Явное объявление · строки 8070–8070

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059660"></a>

## GetPredication

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 8090 · prototype

```
void STDMETHODCALLTYPE GetPredication(_Outptr_opt_result_maybenull_ ID3D11Predicate ** ppPredicate,_Out_opt_ BOOL * pPredicateValue)
```

Явное объявление · строки 8090–8090

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059661"></a>

## OMGetBlendState

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 8134 · prototype

```
void STDMETHODCALLTYPE OMGetBlendState(_Outptr_opt_result_maybenull_ ID3D11BlendState ** ppBlendState,_Out_opt_ FLOAT BlendFactor[4],_Out_opt_ UINT * pSampleMask)
```

Явное объявление · строки 8134–8134

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059662"></a>

## OMGetDepthStencilState

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 8142 · prototype

```
void STDMETHODCALLTYPE OMGetDepthStencilState(_Outptr_opt_result_maybenull_ ID3D11DepthStencilState ** ppDepthStencilState,_Out_opt_ UINT * pStencilRef)
```

Явное объявление · строки 8142–8142

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059663"></a>

## RSGetState

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 8154 · prototype

```
void STDMETHODCALLTYPE RSGetState(_Outptr_result_maybenull_ ID3D11RasterizerState ** ppRasterizerState)
```

Явное объявление · строки 8154–8154

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059664"></a>

## RSGetViewports

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 8158 · prototype

```
void STDMETHODCALLTYPE RSGetViewports(_Inout_ UINT * pNumViewports,_Out_writes_opt_ (* pNumViewports)D3D11_VIEWPORT * pViewports)
```

Явное объявление · строки 8158–8158

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059665"></a>

## RSGetScissorRects

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 8164 · prototype

```
void STDMETHODCALLTYPE RSGetScissorRects(_Inout_ UINT * pNumRects,_Out_writes_opt_ (* pNumRects)D3D11_RECT * pRects)
```

Явное объявление · строки 8164–8164

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059666"></a>

## HSGetShader

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 8178 · prototype

```
void STDMETHODCALLTYPE HSGetShader(_Outptr_result_maybenull_ ID3D11HullShader ** ppHullShader,_Out_writes_opt_ (* pNumClassInstances)ID3D11ClassInstance ** ppClassInstances,_Inout_opt_ UINT * pNumClassInstances)
```

Явное объявление · строки 8178–8178

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059667"></a>

## DSGetShader

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 8210 · prototype

```
void STDMETHODCALLTYPE DSGetShader(_Outptr_result_maybenull_ ID3D11DomainShader ** ppDomainShader,_Out_writes_opt_ (* pNumClassInstances)ID3D11ClassInstance ** ppClassInstances,_Inout_opt_ UINT * pNumClassInstances)
```

Явное объявление · строки 8210–8210

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059668"></a>

## CSGetShader

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 8250 · prototype

```
void STDMETHODCALLTYPE CSGetShader(_Outptr_result_maybenull_ ID3D11ComputeShader ** ppComputeShader,_Out_writes_opt_ (* pNumClassInstances)ID3D11ClassInstance ** ppClassInstances,_Inout_opt_ UINT * pNumClassInstances)
```

Явное объявление · строки 8250–8250

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059669"></a>

## ClearState

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 8274 · prototype

```
void STDMETHODCALLTYPE ClearState(void)
```

Явное объявление · строки 8274–8274

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059670"></a>

## Flush

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 8276 · prototype

```
void STDMETHODCALLTYPE Flush(void)
```

Явное объявление · строки 8276–8276

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059671"></a>

## GetType

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 8278 · prototype

```
D3D11_DEVICE_CONTEXT_TYPE STDMETHODCALLTYPE GetType(void)
```

Явное объявление · строки 8278–8278

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059672"></a>

## GetContextFlags

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 8280 · prototype

```
UINT STDMETHODCALLTYPE GetContextFlags(void)
```

Явное объявление · строки 8280–8280

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059673"></a>

## FinishCommandList

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 8282 · prototype

```
HRESULT STDMETHODCALLTYPE FinishCommandList(BOOL RestoreDeferredContextState,_COM_Outptr_opt_ ID3D11CommandList ** ppCommandList)
```

Явное объявление · строки 8282–8282

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059674"></a>

## ID3D11DeviceContextVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 8296 · prototype

```
BEGIN_INTERFACE ID3D11DeviceContextVtbl::HRESULT(STDMETHODCALLTYPE * QueryInterface)
```

Явное объявление · строки 8296–8296

```
8296 Объявляет указатель на функцию в поле QueryInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059675"></a>

## ID3D11DeviceContextVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 8302 · prototype

```
ID3D11DeviceContextVtbl::ULONG(STDMETHODCALLTYPE * AddRef)
```

Явное объявление · строки 8302–8302

```
8302 Объявляет указатель на функцию в поле AddRef. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059676"></a>

## ID3D11DeviceContextVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 8305 · prototype

```
ID3D11DeviceContextVtbl::ULONG(STDMETHODCALLTYPE * Release)
```

Явное объявление · строки 8305–8305

```
8305 Объявляет указатель на функцию в поле Release. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059677"></a>

## ID3D11DeviceContextVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 8313 · prototype

```
ID3D11DeviceContextVtbl::HRESULT(STDMETHODCALLTYPE * GetPrivateData)
```

Явное объявление · строки 8313–8313

```
8313 Объявляет указатель на функцию в поле GetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059678"></a>

## ID3D11DeviceContextVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 8322 · prototype

```
ID3D11DeviceContextVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateData)
```

Явное объявление · строки 8322–8322

```
8322 Объявляет указатель на функцию в поле SetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059679"></a>

## ID3D11DeviceContextVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 8331 · prototype

```
ID3D11DeviceContextVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateDataInterface)
```

Явное объявление · строки 8331–8331

```
8331 Объявляет указатель на функцию в поле SetPrivateDataInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059680"></a>

## ID3D11DeviceContextVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 8397 · prototype

```
ID3D11DeviceContextVtbl::HRESULT(STDMETHODCALLTYPE * Map)
```

Явное объявление · строки 8397–8397

```
8397 Объявляет указатель на функцию в поле Map. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059681"></a>

## ID3D11DeviceContextVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 8527 · prototype

```
ID3D11DeviceContextVtbl::HRESULT(STDMETHODCALLTYPE * GetData)
```

Явное объявление · строки 8527–8527

```
8527 Объявляет указатель на функцию в поле GetData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059682"></a>

## ID3D11DeviceContextVtbl::FLOAT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 8759 · prototype

```
ID3D11DeviceContextVtbl::FLOAT(STDMETHODCALLTYPE * GetResourceMinLOD)
```

Явное объявление · строки 8759–8759

```
8759 Объявляет указатель на функцию в поле GetResourceMinLOD. Тип результата — FLOAT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059683"></a>

## ID3D11DeviceContextVtbl::D3D11_DEVICE_CONTEXT_TYPE

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 9235 · prototype

```
ID3D11DeviceContextVtbl::D3D11_DEVICE_CONTEXT_TYPE(STDMETHODCALLTYPE * GetType)
```

Явное объявление · строки 9235–9235

```
9235 Объявляет указатель на функцию в поле GetType. Тип результата — D3D11_DEVICE_CONTEXT_TYPE. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059684"></a>

## ID3D11DeviceContextVtbl::UINT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 9238 · prototype

```
ID3D11DeviceContextVtbl::UINT(STDMETHODCALLTYPE * GetContextFlags)
```

Явное объявление · строки 9238–9238

```
9238 Объявляет указатель на функцию в поле GetContextFlags. Тип результата — UINT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059685"></a>

## ID3D11DeviceContextVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 9241 · prototype

```
ID3D11DeviceContextVtbl::HRESULT(STDMETHODCALLTYPE * FinishCommandList)
```

Явное объявление · строки 9241–9241

```
9241 Объявляет указатель на функцию в поле FinishCommandList. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059686"></a>

## D3D11_VIDEO_DECODER_BUFFER_DESC::_Field_size_opt_

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 9736 · prototype

```
D3D11_VIDEO_DECODER_BUFFER_DESC::_Field_size_opt_(IVSize)
```

[Одноимённые определения макроса](macros.md#macro-2064)

Комментарий исходника

```
[annotation]
```

<a id="sym-2059687"></a>

## D3D11_VIDEO_DECODER_EXTENSION::_Field_size_

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 9746 · prototype

```
D3D11_VIDEO_DECODER_EXTENSION::_Field_size_(PrivateInputDataSize)
```

[Одноимённые определения макроса](macros.md#macro-2062)

Комментарий исходника

```
[annotation]
```

<a id="sym-2059688"></a>

## D3D11_VIDEO_DECODER_EXTENSION::_Field_size_

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 9749 · prototype

```
D3D11_VIDEO_DECODER_EXTENSION::_Field_size_(PrivateOutputDataSize)
```

[Одноимённые определения макроса](macros.md#macro-2062)

Комментарий исходника

```
[annotation]
```

<a id="sym-2059689"></a>

## D3D11_VIDEO_DECODER_EXTENSION::_Field_size_opt_

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 9753 · prototype

```
D3D11_VIDEO_DECODER_EXTENSION::_Field_size_opt_(ResourceCount)
```

[Одноимённые определения макроса](macros.md#macro-2064)

Комментарий исходника

```
[annotation]
```

<a id="sym-2059690"></a>

## GetDriverHandle

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 9782 · prototype

```
HRESULT STDMETHODCALLTYPE GetDriverHandle(_Out_ HANDLE * pDriverHandle)
```

Явное объявление · строки 9782–9782

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059691"></a>

## ID3D11VideoDecoderVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 9795 · prototype

```
BEGIN_INTERFACE ID3D11VideoDecoderVtbl::HRESULT(STDMETHODCALLTYPE * QueryInterface)
```

Явное объявление · строки 9795–9795

```
9795 Объявляет указатель на функцию в поле QueryInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059692"></a>

## ID3D11VideoDecoderVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 9801 · prototype

```
ID3D11VideoDecoderVtbl::ULONG(STDMETHODCALLTYPE * AddRef)
```

Явное объявление · строки 9801–9801

```
9801 Объявляет указатель на функцию в поле AddRef. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059693"></a>

## ID3D11VideoDecoderVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 9804 · prototype

```
ID3D11VideoDecoderVtbl::ULONG(STDMETHODCALLTYPE * Release)
```

Явное объявление · строки 9804–9804

```
9804 Объявляет указатель на функцию в поле Release. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059694"></a>

## ID3D11VideoDecoderVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 9812 · prototype

```
ID3D11VideoDecoderVtbl::HRESULT(STDMETHODCALLTYPE * GetPrivateData)
```

Явное объявление · строки 9812–9812

```
9812 Объявляет указатель на функцию в поле GetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059695"></a>

## ID3D11VideoDecoderVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 9821 · prototype

```
ID3D11VideoDecoderVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateData)
```

Явное объявление · строки 9821–9821

```
9821 Объявляет указатель на функцию в поле SetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059696"></a>

## ID3D11VideoDecoderVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 9830 · prototype

```
ID3D11VideoDecoderVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateDataInterface)
```

Явное объявление · строки 9830–9830

```
9830 Объявляет указатель на функцию в поле SetPrivateDataInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059697"></a>

## ID3D11VideoDecoderVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 9837 · prototype

```
ID3D11VideoDecoderVtbl::HRESULT(STDMETHODCALLTYPE * GetCreationParameters)
```

Явное объявление · строки 9837–9837

```
9837 Объявляет указатель на функцию в поле GetCreationParameters. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059698"></a>

## ID3D11VideoDecoderVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 9844 · prototype

```
ID3D11VideoDecoderVtbl::HRESULT(STDMETHODCALLTYPE * GetDriverHandle)
```

Явное объявление · строки 9844–9844

```
9844 Объявляет указатель на функцию в поле GetDriverHandle. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059699"></a>

## CheckVideoProcessorFormat

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 10147 · prototype

```
HRESULT STDMETHODCALLTYPE CheckVideoProcessorFormat(_In_ DXGI_FORMAT Format,_Out_ UINT * pFlags)
```

Явное объявление · строки 10147–10147

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059700"></a>

## GetVideoProcessorCaps

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 10153 · prototype

```
HRESULT STDMETHODCALLTYPE GetVideoProcessorCaps(_Out_ D3D11_VIDEO_PROCESSOR_CAPS * pCaps)
```

Явное объявление · строки 10153–10153

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059701"></a>

## GetVideoProcessorRateConversionCaps

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 10157 · prototype

```
HRESULT STDMETHODCALLTYPE GetVideoProcessorRateConversionCaps(_In_ UINT TypeIndex,_Out_ D3D11_VIDEO_PROCESSOR_RATE_CONVERSION_CAPS * pCaps)
```

Явное объявление · строки 10157–10157

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059702"></a>

## GetVideoProcessorCustomRate

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 10163 · prototype

```
HRESULT STDMETHODCALLTYPE GetVideoProcessorCustomRate(_In_ UINT TypeIndex,_In_ UINT CustomRateIndex,_Out_ D3D11_VIDEO_PROCESSOR_CUSTOM_RATE * pRate)
```

Явное объявление · строки 10163–10163

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059703"></a>

## GetVideoProcessorFilterRange

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 10171 · prototype

```
HRESULT STDMETHODCALLTYPE GetVideoProcessorFilterRange(_In_ D3D11_VIDEO_PROCESSOR_FILTER Filter,_Out_ D3D11_VIDEO_PROCESSOR_FILTER_RANGE * pRange)
```

Явное объявление · строки 10171–10171

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059704"></a>

## ID3D11VideoProcessorEnumeratorVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 10186 · prototype

```
BEGIN_INTERFACE ID3D11VideoProcessorEnumeratorVtbl::HRESULT(STDMETHODCALLTYPE * QueryInterface)
```

Явное объявление · строки 10186–10186

```
10186 Объявляет указатель на функцию в поле QueryInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059705"></a>

## ID3D11VideoProcessorEnumeratorVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 10192 · prototype

```
ID3D11VideoProcessorEnumeratorVtbl::ULONG(STDMETHODCALLTYPE * AddRef)
```

Явное объявление · строки 10192–10192

```
10192 Объявляет указатель на функцию в поле AddRef. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059706"></a>

## ID3D11VideoProcessorEnumeratorVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 10195 · prototype

```
ID3D11VideoProcessorEnumeratorVtbl::ULONG(STDMETHODCALLTYPE * Release)
```

Явное объявление · строки 10195–10195

```
10195 Объявляет указатель на функцию в поле Release. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059707"></a>

## ID3D11VideoProcessorEnumeratorVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 10203 · prototype

```
ID3D11VideoProcessorEnumeratorVtbl::HRESULT(STDMETHODCALLTYPE * GetPrivateData)
```

Явное объявление · строки 10203–10203

```
10203 Объявляет указатель на функцию в поле GetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059708"></a>

## ID3D11VideoProcessorEnumeratorVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 10212 · prototype

```
ID3D11VideoProcessorEnumeratorVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateData)
```

Явное объявление · строки 10212–10212

```
10212 Объявляет указатель на функцию в поле SetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059709"></a>

## ID3D11VideoProcessorEnumeratorVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 10221 · prototype

```
ID3D11VideoProcessorEnumeratorVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateDataInterface)
```

Явное объявление · строки 10221–10221

```
10221 Объявляет указатель на функцию в поле SetPrivateDataInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059710"></a>

## ID3D11VideoProcessorEnumeratorVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 10228 · prototype

```
ID3D11VideoProcessorEnumeratorVtbl::HRESULT(STDMETHODCALLTYPE * GetVideoProcessorContentDesc)
```

Явное объявление · строки 10228–10228

```
10228 Объявляет указатель на функцию в поле GetVideoProcessorContentDesc. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059711"></a>

## ID3D11VideoProcessorEnumeratorVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 10233 · prototype

```
ID3D11VideoProcessorEnumeratorVtbl::HRESULT(STDMETHODCALLTYPE * CheckVideoProcessorFormat)
```

Явное объявление · строки 10233–10233

```
10233 Объявляет указатель на функцию в поле CheckVideoProcessorFormat. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059712"></a>

## ID3D11VideoProcessorEnumeratorVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 10240 · prototype

```
ID3D11VideoProcessorEnumeratorVtbl::HRESULT(STDMETHODCALLTYPE * GetVideoProcessorCaps)
```

Явное объявление · строки 10240–10240

```
10240 Объявляет указатель на функцию в поле GetVideoProcessorCaps. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059713"></a>

## ID3D11VideoProcessorEnumeratorVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 10245 · prototype

```
ID3D11VideoProcessorEnumeratorVtbl::HRESULT(STDMETHODCALLTYPE * GetVideoProcessorRateConversionCaps)
```

Явное объявление · строки 10245–10245

```
10245 Объявляет указатель на функцию в поле GetVideoProcessorRateConversionCaps. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059714"></a>

## ID3D11VideoProcessorEnumeratorVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 10252 · prototype

```
ID3D11VideoProcessorEnumeratorVtbl::HRESULT(STDMETHODCALLTYPE * GetVideoProcessorCustomRate)
```

Явное объявление · строки 10252–10252

```
10252 Объявляет указатель на функцию в поле GetVideoProcessorCustomRate. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059715"></a>

## ID3D11VideoProcessorEnumeratorVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 10261 · prototype

```
ID3D11VideoProcessorEnumeratorVtbl::HRESULT(STDMETHODCALLTYPE * GetVideoProcessorFilterRange)
```

Явное объявление · строки 10261–10261

```
10261 Объявляет указатель на функцию в поле GetVideoProcessorFilterRange. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059716"></a>

## D3D11_VIDEO_PROCESSOR_STREAM::_Field_size_

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 10434 · prototype

```
D3D11_VIDEO_PROCESSOR_STREAM::_Field_size_(PastFrames)
```

[Одноимённые определения макроса](macros.md#macro-2062)

Комментарий исходника

```
[annotation]
```

<a id="sym-2059717"></a>

## D3D11_VIDEO_PROCESSOR_STREAM::_Field_size_

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 10437 · prototype

```
D3D11_VIDEO_PROCESSOR_STREAM::_Field_size_(FutureFrames)
```

[Одноимённые определения макроса](macros.md#macro-2062)

Комментарий исходника

```
[annotation]
```

<a id="sym-2059718"></a>

## D3D11_VIDEO_PROCESSOR_STREAM::_Field_size_opt_

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 10439 · prototype

```
D3D11_VIDEO_PROCESSOR_STREAM::_Field_size_opt_(PastFrames)
```

[Одноимённые определения макроса](macros.md#macro-2064)

Комментарий исходника

```
[annotation]
```

<a id="sym-2059719"></a>

## D3D11_VIDEO_PROCESSOR_STREAM::_Field_size_

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 10442 · prototype

```
D3D11_VIDEO_PROCESSOR_STREAM::_Field_size_(FutureFrames)
```

[Одноимённые определения макроса](macros.md#macro-2062)

Комментарий исходника

```
[annotation]
```

<a id="sym-2059720"></a>

## GetRateConversionCaps

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 10469 · prototype

```
void STDMETHODCALLTYPE GetRateConversionCaps(_Out_ D3D11_VIDEO_PROCESSOR_RATE_CONVERSION_CAPS * pCaps)
```

Явное объявление · строки 10469–10469

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059721"></a>

## ID3D11VideoProcessorVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 10482 · prototype

```
BEGIN_INTERFACE ID3D11VideoProcessorVtbl::HRESULT(STDMETHODCALLTYPE * QueryInterface)
```

Явное объявление · строки 10482–10482

```
10482 Объявляет указатель на функцию в поле QueryInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059722"></a>

## ID3D11VideoProcessorVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 10488 · prototype

```
ID3D11VideoProcessorVtbl::ULONG(STDMETHODCALLTYPE * AddRef)
```

Явное объявление · строки 10488–10488

```
10488 Объявляет указатель на функцию в поле AddRef. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059723"></a>

## ID3D11VideoProcessorVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 10491 · prototype

```
ID3D11VideoProcessorVtbl::ULONG(STDMETHODCALLTYPE * Release)
```

Явное объявление · строки 10491–10491

```
10491 Объявляет указатель на функцию в поле Release. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059724"></a>

## ID3D11VideoProcessorVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 10499 · prototype

```
ID3D11VideoProcessorVtbl::HRESULT(STDMETHODCALLTYPE * GetPrivateData)
```

Явное объявление · строки 10499–10499

```
10499 Объявляет указатель на функцию в поле GetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059725"></a>

## ID3D11VideoProcessorVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 10508 · prototype

```
ID3D11VideoProcessorVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateData)
```

Явное объявление · строки 10508–10508

```
10508 Объявляет указатель на функцию в поле SetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059726"></a>

## ID3D11VideoProcessorVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 10517 · prototype

```
ID3D11VideoProcessorVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateDataInterface)
```

Явное объявление · строки 10517–10517

```
10517 Объявляет указатель на функцию в поле SetPrivateDataInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059727"></a>

## GetCertificate

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 10627 · prototype

```
HRESULT STDMETHODCALLTYPE GetCertificate(_In_ UINT CertificateSize,_Out_writes_bytes_ (CertificateSize)BYTE * pCertificate)
```

Явное объявление · строки 10627–10627

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059728"></a>

## GetChannelHandle

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 10633 · prototype

```
void STDMETHODCALLTYPE GetChannelHandle(_Out_ HANDLE * pChannelHandle)
```

Явное объявление · строки 10633–10633

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059729"></a>

## ID3D11AuthenticatedChannelVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 10646 · prototype

```
BEGIN_INTERFACE ID3D11AuthenticatedChannelVtbl::HRESULT(STDMETHODCALLTYPE * QueryInterface)
```

Явное объявление · строки 10646–10646

```
10646 Объявляет указатель на функцию в поле QueryInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059730"></a>

## ID3D11AuthenticatedChannelVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 10652 · prototype

```
ID3D11AuthenticatedChannelVtbl::ULONG(STDMETHODCALLTYPE * AddRef)
```

Явное объявление · строки 10652–10652

```
10652 Объявляет указатель на функцию в поле AddRef. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059731"></a>

## ID3D11AuthenticatedChannelVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 10655 · prototype

```
ID3D11AuthenticatedChannelVtbl::ULONG(STDMETHODCALLTYPE * Release)
```

Явное объявление · строки 10655–10655

```
10655 Объявляет указатель на функцию в поле Release. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059732"></a>

## ID3D11AuthenticatedChannelVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 10663 · prototype

```
ID3D11AuthenticatedChannelVtbl::HRESULT(STDMETHODCALLTYPE * GetPrivateData)
```

Явное объявление · строки 10663–10663

```
10663 Объявляет указатель на функцию в поле GetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059733"></a>

## ID3D11AuthenticatedChannelVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 10672 · prototype

```
ID3D11AuthenticatedChannelVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateData)
```

Явное объявление · строки 10672–10672

```
10672 Объявляет указатель на функцию в поле SetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059734"></a>

## ID3D11AuthenticatedChannelVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 10681 · prototype

```
ID3D11AuthenticatedChannelVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateDataInterface)
```

Явное объявление · строки 10681–10681

```
10681 Объявляет указатель на функцию в поле SetPrivateDataInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059735"></a>

## ID3D11AuthenticatedChannelVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 10688 · prototype

```
ID3D11AuthenticatedChannelVtbl::HRESULT(STDMETHODCALLTYPE * GetCertificateSize)
```

Явное объявление · строки 10688–10688

```
10688 Объявляет указатель на функцию в поле GetCertificateSize. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059736"></a>

## ID3D11AuthenticatedChannelVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 10693 · prototype

```
ID3D11AuthenticatedChannelVtbl::HRESULT(STDMETHODCALLTYPE * GetCertificate)
```

Явное объявление · строки 10693–10693

```
10693 Объявляет указатель на функцию в поле GetCertificate. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059737"></a>

## GetDecoderProfile

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 11033 · prototype

```
void STDMETHODCALLTYPE GetDecoderProfile(_Out_ GUID * pDecoderProfile)
```

Явное объявление · строки 11033–11033

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059738"></a>

## GetCertificateSize

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 11037 · prototype

```
HRESULT STDMETHODCALLTYPE GetCertificateSize(_Out_ UINT * pCertificateSize)
```

Явное объявление · строки 11037–11037

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059739"></a>

## GetCertificate

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 11041 · prototype

```
HRESULT STDMETHODCALLTYPE GetCertificate(_In_ UINT CertificateSize,_Out_writes_bytes_ (CertificateSize)BYTE * pCertificate)
```

Явное объявление · строки 11041–11041

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059740"></a>

## GetCryptoSessionHandle

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 11047 · prototype

```
void STDMETHODCALLTYPE GetCryptoSessionHandle(_Out_ HANDLE * pCryptoSessionHandle)
```

Явное объявление · строки 11047–11047

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059741"></a>

## ID3D11CryptoSessionVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 11060 · prototype

```
BEGIN_INTERFACE ID3D11CryptoSessionVtbl::HRESULT(STDMETHODCALLTYPE * QueryInterface)
```

Явное объявление · строки 11060–11060

```
11060 Объявляет указатель на функцию в поле QueryInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059742"></a>

## ID3D11CryptoSessionVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 11066 · prototype

```
ID3D11CryptoSessionVtbl::ULONG(STDMETHODCALLTYPE * AddRef)
```

Явное объявление · строки 11066–11066

```
11066 Объявляет указатель на функцию в поле AddRef. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059743"></a>

## ID3D11CryptoSessionVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 11069 · prototype

```
ID3D11CryptoSessionVtbl::ULONG(STDMETHODCALLTYPE * Release)
```

Явное объявление · строки 11069–11069

```
11069 Объявляет указатель на функцию в поле Release. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059744"></a>

## ID3D11CryptoSessionVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 11077 · prototype

```
ID3D11CryptoSessionVtbl::HRESULT(STDMETHODCALLTYPE * GetPrivateData)
```

Явное объявление · строки 11077–11077

```
11077 Объявляет указатель на функцию в поле GetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059745"></a>

## ID3D11CryptoSessionVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 11086 · prototype

```
ID3D11CryptoSessionVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateData)
```

Явное объявление · строки 11086–11086

```
11086 Объявляет указатель на функцию в поле SetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059746"></a>

## ID3D11CryptoSessionVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 11095 · prototype

```
ID3D11CryptoSessionVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateDataInterface)
```

Явное объявление · строки 11095–11095

```
11095 Объявляет указатель на функцию в поле SetPrivateDataInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059747"></a>

## ID3D11CryptoSessionVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 11112 · prototype

```
ID3D11CryptoSessionVtbl::HRESULT(STDMETHODCALLTYPE * GetCertificateSize)
```

Явное объявление · строки 11112–11112

```
11112 Объявляет указатель на функцию в поле GetCertificateSize. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059748"></a>

## ID3D11CryptoSessionVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 11117 · prototype

```
ID3D11CryptoSessionVtbl::HRESULT(STDMETHODCALLTYPE * GetCertificate)
```

Явное объявление · строки 11117–11117

```
11117 Объявляет указатель на функцию в поле GetCertificate. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059749"></a>

## ID3D11VideoDecoderOutputViewVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 11249 · prototype

```
BEGIN_INTERFACE ID3D11VideoDecoderOutputViewVtbl::HRESULT(STDMETHODCALLTYPE * QueryInterface)
```

Явное объявление · строки 11249–11249

```
11249 Объявляет указатель на функцию в поле QueryInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059750"></a>

## ID3D11VideoDecoderOutputViewVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 11255 · prototype

```
ID3D11VideoDecoderOutputViewVtbl::ULONG(STDMETHODCALLTYPE * AddRef)
```

Явное объявление · строки 11255–11255

```
11255 Объявляет указатель на функцию в поле AddRef. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059751"></a>

## ID3D11VideoDecoderOutputViewVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 11258 · prototype

```
ID3D11VideoDecoderOutputViewVtbl::ULONG(STDMETHODCALLTYPE * Release)
```

Явное объявление · строки 11258–11258

```
11258 Объявляет указатель на функцию в поле Release. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059752"></a>

## ID3D11VideoDecoderOutputViewVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 11266 · prototype

```
ID3D11VideoDecoderOutputViewVtbl::HRESULT(STDMETHODCALLTYPE * GetPrivateData)
```

Явное объявление · строки 11266–11266

```
11266 Объявляет указатель на функцию в поле GetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059753"></a>

## ID3D11VideoDecoderOutputViewVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 11275 · prototype

```
ID3D11VideoDecoderOutputViewVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateData)
```

Явное объявление · строки 11275–11275

```
11275 Объявляет указатель на функцию в поле SetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059754"></a>

## ID3D11VideoDecoderOutputViewVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 11284 · prototype

```
ID3D11VideoDecoderOutputViewVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateDataInterface)
```

Явное объявление · строки 11284–11284

```
11284 Объявляет указатель на функцию в поле SetPrivateDataInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059755"></a>

## ID3D11VideoProcessorInputViewVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 11414 · prototype

```
BEGIN_INTERFACE ID3D11VideoProcessorInputViewVtbl::HRESULT(STDMETHODCALLTYPE * QueryInterface)
```

Явное объявление · строки 11414–11414

```
11414 Объявляет указатель на функцию в поле QueryInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059756"></a>

## ID3D11VideoProcessorInputViewVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 11420 · prototype

```
ID3D11VideoProcessorInputViewVtbl::ULONG(STDMETHODCALLTYPE * AddRef)
```

Явное объявление · строки 11420–11420

```
11420 Объявляет указатель на функцию в поле AddRef. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059757"></a>

## ID3D11VideoProcessorInputViewVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 11423 · prototype

```
ID3D11VideoProcessorInputViewVtbl::ULONG(STDMETHODCALLTYPE * Release)
```

Явное объявление · строки 11423–11423

```
11423 Объявляет указатель на функцию в поле Release. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059758"></a>

## ID3D11VideoProcessorInputViewVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 11431 · prototype

```
ID3D11VideoProcessorInputViewVtbl::HRESULT(STDMETHODCALLTYPE * GetPrivateData)
```

Явное объявление · строки 11431–11431

```
11431 Объявляет указатель на функцию в поле GetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059759"></a>

## ID3D11VideoProcessorInputViewVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 11440 · prototype

```
ID3D11VideoProcessorInputViewVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateData)
```

Явное объявление · строки 11440–11440

```
11440 Объявляет указатель на функцию в поле SetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059760"></a>

## ID3D11VideoProcessorInputViewVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 11449 · prototype

```
ID3D11VideoProcessorInputViewVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateDataInterface)
```

Явное объявление · строки 11449–11449

```
11449 Объявляет указатель на функцию в поле SetPrivateDataInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059761"></a>

## ID3D11VideoProcessorOutputViewVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 11586 · prototype

```
BEGIN_INTERFACE ID3D11VideoProcessorOutputViewVtbl::HRESULT(STDMETHODCALLTYPE * QueryInterface)
```

Явное объявление · строки 11586–11586

```
11586 Объявляет указатель на функцию в поле QueryInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059762"></a>

## ID3D11VideoProcessorOutputViewVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 11592 · prototype

```
ID3D11VideoProcessorOutputViewVtbl::ULONG(STDMETHODCALLTYPE * AddRef)
```

Явное объявление · строки 11592–11592

```
11592 Объявляет указатель на функцию в поле AddRef. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059763"></a>

## ID3D11VideoProcessorOutputViewVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 11595 · prototype

```
ID3D11VideoProcessorOutputViewVtbl::ULONG(STDMETHODCALLTYPE * Release)
```

Явное объявление · строки 11595–11595

```
11595 Объявляет указатель на функцию в поле Release. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059764"></a>

## ID3D11VideoProcessorOutputViewVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 11603 · prototype

```
ID3D11VideoProcessorOutputViewVtbl::HRESULT(STDMETHODCALLTYPE * GetPrivateData)
```

Явное объявление · строки 11603–11603

```
11603 Объявляет указатель на функцию в поле GetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059765"></a>

## ID3D11VideoProcessorOutputViewVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 11612 · prototype

```
ID3D11VideoProcessorOutputViewVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateData)
```

Явное объявление · строки 11612–11612

```
11612 Объявляет указатель на функцию в поле SetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059766"></a>

## ID3D11VideoProcessorOutputViewVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 11621 · prototype

```
ID3D11VideoProcessorOutputViewVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateDataInterface)
```

Явное объявление · строки 11621–11621

```
11621 Объявляет указатель на функцию в поле SetPrivateDataInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059767"></a>

## ReleaseDecoderBuffer

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 11716 · prototype

```
HRESULT STDMETHODCALLTYPE ReleaseDecoderBuffer(_In_ ID3D11VideoDecoder * pDecoder,_In_ D3D11_VIDEO_DECODER_BUFFER_TYPE Type)
```

Явное объявление · строки 11716–11716

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059768"></a>

## DecoderBeginFrame

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 11722 · prototype

```
HRESULT STDMETHODCALLTYPE DecoderBeginFrame(_In_ ID3D11VideoDecoder * pDecoder,_In_ ID3D11VideoDecoderOutputView * pView,UINT ContentKeySize,_In_reads_bytes_opt_ (ContentKeySize)const void * pContentKey)
```

Явное объявление · строки 11722–11722

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059769"></a>

## DecoderEndFrame

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 11731 · prototype

```
HRESULT STDMETHODCALLTYPE DecoderEndFrame(_In_ ID3D11VideoDecoder * pDecoder)
```

Явное объявление · строки 11731–11731

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059770"></a>

## SubmitDecoderBuffers

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 11735 · prototype

```
HRESULT STDMETHODCALLTYPE SubmitDecoderBuffers(_In_ ID3D11VideoDecoder * pDecoder,_In_ UINT NumBuffers,_In_reads_ (NumBuffers)const D3D11_VIDEO_DECODER_BUFFER_DESC * pBufferDesc)
```

Явное объявление · строки 11735–11735

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059771"></a>

## DecoderExtension

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 11743 · prototype

```
APP_DEPRECATED_HRESULT STDMETHODCALLTYPE DecoderExtension(_In_ ID3D11VideoDecoder * pDecoder,_In_ const D3D11_VIDEO_DECODER_EXTENSION * pExtensionData)
```

Явное объявление · строки 11743–11743

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059772"></a>

## VideoProcessorSetOutputTargetRect

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 11749 · prototype

```
void STDMETHODCALLTYPE VideoProcessorSetOutputTargetRect(_In_ ID3D11VideoProcessor * pVideoProcessor,_In_ BOOL Enable,_In_opt_ const RECT * pRect)
```

Явное объявление · строки 11749–11749

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059773"></a>

## VideoProcessorSetOutputBackgroundColor

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 11757 · prototype

```
void STDMETHODCALLTYPE VideoProcessorSetOutputBackgroundColor(_In_ ID3D11VideoProcessor * pVideoProcessor,_In_ BOOL YCbCr,_In_ const D3D11_VIDEO_COLOR * pColor)
```

Явное объявление · строки 11757–11757

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059774"></a>

## VideoProcessorSetOutputColorSpace

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 11765 · prototype

```
void STDMETHODCALLTYPE VideoProcessorSetOutputColorSpace(_In_ ID3D11VideoProcessor * pVideoProcessor,_In_ const D3D11_VIDEO_PROCESSOR_COLOR_SPACE * pColorSpace)
```

Явное объявление · строки 11765–11765

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059775"></a>

## VideoProcessorSetOutputAlphaFillMode

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 11771 · prototype

```
void STDMETHODCALLTYPE VideoProcessorSetOutputAlphaFillMode(_In_ ID3D11VideoProcessor * pVideoProcessor,_In_ D3D11_VIDEO_PROCESSOR_ALPHA_FILL_MODE AlphaFillMode,_In_ UINT StreamIndex)
```

Явное объявление · строки 11771–11771

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059776"></a>

## VideoProcessorSetOutputConstriction

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 11779 · prototype

```
void STDMETHODCALLTYPE VideoProcessorSetOutputConstriction(_In_ ID3D11VideoProcessor * pVideoProcessor,_In_ BOOL Enable,_In_ SIZE Size)
```

Явное объявление · строки 11779–11779

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059777"></a>

## VideoProcessorSetOutputStereoMode

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 11787 · prototype

```
void STDMETHODCALLTYPE VideoProcessorSetOutputStereoMode(_In_ ID3D11VideoProcessor * pVideoProcessor,_In_ BOOL Enable)
```

Явное объявление · строки 11787–11787

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059778"></a>

## VideoProcessorSetOutputExtension

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 11793 · prototype

```
APP_DEPRECATED_HRESULT STDMETHODCALLTYPE VideoProcessorSetOutputExtension(_In_ ID3D11VideoProcessor * pVideoProcessor,_In_ const GUID * pExtensionGuid,_In_ UINT DataSize,_In_ void * pData)
```

Явное объявление · строки 11793–11793

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059779"></a>

## VideoProcessorGetOutputTargetRect

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 11803 · prototype

```
void STDMETHODCALLTYPE VideoProcessorGetOutputTargetRect(_In_ ID3D11VideoProcessor * pVideoProcessor,_Out_ BOOL * Enabled,_Out_ RECT * pRect)
```

Явное объявление · строки 11803–11803

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059780"></a>

## VideoProcessorGetOutputBackgroundColor

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 11811 · prototype

```
void STDMETHODCALLTYPE VideoProcessorGetOutputBackgroundColor(_In_ ID3D11VideoProcessor * pVideoProcessor,_Out_ BOOL * pYCbCr,_Out_ D3D11_VIDEO_COLOR * pColor)
```

Явное объявление · строки 11811–11811

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059781"></a>

## VideoProcessorGetOutputColorSpace

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 11819 · prototype

```
void STDMETHODCALLTYPE VideoProcessorGetOutputColorSpace(_In_ ID3D11VideoProcessor * pVideoProcessor,_Out_ D3D11_VIDEO_PROCESSOR_COLOR_SPACE * pColorSpace)
```

Явное объявление · строки 11819–11819

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059782"></a>

## VideoProcessorGetOutputAlphaFillMode

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 11825 · prototype

```
void STDMETHODCALLTYPE VideoProcessorGetOutputAlphaFillMode(_In_ ID3D11VideoProcessor * pVideoProcessor,_Out_ D3D11_VIDEO_PROCESSOR_ALPHA_FILL_MODE * pAlphaFillMode,_Out_ UINT * pStreamIndex)
```

Явное объявление · строки 11825–11825

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059783"></a>

## VideoProcessorGetOutputConstriction

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 11833 · prototype

```
void STDMETHODCALLTYPE VideoProcessorGetOutputConstriction(_In_ ID3D11VideoProcessor * pVideoProcessor,_Out_ BOOL * pEnabled,_Out_ SIZE * pSize)
```

Явное объявление · строки 11833–11833

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059784"></a>

## VideoProcessorGetOutputStereoMode

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 11841 · prototype

```
void STDMETHODCALLTYPE VideoProcessorGetOutputStereoMode(_In_ ID3D11VideoProcessor * pVideoProcessor,_Out_ BOOL * pEnabled)
```

Явное объявление · строки 11841–11841

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059785"></a>

## VideoProcessorGetOutputExtension

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 11847 · prototype

```
APP_DEPRECATED_HRESULT STDMETHODCALLTYPE VideoProcessorGetOutputExtension(_In_ ID3D11VideoProcessor * pVideoProcessor,_In_ const GUID * pExtensionGuid,_In_ UINT DataSize,_Out_writes_bytes_ (DataSize)void * pData)
```

Явное объявление · строки 11847–11847

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059786"></a>

## VideoProcessorSetStreamFrameFormat

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 11857 · prototype

```
void STDMETHODCALLTYPE VideoProcessorSetStreamFrameFormat(_In_ ID3D11VideoProcessor * pVideoProcessor,_In_ UINT StreamIndex,_In_ D3D11_VIDEO_FRAME_FORMAT FrameFormat)
```

Явное объявление · строки 11857–11857

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059787"></a>

## VideoProcessorSetStreamColorSpace

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 11865 · prototype

```
void STDMETHODCALLTYPE VideoProcessorSetStreamColorSpace(_In_ ID3D11VideoProcessor * pVideoProcessor,_In_ UINT StreamIndex,_In_ const D3D11_VIDEO_PROCESSOR_COLOR_SPACE * pColorSpace)
```

Явное объявление · строки 11865–11865

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059788"></a>

## VideoProcessorSetStreamOutputRate

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 11873 · prototype

```
void STDMETHODCALLTYPE VideoProcessorSetStreamOutputRate(_In_ ID3D11VideoProcessor * pVideoProcessor,_In_ UINT StreamIndex,_In_ D3D11_VIDEO_PROCESSOR_OUTPUT_RATE OutputRate,_In_ BOOL RepeatFrame,_In_opt_ const DXGI_RATIONAL * pCustomRate)
```

Явное объявление · строки 11873–11873

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059789"></a>

## VideoProcessorSetStreamSourceRect

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 11885 · prototype

```
void STDMETHODCALLTYPE VideoProcessorSetStreamSourceRect(_In_ ID3D11VideoProcessor * pVideoProcessor,_In_ UINT StreamIndex,_In_ BOOL Enable,_In_opt_ const RECT * pRect)
```

Явное объявление · строки 11885–11885

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059790"></a>

## VideoProcessorSetStreamDestRect

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 11895 · prototype

```
void STDMETHODCALLTYPE VideoProcessorSetStreamDestRect(_In_ ID3D11VideoProcessor * pVideoProcessor,_In_ UINT StreamIndex,_In_ BOOL Enable,_In_opt_ const RECT * pRect)
```

Явное объявление · строки 11895–11895

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059791"></a>

## VideoProcessorSetStreamAlpha

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 11905 · prototype

```
void STDMETHODCALLTYPE VideoProcessorSetStreamAlpha(_In_ ID3D11VideoProcessor * pVideoProcessor,_In_ UINT StreamIndex,_In_ BOOL Enable,_In_ FLOAT Alpha)
```

Явное объявление · строки 11905–11905

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059792"></a>

## VideoProcessorSetStreamPalette

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 11915 · prototype

```
void STDMETHODCALLTYPE VideoProcessorSetStreamPalette(_In_ ID3D11VideoProcessor * pVideoProcessor,_In_ UINT StreamIndex,_In_ UINT Count,_In_reads_opt_ (Count)const UINT * pEntries)
```

Явное объявление · строки 11915–11915

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059793"></a>

## VideoProcessorSetStreamPixelAspectRatio

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 11925 · prototype

```
void STDMETHODCALLTYPE VideoProcessorSetStreamPixelAspectRatio(_In_ ID3D11VideoProcessor * pVideoProcessor,_In_ UINT StreamIndex,_In_ BOOL Enable,_In_opt_ const DXGI_RATIONAL * pSourceAspectRatio,_In_opt_ const DXGI_RATIONAL * pDestinationAspectRatio)
```

Явное объявление · строки 11925–11925

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059794"></a>

## VideoProcessorSetStreamLumaKey

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 11937 · prototype

```
void STDMETHODCALLTYPE VideoProcessorSetStreamLumaKey(_In_ ID3D11VideoProcessor * pVideoProcessor,_In_ UINT StreamIndex,_In_ BOOL Enable,_In_ FLOAT Lower,_In_ FLOAT Upper)
```

Явное объявление · строки 11937–11937

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059795"></a>

## VideoProcessorSetStreamStereoFormat

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 11949 · prototype

```
void STDMETHODCALLTYPE VideoProcessorSetStreamStereoFormat(_In_ ID3D11VideoProcessor * pVideoProcessor,_In_ UINT StreamIndex,_In_ BOOL Enable,_In_ D3D11_VIDEO_PROCESSOR_STEREO_FORMAT Format,_In_ BOOL LeftViewFrame0,_In_ BOOL BaseViewFrame0,_In_ D3D11_VIDEO_PROCESSOR_STEREO_FLIP_MODE FlipMode,_In_ int MonoOffset)
```

Явное объявление · строки 11949–11949

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059796"></a>

## VideoProcessorSetStreamAutoProcessingMode

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 11967 · prototype

```
void STDMETHODCALLTYPE VideoProcessorSetStreamAutoProcessingMode(_In_ ID3D11VideoProcessor * pVideoProcessor,_In_ UINT StreamIndex,_In_ BOOL Enable)
```

Явное объявление · строки 11967–11967

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059797"></a>

## VideoProcessorSetStreamFilter

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 11975 · prototype

```
void STDMETHODCALLTYPE VideoProcessorSetStreamFilter(_In_ ID3D11VideoProcessor * pVideoProcessor,_In_ UINT StreamIndex,_In_ D3D11_VIDEO_PROCESSOR_FILTER Filter,_In_ BOOL Enable,_In_ int Level)
```

Явное объявление · строки 11975–11975

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059798"></a>

## VideoProcessorSetStreamExtension

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 11987 · prototype

```
APP_DEPRECATED_HRESULT STDMETHODCALLTYPE VideoProcessorSetStreamExtension(_In_ ID3D11VideoProcessor * pVideoProcessor,_In_ UINT StreamIndex,_In_ const GUID * pExtensionGuid,_In_ UINT DataSize,_In_ void * pData)
```

Явное объявление · строки 11987–11987

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059799"></a>

## VideoProcessorGetStreamFrameFormat

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 11999 · prototype

```
void STDMETHODCALLTYPE VideoProcessorGetStreamFrameFormat(_In_ ID3D11VideoProcessor * pVideoProcessor,_In_ UINT StreamIndex,_Out_ D3D11_VIDEO_FRAME_FORMAT * pFrameFormat)
```

Явное объявление · строки 11999–11999

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059800"></a>

## VideoProcessorGetStreamColorSpace

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 12007 · prototype

```
void STDMETHODCALLTYPE VideoProcessorGetStreamColorSpace(_In_ ID3D11VideoProcessor * pVideoProcessor,_In_ UINT StreamIndex,_Out_ D3D11_VIDEO_PROCESSOR_COLOR_SPACE * pColorSpace)
```

Явное объявление · строки 12007–12007

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059801"></a>

## VideoProcessorGetStreamOutputRate

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 12015 · prototype

```
void STDMETHODCALLTYPE VideoProcessorGetStreamOutputRate(_In_ ID3D11VideoProcessor * pVideoProcessor,_In_ UINT StreamIndex,_Out_ D3D11_VIDEO_PROCESSOR_OUTPUT_RATE * pOutputRate,_Out_ BOOL * pRepeatFrame,_Out_ DXGI_RATIONAL * pCustomRate)
```

Явное объявление · строки 12015–12015

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059802"></a>

## VideoProcessorGetStreamSourceRect

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 12027 · prototype

```
void STDMETHODCALLTYPE VideoProcessorGetStreamSourceRect(_In_ ID3D11VideoProcessor * pVideoProcessor,_In_ UINT StreamIndex,_Out_ BOOL * pEnabled,_Out_ RECT * pRect)
```

Явное объявление · строки 12027–12027

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059803"></a>

## VideoProcessorGetStreamDestRect

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 12037 · prototype

```
void STDMETHODCALLTYPE VideoProcessorGetStreamDestRect(_In_ ID3D11VideoProcessor * pVideoProcessor,_In_ UINT StreamIndex,_Out_ BOOL * pEnabled,_Out_ RECT * pRect)
```

Явное объявление · строки 12037–12037

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059804"></a>

## VideoProcessorGetStreamAlpha

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 12047 · prototype

```
void STDMETHODCALLTYPE VideoProcessorGetStreamAlpha(_In_ ID3D11VideoProcessor * pVideoProcessor,_In_ UINT StreamIndex,_Out_ BOOL * pEnabled,_Out_ FLOAT * pAlpha)
```

Явное объявление · строки 12047–12047

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059805"></a>

## VideoProcessorGetStreamPalette

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 12057 · prototype

```
void STDMETHODCALLTYPE VideoProcessorGetStreamPalette(_In_ ID3D11VideoProcessor * pVideoProcessor,_In_ UINT StreamIndex,_In_ UINT Count,_Out_writes_ (Count)UINT * pEntries)
```

Явное объявление · строки 12057–12057

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059806"></a>

## VideoProcessorGetStreamPixelAspectRatio

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 12067 · prototype

```
void STDMETHODCALLTYPE VideoProcessorGetStreamPixelAspectRatio(_In_ ID3D11VideoProcessor * pVideoProcessor,_In_ UINT StreamIndex,_Out_ BOOL * pEnabled,_Out_ DXGI_RATIONAL * pSourceAspectRatio,_Out_ DXGI_RATIONAL * pDestinationAspectRatio)
```

Явное объявление · строки 12067–12067

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059807"></a>

## VideoProcessorGetStreamLumaKey

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 12079 · prototype

```
void STDMETHODCALLTYPE VideoProcessorGetStreamLumaKey(_In_ ID3D11VideoProcessor * pVideoProcessor,_In_ UINT StreamIndex,_Out_ BOOL * pEnabled,_Out_ FLOAT * pLower,_Out_ FLOAT * pUpper)
```

Явное объявление · строки 12079–12079

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059808"></a>

## VideoProcessorGetStreamStereoFormat

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 12091 · prototype

```
void STDMETHODCALLTYPE VideoProcessorGetStreamStereoFormat(_In_ ID3D11VideoProcessor * pVideoProcessor,_In_ UINT StreamIndex,_Out_ BOOL * pEnable,_Out_ D3D11_VIDEO_PROCESSOR_STEREO_FORMAT * pFormat,_Out_ BOOL * pLeftViewFrame0,_Out_ BOOL * pBaseViewFrame0,_Out_ D3D11_VIDEO_PROCESSOR_STEREO_FLIP_MODE * pFlipMode,_Out_ int * MonoOffset)
```

Явное объявление · строки 12091–12091

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059809"></a>

## VideoProcessorGetStreamAutoProcessingMode

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 12109 · prototype

```
void STDMETHODCALLTYPE VideoProcessorGetStreamAutoProcessingMode(_In_ ID3D11VideoProcessor * pVideoProcessor,_In_ UINT StreamIndex,_Out_ BOOL * pEnabled)
```

Явное объявление · строки 12109–12109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059810"></a>

## VideoProcessorGetStreamFilter

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 12117 · prototype

```
void STDMETHODCALLTYPE VideoProcessorGetStreamFilter(_In_ ID3D11VideoProcessor * pVideoProcessor,_In_ UINT StreamIndex,_In_ D3D11_VIDEO_PROCESSOR_FILTER Filter,_Out_ BOOL * pEnabled,_Out_ int * pLevel)
```

Явное объявление · строки 12117–12117

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059811"></a>

## VideoProcessorGetStreamExtension

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 12129 · prototype

```
APP_DEPRECATED_HRESULT STDMETHODCALLTYPE VideoProcessorGetStreamExtension(_In_ ID3D11VideoProcessor * pVideoProcessor,_In_ UINT StreamIndex,_In_ const GUID * pExtensionGuid,_In_ UINT DataSize,_Out_writes_bytes_ (DataSize)void * pData)
```

Явное объявление · строки 12129–12129

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059812"></a>

## VideoProcessorBlt

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 12141 · prototype

```
HRESULT STDMETHODCALLTYPE VideoProcessorBlt(_In_ ID3D11VideoProcessor * pVideoProcessor,_In_ ID3D11VideoProcessorOutputView * pView,_In_ UINT OutputFrame,_In_ UINT StreamCount,_In_reads_ (StreamCount)const D3D11_VIDEO_PROCESSOR_STREAM * pStreams)
```

Явное объявление · строки 12141–12141

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059813"></a>

## NegotiateCryptoSessionKeyExchange

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 12153 · prototype

```
HRESULT STDMETHODCALLTYPE NegotiateCryptoSessionKeyExchange(_In_ ID3D11CryptoSession * pCryptoSession,_In_ UINT DataSize,_Inout_updates_bytes_ (DataSize)void * pData)
```

Явное объявление · строки 12153–12153

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059814"></a>

## EncryptionBlt

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 12161 · prototype

```
void STDMETHODCALLTYPE EncryptionBlt(_In_ ID3D11CryptoSession * pCryptoSession,_In_ ID3D11Texture2D * pSrcSurface,_In_ ID3D11Texture2D * pDstSurface,_In_ UINT IVSize,_Inout_opt_bytecount_ (IVSize)void * pIV)
```

Явное объявление · строки 12161–12161

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059815"></a>

## DecryptionBlt

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 12173 · prototype

```
void STDMETHODCALLTYPE DecryptionBlt(_In_ ID3D11CryptoSession * pCryptoSession,_In_ ID3D11Texture2D * pSrcSurface,_In_ ID3D11Texture2D * pDstSurface,_In_opt_ D3D11_ENCRYPTED_BLOCK_INFO * pEncryptedBlockInfo,_In_ UINT ContentKeySize,_In_reads_bytes_opt_ (ContentKeySize)const void * pContentKey,_In_ UINT IVSize,_Inout_opt_bytecount_ (IVSize)void * pIV)
```

Явное объявление · строки 12173–12173

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059816"></a>

## StartSessionKeyRefresh

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 12191 · prototype

```
void STDMETHODCALLTYPE StartSessionKeyRefresh(_In_ ID3D11CryptoSession * pCryptoSession,_In_ UINT RandomNumberSize,_Out_writes_bytes_ (RandomNumberSize)void * pRandomNumber)
```

Явное объявление · строки 12191–12191

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059817"></a>

## FinishSessionKeyRefresh

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 12199 · prototype

```
void STDMETHODCALLTYPE FinishSessionKeyRefresh(_In_ ID3D11CryptoSession * pCryptoSession)
```

Явное объявление · строки 12199–12199

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059818"></a>

## GetEncryptionBltKey

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 12203 · prototype

```
HRESULT STDMETHODCALLTYPE GetEncryptionBltKey(_In_ ID3D11CryptoSession * pCryptoSession,_In_ UINT KeySize,_Out_writes_bytes_ (KeySize)void * pReadbackKey)
```

Явное объявление · строки 12203–12203

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059819"></a>

## NegotiateAuthenticatedChannelKeyExchange

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 12211 · prototype

```
HRESULT STDMETHODCALLTYPE NegotiateAuthenticatedChannelKeyExchange(_In_ ID3D11AuthenticatedChannel * pChannel,_In_ UINT DataSize,_Inout_updates_bytes_ (DataSize)void * pData)
```

Явное объявление · строки 12211–12211

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059820"></a>

## QueryAuthenticatedChannel

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 12219 · prototype

```
HRESULT STDMETHODCALLTYPE QueryAuthenticatedChannel(_In_ ID3D11AuthenticatedChannel * pChannel,_In_ UINT InputSize,_In_reads_bytes_ (InputSize)const void * pInput,_In_ UINT OutputSize,_Out_writes_bytes_ (OutputSize)void * pOutput)
```

Явное объявление · строки 12219–12219

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059821"></a>

## ConfigureAuthenticatedChannel

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 12231 · prototype

```
HRESULT STDMETHODCALLTYPE ConfigureAuthenticatedChannel(_In_ ID3D11AuthenticatedChannel * pChannel,_In_ UINT InputSize,_In_reads_bytes_ (InputSize)const void * pInput,_Out_ D3D11_AUTHENTICATED_CONFIGURE_OUTPUT * pOutput)
```

Явное объявление · строки 12231–12231

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059822"></a>

## VideoProcessorSetStreamRotation

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 12241 · prototype

```
void STDMETHODCALLTYPE VideoProcessorSetStreamRotation(_In_ ID3D11VideoProcessor * pVideoProcessor,_In_ UINT StreamIndex,_In_ BOOL Enable,_In_ D3D11_VIDEO_PROCESSOR_ROTATION Rotation)
```

Явное объявление · строки 12241–12241

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059823"></a>

## VideoProcessorGetStreamRotation

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 12251 · prototype

```
void STDMETHODCALLTYPE VideoProcessorGetStreamRotation(_In_ ID3D11VideoProcessor * pVideoProcessor,_In_ UINT StreamIndex,_Out_ BOOL * pEnable,_Out_ D3D11_VIDEO_PROCESSOR_ROTATION * pRotation)
```

Явное объявление · строки 12251–12251

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059824"></a>

## ID3D11VideoContextVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 12270 · prototype

```
BEGIN_INTERFACE ID3D11VideoContextVtbl::HRESULT(STDMETHODCALLTYPE * QueryInterface)
```

Явное объявление · строки 12270–12270

```
12270 Объявляет указатель на функцию в поле QueryInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059825"></a>

## ID3D11VideoContextVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 12276 · prototype

```
ID3D11VideoContextVtbl::ULONG(STDMETHODCALLTYPE * AddRef)
```

Явное объявление · строки 12276–12276

```
12276 Объявляет указатель на функцию в поле AddRef. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059826"></a>

## ID3D11VideoContextVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 12279 · prototype

```
ID3D11VideoContextVtbl::ULONG(STDMETHODCALLTYPE * Release)
```

Явное объявление · строки 12279–12279

```
12279 Объявляет указатель на функцию в поле Release. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059827"></a>

## ID3D11VideoContextVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 12287 · prototype

```
ID3D11VideoContextVtbl::HRESULT(STDMETHODCALLTYPE * GetPrivateData)
```

Явное объявление · строки 12287–12287

```
12287 Объявляет указатель на функцию в поле GetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059828"></a>

## ID3D11VideoContextVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 12296 · prototype

```
ID3D11VideoContextVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateData)
```

Явное объявление · строки 12296–12296

```
12296 Объявляет указатель на функцию в поле SetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059829"></a>

## ID3D11VideoContextVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 12305 · prototype

```
ID3D11VideoContextVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateDataInterface)
```

Явное объявление · строки 12305–12305

```
12305 Объявляет указатель на функцию в поле SetPrivateDataInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059830"></a>

## ID3D11VideoContextVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 12312 · prototype

```
ID3D11VideoContextVtbl::HRESULT(STDMETHODCALLTYPE * GetDecoderBuffer)
```

Явное объявление · строки 12312–12312

```
12312 Объявляет указатель на функцию в поле GetDecoderBuffer. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059831"></a>

## ID3D11VideoContextVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 12322 · prototype

```
ID3D11VideoContextVtbl::HRESULT(STDMETHODCALLTYPE * ReleaseDecoderBuffer)
```

Явное объявление · строки 12322–12322

```
12322 Объявляет указатель на функцию в поле ReleaseDecoderBuffer. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059832"></a>

## ID3D11VideoContextVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 12329 · prototype

```
ID3D11VideoContextVtbl::HRESULT(STDMETHODCALLTYPE * DecoderBeginFrame)
```

Явное объявление · строки 12329–12329

```
12329 Объявляет указатель на функцию в поле DecoderBeginFrame. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059833"></a>

## ID3D11VideoContextVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 12339 · prototype

```
ID3D11VideoContextVtbl::HRESULT(STDMETHODCALLTYPE * DecoderEndFrame)
```

Явное объявление · строки 12339–12339

```
12339 Объявляет указатель на функцию в поле DecoderEndFrame. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059834"></a>

## ID3D11VideoContextVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 12344 · prototype

```
ID3D11VideoContextVtbl::HRESULT(STDMETHODCALLTYPE * SubmitDecoderBuffers)
```

Явное объявление · строки 12344–12344

```
12344 Объявляет указатель на функцию в поле SubmitDecoderBuffers. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059835"></a>

## ID3D11VideoContextVtbl::APP_DEPRECATED_HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 12353 · prototype

```
ID3D11VideoContextVtbl::APP_DEPRECATED_HRESULT(STDMETHODCALLTYPE * DecoderExtension)
```

Явное объявление · строки 12353–12353

```
12353 Объявляет указатель на функцию в поле DecoderExtension. Тип результата — APP_DEPRECATED_HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059836"></a>

## ID3D11VideoContextVtbl::APP_DEPRECATED_HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 12410 · prototype

```
ID3D11VideoContextVtbl::APP_DEPRECATED_HRESULT(STDMETHODCALLTYPE * VideoProcessorSetOutputExtension)
```

Явное объявление · строки 12410–12410

```
12410 Объявляет указатель на функцию в поле VideoProcessorSetOutputExtension. Тип результата — APP_DEPRECATED_HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059837"></a>

## ID3D11VideoContextVtbl::APP_DEPRECATED_HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 12471 · prototype

```
ID3D11VideoContextVtbl::APP_DEPRECATED_HRESULT(STDMETHODCALLTYPE * VideoProcessorGetOutputExtension)
```

Явное объявление · строки 12471–12471

```
12471 Объявляет указатель на функцию в поле VideoProcessorGetOutputExtension. Тип результата — APP_DEPRECATED_HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059838"></a>

## ID3D11VideoContextVtbl::APP_DEPRECATED_HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 12624 · prototype

```
ID3D11VideoContextVtbl::APP_DEPRECATED_HRESULT(STDMETHODCALLTYPE * VideoProcessorSetStreamExtension)
```

Явное объявление · строки 12624–12624

```
12624 Объявляет указатель на функцию в поле VideoProcessorSetStreamExtension. Тип результата — APP_DEPRECATED_HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059839"></a>

## ID3D11VideoContextVtbl::APP_DEPRECATED_HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 12779 · prototype

```
ID3D11VideoContextVtbl::APP_DEPRECATED_HRESULT(STDMETHODCALLTYPE * VideoProcessorGetStreamExtension)
```

Явное объявление · строки 12779–12779

```
12779 Объявляет указатель на функцию в поле VideoProcessorGetStreamExtension. Тип результата — APP_DEPRECATED_HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059840"></a>

## ID3D11VideoContextVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 12792 · prototype

```
ID3D11VideoContextVtbl::HRESULT(STDMETHODCALLTYPE * VideoProcessorBlt)
```

Явное объявление · строки 12792–12792

```
12792 Объявляет указатель на функцию в поле VideoProcessorBlt. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059841"></a>

## ID3D11VideoContextVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 12805 · prototype

```
ID3D11VideoContextVtbl::HRESULT(STDMETHODCALLTYPE * NegotiateCryptoSessionKeyExchange)
```

Явное объявление · строки 12805–12805

```
12805 Объявляет указатель на функцию в поле NegotiateCryptoSessionKeyExchange. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059842"></a>

## ID3D11VideoContextVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 12860 · prototype

```
ID3D11VideoContextVtbl::HRESULT(STDMETHODCALLTYPE * GetEncryptionBltKey)
```

Явное объявление · строки 12860–12860

```
12860 Объявляет указатель на функцию в поле GetEncryptionBltKey. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059843"></a>

## ID3D11VideoContextVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 12869 · prototype

```
ID3D11VideoContextVtbl::HRESULT(STDMETHODCALLTYPE * NegotiateAuthenticatedChannelKeyExchange)
```

Явное объявление · строки 12869–12869

```
12869 Объявляет указатель на функцию в поле NegotiateAuthenticatedChannelKeyExchange. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059844"></a>

## ID3D11VideoContextVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 12878 · prototype

```
ID3D11VideoContextVtbl::HRESULT(STDMETHODCALLTYPE * QueryAuthenticatedChannel)
```

Явное объявление · строки 12878–12878

```
12878 Объявляет указатель на функцию в поле QueryAuthenticatedChannel. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059845"></a>

## ID3D11VideoContextVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 12891 · prototype

```
ID3D11VideoContextVtbl::HRESULT(STDMETHODCALLTYPE * ConfigureAuthenticatedChannel)
```

Явное объявление · строки 12891–12891

```
12891 Объявляет указатель на функцию в поле ConfigureAuthenticatedChannel. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059846"></a>

## CreateVideoProcessor

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 13168 · prototype

```
HRESULT STDMETHODCALLTYPE CreateVideoProcessor(_In_ ID3D11VideoProcessorEnumerator * pEnum,_In_ UINT RateConversionIndex,_COM_Outptr_ ID3D11VideoProcessor ** ppVideoProcessor)
```

Явное объявление · строки 13168–13168

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059847"></a>

## CreateAuthenticatedChannel

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 13176 · prototype

```
HRESULT STDMETHODCALLTYPE CreateAuthenticatedChannel(_In_ D3D11_AUTHENTICATED_CHANNEL_TYPE ChannelType,_COM_Outptr_ ID3D11AuthenticatedChannel ** ppAuthenticatedChannel)
```

Явное объявление · строки 13176–13176

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059848"></a>

## CreateCryptoSession

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 13182 · prototype

```
HRESULT STDMETHODCALLTYPE CreateCryptoSession(_In_ const GUID * pCryptoType,_In_opt_ const GUID * pDecoderProfile,_In_ const GUID * pKeyExchangeType,_COM_Outptr_ ID3D11CryptoSession ** ppCryptoSession)
```

Явное объявление · строки 13182–13182

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059849"></a>

## CreateVideoDecoderOutputView

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 13192 · prototype

```
HRESULT STDMETHODCALLTYPE CreateVideoDecoderOutputView(_In_ ID3D11Resource * pResource,_In_ const D3D11_VIDEO_DECODER_OUTPUT_VIEW_DESC * pDesc,_COM_Outptr_opt_ ID3D11VideoDecoderOutputView ** ppVDOVView)
```

Явное объявление · строки 13192–13192

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059850"></a>

## CreateVideoProcessorInputView

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 13200 · prototype

```
HRESULT STDMETHODCALLTYPE CreateVideoProcessorInputView(_In_ ID3D11Resource * pResource,_In_ ID3D11VideoProcessorEnumerator * pEnum,_In_ const D3D11_VIDEO_PROCESSOR_INPUT_VIEW_DESC * pDesc,_COM_Outptr_opt_ ID3D11VideoProcessorInputView ** ppVPIView)
```

Явное объявление · строки 13200–13200

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059851"></a>

## CreateVideoProcessorOutputView

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 13210 · prototype

```
HRESULT STDMETHODCALLTYPE CreateVideoProcessorOutputView(_In_ ID3D11Resource * pResource,_In_ ID3D11VideoProcessorEnumerator * pEnum,_In_ const D3D11_VIDEO_PROCESSOR_OUTPUT_VIEW_DESC * pDesc,_COM_Outptr_opt_ ID3D11VideoProcessorOutputView ** ppVPOView)
```

Явное объявление · строки 13210–13210

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059852"></a>

## CreateVideoProcessorEnumerator

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 13220 · prototype

```
HRESULT STDMETHODCALLTYPE CreateVideoProcessorEnumerator(_In_ const D3D11_VIDEO_PROCESSOR_CONTENT_DESC * pDesc,_COM_Outptr_ ID3D11VideoProcessorEnumerator ** ppEnum)
```

Явное объявление · строки 13220–13220

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059853"></a>

## GetVideoDecoderProfileCount

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 13226 · prototype

```
UINT STDMETHODCALLTYPE GetVideoDecoderProfileCount(void)
```

Явное объявление · строки 13226–13226

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059854"></a>

## GetVideoDecoderProfile

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 13228 · prototype

```
HRESULT STDMETHODCALLTYPE GetVideoDecoderProfile(_In_ UINT Index,_Out_ GUID * pDecoderProfile)
```

Явное объявление · строки 13228–13228

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059855"></a>

## CheckVideoDecoderFormat

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 13234 · prototype

```
HRESULT STDMETHODCALLTYPE CheckVideoDecoderFormat(_In_ const GUID * pDecoderProfile,_In_ DXGI_FORMAT Format,_Out_ BOOL * pSupported)
```

Явное объявление · строки 13234–13234

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059856"></a>

## GetVideoDecoderConfigCount

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 13242 · prototype

```
HRESULT STDMETHODCALLTYPE GetVideoDecoderConfigCount(_In_ const D3D11_VIDEO_DECODER_DESC * pDesc,_Out_ UINT * pCount)
```

Явное объявление · строки 13242–13242

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059857"></a>

## GetVideoDecoderConfig

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 13248 · prototype

```
HRESULT STDMETHODCALLTYPE GetVideoDecoderConfig(_In_ const D3D11_VIDEO_DECODER_DESC * pDesc,_In_ UINT Index,_Out_ D3D11_VIDEO_DECODER_CONFIG * pConfig)
```

Явное объявление · строки 13248–13248

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059858"></a>

## GetContentProtectionCaps

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 13256 · prototype

```
HRESULT STDMETHODCALLTYPE GetContentProtectionCaps(_In_opt_ const GUID * pCryptoType,_In_opt_ const GUID * pDecoderProfile,_Out_ D3D11_VIDEO_CONTENT_PROTECTION_CAPS * pCaps)
```

Явное объявление · строки 13256–13256

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059859"></a>

## CheckCryptoKeyExchange

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 13264 · prototype

```
HRESULT STDMETHODCALLTYPE CheckCryptoKeyExchange(_In_ const GUID * pCryptoType,_In_opt_ const GUID * pDecoderProfile,_In_ UINT Index,_Out_ GUID * pKeyExchangeType)
```

Явное объявление · строки 13264–13264

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059860"></a>

## SetPrivateData

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 13274 · prototype

```
HRESULT STDMETHODCALLTYPE SetPrivateData(_In_ REFGUID guid,_In_ UINT DataSize,_In_reads_bytes_opt_ (DataSize)const void * pData)
```

Явное объявление · строки 13274–13274

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059861"></a>

## SetPrivateDataInterface

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 13282 · prototype

```
HRESULT STDMETHODCALLTYPE SetPrivateDataInterface(_In_ REFGUID guid,_In_opt_ const IUnknown * pData)
```

Явное объявление · строки 13282–13282

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059862"></a>

## ID3D11VideoDeviceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 13297 · prototype

```
BEGIN_INTERFACE ID3D11VideoDeviceVtbl::HRESULT(STDMETHODCALLTYPE * QueryInterface)
```

Явное объявление · строки 13297–13297

```
13297 Объявляет указатель на функцию в поле QueryInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059863"></a>

## ID3D11VideoDeviceVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 13303 · prototype

```
ID3D11VideoDeviceVtbl::ULONG(STDMETHODCALLTYPE * AddRef)
```

Явное объявление · строки 13303–13303

```
13303 Объявляет указатель на функцию в поле AddRef. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059864"></a>

## ID3D11VideoDeviceVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 13306 · prototype

```
ID3D11VideoDeviceVtbl::ULONG(STDMETHODCALLTYPE * Release)
```

Явное объявление · строки 13306–13306

```
13306 Объявляет указатель на функцию в поле Release. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059865"></a>

## ID3D11VideoDeviceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 13309 · prototype

```
ID3D11VideoDeviceVtbl::HRESULT(STDMETHODCALLTYPE * CreateVideoDecoder)
```

Явное объявление · строки 13309–13309

```
13309 Объявляет указатель на функцию в поле CreateVideoDecoder. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059866"></a>

## ID3D11VideoDeviceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 13318 · prototype

```
ID3D11VideoDeviceVtbl::HRESULT(STDMETHODCALLTYPE * CreateVideoProcessor)
```

Явное объявление · строки 13318–13318

```
13318 Объявляет указатель на функцию в поле CreateVideoProcessor. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059867"></a>

## ID3D11VideoDeviceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 13327 · prototype

```
ID3D11VideoDeviceVtbl::HRESULT(STDMETHODCALLTYPE * CreateAuthenticatedChannel)
```

Явное объявление · строки 13327–13327

```
13327 Объявляет указатель на функцию в поле CreateAuthenticatedChannel. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059868"></a>

## ID3D11VideoDeviceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 13334 · prototype

```
ID3D11VideoDeviceVtbl::HRESULT(STDMETHODCALLTYPE * CreateCryptoSession)
```

Явное объявление · строки 13334–13334

```
13334 Объявляет указатель на функцию в поле CreateCryptoSession. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059869"></a>

## ID3D11VideoDeviceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 13345 · prototype

```
ID3D11VideoDeviceVtbl::HRESULT(STDMETHODCALLTYPE * CreateVideoDecoderOutputView)
```

Явное объявление · строки 13345–13345

```
13345 Объявляет указатель на функцию в поле CreateVideoDecoderOutputView. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059870"></a>

## ID3D11VideoDeviceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 13354 · prototype

```
ID3D11VideoDeviceVtbl::HRESULT(STDMETHODCALLTYPE * CreateVideoProcessorInputView)
```

Явное объявление · строки 13354–13354

```
13354 Объявляет указатель на функцию в поле CreateVideoProcessorInputView. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059871"></a>

## ID3D11VideoDeviceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 13365 · prototype

```
ID3D11VideoDeviceVtbl::HRESULT(STDMETHODCALLTYPE * CreateVideoProcessorOutputView)
```

Явное объявление · строки 13365–13365

```
13365 Объявляет указатель на функцию в поле CreateVideoProcessorOutputView. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059872"></a>

## ID3D11VideoDeviceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 13376 · prototype

```
ID3D11VideoDeviceVtbl::HRESULT(STDMETHODCALLTYPE * CreateVideoProcessorEnumerator)
```

Явное объявление · строки 13376–13376

```
13376 Объявляет указатель на функцию в поле CreateVideoProcessorEnumerator. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059873"></a>

## ID3D11VideoDeviceVtbl::UINT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 13383 · prototype

```
ID3D11VideoDeviceVtbl::UINT(STDMETHODCALLTYPE * GetVideoDecoderProfileCount)
```

Явное объявление · строки 13383–13383

```
13383 Объявляет указатель на функцию в поле GetVideoDecoderProfileCount. Тип результата — UINT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059874"></a>

## ID3D11VideoDeviceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 13386 · prototype

```
ID3D11VideoDeviceVtbl::HRESULT(STDMETHODCALLTYPE * GetVideoDecoderProfile)
```

Явное объявление · строки 13386–13386

```
13386 Объявляет указатель на функцию в поле GetVideoDecoderProfile. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059875"></a>

## ID3D11VideoDeviceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 13393 · prototype

```
ID3D11VideoDeviceVtbl::HRESULT(STDMETHODCALLTYPE * CheckVideoDecoderFormat)
```

Явное объявление · строки 13393–13393

```
13393 Объявляет указатель на функцию в поле CheckVideoDecoderFormat. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059876"></a>

## ID3D11VideoDeviceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 13402 · prototype

```
ID3D11VideoDeviceVtbl::HRESULT(STDMETHODCALLTYPE * GetVideoDecoderConfigCount)
```

Явное объявление · строки 13402–13402

```
13402 Объявляет указатель на функцию в поле GetVideoDecoderConfigCount. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059877"></a>

## ID3D11VideoDeviceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 13409 · prototype

```
ID3D11VideoDeviceVtbl::HRESULT(STDMETHODCALLTYPE * GetVideoDecoderConfig)
```

Явное объявление · строки 13409–13409

```
13409 Объявляет указатель на функцию в поле GetVideoDecoderConfig. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059878"></a>

## ID3D11VideoDeviceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 13418 · prototype

```
ID3D11VideoDeviceVtbl::HRESULT(STDMETHODCALLTYPE * GetContentProtectionCaps)
```

Явное объявление · строки 13418–13418

```
13418 Объявляет указатель на функцию в поле GetContentProtectionCaps. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059879"></a>

## ID3D11VideoDeviceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 13427 · prototype

```
ID3D11VideoDeviceVtbl::HRESULT(STDMETHODCALLTYPE * CheckCryptoKeyExchange)
```

Явное объявление · строки 13427–13427

```
13427 Объявляет указатель на функцию в поле CheckCryptoKeyExchange. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059880"></a>

## ID3D11VideoDeviceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 13438 · prototype

```
ID3D11VideoDeviceVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateData)
```

Явное объявление · строки 13438–13438

```
13438 Объявляет указатель на функцию в поле SetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059881"></a>

## ID3D11VideoDeviceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 13447 · prototype

```
ID3D11VideoDeviceVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateDataInterface)
```

Явное объявление · строки 13447–13447

```
13447 Объявляет указатель на функцию в поле SetPrivateDataInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059882"></a>

## CreateShaderResourceView

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 13595 · prototype

```
HRESULT STDMETHODCALLTYPE CreateShaderResourceView(_In_ ID3D11Resource * pResource,_In_opt_ const D3D11_SHADER_RESOURCE_VIEW_DESC * pDesc,_COM_Outptr_opt_ ID3D11ShaderResourceView ** ppSRView)
```

Явное объявление · строки 13595–13595

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059883"></a>

## CreateUnorderedAccessView

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 13603 · prototype

```
HRESULT STDMETHODCALLTYPE CreateUnorderedAccessView(_In_ ID3D11Resource * pResource,_In_opt_ const D3D11_UNORDERED_ACCESS_VIEW_DESC * pDesc,_COM_Outptr_opt_ ID3D11UnorderedAccessView ** ppUAView)
```

Явное объявление · строки 13603–13603

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059884"></a>

## CreateRenderTargetView

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 13611 · prototype

```
HRESULT STDMETHODCALLTYPE CreateRenderTargetView(_In_ ID3D11Resource * pResource,_In_opt_ const D3D11_RENDER_TARGET_VIEW_DESC * pDesc,_COM_Outptr_opt_ ID3D11RenderTargetView ** ppRTView)
```

Явное объявление · строки 13611–13611

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059885"></a>

## CreateDepthStencilView

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 13619 · prototype

```
HRESULT STDMETHODCALLTYPE CreateDepthStencilView(_In_ ID3D11Resource * pResource,_In_opt_ const D3D11_DEPTH_STENCIL_VIEW_DESC * pDesc,_COM_Outptr_opt_ ID3D11DepthStencilView ** ppDepthStencilView)
```

Явное объявление · строки 13619–13619

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059886"></a>

## _In_reads_

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 13629 · prototype

```
HRESULT STDMETHODCALLTYPE CreateInputLayout (const D3D11_INPUT_ELEMENT_DESC * pInputElementDescs,_In_range_ (0,D3D11_IA_VERTEX_INPUT_STRUCTURE_ELEMENT_COUNT)UINT NumElements,_In_reads_ (BytecodeLength)const void * pShaderBytecodeWithInputSignature,_In_ SIZE_T BytecodeLength,_COM_Outptr_opt_ ID3D11InputLayout ** ppInputLayout) _In_reads_(NumElements) const
```

[Одноимённые определения макроса](macros.md#macro-2065)

Комментарий исходника

```
[annotation]
```

<a id="sym-2059887"></a>

## CreateVertexShader

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 13639 · prototype

```
HRESULT STDMETHODCALLTYPE CreateVertexShader(_In_reads_ (BytecodeLength)const void * pShaderBytecode,_In_ SIZE_T BytecodeLength,_In_opt_ ID3D11ClassLinkage * pClassLinkage,_COM_Outptr_opt_ ID3D11VertexShader ** ppVertexShader)
```

Явное объявление · строки 13639–13639

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059888"></a>

## CreateGeometryShader

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 13649 · prototype

```
HRESULT STDMETHODCALLTYPE CreateGeometryShader(_In_reads_ (BytecodeLength)const void * pShaderBytecode,_In_ SIZE_T BytecodeLength,_In_opt_ ID3D11ClassLinkage * pClassLinkage,_COM_Outptr_opt_ ID3D11GeometryShader ** ppGeometryShader)
```

Явное объявление · строки 13649–13649

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059889"></a>

## _In_reads_

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 13661 · prototype

```
HRESULT STDMETHODCALLTYPE CreateGeometryShaderWithStreamOutput (const void * pShaderBytecode,_In_ SIZE_T BytecodeLength,_In_reads_opt_ (NumEntries)const D3D11_SO_DECLARATION_ENTRY * pSODeclaration,_In_range_ (0,D3D11_SO_STREAM_COUNT * D3D11_SO_OUTPUT_COMPONENT_COUNT)UINT NumEntries,_In_reads_opt_ (NumStrides)const UINT * pBufferStrides,_In_range_ (0,D3D11_SO_BUFFER_SLOT_COUNT)UINT NumStrides,_In_ UINT RasterizedStream,_In_opt_ ID3D11ClassLinkage * pClassLinkage,_COM_Outptr_opt_ ID3D11GeometryShader ** ppGeometryShader) _In_reads_(BytecodeLength) const
```

[Одноимённые определения макроса](macros.md#macro-2065)

Комментарий исходника

```
[annotation]
```

<a id="sym-2059890"></a>

## CreatePixelShader

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 13679 · prototype

```
HRESULT STDMETHODCALLTYPE CreatePixelShader(_In_reads_ (BytecodeLength)const void * pShaderBytecode,_In_ SIZE_T BytecodeLength,_In_opt_ ID3D11ClassLinkage * pClassLinkage,_COM_Outptr_opt_ ID3D11PixelShader ** ppPixelShader)
```

Явное объявление · строки 13679–13679

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059891"></a>

## CreateHullShader

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 13689 · prototype

```
HRESULT STDMETHODCALLTYPE CreateHullShader(_In_reads_ (BytecodeLength)const void * pShaderBytecode,_In_ SIZE_T BytecodeLength,_In_opt_ ID3D11ClassLinkage * pClassLinkage,_COM_Outptr_opt_ ID3D11HullShader ** ppHullShader)
```

Явное объявление · строки 13689–13689

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059892"></a>

## CreateDomainShader

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 13699 · prototype

```
HRESULT STDMETHODCALLTYPE CreateDomainShader(_In_reads_ (BytecodeLength)const void * pShaderBytecode,_In_ SIZE_T BytecodeLength,_In_opt_ ID3D11ClassLinkage * pClassLinkage,_COM_Outptr_opt_ ID3D11DomainShader ** ppDomainShader)
```

Явное объявление · строки 13699–13699

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059893"></a>

## CreateComputeShader

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 13709 · prototype

```
HRESULT STDMETHODCALLTYPE CreateComputeShader(_In_reads_ (BytecodeLength)const void * pShaderBytecode,_In_ SIZE_T BytecodeLength,_In_opt_ ID3D11ClassLinkage * pClassLinkage,_COM_Outptr_opt_ ID3D11ComputeShader ** ppComputeShader)
```

Явное объявление · строки 13709–13709

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059894"></a>

## CreateClassLinkage

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 13719 · prototype

```
HRESULT STDMETHODCALLTYPE CreateClassLinkage(_COM_Outptr_ ID3D11ClassLinkage ** ppLinkage)
```

Явное объявление · строки 13719–13719

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059895"></a>

## CreateBlendState

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 13723 · prototype

```
HRESULT STDMETHODCALLTYPE CreateBlendState(_In_ const D3D11_BLEND_DESC * pBlendStateDesc,_COM_Outptr_opt_ ID3D11BlendState ** ppBlendState)
```

Явное объявление · строки 13723–13723

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059896"></a>

## CreateDepthStencilState

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 13729 · prototype

```
HRESULT STDMETHODCALLTYPE CreateDepthStencilState(_In_ const D3D11_DEPTH_STENCIL_DESC * pDepthStencilDesc,_COM_Outptr_opt_ ID3D11DepthStencilState ** ppDepthStencilState)
```

Явное объявление · строки 13729–13729

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059897"></a>

## CreateRasterizerState

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 13735 · prototype

```
HRESULT STDMETHODCALLTYPE CreateRasterizerState(_In_ const D3D11_RASTERIZER_DESC * pRasterizerDesc,_COM_Outptr_opt_ ID3D11RasterizerState ** ppRasterizerState)
```

Явное объявление · строки 13735–13735

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059898"></a>

## CreateSamplerState

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 13741 · prototype

```
HRESULT STDMETHODCALLTYPE CreateSamplerState(_In_ const D3D11_SAMPLER_DESC * pSamplerDesc,_COM_Outptr_opt_ ID3D11SamplerState ** ppSamplerState)
```

Явное объявление · строки 13741–13741

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059899"></a>

## CreateQuery

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 13747 · prototype

```
HRESULT STDMETHODCALLTYPE CreateQuery(_In_ const D3D11_QUERY_DESC * pQueryDesc,_COM_Outptr_opt_ ID3D11Query ** ppQuery)
```

Явное объявление · строки 13747–13747

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059900"></a>

## CreatePredicate

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 13753 · prototype

```
HRESULT STDMETHODCALLTYPE CreatePredicate(_In_ const D3D11_QUERY_DESC * pPredicateDesc,_COM_Outptr_opt_ ID3D11Predicate ** ppPredicate)
```

Явное объявление · строки 13753–13753

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059901"></a>

## CreateCounter

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 13759 · prototype

```
HRESULT STDMETHODCALLTYPE CreateCounter(_In_ const D3D11_COUNTER_DESC * pCounterDesc,_COM_Outptr_opt_ ID3D11Counter ** ppCounter)
```

Явное объявление · строки 13759–13759

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059902"></a>

## CreateDeferredContext

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 13765 · prototype

```
HRESULT STDMETHODCALLTYPE CreateDeferredContext(UINT ContextFlags,_COM_Outptr_opt_ ID3D11DeviceContext ** ppDeferredContext)
```

Явное объявление · строки 13765–13765

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059903"></a>

## OpenSharedResource

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 13770 · prototype

```
HRESULT STDMETHODCALLTYPE OpenSharedResource(_In_ HANDLE hResource,_In_ REFIID ReturnedInterface,_COM_Outptr_opt_ void ** ppResource)
```

Явное объявление · строки 13770–13770

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059904"></a>

## CheckFormatSupport

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 13778 · prototype

```
HRESULT STDMETHODCALLTYPE CheckFormatSupport(_In_ DXGI_FORMAT Format,_Out_ UINT * pFormatSupport)
```

Явное объявление · строки 13778–13778

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059905"></a>

## CheckMultisampleQualityLevels

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 13784 · prototype

```
HRESULT STDMETHODCALLTYPE CheckMultisampleQualityLevels(_In_ DXGI_FORMAT Format,_In_ UINT SampleCount,_Out_ UINT * pNumQualityLevels)
```

Явное объявление · строки 13784–13784

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059906"></a>

## CheckCounterInfo

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 13792 · prototype

```
void STDMETHODCALLTYPE CheckCounterInfo(_Out_ D3D11_COUNTER_INFO * pCounterInfo)
```

Явное объявление · строки 13792–13792

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059907"></a>

## CheckCounter

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 13796 · prototype

```
HRESULT STDMETHODCALLTYPE CheckCounter(_In_ const D3D11_COUNTER_DESC * pDesc,_Out_ D3D11_COUNTER_TYPE * pType,_Out_ UINT * pActiveCounters,_Out_writes_opt_ (* pNameLength)LPSTR szName,_Inout_opt_ UINT * pNameLength,_Out_writes_opt_ (* pUnitsLength)LPSTR szUnits,_Inout_opt_ UINT * pUnitsLength,_Out_writes_opt_ (* pDescriptionLength)LPSTR szDescription,_Inout_opt_ UINT * pDescriptionLength)
```

Явное объявление · строки 13796–13796

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059908"></a>

## CheckFeatureSupport

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 13816 · prototype

```
HRESULT STDMETHODCALLTYPE CheckFeatureSupport(D3D11_FEATURE Feature,_Out_writes_bytes_ (FeatureSupportDataSize)void * pFeatureSupportData,UINT FeatureSupportDataSize)
```

Явное объявление · строки 13816–13816

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059909"></a>

## GetPrivateData

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 13822 · prototype

```
HRESULT STDMETHODCALLTYPE GetPrivateData(_In_ REFGUID guid,_Inout_ UINT * pDataSize,_Out_writes_bytes_opt_ (* pDataSize)void * pData)
```

Явное объявление · строки 13822–13822

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059910"></a>

## SetPrivateData

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 13830 · prototype

```
HRESULT STDMETHODCALLTYPE SetPrivateData(_In_ REFGUID guid,_In_ UINT DataSize,_In_reads_bytes_opt_ (DataSize)const void * pData)
```

Явное объявление · строки 13830–13830

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059911"></a>

## SetPrivateDataInterface

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 13838 · prototype

```
HRESULT STDMETHODCALLTYPE SetPrivateDataInterface(_In_ REFGUID guid,_In_opt_ const IUnknown * pData)
```

Явное объявление · строки 13838–13838

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059912"></a>

## GetFeatureLevel

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 13844 · prototype

```
D3D_FEATURE_LEVEL STDMETHODCALLTYPE GetFeatureLevel(void)
```

Явное объявление · строки 13844–13844

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059913"></a>

## GetCreationFlags

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 13846 · prototype

```
UINT STDMETHODCALLTYPE GetCreationFlags(void)
```

Явное объявление · строки 13846–13846

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059914"></a>

## GetDeviceRemovedReason

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 13848 · prototype

```
HRESULT STDMETHODCALLTYPE GetDeviceRemovedReason(void)
```

Явное объявление · строки 13848–13848

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059915"></a>

## GetImmediateContext

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 13850 · prototype

```
void STDMETHODCALLTYPE GetImmediateContext(_Outptr_ ID3D11DeviceContext ** ppImmediateContext)
```

Явное объявление · строки 13850–13850

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059916"></a>

## SetExceptionMode

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 13854 · prototype

```
HRESULT STDMETHODCALLTYPE SetExceptionMode(UINT RaiseFlags)
```

Явное объявление · строки 13854–13854

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059917"></a>

## GetExceptionMode

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 13857 · prototype

```
UINT STDMETHODCALLTYPE GetExceptionMode(void)
```

Явное объявление · строки 13857–13857

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059918"></a>

## ID3D11DeviceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 13868 · prototype

```
BEGIN_INTERFACE ID3D11DeviceVtbl::HRESULT(STDMETHODCALLTYPE * QueryInterface)
```

Явное объявление · строки 13868–13868

```
13868 Объявляет указатель на функцию в поле QueryInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059919"></a>

## ID3D11DeviceVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 13874 · prototype

```
ID3D11DeviceVtbl::ULONG(STDMETHODCALLTYPE * AddRef)
```

Явное объявление · строки 13874–13874

```
13874 Объявляет указатель на функцию в поле AddRef. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059920"></a>

## ID3D11DeviceVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 13877 · prototype

```
ID3D11DeviceVtbl::ULONG(STDMETHODCALLTYPE * Release)
```

Явное объявление · строки 13877–13877

```
13877 Объявляет указатель на функцию в поле Release. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059921"></a>

## ID3D11DeviceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 13880 · prototype

```
ID3D11DeviceVtbl::HRESULT(STDMETHODCALLTYPE * CreateBuffer)
```

Явное объявление · строки 13880–13880

```
13880 Объявляет указатель на функцию в поле CreateBuffer. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059922"></a>

## ID3D11DeviceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 13889 · prototype

```
ID3D11DeviceVtbl::HRESULT(STDMETHODCALLTYPE * CreateTexture1D)
```

Явное объявление · строки 13889–13889

```
13889 Объявляет указатель на функцию в поле CreateTexture1D. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059923"></a>

## ID3D11DeviceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 13898 · prototype

```
ID3D11DeviceVtbl::HRESULT(STDMETHODCALLTYPE * CreateTexture2D)
```

Явное объявление · строки 13898–13898

```
13898 Объявляет указатель на функцию в поле CreateTexture2D. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059924"></a>

## ID3D11DeviceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 13907 · prototype

```
ID3D11DeviceVtbl::HRESULT(STDMETHODCALLTYPE * CreateTexture3D)
```

Явное объявление · строки 13907–13907

```
13907 Объявляет указатель на функцию в поле CreateTexture3D. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059925"></a>

## ID3D11DeviceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 13916 · prototype

```
ID3D11DeviceVtbl::HRESULT(STDMETHODCALLTYPE * CreateShaderResourceView)
```

Явное объявление · строки 13916–13916

```
13916 Объявляет указатель на функцию в поле CreateShaderResourceView. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059926"></a>

## ID3D11DeviceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 13925 · prototype

```
ID3D11DeviceVtbl::HRESULT(STDMETHODCALLTYPE * CreateUnorderedAccessView)
```

Явное объявление · строки 13925–13925

```
13925 Объявляет указатель на функцию в поле CreateUnorderedAccessView. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059927"></a>

## ID3D11DeviceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 13934 · prototype

```
ID3D11DeviceVtbl::HRESULT(STDMETHODCALLTYPE * CreateRenderTargetView)
```

Явное объявление · строки 13934–13934

```
13934 Объявляет указатель на функцию в поле CreateRenderTargetView. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059928"></a>

## ID3D11DeviceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 13943 · prototype

```
ID3D11DeviceVtbl::HRESULT(STDMETHODCALLTYPE * CreateDepthStencilView)
```

Явное объявление · строки 13943–13943

```
13943 Объявляет указатель на функцию в поле CreateDepthStencilView. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059929"></a>

## ID3D11DeviceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 13952 · prototype

```
ID3D11DeviceVtbl::HRESULT(STDMETHODCALLTYPE * CreateInputLayout)
```

Явное объявление · строки 13952–13952

```
13952 Объявляет указатель на функцию в поле CreateInputLayout. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059930"></a>

## ID3D11DeviceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 13965 · prototype

```
ID3D11DeviceVtbl::HRESULT(STDMETHODCALLTYPE * CreateVertexShader)
```

Явное объявление · строки 13965–13965

```
13965 Объявляет указатель на функцию в поле CreateVertexShader. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059931"></a>

## ID3D11DeviceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 13976 · prototype

```
ID3D11DeviceVtbl::HRESULT(STDMETHODCALLTYPE * CreateGeometryShader)
```

Явное объявление · строки 13976–13976

```
13976 Объявляет указатель на функцию в поле CreateGeometryShader. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059932"></a>

## ID3D11DeviceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 13987 · prototype

```
ID3D11DeviceVtbl::HRESULT(STDMETHODCALLTYPE * CreateGeometryShaderWithStreamOutput)
```

Явное объявление · строки 13987–13987

```
13987 Объявляет указатель на функцию в поле CreateGeometryShaderWithStreamOutput. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059933"></a>

## ID3D11DeviceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 14008 · prototype

```
ID3D11DeviceVtbl::HRESULT(STDMETHODCALLTYPE * CreatePixelShader)
```

Явное объявление · строки 14008–14008

```
14008 Объявляет указатель на функцию в поле CreatePixelShader. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059934"></a>

## ID3D11DeviceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 14019 · prototype

```
ID3D11DeviceVtbl::HRESULT(STDMETHODCALLTYPE * CreateHullShader)
```

Явное объявление · строки 14019–14019

```
14019 Объявляет указатель на функцию в поле CreateHullShader. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059935"></a>

## ID3D11DeviceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 14030 · prototype

```
ID3D11DeviceVtbl::HRESULT(STDMETHODCALLTYPE * CreateDomainShader)
```

Явное объявление · строки 14030–14030

```
14030 Объявляет указатель на функцию в поле CreateDomainShader. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059936"></a>

## ID3D11DeviceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 14041 · prototype

```
ID3D11DeviceVtbl::HRESULT(STDMETHODCALLTYPE * CreateComputeShader)
```

Явное объявление · строки 14041–14041

```
14041 Объявляет указатель на функцию в поле CreateComputeShader. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059937"></a>

## ID3D11DeviceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 14052 · prototype

```
ID3D11DeviceVtbl::HRESULT(STDMETHODCALLTYPE * CreateClassLinkage)
```

Явное объявление · строки 14052–14052

```
14052 Объявляет указатель на функцию в поле CreateClassLinkage. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059938"></a>

## ID3D11DeviceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 14057 · prototype

```
ID3D11DeviceVtbl::HRESULT(STDMETHODCALLTYPE * CreateBlendState)
```

Явное объявление · строки 14057–14057

```
14057 Объявляет указатель на функцию в поле CreateBlendState. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059939"></a>

## ID3D11DeviceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 14064 · prototype

```
ID3D11DeviceVtbl::HRESULT(STDMETHODCALLTYPE * CreateDepthStencilState)
```

Явное объявление · строки 14064–14064

```
14064 Объявляет указатель на функцию в поле CreateDepthStencilState. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059940"></a>

## ID3D11DeviceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 14071 · prototype

```
ID3D11DeviceVtbl::HRESULT(STDMETHODCALLTYPE * CreateRasterizerState)
```

Явное объявление · строки 14071–14071

```
14071 Объявляет указатель на функцию в поле CreateRasterizerState. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059941"></a>

## ID3D11DeviceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 14078 · prototype

```
ID3D11DeviceVtbl::HRESULT(STDMETHODCALLTYPE * CreateSamplerState)
```

Явное объявление · строки 14078–14078

```
14078 Объявляет указатель на функцию в поле CreateSamplerState. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059942"></a>

## ID3D11DeviceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 14085 · prototype

```
ID3D11DeviceVtbl::HRESULT(STDMETHODCALLTYPE * CreateQuery)
```

Явное объявление · строки 14085–14085

```
14085 Объявляет указатель на функцию в поле CreateQuery. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059943"></a>

## ID3D11DeviceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 14092 · prototype

```
ID3D11DeviceVtbl::HRESULT(STDMETHODCALLTYPE * CreatePredicate)
```

Явное объявление · строки 14092–14092

```
14092 Объявляет указатель на функцию в поле CreatePredicate. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059944"></a>

## ID3D11DeviceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 14099 · prototype

```
ID3D11DeviceVtbl::HRESULT(STDMETHODCALLTYPE * CreateCounter)
```

Явное объявление · строки 14099–14099

```
14099 Объявляет указатель на функцию в поле CreateCounter. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059945"></a>

## ID3D11DeviceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 14106 · prototype

```
ID3D11DeviceVtbl::HRESULT(STDMETHODCALLTYPE * CreateDeferredContext)
```

Явное объявление · строки 14106–14106

```
14106 Объявляет указатель на функцию в поле CreateDeferredContext. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059946"></a>

## ID3D11DeviceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 14112 · prototype

```
ID3D11DeviceVtbl::HRESULT(STDMETHODCALLTYPE * OpenSharedResource)
```

Явное объявление · строки 14112–14112

```
14112 Объявляет указатель на функцию в поле OpenSharedResource. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059947"></a>

## ID3D11DeviceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 14121 · prototype

```
ID3D11DeviceVtbl::HRESULT(STDMETHODCALLTYPE * CheckFormatSupport)
```

Явное объявление · строки 14121–14121

```
14121 Объявляет указатель на функцию в поле CheckFormatSupport. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059948"></a>

## ID3D11DeviceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 14128 · prototype

```
ID3D11DeviceVtbl::HRESULT(STDMETHODCALLTYPE * CheckMultisampleQualityLevels)
```

Явное объявление · строки 14128–14128

```
14128 Объявляет указатель на функцию в поле CheckMultisampleQualityLevels. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059949"></a>

## ID3D11DeviceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 14142 · prototype

```
ID3D11DeviceVtbl::HRESULT(STDMETHODCALLTYPE * CheckCounter)
```

Явное объявление · строки 14142–14142

```
14142 Объявляет указатель на функцию в поле CheckCounter. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059950"></a>

## ID3D11DeviceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 14163 · prototype

```
ID3D11DeviceVtbl::HRESULT(STDMETHODCALLTYPE * CheckFeatureSupport)
```

Явное объявление · строки 14163–14163

```
14163 Объявляет указатель на функцию в поле CheckFeatureSupport. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059951"></a>

## ID3D11DeviceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 14170 · prototype

```
ID3D11DeviceVtbl::HRESULT(STDMETHODCALLTYPE * GetPrivateData)
```

Явное объявление · строки 14170–14170

```
14170 Объявляет указатель на функцию в поле GetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059952"></a>

## ID3D11DeviceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 14179 · prototype

```
ID3D11DeviceVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateData)
```

Явное объявление · строки 14179–14179

```
14179 Объявляет указатель на функцию в поле SetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059953"></a>

## ID3D11DeviceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 14188 · prototype

```
ID3D11DeviceVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateDataInterface)
```

Явное объявление · строки 14188–14188

```
14188 Объявляет указатель на функцию в поле SetPrivateDataInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059954"></a>

## ID3D11DeviceVtbl::D3D_FEATURE_LEVEL

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 14195 · prototype

```
ID3D11DeviceVtbl::D3D_FEATURE_LEVEL(STDMETHODCALLTYPE * GetFeatureLevel)
```

Явное объявление · строки 14195–14195

```
14195 Объявляет указатель на функцию в поле GetFeatureLevel. Тип результата — D3D_FEATURE_LEVEL. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059955"></a>

## ID3D11DeviceVtbl::UINT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 14198 · prototype

```
ID3D11DeviceVtbl::UINT(STDMETHODCALLTYPE * GetCreationFlags)
```

Явное объявление · строки 14198–14198

```
14198 Объявляет указатель на функцию в поле GetCreationFlags. Тип результата — UINT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059956"></a>

## ID3D11DeviceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 14201 · prototype

```
ID3D11DeviceVtbl::HRESULT(STDMETHODCALLTYPE * GetDeviceRemovedReason)
```

Явное объявление · строки 14201–14201

```
14201 Объявляет указатель на функцию в поле GetDeviceRemovedReason. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059957"></a>

## ID3D11DeviceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 14209 · prototype

```
ID3D11DeviceVtbl::HRESULT(STDMETHODCALLTYPE * SetExceptionMode)
```

Явное объявление · строки 14209–14209

```
14209 Объявляет указатель на функцию в поле SetExceptionMode. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059958"></a>

## ID3D11DeviceVtbl::UINT

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 14213 · prototype

```
ID3D11DeviceVtbl::UINT(STDMETHODCALLTYPE * GetExceptionMode)
```

Явное объявление · строки 14213–14213

```
14213 Объявляет указатель на функцию в поле GetExceptionMode. Тип результата — UINT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059959"></a>

## D3D11CreateDevice

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 14447 · prototype

```
HRESULT WINAPI D3D11CreateDevice(_In_opt_ IDXGIAdapter * pAdapter,D3D_DRIVER_TYPE DriverType,HMODULE Software,UINT Flags,_In_reads_opt_ (FeatureLevels)CONST D3D_FEATURE_LEVEL * pFeatureLevels,UINT FeatureLevels,UINT SDKVersion,_COM_Outptr_opt_ ID3D11Device ** ppDevice,_Out_opt_ D3D_FEATURE_LEVEL * pFeatureLevel,_COM_Outptr_opt_ ID3D11DeviceContext ** ppImmediateContext)
```

Реализация для этой записи пока не установлена.

<a id="sym-2059960"></a>

## D3D11CreateDeviceAndSwapChain

Source/ThirdParty/Windows/DirectX/include/D3D11.h, строка 14521 · prototype

```
HRESULT WINAPI D3D11CreateDeviceAndSwapChain(_In_opt_ IDXGIAdapter * pAdapter,D3D_DRIVER_TYPE DriverType,HMODULE Software,UINT Flags,_In_reads_opt_ (FeatureLevels)CONST D3D_FEATURE_LEVEL * pFeatureLevels,UINT FeatureLevels,UINT SDKVersion,_In_opt_ CONST DXGI_SWAP_CHAIN_DESC * pSwapChainDesc,_COM_Outptr_opt_ IDXGISwapChain ** ppSwapChain,_COM_Outptr_opt_ ID3D11Device ** ppDevice,_Out_opt_ D3D_FEATURE_LEVEL * pFeatureLevel,_COM_Outptr_opt_ ID3D11DeviceContext ** ppImmediateContext)
```

Реализация для этой записи пока не установлена.

<a id="sym-2059961"></a>

## DEFINE_ENUM_FLAG_OPERATORS

Source/ThirdParty/Windows/DirectX/include/D3D11SDKLayers.h, строка 130 · prototype

```
DEFINE_ENUM_FLAG_OPERATORS(D3D11_RLDO_FLAGS)
```

[Одноимённые определения макроса](macros.md#macro-402)

<a id="sym-2059962"></a>

## GetFeatureMask

Source/ThirdParty/Windows/DirectX/include/D3D11SDKLayers.h, строка 154 · prototype

```
UINT STDMETHODCALLTYPE GetFeatureMask(void)
```

Явное объявление · строки 154–154

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059963"></a>

## SetPresentPerRenderOpDelay

Source/ThirdParty/Windows/DirectX/include/D3D11SDKLayers.h, строка 156 · prototype

```
HRESULT STDMETHODCALLTYPE SetPresentPerRenderOpDelay(UINT Milliseconds)
```

Явное объявление · строки 156–156

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059964"></a>

## GetPresentPerRenderOpDelay

Source/ThirdParty/Windows/DirectX/include/D3D11SDKLayers.h, строка 159 · prototype

```
UINT STDMETHODCALLTYPE GetPresentPerRenderOpDelay(void)
```

Явное объявление · строки 159–159

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059965"></a>

## SetSwapChain

Source/ThirdParty/Windows/DirectX/include/D3D11SDKLayers.h, строка 161 · prototype

```
HRESULT STDMETHODCALLTYPE SetSwapChain(_In_opt_ IDXGISwapChain * pSwapChain)
```

Явное объявление · строки 161–161

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059966"></a>

## GetSwapChain

Source/ThirdParty/Windows/DirectX/include/D3D11SDKLayers.h, строка 165 · prototype

```
HRESULT STDMETHODCALLTYPE GetSwapChain(_Out_ IDXGISwapChain ** ppSwapChain)
```

Явное объявление · строки 165–165

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059967"></a>

## ValidateContext

Source/ThirdParty/Windows/DirectX/include/D3D11SDKLayers.h, строка 169 · prototype

```
HRESULT STDMETHODCALLTYPE ValidateContext(_In_ ID3D11DeviceContext * pContext)
```

Явное объявление · строки 169–169

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059968"></a>

## ReportLiveDeviceObjects

Source/ThirdParty/Windows/DirectX/include/D3D11SDKLayers.h, строка 173 · prototype

```
HRESULT STDMETHODCALLTYPE ReportLiveDeviceObjects(D3D11_RLDO_FLAGS Flags)
```

Явное объявление · строки 173–173

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059969"></a>

## ValidateContextForDispatch

Source/ThirdParty/Windows/DirectX/include/D3D11SDKLayers.h, строка 176 · prototype

```
HRESULT STDMETHODCALLTYPE ValidateContextForDispatch(_In_ ID3D11DeviceContext * pContext)
```

Явное объявление · строки 176–176

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059970"></a>

## ID3D11DebugVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11SDKLayers.h, строка 189 · prototype

```
BEGIN_INTERFACE ID3D11DebugVtbl::HRESULT(STDMETHODCALLTYPE * QueryInterface)
```

Явное объявление · строки 189–189

```
189 Объявляет указатель на функцию в поле QueryInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059971"></a>

## ID3D11DebugVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D11SDKLayers.h, строка 195 · prototype

```
ID3D11DebugVtbl::ULONG(STDMETHODCALLTYPE * AddRef)
```

Явное объявление · строки 195–195

```
195 Объявляет указатель на функцию в поле AddRef. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059972"></a>

## ID3D11DebugVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D11SDKLayers.h, строка 198 · prototype

```
ID3D11DebugVtbl::ULONG(STDMETHODCALLTYPE * Release)
```

Явное объявление · строки 198–198

```
198 Объявляет указатель на функцию в поле Release. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059973"></a>

## ID3D11DebugVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11SDKLayers.h, строка 201 · prototype

```
ID3D11DebugVtbl::HRESULT(STDMETHODCALLTYPE * SetFeatureMask)
```

Явное объявление · строки 201–201

```
201 Объявляет указатель на функцию в поле SetFeatureMask. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059974"></a>

## ID3D11DebugVtbl::UINT

Source/ThirdParty/Windows/DirectX/include/D3D11SDKLayers.h, строка 205 · prototype

```
ID3D11DebugVtbl::UINT(STDMETHODCALLTYPE * GetFeatureMask)
```

Явное объявление · строки 205–205

```
205 Объявляет указатель на функцию в поле GetFeatureMask. Тип результата — UINT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059975"></a>

## ID3D11DebugVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11SDKLayers.h, строка 208 · prototype

```
ID3D11DebugVtbl::HRESULT(STDMETHODCALLTYPE * SetPresentPerRenderOpDelay)
```

Явное объявление · строки 208–208

```
208 Объявляет указатель на функцию в поле SetPresentPerRenderOpDelay. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059976"></a>

## ID3D11DebugVtbl::UINT

Source/ThirdParty/Windows/DirectX/include/D3D11SDKLayers.h, строка 212 · prototype

```
ID3D11DebugVtbl::UINT(STDMETHODCALLTYPE * GetPresentPerRenderOpDelay)
```

Явное объявление · строки 212–212

```
212 Объявляет указатель на функцию в поле GetPresentPerRenderOpDelay. Тип результата — UINT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059977"></a>

## ID3D11DebugVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11SDKLayers.h, строка 215 · prototype

```
ID3D11DebugVtbl::HRESULT(STDMETHODCALLTYPE * SetSwapChain)
```

Явное объявление · строки 215–215

```
215 Объявляет указатель на функцию в поле SetSwapChain. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059978"></a>

## ID3D11DebugVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11SDKLayers.h, строка 220 · prototype

```
ID3D11DebugVtbl::HRESULT(STDMETHODCALLTYPE * GetSwapChain)
```

Явное объявление · строки 220–220

```
220 Объявляет указатель на функцию в поле GetSwapChain. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059979"></a>

## ID3D11DebugVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11SDKLayers.h, строка 225 · prototype

```
ID3D11DebugVtbl::HRESULT(STDMETHODCALLTYPE * ValidateContext)
```

Явное объявление · строки 225–225

```
225 Объявляет указатель на функцию в поле ValidateContext. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059980"></a>

## ID3D11DebugVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11SDKLayers.h, строка 230 · prototype

```
ID3D11DebugVtbl::HRESULT(STDMETHODCALLTYPE * ReportLiveDeviceObjects)
```

Явное объявление · строки 230–230

```
230 Объявляет указатель на функцию в поле ReportLiveDeviceObjects. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059981"></a>

## ID3D11DebugVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11SDKLayers.h, строка 234 · prototype

```
ID3D11DebugVtbl::HRESULT(STDMETHODCALLTYPE * ValidateContextForDispatch)
```

Явное объявление · строки 234–234

```
234 Объявляет указатель на функцию в поле ValidateContextForDispatch. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059982"></a>

## GetUseRef

Source/ThirdParty/Windows/DirectX/include/D3D11SDKLayers.h, строка 331 · prototype

```
BOOL STDMETHODCALLTYPE GetUseRef(void)
```

Явное объявление · строки 331–331

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059983"></a>

## ID3D11SwitchToRefVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11SDKLayers.h, строка 342 · prototype

```
BEGIN_INTERFACE ID3D11SwitchToRefVtbl::HRESULT(STDMETHODCALLTYPE * QueryInterface)
```

Явное объявление · строки 342–342

```
342 Объявляет указатель на функцию в поле QueryInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059984"></a>

## ID3D11SwitchToRefVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D11SDKLayers.h, строка 348 · prototype

```
ID3D11SwitchToRefVtbl::ULONG(STDMETHODCALLTYPE * AddRef)
```

Явное объявление · строки 348–348

```
348 Объявляет указатель на функцию в поле AddRef. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059985"></a>

## ID3D11SwitchToRefVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D11SDKLayers.h, строка 351 · prototype

```
ID3D11SwitchToRefVtbl::ULONG(STDMETHODCALLTYPE * Release)
```

Явное объявление · строки 351–351

```
351 Объявляет указатель на функцию в поле Release. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059986"></a>

## ID3D11SwitchToRefVtbl::BOOL

Source/ThirdParty/Windows/DirectX/include/D3D11SDKLayers.h, строка 354 · prototype

```
ID3D11SwitchToRefVtbl::BOOL(STDMETHODCALLTYPE * SetUseRef)
```

Явное объявление · строки 354–354

```
354 Объявляет указатель на функцию в поле SetUseRef. Тип результата — BOOL. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059987"></a>

## ID3D11SwitchToRefVtbl::BOOL

Source/ThirdParty/Windows/DirectX/include/D3D11SDKLayers.h, строка 358 · prototype

```
ID3D11SwitchToRefVtbl::BOOL(STDMETHODCALLTYPE * GetUseRef)
```

Явное объявление · строки 358–358

```
358 Объявляет указатель на функцию в поле GetUseRef. Тип результата — BOOL. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059988"></a>

## SetShaderTrackingOptions

Source/ThirdParty/Windows/DirectX/include/D3D11SDKLayers.h, строка 468 · prototype

```
HRESULT STDMETHODCALLTYPE SetShaderTrackingOptions(_In_ IUnknown * pShader,_In_ UINT Options)
```

Явное объявление · строки 468–468

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2059989"></a>

## ID3D11TracingDeviceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11SDKLayers.h, строка 483 · prototype

```
BEGIN_INTERFACE ID3D11TracingDeviceVtbl::HRESULT(STDMETHODCALLTYPE * QueryInterface)
```

Явное объявление · строки 483–483

```
483 Объявляет указатель на функцию в поле QueryInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059990"></a>

## ID3D11TracingDeviceVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D11SDKLayers.h, строка 489 · prototype

```
ID3D11TracingDeviceVtbl::ULONG(STDMETHODCALLTYPE * AddRef)
```

Явное объявление · строки 489–489

```
489 Объявляет указатель на функцию в поле AddRef. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059991"></a>

## ID3D11TracingDeviceVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D11SDKLayers.h, строка 492 · prototype

```
ID3D11TracingDeviceVtbl::ULONG(STDMETHODCALLTYPE * Release)
```

Явное объявление · строки 492–492

```
492 Объявляет указатель на функцию в поле Release. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059992"></a>

## ID3D11TracingDeviceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11SDKLayers.h, строка 495 · prototype

```
ID3D11TracingDeviceVtbl::HRESULT(STDMETHODCALLTYPE * SetShaderTrackingOptionsByType)
```

Явное объявление · строки 495–495

```
495 Объявляет указатель на функцию в поле SetShaderTrackingOptionsByType. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059993"></a>

## ID3D11TracingDeviceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11SDKLayers.h, строка 502 · prototype

```
ID3D11TracingDeviceVtbl::HRESULT(STDMETHODCALLTYPE * SetShaderTrackingOptions)
```

Явное объявление · строки 502–502

```
502 Объявляет указатель на функцию в поле SetShaderTrackingOptions. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059994"></a>

## ID3D11RefTrackingOptionsVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11SDKLayers.h, строка 576 · prototype

```
BEGIN_INTERFACE ID3D11RefTrackingOptionsVtbl::HRESULT(STDMETHODCALLTYPE * QueryInterface)
```

Явное объявление · строки 576–576

```
576 Объявляет указатель на функцию в поле QueryInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059995"></a>

## ID3D11RefTrackingOptionsVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D11SDKLayers.h, строка 582 · prototype

```
ID3D11RefTrackingOptionsVtbl::ULONG(STDMETHODCALLTYPE * AddRef)
```

Явное объявление · строки 582–582

```
582 Объявляет указатель на функцию в поле AddRef. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059996"></a>

## ID3D11RefTrackingOptionsVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D11SDKLayers.h, строка 585 · prototype

```
ID3D11RefTrackingOptionsVtbl::ULONG(STDMETHODCALLTYPE * Release)
```

Явное объявление · строки 585–585

```
585 Объявляет указатель на функцию в поле Release. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059997"></a>

## ID3D11RefTrackingOptionsVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11SDKLayers.h, строка 588 · prototype

```
ID3D11RefTrackingOptionsVtbl::HRESULT(STDMETHODCALLTYPE * SetTrackingOptions)
```

Явное объявление · строки 588–588

```
588 Объявляет указатель на функцию в поле SetTrackingOptions. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059998"></a>

## ID3D11RefDefaultTrackingOptionsVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11SDKLayers.h, строка 657 · prototype

```
BEGIN_INTERFACE ID3D11RefDefaultTrackingOptionsVtbl::HRESULT(STDMETHODCALLTYPE * QueryInterface)
```

Явное объявление · строки 657–657

```
657 Объявляет указатель на функцию в поле QueryInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2059999"></a>

## ID3D11RefDefaultTrackingOptionsVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D11SDKLayers.h, строка 663 · prototype

```
ID3D11RefDefaultTrackingOptionsVtbl::ULONG(STDMETHODCALLTYPE * AddRef)
```

Явное объявление · строки 663–663

```
663 Объявляет указатель на функцию в поле AddRef. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060000"></a>

## ID3D11RefDefaultTrackingOptionsVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D11SDKLayers.h, строка 666 · prototype

```
ID3D11RefDefaultTrackingOptionsVtbl::ULONG(STDMETHODCALLTYPE * Release)
```

Явное объявление · строки 666–666

```
666 Объявляет указатель на функцию в поле Release. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

