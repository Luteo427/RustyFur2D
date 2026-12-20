# Записи 1787001–1788000

[По модулям](README.md) · [Предыдущий том](symbols-1787.md) · [Следующий том](symbols-1789.md)

<a id="sym-1787001"></a>

## CEnumPins::CEnumPins

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 618 · prototype

```
CEnumPins::CEnumPins(__in CBaseFilter * pFilter,__in_opt CEnumPins * pEnumPins)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787002"></a>

## CEnumPins::~CEnumPins

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 622 · prototype

```
CEnumPins::~CEnumPins()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787003"></a>

## CEnumPins::QueryInterface

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 625 · prototype

```
STDMETHODIMP CEnumPins::QueryInterface(REFIID riid,__deref_out void ** ppv)
```

Комментарий исходника

```
IUnknown
```

<a id="sym-1787004"></a>

## CEnumPins::AddRef

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 626 · prototype

```
ULONG CEnumPins::AddRef()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787005"></a>

## CEnumPins::Release

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 627 · prototype

```
ULONG CEnumPins::Release()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787006"></a>

## CEnumPins::Next

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 630 · prototype

```
STDMETHODIMP CEnumPins::Next(ULONG cPins,__out_ecount (cPins)IPin ** ppPins,__out_opt ULONG * pcFetched)
```

Комментарий исходника

```
IEnumPins
```

<a id="sym-1787007"></a>

## CEnumPins::Skip

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 636 · prototype

```
STDMETHODIMP CEnumPins::Skip(ULONG cPins)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787008"></a>

## CEnumPins::Reset

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 637 · prototype

```
STDMETHODIMP CEnumPins::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787009"></a>

## CEnumPins::Clone

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 638 · prototype

```
STDMETHODIMP CEnumPins::Clone(__deref_out IEnumPins ** ppEnum)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787010"></a>

## CEnumMediaTypes::AreWeOutOfSync

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 668 · function

```
BOOL CEnumMediaTypes::AreWeOutOfSync()
```

AST · строки 668–670

```
669 Возвращает (m_pPin->GetMediaTypeVersion() == m_Version ? FALSE : TRUE)
```

<a id="sym-1787011"></a>

## CEnumMediaTypes::CEnumMediaTypes

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 674 · prototype

```
CEnumMediaTypes::CEnumMediaTypes(__in CBasePin * pPin,__in_opt CEnumMediaTypes * pEnumMediaTypes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787012"></a>

## CEnumMediaTypes::~CEnumMediaTypes

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 678 · prototype

```
CEnumMediaTypes::~CEnumMediaTypes()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787013"></a>

## CEnumMediaTypes::QueryInterface

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 681 · prototype

```
STDMETHODIMP CEnumMediaTypes::QueryInterface(REFIID riid,__deref_out void ** ppv)
```

Комментарий исходника

```
IUnknown
```

<a id="sym-1787014"></a>

## CEnumMediaTypes::AddRef

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 682 · prototype

```
ULONG CEnumMediaTypes::AddRef()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787015"></a>

## CEnumMediaTypes::Release

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 683 · prototype

```
ULONG CEnumMediaTypes::Release()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787016"></a>

## CEnumMediaTypes::Next

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 686 · prototype

```
STDMETHODIMP CEnumMediaTypes::Next(ULONG cMediaTypes,__out_ecount (cMediaTypes)AM_MEDIA_TYPE ** ppMediaTypes,__out_opt ULONG * pcFetched)
```

Комментарий исходника

```
IEnumMediaTypes
```

<a id="sym-1787017"></a>

## CEnumMediaTypes::Skip

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 692 · prototype

```
STDMETHODIMP CEnumMediaTypes::Skip(ULONG cMediaTypes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787018"></a>

## CEnumMediaTypes::Reset

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 693 · prototype

```
STDMETHODIMP CEnumMediaTypes::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787019"></a>

## CEnumMediaTypes::Clone

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 694 · prototype

```
STDMETHODIMP CEnumMediaTypes::Clone(__deref_out IEnumMediaTypes ** ppEnum)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787020"></a>

## CBaseOutputPin::CBaseOutputPin

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 723 · prototype

```
CBaseOutputPin::CBaseOutputPin(__in_opt LPCTSTR pObjectName,__in CBaseFilter * pFilter,__in CCritSec * pLock,__inout HRESULT * phr,__in_opt LPCWSTR pName)
```

Вхождение вызова · строки 723–728

```
723 В теле другой функции вызывается CBaseOutputPin( __in_opt LPCTSTR pObjectName, __in CBaseFilter *pFilter, __in CCritSec *pLock, __inout HRESULT *phr, __in_opt LPCWSTR pName). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1787021"></a>

## CBaseOutputPin::CBaseOutputPin

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 730 · prototype

```
CBaseOutputPin::CBaseOutputPin(__in_opt LPCSTR pObjectName,__in CBaseFilter * pFilter,__in CCritSec * pLock,__inout HRESULT * phr,__in_opt LPCWSTR pName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787022"></a>

## CBaseOutputPin::CompleteConnect

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 738 · prototype

```
HRESULT CBaseOutputPin::CompleteConnect(IPin * pReceivePin)
```

Комментарий исходника

```
override CompleteConnect() so we can negotiate an allocator
```

<a id="sym-1787023"></a>

## CBaseOutputPin::DecideAllocator

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 742 · prototype

```
HRESULT CBaseOutputPin::DecideAllocator(IMemInputPin * pPin,__deref_out IMemAllocator ** pAlloc)
```

Комментарий исходника

```
negotiate the allocator and its buffer size/count and other properties
Calls DecideBufferSize to set properties
```

<a id="sym-1787024"></a>

## CBaseOutputPin::DecideBufferSize

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 749 · prototype

```
HRESULT CBaseOutputPin::DecideBufferSize(IMemAllocator * pAlloc,__inout ALLOCATOR_PROPERTIES * ppropInputRequest)
```

Комментарий исходника

```
override this to set the buffer size and count. Return an error
if the size/count is not to your liking.
The allocator properties passed in are those requested by the
input pin - use eg the alignment and prefix members if you have
no preference on these.
```

<a id="sym-1787025"></a>

## CBaseOutputPin::GetDeliveryBuffer

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 755 · prototype

```
HRESULT CBaseOutputPin::GetDeliveryBuffer(__deref_out IMediaSample ** ppSample,__in_opt REFERENCE_TIME * pStartTime,__in_opt REFERENCE_TIME * pEndTime,DWORD dwFlags)
```

Комментарий исходника

```
returns an empty sample buffer from the allocator
```

<a id="sym-1787026"></a>

## CBaseOutputPin::Deliver

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 764 · prototype

```
HRESULT CBaseOutputPin::Deliver(IMediaSample *)
```

Комментарий исходника

```
deliver a filled-in sample to the connected input pin
note - you need to release it after calling this. The receiving
pin will addref the sample if it needs to hold it beyond the
call.
```

<a id="sym-1787027"></a>

## CBaseOutputPin::InitAllocator

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 767 · prototype

```
HRESULT CBaseOutputPin::InitAllocator(__deref_out IMemAllocator ** ppAlloc)
```

Комментарий исходника

```
override this to control the connection
```

<a id="sym-1787028"></a>

## CBaseOutputPin::CheckConnect

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 768 · prototype

```
HRESULT CBaseOutputPin::CheckConnect(IPin * pPin)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787029"></a>

## CBaseOutputPin::BreakConnect

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 769 · prototype

```
HRESULT CBaseOutputPin::BreakConnect()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787030"></a>

## CBaseOutputPin::Active

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 772 · prototype

```
HRESULT CBaseOutputPin::Active(void)
```

Комментарий исходника

```
override to call Commit and Decommit
```

<a id="sym-1787031"></a>

## CBaseOutputPin::Inactive

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 773 · prototype

```
HRESULT CBaseOutputPin::Inactive(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787032"></a>

## CBaseOutputPin::EndOfStream

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 777 · prototype

```
STDMETHODIMP CBaseOutputPin::EndOfStream(void)
```

Комментарий исходника

```
we have a default handling of EndOfStream which is to return
an error, since this should be called on input pins only
```

<a id="sym-1787033"></a>

## CBaseOutputPin::DeliverEndOfStream

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 781 · prototype

```
HRESULT CBaseOutputPin::DeliverEndOfStream(void)
```

Комментарий исходника

```
called from elsewhere in our filter to pass EOS downstream to
our connected input pin
```

<a id="sym-1787034"></a>

## CBaseOutputPin::BeginFlush

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 786 · prototype

```
STDMETHODIMP CBaseOutputPin::BeginFlush(void)
```

Комментарий исходника

```
same for Begin/EndFlush - we handle Begin/EndFlush since it
is an error on an output pin, and we have Deliver methods to
call the methods on the connected pin
```

<a id="sym-1787035"></a>

## CBaseOutputPin::EndFlush

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 787 · prototype

```
STDMETHODIMP CBaseOutputPin::EndFlush(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787036"></a>

## CBaseOutputPin::DeliverBeginFlush

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 788 · prototype

```
HRESULT CBaseOutputPin::DeliverBeginFlush(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787037"></a>

## CBaseOutputPin::DeliverEndFlush

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 789 · prototype

```
HRESULT CBaseOutputPin::DeliverEndFlush(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787038"></a>

## CBaseOutputPin::DeliverNewSegment

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 793 · prototype

```
HRESULT CBaseOutputPin::DeliverNewSegment(REFERENCE_TIME tStart,REFERENCE_TIME tStop,double dRate)
```

Комментарий исходника

```
deliver NewSegment to connected pin - you will need to
override this if you queue any data in your output pin.
```

<a id="sym-1787039"></a>

## CBaseInputPin::CBaseInputPin

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 841 · prototype

```
CBaseInputPin::CBaseInputPin(__in_opt LPCTSTR pObjectName,__in CBaseFilter * pFilter,__in CCritSec * pLock,__inout HRESULT * phr,__in_opt LPCWSTR pName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787040"></a>

## CBaseInputPin::CBaseInputPin

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 848 · prototype

```
CBaseInputPin::CBaseInputPin(__in_opt LPCSTR pObjectName,__in CBaseFilter * pFilter,__in CCritSec * pLock,__inout HRESULT * phr,__in_opt LPCWSTR pName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787041"></a>

## CBaseInputPin::~CBaseInputPin

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 855 · prototype

```
CBaseInputPin::~CBaseInputPin()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787042"></a>

## CBaseInputPin::NonDelegatingQueryInterface

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 860 · prototype

```
DECLARE_IUNKNOWN STDMETHODIMP CBaseInputPin::NonDelegatingQueryInterface(REFIID riid,__deref_out void ** ppv)
```

Комментарий исходника

```
override this to publicise our interfaces
```

<a id="sym-1787043"></a>

## CBaseInputPin::GetAllocator

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 864 · prototype

```
STDMETHODIMP CBaseInputPin::GetAllocator(__deref_out IMemAllocator ** ppAllocator)
```

Комментарий исходника

```
return the allocator interface that this input pin
would like the output pin to use
```

<a id="sym-1787044"></a>

## CBaseInputPin::NotifyAllocator

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 868 · prototype

```
STDMETHODIMP CBaseInputPin::NotifyAllocator(IMemAllocator * pAllocator,BOOL bReadOnly)
```

Комментарий исходника

```
tell the input pin which allocator the output pin is actually
going to use.
```

<a id="sym-1787045"></a>

## CBaseInputPin::Receive

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 873 · prototype

```
STDMETHODIMP CBaseInputPin::Receive(IMediaSample * pSample)
```

Комментарий исходника

```
do something with this media sample
```

<a id="sym-1787046"></a>

## CBaseInputPin::ReceiveMultiple

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 876 · prototype

```
STDMETHODIMP CBaseInputPin::ReceiveMultiple(__in_ecount (nSamples)IMediaSample ** pSamples,long nSamples,__out long * nSamplesProcessed)
```

Комментарий исходника

```
do something with these media samples
```

<a id="sym-1787047"></a>

## CBaseInputPin::ReceiveCanBlock

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 882 · prototype

```
STDMETHODIMP CBaseInputPin::ReceiveCanBlock()
```

Комментарий исходника

```
See if Receive() blocks
```

<a id="sym-1787048"></a>

## CBaseInputPin::BeginFlush

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 888 · prototype

```
STDMETHODIMP CBaseInputPin::BeginFlush(void)
```

Комментарий исходника

```
Default handling for BeginFlush - call at the beginning
of your implementation (makes sure that all Receive calls
fail). After calling this, you need to free any queued data
and then call downstream.
```

<a id="sym-1787049"></a>

## CBaseInputPin::EndFlush

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 895 · prototype

```
STDMETHODIMP CBaseInputPin::EndFlush(void)
```

Комментарий исходника

```
default handling for EndFlush - call at end of your implementation
- before calling this, ensure that there is no queued data and no thread
pushing any more without a further receive, then call downstream,
then call this method to clear the m_bFlushing flag and re-enable
receives
```

<a id="sym-1787050"></a>

## CBaseInputPin::GetAllocatorRequirements

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 901 · prototype

```
STDMETHODIMP CBaseInputPin::GetAllocatorRequirements(__out ALLOCATOR_PROPERTIES * pProps)
```

Комментарий исходника

```
this method is optional (can return E_NOTIMPL).
default implementation returns E_NOTIMPL. Override if you have
specific alignment or prefix needs, but could use an upstream
allocator
```

<a id="sym-1787051"></a>

## CBaseInputPin::BreakConnect

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 904 · prototype

```
HRESULT CBaseInputPin::BreakConnect()
```

Комментарий исходника

```
Release the pin's allocator.
```

<a id="sym-1787052"></a>

## CBaseInputPin::IsReadOnly

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 907 · function

```
BOOL CBaseInputPin::IsReadOnly()
```

AST · строки 907–909

```
908 Возвращает m_bReadOnly
```

<a id="sym-1787053"></a>

## CBaseInputPin::IsFlushing

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 912 · function

```
BOOL CBaseInputPin::IsFlushing()
```

AST · строки 912–914

```
913 Возвращает m_bFlushing
```

<a id="sym-1787054"></a>

## CBaseInputPin::CheckStreaming

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 918 · prototype

```
HRESULT CBaseInputPin::CheckStreaming()
```

Комментарий исходника

```
Override this for checking whether it's OK to process samples
Also call this from EndOfStream.
```

<a id="sym-1787055"></a>

## CBaseInputPin::PassNotify

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 921 · prototype

```
HRESULT CBaseInputPin::PassNotify(Quality & q)
```

Комментарий исходника

```
Pass a Quality notification on to the appropriate sink
```

<a id="sym-1787056"></a>

## CBaseInputPin::Notify

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 928 · prototype

```
STDMETHODIMP CBaseInputPin::Notify(IBaseFilter * pSender,Quality q)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787057"></a>

## CBaseInputPin::Inactive

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 935 · prototype

```
HRESULT CBaseInputPin::Inactive(void)
```

Комментарий исходника

```
switch the pin to inactive state - may already be inactive
```

<a id="sym-1787058"></a>

## CBaseInputPin::SampleProps

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 938 · function

```
AM_SAMPLE2_PROPERTIES * CBaseInputPin::SampleProps()
```

AST · строки 938–941

```
939 Вызывает ASSERT(m_SampleProps.cbData != 0)
940 Возвращает &m_SampleProps
```

<a id="sym-1787059"></a>

## CDynamicOutputPin::CDynamicOutputPin

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 954 · prototype

```
CDynamicOutputPin::CDynamicOutputPin(__in_opt LPCSTR pObjectName,__in CBaseFilter * pFilter,__in CCritSec * pLock,__inout HRESULT * phr,__in_opt LPCWSTR pName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787060"></a>

## CDynamicOutputPin::CDynamicOutputPin

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 962 · prototype

```
CDynamicOutputPin::CDynamicOutputPin(__in_opt LPCTSTR pObjectName,__in CBaseFilter * pFilter,__in CCritSec * pLock,__inout HRESULT * phr,__in_opt LPCWSTR pName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787061"></a>

## CDynamicOutputPin::~CDynamicOutputPin

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 969 · prototype

```
CDynamicOutputPin::~CDynamicOutputPin()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787062"></a>

## CDynamicOutputPin::NonDelegatingQueryInterface

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 973 · prototype

```
DECLARE_IUNKNOWN STDMETHODIMP CDynamicOutputPin::NonDelegatingQueryInterface(REFIID riid,__deref_out void ** ppv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787063"></a>

## CDynamicOutputPin::Disconnect

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 976 · prototype

```
STDMETHODIMP CDynamicOutputPin::Disconnect(void)
```

Комментарий исходника

```
IPin Methods
```

<a id="sym-1787064"></a>

## CDynamicOutputPin::Block

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 979 · prototype

```
STDMETHODIMP CDynamicOutputPin::Block(DWORD dwBlockFlags,HANDLE hEvent)
```

Комментарий исходника

```
IPinFlowControl Methods
```

<a id="sym-1787065"></a>

## CDynamicOutputPin::SetConfigInfo

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 982 · prototype

```
void CDynamicOutputPin::SetConfigInfo(IGraphConfig * pGraphConfig,HANDLE hStopEvent)
```

Комментарий исходника

```
Set graph config info
```

<a id="sym-1787066"></a>

## CDynamicOutputPin::Deliver

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 985 · prototype

```
HRESULT CDynamicOutputPin::Deliver(IMediaSample * pSample)
```

[Разбор связанной реализации](symbols-1788.md#sym-1787093)

<a id="sym-1787067"></a>

## CDynamicOutputPin::DeliverEndOfStream

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 986 · prototype

```
HRESULT CDynamicOutputPin::DeliverEndOfStream(void)
```

[Разбор связанной реализации](symbols-1788.md#sym-1787094)

<a id="sym-1787068"></a>

## CDynamicOutputPin::DeliverNewSegment

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 987 · prototype

```
HRESULT CDynamicOutputPin::DeliverNewSegment(REFERENCE_TIME tStart,REFERENCE_TIME tStop,double dRate)
```

[Разбор связанной реализации](symbols-1788.md#sym-1787095)

<a id="sym-1787069"></a>

## CDynamicOutputPin::DeliverBeginFlush

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 990 · prototype

```
HRESULT CDynamicOutputPin::DeliverBeginFlush(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787070"></a>

## CDynamicOutputPin::DeliverEndFlush

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 991 · prototype

```
HRESULT CDynamicOutputPin::DeliverEndFlush(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787071"></a>

## CDynamicOutputPin::Inactive

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 993 · prototype

```
HRESULT CDynamicOutputPin::Inactive(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787072"></a>

## CDynamicOutputPin::Active

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 994 · prototype

```
HRESULT CDynamicOutputPin::Active(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787073"></a>

## CDynamicOutputPin::CompleteConnect

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 995 · prototype

```
HRESULT CDynamicOutputPin::CompleteConnect(IPin * pReceivePin)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787074"></a>

## CDynamicOutputPin::StartUsingOutputPin

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 997 · prototype

```
HRESULT CDynamicOutputPin::StartUsingOutputPin(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787075"></a>

## CDynamicOutputPin::StopUsingOutputPin

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 998 · prototype

```
void CDynamicOutputPin::StopUsingOutputPin(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787076"></a>

## CDynamicOutputPin::StreamingThreadUsingOutputPin

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 999 · prototype

```
bool CDynamicOutputPin::StreamingThreadUsingOutputPin(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787077"></a>

## CDynamicOutputPin::ChangeOutputFormat

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 1001 · prototype

```
HRESULT CDynamicOutputPin::ChangeOutputFormat(const AM_MEDIA_TYPE * pmt,REFERENCE_TIME tSegmentStart,REFERENCE_TIME tSegmentStop,double dSegmentRate)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787078"></a>

## CDynamicOutputPin::ChangeMediaType

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 1008 · prototype

```
HRESULT CDynamicOutputPin::ChangeMediaType(const CMediaType * pmt)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787079"></a>

## CDynamicOutputPin::DynamicReconnect

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 1009 · prototype

```
HRESULT CDynamicOutputPin::DynamicReconnect(const CMediaType * pmt)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787080"></a>

## CDynamicOutputPin::SynchronousBlockOutputPin

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 1012 · prototype

```
HRESULT CDynamicOutputPin::SynchronousBlockOutputPin(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787081"></a>

## CDynamicOutputPin::AsynchronousBlockOutputPin

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 1013 · prototype

```
HRESULT CDynamicOutputPin::AsynchronousBlockOutputPin(HANDLE hNotifyCallerPinBlockedEvent)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787082"></a>

## CDynamicOutputPin::UnblockOutputPin

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 1014 · prototype

```
HRESULT CDynamicOutputPin::UnblockOutputPin(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787083"></a>

## CDynamicOutputPin::BlockOutputPin

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 1016 · prototype

```
void CDynamicOutputPin::BlockOutputPin(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787084"></a>

## CDynamicOutputPin::ResetBlockState

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 1017 · prototype

```
void CDynamicOutputPin::ResetBlockState(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787085"></a>

## CDynamicOutputPin::WaitEvent

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 1019 · prototype

```
HRESULT CDynamicOutputPin::WaitEvent(HANDLE hEvent)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787086"></a>

## CDynamicOutputPin::Initialize

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 1075 · prototype

```
HRESULT CDynamicOutputPin::Initialize(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787087"></a>

## CDynamicOutputPin::ChangeMediaTypeHelper

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 1076 · prototype

```
HRESULT CDynamicOutputPin::ChangeMediaTypeHelper(const CMediaType * pmt)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787088"></a>

## CDynamicOutputPin::AssertValid

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 1079 · prototype

```
void CDynamicOutputPin::AssertValid(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787089"></a>

## CAutoUsingOutputPin::CAutoUsingOutputPin

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 1086 · prototype

```
CAutoUsingOutputPin::CAutoUsingOutputPin(__in CDynamicOutputPin * pOutputPin,__inout HRESULT * phr)
```

[Разбор связанной реализации](symbols-1788.md#sym-1787091)

<a id="sym-1787090"></a>

## CAutoUsingOutputPin::~CAutoUsingOutputPin

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 1087 · prototype

```
CAutoUsingOutputPin::~CAutoUsingOutputPin()
```

[Разбор связанной реализации](symbols-1788.md#sym-1787092)

<a id="sym-1787091"></a>

## CAutoUsingOutputPin::CAutoUsingOutputPin

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 1093 · function

```
CAutoUsingOutputPin::CAutoUsingOutputPin(__in CDynamicOutputPin * pOutputPin,__inout HRESULT * phr)
```

AST · строки 1093–1111

```
1093 Инициализирует — : m_pOutputPin(NULL)
1097 Вызывает ASSERT( NULL != pOutputPin )
1098 Вызывает ASSERT( NULL != phr )
1101 Вызывает ASSERT( S_OK == *phr )
1103 Объявляет — HRESULT hr = pOutputPin->StartUsingOutputPin();
1104 Если ( FAILED( hr ) )
1106   Записывает в *phr значение hr
1107   Завершает вызов без значения
1110 Записывает в m_pOutputPin значение pOutputPin
```

<a id="sym-1787092"></a>

## CAutoUsingOutputPin::~CAutoUsingOutputPin

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 1113 · function

```
CAutoUsingOutputPin::~CAutoUsingOutputPin()
```

AST · строки 1113–1119

```
1115 Если ( NULL != m_pOutputPin )
1117   Вызывает m_pOutputPin->StopUsingOutputPin()
```

<a id="sym-1787093"></a>

## CDynamicOutputPin::Deliver

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 1123 · function

```
HRESULT CDynamicOutputPin::Deliver(IMediaSample * pSample)
```

AST · строки 1123–1130

```
1127 Вызывает ASSERT(StreamingThreadUsingOutputPin())
1129 Возвращает CBaseOutputPin::Deliver(pSample)
```

<a id="sym-1787094"></a>

## CDynamicOutputPin::DeliverEndOfStream

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 1132 · function

```
HRESULT CDynamicOutputPin::DeliverEndOfStream(void)
```

AST · строки 1132–1139

```
1136 Вызывает ASSERT( StreamingThreadUsingOutputPin() )
1138 Возвращает CBaseOutputPin::DeliverEndOfStream()
```

<a id="sym-1787095"></a>

## CDynamicOutputPin::DeliverNewSegment

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 1141 · function

```
HRESULT CDynamicOutputPin::DeliverNewSegment(REFERENCE_TIME tStart,REFERENCE_TIME tStop,double dRate)
```

AST · строки 1141–1148

```
1145 Вызывает ASSERT(StreamingThreadUsingOutputPin())
1147 Возвращает CBaseOutputPin::DeliverNewSegment(tStart, tStop, dRate)
```

<a id="sym-1787096"></a>

## CMediaSample::__field_ecount_opt

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 1216 · prototype

```
CMediaSample::__field_ecount_opt(m_cbBuffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787097"></a>

## CMediaSample::CMediaSample

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 1233 · prototype

```
CMediaSample::CMediaSample(__in_opt LPCTSTR pName,__in_opt CBaseAllocator * pAllocator,__inout_opt HRESULT * phr,__in_bcount_opt (length)LPBYTE pBuffer=NULL,LONG length=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787098"></a>

## CMediaSample::CMediaSample

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 1240 · prototype

```
CMediaSample::CMediaSample(__in_opt LPCSTR pName,__in_opt CBaseAllocator * pAllocator,__inout_opt HRESULT * phr,__in_bcount_opt (length)LPBYTE pBuffer=NULL,LONG length=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787099"></a>

## CMediaSample::~CMediaSample

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 1248 · prototype

```
CMediaSample::~CMediaSample()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787100"></a>

## CMediaSample::QueryInterface

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 1252 · prototype

```
STDMETHODIMP CMediaSample::QueryInterface(REFIID riid,__deref_out void ** ppv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787101"></a>

## CMediaSample::AddRef

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 1253 · prototype

```
ULONG CMediaSample::AddRef()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787102"></a>

## CMediaSample::Release

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 1254 · prototype

```
ULONG CMediaSample::Release()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787103"></a>

## CMediaSample::SetPointer

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 1260 · prototype

```
HRESULT CMediaSample::SetPointer(__in_bcount (cBytes)BYTE * ptr,LONG cBytes)
```

Комментарий исходника

```
set the buffer pointer and length. Used by allocators that
want variable sized pointers or pointers into already-read data.
This is only available through a CMediaSample* not an IMediaSample*
and so cannot be changed by clients.
```

<a id="sym-1787104"></a>

## CMediaSample::GetPointer

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 1263 · prototype

```
STDMETHODIMP CMediaSample::GetPointer(__deref_out BYTE ** ppBuffer)
```

Комментарий исходника

```
Get me a read/write pointer to this buffer's memory.
```

<a id="sym-1787105"></a>

## CMediaSample::GetSize

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 1265 · prototype

```
LONG CMediaSample::GetSize(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787106"></a>

## CMediaSample::GetTime

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 1268 · prototype

```
STDMETHODIMP CMediaSample::GetTime(__out REFERENCE_TIME * pTimeStart,__out REFERENCE_TIME * pTimeEnd)
```

Комментарий исходника

```
get the stream time at which this sample should start and finish.
```

<a id="sym-1787107"></a>

## CMediaSample::SetTime

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 1274 · prototype

```
STDMETHODIMP CMediaSample::SetTime(__in_opt REFERENCE_TIME * pTimeStart,__in_opt REFERENCE_TIME * pTimeEnd)
```

Комментарий исходника

```
Set the stream time at which this sample should start and finish.
```

<a id="sym-1787108"></a>

## CMediaSample::IsSyncPoint

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 1278 · prototype

```
STDMETHODIMP CMediaSample::IsSyncPoint(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787109"></a>

## CMediaSample::SetSyncPoint

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 1279 · prototype

```
STDMETHODIMP CMediaSample::SetSyncPoint(BOOL bIsSyncPoint)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787110"></a>

## CMediaSample::IsPreroll

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 1280 · prototype

```
STDMETHODIMP CMediaSample::IsPreroll(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787111"></a>

## CMediaSample::SetPreroll

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 1281 · prototype

```
STDMETHODIMP CMediaSample::SetPreroll(BOOL bIsPreroll)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787112"></a>

## CMediaSample::GetActualDataLength

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 1283 · prototype

```
LONG CMediaSample::GetActualDataLength(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787113"></a>

## CMediaSample::SetActualDataLength

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 1284 · prototype

```
STDMETHODIMP CMediaSample::SetActualDataLength(LONG lActual)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787114"></a>

## CMediaSample::GetMediaType

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 1288 · prototype

```
STDMETHODIMP CMediaSample::GetMediaType(__deref_out AM_MEDIA_TYPE ** ppMediaType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787115"></a>

## CMediaSample::SetMediaType

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 1289 · prototype

```
STDMETHODIMP CMediaSample::SetMediaType(__in_opt AM_MEDIA_TYPE * pMediaType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787116"></a>

## CMediaSample::IsDiscontinuity

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 1294 · prototype

```
STDMETHODIMP CMediaSample::IsDiscontinuity(void)
```

Комментарий исходника

```
returns S_OK if there is a discontinuity in the data (this same is
not a continuation of the previous stream of data
- there has been a seek).
```

<a id="sym-1787117"></a>

## CMediaSample::SetDiscontinuity

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 1297 · prototype

```
STDMETHODIMP CMediaSample::SetDiscontinuity(BOOL bDiscontinuity)
```

Комментарий исходника

```
set the discontinuity property - TRUE if this sample is not a
continuation, but a new sample after a seek.
```

<a id="sym-1787118"></a>

## CMediaSample::GetMediaTime

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 1300 · prototype

```
STDMETHODIMP CMediaSample::GetMediaTime(__out LONGLONG * pTimeStart,__out LONGLONG * pTimeEnd)
```

Комментарий исходника

```
get the media times for this sample
```

<a id="sym-1787119"></a>

## CMediaSample::SetMediaTime

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 1306 · prototype

```
STDMETHODIMP CMediaSample::SetMediaTime(__in_opt LONGLONG * pTimeStart,__in_opt LONGLONG * pTimeEnd)
```

Комментарий исходника

```
Set the media times for this sample
```

<a id="sym-1787120"></a>

## CMediaSample::GetProperties

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 1312 · prototype

```
STDMETHODIMP CMediaSample::GetProperties(DWORD cbProperties,__out_bcount (cbProperties)BYTE * pbProperties)
```

Комментарий исходника

```
Set and get properties (IMediaSample2)
```

<a id="sym-1787121"></a>

## CMediaSample::SetProperties

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 1317 · prototype

```
STDMETHODIMP CMediaSample::SetProperties(DWORD cbProperties,__in_bcount (cbProperties)const BYTE * pbProperties)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787122"></a>

## CBaseAllocator::NextSample

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 1347 · function

```
CMediaSample * & CBaseAllocator::NextSample(__in CMediaSample * pSample)
```

Границы Ctags · строки 1347–1350

```
1349 Возвращает pSample->m_pNext
```

<a id="sym-1787123"></a>

## CBaseAllocator::CSampleList::CSampleList

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 1356 · function

```
CBaseAllocator::CSampleList::CSampleList()
```

AST · строки 1356–1356

```
1356 Инициализирует — : m_List(NULL), m_nOnList(0)
1356 Пустое тело функции.
```

<a id="sym-1787124"></a>

## CBaseAllocator::CSampleList::~CSampleList

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 1358 · function

```
CBaseAllocator::CSampleList::~CSampleList()
```

Передаёт управление ASSERT с аргументами m_nOnList == 0. Сам вызов записан как отдельная инструкция.

AST · строки 1358–1361

```
1360 Вызывает ASSERT(m_nOnList == 0)
```

<a id="sym-1787125"></a>

## CBaseAllocator::CSampleList::Head

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 1363 · function

```
CMediaSample * CBaseAllocator::CSampleList::Head() const
```

AST · строки 1363–1363

```
1363 Возвращает m_List
```

<a id="sym-1787126"></a>

## CBaseAllocator::CSampleList::Next

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 1364 · function

```
CMediaSample * CBaseAllocator::CSampleList::Next(__in CMediaSample * pSample) const
```

Возвращает результат CBaseAllocator::NextSample с аргументами pSample. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1364–1364

```
1364 Возвращает CBaseAllocator::NextSample(pSample)
```

<a id="sym-1787127"></a>

## CBaseAllocator::CSampleList::GetCount

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 1365 · function

```
int CBaseAllocator::CSampleList::GetCount() const
```

AST · строки 1365–1365

```
1365 Возвращает m_nOnList
```

<a id="sym-1787128"></a>

## CBaseAllocator::CSampleList::Add

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 1366 · function

```
void CBaseAllocator::CSampleList::Add(__inout CMediaSample * pSample)
```

AST · строки 1366–1372

```
1368 Вызывает ASSERT(pSample != NULL)
1369 Записывает в CBaseAllocator::NextSample(pSample) значение m_List
1370 Записывает в m_List значение pSample
1371 Операция — m_nOnList++
```

<a id="sym-1787129"></a>

## CBaseAllocator::CSampleList::RemoveHead

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 1373 · function

```
CMediaSample * CBaseAllocator::CSampleList::RemoveHead()
```

AST · строки 1373–1381

```
1375 Объявляет — CMediaSample *pSample = m_List;
1376 Если (pSample != NULL)
1377   Записывает в m_List значение CBaseAllocator::NextSample(m_List)
1378   Операция — m_nOnList--
1380 Возвращает pSample
```

<a id="sym-1787130"></a>

## CBaseAllocator::CSampleList::Remove

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 1382 · prototype

```
void CBaseAllocator::CSampleList::Remove(__inout CMediaSample * pSample)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787131"></a>

## CBaseAllocator::Free

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 1450 · prototype

```
void CBaseAllocator::Free(void)
```

Комментарий исходника

```
called to decommit the memory when the last buffer is freed
pure virtual - need to override this
```

<a id="sym-1787132"></a>

## CBaseAllocator::Alloc

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 1453 · prototype

```
HRESULT CBaseAllocator::Alloc(void)
```

Комментарий исходника

```
override to allocate the memory when commit called
```

<a id="sym-1787133"></a>

## CBaseAllocator::CBaseAllocator

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 1457 · prototype

```
CBaseAllocator::CBaseAllocator(__in_opt LPCTSTR,__inout_opt LPUNKNOWN,__inout HRESULT *,BOOL bEvent=TRUE,BOOL fEnableReleaseCallback=FALSE)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787134"></a>

## CBaseAllocator::CBaseAllocator

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 1461 · prototype

```
CBaseAllocator::CBaseAllocator(__in_opt LPCSTR,__inout_opt LPUNKNOWN,__inout HRESULT *,BOOL bEvent=TRUE,BOOL fEnableReleaseCallback=FALSE)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787135"></a>

## CBaseAllocator::~CBaseAllocator

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 1465 · prototype

```
CBaseAllocator::~CBaseAllocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787136"></a>

## CBaseAllocator::NonDelegatingQueryInterface

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 1470 · prototype

```
DECLARE_IUNKNOWN STDMETHODIMP CBaseAllocator::NonDelegatingQueryInterface(REFIID riid,__deref_out void ** ppv)
```

Комментарий исходника

```
override this to publicise our interfaces
```

<a id="sym-1787137"></a>

## CBaseAllocator::SetProperties

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 1472 · prototype

```
STDMETHODIMP CBaseAllocator::SetProperties(__in ALLOCATOR_PROPERTIES * pRequest,__out ALLOCATOR_PROPERTIES * pActual)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787138"></a>

## CBaseAllocator::GetProperties

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 1477 · prototype

```
STDMETHODIMP CBaseAllocator::GetProperties(__out ALLOCATOR_PROPERTIES * pProps)
```

Комментарий исходника

```
return the properties actually being used on this allocator
```

<a id="sym-1787139"></a>

## CBaseAllocator::Commit

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 1482 · prototype

```
STDMETHODIMP CBaseAllocator::Commit()
```

Комментарий исходника

```
override Commit to allocate memory. We handle the GetBuffer
state changes
```

<a id="sym-1787140"></a>

## CBaseAllocator::Decommit

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 1486 · prototype

```
STDMETHODIMP CBaseAllocator::Decommit()
```

Комментарий исходника

```
override this to handle the memory freeing. We handle any outstanding
GetBuffer calls
```

<a id="sym-1787141"></a>

## CBaseAllocator::GetBuffer

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 1497 · prototype

```
STDMETHODIMP CBaseAllocator::GetBuffer(__deref_out IMediaSample ** ppBuffer,__in_opt REFERENCE_TIME * pStartTime,__in_opt REFERENCE_TIME * pEndTime,DWORD dwFlags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787142"></a>

## CBaseAllocator::ReleaseBuffer

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 1503 · prototype

```
STDMETHODIMP CBaseAllocator::ReleaseBuffer(IMediaSample * pBuffer)
```

Комментарий исходника

```
final release of a CMediaSample will call this
```

<a id="sym-1787143"></a>

## CBaseAllocator::SetNotify

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 1506 · prototype

```
STDMETHODIMP CBaseAllocator::SetNotify(IMemAllocatorNotifyCallbackTemp * pNotify)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787144"></a>

## CBaseAllocator::GetFreeCount

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 1508 · prototype

```
STDMETHODIMP CBaseAllocator::GetFreeCount(__out LONG * plBuffersFree)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787145"></a>

## CBaseAllocator::NotifySample

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 1511 · prototype

```
void CBaseAllocator::NotifySample()
```

Комментарий исходника

```
Notify that a sample is available
```

<a id="sym-1787146"></a>

## CBaseAllocator::SetWaiting

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 1514 · function

```
void CBaseAllocator::SetWaiting()
```

AST · строки 1514–1514

```
1514 Операция — m_lWaiting++
```

<a id="sym-1787147"></a>

## CreateMemoryAllocator

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 1535 · prototype

```
STDAPI CreateMemoryAllocator(__deref_out IMemAllocator ** ppAllocator)
```

Комментарий исходника

```
Make me one from quartz.dll
```

<a id="sym-1787148"></a>

## CMemAllocator::Free

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 1546 · prototype

```
void CMemAllocator::Free(void)
```

Комментарий исходника

```
override to free the memory when decommit completes
- we actually do nothing, and save the memory until deletion.
```

<a id="sym-1787149"></a>

## CMemAllocator::ReallyFree

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 1550 · prototype

```
void CMemAllocator::ReallyFree(void)
```

Комментарий исходника

```
called from the destructor (and from Alloc if changing size/count) to
actually free up the memory
```

<a id="sym-1787150"></a>

## CMemAllocator::Alloc

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 1553 · prototype

```
HRESULT CMemAllocator::Alloc(void)
```

Комментарий исходника

```
overriden to allocate the memory when commit called
```

<a id="sym-1787151"></a>

## CMemAllocator::CreateInstance

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 1557 · prototype

```
CUnknown * CMemAllocator::CreateInstance(__inout_opt LPUNKNOWN,__inout HRESULT *)
```

Комментарий исходника

```
This goes in the factory template table to create new instances
```

<a id="sym-1787152"></a>

## CMemAllocator::SetProperties

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 1559 · prototype

```
STDMETHODIMP CMemAllocator::SetProperties(__in ALLOCATOR_PROPERTIES * pRequest,__out ALLOCATOR_PROPERTIES * pActual)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787153"></a>

## CMemAllocator::CMemAllocator

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 1563 · prototype

```
CMemAllocator::CMemAllocator(__in_opt LPCTSTR,__inout_opt LPUNKNOWN,__inout HRESULT *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787154"></a>

## CMemAllocator::CMemAllocator

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 1565 · prototype

```
CMemAllocator::CMemAllocator(__in_opt LPCSTR,__inout_opt LPUNKNOWN,__inout HRESULT *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787155"></a>

## CMemAllocator::~CMemAllocator

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 1567 · prototype

```
CMemAllocator::~CMemAllocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787156"></a>

## AMovieSetupRegisterFilter

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/amfilter.h, строка 1572 · prototype

```
STDAPI AMovieSetupRegisterFilter(const AMOVIESETUP_FILTER * const psetupdata,IFilterMapper * pIFM,BOOL bRegister)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787157"></a>

## CCache::CCache

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/cache.h, строка 38 · prototype

```
CCache::CCache(const CCache & refCache)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787158"></a>

## CCache::operator =

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/cache.h, строка 39 · prototype

```
CCache & CCache::operator =(const CCache & refCache)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787159"></a>

## CCache::CCache

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/cache.h, строка 57 · prototype

```
CCache::CCache(__in_opt LPCTSTR pName,INT iItems)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787160"></a>

## CCache::~CCache

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/cache.h, строка 58 · prototype

```
CCache::~CCache()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787161"></a>

## CCache::AddToCache

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/cache.h, строка 61 · prototype

```
CBaseObject * CCache::AddToCache(__in CBaseObject * pObject)
```

Комментарий исходника

```
Add an item to the cache
```

<a id="sym-1787162"></a>

## CCache::RemoveFromCache

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/cache.h, строка 64 · prototype

```
CBaseObject * CCache::RemoveFromCache()
```

Комментарий исходника

```
Remove an item from the cache
```

<a id="sym-1787163"></a>

## CCache::RemoveAll

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/cache.h, строка 67 · prototype

```
void CCache::RemoveAll(void)
```

Комментарий исходника

```
Delete all the objects held in the cache
```

<a id="sym-1787164"></a>

## CCache::GetCacheSize

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/cache.h, строка 70 · function

```
INT CCache::GetCacheSize(void) const
```

AST · строки 70–70

```
70 Возвращает m_iCacheSize
```

<a id="sym-1787165"></a>

## DECLARE_INTERFACE

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/combase.h, строка 139 · function

```
DECLARE_INTERFACE(INonDelegatingUnknown)
```

AST с фрагментами · строки 139–144

```
141 Фрагмент с неоднозначным синтаксисом — STDMETHOD(NonDelegatingQueryInterface) (THIS_ REFIID, LPVOID *)
141 Операция — PURE
142 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ULONG, NonDelegatingAddRef)(THIS)
142 Операция — PURE
143 Фрагмент с неоднозначным синтаксисом — STDMETHOD_(ULONG, NonDelegatingRelease)(THIS)
143 Операция — PURE
```

<a id="sym-1787166"></a>

## CBaseObject::CBaseObject

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/combase.h, строка 166 · prototype

```
CBaseObject::CBaseObject(const CBaseObject & objectSrc)
```

Комментарий исходника

```
Disable the copy constructor and assignment by default so you will get
compiler errors instead of unexpected behaviour if you pass objects
by value or assign objects.
```

<a id="sym-1787167"></a>

## CBaseObject::operator =

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/combase.h, строка 167 · prototype

```
void CBaseObject::operator =(const CBaseObject & objectSrc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787168"></a>

## CBaseObject::CBaseObject

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/combase.h, строка 182 · prototype

```
CBaseObject::CBaseObject(__in_opt LPCTSTR pName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787169"></a>

## CBaseObject::CBaseObject

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/combase.h, строка 184 · prototype

```
CBaseObject::CBaseObject(__in_opt LPCSTR pName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787170"></a>

## CBaseObject::~CBaseObject

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/combase.h, строка 186 · prototype

```
CBaseObject::~CBaseObject()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787171"></a>

## CBaseObject::ObjectsActive

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/combase.h, строка 190 · function

```
LONG CBaseObject::ObjectsActive()
```

AST · строки 190–192

```
191 Возвращает m_cObjects
```

<a id="sym-1787172"></a>

## CUnknown::CUnknown

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/combase.h, строка 211 · prototype

```
CUnknown::CUnknown(__in_opt LPCTSTR pName,__in_opt LPUNKNOWN pUnk)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787173"></a>

## CUnknown::~CUnknown

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/combase.h, строка 212 · function

```
CUnknown::~CUnknown()
```

AST · строки 212–212

```
212 Пустое тело функции.
```

<a id="sym-1787174"></a>

## CUnknown::CUnknown

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/combase.h, строка 216 · prototype

```
CUnknown::CUnknown(__in_opt LPCTSTR Name,__in_opt LPUNKNOWN pUnk,__inout_opt HRESULT * phr)
```

Комментарий исходника

```
This is redundant, just use the other constructor
as we never touch the HRESULT in this anyway
```

<a id="sym-1787175"></a>

## CUnknown::CUnknown

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/combase.h, строка 218 · prototype

```
CUnknown::CUnknown(__in_opt LPCSTR pName,__in_opt LPUNKNOWN pUnk)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787176"></a>

## CUnknown::CUnknown

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/combase.h, строка 219 · prototype

```
CUnknown::CUnknown(__in_opt LPCSTR pName,__in_opt LPUNKNOWN pUnk,__inout_opt HRESULT * phr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787177"></a>

## CUnknown::GetOwner

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/combase.h, строка 224 · function

```
LPUNKNOWN CUnknown::GetOwner() const
```

AST · строки 224–226

```
225 Возвращает m_pUnknown
```

<a id="sym-1787178"></a>

## CUnknown::NonDelegatingQueryInterface

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/combase.h, строка 235 · prototype

```
STDMETHODIMP CUnknown::NonDelegatingQueryInterface(REFIID,__deref_out void **)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787179"></a>

## CUnknown::NonDelegatingAddRef

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/combase.h, строка 236 · prototype

```
ULONG CUnknown::NonDelegatingAddRef()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787180"></a>

## CUnknown::NonDelegatingRelease

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/combase.h, строка 237 · prototype

```
ULONG CUnknown::NonDelegatingRelease()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787181"></a>

## GetInterface

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/combase.h, строка 243 · prototype

```
STDAPI GetInterface(LPUNKNOWN pUnk,__out void ** ppv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787182"></a>

## CFactoryTemplate::IsClassID

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/combase.h, строка 270 · function

```
BOOL CFactoryTemplate::IsClassID(REFCLSID rclsid) const
```

AST · строки 270–272

```
271 Возвращает (IsEqualCLSID(*m_ClsID,rclsid))
```

<a id="sym-1787183"></a>

## CFactoryTemplate::CreateInstance

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/combase.h, строка 274 · function

```
CUnknown * CFactoryTemplate::CreateInstance(__inout_opt LPUNKNOWN pUnk,__inout_opt HRESULT * phr) const
```

AST · строки 274–277

```
275 Вызывает CheckPointer(phr,NULL)
276 Возвращает m_lpfnNew(pUnk, phr)
```

<a id="sym-1787184"></a>

## LoadOLEAut32

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/combase.h, строка 298 · prototype

```
HINSTANCE LoadOLEAut32()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787185"></a>

## CBasePropertyPage::DialogProc

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/cprop.h, строка 44 · prototype

```
INT_PTR CALLBACK CBasePropertyPage::DialogProc(HWND hwnd,UINT uMsg,WPARAM wParam,LPARAM lParam)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787186"></a>

## CBasePropertyPage::CBasePropertyPage

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/cprop.h, строка 53 · prototype

```
CBasePropertyPage::CBasePropertyPage(__in_opt LPCTSTR pName,__inout_opt LPUNKNOWN pUnk,int DialogId,int TitleId)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787187"></a>

## CBasePropertyPage::CBasePropertyPage

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/cprop.h, строка 59 · prototype

```
CBasePropertyPage::CBasePropertyPage(__in_opt LPCSTR pName,__inout_opt LPUNKNOWN pUnk,int DialogId,int TitleId)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787188"></a>

## CBasePropertyPage::~CBasePropertyPage

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/cprop.h, строка 64 · function

```
CBasePropertyPage::~CBasePropertyPage()
```

AST · строки 64–64

```
64 Пустое тело функции.
```

<a id="sym-1787189"></a>

## CBasePropertyPage::OnConnect

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/cprop.h, строка 69 · function

```
DECLARE_IUNKNOWN HRESULT CBasePropertyPage::OnConnect(IUnknown * pUnknown)
```

AST · строки 69–69

```
69 Возвращает NOERROR
```

<a id="sym-1787190"></a>

## CBasePropertyPage::OnDisconnect

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/cprop.h, строка 70 · function

```
HRESULT CBasePropertyPage::OnDisconnect()
```

AST · строки 70–70

```
70 Возвращает NOERROR
```

<a id="sym-1787191"></a>

## CBasePropertyPage::OnActivate

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/cprop.h, строка 71 · function

```
HRESULT CBasePropertyPage::OnActivate()
```

AST · строки 71–71

```
71 Возвращает NOERROR
```

<a id="sym-1787192"></a>

## CBasePropertyPage::OnDeactivate

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/cprop.h, строка 72 · function

```
HRESULT CBasePropertyPage::OnDeactivate()
```

AST · строки 72–72

```
72 Возвращает NOERROR
```

<a id="sym-1787193"></a>

## CBasePropertyPage::OnApplyChanges

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/cprop.h, строка 73 · function

```
HRESULT CBasePropertyPage::OnApplyChanges()
```

AST · строки 73–73

```
73 Возвращает NOERROR
```

<a id="sym-1787194"></a>

## CBasePropertyPage::OnReceiveMessage

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/cprop.h, строка 74 · prototype

```
INT_PTR CBasePropertyPage::OnReceiveMessage(HWND hwnd,UINT uMsg,WPARAM wParam,LPARAM lParam)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787195"></a>

## CBasePropertyPage::NonDelegatingQueryInterface

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/cprop.h, строка 78 · prototype

```
STDMETHODIMP CBasePropertyPage::NonDelegatingQueryInterface(REFIID riid,__deref_out void ** ppv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787196"></a>

## CBasePropertyPage::NonDelegatingRelease

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/cprop.h, строка 79 · prototype

```
ULONG CBasePropertyPage::NonDelegatingRelease()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787197"></a>

## CBasePropertyPage::NonDelegatingAddRef

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/cprop.h, строка 80 · prototype

```
ULONG CBasePropertyPage::NonDelegatingAddRef()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787198"></a>

## CBasePropertyPage::SetPageSite

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/cprop.h, строка 81 · prototype

```
STDMETHODIMP CBasePropertyPage::SetPageSite(__in_opt LPPROPERTYPAGESITE pPageSite)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787199"></a>

## CBasePropertyPage::Activate

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/cprop.h, строка 82 · prototype

```
STDMETHODIMP CBasePropertyPage::Activate(HWND hwndParent,LPCRECT prect,BOOL fModal)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787200"></a>

## CBasePropertyPage::Deactivate

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/cprop.h, строка 83 · prototype

```
STDMETHODIMP CBasePropertyPage::Deactivate(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787201"></a>

## CBasePropertyPage::GetPageInfo

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/cprop.h, строка 84 · prototype

```
STDMETHODIMP CBasePropertyPage::GetPageInfo(__out LPPROPPAGEINFO pPageInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787202"></a>

## CBasePropertyPage::SetObjects

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/cprop.h, строка 85 · prototype

```
STDMETHODIMP CBasePropertyPage::SetObjects(ULONG cObjects,__in_ecount_opt (cObjects)LPUNKNOWN * ppUnk)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787203"></a>

## CBasePropertyPage::Show

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/cprop.h, строка 86 · prototype

```
STDMETHODIMP CBasePropertyPage::Show(UINT nCmdShow)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787204"></a>

## CBasePropertyPage::Move

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/cprop.h, строка 87 · prototype

```
STDMETHODIMP CBasePropertyPage::Move(LPCRECT prect)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787205"></a>

## CBasePropertyPage::IsPageDirty

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/cprop.h, строка 88 · function

```
STDMETHODIMP CBasePropertyPage::IsPageDirty(void)
```

Выбирает возвращаемое выражение по условию m_bDirty. При истинном условии вычисляется S_OK, при ложном — S_FALSE.

AST · строки 88–88

```
88 Возвращает m_bDirty ? S_OK : S_FALSE
```

<a id="sym-1787206"></a>

## CBasePropertyPage::Apply

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/cprop.h, строка 89 · prototype

```
STDMETHODIMP CBasePropertyPage::Apply(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787207"></a>

## CBasePropertyPage::Help

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/cprop.h, строка 90 · function

```
STDMETHODIMP CBasePropertyPage::Help(LPCWSTR lpszHelpDir)
```

AST · строки 90–90

```
90 Возвращает E_NOTIMPL
```

<a id="sym-1787208"></a>

## CBasePropertyPage::TranslateAccelerator

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/cprop.h, строка 91 · function

```
STDMETHODIMP CBasePropertyPage::TranslateAccelerator(__inout LPMSG lpMsg)
```

AST · строки 91–91

```
91 Возвращает E_NOTIMPL
```

<a id="sym-1787209"></a>

## CBaseDispatch::CBaseDispatch

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 32 · function

```
CBaseDispatch::CBaseDispatch()
```

AST · строки 32–32

```
32 Инициализирует — : m_pti(NULL)
32 Пустое тело функции.
```

<a id="sym-1787210"></a>

## CBaseDispatch::~CBaseDispatch

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 33 · prototype

```
CBaseDispatch::~CBaseDispatch()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787211"></a>

## CBaseDispatch::GetTypeInfoCount

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 36 · prototype

```
STDMETHODIMP CBaseDispatch::GetTypeInfoCount(__out UINT * pctinfo)
```

Комментарий исходника

```
IDispatch methods
```

<a id="sym-1787212"></a>

## CBaseDispatch::GetTypeInfo

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 38 · prototype

```
STDMETHODIMP CBaseDispatch::GetTypeInfo(REFIID riid,UINT itinfo,LCID lcid,__deref_out ITypeInfo ** pptinfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787213"></a>

## CBaseDispatch::GetIDsOfNames

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 44 · prototype

```
STDMETHODIMP CBaseDispatch::GetIDsOfNames(REFIID riid,__in_ecount (cNames)LPOLESTR * rgszNames,UINT cNames,LCID lcid,__out_ecount (cNames)DISPID * rgdispid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787214"></a>

## CMediaControl::CMediaControl

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 61 · prototype

```
CMediaControl::CMediaControl(const TCHAR *,LPUNKNOWN)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787215"></a>

## CMediaControl::NonDelegatingQueryInterface

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 66 · prototype

```
DECLARE_IUNKNOWN STDMETHODIMP CMediaControl::NonDelegatingQueryInterface(REFIID riid,__deref_out void ** ppv)
```

Комментарий исходника

```
override this to publicise our interfaces
```

<a id="sym-1787216"></a>

## CMediaControl::GetTypeInfoCount

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 69 · prototype

```
STDMETHODIMP CMediaControl::GetTypeInfoCount(__out UINT * pctinfo)
```

Комментарий исходника

```
IDispatch methods
```

<a id="sym-1787217"></a>

## CMediaControl::GetTypeInfo

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 71 · prototype

```
STDMETHODIMP CMediaControl::GetTypeInfo(UINT itinfo,LCID lcid,__deref_out ITypeInfo ** pptinfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787218"></a>

## CMediaControl::GetIDsOfNames

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 76 · prototype

```
STDMETHODIMP CMediaControl::GetIDsOfNames(REFIID riid,__in_ecount (cNames)LPOLESTR * rgszNames,UINT cNames,LCID lcid,__out_ecount (cNames)DISPID * rgdispid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787219"></a>

## CMediaControl::Invoke

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 83 · prototype

```
STDMETHODIMP CMediaControl::Invoke(DISPID dispidMember,REFIID riid,LCID lcid,WORD wFlags,__in DISPPARAMS * pdispparams,__out_opt VARIANT * pvarResult,__out_opt EXCEPINFO * pexcepinfo,__out_opt UINT * puArgErr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787220"></a>

## CMediaEvent::CMediaEvent

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 103 · prototype

```
CMediaEvent::CMediaEvent(__in_opt LPCTSTR,__in_opt LPUNKNOWN)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787221"></a>

## CMediaEvent::NonDelegatingQueryInterface

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 108 · prototype

```
DECLARE_IUNKNOWN STDMETHODIMP CMediaEvent::NonDelegatingQueryInterface(REFIID riid,__deref_out void ** ppv)
```

Комментарий исходника

```
override this to publicise our interfaces
```

<a id="sym-1787222"></a>

## CMediaEvent::GetTypeInfoCount

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 111 · prototype

```
STDMETHODIMP CMediaEvent::GetTypeInfoCount(__out UINT * pctinfo)
```

Комментарий исходника

```
IDispatch methods
```

<a id="sym-1787223"></a>

## CMediaEvent::GetTypeInfo

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 113 · prototype

```
STDMETHODIMP CMediaEvent::GetTypeInfo(UINT itinfo,LCID lcid,__deref_out ITypeInfo ** pptinfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787224"></a>

## CMediaEvent::GetIDsOfNames

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 118 · prototype

```
STDMETHODIMP CMediaEvent::GetIDsOfNames(REFIID riid,__in_ecount (cNames)LPOLESTR * rgszNames,UINT cNames,LCID lcid,__out_ecount (cNames)DISPID * rgdispid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787225"></a>

## CMediaEvent::Invoke

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 125 · prototype

```
STDMETHODIMP CMediaEvent::Invoke(DISPID dispidMember,REFIID riid,LCID lcid,WORD wFlags,__in DISPPARAMS * pdispparams,__out_opt VARIANT * pvarResult,__out_opt EXCEPINFO * pexcepinfo,__out_opt UINT * puArgErr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787226"></a>

## CMediaPosition::CMediaPosition

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 146 · prototype

```
CMediaPosition::CMediaPosition(__in_opt LPCTSTR,__in_opt LPUNKNOWN)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787227"></a>

## CMediaPosition::CMediaPosition

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 147 · prototype

```
CMediaPosition::CMediaPosition(__in_opt LPCTSTR,__in_opt LPUNKNOWN,__inout HRESULT * phr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787228"></a>

## CMediaPosition::NonDelegatingQueryInterface

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 152 · prototype

```
DECLARE_IUNKNOWN STDMETHODIMP CMediaPosition::NonDelegatingQueryInterface(REFIID riid,__deref_out void ** ppv)
```

Комментарий исходника

```
override this to publicise our interfaces
```

<a id="sym-1787229"></a>

## CMediaPosition::GetTypeInfoCount

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 155 · prototype

```
STDMETHODIMP CMediaPosition::GetTypeInfoCount(__out UINT * pctinfo)
```

Комментарий исходника

```
IDispatch methods
```

<a id="sym-1787230"></a>

## CMediaPosition::GetTypeInfo

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 157 · prototype

```
STDMETHODIMP CMediaPosition::GetTypeInfo(UINT itinfo,LCID lcid,__deref_out ITypeInfo ** pptinfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787231"></a>

## CMediaPosition::GetIDsOfNames

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 162 · prototype

```
STDMETHODIMP CMediaPosition::GetIDsOfNames(REFIID riid,__in_ecount (cNames)LPOLESTR * rgszNames,UINT cNames,LCID lcid,__out_ecount (cNames)DISPID * rgdispid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787232"></a>

## CMediaPosition::Invoke

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 169 · prototype

```
STDMETHODIMP CMediaPosition::Invoke(DISPID dispidMember,REFIID riid,LCID lcid,WORD wFlags,__in DISPPARAMS * pdispparams,__out_opt VARIANT * pvarResult,__out_opt EXCEPINFO * pexcepinfo,__out_opt UINT * puArgErr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787233"></a>

## COARefTime::COARefTime

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 189 · function

```
COARefTime::COARefTime()
```

AST · строки 189–190

```
189 Пустое тело функции.
```

<a id="sym-1787234"></a>

## COARefTime::COARefTime

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 192 · function

```
COARefTime::COARefTime(CRefTime t)
```

AST · строки 192–195

```
193 Инициализирует — : CRefTime(t)
194 Пустое тело функции.
```

<a id="sym-1787235"></a>

## COARefTime::COARefTime

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 197 · function

```
COARefTime::COARefTime(REFERENCE_TIME t)
```

AST · строки 197–200

```
198 Инициализирует — : CRefTime(t)
199 Пустое тело функции.
```

<a id="sym-1787236"></a>

## COARefTime::COARefTime

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 202 · function

```
COARefTime::COARefTime(double d)
```

AST · строки 202–204

```
203 Записывает в m_time значение (LONGLONG) (d * 10000000)
```

<a id="sym-1787237"></a>

## COARefTime::operator double

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 206 · function

```
COARefTime::operator double()
```

Границы Ctags · строки 206–208

```
207 Возвращает double(m_time) / 10000000
```

<a id="sym-1787238"></a>

## COARefTime::operator REFERENCE_TIME

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 210 · function

```
COARefTime::operator REFERENCE_TIME()
```

Границы Ctags · строки 210–212

```
211 Возвращает m_time
```

<a id="sym-1787239"></a>

## COARefTime::operator =

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 214 · function

```
COARefTime & COARefTime::operator =(const double & rd)
```

Границы Ctags · строки 214–217

```
215 Записывает в m_time значение (LONGLONG) (rd * 10000000)
216 Возвращает *this
```

<a id="sym-1787240"></a>

## COARefTime::operator =

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 219 · function

```
COARefTime & COARefTime::operator =(const REFERENCE_TIME & rt)
```

Границы Ctags · строки 219–222

```
220 Записывает в m_time значение rt
221 Возвращает *this
```

<a id="sym-1787241"></a>

## COARefTime::operator ==

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 224 · function

```
BOOL COARefTime::operator ==(const COARefTime & rt)
```

Результат определяет оператор == для левого операнда m_time и правого операнда rt.m_time.

AST · строки 224–227

```
226 Возвращает m_time == rt.m_time
```

<a id="sym-1787242"></a>

## COARefTime::operator !=

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 229 · function

```
BOOL COARefTime::operator !=(const COARefTime & rt)
```

Результат определяет оператор != для левого операнда m_time и правого операнда rt.m_time.

AST · строки 229–232

```
231 Возвращает m_time != rt.m_time
```

<a id="sym-1787243"></a>

## COARefTime::operator <

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 234 · function

```
BOOL COARefTime::operator <(const COARefTime & rt)
```

Результат определяет оператор < для левого операнда m_time и правого операнда rt.m_time.

AST · строки 234–237

```
236 Возвращает m_time < rt.m_time
```

<a id="sym-1787244"></a>

## COARefTime::operator >

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 239 · function

```
BOOL COARefTime::operator >(const COARefTime & rt)
```

Результат определяет оператор > для левого операнда m_time и правого операнда rt.m_time.

AST · строки 239–242

```
241 Возвращает m_time > rt.m_time
```

<a id="sym-1787245"></a>

## COARefTime::operator >=

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 244 · function

```
BOOL COARefTime::operator >=(const COARefTime & rt)
```

Результат определяет оператор >= для левого операнда m_time и правого операнда rt.m_time.

AST · строки 244–247

```
246 Возвращает m_time >= rt.m_time
```

<a id="sym-1787246"></a>

## COARefTime::operator <=

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 249 · function

```
BOOL COARefTime::operator <=(const COARefTime & rt)
```

Результат определяет оператор <= для левого операнда m_time и правого операнда rt.m_time.

AST · строки 249–252

```
251 Возвращает m_time <= rt.m_time
```

<a id="sym-1787247"></a>

## COARefTime::operator +

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 254 · function

```
COARefTime COARefTime::operator +(const COARefTime & rt)
```

Возвращает результат COARefTime с аргументами m_time + rt.m_time. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 254–257

```
256 Возвращает COARefTime(m_time + rt.m_time)
```

<a id="sym-1787248"></a>

## COARefTime::operator -

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 259 · function

```
COARefTime COARefTime::operator -(const COARefTime & rt)
```

Возвращает результат COARefTime с аргументами m_time - rt.m_time. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 259–262

```
261 Возвращает COARefTime(m_time - rt.m_time)
```

<a id="sym-1787249"></a>

## COARefTime::operator *

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 264 · function

```
COARefTime COARefTime::operator *(LONG l)
```

Возвращает результат COARefTime с аргументами m_time * l. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 264–267

```
266 Возвращает COARefTime(m_time * l)
```

<a id="sym-1787250"></a>

## COARefTime::operator /

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 269 · function

```
COARefTime COARefTime::operator /(LONG l)
```

Возвращает результат COARefTime с аргументами m_time / l. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 269–272

```
271 Возвращает COARefTime(m_time / l)
```

<a id="sym-1787251"></a>

## COARefTime::COARefTime

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 277 · prototype

```
COARefTime::COARefTime(LONG)
```

Комментарий исходника

```
Prevent bugs from constructing from LONG (which gets
converted to double and then multiplied by 10000000
```

<a id="sym-1787252"></a>

## COARefTime::operator =

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 278 · prototype

```
LONG COARefTime::operator =(LONG)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787253"></a>

## CPosPassThru::GetPeer

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 303 · prototype

```
HRESULT CPosPassThru::GetPeer(__deref_out IMediaPosition ** ppMP)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787254"></a>

## CPosPassThru::GetPeerSeeking

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 304 · prototype

```
HRESULT CPosPassThru::GetPeerSeeking(__deref_out IMediaSeeking ** ppMS)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787255"></a>

## CPosPassThru::CPosPassThru

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 308 · prototype

```
CPosPassThru::CPosPassThru(__in_opt LPCTSTR,__in_opt LPUNKNOWN,__inout HRESULT *,IPin *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787256"></a>

## CPosPassThru::ForceRefresh

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 311 · function

```
DECLARE_IUNKNOWN HRESULT CPosPassThru::ForceRefresh()
```

AST · строки 311–313

```
312 Возвращает S_OK
```

<a id="sym-1787257"></a>

## CPosPassThru::GetMediaTime

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 316 · function

```
HRESULT CPosPassThru::GetMediaTime(__out LONGLONG * pStartTime,__out_opt LONGLONG * pEndTime)
```

AST · строки 316–318

```
317 Возвращает E_FAIL
```

<a id="sym-1787258"></a>

## CPosPassThru::NonDelegatingQueryInterface

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 320 · prototype

```
STDMETHODIMP CPosPassThru::NonDelegatingQueryInterface(REFIID riid,__deref_out void ** ppv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787259"></a>

## CPosPassThru::GetCapabilities

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 323 · prototype

```
STDMETHODIMP CPosPassThru::GetCapabilities(__out DWORD * pCapabilities)
```

Комментарий исходника

```
IMediaSeeking methods
```

<a id="sym-1787260"></a>

## CPosPassThru::CheckCapabilities

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 324 · prototype

```
STDMETHODIMP CPosPassThru::CheckCapabilities(__inout DWORD * pCapabilities)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787261"></a>

## CPosPassThru::SetTimeFormat

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 325 · prototype

```
STDMETHODIMP CPosPassThru::SetTimeFormat(const GUID * pFormat)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787262"></a>

## CPosPassThru::GetTimeFormat

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 326 · prototype

```
STDMETHODIMP CPosPassThru::GetTimeFormat(__out GUID * pFormat)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787263"></a>

## CPosPassThru::IsUsingTimeFormat

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 327 · prototype

```
STDMETHODIMP CPosPassThru::IsUsingTimeFormat(const GUID * pFormat)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787264"></a>

## CPosPassThru::IsFormatSupported

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 328 · prototype

```
STDMETHODIMP CPosPassThru::IsFormatSupported(const GUID * pFormat)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787265"></a>

## CPosPassThru::QueryPreferredFormat

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 329 · prototype

```
STDMETHODIMP CPosPassThru::QueryPreferredFormat(__out GUID * pFormat)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787266"></a>

## CPosPassThru::ConvertTimeFormat

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 330 · prototype

```
STDMETHODIMP CPosPassThru::ConvertTimeFormat(__out LONGLONG * pTarget,__in_opt const GUID * pTargetFormat,LONGLONG Source,__in_opt const GUID * pSourceFormat)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787267"></a>

## CPosPassThru::SetPositions

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 334 · prototype

```
STDMETHODIMP CPosPassThru::SetPositions(__inout_opt LONGLONG * pCurrent,DWORD CurrentFlags,__inout_opt LONGLONG * pStop,DWORD StopFlags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787268"></a>

## CPosPassThru::GetPositions

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 337 · prototype

```
STDMETHODIMP CPosPassThru::GetPositions(__out_opt LONGLONG * pCurrent,__out_opt LONGLONG * pStop)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787269"></a>

## CPosPassThru::GetCurrentPosition

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 338 · prototype

```
STDMETHODIMP CPosPassThru::GetCurrentPosition(__out LONGLONG * pCurrent)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787270"></a>

## CPosPassThru::GetStopPosition

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 339 · prototype

```
STDMETHODIMP CPosPassThru::GetStopPosition(__out LONGLONG * pStop)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787271"></a>

## CPosPassThru::SetRate

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 340 · prototype

```
STDMETHODIMP CPosPassThru::SetRate(double dRate)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787272"></a>

## CPosPassThru::GetRate

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 341 · prototype

```
STDMETHODIMP CPosPassThru::GetRate(__out double * pdRate)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787273"></a>

## CPosPassThru::GetDuration

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 342 · prototype

```
STDMETHODIMP CPosPassThru::GetDuration(__out LONGLONG * pDuration)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787274"></a>

## CPosPassThru::GetAvailable

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 343 · prototype

```
STDMETHODIMP CPosPassThru::GetAvailable(__out_opt LONGLONG * pEarliest,__out_opt LONGLONG * pLatest)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787275"></a>

## CPosPassThru::GetPreroll

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 344 · prototype

```
STDMETHODIMP CPosPassThru::GetPreroll(__out LONGLONG * pllPreroll)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787276"></a>

## CPosPassThru::get_Duration

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 347 · prototype

```
STDMETHODIMP CPosPassThru::get_Duration(__out REFTIME * plength)
```

Комментарий исходника

```
IMediaPosition properties
```

<a id="sym-1787277"></a>

## CPosPassThru::put_CurrentPosition

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 348 · prototype

```
STDMETHODIMP CPosPassThru::put_CurrentPosition(REFTIME llTime)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787278"></a>

## CPosPassThru::get_StopTime

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 349 · prototype

```
STDMETHODIMP CPosPassThru::get_StopTime(__out REFTIME * pllTime)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787279"></a>

## CPosPassThru::put_StopTime

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 350 · prototype

```
STDMETHODIMP CPosPassThru::put_StopTime(REFTIME llTime)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787280"></a>

## CPosPassThru::get_PrerollTime

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 351 · prototype

```
STDMETHODIMP CPosPassThru::get_PrerollTime(__out REFTIME * pllTime)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787281"></a>

## CPosPassThru::put_PrerollTime

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 352 · prototype

```
STDMETHODIMP CPosPassThru::put_PrerollTime(REFTIME llTime)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787282"></a>

## CPosPassThru::get_Rate

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 353 · prototype

```
STDMETHODIMP CPosPassThru::get_Rate(__out double * pdRate)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787283"></a>

## CPosPassThru::put_Rate

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 354 · prototype

```
STDMETHODIMP CPosPassThru::put_Rate(double dRate)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787284"></a>

## CPosPassThru::get_CurrentPosition

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 355 · prototype

```
STDMETHODIMP CPosPassThru::get_CurrentPosition(__out REFTIME * pllTime)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787285"></a>

## CPosPassThru::CanSeekForward

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 356 · prototype

```
STDMETHODIMP CPosPassThru::CanSeekForward(__out LONG * pCanSeekForward)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787286"></a>

## CPosPassThru::CanSeekBackward

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 357 · prototype

```
STDMETHODIMP CPosPassThru::CanSeekBackward(__out LONG * pCanSeekBackward)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787287"></a>

## CPosPassThru::GetSeekingLongLong

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 360 · prototype

```
HRESULT CPosPassThru::GetSeekingLongLong(HRESULT (__stdcall IMediaSeeking::* pMethod)(LONGLONG *),__out LONGLONG * pll)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787288"></a>

## CRendererPosPassThru::CRendererPosPassThru

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 378 · prototype

```
CRendererPosPassThru::CRendererPosPassThru(__in_opt LPCTSTR,__in_opt LPUNKNOWN,__inout HRESULT *,IPin *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787289"></a>

## CRendererPosPassThru::RegisterMediaTime

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 379 · prototype

```
HRESULT CRendererPosPassThru::RegisterMediaTime(IMediaSample * pMediaSample)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787290"></a>

## CRendererPosPassThru::RegisterMediaTime

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 380 · prototype

```
HRESULT CRendererPosPassThru::RegisterMediaTime(LONGLONG StartTime,LONGLONG EndTime)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787291"></a>

## CRendererPosPassThru::GetMediaTime

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 381 · prototype

```
HRESULT CRendererPosPassThru::GetMediaTime(__out LONGLONG * pStartTime,__out_opt LONGLONG * pEndTime)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787292"></a>

## CRendererPosPassThru::ResetMediaTime

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 382 · prototype

```
HRESULT CRendererPosPassThru::ResetMediaTime()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787293"></a>

## CRendererPosPassThru::EOS

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 383 · prototype

```
HRESULT CRendererPosPassThru::EOS()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787294"></a>

## CreatePosPassThru

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 386 · prototype

```
STDAPI CreatePosPassThru(__in_opt LPUNKNOWN pAgg,BOOL bRenderer,IPin * pPin,__deref_out IUnknown ** ppPassThru)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787295"></a>

## CBasicAudio::CBasicAudio

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 402 · prototype

```
CBasicAudio::CBasicAudio(__in_opt LPCTSTR,__in_opt LPUNKNOWN)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787296"></a>

## CBasicAudio::NonDelegatingQueryInterface

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 407 · prototype

```
DECLARE_IUNKNOWN STDMETHODIMP CBasicAudio::NonDelegatingQueryInterface(REFIID riid,__deref_out void ** ppv)
```

Комментарий исходника

```
override this to publicise our interfaces
```

<a id="sym-1787297"></a>

## CBasicAudio::GetTypeInfoCount

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 410 · prototype

```
STDMETHODIMP CBasicAudio::GetTypeInfoCount(__out UINT * pctinfo)
```

Комментарий исходника

```
IDispatch methods
```

<a id="sym-1787298"></a>

## CBasicAudio::GetTypeInfo

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 412 · prototype

```
STDMETHODIMP CBasicAudio::GetTypeInfo(UINT itinfo,LCID lcid,__deref_out ITypeInfo ** pptinfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787299"></a>

## CBasicAudio::GetIDsOfNames

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 417 · prototype

```
STDMETHODIMP CBasicAudio::GetIDsOfNames(REFIID riid,__in_ecount (cNames)LPOLESTR * rgszNames,UINT cNames,LCID lcid,__out_ecount (cNames)DISPID * rgdispid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787300"></a>

## CBasicAudio::Invoke

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 424 · prototype

```
STDMETHODIMP CBasicAudio::Invoke(DISPID dispidMember,REFIID riid,LCID lcid,WORD wFlags,__in DISPPARAMS * pdispparams,__out_opt VARIANT * pvarResult,__out_opt EXCEPINFO * pexcepinfo,__out_opt UINT * puArgErr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787301"></a>

## CBaseBasicVideo::CBaseBasicVideo

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 445 · prototype

```
CBaseBasicVideo::CBaseBasicVideo(__in_opt LPCTSTR,__in_opt LPUNKNOWN)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787302"></a>

## CBaseBasicVideo::NonDelegatingQueryInterface

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 450 · prototype

```
DECLARE_IUNKNOWN STDMETHODIMP CBaseBasicVideo::NonDelegatingQueryInterface(REFIID riid,__deref_out void ** ppv)
```

Комментарий исходника

```
override this to publicise our interfaces
```

<a id="sym-1787303"></a>

## CBaseBasicVideo::GetTypeInfoCount

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 453 · prototype

```
STDMETHODIMP CBaseBasicVideo::GetTypeInfoCount(__out UINT * pctinfo)
```

Комментарий исходника

```
IDispatch methods
```

<a id="sym-1787304"></a>

## CBaseBasicVideo::GetTypeInfo

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 455 · prototype

```
STDMETHODIMP CBaseBasicVideo::GetTypeInfo(UINT itinfo,LCID lcid,__deref_out ITypeInfo ** pptinfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787305"></a>

## CBaseBasicVideo::GetIDsOfNames

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 460 · prototype

```
STDMETHODIMP CBaseBasicVideo::GetIDsOfNames(REFIID riid,__in_ecount (cNames)LPOLESTR * rgszNames,UINT cNames,LCID lcid,__out_ecount (cNames)DISPID * rgdispid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787306"></a>

## CBaseBasicVideo::Invoke

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 467 · prototype

```
STDMETHODIMP CBaseBasicVideo::Invoke(DISPID dispidMember,REFIID riid,LCID lcid,WORD wFlags,__in DISPPARAMS * pdispparams,__out_opt VARIANT * pvarResult,__out_opt EXCEPINFO * pexcepinfo,__out_opt UINT * puArgErr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787307"></a>

## CBaseBasicVideo::GetPreferredAspectRatio

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 477 · function

```
STDMETHODIMP CBaseBasicVideo::GetPreferredAspectRatio(__out long * plAspectX,__out long * plAspectY)
```

AST · строки 477–482

```
481 Возвращает E_NOTIMPL
```

<a id="sym-1787308"></a>

## CBaseVideoWindow::CBaseVideoWindow

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 495 · prototype

```
CBaseVideoWindow::CBaseVideoWindow(__in_opt LPCTSTR,__in_opt LPUNKNOWN)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787309"></a>

## CBaseVideoWindow::NonDelegatingQueryInterface

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 500 · prototype

```
DECLARE_IUNKNOWN STDMETHODIMP CBaseVideoWindow::NonDelegatingQueryInterface(REFIID riid,__deref_out void ** ppv)
```

Комментарий исходника

```
override this to publicise our interfaces
```

<a id="sym-1787310"></a>

## CBaseVideoWindow::GetTypeInfoCount

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 503 · prototype

```
STDMETHODIMP CBaseVideoWindow::GetTypeInfoCount(__out UINT * pctinfo)
```

Комментарий исходника

```
IDispatch methods
```

<a id="sym-1787311"></a>

## CBaseVideoWindow::GetTypeInfo

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 505 · prototype

```
STDMETHODIMP CBaseVideoWindow::GetTypeInfo(UINT itinfo,LCID lcid,__deref_out ITypeInfo ** pptinfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787312"></a>

## CBaseVideoWindow::GetIDsOfNames

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 510 · prototype

```
STDMETHODIMP CBaseVideoWindow::GetIDsOfNames(REFIID riid,__in_ecount (cNames)LPOLESTR * rgszNames,UINT cNames,LCID lcid,__out_ecount (cNames)DISPID * rgdispid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787313"></a>

## CBaseVideoWindow::Invoke

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 517 · prototype

```
STDMETHODIMP CBaseVideoWindow::Invoke(DISPID dispidMember,REFIID riid,LCID lcid,WORD wFlags,__in DISPPARAMS * pdispparams,__out_opt VARIANT * pvarResult,__out_opt EXCEPINFO * pexcepinfo,__out_opt UINT * puArgErr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787314"></a>

## CSourcePosition::CSourcePosition

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 538 · prototype

```
CSourcePosition::CSourcePosition(__in_opt LPCTSTR,__in_opt LPUNKNOWN,__inout HRESULT *,__in CCritSec *)
```

Вхождение вызова · строки 538–538

```
538 В теле другой функции вызывается CSourcePosition(__in_opt LPCTSTR, __in_opt LPUNKNOWN, __inout HRESULT*, __in CCritSec *). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1787315"></a>

## CSourcePosition::get_Duration

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 541 · prototype

```
STDMETHODIMP CSourcePosition::get_Duration(__out REFTIME * plength)
```

Комментарий исходника

```
IMediaPosition methods
```

<a id="sym-1787316"></a>

## CSourcePosition::put_CurrentPosition

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 542 · prototype

```
STDMETHODIMP CSourcePosition::put_CurrentPosition(REFTIME llTime)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787317"></a>

## CSourcePosition::get_StopTime

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 543 · prototype

```
STDMETHODIMP CSourcePosition::get_StopTime(__out REFTIME * pllTime)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787318"></a>

## CSourcePosition::put_StopTime

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 544 · prototype

```
STDMETHODIMP CSourcePosition::put_StopTime(REFTIME llTime)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787319"></a>

## CSourcePosition::get_PrerollTime

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 545 · prototype

```
STDMETHODIMP CSourcePosition::get_PrerollTime(__out REFTIME * pllTime)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787320"></a>

## CSourcePosition::put_PrerollTime

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 546 · prototype

```
STDMETHODIMP CSourcePosition::put_PrerollTime(REFTIME llTime)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787321"></a>

## CSourcePosition::get_Rate

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 547 · prototype

```
STDMETHODIMP CSourcePosition::get_Rate(__out double * pdRate)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787322"></a>

## CSourcePosition::put_Rate

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 548 · prototype

```
STDMETHODIMP CSourcePosition::put_Rate(double dRate)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787323"></a>

## CSourcePosition::CanSeekForward

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 549 · prototype

```
STDMETHODIMP CSourcePosition::CanSeekForward(__out LONG * pCanSeekForward)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787324"></a>

## CSourcePosition::CanSeekBackward

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 550 · prototype

```
STDMETHODIMP CSourcePosition::CanSeekBackward(__out LONG * pCanSeekBackward)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787325"></a>

## CSourcePosition::get_CurrentPosition

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 553 · function

```
STDMETHODIMP CSourcePosition::get_CurrentPosition(__out REFTIME * pllTime)
```

AST · строки 553–555

```
554 Возвращает E_NOTIMPL
```

<a id="sym-1787326"></a>

## CSourcePosition::ChangeStart

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 560 · prototype

```
HRESULT CSourcePosition::ChangeStart()
```

Комментарий исходника

```
we call this to notify changes. Override to handle them
```

<a id="sym-1787327"></a>

## CSourcePosition::ChangeStop

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 561 · prototype

```
HRESULT CSourcePosition::ChangeStop()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787328"></a>

## CSourcePosition::ChangeRate

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 562 · prototype

```
HRESULT CSourcePosition::ChangeRate()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787329"></a>

## CSourceSeeking::NonDelegatingQueryInterface

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 580 · prototype

```
STDMETHODIMP CSourceSeeking::NonDelegatingQueryInterface(REFIID riid,__deref_out void ** ppv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787330"></a>

## CSourceSeeking::IsFormatSupported

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 584 · prototype

```
STDMETHODIMP CSourceSeeking::IsFormatSupported(const GUID * pFormat)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787331"></a>

## CSourceSeeking::QueryPreferredFormat

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 585 · prototype

```
STDMETHODIMP CSourceSeeking::QueryPreferredFormat(__out GUID * pFormat)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787332"></a>

## CSourceSeeking::SetTimeFormat

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 586 · prototype

```
STDMETHODIMP CSourceSeeking::SetTimeFormat(const GUID * pFormat)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787333"></a>

## CSourceSeeking::IsUsingTimeFormat

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 587 · prototype

```
STDMETHODIMP CSourceSeeking::IsUsingTimeFormat(const GUID * pFormat)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787334"></a>

## CSourceSeeking::GetTimeFormat

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 588 · prototype

```
STDMETHODIMP CSourceSeeking::GetTimeFormat(__out GUID * pFormat)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787335"></a>

## CSourceSeeking::GetDuration

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 589 · prototype

```
STDMETHODIMP CSourceSeeking::GetDuration(__out LONGLONG * pDuration)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787336"></a>

## CSourceSeeking::GetStopPosition

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 590 · prototype

```
STDMETHODIMP CSourceSeeking::GetStopPosition(__out LONGLONG * pStop)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787337"></a>

## CSourceSeeking::GetCurrentPosition

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 591 · prototype

```
STDMETHODIMP CSourceSeeking::GetCurrentPosition(__out LONGLONG * pCurrent)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787338"></a>

## CSourceSeeking::GetCapabilities

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 592 · prototype

```
STDMETHODIMP CSourceSeeking::GetCapabilities(__out DWORD * pCapabilities)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787339"></a>

## CSourceSeeking::CheckCapabilities

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 593 · prototype

```
STDMETHODIMP CSourceSeeking::CheckCapabilities(__inout DWORD * pCapabilities)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787340"></a>

## CSourceSeeking::ConvertTimeFormat

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 594 · prototype

```
STDMETHODIMP CSourceSeeking::ConvertTimeFormat(__out LONGLONG * pTarget,__in_opt const GUID * pTargetFormat,LONGLONG Source,__in_opt const GUID * pSourceFormat)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787341"></a>

## CSourceSeeking::SetPositions

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 599 · prototype

```
STDMETHODIMP CSourceSeeking::SetPositions(__inout_opt LONGLONG * pCurrent,DWORD CurrentFlags,__inout_opt LONGLONG * pStop,DWORD StopFlags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787342"></a>

## CSourceSeeking::GetPositions

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 602 · prototype

```
STDMETHODIMP CSourceSeeking::GetPositions(__out_opt LONGLONG * pCurrent,__out_opt LONGLONG * pStop)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787343"></a>

## CSourceSeeking::GetAvailable

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 604 · prototype

```
STDMETHODIMP CSourceSeeking::GetAvailable(__out_opt LONGLONG * pEarliest,__out_opt LONGLONG * pLatest)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787344"></a>

## CSourceSeeking::SetRate

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 605 · prototype

```
STDMETHODIMP CSourceSeeking::SetRate(double dRate)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787345"></a>

## CSourceSeeking::GetRate

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 606 · prototype

```
STDMETHODIMP CSourceSeeking::GetRate(__out double * pdRate)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787346"></a>

## CSourceSeeking::GetPreroll

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 607 · prototype

```
STDMETHODIMP CSourceSeeking::GetPreroll(__out LONGLONG * pPreroll)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787347"></a>

## CSourceSeeking::CSourceSeeking

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 613 · prototype

```
CSourceSeeking::CSourceSeeking(__in_opt LPCTSTR,__in_opt LPUNKNOWN,__inout HRESULT *,__in CCritSec *)
```

Комментарий исходника

```
ctor
```

<a id="sym-1787348"></a>

## CSourceSeeking::ChangeStart

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 616 · prototype

```
HRESULT CSourceSeeking::ChangeStart()
```

Комментарий исходника

```
we call this to notify changes. Override to handle them
```

<a id="sym-1787349"></a>

## CSourceSeeking::ChangeStop

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 617 · prototype

```
HRESULT CSourceSeeking::ChangeStop()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787350"></a>

## CSourceSeeking::ChangeRate

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 618 · prototype

```
HRESULT CSourceSeeking::ChangeRate()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787351"></a>

## CDispParams::CDispParams

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 657 · prototype

```
CDispParams::CDispParams(UINT nArgs,__in_ecount (nArgs)VARIANT * pArgs,__inout_opt HRESULT * phr=NULL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787352"></a>

## CDispParams::~CDispParams

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 658 · prototype

```
CDispParams::~CDispParams()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787353"></a>

## CDeferredCommand::CDeferredCommand

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 674 · prototype

```
CDeferredCommand::CDeferredCommand(__inout CCmdQueue * pQ,__in_opt LPUNKNOWN pUnk,__inout HRESULT * phr,__in LPUNKNOWN pUnkExecutor,REFTIME time,__in GUID * iid,long dispidMethod,short wFlags,long cArgs,__in_ecount (cArgs)VARIANT * pDispParams,__out VARIANT * pvarResult,__out short * puArgErr,BOOL bStream)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787354"></a>

## CDeferredCommand::NonDelegatingQueryInterface

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 693 · prototype

```
DECLARE_IUNKNOWN STDMETHODIMP CDeferredCommand::NonDelegatingQueryInterface(REFIID riid,__out void ** ppv)
```

Комментарий исходника

```
override this to publicise our interfaces
```

<a id="sym-1787355"></a>

## CDeferredCommand::Cancel

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 696 · prototype

```
STDMETHODIMP CDeferredCommand::Cancel()
```

Комментарий исходника

```
IDeferredCommand methods
```

<a id="sym-1787356"></a>

## CDeferredCommand::Confidence

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 697 · prototype

```
STDMETHODIMP CDeferredCommand::Confidence(__out LONG * pConfidence)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787357"></a>

## CDeferredCommand::Postpone

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 699 · prototype

```
STDMETHODIMP CDeferredCommand::Postpone(REFTIME newtime)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787358"></a>

## CDeferredCommand::GetHResult

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 701 · prototype

```
STDMETHODIMP CDeferredCommand::GetHResult(__out HRESULT * phrResult)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787359"></a>

## CDeferredCommand::Invoke

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 706 · prototype

```
HRESULT CDeferredCommand::Invoke()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787360"></a>

## CDeferredCommand::IsStreamTime

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 711 · function

```
BOOL CDeferredCommand::IsStreamTime()
```

AST · строки 711–713

```
712 Возвращает m_bStream
```

<a id="sym-1787361"></a>

## CDeferredCommand::GetTime

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 715 · function

```
CRefTime CDeferredCommand::GetTime()
```

AST · строки 715–717

```
716 Возвращает m_time
```

<a id="sym-1787362"></a>

## CDeferredCommand::GetIID

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 719 · function

```
REFIID CDeferredCommand::GetIID()
```

AST · строки 719–721

```
720 Возвращает *m_iid
```

<a id="sym-1787363"></a>

## CDeferredCommand::GetMethod

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 723 · function

```
long CDeferredCommand::GetMethod()
```

AST · строки 723–725

```
724 Возвращает m_dispidMethod
```

<a id="sym-1787364"></a>

## CDeferredCommand::GetFlags

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 727 · function

```
short CDeferredCommand::GetFlags()
```

AST · строки 727–729

```
728 Возвращает m_wFlags
```

<a id="sym-1787365"></a>

## CDeferredCommand::GetParams

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 731 · function

```
DISPPARAMS * CDeferredCommand::GetParams()
```

Применяет унарный оператор & к m_DispParams и возвращает результат.

AST · строки 731–733

```
732 Возвращает &m_DispParams
```

<a id="sym-1787366"></a>

## CDeferredCommand::GetResult

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 735 · function

```
VARIANT * CDeferredCommand::GetResult()
```

AST · строки 735–737

```
736 Возвращает m_pvarResult
```

<a id="sym-1787367"></a>

## CCmdQueue::CCmdQueue

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 771 · prototype

```
CCmdQueue::CCmdQueue(__inout_opt HRESULT * phr=NULL)
```

Вхождение вызова · строки 771–771

```
771 В теле другой функции вызывается CCmdQueue(__inout_opt HRESULT *phr = NULL). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1787368"></a>

## CCmdQueue::~CCmdQueue

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 772 · prototype

```
CCmdQueue::~CCmdQueue()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787369"></a>

## CCmdQueue::New

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 778 · prototype

```
HRESULT CCmdQueue::New(__out CDeferredCommand ** ppCmd,__in LPUNKNOWN pUnk,REFTIME time,__in GUID * iid,long dispidMethod,short wFlags,long cArgs,__in_ecount (cArgs)VARIANT * pDispParams,__out VARIANT * pvarResult,__out short * puArgErr,BOOL bStream)
```

Комментарий исходника

```
returns a new CDeferredCommand object that will be initialised with
the parameters and will be added to the queue during construction.
returns S_OK if successfully created otherwise an error and
no object has been queued.
```

<a id="sym-1787370"></a>

## CCmdQueue::Insert

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 794 · prototype

```
HRESULT CCmdQueue::Insert(__in CDeferredCommand * pCmd)
```

Комментарий исходника

```
called by the CDeferredCommand object to add and remove itself
from the queue
```

<a id="sym-1787371"></a>

## CCmdQueue::Remove

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 795 · prototype

```
HRESULT CCmdQueue::Remove(__in CDeferredCommand * pCmd)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787372"></a>

## CCmdQueue::SetSyncSource

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 834 · prototype

```
HRESULT CCmdQueue::SetSyncSource(__in_opt IReferenceClock *)
```

Комментарий исходника

```
set the clock used for timing
```

<a id="sym-1787373"></a>

## CCmdQueue::Run

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 837 · prototype

```
HRESULT CCmdQueue::Run(REFERENCE_TIME tStreamTimeOffset)
```

Комментарий исходника

```
switch to run mode. Streamtime to Presentation time mapping known.
```

<a id="sym-1787374"></a>

## CCmdQueue::EndRun

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 840 · prototype

```
HRESULT CCmdQueue::EndRun()
```

Комментарий исходника

```
switch to Stopped or Paused mode. Time mapping not known.
```

<a id="sym-1787375"></a>

## CCmdQueue::GetDueCommand

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 848 · prototype

```
HRESULT CCmdQueue::GetDueCommand(__out CDeferredCommand ** ppCmd,long msTimeout)
```

Комментарий исходника

```
return a pointer to the next due command. Blocks for msTimeout
milliseconds until there is a due command.
Stream-time commands will only become due between Run and Endrun calls.
The command remains queued until invoked or cancelled.
Returns E_ABORT if timeout occurs, otherwise S_OK (or other error).
Returns an AddRef-ed object
```

<a id="sym-1787376"></a>

## CCmdQueue::GetDueHandle

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 853 · function

```
HANDLE CCmdQueue::GetDueHandle()
```

Возвращает результат HANDLE с аргументами m_evDue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 853–855

```
854 Возвращает HANDLE(m_evDue)
```

<a id="sym-1787377"></a>

## CCmdQueue::GetCommandDueFor

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 864 · prototype

```
HRESULT CCmdQueue::GetCommandDueFor(REFERENCE_TIME tStream,__out CDeferredCommand ** ppCmd)
```

Комментарий исходника

```
return a pointer to a command that will be due for a given time.
Pass in a stream time here. The stream time offset will be passed
in via the Run method.
Commands remain queued until invoked or cancelled.
This method will not block. It will report VFW_E_NOT_FOUND if there
are no commands due yet.
Returns an AddRef-ed object
```

<a id="sym-1787378"></a>

## CCmdQueue::CheckTime

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 867 · function

```
BOOL CCmdQueue::CheckTime(CRefTime time,BOOL bStream)
```

AST · строки 867–888

```
870 Если (!m_pClock)
871   Возвращает FALSE
875 Если (bStream)
878   Если (!m_bRunning)
879     Возвращает FALSE
882   Обновляет time операцией += с m_StreamTimeOffset
885 Объявляет — CRefTime Now;
886 Вызывает m_pClock->GetTime((REFERENCE_TIME*)&Now)
887 Возвращает (time <= Now)
```

<a id="sym-1787379"></a>

## CCmdQueue::SetTimeAdvise

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ctlutil.h, строка 905 · prototype

```
void CCmdQueue::SetTimeAdvise(void)
```

Комментарий исходника

```
creates an advise for the earliest time required, if any
```

<a id="sym-1787380"></a>

## DirectDrawCreateFromDevice

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ddmm.h, строка 23 · prototype

```
IDirectDraw * DirectDrawCreateFromDevice(__in_opt LPSTR,PDRAWCREATE,PDRAWENUM)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787381"></a>

## DirectDrawCreateFromDeviceEx

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/ddmm.h, строка 24 · prototype

```
IDirectDraw * DirectDrawCreateFromDeviceEx(__in_opt LPSTR,PDRAWCREATE,LPDIRECTDRAWENUMERATEEXA)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787382"></a>

## AMovieDllRegisterServer2

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/dllsetup.h, строка 34 · prototype

```
STDAPI AMovieDllRegisterServer2(BOOL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787383"></a>

## AMovieDllRegisterServer

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/dllsetup.h, строка 35 · prototype

```
STDAPI AMovieDllRegisterServer()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787384"></a>

## AMovieDllUnregisterServer

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/dllsetup.h, строка 36 · prototype

```
STDAPI AMovieDllUnregisterServer()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787385"></a>

## EliminateSubKey

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/dllsetup.h, строка 39 · prototype

```
STDAPI EliminateSubKey(HKEY,LPCTSTR)
```

Комментарий исходника

```
helper functions
```

<a id="sym-1787386"></a>

## AMovieSetupRegisterFilter2

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/dllsetup.h, строка 43 · prototype

```
STDAPI AMovieSetupRegisterFilter2(const AMOVIESETUP_FILTER * const psetupdata,IFilterMapper2 * pIFM2,BOOL bRegister)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787387"></a>

## __getReg

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/dxmperf.h, строка 17 · prototype

```
unsigned __int64 __getReg(int whichReg)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 38](symbols-1788.md#sym-1787388)

<a id="sym-1787388"></a>

## _RDTSC

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/dxmperf.h, строка 22 · function

```
ULONGLONG _RDTSC(void)
```

AST с фрагментами · строки 22–46

```
23 Ветка препроцессора — #ifdef _X86_
24   Объявляет — LARGE_INTEGER li;
25   Фрагмент с неоднозначным синтаксисом — __asm
26   Объявляет — _emit 0x0F _emit 0x31 mov li.LowPart,eax mov li.HighPart,edx
31   Возвращает li.QuadPart
33   Ветка препроцессора — #if 0 // This isn't tested yet
35     Ветка препроцессора — #elif defined (_IA64_)
37       Операция — #define INL_REGID_APITC 3116
38       Возвращает __getReg( INL_REGID_APITC )
42   Ветка препроцессора — #else // unsupported platform
44     Возвращает 0
```

<a id="sym-1787389"></a>

## PERFLOG_STREAMTRACE

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/dxmperf.h, строка 222 · function

```
VOID PERFLOG_STREAMTRACE(ULONG Level,ULONG Id,ULONGLONG DShowClock,ULONGLONG Data1,ULONGLONG Data2,ULONGLONG Data3,ULONGLONG Data4)
```

AST · строки 222–247

```
232 Если (Level <= PerflogModuleLevel)
234   Объявляет — PERFINFO_WMI_STREAMTRACE perfData;
235   Вызывает memset( &perfData, 0, sizeof( perfData ) )
236   Записывает в perfData.header.Size значение sizeof( perfData )
237   Записывает в perfData.header.Flags значение WNODE_FLAG_TRACED_GUID
238   Записывает в perfData.header.Guid значение GUID_STREAMTRACE
239   Записывает в perfData.data.dshowClock значение DShowClock
240   Записывает в perfData.data.id значение Id
241   Записывает в perfData.data.data[0] значение Data1
242   Записывает в perfData.data.data[1] значение Data2
243   Записывает в perfData.data.data[2] значение Data3
244   Записывает в perfData.data.data[3] значение Data4
245   Вызывает PerflogTraceEvent((PEVENT_TRACE_HEADER) &perfData)
```

<a id="sym-1787390"></a>

## FOURCCMap::FOURCCMap

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/fourcc.h, строка 35 · prototype

```
FOURCCMap::FOURCCMap()
```

[Разбор связанной реализации](symbols-1788.md#sym-1787398)

<a id="sym-1787391"></a>

## FOURCCMap::FOURCCMap

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/fourcc.h, строка 36 · prototype

```
FOURCCMap::FOURCCMap(DWORD Fourcc)
```

[Разбор связанной реализации](symbols-1788.md#sym-1787399)

<a id="sym-1787392"></a>

## FOURCCMap::FOURCCMap

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/fourcc.h, строка 37 · prototype

```
FOURCCMap::FOURCCMap(const GUID *)
```

[Разбор связанной реализации](symbols-1788.md#sym-1787400)

<a id="sym-1787393"></a>

## FOURCCMap::GetFOURCC

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/fourcc.h, строка 40 · prototype

```
DWORD FOURCCMap::GetFOURCC(void)
```

[Разбор связанной реализации](symbols-1788.md#sym-1787403)

<a id="sym-1787394"></a>

## FOURCCMap::SetFOURCC

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/fourcc.h, строка 41 · prototype

```
void FOURCCMap::SetFOURCC(DWORD fourcc)
```

[Разбор связанной реализации](symbols-1788.md#sym-1787402)

<a id="sym-1787395"></a>

## FOURCCMap::SetFOURCC

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/fourcc.h, строка 42 · prototype

```
void FOURCCMap::SetFOURCC(const GUID *)
```

[Разбор связанной реализации](symbols-1788.md#sym-1787401)

<a id="sym-1787396"></a>

## FOURCCMap::InitGUID

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/fourcc.h, строка 45 · prototype

```
void FOURCCMap::InitGUID()
```

[Разбор связанной реализации](symbols-1788.md#sym-1787397)

<a id="sym-1787397"></a>

## FOURCCMap::InitGUID

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/fourcc.h, строка 54 · function

```
void FOURCCMap::InitGUID()
```

AST · строки 54–59

```
55 Записывает в Data2 значение GUID_Data2
56 Записывает в Data3 значение GUID_Data3
57 Записывает в ((DWORD *)Data4)[0] значение GUID_Data4_1
58 Записывает в ((DWORD *)Data4)[1] значение GUID_Data4_2
```

<a id="sym-1787398"></a>

## FOURCCMap::FOURCCMap

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/fourcc.h, строка 62 · function

```
FOURCCMap::FOURCCMap()
```

AST · строки 62–65

```
63 Вызывает InitGUID()
64 Вызывает SetFOURCC( DWORD(0))
```

<a id="sym-1787399"></a>

## FOURCCMap::FOURCCMap

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/fourcc.h, строка 68 · function

```
FOURCCMap::FOURCCMap(DWORD fourcc)
```

AST · строки 68–72

```
70 Вызывает InitGUID()
71 Вызывает SetFOURCC(fourcc)
```

<a id="sym-1787400"></a>

## FOURCCMap::FOURCCMap

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/fourcc.h, строка 75 · function

```
FOURCCMap::FOURCCMap(const GUID * pGuid)
```

AST · строки 75–79

```
77 Вызывает InitGUID()
78 Вызывает SetFOURCC(pGuid)
```

<a id="sym-1787401"></a>

## FOURCCMap::SetFOURCC

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/fourcc.h, строка 82 · function

```
void FOURCCMap::SetFOURCC(const GUID * pGuid)
```

AST · строки 82–86

```
84 Объявляет — FOURCCMap * p = (FOURCCMap*) pGuid;
85 Вызывает SetFOURCC(p->GetFOURCC())
```

<a id="sym-1787402"></a>

## FOURCCMap::SetFOURCC

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/fourcc.h, строка 89 · function

```
void FOURCCMap::SetFOURCC(DWORD fourcc)
```

Выполняет присваивание Data1 из fourcc. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 89–92

```
91 Записывает в Data1 значение fourcc
```

<a id="sym-1787403"></a>

## FOURCCMap::GetFOURCC

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/fourcc.h, строка 95 · function

```
DWORD FOURCCMap::GetFOURCC(void)
```

AST · строки 95–98

```
97 Возвращает Data1
```

<a id="sym-1787404"></a>

## Msr_Init

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/measure.h, строка 151 · prototype

```
void WINAPI Msr_Init(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787405"></a>

## Msr_Terminate

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/measure.h, строка 156 · prototype

```
void WINAPI Msr_Terminate(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787406"></a>

## Msr_Register

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/measure.h, строка 162 · prototype

```
int WINAPI Msr_Register(__in LPTSTR Incident)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787407"></a>

## Msr_Reset

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/measure.h, строка 167 · prototype

```
void WINAPI Msr_Reset(int Id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787408"></a>

## Msr_Control

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/measure.h, строка 175 · prototype

```
void WINAPI Msr_Control(int iAction)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787409"></a>

## Msr_Start

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/measure.h, строка 180 · prototype

```
void WINAPI Msr_Start(int Id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787410"></a>

## Msr_Stop

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/measure.h, строка 185 · prototype

```
void WINAPI Msr_Stop(int Id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787411"></a>

## Msr_Note

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/measure.h, строка 190 · prototype

```
void WINAPI Msr_Note(int Id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787412"></a>

## Msr_Integer

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/measure.h, строка 194 · prototype

```
void WINAPI Msr_Integer(int Id,int n)
```

Комментарий исходника

```
log an integer (on which we can see statistics later)
```

<a id="sym-1787413"></a>

## Msr_Dump

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/measure.h, строка 202 · prototype

```
void WINAPI Msr_Dump(HANDLE hFile)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787414"></a>

## Msr_DumpStats

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/measure.h, строка 207 · prototype

```
void WINAPI Msr_DumpStats(HANDLE hFile)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787415"></a>

## CMsg::CMsg

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/msgthrd.h, строка 20 · function

```
CMsg::CMsg(UINT u,DWORD dw,__inout_opt LPVOID lp,__in_opt CAMEvent * pEvnt)
```

AST · строки 20–21

```
21 Инициализирует — : uMsg(u), dwFlags(dw), lpParam(lp), pEvent(pEvnt)
21 Пустое тело функции.
```

<a id="sym-1787416"></a>

## CMsg::CMsg

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/msgthrd.h, строка 23 · function

```
CMsg::CMsg()
```

AST · строки 23–24

```
24 Инициализирует — : uMsg(0), dwFlags(0L), lpParam(NULL), pEvent(NULL)
24 Пустое тело функции.
```

<a id="sym-1787417"></a>

## CMsgThread::DefaultThreadProc

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/msgthrd.h, строка 34 · prototype

```
DWORD WINAPI CMsgThread::DefaultThreadProc(__inout LPVOID lpParam)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787418"></a>

## CMsgThread::CMsgThread

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/msgthrd.h, строка 48 · function

```
CMsgThread::CMsgThread()
```

AST · строки 48–56

```
49 Инициализирует — : m_ThreadId(0), m_hThread(NULL), m_lWaiting(0), m_hSem(NULL), // make a list with a cache of 5 items m_ThreadQueue(NAME("MsgThread list"), 5)
55 Пустое тело функции.
```

<a id="sym-1787419"></a>

## CMsgThread::~CMsgThread

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/msgthrd.h, строка 58 · prototype

```
CMsgThread::~CMsgThread()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787420"></a>

## CMsgThread::GetThreadMsg

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/msgthrd.h, строка 61 · prototype

```
void CMsgThread::GetThreadMsg(__out CMsg * msg)
```

Комментарий исходника

```
override this if you want to block on other things as well
as the message loop
```

<a id="sym-1787421"></a>

## CMsgThread::OnThreadInit

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/msgthrd.h, строка 64 · function

```
void CMsgThread::OnThreadInit()
```

Границы Ctags · строки 64–65

```
64 Пустое тело функции.
```

<a id="sym-1787422"></a>

## CMsgThread::CreateThread

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/msgthrd.h, строка 67 · prototype

```
BOOL CMsgThread::CreateThread()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787423"></a>

## CMsgThread::WaitForThreadExit

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/msgthrd.h, строка 69 · function

```
BOOL CMsgThread::WaitForThreadExit(__out LPDWORD lpdwExitCode)
```

AST · строки 69–75

```
70 Если (m_hThread != NULL)
71   Вызывает WaitForSingleObject(m_hThread, INFINITE)
72   Возвращает GetExitCodeThread(m_hThread, lpdwExitCode)
74 Возвращает FALSE
```

<a id="sym-1787424"></a>

## CMsgThread::ResumeThread

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/msgthrd.h, строка 77 · function

```
DWORD CMsgThread::ResumeThread()
```

AST · строки 77–79

```
78 Возвращает ::ResumeThread(m_hThread)
```

<a id="sym-1787425"></a>

## CMsgThread::SuspendThread

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/msgthrd.h, строка 81 · function

```
DWORD CMsgThread::SuspendThread()
```

AST · строки 81–83

```
82 Возвращает ::SuspendThread(m_hThread)
```

<a id="sym-1787426"></a>

## CMsgThread::GetThreadPriority

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/msgthrd.h, строка 85 · function

```
int CMsgThread::GetThreadPriority()
```

AST · строки 85–87

```
86 Возвращает ::GetThreadPriority(m_hThread)
```

<a id="sym-1787427"></a>

## CMsgThread::SetThreadPriority

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/msgthrd.h, строка 89 · function

```
BOOL CMsgThread::SetThreadPriority(int nPriority)
```

AST · строки 89–91

```
90 Возвращает ::SetThreadPriority(m_hThread, nPriority)
```

<a id="sym-1787428"></a>

## CMsgThread::GetThreadHandle

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/msgthrd.h, строка 93 · function

```
HANDLE CMsgThread::GetThreadHandle()
```

AST · строки 93–95

```
94 Возвращает m_hThread
```

<a id="sym-1787429"></a>

## CMsgThread::GetThreadId

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/msgthrd.h, строка 97 · function

```
DWORD CMsgThread::GetThreadId()
```

AST · строки 97–99

```
98 Возвращает m_ThreadId
```

<a id="sym-1787430"></a>

## CMsgThread::PutThreadMsg

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/msgthrd.h, строка 102 · function

```
void CMsgThread::PutThreadMsg(UINT uMsg,DWORD dwMsgFlags,__in_opt LPVOID lpMsgParam,__in_opt CAMEvent * pEvent=NULL)
```

AST · строки 102–111

```
104 Объявляет — CAutoLock lck(&m_Lock);
105 Объявляет — CMsg* pMsg = new CMsg(uMsg, dwMsgFlags, lpMsgParam, pEvent);
106 Вызывает m_ThreadQueue.AddTail(pMsg)
107 Если (m_lWaiting != 0)
108   Вызывает ReleaseSemaphore(m_hSem, m_lWaiting, 0)
109   Записывает в m_lWaiting значение 0
```

<a id="sym-1787431"></a>

## CMsgThread::ThreadMessageProc

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/msgthrd.h, строка 117 · prototype

```
LRESULT CMsgThread::ThreadMessageProc(UINT uMsg,DWORD dwFlags,__inout_opt LPVOID lpParam,__in_opt CAMEvent * pEvent)
```

Явное объявление · строки 117–117

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1787432"></a>

## CMediaType::~CMediaType

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/mtype.h, строка 22 · prototype

```
CMediaType::~CMediaType()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787433"></a>

## CMediaType::CMediaType

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/mtype.h, строка 23 · prototype

```
CMediaType::CMediaType()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787434"></a>

## CMediaType::CMediaType

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/mtype.h, строка 24 · prototype

```
CMediaType::CMediaType(const GUID * majortype)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787435"></a>

## CMediaType::CMediaType

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/mtype.h, строка 25 · prototype

```
CMediaType::CMediaType(const AM_MEDIA_TYPE &,__out_opt HRESULT * phr=NULL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787436"></a>

## CMediaType::CMediaType

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/mtype.h, строка 26 · prototype

```
CMediaType::CMediaType(const CMediaType &,__out_opt HRESULT * phr=NULL)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787437"></a>

## CMediaType::operator =

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/mtype.h, строка 28 · prototype

```
CMediaType & CMediaType::operator =(const CMediaType &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787438"></a>

## CMediaType::operator =

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/mtype.h, строка 29 · prototype

```
CMediaType & CMediaType::operator =(const AM_MEDIA_TYPE &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787439"></a>

## CMediaType::operator ==

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/mtype.h, строка 31 · prototype

```
BOOL CMediaType::operator ==(const CMediaType &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1787440"></a>

## CMediaType::operator !=

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/mtype.h, строка 32 · prototype

```
BOOL CMediaType::operator !=(const CMediaType &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1787441"></a>

## CMediaType::Set

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/mtype.h, строка 34 · prototype

```
HRESULT CMediaType::Set(const CMediaType & rt)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787442"></a>

## CMediaType::Set

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/mtype.h, строка 35 · prototype

```
HRESULT CMediaType::Set(const AM_MEDIA_TYPE & rt)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787443"></a>

## CMediaType::IsValid

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/mtype.h, строка 37 · prototype

```
BOOL CMediaType::IsValid() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1787444"></a>

## CMediaType::Type

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/mtype.h, строка 39 · function

```
const GUID * CMediaType::Type() const
```

Применяет унарный оператор & к majortype и возвращает результат.

AST · строки 39–39

```
39 Возвращает &majortype
```

<a id="sym-1787445"></a>

## CMediaType::SetType

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/mtype.h, строка 40 · prototype

```
void CMediaType::SetType(const GUID *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787446"></a>

## CMediaType::Subtype

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/mtype.h, строка 41 · function

```
const GUID * CMediaType::Subtype() const
```

Применяет унарный оператор & к subtype и возвращает результат.

AST · строки 41–41

```
41 Возвращает &subtype
```

<a id="sym-1787447"></a>

## CMediaType::SetSubtype

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/mtype.h, строка 42 · prototype

```
void CMediaType::SetSubtype(const GUID *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787448"></a>

## CMediaType::IsFixedSize

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/mtype.h, строка 44 · function

```
BOOL CMediaType::IsFixedSize() const
```

AST · строки 44–44

```
44 Возвращает bFixedSizeSamples
```

<a id="sym-1787449"></a>

## CMediaType::IsTemporalCompressed

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/mtype.h, строка 45 · function

```
BOOL CMediaType::IsTemporalCompressed() const
```

AST · строки 45–45

```
45 Возвращает bTemporalCompression
```

<a id="sym-1787450"></a>

## CMediaType::GetSampleSize

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/mtype.h, строка 46 · prototype

```
ULONG CMediaType::GetSampleSize() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1787451"></a>

## CMediaType::SetSampleSize

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/mtype.h, строка 48 · prototype

```
void CMediaType::SetSampleSize(ULONG sz)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787452"></a>

## CMediaType::SetVariableSize

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/mtype.h, строка 49 · prototype

```
void CMediaType::SetVariableSize()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787453"></a>

## CMediaType::SetTemporalCompression

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/mtype.h, строка 50 · prototype

```
void CMediaType::SetTemporalCompression(BOOL bCompressed)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787454"></a>

## CMediaType::Format

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/mtype.h, строка 55 · function

```
BYTE * CMediaType::Format() const
```

AST · строки 55–55

```
55 Возвращает pbFormat
```

<a id="sym-1787455"></a>

## CMediaType::FormatLength

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/mtype.h, строка 56 · function

```
ULONG CMediaType::FormatLength() const
```

AST · строки 56–56

```
56 Возвращает cbFormat
```

<a id="sym-1787456"></a>

## CMediaType::SetFormatType

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/mtype.h, строка 58 · prototype

```
void CMediaType::SetFormatType(const GUID *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787457"></a>

## CMediaType::FormatType

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/mtype.h, строка 59 · function

```
const GUID * CMediaType::FormatType() const
```

Применяет унарный оператор & к formattype и возвращает результат.

AST · строки 59–59

```
59 Возвращает &formattype
```

<a id="sym-1787458"></a>

## CMediaType::SetFormat

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/mtype.h, строка 60 · prototype

```
BOOL CMediaType::SetFormat(__in_bcount (length)BYTE * pFormat,ULONG length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787459"></a>

## CMediaType::ResetFormatBuffer

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/mtype.h, строка 61 · prototype

```
void CMediaType::ResetFormatBuffer()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787460"></a>

## CMediaType::AllocFormatBuffer

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/mtype.h, строка 62 · prototype

```
BYTE * CMediaType::AllocFormatBuffer(ULONG length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787461"></a>

## CMediaType::ReallocFormatBuffer

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/mtype.h, строка 63 · prototype

```
BYTE * CMediaType::ReallocFormatBuffer(ULONG length)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787462"></a>

## CMediaType::InitMediaType

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/mtype.h, строка 65 · prototype

```
void CMediaType::InitMediaType()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787463"></a>

## CMediaType::MatchesPartial

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/mtype.h, строка 67 · prototype

```
BOOL CMediaType::MatchesPartial(const CMediaType * ppartial) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1787464"></a>

## CMediaType::IsPartiallySpecified

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/mtype.h, строка 68 · prototype

```
BOOL CMediaType::IsPartiallySpecified(void) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1787465"></a>

## DeleteMediaType

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/mtype.h, строка 76 · prototype

```
void WINAPI DeleteMediaType(__inout_opt AM_MEDIA_TYPE * pmt)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787466"></a>

## CreateMediaType

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/mtype.h, строка 77 · prototype

```
AM_MEDIA_TYPE * WINAPI CreateMediaType(AM_MEDIA_TYPE const * pSrc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787467"></a>

## CopyMediaType

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/mtype.h, строка 78 · prototype

```
HRESULT WINAPI CopyMediaType(__out AM_MEDIA_TYPE * pmtTarget,const AM_MEDIA_TYPE * pmtSource)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787468"></a>

## FreeMediaType

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/mtype.h, строка 79 · prototype

```
void WINAPI FreeMediaType(__inout AM_MEDIA_TYPE & mt)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787469"></a>

## CreateAudioMediaType

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/mtype.h, строка 83 · prototype

```
STDAPI CreateAudioMediaType(const WAVEFORMATEX * pwfx,__out AM_MEDIA_TYPE * pmt,BOOL bSetFormat)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787470"></a>

## COutputQueue::COutputQueue

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/outputq.h, строка 18 · prototype

```
COutputQueue::COutputQueue(IPin * pInputPin,__inout HRESULT * phr,BOOL bAuto=TRUE,BOOL bQueue=TRUE,LONG lBatchSize=1,BOOL bBatchExact=FALSE,LONG lListSize=DEFAULTCACHE,DWORD dwPriority=THREAD_PRIORITY_NORMAL,bool bFlushingOpt=false)
```

Комментарий исходника

```
Constructor
```

<a id="sym-1787471"></a>

## COutputQueue::~COutputQueue

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/outputq.h, строка 31 · prototype

```
COutputQueue::~COutputQueue()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787472"></a>

## COutputQueue::BeginFlush

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/outputq.h, строка 34 · prototype

```
void COutputQueue::BeginFlush()
```

Комментарий исходника

```
enter flush state - discard all data
```

<a id="sym-1787473"></a>

## COutputQueue::EndFlush

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/outputq.h, строка 37 · prototype

```
void COutputQueue::EndFlush()
```

Комментарий исходника

```
re-enable receives (pass this downstream)
```

<a id="sym-1787474"></a>

## COutputQueue::EOS

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/outputq.h, строка 40 · prototype

```
void COutputQueue::EOS()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787475"></a>

## COutputQueue::SendAnyway

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/outputq.h, строка 42 · prototype

```
void COutputQueue::SendAnyway()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787476"></a>

## COutputQueue::NewSegment

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/outputq.h, строка 44 · prototype

```
void COutputQueue::NewSegment(REFERENCE_TIME tStart,REFERENCE_TIME tStop,double dRate)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787477"></a>

## COutputQueue::Receive

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/outputq.h, строка 49 · prototype

```
HRESULT COutputQueue::Receive(IMediaSample * pSample)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787478"></a>

## COutputQueue::ReceiveMultiple

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/outputq.h, строка 52 · prototype

```
HRESULT COutputQueue::ReceiveMultiple(__in_ecount (nSamples)IMediaSample ** pSamples,long nSamples,__out long * nSamplesProcessed)
```

Комментарий исходника

```
do something with these media samples
```

<a id="sym-1787479"></a>

## COutputQueue::Reset

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/outputq.h, строка 57 · prototype

```
void COutputQueue::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787480"></a>

## COutputQueue::IsIdle

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/outputq.h, строка 60 · prototype

```
BOOL COutputQueue::IsIdle()
```

Комментарий исходника

```
See if its idle or not
```

<a id="sym-1787481"></a>

## COutputQueue::SetPopEvent

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/outputq.h, строка 63 · prototype

```
void COutputQueue::SetPopEvent(HANDLE hEvent)
```

Комментарий исходника

```
give the class an event to fire after everything removed from the queue
```

<a id="sym-1787482"></a>

## COutputQueue::InitialThreadProc

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/outputq.h, строка 66 · prototype

```
DWORD WINAPI COutputQueue::InitialThreadProc(__in LPVOID pv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787483"></a>

## COutputQueue::ThreadProc

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/outputq.h, строка 67 · prototype

```
DWORD COutputQueue::ThreadProc()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787484"></a>

## COutputQueue::IsQueued

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/outputq.h, строка 68 · function

```
BOOL COutputQueue::IsQueued()
```

Результат определяет оператор != для левого операнда m_List и правого операнда NULL.

AST · строки 68–71

```
70 Возвращает m_List != NULL
```

<a id="sym-1787485"></a>

## COutputQueue::QueueSample

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/outputq.h, строка 74 · prototype

```
void COutputQueue::QueueSample(IMediaSample * pSample)
```

Комментарий исходника

```
The critical section MUST be held when this is called
```

<a id="sym-1787486"></a>

## COutputQueue::IsSpecialSample

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/outputq.h, строка 76 · function

```
BOOL COutputQueue::IsSpecialSample(IMediaSample * pSample)
```

AST · строки 76–79

```
78 Возвращает (DWORD_PTR)pSample > (DWORD_PTR)(LONG_PTR)(-16)
```

<a id="sym-1787487"></a>

## COutputQueue::FreeSamples

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/outputq.h, строка 82 · prototype

```
void COutputQueue::FreeSamples()
```

Комментарий исходника

```
Remove and Release() batched and queued samples
```

<a id="sym-1787488"></a>

## COutputQueue::NotifyThread

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/outputq.h, строка 85 · prototype

```
void COutputQueue::NotifyThread()
```

Комментарий исходника

```
Notify the thread there is something to do
```

<a id="sym-1787489"></a>

## COutputQueue::__field_ecount_opt

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/outputq.h, строка 112 · prototype

```
COutputQueue::__field_ecount_opt(m_lBatchSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787490"></a>

## PerflogInitIfEnabled

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/perflog.h, строка 17 · prototype

```
BOOL PerflogInitIfEnabled(IN HINSTANCE hInstance,__in PPERFLOG_LOGGING_PARAMS LogParams)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787491"></a>

## PerflogInitialize

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/perflog.h, строка 23 · prototype

```
BOOL PerflogInitialize(__in PPERFLOG_LOGGING_PARAMS LogParams)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787492"></a>

## PerflogShutdown

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/perflog.h, строка 28 · prototype

```
VOID PerflogShutdown(VOID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787493"></a>

## PerflogTraceEvent

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/perflog.h, строка 33 · prototype

```
VOID PerflogTraceEvent(__in PEVENT_TRACE_HEADER Event)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 245](symbols-1788.md#sym-1787389)

<a id="sym-1787494"></a>

## PerflogTraceEventLevel

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/perflog.h, строка 48 · prototype

```
VOID PerflogTraceEventLevel(ULONG Level,__in PEVENT_TRACE_HEADER Event)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787495"></a>

## PerflogTraceEvent

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/perflog.h, строка 54 · prototype

```
VOID PerflogTraceEvent(__in PEVENT_TRACE_HEADER Event)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 245](symbols-1788.md#sym-1787389)

<a id="sym-1787496"></a>

## CPersistStream::IsDirty

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/pstream.h, строка 60 · function

```
STDMETHODIMP CPersistStream::IsDirty()
```

AST · строки 60–61

```
61 Возвращает (mPS_fDirty ? S_OK : S_FALSE)
```

<a id="sym-1787497"></a>

## CPersistStream::Load

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/pstream.h, строка 62 · prototype

```
STDMETHODIMP CPersistStream::Load(LPSTREAM pStm)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787498"></a>

## CPersistStream::Save

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/pstream.h, строка 63 · prototype

```
STDMETHODIMP CPersistStream::Save(LPSTREAM pStm,BOOL fClearDirty)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787499"></a>

## CPersistStream::GetSizeMax

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/pstream.h, строка 64 · function

```
STDMETHODIMP CPersistStream::GetSizeMax(__out ULARGE_INTEGER * pcbSize)
```

AST · строки 64–66

```
66 Записывает в pcbSize->QuadPart значение 12*sizeof(WCHAR)+SizeMax()
66 Возвращает NOERROR
```

<a id="sym-1787500"></a>

## CPersistStream::CPersistStream

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/pstream.h, строка 70 · prototype

```
CPersistStream::CPersistStream(IUnknown * punk,__inout HRESULT * phr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787501"></a>

## CPersistStream::~CPersistStream

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/pstream.h, строка 71 · prototype

```
CPersistStream::~CPersistStream()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787502"></a>

## CPersistStream::SetDirty

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/pstream.h, строка 73 · function

```
HRESULT CPersistStream::SetDirty(BOOL fDirty)
```

AST · строки 73–74

```
74 Записывает в mPS_fDirty значение fDirty
74 Возвращает NOERROR
```

<a id="sym-1787503"></a>

## CPersistStream::GetClassID

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/pstream.h, строка 83 · prototype

```
STDMETHODIMP CPersistStream::GetClassID(__out CLSID * pClsid)
```

Комментарий исходника

```
You must override this to provide your own class id
```

<a id="sym-1787504"></a>

## CPersistStream::GetSoftwareVersion

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/pstream.h, строка 87 · function

```
DWORD CPersistStream::GetSoftwareVersion(void)
```

AST · строки 87–87

```
87 Возвращает 0
```

<a id="sym-1787505"></a>

## CPersistStream::SizeMax

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/pstream.h, строка 95 · function

```
int CPersistStream::SizeMax()
```

AST · строки 95–95

```
95 Возвращает 0
```

<a id="sym-1787506"></a>

## CPersistStream::WriteToStream

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/pstream.h, строка 96 · prototype

```
HRESULT CPersistStream::WriteToStream(IStream * pStream)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787507"></a>

## CPersistStream::ReadFromStream

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/pstream.h, строка 97 · prototype

```
HRESULT CPersistStream::ReadFromStream(IStream * pStream)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787508"></a>

## WriteInt

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/pstream.h, строка 109 · prototype

```
STDAPI WriteInt(IStream * pIStream,int n)
```

Комментарий исходника

```
Writes an int to an IStream as UNICODE.
```

<a id="sym-1787509"></a>

## ReadInt

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/pstream.h, строка 112 · prototype

```
int ReadInt(IStream * pIStream,__out HRESULT & hr)
```

Комментарий исходника

```
inverse of WriteInt
```

<a id="sym-1787510"></a>

## CPullPin::ThreadProc

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/pullpin.h, строка 41 · prototype

```
DWORD CPullPin::ThreadProc(void)
```

Комментарий исходника

```
override pure thread proc from CAMThread
```

<a id="sym-1787511"></a>

## CPullPin::Process

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/pullpin.h, строка 44 · prototype

```
void CPullPin::Process(void)
```

Комментарий исходника

```
running pull method (check m_bSync)
```

<a id="sym-1787512"></a>

## CPullPin::CleanupCancelled

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/pullpin.h, строка 47 · prototype

```
void CPullPin::CleanupCancelled(void)
```

Комментарий исходника

```
clean up any cancelled i/o after a flush
```

<a id="sym-1787513"></a>

## CPullPin::PauseThread

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/pullpin.h, строка 50 · prototype

```
HRESULT CPullPin::PauseThread()
```

Комментарий исходника

```
suspend thread from pulling, eg during seek
```

<a id="sym-1787514"></a>

## CPullPin::StartThread

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/pullpin.h, строка 53 · prototype

```
HRESULT CPullPin::StartThread()
```

Комментарий исходника

```
start thread pulling - create thread if necy
```

<a id="sym-1787515"></a>

## CPullPin::StopThread

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/pullpin.h, строка 56 · prototype

```
HRESULT CPullPin::StopThread()
```

Комментарий исходника

```
stop and close thread
```

<a id="sym-1787516"></a>

## CPullPin::QueueSample

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/pullpin.h, строка 59 · prototype

```
HRESULT CPullPin::QueueSample(__inout REFERENCE_TIME & tCurrent,REFERENCE_TIME tAlignStop,BOOL bDiscontinuity)
```

Комментарий исходника

```
called from ProcessAsync to queue and collect requests
```

<a id="sym-1787517"></a>

## CPullPin::CollectAndDeliver

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/pullpin.h, строка 64 · prototype

```
HRESULT CPullPin::CollectAndDeliver(REFERENCE_TIME tStart,REFERENCE_TIME tStop)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787518"></a>

## CPullPin::DeliverSample

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/pullpin.h, строка 68 · prototype

```
HRESULT CPullPin::DeliverSample(IMediaSample * pSample,REFERENCE_TIME tStart,REFERENCE_TIME tStop)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787519"></a>

## CPullPin::CPullPin

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/pullpin.h, строка 77 · prototype

```
CPullPin::CPullPin()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787520"></a>

## CPullPin::~CPullPin

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/pullpin.h, строка 78 · prototype

```
CPullPin::~CPullPin()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787521"></a>

## CPullPin::Connect

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/pullpin.h, строка 86 · prototype

```
HRESULT CPullPin::Connect(IUnknown * pUnk,IMemAllocator * pAlloc,BOOL bSync)
```

Комментарий исходника

```
returns S_OK if successfully connected to an IAsyncReader interface
from this object
Optional allocator should be proposed as a preferred allocator if
necessary
bSync is TRUE if we are to use sync reads instead of the
async methods.
```

<a id="sym-1787522"></a>

## CPullPin::Disconnect

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/pullpin.h, строка 89 · prototype

```
HRESULT CPullPin::Disconnect()
```

Комментарий исходника

```
disconnect any connection made in Connect
```

<a id="sym-1787523"></a>

## CPullPin::DecideAllocator

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/pullpin.h, строка 96 · prototype

```
HRESULT CPullPin::DecideAllocator(IMemAllocator * pAlloc,__inout_opt ALLOCATOR_PROPERTIES * pProps)
```

Комментарий исходника

```
agree an allocator using RequestAllocator - optional
props param specifies your requirements (non-zero fields).
returns an error code if fail to match requirements.
optional IMemAllocator interface is offered as a preferred allocator
but no error occurs if it can't be met.
```

<a id="sym-1787524"></a>

## CPullPin::Seek

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/pullpin.h, строка 102 · prototype

```
HRESULT CPullPin::Seek(REFERENCE_TIME tStart,REFERENCE_TIME tStop)
```

Комментарий исходника

```
set start and stop position. if active, will start immediately at
the new position. Default is 0 to duration
```

<a id="sym-1787525"></a>

## CPullPin::Duration

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/pullpin.h, строка 105 · prototype

```
HRESULT CPullPin::Duration(__out REFERENCE_TIME * ptDuration)
```

Комментарий исходника

```
return the total duration
```

<a id="sym-1787526"></a>

## CPullPin::Active

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/pullpin.h, строка 108 · prototype

```
HRESULT CPullPin::Active(void)
```

Комментарий исходника

```
start pulling data
```

<a id="sym-1787527"></a>

## CPullPin::Inactive

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/pullpin.h, строка 111 · prototype

```
HRESULT CPullPin::Inactive(void)
```

Комментарий исходника

```
stop pulling data
```

<a id="sym-1787528"></a>

## CPullPin::AlignDown

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/pullpin.h, строка 114 · function

```
LONGLONG CPullPin::AlignDown(LONGLONG ll,LONG lAlign)
```

AST · строки 114–117

```
116 Возвращает ll & ~(lAlign-1)
```

<a id="sym-1787529"></a>

## CPullPin::AlignUp

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/pullpin.h, строка 119 · function

```
LONGLONG CPullPin::AlignUp(LONGLONG ll,LONG lAlign)
```

AST · строки 119–122

```
121 Возвращает (ll + (lAlign -1)) & ~(lAlign -1)
```

<a id="sym-1787530"></a>

## CPullPin::GetReader

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/pullpin.h, строка 126 · function

```
IAsyncReader * CPullPin::GetReader()
```

AST · строки 126–129

```
127 Вызывает m_pReader->AddRef()
128 Возвращает m_pReader
```

<a id="sym-1787531"></a>

## CPullPin::Receive

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/pullpin.h, строка 135 · prototype

```
HRESULT CPullPin::Receive(IMediaSample *)
```

Комментарий исходника

```
override this to handle data arrival
return value other than S_OK will stop data
```

<a id="sym-1787532"></a>

## CPullPin::EndOfStream

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/pullpin.h, строка 138 · prototype

```
HRESULT CPullPin::EndOfStream(void)
```

Комментарий исходника

```
override this to handle end-of-stream
```

<a id="sym-1787533"></a>

## CPullPin::OnError

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/pullpin.h, строка 144 · prototype

```
void CPullPin::OnError(HRESULT hr)
```

Комментарий исходника

```
called on runtime errors that will have caused pulling
to stop
these errors are all returned from the upstream filter, who
will have already reported any errors to the filtergraph.
```

<a id="sym-1787534"></a>

## CPullPin::BeginFlush

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/pullpin.h, строка 147 · prototype

```
HRESULT CPullPin::BeginFlush()
```

Комментарий исходника

```
flush this pin and all downstream
```

<a id="sym-1787535"></a>

## CPullPin::EndFlush

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/pullpin.h, строка 148 · prototype

```
HRESULT CPullPin::EndFlush()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787536"></a>

## ConvertToMilliseconds

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/refclock.h, строка 19 · function

```
LONGLONG WINAPI ConvertToMilliseconds(const REFERENCE_TIME & RT)
```

AST · строки 19–25

```
24 Возвращает (RT / (UNITS / MILLISECONDS))
```

<a id="sym-1787537"></a>

## CBaseReferenceClock::~CBaseReferenceClock

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/refclock.h, строка 78 · prototype

```
CBaseReferenceClock::~CBaseReferenceClock()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787538"></a>

## CBaseReferenceClock::CBaseReferenceClock

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/refclock.h, строка 80 · prototype

```
CBaseReferenceClock::CBaseReferenceClock(__in_opt LPCTSTR pName,__inout_opt LPUNKNOWN pUnk,__inout HRESULT * phr,__inout_opt CAMSchedule * pSched=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787539"></a>

## CBaseReferenceClock::NonDelegatingQueryInterface

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/refclock.h, строка 85 · prototype

```
STDMETHODIMP CBaseReferenceClock::NonDelegatingQueryInterface(REFIID riid,__deref_out void ** ppv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787540"></a>

## CBaseReferenceClock::GetTime

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/refclock.h, строка 96 · prototype

```
DECLARE_IUNKNOWN STDMETHODIMP CBaseReferenceClock::GetTime(__out REFERENCE_TIME * pTime)
```

Комментарий исходника

```
Derived classes must implement GetPrivateTime().  All our GetTime
does is call GetPrivateTime and then check so that time does not
go backwards.  A return code of S_FALSE implies that the internal
clock has gone backwards and GetTime time has halted until internal
time has caught up. (Don't know if this will be much use to folk,
but it seems odd not to use the return code for something useful.)
```

<a id="sym-1787541"></a>

## CBaseReferenceClock::AdviseTime

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/refclock.h, строка 102 · prototype

```
STDMETHODIMP CBaseReferenceClock::AdviseTime(REFERENCE_TIME baseTime,REFERENCE_TIME streamTime,HEVENT hEvent,__out DWORD_PTR * pdwAdviseCookie)
```

Комментарий исходника

```
Ask for an async notification that a time has elapsed
```

<a id="sym-1787542"></a>

## CBaseReferenceClock::AdvisePeriodic

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/refclock.h, строка 110 · prototype

```
STDMETHODIMP CBaseReferenceClock::AdvisePeriodic(REFERENCE_TIME StartTime,REFERENCE_TIME PeriodTime,HSEMAPHORE hSemaphore,__out DWORD_PTR * pdwAdviseCookie)
```

Комментарий исходника

```
Ask for an asynchronous periodic notification that a time has elapsed
```

<a id="sym-1787543"></a>

## CBaseReferenceClock::Unadvise

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/refclock.h, строка 124 · prototype

```
STDMETHODIMP CBaseReferenceClock::Unadvise(DWORD_PTR dwAdviseCookie)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787544"></a>

## CBaseReferenceClock::GetPrivateTime

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/refclock.h, строка 134 · prototype

```
REFERENCE_TIME CBaseReferenceClock::GetPrivateTime()
```

Комментарий исходника

```
GetPrivateTime() is the REAL clock.  GetTime is just a cover for
it.  Derived classes will probably override this method but not
GetTime() itself.
The important point about GetPrivateTime() is it's allowed to go
backwards.  Our GetTime() will keep returning the LastGotTime
until GetPrivateTime() catches up.
```

<a id="sym-1787545"></a>

## CBaseReferenceClock::SetTimeDelta

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/refclock.h, строка 137 · prototype

```
STDMETHODIMP CBaseReferenceClock::SetTimeDelta(const REFERENCE_TIME & TimeDelta)
```

Комментарий исходника

```
Provide a method for correcting drift
```

<a id="sym-1787546"></a>

## CBaseReferenceClock::GetSchedule

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/refclock.h, строка 139 · function

```
CAMSchedule * CBaseReferenceClock::GetSchedule() const
```

AST · строки 139–139

```
139 Возвращает m_pSchedule
```

<a id="sym-1787547"></a>

## CBaseReferenceClock::SetDefaultTimerResolution

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/refclock.h, строка 144 · prototype

```
STDMETHODIMP CBaseReferenceClock::SetDefaultTimerResolution(REFERENCE_TIME timerResolution)
```

Комментарий исходника

```
IReferenceClockTimerControl methods

Setting a default of 0 disables the default of 1ms
```

<a id="sym-1787548"></a>

## CBaseReferenceClock::GetDefaultTimerResolution

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/refclock.h, строка 147 · prototype

```
STDMETHODIMP CBaseReferenceClock::GetDefaultTimerResolution(__out REFERENCE_TIME * pTimerResolution)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787549"></a>

## CBaseReferenceClock::TriggerThread

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/refclock.h, строка 164 · function

```
void CBaseReferenceClock::TriggerThread()
```

AST · строки 164–167

```
166 Вызывает EXECUTE_ASSERT(SetEvent(m_pSchedule->GetEvent()))
```

<a id="sym-1787550"></a>

## CBaseReferenceClock::AdviseThread

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/refclock.h, строка 174 · prototype

```
HRESULT CBaseReferenceClock::AdviseThread()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787551"></a>

## CBaseReferenceClock::AdviseThreadFunction

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/refclock.h, строка 175 · prototype

```
DWORD __stdcall CBaseReferenceClock::AdviseThreadFunction(__in LPVOID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787552"></a>

## CBaseReferenceClock::Restart

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/refclock.h, строка 180 · prototype

```
void CBaseReferenceClock::Restart(IN REFERENCE_TIME rtMinTime=0I64)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787553"></a>

## CRefTime::CRefTime

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/reftime.h, строка 59 · function

```
CRefTime::CRefTime()
```

Выполняет присваивание m_time из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 59–63

```
62 Записывает в m_time значение 0
```

<a id="sym-1787554"></a>

## CRefTime::CRefTime

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/reftime.h, строка 65 · function

```
CRefTime::CRefTime(LONG msecs)
```

AST · строки 65–68

```
67 Записывает в m_time значение MILLISECONDS_TO_100NS_UNITS(msecs)
```

<a id="sym-1787555"></a>

## CRefTime::CRefTime

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/reftime.h, строка 70 · function

```
CRefTime::CRefTime(REFERENCE_TIME rt)
```

Выполняет присваивание m_time из rt. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 70–73

```
72 Записывает в m_time значение rt
```

<a id="sym-1787556"></a>

## CRefTime::operator REFERENCE_TIME

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/reftime.h, строка 75 · function

```
CRefTime::operator REFERENCE_TIME() const
```

Границы Ctags · строки 75–78

```
77 Возвращает m_time
```

<a id="sym-1787557"></a>

## CRefTime::operator =

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/reftime.h, строка 80 · function

```
CRefTime & CRefTime::operator =(const CRefTime & rt)
```

Границы Ctags · строки 80–84

```
82 Записывает в m_time значение rt.m_time
83 Возвращает *this
```

<a id="sym-1787558"></a>

## CRefTime::operator =

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/reftime.h, строка 86 · function

```
CRefTime & CRefTime::operator =(const LONGLONG ll)
```

Границы Ctags · строки 86–90

```
88 Записывает в m_time значение ll
89 Возвращает *this
```

<a id="sym-1787559"></a>

## CRefTime::operator +=

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/reftime.h, строка 92 · function

```
CRefTime & CRefTime::operator +=(const CRefTime & rt)
```

Границы Ctags · строки 92–95

```
94 Возвращает (*this = *this + rt)
```

<a id="sym-1787560"></a>

## CRefTime::operator -=

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/reftime.h, строка 97 · function

```
CRefTime & CRefTime::operator -=(const CRefTime & rt)
```

Границы Ctags · строки 97–100

```
99 Возвращает (*this = *this - rt)
```

<a id="sym-1787561"></a>

## CRefTime::Millisecs

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/reftime.h, строка 102 · function

```
LONG CRefTime::Millisecs(void)
```

AST · строки 102–105

```
104 Возвращает (LONG)(m_time / (UNITS / MILLISECONDS))
```

<a id="sym-1787562"></a>

## CRefTime::GetUnits

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/reftime.h, строка 107 · function

```
LONGLONG CRefTime::GetUnits(void)
```

AST · строки 107–110

```
109 Возвращает m_time
```

<a id="sym-1787563"></a>

## CRendererInputPin::CRendererInputPin

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/renbase.h, строка 30 · prototype

```
CRendererInputPin::CRendererInputPin(__inout CBaseRenderer * pRenderer,__inout HRESULT * phr,__in_opt LPCWSTR Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787564"></a>

## CRendererInputPin::BreakConnect

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/renbase.h, строка 36 · prototype

```
HRESULT CRendererInputPin::BreakConnect()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787565"></a>

## CRendererInputPin::CompleteConnect

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/renbase.h, строка 37 · prototype

```
HRESULT CRendererInputPin::CompleteConnect(IPin * pReceivePin)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787566"></a>

## CRendererInputPin::SetMediaType

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/renbase.h, строка 38 · prototype

```
HRESULT CRendererInputPin::SetMediaType(const CMediaType * pmt)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787567"></a>

## CRendererInputPin::CheckMediaType

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/renbase.h, строка 39 · prototype

```
HRESULT CRendererInputPin::CheckMediaType(const CMediaType * pmt)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787568"></a>

## CRendererInputPin::Active

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/renbase.h, строка 40 · prototype

```
HRESULT CRendererInputPin::Active()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787569"></a>

## CRendererInputPin::Inactive

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/renbase.h, строка 41 · prototype

```
HRESULT CRendererInputPin::Inactive()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787570"></a>

## CRendererInputPin::QueryId

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/renbase.h, строка 45 · prototype

```
STDMETHODIMP CRendererInputPin::QueryId(__deref_out LPWSTR * Id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787571"></a>

## CRendererInputPin::EndOfStream

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/renbase.h, строка 46 · prototype

```
STDMETHODIMP CRendererInputPin::EndOfStream()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787572"></a>

## CRendererInputPin::BeginFlush

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/renbase.h, строка 47 · prototype

```
STDMETHODIMP CRendererInputPin::BeginFlush()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787573"></a>

## CRendererInputPin::EndFlush

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/renbase.h, строка 48 · prototype

```
STDMETHODIMP CRendererInputPin::EndFlush()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787574"></a>

## CRendererInputPin::Receive

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/renbase.h, строка 49 · prototype

```
STDMETHODIMP CRendererInputPin::Receive(IMediaSample * pMediaSample)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787575"></a>

## CRendererInputPin::Allocator

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/renbase.h, строка 52 · function

```
IMemAllocator * CRendererInputPin::Allocator() const
```

AST · строки 52–55

```
54 Возвращает m_pAllocator
```

<a id="sym-1787576"></a>

## CBaseRenderer::CBaseRenderer

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/renbase.h, строка 99 · prototype

```
CBaseRenderer::CBaseRenderer(REFCLSID RenderClass,__in_opt LPCTSTR pName,__inout_opt LPUNKNOWN pUnk,__inout HRESULT * phr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787577"></a>

## CBaseRenderer::~CBaseRenderer

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/renbase.h, строка 104 · prototype

```
CBaseRenderer::~CBaseRenderer()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787578"></a>

## CBaseRenderer::GetMediaPositionInterface

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/renbase.h, строка 108 · prototype

```
HRESULT CBaseRenderer::GetMediaPositionInterface(REFIID riid,__deref_out void ** ppv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787579"></a>

## CBaseRenderer::NonDelegatingQueryInterface

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/renbase.h, строка 109 · prototype

```
STDMETHODIMP CBaseRenderer::NonDelegatingQueryInterface(REFIID,__deref_out void **)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787580"></a>

## CBaseRenderer::SourceThreadCanWait

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/renbase.h, строка 111 · prototype

```
HRESULT CBaseRenderer::SourceThreadCanWait(BOOL bCanWait)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787581"></a>

## CBaseRenderer::DisplayRendererState

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/renbase.h, строка 115 · prototype

```
void CBaseRenderer::DisplayRendererState()
```

Комментарий исходника

```
Debug only dump of the renderer state
```

<a id="sym-1787582"></a>

## CBaseRenderer::WaitForRenderTime

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/renbase.h, строка 117 · prototype

```
HRESULT CBaseRenderer::WaitForRenderTime()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787583"></a>

## CBaseRenderer::CompleteStateChange

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/renbase.h, строка 118 · prototype

```
HRESULT CBaseRenderer::CompleteStateChange(FILTER_STATE OldState)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787584"></a>

## CBaseRenderer::IsEndOfStream

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/renbase.h, строка 122 · function

```
BOOL CBaseRenderer::IsEndOfStream()
```

AST · строки 122–122

```
122 Возвращает m_bEOS
```

<a id="sym-1787585"></a>

## CBaseRenderer::IsEndOfStreamDelivered

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/renbase.h, строка 123 · function

```
BOOL CBaseRenderer::IsEndOfStreamDelivered()
```

AST · строки 123–123

```
123 Возвращает m_bEOSDelivered
```

<a id="sym-1787586"></a>

## CBaseRenderer::IsStreaming

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/renbase.h, строка 124 · function

```
BOOL CBaseRenderer::IsStreaming()
```

AST · строки 124–124

```
124 Возвращает m_bStreaming
```

<a id="sym-1787587"></a>

## CBaseRenderer::SetAbortSignal

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/renbase.h, строка 125 · function

```
void CBaseRenderer::SetAbortSignal(BOOL bAbort)
```

Выполняет присваивание m_bAbort из bAbort. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 125–125

```
125 Записывает в m_bAbort значение bAbort
```

<a id="sym-1787588"></a>

## CBaseRenderer::OnReceiveFirstSample

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/renbase.h, строка 126 · function

```
void CBaseRenderer::OnReceiveFirstSample(IMediaSample * pMediaSample)
```

Границы Ctags · строки 126–126

```
126 Пустое тело функции.
```

<a id="sym-1787589"></a>

## CBaseRenderer::GetRenderEvent

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/renbase.h, строка 127 · function

```
CAMEvent * CBaseRenderer::GetRenderEvent()
```

Применяет унарный оператор & к m_RenderEvent и возвращает результат.

AST · строки 127–127

```
127 Возвращает &m_RenderEvent
```

<a id="sym-1787590"></a>

## CBaseRenderer::Ready

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/renbase.h, строка 131 · function

```
void CBaseRenderer::Ready()
```

Передаёт управление m_evComplete.Set без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 131–131

```
131 Вызывает m_evComplete.Set()
```

<a id="sym-1787591"></a>

## CBaseRenderer::NotReady

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/renbase.h, строка 132 · function

```
void CBaseRenderer::NotReady()
```

Передаёт управление m_evComplete.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 132–132

```
132 Вызывает m_evComplete.Reset()
```

<a id="sym-1787592"></a>

## CBaseRenderer::CheckReady

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/renbase.h, строка 133 · function

```
BOOL CBaseRenderer::CheckReady()
```

Возвращает результат m_evComplete.Check без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–133

```
133 Возвращает m_evComplete.Check()
```

<a id="sym-1787593"></a>

## CBaseRenderer::GetPinCount

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/renbase.h, строка 135 · prototype

```
int CBaseRenderer::GetPinCount()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787594"></a>

## CBaseRenderer::GetPin

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/renbase.h, строка 136 · prototype

```
CBasePin * CBaseRenderer::GetPin(int n)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787595"></a>

## CBaseRenderer::GetRealState

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/renbase.h, строка 137 · prototype

```
FILTER_STATE CBaseRenderer::GetRealState()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787596"></a>

## CBaseRenderer::SendRepaint

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/renbase.h, строка 138 · prototype

```
void CBaseRenderer::SendRepaint()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787597"></a>

## CBaseRenderer::SendNotifyWindow

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/renbase.h, строка 139 · prototype

```
void CBaseRenderer::SendNotifyWindow(IPin * pPin,HWND hwnd)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787598"></a>

## CBaseRenderer::OnDisplayChange

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/renbase.h, строка 140 · prototype

```
BOOL CBaseRenderer::OnDisplayChange()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787599"></a>

## CBaseRenderer::SetRepaintStatus

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/renbase.h, строка 141 · prototype

```
void CBaseRenderer::SetRepaintStatus(BOOL bRepaint)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787600"></a>

## CBaseRenderer::Stop

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/renbase.h, строка 145 · prototype

```
STDMETHODIMP CBaseRenderer::Stop()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787601"></a>

## CBaseRenderer::Pause

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/renbase.h, строка 146 · prototype

```
STDMETHODIMP CBaseRenderer::Pause()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787602"></a>

## CBaseRenderer::Run

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/renbase.h, строка 147 · prototype

```
STDMETHODIMP CBaseRenderer::Run(REFERENCE_TIME StartTime)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787603"></a>

## CBaseRenderer::GetState

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/renbase.h, строка 148 · prototype

```
STDMETHODIMP CBaseRenderer::GetState(DWORD dwMSecs,__out FILTER_STATE * State)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787604"></a>

## CBaseRenderer::FindPin

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/renbase.h, строка 149 · prototype

```
STDMETHODIMP CBaseRenderer::FindPin(LPCWSTR Id,__deref_out IPin ** ppPin)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787605"></a>

## CBaseRenderer::OnRenderStart

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/renbase.h, строка 153 · prototype

```
void CBaseRenderer::OnRenderStart(IMediaSample * pMediaSample)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787606"></a>

## CBaseRenderer::OnRenderEnd

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/renbase.h, строка 154 · prototype

```
void CBaseRenderer::OnRenderEnd(IMediaSample * pMediaSample)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787607"></a>

## CBaseRenderer::OnStartStreaming

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/renbase.h, строка 155 · function

```
HRESULT CBaseRenderer::OnStartStreaming()
```

AST · строки 155–155

```
155 Возвращает NOERROR
```

<a id="sym-1787608"></a>

## CBaseRenderer::OnStopStreaming

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/renbase.h, строка 156 · function

```
HRESULT CBaseRenderer::OnStopStreaming()
```

AST · строки 156–156

```
156 Возвращает NOERROR
```

<a id="sym-1787609"></a>

## CBaseRenderer::OnWaitStart

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/renbase.h, строка 157 · function

```
void CBaseRenderer::OnWaitStart()
```

Границы Ctags · строки 157–157

```
157 Пустое тело функции.
```

<a id="sym-1787610"></a>

## CBaseRenderer::OnWaitEnd

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/renbase.h, строка 158 · function

```
void CBaseRenderer::OnWaitEnd()
```

Границы Ctags · строки 158–158

```
158 Пустое тело функции.
```

<a id="sym-1787611"></a>

## CBaseRenderer::PrepareRender

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/renbase.h, строка 159 · function

```
void CBaseRenderer::PrepareRender()
```

Границы Ctags · строки 159–159

```
159 Пустое тело функции.
```

<a id="sym-1787612"></a>

## CBaseRenderer::ScheduleSample

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/renbase.h, строка 171 · prototype

```
BOOL CBaseRenderer::ScheduleSample(IMediaSample * pMediaSample)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787613"></a>

## CBaseRenderer::GetSampleTimes

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/renbase.h, строка 172 · prototype

```
HRESULT CBaseRenderer::GetSampleTimes(IMediaSample * pMediaSample,__out REFERENCE_TIME * pStartTime,__out REFERENCE_TIME * pEndTime)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787614"></a>

## CBaseRenderer::ShouldDrawSampleNow

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/renbase.h, строка 176 · prototype

```
HRESULT CBaseRenderer::ShouldDrawSampleNow(IMediaSample * pMediaSample,__out REFERENCE_TIME * ptrStart,__out REFERENCE_TIME * ptrEnd)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787615"></a>

## CBaseRenderer::TimerCallback

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/renbase.h, строка 182 · prototype

```
void CBaseRenderer::TimerCallback()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787616"></a>

## CBaseRenderer::ResetEndOfStreamTimer

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/renbase.h, строка 183 · prototype

```
void CBaseRenderer::ResetEndOfStreamTimer()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787617"></a>

## CBaseRenderer::NotifyEndOfStream

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/renbase.h, строка 184 · prototype

```
HRESULT CBaseRenderer::NotifyEndOfStream()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787618"></a>

## CBaseRenderer::SendEndOfStream

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/renbase.h, строка 185 · prototype

```
HRESULT CBaseRenderer::SendEndOfStream()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787619"></a>

## CBaseRenderer::ResetEndOfStream

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/renbase.h, строка 186 · prototype

```
HRESULT CBaseRenderer::ResetEndOfStream()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787620"></a>

## CBaseRenderer::EndOfStream

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/renbase.h, строка 187 · prototype

```
HRESULT CBaseRenderer::EndOfStream()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787621"></a>

## CBaseRenderer::SignalTimerFired

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/renbase.h, строка 191 · prototype

```
void CBaseRenderer::SignalTimerFired()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787622"></a>

## CBaseRenderer::CancelNotification

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/renbase.h, строка 192 · prototype

```
HRESULT CBaseRenderer::CancelNotification()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787623"></a>

## CBaseRenderer::ClearPendingSample

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/renbase.h, строка 193 · prototype

```
HRESULT CBaseRenderer::ClearPendingSample()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787624"></a>

## CBaseRenderer::Active

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/renbase.h, строка 197 · prototype

```
HRESULT CBaseRenderer::Active()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787625"></a>

## CBaseRenderer::Inactive

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/renbase.h, строка 198 · prototype

```
HRESULT CBaseRenderer::Inactive()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787626"></a>

## CBaseRenderer::StartStreaming

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/renbase.h, строка 199 · prototype

```
HRESULT CBaseRenderer::StartStreaming()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787627"></a>

## CBaseRenderer::StopStreaming

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/renbase.h, строка 200 · prototype

```
HRESULT CBaseRenderer::StopStreaming()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787628"></a>

## CBaseRenderer::BeginFlush

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/renbase.h, строка 201 · prototype

```
HRESULT CBaseRenderer::BeginFlush()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787629"></a>

## CBaseRenderer::EndFlush

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/renbase.h, строка 202 · prototype

```
HRESULT CBaseRenderer::EndFlush()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787630"></a>

## CBaseRenderer::BreakConnect

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/renbase.h, строка 206 · prototype

```
HRESULT CBaseRenderer::BreakConnect()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787631"></a>

## CBaseRenderer::SetMediaType

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/renbase.h, строка 207 · prototype

```
HRESULT CBaseRenderer::SetMediaType(const CMediaType * pmt)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787632"></a>

## CBaseRenderer::CompleteConnect

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/renbase.h, строка 208 · prototype

```
HRESULT CBaseRenderer::CompleteConnect(IPin * pReceivePin)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787633"></a>

## CBaseRenderer::PrepareReceive

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/renbase.h, строка 212 · prototype

```
HRESULT CBaseRenderer::PrepareReceive(IMediaSample * pMediaSample)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787634"></a>

## CBaseRenderer::Receive

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/renbase.h, строка 213 · prototype

```
HRESULT CBaseRenderer::Receive(IMediaSample * pMediaSample)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787635"></a>

## CBaseRenderer::HaveCurrentSample

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/renbase.h, строка 214 · prototype

```
BOOL CBaseRenderer::HaveCurrentSample()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787636"></a>

## CBaseRenderer::GetCurrentSample

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/renbase.h, строка 215 · prototype

```
IMediaSample * CBaseRenderer::GetCurrentSample()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787637"></a>

## CBaseRenderer::Render

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/renbase.h, строка 216 · prototype

```
HRESULT CBaseRenderer::Render(IMediaSample * pMediaSample)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787638"></a>

## CBaseRenderer::DoRenderSample

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/renbase.h, строка 219 · prototype

```
HRESULT CBaseRenderer::DoRenderSample(IMediaSample * pMediaSample)
```

Комментарий исходника

```
Derived classes MUST override these
```

<a id="sym-1787639"></a>

## CBaseRenderer::CheckMediaType

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/renbase.h, строка 220 · prototype

```
HRESULT CBaseRenderer::CheckMediaType(const CMediaType *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787640"></a>

## CBaseRenderer::WaitForReceiveToComplete

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/renbase.h, строка 223 · prototype

```
void CBaseRenderer::WaitForReceiveToComplete()
```

Комментарий исходника

```
Helper
```

<a id="sym-1787641"></a>

## CBaseVideoRenderer::CBaseVideoRenderer

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/renbase.h, строка 410 · prototype

```
CBaseVideoRenderer::CBaseVideoRenderer(REFCLSID RenderClass,__in_opt LPCTSTR pName,__inout_opt LPUNKNOWN pUnk,__inout HRESULT * phr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787642"></a>

## CBaseVideoRenderer::~CBaseVideoRenderer

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/renbase.h, строка 415 · prototype

```
CBaseVideoRenderer::~CBaseVideoRenderer()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787643"></a>

## CBaseVideoRenderer::SetSink

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/renbase.h, строка 419 · prototype

```
STDMETHODIMP CBaseVideoRenderer::SetSink(IQualityControl * piqc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787644"></a>

## CBaseVideoRenderer::Notify

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/renbase.h, строка 420 · prototype

```
STDMETHODIMP CBaseVideoRenderer::Notify(IBaseFilter * pSelf,Quality q)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787645"></a>

## CBaseVideoRenderer::OnRenderStart

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/renbase.h, строка 424 · prototype

```
void CBaseVideoRenderer::OnRenderStart(IMediaSample * pMediaSample)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787646"></a>

## CBaseVideoRenderer::OnRenderEnd

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/renbase.h, строка 425 · prototype

```
void CBaseVideoRenderer::OnRenderEnd(IMediaSample * pMediaSample)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787647"></a>

## CBaseVideoRenderer::OnWaitStart

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/renbase.h, строка 426 · prototype

```
void CBaseVideoRenderer::OnWaitStart()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787648"></a>

## CBaseVideoRenderer::OnWaitEnd

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/renbase.h, строка 427 · prototype

```
void CBaseVideoRenderer::OnWaitEnd()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787649"></a>

## CBaseVideoRenderer::OnStartStreaming

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/renbase.h, строка 428 · prototype

```
HRESULT CBaseVideoRenderer::OnStartStreaming()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787650"></a>

## CBaseVideoRenderer::OnStopStreaming

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/renbase.h, строка 429 · prototype

```
HRESULT CBaseVideoRenderer::OnStopStreaming()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787651"></a>

## CBaseVideoRenderer::ThrottleWait

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/renbase.h, строка 430 · prototype

```
void CBaseVideoRenderer::ThrottleWait()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787652"></a>

## CBaseVideoRenderer::PreparePerformanceData

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/renbase.h, строка 434 · prototype

```
void CBaseVideoRenderer::PreparePerformanceData(int trLate,int trFrame)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787653"></a>

## CBaseVideoRenderer::RecordFrameLateness

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/renbase.h, строка 435 · prototype

```
void CBaseVideoRenderer::RecordFrameLateness(int trLate,int trFrame)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787654"></a>

## CBaseVideoRenderer::OnDirectRender

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/renbase.h, строка 436 · prototype

```
void CBaseVideoRenderer::OnDirectRender(IMediaSample * pMediaSample)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787655"></a>

## CBaseVideoRenderer::ResetStreamingTimes

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/renbase.h, строка 437 · prototype

```
HRESULT CBaseVideoRenderer::ResetStreamingTimes()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787656"></a>

## CBaseVideoRenderer::ScheduleSample

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/renbase.h, строка 438 · prototype

```
BOOL CBaseVideoRenderer::ScheduleSample(IMediaSample * pMediaSample)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787657"></a>

## CBaseVideoRenderer::ShouldDrawSampleNow

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/renbase.h, строка 439 · prototype

```
HRESULT CBaseVideoRenderer::ShouldDrawSampleNow(IMediaSample * pMediaSample,__inout REFERENCE_TIME * ptrStart,__inout REFERENCE_TIME * ptrEnd)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787658"></a>

## CBaseVideoRenderer::SendQuality

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/renbase.h, строка 443 · prototype

```
HRESULT CBaseVideoRenderer::SendQuality(REFERENCE_TIME trLate,REFERENCE_TIME trRealStream)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787659"></a>

## CBaseVideoRenderer::JoinFilterGraph

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/renbase.h, строка 444 · prototype

```
STDMETHODIMP CBaseVideoRenderer::JoinFilterGraph(__inout_opt IFilterGraph * pGraph,__in_opt LPCWSTR pName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787660"></a>

## CBaseVideoRenderer::GetStdDev

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/renbase.h, строка 454 · prototype

```
HRESULT CBaseVideoRenderer::GetStdDev(int nSamples,__out int * piResult,LONGLONG llSumSq,LONGLONG iTot)
```

Комментарий исходника

```

Do estimates for standard deviations for per-frame
statistics

*piResult = (llSumSq - iTot * iTot / m_cFramesDrawn - 1) /
(m_cFramesDrawn - 2)
or 0 if m_cFramesDrawn <= 3
```

<a id="sym-1787661"></a>

## CBaseVideoRenderer::get_FramesDroppedInRenderer

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/renbase.h, строка 464 · prototype

```
STDMETHODIMP CBaseVideoRenderer::get_FramesDroppedInRenderer(__out int * cFramesDropped)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787662"></a>

## CBaseVideoRenderer::get_FramesDrawn

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/renbase.h, строка 465 · prototype

```
STDMETHODIMP CBaseVideoRenderer::get_FramesDrawn(__out int * pcFramesDrawn)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787663"></a>

## CBaseVideoRenderer::get_AvgFrameRate

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/renbase.h, строка 466 · prototype

```
STDMETHODIMP CBaseVideoRenderer::get_AvgFrameRate(__out int * piAvgFrameRate)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787664"></a>

## CBaseVideoRenderer::get_Jitter

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/renbase.h, строка 467 · prototype

```
STDMETHODIMP CBaseVideoRenderer::get_Jitter(__out int * piJitter)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787665"></a>

## CBaseVideoRenderer::get_AvgSyncOffset

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/renbase.h, строка 468 · prototype

```
STDMETHODIMP CBaseVideoRenderer::get_AvgSyncOffset(__out int * piAvg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787666"></a>

## CBaseVideoRenderer::get_DevSyncOffset

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/renbase.h, строка 469 · prototype

```
STDMETHODIMP CBaseVideoRenderer::get_DevSyncOffset(__out int * piDev)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787667"></a>

## CBaseVideoRenderer::NonDelegatingQueryInterface

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/renbase.h, строка 474 · prototype

```
DECLARE_IUNKNOWN STDMETHODIMP CBaseVideoRenderer::NonDelegatingQueryInterface(REFIID riid,__deref_out VOID ** ppv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787668"></a>

## CAMSchedule::~CAMSchedule

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/schedule.h, строка 16 · prototype

```
CAMSchedule::~CAMSchedule()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787669"></a>

## CAMSchedule::CAMSchedule

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/schedule.h, строка 18 · prototype

```
CAMSchedule::CAMSchedule(HANDLE ev)
```

Комментарий исходника

```
ev is the event we should fire if the advise time needs re-evaluating
```

<a id="sym-1787670"></a>

## CAMSchedule::GetAdviseCount

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/schedule.h, строка 20 · prototype

```
DWORD CAMSchedule::GetAdviseCount()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787671"></a>

## CAMSchedule::GetNextAdviseTime

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/schedule.h, строка 21 · prototype

```
REFERENCE_TIME CAMSchedule::GetNextAdviseTime()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787672"></a>

## CAMSchedule::AddAdvisePacket

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/schedule.h, строка 24 · prototype

```
DWORD_PTR CAMSchedule::AddAdvisePacket(const REFERENCE_TIME & time1,const REFERENCE_TIME & time2,HANDLE h,BOOL periodic)
```

Комментарий исходника

```
We need a method for derived classes to add advise packets, we return the cookie
```

<a id="sym-1787673"></a>

## CAMSchedule::Unadvise

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/schedule.h, строка 26 · prototype

```
HRESULT CAMSchedule::Unadvise(DWORD_PTR dwAdviseCookie)
```

Комментарий исходника

```
And a way to cancel
```

<a id="sym-1787674"></a>

## CAMSchedule::Advise

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/schedule.h, строка 31 · prototype

```
REFERENCE_TIME CAMSchedule::Advise(const REFERENCE_TIME & rtTime)
```

Комментарий исходника

```
Tell us the time please, and we'll dispatch the expired events.  We return the time of the next event.
NB: The time returned will be "useless" if you start adding extra Advises.  But that's the problem of
whoever is using this helper class (typically a clock).
```

<a id="sym-1787675"></a>

## CAMSchedule::GetEvent

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/schedule.h, строка 34 · function

```
HANDLE CAMSchedule::GetEvent() const
```

AST · строки 34–34

```
34 Возвращает m_ev
```

<a id="sym-1787676"></a>

## CAMSchedule::CAdvisePacket::CAdvisePacket

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/schedule.h, строка 43 · function

```
CAMSchedule::CAdvisePacket::CAdvisePacket()
```

AST · строки 43–44

```
44 Пустое тело функции.
```

<a id="sym-1787677"></a>

## CAMSchedule::CAdvisePacket::CAdvisePacket

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/schedule.h, строка 53 · function

```
CAMSchedule::CAdvisePacket::CAdvisePacket(__inout_opt CAdvisePacket * next,LONGLONG time)
```

AST · строки 53–54

```
53 Инициализирует — : m_next(next), m_rtEventTime(time)
54 Пустое тело функции.
```

<a id="sym-1787678"></a>

## CAMSchedule::CAdvisePacket::InsertAfter

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/schedule.h, строка 56 · function

```
void CAMSchedule::CAdvisePacket::InsertAfter(__inout CAdvisePacket * p)
```

AST · строки 56–60

```
58 Записывает в p->m_next значение m_next
59 Записывает в m_next значение p
```

<a id="sym-1787679"></a>

## CAMSchedule::CAdvisePacket::IsZ

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/schedule.h, строка 62 · function

```
int CAMSchedule::CAdvisePacket::IsZ() const
```

Результат определяет оператор == для левого операнда m_next и правого операнда 0.

AST · строки 62–63

```
63 Возвращает m_next == 0
```

<a id="sym-1787680"></a>

## CAMSchedule::CAdvisePacket::RemoveNext

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/schedule.h, строка 65 · function

```
CAdvisePacket * CAMSchedule::CAdvisePacket::RemoveNext()
```

AST · строки 65–71

```
67 Объявляет — CAdvisePacket *const next = m_next;
68 Объявляет — CAdvisePacket *const new_next = next->m_next;
69 Записывает в m_next значение new_next
70 Возвращает next
```

<a id="sym-1787681"></a>

## CAMSchedule::CAdvisePacket::DeleteNext

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/schedule.h, строка 73 · function

```
void CAMSchedule::CAdvisePacket::DeleteNext()
```

AST · строки 73–76

```
75 Операция — delete RemoveNext()
```

<a id="sym-1787682"></a>

## CAMSchedule::CAdvisePacket::Next

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/schedule.h, строка 78 · function

```
CAdvisePacket * CAMSchedule::CAdvisePacket::Next() const
```

AST · строки 78–83

```
80 Объявляет — CAdvisePacket * result = m_next;
81 Если (result->IsZ())
81   Записывает в result значение 0
82 Возвращает result
```

<a id="sym-1787683"></a>

## CAMSchedule::CAdvisePacket::Cookie

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/schedule.h, строка 85 · function

```
DWORD_PTR CAMSchedule::CAdvisePacket::Cookie() const
```

AST · строки 85–86

```
86 Возвращает m_dwAdviseCookie
```

<a id="sym-1787684"></a>

## CAMSchedule::AddAdvisePacket

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/schedule.h, строка 102 · prototype

```
DWORD_PTR CAMSchedule::AddAdvisePacket(__inout CAdvisePacket * pPacket)
```

Комментарий исходника

```
AddAdvisePacket: adds the packet, returns the cookie (0 if failed)
```

<a id="sym-1787685"></a>

## CAMSchedule::ShuntHead

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/schedule.h, строка 109 · prototype

```
void CAMSchedule::ShuntHead()
```

Комментарий исходника

```
A Shunt is where we have changed the first element in the
list and want it re-evaluating (i.e. repositioned) in
the list.
```

<a id="sym-1787686"></a>

## CAMSchedule::Delete

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/schedule.h, строка 116 · prototype

```
void CAMSchedule::Delete(__inout CAdvisePacket * pLink)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787687"></a>

## CAMSchedule::DumpLinkedList

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/schedule.h, строка 121 · prototype

```
void CAMSchedule::DumpLinkedList()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787688"></a>

## CSeekingPassThru::CreateInstance

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/seekpt.h, строка 17 · prototype

```
CUnknown * CSeekingPassThru::CreateInstance(__inout_opt LPUNKNOWN pUnk,__inout HRESULT * phr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787689"></a>

## CSeekingPassThru::CSeekingPassThru

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/seekpt.h, строка 18 · prototype

```
CSeekingPassThru::CSeekingPassThru(__in_opt LPCTSTR pName,__inout_opt LPUNKNOWN pUnk,__inout HRESULT * phr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787690"></a>

## CSeekingPassThru::~CSeekingPassThru

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/seekpt.h, строка 19 · prototype

```
CSeekingPassThru::~CSeekingPassThru()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787691"></a>

## CSeekingPassThru::NonDelegatingQueryInterface

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/seekpt.h, строка 22 · prototype

```
STDMETHODIMP CSeekingPassThru::NonDelegatingQueryInterface(REFIID riid,__deref_out void ** ppv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787692"></a>

## CSeekingPassThru::Init

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/seekpt.h, строка 24 · prototype

```
STDMETHODIMP CSeekingPassThru::Init(BOOL bSupportRendering,IPin * pPin)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787693"></a>

## CSource::CSource

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/source.h, строка 46 · prototype

```
CSource::CSource(__in_opt LPCTSTR pName,__inout_opt LPUNKNOWN lpunk,CLSID clsid,__inout HRESULT * phr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787694"></a>

## CSource::CSource

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/source.h, строка 47 · prototype

```
CSource::CSource(__in_opt LPCTSTR pName,__inout_opt LPUNKNOWN lpunk,CLSID clsid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787695"></a>

## CSource::CSource

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/source.h, строка 49 · prototype

```
CSource::CSource(__in_opt LPCSTR pName,__inout_opt LPUNKNOWN lpunk,CLSID clsid,__inout HRESULT * phr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787696"></a>

## CSource::CSource

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/source.h, строка 50 · prototype

```
CSource::CSource(__in_opt LPCSTR pName,__inout_opt LPUNKNOWN lpunk,CLSID clsid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787697"></a>

## CSource::~CSource

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/source.h, строка 52 · prototype

```
CSource::~CSource()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787698"></a>

## CSource::GetPinCount

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/source.h, строка 54 · prototype

```
int CSource::GetPinCount(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787699"></a>

## CSource::GetPin

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/source.h, строка 55 · prototype

```
CBasePin * CSource::GetPin(int n)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787700"></a>

## CSource::pStateLock

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/source.h, строка 59 · function

```
CCritSec * CSource::pStateLock(void)
```

Применяет унарный оператор & к m_cStateLock и возвращает результат.

AST · строки 59–59

```
59 Возвращает &m_cStateLock
```

<a id="sym-1787701"></a>

## CSource::AddPin

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/source.h, строка 61 · prototype

```
HRESULT CSource::AddPin(__in CSourceStream *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787702"></a>

## CSource::RemovePin

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/source.h, строка 62 · prototype

```
HRESULT CSource::RemovePin(__in CSourceStream *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787703"></a>

## CSource::FindPin

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/source.h, строка 64 · prototype

```
STDMETHODIMP CSource::FindPin(LPCWSTR Id,__deref_out IPin ** ppPin)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787704"></a>

## CSource::FindPinNumber

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/source.h, строка 69 · prototype

```
int CSource::FindPinNumber(__in IPin * iPin)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787705"></a>

## CSourceStream::CSourceStream

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/source.h, строка 91 · prototype

```
CSourceStream::CSourceStream(__in_opt LPCTSTR pObjectName,__inout HRESULT * phr,__inout CSource * pms,__in_opt LPCWSTR pName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787706"></a>

## CSourceStream::CSourceStream

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/source.h, строка 96 · prototype

```
CSourceStream::CSourceStream(__in_opt LPCSTR pObjectName,__inout HRESULT * phr,__inout CSource * pms,__in_opt LPCWSTR pName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787707"></a>

## CSourceStream::~CSourceStream

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/source.h, строка 101 · prototype

```
CSourceStream::~CSourceStream(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787708"></a>

## CSourceStream::FillBuffer

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/source.h, строка 117 · prototype

```
HRESULT CSourceStream::FillBuffer(IMediaSample * pSamp)
```

Комментарий исходника

```
Override this to provide the worker thread a means
of processing a buffer
```

<a id="sym-1787709"></a>

## CSourceStream::OnThreadCreate

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/source.h, строка 122 · function

```
HRESULT CSourceStream::OnThreadCreate(void)
```

AST · строки 122–122

```
122 Возвращает NOERROR
```

<a id="sym-1787710"></a>

## CSourceStream::OnThreadDestroy

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/source.h, строка 123 · function

```
HRESULT CSourceStream::OnThreadDestroy(void)
```

AST · строки 123–123

```
123 Возвращает NOERROR
```

<a id="sym-1787711"></a>

## CSourceStream::OnThreadStartPlay

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/source.h, строка 124 · function

```
HRESULT CSourceStream::OnThreadStartPlay(void)
```

AST · строки 124–124

```
124 Возвращает NOERROR
```

<a id="sym-1787712"></a>

## CSourceStream::Active

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/source.h, строка 130 · prototype

```
HRESULT CSourceStream::Active(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787713"></a>

## CSourceStream::Inactive

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/source.h, строка 131 · prototype

```
HRESULT CSourceStream::Inactive(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787714"></a>

## CSourceStream::Init

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/source.h, строка 136 · function

```
HRESULT CSourceStream::Init(void)
```

Возвращает результат CallWorker с аргументами CMD_INIT. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 136–136

```
136 Возвращает CallWorker(CMD_INIT)
```

<a id="sym-1787715"></a>

## CSourceStream::Exit

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/source.h, строка 137 · function

```
HRESULT CSourceStream::Exit(void)
```

Возвращает результат CallWorker с аргументами CMD_EXIT. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–137

```
137 Возвращает CallWorker(CMD_EXIT)
```

<a id="sym-1787716"></a>

## CSourceStream::Run

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/source.h, строка 138 · function

```
HRESULT CSourceStream::Run(void)
```

Возвращает результат CallWorker с аргументами CMD_RUN. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 138–138

```
138 Возвращает CallWorker(CMD_RUN)
```

<a id="sym-1787717"></a>

## CSourceStream::Pause

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/source.h, строка 139 · function

```
HRESULT CSourceStream::Pause(void)
```

Возвращает результат CallWorker с аргументами CMD_PAUSE. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 139–139

```
139 Возвращает CallWorker(CMD_PAUSE)
```

<a id="sym-1787718"></a>

## CSourceStream::Stop

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/source.h, строка 140 · function

```
HRESULT CSourceStream::Stop(void)
```

Возвращает результат CallWorker с аргументами CMD_STOP. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 140–140

```
140 Возвращает CallWorker(CMD_STOP)
```

<a id="sym-1787719"></a>

## CSourceStream::GetRequest

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/source.h, строка 143 · function

```
Command CSourceStream::GetRequest(void)
```

AST · строки 143–143

```
143 Возвращает (Command) CAMThread::GetRequest()
```

<a id="sym-1787720"></a>

## CSourceStream::CheckRequest

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/source.h, строка 144 · function

```
BOOL CSourceStream::CheckRequest(Command * pCom)
```

AST · строки 144–144

```
144 Возвращает CAMThread::CheckRequest( (DWORD *) pCom)
```

<a id="sym-1787721"></a>

## CSourceStream::ThreadProc

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/source.h, строка 147 · prototype

```
DWORD CSourceStream::ThreadProc(void)
```

Комментарий исходника

```
override these if you want to add thread commands
```

<a id="sym-1787722"></a>

## CSourceStream::DoBufferProcessingLoop

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/source.h, строка 149 · prototype

```
HRESULT CSourceStream::DoBufferProcessingLoop(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787723"></a>

## CSourceStream::CheckMediaType

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/source.h, строка 157 · prototype

```
HRESULT CSourceStream::CheckMediaType(const CMediaType * pMediaType)
```

Комментарий исходника

```
If you support more than one media type then override these 2 functions
```

<a id="sym-1787724"></a>

## CSourceStream::GetMediaType

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/source.h, строка 158 · prototype

```
HRESULT CSourceStream::GetMediaType(int iPosition,__inout CMediaType * pMediaType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787725"></a>

## CSourceStream::GetMediaType

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/source.h, строка 164 · function

```
HRESULT CSourceStream::GetMediaType(__inout CMediaType * pMediaType)
```

AST · строки 164–164

```
164 Возвращает E_UNEXPECTED
```

<a id="sym-1787726"></a>

## CSourceStream::QueryId

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/source.h, строка 166 · prototype

```
STDMETHODIMP CSourceStream::QueryId(__deref_out LPWSTR * Id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787727"></a>

## _GetWindowLongPtr

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/streams.h, строка 133 · function

```
T _GetWindowLongPtr(HWND hwnd,int nIndex)
```

AST · строки 133–136

```
135 Возвращает (T)GetWindowLongPtr(hwnd, nIndex)
```

<a id="sym-1787728"></a>

## _SetWindowLongPtr

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/streams.h, строка 141 · function

```
LONG_PTR _SetWindowLongPtr(HWND hwnd,int nIndex,T p)
```

AST · строки 141–144

```
143 Возвращает SetWindowLongPtr(hwnd, nIndex, (LONG_PTR)p)
```

<a id="sym-1787729"></a>

## CBaseStreamControl::ExecuteStop

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/strmctl.h, строка 45 · prototype

```
void CBaseStreamControl::ExecuteStop()
```

Комментарий исходника

```
All of these methods execute immediately.  Helpers for others.
```

<a id="sym-1787730"></a>

## CBaseStreamControl::ExecuteStart

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/strmctl.h, строка 46 · prototype

```
void CBaseStreamControl::ExecuteStart()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787731"></a>

## CBaseStreamControl::CancelStop

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/strmctl.h, строка 47 · prototype

```
void CBaseStreamControl::CancelStop()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787732"></a>

## CBaseStreamControl::CancelStart

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/strmctl.h, строка 48 · prototype

```
void CBaseStreamControl::CancelStart()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787733"></a>

## CBaseStreamControl::CheckSampleTimes

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/strmctl.h, строка 74 · prototype

```
enum:StreamControlState CBaseStreamControl::CheckSampleTimes(__in const REFERENCE_TIME * pSampleStart,__in const REFERENCE_TIME * pSampleStop)
```

Комментарий исходника

```
This guy will return one of the three StreamControlState's.  Here's what
the caller should do for each one:

STREAM_FLOWING:		Proceed as usual (render or pass the sample on)
STREAM_DISCARDING:	Calculate the time 'til *pSampleStop and wait
that long for the event handle
(GetStreamEventHandle()).  If the wait
expires, throw the sample away.  If the event
fires, call me back - I've changed my mind.
```

<a id="sym-1787734"></a>

## CBaseStreamControl::CBaseStreamControl

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/strmctl.h, строка 82 · prototype

```
CBaseStreamControl::CBaseStreamControl(__inout_opt HRESULT * phr=NULL)
```

Комментарий исходника

```
You don't have to tell us much when we're created, but there are other
obligations that must be met.  See SetSyncSource & NotifyFilterState
below.
```

<a id="sym-1787735"></a>

## CBaseStreamControl::~CBaseStreamControl

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/strmctl.h, строка 83 · prototype

```
CBaseStreamControl::~CBaseStreamControl()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787736"></a>

## CBaseStreamControl::SetSyncSource

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/strmctl.h, строка 99 · function

```
void CBaseStreamControl::SetSyncSource(IReferenceClock * pRefClock)
```

AST · строки 99–105

```
101 Объявляет — CAutoLock lck(&m_CritSec);
102 Если (m_pRefClock)
102   Вызывает m_pRefClock->Release()
103 Записывает в m_pRefClock значение pRefClock
104 Если (m_pRefClock)
104   Вызывает m_pRefClock->AddRef()
```

<a id="sym-1787737"></a>

## CBaseStreamControl::SetFilterGraph

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/strmctl.h, строка 111 · function

```
void CBaseStreamControl::SetFilterGraph(IMediaEventSink * pSink)
```

Выполняет присваивание m_pSink из pSink. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 111–113

```
112 Записывает в m_pSink значение pSink
```

<a id="sym-1787738"></a>

## CBaseStreamControl::NotifyFilterState

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/strmctl.h, строка 119 · prototype

```
void CBaseStreamControl::NotifyFilterState(FILTER_STATE new_state,REFERENCE_TIME tStart=0)
```

Комментарий исходника

```
Since we schedule in stream time, we need the tStart and must track the
state of our owning filter.
The app should call this ever state change
```

<a id="sym-1787739"></a>

## CBaseStreamControl::Flushing

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/strmctl.h, строка 124 · prototype

```
void CBaseStreamControl::Flushing(BOOL bInProgress)
```

Комментарий исходника

```
Filter should call Flushing(TRUE) in BeginFlush,
and Flushing(FALSE) in EndFlush.
```

<a id="sym-1787740"></a>

## CBaseStreamControl::StopAt

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/strmctl.h, строка 132 · prototype

```
STDMETHODIMP CBaseStreamControl::StopAt(const REFERENCE_TIME * ptStop=NULL,BOOL bSendExtra=FALSE,DWORD dwCookie=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787741"></a>

## CBaseStreamControl::StartAt

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/strmctl.h, строка 135 · prototype

```
STDMETHODIMP CBaseStreamControl::StartAt(const REFERENCE_TIME * ptStart=NULL,DWORD dwCookie=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787742"></a>

## CBaseStreamControl::GetInfo

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/strmctl.h, строка 137 · prototype

```
STDMETHODIMP CBaseStreamControl::GetInfo(__out AM_STREAM_INFO * pInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787743"></a>

## CBaseStreamControl::CheckStreamState

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/strmctl.h, строка 146 · prototype

```
enum:StreamControlState CBaseStreamControl::CheckStreamState(IMediaSample * pSample)
```

Комментарий исходника

```
Helper function for pin's receive method.  Call this with
the sample and we'll tell you what to do with it.  We'll do a
WaitForSingleObject within this call if one is required.  This is
a "What should I do with this sample?" kind of call. We'll tell the
caller to either flow it or discard it.
If pSample is NULL we evaluate based on the current state
settings
```

<a id="sym-1787744"></a>

## CBaseStreamControl::GetStreamEventHandle

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/strmctl.h, строка 152 · function

```
HANDLE CBaseStreamControl::GetStreamEventHandle() const
```

AST · строки 152–152

```
152 Возвращает m_StreamEvent
```

<a id="sym-1787745"></a>

## CBaseStreamControl::GetStreamState

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/strmctl.h, строка 153 · function

```
enum:StreamControlState CBaseStreamControl::GetStreamState() const
```

AST · строки 153–153

```
153 Возвращает m_StreamState
```

<a id="sym-1787746"></a>

## CBaseStreamControl::IsStreaming

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/strmctl.h, строка 154 · function

```
BOOL CBaseStreamControl::IsStreaming() const
```

Результат определяет оператор == для левого операнда m_StreamState и правого операнда STREAM_FLOWING.

AST · строки 154–154

```
154 Возвращает m_StreamState == STREAM_FLOWING
```

<a id="sym-1787747"></a>

## CSystemClock::CreateInstance

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/sysclock.h, строка 24 · prototype

```
CUnknown * WINAPI CSystemClock::CreateInstance(__inout_opt LPUNKNOWN pUnk,__inout HRESULT * phr)
```

Комментарий исходника

```
We must be able to create an instance of ourselves
```

<a id="sym-1787748"></a>

## CSystemClock::CSystemClock

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/sysclock.h, строка 25 · prototype

```
CSystemClock::CSystemClock(__in_opt LPCTSTR pName,__inout_opt LPUNKNOWN pUnk,__inout HRESULT * phr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787749"></a>

## CSystemClock::NonDelegatingQueryInterface

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/sysclock.h, строка 29 · prototype

```
DECLARE_IUNKNOWN STDMETHODIMP CSystemClock::NonDelegatingQueryInterface(REFIID riid,__deref_out void ** ppv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787750"></a>

## CSystemClock::GetClassID

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/sysclock.h, строка 33 · prototype

```
STDMETHODIMP CSystemClock::GetClassID(__out CLSID * pClsID)
```

Комментарий исходника

```
Yield up our class id so that we can be persisted
Implement required Ipersist method
```

<a id="sym-1787751"></a>

## CSystemClock::SetClockDelta

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/sysclock.h, строка 36 · prototype

```
STDMETHODIMP CSystemClock::SetClockDelta(REFERENCE_TIME rtDelta)
```

Комментарий исходника

```
IAMClockAdjust methods
```

<a id="sym-1787752"></a>

## CTransformInputPin::CTransformInputPin

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/transfrm.h, строка 43 · prototype

```
CTransformInputPin::CTransformInputPin(__in_opt LPCTSTR pObjectName,__inout CTransformFilter * pTransformFilter,__inout HRESULT * phr,__in_opt LPCWSTR pName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787753"></a>

## CTransformInputPin::CTransformInputPin

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/transfrm.h, строка 49 · prototype

```
CTransformInputPin::CTransformInputPin(__in_opt LPCSTR pObjectName,__inout CTransformFilter * pTransformFilter,__inout HRESULT * phr,__in_opt LPCWSTR pName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787754"></a>

## CTransformInputPin::QueryId

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/transfrm.h, строка 56 · function

```
STDMETHODIMP CTransformInputPin::QueryId(__deref_out LPWSTR * Id)
```

Возвращает результат AMGetWideString с аргументами L"In", Id. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–59

```
58 Возвращает AMGetWideString(L"In", Id)
```

<a id="sym-1787755"></a>

## CTransformInputPin::CheckConnect

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/transfrm.h, строка 63 · prototype

```
HRESULT CTransformInputPin::CheckConnect(IPin * pPin)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787756"></a>

## CTransformInputPin::BreakConnect

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/transfrm.h, строка 64 · prototype

```
HRESULT CTransformInputPin::BreakConnect()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787757"></a>

## CTransformInputPin::CompleteConnect

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/transfrm.h, строка 65 · prototype

```
HRESULT CTransformInputPin::CompleteConnect(IPin * pReceivePin)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787758"></a>

## CTransformInputPin::CheckMediaType

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/transfrm.h, строка 68 · prototype

```
HRESULT CTransformInputPin::CheckMediaType(const CMediaType * mtIn)
```

Комментарий исходника

```
check that we can support this output type
```

<a id="sym-1787759"></a>

## CTransformInputPin::SetMediaType

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/transfrm.h, строка 71 · prototype

```
HRESULT CTransformInputPin::SetMediaType(const CMediaType * mt)
```

Комментарий исходника

```
set the connection media type
```

<a id="sym-1787760"></a>

## CTransformInputPin::Receive

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/transfrm.h, строка 78 · prototype

```
STDMETHODIMP CTransformInputPin::Receive(IMediaSample * pSample)
```

Комментарий исходника

```
here's the next block of data from the stream.
AddRef it yourself if you need to hold it beyond the end
of this call.
```

<a id="sym-1787761"></a>

## CTransformInputPin::EndOfStream

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/transfrm.h, строка 82 · prototype

```
STDMETHODIMP CTransformInputPin::EndOfStream(void)
```

Комментарий исходника

```
provide EndOfStream that passes straight downstream
(there is no queued data)
```

<a id="sym-1787762"></a>

## CTransformInputPin::BeginFlush

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/transfrm.h, строка 85 · prototype

```
STDMETHODIMP CTransformInputPin::BeginFlush(void)
```

Комментарий исходника

```
passes it to CTransformFilter::BeginFlush
```

<a id="sym-1787763"></a>

## CTransformInputPin::EndFlush

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/transfrm.h, строка 88 · prototype

```
STDMETHODIMP CTransformInputPin::EndFlush(void)
```

Комментарий исходника

```
passes it to CTransformFilter::EndFlush
```

<a id="sym-1787764"></a>

## CTransformInputPin::NewSegment

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/transfrm.h, строка 90 · prototype

```
STDMETHODIMP CTransformInputPin::NewSegment(REFERENCE_TIME tStart,REFERENCE_TIME tStop,double dRate)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787765"></a>

## CTransformInputPin::CheckStreaming

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/transfrm.h, строка 96 · prototype

```
HRESULT CTransformInputPin::CheckStreaming()
```

Комментарий исходника

```
Check if it's OK to process samples
```

<a id="sym-1787766"></a>

## CTransformInputPin::CurrentMediaType

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/transfrm.h, строка 100 · function

```
CMediaType & CTransformInputPin::CurrentMediaType()
```

Границы Ctags · строки 100–100

```
100 Возвращает m_mt
```

<a id="sym-1787767"></a>

## CTransformOutputPin::CTransformOutputPin

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/transfrm.h, строка 120 · prototype

```
CTransformOutputPin::CTransformOutputPin(__in_opt LPCTSTR pObjectName,__inout CTransformFilter * pTransformFilter,__inout HRESULT * phr,__in_opt LPCWSTR pName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787768"></a>

## CTransformOutputPin::CTransformOutputPin

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/transfrm.h, строка 126 · prototype

```
CTransformOutputPin::CTransformOutputPin(__in_opt LPCSTR pObjectName,__inout CTransformFilter * pTransformFilter,__inout HRESULT * phr,__in_opt LPCWSTR pName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787769"></a>

## CTransformOutputPin::~CTransformOutputPin

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/transfrm.h, строка 132 · prototype

```
CTransformOutputPin::~CTransformOutputPin()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787770"></a>

## CTransformOutputPin::NonDelegatingQueryInterface

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/transfrm.h, строка 135 · prototype

```
STDMETHODIMP CTransformOutputPin::NonDelegatingQueryInterface(REFIID riid,__deref_out void ** ppv)
```

Комментарий исходника

```
override to expose IMediaPosition
```

<a id="sym-1787771"></a>

## CTransformOutputPin::QueryId

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/transfrm.h, строка 139 · function

```
STDMETHODIMP CTransformOutputPin::QueryId(__deref_out LPWSTR * Id)
```

Возвращает результат AMGetWideString с аргументами L"Out", Id. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 139–142

```
141 Возвращает AMGetWideString(L"Out", Id)
```

<a id="sym-1787772"></a>

## CTransformOutputPin::CheckConnect

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/transfrm.h, строка 146 · prototype

```
HRESULT CTransformOutputPin::CheckConnect(IPin * pPin)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787773"></a>

## CTransformOutputPin::BreakConnect

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/transfrm.h, строка 147 · prototype

```
HRESULT CTransformOutputPin::BreakConnect()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787774"></a>

## CTransformOutputPin::CompleteConnect

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/transfrm.h, строка 148 · prototype

```
HRESULT CTransformOutputPin::CompleteConnect(IPin * pReceivePin)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787775"></a>

## CTransformOutputPin::CheckMediaType

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/transfrm.h, строка 151 · prototype

```
HRESULT CTransformOutputPin::CheckMediaType(const CMediaType * mtOut)
```

Комментарий исходника

```
check that we can support this output type
```

<a id="sym-1787776"></a>

## CTransformOutputPin::SetMediaType

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/transfrm.h, строка 154 · prototype

```
HRESULT CTransformOutputPin::SetMediaType(const CMediaType * pmt)
```

Комментарий исходника

```
set the connection media type
```

<a id="sym-1787777"></a>

## CTransformOutputPin::DecideBufferSize

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/transfrm.h, строка 158 · prototype

```
HRESULT CTransformOutputPin::DecideBufferSize(IMemAllocator * pAlloc,__inout ALLOCATOR_PROPERTIES * pProp)
```

Комментарий исходника

```
called from CBaseOutputPin during connection to ask for
the count and size of buffers we need.
```

<a id="sym-1787778"></a>

## CTransformOutputPin::GetMediaType

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/transfrm.h, строка 163 · prototype

```
HRESULT CTransformOutputPin::GetMediaType(int iPosition,__inout CMediaType * pMediaType)
```

Комментарий исходника

```
returns the preferred formats for a pin
```

<a id="sym-1787779"></a>

## CTransformOutputPin::Notify

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/transfrm.h, строка 166 · prototype

```
STDMETHODIMP CTransformOutputPin::Notify(IBaseFilter * pSender,Quality q)
```

Комментарий исходника

```
inherited from IQualityControl via CBasePin
```

<a id="sym-1787780"></a>

## CTransformOutputPin::CurrentMediaType

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/transfrm.h, строка 170 · function

```
CMediaType & CTransformOutputPin::CurrentMediaType()
```

Границы Ctags · строки 170–170

```
170 Возвращает m_mt
```

<a id="sym-1787781"></a>

## CTransformFilter::GetPinCount

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/transfrm.h, строка 182 · prototype

```
int CTransformFilter::GetPinCount()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787782"></a>

## CTransformFilter::GetPin

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/transfrm.h, строка 183 · prototype

```
CBasePin * CTransformFilter::GetPin(int n)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787783"></a>

## CTransformFilter::FindPin

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/transfrm.h, строка 184 · prototype

```
STDMETHODIMP CTransformFilter::FindPin(LPCWSTR Id,__deref_out IPin ** ppPin)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787784"></a>

## CTransformFilter::Stop

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/transfrm.h, строка 188 · prototype

```
STDMETHODIMP CTransformFilter::Stop()
```

Комментарий исходника

```
override state changes to allow derived transform filter
to control streaming start/stop
```

<a id="sym-1787785"></a>

## CTransformFilter::Pause

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/transfrm.h, строка 189 · prototype

```
STDMETHODIMP CTransformFilter::Pause()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787786"></a>

## CTransformFilter::CTransformFilter

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/transfrm.h, строка 193 · prototype

```
CTransformFilter::CTransformFilter(__in_opt LPCTSTR,__inout_opt LPUNKNOWN,REFCLSID clsid)
```

Вхождение вызова · строки 193–193

```
193 В теле другой функции вызывается CTransformFilter(__in_opt LPCTSTR , __inout_opt LPUNKNOWN, REFCLSID clsid). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1787787"></a>

## CTransformFilter::CTransformFilter

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/transfrm.h, строка 195 · prototype

```
CTransformFilter::CTransformFilter(__in_opt LPCSTR,__inout_opt LPUNKNOWN,REFCLSID clsid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787788"></a>

## CTransformFilter::~CTransformFilter

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/transfrm.h, строка 197 · prototype

```
CTransformFilter::~CTransformFilter()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787789"></a>

## CTransformFilter::Transform

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/transfrm.h, строка 205 · prototype

```
HRESULT CTransformFilter::Transform(IMediaSample * pIn,IMediaSample * pOut)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787790"></a>

## CTransformFilter::CheckInputType

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/transfrm.h, строка 208 · prototype

```
HRESULT CTransformFilter::CheckInputType(const CMediaType * mtIn)
```

Комментарий исходника

```
check if you can support mtIn
```

<a id="sym-1787791"></a>

## CTransformFilter::CheckTransform

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/transfrm.h, строка 211 · prototype

```
HRESULT CTransformFilter::CheckTransform(const CMediaType * mtIn,const CMediaType * mtOut)
```

Комментарий исходника

```
check if you can support the transform from this input to this output
```

<a id="sym-1787792"></a>

## CTransformFilter::DecideBufferSize

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/transfrm.h, строка 217 · prototype

```
HRESULT CTransformFilter::DecideBufferSize(IMemAllocator * pAllocator,__inout ALLOCATOR_PROPERTIES * pprop)
```

Комментарий исходника

```
call the SetProperties function with appropriate arguments
```

<a id="sym-1787793"></a>

## CTransformFilter::GetMediaType

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/transfrm.h, строка 222 · prototype

```
HRESULT CTransformFilter::GetMediaType(int iPosition,__inout CMediaType * pMediaType)
```

Комментарий исходника

```
override to suggest OUTPUT pin media types
```

<a id="sym-1787794"></a>

## CTransformFilter::StartStreaming

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/transfrm.h, строка 231 · prototype

```
HRESULT CTransformFilter::StartStreaming()
```

Комментарий исходника

```
you can also override these if you want to know about streaming
```

<a id="sym-1787795"></a>

## CTransformFilter::StopStreaming

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/transfrm.h, строка 232 · prototype

```
HRESULT CTransformFilter::StopStreaming()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787796"></a>

## CTransformFilter::AlterQuality

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/transfrm.h, строка 235 · prototype

```
HRESULT CTransformFilter::AlterQuality(Quality q)
```

Комментарий исходника

```
override if you can do anything constructive with quality notifications
```

<a id="sym-1787797"></a>

## CTransformFilter::SetMediaType

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/transfrm.h, строка 238 · prototype

```
HRESULT CTransformFilter::SetMediaType(PIN_DIRECTION direction,const CMediaType * pmt)
```

Комментарий исходника

```
override this to know when the media type is actually set
```

<a id="sym-1787798"></a>

## CTransformFilter::CheckConnect

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/transfrm.h, строка 241 · prototype

```
HRESULT CTransformFilter::CheckConnect(PIN_DIRECTION dir,IPin * pPin)
```

Комментарий исходника

```
chance to grab extra interfaces on connection
```

<a id="sym-1787799"></a>

## CTransformFilter::BreakConnect

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/transfrm.h, строка 242 · prototype

```
HRESULT CTransformFilter::BreakConnect(PIN_DIRECTION dir)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787800"></a>

## CTransformFilter::CompleteConnect

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/transfrm.h, строка 243 · prototype

```
HRESULT CTransformFilter::CompleteConnect(PIN_DIRECTION direction,IPin * pReceivePin)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787801"></a>

## CTransformFilter::Receive

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/transfrm.h, строка 246 · prototype

```
HRESULT CTransformFilter::Receive(IMediaSample * pSample)
```

Комментарий исходника

```
chance to customize the transform process
```

<a id="sym-1787802"></a>

## CTransformFilter::InitializeOutputSample

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/transfrm.h, строка 249 · prototype

```
HRESULT CTransformFilter::InitializeOutputSample(IMediaSample * pSample,__deref_out IMediaSample ** ppOutSample)
```

Комментарий исходника

```
Standard setup for output sample
```

<a id="sym-1787803"></a>

## CTransformFilter::EndOfStream

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/transfrm.h, строка 252 · prototype

```
HRESULT CTransformFilter::EndOfStream(void)
```

Комментарий исходника

```
if you override Receive, you may need to override these three too
```

<a id="sym-1787804"></a>

## CTransformFilter::BeginFlush

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/transfrm.h, строка 253 · prototype

```
HRESULT CTransformFilter::BeginFlush(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787805"></a>

## CTransformFilter::EndFlush

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/transfrm.h, строка 254 · prototype

```
HRESULT CTransformFilter::EndFlush(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787806"></a>

## CTransformFilter::NewSegment

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/transfrm.h, строка 255 · prototype

```
HRESULT CTransformFilter::NewSegment(REFERENCE_TIME tStart,REFERENCE_TIME tStop,double dRate)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787807"></a>

## CTransformFilter::RegisterPerfId

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/transfrm.h, строка 263 · function

```
void CTransformFilter::RegisterPerfId()
```

AST · строки 263–264

```
264 Записывает в m_idTransform значение MSR_REGISTER(TEXT("Transform"))
```

<a id="sym-1787808"></a>

## CTransInPlaceInputPin::CTransInPlaceInputPin

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/transip.h, строка 51 · prototype

```
CTransInPlaceInputPin::CTransInPlaceInputPin(__in_opt LPCTSTR pObjectName,__inout CTransInPlaceFilter * pFilter,__inout HRESULT * phr,__in_opt LPCWSTR pName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787809"></a>

## CTransInPlaceInputPin::EnumMediaTypes

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/transip.h, строка 60 · prototype

```
STDMETHODIMP CTransInPlaceInputPin::EnumMediaTypes(__deref_out IEnumMediaTypes ** ppEnum)
```

Комментарий исходника

```
Provide an enumerator for media types by getting one from downstream
```

<a id="sym-1787810"></a>

## CTransInPlaceInputPin::CheckMediaType

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/transip.h, строка 63 · prototype

```
HRESULT CTransInPlaceInputPin::CheckMediaType(const CMediaType * pmt)
```

Комментарий исходника

```
Say whether media type is acceptable.
```

<a id="sym-1787811"></a>

## CTransInPlaceInputPin::GetAllocator

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/transip.h, строка 66 · prototype

```
STDMETHODIMP CTransInPlaceInputPin::GetAllocator(__deref_out IMemAllocator ** ppAllocator)
```

Комментарий исходника

```
Return our upstream allocator
```

<a id="sym-1787812"></a>

## CTransInPlaceInputPin::NotifyAllocator

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/transip.h, строка 70 · prototype

```
STDMETHODIMP CTransInPlaceInputPin::NotifyAllocator(IMemAllocator * pAllocator,BOOL bReadOnly)
```

Комментарий исходника

```
get told which allocator the upstream output pin is actually
going to use.
```

<a id="sym-1787813"></a>

## CTransInPlaceInputPin::PeekAllocator

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/transip.h, строка 75 · function

```
__out IMemAllocator * CTransInPlaceInputPin::PeekAllocator() const
```

AST · строки 75–76

```
76 Возвращает m_pAllocator
```

<a id="sym-1787814"></a>

## CTransInPlaceInputPin::GetAllocatorRequirements

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/transip.h, строка 79 · prototype

```
STDMETHODIMP CTransInPlaceInputPin::GetAllocatorRequirements(__out ALLOCATOR_PROPERTIES * pProps)
```

Комментарий исходника

```
Pass this on downstream if it ever gets called.
```

<a id="sym-1787815"></a>

## CTransInPlaceInputPin::CompleteConnect

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/transip.h, строка 81 · prototype

```
HRESULT CTransInPlaceInputPin::CompleteConnect(IPin * pReceivePin)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787816"></a>

## CTransInPlaceInputPin::ReadOnly

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/transip.h, строка 83 · function

```
const BOOL CTransInPlaceInputPin::ReadOnly()
```

AST · строки 83–83

```
83 Возвращает m_bReadOnly
```

<a id="sym-1787817"></a>

## CTransInPlaceOutputPin::CTransInPlaceOutputPin

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/transip.h, строка 100 · prototype

```
CTransInPlaceOutputPin::CTransInPlaceOutputPin(__in_opt LPCTSTR pObjectName,__inout CTransInPlaceFilter * pFilter,__inout HRESULT * phr,__in_opt LPCWSTR pName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787818"></a>

## CTransInPlaceOutputPin::EnumMediaTypes

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/transip.h, строка 116 · prototype

```
STDMETHODIMP CTransInPlaceOutputPin::EnumMediaTypes(__deref_out IEnumMediaTypes ** ppEnum)
```

Комментарий исходника

```
Provide a media type enumerator.  Get it from upstream.
```

<a id="sym-1787819"></a>

## CTransInPlaceOutputPin::CheckMediaType

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/transip.h, строка 119 · prototype

```
HRESULT CTransInPlaceOutputPin::CheckMediaType(const CMediaType * pmt)
```

Комментарий исходника

```
Say whether media type is acceptable.
```

<a id="sym-1787820"></a>

## CTransInPlaceOutputPin::SetAllocator

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/transip.h, строка 123 · prototype

```
void CTransInPlaceOutputPin::SetAllocator(IMemAllocator * pAllocator)
```

Комментарий исходника

```
This just saves the allocator being used on the output pin
Also called by input pin's GetAllocator()
```

<a id="sym-1787821"></a>

## CTransInPlaceOutputPin::ConnectedIMemInputPin

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/transip.h, строка 125 · function

```
__out_opt IMemInputPin * CTransInPlaceOutputPin::ConnectedIMemInputPin()
```

Границы Ctags · строки 125–126

```
126 Возвращает m_pInputPin
```

<a id="sym-1787822"></a>

## CTransInPlaceOutputPin::PeekAllocator

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/transip.h, строка 130 · function

```
__out IMemAllocator * CTransInPlaceOutputPin::PeekAllocator() const
```

AST · строки 130–131

```
131 Возвращает m_pAllocator
```

<a id="sym-1787823"></a>

## CTransInPlaceOutputPin::CompleteConnect

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/transip.h, строка 133 · prototype

```
HRESULT CTransInPlaceOutputPin::CompleteConnect(IPin * pReceivePin)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787824"></a>

## CTransInPlaceFilter::GetPin

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/transip.h, строка 146 · prototype

```
CBasePin * CTransInPlaceFilter::GetPin(int n)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787825"></a>

## CTransInPlaceFilter::CTransInPlaceFilter

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/transip.h, строка 154 · prototype

```
CTransInPlaceFilter::CTransInPlaceFilter(__in_opt LPCTSTR,__inout_opt LPUNKNOWN,REFCLSID clsid,__inout HRESULT *,bool bModifiesData=true)
```

Вхождение вызова · строки 154–155

```
154 В теле другой функции вызывается CTransInPlaceFilter(__in_opt LPCTSTR, __inout_opt LPUNKNOWN, REFCLSID clsid, __inout HRESULT *, bool bModifiesData = true). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-1787826"></a>

## CTransInPlaceFilter::CTransInPlaceFilter

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/transip.h, строка 157 · prototype

```
CTransInPlaceFilter::CTransInPlaceFilter(__in_opt LPCSTR,__inout_opt LPUNKNOWN,REFCLSID clsid,__inout HRESULT *,bool bModifiesData=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787827"></a>

## CTransInPlaceFilter::GetMediaType

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/transip.h, строка 165 · function

```
HRESULT CTransInPlaceFilter::GetMediaType(int iPosition,__inout CMediaType * pMediaType)
```

AST · строки 165–168

```
166 Вызывает DbgBreak("CTransInPlaceFilter::GetMediaType should never be called")
167 Возвращает E_UNEXPECTED
```

<a id="sym-1787828"></a>

## CTransInPlaceFilter::DecideBufferSize

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/transip.h, строка 171 · prototype

```
HRESULT CTransInPlaceFilter::DecideBufferSize(IMemAllocator *,__inout ALLOCATOR_PROPERTIES *)
```

Комментарий исходника

```
This is called when we actually have to provide our own allocator.
```

<a id="sym-1787829"></a>

## CTransInPlaceFilter::CheckTransform

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/transip.h, строка 177 · function

```
HRESULT CTransInPlaceFilter::CheckTransform(const CMediaType * mtIn,const CMediaType * mtOut)
```

AST · строки 177–180

```
179 Возвращает S_OK
```

<a id="sym-1787830"></a>

## CTransInPlaceFilter::CompleteConnect

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/transip.h, строка 187 · prototype

```
HRESULT CTransInPlaceFilter::CompleteConnect(PIN_DIRECTION dir,IPin * pReceivePin)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787831"></a>

## CTransInPlaceFilter::Receive

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/transip.h, строка 190 · prototype

```
HRESULT CTransInPlaceFilter::Receive(IMediaSample * pSample)
```

Комментарий исходника

```
chance to customize the transform process
```

<a id="sym-1787832"></a>

## CTransInPlaceFilter::Transform

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/transip.h, строка 196 · prototype

```
HRESULT CTransInPlaceFilter::Transform(IMediaSample * pSample)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787833"></a>

## CTransInPlaceFilter::RegisterPerfId

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/transip.h, строка 205 · function

```
void CTransInPlaceFilter::RegisterPerfId()
```

AST · строки 205–206

```
206 Записывает в m_idTransInPlace значение MSR_REGISTER(TEXT("TransInPlace"))
```

<a id="sym-1787834"></a>

## CTransInPlaceFilter::Copy

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/transip.h, строка 214 · prototype

```
__out_opt IMediaSample * CTransInPlaceFilter::Copy(IMediaSample * pSource)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787835"></a>

## CTransInPlaceFilter::InputPin

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/transip.h, строка 226 · function

```
__out CTransInPlaceInputPin * CTransInPlaceFilter::InputPin() const
```

AST · строки 226–229

```
228 Возвращает (CTransInPlaceInputPin *)m_pInput
```

<a id="sym-1787836"></a>

## CTransInPlaceFilter::OutputPin

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/transip.h, строка 230 · function

```
__out CTransInPlaceOutputPin * CTransInPlaceFilter::OutputPin() const
```

AST · строки 230–233

```
232 Возвращает (CTransInPlaceOutputPin *)m_pOutput
```

<a id="sym-1787837"></a>

## CTransInPlaceFilter::TypesMatch

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/transip.h, строка 236 · function

```
BOOL CTransInPlaceFilter::TypesMatch()
```

AST · строки 236–240

```
238 Возвращает InputPin()->CurrentMediaType() == OutputPin()->CurrentMediaType()
```

<a id="sym-1787838"></a>

## CTransInPlaceFilter::UsingDifferentAllocators

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/transip.h, строка 243 · function

```
BOOL CTransInPlaceFilter::UsingDifferentAllocators() const
```

AST · строки 243–246

```
245 Возвращает InputPin()->PeekAllocator() != OutputPin()->PeekAllocator()
```

<a id="sym-1787839"></a>

## StringFromResource

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/videoctl.h, строка 20 · prototype

```
LPTSTR WINAPI StringFromResource(__out_ecount (STR_MAX_LENGTH)LPTSTR pBuffer,int iResourceID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787840"></a>

## StringFromResource

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/videoctl.h, строка 24 · prototype

```
LPSTR WINAPI StringFromResource(__out_ecount (STR_MAX_LENGTH)LPSTR pBuffer,int iResourceID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787841"></a>

## WideStringFromResource

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/videoctl.h, строка 26 · prototype

```
LPWSTR WINAPI WideStringFromResource(__out_ecount (STR_MAX_LENGTH)LPWSTR pBuffer,int iResourceID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787842"></a>

## GetDialogSize

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/videoctl.h, строка 30 · prototype

```
BOOL WINAPI GetDialogSize(int iResourceID,DLGPROC pDlgProc,LPARAM lParam,__out SIZE * pResult)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787843"></a>

## CAggDirectDraw::NonDelegatingQueryInterface

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/videoctl.h, строка 46 · prototype

```
DECLARE_IUNKNOWN STDMETHODIMP CAggDirectDraw::NonDelegatingQueryInterface(REFIID riid,__deref_out void ** ppv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787844"></a>

## CAggDirectDraw::CAggDirectDraw

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/videoctl.h, строка 50 · function

```
CAggDirectDraw::CAggDirectDraw(__in_opt LPCTSTR pName,__inout_opt LPUNKNOWN pUnk)
```

AST · строки 50–52

```
50 Инициализирует — : CUnknown(pName,pUnk), m_pDirectDraw(NULL)
52 Пустое тело функции.
```

<a id="sym-1787845"></a>

## CAggDirectDraw::~CAggDirectDraw

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/videoctl.h, строка 54 · function

```
CAggDirectDraw::~CAggDirectDraw()
```

AST · строки 54–54

```
54 Пустое тело функции.
```

<a id="sym-1787846"></a>

## CAggDirectDraw::SetDirectDraw

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/videoctl.h, строка 57 · function

```
void CAggDirectDraw::SetDirectDraw(__inout LPDIRECTDRAW pDirectDraw)
```

Выполняет присваивание m_pDirectDraw из pDirectDraw. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 57–59

```
58 Записывает в m_pDirectDraw значение pDirectDraw
```

<a id="sym-1787847"></a>

## CAggDirectDraw::Compact

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/videoctl.h, строка 63 · prototype

```
STDMETHODIMP CAggDirectDraw::Compact()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787848"></a>

## CAggDirectDraw::CreateClipper

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/videoctl.h, строка 64 · prototype

```
STDMETHODIMP CAggDirectDraw::CreateClipper(DWORD dwFlags,__deref_out LPDIRECTDRAWCLIPPER * lplpDDClipper,__inout_opt IUnknown * pUnkOuter)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787849"></a>

## CAggDirectDraw::CreatePalette

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/videoctl.h, строка 65 · prototype

```
STDMETHODIMP CAggDirectDraw::CreatePalette(DWORD dwFlags,__in LPPALETTEENTRY lpColorTable,__deref_out LPDIRECTDRAWPALETTE * lplpDDPalette,__inout_opt IUnknown * pUnkOuter)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787850"></a>

## CAggDirectDraw::CreateSurface

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/videoctl.h, строка 66 · prototype

```
STDMETHODIMP CAggDirectDraw::CreateSurface(__in LPDDSURFACEDESC lpDDSurfaceDesc,__deref_out LPDIRECTDRAWSURFACE * lplpDDSurface,__inout_opt IUnknown * pUnkOuter)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787851"></a>

## CAggDirectDraw::DuplicateSurface

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/videoctl.h, строка 67 · prototype

```
STDMETHODIMP CAggDirectDraw::DuplicateSurface(__in LPDIRECTDRAWSURFACE lpDDSurface,__deref_out LPDIRECTDRAWSURFACE * lplpDupDDSurface)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787852"></a>

## CAggDirectDraw::EnumDisplayModes

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/videoctl.h, строка 68 · prototype

```
STDMETHODIMP CAggDirectDraw::EnumDisplayModes(DWORD dwSurfaceDescCount,__in LPDDSURFACEDESC lplpDDSurfaceDescList,__in LPVOID lpContext,__in LPDDENUMMODESCALLBACK lpEnumCallback)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787853"></a>

## CAggDirectDraw::EnumSurfaces

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/videoctl.h, строка 69 · prototype

```
STDMETHODIMP CAggDirectDraw::EnumSurfaces(DWORD dwFlags,__in LPDDSURFACEDESC lpDDSD,__in LPVOID lpContext,__in LPDDENUMSURFACESCALLBACK lpEnumCallback)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787854"></a>

## CAggDirectDraw::FlipToGDISurface

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/videoctl.h, строка 70 · prototype

```
STDMETHODIMP CAggDirectDraw::FlipToGDISurface()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787855"></a>

## CAggDirectDraw::GetCaps

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/videoctl.h, строка 71 · prototype

```
STDMETHODIMP CAggDirectDraw::GetCaps(__out LPDDCAPS lpDDDriverCaps,__out LPDDCAPS lpDDHELCaps)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787856"></a>

## CAggDirectDraw::GetDisplayMode

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/videoctl.h, строка 72 · prototype

```
STDMETHODIMP CAggDirectDraw::GetDisplayMode(__out LPDDSURFACEDESC lpDDSurfaceDesc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787857"></a>

## CAggDirectDraw::GetFourCCCodes

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/videoctl.h, строка 73 · prototype

```
STDMETHODIMP CAggDirectDraw::GetFourCCCodes(__inout LPDWORD lpNumCodes,__out_ecount (* lpNumCodes)LPDWORD lpCodes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787858"></a>

## CAggDirectDraw::GetGDISurface

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/videoctl.h, строка 74 · prototype

```
STDMETHODIMP CAggDirectDraw::GetGDISurface(__deref_out LPDIRECTDRAWSURFACE * lplpGDIDDSurface)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787859"></a>

## CAggDirectDraw::GetMonitorFrequency

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/videoctl.h, строка 75 · prototype

```
STDMETHODIMP CAggDirectDraw::GetMonitorFrequency(__out LPDWORD lpdwFrequency)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787860"></a>

## CAggDirectDraw::GetScanLine

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/videoctl.h, строка 76 · prototype

```
STDMETHODIMP CAggDirectDraw::GetScanLine(__out LPDWORD lpdwScanLine)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787861"></a>

## CAggDirectDraw::GetVerticalBlankStatus

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/videoctl.h, строка 77 · prototype

```
STDMETHODIMP CAggDirectDraw::GetVerticalBlankStatus(__out LPBOOL lpblsInVB)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787862"></a>

## CAggDirectDraw::Initialize

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/videoctl.h, строка 78 · prototype

```
STDMETHODIMP CAggDirectDraw::Initialize(__in GUID * lpGUID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787863"></a>

## CAggDirectDraw::RestoreDisplayMode

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/videoctl.h, строка 79 · prototype

```
STDMETHODIMP CAggDirectDraw::RestoreDisplayMode()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787864"></a>

## CAggDirectDraw::SetCooperativeLevel

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/videoctl.h, строка 80 · prototype

```
STDMETHODIMP CAggDirectDraw::SetCooperativeLevel(HWND hWnd,DWORD dwFlags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787865"></a>

## CAggDirectDraw::SetDisplayMode

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/videoctl.h, строка 81 · prototype

```
STDMETHODIMP CAggDirectDraw::SetDisplayMode(DWORD dwWidth,DWORD dwHeight,DWORD dwBpp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787866"></a>

## CAggDirectDraw::WaitForVerticalBlank

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/videoctl.h, строка 82 · prototype

```
STDMETHODIMP CAggDirectDraw::WaitForVerticalBlank(DWORD dwFlags,HANDLE hEvent)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787867"></a>

## CAggDrawSurface::NonDelegatingQueryInterface

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/videoctl.h, строка 97 · prototype

```
DECLARE_IUNKNOWN STDMETHODIMP CAggDrawSurface::NonDelegatingQueryInterface(REFIID riid,__deref_out void ** ppv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787868"></a>

## CAggDrawSurface::CAggDrawSurface

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/videoctl.h, строка 101 · function

```
CAggDrawSurface::CAggDrawSurface(__in_opt LPCTSTR pName,__inout_opt LPUNKNOWN pUnk)
```

AST · строки 101–103

```
101 Инициализирует — : CUnknown(pName,pUnk), m_pDirectDrawSurface(NULL)
103 Пустое тело функции.
```

<a id="sym-1787869"></a>

## CAggDrawSurface::~CAggDrawSurface

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/videoctl.h, строка 105 · function

```
CAggDrawSurface::~CAggDrawSurface()
```

AST · строки 105–105

```
105 Пустое тело функции.
```

<a id="sym-1787870"></a>

## CAggDrawSurface::SetDirectDrawSurface

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/videoctl.h, строка 108 · function

```
void CAggDrawSurface::SetDirectDrawSurface(__inout LPDIRECTDRAWSURFACE pDirectDrawSurface)
```

Выполняет присваивание m_pDirectDrawSurface из pDirectDrawSurface. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 108–110

```
109 Записывает в m_pDirectDrawSurface значение pDirectDrawSurface
```

<a id="sym-1787871"></a>

## CAggDrawSurface::AddAttachedSurface

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/videoctl.h, строка 114 · prototype

```
STDMETHODIMP CAggDrawSurface::AddAttachedSurface(__in LPDIRECTDRAWSURFACE lpDDSAttachedSurface)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787872"></a>

## CAggDrawSurface::AddOverlayDirtyRect

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/videoctl.h, строка 115 · prototype

```
STDMETHODIMP CAggDrawSurface::AddOverlayDirtyRect(__in LPRECT lpRect)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787873"></a>

## CAggDrawSurface::Blt

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/videoctl.h, строка 116 · prototype

```
STDMETHODIMP CAggDrawSurface::Blt(__in LPRECT lpDestRect,__in LPDIRECTDRAWSURFACE lpDDSrcSurface,__in LPRECT lpSrcRect,DWORD dwFlags,__in LPDDBLTFX lpDDBltFx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787874"></a>

## CAggDrawSurface::BltBatch

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/videoctl.h, строка 117 · prototype

```
STDMETHODIMP CAggDrawSurface::BltBatch(__in_ecount (dwCount)LPDDBLTBATCH lpDDBltBatch,DWORD dwCount,DWORD dwFlags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787875"></a>

## CAggDrawSurface::BltFast

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/videoctl.h, строка 118 · prototype

```
STDMETHODIMP CAggDrawSurface::BltFast(DWORD dwX,DWORD dwY,__in LPDIRECTDRAWSURFACE lpDDSrcSurface,__in LPRECT lpSrcRect,DWORD dwTrans)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787876"></a>

## CAggDrawSurface::DeleteAttachedSurface

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/videoctl.h, строка 119 · prototype

```
STDMETHODIMP CAggDrawSurface::DeleteAttachedSurface(DWORD dwFlags,__in LPDIRECTDRAWSURFACE lpDDSAttachedSurface)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787877"></a>

## CAggDrawSurface::EnumAttachedSurfaces

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/videoctl.h, строка 120 · prototype

```
STDMETHODIMP CAggDrawSurface::EnumAttachedSurfaces(__in LPVOID lpContext,__in LPDDENUMSURFACESCALLBACK lpEnumSurfacesCallback)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787878"></a>

## CAggDrawSurface::EnumOverlayZOrders

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/videoctl.h, строка 121 · prototype

```
STDMETHODIMP CAggDrawSurface::EnumOverlayZOrders(DWORD dwFlags,__in LPVOID lpContext,__in LPDDENUMSURFACESCALLBACK lpfnCallback)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787879"></a>

## CAggDrawSurface::Flip

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/videoctl.h, строка 122 · prototype

```
STDMETHODIMP CAggDrawSurface::Flip(__in LPDIRECTDRAWSURFACE lpDDSurfaceTargetOverride,DWORD dwFlags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787880"></a>

## CAggDrawSurface::GetAttachedSurface

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/videoctl.h, строка 123 · prototype

```
STDMETHODIMP CAggDrawSurface::GetAttachedSurface(__in LPDDSCAPS lpDDSCaps,__deref_out LPDIRECTDRAWSURFACE * lplpDDAttachedSurface)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787881"></a>

## CAggDrawSurface::GetBltStatus

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/videoctl.h, строка 124 · prototype

```
STDMETHODIMP CAggDrawSurface::GetBltStatus(DWORD dwFlags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787882"></a>

## CAggDrawSurface::GetCaps

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/videoctl.h, строка 125 · prototype

```
STDMETHODIMP CAggDrawSurface::GetCaps(__out LPDDSCAPS lpDDSCaps)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787883"></a>

## CAggDrawSurface::GetClipper

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/videoctl.h, строка 126 · prototype

```
STDMETHODIMP CAggDrawSurface::GetClipper(__deref_out LPDIRECTDRAWCLIPPER * lplpDDClipper)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787884"></a>

## CAggDrawSurface::GetColorKey

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/videoctl.h, строка 127 · prototype

```
STDMETHODIMP CAggDrawSurface::GetColorKey(DWORD dwFlags,__out LPDDCOLORKEY lpDDColorKey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787885"></a>

## CAggDrawSurface::GetDC

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/videoctl.h, строка 128 · prototype

```
STDMETHODIMP CAggDrawSurface::GetDC(__out HDC * lphDC)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787886"></a>

## CAggDrawSurface::GetFlipStatus

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/videoctl.h, строка 129 · prototype

```
STDMETHODIMP CAggDrawSurface::GetFlipStatus(DWORD dwFlags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787887"></a>

## CAggDrawSurface::GetOverlayPosition

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/videoctl.h, строка 130 · prototype

```
STDMETHODIMP CAggDrawSurface::GetOverlayPosition(__out LPLONG lpdwX,__out LPLONG lpdwY)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787888"></a>

## CAggDrawSurface::GetPalette

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/videoctl.h, строка 131 · prototype

```
STDMETHODIMP CAggDrawSurface::GetPalette(__deref_out LPDIRECTDRAWPALETTE * lplpDDPalette)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787889"></a>

## CAggDrawSurface::GetPixelFormat

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/videoctl.h, строка 132 · prototype

```
STDMETHODIMP CAggDrawSurface::GetPixelFormat(__out LPDDPIXELFORMAT lpDDPixelFormat)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787890"></a>

## CAggDrawSurface::GetSurfaceDesc

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/videoctl.h, строка 133 · prototype

```
STDMETHODIMP CAggDrawSurface::GetSurfaceDesc(__out LPDDSURFACEDESC lpDDSurfaceDesc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787891"></a>

## CAggDrawSurface::Initialize

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/videoctl.h, строка 134 · prototype

```
STDMETHODIMP CAggDrawSurface::Initialize(__in LPDIRECTDRAW lpDD,__in LPDDSURFACEDESC lpDDSurfaceDesc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787892"></a>

## CAggDrawSurface::IsLost

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/videoctl.h, строка 135 · prototype

```
STDMETHODIMP CAggDrawSurface::IsLost()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787893"></a>

## CAggDrawSurface::Lock

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/videoctl.h, строка 136 · prototype

```
STDMETHODIMP CAggDrawSurface::Lock(__in LPRECT lpDestRect,__inout LPDDSURFACEDESC lpDDSurfaceDesc,DWORD dwFlags,HANDLE hEvent)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787894"></a>

## CAggDrawSurface::ReleaseDC

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/videoctl.h, строка 137 · prototype

```
STDMETHODIMP CAggDrawSurface::ReleaseDC(HDC hDC)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787895"></a>

## CAggDrawSurface::Restore

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/videoctl.h, строка 138 · prototype

```
STDMETHODIMP CAggDrawSurface::Restore()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787896"></a>

## CAggDrawSurface::SetClipper

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/videoctl.h, строка 139 · prototype

```
STDMETHODIMP CAggDrawSurface::SetClipper(__in LPDIRECTDRAWCLIPPER lpDDClipper)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787897"></a>

## CAggDrawSurface::SetColorKey

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/videoctl.h, строка 140 · prototype

```
STDMETHODIMP CAggDrawSurface::SetColorKey(DWORD dwFlags,__in LPDDCOLORKEY lpDDColorKey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787898"></a>

## CAggDrawSurface::SetOverlayPosition

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/videoctl.h, строка 141 · prototype

```
STDMETHODIMP CAggDrawSurface::SetOverlayPosition(LONG dwX,LONG dwY)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787899"></a>

## CAggDrawSurface::SetPalette

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/videoctl.h, строка 142 · prototype

```
STDMETHODIMP CAggDrawSurface::SetPalette(__in LPDIRECTDRAWPALETTE lpDDPalette)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787900"></a>

## CAggDrawSurface::Unlock

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/videoctl.h, строка 143 · prototype

```
STDMETHODIMP CAggDrawSurface::Unlock(__in LPVOID lpSurfaceData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787901"></a>

## CAggDrawSurface::UpdateOverlay

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/videoctl.h, строка 144 · prototype

```
STDMETHODIMP CAggDrawSurface::UpdateOverlay(__in LPRECT lpSrcRect,__in LPDIRECTDRAWSURFACE lpDDDestSurface,__in LPRECT lpDestRect,DWORD dwFlags,__in LPDDOVERLAYFX lpDDOverlayFX)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787902"></a>

## CAggDrawSurface::UpdateOverlayDisplay

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/videoctl.h, строка 145 · prototype

```
STDMETHODIMP CAggDrawSurface::UpdateOverlayDisplay(DWORD dwFlags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787903"></a>

## CAggDrawSurface::UpdateOverlayZOrder

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/videoctl.h, строка 146 · prototype

```
STDMETHODIMP CAggDrawSurface::UpdateOverlayZOrder(DWORD dwFlags,__in LPDIRECTDRAWSURFACE lpDDSReference)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787904"></a>

## CLoadDirectDraw::CLoadDirectDraw

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/videoctl.h, строка 157 · prototype

```
CLoadDirectDraw::CLoadDirectDraw()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787905"></a>

## CLoadDirectDraw::~CLoadDirectDraw

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/videoctl.h, строка 158 · prototype

```
CLoadDirectDraw::~CLoadDirectDraw()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787906"></a>

## CLoadDirectDraw::LoadDirectDraw

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/videoctl.h, строка 160 · prototype

```
HRESULT CLoadDirectDraw::LoadDirectDraw(__in LPSTR szDevice)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787907"></a>

## CLoadDirectDraw::ReleaseDirectDraw

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/videoctl.h, строка 161 · prototype

```
void CLoadDirectDraw::ReleaseDirectDraw()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787908"></a>

## CLoadDirectDraw::IsDirectDrawLoaded

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/videoctl.h, строка 162 · prototype

```
HRESULT CLoadDirectDraw::IsDirectDrawLoaded()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787909"></a>

## CLoadDirectDraw::GetDirectDraw

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/videoctl.h, строка 163 · prototype

```
LPDIRECTDRAW CLoadDirectDraw::GetDirectDraw()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787910"></a>

## CLoadDirectDraw::IsDirectDrawVersion1

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/videoctl.h, строка 164 · prototype

```
BOOL CLoadDirectDraw::IsDirectDrawVersion1()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787911"></a>

## CVideoTransformFilter::CVideoTransformFilter

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/vtrans.h, строка 18 · prototype

```
CVideoTransformFilter::CVideoTransformFilter(__in_opt LPCTSTR,__inout_opt LPUNKNOWN,REFCLSID clsid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787912"></a>

## CVideoTransformFilter::~CVideoTransformFilter

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/vtrans.h, строка 19 · prototype

```
CVideoTransformFilter::~CVideoTransformFilter()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787913"></a>

## CVideoTransformFilter::EndFlush

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/vtrans.h, строка 20 · prototype

```
HRESULT CVideoTransformFilter::EndFlush()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787914"></a>

## CVideoTransformFilter::RegisterPerfId

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/vtrans.h, строка 56 · function

```
void CVideoTransformFilter::RegisterPerfId()
```

AST · строки 56–62

```
57 Записывает в m_idSkip значение MSR_REGISTER(TEXT("Video Transform Skip frame"))
58 Записывает в m_idFrameType значение MSR_REGISTER(TEXT("Video transform frame type"))
59 Записывает в m_idLate значение MSR_REGISTER(TEXT("Video Transform Lateness"))
60 Записывает в m_idTimeTillKey значение MSR_REGISTER(TEXT("Video Transform Estd. time to next key"))
61 Вызывает CTransformFilter::RegisterPerfId()
```

<a id="sym-1787915"></a>

## CVideoTransformFilter::StartStreaming

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/vtrans.h, строка 118 · prototype

```
HRESULT CVideoTransformFilter::StartStreaming()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787916"></a>

## CVideoTransformFilter::AbortPlayback

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/vtrans.h, строка 120 · prototype

```
HRESULT CVideoTransformFilter::AbortPlayback(HRESULT hr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787917"></a>

## CVideoTransformFilter::Receive

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/vtrans.h, строка 122 · prototype

```
HRESULT CVideoTransformFilter::Receive(IMediaSample * pSample)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787918"></a>

## CVideoTransformFilter::AlterQuality

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/vtrans.h, строка 124 · prototype

```
HRESULT CVideoTransformFilter::AlterQuality(Quality q)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787919"></a>

## CVideoTransformFilter::ShouldSkipFrame

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/vtrans.h, строка 126 · prototype

```
BOOL CVideoTransformFilter::ShouldSkipFrame(IMediaSample * pIn)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787920"></a>

## PossiblyEatMessage

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/winctrl.h, строка 18 · prototype

```
BOOL WINAPI PossiblyEatMessage(HWND hwnd,UINT uMsg,WPARAM wParam,LPARAM lParam)
```

Комментарий исходника

```
Helper
```

<a id="sym-1787921"></a>

## CBaseControlWindow::DoSetWindowStyle

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/winctrl.h, строка 37 · prototype

```
HRESULT CBaseControlWindow::DoSetWindowStyle(long Style,long WindowLong)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787922"></a>

## CBaseControlWindow::DoGetWindowStyle

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/winctrl.h, строка 38 · prototype

```
HRESULT CBaseControlWindow::DoGetWindowStyle(__out long * pStyle,long WindowLong)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787923"></a>

## CBaseControlWindow::IsAutoShowEnabled

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/winctrl.h, строка 39 · function

```
BOOL CBaseControlWindow::IsAutoShowEnabled()
```

AST · строки 39–39

```
39 Возвращает m_bAutoShow
```

<a id="sym-1787924"></a>

## CBaseControlWindow::GetBorderColour

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/winctrl.h, строка 40 · function

```
COLORREF CBaseControlWindow::GetBorderColour()
```

AST · строки 40–40

```
40 Возвращает m_BorderColour
```

<a id="sym-1787925"></a>

## CBaseControlWindow::GetOwnerWindow

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/winctrl.h, строка 41 · function

```
HWND CBaseControlWindow::GetOwnerWindow()
```

AST · строки 41–41

```
41 Возвращает m_hwndOwner
```

<a id="sym-1787926"></a>

## CBaseControlWindow::IsCursorHidden

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/winctrl.h, строка 42 · function

```
BOOL CBaseControlWindow::IsCursorHidden()
```

AST · строки 42–42

```
42 Возвращает m_bCursorHidden
```

<a id="sym-1787927"></a>

## CBaseControlWindow::PossiblyEatMessage

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/winctrl.h, строка 44 · function

```
BOOL CBaseControlWindow::PossiblyEatMessage(UINT uMsg,WPARAM wParam,LPARAM lParam)
```

AST · строки 44–47

```
46 Возвращает ::PossiblyEatMessage(m_hwndDrain, uMsg, wParam, lParam)
```

<a id="sym-1787928"></a>

## CBaseControlWindow::SetControlWindowPin

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/winctrl.h, строка 55 · function

```
void CBaseControlWindow::SetControlWindowPin(CBasePin * pPin)
```

Выполняет присваивание m_pPin из pPin. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 55–57

```
56 Записывает в m_pPin значение pPin
```

<a id="sym-1787929"></a>

## CBaseControlWindow::CBaseControlWindow

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/winctrl.h, строка 61 · prototype

```
CBaseControlWindow::CBaseControlWindow(__inout CBaseFilter * pFilter,__in CCritSec * pInterfaceLock,__in_opt LPCTSTR pName,__inout_opt LPUNKNOWN pUnk,__inout HRESULT * phr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787930"></a>

## CBaseControlWindow::put_Caption

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/winctrl.h, строка 69 · prototype

```
STDMETHODIMP CBaseControlWindow::put_Caption(__in BSTR strCaption)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787931"></a>

## CBaseControlWindow::get_Caption

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/winctrl.h, строка 70 · prototype

```
STDMETHODIMP CBaseControlWindow::get_Caption(__out BSTR * pstrCaption)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787932"></a>

## CBaseControlWindow::put_AutoShow

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/winctrl.h, строка 71 · prototype

```
STDMETHODIMP CBaseControlWindow::put_AutoShow(long AutoShow)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787933"></a>

## CBaseControlWindow::get_AutoShow

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/winctrl.h, строка 72 · prototype

```
STDMETHODIMP CBaseControlWindow::get_AutoShow(__out long * AutoShow)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787934"></a>

## CBaseControlWindow::put_WindowStyle

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/winctrl.h, строка 73 · prototype

```
STDMETHODIMP CBaseControlWindow::put_WindowStyle(long WindowStyle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787935"></a>

## CBaseControlWindow::get_WindowStyle

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/winctrl.h, строка 74 · prototype

```
STDMETHODIMP CBaseControlWindow::get_WindowStyle(__out long * pWindowStyle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787936"></a>

## CBaseControlWindow::put_WindowStyleEx

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/winctrl.h, строка 75 · prototype

```
STDMETHODIMP CBaseControlWindow::put_WindowStyleEx(long WindowStyleEx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787937"></a>

## CBaseControlWindow::get_WindowStyleEx

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/winctrl.h, строка 76 · prototype

```
STDMETHODIMP CBaseControlWindow::get_WindowStyleEx(__out long * pWindowStyleEx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787938"></a>

## CBaseControlWindow::put_WindowState

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/winctrl.h, строка 77 · prototype

```
STDMETHODIMP CBaseControlWindow::put_WindowState(long WindowState)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787939"></a>

## CBaseControlWindow::get_WindowState

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/winctrl.h, строка 78 · prototype

```
STDMETHODIMP CBaseControlWindow::get_WindowState(__out long * pWindowState)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787940"></a>

## CBaseControlWindow::put_BackgroundPalette

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/winctrl.h, строка 79 · prototype

```
STDMETHODIMP CBaseControlWindow::put_BackgroundPalette(long BackgroundPalette)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787941"></a>

## CBaseControlWindow::get_BackgroundPalette

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/winctrl.h, строка 80 · prototype

```
STDMETHODIMP CBaseControlWindow::get_BackgroundPalette(__out long * pBackgroundPalette)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787942"></a>

## CBaseControlWindow::put_Visible

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/winctrl.h, строка 81 · prototype

```
STDMETHODIMP CBaseControlWindow::put_Visible(long Visible)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787943"></a>

## CBaseControlWindow::get_Visible

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/winctrl.h, строка 82 · prototype

```
STDMETHODIMP CBaseControlWindow::get_Visible(__out long * pVisible)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787944"></a>

## CBaseControlWindow::put_Left

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/winctrl.h, строка 83 · prototype

```
STDMETHODIMP CBaseControlWindow::put_Left(long Left)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787945"></a>

## CBaseControlWindow::get_Left

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/winctrl.h, строка 84 · prototype

```
STDMETHODIMP CBaseControlWindow::get_Left(__out long * pLeft)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787946"></a>

## CBaseControlWindow::put_Width

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/winctrl.h, строка 85 · prototype

```
STDMETHODIMP CBaseControlWindow::put_Width(long Width)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787947"></a>

## CBaseControlWindow::get_Width

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/winctrl.h, строка 86 · prototype

```
STDMETHODIMP CBaseControlWindow::get_Width(__out long * pWidth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787948"></a>

## CBaseControlWindow::put_Top

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/winctrl.h, строка 87 · prototype

```
STDMETHODIMP CBaseControlWindow::put_Top(long Top)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787949"></a>

## CBaseControlWindow::get_Top

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/winctrl.h, строка 88 · prototype

```
STDMETHODIMP CBaseControlWindow::get_Top(__out long * pTop)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787950"></a>

## CBaseControlWindow::put_Height

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/winctrl.h, строка 89 · prototype

```
STDMETHODIMP CBaseControlWindow::put_Height(long Height)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787951"></a>

## CBaseControlWindow::get_Height

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/winctrl.h, строка 90 · prototype

```
STDMETHODIMP CBaseControlWindow::get_Height(__out long * pHeight)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787952"></a>

## CBaseControlWindow::put_Owner

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/winctrl.h, строка 91 · prototype

```
STDMETHODIMP CBaseControlWindow::put_Owner(OAHWND Owner)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787953"></a>

## CBaseControlWindow::get_Owner

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/winctrl.h, строка 92 · prototype

```
STDMETHODIMP CBaseControlWindow::get_Owner(__out OAHWND * Owner)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787954"></a>

## CBaseControlWindow::put_MessageDrain

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/winctrl.h, строка 93 · prototype

```
STDMETHODIMP CBaseControlWindow::put_MessageDrain(OAHWND Drain)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787955"></a>

## CBaseControlWindow::get_MessageDrain

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/winctrl.h, строка 94 · prototype

```
STDMETHODIMP CBaseControlWindow::get_MessageDrain(__out OAHWND * Drain)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787956"></a>

## CBaseControlWindow::get_BorderColor

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/winctrl.h, строка 95 · prototype

```
STDMETHODIMP CBaseControlWindow::get_BorderColor(__out long * Color)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787957"></a>

## CBaseControlWindow::put_BorderColor

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/winctrl.h, строка 96 · prototype

```
STDMETHODIMP CBaseControlWindow::put_BorderColor(long Color)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787958"></a>

## CBaseControlWindow::get_FullScreenMode

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/winctrl.h, строка 97 · prototype

```
STDMETHODIMP CBaseControlWindow::get_FullScreenMode(__out long * FullScreenMode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787959"></a>

## CBaseControlWindow::put_FullScreenMode

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/winctrl.h, строка 98 · prototype

```
STDMETHODIMP CBaseControlWindow::put_FullScreenMode(long FullScreenMode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787960"></a>

## CBaseControlWindow::SetWindowForeground

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/winctrl.h, строка 102 · prototype

```
STDMETHODIMP CBaseControlWindow::SetWindowForeground(long Focus)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787961"></a>

## CBaseControlWindow::NotifyOwnerMessage

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/winctrl.h, строка 103 · prototype

```
STDMETHODIMP CBaseControlWindow::NotifyOwnerMessage(OAHWND hwnd,long uMsg,LONG_PTR wParam,LONG_PTR lParam)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787962"></a>

## CBaseControlWindow::GetMinIdealImageSize

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/winctrl.h, строка 104 · prototype

```
STDMETHODIMP CBaseControlWindow::GetMinIdealImageSize(__out long * pWidth,__out long * pHeight)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787963"></a>

## CBaseControlWindow::GetMaxIdealImageSize

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/winctrl.h, строка 105 · prototype

```
STDMETHODIMP CBaseControlWindow::GetMaxIdealImageSize(__out long * pWidth,__out long * pHeight)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787964"></a>

## CBaseControlWindow::SetWindowPosition

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/winctrl.h, строка 106 · prototype

```
STDMETHODIMP CBaseControlWindow::SetWindowPosition(long Left,long Top,long Width,long Height)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787965"></a>

## CBaseControlWindow::GetWindowPosition

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/winctrl.h, строка 107 · prototype

```
STDMETHODIMP CBaseControlWindow::GetWindowPosition(__out long * pLeft,__out long * pTop,__out long * pWidth,__out long * pHeight)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787966"></a>

## CBaseControlWindow::GetRestorePosition

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/winctrl.h, строка 108 · prototype

```
STDMETHODIMP CBaseControlWindow::GetRestorePosition(__out long * pLeft,__out long * pTop,__out long * pWidth,__out long * pHeight)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787967"></a>

## CBaseControlWindow::HideCursor

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/winctrl.h, строка 109 · prototype

```
STDMETHODIMP CBaseControlWindow::HideCursor(long HideCursor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787968"></a>

## CBaseControlWindow::IsCursorHidden

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/winctrl.h, строка 110 · prototype

```
STDMETHODIMP CBaseControlWindow::IsCursorHidden(__out long * CursorHidden)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787969"></a>

## CBaseControlVideo::IsDefaultTargetRect

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/winctrl.h, строка 127 · prototype

```
HRESULT CBaseControlVideo::IsDefaultTargetRect()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787970"></a>

## CBaseControlVideo::SetDefaultTargetRect

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/winctrl.h, строка 128 · prototype

```
HRESULT CBaseControlVideo::SetDefaultTargetRect()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787971"></a>

## CBaseControlVideo::SetTargetRect

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/winctrl.h, строка 129 · prototype

```
HRESULT CBaseControlVideo::SetTargetRect(RECT * pTargetRect)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787972"></a>

## CBaseControlVideo::GetTargetRect

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/winctrl.h, строка 130 · prototype

```
HRESULT CBaseControlVideo::GetTargetRect(RECT * pTargetRect)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787973"></a>

## CBaseControlVideo::IsDefaultSourceRect

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/winctrl.h, строка 131 · prototype

```
HRESULT CBaseControlVideo::IsDefaultSourceRect()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787974"></a>

## CBaseControlVideo::SetDefaultSourceRect

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/winctrl.h, строка 132 · prototype

```
HRESULT CBaseControlVideo::SetDefaultSourceRect()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787975"></a>

## CBaseControlVideo::SetSourceRect

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/winctrl.h, строка 133 · prototype

```
HRESULT CBaseControlVideo::SetSourceRect(RECT * pSourceRect)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787976"></a>

## CBaseControlVideo::GetSourceRect

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/winctrl.h, строка 134 · prototype

```
HRESULT CBaseControlVideo::GetSourceRect(RECT * pSourceRect)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787977"></a>

## CBaseControlVideo::GetStaticImage

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/winctrl.h, строка 135 · prototype

```
HRESULT CBaseControlVideo::GetStaticImage(__inout long * pBufferSize,__out_bcount_part (* pBufferSize,* pBufferSize)long * pDIBImage)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787978"></a>

## CBaseControlVideo::GetVideoFormat

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/winctrl.h, строка 144 · prototype

```
__out VIDEOINFOHEADER * CBaseControlVideo::GetVideoFormat()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787979"></a>

## CBaseControlVideo::GetImageSize

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/winctrl.h, строка 148 · prototype

```
HRESULT CBaseControlVideo::GetImageSize(__in VIDEOINFOHEADER * pVideoInfo,__out LONG * pBufferSize,__in RECT * pSourceRect)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787980"></a>

## CBaseControlVideo::CopyImage

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/winctrl.h, строка 152 · prototype

```
HRESULT CBaseControlVideo::CopyImage(IMediaSample * pMediaSample,__in VIDEOINFOHEADER * pVideoInfo,__inout LONG * pBufferSize,__out_bcount_part (* pBufferSize,* pBufferSize)BYTE * pVideoImage,__in RECT * pSourceRect)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787981"></a>

## CBaseControlVideo::OnUpdateRectangles

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/winctrl.h, строка 159 · function

```
HRESULT CBaseControlVideo::OnUpdateRectangles()
```

AST · строки 159–159

```
159 Возвращает NOERROR
```

<a id="sym-1787982"></a>

## CBaseControlVideo::OnVideoSizeChange

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/winctrl.h, строка 160 · prototype

```
HRESULT CBaseControlVideo::OnVideoSizeChange()
```

Реализация для этой записи пока не установлена.

<a id="sym-1787983"></a>

## CBaseControlVideo::SetControlVideoPin

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/winctrl.h, строка 168 · function

```
void CBaseControlVideo::SetControlVideoPin(__inout CBasePin * pPin)
```

Выполняет присваивание m_pPin из pPin. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 168–170

```
169 Записывает в m_pPin значение pPin
```

<a id="sym-1787984"></a>

## CBaseControlVideo::CheckSourceRect

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/winctrl.h, строка 173 · prototype

```
HRESULT CBaseControlVideo::CheckSourceRect(__in RECT * pSourceRect)
```

Комментарий исходника

```
Helper methods for checking rectangles
```

<a id="sym-1787985"></a>

## CBaseControlVideo::CheckTargetRect

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/winctrl.h, строка 174 · prototype

```
HRESULT CBaseControlVideo::CheckTargetRect(__in RECT * pTargetRect)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787986"></a>

## CBaseControlVideo::CBaseControlVideo

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/winctrl.h, строка 178 · prototype

```
CBaseControlVideo::CBaseControlVideo(__inout CBaseFilter * pFilter,__in CCritSec * pInterfaceLock,__in_opt LPCTSTR pName,__inout_opt LPUNKNOWN pUnk,__inout HRESULT * phr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787987"></a>

## CBaseControlVideo::get_AvgTimePerFrame

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/winctrl.h, строка 186 · prototype

```
STDMETHODIMP CBaseControlVideo::get_AvgTimePerFrame(__out REFTIME * pAvgTimePerFrame)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787988"></a>

## CBaseControlVideo::get_BitRate

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/winctrl.h, строка 187 · prototype

```
STDMETHODIMP CBaseControlVideo::get_BitRate(__out long * pBitRate)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787989"></a>

## CBaseControlVideo::get_BitErrorRate

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/winctrl.h, строка 188 · prototype

```
STDMETHODIMP CBaseControlVideo::get_BitErrorRate(__out long * pBitErrorRate)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787990"></a>

## CBaseControlVideo::get_VideoWidth

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/winctrl.h, строка 189 · prototype

```
STDMETHODIMP CBaseControlVideo::get_VideoWidth(__out long * pVideoWidth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787991"></a>

## CBaseControlVideo::get_VideoHeight

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/winctrl.h, строка 190 · prototype

```
STDMETHODIMP CBaseControlVideo::get_VideoHeight(__out long * pVideoHeight)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787992"></a>

## CBaseControlVideo::put_SourceLeft

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/winctrl.h, строка 191 · prototype

```
STDMETHODIMP CBaseControlVideo::put_SourceLeft(long SourceLeft)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787993"></a>

## CBaseControlVideo::get_SourceLeft

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/winctrl.h, строка 192 · prototype

```
STDMETHODIMP CBaseControlVideo::get_SourceLeft(__out long * pSourceLeft)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787994"></a>

## CBaseControlVideo::put_SourceWidth

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/winctrl.h, строка 193 · prototype

```
STDMETHODIMP CBaseControlVideo::put_SourceWidth(long SourceWidth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787995"></a>

## CBaseControlVideo::get_SourceWidth

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/winctrl.h, строка 194 · prototype

```
STDMETHODIMP CBaseControlVideo::get_SourceWidth(__out long * pSourceWidth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787996"></a>

## CBaseControlVideo::put_SourceTop

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/winctrl.h, строка 195 · prototype

```
STDMETHODIMP CBaseControlVideo::put_SourceTop(long SourceTop)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787997"></a>

## CBaseControlVideo::get_SourceTop

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/winctrl.h, строка 196 · prototype

```
STDMETHODIMP CBaseControlVideo::get_SourceTop(__out long * pSourceTop)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787998"></a>

## CBaseControlVideo::put_SourceHeight

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/winctrl.h, строка 197 · prototype

```
STDMETHODIMP CBaseControlVideo::put_SourceHeight(long SourceHeight)
```

Реализация для этой записи пока не установлена.

<a id="sym-1787999"></a>

## CBaseControlVideo::get_SourceHeight

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/winctrl.h, строка 198 · prototype

```
STDMETHODIMP CBaseControlVideo::get_SourceHeight(__out long * pSourceHeight)
```

Реализация для этой записи пока не установлена.

<a id="sym-1788000"></a>

## CBaseControlVideo::put_DestinationLeft

Source/ThirdParty/DirectShow/DirectShow-1.0.0/src/Public/winctrl.h, строка 199 · prototype

```
STDMETHODIMP CBaseControlVideo::put_DestinationLeft(long DestinationLeft)
```

Реализация для этой записи пока не установлена.

