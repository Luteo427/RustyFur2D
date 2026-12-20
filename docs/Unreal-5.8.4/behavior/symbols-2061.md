# Записи 2060001–2061000

[По модулям](README.md) · [Предыдущий том](symbols-2060.md) · [Следующий том](symbols-2062.md)

<a id="sym-2060001"></a>

## ID3D11RefDefaultTrackingOptionsVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11SDKLayers.h, строка 669 · prototype

```
ID3D11RefDefaultTrackingOptionsVtbl::HRESULT(STDMETHODCALLTYPE * SetTrackingOptions)
```

Явное объявление · строки 669–669

```
669 Объявляет указатель на функцию в поле SetTrackingOptions. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060002"></a>

## D3D11_MESSAGE::_Field_size_

Source/ThirdParty/Windows/DirectX/include/D3D11SDKLayers.h, строка 2111 · prototype

```
D3D11_MESSAGE::_Field_size_(DescriptionByteLength) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

Комментарий исходника

```
[annotation]
```

<a id="sym-2060003"></a>

## D3D11_INFO_QUEUE_FILTER_DESC::_Field_size_

Source/ThirdParty/Windows/DirectX/include/D3D11SDKLayers.h, строка 2119 · prototype

```
D3D11_INFO_QUEUE_FILTER_DESC::_Field_size_(NumCategories)
```

[Одноимённые определения макроса](macros.md#macro-2062)

Комментарий исходника

```
[annotation]
```

<a id="sym-2060004"></a>

## D3D11_INFO_QUEUE_FILTER_DESC::_Field_size_

Source/ThirdParty/Windows/DirectX/include/D3D11SDKLayers.h, строка 2122 · prototype

```
D3D11_INFO_QUEUE_FILTER_DESC::_Field_size_(NumSeverities)
```

[Одноимённые определения макроса](macros.md#macro-2062)

Комментарий исходника

```
[annotation]
```

<a id="sym-2060005"></a>

## D3D11_INFO_QUEUE_FILTER_DESC::_Field_size_

Source/ThirdParty/Windows/DirectX/include/D3D11SDKLayers.h, строка 2125 · prototype

```
D3D11_INFO_QUEUE_FILTER_DESC::_Field_size_(NumIDs)
```

[Одноимённые определения макроса](macros.md#macro-2062)

Комментарий исходника

```
[annotation]
```

<a id="sym-2060006"></a>

## ClearStoredMessages

Source/ThirdParty/Windows/DirectX/include/D3D11SDKLayers.h, строка 2159 · prototype

```
void STDMETHODCALLTYPE ClearStoredMessages(void)
```

Явное объявление · строки 2159–2159

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060007"></a>

## GetMessage

Source/ThirdParty/Windows/DirectX/include/D3D11SDKLayers.h, строка 2161 · prototype

```
HRESULT STDMETHODCALLTYPE GetMessage(_In_ UINT64 MessageIndex,_Out_writes_bytes_opt_ (* pMessageByteLength)D3D11_MESSAGE * pMessage,_Inout_ SIZE_T * pMessageByteLength)
```

Явное объявление · строки 2161–2161

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060008"></a>

## GetNumMessagesAllowedByStorageFilter

Source/ThirdParty/Windows/DirectX/include/D3D11SDKLayers.h, строка 2169 · prototype

```
UINT64 STDMETHODCALLTYPE GetNumMessagesAllowedByStorageFilter(void)
```

Явное объявление · строки 2169–2169

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060009"></a>

## GetNumMessagesDeniedByStorageFilter

Source/ThirdParty/Windows/DirectX/include/D3D11SDKLayers.h, строка 2171 · prototype

```
UINT64 STDMETHODCALLTYPE GetNumMessagesDeniedByStorageFilter(void)
```

Явное объявление · строки 2171–2171

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060010"></a>

## GetNumStoredMessages

Source/ThirdParty/Windows/DirectX/include/D3D11SDKLayers.h, строка 2173 · prototype

```
UINT64 STDMETHODCALLTYPE GetNumStoredMessages(void)
```

Явное объявление · строки 2173–2173

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060011"></a>

## GetNumStoredMessagesAllowedByRetrievalFilter

Source/ThirdParty/Windows/DirectX/include/D3D11SDKLayers.h, строка 2175 · prototype

```
UINT64 STDMETHODCALLTYPE GetNumStoredMessagesAllowedByRetrievalFilter(void)
```

Явное объявление · строки 2175–2175

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060012"></a>

## GetNumMessagesDiscardedByMessageCountLimit

Source/ThirdParty/Windows/DirectX/include/D3D11SDKLayers.h, строка 2177 · prototype

```
UINT64 STDMETHODCALLTYPE GetNumMessagesDiscardedByMessageCountLimit(void)
```

Явное объявление · строки 2177–2177

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060013"></a>

## GetMessageCountLimit

Source/ThirdParty/Windows/DirectX/include/D3D11SDKLayers.h, строка 2179 · prototype

```
UINT64 STDMETHODCALLTYPE GetMessageCountLimit(void)
```

Явное объявление · строки 2179–2179

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060014"></a>

## AddStorageFilterEntries

Source/ThirdParty/Windows/DirectX/include/D3D11SDKLayers.h, строка 2181 · prototype

```
HRESULT STDMETHODCALLTYPE AddStorageFilterEntries(_In_ D3D11_INFO_QUEUE_FILTER * pFilter)
```

Явное объявление · строки 2181–2181

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060015"></a>

## GetStorageFilter

Source/ThirdParty/Windows/DirectX/include/D3D11SDKLayers.h, строка 2185 · prototype

```
HRESULT STDMETHODCALLTYPE GetStorageFilter(_Out_writes_bytes_opt_ (* pFilterByteLength)D3D11_INFO_QUEUE_FILTER * pFilter,_Inout_ SIZE_T * pFilterByteLength)
```

Явное объявление · строки 2185–2185

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060016"></a>

## ClearStorageFilter

Source/ThirdParty/Windows/DirectX/include/D3D11SDKLayers.h, строка 2191 · prototype

```
void STDMETHODCALLTYPE ClearStorageFilter(void)
```

Явное объявление · строки 2191–2191

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060017"></a>

## PushEmptyStorageFilter

Source/ThirdParty/Windows/DirectX/include/D3D11SDKLayers.h, строка 2193 · prototype

```
HRESULT STDMETHODCALLTYPE PushEmptyStorageFilter(void)
```

Явное объявление · строки 2193–2193

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060018"></a>

## PushCopyOfStorageFilter

Source/ThirdParty/Windows/DirectX/include/D3D11SDKLayers.h, строка 2195 · prototype

```
HRESULT STDMETHODCALLTYPE PushCopyOfStorageFilter(void)
```

Явное объявление · строки 2195–2195

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060019"></a>

## PushStorageFilter

Source/ThirdParty/Windows/DirectX/include/D3D11SDKLayers.h, строка 2197 · prototype

```
HRESULT STDMETHODCALLTYPE PushStorageFilter(_In_ D3D11_INFO_QUEUE_FILTER * pFilter)
```

Явное объявление · строки 2197–2197

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060020"></a>

## PopStorageFilter

Source/ThirdParty/Windows/DirectX/include/D3D11SDKLayers.h, строка 2201 · prototype

```
void STDMETHODCALLTYPE PopStorageFilter(void)
```

Явное объявление · строки 2201–2201

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060021"></a>

## GetStorageFilterStackSize

Source/ThirdParty/Windows/DirectX/include/D3D11SDKLayers.h, строка 2203 · prototype

```
UINT STDMETHODCALLTYPE GetStorageFilterStackSize(void)
```

Явное объявление · строки 2203–2203

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060022"></a>

## AddRetrievalFilterEntries

Source/ThirdParty/Windows/DirectX/include/D3D11SDKLayers.h, строка 2205 · prototype

```
HRESULT STDMETHODCALLTYPE AddRetrievalFilterEntries(_In_ D3D11_INFO_QUEUE_FILTER * pFilter)
```

Явное объявление · строки 2205–2205

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060023"></a>

## GetRetrievalFilter

Source/ThirdParty/Windows/DirectX/include/D3D11SDKLayers.h, строка 2209 · prototype

```
HRESULT STDMETHODCALLTYPE GetRetrievalFilter(_Out_writes_bytes_opt_ (* pFilterByteLength)D3D11_INFO_QUEUE_FILTER * pFilter,_Inout_ SIZE_T * pFilterByteLength)
```

Явное объявление · строки 2209–2209

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060024"></a>

## ClearRetrievalFilter

Source/ThirdParty/Windows/DirectX/include/D3D11SDKLayers.h, строка 2215 · prototype

```
void STDMETHODCALLTYPE ClearRetrievalFilter(void)
```

Явное объявление · строки 2215–2215

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060025"></a>

## PushEmptyRetrievalFilter

Source/ThirdParty/Windows/DirectX/include/D3D11SDKLayers.h, строка 2217 · prototype

```
HRESULT STDMETHODCALLTYPE PushEmptyRetrievalFilter(void)
```

Явное объявление · строки 2217–2217

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060026"></a>

## PushCopyOfRetrievalFilter

Source/ThirdParty/Windows/DirectX/include/D3D11SDKLayers.h, строка 2219 · prototype

```
HRESULT STDMETHODCALLTYPE PushCopyOfRetrievalFilter(void)
```

Явное объявление · строки 2219–2219

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060027"></a>

## PushRetrievalFilter

Source/ThirdParty/Windows/DirectX/include/D3D11SDKLayers.h, строка 2221 · prototype

```
HRESULT STDMETHODCALLTYPE PushRetrievalFilter(_In_ D3D11_INFO_QUEUE_FILTER * pFilter)
```

Явное объявление · строки 2221–2221

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060028"></a>

## PopRetrievalFilter

Source/ThirdParty/Windows/DirectX/include/D3D11SDKLayers.h, строка 2225 · prototype

```
void STDMETHODCALLTYPE PopRetrievalFilter(void)
```

Явное объявление · строки 2225–2225

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060029"></a>

## GetRetrievalFilterStackSize

Source/ThirdParty/Windows/DirectX/include/D3D11SDKLayers.h, строка 2227 · prototype

```
UINT STDMETHODCALLTYPE GetRetrievalFilterStackSize(void)
```

Явное объявление · строки 2227–2227

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060030"></a>

## AddMessage

Source/ThirdParty/Windows/DirectX/include/D3D11SDKLayers.h, строка 2229 · prototype

```
HRESULT STDMETHODCALLTYPE AddMessage(_In_ D3D11_MESSAGE_CATEGORY Category,_In_ D3D11_MESSAGE_SEVERITY Severity,_In_ D3D11_MESSAGE_ID ID,_In_ LPCSTR pDescription)
```

Явное объявление · строки 2229–2229

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060031"></a>

## AddApplicationMessage

Source/ThirdParty/Windows/DirectX/include/D3D11SDKLayers.h, строка 2239 · prototype

```
HRESULT STDMETHODCALLTYPE AddApplicationMessage(_In_ D3D11_MESSAGE_SEVERITY Severity,_In_ LPCSTR pDescription)
```

Явное объявление · строки 2239–2239

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060032"></a>

## SetBreakOnCategory

Source/ThirdParty/Windows/DirectX/include/D3D11SDKLayers.h, строка 2245 · prototype

```
HRESULT STDMETHODCALLTYPE SetBreakOnCategory(_In_ D3D11_MESSAGE_CATEGORY Category,_In_ BOOL bEnable)
```

Явное объявление · строки 2245–2245

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060033"></a>

## SetBreakOnSeverity

Source/ThirdParty/Windows/DirectX/include/D3D11SDKLayers.h, строка 2251 · prototype

```
HRESULT STDMETHODCALLTYPE SetBreakOnSeverity(_In_ D3D11_MESSAGE_SEVERITY Severity,_In_ BOOL bEnable)
```

Явное объявление · строки 2251–2251

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060034"></a>

## SetBreakOnID

Source/ThirdParty/Windows/DirectX/include/D3D11SDKLayers.h, строка 2257 · prototype

```
HRESULT STDMETHODCALLTYPE SetBreakOnID(_In_ D3D11_MESSAGE_ID ID,_In_ BOOL bEnable)
```

Явное объявление · строки 2257–2257

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060035"></a>

## GetBreakOnCategory

Source/ThirdParty/Windows/DirectX/include/D3D11SDKLayers.h, строка 2263 · prototype

```
BOOL STDMETHODCALLTYPE GetBreakOnCategory(_In_ D3D11_MESSAGE_CATEGORY Category)
```

Явное объявление · строки 2263–2263

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060036"></a>

## GetBreakOnSeverity

Source/ThirdParty/Windows/DirectX/include/D3D11SDKLayers.h, строка 2267 · prototype

```
BOOL STDMETHODCALLTYPE GetBreakOnSeverity(_In_ D3D11_MESSAGE_SEVERITY Severity)
```

Явное объявление · строки 2267–2267

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060037"></a>

## GetBreakOnID

Source/ThirdParty/Windows/DirectX/include/D3D11SDKLayers.h, строка 2271 · prototype

```
BOOL STDMETHODCALLTYPE GetBreakOnID(_In_ D3D11_MESSAGE_ID ID)
```

Явное объявление · строки 2271–2271

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060038"></a>

## SetMuteDebugOutput

Source/ThirdParty/Windows/DirectX/include/D3D11SDKLayers.h, строка 2275 · prototype

```
void STDMETHODCALLTYPE SetMuteDebugOutput(_In_ BOOL bMute)
```

Явное объявление · строки 2275–2275

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060039"></a>

## GetMuteDebugOutput

Source/ThirdParty/Windows/DirectX/include/D3D11SDKLayers.h, строка 2279 · prototype

```
BOOL STDMETHODCALLTYPE GetMuteDebugOutput(void)
```

Явное объявление · строки 2279–2279

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060040"></a>

## ID3D11InfoQueueVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11SDKLayers.h, строка 2290 · prototype

```
BEGIN_INTERFACE ID3D11InfoQueueVtbl::HRESULT(STDMETHODCALLTYPE * QueryInterface)
```

Явное объявление · строки 2290–2290

```
2290 Объявляет указатель на функцию в поле QueryInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060041"></a>

## ID3D11InfoQueueVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D11SDKLayers.h, строка 2296 · prototype

```
ID3D11InfoQueueVtbl::ULONG(STDMETHODCALLTYPE * AddRef)
```

Явное объявление · строки 2296–2296

```
2296 Объявляет указатель на функцию в поле AddRef. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060042"></a>

## ID3D11InfoQueueVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D11SDKLayers.h, строка 2299 · prototype

```
ID3D11InfoQueueVtbl::ULONG(STDMETHODCALLTYPE * Release)
```

Явное объявление · строки 2299–2299

```
2299 Объявляет указатель на функцию в поле Release. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060043"></a>

## ID3D11InfoQueueVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11SDKLayers.h, строка 2302 · prototype

```
ID3D11InfoQueueVtbl::HRESULT(STDMETHODCALLTYPE * SetMessageCountLimit)
```

Явное объявление · строки 2302–2302

```
2302 Объявляет указатель на функцию в поле SetMessageCountLimit. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060044"></a>

## ID3D11InfoQueueVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11SDKLayers.h, строка 2310 · prototype

```
ID3D11InfoQueueVtbl::HRESULT(STDMETHODCALLTYPE * GetMessage)
```

Явное объявление · строки 2310–2310

```
2310 Объявляет указатель на функцию в поле GetMessage. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060045"></a>

## ID3D11InfoQueueVtbl::UINT64

Source/ThirdParty/Windows/DirectX/include/D3D11SDKLayers.h, строка 2319 · prototype

```
ID3D11InfoQueueVtbl::UINT64(STDMETHODCALLTYPE * GetNumMessagesAllowedByStorageFilter)
```

Явное объявление · строки 2319–2319

```
2319 Объявляет указатель на функцию в поле GetNumMessagesAllowedByStorageFilter. Тип результата — UINT64. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060046"></a>

## ID3D11InfoQueueVtbl::UINT64

Source/ThirdParty/Windows/DirectX/include/D3D11SDKLayers.h, строка 2322 · prototype

```
ID3D11InfoQueueVtbl::UINT64(STDMETHODCALLTYPE * GetNumMessagesDeniedByStorageFilter)
```

Явное объявление · строки 2322–2322

```
2322 Объявляет указатель на функцию в поле GetNumMessagesDeniedByStorageFilter. Тип результата — UINT64. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060047"></a>

## ID3D11InfoQueueVtbl::UINT64

Source/ThirdParty/Windows/DirectX/include/D3D11SDKLayers.h, строка 2325 · prototype

```
ID3D11InfoQueueVtbl::UINT64(STDMETHODCALLTYPE * GetNumStoredMessages)
```

Явное объявление · строки 2325–2325

```
2325 Объявляет указатель на функцию в поле GetNumStoredMessages. Тип результата — UINT64. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060048"></a>

## ID3D11InfoQueueVtbl::UINT64

Source/ThirdParty/Windows/DirectX/include/D3D11SDKLayers.h, строка 2328 · prototype

```
ID3D11InfoQueueVtbl::UINT64(STDMETHODCALLTYPE * GetNumStoredMessagesAllowedByRetrievalFilter)
```

Явное объявление · строки 2328–2328

```
2328 Объявляет указатель на функцию в поле GetNumStoredMessagesAllowedByRetrievalFilter. Тип результата — UINT64. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060049"></a>

## ID3D11InfoQueueVtbl::UINT64

Source/ThirdParty/Windows/DirectX/include/D3D11SDKLayers.h, строка 2331 · prototype

```
ID3D11InfoQueueVtbl::UINT64(STDMETHODCALLTYPE * GetNumMessagesDiscardedByMessageCountLimit)
```

Явное объявление · строки 2331–2331

```
2331 Объявляет указатель на функцию в поле GetNumMessagesDiscardedByMessageCountLimit. Тип результата — UINT64. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060050"></a>

## ID3D11InfoQueueVtbl::UINT64

Source/ThirdParty/Windows/DirectX/include/D3D11SDKLayers.h, строка 2334 · prototype

```
ID3D11InfoQueueVtbl::UINT64(STDMETHODCALLTYPE * GetMessageCountLimit)
```

Явное объявление · строки 2334–2334

```
2334 Объявляет указатель на функцию в поле GetMessageCountLimit. Тип результата — UINT64. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060051"></a>

## ID3D11InfoQueueVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11SDKLayers.h, строка 2337 · prototype

```
ID3D11InfoQueueVtbl::HRESULT(STDMETHODCALLTYPE * AddStorageFilterEntries)
```

Явное объявление · строки 2337–2337

```
2337 Объявляет указатель на функцию в поле AddStorageFilterEntries. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060052"></a>

## ID3D11InfoQueueVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11SDKLayers.h, строка 2342 · prototype

```
ID3D11InfoQueueVtbl::HRESULT(STDMETHODCALLTYPE * GetStorageFilter)
```

Явное объявление · строки 2342–2342

```
2342 Объявляет указатель на функцию в поле GetStorageFilter. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060053"></a>

## ID3D11InfoQueueVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11SDKLayers.h, строка 2352 · prototype

```
ID3D11InfoQueueVtbl::HRESULT(STDMETHODCALLTYPE * PushEmptyStorageFilter)
```

Явное объявление · строки 2352–2352

```
2352 Объявляет указатель на функцию в поле PushEmptyStorageFilter. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060054"></a>

## ID3D11InfoQueueVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11SDKLayers.h, строка 2355 · prototype

```
ID3D11InfoQueueVtbl::HRESULT(STDMETHODCALLTYPE * PushCopyOfStorageFilter)
```

Явное объявление · строки 2355–2355

```
2355 Объявляет указатель на функцию в поле PushCopyOfStorageFilter. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060055"></a>

## ID3D11InfoQueueVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11SDKLayers.h, строка 2358 · prototype

```
ID3D11InfoQueueVtbl::HRESULT(STDMETHODCALLTYPE * PushStorageFilter)
```

Явное объявление · строки 2358–2358

```
2358 Объявляет указатель на функцию в поле PushStorageFilter. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060056"></a>

## ID3D11InfoQueueVtbl::UINT

Source/ThirdParty/Windows/DirectX/include/D3D11SDKLayers.h, строка 2366 · prototype

```
ID3D11InfoQueueVtbl::UINT(STDMETHODCALLTYPE * GetStorageFilterStackSize)
```

Явное объявление · строки 2366–2366

```
2366 Объявляет указатель на функцию в поле GetStorageFilterStackSize. Тип результата — UINT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060057"></a>

## ID3D11InfoQueueVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11SDKLayers.h, строка 2369 · prototype

```
ID3D11InfoQueueVtbl::HRESULT(STDMETHODCALLTYPE * AddRetrievalFilterEntries)
```

Явное объявление · строки 2369–2369

```
2369 Объявляет указатель на функцию в поле AddRetrievalFilterEntries. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060058"></a>

## ID3D11InfoQueueVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11SDKLayers.h, строка 2374 · prototype

```
ID3D11InfoQueueVtbl::HRESULT(STDMETHODCALLTYPE * GetRetrievalFilter)
```

Явное объявление · строки 2374–2374

```
2374 Объявляет указатель на функцию в поле GetRetrievalFilter. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060059"></a>

## ID3D11InfoQueueVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11SDKLayers.h, строка 2384 · prototype

```
ID3D11InfoQueueVtbl::HRESULT(STDMETHODCALLTYPE * PushEmptyRetrievalFilter)
```

Явное объявление · строки 2384–2384

```
2384 Объявляет указатель на функцию в поле PushEmptyRetrievalFilter. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060060"></a>

## ID3D11InfoQueueVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11SDKLayers.h, строка 2387 · prototype

```
ID3D11InfoQueueVtbl::HRESULT(STDMETHODCALLTYPE * PushCopyOfRetrievalFilter)
```

Явное объявление · строки 2387–2387

```
2387 Объявляет указатель на функцию в поле PushCopyOfRetrievalFilter. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060061"></a>

## ID3D11InfoQueueVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11SDKLayers.h, строка 2390 · prototype

```
ID3D11InfoQueueVtbl::HRESULT(STDMETHODCALLTYPE * PushRetrievalFilter)
```

Явное объявление · строки 2390–2390

```
2390 Объявляет указатель на функцию в поле PushRetrievalFilter. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060062"></a>

## ID3D11InfoQueueVtbl::UINT

Source/ThirdParty/Windows/DirectX/include/D3D11SDKLayers.h, строка 2398 · prototype

```
ID3D11InfoQueueVtbl::UINT(STDMETHODCALLTYPE * GetRetrievalFilterStackSize)
```

Явное объявление · строки 2398–2398

```
2398 Объявляет указатель на функцию в поле GetRetrievalFilterStackSize. Тип результата — UINT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060063"></a>

## ID3D11InfoQueueVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11SDKLayers.h, строка 2401 · prototype

```
ID3D11InfoQueueVtbl::HRESULT(STDMETHODCALLTYPE * AddMessage)
```

Явное объявление · строки 2401–2401

```
2401 Объявляет указатель на функцию в поле AddMessage. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060064"></a>

## ID3D11InfoQueueVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11SDKLayers.h, строка 2412 · prototype

```
ID3D11InfoQueueVtbl::HRESULT(STDMETHODCALLTYPE * AddApplicationMessage)
```

Явное объявление · строки 2412–2412

```
2412 Объявляет указатель на функцию в поле AddApplicationMessage. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060065"></a>

## ID3D11InfoQueueVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11SDKLayers.h, строка 2419 · prototype

```
ID3D11InfoQueueVtbl::HRESULT(STDMETHODCALLTYPE * SetBreakOnCategory)
```

Явное объявление · строки 2419–2419

```
2419 Объявляет указатель на функцию в поле SetBreakOnCategory. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060066"></a>

## ID3D11InfoQueueVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11SDKLayers.h, строка 2426 · prototype

```
ID3D11InfoQueueVtbl::HRESULT(STDMETHODCALLTYPE * SetBreakOnSeverity)
```

Явное объявление · строки 2426–2426

```
2426 Объявляет указатель на функцию в поле SetBreakOnSeverity. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060067"></a>

## ID3D11InfoQueueVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11SDKLayers.h, строка 2433 · prototype

```
ID3D11InfoQueueVtbl::HRESULT(STDMETHODCALLTYPE * SetBreakOnID)
```

Явное объявление · строки 2433–2433

```
2433 Объявляет указатель на функцию в поле SetBreakOnID. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060068"></a>

## ID3D11InfoQueueVtbl::BOOL

Source/ThirdParty/Windows/DirectX/include/D3D11SDKLayers.h, строка 2440 · prototype

```
ID3D11InfoQueueVtbl::BOOL(STDMETHODCALLTYPE * GetBreakOnCategory)
```

Явное объявление · строки 2440–2440

```
2440 Объявляет указатель на функцию в поле GetBreakOnCategory. Тип результата — BOOL. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060069"></a>

## ID3D11InfoQueueVtbl::BOOL

Source/ThirdParty/Windows/DirectX/include/D3D11SDKLayers.h, строка 2445 · prototype

```
ID3D11InfoQueueVtbl::BOOL(STDMETHODCALLTYPE * GetBreakOnSeverity)
```

Явное объявление · строки 2445–2445

```
2445 Объявляет указатель на функцию в поле GetBreakOnSeverity. Тип результата — BOOL. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060070"></a>

## ID3D11InfoQueueVtbl::BOOL

Source/ThirdParty/Windows/DirectX/include/D3D11SDKLayers.h, строка 2450 · prototype

```
ID3D11InfoQueueVtbl::BOOL(STDMETHODCALLTYPE * GetBreakOnID)
```

Явное объявление · строки 2450–2450

```
2450 Объявляет указатель на функцию в поле GetBreakOnID. Тип результата — BOOL. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060071"></a>

## ID3D11InfoQueueVtbl::BOOL

Source/ThirdParty/Windows/DirectX/include/D3D11SDKLayers.h, строка 2460 · prototype

```
ID3D11InfoQueueVtbl::BOOL(STDMETHODCALLTYPE * GetMuteDebugOutput)
```

Явное объявление · строки 2460–2460

```
2460 Объявляет указатель на функцию в поле GetMuteDebugOutput. Тип результата — BOOL. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060072"></a>

## DECLARE_INTERFACE

Source/ThirdParty/Windows/DirectX/include/D3D11Shader.h, строка 269 · function

```
DECLARE_INTERFACE(ID3D11ShaderReflectionType)
```

AST с фрагментами · строки 269–284

```
271 Фрагмент с неоднозначным синтаксисом — STDMETHOD(GetDesc)(THIS_ _Out_ D3D11_SHADER_TYPE_DESC *pDesc)
271 Операция — PURE
273 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D11ShaderReflectionType*, GetMemberTypeByIndex)(THIS_ _In_ UINT Index)
273 Операция — PURE
274 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D11ShaderReflectionType*, GetMemberTypeByName)(THIS_ _In_ LPCSTR Name)
274 Операция — PURE
275 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(LPCSTR, GetMemberTypeName)(THIS_ _In_ UINT Index)
275 Операция — PURE
277 Фрагмент с неоднозначным синтаксисом — STDMETHOD(IsEqual)(THIS_ _In_ ID3D11ShaderReflectionType* pType)
277 Операция — PURE
278 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D11ShaderReflectionType*, GetSubType)(THIS)
278 Операция — PURE
279 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D11ShaderReflectionType*, GetBaseClass)(THIS)
279 Операция — PURE
280 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(UINT, GetNumInterfaces)(THIS)
280 Операция — PURE
281 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D11ShaderReflectionType*, GetInterfaceByIndex)(THIS_ _In_ UINT uIndex)
281 Операция — PURE
282 Фрагмент с неоднозначным синтаксисом — STDMETHOD(IsOfType)(THIS_ _In_ ID3D11ShaderReflectionType* pType)
282 Операция — PURE
283 Фрагмент с неоднозначным синтаксисом — STDMETHOD(ImplementsInterface)(THIS_ _In_ ID3D11ShaderReflectionType* pBase)
283 Операция — PURE
```

<a id="sym-2060073"></a>

## DECLARE_INTERFACE

Source/ThirdParty/Windows/DirectX/include/D3D11Shader.h, строка 294 · function

```
DECLARE_INTERFACE(ID3D11ShaderReflectionVariable)
```

AST с фрагментами · строки 294–302

```
296 Фрагмент с неоднозначным синтаксисом — STDMETHOD(GetDesc)(THIS_ _Out_ D3D11_SHADER_VARIABLE_DESC *pDesc)
296 Операция — PURE
298 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D11ShaderReflectionType*, GetType)(THIS)
298 Операция — PURE
299 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D11ShaderReflectionConstantBuffer*, GetBuffer)(THIS)
299 Операция — PURE
301 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(UINT, GetInterfaceSlot)(THIS_ _In_ UINT uArrayIndex)
301 Операция — PURE
```

<a id="sym-2060074"></a>

## DECLARE_INTERFACE

Source/ThirdParty/Windows/DirectX/include/D3D11Shader.h, строка 312 · function

```
DECLARE_INTERFACE(ID3D11ShaderReflectionConstantBuffer)
```

AST с фрагментами · строки 312–318

```
314 Фрагмент с неоднозначным синтаксисом — STDMETHOD(GetDesc)(THIS_ D3D11_SHADER_BUFFER_DESC *pDesc)
314 Операция — PURE
316 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D11ShaderReflectionVariable*, GetVariableByIndex)(THIS_ _In_ UINT Index)
316 Операция — PURE
317 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D11ShaderReflectionVariable*, GetVariableByName)(THIS_ _In_ LPCSTR Name)
317 Операция — PURE
```

<a id="sym-2060075"></a>

## DECLARE_INTERFACE_

Source/ThirdParty/Windows/DirectX/include/D3D11Shader.h, строка 333 · function

```
DECLARE_INTERFACE_(ID3D11ShaderReflection,IUnknown)
```

AST с фрагментами · строки 333–377

```
335 Фрагмент с неоднозначным синтаксисом — STDMETHOD(QueryInterface)(THIS_ _In_ REFIID iid, _Out_ LPVOID *ppv)
336 Операция — PURE
337 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ULONG, AddRef)(THIS)
337 Операция — PURE
338 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ULONG, Release)(THIS)
338 Операция — PURE
340 Фрагмент с неоднозначным синтаксисом — STDMETHOD(GetDesc)(THIS_ _Out_ D3D11_SHADER_DESC *pDesc)
340 Операция — PURE
342 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D11ShaderReflectionConstantBuffer*, GetConstantBufferByIndex)(THIS_ _In_ UINT Index)
342 Операция — PURE
343 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D11ShaderReflectionConstantBuffer*, GetConstantBufferByName)(THIS_ _In_ LPCSTR Name)
343 Операция — PURE
345 Фрагмент с неоднозначным синтаксисом — STDMETHOD(GetResourceBindingDesc)(THIS_ _In_ UINT ResourceIndex, _Out_ D3D11_SHADER_INPUT_BIND_DESC *pDesc)
346 Операция — PURE
348 Фрагмент с неоднозначным синтаксисом — STDMETHOD(GetInputParameterDesc)(THIS_ _In_ UINT ParameterIndex, _Out_ D3D11_SIGNATURE_PARAMETER_DESC *pDesc)
349 Операция — PURE
350 Фрагмент с неоднозначным синтаксисом — STDMETHOD(GetOutputParameterDesc)(THIS_ _In_ UINT ParameterIndex, _Out_ D3D11_SIGNATURE_PARAMETER_DESC *pDesc)
351 Операция — PURE
352 Фрагмент с неоднозначным синтаксисом — STDMETHOD(GetPatchConstantParameterDesc)(THIS_ _In_ UINT ParameterIndex, _Out_ D3D11_SIGNATURE_PARAMETER_DESC *pDesc)
353 Операция — PURE
355 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D11ShaderReflectionVariable*, GetVariableByName)(THIS_ _In_ LPCSTR Name)
355 Операция — PURE
357 Фрагмент с неоднозначным синтаксисом — STDMETHOD(GetResourceBindingDescByName)(THIS_ _In_ LPCSTR Name, _Out_ D3D11_SHADER_INPUT_BIND_DESC *pDesc)
358 Операция — PURE
360 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(UINT, GetMovInstructionCount)(THIS)
360 Операция — PURE
361 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(UINT, GetMovcInstructionCount)(THIS)
361 Операция — PURE
362 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(UINT, GetConversionInstructionCount)(THIS)
362 Операция — PURE
363 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(UINT, GetBitwiseInstructionCount)(THIS)
363 Операция — PURE
365 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(D3D_PRIMITIVE, GetGSInputPrimitive)(THIS)
365 Операция — PURE
366 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(BOOL, IsSampleFrequencyShader)(THIS)
366 Операция — PURE
368 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(UINT, GetNumInterfaceSlots)(THIS)
368 Операция — PURE
369 Фрагмент с неоднозначным синтаксисом — STDMETHOD(GetMinFeatureLevel)(THIS_ _Out_ enum D3D_FEATURE_LEVEL* pLevel)
369 Операция — PURE
371 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(UINT, GetThreadGroupSize)(THIS_ _Out_opt_ UINT* pSizeX, _Out_opt_ UINT* pSizeY, _Out_opt_ UINT* pSizeZ)
374 Операция — PURE
376 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(UINT64, GetRequiresFlags)(THIS)
376 Операция — PURE
```

<a id="sym-2060076"></a>

## DECLARE_INTERFACE_

Source/ThirdParty/Windows/DirectX/include/D3D11Shader.h, строка 387 · function

```
DECLARE_INTERFACE_(ID3D11LibraryReflection,IUnknown)
```

AST с фрагментами · строки 387–396

```
389 Фрагмент с неоднозначным синтаксисом — STDMETHOD(QueryInterface)(THIS_ _In_ REFIID iid, _Out_ LPVOID * ppv)
389 Операция — PURE
390 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ULONG, AddRef)(THIS)
390 Операция — PURE
391 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ULONG, Release)(THIS)
391 Операция — PURE
393 Фрагмент с неоднозначным синтаксисом — STDMETHOD(GetDesc)(THIS_ _Out_ D3D11_LIBRARY_DESC * pDesc)
393 Операция — PURE
395 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D11FunctionReflection *, GetFunctionByIndex)(THIS_ _In_ INT FunctionIndex)
395 Операция — PURE
```

<a id="sym-2060077"></a>

## DECLARE_INTERFACE

Source/ThirdParty/Windows/DirectX/include/D3D11Shader.h, строка 406 · function

```
DECLARE_INTERFACE(ID3D11FunctionReflection)
```

AST с фрагментами · строки 406–423

```
408 Фрагмент с неоднозначным синтаксисом — STDMETHOD(GetDesc)(THIS_ _Out_ D3D11_FUNCTION_DESC * pDesc)
408 Операция — PURE
410 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D11ShaderReflectionConstantBuffer *, GetConstantBufferByIndex)(THIS_ _In_ UINT BufferIndex)
410 Операция — PURE
411 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D11ShaderReflectionConstantBuffer *, GetConstantBufferByName)(THIS_ _In_ LPCSTR Name)
411 Операция — PURE
413 Фрагмент с неоднозначным синтаксисом — STDMETHOD(GetResourceBindingDesc)(THIS_ _In_ UINT ResourceIndex, _Out_ D3D11_SHADER_INPUT_BIND_DESC * pDesc)
414 Операция — PURE
416 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D11ShaderReflectionVariable *, GetVariableByName)(THIS_ _In_ LPCSTR Name)
416 Операция — PURE
418 Фрагмент с неоднозначным синтаксисом — STDMETHOD(GetResourceBindingDescByName)(THIS_ _In_ LPCSTR Name, _Out_ D3D11_SHADER_INPUT_BIND_DESC * pDesc)
419 Операция — PURE
422 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ID3D11FunctionParameterReflection *, GetFunctionParameter)(THIS_ _In_ INT ParameterIndex)
422 Операция — PURE
```

<a id="sym-2060078"></a>

## DECLARE_INTERFACE

Source/ThirdParty/Windows/DirectX/include/D3D11Shader.h, строка 433 · function

```
DECLARE_INTERFACE(ID3D11FunctionParameterReflection)
```

AST с фрагментами · строки 433–436

```
435 Фрагмент с неоднозначным синтаксисом — STDMETHOD(GetDesc)(THIS_ _Out_ D3D11_PARAMETER_DESC * pDesc)
435 Операция — PURE
```

<a id="sym-2060079"></a>

## DECLARE_INTERFACE_

Source/ThirdParty/Windows/DirectX/include/D3D11Shader.h, строка 446 · function

```
DECLARE_INTERFACE_(ID3D11Module,IUnknown)
```

AST с фрагментами · строки 446–455

```
448 Фрагмент с неоднозначным синтаксисом — STDMETHOD(QueryInterface)(THIS_ _In_ REFIID iid, _Out_ LPVOID * ppv)
448 Операция — PURE
449 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ULONG, AddRef)(THIS)
449 Операция — PURE
450 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ULONG, Release)(THIS)
450 Операция — PURE
453 Фрагмент с неоднозначным синтаксисом — STDMETHOD(CreateInstance)(THIS_ _In_opt_ LPCSTR pNamespace, _COM_Outptr_ interface ID3D11ModuleInstance ** ppModuleInstance)
454 Операция — PURE
```

<a id="sym-2060080"></a>

## DECLARE_INTERFACE_

Source/ThirdParty/Windows/DirectX/include/D3D11Shader.h, строка 466 · function

```
DECLARE_INTERFACE_(ID3D11ModuleInstance,IUnknown)
```

AST с фрагментами · строки 466–489

```
468 Фрагмент с неоднозначным синтаксисом — STDMETHOD(QueryInterface)(THIS_ _In_ REFIID iid, _Out_ LPVOID * ppv)
468 Операция — PURE
469 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ULONG, AddRef)(THIS)
469 Операция — PURE
470 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ULONG, Release)(THIS)
470 Операция — PURE
475 Фрагмент с неоднозначным синтаксисом — STDMETHOD(BindConstantBuffer)(THIS_ _In_ UINT uSrcSlot, _In_ UINT uDstSlot, _In_ UINT cbDstOffset)
475 Операция — PURE
476 Фрагмент с неоднозначным синтаксисом — STDMETHOD(BindConstantBufferByName)(THIS_ _In_ LPCSTR pName, _In_ UINT uDstSlot, _In_ UINT cbDstOffset)
476 Операция — PURE
478 Фрагмент с неоднозначным синтаксисом — STDMETHOD(BindResource)(THIS_ _In_ UINT uSrcSlot, _In_ UINT uDstSlot, _In_ UINT uCount)
478 Операция — PURE
479 Фрагмент с неоднозначным синтаксисом — STDMETHOD(BindResourceByName)(THIS_ _In_ LPCSTR pName, _In_ UINT uDstSlot, _In_ UINT uCount)
479 Операция — PURE
481 Фрагмент с неоднозначным синтаксисом — STDMETHOD(BindSampler)(THIS_ _In_ UINT uSrcSlot, _In_ UINT uDstSlot, _In_ UINT uCount)
481 Операция — PURE
482 Фрагмент с неоднозначным синтаксисом — STDMETHOD(BindSamplerByName)(THIS_ _In_ LPCSTR pName, _In_ UINT uDstSlot, _In_ UINT uCount)
482 Операция — PURE
484 Фрагмент с неоднозначным синтаксисом — STDMETHOD(BindUnorderedAccessView)(THIS_ _In_ UINT uSrcSlot, _In_ UINT uDstSlot, _In_ UINT uCount)
484 Операция — PURE
485 Фрагмент с неоднозначным синтаксисом — STDMETHOD(BindUnorderedAccessViewByName)(THIS_ _In_ LPCSTR pName, _In_ UINT uDstSlot, _In_ UINT uCount)
485 Операция — PURE
487 Фрагмент с неоднозначным синтаксисом — STDMETHOD(BindResourceAsUnorderedAccessView)(THIS_ _In_ UINT uSrcSrvSlot, _In_ UINT uDstUavSlot, _In_ UINT uCount)
487 Операция — PURE
488 Фрагмент с неоднозначным синтаксисом — STDMETHOD(BindResourceAsUnorderedAccessViewByName)(THIS_ _In_ LPCSTR pSrvName, _In_ UINT uDstUavSlot, _In_ UINT uCount)
488 Операция — PURE
```

<a id="sym-2060081"></a>

## DECLARE_INTERFACE_

Source/ThirdParty/Windows/DirectX/include/D3D11Shader.h, строка 500 · function

```
DECLARE_INTERFACE_(ID3D11Linker,IUnknown)
```

AST с фрагментами · строки 500–519

```
502 Фрагмент с неоднозначным синтаксисом — STDMETHOD(QueryInterface)(THIS_ _In_ REFIID iid, _Out_ LPVOID * ppv)
502 Операция — PURE
503 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ULONG, AddRef)(THIS)
503 Операция — PURE
504 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ULONG, Release)(THIS)
504 Операция — PURE
507 Фрагмент с неоднозначным синтаксисом — STDMETHOD(Link)(THIS_ _In_ interface ID3D11ModuleInstance * pEntry, _In_ LPCSTR pEntryName, _In_ LPCSTR pTargetName, _In_ UINT uFlags, _COM_Outptr_ ID3DBlob ** ppShaderBlob, _Always_(_Outptr_opt_result_maybenull_) ID3DBlob ** ppErrorBuffer)
512 Операция — PURE
515 Фрагмент с неоднозначным синтаксисом — STDMETHOD(UseLibrary)(THIS_ _In_ interface ID3D11ModuleInstance * pLibraryMI)
515 Операция — PURE
518 Фрагмент с неоднозначным синтаксисом — STDMETHOD(AddClipPlaneFromCBuffer)(THIS_ _In_ UINT uCBufferSlot, _In_ UINT uCBufferEntry)
518 Операция — PURE
```

<a id="sym-2060082"></a>

## DECLARE_INTERFACE_

Source/ThirdParty/Windows/DirectX/include/D3D11Shader.h, строка 530 · function

```
DECLARE_INTERFACE_(ID3D11LinkingNode,IUnknown)
```

AST с фрагментами · строки 530–535

```
532 Фрагмент с неоднозначным синтаксисом — STDMETHOD(QueryInterface)(THIS_ _In_ REFIID iid, _Out_ LPVOID * ppv)
532 Операция — PURE
533 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ULONG, AddRef)(THIS)
533 Операция — PURE
534 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ULONG, Release)(THIS)
534 Операция — PURE
```

<a id="sym-2060083"></a>

## DECLARE_INTERFACE_

Source/ThirdParty/Windows/DirectX/include/D3D11Shader.h, строка 546 · function

```
DECLARE_INTERFACE_(ID3D11FunctionLinkingGraph,IUnknown)
```

AST с фрагментами · строки 546–585

```
548 Фрагмент с неоднозначным синтаксисом — STDMETHOD(QueryInterface)(THIS_ _In_ REFIID iid, _Out_ LPVOID * ppv)
548 Операция — PURE
549 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ULONG, AddRef)(THIS)
549 Операция — PURE
550 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ULONG, Release)(THIS)
550 Операция — PURE
553 Фрагмент с неоднозначным синтаксисом — STDMETHOD(CreateModuleInstance)(THIS_ _COM_Outptr_ interface ID3D11ModuleInstance ** ppModuleInstance, _Always_(_Outptr_opt_result_maybenull_) ID3DBlob ** ppErrorBuffer)
554 Операция — PURE
556 Фрагмент с неоднозначным синтаксисом — STDMETHOD(SetInputSignature)(THIS_ __in_ecount(cInputParameters) const D3D11_PARAMETER_DESC * pInputParameters, _In_ UINT cInputParameters, _COM_Outptr_ interface ID3D11LinkingNode ** ppInputNode)
558 Операция — PURE
560 Фрагмент с неоднозначным синтаксисом — STDMETHOD(SetOutputSignature)(THIS_ __in_ecount(cOutputParameters) const D3D11_PARAMETER_DESC * pOutputParameters, _In_ UINT cOutputParameters, _COM_Outptr_ interface ID3D11LinkingNode ** ppOutputNode)
562 Операция — PURE
564 Фрагмент с неоднозначным синтаксисом — STDMETHOD(CallFunction)(THIS_ _In_opt_ LPCSTR pModuleInstanceNamespace, _In_ interface ID3D11Module * pModuleWithFunctionPrototype, _In_ LPCSTR pFunctionName, _COM_Outptr_ interface ID3D11LinkingNode ** ppCallNode)
567 Операция — PURE
569 Фрагмент с неоднозначным синтаксисом — STDMETHOD(PassValue)(THIS_ _In_ interface ID3D11LinkingNode * pSrcNode, _In_ INT SrcParameterIndex, _In_ interface ID3D11LinkingNode * pDstNode, _In_ INT DstParameterIndex)
572 Операция — PURE
574 Фрагмент с неоднозначным синтаксисом — STDMETHOD(PassValueWithSwizzle)(THIS_ _In_ interface ID3D11LinkingNode * pSrcNode, _In_ INT SrcParameterIndex, _In_ LPCSTR pSrcSwizzle, _In_ interface ID3D11LinkingNode * pDstNode, _In_ INT DstParameterIndex, _In_ LPCSTR pDstSwizzle)
579 Операция — PURE
581 Фрагмент с неоднозначным синтаксисом — STDMETHOD(GetLastError)(THIS_ _Always_(_Outptr_opt_result_maybenull_) ID3DBlob ** ppErrorBuffer)
581 Операция — PURE
583 Фрагмент с неоднозначным синтаксисом — STDMETHOD(GenerateHlsl)(THIS_ _In_ UINT uFlags, // uFlags is reserved for future use. _COM_Outptr_ ID3DBlob ** ppBuffer)
584 Операция — PURE
```

<a id="sym-2060084"></a>

## CD3D11_BLEND_DESC1::CD3D11_BLEND_DESC1

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 186 · prototype

```
CD3D11_BLEND_DESC1::CD3D11_BLEND_DESC1()
```

Явное объявление · строки 186–186

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2060085"></a>

## CD3D11_BLEND_DESC1::CD3D11_BLEND_DESC1

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 187 · function

```
CD3D11_BLEND_DESC1::CD3D11_BLEND_DESC1(const D3D11_BLEND_DESC1 & o)
```

AST · строки 187–189

```
187 Инициализирует — : D3D11_BLEND_DESC1( o )
189 Пустое тело функции.
```

<a id="sym-2060086"></a>

## CD3D11_BLEND_DESC1::CD3D11_BLEND_DESC1

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 190 · function

```
CD3D11_BLEND_DESC1::CD3D11_BLEND_DESC1(CD3D11_DEFAULT)
```

AST · строки 190–204

```
192 Записывает в AlphaToCoverageEnable значение FALSE
193 Записывает в IndependentBlendEnable значение FALSE
194 Объявляет — const D3D11_RENDER_TARGET_BLEND_DESC1 defaultRenderTargetBlendDesc = { FALSE,FALSE, D3D11_BLEND_ONE, D3D11_BLEND_ZERO, D3D11_BLEND_OP_ADD, D3D11_BLEND_ONE, D3D11_BLEND_ZERO, D3D11_BLEND_OP_ADD, D3D11_LOGIC_OP_NOOP, D3D11_COLOR_WRITE_ENABLE_ALL, };
202 Цикл — for (UINT i = 0; i < D3D11_SIMULTANEOUS_RENDER_TARGET_COUNT; ++i)
203   Записывает в RenderTarget[ i ] значение defaultRenderTargetBlendDesc
```

<a id="sym-2060087"></a>

## CD3D11_BLEND_DESC1::~CD3D11_BLEND_DESC1

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 205 · function

```
CD3D11_BLEND_DESC1::~CD3D11_BLEND_DESC1()
```

AST · строки 205–205

```
205 Пустое тело функции.
```

<a id="sym-2060088"></a>

## ID3D11BlendState1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 242 · prototype

```
BEGIN_INTERFACE ID3D11BlendState1Vtbl::HRESULT(STDMETHODCALLTYPE * QueryInterface)
```

Явное объявление · строки 242–242

```
242 Объявляет указатель на функцию в поле QueryInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060089"></a>

## ID3D11BlendState1Vtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 248 · prototype

```
ID3D11BlendState1Vtbl::ULONG(STDMETHODCALLTYPE * AddRef)
```

Явное объявление · строки 248–248

```
248 Объявляет указатель на функцию в поле AddRef. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060090"></a>

## ID3D11BlendState1Vtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 251 · prototype

```
ID3D11BlendState1Vtbl::ULONG(STDMETHODCALLTYPE * Release)
```

Явное объявление · строки 251–251

```
251 Объявляет указатель на функцию в поле Release. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060091"></a>

## ID3D11BlendState1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 259 · prototype

```
ID3D11BlendState1Vtbl::HRESULT(STDMETHODCALLTYPE * GetPrivateData)
```

Явное объявление · строки 259–259

```
259 Объявляет указатель на функцию в поле GetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060092"></a>

## ID3D11BlendState1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 268 · prototype

```
ID3D11BlendState1Vtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateData)
```

Явное объявление · строки 268–268

```
268 Объявляет указатель на функцию в поле SetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060093"></a>

## ID3D11BlendState1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 277 · prototype

```
ID3D11BlendState1Vtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateDataInterface)
```

Явное объявление · строки 277–277

```
277 Объявляет указатель на функцию в поле SetPrivateDataInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060094"></a>

## CD3D11_RASTERIZER_DESC1::CD3D11_RASTERIZER_DESC1

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 370 · prototype

```
CD3D11_RASTERIZER_DESC1::CD3D11_RASTERIZER_DESC1()
```

Явное объявление · строки 370–370

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2060095"></a>

## CD3D11_RASTERIZER_DESC1::CD3D11_RASTERIZER_DESC1

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 371 · function

```
CD3D11_RASTERIZER_DESC1::CD3D11_RASTERIZER_DESC1(const D3D11_RASTERIZER_DESC1 & o)
```

AST · строки 371–373

```
371 Инициализирует — : D3D11_RASTERIZER_DESC1( o )
373 Пустое тело функции.
```

<a id="sym-2060096"></a>

## CD3D11_RASTERIZER_DESC1::CD3D11_RASTERIZER_DESC1

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 374 · function

```
CD3D11_RASTERIZER_DESC1::CD3D11_RASTERIZER_DESC1(CD3D11_DEFAULT)
```

AST · строки 374–387

```
376 Записывает в FillMode значение D3D11_FILL_SOLID
377 Записывает в CullMode значение D3D11_CULL_BACK
378 Записывает в FrontCounterClockwise значение FALSE
379 Записывает в DepthBias значение D3D11_DEFAULT_DEPTH_BIAS
380 Записывает в DepthBiasClamp значение D3D11_DEFAULT_DEPTH_BIAS_CLAMP
381 Записывает в SlopeScaledDepthBias значение D3D11_DEFAULT_SLOPE_SCALED_DEPTH_BIAS
382 Записывает в DepthClipEnable значение TRUE
383 Записывает в ScissorEnable значение FALSE
384 Записывает в MultisampleEnable значение FALSE
385 Записывает в AntialiasedLineEnable значение FALSE
386 Записывает в ForcedSampleCount значение 0
```

<a id="sym-2060097"></a>

## CD3D11_RASTERIZER_DESC1::CD3D11_RASTERIZER_DESC1

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 388 · function

```
CD3D11_RASTERIZER_DESC1::CD3D11_RASTERIZER_DESC1(D3D11_FILL_MODE fillMode,D3D11_CULL_MODE cullMode,BOOL frontCounterClockwise,INT depthBias,FLOAT depthBiasClamp,FLOAT slopeScaledDepthBias,BOOL depthClipEnable,BOOL scissorEnable,BOOL multisampleEnable,BOOL antialiasedLineEnable,UINT forcedSampleCount)
```

AST · строки 388–412

```
401 Записывает в FillMode значение fillMode
402 Записывает в CullMode значение cullMode
403 Записывает в FrontCounterClockwise значение frontCounterClockwise
404 Записывает в DepthBias значение depthBias
405 Записывает в DepthBiasClamp значение depthBiasClamp
406 Записывает в SlopeScaledDepthBias значение slopeScaledDepthBias
407 Записывает в DepthClipEnable значение depthClipEnable
408 Записывает в ScissorEnable значение scissorEnable
409 Записывает в MultisampleEnable значение multisampleEnable
410 Записывает в AntialiasedLineEnable значение antialiasedLineEnable
411 Записывает в ForcedSampleCount значение forcedSampleCount
```

<a id="sym-2060098"></a>

## CD3D11_RASTERIZER_DESC1::~CD3D11_RASTERIZER_DESC1

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 413 · function

```
CD3D11_RASTERIZER_DESC1::~CD3D11_RASTERIZER_DESC1()
```

AST · строки 413–413

```
413 Пустое тело функции.
```

<a id="sym-2060099"></a>

## ID3D11RasterizerState1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 450 · prototype

```
BEGIN_INTERFACE ID3D11RasterizerState1Vtbl::HRESULT(STDMETHODCALLTYPE * QueryInterface)
```

Явное объявление · строки 450–450

```
450 Объявляет указатель на функцию в поле QueryInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060100"></a>

## ID3D11RasterizerState1Vtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 456 · prototype

```
ID3D11RasterizerState1Vtbl::ULONG(STDMETHODCALLTYPE * AddRef)
```

Явное объявление · строки 456–456

```
456 Объявляет указатель на функцию в поле AddRef. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060101"></a>

## ID3D11RasterizerState1Vtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 459 · prototype

```
ID3D11RasterizerState1Vtbl::ULONG(STDMETHODCALLTYPE * Release)
```

Явное объявление · строки 459–459

```
459 Объявляет указатель на функцию в поле Release. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060102"></a>

## ID3D11RasterizerState1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 467 · prototype

```
ID3D11RasterizerState1Vtbl::HRESULT(STDMETHODCALLTYPE * GetPrivateData)
```

Явное объявление · строки 467–467

```
467 Объявляет указатель на функцию в поле GetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060103"></a>

## ID3D11RasterizerState1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 476 · prototype

```
ID3D11RasterizerState1Vtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateData)
```

Явное объявление · строки 476–476

```
476 Объявляет указатель на функцию в поле SetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060104"></a>

## ID3D11RasterizerState1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 485 · prototype

```
ID3D11RasterizerState1Vtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateDataInterface)
```

Явное объявление · строки 485–485

```
485 Объявляет указатель на функцию в поле SetPrivateDataInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060105"></a>

## ID3DDeviceContextStateVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 594 · prototype

```
BEGIN_INTERFACE ID3DDeviceContextStateVtbl::HRESULT(STDMETHODCALLTYPE * QueryInterface)
```

Явное объявление · строки 594–594

```
594 Объявляет указатель на функцию в поле QueryInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060106"></a>

## ID3DDeviceContextStateVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 600 · prototype

```
ID3DDeviceContextStateVtbl::ULONG(STDMETHODCALLTYPE * AddRef)
```

Явное объявление · строки 600–600

```
600 Объявляет указатель на функцию в поле AddRef. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060107"></a>

## ID3DDeviceContextStateVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 603 · prototype

```
ID3DDeviceContextStateVtbl::ULONG(STDMETHODCALLTYPE * Release)
```

Явное объявление · строки 603–603

```
603 Объявляет указатель на функцию в поле Release. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060108"></a>

## ID3DDeviceContextStateVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 611 · prototype

```
ID3DDeviceContextStateVtbl::HRESULT(STDMETHODCALLTYPE * GetPrivateData)
```

Явное объявление · строки 611–611

```
611 Объявляет указатель на функцию в поле GetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060109"></a>

## ID3DDeviceContextStateVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 620 · prototype

```
ID3DDeviceContextStateVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateData)
```

Явное объявление · строки 620–620

```
620 Объявляет указатель на функцию в поле SetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060110"></a>

## ID3DDeviceContextStateVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 629 · prototype

```
ID3DDeviceContextStateVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateDataInterface)
```

Явное объявление · строки 629–629

```
629 Объявляет указатель на функцию в поле SetPrivateDataInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060111"></a>

## UpdateSubresource1

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 718 · prototype

```
void STDMETHODCALLTYPE UpdateSubresource1(_In_ ID3D11Resource * pDstResource,_In_ UINT DstSubresource,_In_opt_ const D3D11_BOX * pDstBox,_In_ const void * pSrcData,_In_ UINT SrcRowPitch,_In_ UINT SrcDepthPitch,_In_ UINT CopyFlags)
```

Явное объявление · строки 718–718

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060112"></a>

## DiscardResource

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 734 · prototype

```
void STDMETHODCALLTYPE DiscardResource(_In_ ID3D11Resource * pResource)
```

Явное объявление · строки 734–734

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060113"></a>

## DiscardView

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 738 · prototype

```
void STDMETHODCALLTYPE DiscardView(_In_ ID3D11View * pResourceView)
```

Явное объявление · строки 738–738

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060114"></a>

## SwapDeviceContextState

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 886 · prototype

```
void STDMETHODCALLTYPE SwapDeviceContextState(_In_ ID3DDeviceContextState * pState,_Outptr_opt_ ID3DDeviceContextState ** ppPreviousState)
```

Явное объявление · строки 886–886

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060115"></a>

## ClearView

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 892 · prototype

```
void STDMETHODCALLTYPE ClearView(_In_ ID3D11View * pView,_In_ const FLOAT Color[4],_In_reads_opt_ (NumRects)const D3D11_RECT * pRect,UINT NumRects)
```

Явное объявление · строки 892–892

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060116"></a>

## DiscardView1

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 901 · prototype

```
void STDMETHODCALLTYPE DiscardView1(_In_ ID3D11View * pResourceView,_In_reads_opt_ (NumRects)const D3D11_RECT * pRects,UINT NumRects)
```

Явное объявление · строки 901–901

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060117"></a>

## ID3D11DeviceContext1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 917 · prototype

```
BEGIN_INTERFACE ID3D11DeviceContext1Vtbl::HRESULT(STDMETHODCALLTYPE * QueryInterface)
```

Явное объявление · строки 917–917

```
917 Объявляет указатель на функцию в поле QueryInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060118"></a>

## ID3D11DeviceContext1Vtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 923 · prototype

```
ID3D11DeviceContext1Vtbl::ULONG(STDMETHODCALLTYPE * AddRef)
```

Явное объявление · строки 923–923

```
923 Объявляет указатель на функцию в поле AddRef. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060119"></a>

## ID3D11DeviceContext1Vtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 926 · prototype

```
ID3D11DeviceContext1Vtbl::ULONG(STDMETHODCALLTYPE * Release)
```

Явное объявление · строки 926–926

```
926 Объявляет указатель на функцию в поле Release. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060120"></a>

## ID3D11DeviceContext1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 934 · prototype

```
ID3D11DeviceContext1Vtbl::HRESULT(STDMETHODCALLTYPE * GetPrivateData)
```

Явное объявление · строки 934–934

```
934 Объявляет указатель на функцию в поле GetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060121"></a>

## ID3D11DeviceContext1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 943 · prototype

```
ID3D11DeviceContext1Vtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateData)
```

Явное объявление · строки 943–943

```
943 Объявляет указатель на функцию в поле SetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060122"></a>

## ID3D11DeviceContext1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 952 · prototype

```
ID3D11DeviceContext1Vtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateDataInterface)
```

Явное объявление · строки 952–952

```
952 Объявляет указатель на функцию в поле SetPrivateDataInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060123"></a>

## ID3D11DeviceContext1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 1018 · prototype

```
ID3D11DeviceContext1Vtbl::HRESULT(STDMETHODCALLTYPE * Map)
```

Явное объявление · строки 1018–1018

```
1018 Объявляет указатель на функцию в поле Map. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060124"></a>

## ID3D11DeviceContext1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 1148 · prototype

```
ID3D11DeviceContext1Vtbl::HRESULT(STDMETHODCALLTYPE * GetData)
```

Явное объявление · строки 1148–1148

```
1148 Объявляет указатель на функцию в поле GetData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060125"></a>

## ID3D11DeviceContext1Vtbl::FLOAT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 1380 · prototype

```
ID3D11DeviceContext1Vtbl::FLOAT(STDMETHODCALLTYPE * GetResourceMinLOD)
```

Явное объявление · строки 1380–1380

```
1380 Объявляет указатель на функцию в поле GetResourceMinLOD. Тип результата — FLOAT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060126"></a>

## ID3D11DeviceContext1Vtbl::D3D11_DEVICE_CONTEXT_TYPE

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 1856 · prototype

```
ID3D11DeviceContext1Vtbl::D3D11_DEVICE_CONTEXT_TYPE(STDMETHODCALLTYPE * GetType)
```

Явное объявление · строки 1856–1856

```
1856 Объявляет указатель на функцию в поле GetType. Тип результата — D3D11_DEVICE_CONTEXT_TYPE. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060127"></a>

## ID3D11DeviceContext1Vtbl::UINT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 1859 · prototype

```
ID3D11DeviceContext1Vtbl::UINT(STDMETHODCALLTYPE * GetContextFlags)
```

Явное объявление · строки 1859–1859

```
1859 Объявляет указатель на функцию в поле GetContextFlags. Тип результата — UINT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060128"></a>

## ID3D11DeviceContext1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 1862 · prototype

```
ID3D11DeviceContext1Vtbl::HRESULT(STDMETHODCALLTYPE * FinishCommandList)
```

Явное объявление · строки 1862–1862

```
1862 Объявляет указатель на функцию в поле FinishCommandList. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060129"></a>

## D3D11_VIDEO_DECODER_BUFFER_DESC1::_Field_size_opt_

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 2541 · prototype

```
D3D11_VIDEO_DECODER_BUFFER_DESC1::_Field_size_opt_(IVSize)
```

[Одноимённые определения макроса](macros.md#macro-2064)

Комментарий исходника

```
[annotation]
```

<a id="sym-2060130"></a>

## D3D11_VIDEO_DECODER_BUFFER_DESC1::_Field_size_opt_

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 2544 · prototype

```
D3D11_VIDEO_DECODER_BUFFER_DESC1::_Field_size_opt_(SubSampleMappingCount)
```

[Одноимённые определения макроса](macros.md#macro-2064)

Комментарий исходника

```
[annotation]
```

<a id="sym-2060131"></a>

## D3D11_VIDEO_DECODER_BEGIN_FRAME_CRYPTO_SESSION::_Field_size_opt_

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 2553 · prototype

```
D3D11_VIDEO_DECODER_BEGIN_FRAME_CRYPTO_SESSION::_Field_size_opt_(BlobSize)
```

[Одноимённые определения макроса](macros.md#macro-2064)

Комментарий исходника

```
[annotation]
```

<a id="sym-2060132"></a>

## D3D11_VIDEO_DECODER_BEGIN_FRAME_CRYPTO_SESSION::_Field_size_opt_

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 2557 · prototype

```
D3D11_VIDEO_DECODER_BEGIN_FRAME_CRYPTO_SESSION::_Field_size_opt_(PrivateDataSize)
```

[Одноимённые определения макроса](macros.md#macro-2064)

Комментарий исходника

```
[annotation]
```

<a id="sym-2060133"></a>

## GetDataForNewHardwareKey

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 2656 · prototype

```
HRESULT STDMETHODCALLTYPE GetDataForNewHardwareKey(_In_ ID3D11CryptoSession * pCryptoSession,_In_ UINT PrivateInputSize,_In_reads_ (PrivateInputSize)const void * pPrivatInputData,_Out_ UINT64 * pPrivateOutputData)
```

Явное объявление · строки 2656–2656

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060134"></a>

## CheckCryptoSessionStatus

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 2666 · prototype

```
HRESULT STDMETHODCALLTYPE CheckCryptoSessionStatus(_In_ ID3D11CryptoSession * pCryptoSession,_Out_ D3D11_CRYPTO_SESSION_STATUS * pStatus)
```

Явное объявление · строки 2666–2666

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060135"></a>

## DecoderEnableDownsampling

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 2672 · prototype

```
HRESULT STDMETHODCALLTYPE DecoderEnableDownsampling(_In_ ID3D11VideoDecoder * pDecoder,_In_ DXGI_COLOR_SPACE_TYPE InputColorSpace,_In_ const D3D11_VIDEO_SAMPLE_DESC * pOutputDesc,_In_ UINT ReferenceFrameCount)
```

Явное объявление · строки 2672–2672

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060136"></a>

## DecoderUpdateDownsampling

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 2682 · prototype

```
HRESULT STDMETHODCALLTYPE DecoderUpdateDownsampling(_In_ ID3D11VideoDecoder * pDecoder,_In_ const D3D11_VIDEO_SAMPLE_DESC * pOutputDesc)
```

Явное объявление · строки 2682–2682

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060137"></a>

## VideoProcessorSetOutputColorSpace1

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 2688 · prototype

```
void STDMETHODCALLTYPE VideoProcessorSetOutputColorSpace1(_In_ ID3D11VideoProcessor * pVideoProcessor,_In_ DXGI_COLOR_SPACE_TYPE ColorSpace)
```

Явное объявление · строки 2688–2688

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060138"></a>

## VideoProcessorSetOutputShaderUsage

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 2694 · prototype

```
void STDMETHODCALLTYPE VideoProcessorSetOutputShaderUsage(_In_ ID3D11VideoProcessor * pVideoProcessor,_In_ BOOL ShaderUsage)
```

Явное объявление · строки 2694–2694

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060139"></a>

## VideoProcessorGetOutputColorSpace1

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 2700 · prototype

```
void STDMETHODCALLTYPE VideoProcessorGetOutputColorSpace1(_In_ ID3D11VideoProcessor * pVideoProcessor,_Out_ DXGI_COLOR_SPACE_TYPE * pColorSpace)
```

Явное объявление · строки 2700–2700

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060140"></a>

## VideoProcessorGetOutputShaderUsage

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 2706 · prototype

```
void STDMETHODCALLTYPE VideoProcessorGetOutputShaderUsage(_In_ ID3D11VideoProcessor * pVideoProcessor,_Out_ BOOL * pShaderUsage)
```

Явное объявление · строки 2706–2706

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060141"></a>

## VideoProcessorSetStreamColorSpace1

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 2712 · prototype

```
void STDMETHODCALLTYPE VideoProcessorSetStreamColorSpace1(_In_ ID3D11VideoProcessor * pVideoProcessor,_In_ UINT StreamIndex,_In_ DXGI_COLOR_SPACE_TYPE ColorSpace)
```

Явное объявление · строки 2712–2712

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060142"></a>

## VideoProcessorSetStreamMirror

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 2720 · prototype

```
void STDMETHODCALLTYPE VideoProcessorSetStreamMirror(_In_ ID3D11VideoProcessor * pVideoProcessor,_In_ UINT StreamIndex,_In_ BOOL Enable,_In_ BOOL FlipHorizontal,_In_ BOOL FlipVertical)
```

Явное объявление · строки 2720–2720

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060143"></a>

## VideoProcessorGetStreamColorSpace1

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 2732 · prototype

```
void STDMETHODCALLTYPE VideoProcessorGetStreamColorSpace1(_In_ ID3D11VideoProcessor * pVideoProcessor,_In_ UINT StreamIndex,_Out_ DXGI_COLOR_SPACE_TYPE * pColorSpace)
```

Явное объявление · строки 2732–2732

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060144"></a>

## VideoProcessorGetStreamMirror

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 2740 · prototype

```
void STDMETHODCALLTYPE VideoProcessorGetStreamMirror(_In_ ID3D11VideoProcessor * pVideoProcessor,_In_ UINT StreamIndex,_Out_ BOOL * pEnable,_Out_ BOOL * pFlipHorizontal,_Out_ BOOL * pFlipVertical)
```

Явное объявление · строки 2740–2740

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060145"></a>

## VideoProcessorGetBehaviorHints

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 2752 · prototype

```
HRESULT STDMETHODCALLTYPE VideoProcessorGetBehaviorHints(_In_ ID3D11VideoProcessor * pVideoProcessor,_In_ UINT OutputWidth,_In_ UINT OutputHeight,_In_ DXGI_FORMAT OutputFormat,_In_ UINT StreamCount,_In_reads_ (StreamCount)const D3D11_VIDEO_PROCESSOR_STREAM_BEHAVIOR_HINT * pStreams,_Out_ UINT * pBehaviorHints)
```

Явное объявление · строки 2752–2752

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060146"></a>

## ID3D11VideoContext1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 2777 · prototype

```
BEGIN_INTERFACE ID3D11VideoContext1Vtbl::HRESULT(STDMETHODCALLTYPE * QueryInterface)
```

Явное объявление · строки 2777–2777

```
2777 Объявляет указатель на функцию в поле QueryInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060147"></a>

## ID3D11VideoContext1Vtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 2783 · prototype

```
ID3D11VideoContext1Vtbl::ULONG(STDMETHODCALLTYPE * AddRef)
```

Явное объявление · строки 2783–2783

```
2783 Объявляет указатель на функцию в поле AddRef. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060148"></a>

## ID3D11VideoContext1Vtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 2786 · prototype

```
ID3D11VideoContext1Vtbl::ULONG(STDMETHODCALLTYPE * Release)
```

Явное объявление · строки 2786–2786

```
2786 Объявляет указатель на функцию в поле Release. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060149"></a>

## ID3D11VideoContext1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 2794 · prototype

```
ID3D11VideoContext1Vtbl::HRESULT(STDMETHODCALLTYPE * GetPrivateData)
```

Явное объявление · строки 2794–2794

```
2794 Объявляет указатель на функцию в поле GetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060150"></a>

## ID3D11VideoContext1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 2803 · prototype

```
ID3D11VideoContext1Vtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateData)
```

Явное объявление · строки 2803–2803

```
2803 Объявляет указатель на функцию в поле SetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060151"></a>

## ID3D11VideoContext1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 2812 · prototype

```
ID3D11VideoContext1Vtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateDataInterface)
```

Явное объявление · строки 2812–2812

```
2812 Объявляет указатель на функцию в поле SetPrivateDataInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060152"></a>

## ID3D11VideoContext1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 2819 · prototype

```
ID3D11VideoContext1Vtbl::HRESULT(STDMETHODCALLTYPE * GetDecoderBuffer)
```

Явное объявление · строки 2819–2819

```
2819 Объявляет указатель на функцию в поле GetDecoderBuffer. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060153"></a>

## ID3D11VideoContext1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 2829 · prototype

```
ID3D11VideoContext1Vtbl::HRESULT(STDMETHODCALLTYPE * ReleaseDecoderBuffer)
```

Явное объявление · строки 2829–2829

```
2829 Объявляет указатель на функцию в поле ReleaseDecoderBuffer. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060154"></a>

## ID3D11VideoContext1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 2836 · prototype

```
ID3D11VideoContext1Vtbl::HRESULT(STDMETHODCALLTYPE * DecoderBeginFrame)
```

Явное объявление · строки 2836–2836

```
2836 Объявляет указатель на функцию в поле DecoderBeginFrame. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060155"></a>

## ID3D11VideoContext1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 2846 · prototype

```
ID3D11VideoContext1Vtbl::HRESULT(STDMETHODCALLTYPE * DecoderEndFrame)
```

Явное объявление · строки 2846–2846

```
2846 Объявляет указатель на функцию в поле DecoderEndFrame. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060156"></a>

## ID3D11VideoContext1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 2851 · prototype

```
ID3D11VideoContext1Vtbl::HRESULT(STDMETHODCALLTYPE * SubmitDecoderBuffers)
```

Явное объявление · строки 2851–2851

```
2851 Объявляет указатель на функцию в поле SubmitDecoderBuffers. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060157"></a>

## ID3D11VideoContext1Vtbl::APP_DEPRECATED_HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 2860 · prototype

```
ID3D11VideoContext1Vtbl::APP_DEPRECATED_HRESULT(STDMETHODCALLTYPE * DecoderExtension)
```

Явное объявление · строки 2860–2860

```
2860 Объявляет указатель на функцию в поле DecoderExtension. Тип результата — APP_DEPRECATED_HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060158"></a>

## ID3D11VideoContext1Vtbl::APP_DEPRECATED_HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 2917 · prototype

```
ID3D11VideoContext1Vtbl::APP_DEPRECATED_HRESULT(STDMETHODCALLTYPE * VideoProcessorSetOutputExtension)
```

Явное объявление · строки 2917–2917

```
2917 Объявляет указатель на функцию в поле VideoProcessorSetOutputExtension. Тип результата — APP_DEPRECATED_HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060159"></a>

## ID3D11VideoContext1Vtbl::APP_DEPRECATED_HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 2978 · prototype

```
ID3D11VideoContext1Vtbl::APP_DEPRECATED_HRESULT(STDMETHODCALLTYPE * VideoProcessorGetOutputExtension)
```

Явное объявление · строки 2978–2978

```
2978 Объявляет указатель на функцию в поле VideoProcessorGetOutputExtension. Тип результата — APP_DEPRECATED_HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060160"></a>

## ID3D11VideoContext1Vtbl::APP_DEPRECATED_HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 3131 · prototype

```
ID3D11VideoContext1Vtbl::APP_DEPRECATED_HRESULT(STDMETHODCALLTYPE * VideoProcessorSetStreamExtension)
```

Явное объявление · строки 3131–3131

```
3131 Объявляет указатель на функцию в поле VideoProcessorSetStreamExtension. Тип результата — APP_DEPRECATED_HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060161"></a>

## ID3D11VideoContext1Vtbl::APP_DEPRECATED_HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 3286 · prototype

```
ID3D11VideoContext1Vtbl::APP_DEPRECATED_HRESULT(STDMETHODCALLTYPE * VideoProcessorGetStreamExtension)
```

Явное объявление · строки 3286–3286

```
3286 Объявляет указатель на функцию в поле VideoProcessorGetStreamExtension. Тип результата — APP_DEPRECATED_HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060162"></a>

## ID3D11VideoContext1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 3299 · prototype

```
ID3D11VideoContext1Vtbl::HRESULT(STDMETHODCALLTYPE * VideoProcessorBlt)
```

Явное объявление · строки 3299–3299

```
3299 Объявляет указатель на функцию в поле VideoProcessorBlt. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060163"></a>

## ID3D11VideoContext1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 3312 · prototype

```
ID3D11VideoContext1Vtbl::HRESULT(STDMETHODCALLTYPE * NegotiateCryptoSessionKeyExchange)
```

Явное объявление · строки 3312–3312

```
3312 Объявляет указатель на функцию в поле NegotiateCryptoSessionKeyExchange. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060164"></a>

## ID3D11VideoContext1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 3367 · prototype

```
ID3D11VideoContext1Vtbl::HRESULT(STDMETHODCALLTYPE * GetEncryptionBltKey)
```

Явное объявление · строки 3367–3367

```
3367 Объявляет указатель на функцию в поле GetEncryptionBltKey. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060165"></a>

## ID3D11VideoContext1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 3376 · prototype

```
ID3D11VideoContext1Vtbl::HRESULT(STDMETHODCALLTYPE * NegotiateAuthenticatedChannelKeyExchange)
```

Явное объявление · строки 3376–3376

```
3376 Объявляет указатель на функцию в поле NegotiateAuthenticatedChannelKeyExchange. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060166"></a>

## ID3D11VideoContext1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 3385 · prototype

```
ID3D11VideoContext1Vtbl::HRESULT(STDMETHODCALLTYPE * QueryAuthenticatedChannel)
```

Явное объявление · строки 3385–3385

```
3385 Объявляет указатель на функцию в поле QueryAuthenticatedChannel. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060167"></a>

## ID3D11VideoContext1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 3398 · prototype

```
ID3D11VideoContext1Vtbl::HRESULT(STDMETHODCALLTYPE * ConfigureAuthenticatedChannel)
```

Явное объявление · строки 3398–3398

```
3398 Объявляет указатель на функцию в поле ConfigureAuthenticatedChannel. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060168"></a>

## ID3D11VideoContext1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 3431 · prototype

```
ID3D11VideoContext1Vtbl::HRESULT(STDMETHODCALLTYPE * SubmitDecoderBuffers1)
```

Явное объявление · строки 3431–3431

```
3431 Объявляет указатель на функцию в поле SubmitDecoderBuffers1. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060169"></a>

## ID3D11VideoContext1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 3440 · prototype

```
ID3D11VideoContext1Vtbl::HRESULT(STDMETHODCALLTYPE * GetDataForNewHardwareKey)
```

Явное объявление · строки 3440–3440

```
3440 Объявляет указатель на функцию в поле GetDataForNewHardwareKey. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060170"></a>

## ID3D11VideoContext1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 3451 · prototype

```
ID3D11VideoContext1Vtbl::HRESULT(STDMETHODCALLTYPE * CheckCryptoSessionStatus)
```

Явное объявление · строки 3451–3451

```
3451 Объявляет указатель на функцию в поле CheckCryptoSessionStatus. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060171"></a>

## ID3D11VideoContext1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 3458 · prototype

```
ID3D11VideoContext1Vtbl::HRESULT(STDMETHODCALLTYPE * DecoderEnableDownsampling)
```

Явное объявление · строки 3458–3458

```
3458 Объявляет указатель на функцию в поле DecoderEnableDownsampling. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060172"></a>

## ID3D11VideoContext1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 3469 · prototype

```
ID3D11VideoContext1Vtbl::HRESULT(STDMETHODCALLTYPE * DecoderUpdateDownsampling)
```

Явное объявление · строки 3469–3469

```
3469 Объявляет указатель на функцию в поле DecoderUpdateDownsampling. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060173"></a>

## ID3D11VideoContext1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 3548 · prototype

```
ID3D11VideoContext1Vtbl::HRESULT(STDMETHODCALLTYPE * VideoProcessorGetBehaviorHints)
```

Явное объявление · строки 3548–3548

```
3548 Объявляет указатель на функцию в поле VideoProcessorGetBehaviorHints. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060174"></a>

## GetVideoDecoderCaps

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 3856 · prototype

```
HRESULT STDMETHODCALLTYPE GetVideoDecoderCaps(_In_ const GUID * pDecoderProfile,_In_ UINT SampleWidth,_In_ UINT SampleHeight,_In_ const DXGI_RATIONAL * pFrameRate,_In_ UINT BitRate,_In_opt_ const GUID * pCryptoType,_Out_ UINT * pDecoderCaps)
```

Явное объявление · строки 3856–3856

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060175"></a>

## CheckVideoDecoderDownsampling

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 3872 · prototype

```
HRESULT STDMETHODCALLTYPE CheckVideoDecoderDownsampling(_In_ const D3D11_VIDEO_DECODER_DESC * pInputDesc,_In_ DXGI_COLOR_SPACE_TYPE InputColorSpace,_In_ const D3D11_VIDEO_DECODER_CONFIG * pInputConfig,_In_ const DXGI_RATIONAL * pFrameRate,_In_ const D3D11_VIDEO_SAMPLE_DESC * pOutputDesc,_Out_ BOOL * pSupported,_Out_ BOOL * pRealTimeHint)
```

Явное объявление · строки 3872–3872

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060176"></a>

## RecommendVideoDecoderDownsampleParameters

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 3888 · prototype

```
HRESULT STDMETHODCALLTYPE RecommendVideoDecoderDownsampleParameters(_In_ const D3D11_VIDEO_DECODER_DESC * pInputDesc,_In_ DXGI_COLOR_SPACE_TYPE InputColorSpace,_In_ const D3D11_VIDEO_DECODER_CONFIG * pInputConfig,_In_ const DXGI_RATIONAL * pFrameRate,_Out_ D3D11_VIDEO_SAMPLE_DESC * pRecommendedOutputDesc)
```

Явное объявление · строки 3888–3888

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060177"></a>

## ID3D11VideoDevice1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 3909 · prototype

```
BEGIN_INTERFACE ID3D11VideoDevice1Vtbl::HRESULT(STDMETHODCALLTYPE * QueryInterface)
```

Явное объявление · строки 3909–3909

```
3909 Объявляет указатель на функцию в поле QueryInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060178"></a>

## ID3D11VideoDevice1Vtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 3915 · prototype

```
ID3D11VideoDevice1Vtbl::ULONG(STDMETHODCALLTYPE * AddRef)
```

Явное объявление · строки 3915–3915

```
3915 Объявляет указатель на функцию в поле AddRef. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060179"></a>

## ID3D11VideoDevice1Vtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 3918 · prototype

```
ID3D11VideoDevice1Vtbl::ULONG(STDMETHODCALLTYPE * Release)
```

Явное объявление · строки 3918–3918

```
3918 Объявляет указатель на функцию в поле Release. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060180"></a>

## ID3D11VideoDevice1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 3921 · prototype

```
ID3D11VideoDevice1Vtbl::HRESULT(STDMETHODCALLTYPE * CreateVideoDecoder)
```

Явное объявление · строки 3921–3921

```
3921 Объявляет указатель на функцию в поле CreateVideoDecoder. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060181"></a>

## ID3D11VideoDevice1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 3930 · prototype

```
ID3D11VideoDevice1Vtbl::HRESULT(STDMETHODCALLTYPE * CreateVideoProcessor)
```

Явное объявление · строки 3930–3930

```
3930 Объявляет указатель на функцию в поле CreateVideoProcessor. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060182"></a>

## ID3D11VideoDevice1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 3939 · prototype

```
ID3D11VideoDevice1Vtbl::HRESULT(STDMETHODCALLTYPE * CreateAuthenticatedChannel)
```

Явное объявление · строки 3939–3939

```
3939 Объявляет указатель на функцию в поле CreateAuthenticatedChannel. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060183"></a>

## ID3D11VideoDevice1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 3946 · prototype

```
ID3D11VideoDevice1Vtbl::HRESULT(STDMETHODCALLTYPE * CreateCryptoSession)
```

Явное объявление · строки 3946–3946

```
3946 Объявляет указатель на функцию в поле CreateCryptoSession. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060184"></a>

## ID3D11VideoDevice1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 3957 · prototype

```
ID3D11VideoDevice1Vtbl::HRESULT(STDMETHODCALLTYPE * CreateVideoDecoderOutputView)
```

Явное объявление · строки 3957–3957

```
3957 Объявляет указатель на функцию в поле CreateVideoDecoderOutputView. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060185"></a>

## ID3D11VideoDevice1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 3966 · prototype

```
ID3D11VideoDevice1Vtbl::HRESULT(STDMETHODCALLTYPE * CreateVideoProcessorInputView)
```

Явное объявление · строки 3966–3966

```
3966 Объявляет указатель на функцию в поле CreateVideoProcessorInputView. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060186"></a>

## ID3D11VideoDevice1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 3977 · prototype

```
ID3D11VideoDevice1Vtbl::HRESULT(STDMETHODCALLTYPE * CreateVideoProcessorOutputView)
```

Явное объявление · строки 3977–3977

```
3977 Объявляет указатель на функцию в поле CreateVideoProcessorOutputView. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060187"></a>

## ID3D11VideoDevice1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 3988 · prototype

```
ID3D11VideoDevice1Vtbl::HRESULT(STDMETHODCALLTYPE * CreateVideoProcessorEnumerator)
```

Явное объявление · строки 3988–3988

```
3988 Объявляет указатель на функцию в поле CreateVideoProcessorEnumerator. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060188"></a>

## ID3D11VideoDevice1Vtbl::UINT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 3995 · prototype

```
ID3D11VideoDevice1Vtbl::UINT(STDMETHODCALLTYPE * GetVideoDecoderProfileCount)
```

Явное объявление · строки 3995–3995

```
3995 Объявляет указатель на функцию в поле GetVideoDecoderProfileCount. Тип результата — UINT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060189"></a>

## ID3D11VideoDevice1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 3998 · prototype

```
ID3D11VideoDevice1Vtbl::HRESULT(STDMETHODCALLTYPE * GetVideoDecoderProfile)
```

Явное объявление · строки 3998–3998

```
3998 Объявляет указатель на функцию в поле GetVideoDecoderProfile. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060190"></a>

## ID3D11VideoDevice1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 4005 · prototype

```
ID3D11VideoDevice1Vtbl::HRESULT(STDMETHODCALLTYPE * CheckVideoDecoderFormat)
```

Явное объявление · строки 4005–4005

```
4005 Объявляет указатель на функцию в поле CheckVideoDecoderFormat. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060191"></a>

## ID3D11VideoDevice1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 4014 · prototype

```
ID3D11VideoDevice1Vtbl::HRESULT(STDMETHODCALLTYPE * GetVideoDecoderConfigCount)
```

Явное объявление · строки 4014–4014

```
4014 Объявляет указатель на функцию в поле GetVideoDecoderConfigCount. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060192"></a>

## ID3D11VideoDevice1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 4021 · prototype

```
ID3D11VideoDevice1Vtbl::HRESULT(STDMETHODCALLTYPE * GetVideoDecoderConfig)
```

Явное объявление · строки 4021–4021

```
4021 Объявляет указатель на функцию в поле GetVideoDecoderConfig. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060193"></a>

## ID3D11VideoDevice1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 4030 · prototype

```
ID3D11VideoDevice1Vtbl::HRESULT(STDMETHODCALLTYPE * GetContentProtectionCaps)
```

Явное объявление · строки 4030–4030

```
4030 Объявляет указатель на функцию в поле GetContentProtectionCaps. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060194"></a>

## ID3D11VideoDevice1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 4039 · prototype

```
ID3D11VideoDevice1Vtbl::HRESULT(STDMETHODCALLTYPE * CheckCryptoKeyExchange)
```

Явное объявление · строки 4039–4039

```
4039 Объявляет указатель на функцию в поле CheckCryptoKeyExchange. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060195"></a>

## ID3D11VideoDevice1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 4050 · prototype

```
ID3D11VideoDevice1Vtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateData)
```

Явное объявление · строки 4050–4050

```
4050 Объявляет указатель на функцию в поле SetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060196"></a>

## ID3D11VideoDevice1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 4059 · prototype

```
ID3D11VideoDevice1Vtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateDataInterface)
```

Явное объявление · строки 4059–4059

```
4059 Объявляет указатель на функцию в поле SetPrivateDataInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060197"></a>

## ID3D11VideoDevice1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 4066 · prototype

```
ID3D11VideoDevice1Vtbl::HRESULT(STDMETHODCALLTYPE * GetCryptoSessionPrivateDataSize)
```

Явное объявление · строки 4066–4066

```
4066 Объявляет указатель на функцию в поле GetCryptoSessionPrivateDataSize. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060198"></a>

## ID3D11VideoDevice1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 4079 · prototype

```
ID3D11VideoDevice1Vtbl::HRESULT(STDMETHODCALLTYPE * GetVideoDecoderCaps)
```

Явное объявление · строки 4079–4079

```
4079 Объявляет указатель на функцию в поле GetVideoDecoderCaps. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060199"></a>

## ID3D11VideoDevice1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 4096 · prototype

```
ID3D11VideoDevice1Vtbl::HRESULT(STDMETHODCALLTYPE * CheckVideoDecoderDownsampling)
```

Явное объявление · строки 4096–4096

```
4096 Объявляет указатель на функцию в поле CheckVideoDecoderDownsampling. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060200"></a>

## ID3D11VideoDevice1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 4113 · prototype

```
ID3D11VideoDevice1Vtbl::HRESULT(STDMETHODCALLTYPE * RecommendVideoDecoderDownsampleParameters)
```

Явное объявление · строки 4113–4113

```
4113 Объявляет указатель на функцию в поле RecommendVideoDecoderDownsampleParameters. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060201"></a>

## ID3D11VideoProcessorEnumerator1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 4260 · prototype

```
BEGIN_INTERFACE ID3D11VideoProcessorEnumerator1Vtbl::HRESULT(STDMETHODCALLTYPE * QueryInterface)
```

Явное объявление · строки 4260–4260

```
4260 Объявляет указатель на функцию в поле QueryInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060202"></a>

## ID3D11VideoProcessorEnumerator1Vtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 4266 · prototype

```
ID3D11VideoProcessorEnumerator1Vtbl::ULONG(STDMETHODCALLTYPE * AddRef)
```

Явное объявление · строки 4266–4266

```
4266 Объявляет указатель на функцию в поле AddRef. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060203"></a>

## ID3D11VideoProcessorEnumerator1Vtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 4269 · prototype

```
ID3D11VideoProcessorEnumerator1Vtbl::ULONG(STDMETHODCALLTYPE * Release)
```

Явное объявление · строки 4269–4269

```
4269 Объявляет указатель на функцию в поле Release. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060204"></a>

## ID3D11VideoProcessorEnumerator1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 4277 · prototype

```
ID3D11VideoProcessorEnumerator1Vtbl::HRESULT(STDMETHODCALLTYPE * GetPrivateData)
```

Явное объявление · строки 4277–4277

```
4277 Объявляет указатель на функцию в поле GetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060205"></a>

## ID3D11VideoProcessorEnumerator1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 4286 · prototype

```
ID3D11VideoProcessorEnumerator1Vtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateData)
```

Явное объявление · строки 4286–4286

```
4286 Объявляет указатель на функцию в поле SetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060206"></a>

## ID3D11VideoProcessorEnumerator1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 4295 · prototype

```
ID3D11VideoProcessorEnumerator1Vtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateDataInterface)
```

Явное объявление · строки 4295–4295

```
4295 Объявляет указатель на функцию в поле SetPrivateDataInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060207"></a>

## ID3D11VideoProcessorEnumerator1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 4302 · prototype

```
ID3D11VideoProcessorEnumerator1Vtbl::HRESULT(STDMETHODCALLTYPE * GetVideoProcessorContentDesc)
```

Явное объявление · строки 4302–4302

```
4302 Объявляет указатель на функцию в поле GetVideoProcessorContentDesc. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060208"></a>

## ID3D11VideoProcessorEnumerator1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 4307 · prototype

```
ID3D11VideoProcessorEnumerator1Vtbl::HRESULT(STDMETHODCALLTYPE * CheckVideoProcessorFormat)
```

Явное объявление · строки 4307–4307

```
4307 Объявляет указатель на функцию в поле CheckVideoProcessorFormat. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060209"></a>

## ID3D11VideoProcessorEnumerator1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 4314 · prototype

```
ID3D11VideoProcessorEnumerator1Vtbl::HRESULT(STDMETHODCALLTYPE * GetVideoProcessorCaps)
```

Явное объявление · строки 4314–4314

```
4314 Объявляет указатель на функцию в поле GetVideoProcessorCaps. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060210"></a>

## ID3D11VideoProcessorEnumerator1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 4319 · prototype

```
ID3D11VideoProcessorEnumerator1Vtbl::HRESULT(STDMETHODCALLTYPE * GetVideoProcessorRateConversionCaps)
```

Явное объявление · строки 4319–4319

```
4319 Объявляет указатель на функцию в поле GetVideoProcessorRateConversionCaps. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060211"></a>

## ID3D11VideoProcessorEnumerator1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 4326 · prototype

```
ID3D11VideoProcessorEnumerator1Vtbl::HRESULT(STDMETHODCALLTYPE * GetVideoProcessorCustomRate)
```

Явное объявление · строки 4326–4326

```
4326 Объявляет указатель на функцию в поле GetVideoProcessorCustomRate. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060212"></a>

## ID3D11VideoProcessorEnumerator1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 4335 · prototype

```
ID3D11VideoProcessorEnumerator1Vtbl::HRESULT(STDMETHODCALLTYPE * GetVideoProcessorFilterRange)
```

Явное объявление · строки 4335–4335

```
4335 Объявляет указатель на функцию в поле GetVideoProcessorFilterRange. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060213"></a>

## ID3D11VideoProcessorEnumerator1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 4342 · prototype

```
ID3D11VideoProcessorEnumerator1Vtbl::HRESULT(STDMETHODCALLTYPE * CheckVideoProcessorFormatConversion)
```

Явное объявление · строки 4342–4342

```
4342 Объявляет указатель на функцию в поле CheckVideoProcessorFormatConversion. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060214"></a>

## CreateDeferredContext1

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 4443 · prototype

```
HRESULT STDMETHODCALLTYPE CreateDeferredContext1(UINT ContextFlags,_COM_Outptr_opt_ ID3D11DeviceContext1 ** ppDeferredContext)
```

Явное объявление · строки 4443–4443

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060215"></a>

## CreateBlendState1

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 4448 · prototype

```
HRESULT STDMETHODCALLTYPE CreateBlendState1(_In_ const D3D11_BLEND_DESC1 * pBlendStateDesc,_COM_Outptr_opt_ ID3D11BlendState1 ** ppBlendState)
```

Явное объявление · строки 4448–4448

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060216"></a>

## CreateRasterizerState1

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 4454 · prototype

```
HRESULT STDMETHODCALLTYPE CreateRasterizerState1(_In_ const D3D11_RASTERIZER_DESC1 * pRasterizerDesc,_COM_Outptr_opt_ ID3D11RasterizerState1 ** ppRasterizerState)
```

Явное объявление · строки 4454–4454

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060217"></a>

## CreateDeviceContextState

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 4460 · prototype

```
HRESULT STDMETHODCALLTYPE CreateDeviceContextState(UINT Flags,_In_reads_ (FeatureLevels)const D3D_FEATURE_LEVEL * pFeatureLevels,UINT FeatureLevels,UINT SDKVersion,REFIID EmulatedInterface,_Out_opt_ D3D_FEATURE_LEVEL * pChosenFeatureLevel,_Out_opt_ ID3DDeviceContextState ** ppContextState)
```

Явное объявление · строки 4460–4460

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060218"></a>

## OpenSharedResource1

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 4472 · prototype

```
HRESULT STDMETHODCALLTYPE OpenSharedResource1(_In_ HANDLE hResource,_In_ REFIID returnedInterface,_COM_Outptr_ void ** ppResource)
```

Явное объявление · строки 4472–4472

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060219"></a>

## OpenSharedResourceByName

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 4480 · prototype

```
HRESULT STDMETHODCALLTYPE OpenSharedResourceByName(_In_ LPCWSTR lpName,_In_ DWORD dwDesiredAccess,_In_ REFIID returnedInterface,_COM_Outptr_ void ** ppResource)
```

Явное объявление · строки 4480–4480

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060220"></a>

## ID3D11Device1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 4499 · prototype

```
BEGIN_INTERFACE ID3D11Device1Vtbl::HRESULT(STDMETHODCALLTYPE * QueryInterface)
```

Явное объявление · строки 4499–4499

```
4499 Объявляет указатель на функцию в поле QueryInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060221"></a>

## ID3D11Device1Vtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 4505 · prototype

```
ID3D11Device1Vtbl::ULONG(STDMETHODCALLTYPE * AddRef)
```

Явное объявление · строки 4505–4505

```
4505 Объявляет указатель на функцию в поле AddRef. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060222"></a>

## ID3D11Device1Vtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 4508 · prototype

```
ID3D11Device1Vtbl::ULONG(STDMETHODCALLTYPE * Release)
```

Явное объявление · строки 4508–4508

```
4508 Объявляет указатель на функцию в поле Release. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060223"></a>

## ID3D11Device1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 4511 · prototype

```
ID3D11Device1Vtbl::HRESULT(STDMETHODCALLTYPE * CreateBuffer)
```

Явное объявление · строки 4511–4511

```
4511 Объявляет указатель на функцию в поле CreateBuffer. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060224"></a>

## ID3D11Device1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 4520 · prototype

```
ID3D11Device1Vtbl::HRESULT(STDMETHODCALLTYPE * CreateTexture1D)
```

Явное объявление · строки 4520–4520

```
4520 Объявляет указатель на функцию в поле CreateTexture1D. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060225"></a>

## ID3D11Device1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 4529 · prototype

```
ID3D11Device1Vtbl::HRESULT(STDMETHODCALLTYPE * CreateTexture2D)
```

Явное объявление · строки 4529–4529

```
4529 Объявляет указатель на функцию в поле CreateTexture2D. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060226"></a>

## ID3D11Device1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 4538 · prototype

```
ID3D11Device1Vtbl::HRESULT(STDMETHODCALLTYPE * CreateTexture3D)
```

Явное объявление · строки 4538–4538

```
4538 Объявляет указатель на функцию в поле CreateTexture3D. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060227"></a>

## ID3D11Device1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 4547 · prototype

```
ID3D11Device1Vtbl::HRESULT(STDMETHODCALLTYPE * CreateShaderResourceView)
```

Явное объявление · строки 4547–4547

```
4547 Объявляет указатель на функцию в поле CreateShaderResourceView. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060228"></a>

## ID3D11Device1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 4556 · prototype

```
ID3D11Device1Vtbl::HRESULT(STDMETHODCALLTYPE * CreateUnorderedAccessView)
```

Явное объявление · строки 4556–4556

```
4556 Объявляет указатель на функцию в поле CreateUnorderedAccessView. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060229"></a>

## ID3D11Device1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 4565 · prototype

```
ID3D11Device1Vtbl::HRESULT(STDMETHODCALLTYPE * CreateRenderTargetView)
```

Явное объявление · строки 4565–4565

```
4565 Объявляет указатель на функцию в поле CreateRenderTargetView. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060230"></a>

## ID3D11Device1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 4574 · prototype

```
ID3D11Device1Vtbl::HRESULT(STDMETHODCALLTYPE * CreateDepthStencilView)
```

Явное объявление · строки 4574–4574

```
4574 Объявляет указатель на функцию в поле CreateDepthStencilView. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060231"></a>

## ID3D11Device1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 4583 · prototype

```
ID3D11Device1Vtbl::HRESULT(STDMETHODCALLTYPE * CreateInputLayout)
```

Явное объявление · строки 4583–4583

```
4583 Объявляет указатель на функцию в поле CreateInputLayout. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060232"></a>

## ID3D11Device1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 4596 · prototype

```
ID3D11Device1Vtbl::HRESULT(STDMETHODCALLTYPE * CreateVertexShader)
```

Явное объявление · строки 4596–4596

```
4596 Объявляет указатель на функцию в поле CreateVertexShader. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060233"></a>

## ID3D11Device1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 4607 · prototype

```
ID3D11Device1Vtbl::HRESULT(STDMETHODCALLTYPE * CreateGeometryShader)
```

Явное объявление · строки 4607–4607

```
4607 Объявляет указатель на функцию в поле CreateGeometryShader. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060234"></a>

## ID3D11Device1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 4618 · prototype

```
ID3D11Device1Vtbl::HRESULT(STDMETHODCALLTYPE * CreateGeometryShaderWithStreamOutput)
```

Явное объявление · строки 4618–4618

```
4618 Объявляет указатель на функцию в поле CreateGeometryShaderWithStreamOutput. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060235"></a>

## ID3D11Device1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 4639 · prototype

```
ID3D11Device1Vtbl::HRESULT(STDMETHODCALLTYPE * CreatePixelShader)
```

Явное объявление · строки 4639–4639

```
4639 Объявляет указатель на функцию в поле CreatePixelShader. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060236"></a>

## ID3D11Device1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 4650 · prototype

```
ID3D11Device1Vtbl::HRESULT(STDMETHODCALLTYPE * CreateHullShader)
```

Явное объявление · строки 4650–4650

```
4650 Объявляет указатель на функцию в поле CreateHullShader. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060237"></a>

## ID3D11Device1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 4661 · prototype

```
ID3D11Device1Vtbl::HRESULT(STDMETHODCALLTYPE * CreateDomainShader)
```

Явное объявление · строки 4661–4661

```
4661 Объявляет указатель на функцию в поле CreateDomainShader. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060238"></a>

## ID3D11Device1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 4672 · prototype

```
ID3D11Device1Vtbl::HRESULT(STDMETHODCALLTYPE * CreateComputeShader)
```

Явное объявление · строки 4672–4672

```
4672 Объявляет указатель на функцию в поле CreateComputeShader. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060239"></a>

## ID3D11Device1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 4683 · prototype

```
ID3D11Device1Vtbl::HRESULT(STDMETHODCALLTYPE * CreateClassLinkage)
```

Явное объявление · строки 4683–4683

```
4683 Объявляет указатель на функцию в поле CreateClassLinkage. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060240"></a>

## ID3D11Device1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 4688 · prototype

```
ID3D11Device1Vtbl::HRESULT(STDMETHODCALLTYPE * CreateBlendState)
```

Явное объявление · строки 4688–4688

```
4688 Объявляет указатель на функцию в поле CreateBlendState. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060241"></a>

## ID3D11Device1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 4695 · prototype

```
ID3D11Device1Vtbl::HRESULT(STDMETHODCALLTYPE * CreateDepthStencilState)
```

Явное объявление · строки 4695–4695

```
4695 Объявляет указатель на функцию в поле CreateDepthStencilState. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060242"></a>

## ID3D11Device1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 4702 · prototype

```
ID3D11Device1Vtbl::HRESULT(STDMETHODCALLTYPE * CreateRasterizerState)
```

Явное объявление · строки 4702–4702

```
4702 Объявляет указатель на функцию в поле CreateRasterizerState. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060243"></a>

## ID3D11Device1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 4709 · prototype

```
ID3D11Device1Vtbl::HRESULT(STDMETHODCALLTYPE * CreateSamplerState)
```

Явное объявление · строки 4709–4709

```
4709 Объявляет указатель на функцию в поле CreateSamplerState. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060244"></a>

## ID3D11Device1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 4716 · prototype

```
ID3D11Device1Vtbl::HRESULT(STDMETHODCALLTYPE * CreateQuery)
```

Явное объявление · строки 4716–4716

```
4716 Объявляет указатель на функцию в поле CreateQuery. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060245"></a>

## ID3D11Device1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 4723 · prototype

```
ID3D11Device1Vtbl::HRESULT(STDMETHODCALLTYPE * CreatePredicate)
```

Явное объявление · строки 4723–4723

```
4723 Объявляет указатель на функцию в поле CreatePredicate. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060246"></a>

## ID3D11Device1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 4730 · prototype

```
ID3D11Device1Vtbl::HRESULT(STDMETHODCALLTYPE * CreateCounter)
```

Явное объявление · строки 4730–4730

```
4730 Объявляет указатель на функцию в поле CreateCounter. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060247"></a>

## ID3D11Device1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 4737 · prototype

```
ID3D11Device1Vtbl::HRESULT(STDMETHODCALLTYPE * CreateDeferredContext)
```

Явное объявление · строки 4737–4737

```
4737 Объявляет указатель на функцию в поле CreateDeferredContext. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060248"></a>

## ID3D11Device1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 4743 · prototype

```
ID3D11Device1Vtbl::HRESULT(STDMETHODCALLTYPE * OpenSharedResource)
```

Явное объявление · строки 4743–4743

```
4743 Объявляет указатель на функцию в поле OpenSharedResource. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060249"></a>

## ID3D11Device1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 4752 · prototype

```
ID3D11Device1Vtbl::HRESULT(STDMETHODCALLTYPE * CheckFormatSupport)
```

Явное объявление · строки 4752–4752

```
4752 Объявляет указатель на функцию в поле CheckFormatSupport. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060250"></a>

## ID3D11Device1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 4759 · prototype

```
ID3D11Device1Vtbl::HRESULT(STDMETHODCALLTYPE * CheckMultisampleQualityLevels)
```

Явное объявление · строки 4759–4759

```
4759 Объявляет указатель на функцию в поле CheckMultisampleQualityLevels. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060251"></a>

## ID3D11Device1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 4773 · prototype

```
ID3D11Device1Vtbl::HRESULT(STDMETHODCALLTYPE * CheckCounter)
```

Явное объявление · строки 4773–4773

```
4773 Объявляет указатель на функцию в поле CheckCounter. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060252"></a>

## ID3D11Device1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 4794 · prototype

```
ID3D11Device1Vtbl::HRESULT(STDMETHODCALLTYPE * CheckFeatureSupport)
```

Явное объявление · строки 4794–4794

```
4794 Объявляет указатель на функцию в поле CheckFeatureSupport. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060253"></a>

## ID3D11Device1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 4801 · prototype

```
ID3D11Device1Vtbl::HRESULT(STDMETHODCALLTYPE * GetPrivateData)
```

Явное объявление · строки 4801–4801

```
4801 Объявляет указатель на функцию в поле GetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060254"></a>

## ID3D11Device1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 4810 · prototype

```
ID3D11Device1Vtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateData)
```

Явное объявление · строки 4810–4810

```
4810 Объявляет указатель на функцию в поле SetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060255"></a>

## ID3D11Device1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 4819 · prototype

```
ID3D11Device1Vtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateDataInterface)
```

Явное объявление · строки 4819–4819

```
4819 Объявляет указатель на функцию в поле SetPrivateDataInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060256"></a>

## ID3D11Device1Vtbl::D3D_FEATURE_LEVEL

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 4826 · prototype

```
ID3D11Device1Vtbl::D3D_FEATURE_LEVEL(STDMETHODCALLTYPE * GetFeatureLevel)
```

Явное объявление · строки 4826–4826

```
4826 Объявляет указатель на функцию в поле GetFeatureLevel. Тип результата — D3D_FEATURE_LEVEL. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060257"></a>

## ID3D11Device1Vtbl::UINT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 4829 · prototype

```
ID3D11Device1Vtbl::UINT(STDMETHODCALLTYPE * GetCreationFlags)
```

Явное объявление · строки 4829–4829

```
4829 Объявляет указатель на функцию в поле GetCreationFlags. Тип результата — UINT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060258"></a>

## ID3D11Device1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 4832 · prototype

```
ID3D11Device1Vtbl::HRESULT(STDMETHODCALLTYPE * GetDeviceRemovedReason)
```

Явное объявление · строки 4832–4832

```
4832 Объявляет указатель на функцию в поле GetDeviceRemovedReason. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060259"></a>

## ID3D11Device1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 4840 · prototype

```
ID3D11Device1Vtbl::HRESULT(STDMETHODCALLTYPE * SetExceptionMode)
```

Явное объявление · строки 4840–4840

```
4840 Объявляет указатель на функцию в поле SetExceptionMode. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060260"></a>

## ID3D11Device1Vtbl::UINT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 4844 · prototype

```
ID3D11Device1Vtbl::UINT(STDMETHODCALLTYPE * GetExceptionMode)
```

Явное объявление · строки 4844–4844

```
4844 Объявляет указатель на функцию в поле GetExceptionMode. Тип результата — UINT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060261"></a>

## ID3D11Device1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 4852 · prototype

```
ID3D11Device1Vtbl::HRESULT(STDMETHODCALLTYPE * CreateDeferredContext1)
```

Явное объявление · строки 4852–4852

```
4852 Объявляет указатель на функцию в поле CreateDeferredContext1. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060262"></a>

## ID3D11Device1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 4858 · prototype

```
ID3D11Device1Vtbl::HRESULT(STDMETHODCALLTYPE * CreateBlendState1)
```

Явное объявление · строки 4858–4858

```
4858 Объявляет указатель на функцию в поле CreateBlendState1. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060263"></a>

## ID3D11Device1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 4865 · prototype

```
ID3D11Device1Vtbl::HRESULT(STDMETHODCALLTYPE * CreateRasterizerState1)
```

Явное объявление · строки 4865–4865

```
4865 Объявляет указатель на функцию в поле CreateRasterizerState1. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060264"></a>

## ID3D11Device1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 4872 · prototype

```
ID3D11Device1Vtbl::HRESULT(STDMETHODCALLTYPE * CreateDeviceContextState)
```

Явное объявление · строки 4872–4872

```
4872 Объявляет указатель на функцию в поле CreateDeviceContextState. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060265"></a>

## ID3D11Device1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 4885 · prototype

```
ID3D11Device1Vtbl::HRESULT(STDMETHODCALLTYPE * OpenSharedResource1)
```

Явное объявление · строки 4885–4885

```
4885 Объявляет указатель на функцию в поле OpenSharedResource1. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060266"></a>

## ID3D11Device1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 4894 · prototype

```
ID3D11Device1Vtbl::HRESULT(STDMETHODCALLTYPE * OpenSharedResourceByName)
```

Явное объявление · строки 4894–4894

```
4894 Объявляет указатель на функцию в поле OpenSharedResourceByName. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060267"></a>

## EndEvent

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 5100 · prototype

```
INT STDMETHODCALLTYPE EndEvent(void)
```

Явное объявление · строки 5100–5100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060268"></a>

## SetMarker

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 5102 · prototype

```
void STDMETHODCALLTYPE SetMarker(_In_ LPCWSTR Name)
```

Явное объявление · строки 5102–5102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060269"></a>

## GetStatus

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 5106 · prototype

```
BOOL STDMETHODCALLTYPE GetStatus(void)
```

Явное объявление · строки 5106–5106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060270"></a>

## ID3DUserDefinedAnnotationVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 5117 · prototype

```
BEGIN_INTERFACE ID3DUserDefinedAnnotationVtbl::HRESULT(STDMETHODCALLTYPE * QueryInterface)
```

Явное объявление · строки 5117–5117

```
5117 Объявляет указатель на функцию в поле QueryInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060271"></a>

## ID3DUserDefinedAnnotationVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 5123 · prototype

```
ID3DUserDefinedAnnotationVtbl::ULONG(STDMETHODCALLTYPE * AddRef)
```

Явное объявление · строки 5123–5123

```
5123 Объявляет указатель на функцию в поле AddRef. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060272"></a>

## ID3DUserDefinedAnnotationVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 5126 · prototype

```
ID3DUserDefinedAnnotationVtbl::ULONG(STDMETHODCALLTYPE * Release)
```

Явное объявление · строки 5126–5126

```
5126 Объявляет указатель на функцию в поле Release. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060273"></a>

## ID3DUserDefinedAnnotationVtbl::INT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 5129 · prototype

```
ID3DUserDefinedAnnotationVtbl::INT(STDMETHODCALLTYPE * BeginEvent)
```

Явное объявление · строки 5129–5129

```
5129 Объявляет указатель на функцию в поле BeginEvent. Тип результата — INT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060274"></a>

## ID3DUserDefinedAnnotationVtbl::INT

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 5134 · prototype

```
ID3DUserDefinedAnnotationVtbl::INT(STDMETHODCALLTYPE * EndEvent)
```

Явное объявление · строки 5134–5134

```
5134 Объявляет указатель на функцию в поле EndEvent. Тип результата — INT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060275"></a>

## ID3DUserDefinedAnnotationVtbl::BOOL

Source/ThirdParty/Windows/DirectX/include/D3D11_1.h, строка 5142 · prototype

```
ID3DUserDefinedAnnotationVtbl::BOOL(STDMETHODCALLTYPE * GetStatus)
```

Явное объявление · строки 5142–5142

```
5142 Объявляет указатель на функцию в поле GetStatus. Тип результата — BOOL. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060276"></a>

## DECLARE_INTERFACE_

Source/ThirdParty/Windows/DirectX/include/D3DCSX.h, строка 75 · function

```
DECLARE_INTERFACE_(ID3DX11Scan,IUnknown)
```

AST с фрагментами · строки 75–123

```
78 Фрагмент с неоднозначным синтаксисом — STDMETHOD(QueryInterface)(THIS_ REFIID iid, LPVOID *ppv)
78 Операция — PURE
79 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ULONG, AddRef)(THIS)
79 Операция — PURE
80 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ULONG, Release)(THIS)
80 Операция — PURE
84 Фрагмент с неоднозначным синтаксисом — STDMETHOD(SetScanDirection)(THIS_ D3DX11_SCAN_DIRECTION Direction)
84 Операция — PURE
95 Фрагмент с неоднозначным синтаксисом — STDMETHOD(Scan)( THIS_ D3DX11_SCAN_DATA_TYPE ElementType, D3DX11_SCAN_OPCODE OpCode, UINT ElementScanSize, __in ID3D11UnorderedAccessView* pSrc, __in ID3D11UnorderedAccessView* pDst )
101 Операция — PURE
114 Фрагмент с неоднозначным синтаксисом — STDMETHOD(Multiscan)( THIS_ D3DX11_SCAN_DATA_TYPE ElementType, D3DX11_SCAN_OPCODE OpCode, UINT ElementScanSize, UINT ElementScanPitch, UINT ScanCount, __in ID3D11UnorderedAccessView* pSrc, __in ID3D11UnorderedAccessView* pDst )
122 Операция — PURE
```

<a id="sym-2060277"></a>

## D3DX11CreateScan

Source/ThirdParty/Windows/DirectX/include/D3DCSX.h, строка 133 · prototype

```
HRESULT WINAPI D3DX11CreateScan(__in ID3D11DeviceContext * pDeviceContext,UINT MaxElementScanSize,UINT MaxScanCount,__out ID3DX11Scan ** ppScan)
```

Комментарий исходника

```
=============================================================================
Creates a scan context
pDevice             the device context
MaxElementScanSize  maximum single scan size, in elements (FLOAT, UINT, or INT)
MaxScanCount        maximum number of scans in multiscan
ppScanContext       new scan context
=============================================================================
```

<a id="sym-2060278"></a>

## DECLARE_INTERFACE_

Source/ThirdParty/Windows/DirectX/include/D3DCSX.h, строка 151 · function

```
DECLARE_INTERFACE_(ID3DX11SegmentedScan,IUnknown)
```

AST с фрагментами · строки 151–181

```
154 Фрагмент с неоднозначным синтаксисом — STDMETHOD(QueryInterface)(THIS_ REFIID iid, LPVOID *ppv)
154 Операция — PURE
155 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ULONG, AddRef)(THIS)
155 Операция — PURE
156 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ULONG, Release)(THIS)
156 Операция — PURE
160 Фрагмент с неоднозначным синтаксисом — STDMETHOD(SetScanDirection)(THIS_ D3DX11_SCAN_DIRECTION Direction)
160 Операция — PURE
173 Фрагмент с неоднозначным синтаксисом — STDMETHOD(SegScan)( THIS_ D3DX11_SCAN_DATA_TYPE ElementType, D3DX11_SCAN_OPCODE OpCode, UINT ElementScanSize, __in_opt ID3D11UnorderedAccessView* pSrc, __in ID3D11UnorderedAccessView* pSrcElementFlags, __in ID3D11UnorderedAccessView* pDst )
180 Операция — PURE
```

<a id="sym-2060279"></a>

## D3DX11CreateSegmentedScan

Source/ThirdParty/Windows/DirectX/include/D3DCSX.h, строка 190 · prototype

```
HRESULT WINAPI D3DX11CreateSegmentedScan(__in ID3D11DeviceContext * pDeviceContext,UINT MaxElementScanSize,__out ID3DX11SegmentedScan ** ppScan)
```

Комментарий исходника

```
=============================================================================
Creates a segmented scan context
pDevice             the device context
MaxElementScanSize  maximum single scan size, in elements (FLOAT, UINT, or INT)
ppScanContext       new scan context
=============================================================================
```

<a id="sym-2060280"></a>

## DECLARE_INTERFACE_

Source/ThirdParty/Windows/DirectX/include/D3DCSX.h, строка 215 · function

```
DECLARE_INTERFACE_(ID3DX11FFT,IUnknown)
```

AST с фрагментами · строки 215–268

```
218 Фрагмент с неоднозначным синтаксисом — STDMETHOD(QueryInterface)(THIS_ REFIID iid, LPVOID *ppv)
218 Операция — PURE
219 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ULONG, AddRef)(THIS)
219 Операция — PURE
220 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ULONG, Release)(THIS)
220 Операция — PURE
225 Фрагмент с неоднозначным синтаксисом — STDMETHOD(SetForwardScale)(THIS_ FLOAT ForwardScale)
225 Операция — PURE
226 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(FLOAT, GetForwardScale)(THIS)
226 Операция — PURE
230 Фрагмент с неоднозначным синтаксисом — STDMETHOD(SetInverseScale)(THIS_ FLOAT InverseScale)
230 Операция — PURE
231 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(FLOAT, GetInverseScale)(THIS)
231 Операция — PURE
244 Объявляет — STDMETHOD(AttachBuffersAndPrecompute)( THIS_ __in_range(0,D3DX11_FFT_MAX_TEMP_BUFFERS) UINT NumTempBuffers, __in_ecount(NumTempBuffers)
246 Объявляет — ID3D11UnorderedAccessView*const* ppTempBuffers, __in_range(0,D3DX11_FFT_MAX_PRECOMPUTE_BUFFERS)
247 Объявляет — UINT NumPrecomputeBuffers, __in_ecount(NumPrecomputeBuffers)
248 Операция — ID3D11UnorderedAccessView*const* ppPrecomputeBufferSizes
261 Фрагмент с неоднозначным синтаксисом — STDMETHOD(ForwardTransform)( THIS_ __in const ID3D11UnorderedAccessView* pInputBuffer, __inout ID3D11UnorderedAccessView** ppOutputBuffer )
263 Операция — PURE
265 Фрагмент с неоднозначным синтаксисом — STDMETHOD(InverseTransform)( THIS_ __in const ID3D11UnorderedAccessView* pInputBuffer, __inout ID3D11UnorderedAccessView** ppOutputBuffer )
267 Операция — PURE
```

<a id="sym-2060281"></a>

## D3DX11CreateFFT

Source/ThirdParty/Windows/DirectX/include/D3DCSX.h, строка 345 · prototype

```
HRESULT WINAPI D3DX11CreateFFT(ID3D11DeviceContext * pDeviceContext,__in const D3DX11_FFT_DESC * pDesc,UINT Flags,__out D3DX11_FFT_BUFFER_INFO * pBufferInfo,__out ID3DX11FFT ** ppFFT)
```

Реализация для этой записи пока не установлена.

<a id="sym-2060282"></a>

## D3DX11CreateFFT1DReal

Source/ThirdParty/Windows/DirectX/include/D3DCSX.h, строка 353 · prototype

```
HRESULT WINAPI D3DX11CreateFFT1DReal(ID3D11DeviceContext * pDeviceContext,UINT X,UINT Flags,__out D3DX11_FFT_BUFFER_INFO * pBufferInfo,__out ID3DX11FFT ** ppFFT)
```

Реализация для этой записи пока не установлена.

<a id="sym-2060283"></a>

## D3DX11CreateFFT1DComplex

Source/ThirdParty/Windows/DirectX/include/D3DCSX.h, строка 360 · prototype

```
HRESULT WINAPI D3DX11CreateFFT1DComplex(ID3D11DeviceContext * pDeviceContext,UINT X,UINT Flags,__out D3DX11_FFT_BUFFER_INFO * pBufferInfo,__out ID3DX11FFT ** ppFFT)
```

Реализация для этой записи пока не установлена.

<a id="sym-2060284"></a>

## D3DX11CreateFFT2DReal

Source/ThirdParty/Windows/DirectX/include/D3DCSX.h, строка 367 · prototype

```
HRESULT WINAPI D3DX11CreateFFT2DReal(ID3D11DeviceContext * pDeviceContext,UINT X,UINT Y,UINT Flags,__out D3DX11_FFT_BUFFER_INFO * pBufferInfo,__out ID3DX11FFT ** ppFFT)
```

Реализация для этой записи пока не установлена.

<a id="sym-2060285"></a>

## D3DX11CreateFFT2DComplex

Source/ThirdParty/Windows/DirectX/include/D3DCSX.h, строка 375 · prototype

```
HRESULT WINAPI D3DX11CreateFFT2DComplex(ID3D11DeviceContext * pDeviceContext,UINT X,UINT Y,UINT Flags,__out D3DX11_FFT_BUFFER_INFO * pBufferInfo,__out ID3DX11FFT ** ppFFT)
```

Реализация для этой записи пока не установлена.

<a id="sym-2060286"></a>

## D3DX11CreateFFT3DReal

Source/ThirdParty/Windows/DirectX/include/D3DCSX.h, строка 383 · prototype

```
HRESULT WINAPI D3DX11CreateFFT3DReal(ID3D11DeviceContext * pDeviceContext,UINT X,UINT Y,UINT Z,UINT Flags,__out D3DX11_FFT_BUFFER_INFO * pBufferInfo,__out ID3DX11FFT ** ppFFT)
```

Реализация для этой записи пока не установлена.

<a id="sym-2060287"></a>

## D3DX11CreateFFT3DComplex

Source/ThirdParty/Windows/DirectX/include/D3DCSX.h, строка 392 · prototype

```
HRESULT WINAPI D3DX11CreateFFT3DComplex(ID3D11DeviceContext * pDeviceContext,UINT X,UINT Y,UINT Z,UINT Flags,__out D3DX11_FFT_BUFFER_INFO * pBufferInfo,__out ID3DX11FFT ** ppFFT)
```

Реализация для этой записи пока не установлена.

<a id="sym-2060288"></a>

## D3DX_Saturate_FLOAT

Source/ThirdParty/Windows/DirectX/include/D3DX_DXGIFormatConvert.inl, строка 234 · function

```
D3DX11INLINE FLOAT D3DX_Saturate_FLOAT(FLOAT _V)
```

AST · строки 234–237

```
236 Возвращает min(max(_V, 0), 1)
```

<a id="sym-2060289"></a>

## D3DX_IsNan

Source/ThirdParty/Windows/DirectX/include/D3DX_DXGIFormatConvert.inl, строка 238 · function

```
D3DX11INLINE bool D3DX_IsNan(FLOAT _V)
```

Результат определяет оператор != для левого операнда _V и правого операнда _V.

AST · строки 238–241

```
240 Возвращает _V != _V
```

<a id="sym-2060290"></a>

## D3DX_Truncate_FLOAT

Source/ThirdParty/Windows/DirectX/include/D3DX_DXGIFormatConvert.inl, строка 242 · function

```
D3DX11INLINE FLOAT D3DX_Truncate_FLOAT(FLOAT _V)
```

AST · строки 242–245

```
244 Возвращает _V >= 0 ? floor(_V) : ceil(_V)
```

<a id="sym-2060291"></a>

## D3DX_SRGB_to_FLOAT_inexact

Source/ThirdParty/Windows/DirectX/include/D3DX_DXGIFormatConvert.inl, строка 287 · function

```
D3DX11INLINE FLOAT D3DX_SRGB_to_FLOAT_inexact(hlsl_precise FLOAT val)
```

AST · строки 287–294

```
289 Если ( val < 0.04045f )
290   Обновляет val операцией /= с 12.92f
291 Иначе
292   Записывает в val значение pow((val + 0.055f)/1.055f,2.4f)
293 Возвращает val
```

<a id="sym-2060292"></a>

## D3DX_SRGB_to_FLOAT

Source/ThirdParty/Windows/DirectX/include/D3DX_DXGIFormatConvert.inl, строка 332 · function

```
D3DX11INLINE FLOAT D3DX_SRGB_to_FLOAT(UINT val)
```

AST · строки 332–339

```
334 Ветка препроцессора — #if HLSL_VERSION > 0
335   Возвращает asfloat(D3DX_SRGBTable[val])
336   Ветка препроцессора — #else
337     Возвращает *(FLOAT*)&D3DX_SRGBTable[val]
```

<a id="sym-2060293"></a>

## D3DX_FLOAT_to_SRGB

Source/ThirdParty/Windows/DirectX/include/D3DX_DXGIFormatConvert.inl, строка 341 · function

```
D3DX11INLINE FLOAT D3DX_FLOAT_to_SRGB(hlsl_precise FLOAT val)
```

AST · строки 341–348

```
343 Если ( val < 0.0031308f )
344   Обновляет val операцией *= с 12.92f
345 Иначе
346   Записывает в val значение 1.055f * pow(val,1.0f/2.4f) - 0.055f
347 Возвращает val
```

<a id="sym-2060294"></a>

## D3DX_SaturateSigned_FLOAT

Source/ThirdParty/Windows/DirectX/include/D3DX_DXGIFormatConvert.inl, строка 350 · function

```
D3DX11INLINE FLOAT D3DX_SaturateSigned_FLOAT(FLOAT _V)
```

AST · строки 350–358

```
352 Если (D3DX_IsNan(_V))
354   Возвращает 0
357 Возвращает min(max(_V, -1), 1)
```

<a id="sym-2060295"></a>

## D3DX_FLOAT_to_UINT

Source/ThirdParty/Windows/DirectX/include/D3DX_DXGIFormatConvert.inl, строка 360 · function

```
D3DX11INLINE UINT D3DX_FLOAT_to_UINT(FLOAT _V,FLOAT _Scale)
```

AST · строки 360–364

```
363 Возвращает (UINT)floor(_V * _Scale + 0.5f)
```

<a id="sym-2060296"></a>

## D3DX_INT_to_FLOAT

Source/ThirdParty/Windows/DirectX/include/D3DX_DXGIFormatConvert.inl, строка 366 · function

```
D3DX11INLINE FLOAT D3DX_INT_to_FLOAT(INT _V,FLOAT _Scale)
```

AST · строки 366–376

```
369 Объявляет — FLOAT Scaled = (FLOAT)_V / _Scale;
375 Возвращает max(Scaled, -1.0f)
```

<a id="sym-2060297"></a>

## D3DX_FLOAT_to_INT

Source/ThirdParty/Windows/DirectX/include/D3DX_DXGIFormatConvert.inl, строка 378 · function

```
D3DX11INLINE INT D3DX_FLOAT_to_INT(FLOAT _V,FLOAT _Scale)
```

AST · строки 378–382

```
381 Возвращает (INT)D3DX_Truncate_FLOAT(_V * _Scale + (_V >= 0 ? 0.5f : -0.5f))
```

<a id="sym-2060298"></a>

## D3DX_R10G10B10A2_UNORM_to_FLOAT4

Source/ThirdParty/Windows/DirectX/include/D3DX_DXGIFormatConvert.inl, строка 390 · function

```
D3DX11INLINE XMFLOAT4 D3DX_R10G10B10A2_UNORM_to_FLOAT4(UINT packedInput)
```

AST с фрагментами · строки 390–398

```
392 Объявляет — hlsl_precise XMFLOAT4 unpackedOutput;
393 Записывает в unpackedOutput.x значение (FLOAT) (packedInput & 0x000003ff) / 1023
394 Записывает в unpackedOutput.y значение (FLOAT)(((packedInput>>10) & 0x000003ff)) / 1023
395 Записывает в unpackedOutput.z значение (FLOAT)(((packedInput>>20) & 0x000003ff)) / 1023
396 Записывает в unpackedOutput.w значение (FLOAT)(((packedInput>>30) & 0x00000003)) / 3
397 Возвращает unpackedOutput
```

<a id="sym-2060299"></a>

## D3DX_FLOAT4_to_R10G10B10A2_UNORM

Source/ThirdParty/Windows/DirectX/include/D3DX_DXGIFormatConvert.inl, строка 400 · function

```
D3DX11INLINE UINT D3DX_FLOAT4_to_R10G10B10A2_UNORM(hlsl_precise XMFLOAT4 unpackedInput)
```

AST · строки 400–408

```
402 Объявляет — UINT packedOutput;
403 Записывает в packedOutput значение ( (D3DX_FLOAT_to_UINT(D3DX_Saturate_FLOAT(unpackedInput.x), 1023)) | (D3DX_FLOAT_to_UINT(D3DX_Saturate_FLOAT(unpackedInput.y), 1023)<<10) | (D3DX_FLOAT_to_UINT(D3DX_Saturate_FLOAT(unpackedInput.z), 1023)<<20) | (D3DX_FLOAT_to_UINT(D3DX_Saturate_FLOAT(unpackedInput.w), 3)<<30) )
407 Возвращает packedOutput
```

<a id="sym-2060300"></a>

## D3DX_R10G10B10A2_UINT_to_UINT4

Source/ThirdParty/Windows/DirectX/include/D3DX_DXGIFormatConvert.inl, строка 413 · function

```
D3DX11INLINE XMUINT4 D3DX_R10G10B10A2_UINT_to_UINT4(UINT packedInput)
```

AST · строки 413–421

```
415 Объявляет — XMUINT4 unpackedOutput;
416 Записывает в unpackedOutput.x значение packedInput & 0x000003ff
417 Записывает в unpackedOutput.y значение (packedInput>>10) & 0x000003ff
418 Записывает в unpackedOutput.z значение (packedInput>>20) & 0x000003ff
419 Записывает в unpackedOutput.w значение (packedInput>>30) & 0x00000003
420 Возвращает unpackedOutput
```

<a id="sym-2060301"></a>

## D3DX_UINT4_to_R10G10B10A2_UINT

Source/ThirdParty/Windows/DirectX/include/D3DX_DXGIFormatConvert.inl, строка 423 · function

```
D3DX11INLINE UINT D3DX_UINT4_to_R10G10B10A2_UINT(XMUINT4 unpackedInput)
```

AST · строки 423–435

```
425 Объявляет — UINT packedOutput;
426 Записывает в unpackedInput.x значение min(unpackedInput.x, 0x000003ff)
427 Записывает в unpackedInput.y значение min(unpackedInput.y, 0x000003ff)
428 Записывает в unpackedInput.z значение min(unpackedInput.z, 0x000003ff)
429 Записывает в unpackedInput.w значение min(unpackedInput.w, 0x00000003)
430 Записывает в packedOutput значение ( (unpackedInput.x) | ((unpackedInput.y)<<10) | ((unpackedInput.z)<<20) | ((unpackedInput.w)<<30) )
434 Возвращает packedOutput
```

<a id="sym-2060302"></a>

## D3DX_R8G8B8A8_UNORM_to_FLOAT4

Source/ThirdParty/Windows/DirectX/include/D3DX_DXGIFormatConvert.inl, строка 440 · function

```
D3DX11INLINE XMFLOAT4 D3DX_R8G8B8A8_UNORM_to_FLOAT4(UINT packedInput)
```

AST с фрагментами · строки 440–448

```
442 Объявляет — hlsl_precise XMFLOAT4 unpackedOutput;
443 Записывает в unpackedOutput.x значение (FLOAT) (packedInput & 0x000000ff) / 255
444 Записывает в unpackedOutput.y значение (FLOAT)(((packedInput>> 8) & 0x000000ff)) / 255
445 Записывает в unpackedOutput.z значение (FLOAT)(((packedInput>>16) & 0x000000ff)) / 255
446 Записывает в unpackedOutput.w значение (FLOAT) (packedInput>>24) / 255
447 Возвращает unpackedOutput
```

<a id="sym-2060303"></a>

## D3DX_FLOAT4_to_R8G8B8A8_UNORM

Source/ThirdParty/Windows/DirectX/include/D3DX_DXGIFormatConvert.inl, строка 450 · function

```
D3DX11INLINE UINT D3DX_FLOAT4_to_R8G8B8A8_UNORM(hlsl_precise XMFLOAT4 unpackedInput)
```

AST · строки 450–458

```
452 Объявляет — UINT packedOutput;
453 Записывает в packedOutput значение ( (D3DX_FLOAT_to_UINT(D3DX_Saturate_FLOAT(unpackedInput.x), 255)) | (D3DX_FLOAT_to_UINT(D3DX_Saturate_FLOAT(unpackedInput.y), 255)<< 8) | (D3DX_FLOAT_to_UINT(D3DX_Saturate_FLOAT(unpackedInput.z), 255)<<16) | (D3DX_FLOAT_to_UINT(D3DX_Saturate_FLOAT(unpackedInput.w), 255)<<24) )
457 Возвращает packedOutput
```

<a id="sym-2060304"></a>

## D3DX_R8G8B8A8_UNORM_SRGB_to_FLOAT4_inexact

Source/ThirdParty/Windows/DirectX/include/D3DX_DXGIFormatConvert.inl, строка 463 · function

```
D3DX11INLINE XMFLOAT4 D3DX_R8G8B8A8_UNORM_SRGB_to_FLOAT4_inexact(UINT packedInput)
```

AST с фрагментами · строки 463–471

```
465 Объявляет — hlsl_precise XMFLOAT4 unpackedOutput;
466 Записывает в unpackedOutput.x значение D3DX_SRGB_to_FLOAT_inexact(((FLOAT) (packedInput & 0x000000ff) )/255)
467 Записывает в unpackedOutput.y значение D3DX_SRGB_to_FLOAT_inexact(((FLOAT)(((packedInput>> 8) & 0x000000ff)))/255)
468 Записывает в unpackedOutput.z значение D3DX_SRGB_to_FLOAT_inexact(((FLOAT)(((packedInput>>16) & 0x000000ff)))/255)
469 Записывает в unpackedOutput.w значение (FLOAT)(packedInput>>24) / 255
470 Возвращает unpackedOutput
```

<a id="sym-2060305"></a>

## D3DX_R8G8B8A8_UNORM_SRGB_to_FLOAT4

Source/ThirdParty/Windows/DirectX/include/D3DX_DXGIFormatConvert.inl, строка 473 · function

```
D3DX11INLINE XMFLOAT4 D3DX_R8G8B8A8_UNORM_SRGB_to_FLOAT4(UINT packedInput)
```

AST с фрагментами · строки 473–481

```
475 Объявляет — hlsl_precise XMFLOAT4 unpackedOutput;
476 Записывает в unpackedOutput.x значение D3DX_SRGB_to_FLOAT( (packedInput & 0x000000ff) )
477 Записывает в unpackedOutput.y значение D3DX_SRGB_to_FLOAT((((packedInput>> 8) & 0x000000ff)))
478 Записывает в unpackedOutput.z значение D3DX_SRGB_to_FLOAT((((packedInput>>16) & 0x000000ff)))
479 Записывает в unpackedOutput.w значение (FLOAT)(packedInput>>24) / 255
480 Возвращает unpackedOutput
```

<a id="sym-2060306"></a>

## D3DX_FLOAT4_to_R8G8B8A8_UNORM_SRGB

Source/ThirdParty/Windows/DirectX/include/D3DX_DXGIFormatConvert.inl, строка 483 · function

```
D3DX11INLINE UINT D3DX_FLOAT4_to_R8G8B8A8_UNORM_SRGB(hlsl_precise XMFLOAT4 unpackedInput)
```

AST · строки 483–495

```
485 Объявляет — UINT packedOutput;
486 Записывает в unpackedInput.x значение D3DX_FLOAT_to_SRGB(D3DX_Saturate_FLOAT(unpackedInput.x))
487 Записывает в unpackedInput.y значение D3DX_FLOAT_to_SRGB(D3DX_Saturate_FLOAT(unpackedInput.y))
488 Записывает в unpackedInput.z значение D3DX_FLOAT_to_SRGB(D3DX_Saturate_FLOAT(unpackedInput.z))
489 Записывает в unpackedInput.w значение D3DX_Saturate_FLOAT(unpackedInput.w)
490 Записывает в packedOutput значение ( (D3DX_FLOAT_to_UINT(unpackedInput.x, 255)) | (D3DX_FLOAT_to_UINT(unpackedInput.y, 255)<< 8) | (D3DX_FLOAT_to_UINT(unpackedInput.z, 255)<<16) | (D3DX_FLOAT_to_UINT(unpackedInput.w, 255)<<24) )
494 Возвращает packedOutput
```

<a id="sym-2060307"></a>

## D3DX_R8G8B8A8_UINT_to_UINT4

Source/ThirdParty/Windows/DirectX/include/D3DX_DXGIFormatConvert.inl, строка 500 · function

```
D3DX11INLINE XMUINT4 D3DX_R8G8B8A8_UINT_to_UINT4(UINT packedInput)
```

AST · строки 500–508

```
502 Объявляет — XMUINT4 unpackedOutput;
503 Записывает в unpackedOutput.x значение packedInput & 0x000000ff
504 Записывает в unpackedOutput.y значение (packedInput>> 8) & 0x000000ff
505 Записывает в unpackedOutput.z значение (packedInput>>16) & 0x000000ff
506 Записывает в unpackedOutput.w значение packedInput>>24
507 Возвращает unpackedOutput
```

<a id="sym-2060308"></a>

## D3DX_UINT4_to_R8G8B8A8_UINT

Source/ThirdParty/Windows/DirectX/include/D3DX_DXGIFormatConvert.inl, строка 510 · function

```
D3DX11INLINE UINT D3DX_UINT4_to_R8G8B8A8_UINT(XMUINT4 unpackedInput)
```

AST · строки 510–522

```
512 Объявляет — UINT packedOutput;
513 Записывает в unpackedInput.x значение min(unpackedInput.x, 0x000000ff)
514 Записывает в unpackedInput.y значение min(unpackedInput.y, 0x000000ff)
515 Записывает в unpackedInput.z значение min(unpackedInput.z, 0x000000ff)
516 Записывает в unpackedInput.w значение min(unpackedInput.w, 0x000000ff)
517 Записывает в packedOutput значение ( unpackedInput.x | (unpackedInput.y<< 8) | (unpackedInput.z<<16) | (unpackedInput.w<<24) )
521 Возвращает packedOutput
```

<a id="sym-2060309"></a>

## D3DX_R8G8B8A8_SNORM_to_FLOAT4

Source/ThirdParty/Windows/DirectX/include/D3DX_DXGIFormatConvert.inl, строка 527 · function

```
D3DX11INLINE XMFLOAT4 D3DX_R8G8B8A8_SNORM_to_FLOAT4(UINT packedInput)
```

AST с фрагментами · строки 527–540

```
529 Объявляет — hlsl_precise XMFLOAT4 unpackedOutput;
530 Объявляет — XMINT4 signExtendedBits;
531 Записывает в signExtendedBits.x значение (INT)(packedInput << 24) >> 24
532 Записывает в signExtendedBits.y значение (INT)((packedInput << 16) & 0xff000000) >> 24
533 Записывает в signExtendedBits.z значение (INT)((packedInput << 8) & 0xff000000) >> 24
534 Записывает в signExtendedBits.w значение (INT)(packedInput & 0xff000000) >> 24
535 Записывает в unpackedOutput.x значение D3DX_INT_to_FLOAT(signExtendedBits.x, 127)
536 Записывает в unpackedOutput.y значение D3DX_INT_to_FLOAT(signExtendedBits.y, 127)
537 Записывает в unpackedOutput.z значение D3DX_INT_to_FLOAT(signExtendedBits.z, 127)
538 Записывает в unpackedOutput.w значение D3DX_INT_to_FLOAT(signExtendedBits.w, 127)
539 Возвращает unpackedOutput
```

<a id="sym-2060310"></a>

## D3DX_FLOAT4_to_R8G8B8A8_SNORM

Source/ThirdParty/Windows/DirectX/include/D3DX_DXGIFormatConvert.inl, строка 542 · function

```
D3DX11INLINE UINT D3DX_FLOAT4_to_R8G8B8A8_SNORM(hlsl_precise XMFLOAT4 unpackedInput)
```

AST · строки 542–550

```
544 Объявляет — UINT packedOutput;
545 Записывает в packedOutput значение ( (D3DX_FLOAT_to_INT(D3DX_SaturateSigned_FLOAT(unpackedInput.x), 127) & 0x000000ff) | ((D3DX_FLOAT_to_INT(D3DX_SaturateSigned_FLOAT(unpackedInput.y), 127) & 0x000000ff)<< 8) | ((D3DX_FLOAT_to_INT(D3DX_SaturateSigned_FLOAT(unpackedInput.z), 127) & 0x000000ff)<<16) | ((D3DX_FLOAT_to_INT(D3DX_SaturateSigned_FLOAT(unpackedInput.w), 127)) <<24) )
549 Возвращает packedOutput
```

<a id="sym-2060311"></a>

## D3DX_R8G8B8A8_SINT_to_INT4

Source/ThirdParty/Windows/DirectX/include/D3DX_DXGIFormatConvert.inl, строка 555 · function

```
D3DX11INLINE XMINT4 D3DX_R8G8B8A8_SINT_to_INT4(UINT packedInput)
```

AST · строки 555–563

```
557 Объявляет — XMINT4 unpackedOutput;
558 Записывает в unpackedOutput.x значение (INT)(packedInput << 24) >> 24
559 Записывает в unpackedOutput.y значение (INT)((packedInput << 16) & 0xff000000) >> 24
560 Записывает в unpackedOutput.z значение (INT)((packedInput << 8) & 0xff000000) >> 24
561 Записывает в unpackedOutput.w значение (INT)(packedInput & 0xff000000) >> 24
562 Возвращает unpackedOutput
```

<a id="sym-2060312"></a>

## D3DX_INT4_to_R8G8B8A8_SINT

Source/ThirdParty/Windows/DirectX/include/D3DX_DXGIFormatConvert.inl, строка 565 · function

```
D3DX11INLINE UINT D3DX_INT4_to_R8G8B8A8_SINT(XMINT4 unpackedInput)
```

AST · строки 565–577

```
567 Объявляет — UINT packedOutput;
568 Записывает в unpackedInput.x значение max(min(unpackedInput.x,127),-128)
569 Записывает в unpackedInput.y значение max(min(unpackedInput.y,127),-128)
570 Записывает в unpackedInput.z значение max(min(unpackedInput.z,127),-128)
571 Записывает в unpackedInput.w значение max(min(unpackedInput.w,127),-128)
572 Записывает в packedOutput значение ( (unpackedInput.x & 0x000000ff) | ((unpackedInput.y & 0x000000ff)<< 8) | ((unpackedInput.z & 0x000000ff)<<16) | (unpackedInput.w <<24) )
576 Возвращает packedOutput
```

<a id="sym-2060313"></a>

## D3DX_B8G8R8A8_UNORM_to_FLOAT4

Source/ThirdParty/Windows/DirectX/include/D3DX_DXGIFormatConvert.inl, строка 582 · function

```
D3DX11INLINE XMFLOAT4 D3DX_B8G8R8A8_UNORM_to_FLOAT4(UINT packedInput)
```

AST с фрагментами · строки 582–590

```
584 Объявляет — hlsl_precise XMFLOAT4 unpackedOutput;
585 Записывает в unpackedOutput.z значение (FLOAT) (packedInput & 0x000000ff) / 255
586 Записывает в unpackedOutput.y значение (FLOAT)(((packedInput>> 8) & 0x000000ff)) / 255
587 Записывает в unpackedOutput.x значение (FLOAT)(((packedInput>>16) & 0x000000ff)) / 255
588 Записывает в unpackedOutput.w значение (FLOAT) (packedInput>>24) / 255
589 Возвращает unpackedOutput
```

<a id="sym-2060314"></a>

## D3DX_FLOAT4_to_B8G8R8A8_UNORM

Source/ThirdParty/Windows/DirectX/include/D3DX_DXGIFormatConvert.inl, строка 592 · function

```
D3DX11INLINE UINT D3DX_FLOAT4_to_B8G8R8A8_UNORM(hlsl_precise XMFLOAT4 unpackedInput)
```

AST · строки 592–600

```
594 Объявляет — UINT packedOutput;
595 Записывает в packedOutput значение ( (D3DX_FLOAT_to_UINT(D3DX_Saturate_FLOAT(unpackedInput.z), 255)) | (D3DX_FLOAT_to_UINT(D3DX_Saturate_FLOAT(unpackedInput.y), 255)<< 8) | (D3DX_FLOAT_to_UINT(D3DX_Saturate_FLOAT(unpackedInput.x), 255)<<16) | (D3DX_FLOAT_to_UINT(D3DX_Saturate_FLOAT(unpackedInput.w), 255)<<24) )
599 Возвращает packedOutput
```

<a id="sym-2060315"></a>

## D3DX_B8G8R8A8_UNORM_SRGB_to_FLOAT4_inexact

Source/ThirdParty/Windows/DirectX/include/D3DX_DXGIFormatConvert.inl, строка 605 · function

```
D3DX11INLINE XMFLOAT4 D3DX_B8G8R8A8_UNORM_SRGB_to_FLOAT4_inexact(UINT packedInput)
```

AST с фрагментами · строки 605–613

```
607 Объявляет — hlsl_precise XMFLOAT4 unpackedOutput;
608 Записывает в unpackedOutput.z значение D3DX_SRGB_to_FLOAT_inexact(((FLOAT) (packedInput & 0x000000ff) )/255)
609 Записывает в unpackedOutput.y значение D3DX_SRGB_to_FLOAT_inexact(((FLOAT)(((packedInput>> 8) & 0x000000ff)))/255)
610 Записывает в unpackedOutput.x значение D3DX_SRGB_to_FLOAT_inexact(((FLOAT)(((packedInput>>16) & 0x000000ff)))/255)
611 Записывает в unpackedOutput.w значение (FLOAT)(packedInput>>24) / 255
612 Возвращает unpackedOutput
```

<a id="sym-2060316"></a>

## D3DX_B8G8R8A8_UNORM_SRGB_to_FLOAT4

Source/ThirdParty/Windows/DirectX/include/D3DX_DXGIFormatConvert.inl, строка 615 · function

```
D3DX11INLINE XMFLOAT4 D3DX_B8G8R8A8_UNORM_SRGB_to_FLOAT4(UINT packedInput)
```

AST с фрагментами · строки 615–623

```
617 Объявляет — hlsl_precise XMFLOAT4 unpackedOutput;
618 Записывает в unpackedOutput.z значение D3DX_SRGB_to_FLOAT( (packedInput & 0x000000ff) )
619 Записывает в unpackedOutput.y значение D3DX_SRGB_to_FLOAT((((packedInput>> 8) & 0x000000ff)))
620 Записывает в unpackedOutput.x значение D3DX_SRGB_to_FLOAT((((packedInput>>16) & 0x000000ff)))
621 Записывает в unpackedOutput.w значение (FLOAT)(packedInput>>24) / 255
622 Возвращает unpackedOutput
```

<a id="sym-2060317"></a>

## D3DX_FLOAT4_to_B8G8R8A8_UNORM_SRGB

Source/ThirdParty/Windows/DirectX/include/D3DX_DXGIFormatConvert.inl, строка 625 · function

```
D3DX11INLINE UINT D3DX_FLOAT4_to_B8G8R8A8_UNORM_SRGB(hlsl_precise XMFLOAT4 unpackedInput)
```

AST · строки 625–637

```
627 Объявляет — UINT packedOutput;
628 Записывает в unpackedInput.z значение D3DX_FLOAT_to_SRGB(D3DX_Saturate_FLOAT(unpackedInput.z))
629 Записывает в unpackedInput.y значение D3DX_FLOAT_to_SRGB(D3DX_Saturate_FLOAT(unpackedInput.y))
630 Записывает в unpackedInput.x значение D3DX_FLOAT_to_SRGB(D3DX_Saturate_FLOAT(unpackedInput.x))
631 Записывает в unpackedInput.w значение D3DX_Saturate_FLOAT(unpackedInput.w)
632 Записывает в packedOutput значение ( (D3DX_FLOAT_to_UINT(unpackedInput.z, 255)) | (D3DX_FLOAT_to_UINT(unpackedInput.y, 255)<< 8) | (D3DX_FLOAT_to_UINT(unpackedInput.x, 255)<<16) | (D3DX_FLOAT_to_UINT(unpackedInput.w, 255)<<24) )
636 Возвращает packedOutput
```

<a id="sym-2060318"></a>

## D3DX_B8G8R8X8_UNORM_to_FLOAT3

Source/ThirdParty/Windows/DirectX/include/D3DX_DXGIFormatConvert.inl, строка 642 · function

```
D3DX11INLINE XMFLOAT3 D3DX_B8G8R8X8_UNORM_to_FLOAT3(UINT packedInput)
```

AST с фрагментами · строки 642–649

```
644 Объявляет — hlsl_precise XMFLOAT3 unpackedOutput;
645 Записывает в unpackedOutput.z значение (FLOAT) (packedInput & 0x000000ff) / 255
646 Записывает в unpackedOutput.y значение (FLOAT)(((packedInput>> 8) & 0x000000ff)) / 255
647 Записывает в unpackedOutput.x значение (FLOAT)(((packedInput>>16) & 0x000000ff)) / 255
648 Возвращает unpackedOutput
```

<a id="sym-2060319"></a>

## D3DX_FLOAT3_to_B8G8R8X8_UNORM

Source/ThirdParty/Windows/DirectX/include/D3DX_DXGIFormatConvert.inl, строка 651 · function

```
D3DX11INLINE UINT D3DX_FLOAT3_to_B8G8R8X8_UNORM(hlsl_precise XMFLOAT3 unpackedInput)
```

AST · строки 651–658

```
653 Объявляет — UINT packedOutput;
654 Записывает в packedOutput значение ( (D3DX_FLOAT_to_UINT(D3DX_Saturate_FLOAT(unpackedInput.z), 255)) | (D3DX_FLOAT_to_UINT(D3DX_Saturate_FLOAT(unpackedInput.y), 255)<< 8) | (D3DX_FLOAT_to_UINT(D3DX_Saturate_FLOAT(unpackedInput.x), 255)<<16) )
657 Возвращает packedOutput
```

<a id="sym-2060320"></a>

## D3DX_B8G8R8X8_UNORM_SRGB_to_FLOAT3_inexact

Source/ThirdParty/Windows/DirectX/include/D3DX_DXGIFormatConvert.inl, строка 663 · function

```
D3DX11INLINE XMFLOAT3 D3DX_B8G8R8X8_UNORM_SRGB_to_FLOAT3_inexact(UINT packedInput)
```

AST с фрагментами · строки 663–670

```
665 Объявляет — hlsl_precise XMFLOAT3 unpackedOutput;
666 Записывает в unpackedOutput.z значение D3DX_SRGB_to_FLOAT_inexact(((FLOAT) (packedInput & 0x000000ff) )/255)
667 Записывает в unpackedOutput.y значение D3DX_SRGB_to_FLOAT_inexact(((FLOAT)(((packedInput>> 8) & 0x000000ff)))/255)
668 Записывает в unpackedOutput.x значение D3DX_SRGB_to_FLOAT_inexact(((FLOAT)(((packedInput>>16) & 0x000000ff)))/255)
669 Возвращает unpackedOutput
```

<a id="sym-2060321"></a>

## D3DX_B8G8R8X8_UNORM_SRGB_to_FLOAT3

Source/ThirdParty/Windows/DirectX/include/D3DX_DXGIFormatConvert.inl, строка 672 · function

```
D3DX11INLINE XMFLOAT3 D3DX_B8G8R8X8_UNORM_SRGB_to_FLOAT3(UINT packedInput)
```

AST с фрагментами · строки 672–679

```
674 Объявляет — hlsl_precise XMFLOAT3 unpackedOutput;
675 Записывает в unpackedOutput.z значение D3DX_SRGB_to_FLOAT( (packedInput & 0x000000ff) )
676 Записывает в unpackedOutput.y значение D3DX_SRGB_to_FLOAT((((packedInput>> 8) & 0x000000ff)))
677 Записывает в unpackedOutput.x значение D3DX_SRGB_to_FLOAT((((packedInput>>16) & 0x000000ff)))
678 Возвращает unpackedOutput
```

<a id="sym-2060322"></a>

## D3DX_FLOAT3_to_B8G8R8X8_UNORM_SRGB

Source/ThirdParty/Windows/DirectX/include/D3DX_DXGIFormatConvert.inl, строка 681 · function

```
D3DX11INLINE UINT D3DX_FLOAT3_to_B8G8R8X8_UNORM_SRGB(hlsl_precise XMFLOAT3 unpackedInput)
```

AST · строки 681–691

```
683 Объявляет — UINT packedOutput;
684 Записывает в unpackedInput.z значение D3DX_FLOAT_to_SRGB(D3DX_Saturate_FLOAT(unpackedInput.z))
685 Записывает в unpackedInput.y значение D3DX_FLOAT_to_SRGB(D3DX_Saturate_FLOAT(unpackedInput.y))
686 Записывает в unpackedInput.x значение D3DX_FLOAT_to_SRGB(D3DX_Saturate_FLOAT(unpackedInput.x))
687 Записывает в packedOutput значение ( (D3DX_FLOAT_to_UINT(unpackedInput.z, 255)) | (D3DX_FLOAT_to_UINT(unpackedInput.y, 255)<< 8) | (D3DX_FLOAT_to_UINT(unpackedInput.x, 255)<<16) )
690 Возвращает packedOutput
```

<a id="sym-2060323"></a>

## D3DX_R16G16_FLOAT_to_FLOAT2

Source/ThirdParty/Windows/DirectX/include/D3DX_DXGIFormatConvert.inl, строка 699 · function

```
D3DX11INLINE XMFLOAT2 D3DX_R16G16_FLOAT_to_FLOAT2(UINT packedInput)
```

AST с фрагментами · строки 699–705

```
701 Объявляет — hlsl_precise XMFLOAT2 unpackedOutput;
702 Записывает в unpackedOutput.x значение f16tof32(packedInput&0x0000ffff)
703 Записывает в unpackedOutput.y значение f16tof32(packedInput>>16)
704 Возвращает unpackedOutput
```

<a id="sym-2060324"></a>

## D3DX_FLOAT2_to_R16G16_FLOAT

Source/ThirdParty/Windows/DirectX/include/D3DX_DXGIFormatConvert.inl, строка 707 · function

```
D3DX11INLINE UINT D3DX_FLOAT2_to_R16G16_FLOAT(hlsl_precise XMFLOAT2 unpackedInput)
```

AST · строки 707–713

```
709 Объявляет — UINT packedOutput;
710 Записывает в packedOutput значение asuint(f32tof16(unpackedInput.x)) | (asuint(f32tof16(unpackedInput.y)) << 16)
712 Возвращает packedOutput
```

<a id="sym-2060325"></a>

## D3DX_R16G16_UNORM_to_FLOAT2

Source/ThirdParty/Windows/DirectX/include/D3DX_DXGIFormatConvert.inl, строка 720 · function

```
D3DX11INLINE XMFLOAT2 D3DX_R16G16_UNORM_to_FLOAT2(UINT packedInput)
```

AST с фрагментами · строки 720–726

```
722 Объявляет — hlsl_precise XMFLOAT2 unpackedOutput;
723 Записывает в unpackedOutput.x значение (FLOAT) (packedInput & 0x0000ffff) / 65535
724 Записывает в unpackedOutput.y значение (FLOAT) (packedInput>>16) / 65535
725 Возвращает unpackedOutput
```

<a id="sym-2060326"></a>

## D3DX_FLOAT2_to_R16G16_UNORM

Source/ThirdParty/Windows/DirectX/include/D3DX_DXGIFormatConvert.inl, строка 728 · function

```
D3DX11INLINE UINT D3DX_FLOAT2_to_R16G16_UNORM(hlsl_precise XMFLOAT2 unpackedInput)
```

AST · строки 728–734

```
730 Объявляет — UINT packedOutput;
731 Записывает в packedOutput значение ( (D3DX_FLOAT_to_UINT(D3DX_Saturate_FLOAT(unpackedInput.x), 65535)) | (D3DX_FLOAT_to_UINT(D3DX_Saturate_FLOAT(unpackedInput.y), 65535)<< 16) )
733 Возвращает packedOutput
```

<a id="sym-2060327"></a>

## D3DX_R16G16_UINT_to_UINT2

Source/ThirdParty/Windows/DirectX/include/D3DX_DXGIFormatConvert.inl, строка 739 · function

```
D3DX11INLINE XMUINT2 D3DX_R16G16_UINT_to_UINT2(UINT packedInput)
```

AST · строки 739–745

```
741 Объявляет — XMUINT2 unpackedOutput;
742 Записывает в unpackedOutput.x значение packedInput & 0x0000ffff
743 Записывает в unpackedOutput.y значение packedInput>>16
744 Возвращает unpackedOutput
```

<a id="sym-2060328"></a>

## D3DX_UINT2_to_R16G16_UINT

Source/ThirdParty/Windows/DirectX/include/D3DX_DXGIFormatConvert.inl, строка 747 · function

```
D3DX11INLINE UINT D3DX_UINT2_to_R16G16_UINT(XMUINT2 unpackedInput)
```

AST · строки 747–755

```
749 Объявляет — UINT packedOutput;
750 Записывает в unpackedInput.x значение min(unpackedInput.x,0x0000ffff)
751 Записывает в unpackedInput.y значение min(unpackedInput.y,0x0000ffff)
752 Записывает в packedOutput значение ( unpackedInput.x | (unpackedInput.y<<16) )
754 Возвращает packedOutput
```

<a id="sym-2060329"></a>

## D3DX_R16G16_SNORM_to_FLOAT2

Source/ThirdParty/Windows/DirectX/include/D3DX_DXGIFormatConvert.inl, строка 760 · function

```
D3DX11INLINE XMFLOAT2 D3DX_R16G16_SNORM_to_FLOAT2(UINT packedInput)
```

AST с фрагментами · строки 760–769

```
762 Объявляет — hlsl_precise XMFLOAT2 unpackedOutput;
763 Объявляет — XMINT2 signExtendedBits;
764 Записывает в signExtendedBits.x значение (INT)(packedInput << 16) >> 16
765 Записывает в signExtendedBits.y значение (INT)(packedInput & 0xffff0000) >> 16
766 Записывает в unpackedOutput.x значение D3DX_INT_to_FLOAT(signExtendedBits.x, 32767)
767 Записывает в unpackedOutput.y значение D3DX_INT_to_FLOAT(signExtendedBits.y, 32767)
768 Возвращает unpackedOutput
```

<a id="sym-2060330"></a>

## D3DX_FLOAT2_to_R16G16_SNORM

Source/ThirdParty/Windows/DirectX/include/D3DX_DXGIFormatConvert.inl, строка 771 · function

```
D3DX11INLINE UINT D3DX_FLOAT2_to_R16G16_SNORM(hlsl_precise XMFLOAT2 unpackedInput)
```

AST · строки 771–777

```
773 Объявляет — UINT packedOutput;
774 Записывает в packedOutput значение ( (D3DX_FLOAT_to_INT(D3DX_SaturateSigned_FLOAT(unpackedInput.x), 32767) & 0x0000ffff) | (D3DX_FLOAT_to_INT(D3DX_SaturateSigned_FLOAT(unpackedInput.y), 32767) <<16) )
776 Возвращает packedOutput
```

<a id="sym-2060331"></a>

## D3DX_R16G16_SINT_to_INT2

Source/ThirdParty/Windows/DirectX/include/D3DX_DXGIFormatConvert.inl, строка 782 · function

```
D3DX11INLINE XMINT2 D3DX_R16G16_SINT_to_INT2(UINT packedInput)
```

AST · строки 782–788

```
784 Объявляет — XMINT2 unpackedOutput;
785 Записывает в unpackedOutput.x значение (INT)(packedInput << 16) >> 16
786 Записывает в unpackedOutput.y значение (INT)(packedInput & 0xffff0000) >> 16
787 Возвращает unpackedOutput
```

<a id="sym-2060332"></a>

## D3DX_INT2_to_R16G16_SINT

Source/ThirdParty/Windows/DirectX/include/D3DX_DXGIFormatConvert.inl, строка 790 · function

```
D3DX11INLINE UINT D3DX_INT2_to_R16G16_SINT(XMINT2 unpackedInput)
```

AST · строки 790–798

```
792 Объявляет — UINT packedOutput;
793 Записывает в unpackedInput.x значение max(min(unpackedInput.x,32767),-32768)
794 Записывает в unpackedInput.y значение max(min(unpackedInput.y,32767),-32768)
795 Записывает в packedOutput значение ( (unpackedInput.x & 0x0000ffff) | (unpackedInput.y <<16) )
797 Возвращает packedOutput
```

<a id="sym-2060333"></a>

## D3DReadFileToBlob

Source/ThirdParty/Windows/DirectX/include/D3Dcompiler.h, строка 57 · prototype

```
HRESULT WINAPI D3DReadFileToBlob(_In_ LPCWSTR pFileName,_Out_ ID3DBlob ** ppContents)
```

Реализация для этой записи пока не установлена.

<a id="sym-2060334"></a>

## D3DWriteBlobToFile

Source/ThirdParty/Windows/DirectX/include/D3Dcompiler.h, строка 67 · prototype

```
HRESULT WINAPI D3DWriteBlobToFile(_In_ ID3DBlob * pBlob,_In_ LPCWSTR pFileName,_In_ BOOL bOverwrite)
```

Реализация для этой записи пока не установлена.

<a id="sym-2060335"></a>

## _In_reads_bytes_

Source/ThirdParty/Windows/DirectX/include/D3Dcompiler.h, строка 216 · prototype

```
HRESULT WINAPI D3DCompile (LPCVOID pSrcData,_In_ SIZE_T SrcDataSize,_In_opt_ LPCSTR pSourceName,_In_reads_opt_ (_Inexpressible_ (pDefines->Name!=NULL))CONST D3D_SHADER_MACRO * pDefines,_In_opt_ ID3DInclude * pInclude,_In_opt_ LPCSTR pEntrypoint,_In_ LPCSTR pTarget,_In_ UINT Flags1,_In_ UINT Flags2,_Out_ ID3DBlob ** ppCode,_Always_ (_Outptr_opt_result_maybenull_)ID3DBlob ** ppErrorMsgs) _In_reads_bytes_(SrcDataSize)
```

[Одноимённые определения макроса](macros.md#macro-2066)

<a id="sym-2060336"></a>

## _In_reads_bytes_

Source/ThirdParty/Windows/DirectX/include/D3Dcompiler.h, строка 246 · prototype

```
HRESULT WINAPI D3DCompile2 (LPCVOID pSrcData,_In_ SIZE_T SrcDataSize,_In_opt_ LPCSTR pSourceName,_In_reads_opt_ (_Inexpressible_ (pDefines->Name!=NULL))CONST D3D_SHADER_MACRO * pDefines,_In_opt_ ID3DInclude * pInclude,_In_ LPCSTR pEntrypoint,_In_ LPCSTR pTarget,_In_ UINT Flags1,_In_ UINT Flags2,_In_ UINT SecondaryDataFlags,_In_reads_bytes_opt_ (SecondaryDataSize)LPCVOID pSecondaryData,_In_ SIZE_T SecondaryDataSize,_Out_ ID3DBlob ** ppCode,_Always_ (_Outptr_opt_result_maybenull_)ID3DBlob ** ppErrorMsgs) _In_reads_bytes_(SrcDataSize)
```

[Одноимённые определения макроса](macros.md#macro-2066)

<a id="sym-2060337"></a>

## D3DPreprocess

Source/ThirdParty/Windows/DirectX/include/D3Dcompiler.h, строка 280 · prototype

```
HRESULT WINAPI D3DPreprocess(_In_reads_bytes_ (SrcDataSize)LPCVOID pSrcData,_In_ SIZE_T SrcDataSize,_In_opt_ LPCSTR pSourceName,_In_opt_ CONST D3D_SHADER_MACRO * pDefines,_In_opt_ ID3DInclude * pInclude,_Out_ ID3DBlob ** ppCodeText,_Always_ (_Outptr_opt_result_maybenull_)ID3DBlob ** ppErrorMsgs)
```

Реализация для этой записи пока не установлена.

<a id="sym-2060338"></a>

## D3DGetDebugInfo

Source/ThirdParty/Windows/DirectX/include/D3Dcompiler.h, строка 305 · prototype

```
HRESULT WINAPI D3DGetDebugInfo(_In_reads_bytes_ (SrcDataSize)LPCVOID pSrcData,_In_ SIZE_T SrcDataSize,_Out_ ID3DBlob ** ppDebugInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-2060339"></a>

## D3DReflect

Source/ThirdParty/Windows/DirectX/include/D3Dcompiler.h, строка 317 · prototype

```
HRESULT WINAPI D3DReflect(_In_reads_bytes_ (SrcDataSize)LPCVOID pSrcData,_In_ SIZE_T SrcDataSize,_In_ REFIID pInterface,_Out_ void ** ppReflector)
```

Реализация для этой записи пока не установлена.

<a id="sym-2060340"></a>

## D3DReflectLibrary

Source/ThirdParty/Windows/DirectX/include/D3Dcompiler.h, строка 330 · prototype

```
HRESULT WINAPI D3DReflectLibrary(__in_bcount (SrcDataSize)LPCVOID pSrcData,__in SIZE_T SrcDataSize,__in REFIID riid,__out LPVOID * ppReflector)
```

Реализация для этой записи пока не установлена.

<a id="sym-2060341"></a>

## D3DDisassemble

Source/ThirdParty/Windows/DirectX/include/D3Dcompiler.h, строка 351 · prototype

```
HRESULT WINAPI D3DDisassemble(_In_reads_bytes_ (SrcDataSize)LPCVOID pSrcData,_In_ SIZE_T SrcDataSize,_In_ UINT Flags,_In_opt_ LPCSTR szComments,_Out_ ID3DBlob ** ppDisassembly)
```

Реализация для этой записи пока не установлена.

<a id="sym-2060342"></a>

## D3DDisassembleRegion

Source/ThirdParty/Windows/DirectX/include/D3Dcompiler.h, строка 365 · prototype

```
HRESULT WINAPI D3DDisassembleRegion(_In_reads_bytes_ (SrcDataSize)LPCVOID pSrcData,_In_ SIZE_T SrcDataSize,_In_ UINT Flags,_In_opt_ LPCSTR szComments,_In_ SIZE_T StartByteOffset,_In_ SIZE_T NumInsts,_Out_opt_ SIZE_T * pFinishByteOffset,_Out_ ID3DBlob ** ppDisassembly)
```

Реализация для этой записи пока не установлена.

<a id="sym-2060343"></a>

## D3DCreateLinker

Source/ThirdParty/Windows/DirectX/include/D3Dcompiler.h, строка 378 · prototype

```
HRESULT WINAPI D3DCreateLinker(__out interface ID3D11Linker ** ppLinker)
```

Реализация для этой записи пока не установлена.

<a id="sym-2060344"></a>

## D3DLoadModule

Source/ThirdParty/Windows/DirectX/include/D3Dcompiler.h, строка 381 · prototype

```
HRESULT WINAPI D3DLoadModule(_In_ LPCVOID pSrcData,_In_ SIZE_T cbSrcDataSize,_Out_ interface ID3D11Module ** ppModule)
```

Реализация для этой записи пока не установлена.

<a id="sym-2060345"></a>

## D3DCreateFunctionLinkingGraph

Source/ThirdParty/Windows/DirectX/include/D3Dcompiler.h, строка 386 · prototype

```
HRESULT WINAPI D3DCreateFunctionLinkingGraph(_In_ UINT uFlags,_Out_ interface ID3D11FunctionLinkingGraph ** ppFunctionLinkingGraph)
```

Реализация для этой записи пока не установлена.

<a id="sym-2060346"></a>

## D3DGetTraceInstructionOffsets

Source/ThirdParty/Windows/DirectX/include/D3Dcompiler.h, строка 400 · prototype

```
HRESULT WINAPI D3DGetTraceInstructionOffsets(_In_reads_bytes_ (SrcDataSize)LPCVOID pSrcData,_In_ SIZE_T SrcDataSize,_In_ UINT Flags,_In_ SIZE_T StartInstIndex,_In_ SIZE_T NumInsts,_Out_writes_to_opt_ (NumInsts,min (NumInsts,* pTotalInsts))SIZE_T * pOffsets,_Out_opt_ SIZE_T * pTotalInsts)
```

Реализация для этой записи пока не установлена.

<a id="sym-2060347"></a>

## D3DGetInputSignatureBlob

Source/ThirdParty/Windows/DirectX/include/D3Dcompiler.h, строка 415 · prototype

```
HRESULT WINAPI D3DGetInputSignatureBlob(_In_reads_bytes_ (SrcDataSize)LPCVOID pSrcData,_In_ SIZE_T SrcDataSize,_Out_ ID3DBlob ** ppSignatureBlob)
```

Реализация для этой записи пока не установлена.

<a id="sym-2060348"></a>

## D3DGetOutputSignatureBlob

Source/ThirdParty/Windows/DirectX/include/D3Dcompiler.h, строка 426 · prototype

```
HRESULT WINAPI D3DGetOutputSignatureBlob(_In_reads_bytes_ (SrcDataSize)LPCVOID pSrcData,_In_ SIZE_T SrcDataSize,_Out_ ID3DBlob ** ppSignatureBlob)
```

Реализация для этой записи пока не установлена.

<a id="sym-2060349"></a>

## D3DGetInputAndOutputSignatureBlob

Source/ThirdParty/Windows/DirectX/include/D3Dcompiler.h, строка 437 · prototype

```
HRESULT WINAPI D3DGetInputAndOutputSignatureBlob(_In_reads_bytes_ (SrcDataSize)LPCVOID pSrcData,_In_ SIZE_T SrcDataSize,_Out_ ID3DBlob ** ppSignatureBlob)
```

Реализация для этой записи пока не установлена.

<a id="sym-2060350"></a>

## D3DStripShader

Source/ThirdParty/Windows/DirectX/include/D3Dcompiler.h, строка 458 · prototype

```
HRESULT WINAPI D3DStripShader(_In_reads_bytes_ (BytecodeLength)LPCVOID pShaderBytecode,_In_ SIZE_T BytecodeLength,_In_ UINT uStripFlags,_Out_ ID3DBlob ** ppStrippedBlob)
```

Реализация для этой записи пока не установлена.

<a id="sym-2060351"></a>

## D3DGetBlobPart

Source/ThirdParty/Windows/DirectX/include/D3Dcompiler.h, строка 494 · prototype

```
HRESULT WINAPI D3DGetBlobPart(_In_reads_bytes_ (SrcDataSize)LPCVOID pSrcData,_In_ SIZE_T SrcDataSize,_In_ D3D_BLOB_PART Part,_In_ UINT Flags,_Out_ ID3DBlob ** ppPart)
```

Реализация для этой записи пока не установлена.

<a id="sym-2060352"></a>

## D3DSetBlobPart

Source/ThirdParty/Windows/DirectX/include/D3Dcompiler.h, строка 507 · prototype

```
HRESULT WINAPI D3DSetBlobPart(_In_reads_bytes_ (SrcDataSize)LPCVOID pSrcData,_In_ SIZE_T SrcDataSize,_In_ D3D_BLOB_PART Part,_In_ UINT Flags,_In_reads_bytes_ (PartSize)LPCVOID pPart,_In_ SIZE_T PartSize,_Out_ ID3DBlob ** ppNewShader)
```

Реализация для этой записи пока не установлена.

<a id="sym-2060353"></a>

## D3DCreateBlob

Source/ThirdParty/Windows/DirectX/include/D3Dcompiler.h, строка 522 · prototype

```
HRESULT WINAPI D3DCreateBlob(_In_ SIZE_T Size,_Out_ ID3DBlob ** ppBlob)
```

Реализация для этой записи пока не установлена.

<a id="sym-2060354"></a>

## D3DCompressShaders

Source/ThirdParty/Windows/DirectX/include/D3Dcompiler.h, строка 540 · prototype

```
HRESULT WINAPI D3DCompressShaders(_In_ UINT uNumShaders,_In_reads_ (uNumShaders)D3D_SHADER_DATA * pShaderData,_In_ UINT uFlags,_Out_ ID3DBlob ** ppCompressedData)
```

Реализация для этой записи пока не установлена.

<a id="sym-2060355"></a>

## D3DDecompressShaders

Source/ThirdParty/Windows/DirectX/include/D3Dcompiler.h, строка 552 · prototype

```
HRESULT WINAPI D3DDecompressShaders(_In_reads_bytes_ (SrcDataSize)LPCVOID pSrcData,_In_ SIZE_T SrcDataSize,_In_ UINT uNumShaders,_In_ UINT uStartIndex,_In_reads_opt_ (uNumShaders)UINT * pIndices,_In_ UINT uFlags,_Out_writes_ (uNumShaders)ID3DBlob ** ppShaders,_Out_opt_ UINT * pTotalShaders)
```

Реализация для этой записи пока не установлена.

<a id="sym-2060356"></a>

## D3DDisassemble10Effect

Source/ThirdParty/Windows/DirectX/include/D3Dcompiler.h, строка 576 · prototype

```
HRESULT WINAPI D3DDisassemble10Effect(_In_ interface ID3D10Effect * pEffect,_In_ UINT Flags,_Out_ ID3DBlob ** ppDisassembly)
```

Реализация для этой записи пока не установлена.

<a id="sym-2060357"></a>

## DEFINE_ENUM_FLAG_OPERATORS

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 148 · prototype

```
DEFINE_ENUM_FLAG_OPERATORS(DWRITE_FONT_SIMULATIONS)
```

[Одноимённые определения макроса](macros.md#macro-402)

<a id="sym-2060358"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 623 · prototype

```
STDMETHOD(CreateStreamFromKey)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Creates a font file stream object that encapsulates an open file resource.
The resource is closed when the last reference to fontFileStream is released.
</summary>
<param name="fontFileReferenceKey">Font file reference key that uniquely identifies the font file resource
within the scope of the font loader being used.</param>
<param name="fontFileReferenceKeySize">Size of font file reference key in bytes.</param>
<param name="fontFileStream">Pointer to the newly created font file stream.</param>
<returns>
Standard HRESULT error code.
</returns>
```

<a id="sym-2060359"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 647 · prototype

```
STDMETHOD(GetFilePathLengthFromKey)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Obtains the length of the absolute file path from the font file reference key.
</summary>
<param name="fontFileReferenceKey">Font file reference key that uniquely identifies the local font file
within the scope of the font loader being used.</param>
<param name="fontFileReferenceKeySize">Size of font file reference key in bytes.</param>
<param name="filePathLength">Length of the file path string not including the terminated NULL character.</param>
<returns>
Standard HRESULT error code.
</returns>
```

<a id="sym-2060360"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 664 · prototype

```
STDMETHOD(GetFilePathFromKey)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Obtains the absolute font file path from the font file reference key.
</summary>
<param name="fontFileReferenceKey">Font file reference key that uniquely identifies the local font file
within the scope of the font loader being used.</param>
<param name="fontFileReferenceKeySize">Size of font file reference key in bytes.</param>
<param name="filePath">Character array that receives the local file path.</param>
<param name="filePathSize">Size of the filePath array in character count including the terminated NULL character.</param>
<returns>
Standard HRESULT error code.
</returns>
```

<a id="sym-2060361"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 681 · prototype

```
STDMETHOD(GetLastWriteTimeFromKey)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Obtains the last write time of the file from the font file reference key.
</summary>
<param name="fontFileReferenceKey">Font file reference key that uniquely identifies the local font file
within the scope of the font loader being used.</param>
<param name="fontFileReferenceKeySize">Size of font file reference key in bytes.</param>
<param name="lastWriteTime">Last modified time of the font file.</param>
<returns>
Standard HRESULT error code.
</returns>
```

<a id="sym-2060362"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 707 · prototype

```
STDMETHOD(ReadFileFragment)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Reads a fragment from a file.
</summary>
<param name="fragmentStart">Receives the pointer to the start of the font file fragment.</param>
<param name="fileOffset">Offset of the fragment from the beginning of the font file.</param>
<param name="fragmentSize">Size of the fragment in bytes.</param>
<param name="fragmentContext">The client defined context to be passed to the ReleaseFileFragment.</param>
<returns>
Standard HRESULT error code.
</returns>
<remarks>
IMPORTANT: ReadFileFragment() implementations must check whether the requested file fragment
is within the file bounds. Otherwise, an error should be returned from ReadFileFragment.
</remarks>
```

<a id="sym-2060363"></a>

## STDMETHOD_

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 718 · prototype

```
STDMETHOD_(void,ReleaseFileFragment)
```

[Одноимённые определения макроса](macros.md#macro-1838)

Комментарий исходника

```
<summary>
Releases a fragment from a file.
</summary>
<param name="fragmentContext">The client defined context of a font fragment returned from ReadFileFragment.</param>
```

<a id="sym-2060364"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 735 · prototype

```
STDMETHOD(GetFileSize)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Obtains the total size of a file.
</summary>
<param name="fileSize">Receives the total size of the file.</param>
<returns>
Standard HRESULT error code.
</returns>
<remarks>
Implementing GetFileSize() for asynchronously loaded font files may require
downloading the complete file contents, therefore this method should only be used for operations that
either require complete font file to be loaded (e.g., copying a font file) or need to make
decisions based on the value of the file size (e.g., validation against a persisted file size).
</remarks>
```

<a id="sym-2060365"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 749 · prototype

```
STDMETHOD(GetLastWriteTime)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Obtains the last modified time of the file. The last modified time is used by DirectWrite font selection algorithms
to determine whether one font resource is more up to date than another one.
</summary>
<param name="lastWriteTime">Receives the last modifed time of the file in the format that represents
the number of 100-nanosecond intervals since January 1, 1601 (UTC).</param>
<returns>
Standard HRESULT error code. For resources that don't have a concept of the last modified time, the implementation of
GetLastWriteTime should return E_NOTIMPL.
</returns>
```

<a id="sym-2060366"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 768 · prototype

```
STDMETHOD(GetReferenceKey)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
This method obtains the pointer to the reference key of a font file. The pointer is only valid until the object that refers to it is released.
</summary>
<param name="fontFileReferenceKey">Pointer to the font file reference key.
IMPORTANT: The pointer value is valid until the font file reference object it is obtained from is released.</param>
<param name="fontFileReferenceKeySize">Size of font file reference key in bytes.</param>
<returns>
Standard HRESULT error code.
</returns>
```

<a id="sym-2060367"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 780 · prototype

```
STDMETHOD(GetLoader)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Obtains the file loader associated with a font file object.
</summary>
<param name="fontFileLoader">The font file loader associated with the font file object.</param>
<returns>
Standard HRESULT error code.
</returns>
```

<a id="sym-2060368"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 803 · prototype

```
STDMETHOD(Analyze)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Analyzes a file and returns whether it represents a font, and whether the font type is supported by the font system.
</summary>
<param name="isSupportedFontType">TRUE if the font type is supported by the font system, FALSE otherwise.</param>
<param name="fontFileType">The type of the font file. Note that even if isSupportedFontType is FALSE,
the fontFileType value may be different from DWRITE_FONT_FILE_TYPE_UNKNOWN.</param>
<param name="fontFaceType">The type of the font face that can be constructed from the font file.
Note that even if isSupportedFontType is FALSE, the fontFaceType value may be different from
DWRITE_FONT_FACE_TYPE_UNKNOWN.</param>
<param name="numberOfFaces">Number of font faces contained in the font file.</param>
<returns>
Standard HRESULT error code if there was a processing error during analysis.
</returns>
<remarks>
IMPORTANT: certain font file types are recognized, but not supported by the font system.
For example, the font system will recognize a file as a Type 1 font file,
but will not be able to construct a font face object from it. In such situations, Analyze will set
isSupportedFontType output parameter to FALSE.
</remarks>
```

<a id="sym-2060369"></a>

## STDMETHOD_

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 933 · prototype

```
STDMETHOD_(FLOAT,GetGamma)
```

[Одноимённые определения макроса](macros.md#macro-1838)

Комментарий исходника

```
<summary>
Gets the gamma value used for gamma correction. Valid values must be
greater than zero and cannot exceed 256.
</summary>
```

<a id="sym-2060370"></a>

## STDMETHOD_

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 939 · prototype

```
STDMETHOD_(FLOAT,GetEnhancedContrast)
```

[Одноимённые определения макроса](macros.md#macro-1838)

Комментарий исходника

```
<summary>
Gets the amount of contrast enhancement. Valid values are greater than
or equal to zero.
</summary>
```

<a id="sym-2060371"></a>

## STDMETHOD_

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 945 · prototype

```
STDMETHOD_(FLOAT,GetClearTypeLevel)
```

[Одноимённые определения макроса](macros.md#macro-1838)

Комментарий исходника

```
<summary>
Gets the ClearType level. Valid values range from 0.0f (no ClearType)
to 1.0f (full ClearType).
</summary>
```

<a id="sym-2060372"></a>

## STDMETHOD_

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 950 · prototype

```
STDMETHOD_(DWRITE_PIXEL_GEOMETRY,GetPixelGeometry)
```

[Одноимённые определения макроса](macros.md#macro-1838)

Комментарий исходника

```
<summary>
Gets the pixel geometry.
</summary>
```

<a id="sym-2060373"></a>

## STDMETHOD_

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 955 · prototype

```
STDMETHOD_(DWRITE_RENDERING_MODE,GetRenderingMode)
```

[Одноимённые определения макроса](macros.md#macro-1838)

Комментарий исходника

```
<summary>
Gets the rendering mode.
</summary>
```

<a id="sym-2060374"></a>

## STDMETHOD_

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 973 · prototype

```
STDMETHOD_(DWRITE_FONT_FACE_TYPE,GetType)
```

[Одноимённые определения макроса](macros.md#macro-1838)

Комментарий исходника

```
<summary>
Obtains the file format type of a font face.
</summary>
```

<a id="sym-2060375"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 986 · prototype

```
STDMETHOD(GetFiles)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Obtains the font files representing a font face.
</summary>
<param name="numberOfFiles">The number of files representing the font face.</param>
<param name="fontFiles">User provided array that stores pointers to font files representing the font face.
This parameter can be NULL if the user is only interested in the number of files representing the font face.
This API increments reference count of the font file pointers returned according to COM conventions, and the client
should release them when finished.</param>
<returns>
Standard HRESULT error code.
</returns>
```

<a id="sym-2060376"></a>

## STDMETHOD_

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 995 · prototype

```
STDMETHOD_(UINT32,GetIndex)
```

[Одноимённые определения макроса](macros.md#macro-1838)

Комментарий исходника

```
<summary>
Obtains the zero-based index of the font face in its font file or files. If the font files contain a single face,
the return value is zero.
</summary>
```

<a id="sym-2060377"></a>

## STDMETHOD_

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 1000 · prototype

```
STDMETHOD_(DWRITE_FONT_SIMULATIONS,GetSimulations)
```

[Одноимённые определения макроса](macros.md#macro-1838)

Комментарий исходника

```
<summary>
Obtains the algorithmic style simulation flags of a font face.
</summary>
```

<a id="sym-2060378"></a>

## STDMETHOD_

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 1005 · prototype

```
STDMETHOD_(BOOL,IsSymbolFont)
```

[Одноимённые определения макроса](macros.md#macro-1838)

Комментарий исходника

```
<summary>
Determines whether the font is a symbol font.
</summary>
```

<a id="sym-2060379"></a>

## STDMETHOD_

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 1013 · prototype

```
STDMETHOD_(void,GetMetrics)
```

[Одноимённые определения макроса](macros.md#macro-1838)

Комментарий исходника

```
<summary>
Obtains design units and common metrics for the font face.
These metrics are applicable to all the glyphs within a fontface and are used by applications for layout calculations.
</summary>
<param name="fontFaceMetrics">Points to a DWRITE_FONT_METRICS structure to fill in.
The metrics returned by this function are in font design units.</param>
```

<a id="sym-2060380"></a>

## STDMETHOD_

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 1020 · prototype

```
STDMETHOD_(UINT16,GetGlyphCount)
```

[Одноимённые определения макроса](macros.md#macro-1838)

Комментарий исходника

```
<summary>
Obtains the number of glyphs in the font face.
</summary>
```

<a id="sym-2060381"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 1036 · prototype

```
STDMETHOD(GetDesignGlyphMetrics)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Obtains ideal glyph metrics in font design units. Design glyphs metrics are used for glyph positioning.
</summary>
<param name="glyphIndices">An array of glyph indices to compute the metrics for.</param>
<param name="glyphCount">The number of elements in the glyphIndices array.</param>
<param name="glyphMetrics">Array of DWRITE_GLYPH_METRICS structures filled by this function.
The metrics returned by this function are in font design units.</param>
<param name="isSideways">Indicates whether the font is being used in a sideways run.
This can affect the glyph metrics if the font has oblique simulation
because sideways oblique simulation differs from non-sideways oblique simulation.</param>
<returns>
Standard HRESULT error code. If any of the input glyph indices are outside of the valid glyph index range
for the current font face, E_INVALIDARG will be returned.
</returns>
```

<a id="sym-2060382"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 1057 · prototype

```
STDMETHOD(GetGlyphIndices)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Returns the nominal mapping of UCS4 Unicode code points to glyph indices as defined by the font 'CMAP' table.
Note that this mapping is primarily provided for line layout engines built on top of the physical font API.
Because of OpenType glyph substitution and line layout character substitution, the nominal conversion does not always correspond
to how a Unicode string will map to glyph indices when rendering using a particular font face.
Also, note that Unicode Variant Selectors provide for alternate mappings for character to glyph.
This call will always return the default variant.
</summary>
<param name="codePoints">An array of USC4 code points to obtain nominal glyph indices from.</param>
<param name="codePointCount">The number of elements in the codePoints array.</param>
<param name="glyphIndices">Array of nominal glyph indices filled by this function.</param>
<returns>
Standard HRESULT error code.
</returns>
```

<a id="sym-2060383"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 1097 · prototype

```
STDMETHOD(TryGetFontTable)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Finds the specified OpenType font table if it exists and returns a pointer to it.
The function accesses the underling font data via the IDWriteFontStream interface
implemented by the font file loader.
</summary>
<param name="openTypeTableTag">Four character tag of table to find.
Use the DWRITE_MAKE_OPENTYPE_TAG() macro to create it.
Unlike GDI, it does not support the special TTCF and null tags to access the whole font.</param>
<param name="tableData">
Pointer to base of table in memory.
The pointer is only valid so long as the FontFace used to get the font table still exists
(not any other FontFace, even if it actually refers to the same physical font).
</param>
<param name="tableSize">Byte size of table.</param>
<param name="tableContext">
Opaque context which must be freed by calling ReleaseFontTable.
The context actually comes from the lower level IDWriteFontFileStream,
which may be implemented by the application or DWrite itself.
It is possible for a NULL tableContext to be returned, especially if
the implementation directly memory maps the whole file.
Nevertheless, always release it later, and do not use it as a test for function success.
The same table can be queried multiple times,
but each returned context can be different, so release each separately.
</param>
<param name="exists">True if table exists.</param>
<returns>
Standard HRESULT error code.
If a table can not be found, the function will not return an error, but the size will be 0, table NULL, and exists = FALSE.
The context does not need to be freed if the table was not found.
</returns>
<remarks>
The context for the same tag may be different for each call,
so each one must be held and released separately.
</remarks>
```

<a id="sym-2060384"></a>

## STDMETHOD_

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 1112 · prototype

```
STDMETHOD_(void,ReleaseFontTable)
```

[Одноимённые определения макроса](macros.md#macro-1838)

Комментарий исходника

```
<summary>
Releases the table obtained earlier from TryGetFontTable.
</summary>
<param name="tableContext">Opaque context from TryGetFontTable.</param>
<returns>
Standard HRESULT error code.
</returns>
```

<a id="sym-2060385"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 1133 · prototype

```
STDMETHOD(GetGlyphRunOutline)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Computes the outline of a run of glyphs by calling back to the outline sink interface.
</summary>
<param name="emSize">Logical size of the font in DIP units. A DIP ("device-independent pixel") equals 1/96 inch.</param>
<param name="glyphIndices">Array of glyph indices.</param>
<param name="glyphAdvances">Optional array of glyph advances in DIPs.</param>
<param name="glyphOffsets">Optional array of glyph offsets.</param>
<param name="glyphCount">Number of glyphs.</param>
<param name="isSideways">If true, specifies that glyphs are rotated 90 degrees to the left and vertical metrics are used.
A client can render a vertical run by specifying isSideways = true and rotating the resulting geometry 90 degrees to the
right using a transform. The isSideways and isRightToLeft parameters cannot both be true.</param>
<param name="isRightToLeft">If true, specifies that the advance direction is right to left. By default, the advance direction
is left to right.</param>
<param name="geometrySink">Interface the function calls back to draw each element of the geometry.</param>
<returns>
Standard HRESULT error code.
</returns>
```

<a id="sym-2060386"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 1163 · prototype

```
STDMETHOD(GetRecommendedRenderingMode)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Determines the recommended rendering mode for the font given the specified size and rendering parameters.
</summary>
<param name="emSize">Logical size of the font in DIP units. A DIP ("device-independent pixel") equals 1/96 inch.</param>
<param name="pixelsPerDip">Number of physical pixels per DIP. For example, if the DPI of the rendering surface is 96 this
value is 1.0f. If the DPI is 120, this value is 120.0f/96.</param>
<param name="measuringMode">Specifies measuring method that will be used for glyphs in the font.
Renderer implementations may choose different rendering modes for given measuring methods, but
best results are seen when the corresponding modes match:
DWRITE_RENDERING_MODE_CLEARTYPE_NATURAL for DWRITE_MEASURING_MODE_NATURAL
DWRITE_RENDERING_MODE_CLEARTYPE_GDI_CLASSIC for DWRITE_MEASURING_MODE_GDI_CLASSIC
DWRITE_RENDERING_MODE_CLEARTYPE_GDI_NATURAL for DWRITE_MEASURING_MODE_GDI_NATURAL
</param>
<param name="renderingParams">Rendering parameters object. This parameter is necessary in case the rendering parameters
object overrides the rendering mode.</param>
<param name="renderingMode">Receives the recommended rendering mode to use.</param>
<returns>
Standard HRESULT error code.
</returns>
```

<a id="sym-2060387"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 1182 · prototype

```
STDMETHOD(GetGdiCompatibleMetrics)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Obtains design units and common metrics for the font face.
These metrics are applicable to all the glyphs within a fontface and are used by applications for layout calculations.
</summary>
<param name="emSize">Logical size of the font in DIP units. A DIP ("device-independent pixel") equals 1/96 inch.</param>
<param name="pixelsPerDip">Number of physical pixels per DIP. For example, if the DPI of the rendering surface is 96 this
value is 1.0f. If the DPI is 120, this value is 120.0f/96.</param>
<param name="transform">Optional transform applied to the glyphs and their positions. This transform is applied after the
scaling specified by the font size and pixelsPerDip.</param>
<param name="fontFaceMetrics">Points to a DWRITE_FONT_METRICS structure to fill in.
The metrics returned by this function are in font design units.</param>
```

<a id="sym-2060388"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 1215 · prototype

```
STDMETHOD(GetGdiCompatibleGlyphMetrics)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Obtains glyph metrics in font design units with the return values compatible with what GDI would produce.
Glyphs metrics are used for positioning of individual glyphs.
</summary>
<param name="emSize">Logical size of the font in DIP units. A DIP ("device-independent pixel") equals 1/96 inch.</param>
<param name="pixelsPerDip">Number of physical pixels per DIP. For example, if the DPI of the rendering surface is 96 this
value is 1.0f. If the DPI is 120, this value is 120.0f/96.</param>
<param name="transform">Optional transform applied to the glyphs and their positions. This transform is applied after the
scaling specified by the font size and pixelsPerDip.</param>
<param name="useGdiNatural">
When set to FALSE, the metrics are the same as the metrics of GDI aliased text.
When set to TRUE, the metrics are the same as the metrics of text measured by GDI using a font
created with CLEARTYPE_NATURAL_QUALITY.
</param>
<param name="glyphIndices">An array of glyph indices to compute the metrics for.</param>
<param name="glyphCount">The number of elements in the glyphIndices array.</param>
<param name="glyphMetrics">Array of DWRITE_GLYPH_METRICS structures filled by this function.
The metrics returned by this function are in font design units.</param>
<param name="isSideways">Indicates whether the font is being used in a sideways run.
This can affect the glyph metrics if the font has oblique simulation
because sideways oblique simulation differs from non-sideways oblique simulation.</param>
<returns>
Standard HRESULT error code. If any of the input glyph indices are outside of the valid glyph index range
for the current font face, E_INVALIDARG will be returned.
</returns>
```

<a id="sym-2060389"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 1253 · prototype

```
STDMETHOD(CreateEnumeratorFromKey)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Creates a font file enumerator object that encapsulates a collection of font files.
The font system calls back to this interface to create a font collection.
</summary>
<param name="factory">Factory associated with the loader.</param>
<param name="collectionKey">Font collection key that uniquely identifies the collection of font files within
the scope of the font collection loader being used.</param>
<param name="collectionKeySize">Size of the font collection key in bytes.</param>
<param name="fontFileEnumerator">Pointer to the newly created font file enumerator.</param>
<returns>
Standard HRESULT error code.
</returns>
```

<a id="sym-2060390"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 1276 · prototype

```
STDMETHOD(MoveNext)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Advances to the next font file in the collection. When it is first created, the enumerator is positioned
before the first element of the collection and the first call to MoveNext advances to the first file.
</summary>
<param name="hasCurrentFile">Receives the value TRUE if the enumerator advances to a file, or FALSE if
the enumerator advanced past the last file in the collection.</param>
<returns>
Standard HRESULT error code.
</returns>
```

<a id="sym-2060391"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 1287 · prototype

```
STDMETHOD(GetCurrentFontFile)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Gets a reference to the current font file.
</summary>
<param name="fontFile">Pointer to the newly created font file object.</param>
<returns>
Standard HRESULT error code.
</returns>
```

<a id="sym-2060392"></a>

## STDMETHOD_

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 1300 · prototype

```
STDMETHOD_(UINT32,GetCount)
```

[Одноимённые определения макроса](macros.md#macro-1838)

Комментарий исходника

```
<summary>
Gets the number of language/string pairs.
</summary>
```

<a id="sym-2060393"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 1312 · prototype

```
STDMETHOD(FindLocaleName)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Gets the index of the item with the specified locale name.
</summary>
<param name="localeName">Locale name to look for.</param>
<param name="index">Receives the zero-based index of the locale name/string pair.</param>
<param name="exists">Receives TRUE if the locale name exists or FALSE if not.</param>
<returns>
Standard HRESULT error code. If the specified locale name does not exist, the return value is S_OK,
but *index is UINT_MAX and *exists is FALSE.
</returns>
```

<a id="sym-2060394"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 1326 · prototype

```
STDMETHOD(GetLocaleNameLength)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Gets the length in characters (not including the null terminator) of the locale name with the specified index.
</summary>
<param name="index">Zero-based index of the locale name.</param>
<param name="length">Receives the length in characters, not including the null terminator.</param>
<returns>
Standard HRESULT error code.
</returns>
```

<a id="sym-2060395"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 1341 · prototype

```
STDMETHOD(GetLocaleName)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Copies the locale name with the specified index to the specified array.
</summary>
<param name="index">Zero-based index of the locale name.</param>
<param name="localeName">Character array that receives the locale name.</param>
<param name="size">Size of the array in characters. The size must include space for the terminating
null character.</param>
<returns>
Standard HRESULT error code.
</returns>
```

<a id="sym-2060396"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 1355 · prototype

```
STDMETHOD(GetStringLength)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Gets the length in characters (not including the null terminator) of the string with the specified index.
</summary>
<param name="index">Zero-based index of the string.</param>
<param name="length">Receives the length in characters, not including the null terminator.</param>
<returns>
Standard HRESULT error code.
</returns>
```

<a id="sym-2060397"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 1370 · prototype

```
STDMETHOD(GetString)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Copies the string with the specified index to the specified array.
</summary>
<param name="index">Zero-based index of the string.</param>
<param name="stringBuffer">Character array that receives the string.</param>
<param name="size">Size of the array in characters. The size must include space for the terminating
null character.</param>
<returns>
Standard HRESULT error code.
</returns>
```

<a id="sym-2060398"></a>

## STDMETHOD_

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 1388 · prototype

```
STDMETHOD_(UINT32,GetFontFamilyCount)
```

[Одноимённые определения макроса](macros.md#macro-1838)

Комментарий исходника

```
<summary>
Gets the number of font families in the collection.
</summary>
```

<a id="sym-2060399"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 1398 · prototype

```
STDMETHOD(GetFontFamily)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Creates a font family object given a zero-based font family index.
</summary>
<param name="index">Zero-based index of the font family.</param>
<param name="fontFamily">Receives a pointer the newly created font family object.</param>
<returns>
Standard HRESULT error code.
</returns>
```

<a id="sym-2060400"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 1412 · prototype

```
STDMETHOD(FindFamilyName)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Finds the font family with the specified family name.
</summary>
<param name="familyName">Name of the font family. The name is not case-sensitive but must otherwise exactly match a family name in the collection.</param>
<param name="index">Receives the zero-based index of the matching font family if the family name was found or UINT_MAX otherwise.</param>
<param name="exists">Receives TRUE if the family name exists or FALSE otherwise.</param>
<returns>
Standard HRESULT error code. If the specified family name does not exist, the return value is S_OK, but *index is UINT_MAX and *exists is FALSE.
</returns>
```

<a id="sym-2060401"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 1427 · prototype

```
STDMETHOD(GetFontFromFontFace)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Gets the font object that corresponds to the same physical font as the specified font face object. The specified physical font must belong
to the font collection.
</summary>
<param name="fontFace">Font face object that specifies the physical font.</param>
<param name="font">Receives a pointer to the newly created font object if successful or NULL otherwise.</param>
<returns>
Standard HRESULT error code. If the specified physical font is not part of the font collection the return value is DWRITE_E_NOFONT.
</returns>
```

<a id="sym-2060402"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 1445 · prototype

```
STDMETHOD(GetFontCollection)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Gets the font collection that contains the fonts.
</summary>
<param name="fontCollection">Receives a pointer to the font collection object.</param>
<returns>
Standard HRESULT error code.
</returns>
```

<a id="sym-2060403"></a>

## STDMETHOD_

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 1452 · prototype

```
STDMETHOD_(UINT32,GetFontCount)
```

[Одноимённые определения макроса](macros.md#macro-1838)

Комментарий исходника

```
<summary>
Gets the number of fonts in the font list.
</summary>
```

<a id="sym-2060404"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 1462 · prototype

```
STDMETHOD(GetFont)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Gets a font given its zero-based index.
</summary>
<param name="index">Zero-based index of the font in the font list.</param>
<param name="font">Receives a pointer to the newly created font object.</param>
<returns>
Standard HRESULT error code.
</returns>
```

<a id="sym-2060405"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 1481 · prototype

```
STDMETHOD(GetFamilyNames)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Creates an localized strings object that contains the family names for the font family, indexed by locale name.
</summary>
<param name="names">Receives a pointer to the newly created localized strings object.</param>
<returns>
Standard HRESULT error code.
</returns>
```

<a id="sym-2060406"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 1495 · prototype

```
STDMETHOD(GetFirstMatchingFont)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Gets the font that best matches the specified properties.
</summary>
<param name="weight">Requested font weight.</param>
<param name="stretch">Requested font stretch.</param>
<param name="style">Requested font style.</param>
<param name="matchingFont">Receives a pointer to the newly created font object.</param>
<returns>
Standard HRESULT error code.
</returns>
```

<a id="sym-2060407"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 1512 · prototype

```
STDMETHOD(GetMatchingFonts)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Gets a list of fonts in the font family ranked in order of how well they match the specified properties.
</summary>
<param name="weight">Requested font weight.</param>
<param name="stretch">Requested font stretch.</param>
<param name="style">Requested font style.</param>
<param name="matchingFonts">Receives a pointer to the newly created font list object.</param>
<returns>
Standard HRESULT error code.
</returns>
```

<a id="sym-2060408"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 1532 · prototype

```
STDMETHOD(GetFontFamily)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Gets the font family to which the specified font belongs.
</summary>
<param name="fontFamily">Receives a pointer to the font family object.</param>
<returns>
Standard HRESULT error code.
</returns>
```

<a id="sym-2060409"></a>

## STDMETHOD_

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 1539 · prototype

```
STDMETHOD_(DWRITE_FONT_WEIGHT,GetWeight)
```

[Одноимённые определения макроса](macros.md#macro-1838)

Комментарий исходника

```
<summary>
Gets the weight of the specified font.
</summary>
```

<a id="sym-2060410"></a>

## STDMETHOD_

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 1544 · prototype

```
STDMETHOD_(DWRITE_FONT_STRETCH,GetStretch)
```

[Одноимённые определения макроса](macros.md#macro-1838)

Комментарий исходника

```
<summary>
Gets the stretch (aka. width) of the specified font.
</summary>
```

<a id="sym-2060411"></a>

## STDMETHOD_

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 1549 · prototype

```
STDMETHOD_(DWRITE_FONT_STYLE,GetStyle)
```

[Одноимённые определения макроса](macros.md#macro-1838)

Комментарий исходника

```
<summary>
Gets the style (aka. slope) of the specified font.
</summary>
```

<a id="sym-2060412"></a>

## STDMETHOD_

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 1554 · prototype

```
STDMETHOD_(BOOL,IsSymbolFont)
```

[Одноимённые определения макроса](macros.md#macro-1838)

Комментарий исходника

```
<summary>
Returns TRUE if the font is a symbol font or FALSE if not.
</summary>
```

<a id="sym-2060413"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 1563 · prototype

```
STDMETHOD(GetFaceNames)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Gets a localized strings collection containing the face names for the font (e.g., Regular or Bold), indexed by locale name.
</summary>
<param name="names">Receives a pointer to the newly created localized strings object.</param>
<returns>
Standard HRESULT error code.
</returns>
```

<a id="sym-2060414"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 1577 · prototype

```
STDMETHOD(GetInformationalStrings)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Gets a localized strings collection containing the specified informational strings, indexed by locale name.
</summary>
<param name="informationalStringID">Identifies the string to get.</param>
<param name="informationalStrings">Receives a pointer to the newly created localized strings object.</param>
<param name="exists">Receives the value TRUE if the font contains the specified string ID or FALSE if not.</param>
<returns>
Standard HRESULT error code. If the font does not contain the specified string, the return value is S_OK but
informationalStrings receives a NULL pointer and exists receives the value FALSE.
</returns>
```

<a id="sym-2060415"></a>

## STDMETHOD_

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 1586 · prototype

```
STDMETHOD_(DWRITE_FONT_SIMULATIONS,GetSimulations)
```

[Одноимённые определения макроса](macros.md#macro-1838)

Комментарий исходника

```
<summary>
Gets a value that indicates what simulation are applied to the specified font.
</summary>
```

<a id="sym-2060416"></a>

## STDMETHOD_

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 1592 · prototype

```
STDMETHOD_(void,GetMetrics)
```

[Одноимённые определения макроса](macros.md#macro-1838)

Комментарий исходника

```
<summary>
Gets the metrics for the font.
</summary>
<param name="fontMetrics">Receives the font metrics.</param>
```

<a id="sym-2060417"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 1604 · prototype

```
STDMETHOD(HasCharacter)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Determines whether the font supports the specified character.
</summary>
<param name="unicodeValue">Unicode (UCS-4) character value.</param>
<param name="exists">Receives the value TRUE if the font supports the specified character or FALSE if not.</param>
<returns>
Standard HRESULT error code.
</returns>
```

<a id="sym-2060418"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 1616 · prototype

```
STDMETHOD(CreateFontFace)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Creates a font face object for the font.
</summary>
<param name="fontFace">Receives a pointer to the newly created font face object.</param>
<returns>
Standard HRESULT error code.
</returns>
```

<a id="sym-2060419"></a>

## DWRITE_TYPOGRAPHIC_FEATURES::__field_ecount

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 1879 · prototype

```
DWRITE_TYPOGRAPHIC_FEATURES::__field_ecount(featureCount)
```

Комментарий исходника

```
<summary>
Array of font features.
</summary>
```

<a id="sym-2060420"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 1928 · prototype

```
STDMETHOD(SetTextAlignment)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Set alignment option of text relative to layout box's leading and trailing edge.
</summary>
<param name="textAlignment">Text alignment option</param>
<returns>
Standard HRESULT error code.
</returns>
```

<a id="sym-2060421"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 1939 · prototype

```
STDMETHOD(SetParagraphAlignment)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Set alignment option of paragraph relative to layout box's top and bottom edge.
</summary>
<param name="paragraphAlignment">Paragraph alignment option</param>
<returns>
Standard HRESULT error code.
</returns>
```

<a id="sym-2060422"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 1950 · prototype

```
STDMETHOD(SetWordWrapping)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Set word wrapping option.
</summary>
<param name="wordWrapping">Word wrapping option</param>
<returns>
Standard HRESULT error code.
</returns>
```

<a id="sym-2060423"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 1961 · prototype

```
STDMETHOD(SetReadingDirection)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Set paragraph reading direction.
</summary>
<param name="readingDirection">Text reading direction</param>
<returns>
Standard HRESULT error code.
</returns>
```

<a id="sym-2060424"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 1972 · prototype

```
STDMETHOD(SetFlowDirection)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Set paragraph flow direction.
</summary>
<param name="flowDirection">Paragraph flow direction</param>
<returns>
Standard HRESULT error code.
</returns>
```

<a id="sym-2060425"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 1983 · prototype

```
STDMETHOD(SetIncrementalTabStop)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Set incremental tab stop position.
</summary>
<param name="incrementalTabStop">The incremental tab stop value</param>
<returns>
Standard HRESULT error code.
</returns>
```

<a id="sym-2060426"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 2001 · prototype

```
STDMETHOD(SetTrimming)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Set trimming options for any trailing text exceeding the layout width
or for any far text exceeding the layout height.
</summary>
<param name="trimmingOptions">Text trimming options.</param>
<param name="trimmingSign">Application-defined omission sign. This parameter may be NULL if no trimming sign is desired.</param>
<remarks>
Any inline object can be used for the trimming sign, but CreateEllipsisTrimmingSign
provides a typical ellipsis symbol. Trimming is also useful vertically for hiding
partial lines.
</remarks>
<returns>
Standard HRESULT error code.
</returns>
```

<a id="sym-2060427"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 2019 · prototype

```
STDMETHOD(SetLineSpacing)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Set line spacing.
</summary>
<param name="lineSpacingMethod">How to determine line height.</param>
<param name="lineSpacing">The line height, or rather distance between one baseline to another.</param>
<param name="baseline">Distance from top of line to baseline. A reasonable ratio to lineSpacing is 80%.</param>
<remarks>
For the default method, spacing depends solely on the content.
For uniform spacing, the given line height will override the content.
</remarks>
<returns>
Standard HRESULT error code.
</returns>
```

<a id="sym-2060428"></a>

## STDMETHOD_

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 2028 · prototype

```
STDMETHOD_(DWRITE_TEXT_ALIGNMENT,GetTextAlignment)
```

[Одноимённые определения макроса](macros.md#macro-1838)

Комментарий исходника

```
<summary>
Get alignment option of text relative to layout box's leading and trailing edge.
</summary>
```

<a id="sym-2060429"></a>

## STDMETHOD_

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 2033 · prototype

```
STDMETHOD_(DWRITE_PARAGRAPH_ALIGNMENT,GetParagraphAlignment)
```

[Одноимённые определения макроса](macros.md#macro-1838)

Комментарий исходника

```
<summary>
Get alignment option of paragraph relative to layout box's top and bottom edge.
</summary>
```

<a id="sym-2060430"></a>

## STDMETHOD_

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 2038 · prototype

```
STDMETHOD_(DWRITE_WORD_WRAPPING,GetWordWrapping)
```

[Одноимённые определения макроса](macros.md#macro-1838)

Комментарий исходника

```
<summary>
Get word wrapping option.
</summary>
```

<a id="sym-2060431"></a>

## STDMETHOD_

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 2043 · prototype

```
STDMETHOD_(DWRITE_READING_DIRECTION,GetReadingDirection)
```

[Одноимённые определения макроса](macros.md#macro-1838)

Комментарий исходника

```
<summary>
Get paragraph reading direction.
</summary>
```

<a id="sym-2060432"></a>

## STDMETHOD_

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 2048 · prototype

```
STDMETHOD_(DWRITE_FLOW_DIRECTION,GetFlowDirection)
```

[Одноимённые определения макроса](macros.md#macro-1838)

Комментарий исходника

```
<summary>
Get paragraph flow direction.
</summary>
```

<a id="sym-2060433"></a>

## STDMETHOD_

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 2053 · prototype

```
STDMETHOD_(FLOAT,GetIncrementalTabStop)
```

[Одноимённые определения макроса](macros.md#macro-1838)

Комментарий исходника

```
<summary>
Get incremental tab stop position.
</summary>
```

<a id="sym-2060434"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 2063 · prototype

```
STDMETHOD(GetTrimming)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Get trimming options for text overflowing the layout width.
</summary>
<param name="trimmingOptions">Text trimming options.</param>
<param name="trimmingSign">Trimming omission sign. This parameter may be NULL.</param>
<returns>
Standard HRESULT error code.
</returns>
```

<a id="sym-2060435"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 2077 · prototype

```
STDMETHOD(GetLineSpacing)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Get line spacing.
</summary>
<param name="lineSpacingMethod">How line height is determined.</param>
<param name="lineSpacing">The line height, or rather distance between one baseline to another.</param>
<param name="baseline">Distance from top of line to baseline.</param>
<returns>
Standard HRESULT error code.
</returns>
```

<a id="sym-2060436"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 2090 · prototype

```
STDMETHOD(GetFontCollection)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Get the font collection.
</summary>
<param name="fontCollection">The current font collection.</param>
<returns>
Standard HRESULT error code.
</returns>
```

<a id="sym-2060437"></a>

## STDMETHOD_

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 2097 · prototype

```
STDMETHOD_(UINT32,GetFontFamilyNameLength)
```

[Одноимённые определения макроса](macros.md#macro-1838)

Комментарий исходника

```
<summary>
Get the length of the font family name, in characters, not including the terminating NULL character.
</summary>
```

<a id="sym-2060438"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 2107 · prototype

```
STDMETHOD(GetFontFamilyName)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Get a copy of the font family name.
</summary>
<param name="fontFamilyName">Character array that receives the current font family name</param>
<param name="nameSize">Size of the character array in character count including the terminated NULL character.</param>
<returns>
Standard HRESULT error code.
</returns>
```

<a id="sym-2060439"></a>

## STDMETHOD_

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 2115 · prototype

```
STDMETHOD_(DWRITE_FONT_WEIGHT,GetFontWeight)
```

[Одноимённые определения макроса](macros.md#macro-1838)

Комментарий исходника

```
<summary>
Get the font weight.
</summary>
```

<a id="sym-2060440"></a>

## STDMETHOD_

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 2120 · prototype

```
STDMETHOD_(DWRITE_FONT_STYLE,GetFontStyle)
```

[Одноимённые определения макроса](macros.md#macro-1838)

Комментарий исходника

```
<summary>
Get the font style.
</summary>
```

<a id="sym-2060441"></a>

## STDMETHOD_

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 2125 · prototype

```
STDMETHOD_(DWRITE_FONT_STRETCH,GetFontStretch)
```

[Одноимённые определения макроса](macros.md#macro-1838)

Комментарий исходника

```
<summary>
Get the font stretch.
</summary>
```

<a id="sym-2060442"></a>

## STDMETHOD_

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 2130 · prototype

```
STDMETHOD_(FLOAT,GetFontSize)
```

[Одноимённые определения макроса](macros.md#macro-1838)

Комментарий исходника

```
<summary>
Get the font em height.
</summary>
```

<a id="sym-2060443"></a>

## STDMETHOD_

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 2135 · prototype

```
STDMETHOD_(UINT32,GetLocaleNameLength)
```

[Одноимённые определения макроса](macros.md#macro-1838)

Комментарий исходника

```
<summary>
Get the length of the locale name, in characters, not including the terminating NULL character.
</summary>
```

<a id="sym-2060444"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 2145 · prototype

```
STDMETHOD(GetLocaleName)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Get a copy of the locale name.
</summary>
<param name="localeName">Character array that receives the current locale name</param>
<param name="nameSize">Size of the character array in character count including the terminated NULL character.</param>
<returns>
Standard HRESULT error code.
</returns>
```

<a id="sym-2060445"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 2164 · prototype

```
STDMETHOD(AddFontFeature)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Add font feature.
</summary>
<param name="fontFeature">The font feature to add.</param>
<returns>
Standard HRESULT error code.
</returns>
```

<a id="sym-2060446"></a>

## STDMETHOD_

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 2171 · prototype

```
STDMETHOD_(UINT32,GetFontFeatureCount)
```

[Одноимённые определения макроса](macros.md#macro-1838)

Комментарий исходника

```
<summary>
Get the number of font features.
</summary>
```

<a id="sym-2060447"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 2181 · prototype

```
STDMETHOD(GetFontFeature)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Get the font feature at the specified index.
</summary>
<param name="fontFeatureIndex">The zero-based index of the font feature to get.</param>
<param name="fontFeature">The font feature.</param>
<returns>
Standard HRESULT error code.
</returns>
```

<a id="sym-2060448"></a>

## DEFINE_ENUM_FLAG_OPERATORS

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 2201 · prototype

```
DEFINE_ENUM_FLAG_OPERATORS(DWRITE_SCRIPT_SHAPES)
```

[Одноимённые определения макроса](macros.md#macro-402)

<a id="sym-2060449"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 2419 · prototype

```
STDMETHOD(GetTextAtPosition)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Get a block of text starting at the specified text position.
Returning NULL indicates the end of text - the position is after
the last character. This function is called iteratively for
each consecutive block, tying together several fragmented blocks
in the backing store into a virtual contiguous string.
</summary>
<param name="textPosition">First position of the piece to obtain. All
positions are in UTF16 code-units, not whole characters, which
matters when supplementary characters are used.</param>
<param name="textString">Address that receives a pointer to the text block
at the specified position.</param>
<param name="textLength">Number of UTF16 units of the retrieved chunk.
The returned length is not the length of the block, but the length
remaining in the block, from the given position until its end.
So querying for a position that is 75 positions into a 100
postition block would return 25.</param>
<returns>Pointer to the first character at the given text position.
NULL indicates no chunk available at the specified position, either
because textPosition >= the entire text content length or because the
queried position is not mapped into the app's backing store.</returns>
<remarks>
Although apps can implement sparse textual content that only maps part of
the backing store, the app must map any text that is in the range passed
to any analysis functions.
</remarks>
```

<a id="sym-2060450"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 2444 · prototype

```
STDMETHOD(GetTextBeforePosition)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Get a block of text immediately preceding the specified position.
</summary>
<param name="textPosition">Position immediately after the last position of the chunk to obtain.</param>
<param name="textString">Address that receives a pointer to the text block
at the specified position.</param>
<param name="textLength">Number of UTF16 units of the retrieved block.
The length returned is from the given position to the front of
the block.</param>
<returns>Pointer to the first character at (textPosition - textLength).
NULL indicates no chunk available at the specified position, either
because textPosition == 0,the textPosition > the entire text content
length, or the queried position is not mapped into the app's backing
store.</returns>
<remarks>
Although apps can implement sparse textual content that only maps part of
the backing store, the app must map any text that is in the range passed
to any analysis functions.
</remarks>
```

<a id="sym-2060451"></a>

## STDMETHOD_

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 2453 · prototype

```
STDMETHOD_(DWRITE_READING_DIRECTION,GetParagraphReadingDirection)
```

[Одноимённые определения макроса](macros.md#macro-1838)

Комментарий исходника

```
<summary>
Get paragraph reading direction.
</summary>
```

<a id="sym-2060452"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 2467 · prototype

```
STDMETHOD(GetLocaleName)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Get locale name on the range affected by it.
</summary>
<param name="textPosition">Position to get the locale name of.</param>
<param name="textLength">Receives the length from the given position up to the
next differing locale.</param>
<param name="localeName">Address that receives a pointer to the locale
at the specified position.</param>
<remarks>
The localeName pointer must remain valid until the next call or until
the analysis returns.
</remarks>
```

<a id="sym-2060453"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 2487 · prototype

```
STDMETHOD(GetNumberSubstitution)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Get number substitution on the range affected by it.
</summary>
<param name="textPosition">Position to get the number substitution of.</param>
<param name="textLength">Receives the length from the given position up to the
next differing number substitution.</param>
<param name="numberSubstitution">Address that receives a pointer to the number substitution
at the specified position.</param>
<remarks>
Any implementation should return the number substitution with an
incremented ref count, and the analysis will release when finished
with it (either before the next call or before it returns). However,
the sink callback may hold onto it after that.
</remarks>
```

<a id="sym-2060454"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 2511 · prototype

```
STDMETHOD(SetScriptAnalysis)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Report script analysis for the text range.
</summary>
<param name="textPosition">Starting position to report from.</param>
<param name="textLength">Number of UTF16 units of the reported range.</param>
<param name="scriptAnalysis">Script analysis of characters in range.</param>
<returns>
A successful code or error code to abort analysis.
</returns>
```

<a id="sym-2060455"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 2527 · prototype

```
STDMETHOD(SetLineBreakpoints)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Repport line-break opportunities for each character, starting from
the specified position.
</summary>
<param name="textPosition">Starting position to report from.</param>
<param name="textLength">Number of UTF16 units of the reported range.</param>
<param name="lineBreakpoints">Breaking conditions for each character.</param>
<returns>
A successful code or error code to abort analysis.
</returns>
```

<a id="sym-2060456"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 2547 · prototype

```
STDMETHOD(SetBidiLevel)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Set bidirectional level on the range, called once per each
level run change (either explicit or resolved implicit).
</summary>
<param name="textPosition">Starting position to report from.</param>
<param name="textLength">Number of UTF16 units of the reported range.</param>
<param name="explicitLevel">Explicit level from embedded control codes
RLE/RLO/LRE/LRO/PDF, determined before any additional rules.</param>
<param name="resolvedLevel">Final implicit level considering the
explicit level and characters' natural directionality, after all
Bidi rules have been applied.</param>
<returns>
A successful code or error code to abort analysis.
</returns>
```

<a id="sym-2060457"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 2571 · prototype

```
STDMETHOD(SetNumberSubstitution)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Set number substitution on the range.
</summary>
<param name="textPosition">Starting position to report from.</param>
<param name="textLength">Number of UTF16 units of the reported range.</param>
<param name="numberSubstitution">The number substitution applicable to
the returned range of text. The sink callback may hold onto it by
incrementing its ref count.</param>
<returns>
A successful code or error code to abort analysis.
</returns>
<remark>
Unlike script and bidi analysis, where every character passed to the
analyzer has a result, this will only be called for those ranges where
substitution is applicable. For any other range, you will simply not
be called.
</remark>
```

<a id="sym-2060458"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 2595 · prototype

```
STDMETHOD(AnalyzeScript)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Analyzes a text range for script boundaries, reading text attributes
from the source and reporting the Unicode script ID to the sink
callback SetScript.
</summary>
<param name="analysisSource">Source object to analyze.</param>
<param name="textPosition">Starting position within the source object.</param>
<param name="textLength">Length to analyze.</param>
<param name="analysisSink">Callback object.</param>
<returns>
Standard HRESULT error code.
</returns>
```

<a id="sym-2060459"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 2622 · prototype

```
STDMETHOD(AnalyzeBidi)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Analyzes a text range for script directionality, reading attributes
from the source and reporting levels to the sink callback SetBidiLevel.
</summary>
<param name="analysisSource">Source object to analyze.</param>
<param name="textPosition">Starting position within the source object.</param>
<param name="textLength">Length to analyze.</param>
<param name="analysisSink">Callback object.</param>
<returns>
Standard HRESULT error code.
</returns>
<remarks>
While the function can handle multiple paragraphs, the text range
should not arbitrarily split the middle of paragraphs. Otherwise the
returned levels may be wrong, since the Bidi algorithm is meant to
apply to the paragraph as a whole.
</remarks>
<remarks>
Embedded control codes (LRE/LRO/RLE/RLO/PDF) are taken into account.
</remarks>
```

<a id="sym-2060460"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 2650 · prototype

```
STDMETHOD(AnalyzeNumberSubstitution)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Analyzes a text range for spans where number substitution is applicable,
reading attributes from the source and reporting substitutable ranges
to the sink callback SetNumberSubstitution.
</summary>
<param name="analysisSource">Source object to analyze.</param>
<param name="textPosition">Starting position within the source object.</param>
<param name="textLength">Length to analyze.</param>
<param name="analysisSink">Callback object.</param>
<returns>
Standard HRESULT error code.
</returns>
<remarks>
While the function can handle multiple ranges of differing number
substitutions, the text ranges should not arbitrarily split the
middle of numbers. Otherwise it will treat the numbers separately
and will not translate any intervening punctuation.
</remarks>
<remarks>
Embedded control codes (LRE/LRO/RLE/RLO/PDF) are taken into account.
</remarks>
```

<a id="sym-2060461"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 2685 · prototype

```
STDMETHOD(AnalyzeLineBreakpoints)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Analyzes a text range for potential breakpoint opportunities, reading
attributes from the source and reporting breakpoint opportunities to
the sink callback SetLineBreakpoints.
</summary>
<param name="analysisSource">Source object to analyze.</param>
<param name="textPosition">Starting position within the source object.</param>
<param name="textLength">Length to analyze.</param>
<param name="analysisSink">Callback object.</param>
<returns>
Standard HRESULT error code.
</returns>
<remarks>
While the function can handle multiple paragraphs, the text range
should not arbitrarily split the middle of paragraphs, unless the
given text span is considered a whole unit. Otherwise the
returned properties for the first and last characters will
inappropriately allow breaks.
</remarks>
<remarks>
Special cases include the first, last, and surrogate characters. Any
text span is treated as if adjacent to inline objects on either side.
So the rules with contingent-break opportunities are used, where the
edge between text and inline objects is always treated as a potential
break opportunity, dependent on any overriding rules of the adjacent
objects to prohibit or force the break (see Unicode TR #14).
Surrogate pairs never break between.
</remarks>
```

<a id="sym-2060462"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 2738 · prototype

```
STDMETHOD(GetGlyphs)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Parses the input text string and maps it to the set of glyphs and associated glyph data
according to the font and the writing system's rendering rules.
</summary>
<param name="textString">The string to convert to glyphs.</param>
<param name="textLength">The length of textString.</param>
<param name="fontFace">The font face to get glyphs from.</param>
<param name="isSideways">Set to true if the text is intended to be
drawn vertically.</param>
<param name="isRightToLeft">Set to TRUE for right-to-left text.</param>
<param name="scriptAnalysis">Script analysis result from AnalyzeScript.</param>
<param name="localeName">The locale to use when selecting glyphs.
e.g. the same character may map to different glyphs for ja-jp vs zh-chs.
If this is NULL then the default mapping based on the script is used.</param>
<param name="numberSubstitution">Optional number substitution which
selects the appropriate glyphs for digits and related numeric characters,
depending on the results obtained from AnalyzeNumberSubstitution. Passing
null indicates that no substitution is needed and that the digits should
receive nominal glyphs.</param>
<param name="features">An array of pointers to the sets of typographic
features to use in each feature range.</param>
<param name="featureRangeLengths">The length of each feature range, in characters.
The sum of all lengths should be equal to textLength.</param>
<param name="featureRanges">The number of feature ranges.</param>
<param name="maxGlyphCount">The maximum number of glyphs that can be
returned.</param>
<param name="clusterMap">The mapping from character ranges to glyph
ranges.</param>
<param name="textProps">Per-character output properties.</param>
<param name="glyphIndices">Output glyph indices.</param>
<param name="glyphProps">Per-glyph output properties.</param>
<param name="actualGlyphCount">The actual number of glyphs returned if
the call succeeds.</param>
<returns>
Standard HRESULT error code.
</returns>
<remarks>
Note that the mapping from characters to glyphs is, in general, many-
to-many.  The recommended estimate for the per-glyph output buffers is
(3 * textLength / 2 + 16).  This is not guaranteed to be sufficient.

The value of the actualGlyphCount parameter is only valid if the call
succeeds.  In the event that maxGlyphCount is not big enough
E_NOT_SUFFICIENT_BUFFER, which is equivalent to HRESULT_FROM_WIN32(ERROR_INSUFFICIENT_BUFFER),
will be returned.  The application should allocate a larger buffer and try again.
</remarks>
```

<a id="sym-2060463"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 2790 · prototype

```
STDMETHOD(GetGlyphPlacements)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Place glyphs output from the GetGlyphs method according to the font
and the writing system's rendering rules.
</summary>
<param name="textString">The original string the glyphs came from.</param>
<param name="clusterMap">The mapping from character ranges to glyph
ranges. Returned by GetGlyphs.</param>
<param name="textProps">Per-character properties. Returned by
GetGlyphs.</param>
<param name="textLength">The length of textString.</param>
<param name="glyphIndices">Glyph indices. See GetGlyphs</param>
<param name="glyphProps">Per-glyph properties. See GetGlyphs</param>
<param name="glyphCount">The number of glyphs.</param>
<param name="fontFace">The font face the glyphs came from.</param>
<param name="fontEmSize">Logical font size in DIP's.</param>
<param name="isSideways">Set to true if the text is intended to be
drawn vertically.</param>
<param name="isRightToLeft">Set to TRUE for right-to-left text.</param>
<param name="scriptAnalysis">Script analysis result from AnalyzeScript.</param>
<param name="localeName">The locale to use when selecting glyphs.
e.g. the same character may map to different glyphs for ja-jp vs zh-chs.
If this is NULL then the default mapping based on the script is used.</param>
<param name="features">An array of pointers to the sets of typographic
features to use in each feature range.</param>
<param name="featureRangeLengths">The length of each feature range, in characters.
The sum of all lengths should be equal to textLength.</param>
<param name="featureRanges">The number of feature ranges.</param>
<param name="glyphAdvances">The advance width of each glyph.</param>
<param name="glyphOffsets">The offset of the origin of each glyph.</param>
<returns>
Standard HRESULT error code.
</returns>
```

<a id="sym-2060464"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 2852 · prototype

```
STDMETHOD(GetGdiCompatibleGlyphPlacements)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Place glyphs output from the GetGlyphs method according to the font
and the writing system's rendering rules.
</summary>
<param name="textString">The original string the glyphs came from.</param>
<param name="clusterMap">The mapping from character ranges to glyph
ranges. Returned by GetGlyphs.</param>
<param name="textProps">Per-character properties. Returned by
GetGlyphs.</param>
<param name="textLength">The length of textString.</param>
<param name="glyphIndices">Glyph indices. See GetGlyphs</param>
<param name="glyphProps">Per-glyph properties. See GetGlyphs</param>
<param name="glyphCount">The number of glyphs.</param>
<param name="fontFace">The font face the glyphs came from.</param>
<param name="fontEmSize">Logical font size in DIP's.</param>
<param name="pixelsPerDip">Number of physical pixels per DIP. For example, if the DPI of the rendering surface is 96 this
value is 1.0f. If the DPI is 120, this value is 120.0f/96.</param>
<param name="transform">Optional transform applied to the glyphs and their positions. This transform is applied after the
scaling specified by the font size and pixelsPerDip.</param>
<param name="useGdiNatural">
When set to FALSE, the metrics are the same as the metrics of GDI aliased text.
When set to TRUE, the metrics are the same as the metrics of text measured by GDI using a font
created with CLEARTYPE_NATURAL_QUALITY.
</param>
<param name="isSideways">Set to true if the text is intended to be
drawn vertically.</param>
<param name="isRightToLeft">Set to TRUE for right-to-left text.</param>
<param name="scriptAnalysis">Script analysis result from AnalyzeScript.</param>
<param name="localeName">The locale to use when selecting glyphs.
e.g. the same character may map to different glyphs for ja-jp vs zh-chs.
If this is NULL then the default mapping based on the script is used.</param>
<param name="features">An array of pointers to the sets of typographic
features to use in each feature range.</param>
<param name="featureRangeLengths">The length of each feature range, in characters.
The sum of all lengths should be equal to textLength.</param>
<param name="featureRanges">The number of feature ranges.</param>
<param name="glyphAdvances">The advance width of each glyph.</param>
<param name="glyphOffsets">The offset of the origin of each glyph.</param>
<returns>
Standard HRESULT error code.
</returns>
```

<a id="sym-2060465"></a>

## DWRITE_GLYPH_RUN::__field_ecount

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 2901 · prototype

```
DWRITE_GLYPH_RUN::__field_ecount(glyphCount)
```

Комментарий исходника

```
<summary>
The indices to render.
</summary>
```

<a id="sym-2060466"></a>

## DWRITE_GLYPH_RUN::__field_ecount_opt

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 2906 · prototype

```
DWRITE_GLYPH_RUN::__field_ecount_opt(glyphCount)
```

Комментарий исходника

```
<summary>
Glyph advance widths.
</summary>
```

<a id="sym-2060467"></a>

## DWRITE_GLYPH_RUN::__field_ecount_opt

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 2911 · prototype

```
DWRITE_GLYPH_RUN::__field_ecount_opt(glyphCount)
```

Комментарий исходника

```
<summary>
Glyph offsets.
</summary>
```

<a id="sym-2060468"></a>

## DWRITE_GLYPH_RUN_DESCRIPTION::__field_ecount

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 2945 · prototype

```
DWRITE_GLYPH_RUN_DESCRIPTION::__field_ecount(stringLength)
```

Комментарий исходника

```
<summary>
The text associated with the glyphs.
</summary>
```

<a id="sym-2060469"></a>

## DWRITE_GLYPH_RUN_DESCRIPTION::__field_ecount

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 2957 · prototype

```
DWRITE_GLYPH_RUN_DESCRIPTION::__field_ecount(stringLength)
```

Комментарий исходника

```
<summary>
An array of indices to the glyph indices array, of the first glyphs of
all the glyph clusters of the glyphs to render.
</summary>
```

<a id="sym-2060470"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 3368 · prototype

```
STDMETHOD(Draw)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
The application implemented rendering callback (IDWriteTextRenderer::DrawInlineObject)
can use this to draw the inline object without needing to cast or query the object
type. The text layout does not call this method directly.
</summary>
<param name="clientDrawingContext">The context passed to IDWriteTextLayout::Draw.</param>
<param name="renderer">The renderer passed to IDWriteTextLayout::Draw as the object's containing parent.</param>
<param name="originX">X-coordinate at the top-left corner of the inline object.</param>
<param name="originY">Y-coordinate at the top-left corner of the inline object.</param>
<param name="isSideways">The object should be drawn on its side.</param>
<param name="isRightToLeft">The object is in an right-to-left context and should be drawn flipped.</param>
<param name="clientDrawingEffect">The drawing effect set in IDWriteTextLayout::SetDrawingEffect.</param>
<returns>
Standard HRESULT error code.
</returns>
```

<a id="sym-2060471"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 3385 · prototype

```
STDMETHOD(GetMetrics)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
TextLayout calls this callback function to get the measurement of the inline object.
</summary>
<param name="metrics">Returned metrics</param>
<returns>
Standard HRESULT error code.
</returns>
```

<a id="sym-2060472"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 3405 · prototype

```
STDMETHOD(GetOverhangMetrics)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
TextLayout calls this callback function to get the visible extents (in DIPs) of the inline object.
In the case of a simple bitmap, with no padding and no overhang, all the overhangs will
simply be zeroes.
</summary>
<param name="overhangs">Overshoot of visible extents (in DIPs) outside the object.</param>
<returns>
Standard HRESULT error code.
</returns>
<remarks>
The overhangs should be returned relative to the reported size of the object
(DWRITE_INLINE_OBJECT_METRICS::width/height), and should not be baseline
adjusted. If you have an image that is actually 100x100 DIPs, but you want it
slightly inset (perhaps it has a glow) by 20 DIPs on each side, you would
return a width/height of 60x60 and four overhangs of 20 DIPs.
</remarks>
```

<a id="sym-2060473"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 3418 · prototype

```
STDMETHOD(GetBreakConditions)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Layout uses this to determine the line breaking behavior of the inline object
amidst the text.
</summary>
<param name="breakConditionBefore">Line-breaking condition between the object and the content immediately preceding it.</param>
<param name="breakConditionAfter" >Line-breaking condition between the object and the content immediately following it.</param>
<returns>
Standard HRESULT error code.
</returns>
```

<a id="sym-2060474"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 3438 · prototype

```
STDMETHOD(IsPixelSnappingDisabled)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Determines whether pixel snapping is disabled. The recommended default is FALSE,
unless doing animation that requires subpixel vertical placement.
</summary>
<param name="clientDrawingContext">The context passed to IDWriteTextLayout::Draw.</param>
<param name="isDisabled">Receives TRUE if pixel snapping is disabled or FALSE if it not.</param>
<returns>
Standard HRESULT error code.
</returns>
```

<a id="sym-2060475"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 3452 · prototype

```
STDMETHOD(GetCurrentTransform)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Gets the current transform that maps abstract coordinates to DIPs,
which may disable pixel snapping upon any rotation or shear.
</summary>
<param name="clientDrawingContext">The context passed to IDWriteTextLayout::Draw.</param>
<param name="transform">Receives the transform.</param>
<returns>
Standard HRESULT error code.
</returns>
```

<a id="sym-2060476"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 3467 · prototype

```
STDMETHOD(GetPixelsPerDip)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Gets the number of physical pixels per DIP. A DIP (device-independent pixel) is 1/96 inch,
so the pixelsPerDip value is the number of logical pixels per inch divided by 96 (yielding
a value of 1 for 96 DPI and 1.25 for 120).
</summary>
<param name="clientDrawingContext">The context passed to IDWriteTextLayout::Draw.</param>
<param name="pixelsPerDip">Receives the number of physical pixels per DIP.</param>
<returns>
Standard HRESULT error code.
</returns>
```

<a id="sym-2060477"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 3503 · prototype

```
STDMETHOD(DrawGlyphRun)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
IDWriteTextLayout::Draw calls this function to instruct the client to
render a run of glyphs.
</summary>
<param name="clientDrawingContext">The context passed to
IDWriteTextLayout::Draw.</param>
<param name="baselineOriginX">X-coordinate of the baseline.</param>
<param name="baselineOriginY">Y-coordinate of the baseline.</param>
<param name="measuringMode">Specifies measuring method for glyphs in the run.
Renderer implementations may choose different rendering modes for given measuring methods,
but best results are seen when the rendering mode matches the corresponding measuring mode:
DWRITE_RENDERING_MODE_CLEARTYPE_NATURAL for DWRITE_MEASURING_MODE_NATURAL
DWRITE_RENDERING_MODE_CLEARTYPE_GDI_CLASSIC for DWRITE_MEASURING_MODE_GDI_CLASSIC
DWRITE_RENDERING_MODE_CLEARTYPE_GDI_NATURAL for DWRITE_MEASURING_MODE_GDI_NATURAL
</param>
<param name="glyphRun">The glyph run to draw.</param>
<param name="glyphRunDescription">Properties of the characters
associated with this run.</param>
<param name="clientDrawingEffect">The drawing effect set in
IDWriteTextLayout::SetDrawingEffect.</param>
<returns>
Standard HRESULT error code.
</returns>
```

<a id="sym-2060478"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 3540 · prototype

```
STDMETHOD(DrawUnderline)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
IDWriteTextLayout::Draw calls this function to instruct the client to draw
an underline.
</summary>
<param name="clientDrawingContext">The context passed to
IDWriteTextLayout::Draw.</param>
<param name="baselineOriginX">X-coordinate of the baseline.</param>
<param name="baselineOriginY">Y-coordinate of the baseline.</param>
<param name="underline">Underline logical information.</param>
<param name="clientDrawingEffect">The drawing effect set in
IDWriteTextLayout::SetDrawingEffect.</param>
<returns>
Standard HRESULT error code.
</returns>
<remarks>
A single underline can be broken into multiple calls, depending on
how the formatting changes attributes. If font sizes/styles change
within an underline, the thickness and offset will be averaged
weighted according to characters.
To get the correct top coordinate of the underline rect, add underline::offset
to the baseline's Y. Otherwise the underline will be immediately under the text.
The x coordinate will always be passed as the left side, regardless
of text directionality. This simplifies drawing and reduces the
problem of round-off that could potentially cause gaps or a double
stamped alpha blend. To avoid alpha overlap, round the end points
to the nearest device pixel.
</remarks>
```

<a id="sym-2060479"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 3571 · prototype

```
STDMETHOD(DrawStrikethrough)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
IDWriteTextLayout::Draw calls this function to instruct the client to draw
a strikethrough.
</summary>
<param name="clientDrawingContext">The context passed to
IDWriteTextLayout::Draw.</param>
<param name="baselineOriginX">X-coordinate of the baseline.</param>
<param name="baselineOriginY">Y-coordinate of the baseline.</param>
<param name="strikethrough">Strikethrough logical information.</param>
<param name="clientDrawingEffect">The drawing effect set in
IDWriteTextLayout::SetDrawingEffect.</param>
<returns>
Standard HRESULT error code.
</returns>
<remarks>
A single strikethrough can be broken into multiple calls, depending on
how the formatting changes attributes. Strikethrough is not averaged
across font sizes/styles changes.
To get the correct top coordinate of the strikethrough rect,
add strikethrough::offset to the baseline's Y.
Like underlines, the x coordinate will always be passed as the left side,
regardless of text directionality.
</remarks>
```

<a id="sym-2060480"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 3599 · prototype

```
STDMETHOD(DrawInlineObject)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
IDWriteTextLayout::Draw calls this application callback when it needs to
draw an inline object.
</summary>
<param name="clientDrawingContext">The context passed to IDWriteTextLayout::Draw.</param>
<param name="originX">X-coordinate at the top-left corner of the inline object.</param>
<param name="originY">Y-coordinate at the top-left corner of the inline object.</param>
<param name="inlineObject">The object set using IDWriteTextLayout::SetInlineObject.</param>
<param name="isSideways">The object should be drawn on its side.</param>
<param name="isRightToLeft">The object is in an right-to-left context and should be drawn flipped.</param>
<param name="clientDrawingEffect">The drawing effect set in
IDWriteTextLayout::SetDrawingEffect.</param>
<returns>
Standard HRESULT error code.
</returns>
<remarks>
The right-to-left flag is a hint for those cases where it would look
strange for the image to be shown normally (like an arrow pointing to
right to indicate a submenu).
</remarks>
```

<a id="sym-2060481"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 3625 · prototype

```
STDMETHOD(SetMaxWidth)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Set layout maximum width
</summary>
<param name="maxWidth">Layout maximum width</param>
<returns>
Standard HRESULT error code.
</returns>
```

<a id="sym-2060482"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 3636 · prototype

```
STDMETHOD(SetMaxHeight)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Set layout maximum height
</summary>
<param name="maxHeight">Layout maximum height</param>
<returns>
Standard HRESULT error code.
</returns>
```

<a id="sym-2060483"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 3648 · prototype

```
STDMETHOD(SetFontCollection)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Set the font collection.
</summary>
<param name="fontCollection">The font collection to set</param>
<param name="textRange">Text range to which this change applies.</param>
<returns>
Standard HRESULT error code.
</returns>
```

<a id="sym-2060484"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 3661 · prototype

```
STDMETHOD(SetFontFamilyName)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Set null-terminated font family name.
</summary>
<param name="fontFamilyName">Font family name</param>
<param name="textRange">Text range to which this change applies.</param>
<returns>
Standard HRESULT error code.
</returns>
```

<a id="sym-2060485"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 3674 · prototype

```
STDMETHOD(SetFontWeight)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Set font weight.
</summary>
<param name="fontWeight">Font weight</param>
<param name="textRange">Text range to which this change applies.</param>
<returns>
Standard HRESULT error code.
</returns>
```

<a id="sym-2060486"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 3687 · prototype

```
STDMETHOD(SetFontStyle)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Set font style.
</summary>
<param name="fontStyle">Font style</param>
<param name="textRange">Text range to which this change applies.</param>
<returns>
Standard HRESULT error code.
</returns>
```

<a id="sym-2060487"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 3700 · prototype

```
STDMETHOD(SetFontStretch)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Set font stretch.
</summary>
<param name="fontStretch">font stretch</param>
<param name="textRange">Text range to which this change applies.</param>
<returns>
Standard HRESULT error code.
</returns>
```

<a id="sym-2060488"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 3713 · prototype

```
STDMETHOD(SetFontSize)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Set font em height.
</summary>
<param name="fontSize">Font em height</param>
<param name="textRange">Text range to which this change applies.</param>
<returns>
Standard HRESULT error code.
</returns>
```

<a id="sym-2060489"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 3726 · prototype

```
STDMETHOD(SetUnderline)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Set underline.
</summary>
<param name="hasUnderline">The Boolean flag indicates whether underline takes place</param>
<param name="textRange">Text range to which this change applies.</param>
<returns>
Standard HRESULT error code.
</returns>
```

<a id="sym-2060490"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 3739 · prototype

```
STDMETHOD(SetStrikethrough)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Set strikethrough.
</summary>
<param name="hasStrikethrough">The Boolean flag indicates whether strikethrough takes place</param>
<param name="textRange">Text range to which this change applies.</param>
<returns>
Standard HRESULT error code.
</returns>
```

<a id="sym-2060491"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 3756 · prototype

```
STDMETHOD(SetDrawingEffect)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Set application-defined drawing effect.
</summary>
<param name="drawingEffect">Pointer to an application-defined drawing effect.</param>
<param name="textRange">Text range to which this change applies.</param>
<returns>
Standard HRESULT error code.
</returns>
<remarks>
This drawing effect is associated with the specified range and will be passed back
to the application via the callback when the range is drawn at drawing time.
</remarks>
```

<a id="sym-2060492"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 3774 · prototype

```
STDMETHOD(SetInlineObject)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Set inline object.
</summary>
<param name="inlineObject">Pointer to an application-implemented inline object.</param>
<param name="textRange">Text range to which this change applies.</param>
<returns>
Standard HRESULT error code.
</returns>
<remarks>
This inline object applies to the specified range and will be passed back
to the application via the DrawInlineObject callback when the range is drawn.
Any text in that range will be suppressed.
</remarks>
```

<a id="sym-2060493"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 3787 · prototype

```
STDMETHOD(SetTypography)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Set font typography features.
</summary>
<param name="typography">Pointer to font typography setting.</param>
<param name="textRange">Text range to which this change applies.</param>
<returns>
Standard HRESULT error code.
</returns>
```

<a id="sym-2060494"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 3800 · prototype

```
STDMETHOD(SetLocaleName)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Set locale name.
</summary>
<param name="localeName">Locale name</param>
<param name="textRange">Text range to which this change applies.</param>
<returns>
Standard HRESULT error code.
</returns>
```

<a id="sym-2060495"></a>

## STDMETHOD_

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 3808 · prototype

```
STDMETHOD_(FLOAT,GetMaxWidth)
```

[Одноимённые определения макроса](macros.md#macro-1838)

Комментарий исходника

```
<summary>
Get layout maximum width
</summary>
```

<a id="sym-2060496"></a>

## STDMETHOD_

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 3813 · prototype

```
STDMETHOD_(FLOAT,GetMaxHeight)
```

[Одноимённые определения макроса](macros.md#macro-1838)

Комментарий исходника

```
<summary>
Get layout maximum height
</summary>
```

<a id="sym-2060497"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 3824 · prototype

```
STDMETHOD(GetFontCollection)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Get the font collection where the current position is at.
</summary>
<param name="currentPosition">The current text position.</param>
<param name="fontCollection">The current font collection</param>
<param name="textRange">Text range to which this change applies.</param>
<returns>
Standard HRESULT error code.
</returns>
```

<a id="sym-2060498"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 3839 · prototype

```
STDMETHOD(GetFontFamilyNameLength)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Get the length of the font family name where the current position is at.
</summary>
<param name="currentPosition">The current text position.</param>
<param name="nameLength">Size of the character array in character count not including the terminated NULL character.</param>
<param name="textRange">The position range of the current format.</param>
<returns>
Standard HRESULT error code.
</returns>
```

<a id="sym-2060499"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 3855 · prototype

```
STDMETHOD(GetFontFamilyName)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Copy the font family name where the current position is at.
</summary>
<param name="currentPosition">The current text position.</param>
<param name="fontFamilyName">Character array that receives the current font family name</param>
<param name="nameSize">Size of the character array in character count including the terminated NULL character.</param>
<param name="textRange">The position range of the current format.</param>
<returns>
Standard HRESULT error code.
</returns>
```

<a id="sym-2060500"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 3871 · prototype

```
STDMETHOD(GetFontWeight)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Get the font weight where the current position is at.
</summary>
<param name="currentPosition">The current text position.</param>
<param name="fontWeight">The current font weight</param>
<param name="textRange">The position range of the current format.</param>
<returns>
Standard HRESULT error code.
</returns>
```

<a id="sym-2060501"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 3886 · prototype

```
STDMETHOD(GetFontStyle)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Get the font style where the current position is at.
</summary>
<param name="currentPosition">The current text position.</param>
<param name="fontStyle">The current font style</param>
<param name="textRange">The position range of the current format.</param>
<returns>
Standard HRESULT error code.
</returns>
```

<a id="sym-2060502"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 3901 · prototype

```
STDMETHOD(GetFontStretch)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Get the font stretch where the current position is at.
</summary>
<param name="currentPosition">The current text position.</param>
<param name="fontStretch">The current font stretch</param>
<param name="textRange">The position range of the current format.</param>
<returns>
Standard HRESULT error code.
</returns>
```

<a id="sym-2060503"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 3916 · prototype

```
STDMETHOD(GetFontSize)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Get the font em height where the current position is at.
</summary>
<param name="currentPosition">The current text position.</param>
<param name="fontSize">The current font em height</param>
<param name="textRange">The position range of the current format.</param>
<returns>
Standard HRESULT error code.
</returns>
```

<a id="sym-2060504"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 3931 · prototype

```
STDMETHOD(GetUnderline)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Get the underline presence where the current position is at.
</summary>
<param name="currentPosition">The current text position.</param>
<param name="hasUnderline">The Boolean flag indicates whether text is underlined.</param>
<param name="textRange">The position range of the current format.</param>
<returns>
Standard HRESULT error code.
</returns>
```

<a id="sym-2060505"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 3946 · prototype

```
STDMETHOD(GetStrikethrough)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Get the strikethrough presence where the current position is at.
</summary>
<param name="currentPosition">The current text position.</param>
<param name="hasStrikethrough">The Boolean flag indicates whether text has strikethrough.</param>
<param name="textRange">The position range of the current format.</param>
<returns>
Standard HRESULT error code.
</returns>
```

<a id="sym-2060506"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 3961 · prototype

```
STDMETHOD(GetDrawingEffect)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Get the application-defined drawing effect where the current position is at.
</summary>
<param name="currentPosition">The current text position.</param>
<param name="drawingEffect">The current application-defined drawing effect.</param>
<param name="textRange">The position range of the current format.</param>
<returns>
Standard HRESULT error code.
</returns>
```

<a id="sym-2060507"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 3976 · prototype

```
STDMETHOD(GetInlineObject)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Get the inline object at the given position.
</summary>
<param name="currentPosition">The given text position.</param>
<param name="inlineObject">The inline object.</param>
<param name="textRange">The position range of the current format.</param>
<returns>
Standard HRESULT error code.
</returns>
```

<a id="sym-2060508"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 3991 · prototype

```
STDMETHOD(GetTypography)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Get the typography setting where the current position is at.
</summary>
<param name="currentPosition">The current text position.</param>
<param name="typography">The current typography setting.</param>
<param name="textRange">The position range of the current format.</param>
<returns>
Standard HRESULT error code.
</returns>
```

<a id="sym-2060509"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 4006 · prototype

```
STDMETHOD(GetLocaleNameLength)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Get the length of the locale name where the current position is at.
</summary>
<param name="currentPosition">The current text position.</param>
<param name="nameLength">Size of the character array in character count not including the terminated NULL character.</param>
<param name="textRange">The position range of the current format.</param>
<returns>
Standard HRESULT error code.
</returns>
```

<a id="sym-2060510"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 4022 · prototype

```
STDMETHOD(GetLocaleName)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Get the locale name where the current position is at.
</summary>
<param name="currentPosition">The current text position.</param>
<param name="localeName">Character array that receives the current locale name</param>
<param name="nameSize">Size of the character array in character count including the terminated NULL character.</param>
<param name="textRange">The position range of the current format.</param>
<returns>
Standard HRESULT error code.
</returns>
```

<a id="sym-2060511"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 4041 · prototype

```
STDMETHOD(Draw)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Initiate drawing of the text.
</summary>
<param name="clientDrawingContext">An application defined value
included in rendering callbacks.</param>
<param name="renderer">The set of application-defined callbacks that do
the actual rendering.</param>
<param name="originX">X-coordinate of the layout's left side.</param>
<param name="originY">Y-coordinate of the layout's top side.</param>
<returns>
Standard HRESULT error code.
</returns>
```

<a id="sym-2060512"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 4064 · prototype

```
STDMETHOD(GetLineMetrics)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
GetLineMetrics returns properties of each line.
</summary>
<param name="lineMetrics">The array to fill with line information.</param>
<param name="maxLineCount">The maximum size of the lineMetrics array.</param>
<param name="actualLineCount">The actual size of the lineMetrics
array that is needed.</param>
<returns>
Standard HRESULT error code.
</returns>
<remarks>
If maxLineCount is not large enough E_NOT_SUFFICIENT_BUFFER,
which is equivalent to HRESULT_FROM_WIN32(ERROR_INSUFFICIENT_BUFFER),
is returned and *actualLineCount is set to the number of lines
needed.
</remarks>
```

<a id="sym-2060513"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 4083 · prototype

```
STDMETHOD(GetMetrics)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
GetMetrics retrieves overall metrics for the formatted string.
</summary>
<param name="textMetrics">The returned metrics.</param>
<returns>
Standard HRESULT error code.
</returns>
<remarks>
Drawing effects like underline and strikethrough do not contribute
to the text size, which is essentially the sum of advance widths and
line heights. Additionally, visible swashes and other graphic
adornments may extend outside the returned width and height.
</remarks>
```

<a id="sym-2060514"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 4100 · prototype

```
STDMETHOD(GetOverhangMetrics)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
GetOverhangMetrics returns the overhangs (in DIPs) of the layout and all
objects contained in it, including text glyphs and inline objects.
</summary>
<param name="overhangs">Overshoots of visible extents (in DIPs) outside the layout.</param>
<returns>
Standard HRESULT error code.
</returns>
<remarks>
Any underline and strikethrough do not contribute to the black box
determination, since these are actually drawn by the renderer, which
is allowed to draw them in any variety of styles.
</remarks>
```

<a id="sym-2060515"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 4119 · prototype

```
STDMETHOD(GetClusterMetrics)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Retrieve logical properties and measurement of each cluster.
</summary>
<param name="clusterMetrics">The array to fill with cluster information.</param>
<param name="maxClusterCount">The maximum size of the clusterMetrics array.</param>
<param name="actualClusterCount">The actual size of the clusterMetrics array that is needed.</param>
<returns>
Standard HRESULT error code.
</returns>
<remarks>
If maxClusterCount is not large enough E_NOT_SUFFICIENT_BUFFER,
which is equivalent to HRESULT_FROM_WIN32(ERROR_INSUFFICIENT_BUFFER),
is returned and *actualClusterCount is set to the number of clusters
needed.
</remarks>
```

<a id="sym-2060516"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 4133 · prototype

```
STDMETHOD(DetermineMinWidth)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Determines the minimum possible width the layout can be set to without
emergency breaking between the characters of whole words.
</summary>
<param name="minWidth">Minimum width.</param>
<returns>
Standard HRESULT error code.
</returns>
```

<a id="sym-2060517"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 4157 · prototype

```
STDMETHOD(HitTestPoint)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Given a coordinate (in DIPs) relative to the top-left of the layout box,
this returns the corresponding hit-test metrics of the text string where
the hit-test has occurred. This is useful for mapping mouse clicks to caret
positions. When the given coordinate is outside the text string, the function
sets the output value *isInside to false but returns the nearest character
position.
</summary>
<param name="pointX">X coordinate to hit-test, relative to the top-left location of the layout box.</param>
<param name="pointY">Y coordinate to hit-test, relative to the top-left location of the layout box.</param>
<param name="isTrailingHit">Output flag indicating whether the hit-test location is at the leading or the trailing
side of the character. When the output *isInside value is set to false, this value is set according to the output
*position value to represent the edge closest to the hit-test location. </param>
<param name="isInside">Output flag indicating whether the hit-test location is inside the text string.
When false, the position nearest the text's edge is returned.</param>
<param name="hitTestMetrics">Output geometry fully enclosing the hit-test location. When the output *isInside value
is set to false, this structure represents the geometry enclosing the edge closest to the hit-test location.</param>
<returns>
Standard HRESULT error code.
</returns>
```

<a id="sym-2060518"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 4192 · prototype

```
STDMETHOD(HitTestTextPosition)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Given a text position and whether the caret is on the leading or trailing
edge of that position, this returns the corresponding coordinate (in DIPs)
relative to the top-left of the layout box. This is most useful for drawing
the caret's current position, but it could also be used to anchor an IME to the
typed text or attach a floating menu near the point of interest. It may also be
used to programmatically obtain the geometry of a particular text position
for UI automation.
</summary>
<param name="textPosition">Text position to get the coordinate of.</param>
<param name="isTrailingHit">Flag indicating whether the location is of the leading or the trailing side of the specified text position. </param>
<param name="pointX">Output caret X, relative to the top-left of the layout box.</param>
<param name="pointY">Output caret Y, relative to the top-left of the layout box.</param>
<param name="hitTestMetrics">Output geometry fully enclosing the specified text position.</param>
<returns>
Standard HRESULT error code.
</returns>
<remarks>
When drawing a caret at the returned X,Y, it should should be centered on X
and drawn from the Y coordinate down. The height will be the size of the
hit-tested text (which can vary in size within a line).
Reading direction also affects which side of the character the caret is drawn.
However, the returned X coordinate will be correct for either case.
You can get a text length back that is larger than a single character.
This happens for complex scripts when multiple characters form a single cluster,
when diacritics join their base character, or when you test a surrogate pair.
</remarks>
```

<a id="sym-2060519"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 4240 · prototype

```
STDMETHOD(HitTestTextRange)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
The application calls this function to get a set of hit-test metrics
corresponding to a range of text positions. The main usage for this
is to draw highlighted selection of the text string.

The function returns E_NOT_SUFFICIENT_BUFFER, which is equivalent to
HRESULT_FROM_WIN32(ERROR_INSUFFICIENT_BUFFER), when the buffer size of
hitTestMetrics is too small to hold all the regions calculated by the
function. In such situation, the function sets the output value
*actualHitTestMetricsCount to the number of geometries calculated.
The application is responsible to allocate a new buffer of greater
size and call the function again.

A good value to use as an initial value for maxHitTestMetricsCount may
be calculated from the following equation:
maxHitTestMetricsCount = lineCount * maxBidiReorderingDepth

where lineCount is obtained from the value of the output argument
*actualLineCount from the function IDWriteTextLayout::GetLineMetrics,
and the maxBidiReorderingDepth value from the DWRITE_TEXT_METRICS
structure of the output argument *textMetrics from the function
IDWriteFactory::CreateTextLayout.
</summary>
<param name="textPosition">First text position of the specified range.</param>
<param name="textLength">Number of positions of the specified range.</param>
<param name="originX">Offset of the X origin (left of the layout box) which is added to each of the hit-test metrics returned.</param>
<param name="originY">Offset of the Y origin (top of the layout box) which is added to each of the hit-test metrics returned.</param>
<param name="hitTestMetrics">Pointer to a buffer of the output geometry fully enclosing the specified position range.</param>
<param name="maxHitTestMetricsCount">Maximum number of distinct metrics it could hold in its buffer memory.</param>
<param name="actualHitTestMetricsCount">Actual number of metrics returned or needed.</param>
<returns>
Standard HRESULT error code.
</returns>
<remarks>
There are no gaps in the returned metrics. While there could be visual gaps,
depending on bidi ordering, each range is contiguous and reports all the text,
including any hidden characters and trimmed text.
The height of each returned range will be the same within each line, regardless
of how the font sizes vary.
</remarks>
```

<a id="sym-2060520"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 4275 · prototype

```
STDMETHOD(DrawGlyphRun)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Draws a run of glyphs to the bitmap.
</summary>
<param name="baselineOriginX">Horizontal position of the baseline origin, in DIPs, relative to the upper-left corner of the DIB.</param>
<param name="baselineOriginY">Vertical position of the baseline origin, in DIPs, relative to the upper-left corner of the DIB.</param>
<param name="measuringMode">Specifies measuring method for glyphs in the run.
Renderer implementations may choose different rendering modes for different measuring methods, for example
DWRITE_RENDERING_MODE_CLEARTYPE_NATURAL for DWRITE_MEASURING_MODE_NATURAL,
DWRITE_RENDERING_MODE_CLEARTYPE_GDI_CLASSIC for DWRITE_MEASURING_MODE_GDI_CLASSIC, and
DWRITE_RENDERING_MODE_CLEARTYPE_GDI_NATURAL for DWRITE_MEASURING_MODE_GDI_NATURAL.
</param>
<param name="glyphRun">Structure containing the properties of the glyph run.</param>
<param name="renderingParams">Object that controls rendering behavior.</param>
<param name="textColor">Specifies the foreground color of the text.</param>
<param name="blackBoxRect">Optional rectangle that receives the bounding box (in pixels not DIPs) of all the pixels affected by
drawing the glyph run. The black box rectangle may extend beyond the dimensions of the bitmap.</param>
<returns>
Standard HRESULT error code.
</returns>
```

<a id="sym-2060521"></a>

## STDMETHOD_

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 4297 · prototype

```
STDMETHOD_(HDC,GetMemoryDC)
```

[Одноимённые определения макроса](macros.md#macro-1838)

Комментарий исходника

```
<summary>
Gets a handle to the memory device context.
</summary>
<returns>
Returns the device context handle.
</returns>
<remarks>
An application can use the device context to draw using GDI functions. An application can obtain the bitmap handle
(HBITMAP) by calling GetCurrentObject. An application that wants information about the underlying bitmap, including
a pointer to the pixel data, can call GetObject to fill in a DIBSECTION structure. The bitmap is always a 32-bit
top-down DIB.
</remarks>
```

<a id="sym-2060522"></a>

## STDMETHOD_

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 4306 · prototype

```
STDMETHOD_(FLOAT,GetPixelsPerDip)
```

[Одноимённые определения макроса](macros.md#macro-1838)

Комментарий исходника

```
<summary>
Gets the number of bitmap pixels per DIP. A DIP (device-independent pixel) is 1/96 inch so this value is the number
if pixels per inch divided by 96.
</summary>
<returns>
Returns the number of bitmap pixels per DIP.
</returns>
```

<a id="sym-2060523"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 4316 · prototype

```
STDMETHOD(SetPixelsPerDip)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Sets the number of bitmap pixels per DIP. A DIP (device-independent pixel) is 1/96 inch so this value is the number
if pixels per inch divided by 96.
</summary>
<param name="pixelsPerDip">Specifies the number of pixels per DIP.</param>
<returns>
Standard HRESULT error code.
</returns>
```

<a id="sym-2060524"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 4329 · prototype

```
STDMETHOD(GetCurrentTransform)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Gets the transform that maps abstract coordinate to DIPs. By default this is the identity
transform. Note that this is unrelated to the world transform of the underlying device
context.
</summary>
<param name="transform">Receives the transform.</param>
<returns>
Standard HRESULT error code.
</returns>
```

<a id="sym-2060525"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 4342 · prototype

```
STDMETHOD(SetCurrentTransform)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Sets the transform that maps abstract coordinate to DIPs. This does not affect the world
transform of the underlying device context.
</summary>
<param name="transform">Specifies the new transform. This parameter can be NULL, in which
case the identity transform is implied.</param>
<returns>
Standard HRESULT error code.
</returns>
```

<a id="sym-2060526"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 4353 · prototype

```
STDMETHOD(GetSize)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Gets the dimensions of the bitmap.
</summary>
<param name="size">Receives the size of the bitmap in pixels.</param>
<returns>
Standard HRESULT error code.
</returns>
```

<a id="sym-2060527"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 4365 · prototype

```
STDMETHOD(Resize)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Resizes the bitmap.
</summary>
<param name="width">New bitmap width, in pixels.</param>
<param name="height">New bitmap height, in pixels.</param>
<returns>
Standard HRESULT error code.
</returns>
```

<a id="sym-2060528"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 4384 · prototype

```
STDMETHOD(CreateFontFromLOGFONT)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Creates a font object that matches the properties specified by the LOGFONT structure.
</summary>
<param name="logFont">Structure containing a GDI-compatible font description.</param>
<param name="font">Receives a newly created font object if successful, or NULL in case of error.</param>
<returns>
Standard HRESULT error code.
</returns>
```

<a id="sym-2060529"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 4399 · prototype

```
STDMETHOD(ConvertFontToLOGFONT)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Initializes a LOGFONT structure based on the GDI-compatible properties of the specified font.
</summary>
<param name="font">Specifies a font in the system font collection.</param>
<param name="logFont">Structure that receives a GDI-compatible font description.</param>
<param name="isSystemFont">Contains TRUE if the specified font object is part of the system font collection
or FALSE otherwise.</param>
<returns>
Standard HRESULT error code.
</returns>
```

<a id="sym-2060530"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 4413 · prototype

```
STDMETHOD(ConvertFontFaceToLOGFONT)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Initializes a LOGFONT structure based on the GDI-compatible properties of the specified font.
</summary>
<param name="font">Specifies a font face.</param>
<param name="logFont">Structure that receives a GDI-compatible font description.</param>
<returns>
Standard HRESULT error code.
</returns>
```

<a id="sym-2060531"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 4428 · prototype

```
STDMETHOD(CreateFontFaceFromHdc)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Creates a font face object that corresponds to the currently selected HFONT.
</summary>
<param name="hdc">Handle to a device context into which a font has been selected. It is assumed that the client
has already performed font mapping and that the font selected into the DC is the actual font that would be used
for rendering glyphs.</param>
<param name="fontFace">Contains the newly created font face object, or NULL in case of failure.</param>
<returns>
Standard HRESULT error code.
</returns>
```

<a id="sym-2060532"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 4440 · prototype

```
STDMETHOD(CreateBitmapRenderTarget)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Creates an object that encapsulates a bitmap and memory DC which can be used for rendering glyphs.
</summary>
<param name="hdc">Optional device context used to create a compatible memory DC.</param>
<param name="width">Width of the bitmap.</param>
<param name="height">Height of the bitmap.</param>
<param name="renderTarget">Receives a pointer to the newly created render target.</param>
```

<a id="sym-2060533"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 4488 · prototype

```
STDMETHOD(GetAlphaTextureBounds)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Gets the bounding rectangle of the physical pixels affected by the glyph run.
</summary>
<param name="textureType">Specifies the type of texture requested. If a bi-level texture is requested, the
bounding rectangle includes only bi-level glyphs. Otherwise, the bounding rectangle includes only anti-aliased
glyphs.</param>
<param name="textureBounds">Receives the bounding rectangle, or an empty rectangle if there are no glyphs
if the specified type.</param>
<returns>
Standard HRESULT error code.
</returns>
```

<a id="sym-2060534"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 4506 · prototype

```
STDMETHOD(CreateAlphaTexture)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Creates an alpha texture of the specified type.
</summary>
<param name="textureType">Specifies the type of texture requested. If a bi-level texture is requested, the
texture contains only bi-level glyphs. Otherwise, the texture contains only anti-aliased glyphs.</param>
<param name="textureBounds">Specifies the bounding rectangle of the texture, which can be different than
the bounding rectangle returned by GetAlphaTextureBounds.</param>
<param name="alphaValues">Receives the array of alpha values.</param>
<param name="bufferSize">Size of the alphaValues array. The minimum size depends on the dimensions of the
rectangle and the type of texture requested.</param>
<returns>
Standard HRESULT error code.
</returns>
```

<a id="sym-2060535"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 4522 · prototype

```
STDMETHOD(GetAlphaBlendParams)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Gets properties required for ClearType blending.
</summary>
<param name="renderingParams">Rendering parameters object. In most cases, the values returned in the output
parameters are based on the properties of this object. The exception is if a GDI-compatible rendering mode
is specified.</param>
<param name="blendGamma">Receives the gamma value to use for gamma correction.</param>
<param name="blendEnhancedContrast">Receives the enhanced contrast value.</param>
<param name="blendClearTypeLevel">Receives the ClearType level.</param>
```

<a id="sym-2060536"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 4546 · prototype

```
STDMETHOD(GetSystemFontCollection)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Gets a font collection representing the set of installed fonts.
</summary>
<param name="fontCollection">Receives a pointer to the system font collection object, or NULL in case of failure.</param>
<param name="checkForUpdates">If this parameter is nonzero, the function performs an immediate check for changes to the set of
installed fonts. If this parameter is FALSE, the function will still detect changes if the font cache service is running, but
there may be some latency. For example, an application might specify TRUE if it has itself just installed a font and wants to
be sure the font collection contains that font.</param>
<returns>
Standard HRESULT error code.
</returns>
```

<a id="sym-2060537"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 4562 · prototype

```
STDMETHOD(CreateCustomFontCollection)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Creates a font collection using a custom font collection loader.
</summary>
<param name="collectionLoader">Application-defined font collection loader, which must have been previously
registered using RegisterFontCollectionLoader.</param>
<param name="collectionKey">Key used by the loader to identify a collection of font files.</param>
<param name="collectionKeySize">Size in bytes of the collection key.</param>
<param name="fontCollection">Receives a pointer to the system font collection object, or NULL in case of failure.</param>
<returns>
Standard HRESULT error code.
</returns>
```

<a id="sym-2060538"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 4576 · prototype

```
STDMETHOD(RegisterFontCollectionLoader)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Registers a custom font collection loader with the factory object.
</summary>
<param name="fontCollectionLoader">Application-defined font collection loader.</param>
<returns>
Standard HRESULT error code.
</returns>
```

<a id="sym-2060539"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 4587 · prototype

```
STDMETHOD(UnregisterFontCollectionLoader)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Unregisters a custom font collection loader that was previously registered using RegisterFontCollectionLoader.
</summary>
<param name="fontCollectionLoader">Application-defined font collection loader.</param>
<returns>
Standard HRESULT error code.
</returns>
```

<a id="sym-2060540"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 4604 · prototype

```
STDMETHOD(CreateFontFileReference)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
CreateFontFileReference creates a font file reference object from a local font file.
</summary>
<param name="filePath">Absolute file path. Subsequent operations on the constructed object may fail
if the user provided filePath doesn't correspond to a valid file on the disk.</param>
<param name="lastWriteTime">Last modified time of the input file path. If the parameter is omitted,
the function will access the font file to obtain its last write time, so the clients are encouraged to specify this value
to avoid extra disk access. Subsequent operations on the constructed object may fail
if the user provided lastWriteTime doesn't match the file on the disk.</param>
<param name="fontFile">Contains newly created font file reference object, or NULL in case of failure.</param>
<returns>
Standard HRESULT error code.
</returns>
```

<a id="sym-2060541"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 4629 · prototype

```
STDMETHOD(CreateCustomFontFileReference)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
CreateCustomFontFileReference creates a reference to an application specific font file resource.
This function enables an application or a document to use a font without having to install it on the system.
The fontFileReferenceKey has to be unique only in the scope of the fontFileLoader used in this call.
</summary>
<param name="fontFileReferenceKey">Font file reference key that uniquely identifies the font file resource
during the lifetime of fontFileLoader.</param>
<param name="fontFileReferenceKeySize">Size of font file reference key in bytes.</param>
<param name="fontFileLoader">Font file loader that will be used by the font system to load data from the file identified by
fontFileReferenceKey.</param>
<param name="fontFile">Contains the newly created font file object, or NULL in case of failure.</param>
<returns>
Standard HRESULT error code.
</returns>
<remarks>
This function is provided for cases when an application or a document needs to use a font
without having to install it on the system. fontFileReferenceKey has to be unique only in the scope
of the fontFileLoader used in this call.
</remarks>
```

<a id="sym-2060542"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 4650 · prototype

```
STDMETHOD(CreateFontFace)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Creates a font face object.
</summary>
<param name="fontFaceType">The file format of the font face.</param>
<param name="numberOfFiles">The number of font files require to represent the font face.</param>
<param name="fontFiles">Font files representing the font face. Since IDWriteFontFace maintains its own references
to the input font file objects, it's OK to release them after this call.</param>
<param name="faceIndex">The zero based index of a font face in cases when the font files contain a collection of font faces.
If the font files contain a single face, this value should be zero.</param>
<param name="fontFaceSimulationFlags">Font face simulation flags for algorithmic emboldening and italicization.</param>
<param name="fontFace">Contains the newly created font face object, or NULL in case of failure.</param>
<returns>
Standard HRESULT error code.
</returns>
```

<a id="sym-2060543"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 4666 · prototype

```
STDMETHOD(CreateRenderingParams)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Creates a rendering parameters object with default settings for the primary monitor.
</summary>
<param name="renderingParams">Holds the newly created rendering parameters object, or NULL in case of failure.</param>
<returns>
Standard HRESULT error code.
</returns>
```

<a id="sym-2060544"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 4678 · prototype

```
STDMETHOD(CreateMonitorRenderingParams)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Creates a rendering parameters object with default settings for the specified monitor.
</summary>
<param name="monitor">The monitor to read the default values from.</param>
<param name="renderingParams">Holds the newly created rendering parameters object, or NULL in case of failure.</param>
<returns>
Standard HRESULT error code.
</returns>
```

<a id="sym-2060545"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 4695 · prototype

```
STDMETHOD(CreateCustomRenderingParams)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Creates a rendering parameters object with the specified properties.
</summary>
<param name="gamma">The gamma value used for gamma correction, which must be greater than zero and cannot exceed 256.</param>
<param name="enhancedContrast">The amount of contrast enhancement, zero or greater.</param>
<param name="clearTypeLevel">The degree of ClearType level, from 0.0f (no ClearType) to 1.0f (full ClearType).</param>
<param name="pixelGeometry">The geometry of a device pixel.</param>
<param name="renderingMode">Method of rendering glyphs. In most cases, this should be DWRITE_RENDERING_MODE_DEFAULT to automatically use an appropriate mode.</param>
<param name="renderingParams">Holds the newly created rendering parameters object, or NULL in case of failure.</param>
<returns>
Standard HRESULT error code.
</returns>
```

<a id="sym-2060546"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 4723 · prototype

```
STDMETHOD(RegisterFontFileLoader)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Registers a font file loader with DirectWrite.
</summary>
<param name="fontFileLoader">Pointer to the implementation of the IDWriteFontFileLoader for a particular file resource type.</param>
<returns>
Standard HRESULT error code.
</returns>
<remarks>
This function registers a font file loader with DirectWrite.
Font file loader interface handles loading font file resources of a particular type from a key.
The font file loader interface is recommended to be implemented by a singleton object.
A given instance can only be registered once.
Succeeding attempts will return an error that it has already been registered.
IMPORTANT: font file loader implementations must not register themselves with DirectWrite
inside their constructors and must not unregister themselves in their destructors, because
registration and unregistraton operations increment and decrement the object reference count respectively.
Instead, registration and unregistration of font file loaders with DirectWrite should be performed
outside of the font file loader implementation as a separate step.
</remarks>
```

<a id="sym-2060547"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 4745 · prototype

```
STDMETHOD(UnregisterFontFileLoader)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Unregisters a font file loader that was previously registered with the DirectWrite font system using RegisterFontFileLoader.
</summary>
<param name="fontFileLoader">Pointer to the file loader that was previously registered with the DirectWrite font system using RegisterFontFileLoader.</param>
<returns>
This function will succeed if the user loader is requested to be removed.
It will fail if the pointer to the file loader identifies a standard DirectWrite loader,
or a loader that is never registered or has already been unregistered.
</returns>
<remarks>
This function unregisters font file loader callbacks with the DirectWrite font system.
The font file loader interface is recommended to be implemented by a singleton object.
IMPORTANT: font file loader implementations must not register themselves with DirectWrite
inside their constructors and must not unregister themselves in their destructors, because
registration and unregistraton operations increment and decrement the object reference count respectively.
Instead, registration and unregistration of font file loaders with DirectWrite should be performed
outside of the font file loader implementation as a separate step.
</remarks>
```

<a id="sym-2060548"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 4763 · prototype

```
STDMETHOD(CreateTextFormat)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Create a text format object used for text layout.
</summary>
<param name="fontFamilyName">Name of the font family</param>
<param name="fontCollection">Font collection. NULL indicates the system font collection.</param>
<param name="fontWeight">Font weight</param>
<param name="fontStyle">Font style</param>
<param name="fontStretch">Font stretch</param>
<param name="fontSize">Logical size of the font in DIP units. A DIP ("device-independent pixel") equals 1/96 inch.</param>
<param name="localeName">Locale name</param>
<param name="textFormat">Contains newly created text format object, or NULL in case of failure.</param>
<returns>
Standard HRESULT error code.
</returns>
```

<a id="sym-2060549"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 4781 · prototype

```
STDMETHOD(CreateTypography)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Create a typography object used in conjunction with text format for text layout.
</summary>
<param name="typography">Contains newly created typography object, or NULL in case of failure.</param>
<returns>
Standard HRESULT error code.
</returns>
```

<a id="sym-2060550"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 4792 · prototype

```
STDMETHOD(GetGdiInterop)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Create an object used for interoperability with GDI.
</summary>
<param name="gdiInterop">Receives the GDI interop object if successful, or NULL in case of failure.</param>
<returns>
Standard HRESULT error code.
</returns>
```

<a id="sym-2060551"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 4810 · prototype

```
STDMETHOD(CreateTextLayout)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
CreateTextLayout takes a string, format, and associated constraints
and produces and object representing the fully analyzed
and formatted result.
</summary>
<param name="string">The string to layout.</param>
<param name="stringLength">The length of the string.</param>
<param name="textFormat">The format to apply to the string.</param>
<param name="maxWidth">Width of the layout box.</param>
<param name="maxHeight">Height of the layout box.</param>
<param name="textLayout">The resultant object.</param>
<returns>
Standard HRESULT error code.
</returns>
```

<a id="sym-2060552"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 4843 · prototype

```
STDMETHOD(CreateGdiCompatibleTextLayout)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
CreateGdiCompatibleTextLayout takes a string, format, and associated constraints
and produces and object representing the result formatted for a particular display resolution
and measuring method. The resulting text layout should only be used for the intended resolution,
and for cases where text scalability is desired, CreateTextLayout should be used instead.
</summary>
<param name="string">The string to layout.</param>
<param name="stringLength">The length of the string.</param>
<param name="textFormat">The format to apply to the string.</param>
<param name="layoutWidth">Width of the layout box.</param>
<param name="layoutHeight">Height of the layout box.</param>
<param name="pixelsPerDip">Number of physical pixels per DIP. For example, if rendering onto a 96 DPI device then pixelsPerDip
is 1. If rendering onto a 120 DPI device then pixelsPerDip is 120/96.</param>
<param name="transform">Optional transform applied to the glyphs and their positions. This transform is applied after the
scaling specified the font size and pixelsPerDip.</param>
<param name="useGdiNatural">
When set to FALSE, instructs the text layout to use the same metrics as GDI aliased text.
When set to TRUE, instructs the text layout to use the same metrics as text measured by GDI using a font
created with CLEARTYPE_NATURAL_QUALITY.
</param>
<param name="textLayout">The resultant object.</param>
<returns>
Standard HRESULT error code.
</returns>
```

<a id="sym-2060553"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 4865 · prototype

```
STDMETHOD(CreateEllipsisTrimmingSign)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
The application may call this function to create an inline object for trimming, using an ellipsis as the omission sign.
The ellipsis will be created using the current settings of the format, including base font, style, and any effects.
Alternate omission signs can be created by the application by implementing IDWriteInlineObject.
</summary>
<param name="textFormat">Text format used as a template for the omission sign.</param>
<param name="trimmingSign">Created omission sign.</param>
<returns>
Standard HRESULT error code.
</returns>
```

<a id="sym-2060554"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 4877 · prototype

```
STDMETHOD(CreateTextAnalyzer)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Return an interface to perform text analysis with.
</summary>
<param name="textAnalyzer">The resultant object.</param>
<returns>
Standard HRESULT error code.
</returns>
```

<a id="sym-2060555"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 4890 · prototype

```
STDMETHOD(CreateNumberSubstitution)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Creates a number substitution object using a locale name,
substitution method, and whether to ignore user overrides (uses NLS
defaults for the given culture instead).
</summary>
<param name="substitutionMethod">Method of number substitution to use.</param>
<param name="localeName">Which locale to obtain the digits from.</param>
<param name="ignoreUserOverride">Ignore the user's settings and use the locale defaults</param>
<param name="numberSubstitution">Receives a pointer to the newly created object.</param>
```

<a id="sym-2060556"></a>

## STDMETHOD

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 4915 · prototype

```
STDMETHOD(CreateGlyphRunAnalysis)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
<summary>
Creates a glyph run analysis object, which encapsulates information
used to render a glyph run.
</summary>
<param name="glyphRun">Structure specifying the properties of the glyph run.</param>
<param name="pixelsPerDip">Number of physical pixels per DIP. For example, if rendering onto a 96 DPI bitmap then pixelsPerDip
is 1. If rendering onto a 120 DPI bitmap then pixelsPerDip is 120/96.</param>
<param name="transform">Optional transform applied to the glyphs and their positions. This transform is applied after the
scaling specified the emSize and pixelsPerDip.</param>
<param name="renderingMode">Specifies the rendering mode, which must be one of the raster rendering modes (i.e., not default
and not outline).</param>
<param name="measuringMode">Specifies the method to measure glyphs.</param>
<param name="baselineOriginX">Horizontal position of the baseline origin, in DIPs.</param>
<param name="baselineOriginY">Vertical position of the baseline origin, in DIPs.</param>
<param name="glyphRunAnalysis">Receives a pointer to the newly created object.</param>
<returns>
Standard HRESULT error code.
</returns>
```

<a id="sym-2060557"></a>

## DWriteCreateFactory

Source/ThirdParty/Windows/DirectX/include/DWrite.h, строка 4947 · prototype

```
EXTERN_C HRESULT DWRITE_EXPORT DWriteCreateFactory(__in DWRITE_FACTORY_TYPE factoryType,__in REFIID iid,__out IUnknown ** factory)
```

Комментарий исходника

```
<summary>
Creates a DirectWrite factory object that is used for subsequent creation of individual DirectWrite objects.
</summary>
<param name="factoryType">Identifies whether the factory object will be shared or isolated.</param>
<param name="iid">Identifies the DirectWrite factory interface, such as __uuidof(IDWriteFactory).</param>
<param name="factory">Receives the DirectWrite factory object.</param>
<returns>
Standard HRESULT error code.
</returns>
<remarks>
Obtains DirectWrite factory object that is used for subsequent creation of individual DirectWrite classes.
DirectWrite factory contains internal state such as font loader registration and cached font data.
In most cases it is recommended to use the shared factory object, because it allows multiple components
that use DirectWrite to share internal DirectWrite state and reduce memory usage.
However, there are cases when it is desirable to reduce the impact of a component,
such as a plug-in from an untrusted source, on the rest of the process by sandboxing and isolating it
from the rest of the process components. In such cases, it is recommended to use an isolated factory for the sandboxed
component.
</remarks>
```

<a id="sym-2060558"></a>

## DECLARE_HANDLE

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 216 · prototype

```
DECLARE_HANDLE(HMONITOR)
```

[Одноимённые определения макроса](macros.md#macro-320)

<a id="sym-2060559"></a>

## SetPrivateDataInterface

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 324 · prototype

```
HRESULT STDMETHODCALLTYPE SetPrivateDataInterface(_In_ REFGUID Name,_In_opt_ const IUnknown * pUnknown)
```

Явное объявление · строки 324–324

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060560"></a>

## GetPrivateData

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 330 · prototype

```
HRESULT STDMETHODCALLTYPE GetPrivateData(_In_ REFGUID Name,_Inout_ UINT * pDataSize,_Out_writes_bytes_ (* pDataSize)void * pData)
```

Явное объявление · строки 330–330

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060561"></a>

## GetParent

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 338 · prototype

```
HRESULT STDMETHODCALLTYPE GetParent(_In_ REFIID riid,_COM_Outptr_ void ** ppParent)
```

Явное объявление · строки 338–338

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060562"></a>

## IDXGIObjectVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 353 · prototype

```
BEGIN_INTERFACE IDXGIObjectVtbl::HRESULT(STDMETHODCALLTYPE * QueryInterface)
```

Явное объявление · строки 353–353

```
353 Объявляет указатель на функцию в поле QueryInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060563"></a>

## IDXGIObjectVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 359 · prototype

```
IDXGIObjectVtbl::ULONG(STDMETHODCALLTYPE * AddRef)
```

Явное объявление · строки 359–359

```
359 Объявляет указатель на функцию в поле AddRef. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060564"></a>

## IDXGIObjectVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 362 · prototype

```
IDXGIObjectVtbl::ULONG(STDMETHODCALLTYPE * Release)
```

Явное объявление · строки 362–362

```
362 Объявляет указатель на функцию в поле Release. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060565"></a>

## IDXGIObjectVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 365 · prototype

```
IDXGIObjectVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateData)
```

Явное объявление · строки 365–365

```
365 Объявляет указатель на функцию в поле SetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060566"></a>

## IDXGIObjectVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 373 · prototype

```
IDXGIObjectVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateDataInterface)
```

Явное объявление · строки 373–373

```
373 Объявляет указатель на функцию в поле SetPrivateDataInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060567"></a>

## IDXGIObjectVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 380 · prototype

```
IDXGIObjectVtbl::HRESULT(STDMETHODCALLTYPE * GetPrivateData)
```

Явное объявление · строки 380–380

```
380 Объявляет указатель на функцию в поле GetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060568"></a>

## IDXGIObjectVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 389 · prototype

```
IDXGIObjectVtbl::HRESULT(STDMETHODCALLTYPE * GetParent)
```

Явное объявление · строки 389–389

```
389 Объявляет указатель на функцию в поле GetParent. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060569"></a>

## IDXGIDeviceSubObjectVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 472 · prototype

```
BEGIN_INTERFACE IDXGIDeviceSubObjectVtbl::HRESULT(STDMETHODCALLTYPE * QueryInterface)
```

Явное объявление · строки 472–472

```
472 Объявляет указатель на функцию в поле QueryInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060570"></a>

## IDXGIDeviceSubObjectVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 478 · prototype

```
IDXGIDeviceSubObjectVtbl::ULONG(STDMETHODCALLTYPE * AddRef)
```

Явное объявление · строки 478–478

```
478 Объявляет указатель на функцию в поле AddRef. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060571"></a>

## IDXGIDeviceSubObjectVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 481 · prototype

```
IDXGIDeviceSubObjectVtbl::ULONG(STDMETHODCALLTYPE * Release)
```

Явное объявление · строки 481–481

```
481 Объявляет указатель на функцию в поле Release. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060572"></a>

## IDXGIDeviceSubObjectVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 484 · prototype

```
IDXGIDeviceSubObjectVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateData)
```

Явное объявление · строки 484–484

```
484 Объявляет указатель на функцию в поле SetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060573"></a>

## IDXGIDeviceSubObjectVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 492 · prototype

```
IDXGIDeviceSubObjectVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateDataInterface)
```

Явное объявление · строки 492–492

```
492 Объявляет указатель на функцию в поле SetPrivateDataInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060574"></a>

## IDXGIDeviceSubObjectVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 499 · prototype

```
IDXGIDeviceSubObjectVtbl::HRESULT(STDMETHODCALLTYPE * GetPrivateData)
```

Явное объявление · строки 499–499

```
499 Объявляет указатель на функцию в поле GetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060575"></a>

## IDXGIDeviceSubObjectVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 508 · prototype

```
IDXGIDeviceSubObjectVtbl::HRESULT(STDMETHODCALLTYPE * GetParent)
```

Явное объявление · строки 508–508

```
508 Объявляет указатель на функцию в поле GetParent. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060576"></a>

## IDXGIDeviceSubObjectVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 515 · prototype

```
IDXGIDeviceSubObjectVtbl::HRESULT(STDMETHODCALLTYPE * GetDevice)
```

Явное объявление · строки 515–515

```
515 Объявляет указатель на функцию в поле GetDevice. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060577"></a>

## GetUsage

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 591 · prototype

```
HRESULT STDMETHODCALLTYPE GetUsage(DXGI_USAGE * pUsage)
```

Явное объявление · строки 591–591

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060578"></a>

## SetEvictionPriority

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 594 · prototype

```
HRESULT STDMETHODCALLTYPE SetEvictionPriority(UINT EvictionPriority)
```

Явное объявление · строки 594–594

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060579"></a>

## GetEvictionPriority

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 597 · prototype

```
HRESULT STDMETHODCALLTYPE GetEvictionPriority(_Out_ UINT * pEvictionPriority)
```

Явное объявление · строки 597–597

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060580"></a>

## IDXGIResourceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 610 · prototype

```
BEGIN_INTERFACE IDXGIResourceVtbl::HRESULT(STDMETHODCALLTYPE * QueryInterface)
```

Явное объявление · строки 610–610

```
610 Объявляет указатель на функцию в поле QueryInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060581"></a>

## IDXGIResourceVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 616 · prototype

```
IDXGIResourceVtbl::ULONG(STDMETHODCALLTYPE * AddRef)
```

Явное объявление · строки 616–616

```
616 Объявляет указатель на функцию в поле AddRef. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060582"></a>

## IDXGIResourceVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 619 · prototype

```
IDXGIResourceVtbl::ULONG(STDMETHODCALLTYPE * Release)
```

Явное объявление · строки 619–619

```
619 Объявляет указатель на функцию в поле Release. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060583"></a>

## IDXGIResourceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 622 · prototype

```
IDXGIResourceVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateData)
```

Явное объявление · строки 622–622

```
622 Объявляет указатель на функцию в поле SetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060584"></a>

## IDXGIResourceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 630 · prototype

```
IDXGIResourceVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateDataInterface)
```

Явное объявление · строки 630–630

```
630 Объявляет указатель на функцию в поле SetPrivateDataInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060585"></a>

## IDXGIResourceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 637 · prototype

```
IDXGIResourceVtbl::HRESULT(STDMETHODCALLTYPE * GetPrivateData)
```

Явное объявление · строки 637–637

```
637 Объявляет указатель на функцию в поле GetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060586"></a>

## IDXGIResourceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 646 · prototype

```
IDXGIResourceVtbl::HRESULT(STDMETHODCALLTYPE * GetParent)
```

Явное объявление · строки 646–646

```
646 Объявляет указатель на функцию в поле GetParent. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060587"></a>

## IDXGIResourceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 653 · prototype

```
IDXGIResourceVtbl::HRESULT(STDMETHODCALLTYPE * GetDevice)
```

Явное объявление · строки 653–653

```
653 Объявляет указатель на функцию в поле GetDevice. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060588"></a>

## IDXGIResourceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 660 · prototype

```
IDXGIResourceVtbl::HRESULT(STDMETHODCALLTYPE * GetSharedHandle)
```

Явное объявление · строки 660–660

```
660 Объявляет указатель на функцию в поле GetSharedHandle. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060589"></a>

## IDXGIResourceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 665 · prototype

```
IDXGIResourceVtbl::HRESULT(STDMETHODCALLTYPE * GetUsage)
```

Явное объявление · строки 665–665

```
665 Объявляет указатель на функцию в поле GetUsage. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060590"></a>

## IDXGIResourceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 669 · prototype

```
IDXGIResourceVtbl::HRESULT(STDMETHODCALLTYPE * SetEvictionPriority)
```

Явное объявление · строки 669–669

```
669 Объявляет указатель на функцию в поле SetEvictionPriority. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060591"></a>

## IDXGIResourceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 673 · prototype

```
IDXGIResourceVtbl::HRESULT(STDMETHODCALLTYPE * GetEvictionPriority)
```

Явное объявление · строки 673–673

```
673 Объявляет указатель на функцию в поле GetEvictionPriority. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060592"></a>

## ReleaseSync

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 760 · prototype

```
HRESULT STDMETHODCALLTYPE ReleaseSync(UINT64 Key)
```

Явное объявление · строки 760–760

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060593"></a>

## IDXGIKeyedMutexVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 772 · prototype

```
BEGIN_INTERFACE IDXGIKeyedMutexVtbl::HRESULT(STDMETHODCALLTYPE * QueryInterface)
```

Явное объявление · строки 772–772

```
772 Объявляет указатель на функцию в поле QueryInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060594"></a>

## IDXGIKeyedMutexVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 778 · prototype

```
IDXGIKeyedMutexVtbl::ULONG(STDMETHODCALLTYPE * AddRef)
```

Явное объявление · строки 778–778

```
778 Объявляет указатель на функцию в поле AddRef. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060595"></a>

## IDXGIKeyedMutexVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 781 · prototype

```
IDXGIKeyedMutexVtbl::ULONG(STDMETHODCALLTYPE * Release)
```

Явное объявление · строки 781–781

```
781 Объявляет указатель на функцию в поле Release. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060596"></a>

## IDXGIKeyedMutexVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 784 · prototype

```
IDXGIKeyedMutexVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateData)
```

Явное объявление · строки 784–784

```
784 Объявляет указатель на функцию в поле SetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060597"></a>

## IDXGIKeyedMutexVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 792 · prototype

```
IDXGIKeyedMutexVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateDataInterface)
```

Явное объявление · строки 792–792

```
792 Объявляет указатель на функцию в поле SetPrivateDataInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060598"></a>

## IDXGIKeyedMutexVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 799 · prototype

```
IDXGIKeyedMutexVtbl::HRESULT(STDMETHODCALLTYPE * GetPrivateData)
```

Явное объявление · строки 799–799

```
799 Объявляет указатель на функцию в поле GetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060599"></a>

## IDXGIKeyedMutexVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 808 · prototype

```
IDXGIKeyedMutexVtbl::HRESULT(STDMETHODCALLTYPE * GetParent)
```

Явное объявление · строки 808–808

```
808 Объявляет указатель на функцию в поле GetParent. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060600"></a>

## IDXGIKeyedMutexVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 815 · prototype

```
IDXGIKeyedMutexVtbl::HRESULT(STDMETHODCALLTYPE * GetDevice)
```

Явное объявление · строки 815–815

```
815 Объявляет указатель на функцию в поле GetDevice. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060601"></a>

## IDXGIKeyedMutexVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 822 · prototype

```
IDXGIKeyedMutexVtbl::HRESULT(STDMETHODCALLTYPE * AcquireSync)
```

Явное объявление · строки 822–822

```
822 Объявляет указатель на функцию в поле AcquireSync. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060602"></a>

## IDXGIKeyedMutexVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 827 · prototype

```
IDXGIKeyedMutexVtbl::HRESULT(STDMETHODCALLTYPE * ReleaseSync)
```

Явное объявление · строки 827–827

```
827 Объявляет указатель на функцию в поле ReleaseSync. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060603"></a>

## Map

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 921 · prototype

```
HRESULT STDMETHODCALLTYPE Map(_Out_ DXGI_MAPPED_RECT * pLockedRect,UINT MapFlags)
```

Явное объявление · строки 921–921

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060604"></a>

## Unmap

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 926 · prototype

```
HRESULT STDMETHODCALLTYPE Unmap(void)
```

Явное объявление · строки 926–926

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060605"></a>

## IDXGISurfaceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 937 · prototype

```
BEGIN_INTERFACE IDXGISurfaceVtbl::HRESULT(STDMETHODCALLTYPE * QueryInterface)
```

Явное объявление · строки 937–937

```
937 Объявляет указатель на функцию в поле QueryInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060606"></a>

## IDXGISurfaceVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 943 · prototype

```
IDXGISurfaceVtbl::ULONG(STDMETHODCALLTYPE * AddRef)
```

Явное объявление · строки 943–943

```
943 Объявляет указатель на функцию в поле AddRef. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060607"></a>

## IDXGISurfaceVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 946 · prototype

```
IDXGISurfaceVtbl::ULONG(STDMETHODCALLTYPE * Release)
```

Явное объявление · строки 946–946

```
946 Объявляет указатель на функцию в поле Release. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060608"></a>

## IDXGISurfaceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 949 · prototype

```
IDXGISurfaceVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateData)
```

Явное объявление · строки 949–949

```
949 Объявляет указатель на функцию в поле SetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060609"></a>

## IDXGISurfaceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 957 · prototype

```
IDXGISurfaceVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateDataInterface)
```

Явное объявление · строки 957–957

```
957 Объявляет указатель на функцию в поле SetPrivateDataInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060610"></a>

## IDXGISurfaceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 964 · prototype

```
IDXGISurfaceVtbl::HRESULT(STDMETHODCALLTYPE * GetPrivateData)
```

Явное объявление · строки 964–964

```
964 Объявляет указатель на функцию в поле GetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060611"></a>

## IDXGISurfaceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 973 · prototype

```
IDXGISurfaceVtbl::HRESULT(STDMETHODCALLTYPE * GetParent)
```

Явное объявление · строки 973–973

```
973 Объявляет указатель на функцию в поле GetParent. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060612"></a>

## IDXGISurfaceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 980 · prototype

```
IDXGISurfaceVtbl::HRESULT(STDMETHODCALLTYPE * GetDevice)
```

Явное объявление · строки 980–980

```
980 Объявляет указатель на функцию в поле GetDevice. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060613"></a>

## IDXGISurfaceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 987 · prototype

```
IDXGISurfaceVtbl::HRESULT(STDMETHODCALLTYPE * GetDesc)
```

Явное объявление · строки 987–987

```
987 Объявляет указатель на функцию в поле GetDesc. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060614"></a>

## IDXGISurfaceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 992 · prototype

```
IDXGISurfaceVtbl::HRESULT(STDMETHODCALLTYPE * Map)
```

Явное объявление · строки 992–992

```
992 Объявляет указатель на функцию в поле Map. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060615"></a>

## IDXGISurfaceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 998 · prototype

```
IDXGISurfaceVtbl::HRESULT(STDMETHODCALLTYPE * Unmap)
```

Явное объявление · строки 998–998

```
998 Объявляет указатель на функцию в поле Unmap. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060616"></a>

## ReleaseDC

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 1081 · prototype

```
HRESULT STDMETHODCALLTYPE ReleaseDC(_In_opt_ RECT * pDirtyRect)
```

Явное объявление · строки 1081–1081

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060617"></a>

## IDXGISurface1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 1094 · prototype

```
BEGIN_INTERFACE IDXGISurface1Vtbl::HRESULT(STDMETHODCALLTYPE * QueryInterface)
```

Явное объявление · строки 1094–1094

```
1094 Объявляет указатель на функцию в поле QueryInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060618"></a>

## IDXGISurface1Vtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 1100 · prototype

```
IDXGISurface1Vtbl::ULONG(STDMETHODCALLTYPE * AddRef)
```

Явное объявление · строки 1100–1100

```
1100 Объявляет указатель на функцию в поле AddRef. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060619"></a>

## IDXGISurface1Vtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 1103 · prototype

```
IDXGISurface1Vtbl::ULONG(STDMETHODCALLTYPE * Release)
```

Явное объявление · строки 1103–1103

```
1103 Объявляет указатель на функцию в поле Release. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060620"></a>

## IDXGISurface1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 1106 · prototype

```
IDXGISurface1Vtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateData)
```

Явное объявление · строки 1106–1106

```
1106 Объявляет указатель на функцию в поле SetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060621"></a>

## IDXGISurface1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 1114 · prototype

```
IDXGISurface1Vtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateDataInterface)
```

Явное объявление · строки 1114–1114

```
1114 Объявляет указатель на функцию в поле SetPrivateDataInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060622"></a>

## IDXGISurface1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 1121 · prototype

```
IDXGISurface1Vtbl::HRESULT(STDMETHODCALLTYPE * GetPrivateData)
```

Явное объявление · строки 1121–1121

```
1121 Объявляет указатель на функцию в поле GetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060623"></a>

## IDXGISurface1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 1130 · prototype

```
IDXGISurface1Vtbl::HRESULT(STDMETHODCALLTYPE * GetParent)
```

Явное объявление · строки 1130–1130

```
1130 Объявляет указатель на функцию в поле GetParent. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060624"></a>

## IDXGISurface1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 1137 · prototype

```
IDXGISurface1Vtbl::HRESULT(STDMETHODCALLTYPE * GetDevice)
```

Явное объявление · строки 1137–1137

```
1137 Объявляет указатель на функцию в поле GetDevice. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060625"></a>

## IDXGISurface1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 1144 · prototype

```
IDXGISurface1Vtbl::HRESULT(STDMETHODCALLTYPE * GetDesc)
```

Явное объявление · строки 1144–1144

```
1144 Объявляет указатель на функцию в поле GetDesc. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060626"></a>

## IDXGISurface1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 1149 · prototype

```
IDXGISurface1Vtbl::HRESULT(STDMETHODCALLTYPE * Map)
```

Явное объявление · строки 1149–1149

```
1149 Объявляет указатель на функцию в поле Map. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060627"></a>

## IDXGISurface1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 1155 · prototype

```
IDXGISurface1Vtbl::HRESULT(STDMETHODCALLTYPE * Unmap)
```

Явное объявление · строки 1155–1155

```
1155 Объявляет указатель на функцию в поле Unmap. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060628"></a>

## IDXGISurface1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 1158 · prototype

```
IDXGISurface1Vtbl::HRESULT(STDMETHODCALLTYPE * GetDC)
```

Явное объявление · строки 1158–1158

```
1158 Объявляет указатель на функцию в поле GetDC. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060629"></a>

## IDXGISurface1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 1164 · prototype

```
IDXGISurface1Vtbl::HRESULT(STDMETHODCALLTYPE * ReleaseDC)
```

Явное объявление · строки 1164–1164

```
1164 Объявляет указатель на функцию в поле ReleaseDC. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060630"></a>

## GetDesc

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 1265 · prototype

```
HRESULT STDMETHODCALLTYPE GetDesc(_Out_ DXGI_ADAPTER_DESC * pDesc)
```

Явное объявление · строки 1265–1265

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060631"></a>

## CheckInterfaceSupport

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 1269 · prototype

```
HRESULT STDMETHODCALLTYPE CheckInterfaceSupport(_In_ REFGUID InterfaceName,_Out_ LARGE_INTEGER * pUMDVersion)
```

Явное объявление · строки 1269–1269

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060632"></a>

## IDXGIAdapterVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 1284 · prototype

```
BEGIN_INTERFACE IDXGIAdapterVtbl::HRESULT(STDMETHODCALLTYPE * QueryInterface)
```

Явное объявление · строки 1284–1284

```
1284 Объявляет указатель на функцию в поле QueryInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060633"></a>

## IDXGIAdapterVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 1290 · prototype

```
IDXGIAdapterVtbl::ULONG(STDMETHODCALLTYPE * AddRef)
```

Явное объявление · строки 1290–1290

```
1290 Объявляет указатель на функцию в поле AddRef. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060634"></a>

## IDXGIAdapterVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 1293 · prototype

```
IDXGIAdapterVtbl::ULONG(STDMETHODCALLTYPE * Release)
```

Явное объявление · строки 1293–1293

```
1293 Объявляет указатель на функцию в поле Release. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060635"></a>

## IDXGIAdapterVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 1296 · prototype

```
IDXGIAdapterVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateData)
```

Явное объявление · строки 1296–1296

```
1296 Объявляет указатель на функцию в поле SetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060636"></a>

## IDXGIAdapterVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 1304 · prototype

```
IDXGIAdapterVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateDataInterface)
```

Явное объявление · строки 1304–1304

```
1304 Объявляет указатель на функцию в поле SetPrivateDataInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060637"></a>

## IDXGIAdapterVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 1311 · prototype

```
IDXGIAdapterVtbl::HRESULT(STDMETHODCALLTYPE * GetPrivateData)
```

Явное объявление · строки 1311–1311

```
1311 Объявляет указатель на функцию в поле GetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060638"></a>

## IDXGIAdapterVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 1320 · prototype

```
IDXGIAdapterVtbl::HRESULT(STDMETHODCALLTYPE * GetParent)
```

Явное объявление · строки 1320–1320

```
1320 Объявляет указатель на функцию в поле GetParent. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060639"></a>

## IDXGIAdapterVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 1327 · prototype

```
IDXGIAdapterVtbl::HRESULT(STDMETHODCALLTYPE * EnumOutputs)
```

Явное объявление · строки 1327–1327

```
1327 Объявляет указатель на функцию в поле EnumOutputs. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060640"></a>

## IDXGIAdapterVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 1333 · prototype

```
IDXGIAdapterVtbl::HRESULT(STDMETHODCALLTYPE * GetDesc)
```

Явное объявление · строки 1333–1333

```
1333 Объявляет указатель на функцию в поле GetDesc. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060641"></a>

## IDXGIAdapterVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 1338 · prototype

```
IDXGIAdapterVtbl::HRESULT(STDMETHODCALLTYPE * CheckInterfaceSupport)
```

Явное объявление · строки 1338–1338

```
1338 Объявляет указатель на функцию в поле CheckInterfaceSupport. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060642"></a>

## GetDisplayModeList

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 1432 · prototype

```
HRESULT STDMETHODCALLTYPE GetDisplayModeList(DXGI_FORMAT EnumFormat,UINT Flags,_Inout_ UINT * pNumModes,_Out_writes_to_opt_ (* pNumModes,* pNumModes)DXGI_MODE_DESC * pDesc)
```

Явное объявление · строки 1432–1432

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060643"></a>

## FindClosestMatchingMode

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 1440 · prototype

```
HRESULT STDMETHODCALLTYPE FindClosestMatchingMode(_In_ const DXGI_MODE_DESC * pModeToMatch,_Out_ DXGI_MODE_DESC * pClosestMatch,_In_opt_ IUnknown * pConcernedDevice)
```

Явное объявление · строки 1440–1440

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060644"></a>

## WaitForVBlank

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 1448 · prototype

```
HRESULT STDMETHODCALLTYPE WaitForVBlank(void)
```

Явное объявление · строки 1448–1448

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060645"></a>

## TakeOwnership

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 1450 · prototype

```
HRESULT STDMETHODCALLTYPE TakeOwnership(_In_ IUnknown * pDevice,BOOL Exclusive)
```

Явное объявление · строки 1450–1450

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060646"></a>

## ReleaseOwnership

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 1455 · prototype

```
void STDMETHODCALLTYPE ReleaseOwnership(void)
```

Явное объявление · строки 1455–1455

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060647"></a>

## GetGammaControlCapabilities

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 1457 · prototype

```
HRESULT STDMETHODCALLTYPE GetGammaControlCapabilities(_Out_ DXGI_GAMMA_CONTROL_CAPABILITIES * pGammaCaps)
```

Явное объявление · строки 1457–1457

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060648"></a>

## SetGammaControl

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 1461 · prototype

```
HRESULT STDMETHODCALLTYPE SetGammaControl(_In_ const DXGI_GAMMA_CONTROL * pArray)
```

Явное объявление · строки 1461–1461

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060649"></a>

## GetGammaControl

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 1465 · prototype

```
HRESULT STDMETHODCALLTYPE GetGammaControl(_Out_ DXGI_GAMMA_CONTROL * pArray)
```

Явное объявление · строки 1465–1465

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060650"></a>

## SetDisplaySurface

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 1469 · prototype

```
HRESULT STDMETHODCALLTYPE SetDisplaySurface(_In_ IDXGISurface * pScanoutSurface)
```

Явное объявление · строки 1469–1469

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060651"></a>

## GetDisplaySurfaceData

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 1473 · prototype

```
HRESULT STDMETHODCALLTYPE GetDisplaySurfaceData(_In_ IDXGISurface * pDestination)
```

Явное объявление · строки 1473–1473

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060652"></a>

## GetFrameStatistics

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 1477 · prototype

```
HRESULT STDMETHODCALLTYPE GetFrameStatistics(_Out_ DXGI_FRAME_STATISTICS * pStats)
```

Явное объявление · строки 1477–1477

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060653"></a>

## IDXGIOutputVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 1490 · prototype

```
BEGIN_INTERFACE IDXGIOutputVtbl::HRESULT(STDMETHODCALLTYPE * QueryInterface)
```

Явное объявление · строки 1490–1490

```
1490 Объявляет указатель на функцию в поле QueryInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060654"></a>

## IDXGIOutputVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 1496 · prototype

```
IDXGIOutputVtbl::ULONG(STDMETHODCALLTYPE * AddRef)
```

Явное объявление · строки 1496–1496

```
1496 Объявляет указатель на функцию в поле AddRef. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060655"></a>

## IDXGIOutputVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 1499 · prototype

```
IDXGIOutputVtbl::ULONG(STDMETHODCALLTYPE * Release)
```

Явное объявление · строки 1499–1499

```
1499 Объявляет указатель на функцию в поле Release. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060656"></a>

## IDXGIOutputVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 1502 · prototype

```
IDXGIOutputVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateData)
```

Явное объявление · строки 1502–1502

```
1502 Объявляет указатель на функцию в поле SetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060657"></a>

## IDXGIOutputVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 1510 · prototype

```
IDXGIOutputVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateDataInterface)
```

Явное объявление · строки 1510–1510

```
1510 Объявляет указатель на функцию в поле SetPrivateDataInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060658"></a>

## IDXGIOutputVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 1517 · prototype

```
IDXGIOutputVtbl::HRESULT(STDMETHODCALLTYPE * GetPrivateData)
```

Явное объявление · строки 1517–1517

```
1517 Объявляет указатель на функцию в поле GetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060659"></a>

## IDXGIOutputVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 1526 · prototype

```
IDXGIOutputVtbl::HRESULT(STDMETHODCALLTYPE * GetParent)
```

Явное объявление · строки 1526–1526

```
1526 Объявляет указатель на функцию в поле GetParent. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060660"></a>

## IDXGIOutputVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 1533 · prototype

```
IDXGIOutputVtbl::HRESULT(STDMETHODCALLTYPE * GetDesc)
```

Явное объявление · строки 1533–1533

```
1533 Объявляет указатель на функцию в поле GetDesc. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060661"></a>

## IDXGIOutputVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 1538 · prototype

```
IDXGIOutputVtbl::HRESULT(STDMETHODCALLTYPE * GetDisplayModeList)
```

Явное объявление · строки 1538–1538

```
1538 Объявляет указатель на функцию в поле GetDisplayModeList. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060662"></a>

## IDXGIOutputVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 1547 · prototype

```
IDXGIOutputVtbl::HRESULT(STDMETHODCALLTYPE * FindClosestMatchingMode)
```

Явное объявление · строки 1547–1547

```
1547 Объявляет указатель на функцию в поле FindClosestMatchingMode. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060663"></a>

## IDXGIOutputVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 1556 · prototype

```
IDXGIOutputVtbl::HRESULT(STDMETHODCALLTYPE * WaitForVBlank)
```

Явное объявление · строки 1556–1556

```
1556 Объявляет указатель на функцию в поле WaitForVBlank. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060664"></a>

## IDXGIOutputVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 1559 · prototype

```
IDXGIOutputVtbl::HRESULT(STDMETHODCALLTYPE * TakeOwnership)
```

Явное объявление · строки 1559–1559

```
1559 Объявляет указатель на функцию в поле TakeOwnership. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060665"></a>

## IDXGIOutputVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 1568 · prototype

```
IDXGIOutputVtbl::HRESULT(STDMETHODCALLTYPE * GetGammaControlCapabilities)
```

Явное объявление · строки 1568–1568

```
1568 Объявляет указатель на функцию в поле GetGammaControlCapabilities. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060666"></a>

## IDXGIOutputVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 1573 · prototype

```
IDXGIOutputVtbl::HRESULT(STDMETHODCALLTYPE * SetGammaControl)
```

Явное объявление · строки 1573–1573

```
1573 Объявляет указатель на функцию в поле SetGammaControl. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060667"></a>

## IDXGIOutputVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 1578 · prototype

```
IDXGIOutputVtbl::HRESULT(STDMETHODCALLTYPE * GetGammaControl)
```

Явное объявление · строки 1578–1578

```
1578 Объявляет указатель на функцию в поле GetGammaControl. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060668"></a>

## IDXGIOutputVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 1583 · prototype

```
IDXGIOutputVtbl::HRESULT(STDMETHODCALLTYPE * SetDisplaySurface)
```

Явное объявление · строки 1583–1583

```
1583 Объявляет указатель на функцию в поле SetDisplaySurface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060669"></a>

## IDXGIOutputVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 1588 · prototype

```
IDXGIOutputVtbl::HRESULT(STDMETHODCALLTYPE * GetDisplaySurfaceData)
```

Явное объявление · строки 1588–1588

```
1588 Объявляет указатель на функцию в поле GetDisplaySurfaceData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060670"></a>

## IDXGIOutputVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 1593 · prototype

```
IDXGIOutputVtbl::HRESULT(STDMETHODCALLTYPE * GetFrameStatistics)
```

Явное объявление · строки 1593–1593

```
1593 Объявляет указатель на функцию в поле GetFrameStatistics. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060671"></a>

## GetBuffer

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 1718 · prototype

```
HRESULT STDMETHODCALLTYPE GetBuffer(UINT Buffer,_In_ REFIID riid,_COM_Outptr_ void ** ppSurface)
```

Явное объявление · строки 1718–1718

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060672"></a>

## SetFullscreenState

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 1725 · prototype

```
HRESULT STDMETHODCALLTYPE SetFullscreenState(BOOL Fullscreen,_In_opt_ IDXGIOutput * pTarget)
```

Явное объявление · строки 1725–1725

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060673"></a>

## GetFullscreenState

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 1730 · prototype

```
HRESULT STDMETHODCALLTYPE GetFullscreenState(_Out_opt_ BOOL * pFullscreen,_COM_Outptr_opt_result_maybenull_ IDXGIOutput ** ppTarget)
```

Явное объявление · строки 1730–1730

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060674"></a>

## GetDesc

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 1736 · prototype

```
HRESULT STDMETHODCALLTYPE GetDesc(_Out_ DXGI_SWAP_CHAIN_DESC * pDesc)
```

Явное объявление · строки 1736–1736

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060675"></a>

## ResizeBuffers

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 1740 · prototype

```
HRESULT STDMETHODCALLTYPE ResizeBuffers(UINT BufferCount,UINT Width,UINT Height,DXGI_FORMAT NewFormat,UINT SwapChainFlags)
```

Явное объявление · строки 1740–1740

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060676"></a>

## ResizeTarget

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 1747 · prototype

```
HRESULT STDMETHODCALLTYPE ResizeTarget(_In_ const DXGI_MODE_DESC * pNewTargetParameters)
```

Явное объявление · строки 1747–1747

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060677"></a>

## GetContainingOutput

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 1751 · prototype

```
HRESULT STDMETHODCALLTYPE GetContainingOutput(_COM_Outptr_ IDXGIOutput ** ppOutput)
```

Явное объявление · строки 1751–1751

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060678"></a>

## GetFrameStatistics

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 1755 · prototype

```
HRESULT STDMETHODCALLTYPE GetFrameStatistics(_Out_ DXGI_FRAME_STATISTICS * pStats)
```

Явное объявление · строки 1755–1755

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060679"></a>

## GetLastPresentCount

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 1759 · prototype

```
HRESULT STDMETHODCALLTYPE GetLastPresentCount(_Out_ UINT * pLastPresentCount)
```

Явное объявление · строки 1759–1759

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060680"></a>

## IDXGISwapChainVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 1772 · prototype

```
BEGIN_INTERFACE IDXGISwapChainVtbl::HRESULT(STDMETHODCALLTYPE * QueryInterface)
```

Явное объявление · строки 1772–1772

```
1772 Объявляет указатель на функцию в поле QueryInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060681"></a>

## IDXGISwapChainVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 1778 · prototype

```
IDXGISwapChainVtbl::ULONG(STDMETHODCALLTYPE * AddRef)
```

Явное объявление · строки 1778–1778

```
1778 Объявляет указатель на функцию в поле AddRef. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060682"></a>

## IDXGISwapChainVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 1781 · prototype

```
IDXGISwapChainVtbl::ULONG(STDMETHODCALLTYPE * Release)
```

Явное объявление · строки 1781–1781

```
1781 Объявляет указатель на функцию в поле Release. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060683"></a>

## IDXGISwapChainVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 1784 · prototype

```
IDXGISwapChainVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateData)
```

Явное объявление · строки 1784–1784

```
1784 Объявляет указатель на функцию в поле SetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060684"></a>

## IDXGISwapChainVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 1792 · prototype

```
IDXGISwapChainVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateDataInterface)
```

Явное объявление · строки 1792–1792

```
1792 Объявляет указатель на функцию в поле SetPrivateDataInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060685"></a>

## IDXGISwapChainVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 1799 · prototype

```
IDXGISwapChainVtbl::HRESULT(STDMETHODCALLTYPE * GetPrivateData)
```

Явное объявление · строки 1799–1799

```
1799 Объявляет указатель на функцию в поле GetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060686"></a>

## IDXGISwapChainVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 1808 · prototype

```
IDXGISwapChainVtbl::HRESULT(STDMETHODCALLTYPE * GetParent)
```

Явное объявление · строки 1808–1808

```
1808 Объявляет указатель на функцию в поле GetParent. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060687"></a>

## IDXGISwapChainVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 1815 · prototype

```
IDXGISwapChainVtbl::HRESULT(STDMETHODCALLTYPE * GetDevice)
```

Явное объявление · строки 1815–1815

```
1815 Объявляет указатель на функцию в поле GetDevice. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060688"></a>

## IDXGISwapChainVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 1822 · prototype

```
IDXGISwapChainVtbl::HRESULT(STDMETHODCALLTYPE * Present)
```

Явное объявление · строки 1822–1822

```
1822 Объявляет указатель на функцию в поле Present. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060689"></a>

## IDXGISwapChainVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 1827 · prototype

```
IDXGISwapChainVtbl::HRESULT(STDMETHODCALLTYPE * GetBuffer)
```

Явное объявление · строки 1827–1827

```
1827 Объявляет указатель на функцию в поле GetBuffer. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060690"></a>

## IDXGISwapChainVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 1835 · prototype

```
IDXGISwapChainVtbl::HRESULT(STDMETHODCALLTYPE * SetFullscreenState)
```

Явное объявление · строки 1835–1835

```
1835 Объявляет указатель на функцию в поле SetFullscreenState. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060691"></a>

## IDXGISwapChainVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 1841 · prototype

```
IDXGISwapChainVtbl::HRESULT(STDMETHODCALLTYPE * GetFullscreenState)
```

Явное объявление · строки 1841–1841

```
1841 Объявляет указатель на функцию в поле GetFullscreenState. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060692"></a>

## IDXGISwapChainVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 1848 · prototype

```
IDXGISwapChainVtbl::HRESULT(STDMETHODCALLTYPE * GetDesc)
```

Явное объявление · строки 1848–1848

```
1848 Объявляет указатель на функцию в поле GetDesc. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060693"></a>

## IDXGISwapChainVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 1853 · prototype

```
IDXGISwapChainVtbl::HRESULT(STDMETHODCALLTYPE * ResizeBuffers)
```

Явное объявление · строки 1853–1853

```
1853 Объявляет указатель на функцию в поле ResizeBuffers. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060694"></a>

## IDXGISwapChainVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 1861 · prototype

```
IDXGISwapChainVtbl::HRESULT(STDMETHODCALLTYPE * ResizeTarget)
```

Явное объявление · строки 1861–1861

```
1861 Объявляет указатель на функцию в поле ResizeTarget. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060695"></a>

## IDXGISwapChainVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 1866 · prototype

```
IDXGISwapChainVtbl::HRESULT(STDMETHODCALLTYPE * GetContainingOutput)
```

Явное объявление · строки 1866–1866

```
1866 Объявляет указатель на функцию в поле GetContainingOutput. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060696"></a>

## IDXGISwapChainVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 1871 · prototype

```
IDXGISwapChainVtbl::HRESULT(STDMETHODCALLTYPE * GetFrameStatistics)
```

Явное объявление · строки 1871–1871

```
1871 Объявляет указатель на функцию в поле GetFrameStatistics. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060697"></a>

## IDXGISwapChainVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 1876 · prototype

```
IDXGISwapChainVtbl::HRESULT(STDMETHODCALLTYPE * GetLastPresentCount)
```

Явное объявление · строки 1876–1876

```
1876 Объявляет указатель на функцию в поле GetLastPresentCount. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060698"></a>

## MakeWindowAssociation

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 1994 · prototype

```
HRESULT STDMETHODCALLTYPE MakeWindowAssociation(HWND WindowHandle,UINT Flags)
```

Явное объявление · строки 1994–1994

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060699"></a>

## GetWindowAssociation

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 1998 · prototype

```
HRESULT STDMETHODCALLTYPE GetWindowAssociation(_Out_ HWND * pWindowHandle)
```

Явное объявление · строки 1998–1998

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060700"></a>

## CreateSwapChain

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 2002 · prototype

```
HRESULT STDMETHODCALLTYPE CreateSwapChain(_In_ IUnknown * pDevice,_In_ DXGI_SWAP_CHAIN_DESC * pDesc,_COM_Outptr_ IDXGISwapChain ** ppSwapChain)
```

Явное объявление · строки 2002–2002

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060701"></a>

## CreateSoftwareAdapter

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 2010 · prototype

```
HRESULT STDMETHODCALLTYPE CreateSoftwareAdapter(HMODULE Module,_COM_Outptr_ IDXGIAdapter ** ppAdapter)
```

Явное объявление · строки 2010–2010

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060702"></a>

## IDXGIFactoryVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 2024 · prototype

```
BEGIN_INTERFACE IDXGIFactoryVtbl::HRESULT(STDMETHODCALLTYPE * QueryInterface)
```

Явное объявление · строки 2024–2024

```
2024 Объявляет указатель на функцию в поле QueryInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060703"></a>

## IDXGIFactoryVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 2030 · prototype

```
IDXGIFactoryVtbl::ULONG(STDMETHODCALLTYPE * AddRef)
```

Явное объявление · строки 2030–2030

```
2030 Объявляет указатель на функцию в поле AddRef. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060704"></a>

## IDXGIFactoryVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 2033 · prototype

```
IDXGIFactoryVtbl::ULONG(STDMETHODCALLTYPE * Release)
```

Явное объявление · строки 2033–2033

```
2033 Объявляет указатель на функцию в поле Release. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060705"></a>

## IDXGIFactoryVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 2036 · prototype

```
IDXGIFactoryVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateData)
```

Явное объявление · строки 2036–2036

```
2036 Объявляет указатель на функцию в поле SetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060706"></a>

## IDXGIFactoryVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 2044 · prototype

```
IDXGIFactoryVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateDataInterface)
```

Явное объявление · строки 2044–2044

```
2044 Объявляет указатель на функцию в поле SetPrivateDataInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060707"></a>

## IDXGIFactoryVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 2051 · prototype

```
IDXGIFactoryVtbl::HRESULT(STDMETHODCALLTYPE * GetPrivateData)
```

Явное объявление · строки 2051–2051

```
2051 Объявляет указатель на функцию в поле GetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060708"></a>

## IDXGIFactoryVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 2060 · prototype

```
IDXGIFactoryVtbl::HRESULT(STDMETHODCALLTYPE * GetParent)
```

Явное объявление · строки 2060–2060

```
2060 Объявляет указатель на функцию в поле GetParent. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060709"></a>

## IDXGIFactoryVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 2067 · prototype

```
IDXGIFactoryVtbl::HRESULT(STDMETHODCALLTYPE * EnumAdapters)
```

Явное объявление · строки 2067–2067

```
2067 Объявляет указатель на функцию в поле EnumAdapters. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060710"></a>

## IDXGIFactoryVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 2073 · prototype

```
IDXGIFactoryVtbl::HRESULT(STDMETHODCALLTYPE * MakeWindowAssociation)
```

Явное объявление · строки 2073–2073

```
2073 Объявляет указатель на функцию в поле MakeWindowAssociation. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060711"></a>

## IDXGIFactoryVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 2078 · prototype

```
IDXGIFactoryVtbl::HRESULT(STDMETHODCALLTYPE * GetWindowAssociation)
```

Явное объявление · строки 2078–2078

```
2078 Объявляет указатель на функцию в поле GetWindowAssociation. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060712"></a>

## IDXGIFactoryVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 2083 · prototype

```
IDXGIFactoryVtbl::HRESULT(STDMETHODCALLTYPE * CreateSwapChain)
```

Явное объявление · строки 2083–2083

```
2083 Объявляет указатель на функцию в поле CreateSwapChain. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060713"></a>

## IDXGIFactoryVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 2092 · prototype

```
IDXGIFactoryVtbl::HRESULT(STDMETHODCALLTYPE * CreateSoftwareAdapter)
```

Явное объявление · строки 2092–2092

```
2092 Объявляет указатель на функцию в поле CreateSoftwareAdapter. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060714"></a>

## CreateDXGIFactory

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 2165 · prototype

```
HRESULT WINAPI CreateDXGIFactory(REFIID riid,_COM_Outptr_ void ** ppFactory)
```

Реализация для этой записи пока не установлена.

<a id="sym-2060715"></a>

## CreateDXGIFactory1

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 2168 · prototype

```
HRESULT WINAPI CreateDXGIFactory1(REFIID riid,_COM_Outptr_ void ** ppFactory)
```

Реализация для этой записи пока не установлена.

<a id="sym-2060716"></a>

## CreateSurface

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 2193 · prototype

```
HRESULT STDMETHODCALLTYPE CreateSurface(_In_ const DXGI_SURFACE_DESC * pDesc,UINT NumSurfaces,DXGI_USAGE Usage,_In_opt_ const DXGI_SHARED_RESOURCE * pSharedResource,_COM_Outptr_ IDXGISurface ** ppSurface)
```

Явное объявление · строки 2193–2193

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060717"></a>

## QueryResourceResidency

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 2203 · prototype

```
HRESULT STDMETHODCALLTYPE QueryResourceResidency(_In_reads_ (NumResources)IUnknown * const * ppResources,_Out_writes_ (NumResources)DXGI_RESIDENCY * pResidencyStatus,UINT NumResources)
```

Явное объявление · строки 2203–2203

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060718"></a>

## SetGPUThreadPriority

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 2210 · prototype

```
HRESULT STDMETHODCALLTYPE SetGPUThreadPriority(INT Priority)
```

Явное объявление · строки 2210–2210

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060719"></a>

## GetGPUThreadPriority

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 2213 · prototype

```
HRESULT STDMETHODCALLTYPE GetGPUThreadPriority(_Out_ INT * pPriority)
```

Явное объявление · строки 2213–2213

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060720"></a>

## IDXGIDeviceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 2226 · prototype

```
BEGIN_INTERFACE IDXGIDeviceVtbl::HRESULT(STDMETHODCALLTYPE * QueryInterface)
```

Явное объявление · строки 2226–2226

```
2226 Объявляет указатель на функцию в поле QueryInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060721"></a>

## IDXGIDeviceVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 2232 · prototype

```
IDXGIDeviceVtbl::ULONG(STDMETHODCALLTYPE * AddRef)
```

Явное объявление · строки 2232–2232

```
2232 Объявляет указатель на функцию в поле AddRef. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060722"></a>

## IDXGIDeviceVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 2235 · prototype

```
IDXGIDeviceVtbl::ULONG(STDMETHODCALLTYPE * Release)
```

Явное объявление · строки 2235–2235

```
2235 Объявляет указатель на функцию в поле Release. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060723"></a>

## IDXGIDeviceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 2238 · prototype

```
IDXGIDeviceVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateData)
```

Явное объявление · строки 2238–2238

```
2238 Объявляет указатель на функцию в поле SetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060724"></a>

## IDXGIDeviceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 2246 · prototype

```
IDXGIDeviceVtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateDataInterface)
```

Явное объявление · строки 2246–2246

```
2246 Объявляет указатель на функцию в поле SetPrivateDataInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060725"></a>

## IDXGIDeviceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 2253 · prototype

```
IDXGIDeviceVtbl::HRESULT(STDMETHODCALLTYPE * GetPrivateData)
```

Явное объявление · строки 2253–2253

```
2253 Объявляет указатель на функцию в поле GetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060726"></a>

## IDXGIDeviceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 2262 · prototype

```
IDXGIDeviceVtbl::HRESULT(STDMETHODCALLTYPE * GetParent)
```

Явное объявление · строки 2262–2262

```
2262 Объявляет указатель на функцию в поле GetParent. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060727"></a>

## IDXGIDeviceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 2269 · prototype

```
IDXGIDeviceVtbl::HRESULT(STDMETHODCALLTYPE * GetAdapter)
```

Явное объявление · строки 2269–2269

```
2269 Объявляет указатель на функцию в поле GetAdapter. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060728"></a>

## IDXGIDeviceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 2274 · prototype

```
IDXGIDeviceVtbl::HRESULT(STDMETHODCALLTYPE * CreateSurface)
```

Явное объявление · строки 2274–2274

```
2274 Объявляет указатель на функцию в поле CreateSurface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060729"></a>

## IDXGIDeviceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 2285 · prototype

```
IDXGIDeviceVtbl::HRESULT(STDMETHODCALLTYPE * QueryResourceResidency)
```

Явное объявление · строки 2285–2285

```
2285 Объявляет указатель на функцию в поле QueryResourceResidency. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060730"></a>

## IDXGIDeviceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 2293 · prototype

```
IDXGIDeviceVtbl::HRESULT(STDMETHODCALLTYPE * SetGPUThreadPriority)
```

Явное объявление · строки 2293–2293

```
2293 Объявляет указатель на функцию в поле SetGPUThreadPriority. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060731"></a>

## IDXGIDeviceVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 2297 · prototype

```
IDXGIDeviceVtbl::HRESULT(STDMETHODCALLTYPE * GetGPUThreadPriority)
```

Явное объявление · строки 2297–2297

```
2297 Объявляет указатель на функцию в поле GetGPUThreadPriority. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060732"></a>

## IsCurrent

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 2422 · prototype

```
BOOL STDMETHODCALLTYPE IsCurrent(void)
```

Явное объявление · строки 2422–2422

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060733"></a>

## IDXGIFactory1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 2433 · prototype

```
BEGIN_INTERFACE IDXGIFactory1Vtbl::HRESULT(STDMETHODCALLTYPE * QueryInterface)
```

Явное объявление · строки 2433–2433

```
2433 Объявляет указатель на функцию в поле QueryInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060734"></a>

## IDXGIFactory1Vtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 2439 · prototype

```
IDXGIFactory1Vtbl::ULONG(STDMETHODCALLTYPE * AddRef)
```

Явное объявление · строки 2439–2439

```
2439 Объявляет указатель на функцию в поле AddRef. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060735"></a>

## IDXGIFactory1Vtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 2442 · prototype

```
IDXGIFactory1Vtbl::ULONG(STDMETHODCALLTYPE * Release)
```

Явное объявление · строки 2442–2442

```
2442 Объявляет указатель на функцию в поле Release. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060736"></a>

## IDXGIFactory1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 2445 · prototype

```
IDXGIFactory1Vtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateData)
```

Явное объявление · строки 2445–2445

```
2445 Объявляет указатель на функцию в поле SetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060737"></a>

## IDXGIFactory1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 2453 · prototype

```
IDXGIFactory1Vtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateDataInterface)
```

Явное объявление · строки 2453–2453

```
2453 Объявляет указатель на функцию в поле SetPrivateDataInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060738"></a>

## IDXGIFactory1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 2460 · prototype

```
IDXGIFactory1Vtbl::HRESULT(STDMETHODCALLTYPE * GetPrivateData)
```

Явное объявление · строки 2460–2460

```
2460 Объявляет указатель на функцию в поле GetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060739"></a>

## IDXGIFactory1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 2469 · prototype

```
IDXGIFactory1Vtbl::HRESULT(STDMETHODCALLTYPE * GetParent)
```

Явное объявление · строки 2469–2469

```
2469 Объявляет указатель на функцию в поле GetParent. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060740"></a>

## IDXGIFactory1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 2476 · prototype

```
IDXGIFactory1Vtbl::HRESULT(STDMETHODCALLTYPE * EnumAdapters)
```

Явное объявление · строки 2476–2476

```
2476 Объявляет указатель на функцию в поле EnumAdapters. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060741"></a>

## IDXGIFactory1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 2482 · prototype

```
IDXGIFactory1Vtbl::HRESULT(STDMETHODCALLTYPE * MakeWindowAssociation)
```

Явное объявление · строки 2482–2482

```
2482 Объявляет указатель на функцию в поле MakeWindowAssociation. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060742"></a>

## IDXGIFactory1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 2487 · prototype

```
IDXGIFactory1Vtbl::HRESULT(STDMETHODCALLTYPE * GetWindowAssociation)
```

Явное объявление · строки 2487–2487

```
2487 Объявляет указатель на функцию в поле GetWindowAssociation. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060743"></a>

## IDXGIFactory1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 2492 · prototype

```
IDXGIFactory1Vtbl::HRESULT(STDMETHODCALLTYPE * CreateSwapChain)
```

Явное объявление · строки 2492–2492

```
2492 Объявляет указатель на функцию в поле CreateSwapChain. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060744"></a>

## IDXGIFactory1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 2501 · prototype

```
IDXGIFactory1Vtbl::HRESULT(STDMETHODCALLTYPE * CreateSoftwareAdapter)
```

Явное объявление · строки 2501–2501

```
2501 Объявляет указатель на функцию в поле CreateSoftwareAdapter. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060745"></a>

## IDXGIFactory1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 2507 · prototype

```
IDXGIFactory1Vtbl::HRESULT(STDMETHODCALLTYPE * EnumAdapters1)
```

Явное объявление · строки 2507–2507

```
2507 Объявляет указатель на функцию в поле EnumAdapters1. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060746"></a>

## IDXGIFactory1Vtbl::BOOL

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 2513 · prototype

```
IDXGIFactory1Vtbl::BOOL(STDMETHODCALLTYPE * IsCurrent)
```

Явное объявление · строки 2513–2513

```
2513 Объявляет указатель на функцию в поле IsCurrent. Тип результата — BOOL. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060747"></a>

## IDXGIAdapter1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 2613 · prototype

```
BEGIN_INTERFACE IDXGIAdapter1Vtbl::HRESULT(STDMETHODCALLTYPE * QueryInterface)
```

Явное объявление · строки 2613–2613

```
2613 Объявляет указатель на функцию в поле QueryInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060748"></a>

## IDXGIAdapter1Vtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 2619 · prototype

```
IDXGIAdapter1Vtbl::ULONG(STDMETHODCALLTYPE * AddRef)
```

Явное объявление · строки 2619–2619

```
2619 Объявляет указатель на функцию в поле AddRef. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060749"></a>

## IDXGIAdapter1Vtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 2622 · prototype

```
IDXGIAdapter1Vtbl::ULONG(STDMETHODCALLTYPE * Release)
```

Явное объявление · строки 2622–2622

```
2622 Объявляет указатель на функцию в поле Release. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060750"></a>

## IDXGIAdapter1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 2625 · prototype

```
IDXGIAdapter1Vtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateData)
```

Явное объявление · строки 2625–2625

```
2625 Объявляет указатель на функцию в поле SetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060751"></a>

## IDXGIAdapter1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 2633 · prototype

```
IDXGIAdapter1Vtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateDataInterface)
```

Явное объявление · строки 2633–2633

```
2633 Объявляет указатель на функцию в поле SetPrivateDataInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060752"></a>

## IDXGIAdapter1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 2640 · prototype

```
IDXGIAdapter1Vtbl::HRESULT(STDMETHODCALLTYPE * GetPrivateData)
```

Явное объявление · строки 2640–2640

```
2640 Объявляет указатель на функцию в поле GetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060753"></a>

## IDXGIAdapter1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 2649 · prototype

```
IDXGIAdapter1Vtbl::HRESULT(STDMETHODCALLTYPE * GetParent)
```

Явное объявление · строки 2649–2649

```
2649 Объявляет указатель на функцию в поле GetParent. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060754"></a>

## IDXGIAdapter1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 2656 · prototype

```
IDXGIAdapter1Vtbl::HRESULT(STDMETHODCALLTYPE * EnumOutputs)
```

Явное объявление · строки 2656–2656

```
2656 Объявляет указатель на функцию в поле EnumOutputs. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060755"></a>

## IDXGIAdapter1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 2662 · prototype

```
IDXGIAdapter1Vtbl::HRESULT(STDMETHODCALLTYPE * GetDesc)
```

Явное объявление · строки 2662–2662

```
2662 Объявляет указатель на функцию в поле GetDesc. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060756"></a>

## IDXGIAdapter1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 2667 · prototype

```
IDXGIAdapter1Vtbl::HRESULT(STDMETHODCALLTYPE * CheckInterfaceSupport)
```

Явное объявление · строки 2667–2667

```
2667 Объявляет указатель на функцию в поле CheckInterfaceSupport. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060757"></a>

## IDXGIAdapter1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 2674 · prototype

```
IDXGIAdapter1Vtbl::HRESULT(STDMETHODCALLTYPE * GetDesc1)
```

Явное объявление · строки 2674–2674

```
2674 Объявляет указатель на функцию в поле GetDesc1. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060758"></a>

## GetMaximumFrameLatency

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 2757 · prototype

```
HRESULT STDMETHODCALLTYPE GetMaximumFrameLatency(_Out_ UINT * pMaxLatency)
```

Явное объявление · строки 2757–2757

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060759"></a>

## IDXGIDevice1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 2770 · prototype

```
BEGIN_INTERFACE IDXGIDevice1Vtbl::HRESULT(STDMETHODCALLTYPE * QueryInterface)
```

Явное объявление · строки 2770–2770

```
2770 Объявляет указатель на функцию в поле QueryInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060760"></a>

## IDXGIDevice1Vtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 2776 · prototype

```
IDXGIDevice1Vtbl::ULONG(STDMETHODCALLTYPE * AddRef)
```

Явное объявление · строки 2776–2776

```
2776 Объявляет указатель на функцию в поле AddRef. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060761"></a>

## IDXGIDevice1Vtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 2779 · prototype

```
IDXGIDevice1Vtbl::ULONG(STDMETHODCALLTYPE * Release)
```

Явное объявление · строки 2779–2779

```
2779 Объявляет указатель на функцию в поле Release. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060762"></a>

## IDXGIDevice1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 2782 · prototype

```
IDXGIDevice1Vtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateData)
```

Явное объявление · строки 2782–2782

```
2782 Объявляет указатель на функцию в поле SetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060763"></a>

## IDXGIDevice1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 2790 · prototype

```
IDXGIDevice1Vtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateDataInterface)
```

Явное объявление · строки 2790–2790

```
2790 Объявляет указатель на функцию в поле SetPrivateDataInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060764"></a>

## IDXGIDevice1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 2797 · prototype

```
IDXGIDevice1Vtbl::HRESULT(STDMETHODCALLTYPE * GetPrivateData)
```

Явное объявление · строки 2797–2797

```
2797 Объявляет указатель на функцию в поле GetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060765"></a>

## IDXGIDevice1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 2806 · prototype

```
IDXGIDevice1Vtbl::HRESULT(STDMETHODCALLTYPE * GetParent)
```

Явное объявление · строки 2806–2806

```
2806 Объявляет указатель на функцию в поле GetParent. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060766"></a>

## IDXGIDevice1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 2813 · prototype

```
IDXGIDevice1Vtbl::HRESULT(STDMETHODCALLTYPE * GetAdapter)
```

Явное объявление · строки 2813–2813

```
2813 Объявляет указатель на функцию в поле GetAdapter. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060767"></a>

## IDXGIDevice1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 2818 · prototype

```
IDXGIDevice1Vtbl::HRESULT(STDMETHODCALLTYPE * CreateSurface)
```

Явное объявление · строки 2818–2818

```
2818 Объявляет указатель на функцию в поле CreateSurface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060768"></a>

## IDXGIDevice1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 2829 · prototype

```
IDXGIDevice1Vtbl::HRESULT(STDMETHODCALLTYPE * QueryResourceResidency)
```

Явное объявление · строки 2829–2829

```
2829 Объявляет указатель на функцию в поле QueryResourceResidency. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060769"></a>

## IDXGIDevice1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 2837 · prototype

```
IDXGIDevice1Vtbl::HRESULT(STDMETHODCALLTYPE * SetGPUThreadPriority)
```

Явное объявление · строки 2837–2837

```
2837 Объявляет указатель на функцию в поле SetGPUThreadPriority. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060770"></a>

## IDXGIDevice1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 2841 · prototype

```
IDXGIDevice1Vtbl::HRESULT(STDMETHODCALLTYPE * GetGPUThreadPriority)
```

Явное объявление · строки 2841–2841

```
2841 Объявляет указатель на функцию в поле GetGPUThreadPriority. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060771"></a>

## IDXGIDevice1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 2846 · prototype

```
IDXGIDevice1Vtbl::HRESULT(STDMETHODCALLTYPE * SetMaximumFrameLatency)
```

Явное объявление · строки 2846–2846

```
2846 Объявляет указатель на функцию в поле SetMaximumFrameLatency. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060772"></a>

## IDXGIDevice1Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/DXGI.h, строка 2850 · prototype

```
IDXGIDevice1Vtbl::HRESULT(STDMETHODCALLTYPE * GetMaximumFrameLatency)
```

Явное объявление · строки 2850–2850

```
2850 Объявляет указатель на функцию в поле GetMaximumFrameLatency. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060773"></a>

## STDMETHOD_

Source/ThirdParty/Windows/DirectX/include/DXProgrammableCapture.h, строка 39 · prototype

```
STDMETHOD_(void,BeginCapture)
```

[Одноимённые определения макроса](macros.md#macro-1838)

<a id="sym-2060774"></a>

## STDMETHOD_

Source/ThirdParty/Windows/DirectX/include/DXProgrammableCapture.h, строка 40 · prototype

```
STDMETHOD_(void,EndCapture)
```

[Одноимённые определения макроса](macros.md#macro-1838)

<a id="sym-2060775"></a>

## DXGetErrorStringA

Source/ThirdParty/Windows/DirectX/include/DxErr.h, строка 26 · prototype

```
const char * WINAPI DXGetErrorStringA(__in HRESULT hr)
```

Комментарий исходника

```

DXGetErrorString

Desc:  Converts a DirectX HRESULT to a string

Args:  HRESULT hr   Can be any error code from
XACT XAUDIO2 XAPO XINPUT DXGI D3D10 D3DX10 D3D9 D3DX9 DDRAW DSOUND DINPUT DSHOW

Return: Converted string
```

<a id="sym-2060776"></a>

## DXGetErrorStringW

Source/ThirdParty/Windows/DirectX/include/DxErr.h, строка 27 · prototype

```
const WCHAR * WINAPI DXGetErrorStringW(__in HRESULT hr)
```

Реализация для этой записи пока не установлена.

<a id="sym-2060777"></a>

## DXGetErrorDescriptionA

Source/ThirdParty/Windows/DirectX/include/DxErr.h, строка 46 · prototype

```
const char * WINAPI DXGetErrorDescriptionA(__in HRESULT hr)
```

Комментарий исходника

```

DXGetErrorDescription

Desc:  Returns a string description of a DirectX HRESULT

Args:  HRESULT hr   Can be any error code from
XACT XAUDIO2 XAPO XINPUT DXGI D3D10 D3DX10 D3D9 D3DX9 DDRAW DSOUND DINPUT DSHOW

Return: String description
```

<a id="sym-2060778"></a>

## DXGetErrorDescriptionW

Source/ThirdParty/Windows/DirectX/include/DxErr.h, строка 47 · prototype

```
const WCHAR * WINAPI DXGetErrorDescriptionW(__in HRESULT hr)
```

Реализация для этой записи пока не установлена.

<a id="sym-2060779"></a>

## DXTraceA

Source/ThirdParty/Windows/DirectX/include/DxErr.h, строка 71 · prototype

```
HRESULT WINAPI DXTraceA(__in_z const char * strFile,__in DWORD dwLine,__in HRESULT hr,__in_z_opt const char * strMsg,__in BOOL bPopMsgBox)
```

Комментарий исходника

```

DXTrace

Desc:  Outputs a formatted error message to the debug stream

Args:  CHAR* strFile   The current file, typically passed in using the
__FILE__ macro.
DWORD dwLine    The current line number, typically passed in using the
__LINE__ macro.
HRESULT hr      An HRESULT that will be traced to the debug stream.
CHAR* strMsg    A string that will be traced to the debug stream (may be NULL)
BOOL bPopMsgBox If TRUE, then a message box will popup also containing the passed info.

Return: The hr that was passed in.
```

<a id="sym-2060780"></a>

## DXTraceW

Source/ThirdParty/Windows/DirectX/include/DxErr.h, строка 72 · prototype

```
HRESULT WINAPI DXTraceW(__in_z const char * strFile,__in DWORD dwLine,__in HRESULT hr,__in_z_opt const WCHAR * strMsg,__in BOOL bPopMsgBox)
```

Реализация для этой записи пока не установлена.

<a id="sym-2060781"></a>

## PIXGetPluginInfo

Source/ThirdParty/Windows/DirectX/include/PIXPlugin.h, строка 72 · prototype

```
BOOL WINAPI PIXGetPluginInfo(PIXPLUGININFO * pPIXPluginInfo)
```

Комментарий исходника

```
==================================================================================================
PIXGetPluginInfo - This returns basic information about this plugin to PIX.
==================================================================================================
```

<a id="sym-2060782"></a>

## PIXGetCounterInfo

Source/ThirdParty/Windows/DirectX/include/PIXPlugin.h, строка 80 · prototype

```
BOOL WINAPI PIXGetCounterInfo(DWORD * pdwReturnCounters,PIXCOUNTERINFO ** ppCounterInfoList)
```

Комментарий исходника

```
==================================================================================================
PIXGetCounterInfo - This returns an array of PIXCOUNTERINFO structs to PIX.
These PIXCOUNTERINFOs allow PIX to enumerate the counters contained
in this plugin.
==================================================================================================
```

<a id="sym-2060783"></a>

## PIXGetCounterDesc

Source/ThirdParty/Windows/DirectX/include/PIXPlugin.h, строка 86 · prototype

```
BOOL WINAPI PIXGetCounterDesc(PIXCOUNTERID id,WCHAR ** ppstrCounterDesc)
```

Комментарий исходника

```
==================================================================================================
PIXGetCounterDesc - This is called by PIX to request a description of the indicated counter.
==================================================================================================
```

<a id="sym-2060784"></a>

## PIXBeginExperiment

Source/ThirdParty/Windows/DirectX/include/PIXPlugin.h, строка 92 · prototype

```
BOOL WINAPI PIXBeginExperiment(PIXCOUNTERID id,const WCHAR * pstrApplication)
```

Комментарий исходника

```
==================================================================================================
PIXBeginExperiment - This called by PIX once per counter when instrumentation starts.
==================================================================================================
```

<a id="sym-2060785"></a>

## PIXEndFrame

Source/ThirdParty/Windows/DirectX/include/PIXPlugin.h, строка 104 · prototype

```
BOOL WINAPI PIXEndFrame(PIXCOUNTERID id,UINT iFrame,DWORD * pdwReturnBytes,BYTE ** ppReturnData)
```

Комментарий исходника

```
==================================================================================================
PIXEndFrame - This is called by PIX once per counter at the end of each frame to gather the
counter value for that frame.  Note that the pointer to the return data must
continue to point to valid counter data until the next call to PIXEndFrame (or
PIXEndExperiment) for the same counter.  So do not set *ppReturnData to the same
pointer for multiple counters, or point to a local variable that will go out of
scope.  See the sample PIX plugin for an example of how to structure a plugin
properly.
==================================================================================================
```

<a id="sym-2060786"></a>

## PIXEndExperiment

Source/ThirdParty/Windows/DirectX/include/PIXPlugin.h, строка 110 · prototype

```
BOOL WINAPI PIXEndExperiment(PIXCOUNTERID id)
```

Комментарий исходника

```
==================================================================================================
PIXEndExperiment - This is called by PIX once per counter when instrumentation ends.
==================================================================================================
```

<a id="sym-2060787"></a>

## X3DAudioInitialize

Source/ThirdParty/Windows/DirectX/include/X3DAudio.h, строка 309 · prototype

```
void X3DAudioInitialize(UINT32 SpeakerChannelMask,FLOAT32 SpeedOfSound,__out X3DAUDIO_HANDLE Instance)
```

Комментарий исходника

```
--------------<F-U-N-C-T-I-O-N-S>-----------------------------------------//
initializes instance handle
```

<a id="sym-2060788"></a>

## X3DAudioCalculate

Source/ThirdParty/Windows/DirectX/include/X3DAudio.h, строка 312 · prototype

```
void X3DAudioCalculate(__in const X3DAUDIO_HANDLE Instance,__in const X3DAUDIO_LISTENER * pListener,__in const X3DAUDIO_EMITTER * pEmitter,UINT32 Flags,__inout X3DAUDIO_DSP_SETTINGS * pDSPSettings)
```

Комментарий исходника

```
calculates DSP settings with respect to 3D parameters
```

<a id="sym-2060789"></a>

## DECLARE_INTERFACE_

Source/ThirdParty/Windows/DirectX/include/XAPO.h, строка 277 · function

```
DECLARE_INTERFACE_(IXAPO,IUnknown)
```

AST с фрагментами · строки 277–531

```
288 Фрагмент с неоднозначным синтаксисом — STDMETHOD(GetRegistrationProperties) (THIS_ __deref_out XAPO_REGISTRATION_PROPERTIES** ppRegistrationProperties)
288 Операция — PURE
317 Фрагмент с неоднозначным синтаксисом — STDMETHOD(IsInputFormatSupported) (THIS_ const WAVEFORMATEX* pOutputFormat, const WAVEFORMATEX* pRequestedInputFormat, __deref_opt_out WAVEFORMATEX** ppSupportedInputFormat)
317 Операция — PURE
346 Фрагмент с неоднозначным синтаксисом — STDMETHOD(IsOutputFormatSupported) (THIS_ const WAVEFORMATEX* pInputFormat, const WAVEFORMATEX* pRequestedOutputFormat, __deref_opt_out WAVEFORMATEX** ppSupportedOutputFormat)
346 Операция — PURE
369 Фрагмент с неоднозначным синтаксисом — STDMETHOD(Initialize) (THIS_ __in_bcount_opt(DataByteSize) const void* pData, UINT32 DataByteSize)
369 Операция — PURE
393 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(void, Reset) (THIS)
393 Операция — PURE
426 Фрагмент с неоднозначным синтаксисом — STDMETHOD(LockForProcess) (THIS_ UINT32 InputLockedParameterCount, __in_ecount_opt(InputLockedParameterCount) const XAPO_LOCKFORPROCESS_BUFFER_PARAMETERS* pInputLockedParameters, UINT32 OutputLockedParameterCount, __in_ecount_opt(OutputLockedParameterCount) const XAPO_LOCKFORPROCESS_BUFFER_PARAMETERS* pOutputLockedParameters)
426 Операция — PURE
443 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(void, UnlockForProcess) (THIS)
443 Операция — PURE
486 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(void, Process) (THIS_ UINT32 InputProcessParameterCount, __in_ecount_opt(InputProcessParameterCount) const XAPO_PROCESS_BUFFER_PARAMETERS* pInputProcessParameters, UINT32 OutputProcessParameterCount, __inout_ecount_opt(OutputProcessParameterCount) XAPO_PROCESS_BUFFER_PARAMETERS* pOutputProcessParameters, BOOL IsEnabled)
486 Операция — PURE
508 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(UINT32, CalcInputFrames) (THIS_ UINT32 OutputFrameCount)
508 Операция — PURE
530 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(UINT32, CalcOutputFrames) (THIS_ UINT32 InputFrameCount)
530 Операция — PURE
```

<a id="sym-2060790"></a>

## DECLARE_INTERFACE_

Source/ThirdParty/Windows/DirectX/include/XAPO.h, строка 540 · function

```
DECLARE_INTERFACE_(IXAPOParameters,IUnknown)
```

AST с фрагментами · строки 540–578

```
559 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(void, SetParameters) (THIS_ __in_bcount(ParameterByteSize) const void* pParameters, UINT32 ParameterByteSize)
559 Операция — PURE
577 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(void, GetParameters) (THIS_ __out_bcount(ParameterByteSize) void* pParameters, UINT32 ParameterByteSize)
577 Операция — PURE
```

<a id="sym-2060791"></a>

## CXAPOBase::ValidateFormatDefault

Source/ThirdParty/Windows/DirectX/include/XAPOBase.h, строка 92 · prototype

```
HRESULT CXAPOBase::ValidateFormatDefault(__inout WAVEFORMATEX * pFormat,BOOL fOverwrite)
```

Комментарий исходника

```

DESCRIPTION:
Verifies an audio format falls within the default ranges supported.

REMARKS:
If pFormat is unsupported, and fOverwrite is TRUE,
pFormat is overwritten with the nearest format supported.
Nearest meaning closest bit depth, framerate, and channel count,
in that order of importance.

PARAMETERS:
pFormat    - [in/out] audio format to examine
fOverwrite - [in]     TRUE to overwrite pFormat if audio format unsupported

RETURN VALUE:
COM error code, including:
S_OK                      - audio format supported, pFormat left untouched
XAPO_E_FORMAT_UNSUPPORTED - audio format unsupported, pFormat overwritten with nearest audio format supported if fOverwrite TRUE
E_INVALIDARG              - audio format invalid, pFormat left untouched
```

<a id="sym-2060792"></a>

## CXAPOBase::ValidateFormatPair

Source/ThirdParty/Windows/DirectX/include/XAPOBase.h, строка 116 · prototype

```
HRESULT CXAPOBase::ValidateFormatPair(const WAVEFORMATEX * pSupportedFormat,__inout WAVEFORMATEX * pRequestedFormat,BOOL fOverwrite)
```

Комментарий исходника

```

DESCRIPTION:
Verifies that an input/output format pair configuration is supported
with respect to the XAPO property flags.

REMARKS:
If pRequestedFormat is unsupported, and fOverwrite is TRUE,
pRequestedFormat is overwritten with the nearest format supported.
Nearest meaning closest bit depth, framerate, and channel count,
in that order of importance.

PARAMETERS:
pSupportedFormat - [in]     audio format known to be supported
pRequestedFormat - [in/out] audio format to examine, must be WAVEFORMATEXTENSIBLE if fOverwrite TRUE
fOverwrite       - [in]     TRUE to overwrite pRequestedFormat if input/output configuration unsupported

RETURN VALUE:
COM error code, including:
S_OK                      - input/output configuration supported, pRequestedFormat left untouched
XAPO_E_FORMAT_UNSUPPORTED - input/output configuration unsupported, pRequestedFormat overwritten with nearest audio format supported if fOverwrite TRUE
E_INVALIDARG              - either audio format invalid, pRequestedFormat left untouched
```

<a id="sym-2060793"></a>

## CXAPOBase::ProcessThru

Source/ThirdParty/Windows/DirectX/include/XAPOBase.h, строка 145 · prototype

```
void CXAPOBase::ProcessThru(__in void * pInputBuffer,__inout FLOAT32 * pOutputBuffer,UINT32 FrameCount,WORD InputChannelCount,WORD OutputChannelCount,BOOL MixWithOutput)
```

Комментарий исходника

```

DESCRIPTION:
This method may be called by an IXAPO::Process implementation
for thru processing.  It copies/mixes data from source to
destination, making as few changes as possible to the audio data.

REMARKS:
However, this method is capable of channel upmix/downmix and uses
the same matrix coefficient table used by windows Vista to do so.

For in-place processing (input buffer == output buffer)
this method does nothing.

This method should be called only if the XAPO is locked and
XAPO_FLAG_FRAMERATE_MUST_MATCH is used.

PARAMETERS:
pInputBuffer       - [in]  input buffer, format may be INT8, INT16, INT20 (contained in 24 or 32 bits), INT24 (contained in 24 or 32 bits), INT32, or FLOAT32
pOutputBuffer      - [out] output buffer, format must be FLOAT32
FrameCount         - [in]  number of frames to process
InputChannelCount  - [in]  number of input channels
OutputChannelCount - [in]  number of output channels
MixWithOutput      - [in]  TRUE to mix with output, FALSE to overwrite output

RETURN VALUE:
void
```

<a id="sym-2060794"></a>

## CXAPOBase::GetRegistrationPropertiesInternal

Source/ThirdParty/Windows/DirectX/include/XAPOBase.h, строка 148 · function

```
const XAPO_REGISTRATION_PROPERTIES * CXAPOBase::GetRegistrationPropertiesInternal()
```

AST · строки 148–148

```
148 Возвращает m_pRegistrationProperties
```

<a id="sym-2060795"></a>

## CXAPOBase::IsLocked

Source/ThirdParty/Windows/DirectX/include/XAPOBase.h, строка 149 · function

```
BOOL CXAPOBase::IsLocked()
```

AST · строки 149–149

```
149 Возвращает m_fIsLocked
```

<a id="sym-2060796"></a>

## CXAPOBase::CXAPOBase

Source/ThirdParty/Windows/DirectX/include/XAPOBase.h, строка 153 · prototype

```
CXAPOBase::CXAPOBase(const XAPO_REGISTRATION_PROPERTIES * pRegistrationProperties)
```

Реализация для этой записи пока не установлена.

<a id="sym-2060797"></a>

## CXAPOBase::~CXAPOBase

Source/ThirdParty/Windows/DirectX/include/XAPOBase.h, строка 154 · prototype

```
CXAPOBase::~CXAPOBase()
```

Реализация для этой записи пока не установлена.

<a id="sym-2060798"></a>

## CXAPOBase::STDMETHOD

Source/ThirdParty/Windows/DirectX/include/XAPOBase.h, строка 158 · function

```
CXAPOBase::STDMETHOD(QueryInterface)
```

AST · строки 158–175

```
160 Вызывает XAPOASSERT(ppInterface != NULL)
161 Объявляет — HRESULT hr = S_OK;
163 Если (riid == __uuidof(IXAPO))
164   Записывает в *ppInterface значение static_cast<IXAPO*>(this)
165   Вызывает AddRef()
166 Иначе
166   Если (riid == __uuidof(IUnknown))
167     Записывает в *ppInterface значение static_cast<IUnknown*>(this)
168     Вызывает AddRef()
169   Иначе
170     Записывает в *ppInterface значение NULL
171     Записывает в hr значение E_NOINTERFACE
174 Возвращает hr
```

<a id="sym-2060799"></a>

## CXAPOBase::STDMETHOD_

Source/ThirdParty/Windows/DirectX/include/XAPOBase.h, строка 178 · function

```
CXAPOBase::STDMETHOD_(ULONG,AddRef)
```

AST · строки 178–181

```
180 Возвращает (ULONG)InterlockedIncrement(&m_lReferenceCount)
```

<a id="sym-2060800"></a>

## CXAPOBase::STDMETHOD_

Source/ThirdParty/Windows/DirectX/include/XAPOBase.h, строка 184 · function

```
CXAPOBase::STDMETHOD_(ULONG,Release)
```

AST · строки 184–191

```
186 Объявляет — ULONG uTmpReferenceCount = (ULONG)InterlockedDecrement(&m_lReferenceCount);
187 Если (uTmpReferenceCount == 0)
188   Операция — delete this
190 Возвращает uTmpReferenceCount
```

<a id="sym-2060801"></a>

## CXAPOBase::STDMETHOD

Source/ThirdParty/Windows/DirectX/include/XAPOBase.h, строка 197 · prototype

```
CXAPOBase::STDMETHOD(GetRegistrationProperties)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
IXAPO methods:
Allocates a copy of the registration properties of the XAPO.
This default implementation returns a copy of the registration
properties given to the constructor, allocated via XAPOAlloc.
```

<a id="sym-2060802"></a>

## CXAPOBase::STDMETHOD

Source/ThirdParty/Windows/DirectX/include/XAPOBase.h, строка 202 · prototype

```
CXAPOBase::STDMETHOD(IsInputFormatSupported)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
Queries if a specific input format is supported for a given output format.
This default implementation assumes only the format described by the
XAPOBASE_DEFAULT_FORMAT values are supported for both input and output.
```

<a id="sym-2060803"></a>

## CXAPOBase::STDMETHOD

Source/ThirdParty/Windows/DirectX/include/XAPOBase.h, строка 207 · prototype

```
CXAPOBase::STDMETHOD(IsOutputFormatSupported)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
Queries if a specific output format is supported for a given input format.
This default implementation assumes only the format described by the
XAPOBASE_DEFAULT_FORMAT values are supported for both input and output.
```

<a id="sym-2060804"></a>

## CXAPOBase::STDMETHOD

Source/ThirdParty/Windows/DirectX/include/XAPOBase.h, строка 211 · function

```
CXAPOBase::STDMETHOD(Initialize)
```

AST · строки 211–215

```
213 Вызывает UNREFERENCED_PARAMETER(DataByteSize)
214 Возвращает S_OK
```

<a id="sym-2060805"></a>

## CXAPOBase::STDMETHOD_

Source/ThirdParty/Windows/DirectX/include/XAPOBase.h, строка 220 · function

```
CXAPOBase::STDMETHOD_(void,Reset)
```

AST · строки 220–220

```
220 Завершает вызов без значения
```

<a id="sym-2060806"></a>

## CXAPOBase::STDMETHOD

Source/ThirdParty/Windows/DirectX/include/XAPOBase.h, строка 226 · prototype

```
CXAPOBase::STDMETHOD(LockForProcess)
```

[Одноимённые определения макроса](macros.md#macro-1837)

Комментарий исходника

```
Notifies XAPO of buffer formats Process() will be given.
This default implementation performs basic input/output format
validation against the XAPO's registration properties.
Derived XAPOs should call the base implementation first.
```

<a id="sym-2060807"></a>

## CXAPOBase::STDMETHOD_

Source/ThirdParty/Windows/DirectX/include/XAPOBase.h, строка 230 · prototype

```
CXAPOBase::STDMETHOD_(void,UnlockForProcess)
```

[Одноимённые определения макроса](macros.md#macro-1838)

Комментарий исходника

```
Opposite of LockForProcess.
Derived XAPOs should call the base implementation first.
```

<a id="sym-2060808"></a>

## CXAPOBase::STDMETHOD_

Source/ThirdParty/Windows/DirectX/include/XAPOBase.h, строка 234 · function

```
CXAPOBase::STDMETHOD_(UINT32,CalcInputFrames)
```

AST · строки 234–234

```
234 Возвращает OutputFrameCount
```

<a id="sym-2060809"></a>

## CXAPOBase::STDMETHOD_

Source/ThirdParty/Windows/DirectX/include/XAPOBase.h, строка 238 · function

```
CXAPOBase::STDMETHOD_(UINT32,CalcOutputFrames)
```

AST · строки 238–238

```
238 Возвращает InputFrameCount
```

<a id="sym-2060810"></a>

## CXAPOParametersBase::CXAPOParametersBase

Source/ThirdParty/Windows/DirectX/include/XAPOBase.h, строка 276 · prototype

```
CXAPOParametersBase::CXAPOParametersBase(const XAPO_REGISTRATION_PROPERTIES * pRegistrationProperties,BYTE * pParameterBlocks,UINT32 uParameterBlockByteSize,BOOL fProducer)
```

Комментарий исходника

```

PARAMETERS:
pRegistrationProperties - [in] registration properties of the XAPO
pParameterBlocks        - [in] three contiguous process parameter blocks used for synchronization
uParameterBlockByteSize - [in] size of one of the parameter blocks, must be > 0
fProducer               - [in] TRUE if IXAPO::Process produces data to be returned by GetParameters() (SetParameters() and ParametersChanged() disallowed)
```

<a id="sym-2060811"></a>

## CXAPOParametersBase::~CXAPOParametersBase

Source/ThirdParty/Windows/DirectX/include/XAPOBase.h, строка 277 · prototype

```
CXAPOParametersBase::~CXAPOParametersBase()
```

Реализация для этой записи пока не установлена.

<a id="sym-2060812"></a>

## CXAPOParametersBase::STDMETHOD

Source/ThirdParty/Windows/DirectX/include/XAPOBase.h, строка 281 · function

```
CXAPOParametersBase::STDMETHOD(QueryInterface)
```

AST · строки 281–294

```
283 Вызывает XAPOASSERT(ppInterface != NULL)
284 Объявляет — HRESULT hr = S_OK;
286 Если (riid == __uuidof(IXAPOParameters))
287   Записывает в *ppInterface значение static_cast<IXAPOParameters*>(this)
288   Вызывает CXAPOBase::AddRef()
289 Иначе
290   Записывает в hr значение CXAPOBase::QueryInterface(riid, ppInterface)
293 Возвращает hr
```

<a id="sym-2060813"></a>

## CXAPOParametersBase::STDMETHOD_

Source/ThirdParty/Windows/DirectX/include/XAPOBase.h, строка 297 · function

```
CXAPOParametersBase::STDMETHOD_(ULONG,AddRef)
```

Возвращает результат CXAPOBase::AddRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 297–297

```
297 Возвращает CXAPOBase::AddRef()
```

<a id="sym-2060814"></a>

## CXAPOParametersBase::STDMETHOD_

Source/ThirdParty/Windows/DirectX/include/XAPOBase.h, строка 300 · function

```
CXAPOParametersBase::STDMETHOD_(ULONG,Release)
```

Возвращает результат CXAPOBase::Release без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 300–300

```
300 Возвращает CXAPOBase::Release()
```

<a id="sym-2060815"></a>

## CXAPOParametersBase::STDMETHOD_

Source/ThirdParty/Windows/DirectX/include/XAPOBase.h, строка 305 · prototype

```
CXAPOParametersBase::STDMETHOD_(void,SetParameters)
```

[Одноимённые определения макроса](macros.md#macro-1838)

Комментарий исходника

```
IXAPOParameters methods:
Sets effect-specific parameters.
This method may only be called on the realtime audio processing thread.
```

<a id="sym-2060816"></a>

## CXAPOParametersBase::STDMETHOD_

Source/ThirdParty/Windows/DirectX/include/XAPOBase.h, строка 310 · prototype

```
CXAPOParametersBase::STDMETHOD_(void,GetParameters)
```

[Одноимённые определения макроса](macros.md#macro-1838)

Комментарий исходника

```
Gets effect-specific parameters.
This method may block and should not be called from the realtime thread.
Get the current parameters via BeginProcess.
```

<a id="sym-2060817"></a>

## CXAPOParametersBase::OnSetParameters

Source/ThirdParty/Windows/DirectX/include/XAPOBase.h, строка 316 · function

```
void CXAPOParametersBase::OnSetParameters(const void *,UINT32)
```

AST · строки 316–316

```
316 Пустое тело функции.
```

<a id="sym-2060818"></a>

## CXAPOParametersBase::ParametersChanged

Source/ThirdParty/Windows/DirectX/include/XAPOBase.h, строка 321 · prototype

```
BOOL CXAPOParametersBase::ParametersChanged()
```

Комментарий исходника

```
Returns TRUE if SetParameters() has been called since the last processing pass.
May only be used within the XAPO's IXAPO::Process implementation,
before BeginProcess is called.
```

<a id="sym-2060819"></a>

## CXAPOParametersBase::BeginProcess

Source/ThirdParty/Windows/DirectX/include/XAPOBase.h, строка 326 · prototype

```
BYTE * CXAPOParametersBase::BeginProcess()
```

Комментарий исходника

```
Returns latest process parameters.
XAPOs must call this method within their IXAPO::Process
implementation to access latest process parameters in threadsafe manner.
```

<a id="sym-2060820"></a>

## CXAPOParametersBase::EndProcess

Source/ThirdParty/Windows/DirectX/include/XAPOBase.h, строка 332 · prototype

```
void CXAPOParametersBase::EndProcess()
```

Комментарий исходника

```
Notifies CXAPOParametersBase that the XAPO has finished accessing
the latest process parameters.
XAPOs must call this method within their IXAPO::Process
implementation to access latest process parameters in threadsafe manner.
```

<a id="sym-2060821"></a>

## CreateFX

Source/ThirdParty/Windows/DirectX/include/XAPOFX.h, строка 162 · prototype

```
HRESULT CreateFX(REFCLSID clsid,__deref_out IUnknown ** pEffect)
```

Комментарий исходника

```
--------------<F-U-N-C-T-I-O-N-S>-----------------------------------------//
creates instance of requested XAPO, use Release to free instance
```

<a id="sym-2060822"></a>

## FWD_DECLARE

Source/ThirdParty/Windows/DirectX/include/XAudio2.h, строка 155 · prototype

```
FWD_DECLARE(IXAudio2)
```

[Одноимённые определения макроса](macros.md#macro-567)

<a id="sym-2060823"></a>

## FWD_DECLARE

Source/ThirdParty/Windows/DirectX/include/XAudio2.h, строка 156 · prototype

```
FWD_DECLARE(IXAudio2Voice)
```

[Одноимённые определения макроса](macros.md#macro-567)

<a id="sym-2060824"></a>

## FWD_DECLARE

Source/ThirdParty/Windows/DirectX/include/XAudio2.h, строка 157 · prototype

```
FWD_DECLARE(IXAudio2SourceVoice)
```

[Одноимённые определения макроса](macros.md#macro-567)

<a id="sym-2060825"></a>

## FWD_DECLARE

Source/ThirdParty/Windows/DirectX/include/XAudio2.h, строка 158 · prototype

```
FWD_DECLARE(IXAudio2SubmixVoice)
```

[Одноимённые определения макроса](macros.md#macro-567)

<a id="sym-2060826"></a>

## FWD_DECLARE

Source/ThirdParty/Windows/DirectX/include/XAudio2.h, строка 159 · prototype

```
FWD_DECLARE(IXAudio2MasteringVoice)
```

[Одноимённые определения макроса](macros.md#macro-567)

<a id="sym-2060827"></a>

## FWD_DECLARE

Source/ThirdParty/Windows/DirectX/include/XAudio2.h, строка 160 · prototype

```
FWD_DECLARE(IXAudio2EngineCallback)
```

[Одноимённые определения макроса](macros.md#macro-567)

<a id="sym-2060828"></a>

## FWD_DECLARE

Source/ThirdParty/Windows/DirectX/include/XAudio2.h, строка 161 · prototype

```
FWD_DECLARE(IXAudio2VoiceCallback)
```

[Одноимённые определения макроса](macros.md#macro-567)

<a id="sym-2060829"></a>

## DECLARE_INTERFACE_

Source/ThirdParty/Windows/DirectX/include/XAudio2.h, строка 425 · function

```
DECLARE_INTERFACE_(IXAudio2,IUnknown)
```

AST с фрагментами · строки 425–585

```
435 Фрагмент с неоднозначным синтаксисом — STDMETHOD(QueryInterface) (THIS_ REFIID riid, __deref_out void** ppvInterface)
435 Операция — PURE
440 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ULONG, AddRef) (THIS)
440 Операция — PURE
445 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ULONG, Release) (THIS)
445 Операция — PURE
453 Фрагмент с неоднозначным синтаксисом — STDMETHOD(GetDeviceCount) (THIS_ __out UINT32* pCount)
453 Операция — PURE
462 Фрагмент с неоднозначным синтаксисом — STDMETHOD(GetDeviceDetails) (THIS_ UINT32 Index, __out XAUDIO2_DEVICE_DETAILS* pDeviceDetails)
462 Операция — PURE
474 Фрагмент с неоднозначным синтаксисом — STDMETHOD(Initialize) (THIS_ UINT32 Flags X2DEFAULT(0), XAUDIO2_PROCESSOR XAudio2Processor X2DEFAULT(XAUDIO2_DEFAULT_PROCESSOR))
475 Операция — PURE
483 Фрагмент с неоднозначным синтаксисом — STDMETHOD(RegisterForCallbacks) (__in IXAudio2EngineCallback* pCallback)
483 Операция — PURE
491 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(void, UnregisterForCallbacks) (__in IXAudio2EngineCallback* pCallback)
491 Операция — PURE
505 Фрагмент с неоднозначным синтаксисом — STDMETHOD(CreateSourceVoice) (THIS_ __deref_out IXAudio2SourceVoice** ppSourceVoice, __in const WAVEFORMATEX* pSourceFormat, UINT32 Flags X2DEFAULT(0), float MaxFrequencyRatio X2DEFAULT(XAUDIO2_DEFAULT_FREQ_RATIO), __in_opt IXAudio2VoiceCallback* pCallback X2DEFAULT(NULL), __in_opt const XAUDIO2_VOICE_SENDS* pSendList X2DEFAULT(NULL), __in_opt const XAUDIO2_EFFECT_CHAIN* pEffectChain X2DEFAULT(NULL))
511 Операция — PURE
525 Фрагмент с неоднозначным синтаксисом — STDMETHOD(CreateSubmixVoice) (THIS_ __deref_out IXAudio2SubmixVoice** ppSubmixVoice, UINT32 InputChannels, UINT32 InputSampleRate, UINT32 Flags X2DEFAULT(0), UINT32 ProcessingStage X2DEFAULT(0), __in_opt const XAUDIO2_VOICE_SENDS* pSendList X2DEFAULT(NULL), __in_opt const XAUDIO2_EFFECT_CHAIN* pEffectChain X2DEFAULT(NULL))
529 Операция — PURE
543 Фрагмент с неоднозначным синтаксисом — STDMETHOD(CreateMasteringVoice) (THIS_ __deref_out IXAudio2MasteringVoice** ppMasteringVoice, UINT32 InputChannels X2DEFAULT(XAUDIO2_DEFAULT_CHANNELS), UINT32 InputSampleRate X2DEFAULT(XAUDIO2_DEFAULT_SAMPLERATE), UINT32 Flags X2DEFAULT(0), UINT32 DeviceIndex X2DEFAULT(0), __in_opt const XAUDIO2_EFFECT_CHAIN* pEffectChain X2DEFAULT(NULL))
547 Операция — PURE
552 Фрагмент с неоднозначным синтаксисом — STDMETHOD(StartEngine) (THIS)
552 Операция — PURE
557 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(void, StopEngine) (THIS)
557 Операция — PURE
566 Фрагмент с неоднозначным синтаксисом — STDMETHOD(CommitChanges) (THIS_ UINT32 OperationSet)
566 Операция — PURE
574 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(void, GetPerformanceData) (THIS_ __out XAUDIO2_PERFORMANCE_DATA* pPerfData)
574 Операция — PURE
583 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(void, SetDebugConfiguration) (THIS_ __in_opt const XAUDIO2_DEBUG_CONFIGURATION* pDebugConfiguration, __in_opt __reserved void* pReserved X2DEFAULT(NULL))
584 Операция — PURE
```

<a id="sym-2060830"></a>

## DECLARE_INTERFACE

Source/ThirdParty/Windows/DirectX/include/XAudio2.h, строка 596 · function

```
DECLARE_INTERFACE(IXAudio2Voice)
```

AST с фрагментами · строки 596–809

```
601 Операция — #define Declare_IXAudio2Voice_Methods() \ \ /* NAME: IXAudio2Voice::GetVoiceDetails // DESCRIPTION: Returns the basic characteristics of this voice. // // ARGUMENTS: // pVoiceDetails - Returns the voice's details.
    */\
    STDMETHOD_(void, GetVoiceDetails) (THIS_ __out XAUDIO2_VOICE_DETAILS* pVoiceDetails) PURE; \
    \
    /* NAME: IXAudio2Voice::SetOutputVoices
    // DESCRIPTION: Replaces the set of submix/mastering voices that receive
    //              this voice's output. // // ARGUMENTS: // pSendList - Optional list of voices this voice should send audio to. */
618 Фрагмент с неоднозначным синтаксисом — STDMETHOD(SetOutputVoices) (THIS_ __in_opt const XAUDIO2_VOICE_SENDS* pSendList)
618 Операция — PURE
626 Фрагмент с неоднозначным синтаксисом — STDMETHOD(SetEffectChain) (THIS_ __in_opt const XAUDIO2_EFFECT_CHAIN* pEffectChain)
626 Операция — PURE
635 Фрагмент с неоднозначным синтаксисом — STDMETHOD(EnableEffect) (THIS_ UINT32 EffectIndex, \ UINT32 OperationSet X2DEFAULT(XAUDIO2_COMMIT_NOW))
636 Операция — PURE
645 Фрагмент с неоднозначным синтаксисом — STDMETHOD(DisableEffect) (THIS_ UINT32 EffectIndex, \ UINT32 OperationSet X2DEFAULT(XAUDIO2_COMMIT_NOW))
646 Операция — PURE
655 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(void, GetEffectState) (THIS_ UINT32 EffectIndex, __out BOOL* pEnabled)
655 Операция — PURE
671 Фрагмент с неоднозначным синтаксисом — STDMETHOD(SetEffectParameters) (THIS_ UINT32 EffectIndex, \ __in_bcount(ParametersByteSize) const void* pParameters, \ UINT32 ParametersByteSize, \ UINT32 OperationSet X2DEFAULT(XAUDIO2_COMMIT_NOW))
674 Операция — PURE
684 Фрагмент с неоднозначным синтаксисом — STDMETHOD(GetEffectParameters) (THIS_ UINT32 EffectIndex, \ __out_bcount(ParametersByteSize) void* pParameters, \ UINT32 ParametersByteSize)
686 Операция — PURE
695 Фрагмент с неоднозначным синтаксисом — STDMETHOD(SetFilterParameters) (THIS_ __in const XAUDIO2_FILTER_PARAMETERS* pParameters, \ UINT32 OperationSet X2DEFAULT(XAUDIO2_COMMIT_NOW))
696 Операция — PURE
704 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(void, GetFilterParameters) (THIS_ __out XAUDIO2_FILTER_PARAMETERS* pParameters)
704 Операция — PURE
714 Фрагмент с неоднозначным синтаксисом — STDMETHOD(SetOutputFilterParameters) (THIS_ __in_opt IXAudio2Voice* pDestinationVoice, \ __in const XAUDIO2_FILTER_PARAMETERS* pParameters, \ UINT32 OperationSet X2DEFAULT(XAUDIO2_COMMIT_NOW))
716 Операция — PURE
725 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(void, GetOutputFilterParameters) (THIS_ __in_opt IXAudio2Voice* pDestinationVoice, \ __out XAUDIO2_FILTER_PARAMETERS* pParameters)
726 Операция — PURE
735 Фрагмент с неоднозначным синтаксисом — STDMETHOD(SetVolume) (THIS_ float Volume, \ UINT32 OperationSet X2DEFAULT(XAUDIO2_COMMIT_NOW))
736 Операция — PURE
744 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(void, GetVolume) (THIS_ __out float* pVolume)
744 Операция — PURE
754 Фрагмент с неоднозначным синтаксисом — STDMETHOD(SetChannelVolumes) (THIS_ UINT32 Channels, __in_ecount(Channels) const float* pVolumes, \ UINT32 OperationSet X2DEFAULT(XAUDIO2_COMMIT_NOW))
755 Операция — PURE
764 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(void, GetChannelVolumes) (THIS_ UINT32 Channels, __out_ecount(Channels) float* pVolumes)
764 Операция — PURE
781 Фрагмент с неоднозначным синтаксисом — STDMETHOD(SetOutputMatrix) (THIS_ __in_opt IXAudio2Voice* pDestinationVoice, \ UINT32 SourceChannels, UINT32 DestinationChannels, \ __in_ecount(SourceChannels * DestinationChannels) const float* pLevelMatrix, \ UINT32 OperationSet X2DEFAULT(XAUDIO2_COMMIT_NOW))
784 Операция — PURE
798 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(void, GetOutputMatrix) (THIS_ __in_opt IXAudio2Voice* pDestinationVoice, \ UINT32 SourceChannels, UINT32 DestinationChannels, \ __out_ecount(SourceChannels * DestinationChannels) float* pLevelMatrix)
800 Операция — PURE
806 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(void, DestroyVoice) (THIS)
806 Объявляет — PURE Declare_IXAudio2Voice_Methods();
```

<a id="sym-2060831"></a>

## DECLARE_INTERFACE_

Source/ThirdParty/Windows/DirectX/include/XAudio2.h, строка 820 · function

```
DECLARE_INTERFACE_(IXAudio2SourceVoice,IXAudio2Voice)
```

AST с фрагментами · строки 820–909

```
823 Вызывает Declare_IXAudio2Voice_Methods()
832 Фрагмент с неоднозначным синтаксисом — STDMETHOD(Start) (THIS_ UINT32 Flags X2DEFAULT(0), UINT32 OperationSet X2DEFAULT(XAUDIO2_COMMIT_NOW))
832 Операция — PURE
841 Фрагмент с неоднозначным синтаксисом — STDMETHOD(Stop) (THIS_ UINT32 Flags X2DEFAULT(0), UINT32 OperationSet X2DEFAULT(XAUDIO2_COMMIT_NOW))
841 Операция — PURE
850 Фрагмент с неоднозначным синтаксисом — STDMETHOD(SubmitSourceBuffer) (THIS_ __in const XAUDIO2_BUFFER* pBuffer, __in_opt const XAUDIO2_BUFFER_WMA* pBufferWMA X2DEFAULT(NULL))
850 Операция — PURE
855 Фрагмент с неоднозначным синтаксисом — STDMETHOD(FlushSourceBuffers) (THIS)
855 Операция — PURE
862 Фрагмент с неоднозначным синтаксисом — STDMETHOD(Discontinuity) (THIS)
862 Операция — PURE
870 Фрагмент с неоднозначным синтаксисом — STDMETHOD(ExitLoop) (THIS_ UINT32 OperationSet X2DEFAULT(XAUDIO2_COMMIT_NOW))
870 Операция — PURE
880 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(void, GetState) (THIS_ __out XAUDIO2_VOICE_STATE* pVoiceState)
880 Операция — PURE
889 Фрагмент с неоднозначным синтаксисом — STDMETHOD(SetFrequencyRatio) (THIS_ float Ratio, UINT32 OperationSet X2DEFAULT(XAUDIO2_COMMIT_NOW))
890 Операция — PURE
898 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(void, GetFrequencyRatio) (THIS_ __out float* pRatio)
898 Операция — PURE
908 Фрагмент с неоднозначным синтаксисом — STDMETHOD(SetSourceSampleRate) (THIS_ UINT32 NewSourceSampleRate)
908 Операция — PURE
```

<a id="sym-2060832"></a>

## DECLARE_INTERFACE_

Source/ThirdParty/Windows/DirectX/include/XAudio2.h, строка 920 · function

```
DECLARE_INTERFACE_(IXAudio2SubmixVoice,IXAudio2Voice)
```

Передаёт управление Declare_IXAudio2Voice_Methods без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 920–926

```
923 Вызывает Declare_IXAudio2Voice_Methods()
```

<a id="sym-2060833"></a>

## DECLARE_INTERFACE_

Source/ThirdParty/Windows/DirectX/include/XAudio2.h, строка 937 · function

```
DECLARE_INTERFACE_(IXAudio2MasteringVoice,IXAudio2Voice)
```

Передаёт управление Declare_IXAudio2Voice_Methods без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 937–943

```
940 Вызывает Declare_IXAudio2Voice_Methods()
```

<a id="sym-2060834"></a>

## DECLARE_INTERFACE

Source/ThirdParty/Windows/DirectX/include/XAudio2.h, строка 960 · function

```
DECLARE_INTERFACE(IXAudio2EngineCallback)
```

AST с фрагментами · строки 960–971

```
963 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(void, OnProcessingPassStart) (THIS)
963 Операция — PURE
966 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(void, OnProcessingPassEnd) (THIS)
966 Операция — PURE
970 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(void, OnCriticalError) (THIS_ HRESULT Error)
970 Операция — PURE
```

<a id="sym-2060835"></a>

## DECLARE_INTERFACE

Source/ThirdParty/Windows/DirectX/include/XAudio2.h, строка 987 · function

```
DECLARE_INTERFACE(IXAudio2VoiceCallback)
```

AST с фрагментами · строки 987–1015

```
990 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(void, OnVoiceProcessingPassStart) (THIS_ UINT32 BytesRequired)
990 Операция — PURE
993 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(void, OnVoiceProcessingPassEnd) (THIS)
993 Операция — PURE
997 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(void, OnStreamEnd) (THIS)
997 Операция — PURE
1000 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(void, OnBufferStart) (THIS_ void* pBufferContext)
1000 Операция — PURE
1004 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(void, OnBufferEnd) (THIS_ void* pBufferContext)
1004 Операция — PURE
1007 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(void, OnLoopEnd) (THIS_ void* pBufferContext)
1007 Операция — PURE
1014 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(void, OnVoiceError) (THIS_ void* pBufferContext, HRESULT Error)
1014 Операция — PURE
```

<a id="sym-2060836"></a>

## XAudio2DecibelsToAmplitudeRatio

Source/ThirdParty/Windows/DirectX/include/XAudio2.h, строка 1154 · function

```
float XAudio2DecibelsToAmplitudeRatio(float Decibels)
```

Возвращает результат powf с аргументами 10.0f, Decibels / 20.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1154–1157

```
1156 Возвращает powf(10.0f, Decibels / 20.0f)
```

<a id="sym-2060837"></a>

## XAudio2AmplitudeRatioToDecibels

Source/ThirdParty/Windows/DirectX/include/XAudio2.h, строка 1160 · function

```
float XAudio2AmplitudeRatioToDecibels(float Volume)
```

AST · строки 1160–1167

```
1162 Если (Volume == 0)
1164   Возвращает -3.402823466e+38f
1166 Возвращает 20.0f * log10f(Volume)
```

<a id="sym-2060838"></a>

## XAudio2SemitonesToFrequencyRatio

Source/ThirdParty/Windows/DirectX/include/XAudio2.h, строка 1170 · function

```
float XAudio2SemitonesToFrequencyRatio(float Semitones)
```

Возвращает результат powf с аргументами 2.0f, Semitones / 12.0f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1170–1175

```
1174 Возвращает powf(2.0f, Semitones / 12.0f)
```

<a id="sym-2060839"></a>

## XAudio2FrequencyRatioToSemitones

Source/ThirdParty/Windows/DirectX/include/XAudio2.h, строка 1178 · function

```
float XAudio2FrequencyRatioToSemitones(float FrequencyRatio)
```

AST · строки 1178–1183

```
1182 Возвращает 39.86313713864835f * log10f(FrequencyRatio)
```

<a id="sym-2060840"></a>

## XAudio2CutoffFrequencyToRadians

Source/ThirdParty/Windows/DirectX/include/XAudio2.h, строка 1189 · function

```
float XAudio2CutoffFrequencyToRadians(float CutoffFrequency,UINT32 SampleRate)
```

AST · строки 1189–1196

```
1191 Если ((UINT32)(CutoffFrequency * 6.0f) >= SampleRate)
1193   Возвращает XAUDIO2_MAX_FILTER_FREQUENCY
1195 Возвращает 2.0f * sinf((float)M_PI * CutoffFrequency / SampleRate)
```

<a id="sym-2060841"></a>

## XAudio2RadiansToCutoffFrequency

Source/ThirdParty/Windows/DirectX/include/XAudio2.h, строка 1199 · function

```
float XAudio2RadiansToCutoffFrequency(float Radians,float SampleRate)
```

AST · строки 1199–1202

```
1201 Возвращает SampleRate * asinf(Radians / 2.0f) / (float)M_PI
```

<a id="sym-2060842"></a>

## CreateAudioVolumeMeter

Source/ThirdParty/Windows/DirectX/include/XAudio2fx.h, строка 107 · prototype

```
STDAPI CreateAudioVolumeMeter(__deref_out IUnknown ** ppApo)
```

Реализация для этой записи пока не установлена.

<a id="sym-2060843"></a>

## CreateAudioReverb

Source/ThirdParty/Windows/DirectX/include/XAudio2fx.h, строка 108 · prototype

```
STDAPI CreateAudioReverb(__deref_out IUnknown ** ppApo)
```

Реализация для этой записи пока не установлена.

<a id="sym-2060844"></a>

## ReverbConvertI3DL2ToNative

Source/ThirdParty/Windows/DirectX/include/XAudio2fx.h, строка 318 · function

```
void ReverbConvertI3DL2ToNative(__in const XAUDIO2FX_REVERB_I3DL2_PARAMETERS * pI3DL2,__out XAUDIO2FX_REVERB_PARAMETERS * pNative)
```

AST · строки 318–386

```
324 Объявляет — float reflectionsDelay;
325 Объявляет — float reverbDelay;
330 Записывает в pNative->RearDelay значение XAUDIO2FX_REVERB_DEFAULT_REAR_DELAY
331 Записывает в pNative->PositionLeft значение XAUDIO2FX_REVERB_DEFAULT_POSITION
332 Записывает в pNative->PositionRight значение XAUDIO2FX_REVERB_DEFAULT_POSITION
333 Записывает в pNative->PositionMatrixLeft значение XAUDIO2FX_REVERB_DEFAULT_POSITION_MATRIX
334 Записывает в pNative->PositionMatrixRight значение XAUDIO2FX_REVERB_DEFAULT_POSITION_MATRIX
335 Записывает в pNative->RoomSize значение XAUDIO2FX_REVERB_DEFAULT_ROOM_SIZE
336 Записывает в pNative->LowEQCutoff значение 4
337 Записывает в pNative->HighEQCutoff значение 6
340 Записывает в pNative->RoomFilterMain значение (float)pI3DL2->Room / 100.0f
341 Записывает в pNative->RoomFilterHF значение (float)pI3DL2->RoomHF / 100.0f
343 Если (pI3DL2->DecayHFRatio >= 1.0f)
345   Объявляет — INT32 index = (INT32)(-4.0 * log10(pI3DL2->DecayHFRatio));
346   Если (index < -8)
346     Записывает в index значение -8
347   Записывает в pNative->LowEQGain значение (BYTE)((index < 0) ? index + 8 : 8)
348   Записывает в pNative->HighEQGain значение 8
349   Записывает в pNative->DecayTime значение pI3DL2->DecayTime * pI3DL2->DecayHFRatio
351 Иначе
353   Объявляет — INT32 index = (INT32)(4.0 * log10(pI3DL2->DecayHFRatio));
354   Если (index < -8)
354     Записывает в index значение -8
355   Записывает в pNative->LowEQGain значение 8
356   Записывает в pNative->HighEQGain значение (BYTE)((index < 0) ? index + 8 : 8)
357   Записывает в pNative->DecayTime значение pI3DL2->DecayTime
360 Записывает в reflectionsDelay значение pI3DL2->ReflectionsDelay * 1000.0f
361 Если (reflectionsDelay >= XAUDIO2FX_REVERB_MAX_REFLECTIONS_DELAY)
363   Записывает в reflectionsDelay значение (float)(XAUDIO2FX_REVERB_MAX_REFLECTIONS_DELAY - 1)
365 Иначе
365   Если (reflectionsDelay <= 1)
367     Записывает в reflectionsDelay значение 1
369 Записывает в pNative->ReflectionsDelay значение (UINT32)reflectionsDelay
371 Записывает в reverbDelay значение pI3DL2->ReverbDelay * 1000.0f
372 Если (reverbDelay >= XAUDIO2FX_REVERB_MAX_REVERB_DELAY)
374   Записывает в reverbDelay значение (float)(XAUDIO2FX_REVERB_MAX_REVERB_DELAY - 1)
376 Записывает в pNative->ReverbDelay значение (BYTE)reverbDelay
378 Записывает в pNative->ReflectionsGain значение pI3DL2->Reflections / 100.0f
379 Записывает в pNative->ReverbGain значение pI3DL2->Reverb / 100.0f
380 Записывает в pNative->EarlyDiffusion значение (BYTE)(15.0f * pI3DL2->Diffusion / 100.0f)
381 Записывает в pNative->LateDiffusion значение pNative->EarlyDiffusion
382 Записывает в pNative->Density значение pI3DL2->Density
383 Записывает в pNative->RoomFilterFreq значение pI3DL2->HFReference
385 Записывает в pNative->WetDryMix значение pI3DL2->WetDryMix
```

<a id="sym-2060845"></a>

## XDSP::vmulComplex

Source/ThirdParty/Windows/DirectX/include/XDSP.h, строка 67 · function

```
void XDSP::vmulComplex(__out XVECTORREF rResult,__out XVECTORREF iResult,__in XVECTORREFC r1,__in XVECTORREFC i1,__in XVECTORREFC r2,__in XVECTORREFC i2)
```

AST · строки 67–76

```
70 Объявляет — XVECTOR vi1i2 = _mm_mul_ps(i1, i2);
71 Объявляет — XVECTOR vr1r2 = _mm_mul_ps(r1, r2);
72 Объявляет — XVECTOR vr1i2 = _mm_mul_ps(r1, i2);
73 Объявляет — XVECTOR vr2i1 = _mm_mul_ps(r2, i1);
74 Записывает в rResult значение _mm_sub_ps(vr1r2, vi1i2)
75 Записывает в iResult значение _mm_add_ps(vr1i2, vr2i1)
```

<a id="sym-2060846"></a>

## XDSP::vmulComplex

Source/ThirdParty/Windows/DirectX/include/XDSP.h, строка 77 · function

```
void XDSP::vmulComplex(__inout XVECTORREF r1,__inout XVECTORREF i1,__in XVECTORREFC r2,__in XVECTORREFC i2)
```

AST · строки 77–86

```
80 Объявляет — XVECTOR vi1i2 = _mm_mul_ps(i1, i2);
81 Объявляет — XVECTOR vr1r2 = _mm_mul_ps(r1, r2);
82 Объявляет — XVECTOR vr1i2 = _mm_mul_ps(r1, i2);
83 Объявляет — XVECTOR vr2i1 = _mm_mul_ps(r2, i1);
84 Записывает в r1 значение _mm_sub_ps(vr1r2, vi1i2)
85 Записывает в i1 значение _mm_add_ps(vr1i2, vr2i1)
```

<a id="sym-2060847"></a>

## XDSP::ButterflyDIT4_1

Source/ThirdParty/Windows/DirectX/include/XDSP.h, строка 117 · function

```
void XDSP::ButterflyDIT4_1(__inout XVECTORREF r1,__inout XVECTORREF i1)
```

AST · строки 117–139

```
120 Объявляет — const static XVECTOR vDFT4SignBits1 = { 0.0f, -0.0f, 0.0f, -0.0f };
121 Объявляет — const static XVECTOR vDFT4SignBits2 = { 0.0f, 0.0f, -0.0f, -0.0f };
122 Объявляет — const static XVECTOR vDFT4SignBits3 = { 0.0f, -0.0f, -0.0f, 0.0f };
126 Объявляет — XVECTOR rTemp = _mm_add_ps( _mm_shuffle_ps(r1, r1, _MM_SHUFFLE(1, 1, 0, 0)), // [r1X| r1X|r1Y| r1Y] + _mm_xor_ps(_mm_shuffle_ps(r1, r1, _MM_SHUFFLE(3, 3, 2, 2)), vDFT4SignBits1) );
128 Объявляет — XVECTOR iTemp = _mm_add_ps( _mm_shuffle_ps(i1, i1, _MM_SHUFFLE(1, 1, 0, 0)), // [i1X| i1X|i1Y| i1Y] + _mm_xor_ps(_mm_shuffle_ps(i1, i1, _MM_SHUFFLE(3, 3, 2, 2)), vDFT4SignBits1) );
132 Объявляет — XVECTOR rZrWiZiW = _mm_shuffle_ps(rTemp, iTemp, _MM_SHUFFLE(3, 2, 3, 2));
133 Объявляет — XVECTOR rZiWrZiW = _mm_shuffle_ps(rZrWiZiW, rZrWiZiW, _MM_SHUFFLE(3, 0, 3, 0));
134 Объявляет — XVECTOR iZrWiZrW = _mm_shuffle_ps(rZrWiZiW, rZrWiZiW, _MM_SHUFFLE(1, 2, 1, 2));
135 Записывает в r1 значение _mm_add_ps( _mm_shuffle_ps(rTemp, rTemp, _MM_SHUFFLE(1, 0, 1, 0)), // [rTempX| rTempY| rTempX| rTempY] + _mm_xor_ps(rZiWrZiW, vDFT4SignBits2) )
137 Записывает в i1 значение _mm_add_ps( _mm_shuffle_ps(iTemp, iTemp, _MM_SHUFFLE(1, 0, 1, 0)), // [iTempX| iTempY| iTempX| iTempY] + _mm_xor_ps(iZrWiZrW, vDFT4SignBits3) )
```

<a id="sym-2060848"></a>

## XDSP::DSPASSERT

Source/ThirdParty/Windows/DirectX/include/XDSP.h, строка 176 · prototype

```
XDSP::DSPASSERT(ISPOWEROF2 (uStride))
```

[Одноимённые определения макроса](macros.md#macro-471)

Употребления имени в той же области · [строка 227](symbols-2061.md#sym-2060856) · [строка 420](symbols-2061.md#sym-2060865)

<a id="sym-2060849"></a>

## XDSP::vmulComplex

Source/ThirdParty/Windows/DirectX/include/XDSP.h, строка 194 · prototype

```
XDSP::vmulComplex(rTemp5,iTemp5,pUnityTableReal[uStride],pUnityTableImaginary[uStride])
```

Комментарий исходника

```
calculating Result
vmulComplex(rTemp0, iTemp0, rTemp0, iTemp0, pUnityTableReal[0], pUnityTableImaginary[0]); // first one is always trivial
```

<a id="sym-2060850"></a>

## XDSP::vmulComplex

Source/ThirdParty/Windows/DirectX/include/XDSP.h, строка 195 · prototype

```
XDSP::vmulComplex(rTemp6,iTemp6,pUnityTableReal[uStride * 2],pUnityTableImaginary[uStride * 2])
```

Вхождение вызова · строки 195–195

```
195 В теле другой функции вызывается vmulComplex(rTemp6, iTemp6, pUnityTableReal[uStride*2], pUnityTableImaginary[uStride*2]). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-2060851"></a>

## XDSP::vmulComplex

Source/ThirdParty/Windows/DirectX/include/XDSP.h, строка 196 · prototype

```
XDSP::vmulComplex(rTemp7,iTemp7,pUnityTableReal[uStride * 3],pUnityTableImaginary[uStride * 3])
```

Вхождение вызова · строки 196–196

```
196 В теле другой функции вызывается vmulComplex(rTemp7, iTemp7, pUnityTableReal[uStride*3], pUnityTableImaginary[uStride*3]). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-2060852"></a>

## XDSP::ButterflyDIT4_1

Source/ThirdParty/Windows/DirectX/include/XDSP.h, строка 198 · prototype

```
XDSP::ButterflyDIT4_1(rTemp4,iTemp4)
```

Вхождение вызова · строки 198–198

```
198 В теле другой функции вызывается ButterflyDIT4_1(rTemp4, iTemp4). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-2060853"></a>

## XDSP::ButterflyDIT4_1

Source/ThirdParty/Windows/DirectX/include/XDSP.h, строка 199 · prototype

```
XDSP::ButterflyDIT4_1(rTemp5,iTemp5)
```

Вхождение вызова · строки 199–199

```
199 В теле другой функции вызывается ButterflyDIT4_1(rTemp5, iTemp5). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-2060854"></a>

## XDSP::ButterflyDIT4_1

Source/ThirdParty/Windows/DirectX/include/XDSP.h, строка 200 · prototype

```
XDSP::ButterflyDIT4_1(rTemp6,iTemp6)
```

Вхождение вызова · строки 200–200

```
200 В теле другой функции вызывается ButterflyDIT4_1(rTemp6, iTemp6). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-2060855"></a>

## XDSP::ButterflyDIT4_1

Source/ThirdParty/Windows/DirectX/include/XDSP.h, строка 201 · prototype

```
XDSP::ButterflyDIT4_1(rTemp7,iTemp7)
```

Вхождение вызова · строки 201–201

```
201 В теле другой функции вызывается ButterflyDIT4_1(rTemp7, iTemp7). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-2060856"></a>

## XDSP::FFT4

Source/ThirdParty/Windows/DirectX/include/XDSP.h, строка 225 · function

```
void XDSP::FFT4(__inout_ecount (uCount)XVECTOR * __restrict pReal,__inout_ecount (uCount)XVECTOR * __restrict pImaginary,const UINT32 uCount=1)
```

AST · строки 225–236

```
227 Вызывает DSPASSERT(pReal != NULL)
228 Вызывает DSPASSERT(pImaginary != NULL)
229 Вызывает DSPASSERT((UINT_PTR)pReal % 16 == 0)
230 Вызывает DSPASSERT((UINT_PTR)pImaginary % 16 == 0)
231 Вызывает DSPASSERT(ISPOWEROF2(uCount))
233 Цикл — for (UINT32 uIndex=0; uIndex<uCount; ++uIndex)
234   Вызывает ButterflyDIT4_1(pReal[uIndex], pImaginary[uIndex])
```

<a id="sym-2060857"></a>

## XDSP::DSPASSERT

Source/ThirdParty/Windows/DirectX/include/XDSP.h, строка 258 · prototype

```
XDSP::DSPASSERT(ISPOWEROF2 (uCount))
```

[Одноимённые определения макроса](macros.md#macro-471)

Употребления имени в той же области · [строка 227](symbols-2061.md#sym-2060856) · [строка 420](symbols-2061.md#sym-2060865)

<a id="sym-2060858"></a>

## XDSP::ButterflyDIT4_1

Source/ThirdParty/Windows/DirectX/include/XDSP.h, строка 274 · prototype

```
XDSP::ButterflyDIT4_1(oddsR,oddsI)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 234](symbols-2061.md#sym-2060856)

<a id="sym-2060859"></a>

## XDSP::ButterflyDIT4_1

Source/ThirdParty/Windows/DirectX/include/XDSP.h, строка 275 · prototype

```
XDSP::ButterflyDIT4_1(evensR,evensI)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 234](symbols-2061.md#sym-2060856)

<a id="sym-2060860"></a>

## XDSP::vmulComplex

Source/ThirdParty/Windows/DirectX/include/XDSP.h, строка 278 · prototype

```
XDSP::vmulComplex(r,i,oddsR,oddsI,wr1,wi1)
```

Реализация для этой записи пока не установлена.

<a id="sym-2060861"></a>

## XDSP::vmulComplex

Source/ThirdParty/Windows/DirectX/include/XDSP.h, строка 282 · prototype

```
XDSP::vmulComplex(r,i,oddsR,oddsI,wr2,wi2)
```

Реализация для этой записи пока не установлена.

<a id="sym-2060862"></a>

## XDSP::DSPASSERT

Source/ThirdParty/Windows/DirectX/include/XDSP.h, строка 308 · prototype

```
XDSP::DSPASSERT(ISPOWEROF2 (uCount))
```

[Одноимённые определения макроса](macros.md#macro-471)

Употребления имени в той же области · [строка 227](symbols-2061.md#sym-2060856) · [строка 420](symbols-2061.md#sym-2060865)

<a id="sym-2060863"></a>

## XDSP::DSPASSERT

Source/ThirdParty/Windows/DirectX/include/XDSP.h, строка 357 · prototype

```
XDSP::DSPASSERT(ISPOWEROF2 (uLength))
```

[Одноимённые определения макроса](macros.md#macro-471)

Употребления имени в той же области · [строка 227](symbols-2061.md#sym-2060856) · [строка 420](symbols-2061.md#sym-2060865)

<a id="sym-2060864"></a>

## XDSP::DSPASSERT

Source/ThirdParty/Windows/DirectX/include/XDSP.h, строка 358 · prototype

```
XDSP::DSPASSERT(ISPOWEROF2 (uCount))
```

[Одноимённые определения макроса](macros.md#macro-471)

Употребления имени в той же области · [строка 227](symbols-2061.md#sym-2060856) · [строка 420](symbols-2061.md#sym-2060865)

<a id="sym-2060865"></a>

## XDSP::FFTInitializeUnityTable

Source/ThirdParty/Windows/DirectX/include/XDSP.h, строка 418 · function

```
void XDSP::FFTInitializeUnityTable(__out_ecount (uLength)XVECTOR * __restrict pUnityTable,UINT32 uLength)
```

AST · строки 418–443

```
420 Вызывает DSPASSERT(pUnityTable != NULL)
421 Вызывает DSPASSERT(uLength > 16)
422 Вызывает DSPASSERT(ISPOWEROF2(uLength))
424 Объявляет — FLOAT32* __restrict pfUnityTable = (FLOAT32* __restrict)pUnityTable;
428 Тело цикла — do
429   Объявляет — FLOAT32 flStep = 6.283185307f / uLength;
430   Обновляет uLength операцией >>= с 2
434   Цикл — for (UINT32 i=0; i<4; ++i)
435     Цикл — for (UINT32 j=0; j<uLength; ++j)
436       Объявляет — UINT32 uIndex = (i*uLength) + j;
437       Записывает в pfUnityTable[uIndex] значение cosf(FLOAT32(i)*FLOAT32(j)*flStep)
438       Записывает в pfUnityTable[uIndex + uLength*4] значение -sinf(FLOAT32(i)*FLOAT32(j)*flStep)
441   Обновляет pfUnityTable операцией += с uLength*8
428 Условие продолжения — (uLength > 16)
```

<a id="sym-2060866"></a>

## XDSP::DSPASSERT

Source/ThirdParty/Windows/DirectX/include/XDSP.h, строка 518 · prototype

```
XDSP::DSPASSERT(ISPOWEROF2 (uLength))
```

[Одноимённые определения макроса](macros.md#macro-471)

Употребления имени в той же области · [строка 227](symbols-2061.md#sym-2060856) · [строка 420](symbols-2061.md#sym-2060865)

<a id="sym-2060867"></a>

## XDSP::Deinterleave

Source/ThirdParty/Windows/DirectX/include/XDSP.h, строка 651 · prototype

```
XDSP::Deinterleave(vRealTemp,pReal,uChannelCount,uLength)
```

Реализация для этой записи пока не установлена.

<a id="sym-2060868"></a>

## XDSP::Interleave

Source/ThirdParty/Windows/DirectX/include/XDSP.h, строка 744 · prototype

```
XDSP::Interleave(pReal,vImaginaryTemp,uChannelCount,uLength)
```

Реализация для этой записи пока не установлена.

<a id="sym-2060869"></a>

## XInputGetState

Source/ThirdParty/Windows/DirectX/include/XInput.h, строка 229 · prototype

```
DWORD WINAPI XInputGetState(__in DWORD dwUserIndex,__out XINPUT_STATE * pState)
```

Реализация для этой записи пока не установлена.

<a id="sym-2060870"></a>

## XInputSetState

Source/ThirdParty/Windows/DirectX/include/XInput.h, строка 235 · prototype

```
DWORD WINAPI XInputSetState(__in DWORD dwUserIndex,__in XINPUT_VIBRATION * pVibration)
```

Реализация для этой записи пока не установлена.

<a id="sym-2060871"></a>

## XInputGetCapabilities

Source/ThirdParty/Windows/DirectX/include/XInput.h, строка 241 · prototype

```
DWORD WINAPI XInputGetCapabilities(__in DWORD dwUserIndex,__in DWORD dwFlags,__out XINPUT_CAPABILITIES * pCapabilities)
```

Реализация для этой записи пока не установлена.

<a id="sym-2060872"></a>

## XInputEnable

Source/ThirdParty/Windows/DirectX/include/XInput.h, строка 248 · prototype

```
void WINAPI XInputEnable(__in BOOL enable)
```

Реализация для этой записи пока не установлена.

<a id="sym-2060873"></a>

## XInputGetDSoundAudioDeviceGuids

Source/ThirdParty/Windows/DirectX/include/XInput.h, строка 253 · prototype

```
DWORD WINAPI XInputGetDSoundAudioDeviceGuids(__in DWORD dwUserIndex,__out GUID * pDSoundRenderGuid,__out GUID * pDSoundCaptureGuid)
```

Реализация для этой записи пока не установлена.

<a id="sym-2060874"></a>

## XInputGetBatteryInformation

Source/ThirdParty/Windows/DirectX/include/XInput.h, строка 262 · prototype

```
DWORD WINAPI XInputGetBatteryInformation(__in DWORD dwUserIndex,__in BYTE devType,__out XINPUT_BATTERY_INFORMATION * pBatteryInformation)
```

Реализация для этой записи пока не установлена.

<a id="sym-2060875"></a>

## XInputGetKeystroke

Source/ThirdParty/Windows/DirectX/include/XInput.h, строка 269 · prototype

```
DWORD WINAPI XInputGetKeystroke(__in DWORD dwUserIndex,__reserved DWORD dwReserved,__out PXINPUT_KEYSTROKE pKeystroke)
```

Реализация для этой записи пока не установлена.

<a id="sym-2060876"></a>

## D3D10CreateDevice

Source/ThirdParty/Windows/DirectX/include/d3d10misc.h, строка 79 · prototype

```
HRESULT WINAPI D3D10CreateDevice(_In_opt_ IDXGIAdapter * pAdapter,D3D10_DRIVER_TYPE DriverType,HMODULE Software,UINT Flags,UINT SDKVersion,_Out_opt_ ID3D10Device ** ppDevice)
```

Комментарий исходника

```

D3D10CreateDevice
------------------

pAdapter
If NULL, D3D10CreateDevice will choose the primary adapter and
create a new instance from a temporarily created IDXGIFactory.
If non-NULL, D3D10CreateDevice will register the appropriate
device, if necessary (via IDXGIAdapter::RegisterDrver), before
creating the device.
DriverType
Specifies the driver type to be created: hardware, reference or
null.
Software
HMODULE of a DLL implementing a software rasterizer. Must be NULL for
non-Software driver types.
Flags
Any of those documented for D3D10CreateDevice.
SDKVersion
SDK version. Use the D3D10_SDK_VERSION macro.
ppDevice
Pointer to returned interface.

Return Values
Any of those documented for
CreateDXGIFactory
IDXGIFactory::EnumAdapters
IDXGIAdapter::RegisterDriver
D3D10CreateDevice
```

<a id="sym-2060877"></a>

## D3D10CreateDeviceAndSwapChain

Source/ThirdParty/Windows/DirectX/include/d3d10misc.h, строка 123 · prototype

```
HRESULT WINAPI D3D10CreateDeviceAndSwapChain(_In_opt_ IDXGIAdapter * pAdapter,D3D10_DRIVER_TYPE DriverType,HMODULE Software,UINT Flags,UINT SDKVersion,_In_opt_ DXGI_SWAP_CHAIN_DESC * pSwapChainDesc,_Out_opt_ IDXGISwapChain ** ppSwapChain,_Out_opt_ ID3D10Device ** ppDevice)
```

Комментарий исходника

```

D3D10CreateDeviceAndSwapChain
------------------------------

ppAdapter
If NULL, D3D10CreateDevice will choose the primary adapter and
create a new instance from a temporarily created IDXGIFactory.
If non-NULL, D3D10CreateDevice will register the appropriate
device, if necessary (via IDXGIAdapter::RegisterDrver), before
creating the device.
DriverType
Specifies the driver type to be created: hardware, reference or
null.
Software
HMODULE of a DLL implementing a software rasterizer. Must be NULL for
non-Software driver types.
Flags
Any of those documented for D3D10CreateDevice.
SDKVersion
SDK version. Use the D3D10_SDK_VERSION macro.
pSwapChainDesc
Swap chain description, may be NULL.
ppSwapChain
Pointer to returned interface. May be NULL.
ppDevice
Pointer to returned interface.

Return Values
Any of those documented for
CreateDXGIFactory
IDXGIFactory::EnumAdapters
IDXGIAdapter::RegisterDriver
D3D10CreateDevice
IDXGIFactory::CreateSwapChain
```

<a id="sym-2060878"></a>

## D3D10CreateBlob

Source/ThirdParty/Windows/DirectX/include/d3d10misc.h, строка 140 · prototype

```
HRESULT WINAPI D3D10CreateBlob(SIZE_T NumBytes,_Out_ LPD3D10BLOB * ppBuffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-2060879"></a>

## GetFeatureMask

Source/ThirdParty/Windows/DirectX/include/d3d10sdklayers.h, строка 115 · prototype

```
UINT STDMETHODCALLTYPE GetFeatureMask(void)
```

Явное объявление · строки 115–115

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060880"></a>

## SetPresentPerRenderOpDelay

Source/ThirdParty/Windows/DirectX/include/d3d10sdklayers.h, строка 117 · prototype

```
HRESULT STDMETHODCALLTYPE SetPresentPerRenderOpDelay(UINT Milliseconds)
```

Явное объявление · строки 117–117

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060881"></a>

## GetPresentPerRenderOpDelay

Source/ThirdParty/Windows/DirectX/include/d3d10sdklayers.h, строка 120 · prototype

```
UINT STDMETHODCALLTYPE GetPresentPerRenderOpDelay(void)
```

Явное объявление · строки 120–120

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060882"></a>

## SetSwapChain

Source/ThirdParty/Windows/DirectX/include/d3d10sdklayers.h, строка 122 · prototype

```
HRESULT STDMETHODCALLTYPE SetSwapChain(_In_opt_ IDXGISwapChain * pSwapChain)
```

Явное объявление · строки 122–122

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060883"></a>

## GetSwapChain

Source/ThirdParty/Windows/DirectX/include/d3d10sdklayers.h, строка 126 · prototype

```
HRESULT STDMETHODCALLTYPE GetSwapChain(_Out_ IDXGISwapChain ** ppSwapChain)
```

Явное объявление · строки 126–126

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060884"></a>

## Validate

Source/ThirdParty/Windows/DirectX/include/d3d10sdklayers.h, строка 130 · prototype

```
HRESULT STDMETHODCALLTYPE Validate(void)
```

Явное объявление · строки 130–130

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060885"></a>

## ID3D10DebugVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/d3d10sdklayers.h, строка 141 · prototype

```
BEGIN_INTERFACE ID3D10DebugVtbl::HRESULT(STDMETHODCALLTYPE * QueryInterface)
```

Явное объявление · строки 141–141

```
141 Объявляет указатель на функцию в поле QueryInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060886"></a>

## ID3D10DebugVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/d3d10sdklayers.h, строка 147 · prototype

```
ID3D10DebugVtbl::ULONG(STDMETHODCALLTYPE * AddRef)
```

Явное объявление · строки 147–147

```
147 Объявляет указатель на функцию в поле AddRef. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060887"></a>

## ID3D10DebugVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/d3d10sdklayers.h, строка 150 · prototype

```
ID3D10DebugVtbl::ULONG(STDMETHODCALLTYPE * Release)
```

Явное объявление · строки 150–150

```
150 Объявляет указатель на функцию в поле Release. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060888"></a>

## ID3D10DebugVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/d3d10sdklayers.h, строка 153 · prototype

```
ID3D10DebugVtbl::HRESULT(STDMETHODCALLTYPE * SetFeatureMask)
```

Явное объявление · строки 153–153

```
153 Объявляет указатель на функцию в поле SetFeatureMask. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060889"></a>

## ID3D10DebugVtbl::UINT

Source/ThirdParty/Windows/DirectX/include/d3d10sdklayers.h, строка 157 · prototype

```
ID3D10DebugVtbl::UINT(STDMETHODCALLTYPE * GetFeatureMask)
```

Явное объявление · строки 157–157

```
157 Объявляет указатель на функцию в поле GetFeatureMask. Тип результата — UINT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060890"></a>

## ID3D10DebugVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/d3d10sdklayers.h, строка 160 · prototype

```
ID3D10DebugVtbl::HRESULT(STDMETHODCALLTYPE * SetPresentPerRenderOpDelay)
```

Явное объявление · строки 160–160

```
160 Объявляет указатель на функцию в поле SetPresentPerRenderOpDelay. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060891"></a>

## ID3D10DebugVtbl::UINT

Source/ThirdParty/Windows/DirectX/include/d3d10sdklayers.h, строка 164 · prototype

```
ID3D10DebugVtbl::UINT(STDMETHODCALLTYPE * GetPresentPerRenderOpDelay)
```

Явное объявление · строки 164–164

```
164 Объявляет указатель на функцию в поле GetPresentPerRenderOpDelay. Тип результата — UINT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060892"></a>

## ID3D10DebugVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/d3d10sdklayers.h, строка 167 · prototype

```
ID3D10DebugVtbl::HRESULT(STDMETHODCALLTYPE * SetSwapChain)
```

Явное объявление · строки 167–167

```
167 Объявляет указатель на функцию в поле SetSwapChain. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060893"></a>

## ID3D10DebugVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/d3d10sdklayers.h, строка 172 · prototype

```
ID3D10DebugVtbl::HRESULT(STDMETHODCALLTYPE * GetSwapChain)
```

Явное объявление · строки 172–172

```
172 Объявляет указатель на функцию в поле GetSwapChain. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060894"></a>

## ID3D10DebugVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/d3d10sdklayers.h, строка 177 · prototype

```
ID3D10DebugVtbl::HRESULT(STDMETHODCALLTYPE * Validate)
```

Явное объявление · строки 177–177

```
177 Объявляет указатель на функцию в поле Validate. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060895"></a>

## GetUseRef

Source/ThirdParty/Windows/DirectX/include/d3d10sdklayers.h, строка 253 · prototype

```
BOOL STDMETHODCALLTYPE GetUseRef(void)
```

Явное объявление · строки 253–253

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060896"></a>

## ID3D10SwitchToRefVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/d3d10sdklayers.h, строка 264 · prototype

```
BEGIN_INTERFACE ID3D10SwitchToRefVtbl::HRESULT(STDMETHODCALLTYPE * QueryInterface)
```

Явное объявление · строки 264–264

```
264 Объявляет указатель на функцию в поле QueryInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060897"></a>

## ID3D10SwitchToRefVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/d3d10sdklayers.h, строка 270 · prototype

```
ID3D10SwitchToRefVtbl::ULONG(STDMETHODCALLTYPE * AddRef)
```

Явное объявление · строки 270–270

```
270 Объявляет указатель на функцию в поле AddRef. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060898"></a>

## ID3D10SwitchToRefVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/d3d10sdklayers.h, строка 273 · prototype

```
ID3D10SwitchToRefVtbl::ULONG(STDMETHODCALLTYPE * Release)
```

Явное объявление · строки 273–273

```
273 Объявляет указатель на функцию в поле Release. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060899"></a>

## ID3D10SwitchToRefVtbl::BOOL

Source/ThirdParty/Windows/DirectX/include/d3d10sdklayers.h, строка 276 · prototype

```
ID3D10SwitchToRefVtbl::BOOL(STDMETHODCALLTYPE * SetUseRef)
```

Явное объявление · строки 276–276

```
276 Объявляет указатель на функцию в поле SetUseRef. Тип результата — BOOL. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060900"></a>

## ID3D10SwitchToRefVtbl::BOOL

Source/ThirdParty/Windows/DirectX/include/d3d10sdklayers.h, строка 280 · prototype

```
ID3D10SwitchToRefVtbl::BOOL(STDMETHODCALLTYPE * GetUseRef)
```

Явное объявление · строки 280–280

```
280 Объявляет указатель на функцию в поле GetUseRef. Тип результата — BOOL. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060901"></a>

## D3D10_MESSAGE::_Field_size_

Source/ThirdParty/Windows/DirectX/include/d3d10sdklayers.h, строка 886 · prototype

```
D3D10_MESSAGE::_Field_size_(DescriptionByteLength) const
```

[Одноимённые определения макроса](macros.md#macro-2062)

Комментарий исходника

```
[annotation]
```

<a id="sym-2060902"></a>

## D3D10_INFO_QUEUE_FILTER_DESC::_Field_size_

Source/ThirdParty/Windows/DirectX/include/d3d10sdklayers.h, строка 894 · prototype

```
D3D10_INFO_QUEUE_FILTER_DESC::_Field_size_(NumCategories)
```

[Одноимённые определения макроса](macros.md#macro-2062)

Комментарий исходника

```
[annotation]
```

<a id="sym-2060903"></a>

## D3D10_INFO_QUEUE_FILTER_DESC::_Field_size_

Source/ThirdParty/Windows/DirectX/include/d3d10sdklayers.h, строка 897 · prototype

```
D3D10_INFO_QUEUE_FILTER_DESC::_Field_size_(NumSeverities)
```

[Одноимённые определения макроса](macros.md#macro-2062)

Комментарий исходника

```
[annotation]
```

<a id="sym-2060904"></a>

## D3D10_INFO_QUEUE_FILTER_DESC::_Field_size_

Source/ThirdParty/Windows/DirectX/include/d3d10sdklayers.h, строка 900 · prototype

```
D3D10_INFO_QUEUE_FILTER_DESC::_Field_size_(NumIDs)
```

[Одноимённые определения макроса](macros.md#macro-2062)

Комментарий исходника

```
[annotation]
```

<a id="sym-2060905"></a>

## ClearStoredMessages

Source/ThirdParty/Windows/DirectX/include/d3d10sdklayers.h, строка 934 · prototype

```
void STDMETHODCALLTYPE ClearStoredMessages(void)
```

Явное объявление · строки 934–934

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060906"></a>

## GetMessage

Source/ThirdParty/Windows/DirectX/include/d3d10sdklayers.h, строка 936 · prototype

```
HRESULT STDMETHODCALLTYPE GetMessage(_In_ UINT64 MessageIndex,_Out_writes_bytes_opt_ (* pMessageByteLength)D3D10_MESSAGE * pMessage,_Inout_ SIZE_T * pMessageByteLength)
```

Явное объявление · строки 936–936

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060907"></a>

## GetNumMessagesAllowedByStorageFilter

Source/ThirdParty/Windows/DirectX/include/d3d10sdklayers.h, строка 944 · prototype

```
UINT64 STDMETHODCALLTYPE GetNumMessagesAllowedByStorageFilter(void)
```

Явное объявление · строки 944–944

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060908"></a>

## GetNumMessagesDeniedByStorageFilter

Source/ThirdParty/Windows/DirectX/include/d3d10sdklayers.h, строка 946 · prototype

```
UINT64 STDMETHODCALLTYPE GetNumMessagesDeniedByStorageFilter(void)
```

Явное объявление · строки 946–946

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060909"></a>

## GetNumStoredMessages

Source/ThirdParty/Windows/DirectX/include/d3d10sdklayers.h, строка 948 · prototype

```
UINT64 STDMETHODCALLTYPE GetNumStoredMessages(void)
```

Явное объявление · строки 948–948

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060910"></a>

## GetNumStoredMessagesAllowedByRetrievalFilter

Source/ThirdParty/Windows/DirectX/include/d3d10sdklayers.h, строка 950 · prototype

```
UINT64 STDMETHODCALLTYPE GetNumStoredMessagesAllowedByRetrievalFilter(void)
```

Явное объявление · строки 950–950

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060911"></a>

## GetNumMessagesDiscardedByMessageCountLimit

Source/ThirdParty/Windows/DirectX/include/d3d10sdklayers.h, строка 952 · prototype

```
UINT64 STDMETHODCALLTYPE GetNumMessagesDiscardedByMessageCountLimit(void)
```

Явное объявление · строки 952–952

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060912"></a>

## GetMessageCountLimit

Source/ThirdParty/Windows/DirectX/include/d3d10sdklayers.h, строка 954 · prototype

```
UINT64 STDMETHODCALLTYPE GetMessageCountLimit(void)
```

Явное объявление · строки 954–954

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060913"></a>

## AddStorageFilterEntries

Source/ThirdParty/Windows/DirectX/include/d3d10sdklayers.h, строка 956 · prototype

```
HRESULT STDMETHODCALLTYPE AddStorageFilterEntries(_In_ D3D10_INFO_QUEUE_FILTER * pFilter)
```

Явное объявление · строки 956–956

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060914"></a>

## GetStorageFilter

Source/ThirdParty/Windows/DirectX/include/d3d10sdklayers.h, строка 960 · prototype

```
HRESULT STDMETHODCALLTYPE GetStorageFilter(_Out_writes_bytes_opt_ (* pFilterByteLength)D3D10_INFO_QUEUE_FILTER * pFilter,_Inout_ SIZE_T * pFilterByteLength)
```

Явное объявление · строки 960–960

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060915"></a>

## ClearStorageFilter

Source/ThirdParty/Windows/DirectX/include/d3d10sdklayers.h, строка 966 · prototype

```
void STDMETHODCALLTYPE ClearStorageFilter(void)
```

Явное объявление · строки 966–966

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060916"></a>

## PushEmptyStorageFilter

Source/ThirdParty/Windows/DirectX/include/d3d10sdklayers.h, строка 968 · prototype

```
HRESULT STDMETHODCALLTYPE PushEmptyStorageFilter(void)
```

Явное объявление · строки 968–968

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060917"></a>

## PushCopyOfStorageFilter

Source/ThirdParty/Windows/DirectX/include/d3d10sdklayers.h, строка 970 · prototype

```
HRESULT STDMETHODCALLTYPE PushCopyOfStorageFilter(void)
```

Явное объявление · строки 970–970

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060918"></a>

## PushStorageFilter

Source/ThirdParty/Windows/DirectX/include/d3d10sdklayers.h, строка 972 · prototype

```
HRESULT STDMETHODCALLTYPE PushStorageFilter(_In_ D3D10_INFO_QUEUE_FILTER * pFilter)
```

Явное объявление · строки 972–972

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060919"></a>

## PopStorageFilter

Source/ThirdParty/Windows/DirectX/include/d3d10sdklayers.h, строка 976 · prototype

```
void STDMETHODCALLTYPE PopStorageFilter(void)
```

Явное объявление · строки 976–976

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060920"></a>

## GetStorageFilterStackSize

Source/ThirdParty/Windows/DirectX/include/d3d10sdklayers.h, строка 978 · prototype

```
UINT STDMETHODCALLTYPE GetStorageFilterStackSize(void)
```

Явное объявление · строки 978–978

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060921"></a>

## AddRetrievalFilterEntries

Source/ThirdParty/Windows/DirectX/include/d3d10sdklayers.h, строка 980 · prototype

```
HRESULT STDMETHODCALLTYPE AddRetrievalFilterEntries(_In_ D3D10_INFO_QUEUE_FILTER * pFilter)
```

Явное объявление · строки 980–980

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060922"></a>

## GetRetrievalFilter

Source/ThirdParty/Windows/DirectX/include/d3d10sdklayers.h, строка 984 · prototype

```
HRESULT STDMETHODCALLTYPE GetRetrievalFilter(_Out_writes_bytes_opt_ (* pFilterByteLength)D3D10_INFO_QUEUE_FILTER * pFilter,_Inout_ SIZE_T * pFilterByteLength)
```

Явное объявление · строки 984–984

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060923"></a>

## ClearRetrievalFilter

Source/ThirdParty/Windows/DirectX/include/d3d10sdklayers.h, строка 990 · prototype

```
void STDMETHODCALLTYPE ClearRetrievalFilter(void)
```

Явное объявление · строки 990–990

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060924"></a>

## PushEmptyRetrievalFilter

Source/ThirdParty/Windows/DirectX/include/d3d10sdklayers.h, строка 992 · prototype

```
HRESULT STDMETHODCALLTYPE PushEmptyRetrievalFilter(void)
```

Явное объявление · строки 992–992

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060925"></a>

## PushCopyOfRetrievalFilter

Source/ThirdParty/Windows/DirectX/include/d3d10sdklayers.h, строка 994 · prototype

```
HRESULT STDMETHODCALLTYPE PushCopyOfRetrievalFilter(void)
```

Явное объявление · строки 994–994

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060926"></a>

## PushRetrievalFilter

Source/ThirdParty/Windows/DirectX/include/d3d10sdklayers.h, строка 996 · prototype

```
HRESULT STDMETHODCALLTYPE PushRetrievalFilter(_In_ D3D10_INFO_QUEUE_FILTER * pFilter)
```

Явное объявление · строки 996–996

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060927"></a>

## PopRetrievalFilter

Source/ThirdParty/Windows/DirectX/include/d3d10sdklayers.h, строка 1000 · prototype

```
void STDMETHODCALLTYPE PopRetrievalFilter(void)
```

Явное объявление · строки 1000–1000

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060928"></a>

## GetRetrievalFilterStackSize

Source/ThirdParty/Windows/DirectX/include/d3d10sdklayers.h, строка 1002 · prototype

```
UINT STDMETHODCALLTYPE GetRetrievalFilterStackSize(void)
```

Явное объявление · строки 1002–1002

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060929"></a>

## AddMessage

Source/ThirdParty/Windows/DirectX/include/d3d10sdklayers.h, строка 1004 · prototype

```
HRESULT STDMETHODCALLTYPE AddMessage(_In_ D3D10_MESSAGE_CATEGORY Category,_In_ D3D10_MESSAGE_SEVERITY Severity,_In_ D3D10_MESSAGE_ID ID,_In_ LPCSTR pDescription)
```

Явное объявление · строки 1004–1004

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060930"></a>

## AddApplicationMessage

Source/ThirdParty/Windows/DirectX/include/d3d10sdklayers.h, строка 1014 · prototype

```
HRESULT STDMETHODCALLTYPE AddApplicationMessage(_In_ D3D10_MESSAGE_SEVERITY Severity,_In_ LPCSTR pDescription)
```

Явное объявление · строки 1014–1014

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060931"></a>

## SetBreakOnCategory

Source/ThirdParty/Windows/DirectX/include/d3d10sdklayers.h, строка 1020 · prototype

```
HRESULT STDMETHODCALLTYPE SetBreakOnCategory(_In_ D3D10_MESSAGE_CATEGORY Category,_In_ BOOL bEnable)
```

Явное объявление · строки 1020–1020

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060932"></a>

## SetBreakOnSeverity

Source/ThirdParty/Windows/DirectX/include/d3d10sdklayers.h, строка 1026 · prototype

```
HRESULT STDMETHODCALLTYPE SetBreakOnSeverity(_In_ D3D10_MESSAGE_SEVERITY Severity,_In_ BOOL bEnable)
```

Явное объявление · строки 1026–1026

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060933"></a>

## SetBreakOnID

Source/ThirdParty/Windows/DirectX/include/d3d10sdklayers.h, строка 1032 · prototype

```
HRESULT STDMETHODCALLTYPE SetBreakOnID(_In_ D3D10_MESSAGE_ID ID,_In_ BOOL bEnable)
```

Явное объявление · строки 1032–1032

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060934"></a>

## GetBreakOnCategory

Source/ThirdParty/Windows/DirectX/include/d3d10sdklayers.h, строка 1038 · prototype

```
BOOL STDMETHODCALLTYPE GetBreakOnCategory(_In_ D3D10_MESSAGE_CATEGORY Category)
```

Явное объявление · строки 1038–1038

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060935"></a>

## GetBreakOnSeverity

Source/ThirdParty/Windows/DirectX/include/d3d10sdklayers.h, строка 1042 · prototype

```
BOOL STDMETHODCALLTYPE GetBreakOnSeverity(_In_ D3D10_MESSAGE_SEVERITY Severity)
```

Явное объявление · строки 1042–1042

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060936"></a>

## GetBreakOnID

Source/ThirdParty/Windows/DirectX/include/d3d10sdklayers.h, строка 1046 · prototype

```
BOOL STDMETHODCALLTYPE GetBreakOnID(_In_ D3D10_MESSAGE_ID ID)
```

Явное объявление · строки 1046–1046

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060937"></a>

## SetMuteDebugOutput

Source/ThirdParty/Windows/DirectX/include/d3d10sdklayers.h, строка 1050 · prototype

```
void STDMETHODCALLTYPE SetMuteDebugOutput(_In_ BOOL bMute)
```

Явное объявление · строки 1050–1050

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060938"></a>

## GetMuteDebugOutput

Source/ThirdParty/Windows/DirectX/include/d3d10sdklayers.h, строка 1054 · prototype

```
BOOL STDMETHODCALLTYPE GetMuteDebugOutput(void)
```

Явное объявление · строки 1054–1054

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060939"></a>

## ID3D10InfoQueueVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/d3d10sdklayers.h, строка 1065 · prototype

```
BEGIN_INTERFACE ID3D10InfoQueueVtbl::HRESULT(STDMETHODCALLTYPE * QueryInterface)
```

Явное объявление · строки 1065–1065

```
1065 Объявляет указатель на функцию в поле QueryInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060940"></a>

## ID3D10InfoQueueVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/d3d10sdklayers.h, строка 1071 · prototype

```
ID3D10InfoQueueVtbl::ULONG(STDMETHODCALLTYPE * AddRef)
```

Явное объявление · строки 1071–1071

```
1071 Объявляет указатель на функцию в поле AddRef. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060941"></a>

## ID3D10InfoQueueVtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/d3d10sdklayers.h, строка 1074 · prototype

```
ID3D10InfoQueueVtbl::ULONG(STDMETHODCALLTYPE * Release)
```

Явное объявление · строки 1074–1074

```
1074 Объявляет указатель на функцию в поле Release. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060942"></a>

## ID3D10InfoQueueVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/d3d10sdklayers.h, строка 1077 · prototype

```
ID3D10InfoQueueVtbl::HRESULT(STDMETHODCALLTYPE * SetMessageCountLimit)
```

Явное объявление · строки 1077–1077

```
1077 Объявляет указатель на функцию в поле SetMessageCountLimit. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060943"></a>

## ID3D10InfoQueueVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/d3d10sdklayers.h, строка 1085 · prototype

```
ID3D10InfoQueueVtbl::HRESULT(STDMETHODCALLTYPE * GetMessage)
```

Явное объявление · строки 1085–1085

```
1085 Объявляет указатель на функцию в поле GetMessage. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060944"></a>

## ID3D10InfoQueueVtbl::UINT64

Source/ThirdParty/Windows/DirectX/include/d3d10sdklayers.h, строка 1094 · prototype

```
ID3D10InfoQueueVtbl::UINT64(STDMETHODCALLTYPE * GetNumMessagesAllowedByStorageFilter)
```

Явное объявление · строки 1094–1094

```
1094 Объявляет указатель на функцию в поле GetNumMessagesAllowedByStorageFilter. Тип результата — UINT64. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060945"></a>

## ID3D10InfoQueueVtbl::UINT64

Source/ThirdParty/Windows/DirectX/include/d3d10sdklayers.h, строка 1097 · prototype

```
ID3D10InfoQueueVtbl::UINT64(STDMETHODCALLTYPE * GetNumMessagesDeniedByStorageFilter)
```

Явное объявление · строки 1097–1097

```
1097 Объявляет указатель на функцию в поле GetNumMessagesDeniedByStorageFilter. Тип результата — UINT64. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060946"></a>

## ID3D10InfoQueueVtbl::UINT64

Source/ThirdParty/Windows/DirectX/include/d3d10sdklayers.h, строка 1100 · prototype

```
ID3D10InfoQueueVtbl::UINT64(STDMETHODCALLTYPE * GetNumStoredMessages)
```

Явное объявление · строки 1100–1100

```
1100 Объявляет указатель на функцию в поле GetNumStoredMessages. Тип результата — UINT64. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060947"></a>

## ID3D10InfoQueueVtbl::UINT64

Source/ThirdParty/Windows/DirectX/include/d3d10sdklayers.h, строка 1103 · prototype

```
ID3D10InfoQueueVtbl::UINT64(STDMETHODCALLTYPE * GetNumStoredMessagesAllowedByRetrievalFilter)
```

Явное объявление · строки 1103–1103

```
1103 Объявляет указатель на функцию в поле GetNumStoredMessagesAllowedByRetrievalFilter. Тип результата — UINT64. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060948"></a>

## ID3D10InfoQueueVtbl::UINT64

Source/ThirdParty/Windows/DirectX/include/d3d10sdklayers.h, строка 1106 · prototype

```
ID3D10InfoQueueVtbl::UINT64(STDMETHODCALLTYPE * GetNumMessagesDiscardedByMessageCountLimit)
```

Явное объявление · строки 1106–1106

```
1106 Объявляет указатель на функцию в поле GetNumMessagesDiscardedByMessageCountLimit. Тип результата — UINT64. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060949"></a>

## ID3D10InfoQueueVtbl::UINT64

Source/ThirdParty/Windows/DirectX/include/d3d10sdklayers.h, строка 1109 · prototype

```
ID3D10InfoQueueVtbl::UINT64(STDMETHODCALLTYPE * GetMessageCountLimit)
```

Явное объявление · строки 1109–1109

```
1109 Объявляет указатель на функцию в поле GetMessageCountLimit. Тип результата — UINT64. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060950"></a>

## ID3D10InfoQueueVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/d3d10sdklayers.h, строка 1112 · prototype

```
ID3D10InfoQueueVtbl::HRESULT(STDMETHODCALLTYPE * AddStorageFilterEntries)
```

Явное объявление · строки 1112–1112

```
1112 Объявляет указатель на функцию в поле AddStorageFilterEntries. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060951"></a>

## ID3D10InfoQueueVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/d3d10sdklayers.h, строка 1117 · prototype

```
ID3D10InfoQueueVtbl::HRESULT(STDMETHODCALLTYPE * GetStorageFilter)
```

Явное объявление · строки 1117–1117

```
1117 Объявляет указатель на функцию в поле GetStorageFilter. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060952"></a>

## ID3D10InfoQueueVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/d3d10sdklayers.h, строка 1127 · prototype

```
ID3D10InfoQueueVtbl::HRESULT(STDMETHODCALLTYPE * PushEmptyStorageFilter)
```

Явное объявление · строки 1127–1127

```
1127 Объявляет указатель на функцию в поле PushEmptyStorageFilter. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060953"></a>

## ID3D10InfoQueueVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/d3d10sdklayers.h, строка 1130 · prototype

```
ID3D10InfoQueueVtbl::HRESULT(STDMETHODCALLTYPE * PushCopyOfStorageFilter)
```

Явное объявление · строки 1130–1130

```
1130 Объявляет указатель на функцию в поле PushCopyOfStorageFilter. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060954"></a>

## ID3D10InfoQueueVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/d3d10sdklayers.h, строка 1133 · prototype

```
ID3D10InfoQueueVtbl::HRESULT(STDMETHODCALLTYPE * PushStorageFilter)
```

Явное объявление · строки 1133–1133

```
1133 Объявляет указатель на функцию в поле PushStorageFilter. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060955"></a>

## ID3D10InfoQueueVtbl::UINT

Source/ThirdParty/Windows/DirectX/include/d3d10sdklayers.h, строка 1141 · prototype

```
ID3D10InfoQueueVtbl::UINT(STDMETHODCALLTYPE * GetStorageFilterStackSize)
```

Явное объявление · строки 1141–1141

```
1141 Объявляет указатель на функцию в поле GetStorageFilterStackSize. Тип результата — UINT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060956"></a>

## ID3D10InfoQueueVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/d3d10sdklayers.h, строка 1144 · prototype

```
ID3D10InfoQueueVtbl::HRESULT(STDMETHODCALLTYPE * AddRetrievalFilterEntries)
```

Явное объявление · строки 1144–1144

```
1144 Объявляет указатель на функцию в поле AddRetrievalFilterEntries. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060957"></a>

## ID3D10InfoQueueVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/d3d10sdklayers.h, строка 1149 · prototype

```
ID3D10InfoQueueVtbl::HRESULT(STDMETHODCALLTYPE * GetRetrievalFilter)
```

Явное объявление · строки 1149–1149

```
1149 Объявляет указатель на функцию в поле GetRetrievalFilter. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060958"></a>

## ID3D10InfoQueueVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/d3d10sdklayers.h, строка 1159 · prototype

```
ID3D10InfoQueueVtbl::HRESULT(STDMETHODCALLTYPE * PushEmptyRetrievalFilter)
```

Явное объявление · строки 1159–1159

```
1159 Объявляет указатель на функцию в поле PushEmptyRetrievalFilter. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060959"></a>

## ID3D10InfoQueueVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/d3d10sdklayers.h, строка 1162 · prototype

```
ID3D10InfoQueueVtbl::HRESULT(STDMETHODCALLTYPE * PushCopyOfRetrievalFilter)
```

Явное объявление · строки 1162–1162

```
1162 Объявляет указатель на функцию в поле PushCopyOfRetrievalFilter. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060960"></a>

## ID3D10InfoQueueVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/d3d10sdklayers.h, строка 1165 · prototype

```
ID3D10InfoQueueVtbl::HRESULT(STDMETHODCALLTYPE * PushRetrievalFilter)
```

Явное объявление · строки 1165–1165

```
1165 Объявляет указатель на функцию в поле PushRetrievalFilter. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060961"></a>

## ID3D10InfoQueueVtbl::UINT

Source/ThirdParty/Windows/DirectX/include/d3d10sdklayers.h, строка 1173 · prototype

```
ID3D10InfoQueueVtbl::UINT(STDMETHODCALLTYPE * GetRetrievalFilterStackSize)
```

Явное объявление · строки 1173–1173

```
1173 Объявляет указатель на функцию в поле GetRetrievalFilterStackSize. Тип результата — UINT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060962"></a>

## ID3D10InfoQueueVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/d3d10sdklayers.h, строка 1176 · prototype

```
ID3D10InfoQueueVtbl::HRESULT(STDMETHODCALLTYPE * AddMessage)
```

Явное объявление · строки 1176–1176

```
1176 Объявляет указатель на функцию в поле AddMessage. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060963"></a>

## ID3D10InfoQueueVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/d3d10sdklayers.h, строка 1187 · prototype

```
ID3D10InfoQueueVtbl::HRESULT(STDMETHODCALLTYPE * AddApplicationMessage)
```

Явное объявление · строки 1187–1187

```
1187 Объявляет указатель на функцию в поле AddApplicationMessage. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060964"></a>

## ID3D10InfoQueueVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/d3d10sdklayers.h, строка 1194 · prototype

```
ID3D10InfoQueueVtbl::HRESULT(STDMETHODCALLTYPE * SetBreakOnCategory)
```

Явное объявление · строки 1194–1194

```
1194 Объявляет указатель на функцию в поле SetBreakOnCategory. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060965"></a>

## ID3D10InfoQueueVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/d3d10sdklayers.h, строка 1201 · prototype

```
ID3D10InfoQueueVtbl::HRESULT(STDMETHODCALLTYPE * SetBreakOnSeverity)
```

Явное объявление · строки 1201–1201

```
1201 Объявляет указатель на функцию в поле SetBreakOnSeverity. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060966"></a>

## ID3D10InfoQueueVtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/d3d10sdklayers.h, строка 1208 · prototype

```
ID3D10InfoQueueVtbl::HRESULT(STDMETHODCALLTYPE * SetBreakOnID)
```

Явное объявление · строки 1208–1208

```
1208 Объявляет указатель на функцию в поле SetBreakOnID. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060967"></a>

## ID3D10InfoQueueVtbl::BOOL

Source/ThirdParty/Windows/DirectX/include/d3d10sdklayers.h, строка 1215 · prototype

```
ID3D10InfoQueueVtbl::BOOL(STDMETHODCALLTYPE * GetBreakOnCategory)
```

Явное объявление · строки 1215–1215

```
1215 Объявляет указатель на функцию в поле GetBreakOnCategory. Тип результата — BOOL. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060968"></a>

## ID3D10InfoQueueVtbl::BOOL

Source/ThirdParty/Windows/DirectX/include/d3d10sdklayers.h, строка 1220 · prototype

```
ID3D10InfoQueueVtbl::BOOL(STDMETHODCALLTYPE * GetBreakOnSeverity)
```

Явное объявление · строки 1220–1220

```
1220 Объявляет указатель на функцию в поле GetBreakOnSeverity. Тип результата — BOOL. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060969"></a>

## ID3D10InfoQueueVtbl::BOOL

Source/ThirdParty/Windows/DirectX/include/d3d10sdklayers.h, строка 1225 · prototype

```
ID3D10InfoQueueVtbl::BOOL(STDMETHODCALLTYPE * GetBreakOnID)
```

Явное объявление · строки 1225–1225

```
1225 Объявляет указатель на функцию в поле GetBreakOnID. Тип результата — BOOL. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060970"></a>

## ID3D10InfoQueueVtbl::BOOL

Source/ThirdParty/Windows/DirectX/include/d3d10sdklayers.h, строка 1235 · prototype

```
ID3D10InfoQueueVtbl::BOOL(STDMETHODCALLTYPE * GetMuteDebugOutput)
```

Явное объявление · строки 1235–1235

```
1235 Объявляет указатель на функцию в поле GetMuteDebugOutput. Тип результата — BOOL. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060971"></a>

## CopyTileMappings

Source/ThirdParty/Windows/DirectX/include/d3d11_2.h, строка 195 · prototype

```
HRESULT STDMETHODCALLTYPE CopyTileMappings(_In_ ID3D11Resource * pDestTiledResource,_In_ const D3D11_TILED_RESOURCE_COORDINATE * pDestRegionStartCoordinate,_In_ ID3D11Resource * pSourceTiledResource,_In_ const D3D11_TILED_RESOURCE_COORDINATE * pSourceRegionStartCoordinate,_In_ const D3D11_TILE_REGION_SIZE * pTileRegionSize,_In_ UINT Flags)
```

Явное объявление · строки 195–195

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060972"></a>

## CopyTiles

Source/ThirdParty/Windows/DirectX/include/d3d11_2.h, строка 209 · prototype

```
void STDMETHODCALLTYPE CopyTiles(_In_ ID3D11Resource * pTiledResource,_In_ const D3D11_TILED_RESOURCE_COORDINATE * pTileRegionStartCoordinate,_In_ const D3D11_TILE_REGION_SIZE * pTileRegionSize,_In_ ID3D11Buffer * pBuffer,_In_ UINT64 BufferStartOffsetInBytes,_In_ UINT Flags)
```

Явное объявление · строки 209–209

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060973"></a>

## UpdateTiles

Source/ThirdParty/Windows/DirectX/include/d3d11_2.h, строка 223 · prototype

```
void STDMETHODCALLTYPE UpdateTiles(_In_ ID3D11Resource * pDestTiledResource,_In_ const D3D11_TILED_RESOURCE_COORDINATE * pDestTileRegionStartCoordinate,_In_ const D3D11_TILE_REGION_SIZE * pDestTileRegionSize,_In_ const void * pSourceTileData,_In_ UINT Flags)
```

Явное объявление · строки 223–223

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060974"></a>

## ResizeTilePool

Source/ThirdParty/Windows/DirectX/include/d3d11_2.h, строка 235 · prototype

```
HRESULT STDMETHODCALLTYPE ResizeTilePool(_In_ ID3D11Buffer * pTilePool,_In_ UINT64 NewSizeInBytes)
```

Явное объявление · строки 235–235

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060975"></a>

## TiledResourceBarrier

Source/ThirdParty/Windows/DirectX/include/d3d11_2.h, строка 241 · prototype

```
void STDMETHODCALLTYPE TiledResourceBarrier(_In_opt_ ID3D11DeviceChild * pTiledResourceOrViewAccessBeforeBarrier,_In_opt_ ID3D11DeviceChild * pTiledResourceOrViewAccessAfterBarrier)
```

Явное объявление · строки 241–241

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060976"></a>

## IsAnnotationEnabled

Source/ThirdParty/Windows/DirectX/include/d3d11_2.h, строка 247 · prototype

```
BOOL STDMETHODCALLTYPE IsAnnotationEnabled(void)
```

Явное объявление · строки 247–247

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060977"></a>

## SetMarkerInt

Source/ThirdParty/Windows/DirectX/include/d3d11_2.h, строка 249 · prototype

```
void STDMETHODCALLTYPE SetMarkerInt(_In_ LPCWSTR pLabel,INT Data)
```

Явное объявление · строки 249–249

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060978"></a>

## BeginEventInt

Source/ThirdParty/Windows/DirectX/include/d3d11_2.h, строка 254 · prototype

```
void STDMETHODCALLTYPE BeginEventInt(_In_ LPCWSTR pLabel,INT Data)
```

Явное объявление · строки 254–254

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060979"></a>

## EndEvent

Source/ThirdParty/Windows/DirectX/include/d3d11_2.h, строка 259 · prototype

```
void STDMETHODCALLTYPE EndEvent(void)
```

Явное объявление · строки 259–259

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060980"></a>

## ID3D11DeviceContext2Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/d3d11_2.h, строка 270 · prototype

```
BEGIN_INTERFACE ID3D11DeviceContext2Vtbl::HRESULT(STDMETHODCALLTYPE * QueryInterface)
```

Явное объявление · строки 270–270

```
270 Объявляет указатель на функцию в поле QueryInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060981"></a>

## ID3D11DeviceContext2Vtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/d3d11_2.h, строка 276 · prototype

```
ID3D11DeviceContext2Vtbl::ULONG(STDMETHODCALLTYPE * AddRef)
```

Явное объявление · строки 276–276

```
276 Объявляет указатель на функцию в поле AddRef. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060982"></a>

## ID3D11DeviceContext2Vtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/d3d11_2.h, строка 279 · prototype

```
ID3D11DeviceContext2Vtbl::ULONG(STDMETHODCALLTYPE * Release)
```

Явное объявление · строки 279–279

```
279 Объявляет указатель на функцию в поле Release. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060983"></a>

## ID3D11DeviceContext2Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/d3d11_2.h, строка 287 · prototype

```
ID3D11DeviceContext2Vtbl::HRESULT(STDMETHODCALLTYPE * GetPrivateData)
```

Явное объявление · строки 287–287

```
287 Объявляет указатель на функцию в поле GetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060984"></a>

## ID3D11DeviceContext2Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/d3d11_2.h, строка 296 · prototype

```
ID3D11DeviceContext2Vtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateData)
```

Явное объявление · строки 296–296

```
296 Объявляет указатель на функцию в поле SetPrivateData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060985"></a>

## ID3D11DeviceContext2Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/d3d11_2.h, строка 305 · prototype

```
ID3D11DeviceContext2Vtbl::HRESULT(STDMETHODCALLTYPE * SetPrivateDataInterface)
```

Явное объявление · строки 305–305

```
305 Объявляет указатель на функцию в поле SetPrivateDataInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060986"></a>

## ID3D11DeviceContext2Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/d3d11_2.h, строка 371 · prototype

```
ID3D11DeviceContext2Vtbl::HRESULT(STDMETHODCALLTYPE * Map)
```

Явное объявление · строки 371–371

```
371 Объявляет указатель на функцию в поле Map. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060987"></a>

## ID3D11DeviceContext2Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/d3d11_2.h, строка 501 · prototype

```
ID3D11DeviceContext2Vtbl::HRESULT(STDMETHODCALLTYPE * GetData)
```

Явное объявление · строки 501–501

```
501 Объявляет указатель на функцию в поле GetData. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060988"></a>

## ID3D11DeviceContext2Vtbl::FLOAT

Source/ThirdParty/Windows/DirectX/include/d3d11_2.h, строка 733 · prototype

```
ID3D11DeviceContext2Vtbl::FLOAT(STDMETHODCALLTYPE * GetResourceMinLOD)
```

Явное объявление · строки 733–733

```
733 Объявляет указатель на функцию в поле GetResourceMinLOD. Тип результата — FLOAT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060989"></a>

## ID3D11DeviceContext2Vtbl::D3D11_DEVICE_CONTEXT_TYPE

Source/ThirdParty/Windows/DirectX/include/d3d11_2.h, строка 1209 · prototype

```
ID3D11DeviceContext2Vtbl::D3D11_DEVICE_CONTEXT_TYPE(STDMETHODCALLTYPE * GetType)
```

Явное объявление · строки 1209–1209

```
1209 Объявляет указатель на функцию в поле GetType. Тип результата — D3D11_DEVICE_CONTEXT_TYPE. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060990"></a>

## ID3D11DeviceContext2Vtbl::UINT

Source/ThirdParty/Windows/DirectX/include/d3d11_2.h, строка 1212 · prototype

```
ID3D11DeviceContext2Vtbl::UINT(STDMETHODCALLTYPE * GetContextFlags)
```

Явное объявление · строки 1212–1212

```
1212 Объявляет указатель на функцию в поле GetContextFlags. Тип результата — UINT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060991"></a>

## ID3D11DeviceContext2Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/d3d11_2.h, строка 1215 · prototype

```
ID3D11DeviceContext2Vtbl::HRESULT(STDMETHODCALLTYPE * FinishCommandList)
```

Явное объявление · строки 1215–1215

```
1215 Объявляет указатель на функцию в поле FinishCommandList. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060992"></a>

## ID3D11DeviceContext2Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/d3d11_2.h, строка 1450 · prototype

```
ID3D11DeviceContext2Vtbl::HRESULT(STDMETHODCALLTYPE * UpdateTileMappings)
```

Явное объявление · строки 1450–1450

```
1450 Объявляет указатель на функцию в поле UpdateTileMappings. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060993"></a>

## ID3D11DeviceContext2Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/d3d11_2.h, строка 1473 · prototype

```
ID3D11DeviceContext2Vtbl::HRESULT(STDMETHODCALLTYPE * CopyTileMappings)
```

Явное объявление · строки 1473–1473

```
1473 Объявляет указатель на функцию в поле CopyTileMappings. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060994"></a>

## ID3D11DeviceContext2Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/d3d11_2.h, строка 1516 · prototype

```
ID3D11DeviceContext2Vtbl::HRESULT(STDMETHODCALLTYPE * ResizeTilePool)
```

Явное объявление · строки 1516–1516

```
1516 Объявляет указатель на функцию в поле ResizeTilePool. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060995"></a>

## ID3D11DeviceContext2Vtbl::BOOL

Source/ThirdParty/Windows/DirectX/include/d3d11_2.h, строка 1530 · prototype

```
ID3D11DeviceContext2Vtbl::BOOL(STDMETHODCALLTYPE * IsAnnotationEnabled)
```

Явное объявление · строки 1530–1530

```
1530 Объявляет указатель на функцию в поле IsAnnotationEnabled. Тип результата — BOOL. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2060996"></a>

## CreateDeferredContext2

Source/ThirdParty/Windows/DirectX/include/d3d11_2.h, строка 2027 · prototype

```
HRESULT STDMETHODCALLTYPE CreateDeferredContext2(UINT ContextFlags,_COM_Outptr_opt_ ID3D11DeviceContext2 ** ppDeferredContext)
```

Явное объявление · строки 2027–2027

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060997"></a>

## GetResourceTiling

Source/ThirdParty/Windows/DirectX/include/d3d11_2.h, строка 2032 · prototype

```
void STDMETHODCALLTYPE GetResourceTiling(_In_ ID3D11Resource * pTiledResource,_Out_opt_ UINT * pNumTilesForEntireResource,_Out_opt_ D3D11_PACKED_MIP_DESC * pPackedMipDesc,_Out_opt_ D3D11_TILE_SHAPE * pStandardTileShapeForNonPackedMips,_Inout_opt_ UINT * pNumSubresourceTilings,_In_ UINT FirstSubresourceTilingToGet,_Out_writes_ (* pNumSubresourceTilings)D3D11_SUBRESOURCE_TILING * pSubresourceTilingsForNonPackedMips)
```

Явное объявление · строки 2032–2032

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060998"></a>

## CheckMultisampleQualityLevels1

Source/ThirdParty/Windows/DirectX/include/d3d11_2.h, строка 2048 · prototype

```
HRESULT STDMETHODCALLTYPE CheckMultisampleQualityLevels1(_In_ DXGI_FORMAT Format,_In_ UINT SampleCount,_In_ UINT Flags,_Out_ UINT * pNumQualityLevels)
```

Явное объявление · строки 2048–2048

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2060999"></a>

## ID3D11Device2Vtbl::HRESULT

Source/ThirdParty/Windows/DirectX/include/d3d11_2.h, строка 2067 · prototype

```
BEGIN_INTERFACE ID3D11Device2Vtbl::HRESULT(STDMETHODCALLTYPE * QueryInterface)
```

Явное объявление · строки 2067–2067

```
2067 Объявляет указатель на функцию в поле QueryInterface. Тип результата — HRESULT. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

<a id="sym-2061000"></a>

## ID3D11Device2Vtbl::ULONG

Source/ThirdParty/Windows/DirectX/include/d3d11_2.h, строка 2073 · prototype

```
ID3D11Device2Vtbl::ULONG(STDMETHODCALLTYPE * AddRef)
```

Явное объявление · строки 2073–2073

```
2073 Объявляет указатель на функцию в поле AddRef. Тип результата — ULONG. Вызов через это поле исполняет назначенную реализацию согласно таблице интерфейса.
```

